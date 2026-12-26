# Calibration wizard

Resin settings depend on everything: printer, resin brand, **color**, batch, room temperature,
layer height, even the age of the screen. A database can only give a starting point.
So Copal treats calibration as a first-class feature, not a hidden tool.

## Idea

> Print one small test, look at it, answer a few questions — get settings that fit **your** bottle.

## Flow

1. **Choose a printer and a resin.** Copal fills a starting point from presets
   (or from the closest similar resin, marked as an estimate).
2. **Describe the bottle** (optional): color, batch number, opening date, room temperature.
3. **Print the exposure test.** One plate with several chips, each chip with a different
   exposure (for example 1.2 / 1.4 / 1.6 / 1.8 / 2.0 s). Takes ~15–30 minutes.
4. **Judge the result.** The wizard shows what to look at on each chip: fine pins, holes,
   positive/negative text, sharp edges. The user picks the best chip.
   Optional: take a photo with the phone — the app can help compare chips.
5. **Optional XY test.** Print a gauge, measure with calipers, enter the numbers → Copal computes
   XY compensation and hole compensation.
6. **Save as "my resin".** A personal preset like
   `Acme Tough Grey · batch 2501 · 22 °C`, with the test date.

## Extras

- **Bottom exposure test** for plate adhesion (separate small test).
- **Re-check reminder:** when a new bottle or batch is used, suggest a quick re-test.
- **Share results** (opt-in): export a preset file to send as a GitHub issue / PR, so the
  shared collection of printer and resin files grows from real prints.
- **Temperature note:** save room temperature with each test. Later we can suggest corrections
  when it gets colder or warmer (research item).

## What the user needs

- The printer and the resin.
- Good light and a phone camera (for optional photos).
- Digital calipers (only for the XY test).

## Milestones

- 0.6: the community presets section on GitHub opens; a saved resin can be shared as a file.
- 0.7: exposure test generator + bottom exposure test + pick the best chip + save personal preset
  (both apps and the CLI); XY gauge and XY compensation; temperature note with every saved resin.
