## Presets from the project
There are none. A resin is personal: the same bottle prints differently on another printer, in
another colour, from another batch, in a colder room. So every resin in Copal is your own (see
below) or a file someone shared, added with **Import file…**. Choosing a resin applies its
settings for your printer. A file someone shared is a starting point, not an answer: your own test
print is.

## Your own presets (0.1)
The Resin, Print, Layout, Supports and Hollow tabs have a presets row (**Exposure presets**,
**Supports presets**, …): **Load…**, a name field with **Save**, and **Delete…**.

| Kind | Tab | What it keeps |
|---|---|---|
| `exposure` | Resin | layer height, exposure, bottom layers and exposure, transition layers, light power |
| `motion` | Print | anti-aliasing, lift and retract (two stages), waits |
| `layout` | Layout | keep on plate, spacing, snapping |
| `supports` | Supports | every support setting |
| `hollow` | Hollow | wall thickness, precision, drain holes |
| `resin` | Resin → My resin | all print settings as a resin for this printer; it appears in the resin list (see below) |
| `printer` | Print → My printer | the printer itself: screen, build height, file format (see [[Add a printer or resin|Adding-Printers-and-Resins]]) |

From the terminal: `copal-cli presets save part.copal exposure "grey 21C"`,
`copal-cli presets load part.copal supports my-heavy`, or `presets …` in the console.

## Your own resins (0.2)
In **Settings → Resin → My resin**:
- fill in **Brand**, **Name** and **Color** and press **Save as my resin**. It saves everything
  from the Resin and Print tabs (exposure, waits, lift and retract) for the current printer and
  picks the new resin. When a resin of that name already exists the button reads **Update my
  resin** and replaces its settings for the current printer; a resin made for another printer
  keeps its other printers.
- In **My resin** a line **Source: …** shows where the settings of the chosen resin come from, when
  its profile for the current printer has a `source`.
- **Delete** removes the file of the personal resin you have chosen.
- **Import file…** adds a resin preset (`.toml`), for example one a friend shared. Dropping a
  `.toml` file on the Copal window does the same.
- **Open folder** opens the resin folder in your file manager.

### The price of a resin (0.4)
**Settings → Resin → Price**: what a bottle costs **per kilogram** or **per litre**, the currency
(any text: `₽`, `$`, `EUR`) and the density (grams per millilitre, most resins are 1.05 – 1.25).
After slicing, Copal shows the resin volume, the weight and the price of the print. **Save as my
resin** keeps the price in your resin file, so it is there next time. A resin file without a price
keeps the price you typed before.

In a resin file the price goes into the profile:

```toml
[[profiles]]
printer = "my/printer-1"
resin_price = 2500          # per kilogram (or per litre with price_per = "l")
price_per = "kg"
currency = "₽"
resin_density_g_ml = 1.1
```

In the console: `print.set resin_price=30 price_per=l currency=$`.

### The resin folder
Every `.toml` file in the folder is one resin. Copal checks the folder every second or two while
it runs: copy a file in and it appears in the resin list, edit it and the changes load, delete it
and it disappears. Files that can't be read are listed in red with the reason. The folder has a
`README.txt` with the format, which Copal rewrites when its text has changed, so the folder never
keeps an old copy. Updates of Copal never touch your files: back them up or share them as they
are. The smallest file that works is:

```toml
brand = "Acme"
name = "My Resin"
color = "Grey"

[[profiles]]
printer = "my/printer-1"     # copal-cli printers lists the ids
exposure_s = 2.5
bottom_exposure_s = 30.0
```

Everything you leave out gets Copal's default. Add one `[[profiles]]` per printer.

Old files still load: the fields `type` and `based_on` are gone from a resin file, and
`presets save resin … type=` says why (a resin file has no type in it).

From the terminal:
```
copal-cli presets folder                         # where the folder is
copal-cli presets import "My Resin.toml"         # copy a file in
copal-cli presets reload                         # check every file
presets save resin "My Resin" brand=Acme color=Grey   # in the console or copal-cli shell
```

Lychee `.lyr` profiles are encrypted, so Copal can't read them. `presets import` refuses one with
the reason: "… is encrypted and Copal does not break that. Open the profile in Lychee and type the
values it shows into Copal (Settings → Resin)". **Import file…** and dropping a file on the window
take `.toml` files only. Copy the numbers from Lychee's resin settings into the Resin tab instead,
then save them as your resin.
