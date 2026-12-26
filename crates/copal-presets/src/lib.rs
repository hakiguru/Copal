//! Printer and resin templates, settings structs and personal presets.
//!
//! Copal ships no printers and no resins. Every printer and every resin is a file in the user
//! config folder (`<config>/presets/<kind>/<name>.toml`) and is never touched by updates.
//! Printer templates have their own folder (`presets/printers/`) and resin templates theirs
//! (`presets/resins/`): every `.toml` file in them is one printer or one resin.

pub mod settings;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use settings::{
    BaseKind, CostSettings, Currency, ExposureSettings, HollowSettings, LayoutSettings,
    MotionSettings, PriceUnit, PrintSettings, SupportLevel, SupportSettings, TipShape,
};

#[derive(Debug, thiserror::Error)]
pub enum PresetError {
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
    #[error("{0}: {1}")]
    Parse(String, toml::de::Error),
    #[error("could not write preset: {0}")]
    Write(#[from] toml::ser::Error),
    #[error("a preset name can not be empty")]
    EmptyName,
    #[error("{0}: only Copal presets (.toml) can be imported")]
    NotToml(PathBuf),
    #[error(
        "{0}: a Lychee preset (.lyr) is encrypted and Copal does not break that. Open the profile \
         in Lychee and type the values it shows into Copal (Settings → Resin)"
    )]
    Encrypted(PathBuf),
    #[error("{0}: the resin has no settings (add a [[profiles]] section with a printer)")]
    NoProfiles(String),
    #[error("{0}: {1}")]
    BadPrinter(String, String),
}

/// Is a printer confirmed by a real print?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Stable,
    #[default]
    Experimental,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    /// Pixels, X × Y.
    pub resolution: [u32; 2],
    /// Size of the display area in mm.
    pub size_mm: [f32; 2],
    #[serde(default)]
    pub mirror_x: bool,
    #[serde(default)]
    pub mirror_y: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub height_mm: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileInfo {
    /// File extension without the dot: `goo`, `ctb`, …
    pub format: String,
    /// The version of that format the printer reads, `V3.0` for `.goo`. Empty: not known.
    /// Copal writes `.goo` V3.0 and refuses to export for a printer that reads another version.
    #[serde(default)]
    pub format_version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Printer {
    /// `brand/model`. Personal printers without an id get `my/<file name>`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub brand: String,
    /// Personal printers without a model name get their file name.
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub status: Status,
    pub screen: Screen,
    pub build: Build,
    pub file: FileInfo,
    /// Where the numbers come from, for people reading the file (`values`, `spec`, …).
    #[serde(default)]
    pub sources: BTreeMap<String, String>,
}

impl Printer {
    pub fn name(&self) -> String {
        format!("{} {}", self.brand, self.model)
    }

    /// Size of one pixel in mm, X and Y.
    pub fn pixel_mm(&self) -> [f32; 2] {
        [
            self.screen.size_mm[0] / self.screen.resolution[0] as f32,
            self.screen.size_mm[1] / self.screen.resolution[1] as f32,
        ]
    }

    /// Build volume in mm: X, Y, Z.
    pub fn volume_mm(&self) -> [f32; 3] {
        [
            self.screen.size_mm[0],
            self.screen.size_mm[1],
            self.build.height_mm,
        ]
    }
}

/// Settings of one resin on one printer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResinProfile {
    pub printer: String,
    #[serde(flatten)]
    pub settings: PrintSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resin {
    /// `brand/name`. Personal resins without an id get `my/<file name>`.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub brand: String,
    /// Personal resins without a name get their file name.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub profiles: Vec<ResinProfile>,
}

impl Resin {
    pub fn title(&self) -> String {
        if self.color.is_empty() {
            format!("{} {}", self.brand, self.name)
        } else {
            format!("{} {} {}", self.brand, self.name, self.color)
        }
    }

    pub fn profile_for(&self, printer: &str) -> Option<&ResinProfile> {
        self.profiles.iter().find(|p| p.printer == printer)
    }
}

/// All printers and resins Copal knows about: built-in ones and the user's own.
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub printers: Vec<Printer>,
    pub resins: Vec<Resin>,
}

fn parse<T: DeserializeOwned>(name: &str, text: &str) -> Result<T, PresetError> {
    toml::from_str(text).map_err(|e| PresetError::Parse(name.to_string(), e))
}

