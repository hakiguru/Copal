# Interface

## Full app — layout

Inspired by the feel of LycheeSlicer: dark, calm, everything one click away.
All icons, art and wording are our own.

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│ ◆ COPAL  [1 LAYOUT] 2 PREPARE 3 EXPORT │ Printer ▾ │ Resin ▾ │ Open Save History Settings     │
├──────────┬──────────────────────────────────────────────┬────────────────────────┤
│ tools of │ Iso Top Front Side  Overhangs  Handles − +   │ Object Resin Print     │
│ the step │                                              │ Layout Supports Hollow │ ← wraps
│          │              3D view (OpenGL)                │────────────────────────│
│ Import   │              gizmo on the selection          │ settings of the tab    │
│ Move …   │                     ▲ front                  │ + presets row          │
│ Objects  │                                              │                        │
├──────────┴──────────────────────────────────────────────┴────────────────────────┤
│ copal:project$ console                                                           │
├──────────────────────────────────────────────────────────────────────────────────┤
│ status: printer · resin · layer height · exposure · layers ≈ time · file         │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- **Steps** in the top bar: Layout → Prepare → Export. The tool shelf on the left changes with the step.
  - **Layout:** import, add a test cube, move / rotate / scale (gizmo), on plate, center, auto
    orient, reset rotation / all, mirror, duplicate, delete, arrange, undo / redo, object list.
  - **Prepare:** one-click prepare, then orientation, hollow, drain holes, supports (see below),
    object list.
  - **Export:** estimates, Slice & export (background, progress, cancel), layer preview, recent prints.
- **Printer and resin lists** in the top bar: with no printer (or no resin) they say *Add a new
  printer* (*Add a new resin*) and offer that entry; choosing it opens the Print (Resin) tab, where
  *My printer* (*My resin*) comes first while none is chosen, and blinks the outline of the
  settings panel in orange twice (`Look::attention`, `FLASH_TIME` in `layout.rs`). The entry is at the bottom of the list
  also when there is something to choose. Console: `tab print`, `tab resin`.
- **Settings tabs** on the right: Object (position, rotation, scale, exact size), Resin (layers and
  exposure, my resin), Print (anti-aliasing, two-stage lift / retract, waits, printer info), Layout
  (keep on plate, spacing, snapping, gizmo size), Supports, Hollow. Tabs wrap into more rows when the
  panel is narrow. Every tab except Object has a presets row: load, save, delete.
- **Tool rows:** buttons that belong together stand in one row and share its width
  (`widgets::button_row`), so the panel reads as a grid, not as a paragraph of buttons. A row takes
  (label, hint, enabled); the hint names the hotkey. Disabled buttons stay in place.
- **All panels are resizable:** drag the edge of the tools, settings and console panels.
- **Panels fold away** like IntelliJ tool windows: the — button in a header hides a panel, a folded
  side panel becomes a 26 px stripe with its name (click to open), the status bar has a Console
  switch, Alt+1 / Alt+2 / Alt+3 toggle tools / settings / console. The state is saved in the app
  settings (`panels`). Lite has the same switches in its View menu.
- **Where would the user click first?** Every panel is laid out by that question. Someone who
  wants a model ready to print looks at the top of Prepare, so the one button that does it all
  is there, and it is the only primary (filled) button of the step. Someone who wants one thing
  finds it under its own numbered title, in the order the work is done.
