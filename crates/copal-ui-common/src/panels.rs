//! Panels both apps use: step tabs, tools, settings tabs, scene list, console, status line,
//! settings and the print history.

use copal_core::presets::Kind;
use copal_core::prints::Outcome;
use copal_core::time::format_duration;
use copal_core::{ColorMode, Language, ObjectId, Settings, ThemeStyle, library, script::quote};
use egui::text::{CCursor, CCursorRange};
use egui::{
    Color32, DragValue, FontId, Id, Key, Modifiers, RichText, ScrollArea, Sense, TextEdit, Ui, vec2,
};

use crate::files::Purpose;
use crate::gizmo::{self, AXIS_COLORS};
use crate::look::{Edge, Look, State};
use crate::t;
use crate::widgets::{self, ButtonKind};
use crate::workspace::{APP_COMMANDS, LineKind, SettingsTab, Step, Workspace};

/// A horizontal tab (steps in the top bar, settings tabs). Wraps to a new row when the row is
/// full, because it is laid out in a wrapping row by the caller.
pub fn tab_button(
    ui: &mut Ui,
    look: &Look,
    selected: bool,
    text: &str,
    big: bool,
) -> egui::Response {
    let font = if big {
        FontId::proportional(14.0)
    } else {
        FontId::proportional(12.5)
    };
    let text = if big {
        text.to_uppercase()
    } else {
        text.to_string()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text, font, Color32::PLACEHOLDER);
    let pad = if big {
        vec2(18.0, 9.0)
    } else {
        vec2(10.0, 5.0)
    };
    let size = galley.size() + pad * 2.0;
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = &look.pal;
        let painter = ui.painter();
        if selected {
            painter.rect_filled(rect, look.radius(Edge::Button), p.raised);
            look.outline(painter, rect, Edge::Button, State::Selected);
        } else if r.hovered() {
            painter.rect_filled(rect, look.radius(Edge::Button), p.raised_hover);
        }
        let color = match (selected, r.hovered()) {
            (true, _) => p.accent_text,
            (false, true) => p.text,
            (false, false) => p.text_weak,
        };
        painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    }
    r
}

/// A folded tool window: a thin stripe with its name, like in IntelliJ. `vertical` turns the text
/// for the left and right edges. Returns the click response.
pub fn stripe_button(ui: &mut Ui, look: &Look, text: &str, vertical: bool) -> egui::Response {
    let font = FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let gs = galley.size();
    let size = if vertical {
        vec2(gs.y + 10.0, gs.x + 18.0)
    } else {
        vec2(gs.x + 18.0, gs.y + 8.0)
    };
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let p = &look.pal;
    if r.hovered() {
        ui.painter()
            .rect_filled(rect, look.radius(Edge::Button), p.raised_hover);
    }
    let color = if r.hovered() { p.text } else { p.text_weak };
    if vertical {
        // Reads bottom to top, like IDE side stripes.
        let pos = egui::pos2(rect.center().x - gs.y / 2.0, rect.center().y + gs.x / 2.0);
        ui.painter().add(
            egui::epaint::TextShape::new(pos, galley, color)
                .with_angle(-std::f32::consts::FRAC_PI_2),
        );
    } else {
        ui.painter().galley(rect.center() - gs / 2.0, galley, color);
    }
    r
}

/// Title row of an open tool window with a button that folds it away. Returns true when the
/// button was clicked.
pub fn window_header(ui: &mut Ui, look: &Look, title: &str, hotkey: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title.to_uppercase())
                .small()
                .color(look.pal.text_faint),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = ui
                .add(egui::Button::new(RichText::new("—").color(look.pal.text_weak)).frame(false))
                .on_hover_text(t!("panels-hide-hotkey", "key" => hotkey));
            close = r.clicked();
        });
    });
    close
}

/// One number field that changes a project setting. Dragging previews the value; the command
/// runs when the drag ends or a typed value is confirmed, so undo gets one step.
#[allow(clippy::too_many_arguments)]
fn num(
    ws: &mut Workspace,
    ui: &mut Ui,
    section: &str,
    key: &str,
    index: Option<(usize, [f32; 2])>,
    value: f64,
    speed: f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &str,
) {
    let edit_key = format!("{section}.{key}.{}", index.map(|i| i.0).unwrap_or(0));
    let mut v = ws.field_edit.get(&edit_key).copied().unwrap_or(value);
    let whole = matches!(key, "bottom_layers" | "transition_layers" | "light_pwm");
    let r = ui.add(
        DragValue::new(&mut v)
            .speed(speed)
            .range(range)
            .max_decimals(if whole { 0 } else { 3 })
            .suffix(suffix),
    );
    if whole {
        v = v.round();
    }
    if r.dragged() {
        ws.field_edit.insert(edit_key.clone(), v);
    }
    let commit = r.drag_stopped() || (r.changed() && !r.dragged());
    if commit {
        ws.field_edit.remove(&edit_key);
        let text = match index {
            Some((i, mut pair)) => {
                pair[i] = v as f32;
                format!("{},{}", pair[0], pair[1])
            }
            None => format!("{v}"),
        };
        ws.run(&format!("{section}.set {key}={text}"));
    }
}

fn check(
    ws: &mut Workspace,
    ui: &mut Ui,
    section: &str,
    key: &str,
    value: bool,
    label: &str,
    hint: &str,
) {
    let mut v = value;
    if ui.checkbox(&mut v, label).on_hover_text(hint).changed() {
        ws.run(&format!("{section}.set {key}={v}"));
    }
}

fn row_label(ui: &mut Ui, look: &Look, text: &str, hint: &str) {
    ui.label(RichText::new(text).color(look.pal.text_weak))
        .on_hover_text(hint);
}

impl Workspace {
    // --------------------------------------------------------------------------- top bar

    /// The three workflow steps as big tabs.
    pub fn step_tabs(&mut self, ui: &mut Ui, look: &Look) {
        for (i, (step, _)) in Step::ALL.into_iter().enumerate() {
            let text = format!("{}  {}", i + 1, t!(step.label_id()));
            if tab_button(ui, look, self.step == step, &text, true).clicked() {
                self.step = step;
            }
        }
    }

    pub fn printer_resin_pickers(&mut self, ui: &mut Ui, look: &Look) {
        let lib = library();
        let doc = self.doc();
        let printer = doc.printer.clone().unwrap_or_default();
        let resin = doc.resin.clone().unwrap_or_default();
        let (no_printers, no_resins) = (lib.printers.is_empty(), lib.resins.is_empty());
        // With nothing to choose from, the list offers the way to add the first one.
        let printer_name = lib.printer(&printer).map(|p| p.name()).unwrap_or_else(|| {
            if no_printers {
                t!("panels-add-a-new-printer")
            } else {
                t!("panels-choose-a-printer")
            }
        });
        let resin_name = lib.resin(&resin).map(|r| r.title()).unwrap_or_else(|| {
            if no_resins {
                t!("panels-add-a-new-resin")
            } else {
                t!("panels-choose-a-resin")
            }
        });
        let mut new_printer = None;
        let mut new_resin = None;
        let mut add_printer = false;
        let mut add_resin = false;
        ui.label(RichText::new(t!("printer")).color(look.pal.text_weak));
        egui::ComboBox::from_id_salt("printer")
            .selected_text(printer_name)
            .width(200.0)
            .show_ui(ui, |ui| {
                for p in &lib.printers {
                    let label = if p.status == copal_core::presets::Status::Experimental {
                        t!("panels-experimental-name", "name" => p.name())
                    } else {
                        p.name()
                    };
                    if ui.selectable_label(p.id == printer, label).clicked() {
                        new_printer = Some(p.id.clone());
                    }
                }
                if !no_printers {
                    ui.separator();
                }
                if ui
                    .selectable_label(false, t!("panels-add-a-new-printer-item"))
                    .on_hover_text(t!("panels-opens-the-print-tab"))
                    .clicked()
                {
                    add_printer = true;
                }
            });
        ui.label(RichText::new(t!("resin")).color(look.pal.text_weak));
        egui::ComboBox::from_id_salt("resin")
            .selected_text(resin_name)
            .width(220.0)
            .show_ui(ui, |ui| {
                let (fits, other): (Vec<_>, Vec<_>) = lib
                    .resins
                    .iter()
                    .partition(|r| r.profile_for(&printer).is_some());
                for r in fits {
                    if ui.selectable_label(r.id == resin, r.title()).clicked() {
                        new_resin = Some(r.id.clone());
                    }
                }
                if !other.is_empty() {
                    ui.separator();
                    ui.label(
                        RichText::new(t!("panels-no-settings-for-this-printer"))
                            .small()
                            .color(look.pal.text_faint),
                    );
                    for r in other {
                        if ui.selectable_label(r.id == resin, r.title()).clicked() {
                            new_resin = Some(r.id.clone());
                        }
                    }
                }
                if !no_resins {
                    ui.separator();
                }
                if ui
                    .selectable_label(false, t!("panels-add-a-new-resin-item"))
                    .on_hover_text(t!("panels-opens-the-resin-tab"))
                    .clicked()
                {
                    add_resin = true;
                }
            });
        if let Some(p) = new_printer {
            self.run(&format!("project.set_printer printer={}", quote(&p)));
            self.framed = false;
        }
        if let Some(r) = new_resin {
            self.run(&format!("project.set_resin resin={}", quote(&r)));
        }
        // No printer or no resin yet: go where one is added and light that place up.
        if add_printer {
            self.resins.printer_form_open = true;
            self.show_preset_tab(SettingsTab::Print, true);
            self.log(
                LineKind::Info,
                "Add your printer under My printer: type its numbers, import a file, or open the printer folder",
            );
        }
        if add_resin {
            self.show_preset_tab(SettingsTab::Resin, true);
            self.log(
                LineKind::Info,
                "Add your resin under My resin: save the settings of the Resin tab as yours, import a file, or open the resin folder",
            );
        }
    }

