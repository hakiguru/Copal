# Changelog

All notable changes to Copal. Newest first.
Each version here is also published as a GitHub Release.

## 0.4.4

The interface is in English and Russian now, drain holes are placed from the shape of the hollow, every step of Prepare has a checkbox, and export refuses what no printer could print.

- Russian interface: the windows, menus, hints and dialogs of Copal and Copal Lite. The language is chosen in Settings → Look (Auto, English, Русский) and switches at once. The console, the CLI, the names of commands and the reasons why a preset file was not read stay English
- Drain holes from the shape of the hollow: every pool of resin gets a hole at its lowest point, big pools a second one for air, and a hole is placed only where it opens the hollow over its whole width and stays inside the model. Holes placed by click stay. `holes.auto` takes `max` instead of `count`
- A checkbox in front of every step of Prepare says whether "Prepare for printing" runs it. A step shows a loading sign while it works, then a green tick or a red cross
- Two sliders in Prepare: how far the supports stay from the model, and how deep their tips sit in it
- A support is one swept tube: a ball or flat tip, a break point where the tip snaps off, a body that tapers to the foot, a cone foot with its own height
- A support keeps clear of the model along its whole length, tested exactly, so none is driven through a thin wall
- The island check no longer takes a sharp corner or a sliver thinner than a pixel for an island, so it gets no support that holds nothing
- Export writes no file when the print settings could not be printed (layer height out of range, no exposure, no light, a stage that moves at speed 0), or when the printer reads another version of the file format
- A printer file holds the screen, the build height and the file format with its version, and nothing else; old files still load. The README in the printer and resin folders is rewritten when its text has changed
- A Lychee preset (`.lyr`) is refused with the reason: it is encrypted and Copal does not break that
- With no printer or no resin, the lists in the top bar say "Add a new printer" / "Add a new resin" and lead to the place where one is added
- `.goo` is stable: a file sliced by Copal printed correctly on a real printer

## 0.4.3

Supports come in three levels and can be edited by hand, Preferences are now Settings with many more settings, and one command removes the program.

- Three levels of automatic supports. Light: islands, the start of the print, obvious overhangs and a wide grid on faces that look down steeply. Medium (the default): also thin parts that lean out or look down, and faces that lean out further. Heavy: every face that looks down, however steep, and thin parts of any size. A calibration cube on its corner gets 34, 52 and 73 supports instead of 10
- New click tool Erase (E): click a support and it goes with everything that ties it to its neighbours. What is left is tied together again
- A support added by hand is always tied to its neighbours: cross braces, or a bar where the supports are too short for braces
- "Linked" selects everything tied to the selected supports, so a whole structure can be deleted at once
- Seen from below, the plate hides models and supports: only the outline of the base of the supports is drawn
- Preferences are now Settings, with many more settings that work: interface size, grid, build volume, overhang colors, turn speed, inverted turn and zoom, support level of a new project, island check, autosave, last folder, overwrite question, history size, slicing threads, console lines
- `copal` starts the installed edition from a terminal, also in the lite package
- `sudo apt remove copal` (or dnf, pacman) removes the program with its settings, autosave and print history. Printers, resins and other presets stay
- The project no longer names any particular printer or resin

## 0.4.2

Orientation looks at the supports first, supports go only where they are needed, and nothing comes with the program: no printers, no resins, no support presets.

- Auto orientation counts the supports a pose would need before anything else. A cube ends up on a corner, not on a big face that hangs over
- A ledge with the model right under it or right beside it gets no support
- Supports near the plate are thicker. A support that does not fit in a tight spot gets a full-size body with a shorter tip instead of a thin one
- The pads under the supports are joined by bars on the plate, like a net. Pads are the default base now; Raft and None stay
- Add a printer by typing its numbers: Settings → Print → My printer → "Add a printer by its numbers". The same works in the console with `presets add printer`
- The folders for your printers and resins are created when Copal starts, and the console prints where they are
- Nothing is built in any more: printers and resins are added as files in the config folder
- Fixed: one-pixel specks on the walls of engraved pockets no longer count as islands
- Fixed: a print file no longer ends with a blank layer

## 0.4.1

The layer slider shows what the printer prints: a cut model is no longer an empty shell.

- The cut of the layer slider is closed with the real cross-section of that layer. A solid model looks solid, a hollow one shows how thick its walls are, and nothing shows through the walls any more. Before, a cut model looked like an empty shell with paper-thin walls, and the tips of its supports could be seen inside it
- The wall of a hollow is drawn where the cut opens it, so the inside of a hollowed model looks like a hollow and not like the inside of its outer skin
- `view cut <number>` and `view cut all` in the console: the layer slider from the keyboard
- `copal-cli render part.copal --cut 300`: a picture of the plate up to that layer, with the cross-section

## 0.4.0

