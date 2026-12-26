A **`.copal`** file saves everything: models, positions, supports, settings, printer and resin.

- It opens in Copal, Copal Lite and Copal CLI.
- It is a zip archive inside: `project.json` (the project, its settings, and the supports and drain
  holes of every model) and one binary mesh file per model, `meshes/<id>.bin`, plus
  `meshes/<id>.cavity.bin` for the inside of a hollow model. There is no picture in the file.
- Newer Copal versions open older projects automatically. A project written by a newer Copal is
  refused with a message that asks you to update.

**Autosave** *(0.4)*: while there are unsaved changes, Copal writes a copy of the project every few
minutes (**Settings → Files → Autosave every**, 5 minutes by default, 0 turns it off). It is one
file, `autosave.copal` in Copal's data folder — `~/.local/share/copal` on Linux,
`%APPDATA%\Copal` on Windows — and it is replaced every time, so it is a safety net and not a
history. No cloud, no account.

Local backups and restore are planned for 0.9.
