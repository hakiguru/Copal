# The 3D view: the lines under it, the buttons over it, the layer slider and the layer preview.

# A model that will not print where it stands.
view3d-is-outside-the-build-volume = { $name } is outside the build volume
view3d-models-are-outside-the-build-volume = { $count } models are outside the build volume

# What a drag is doing, in numbers (drawn in a monospace font under the view).
view3d-rotation-readout = rotation  X { $x }°   Y { $y }°   Z { $z }°
view3d-scale-readout = scale  X { $x } %   Y { $y } %   Z { $z } %
view3d-position-readout = position  X { $x }   Y { $y }   Z { $z } mm

# Help line for the active Prepare tool.
view3d-click-supports-to-select = Click supports to select · Shift+click adds · Delete removes · Esc stops
view3d-click-on-the-model-to-add-a-support = Click on the model to add a support · Esc stops
view3d-click-a-support-to-remove-it = Click a support to remove it with its ties · Esc stops
view3d-click-on-the-model-to-add-a-drain-hole = Click on the model to add a drain hole · Esc stops

# The OpenGL renderer could not start.
view3d-3d-view-not-available = 3D view not available: { $error }

# Buttons over the view: camera, overhangs, handles.
view3d-iso = Iso
view3d-front-left-view-from-above = Front-left view from above (4)
view3d-top = Top
view3d-from-above = From above (5)
view3d-front = Front
view3d-from-the-front = From the front (6)
view3d-side = Side
view3d-from-the-right-side = From the right side (7)
view3d-fit = Fit
view3d-show-the-whole-plate-and-every-model = Show the whole plate and every model (F or double-click)
view3d-overhangs = Overhangs
view3d-overhangs-on = Overhangs: on
view3d-color-the-faces-that-need-supports = Color the faces that need supports (O). Always on in Prepare.
view3d-move = Move
view3d-move-handles = Move handles ({ $key }). Ctrl snaps.
view3d-rotate = Rotate
view3d-rotate-handles = Rotate handles ({ $key }). Ctrl snaps.
view3d-scale = Scale
view3d-scale-handles = Scale handles ({ $key }). Ctrl snaps.
view3d-handles = Handles
view3d-smaller-gizmo = Smaller gizmo
view3d-bigger-gizmo = Bigger gizmo
view3d-show-the-sliced-layers = Show the sliced layers (L)
view3d-drop-stl-obj-or-3mf-files-here = Drop STL, OBJ or 3MF files here, or use Import (Ctrl+I)

# The layer slider on the right of the view.
view3d-layer-shown-in-the-3d-view = Layer shown in the 3D view
view3d-look-at-the-model-up-to-this-layer = Look at the model up to this layer. { $up } / { $down } move it, double-click shows every layer.
view3d-show-every-layer = Show every layer

# The layer preview of the Export step.
view3d-3d-view = 3D view
view3d-back-to-the-3d-view = Back to the 3D view (L)
view3d-layer = layer
view3d-front-edge = front
view3d-layer-info = Layer { $n } / { $total }   ·   z { $z } mm   ·   exposure { $exposure } s
view3d-nothing-to-slice = Nothing to slice
