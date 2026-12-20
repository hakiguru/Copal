Your own printers for Copal
===========================

Every .toml file in this folder is one printer. Copal reads the folder while it runs: drop a file
here and the printer shows up in the printer list within a few seconds. Updates of Copal never
touch it.

The easiest way to make a file: "Add a printer by its numbers" (Settings → Print → My printer),
or `presets add printer <name> brand=<brand> resolution=<x>,<y> size=<x>,<y> height=<mm>
format=<ext>` in the console. You can also choose a printer close to yours, "Save as my printer"
(`presets save printer <name>`) and change the numbers in the file, copy a file someone shared
with you, or write one (the values below are only an example):

    brand = "Acme"
    model = "Printer 1"

    [screen]
    resolution = [11520, 5120]       # pixels, X and Y
    size_mm = [218.88, 122.88]       # size of the display area
    mirror_x = false
    mirror_y = true                  # flip the image top to bottom

    [build]
    height_mm = 200.0

    [file]
    format = "goo"                   # the file the printer reads
    format_version = "V3.0"
    thumbnails = [[116, 116], [290, 290]]
    anti_aliasing_levels = 8

    [motion]
    supports_tsmc = true             # two-stage lift and retract

    [sources]
    values = "where the numbers come from"

Only [screen] (resolution, size_mm), [build] and [file] are required. Without an id the printer
is "my/<file name>"; brand and model are taken from the file name when they are missing.

A file saved again under the same name replaces the older one.

Copal writes .goo files today. A printer with another format can be laid out and prepared, and
it exports as soon as Copal learns that format.

Resins live next door, in the "resins" folder.
