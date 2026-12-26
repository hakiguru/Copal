<p align="center">
  <img src="assets/wordmark.png" width="432" alt="Copal">
</p>

<p align="center">
  <b>A free and open-source slicer for resin 3D printers.</b><br>
  Full-featured. No ads. No paywalls. No accounts.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-f07a12?style=flat-square"></a>
  <a href="https://github.com/hakiguru/Copal/releases"><img alt="Status: 0.4" src="https://img.shields.io/badge/status-0.4%20early-b03a06?style=flat-square"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-fc9e26?style=flat-square">
  <img alt="Written in Rust" src="https://img.shields.io/badge/made%20with-Rust-702004?style=flat-square">
</p>

---

> [!NOTE]
> **Copal prepares a model in one click.** Import STL / OBJ / 3MF, press **Prepare for
> printing**: the model is turned the best way up, hollowed, given drain holes and supports, and
> checked. Then look through the layers and export an Elegoo `.goo` file. Copal has not been
> confirmed by a real print yet, so start with a small test part.

## What is Copal?

Copal is a slicer for MSLA / LCD resin printers. It prepares 3D models for printing:
you place a model, add supports, and Copal turns it into a file your printer understands.

Good resin slicers today are closed, show ads, lock features behind a subscription,
or don't run on Linux at all. Copal wants to give everyone the full toolset for free,
on every machine, from a gaming PC to an old laptop.

*Copal* is young natural resin, still on its way to becoming amber.
The logo is a crystal of it.

<p align="center">
  <img src="assets/screenshots/copal-dark.png" alt="Copal: a model with move handles on the build plate">
</p>

<table>
  <tr>
    <td><img src="assets/screenshots/copal-layers.png" alt="Layer preview in the Export step"></td>
    <td><img src="assets/screenshots/copal-light.png" alt="Default light theme with the Resin settings tab"></td>
  </tr>
  <tr>
    <td align="center">Layer preview</td>
    <td align="center">Light mode, resin settings</td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/copal-art.png" alt="Art theme, Prepare step with support settings"></td>
    <td><img src="assets/screenshots/copal-artlight.png" alt="Art theme in light mode with rotate handles"></td>
  </tr>
  <tr>
    <td align="center">Art theme</td>
    <td align="center">Art theme, light</td>
  </tr>
</table>

## Three ways to use it

| | Edition | For whom |
|---|---|---|
| 🟠 | **Copal** | The full app. Modern interface, a big 3D viewport, Blender-style model editing. |
| 🟡 | **Copal Lite** | The same features in a simple, fast interface. Made for weak laptops with integrated graphics. |
| ⚫ | **Copal CLI** | Everything from the terminal. Scripts, batch slicing, servers, no graphics needed. |

All three share one engine, so a project made in one opens in the others.

## Features

**Works now (0.4)**
- **Prepare for printing** in one click: orientation, hollow, drain holes, supports, and a check
- Auto orientation with four goals: balanced, smallest layers, fewest overhangs, lowest print
- Auto supports tied into a lattice of braces, standing on pads joined by bars; supports placed
  by hand join the ones already there; every support can be selected, resized and deleted
- Island check, also inside hollows and around drain holes
- Hollowing with a wall thickness you choose; drain holes placed for you or by click, with a
  check that they really open the hollow
- Import STL, OBJ and 3MF — button, drag and drop, or terminal
- Move, rotate and scale with handles (size adjustable), or drag a model over the plate with the mouse
- Mirror, duplicate, drop to plate, arrange all, exact size in millimetres, snapping with Ctrl
- Overhang view: faces that need supports turn lilac
- Fast multithreaded slicing with anti-aliasing to Elegoo `.goo` (16K screens are fine)
- Bottom and transition layers, two-stage lift and retract, waits
- Layer-by-layer preview, print time and resin estimate
- Print history: every export with a picture, settings, rating, notes and a copy of the project
- Your own presets for exposure, motion, supports, hollowing and layout; save your own resin
- Your own printers and resins as small text files
- Interface in English and Russian (Settings → Look → Language); the console and the command line
  stay English
- Everything also from the terminal: `copal-cli` and an interactive shell, with a `render`
  command that saves a picture of the plate

**Coming next**
- 0.5: exact size and fit, mesh repair, cut / split / merge, booleans, measuring
- Then: `.ctb` and a community presets section on GitHub, the calibration wizard, more printer
  formats, sending to the printer over Wi-Fi

## Platforms

| | Copal | Copal Lite | CLI |
|---|:---:|:---:|:---:|
| Windows (installer, portable) | ✅ | ✅ | ✅ |
| Linux AppImage | ✅ | ✅ | ✅ |
| Debian / Ubuntu (`.deb`) | ✅ | ✅ | ✅ |
| Fedora / openSUSE (`.rpm`) | ✅ | ✅ | ✅ |
| Arch Linux (AUR) | ✅ | ✅ | ✅ |
| Flatpak | ✅ | ✅ | — |

Packages for every release are built automatically. AUR, Flathub and an apt repository are planned.

## Roadmap

