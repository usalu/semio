"""🫖 Electric kettle at 1:500, realistic: a 0.46 mm jug with its beak, the C handle and the lid cap. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

STEEL = {"role": "body", "filled": True, "material": "stainless"}
BLACK = {"role": "body", "filled": True, "material": "pp-plastic"}
# The lid cap, drawn in the frame of its hinge bone (rest: turned 180 degrees): flange radius 66 mm, dome down to 20 mm radius 14 mm higher.
LID = {"id": "lid", "bone": "lid", **STEEL, "z": 3.6, "tone": 0.45, "region": "lid", "penMm": 0.2, "kind": "poly", "points": [[0.066, 0.004], [0.132, 0.004], [0.086, -0.0102], [0.066, -0.0102]], "closed": True, "solid": {"kind": "revolved", "axisBone": "lid", "axis": "v", "axisX": -0.066, "axisZ": 0, "mirror": True}}

# The power base is its own 30 mm disc (bone base); the grip is drawn 30 mm deep as the handle tube is, its two short arms run into the jug outline.
BASE = {"id": "base", "bone": "base", **BLACK, "tone": 0.2, "region": "plate", "penMm": 0.2}
geometry = {
    "elevation": [
        BASE | {"z": 3.3, "kind": "rect", "x": -0.09, "y": 0.0, "w": 0.18, "h": 0.03},
        # cone, pressed beak and the two handle arms as one outline, in the frame of the jug (30 mm above the worktop)
        {"id": "jug", "bone": "body", **STEEL, "z": 3.4, "tone": 0.4, "regions": ["shell", "water"], "kind": "poly", "points": [[0.075, 0.0], [0.0741, 0.027], [0.093, 0.027], [0.093, 0.057], [0.073, 0.057], [0.07, 0.145], [0.093, 0.145], [0.093, 0.175], [-0.03, 0.175], [-0.074, 0.2], [-0.108, 0.137], [-0.072, 0.11], [-0.075, 0.0]], "closed": True},
        {"id": "handle", "bone": "handle", **BLACK, "z": 3.5, "tone": 0.2, "region": "handle", "penMm": 0.2, "kind": "poly", "points": [[0.021, 0.085], [0.038, 0.083], [0.051, 0.068], [0.051, -0.043], [0.038, -0.06], [0.021, -0.063]], "closed": True},
        LID,
    ],
    "front": [
        BASE | {"z": 3.3, "kind": "rect", "x": -0.09, "y": 0.0, "w": 0.18, "h": 0.03},
        # the beak stands 25 mm above the rim behind the lid
        {"id": "jug", "bone": "body", **STEEL, "z": 3.4, "tone": 0.4, "regions": ["shell", "water"], "kind": "poly", "points": [[0.075, 0.03], [0.069, 0.205], [0.03, 0.205], [0.012, 0.23], [-0.012, 0.23], [-0.03, 0.205], [-0.069, 0.205], [-0.075, 0.03]], "closed": True},
        LID,
        {"id": "handle", "bone": "handle", **BLACK, "z": 3.7, "tone": 0.2, "region": "handle", "kind": "rect", "x": -0.02, "y": 0.057, "w": 0.04, "h": 0.148},
    ],
    "plan": [
        BASE | {"z": 1, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.09, "ry": 0.09},
        {"id": "jug", "bone": "body", **STEEL, "z": 2, "tone": 0.4, "regions": ["shell", "water"], "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.075, "ry": 0.075},
        {"id": "spout", "bone": "body", **STEEL, "z": 2.5, "tone": 0.4, "region": "shell", "kind": "poly", "points": [[-0.052, -0.0375], [-0.11, -0.03], [-0.11, 0.03], [-0.052, 0.0375]], "closed": True},
        {"id": "handle", "bone": "handle", **BLACK, "z": 2.6, "tone": 0.2, "region": "handle", "kind": "rect", "x": 0.068, "y": -0.02, "w": 0.055, "h": 0.04},
        LID,
    ],
}
texts = b.decisions(
    silhouette=("A jug 0.46 mm wide and 0.46 mm tall: the dark base disc, the cone with the beak and the two handle arms in one outline, the dark grip bar behind it and the lid cap on top. Front: base, cone with the beak tip above the rim, lid and the handle bar before them. Plan: the base disc, the jug disc with the beak wedge, the handle block and the lid disc.", "Ein Krug von 0,46 mm Breite und 0,46 mm Höhe: die dunkle Sockelscheibe, der Kegel mit der Schnaupe und den zwei Griffarmen in einem Umriss, dahinter der dunkle Griffbalken, obenauf die Deckelkappe. Vorderansicht: Sockel, Kegel mit der Schnaupenspitze über dem Rand, Deckel und der Griffbalken davor. Draufsicht: die Sockelscheibe, die Krugscheibe mit Schnaupenkeil, Griffblock und Deckelscheibe."),
    retained=("Overall 0.233 m by 0.219 m, the 0.18 m base step, the beak under the rim, the handle loop and the hinged lid.", "Gesamtmaß 0,233 m mal 0,219 m, die Sockelstufe von 0,18 m, die Schnaupe unter dem Rand, die Griffschlaufe und der klappbare Deckel."),
    merged=("Jug wall, water, beak and the two arms of the handle share one outline in the side elevation; the grip is one bar.", "Krugwand, Wasser, Schnaupe und die zwei Arme des Griffs teilen in der Seitenansicht einen Umriss; der Griff ist ein Balken."),
    omitted=("Water window, switch, release button, hinge knuckle, foot skirt, rims and cord.", "Wasserfenster, Schalter, Deckeltaste, Scharnierauge, Fußschürze, Ränder und Kabel."),
    thinElements=("The power base is 30 mm tall (0.06 mm), the grip 30 mm deep (0.06 mm) as the handle tube is, the lid cap 14 mm tall (0.03 mm); each is carried by a 0.2 mm line. The handle opening of 23 mm closes under the line.", "Der Sockel ist 30 mm hoch (0,06 mm), der Griff 30 mm tief (0,06 mm) wie das Griffrohr, die Deckelkappe 14 mm hoch (0,03 mm); jede Form wird von einer 0,2-mm-Linie getragen. Die Grifföffnung von 23 mm schließt sich unter der Linie."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, base, grip and lid 0.2 mm; steel mid grey, base and handle dark.", "Körperstift 0,13 mm, Sockel, Griff und Deckel 0,2 mm; Stahl mittelgrau, Sockel und Griff dunkel."),
    overlays=("The base is the plate; the jug carries shell and water (labelled merged); handle and lid keep their regions.", "Der Sockel ist die Platte; der Krug trägt Hülle und Wasser (als zusammengefasst gekennzeichnet); Griff und Deckel behalten ihre Regionen."),
)
b.put_realistic("🔌️appliances", "electric-kettle", 500, b.authored_500(geometry, texts))
