"""🧰️ sorption-wheel at 1:500: the realistic drawing and the five styled drawings, typed by hand for this asset (run: python3 <this file> [realistic] [styled])."""
import importlib.util
import os
import sys

_spec = importlib.util.spec_from_file_location("b05_lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b05_lib.py"))
lib = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lib)

CAT, SLUG = "🏗️machinery", "sorption-wheel"


def realistic():
    d = lib.Real(CAT, SLUG, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25})
    zinc = "galvanised-steel"
    e = lambda *a, **k: d.shape("elevation", *a, **k)
    # elevation: both feet as one base, the drive (belt guard) and the motor in the corner under the wheel
    e("base", "casing", 5.0, 0.3, zinc, "casing", {"kind": "rect", "x": -0.17, "y": 0.0, "w": 0.34, "h": 0.05})
    e("belt-guard", "casing", 5.01, 0.4, zinc, "casing", {"kind": "rect", "x": 0.17, "y": 0.0, "w": 0.13, "h": 0.12})
    e("motor", "casing", 5.09, 0.2, "painted-steel", "motor", {"kind": "rect", "x": 0.22, "y": 0.0, "w": 0.07, "h": 0.07})
    # the casing ring as a disc of 620 mm, the rotor of 550 mm on it, the hot regeneration quarter and the cross beam
    e("casing", "casing", 5.02, 0.35, zinc, "casing", {"kind": "ellipse", "cx": 0.0, "cy": 0.31, "rx": 0.31, "ry": 0.31})
    e("disc", "rotor", 5.08, 0.6, "silica-gel", "disc", {"kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.275, "ry": 0.275})
    e("regen-sector", "seal", 5.1, 0.9, "silica-gel", "regen", {"kind": "poly", "points": [[0.03, 0.0], [0.194, -0.194], [0.254, -0.105], [0.275, 0.0], [0.254, 0.105], [0.194, 0.194]], "closed": True})
    e("beam", "casing", 5.11, 0.3, zinc, ["casing", "hub"], {"kind": "rect", "x": -0.02, "y": 0.03, "w": 0.04, "h": 0.56})
    # front and plan: the wheel on edge is a slab 220 mm thick; the motor stands 15 mm proud at the foot
    d.box("casing", "casing", (-0.31, 0.31, 0.0, 0.62, -0.11, 0.11), 0.35, zinc, ["casing", "disc", "regen", "hub"], views="fp")
    d.shape("front", "motor", "casing", 5.4, 0.2, "painted-steel", "motor", {"kind": "rect", "x": -0.09, "y": 0.0, "w": 0.1045, "h": 0.07})
    return d.write(lib.decisions(
        silhouette=("A wheel in its round casing with the bright regeneration quarter and the cross beam, the drive in the lower corner (1.2 x 1.2 mm on paper); on edge a slab 0.4 mm thick.", "Ein Rad in seinem runden Gehäuse mit dem hellen Regenerationsviertel und dem Querbalken, der Antrieb in der unteren Ecke (1,2 x 1,2 mm auf Papier); von der Kante eine 0,4 mm dicke Scheibe."),
        retained=("Diameter and thickness, casing ring around the rotor, the regeneration quarter, the beam and the motor.", "Durchmesser und Dicke, Gehäusering um den Rotor, das Regenerationsviertel, der Balken und der Motor."),
        merged=("Both feet are one base; belt guard is one block; the two beams and the two sector frames are the one beam; on edge the casing names every region.", "Beide Füsse sind ein Sockel; der Riemenschutz ist ein Block; die zwei Balken und die zwei Sektorrahmen sind der eine Balken; von der Kante nennt das Gehäuse jede Region."),
        omitted=("The 30 mm sector frame bars, the foot wedges and the hub.", "Die 30-mm-Stäbe des Sektorrahmens, die Fusskeile und die Nabe."),
        thinElements=("The 35 mm casing ring and the 40 mm beam (0.07 and 0.08 mm) carry the 0.15 mm outline.", "Der 35-mm-Gehäusering und der 40-mm-Balken (0,07 und 0,08 mm) tragen die 0,15-mm-Kontur."),
        hatching=("No hatch.", "Keine Schraffur."),
        styles=("Outline 0.15 mm.", "Kontur 0,15 mm."),
        overlays=("Casing, rotor disc, regeneration sector and motor are separate cells.", "Gehäuse, Rotorscheibe, Regenerationssektor und Motor sind getrennte Zellen."),
    ))


def styled():
    """The five styled drawings: the parts of each styled 1:500 body in the hand of its own 1:200 drawing (see `follow`); pens by the convention of the style at 1:500."""
    out = {}
    out["goofy"] = lib.follow(CAT, SLUG, "goofy", pen=0.04)  # small figure: 0.1 mm contour
    out["aquarell"] = lib.follow(CAT, SLUG, "aquarell")
    out["manga"] = lib.follow(CAT, SLUG, "manga")
    out["futuristic"] = lib.follow(CAT, SLUG, "futuristic", pen=0.08)
    out["retro"] = lib.follow(CAT, SLUG, "retro", pen=0.00052)  # the 1:200 pen of this rendition thinned as the registry thins it
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["realistic", "styled"]
    if "realistic" in what:
        print(SLUG, "realistic", realistic())
    if "styled" in what:
        for style, count in styled().items():
            print(SLUG, style, count)