impl Library {
    /// The user's own printers and resins from `user_dir` (see [`UserPresets`]).
    pub fn load(user: Option<&UserPresets>) -> Self {
        Self::load_checked(user).0
    }

    /// Like [`Library::load`], plus a message for every printer or resin file that could not be
    /// read, so the user learns why a file they dropped in a folder does not show up.
    pub fn load_checked(user: Option<&UserPresets>) -> (Self, Vec<String>) {
        let mut lib = Library::default();
        let mut problems = Vec::new();
        if let Some(user) = user {
            let (printers, bad) = user.load_printers();
            problems = bad;
            for p in printers {
                lib.printers.retain(|x| x.id != p.id);
                lib.printers.push(p);
            }
            let (resins, bad) = user.load_resins();
            problems.extend(bad);
            for r in resins {
                lib.resins.retain(|x| x.id != r.id);
                lib.resins.push(r);
            }
        }
        lib.sort();
        (lib, problems)
    }

    fn sort(&mut self) {
        self.printers.sort_by(|a, b| a.id.cmp(&b.id));
        self.resins.sort_by(|a, b| a.id.cmp(&b.id));
    }

    pub fn printer(&self, id: &str) -> Option<&Printer> {
        self.printers.iter().find(|p| p.id == id)
    }

    pub fn resin(&self, id: &str) -> Option<&Resin> {
        self.resins.iter().find(|r| r.id == id)
    }

    /// Resins that have a profile for this printer.
    pub fn resins_for<'a>(&'a self, printer: &'a str) -> impl Iterator<Item = &'a Resin> + 'a {
        self.resins
            .iter()
            .filter(move |r| r.profile_for(printer).is_some())
    }
}

/// Kinds of personal presets. Each kind is a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A whole printer ([`Printer`]): screen, build height, file format.
    Printer,
    /// A whole resin with its profiles ([`Resin`]).
    Resin,
    /// Exposure and layer settings ([`ExposureSettings`]).
    Exposure,
    /// Motion, waits and anti-aliasing ([`MotionSettings`]).
    Motion,
    Supports,
    Hollow,
    Layout,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Printer,
        Kind::Resin,
        Kind::Exposure,
        Kind::Motion,
        Kind::Supports,
        Kind::Hollow,
        Kind::Layout,
    ];

    pub fn folder(self) -> &'static str {
        match self {
            Kind::Printer => "printers",
            Kind::Resin => "resins",
            Kind::Exposure => "exposure",
            Kind::Motion => "motion",
            Kind::Supports => "supports",
            Kind::Hollow => "hollow",
            Kind::Layout => "layout",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL
            .into_iter()
            .find(|k| k.folder() == s || k.folder().trim_end_matches('s') == s)
    }
}

/// Turns a preset name into a safe file name.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() || c == '.' || c == '_' {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// The folder with the user's own presets.
#[derive(Debug, Clone)]
pub struct UserPresets {
    pub dir: PathBuf,
}

impl UserPresets {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path(&self, kind: Kind, name: &str) -> PathBuf {
        self.dir
            .join(kind.folder())
            .join(format!("{}.toml", slug(name)))
    }

