"""🧰️ glass-balustrade at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "glass-balustrade"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18})
    steel = "steel"
    # elevation (the section across the run): the inverted-T shoe, the glass as one 0.1 mm line, the handrail tube
    d.shape("elevation", "shoe-block", "shoe", 2, 0.35, steel, "clamp-steel", {"kind": "poly", "points": [[0.0, -0.15], [0.0, 0.15], [0.015, 0.15], [0.015, 0.03575], [0.125, 0.03575], [0.125, -0.03575], [0.015, -0.03575], [0.015, -0.15]], "closed": True})
    d.shape("elevation", "glass-line", "panel", 3, 0.92, "glass", "panel-glass", {"kind": "poly", "points": [[0.05, 0.0], [0.9828, 0.0]], "closed": False}, role="glazing", filled=False)
    d.shape("elevation", "handrail-disc", "panel", 4, 0.35, steel, "handrail-steel", {"kind": "ellipse", "cx": 1.004, "cy": 0.0, "rx": 0.0212, "ry": 0.0212})
    # front (along the run, 2 m): shoe, pane and handrail as three bands
    d.shape("front", "shoe-front", "shoe", 2, 0.35, steel, "clamp-steel", {"kind": "rect", "x": -1.0, "y": 0.0, "w": 2.0, "h": 0.125})
    d.shape("front", "glass-front", "panel", 3, 0.92, "glass", "panel-glass", {"kind": "rect", "x": -1.0, "y": 0.125, "w": 2.0, "h": 0.9328}, role="glazing")
    d.shape("front", "handrail-front", "panel", 4, 0.35, steel, "handrail-steel", {"kind": "rect", "x": -1.0, "y": 1.0578, "w": 2.0, "h": 0.0424})
    # plan: the 300 mm base plate with the handrail over its middle (the clamp and the glass lie under the handrail)
    d.shape("plan", "shoe-plan", "shoe", 2, 0.35, steel, "clamp-steel", {"kind": "rect", "x": -0.15, "y": -1.0, "w": 0.3, "h": 2.0})
    d.shape("plan", "handrail-plan", "panel", 4, 0.35, steel, ["handrail-steel", "panel-glass"], {"kind": "rect", "x": -0.0212, "y": -1.0, "w": 0.0424, "h": 2.0})
    return d.write(lib.decisions(
        silhouette=("Across the run a base shoe, a hairline of glass and the handrail dot (0.6 x 2.2 mm on paper); along the run three bands 4 mm long.", "Quer zum Lauf ein Fussschuh, ein Haarstrich Glas und der Handlaufpunkt (0,6 x 2,2 mm auf Papier); längs drei 4 mm lange Bänder."),
        retained=("Height, run length, base-plate width, the glass as the thinnest printable line, the handrail on top.", "Höhe, Lauflänge, Fussplattenbreite, das Glas als dünnste druckbare Linie, der Handlauf obenauf."),
        merged=("Base plate and clamp are one shoe; both glass plies and the interlayer are one line; in the plan the clamp lies in the base plate.", "Fussplatte und Klemmprofil sind ein Schuh; beide Glasscheiben und die Folie sind eine Linie; im Grundriss liegt das Klemmprofil in der Fussplatte."),
        omitted=("The clamp outline in the plan (14 mm on each side of the handrail).", "Die Klemmprofilkontur im Grundriss (je 14 mm neben dem Handlauf)."),
        thinElements=("The 21.4 mm laminate is drawn with the 0.1 mm minimum stroke (50 mm at this scale); the 42 mm handrail is 0.085 mm plus its outline.", "Das 21,4-mm-Verbundglas ist mit dem 0,1-mm-Mindeststrich gezeichnet (50 mm in diesem Massstab); der 42-mm-Handlauf misst 0,085 mm plus Kontur."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm, glass 0.1 mm.", "Kontur 0,13 mm, Glas 0,1 mm."),
        overlays=("Shoe, glass and handrail are separate cells.", "Schuh, Glas und Handlauf sind getrennte Zellen."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell")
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

