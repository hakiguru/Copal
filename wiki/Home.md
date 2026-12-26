<p align="center">
  <img src="https://raw.githubusercontent.com/hakiguru/Copal/main/assets/wordmark.png" width="432" alt="Copal">
</p>

<p align="center">
  <b>The free and open-source slicer for resin 3D printers.</b><br>
  Full-featured. No ads. No paywalls. No accounts.
</p>

---

> [!NOTE]
> **Copal 0.1 slices!** Import STL / OBJ / 3MF, place models with handles or by dragging them over
> the plate, set up exposure and lift, look through the layers and export an Elegoo `.goo` file.
> Every export goes to the print history with a copy of the project. **0.2** adds auto and manual
> supports with braces and a raft, hollowing, drain holes, your own resins and panels that fold
> away. **0.3** prepares a model in one click: auto orientation, hollowing with drain holes that
> are checked, supports tied into a lattice. It also brings your own printers, tidy tool panels
> and hotkeys for almost everything. **0.4** tilts models on all axes when it orients them, leaves
> no support stubs on the model, adds a base on the plate (raft, pads or none), a layer slider,
> the weight and price of every print, and keys you can change. **0.4.1** closes the cut of the
> layer slider with the real cross-section of the layer, so a cut model shows what the printer
> prints. **0.4.2** counts the supports a pose would need before anything else, puts supports only
> where they are needed, lets you add a printer by typing its numbers, and ships nothing built in:
> printers and resins are your own files. **0.4.3** brings three levels of automatic supports
> (light, medium, heavy), the Erase tool, "Linked" selection, the Settings window, removal with
> one command, and only the outline of the base seen from below. **0.4.4** puts a checkbox in
> front of every step of the Prepare panel, with a loading sign while a step works and a green
> tick or a red cross when it is done, adds the sliders "Distance from model" and "Tip depth in
> the model", places drain holes from the shape of the hollow, shapes every support as one swept
> tube, makes export refuse what no printer could print, lets the printer and resin lists in
> the top bar offer to add one when you have none, and speaks Russian: the whole interface is in
> English and Russian (Settings → Look → Language).
> Pages for planned features say which version brings them.

## Welcome

Copal prepares 3D models for MSLA / LCD resin printers. You place a model, add supports,
slice it, and get a `.goo` file for your printer. Copal writes `.goo` today; `.ctb` and the other
formats are planned (see [[File formats|File-Formats]]). A file sliced by Copal printed correctly
on a real `.goo` printer (reported 2026-12-25), so that format is stable; every other one stays
experimental until a print of its own is reported.

This wiki is the user guide. It grows together with the app.

## Start here

| Page | What it covers |
|---|---|
| 📦 **[Installation](https://github.com/hakiguru/Copal/wiki/Installation)** | Get Copal for Windows or Linux |
| 🧭 **[Which edition?](https://github.com/hakiguru/Copal/wiki/Which-Edition)** | Copal, Copal Lite or the CLI — which one fits your computer |
| 🖨️ **[Your first print](https://github.com/hakiguru/Copal/wiki/First-Print)** | From an STL file to a finished print, step by step |
| 🎯 **[Calibration wizard](https://github.com/hakiguru/Copal/wiki/Calibration-Wizard)** | Find the right exposure for **your** resin bottle — planned for 0.7 |

## User guide

| Prepare | Supports & slicing | Reference |
|---|---|---|
| [Interface overview](https://github.com/hakiguru/Copal/wiki/Interface-Overview) | [Supports](https://github.com/hakiguru/Copal/wiki/Supports) | [Hotkeys](https://github.com/hakiguru/Copal/wiki/Hotkeys) |
| [Layout: place, rotate, scale](https://github.com/hakiguru/Copal/wiki/Layout) | [Hollowing and drain holes](https://github.com/hakiguru/Copal/wiki/Hollowing-and-Drain-Holes) | [Command line](https://github.com/hakiguru/Copal/wiki/Command-Line) |
| [Prepare: ready in one click](https://github.com/hakiguru/Copal/wiki/Prepare) | [Slice and export](https://github.com/hakiguru/Copal/wiki/Slice-and-Export) | [Project files](https://github.com/hakiguru/Copal/wiki/Project-Files) |
| [Auto orientation](https://github.com/hakiguru/Copal/wiki/Auto-Orientation) | | |
| [Editing models](https://github.com/hakiguru/Copal/wiki/Editing) | [Print history](https://github.com/hakiguru/Copal/wiki/Print-History) | [Resin presets](https://github.com/hakiguru/Copal/wiki/Resin-Presets) |

## Printers and resins

- [[Supported printers|Supported-Printers]] — which printers work and how well they are tested
- [[File formats|File-Formats]] — `.goo` today, `.ctb`, Photon Workshop formats and others planned
- [[Resin presets|Resin-Presets]] — your own resins and settings presets
- [[Add a printer or resin|Adding-Printers-and-Resins]] — add your own printer and resin files

## Help

- [[FAQ]]
- [[Troubleshooting]]
- [[Running Copal Lite without a desktop|Running-Without-Desktop]]

## For developers

- [[Building from source|Building-from-Source]]
- [[Architecture]]
- [[Contributing]]
- [[Release process|Release-Process]]
- [Roadmap](https://github.com/hakiguru/Copal/blob/main/docs/ROADMAP.md)

---

<details>
<summary><b>🇷🇺 На русском</b></summary>

**Copal** — бесплатный слайсер с открытым кодом для фотополимерных (MSLA/LCD) 3D-принтеров.
Без рекламы, без подписок и без аккаунтов. Работает на Windows и Linux, есть лёгкая версия
для слабых ноутбуков и полноценная работа через терминал.

С версии 0.1 Copal нарезает модели в файлы `.goo` для Elegoo: импорт STL / OBJ / 3MF, гизмо для
перемещения, поворота и масштаба, перетаскивание модели по столу, настройки смолы и печати,
предпросмотр слоёв и история печати с копией проекта. В 0.2 появились авто- и ручные поддержки с распорками и рафтом, опустошение, дренажные отверстия и свои пресеты смол.
В 0.3 модель готовится к печати одной кнопкой: автоориентация, опустошение с дренажными
отверстиями (с проверкой, что они открывают полость) и поддержки, связанные в решётку. Ручные
поддержки присоединяются к уже стоящим. Ещё появились свои шаблоны принтеров, аккуратные панели
инструментов и горячие клавиши почти на все действия (список по F1).
В 0.4 автоориентация наклоняет модель по всем осям (чемодан больше не ставится на торец),
поддержки не оставляют «пеньков» на модели, появилось основание под поддержками (рафт,
«площадки» или без него), ползунок слоёв, вес и стоимость печати после нарезки и
переназначаемые горячие клавиши.
В 0.4.1 срез ползунка слоёв закрывается настоящим сечением слоя: на срезе видно то, что
напечатает принтер.
Copal пишет только файлы `.goo`; `.ctb` и другие форматы запланированы.
Интерфейс программы уже на русском и английском: язык выбирается в настройках (Настройки →
Оформление → Язык: Авто, English, Русский). Консоль и командная строка остаются английскими.
Вики пока на английском; русские страницы появятся позже.

</details>
