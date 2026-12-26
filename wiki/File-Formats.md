> [!NOTE]
> Copal writes and reads `.goo` since **Copal 0.1**; `.ctb` comes in **0.6** and more formats in
> **0.8**. The rows marked *planned* are not there yet.


Each printer brand uses its own file format. What Copal writes and reads, and what is planned:

| Format | Printers | Version |
|---|---|---|
| `.goo` | Elegoo (newer models) | 0.1, stable |
| `.ctb` | Chitu boards: older Elegoo, Phrozen, many others | 0.6, planned |
| Photon Workshop (`.pwmx`, `.pwma`, `.pm3`, `.pm4n`, `.pm5`, `.pm7` …) | Anycubic | 0.8, planned |
| `.cxdlp` | Creality | 0.8, planned |
| `.prz` | Phrozen (newer models) | 0.8, planned |
| `.sl1`, `.sl1s` | Prusa | 0.8, planned |
| `.jxs` | Uniformation | 0.8, planned |
| NanoDLP / Klipper / generic `.zip` | many | 0.8, planned |
| `.lgs`, `.fdg`, `.cws`, `.zcode`, `.svgx`, `.osf`, LUMEN … | others | later |

**Which one does my printer use?** Select your printer in Copal and it picks the format for you.

A file sliced by Copal printed correctly on a real `.goo` printer (reported 2026-12-25), so `.goo`
is *stable*. Every other format is *experimental* until someone reports a print of it.
