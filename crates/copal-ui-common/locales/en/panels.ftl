# Panels both apps use: step tabs, tools, settings tabs, scene list, status line, settings and
# the print history. The console at the bottom stays English.

# The folded tool windows.
panels-hide-hotkey = Hide ({ $key })

# Printer and resin pickers (top bar and tools).
panels-add-a-new-printer = Add a new printer
panels-choose-a-printer = Choose a printer
panels-add-a-new-resin = Add a new resin
panels-choose-a-resin = Choose a resin
panels-experimental-name = { $name }  (experimental)
panels-add-a-new-printer-item = Add a new printer…
panels-opens-the-print-tab = Opens the Print tab, where printers are added
panels-no-settings-for-this-printer = No settings for this printer:
panels-add-a-new-resin-item = Add a new resin…
panels-opens-the-resin-tab = Opens the Resin tab, where resins are added

# Tools of the Layout step. `key` is the key of the action, from the keymap.
panels-import-models = Import models…
panels-import-models-hint = STL, OBJ or 3MF ({ $key }). You can also drop files on the window.
panels-add-test-cube = Add test cube
panels-add-test-cube-hint = A 20 mm cube, handy for a first test print
panels-open-from-print-history = Open from print history…
panels-open-from-print-history-hint = Every model you exported, with its supports and settings, ready to open again ({ $key })
panels-transform = Transform
panels-move = Move
panels-rotate = Rotate
panels-scale = Scale
panels-gizmo-hint = { $key } — drag the handles in the 3D view. Ctrl snaps. Change keys in Keys (F1).
panels-drag-a-model-to-move-it = Drag a model to move it on the plate. Arrow keys nudge it.
panels-on-plate = On plate
panels-on-plate-hint = { $key }. Put the model down on the build plate
panels-center = Center
panels-center-hint = { $key }. Move the model to the middle of the plate
panels-auto-orient = Auto orient
panels-auto-orient-hint = { $key }. Turn the model the best way up for printing: tilted on two axes, small layers that grow slowly, few overhangs, steady on its supports. More choices in Prepare.
panels-reset-rotation = Reset rotation
panels-reset-rotation-hint = { $key }. Turn the model back to how it was imported
panels-reset-all = Reset all
panels-reset-all-hint = Rotation and size as imported
panels-mirror-x = Mirror X
panels-mirror-x-hint = Alt+X
panels-mirror-y = Mirror Y
panels-mirror-y-hint = Alt+Y
panels-mirror-z = Mirror Z
panels-mirror-z-hint = Alt+Z
panels-duplicate = Duplicate
panels-duplicate-hint = { $key }. A copy on a free place of the plate
panels-delete-hint = Delete or X
panels-plate = Plate
panels-arrange-all = Arrange all
panels-arrange-all-hint = { $key }. Place every model in neat rows
panels-undo-hint = Ctrl+Z
panels-redo-hint = Ctrl+Shift+Z
panels-outside-the-build-volume = Outside the build volume: { $names }. Arrange, move or scale them before export.
panels-objects = Objects

# Tools of the Export step.
panels-slice = Slice
panels-height = Height
panels-print-time = Print time
panels-cancel-esc = Cancel (Esc)
panels-slice-export = Slice & export…
panels-slice-export-hint = Ctrl+E
panels-saved-line = Saved { $name } — { $layers } layers, { $ml } ml, ≈ { $time }
panels-preview = Preview
panels-show-3d-view = Show 3D view
panels-show-layers = Show layers
panels-print-history = Print history
panels-every-export-is-saved-here = Every export is saved here with a copy of the project.
panels-history-item-hint = { $date } · { $layers } layers · { $time }
panels-open-history = Open history…

# Object list.
panels-no-objects-yet = No objects yet
panels-scene-item = { $name }   ·  { $tris } tri

# Personal presets of one kind.
panels-exposure-presets = Exposure presets
panels-motion-presets = Motion presets
panels-layout-presets = Layout presets
panels-supports-presets = Supports presets
panels-hollow-presets = Hollow presets
panels-load-ellipsis = Load…
panels-delete-ellipsis = Delete…
panels-nothing-saved-yet = Nothing saved yet

# Resin tab.
panels-layers-and-exposure = Layers and exposure
panels-layer-height = Layer height
panels-thickness-of-one-layer = Thickness of one layer
panels-exposure = Exposure
panels-uv-time-for-normal-layers = UV time for normal layers
panels-bottom-layers = Bottom layers
panels-bottom-layers-hint = First layers, exposed longer so the print sticks to the plate
panels-bottom-exposure = Bottom exposure
panels-uv-time-for-bottom-layers = UV time for bottom layers
panels-transition-layers = Transition layers
panels-transition-layers-hint = Layers between bottom and normal, exposure steps down
panels-light-power = Light power
panels-uv-pwm = UV PWM, 0–255
panels-exposure-depends-on-your-bottle = Exposure depends on your bottle, its color and the room temperature. Save what works as your own resin.
panels-price = Price

