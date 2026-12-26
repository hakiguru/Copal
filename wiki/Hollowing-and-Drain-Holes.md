Hollow models use less resin, weigh less and crack less often. A big hollow part also pulls less
on the film than a solid one, because each layer is only a wall. Everything here is in the
**Prepare** step, in **2 · Hollow** and **3 · Drain holes** of the tools panel on the left.
**Prepare for printing** at the top of that panel does both for you when **2 · Hollow** and
**3 · Drain holes** are checked (see [[Prepare]]).

## Hollowing
1. Set the **Wall** thickness (2–3 mm for most figures).
2. Press **Hollow** (`Ctrl+H`). With a model selected only that model is hollowed, otherwise all
   of them.

Copal builds an inner wall that follows the outside at that distance and leaves the inside empty.
The model in the 3D view does not change; the slices show the hollow (Export → layer preview).
Models made of several parts that run into each other (a body with a handle pushed into it) are
hollowed as one solid.
**Make solid** (`Ctrl+Shift+H`) undoes the hollowing.

The console says what was done: how much resin is saved, how many separate hollows there are and
how many pockets were filled.

### Pockets (0.3)
A thick ear or a fist can get a small hollow of its own, closed on all sides. No drain hole reaches
it, so it only traps resin. Copal fills such pockets again. **Hollow** tab → **Fill pockets under**
sets the size (50 mm³ by default, 0 keeps every hollow).

### Precision
**Hollow** tab → **Precision** is the voxel size: smaller is more exact and slower. A model too big
for the voxel size you chose gets bigger voxels by itself, and the console says which size was used.

## Drain holes
Every hollow needs holes. Without them resin stays trapped inside, and while printing the hollow
works like a suction cup on the film: that is how hollow prints come off the plate.
Use at least two per hollow: one lets resin out, one lets air in.

### Auto holes (0.4.4)
Press **Auto holes** (`Ctrl+J`). Copal looks at the shape of the hollow and places the holes
itself, in one click. The button needs a hollow model and is grey without one; `Ctrl+J` still
runs it, and then the console says "drain holes need a hollow model: hollow it first" and the step
gets a cross.

- The floor of a hollow is not flat. Every dip where resin would stay when the part is turned over
  is a *pool*. Every pool worth a hole gets one at its lowest point; a dip shallower than 0.4 mm or
  smaller than 30 mm³ is left alone. The lowest pool always gets a second hole so air comes in
  while the resin runs out, and the other pools get a second one only when they hold 100 mm³ or
  more. A simple hollow gets two holes, a complicated one as many as it has pools.
- A hole goes straight up when the surface below it is flat enough (a vertical hole prints best),
  otherwise along that surface's normal, otherwise out through the nearest side wall.
- A hole is placed only where it opens the hollow over its whole width, its tube stays inside the
  model, its mouth is on the outside, it is at most 14 mm from the hollow and it keeps a gap to
  the other holes. So it never cuts an edge or a thin wall, and never lands right next to another
  hole.
- A small hollow gets smaller holes, so a 3 mm hole does not cut a little pocket to pieces.
- Holes you placed by click stay, and the new holes keep their distance from them. Pressing
  **Auto holes** again replaces only its own holes.

The console says what was done: "[id] N drain holes: D at the lowest points of the hollow, A for
air". When a pool got no hole it adds "[id] M pools of resin got no hole: the model is too thin or
too small there", and the step gets a cross.

Turn the model first, then add the holes: the lowest points change with the orientation.
**Prepare for printing** places the automatic holes again when it turns a model, or when the model
has none or has automatic ones. Holes by click stay, and the model is lifted only later, when the
supports are added.

### By click
1. Set the hole **Ø** (diameter).
2. Choose **Add by click** (`H`) and click on the model. The hole goes in along the surface and is
   just deep enough to open the hollow, however thick the wall is there. Put holes low (near the
   plate) and in hidden spots.

On a solid model a hole gets the depth from the **Hollow** tab.
**Remove** removes the holes of the selected model, or of all models when none is selected.
Holes are cut through the wall in the slices. They move and turn with the model.

### Do the holes work? (0.3)
The line under the buttons tells you. It stays grey when all is well and when a line is only
advice, and turns red when something is wrong:

| It says | What it means |
|---|---|
| solid, no drain holes | the model is not hollow, so there is nothing to drain. The line stays grey |
| solid: N holes do nothing until the model is hollow | holes on a solid model do nothing until you hollow it. The line stays grey |
| 2 holes open the hollow | all is well. The line stays grey |
| the hollow has no drain hole: resin stays inside | resin stays inside: add holes. The line turns red |
| 1 of 2 hollows have no drain hole: resin stays inside | a separate hollow was missed: add a hole there. The line turns red |
| 1 hole ends in the wall: make it deeper or move it | a hole does not reach the hollow. The line turns red |
| add a second hole so air gets in while resin runs out | advice only, the line stays grey: one hole drains slowly, because no air gets in |

`holes check` in the console says the same. Supports keep out of the holes and hold the rim
around a hole at the lowest point of a model.

## From the console or terminal
```
hollow all                 # hollow every model with the wall from the Hollow tab
unhollow 1                 # make model 1 solid again
holes auto all             # drain holes from the shape of every hollow
holes auto 1 3             # model 1, at most three holes per hollow
holes                      # which models are hollow and what holes they have
holes check                # do the holes open every hollow?
holes clear 1
object.hollow id=1 thickness=2.5
holes.auto id=1 max=4 diameter=3                      # at most 4 per hollow (0: as many as it needs)
holes.add id=1 x=-14 y=-35 z=30 diameter=3           # as deep as the wall
holes.add id=1 x=-14 y=-35 z=30 diameter=3 depth=4   # your own depth
hollow.set min_pocket_mm3=80
```
`holes.auto id=<id> [max=<n>] [diameter=<mm>]` takes `max` from 0 to 16: 0, the default, means as
many as the hollow needs, at most 8 per hollow. `diameter` goes from 0.5 to 20 mm; without it the
hole size of the **Hollow** tab is used. `max` replaces the old `count`. In the shell:
`holes [auto|clear|check] [id|all] [max]`.

## Planned
Infill and hollow blockers are not planned for now.
