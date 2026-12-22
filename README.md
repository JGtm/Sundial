# Sundial

Longer sunsets and slower days for GTA VI (story mode).

*[Version française](README.fr.md)*

| Setting | Effect |
|---|---|
| Slow down time | Time passes 1.5 to 20 times slower |
| Slow down | Day and night, day only (06:00 to 21:00) or night only |
| Longer sunsets | Time passes 1.5 to 4 times slower still, from 18:00 to 21:00 |
| Stop time | Freezes the game's clock |

The two slowdowns multiply: 1.5x with 3x sunsets gives 4.5x between 18:00 and 21:00.
Leave the first one off to lengthen sunsets only.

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
