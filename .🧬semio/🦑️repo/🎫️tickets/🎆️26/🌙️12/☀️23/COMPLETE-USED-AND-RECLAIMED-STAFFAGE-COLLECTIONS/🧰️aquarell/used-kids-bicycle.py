"""🚲 Used 16-inch children's bicycle on its stabilisers in aquarell at 1:50, 1:100, 1:200 and 1:500: faded red enamel as a pale alizarin brush line with a full alizarin touch underneath, tyres as freehand neutral-tint rings, the sun-bleached chain case as bare paper with a shadow-blue belly, dulled chrome in pale neutral tint. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🪑️objects/used-kids-bicycle", "frame"
FP, EP = (F_, P_), (E_, P_)
INK = {"red": ("painted-steel", "alizarin-pale", .88), "red2": ("painted-steel", "alizarin", .68), "chip": ("bare-steel", "burnt-sienna", .65),
       "chrome": ("chromed-steel", "neutral-tint-pale", .82), "chrome2": ("chromed-steel", "neutral-tint", .6), "rust": ("chromed-steel", "burnt-sienna", .65),
       "rubber": ("rubber", "neutral-tint", .5), "rubber2": ("rubber", "sepia", .5),
       "poly": ("polypropylene", "paper", .95), "poly2": ("polypropylene", "shadow-blue", .7), "poly3": ("polypropylene", "yellow-ochre-pale", .85), "crack": ("polypropylene", "sepia", .5), "paper": ("polypropylene", "paper", .95),
       "pvc": ("soft-pvc", "neutral-tint-pale", .82), "grip": ("soft-pvc", "neutral-tint", .5), "vinyl": ("saddle-vinyl", "neutral-tint", .5), "vinyl2": ("saddle-vinyl", "sepia", .5), "tape": ("cloth-tape", "paper", .9),
       "gs": ("spoke-wire", "graphite", .35), "gp": ("polypropylene", "graphite", .35), "gv": ("soft-pvc", "graphite", .35)}
NOTES = text("Used 16-inch children's bicycle on two stabiliser wheels, painted wet: the faded red enamel is a pale alizarin brush line per tube with full alizarin on the underside and burnt sienna where it chipped, the tyres are freehand neutral-tint rings with a sepia touch low, the sun-bleached chain case is bare paper with a shadow-blue belly and its rear corner broken out, the dulled chrome is pale neutral tint and the replaced left grip is thicker and lighter than the right one.",
             "Gebrauchtes 16-Zoll-Kinderfahrrad auf zwei Stützrädern, nass gemalt: der verblasste rote Lack ist je Rohr ein heller Alizarinstrich mit vollem Alizarin an der Unterseite und gebrannter Siena an den Abplatzern, die Reifen sind freihändige Ringe in Neutraltinte mit einem Sepiatupfer unten, der ausgebleichte Kettenkasten ist blankes Papier mit schattenblauem Bauch und ausgebrochener hinterer Ecke, das stumpfe Chrom ist helle Neutraltinte, und der ersetzte linke Griff ist dicker und heller als der rechte.")


def body(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A soft body through hand-placed world rings (x, y, z, half x, half z[, exponent]) stacked upward."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def drop(p, id, bone, ink, z, at, radii, role="texture", **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    body(p, id, bone, ink, z, *[(x, y + ry * v, h, max(.001, rx * c), max(.001, rh * c)) for v, c in [(-1, .03), (-.83, .56), (-.5, .87), (0, 1), (.48, .88), (.82, .57), (1, .03)]], role=role, **more)


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def pen(p, id, bone, ink, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, ink, z, *[(*q, r) for q in points], role="detail", **more)


def along(p, id, bone, ink, z, *sections, views=ALL, solid=True, role="body"):
    """🍃 A flat-sided body along its bone: sections (u, v, w, half height, half width[, exponent])."""
    material, swatch, tone = p.palette[ink]
    p.soft(id, bone, list(sections), swatch, material, tone, z, views=views, solid=solid, role=role)


def puck(p, id, bone, ink, z, centre, w0, w1, radii, role="body", **more):
    """🥏 A round slice across the plane of its bone."""
    material, swatch, tone = p.palette[ink]
    p.disc(id, bone, centre, w0, w1, radii, swatch, material, tone, z, role=role, **more)


def hoop(cx, cy, radii, r, start=0.0, sweep=360.0):
    """⭕ A freehand ring or arc standing in the plane of the wheel: one hand-chosen radius per point."""
    closed = sweep == 360.0
    step = sweep / (len(radii) if closed else len(radii) - 1)
    points = [(cx + q * math.cos(math.radians(start + step * i)), cy + q * math.sin(math.radians(start + step * i)), .0008 * (-1) ** i, r) for i, q in enumerate(radii)]
    return points + [points[0]] if closed else points


def bar(r, rise, top, half, grip):
    """🦌 The riser handlebar as one bent brush line: (x, y) of the clamp and of the grips, half width of the clamp and of the whole bar."""
    (cx, cy), (tx, ty) = rise, top
    side = lambda s: [(tx, ty, s * grip, r), (tx, ty, s * (half + .095), r), (tx + (cx - tx) * .08, ty + (cy - ty) * .08, s * (half + .074), r), (cx + (tx - cx) * .08, cy + (ty - cy) * .08, s * (half + .008), r), (cx, cy, s * (half - .012), r)]
    return side(-1) + side(1)[::-1]


def s50(p):
    s = p.s
    puck(p, "stab-wheel-l", "frame", "pvc", (0, 1, 1), (-0.3, 0.06), 0.19, 0.218, (0.06, 0.06), views=FP)
    line(p, "stab-strut-l", "stab-l", "chrome", (0, 1.2, 1.5), (-0.3, 0.2025, 0.064, 0.0085), (-0.3, 0.13, 0.136, 0.0085), (-0.3, 0.06, 0.2045, 0.0085), views=FP, role="texture")
    line(p, "crank-arm-l", "crank", "chrome", (2, 3.5, 2.2), (0.01, 0.215, 0.046, 0.011), (-0.05, 0.215, 0.046, 0.0105), (-0.11, 0.215, 0.046, 0.009))
    body(p, "pedal-l", "pedal-l", "poly", (1.9, 3.6, 2.3), (-0.1, 0.204, 0.096, 0.042, 0.031, 5), (-0.1, 0.215, 0.096, 0.043, 0.0315, 5), (-0.1, 0.226, 0.096, 0.042, 0.031, 5))
    wheels = (("f", 0.43, "steer", (3, 6, 2), 12, (0.186, 0.187, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186), (24, 82, 143)),
              ("r", -0.3, "frame", (3, 1, 2), 5, (0.186, 0.185, 0.187, 0.186, 0.185, 0.187, 0.186, 0.187, 0.185, 0.186, 0.187, 0.185, 0.186, 0.187, 0.185, 0.186, 0.187, 0.186, 0.185, 0.187), (8, 67, 128)))
    for k, cx, still, z, start, radii, spokes in wheels:
        zs = lambda d: tuple(v + d for v in z)
        line(p, f"tyre-{k}", f"wheel-{k}", "rubber", z, *hoop(cx, 0.2025, radii, 0.0165, start))
        line(p, f"rim-{k}", f"wheel-{k}", "chrome", zs(.1), *hoop(cx, 0.2025, (0.162, 0.161, 0.163, 0.162, 0.161, 0.162, 0.163, 0.161, 0.162, 0.163, 0.161, 0.162, 0.163, 0.162, 0.161, 0.162), 0.0085, start + 9), role="texture")
        line(p, f"tyre-shade-{k}", still, "rubber2", zs(.2), *hoop(cx, 0.2025, (0.1815, 0.1825, 0.1815, 0.1825, 0.1815, 0.1825), 0.0205, -100, 76), role="texture")
        for i, a in enumerate(spokes):
            c, t = math.cos(math.radians(a)), math.sin(math.radians(a))
            pen(p, f"spoke-{k}-{i + 1}", f"wheel-{k}", "gs", zs(.3), (cx + 0.152 * c, 0.2025 + 0.152 * t, 0.002), (cx, 0.2025, 0.012), (cx - 0.152 * c, 0.2025 - 0.152 * t, 0.002), r=0.002)
        puck(p, f"hub-{k}", f"wheel-{k}", "chrome", zs(.4), (0, 0), -0.045, 0.045, (0.02, 0.02))
    for side, sign, views in (("l", 1, FP), ("r", -1, ALL)):
        line(p, f"chainstay-{side}", "frame", "red", (4, 3, 2.6), (-0.014, 0.214, sign * 0.03, 0.009), (-0.16, 0.207, sign * 0.041, 0.0088), (-0.3, 0.2025, sign * 0.05, 0.008), views=views)
        line(p, f"seatstay-{side}", "frame", "red", (4, 3, 2.6), (-0.062, 0.394, sign * 0.02, 0.0085), (-0.18, 0.3, sign * 0.034, 0.008), (-0.3, 0.2025, sign * 0.05, 0.0075), views=views)
    line(p, "seat-tube", "frame", "red", (4, 3, 3), (0.002, 0.213, 0, 0.016), (-0.04, 0.33, 0.0, 0.015), (-0.079, 0.444, 0, 0.015))
    line(p, "down-tube", "frame", "red", (4, 3, 3.5), (0.297, 0.445, 0, 0.016), (0.15, 0.333, 0, 0.0163), (0.0, 0.215, 0, 0.016))
    line(p, "top-tube", "frame", "red", (4, 3, 4), (0.272, 0.505, 0, 0.015), (0.11, 0.443, 0.001, 0.0152), (-0.056, 0.375, 0, 0.015))
    line(p, "head-tube", "frame", "red", (4.1, 5, 4.2), (0.308, 0.423, 0, 0.018), (0.287, 0.478, 0, 0.0185), (0.266, 0.532, 0, 0.018))
    line(p, "down-shade", "frame", "red2", (4.2, 3.1, 3.4), (0.27, 0.418, -0.004, 0.012), (0.155, 0.329, -0.004, 0.0125), (0.03, 0.232, -0.004, 0.012), role="texture")
    line(p, "top-shade", "frame", "red2", (4.2, 3.1, 3.9), (0.24, 0.487, -0.004, 0.0115), (0.11, 0.4365, -0.004, 0.0118), (-0.03, 0.379, -0.004, 0.0115), role="texture")
    for i, (at, radii) in enumerate((((0.118, 0.3065, -0.0165), (0.01, 0.0075, 0.004)), ((0.176, 0.3515, -0.0165), (0.008, 0.0075, 0.004)), ((0.072, 0.2708, -0.0165), (0.008, 0.0075, 0.004)), ((0.12, 0.4485, -0.0145), (0.009, 0.0075, 0.004)))):
        drop(p, f"paint-chip-{i + 1}", "frame", "chip", (4.4, 3.2, 4.3), at, radii)
    line(p, "seat-post", "seatpost", "chrome", (4.4, 3, 4.4), (-0.0651, 0.4041, 0, 0.011), (-0.079, 0.444, 0, 0.011), (-0.0928, 0.4845, 0, 0.011))
    along(p, "saddle-body", "saddle", "vinyl", (4.6, 3.2, 5), (-0.11, 0.03, 0, 0.015, 0.058, 2.6), (-0.05, 0.031, 0, 0.022, 0.07, 2.6), (0.04, 0.028, 0, 0.019, 0.037, 2.6), (0.11, 0.026, 0, 0.013, 0.02, 2.6))
    along(p, "saddle-shade", "saddle", "vinyl2", (4.65, 3.25, 4.9), (-0.08, 0.012, 0, 0.008, 0.05), (0.0, 0.012, 0, 0.008, 0.035), (0.07, 0.014, 0, 0.006, 0.02), role="texture")
    along(p, "saddle-tape", "saddle", "tape", (4.7, 3.3, 5.1), (-0.09, 0.03, 0, 0.0225, 0.068, 2.6), (-0.06, 0.031, 0, 0.0245, 0.072, 2.6), role="texture")
    for side, sign in (("r", -1), ("l", 1)):
        line(p, f"fork-blade-{side}", "steer", "red", (5, 5, 3), (0.3113, 0.414, sign * 0.045, 0.011), (0.372, 0.305, sign * 0.045, 0.0105), (0.43, 0.2025, sign * 0.045, 0.009), views=ALL if sign < 0 else FP)
    line(p, "fork-crown", "steer", "red", (5, 5, 3.2), (0.3113, 0.414, -0.06, 0.012), (0.312, 0.4145, 0, 0.0125), (0.3113, 0.414, 0.06, 0.012))
    drop(p, "caliper", "steer", "chrome2", (5.1, 5.1, 3.3), (0.332, 0.425, 0), (0.012, 0.012, 0.034))
    line(p, "steerer", "steer", "chrome", (5, 5, 4.5), (0.266, 0.532, 0, 0.0125), (0.245, 0.588, 0, 0.012), (0.2235, 0.6427, 0, 0.012))
    line(p, "stem", "steer", "chrome", (5.05, 5, 4.6), (0.224, 0.635, 0, 0.011), (0.243, 0.639, 0, 0.011), (0.2616, 0.6412, 0, 0.011))
    case = [(-0.352, 0.222, -0.042, 0.03, 0.007, 4), (-0.3, 0.212, -0.042, 0.058, 0.008, 4), (-0.2, 0.209, -0.042, 0.073, 0.008, 4), (-0.08, 0.213, -0.042, 0.085, 0.008, 4), (0.0, 0.215, -0.042, 0.089, 0.008, 4), (0.06, 0.215, -0.042, 0.066, 0.008, 4), (0.086, 0.215, -0.042, 0.02, 0.007, 4)]
    for name in ("case-paper", "case-paper-2"):
        along(p, name, "frame", "paper", 5.9, *case, views=(E_,), solid=False, role="texture")
    along(p, "chain-case", "frame", "poly", (6, 2.5, 2.5), *case)
    along(p, "case-shade", "frame", "poly2", (6.1, 2.6, 2.4), (-0.2, 0.158, -0.052, 0.016, 0.004), (-0.08, 0.148, -0.052, 0.018, 0.004), (0.0, 0.15, -0.052, 0.022, 0.004), (0.05, 0.172, -0.052, 0.03, 0.004), (0.074, 0.21, -0.052, 0.018, 0.004), role="texture")
    along(p, "case-yellowing", "frame", "poly3", (6.1, 2.6, 2.4), (-0.25, 0.25, -0.0515, 0.012, 0.0035), (-0.12, 0.268, -0.0515, 0.014, 0.0035), (-0.02, 0.28, -0.0515, 0.012, 0.0035), role="texture")
    pen(p, "case-scuff-1", "frame", "gp", (6.2, 2.7, 2.4), (-0.195, 0.268, -0.0515), (-0.135, 0.27, -0.0515), (-0.075, 0.267, -0.0515))
    pen(p, "case-scuff-2", "frame", "gp", (6.2, 2.7, 2.4), (-0.16, 0.24, -0.0515), (-0.11, 0.243, -0.0515), (-0.07, 0.239, -0.0515))
    pen(p, "case-crack", "frame", "gp", (6.2, 2.7, 2.4), (-0.3, 0.2, -0.0515), (-0.318, 0.188, -0.0515), (-0.322, 0.168, -0.0515))
    drop(p, "case-break", "frame", "crack", (6.3, 2.7, 2.4), (-0.335, 0.184, -0.0505), (0.011, 0.009, 0.004))
    line(p, "spindle", "crank", "chrome", (6.5, 3.4, 2.4), (0, 0.215, -0.07, 0.008), (0, 0.215, -0.01, 0.008), (0, 0.215, 0.052, 0.008), role="texture")
    line(p, "crank-arm-r", "crank", "chrome", (7, 3.5, 2.6), (-0.01, 0.215, -0.064, 0.011), (0.05, 0.215, -0.064, 0.0105), (0.11, 0.215, -0.064, 0.009))
    body(p, "pedal-r", "pedal-r", "poly", (7.5, 3.6, 2.7), (0.1, 0.204, -0.1075, 0.042, 0.0375, 5), (0.1, 0.215, -0.1075, 0.043, 0.038, 5), (0.1, 0.226, -0.1075, 0.042, 0.0375, 5))
    line(p, "stab-strut-r", "stab-r", "chrome", (8, 1.2, 1.5), (-0.3, 0.2025, -0.064, 0.0085), (-0.3, 0.13, -0.136, 0.0085), (-0.3, 0.06, -0.2045, 0.0085))
    puck(p, "stab-wheel-r", "frame", "pvc", (9, 1, 1), (-0.3, 0.06), -0.218, -0.19, (0.06, 0.06))
    puck(p, "stab-hub-r", "frame", "grip", (9.1, 1.1, 1.1), (-0.3, 0.06), -0.223, -0.2, (0.014, 0.014), role="texture")
    puck(p, "stab-hub-l", "frame", "grip", (0, 1.1, 1.1), (-0.3, 0.06), 0.2, 0.223, (0.014, 0.014), role="texture", views=FP)
    line(p, "handlebar", "steer", "chrome", (8, 5.5, 6), *bar(0.011, (0.2616, 0.6412), (0.2232, 0.7551), 0.05, 0.25))
    line(p, "bar-rust", "steer", "rust", (8.1, 5.6, 6.1), (0.2616, 0.6412, -0.028, 0.014), (0.2616, 0.6412, 0.018, 0.014), role="texture")
    line(p, "grip-l", "steer", "pvc", (7.9, 5.7, 6.2), (0.2232, 0.7551, 0.166, 0.019), (0.2232, 0.7551, 0.21, 0.0195), (0.2232, 0.7551, 0.251, 0.019))
    line(p, "grip-r", "steer", "grip", (8.2, 5.7, 6.2), (0.2232, 0.7551, -0.252, 0.016), (0.2232, 0.7551, -0.2, 0.0165), (0.2232, 0.7551, -0.156, 0.016), role="texture")
    drop(p, "bell", "steer", "chrome", (7.95, 5.8, 6.5), (0.2142, 0.776, 0.122), (0.026, 0.02, 0.026), role="body")
    drop(p, "bell-rust", "steer", "rust", (7.96, 5.9, 6.6), (0.218, 0.792, 0.118), (0.011, 0.005, 0.011))
    line(p, "brake-lever", "steer", "chrome2", (8.3, 5.6, 5.9), (0.2455, 0.7583, -0.148, 0.0075), (0.258, 0.7585, -0.19, 0.0075), (0.2703, 0.7582, -0.236, 0.0075), role="texture")
    pen(p, "brake-cable", "steer", "gv", (8.3, 5.6, 5.9), (0.25, 0.7579, -0.146), (0.2868, 0.7152, -0.1), (0.3135, 0.5755, -0.045), (0.3373, 0.4411, -0.03))
    s.ground(E_, "ground", ROOT, [(-0.54, 0.0), (-0.2, 0.006), (0.3, 0.003), (0.66, 0.0), (0.72, -0.016), (0.3, -0.03), (-0.2, -0.027), (-0.5, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.29, 0.0), (0.0, 0.006), (0.29, 0.0), (0.36, -0.016), (0.05, -0.03), (-0.25, -0.02)])
    s.ground(P_, "ground", ROOT, [(-0.45, -0.262, K), (0.1, -0.265), (0.64, -0.262, K), (0.7, -0.29), (0.3, -0.31), (-0.2, -0.305), (-0.4, -0.29)])


def s100(p):
    s = p.s
    puck(p, "stab-wheel-l", "frame", "pvc", (0, 1, 1), (-0.3, 0.06), 0.186, 0.22, (0.06, 0.06), views=FP, role="texture")
    line(p, "stab-strut-l", "stab-l", "chrome", (0, 1.2, 1.5), (-0.3, 0.2025, 0.064, 0.012), (-0.3, 0.06, 0.203, 0.012), views=FP, role="texture")
    line(p, "crank-arm-l", "crank", "chrome2", (2, 3.5, 2.2), (0.01, 0.215, 0.05, 0.0125), (-0.11, 0.215, 0.05, 0.012), role="texture")
    drop(p, "pedal-l", "pedal-l", "poly", (1.9, 3.6, 2.3), (-0.1, 0.215, 0.097), (0.045, 0.015, 0.032))
    for k, cx, still, z, start, radii, spokes in (("f", 0.43, "steer", (3, 6, 2), 15, (0.1825, 0.184, 0.1815, 0.183, 0.182, 0.1835, 0.1815, 0.183, 0.182, 0.184, 0.1815, 0.183, 0.182, 0.1835, 0.1815, 0.183, 0.182, 0.184, 0.1815, 0.183, 0.182, 0.1835), (35, 118)), ("r", -0.3, "frame", (3, 1, 2), 3, (0.183, 0.1815, 0.184, 0.182, 0.183, 0.1815, 0.1835, 0.182, 0.183, 0.1815, 0.184, 0.182, 0.183, 0.1815, 0.1835, 0.182, 0.183, 0.1815, 0.184, 0.182, 0.183, 0.1815), (62, 151))):
        zs = lambda d: tuple(v + d for v in z)
        line(p, f"tyre-{k}", f"wheel-{k}", "rubber", z, *hoop(cx, 0.2025, radii, 0.02, start))
        line(p, f"tyre-shade-{k}", still, "rubber2", zs(.2), *hoop(cx, 0.2025, (0.174, 0.175, 0.174, 0.175, 0.174), 0.028, -98, 70), role="texture")
        for i, a in enumerate(spokes):
            c, t = math.cos(math.radians(a)), math.sin(math.radians(a))
            pen(p, f"spoke-{k}-{i + 1}", f"wheel-{k}", "gs", zs(.3), (cx + 0.16 * c, 0.2025 + 0.16 * t, 0.002), (cx, 0.2025, 0.014), (cx - 0.16 * c, 0.2025 - 0.16 * t, 0.002), r=0.004)
        drop(p, f"hub-{k}", f"wheel-{k}", "chrome", zs(.4), (cx, 0.2025, 0), (0.024, 0.024, 0.05))
    for side, sign, views in (("l", 1, FP), ("r", -1, ALL)):
        line(p, f"chainstay-{side}", "frame", "red", (4, 3, 2.6), (-0.015, 0.214, sign * 0.032, 0.013), (-0.3, 0.2025, sign * 0.052, 0.013), views=views, role="texture")
        line(p, f"seatstay-{side}", "frame", "red", (4, 3, 2.6), (-0.064, 0.392, sign * 0.022, 0.013), (-0.3, 0.2025, sign * 0.052, 0.013), views=views, role="texture")
    line(p, "seat-tube", "frame", "red", (4, 3, 3), (0.002, 0.213, 0, 0.016), (-0.042, 0.33, 0, 0.0155), (-0.08, 0.445, 0, 0.0155))
    line(p, "down-tube", "frame", "red", (4, 3, 3.5), (0.298, 0.446, 0, 0.0165), (0.148, 0.335, 0, 0.017), (0.0, 0.215, 0, 0.0165))
    line(p, "top-tube", "frame", "red", (4, 3, 4), (0.273, 0.506, 0, 0.0155), (0.108, 0.445, 0, 0.016), (-0.057, 0.375, 0, 0.0155))
    line(p, "head-tube", "frame", "red", (4.1, 5, 4.2), (0.309, 0.421, 0, 0.019), (0.265, 0.534, 0, 0.019))
    line(p, "down-shade", "frame", "red2", (4.2, 3.1, 3.4), (0.262, 0.408, -0.008, 0.0135), (0.15, 0.322, -0.008, 0.014), (0.035, 0.231, -0.008, 0.0135), role="texture")
    line(p, "seat-post", "seatpost", "chrome", (4.4, 3, 4.4), (-0.065, 0.404, 0, 0.013), (-0.093, 0.485, 0, 0.013), role="texture")
    along(p, "saddle-body", "saddle", "vinyl", (4.6, 3.2, 5), (-0.11, 0.03, 0, 0.017, 0.058, 2.6), (-0.04, 0.031, 0, 0.023, 0.068, 2.6), (0.05, 0.028, 0, 0.019, 0.034, 2.6), (0.11, 0.026, 0, 0.015, 0.02, 2.6))
    along(p, "saddle-tape", "saddle", "tape", (4.7, 3.3, 5.1), (-0.094, 0.03, 0, 0.0245, 0.068, 2.6), (-0.058, 0.031, 0, 0.027, 0.073, 2.6), role="texture")
    for side, sign in (("r", -1), ("l", 1)):
        line(p, f"fork-blade-{side}", "steer", "red", (5, 5, 3), (0.3113, 0.414, sign * 0.046, 0.013), (0.43, 0.2025, sign * 0.046, 0.013), views=ALL if sign < 0 else FP, role="texture")
    line(p, "fork-crown", "steer", "red", (5, 5, 3.2), (0.3113, 0.414, -0.062, 0.014), (0.3113, 0.414, 0.062, 0.014), role="texture")
    drop(p, "caliper", "steer", "chrome2", (5.1, 5.1, 3.3), (0.334, 0.426, 0), (0.015, 0.015, 0.036))
    line(p, "steerer", "steer", "chrome", (5, 5, 4.5), (0.266, 0.532, 0, 0.013), (0.243, 0.6, 0, 0.013), (0.258, 0.642, 0, 0.013), role="texture")
    case = [(-0.35, 0.222, -0.043, 0.032, 0.008, 4), (-0.29, 0.211, -0.043, 0.06, 0.009, 4), (-0.1, 0.212, -0.043, 0.083, 0.009, 4), (0.0, 0.215, -0.043, 0.089, 0.009, 4), (0.085, 0.215, -0.043, 0.025, 0.008, 4)]
    for name in ("case-paper", "case-paper-2"):
        along(p, name, "frame", "paper", 5.9, *case, views=(E_,), solid=False, role="texture")
    along(p, "chain-case", "frame", "poly", (6, 2.5, 2.5), *case)
    along(p, "case-shade", "frame", "poly2", (6.1, 2.6, 2.4), (-0.19, 0.162, -0.056, 0.02, 0.006), (-0.06, 0.152, -0.056, 0.024, 0.006), (0.03, 0.165, -0.056, 0.03, 0.006), (0.07, 0.205, -0.056, 0.02, 0.006), role="texture")
    drop(p, "case-break", "frame", "crack", (6.3, 2.7, 2.4), (-0.33, 0.186, -0.053), (0.016, 0.015, 0.006))
    line(p, "crank-arm-r", "crank", "chrome2", (7, 3.5, 2.6), (-0.01, 0.215, -0.066, 0.0125), (0.11, 0.215, -0.066, 0.012), role="texture")
    line(p, "spindle", "crank", "chrome2", (6.5, 3.4, 2.4), (0, 0.215, -0.072, 0.012), (0, 0.215, 0.056, 0.012), role="texture")
    drop(p, "pedal-r", "pedal-r", "poly", (7.5, 3.6, 2.7), (0.1, 0.215, -0.108), (0.045, 0.015, 0.038), role="body")
    line(p, "stab-strut-r", "stab-r", "chrome", (8, 1.2, 1.5), (-0.3, 0.2025, -0.064, 0.012), (-0.3, 0.06, -0.203, 0.012), role="texture")
    puck(p, "stab-wheel-r", "frame", "pvc", (9, 1, 1), (-0.3, 0.06), -0.22, -0.186, (0.06, 0.06))
    line(p, "handlebar", "steer", "chrome", (8, 5.5, 6), *bar(0.013, (0.26, 0.642), (0.2232, 0.754), 0.05, 0.25))
    line(p, "grip-l", "steer", "pvc", (7.9, 5.7, 6.2), (0.2232, 0.754, 0.17, 0.022), (0.2232, 0.754, 0.252, 0.022))
    line(p, "grip-r", "steer", "grip", (8.2, 5.7, 6.2), (0.2232, 0.754, -0.253, 0.018), (0.2232, 0.754, -0.16, 0.018), role="texture")
    drop(p, "bell", "steer", "chrome", (7.95, 5.8, 6.5), (0.214, 0.774, 0.122), (0.028, 0.022, 0.028))
    s.ground(E_, "ground", ROOT, [(-0.55, 0.0), (0.0, 0.01), (0.67, 0.0), (0.74, -0.026), (0.2, -0.05), (-0.5, -0.035)])
    s.ground(F_, "ground", ROOT, [(-0.3, 0.0), (0.0, 0.01), (0.3, 0.0), (0.38, -0.026), (0.05, -0.05), (-0.26, -0.035)])
    s.ground(P_, "ground", ROOT, [(-0.45, -0.266, K), (0.65, -0.266, K), (0.72, -0.3), (0.2, -0.33), (-0.38, -0.31)])


def s200(p):
    s = p.s
    drop(p, "stab-wheel-l", "stab-l", "pvc", (0, 1, 1), (-0.3, 0.06, 0.202), (0.06, 0.06, 0.03), views=FP)
    line(p, "stab-strut-l", "stab-l", "chrome", (0, 1.2, 1.5), (-0.3, 0.2025, 0.064, 0.02), (-0.3, 0.075, 0.19, 0.02), views=FP, role="texture")
    for k, cx, still, z, start, radii in (("f", 0.43, "steer", (3, 6, 2), 20, (0.1725, 0.174, 0.171, 0.173, 0.172, 0.174, 0.171, 0.173, 0.172, 0.1735, 0.171, 0.173, 0.172, 0.174, 0.1715, 0.173, 0.172, 0.1735)), ("r", -0.3, "frame", (3, 1, 2), 0, (0.173, 0.171, 0.174, 0.172, 0.173, 0.171, 0.174, 0.172, 0.173, 0.1715, 0.174, 0.172, 0.173, 0.171, 0.174, 0.172, 0.1735, 0.1715))):
        line(p, f"tyre-{k}", f"wheel-{k}", "rubber", z, *hoop(cx, 0.2025, radii, 0.03, start))
        line(p, f"tyre-shade-{k}", still, "rubber2", tuple(v + .2 for v in z), *hoop(cx, 0.2025, (0.156, 0.157, 0.156, 0.157), 0.045, -76, 62), role="texture")
    line(p, "rear-stays", "frame", "red2", (3.6, 3, 2.6), (-0.3, 0.2025, 0.0, 0.022), (-0.15, 0.209, 0, 0.022), (-0.02, 0.216, 0, 0.022), role="texture")
    line(p, "seat-stays", "frame", "red2", (3.6, 3, 2.6), (-0.3, 0.2025, 0.0, 0.022), (-0.18, 0.3, 0, 0.022), (-0.066, 0.39, 0, 0.022), role="texture")
    line(p, "seat-tube", "frame", "red", (4, 3, 3), (0.002, 0.213, 0, 0.028), (-0.04, 0.33, 0, 0.027), (-0.078, 0.44, 0, 0.027))
    line(p, "down-tube", "frame", "red", (4, 3, 3.5), (0.292, 0.442, 0, 0.03), (0.15, 0.335, 0, 0.03), (0.0, 0.215, 0, 0.03))
    line(p, "top-tube", "frame", "red", (4, 3, 4), (0.268, 0.502, 0, 0.026), (0.11, 0.445, 0, 0.027), (-0.055, 0.376, 0, 0.026))
    drop(p, "paint-chip", "frame", "chip", (4.4, 3.2, 3.6), (0.13, 0.318, -0.028), (0.032, 0.03, 0.014))
    line(p, "seat-post", "seatpost", "chrome", (4.4, 3, 4.4), (-0.066, 0.404, 0, 0.02), (-0.093, 0.486, 0, 0.02), role="texture")
    along(p, "saddle-body", "saddle", "vinyl", (4.6, 3.2, 5), (-0.11, 0.03, 0, 0.03, 0.06, 2.6), (0.0, 0.03, 0, 0.03, 0.046, 2.6), (0.11, 0.028, 0, 0.023, 0.026, 2.6))
    line(p, "fork", "steer", "red", (5, 5, 3), (0.43, 0.2025, 0, 0.027), (0.3113, 0.414, 0, 0.029), (0.2665, 0.531, 0, 0.028))
    line(p, "steerer", "steer", "chrome", (5.1, 5, 4.5), (0.264, 0.538, 0, 0.02), (0.246, 0.6, 0, 0.02), (0.258, 0.642, 0, 0.02), role="texture")
    case = [(-0.345, 0.224, -0.045, 0.035, 0.012, 4), (-0.28, 0.212, -0.045, 0.062, 0.013, 4), (-0.08, 0.213, -0.045, 0.084, 0.013, 4), (0.02, 0.215, -0.045, 0.086, 0.013, 4), (0.085, 0.215, -0.045, 0.03, 0.012, 4)]
    for name in ("case-paper", "case-paper-2"):
        along(p, name, "frame", "paper", 5.9, *case, views=(E_,), solid=False, role="texture")
    along(p, "chain-case", "frame", "poly", (6, 2.5, 2.5), *case)
    along(p, "case-shade", "frame", "poly2", (6.1, 2.6, 2.4), (-0.17, 0.165, -0.064, 0.024, 0.009), (-0.04, 0.156, -0.064, 0.028, 0.009), (0.05, 0.178, -0.064, 0.034, 0.009), role="texture")
    line(p, "cranks", "crank", "chrome2", (7, 3.5, 2.6), (-0.1, 0.215, 0.05, 0.02), (0.0, 0.215, -0.01, 0.02), (0.1, 0.215, -0.068, 0.02), role="texture")
    drop(p, "pedal-l", "pedal-l", "poly", (1.9, 3.6, 2.7), (-0.1, 0.215, 0.097), (0.046, 0.03, 0.032))
    drop(p, "pedal-r", "pedal-r", "poly", (7.5, 3.6, 2.7), (0.1, 0.215, -0.108), (0.046, 0.03, 0.038))
    line(p, "stab-strut-r", "stab-r", "chrome", (8, 1.2, 1.5), (-0.3, 0.2025, -0.064, 0.02), (-0.3, 0.075, -0.19, 0.02), role="texture")
    drop(p, "stab-wheel-r", "stab-r", "pvc", (9, 1, 1), (-0.3, 0.06, -0.202), (0.06, 0.06, 0.03))
    line(p, "handlebar", "steer", "chrome", (8, 5.5, 6), *bar(0.02, (0.26, 0.642), (0.2232, 0.748), 0.05, 0.248), role="texture")
    drop(p, "bell", "steer", "chrome2", (7.95, 5.8, 6.5), (0.214, 0.765, 0.122), (0.032, 0.03, 0.032))
    s.ground(E_, "ground", ROOT, [(-0.56, 0.0), (0.0, 0.02), (0.68, 0.0), (0.78, -0.05), (0.1, -0.1), (-0.5, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.31, 0.0), (0.0, 0.02), (0.31, 0.0), (0.4, -0.05), (0.05, -0.1), (-0.27, -0.06)])
    s.ground(P_, "ground", ROOT, [(-0.42, -0.27, K), (0.66, -0.27, K), (0.76, -0.33), (0.2, -0.38), (-0.35, -0.34)])


def s500(p):
    s = p.s
    drop(p, "stab-l", "stab-l", "pvc", (0, 1, 1), (-0.3, 0.062, 0.2), (0.06, 0.06, 0.04), views=FP)
    for k, cx, z, start, radii in (("f", 0.43, (3, 6, 2), 10, (0.1625, 0.164, 0.161, 0.163, 0.162, 0.164, 0.161, 0.163, 0.162, 0.163, 0.1615, 0.164, 0.162, 0.163)), ("r", -0.3, (3, 1, 2), 0, (0.163, 0.161, 0.164, 0.162, 0.163, 0.161, 0.164, 0.162, 0.163, 0.162, 0.164, 0.1615, 0.163, 0.162))):
        line(p, f"tyre-{k}", f"wheel-{k}", "rubber", z, *hoop(cx, 0.2025, radii, 0.04, start), role="texture")
    along(p, "frame", "frame", "red", (4, 3, 3), (-0.3, 0.2025, 0, 0.04, 0.035, 3), (-0.13, 0.3, 0, 0.13, 0.036, 3), (-0.02, 0.29, 0, 0.115, 0.036, 3), (0.14, 0.375, 0, 0.085, 0.036, 3), (0.285, 0.485, 0, 0.05, 0.035, 3))
    along(p, "frame-touch", "frame", "red2", (4.2, 3.1, 2.9), (-0.05, 0.215, -0.047, 0.034, 0.02), (0.1, 0.31, -0.047, 0.035, 0.02), (0.24, 0.435, -0.047, 0.028, 0.02), role="texture")
    line(p, "fork", "steer", "red", (5, 5, 3.2), (0.43, 0.2025, 0, 0.0375), (0.3113, 0.414, 0, 0.04), (0.255, 0.6, 0, 0.0375), (0.227, 0.735, 0, 0.035), role="texture")
    line(p, "cranks", "crank", "chrome2", (7, 3.5, 2.6), (-0.1, 0.215, 0.062, 0.03), (0.0, 0.215, -0.004, 0.03), (0.1, 0.215, -0.07, 0.03), role="texture")
    line(p, "handlebar", "steer", "chrome", (8, 5.5, 6), (0.2232, 0.757, -0.22, 0.0375), (0.224, 0.757, 0.0, 0.0375), (0.2232, 0.757, 0.22, 0.0375), role="texture")
    drop(p, "saddle", "saddle", "vinyl", (4.6, 3.2, 5), (-0.093, 0.495, 0), (0.1, 0.038, 0.045))
    drop(p, "stab-r", "stab-r", "pvc", (9, 1, 1), (-0.3, 0.062, -0.2), (0.06, 0.06, 0.04))
    s.ground(E_, "ground", ROOT, [(-0.6, 0.0), (0.0, 0.03), (0.72, 0.0), (0.85, -0.12), (0.1, -0.2), (-0.52, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.33, 0.0), (0.0, 0.03), (0.33, 0.0), (0.45, -0.12), (0.05, -0.2), (-0.28, -0.13)])
    s.ground(P_, "ground", ROOT, [(-0.4, -0.28, K), (0.68, -0.28, K), (0.85, -0.4), (0.2, -0.48), (-0.3, -0.42)])


SHEETS = [
    (50, s50,
     [("The small bicycle as it stands in the depot, painted wet: each tube of the low frame one pale alizarin brush line in pencil with full alizarin under down tube and top tube, tyres as freehand neutral-tint rings with a sepia touch low, pale rims and a few pencil spokes, the big chain case as bare paper with a blue belly, the tall riser bar and the two splayed stabiliser wheels in pale neutral tint.",
       "Das kleine Fahrrad, wie es im Lager steht, nass gemalt: jedes Rohr des tiefen Rahmens ein heller Alizarinstrich im Bleistift mit vollem Alizarin unter Unter- und Oberrohr, Reifen als freihändige Ringe in Neutraltinte mit einem Sepiatupfer unten, helle Felgen und wenige Bleistiftspeichen, der grosse Kettenkasten als blankes Papier mit blauem Bauch, der hohe Lenker und die zwei gespreizten Stützräder in heller Neutraltinte."),
      ("Envelope 1.135 x 0.50 x 0.796 m, wheels 405 mm. Tyres are painted 33 mm wide instead of 47 mm, stays, struts and lever 15 to 18 mm, the brake cable and spokes as pencil.",
       "Hülle 1,135 x 0,50 x 0,796 m, Räder 405 mm. Die Reifen sind 33 mm breit gemalt statt 47 mm, Streben, Stützen und Hebel 15 bis 18 mm, Bremszug und Speichen als Bleistift."),
      ("Six pencil spokes per wheel stand for all; the handlebar is one bent line; stem and steerer two strokes; the caliper is one dark touch; the bottom bracket shell disappears in the chain case.",
       "Sechs Bleistiftspeichen je Rad stehen für alle; der Lenker ist eine gebogene Linie; Vorbau und Gabelschaft zwei Striche; die Bremszange ist ein dunkler Tupfer; das Tretlagergehäuse geht im Kettenkasten auf."),
      ("Axle nuts, saddle clamp, brake clamp, caliper arms, tread and the left pedal, left stay, left strut and left stabiliser wheel in the side elevation (they lie behind their twins).",
       "Achsmuttern, Sattelkloben, Bremsschelle, Zangenarme, Profil sowie linkes Pedal, linke Strebe, linke Stütze und linkes Stützrad in der Seitenansicht (sie liegen hinter ihren Zwillingen).")],
     [("Sixty-four soft bodies: every tube a tube on its bone, tyres and rims as rings, the chain case a flat teardrop, second washes as bodies of their own in full alizarin, sepia, shadow-blue and sienna.",
       "Vierundsechzig weiche Körper: jedes Rohr ein Rohr an seinem Knochen, Reifen und Felgen als Ringe, der Kettenkasten ein flacher Tropfen, die zweiten Lavierungen als eigene Körper in vollem Alizarin, Sepia, Schattenblau und Siena."),
      ("As the 1:50 drawing; second-wash bodies stand 4 to 6 mm proud, pencil strokes are graphite tubes of 4 to 5 mm.", "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 4 bis 6 mm vor, Bleistiftstriche sind Graphitrohre von 4 bis 5 mm."),
      ("The tyre is a round tube, the chain case a solid lens with its rear lower corner drawn in.", "Der Reifen ist ein rundes Rohr, der Kettenkasten eine massive Linse mit eingezogener hinterer unterer Ecke."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size: the three main tubes keep their pencil, stays and fork blades are line-less strokes, the tyres thicker rings with two pencil diameters, chain case, saddle with its pale tape, the dark right and the thick pale left grip.",
       "Halb so gross: die drei Hauptrohre behalten den Bleistift, Streben und Gabelscheiden sind Striche ohne Linie, die Reifen dickere Ringe mit zwei Bleistiftdurchmessern, Kettenkasten, Sattel mit hellem Band, der dunkle rechte und der dicke helle linke Griff."),
      ("Envelope 1.135 x 0.50 x 0.796 m. Tyres are painted 40 mm, tubes 31 to 34 mm, stays, struts, cranks and bar 24 to 26 mm wide.",
       "Hülle 1,135 x 0,50 x 0,796 m. Die Reifen sind 40 mm breit gemalt, Rohre 31 bis 34 mm, Streben, Stützen, Kurbeln und Lenker 24 bis 26 mm."),
      ("Rim and tyre are one ring; steerer and stem one bent stroke; pedals are single drops; the broken corner stays as one sepia touch.",
       "Felge und Reifen sind ein Ring; Gabelschaft und Vorbau ein gebogener Strich; Pedale sind einzelne Tropfen; die ausgebrochene Ecke bleibt als ein Sepiatupfer."),
      ("Paint chips, scuffs, yellowing, brake lever and cable, rust on the chrome, stabiliser hubs.", "Lackabplatzer, Schrammen, Vergilbung, Bremshebel und Zug, Rost am Chrom, Naben der Stützräder.")],
     [("Forty-three soft bodies, one per stroke of the drawing.", "Dreiundvierzig weiche Körper, einer je Strich der Zeichnung."),
      ("As the 1:100 drawing; second-wash bodies stand 8 to 13 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 8 bis 13 mm vor."),
      ("Hubs are drops, pedals lenses.", "Naben sind Tropfen, Pedale Linsen."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: two fat tyre rings with a sepia touch, the frame as three pale red strokes with the rear triangle in full alizarin, the fork as one stroke, the chain case as a paper lens, a dark saddle, the bar and the stabilisers as pale line-less touches, one sienna chip.",
       "Eine Lavierung je Masse: zwei dicke Reifenringe mit Sepiatupfer, der Rahmen als drei hellrote Striche mit dem Hinterbau in vollem Alizarin, die Gabel als ein Strich, der Kettenkasten als Papierlinse, ein dunkler Sattel, Lenker und Stützräder als helle Tupfer ohne Linie, ein Abplatzer in Siena."),
      ("Envelope 1.135 x 0.50 x 0.796 m. Tyres and main tubes are painted 52 to 60 mm wide (0.3 mm on paper), bar, struts and cranks 40 mm.",
       "Hülle 1,135 x 0,50 x 0,796 m. Reifen und Hauptrohre sind 52 bis 60 mm breit gemalt (0,3 mm auf dem Papier), Lenker, Stützen und Kurbeln 40 mm."),
      ("Chain stays and seat stays are one stroke each in the wheel plane; head tube, crown and blades one fork stroke; both cranks and the spindle one stroke.",
       "Ketten- und Sitzstreben sind je ein Strich in der Radebene; Steuerrohr, Gabelkopf und Scheiden ein Gabelstrich; beide Kurbeln und die Achse ein Strich."),
      ("Hubs, spokes, grips, tape, every pencil detail.", "Naben, Speichen, Griffe, Band, jedes Bleistiftdetail.")],
     [("Twenty-five soft bodies, one per touch.", "Fünfundzwanzig weiche Körper, einer je Tupfer."),
      ("As the 1:200 drawing; second-wash bodies stand 15 to 20 mm proud.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung stehen 15 bis 20 mm vor."),
      ("Stabiliser wheels are lenses, the rear triangle lies in the wheel plane.", "Stützräder sind Linsen, der Hinterbau liegt in der Radebene."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of a child's bicycle, two millimetres long: two dark rings, between them one pale red wedge in pencil with a full red touch along its belly, a red stroke up to a pale bar, one dark dash of crank across its belly, a dark saddle drop and a pale stabiliser drop, on a blue dash.",
       "Das Zeichen eines Kinderfahrrads, zwei Millimeter lang: zwei dunkle Ringe, dazwischen ein hellroter Keil im Bleistift mit einem vollen roten Tupfer am Bauch, ein roter Strich hinauf zu einem hellen Lenker, ein dunkler Kurbelstrich quer über dem Bauch, ein dunkler Satteltropfen und ein heller Stützradtropfen, auf einem blauen Strich."),
      ("Envelope 1.13 x 0.48 x 0.794 m. Tyres are painted 80 mm, fork and bar 75 mm, the crank stroke 60 mm wide.", "Hülle 1,13 x 0,48 x 0,794 m. Die Reifen sind 80 mm breit gemalt, Gabel und Lenker 75 mm, der Kurbelstrich 60 mm."),
      ("Frame and chain case are one wedge; both cranks and the spindle one stroke that turns on its own; fork, steerer and stem one stroke; strut and stabiliser wheel one drop.",
       "Rahmen und Kettenkasten sind ein Keil; beide Kurbeln und die Welle ein Strich, der für sich dreht; Gabel, Schaft und Vorbau ein Strich; Stütze und Stützrad ein Tropfen."),
      ("Pedals, seat post, bell, every trace of use, every pencil line but the contour of the frame.", "Pedale, Sattelstütze, Klingel, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur des Rahmens.")],
     [("Ten bodies: two tyre rings, frame wedge with its red touch 30 mm proud on the right face, the crank stroke through it, fork, bar, saddle and two stabiliser drops.",
       "Zehn Körper: zwei Reifenringe, Rahmenkeil mit rotem Tupfer 30 mm vorstehend auf der rechten Seite, der Kurbelstrich hindurch, Gabel, Lenker, Sattel und zwei Stützradtropfen."),
      ("As the 1:500 drawing.", "Wie die Zeichnung 1:500."),
      ("The frame is a solid wedge 72 mm thick.", "Der Rahmen ist ein massiver Keil von 72 mm Dicke."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
