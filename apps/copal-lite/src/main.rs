//! Copal Lite — the same features in a simple, fast interface for weak computers.
//!
//! Usage: `copal-lite [project.copal | model.stl …]`

// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use copal_core::Settings;
use copal_ui_common::files::Purpose;
use copal_ui_common::look::{Edge, State};
use copal_ui_common::t;
use copal_ui_common::workspace::Step;
use copal_ui_common::{Edition, Look, Workspace};
use eframe::egui::{self, CentralPanel, Frame, Margin, Panel, Ui, ViewportCommand};

struct LiteApp {
    look: Look,
    ws: Workspace,
    last_title: String,
}

impl eframe::App for LiteApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if self.ws.take_settings_changed() {
            self.look.apply(ui.ctx(), &self.ws.settings);
        }
        let look = &self.look;
        let p = look.pal;
        let ws = &mut self.ws;
        ws.poll_export(ui.ctx());
        ws.poll_prep_job(ui.ctx());
        ws.poll_presets(ui.ctx());
        ws.autosave_tick();
        ws.dropped_files(ui);
        ws.hotkeys(ui);
        let title = ws.title().replace("— Copal Slicer", "— Copal Slicer Lite");
        if title != self.last_title {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        Panel::top("menu")
            .frame(
                Frame::new()
                    .fill(p.base)
                    .inner_margin(Margin::symmetric(8, 4)),
            )
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button(t!("file"), |ui| {
                        if ui.button(t!("apps-new")).clicked() {
                            ws.run("new");
                        }
                        if ui
                            .button(format!("{}   Ctrl+O", t!("apps-open-ellipsis")))
                            .clicked()
                        {
                            ws.open_dialog(Purpose::OpenProject);
                        }
                        if ui.button(format!("{}   Ctrl+S", t!("save"))).clicked() {
                            if ws.session().path().is_some() {
                                ws.run("save");
                            } else {
                                ws.open_dialog(Purpose::SaveProject);
                            }
                        }
                        if ui
                            .button(format!("{}   Ctrl+Shift+S", t!("apps-save-as")))
                            .clicked()
                        {
                            ws.open_dialog(Purpose::SaveProject);
                        }
                        ui.separator();
                        if ui
                            .button(format!("{}   Ctrl+I", t!("apps-import-models")))
                            .clicked()
                        {
                            ws.open_dialog(Purpose::ImportModel);
                        }
                        if ui
                            .button(format!("{}   Ctrl+E", t!("apps-slice-export")))
                            .clicked()
                        {
                            ws.open_dialog(Purpose::Export);
                        }
                        if ui.button(t!("apps-print-history")).clicked() {
                            ws.show_history = true;
                        }
                        ui.separator();
                        if ui.button(t!("apps-quit")).clicked() {
                            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                    ui.menu_button(t!("edit"), |ui| {
                        if ui.button(format!("{}   Ctrl+Z", t!("undo"))).clicked() {
                            ws.undo();
                        }
                        if ui
                            .button(format!("{}   Ctrl+Shift+Z", t!("redo")))
                            .clicked()
                        {
                            ws.redo();
                        }
                        ui.separator();
                        if ui
                            .button(format!("{}   Shift+A", t!("apps-arrange-all")))
                            .clicked()
                        {
                            ws.run("object.arrange");
                        }
                        if ui
                            .button(format!("{}   Ctrl+,", t!("apps-settings-ellipsis")))
                            .clicked()
                        {
                            ws.show_settings = true;
                        }
                    });
                    ui.menu_button(t!("apps-view"), |ui| {
                        let mut panels = ws.settings.panels;
                        ui.checkbox(&mut panels.tools, format!("{}   Alt+1", t!("tools")));
                        ui.checkbox(&mut panels.settings, format!("{}   Alt+2", t!("settings")));
                        ui.checkbox(&mut panels.console, format!("{}   Alt+3", t!("console")));
                        ws.set_panels(panels);
                        ui.separator();
                        for (name, view) in [
                            (format!("{}   4", t!("apps-iso-view")), "iso"),
                            (format!("{}   5", t!("apps-top-view")), "top"),
                            (format!("{}   6", t!("apps-front-view")), "front"),
                            (format!("{}   7", t!("apps-side-view")), "side"),
                            (format!("{}   F", t!("apps-fit-everything")), "fit"),
                        ] {
                            if ui.button(name).clicked() {
                                ws.run_quiet(&format!("view {view}"));
                            }
                        }
                    });
                    ui.menu_button(t!("apps-prepare"), |ui| {
                        if ui
                            .button(format!(
                                "{}   {}",
                                t!("apps-prepare-for-printing"),
                                ws.key_text("prepare")
                            ))
                            .clicked()
                        {
                            ws.step = Step::Prepare;
                            ws.prepare_for_printing(false);
                        }
                        if ui
                            .button(format!(
                                "{}   {}",
                                t!("apps-auto-orient"),
                                ws.key_text("orient")
                            ))
                            .clicked()
                        {
                            ws.auto_orient(false);
                        }
                        ui.separator();
                        if ui
                            .button(format!(
                                "{}   {}",
                                t!("apps-auto-supports"),
                                ws.key_text("auto_supports")
                            ))
                            .clicked()
                        {
                            ws.step = Step::Prepare;
                            ws.auto_supports(false);
                        }
                        if ui
                            .button(format!("{}   Ctrl+Shift+U", t!("apps-remove-supports")))
                            .clicked()
                        {
                            ws.remove_supports();
                        }
                        if ui
                            .button(format!("{}   I", t!("apps-check-islands")))
                            .clicked()
                        {
                            ws.step = Step::Prepare;
                            ws.check_islands();
                        }
                        ui.separator();
                        if ui
                            .button(format!("{}   Ctrl+H", t!("apps-hollow")))
                            .clicked()
                        {
                            ws.step = Step::Prepare;
                            ws.hollow_selected(false);
                        }
                        if ui
                            .button(format!("{}   Ctrl+J", t!("apps-drain-holes")))
                            .clicked()
                        {
                            ws.auto_holes();
                        }
                    });
                    ui.menu_button(t!("apps-help"), |ui| {
                        if ui
                            .button(format!("{}   F1", t!("apps-keyboard-shortcuts")))
                            .clicked()
                        {
                            ws.show_hotkeys = true;
                        }
                        if ui.button(t!("apps-console-commands")).clicked() {
                            ws.run("help");
                        }
                    });
                    ui.add_space(16.0);
                    for (step, _) in Step::ALL {
                        if ui
                            .selectable_label(ws.step == step, t!(step.label_id()))
                            .clicked()
                        {
                            ws.step = step;
                        }
                    }
                });
            });

        let windows = copal_ui_common::layout::side_windows(ui, ws, look);

        CentralPanel::default()
            .frame(Frame::new().fill(p.void))
            .show(ui, |ui| ws.viewport(ui, look));

        let painter = ui.painter();
        for rect in windows {
            look.outline(painter, rect.shrink(1.0), Edge::Panel, State::Idle);
        }

        ws.dialogs(ui.ctx(), look);
        ws.history_window(ui.ctx(), look);
        ws.settings_window(ui.ctx(), look);
        ws.hotkeys_window(ui.ctx(), look);
        ws.summary_window(ui.ctx(), look);
    }
}

