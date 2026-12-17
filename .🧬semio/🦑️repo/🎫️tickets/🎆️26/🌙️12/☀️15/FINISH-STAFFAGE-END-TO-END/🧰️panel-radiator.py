"""🧰️ panel-radiator at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "panel-radiator"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18})
    steel = "painted-steel"
    whole = ["panel-rear", "panel-front-upper", "panel-front-mid", "panel-front-lower", "convector", "top-grille", "bracket"]
    # elevation (seen along the wall): the wall line, the radiator with its bracket rail as one outline, the valve block under it and the thermostat head
    d.shape("elevation", "floor", "radiator", 0, 0.5, None, None, {"kind": "poly", "points": [[-0.11, 0.185], [-0.11, -0.1]], "closed": False}, role="ground", filled=False)
    d.shape("elevation", "radiator-body", "radiator", 3, 0.65, steel, whole, {"kind": "poly", "points": [[0.0, 0.0], [0.0, -0.1], [0.6, -0.1], [0.6, 0.0], [0.494, 0.0], [0.494, 0.035], [0.025, 0.035], [0.025, 0.0]], "closed": True})
    d.shape("elevation", "connection-block", "radiator", 4, 0.3, "brass", "valve", {"kind": "rect", "x": -0.11, "y": -0.07, "w": 0.113, "h": 0.04})
    d.shape("elevation", "valve-head", "valve-head", 5, 0.3, "abs-plastic", "valve", {"kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.0375, "ry": 0.0375})
    # front (the face on the wall): the three thirds of the front panel as the cells of the face, block and head at the lower and upper right corner
    d.shape("front", "front-lower", "radiator", 3, 0.7, steel, ["panel-front-lower", "panel-rear", "convector", "bracket"], {"kind": "rect", "x": -0.5, "y": 0.11, "w": 1.0, "h": 0.2})
    d.shape("front", "front-mid", "radiator", 3, 0.7, steel, "panel-front-mid", {"kind": "rect", "x": -0.5, "y": 0.31, "w": 1.0, "h": 0.2})
    d.shape("front", "front-upper", "radiator", 3, 0.7, steel, ["panel-front-upper", "top-grille"], {"kind": "rect", "x": -0.5, "y": 0.51, "w": 1.0, "h": 0.2})
    d.shape("front", "valve-head", "valve-head", 4, 0.3, "abs-plastic", "valve", {"kind": "rect", "x": -0.595, "y": 0.6225, "w": 0.095, "h": 0.075})
    d.shape("front", "connection-block", "radiator", 4, 0.3, "brass", "valve", {"kind": "rect", "x": -0.49, "y": 0.0, "w": 0.1, "h": 0.11})
    # plan: the grille with the two bracket tabs to the wall as one outline, the head at the end
    d.shape("plan", "radiator-top", "radiator", 3, 0.65, steel, ["top-grille", "convector", "bracket"], {"kind": "poly", "points": [[0.0335, -0.5015], [0.1365, -0.5015], [0.1365, 0.5015], [0.0335, 0.5015], [0.0335, 0.42], [0.0, 0.42], [0.0, 0.38], [0.0335, 0.38], [0.0335, -0.38], [0.0, -0.38], [0.0, -0.42], [0.0335, -0.42]], "closed": True})
    d.shape("plan", "valve-head", "valve-head", 4, 0.3, "abs-plastic", "valve", {"kind": "rect", "x": 0.0475, "y": -0.595, "w": 0.075, "h": 0.095})
    return d.write(lib.decisions(
        silhouette=("Along the wall a slim upright bar on its bracket with the valve block below (0.3 x 1.4 mm on paper); on the wall a plate 2.0 x 1.2 mm with the thermostat head at the upper corner.", "Längs der Wand ein schmaler stehender Balken an seiner Konsole mit dem Ventilblock darunter (0,3 x 1,4 mm auf Papier); an der Wand eine Platte 2,0 x 1,2 mm mit dem Thermostatkopf an der oberen Ecke."),
        retained=("Height, length and depth off the wall, the gap to the floor, the valve head and the connection block.", "Höhe, Länge und Wandabstand, der Bodenabstand, der Ventilkopf und der Anschlussblock."),
        merged=("Both panels, the convector fins, the grille and the bracket rail are one outline; the supply pipe lies in the connection block.", "Beide Platten, die Konvektorbleche, das Gitter und die Konsolenschiene sind eine Kontur; das Anschlussrohr liegt im Anschlussblock."),
        omitted=("Fins, grille slots, pressed channels and the separate bracket strokes.", "Lamellen, Gitterschlitze, Sicken und die einzelnen Konsolenstriche."),
        thinElements=("The 36 mm connection block is drawn 40 mm thick; the 35 mm bracket is part of the radiator outline.", "Der 36-mm-Anschlussblock ist 40 mm dick gezeichnet; die 35-mm-Konsole ist Teil der Heizkörperkontur."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm, wall line 0.18 mm.", "Kontur 0,13 mm, Wandlinie 0,18 mm."),
        overlays=("The three thirds of the front panel stay separate cells in the front view; the valve is its own cell.", "Die drei Drittel der Frontplatte bleiben in der Vorderansicht getrennte Zellen; das Ventil ist eine eigene Zelle."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell", after={"fold-101": "fold-103", "fold-147": "fold-127"})
    out["manga"] = lib.follow(CAT, SLUG, "manga")
    out["futuristic"] = lib.follow(CAT, SLUG, "futuristic", pen=0.08)
    out["retro"] = lib.follow(CAT, SLUG, "retro", pen=0.0019)  # the 1:200 pen of this rendition thinned as the registry thins it
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["realistic", "styled"]
    if "realistic" in what:
        print(SLUG, "realistic", realistic())
    if "styled" in what:
        for style, count in styled().items():
            print(SLUG, style, count)

