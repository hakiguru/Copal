`copal-cli` can do everything the apps can do. You can work with Copal using only a terminal.

## Quick start

```sh
copal-cli presets add printer "Printer 1" brand=Acme resolution=11520,5120 \
  size=218.88,122.88 height=200 format=goo mirror_y=true   # your printer, once
copal-cli new part.copal --printer my/printer-1
copal-cli import part.copal model.stl other.obj --arrange
copal-cli run part.copal object.prepare id=1 hollow=true   # turn, hollow, drain holes, supports
copal-cli render part.copal -o part.png                    # a picture of the result
copal-cli run part.copal print.set exposure_s=2.5 bottom_exposure_s=30
copal-cli export part.copal -o part.goo
```

That is a whole print from a model file, without opening a window.

`export` prints the layer count, the height, the resin volume, the weight, the price (when the
resin price is set) and the print time, and saves the export to the
[[print history|Print-History]].

## Commands

| Command | What it does |
|---|---|
| `new <file> [--name] [--printer] [--resin] [--force]` | Create a project (`--force` overwrites an existing file) |
| `info <file> [--settings]` | The project, its objects and (optionally) every setting |
| `import <file> <models…> [--arrange]` | Add STL / OBJ / 3MF models |
| `run <file> <command> [key=value …]` | Run one document command and save |
| `script <file> <script.copalscript>` | Run a script (one command per line, `#` comments) |
| `export <file> [-o out.goo] [--no-history]` | Slice and write the printer file |
| `shell [file]` | Interactive shell, the same as the console in the apps |
| `history [show|rate|open|remove|folder] …` | The print history |
| `presets [save\|load <project> <kind> <name>] [delete <kind> <name>] [add printer <name> …] [import <file.toml>] [folder] [reload]` | Your presets, printers and resins; `reload` checks every file of your folders again |
| `printers`, `resins [--printer id] [--all]` | What Copal knows |
| `inspect <file.goo> [--layer N --png out.png]` | Check a printer file, save a layer as a picture |
| `render <file> [-o out.png] [--view iso] [--size 1200] [--cut <layer>]` | A picture of the plate: models grey, supports orange. Views: `iso`, `front`, `back`, `left`, `right`, `top`, `bottom`, `under`. `--cut` shows the plate up to that layer, closed with the real cross-section, like the layer slider |
| `commands` | Every document command with its arguments |
| `settings [key=value …]` | The app settings: `theme`, `mode`, `scale`, `gizmo`, `grid`, `volume`, `overhangs`, `below`, `orbit`, `invert_orbit`, `invert_zoom`, `level`, `islands_check`, `autosave`, `last_folder`, `folder`, `overwrite`, `history`, `threads`, `console`, `key.<action>` (e.g. `key.orient=Ctrl+Shift+O`). Without arguments it prints them all |

Add `--json` for machine-readable output, `--dry-run` to `run` and `script` to test without saving.

## Document commands

`object.import`, `object.add_cube`, `object.move`, `object.rotate`, `object.scale`,
`object.set_transform`, `object.mirror`, `object.duplicate`, `object.drop`, `object.center`,
`object.reset`, `object.orient`, `object.prepare`, `object.arrange`, `object.rename`,
`object.remove`, `object.remove_all`, `object.hollow`, `object.unhollow`, `supports.auto`, `supports.add`, `supports.remove`,
`supports.resize`, `supports.clear`, `supports.base`, `holes.add`, `holes.auto`, `holes.remove`, `holes.clear`,
`project.rename`, `project.set_printer`, `project.set_resin`, `print.set`, `supports.set`,
`hollow.set`, `layout.set`.

`copal-cli commands` prints them all with their arguments.

`help print.set` in the shell lists every setting of a section; `settings print` shows the values.

## The shell

`copal-cli shell part.copal` gives a `copal:part$` prompt with `help`, `undo`, `redo`, `steps`,
`save`, `open`, `new`, `import`, `export`, `info`, `settings`, `printers`, `resins`, `presets`,
`history` and every document command. `exit` quits.

Short commands that work on one model (`2`) or on all of them (`all`, or nothing):

| Command | What it does |
|---|---|
| `prepare [id\|all] [hollow\|solid] [keep] [goal] [islands\|no-supports]` | Ready to print in one step: orientation, hollow, drain holes, supports, check. `keep` leaves the orientation |
| `orient [id\|all] [balanced\|strong\|supports\|fast]` | Turn models the best way up |
| `supports [auto\|islands\|clear\|list] [id\|all]` | Add or remove supports, or count them. `supports 1` is short for `supports auto 1` |
| `overhangs [id\|all]` | How much hangs over: area, length of the free edges, places for supports |
| `islands [id\|all]` | Islands that no support holds |
| `hollow [id\|all]`, `unhollow [id\|all]` | Hollow with the wall from the settings, or make solid |
| `holes [auto\|clear\|check] [id\|all] [max]` | Drain holes from the shape of the hollow (at most `max` per hollow); `check` says if they open every hollow; alone it lists them |
| `arrange [spacing]`, `drop [id\|all]`, `center [id\|all]` | Place models on the plate |
| `settings [print\|supports\|hollow\|layout]` | Show project settings |
| `settings theme=art mode=light gizmo=1.2` | Change the app look (the same file the apps use) |

## Prepare, supports, hollowing, printers and resins
```
copal-cli run part.copal object.prepare id=1 hollow=true   # everything in one step
copal-cli run part.copal object.prepare id=1 orient=off supports=islands
copal-cli run part.copal object.orient id=1 goal=strong   # only turn it: balanced, strong, supports, fast
copal-cli run part.copal supports.auto id=1            # auto supports (mode=islands for islands only)
copal-cli run part.copal object.hollow id=1 thickness=2.5
copal-cli run part.copal holes.auto id=1               # drain holes from the shape of the hollow
copal-cli run part.copal holes.add id=1 x=-14 y=-35 z=30 diameter=3   # as deep as the wall
copal-cli presets add printer "Printer 1" brand=Acme resolution=11520,5120 size=218.88,122.88 height=200 format=goo mirror_y=true
copal-cli presets save part.copal printer "Printer 1"   # the project's printer as your own template
copal-cli presets import "My Printer.toml" "My Resin.toml"  # add printer and resin files
copal-cli presets folder                               # where your printers and resins live
```

`holes.auto id=<id> [max=<n>] [diameter=<mm>]` places the drain holes from the shape of the hollow:
`max` limits the holes of one hollow (0, the default, means as many as the hollow needs, at most
8; the range is 0–16) and `diameter` is 0.5–20 mm. `max` replaces the old `count`. Holes you
placed by click stay.

`presets add printer … tsmc=` and `presets save resin … type=` are gone: a printer file has no
motion in it and a resin file has no type in it, and the console says so.

See [[Prepare]], [[Auto orientation|Auto-Orientation]], [[Supports]],
[[Hollowing and drain holes|Hollowing-and-Drain-Holes]] and
[[Add a printer or resin|Adding-Printers-and-Resins]].

## Coming later
Mesh commands (0.5), `presets check` (0.6), `calibrate` (0.7), `convert` between formats (0.8).
