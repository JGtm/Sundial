"""Ecrit les deux menus (anglais, francais) et verifie qu'ils sont valides : python menu/make.py"""
from pathlib import Path
from xml.etree import ElementTree
from xml.sax.saxutils import quoteattr

# How many times slower; under 1, faster.
SPEEDS = ["0.1", "0.25", "0.5", "1", "1.5", "2", "3", "4", "6", "10", "20"]
PERIODS = ["0", "1", "2"]
SUNSETS = ["1", "1.5", "2", "3", "4"]
HOURS = ["-1", *map(str, range(19)), "18.5", *map(str, range(19, 24))]
TEXTS = {
    "en": {
        "paste": "  <!-- Paste this in NativeSettings.xml, just above </native-settings>. -->",
        "off": "Off", "on": "On", "comma": False,
        "normal": "Normal", "slower": "slower", "faster": "faster", "hour": "{:02d}:{:02d}",
        "periods": ["Day and night", "Day only", "Night only"],
        "sundial_ralenti": ("Time speed", "2x slower: a day lasts twice as long. Choose when just below."),
        "sundial_periode": ("Speed applies", "Day: 06:00 to 21:00, sunset included. Night: 21:00 to 06:00."),
        "sundial_coucher": ("Longer sunsets", "Slows time down further from 18:00 to 21:00. Multiplies with \"Time speed\"."),
        "sundial_heure": ("Set the time", "Jumps to this hour once, a few seconds after you choose, then time goes on. Goes back to Off by itself."),
        "sundial_pause": ("Stop time", "Freezes the game's clock. Overrides the speeds above."),
    },
    "fr": {
        "paste": "  <!-- A coller dans NativeSettings.xml, juste au-dessus de </native-settings>. -->",
        "off": "Non", "on": "Oui", "comma": True,
        "normal": "Normale", "slower": "plus lent", "faster": "plus vite", "hour": "{:d} h {:02d}",
        "periods": ["Jour et nuit", "Jour seulement", "Nuit seulement"],
        "sundial_ralenti": ("Vitesse du temps", "2x plus lent : une journée dure deux fois plus longtemps. La période se choisit juste en dessous."),
        "sundial_periode": ("Période concernée", "Jour : de 6 h à 21 h, coucher de soleil compris. Nuit : de 21 h à 6 h."),
        "sundial_coucher": ("Allonger le coucher de soleil", "Ralentit encore le temps de 18 h à 21 h. Se multiplie avec « Vitesse du temps »."),
        "sundial_heure": ("Régler l'heure", "Passe à cette heure une seule fois, quelques secondes après le choix, puis le temps continue. Revient ensuite sur Non."),
        "sundial_pause": ("Arrêter le temps", "Fige l'heure du jeu. Passe avant les vitesses du dessus."),
    },
}


def row(t, key, kind, default, choices):
    label, help_ = t[key]
    lines = [f"      <row label={quoteattr(label)} help={quoteattr(help_)}",
             f'           mode="restart" file="settings" key="{key}" kind="{kind}" default="{default}">']
    lines += [f'        <choice value="{v}" label="{l}" />' for v, l in choices]
    return lines + ["      </row>"]


def times(t, number):
    text = f"{number:g}"
    return (text.replace(".", ",") if t["comma"] else text) + "x"


def sunsets(t):
    return [(v, t["off"] if v == "1" else times(t, float(v))) for v in SUNSETS]


def speed(t, value):
    if value == 1:
        return t["normal"]
    return f"{times(t, value)} {t['slower']}" if value > 1 else f"{times(t, 1 / value)} {t['faster']}"


def hour(t, value):
    return t["off"] if value < 0 else t["hour"].format(int(value), round(value % 1 * 60))


for lang, t in TEXTS.items():
    lines = [t["paste"], '  <tab type="custom" label="Sundial">', '    <section label="Sundial">']
    lines += row(t, "sundial_ralenti", "slider", "1", [(v, speed(t, float(v))) for v in SPEEDS])
    lines += row(t, "sundial_periode", "slider", "0", list(zip(PERIODS, t["periods"])))
    lines += row(t, "sundial_coucher", "slider", "3", sunsets(t))
    lines += row(t, "sundial_heure", "slider", "-1", [(v, hour(t, float(v))) for v in HOURS])
    lines += row(t, "sundial_pause", "toggle", "0", [("0", t["off"]), ("1", t["on"])])
    text = "\n".join(lines + ["    </section>", "  </tab>", ""])
    ElementTree.fromstring(f"<x>{text}</x>")
    Path(__file__).with_name(f"NativeSettings-sundial.{lang}.xml").write_text(text, encoding="utf-8", newline="\n")
