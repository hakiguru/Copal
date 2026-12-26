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
4. Set how far the supports stay from the model, and how deep their tips sit in it (0.4.4):
   - **Distance from model** (0.1–3.0 mm, 0.5 mm by default) — how far the bodies of the supports
     keep from the walls of the model, so resin does not glue a support to the model along its
     length. The tips still touch the model: a gap there would leave the first layer hanging in
     the air. Changing it makes the automatic supports of the models that already have supports
     again.
   - **Tip depth in the model** (0.0–0.5 mm, 0.1 mm by default) — how deep the tip goes into the
     model (two layers at 0.05 mm). That much is enough to hold; less leaves smaller marks and
     makes the tips snap off cleanly, 0 means the tip only touches. The tip is a ball by default,
     so the mark it leaves is a little smaller than the tip diameter. Changing it rebuilds the
     support meshes.
5. Press **Auto supports** (`Ctrl+U`). With a model selected only that model gets supports,
   otherwise all of them. It runs in the background; a big model takes a few seconds. Right after,
   Copal checks the islands and says if all of them are held.

While that runs a small loading sign turns at the right of the **4 · Supports** title. When it is
done a green tick is drawn there when the supports were placed and a red cross when they reported
an error or found nothing to support. The island check that follows (**Settings → Prepare →
Check islands after adding supports**, on by default) marks the step again: a tick only when every
island is held.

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
- keeps every support out of the model: a body, a bend, a brace or a bar is only placed where the
  whole tube around it is free. The test is exact — the capsule around the part against the mesh —
  so a thin wall between two sample points is found too, and nothing is driven through it,
- bends a support around a part of the model below it, or lets it start on the model when there
  is no way down,
- lets close supports **share a trunk**: a support next to another leans over and joins it, so
  there are fewer feet and a smaller base (**Let close supports share a trunk** in the Supports tab),
- makes tall supports thicker, because long thin ones sway,
- ties the trunks into a **lattice** (see below),
- puts a base under all feet: a raft, the feet tied into a net by bars, or nothing (see below).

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
| **Pads** (the default) | the cone feet of the supports, tied together by bars on the plate, like a net | holds almost like a raft with much less resin |
| **Raft** | one chamfered plate under all feet | the strongest hold, big and heavy parts |
| **None** | only the cone feet of the supports | small parts on a well-levelled plate |

Changing the base rebuilds it under the supports that are already there; the supports themselves
stay. Raft thickness and margin (Supports tab) set the thickness and the size of the raft. The
bars follow the foot diameter, and are as thick as they are wide: 0.32 × foot diameter, 0.6 mm at
least. In the console: `supports.set base=pads` then `supports.base id=1`.

## Supports hold each other (0.3)
A single thin support bends. Tied to its neighbours it does not. With **Brace automatic supports**
on (Supports tab) every trunk is tied with diagonal braces to its three nearest neighbours, and all
trunks of a model hang together as one lattice: no group stands alone. Braces climb at 45°,
alternate their direction, and never go through the model. Trunks that stand close get a brace
every **Brace spacing** millimetres, trunks further apart get an unbroken zigzag.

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
ask for a support. Faces that lie on the plate do not count, and are not tinted in the 3D view.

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
on it — the raft, the bars of the lattice, the feet. `copal-cli render part.copal --view
under` shows the same. Turn it off in **Settings → From below: only the base outline**.

## Islands check
**Check islands** (`I`) looks for parts of a layer that nothing holds and marks them with red dots in the
3D view. "All islands are supported" means the model is safe to slice. The check runs by itself
after auto supports. **Prepare for printing** counts the islands that are left and names them in
the console; **Check islands** shows them as red dots. It looks inside hollows and around drain
holes too. Where a red dot stays, add a support by hand.

## Supports and moving the model
- Moving the model (drag, gizmo or the Position fields) keeps its supports.
- Rotating, scaling or mirroring removes them, because they no longer fit, and the model goes back
  to the plate. Undo brings them back.
- **Export** refuses a model that floats above the plate without supports.

## Settings (Supports tab)
The tab has four parts: **Level**, **Shape**, **Placement** and **Base**.

| Setting | What it does |
|---|---|
| Level | Light, Medium or Heavy: how many supports automatic generation places, and where |
| **Shape** | |
| Round tip / Flat tip | a ball: the smallest mark, and it comes off cleanly / a cone with a flat end: more contact, a bigger mark |
| Tip diameter | diameter of the tip where it touches the model (0.45 mm) |
| Tip length | length of the thin cone at the top |
| Tip depth | how deep the tip goes into the model (0.1 mm). 0: it only touches |
| Break point | pinch the tip this far from the model, so that it snaps off there (0: no pinch) |
| Diameter | thickness of the support body at the top (1.2 mm) |
| Body at the foot | thickness of the body where it stands on its foot (1.2 mm); changing it makes the supports again |
| Foot diameter | the cone foot on the plate or the raft (2.8 mm) |
| Foot height | height of the cone foot (0.8 mm) |
| **Placement** | |
| Overhang angle | faces steeper than this get supports (also the lilac overhang colour) |
| Density | how close supports stand |
| Safe distance | how far support bodies keep from the model |
| Lift height | gap between the plate and the model |
| Brace spacing | how far apart braces are on close trunks |
| Brace automatic supports | the lattice of braces between trunks |
| Brace supports added by hand | braces for supports you add by hand |
| Let close supports share a trunk | a support next to another leans over and joins its trunk: fewer feet, a smaller base |
| Support islands | supports under parts of a layer with nothing below |
| **Base** | |
| Raft, Pads or None; thickness, margin | what the supports stand on; thickness and margin belong to the raft |

Save your own mix as a preset with the **Supports presets** row.

## What a support looks like (0.4.4)
A support is one swept tube, not a pile of parts: the tip (a ball, or a cone with a flat end) that
reaches the tip depth into the model, a cone up to the body, the body that tapers from its
diameter at the top to the body at the foot, and a cone foot with the foot height on the plate or
the raft. Where the body has to go around a part of the model it bends, and every bend is a smooth
arc, not a corner. **Break point** pinches the tip so that it snaps off there. Supports that stand
on the model end like the tip: a ball, or a flat end with **Flat tip**.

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
supports.set safe_distance_mm=0.8    # how far support bodies stay from the model
supports.set tip_embed_mm=0.05       # how deep the tips sit in the model
supports.set tip_shape=cone           # sphere (the default) or cone
supports.set tip_break_mm=0.8         # pinch the tip 0.8 mm from the model
supports.set body_base_diameter_mm=1.6   # the body at its foot (1.2 at the top)
supports.set base_height_mm=1.0       # height of the cone foot
supports.set base=pads               # pads or raft; raft=false for none
supports.base id=1                   # rebuild the base under model 1's supports
```
`copal-cli run part.copal supports.auto id=1` does the same without opening the app.

## Planned
STL / OBJ export with supports (0.5). Faces that must stay clean of supports, a proximity check,
dragging a tip to move it (0.7). Tree supports are not planned for now.