The full plan lives in [`docs/ROADMAP.md`](docs/ROADMAP.md).
The tech design is in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
The feature checklist is in [`docs/FEATURES.md`](docs/FEATURES.md).
The user guide lives in the [wiki](https://github.com/hakiguru/Copal/wiki).

- [x] **0.0** Foundation: command system with undo/redo, project files, CLI, preview apps
- [x] **0.1** It slices: import, 3D view with handles, settings and presets, `.goo` export, print history
- [x] **0.2** Supports with braces and a raft, hollowing, drain holes, islands, your own resins
- [x] **0.3** One-click prepare, auto orientation, supports as a lattice, checked drain holes,
      hotkeys, your own printers
- [x] **0.4** Orientation on all axes, supports only where they are needed, bases under the
      supports, layer slider, print cost, keys you can change
- [ ] **0.5** The model: exact size, mesh repair, cut / split / merge, booleans, measuring
- [ ] **0.6** `.ctb`, community presets on GitHub
- [ ] **0.7** Calibration wizard, problems found before the print, faces kept clean of supports
- [ ] **0.8** More printer formats, sending to the printer over Wi-Fi
- [ ] **0.9** Speed, reliability, packages, guide in two languages
- [ ] **1.0** Stable release

## Themes

- **Default** — calm dark or light colors with simple orange outlines. Easy on the eyes for long sessions.
- **Art** — warm amber colors, crystal borders and glints, in the style of the logo.

Both come in dark and light.

Switch in **Settings** (Ctrl+,), in the console with `settings theme=art`, or from the terminal with
`copal-cli settings theme=art mode=light`.

## Calibrate your own resin

Resin settings change with the color, the batch and even the room temperature.
Copal includes a calibration wizard: print one small test, pick the best chip, and save
settings made for **your** bottle. Copal ships without resin settings: the ones you save are
the only ones.

## Install

Download from [Releases](https://github.com/hakiguru/Copal/releases/latest):

| System | File | How |
|---|---|---|
| **Windows** | `Copal-Setup-<version>.exe` | Run the installer. Or take `Copal-<version>-portable.exe` and just run it. |
| **Ubuntu / Debian / Mint** | `copal_<version>_amd64.deb` | `sudo apt install ./copal_<version>_amd64.deb` |
| **Fedora / openSUSE** | `copal-<version>-1.x86_64.rpm` | `sudo dnf install ./copal-<version>-1.x86_64.rpm` |
| **Arch / Manjaro** | `copal-bin.PKGBUILD` | Save it as `PKGBUILD` in an empty folder, run `makepkg -si` |
| **Any Linux** | `Copal-<version>-x86_64.AppImage` | `chmod +x` it and run |
| **Flatpak** | `copal-<version>.flatpak` | `flatpak install --user copal-<version>.flatpak` |

Files with **lite** in the name contain only Copal Lite and the terminal tool, for weak computers.
The full packages include Copal Lite too. Coming later: an apt repository, Flathub and the AUR,
so updates arrive with your system.

**Or build it yourself** (needs [Rust](https://rustup.rs)):

```sh
git clone https://github.com/hakiguru/Copal
cd Copal
cargo run --release -p copal        # full app
cargo run --release -p copal-lite   # Lite
cargo run --release -p copal-cli -- --help
```

**Try the terminal tool:**

```sh
copal-cli presets add printer "Printer 1" brand=Acme resolution=11520,5120 \
  size=218.88,122.88 height=200 format=goo mirror_y=true   # your printer, once
copal-cli new part.copal --printer my/printer-1
copal-cli import part.copal model.stl
copal-cli run part.copal object.rotate id=1 x=30
copal-cli export part.copal -o part.goo   # slice; also saved to the print history
copal-cli history                         # every export, rate them: history rate <id> 5 good
copal-cli shell part.copal                # interactive, `help` lists everything
copal part.copal                          # open it in the app
```

**Check a printer file.** `tools/goocheck` is a small Go program that reads a `.goo` file on its
own, without the Rust code that wrote it. It checks the structure, the exposures and the resin
volume, and with `-islands` that no part of a layer prints in mid-air:

```sh
go run ./tools/goocheck -islands part.goo
```

## Contributing

Ideas, bug reports and printer tests are very welcome. Open an issue.
If you own a resin printer, your printer file and one test print help everyone.

## License

Copal is released under the [MIT License](LICENSE). Use it, change it, sell it, ship it —
anything you like, just keep the copyright notice.

---

<details>
<summary><b>🇷🇺 На русском</b></summary>

**Copal** — бесплатный слайсер с открытым кодом для фотополимерных (MSLA/LCD) 3D-принтеров.
Полный набор функций, без рекламы, без платных подписок и без аккаунтов.

- **Copal** — полная версия: современный интерфейс и редактирование моделей в стиле Blender.
- **Copal Lite** — те же функции в простом и быстром интерфейсе для слабых ноутбуков со встроенной графикой.
- **Copal CLI** — всё то же самое из терминала, без графики.

Сборки для Windows и Linux: AppImage, deb, rpm, AUR, Flatpak.

С версии 0.1 Copal нарезает модели в `.goo` для Elegoo: импорт STL / OBJ / 3MF, гизмо для
перемещения, поворота и масштаба (размер гизмо настраивается), перетаскивание модели по столу,
настройки смолы и печати с сохранением своих пресетов, предпросмотр слоёв и история печати с копией
проекта. В 0.2 появились поддержки, опустошение и дренажные отверстия. В 0.3 модель готовится к
печати одной кнопкой: автоориентация, полость с отверстиями, поддержки, связанные в решётку, и
проверка результата. В 0.4 автоориентация ставит модель на угол, поддержки ставятся только там,
где без них не обойтись, а под ними лежит сетка из площадок. Принтеры и смолы в программу не
входят: их добавляют своими файлами.
Интерфейс программы на русском и английском: язык выбирается в настройках (Настройки →
Оформление → Язык). Консоль и командная строка остаются английскими.
План — в [`docs/ROADMAP.md`](docs/ROADMAP.md).

</details>
