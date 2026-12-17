"""🏗️ Electric scissor lift at 1:500, realistic: 3.7 mm long and 4.3 mm tall on paper, stowed.

The chassis as one outline on two tyre discs, the eight scissor arms as plain bars on their own bones (so the stack still opens), the deck with
its toe board as one slab, the guard as one arch of posts and top rail with the mid rail in it, the arch of the extension deck and the control box.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️scissor-lift.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

def body(id, bone, tone, region, material, z, **shape):
    return {"id": id, "bone": bone, "role": "body", "z": z, "filled": True, "tone": tone, **({"regions": region} if isinstance(region, list) else {"region": region}), "material": material, **shape}

def poly(points):
    return {"kind": "poly", "points": points, "closed": True}

def rect(x, y, w, h):
    return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}

PAINT, STEEL, DECK, RAIL, RUBBER = "chassis-paint", "scissor-steel", "deck-steel", "rail-steel", "rubber"
CHASSIS = ["chassis", "battery-box", "motor-pump"]
ARM = rect(-0.046, -0.046, 1.552, 0.092)                       # one scissor arm in its own frame: 1.46 m between the pins, 92 mm deep
# platform frame: origin at the rear pin of the deck (-0.7275, 0.9); extension frame: origin at the front end of the deck (0.815, 0.9)
elevation = [
    body("chassis", "chassis", 0.45, CHASSIS, PAINT, 2.01, **poly([[-0.915, 0.12], [-0.855, 0.12], [-0.79, 0.06], [0.85, 0.06], [0.915, 0.15], [0.915, 0.4], [-0.855, 0.4], [-0.855, 0.85], [-0.915, 0.85]])),
    *[body(f"arm-b{n}", f"b{n}", 0.5, "arms", STEEL, 2.01 + n / 100, **ARM) for n in (1, 2, 3, 4)],
    body("control-box", "deck-ext", 0.15, "rails", PAINT, 2.06, **rect(-0.345, 0.9, 0.22, 0.24)),
    *[body(f"arm-a{n}", f"a{n}", 0.4, "arms", STEEL, 2.06 + n / 100, **ARM) for n in (1, 2, 3, 4)],
    body("ext-guard", "deck-ext", 0.3, "rails", RAIL, 2.11, **poly([[-0.938, 0.135], [-0.862, 0.135], [-0.862, 1.153], [-0.058, 1.153], [-0.058, 0.135], [0.018, 0.135], [0.018, 1.228], [-0.938, 1.228]])),
    body("guard", "platform", 0.3, "rails", RAIL, 2.17, **poly([[-0.1055, 0.1], [-0.0295, 0.1], [-0.0295, 1.153], [1.4845, 1.153], [1.4845, 0.1], [1.5605, 0.1], [1.5605, 1.228], [-0.1055, 1.228]])),
    body("mid-rail", "platform", 0.3, "rails", RAIL, 2.2, **rect(-0.0295, 0.613, 1.514, 0.075)),
    body("deck", "platform", 0.5, "deck", DECK, 2.21, **rect(-0.0875, -0.04, 1.63, 0.29)),
    body("tyre-f", "wheel-f", 0.12, "tyres", RUBBER, 2.25, kind="ellipse", cx=0.0, cy=0.0, rx=0.1525, ry=0.1525),
    body("tyre-r", "wheel-r", 0.12, "tyres", RUBBER, 2.26, kind="ellipse", cx=0.0, cy=0.0, rx=0.1525, ry=0.1525),
]
front = [
    body("control-box", "deck-ext", 0.15, "rails", PAINT, 2.0, **rect(-0.29, 1.8, 0.12, 0.24)),
    *[body(f"arm-a{n}", f"a{n}", 0.4, "arms", STEEL, 2.0 + n / 100, **rect(-0.345, 0.302 + 0.11 * n, 0.69, 0.206)) for n in (1, 2, 3, 4)],
    body("guard", "platform", 0.3, "rails", RAIL, 2.1, **poly([[-0.387, 1.0], [-0.2725, 1.0], [-0.2725, 2.053], [0.2725, 2.053], [0.2725, 1.0], [0.387, 1.0], [0.387, 2.128], [-0.387, 2.128]])),
    body("mid-rail", "platform", 0.3, "rails", RAIL, 2.12, **rect(-0.2725, 1.513, 0.545, 0.075)),
    body("deck", "platform", 0.5, "deck", DECK, 2.14, **rect(-0.392, 0.86, 0.784, 0.29)),
    body("chassis", "chassis", 0.45, CHASSIS, PAINT, 2.2, **poly([[-0.405, 0.06], [0.405, 0.06], [0.405, 0.385], [0.24, 0.385], [0.24, 0.4], [-0.24, 0.4], [-0.24, 0.385], [-0.405, 0.385]])),
    body("tyre-fl", "wheel-f", 0.12, "tyres", RUBBER, 2.25, **rect(0.295, 0.0, 0.11, 0.305)),
    body("tyre-fr", "wheel-f", 0.12, "tyres", RUBBER, 2.26, **rect(-0.405, 0.0, 0.11, 0.305)),
]
plan = [
    body("tyre-fl", "wheel-f", 0.12, "tyres", RUBBER, 2.0, **rect(0.508, 0.295, 0.304, 0.11)),
    body("tyre-fr", "wheel-f", 0.12, "tyres", RUBBER, 2.01, **rect(0.508, -0.405, 0.304, 0.11)),
    body("tyre-rl", "wheel-r", 0.12, "tyres", RUBBER, 2.0, **rect(-0.812, 0.295, 0.304, 0.11)),
    body("tyre-rr", "wheel-r", 0.12, "tyres", RUBBER, 2.01, **rect(-0.812, -0.405, 0.304, 0.11)),
    body("chassis", "chassis", 0.45, CHASSIS, PAINT, 2.05, **poly([[-0.915, -0.24], [-0.47, -0.24], [-0.47, -0.405], [0.47, -0.405], [0.47, -0.24], [0.915, -0.24], [0.915, 0.24], [0.47, 0.24], [0.47, 0.405], [-0.47, 0.405], [-0.47, 0.24], [-0.915, 0.24]])),
    body("deck", "platform", 0.5, ["deck", "rails", "arms"], DECK, 2.2, **rect(-0.838, -0.392, 1.676, 0.784)),
    body("control-box", "deck-ext", 0.15, "rails", PAINT, 2.3, **rect(0.47, -0.29, 0.22, 0.12)),
]
texts = kit.decisions(
    silhouette=("A stowed lift 3.7 mm long and 4.3 mm tall: the chassis outline on two tyre discs, the scissor stack as eight crossing bars, the deck slab with its toe board, the guard as an arch of two posts and the top rail with the mid rail in it, the rear post of the extension guard in the middle and the dark control box under the top rail. Front: tyres, chassis with trays, the stack as four bands, the deck and the guard arch with the gate rail. Plan: the platform over the chassis with its trays and the four tyres.",
                "Eine eingefahrene Bühne, 3,7 mm lang und 4,3 mm hoch: der Fahrgestellumriss auf zwei Reifenscheiben, das Scherenpaket als acht sich kreuzende Balken, die Plattform mit ihrem Fußbrett, das Geländer als Bogen aus zwei Pfosten und dem Handlauf mit der Knieleiste darin, der hintere Pfosten des Ausschubgeländers in der Mitte und der dunkle Steuerkasten unter dem Handlauf. Vorderansicht: Reifen, Fahrgestell mit Wannen, das Paket als vier Bänder, die Plattform und der Geländerbogen mit der Torleiste. Grundriss: die Plattform über dem Fahrgestell mit seinen Wannen und den vier Reifen."),
    retained=("Chassis, tyres, each of the eight scissor arms on its own bone, deck, guard arch, mid rail, extension guard and control box.",
              "Fahrgestell, Reifen, jeder der acht Scherenarme an seinem eigenen Knochen, Plattform, Geländerbogen, Knieleiste, Ausschubgeländer und Steuerkasten."),
    merged=("Tub, trays, axles, lugs and the rear ladder stile are one chassis outline; the two tyres of an axle one disc in the side view; deck and toe board one slab; posts and top rail one arch on each of the two decks, in the front view the posts of both decks one pair; both arms of a pair one bar.",
            "Wanne, Seitenwannen, Achsen, Laschen und der hintere Leiterholm sind ein Fahrgestellumriss; die zwei Reifen einer Achse in der Seitenansicht eine Scheibe; Plattform und Fußbrett eine Platte; Pfosten und Handlauf je Plattform ein Bogen, in der Vorderansicht die Pfosten beider Plattformen ein Paar; beide Arme eines Paars ein Balken."),
    omitted=("Lift cylinder and rod, cross tubes, rollers and track, battery and pump covers, the mid rail and deck of the extension (they lie behind the main ones when stowed).",
             "Hubzylinder und Kolbenstange, Querrohre, Rollen und Laufschiene, Batterie- und Pumpendeckel, Knieleiste und Deck des Ausschubs (sie liegen eingefahren hinter den Hauptteilen)."),
    thinElements=("Rails and posts are drawn 75 mm thick as the 1:500 body has them (real 40 mm), 0.15 mm on paper, as filled bars with the 0.15 mm outline; the 92 mm arms are 0.18 mm.",
                  "Leisten und Pfosten sind wie im 1:500-Körper 75 mm dick gezeichnet (real 40 mm), auf Papier 0,15 mm, als gefüllte Balken mit dem 0,15-mm-Umriss; die 92 mm hohen Arme messen 0,18 mm."),
    hatching=("None.", "Keine."),
    styles=("Black tyres, the chassis a middle tone, near arms darker than far arms, the guard dark, the control box the darkest; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Schwarze Reifen, das Fahrgestell ein mittlerer Ton, nahe Arme dunkler als ferne, das Geländer dunkel, der Steuerkasten am dunkelsten; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Chassis, battery box and motor pump share the chassis outline; arms are the eight bars; deck the slab; rails the arches, mid rail and control box; tyres the discs.",
              "Fahrgestell, Batteriekasten und Motorpumpe teilen sich den Fahrgestellumriss; Arme sind die acht Balken; Deck die Platte; Geländer die Bögen, Knieleiste und Steuerkasten; Reifen die Scheiben."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, {"elevation": elevation, "front": front, "plan": plan}, texts, [])}
if __name__ == "__main__":
    kit.run("🏗️machinery", "scissor-lift", drawings, 0.0014, sys.argv)