- **Prepare tools**, top to bottom:
  - *Ready in one click:* **Prepare for printing** (primary). It runs the steps that are checked
    in the titles below, in order.
  - Every numbered step has a checkbox in front of its title: checked, **Prepare for printing**
    runs it; unchecked, it is left out. While a step works a small loading sign turns at the right
    of its name (`widgets::section_step`), and the model changes only after half a second at the
    least (`STEP_TIME` in `prep.rs`). When it is done a green tick is drawn there from its short
    end round the corner to its long end, or a red cross whose two strokes start at the top at the
    same time and cross (`widgets::status_mark`). It stays for four seconds, then fades.
  - *1 · Orientation:* goal (Balanced / Strong / Clean / Low, `widgets::choice_row`), Auto orient.
  - *2 · Hollow:* wall thickness, Hollow / Make solid. Its checkbox is the project setting
    `hollow.enabled`.
  - *3 · Drain holes:* Auto holes / Remove, Add by click with diameter, and a status line from
    `hole_check` (red when a hollow is closed or a hole is blind).
  - *4 · Supports:* level, where (Everywhere /
    Islands only), how far the supports stay from the model and how deep their tips sit in it,
    Auto supports, the View / Select / Add tools, join and brace switches for
    supports added by hand, size and delete for selected supports, Check islands / Overhangs /
    Remove. The island check runs by itself after auto supports; its result is the mark of the
    supports.
  In Prepare the selected model gets only a light tint, so its supports stay visible.
- **3D view:** left-drag on empty space orbits, right / middle drag or Shift+drag pans, the wheel zooms
  to the cursor, double-click frames the plate. Left-drag on a model moves it over the plate; it
  keeps its height from any camera angle. A small triangle marks the front of the plate.
  - Handles and models are picked at the point where the button went down (`press_pos`), not where
    egui noticed the drag a few pixels later.
  - A plate drag is ignored while the pointer is above the horizon or the point under it is farther
    than 1.5 plates away (`plate_point`), so a flat view can not throw a model away.
  - A line under the view shows the transform being dragged; models outside the build volume are
    tinted red and named there.
  - Over the view: Iso / Top / Front / Side / Fit, Overhangs, Move / Rotate / Scale (Layout),
    handle size, Layers (Export).
- **Gizmos:** move arrows plus a square for moving on the plate, rotate rings, scale handles on the
  model's own axes plus a centre square for even scaling. Scaling keeps the middle of the model
  (the gizmo centre) in place. Ctrl snaps to the steps in the Layout tab.
  The − / + buttons over the view (and Settings) change the handle size.
- **Windows:** file browser (works without a desktop), print history, settings, keyboard
  shortcuts (F1).

## Copal Lite — layout

Like mslicer: one window, plain panels, no animations. Same workspace and features as the full app.

```
┌──────────────────────────────────────────────────────────┐
│ File Edit View Prepare Help   Layout  Prepare  Export     │
├────────────────┬─────────────────────────┬───────────────┤
│ Printer ▾      │                         │ settings tabs │
│ Resin   ▾      │       3D view           │               │
│ tools of step  │                         │               │
├────────────────┴─────────────────────────┴───────────────┤
│ console                                                   │
├──────────────────────────────────────────────────────────┤
│ status                                                    │
└──────────────────────────────────────────────────────────┘
```

## Themes

| | Default (dark / light) | Art |
|---|---|---|
| Colors | Neutral greys or white, no brown | Warm browns |
| Outlines | Simple 1 px orange line, small rounding | Amber crystal material, cut corners, glints |
| Console | Plain terminal: `copal:project$` prompt, green / blue / white | Amber log with `›` prompt |
| Light mode | Yes | Yes (parchment and amber) |

Settings live in `settings.json` in the user config folder and are shared by Copal, Copal Lite and
copal-cli. Switch in the Settings window (Ctrl+,), with `settings theme=… mode=…` in the console, or
`copal-cli settings …`.

## Language

The windows, menus, hints and dialogs are in English and Russian. The choice is in the Settings
window (Ctrl+,) under Look: **Auto** (the language of the system: Russian for a Russian system,
English otherwise), **English** or **Русский**. It applies at once and is saved in `settings.json`;
`settings language=ru` in the console and `copal-cli settings language=ru` set it too.

The console, the CLI and the names of commands, settings and files stay English. So do the texts
that come from outside the interface layer: why a preset file could not be read, and errors of the
system.

Every text lives in `crates/copal-ui-common/locales/<language>/<module>.ftl`, one file per source
module, and is asked for by id (`t!("id")`, `copal-ui-common/src/i18n.rs`). English is the
fallback: a message that Russian lacks is shown in English. Tests fail when the two files differ
or when the code asks for an id that no file has.

## Console

