# Copal — project context

This file is the shared context for anyone working on Copal: people and AI coding agents.
Read it before changing anything. Keep it short and up to date.

## What we are building

Copal is a free, open-source (MIT) slicer for MSLA / LCD resin 3D printers.

- **Design** feels like LycheeSlicer: dark, clean, modern, a big viewport, a clear
  step-by-step workflow (Layout → Prepare → Export).
  We take the *feel*, not the assets: no copied icons, images, texts or layouts pixel-for-pixel.
- **Features** match LycheeSlicer and Chitubox combined, with every feature available in the GUI.
- **Editing** works like Blender: Object mode and Edit mode, G/R/S hotkeys, axis locks,
  modifiers, full undo/redo.
- **Terminal**: everything the GUI can do, the CLI can do too. A user must be able to work
  with Copal using only the terminal.
- **No ads, no accounts, no telemetry, no paywalls. Ever.**

## The three editions

| Binary | What it is | Targets |
|---|---|---|
| `copal` | Full GUI | Windows, Linux |
| `copal-lite` | Simple, fast GUI with the same features | Linux first (Windows too, cheap to add) |
| `copal-cli` | Command line, interactive shell and TUI | Everywhere, ships inside both packages |

**Copal Lite rules:** same engine and same features as the full app. Only the presentation is
cut down: no animations, no fancy materials, no heavy effects, simple panels like mslicer.
It must run on an old laptop with integrated graphics, on OpenGL 2.1 / GLES 2, with software
rendering (Mesa llvmpipe) as a fallback, and on a system without a desktop
(from a bare TTY through the `cage` kiosk compositor, or as a TUI).

## Packaging targets

- **Windows:** installer (Inno Setup `.exe`) and portable `.zip`.
- **Linux:** AppImage, `.deb`, `.rpm`, AUR (`copal-bin`, `copal-lite-bin`, `copal-git`), Flatpak, `.tar.gz`.
- Both `copal` and `copal-lite` get every Linux format. Every package gives the command `copal`
  (the lite package links it to `copal-lite`). Removing a package removes settings, autosave and
  print history; the presets in `~/.config/copal/presets` stay (`packaging/linux/user-data-cleanup.sh`).

## Presets

- Copal ships no printers, resins or settings presets: the user adds them as files in the config folder.
- `my-presets/` (not tracked) holds the project owner's own printer and resin files. Nothing in the
  tracked project may name their printer, resin or settings.
- See `docs/FORMATS.md` and `docs/PRESETS.md`.

## Tech stack (decided)

- **Language:** Rust (stable). One Cargo workspace.
- **GUI:** `egui` + `eframe` with `glow`. Both apps share one OpenGL renderer that works on
  OpenGL 2.1 / GLES 2 / GL 3 core and Mesa llvmpipe.
- **CLI:** `clap`. The shell (`copal-shell`) is shared by `copal-cli shell` and the GUI consoles.
- **Details:** `docs/ARCHITECTURE.md`.

## Ground rules

1. **One action system.** Every user action is a `Command` in `copal-core`. GUI buttons, hotkeys,
   the CLI, the built-in console and undo/redo all go through it. No feature lives only in the GUI.
2. **Engine first.** Logic lives in library crates. GUI crates only draw and dispatch commands.
3. **Permissive dependencies only:** MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0 (as a library).
   No GPL/AGPL code or crates. Checked by `cargo deny`.
4. **Clean-room.** Do not copy code from GPL/AGPL projects (mslicer, UVtools, PrusaSlicer) or from
   closed slicers (Lychee, Chitubox). Reading public docs about file formats is fine.
   Testing our output with those tools is fine.
5. **Never decompile, unpack or reverse-engineer LycheeSlicer or Chitubox binaries**, and never
   extract their preset databases. Lychee is studied only as a black box: by using it, by its
   public docs, changelogs and videos, and by looking at the output files it produces from our own
   test models. We copy *results and behaviour goals*, never code or data. See `docs/RESEARCH.md`.
6. **Presets are our own data**, compiled from manufacturer specs, manufacturer exposure charts and
   real test prints, with a source for every value. Resin settings are personal (printer, color,
   batch, temperature), so the calibration wizard is the main way to get them, not the database.
7. **Performance matters.** Big models (millions of triangles) and 16K screens are the normal case.
8. **Tests:** every file format has round-trip tests and a golden sample. Slicing has image tests.
9. **Languages:** UI in English and Russian from day one (`fluent`). Code, comments and commits in English.
10. **Commits and changelogs:** short, plain English, ready for GitHub.
    The author is the project owner only. **Never add AI co-author or session trailers**
    (`Co-Authored-By: …`, `Claude-Session: …` and similar) to commits, PRs or releases.

