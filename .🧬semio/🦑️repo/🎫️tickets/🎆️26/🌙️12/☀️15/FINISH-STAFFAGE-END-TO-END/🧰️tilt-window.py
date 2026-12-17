"""🧰️ tilt-window at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "tilt-window"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18})
    wood, frame = "timber", "frame-timber"
    # elevation (through the wall): the 300 mm deep frame, sill and head as its ends, the sash as two rails and the pane as one line
    d.shape("elevation", "jamb-profile", "sill", 0.5, 0.75, wood, frame, {"kind": "rect", "x": 0.0, "y": -0.05, "w": 0.3, "h": 1.324})
    d.shape("elevation", "sill", "sill", 1, 0.6, wood, "frame-sill", {"kind": "rect", "x": 0.0, "y": -0.05, "w": 0.3, "h": 0.05})
    d.shape("elevation", "head", "sill", 1, 0.6, wood, frame, {"kind": "rect", "x": 0.0, "y": 1.224, "w": 0.3, "h": 0.05})
    d.shape("elevation", "rail-bottom", "sash", 3, 0.6, wood, frame, {"kind": "rect", "x": 0.004, "y": -0.098, "w": 0.08, "h": 0.09})
    d.shape("elevation", "rail-top", "sash", 3, 0.6, wood, frame, {"kind": "rect", "x": 1.134, "y": -0.098, "w": 0.07, "h": 0.09})
    d.shape("elevation", "glass", "sash", 4, 0.92, "glass", ["pane-glass", "pane-edge"], {"kind": "poly", "points": [[0.084, -0.046], [1.134, -0.046]], "closed": False}, role="glazing", filled=False)
    # front (the window in the wall): sill, head and jambs around the sash frame and the pane, both carried by the tilting sash
    d.shape("front", "sill", "sill", 1, 0.6, wood, "frame-sill", {"kind": "rect", "x": -0.4, "y": 0.0, "w": 0.8, "h": 0.08})
    d.shape("front", "head", "sill", 1, 0.6, wood, frame, {"kind": "rect", "x": -0.4, "y": 1.244, "w": 0.8, "h": 0.08})
    d.shape("front", "jamb-left", "sill", 2, 0.6, wood, frame, {"kind": "rect", "x": 0.37, "y": 0.0, "w": 0.08, "h": 1.324})
    d.shape("front", "jamb-right", "sill", 2, 0.6, wood, frame, {"kind": "rect", "x": -0.45, "y": 0.0, "w": 0.08, "h": 1.324})
    d.shape("front", "sash-frame", "sash", 3, 0.66, wood, frame, {"kind": "rect", "x": 0.004, "y": -0.098, "w": 1.2, "h": 0.09, "solid": {"kind": "extruded", "z0": -0.388, "z1": 0.388, "sweep": "w"}})
    d.shape("front", "pane", "sash", 3.5, 0.9, "glass", ["pane-glass", "pane-edge"], {"kind": "rect", "x": 0.084, "y": -0.058, "w": 1.05, "h": 0.024, "solid": {"kind": "extruded", "z0": -0.318, "z1": 0.318, "sweep": "w"}}, role="glazing")
    # plan: the head between the two jambs covers sill and sash
    d.shape("plan", "sill", "sill", 1, 0.6, wood, "frame-sill", {"kind": "rect", "x": -0.15, "y": -0.4, "w": 0.3, "h": 0.8})
    d.shape("plan", "jamb-left", "sill", 2, 0.6, wood, frame, {"kind": "rect", "x": -0.15, "y": 0.4, "w": 0.3, "h": 0.05})
    d.shape("plan", "jamb-right", "sill", 2, 0.6, wood, frame, {"kind": "rect", "x": -0.15, "y": -0.45, "w": 0.3, "h": 0.05})
    d.shape("plan", "head", "sill", 6, 0.6, wood, frame, {"kind": "rect", "x": -0.15, "y": -0.4, "w": 0.3, "h": 0.8})
    return d.write(lib.decisions(
        silhouette=("Through the wall a deep frame with the sash as two rails and a hairline pane (0.6 x 2.6 mm on paper); in the wall a frame 1.8 x 2.6 mm around the pane.", "Durch die Wand ein tiefer Rahmen mit dem Flügel als zwei Riegeln und einer Haarlinie Glas (0,6 x 2,6 mm auf Papier); in der Wand ein Rahmen 1,8 x 2,6 mm um die Scheibe."),
        retained=("Frame depth, height and width, the tilting sash on the sill hinge, the pane.", "Rahmentiefe, -höhe und -breite, der kippende Flügel am unteren Band, die Scheibe."),
        merged=("Both panes and the edge seal are one line or one field; stiles and rails are one sash frame in the front view.", "Beide Scheiben und der Randverbund sind eine Linie oder ein Feld; Schenkel und Riegel sind in der Vorderansicht ein Flügelrahmen."),
        omitted=("Stays, hinge barrels, weather bar and the drip groove of the sill.", "Scheren, Bandrollen, Wetterschenkel und die Wassernase der Fensterbank."),
        thinElements=("The 24 mm glazing unit is drawn with the 0.1 mm minimum stroke; the 50 mm sill and head are 0.1 mm plus outline.", "Das 24-mm-Isolierglas ist mit dem 0,1-mm-Mindeststrich gezeichnet; die 50-mm-Bank und der Sturz messen 0,1 mm plus Kontur."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm, glass 0.1 mm.", "Kontur 0,13 mm, Glas 0,1 mm."),
        overlays=("Frame, sill and pane are separate cells; the pane names glass and edge zone.", "Rahmen, Bank und Scheibe sind getrennte Zellen; die Scheibe nennt Glas und Randzone."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell")
    out["manga"] = lib.follow(CAT, SLUG, "manga")
    out["futuristic"] = lib.follow(CAT, SLUG, "futuristic", pen=0.08)
    out["retro"] = lib.follow(CAT, SLUG, "retro", pen=0.002)  # the 1:200 pen of this rendition thinned as the registry thins it
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["realistic", "styled"]
    if "realistic" in what:
        print(SLUG, "realistic", realistic())
    if "styled" in what:
        for style, count in styled().items():
            print(SLUG, style, count)

