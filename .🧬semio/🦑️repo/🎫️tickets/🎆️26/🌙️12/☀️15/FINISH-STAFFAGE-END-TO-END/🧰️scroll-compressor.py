"""🧰️ scroll-compressor at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🏗️machinery", "scroll-compressor"


def realistic():
    # 0.69 x 0.86 mm on paper: the 0.2 mm pen of the small objects, so the 40 mm stubs stay printable
    d = lib.Real(CAT, SLUG, {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25})
    steel, shell = "steel-shell", ["shell", "feet", "scroll", "motor"]
    dome = [[-0.1245, 0.0], [-0.1245, 0.02], [-0.104, 0.052], [-0.053, 0.069], [0.0, 0.0745], [0.053, 0.069], [0.104, 0.052], [0.1245, 0.02], [0.1245, 0.0]]
    e = lambda *a, **k: d.shape("elevation", *a, **k)
    f = lambda *a, **k: d.shape("front", *a, **k)
    p = lambda *a, **k: d.shape("plan", *a, **k)
    # elevation: the can down to the floor (feet merged), the dome, both stubs thickened to 40 mm, the terminal box and the sight glass
    e("suction-stub", "shell", 5.02, 0.7, "copper", "suction", {"kind": "rect", "x": -0.185, "y": 0.16, "w": 0.0645, "h": 0.04})
    e("discharge-stub", "dome", 5.02, 0.75, "copper", "discharge", {"kind": "rect", "x": -0.02, "y": 0.06, "w": 0.04, "h": 0.0525})
    e("terminal", "terminal", 5.036, 0.25, "pa-plastic", "terminal", {"kind": "rect", "x": 0.0, "y": 0.0, "w": 0.048, "h": 0.078})
    e("shell", "shell", 5.1205, 0.5, steel, shell, {"kind": "rect", "x": -0.1205, "y": 0.0, "w": 0.241, "h": 0.3175})
    e("dome", "dome", 5.1245, 0.6, steel, "dome", {"kind": "poly", "points": dome, "closed": True})
    e("sight-glass", "shell", 5.1365, 0.85, "borosilicate-glass", "sight-glass", {"kind": "ellipse", "cx": 0.0, "cy": 0.26, "rx": 0.04, "ry": 0.04})
    # front: the same can and dome, the sight boss standing 16 mm out of the right side, the terminal box in front
    f("sight-glass", "shell", 5.04, 0.85, "borosilicate-glass", "sight-glass", {"kind": "rect", "x": -0.1365, "y": 0.22, "w": 0.03, "h": 0.08})
    f("discharge-stub", "dome", 5.02, 0.75, "copper", "discharge", {"kind": "rect", "x": -0.02, "y": 0.3775, "w": 0.04, "h": 0.0525})
    f("shell", "shell", 5.1205, 0.5, steel, shell, {"kind": "rect", "x": -0.1205, "y": 0.0, "w": 0.241, "h": 0.3175})
    f("dome", "dome", 5.1245, 0.6, steel, "dome", {"kind": "poly", "points": [[x, round(y + 0.3175, 4)] for x, y in dome], "closed": True})
    f("terminal", "terminal", 5.16, 0.25, "pa-plastic", "terminal", {"kind": "rect", "x": -0.036, "y": 0.22, "w": 0.072, "h": 0.078})
    # plan: the square base plate under the round dome, the stubs, the terminal box and the sight boss
    p("feet", "shell", 5.0295, 0.35, steel, "feet", {"kind": "rect", "x": -0.11625, "y": -0.11625, "w": 0.2325, "h": 0.2325})
    p("suction-stub", "shell", 5.2, 0.7, "copper", "suction", {"kind": "rect", "x": -0.185, "y": -0.02, "w": 0.0645, "h": 0.04})
    p("terminal", "terminal", 5.298, 0.25, "pa-plastic", "terminal", {"kind": "rect", "x": 0.112, "y": -0.036, "w": 0.048, "h": 0.072})
    p("sight-glass", "shell", 5.3, 0.85, "borosilicate-glass", "sight-glass", {"kind": "rect", "x": -0.04, "y": -0.1365, "w": 0.08, "h": 0.03})
    p("dome", "dome", 5.392, 0.6, steel, ["dome", "shell", "scroll", "motor"], {"kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.1245, "ry": 0.1245})
    p("discharge-stub", "dome", 5.43, 0.75, "copper", "discharge", {"kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.02, "ry": 0.02})
    return d.write(lib.decisions(
        silhouette=("An upright can with a domed cap, the suction stub at the back, the discharge stub on top and the terminal box in front (0.7 x 0.9 mm on paper).", "Ein stehender Topf mit gewölbter Kappe, der Saugstutzen hinten, der Druckstutzen oben und der Klemmenkasten vorn (0,7 x 0,9 mm auf Papier)."),
        retained=("Overall width, height and depth, the dome, the two stubs, the terminal box and the sight glass.", "Gesamtbreite, -höhe und -tiefe, die Kappe, die zwei Stutzen, der Klemmenkasten und das Schauglas."),
        merged=("Base plate, grommets and shell are one can in the elevations; sight ring and glass are one disc; scroll set and motor stay inside the can.", "Grundplatte, Gummifüsse und Mantel sind in den Ansichten ein Topf; Schauglasring und Glas sind eine Scheibe; Scrollsatz und Motor bleiben im Topf."),
        omitted=("The grommets, the 30 mm foot step and the scroll set seen through the glass.", "Die Gummifüsse, der 30-mm-Fussabsatz und der Scrollsatz hinter dem Glas."),
        thinElements=("The 30 mm stubs are drawn 40 mm thick.", "Die 30-mm-Stutzen sind 40 mm dick gezeichnet."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.2 mm, the pen of the smallest objects at this scale.", "Kontur 0,2 mm, der Stift der kleinsten Objekte in diesem Massstab."),
        overlays=("Shell, dome, stubs, terminal box and sight glass are separate cells.", "Mantel, Kappe, Stutzen, Klemmenkasten und Schauglas sind getrennte Zellen."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell")
    out["manga"] = lib.follow(CAT, SLUG, "manga")
    out["futuristic"] = lib.follow(CAT, SLUG, "futuristic", pen=0.08, of={"shaft": ["shaft", "shaft-1"], "scroll": ["scroll", "scroll-1"]})
    out["retro"] = lib.follow(CAT, SLUG, "retro", pen=0.00036)  # the 1:200 pen of this rendition thinned as the registry thins it
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["realistic", "styled"]
    if "realistic" in what:
        print(SLUG, "realistic", realistic())
    if "styled" in what:
        for style, count in styled().items():
            print(SLUG, style, count)