    /// Names of saved presets of one kind, sorted.
    pub fn list(&self, kind: Kind) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.dir.join(kind.folder()))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                (p.extension()? == "toml").then(|| p.file_stem()?.to_str().map(String::from))?
            })
            .collect();
        names.sort();
        names
    }

    pub fn save<T: Serialize>(
        &self,
        kind: Kind,
        name: &str,
        value: &T,
    ) -> Result<PathBuf, PresetError> {
        if slug(name).is_empty() {
            return Err(PresetError::EmptyName);
        }
        let path = self.path(kind, name);
        let text = toml::to_string_pretty(value)?;
        let dir = path.parent().unwrap_or(&self.dir).to_path_buf();
        std::fs::create_dir_all(&dir).map_err(|e| PresetError::Io(dir, e))?;
        std::fs::write(&path, text).map_err(|e| PresetError::Io(path.clone(), e))?;
        Ok(path)
    }

    pub fn load<T: DeserializeOwned>(&self, kind: Kind, name: &str) -> Result<T, PresetError> {
        let path = self.path(kind, name);
        let text = std::fs::read_to_string(&path).map_err(|e| PresetError::Io(path.clone(), e))?;
        parse(&path.display().to_string(), &text)
    }

    pub fn delete(&self, kind: Kind, name: &str) -> Result<(), PresetError> {
        let path = self.path(kind, name);
        std::fs::remove_file(&path).map_err(|e| PresetError::Io(path, e))
    }

    /// The folder of one kind of presets (it may not exist yet).
    pub fn folder(&self, kind: Kind) -> PathBuf {
        self.dir.join(kind.folder())
    }

    /// Creates the folder of one kind and, for printers and resins, a short README with the file
    /// format, so someone who opens the folder knows what to put there. Returns the folder.
    /// The README is Copal's own file: it is rewritten when its text has changed, so the folder
    /// never keeps an outdated copy.
    pub fn ensure_folder(&self, kind: Kind) -> Result<PathBuf, PresetError> {
        let dir = self.folder(kind);
        std::fs::create_dir_all(&dir).map_err(|e| PresetError::Io(dir.clone(), e))?;
        let text = match kind {
            Kind::Printer => Some(PRINTER_README),
            Kind::Resin => Some(RESIN_README),
            _ => None,
        };
        if let Some(text) = text {
            let readme = dir.join("README.txt");
            if std::fs::read_to_string(&readme).ok().as_deref() != Some(text) {
                std::fs::write(&readme, text).map_err(|e| PresetError::Io(readme, e))?;
            }
        }
        Ok(dir)
    }

    /// The `.toml` files in the folder of one kind, sorted by name.
    fn toml_files(&self, kind: Kind) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.folder(kind))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
            })
            .collect();
        files.sort();
        files
    }

    /// Every `.toml` file in the printer folder, as it is named on disk, with what it holds.
    pub fn printer_files(&self) -> Vec<(PathBuf, Result<Printer, String>)> {
        self.toml_files(Kind::Printer)
            .into_iter()
            .map(|path| {
                let stem = file_stem(&path);
                let p = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|text| parse_printer(&stem, &text).map_err(|e| e.to_string()));
                (path, p)
            })
            .collect()
    }

    /// All personal printers, and a message for each file that could not be read.
    /// Missing ids, brands and model names are filled in from the file name.
    pub fn load_printers(&self) -> (Vec<Printer>, Vec<String>) {
        let mut printers = Vec::new();
        let mut problems = Vec::new();
        for (path, p) in self.printer_files() {
            match p {
                Ok(p) => printers.push(p),
                Err(e) => problems.push(problem(&path, e)),
            }
        }
        (printers, problems)
    }

    /// Deletes the file of a personal printer, found by its id. Returns the deleted file.
    pub fn delete_printer(&self, id: &str) -> Result<PathBuf, PresetError> {
        let path = self
            .printer_files()
            .into_iter()
            .find(|(_, p)| p.as_ref().is_ok_and(|p| p.id == id))
            .map(|(p, _)| p)
            .ok_or_else(|| {
                PresetError::Io(
                    self.folder(Kind::Printer).join(id),
                    std::io::ErrorKind::NotFound.into(),
                )
            })?;
        std::fs::remove_file(&path).map_err(|e| PresetError::Io(path.clone(), e))?;
        Ok(path)
    }

    /// Copies a printer template file into the printer folder after checking that it reads. The
    /// file keeps its name (and its comments). Returns the printer and where it went.
    pub fn import_printer(&self, file: &Path) -> Result<(Printer, PathBuf), PresetError> {
        let (stem, text) = read_preset_file(file)?;
        let printer = parse_printer(&stem, &text)?;
        let dir = self.ensure_folder(Kind::Printer)?;
        let dest = dir.join(format!("{}.toml", slug(&stem)));
        if dest != file {
            std::fs::write(&dest, &text).map_err(|e| PresetError::Io(dest.clone(), e))?;
        }
        Ok((printer, dest))
    }

    /// Imports a preset file of either kind: a file with a `[screen]` section is a printer,
    /// anything else is read as a resin.
    pub fn import(&self, file: &Path) -> Result<Imported, PresetError> {
        let (_, text) = read_preset_file(file)?;
        if is_printer_text(&text) {
            let (p, dest) = self.import_printer(file)?;
            Ok(Imported::Printer(p, dest))
        } else {
            let (r, dest) = self.import_resin(file)?;
            Ok(Imported::Resin(r, dest))
        }
    }

    /// Every `.toml` file in the resin folder, as it is named on disk, with what it holds.
    pub fn resin_files(&self) -> Vec<(PathBuf, Result<Resin, String>)> {
        self.toml_files(Kind::Resin)
            .into_iter()
            .map(|path| {
                let stem = file_stem(&path);
                let r = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|text| parse_resin(&stem, &text).map_err(|e| e.to_string()));
                (path, r)
            })
            .collect()
    }

    /// All personal resins, and a message for each file that could not be read.
    /// Missing ids, brands and names are filled in from the file name.
    pub fn load_resins(&self) -> (Vec<Resin>, Vec<String>) {
        let mut resins = Vec::new();
        let mut problems = Vec::new();
        for (path, r) in self.resin_files() {
            match r {
                Ok(r) => resins.push(r),
                Err(e) => problems.push(problem(&path, e)),
            }
        }
        (resins, problems)
    }

    /// Deletes the file of a personal resin, found by its id. Returns the deleted file.
    pub fn delete_resin(&self, id: &str) -> Result<PathBuf, PresetError> {
        let path = self
            .resin_files()
            .into_iter()
            .find(|(_, r)| r.as_ref().is_ok_and(|r| r.id == id))
            .map(|(p, _)| p)
            .ok_or_else(|| {
                PresetError::Io(
                    self.folder(Kind::Resin).join(id),
                    std::io::ErrorKind::NotFound.into(),
                )
            })?;
        std::fs::remove_file(&path).map_err(|e| PresetError::Io(path.clone(), e))?;
        Ok(path)
    }

    /// Copies a resin preset file into the resin folder after checking that it reads. The file
    /// keeps its name (and its comments). Returns the resin and where it went.
    pub fn import_resin(&self, file: &Path) -> Result<(Resin, PathBuf), PresetError> {
        let (stem, text) = read_preset_file(file)?;
        let resin = parse_resin(&stem, &text)?;
        let dir = self.ensure_folder(Kind::Resin)?;
        let dest = dir.join(format!("{}.toml", slug(&stem)));
        if dest != file {
            std::fs::write(&dest, &text).map_err(|e| PresetError::Io(dest.clone(), e))?;
        }
        Ok((resin, dest))
    }

    /// Changes whenever a file in the folder of `kind` is added, removed or edited.
    /// Cheap enough to call every second or two.
    pub fn signature(&self, kind: Kind) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut entries: Vec<(String, u64, Option<std::time::SystemTime>)> =
            std::fs::read_dir(self.folder(kind))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| {
                    let m = e.metadata().ok()?;
                    Some((
                        e.file_name().to_string_lossy().into_owned(),
                        m.len(),
                        m.modified().ok(),
                    ))
                })
                .collect();
        entries.sort();
        entries.hash(&mut h);
        h.finish()
    }

    /// Every preset of one kind that parses. Broken files are skipped.
    pub fn load_all<T: DeserializeOwned>(&self, kind: Kind) -> Vec<(String, T)> {
        self.list(kind)
            .into_iter()
            .filter_map(|n| self.load(kind, &n).ok().map(|v| (n, v)))
            .collect()
    }
}

