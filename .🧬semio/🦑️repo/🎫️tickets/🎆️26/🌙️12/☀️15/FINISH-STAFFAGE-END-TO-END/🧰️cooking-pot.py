"""🍲 cooking-pot at 1:500: a 0.34 x 0.2 mm mark, the pot as one block with its water and the two lugs as one bar."""
import importlib.util, math, os
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}

SLUG = "cooking-pot"
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    # side and front: the cylinder is the same rectangle from both sides (the bone points up: u is the height, v the radius)
    s.box("water", "water", 0.45, "water", "water", 0.0002, 0.05, -0.0798, 0.0798, -0.0798, 0.0798, pen=0.2, views="ef")
    s.box("pot", "pot", 0.4, "stainless", "wall", 0.005, 0.1, -0.0808, 0.0808, -0.0808, 0.0808, pen=0.2, views="ef")
    s.box("base", "pot", 0.4, "stainless", "base", 0, 0.005, -0.0808, 0.0808, -0.0808, 0.0808, pen=0.2, views="ef")
    s.part("handles", "handles", 0.2, "stainless", "handle", [(0, -0.006), (0.0477, -0.006), (0.0477, 0.004), (0, 0.004)], -0.025, 0.025, pen=0.2, rings=[[(0.2023, -0.006), (0.25, -0.006), (0.25, 0.004), (0.2023, 0.004)]])
    # plan: the rim circle with the water disc in it
    s.raw("plan", "pot", "pot", 0.4, "stainless", ["wall", "base"], {"kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0808, "ry": 0.0808}, 0.1, pen=0.2)
    s.raw("plan", "water", "water", 0.45, "water", "water", {"kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0798, "ry": 0.0798}, 0.11, pen=0.2)
    return s.rep(kit.decisions(
        silhouette=("A mark of 0.34 x 0.2 mm: the pot as one rectangle in side and front view with a lug stub at each side of the rim, a 0.32 mm disc with two lug squares in plan.", "Ein Zeichen von 0,34 x 0,2 mm: der Topf in Seiten- und Vorderansicht als ein Rechteck mit je einem Griffstummel am Rand, in der Draufsicht eine 0,32-mm-Scheibe mit zwei Griffquadraten."),
        retained=("The pot cylinder, the water in it for the heating overlay, the two lugs as one bar across the rim.", "Der Topfzylinder, das Wasser darin für die Erwärmungsüberlagerung, die zwei Griffe als ein Balken über den Rand."),
        merged=("Wall and rolled rim are one pot shape on the 5 mm base plate; the two lugs are one shape of two 48 x 50 mm blocks.", "Wand und Rollrand sind eine Topfform auf der 5-mm-Bodenplatte; die zwei Griffe sind eine Form aus zwei Blöcken von 48 x 50 mm."),
        omitted=("The cut-away of the wall, the rim roll, the lug curve, the water surface line, steam and bubbles.", "Der Aufschnitt der Wand, die Randrolle, die Griffkrümmung, die Wasserlinie, Dampf und Blasen."),
        thinElements=("Every shape is below the 0.2 mm feature limit in at least one direction (lugs 0.02 mm thick) and carries the 0.2 mm pen of the shape, as the 1:200 drawing does for its thin parts.", "Jede Form liegt in mindestens einer Richtung unter der Merkmalsgrenze von 0,2 mm (Griffe 0,02 mm stark) und trägt den 0,2-mm-Stift der Form, wie es die Zeichnung 1:200 für ihre dünnen Teile tut."),
        hatching=("None.", "Keine."),
        styles=("Mid grey steel, the lugs darkest, the water slightly lighter; body pen 0.13 mm, ground 0.18 mm, shapes 0.2 mm.", "Mittelgrauer Stahl, die Griffe am dunkelsten, das Wasser etwas heller; Körperstift 0,13 mm, Boden 0,18 mm, Formen 0,2 mm."),
        overlays=("Wall and base keep their own shapes in the two elevations and are one merged disc in plan; water and handle keep their own, the water behind the wall in the two elevations and open in plan.", "Wand und Boden behalten in den zwei Ansichten eigene Formen und sind in der Draufsicht eine verschmolzene Scheibe; Wasser und Griff behalten eigene, das Wasser in den zwei Ansichten hinter der Wand und in der Draufsicht offen.")))
# the validator demands it (volumes-feature): the centre-of-mass marker of the water (a 32 mm ball) may not be smaller than the drawn water (49.8 mm)
kit.put_volume(SLUG, 500, "mass-water", "radii", [0.16, 0.16, 0.16], [0.249, 0.249, 0.249])
kit.run(SLUG, real, {"goofy": 0.007, "futuristic": 0.08, "retro": 0.0016}, aquarell={"ground": kit.aquarell_pool(SLUG, "pot", 0, 0, 0.109, 0.063, 0.030)})
