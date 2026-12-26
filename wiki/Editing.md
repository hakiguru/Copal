> [!NOTE]
> 🚧 This page describes planned features. The object operations arrive in **Copal 0.5**; the rest
> of the list is not planned for now. Details may change.


Copal does the operations a print needs, so small fixes don't need another program.

## Already there
- **Exact size in mm** — the **Size** fields in the Object tab, with **Keep proportions** for the
  other sides.
- **A cube** — **Add test cube** in the Layout tools puts a 20 mm cube on the plate.

## Coming in 0.5
- **Scale** — about the base of the model or about its middle, fit to plate, fit to height, a unit
  fix (inch → mm); type a number while dragging, and `X` `Y` `Z` lock an axis after `G` / `R` / `S`
  (today `X` is Delete). Uniform scaling keeps the supports and scales them with the model.
- **Repair** — check and fix holes, flipped normals, non-manifold edges.
- **Boolean** — union, difference, intersection between objects.
- **Cut and split** — cut with a plane (with caps), split into parts, split by shells, merge.
- **Primitives** — sphere, cylinder, cone, torus.
- **Measure** — distance between two points, with Δx / Δy / Δz.
- **Export** — STL and OBJ with supports and base.

## Not planned for now
- **Edit mode** (`Tab`) — vertices, edges, faces; extrude, inset, subdivide. `1` `2` `3` are the
  step keys today.
- **Modifiers** — mirror, array, boolean, decimate, hollow, changed any time.
- **Assembly keys** — pins and holes so cut parts fit back together.
- **Ironing** — smooth a chosen surface.
- **Text** — emboss or engrave text and logos.
