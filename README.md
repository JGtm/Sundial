# Sundial

**Make the best light in GTA VI last longer.** Sundial slows down the in-game clock: only at sunset, only by day, only at
night, or all the time. Story mode only.

*[Version française](README.fr.md)*

![One in-game day in real playing time: the sunset lasts three times longer at 3x, and the day or the night twice as long at 2x](docs/day.svg)

## What you can set

In the game, under Settings > Mods, with no restart needed:

| Setting | Choices | What it does |
|---|---|---|
| Slow down time | Off, 1.5x to 20x | At 2x, time passes half as fast |
| Slow down | Day and night, day only, night only | When the setting above applies. Day is 06:00 to 21:00 |
| Longer sunsets | Off, 1.5x to 4x | Slows time down from 18:00 to 21:00 |
| Stop time | Off, On | Freezes the clock at the current hour |

**Just want longer sunsets?** Leave "Slow down time" off and set "Longer sunsets" to 3x.
With both on, they multiply: 1.5x and 3x give 4.5x at sunset.

## Good to know

- The game has its own rhythm: it changes speed during play, and nights run faster than evenings. Sundial slows that
  rhythm down, it does not replace it.
- The mod stays active during missions. If a mission waits for a given hour, turn the slowdown off.
- Anything counted in game hours takes longer in real time.
- The hour may step back by a few game seconds when the speed changes.

## Install

Needs GTA VI 1.0.2.1 with [ViceHook](https://github.com/0x000NULL/vicehook) 0.9.0. With the game closed:

1. Copy `Sundial.asi` to the `mods` folder.
2. Add the lines of `menu/ReglagesMods-sundial.ini` to `mods/ReglagesMods.ini`.
3. For the in-game menu (Native Settings), add `menu/NativeSettings-sundial.en.xml` to the Mods tab of
   `mods/NativeSettings.xml`.

Remove `Horloge.asi` if you have it: Sundial replaces it. The log is in `mods/ViceHook.log`, on the `[Sundial]` lines.

## Build

Rust (`x86_64-pc-windows-msvc`) and the Visual Studio C++ Build Tools.

```powershell
cargo test --release
cargo build --release
```

Copy `target\release\sundial.dll` as `Sundial.asi`. To check that it loads before trying it in game:
`.\target\release\verif-chargement.exe .\target\release\sundial.dll`

MIT license.
