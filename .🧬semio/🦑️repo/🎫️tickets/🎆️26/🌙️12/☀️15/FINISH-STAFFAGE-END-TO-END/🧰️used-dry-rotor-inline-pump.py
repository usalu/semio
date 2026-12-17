"""🧰️ used-dry-rotor-inline-pump at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🧱️components", "used-dry-rotor-inline-pump"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18})
    cast, alu = "cast-iron", "painted-aluminium"
    # the pallet as one slab 800 x 144 x 600 mm
    d.box("pallet", "pallet", (0.0, 0.8, 0.0, 0.144, -0.3, 0.3), 0.6, "softwood", "pallet")
    # the pipe run: both necks and flanges (with their blanking plates) as one bar 420 mm long, 200 mm thick
    d.box("flanges", "pump", (0.19, 0.61, 0.204, 0.392, -0.1, 0.1), 0.28, cast, ["casing", "blanking-plates"], views="ep")
    d.shape("front", "flanges", "pump", 5.61, 0.28, cast, ["casing", "blanking-plates"], {"kind": "ellipse", "cx": 0.0, "cy": 0.304, "rx": 0.1, "ry": 0.1})
    # the volute, a drum of 276 mm standing 248 mm high
    d.box("volute", "pump", (0.262, 0.538, 0.144, 0.392, -0.138, 0.138), 0.32, cast, "casing", views="ef")
    d.shape("plan", "volute", "pump", 5.392, 0.32, cast, "casing", {"kind": "ellipse", "cx": 0.4, "cy": 0.0, "rx": 0.138, "ry": 0.138})
    # lantern, then motor and fan cowl as one cylinder of 200 mm up to 920 mm
    d.box("lantern", "pump", (0.315, 0.485, 0.392, 0.506, -0.085, 0.085), 0.36, cast, "lantern", views="ef")
    d.box("motor", "pump", (0.3, 0.5, 0.506, 0.92, -0.1, 0.1), 0.5, alu, ["motor", "fan-cowl"], views="ef")
    d.shape("plan", "motor", "pump", 5.92, 0.5, alu, ["motor", "fan-cowl", "lantern"], {"kind": "ellipse", "cx": 0.4, "cy": 0.0, "rx": 0.1, "ry": 0.1})
    # the terminal box, 120 mm, on the right side of the motor
    d.box("terminal-box", "pump", (0.34, 0.46, 0.6, 0.72, -0.165, -0.085), 0.46, alu, "terminal-box")
    return d.write(lib.decisions(
        silhouette=("The upright motor on the volute with the flanged pipe run across, on its pallet (1.6 x 1.8 mm on paper).", "Der stehende Motor auf dem Spiralgehäuse mit dem geflanschten Rohrstrang quer, auf seiner Palette (1,6 x 1,8 mm auf Papier)."),
        retained=("Overall height, the 420 mm flange-to-flange length, the volute wider than the motor, the terminal box at the side.", "Gesamthöhe, die 420 mm Baulänge von Flansch zu Flansch, das Gehäuse breiter als der Motor, der Klemmenkasten an der Seite."),
        merged=("Necks, flanges and blanking plates are one bar; motor flange, motor and fan cowl are one cylinder; the pallet is one slab.", "Stutzen, Flansche und Blinddeckel sind ein Balken; Motorflansch, Motor und Lüfterhaube sind ein Zylinder; die Palette ist eine Platte."),
        omitted=("The foot, the chocks, the cooling fins and the 25 mm step of the motor flange.", "Der Fuss, die Keile, die Kühlrippen und der 25-mm-Absatz des Motorflansches."),
        thinElements=("None; the visible flange ends are 72 mm.", "Keine; die sichtbaren Flanschenden messen 72 mm."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.13 mm.", "Kontur 0,13 mm."),
        overlays=("Casing, lantern, motor, terminal box and pallet are separate cells; the blanking plates share the flange bar.", "Gehäuse, Laterne, Motor, Klemmenkasten und Palette sind getrennte Zellen; die Blinddeckel teilen den Flanschbalken."),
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