    // --------------------------------------------------------------------------- left: tools

    /// Tools of the current workflow step.
    pub fn tool_shelf(&mut self, ui: &mut Ui, look: &Look) {
        let w = Some(ui.available_width());
        match self.step {
            Step::Layout => self.layout_tools(ui, look, w),
            Step::Prepare => self.prepare_tools(ui, look, w),
            Step::Export => self.export_tools(ui, look, w),
        }
    }

    fn layout_tools(&mut self, ui: &mut Ui, look: &Look, w: Option<f32>) {
        widgets::section(ui, look, &t!("add"));
        if widgets::button_sized(ui, look, ButtonKind::Primary, t!("panels-import-models"), w)
            .on_hover_text(t!(
                "panels-import-models-hint",
                "key" => self.key_text("import")
            ))
            .clicked()
        {
            self.open_dialog(Purpose::ImportModel);
        }
        if widgets::button_sized(ui, look, ButtonKind::Normal, t!("panels-add-test-cube"), w)
            .on_hover_text(t!("panels-add-test-cube-hint"))
            .clicked()
        {
            self.run("object.add_cube size=20");
        }
        let hint = t!(
            "panels-open-from-print-history-hint",
            "key" => self.key_text("history")
        );
        if widgets::button_sized(
            ui,
            look,
            ButtonKind::Normal,
            t!("panels-open-from-print-history"),
            w,
        )
        .on_hover_text(hint)
        .clicked()
        {
            self.show_history = true;
        }

        // The handles first, then what they can't do, in rows of equal buttons.
        widgets::section(ui, look, &t!("panels-transform"));
        ui.horizontal_wrapped(|ui| {
            for (mode, name, id) in [
                (gizmo::Mode::Move, t!("panels-move"), "mode_move"),
                (gizmo::Mode::Rotate, t!("panels-rotate"), "mode_rotate"),
                (gizmo::Mode::Scale, t!("panels-scale"), "mode_scale"),
            ] {
                let key = self.key_text(id);
                if tab_button(ui, look, self.gizmo_mode == mode, &name, false)
                    .on_hover_text(t!("panels-gizmo-hint", "key" => key))
                    .clicked()
                {
                    self.gizmo_mode = mode;
                }
            }
        });
        ui.label(
            RichText::new(t!("panels-drag-a-model-to-move-it"))
                .small()
                .color(look.pal.text_faint),
        );
        let sel = self.selected;
        let on = sel.is_some();
        let id = sel.map(|i| i.0).unwrap_or(0);
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("panels-on-plate"),
                    t!("panels-on-plate-hint", "key" => self.key_text("on_plate")),
                    on,
                ),
                (
                    t!("panels-center"),
                    t!("panels-center-hint", "key" => self.key_text("center")),
                    on,
                ),
            ],
        ) {
            Some(0) => self.run(&format!("object.drop id={id}")),
            Some(_) => self.run(&format!("object.center id={id}")),
            None => {}
        }
        let busy = self.job_running();
        let hint = t!("panels-auto-orient-hint", "key" => self.key_text("orient"));
        if widgets::button_row(
            ui,
            look,
            &[(
                t!("panels-auto-orient"),
                hint,
                !busy && !self.doc().objects().is_empty(),
            )],
        )
        .is_some()
        {
            self.auto_orient(false);
        }
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("panels-reset-rotation"),
                    t!(
                        "panels-reset-rotation-hint",
                        "key" => self.key_text("reset_rotation")
                    ),
                    on,
                ),
                (t!("panels-reset-all"), t!("panels-reset-all-hint"), on),
            ],
        ) {
            Some(0) => self.run(&format!("object.reset id={id}")),
            Some(_) => self.run(&format!("object.reset id={id} what=all")),
            None => {}
        }
        if let Some(i) = widgets::button_row(
            ui,
            look,
            &[
                (t!("panels-mirror-x"), t!("panels-mirror-x-hint"), on),
                (t!("panels-mirror-y"), t!("panels-mirror-y-hint"), on),
                (t!("panels-mirror-z"), t!("panels-mirror-z-hint"), on),
            ],
        ) {
            let axis = ["x", "y", "z"][i];
            self.run(&format!("object.mirror id={id} axis={axis}"));
        }
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("panels-duplicate"),
                    t!(
                        "panels-duplicate-hint",
                        "key" => self.key_text("duplicate")
                    ),
                    on,
                ),
                (t!("delete"), t!("panels-delete-hint"), on),
            ],
        ) {
            Some(0) => self.run(&format!("object.duplicate id={id}")),
            Some(_) => self.run(&format!("object.remove id={id}")),
            None => {}
        }

        widgets::section(ui, look, &t!("panels-plate"));
        let any = !self.doc().objects().is_empty();
        match widgets::button_row(
            ui,
            look,
            &[
                (
                    t!("panels-arrange-all"),
                    t!("panels-arrange-all-hint", "key" => self.key_text("arrange")),
                    any,
                ),
                (
                    t!("undo"),
                    t!("panels-undo-hint"),
                    self.session().history.can_undo(),
                ),
                (
                    t!("redo"),
                    t!("panels-redo-hint"),
                    self.session().history.can_redo(),
                ),
            ],
        ) {
            Some(0) => self.run("object.arrange"),
            Some(1) => self.undo(),
            Some(_) => self.redo(),
            None => {}
        }
        let outside = self.outside_plate();
        if !outside.is_empty() {
            ui.label(
                RichText::new(t!(
                    "panels-outside-the-build-volume",
                    "names" => outside.join(", ")
                ))
                .small()
                .color(look.pal.error),
            );
        }
        widgets::section(ui, look, &t!("panels-objects"));
        self.scene_list(ui, look);
    }

    fn export_tools(&mut self, ui: &mut Ui, look: &Look, w: Option<f32>) {
        let doc = self.doc();
        let lib = library();
        let printer = doc.printer.as_deref().and_then(|p| lib.printer(p)).cloned();
        widgets::section(ui, look, &t!("panels-slice"));
        let e = doc.settings.print.exposure;
        let (layers, height) = doc
            .bounds()
            .map(|b| {
                (
                    (b.max.z.max(0.0) / e.layer_height_mm + 0.5).floor() as u32,
                    b.max.z,
                )
            })
            .unwrap_or((0, 0.0));
        let time = doc.settings.print.estimate_time_s(layers);
        let info = |ui: &mut Ui, k: &str, v: String| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(k).color(look.pal.text_weak));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(v).color(look.pal.text));
                });
            });
        };
        info(
            ui,
            &t!("printer"),
            printer.as_ref().map(|p| p.name()).unwrap_or("—".into()),
        );
        info(
            ui,
            &t!("file"),
            printer
                .as_ref()
                .map(|p| format!(".{}", p.file.format))
                .unwrap_or("—".into()),
        );
        info(
            ui,
            &t!("layers"),
            format!("{layers} × {} mm", e.layer_height_mm),
        );
        info(ui, &t!("panels-height"), format!("{height:.1} mm"));
        info(
            ui,
            &t!("panels-print-time"),
            format!("≈ {}", format_duration(time as f64)),
        );
        ui.add_space(6.0);
        if let Some(job) = &self.export_job {
            let f = job.fraction();
            ui.add(egui::ProgressBar::new(f).show_percentage().animate(true));
            if widgets::button_sized(ui, look, ButtonKind::Normal, t!("panels-cancel-esc"), w)
                .clicked()
            {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        } else {
            let can = !doc.objects().is_empty() && printer.is_some();
            ui.add_enabled_ui(can, |ui| {
                if widgets::button_sized(
                    ui,
                    look,
                    ButtonKind::Primary,
                    t!("panels-slice-export"),
                    w,
                )
                .on_hover_text(t!("panels-slice-export-hint"))
                .clicked()
                {
                    self.open_dialog(Purpose::Export);
                }
            });
        }
        match &self.last_export {
            Some(Ok(r)) => {
                ui.label(
                    RichText::new(t!(
                        "panels-saved-line",
                        "name" => r
                            .path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_default(),
                        "layers" => r.layers.to_string(),
                        "ml" => format!("{:.1}", r.volume_ml),
                        "time" => format_duration(r.print_time_s as f64),
                    ))
                    .small()
                    .color(look.pal.text_weak),
                );
            }
            Some(Err(e)) => {
                ui.label(RichText::new(e).small().color(look.pal.error));
            }
            None => {}
        }
        widgets::section(ui, look, &t!("panels-preview"));
        if widgets::button_sized(
            ui,
            look,
            ButtonKind::Normal,
            if self.preview.show {
                t!("panels-show-3d-view")
            } else {
                t!("panels-show-layers")
            },
            w,
        )
        .clicked()
        {
            self.preview.show = !self.preview.show;
        }
        widgets::section(ui, look, &t!("panels-print-history"));
        let list = self
            .shell
            .history
            .as_ref()
            .map(|h| h.list())
            .unwrap_or_default();
        if list.is_empty() {
            ui.label(
                RichText::new(t!("panels-every-export-is-saved-here"))
                    .small()
                    .color(look.pal.text_faint),
            );
        }
        for r in list.iter().take(6) {
            let stars = r.rating.map(|n| format!("· {n}/5")).unwrap_or_default();
            let label = format!(
                "{}  {}",
                r.output
                    .file_name()
                    .map(|n| n.to_string_lossy())
                    .unwrap_or_default(),
                stars
            );
            if ui
                .selectable_label(false, label)
                .on_hover_text(t!(
                    "panels-history-item-hint",
                    "date" => r.date.clone(),
                    "layers" => r.layers.to_string(),
                    "time" => format_duration(r.print_time_s as f64),
                ))
                .clicked()
            {
                self.show_history = true;
            }
        }
        if widgets::button_sized(ui, look, ButtonKind::Normal, t!("panels-open-history"), w)
            .clicked()
        {
            self.show_history = true;
        }
    }

    /// Object list.
    pub fn scene_list(&mut self, ui: &mut Ui, look: &Look) {
        if self.doc().objects().is_empty() {
            ui.label(RichText::new(t!("panels-no-objects-yet")).color(look.pal.text_faint));
            return;
        }
        let items: Vec<(ObjectId, String, usize)> = self
            .doc()
            .objects()
            .iter()
            .map(|o| (o.id, o.name.clone(), o.mesh.triangle_count()))
            .collect();
        for (id, name, tris) in items {
            let selected = self.selected == Some(id);
            let color = if selected {
                look.pal.accent_text
            } else {
                look.pal.text
            };
            let tris = if tris >= 1000 {
                format!("{}k", tris / 1000)
            } else {
                tris.to_string()
            };
            let text = RichText::new(t!(
                "panels-scene-item",
                "name" => name,
                "tris" => tris
            ))
            .color(color);
            if ui.selectable_label(selected, text).clicked() {
                self.selected = Some(id);
            }
        }
    }

    // --------------------------------------------------------------------------- right: settings

    /// The settings tabs. They wrap to more rows when the panel is narrow.
    pub fn settings_panel(&mut self, ui: &mut Ui, look: &Look) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (tab, _) in SettingsTab::ALL {
                if tab_button(ui, look, self.tab == tab, &t!(tab.label_id()), false).clicked() {
                    self.tab = tab;
                }
            }
        });
        ui.add_space(4.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| match self.tab {
                SettingsTab::Object => self.inspector(ui, look),
                SettingsTab::Resin => self.resin_tab(ui, look),
                SettingsTab::Print => self.print_tab(ui, look),
                SettingsTab::Layout => self.layout_tab(ui, look),
                SettingsTab::Supports => self.supports_tab(ui, look),
                SettingsTab::Hollow => self.hollow_tab(ui, look),
            });
    }

    /// Load / save / delete personal presets of one kind.
    fn preset_row(
        &mut self,
        ui: &mut Ui,
        look: &Look,
        kind: Kind,
        kind_name: &str,
        builtin: &[&str],
    ) {
        let title = match kind_name {
            "exposure" => t!("panels-exposure-presets"),
            "motion" => t!("panels-motion-presets"),
            "layout" => t!("panels-layout-presets"),
            "supports" => t!("panels-supports-presets"),
            "hollow" => t!("panels-hollow-presets"),
            other => format!("{}{} presets", other[..1].to_uppercase(), &other[1..]),
        };
        widgets::section(ui, look, &title);
        let saved = copal_core::user_presets()
            .map(|u| u.list(kind))
            .unwrap_or_default();
        let mut load = None;
        let mut delete = None;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt(("preset-load", kind_name))
                .selected_text(t!("panels-load-ellipsis"))
                .width(130.0)
                .show_ui(ui, |ui| {
                    for b in builtin {
                        if ui.selectable_label(false, *b).clicked() {
                            load = Some(b.to_string());
                        }
                    }
                    if !builtin.is_empty() && !saved.is_empty() {
                        ui.separator();
                    }
                    for s in &saved {
                        if ui.selectable_label(false, s).clicked() {
                            load = Some(s.clone());
                        }
                    }
                    if builtin.is_empty() && saved.is_empty() {
                        ui.label(
                            RichText::new(t!("panels-nothing-saved-yet"))
                                .color(look.pal.text_faint),
                        );
                    }
                });
            if !saved.is_empty() {
                egui::ComboBox::from_id_salt(("preset-delete", kind_name))
                    .selected_text(t!("panels-delete-ellipsis"))
                    .width(100.0)
                    .show_ui(ui, |ui| {
                        for s in &saved {
                            if ui.selectable_label(false, s).clicked() {
                                delete = Some(s.clone());
                            }
                        }
                    });
            }
        });
        ui.horizontal(|ui| {
            // The field takes what is left after the button, however long its text is.
            let save = t!("save");
            let gap = ui.spacing().item_spacing.x;
            let w = (ui.available_width() - widgets::button_width(ui, look, &save) - gap).max(60.0);
            ui.add(
                TextEdit::singleline(&mut self.preset_name)
                    .hint_text(t!("name"))
                    .desired_width(w),
            );
            let ok = !self.preset_name.trim().is_empty();
            ui.add_enabled_ui(ok, |ui| {
                if widgets::button(ui, look, ButtonKind::Normal, save).clicked() {
                    let name = std::mem::take(&mut self.preset_name);
                    self.run(&format!("presets save {kind_name} {}", quote(name.trim())));
                }
            });
        });
        if let Some(n) = load {
            self.run(&format!("presets load {kind_name} {}", quote(&n)));
        }
        if let Some(n) = delete {
            self.run(&format!("presets delete {kind_name} {}", quote(&n)));
        }
    }

    fn resin_tab(&mut self, ui: &mut Ui, look: &Look) {
        let e = self.doc().settings.print.exposure;
        // With no resin chosen yet, the way to add one comes first.
        let mine_first = self.doc().resin.is_none();
        if mine_first {
            self.my_resin_section(ui, look);
        }
        widgets::section(ui, look, &t!("panels-layers-and-exposure"));
        egui::Grid::new("exposure")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(
                    ui,
                    look,
                    &t!("panels-layer-height"),
                    &t!("panels-thickness-of-one-layer"),
                );
                num(
                    self,
                    ui,
                    "print",
                    "layer_height_mm",
                    None,
                    e.layer_height_mm as f64,
                    0.001,
                    0.01..=0.2,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-exposure"),
                    &t!("panels-uv-time-for-normal-layers"),
                );
                num(
                    self,
                    ui,
                    "print",
                    "exposure_s",
                    None,
                    e.exposure_s as f64,
                    0.05,
                    0.1..=60.0,
                    " s",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-bottom-layers"),
                    &t!("panels-bottom-layers-hint"),
                );
                num(
                    self,
                    ui,
                    "print",
                    "bottom_layers",
                    None,
                    e.bottom_layers as f64,
                    0.2,
                    0.0..=100.0,
                    "",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-bottom-exposure"),
                    &t!("panels-uv-time-for-bottom-layers"),
                );
                num(
                    self,
                    ui,
                    "print",
                    "bottom_exposure_s",
                    None,
                    e.bottom_exposure_s as f64,
                    0.5,
                    1.0..=200.0,
                    " s",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-transition-layers"),
                    &t!("panels-transition-layers-hint"),
                );
                num(
                    self,
                    ui,
                    "print",
                    "transition_layers",
                    None,
                    e.transition_layers as f64,
                    0.2,
                    0.0..=50.0,
                    "",
                );
                ui.end_row();
                row_label(ui, look, &t!("panels-light-power"), &t!("panels-uv-pwm"));
                num(
                    self,
                    ui,
                    "print",
                    "light_pwm",
                    None,
                    e.light_pwm as f64,
                    1.0,
                    1.0..=255.0,
                    "",
                );
                ui.end_row();
            });
        ui.label(
            RichText::new(t!("panels-exposure-depends-on-your-bottle"))
                .small()
                .color(look.pal.text_faint),
        );
        self.preset_row(ui, look, Kind::Exposure, "exposure", &[]);
        widgets::section(ui, look, &t!("panels-price"));
        self.resin_price_editor(ui, look);
        if !mine_first {
            self.my_resin_section(ui, look);
        }
    }

    /// Price of the resin: amount, per kilogram or litre, currency, density. Saved with
    /// "Save as my resin", so the resin file carries it.
    pub(crate) fn resin_price_editor(&mut self, ui: &mut Ui, look: &Look) {
        let c = self.doc().settings.print.cost;
        egui::Grid::new("resin-price")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(ui, look, &t!("panels-price"), &t!("panels-price-hint"));
                ui.horizontal(|ui| {
                    num(
                        self,
                        ui,
                        "print",
                        "resin_price",
                        None,
                        c.resin_price as f64,
                        0.1,
                        0.0..=1_000_000.0,
                        "",
                    );
                    let key = "print.currency";
                    let mut cur = self
                        .text_edit
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| c.currency.to_string());
                    let r = ui.add(
                        TextEdit::singleline(&mut cur)
                            .desired_width(44.0)
                            .hint_text("$"),
                    );
                    if r.changed() {
                        self.text_edit.insert(key.into(), cur.clone());
                    }
                    if r.lost_focus() {
                        self.text_edit.remove(key);
                        if cur.trim() != c.currency.as_str() {
                            self.run(&format!(
                                "print.set currency={}",
                                copal_core::script::quote(cur.trim())
                            ));
                        }
                    }
                    ui.label(RichText::new(t!("panels-per")).color(look.pal.text_weak));
                    for (unit, name, hint) in [
                        (
                            copal_core::presets::PriceUnit::Kg,
                            "kg".to_string(),
                            t!("panels-price-of-a-kilogram"),
                        ),
                        (
                            copal_core::presets::PriceUnit::Liter,
                            t!("panels-litre"),
                            t!("panels-price-of-a-litre"),
                        ),
                    ] {
                        if tab_button(ui, look, c.price_per == unit, &name, false)
                            .on_hover_text(hint)
                            .clicked()
                            && c.price_per != unit
                        {
                            let v = if unit == copal_core::presets::PriceUnit::Kg {
                                "kg"
                            } else {
                                "l"
                            };
                            self.run(&format!("print.set price_per={v}"));
                        }
                    }
                });
                ui.end_row();
                row_label(ui, look, &t!("panels-density"), &t!("panels-density-hint"));
                num(
                    self,
                    ui,
                    "print",
                    "resin_density_g_ml",
                    None,
                    c.resin_density_g_ml as f64,
                    0.01,
                    0.5..=3.0,
                    " g/ml",
                );
                ui.end_row();
            });
    }

    fn print_tab(&mut self, ui: &mut Ui, look: &Look) {
        let m = self.doc().settings.print.motion;
        // With no printer chosen yet, the way to add one comes first.
        let mine_first = self.doc().printer.is_none();
        if mine_first {
            self.my_printer_section(ui, look);
        }
        widgets::section(ui, look, &t!("panels-anti-aliasing"));
        let mut aa = m.anti_aliasing;
        egui::ComboBox::from_id_salt("aa")
            .selected_text(if aa <= 1 {
                t!("off")
            } else {
                format!("{aa}×")
            })
            .show_ui(ui, |ui| {
                for v in [1u8, 2, 4, 8] {
                    ui.selectable_value(
                        &mut aa,
                        v,
                        if v == 1 { t!("off") } else { format!("{v}×") },
                    );
                }
            });
        if aa != m.anti_aliasing {
            self.run(&format!("print.set anti_aliasing={aa}"));
        }
        for (title, bottom) in [
            (t!("panels-bottom-layers-lift-and-retract"), true),
            (t!("panels-normal-layers-lift-and-retract"), false),
        ] {
            widgets::section(ui, look, &title);
            let p = if bottom { "bottom_" } else { "" };
            let (lift, lift_v, ret, ret_v, rest_e, rest_r) = if bottom {
                (
                    m.bottom_lift_mm,
                    m.bottom_lift_speed,
                    m.bottom_retract_mm,
                    m.bottom_retract_speed,
                    m.bottom_rest_after_exposure_s,
                    m.bottom_rest_after_retract_s,
                )
            } else {
                (
                    m.lift_mm,
                    m.lift_speed,
                    m.retract_mm,
                    m.retract_speed,
                    m.rest_after_exposure_s,
                    m.rest_after_retract_s,
                )
            };
            egui::Grid::new(("motion", bottom))
                .num_columns(3)
                .spacing([6.0, 6.0])
                .show(ui, |ui| {
                    ui.label("");
                    ui.label(
                        RichText::new(t!("panels-stage-1"))
                            .small()
                            .color(look.pal.text_faint),
                    );
                    ui.label(
                        RichText::new(t!("panels-stage-2"))
                            .small()
                            .color(look.pal.text_faint),
                    );
                    ui.end_row();
                    for (label, key, pair, speed, suffix) in [
                        (t!("panels-lift"), "lift_mm", lift, 0.1, " mm"),
                        (
                            t!("panels-lift-speed"),
                            "lift_speed",
                            lift_v,
                            1.0,
                            " mm/min",
                        ),
                        (t!("panels-retract"), "retract_mm", ret, 0.1, " mm"),
                        (
                            t!("panels-retract-speed"),
                            "retract_speed",
                            ret_v,
                            1.0,
                            " mm/min",
                        ),
                    ] {
                        row_label(ui, look, &label, &t!("panels-two-stage-moves"));
                        let k = format!("{p}{key}");
                        for i in 0..2 {
                            num(
                                self,
                                ui,
                                "print",
                                &k,
                                Some((i, pair)),
                                pair[i] as f64,
                                speed,
                                0.0..=1000.0,
                                suffix,
                            );
                        }
                        ui.end_row();
                    }
                });
            egui::Grid::new(("rest", bottom))
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    row_label(
                        ui,
                        look,
                        &t!("panels-wait-after-exposure"),
                        &t!("panels-pause-before-the-plate-lifts"),
                    );
                    num(
                        self,
                        ui,
                        "print",
                        &format!("{p}rest_after_exposure_s"),
                        None,
                        rest_e as f64,
                        0.05,
                        0.0..=60.0,
                        " s",
                    );
                    ui.end_row();
                    row_label(
                        ui,
                        look,
                        &t!("panels-wait-after-retract"),
                        &t!("panels-pause-before-the-next-exposure"),
                    );
                    num(
                        self,
                        ui,
                        "print",
                        &format!("{p}rest_after_retract_s"),
                        None,
                        rest_r as f64,
                        0.05,
                        0.0..=60.0,
                        " s",
                    );
                    ui.end_row();
                });
        }
        self.preset_row(ui, look, Kind::Motion, "motion", &[]);
        widgets::section(ui, look, &t!("printer"));
        if let Some(p) = self
            .doc()
            .printer
            .as_deref()
            .and_then(|id| library().printer(id).cloned())
        {
            let px = p.pixel_mm();
            for line in [
                t!(
                    "panels-printer-screen",
                    "w" => p.screen.resolution[0].to_string(),
                    "h" => p.screen.resolution[1].to_string(),
                    "pw" => format!("{:.1}", px[0] * 1000.0),
                    "ph" => format!("{:.1}", px[1] * 1000.0),
                ),
                t!(
                    "panels-build-volume-line",
                    "x" => format!("{:.1}", p.screen.size_mm[0]),
                    "y" => format!("{:.1}", p.screen.size_mm[1]),
                    "z" => format!("{:.0}", p.build.height_mm),
                ),
                t!(
                    "panels-file-line",
                    "format" => p.file.format.to_string(),
                    "version" => p.file.format_version.to_string(),
                ),
            ] {
                ui.label(RichText::new(line).small().color(look.pal.text_weak));
            }
            if let Some(source) = p.sources.get("values") {
                ui.label(
                    RichText::new(t!("panels-source-line", "source" => source.clone()))
                        .small()
                        .color(look.pal.text_faint),
                );
            }
        }
        if !mine_first {
            self.my_printer_section(ui, look);
        }
    }

    fn layout_tab(&mut self, ui: &mut Ui, look: &Look) {
        let l = self.doc().settings.layout;
        widgets::section(ui, look, &t!("panels-moving-models"));
        check(
            self,
            ui,
            "layout",
            "keep_on_plate",
            l.keep_on_plate,
            &t!("panels-keep-models-on-the-plate"),
            &t!("panels-keep-models-on-the-plate-hint"),
        );
        egui::Grid::new("layout")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(ui, look, &t!("panels-spacing"), &t!("panels-spacing-hint"));
                num(
                    self,
                    ui,
                    "layout",
                    "arrange_spacing_mm",
                    None,
                    l.arrange_spacing_mm as f64,
                    0.1,
                    0.0..=50.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-move-snap"),
                    &t!("panels-move-snap-hint"),
                );
                num(
                    self,
                    ui,
                    "layout",
                    "move_snap_mm",
                    None,
                    l.move_snap_mm as f64,
                    0.1,
                    0.0..=50.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-rotate-snap"),
                    &t!("panels-rotate-snap-hint"),
                );
                num(
                    self,
                    ui,
                    "layout",
                    "rotate_snap_deg",
                    None,
                    l.rotate_snap_deg as f64,
                    0.5,
                    0.0..=90.0,
                    "°",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-scale-snap"),
                    &t!("panels-scale-snap-hint"),
                );
                num(
                    self,
                    ui,
                    "layout",
                    "scale_snap_percent",
                    None,
                    l.scale_snap_percent as f64,
                    0.5,
                    0.0..=100.0,
                    " %",
                );
                ui.end_row();
            });
        widgets::section(ui, look, &t!("panels-handles"));
        let mut s = self.settings.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("panels-gizmo-size")).color(look.pal.text_weak));
            let (lo, hi) = copal_core::settings::GIZMO_SIZES;
            ui.add(egui::Slider::new(&mut s.gizmo_size, lo..=hi).step_by(0.1));
        });
        self.set_settings(s);
        self.preset_row(ui, look, Kind::Layout, "layout", &[]);
    }

    fn supports_tab(&mut self, ui: &mut Ui, look: &Look) {
        let s = self.doc().settings.supports;
        ui.label(
            RichText::new(t!("panels-used-by-automatic-and-manual-supports"))
                .small()
                .color(look.pal.text_faint),
        );
        widgets::section(ui, look, &t!("panels-level"));
        let level = copal_core::supports::SupportLevel::ALL
            .iter()
            .position(|l| *l == s.level);
        if let Some(i) = widgets::choice_row(ui, look, &crate::prep::levels(), level)
            && copal_core::supports::SupportLevel::ALL[i] != s.level
        {
            self.set_support_level(copal_core::supports::SupportLevel::ALL[i]);
        }
        widgets::section(ui, look, &t!("panels-shape"));
        use copal_core::presets::TipShape;
        let shape = match s.tip_shape {
            TipShape::Sphere => 0,
            TipShape::Cone => 1,
        };
        if let Some(i) = widgets::choice_row(
            ui,
            look,
            &[
                (t!("panels-round-tip"), t!("panels-round-tip-hint")),
                (t!("panels-flat-tip"), t!("panels-flat-tip-hint")),
            ],
            Some(shape),
        ) {
            let want = if i == 0 {
                TipShape::Sphere
            } else {
                TipShape::Cone
            };
            if want != s.tip_shape {
                self.run(&format!("supports.set tip_shape={}", want.name()));
            }
        }
        egui::Grid::new("supports")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                for (label, key, v, hint, low) in [
                    (
                        t!("panels-tip-diameter"),
                        "tip_diameter_mm",
                        s.tip_diameter_mm,
                        t!("panels-tip-diameter-hint"),
                        0.05,
                    ),
                    (
                        t!("panels-tip-length"),
                        "tip_length_mm",
                        s.tip_length_mm,
                        t!("panels-tip-length-hint"),
                        0.05,
                    ),
                    (
                        t!("panels-tip-depth"),
                        "tip_embed_mm",
                        s.tip_embed_mm,
                        t!("panels-tip-depth-hint"),
                        0.0,
                    ),
                    (
                        t!("panels-break-point"),
                        "tip_break_mm",
                        s.tip_break_mm,
                        t!("panels-break-point-hint"),
                        0.0,
                    ),
                    (
                        t!("panels-diameter"),
                        "diameter_mm",
                        s.diameter_mm,
                        t!("panels-diameter-hint"),
                        0.05,
                    ),
                    (
                        t!("panels-body-at-the-foot"),
                        "body_base_diameter_mm",
                        s.body_base_diameter_mm,
                        t!("panels-body-at-the-foot-hint"),
                        0.05,
                    ),
                    (
                        t!("panels-foot-diameter"),
                        "base_diameter_mm",
                        s.base_diameter_mm,
                        t!("panels-foot-diameter-hint"),
                        0.05,
                    ),
                    (
                        t!("panels-foot-height"),
                        "base_height_mm",
                        s.base_height_mm,
                        t!("panels-foot-height-hint"),
                        0.0,
                    ),
                ] {
                    row_label(ui, look, &label, &hint);
                    num(
                        self,
                        ui,
                        "supports",
                        key,
                        None,
                        v as f64,
                        0.01,
                        low..=10.0,
                        " mm",
                    );
                    ui.end_row();
                }
            });
        // A wider body at the foot has to keep clear of the model again.
        let foot = s.body_base_diameter_mm;
        if self
            .prep
            .foot_diameter_seen
            .is_some_and(|seen| seen != foot)
        {
            self.regenerate_supports();
        }
        self.prep.foot_diameter_seen = Some(foot);
        widgets::section(ui, look, &t!("panels-placement"));
        egui::Grid::new("supports2")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(
                    ui,
                    look,
                    &t!("panels-overhang-angle"),
                    &t!("panels-overhang-angle-hint"),
                );
                num(
                    self,
                    ui,
                    "supports",
                    "overhang_angle_deg",
                    None,
                    s.overhang_angle_deg as f64,
                    0.5,
                    0.0..=89.0,
                    "°",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-density"),
                    &t!("panels-density-supports-hint"),
                );
                num(
                    self,
                    ui,
                    "supports",
                    "density",
                    None,
                    s.density as f64,
                    0.02,
                    0.1..=5.0,
                    "×",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-safe-distance"),
                    &t!("panels-safe-distance-hint"),
                );
                num(
                    self,
                    ui,
                    "supports",
                    "safe_distance_mm",
                    None,
                    s.safe_distance_mm as f64,
                    0.05,
                    0.0..=10.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-lift-height"),
                    &t!("panels-lift-height-hint"),
                );
                num(
                    self,
                    ui,
                    "supports",
                    "lift_height_mm",
                    None,
                    s.lift_height_mm as f64,
                    0.1,
                    0.0..=50.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-brace-spacing"),
                    &t!("panels-brace-spacing-hint"),
                );
                num(
                    self,
                    ui,
                    "supports",
                    "bracing_spacing_mm",
                    None,
                    s.bracing_spacing_mm as f64,
                    0.1,
                    1.0..=50.0,
                    " mm",
                );
                ui.end_row();
            });
        check(
            self,
            ui,
            "supports",
            "auto_bracing",
            s.auto_bracing,
            &t!("panels-brace-automatic-supports"),
            &t!("panels-brace-automatic-supports-hint"),
        );
        check(
            self,
            ui,
            "supports",
            "manual_bracing",
            s.manual_bracing,
            &t!("panels-brace-supports-added-by-hand"),
            &t!("panels-brace-supports-added-by-hand-hint"),
        );
        check(
            self,
            ui,
            "supports",
            "auto_parent",
            s.auto_parent,
            &t!("panels-let-close-supports-share-a-trunk"),
            &t!("panels-let-close-supports-share-a-trunk-hint"),
        );
        check(
            self,
            ui,
            "supports",
            "support_islands",
            s.support_islands,
            &t!("panels-support-islands"),
            &t!("panels-support-islands-hint"),
        );
        widgets::section(ui, look, &t!("panels-base"));
        let base = self.base_choice();
        if let Some(i) = widgets::choice_row(ui, look, &crate::prep::bases(), Some(base))
            && i != base
        {
            self.set_base(i);
        }
        // Thickness and margin only mean something for a raft.
        egui::Grid::new("raft")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                if base != 0 {
                    return;
                }
                row_label(ui, look, &t!("panels-thickness"), "");
                num(
                    self,
                    ui,
                    "supports",
                    "raft_thickness_mm",
                    None,
                    s.raft_thickness_mm as f64,
                    0.05,
                    0.1..=10.0,
                    " mm",
                );
                ui.end_row();
                row_label(ui, look, &t!("panels-margin"), &t!("panels-margin-hint"));
                num(
                    self,
                    ui,
                    "supports",
                    "raft_margin_mm",
                    None,
                    s.raft_margin_mm as f64,
                    0.1,
                    0.0..=20.0,
                    " mm",
                );
                ui.end_row();
            });
        self.preset_row(ui, look, Kind::Supports, "supports", &[]);
    }

    fn hollow_tab(&mut self, ui: &mut Ui, look: &Look) {
        let h = self.doc().settings.hollow;
        ui.label(
            RichText::new(t!("panels-used-by-hollow-and-the-drain-holes"))
                .small()
                .color(look.pal.text_faint),
        );
        widgets::section(ui, look, &t!("panels-walls"));
        egui::Grid::new("hollow")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(ui, look, &t!("panels-wall-thickness"), "");
                num(
                    self,
                    ui,
                    "hollow",
                    "wall_thickness_mm",
                    None,
                    h.wall_thickness_mm as f64,
                    0.05,
                    0.5..=20.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-precision"),
                    &t!("panels-precision-hint"),
                );
                num(
                    self,
                    ui,
                    "hollow",
                    "voxel_mm",
                    None,
                    h.voxel_mm as f64,
                    0.01,
                    0.05..=5.0,
                    " mm",
                );
                ui.end_row();
                row_label(
                    ui,
                    look,
                    &t!("panels-fill-pockets-under"),
                    &t!("panels-fill-pockets-under-hint"),
                );
                num(
                    self,
                    ui,
                    "hollow",
                    "min_pocket_mm3",
                    None,
                    h.min_pocket_mm3 as f64,
                    1.0,
                    0.0..=5000.0,
                    " mm³",
                );
                ui.end_row();
            });
        widgets::section(ui, look, &t!("panels-drain-holes"));
        egui::Grid::new("holes")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                row_label(ui, look, &t!("panels-diameter"), "");
                num(
                    self,
                    ui,
                    "hollow",
                    "drain_hole_diameter_mm",
                    None,
                    h.drain_hole_diameter_mm as f64,
                    0.05,
                    0.5..=20.0,
                    " mm",
                );
                ui.end_row();
                row_label(ui, look, &t!("panels-depth"), &t!("panels-depth-hint"));
                num(
                    self,
                    ui,
                    "hollow",
                    "drain_hole_depth_mm",
                    None,
                    h.drain_hole_depth_mm as f64,
                    0.05,
                    0.5..=30.0,
                    " mm",
                );
                ui.end_row();
            });
        self.preset_row(ui, look, Kind::Hollow, "hollow", &[]);
    }

    /// Transform fields of the selected object.
    pub fn inspector(&mut self, ui: &mut Ui, look: &Look) {
        let Some(id) = self.selected else {
            ui.label(
                RichText::new(t!("panels-select-an-object-to-see-its-settings"))
                    .color(look.pal.text_faint),
            );
            widgets::section(ui, look, &t!("panels-objects"));
            self.scene_list(ui, look);
            return;
        };
        let Some(obj) = self.doc().object(id).cloned() else {
            return;
        };
        let mut name = obj.name.clone();
        let mut t = obj.transform;
        let local = obj.mesh.bounds().map(|b| b.size()).unwrap_or_default();
        let size = obj.world_bounds().map(|b| b.size()).unwrap_or_default();
        let tris = obj.mesh.triangle_count();
        let r = ui.add(TextEdit::singleline(&mut name).font(egui::TextStyle::Heading));
        if r.lost_focus() && name.trim() != obj.name && !name.trim().is_empty() {
            self.run(&format!(
                "object.rename id={id} name={}",
                quote(name.trim())
            ));
        }
        ui.label(
            RichText::new(t!(
                "panels-object-size-line",
                "x" => format!("{:.2}", size.x),
                "y" => format!("{:.2}", size.y),
                "z" => format!("{:.2}", size.z),
                "tris" => tris.to_string(),
            ))
            .small()
            .color(look.pal.text_weak),
        );
        ui.add_space(4.0);
        let mut changed = false;
        let mut active = false;
        let mut dims = local * t.scale.abs();
        let mut dims_changed = None;
        egui::Grid::new("transform")
            .num_columns(4)
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                let mut row = |ui: &mut Ui,
                               label: &str,
                               v: &mut glam::Vec3,
                               speed: f64,
                               suffix: &str,
                               which: u8| {
                    ui.label(RichText::new(label).color(look.pal.text_weak));
                    for (i, (axis, value)) in [("X", &mut v.x), ("Y", &mut v.y), ("Z", &mut v.z)]
                        .into_iter()
                        .enumerate()
                    {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            ui.label(RichText::new(axis).small().color(AXIS_COLORS[i]));
                            let r = ui.add(
                                DragValue::new(value)
                                    .speed(speed)
                                    .max_decimals(2)
                                    .suffix(suffix),
                            );
                            if r.changed() {
                                changed = true;
                                if which == 3 {
                                    dims_changed = Some(i);
                                }
                            }
                            active |= r.dragged() || r.has_focus();
                        });
                    }
                    ui.end_row();
                };
                row(
                    ui,
                    &t!("panels-position"),
                    &mut t.translation,
                    0.5,
                    " mm",
                    0,
                );
                row(ui, &t!("panels-rotation"), &mut t.rotation_deg, 1.0, "°", 1);
                row(ui, &t!("panels-scale"), &mut t.scale, 0.01, "", 2);
                row(ui, &t!("panels-size"), &mut dims, 0.5, " mm", 3);
            });
        if let Some(i) = dims_changed
            && local[i] > 1e-6
        {
            let sign = if t.scale[i] < 0.0 { -1.0 } else { 1.0 };
            t.scale[i] = sign * (dims[i].max(0.01) / local[i]);
        }
        let mut uniform = ui.memory(|m| {
            m.data
                .get_temp::<bool>(Id::unique("uniform-size"))
                .unwrap_or(true)
        });
        if ui
            .checkbox(&mut uniform, t!("panels-keep-proportions"))
            .changed()
        {
            ui.memory_mut(|m| m.data.insert_temp(Id::unique("uniform-size"), uniform));
        }
        if uniform && let Some(i) = dims_changed {
            let f = t.scale[i].abs() / obj.transform.scale[i].abs().max(1e-6);
            for k in 0..3 {
                if k != i {
                    t.scale[k] = obj.transform.scale[k] * f;
                }
            }
        }
        if changed {
            if self.editing.map(|(e, _)| e) != Some(id) {
                let original = self
                    .doc()
                    .object(id)
                    .map(|o| o.transform)
                    .unwrap_or_default();
                self.editing = Some((id, original));
            }
            for k in 0..3 {
                if t.scale[k].abs() < 0.001 {
                    t.scale[k] = 0.001f32.copysign(t.scale[k]);
                }
            }
            self.preview_transform(id, t);
        }
        if !active && let Some((eid, original)) = self.editing.take() {
            self.commit_transform(eid, original);
        }
        widgets::section(ui, look, &t!("panels-objects"));
        self.scene_list(ui, look);
    }

    // --------------------------------------------------------------------------- bottom

    pub fn status_line(&self, ui: &mut Ui, look: &Look) {
        let doc = self.doc();
        let lib = library();
        let e = doc.settings.print.exposure;
        let printer = doc
            .printer
            .as_deref()
            .and_then(|p| lib.printer(p))
            .map(|p| p.model.clone())
            .unwrap_or(t!("panels-no-printer"));
        let resin = doc
            .resin
            .as_deref()
            .and_then(|r| lib.resin(r))
            .map(|r| r.name.clone())
            .unwrap_or(t!("panels-no-resin"));
        let file = self
            .session()
            .path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| t!("panels-not-saved"));
        let dirty = if self.session().is_dirty() {
            " •"
        } else {
            ""
        };
        let layers = doc
            .bounds()
            .map(|b| (b.max.z.max(0.0) / e.layer_height_mm + 0.5).floor() as u32)
            .unwrap_or(0);
        ui.label(
            RichText::new(format!("Copal {}", copal_core::VERSION))
                .small()
                .color(look.pal.accent_text),
        );
        ui.label(
            RichText::new(t!(
                "panels-status-line",
                "printer" => printer,
                "resin" => resin,
                "height" => e.layer_height_mm.to_string(),
                "exposure" => e.exposure_s.to_string(),
                "layers" => layers.to_string(),
                "time" => format_duration(doc.settings.print.estimate_time_s(layers) as f64),
                "file" => file,
                "dirty" => dirty,
            ))
            .small()
            .color(look.pal.text_faint),
        );
    }

    /// The console: a terminal-like log with the input line right after the last output line.
    pub fn console_panel(&mut self, ui: &mut Ui, look: &Look) {
        let p = look.pal;
        let font = FontId::monospace(13.0);
        ui.set_clip_rect(ui.max_rect());
        ui.spacing_mut().item_spacing.y = 2.0;
        let id = Id::unique("copal-console-input");
        if self.console_focused {
            let (up, down, tab) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Tab),
                )
            });
            if up || down {
                self.browse_history(up);
                move_cursor_to_end(ui, id, &self.console_input);
            }
            if tab {
                self.complete();
                move_cursor_to_end(ui, id, &self.console_input);
            }
        }
        let place = self.prompt_place();
        let console = &self.console;
        let input = &mut self.console_input;
        let r = ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (kind, text) in console {
                    match kind {
                        LineKind::Input { prompt } => {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                prompt_labels(ui, look, prompt, &font);
                                ui.label(RichText::new(text).font(font.clone()).color(p.term_fg));
                            });
                        }
                        LineKind::Info => {
                            let color = if look.art() { p.text_weak } else { p.term_fg };
                            ui.label(RichText::new(text).font(font.clone()).color(color));
                        }
                        LineKind::Error => {
                            ui.label(RichText::new(text).font(font.clone()).color(p.term_error));
                        }
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    prompt_labels(ui, look, &place, &font);
                    ui.add(
                        TextEdit::singleline(input)
                            .id(id)
                            .font(font.clone())
                            .text_color(p.term_fg)
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .lock_focus(true)
                            .hint_text(RichText::new("help").font(font.clone()).color(p.text_faint))
                            .desired_width(f32::INFINITY),
                    )
                })
                .inner
            })
            .inner;
        if ui.rect_contains_pointer(ui.max_rect()) && ui.input(|i| i.pointer.primary_clicked()) {
            r.request_focus();
        }
        if std::mem::take(&mut self.focus_console) {
            r.request_focus();
        }
        self.console_focused = r.has_focus();
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            let line = std::mem::take(&mut self.console_input);
            if !line.trim().is_empty() && self.typed.last() != Some(&line) {
                self.typed.push(line.clone());
            }
            self.typed_pos = None;
            self.run(&line);
            r.request_focus();
        }
    }

    fn browse_history(&mut self, older: bool) {
        if self.typed.is_empty() {
            return;
        }
        let last = self.typed.len() - 1;
        self.typed_pos = match (self.typed_pos, older) {
            (None, true) => Some(last),
            (None, false) => None,
            (Some(0), true) => Some(0),
            (Some(i), true) => Some(i - 1),
            (Some(i), false) if i >= last => None,
            (Some(i), false) => Some(i + 1),
        };
        self.console_input = self
            .typed_pos
            .map(|i| self.typed[i].clone())
            .unwrap_or_default();
    }

    /// Bash-style Tab: complete a unique match, otherwise list the options.
    fn complete(&mut self) {
        let input = self.console_input.clone();
        let word_start = input.rfind(' ').map(|i| i + 1).unwrap_or(0);
        let mut options = self.shell.complete(&input);
        if !input.contains(' ') {
            options.extend(
                APP_COMMANDS
                    .iter()
                    .filter(|c| c.starts_with(&input))
                    .map(|c| c.to_string()),
            );
            options.sort();
        } else {
            options.extend(crate::workspace::app_arguments(&input));
        }
        match options.len() {
            0 => {}
            1 => {
                let space = if options[0].ends_with('=') { "" } else { " " };
                self.console_input = format!("{}{}{space}", &input[..word_start], options[0]);
            }
            _ => {
                let common = options.iter().skip(1).fold(options[0].clone(), |acc, o| {
                    acc.chars()
                        .zip(o.chars())
                        .take_while(|(a, b)| a == b)
                        .map(|(a, _)| a)
                        .collect()
                });
                self.console_input = format!("{}{common}", &input[..word_start]);
                let prompt = self.prompt_place();
                self.log(LineKind::Input { prompt }, input);
                self.log(LineKind::Info, options.join("   "));
            }
        }
    }

    // --------------------------------------------------------------------------- windows

    /// The settings window. Changes apply at once and are saved.
    pub fn settings_window(&mut self, ctx: &egui::Context, look: &Look) {
        let mut open = self.show_settings;
        let mut s: Settings = self.settings.clone();
        egui::Window::new(t!("settings"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([430.0, 760.0])
            .show(ctx, |ui| {
                fn check(ui: &mut Ui, label: &str, hint: &str, v: &mut bool) {
                    ui.checkbox(v, label).on_hover_text(hint);
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    widgets::section(ui, look, &t!("panels-look"));
                    ui.radio_value(
                        &mut s.theme,
                        ThemeStyle::Default,
                        t!("panels-theme-default"),
                    );
                    ui.radio_value(&mut s.theme, ThemeStyle::Art, t!("panels-theme-art"));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut s.mode, ColorMode::Dark, t!("panels-dark"));
                        ui.radio_value(&mut s.mode, ColorMode::Light, t!("panels-light"));
                    });
                    ui.label(t!("language"));
                    ui.horizontal(|ui| {
                        for (lang, id) in [
                            (Language::Auto, "language-auto"),
                            (Language::En, "language-en"),
                            (Language::Ru, "language-ru"),
                        ] {
                            ui.radio_value(&mut s.language, lang, t!(id));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-interface-size"));
                        ui.add(egui::Slider::new(&mut s.ui_scale, 0.7..=2.0).step_by(0.05));
                    });

                    widgets::section(ui, look, &t!("panels-3d-view"));
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-gizmo-size"));
                        let (lo, hi) = copal_core::settings::GIZMO_SIZES;
                        ui.add(egui::Slider::new(&mut s.gizmo_size, lo..=hi).step_by(0.1));
                    });
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-turn-speed"));
                        ui.add(egui::Slider::new(&mut s.orbit_speed, 0.3..=3.0).step_by(0.1));
                    });
                    check(
                        ui,
                        &t!("panels-grid-on-the-plate"),
                        &t!("panels-grid-on-the-plate-hint"),
                        &mut s.show_grid,
                    );
                    check(
                        ui,
                        &t!("panels-build-volume"),
                        &t!("panels-build-volume-hint"),
                        &mut s.show_build_volume,
                    );
                    check(
                        ui,
                        &t!("panels-color-overhangs"),
                        &t!("panels-color-overhangs-hint"),
                        &mut s.show_overhangs,
                    );
                    check(
                        ui,
                        &t!("panels-from-below-only-the-base-outline"),
                        &t!("panels-from-below-only-the-base-outline-hint"),
                        &mut s.outline_below_plate,
                    );
                    check(
                        ui,
                        &t!("panels-turn-the-view-the-other-way"),
                        &t!("panels-turn-the-view-the-other-way-hint"),
                        &mut s.invert_orbit,
                    );
                    check(
                        ui,
                        &t!("panels-wheel-up-zooms-out"),
                        &t!("panels-wheel-up-zooms-out-hint"),
                        &mut s.invert_zoom,
                    );

                    widgets::section(ui, look, &t!("panels-prepare"));
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-support-level-of-a-new-project"));
                        let names = crate::prep::levels();
                        for (i, level) in copal_core::supports::SupportLevel::ALL
                            .into_iter()
                            .enumerate()
                        {
                            ui.radio_value(&mut s.default_support_level, level, names[i].0.clone());
                        }
                    });
                    check(
                        ui,
                        &t!("panels-check-islands-after-adding-supports"),
                        &t!("panels-check-islands-after-adding-supports-hint"),
                        &mut s.check_islands_after_supports,
                    );

                    widgets::section(ui, look, &t!("panels-files"));
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-autosave-every"));
                        ui.add(
                            egui::Slider::new(&mut s.autosave_minutes, 0..=120)
                                .suffix(t!("panels-min-short")),
                        );
                    });
                    ui.label(
                        RichText::new(t!("panels-autosave-copy"))
                            .small()
                            .color(look.pal.text_faint),
                    );
                    check(
                        ui,
                        &t!("panels-remember-the-last-folder"),
                        &t!("panels-remember-the-last-folder-hint"),
                        &mut s.remember_last_folder,
                    );
                    check(
                        ui,
                        &t!("panels-ask-before-overwriting"),
                        &t!("panels-ask-before-overwriting-hint"),
                        &mut s.export_ask_overwrite,
                    );

                    widgets::section(ui, look, &t!("panels-print-history-and-slicing"));
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-exports-kept-in-the-history"));
                        ui.add(
                            egui::Slider::new(&mut s.history_limit, 0..=2000)
                                .suffix(format!(" {}", t!("panels-zero-means-all"))),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-threads-for-slicing"));
                        ui.add(
                            egui::Slider::new(&mut s.slice_threads, 0..=64)
                                .suffix(format!(" {}", t!("panels-zero-means-all"))),
                        );
                    });
                    ui.label(
                        RichText::new(t!("panels-threads-apply-from-the-next-start"))
                            .small()
                            .color(look.pal.text_faint),
                    );

                    widgets::section(ui, look, &t!("console"));
                    ui.horizontal(|ui| {
                        ui.label(t!("panels-lines-kept"));
                        ui.add(egui::Slider::new(&mut s.console_lines, 100..=10_000));
                    });

                    widgets::section(ui, look, &t!("panels-keyboard"));
                    if widgets::button(ui, look, ButtonKind::Normal, t!("panels-show-shortcuts"))
                        .on_hover_text(t!("panels-show-shortcuts-hint"))
                        .clicked()
                    {
                        self.show_hotkeys = true;
                    }
                    ui.add_space(8.0);
                    let where_ = Settings::path()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    ui.label(
                        RichText::new(t!("panels-saved-to", "path" => where_))
                            .small()
                            .color(look.pal.text_faint),
                    );
                    ui.label(
                        RichText::new(t!("panels-also-settings-in-the-console"))
                            .small()
                            .color(look.pal.text_faint),
                    );
                });
            });
        self.show_settings = open;
        self.set_settings(s);
    }

    /// What the last export will take: shown when slicing ends.
    pub fn summary_window(&mut self, ctx: &egui::Context, look: &Look) {
        if !self.show_summary {
            return;
        }
        let Some(Ok(r)) = self.last_export.clone() else {
            self.show_summary = false;
            return;
        };
        let cost = self.doc().settings.print.cost;
        let mut open = true;
        let mut close = false;
        let mut history = false;
        egui::Window::new(t!("panels-ready-to-print"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                let name = r
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                ui.label(RichText::new(name).strong().color(look.pal.text));
                ui.label(
                    RichText::new(
                        r.path
                            .parent()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    )
                    .small()
                    .color(look.pal.text_faint),
                );
                ui.add_space(6.0);
                let big = |t: String| RichText::new(t).size(17.0).color(look.pal.accent_text);
                egui::Grid::new("summary")
                    .num_columns(2)
                    .spacing([24.0, 8.0])
                    .show(ui, |ui| {
                        row_label(
                            ui,
                            look,
                            &t!("panels-print-time"),
                            &t!("panels-print-time-hint"),
                        );
                        ui.label(big(format_duration(r.print_time_s as f64)));
                        ui.end_row();
                        row_label(ui, look, &t!("layers"), "");
                        ui.label(big(t!(
                            "panels-layers-high",
                            "layers" => r.layers.to_string(),
                            "height" => format!("{:.1}", r.height_mm),
                        )));
                        ui.end_row();
                        row_label(ui, look, &t!("resin"), &t!("panels-resin-hint"));
                        ui.label(big(format!("{:.1} ml", r.volume_ml)));
                        ui.end_row();
                        row_label(ui, look, &t!("panels-weight"), &t!("panels-weight-hint"));
                        ui.label(big(format!("{:.0} g", cost.weight_g(r.volume_ml))));
                        ui.end_row();
                        row_label(
                            ui,
                            look,
                            &t!("panels-price"),
                            &t!("panels-price-summary-hint"),
                        );
                        match cost.price(r.volume_ml) {
                            Some(p) => ui.label(big(format!(
                                "≈ {p:.2} {}",
                                widgets::currency_text(ui.ctx(), cost.currency.as_str())
                            ))),
                            None => ui.label(
                                RichText::new(t!("panels-type-the-resin-price-below"))
                                    .color(look.pal.text_faint),
                            ),
                        };
                        ui.end_row();
                    });
                ui.add_space(4.0);
                egui::CollapsingHeader::new(
                    RichText::new(t!("panels-resin-price")).color(look.pal.text_weak),
                )
                .default_open(cost.resin_price <= 0.0)
                .show(ui, |ui| self.resin_price_editor(ui, look));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, look, ButtonKind::Primary, t!("ok")).clicked() {
                        close = true;
                    }
                    if widgets::button(ui, look, ButtonKind::Normal, t!("panels-print-history"))
                        .on_hover_text(t!("panels-print-history-hint"))
                        .clicked()
                    {
                        history = true;
                        close = true;
                    }
                });
            });
        if history {
            self.show_history = true;
        }
        self.show_summary = open && !close;
    }

    /// The print history: every export with its settings, a picture, a rating and the project
    /// as it was sliced.
    pub fn history_window(&mut self, ctx: &egui::Context, look: &Look) {
        if !self.show_history {
            return;
        }
        let Some(h) = self.shell.history.clone() else {
            self.show_history = false;
            return;
        };
        let mut open = true;
        let list = h.list();
        let mut actions: Vec<(
            String,
            &'static str,
            Option<copal_core::prints::PrintRecord>,
        )> = Vec::new();
        egui::Window::new(t!("panels-print-history"))
            .open(&mut open)
            .default_size([620.0, 520.0])
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(t!(
                        "panels-exports-line",
                        "n" => list.len().to_string(),
                        "dir" => h.dir.display().to_string(),
                    ))
                    .small()
                    .color(look.pal.text_faint),
                );
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if list.is_empty() {
                        ui.label(RichText::new(t!("panels-nothing-yet-every-export-lands-here")).color(look.pal.text_faint));
                    }
                    for r in &list {
                        ui.separator();
                        ui.horizontal(|ui| {
                            let tex = self.history_textures.get(&r.id).cloned().or_else(|| {
                                let path = h.preview_path(&r.id)?;
                                let bytes = std::fs::read(path).ok()?;
                                let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
                                let size = [img.width() as usize, img.height() as usize];
                                let ci = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
                                let t = ctx.load_texture(format!("hist-{}", r.id), ci, egui::TextureOptions::LINEAR);
                                self.history_textures.insert(r.id.clone(), t.clone());
                                Some(t)
                            });
                            match tex {
                                Some(t) => {
                                    ui.add(egui::Image::new((t.id(), vec2(96.0, 96.0))));
                                }
                                None => {
                                    ui.allocate_exact_size(vec2(96.0, 96.0), Sense::hover());
                                }
                            }
                            ui.vertical(|ui| {
                                let name = r.output.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                                ui.label(RichText::new(&name).strong().color(look.pal.text));
                                ui.label(
                                    RichText::new(t!(
                                        "panels-history-line",
                                        "date" => r.date.get(..16).unwrap_or(&r.date).replace('T', " "),
                                        "printer" => r.printer.as_deref().unwrap_or("-"),
                                        "resin" => r
                                            .resin
                                            .clone()
                                            .unwrap_or_else(|| t!("panels-no-resin")),
                                    ))
                                    .small()
                                    .color(look.pal.text_weak),
                                );
                                let extra = match r.price {
                                    Some(p) => format!(" · {:.0} g · {p:.2} {}", r.weight_g, widgets::currency_text(ui.ctx(), &r.currency)),
                                    None if r.weight_g > 0.0 => format!(" · {:.0} g", r.weight_g),
                                    None => String::new(),
                                };
                                ui.label(
                                    RichText::new(t!(
                                        "panels-history-details",
                                        "layers" => r.layers.to_string(),
                                        "layer_height" => r.layer_height_mm.to_string(),
                                        "height" => format!("{:.1}", r.height_mm),
                                        "volume" => format!("{:.1}", r.volume_ml),
                                        "extra" => extra,
                                        "time" => format_duration(r.print_time_s as f64),
                                        "exposure" => r.exposure_s.to_string(),
                                        "bottom_layers" => r.bottom_layers.to_string(),
                                        "bottom_exposure" => r.bottom_exposure_s.to_string(),
                                    ))
                                    .small()
                                    .color(look.pal.text_weak),
                                );
                                ui.horizontal(|ui| {
                                    let mut rec = r.clone();
                                    let mut changed = false;
                                    for n in 1..=5u8 {
                                        let on = r.rating.is_some_and(|x| x >= n);
                                        if star(ui, look, on)
                                            .on_hover_text(t!("panels-rating-of-5", "n" => n.to_string()))
                                            .clicked()
                                        {
                                            rec.rating = if r.rating == Some(n) { None } else { Some(n) };
                                            changed = true;
                                        }
                                    }
                                    ui.add_space(8.0);
                                    for (o, label) in [
                                        (Outcome::Good, t!("panels-printed-well")),
                                        (Outcome::Failed, t!("panels-failed")),
                                    ] {
                                        if ui.selectable_label(r.outcome == Some(o), label).clicked() {
                                            rec.outcome = if r.outcome == Some(o) { None } else { Some(o) };
                                            changed = true;
                                        }
                                    }
                                    if changed {
                                        actions.push((r.id.clone(), "update", Some(rec)));
                                    }
                                });
                                let note = self.history_note.entry(r.id.clone()).or_insert_with(|| r.note.clone());
                                let resp = ui.add(TextEdit::singleline(note).hint_text(t!("panels-note-hint")).desired_width(f32::INFINITY));
                                if resp.lost_focus() && *note != r.note {
                                    let mut rec = r.clone();
                                    rec.note = note.clone();
                                    actions.push((r.id.clone(), "update", Some(rec)));
                                }
                                ui.horizontal(|ui| {
                                    if widgets::button(ui, look, ButtonKind::Normal, t!("panels-open-project"))
                                        .on_hover_text(t!("panels-open-project-hint"))
                                        .clicked()
                                    {
                                        actions.push((r.id.clone(), "open", None));
                                    }
                                    if widgets::button(ui, look, ButtonKind::Normal, t!("panels-show-folder")).clicked() {
                                        actions.push((r.id.clone(), "folder", None));
                                    }
                                    if widgets::button(ui, look, ButtonKind::Normal, t!("remove")).clicked() {
                                        actions.push((r.id.clone(), "remove", None));
                                    }
                                });
                            });
                        });
                    }
                });
            });
        for (id, action, rec) in actions {
            match action {
                "update" => {
                    if let Some(rec) = rec
                        && let Err(e) = h.update(&rec)
                    {
                        self.log(LineKind::Error, e.to_string());
                    }
                }
                "open" => {
                    self.run(&format!("history open {id}"));
                    self.step = Step::Layout;
                }
                "folder" => {
                    let dir = h.dir.join(&id);
                    open_folder(&dir);
                }
                "remove" => {
                    self.run(&format!("history remove {id}"));
                    self.history_textures.remove(&id);
                }
                _ => {}
            }
        }
        self.show_history = open;
    }
}

