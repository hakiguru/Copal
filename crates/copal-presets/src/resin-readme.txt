Your own resins for Copal
=========================

Every .toml file in this folder is one resin. Copal reads the folder while it runs: drop a file
here and it shows up in the resin list within a few seconds. Updates of Copal never touch it.

The easiest way to make a file: set the exposure and motion in Copal (Settings → Resin), then
"Save as my resin". You can also copy a file someone shared with you, or write one by hand (the
values below are only an example):

    brand = "Acme"
    name = "Tough Grey"
    color = "Grey"

    [[profiles]]
    printer = "my/printer-1"                   # `copal-cli printers` lists the ids
    layer_height_mm = 0.05
    exposure_s = 2.5
    bottom_layers = 5
    bottom_exposure_s = 30.0
    transition_layers = 5
    source = "my test prints"

Only `[[profiles]]` with a `printer` is required. Everything you leave out gets Copal's default.
Add one [[profiles]] section per printer. Waits, lift and retract use the names Copal shows in
Settings → Resin, for example:

    rest_after_retract_s = 2.0
    lift_mm = [5.0, 3.0]          # two-stage lift: first stage, second stage (mm)
    lift_speed = [60.0, 150.0]    # mm/min

Every resin in the list comes from this folder. Without an id the resin is "my/<file name>".
