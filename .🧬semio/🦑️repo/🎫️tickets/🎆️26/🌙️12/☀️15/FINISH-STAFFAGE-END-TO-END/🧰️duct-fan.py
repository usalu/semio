"""🌀️ duct-fan at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import math
import os

_s = importlib.util.spec_from_file_location("b08_sheet", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_sheet.py")
sheet = importlib.util.module_from_spec(_s)
_s.loader.exec_module(sheet)
kit, T2 = sheet.kit, sheet.T2
P, E, W, C, PH = kit.P, kit.E, kit.W, kit.C, kit.PH
PENS = {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}


def R(x0, x1, y0, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def real(b):
    cas = {"region": "casing", "material": "abs-plastic"}
    octagon = [[-0.096, -0.11], [0.096, -0.11], [0.11, -0.096], [0.11, 0.096], [0.096, 0.11], [-0.096, 0.11], [-0.11, 0.096], [-0.11, -0.096]]
    ring = lambda r, n: [[r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n)] for i in range(n)]
    g = {
        "elevation": [
            PH(b, "elevation", "plate", "plate", 3, 0.88, octagon, ring(0.1, 16), **cas),
            PH(b, "elevation", "ring", "ring", 3.05, 0.7, ring(0.104, 24), ring(0.088, 16), **cas),
            E(b, "elevation", "hub", "rotor", 3.4, 0.55, 0, 0, 0.034, 0.034, regions=["hub", "blades"], material="motor-housing"),
        ],
        "front": [
            P(b, "front", "hub", "rotor", 2.9, 0.55, R(-0.04, 0.0085, -0.034, 0.034), regions=["hub", "blades"], material="motor-housing"),
            P(b, "front", "ring", "ring", 3, 0.7, R(-0.045, -0.0155, -0.1, 0.1), **cas),
            P(b, "front", "spigot", "ring", 3.02, 0.8, R(-0.0155, 0.045, -0.104, 0.104), **cas),
            P(b, "front", "plate", "plate", 3.05, 0.88, R(-0.045, -0.033, -0.11, 0.11), **cas),
        ],
        "plan": [
            P(b, "plan", "hub", "rotor", 2.9, 0.55, R(-0.034, 0.034, -0.04, 0.0085), regions=["hub", "blades"], material="motor-housing"),
            P(b, "plan", "ring", "ring", 3, 0.7, R(-0.1, 0.1, -0.045, -0.0155), **cas),
            P(b, "plan", "spigot", "ring", 3.02, 0.8, R(-0.104, 0.104, -0.0155, 0.045), **cas),
            P(b, "plan", "plate", "plate", 3.05, 0.88, R(-0.11, 0.11, -0.045, -0.033), **cas),
        ],
    }
    d = {
        "silhouette": T2("Side (the room face), 0.44 mm on paper: the plate with clipped corners around its round opening, the ring of the duct in it and the hub as a dark centre. Front and plan, 0.18 mm by 0.44 mm: the inlet ring and the longer spigot as two bars with the plate as a line across the room end.", "Seite (die Raumseite), 0,44 mm auf Papier: die Platte mit gekappten Ecken um ihre runde Öffnung, darin der Ring des Rohrs und die Nabe als dunkle Mitte. Vorderansicht und Grundriss, 0,18 mm auf 0,44 mm: der Einlaufring und der längere Stutzen als zwei Balken mit der Platte als Linie quer am Raumende."),
        "retained": T2("Plate 0.22 m with 14 mm clipped corners, ring 0.2 m across and 30 mm deep, spigot 208 mm across and 60 mm deep, hub 68 mm across and 49 mm deep.", "Platte 0,22 m mit 14 mm gekappten Ecken, Ring 0,2 m im Durchmesser und 30 mm tief, Stutzen 208 mm im Durchmesser und 60 mm tief, Nabe 68 mm im Durchmesser und 49 mm tief."),
        "merged": T2("The lip joins the spigot; the hub stands for the rotor and lists the blades as a merged region.", "Die Lippe geht im Stutzen auf; die Nabe steht für den Rotor und führt die Schaufeln als zusammengeführte Region."),
        "omitted": T2("The five blades, the four struts with their flange, shaft and bearing: all below the 75 mm feature of the scale; the body keeps them as texture.", "Die fünf Schaufeln, die vier Streben mit ihrem Flansch, Welle und Lager: alle unter dem Merkmal von 75 mm des Maßstabs; der Körper führt sie als Textur."),
        "thinElements": T2("The plate is 12 mm thick (0.02 mm) and prints as its 0.2 mm line, as do the ring wall of 12 mm and the plate rim of 10 mm; the opening around the hub stays paper. In front view and plan the hub lies behind the ring and spigot and is covered by them.", "Die Platte ist 12 mm dick (0,02 mm) und druckt als ihre Linie von 0,2 mm, ebenso die Ringwand von 12 mm und der Plattenrand von 10 mm; die Öffnung um die Nabe bleibt Papier. In Vorderansicht und Grundriss liegt die Nabe hinter Ring und Stutzen und wird von ihnen verdeckt."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Plate 0.88, ring 0.7, spigot 0.8, hub 0.55; one body pen of 0.2 mm.", "Platte 0,88, Ring 0,7, Stutzen 0,8, Nabe 0,55; ein Körperstift von 0,2 mm."),
        "overlays": T2("Plate, ring and spigot draw the casing, the hub the hub and the blades.", "Platte, Ring und Stutzen zeichnen das Gehäuse, die Nabe die Nabe und die Schaufeln."),
    }
    return sheet.representation(dict(PENS), g, d)


def styled(b):
    out = {}
    ring5 = lambda r, a0: [(round(r * math.cos(math.radians(a0 + 72 * i)), 4), round(r * math.sin(math.radians(a0 + 72 * i)), 4)) for i in range(5)]
    # ---- goofy, "the confetti": cream button, sky bell, five cherry dots around a sunflower motor
    g = sheet.Draw(b, pen=0.04)
    g.mass("plate", "plate", 0.95, "cream", (-0.11, 0.11), (-0.11, 0.11), (0, 0.024), "ecc")
    g.mass("bell", "ring", 0.7, "sky", (-0.096, 0.096), (-0.096, 0.096), (-0.041, 0.045), "ecc")
    g.mass("throat", "ring", 0.4, "shade", (-0.083, 0.083), (-0.083, 0.083), (-0.043, -0.041), "e--")
    for i, (x, y) in enumerate(ring5(0.055, 50)):
        g.ell("elevation", f"blade-{i}", "rotor", 5.4 + 0.01 * i, 0.5, "cherry", x, y, 0.026, 0.026)
    g.mass("blades", "rotor", 0.5, "cherry", (-0.08, 0.081), (-0.084, 0.073), (-0.06, -0.017), "-cc")
    g.mass("motor", "rotor", 0.85, "sunflower", (-0.022, 0.022), (-0.022, 0.022), (-0.049, -0.037), "e--", lift=(0.4, 0, 0))
    out["goofy"] = g.done(
        T2("A cream button with a sky-blue bell and five cherry dots spinning round a sunflower motor.", "Ein cremefarbener Knopf mit himmelblauer Glocke und fünf kirschroten Punkten um einen sonnengelben Motor."),
        T2("Extents of the styled body: 0.22 m across, 0.105 m deep with the blades 15 mm proud; pen of 0.04 mm.", "Maße des Stilkörpers: 0,22 m im Durchmesser, 0,105 m tief mit 15 mm vorstehenden Schaufeln; Stift von 0,04 mm."),
        T2("Ellipses and capsules only; each blade one dot of 52 mm.", "Nur Ellipsen und Kapseln; jede Schaufel ein Punkt von 52 mm."),
        T2("Blade sweep and the throat lip.", "Schaufelschwung und die Lippe der Düse."),
    )
    # ---- aquarell: paper plate, a blue duct wash, the pale impeller behind, one ultramarine drop
    g = sheet.Draw(b)
    g.mass("wall-plate", "plate", 0.96, "paper", (-0.11, 0.11), (-0.11, 0.11), (-0.013, 0.001), "www", sway=(2, 1, 2, 3, 1, 2, 2, 1))
    g.mass("bell-mouth", "ring", 0.75, "shadow-blue", (-0.097, 0.097), (-0.095, 0.095), (-0.049, 0.023), "www", sway=(5, 3, 6, 4, 5, 4, 6, 3))
    g.mass("impeller", "rotor", 0.85, "ultramarine-pale", (-0.072, 0.087), (-0.084, 0.083), (0.007, 0.049), "-ww", sway=(3, 2, 4, 2, 3, 2, 3, 4))
    g.mass("deep-drop", "ring", 0.45, "ultramarine", (0.022, 0.066), (-0.072, -0.03), (-0.047, -0.022), "www", role="texture", lift=(1, 1, 1), sway=(2, 1, 1, 2, 1, 2, 1, 1))
    out["aquarell"] = g.done(
        T2("A paper square with a blue blot of duct and one drop of ultramarine low on the right.", "Ein Papierquadrat mit einem blauen Fleck Rohr und einem Tropfen Ultramarin unten rechts."),
        T2("Envelope of the styled body, 0.22 m square and 0.098 m deep; washes pulled in by 1 to 6 mm.", "Hülle des Stilkörpers, 0,22 m im Quadrat und 0,098 m tief; Lasuren um 1 bis 6 mm eingezogen."),
        T2("Plate, bell mouth and impeller one wash each; the impeller shows only from the side.", "Platte, Einlaufdüse und Laufrad je eine Lasur; das Laufrad zeigt sich nur von der Seite."),
        T2("The ground stroke (the fan sits in a wall or ceiling), the spider, the motor cap, pencil.", "Der Bodenstrich (der Lüfter sitzt in Wand oder Decke), der Stern, die Motorkappe, Bleistift."),
    )
    # ---- manga, "the sign": white square, white bell, black opening; white rotor and black motor behind
    g = sheet.Draw(b)
    g.mass("trim", "plate", 0.97, "white", (-0.11, 0.11), (-0.11, 0.11), (-0.049, -0.043), "rrr", lift=(-1, 0, 0))
    g.mass("bell", "ring", 0.97, "white", (-0.096, 0.096), (-0.096, 0.096), (-0.044, 0.013), "err", lift=(-0.5, 0, 0))
    g.mass("inlet", "ring", 0.04, "black", (-0.086, 0.086), (-0.086, 0.086), (-0.044, -0.04), "e--")
    g.mass("blades", "rotor", 0.97, "white", (-0.075, 0.08), (-0.081, 0.072), (0.009, 0.039), "-rr")
    g.mass("motor", "rotor", 0.04, "black", (-0.026, 0.026), (-0.026, 0.026), (0.017, 0.045), "-rr", lift=(0, 1, 1))
    out["manga"] = g.done(
        T2("A white square with a black hole in a white ring; from the side a black motor stub behind a white rotor.", "Ein weißes Quadrat mit schwarzem Loch in weißem Ring; von der Seite ein schwarzer Motorstummel hinter einem weißen Rotor."),
        T2("Extents of the styled body, true widths.", "Maße des Stilkörpers, wahre Breiten."),
        T2("The toned inlet and the rotor behind it are the one black opening of the face view.", "Der gerasterte Einlass und der Rotor dahinter sind die eine schwarze Öffnung der Stirnansicht."),
        T2("Blade roots and sweeps, screentone, glints.", "Schaufelwurzeln und -schwünge, Rasterfolie, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": chamfered mount, octagonal housing, the cyan core
    g = sheet.Draw(b, pen=0.07)
    g.mass("mount", "plate", 0.26, "hull", (-0.11, 0.11), (-0.11, 0.11), (-0.045, -0.033), "hrr", cut=0.03, lift=(-1, 0, 0))
    g.mass("housing", "ring", 0.14, "hull-deep", (-0.104, 0.104), (-0.104, 0.104), (-0.049, 0.045), "hrr", cut=0.03)
    g.mass("core", "rotor", 0.8, "cyan", (-0.026, 0.035), (-0.094, 0.026), (-0.049, 0.026), "h--", cut=0.012, lift=(1, 0, 0))
    out["futuristic"] = g.done(
        T2("A chamfered mount plate with an octagonal navy housing and a cyan core vane.", "Eine gefaste Montageplatte mit achteckigem marineblauem Gehäuse und einer cyanfarbenen Kernschaufel."),
        T2("Extents of the styled body; chamfers of 30 mm; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 30 mm; Stift von 0,07 mm."),
        T2("Mount and housing one plate each; core and lower vane one cyan plate, the only light.", "Platte und Gehäuse je eine Platte; Kern und untere Schaufel eine cyanfarbene Platte, das einzige Licht."),
        T2("The holo and lifted vanes, seams, scanlines.", "Die Holo- und die aufgehellte Schaufel, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": cream tile, mustard nozzle, orange rotor disc, teal hub; teal duct and orange return behind
    g = sheet.Draw(b, pen=0.002)
    g.mass("mount", "plate", 0.93, "cream", (-0.11, 0.11), (-0.11, 0.11), (-0.049, -0.033), "rrr", lift=(-1, 0, 0))
    g.mass("nozzle", "ring", 0.68, "mustard-flat", (-0.1, 0.1), (-0.1, 0.1), (-0.033, -0.015), "err", lift=(-0.5, 0, 0))
    g.mass("duct", "ring", 0.4, "teal-flat", (-0.1, 0.1), (-0.1, 0.1), (-0.015, 0.037), "-rr")
    g.mass("return", "ring", 0.5, "burnt-orange-flat", (-0.104, 0.104), (-0.104, 0.104), (0.037, 0.045), "-rr")
    g.mass("swept-blades", "rotor", 0.5, "burnt-orange-flat", (-0.09, 0.09), (-0.09, 0.09), (-0.032, -0.005), "e--", lift=(0.5, 0, 0))
    g.mass("motor-hub", "rotor", 0.4, "teal-flat", (-0.034, 0.034), (-0.034, 0.034), (-0.04, 0.009), "e--", lift=(1, 0, 0))
    out["retro"] = g.done(
        T2("A cream tile with a mustard ring around an orange rotor disc and a teal hub.", "Eine cremefarbene Kachel mit senfgelbem Ring um eine orange Rotorscheibe und eine petrolfarbene Nabe."),
        T2("Extents of the styled body; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("The five blades are their swept disc; nozzle, duct and return are three flat bands from the side.", "Die fünf Schaufeln sind ihre überstrichene Scheibe; Düse, Rohr und Rücklauf sind von der Seite drei flache Bänder."),
        T2("Hub cap and mount screw.", "Nabenkappe und Montageschraube."),
    )
    return out


if __name__ == "__main__":
    sheet.run("duct-fan", real, styled)