/// What [`UserPresets::import`] added, and the file it went to.
#[derive(Debug, Clone, PartialEq)]
pub enum Imported {
    Printer(Printer, PathBuf),
    Resin(Resin, PathBuf),
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A message for a preset file that could not be read, starting with the file name.
fn problem(path: &Path, e: String) -> String {
    let file = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Parse errors already name the file.
    if e.starts_with(&file) || e.contains(".toml") {
        e
    } else {
        format!("{file}: {e}")
    }
}

/// Reads a preset file to import: its name without `.toml` and its text.
fn read_preset_file(file: &Path) -> Result<(String, String), PresetError> {
    let ext = file
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ext == "lyr" {
        return Err(PresetError::Encrypted(file.to_path_buf()));
    }
    if ext != "toml" {
        return Err(PresetError::NotToml(file.to_path_buf()));
    }
    let text = std::fs::read_to_string(file).map_err(|e| PresetError::Io(file.to_path_buf(), e))?;
    let stem = file_stem(file);
    if slug(&stem).is_empty() {
        return Err(PresetError::EmptyName);
    }
    Ok((stem, text))
}

/// Is this the text of a printer template? Printers have a `[screen]` section, resins never do.
pub fn is_printer_text(text: &str) -> bool {
    toml::from_str::<toml::Table>(text).is_ok_and(|t| t.get("screen").is_some_and(|v| v.is_table()))
}

/// Reads a personal printer file. `stem` is its file name without `.toml`.
fn parse_printer(stem: &str, text: &str) -> Result<Printer, PresetError> {
    let p: Printer = parse(&format!("{stem}.toml"), text)?;
    check_printer(p, stem)
}

/// Checks a printer template and fills in what is missing, the way a file read from disk is
/// treated. `stem` is the name of its file without `.toml`.
pub fn check_printer(mut p: Printer, stem: &str) -> Result<Printer, PresetError> {
    let name = format!("{stem}.toml");
    if p.model.trim().is_empty() {
        p.model = stem.to_string();
    }
    if p.brand.trim().is_empty() {
        p.brand = "My".into();
    }
    if p.id.trim().is_empty() {
        p.id = format!("my/{}", slug(stem));
    }
    let bad = |reason: &str| Err(PresetError::BadPrinter(name.clone(), reason.to_string()));
    if p.screen.resolution.contains(&0) {
        return bad("`resolution` needs two numbers above 0 (pixels, X and Y)");
    }
    if p.screen.size_mm.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return bad("`size_mm` needs two numbers above 0 (the display area in mm)");
    }
    if !p.build.height_mm.is_finite() || p.build.height_mm <= 0.0 {
        return bad("`height_mm` must be above 0");
    }
    if p.file.format.trim().is_empty() {
        return bad("`format` is empty (for example \"goo\")");
    }
    p.file.format = p.file.format.trim().trim_start_matches('.').to_lowercase();
    Ok(p)
}

