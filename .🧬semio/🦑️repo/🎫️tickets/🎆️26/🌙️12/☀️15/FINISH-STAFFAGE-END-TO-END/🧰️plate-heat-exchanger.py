"""♨️ Plate heat exchanger at 1:500, realistic: 1.24 mm by 1.24 mm on paper.

The casing on its two rails in one outline, the plate core as the rhombus from floor to lid, the four spigots and the bypass flap.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️plate-heat-exchanger.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

STEEL = {"role": "body", "filled": True, "material": "galvanised-steel"}
CASING = {"id": "casing", "bone": "frame", **STEEL, "tone": 0.35, "region": "frame", "z": 3.3}
CORE = {"id": "core", "bone": "plates", "role": "body", "filled": True, "tone": 0.7, "region": "plates", "material": "aluminium-plate", "z": 3.4}
SPIGOT = {"bone": "ports", **STEEL, "tone": 0.42, "region": "ports", "z": 3.2}
FLAP = {"id": "flap", "bone": "damper", **STEEL, "tone": 0.3, "region": "damper", "z": 3.6, "penMm": 0.18}

geometry = {
    "elevation": [
        {"id": "spigot-upper-left", **SPIGOT, "kind": "rect", "x": 0.0, "y": 0.055, "w": 0.06, "h": 0.2},
        {"id": "spigot-lower-left", **SPIGOT, "kind": "rect", "x": 0.0, "y": -0.255, "w": 0.06, "h": 0.2},
        {"id": "spigot-upper-right", **SPIGOT, "kind": "rect", "x": 0.56, "y": 0.055, "w": 0.06, "h": 0.2},
        {"id": "spigot-lower-right", **SPIGOT, "kind": "rect", "x": 0.56, "y": -0.255, "w": 0.06, "h": 0.2},
        {**CASING, "kind": "poly", "closed": True, "points": [[0.04, 0.0], [0.08, 0.0], [0.08, 0.03], [0.42, 0.03], [0.42, 0.0], [0.46, 0.0], [0.46, 0.03], [0.5, 0.03], [0.5, 0.6], [0.0, 0.6], [0.0, 0.03], [0.04, 0.03]]},
        {**CORE, "kind": "poly", "closed": True, "points": [[0.225, -0.256], [0.446, 0.0], [0.225, 0.256], [0.004, 0.0]]},
        {**FLAP, "kind": "rect", "x": -0.01, "y": -0.01, "w": 0.41, "h": 0.02},
    ],
    "front": [
        {**CASING, "kind": "rect", "x": -0.25, "y": 0.0, "w": 0.5, "h": 0.6},
        {**CORE, "kind": "rect", "x": -0.22, "y": 0.059, "w": 0.44, "h": 0.512},
        {**FLAP, "kind": "rect", "x": -0.2, "y": 0.6, "w": 0.4, "h": 0.02},
    ],
    "plan": [
        {"id": "spigot-left", **SPIGOT, "kind": "rect", "x": -0.31, "y": -0.1, "w": 0.06, "h": 0.2},
        {"id": "spigot-right", **SPIGOT, "kind": "rect", "x": 0.25, "y": -0.1, "w": 0.06, "h": 0.2},
        {**CASING, "kind": "rect", "x": -0.25, "y": -0.25, "w": 0.5, "h": 0.5},
        {**FLAP, "kind": "rect", "x": -0.21, "y": -0.2, "w": 0.41, "h": 0.4},
    ],
}
texts = kit.decisions(
    silhouette=("A 1.24 mm by 1.24 mm exchanger: the casing on its two rails in one outline, the core as a rhombus from floor to lid, two spigots on each side and the flap as a bar on the lid. Front: the casing with the core as a plain block and the flap. Plan: the lid under the flap with one spigot on each side.",
                "Ein 1,24 mm mal 1,24 mm großer Übertrager: das Gehäuse auf seinen zwei Schienen in einem Umriss, der Kern als Raute vom Boden bis zum Deckel, je zwei Stutzen an beiden Seiten und die Klappe als Balken auf dem Deckel. Vorderansicht: das Gehäuse mit dem Kern als schlichtem Block und der Klappe. Grundriss: der Deckel unter der Klappe mit je einem Stutzen an beiden Seiten."),
    retained=("Casing with rails, plate core, the four spigots and the bypass flap.", "Gehäuse mit Schienen, Plattenkern, die vier Stutzen und die Bypassklappe."),
    merged=("Floor, lid, end walls, back, cover and both base rails are one casing outline; the plates are one core.",
            "Boden, Deckel, Stirnwände, Rückwand, Abdeckung und beide Sockelschienen sind ein Gehäuseumriss; die Platten sind ein Kern."),
    omitted=("Sheet thicknesses, folds, the bypass opening in the lid, the single plates and their channels.",
             "Blechdicken, Falze, die Bypassöffnung im Deckel, die einzelnen Platten und ihre Kanäle."),
    thinElements=("The 20 mm flap is 0.04 mm on paper and carries its own 0.18 mm pen so that it prints; the 40 mm rails are part of the casing outline.",
                  "Die 20 mm dicke Klappe misst auf Papier 0,04 mm und trägt einen eigenen 0,18-mm-Stift, damit sie druckt; die 40 mm breiten Schienen sind Teil des Gehäuseumrisses."),
    hatching=("None.", "Keine."),
    styles=("The core is the light mass in the darker casing, spigots a middle tone, the flap the darkest; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Der Kern ist die helle Masse im dunkleren Gehäuse, die Stutzen ein mittlerer Ton, die Klappe der dunkelste; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Each of the four regions keeps its own mass: frame the casing, plates the core, ports the spigots, damper the flap.",
              "Jede der vier Regionen behält ihre eigene Masse: Rahmen das Gehäuse, Platten der Kern, Anschlüsse die Stutzen, Klappe die Klappe."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🏗️machinery", "plate-heat-exchanger", drawings, 0.0007, sys.argv, new_z={"insulated-case": 1.1})