fn main() -> eframe::Result {
    let files: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    // Name and icon in the taskbar, also when run as an AppImage.
    copal_ui_common::desktop::integrate(Edition::Lite);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(copal_ui_common::desktop::app_name(Edition::Lite))
            .with_app_id(copal_ui_common::desktop::app_id(Edition::Lite))
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([800.0, 520.0])
            .with_icon(copal_ui_common::look::icon())
            .with_drag_and_drop(true),
        // Lite: no multisampling, to stay light on old GPUs. The depth buffer is needed for 3D.
        multisampling: 0,
        depth_buffer: 24,
        ..Default::default()
    };
    eframe::run_native(
        "Copal Lite",
        options,
        Box::new(move |cc| {
            let settings = Settings::load_or_default();
            settings.apply_at_startup();
            cc.egui_ctx.set_zoom_factor(settings.ui_scale);
            let look = Look::new(&cc.egui_ctx, Edition::Lite, &settings);
            let mut ws = Workspace::new(settings);
            let (projects, models): (Vec<_>, Vec<_>) = files.into_iter().partition(|p| {
                p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("copal"))
            });
            if let Some(p) = projects.first() {
                ws.open(p);
            }
            if !models.is_empty() {
                ws.import(&models);
            }
            Ok(Box::new(LiteApp {
                look,
                ws,
                last_title: String::new(),
            }))
        }),
    )
}
