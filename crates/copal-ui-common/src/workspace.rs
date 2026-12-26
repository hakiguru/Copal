//! State shared by Copal and Copal Lite: the open project, selection, camera, console, file
//! dialogs and background export. The apps only decide the layout; the panels are in
//! [`crate::panels`] and the 3D view in [`crate::view3d`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use copal_core::prints::PrintRecord;
use copal_core::{Document, ObjectId, Session, Settings, Transform, script::quote};
use copal_formats::{ExportError, ExportReport};
use copal_shell::{Reply, Shell};
use egui::Ui;

use crate::camera::Camera;
use crate::files::{FileDialog, Purpose};
use crate::gizmo;
use crate::render::Renderer;
use crate::t;
use crate::view3d::{LayerPreview, ViewDrag};

/// The three workflow steps, like the big tabs in Lychee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Place, rotate, scale, copy and arrange models.
    Layout,
    /// Supports, hollowing, holes, checks.
    Prepare,
    /// Slice, preview layers, write the printer file.
    Export,
}

impl Step {
    pub const ALL: [(Step, &'static str); 3] = [
        (Step::Layout, "Layout"),
        (Step::Prepare, "Prepare"),
        (Step::Export, "Export"),
    ];

    /// The id of the step's name in `locales/*/workspace.ftl`, for `t!`.
    pub fn label_id(self) -> &'static str {
        match self {
            Step::Layout => "workspace-step-layout",
            Step::Prepare => "workspace-step-prepare",
            Step::Export => "workspace-step-export",
        }
    }
}

/// Tabs of the right panel: one per kind of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Object,
    Resin,
    Print,
    Layout,
    Supports,
    Hollow,
}

