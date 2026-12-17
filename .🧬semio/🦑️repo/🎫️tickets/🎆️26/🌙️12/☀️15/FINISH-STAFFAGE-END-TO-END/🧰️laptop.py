"""💻️ Laptop at 1:500, realistic: two plates of 0.44 mm meeting at the hinge, the lid a screen rectangle from ahead. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

ALU = {"role": "body", "filled": True, "material": "alu-anodised"}
SWEEP = {"kind": "extruded", "sweep": "w", "z0": -0.1565, "z1": 0.1565}
LID = {"bone": "lid", **ALU, "tone": 0.5, "region": "lid", "kind": "rect", "x": -0.0045, "y": -0.002, "w": 0.218, "h": 0.0065}
geometry = {
    "elevation": [
        {"id": "base", "bone": "base", **ALU, "z": 3, "tone": 0.55, "regions": ["deck", "underside"], "penMm": 0.2, "kind": "rect", "x": 0.0, "y": 0.002, "w": 0.218, "h": 0.0105},
        {"id": "lid", **LID, "z": 3.4, "penMm": 0.2},
    ],
    "front": [
        {"id": "lid", **LID, "z": 2.9, "solid": dict(SWEEP)},
        {"id": "base", "bone": "base", **ALU, "z": 3, "tone": 0.55, "regions": ["deck", "underside"], "penMm": 0.2, "kind": "rect", "x": -0.1565, "y": 0.002, "w": 0.313, "h": 0.0105},
    ],
    "plan": [
        {"id": "base", "bone": "base", **ALU, "z": 3, "tone": 0.55, "regions": ["deck", "underside"], "kind": "rect", "x": -0.109, "y": -0.1565, "w": 0.218, "h": 0.313},
        {"id": "lid", **LID, "z": 3.4, "penMm": 0.2, "solid": dict(SWEEP)},
    ],
}
texts = b.decisions(
    silhouette=("Side: two lines of 0.44 mm meeting at the hinge, the base flat and the lid raised to 105 degrees. Front: the lid as a rectangle 0.63 mm wide and 0.41 mm tall over the base line. Plan: the base of 0.44 mm by 0.63 mm with the lid as a strip behind it.", "Seite: zwei Linien von 0,44 mm, die sich am Scharnier treffen, die Basis flach und der Deckel auf 105 Grad gestellt. Vorderansicht: der Deckel als Rechteck von 0,63 mm Breite und 0,41 mm Höhe über der Basislinie. Draufsicht: die Basis von 0,44 mm mal 0,63 mm mit dem Deckel als Streifen dahinter."),
    retained=("Base and lid of 0.218 m by 0.313 m, the hinge at the rear edge and the opening angle of every pose.", "Basis und Deckel von 0,218 m mal 0,313 m, das Scharnier an der Hinterkante und der Öffnungswinkel jeder Pose."),
    merged=("Deck and underside are one base plate 10.5 mm tall on its 2 mm feet; lid shell and display are one plate.", "Deck und Unterseite sind eine 10,5 mm hohe Basisplatte auf ihren 2-mm-Füßen; Deckelschale und Anzeige sind eine Platte."),
    omitted=("Rubber feet, keyboard, trackpad, display glass, hinge barrel and the rounded corners.", "Gummifüße, Tastatur, Trackpad, Displayglas, Scharnierrolle und die runden Ecken."),
    thinElements=("The base is 10.5 mm (0.021 mm) and the lid 6.5 mm (0.013 mm) thick; seen edge-on each is carried by a 0.2 mm line.", "Die Basis ist 10,5 mm (0,021 mm) und der Deckel 6,5 mm (0,013 mm) stark; von der Kante gesehen wird jede Platte von einer 0,2-mm-Linie getragen."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, plates seen edge-on 0.2 mm; aluminium mid grey.", "Körperstift 0,13 mm, Platten von der Kante gesehen 0,2 mm; Aluminium mittelgrau."),
    overlays=("The base carries deck and underside (labelled merged); the lid keeps its region.", "Die Basis trägt Deck und Unterseite (als zusammengefasst gekennzeichnet); der Deckel behält seine Region."),
)
b.put_realistic("🔌️appliances", "laptop", 500, b.authored_500(geometry, texts))
