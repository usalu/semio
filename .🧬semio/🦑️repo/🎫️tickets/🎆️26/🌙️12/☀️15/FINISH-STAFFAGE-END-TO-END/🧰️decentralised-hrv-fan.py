"""🌬️ decentralised-hrv-fan at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import math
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
    cas = {"region": "casing", "material": "abs-plastic"}
    g = {
        "elevation": [
            P(b, "elevation", "plate", "plate", 3, 0.88, R(-0.13, 0.13, -0.13, 0.13), **cas),
            E(b, "elevation", "ring", "ring", 3.05, 0.7, 0, 0, 0.098, 0.098, **cas),
            E(b, "elevation", "core-disc", "core", 3.2, 0.62, 0, 0, 0.08, 0.08, region="core", material="ceramic-honeycomb"),
            E(b, "elevation", "rotor-disc", "rotor", 3.4, 0.55, 0, 0, 0.045, 0.045, regions=["blades", "hub"], material="motor-housing"),
        ],
        "front": [
            P(b, "front", "ring", "ring", 3, 0.8, R(-0.12, 0.12, -0.098, 0.098), **cas),
            P(b, "front", "plate", "plate", 3.05, 0.88, R(-0.12, -0.1, -0.13, 0.13), **cas),
        ],
        "plan": [
            P(b, "plan", "ring", "ring", 3, 0.8, R(-0.098, 0.098, -0.12, 0.12), **cas),
            P(b, "plan", "plate", "plate", 3.05, 0.88, R(-0.13, 0.13, -0.12, -0.1), **cas),
        ],
    }
    d = {
        "silhouette": T2("Side (the room face), 0.5 mm square on paper: the square cover plate with the ring of the wall tube, the ceramic core and the rotor as three discs in it. Front and plan, 0.5 mm by 0.5 mm: the tube as one bar with the plate as a line across its room end.", "Seite (die Raumseite), 0,5 mm im Quadrat auf Papier: die quadratische Abdeckplatte mit dem Ring des Wandrohrs, dem Keramikkern und dem Rotor als drei Scheiben darin. Vorderansicht und Grundriss, 0,5 mm auf 0,5 mm: das Rohr als ein Balken mit der Platte als Linie quer vor seinem Raumende."),
        "retained": T2("Plate 0.26 m square, tube 196 mm across and 0.24 m long, core 160 mm, the concentric order plate, ring, core, rotor.", "Platte 0,26 m im Quadrat, Rohr 196 mm im Durchmesser und 0,24 m lang, Kern 160 mm, die konzentrische Folge Platte, Ring, Kern, Rotor."),
        "merged": T2("Sleeve, housing and liner are one tube; the three blades and the hub are one rotor disc of 90 mm; strut and stator join the tube.", "Hülse, Gehäuse und Auskleidung sind ein Rohr; die drei Schaufeln und die Nabe sind eine Rotorscheibe von 90 mm; Strebe und Stator gehen im Rohr auf."),
        "omitted": T2("Blade outlines, strut, stator, screw bosses, honeycomb cells and the shaft section of the front view and plan.", "Schaufelumrisse, Strebe, Stator, Schraubdome, Wabenzellen und der Wellenschnitt von Vorderansicht und Grundriss."),
        "thinElements": T2("The plate is 20 mm thick (0.04 mm) and prints as its 0.18 mm line; the rotor disc of 90 mm (0.18 mm) is the smallest drawn form.", "Die Platte ist 20 mm dick (0,04 mm) und druckt als ihre Linie von 0,18 mm; die Rotorscheibe von 90 mm (0,18 mm) ist die kleinste gezeichnete Form."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Plate 0.88, ring 0.7 (0.8 from the side), core 0.62, rotor 0.55; one body pen of 0.18 mm.", "Platte 0,88, Ring 0,7 (seitlich 0,8), Kern 0,62, Rotor 0,55; ein Körperstift von 0,18 mm."),
        "overlays": T2("Plate and ring draw the casing, the core disc the core, the rotor disc blades and hub as merged regions.", "Platte und Ring zeichnen das Gehäuse, die Kernscheibe den Kern, die Rotorscheibe Schaufeln und Nabe als zusammengeführte Regionen."),
    }
    return sheet.representation(dict(PENS), g, d)


def styled(b):
    out = {}
    ring5 = lambda r, a0: [(round(r * math.cos(math.radians(a0 + 72 * i)), 4), round(r * math.sin(math.radians(a0 + 72 * i)), 4)) for i in range(5)]
    # ---- goofy, "the confetti": a cream button with a grey ring, a sunflower core and five sky dots around a cherry hub
    g = sheet.Draw(b, pen=0.04)
    g.mass("tray", "plate", 0.95, "cream", (-0.13, 0.13), (-0.13, 0.13), (0.085, 0.107), "ecc")
    g.mass("sleeve", "ring", 0.4, "shade", (-0.103, 0.103), (-0.103, 0.103), (-0.112, 0.12), "ecc")
    g.mass("clay", "core", 0.85, "sunflower", (-0.092, 0.092), (-0.092, 0.092), (-0.113, -0.105), "e--")
    for i, (x, y) in enumerate(ring5(0.062, 20)):
        g.ell("elevation", f"blade-{i}", "rotor", 5.6 + 0.01 * i, 0.7, "sky", x, y, 0.03, 0.03)
    g.mass("blades", "rotor", 0.7, "sky", (-0.097, 0.088), (-0.092, 0.096), (-0.134, -0.086), "-cc")
    g.mass("hub", "rotor", 0.5, "cherry", (-0.03, 0.03), (-0.03, 0.03), (-0.12, -0.104), "e--", lift=(0.3, 0, 0))
    out["goofy"] = g.done(
        T2("A cream button with a grey ring, a sunflower core and five sky-blue dots circling a cherry hub.", "Ein cremefarbener Knopf mit grauem Ring, sonnengelbem Kern und fünf himmelblauen Punkten um eine kirschrote Nabe."),
        T2("Extents of the styled body: 0.26 m across, 0.254 m deep with the blades 14 mm proud; pen of 0.04 mm.", "Maße des Stilkörpers: 0,26 m im Durchmesser, 0,254 m tief mit 14 mm vorstehenden Schaufeln; Stift von 0,04 mm."),
        T2("Ellipses and capsules only; each blade is one dot of 60 mm, the five read as one bar from the side.", "Nur Ellipsen und Kapseln; jede Schaufel ist ein Punkt von 60 mm, die fünf lesen sich von der Seite als ein Balken."),
        T2("Blade sweep, struts.", "Schaufelschwung, Streben."),
    )
    # ---- aquarell: a paper tray, a pale sienna ceramic wash, sepia lip and blue rotor behind, one sienna drop
    g = sheet.Draw(b)
    g.mass("face-tray", "plate", 0.96, "paper", (-0.13, 0.13), (-0.13, 0.13), (-0.013, 0.003), "www", sway=(2, 1, 3, 2, 1, 2, 3, 1))
    g.mass("ceramic-cartridge", "core", 0.8, "burnt-sienna-pale", (-0.101, 0.101), (-0.102, 0.102), (-0.12, 0.03), "www", sway=(6, 4, 7, 5, 6, 4, 5, 7))
    g.mass("foam-lip", "ring", 0.4, "sepia", (-0.116, 0.116), (-0.113, 0.113), (0.059, 0.083), "-ww", sway=(3, 2, 2, 3, 2, 3, 2, 2))
    g.mass("swept-blades", "rotor", 0.75, "shadow-blue", (-0.099, 0.086), (-0.092, 0.096), (0.068, 0.12), "-ww", sway=(4, 3, 5, 3, 4, 3, 5, 4))
    g.mass("warm-drop", "core", 0.55, "burnt-sienna", (0.03, 0.078), (-0.08, -0.03), (-0.118, -0.07), "www", role="texture", lift=(1, 1, 1), sway=(2, 1, 2, 1, 2, 1, 2, 1))
    out["aquarell"] = g.done(
        T2("A reserved paper square holding a pale sienna blot of ceramic, with one drop of full sienna low on the right.", "Ein ausgespartes Papierquadrat mit einem blassen Sienafleck Keramik, darin unten rechts ein Tropfen volle Siena."),
        T2("Envelope of the styled body, 0.26 m square and 0.24 m deep; washes pulled in by 1 to 7 mm.", "Hülle des Stilkörpers, 0,26 m im Quadrat und 0,24 m tief; Lasuren um 1 bis 7 mm eingezogen."),
        T2("Tray, cartridge, lip and rotor are one wash each; lip and rotor show only from the side.", "Schale, Patrone, Lippe und Rotor sind je eine Lasur; Lippe und Rotor zeigen sich nur von der Seite."),
        T2("The ground stroke (the unit sits in a wall, clear of the floor), the single blades, pencil.", "Der Bodenstrich (das Gerät sitzt in der Wand, frei vom Boden), die einzelnen Schaufeln, Bleistift."),
    )
    # ---- manga, "the sign": a white square with a toned ring around a black opening
    g = sheet.Draw(b)
    g.mass("tray", "plate", 0.97, "white", (-0.13, 0.13), (-0.13, 0.13), (-0.12, -0.111), "rrr", lift=(-1, 0, 0))
    g.mass("sleeve", "ring", 0.8, "tone-light", (-0.098, 0.098), (-0.098, 0.098), (-0.112, 0.108), "err", lift=(-0.5, 0, 0))
    g.mass("opening", "ring", 0.04, "black", (-0.075, 0.075), (-0.075, 0.075), (-0.112, -0.1), "e--")
    g.poly("front", "shadow", "ring", 6, 0.04, "black", [[-0.112, -0.098], [0.108, -0.098], [0.108, -0.03], [-0.112, -0.052]])
    g.poly("plan", "shadow", "ring", 6, 0.04, "black", [[0.03, -0.112], [0.098, -0.112], [0.098, 0.108], [0.052, 0.108]])
    g.mass("blades", "rotor", 0.97, "white", (-0.07, 0.077), (-0.071, 0.075), (0.103, 0.127), "-rr")
    out["manga"] = g.done(
        T2("A white square with a toned ring and a black hole: the sign of a wall fan.", "Ein weißes Quadrat mit gerastertem Ring und schwarzem Loch: das Zeichen eines Wandlüfters."),
        T2("Extents of the styled body; from the side the sleeve carries a black shadow plane on its lower third.", "Maße des Stilkörpers; von der Seite trägt die Hülse eine schwarze Schattenfläche im unteren Drittel."),
        T2("Blades and heels are one white block behind the sleeve; core face and hub merge into the black opening.", "Schaufeln und Fersen sind ein weißer Block hinter der Hülse; Kernfläche und Nabe gehen in der schwarzen Öffnung auf."),
        T2("Single blades, glints, hatching.", "Einzelne Schaufeln, Glanzlichter, Schraffur."),
    )
    # ---- futuristic, "the glyph": chamfered wall flange, octagonal navy sleeve, one cyan reversing blade
    g = sheet.Draw(b, pen=0.07)
    g.mass("wall-flange", "plate", 0.26, "hull", (-0.13, 0.13), (-0.13, 0.13), (-0.12, -0.101), "hrr", cut=0.038, lift=(-1, 0, 0))
    g.mass("sleeve", "ring", 0.14, "hull-deep", (-0.104, 0.104), (-0.104, 0.104), (-0.103, 0.12), "hrr", cut=0.03)
    g.poly("elevation", "reversing-blade", "rotor", 7, 0.8, "cyan", [[0.021, 0.057], [0.067, 0.079], [0.066, 0.047], [-0.066, -0.059], [-0.084, -0.026]])
    g.mass("hub", "rotor", 0.6, "holo", (-0.022, 0.022), (-0.021, 0.021), (-0.111, -0.085), "h--", cut=0.008, lift=(2.5, 0, 0))
    out["futuristic"] = g.done(
        T2("A chamfered wall plate with an octagonal navy sleeve and one cyan blade across it.", "Eine gefaste Wandplatte mit achteckiger marineblauer Hülse und einer cyanfarbenen Schaufel quer darüber."),
        T2("Extents of the styled body; chamfers of 38 mm on the flange and 30 mm on the sleeve; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 38 mm am Flansch und 30 mm an der Hülse; Stift von 0,07 mm."),
        T2("Flange and sleeve are one plate each in every view; the blade is the one cyan light, seen in the face view only.", "Flansch und Hülse sind in jeder Ansicht je eine Platte; die Schaufel ist das eine cyanfarbene Licht, nur in der Stirnansicht sichtbar."),
        T2("The recuperator inside the sleeve, seams, scanlines.", "Der Wärmetauscher in der Hülse, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": orange rim, cream tray, mustard inlet, teal rotor disc with a mustard bell
    g = sheet.Draw(b, pen=0.002)
    g.mass("rim", "plate", 0.5, "burnt-orange-flat", (-0.13, 0.13), (-0.13, 0.13), (-0.12, -0.107), "rrr", lift=(-1, 0, 0))
    g.mass("tray", "plate", 0.93, "cream", (-0.118, 0.118), (-0.118, 0.118), (-0.107, -0.1), "r--", lift=(-0.5, 0, 0))
    g.mass("inlet", "ring", 0.68, "mustard-flat", (-0.098, 0.098), (-0.098, 0.098), (-0.107, -0.045), "err")
    g.mass("sleeve", "ring", 0.4, "teal-flat", (-0.098, 0.098), (-0.098, 0.098), (-0.045, 0.12), "-rr")
    g.mass("reversing-rotor", "rotor", 0.4, "teal-flat", (-0.085, 0.085), (-0.085, 0.085), (-0.099, -0.077), "e--", lift=(0.5, 0, 0))
    g.mass("rotor-bell", "rotor", 0.68, "mustard-flat", (-0.028, 0.028), (-0.028, 0.028), (-0.103, -0.073), "e--", lift=(1, 0, 0))
    out["retro"] = g.done(
        T2("An orange-rimmed cream tile with a mustard ring around a teal rotor disc.", "Eine orange gerandete cremefarbene Kachel mit senfgelbem Ring um eine petrolfarbene Rotorscheibe."),
        T2("Extents of the styled body; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("The five blades are their swept disc; from the side inlet and sleeve are two flat bands.", "Die fünf Schaufeln sind ihre überstrichene Scheibe; von der Seite sind Einlass und Hülse zwei flache Bänder."),
        T2("Insulation, ceramic store, cap.", "Dämmung, Keramikspeicher, Kappe."),
    )
    return out


if __name__ == "__main__":
    sheet.run("decentralised-hrv-fan", real, styled)
