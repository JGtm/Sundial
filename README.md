# Sundial

**Make the best light in GTA VI last longer.** Sundial slows down the in-game clock: only at sunset, only by day, only at
night, or all the time. It can also speed it up, set the hour or stop it. Story mode only.

*[Version française](README.fr.md)*

![Lucia on a beach at sunset, with the title Sundial: sunsets that last three times longer](docs/poster.png)

![One in-game day in real playing time: the sunset lasts three times longer at 3x, and the day or the night twice as long at 2x](docs/day.svg)

## What it does

Install it and play: **sunsets last three times longer**, and nothing else changes.

With Native Settings, Sundial gets its own tab in the game's Settings:

![The Sundial settings in the game's menu: time speed, when it applies, longer sunsets, set the time, stop time](docs/menu.png)

| Setting | Choices | What it does |
|---|---|---|
| Longer sunsets | Off, 1.5x to 4x (3x by default) | Slows time down from 18:00 to 21:00 |
| Time speed | Normal, 1.5x to 20x slower, 2x to 10x faster | At 2x slower, a day lasts twice as long |
| Speed applies | Day and night, day only, night only | When the setting above applies. Day is 06:00 to 21:00 |
| Set the time | Off, or an hour such as 18:30 | Jumps to that hour once, then time goes on. The setting goes back to Off by itself |
| Stop time | Off, On | Freezes the clock at the current hour |

A change applies within 2 seconds, with no restart; the hour takes a few more. The first two multiply: 3x and 1.5x slower
give 4.5x at sunset.

## Good to know

- The game has its own rhythm: it changes speed during play, and nights run faster than evenings. Sundial slows that
  rhythm down, it does not replace it.
- The mod stays active during missions. If a mission waits for a given hour, turn the slowdowns off. Do not set the hour
  during a mission.
- Anything counted in game hours takes longer in real time.
- The hour may step back by a few game seconds when the speed changes.

## Install

Needs GTA VI 1.0.2.1 with VODKA and [ViceHook](https://github.com/0x000NULL/vicehook) 0.9.0.

Download the zip from the [releases](https://github.com/JGtm/Sundial/releases). With the game closed, copy its `mods` folder
next to `vodka.exe`. To remove the mod, delete `mods\Sundial.asi`.

### Settings in the game's menu (recommended)

1. Install Native Settings, the VISE edition (it needs
   [VISE](https://github.com/letilav0/VISE)).
2. Open its `NativeSettings.xml` with a text editor. Paste the content of `menu\NativeSettings-sundial.en.xml` from the zip
   just above the last line, `</native-settings>`, and save.
3. Start the game and open Settings > Sundial.

Without Native Settings, copy `menu\ReglagesMods.ini` from the zip to the `mods` folder and edit it there. If you already
have that file, add the lines to it. A choice made in the game's menu wins over this file. The menu
does not show the values of this file: use one or the other.

If something goes wrong, look for `[Sundial]` in `mods\ViceHook.log`. The log is in French.

## Build

Rust (`x86_64-pc-windows-msvc`) and the Visual Studio C++ Build Tools.

```powershell
cargo test --release
.\package.ps1
```

`package.ps1` builds the mod and makes the zip. `menu\make.py` writes the menu in both languages.

MIT license. Fan-made, not affiliated with Rockstar Games or Take-Two Interactive.