## Releases

- Every version (each roadmap milestone and every fix release after it) gets its own commit(s),
  a git tag `vX.Y.Z` and a **GitHub Release** with a changelog.
- To release: bump `version` in the root `Cargo.toml`, add a `## X.Y.Z` section to `CHANGELOG.md`,
  push to `main`. `.github/workflows/release.yml` builds, tags and publishes by itself.
- The changelog is plain English, short bullets, ready to paste, no "see README" pointers.
  Same text goes to `CHANGELOG.md`.
- CI attaches all packages to the release (see `docs/ARCHITECTURE.md` → Packaging).
- Releases are normal (not pre-release), so GitHub shows the newest one as "Latest".

## Test hardware

No fixed test printer. A printer file is added by hand in the config folder; a printer counts as
confirmed only after someone reports a successful print of a file sliced by Copal.

## Repository map

```
assets/            logo, the script that draws it, test-models/ (our own small test models)
docs/ROADMAP.md    milestones and tasks
docs/ARCHITECTURE.md  crates, data flow, tech choices
docs/FORMATS.md    printer file formats and priorities
docs/PRESETS.md    printer and resin database format
docs/UI.md         layout of both apps and hotkeys
docs/FEATURES.md   feature checklist vs Lychee Lite / Plus and Chitubox
docs/RESEARCH.md   how we study Lychee and other slicers (black-box only)
docs/CALIBRATION.md  calibration wizard: finding exposure for your resin batch
CHANGELOG.md       release notes
my-presets/        the owner's own printer and resin files (not tracked, not part of the app)
packaging/         installers: Linux (deb, rpm, AppImage, AUR, Flatpak) and Windows (Inno Setup)
docs/research/     black-box notes about other slicers
wiki/              wiki pages (published automatically)
```

The user guide is the GitHub wiki. Edit pages in `wiki/` in this repo — a GitHub Action
(`.github/workflows/wiki.yml`) publishes them to the wiki on every push to `main`.
When a feature lands, update its wiki page and remove the "planned" banner.

```
crates/copal-core       document, Command system, undo/redo, text language, .copal files,
                        project settings, print history, app settings
crates/copal-mesh       triangle mesh, STL/OBJ/3MF import, binary mesh format, ray casts
crates/copal-presets    printer and resin templates, settings structs, personal presets
crates/copal-slice      layer rasterizer (body / cut / keep windings, anti-aliasing, streaming rows)
crates/copal-formats    .goo writer/reader, thumbnails, export of a project
crates/copal-supports   support generator (islands, overhangs, lattice of braces, raft), hollowing,
                        drain holes, automatic orientation
crates/copal-shell      shell commands shared by the GUI consoles and copal-cli shell
crates/copal-ui-common  theme, crystal borders, widgets, OpenGL 3D view, gizmos, panels
crates/copal-*          other engine crates (stubs until their milestone)
apps/copal              full app        apps/copal-lite   Lite        apps/copal-cli   CLI
tools/ui-shot.sh        screenshot an app in a virtual display (Xvfb) to check the UI
tools/goocheck          independent .goo checker in Go: `go run ./tools/goocheck -islands part.goo`
                        (SHOT_KEYS="2 ctrl+p" presses keys first)
```

## Working on the code

