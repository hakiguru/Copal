//! Personal printers and resins in the GUI: the "My resin" form in the Resin tab, "My printer" in
//! the Print tab, importing preset files and watching the two template folders, so a file
//! dropped there shows up without a restart.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use copal_core::presets::{Imported, Kind};
use copal_core::{library, script::quote};
use egui::{DragValue, RichText, TextEdit, Ui};

use crate::files::Purpose;
use crate::look::Look;
use crate::t;
use crate::widgets::{self, ButtonKind};
use crate::workspace::{LineKind, Workspace};

/// How often the resin folder is checked for new or changed files.
const WATCH_EVERY: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct ResinState {
    pub brand: String,
    pub name: String,
    pub color: String,
    /// The resin the form was last filled from, so switching resins refills it.
    filled_from: Option<String>,
    /// Ids of the resins that come from the personal folder.
    personal: Vec<String>,
    /// Files in the folders that could not be read.
    pub problems: Vec<String>,
    signature: Option<u64>,
    checked: Option<Instant>,
    /// Name for "Save as my printer".
    pub printer_name: String,
    /// Ids of the printers that come from the personal folder.
    personal_printers: Vec<String>,
    /// The "Add a printer by its numbers" form.
    pub printer_form: PrinterForm,
    /// The form was opened from the printer list: it stays open.
    pub printer_form_open: bool,
}

/// A printer typed in by hand: the numbers from its spec sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct PrinterForm {
    pub brand: String,
    pub model: String,
    /// Screen resolution in pixels, X and Y.
    pub resolution: [u32; 2],
    /// Size of the display area in mm, X and Y.
    pub size_mm: [f32; 2],
    /// Build height in mm.
    pub height_mm: f32,
    /// The file the printer reads, without the dot.
    pub format: String,
    pub mirror_x: bool,
    pub mirror_y: bool,
}

impl Default for PrinterForm {
    fn default() -> Self {
        Self {
            brand: String::new(),
            model: String::new(),
            resolution: [0, 0],
            size_mm: [0.0, 0.0],
            height_mm: 0.0,
            format: "goo".into(),
            mirror_x: false,
            mirror_y: false,
        }
    }
}

impl PrinterForm {
    /// Is there enough to add a printer?
    pub fn complete(&self) -> bool {
        !self.model.trim().is_empty()
            && self.resolution.iter().all(|v| *v > 0)
            && self.size_mm.iter().all(|v| *v > 0.0)
            && self.height_mm > 0.0
            && !self.format.trim().is_empty()
    }

    /// The command that adds it. `name` is the model, or brand and model.
    pub fn command(&self) -> String {
        let (brand, model) = (self.brand.trim(), self.model.trim());
        let name = if brand.is_empty() {
            model.to_string()
        } else {
            format!("{brand} {model}")
        };
        let mut line = format!(
            "presets add printer {} brand={} resolution={},{} size={},{} height={} format={}",
            quote(&name),
            quote(brand),
            self.resolution[0],
            self.resolution[1],
            self.size_mm[0],
            self.size_mm[1],
            self.height_mm,
            quote(self.format.trim()),
        );
        for (key, on) in [("mirror_x", self.mirror_x), ("mirror_y", self.mirror_y)] {
            if on {
                line.push_str(&format!(" {key}=true"));
            }
        }
        line
    }

    /// The id the new printer gets.
    pub fn id(&self) -> String {
        let (brand, model) = (self.brand.trim(), self.model.trim());
        let name = if brand.is_empty() {
            model.to_string()
        } else {
            format!("{brand} {model}")
        };
        format!("my/{}", copal_core::presets::slug(&name))
    }
}

/// Opens a folder in the system file manager. Errors are returned for the console.
fn open_in_file_manager(dir: &Path) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start {program}: {e}"))
}

