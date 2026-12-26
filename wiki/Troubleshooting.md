## The print came off the plate, or tore off its supports
One layer pulled harder on the film than the plate and the supports could hold.

- Turn the model: **Prepare → 1 · Orientation → Balanced → Auto orient**. A flat or boxy part then
  leans on two axes, so a corner prints first and no big face is level or upright.
  **Strong** makes every layer as small as it can be. See [[Auto orientation|Auto-Orientation]].
- Hollow big parts and give them drain holes. A hollow without holes sucks itself onto the film.
  The line under **3 · Drain holes** must say the holes open the hollow; **Auto holes** (`Ctrl+J`)
  places a hole at the lowest point of every pool of resin in the hollow that is worth one, and a
  second one for air in the lowest pool and in the big ones.
  See [[Hollowing and drain holes|Hollowing-and-Drain-Holes]].
- Use thicker supports (Supports tab: Tip diameter and Diameter) with a **Raft** base.
  See [[Supports]].
- Press **Check islands**: no red dots may be left.
- Use more bottom layers or a longer bottom exposure (Resin tab), and level the plate.
- Lift more slowly (Print tab → lift speed). Cold resin is thick: warm the room.

## Resin is trapped inside a hollow print
The hollow had no hole, or a hole did not reach it. Run `holes check` in the console, or read the
line under **3 · Drain holes**. Every hollow needs a hole for the resin to run out and one for air
to come in: **Auto holes** (`Ctrl+J`) places them from the shape of the hollow.

## A support is missing where I need one
Choose **Add** (`A`) in **Prepare → 4 · Supports** and click on the model. The new support joins
the ones around it. Supports you add by hand stay when you run auto supports again.

## Supports leave stubs on top of the model
Copal 0.4 no longer puts supports under parts hidden inside other parts, in narrow grooves, or
short ones from the model to the model. Run **Auto supports** again on old projects. A stub you
still don't want: **Select** (`B`), click it, `Delete`.

## The taskbar shows a gear and `io.github.hakiguru.Copal`
That was the AppImage before 0.4. From 0.4 on it adds its own desktop entry on the first start;
close the app and start it again once.

## Copal does not start or the window is black
Your graphics driver may be too old for the full app. Install **Copal Lite**: it runs on old
graphics and without a graphics card at all.

## Very slow on a big model
- Use Copal Lite.
- Slicing, hollowing and supports use all CPU threads; close other heavy apps.

## The printer does not show the file
- Check that the printer in the top bar is your printer.
- Some printers need the file in the USB root folder and a short file name.

## Slice & export… writes no file
Copal refuses what no printer could print, and says why in red under the button and in the
console: print settings no printer could print (layer height, exposure, bottom exposure, light
power, lift and retract, waits), a printer whose file names another version of `.goo`, a model
outside the build plate, one taller than the printer can build, one floating above the plate
without supports, or an empty plate. Fix what the message names and export again.
See [[Slice and export|Slice-and-Export]].

## Print failed in another way
- Check your exposure with a small test print: settings are personal to your printer, resin and
  room. The [[Calibration wizard|Calibration-Wizard]], which finds them for your bottle, is planned
  for 0.7.
- Open an issue with the project file and a photo.

## Reporting a bug
[Open an issue](https://github.com/hakiguru/Copal/issues) and attach: the Copal version, your
system, the `.copal` project and what the console said.
