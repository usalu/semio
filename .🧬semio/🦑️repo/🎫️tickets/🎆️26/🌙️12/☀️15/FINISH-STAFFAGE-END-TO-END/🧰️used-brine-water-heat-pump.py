"""🧰️ used-brine-water-heat-pump at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "used-brine-water-heat-pump"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18})
    # the pallet as one slab 800 x 144 x 600 mm
    d.box("pallet", "pallet", (-0.4, 0.4, 0.0, 0.144, -0.3, 0.3), 0.55, "softwood", "pallet")
    # the unit: plinth, casing and everything inside it as one closed cabinet 700 x 1150 x 600 mm
    d.box("casing", "unit", (-0.35, 0.35, 0.144, 1.294, -0.3, 0.3), 0.86, "casing-panel", ["casing", "lining", "base-frame", "compressor", "evaporator", "condenser", "pumps", "controls"])
    # the two hose bundles that stand 126 mm out of the top, heating at the right, brine at the left
    d.box("hoses-heating", "unit", (-0.3, -0.1, 1.294, 1.42, -0.2365, -0.1615), 0.5, "stainless-hose", "heating-lines")
    d.box("hoses-brine", "unit", (-0.3, -0.1, 1.294, 1.42, 0.162, 0.237), 0.2, "armaflex", "brine-lines")
    return d.write(lib.decisions(
        silhouette=("The closed cabinet on its pallet with the two hose bundles standing out of the top (1.6 x 2.8 mm on paper).", "Der geschlossene Schrank auf seiner Palette mit den zwei Schlauchbündeln oben heraus (1,6 x 2,8 mm auf Papier)."),
        retained=("Overall width, height and depth, the pallet wider than the cabinet, the hoses at the back of the top.", "Gesamtbreite, -höhe und -tiefe, die Palette breiter als der Schrank, die Schläuche hinten auf dem Deckel."),
        merged=("Plinth, panels, lining, compressor, exchangers, pumps and controls are one cabinet that names all their regions; each hose pair is one bundle; the pallet is one slab.", "Sockel, Bleche, Dämmung, Verdichter, Übertrager, Pumpen und Regler sind ein Schrank, der alle ihre Regionen nennt; jedes Schlauchpaar ist ein Bündel; die Palette ist eine Platte."),
        omitted=("The open front with its inner parts, the pallet blocks and the chocks.", "Die offene Front mit ihren Innenteilen, die Palettenklötze und die Keile."),
        thinElements=("None; the 75 mm hose bundles are the thinnest parts.", "Keine; die 75-mm-Schlauchbündel sind die dünnsten Teile."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm.", "Kontur 0,13 mm."),
        overlays=("Cabinet, hose bundles and pallet are separate cells; the brine bundle is hidden behind the heating bundle in the elevation.", "Schrank, Schlauchbündel und Palette sind getrennte Zellen; das Solebündel liegt in der Ansicht hinter dem Heizungsbündel."),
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

