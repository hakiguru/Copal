# Roadmap

Each milestone ends with: commits → tag `vX.Y.Z` → **GitHub Release with a plain-English changelog**
and packages built by CI. Fix releases (`0.3.1`, …) follow the same steps.
Tasks are rough; they turn into GitHub issues when the milestone starts.
The full feature list with sources is in `docs/FEATURES.md`.

## How the plan is ordered

- One theme per version, and one sentence that says when it is done.
- Nearest first: the model (0.5), reach (0.6, 0.8), print quality (0.7), then getting ready for 1.0 (0.9).
- Every feature is a `Command` in `copal-core` first, then the CLI, then the window.
- Copal ships no printers and no resins. They come from the user's own files and from the community
  presets section on GitHub (0.6).
- Nothing here names a printer or a resin.

---

## Research track (runs alongside everything)

Black-box study of LycheeSlicer and Chitubox, rules in `docs/RESEARCH.md`.

- [ ] Build the research model set (`tests/samples/research/`)
- [ ] Record Lychee auto supports on each model (Lite, then Plus trial): counts, sizes, spacing, rafts
- [ ] Record hollowing, drain holes, orientation and arrange results
- [ ] Record UI flow screenshots for each workflow step → design notes for `docs/UI.md`
- [ ] Collect manufacturer exposure charts (Elegoo, Anycubic, Siraya Tech, Phrozen, …)
- [ ] Read public papers on support generation and hollowing

---

## Distribution track

- [x] Release files: Windows installer + portable exe, deb, rpm, AppImage, Flatpak bundle, PKGBUILD (0.0.2)
- [ ] AUR: publish `copal-bin` and `copal-lite-bin` (needs an AUR account and an SSH key secret)
- [ ] apt repository on GitHub Pages, signed with a project GPG key → `sudo apt install copal`
- [ ] Flathub: from-source manifest (vendored Cargo crates), screenshots, submission PR — once the
      app slices (Flathub does not accept placeholder apps)
- [ ] winget and Scoop manifests for Windows
- [ ] Code signing for the Windows installer (avoids the SmartScreen warning)

---

## 0.0 — Foundation ✅ released

- [x] Cargo workspace with all crates from `docs/ARCHITECTURE.md` (stubs for later ones)
- [x] GitHub Actions: build + test on Linux and Windows, `cargo fmt`, `clippy`, `cargo deny`
- [x] Release workflow: on tag, build everything, create a GitHub Release, attach packages,
      take the changelog from `CHANGELOG.md`
- [x] `Command` trait, `Document`, undo/redo stack in `copal-core`
- [x] Text command language shared by CLI, console and scripts
- [x] `.copal` project file v1 (save / load)
- [x] `copal-cli`: `new`, `info`, `run`, `script`, `commands`, `--json`
- [x] Preview apps: amber theme with crystal borders, simple 3D view, inspector, console
- [x] Issue templates: bug, feature, printer test report, resin test report

---

## 0.1 — It slices ✅ released

- [x] Mesh import: STL (binary + ASCII), OBJ, 3MF
- [x] Transforms: move, rotate, scale, mirror, duplicate, drop to plate, arrange
- [x] CPU slicer: plane cut → oriented segments → non-zero winding scanline, multithreaded
- [x] Anti-aliasing (sub-rows + exact coverage), grey levels
- [x] Bottom layers, transition layers, wait times, two-stage lift / retract
- [x] `.goo` writer + reader, checked against files from another slicer that printed well
- [x] Thumbnails from a tiny software renderer
- [x] Preset library compiled in from `presets/`, personal presets (resin, exposure, motion,
      supports, hollow, layout)
- [x] Print history with project snapshots, ratings and notes
- [x] OpenGL 3D view (GL 2.1 / GLES 2 / GL 3 core), perspective camera, picking
- [x] Move / rotate / scale gizmos with adjustable size, drag models over the plate
- [x] Layout / Prepare / Export steps, settings tabs, resizable panels, layer preview
- [x] Background export with progress and cancel
- [x] `copal-shell`: one set of commands for the console and `copal-cli shell`
- [x] CLI: import, export, history, presets, printers, resins, inspect
- [x] **Confirm image orientation** of `.goo` files against Lychee with the F test model (0.2)
- [x] A test print on a real printer (reported 2026-12-25: a model sliced by Copal printed correctly)
- [ ] Benchmarks in CI (0.9)

**Done when:** a model sliced by Copal prints correctly on a real printer.

---

## 0.2 — Supports, hollowing, drain holes (released)

Supports moved ahead of orientation: they are what makes a complex figure part printable.

