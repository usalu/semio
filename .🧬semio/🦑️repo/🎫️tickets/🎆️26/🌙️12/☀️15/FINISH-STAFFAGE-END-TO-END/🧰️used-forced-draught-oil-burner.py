"""🧰️ used-forced-draught-oil-burner at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "used-forced-draught-oil-burner"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18})
    hose = ["oil-hoses", "hose-fittings"]
    # the crate as one box 620 x 175 x 420 mm
    d.box("crate", "crate", (0.0, 0.62, 0.0, 0.175, -0.21, 0.21), 0.6, "pine", "crate")
    # the housing with motor, pump and flange as one block 278 x 240 x 334 mm that stands in the crate
    d.box("housing", "burner", (0.09, 0.368, 0.063, 0.303, -0.152, 0.182), 0.55, "housing-alu", ["housing", "motor", "pump", "flange", "gasket"])
    d.box("control-box", "burner", (0.095, 0.215, 0.303, 0.358, -0.065, 0.065), 0.22, "polyamide", "controls")
    # the blast tube, 89 mm, 142 mm out of the flange
    d.box("blast-tube", "burner", (0.368, 0.51, 0.1485, 0.2375, -0.0445, 0.0445), 0.42, "stainless-tube", ["blast-tube", "combustion-head"])
    # the two oil hoses as one 40 mm band along their bone (seen only when the burner is lifted out of the crate)
    d.shape("elevation", "hoses", "hoses", 5.146, 0.35, "braided-hose", hose, {"kind": "rect", "x": 0.0, "y": -0.02, "w": 0.362, "h": 0.04}, pen=0.2)
    d.shape("front", "hoses", "hoses", 5.52, 0.35, "braided-hose", hose, {"kind": "rect", "x": -0.146, "y": 0.07, "w": 0.04, "h": 0.06}, pen=0.2)
    d.shape("plan", "hoses", "hoses", 5.128, 0.35, "braided-hose", hose, {"kind": "rect", "x": 0.16, "y": -0.146, "w": 0.362, "h": 0.04}, pen=0.2)
    return d.write(lib.decisions(
        silhouette=("The burner block with its control box standing in the crate, the blast tube pointing forward (1.2 x 0.7 mm on paper).", "Der Brennerblock mit seinem Steuerkasten in der Kiste stehend, das Flammrohr nach vorn (1,2 x 0,7 mm auf Papier)."),
        retained=("Crate length, width and height, the block above the crate rim, the blast tube and the control box.", "Kistenlänge, -breite und -höhe, der Block über dem Kistenrand, das Flammrohr und der Steuerkasten."),
        merged=("Housing, motor, pump, flange and gasket are one block; the two hoses are one band; skids, tray and walls are one crate.", "Gehäuse, Motor, Pumpe, Flansch und Dichtung sind ein Block; die zwei Schläuche sind ein Band; Kufen, Boden und Wände sind eine Kiste."),
        omitted=("Ignition transformer, solenoid coil, air damper and the crate rim line.", "Zündtrafo, Magnetspule, Luftklappe und die Kistenrandlinie."),
        thinElements=("The 16 mm hoses are drawn as one 40 mm band with a 0.2 mm outline.", "Die 16-mm-Schläuche sind als ein 40-mm-Band mit 0,2 mm Kontur gezeichnet."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm, hoses 0.2 mm.", "Kontur 0,13 mm, Schläuche 0,2 mm."),
        overlays=("Crate, block, control box, blast tube and hoses are separate cells.", "Kiste, Block, Steuerkasten, Flammrohr und Schläuche sind getrennte Zellen."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    # the return hose was rebuilt thicker for 1:500 (18 mm tapering to 9 mm): its turned outline, typed like the 1:200 one
    RETURN = {"kind": "poly", "points": [[0.0, 0.0], [0.0, 0.018], [0.37, 0.009], [0.37, 0.0]], "closed": True, "solid": {"kind": "revolved", "axisBone": "hoses", "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell")
    out["manga"] = lib.follow(CAT, SLUG, "manga")
    out["futuristic"] = lib.follow(CAT, SLUG, "futuristic", pen=0.08, of={"nozzle": ["nozzle", "nozzle-1", "nozzle-2"]}, geometry={"return": RETURN})
    out["retro"] = lib.follow(CAT, SLUG, "retro", pen=0.0016)  # the 1:200 pen of this rendition thinned as the registry thins it
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["realistic", "styled"]
    if "realistic" in what:
        print(SLUG, "realistic", realistic())
    if "styled" in what:
        for style, count in styled().items():
            print(SLUG, style, count)

