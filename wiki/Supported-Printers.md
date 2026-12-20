| Status | Meaning |
|---|---|
| ✅ Stable | Confirmed by a real print sliced by Copal |
| 🧪 Experimental | Should work, not confirmed yet |
| ⏳ Planned | Not supported yet |

## Current list

Copal ships without printers. Every printer is a file you add yourself, and it stays 🧪
Experimental until someone reports a print sliced by Copal.

| Printer | File |
|---|---|
| Elegoo Saturn 4 Ultra 16K | [`contrib/presets/printers/elegoo-saturn-4-ultra-16k.toml`](https://github.com/hakiguru/Copal/tree/main/contrib/presets) in the repository: the project owner's printer, values read from files they printed |

Printer data comes from manufacturer specs; every printer file names its source. Copal writes
`.goo` files today; more file formats come later, `.ctb` first.

## Your printer is missing?
Add it yourself: a printer is a small text file in your printer folder. See
[[Add a printer or resin|Adding-Printers-and-Resins]]. One test print from you can move a
printer from experimental to stable.
