"""🌬️ Chimney extractor hood at 1:500, realistic: the canopy pyramid over its rim and the chimney as one shaft, 1 mm by 1.83 mm. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

CANOPY = {"id": "canopy", "bone": "canopy", "role": "body", "filled": True, "tone": 0.55, "regions": ["canopy", "filter", "lamps"], "material": "stainless-steel"}
SHAFT = {"id": "chimney", "bone": "chimney", "role": "body", "filled": True, "tone": 0.62, "region": "chimney", "material": "stainless-steel"}
RIM = {"id": "rim", "bone": "canopy", "role": "body", "filled": True, "tone": 0.48, "region": "canopy", "material": "stainless-steel"}
geometry = {
    "elevation": [
        # the rolled rim, 45 mm high, carries the pyramid
        {**RIM, "z": 3.1, "kind": "rect", "x": 0.0, "y": 0.0, "w": 0.5, "h": 0.045},
        {**CANOPY, "z": 3, "kind": "poly", "points": [[0.0, 0.045], [0.5, 0.045], [0.2, 0.246], [0.0, 0.246]], "closed": True},
        # both telescoping sleeves as one shaft of 0.669 m, in the frame of the lower sleeve
        {**SHAFT, "z": 3.4, "kind": "rect", "x": 0.0, "y": 0.0, "w": 0.19, "h": 0.669},
    ],
    "front": [
        {**RIM, "z": 3.1, "kind": "rect", "x": -0.45, "y": 0.0, "w": 0.9, "h": 0.045},
        {**CANOPY, "z": 3, "kind": "poly", "points": [[-0.45, 0.045], [0.45, 0.045], [0.13, 0.246], [-0.13, 0.246]], "closed": True},
        {**SHAFT, "z": 3.4, "kind": "rect", "x": -0.125, "y": 0.246, "w": 0.25, "h": 0.669},
    ],
    "plan": [
        {**CANOPY, "z": 3, "kind": "rect", "x": 0.0, "y": -0.45, "w": 0.5, "h": 0.9},
        {**SHAFT, "z": 3.4, "kind": "rect", "x": 0.0, "y": -0.125, "w": 0.19, "h": 0.25},
    ],
}
texts = b.decisions(
    silhouette=("Side: the canopy wedge 1 mm deep rising from its 45 mm rim to the wall, with the chimney shaft 0.38 mm wide up to 1.83 mm. Front: the canopy trapezium 1.8 mm wide under the shaft of 0.5 mm. Plan: the canopy rectangle of 1 mm by 1.8 mm with the shaft at the wall.", "Seite: der Haubenkeil 1 mm tief, der von seinem 45-mm-Rand zur Wand steigt, mit dem Kaminschacht von 0,38 mm Breite bis auf 1,83 mm. Vorderansicht: das Haubentrapez 1,8 mm breit unter dem Schacht von 0,5 mm. Draufsicht: das Haubenrechteck von 1 mm mal 1,8 mm mit dem Schacht an der Wand."),
    retained=("Canopy 0.5 m by 0.9 m by 0.246 m with its rim, chimney 0.19 m by 0.25 m, overall height 0.915 m.", "Haube 0,5 m mal 0,9 m mal 0,246 m mit ihrem Rand, Kamin 0,19 m mal 0,25 m, Gesamthöhe 0,915 m."),
    merged=("Lower and upper chimney sleeve are one shaft on the lower sleeve; the pyramid carries filter and lamps.", "Unteres und oberes Kaminrohr sind ein Schacht am unteren Rohr; die Pyramide trägt Filter und Leuchten."),
    omitted=("The sleeve joint, hip lines of the pyramid, filter, lamps, switches, blower wheel and dampers.", "Die Rohrfuge, Gratlinien der Pyramide, Filter, Leuchten, Schalter, Lüfterrad und Klappen."),
    thinElements=("The rolled rim is 45 mm high (0.09 mm) and drawn as its own band under the pyramid in both elevations.", "Der gerollte Rand ist 45 mm hoch (0,09 mm) und in beiden Ansichten als eigenes Band unter der Pyramide gezeichnet."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm; canopy mid grey, rim a tone darker, shaft a little lighter.", "Körperstift 0,13 mm; Haube mittelgrau, Rand einen Ton dunkler, Schacht etwas heller."),
    overlays=("The canopy carries canopy, filter and lamps (labelled merged); the shaft is the chimney.", "Die Haube trägt Haube, Filter und Leuchten (als zusammengefasst gekennzeichnet); der Schacht ist der Kamin."),
)
b.put_realistic("🔌️appliances", "kitchen-extractor-hood", 500, b.authored_500(geometry, texts))