/// Reads a personal resin file. `stem` is its file name without `.toml`.
fn parse_resin(stem: &str, text: &str) -> Result<Resin, PresetError> {
    let mut r: Resin = parse(&format!("{stem}.toml"), text)?;
    if r.name.trim().is_empty() {
        r.name = stem.to_string();
    }
    if r.brand.trim().is_empty() {
        r.brand = "My".into();
    }
    if r.id.trim().is_empty() {
        r.id = format!("my/{}", slug(stem));
    }
    if r.profiles.is_empty() {
        return Err(PresetError::NoProfiles(r.title()));
    }
    Ok(r)
}

/// What the README in the personal resin folder says.
pub const RESIN_README: &str = include_str!("resin-readme.txt");

/// What the README in the personal printer folder says.
pub const PRINTER_README: &str = include_str!("printer-readme.txt");

/// A small `.goo` printer for tests and examples: 200 × 100 × 200 mm, 20 µm pixels. Its id is
/// `my/test-printer`.
pub const TEST_PRINTER_TOML: &str = "id = \"my/test-printer\"\n\
    brand = \"Test\"\n\
    model = \"Printer\"\n\
    status = \"experimental\"\n\
    \n\
    [screen]\n\
    resolution = [10000, 5000]\n\
    size_mm = [200.0, 100.0]\n\
    mirror_x = false\n\
    mirror_y = true\n\
    \n\
    [build]\n\
    height_mm = 200.0\n\
    \n\
    [file]\n\
    format = \"goo\"\n\
    format_version = \"V3.0\"\n";

/// The printer of [`TEST_PRINTER_TOML`].
pub fn test_printer() -> Printer {
    parse_printer("test-printer", TEST_PRINTER_TOML).expect("the test printer template is valid")
}