# Price of the resin.
panels-price-hint = What a bottle costs per kilogram or per litre. 0 = not known.
panels-per = per
panels-price-of-a-kilogram = Price of a kilogram
panels-litre = litre
panels-price-of-a-litre = Price of a litre
panels-density = Density
panels-density-hint = Grams per millilitre, for the weight. Most resins are 1.05 – 1.25.

# Print tab.
panels-anti-aliasing = Anti-aliasing
panels-bottom-layers-lift-and-retract = Bottom layers: lift and retract
panels-normal-layers-lift-and-retract = Normal layers: lift and retract
panels-stage-1 = stage 1
panels-stage-2 = stage 2
panels-lift = Lift
panels-lift-speed = Lift speed
panels-retract = Retract
panels-retract-speed = Retract speed
panels-two-stage-moves = Two-stage moves: the first stage is slow to peel gently. Stage 2 = 0 turns it off.
panels-wait-after-exposure = Wait after exposure
panels-pause-before-the-plate-lifts = Pause before the plate lifts
panels-wait-after-retract = Wait after retract
panels-pause-before-the-next-exposure = Pause before the next exposure, lets the resin settle
panels-printer-screen = { $w } × { $h } px, pixel { $pw } × { $ph } µm
panels-build-volume-line = Build volume { $x } × { $y } × { $z } mm
panels-file-line = File .{ $format } { $version }
panels-source-line = Source: { $source }

# Layout tab.
panels-moving-models = Moving models
panels-keep-models-on-the-plate = Keep models on the plate
panels-keep-models-on-the-plate-hint = After rotating or scaling, a model that stood on the plate stays on it
panels-spacing = Spacing
panels-spacing-hint = Gap between models for Arrange and new imports
panels-move-snap = Move snap
panels-move-snap-hint = Step when Ctrl is held while moving
panels-rotate-snap = Rotate snap
panels-rotate-snap-hint = Step when Ctrl is held while rotating
panels-scale-snap = Scale snap
panels-scale-snap-hint = Step when Ctrl is held while scaling
panels-handles = Handles
panels-gizmo-size = Gizmo size

# Supports tab. The levels and the kinds of base come from prep.ftl.
panels-used-by-automatic-and-manual-supports = Used by automatic and manual supports. The overhang angle also colors the faces that need them.
panels-level = Level
panels-shape = Shape
panels-round-tip = Round tip
panels-round-tip-hint = A ball: the smallest mark, and it comes off cleanly
panels-flat-tip = Flat tip
panels-flat-tip-hint = A cone with a flat end: more contact, a bigger mark
panels-tip-diameter = Tip diameter
panels-tip-diameter-hint = Diameter of the tip where it touches the model
panels-tip-length = Tip length
panels-tip-length-hint = Length of the thin cone at the top
panels-tip-depth = Tip depth
panels-tip-depth-hint = How deep the tip goes into the model. 0: it only touches
panels-break-point = Break point
panels-break-point-hint = Pinch the tip this far from the model, so that it snaps off there. 0: no pinch
panels-diameter = Diameter
panels-diameter-hint = Thickness of the support body at the top
panels-body-at-the-foot = Body at the foot
panels-body-at-the-foot-hint = Thickness of the body where it stands on its foot
panels-foot-diameter = Foot diameter
panels-foot-diameter-hint = Foot on the plate or the raft
panels-foot-height = Foot height
panels-foot-height-hint = Height of the cone foot
panels-placement = Placement
panels-overhang-angle = Overhang angle
panels-overhang-angle-hint = Downward faces flatter than this (from the plate) need supports
panels-density-supports-hint = More or fewer supports for the same area
panels-safe-distance = Safe distance
panels-safe-distance-hint = Keep support bodies this far from the model
panels-lift-height = Lift height
panels-lift-height-hint = Raise the model this much when supports are added
panels-brace-spacing = Brace spacing
panels-brace-spacing-hint = Distance between cross braces
panels-brace-automatic-supports = Brace automatic supports
panels-brace-automatic-supports-hint = Connect neighbouring supports with cross braces
panels-brace-supports-added-by-hand = Brace supports added by hand
panels-brace-supports-added-by-hand-hint = A new manual support connects to its neighbours
panels-let-close-supports-share-a-trunk = Let close supports share a trunk
panels-let-close-supports-share-a-trunk-hint = A support next to another leans over and joins it: fewer feet, a smaller base
panels-support-islands = Support islands
panels-support-islands-hint = Parts of a layer with nothing under them
panels-base = Base
panels-thickness = Thickness
panels-margin = Margin
panels-margin-hint = How far the raft reaches past the supports

