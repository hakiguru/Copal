# The Prepare step: supports, island check, hollowing, drain holes.

# The three levels of automatic supports (prep::levels).
prep-level-light = Light
prep-level-light-hint = Islands, the start of the print and obvious overhangs, plus a wide grid on faces that look down steeply. The fewest marks.
prep-level-medium = Medium
prep-level-medium-hint = Also the places that may break: thin parts that lean out or look down, and faces that lean out further.
prep-level-heavy = Heavy
prep-level-heavy-hint = Everywhere a layer might fail to print: every face that looks down, however steep, and thin parts of any size.

# The kinds of base under the supports (prep::bases).
prep-base-raft = Raft
prep-base-raft-hint = One plate under all supports: holds best, uses the most resin
prep-base-pads = Pads
prep-base-pads-hint = Small feet on the plate, tied by a lattice of thin bars into one piece: holds well with little resin
prep-base-none = None
prep-base-none-hint = Supports stand on the plate with their cone feet only

# "Ready in one click" and the four steps. `target` is the scope in brackets: prep-selected or prep-all.
prep-ready-in-one-click = Ready in one click
prep-selected = selected
prep-all = all
prep-prepare-for-printing = Prepare for printing ({ $target })
prep-prepare-for-printing-hint = { $key }. Runs the steps checked below, in this order: turns the model the best way up, hollows it if you want, adds drain holes and supports, and checks the result. One undo step.
prep-runs-the-steps-checked-below = Runs the steps checked below, in this order.
prep-step-orient = 1 · Orientation
prep-step-orient-hint = Checked: Prepare for printing turns the model first. Unchecked: it stays as it is.
prep-step-hollow = 2 · Hollow
prep-step-hollow-hint = Checked: Prepare for printing hollows the model first (it saves resin and makes big parts pull less on the film). Unchecked: it stays solid.
prep-step-holes = 3 · Drain holes
prep-step-holes-hint = Checked: Prepare for printing adds drain holes to a hollow model. Unchecked: it adds none.
prep-step-supports = 4 · Supports
prep-step-supports-hint = Checked: Prepare for printing adds supports with the settings below. Unchecked: it adds none.

# Orientation: the four goals and the button.
prep-goal-balanced = Balanced
prep-goal-balanced-hint = Small layers that grow slowly, few overhangs, not too tall. The safe choice.
prep-goal-strong = Strong
prep-goal-strong-hint = The smallest layers: the least pull on the film and the plate. For big, heavy parts.
prep-goal-clean = Clean
prep-goal-clean-hint = The least area that hangs over: fewer supports and fewer marks.
prep-goal-low = Low
prep-goal-low-hint = The lowest print: the shortest print time.
prep-auto-orient = Auto orient ({ $target })
prep-auto-orient-hint = { $key }. Turns the model so it prints safely. Supports are removed, because they were made for the old orientation.

# Hollow.
prep-wall = Wall
prep-hollow = Hollow
prep-hollow-hint = Ctrl+H. Keeps walls of this thickness and removes the inside. Small closed pockets are filled again. Add drain holes so resin can flow out.
prep-make-solid = Make solid
prep-make-solid-hint = Ctrl+Shift+H. Fills the model again

# Drain holes.
prep-auto-holes = Auto holes
prep-auto-holes-hint = Ctrl+J. Drain holes from the shape of the hollow: every pool of resin gets a hole at its lowest point, big pools a second one so air comes in while the resin runs out. Needs a hollow model.
prep-remove-holes-hint = Removes the drain holes of the selected model, or of all
prep-add-by-click = Add by click
prep-add-by-click-hint = H. Click on the model to add a hole there, as deep as the wall. Put holes near the plate, at the lowest points of the hollow.

# Supports: base, where, the two sliders and the buttons.
prep-base-on-the-plate = Base on the plate
prep-where = Where
prep-everywhere = Everywhere
prep-everywhere-hint = Islands, lowest points, edges and overhangs: a full set of supports
prep-islands-only = Islands only
prep-islands-only-hint = Only the points that would print in mid-air: the least you need
prep-distance-from-model = Distance from model
prep-distance-from-model-hint = How far the bodies of the supports stay from the model, so they do not stick to it along their length. The tips still touch it. Supports that are there are made again when this changes.
prep-tip-depth-in-the-model = Tip depth in the model
prep-tip-depth-in-the-model-hint = How deep the tip of a support goes into the model. Less leaves smaller marks and the tips snap off cleanly; 0 means the tip only touches. Two layers (0.1 mm at 0.05 mm layers) are enough to hold.
prep-auto-supports = Auto supports ({ $target })
prep-auto-supports-hint = { $key }. Lifts the model, supports islands, the lowest zone and the overhangs the model does not hold itself, ties the supports together with braces and adds a base. Supports you placed by hand stay.
prep-auto-supports-for-all-models = Auto supports for all models

# The tools for single supports. The labels of Add, Remove and Delete come from common.ftl.
prep-click = Click
prep-tool-view = View
prep-tool-view-hint = V. Click models to select them, drag to turn the view
prep-tool-select = Select
prep-tool-select-hint = B. Click supports to select them, Shift+click adds, Delete removes
prep-tool-add-hint = A. Click on the model to add a support there. It joins the supports around it: a branch of the nearest one, or its own body tied to its neighbours with braces and bars.
prep-tool-erase = Erase
prep-tool-erase-hint = E. Click a support to remove it. Everything that ties it to its neighbours goes with it; what is left is tied together again.
prep-join-the-nearest-support = Join the nearest support
prep-join-the-nearest-support-hint = A new support next to another leans over and becomes its branch
prep-tie-to-neighbours-with-braces = Tie to neighbours with braces
prep-tie-to-neighbours-with-braces-hint = A new support with its own body gets braces to the ones around it

# Selected supports.
prep-supports-selected = { $n } supports selected
prep-body = Body
prep-tip = Tip
prep-apply-size = Apply size
prep-apply-size-hint = Give the selected supports this size
prep-delete-selected-supports-hint = Delete the selected supports (Delete)
prep-linked = Linked
prep-linked-hint = Also select everything tied to the selected supports
prep-deselect = Deselect
prep-deselect-hint = Esc

# Island check, overhangs and the readouts at the bottom.
prep-check-islands = Check islands
prep-check-islands-hint = I. Finds parts that would print in mid-air without a support
prep-overhangs = Overhangs
prep-overhangs-hint = How much hangs over, as numbers in the console
prep-remove-supports-hint = Ctrl+Shift+U. Removes the supports of the selected model, or of all
prep-all-islands-are-supported = All islands are supported
prep-islands-without-support = { $n } islands without support (red dots): add supports there
prep-support-counts = { $name }: { $supports } supports, { $braces } braces
prep-objects = Objects

# The line about the drain holes of the selected model (prep::hole_line).
prep-hole-solid = solid, no drain holes
prep-hole-solid-with-holes = solid: { $holes } holes do nothing until the model is hollow
prep-hole-closed-one = the hollow has no drain hole: resin stays inside
prep-hole-closed-many = { $closed } of { $cavities } hollows have no drain hole: resin stays inside
prep-hole-blind-one = 1 hole end in the wall: make them deeper or move them
prep-hole-blind-many = { $holes } holes end in the wall: make them deeper or move them
prep-hole-second = add a second hole so air gets in while resin runs out
prep-hole-open = { $holes } holes open the hollow