- Before a commit: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`. CI runs the same plus `cargo deny`.
- UI changes: check them with `tools/ui-shot.sh` (add `--interact` to click and type).
- `unsafe` is denied everywhere except the OpenGL renderer (`copal-ui-common/src/render.rs`).
- Slicing crates are optimized in debug builds too (see `[profile.dev.package…]` in `Cargo.toml`).
- The `.goo` image orientation is confirmed against Lychee with the F test model (0.2), and a file
  sliced by Copal printed correctly on a real printer (reported 2026-12-25): the format is *stable*.
  Any other format is called *stable* only after a real print.
- Supports, hollowing, drain holes and orientation live in `copal-supports` (engine) and
  `copal-core/src/prepare.rs` (commands); the Prepare tools panel is `copal-ui-common/src/prep.rs`.
  Supports are stored relative to the object position; rotate / scale / mirror clear them, move
  keeps them.
- A support is one swept tube (`copal-supports/src/geometry.rs`): a ball at the tip (`tip_shape`,
  sphere by default), a cone up to the body, bends rounded with an arc, a body that tapers from
  `diameter_mm` to `body_base_diameter_mm`, and a cone foot (`base_diameter_mm`, `base_height_mm`).
  `tip_break_mm` pinches the tip so it snaps off there. `build_mesh` takes the support settings;
  the tip depth is the apex of the ball. Never go back to separate frustums and balls at the joints.
- Drain holes are placed by `copal_supports::hollow::place_drain_holes`: it finds the pools of
  resin in the hollow (dips of its floor with no way down), gives every pool a hole at its lowest
  point and big pools a second one for air, and only where the hole opens the hollow over its
  whole width and stays inside the model. Holes placed by click stay (`DrainHole::auto`).
- In the Prepare panel the checkbox in front of a step says whether "Prepare for printing" runs
  it. A step shows a loading sign for at least half a second, then a tick or a cross at the right
  of its name.
- Automatic supports have three levels (`SupportSettings::level`: light, medium, heavy). The level
  decides which contact classes are generated and how close they stand (`Plan` in
  `copal-supports/src/generate.rs`): light = islands, start zone, overhangs and a wide grid on
  steep faces; medium adds thin parts that lean out and faces that lean further; heavy adds every
  face that looks down and thin parts of any size. Default is medium.
- A support placed by hand is always tied to its neighbours (`link_new`: braces, or a bar where
  there is no room for braces). Removing a support removes its ties, and what is left is tied
  together again (`relink`). In the apps: click tools Add (A) and Erase (E), "Linked" selects
  everything tied to the selection.
- The base of the supports ends at the plate. Seen from below, the plate hides models and
  supports: only the outline of the base is drawn (`SupportSet::base_outline`), in the 3D view
  and in `copal-cli render --view under|bottom`.
- A slice has three kinds of triangles (`Slicer::with_cuts`): the **body** (all shells of the models,
  a union), **cuts** (hollows and drain holes, inside out, removed from the body) and **keep**
  (supports, printed whatever the cuts say). Never add a hollow or a hole as plain body triangles.
- The order in Prepare is orientation → hollow → drain holes → supports, and `object.prepare`
  does all of it. Supports look at the hollow and the holes, so they come last.
- To look at a result without a screen: `copal-cli render project.copal -o out.png --view front`.
- The layer slider of the 3D view cuts at the middle of the chosen layer and closes the cut with
  the real cross-section of that layer (`copal_slice::cross_section` → `section_quads`, drawn in
  `view3d.rs`), and the wall of a hollow is drawn where the cut opens it. A cut model must never
  look like an empty shell. `view cut <number>|all` in the console, `copal-cli render --cut <n>`.
- Supports never stand on faces buried inside another shell of the model (`Bvh::winding`), and
  short model-to-model supports are only for islands. The base under supports is raft, pads or grid
  (`SupportSet::rebuild_base`).
- Keyboard shortcuts are actions in `copal-ui-common/src/hotkeys.rs` (`ACTIONS`); users can change
  them. UI hints get keys from `Workspace::key_text`, never as fixed strings.
- The app settings window is called **Settings** (was "Preferences"; action id `settings_window`,
  console `settings window`). Every setting is in `copal_core::Settings` with a text key for
  `settings key=value`, and does something: look, 3D view, prepare, files, history, slicing,
  console.
- The window is "Copal Slicer <version>"; `copal-ui-common/src/desktop.rs` gives AppImage and
  tar.gz users a desktop entry so the taskbar shows the logo.
- Panels are laid out by one question: where would the user click first for this? See `docs/UI.md`.
- Personal resins: any `.toml` in `<config>/presets/resins/`, reloaded while the apps run
  (`copal-ui-common/src/resins.rs`). Lychee `.lyr` files are encrypted: don't try to read them; the
  apps say so when one is dropped or imported.
- A printer file holds the screen, the build height and the file format with its version, and
  nothing else (no motion, no thumbnails). `format_version` is checked at export, and so are the
  print settings: what no printer could print is refused there (`check_printable`).
- `UserPresets::ensure_folder` rewrites the `README.txt` of the printer and resin folders when its
  text has changed, so a folder never keeps an old copy.
- Two themes, each dark or light: **Default** (neutral, simple orange outlines) and **Art** (amber
  crystal borders). Widgets never hard-code colors: take them from `Look::pal` (`palette.rs`)
  and draw outlines with `Look::outline`, which picks the right style. Default is what users see first.
- Every text of the windows, menus, hints and dialogs goes through `t!("id")`
  (`copal-ui-common/src/i18n.rs`) and lives in `crates/copal-ui-common/locales/<en|ru>/<module>.ftl`,
  one file per source module; `Settings::language` switches them (auto, en, ru). The console, the
  CLI and the names of commands, settings and files stay English, and so do the texts that come
  from the engine (why a preset file was not read, system errors). A test fails when the two files
  differ or when the code asks for an id that no file has.
- `HANDOFF.md` in the repo root and `scratch/` are not tracked. They hold the notes of the last
  session (state, open questions, how to run and check things on that machine) and its test
  files. Read `HANDOFF.md` before starting; leave it for the next one.

<!-- marker-test -->