Auto orientation that tilts a model on all axes, cleaner supports, three kinds of base under them, a layer slider, the price of every print, and keys you can change.

- Auto orientation turns a model on all three axes when that helps. A flat, tall model like a suitcase no longer stands on its end: Copal now also weighs how steady the model stands on its supports and avoids faces that stand straight up, so it leans the model on two axes like an experienced user would
- When the model will be hollowed, orientation counts only the walls as the area of a layer
- No more small support stubs on top of a model. Models are often made of parts that overlap; the hidden underside of a part inside another one no longer gets supports that poke out of the surface. The roof of a narrow groove gets no support, and a short support from the model to the model is left out unless it holds an island
- Three kinds of base under the supports: Raft (one plate), Pads (a round pad under each foot) and Grid (pads tied together by bars that lie on the plate, like a net: holds well with little resin). Prepare → 4 · Supports → "Base on the plate", or the Supports tab. Changing it rebuilds the base under the supports that are there (`supports.set base=grid`, `supports.base id=1`)
- Layer slider on the right of the 3D view: look at the model and its supports up to any layer, in every step. Alt+Up / Alt+Down move it one layer, with Shift ten, Alt+Home shows everything
- The price of a print: set the resin price per kilogram or per litre, the currency and the density in the Resin tab. "Save as my resin" keeps them in your resin file
- After slicing, a window shows the print time, the layers, the resin in ml, the weight in grams and the price. The console, the print history and the printer file get the weight and the price too
- Every keyboard shortcut can be changed: open Keys (F1), click a key and press the new one. Esc cancels, Backspace removes it. Your keys are kept in the app settings (`copal-cli settings key.orient=Ctrl+Shift+O`)
- Move, rotate and scale modes have their own keys (G, R, S by default), shown on the buttons
- The print history opens from Layout ("Open from print history…") and with Ctrl+Shift+P: every exported model comes back with its supports and settings
- The taskbar and dock show the Copal logo and "Copal Slicer 0.4.0" (or "Copal Slicer Lite"), also for the AppImage and the tar.gz: they add a desktop entry for themselves on the first start
- The overhang colour is a soft lilac instead of red, and lighter, so the faces under the model are easy to see

## 0.3.0

A model ready to print in one click: the best angle, a hollow with drain holes that work, and supports that hold each other. Plus tidier tools, hotkeys for almost everything, and your own printers.