- [x] Auto supports: light / medium / heavy presets, settings from the Supports tab
- [x] Modes: Auto (islands + overhangs) and Islands only
- [x] The tilted XYZ cube holds (regression test), every island of the Armadillo test model supported
- [x] Support geometry: tips, bodies, bends around the model, feet on the model, braces, raft
- [x] Auto bracing (spanning tree of neighbours, zigzag braces)
- [x] Manual supports: click to add one, it braces itself to its neighbours when the option is on
- [x] Select, resize and delete supports; supports move with their model
- [x] Island detection from the layers, shown in the 3D view
- [x] Hollowing 3D (voxel distance field + surface nets), wall thickness, precision
- [x] Drain holes: click to place, size and depth, real holes in the slices
- [x] CLI and console: `supports.*`, `holes.*`, `object.hollow`, `supports`, `islands`, `hollow`
- [x] Side panels fold away like IntelliJ tool windows (Alt+1/2/3)
- [x] Personal resins: form in the Resin tab, import, resin folder watched while the app runs
- [x] `.goo` image orientation confirmed against Lychee

---

## 0.3 — One-click prepare, orientation, smarter supports, hotkeys, printer templates (released)

Asked for after using 0.2: supports like the big slicers place them, fewer bugs when
moving models, buttons in better places, templates for printers, keys for everything. Then, to
print a bulky hollow part: the best angle, supports that hold each other, holes that work, and a
panel where the first button you look for is the right one.

- [x] Auto orientation (`object.orient`, `copal-supports/src/orient.rs`): about 700 directions
      scored by biggest layer, growth, overhang and height; goals balanced / strong / supports / fast
- [x] One-step prepare (`object.prepare`, `prepare`, Ctrl+P): orient → hollow → holes → supports →
      checks, one undo step
- [x] Supports tied into one lattice: every trunk braced to its three nearest neighbours plus a
      spanning tree; 45° braces; tall supports get thicker
- [x] Manual supports join a trunk next to them, or get braces to the trunks around them
- [x] Hollow-aware supports: islands inside the hollow stand on its floor; a last-resort strut
      for islands with no way down; supports hold the rim of a drain hole and keep out of it
- [x] Drain holes: two per separate hollow, depth by itself for holes by click, `hole_check`
      (closed hollows, blind holes, single hole)
- [x] Slicer: body / cut / keep classes, so overlapping shells are one solid and hollows are cut
      out of all of them; the two triangles of an edge give the same crossing point (no lost rows)
- [x] Prepare panel in working order: Ready in one click, 1 Orientation, 2 Hollow, 3 Drain holes,
      4 Supports; the support preset in use is outlined
- [x] `copal-cli render`: a picture of the plate from the terminal

- [x] Auto supports find lowest points, free rims of overhangs and downward ridges, then lay an
      even honeycomb grid over overhangs (`find_overhangs`); the same model always gets the same set
- [x] Parenting: close supports share a trunk
- [x] Islands in tight spots get a short, thin support; island search scales with the model size
- [x] `overhangs` report; faces on the plate are not overhangs
- [x] Hollowing: small pockets filled, voxel size grows with the model, less memory, a report
- [x] Auto drain holes at the lowest points of the hollow (`holes.auto`)
- [x] Layout fixes: pick at the press point, scale around the middle, no jump in flat views,
      never below the plate, back to the plate when supports are lost, cached bounds
- [x] Models outside the build volume are marked; drag readout under the view
- [x] Tool panels in rows of equal buttons; On plate, Center, Reset all
- [x] Hotkeys for almost every action and a shortcut window (F1)
- [x] Personal printer templates in `presets/printers/`, import that tells printers from resins
- [x] Console: `step`, `select`, `view`, `tool`, `panel`, `hotkeys`; shell: `holes`, `overhangs`,
      `unhollow`, `arrange`, `drop`, `center`; `object.center`, `object.reset`

---

## 0.4 — Polish of the full app ✅ released (0.4.0 – 0.4.3)

- [x] Orientation over all axes: steadiness and upright faces in the score, walls only for hollows
- [x] No support stubs: buried faces of overlapping parts, narrow grooves, short model-to-model
      supports only for islands
- [x] Support base: raft, pads or grid
- [x] Layer slider in the 3D view, closed with the real cross-section of the layer
- [x] Print time, resin volume, weight and cost estimate
- [x] Editable hotkey map (F1, `key.<action>` in the app settings)
- [x] Taskbar name and icon for every package (AppImage writes its own desktop entry)
- [x] Three levels of automatic supports, Erase tool, "Linked" selection
- [x] Support geometry: one swept tube, ball tip with a break point, round bends and feet
- [x] Settings window with working settings; autosave of an unsaved project
- [x] Nothing built in: printers and resins are files, names are never stored, export refuses what
      no printer could print
