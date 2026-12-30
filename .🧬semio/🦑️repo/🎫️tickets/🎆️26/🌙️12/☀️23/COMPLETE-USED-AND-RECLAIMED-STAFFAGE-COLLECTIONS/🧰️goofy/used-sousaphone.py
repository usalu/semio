"""🐘 Goofy used sousaphone: every number placed by hand (rest-pose metres: ahead, up, left; the coil in the frame of `body`: angle 0 at the front bow turning towards -lateral, rows of (angle, ring radius, height over the coil plane, tube radius); the bell in the frame of `bell`: along its axis from the root of the flare).

Usage: python3 used-sousaphone.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-sousaphone.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import LIMB, quaternion
from c_kit import RIM, X, Y, cross, n, unit
from objects_board import Board, text

SLUG = "🪑️objects/used-sousaphone"
BRASS, WORN, PATCH, NICKEL, SILVER = "brass-lacquer", "brass-worn", "brass-patch", "nickel-plate", "silver-plate"
OVER = dict(e=-0.02, f=0.02, p=0.03)


def tube(k, id, bone, sw, mat, rings, closed=False, tips=None):
    """🧵 The body of a hose as a faceted skin through rings of points in the frame of the bone, every ring turning counter-clockwise about the path, its ends flat or drawn to the two `tips`: twenty facets a ring keep each fold under the crease angle of the axonometry (30 degrees), which the twelve of a lofted circle reach, so the tube is drawn by its outline alone. See 🔨️modules/🎨️depiction/🧊️axonometric/🧭️edges/🟦️.ts"""
    count, sides = len(rings), len(rings[0])
    vertices = [p for ring in rings for p in ring]
    triangles = []
    for i in range(count if closed else count - 1):
        for j in range(sides):
            a, b, c, d = i * sides + j, i * sides + (j + 1) % sides, (i + 1) % count * sides + j, (i + 1) % count * sides + (j + 1) % sides
            triangles += [[a, b, d], [a, d, c]]
    if not closed:
        for first, ring in ((True, rings[0]), (False, rings[-1])):
            vertices.append([n(x) for x in tips[0 if first else 1]] if tips else [n(sum(p[i] for p in ring) / sides) for i in range(3)])
            base = 0 if first else (count - 1) * sides
            triangles += [[len(vertices) - 1, base + (j + 1) % sides, base + j] if first else [len(vertices) - 1, base + j, base + (j + 1) % sides] for j in range(sides)]
    k.solid(id, "polyhedron", bone, sw, mat, "body", {"vertices": vertices, "triangles": triangles})


def hose(k, id, bone, sw, mat, points, near=None, tangents=None, sides=20):
    """🐍 A bent hose through points of (ahead, up, left, radius), its round sections square to the path or to the tangents given; the drawing lofts the sections, the body is their `tube` with the rings carried along the path without twist."""
    sections, rings, xs = [], [], None
    for i, p in enumerate(points):
        a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        t = unit(tangents[i] if tangents else tuple(c[j] - a[j] for j in range(3)))
        flat = unit(cross(Y if abs(t[1]) < 0.95 else X, t))
        sections.append({"at": k.point(bone, p[:3]), "rx": n(p[3]), "ry": n(p[3]), "rotation": k.rotation(bone, flat, cross(t, flat))})
        lean = sum(xs[j] * t[j] for j in range(3)) if xs else 0.0
        xs = unit(tuple(xs[j] - lean * t[j] for j in range(3))) if xs else flat
        ys = cross(t, xs)
        turn = [(p[3] * math.cos(2 * math.pi * j / sides), p[3] * math.sin(2 * math.pi * j / sides)) for j in range(sides)]
        rings.append([k.point(bone, tuple(p[j] + x * xs[j] + y * ys[j] for j in range(3))) for x, y in turn])
    tube(k, id, bone, sw, mat, rings)
    k._both(id, bone, sw, mat, "body", sections, tuple(sum(p[i] for p in points) / len(points) for i in range(3)), near, solid=False)


def pearl(k, id, bone, sw, mat, c, r, near=None, sides=20):
    """🫧 A ball in the frame of its bone (centre and radii along, normal, lateral) for the scales where the contour is as wide as the ball: ten rings of latitude and two poles as one `tube`, drawn as the loft of a bead."""
    turn = [(math.cos(2 * math.pi * j / sides), math.sin(2 * math.pi * j / sides)) for j in range(sides)]
    rings = [[[n(c[0] + r[0] * math.sin(lat)), n(c[1] + r[1] * math.cos(lat) * x), n(c[2] + r[2] * math.cos(lat) * y)] for x, y in turn] for lat in (math.radians(18 * i - 81) for i in range(10))]
    tube(k, id, bone, sw, mat, rings, tips=((c[0] - r[0], c[1], c[2]), (c[0] + r[0], c[1], c[2])))
    sections = [{"at": [n(c[0] + r[0] * t), n(c[1]), n(c[2])], "rx": n(r[1] * math.sqrt(1 - t * t)), "ry": n(r[2] * math.sqrt(1 - t * t)), "rotation": LIMB} for t in RIM]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, c), near, solid=False)


def sleeve(k, id, bone, sw, mat, rows, near=None, sides=20):
    """🥫 A turned band about the axis of its bone for the scales where the contour is as wide as its chamfer: rows of (along, radius) as one `tube`, drawn as their loft."""
    turn = [(math.cos(2 * math.pi * j / sides), math.sin(2 * math.pi * j / sides)) for j in range(sides)]
    tube(k, id, bone, sw, mat, [[[n(a), n(r * x), n(r * y)] for x, y in turn] for a, r in rows])
    sections = [{"at": [n(a), 0.0, 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for a, r in rows]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (sum(a for a, _ in rows) / len(rows), 0.0, 0.0)), near, solid=False)


def coil(k, id, sw, mat, table, a0, a1, steps, fat=0.0, near=None):
    """🐌 A stretch of the snail from angle a0 to a1 in degrees, read from the hand-set table of its scale, `fat` proud of the tube."""
    points = []
    for i in range(steps + 1):
        a = a0 + (a1 - a0) * i / steps
        lo, hi = next((lo, hi) for lo, hi in zip(table, table[1:]) if lo[0] <= a <= hi[0])
        s = (a - lo[0]) / (hi[0] - lo[0])
        ring, height, radius = (lo[j] + (hi[j] - lo[j]) * s for j in (1, 2, 3))
        points.append((*k.world("body", (ring * math.cos(math.radians(a)), height, -ring * math.sin(math.radians(a)))), radius + fat))
    hose(k, id, "body", sw, mat, points, near)


def elbow(k, radii):
    """🦵 The fat knee of the bell from the collar round to the root of the flare, in the frame of the bell: a quarter turn whose last section stands square to the bell axis."""
    turn = [(math.cos(math.radians(t)), math.sin(math.radians(t))) for t in (0, 22.5, 45, 67.5, 90)]
    points = [(-0.19, -0.335, 0.0)] + [(-0.19 * c, -0.32 + 0.32 * s, 0.0) for c, s in turn] + [(0.012, 0.0, 0.0)]
    tangents = [(0.0, 1.0, 0.0)] + [(0.19 * s, 0.32 * c, 0.0) for c, s in turn] + [(1.0, 0.0, 0.0)]
    _, u, v, w = k.frame("bell")
    hose(k, "bell-elbow", "bell", "sunflower", BRASS, [(*k.world("bell", p), r) for p, r in zip(points, radii + radii[-1:])], tangents=[tuple(t[0] * u[i] + t[1] * v[i] for i in range(3)) for t in tangents])


def funnel(k, id, sw, mat, outer, inner, near=None):
    """🌺 A hollow turned part about the axis of the bell: outer and inner skin as rows of (along, radius); the drawing is the outer skin."""
    k.solid(id, "revolve", "bell", sw, mat, "body", {"profile": [[a, r] for a, r in outer + inner[::-1] + outer[:1]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    sections = [{"at": [n(a), 0.0, 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for a, r in outer]
    k._both(id, "bell", sw, mat, "body", sections, k.world("bell", ((outer[0][0] + outer[-1][0]) / 2, 0.0, 0.0)), near, solid=False)


def lip(k, along, radius, fat, steps, sides=20):
    """🍩 The fat worn rim of the bell: a closed ring about its axis, its body a closed `tube`."""
    sections, rings = [], []
    for i in range(steps + 1):
        a = 2 * math.pi * i / steps
        out = (0.0, math.cos(a), math.sin(a))
        sections.append({"at": [n(along), n(radius * out[1]), n(radius * out[2])], "rx": n(fat), "ry": n(fat), "rotation": quaternion([out, (1.0, 0.0, 0.0), (0.0, out[2], -out[1])])})
        turn = [(fat * math.cos(2 * math.pi * j / sides), fat * math.sin(2 * math.pi * j / sides)) for j in range(sides)]
        rings.append([[n(along - y), n((radius + x) * out[1]), n((radius + x) * out[2])] for x, y in turn])
    tube(k, "wear-bell-rim", "bell", "shade", WORN, rings[:-1], closed=True)
    k._both("wear-bell-rim", "bell", "shade", WORN, "body", sections, k.world("bell", (along + 0.01, 0.0, 0.0)), None, solid=False)


def throat(k, along, radius):
    """🕳️ The tarnished floor deep in the bell, seen only through its mouth."""
    k.own_bead("tarnish-throat", "bell", "shade", WORN, (along, 0.0, 0.0), (0.004, radius, radius), near=dict(e=-1.0, f=0.6, p=-1.0))


def character(k):
    k.pen = 0.08
    snail = [(0, 0.300, 0.138, 0.022), (180, 0.330, 0.112, 0.040), (300, 0.350, 0.081, 0.047), (360, 0.360, 0.066, 0.053), (392, 0.360, 0.054, 0.057), (402, 0.360, 0.051, 0.046), (412, 0.360, 0.047, 0.058), (450, 0.360, 0.033, 0.065), (540, 0.360, 0.0, 0.074)]
    coil(k, "branch-small", "sunflower", BRASS, snail, 0, 180, 18)
    coil(k, "branch-middle", "sunflower", BRASS, snail, 180, 360, 18)
    coil(k, "branch-large", "sunflower", BRASS, snail, 360, 540, 27)
    coil(k, "ferrule-small", "cream", NICKEL, snail, 174, 186, 2, 0.005, OVER)
    coil(k, "ferrule-middle", "cream", NICKEL, snail, 355, 365, 2, 0.005, OVER)
    coil(k, "ferrule-neck", "cream", NICKEL, snail, 531, 540, 2, 0.005, OVER)
    coil(k, "patch", "cherry", PATCH, snail, 478, 500, 3, 0.006, OVER)
    coil(k, "wear-shoulder", "shade", WORN, snail, 250, 292, 5, 0.004, OVER)
    coil(k, "wear-hand", "shade", WORN, snail, 370, 386, 3, 0.004, OVER)
    k.bead("dent", "body", "shade", WORN, (0.306, 0.122, -0.240), (0.030, 0.012, 0.028), near=dict(e=-0.05, f=0.05, p=0.06))
    hose(k, "neck", "body", "sunflower", BRASS, [(-0.356, 0.079, 0.0, 0.074), (-0.357, 0.075, 0.080, 0.075), (-0.354, 0.091, 0.162, 0.076), (-0.348, 0.114, 0.213, 0.076), (-0.330, 0.200, 0.362, 0.078), (-0.311, 0.291, 0.520, 0.080)])
    k.own("collar", "neck", "cream", NICKEL, [(-0.006, 0.0, 0.082, 0.082), (0.002, 0.0, 0.090, 0.090), (0.034, 0.0, 0.090, 0.090), (0.042, 0.0, 0.082, 0.082)])
    k.own_bead("collar-screw-1", "neck", "ink", NICKEL, (0.018, 0.0, 0.096), (0.013, 0.013, 0.013))
    k.own_bead("collar-screw-2", "neck", "ink", NICKEL, (0.018, 0.0, -0.096), (0.013, 0.013, 0.013))
    elbow(k, (0.080, 0.081, 0.085, 0.091, 0.098, 0.105))
    funnel(k, "bell", "sunflower", BRASS, [(0.0, 0.105), (0.08, 0.118), (0.16, 0.145), (0.23, 0.190), (0.285, 0.245), (0.320, 0.295), (0.338, 0.318)], [(0.0, 0.093), (0.08, 0.106), (0.16, 0.133), (0.23, 0.178), (0.285, 0.233), (0.320, 0.283), (0.338, 0.306)])
    lip(k, 0.336, 0.313, 0.018, 32)
    throat(k, 0.024, 0.090)
    for tag in "123":
        k.own("casing-" + tag, "valve-" + tag, "cream", NICKEL, [(-0.074, 0.0, 0.011, 0.011), (-0.064, 0.0, 0.021, 0.021), (0.056, 0.0, 0.021, 0.021), (0.066, 0.0, 0.014, 0.014)])
        k.own("button-" + tag, "piston-" + tag, "ink", NICKEL, [(-0.002, 0.0, 0.008, 0.008), (0.020, 0.0, 0.008, 0.008), (0.024, 0.0, 0.017, 0.017), (0.034, 0.0, 0.017, 0.017), (0.039, 0.0, 0.010, 0.010)])
    k.bar("slide-1", "body", "cream", NICKEL, (0.196, 0.090, 0.022), (0.212, 0.030, -0.056), 0.012, 0.016)
    k.bar("slide-2", "body", "cream", NICKEL, (0.219, 0.125, 0.003), (0.232, 0.076, -0.050), 0.012, 0.016)
    k.bar("slide-3", "body", "cream", NICKEL, (0.242, 0.160, -0.016), (0.260, 0.086, -0.104), 0.012, 0.016)
    hose(k, "main-slide", "body", "sunflower", BRASS, [(0.222, 0.165, -0.040, 0.013), (0.250, 0.200, -0.045, 0.014), (0.290, 0.205, 0.0, 0.015), (0.318, 0.186, 0.058, 0.016), (0.327, 0.156, 0.076, 0.018), (0.321, 0.140, 0.052, 0.020), (0.314, 0.137, 0.020, 0.022)])
    hose(k, "leadpipe", "body", "sunflower", BRASS, [(0.160, 0.082, 0.030, 0.016), (0.156, 0.058, 0.085, 0.016), (0.172, 0.125, 0.185, 0.015), (0.225, 0.170, 0.222, 0.014), (0.262, 0.190, 0.224, 0.013), (0.246, 0.217, 0.240, 0.012), (0.207, 0.231, 0.253, 0.011)])
    k.bar("tuning-bits", "body", "cream", NICKEL, (0.240, 0.220, 0.242), (0.216, 0.229, 0.250), 0.015)
    k.own("mouthpiece", "mouthpiece", "cream", SILVER, [(0.0, 0.0, 0.009, 0.009), (0.040, 0.0, 0.011, 0.011), (0.060, 0.0, 0.024, 0.024), (0.080, 0.0, 0.027, 0.027), (0.085, 0.0, 0.022, 0.022)])
    return (
        text("The character: a fat gold snail of one and a half turns that swells from a finger to a thigh lies on the floor, its thick neck climbs out at the side into a knee and a huge hollow bell with a cocoa rim; inside the ring three cream valve drums with black mushroom buttons, three hanging cream slides and a thin gold pipe curling up to a cream mouthpiece.", "Die Figur: eine dicke goldene Schnecke aus anderthalb Windungen, die vom Finger zum Schenkel anschwillt, liegt am Boden, ihr dicker Hals steigt seitlich in ein Knie und einen riesigen hohlen Schallbecher mit kakaobraunem Rand; im Ring drei cremeweiße Ventiltrommeln mit schwarzen Pilzknöpfen, drei hängende cremeweiße Züge und ein dünnes goldenes Rohr, das sich zum cremeweißen Mundstück hinaufringelt."),
        text("The coil is a snail: its ring radius grows from 0.30 to 0.36 m over the first turn so that the small turn lies inside the large one in plan instead of on it; the tube starts at 44 mm instead of 28 mm and ends at the realistic 148 mm. Valve drums 42 mm instead of 37 mm, buttons 34 mm instead of 24 mm, each slide one tapered hose of 24 to 32 mm instead of a hairpin of 19 mm, leadpipe 22 to 32 mm instead of 16 to 19 mm, mouthpiece cup 54 mm instead of 45 mm, collar 180 mm with thumb screws as 26 mm ink balls, rim a ring of 36 mm instead of a 7 mm bead, bell wall 12 mm. Outer box, neck, knee and bell mouth are the realistic ones. Pen 0.08 (0.2 mm contour) so that three drums and three buttons stay countable.", "Die Windung ist eine Schnecke: ihr Ringradius wächst über die erste Windung von 0,30 auf 0,36 m, so dass die kleine Windung im Grundriss in der großen liegt statt auf ihr; das Rohr beginnt mit 44 mm statt 28 mm und endet bei den realistischen 148 mm. Ventiltrommeln 42 mm statt 37 mm, Knöpfe 34 mm statt 24 mm, jeder Zug ein verjüngter Schlauch von 24 bis 32 mm statt einer Haarnadel von 19 mm, Mundrohr 22 bis 32 mm statt 16 bis 19 mm, Mundstückkessel 54 mm statt 45 mm, Zwinge 180 mm mit Rändelschrauben als 26-mm-Tuschekugeln, der Rand ein Ring von 36 mm statt eines 7-mm-Wulstes, Becherwand 12 mm. Außenkasten, Hals, Knie und Bechermündung sind die realistischen. Stift 0,08 (0,2 mm Kontur), damit drei Trommeln und drei Knöpfe zählbar bleiben."),
        text("Each tube is one hose, each valve one drum, piston stem and button one mushroom, the two tuning bits one cream sleeve, the main slide one crook hooking into the thin end of the snail; the bell is a hollow turned shell with a fat ring as rim and the tarnished throat as its cocoa floor. Traces of use: the dent in the lower front bow as a pinch of the tube with a cocoa spot, the soldered patch as a cherry sleeve on the back bow, bare cocoa bands on the top bow where it rides on the shoulder and on the front bow under the left hand, the worn rim, the tarnished throat.", "Jedes Rohr ist ein Schlauch, jedes Ventil eine Trommel, Kolbenstange und Knopf ein Pilz, die zwei Stimmbögen eine cremeweiße Hülse, der Hauptstimmzug ein Bogen, der ins dünne Ende der Schnecke einhakt; der Schallbecher ist eine hohle gedrehte Schale mit einem dicken Ring als Rand und dem angelaufenen Schlund als kakaobraunem Boden. Gebrauchsspuren: die Delle im unteren Vorderbogen als Einschnürung des Rohrs mit kakaobraunem Fleck, der gelötete Flicken als kirschrote Hülse am hinteren Bogen, blanke kakaobraune Bänder am oberen Bogen, wo er auf der Schulter reitet, und am Vorderbogen unter der linken Hand, der abgegriffene Rand, der angelaufene Schlund."),
        text("Braces, knuckles between the valves, valve caps, the return legs of the slides, the bore of neck, knee and tubes.", "Stützen, Verbindungsstücke zwischen den Ventilen, Ventildeckel, die Rückläufe der Züge, die Bohrung von Hals, Knie und Rohren."),
    )


def toy(k):
    k.pen = 0.06
    snail = [(0, 0.300, 0.138, 0.024), (180, 0.328, 0.112, 0.042), (300, 0.349, 0.081, 0.046), (360, 0.360, 0.066, 0.051), (450, 0.360, 0.033, 0.065), (540, 0.360, 0.0, 0.074)]
    coil(k, "branch-small", "sunflower", BRASS, snail, 0, 180, 12)
    coil(k, "branch-middle", "sunflower", BRASS, snail, 180, 360, 12)
    coil(k, "branch-large", "sunflower", BRASS, snail, 360, 540, 12)
    coil(k, "ferrule-middle", "cream", NICKEL, snail, 353, 367, 2, 0.005, OVER)
    coil(k, "patch", "cherry", PATCH, snail, 474, 502, 3, 0.007, OVER)
    coil(k, "wear-shoulder", "shade", WORN, snail, 246, 294, 4, 0.005, OVER)
    hose(k, "neck", "body", "sunflower", BRASS, [(-0.356, 0.079, 0.0, 0.074), (-0.356, 0.076, 0.090, 0.075), (-0.350, 0.108, 0.205, 0.076), (-0.330, 0.200, 0.362, 0.078), (-0.311, 0.291, 0.520, 0.080)])
    k.own("collar", "neck", "cream", NICKEL, [(-0.010, 0.0, 0.082, 0.082), (0.0, 0.0, 0.091, 0.091), (0.040, 0.0, 0.091, 0.091), (0.050, 0.0, 0.082, 0.082)])
    elbow(k, (0.080, 0.081, 0.085, 0.091, 0.098, 0.105))
    funnel(k, "bell", "sunflower", BRASS, [(0.0, 0.105), (0.10, 0.122), (0.20, 0.168), (0.275, 0.235), (0.318, 0.292), (0.336, 0.316)], [(0.0, 0.090), (0.10, 0.107), (0.20, 0.153), (0.275, 0.220), (0.318, 0.277), (0.336, 0.301)])
    lip(k, 0.332, 0.310, 0.022, 24)
    throat(k, 0.026, 0.088)
    for tag in "123":
        k.own("casing-" + tag, "valve-" + tag, "cream", NICKEL, [(-0.072, 0.0, 0.013, 0.013), (-0.060, 0.0, 0.023, 0.023), (0.054, 0.0, 0.023, 0.023), (0.066, 0.0, 0.015, 0.015)])
        k.own("button-" + tag, "piston-" + tag, "ink", NICKEL, [(0.0, 0.0, 0.012, 0.012), (0.016, 0.0, 0.012, 0.012), (0.022, 0.0, 0.020, 0.020), (0.036, 0.0, 0.020, 0.020), (0.042, 0.0, 0.012, 0.012)])
    k.bar("slide-1", "body", "cream", NICKEL, (0.196, 0.088, 0.022), (0.211, 0.034, -0.052), 0.015, 0.019)
    k.bar("slide-3", "body", "cream", NICKEL, (0.243, 0.158, -0.018), (0.259, 0.090, -0.100), 0.015, 0.019)
    hose(k, "main-slide", "body", "sunflower", BRASS, [(0.222, 0.165, -0.040, 0.016), (0.250, 0.202, -0.044, 0.016), (0.292, 0.207, 0.002, 0.017), (0.320, 0.188, 0.060, 0.018), (0.329, 0.157, 0.078, 0.019), (0.322, 0.140, 0.052, 0.021), (0.314, 0.137, 0.020, 0.024)])
    hose(k, "leadpipe", "body", "sunflower", BRASS, [(0.160, 0.084, 0.030, 0.018), (0.156, 0.062, 0.088, 0.018), (0.174, 0.126, 0.186, 0.017), (0.226, 0.170, 0.222, 0.016), (0.263, 0.191, 0.225, 0.015), (0.246, 0.218, 0.241, 0.015), (0.207, 0.231, 0.253, 0.015)])
    k.own("mouthpiece", "mouthpiece", "cream", SILVER, [(0.0, 0.0, 0.016, 0.016), (0.036, 0.0, 0.018, 0.018), (0.058, 0.0, 0.029, 0.029), (0.080, 0.0, 0.031, 0.031), (0.085, 0.0, 0.025, 0.025)])
    return (
        text("The toy: the gold snail with its neck, knee and hollow bell with a cocoa rim, three cream drums with black buttons, two hanging slides and the gold pipe with the cream mouthpiece, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: die goldene Schnecke mit Hals, Knie und hohlem Schallbecher mit kakaobraunem Rand, drei cremeweiße Trommeln mit schwarzen Knöpfen, zwei hängende Züge und das goldene Rohr mit dem cremeweißen Mundstück, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Thin end of the snail 48 mm, valve drums 46 mm, buttons 40 mm, slides 30 to 38 mm, leadpipe 30 to 36 mm, main slide 32 to 48 mm, mouthpiece cup 62 mm, collar 182 mm and 50 mm long, rim ring 44 mm, bell wall 15 mm, patch 175 mm long so that each survives the contour; pen 0.06 (0.15 mm contour).", "Dünnes Ende der Schnecke 48 mm, Ventiltrommeln 46 mm, Knöpfe 40 mm, Züge 30 bis 38 mm, Mundrohr 30 bis 36 mm, Hauptstimmzug 32 bis 48 mm, Mundstückkessel 62 mm, Zwinge 182 mm und 50 mm lang, Randring 44 mm, Becherwand 15 mm, Flicken 175 mm lang, damit jedes die Kontur übersteht; Stift 0,06 (0,15 mm Kontur)."),
        text("Two of the three slides, one ferrule, the tuning bits merged into the leadpipe; bell of six, each half turn of twelve sections. Traces of use: cherry patch sleeve, bare cocoa band on the top bow, worn rim, tarnished throat.", "Zwei der drei Züge, eine Zwinge am Rohr, die Stimmbögen mit dem Mundrohr verschmolzen; Schallbecher aus sechs, jede halbe Windung aus zwölf Schnitten. Gebrauchsspuren: kirschrote Flickenhülse, blankes kakaobraunes Band am oberen Bogen, abgegriffener Rand, angelaufener Schlund."),
        text("Thumb screws, small and neck ferrule, middle slide, dent, hand wear and everything omitted at 1:50.", "Rändelschrauben, kleine Zwinge und Halszwinge, mittlerer Zug, Delle, Handabrieb und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    snail = [(0, 0.270, 0.138, 0.034), (180, 0.315, 0.112, 0.044), (300, 0.345, 0.081, 0.047), (360, 0.360, 0.066, 0.053), (540, 0.360, 0.0, 0.074)]
    coil(k, "branch-small", "sunflower", BRASS, snail, 20, 360, 24)
    coil(k, "branch-large", "sunflower", BRASS, snail, 360, 540, 12)
    coil(k, "patch", "cherry", PATCH, snail, 468, 504, 3, 0.008, OVER)
    hose(k, "neck", "body", "sunflower", BRASS, [(-0.356, 0.079, 0.0, 0.074), (-0.355, 0.078, 0.100, 0.075), (-0.348, 0.114, 0.213, 0.076), (-0.311, 0.291, 0.520, 0.080)])
    sleeve(k, "collar", "neck", "cream", NICKEL, [(-0.020, 0.088), (-0.010, 0.092), (0.048, 0.092), (0.058, 0.088)])
    elbow(k, (0.080, 0.081, 0.085, 0.091, 0.098, 0.105))
    funnel(k, "bell", "sunflower", BRASS, [(0.0, 0.105), (0.13, 0.130), (0.24, 0.200), (0.305, 0.275), (0.332, 0.312)], [(0.0, 0.085), (0.13, 0.110), (0.24, 0.180), (0.305, 0.255), (0.332, 0.292)])
    lip(k, 0.326, 0.305, 0.027, 20)
    throat(k, 0.028, 0.084)
    k.own("casing-2", "valve-2", "cream", NICKEL, [(-0.070, 0.0, 0.026, 0.030), (-0.050, 0.0, 0.040, 0.046), (0.044, 0.0, 0.040, 0.046), (0.062, 0.0, 0.028, 0.032)])
    pearl(k, "button-2", "piston-2", "ink", NICKEL, (0.030, 0.0, 0.0), (0.024, 0.034, 0.038))
    k.bar("slide-1", "body", "cream", NICKEL, (0.186, 0.076, 0.026), (0.204, 0.036, -0.046), 0.022, 0.026)
    hose(k, "leadpipe", "body", "sunflower", BRASS, [(0.156, 0.088, 0.040, 0.025), (0.158, 0.074, 0.100, 0.025), (0.178, 0.130, 0.190, 0.025), (0.240, 0.184, 0.226, 0.025), (0.207, 0.231, 0.253, 0.025)])
    pearl(k, "mouthpiece", "mouthpiece", "cream", SILVER, (0.048, 0.0, 0.0), (0.042, 0.036, 0.036))
    return (
        text("The pictogram: a gold snail whose thin end runs into a cream valve drum with a black button, a fat neck, knee and hollow bell with a cocoa rim, one hanging slide and a gold curl with a cream ball.", "Das Piktogramm: eine goldene Schnecke, deren dünnes Ende in eine cremeweiße Ventiltrommel mit schwarzem Knopf läuft, dicker Hals, Knie und hohler Schallbecher mit kakaobraunem Rand, ein hängender Zug und eine goldene Locke mit cremeweißer Kugel."),
        text("The snail opens wider (ring radius 0.27 to 0.36 m) so that its turns stay apart in plan, thin end 68 mm; the three valves are one drum of 80 by 92 mm, the three buttons one ball of 68 by 76 mm, the one slide 44 to 52 mm, leadpipe 50 mm, mouthpiece a ball of 72 by 84 mm, collar 184 mm and 78 mm long, rim ring 54 mm, bell wall 20 mm, patch 225 mm long; pen 0.05 (0.125 mm contour).", "Die Schnecke öffnet sich weiter (Ringradius 0,27 bis 0,36 m), damit ihre Windungen im Grundriss getrennt bleiben, dünnes Ende 68 mm; die drei Ventile sind eine Trommel von 80 auf 92 mm, die drei Knöpfe eine Kugel von 68 auf 76 mm, der eine Zug 44 bis 52 mm, Mundrohr 50 mm, Mundstück eine Kugel von 72 auf 84 mm, Zwinge 184 mm und 78 mm lang, Randring 54 mm, Becherwand 20 mm, Flicken 225 mm lang; Stift 0,05 (0,125 mm Kontur)."),
        text("Small and middle turn are one hose of a full turn that ends at the valve drum, one drum and one button for three on the middle valve and piston, the mouthpiece a ball, one slide for three, bell of five sections. Traces of use: cherry patch sleeve, worn rim, tarnished throat.", "Kleine und mittlere Windung sind ein Schlauch über eine volle Windung, der an der Ventiltrommel endet, eine Trommel und ein Knopf für drei an mittlerem Ventil und Kolben, das Mundstück eine Kugel, ein Zug für drei, Schallbecher aus fünf Schnitten. Gebrauchsspuren: kirschrote Flickenhülse, abgegriffener Rand, angelaufener Schlund."),
        text("Main slide, all ferrules on the tube, two slides, first and third valve and piston as figures of their own, the bare band on the top bow and everything omitted at 1:100.", "Hauptstimmzug, alle Zwingen am Rohr, zwei Züge, erstes und drittes Ventil und Kolben als eigene Figuren, das blanke Band am oberen Bogen und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    snail = [(180, 0.356, 0.132, 0.050), (300, 0.357, 0.085, 0.050), (360, 0.360, 0.066, 0.053), (540, 0.360, 0.0, 0.074)]
    coil(k, "branch-large", "sunflower", BRASS, snail, 180, 540, 24)
    coil(k, "patch", "cherry", PATCH, snail, 455, 510, 3, 0.010, OVER)
    hose(k, "neck", "body", "sunflower", BRASS, [(-0.356, 0.079, 0.0, 0.074), (-0.354, 0.080, 0.110, 0.075), (-0.346, 0.120, 0.225, 0.077), (-0.311, 0.291, 0.520, 0.080)])
    sleeve(k, "collar", "neck", "cream", NICKEL, [(-0.105, 0.088), (-0.095, 0.093), (0.085, 0.093), (0.095, 0.088)])
    elbow(k, (0.080, 0.081, 0.085, 0.091, 0.098, 0.105))
    funnel(k, "bell", "sunflower", BRASS, [(0.0, 0.105), (0.16, 0.150), (0.28, 0.255), (0.345, 0.330)], [(0.0, 0.070), (0.16, 0.115), (0.28, 0.220), (0.345, 0.295)])
    throat(k, 0.040, 0.070)
    pearl(k, "casing-2", "valve-2", "cream", NICKEL, (-0.010, 0.0, 0.0), (0.080, 0.070, 0.075))
    pearl(k, "button-2", "piston-2", "ink", NICKEL, (0.056, 0.0, 0.0), (0.028, 0.030, 0.030))
    hose(k, "leadpipe", "body", "sunflower", BRASS, [(0.168, 0.100, 0.090, 0.046), (0.176, 0.125, 0.160, 0.046), (0.200, 0.180, 0.215, 0.046)])
    pearl(k, "mouthpiece", "mouthpiece", "cream", SILVER, (0.036, 0.0, 0.0), (0.066, 0.066, 0.066))
    return (
        text("The confetti: a gold ring with a gold horn at its side, a cream band at the neck, a cherry band on the ring and a cream dot with a black dot and a cream ball inside: the 6 in plan.", "Das Konfetti: ein goldener Ring mit einem goldenen Horn an der Seite, ein cremeweißes Band am Hals, ein kirschrotes Band am Ring und darin ein cremeweißer Punkt mit schwarzem Punkt und eine cremeweiße Kugel: die 6 im Grundriss."),
        text("The snail is one closed ring of a single turn, 100 mm at its thin end, the three valves one ball of 160 by 140 by 150 mm, the three buttons one ball of 56 by 60 mm, the mouthpiece a ball of 132 mm on a leadpipe stub of 92 mm, collar 186 mm and 200 mm long, patch 345 mm long, bell wall 35 mm so that every colour survives the 0.1 mm contour (pen 0.04).", "Die Schnecke ist ein geschlossener Ring aus einer einzigen Windung, 100 mm am dünnen Ende, die drei Ventile eine Kugel von 160 auf 140 auf 150 mm, die drei Knöpfe eine Kugel von 56 auf 60 mm, das Mundstück eine Kugel von 132 mm auf einem Mundrohrstumpf von 92 mm, Zwinge 186 mm und 200 mm lang, Flicken 345 mm lang, Becherwand 35 mm, damit jede Farbe die 0,1-mm-Kontur übersteht (Stift 0,04)."),
        text("The valves are one mass on the middle valve, the buttons one ball on the middle piston, the leadpipe a stub; the bell is still a hollow shell of four sections with its tarnished floor. The one trace of use that survives is the soldered patch as a cherry band.", "Die Ventile sind eine Masse am mittleren Ventil, die Knöpfe eine Kugel am mittleren Kolben, das Mundrohr ein Stumpf; der Schallbecher ist weiterhin eine hohle Schale aus vier Schnitten mit angelaufenem Boden. Die eine Gebrauchsspur, die bleibt, ist der gelötete Flicken als kirschrotes Band."),
        text("The small turn of the snail, slides, rim ring, first and third valve and piston as figures of their own and everything omitted at 1:200.", "Die kleine Windung der Schnecke, Züge, Randring, erstes und drittes Ventil und Kolben als eigene Figuren und alles bei 1:200 Weggelassene."),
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