- Prompt like bash: `copal:<project>$`.
- ↑ / ↓ go through typed commands. Tab completes command names, setting names (`print.set expo` →
  `exposure_s=`), printers, resins, history ids; when several match it lists them.
- The console runs the same shell as `copal-cli shell`: `help`, `commands`, `undo`, `redo`, `steps`,
  `new`, `open`, `save`, `import`, `export`, `info`, `settings [section]`, `printers`, `resins`,
  `presets …`, `history …`, `supports`, `islands`, `overhangs`, `hollow`, `unhollow`, `holes`,
  `arrange`, `drop`, `center`, plus every document command.
- App-only commands change what is on the screen, so the console reaches everything the mouse
  does: `step`, `select`, `view`, `tool`, `panel`, `hotkeys`, `settings window`, `clear`
  (`workspace::APP_HELP`): `tab object|resin|print|layout|supports|hollow` opens a settings tab
  and lights up the settings panel. `settings theme=art` is handled by the shell and the app
  reloads its look.

## Hotkeys

Every key is an *action* with default keys in `copal-ui-common/src/hotkeys.rs` (`ACTIONS`). The
user's own keys live in the app settings (`keys`, `key.<action>=…` on the command line) and win
over the defaults. `Keymap::pressed` turns the key events of a frame into actions and
`Workspace::hotkeys` does them. The F1 window lists them and changes them (click, then press keys).
Keep `ACTIONS` and `wiki/Hotkeys.md` in step. Hints in the UI take the key from the keymap
(`Workspace::key_text`), never a hard-coded string. Plain keys are ignored while a text field or
the console has the focus; Ctrl keys and F-keys still work.

| Key | Action |
|---|---|
| `1` / `2` / `3` | Layout / Prepare / Export |
| `4` / `5` / `6` / `7` | Iso / top / front / side view |
| `F` / double-click | Frame the plate and models |
| `O` | Overhang colours |
| `N` / `Shift+N` | Next / previous model |
| `G` / `R` / `S` | Move / Rotate / Scale gizmo |
| Ctrl while dragging | Snap to steps |
| Arrows, `Page Up` / `Page Down` | Nudge the model by the move snap step (Shift: × 10) |
| `[` / `]`, `=` / `-` | Turn / scale by one snap step |
| `P` / `C` | On plate / center |
| `Alt+X` / `Alt+Y` / `Alt+Z` | Mirror |
| `Ctrl+R` | Reset rotation |
| `Ctrl+T` | Auto orient |
| `Ctrl+P` | Prepare for printing |
| `Ctrl+D` | Duplicate |
| `X` / `Delete` | Delete |
| `Shift+A` | Arrange all |
| `V` / `B` / `A` / `H` (Prepare) | View / select supports / add support / add hole |
| `Delete` (Prepare) | Delete the selected supports |
| `Ctrl+U` / `Ctrl+Shift+U` | Auto supports / remove supports |
| `I` (Prepare) | Check islands |
| `Ctrl+H` / `Ctrl+Shift+H` | Hollow / make solid |
| `Ctrl+J` | Auto drain holes |
| `L` (Export) | Layer preview |
| `Esc` | Cancel a running export, close the shortcut list, leave a tool, deselect |
| `Alt+1` / `Alt+2` / `Alt+3` | Show or hide tools / settings / console |
| `` ` `` | Focus the console |
| `F1` | The shortcut list |
| `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y` | Undo / Redo |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Open / Save / Save as |
| `Ctrl+I` | Import models |
| `Ctrl+E` | Slice & export |
| `Ctrl+,` | Settings |
| Left drag | Orbit (empty space) or move a model over the plate |
| Right / middle drag, Shift+drag | Pan |
| Wheel | Zoom to the cursor |

Keys are matched exactly (`Ctrl+U` does not fire for `Ctrl+Shift+U`); keys with Ctrl or Alt are
taken out of the input so text fields do not see them too.

Planned (0.6, Blender-style editing): Tab for Edit mode, axis locks after G / R / S, typed values,
vertex / edge / face selection, extrude.
