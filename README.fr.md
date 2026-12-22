# Sundial

Des couchers de soleil plus longs et des journées plus lentes dans GTA VI (mode histoire).

*[English version](README.md)*

| Réglage | Effet |
|---|---|
| Ralentir le temps | Le temps passe 1,5 à 20 fois plus lentement |
| Période ralentie | Jour et nuit, jour seulement (6 h à 21 h) ou nuit seulement |
| Allonger le coucher de soleil | Le temps passe encore 1,5 à 4 fois plus lentement, de 18 h à 21 h |
| Arrêter le temps | Fige l'heure du jeu |

Les deux ralentis se multiplient : 1,5x avec un coucher de soleil à 3x donne 4,5x entre 18 h et 21 h.
Pour allonger seulement les couchers de soleil, laisser le premier réglage sur Non.

## Bon à savoir

- Le jeu a son propre rythme : il change de vitesse en cours de partie, et la nuit passe plus vite que la soirée.
  Sundial ralentit ce rythme, il ne le remplace pas.
- Le mod reste actif en mission. Si une mission attend une heure précise, couper le ralenti.
- Tout ce qui se compte en heures de jeu prend plus de temps réel.
- L'heure peut reculer de quelques secondes de jeu quand la vitesse change.

## Installer

Il faut GTA VI 1.0.2.1 avec [ViceHook](https://github.com/0x000NULL/vicehook) 0.9.0. Jeu fermé :

1. Copier `Sundial.asi` dans le dossier `mods`.
2. Ajouter les lignes de `menu/ReglagesMods-sundial.ini` à `mods/ReglagesMods.ini`.
3. Pour le menu du jeu (Native Settings), ajouter `menu/NativeSettings-sundial.fr.xml` à l'onglet Mods de
   `mods/NativeSettings.xml`.

Retirer `Horloge.asi` s'il est là : Sundial le remplace. Le journal est dans `mods/ViceHook.log`, lignes `[Sundial]`.

## Compiler

Rust (`x86_64-pc-windows-msvc`) et les Build Tools C++ de Visual Studio.

```powershell
cargo test --release
cargo build --release
```

Copier `target\release\sundial.dll` sous le nom `Sundial.asi`. Pour vérifier le chargement avant l'essai en jeu :
`.\target\release\verif-chargement.exe .\target\release\sundial.dll`

Licence MIT.