- Prepare for printing (Prepare step, Ctrl+P, `prepare` in the console): one button turns the model the best way up, hollows it if you tick Hollow, adds drain holes and supports, and checks the result. One undo step takes it all back
- Auto orientation (Ctrl+T, in Layout and in Prepare): Copal tries about 700 directions and picks the one with small layers that grow slowly, few overhangs and not too much height. Small layers pull less on the film, so the print stays on the plate. Four goals: Balanced, Strong (smallest layers), Clean (fewest overhangs), Low (shortest print). Only orientations that fit your printer are tried
- Supports hold each other: every trunk is tied to its three nearest neighbours with 45° braces, and all supports of a model hang together as one lattice. Tall supports get thicker
- A support you add by hand joins what is there: next to another support it becomes its branch, otherwise it gets its own body tied to the trunks around it
- Hollow models get supports inside too: a part of the hollow's ceiling that would print in mid-air stands on the floor of the hollow
- Islands with no way down get a short strut to the nearest part of the model instead of nothing
- The island check runs by itself after auto supports, looks inside hollows and around drain holes, and is much quicker on big models
- Drain holes: every separate hollow gets its own two holes. A hole added by click is as deep as the wall there, so it always opens the hollow. A line under the buttons says if the holes work: closed hollows, holes that end in the wall and hollows with a single hole are named (`holes check`)
- Supports keep out of drain holes and hold the rim of a hole at the lowest point of a model
- The Prepare panel follows the order you work: Ready in one click, 1 Orientation, 2 Hollow, 3 Drain holes, 4 Supports. The support preset in use is outlined
- Fixed: a model made of parts that run into each other (a body with a handle pushed into it) kept solid lumps inside its hollow. Such models now slice and hollow as one solid
- Fixed: a hollow box could keep a solid bar through its middle, and a slice could lose a row of pixels where two triangles of a flat face meet
- `copal-cli render part.copal -o part.png --view front`: a picture of the plate from the terminal, models grey, supports orange
- New commands: `object.orient`, `object.prepare`; shell: `orient`, `prepare`, `holes check`; `supports 1` is short for `supports auto 1`
- New auto supports. Copal now looks at the model the way a print fails: first the islands and the lowest points, then the free edges of every overhang, then an even honeycomb grid over the overhang itself. No more random scatter
- Edges are held: supports stand in a row along the rim of an overhang and along ridges that point down, a little inside the edge
- Close supports share a trunk: a support next to another leans over and joins it. Fewer feet, a smaller raft (Supports tab → "Let close supports share a trunk")
- Islands in tight spots get a short, thin support instead of none
- The search for islands stays quick on big models
- `overhangs` in the console says how much of a model hangs over: area, separate areas, lowest points, edges
- The red overhang colour no longer paints faces that lie on the plate
- Hollowing: small closed pockets are filled again, because they only trap resin (Hollow tab → "Fill pockets under"). Big models get bigger voxels by themselves instead of an error, and hollowing needs less memory
- Hollowing tells you what it did: resin saved, separate hollows, pockets filled
- Auto drain holes: one click puts two holes at the lowest points of the hollow, straight down, one for air and one for resin (Prepare → Auto holes, Ctrl+J, `holes auto`)
- Layout fixes: handles are grabbed where you pressed, not a few pixels later, so thin arrows and rings no longer slip away and turn the camera instead
- Scaling with the handles keeps the middle of the model in place; before, the model slid away from its handles
- A click on a handle no longer deselects the model
- Dragging a model in a view almost level with the plate no longer throws it far away
- The up arrow lifts a model but never pushes it into the plate
- A model with supports goes back to the plate when rotating or scaling with the handles removes them
- Dragging is smooth with big models: Copal no longer walks every vertex several times per frame
- While you drag, a line under the view shows the position, angles or scale
- Models outside the build volume turn red and are named under the view and in the tools
- Tools panels are tidy: buttons of the same size in rows, grouped by what they do. New buttons: On plate, Center, Reset all, Overhangs, Auto holes
- Move / Rotate / Scale and Fit are over the 3D view too
- Hotkeys for almost everything, and a window that lists them (F1, or the Keys button): steps on 1 2 3, views on 4 5 6 7, arrows nudge the model, `[` `]` turn it, `=` `-` scale it, P on plate, C center, Alt+X / Y / Z mirror, Shift+A arrange, N next model, Ctrl+U auto supports, Ctrl+H hollow, V / B / A / H for the Prepare tools, I islands, O overhangs, L layers, and more
- Your own printers: a printer is now a small text file in its own folder, next to the resin folder. Save the current printer as yours (Print tab → My printer), change the numbers, or drop in a file someone shared. It shows up in a few seconds, without a restart
- Importing a preset file tells printers and resins apart and puts each in its folder
- The console reaches everything the mouse does: `step`, `select`, `view`, `tool`, `panel`, `hotkeys`, and `settings theme=art mode=light` works there again
- New shell commands for the console and copal-cli: `holes [auto|clear]`, `overhangs`, `unhollow`, `arrange`, `drop`, `center`, `presets save|load|delete printer`
- New document commands: `holes.auto`, `object.center`, `object.reset`
- Copal Lite: Prepare menu, views in the View menu, shortcuts in the Help menu

## 0.2.0

Supports, hollowing and drain holes: Copal can now prepare complex models for printing.

- Auto supports with Light, Medium and Heavy presets, and two modes: Auto (islands and overhangs) and Islands only
- Supports have thin tips, bodies that bend around the model, feet on the plate or on the model, cross braces and a raft
- Supports are braced to each other automatically
- Add supports one by one with a click. New supports connect to their neighbours with braces when "Connect new supports with braces" is on
- Select supports with a click (Shift+click adds), change their size, delete them with Delete
- Supports move with their model. Rotating, scaling or mirroring the model removes them
- Check islands: finds parts that would print in mid-air and marks them with red dots
- Hollow models with a wall thickness you choose, and make them solid again
- Drain holes: click on the model to add one, with your own diameter and depth. They are cut into the slices
- Export stops with a clear message when a model floats above the plate without supports
- Side panels fold away like tool windows in IntelliJ: click the — in a panel header, or press Alt+1 (tools), Alt+2 (settings), Alt+3 (console). A folded panel becomes a thin stripe; click it to bring the panel back
- The console can be hidden from the status bar
- Your own resins: fill in brand, name and color in the Resin tab and press "Save as my resin"
- Import a resin preset (.toml) with "Import file…", by dropping it on the window, or with `presets import`
- "Open folder" opens the folder with your resins. Any .toml file you put there shows up in the resin list in a few seconds, without a restart. Broken files are named in the console
- The .goo image orientation is now confirmed: Copal and Lychee give the same layers for the same model
- Console and copal-cli: `supports`, `islands`, `hollow`, `supports.*`, `holes.*`, `object.hollow`, `object.unhollow`, `presets import`, `presets folder`, `presets reload`
- Project files keep supports, drain holes and the hollow inside (older projects still open)

## 0.1.0

Copal slices! This is the first version that turns models into a printer file.