- [x] `.goo` printed on a real printer: the format is stable

What was planned here and moved on:

- Nicer material, outlines, shadows → 0.9
- Undo/redo history panel, macro recording → 0.9
- Local backups, reload a model when its file changes → 0.9
- Full calibration wizard UI → 0.7
- Picture view → later ideas

---

## Localization track

The UI is English and Russian (`fluent`). Every text of the windows goes through one translation
layer; the console, the CLI and the names of commands stay English.

- [x] 0.4.4: one translation layer, English and Russian bundles, language choice in Settings
      (Auto, English, Русский), a check that fails when the code asks for a message the files do
      not have

---

## 0.5 — The model: scale, repair, operations

Asked for after the first prints: scale a model the way a person thinks about size, fix a broken
mesh without leaving Copal, and do the few operations a figure needs.

**Scale**

- [ ] Exact size in mm (width × depth × height), with a lock that keeps the proportions
- [ ] Scale about the base of the model (it stays on the plate) or about its middle
- [ ] Fit to plate, fit to height, unit fix (inch → mm, ×10)
- [ ] Gizmo: one handle for all axes, one per axis, snapping in percent, type a number while dragging
- [ ] `X` / `Y` / `Z` lock an axis after `G` / `R` / `S`, typed values apply (the Blender habit)
- [ ] Uniform scaling keeps the supports and scales them with the model; any other change clears them
- [ ] `object.scale` takes the same options: `size=`, `height=`, `fit=plate`, `about=base|center`

**Mesh repair**

- [ ] `mesh.check`: shells, open edges, non-manifold edges, flipped normals, duplicate and zero-area
      triangles, self-intersections, volume; in the Problems panel and in `copal-cli inspect`
- [ ] `mesh.repair`: weld vertices, drop bad triangles, make every shell consistent and outward,
      close small holes; `remesh` as the last resort for scans
- [ ] On import: say what is wrong and offer one click; never change a mesh silently

**Operations**

- [ ] Cut by a plane with caps (keep both parts or one), split into parts, split by shells, merge
- [ ] Boolean union, difference, intersection (kernel chosen at the start of the milestone)
- [ ] Primitives: sphere, cylinder, cone, torus
- [ ] Measuring tool: two points, snaps to vertices, shows the distance and Δx / Δy / Δz
- [ ] Export STL and OBJ with supports and base
- [ ] Fill the plate with copies
- [ ] Decimate, for scans with millions of triangles (stretch)

**Done when:** a model with holes and flipped normals is repaired in one click and slices like a
clean one; a figure is scaled to an exact height, cut in two and joined again with a boolean; and
every step above runs from a script as well as from the window.

Release number: the mistaken GitHub Release `v0.5.0` (published when 0.4.3 was pushed) has to be
deleted before the tag; if it stays, this release is `0.5.1`.

---

## 0.6 — Printers and presets: more printers can use Copal, and anyone can share theirs

Until now only `.goo` printers could use Copal, and a preset could only be handed over as a file.
This version adds the second big printer family and opens the community section on GitHub.

- [ ] `.ctb` writer and reader (unencrypted versions first): golden samples, every layer read back;
      *experimental* in the UI until a real print is reported
- [ ] `copal-cli presets check <file>`: schema, ranges, a `format_version` Copal can write, sources
      present, a resin profile that names a printer of the same collection, nothing personal in the
      file
- [ ] Community presets on GitHub: a repository with `printers/` and `resins/`; upload through a form
      (no git needed); the check runs by itself and a good file is published together with its print
      report; rules and license for contributed files
- [ ] Settings → Print and Settings → Resin link to the section (a link only, no network code)
- [ ] A print report marks a printer preset as *printed* (the report form exists since 0.0)

**Done when:** a `.ctb` file sliced by Copal prints on a Chitu-board printer, and someone who has
never used git has uploaded a printer or resin preset that is now in the list.

---

## 0.7 — Resin: calibration, and a report before the print

Without a built-in library, the calibration wizard is how a user gets settings for a bottle
(`docs/CALIBRATION.md`). The Problems panel says what will go wrong before the printer does.

- [ ] Calibration wizard, part 1: exposure test plate (chips with different exposures), bottom
      exposure test, pick the best chip, save as "my resin" with batch, temperature and date; the
      same from the CLI; "share" writes the file for the community section
- [ ] Problems panel, print part: islands without supports, resin traps in solid parts, thin walls,
      closed hollows and blind holes, parts outside the build volume, a model floating above the
      plate; click a problem to see it in the 3D view
