"""🥶 Goofy used active chilled beam: every number placed by hand (metres in the frame of each bone: across, towards the face, along the beam).

Usage: python3 used-active-chilled-beam.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-active-chilled-beam.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import cross, quaternion
from objects_board import Board, text

SLUG = "🧱️components/used-active-chilled-beam"
PAINT, HOLES, ZINC, PLATED, FINS, COPPER, CAP, NOZZLE, SEAL, TAPE, LABEL, WOOD, FOAM = "painted-steel", "perforated-steel", "galvanised-steel", "zinc-plated-steel", "aluminium-fin", "copper", "cap-plastic", "nozzle-plastic", "epdm", "aluminium-tape", "aluminium", "softwood", "pe-foam"
U, V, W = (1, 0, 0), (0, 1, 0), (0, 0, 1)
BEAMS = (("a", "beam-a"), ("b", "beam-b"))
LIDS = (("a", "beam-a", -0.270, 0.105, dict(e=-0.30, f=0.01, p=0.02), dict(e=-0.30, f=0.02, p=0.03)), ("b", "plate-b", 0.0, 0.0, dict(e=-0.30, f=0.05, p=0.45), dict(e=-0.30, f=0.07, p=0.46)))


def laid(k, id, bone, sw, mat, rows, xs, ys, exponent, near):
    """🥖 One loft through hand-set stations (u, v, w, half size along xs, half size along ys) of the bone."""
    q = quaternion([xs, ys, cross(xs, ys)])
    sections = [{"at": [round(u, 4), round(v, 4), round(w, 4)], "rx": round(a, 5), "ry": round(b, 5), **({"exponent": exponent} if exponent != 2 else {}), "rotation": q} for u, v, w, a, b in rows]
    middle = tuple(sum(r[i] for r in rows) / len(rows) for i in range(3))
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, middle), near)


def loaf(k, id, bone, sw, mat, u, v, w0, w1, ru, rv, near=None, blunt=0.02):
    """🍞 A soap bar along the beam."""
    laid(k, id, bone, sw, mat, [(u, v, w0, ru * 0.95, rv * 0.92), (u, v, w0 + blunt, ru, rv), (u, v, w1 - blunt, ru, rv), (u, v, w1, ru * 0.95, rv * 0.92)], U, V, 7, near)


def coin(k, id, bone, sw, mat, u, v, w, ru, rw, half, near=None):
    """🪙 A flat disc in the face, proud on both sides."""
    laid(k, id, bone, sw, mat, [(u, v - half, w, ru * 0.94, rw * 0.94), (u, v - half * 0.6, w, ru, rw), (u, v + half * 0.6, w, ru, rw), (u, v + half, w, ru * 0.94, rw * 0.94)], U, W, 2, near)


def loop(k, id, bone, sw, mat, u, v, au, aw, corner, half, up, near=None):
    """🔲 A closed strip with round corners round the long face: half reaches of its centre line across and along, half thickness, half height."""
    path = [(au, 0.0, 0)]
    for su, sw_, start in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        path += [(su * (au - corner) + corner * math.cos(math.radians(start + t)), sw_ * (aw - corner) + corner * math.sin(math.radians(start + t)), start + t) for t in (0, 30, 60, 90)]
    path.append((au, 0.0, 360))
    sections = []
    for x, z, turn in path:
        out = (math.cos(math.radians(turn)), 0, math.sin(math.radians(turn)))
        sections.append({"at": [round(u + x, 4), round(v, 4), round(z, 4)], "rx": half, "ry": up, "exponent": 7, "rotation": quaternion([out, V, cross(out, V)])})
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (u, v, 0.0)), near)


def mouth(k, id, bone, sw, mat, v, w, radius, half, deep, near=None):
    """👄 A round collar about the axis of the beam, open at the end."""
    sections = []
    for t in range(0, 361, 20):
        out = (math.cos(math.radians(t)), math.sin(math.radians(t)), 0)
        sections.append({"at": [round(radius * out[0], 4), round(v + radius * out[1], 4), w], "rx": half, "ry": deep, "exponent": 4, "rotation": quaternion([out, W, cross(out, W)])})
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (0.0, v, w)), near)


def bent(k, id, bone, sw, mat, v, path, half, up, near=None):
    """〰️ A fin knocked out of line: stations (across, along)."""
    laid(k, id, bone, sw, mat, [(u, v, w, half, up) for u, w in path], W, V, 7, near)


def character(k):
    k.pen = 0.10
    for tag, w in (("right", -0.9), ("left", 0.9)):
        k.box("bearer-" + tag, "bearers", "sunflower", WOOD, 0.0, 0.040, w, 0.350, 0.040, 0.050)
        k.egg("foam-" + tag, "foam", "grass", FOAM, "y", [(0.291, 0.0, 0.288, 0.046), (0.308, 0.0, 0.298, 0.058), (0.352, 0.0, 0.298, 0.058), (0.369, 0.0, 0.288, 0.046)], exponent=7, cz=w)
    for tag, bone in BEAMS:
        loaf(k, tag + "-back", bone, "sky", PAINT, 0.0, -0.095, -1.480, 1.480, 0.280, 0.010)
        loaf(k, tag + "-well", bone, "shade", ZINC, 0.0, -0.065, -1.470, 1.470, 0.270, 0.018)
        loop(k, tag + "-wall", bone, "sky", PAINT, 0.0, -0.005, 0.282, 1.482, 0.030, 0.013, 0.100, dict(e=1.30, f=0.300, p=0.02))
        loop(k, tag + "-lip", bone, "sky", PAINT, 0.0, 0.088, 0.285, 1.485, 0.034, 0.015, 0.017, dict(e=1.35, f=0.302))
        mouth(k, tag + "-spigot", bone, "cream", ZINC, -0.015, -1.530, 0.071, 0.014, 0.032)
        k.own_wheel(tag + "-throat", bone, "ink", ZINC, (0.0, -0.015, -1.503), 0.066, 0.005)
        mouth(k, tag + "-seal", bone, "ink", SEAL, -0.015, -1.541, 0.084, 0.005, 0.005, dict(e=-0.05, p=0.01, f=0.01))
        k.own_bead(tag + "-tape", bone, "sky", TAPE, (0.046, 0.045, -1.535), (0.030, 0.018, 0.022), near=dict(e=0.05, p=0.02, f=0.02))
        for side, u, v in (("rear", -0.182, 0.028), ("front", 0.182, 0.040)):
            k.own_rope("%s-stub-%s" % (tag, side), bone, "cherry", COPPER, (u, v, -1.532), (u, v, -1.415), 0.029, near=dict(e=0.05))
            k.own_wheel("%s-stub-cap-%s" % (tag, side), bone, "ink", CAP, (u, v, -1.556), 0.009, 0.009, near=dict(p=0.02, f=0.02))
        for name, u, w in (("rear-right", -0.319, -1.0), ("rear-left", -0.319, 1.0), ("front-right", 0.319, -1.0), ("front-left", 0.319, 1.0)):
            loaf(k, "%s-bracket-%s" % (tag, name), bone, "cream", ZINC, u, -0.080, w - 0.040, w + 0.040, 0.019, 0.024, dict(f=0.05 if u > 0 else 0.0), 0.010)
            k.own_rope("%s-rod-%s" % (tag, name), bone, "ink", PLATED, (u, -0.052, w), (u, -0.128, w), 0.010, near=dict(f=0.06 if u > 0 else 0.01, e=0.02))
            k.own_bead("%s-cut-%s" % (tag, name), bone, "cherry", PLATED, (u, -0.138, w), (0.017, 0.016, 0.017), near=dict(f=0.07 if u > 0 else 0.02, e=0.04))
        for j, w in enumerate((-1.18, 0.0, 1.18), 1):
            k.own_rope("%s-hinge-%d" % (tag, j), bone, "ink", PLATED, (-0.274, 0.103, w - 0.035), (-0.274, 0.103, w + 0.035), 0.011)
        k.own_bead(tag + "-label", bone, "cream", LABEL, (0.296, -0.010, -1.240), (0.006, 0.034, 0.062), near=dict(f=0.05))
    for tag, bone, runs in (("a", "beam-a", ((-0.62, 0.030), (-0.56, 0.046), (-0.50, 0.024), (0.62, 0.044), (0.68, 0.026))), ("b", "beam-b", ((-0.20, 0.026), (-0.14, 0.046), (-0.08, 0.034), (0.74, 0.028), (0.80, 0.044)))):
        for j, (w, long) in enumerate(runs, 1):
            k.own_bead("%s-dust-%d" % (tag, j), bone, "shade", PAINT, (0.295, 0.066 - long, w), (0.005, long, 0.017), near=dict(f=0.05))
    loaf(k, "b-plenum", "beam-b", "cream", ZINC, 0.0, -0.030, -1.455, 1.455, 0.118, 0.018)
    for side, u in (("rear", -0.205), ("front", 0.205)):
        for j, w in enumerate((-1.26, -0.90, -0.54, -0.18, 0.18, 0.54, 0.90, 1.26), 1):
            coin(k, "b-nozzle-%s-%d" % (side, j), "beam-b", "ink", NOZZLE, u, -0.044, w, 0.016, 0.016, 0.006)
    loaf(k, "b-coil", "beam-b", "shade", FINS, 0.0, 0.008, -1.345, 1.345, 0.140, 0.020)
    for j, w in enumerate((-1.275, -1.125, -0.975, -0.825, -0.675, -0.525, -0.375, -0.225, -0.075, 0.075, 0.225, 0.825, 0.975, 1.125, 1.275), 1):
        loaf(k, "b-fin-%d" % j, "beam-b", "cream", FINS, 0.0, 0.028, w - 0.056, w + 0.056, 0.150, 0.026, blunt=0.012)
    bent(k, "b-fin-bent-1", "beam-b", "cream", FINS, 0.030, [(-0.146, 0.375), (-0.050, 0.366), (0.020, 0.412), (0.090, 0.355), (0.146, 0.372)], 0.050, 0.026)
    bent(k, "b-fin-bent-2", "beam-b", "cream", FINS, 0.026, [(-0.146, 0.528), (-0.060, 0.560), (0.010, 0.522), (0.080, 0.486), (0.146, 0.515)], 0.044, 0.024)
    bent(k, "b-fin-bent-3", "beam-b", "cream", FINS, 0.030, [(-0.146, 0.676), (-0.060, 0.694), (0.030, 0.640), (0.100, 0.690), (0.146, 0.672)], 0.048, 0.026)
    k.own_rope("b-header", "beam-b", "cherry", COPPER, (-0.182, 0.034, -1.408), (0.182, 0.034, -1.408), 0.022, near=dict(e=-0.30))
    for j, u in enumerate((-0.112, -0.056, 0.0, 0.056, 0.112), 1):
        k.own_bead("b-bend-%d" % j, "beam-b", "cherry", COPPER, (u, 0.030, 1.362), (0.022, 0.022, 0.036))
    for tag, bone, du, dv, smudge, dot in LIDS:
        loaf(k, tag + "-plate", bone, "cream", HOLES, du + 0.270, dv - 0.018, -1.440, 1.440, 0.196, 0.013)
        loop(k, tag + "-plate-rim", bone, "cream", HOLES, du + 0.270, dv - 0.018, 0.252, 1.452, 0.030, 0.016, 0.018, dict(f=0.01, p=0.01))
        for j, w in enumerate((-0.490, 0.490), 1):
            for side, u in (("hinge", 0.055), ("latch", 0.485)):
                loaf(k, "%s-bridge-%s-%d" % (tag, side, j), bone, "cream", HOLES, du + u, dv - 0.018, w - 0.032, w + 0.032, 0.026, 0.011, dict(e=-0.30, f=-0.30, p=-0.30), 0.010)
        for j, (u, w, ru, rw) in enumerate(((0.108, -0.96, 0.022, 0.150), (0.430, 0.10, 0.024, 0.190), (0.110, 1.02, 0.020, 0.120)), 1):
            coin(k, "%s-slot-dust-%d" % (tag, j), bone, "shade", HOLES, du + u, dv - 0.018, w, ru, rw, 0.0155, smudge)
        for row, u, places in (("low", 0.180, (-1.28, -0.96, -0.64, -0.32, 0.0, 0.32, 0.64, 0.96, 1.28)), ("mid", 0.270, (-1.12, -0.80, -0.48, -0.16, 0.16, 0.48, 0.80, 1.12)), ("high", 0.360, (-1.28, -0.96, -0.64, -0.32, 0.0, 0.32, 0.64, 0.96, 1.28))):
            for j, w in enumerate(places, 1):
                coin(k, "%s-hole-%s-%d" % (tag, row, j), bone, "ink", HOLES, du + u, dv - 0.018, w, 0.021, 0.021, 0.016, dot)
    return (
        text("The character: two long sky-blue sardine tins lie on each other on green sponges, the upper one with its cream polka-dot lid thrown open over a row of fat cooling teeth; at the end each tin is a face with a round black mouth and two cherry eyes.", "Die Figur: zwei lange himmelblaue Sardinendosen liegen auf grünen Schwämmen übereinander, die obere mit aufgeklapptem cremeweißem Pünktchendeckel über einer Reihe dicker Kühlzähne; am Ende ist jede Dose ein Gesicht mit rundem schwarzem Mund und zwei kirschroten Augen."),
        text("Outer box as in reality. Spigot 170 mm wide instead of 125 mm, copper stubs 58 mm instead of 15 mm, brackets 80 x 48 mm instead of 40 x 8 mm, rods 20 mm with 34 mm cut ends, eighteen fins of about 110 mm instead of 907 thin ones, holes of 42 mm, slots 40 mm wide instead of 18 mm, plate 36 mm thick instead of 18 mm. Thin pen of 0.10 (0.25 mm contour) so that slots and teeth stay open.", "Außenmaß wie in Wirklichkeit. Stutzen 170 mm statt 125 mm breit, Kupferstutzen 58 mm statt 15 mm, Halter 80 x 48 mm statt 40 x 8 mm, Stangen 20 mm mit 34 mm dicken Schnittenden, achtzehn Lamellen von etwa 110 mm statt 907 dünner, Löcher von 42 mm, Schlitze 40 mm statt 18 mm breit, Platte 36 mm statt 18 mm dick. Dünner Stift von 0.10 (0.25 mm Kontur), damit Schlitze und Zähne offen bleiben."),
        text("Each tin is an open tub: one closed wall with a fat lip round a cocoa well. The plates are a rim and a field joined by bridges, so the six slots are real openings. Traces of use: three fins knocked crooked, cocoa dust at the slots and running down the side, rods sawn off with cherry ends, capped copper stubs, a scrap of tape on each spigot, a blank label.", "Jede Dose ist eine offene Wanne: eine geschlossene Wand mit dicker Lippe um eine kakaobraune Mulde. Die Platten bestehen aus Rand und Feld mit Stegen, die sechs Schlitze sind also echte Öffnungen. Gebrauchsspuren: drei schief geschlagene Lamellen, kakaobrauner Staub an den Schlitzen und an der Seite herab, abgesägte Stangen mit kirschroten Enden, verschlossene Kupferstutzen, ein Klebebandrest an jedem Stutzen, ein leeres Schild."),
        text("Coil and nozzles inside the closed lower beam, guide plates, single tubes, nuts, tube sheets, latches, cap rivets.", "Register und Düsen im geschlossenen unteren Balken, Leitbleche, einzelne Rohre, Muttern, Rohrböden, Verriegelungen, Nieten der Endkappen."),
    )


def toy(k):
    k.pen = 0.07
    for tag, w in (("right", -0.9), ("left", 0.9)):
        k.box("bearer-" + tag, "bearers", "sunflower", WOOD, 0.0, 0.040, w, 0.350, 0.040, 0.060)
        k.egg("foam-" + tag, "foam", "grass", FOAM, "y", [(0.291, 0.0, 0.286, 0.056), (0.310, 0.0, 0.298, 0.070), (0.350, 0.0, 0.298, 0.070), (0.369, 0.0, 0.286, 0.056)], exponent=7, cz=w)
    for tag, bone in BEAMS:
        loaf(k, tag + "-back", bone, "sky", PAINT, 0.0, -0.094, -1.476, 1.476, 0.276, 0.011)
        loaf(k, tag + "-well", bone, "shade", ZINC, 0.0, -0.062, -1.466, 1.466, 0.266, 0.020)
        loop(k, tag + "-wall", bone, "sky", PAINT, 0.0, -0.005, 0.280, 1.480, 0.040, 0.016, 0.100, dict(e=1.30, f=0.300, p=0.02))
        loop(k, tag + "-lip", bone, "sky", PAINT, 0.0, 0.085, 0.281, 1.481, 0.042, 0.019, 0.020, dict(e=1.35, f=0.302))
        mouth(k, tag + "-spigot", bone, "cream", ZINC, -0.014, -1.532, 0.072, 0.018, 0.033)
        k.own_wheel(tag + "-throat", bone, "ink", ZINC, (0.0, -0.014, -1.504), 0.066, 0.006)
        for side, u, v in (("rear", -0.188, 0.022), ("front", 0.188, 0.030)):
            k.own_rope("%s-stub-%s" % (tag, side), bone, "cherry", COPPER, (u, v, -1.527), (u, v, -1.410), 0.035, near=dict(e=0.05))
            k.own_wheel("%s-stub-cap-%s" % (tag, side), bone, "ink", CAP, (u, v, -1.555), 0.010, 0.010, near=dict(p=0.02, f=0.02))
        for name, u, w in (("rear-right", -0.320, -1.0), ("rear-left", -0.320, 1.0), ("front-right", 0.320, -1.0), ("front-left", 0.320, 1.0)):
            loaf(k, "%s-bracket-%s" % (tag, name), bone, "cream", ZINC, u, -0.074, w - 0.048, w + 0.048, 0.021, 0.030, dict(f=0.05 if u > 0 else 0.0), 0.012)
            k.own_rope("%s-rod-%s" % (tag, name), bone, "ink", PLATED, (u, -0.046, w), (u, -0.140, w), 0.014, near=dict(f=0.06 if u > 0 else 0.01, e=0.02))
        k.own_bead(tag + "-label", bone, "cream", LABEL, (0.296, -0.012, -1.230), (0.006, 0.038, 0.072), near=dict(f=0.05))
    for tag, bone, runs in (("a", "beam-a", ((-0.60, 0.034), (-0.51, 0.050), (0.64, 0.044))), ("b", "beam-b", ((-0.18, 0.036), (-0.09, 0.050), (0.76, 0.040)))):
        for j, (w, long) in enumerate(runs, 1):
            k.own_bead("%s-dust-%d" % (tag, j), bone, "shade", PAINT, (0.295, 0.058 - long, w), (0.005, long, 0.026), near=dict(f=0.05))
    loaf(k, "b-coil", "beam-b", "shade", FINS, 0.0, 0.004, -1.330, 1.330, 0.138, 0.024)
    for j, w in enumerate((-1.215, -0.945, -0.675, -0.405, -0.135, 0.135, 0.945, 1.215), 1):
        loaf(k, "b-fin-%d" % j, "beam-b", "cream", FINS, 0.0, 0.026, w - 0.105, w + 0.105, 0.150, 0.028, blunt=0.018)
    bent(k, "b-fin-bent-1", "beam-b", "cream", FINS, 0.026, [(-0.146, 0.410), (-0.050, 0.385), (0.040, 0.455), (0.146, 0.400)], 0.090, 0.028)
    bent(k, "b-fin-bent-2", "beam-b", "cream", FINS, 0.026, [(-0.146, 0.668), (-0.050, 0.690), (0.040, 0.705), (0.146, 0.655)], 0.084, 0.026)
    k.own_rope("b-header", "beam-b", "cherry", COPPER, (-0.188, 0.028, -1.400), (0.188, 0.028, -1.400), 0.028, near=dict(e=-0.30))
    for j, u in enumerate((-0.095, 0.0, 0.095), 1):
        k.own_bead("b-bend-%d" % j, "beam-b", "cherry", COPPER, (u, 0.026, 1.362), (0.033, 0.026, 0.045))
    for tag, bone, du, dv, smudge, dot in LIDS:
        loaf(k, tag + "-plate", bone, "cream", HOLES, du + 0.270, dv - 0.021, -1.430, 1.430, 0.183, 0.015)
        loop(k, tag + "-plate-rim", bone, "cream", HOLES, du + 0.270, dv - 0.021, 0.249, 1.446, 0.036, 0.019, 0.021, dict(f=0.01, p=0.01))
        for side, u in (("hinge", 0.062), ("latch", 0.478)):
            loaf(k, "%s-bridge-%s" % (tag, side), bone, "cream", HOLES, du + u, dv - 0.021, -0.046, 0.046, 0.032, 0.013, dict(e=-0.30, f=-0.30, p=-0.30), 0.012)
        for j, (u, w, ru, rw) in enumerate(((0.126, -0.92, 0.028, 0.200), (0.414, 0.66, 0.028, 0.220)), 1):
            coin(k, "%s-slot-dust-%d" % (tag, j), bone, "shade", HOLES, du + u, dv - 0.021, w, ru, rw, 0.018, smudge)
        for row, u, places in (("low", 0.212, (-1.20, -0.80, -0.40, 0.0, 0.40, 0.80, 1.20)), ("high", 0.328, (-1.00, -0.60, -0.20, 0.20, 0.60, 1.00))):
            for j, w in enumerate(places, 1):
                coin(k, "%s-hole-%s-%d" % (tag, row, j), bone, "ink", HOLES, du + u, dv - 0.021, w, 0.027, 0.027, 0.019, dot)
    return (
        text("The toy: two sky-blue tins on green sponges, the upper lid open and full of dots, ten cooling teeth inside, a mouth and two eyes at the end.", "Das Spielzeug: zwei himmelblaue Dosen auf grünen Schwämmen, der obere Deckel offen und voller Punkte, zehn Kühlzähne darin, am Ende ein Mund und zwei Augen."),
        text("Spigot 180 mm, stubs 70 mm, brackets 96 x 60 mm, rods 28 mm, ten fins of 170 to 210 mm, holes of 54 mm, slots 47 mm wide, plate 42 mm thick. Pen 0.07 (0.175 mm contour).", "Stutzen 180 mm, Kupferstutzen 70 mm, Halter 96 x 60 mm, Stangen 28 mm, zehn Lamellen von 170 bis 210 mm, Löcher von 54 mm, Schlitze 47 mm breit, Platte 42 mm dick. Stift 0.07 (0,175 mm Kontur)."),
        text("Eighteen fins became ten, 26 holes thirteen, six slots four, five bends three. Tubs and slots stay open. Traces of use: two crooked fins, dust at the slots and on the side, sawn rods, capped stubs, blank label.", "Aus achtzehn Lamellen wurden zehn, aus 26 Löchern dreizehn, aus sechs Schlitzen vier, aus fünf Bögen drei. Wannen und Schlitze bleiben offen. Gebrauchsspuren: zwei schiefe Lamellen, Staub an den Schlitzen und an der Seite, abgesägte Stangen, verschlossene Stutzen, leeres Schild."),
        text("Nozzles, plenum, hinges, seal, tape scrap, cherry rod ends.", "Düsen, Luftkasten, Scharniere, Dichtung, Klebebandrest, kirschrote Stangenenden."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, w in (("right", -0.9), ("left", 0.9)):
        k.box("bearer-" + tag, "bearers", "sunflower", WOOD, 0.0, 0.040, w, 0.350, 0.040, 0.080)
        k.box("foam-" + tag, "foam", "grass", FOAM, 0.0, 0.330, w, 0.298, 0.040, 0.090)
    for tag, bone in BEAMS:
        loaf(k, tag + "-back", bone, "sky", PAINT, 0.0, -0.091, -1.462, 1.462, 0.262, 0.014)
        loaf(k, tag + "-well", bone, "shade", ZINC, 0.0, -0.060, -1.458, 1.458, 0.258, 0.020)
        loop(k, tag + "-wall", bone, "sky", PAINT, 0.0, 0.0, 0.274, 1.474, 0.050, 0.026, 0.105, dict(e=1.30, f=0.300, p=0.10))
        mouth(k, tag + "-spigot", bone, "cream", ZINC, -0.008, -1.532, 0.070, 0.027, 0.030)
        k.own_wheel(tag + "-throat", bone, "ink", ZINC, (0.0, -0.008, -1.506), 0.060, 0.008)
        for side, u in (("rear", -0.195), ("front", 0.195)):
            k.own_rope("%s-stub-%s" % (tag, side), bone, "cherry", COPPER, (u, 0.034, -1.520), (u, 0.034, -1.400), 0.038, near=dict(e=0.08))
        for name, u, w in (("rear-right", -0.322, -1.0), ("rear-left", -0.322, 1.0), ("front-right", 0.322, -1.0), ("front-left", 0.322, 1.0)):
            k.own_rope("%s-rod-%s" % (tag, name), bone, "ink", PLATED, (u, -0.050, w), (u, -0.132, w), 0.022, near=dict(f=0.06 if u > 0 else 0.01, e=0.02))
    k.own_bead("a-dust", "beam-a", "shade", PAINT, (0.299, 0.010, -0.52), (0.008, 0.055, 0.050), near=dict(f=0.05))
    k.own_bead("b-dust", "beam-b", "shade", PAINT, (0.299, 0.010, -0.10), (0.008, 0.055, 0.050), near=dict(f=0.05))
    loaf(k, "b-coil", "beam-b", "shade", FINS, 0.0, -0.005, -1.300, 1.300, 0.135, 0.030)
    for j, w in enumerate((-1.08, -0.65, -0.22, 1.08), 1):
        loaf(k, "b-fin-%d" % j, "beam-b", "cream", FINS, 0.0, 0.020, w - 0.165, w + 0.165, 0.150, 0.032, blunt=0.030)
    bent(k, "b-fin-bent", "beam-b", "cream", FINS, 0.020, [(-0.146, 0.390), (-0.050, 0.350), (0.050, 0.510), (0.146, 0.450)], 0.145, 0.032)
    k.own_rope("b-header", "beam-b", "cherry", COPPER, (-0.195, 0.020, -1.385), (0.195, 0.020, -1.385), 0.036, near=dict(e=-0.30))
    for tag, bone, du, dv, smudge, dot in LIDS:
        loaf(k, tag + "-plate", bone, "cream", HOLES, du + 0.270, dv - 0.026, -1.425, 1.425, 0.160, 0.020)
        loop(k, tag + "-plate-rim", bone, "cream", HOLES, du + 0.270, dv - 0.026, 0.242, 1.440, 0.044, 0.028, 0.026, dict(f=0.01, p=0.01))
        coin(k, tag + "-slot-dust", bone, "shade", HOLES, du + 0.270, dv - 0.026, 0.95, 0.075, 0.170, 0.023, smudge)
        for j, w in enumerate((-1.10, -0.66, -0.22, 0.22, 0.60), 1):
            coin(k, "%s-hole-%d" % (tag, j), bone, "ink", HOLES, du + 0.270, dv - 0.026, w, 0.044, 0.044, 0.024, dot)
    return (
        text("The pictogram: two sky-blue tins with green sponges between them, a dotted cream lid standing open, five cooling teeth.", "Das Piktogramm: zwei himmelblaue Dosen mit grünen Schwämmen dazwischen, ein offen stehender cremeweißer Pünktchendeckel, fünf Kühlzähne."),
        text("Tub walls 52 mm, spigot 194 mm, stubs 76 mm, rods 44 mm, fins 330 mm, holes 88 mm, plate 52 mm thick, foam and bearers 160 to 180 mm along the beam. Pen 0.05 (0.125 mm contour).", "Wannenwände 52 mm, Stutzen 194 mm, Kupferstutzen 76 mm, Stangen 44 mm, Lamellen 330 mm, Löcher 88 mm, Platte 52 mm dick, Schaumstoff und Kanthölzer 160 bis 180 mm längs des Balkens. Stift 0.05 (0,125 mm Kontur)."),
        text("Lip and wall are one strip, bracket and rod one ink peg, one row of five holes per plate, one long slot per side. The tub stays open. Traces of use: one crooked fin, one dust cloud per side and plate, sawn rods.", "Lippe und Wand sind ein Band, Halter und Stange ein Tintenzapfen, eine Reihe von fünf Löchern je Platte, ein langer Schlitz je Seite. Die Wanne bleibt offen. Gebrauchsspuren: eine schiefe Lamelle, eine Staubwolke je Seite und Platte, abgesägte Stangen."),
        text("Labels, stub caps, brackets, bends, and everything already dropped at 1:100.", "Schilder, Stutzenkappen, Halter, Bögen und alles, was schon bei 1:100 entfiel."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, w in (("right", -0.9), ("left", 0.9)):
        k.box("bearer-" + tag, "bearers", "sunflower", WOOD, 0.0, 0.040, w, 0.350, 0.040, 0.120)
        k.box("foam-" + tag, "foam", "grass", FOAM, 0.0, 0.330, w, 0.298, 0.040, 0.130)
    loaf(k, "a-block", "beam-a", "sky", PAINT, 0.0, 0.0, -1.500, 1.500, 0.300, 0.105, dict(e=1.30, f=0.300), 0.040)
    loaf(k, "b-back", "beam-b", "sky", PAINT, 0.0, -0.088, -1.440, 1.440, 0.240, 0.017)
    loaf(k, "b-well", "beam-b", "shade", ZINC, 0.0, -0.054, -1.434, 1.434, 0.234, 0.018)
    loop(k, "b-wall", "beam-b", "sky", PAINT, 0.0, 0.0, 0.258, 1.458, 0.080, 0.042, 0.105, dict(e=1.30, f=0.300, p=0.10))
    loaf(k, "b-coil", "beam-b", "cream", FINS, 0.0, -0.005, -1.300, 1.300, 0.140, 0.030, blunt=0.050)
    for tag, bone in BEAMS:
        k.own_rope(tag + "-spigot", bone, "ink", ZINC, (0.0, -0.010, -1.500), (0.0, -0.010, -1.505), 0.070)
    loaf(k, "b-plate", "plate-b", "cream", HOLES, 0.270, -0.035, -1.440, 1.440, 0.264, 0.035, blunt=0.050)
    for j, w in enumerate((-0.95, -0.10), 1):
        coin(k, "b-hole-%d" % j, "plate-b", "ink", HOLES, 0.270, -0.035, w, 0.090, 0.090, 0.038, dict(f=0.07, p=0.46))
    coin(k, "b-slot-dust", "plate-b", "shade", HOLES, 0.270, -0.035, 0.80, 0.110, 0.240, 0.038, dict(f=0.05, p=0.45))
    return (
        text("The confetti: two sky-blue bars with green and sunflower dashes under them and a cream domino standing open behind.", "Das Konfetti: zwei himmelblaue Balken mit grünen und sonnengelben Strichen darunter und ein cremeweißer Dominostein, der dahinter offen steht."),
        text("Tub wall 84 mm, spigot a 140 mm ink ball, plate 70 mm thick with two holes of 180 mm and one dust cloud of 480 mm, foam 260 mm and bearers 240 mm along the beam. Pen 0.04, the thinnest contour that prints (0.1 mm).", "Wannenwand 84 mm, Stutzen als 140 mm dicke Tintenkugel, Platte 70 mm dick mit zwei Löchern von 180 mm und einer Staubwolke von 480 mm, Schaumstoff 260 mm und Kanthölzer 240 mm längs des Balkens. Stift 0.04, die dünnste druckbare Kontur (0,1 mm)."),
        text("The lower beam is one closed bar with its plate inside; the upper one stays an open tub with one cream coil, and its plate stays a lid of its own. Trace of use: the dust cloud on the plate.", "Der untere Balken ist ein geschlossener Riegel samt Platte; der obere bleibt eine offene Wanne mit einem cremeweißen Register, und seine Platte bleibt ein eigener Deckel. Gebrauchsspur: die Staubwolke auf der Platte."),
        text("Fins, copper stubs, rods, slots, dust on the side.", "Lamellen, Kupferstutzen, Stangen, Schlitze, Staub an der Seite."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