- Slicing to Elegoo .goo files: anti-aliasing, bottom and transition layers, two-stage lift and retract, wait times, previews inside the file
- Fast multithreaded slicer: overlapping and hollow models slice correctly, a 16K screen is no problem
- Import STL, OBJ and 3MF models: with the Import button, Ctrl+I, by dropping files on the window, or with `copal-cli import`
- New 3D view drawn on the graphics card, with a real perspective camera: orbit, pan, zoom to the cursor, Iso / Top / Front / Side views
- Move, rotate and scale handles (gizmos) in the 3D view. Make them bigger or smaller with the − / + buttons or in Settings
- Drag a model with the mouse to move it over the plate: it follows the cursor and keeps its height from any camera angle
- Hold Ctrl to snap moves, rotations and scaling to steps you choose
- G / R / S switch between move, rotate and scale, like in Blender
- Duplicate (Ctrl+D), mirror X / Y / Z, drop to plate, reset rotation, arrange all models on the plate
- Models stay on the plate after rotating or scaling (can be turned off)
- Exact size fields in millimetres, with "keep proportions"
- The workflow tabs are now Layout, Prepare and Export
- Settings tabs on the right: Object, Resin, Print, Layout, Supports, Hollow. They wrap into more rows when the panel is narrow
- Save and load your own presets for exposure, motion, layout, supports and hollowing, and save your settings as your own resin
- Light, medium and heavy support presets (used by auto supports in 0.3)
- Overhang view: faces that need supports turn red (always on in Prepare)
- Layer preview in the Export step: scroll through every layer before you print
- Slicing runs in the background with a progress bar and Cancel
- Print history: every export is saved with a picture, its settings and a copy of the project exactly as it was sliced. Rate prints with stars, mark them as printed well or failed, add notes, and open the old project again
- All panels can be resized: tools, settings and the console
- A small triangle in front of the plate shows where the front is
- The Art theme now has a light version too
- Built-in file browser for opening, saving, importing and exporting (works without a desktop too)
- Status bar shows printer, resin, layer height, exposure, layer count and print time
- New printers: two Elegoo models (experimental)
- Choosing a resin applies its settings for your printer
- copal-cli: `import`, `export`, `shell` (interactive), `history`, `presets`, `printers`, `resins`, `inspect` (check any .goo file and save a layer as PNG)
- New document commands: `object.import`, `object.duplicate`, `object.mirror`, `object.arrange`, `object.remove_all`, `print.set`, `supports.set`, `hollow.set`, `layout.set`
- Console: `export`, `history`, `presets`, `settings print`, `steps` and smarter Tab completion (setting names, printers, resins)
- Project files keep all print, support, hollow and layout settings (old projects still open)

## 0.0.2

- Installers! Windows setup (.exe) and portable .exe files
- Linux packages: .deb (Ubuntu, Debian, Mint), .rpm (Fedora, openSUSE), AppImage, Flatpak bundle, PKGBUILD for Arch
- Start menu / app menu shortcuts for Copal and Copal Lite, and .copal files open in Copal
- The crystal icon is built into the Windows .exe files
- The console looks more like a terminal: the input line follows the last output, the prompt and the text line up, and a click anywhere in the console focuses it
- First printer and resin presets with exposure and motion settings
- Notes from studying Lychee Slicer: supports, hollowing, orientation and the .goo files it writes

## 0.0.1

- New default theme: calm dark or light colors with simple orange outlines
- Light mode in white and grey tones
- The amber crystal look is now the Art theme
- Settings window (Settings button, Ctrl+,) to switch theme and dark / light mode; the choice is saved
- `settings` command in the console and in copal-cli, e.g. `settings theme=art mode=light`
- The console looks and works like a terminal: `copal:project$` prompt, ↑ / ↓ history, Tab completion
- Releases are now regular releases, so the newest one shows up as "Latest" on GitHub

## 0.0.0

The foundation. Copal can't slice yet, but the engine, the apps and the release pipeline are in place.

- First code: a Rust workspace with the engine crates and three apps (Copal, Copal Lite, Copal CLI)
- Command system with undo and redo: every change is a command, the same for buttons, console and terminal
- Text command language, e.g. `object.move id=1 x=10`, with clear error messages
- `.copal` project files: save and open, safe writing, version check
- Copal CLI: `new`, `info`, `run`, `script` and `commands`, with `--json` output
- Copal and Copal Lite preview apps: amber theme with crystal borders, simple 3D view of the build plate, object inspector, scene list, built-in console, Ctrl+Z / Ctrl+Shift+Z
- Test objects (cubes) to try moving, rotating, scaling and dropping to the plate
- Automatic checks on every push (Linux and Windows) and license checks
- Automatic releases: a new version in Cargo.toml plus a CHANGELOG section is all it takes
- Issue forms for bugs, ideas, printer tests and resin results
- Project setup: logo and wordmark, README, MIT license, planning docs and the wiki