impl Workspace {
    /// Reloads personal resins when a file in their folder was added, removed or changed.
    /// Call once per frame; it only looks at the disk every 1.5 s.
    pub fn poll_presets(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(WATCH_EVERY);
        if self
            .resins
            .checked
            .is_some_and(|t| t.elapsed() < WATCH_EVERY)
        {
            return;
        }
        self.resins.checked = Some(Instant::now());
        let Some(user) = copal_core::user_presets() else {
            return;
        };
        // One number for both template folders: printers and resins.
        let sig = user
            .signature(Kind::Resin)
            .wrapping_mul(31)
            .wrapping_add(user.signature(Kind::Printer));
        let first = self.resins.signature.is_none();
        if self.resins.signature == Some(sig) {
            return;
        }
        self.resins.signature = Some(sig);
        self.reload_resins(!first);
    }

    /// Reads the personal printer and resin folders again. With `announce`, says so in the
    /// console.
    fn reload_resins(&mut self, announce: bool) {
        let problems = copal_core::reload_user_library();
        if let Some(user) = copal_core::user_presets() {
            self.resins.personal = user
                .resin_files()
                .into_iter()
                .filter_map(|(_, r)| r.ok().map(|r| r.id))
                .collect();
            self.resins.personal_printers = user
                .printer_files()
                .into_iter()
                .filter_map(|(_, p)| p.ok().map(|p| p.id))
                .collect();
        }
        if announce {
            self.log(
                LineKind::Info,
                format!(
                    "Template folders changed: {} personal printers, {} personal resins",
                    self.resins.personal_printers.len(),
                    self.resins.personal.len()
                ),
            );
            // A changed printer may have another plate.
            self.framed = false;
        }
        for p in &problems {
            if !self.resins.problems.contains(p) {
                self.log(LineKind::Error, format!("preset skipped: {p}"));
            }
        }
        self.resins.problems = problems;
    }

    /// Copies preset files into the personal folders: printer templates to `printers`, resin
    /// templates to `resins`. Picks the first resin that has settings for the current printer.
    pub fn import_resins(&mut self, paths: &[PathBuf]) {
        let Some(user) = copal_core::user_presets() else {
            self.log(
                LineKind::Error,
                "this system has no config folder for presets",
            );
            return;
        };
        let mut pick = None;
        for p in paths {
            match user.import(p) {
                Ok(Imported::Printer(printer, dest)) => {
                    self.log(
                        LineKind::Info,
                        format!(
                            "Imported printer {} → {}. Choose it in the printer list.",
                            printer.name(),
                            dest.display()
                        ),
                    );
                }
                Ok(Imported::Resin(r, dest)) => {
                    self.log(
                        LineKind::Info,
                        format!("Imported {} → {}", r.title(), dest.display()),
                    );
                    match &self.doc().printer {
                        Some(printer) if r.profile_for(printer).is_none() => {
                            let list: Vec<&str> =
                                r.profiles.iter().map(|p| p.printer.as_str()).collect();
                            self.log(
                                LineKind::Error,
                                format!(
                                    "{} has no settings for this printer, only for: {}",
                                    r.title(),
                                    list.join(", ")
                                ),
                            );
                        }
                        _ => {
                            pick.get_or_insert(r.id);
                        }
                    }
                }
                Err(e) => self.log(LineKind::Error, e.to_string()),
            }
        }
        self.reload_resins(false);
        // Let the folder watcher notice nothing new on its next look.
        self.resins.signature = None;
        if let Some(id) = pick
            && self.doc().printer.is_some()
        {
            self.run(&format!("project.set_resin resin={}", quote(&id)));
        }
    }

    /// Opens the personal resin folder in the file manager (and prints its path).
    pub fn open_resin_folder(&mut self) {
        self.open_preset_folder(Kind::Resin);
    }

    /// Opens the folder of printer templates or of resin templates in the file manager (and
    /// prints its path).
    pub fn open_preset_folder(&mut self, kind: Kind) {
        let Some(user) = copal_core::user_presets() else {
            self.log(
                LineKind::Error,
                "this system has no config folder for presets",
            );
            return;
        };
        match user.ensure_folder(kind) {
            Ok(dir) => {
                let what = if kind == Kind::Printer {
                    "Printer templates"
                } else {
                    "Resin templates"
                };
                self.log(LineKind::Info, format!("{what}: {}", dir.display()));
                if let Err(e) = open_in_file_manager(&dir) {
                    self.log(LineKind::Error, e);
                }
            }
            Err(e) => self.log(LineKind::Error, e.to_string()),
        }
    }