- [ ] Keep this face clean: mark faces that must not get supports; orientation takes them into
      account; lay flat on a picked face
- [ ] XY compensation (elephant foot, holes) and the XY gauge test
- [ ] Support editing: filters (tips, bases, braces), drag a tip to move it, proximity check
- [ ] Islands in the layer preview; blind drain holes in red

**Done when:** a new bottle is calibrated from one test plate without typing numbers, and a model
with a deliberate resin trap is caught by the Problems panel before export.

---

## 0.8 — More printers: the next formats and Wi-Fi

- [ ] Open, documented formats first: `.sl1s`, NanoDLP `.zip`, generic image + G-code `.zip`
- [ ] Photon Workshop family for Anycubic (`.pwmb`, `.pwma`, `.pm3`, …): writer, reader, golden
      samples; *experimental* until printed
- [ ] Send to printer over Wi-Fi (SDCP): find printers on the network, send the file, start, stop,
      see progress; tried on a real printer
- [ ] Community presets inside the app: an opt-in browser that downloads the list from GitHub and
      puts the chosen file in the user's folder (no account, no tracking)
- [ ] Convert existing sliced files from one printer format to another (readers exist for `.goo`)

**Done when:** a file goes from Copal to a printer over Wi-Fi, and a file sliced by Copal prints on
a printer that is not a `.goo` one.

---

## 0.9 — Ready for 1.0

No new big features: make what exists fast, safe and finished.

- [ ] Performance and memory pass: millions of triangles, 16K screens, Lite on an old laptop with
      software rendering; benchmarks in CI
- [ ] Reliability: local backups and restore, reload a model when its file changes, recovery after
      a crash
- [ ] Undo/redo history panel; record a macro → `.copalscript`
- [ ] Look pass for the full app (material, outlines, shadows on the plate); Lite stays plain
- [ ] Packaging: Flathub, AUR, winget / Scoop, Windows code signing, apt repository
- [ ] Docs: user guide in English and Russian, Lite from a TTY with `cage`, troubleshooting
- [ ] Bug bash with the printers and resins from the community list; keyboard-only pass
- [ ] `.copal` project format frozen, with migrations

**Done when:** a multi-million-triangle model slices on a 16K screen within the time and memory
budget, every package installs on a clean machine, and the guide covers every feature in both
languages.

---

## 1.0 — Stable

- [ ] Whatever 0.9 did not finish
- [ ] A last round of fixes from the people who printed with 0.9
- [ ] Tag, release, announcement

---

## Proposed to remove

Proposed on 2026-12-25, so that the versions above stay small enough to finish. The owner has not
confirmed them yet; a line moves back on request.

| Was planned | Why it goes | Where it went |
|---|---|---|
| Blender-style edit mode (vertices, edges, faces, extrude, inset, subdivide, sculpt) | A mesh editor inside a slicer is a second program. Figures are modelled in Blender or ZBrush and imported | Later ideas |
| Built-in library (30+ printers, 50+ resins, preset browser) | Copal ships no presets. Numbers for a bottle nobody printed are guesses | Community presets on GitHub (0.6) |
| GPU slicing (`wgpu` compute) | A second slicer to prove pixel by pixel; the CPU one is fast enough | Later ideas, only with a measured need |
| Per-layer settings, multi-exposure, variable layer height | Niche; complicates the slicer and every file writer | Removed |
| Multi-plate projects | Few printers have more than one plate; it changes the project format | Later ideas |
| "Batch button" | "Prepare for printing" already works on a selection; scripts do the rest | Removed |
| Hollowing 2D, infill, hollow blockers | 3D hollowing with drain holes covers figures; the rest is for functional parts | Later ideas |
| Tree supports | Much tuning and many test prints; the lattice with shared trunks holds figures | Later ideas |
| Picture view, physical size mode, layer thickness preview, text emboss, ironing | Nice to have; none of them makes a print better | Later ideas |
| Editing sliced files | Reading is enough | Inspect and convert stay (0.8) |
| Encrypted `.ctb` and other encrypted formats | No public spec, and none is reverse-engineered | Later ideas, only with a public spec |

---

## Later ideas

- Tree supports
- Blender-style edit mode, text emboss, ironing
- Hollow blockers, infill / lattice
- Picture view, physical size mode, layer thickness preview
- Multi-plate projects
- GPU slicing
- Encrypted printer formats, only with a public spec
- `copal-cli tui` with layer preview in the terminal
- macOS builds
- Plugin / scripting API (Lua or Rhai)
- Multi-material and the LUMEN format
- More UI languages