/// Where personal presets live inside a config folder.
pub fn user_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("presets")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_built_in() {
        let lib = Library::default();
        assert!(lib.printers.is_empty() && lib.resins.is_empty());
        let p = test_printer();
        assert_eq!(p.id, "my/test-printer");
        assert_eq!(p.volume_mm(), [200.0, 100.0, 200.0]);
        assert_eq!(p.pixel_mm(), [0.02, 0.02]);
    }

    #[test]
    fn user_presets_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserPresets::new(dir.path());
        let s = SupportSettings {
            overhang_angle_deg: 50.0,
            ..SupportSettings::default()
        };
        user.save(Kind::Supports, "My Heavy / big", &s).unwrap();
        assert_eq!(user.list(Kind::Supports), vec!["my-heavy-big"]);
        let back: SupportSettings = user.load(Kind::Supports, "my-heavy-big").unwrap();
        assert_eq!(back, s);
        user.delete(Kind::Supports, "my-heavy-big").unwrap();
        assert!(user.list(Kind::Supports).is_empty());
        assert!(matches!(
            user.save(Kind::Supports, " / ", &s),
            Err(PresetError::EmptyName)
        ));
    }

    #[test]
    fn a_resin_file_saved_again_replaces_the_older_one() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserPresets::new(dir.path());
        let mut r = Resin {
            id: "my/test".into(),
            brand: "My".into(),
            name: "Test".into(),
            color: "Grey".into(),
            profiles: vec![ResinProfile {
                printer: "my/test-printer".into(),
                settings: PrintSettings::default(),
                source: None,
            }],
        };
        user.save(Kind::Resin, "test", &r).unwrap();
        r.profiles[0].settings.exposure.exposure_s = 1.7;
        user.save(Kind::Resin, "test", &r).unwrap();
        let lib = Library::load(Some(&user));
        let got = lib.resin("my/test").unwrap();
        assert_eq!(got.profiles[0].settings.exposure.exposure_s, 1.7);
        assert_eq!(lib.resins.iter().filter(|r| r.id == got.id).count(), 1);
    }

    #[test]
    fn dropped_and_imported_resin_files() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserPresets::new(dir.path().join("presets"));
        let folder = user.ensure_folder(Kind::Resin).unwrap();
        assert!(folder.join("README.txt").exists());
        // A minimal hand-written file dropped into the folder.
        std::fs::write(
            folder.join("Tough Grey.toml"),
            "[[profiles]]\nprinter = \"my/test-printer\"\nexposure_s = 1.6\n",
        )
        .unwrap();
        std::fs::write(folder.join("broken.toml"), "brand = \n").unwrap();
        std::fs::write(folder.join("empty.toml"), "name = \"Nothing\"\n").unwrap();
        let (lib, problems) = Library::load_checked(Some(&user));
        let r = lib.resin("my/tough-grey").expect("dropped file is loaded");
        assert_eq!(r.brand, "My");
        assert_eq!(r.name, "Tough Grey");
        let p = r.profile_for("my/test-printer").unwrap();
        assert_eq!(p.settings.exposure.exposure_s, 1.6);
        assert_eq!(
            p.settings.exposure.layer_height_mm,
            ExposureSettings::default().layer_height_mm
        );
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().any(|m| m.starts_with("broken.toml")));
        assert!(problems.iter().any(|m| m.contains("no settings")));

        // Import copies a file from elsewhere, keeps its text, refuses other formats.
        let src = dir.path().join("Siraya Fast.toml");
        std::fs::write(
            &src,
            "# shared by a friend\nid = \"siraya/fast-grey\"\nbrand = \"Siraya Tech\"\nname = \"Fast\"\n[[profiles]]\nprinter = \"my/test-printer\"\n",
        )
        .unwrap();
        let before = user.signature(Kind::Resin);
        let (r, dest) = user.import_resin(&src).unwrap();
        assert_eq!(r.id, "siraya/fast-grey");
        assert_eq!(dest, folder.join("siraya-fast.toml"));
        assert!(
            std::fs::read_to_string(&dest)
                .unwrap()
                .starts_with("# shared by a friend")
        );
        assert_ne!(user.signature(Kind::Resin), before);
        assert!(
            Library::load(Some(&user))
                .resin("siraya/fast-grey")
                .is_some()
        );
        assert_eq!(
            user.delete_resin("my/tough-grey").unwrap(),
            folder.join("Tough Grey.toml")
        );
        assert!(Library::load(Some(&user)).resin("my/tough-grey").is_none());
        let lyr = dir.path().join("x.lyr");
        std::fs::write(&lyr, "x").unwrap();
        assert!(matches!(
            user.import_resin(&lyr),
            Err(PresetError::Encrypted(_))
        ));
        let other = dir.path().join("x.txt");
        std::fs::write(&other, "x").unwrap();
        assert!(matches!(
            user.import_resin(&other),
            Err(PresetError::NotToml(_))
        ));
    }

    #[test]
    fn an_outdated_readme_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserPresets::new(dir.path().join("presets"));
        let folder = user.ensure_folder(Kind::Printer).unwrap();
        let readme = folder.join("README.txt");
        std::fs::write(&readme, "an old text with an old example").unwrap();
        user.ensure_folder(Kind::Printer).unwrap();
        assert_eq!(std::fs::read_to_string(&readme).unwrap(), PRINTER_README);
    }

    #[test]
    fn printer_templates_in_their_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        let user = UserPresets::new(dir.path().join("presets"));
        let folder = user.ensure_folder(Kind::Printer).unwrap();
        assert_eq!(folder, dir.path().join("presets").join("printers"));
        assert!(folder.join("README.txt").exists());
        assert_ne!(folder, user.folder(Kind::Resin));
        // A minimal hand-written template dropped into the folder.
        let text = "[screen]\nresolution = [1000, 500]\nsize_mm = [100.0, 50.0]\n\
                    [build]\nheight_mm = 150.0\n[file]\nformat = \".GOO\"\n";
        std::fs::write(folder.join("Test Printer.toml"), text).unwrap();
        std::fs::write(
            folder.join("broken.toml"),
            "[screen]\nresolution = [0, 5]\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("flat.toml"),
            "[screen]\nresolution = [10, 10]\nsize_mm = [1.0, 1.0]\n\
             [build]\nheight_mm = 0.0\n[file]\nformat = \"goo\"\n",
        )
        .unwrap();
        let (lib, problems) = Library::load_checked(Some(&user));
        let p = lib.printer("my/test-printer").expect("dropped template");
        assert_eq!((p.brand.as_str(), p.model.as_str()), ("My", "Test Printer"));
        assert_eq!(p.file.format, "goo");
        assert_eq!(p.volume_mm(), [100.0, 50.0, 150.0]);
        assert_eq!(p.status, Status::Experimental);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().any(|m| m.starts_with("broken.toml")));
        assert!(problems.iter().any(|m| m.contains("height_mm")));
        // A template saved again under the same name replaces the older one.
        let mut mine = lib.printer("my/test-printer").unwrap().clone();
        mine.build.height_mm = 123.0;
        user.save(Kind::Printer, "Test Printer", &mine).unwrap();
        let lib = Library::load(Some(&user));
        assert_eq!(
            lib.printer("my/test-printer").unwrap().build.height_mm,
            123.0
        );
        assert_eq!(
            lib.printers
                .iter()
                .filter(|p| p.id == "my/test-printer")
                .count(),
            1
        );

        // Import tells printers and resins apart and puts each in its own folder.
        let src = dir.path().join("Shared Printer.toml");
        std::fs::write(&src, format!("# from a friend\nbrand = \"Acme\"\n{text}")).unwrap();
        match user.import(&src).unwrap() {
            Imported::Printer(p, dest) => {
                assert_eq!(p.id, "my/shared-printer");
                assert_eq!(dest, folder.join("shared-printer.toml"));
            }
            other => panic!("{other:?}"),
        }
        let resin = dir.path().join("Some Resin.toml");
        std::fs::write(&resin, "[[profiles]]\nprinter = \"my/test-printer\"\n").unwrap();
        match user.import(&resin).unwrap() {
            Imported::Resin(r, dest) => {
                assert_eq!(r.id, "my/some-resin");
                assert_eq!(dest, user.folder(Kind::Resin).join("some-resin.toml"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(
            user.delete_printer("my/shared-printer").unwrap(),
            folder.join("shared-printer.toml")
        );
        assert!(
            Library::load(Some(&user))
                .printer("my/shared-printer")
                .is_none()
        );
    }

    #[test]
    fn kinds_parse() {
        assert_eq!(Kind::parse("printer"), Some(Kind::Printer));
        assert_eq!(Kind::parse("printers"), Some(Kind::Printer));
        assert_eq!(Kind::parse("resin"), Some(Kind::Resin));
        assert_eq!(Kind::parse("supports"), Some(Kind::Supports));
        assert_eq!(Kind::parse("support"), Some(Kind::Supports));
        assert_eq!(Kind::parse("hollow"), Some(Kind::Hollow));
        assert_eq!(slug("Tough Grey (50 um)"), "tough-grey-50-um");
    }
}
