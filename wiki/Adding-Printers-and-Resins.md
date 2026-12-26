Printers and resins are plain text files (`.toml`). You can add your own in a minute, and share
them with others or with the project.

## The lists at the top
The **Printer** and **Resin** lists in the top bar hold what Copal knows. As long as there is no
printer (or no resin), the closed list reads **Add a new printer** (or **Add a new resin**) instead
of *Choose a printer* (*Choose a resin*).

The entry **Add a new printer…** (**Add a new resin…**) is always at the bottom of its list, also
when there are printers and resins to choose from; its hover text says "Opens the Print tab, where
printers are added" ("Opens the Resin tab, where resins are added"). Choosing it opens the **Print**
tab (the **Resin** tab), shows the settings panel, opens **Add a printer by its numbers** for a
printer, and blinks the outline of the settings panel in orange twice (1.5 s), so you see where to
look. The console then says "Add your printer under My printer: type its numbers, import a file, or
open the printer folder"; for a resin it says "Add your resin under My resin: save the settings of
the Resin tab as yours, import a file, or open the resin folder".

In the console of the apps, `tab object|resin|print|layout|supports|hollow` opens a settings tab and
lights up the settings panel the same way.

With no printer chosen, **My printer** is the first thing in the **Print** tab (and **My resin**
in the **Resin** tab when no resin is chosen). Under the facts of a printer the Print tab shows a
line **Source: …** when the printer file has `[sources] values`; **My resin** shows the `source` of
the resin profile for the current printer.

## Your own templates (0.3)
Copal keeps your templates in two folders, one for printers and one for resins:

| System | Printers | Resins |
|---|---|---|
| Linux | `~/.config/copal/presets/printers/` | `~/.config/copal/presets/resins/` |
| Windows | `%APPDATA%\Copal\presets\printers\` | `%APPDATA%\Copal\presets\resins\` |

Every `.toml` file in them is one printer or one resin. Copal reads the folders while it runs: put
a file there and it shows up in the list within a few seconds, without a restart. Updates of Copal
never touch them. Each folder has a `README.txt` with the file format; Copal rewrites it when its
text has changed, so a folder never keeps an old copy.
`presets folder` in the console prints both paths; **Open folder** in the Print tab (printers) and
in the Resin tab (resins) opens them.

### Add a printer
The quickest way: **Settings → Print → My printer → Add a printer by its numbers**. Type the
brand, the model, the screen resolution in pixels, the size of the display area in mm, the build
height and the file format, tick what applies, and press **Add printer**. Copal writes the file to
your printer folder and selects the printer. In the console:

    presets add printer <name> brand=<brand> resolution=<x>,<y> size=<x>,<y> height=<mm> format=<ext> [mirror_x=true|false] [mirror_y=true|false]

The other way:
1. Copal ships no printers: choose one of your own, or add one by its numbers (above).
2. **Settings → Print → My printer**: type a name and press **Save as my printer**
   (console: `presets save printer <name>`).
3. Press **Open folder**, open the new file in a text editor and change the numbers: screen
   resolution, display size, build height. Save it; Copal picks up the change.

**Delete** next to **Save as my printer** removes the file of the personal printer you have chosen.

Or write the file yourself. Only three parts are required:

```toml
brand = "Acme"
model = "Printer 1"

[screen]
resolution = [11520, 5120]       # pixels, X and Y
size_mm = [218.88, 122.88]       # size of the display area
mirror_y = true                  # flip the image top to bottom

[build]
height_mm = 200.0

[file]
format = "goo"
format_version = "V3.0"          # the version of .goo the printer reads

[sources]                       # optional: where the numbers come from
values = "Manufacturer spec page"
```

A printer without an `id` is `my/<file name>`. Copal writes `.goo` files today, version V3.0: a
printer with another format can be laid out and prepared, and it exports as soon as Copal learns
that format. A printer that reads another version of `.goo` is refused at export: fix
`format_version` in its file (an empty one is accepted). See [[Slice and export|Slice-and-Export]].

Old files still load. The fields `screen.greyscale_bits`, `file.thumbnails`,
`file.anti_aliasing_levels` and the section `[motion] supports_tsmc` are gone from the printer
file, and `presets add printer … tsmc=` says why: a printer file has no motion in it.

### Add a resin
Set the exposure and motion, then **Settings → Resin → My resin → Save as my resin**.
See [[Resin presets|Resin-Presets]] for the file format.

### Import a file someone shared
**Import file…** (Print tab or Resin tab), drop the file on the Copal window, or
`presets import <file.toml>`. Copal tells printers and resins apart by itself and puts each in its
folder. A broken file is named in the console with the reason.

A Lychee preset (`.lyr`) is encrypted and Copal does not break that. `presets import` refuses it
with the reason: "… is encrypted and Copal does not break that. Open the profile in Lychee and type
the values it shows into Copal (Settings → Resin)". **Import file…** and dropping a file on the
window take `.toml` files only, so a `.lyr` never gets that far.

## Share with the project
Planned for 0.6: a community presets section on GitHub. Anyone can upload a printer or resin file
through a form, without git; the file is checked and published with its print report. Until then,
send yours with a pull request or an issue.

### Send a printer file
1. Take your printer file from your printer folder.
2. Fill in the screen resolution, display size, build height and file format from the
   **manufacturer's spec page**. Put the link in `[sources]`.
3. Open a pull request, or attach the file to an issue.

### Confirm a printer works
Print a test model and open a **Printer test report** issue with a photo. There is no button for
that in Copal: `status` is a field of the printer file, `experimental` until the print is reported
and `stable` after it.

### Send a resin file
1. Set your exposure in **Settings → Resin**, then **My resin → Save as my resin**.
2. Attach the `.toml` from your resin folder to a **Resin calibration result** issue.

The [[Calibration wizard|Calibration-Wizard]], which finds the settings for your bottle and shares
the result, is planned for 0.7.

### Rules
- Every value needs a source: a link or your own test.
- Don't copy settings databases from other slicers.
