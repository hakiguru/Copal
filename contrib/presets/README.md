# Presets that are not built in

The files here are **not** compiled into Copal. They are here to be copied or imported by hand.

| File | What it is |
|---|---|
| `printers/elegoo-saturn-4-ultra-16k.toml` | Elegoo Saturn 4 Ultra 16K (`.goo`). Values read from the header of files the project owner printed. |
| `resins/anycubic-abs-like-pro-2-grey.toml` | Anycubic ABS-Like Resin Pro 2, grey, with the settings the owner prints on that printer. |

## How to add them

In Copal: **Settings → Print → My printer → Import file…** (or **Settings → Resin → My resin →
Import file…**), pick the `.toml` file, then choose it in the printer / resin list.
Or drop the file on the Copal window. Or copy the files by hand:

    # Linux
    cp contrib/presets/printers/*.toml ~/.config/copal/presets/printers/
    cp contrib/presets/resins/*.toml   ~/.config/copal/presets/resins/
    # Windows (PowerShell)
    Copy-Item contrib\presets\printers\*.toml $env:APPDATA\Copal\presets\printers\
    Copy-Item contrib\presets\resins\*.toml   $env:APPDATA\Copal\presets\resins\

Copal reads those folders while it runs: a file that is copied there shows up within a few
seconds. **Open folder** in the same panels shows where the folder is on your system.

The resin file only has settings for the printer above. If you import the resin before the
printer, it shows up under "No settings for this printer" until the printer is there.

Exposure depends on the printer, the colour, the batch and the room temperature. The numbers in
the resin file are what worked for one bottle on one printer; run the calibration wizard for
your own.
