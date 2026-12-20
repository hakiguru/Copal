# Printer and resin presets

Presets are plain TOML files. Copal ships none: every printer, resin and settings preset is a
file in your config folder, and updates never touch it. Ready-made files that are worth having
but are not part of Copal live in `contrib/presets/` and are added by hand: **Settings → Print →
My printer → Import file…**, or drop the file on the window.

## Where the data comes from

- Manufacturer spec pages and technical data sheets (TDS).
- Manufacturer exposure charts (most resin brands publish settings per printer).
- Real test prints by users (calibration wizard results, opt-in).
- **Not** extracted from LycheeSlicer, Chitubox or other closed slicers' databases,
  and not copied from GPL/AGPL projects' profile files.
- Every value has a source: a link, or "tested by @user on <date>".

A resin file is a **starting point**. Exposure really depends on the printer, the resin color,
the batch and the room temperature, so the real settings come from your own calibration
(`docs/CALIBRATION.md`) and are saved as your own resin.

## Your presets

Saved in the user config folder (`~/.config/copal/presets`, `%APPDATA%\Copal\presets`), never
overwritten by updates. One folder per kind:

| Folder | Holds | Saved from |
|---|---|---|
| `printers/` | a whole printer: screen, build height, file format | Print tab → My printer (by its numbers, or a copy of the current one), `presets add printer <name> …`, `presets save printer <name>` |
| `resins/` | a whole resin with a profile per printer | Resin tab → My resin, `presets save resin <name>` |
| `exposure/` | layer height, exposure, bottom and transition layers, light power | Resin tab |
| `motion/` | anti-aliasing, lift / retract (two stages), waits | Print tab |
| `supports/` | support settings | Supports tab |
| `hollow/` | hollowing and drain holes | Hollow tab |
| `layout/` | keep on plate, spacing, snapping | Layout tab |

A resin gets the id `my/<name>` and shows up in the resin list. Loading a preset runs one
`<section>.set …` command, so it is one undo step.

### Resin files

- Any `*.toml` in `resins/` is loaded under its real file name (spaces and capitals are fine).
- `id`, `brand` and `name` are optional: missing ones become `my/<slug of file name>`, `My` and the
  file name. At least one `[[profiles]]` with a `printer` is required; every other value defaults.
- `UserPresets::signature` hashes names, sizes and times of the folder; the apps poll it every
  1.5 s and reload the library on change (`copal_core::reload_user_library`), so files copied into
  the folder show up while Copal runs. Unreadable files are reported, never silently dropped.
- `ensure_folder` writes a `README.txt` with the format (`copal-presets/src/resin-readme.txt`).
- Import: `presets import <file.toml>` (console, `copal-cli presets import`), **Import file…** in the
  Resin tab, or drop the file on the window. Lychee `.lyr` files are encrypted and not supported;
  we do not break that encryption (`docs/RESEARCH.md`).

### Printer files

Printer templates and resin templates each have their own folder: `printers/` next to `resins/`.

- Any `*.toml` in `printers/` is one printer (`UserPresets::printer_files`, `load_printers`).
  `[screen]` (resolution, size_mm), `[build]` and `[file]` are required; `id`, `brand` and `model`
  default to `my/<slug of file name>`, `My` and the file name. Bad numbers (a zero resolution, a
  build height of 0) are reported with the file name, never silently dropped.
- `presets save printer <name>` writes the project's printer as `my/<name>` with a `based_on`
  source, so a new template starts from a working one; the user then edits the file.
- `presets add printer <name> brand=<brand> resolution=<x>,<y> size=<x>,<y> height=<mm>
  format=<ext> [mirror_x=true|false] [mirror_y=true|false] [tsmc=true|false]` writes a printer
  typed in by hand as `my/<name>`. The apps show the same fields under **My printer → Add a
  printer by its numbers**. Such a printer is *experimental* until someone prints with it.
- `UserPresets::import` tells the two kinds apart (`is_printer_text`: a `[screen]` table means
  printer) and copies the file to the right folder. Used by `presets import`, **Import file…** and
  dropping a `.toml` on the window.
- The apps watch both folders with one signature and reload the library on change.
- `ensure_folder` writes a `README.txt` with the format (`copal-presets/src/printer-readme.txt`).
- Export still needs a format Copal can write (`.goo` today).

Planned (calibration wizard) — batch, bottle date and temperature notes:

```toml
id = "my/abs-like-pro-2-grey-2410"
based_on = "my/abs-like-pro-2-grey"
batch = "2410"
opened = 2026-10-01
room_temp_c = 22

[[profiles]]
printer = "my/saturn-4-ultra-16k"
layer_height_mm = 0.05
bottom_exposure_s = 20.0
exposure_s = 1.5
calibrated = 2026-10-21      # date of the exposure test
```

## Printer file

`contrib/presets/printers/elegoo-saturn-4-ultra-16k.toml`

```toml
id = "elegoo/saturn-4-ultra-16k"
brand = "Elegoo"
model = "Saturn 4 Ultra 16K"
status = "experimental"          # becomes "stable" after the first print sliced by Copal

[screen]
resolution = [15120, 6230]       # pixels, X × Y
size_mm = [211.68, 118.37]       # display area
mirror_x = false
mirror_y = true                  # slicers write the image mirrored in Y for this printer
greyscale_bits = 8

[build]
height_mm = 220.0

[file]
format = "goo"
format_version = "V3.0"
thumbnails = [[116, 116], [290, 290]]
anti_aliasing_levels = 8

[motion]
supports_tsmc = true             # two-stage lift and retract

[sources]
values = "Read from the header of .goo files the owner printed successfully (2026-09 / 2026-10)"
spec = "https://github.com/elegooofficial/GOO (Goo Format Spec V1.2)"
```

## Resin file

`contrib/presets/resins/anycubic-abs-like-pro-2-grey.toml`

```toml
id = "anycubic/abs-like-pro-2-grey"
brand = "Anycubic"
name = "ABS-Like Resin Pro 2"
color = "Grey"
type = "abs-like"            # standard | abs-like | water-washable | plant-based | tough |
                             # flexible | castable | dental | high-temp | 8k-detail

# Exposure settings per printer. Everything except `printer` has a default.
[[profiles]]
printer = "elegoo/saturn-4-ultra-16k"
layer_height_mm = 0.03
exposure_s = 1.4
bottom_layers = 5
bottom_exposure_s = 29.0
transition_layers = 5
source = "tested by @hakiguru, 2026-09 (values read from their own sliced files)"
```

## Rules

- IDs are `brand/model` in lowercase kebab-case and never change once a file is shared.
- A missing exposure profile for a printer → Copal suggests running an exposure test.
- Every value needs a source: a link or a test print.
- CI validates every file in `contrib/presets/` (schema, ranges, source present).
