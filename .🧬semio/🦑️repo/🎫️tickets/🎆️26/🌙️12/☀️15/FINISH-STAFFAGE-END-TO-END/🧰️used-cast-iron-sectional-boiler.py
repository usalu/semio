"""🧰️ used-cast-iron-sectional-boiler at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "used-cast-iron-sectional-boiler"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18})
    # the two bearers, 100 x 100 mm, 1 m long, 440 mm apart (the far one is hidden in the elevation)
    d.box("bearer-right", "bearers", (-0.02, 0.98, 0.0, 0.1, -0.27, -0.17), 0.62, "softwood", "bearers")
    d.box("bearer-left", "bearers", (-0.02, 0.98, 0.0, 0.1, 0.17, 0.27), 0.62, "softwood", "bearers", views="fp")
    # the block: base frame, jacket, stubs and the low cleaning cover are one mass 800 x 850 x 620 mm
    d.box("jacket", "boiler", (0.1, 0.9, 0.1, 0.95, -0.31, 0.31), 0.74, "painted-steel", ["jacket", "steelwork", "stubs"])
    d.box("control-panel", "boiler", (0.7, 0.9, 0.95, 1.05, -0.3, 0.3), 0.5, "painted-steel", "control-panel")
    # burner door with its blanking plate: the 75 mm boss that stands out of the front
    d.box("burner-door", "boiler", (0.9, 0.975, 0.52, 0.88, -0.2, 0.2), 0.3, "cast-iron", ["doors", "blanking-plate"])
    # flue spigot, 150 mm, out of the back (hidden behind the block in the front view)
    d.box("flue-spigot", "boiler", (-0.03, 0.1, 0.705, 0.855, -0.075, 0.075), 0.34, "flue-steel", "flue-spigot", views="ep")
    return d.write(lib.decisions(
        silhouette=("The boiler block with the control panel on top, the burner-door boss in front and the flue spigot at the back, on its two bearers (2.0 x 2.1 mm on paper).", "Der Kesselblock mit dem Schaltfeld obenauf, dem Brennertürstutzen vorn und dem Abgasstutzen hinten, auf seinen zwei Kanthölzern (2,0 x 2,1 mm auf Papier)."),
        retained=("Overall length, height and depth, the bearers apart, the door boss and the spigot as the two ends.", "Gesamtlänge, -höhe und -tiefe, die Kanthölzer getrennt, Türstutzen und Abgasstutzen als die beiden Enden."),
        merged=("Base frame, jacket, capped stubs and cleaning cover are the block; burner door and blanking plate are one boss.", "Grundrahmen, Mantel, verschlossene Stutzen und Putzdeckel sind der Block; Brennertür und Blinddeckel sind ein Stutzen."),
        omitted=("The 30 mm cleaning cover, the 52 mm stubs and the 50 mm base channels (0.06 to 0.1 mm on paper).", "Der 30-mm-Putzdeckel, die 52-mm-Stutzen und die 50-mm-Grundprofile (0,06 bis 0,1 mm auf Papier)."),
        thinElements=("None; the thinnest drawn part is the 75 mm door boss.", "Keine; das dünnste gezeichnete Teil ist der 75-mm-Türstutzen."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm.", "Kontur 0,13 mm."),
        overlays=("Block, control panel, door, spigot and bearers are separate cells.", "Block, Schaltfeld, Tür, Stutzen und Kanthölzer sind getrennte Zellen."),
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