impl SettingsTab {
    pub const ALL: [(SettingsTab, &'static str); 6] = [
        (SettingsTab::Object, "Object"),
        (SettingsTab::Resin, "Resin"),
        (SettingsTab::Print, "Print"),
        (SettingsTab::Layout, "Layout"),
        (SettingsTab::Supports, "Supports"),
        (SettingsTab::Hollow, "Hollow"),
    ];

    /// The id of the tab's name in `locales/*/workspace.ftl`, for `t!`.
    pub fn label_id(self) -> &'static str {
        match self {
            SettingsTab::Object => "workspace-tab-object",
            SettingsTab::Resin => "workspace-tab-resin",
            SettingsTab::Print => "workspace-tab-print",
            SettingsTab::Layout => "workspace-tab-layout",
            SettingsTab::Supports => "workspace-tab-supports",
            SettingsTab::Hollow => "workspace-tab-hollow",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineKind {
    /// A command the user typed, with the prompt it was typed at.
    Input {
        prompt: String,
    },
    Info,
    Error,
}

/// Console commands that only the apps have (the shell has the rest): what is on the screen
/// rather than what is in the project. With them the console reaches everything the mouse does.
pub const APP_HELP: &[(&str, &str)] = &[
    ("clear", "clear  empty the console"),
    (
        "hotkeys",
        "hotkeys  list every keyboard shortcut (F1 shows them in a window)",
    ),
    (
        "panel",
        "panel tools|settings|console [on|off]  show or hide a side window",
    ),
    (
        "settings window",
        "settings window  open the settings window",
    ),
    (
        "select",
        "select <id>|next|prev|none  choose the model that tools work on",
    ),
    ("step", "step layout|prepare|export  go to a workflow step"),
    (
        "tab",
        "tab object|resin|print|layout|supports|hollow  open a settings tab and light up the settings panel (print: your printers, resin: your resins)",
    ),
    (
        "tool",
        "tool move|rotate|scale | tool view|select|add|erase|hole  pick the handles (Layout) or the click tool (Prepare)",
    ),
    (
        "view",
        "view iso|top|front|side|fit | view overhangs [on|off] | view cut <number>|all | view layers [on|off|<number>]  the 3D view",
    ),
];

/// Names of the app-only console commands.
pub const APP_COMMANDS: &[&str] = &[
    "clear", "hotkeys", "panel", "select", "step", "tab", "tool", "view",
];

/// Words that can follow an app-only command, for Tab completion.
pub fn app_arguments(line: &str) -> Vec<String> {
    let (head, rest) = line.split_once(' ').unwrap_or((line, ""));
    let word = rest.rsplit(' ').next().unwrap_or("");
    let options: &[&str] = match head {
        "panel" => &["tools", "settings", "console", "on", "off"],
        "settings" => &["window"],
        "select" => &["next", "prev", "none"],
        "step" => &["layout", "prepare", "export"],
        "tab" => &["object", "resin", "print", "layout", "supports", "hollow"],
        "tool" => &[
            "move", "rotate", "scale", "view", "select", "add", "erase", "hole",
        ],
        "view" => &[
            "iso",
            "top",
            "front",
            "side",
            "fit",
            "overhangs",
            "cut",
            "all",
            "layers",
            "on",
            "off",
        ],
        _ => &[],
    };
    options
        .iter()
        .filter(|o| o.starts_with(word))
        .map(|o| o.to_string())
        .collect()
}

type ExportResult = Result<(ExportReport, Option<PrintRecord>), ExportError>;

/// An export running in the background.
pub struct ExportJob {
    pub path: PathBuf,
    pub progress: Arc<AtomicU32>,
    pub cancel: Arc<AtomicBool>,
    handle: Option<JoinHandle<ExportResult>>,
    pub started: std::time::Instant,
}

impl ExportJob {
    /// 0..1
    pub fn fraction(&self) -> f32 {
        self.progress.load(Ordering::Relaxed) as f32 / 10_000.0
    }
}

pub struct Workspace {
    pub shell: Shell,
    pub settings: Settings,
    pub selected: Option<ObjectId>,
    pub camera: Camera,
    pub step: Step,
    pub tab: SettingsTab,
    pub gizmo_mode: gizmo::Mode,
    pub show_settings: bool,
    pub show_history: bool,
    /// The window with every keyboard shortcut (F1).
    pub show_hotkeys: bool,
    /// The action whose keys are being changed in that window: the next key press is for it.
    pub(crate) rebinding: Option<&'static str>,
    /// Put the cursor into the console on the next frame.
    pub(crate) focus_console: bool,
    pub console_input: String,
    pub console: Vec<(LineKind, String)>,
    settings_changed: bool,
    /// Typed commands, oldest first, for ↑ / ↓.
    pub(crate) typed: Vec<String>,
    pub(crate) typed_pos: Option<usize>,
    pub(crate) console_focused: bool,
    /// Transform being edited in the inspector: (object, value before editing started).
    pub(crate) editing: Option<(ObjectId, Transform)>,
    /// Values of settings fields while they are dragged (committed on release).
    pub(crate) field_edit: std::collections::HashMap<String, f64>,
    /// Text of settings fields while they are typed in (committed when they lose focus).
    pub(crate) text_edit: std::collections::HashMap<String, String>,
    /// The window with the numbers of the last export: time, resin, weight, price.
    pub show_summary: bool,
    pub(crate) drag: Option<ViewDrag>,
    /// Where the mouse button went down in the 3D view (see `viewport`).
    pub(crate) press_pos: Option<egui::Pos2>,
    pub(crate) hot_handle: Option<gizmo::Handle>,
    pub(crate) renderer: Arc<Mutex<Option<Result<Renderer, String>>>>,
    pub(crate) dialog: Option<FileDialog>,
    pub(crate) last_dir: Option<PathBuf>,
    last_autosave: std::time::Instant,
    /// A file the export wants to overwrite: the answer is awaited.
    pending_overwrite: Option<PathBuf>,
    /// The file the user agreed to overwrite.
    confirmed_overwrite: Option<PathBuf>,
    pub export_job: Option<ExportJob>,
    pub last_export: Option<Result<ExportReport, String>>,
    pub(crate) preview: LayerPreview,
    pub(crate) history_textures: std::collections::HashMap<String, egui::TextureHandle>,
    pub(crate) history_note: std::collections::HashMap<String, String>,
    pub(crate) framed: bool,
    /// When the settings panel was last lit up to show where something is added.
    pub(crate) preset_flash: Option<std::time::Instant>,
    pub(crate) preset_name: String,
    pub(crate) resins: crate::resins::ResinState,
    pub(crate) prep: crate::prep::PrepState,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl Workspace {
    pub fn new(settings: Settings) -> Self {
        crate::i18n::set_language(settings.language);
        copal_core::set_library(copal_core::load_user_library());
        // A new project starts without a printer: the ones built in are untested, and a
        // personal printer is added in a few seconds (Settings → Print → My printer).
        let session = Session::new(Document::new("Untitled"));
        let mut ws = Self {
            shell: Shell::new(session),
            settings,
            selected: None,
            camera: Camera::default(),
            step: Step::Layout,
            tab: SettingsTab::Object,
            gizmo_mode: gizmo::Mode::Move,
            last_autosave: std::time::Instant::now(),
            pending_overwrite: None,
            confirmed_overwrite: None,
            show_settings: false,
            show_history: false,
            show_hotkeys: false,
            rebinding: None,
            focus_console: false,
            console_input: String::new(),
            console: Vec::new(),
            settings_changed: false,
            typed: Vec::new(),
            typed_pos: None,
            console_focused: false,
            editing: None,
            field_edit: Default::default(),
            text_edit: Default::default(),
            show_summary: false,
            drag: None,
            press_pos: None,
            hot_handle: None,
            renderer: Arc::new(Mutex::new(None)),
            dialog: None,
            last_dir: None,
            export_job: None,
            last_export: None,
            preview: LayerPreview::default(),
            history_textures: Default::default(),
            history_note: Default::default(),
            framed: false,
            preset_flash: None,
            preset_name: String::new(),
            resins: Default::default(),
            prep: Default::default(),
        };
        ws.log(
            LineKind::Info,
            format!(
                "Copal {} console. Type `help`, press Tab to complete.",
                copal_core::VERSION
            ),
        );
        // Personal printers and resins live in their own folders. They are made at start-up,
        // so someone who looks for them finds them.
        if let Some(user) = copal_core::user_presets() {
            for (kind, what) in [
                (copal_core::presets::Kind::Printer, "Your printers"),
                (copal_core::presets::Kind::Resin, "Your resins"),
            ] {
                match user.ensure_folder(kind) {
                    Ok(dir) => ws.log(LineKind::Info, format!("{what}: {}", dir.display())),
                    Err(e) => ws.log(LineKind::Error, e.to_string()),
                }
            }
        }
        ws
    }

    pub fn session(&self) -> &Session {
        &self.shell.session
    }

    pub fn doc(&self) -> &Document {
        &self.shell.session.doc
    }

    /// Opens a project file.
    pub fn open(&mut self, path: &Path) {
        match Session::open(path) {
            Ok(s) => {
                self.shell.session = s;
                self.after_document_swap();
                self.log(LineKind::Info, format!("Opened {}", path.display()));
            }
            Err(e) => self.log(LineKind::Error, format!("{}: {e}", path.display())),
        }
    }

    fn after_document_swap(&mut self) {
        self.selected = None;
        self.editing = None;
        self.drag = None;
        self.framed = false;
        self.preview = LayerPreview::default();
        self.prep.selection.clear();
        self.prep.islands = None;
        self.prep.cache.clear();
    }

    /// True once after the settings changed; the app then re-applies its look.
    pub fn take_settings_changed(&mut self) -> bool {
        std::mem::take(&mut self.settings_changed)
    }

    pub fn log(&mut self, kind: LineKind, text: impl Into<String>) {
        self.console.push((kind, text.into()));
        let keep = (self.settings.console_lines as usize).clamp(100, 10_000);
        if self.console.len() > keep {
            self.console.drain(..self.console.len() - keep);
        }
    }

    /// Shows or hides the color of the faces that need supports (saved with the settings).
    pub fn toggle_overhangs(&mut self) {
        let mut s = self.settings.clone();
        s.show_overhangs = !s.show_overhangs;
        self.set_settings(s);
    }

    /// Saves a copy of an unsaved project every `autosave_minutes` (0 = never). Call every
    /// frame; it does the work only when the time has come.
    pub fn autosave_tick(&mut self) {
        let minutes = self.settings.autosave_minutes;
        if minutes == 0 || !self.shell.session.is_dirty() {
            self.last_autosave = std::time::Instant::now();
            return;
        }
        if self.last_autosave.elapsed().as_secs() < minutes as u64 * 60 {
            return;
        }
        self.last_autosave = std::time::Instant::now();
        let Some(dir) = copal_core::settings::data_dir() else {
            return;
        };
        let path = dir.join("autosave.copal");
        match copal_core::project::save(self.doc(), &path) {
            Ok(()) => self.log(LineKind::Info, format!("Autosaved to {}", path.display())),
            Err(e) => self.log(LineKind::Error, format!("autosave failed: {e}")),
        }
    }

    pub fn prompt_place(&self) -> String {
        self.shell.place()
    }

    /// Runs one console line: an app command, a shell command or a document command.
    pub fn run(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        let prompt = self.prompt_place();
        self.log(LineKind::Input { prompt }, line);
        self.run_quiet(line);
    }

    /// Like [`run`](Self::run), without echoing the line (for buttons that already show what
    /// they do). Errors and messages still go to the console.
    pub fn run_quiet(&mut self, line: &str) {
        let (head, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        match head {
            "clear" => {
                self.console.clear();
                return;
            }
            "settings" if rest == "window" => {
                self.show_settings = true;
                return;
            }
            "hotkeys" => {
                for line in crate::hotkeys::hotkey_lines(&self.settings) {
                    self.log(LineKind::Info, line);
                }
                return;
            }
            "step" | "select" | "view" | "tool" | "panel" | "tab" => {
                if let Err(usage) = self.app_command(head, rest) {
                    self.log(LineKind::Error, format!("usage: {usage}"));
                }
                return;
            }
            "help" if APP_HELP.iter().any(|(name, _)| *name == rest) => {
                if let Some((_, text)) = APP_HELP.iter().find(|(name, _)| *name == rest) {
                    self.log(LineKind::Info, *text);
                }
                return;
            }
            "export" => {
                let path = if rest.is_empty() {
                    self.shell.default_export_path().map_err(|e| e.to_string())
                } else {
                    Ok(PathBuf::from(rest.trim_matches('"')))
                };
                match path {
                    Ok(p) => self.start_export(p),
                    Err(e) => self.log(LineKind::Error, e),
                }
                return;
            }
            _ => {}
        }
        let before: Vec<ObjectId> = self.doc().objects().iter().map(|o| o.id).collect();
        let doc_before = self.shell.session.path().map(Path::to_path_buf);
        let objects_before = self.doc().objects().len();
        for r in self.shell.run(line) {
            match r {
                Reply::Info(t) => self.log(LineKind::Info, t),
                Reply::Error(t) => self.log(LineKind::Error, t),
            }
        }
        if matches!(head, "open" | "new") || (head == "history" && rest.starts_with("open")) {
            self.after_document_swap();
        }
        if head == "help" && rest.is_empty() {
            self.log(LineKind::Info, "In the app only:");
            for (_, text) in APP_HELP {
                self.log(LineKind::Info, format!("  {text}"));
            }
        }
        // `settings theme=art` changed the settings file: take the new look at once.
        if head == "settings" && rest.contains('=') {
            self.set_settings(Settings::load_or_default());
        }
        // Select a newly added object.
        let new: Vec<ObjectId> = self
            .doc()
            .objects()
            .iter()
            .map(|o| o.id)
            .filter(|id| !before.contains(id))
            .collect();
        if let Some(last) = new.last() {
            self.selected = Some(*last);
        }
        if objects_before == 0 && !new.is_empty() {
            self.framed = false;
        }
        let _ = doc_before;
        self.fix_selection();
    }

    /// An app-only command that changes what is on the screen. `Err` is the usage line.
    fn app_command(&mut self, head: &str, rest: &str) -> Result<(), &'static str> {
        let usage = APP_HELP
            .iter()
            .find(|(name, _)| *name == head)
            .map(|(_, text)| *text)
            .unwrap_or("see `help`");
        let (what, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let arg = arg.trim();
        // `on`, `off`, or nothing to flip.
        let switch = |now: bool| match arg {
            "on" => true,
            "off" => false,
            _ => !now,
        };
        match head {
            "step" => {
                self.step = match what {
                    "layout" | "1" => Step::Layout,
                    "prepare" | "2" => Step::Prepare,
                    "export" | "3" => Step::Export,
                    _ => return Err(usage),
                };
            }
            "tab" => {
                let tab = match what {
                    "object" => SettingsTab::Object,
                    "resin" => SettingsTab::Resin,
                    "print" | "printer" => SettingsTab::Print,
                    "layout" => SettingsTab::Layout,
                    "supports" => SettingsTab::Supports,
                    "hollow" => SettingsTab::Hollow,
                    _ => return Err(usage),
                };
                self.show_preset_tab(tab, true);
            }
            "select" => match what {
                "" | "none" => self.selected = None,
                "next" => self.select_next(true),
                "prev" | "previous" => self.select_next(false),
                other => {
                    let id = other.parse::<u64>().ok().map(ObjectId);
                    match id.filter(|id| self.doc().object(*id).is_some()) {
                        Some(id) => self.selected = Some(id),
                        None => return Err(usage),
                    }
                }
            },
            "view" => match what {
                "fit" => self.framed = false,
                "overhangs" => self.toggle_overhangs(),
                "cut" => match arg {
                    "all" | "off" | "none" => self.clear_cut(),
                    n => match n.parse::<u32>() {
                        Ok(n) => self.set_cut(n),
                        Err(_) => return Err(usage),
                    },
                },
                "layers" => {
                    match arg.parse::<u32>() {
                        Ok(n) => {
                            self.preview.show = true;
                            self.preview.layer = n.saturating_sub(1);
                        }
                        Err(_) => self.preview.show = switch(self.preview.show),
                    }
                    if self.preview.show {
                        self.step = Step::Export;
                    }
                }
                other => match crate::view3d::CameraView::parse(other) {
                    Some(view) => self.set_camera_view(view),
                    None => return Err(usage),
                },
            },
            "tool" => {
                use crate::prep::PrepTool;
                match what {
                    "move" | "rotate" | "scale" => {
                        self.gizmo_mode = match what {
                            "move" => gizmo::Mode::Move,
                            "rotate" => gizmo::Mode::Rotate,
                            _ => gizmo::Mode::Scale,
                        };
                        self.step = Step::Layout;
                    }
                    "view" | "look" => self.prep.tool = PrepTool::Look,
                    "select" | "add" | "erase" | "hole" => {
                        self.prep.tool = match what {
                            "select" => PrepTool::Select,
                            "add" => PrepTool::AddSupport,
                            "erase" => PrepTool::Erase,
                            _ => PrepTool::AddHole,
                        };
                        self.step = Step::Prepare;
                    }
                    _ => return Err(usage),
                }
            }
            "panel" => {
                let mut panels = self.settings.panels;
                let slot = match what {
                    "tools" => &mut panels.tools,
                    "settings" => &mut panels.settings,
                    "console" => &mut panels.console,
                    _ => return Err(usage),
                };
                *slot = switch(*slot);
                self.set_panels(panels);
            }
            _ => return Err(usage),
        }
        Ok(())
    }

    /// Opens a settings tab and makes sure the settings panel is there. With `flash`, the panel
    /// is outlined in orange for a few seconds, so the eye finds it.
    pub fn show_preset_tab(&mut self, tab: SettingsTab, flash: bool) {
        self.tab = tab;
        let mut panels = self.settings.panels;
        panels.settings = true;
        self.set_panels(panels);
        if flash {
            self.preset_flash = Some(std::time::Instant::now());
        }
    }

    /// Selects the next (or previous) model in the list, going round at the ends.
    pub fn select_next(&mut self, forward: bool) {
        let ids: Vec<ObjectId> = self.doc().objects().iter().map(|o| o.id).collect();
        if ids.is_empty() {
            self.selected = None;
            return;
        }
        let at = self
            .selected
            .and_then(|id| ids.iter().position(|x| *x == id));
        let next = match (at, forward) {
            (None, true) => 0,
            (None, false) => ids.len() - 1,
            (Some(i), true) => (i + 1) % ids.len(),
            (Some(i), false) => (i + ids.len() - 1) % ids.len(),
        };
        self.selected = Some(ids[next]);
    }

    /// Runs a document command; on error logs it. Returns true if it worked.
    pub fn exec(&mut self, line: &str) -> bool {
        let prompt = self.prompt_place();
        self.log(LineKind::Input { prompt }, line);
        match self.shell.session.run_line(line) {
            Ok(()) => {
                self.fix_selection();
                true
            }
            Err(e) => {
                self.log(LineKind::Error, e.to_string());
                false
            }
        }
    }

    /// Applies and saves new settings.
    pub fn set_settings(&mut self, settings: Settings) {
        if settings == self.settings {
            return;
        }
        self.settings = settings;
        self.settings_changed = true;
        crate::i18n::set_language(self.settings.language);
        if let Err(e) = self.settings.save() {
            self.log(LineKind::Error, format!("could not save settings: {e}"));
        }
    }

    /// Opens or folds the side windows (saved with the app settings).
    pub fn set_panels(&mut self, panels: copal_core::Panels) {
        if panels != self.settings.panels {
            let mut s = self.settings.clone();
            s.panels = panels;
            self.set_settings(s);
        }
    }

    pub fn undo(&mut self) {
        self.run("undo");
    }

    pub fn redo(&mut self) {
        self.run("redo");
    }

    pub(crate) fn fix_selection(&mut self) {
        if self
            .selected
            .is_some_and(|id| self.doc().object(id).is_none())
        {
            self.selected = None;
        }
    }

    /// Opens a file dialog.
    pub fn open_dialog(&mut self, purpose: Purpose) {
        let ext = copal_formats::export::project_printer(self.doc())
            .map(|p| p.file.format)
            .unwrap_or_else(|_| "goo".into());
        let name = match purpose {
            Purpose::SaveProject => format!("{}.copal", self.doc().name),
            Purpose::Export => self
                .shell
                .default_export_path()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_default(),
            _ => String::new(),
        };
        let remembered = self
            .settings
            .remember_last_folder
            .then(|| PathBuf::from(&self.settings.last_folder))
            .filter(|p| p.is_dir());
        let start = remembered.or_else(|| self.last_dir.clone()).or_else(|| {
            self.session()
                .path()
                .and_then(|p| p.parent())
                .map(Path::to_path_buf)
        });
        self.dialog = Some(FileDialog::new(purpose, start.as_deref(), &name, &ext));
    }

    /// Draws the open file dialog and acts on the result.
    pub fn dialogs(&mut self, ctx: &egui::Context, look: &crate::Look) {
        // "The file is there. Overwrite it?"
        if let Some(path) = self.pending_overwrite.clone() {
            let mut answer = None;
            egui::Window::new(t!("workspace-overwrite-the-file"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(t!(
                        "workspace-already-exists",
                        "path" => path.display().to_string()
                    ));
                    ui.horizontal(|ui| {
                        if ui.button(t!("workspace-overwrite")).clicked() {
                            answer = Some(true);
                        }
                        if ui.button(t!("cancel")).clicked() {
                            answer = Some(false);
                        }
                    });
                });
            if let Some(yes) = answer {
                self.pending_overwrite = None;
                if yes {
                    self.confirmed_overwrite = Some(path.clone());
                    self.start_export(path);
                }
            }
            if self.dialog.is_none() {
                return;
            }
        }
        let Some(dialog) = &mut self.dialog else {
            return;
        };
        let Some(paths) = dialog.show(ctx, look) else {
            return;
        };
        let purpose = dialog.purpose;
        self.last_dir = Some(dialog.dir().to_path_buf());
        if self.settings.remember_last_folder {
            let mut s = self.settings.clone();
            s.last_folder = dialog.dir().display().to_string();
            self.set_settings(s);
        }
        self.dialog = None;
        let Some(first) = paths.first().cloned() else {
            return;
        };
        match purpose {
            Purpose::ImportModel => self.import(&paths),
            Purpose::OpenProject => self.open(&first),
            Purpose::SaveProject => self.run(&format!("save {}", quote(&first.to_string_lossy()))),
            Purpose::Export => self.start_export(first),
            Purpose::ImportResin => self.import_resins(&paths),
        }
    }

    pub fn import(&mut self, paths: &[PathBuf]) {
        let mut line = String::from("import");
        for p in paths {
            line.push(' ');
            line.push_str(&quote(&p.to_string_lossy()));
        }
        self.step = Step::Layout;
        self.run(&line);
    }

    /// Files dropped on the window: models are imported, a project is opened, resin presets
    /// (`.toml`) go to the personal resin folder.
    pub fn dropped_files(&mut self, ui: &Ui) {
        let dropped: Vec<PathBuf> = ui.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        let has =
            |p: &PathBuf, ext: &str| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext));
        let (presets, dropped): (Vec<PathBuf>, Vec<PathBuf>) =
            dropped.into_iter().partition(|p| has(p, "toml"));
        if !presets.is_empty() {
            self.import_resins(&presets);
        }
        let (projects, models): (Vec<PathBuf>, Vec<PathBuf>) =
            dropped.into_iter().partition(|p| has(p, "copal"));
        if let Some(p) = projects.first() {
            self.open(p);
        }
        if !models.is_empty() {
            self.import(&models);
        }
    }

    /// Starts slicing in the background.
    pub fn start_export(&mut self, path: PathBuf) {
        if self.export_job.is_some() {
            self.log(LineKind::Error, "an export is already running");
            return;
        }
        if self.settings.export_ask_overwrite
            && path.exists()
            && self.confirmed_overwrite.as_ref() != Some(&path)
        {
            self.pending_overwrite = Some(path);
            return;
        }
        self.confirmed_overwrite = None;
        let doc = self.doc().clone();
        if let Err(e) = copal_formats::export::project_printer(&doc)
            .and_then(|p| copal_formats::export::check_fits(&doc, &p))
        {
            self.log(LineKind::Error, e.to_string());
            self.last_export = Some(Err(e.to_string()));
            return;
        }
        let progress = Arc::new(AtomicU32::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let history = self.shell.history.clone();
        let (p2, c2, path2) = (progress.clone(), cancel.clone(), path.clone());
        self.log(LineKind::Info, format!("Slicing to {}…", path.display()));
        let handle = std::thread::spawn(move || {
            copal_formats::export::export_and_record(
                &doc,
                &path2,
                &|f| p2.store((f * 10_000.0) as u32, Ordering::Relaxed),
                &c2,
                history.as_ref(),
            )
        });
        self.export_job = Some(ExportJob {
            path,
            progress,
            cancel,
            handle: Some(handle),
            started: std::time::Instant::now(),
        });
        self.step = Step::Export;
    }

    /// Checks on the background export. Call every frame.
    pub fn poll_export(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.export_job else {
            return;
        };
        if !job.handle.as_ref().is_some_and(|h| h.is_finished()) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        let secs = job.started.elapsed().as_secs_f32();
        let result = job.handle.take().map(|h| h.join());
        self.export_job = None;
        match result {
            Some(Ok(Ok((report, record)))) => {
                self.log(
                    LineKind::Info,
                    format!(
                        "Wrote {} — {} layers, {:.1} ml, about {} to print (sliced in {secs:.1} s)",
                        report.path.display(),
                        report.layers,
                        report.volume_ml,
                        copal_core::time::format_duration(report.print_time_s as f64)
                    ),
                );
                if let Some(r) = record {
                    self.log(
                        LineKind::Info,
                        format!("Saved to the print history as {}", r.id),
                    );
                }
                self.last_export = Some(Ok(report));
                self.show_summary = true;
            }
            Some(Ok(Err(e))) => {
                self.log(LineKind::Error, e.to_string());
                self.last_export = Some(Err(e.to_string()));
            }
            _ => {
                self.log(LineKind::Error, "the export stopped unexpectedly");
                self.last_export = Some(Err(t!("workspace-the-export-stopped-unexpectedly")));
            }
        }
    }

    /// Global hotkeys. Call once per frame before drawing panels.
    /// Actions and their default keys are in [`crate::hotkeys::ACTIONS`].
    pub fn hotkeys(&mut self, ui: &Ui) {
        use crate::prep::PrepTool;
        use crate::view3d::CameraView;
        let ctx = ui.ctx();
        // A key being changed in the shortcut window takes the keyboard.
        if self.capture_rebinding(ctx) {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some()) || self.dialog.is_some();
        let hit = crate::hotkeys::Keymap::from_settings(&self.settings).pressed(ctx, typing);
        if hit.is_empty() {
            return;
        }
        let on = |id: &str| hit.contains(id);
        let mut panels = self.settings.panels;
        if on("panel_tools") {
            panels.tools = !panels.tools;
        }
        if on("panel_settings") {
            panels.settings = !panels.settings;
        }
        if on("panel_console") {
            panels.console = !panels.console;
        }
        // The console: ` opens it and puts the cursor there.
        if on("console") {
            panels.console = true;
            self.focus_console = true;
        }
        self.set_panels(panels);
        if on("shortcuts") {
            self.show_hotkeys = !self.show_hotkeys;
        }
        if on("history") {
            self.show_history = !self.show_history;
        }
        if on("redo") {
            self.redo();
        } else if on("undo") {
            self.undo();
        }
        let save = on("save");
        if on("save_as") || (save && self.session().path().is_none()) {
            self.open_dialog(Purpose::SaveProject);
        } else if save {
            self.run("save");
        }
        if on("open") {
            self.open_dialog(Purpose::OpenProject);
        }
        if on("import") {
            self.open_dialog(Purpose::ImportModel);
        }
        if on("export") {
            self.open_dialog(Purpose::Export);
        }
        if on("settings_window") {
            self.show_settings = !self.show_settings;
        }

        // Steps and the 3D view.
        for (id, step) in [
            ("step_layout", Step::Layout),
            ("step_prepare", Step::Prepare),
            ("step_export", Step::Export),
        ] {
            if on(id) {
                self.step = step;
            }
        }
        for (id, view) in [
            ("view_iso", CameraView::Iso),
            ("view_top", CameraView::Top),
            ("view_front", CameraView::Front),
            ("view_side", CameraView::Side),
        ] {
            if on(id) {
                self.set_camera_view(view);
            }
        }
        if on("view_fit") {
            self.framed = false;
        }
        if on("overhangs") {
            self.toggle_overhangs();
        }
        if on("layer_preview") && self.step == Step::Export {
            self.preview.show = !self.preview.show;
        }
        if on("select_next") {
            self.select_next(true);
        }
        if on("select_previous") {
            self.select_next(false);
        }
        for (id, steps) in [
            ("layer_up", 1),
            ("layer_down", -1),
            ("layer_up_10", 10),
            ("layer_down_10", -10),
        ] {
            if on(id) {
                self.step_cut(steps);
            }
        }
        if on("layer_all") {
            self.clear_cut();
        }

        // Prepare: the big actions work from any step and go to Prepare.
        if on("prepare") {
            self.step = Step::Prepare;
            self.prepare_for_printing(false);
        }
        if on("orient") {
            self.auto_orient(false);
        }
        if on("auto_supports") {
            self.step = Step::Prepare;
            self.auto_supports(false);
        }
        if on("remove_supports") {
            self.remove_supports();
        }
        if on("hollow") {
            self.step = Step::Prepare;
            self.hollow_selected(false);
        }
        if on("unhollow")
            && let Some(id) = self.selected
            && self
                .doc()
                .object(id)
                .is_some_and(|o| o.prep.cavity.is_some())
        {
            self.run(&format!("object.unhollow id={id}"));
        }
        if on("holes") {
            self.auto_holes();
        }
        if self.step == Step::Prepare {
            for (id, tool) in [
                ("tool_view", PrepTool::Look),
                ("tool_select", PrepTool::Select),
                ("tool_support", PrepTool::AddSupport),
                ("tool_erase", PrepTool::Erase),
                ("tool_hole", PrepTool::AddHole),
            ] {
                if on(id) {
                    self.prep.tool = tool;
                }
            }
            if on("islands") {
                self.check_islands();
            }
        }
        // The selected model.
        let delete = on("delete") && !typing;
        let layout = self.doc().settings.layout;
        if self.step == Step::Prepare && !self.prep.selection.is_empty() {
            if delete {
                self.delete_selected_supports();
            }
        } else if let Some(id) = self.selected {
            if on("duplicate") && !typing {
                self.run(&format!("object.duplicate id={id}"));
            }
            if delete {
                self.run(&format!("object.remove id={id}"));
            }
            if on("reset_rotation") && !typing {
                self.run(&format!("object.reset id={id}"));
            }
            if self.step == Step::Layout && !typing {
                let base = if layout.move_snap_mm > 0.0 {
                    layout.move_snap_mm
                } else {
                    1.0
                };
                let mut d = [0.0f32; 3];
                for (name, axis, sign, steps) in [
                    ("move_right", 0, 1.0, 1.0),
                    ("move_left", 0, -1.0, 1.0),
                    ("move_back", 1, 1.0, 1.0),
                    ("move_front", 1, -1.0, 1.0),
                    ("move_right_10", 0, 1.0, 10.0),
                    ("move_left_10", 0, -1.0, 10.0),
                    ("move_back_10", 1, 1.0, 10.0),
                    ("move_front_10", 1, -1.0, 10.0),
                    ("lift", 2, 1.0, 1.0),
                    ("lower", 2, -1.0, 1.0),
                ] {
                    if on(name) {
                        d[axis] += sign * base * steps;
                    }
                }
                if d != [0.0; 3] {
                    let mut line = format!("object.move id={id}");
                    for (axis, v) in ["x", "y", "z"].into_iter().zip(d) {
                        if v != 0.0 {
                            line.push_str(&format!(" {axis}={v}"));
                        }
                    }
                    self.run(&line);
                }
                let turn = if layout.rotate_snap_deg > 0.0 {
                    layout.rotate_snap_deg
                } else {
                    15.0
                };
                if on("turn_left") {
                    self.run(&format!("object.rotate id={id} z={turn}"));
                }
                if on("turn_right") {
                    self.run(&format!("object.rotate id={id} z=-{turn}"));
                }
                let percent = if layout.scale_snap_percent > 0.0 {
                    layout.scale_snap_percent
                } else {
                    10.0
                };
                let grow = 1.0 + percent / 100.0;
                if on("bigger") {
                    self.run(&format!("object.scale id={id} factor={grow}"));
                }
                if on("smaller") {
                    self.run(&format!("object.scale id={id} factor={}", 1.0 / grow));
                }
                if on("on_plate") {
                    self.run(&format!("object.drop id={id}"));
                }
                if on("center") {
                    self.run(&format!("object.center id={id}"));
                }
                for (name, axis) in [("mirror_x", "x"), ("mirror_y", "y"), ("mirror_z", "z")] {
                    if on(name) {
                        self.run(&format!("object.mirror id={id} axis={axis}"));
                    }
                }
            }
        }
        if on("arrange") && self.step == Step::Layout && !self.doc().objects().is_empty() {
            self.run("object.arrange");
        }
        // Blender keys pick the gizmo.
        for (name, mode) in [
            ("mode_move", gizmo::Mode::Move),
            ("mode_rotate", gizmo::Mode::Rotate),
            ("mode_scale", gizmo::Mode::Scale),
        ] {
            if on(name) {
                self.gizmo_mode = mode;
                self.step = Step::Layout;
            }
        }
        if on("cancel") {
            if let Some(job) = &self.export_job {
                job.cancel.store(true, Ordering::Relaxed);
            } else if self.show_hotkeys {
                self.show_hotkeys = false;
            } else if !self.prep.selection.is_empty() {
                self.prep.selection.clear();
            } else if self.prep.tool != PrepTool::Look {
                self.prep.tool = PrepTool::Look;
            } else if self.preview.cut.is_some() {
                self.clear_cut();
            } else {
                self.selected = None;
            }
        }
    }

    /// The keys of an action for hints, e.g. `Ctrl+T` (see [`crate::hotkeys::ACTIONS`]).
    pub fn key_text(&self, id: &str) -> String {
        crate::hotkeys::Keymap::from_settings(&self.settings).text(id)
    }

    pub fn title(&self) -> String {
        let dirty = if self.session().is_dirty() {
            " •"
        } else {
            ""
        };
        format!(
            "{}{dirty} — Copal Slicer {}",
            self.doc().name,
            env!("CARGO_PKG_VERSION")
        )
    }

    /// Live preview of a transform while the user drags (not recorded).
    pub(crate) fn preview_transform(&mut self, id: ObjectId, t: Transform) {
        if let Some(o) = self.shell.session.doc.object_mut(id) {
            o.transform = t;
        }
    }

    /// Ends a live edit: puts the old transform back and records the new one as one step.
    pub(crate) fn commit_transform(&mut self, id: ObjectId, old: Transform) {
        let Some(o) = self.shell.session.doc.object_mut(id) else {
            return;
        };
        let new = std::mem::replace(&mut o.transform, old);
        if new == old {
            return;
        }
        let (p, r, s) = (new.translation, new.rotation_deg, new.scale);
        self.exec(&format!(
            "object.set_transform id={id} tx={} ty={} tz={} rx={} ry={} rz={} sx={} sy={} sz={}",
            p.x, p.y, p.z, r.x, r.y, r.z, s.x, s.y, s.z
        ));
    }
}
