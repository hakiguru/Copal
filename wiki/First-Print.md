A full walkthrough from a model file to a print. Every step works since **Copal 0.3**.

## 1. Pick your printer and resin
Copal ships no printers and no resins, so add your own first: **Settings → Print → My printer** and
**Settings → Resin → My resin** (see [[Add a printer or resin|Adding-Printers-and-Resins]]). With
nothing to choose from, the list in the top bar offers **Add a new printer…** / **Add a new
resin…** and shows you where to do it; then choose your printer and resin there. The
[[Calibration wizard|Calibration-Wizard]], which finds the settings for your bottle, is planned for
0.7.

## 2. Import a model
Drop an STL, OBJ or 3MF file on the window, or press **Import models…** (Ctrl+I).
Drag it to where you want it on the plate. See [[Layout]].

## 3. Prepare it
Open the **Prepare** step (`2`) and press **Prepare for printing** (`Ctrl+P`). Copal runs the steps
that are checked in front of their titles, in this order: it turns the model the best way up,
hollows it when **2 · Hollow** is checked, adds drain holes to a hollow model, and adds supports
with braces and a base (feet tied into a net by default), then checks that nothing is left in
mid-air. Each step shows a small loading sign while it works and a green tick or a red cross when
it is done. For a big, bulky model tick the checkbox in front of **2 · Hollow** first: it is
hollowed and gets drain holes too.

The console says what was done. A red line names what still needs you, for example an island
that could not be reached: add a support there with the **Add** tool.

Want to decide yourself? The same panel does every step on its own:
[[Auto orientation|Auto-Orientation]], [[Hollowing and drain holes|Hollowing-and-Drain-Holes]],
[[Supports]]. See [[Prepare]].

## 4. Slice and check
Open the **Export** step (`3`), press **Layers** and scroll through them to look for problems.
A hollow model shows its walls and its drain holes there.

## 5. Export and print
Press **Slice & export…**, save the `.goo` file to a USB stick. Afterwards rate the print in the
[[print history|Print-History]].
See [[Slice and export|Slice-and-Export]].

## A big model, step by step
What to do for a bulky part, such as a box, a bust or a helmet:

1. Tick the checkbox in front of **2 · Hollow**, wall 2.5–3 mm.
2. In the Supports tab raise **Tip diameter** and **Diameter**: thick, close supports. Save
   them as a preset if you print more big parts.
3. **Prepare for printing**. The part ends up tilted, standing on its narrow side, with drain
   holes at the lowest points of its hollow.
4. Read the console. "every island is supported" and "holes open the hollow" are what you want.
5. In **Export → Layers** look at a layer near the bottom: the holes must be open.
6. After printing, wash the inside through the holes and let it dry before curing.
