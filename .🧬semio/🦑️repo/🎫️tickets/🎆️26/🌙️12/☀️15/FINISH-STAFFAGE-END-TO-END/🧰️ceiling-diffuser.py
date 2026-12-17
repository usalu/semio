"""🌬️ ceiling-diffuser at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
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
    pl = {"region": "plate", "material": "powder-coated-steel"}
    co = {"region": "collar", "material": "galvanised-steel"}
    cone = [[-0.135, -0.07], [0.135, -0.07], [0.262, -0.012], [-0.262, -0.012]]
    g = {
        "elevation": [
            P(b, "elevation", "collar", "body", 2.9, 0.5, R(-0.1245, 0.1245, 0, 0.05), **co),
            P(b, "elevation", "flange", "body", 3, 0.88, R(-0.2975, 0.2975, -0.012, 0), **pl),
            P(b, "elevation", "cone", "body", 3.1, 0.7, cone, **pl),
        ],
        "front": [
            P(b, "front", "collar", "body", 2.9, 0.5, R(-0.1245, 0.1245, 0, 0.05), **co),
            P(b, "front", "flange", "body", 3, 0.88, R(-0.2975, 0.2975, -0.012, 0), **pl),
            P(b, "front", "cone", "body", 3.1, 0.7, cone, **pl),
        ],
        "plan": [
            P(b, "plan", "flange", "body", 1, 0.88, R(-0.2975, 0.2975, -0.2975, 0.2975), **pl),
            E(b, "plan", "collar", "body", 2, 0.5, 0, 0, 0.1245, 0.1245, **co),
        ],
    }
    d = {
        "silhouette": T2("Side and front, 1.2 mm by 0.24 mm on paper: the flange as one line at the ceiling, the stepped face as a flat trapezoid below it and the duct collar as a stub above. Plan, 1.2 mm square: the plate with the collar as a disc in its middle.", "Seite und Vorderansicht, 1,2 mm auf 0,24 mm auf Papier: der Flansch als eine Linie an der Decke, die gestufte Front als flaches Trapez darunter und der Kanalstutzen als Stummel darüber. Grundriss, 1,2 mm im Quadrat: die Platte mit dem Stutzen als Scheibe in der Mitte."),
        "retained": T2("Plate 595 mm square, height 0.12 m, collar 249 mm across and 50 mm high, face 58 mm deep narrowing from 524 to 270 mm.", "Platte 595 mm im Quadrat, Höhe 0,12 m, Stutzen 249 mm im Durchmesser und 50 mm hoch, Front 58 mm tief, von 524 auf 270 mm verjüngt."),
        "merged": T2("The four stepped cones of the face are one trapezoid; plate edge and flange one line of 12 mm.", "Die vier gestuften Kegel der Front sind ein Trapez; Plattenrand und Flansch eine Linie von 12 mm."),
        "omitted": T2("The steps between the cones, the centre disc, screws and the bead of the collar.", "Die Stufen zwischen den Kegeln, die Mittelscheibe, Schrauben und die Sicke des Stutzens."),
        "thinElements": T2("The flange of 12 mm (0.02 mm) prints as its 0.2 mm body line; the collar of 50 mm (0.1 mm) and the face of 58 mm (0.12 mm) print with it.", "Der Flansch von 12 mm (0,02 mm) druckt als seine Körperlinie von 0,2 mm; der Stutzen von 50 mm (0,1 mm) und die Front von 58 mm (0,12 mm) drucken mit ihr."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Flange 0.88, face 0.7, collar 0.5; one body pen of 0.2 mm.", "Flansch 0,88, Front 0,7, Stutzen 0,5; ein Körperstift von 0,2 mm."),
        "overlays": T2("Flange and face draw the plate region, the stub the collar.", "Flansch und Front zeichnen die Region Platte, der Stummel den Stutzen."),
    }
    return sheet.representation({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g, d)


def styled(b):
    out = {}
    cone = [[-0.135, -0.07], [0.135, -0.07], [0.262, -0.012], [-0.262, -0.012]]
    # ---- goofy, "the confetti": a cream lozenge with a cream boss under a sky collar
    g = sheet.Draw(b, pen=0.04)
    g.mass("flange", "body", 0.95, "cream", (-0.297, 0.297), (-0.026, 0.001), (-0.297, 0.297), "cce")
    g.mass("boss", "body", 0.95, "cream", (-0.2, 0.2), (-0.07, -0.01), (-0.2, 0.2), "ee-", lift=(0, 0, 0))
    g.mass("collar", "body", 0.7, "sky", (-0.12, 0.12), (-0.002, 0.05), (-0.12, 0.12), "cce")
    out["goofy"] = g.done(
        T2("A cream lozenge with a round belly, hanging from a sky-blue collar.", "Eine cremefarbene Linse mit rundem Bauch, die an einem himmelblauen Kragen hängt."),
        T2("Extents of the styled body: 0.595 m wide, 0.12 m high; pen of 0.04 mm.", "Maße des Stilkörpers: 0,595 m breit, 0,12 m hoch; Stift von 0,04 mm."),
        T2("Capsules and ellipses only; the square plate is a disc in plan.", "Nur Kapseln und Ellipsen; die quadratische Platte ist im Grundriss eine Scheibe."),
        T2("The two vanes.", "Die zwei Leitflächen."),
    )
    # ---- aquarell: a paper flange, a grey collar wash, one blue drop of louvre shadow on the lower right
    g = sheet.Draw(b)
    g.mass("ceiling-flange", "body", 0.96, "paper", (-0.297, 0.297), (-0.07, 0.002), (-0.297, 0.297), "www", sway=(9, 2, 9, 3, 1, 2, 2, 3))
    g.mass("round-collar", "body", 0.77, "neutral-tint", (-0.114, 0.114), (-0.002, 0.05), (-0.114, 0.114), "www", sway=(1, 0, 1, 2, 1, 1, 2, 1))
    g.mass("louvre-drop", "body", 0.6, "shadow-blue", (0.04, 0.215), (-0.05, -0.02), (-0.215, -0.04), "ww-", role="texture", lift=(1, 1, 0), sway=(2, 1, 2, 3, 2, 1, 2, 2))
    out["aquarell"] = g.done(
        T2("A reserved paper plate under a grey collar, with one blue drop of shadow in the louvre.", "Eine ausgesparte Papierplatte unter grauem Kragen, mit einem blauen Tropfen Schatten in der Lamelle."),
        T2("Envelope of the styled body, 0.595 m wide and 0.12 m high; the flange wash rounds its lower corners by 9 mm.", "Hülle des Stilkörpers, 0,595 m breit und 0,12 m hoch; die Flanschlasur rundet ihre unteren Ecken um 9 mm."),
        T2("Flange and inner louvre one paper wash, the outer louvre the one drop.", "Flansch und innere Lamelle eine Papierlasur, die äußere Lamelle der eine Tropfen."),
        T2("The ground stroke (the diffuser hangs in a ceiling), pencil.", "Der Bodenstrich (der Auslass hängt in der Decke), Bleistift."),
    )
    # ---- manga, "the sign": a white flange line, the stepped face as one black wedge in its own shadow, a toned neck
    g = sheet.Draw(b)
    g.mass("neck", "body", 0.8, "tone-light", (-0.109, 0.109), (0, 0.05), (-0.109, 0.109), "rre")
    g.mass("flange", "body", 0.97, "white", (-0.297, 0.297), (-0.012, 0), (-0.297, 0.297), "rrr", lift=(0, 0, -1))
    g.poly("elevation", "face", "body", 6, 0.04, "black", cone)
    g.poly("front", "face", "body", 6, 0.04, "black", cone)
    out["manga"] = g.done(
        T2("A white ceiling line with a black wedge under it and a toned stub above.", "Eine weiße Deckenlinie mit einem schwarzen Keil darunter und einem gerasterten Stummel darüber."),
        T2("Extents of the styled body, true widths.", "Maße des Stilkörpers, wahre Breiten."),
        T2("Outer, middle and inner cone are the one black shadow plane of the underside.", "Äußerer, mittlerer und innerer Kegel sind die eine schwarze Schattenfläche der Unterseite."),
        T2("The steps of the cones, glints.", "Die Stufen der Kegel, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": a deep ceiling plate, two chamfered cone plates and the floating cyan core
    g = sheet.Draw(b, pen=0.07)
    g.mass("ceiling-flange", "body", 0.14, "hull-deep", (-0.298, 0.298), (0.027, 0.05), (-0.298, 0.298), "rrh", cut=0.04)
    g.mass("guide-cone", "body", 0.26, "hull", (-0.254, 0.254), (-0.011, 0.034), (-0.254, 0.254), "hh-", cut=0.02, lift=(1, 0, 0))
    g.mass("lower-cone", "body", 0.4, "hull-lift", (-0.201, 0.201), (-0.044, -0.008), (-0.201, 0.201), "hh-", cut=0.015, lift=(2, 0, 0))
    g.mass("floating-core", "body", 0.8, "cyan", (-0.134, 0.134), (-0.07, -0.042), (-0.134, 0.134), "hh-", cut=0.01, lift=(3, 0, 0))
    out["futuristic"] = g.done(
        T2("A deep ceiling plate with two stepped navy plates and a floating cyan core below.", "Eine tiefe Deckenplatte mit zwei gestuften marineblauen Platten und einem schwebenden cyanfarbenen Kern darunter."),
        T2("Extents of the styled body; chamfers of 10 to 40 mm; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 10 bis 40 mm; Stift von 0,07 mm."),
        T2("Four plates from the side, the core the one light; from above only the chamfered ceiling plate shows.", "Vier Platten von der Seite, der Kern das eine Licht; von oben zeigt sich nur die gefaste Deckenplatte."),
        T2("Seams and scanlines.", "Fugen und Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": cream flange, teal back plate, a mustard deflector cut as a taper
    g = sheet.Draw(b, pen=0.002)
    g.mass("backplate", "body", 0.4, "teal-flat", (-0.263, 0.263), (-0.003, 0.05), (-0.263, 0.263), "rrr")
    g.mass("flush-flange", "body", 0.93, "cream", (-0.297, 0.297), (-0.04, 0), (-0.297, 0.297), "rrr", lift=(0.5, 0.5, -1))
    taper = [[-0.17, -0.07], [0.17, -0.07], [0.255, -0.04], [-0.255, -0.04]]
    g.poly("elevation", "deflector", "body", 7, 0.68, "mustard-flat", taper)
    g.poly("front", "deflector", "body", 7, 0.68, "mustard-flat", taper)
    out["retro"] = g.done(
        T2("A cream bar under a teal back plate with a tapered mustard deflector below.", "Ein cremefarbener Balken unter einer petrolfarbenen Rückplatte mit einem verjüngten senfgelben Leitblech darunter."),
        T2("Extents of the styled body; the deflector tapers from 510 to 340 mm; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; das Leitblech verjüngt sich von 510 auf 340 mm; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Three straight cuts from the side; from above the back plate on the flange.", "Drei gerade Schnitte von der Seite; von oben die Rückplatte auf dem Flansch."),
        T2("The orange inner deflector.", "Das orange innere Leitblech."),
    )
    return out


if __name__ == "__main__":
    sheet.run("ceiling-diffuser", real, styled)
