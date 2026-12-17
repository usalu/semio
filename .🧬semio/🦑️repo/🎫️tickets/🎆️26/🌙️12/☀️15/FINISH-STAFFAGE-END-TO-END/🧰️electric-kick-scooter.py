"""🛴 Electric kick scooter at 1:500, realistic: 2.2 mm long and 2.2 mm tall on paper.

Two wheel discs, the deck with its gooseneck in one outline, the fork yoke, the stem as one tapered bar and the handlebar.
The parts that steer, fold and roll are stated once in their bone frame with their depth, as the finer scales do, so that every pose still works.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️electric-kick-scooter.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

def part(z, shape):
    return {**shape, "z": z}

STEM = {"id": "stem", "bone": "stem", "role": "body", "filled": True, "tone": 0.4, "region": "stem-bars", "material": "anodised", "kind": "poly", "closed": True,
        "points": [[0.0, 0.003], [0.737, -0.004], [0.737, -0.044], [0.0, -0.051]], "solid": {"kind": "extruded", "sweep": "w", "z0": -0.022, "z1": 0.022}}
BARS = {"id": "bars", "bone": "stem", "role": "body", "filled": True, "tone": 0.2, "region": "stem-bars", "material": "rubber", "penMm": 0.18, "kind": "ellipse",
        "cx": 0.719, "cy": -0.024, "rx": 0.017, "ry": 0.017, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.215, "z1": 0.215}}
FORK = {"id": "fork", "bone": "fork", "role": "body", "filled": True, "tone": 0.4, "region": "stem-bars", "material": "anodised", "kind": "poly", "closed": True,
        "points": [[0.0, -0.027], [0.0, 0.027], [0.128, 0.027], [0.128, 0.047], [0.292, 0.047], [0.292, 0.03], [0.156, 0.03], [0.156, -0.03], [0.292, -0.03], [0.292, -0.047], [0.128, -0.047], [0.128, -0.027]],
        "solid": {"kind": "extruded", "sweep": "v", "z0": -0.016, "z1": 0.02}}
WHEEL_F = {"id": "wheel-f", "bone": "wheel-f", "role": "body", "filled": True, "tone": 0.1, "regions": ["tyres", "hub-motor"], "material": "rubber", "kind": "ellipse",
           "cx": 0.0, "cy": 0.0, "rx": 0.108, "ry": 0.108, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.027, "z1": 0.027}}
WHEEL_R = {"id": "wheel-r", "bone": "wheel-r", "role": "body", "filled": True, "tone": 0.1, "regions": ["tyres", "rear-rim", "brake-disc"], "material": "rubber", "kind": "ellipse",
           "cx": 0.0, "cy": 0.0, "rx": 0.108, "ry": 0.108, "solid": {"kind": "extruded", "sweep": "w", "z0": -0.03, "z1": 0.03}}
CHASSIS = {"id": "chassis", "bone": "deck", "role": "body", "filled": True, "tone": 0.3, "regions": ["deck-battery", "deck-grip", "fenders"], "material": "anodised", "kind": "poly", "closed": True}

geometry = {
    "elevation": [
        part(1, STEM), part(2, WHEEL_F), part(3, WHEEL_R), part(4, FORK),
        part(5, {**CHASSIS, "points": [[-0.452, 0.095], [0.266, 0.095], [0.266, 0.116], [0.321, 0.1665], [0.4216, 0.2915], [0.3744, 0.3285], [0.279, 0.2035], [0.223, 0.15], [-0.452, 0.15]]}),
        part(7, BARS),
    ],
    "front": [
        part(1, WHEEL_R),
        part(2, {**CHASSIS, "points": [[-0.075, 0.095], [0.075, 0.095], [0.075, 0.15], [0.032, 0.157], [0.027, 0.33], [-0.027, 0.33], [-0.032, 0.157], [-0.075, 0.15]]}),
        part(4, BARS), part(5, STEM), part(6, FORK), part(7, WHEEL_F),
    ],
    "plan": [
        part(1, {**CHASSIS, "points": [[-0.452, -0.06], [-0.3, -0.075], [0.25, -0.075], [0.266, -0.055], [0.266, -0.047], [0.422, -0.027], [0.422, 0.027], [0.266, 0.047], [0.266, 0.055], [0.25, 0.075], [-0.3, 0.075], [-0.452, 0.06]]}),
        part(2, WHEEL_F), part(3, WHEEL_R), part(5, FORK), part(6, BARS), part(7, STEM),
    ],
}
texts = kit.decisions(
    silhouette=("A scooter 2.2 mm long and 2.2 mm tall: two solid wheel discs, the deck bar with the gooseneck rising from it in one outline, the fork yoke, the stem leaning back by 8 degrees as one tapered bar and the handlebar as a dot on its top. Front: the handlebar as a bar across the stem, the yoke around the front wheel and the deck behind. Plan: the deck with its neck, the two wheels, the stem seen along its length and the handlebar across it.",
                "Ein Roller, 2,2 mm lang und 2,2 mm hoch: zwei volle Radscheiben, der Trittbrettbalken mit dem daraus ansteigenden Schwanenhals in einem Umriss, das Gabeljoch, die um 8 Grad zurückgeneigte Lenkstange als ein verjüngter Balken und der Lenker als Punkt auf ihrem Kopf. Vorderansicht: der Lenker als Balken quer über der Lenkstange, das Joch um das Vorderrad und dahinter das Trittbrett. Grundriss: das Trittbrett mit seinem Hals, die zwei Räder, die Lenkstange in ihrer Länge gesehen und quer darüber der Lenker."),
    retained=("Wheels, deck with neck, fork, stem and handlebar.", "Räder, Trittbrett mit Hals, Gabel, Lenkstange und Lenker."),
    merged=("Deck, grip mat, battery enclosure, mudguards and gooseneck are one outline; tyre and hub motor, or tyre, rim and brake rotor, are one disc per wheel; head tube, steerer, crown and blades are one yoke.",
            "Trittbrett, Griffmatte, Akkugehäuse, Schutzbleche und Schwanenhals sind ein Umriss; Reifen und Nabenmotor beziehungsweise Reifen, Felge und Bremsscheibe sind je Rad eine Scheibe; Steuerrohr, Gabelschaft, Krone und Scheiden sind ein Joch."),
    omitted=("The rear arms of the deck beside the wheel, the hinge base, the foot of the stem, levers, bell, lights and side stand.",
             "Die Heckarme des Trittbretts neben dem Rad, der Gelenksockel, der Fuß der Lenkstange, Hebel, Klingel, Leuchten und Seitenständer."),
    thinElements=("The 40 to 54 mm stem is 0.1 mm and the 55 mm deck 0.11 mm on paper, drawn as filled shapes with the 0.15 mm outline; the 34 mm handlebar carries its own 0.18 mm pen so that its end prints as a dot.",
                  "Die 40 bis 54 mm dicke Lenkstange misst auf Papier 0,1 mm und das 55 mm dicke Trittbrett 0,11 mm, gezeichnet als gefüllte Flächen mit dem 0,15-mm-Umriss; der 34 mm dicke Lenker trägt einen eigenen 0,18-mm-Stift, damit sein Ende als Punkt druckt."),
    hatching=("None.", "Keine."),
    styles=("Black wheels, a dark deck, the lighter stem and fork and the dark handlebar; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Schwarze Räder, ein dunkles Trittbrett, hellere Lenkstange und Gabel und der dunkle Lenker; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Deck battery, deck grip and fenders share the deck outline; tyres and hub motor the front disc; tyres, rear rim and brake disc the rear disc; stem and bars are fork, stem and handlebar.",
              "Akku, Trittfläche und Schutzbleche teilen sich den Trittbrettumriss; Reifen und Nabenmotor die vordere Scheibe; Reifen, Hinterfelge und Bremsscheibe die hintere Scheibe; Lenkstange und Lenker sind Gabel, Stange und Lenker."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🚜️vehicles", "electric-kick-scooter", drawings, 0.003, sys.argv)
