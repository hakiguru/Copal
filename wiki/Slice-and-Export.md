The **Export** step turns your plate into a printer file.

## Before slicing
The left panel shows the printer, file type, layer count, height and an estimated print time.
Settings are in the **Resin** (layers, exposure) and **Print** (anti-aliasing, lift, retract,
waits) tabs.

## Layer slider in the 3D view (0.4)
On the right of the 3D view, in every step, a slider cuts the plate at any layer: you see the
model, the inside of the hollow and the supports up to that height. `Alt+Up` / `Alt+Down` move it
one layer (`Shift` for ten), a double-click on it or **All** shows everything again. In the console,
`view cut <number>` does the same and `view cut all` shows every layer.

The cut is closed with the real cross-section of that layer, the same one the printer gets: a
solid model looks solid, a hollow one shows the thickness of its walls, and supports that stand
inside a hollow are seen where they are. Nothing shows through the walls any more.

## Layer preview
Press **Layers** over the 3D view (or **Show layers**) to see the sliced image of a layer, the way
the printer's screen shows it. Drag the slider, use ↑ / ↓ or the mouse wheel. The top line shows
the layer number, its height and its exposure.

## Slice & export
**Slice & export…** (Ctrl+E) asks where to save, then slices in the background with a progress bar.
**Cancel** or `Esc` stops it. When it is done, a **Ready to print** window shows:

- the **print time**,
- the number of **layers** and the height,
- the **resin** in millilitres (models, supports and base),
- the **weight** in grams,
- the **price**, from the resin price in the Resin tab. If the price is not set yet, type it right
  in that window.

The export is also added to the [[print history|Print-History]] with these numbers.

What Copal writes into the file:
- **Anti-aliasing** (Off, 2×, 4×, 8×); above Off the edges get real grey pixels.
- **Bottom layers** and **transition layers** that step the exposure down evenly.
- **Two-stage lift and retract** and the waits after exposure and after retract.
- Two preview pictures that the printer shows.

## What export refuses (0.4.4)
Before it slices, Copal checks the project and writes no file when the print settings or the models
would not print. The reason shows in red under **Slice & export…** and in the console:

- **Print settings** no printer could print: a layer height outside 0.005–0.5 mm, an exposure of
  0 s or less, a bottom exposure of 0 s or less with bottom layers, a light power of 0, a negative
  lift or retract distance, a stage that moves with a speed of 0, or a negative wait. The message
  says "these print settings can not be printed: …" and names the setting.
- **Another version of the file format.** Copal writes `.goo` V3.0 and refuses a printer whose file
  names another `format_version` ("Copal writes .goo V3.0, this printer reads … Fix `format_version`
  in the printer file if that is wrong"). An empty `format_version` is accepted. A format Copal can
  not write yet is refused as well.
- **Models that do not fit**: one outside the build plate, one taller than the printer can build,
  and one that floats above the plate without supports ("add supports or drop it to the plate").
  An empty plate is refused too.

## Formats
`.goo` for Elegoo printers now; `.ctb` in 0.6, more in 0.8. See [[File formats|File-Formats]].

> [!NOTE]
> A file sliced by Copal printed correctly on a real `.goo` printer (reported 2026-12-25). Other
> formats stay *experimental* until someone reports a print
> (see the [roadmap](https://github.com/hakiguru/Copal/blob/main/docs/ROADMAP.md)).

## Later
XY compensation (0.7), sending over Wi-Fi (0.8), converting sliced files (0.8). `copal-cli inspect`
already reads `.goo` files and saves any layer as a PNG.
