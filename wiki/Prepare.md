The **Prepare** step makes a model ready to print. Its tools panel on the left reads from top to
bottom in the order you work:

| Part | What it is for |
|---|---|
| **Ready in one click** | everything below, done for you |
| **1 · Orientation** | turn the model the best way up |
| **2 · Hollow** | take out the inside to save resin |
| **3 · Drain holes** | let resin out of the hollow and air in |
| **4 · Supports** | hold every part that would print in mid-air |

Buttons work on the selected model, or on all models when none is selected.

## Ready in one click (0.3)
Press **Prepare for printing** (`Ctrl+P`). The button reads **Prepare for printing (selected)**
when a model is selected and **Prepare for printing (all)** when none is, and a faint line under
it says "Runs the steps checked below, in this order." Copal then runs the steps that are checked,
in this order:

1. turns the model the best way up ([[Auto orientation|Auto-Orientation]]),
2. hollows it, if **2 · Hollow** is checked ([[Hollowing and drain holes|Hollowing-and-Drain-Holes]]),
3. adds drain holes to a hollow model, if **3 · Drain holes** is checked,
4. lifts it and adds supports, braces and a base, if **4 · Supports** is checked ([[Supports]]),
5. checks the result: every island must be held and every hollow must have a hole.

### The checkbox in front of every step (0.4.4)
A checkbox stands in front of every step title, and checked means **Prepare for printing** runs
that step. With no step checked the button is grey and does nothing. In a new project
**1 · Orientation**, **3 · Drain holes** and **4 · Supports** are checked. **2 · Hollow** is not,
because small parts print fine solid: its checkbox is the project setting for hollowing
(`hollow.set enabled=true`), kept with the project like the other settings of the **Hollow** tab.
Uncheck **1 · Orientation** to keep the orientation you set yourself, **4 · Supports** to place
them yourself, and so on. Hover a checkbox to read what it does:

| Step | Hover text |
|---|---|
| **1 · Orientation** | "Checked: Prepare for printing turns the model first. Unchecked: it stays as it is." |
| **2 · Hollow** | "Checked: Prepare for printing hollows the model first (it saves resin and makes big parts pull less on the film). Unchecked: it stays solid." |
| **3 · Drain holes** | "Checked: Prepare for printing adds drain holes to a hollow model. Unchecked: it adds none." |
| **4 · Supports** | "Checked: Prepare for printing adds supports with the settings below. Unchecked: it adds none." |

### The loading sign, the tick and the cross (0.4.4)
While a step works, a small loading sign (a ring of dots) turns at the right of the step's name,
and the model changes only when the step is done. Then a green tick is drawn there when the step
went well and a red cross when it did not, so one glance tells you if all is well. The mark stays
about four seconds and fades; Copal Lite shows it at once and takes it away without a fade.

A step gets a cross when orientation, hollowing, drain holes or supports report an error or
produce nothing, when the supports find nothing to support, and when the drain holes do not open
the hollow. **Check islands** shows the loading sign on **4 · Supports** but leaves its mark alone.

The console lists what was done, and names anything that still needs your eye in red.
It is one step for undo: `Ctrl+Z` takes all of it back.

The choices in the parts below (orientation goal, wall thickness, hole size, support level and
support settings) are the ones the button uses. After it, slice and export: **3 Export**.

## Step by step
Each part of the panel does one step on its own, with more choices:

- [[Auto orientation|Auto-Orientation]] — four goals: Balanced, Strong, Clean, Low.
- [[Hollowing and drain holes|Hollowing-and-Drain-Holes]] — wall thickness, automatic holes that
  follow the shape of the hollow, holes by click, and a line that says if the holes really open
  the hollow.
- [[Supports]] — auto supports in three levels (light, medium, heavy), the base on the plate
  (raft, pads or none), everywhere or islands only, the two sliders **Distance from model**
  (0.1–3.0 mm, 0.5 mm by default) and **Tip depth in the model** (0.0–0.5 mm, 0.1 mm by default),
  supports by click that join the ones already there, erasing by click, selecting and deleting,
  the islands check.

Every step shows the loading sign at the right of its name while it works and a tick or a cross
when it is done, whether it was started from its own button or by **Prepare for printing**.

## Overhang check
In the **Prepare** step faces that point down more steeply than the overhang angle are tinted soft
lilac: they will need supports. The angle is in the **Supports** tab (45° by default). In other
steps the **Overhangs** button over the 3D view (or `O`) turns the colouring on. Faces that lie on
the plate stay as they are: the plate holds them.

The **Overhangs** button in the tools panel prints the numbers in the console: the area that hangs
over, the length of the free edges to hold and how many places ask for a support.

## From the console or terminal
```
prepare                    # every model: turn, drain holes if hollow, supports, check
prepare hollow             # the same, and hollow the models first
prepare 1 keep hollow      # model 1, keep its orientation
prepare strong hollow      # aim for the smallest layers
prepare solid islands      # no hollow, supports for islands only
object.prepare id=1 orient=balanced hollow=true holes=true supports=auto
```
`copal-cli run part.copal object.prepare id=1 hollow=true` does the same without opening the app,
and `copal-cli render part.copal -o part.png` saves a picture of the result.

## Planned
Repair of holes, flipped normals and broken geometry, and a tool to measure distances, angles and
wall thickness: both in 0.5. Several build plates in one project are not planned for now.
