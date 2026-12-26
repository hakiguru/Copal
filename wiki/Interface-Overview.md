## Copal

- **Top bar** — the steps **Layout → Prepare → Export** (keys `1` `2` `3`), printer and resin
  pickers, Open, Save, History, Settings and **Keys** (the list of shortcuts, `F1`, where you
  can change any of them). With no printers (resins) the closed list reads **Add a new printer**
  (**Add a new resin**) instead of **Choose a printer** (**Choose a resin**). **Add a new
  printer…** and **Add a new resin…** always stand at the bottom of the lists: choosing one opens
  the Print (Resin) tab, brings the settings panel back and blinks its outline in orange twice, so
  the eye finds the place (0.4.4).
- **Tools** (left) — change with the step. Buttons of one kind stand in a row and have the same
  size. Layout: import, add a test cube, open from the print history, move / rotate / scale, on
  plate, center, auto orient, reset, mirror, duplicate, delete, arrange. Prepare: **Prepare for
  printing** at the top does everything in one click; below it the same steps in the order you
  work: 1 · Orientation, 2 · Hollow, 3 · Drain holes, 4 · Supports (with the base on the plate:
  raft, pads or none). The checkbox in front of a step says whether **Prepare for printing** runs
  it; at the right of its name a small loading sign turns while it works and a green tick or a red
  cross is drawn when it is done. Export: slice, layer preview, recent prints.
- **3D view** (center) — the build plate, your models and the handles of the selected model.
  Buttons on top: Iso / Top / Front / Side / Fit, Overhangs, Move / Rotate / Scale and handle size
  − / + in Layout, Layers in the Export step. On the right, the **layer slider** cuts the view at
  any layer (`Alt+Up` / `Alt+Down`). Faces that need supports are tinted soft lilac. A small
  triangle in front of the plate marks the front. A line under the view shows what a drag is doing,
  and warns about models outside the build volume (they turn red).
- **Settings tabs** (right) — **Object**, **Resin**, **Print**, **Layout**, **Supports**, **Hollow**.
  When the panel is narrow, the tabs wrap into two or more rows. Each tab except Object can save
  and load your own presets.
- **Console** (bottom) and the **status bar** with printer, resin, layer height, exposure, layer
  count and print time.

Every panel can be resized: drag its edge.

### Hiding panels
Tools, settings and the console fold away like tool windows in IntelliJ:
- the **—** button in a panel's header hides it; a folded side panel becomes a thin stripe with its
  name, click the stripe to bring it back,
- **Console** at the left of the status bar shows or hides the console,
- **Alt+1** tools, **Alt+2** settings, **Alt+3** or **Alt+F12** console.

Copal remembers which panels are open. In Copal Lite the same switches are in the **View** menu.

## Copal Lite

The same features in a plain window: menus (File, Edit, View, Prepare, Help) with the steps next
to them, tools on the left, settings tabs on the right, the console at the bottom. The printer and
resin pickers sit at the top of the tools panel.

## Name and icon in the taskbar

The window is called **Copal Slicer** with the version (or **Copal Slicer Lite**) and has the
Copal logo in the taskbar and the dock. The packages install a desktop entry for that. The
AppImage and the `.tar.gz` write their own entry into `~/.local/share/applications` on the first
start (and update the path when you move the AppImage). If the dock still shows a gear, close the
app and start it once more.

## Settings

Open **Settings** (top bar, or Ctrl+,). Changes apply at once and are saved; Copal, Copal Lite and
copal-cli share them.

- **Look** — theme **Default** (calm colors with simple orange outlines) or **Art** (warm amber
  with crystal borders, like the logo), each in **dark** and **light**; size of the interface;
  **language** (Auto, English, Русский).
- **3D view** — gizmo size, turn speed, grid, build volume, overhang colors, what is shown from
  below the plate, inverted turn and zoom.
- **Prepare** — support level of a new project, island check after adding supports.
- **Files** — autosave, remembering the last folder, asking before an export overwrites a file.
- **Print history and slicing** — how many exports the history keeps, threads for slicing.
- **Console** — how many lines it keeps.
- **Keyboard** — the list of shortcuts.

From the console: `settings theme=art mode=light`; from the terminal:
`copal-cli settings theme=art mode=light`. `copal-cli settings` lists every setting.

## Language

The interface is in English and Russian. Pick the language in **Settings → Look**: **Auto**
follows the system (Russian for a Russian system, English otherwise), or choose **English** or
**Русский**. The windows switch at once and the choice is remembered. The console and the command
line stay English.

## Console

It works like a terminal: a `copal:<project>$` prompt with the name of the project (`untitled`
before the first save, `› ` in the Art theme), ↑ / ↓ for earlier commands, Tab to complete
command names, setting names, printers and resins. Type `help`. Press `` ` `` to jump into it. It
understands the same commands as `copal-cli shell` — see [[Command line|Command-Line]].

The console reaches everything the mouse does. On top of the shell commands the apps add:

| Command | What it does |
|---|---|
| `step layout\|prepare\|export` | Go to a workflow step |
| `select <id>\|next\|prev\|none` | Choose the model that tools work on |
| `view iso\|top\|front\|side\|fit` | Turn the camera |
| `view overhangs`, `view cut <number>\|all`, `view layers [on\|off\|<number>]` | Overhang colours on or off, layer slider, layer preview |
| `tool move\|rotate\|scale`, `tool view\|select\|add\|erase\|hole` | The handles (Layout) or the click tool (Prepare) |
| `tab object\|resin\|print\|layout\|supports\|hollow` | Open a settings tab and light up the settings panel |
| `panel tools\|settings\|console [on\|off]` | Show or hide a side window |
| `hotkeys`, `settings window`, `clear` | List the shortcuts, open Settings, empty the console |
