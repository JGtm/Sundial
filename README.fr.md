# Sundial

Des couchers de soleil plus longs et des journées plus lentes dans GTA VI (mode histoire).

*[English version](README.md)*

![Lucia sur une plage au coucher du soleil, avec le titre Sundial : des couchers de soleil trois fois plus longs](docs/poster.png)

Une fois installé, **le coucher de soleil dure trois fois plus longtemps**, et rien d'autre ne change.

Avec Native Settings, Sundial a son onglet dans les paramètres du jeu :

| Réglage | Choix | Effet |
|---|---|---|
| Allonger le coucher de soleil | Non, 1,5x à 4x (3x au départ) | Ralentit le temps de 18 h à 21 h |
| Vitesse du temps | Normale, 1,5x à 20x plus lent, 2x à 10x plus vite | À 2x plus lent, une journée dure deux fois plus longtemps |
| Période concernée | Jour et nuit, jour seulement, nuit seulement | Quand le réglage précédent s'applique. Jour : 6 h à 21 h |
| Régler l'heure | Non, ou une heure comme 18 h 30 | Passe à cette heure une fois, puis le temps continue. Le réglage revient seul sur Non |
| Arrêter le temps | Non, Oui | Fige l'heure du jeu |

Un changement s'applique en 2 secondes, sans relancer ; l'heure prend quelques secondes de plus. Les deux premiers se
multiplient : 3x et 1,5x plus lent donnent 4,5x.

## Bon à savoir

- Le jeu a son propre rythme : il change de vitesse en cours de partie, et la nuit passe plus vite que la soirée.
  Sundial ralentit ce rythme, il ne le remplace pas.
- Le mod reste actif en mission. Si une mission attend une heure précise, couper les ralentis. Ne pas régler l'heure pendant une mission.
- Tout ce qui se compte en heures de jeu prend plus de temps réel.
- L'heure peut reculer de quelques secondes de jeu quand la vitesse change.

## Installer

Il faut GTA VI 1.0.2.1 avec VODKA et [ViceHook](https://github.com/0x000NULL/vicehook) 0.9.0.

Télécharger le zip dans les [versions publiées](https://github.com/JGtm/Sundial/releases). Jeu fermé, copier son dossier
`mods` à côté de `vodka.exe`. Pour retirer le mod, supprimer `mods\Sundial.asi`.

### Réglages dans le menu du jeu (conseillé)

1. Installer Native Settings, édition VISE (il faut
   [VISE](https://github.com/letilav0/VISE)).
2. Ouvrir son `NativeSettings.xml` avec un éditeur de texte. Coller le contenu de `menu\NativeSettings-sundial.fr.xml` du zip
   juste au-dessus de la dernière ligne, `</native-settings>`, puis enregistrer.
3. Lancer le jeu et ouvrir Paramètres > Sundial.

Sans Native Settings, copier `menu\ReglagesMods.ini` du zip dans le dossier `mods` et le modifier là. Si ce fichier existe
déjà, y ajouter les lignes. Un choix fait dans le menu du jeu passe avant ce fichier. Le menu
n'affiche pas les valeurs de ce fichier : utiliser l'un ou l'autre.

En cas de problème, chercher `[Sundial]` dans `mods\ViceHook.log`. Pour compiler, voir le [README en anglais](README.md#build).

Licence MIT. Mod de fan, sans lien avec Rockstar Games ni Take-Two Interactive.
