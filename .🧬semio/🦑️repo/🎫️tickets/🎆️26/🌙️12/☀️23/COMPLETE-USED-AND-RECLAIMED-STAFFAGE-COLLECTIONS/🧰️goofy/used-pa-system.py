"""🔊 Goofy used PA system: every number placed by hand (rest-pose metres: ahead, up, left; the fronts of the two speakers and of the mixer look towards the side elevation, the left speaker stands at -0.85 m, the right one at +0.85 m).

Usage: python3 used-pa-system.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-pa-system.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🔌️appliances/used-pa-system"
CAB, GRILLE, DRIVER, CORNER, BLACK, STAND, POLE, COLLAR, RUBBER = "painted-plywood", "grille-steel", "driver", "corner-plastic", "black-steel", "stand-steel", "pole-steel", "collar-nylon", "rubber"
CASE, PANEL, KNOB, HANDLE, CABLE, PLUG, TAPE = "case-vinyl", "panel-steel", "knob-plastic", "handle-rubber", "cable-rubber", "plug-metal", "gaffer-tape"
SIDES = (("l", -0.85, -1), ("r", 0.85, 1))
LEGS = (("front", 0.0, -1.0), ("inner", 0.866, 0.5), ("outer", -0.866, 0.5))
ROWS = (("a", "cherry"), ("b", "sunflower"), ("c", "grass"))


def flank(z):
    """📐 Half width of the trapezoidal cabinet at the depth z."""
    return 0.1575 - 0.209 * z


def cabinet(k, side, cx):
    """📦 The cherry cabinet: wide front, narrow back, a soap bar in elevation."""
    k.egg("cabinet-" + side, "spk-" + side, "cherry", CAB, "z", [(-0.170, cx, 0.186, 0.298), (-0.150, cx, 0.1925, 0.3075), (0.150, cx, 0.128, 0.3075), (0.1675, cx, 0.122, 0.298)], exponent=7, cz=1.3675)


def on_flank(k, id, bone, sw, mat, cx, s, z0, z1, cy, ry, thick):
    """🏷️ A flat plate that follows the slanted flank of a cabinet from the depth z0 to z1 (s: -1 the side towards -x, 1 towards +x)."""
    rows = [(z0, 0.8, 0.85), (z0 + 0.012, 1.0, 1.0), (z1 - 0.012, 1.0, 1.0), (z1, 0.8, 0.85)]
    k.egg(id, bone, sw, mat, "z", [(z, cx + s * (flank(z) + thick * 0.4), thick * a, ry * b) for z, a, b in rows], exponent=4, cz=cy)


def tripod(k, side, cx, mast, leg, reach, foot):
    """🦵 Mast and three splayed legs of a stand as ink hoses; the legs end at the radius reach and the height foot."""
    bone = "stand-" + side
    k.bar("mast-" + side, bone, "ink", STAND, (cx, 0.12 + mast, 0.0), (cx, 1.02 - mast, 0.0), mast)
    for tag, dx, dz in LEGS:
        k.bar("leg-%s-%s" % (side, tag), bone, "ink", STAND, (cx + dx * 0.04, 0.60, dz * 0.04), (cx + dx * reach, foot, dz * reach), leg)


def coil(k, side, cx, corners, r):
    """➰ The spare cable coil round the foot of the drop: a ring of sausages on the floor."""
    for i in range(len(corners)):
        (ax, az), (bx, bz) = corners[i], corners[(i + 1) % len(corners)]
        k.bar("coil-%s-%d" % (side, i + 1), "cable-" + side, "ink", CABLE, (cx + ax, r + 0.002, 0.2125 + az), (cx + bx, r + 0.002, 0.2125 + bz), r)


def run(k, side, o, r, rise=None):
    """〰️ The speaker cable on the floor from the stand to the back of the mixer, each side with its own wobble."""
    y = r + 0.002
    wobble = (0.2125, 0.245, 0.200, 0.235, 0.215) if o < 0 else (0.2125, 0.180, 0.245, 0.190, 0.210)
    points = [(o * x, y, z, r) for x, z in zip((0.85, 0.55, 0.25, 0.0, -0.10), wobble)]
    k.bend("run-" + side, "cable-" + side, "ink", CABLE, points + ([(o * -0.20, rise, 0.17, r)] if rise else []))


def character(k):
    k.pen = 0.14
    for side, cx, o in SIDES:
        spk, stand, cable = "spk-" + side, "stand-" + side, "cable-" + side
        k.bar("pole-" + side, "pole-" + side, "cream", POLE, (cx, 0.18, 0.0), (cx, 1.12, 0.0), 0.017)
        tripod(k, side, cx, 0.022, 0.016, 0.53, 0.035)
        for tag, dx, dz in LEGS:
            k.bead("cap-%s-%s" % (side, tag), stand, "ink", RUBBER, (cx + dx * 0.545, 0.025, dz * 0.545), (0.027, 0.025, 0.027))
            k.bar("brace-%s-%s" % (side, tag), stand, "ink", STAND, (cx + dx * 0.035, 0.30, dz * 0.035), (cx + dx * 0.27, 0.335, dz * 0.27), 0.008)
        k.bead("hinge-" + side, stand, "shade", COLLAR, (cx, 0.60, 0.0), (0.042, 0.032, 0.042))
        k.bead("slider-" + side, stand, "shade", COLLAR, (cx, 0.30, 0.0), (0.038, 0.026, 0.038))
        k.bead("clamp-" + side, stand, "shade", COLLAR, (cx, 1.02, 0.0), (0.034, 0.026, 0.034))
        k.bar("clamp-knob-" + side, stand, "shade", COLLAR, (cx + o * 0.030, 1.02, 0.0), (cx + o * 0.085, 1.02, 0.0), 0.012, 0.020)
        k.bar("chip-mast-" + side, stand, "cream", STAND, (cx, 0.80 if o < 0 else 0.45, 0.0), (cx, 0.84 if o < 0 else 0.49, 0.0), 0.0235)
        k.bar("chip-leg-" + side, stand, "cream", STAND, (cx, 0.278, -0.319) if o < 0 else (cx + 0.277, 0.278, 0.160), (cx, 0.244, -0.349) if o < 0 else (cx + 0.302, 0.244, 0.175), 0.0175)
        cabinet(k, side, cx)
        k.box("grille-" + side, spk, "shade", GRILLE, cx, 1.3675, -0.178, 0.150, 0.260, 0.008)
        k.bead("woofer-" + side, spk, "ink", DRIVER, (cx, 1.25, -0.187), (0.125, 0.125, 0.004))
        k.bead("woofer-cone-" + side, spk, "shade", DRIVER, (cx, 1.25, -0.191), (0.090, 0.090, 0.004))
        k.bead("woofer-cap-" + side, spk, "ink", DRIVER, (cx, 1.25, -0.195), (0.035, 0.035, 0.004))
        k.box("horn-" + side, spk, "ink", DRIVER, cx, 1.535, -0.1875, 0.100, 0.050, 0.004)
        dx, dy = (-0.112, 1.145) if o < 0 else (0.115, 1.590)
        k.bead("dent-" + side, spk, "cream", GRILLE, (cx + dx, dy, -0.1875), (0.032, 0.030, 0.004))
        k.bar("dent-crease-" + side, spk, "ink", GRILLE, (cx + dx - 0.022, dy + 0.012, -0.193), (cx + dx + 0.022, dy - 0.012, -0.193), 0.009, 0.005)
        k.bar("scratch-" + side, spk, "cream", GRILLE, (cx + o * 0.02, 1.440 if o < 0 else 1.130, -0.189), (cx + o * 0.13, 1.405 if o < 0 else 1.160, -0.189), 0.012, 0.006)
        scuffed = ("bottom-front-a", "bottom-front-b") if o < 0 else ("top-front-a", "bottom-front-b")
        for level, y in (("bottom", 1.090), ("top", 1.650)):
            for tag, x, z in (("front-a", -0.180, -0.150), ("front-b", 0.180, -0.150), ("rear-a", -0.110, 0.150), ("rear-b", 0.110, 0.150)):
                name = "%s-%s" % (level, tag)
                k.bead("corner-%s-%s" % (side, name), spk, "shade" if name in scuffed else "ink", CORNER, (cx + x, y, z), (0.032, 0.032, 0.032))
        for tag, s in (("a", -1), ("b", 1)):
            on_flank(k, "handle-%s-%s" % (side, tag), spk, "ink", BLACK, cx, s, -0.066, 0.074, 1.50, 0.080, 0.014)
        on_flank(k, "label-" + side, spk, "cream", TAPE, cx, 1, -0.070, 0.050, 1.22, 0.045, 0.006)
        k.bar("scrape-" + side, spk, "cream", CAB, (cx + flank(-0.10) + 0.003, 1.130, -0.10), (cx + flank(0.08) + 0.003, 1.100, 0.08), 0.012, 0.006)
        k.box("connector-plate-" + side, spk, "ink", BLACK, cx, 1.26, 0.1715, 0.070, 0.050, 0.006)
        k.bar("plug-" + side, spk, "cream", PLUG, (cx, 1.26, 0.180), (cx, 1.26, 0.2125), 0.014)
        for tag, x, z in (("front-a", -0.13, -0.1175), ("front-b", 0.13, -0.1175), ("rear-a", -0.085, 0.1175), ("rear-b", 0.085, 0.1175)):
            k.bead("foot-%s-%s" % (side, tag), spk, "ink", RUBBER, (cx + x, 1.052, z), (0.022, 0.010, 0.022))
        k.bead("flange-" + side, spk, "ink", BLACK, (cx, 1.054, 0.0), (0.050, 0.008, 0.050))
        k.box("tape-" + side, spk, "sunflower", TAPE, cx + (-0.02 if o < 0 else 0.08), 1.677, -0.1135, 0.060, 0.003, 0.030)
        k.bar("cable-end-" + side, spk, "ink", CABLE, (cx, 1.26, 0.2125), (cx, 0.62, 0.2125), 0.013)
        k.bar("drop-" + side, cable, "ink", CABLE, (cx, 0.016, 0.2125), (cx, 1.21, 0.2125), 0.012)
        coil(k, side, cx, ((0.10, 0.0), (0.0, 0.10), (-0.10, 0.0), (0.0, -0.10)), 0.012)
        run(k, side, o, 0.012)
        k.bar("rise-" + side, cable, "ink", CABLE, (o * -0.10, 0.014, 0.215 if o < 0 else 0.210), (o * -0.20, 0.15, 0.17), 0.012)
        k.bead("mixer-plug-" + side, cable, "cream", PLUG, (o * -0.20, 0.15, 0.155), (0.020, 0.020, 0.026))
    k.box("case", "mixer", "sky", CASE, 0.0, 0.156, 0.0, 0.24, 0.144, 0.14)
    k.box("panel", "mixer", "shade", PANEL, 0.0, 0.16, -0.144, 0.225, 0.1275, 0.004)
    for (row, sw), y in zip(ROWS, (0.245, 0.190, 0.135)):
        for i, x in enumerate((-0.190, -0.135, -0.080, -0.025, 0.030)):
            k.bead("knob-%s-%d" % (row, i + 1), "mixer", sw, KNOB, (x, y, -0.152), (0.020, 0.020, 0.008))
    k.box("scribble-strip", "mixer", "cream", TAPE, -0.080, 0.075, -0.1495, 0.135, 0.022, 0.0025)
    k.bend("scribble", "mixer", "ink", TAPE, [(-0.190, 0.070, -0.153, 0.008), (-0.150, 0.083, -0.153, 0.008), (-0.110, 0.068, -0.153, 0.008), (-0.070, 0.083, -0.153, 0.008), (-0.030, 0.070, -0.153, 0.008), (0.020, 0.080, -0.153, 0.008)])
    k.box("worn-patch", "mixer", "cream", PANEL, 0.150, 0.105, -0.1495, 0.072, 0.042, 0.0025)
    k.bead("master-1", "mixer", "sky", KNOB, (0.115, 0.105, -0.153), (0.027, 0.027, 0.010))
    k.bead("master-2", "mixer", "sky", KNOB, (0.185, 0.105, -0.153), (0.027, 0.027, 0.010))
    k.bar("handle", "mixer", "ink", HANDLE, (-0.08, 0.316, 0.0), (0.08, 0.316, 0.0), 0.014)
    for tag, x, z in (("front-a", -0.19, -0.10), ("front-b", 0.19, -0.10), ("rear-a", -0.19, 0.10), ("rear-b", 0.19, 0.10)):
        k.bead("mixer-foot-" + tag, "mixer", "ink", RUBBER, (x, 0.008, z), (0.020, 0.008, 0.020))
    k.box("fan-grille", "mixer", "ink", PANEL, 0.243, 0.17, 0.02, 0.004, 0.07, 0.07)
    k.box("mains-inlet", "mixer", "shade", KNOB, 0.17, 0.06, 0.143, 0.022, 0.020, 0.006)
    k.bar("mains-drop", "mixer", "ink", CABLE, (0.17, 0.06, 0.150), (0.17, 0.014, 0.33), 0.012)
    k.bar("mains-run", "mixer", "ink", CABLE, (0.17, 0.014, 0.33), (0.50, 0.014, 0.395), 0.012)
    k.bead("mains-plug", "mixer", "cream", KNOB, (0.535, 0.022, 0.397), (0.032, 0.020, 0.024))
    k.box("sticker", "mixer", "sunflower", TAPE, -0.155, 0.3015, 0.06, 0.045, 0.003, 0.030)
    return (
        text("The character: two cherry speaker boxes with a grey grille, a black woofer ring and a horn slot ride on black three-legged hose stands, between them a little blue mixer with three rows of red, yellow and green knobs, and black cable worms with a coil at each stand foot.", "Die Figur: zwei kirschrote Lautsprecherkisten mit grauem Gitter, schwarzem Tieftönerring und Hornschlitz reiten auf schwarzen dreibeinigen Schlauchstativen, dazwischen ein kleines blaues Mischpult mit drei Reihen roter, gelber und grüner Knöpfe, und schwarze Kabelwürmer mit einem Ring an jedem Stativfuß."),
        text("Masts 44 mm instead of 38 mm, legs 32 mm instead of 25 mm, braces 16 mm instead of 10 mm, cables 24 mm instead of 8 mm, ball corners 64 mm instead of 40 mm, fifteen knobs of 40 mm stand for forty of 16 mm, masters 54 mm, foot caps 54 mm; the grille is drawn in to 300 by 520 mm so that the cherry frame survives the contour; pen 0.14 (0.35 mm contour); the outer box is the realistic one.", "Masten 44 mm statt 38 mm, Beine 32 mm statt 25 mm, Streben 16 mm statt 10 mm, Kabel 24 mm statt 8 mm, Kugelecken 64 mm statt 40 mm, fünfzehn Knöpfe von 40 mm stehen für vierzig von 16 mm, Masterknöpfe 54 mm, Fußkappen 54 mm; das Gitter ist auf 300 mal 520 mm eingezogen, damit der kirschrote Rahmen die Kontur übersteht; Stift 0,14 (0,35 mm Kontur); der Außenkasten ist der realistische."),
        text("The bulged grille is a flat soap bar, the woofer a ring of three discs, the coil a ring of four sausages, the handle dishes flat plates on the flanks. Traces of use: on each grille a cream dent with an ink crease (lower left on the left speaker, upper right on the right one) and a cream scratch, two of eight ball corners scuffed grey, a yellow tape strip on each cabinet top, the cream inventory label with a scrape below on the flank, cream paint chips on mast and leg of each stand, the cream scribble strip under the channel knobs and the cream worn patch round the master knobs, a yellow sticker on the mixer.", "Das gewölbte Gitter ist ein flaches Seifenstück, der Tieftöner ein Ring aus drei Scheiben, der Kabelring vier Würste, die Griffschalen flache Platten auf den Flanken. Gebrauchsspuren: auf jedem Gitter eine cremeweiße Delle mit Knick in Tusche (links unten am linken, rechts oben am rechten Lautsprecher) und ein cremeweißer Kratzer, zwei von acht Kugelecken grau abgestoßen, ein gelber Klebebandstreifen auf jedem Gehäusedeckel, das cremeweiße Inventaretikett mit Schramme darunter auf der Flanke, cremeweiße Lackabplatzer an Mast und Bein jedes Stativs, der cremeweiße Beschriftungsstreifen unter den Kanalknöpfen und die cremeweiße abgegriffene Stelle um die Masterknöpfe, ein gelber Aufkleber auf dem Mischpult."),
        text("Mesh of the grilles, recess of the handle dishes, 25 of the 40 channel knobs and the third master knob, slots of the fan grille.", "Geflecht der Gitter, Mulde der Griffschalen, 25 der 40 Kanalknöpfe und der dritte Masterknopf, Schlitze des Lüftergitters."),
    )


def toy(k):
    k.pen = 0.11
    for side, cx, o in SIDES:
        spk, stand, cable = "spk-" + side, "stand-" + side, "cable-" + side
        k.bar("pole-" + side, "pole-" + side, "cream", POLE, (cx, 0.18, 0.0), (cx, 1.12, 0.0), 0.017)
        tripod(k, side, cx, 0.022, 0.016, 0.525, 0.040)
        for tag, dx, dz in LEGS:
            k.bead("cap-%s-%s" % (side, tag), stand, "ink", RUBBER, (cx + dx * 0.540, 0.030, dz * 0.540), (0.030, 0.030, 0.030))
            k.bar("brace-%s-%s" % (side, tag), stand, "ink", STAND, (cx + dx * 0.035, 0.30, dz * 0.035), (cx + dx * 0.27, 0.335, dz * 0.27), 0.009)
        k.bead("hinge-" + side, stand, "shade", COLLAR, (cx, 0.60, 0.0), (0.046, 0.036, 0.046))
        k.bead("slider-" + side, stand, "shade", COLLAR, (cx, 0.30, 0.0), (0.042, 0.030, 0.042))
        k.bar("clamp-" + side, stand, "shade", COLLAR, (cx - o * 0.010, 1.015, 0.0), (cx + o * 0.075, 1.015, 0.0), 0.030, 0.022)
        k.bar("chip-mast-" + side, stand, "cream", STAND, (cx, 0.79 if o < 0 else 0.44, 0.0), (cx, 0.85 if o < 0 else 0.50, 0.0), 0.024)
        cabinet(k, side, cx)
        k.box("grille-" + side, spk, "shade", GRILLE, cx, 1.3675, -0.179, 0.135, 0.245, 0.009)
        k.bead("woofer-" + side, spk, "ink", DRIVER, (cx, 1.255, -0.189), (0.120, 0.120, 0.004))
        k.bead("woofer-cone-" + side, spk, "shade", DRIVER, (cx, 1.255, -0.193), (0.078, 0.078, 0.004))
        k.box("horn-" + side, spk, "ink", DRIVER, cx, 1.535, -0.1895, 0.095, 0.048, 0.004)
        dx, dy = (-0.090, 1.165) if o < 0 else (0.090, 1.570)
        k.bead("dent-" + side, spk, "cream", GRILLE, (cx + dx, dy, -0.197), (0.045, 0.040, 0.004))
        scuffed = ("bottom-front-a", "bottom-front-b") if o < 0 else ("top-front-a", "bottom-front-b")
        for level, y in (("bottom", 1.098), ("top", 1.640)):
            for tag, x in (("front-a", -0.172), ("front-b", 0.172)):
                name = "%s-%s" % (level, tag)
                k.bead("corner-%s-%s" % (side, name), spk, "shade" if name in scuffed else "ink", CORNER, (cx + x, y, -0.146), (0.038, 0.038, 0.038))
        for tag, s in (("a", -1), ("b", 1)):
            on_flank(k, "handle-%s-%s" % (side, tag), spk, "ink", BLACK, cx, s, -0.070, 0.078, 1.50, 0.085, 0.016)
        on_flank(k, "label-" + side, spk, "cream", TAPE, cx, 1, -0.080, 0.060, 1.22, 0.055, 0.007)
        k.bar("scrape-" + side, spk, "cream", CAB, (cx + flank(-0.10) + 0.003, 1.125, -0.10), (cx + flank(0.08) + 0.003, 1.095, 0.08), 0.016, 0.008)
        k.bar("plug-" + side, spk, "cream", PLUG, (cx, 1.26, 0.175), (cx, 1.26, 0.2125), 0.020)
        k.bead("flange-" + side, spk, "ink", BLACK, (cx, 1.052, 0.0), (0.058, 0.010, 0.058))
        k.box("tape-" + side, spk, "sunflower", TAPE, cx + (-0.02 if o < 0 else 0.08), 1.677, -0.110, 0.065, 0.003, 0.034)
        k.bar("cable-end-" + side, spk, "ink", CABLE, (cx, 1.26, 0.2125), (cx, 0.62, 0.2125), 0.013)
        k.bar("drop-" + side, cable, "ink", CABLE, (cx, 0.016, 0.2125), (cx, 1.21, 0.2125), 0.012)
        coil(k, side, cx, ((0.10, 0.0), (0.0, 0.10), (-0.10, 0.0), (0.0, -0.10)), 0.012)
        run(k, side, o, 0.012)
        k.bar("rise-" + side, cable, "ink", CABLE, (o * -0.10, 0.014, 0.215 if o < 0 else 0.210), (o * -0.20, 0.15, 0.17), 0.012)
        k.bead("mixer-plug-" + side, cable, "cream", PLUG, (o * -0.20, 0.15, 0.158), (0.028, 0.028, 0.030))
    k.box("case", "mixer", "sky", CASE, 0.0, 0.156, 0.0, 0.24, 0.144, 0.14)
    k.box("panel", "mixer", "shade", PANEL, 0.0, 0.16, -0.144, 0.225, 0.1275, 0.004)
    for (row, sw), y in zip(ROWS, (0.2525, 0.1845, 0.1165)):
        for i, x in enumerate((-0.180, -0.095, -0.010)):
            k.bead("knob-%s-%d" % (row, i + 1), "mixer", sw, KNOB, (x, y, -0.153), (0.033, 0.033, 0.011))
    k.box("scribble-strip", "mixer", "cream", TAPE, -0.095, 0.058, -0.1495, 0.120, 0.020, 0.0025)
    k.box("worn-patch", "mixer", "cream", PANEL, 0.150, 0.100, -0.1495, 0.072, 0.045, 0.0025)
    k.bead("master-1", "mixer", "sky", KNOB, (0.115, 0.100, -0.153), (0.030, 0.030, 0.011))
    k.bead("master-2", "mixer", "sky", KNOB, (0.185, 0.100, -0.153), (0.030, 0.030, 0.011))
    k.bar("handle", "mixer", "ink", HANDLE, (-0.08, 0.318, 0.0), (0.08, 0.318, 0.0), 0.016)
    k.box("fan-grille", "mixer", "ink", PANEL, 0.243, 0.17, 0.02, 0.004, 0.075, 0.075)
    k.bar("mains-drop", "mixer", "ink", CABLE, (0.17, 0.06, 0.145), (0.17, 0.014, 0.33), 0.012)
    k.bar("mains-run", "mixer", "ink", CABLE, (0.17, 0.014, 0.33), (0.50, 0.014, 0.390), 0.012)
    k.bead("mains-plug", "mixer", "cream", KNOB, (0.530, 0.030, 0.390), (0.036, 0.028, 0.030))
    k.box("sticker", "mixer", "sunflower", TAPE, -0.150, 0.3015, 0.06, 0.055, 0.003, 0.036)
    return (
        text("The toy: the two cherry boxes on their black hose tripods, the blue mixer with nine coloured knobs and the cable worms, every main part of the 1:50 figure with calmer counts.", "Das Spielzeug: die zwei kirschroten Kisten auf ihren schwarzen Schlauchstativen, das blaue Mischpult mit neun bunten Knöpfen und die Kabelwürmer, jedes Hauptteil der 1:50-Figur in ruhigerer Zahl."),
        text("Nine knobs of 66 mm, masters 60 mm, ball corners 76 mm, foot caps 60 mm, dents 90 mm, tape strips 130 by 68 mm, plugs 40 to 56 mm; the grille is drawn in to 270 by 490 mm; hoses as at 1:50; pen 0.11 (0.28 mm contour) instead of the library's 0.16, so that knobs and corners keep their colour.", "Neun Knöpfe von 66 mm, Masterknöpfe 60 mm, Kugelecken 76 mm, Fußkappen 60 mm, Dellen 90 mm, Klebebandstreifen 130 mal 68 mm, Stecker 40 bis 56 mm; das Gitter ist auf 270 mal 490 mm eingezogen; Schläuche wie bei 1:50; Stift 0,11 (0,28 mm Kontur) statt der 0,16 der Bibliothek, damit Knöpfe und Ecken ihre Farbe behalten."),
        text("Four front ball corners stand for eight, the clamp knob is merged into the clamp, the connector plate into the plug, the dust cap into the woofer, feet into flange and case. Traces of use: one cream dent per grille, two corners scuffed grey, the yellow tape strips, inventory label and scrape, one paint chip per mast, scribble strip and worn patch, the yellow sticker.", "Vier vordere Kugelecken stehen für acht, der Klemmknopf ist mit der Klemme verschmolzen, die Anschlussplatte mit dem Stecker, die Staubkappe mit dem Tieftöner, die Füße mit Flansch und Gehäuse. Gebrauchsspuren: je Gitter eine cremeweiße Delle, zwei grau abgestoßene Ecken, die gelben Klebebandstreifen, Inventaretikett und Schramme, je Mast ein Lackabplatzer, Beschriftungsstreifen und abgegriffene Stelle, der gelbe Aufkleber."),
        text("Dent creases, grille scratches, chips on the legs, the scribble, mains inlet and everything omitted at 1:50.", "Dellenknicke, Gitterkratzer, Abplatzer an den Beinen, das Gekritzel, Netzbuchse und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.08
    for side, cx, o in SIDES:
        spk, stand, cable = "spk-" + side, "stand-" + side, "cable-" + side
        k.bar("pole-" + side, "pole-" + side, "cream", POLE, (cx, 0.19, 0.0), (cx, 1.11, 0.0), 0.020)
        tripod(k, side, cx, 0.026, 0.020, 0.545, 0.022)
        k.bead("hinge-" + side, stand, "shade", COLLAR, (cx, 0.60, 0.0), (0.055, 0.042, 0.055))
        k.bead("clamp-" + side, stand, "shade", COLLAR, (cx, 1.01, 0.0), (0.048, 0.036, 0.048))
        cabinet(k, side, cx)
        k.box("grille-" + side, spk, "shade", GRILLE, cx, 1.3675, -0.180, 0.105, 0.215, 0.010)
        k.bead("woofer-" + side, spk, "ink", DRIVER, (cx, 1.260, -0.191), (0.095, 0.095, 0.004))
        k.bead("woofer-cone-" + side, spk, "shade", DRIVER, (cx, 1.260, -0.195), (0.055, 0.055, 0.004))
        k.box("horn-" + side, spk, "ink", DRIVER, cx, 1.500, -0.1915, 0.080, 0.045, 0.004)
        dx, dy = (-0.060, 1.190) if o < 0 else (0.060, 1.545)
        k.bead("dent-" + side, spk, "cream", GRILLE, (cx + dx, dy, -0.199), (0.050, 0.045, 0.004))
        for tag, s in (("a", -1), ("b", 1)):
            on_flank(k, "handle-%s-%s" % (side, tag), spk, "ink", BLACK, cx, s, -0.075, 0.085, 1.50, 0.090, 0.020)
        on_flank(k, "label-" + side, spk, "cream", TAPE, cx, 1, -0.090, 0.070, 1.22, 0.065, 0.008)
        k.box("tape-" + side, spk, "sunflower", TAPE, cx + (-0.02 if o < 0 else 0.07), 1.677, -0.100, 0.075, 0.003, 0.042)
        k.bar("cable-end-" + side, spk, "ink", CABLE, (cx, 1.26, 0.2125), (cx, 0.62, 0.2125), 0.016)
        k.bar("drop-" + side, cable, "ink", CABLE, (cx, 0.019, 0.2125), (cx, 1.21, 0.2125), 0.015)
        coil(k, side, cx, ((0.11, -0.06), (0.0, 0.12), (-0.11, -0.06)), 0.015)
        run(k, side, o, 0.015, 0.15)
    k.box("case", "mixer", "sky", CASE, 0.0, 0.156, 0.0, 0.24, 0.144, 0.14)
    k.box("panel", "mixer", "shade", PANEL, 0.0, 0.16, -0.144, 0.225, 0.1275, 0.004)
    for (row, sw), y in zip(ROWS, (0.245, 0.160, 0.075)):
        for i, x in enumerate((-0.165, -0.070)):
            k.bead("knob-%s-%d" % (row, i + 1), "mixer", sw, KNOB, (x, y, -0.154), (0.040, 0.040, 0.012))
    k.box("worn-patch", "mixer", "cream", PANEL, 0.115, 0.110, -0.1495, 0.090, 0.068, 0.0025)
    k.bead("master-1", "mixer", "sky", KNOB, (0.115, 0.110, -0.154), (0.048, 0.048, 0.013))
    k.bar("handle", "mixer", "ink", HANDLE, (-0.08, 0.320, 0.0), (0.08, 0.320, 0.0), 0.018)
    k.box("fan-grille", "mixer", "ink", PANEL, 0.243, 0.17, 0.02, 0.004, 0.080, 0.080)
    k.bend("mains-run", "mixer", "ink", CABLE, [(0.17, 0.06, 0.150, 0.015), (0.20, 0.017, 0.300, 0.015), (0.35, 0.017, 0.370, 0.015), (0.52, 0.017, 0.395, 0.015)])
    k.box("sticker", "mixer", "sunflower", TAPE, -0.140, 0.3015, 0.05, 0.065, 0.003, 0.045)
    return (
        text("The pictogram: two cherry boxes with a black ring and a black slot on black tripods, a blue box with six coloured balls between them, cable worms on the floor.", "Das Piktogramm: zwei kirschrote Kisten mit schwarzem Ring und schwarzem Schlitz auf schwarzen Dreibeinen, dazwischen ein blauer Kasten mit sechs bunten Kugeln, Kabelwürmer am Boden."),
        text("Hoses 1.2 times the 1:50 radius (masts 52 mm, legs 40 mm, cables 30 mm), six knobs of 80 mm and one master of 96 mm, dents 100 mm, tape strips 150 by 84 mm, collars 96 to 110 mm; the grille is drawn in to 210 by 430 mm so that 85 mm of cherry frame remain; pen 0.08 (0.2 mm contour) instead of the library's 0.12.", "Schläuche mit 1,2-fachem Radius von 1:50 (Masten 52 mm, Beine 40 mm, Kabel 30 mm), sechs Knöpfe von 80 mm und ein Masterknopf von 96 mm, Dellen 100 mm, Klebebandstreifen 150 mal 84 mm, Manschetten 96 bis 110 mm; das Gitter ist auf 210 mal 430 mm eingezogen, damit 85 mm kirschroter Rahmen bleiben; Stift 0,08 (0,2 mm Kontur) statt der 0,12 der Bibliothek."),
        text("Foot caps and braces are merged into the legs, the slider into the mast, corners into the cabinet, the two masters into one, rise and plug into the run, the coil is three sausages. Traces of use: one cream dent per grille, the yellow tape strip on each cabinet top, the inventory label on the flank, the worn patch round the master knob, the yellow sticker.", "Fußkappen und Streben sind mit den Beinen verschmolzen, der Schieber mit dem Mast, die Ecken mit dem Gehäuse, die zwei Masterknöpfe zu einem, Aufstieg und Stecker mit dem Kabellauf, der Kabelring besteht aus drei Würsten. Gebrauchsspuren: je Gitter eine cremeweiße Delle, der gelbe Klebebandstreifen auf jedem Gehäusedeckel, das Inventaretikett auf der Flanke, die abgegriffene Stelle um den Masterknopf, der gelbe Aufkleber."),
        text("Scrape, paint chips, scuffed corners, scribble strip, plugs and everything omitted at 1:100.", "Schramme, Lackabplatzer, abgestoßene Ecken, Beschriftungsstreifen, Stecker und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.05
    for side, cx, o in SIDES:
        spk, stand, cable = "spk-" + side, "stand-" + side, "cable-" + side
        k.bar("pole-" + side, "pole-" + side, "cream", POLE, (cx, 0.20, 0.0), (cx, 1.10, 0.0), 0.025)
        tripod(k, side, cx, 0.033, 0.024, 0.545, 0.026)
        k.bead("hinge-" + side, stand, "shade", COLLAR, (cx, 0.60, 0.0), (0.070, 0.055, 0.070))
        k.bead("clamp-" + side, stand, "shade", COLLAR, (cx, 1.005, 0.0), (0.060, 0.045, 0.060))
        cabinet(k, side, cx)
        k.bead("woofer-" + side, spk, "ink", DRIVER, (cx, 1.250, -0.172), (0.125, 0.125, 0.004))
        k.box("horn-" + side, spk, "ink", DRIVER, cx, 1.540, -0.173, 0.110, 0.055, 0.004)
        dx, dy = (-0.100, 1.150) if o < 0 else (0.100, 1.600)
        k.bead("dent-" + side, spk, "cream", GRILLE, (cx + dx, dy, -0.178), (0.065, 0.060, 0.004))
        k.box("tape-" + side, spk, "sunflower", TAPE, cx + (-0.02 if o < 0 else 0.06), 1.677, -0.080, 0.090, 0.003, 0.060)
        k.bar("cable-end-" + side, spk, "ink", CABLE, (cx, 1.26, 0.2125), (cx, 0.62, 0.2125), 0.019)
        k.bar("drop-" + side, cable, "ink", CABLE, (cx, 0.022, 0.2125), (cx, 1.21, 0.2125), 0.018)
        run(k, side, o, 0.018, 0.15)
    k.box("case", "mixer", "sky", CASE, 0.0, 0.156, 0.0, 0.24, 0.144, 0.14)
    for (row, sw), x in zip(ROWS, (-0.165, -0.055, 0.055)):
        k.bead("knob-%s-1" % row, "mixer", sw, KNOB, (x, 0.160, -0.146), (0.055, 0.055, 0.014))
    k.bead("master-1", "mixer", "cream", KNOB, (0.165, 0.160, -0.146), (0.055, 0.055, 0.014))
    k.bar("handle", "mixer", "ink", HANDLE, (-0.08, 0.322, 0.0), (0.08, 0.322, 0.0), 0.022)
    k.bend("mains-run", "mixer", "ink", CABLE, [(0.17, 0.06, 0.150, 0.018), (0.20, 0.020, 0.300, 0.018), (0.35, 0.020, 0.365, 0.018), (0.52, 0.020, 0.390, 0.018)])
    return (
        text("The confetti: two cherry boxes with a black dot and a cream fleck on black tripods, a blue box with a red, a yellow, a green and a cream ball between them, black cable lines.", "Das Konfetti: zwei kirschrote Kisten mit schwarzem Punkt und cremeweißem Fleck auf schwarzen Dreibeinen, dazwischen ein blauer Kasten mit einer roten, einer gelben, einer grünen und einer cremeweißen Kugel, schwarze Kabellinien."),
        text("Hoses 1.5 times the 1:50 radius (masts 66 mm, legs 48 mm, cables 36 mm), four knobs of 110 mm, dents 130 mm, tape strips 180 by 120 mm, collars 120 to 140 mm; pen 0.05 (0.125 mm contour) instead of the library's 0.08, with which the knobs were black dots.", "Schläuche mit 1,5-fachem Radius von 1:50 (Masten 66 mm, Beine 48 mm, Kabel 36 mm), vier Knöpfe von 110 mm, Dellen 130 mm, Klebebandstreifen 180 mal 120 mm, Manschetten 120 bis 140 mm; Stift 0,05 (0,125 mm Kontur) statt der 0,08 der Bibliothek, mit denen die Knöpfe schwarze Punkte waren."),
        text("The grille is merged into the cabinet front, on which woofer disc and horn slot sit directly, the panel into the case front, each knob row is one ball, the master knob takes the cream of its worn patch, the coil into the cable run. The traces of use that survive are the cream dent on each speaker front, lower left on the left one and upper right on the right one, and the yellow tape strip on each cabinet top.", "Das Gitter ist mit der Gehäusefront verschmolzen, auf der Tieftönerscheibe und Hornschlitz direkt sitzen, die Frontplatte mit der Gehäusefront des Mischpults, jede Knopfreihe ist eine Kugel, der Masterknopf übernimmt das Cremeweiß seiner abgegriffenen Stelle, der Kabelring mit dem Kabellauf. Als Gebrauchsspuren bleiben die cremeweiße Delle auf jeder Lautsprecherfront, links unten am linken und rechts oben am rechten, und der gelbe Klebebandstreifen auf jedem Gehäusedeckel."),
        text("Handles, label, sticker, fan grille and everything omitted at 1:200.", "Griffe, Etikett, Aufkleber, Lüftergitter und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        id = solid["id"]
        if id.startswith(("handle-", "label-", "scrape-")) and solid["bone"].startswith("spk"):
            k.near[id].update(e=-0.3, p=-0.4)
        elif id.startswith(("worn", "scribble")):
            k.near[id].update(e=0.001 if id == "worn-patch" else 0.002)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
