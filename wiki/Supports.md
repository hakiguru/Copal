Supports hold every part of the model that would otherwise print in mid-air. Everything here is
in the **Prepare** step, in **4 · Supports** of the tools panel on the left.
**Prepare for printing** at the top of that panel adds supports too, with the choices made here
(see [[Prepare]]).

## Auto supports
1. Set how strong the supports are in the **Supports** tab: tip and body diameter, how close they
   stand. The defaults (tip 0.45 mm, body 1.2 mm) suit most models; big, heavy parts want more.
   Save your own mix as a preset there (**Supports presets** → name → **Save**).

2. Pick the **level** — how many supports and where (0.4.3):

   | Level | Where supports go |
   |---|---|
   | **Light** | Islands, the start of the print and obvious overhangs, plus a wide grid on the faces that look down steeply. The fewest marks |
   | **Medium** (the default) | Also the places that may break: thin parts that lean out or look down, and faces that lean out further |
   | **Heavy** | Everywhere a layer might fail to print: every face that looks down, however steep, and thin parts of any size |

   Picking a level makes the supports of the models that already have them again. Supports you
   placed by hand stay. In the console: `supports.set level=light|medium|heavy`.

3. Pick where they go:
   - **Everywhere** — a full set for the level: islands, the lowest zone that touches down first,
     the free edges of overhangs, the overhangs the model does not hold itself, and what the level adds.
   - **Islands only** — only the points that would print in mid-air. Few supports, for models that
     are mostly self-supporting.
4. Press **Auto supports** (`Ctrl+U`). With a model selected only that model gets supports,
   otherwise all of them. It runs in the background; a big model takes a few seconds. Right after,
   Copal checks the islands and says if all of them are held.

What the generator does, most important first:
- lifts the model to the lift height (Supports tab),
- supports the **lowest zone** of the model, the first 4 mm that touch down: the very first things
  that print, whatever the mode,
- finds **islands** from the layers and supports each one. An island in a tight spot gets a
  full-size support with a shorter tip, and one with no way down at all gets a strut to the
  nearest part of the model. Islands get a wider tip than other supports,
- lines up supports along the **free edges** of overhangs (a little inside the edge) and covers
  the overhangs that are left with an even honeycomb grid, denser near the plate where the peel
  force is highest. Supports near the plate are thicker: they carry the whole print,
- covers the faces that **look down steeply** (less steeply than an overhang, down to 25° from
  the vertical on Light, 15° on Medium, 5° on Heavy) with a wider grid: such faces print, but every
  layer of them grows outwards and pulls on the film, so a model that stands on them is held badly,
- on Medium and Heavy looks for **thin parts** (less than 2 mm, 4 mm on Heavy) where they lean
  out or look down (Heavy: walls too): a thin part snaps under the pull of the layers above it,
- bends a support around a part of the model below it, or lets it start on the model when there
  is no way down,
- lets close supports **share a trunk**: a support next to another leans over and joins it, so
  there are fewer feet and a smaller base (**Let close supports share a trunk** in the Supports tab),
- makes tall supports thicker, because long thin ones sway,
- ties the trunks into a **lattice** (see below),
- puts a base under all feet: a raft, pads tied into a net, or nothing (see below).

What it leaves out, so you do not have to cut stubs off the model (0.4):
- the hidden underside of a part that sits **inside another part**. Models are often made of
  pieces that overlap (a handle pushed into a body, corner guards on a box). Their buried faces
  look down, but they are not a surface, and a support there would only poke out somewhere above,
- an overhang the model **holds itself**: a ledge with the model right below it, or a wall right
  beside it that the ledge grows out of, prints without a support. Copal looks for the model below
  and beside the overhang, straight down and at angles up to 85°,
- the roof of a **narrow groove or slot** (less than 2.5 mm high): it prints like a short bridge,
- a **short support from the model to the model** (less than 6 mm): it would leave two marks for
  an overhang that prints well without it. Islands always get their support.

The same model always gets the same supports. Supports you placed by hand stay when you run auto
supports again.

## The base on the plate (0.4)
Choose it in **Prepare → 4 · Supports → Base on the plate** or in the Supports tab:

| Base | What it is | Good for |
|---|---|---|
| **Pads** (the default) | a round pad under each foot, all pads tied together by bars that lie on the plate, like a net | holds almost like a raft with much less resin |
| **Raft** | one chamfered plate under all feet | the strongest hold, big and heavy parts |
| **None** | only the cone feet of the supports | small parts on a well-levelled plate |

Changing the base rebuilds it under the supports that are already there; the supports themselves
stay. Raft thickness and margin (Supports tab) set the thickness and the size of the raft. The
pads follow the base diameter, and the bars are as thick as they are wide: 0.32 × base diameter,
0.6 mm at least. In the console: `supports.set base=pads` then `supports.base id=1`.

