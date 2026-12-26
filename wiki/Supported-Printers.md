| Status | Meaning |
|---|---|
| ✅ Stable | Confirmed by a real print sliced by Copal |
| 🧪 Experimental | Should work, not confirmed yet |
| ⏳ Planned | Not supported yet |

## Current list

Copal ships no printers. Every printer is a file you add yourself.

| Printer | File |
|---|---|
| None yet | Copal ships no printer files: add your own |

The **`.goo` format is confirmed**: a file sliced by Copal printed correctly on a real `.goo`
printer (reported 2026-12-25). A printer file itself stays 🧪 Experimental until someone reports
a successful print of that printer with a file sliced by Copal; then it becomes ✅ Stable. Every
other format is experimental too, until a print of it is reported.

Printer numbers come from the manufacturer's spec page; put the link in `[sources]` of the printer
file, and the **Print** tab shows it as **Source: …**. Copal writes `.goo` files today; `.ctb`
comes in 0.6, more formats in 0.8. A community section on GitHub for printer and resin files opens
in 0.6.

## Your printer is missing?
Add it yourself: a printer is a small text file in your printer folder. See
[[Add a printer or resin|Adding-Printers-and-Resins]]. One test print from you can move a
printer from experimental to stable.
