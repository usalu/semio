"""🚪 Goofy reclaimed four-panel door: every number placed by hand (rack in rest-pose metres: ahead, up, left; door set in the leaning frame of bone `frame`: across the opening, up the lean, through the wall with the pull face negative; levers in the frame of their bone).

Usage: python3 reclaimed-panel-door.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-panel-door.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-panel-door"
PAINT, BRASS, HINGE, PLASTER, SAWN = "painted-softwood", "tarnished-brass", "painted-hinge-steel", "lime-plaster", "sawn-softwood"


def dot(a, b):
    """✖️ Scalar product."""
    return sum(a[i] * b[i] for i in range(3))


def into(k, bone, p):
    """🧭 A place of the leaning door frame (across, up the lean, through the wall) in the frame of a bone of the door set."""
    o, u, v, w = k.frame("frame")
    ob, ub, vb, wb = k.frame(bone)
    d = tuple(o[i] + u[i] * p[0] + v[i] * p[1] + w[i] * p[2] - ob[i] for i in range(3))
    return dot(d, ub), dot(d, vb), dot(d, wb)


def stand(k, id, bone, sw, mat, x, z, y0, y1, rx, rz, s=0.03):
    """🧼 A soap bar standing up the lean on a jamb or on the leaf: centre across and through the wall, half width and half depth."""
    a0, v, w = into(k, bone, (x, y0, z))
    a1 = into(k, bone, (x, y1, z))[0]
    k.own(id, bone, sw, mat, [(a0, v, rx * 0.95, rz * 0.95), (a0 + s, v, rx, rz), (a1 - s, v, rx, rz), (a1, v, rx * 0.95, rz * 0.95)], w=w, exponent=7)


def lie(k, id, sw, mat, y, z, x0, x1, ry, rz, s=0.03):
    """🧼 A soap bar lying across the opening on the frame bone: centre up the lean and through the wall, half height and half depth."""
    k.own(id, "frame", sw, mat, [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], w=z, exponent=7)


def spot(k, id, bone, sw, mat, x, y, z, rx, ry, rz):
    """🫓 A flat round mark on a face of the door set: centre and radii across, up the lean and through the wall."""
    k.own_bead(id, bone, sw, mat, into(k, bone, (x, y, z)), (rx, ry, rz) if bone == "frame" else (ry, rx, rz))


def smear(k, id, sw, mat, z, rz, rows):
    """🧽 A ragged flat mark on the pull face of the leaf: rows of (up the lean, centre across, half width)."""
    placed = [into(k, "leaf", (x, y, z)) for y, x, _ in rows]
    k.own(id, "leaf", sw, mat, [(a, v, rx, rz) for (a, v, _), (_, _, rx) in zip(placed, rows)], w=placed[0][2])


def pin(k, id, bone, sw, mat, y0, y1, r):
    """🔩 A hinge stub on the pin axis of the leaf."""
    k.own_rope(id, bone, sw, mat, into(k, bone, (-0.0075, y0, -0.1915)), into(k, bone, (-0.0075, y1, -0.1915)), r)


def level(k, id, sw, y, z, ry, rz, s=0.03):
    """🪵 A rack rail lying ahead from end to end."""
    k.egg(id, "rack", sw, SAWN, "x", [(0.0, y, ry * 0.95, rz * 0.95), (s, y, ry, rz), (1.2 - s, y, ry, rz), (1.2, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def order(k):
    """🎨 Paints the leaning door set by its layers through the wall instead of by the lean, the head above the leaf in plan."""
    o, u, v, w = k.frame("frame")
    bone = {solid["id"]: solid["bone"] for solid in k.solids}
    for id, c in k.centre.items():
        if bone[id] != "rack":
            d = tuple(c[i] - o[i] for i in range(3))
            k.near[id].update(e=dot(d, v) * v[2], p=1.5 - dot(d, w) - c[1] + (0.5 if id.startswith("head") else 0.0))


def character(k):
    k.pen = 0.15
    k.box("bearer-1", "rack", "shade", SAWN, 0.135, 0.04, 0.0, 0.05, 0.04, 0.45)
    k.box("bearer-2", "rack", "shade", SAWN, 1.065, 0.04, 0.0, 0.05, 0.04, 0.45)
    k.bead("end-grain-1", "rack", "cream", SAWN, (0.135, 0.040, -0.451), (0.034, 0.026, 0.004))
    k.bead("end-grain-2", "rack", "cream", SAWN, (1.065, 0.040, -0.451), (0.034, 0.026, 0.004))
    k.egg("batten", "rack", "sunflower", SAWN, "x", [(0.085, 0.104, 0.023, 0.019), (0.115, 0.104, 0.024, 0.020), (1.085, 0.104, 0.024, 0.020), (1.115, 0.104, 0.023, 0.019)], exponent=7, cz=-0.430)
    k.bar("post-1", "rack", "sunflower", SAWN, (0.135, 0.115, -0.180), (0.135, 2.015, 0.087), 0.035)
    k.bar("post-2", "rack", "sunflower", SAWN, (1.065, 0.115, -0.180), (1.065, 2.015, 0.087), 0.035)
    k.bar("strut-1", "rack", "sunflower", SAWN, (0.135, 1.400, 0.085), (0.135, 0.115, 0.400), 0.035)
    k.bar("strut-2", "rack", "sunflower", SAWN, (1.065, 1.400, 0.085), (1.065, 0.115, 0.400), 0.035)
    level(k, "rack-rail-top", "shade", 1.900, 0.1285, 0.050, 0.022)
    level(k, "rack-rail-low", "shade", 0.650, -0.047, 0.050, 0.022)
    stand(k, "lining-hinge", "jamb-hinge", "sky", PAINT, 0.013, -0.090, 0.0, 1.992, 0.013, 0.065)
    stand(k, "lining-lock", "jamb-lock", "sky", PAINT, 0.872, -0.090, 0.0, 1.992, 0.013, 0.065)
    lie(k, "head-lining", "sky", PAINT, 2.004, -0.090, 0.026, 0.859, 0.014, 0.065)
    stand(k, "arch-push-hinge", "jamb-hinge", "sky", PAINT, -0.017, -0.0125, 0.0, 1.995, 0.037, 0.0125)
    stand(k, "arch-push-lock", "jamb-lock", "sky", PAINT, 0.902, -0.0125, 0.0, 1.995, 0.037, 0.0125)
    lie(k, "head-push", "sky", PAINT, 2.033, -0.0125, -0.054, 0.939, 0.037, 0.0125)
    stand(k, "arch-pull-hinge", "jamb-hinge", "sky", PAINT, -0.019, -0.1725, 0.0, 1.988, 0.050, 0.0175)
    stand(k, "arch-pull-lock", "jamb-lock", "sky", PAINT, 0.904, -0.1725, 0.255, 1.988, 0.050, 0.0175)
    stand(k, "sawn-end", "jamb-lock", "cream", PAINT, 0.904, -0.1725, 0.195, 0.262, 0.046, 0.016, 0.015)
    lie(k, "head-pull", "sky", PAINT, 2.035, -0.1725, -0.069, 0.954, 0.050, 0.0175)
    spot(k, "plaster-hinge-1", "jamb-hinge", "cream", PLASTER, -0.011, 0.490, -0.090, 0.012, 0.085, 0.048)
    spot(k, "plaster-hinge-2", "jamb-hinge", "cream", PLASTER, -0.011, 1.410, -0.092, 0.012, 0.062, 0.045)
    spot(k, "plaster-lock-1", "jamb-lock", "cream", PLASTER, 0.896, 0.800, -0.088, 0.012, 0.072, 0.048)
    spot(k, "plaster-lock-2", "jamb-lock", "cream", PLASTER, 0.896, 1.670, -0.090, 0.012, 0.100, 0.046)
    spot(k, "head-plaster", "frame", "cream", PLASTER, 0.380, 2.029, -0.102, 0.120, 0.012, 0.034)
    stand(k, "leaf", "leaf", "cream", PAINT, 0.4425, -0.178, 0.012, 1.980, 0.4075, 0.030)
    for tag, x in (("hinge", 0.2675), ("lock", 0.6175)):
        stand(k, "panel-lower-" + tag, "leaf", "shade", PAINT, x, -0.1795, 0.215, 0.925, 0.1275, 0.0345)
        stand(k, "panel-upper-" + tag, "leaf", "shade", PAINT, x, -0.1795, 1.125, 1.875, 0.1275, 0.0345)
        stand(k, "field-lower-" + tag, "leaf", "cream", PAINT, x, -0.218, 0.267, 0.873, 0.0755, 0.005, 0.02)
        stand(k, "field-upper-" + tag, "leaf", "cream", PAINT, x, -0.218, 1.177, 1.823, 0.0755, 0.005, 0.02)
    for i, y in (("1", 0.256), ("2", 1.011), ("3", 1.766)):
        pin(k, "hinge-frame-" + i, "jamb-hinge", "cherry", HINGE, y - 0.066, y - 0.012, 0.020)
        pin(k, "hinge-leaf-" + i, "leaf", "cherry", HINGE, y + 0.012, y + 0.066, 0.020)
    stand(k, "plate-pull", "leaf", "shade", BRASS, 0.817, -0.214, 0.870, 1.150, 0.032, 0.007, 0.02)
    stand(k, "plate-push", "leaf", "shade", BRASS, 0.817, -0.142, 0.870, 1.150, 0.032, 0.007, 0.02)
    spot(k, "keyhole", "leaf", "ink", BRASS, 0.817, 0.950, -0.222, 0.013, 0.021, 0.003)
    k.own_rope("lever-neck-pull", "lever", "sunflower", BRASS, (0.0, 0.0, -0.036), (0.0, 0.0, -0.088), 0.019)
    k.own_rope("lever-grip-pull", "lever", "sunflower", BRASS, (0.0, 0.0, -0.088), (0.125, 0.0, -0.088), 0.020)
    k.own_rope("lever-neck-push", "lever", "sunflower", BRASS, (0.0, 0.0, 0.036), (0.0, 0.0, 0.088), 0.019)
    k.own_rope("lever-grip-push", "lever", "sunflower", BRASS, (0.0, 0.0, 0.088), (0.125, 0.0, 0.088), 0.020)
    spot(k, "flake-lock-stile-1", "leaf", "cherry", PAINT, 0.800, 1.290, -0.2105, 0.030, 0.052, 0.004)
    spot(k, "flake-lock-stile-2", "leaf", "cherry", PAINT, 0.822, 0.760, -0.2105, 0.026, 0.040, 0.004)
    spot(k, "flake-lock-rail", "leaf", "cherry", PAINT, 0.330, 1.030, -0.2105, 0.048, 0.030, 0.004)
    spot(k, "flake-hinge-stile", "leaf", "cherry", PAINT, 0.088, 0.600, -0.2105, 0.028, 0.055, 0.004)
    spot(k, "flake-top-rail", "leaf", "cherry", PAINT, 0.520, 1.928, -0.2105, 0.045, 0.027, 0.004)
    smear(k, "scuff-band", "shade", PAINT, -0.2105, 0.004, [(0.040, 0.420, 0.250), (0.062, 0.450, 0.340), (0.095, 0.432, 0.325), (0.128, 0.462, 0.352), (0.158, 0.440, 0.270), (0.178, 0.490, 0.150)])
    spot(k, "screw-hole-1", "leaf", "ink", PAINT, 0.4425, 1.430, -0.210, 0.012, 0.012, 0.004)
    spot(k, "screw-hole-2", "leaf", "ink", PAINT, 0.4425, 1.530, -0.210, 0.012, 0.012, 0.004)
    spot(k, "nail-hole-hinge-1", "jamb-hinge", "ink", PAINT, -0.030, 0.560, -0.192, 0.012, 0.012, 0.004)
    spot(k, "nail-hole-hinge-2", "jamb-hinge", "ink", PAINT, -0.030, 1.500, -0.192, 0.012, 0.012, 0.004)
    spot(k, "nail-hole-lock-1", "jamb-lock", "ink", PAINT, 0.916, 0.700, -0.192, 0.012, 0.012, 0.004)
    spot(k, "nail-hole-lock-2", "jamb-lock", "ink", PAINT, 0.916, 1.620, -0.192, 0.012, 0.012, 0.004)
    k.near["batten"].update(e=1.0, f=1.0)
    k.near["rack-rail-top"].update(e=0.03, f=1.0)
    k.near["rack-rail-low"].update(e=-0.15, f=1.0)
    return (
        text("The character: a tall cream door with four cocoa panels, each with a cream field, stands in a sky-blue architrave and leans back on a sunny A-shaped rack whose cocoa rail ends stick out left and right; a fat yellow brass lever droops on its dark plate, cherry hinges sit on the hinge side.", "Die Figur: eine hohe cremeweiße Tür mit vier kakaobraunen Füllungen, jede mit cremeweißem Spiegel, steht in einer himmelblauen Bekleidung und lehnt an einem sonnengelben A-förmigen Gestell, dessen kakaobraune Riegelenden links und rechts herausragen; ein dicker gelber Messingdrücker hängt auf seinem dunklen Schild, kirschrote Bänder sitzen an der Bandseite."),
        text("Architrave legs and head 100 mm instead of 80 mm, so the leaf is 0.815 m wide instead of 0.885 m and 60 mm thick instead of 40 mm; lock rail 200 mm instead of 160 mm, panels 255 mm wide and proud of the leaf instead of sunk, levers hoses of 40 mm instead of 18 mm, hinge stubs 40 mm instead of 15 mm, posts and struts hoses of 70 mm, the lock-side architrave sawn off 195 mm above the floor instead of 90 mm; the outer box is the realistic one. Pen 0.15 (0.38 mm contour).", "Bekleidungsschenkel und -kopf 100 mm statt 80 mm, das Blatt ist deshalb 0,815 m statt 0,885 m breit und 60 mm statt 40 mm dick; Schlossriegel 200 mm statt 160 mm, Füllungen 255 mm breit und vor dem Blatt statt vertieft, Drücker Schläuche von 40 mm statt 18 mm, Bandstummel 40 mm statt 15 mm, Pfosten und Streben Schläuche von 70 mm, die schlossseitige Bekleidung 195 mm statt 90 mm über dem Boden abgesägt; der Außenkasten ist der realistische. Stift 0,15 (0,38 mm Kontur)."),
        text("The leaf is one soap bar with four panel plates through it and four fields on the pull face; each jamb is a lining board with two architrave legs, the head likewise; each hinge is two stubs (frame half below, leaf half above), each lever a neck and a grip on the lever bone. Traces of use: five cherry flakes of bare pine (two on the lock stile round the plate, lock rail, hinge stile, top rail), the ragged cocoa scuff band along the bottom rail, two black screw holes on the upper muntin, four black nail holes in the architrave legs, the cream sawn end of the lock-side architrave, five cream plaster remnants on the backs of the linings and on the head, cream end grain on the bearers.", "Das Blatt ist ein Seifenstück mit vier durchgesteckten Füllungsplatten und vier Spiegeln auf der Zugseite; jede Zarge ist ein Futterbrett mit zwei Bekleidungsschenkeln, der Kopf ebenso; jedes Band besteht aus zwei Stummeln (Rahmenteil unten, Blattteil oben), jeder Drücker aus Hals und Griff am Drückerknochen. Gebrauchsspuren: fünf kirschrote Abplatzer bis aufs blanke Kiefernholz (zwei am Schlossfries um das Schild, Schlossriegel, Bandfries, oberer Riegel), das ausgefranste kakaobraune Scheuerband am unteren Riegel, zwei schwarze Schraubenlöcher am oberen Mittelfries, vier schwarze Nagellöcher in den Bekleidungsschenkeln, das cremeweiße Sägeende der schlossseitigen Bekleidung, fünf cremeweiße Putzreste auf den Futterrücken und dem Kopf, cremeweißes Hirnholz an den Lagerhölzern."),
        text("Rebate and lip of the leaf, mouldings, chamfers and steps of the architraves, lock forend, fields on the push side, hinge flaps, screws.", "Falz und Überschlag des Blatts, Profile, Fasen und Stufen der Bekleidungen, Schlossstulp, Spiegel der Druckseite, Bandlappen, Schrauben."),
    )


def toy(k):
    k.pen = 0.10
    k.box("bearer-1", "rack", "shade", SAWN, 0.135, 0.04, 0.0, 0.05, 0.04, 0.45)
    k.box("bearer-2", "rack", "shade", SAWN, 1.065, 0.04, 0.0, 0.05, 0.04, 0.45)
    k.egg("batten", "rack", "sunflower", SAWN, "x", [(0.085, 0.106, 0.025, 0.019), (0.115, 0.106, 0.026, 0.020), (1.085, 0.106, 0.026, 0.020), (1.115, 0.106, 0.025, 0.019)], exponent=7, cz=-0.430)
    k.bar("post-1", "rack", "sunflower", SAWN, (0.135, 0.117, -0.177), (0.135, 2.013, 0.089), 0.037)
    k.bar("post-2", "rack", "sunflower", SAWN, (1.065, 0.117, -0.177), (1.065, 2.013, 0.089), 0.037)
    k.bar("strut-1", "rack", "sunflower", SAWN, (0.135, 1.400, 0.090), (0.135, 0.117, 0.400), 0.037)
    k.bar("strut-2", "rack", "sunflower", SAWN, (1.065, 1.400, 0.090), (1.065, 0.117, 0.400), 0.037)
    level(k, "rack-rail-top", "shade", 1.900, 0.1345, 0.052, 0.024)
    level(k, "rack-rail-low", "shade", 0.650, -0.041, 0.052, 0.024)
    stand(k, "jamb-hinge", "jamb-hinge", "sky", PAINT, -0.014, -0.0775, 0.0, 1.995, 0.040, 0.0775)
    stand(k, "jamb-lock", "jamb-lock", "sky", PAINT, 0.899, -0.0775, 0.0, 1.995, 0.040, 0.0775)
    lie(k, "head", "sky", PAINT, 2.031, -0.0775, -0.054, 0.939, 0.039, 0.0775)
    stand(k, "arch-pull-hinge", "jamb-hinge", "sky", PAINT, -0.0165, -0.174, 0.0, 1.978, 0.0525, 0.0185)
    stand(k, "arch-pull-lock", "jamb-lock", "sky", PAINT, 0.9015, -0.174, 0.300, 1.978, 0.0525, 0.0185)
    stand(k, "sawn-end", "jamb-lock", "cream", PAINT, 0.9015, -0.174, 0.215, 0.310, 0.048, 0.017, 0.02)
    lie(k, "head-pull", "sky", PAINT, 2.030, -0.174, -0.069, 0.954, 0.055, 0.0185)
    spot(k, "plaster-lock-1", "jamb-lock", "cream", PLASTER, 0.952, 0.800, -0.085, 0.014, 0.085, 0.052)
    spot(k, "plaster-lock-2", "jamb-lock", "cream", PLASTER, 0.952, 1.650, -0.088, 0.014, 0.110, 0.050)
    spot(k, "head-plaster", "frame", "cream", PLASTER, 0.380, 2.082, -0.085, 0.140, 0.014, 0.040)
    stand(k, "leaf", "leaf", "cream", PAINT, 0.4425, -0.178, 0.012, 1.970, 0.4025, 0.031)
    for tag, x in (("hinge", 0.270), ("lock", 0.615)):
        stand(k, "panel-lower-" + tag, "leaf", "shade", PAINT, x, -0.1795, 0.220, 0.920, 0.120, 0.036)
        stand(k, "panel-upper-" + tag, "leaf", "shade", PAINT, x, -0.1795, 1.130, 1.860, 0.120, 0.036)
    for i, y in (("1", 0.256), ("2", 1.011), ("3", 1.766)):
        pin(k, "hinge-" + i, "leaf", "cherry", HINGE, y - 0.045, y + 0.045, 0.025)
    stand(k, "plate-pull", "leaf", "shade", BRASS, 0.812, -0.2165, 0.860, 1.160, 0.036, 0.0075, 0.02)
    k.own_rope("lever-grip-pull", "lever", "sunflower", BRASS, (0.0, 0.0, -0.068), (0.125, 0.0, -0.068), 0.024)
    k.own_rope("lever-grip-push", "lever", "sunflower", BRASS, (0.0, 0.0, 0.058), (0.125, 0.0, 0.058), 0.024)
    spot(k, "flake-lock-stile-1", "leaf", "cherry", PAINT, 0.795, 1.320, -0.2115, 0.036, 0.058, 0.004)
    spot(k, "flake-lock-rail", "leaf", "cherry", PAINT, 0.330, 1.025, -0.2115, 0.055, 0.036, 0.004)
    spot(k, "flake-hinge-stile", "leaf", "cherry", PAINT, 0.095, 0.600, -0.2115, 0.034, 0.062, 0.004)
    smear(k, "scuff-band", "shade", PAINT, -0.2115, 0.004, [(0.040, 0.420, 0.260), (0.066, 0.452, 0.345), (0.105, 0.432, 0.330), (0.145, 0.462, 0.350), (0.180, 0.450, 0.240)])
    spot(k, "nail-hole-hinge-1", "jamb-hinge", "ink", PAINT, -0.028, 0.560, -0.194, 0.016, 0.016, 0.004)
    spot(k, "nail-hole-lock-2", "jamb-lock", "ink", PAINT, 0.914, 1.500, -0.194, 0.016, 0.016, 0.004)
    k.near["batten"].update(e=1.0, f=1.0)
    k.near["rack-rail-top"].update(e=0.03, f=1.0)
    k.near["rack-rail-low"].update(e=-0.15, f=1.0)
    return (
        text("The toy: the cream door with four cocoa panels in its sky-blue architrave leaning on the sunny rack with cocoa rails, three cherry hinges, the yellow lever on its dark plate, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: die cremeweiße Tür mit vier kakaobraunen Füllungen in ihrer himmelblauen Bekleidung am sonnengelben Gestell mit kakaobraunen Riegeln, drei kirschrote Bänder, der gelbe Drücker auf seinem dunklen Schild, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Architrave 105 mm wide, leaf 0.805 m wide and 62 mm thick, panels 240 mm wide, hinges one stub of 50 mm each, lever grips 48 mm lying against the leaf, flakes 70 to 110 mm, nail holes 32 mm, plaster lumps 28 mm thick, the architrave sawn off 215 mm above the floor, posts and struts 74 mm; pen 0.10 (0.25 mm contour).", "Bekleidung 105 mm breit, Blatt 0,805 m breit und 62 mm dick, Füllungen 240 mm breit, Bänder je ein Stummel von 50 mm, Drückergriffe 48 mm am Blatt anliegend, Abplatzer 70 bis 110 mm, Nagellöcher 32 mm, Putzklumpen 28 mm dick, die Bekleidung 215 mm über dem Boden abgesägt, Pfosten und Streben 74 mm; Stift 0,10 (0,25 mm Kontur)."),
        text("Lining and push-side architrave are one block per jamb and head with the pull-side architrave in front; the panels are plain plates without fields, each hinge one stub on the leaf, each lever one grip. Traces of use: three cherry flakes (lock stile, lock rail, hinge stile), the scuff band, two nail holes, the cream sawn end, two plaster lumps on the lock jamb and one on the head.", "Futter und druckseitige Bekleidung sind je Zarge und Kopf ein Block mit der zugseitigen Bekleidung davor; die Füllungen sind glatte Platten ohne Spiegel, jedes Band ein Stummel am Blatt, jeder Drücker ein Griff. Gebrauchsspuren: drei kirschrote Abplatzer (Schlossfries, Schlossriegel, Bandfries), das Scheuerband, zwei Nagellöcher, das cremeweiße Sägeende, zwei Putzklumpen an der Schlosszarge und einer auf dem Kopf."),
        text("Fields, push-side plate, keyhole, lever necks, screw holes, two flakes, two nail holes, plaster on the hinge jamb, end grain and everything omitted at 1:50.", "Spiegel, Schild der Druckseite, Schlüsselloch, Drückerhälse, Schraubenlöcher, zwei Abplatzer, zwei Nagellöcher, Putz an der Bandzarge, Hirnholz und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    k.box("bearer-1", "rack", "shade", SAWN, 0.135, 0.045, 0.0, 0.055, 0.045, 0.45)
    k.box("bearer-2", "rack", "shade", SAWN, 1.065, 0.045, 0.0, 0.055, 0.045, 0.45)
    k.bar("post-1", "rack", "sunflower", SAWN, (0.135, 0.122, -0.172), (0.135, 2.008, 0.093), 0.042)
    k.bar("post-2", "rack", "sunflower", SAWN, (1.065, 0.122, -0.172), (1.065, 2.008, 0.093), 0.042)
    k.bar("strut-1", "rack", "sunflower", SAWN, (0.135, 1.400, 0.100), (0.135, 0.122, 0.395), 0.042)
    k.bar("strut-2", "rack", "sunflower", SAWN, (1.065, 1.400, 0.100), (1.065, 0.122, 0.395), 0.042)
    level(k, "rack-rail-top", "shade", 1.900, 0.1485, 0.058, 0.028, 0.04)
    level(k, "rack-rail-low", "shade", 0.650, -0.027, 0.058, 0.028, 0.04)
    stand(k, "jamb-hinge", "jamb-hinge", "sky", PAINT, -0.0195, -0.095, 0.0, 1.990, 0.0495, 0.095, 0.04)
    stand(k, "jamb-lock", "jamb-lock", "sky", PAINT, 0.9045, -0.095, 0.0, 1.990, 0.0495, 0.095, 0.04)
    lie(k, "head", "sky", PAINT, 2.033, -0.095, -0.069, 0.954, 0.052, 0.095, 0.04)
    spot(k, "plaster-lock", "jamb-lock", "cream", PLASTER, 0.966, 1.500, -0.092, 0.016, 0.130, 0.062)
    stand(k, "leaf", "leaf", "cream", PAINT, 0.4425, -0.178, 0.012, 1.975, 0.4075, 0.035, 0.04)
    for tag, x in (("hinge", 0.270), ("lock", 0.615)):
        stand(k, "panel-lower-" + tag, "leaf", "shade", PAINT, x, -0.1795, 0.230, 0.910, 0.115, 0.041, 0.04)
        stand(k, "panel-upper-" + tag, "leaf", "shade", PAINT, x, -0.1795, 1.140, 1.850, 0.115, 0.041, 0.04)
    pin(k, "hinge-1", "leaf", "cherry", HINGE, 0.215, 0.315, 0.032)
    pin(k, "hinge-3", "leaf", "cherry", HINGE, 1.700, 1.800, 0.032)
    k.own_rope("lever-grip-pull", "lever", "sunflower", BRASS, (0.0, 0.0, -0.066), (0.140, 0.0, -0.066), 0.030)
    k.own_rope("lever-grip-push", "lever", "sunflower", BRASS, (0.0, 0.0, 0.066), (0.140, 0.0, 0.066), 0.030)
    spot(k, "flake-lock-stile-1", "leaf", "cherry", PAINT, 0.795, 1.340, -0.2165, 0.042, 0.075, 0.005)
    spot(k, "flake-lock-rail", "leaf", "cherry", PAINT, 0.330, 1.025, -0.2165, 0.070, 0.044, 0.005)
    smear(k, "scuff-band", "shade", PAINT, -0.2165, 0.005, [(0.040, 0.430, 0.260), (0.075, 0.452, 0.345), (0.120, 0.436, 0.335), (0.165, 0.458, 0.345), (0.195, 0.450, 0.240)])
    k.near["rack-rail-top"].update(e=0.03, f=1.0)
    k.near["rack-rail-low"].update(e=-0.15, f=1.0)
    return (
        text("The pictogram: a cream slab with four cocoa panels in a sky-blue portal, leaning on a yellow A with cocoa rail ends sticking out, two cherry hinge knobs and a yellow lever bar.", "Das Piktogramm: eine cremeweiße Platte mit vier kakaobraunen Füllungen in einem himmelblauen Portal, an ein gelbes A gelehnt, dessen kakaobraune Riegelenden herausragen, zwei kirschrote Bandknöpfe und ein gelber Drückerbalken."),
        text("Frame members 100 mm wide and 190 mm deep, leaf 0.815 m wide and 70 mm thick, panels 230 mm wide, hinge knobs 64 mm, lever grips 60 mm (1.5 times the 1:50 radius), flakes 84 to 150 mm, scuff band 155 mm high, plaster lump 260 mm high, posts and struts 84 mm, rails 116 mm high; pen 0.06 (0.15 mm contour).", "Rahmenteile 100 mm breit und 190 mm tief, Blatt 0,815 m breit und 70 mm dick, Füllungen 230 mm breit, Bandknöpfe 64 mm, Drückergriffe 60 mm (1,5-facher Radius von 1:50), Abplatzer 84 bis 150 mm, Scheuerband 155 mm hoch, Putzklumpen 260 mm hoch, Pfosten und Streben 84 mm, Riegel 116 mm hoch; Stift 0,06 (0,15 mm Kontur)."),
        text("Each frame side and the head is one block, the leaf one soap bar with four panel plates; two of three hinges, one grip per lever. Traces of use: two cherry flakes (lock stile, lock rail), the scuff band along the bottom rail, one plaster lump on the back of the lock jamb.", "Jede Rahmenseite und der Kopf sind ein Block, das Blatt ein Seifenstück mit vier Füllungsplatten; zwei von drei Bändern, ein Griff je Drücker. Gebrauchsspuren: zwei kirschrote Abplatzer (Schlossfries, Schlossriegel), das Scheuerband am unteren Riegel, ein Putzklumpen am Rücken der Schlosszarge."),
        text("Stop batten, architraves as such, the sawn-off foot, lever plate, middle hinge, nail holes, third flake, further plaster and everything omitted at 1:100.", "Anschlagleiste, Bekleidungen als solche, der abgesägte Fuß, Drückerschild, mittleres Band, Nagellöcher, dritter Abplatzer, weiterer Putz und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.box("bearer-1", "rack", "shade", SAWN, 0.135, 0.05, 0.0, 0.065, 0.05, 0.45)
    k.box("bearer-2", "rack", "shade", SAWN, 1.065, 0.05, 0.0, 0.065, 0.05, 0.45)
    k.bar("post-1", "rack", "sunflower", SAWN, (0.135, 0.150, -0.160), (0.135, 2.000, 0.100), 0.050)
    k.bar("post-2", "rack", "sunflower", SAWN, (1.065, 0.150, -0.160), (1.065, 2.000, 0.100), 0.050)
    k.bar("strut-1", "rack", "sunflower", SAWN, (0.150, 1.380, 0.130), (0.150, 0.165, 0.370), 0.065)
    k.bar("strut-2", "rack", "sunflower", SAWN, (1.050, 1.380, 0.130), (1.050, 0.165, 0.370), 0.065)
    level(k, "rack-rail-top", "shade", 1.900, 0.1767, 0.075, 0.040, 0.05)
    stand(k, "jamb-hinge", "jamb-hinge", "sky", PAINT, -0.004, -0.095, 0.0, 1.960, 0.065, 0.095, 0.05)
    stand(k, "jamb-lock", "jamb-lock", "sky", PAINT, 0.889, -0.095, 0.0, 1.960, 0.065, 0.095, 0.05)
    lie(k, "head", "sky", PAINT, 2.020, -0.095, -0.069, 0.954, 0.065, 0.095, 0.05)
    stand(k, "leaf", "leaf", "cream", PAINT, 0.4425, -0.170, 0.012, 1.950, 0.3765, 0.050, 0.05)
    for tag, x in (("hinge", 0.276), ("lock", 0.609)):
        stand(k, "panel-lower-" + tag, "leaf", "shade", PAINT, x, -0.172, 0.250, 0.880, 0.110, 0.056, 0.05)
        stand(k, "panel-upper-" + tag, "leaf", "shade", PAINT, x, -0.172, 1.140, 1.800, 0.110, 0.056, 0.05)
    k.own_rope("lever-grip-pull", "lever", "sunflower", BRASS, (0.0, 0.0, -0.082), (0.150, 0.0, -0.082), 0.038)
    spot(k, "flake-lock-rail", "leaf", "cherry", PAINT, 0.300, 1.010, -0.2255, 0.095, 0.062, 0.006)
    k.near["rack-rail-top"].update(e=0.03, f=1.0)
    return (
        text("The confetti: a cream slab with four cocoa patches in a sky-blue portal leaning on a yellow A with a cocoa rail sticking out, a yellow lever bar and one cherry flake.", "Das Konfetti: eine cremeweiße Platte mit vier kakaobraunen Flecken in einem himmelblauen Portal, an ein gelbes A mit herausragendem kakaobraunem Riegel gelehnt, ein gelber Drückerbalken und ein kirschroter Abplatzer."),
        text("Frame members 130 mm wide (1.4 times), leaf 0.75 m wide and 100 mm thick, panels 220 mm wide, lever one grip of 76 mm (twice the 1:50 radius), flake 190 by 125 mm, posts hoses of 100 mm, struts of 130 mm, rail 150 mm high, bearers 130 mm wide; thin pen (0.1 mm contour) because the figure is 4.3 mm on paper.", "Rahmenteile 130 mm breit (1,4-fach), Blatt 0,75 m breit und 100 mm dick, Füllungen 220 mm breit, Drücker ein Griff von 76 mm (doppelter Radius von 1:50), Abplatzer 190 auf 125 mm, Pfosten Schläuche von 100 mm, Streben von 130 mm, Riegel 150 mm hoch, Lagerhölzer 130 mm breit; dünner Stift (0,1 mm Kontur), weil die Figur 4,3 mm auf dem Papier misst."),
        text("Rack two bearers, two posts, two struts and the top rail; frame three blocks on their bones, leaf one soap bar with four panel plates, the lever one grip on the pull side. The trace of use that survives is the cherry flake of bare pine on the lock rail.", "Gestell zwei Lagerhölzer, zwei Pfosten, zwei Streben und der obere Riegel; Rahmen drei Blöcke auf ihren Knochen, Blatt ein Seifenstück mit vier Füllungsplatten, der Drücker ein Griff auf der Zugseite. Als Gebrauchsspur bleibt der kirschrote Abplatzer bis aufs blanke Kiefernholz am Schlossriegel."),
        text("Lower rail, hinges, push-side lever, scuff band, plaster, second flake and every smaller part.", "Unterer Riegel, Bänder, Drücker der Druckseite, Scheuerband, Putz, zweiter Abplatzer und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    order(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