# Hollow tab.
panels-used-by-hollow-and-the-drain-holes = Used by Hollow and the drain holes in the Prepare step. Kept with the project.
panels-walls = Walls
panels-wall-thickness = Wall thickness
panels-precision = Precision
panels-precision-hint = Voxel size for the inner wall. Smaller is slower and finer.
panels-fill-pockets-under = Fill pockets under
panels-fill-pockets-under-hint = Closed hollows smaller than this are filled again: they would only trap resin. 0 keeps them all.
panels-drain-holes = Drain holes
panels-depth = Depth
panels-depth-hint = How deep a hole goes into the wall

# Object tab: the transform fields of the selected object.
panels-select-an-object-to-see-its-settings = Select an object to see its settings
panels-object-size-line = { $x } × { $y } × { $z } mm   ·   { $tris } triangles
panels-position = Position
panels-rotation = Rotation
panels-size = Size
panels-keep-proportions = Keep proportions

# Status line under the 3D view.
panels-no-printer = no printer
panels-no-resin = no resin
panels-not-saved = not saved
panels-status-line = ·  { $printer }  ·  { $resin }  ·  { $height } mm, { $exposure } s  ·  { $layers } layers ≈ { $time }  ·  { $file }{ $dirty }

# Settings window.
panels-look = Look
panels-theme-default = Default — calm colors, orange outlines
panels-theme-art = Art — amber crystal borders
panels-dark = Dark
panels-light = Light
panels-interface-size = Interface size
panels-3d-view = 3D view
panels-turn-speed = Turn speed
panels-grid-on-the-plate = Grid on the plate
panels-grid-on-the-plate-hint = The lines every 10 mm
panels-build-volume = Build volume
panels-build-volume-hint = The box of the printer's build volume
panels-color-overhangs = Color overhangs
panels-color-overhangs-hint = Faces that need supports are colored
panels-from-below-only-the-base-outline = From below: only the base outline
panels-from-below-only-the-base-outline-hint = Seen from under the plate, the plate hides everything: only the outline of the base of the supports is drawn
panels-turn-the-view-the-other-way = Turn the view the other way
panels-turn-the-view-the-other-way-hint = Orbit with the mouse inverted
panels-wheel-up-zooms-out = Wheel up zooms out
panels-wheel-up-zooms-out-hint = Zoom with the wheel inverted
panels-prepare = Prepare
panels-support-level-of-a-new-project = Support level of a new project
panels-check-islands-after-adding-supports = Check islands after adding supports
panels-check-islands-after-adding-supports-hint = Looks for parts that would print in mid-air every time supports are added
panels-files = Files
panels-autosave-every = Autosave every
panels-autosave-copy = A copy of an unsaved project goes to the data folder as autosave.copal
panels-remember-the-last-folder = Remember the last folder
panels-remember-the-last-folder-hint = File dialogs start where you were last
panels-ask-before-overwriting = Ask before overwriting
panels-ask-before-overwriting-hint = An export never overwrites a file without asking
panels-print-history-and-slicing = Print history and slicing
panels-exports-kept-in-the-history = Exports kept in the history
panels-zero-means-all = (0 = all)
panels-threads-for-slicing = Threads for slicing
panels-threads-apply-from-the-next-start = The number of threads applies from the next start
panels-lines-kept = Lines kept
panels-keyboard = Keyboard
panels-show-shortcuts = Show shortcuts
panels-show-shortcuts-hint = Every key Copal listens to (F1)
panels-saved-to = Saved to { $path }
panels-also-settings-in-the-console = Also: `settings` in the console or copal-cli, e.g. settings theme=art mode=light

# What the last export will take.
panels-ready-to-print = Ready to print
panels-print-time-hint = Estimated from exposure, waits and lift speeds
panels-layers-high = { $layers } · { $height } mm high
panels-resin-hint = Everything that prints: models, supports and base
panels-weight = Weight
panels-weight-hint = Resin volume × density (Resin tab)
panels-price-summary-hint = Resin volume × resin price (Resin tab)
panels-type-the-resin-price-below = type the resin price below
panels-resin-price = Resin price
panels-print-history-hint = Every export with a copy of the project, supports and settings

# Print history window.
panels-exports-line = { $n } exports · { $dir }
panels-nothing-yet-every-export-lands-here = Nothing yet. Every export lands here with a copy of the project.
panels-history-line = { $date } · { $printer } · { $resin }
panels-history-details = { $layers } layers × { $layer_height } mm · { $height } mm · { $volume } ml{ $extra } · ≈ { $time } · exposure { $exposure } s, bottom { $bottom_layers } × { $bottom_exposure } s
panels-rating-of-5 = { $n } of 5
panels-printed-well = Printed well
panels-failed = Failed
panels-note-hint = note: what went right or wrong
panels-open-project = Open project
panels-open-project-hint = The project exactly as it was sliced, as a new unsaved copy
panels-show-folder = Show folder
panels-min-short =  min
