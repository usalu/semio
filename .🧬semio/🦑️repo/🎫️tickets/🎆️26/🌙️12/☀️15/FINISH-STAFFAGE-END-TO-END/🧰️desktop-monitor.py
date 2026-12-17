"""🖥️ desktop-monitor at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import os

_s = importlib.util.spec_from_file_location("b08_sheet", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_sheet.py")
sheet = importlib.util.module_from_spec(_s)
_s.loader.exec_module(sheet)
kit, T2 = sheet.kit, sheet.T2
P, E, W, C = kit.P, kit.E, kit.W, kit.C


def real(b):
    stand = {"region": "stand", "material": "stand-plastic"}
    panel = {"regions": ["panel-front", "housing"], "material": "bezel-plastic"}
    g = {
        "elevation": [
            P(b, "elevation", "base-plate", "base", 3.1, 0.5, [[0, 0], [0.21, 0], [0.21, 0.012], [0, 0.012]], local=True, **stand),
            P(b, "elevation", "neck", "neck", 3.2, 0.45, [[-0.004, -0.006], [0.247, -0.006], [0.256, 0.011], [0, 0.03]], local=True, **stand),
            P(b, "elevation", "panel", "panel", 3.4, 0.4, [[-0.167, -0.04], [0.156, -0.04], [0.156, -0.005], [-0.167, -0.005]], local=True, **panel),
        ],
        "front": [
            P(b, "front", "base-plate", "base", 3.1, 0.5, [[-0.125, 0], [0.125, 0], [0.125, 0.012], [-0.125, 0.012]], **stand),
            P(b, "front", "neck", "neck", 3.2, 0.45, [[-0.032, 0.008], [0.032, 0.008], [0.032, 0.268], [-0.032, 0.268]], **stand),
            P(b, "front", "panel", "panel", 3.4, 0.4, [[-0.27, 0.089], [0.27, 0.089], [0.27, 0.414], [-0.27, 0.414]], followTip=True, **panel),
        ],
        "plan": [
            P(b, "plan", "base-plate", "base", 3.1, 0.5, [[-0.066, -0.125], [0.084, -0.125], [0.114, -0.095], [0.114, 0.095], [0.084, 0.125], [-0.066, 0.125], [-0.096, 0.095], [-0.096, -0.095]], **stand),
            P(b, "plan", "neck", "neck", 3.2, 0.45, [[-0.09, -0.032], [-0.054, -0.032], [-0.054, 0.032], [-0.09, 0.032]], **stand),
            P(b, "plan", "panel", "panel", 3.4, 0.4, [[-0.006, 0.27], [-0.048, 0.27], [-0.069, 0.184], [-0.069, -0.184], [-0.048, -0.27], [-0.006, -0.27]], **panel),
        ],
    }
    d = {
        "silhouette": T2("A flag 0.8 mm high on paper: a base line, a riser and one back-leaning panel bar. Front, 1.1 mm by 0.8 mm: a T of base and riser under one panel rectangle. Plan, 0.4 mm by 1.1 mm: the chamfered base plate under a panel bar whose ends narrow backwards.", "Eine Fahne von 0,8 mm Höhe auf Papier: eine Fußlinie, ein Hals und ein nach hinten geneigter Panelbalken. Vorderansicht, 1,1 mm auf 0,8 mm: ein T aus Fuß und Hals unter einem Panelrechteck. Grundriss, 0,4 mm auf 1,1 mm: die gefaste Fußplatte unter einem Panelbalken, dessen Enden sich nach hinten verjüngen."),
        "retained": T2("Height 0.411 m, panel 0.54 m wide, base 0.25 x 0.21 m, the lean of 5 degrees.", "Höhe 0,411 m, Panel 0,54 m breit, Fuß 0,25 x 0,21 m, die Neigung von 5 Grad."),
        "merged": T2("Bezel, glass, module, rear cover and electronics hump are one panel bar 35 mm deep; hinge and bracket join the riser.", "Rahmen, Glas, Modul, Rückwand und Elektronikbuckel sind ein 35 mm tiefer Panelbalken; Gelenk und Halter gehen im Hals auf."),
        "omitted": T2("The stepped rear hump of the side view, pads, vents, light and connectors.", "Der gestufte Rückenbuckel der Seitenansicht, Füße, Lüftung, Leuchte und Anschlüsse."),
        "thinElements": T2("Base plate (12 mm) and panel bar (35 mm) are 0.02 and 0.07 mm on paper and print as their 0.18 mm body line; they are kept at true size so the drawing stays the projection of the body.", "Fußplatte (12 mm) und Panelbalken (35 mm) messen 0,02 und 0,07 mm auf dem Papier und drucken als ihre Körperlinie von 0,18 mm; sie bleiben maßhaltig, damit die Zeichnung die Projektion des Körpers bleibt."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Base 0.5, riser 0.45, panel 0.4; one body pen of 0.18 mm.", "Fuß 0,5, Hals 0,45, Panel 0,4; ein Körperstift von 0,18 mm."),
        "overlays": T2("The panel shape lists panel front and housing as merged regions; base and riser draw the stand region.", "Die Panelform führt Panelfront und Gehäuse als zusammengeführte Regionen; Fuß und Hals zeichnen die Region Ständer."),
    }
    return sheet.representation({"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g, d)


def R(x0, x1, y0, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def styled(b):
    out = {}
    # ---- goofy, "the confetti": a fat shade blob with a sky screen on a cream hose and a flat shade foot
    g = sheet.Draw(b, pen=0.04)
    g.cap("elevation", "base", "base", 2, 0.4, "shade", -0.086, 0.012, 0.102, 0.012, 0.011)
    g.cap("elevation", "neck", "neck", 3, 0.95, "cream", -0.016, 0.022, -0.05, 0.252, 0.026)
    g.ell("elevation", "back", "panel", 4, 0.4, "shade", -0.003, 0.262, 0.045, 0.148)
    g.cap("elevation", "screen", "panel", 5, 0.7, "sky", 0.034, 0.16, 0.034, 0.372, 0.016)
    g.cap("front", "base", "base", 2, 0.4, "shade", -0.122, 0.012, 0.122, 0.012, 0.011)
    g.cap("front", "neck", "neck", 3, 0.95, "cream", 0, 0.03, 0, 0.247, 0.035)
    g.ell("front", "back", "panel", 4, 0.4, "shade", 0, 0.262, 0.269, 0.148)
    g.ell("front", "screen", "panel", 5, 0.7, "sky", 0, 0.2655, 0.249, 0.1245)
    g.ell("plan", "base", "base", 2, 0.4, "shade", 0.008, 0, 0.105, 0.133)
    g.cap("plan", "neck", "neck", 3, 0.95, "cream", -0.062, 0, -0.015, 0, 0.025)
    g.ell("plan", "back", "panel", 4, 0.4, "shade", -0.003, 0, 0.045, 0.269)
    g.cap("plan", "screen", "panel", 5, 0.7, "sky", 0.034, -0.233, 0.034, 0.233, 0.016)
    out["goofy"] = g.done(
        T2("A fat grey screen blob with a sky-blue face, nodding on a cream hose over a flat foot.", "Ein dicker grauer Bildschirmklecks mit himmelblauem Gesicht, der auf einem cremefarbenen Schlauch über einem flachen Fuß nickt."),
        T2("The panel keeps its 1:200 swelling (91 mm deep against 35 mm) and its place ahead of the hose; every shape states the small pen of 0.04 mm.", "Das Panel behält seine Schwellung von 1:200 (91 mm tief statt 35 mm) und seinen Platz vor dem Schlauch; jede Form führt den kleinen Stift von 0,04 mm."),
        T2("Ellipses and capsules only: back and screen one blob each, the hose one capsule, the foot one flat capsule.", "Nur Ellipsen und Kapseln: Rücken und Schirm je ein Klecks, der Schlauch eine Kapsel, der Fuß eine flache Kapsel."),
        T2("The ink chin and the cherry lamp are below the ink mark of 50 mm and go.", "Das Tintenkinn und die kirschrote Lampe liegen unter der Tintenmarke von 50 mm und entfallen."),
    )
    # ---- aquarell: two pale neutral washes, one blue drop of glass on the lower right, the blue dash on the ground
    g = sheet.Draw(b)
    g.wash("elevation", "monitor-base", "base", 2, 0.77, "neutral-tint", [[-0.095, 0.002, 1], [0.112, 0.001, 1], [0.111, 0.016, 1], [-0.026, 0.021, 1], [-0.021, 0.2], [-0.05, 0.252], [-0.082, 0.19], [-0.08, 0.022, 1], [-0.095, 0.018]])
    g.wash("elevation", "tilted-bezel", "panel", 5, 0.87, "neutral-tint", [[-0.008, 0.097, 1], [-0.005, 0.25], [-0.014, 0.41, 1], [-0.058, 0.407], [-0.07, 0.354], [-0.094, 0.3], [-0.091, 0.17], [-0.062, 0.139], [-0.057, 0.097, 1]])
    g.wash("elevation", "panel-glass", "panel", 6, 0.8, "shadow-blue", [[-0.03, 0.115], [-0.006, 0.112, 1], [-0.004, 0.235], [-0.026, 0.228]], role="texture")
    g.wash("elevation", "ground-pool", "base", 0, 0.8, "shadow-blue", [[-0.07, 0.001], [0.06, 0.002], [0.16, 0], [0.07, -0.011], [-0.05, -0.009]], role="ground", groundProjection=True)
    g.wash("front", "monitor-base", "base", 2, 0.77, "neutral-tint", [[-0.143, 0.002, 1], [0.142, 0.001, 1], [0.14, 0.018], [0.046, 0.022, 1], [0.043, 0.12], [-0.044, 0.12], [-0.045, 0.021, 1], [-0.141, 0.017]])
    g.wash("front", "tilted-bezel", "panel", 5, 0.87, "neutral-tint", [[-0.268, 0.098, 1], [0.01, 0.094], [0.269, 0.097, 1], [0.27, 0.26], [0.266, 0.409, 1], [-0.02, 0.41], [-0.27, 0.407, 1], [-0.266, 0.25]])
    g.wash("front", "panel-glass", "panel", 6, 0.8, "shadow-blue", [[0.03, 0.113], [0.257, 0.115, 1], [0.259, 0.3], [0.17, 0.235]], role="texture")
    g.wash("front", "ground-pool", "base", 0, 0.8, "shadow-blue", [[-0.15, 0.001], [0.05, 0.002], [0.2, 0], [0.06, -0.011], [-0.11, -0.009]], role="ground", groundProjection=True)
    g.wash("plan", "monitor-base", "base", 2, 0.77, "neutral-tint", [[-0.091, -0.1], [-0.06, -0.138], [0.08, -0.137], [0.11, -0.09], [0.11, 0.1], [0.07, 0.138], [-0.065, 0.137], [-0.091, 0.09]])
    g.wash("plan", "tilted-bezel", "panel", 5, 0.87, "neutral-tint", [[-0.006, -0.268, 1], [-0.005, 0.01], [-0.007, 0.27, 1], [-0.06, 0.268], [-0.066, 0.186], [-0.09, 0.15], [-0.089, -0.16], [-0.065, -0.185], [-0.061, -0.27, 1]])
    g.wash("plan", "panel-glass", "panel", 6, 0.8, "shadow-blue", [[-0.03, -0.255], [-0.006, -0.257, 1], [-0.005, -0.04], [-0.028, -0.09]], role="texture")
    g.wash("plan", "ground-pool", "base", 0, 0.8, "shadow-blue", [[0.02, -0.2], [0.13, -0.17], [0.15, -0.02], [0.118, 0.06], [0.1, -0.1]], role="ground", groundProjection=True)
    out["aquarell"] = g.done(
        T2("A pale blue-grey blot that leans back over its foot, with one blue drop of glass low on the lit face.", "Ein blass blaugrauer Fleck, der sich über seinem Fuß zurücklehnt, mit einem blauen Tropfen Glas unten an der hellen Seite."),
        T2("Envelope of the body: 0.41 m high, the panel 0.54 m wide; the washes sway by 1 to 2 percent of their size.", "Hülle des Körpers: 0,41 m hoch, das Panel 0,54 m breit; die Lasuren schwanken um 1 bis 2 Prozent ihrer Größe."),
        T2("Foot and neck are one wash on the foot bone; bezel and sepia rear bulge one wash on the panel; the glass is the one drop without line; the ground stroke is a dash of five points.", "Fuß und Hals sind eine Lasur am Fußknochen; Rahmen und sepiafarbener Rückenbuckel eine Lasur am Panel; das Glas ist der eine Tropfen ohne Linie; der Bodenstrich ist ein Strich aus fünf Punkten."),
        T2("The sepia second wash of the bulge, every pencil stroke and the reserved light.", "Die zweite Sepialasur des Buckels, jeder Bleistiftstrich und das ausgesparte Licht."),
    )
    # ---- manga, "the sign": the whole monitor is spot black, members at true width
    g = sheet.Draw(b)
    g.poly("elevation", "foot", "base", 1, 0.04, "black", R(-0.096, 0.114, 0, 0.015))
    g.poly("elevation", "pedestal", "neck", 2, 0.04, "black", [[-0.071, 0.013], [-0.006, 0.013], [-0.022, 0.238], [-0.065, 0.238]])
    g.poly("elevation", "bezel", "panel", 3, 0.04, "black", [[-0.057, 0.101], [-0.018, 0.103], [-0.03, 0.41], [-0.085, 0.41], [-0.085, 0.17]])
    g.poly("front", "foot", "base", 1, 0.04, "black", R(-0.117, 0.117, 0, 0.015))
    g.poly("front", "pedestal", "neck", 2, 0.04, "black", R(-0.049, 0.049, 0.013, 0.238))
    g.poly("front", "bezel", "panel", 3, 0.04, "black", R(-0.27, 0.27, 0.101, 0.41))
    g.poly("plan", "foot", "base", 1, 0.04, "black", [[-0.096, -0.09], [-0.07, -0.117], [0.088, -0.117], [0.114, -0.09], [0.114, 0.09], [0.088, 0.117], [-0.07, 0.117], [-0.096, 0.09]])
    g.poly("plan", "pedestal", "neck", 2, 0.04, "black", R(-0.071, -0.006, -0.049, 0.049))
    g.poly("plan", "bezel", "panel", 3, 0.04, "black", [[-0.018, -0.27], [-0.018, 0.27], [-0.06, 0.27], [-0.085, 0.2], [-0.085, -0.2], [-0.06, -0.27]])
    out["manga"] = g.done(
        T2("The sign of a monitor: a black slab on a black wedge over a black foot line.", "Das Zeichen eines Monitors: eine schwarze Scheibe auf einem schwarzen Keil über einer schwarzen Fußlinie."),
        T2("True extents of the body; no member is thickened.", "Wahre Maße des Körpers; kein Glied ist verdickt."),
        T2("Bezel, white rear and toned screen are one spot-black panel: the white rear (63 mm) and the pedestal (65 mm) are narrower than three body pens (180 mm) and would close up, the screen tone would show no dots.", "Rahmen, weiße Rückseite und gerasterter Schirm sind ein tiefschwarzes Panel: die weiße Rückseite (63 mm) und der Sockel (65 mm) sind schmaler als drei Körperstifte (180 mm) und würden zulaufen, der Schirmraster zeigte keine Punkte."),
        T2("Screentone, the white light plane and every glint.", "Rasterfolie, die weiße Lichtfläche und jeder Glanz."),
    )
    # ---- futuristic, "the glyph": navy foot plate and riser, a chamfered navy back plate with the visor display
    g = sheet.Draw(b, pen=0.07)
    g.poly("elevation", "foot", "base", 31.2, 0.14, "hull-deep", R(-0.096, 0.114, 0, 0.012))
    g.poly("elevation", "riser", "neck", 30.4, 0.26, "hull", [[-0.088, 0.009], [-0.047, 0.009], [-0.047, 0.264], [-0.088, 0.264]])
    g.poly("elevation", "back", "panel", 32.7, 0.26, "hull", [[-0.047, 0.088], [-0.019, 0.09], [-0.034, 0.411], [-0.062, 0.409]])
    g.poly("elevation", "display", "panel", 32.6, 0.5, "visor", [[-0.03, 0.1], [-0.005, 0.102], [-0.019, 0.399], [-0.044, 0.397]])
    g.poly("front", "foot", "base", 31.2, 0.14, "hull-deep", R(-0.124, 0.125, 0, 0.012))
    g.poly("front", "riser", "neck", 30.4, 0.26, "hull", R(-0.04, 0.04, 0.009, 0.264))
    g.poly("front", "back", "panel", 32.7, 0.26, "hull", R(-0.27, 0.27, 0.088, 0.411))
    g.poly("front", "display", "panel", 32.8, 0.5, "visor", R(-0.259, 0.259, 0.1, 0.399))
    g.poly("plan", "foot", "base", 31.2, 0.14, "hull-deep", [[-0.096, -0.094], [-0.066, -0.124], [0.084, -0.124], [0.114, -0.094], [0.114, 0.095], [0.084, 0.125], [-0.066, 0.125], [-0.096, 0.095]])
    g.poly("plan", "riser", "neck", 31.4, 0.26, "hull", R(-0.088, -0.047, -0.04, 0.04))
    g.poly("plan", "back", "panel", 32.7, 0.26, "hull", R(-0.062, -0.019, -0.27, 0.27))
    g.poly("plan", "display", "panel", 32.8, 0.5, "visor", R(-0.044, -0.005, -0.259, 0.259))
    out["futuristic"] = g.done(
        T2("A navy glyph: a leaning back plate that carries the visor display, on a riser and a chamfered foot plate.", "Eine marineblaue Glyphe: eine geneigte Rückplatte, die das Visier-Display trägt, auf einem Steg und einer gefasten Fußplatte."),
        T2("True extents of the body; the foot keeps its 30 mm plan chamfers; small-asset pen of 0.07 mm on every plate.", "Wahre Maße des Körpers; der Fuß behält seine 30-mm-Fasen im Grundriss; Kleinobjektstift von 0,07 mm auf jeder Platte."),
        T2("One plate per module, all of role body: foot, riser, back and display; the display plate is the luminous part.", "Eine Platte je Modul, alle in der Rolle Körper: Fuß, Steg, Rücken und Display; die Displayplatte ist der leuchtende Teil."),
        T2("The cyan status light of 1:200 (the body of this scale has none), seams and the scanline hatch.", "Das cyanfarbene Statuslicht von 1:200 (der Körper dieses Maßstabs hat keines), Fugen und die Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": three flat inks, straight cuts
    g = sheet.Draw(b, pen=0.002)
    g.poly("elevation", "baseplate", "base", 1.01, 0.5, "burnt-orange-flat", [[-0.096, 0], [0.114, 0], [0.104, 0.012], [-0.09, 0.012]])
    g.poly("elevation", "stem", "neck", 1.05, 0.68, "mustard-flat", [[-0.082, 0.012], [-0.056, 0.012], [-0.051, 0.254], [-0.089, 0.254]])
    g.poly("elevation", "rear-housing", "panel", 1.12, 0.5, "burnt-orange-flat", [[-0.05, 0.089], [-0.014, 0.092], [-0.03, 0.411], [-0.066, 0.408]])
    g.poly("elevation", "screen", "panel", 1.16, 0.4, "teal-flat", [[-0.022, 0.107], [-0.007, 0.108], [-0.021, 0.403], [-0.034, 0.402]])
    g.poly("front", "baseplate", "base", 1.01, 0.5, "burnt-orange-flat", R(-0.125, 0.125, 0, 0.012))
    g.poly("front", "stem", "neck", 1.05, 0.68, "mustard-flat", [[-0.03, 0.012], [0.03, 0.012], [0.039, 0.254], [-0.039, 0.254]])
    g.poly("front", "rear-housing", "panel", 1.12, 0.5, "burnt-orange-flat", R(-0.27, 0.27, 0.089, 0.411))
    g.poly("front", "screen", "panel", 1.16, 0.4, "teal-flat", R(-0.264, 0.264, 0.107, 0.403))
    g.poly("plan", "baseplate", "base", 1.01, 0.5, "burnt-orange-flat", R(-0.096, 0.114, -0.125, 0.125))
    g.poly("plan", "stem", "neck", 1.05, 0.68, "mustard-flat", R(-0.089, -0.051, -0.039, 0.039))
    g.poly("plan", "rear-housing", "panel", 1.12, 0.5, "burnt-orange-flat", R(-0.066, -0.014, -0.27, 0.27))
    g.poly("plan", "screen", "panel", 1.16, 0.4, "teal-flat", R(-0.034, -0.007, -0.264, 0.264))
    out["retro"] = g.done(
        T2("A cut-out monitor in three flat inks: a teal screen on a burnt-orange housing, a mustard stem that widens upwards, an orange base plate.", "Ein Scherenschnitt-Monitor in drei Volltönen: ein petrolfarbener Schirm auf gebranntorangem Gehäuse, ein nach oben breiter werdender senfgelber Stiel, eine orange Fußplatte."),
        T2("True extents of the body; the stem tapers from 76 mm at the hinge to 52 mm at the plate in the front view; every shape states the hairline pen of 0.002 mm of this rendition.", "Wahre Maße des Körpers; der Stiel verjüngt sich in der Vorderansicht von 76 mm am Gelenk auf 52 mm an der Platte; jede Form führt den Haarstrich von 0,002 mm dieser Wiedergabe."),
        T2("Straight cuts only; bezel and tilt hinge merge into housing and stem; all swatches are the flat twins.", "Nur gerade Schnitte; Rahmen und Kippgelenk gehen in Gehäuse und Stiel auf; alle Farbflächen sind die Volltonzwillinge."),
        T2("Brown-black bezel, hinge, vents, leads and the power light.", "Braunschwarzer Rahmen, Gelenk, Lüftungsschlitze, Kabel und die Betriebsleuchte."),
    )
    return out


if __name__ == "__main__":
    sheet.run("desktop-monitor", real, styled)
