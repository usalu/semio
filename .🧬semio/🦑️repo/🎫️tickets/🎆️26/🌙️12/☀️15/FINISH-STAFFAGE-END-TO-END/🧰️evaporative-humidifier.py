"""💧 Evaporative humidifier at 1:500, realistic: 1 mm by 1.2 mm on paper.

The casing as one light box, the wet tower (pad under its trough) as one stepped mass and the water slab on the floor.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️evaporative-humidifier.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

CASING = {"id": "casing", "bone": "casing", "role": "body", "filled": True, "tone": 0.9, "region": "casing", "material": "galvanised-steel", "z": 3}
WATER = {"id": "water", "bone": "water", "role": "body", "filled": True, "tone": 0.45, "region": "sump", "material": "water", "z": 3.2, "penMm": 0.18}
TOWER = {"id": "tower", "bone": "pad", "role": "body", "filled": True, "tone": 0.65, "material": "cellulose", "z": 3.3}

geometry = {
    "elevation": [
        {**CASING, "kind": "rect", "x": 0.0, "y": 0.0, "w": 0.5, "h": 0.6},
        {**WATER, "kind": "rect", "x": 0.02, "y": 0.01, "w": 0.44, "h": 0.04},
        {**TOWER, "regions": ["pad", "trough"], "kind": "poly", "closed": True, "points": [[-0.02, -0.01], [0.2, -0.01], [0.2, 0.4], [0.22, 0.4], [0.22, 0.46], [-0.02, 0.46]]},
    ],
    "front": [
        {**CASING, "kind": "rect", "x": -0.2, "y": 0.0, "w": 0.4, "h": 0.6},
        {**WATER, "kind": "rect", "x": -0.2, "y": 0.03, "w": 0.4, "h": 0.04},
        {**TOWER, "regions": ["pad", "trough"], "kind": "rect", "x": -0.2, "y": 0.07, "w": 0.4, "h": 0.47},
    ],
    "plan": [
        {**CASING, "kind": "rect", "x": -0.25, "y": -0.2, "w": 0.5, "h": 0.4},
        {**TOWER, "regions": ["trough", "pad"], "kind": "rect", "x": -0.12, "y": -0.2, "w": 0.24, "h": 0.4},
    ],
}
texts = kit.decisions(
    silhouette=("A 1 mm by 1.2 mm humidifier in the same sections as the finer scales: the light casing box, the wet tower of pad and trough as one stepped mass and the water slab on the floor. Front: water and tower fill the casing width. Plan: the tower as a band across the casing.",
                "Ein 1 mm mal 1,2 mm großer Befeuchter in denselben Schnitten wie die feineren Maßstäbe: der helle Gehäusekasten, der nasse Turm aus Matte und Rinne als eine gestufte Masse und die Wasserschicht am Boden. Vorderansicht: Wasser und Turm füllen die Gehäusebreite. Grundriss: der Turm als Band quer über das Gehäuse."),
    retained=("Casing, water slab and the wet tower.", "Gehäuse, Wasserschicht und der nasse Turm."),
    merged=("Base, shell and both end frames are one casing box; pad and trough one tower.", "Sockel, Mantel und beide Stirnrahmen sind ein Gehäusekasten; Matte und Rinne ein Turm."),
    omitted=("The bulkhead line, sheet thicknesses, the openings of the end frames, the drops and, in plan, the two water surfaces beside the tower.",
             "Die Schottlinie, Blechdicken, die Öffnungen der Stirnrahmen, die Tropfen und im Grundriss die zwei Wasserflächen neben dem Turm."),
    thinElements=("The 40 mm water slab is 0.08 mm on paper and carries its own 0.18 mm pen so that it prints.",
                  "Die 40 mm dicke Wasserschicht misst auf Papier 0,08 mm und trägt einen eigenen 0,18-mm-Stift, damit sie druckt."),
    hatching=("None.", "Keine."),
    styles=("The casing is nearly white, the tower a middle tone and the water the darkest; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Das Gehäuse ist fast weiß, der Turm ein mittlerer Ton und das Wasser der dunkelste; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Casing and sump keep their own masses; pad and trough share the tower.", "Gehäuse und Sumpf behalten ihre eigenen Massen; Matte und Rinne teilen sich den Turm."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🏗️machinery", "evaporative-humidifier", drawings, 0.0016, sys.argv)