## Supports hold each other (0.3)
A single thin support bends. Tied to its neighbours it does not. With **Auto bracing** on (Supports
tab) every trunk is tied with diagonal braces to its three nearest neighbours, and all trunks of a
model hang together as one lattice: no group stands alone. Braces climb at 45°, alternate their
direction, and never go through the model. Trunks that stand close get a brace every
**bracing spacing** millimetres, trunks further apart get an unbroken zigzag.

## Hollow models and drain holes (0.3)
- Parts **inside a hollow** that would print in mid-air are found too. They get supports that
  stand on the floor of the hollow.
- A drain hole at the lowest point of a model takes away the very spot where the print starts.
  Copal sees what is left around the hole and supports that. No support stands in a hole.

So make the hollow and the holes first, then the supports. **Prepare for printing** does it in
that order.

## Overhangs in numbers (0.3)
**Overhangs** in the tools panel (or `overhangs` in the console) says how much of the model hangs
over at the overhang angle: the area, the length of the free edges to hold and how many places
ask for a support. Faces that lie on the plate do not count, and are no longer red in the 3D view.

## Placing supports by hand
Choose the **Add** tool (`A`) and click on the model: a support goes exactly there. It becomes
part of what is already there:

- next to another support it **leans over and joins it** as a branch (**Join the nearest support**),
- otherwise it gets its own body down to the plate and is **tied to the trunks around it**: cross
  braces where there is room for them, a bar where the supports are too short for braces
  (**Tie to neighbours with braces**). It reaches further than the automatic ones (20 mm), so a new
  support joins the structure instead of standing alone.

Both switches show under the tools while **Add** is chosen. The first support on a model that sits
on the plate lifts the model. Supports placed by hand stay when you run auto supports again.

## Removing supports by hand
Choose the **Erase** tool (`E`) and click a support: it goes, and everything that ties it to its
neighbours goes with it. What is left is tied together again, so no support is left standing
alone. The base on the plate is rebuilt under the feet that remain.

## Selecting, resizing and deleting
Choose the **Select** tool (`B`) and click a support (it turns orange). **Shift+click** adds more.
Then:
- change **Body** and **Tip** diameter and press **Apply size**,
- press **Delete** (the key or the button) to remove them with their ties,
- **Linked** adds everything tied to them: by a brace, or by standing on the same trunk. Delete
  then removes the whole structure,
- **Esc** or **Deselect** clears the selection.

**Remove** (`Ctrl+Shift+U`) removes all supports of the selected model (or of all models).

## Seen from below
The base of the supports ends at the plate. Turn the view under the plate and the plate is in the
way, like the real one: models and supports are hidden, and only the outline of the base is drawn
on it — the raft, the bars of the lattice, the pads, the feet. `copal-cli render part.copal --view
under` shows the same. Turn it off in **Settings → From below: only the base outline**.

## Islands check
**Check islands** (`I`) looks for parts of a layer that nothing holds and marks them with red dots in the
3D view. "All islands are supported" means the model is safe to slice. The check runs by itself
after auto supports and after **Prepare for printing**. It looks inside hollows and around drain
holes too. Where a red dot stays, add a support by hand.

## Supports and moving the model
- Moving the model (drag, gizmo or the Position fields) keeps its supports.
- Rotating, scaling or mirroring removes them, because they no longer fit, and the model goes back
  to the plate. Undo brings them back.
- **Export** refuses a model that floats above the plate without supports.

## Settings (Supports tab)
| Setting | What it does |
|---|---|
| Level | Light, Medium or Heavy: how many supports automatic generation places, and where |
| Tip diameter, tip length | the contact point on the model |
| Diameter | the body of a support |
| Base diameter | the foot on the raft |
| Overhang angle | faces steeper than this get supports (also the red overhang colour) |
| Density | how close supports stand |
| Safe distance | how far support bodies keep from the model |
| Lift height | gap between the plate and the model |
| Auto bracing, bracing spacing | the lattice of braces between trunks, and how far apart braces are on close trunks |
| Let close supports share a trunk | a support next to another joins its trunk |
| Support islands | supports under parts of a layer with nothing below |
| Manual bracing | braces for supports you add by hand |
| Auto parent | supports join a trunk next to them (automatic ones and ones added by hand) |
| Base: pads, raft or none; thickness, margin | what the supports stand on |

Save your own mix as a preset with the **Supports presets** row.

## From the console or terminal
```
supports auto all          # auto supports for every model
supports 1                 # short for: supports auto 1
supports islands 1         # islands only, model 1
supports list              # how many supports each model has
overhangs all              # how much hangs over: area, free edges, places for supports
islands all                # check islands
supports clear 1
supports.add id=1 x=10 y=-4 z=22     # one support at a point on the model
supports.remove id=1 sid=4,7
supports.resize id=1 sid=4 diameter=1.2 tip=0.5
supports.set level=heavy             # light, medium or heavy
supports.set base=pads               # pads or raft; raft=false for none
supports.base id=1                   # rebuild the base under model 1's supports
```
`copal-cli run part.copal supports.auto id=1` does the same without opening the app.

## Planned
Full tree supports, support painting, a proximity check, STL export with supports.