    /// The "My printer" part of the Print tab: printer templates in their own folder.
    pub(crate) fn my_printer_section(&mut self, ui: &mut Ui, look: &Look) {
        let p = look.pal;
        widgets::section(ui, look, &t!("resins-my-printer"));
        ui.label(
            RichText::new(t!("resins-a-printer-is-a-small-text-file"))
                .small()
                .color(p.text_faint),
        );
        let current = self.doc().printer.clone();
        let personal = current
            .as_ref()
            .is_some_and(|id| self.resins.personal_printers.contains(id));
        let w = ui.available_width();
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.resins.printer_name)
                    .hint_text(t!("resins-name-e-g-printer-1-in-the-garage"))
                    .desired_width((w - 70.0).max(80.0)),
            );
        });
        let name = self.resins.printer_name.trim().to_string();
        let can_save = !name.is_empty() && current.is_some();
        let new_id = format!("my/{}", copal_core::presets::slug(&name));
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(can_save, |ui| {
                if widgets::button(
                    ui,
                    look,
                    ButtonKind::Primary,
                    t!("resins-save-as-my-printer"),
                )
                .on_hover_text(t!("resins-writes-the-current-printer-to-your"))
                .clicked()
                {
                    self.run(&format!("presets save printer {}", quote(&name)));
                    self.run(&format!("project.set_printer printer={}", quote(&new_id)));
                    self.resins.printer_name.clear();
                    self.reload_resins(false);
                }
            });
            if personal
                && let Some(id) = current.clone()
                && widgets::button(ui, look, ButtonKind::Normal, t!("delete"))
                    .on_hover_text(t!("resins-deletes-the-file-of-this-personal-printer"))
                    .clicked()
            {
                self.run(&format!("presets delete printer {}", quote(&id)));
                self.reload_resins(false);
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, look, ButtonKind::Normal, t!("resins-import-file"))
                .on_hover_text(t!("resins-adds-a-printer-or-resin-template"))
                .clicked()
            {
                self.open_dialog(Purpose::ImportResin);
            }
            if widgets::button(ui, look, ButtonKind::Normal, t!("resins-open-folder"))
                .on_hover_text(t!("resins-every-toml-file-in-this-folder-printer"))
                .clicked()
            {
                self.open_preset_folder(Kind::Printer);
            }
        });
        if let Some(dir) = copal_core::user_presets().map(|u| u.folder(Kind::Printer)) {
            ui.label(
                RichText::new(t!("resins-folder", "path" => dir.display().to_string()))
                    .small()
                    .color(p.text_faint),
            );
        }
        self.printer_form_section(ui, look);
    }

    /// "Add a printer by its numbers": brand, model, screen, build height, file format.
    fn printer_form_section(&mut self, ui: &mut Ui, look: &Look) {
        let p = look.pal;
        ui.add_space(6.0);
        // Open from the start when there is no printer to choose yet.
        let open = self.resins.printer_form_open || library().printers.is_empty();
        egui::CollapsingHeader::new(t!("resins-add-a-printer-by-its-numbers"))
            .default_open(open)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(t!("resins-the-numbers-are-on-the-spec-sheet"))
                        .small()
                        .color(p.text_faint),
                );
                let w = ui.available_width();
                // The fields take what is left after the widest label, in any language.
                let label_w = [
                    t!("resins-brand"),
                    t!("resins-model"),
                    t!("resins-screen"),
                    t!("resins-display"),
                    t!("resins-height"),
                    t!("file"),
                ]
                .iter()
                .map(|l| widgets::text_width(ui, l))
                .fold(0.0, f32::max);
                let field_w = (w - label_w - 8.0).max(80.0);
                let mut f = std::mem::take(&mut self.resins.printer_form);
                egui::Grid::new("printer-form")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        for (label, text, hint) in [
                            (t!("resins-brand"), &mut f.brand, "Acme"),
                            (t!("resins-model"), &mut f.model, "Printer 1"),
                        ] {
                            ui.label(RichText::new(label).color(p.text_weak));
                            ui.add(
                                TextEdit::singleline(text)
                                    .hint_text(hint)
                                    .desired_width(field_w),
                            );
                            ui.end_row();
                        }
                        ui.label(RichText::new(t!("resins-screen")).color(p.text_weak));
                        ui.horizontal(|ui| {
                            for v in &mut f.resolution {
                                ui.add(DragValue::new(v).range(0..=100_000).suffix(" px"));
                            }
                        });
                        ui.end_row();
                        ui.label(RichText::new(t!("resins-display")).color(p.text_weak));
                        ui.horizontal(|ui| {
                            for v in &mut f.size_mm {
                                ui.add(
                                    DragValue::new(v)
                                        .speed(0.1)
                                        .range(0.0..=1000.0)
                                        .suffix(" mm"),
                                );
                            }
                        });
                        ui.end_row();
                        ui.label(RichText::new(t!("resins-height")).color(p.text_weak));
                        ui.add(
                            DragValue::new(&mut f.height_mm)
                                .speed(0.5)
                                .range(0.0..=1000.0)
                                .suffix(" mm"),
                        );
                        ui.end_row();
                        ui.label(RichText::new(t!("file")).color(p.text_weak));
                        ui.add(
                            TextEdit::singleline(&mut f.format)
                                .hint_text("goo")
                                .desired_width(80.0),
                        );
                        ui.end_row();
                    });
                if f.resolution.iter().all(|v| *v > 0) && f.size_mm.iter().all(|v| *v > 0.0) {
                    let px = f.size_mm[0] / f.resolution[0] as f32 * 1000.0;
                    let py = f.size_mm[1] / f.resolution[1] as f32 * 1000.0;
                    ui.label(
                        RichText::new(t!(
                            "resins-one-pixel-is",
                            "px" => format!("{px:.1}"),
                            "py" => format!("{py:.1}"),
                        ))
                        .small()
                        .color(p.text_faint),
                    );
                }
                ui.checkbox(&mut f.mirror_x, t!("resins-mirror-the-image-left-to-right"));
                ui.checkbox(&mut f.mirror_y, t!("resins-mirror-the-image-top-to-bottom"))
                    .on_hover_text(t!("resins-most-printers-need-this"));
                let ready = f.complete();
                ui.add_enabled_ui(ready, |ui| {
                    if widgets::button(ui, look, ButtonKind::Primary, t!("resins-add-printer"))
                        .on_hover_text(t!("resins-writes-this-printer-to-your-folder"))
                        .clicked()
                    {
                        self.run(&f.command());
                        self.run(&format!("project.set_printer printer={}", quote(&f.id())));
                        self.reload_resins(false);
                        self.framed = false;
                        f = PrinterForm::default();
                    }
                });
                self.resins.printer_form = f;
            });
    }

    /// The "My resin" part of the Resin tab.
    pub(crate) fn my_resin_section(&mut self, ui: &mut Ui, look: &Look) {
        let p = look.pal;
        widgets::section(ui, look, &t!("resins-my-resin"));
        let current = self.doc().resin.clone();
        let current_resin = current
            .as_deref()
            .and_then(|id| library().resin(id).cloned());
        // Fill the form from the chosen resin, so "save" starts from its brand, name and color.
        if self.resins.filled_from != current {
            self.resins.filled_from = current.clone();
            if let Some(r) = &current_resin {
                let mine = current
                    .as_ref()
                    .is_some_and(|id| self.resins.personal.contains(id));
                self.resins.brand = if r.brand == "My" {
                    String::new()
                } else {
                    r.brand.clone()
                };
                // A built-in resin keeps its own name; yours gets a new one.
                self.resins.name = if mine { r.name.clone() } else { String::new() };
                self.resins.color = r.color.clone();
            }
        }
        let personal = current
            .as_ref()
            .is_some_and(|id| self.resins.personal.contains(id));
        ui.label(
            RichText::new(t!("resins-saves-the-settings-above"))
                .small()
                .color(p.text_faint),
        );
        // Where the settings of the chosen resin come from, when its file says so.
        if let Some(source) = current_resin
            .as_ref()
            .and_then(|r| {
                self.doc()
                    .printer
                    .as_deref()
                    .and_then(|id| r.profile_for(id))
            })
            .and_then(|profile| profile.source.clone())
        {
            ui.label(
                RichText::new(t!("resins-source", "source" => source))
                    .small()
                    .color(p.text_faint),
            );
        }
        let w = ui.available_width();
        let label_w = [t!("resins-brand"), t!("name"), t!("resins-color")]
            .iter()
            .map(|l| widgets::text_width(ui, l))
            .fold(0.0, f32::max);
        let field_w = (w - label_w - 8.0).max(80.0);
        egui::Grid::new("my-resin")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                for (label, text, hint) in [
                    (t!("resins-brand"), &mut self.resins.brand, "My"),
                    (t!("name"), &mut self.resins.name, "Tough Grey 50 µm"),
                    (t!("resins-color"), &mut self.resins.color, "Grey"),
                ] {
                    ui.label(RichText::new(label).color(p.text_weak));
                    ui.add(
                        TextEdit::singleline(text)
                            .hint_text(hint)
                            .desired_width(field_w),
                    );
                    ui.end_row();
                }
            });
        let name = self.resins.name.trim().to_string();
        let can_save = !name.is_empty() && self.doc().printer.is_some();
        let new_id = format!("my/{}", copal_core::presets::slug(&name));
        let overwrites = library().resin(&new_id).is_some();
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(can_save, |ui| {
                let label = if overwrites {
                    t!("resins-update-my-resin")
                } else {
                    t!("resins-save-as-my-resin")
                };
                let hint = if overwrites {
                    t!("resins-replaces-the-settings-of-this-resin")
                } else {
                    t!("resins-adds-a-new-resin-with-current-settings")
                };
                if widgets::button(ui, look, ButtonKind::Primary, label)
                    .on_hover_text(hint)
                    .clicked()
                {
                    let mut line = format!("presets save resin {}", quote(&name));
                    for (key, v) in [("brand", &self.resins.brand), ("color", &self.resins.color)] {
                        if !v.trim().is_empty() {
                            line.push_str(&format!(" {}", quote(&format!("{key}={}", v.trim()))));
                        }
                    }
                    self.run(&line);
                    self.run(&format!("project.set_resin resin={}", quote(&new_id)));
                    self.reload_resins(false);
                }
            });
            if personal
                && let Some(id) = current.clone()
                && widgets::button(ui, look, ButtonKind::Normal, t!("delete"))
                    .on_hover_text(t!("resins-deletes-the-file-of-this-personal-resin"))
                    .clicked()
            {
                self.run(&format!("presets delete resin {}", quote(&id)));
                self.reload_resins(false);
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, look, ButtonKind::Normal, t!("resins-import-file"))
                .on_hover_text(t!("resins-adds-a-resin-preset"))
                .clicked()
            {
                self.open_dialog(Purpose::ImportResin);
            }
            if widgets::button(ui, look, ButtonKind::Normal, t!("resins-open-folder"))
                .on_hover_text(t!("resins-every-toml-file-in-this-folder-resin"))
                .clicked()
            {
                self.open_resin_folder();
            }
        });
        if let Some(dir) = copal_core::user_presets().map(|u| u.folder(Kind::Resin)) {
            ui.label(
                RichText::new(t!("resins-folder", "path" => dir.display().to_string()))
                    .small()
                    .color(p.text_faint),
            );
        }
        for problem in &self.resins.problems {
            ui.label(
                RichText::new(t!("resins-skipped", "problem" => problem))
                    .small()
                    .color(p.error),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_printer_form_builds_the_command_and_the_id() {
        let mut f = PrinterForm::default();
        assert!(!f.complete());
        f.brand = "Acme".into();
        f.model = "Printer 1".into();
        f.resolution = [11520, 5120];
        f.size_mm = [218.88, 122.88];
        f.height_mm = 200.0;
        f.mirror_y = true;
        assert!(f.complete());
        assert_eq!(
            f.command(),
            "presets add printer \"Acme Printer 1\" brand=Acme \
             resolution=11520,5120 size=218.88,122.88 height=200 format=goo \
             mirror_y=true"
        );
        assert_eq!(f.id(), "my/acme-printer-1");
    }
}
