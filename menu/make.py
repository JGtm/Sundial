"""Ecrit les deux menus (anglais, francais) et verifie qu'ils sont valides : python menu/make.py"""
from pathlib import Path
from xml.etree import ElementTree
from xml.sax.saxutils import quoteattr

SPEEDS = ["1", "1.5", "2", "3", "4", "6", "10", "20"]
PERIODS = ["0", "1", "2"]
SUNSETS = ["1", "1.5", "2", "3", "4"]
TEXTS = {
    "en": {
        "paste": "  <!-- Paste this in NativeSettings.xml, just above </native-settings>. -->",
        "off": "Off", "on": "On", "comma": False,
        "periods": ["Day and night", "Day only", "Night only"],
        "sundial_ralenti": ("Slow down time", "At 2x, time passes half as fast. Choose when just below."),
        "sundial_periode": ("Slow down", "Day: 06:00 to 21:00, sunset included. Night: 21:00 to 06:00."),
        "sundial_coucher": ("Longer sunsets", "Slows time down further from 18:00 to 21:00. Multiplies with \"Slow down time\"."),
        "sundial_pause": ("Stop time", "Freezes the game's clock. Overrides the settings above."),
    },
    "fr": {
        "paste": "  <!-- A coller dans NativeSettings.xml, juste au-dessus de </native-settings>. -->",
        "off": "Non", "on": "Oui", "comma": True,
        "periods": ["Jour et nuit", "Jour seulement", "Nuit seulement"],
        "sundial_ralenti": ("Ralentir le temps", "À 2x, le temps passe deux fois moins vite. La période se choisit juste en dessous."),
        "sundial_periode": ("Période ralentie", "Jour : de 6 h à 21 h, coucher de soleil compris. Nuit : de 21 h à 6 h."),
        "sundial_coucher": ("Allonger le coucher de soleil", "Ralentit encore le temps de 18 h à 21 h. Se multiplie avec « Ralentir le temps »."),
        "sundial_pause": ("Arrêter le temps", "Fige l'heure du jeu. Passe avant les réglages du dessus."),
    },
}


def row(t, key, kind, default, choices):
    label, help_ = t[key]
    lines = [f"      <row label={quoteattr(label)} help={quoteattr(help_)}",
             f'           mode="restart" file="settings" key="{key}" kind="{kind}" default="{default}">']
    lines += [f'        <choice value="{v}" label="{l}" />' for v, l in choices]
    return lines + ["      </row>"]


def speeds(t, values):
    return [(v, t["off"] if v == "1" else (v.replace(".", ",") if t["comma"] else v) + "x") for v in values]


for lang, t in TEXTS.items():
    lines = [t["paste"], '  <tab type="custom" label="Sundial">', '    <section label="Sundial">']
    lines += row(t, "sundial_ralenti", "slider", "1", speeds(t, SPEEDS))
    lines += row(t, "sundial_periode", "slider", "0", list(zip(PERIODS, t["periods"])))
    lines += row(t, "sundial_coucher", "slider", "3", speeds(t, SUNSETS))
    lines += row(t, "sundial_pause", "toggle", "0", [("0", t["off"]), ("1", t["on"])])
    text = "\n".join(lines + ["    </section>", "  </tab>", ""])
    ElementTree.fromstring(f"<x>{text}</x>")
    Path(__file__).with_name(f"NativeSettings-sundial.{lang}.xml").write_text(text, encoding="utf-8", newline="\n")
