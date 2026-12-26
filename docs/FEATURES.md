# Feature checklist

Goal: everything that LycheeSlicer **Lite + Plus** and Chitubox offer, free, in every edition.
The Lychee list comes from its public pricing page (Lychee Slicer 8, October 2026).
"Milestone" points to `docs/ROADMAP.md`; *later* means it left the plan for now
("Proposed to remove" there).

Legend: **L** = Lychee Lite (free), **P** = Lychee Plus (paid), **C** = Chitubox, **A** = Copal extra.
✅ = done in the version shown.

## General

| Feature | From | Milestone |
|---|---|---|
| Core slicing for resin printers | L | ✅ 0.1 |
| Multi-plate projects (several build plates in one project) | L limited, P full | later |
| "Magic button": one click → orient, hollow, holes, support, check | L basic | ✅ 0.3 (Prepare for printing) |
| "Batch button": the same for many models at once | P | not planned (Prepare for printing works on a selection; scripts do the rest) |
| Network / Wi-Fi printing | P | 0.8 |
| Local backups and autosave (no cloud, no account) | L | autosave ✅ 0.4.3, backups 0.9 |
| Multi-language UI | L | ✅ EN + RU (0.4.4) |
| Works fully offline, no ads, no account | A | always |
| Full CLI, shell, scripts, macros | A | ✅ CLI, shell, scripts (0.1); macros 0.9 |

## Supports

| Feature | From | Milestone |
|---|---|---|
| Auto supports | L, P (new system), C | ✅ 0.2, edges + lowest points + grid in 0.3, three levels in 0.4 |
| Island detector | L, C | ✅ 0.2 |
| Rafts | L | ✅ 0.2 |
| Premium raft styles (pads around feet, a grid of bars on the plate) | P | ✅ 0.4: raft, pads, grid |
| Parenting and bracing (supports linked to each other, cross braces) | L | ✅ bracing 0.2, shared trunks and one lattice 0.3, manual supports join in 0.3 |
| Inline supports | P | 0.3 |
| Proximity detection (supports too close to the model) | P | 0.7 |
| Grid supports | P | ✅ 0.3 (even grid on overhangs) |
| Projection supports | P | 0.3 |
| Support painting (paint areas that need / must not get supports) | P | 0.7 (mark faces that must stay clean) |
| Internal supports for hollow models | P (Lychee 8) | ✅ 0.3 (islands inside the hollow) |
| Manual add / delete / resize | L, C | ✅ 0.2 (drag a tip: 0.7) |
| Overhang report (area, lowest points, edges) | A | ✅ 0.3 |
| Suction cup and resin trap detection | C | ✅ 0.3 (drain hole check: closed hollows, blind holes); traps in solid parts 0.7 |

## Hollowing and layout

| Feature | From | Milestone |
|---|---|---|
| Hollowing 2D | L | later (3D hollowing covers it) |
| Hollowing 3D | P | ✅ 0.2 |
| Voxel hollowing 3D | P | ✅ 0.2, pockets filled in 0.3 |
| Hollow blockers (areas kept solid), automatic blockers | P | later |
| Infill / lattice inside hollow parts | P (Lychee 8), C | later |
| Drain holes | L, C | ✅ 0.2; automatic, per hollow, checked, depth by itself in 0.3; placed from the shape of the hollow (one per pool of resin, a second for air) |
| Repair tool | L, C | 0.5 |
| Auto orientation | L (Lychee 8), C | ✅ 0.3 (four goals), all axes in 0.4 |
| Auto arrange | L, C | ✅ 0.1 |
| Exact size in mm, scale about the base, fit to plate | A | 0.5 |
| Boolean mode | P | 0.5 |
| Ironing (smoothing a surface) | P | later |
| Measuring tool | P, C | 0.5 |
| Planar cut | P, C | 0.5 |
| Split tool | P, C | 0.5 |
| Assembly keys (pins for cut parts) | P | later |
| Manual / automatic model update (reload changed file from disk) | L manual, P auto | 0.9 |
| Text and logo emboss | C | later |
| Blender-style edit mode, modifiers | A | later |

## Preview

| Feature | From | Milestone |
|---|---|---|
| Layer preview | L, C | ✅ 0.1, real cross-section in 0.4.1 |
| Layer thickness preview | L | later |
| Physical size mode (see the model at real size on screen) | P | later |
| Picture view (nice render for sharing) | L | later |
| Problem report (islands, traps, thin walls) | C | mesh part 0.5, print part 0.7 |

## Import and export

| Feature | From | Milestone |
|---|---|---|
| STL / OBJ / 3MF import | L, C | ✅ 0.1 |
| STL / OBJ export with supports | L | 0.5 |
| Export scene | L | 0.5 |
| Native printer formats (`.goo`, `.ctb`, …) | L, C | `.goo` ✅ 0.1 (stable after a real print), `.ctb` 0.6, Photon Workshop 0.8 |
| Open and edit already sliced files | C | read only: inspect ✅ 0.1, convert 0.8 |

## Slicing settings

| Feature | From | Milestone |
|---|---|---|
| Anti-aliasing, grey levels, image blur | L, C | ✅ 0.1 (anti-aliasing, grey edges); blur later |
| Bottom / transition layers, wait times | L, C | ✅ 0.1 |
| Two-stage lift and retract | L, C | ✅ 0.1 |
| XY compensation, elephant foot | L, C | 0.7 |
| Exposure test print (RERF-style) | C | 0.7 |
| Calibration wizard per resin batch | A | 0.7 |

Not planned: model library / store, AI model generation, cloud accounts, a built-in printer and
resin database (the community presets section on GitHub replaces it).

## Done in 0.1 (Copal extras and basics)

| Feature | From | Milestone |
|---|---|---|
| Import STL, OBJ, 3MF; drag and drop | L, C | ✅ 0.1 |
| Move / rotate / scale gizmos with adjustable size; drag on the plate keeping height | L, C | ✅ 0.1 |
| Mirror, duplicate, arrange, drop to plate, snapping | L, C | ✅ 0.1 |
| Overhang colouring | L | ✅ 0.1 |
| Anti-aliasing, bottom / transition layers, two-stage lift | L, C | ✅ 0.1 |
| Layer preview | L, C | ✅ 0.1 |
| Print history with ratings | L, C | ✅ 0.1 |
| Print history keeps a snapshot of the project to reopen | A | ✅ 0.1 |
| Personal presets for every settings group, user resins | L, C | ✅ 0.1 |

## Done in 0.3

| Feature | From | Milestone |
|---|---|---|
| Personal printer templates in their own folder, next to the resin folder | L, C | ✅ 0.3 |
| Picture of the plate from the terminal (`copal-cli render`) | A | ✅ 0.3 |
| Models made of overlapping parts slice and hollow as one solid | L, C | ✅ 0.3 |
| Hotkeys for almost every action, shortcut list (F1) | L, C | ✅ 0.3, every key can be changed in 0.4 |
| Layer slider in the 3D view | L, C | ✅ 0.4; the cut shows the real cross-section of the layer (0.4.1) |
| Print cost from the resin price, summary after slicing | L, C | ✅ 0.4 |
| Models outside the build volume are marked | L, C | ✅ 0.3 |
| On plate, center, reset, nudge with the arrow keys | L, C | ✅ 0.3 |
| The console reaches everything the mouse does (`step`, `select`, `view`, `tool`, `panel`) | A | ✅ 0.3 |