/// A clickable rating star, drawn (the UI font has no star glyph).
fn star(ui: &mut Ui, look: &Look, on: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
    let c = rect.center();
    let (outer, inner) = (8.0, 3.4);
    let pts: Vec<egui::Pos2> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rad = if i % 2 == 0 { outer } else { inner };
            c + vec2(a.cos(), a.sin()) * rad
        })
        .collect();
    let color = if on || r.hovered() {
        look.pal.accent
    } else {
        look.pal.text_faint
    };
    let painter = ui.painter();
    if on {
        // Fill as a pentagon plus five tips, all convex.
        let inner_pts: Vec<egui::Pos2> = pts.iter().skip(1).step_by(2).copied().collect();
        painter.add(egui::Shape::convex_polygon(
            inner_pts,
            color,
            egui::Stroke::NONE,
        ));
        for i in 0..5 {
            let tip = pts[2 * i];
            let a = pts[(2 * i + 9) % 10];
            let b = pts[2 * i + 1];
            painter.add(egui::Shape::convex_polygon(
                vec![tip, b, a],
                color,
                egui::Stroke::NONE,
            ));
        }
    } else {
        let mut closed = pts.clone();
        closed.push(pts[0]);
        painter.add(egui::Shape::line(closed, egui::Stroke::new(1.2, color)));
    }
    r
}

/// Opens a folder in the system file manager.
pub fn open_folder(dir: &std::path::Path) {
    let cmd = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

fn prompt_labels(ui: &mut Ui, look: &Look, place: &str, font: &FontId) {
    let p = look.pal;
    if look.art() {
        ui.label(RichText::new("› ").font(font.clone()).color(p.term_user));
    } else {
        ui.label(
            RichText::new("copal")
                .font(font.clone())
                .color(p.term_user)
                .strong(),
        );
        ui.label(RichText::new(":").font(font.clone()).color(p.term_fg));
        ui.label(
            RichText::new(place)
                .font(font.clone())
                .color(p.term_path)
                .strong(),
        );
        ui.label(RichText::new("$ ").font(font.clone()).color(p.term_fg));
    }
}

fn move_cursor_to_end(ui: &Ui, id: Id, text: &str) {
    if let Some(mut state) = TextEdit::load_state(ui.ctx(), id) {
        let end = CCursor::new(text.chars().count());
        state.cursor.set_char_range(Some(CCursorRange::one(end)));
        state.store(ui.ctx(), id);
    }
}
