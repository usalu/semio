"""🐘 Used B flat sousaphone laid on the floor of the band room, in aquarell at 1:50, 1:100, 1:200 and 1:500: the lacquered brass coil, neck and bell in pale ochre with a full ochre touch on the shadow side, burnt sienna where the lacquer is rubbed off and in the throat of the bell, the nickel valves in neutral tint. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, ALL, text, soft, lathe
from garden import Garden, orient
from c_kit import zof

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-sousaphone", "floor"
NOLINE = {E_: "texture", F_: "texture", P_: "texture"}
INK = {"brass": ("brass-lacquer", "yellow-ochre-pale", .9), "brass2": ("brass-lacquer", "yellow-ochre", .7), "light": ("brass-lacquer", "paper", .95),
       "worn": ("brass-worn", "burnt-sienna", .65), "pit": ("brass-worn", "sepia", .5), "patch": ("brass-patch", "burnt-sienna-pale", .85),
       "nickel": ("nickel-plate", "neutral-tint-pale", .8), "nickel2": ("nickel-plate", "neutral-tint", .6),
       "silver": ("silver-plate", "neutral-tint-pale", .9), "silver2": ("silver-plate", "neutral-tint", .6), "g": ("brass-lacquer", "graphite", .35)}
NOTES = text("Used sousaphone lying on its large turn, painted wet: coil, neck and bell are one pale ochre wash inside a pencil line, with a full ochre touch low on the shadow side and bare paper on top; burnt sienna marks the bare brass under the left hand, on the shoulder bow, round the bell rim and in the throat, a sepia drop sits in the dent of the front bow, and the nickel valves are neutral tint.",
             "Gebrauchtes Sousaphon auf seiner grossen Windung liegend, nass gemalt: Windung, Hals und Schallbecher sind eine helle Ockerlavierung in einer Bleistiftlinie, mit vollem Ockertupfer unten auf der Schattenseite und blankem Papier oben; gebrannte Siena zeigt das blanke Messing unter der linken Hand, am Schulterbogen, um den Becherrand und in der Kehle, ein Sepiatropfen sitzt in der Delle des vorderen Bogens, und die Nickelventile sind Neutraltinte.")


def up(z, by=.1):
    """⬆️ The paint order just over `z`."""
    return tuple(v + by for v in z)


def turn(p, degrees, lift, radius=.36):
    """🌀 A world point on the coil: the angle from the front bow round by the lower bow, the height over the plane of the coil and the distance from its centre."""
    f, a = p.s.bones["body"]["frame"], math.radians(degrees)
    return tuple(f["o"][k] + radius * (math.cos(a) * f["u"][k] - math.sin(a) * f["w"][k]) + lift * f["v"][k] for k in range(3))


def wound(p, *marks):
    """🥨 Hand-placed marks (angle, lift, radius of the turn, half width of the tube) as world points."""
    return [(*turn(p, a, lift, radius), *width) for a, lift, radius, *width in marks]


def flare(p, along, out=0.0, at=0.0):
    """📯 A world point on the bell: the distance along its axis from the throat, the distance from the axis and the angle round it (120 is straight down, 210 the far flank seen from above)."""
    f, a = p.s.bones["bell"]["frame"], math.radians(at)
    return tuple(f["o"][k] + along * f["u"][k] + out * (math.cos(a) * f["v"][k] + math.sin(a) * f["w"][k]) for k in range(3))


def round_bell(p, at):
    """🧭 The direction round the bell axis at an angle, across a strip that lies on the flare."""
    f, a = p.s.bones["bell"]["frame"], math.radians(at)
    return tuple(-math.sin(a) * f["v"][k] + math.cos(a) * f["w"][k] for k in range(3))


def socket(p, up_the_neck):
    """🔩 A world point on the axis of the neck, measured from the rim of the collar towards the bell."""
    f = p.s.bones["neck"]["frame"]
    return tuple(f["o"][k] - up_the_neck * f["u"][k] for k in range(3))


def valve(p, bone, along, side=0.0):
    """🎚️ A world point on the axis of a valve or piston, optionally moved along the row of the valves."""
    f = p.s.bones[bone]["frame"]
    return tuple(f["o"][k] + along * f["u"][k] + side * f["w"][k] for k in range(3))


def flow(points, steps=2):
    """🌊 Hand-placed points with `steps` points laid between each pair by a spline, so a bow is round instead of breaking at every mark."""
    at = lambda i: points[max(0, min(len(points) - 1, i))]
    out = []
    for i in range(len(points) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            out.append(tuple(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in range(len(b))))
    return out + [points[-1]]


def rolled(p, bone, points, across=None):
    """🧻 Loft sections across a path with one steady width direction (`across`, or the axis in which the path is flat), carried along the path."""
    unit = lambda a: (lambda l: tuple(c / l for c in a))(math.sqrt(sum(c * c for c in a)))
    cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    f = p.s.bones[bone]["frame"]
    spread = [max(q[a] for q in points) - min(q[a] for q in points) for a in range(3)]
    flat = min((2, 1, 0), key=lambda a: round(spread[a], 3))
    wide = across or tuple(float(a == flat) for a in range(3))
    steps, out = [unit(tuple(b[a] - q[a] for a in range(3))) for q, b in zip(points, points[1:])], []
    for i, q in enumerate(points):
        ahead = unit(tuple(a + b for a, b in zip(steps[max(i - 1, 0)], steps[min(i, len(steps) - 1)])))
        wide = unit(tuple(w - dot(wide, ahead) * a for w, a in zip(wide, ahead)))
        thick = cross(wide, ahead)
        turned = orient([[dot(f[a], thick), dot(f[a], wide), dot(f[a], ahead)] for a in "uvw"])
        out.append({"at": [board.n(c) for c in p.local(bone, q[:3])], "rx": max(board.n(q[3]), .0005), "ry": max(board.n(q[4] if len(q) > 4 else q[3]), .0005), "rotation": [board.r(c) for c in turned]})
    return out


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body", across=None):
    """🖌️ One brush line through world points (x, y, z, half thickness[, half width across]); `role` may name another role per view, the body of the model then stays a first wash."""
    material, swatch, tone = p.palette[ink]
    placed = rolled(p, bone, points, across)
    roles, base = (role, "body") if isinstance(role, dict) else ({}, role)
    for view in views:
        p.s._add(view, {"id": id, "bone": bone, "role": roles.get(view, base), "z": zof(z, view), "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": [dict(section) for section in placed]})
    if solid:
        form = soft(id, bone, material, swatch, [(*section["at"], section["rx"], section["ry"]) for section in placed], role=base, tone=tone, limb=False)
        for section, turned in zip(form["sections"], placed): section["rotation"] = turned["rotation"]
        p.add(form)


def pen(p, id, bone, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, "g", z, *[(*q, r) for q in points], role="detail", **more)


def shell(p, id, bone, ink, wall, thick, axis=(1, 0, 0), origin=(0, 0, 0), role="body"):
    """🔔 A hollow body of the model: a hand-drawn wall (distance along the axis, outer radius) of one thickness turned about an axis of its bone."""
    material, swatch, tone = p.palette[ink]
    profile = wall + [(a, r - thick) for a, r in reversed(wall)]
    p.add(lathe(id, bone, material, swatch, profile + [profile[0]], list(axis), origin, role=role, tone=tone))


def grounds(p, e, f, pl):
    """🌫️ The ultramarine stroke under the coil in both elevations and the puddle beside it in plan, bound to the floor."""
    p.s.ground(E_, "ground", ROOT, e)
    p.s.ground(F_, "ground", ROOT, f)
    p.s.ground(P_, "ground", ROOT, pl)


ZBELL, ZELBOW, ZCOLLAR, ZNECK = (2, 9, 9), (2.4, 1.5, 8), (2.6, 1.7, 8.5), (4.5, 1, 2.5)
ZMIDDLE, ZSMALL, ZLARGE = (4, 4, 3), (7, 3, 6), (8, 5, 2)
ZVALVE, ZSLIDE, ZBUTTON, ZLEAD, ZMAIN, ZMOUTH = (6, 2.5, 5), (6.2, 2.4, 4.5), (5.4, 2.6, 5.2), (5.2, 2.8, 7), (5.6, 5.5, 5.5), (5, 2.9, 7.5)


def s50(p):
    horn = [(-0.07, 0.101), (0.0, 0.105), (0.07, 0.116), (0.13, 0.134), (0.185, 0.162), (0.235, 0.198), (0.275, 0.24), (0.31, 0.283), (0.335, 0.314), (0.35, 0.331)]
    line(p, "bell", "bell", "brass", ZBELL, *[(*flare(p, a), r) for a, r in horn], solid=False)
    shell(p, "bell", "bell", "brass", horn, 0.005)
    line(p, "bell-rim-wear", "bell", "worn", up(ZBELL), (*flare(p, 0.302), 0.277), (*flare(p, 0.322), 0.302), (*flare(p, 0.343), 0.327), views=(E_, P_), solid=False, role="texture")
    shell(p, "bell-rim-wear", "bell", "worn", [(0.302, 0.277), (0.322, 0.302), (0.343, 0.327)], 0.004, role="texture")
    for name, ink in (("bell-mouth-paper", "light"), ("bell-mouth-paper-2", "light"), ("bell-mouth", "brass")):
        line(p, name, "bell", ink, up(ZBELL, .15), (*flare(p, 0.3445), 0.315), (*flare(p, 0.3475), 0.313), views=(E_, P_), solid=False, role="texture")
    strip = [(0.02, 0.113, 0.004, 0.02), (0.09, 0.128, 0.008, 0.034), (0.15, 0.149, 0.009, 0.046), (0.2, 0.177, 0.009, 0.055), (0.245, 0.213, 0.008, 0.052), (0.28, 0.251, 0.006, 0.036), (0.3, 0.275, 0.003, 0.016)]
    line(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), *[(*flare(p, a, r, 166), t, w) for a, r, t, w in strip], role="texture", across=round_bell(p, 166))
    line(p, "bell-light", "bell", "light", up(ZBELL, .3), (*flare(p, 0.07, 0.119, -58), 0.003, 0.007), (*flare(p, 0.14, 0.141, -60), 0.004, 0.012), (*flare(p, 0.2, 0.175, -61), 0.004, 0.013), (*flare(p, 0.25, 0.214, -60), 0.003, 0.008), role="texture", across=round_bell(p, -60))
    line(p, "mouth-shade", "bell", "brass2", up(ZBELL, .4), (*flare(p, 0.344, 0.072, 252), 0.232), (*flare(p, 0.347, 0.072, 252), 0.23), views=(F_,), solid=False, role="texture")
    line(p, "throat", "bell", "worn", up(ZBELL, .5), (*flare(p, 0.345, 0.006, 80), 0.108), (*flare(p, 0.348, 0.006, 80), 0.106), views=(F_,), solid=False, role="texture")
    line(p, "throat-core", "bell", "pit", up(ZBELL, .6), (*flare(p, 0.346, 0.03, 95), 0.047), (*flare(p, 0.349, 0.03, 95), 0.045), views=(F_,), solid=False, role="texture")
    shell(p, "throat", "bell", "worn", [(-0.06, 0.095), (0.0, 0.099), (0.07, 0.11), (0.115, 0.122)], 0.003, role="texture")
    line(p, "bell-spigot", "bell", "brass", ZELBOW, (*socket(p, -0.03), 0.078), (*socket(p, 0.0), 0.078), solid=False)
    shell(p, "bell-spigot", "bell", "brass", [(-0.03, 0.078), (0.0, 0.078)], 0.007, axis=(0, 1, 0), origin=p.local("bell", socket(p, 0.0)))
    line(p, "bell-elbow", "bell", "brass", up(ZELBOW, .05), (*socket(p, 0.0), 0.08), (-0.299, 0.342, 0.609, 0.083), (-0.29, 0.379, 0.673, 0.087), (-0.275, 0.402, 0.716, 0.09), (-0.247, 0.42, 0.754, 0.093), (-0.208, 0.432, 0.786, 0.095), (*flare(p, -0.065), 0.095))
    line(p, "elbow-shade", "bell", "brass2", up(ZELBOW, .15), (-0.262, 0.295, 0.592, 0.014), (-0.25, 0.329, 0.653, 0.03), (-0.235, 0.352, 0.696, 0.038), (-0.217, 0.362, 0.739, 0.04), (-0.193, 0.37, 0.776, 0.034), (-0.16, 0.377, 0.8, 0.016), role="texture")
    line(p, "collar", "neck", "nickel", ZCOLLAR, (*socket(p, 0.008), 0.088), (*socket(p, -0.014), 0.0885), (*socket(p, -0.036), 0.088), solid=False)
    shell(p, "collar", "neck", "nickel", [(-0.008, 0.088), (0.014, 0.0885), (0.036, 0.088)], 0.007)
    for name, at, to in (("collar-screw-1", (-0.323, 0.224, 0.567), (-0.328, 0.202, 0.579)), ("collar-screw-2", (-0.297, 0.363, 0.484), (-0.293, 0.385, 0.471))):
        line(p, name, "neck", "nickel2", up(ZCOLLAR), (*at, 0.005), (*to, 0.009), role="texture")

    line(p, "branch-middle", "body", "brass", ZMIDDLE, *flow(wound(p, (180, 0.112, 0.36, 0.034), (210, 0.107, 0.362, 0.037), (240, 0.1, 0.359, 0.04), (270, 0.092, 0.361, 0.044), (300, 0.084, 0.362, 0.047), (330, 0.075, 0.359, 0.051), (360, 0.066, 0.36, 0.054))))
    line(p, "middle-shade", "body", "brass2", up(ZMIDDLE), *flow(wound(p, (204, 0.088, 0.333, 0.008), (225, 0.083, 0.331, 0.02), (250, 0.077, 0.33, 0.025), (275, 0.07, 0.331, 0.026), (298, 0.063, 0.332, 0.021), (312, 0.06, 0.334, 0.008))), role="texture")
    line(p, "wear-shoulder", "body", "worn", up(ZMIDDLE, .2), *wound(p, (257, 0.096, 0.36, 0.0445), (270, 0.092, 0.361, 0.0462), (284, 0.088, 0.361, 0.0478)), role="texture")
    line(p, "neck", "body", "brass", ZNECK, *flow([(*turn(p, 540, 0.0), 0.074), (-0.358, 0.075, 0.055, 0.0745), (-0.356, 0.079, 0.12, 0.0755), (-0.351, 0.099, 0.185, 0.076), (-0.343, 0.139, 0.256, 0.077), (-0.327, 0.214, 0.386, 0.0785), (*socket(p, -0.03), 0.08)], 1))
    line(p, "neck-shade", "body", "brass2", up(ZNECK), (-0.322, 0.06, 0.03, 0.014), (-0.318, 0.056, 0.1, 0.034), (-0.315, 0.074, 0.18, 0.038), (-0.305, 0.117, 0.262, 0.036), (-0.29, 0.193, 0.392, 0.028), (-0.281, 0.238, 0.468, 0.012), role="texture")
    line(p, "ferrule-neck", "body", "nickel", up(ZNECK, .2), *wound(p, (536.5, 0.001, 0.36, 0.0772), (540, 0.0, 0.36, 0.0775), (543, 0.0, 0.36, 0.0772)), role="texture")

    line(p, "mouthpiece", "mouthpiece", "silver", ZMOUTH, (*valve(p, "mouthpiece", 0.0), 0.007), (*valve(p, "mouthpiece", 0.036), 0.008), (*valve(p, "mouthpiece", 0.052), 0.012), (*valve(p, "mouthpiece", 0.067), 0.021), (*valve(p, "mouthpiece", 0.085), 0.022))
    line(p, "leadpipe", "body", "brass2", ZLEAD, *flow([(0.207, 0.231, 0.253, 0.0095), (0.25, 0.214, 0.237, 0.0095), (0.264, 0.185, 0.216, 0.0095), (0.24, 0.157, 0.201, 0.0095), (0.176, 0.132, 0.192, 0.0095), (0.148, 0.102, 0.159, 0.0095), (0.156, 0.052, 0.08, 0.0095), (0.159, 0.05, 0.05, 0.0095), (0.16, 0.084, 0.026, 0.0095)], 1), role=NOLINE)
    line(p, "tuning-bits", "body", "nickel2", up(ZLEAD), (0.206, 0.232, 0.254, 0.0115), (0.228, 0.224, 0.246, 0.012), (0.249, 0.215, 0.238, 0.0115), role="texture")
    line(p, "main-slide", "body", "brass2", ZMAIN, *flow([(0.218, 0.16, -0.042, 0.0095), (0.24, 0.189, -0.058, 0.01), (0.27, 0.192, -0.059, 0.0105), (0.318, 0.166, -0.042, 0.011), (0.33, 0.155, -0.015, 0.0115), (0.328, 0.138, 0.125, 0.0125), (0.349, 0.124, 0.149, 0.013), (0.371, 0.116, 0.124, 0.0135), (*turn(p, 0, 0.138), 0.014)], 1), role=NOLINE)
    for n, (dip, back) in enumerate((((0.216, 0.02, -0.06), (0.2, 0.039, -0.006)), ((0.236, 0.062, -0.068), (0.223, 0.074, -0.025)), ((0.262, 0.083, -0.112), (0.246, 0.109, -0.044))), 1):
        top, heel = valve(p, f"valve-{n}", 0.012, 0.0), valve(p, f"valve-{n}", -0.035, 0.0)
        line(p, f"slide-{n}", "body", "nickel2", ZSLIDE, (top[0] + 0.014, top[1] + 0.012, top[2] + 0.006, 0.0095), (top[0] + 0.041, top[1] - 0.004, top[2] + 0.008, 0.0095), (*dip, 0.0095), (*back, 0.0095), (heel[0] + 0.012, heel[1] - 0.004, heel[2] + 0.014, 0.0095), role=NOLINE)
        line(p, f"casing-{n}", f"valve-{n}", "nickel", ZVALVE, (*valve(p, f"valve-{n}", -0.076), 0.009), (*valve(p, f"valve-{n}", -0.067), 0.018), (*valve(p, f"valve-{n}", -0.004 * n), 0.0185), (*valve(p, f"valve-{n}", 0.057), 0.018), (*valve(p, f"valve-{n}", 0.059), 0.021), (*valve(p, f"valve-{n}", 0.066), 0.0208))
        line(p, f"button-{n}", f"piston-{n}", "silver", ZBUTTON, (*valve(p, f"piston-{n}", -0.004), 0.0045), (*valve(p, f"piston-{n}", 0.025), 0.0045), (*valve(p, f"piston-{n}", 0.027), 0.012), (*valve(p, f"piston-{n}", 0.035), 0.0115))
    line(p, "valve-shade", "valve-3", "nickel2", up(ZVALVE), (*valve(p, "valve-3", -0.06, 0.012), 0.006), (*valve(p, "valve-3", -0.02, 0.013), 0.011), (*valve(p, "valve-3", 0.03, 0.012), 0.0115), (*valve(p, "valve-3", 0.055, 0.011), 0.006), role="texture")
    pen(p, "brace-upper", "body", up(ZMAIN), (0.197, 0.137, 0.031), (0.258, 0.11, 0.035), (0.318, 0.079, 0.037))
    pen(p, "brace-lower", "body", up(ZSLIDE), (0.207, 0.09, -0.045), (0.256, 0.081, -0.059), (0.304, 0.075, -0.071))

    line(p, "branch-small", "body", "brass", ZSMALL, *flow(wound(p, (0, 0.138, 0.36, 0.014), (30, 0.136, 0.361, 0.017), (60, 0.132, 0.359, 0.021), (90, 0.128, 0.362, 0.024), (120, 0.123, 0.36, 0.027), (150, 0.118, 0.359, 0.031), (180, 0.112, 0.36, 0.034))))
    line(p, "ferrule-small", "body", "nickel", up(ZSMALL), *wound(p, (177, 0.1125, 0.36, 0.0365), (180, 0.112, 0.36, 0.037), (183.5, 0.1115, 0.36, 0.0372)), role="texture")
    line(p, "small-shade", "body", "brass2", up(ZSMALL, .05), *flow(wound(p, (62, 0.121, 0.374, 0.005), (85, 0.116, 0.377, 0.012), (112, 0.111, 0.377, 0.014), (140, 0.106, 0.376, 0.013), (160, 0.103, 0.373, 0.006))), role="texture")
    line(p, "branch-large", "body", "brass", ZLARGE, *flow(wound(p, (360, 0.066, 0.36, 0.054), (390, 0.057, 0.361, 0.0575), (420, 0.046, 0.359, 0.061), (450, 0.035, 0.36, 0.064), (480, 0.023, 0.362, 0.0675), (510, 0.011, 0.36, 0.071), (540, 0.0, 0.36, 0.074))))
    line(p, "ferrule-middle", "body", "nickel", up(ZLARGE), *wound(p, (357, 0.067, 0.36, 0.0568), (360, 0.066, 0.36, 0.0572), (363, 0.065, 0.36, 0.0575)), role="texture")
    line(p, "large-shade", "body", "brass2", up(ZLARGE, .05), *flow(wound(p, (388, 0.03, 0.392, 0.012), (402, 0.024, 0.393, 0.028), (420, 0.016, 0.391, 0.034), (438, 0.01, 0.392, 0.035), (455, 0.004, 0.39, 0.03), (468, 0.0, 0.388, 0.012))), role="texture")
    line(p, "large-light", "body", "light", up(ZLARGE, .1), *flow(wound(p, (464, 0.094, 0.344, 0.004), (482, 0.089, 0.342, 0.007), (502, 0.084, 0.343, 0.0075), (522, 0.078, 0.345, 0.004))), role="texture")
    line(p, "wear-hand", "body", "worn", up(ZLARGE, .15), *wound(p, (365, 0.0645, 0.36, 0.0565), (374, 0.062, 0.361, 0.0578), (384, 0.059, 0.361, 0.0588)), role="texture")
    line(p, "patch", "body", "patch", up(ZLARGE, .2), *wound(p, (473, 0.0255, 0.361, 0.0698), (480, 0.023, 0.362, 0.0706), (488, 0.02, 0.362, 0.0714)), role="detail")
    pen(p, "patch-seam", "body", up(ZLARGE, .3), *wound(p, (474, 0.06, 0.416), (481, 0.066, 0.411), (487, 0.058, 0.418)))
    pen(p, "dent", "body", up(ZLARGE, .3), *wound(p, (397, 0.082, 0.409), (402, 0.091, 0.404), (408, 0.092, 0.401), (414, 0.081, 0.405)))
    line(p, "dent-pit", "body", "pit", up(ZLARGE, .25), *wound(p, (400, 0.066, 0.411, 0.006), (406, 0.062, 0.412, 0.0125), (412, 0.058, 0.411, 0.006)), role="texture")
    grounds(p, [(-0.5, 0.0), (-0.12, 0.011), (0.46, 0.0), (0.57, -0.02), (0.1, -0.03), (-0.44, -0.021)],
            [(-0.5, 0.0), (0.2, 0.012), (1.12, 0.0), (1.26, -0.02), (0.4, -0.03), (-0.42, -0.022)],
            [(0.08, -0.47), (0.36, -0.5), (0.5, -0.36), (0.52, -0.08), (0.47, -0.3), (0.3, -0.45)])


def s100(p):
    horn = [(-0.07, 0.1), (0.0, 0.105), (0.09, 0.121), (0.17, 0.153), (0.235, 0.199), (0.29, 0.258), (0.33, 0.307), (0.35, 0.332)]
    line(p, "bell", "bell", "brass", ZBELL, *[(*flare(p, a), r) for a, r in horn], solid=False)
    shell(p, "bell", "bell", "brass", horn, 0.007)
    line(p, "bell-rim-wear", "bell", "worn", up(ZBELL), (*flare(p, 0.296, 0.0), 0.271), (*flare(p, 0.342, 0.0), 0.328), views=(E_, P_), solid=False, role="texture")
    shell(p, "bell-rim-wear", "bell", "worn", [(0.296, 0.271), (0.342, 0.328)], 0.006, role="texture")
    for name, ink in (("bell-mouth-paper", "light"), ("bell-mouth-paper-2", "light"), ("bell-mouth", "brass")):
        line(p, name, "bell", ink, up(ZBELL, .15), (*flare(p, 0.344), 0.308), (*flare(p, 0.348), 0.306), views=(E_, P_), solid=False, role="texture")
    line(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), *[(*flare(p, a, r, 170), t, w) for a, r, t, w in ((0.03, 0.118, 0.006, 0.024), (0.12, 0.142, 0.012, 0.045), (0.2, 0.182, 0.013, 0.06), (0.26, 0.231, 0.011, 0.05), (0.295, 0.27, 0.005, 0.02))], role="texture", across=round_bell(p, 170))
    line(p, "bell-light", "bell", "light", up(ZBELL, .3), (*flare(p, 0.1, 0.13, -60), 0.004, 0.012), (*flare(p, 0.18, 0.165, -61), 0.005, 0.026), (*flare(p, 0.24, 0.21, -60), 0.004, 0.014), role="texture", across=round_bell(p, -60))
    line(p, "throat", "bell", "worn", up(ZBELL, .5), (*flare(p, 0.345, 0.012, 85), 0.112), (*flare(p, 0.349, 0.012, 85), 0.11), views=(F_,), solid=False, role="texture")
    shell(p, "throat", "bell", "worn", [(-0.055, 0.092), (0.03, 0.1), (0.11, 0.118)], 0.004, role="texture")
    line(p, "bell-spigot", "bell", "brass", ZELBOW, (*socket(p, -0.03), 0.08), (*socket(p, 0.002), 0.08), solid=False)
    shell(p, "bell-spigot", "bell", "brass", [(-0.03, 0.08), (0.002, 0.08)], 0.009, axis=(0, 1, 0), origin=p.local("bell", socket(p, 0.0)))
    line(p, "bell-elbow", "bell", "brass", up(ZELBOW, .05), (*socket(p, 0.0), 0.08), (-0.293, 0.368, 0.652, 0.086), (-0.273, 0.404, 0.72, 0.09), (-0.236, 0.424, 0.764, 0.093), (-0.196, 0.433, 0.794, 0.095), (*flare(p, -0.062), 0.093))
    line(p, "elbow-shade", "bell", "brass2", up(ZELBOW, .15), (-0.258, 0.31, 0.62, 0.02), (-0.24, 0.346, 0.69, 0.042), (-0.212, 0.364, 0.746, 0.044), (-0.17, 0.374, 0.795, 0.02), role="texture")

    line(p, "neck", "body", "brass", ZNECK, *flow([(*turn(p, 540, 0.0), 0.074), (-0.357, 0.077, 0.09, 0.075), (-0.352, 0.096, 0.18, 0.076), (-0.342, 0.142, 0.262, 0.0775), (*socket(p, -0.03), 0.08)], 1))
    line(p, "neck-shade", "body", "brass2", up(ZNECK), (-0.318, 0.058, 0.06, 0.02), (-0.312, 0.07, 0.17, 0.042), (-0.3, 0.13, 0.285, 0.04), (-0.283, 0.22, 0.44, 0.018), role="texture")
    line(p, "branch-large", "body", "brass", ZLARGE, *flow(wound(p, (180, 0.113, 0.36, 0.034), (225, 0.103, 0.362, 0.039), (270, 0.092, 0.359, 0.044), (315, 0.08, 0.361, 0.049), (360, 0.066, 0.36, 0.054), (405, 0.052, 0.362, 0.059), (450, 0.035, 0.359, 0.064), (495, 0.017, 0.361, 0.069), (540, 0.0, 0.36, 0.074)), 3))
    line(p, "large-shade", "body", "brass2", up(ZLARGE, .05), *flow(wound(p, (385, 0.026, 0.396, 0.016), (410, 0.016, 0.397, 0.04), (438, 0.006, 0.395, 0.042), (462, -0.002, 0.392, 0.018)), 2), role="texture")
    line(p, "inner-shade", "body", "brass2", up(ZLARGE, .06), *flow(wound(p, (212, 0.084, 0.33, 0.012), (245, 0.076, 0.327, 0.03), (280, 0.068, 0.328, 0.031), (305, 0.062, 0.331, 0.012)), 2), role="texture")
    line(p, "wear-hand", "body", "worn", up(ZLARGE, .15), *wound(p, (364, 0.065, 0.36, 0.057), (376, 0.061, 0.361, 0.0585), (388, 0.057, 0.361, 0.06)), role="texture")
    line(p, "patch", "body", "patch", up(ZLARGE, .2), *wound(p, (470, 0.027, 0.36, 0.07), (480, 0.023, 0.361, 0.071), (490, 0.019, 0.361, 0.072)), role="texture")
    line(p, "dent-pit", "body", "pit", up(ZLARGE, .25), *wound(p, (398, 0.066, 0.408, 0.008), (406, 0.062, 0.41, 0.018), (414, 0.058, 0.408, 0.008)), role="texture")
    pen(p, "dent", "body", up(ZLARGE, .3), *wound(p, (394, 0.088, 0.404), (404, 0.099, 0.396), (416, 0.086, 0.401)), r=.005)
    line(p, "branch-small", "body", "brass", ZSMALL, *flow(wound(p, (0, 0.138, 0.36, 0.016), (45, 0.134, 0.362, 0.019), (90, 0.128, 0.359, 0.024), (135, 0.121, 0.361, 0.029), (180, 0.113, 0.36, 0.034)), 3))

    line(p, "mouthpiece", "mouthpiece", "silver", ZMOUTH, (*valve(p, "mouthpiece", 0.0), 0.015), (*valve(p, "mouthpiece", 0.05), 0.016), (*valve(p, "mouthpiece", 0.07), 0.023), (*valve(p, "mouthpiece", 0.085), 0.023))
    line(p, "leadpipe", "body", "brass2", ZLEAD, *flow([(0.207, 0.231, 0.253, 0.015), (0.262, 0.19, 0.22, 0.015), (0.2, 0.14, 0.195, 0.015), (0.149, 0.1, 0.156, 0.015), (0.157, 0.05, 0.066, 0.015), (0.16, 0.084, 0.026, 0.015)], 2), role=NOLINE)
    line(p, "main-slide", "body", "brass2", ZMAIN, *flow([(0.218, 0.16, -0.042, 0.015), (0.256, 0.193, -0.06, 0.015), (0.322, 0.16, -0.02, 0.015), (0.316, 0.14, 0.085, 0.015), (0.328, 0.128, 0.158, 0.015), (0.366, 0.122, 0.166, 0.015), (0.381, 0.124, 0.09, 0.015), (*turn(p, 0, 0.138), 0.016)], 2), role=NOLINE)
    for n, dip in enumerate(((0.214, 0.026, -0.052), (0.233, 0.068, -0.06), (0.259, 0.09, -0.1)), 1):
        top = valve(p, f"valve-{n}", 0.01)
        line(p, f"slide-{n}", "body", "nickel2", ZSLIDE, (top[0] + 0.03, top[1] + 0.002, top[2] + 0.008, 0.015), (top[0] + 0.042, top[1] - 0.03, top[2] - 0.02, 0.016), (*dip, 0.015), role=NOLINE)
        line(p, f"casing-{n}", f"valve-{n}", "nickel", ZVALVE, (*valve(p, f"valve-{n}", -0.074), 0.014), (*valve(p, f"valve-{n}", -0.03 + 0.004 * n), 0.0195), (*valve(p, f"valve-{n}", 0.066), 0.02))
        line(p, f"piston-{n}", f"piston-{n}", "silver2", ZBUTTON, (*valve(p, f"piston-{n}", -0.004), 0.012), (*valve(p, f"piston-{n}", 0.016), 0.014), (*valve(p, f"piston-{n}", 0.035), 0.015), role=NOLINE)
    pen(p, "brace", "body", up(ZMAIN), (0.2, 0.135, 0.032), (0.26, 0.108, 0.036), (0.316, 0.08, 0.038), r=.005)
    grounds(p, [(-0.52, 0.0), (0.0, 0.016), (0.48, 0.0), (0.6, -0.03), (0.05, -0.05), (-0.45, -0.035)],
            [(-0.5, 0.0), (0.3, 0.016), (1.14, 0.0), (1.28, -0.03), (0.4, -0.05), (-0.43, -0.036)],
            [(0.1, -0.48), (0.38, -0.52), (0.53, -0.36), (0.55, -0.06), (0.48, -0.3), (0.3, -0.46)])


def s200(p):
    horn = [(-0.06, 0.102), (0.02, 0.108), (0.14, 0.14), (0.24, 0.205), (0.31, 0.285), (0.352, 0.334)]
    line(p, "bell", "bell", "brass", ZBELL, *[(*flare(p, a), r) for a, r in horn], solid=False)
    shell(p, "bell", "bell", "brass", horn, 0.01)
    line(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), *[(*flare(p, a, r, 172), t, w) for a, r, t, w in ((0.05, 0.126, 0.01, 0.04), (0.16, 0.164, 0.02, 0.075), (0.25, 0.228, 0.018, 0.07), (0.3, 0.282, 0.008, 0.03))], role="texture", across=round_bell(p, 172))
    line(p, "throat", "bell", "worn", up(ZBELL, .5), (*flare(p, 0.346, 0.015, 90), 0.118), (*flare(p, 0.351, 0.015, 90), 0.115), views=(F_,), solid=False, role="texture")
    shell(p, "throat", "bell", "worn", [(-0.05, 0.088), (0.1, 0.116)], 0.006, role="texture")
    line(p, "bell-spigot", "bell", "brass", ZELBOW, (*socket(p, -0.03), 0.081), (*socket(p, 0.004), 0.081), solid=False, role=NOLINE)
    shell(p, "bell-spigot", "bell", "brass", [(-0.03, 0.081), (0.004, 0.081)], 0.012, axis=(0, 1, 0), origin=p.local("bell", socket(p, 0.0)))
    line(p, "bell-elbow", "bell", "brass", up(ZELBOW, .05), (*socket(p, 0.0), 0.081), (-0.291, 0.374, 0.664, 0.087), (-0.262, 0.412, 0.735, 0.092), (-0.213, 0.431, 0.783, 0.095), (*flare(p, -0.05), 0.092))
    line(p, "neck", "body", "brass", ZNECK, *flow([(*turn(p, 540, 0.0), 0.075), (-0.356, 0.08, 0.12, 0.076), (-0.345, 0.13, 0.24, 0.078), (*socket(p, -0.03), 0.081)], 1))
    line(p, "neck-shade", "body", "brass2", up(ZNECK), (-0.312, 0.07, 0.1, 0.024), (-0.3, 0.125, 0.27, 0.05), (-0.275, 0.25, 0.49, 0.046), (-0.238, 0.345, 0.69, 0.05), (-0.19, 0.372, 0.78, 0.022), role="texture")
    line(p, "branch-large", "body", "brass", ZLARGE, *flow(wound(p, (180, 0.114, 0.36, 0.035), (240, 0.1, 0.362, 0.041), (300, 0.084, 0.359, 0.048), (360, 0.067, 0.361, 0.054), (420, 0.047, 0.36, 0.061), (480, 0.024, 0.361, 0.068), (540, 0.0, 0.36, 0.075)), 3))
    line(p, "coil-shade", "body", "brass2", up(ZLARGE, .05), *flow(wound(p, (378, 0.03, 0.398, 0.018), (410, 0.014, 0.398, 0.046), (445, 0.0, 0.394, 0.046), (470, -0.006, 0.39, 0.02)), 2), role="texture")
    line(p, "wear-hand", "body", "worn", up(ZLARGE, .15), *wound(p, (352, 0.071, 0.36, 0.054), (366, 0.066, 0.361, 0.058), (382, 0.06, 0.361, 0.0615)), role="texture")
    line(p, "branch-small", "body", "brass", ZSMALL, *flow(wound(p, (0, 0.14, 0.36, 0.03), (60, 0.134, 0.362, 0.03), (120, 0.125, 0.359, 0.031), (180, 0.114, 0.36, 0.034)), 3), role=NOLINE)
    line(p, "valve-block", "valve-2", "nickel2", ZVALVE, (*valve(p, "valve-2", -0.078), 0.03, 0.062), (*valve(p, "valve-2", -0.01), 0.032, 0.068), (*valve(p, "valve-2", 0.064), 0.03, 0.064), role=NOLINE, across=tuple(p.s.bones["valve-2"]["frame"]["w"]))
    line(p, "button-bar", "piston-2", "silver", ZBUTTON, (*valve(p, "piston-2", -0.004), 0.03, 0.058), (*valve(p, "piston-2", 0.036), 0.03, 0.062), role=NOLINE, across=tuple(p.s.bones["piston-2"]["frame"]["w"]))
    line(p, "leadpipe", "body", "brass2", ZLEAD, *flow([(0.207, 0.231, 0.253, 0.03), (0.236, 0.172, 0.204, 0.03), (0.178, 0.112, 0.142, 0.03), (0.158, 0.07, 0.07, 0.03)], 2), role=NOLINE)
    line(p, "main-slide", "body", "brass2", ZMAIN, *flow([(0.225, 0.165, -0.045, 0.03), (0.298, 0.168, -0.03, 0.03), (0.346, 0.136, 0.09, 0.03)], 2), role=NOLINE)
    line(p, "mouthpiece", "mouthpiece", "silver2", ZMOUTH, (*valve(p, "mouthpiece", 0.0), 0.03), (*valve(p, "mouthpiece", 0.045), 0.031), (*valve(p, "mouthpiece", 0.085), 0.03), role=NOLINE)
    grounds(p, [(-0.54, 0.0), (0.0, 0.03), (0.5, 0.0), (0.64, -0.06), (0.05, -0.1), (-0.46, -0.07)],
            [(-0.52, 0.0), (0.3, 0.03), (1.16, 0.0), (1.3, -0.06), (0.4, -0.1), (-0.44, -0.07)],
            [(0.12, -0.5), (0.4, -0.55), (0.57, -0.36), (0.6, -0.04), (0.5, -0.3), (0.32, -0.47)])


def s500(p):
    horn = [(-0.05, 0.104), (0.08, 0.124), (0.22, 0.196), (0.31, 0.29), (0.352, 0.334)]
    line(p, "bell", "bell", "brass", ZBELL, *[(*flare(p, a), r) for a, r in horn], solid=False, role={E_: "texture", P_: "texture"})
    shell(p, "bell", "bell", "brass", horn, 0.02)
    line(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), *[(*flare(p, a, r, 175), t, w) for a, r, t, w in ((0.06, 0.135, 0.02, 0.05), (0.19, 0.2, 0.04, 0.1), (0.29, 0.29, 0.02, 0.05))], role="texture", across=round_bell(p, 175))
    line(p, "throat", "bell", "worn", up(ZBELL, .5), (*flare(p, 0.345, 0.02, 95), 0.13), (*flare(p, 0.352, 0.02, 95), 0.126), views=(F_,), solid=False, role="texture")
    line(p, "bell-elbow", "bell", "brass", ZELBOW, (*socket(p, -0.03), 0.082), (-0.29, 0.376, 0.668, 0.088), (-0.252, 0.418, 0.748, 0.094), (*flare(p, -0.04), 0.092), role=NOLINE)
    line(p, "neck", "body", "brass", ZNECK, (-0.353, 0.096, 0.16, 0.078), (-0.344, 0.134, 0.248, 0.08), (*socket(p, -0.03), 0.082), role=NOLINE)
    line(p, "coil", "body", "brass", ZLARGE, *flow(wound(p, (150, 0.046, 0.32, 0.09, 0.075), (180, 0.052, 0.32, 0.11, 0.12), (240, 0.082, 0.321, 0.11, 0.096), (300, 0.099, 0.32, 0.111, 0.073), (360, 0.091, 0.319, 0.111, 0.082), (420, 0.062, 0.32, 0.11, 0.084), (480, 0.04, 0.321, 0.11, 0.09), (540, 0.052, 0.32, 0.11, 0.12), (570, 0.067, 0.32, 0.09, 0.08)), 3), role={F_: "texture"})
    line(p, "coil-shade", "body", "brass2", up(ZLARGE, .05), *flow(wound(p, (196, 0.05, 0.41, 0.012, 0.02), (232, 0.066, 0.412, 0.03, 0.052), (290, 0.092, 0.412, 0.03, 0.05), (340, 0.088, 0.412, 0.032, 0.055), (390, 0.07, 0.412, 0.032, 0.058), (440, 0.03, 0.412, 0.03, 0.055), (472, 0.02, 0.41, 0.012, 0.02)), 2), role="texture")
    line(p, "valve-mass", "valve-2", "nickel2", ZVALVE, (*valve(p, "valve-2", -0.085), 0.045, 0.06), (*valve(p, "valve-2", 0.0), 0.075, 0.08), (*valve(p, "valve-2", 0.095), 0.05, 0.065), role=NOLINE, across=tuple(p.s.bones["valve-2"]["frame"]["w"]))
    grounds(p, [(-0.5, 0.0), (0.0, 0.05), (0.52, 0.0), (0.4, -0.2), (-0.4, -0.16)],
            [(-0.5, 0.0), (0.3, 0.05), (1.2, 0.0), (1.0, -0.2), (-0.4, -0.16)],
            [(0.14, -0.56), (0.48, -0.6), (0.66, -0.3), (0.56, -0.08), (0.5, -0.4)])


SHEETS = [
    (50, s50,
     [("The round coil as three pale ochre washes that grow from the thin turn to the thick one, the fat neck leaving it at the back, the bell as an elbow and a wide funnel; each with a full ochre touch low on the shadow side and bare paper on top, the nickel valve cluster in neutral tint inside the ring.",
       "Die runde Windung als drei helle Ockerlavierungen, die vom dünnen zum dicken Rohr anwachsen, der dicke Hals, der hinten abgeht, der Schallbecher als Bogen und weiter Trichter; je mit vollem Ockertupfer unten auf der Schattenseite und blankem Papier oben, die Nickelmaschine in Neutraltinte im Ring."),
      ("Coil 0.72 m between tube centres, tube 28 to 148 mm, bell 0.66 m; leadpipe, main slide and valve slides are single brush lines 19 to 28 mm wide without a pencil line, pencil 5 mm.",
       "Windung 0,72 m zwischen den Rohrachsen, Rohr 28 bis 148 mm, Schallbecher 0,66 m; Mundrohr, Hauptstimmzug und Ventilzüge sind einzelne Pinsellinien von 19 bis 28 mm ohne Bleistift, Bleistift 5 mm."),
      ("Each valve is one casing with its caps, each piston one stem with its button, both tuning bits one grey touch, each hairpin slide one line; the dent is an open pencil arc over a sepia drop, the patch a pale sienna sleeve with a pencil seam.",
       "Jedes Ventil ist ein Gehäuse mit seinen Deckeln, jeder Kolben ein Stift mit Knopf, beide Stimmstücke ein grauer Tupfer, jeder Zugbogen eine Linie; die Delle ist ein offener Bleistiftbogen über einem Sepiatropfen, der Flicken eine helle Sienamanschette mit Bleistiftnaht."),
      ("Knuckles between the valves, the rim bead, the gleam lines of the realistic drawing; the worn rim band is not painted from ahead, where it lies behind the mouth.",
       "Verbindungsstutzen zwischen den Ventilen, Randwulst, die Glanzlinien der realistischen Zeichnung; das abgeriebene Randband ist von vorn nicht gemalt, wo es hinter der Mündung liegt.")],
     [("Soft tubes through hand-placed marks for the three branches, neck and elbow; the bell is a hollow shell of 5 mm wall turned about its axis, open into the throat, the collar a hollow nickel ring and the spigot of the bell a hollow stub, so both are open when the bell is drawn off.",
       "Weiche Rohre durch von Hand gesetzte Marken für die drei Zweige, Hals und Bogen; der Schallbecher ist eine hohle Schale mit 5 mm Wand um seine Achse, offen in die Kehle, die Zwinge ein hohler Nickelring und der Zapfen des Bechers ein hohler Stutzen, beide offen, wenn der Becher abgezogen ist."),
      ("As the 1:50 drawing; the ochre touches stand 8 to 18 mm proud of the tubes, the strip on the flare 14 mm, the paper lights 4 mm.",
       "Wie die Zeichnung 1:50; die Ockertupfer stehen 8 bis 18 mm vor den Rohren, der Streifen auf dem Trichter 14 mm, die Papierlichter 4 mm."),
      ("The tarnish of the throat is a thin sienna shell inside the wall, the rim wear a sienna shell outside it; the bore of the tubes is not modelled beyond the socket and the spigot.",
       "Der Anlauf der Kehle ist eine dünne Sienaschale innen an der Wand, der Randabrieb eine Sienaschale aussen; die Bohrung der Rohre ist über Zwinge und Zapfen hinaus nicht modelliert."),
      ("Ground wash (paint on the paper); the ochre shade inside the mouth and the sepia core of the throat are paint of the front view only.",
       "Bodenlavierung (Farbe auf dem Papier); der Ockerschatten in der Mündung und der Sepiakern der Kehle sind nur Farbe der Vorderansicht.")]),
    (100, s100,
     [("Two washes for the coil (the thin half turn and the full thick turn), neck, elbow and funnel in pale ochre, one full ochre touch per major form, the valves as three grey casings with dark pistons.",
       "Zwei Lavierungen für die Windung (die dünne halbe und die ganze dicke Windung), Hals, Bogen und Trichter in hellem Ocker, ein voller Ockertupfer je Hauptform, die Ventile als drei graue Gehäuse mit dunklen Kolben."),
      ("Leadpipe, main slide, valve slides and pistons painted 30 mm wide (0.3 mm on paper) without a line; pencil 10 mm.",
       "Mundrohr, Hauptstimmzug, Ventilzüge und Kolben 30 mm breit gemalt (0,3 mm auf dem Papier) ohne Linie; Bleistift 10 mm."),
      ("Middle and large branch are one wash; stem and button of a piston are one dark touch, each slide one hanging stroke; the collar merges into neck and elbow, the patch is a sienna band without a seam.",
       "Mittlerer und grosser Zweig sind eine Lavierung; Stift und Knopf eines Kolbens sind ein dunkler Tupfer, jeder Zug ein hängender Strich; die Zwinge geht in Hals und Bogen auf, der Flicken ist ein Sienaband ohne Naht."),
      ("Ferrules, collar screws, tuning bits, lower brace, the shoulder wear, the lights on the tubes, the shade inside the mouth.",
       "Zwingen, Flügelschrauben, Stimmstücke, untere Stütze, der Schulterabrieb, die Lichter auf den Rohren, der Schatten in der Mündung.")],
     [("Fewer marks than at 1:50: one tube for the thick turn, one for the thin, neck, elbow, a hollow bell shell of 7 mm wall and a hollow spigot stub; casings and pistons each one body on its own bone.",
       "Weniger Marken als bei 1:50: ein Rohr für die dicke Windung, eines für die dünne, Hals, Bogen, eine hohle Becherschale mit 7 mm Wand und ein hohler Zapfenstutzen; Gehäuse und Kolben je ein Körper auf eigenem Knochen."),
      ("As the 1:100 drawing; touches 10 to 22 mm proud.", "Wie die Zeichnung 1:100; Tupfer 10 bis 22 mm vorstehend."),
      ("The dent is a sepia drop under one pencil capsule; throat tarnish and rim wear are thin sienna shells.", "Die Delle ist ein Sepiatropfen unter einer Bleistiftkapsel; Kehlenanlauf und Randabrieb sind dünne Sienaschalen."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the thick ring, the neck, the elbow, the funnel; the thin turn, leadpipe and main slide are ochre brush lines, the valves one dark block with a pale bar of buttons; one loose ochre touch along the lower front bow and one sienna band under the hand.",
       "Eine Lavierung je Masse: der dicke Ring, der Hals, der Bogen, der Trichter; die dünne Windung, Mundrohr und Hauptstimmzug sind Ockerpinsellinien, die Ventile ein dunkler Block mit hellem Knopfbalken; ein lockerer Ockertupfer am unteren vorderen Bogen und ein Sienaband unter der Hand."),
      ("Thin turn, leadpipe, main slide, mouthpiece and button bar painted 60 mm wide (0.3 mm on paper).", "Dünne Windung, Mundrohr, Hauptstimmzug, Mundstück und Knopfbalken 60 mm breit gemalt (0,3 mm auf dem Papier)."),
      ("Three casings and their slides are one block, three pistons one bar on the middle piston; the spigot merges into the elbow.", "Drei Gehäuse und ihre Züge sind ein Block, drei Kolben ein Balken auf dem mittleren Kolben; der Zapfen geht im Bogen auf."),
      ("Patch, dent, rim wear, braces, every pencil detail and every paper light; of the traces only the sienna hand band and the throat.", "Flicken, Delle, Randabrieb, Stützen, jedes Bleistiftdetail und jedes Papierlicht; von den Spuren nur das Sienaband der Hand und die Kehle.")],
     [("Ring, thin turn, neck and elbow as soft tubes, a hollow bell shell of 10 mm wall with a hollow spigot stub, valve block and button bar on their own bones, leadpipe, main slide, mouthpiece.",
       "Ring, dünne Windung, Hals und Bogen als weiche Rohre, eine hohle Becherschale mit 10 mm Wand und hohlem Zapfenstutzen, Ventilblock und Knopfbalken auf eigenen Knochen, Mundrohr, Hauptstimmzug, Mundstück."),
      ("As the 1:200 drawing; touches 20 to 45 mm proud.", "Wie die Zeichnung 1:200; Tupfer 20 bis 45 mm vorstehend."),
      ("The shade of neck and elbow is one body riding on the body bone; the throat is a sienna shell inside the bell.", "Der Schatten von Hals und Bogen ist ein Körper auf dem Korpusknochen; die Kehle ist eine Sienaschale im Becher."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign: a fat pale ochre ring with a horn at its side, a 6 seen from above, with one full ochre stroke round the lower outer flank of the ring, one on the funnel, a dark valve drop in the ring and the sienna throat from ahead, on a blue dash.",
       "Das Zeichen: ein dicker heller Ockerring mit einem Horn an der Seite, von oben eine 6, mit einem vollen Ockerstrich um die untere Aussenflanke des Rings, einem am Trichter, einem dunklen Ventiltropfen im Ring und der Sienakehle von vorn, auf blauem Strich."),
      ("The ring is one closed band 220 mm wide (0.44 mm on paper) and 150 to 240 mm high, so the wash stays open between the pencil lines, the valve drop 150 mm; only the ring carries the pencil from the side and from above, only the funnel from ahead.",
       "Der Ring ist ein geschlossenes Band von 220 mm Breite (0,44 mm auf dem Papier) und 150 bis 240 mm Höhe, damit die Lavierung zwischen den Bleistiftlinien offen bleibt, der Ventiltropfen 150 mm; nur der Ring trägt von der Seite und von oben den Bleistift, nur der Trichter von vorn."),
      ("Both turns are one closed ring, the neck starts where it leaves it; valves, pistons and slides are one drop on the middle valve.", "Beide Windungen sind ein geschlossener Ring, der Hals beginnt, wo er ihn verlässt; Ventile, Kolben und Züge sind ein Tropfen auf dem mittleren Ventil."),
      ("Leadpipe, mouthpiece, main slide, every trace of use but the throat, every pencil detail and paper light.", "Mundrohr, Mundstück, Hauptstimmzug, jede Gebrauchsspur ausser der Kehle, jedes Bleistiftdetail und Papierlicht.")],
     [("Seven bodies: fat closed ring with its ochre stroke, neck, elbow, a hollow bell shell of 20 mm wall with its ochre strip, valve drop.", "Sieben Körper: dicker geschlossener Ring mit Ockerstrich, Hals, Bogen, eine hohle Becherschale mit 20 mm Wand und Ockerstreifen, Ventiltropfen."),
      ("As the 1:500 drawing; touches 12 to 45 mm proud.", "Wie die Zeichnung 1:500; Tupfer 12 bis 45 mm vorstehend."),
      ("The bell stays open at the mouth; the elbow closes its throat.", "Der Becher bleibt an der Mündung offen; der Bogen schliesst seine Kehle."),
      ("Ground dash (paint on the paper); the throat disc is paint of the front view only.", "Bodenstrich (Farbe auf dem Papier); die Kehlenscheibe ist nur Farbe der Vorderansicht.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
