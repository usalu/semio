"""🪴 Snake plant at 1:500, realistic: 0.7 mm wide and 1.8 mm tall on paper.

Two shapes per view: the sword-leaf crown as one outline with its tips, and the pot on its saucer.
The outlines are typed by hand from ruler readings of the 1:500 body (rounded to 5 mm, small notches dropped).
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️snake-plant.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

CROWN = {"id": "crown", "bone": "pot", "role": "body", "filled": True, "tone": 0.48, "region": "leaf-blades", "material": "sansevieria-leaf", "kind": "poly", "closed": True}
POT = {"id": "pot", "bone": "pot", "role": "body", "filled": True, "tone": 0.22, "regions": ["pot-wall", "saucer", "soil-surface"], "material": "glazed-stoneware"}
POT_SIDE = [[-0.128, 0.0], [0.128, 0.0], [0.135, 0.032], [0.105, 0.032], [0.118, 0.252], [-0.118, 0.252], [-0.105, 0.032], [-0.135, 0.032]]

def upright(points):
    """The pot bone stands upright: its u runs up and its v to the left, so a point (x, y) of the side view is (y, -x) in its frame."""
    return [[y, -x] for x, y in points]

geometry = {
    "elevation": [
        {**CROWN, "z": 2.9, "points": upright([[-0.06, 0.23], [-0.115, 0.445], [-0.17, 0.835], [-0.105, 0.85], [-0.03, 0.785], [-0.018, 0.825], [0.055, 0.825], [0.08, 0.893], [0.135, 0.878], [0.135, 0.76], [0.187, 0.73], [0.163, 0.6], [0.057, 0.23]])},
        {**POT, "z": 3.0, "kind": "poly", "closed": True, "points": upright(POT_SIDE)},
    ],
    "front": [
        {**CROWN, "z": 2.9, "points": [[-0.06, 0.23], [-0.141, 0.78], [-0.141, 0.823], [-0.12, 0.828], [-0.117, 0.878], [-0.066, 0.893], [-0.031, 0.795], [0.041, 0.852], [0.09, 0.82], [0.164, 0.817], [0.156, 0.702], [0.165, 0.686], [0.074, 0.23]]},
        {**POT, "z": 3.0, "kind": "poly", "closed": True, "points": POT_SIDE},
    ],
    "plan": [
        {**POT, "z": 2.9, "kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.135, "ry": 0.135},
        {**CROWN, "z": 3.0, "points": [[-0.092, -0.052], [-0.169, 0.065], [-0.12, 0.165], [-0.08, 0.143], [-0.05, 0.105], [0.06, 0.162], [0.145, 0.144], [0.13, 0.103], [0.048, 0.021], [0.142, 0.047], [0.187, 0.034], [0.163, -0.004], [0.109, -0.051],
                                       [0.136, -0.117], [0.09, -0.119], [0.053, -0.099], [0.016, -0.131], [-0.018, -0.141], [-0.035, -0.107], [-0.026, -0.045], [-0.073, -0.058]]},
    ],
}
texts = kit.decisions(
    silhouette=("A plant 0.7 mm wide and 1.8 mm tall: the crown of stiff sword leaves as one outline, narrow in the pot and fanning out to its separate tips, above the dark tapered pot on its saucer. Front: the same two shapes from the other side. Plan: the star of leaves over the round pot.",
                "Eine Pflanze, 0,7 mm breit und 1,8 mm hoch: die Krone der steifen Schwertblätter als ein Umriss, schmal im Topf und zu ihren einzelnen Spitzen auffächernd, über dem dunklen, konischen Topf auf seinem Untersetzer. Vorderansicht: dieselben zwei Formen von der anderen Seite. Grundriss: der Blattstern über dem runden Topf."),
    retained=("The crown with its leaf tips, and the pot with its saucer.", "Die Krone mit ihren Blattspitzen und der Topf mit seinem Untersetzer."),
    merged=("All seven leaf fans are one crown outline; pot, saucer and soil are one shape.", "Alle sieben Blattfächer sind ein Kronenumriss; Topf, Untersetzer und Erde sind eine Form."),
    omitted=("The single blades and their overlaps, the tone steps between the fans, the banding, the pot rim and the soil.",
             "Die einzelnen Blätter und ihre Überschneidungen, die Tonstufen zwischen den Fächern, die Bänderung, der Topfrand und die Erde."),
    thinElements=("None: leaf tips narrower than 0.1 mm on paper are drawn as the corners of the crown outline, not as lines.",
                  "Keine: Blattspitzen, die auf Papier schmaler als 0,1 mm sind, sind als Ecken des Kronenumrisses gezeichnet, nicht als Linien."),
    hatching=("None.", "Keine."),
    styles=("A middle tone for the leaves over the dark pot; body pen 0.15 mm, no detail pen, ground 0.25 mm.", "Ein mittlerer Ton für die Blätter über dem dunklen Topf; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Leaf blades are the crown; pot wall, saucer and soil surface share the pot shape.", "Die Blattspreiten sind die Krone; Topfwand, Untersetzer und Erdoberfläche teilen sich die Topfform."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🌳️vegetation", "snake-plant", drawings, 0.0035, sys.argv)
