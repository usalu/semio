"""🔥️ electric-fan-heater at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import os

_s = importlib.util.spec_from_file_location("b08_sheet", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_sheet.py")
sheet = importlib.util.module_from_spec(_s)
_s.loader.exec_module(sheet)
kit, T2 = sheet.kit, sheet.T2
P, E, W, C = kit.P, kit.E, kit.W, kit.C
PENS = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}


def R(x0, x1, y0, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def real(b):
    block = {"regions": ["casing", "top-cover", "intake", "control", "feet"], "material": "abs-cream"}
    grille = {"region": "grille", "material": "steel-mesh"}
    g = {
        "elevation": [
            P(b, "elevation", "handle", "body", 2.9, 0.75, R(-0.0375, 0.0375, 0.2, 0.31), region="casing", material="abs-cream"),
            P(b, "elevation", "block", "body", 3, 0.78, R(-0.098, 0.09, 0, 0.272), **block),
            P(b, "elevation", "outlet-grille", "body", 3.2, 0.2, R(0.06, 0.094, 0.06, 0.23), **grille),
        ],
        "front": [
            P(b, "front", "handle", "body", 2.9, 0.75, [[-0.073, 0.2], [0.073, 0.2], [0.073, 0.295], [0.058, 0.31], [-0.058, 0.31], [-0.073, 0.295]], region="casing", material="abs-cream"),
            P(b, "front", "block", "body", 3, 0.78, [[-0.114, 0], [0.114, 0], [0.114, 0.242], [0.084, 0.272], [-0.084, 0.272], [-0.114, 0.242]], **block),
            P(b, "front", "outlet-grille", "body", 3.2, 0.2, R(-0.094, 0.094, 0.06, 0.23), **grille),
        ],
        "plan": [
            P(b, "plan", "block", "body", 3, 0.78, R(-0.098, 0.09, -0.114, 0.114), **block),
            P(b, "plan", "outlet-grille", "body", 3.2, 0.2, R(0.06, 0.094, -0.094, 0.094), **grille),
            P(b, "plan", "handle", "body", 3.3, 0.75, R(-0.0375, 0.0375, -0.073, 0.073), region="casing", material="abs-cream"),
        ],
    }
    d = {
        "silhouette": T2("Side, 0.4 mm by 0.6 mm on paper: an upright block with the handle as a stub on top and the dark grille as its front edge. Front, 0.5 mm by 0.6 mm: the block with chamfered shoulders, the handle above, the grille as one dark field. Plan, 0.4 mm by 0.5 mm: the block with the grille edge ahead and the handle bar across.", "Seite, 0,4 mm auf 0,6 mm auf Papier: ein stehender Block mit dem Griff als Stummel obenauf und dem dunklen Gitter als Vorderkante. Vorderansicht, 0,5 mm auf 0,6 mm: der Block mit gefasten Schultern, der Griff darüber, das Gitter als ein dunkles Feld. Grundriss, 0,4 mm auf 0,5 mm: der Block mit der Gitterkante vorn und dem Griffbalken quer."),
        "retained": T2("Height 0.31 m with the handle, block 0.19 x 0.23 m and 0.272 m high, the chamfered shoulders of the front view, the dark outlet grille.", "Höhe 0,31 m mit Griff, Block 0,19 x 0,23 m und 0,272 m hoch, die gefasten Schultern der Vorderansicht, das dunkle Auslassgitter."),
        "merged": T2("Casing, top cover, intake panel, control dial and feet are one block; the grille is one field 34 mm deep in the side view instead of its 4 mm proud edge.", "Gehäuse, Deckel, Ansaugblende, Drehknopf und Füße sind ein Block; das Gitter ist in der Seitenansicht ein 34 mm tiefes Feld statt seiner 4 mm vorstehenden Kante."),
        "omitted": T2("Grille bars, intake slots, dial, feet, cable and the fan behind the grille.", "Gitterstäbe, Ansaugschlitze, Drehknopf, Füße, Kabel und der Lüfter hinter dem Gitter."),
        "thinElements": T2("The grille edge is widened from 4 mm to a 34 mm field (0.07 mm) so it prints with its 0.18 mm line; the handle stub is 75 mm wide (0.15 mm).", "Die Gitterkante ist von 4 mm auf ein 34 mm tiefes Feld (0,07 mm) verbreitert, damit sie mit ihrer Linie von 0,18 mm druckt; der Griffstummel ist 75 mm breit (0,15 mm)."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Block 0.78, handle 0.75, grille 0.2; one body pen of 0.18 mm.", "Block 0,78, Griff 0,75, Gitter 0,2; ein Körperstift von 0,18 mm."),
        "overlays": T2("The block lists casing, top cover, intake, control and feet as merged regions; the grille field draws the grille region.", "Der Block führt Gehäuse, Deckel, Ansaugung, Bedienung und Füße als zusammengeführte Regionen; das Gitterfeld zeichnet die Region Gitter."),
    }
    return sheet.representation(dict(PENS), g, d)


def styled(b):
    out = {}
    # ---- goofy, "the confetti": a cream pill on a shade foot, its side a grey sea with a sunflower coil between two sky guards
    g = sheet.Draw(b, pen=0.04)
    g.mass("foot", "body", 0.4, "shade", (-0.082, 0.082), (0, 0.018), (-0.092, 0.095), "cc-")
    g.mass("shell", "body", 0.95, "cream", (-0.098, 0.095), (0.012, 0.307), (-0.113, 0.113), "cce")
    g.mass("grille-sea", "body", 0.4, "shade", (-0.077, 0.077), (0.053, 0.243), (-0.12, -0.1), "e--")
    g.mass("coil", "body", 0.85, "sunflower", (-0.066, 0.066), (0.07, 0.224), (-0.124, -0.116), "e--")
    g.mass("guard-0", "body", 0.7, "sky", (-0.069, -0.049), (0.059, 0.234), (-0.132, -0.112), "c--")
    g.mass("guard-1", "body", 0.7, "sky", (0.049, 0.069), (0.059, 0.234), (-0.132, -0.112), "c--")
    g.mass("guards", "body", 0.7, "sky", (-0.069, 0.069), (0.059, 0.234), (-0.132, -0.112), "-cc")
    g.mass("dial", "knob", 0.5, "cherry", (0.026, 0.078), (0.086, 0.138), (-0.134, -0.09), "e--")
    out["goofy"] = g.done(
        T2("A cream pill of a heater with a sunflower coil glowing between two sky-blue guards and a cherry dial.", "Eine cremefarbene Heizlüfter-Pille mit sonnengelber Wendel zwischen zwei himmelblauen Bügeln und einem kirschroten Drehknopf."),
        T2("Extents of the styled body: 0.307 m high, 0.193 m long, the guards 19 mm proud of the side; pen of 0.04 mm on every shape.", "Maße des Stilkörpers: 0,307 m hoch, 0,193 m lang, die Bügel 19 mm vor der Seite; Stift von 0,04 mm auf jeder Form."),
        T2("Capsules and ellipses only; the two guards read as one bar in front view and plan.", "Nur Kapseln und Ellipsen; die zwei Bügel lesen sich in Vorderansicht und Grundriss als ein Balken."),
        T2("The spindle and the cream index of the dial.", "Die Spindel und der cremefarbene Zeiger des Drehknopfs."),
    )
    # ---- aquarell: one ochre wash, a sepia handle, the grey inlet as second wash in front, one sienna drop, the blue dash
    g = sheet.Draw(b)
    g.mass("heater-shell", "body", 0.88, "yellow-ochre-pale", (-0.097, 0.096), (0, 0.269), (-0.113, 0.113), "www", sway=(3, 1, 2, 4, 2, 3, 1, 2))
    g.mass("carry-handle", "body", 0.4, "sepia", (-0.009, 0.009), (0.263, 0.31), (-0.07, 0.07), "www", sway=(1, 0, 1, 1, 0, 1, 1, 0))
    g.mass("inlet-shadow", "body", 0.75, "neutral-tint", (0.08, 0.095), (0.057, 0.232), (-0.096, 0.096), "-w-", sway=(4, 2, 3, 5, 2, 4, 3, 2))
    g.mass("selector", "knob", 0.4, "sepia", (-0.022, 0.022), (0.162, 0.208), (-0.126, -0.11), "www", sway=(1, 1, 0, 1, 1, 0, 1, 1))
    g.mass("warm-drop", "body", 0.55, "burnt-sienna", (0.05, 0.088), (0.028, 0.09), (-0.1, -0.045), "www", role="texture", lift=(1, 1, 1), sway=(2, 1, 2, 1, 2, 1, 2, 1))
    g.dash("body", (-0.02, 0.19), -0.06, (-0.16, 0.05))
    out["aquarell"] = g.done(
        T2("An ochre blot with a sepia handle and one drop of burnt sienna where the warmth leaves.", "Ein ockerfarbener Fleck mit sepiafarbenem Griff und einem Tropfen gebrannter Siena, wo die Wärme austritt."),
        T2("Envelope of the styled body, 0.31 m high and 0.23 m wide; each wash is pulled in by 0 to 5 mm at its eight brush points.", "Hülle des Stilkörpers, 0,31 m hoch und 0,23 m breit; jede Lasur ist an ihren acht Pinselpunkten um 0 bis 5 mm eingezogen."),
        T2("Shell one wash; the grille slats and inlet shadow one grey wash in the front view; the selector a sepia dab on the side.", "Gehäuse eine Lasur; Gitterlamellen und Einlassschatten eine graue Lasur in der Vorderansicht; der Wahlschalter ein Sepiatupfer an der Seite."),
        T2("The blue of the fan motor, the single slats, every pencil line.", "Das Blau des Lüftermotors, die einzelnen Lamellen, jede Bleistiftlinie."),
    )
    # ---- manga, "the sign": a white box on a black foot with a black shadow plane on the far side
    g = sheet.Draw(b)
    g.mass("shell", "body", 0.97, "white", (-0.098, 0.094), (0.009, 0.31), (-0.118, 0.11), "rrr")
    g.mass("foot", "body", 0.04, "black", (-0.08, 0.08), (0, 0.011), (-0.101, 0.079), "rr-")
    g.poly("elevation", "shadow", "body", 6, 0.04, "black", [[0.012, 0.009], [0.094, 0.009], [0.094, 0.31], [0.046, 0.31]])
    g.poly("front", "shadow", "body", 6, 0.04, "black", [[0.03, 0.009], [0.11, 0.009], [0.11, 0.31], [0.064, 0.31]])
    g.poly("plan", "shadow", "body", 6, 0.04, "black", [[0.03, 0.11], [0.094, 0.11], [0.094, -0.118], [0.062, -0.118]])
    out["manga"] = g.done(
        T2("A white box with one black shadow plane, on a black foot line.", "Ein weißer Kasten mit einer schwarzen Schattenfläche, auf einer schwarzen Fußlinie."),
        T2("Extents of the styled body; the shadow plane takes the third away from the light and tapers upwards.", "Maße des Stilkörpers; die Schattenfläche nimmt das lichtabgewandte Drittel ein und verjüngt sich nach oben."),
        T2("Shell and grille bars are the white light plane; outlet tone, dial and blower merge into the black plane.", "Gehäuse und Gitterstäbe sind die weiße Lichtfläche; Auslassraster, Drehknopf und Gebläse gehen in der schwarzen Fläche auf."),
        T2("Screentone, the three grille bars, glints.", "Rasterfolie, die drei Gitterstäbe, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": one chamfered hull plate with a navy grip, the cyan dial as its one light
    g = sheet.Draw(b, pen=0.07)
    g.mass("thermal-shell", "body", 0.26, "hull", (-0.098, 0.094), (0, 0.253), (-0.114, 0.114), "hhh", cut=0.03)
    g.mass("grip", "body", 0.14, "hull-deep", (-0.044, 0.034), (0.244, 0.31), (-0.09, 0.09), "hhr", cut=0.012)
    g.mass("intake", "body", 0.5, "visor", (-0.098, -0.081), (0.064, 0.219), (-0.09, 0.09), "r-r")
    g.mass("dial", "knob", 0.8, "cyan", (-0.026, 0.023), (0.161, 0.211), (-0.114, -0.111), "h--", cut=0.012)
    g.mass("vortex", "body", 0.8, "cyan", (-0.061, -0.019), (0.084, 0.205), (-0.056, 0.058), "-h-", cut=0.025, lift=(0, 2, 0))
    out["futuristic"] = g.done(
        T2("A chamfered navy hull with a deep grip on top; the cyan dial on the side and the cyan vortex in front are its light.", "Ein gefaster marineblauer Rumpf mit tiefem Griff obenauf; der cyanfarbene Regler an der Seite und der cyanfarbene Wirbel vorn sind sein Licht."),
        T2("Extents of the styled body; chamfers of 30 mm on the hull and 12 mm on the grip; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 30 mm am Rumpf und 12 mm am Griff; Stift von 0,07 mm."),
        T2("Two to four plates per view, all of role body; one cyan plate per view, none in plan.", "Zwei bis vier Platten je Ansicht, alle in der Rolle Körper; eine cyanfarbene Platte je Ansicht, keine im Grundriss."),
        T2("The lifted grip face, seams and scanlines.", "Die aufgehellte Grifffläche, Fugen und Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": cream case under a mustard cap with an orange arch, teal inlet and orange outlet at the ends
    g = sheet.Draw(b, pen=0.002)
    g.mass("feet", "body", 0.15, "brown-black", (-0.076, 0.073), (0, 0.019), (-0.09, 0.09), "rr-")
    g.mass("case", "body", 0.93, "cream", (-0.084, 0.082), (0.016, 0.232), (-0.114, 0.114), "rrr")
    g.mass("inlet", "body", 0.4, "teal-flat", (-0.098, -0.084), (0.049, 0.229), (-0.093, 0.093), "r-r")
    g.mass("outlet", "body", 0.5, "burnt-orange-flat", (0.08, 0.094), (0.056, 0.234), (-0.096, 0.096), "rrr")
    g.poly("elevation", "cap", "body", 5.5, 0.68, "mustard-flat", [[-0.086, 0.227], [0.081, 0.227], [0.069, 0.272], [-0.073, 0.272]])
    g.poly("front", "cap", "body", 5.5, 0.68, "mustard-flat", [[-0.112, 0.227], [0.112, 0.227], [0.103, 0.272], [-0.102, 0.272]])
    g.mass("cap", "body", 0.68, "mustard-flat", (-0.086, 0.081), (0.227, 0.272), (-0.112, 0.112), "--r")
    g.mass("carry-arch", "body", 0.5, "burnt-orange-flat", (-0.008, 0.008), (0.268, 0.31), (-0.072, 0.072), "rrr")
    out["retro"] = g.done(
        T2("A cream case under a tapered mustard cap with an orange carrying arch, on brown-black feet.", "Ein cremefarbenes Gehäuse unter einer verjüngten senfgelben Haube mit orangem Tragbügel, auf braunschwarzen Füßen."),
        T2("Extents of the styled body; the cap tapers by 12 mm per side; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; die Haube verjüngt sich um 12 mm je Seite; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Straight cuts; the teal inlet and the orange outlet are end strips of the side view, the outlet a panel in front.", "Gerade Schnitte; der petrolfarbene Einlass und der orange Auslass sind Endstreifen der Seitenansicht, der Auslass ein Feld in der Vorderansicht."),
        T2("Mesh, louvres, impeller and cord grommet.", "Gitter, Lamellen, Laufrad und Kabeltülle."),
    )
    return out


if __name__ == "__main__":
    sheet.run("electric-fan-heater", real, styled)
