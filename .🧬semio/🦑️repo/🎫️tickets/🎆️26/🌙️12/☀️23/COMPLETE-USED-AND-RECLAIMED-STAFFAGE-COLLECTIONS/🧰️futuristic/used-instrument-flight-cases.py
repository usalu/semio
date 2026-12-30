"""🧳 Three road-worn flight cases stand stacked on castors: navy armour panels in a pale metal cage, a cyan seam glows at every lid joint, and one replaced wheel lights up at the rear.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from itertools import permutations, product
from math import atan2, cos, pi, sin, sqrt
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from bench_c import box, octa, r4
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

G = .0006
TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
PLY, ALU, ZINC, GRIP, PU, RUBBER, FOAM, TAPE, PAINT = "laminate-ply", "aluminium", "zinc-steel", "grip-pvc", "wheel-pu", "wheel-rubber", "pe-foam", "tape", "stencil-paint"

s = Plant("used-instrument-flight-cases", PLY, ALU, "🪑️objects")
fine, middle, coarse, tiny = s.sheets


def side(sheet, bone, sid, tone, mat, w0, w1, points):
    """🛡️ A plate of the side view, pushed across from `w0` to `w1`."""
    sheet.plate(bone, sid, TONES[tone], points, w0, w1, role="body", mat=mat)


def flat(sheet, bone, sid, tone, mat, v0, v1, points):
    """🥞 A plate of the plan, pushed upright from `v0` to `v1`."""
    sheet.slab(bone, sid, TONES[tone], points, v0, v1, role="body", mat=mat)


def end(sheet, bone, sid, tone, mat, u0, u1, points):
    """🚪 A plate of the front view (up, left), pushed ahead from `u0` to `u1`."""
    sheet.bar(bone, sid, TONES[tone], points, u0, u1, role="body", mat=mat)


def rim(outer, inner):
    """🖼️ A frame between two chamfered rectangles `x0 y0 x1 y1 corner`, slit by a hair at the middle of its left side."""
    middle = (outer[1] + outer[3]) / 2
    return [(outer[0], middle - G), *box(*outer), (outer[0], middle + G), (inner[0], middle + G), *reversed(box(*inner)), (inner[0], middle - G)]


def well(sheet, bone, sid, tone, mat, v0, v1, outer, inner):
    """🕳️ An upright wall between two chamfered rectangles `x0 z0 x1 z1 corner`: open in the body and in the plan, its outer face in the other views."""
    mantle, hollow = ([[r4(a), r4(b)] for a, b in box(*shape)] for shape in (outer, inner))
    sheet._solid(bone, sid, TONES[tone], mat, "body", {"kind": "extrude", "plane": "zx", "profile": [[b, a] for a, b in mantle], "holes": [[[b, a] for a, b in hollow][::-1]], "from": v0, "to": v1})
    order = sheet._order(bone, [[a, v, b] for a, b in mantle for v in (v0, v1)], 0)
    ahead = sheet.fig.frames[bone]["o"][0]
    trace = lambda points: "M " + " L ".join(f"{r4(a + ahead)} {b}" for a, b in points) + " Z"
    sheet._shape(bone, sid, TONES[tone], "body", order, {"kind": "path", "d": f"{trace(mantle)} {trace(hollow[::-1])}"}, "p")
    sheet._shape(bone, sid, TONES[tone], "body", order, {"kind": "poly", "points": mantle, "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, "ef")


def disc(radius, sides=16):
    """🛞 A faceted wheel that stands on a flat."""
    return [(radius / cos(pi / sides) * cos((k + .5) * 2 * pi / sides), radius / cos(pi / sides) * sin((k + .5) * 2 * pi / sides)) for k in range(sides)]


def bow(x, y, reach, high, waist):
    """🦋 A butterfly wing: two flared ends on a narrow waist."""
    return [(x - reach, y - high), (x - reach * .55, y - high), (x, y - waist), (x + reach * .55, y - high), (x + reach, y - high), (x + reach, y + high), (x + reach * .55, y + high), (x, y + waist), (x - reach * .55, y + high), (x - reach, y + high)]


def gash(wide, *path):
    """🗡️ A scratch as a shard along a bent path: full width at its bends, a third of it at its blunt ends."""
    edges = ([], [])
    for k, (x, y) in enumerate(path):
        (ax, ay), (bx, by) = path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
        half = wide / (2 if 0 < k < len(path) - 1 else 6) / sqrt((bx - ax) ** 2 + (by - ay) ** 2)
        edges[0].append((x + (by - ay) * half, y - (bx - ax) * half))
        edges[1].append((x - (by - ay) * half, y + (bx - ax) * half))
    return edges[0] + edges[1][::-1]


def arrow(x, y):
    """⬆️ A stencilled arrow that points up from its foot: a shaft of 22 mm under a blunt faceted head, 160 mm high."""
    return [(x - .011, y), (x + .011, y), (x + .011, y + .088), (x + .032, y + .088), (x + .032, y + .104), (x + .006, y + .16), (x - .006, y + .16), (x - .032, y + .104), (x - .032, y + .088), (x - .011, y + .088)]


def bead(sheet, bone, sid, x, y, z, radius):
    """💠 A ball corner cut to a gem with an octagon as its outline in every view."""
    short = radius / (1 + sqrt(2))
    corners = sorted({tuple(sign * size for sign, size in zip(signs, sizes)) for sizes in permutations((short, short, radius)) for signs in product((-1, 1), repeat=3)})
    triangles = []
    for normal in (n for n in product((-1, 0, 1), repeat=3) if any(n)):
        reach = [sum(a * b for a, b in zip(normal, c)) for c in corners]
        face = [i for i, r in enumerate(reach) if r > max(reach) - 1e-9]
        across = [corners[face[1]][k] - corners[face[0]][k] for k in range(3)]
        up = [normal[(k + 1) % 3] * across[(k + 2) % 3] - normal[(k + 2) % 3] * across[(k + 1) % 3] for k in range(3)]
        heart = [sum(corners[i][k] for i in face) / len(face) for k in range(3)]
        length = lambda v: sqrt(sum(c * c for c in v))
        angle = lambda i: atan2(sum((corners[i][k] - heart[k]) * up[k] for k in range(3)) / length(up), sum((corners[i][k] - heart[k]) * across[k] for k in range(3)) / length(across))
        face.sort(key=angle)
        triangles += [[face[0], face[k], face[k + 1]] for k in range(1, len(face) - 1)]
    placed = [[x + a, y + b, z + c] for a, b, c in corners]
    sheet._solid(bone, sid, TONES["L"], ZINC, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in placed], "triangles": triangles})
    order = sheet._order(bone, placed, 0)
    for view, a, b, sweep, at in (("e", x, y, "w", z), ("f", y, z, "u", x), ("p", x, z, "v", y)):
        sheet._shape(bone, sid, TONES["L"], "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in octa(a, b, radius)], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(at - radius), "z1": r4(at + radius)}}, view)


def beads(sheet, bone, sid, xs, ys, zs, radius):
    """💠 The gems of a case at every crossing of the three places."""
    for (i, x), (j, y), (k, z) in product(enumerate(xs), enumerate(ys), enumerate(zs)):
        bead(sheet, bone, f"{sid}-{('low', 'high')[j] if len(ys) > 1 else 'high'}-{('rear', 'front')[i]}-{'rl'[k]}", x, y, z, radius)


T, B, C, LID = "trunk", "case-b", "case-c", "lid-c"

flat(fine, T, "a-cage", "O", ALU, .126, .7295, box(-.602, -.302, .602, .302, .018))
side(fine, T, "a-flank", "H", PLY, -.306, .306, box(-.56, .162, .56, .545, (.04, .095, .04, .04)))
side(fine, T, "a-flank-lid", "L", PLY, -.306, .306, box(-.56, .617, .56, .694, .022))
end(fine, T, "a-end", "H", PLY, -.606, .606, box(.162, -.26, .545, .26, .04))
end(fine, T, "a-end-lid", "L", PLY, -.606, .606, box(.617, -.26, .694, .26, .022))
flat(fine, T, "a-top", "H", PLY, .72, .731, box(-.56, -.26, .56, .26, .04))
flat(fine, T, "a-seam", "C", ALU, .568, .591, box(-.606, -.3065, .606, .3065, .02))
beads(fine, T, "a-ball", (-.585, .585), (.143, .713), (-.285, .285), .026)
for name, x in (("rear", -.33), ("front", .33)):
    side(fine, T, f"a-latch-{name}", "D", ZINC, -.311, -.3, box(x - .086, .501, x + .086, .628, .022))
    side(fine, T, f"a-wing-{name}", "C", ZINC, -.316, -.311, bow(x, .5645, .062, .042, .013))
for name, z in (("r", -.14), ("l", .14)):
    end(fine, T, f"a-handle-{name}", "D", ZINC, -.611, .611, box(.3455, z - .075, .4505, z + .075, .02))
    end(fine, T, f"a-grip-{name}", "O", GRIP, -.616, .616, box(.362, z - .055, .384, z + .055, .007))
side(fine, T, "a-zero-back", "M", PAINT, -.3085, -.306, [(-.064, .4), (-.08, .4), (-.1, .38), (-.1, .27), (-.08, .25), (-.064, .25), (-.064, .276), (-.074, .286), (-.074, .364), (-.064, .374)])
side(fine, T, "a-zero-front", "M", PAINT, -.3085, -.306, [(-.051, .4), (-.035, .4), (-.015, .38), (-.015, .27), (-.035, .25), (-.051, .25), (-.051, .276), (-.041, .286), (-.041, .364), (-.051, .374)])
side(fine, T, "a-seven", "M", PAINT, -.3085, -.306, [(.015, .4), (.1, .4), (.1, .374), (.06, .25), (.032, .25), (.072, .374), (.015, .374)])
side(fine, T, "a-label-ghost", "O", PAINT, -.3075, -.306, [(-.5, .2), (-.41, .2), (-.395, .215), (-.395, .262), (-.46, .262), (-.472, .25), (-.5, .25)])
side(fine, T, "a-kick-scuff", "L", PLY, -.3075, -.306, [(.17, .164), (.44, .164), (.4, .184), (.33, .18), (.3, .2), (.24, .182)])
side(fine, T, "a-kick-scuff-rear", "L", PLY, -.3075, -.306, [(-.5, .164), (-.29, .164), (-.33, .181), (-.39, .176), (-.43, .194), (-.48, .18)])
end(fine, T, "a-kick-scuff-end", "L", PLY, .606, .6075, [(.164, -.21), (.164, .03), (.182, -.02), (.177, -.08), (.196, -.12), (.18, -.17)])
for name, x in (("rear", .445), ("front", .512)):
    side(fine, T, f"a-arrow-{name}", "M", PAINT, -.3085, -.306, arrow(x, .3))
end(fine, T, "a-arrow-end", "M", PAINT, .606, .6085, [(y, z) for z, y in arrow(0, .3)])
side(fine, T, "a-scratch-long", "L", PLY, -.3075, -.306, gash(.02, (-.37, .214), (-.2, .227), (-.02, .219), (.15, .233)))
side(fine, T, "a-scratch-high", "L", PLY, -.3075, -.306, gash(.016, (.13, .428), (.2, .468), (.25, .463)))
side(fine, T, "a-scratch-steep", "L", PLY, -.3075, -.306, gash(.016, (-.24, .49), (-.2, .452), (-.19, .408)))
end(fine, T, "a-scratch-end-high", "L", PLY, .606, .6075, gash(.016, (.492, .04), (.513, .13), (.506, .2)))
end(fine, T, "a-scratch-end-low", "L", PLY, .606, .6075, gash(.018, (.236, -.24), (.262, -.1), (.248, .06)))
flat(fine, T, "a-scratch-top", "L", PLY, .731, .7325, gash(.016, (.05, .06), (.1, .17), (.15, .21)))
flat(fine, T, "a-tape-remains", "O", TAPE, .731, .7335, [(.055, -.112), (.145, -.106), (.138, -.088), (.15, -.06), (.06, -.066), (.068, -.09)])
for name, w0, w1 in (("r", -.243, -.197), ("l", .197, .243)):
    side(fine, T, f"castor-front-{name}", "L", ZINC, w0, w1, [(.4575, .128), (.5625, .128), (.58, .11), (.58, .098), (.532, .104), (.494, .048), (.484, .036), (.466, .036), (.456, .048), (.468, .104), (.4575, .112)])
    side(fine, T, f"castor-rear-{name}", "L", ZINC, w0, w1, [(-.5625, .128), (-.4575, .128), (-.4575, .112), (-.488, .104), (-.526, .048), (-.536, .036), (-.554, .036), (-.564, .048), (-.552, .104), (-.5625, .112)])
    side(fine, "wheels-front", f"wheel-front-{name}", "D", PU, w0 + .007, w1 - .007, disc(.05))
side(fine, "wheels-rear", "wheel-rear-spare", "C", RUBBER, -.24, -.2, disc(.05))
side(fine, "wheels-rear", "wheel-rear-left", "D", PU, .204, .236, disc(.05))

flat(fine, B, "b-cage", "O", ALU, -.002, .4, box(-.002, -.252, .602, .252, .018))
side(fine, B, "b-flank", "H", PLY, -.256, .256, box(.04, .034, .56, .268, .036))
side(fine, B, "b-flank-lid", "L", PLY, -.256, .256, box(.04, .332, .56, .368, .012))
end(fine, B, "b-end", "H", PLY, -.006, .606, box(.034, -.21, .268, .21, .036))
end(fine, B, "b-end-lid", "L", PLY, -.006, .606, box(.332, -.21, .368, .21, .012))
flat(fine, B, "b-top", "L", PLY, .39, .4035, box(.04, -.21, .56, .21, .036))
flat(fine, B, "b-seam", "C", ALU, .29, .311, box(-.0065, -.2565, .6065, .2565, .02))
beads(fine, B, "b-ball", (.015, .585), (.015, .385), (-.235, .235), .026)
for name, x in (("rear", .15), ("front", .45)):
    side(fine, B, f"b-latch-{name}", "D", ZINC, -.261, -.25, box(x - .054, .239, x + .054, .341, .018))
    side(fine, B, f"b-wing-{name}", "C", ZINC, -.266, -.261, bow(x, .29, .038, .032, .01))
end(fine, B, "b-handle", "D", ZINC, -.011, .611, box(.0975, -.075, .2025, .075, .02))
end(fine, B, "b-grip", "O", GRIP, -.016, .616, box(.114, -.055, .136, .055, .007))
side(fine, B, "b-one", "M", PAINT, -.2585, -.256, [(.232, .2), (.27, .2), (.27, .09), (.246, .09), (.246, .177), (.232, .177)])
side(fine, B, "b-two", "M", PAINT, -.2585, -.256, [(.296, .2), (.354, .2), (.368, .186), (.368, .145), (.356, .134), (.32, .134), (.32, .113), (.368, .113), (.368, .09), (.296, .09), (.296, .142), (.31, .156), (.344, .156), (.344, .177), (.296, .177)])
side(fine, B, "b-scratch-rear", "L", PLY, -.2575, -.256, gash(.015, (.07, .168), (.13, .2), (.17, .19)))
side(fine, B, "b-scratch-front", "L", PLY, -.2575, -.256, gash(.015, (.4, .07), (.47, .083), (.52, .067)))
flat(fine, B, "b-tape-cross", "O", TAPE, .4035, .4055, [(.2, -.16), (.244, -.152), (.24, -.07), (.33, -.074), (.338, -.03), (.24, -.026), (.246, .06), (.2, .052), (.196, -.026), (.11, -.022), (.118, -.066), (.196, -.07)])

well(fine, C, "c-wall", "O", ALU, -.002, .15, (-.002, -.272, .402, .272, .018), (.012, -.258, .388, .258, .014))
flat(fine, C, "c-floor", "D", FOAM, .004, .044, box(.012, -.258, .388, .258, .014))
well(fine, C, "c-lining", "V", FOAM, .044, .144, (.012, -.258, .388, .258, .014), (.052, -.218, .348, .218, .04))
well(fine, C, "c-seam", "C", ALU, .15, .1695, (-.005, -.275, .405, .275, .02), (.012, -.258, .388, .258, .014))
side(fine, C, "c-flank-r", "H", PLY, -.275, -.27, box(.042, .034, .358, .13, .022))
side(fine, C, "c-flank-l", "H", PLY, .27, .275, box(.042, .034, .358, .13, .022))
end(fine, C, "c-front", "H", PLY, .4, .405, box(.034, -.23, .13, .23, .022))
end(fine, C, "c-back", "H", PLY, -.005, 0, box(.034, -.23, .13, .23, .022))
beads(fine, C, "c-ball", (.015, .385), (.015,), (-.255, .255), .026)
for name, inner, outer, tip in (("r", -.274, -.28, -.286), ("l", .274, .28, .286)):
    side(fine, C, f"c-handle-{name}", "D", ZINC, *sorted((inner, outer)), box(.125, .034, .275, .136, .02))
    side(fine, C, f"c-grip-{name}", "O", GRIP, *sorted((outer, tip)), box(.145, .05, .255, .072, .007))
for name, z in (("r", -.15), ("l", .15)):
    end(fine, C, f"c-latch-{name}", "D", ZINC, .404, .409, box(.106, z - .054, .1695, z + .054, (.018, .018, 0, 0)))
    end(fine, C, f"c-wing-{name}", "C", ZINC, .409, .416, [(b, a) for a, b in bow(z, .138, .038, .022, .008)])
    end(fine, LID, f"c-keeper-{name}", "D", ZINC, .41, .416, box(0, z - .054, .042, z + .054, (0, 0, .018, .018)))
    side(fine, C, f"c-hinge-{name}", "L", ZINC, *sorted((.135 if z > 0 else -.135, .205 if z > 0 else -.205)), octa(-.008, .17, .008))
end(fine, C, "c-zero-out", "M", PAINT, .405, .4075, [(.124, -.05), (.124, -.06), (.112, -.072), (.054, -.072), (.042, -.06), (.042, -.05), (.058, -.05), (.064, -.056), (.102, -.056), (.108, -.05)])
end(fine, C, "c-zero-in", "M", PAINT, .405, .4075, [(.124, -.04), (.124, -.03), (.112, -.018), (.054, -.018), (.042, -.03), (.042, -.04), (.058, -.04), (.064, -.034), (.102, -.034), (.108, -.04)])
end(fine, C, "c-three", "M", PAINT, .405, .4075, [(.124, .016), (.124, .06), (.112, .072), (.09, .072), (.083, .064), (.076, .072), (.054, .072), (.042, .06), (.042, .016), (.058, .016), (.058, .05), (.064, .056), (.075, .056), (.075, .03), (.091, .03), (.091, .056), (.102, .056), (.108, .05), (.108, .016)])
end(fine, C, "c-scratch-front", "L", PLY, .405, .4065, gash(.014, (.052, .095), (.071, .16), (.062, .2)))
side(fine, C, "c-scratch-flank", "L", PLY, -.2765, -.275, gash(.014, (.288, .058), (.325, .083), (.348, .074)))
flat(fine, LID, "c-lid-wall", "O", ALU, .0005, .06, rim((.006, -.272, .41, .272, .018), (.02, -.258, .396, .258, .014)))
flat(fine, LID, "c-lid-cap", "O", ALU, .06, .081, box(.006, -.272, .41, .272, .018))
flat(fine, LID, "c-lid-foam", "V", FOAM, .036, .06, box(.02, -.258, .396, .258, .014))
flat(fine, LID, "c-top", "L", PLY, .07, .0835, box(.048, -.23, .368, .23, .036))
side(fine, LID, "c-lid-flank-r", "L", PLY, -.275, -.27, box(.05, .026, .366, .056, .01))
side(fine, LID, "c-lid-flank-l", "L", PLY, .27, .275, box(.05, .026, .366, .056, .01))
end(fine, LID, "c-lid-front", "L", PLY, .408, .413, box(.026, -.23, .056, .23, .01))
beads(fine, LID, "c-lid-ball", (.023, .393), (.065,), (-.255, .255), .026)

flat(middle, T, "a-cage", "O", ALU, .126, .7295, box(-.602, -.302, .602, .302, .026))
side(middle, T, "a-flank", "H", PLY, -.308, .308, box(-.548, .172, .548, .536, (.05, .11, .05, .05)))
side(middle, T, "a-flank-lid", "L", PLY, -.308, .308, box(-.548, .616, .548, .688, .026))
end(middle, T, "a-end", "H", PLY, -.608, .608, box(.172, -.248, .536, .248, .05))
end(middle, T, "a-end-lid", "L", PLY, -.608, .608, box(.616, -.248, .688, .248, .026))
flat(middle, T, "a-top", "H", PLY, .715, .7315, box(-.548, -.248, .548, .248, .05))
flat(middle, T, "a-seam", "C", ALU, .561, .596, box(-.608, -.308, .608, .308, .028))
beads(middle, T, "a-ball", (-.579, .579), (.158, .701), (-.279, .279), .032)
for name, x in (("rear", -.33), ("front", .33)):
    side(middle, T, f"a-latch-{name}", "C", ZINC, -.316, -.3, bow(x, .577, .088, .064, .024))
for name, z in (("r", -.13), ("l", .13)):
    end(middle, T, f"a-handle-{name}", "D", ZINC, -.616, .616, box(.33, z - .08, .45, z + .08, .034))
side(middle, T, "a-zero", "M", PAINT, -.314, -.308, rim((-.125, .235, -.015, .425, .03), (-.093, .267, -.047, .393, .012)))
side(middle, T, "a-scratch-long", "L", PLY, -.311, -.308, gash(.026, (-.42, .194), (-.2, .21), (.04, .198), (.26, .214)))
side(middle, T, "a-seven", "M", PAINT, -.314, -.308, [(.015, .425), (.125, .425), (.125, .39), (.075, .235), (.038, .235), (.086, .391), (.015, .391)])
for name, w0, w1 in (("r", -.247, -.193), ("l", .193, .247)):
    side(middle, T, f"castor-front-{name}", "L", ZINC, w0, w1, [(.45, .135), (.572, .135), (.572, .108), (.534, .1), (.496, .05), (.452, .05), (.462, .1), (.45, .108)])
    side(middle, T, f"castor-rear-{name}", "L", ZINC, w0, w1, [(-.568, .135), (-.45, .135), (-.45, .108), (-.486, .1), (-.524, .05), (-.568, .05), (-.558, .1), (-.568, .108)])
    side(middle, "wheels-front", f"wheel-front-{name}", "D", PU, w0 + .009, w1 - .009, disc(.05))
side(middle, "wheels-rear", "wheel-rear-spare", "C", RUBBER, -.24, -.2, disc(.05))
side(middle, "wheels-rear", "wheel-rear-left", "D", PU, .202, .238, disc(.05))

flat(middle, B, "b-cage", "O", ALU, -.008, .4, box(-.002, -.252, .602, .252, .026))
side(middle, B, "b-flank", "H", PLY, -.258, .258, box(.05, .046, .55, .258, .046))
end(middle, B, "b-end", "H", PLY, -.008, .608, box(.046, -.2, .258, .2, .046))
flat(middle, B, "b-lid-belt", "L", PLY, .318, .366, box(-.006, -.256, .606, .256, .028))
flat(middle, B, "b-top", "L", PLY, .385, .406, box(.05, -.2, .55, .2, .046))
flat(middle, B, "b-seam", "C", ALU, .28, .312, box(-.008, -.258, .608, .258, .028))
beads(middle, B, "b-ball", (.021, .579), (.379,), (-.229, .229), .032)
for name, x in (("rear", .15), ("front", .45)):
    side(middle, B, f"b-latch-{name}", "C", ZINC, -.268, -.25, bow(x, .297, .066, .054, .02))
end(middle, B, "b-handle", "D", ZINC, -.016, .616, box(.09, -.08, .21, .08, .034))
flat(middle, B, "b-tape-cross", "O", TAPE, .406, .412, [(.19, -.17), (.254, -.16), (.248, -.082), (.34, -.088), (.35, -.024), (.248, -.018), (.256, .066), (.192, .058), (.186, -.018), (.1, -.012), (.108, -.076), (.186, -.082)])

well(middle, C, "c-wall", "O", ALU, -.008, .137, (-.002, -.272, .402, .272, .026), (.02, -.25, .38, .25, .02))
flat(middle, C, "c-floor", "D", FOAM, 0, .04, box(.02, -.25, .38, .25, .02))
well(middle, C, "c-lining", "V", FOAM, .04, .13, (.02, -.25, .38, .25, .02), (.075, -.195, .325, .195, .05))
well(middle, C, "c-seam", "C", ALU, .137, .169, (-.006, -.276, .406, .276, .028), (.02, -.25, .38, .25, .02))
side(middle, C, "c-flank-r", "H", PLY, -.278, -.27, box(.048, .036, .352, .124, .028))
side(middle, C, "c-flank-l", "H", PLY, .27, .278, box(.048, .036, .352, .124, .028))
end(middle, C, "c-front", "H", PLY, .4, .408, box(.036, -.224, .124, .224, .028))
for name, w0, w1 in (("r", -.286, -.278), ("l", .278, .286)):
    side(middle, C, f"c-handle-{name}", "D", ZINC, w0, w1, box(.12, .042, .28, .118, .026))
for name, z in (("r", -.15), ("l", .15)):
    end(middle, C, f"c-latch-{name}", "C", ZINC, .408, .416, [(b, a) for a, b in bow(z, .123, .066, .045, .018)])
flat(middle, LID, "c-lid-wall", "O", ALU, .0005, .056, rim((.006, -.272, .41, .272, .026), (.028, -.25, .388, .25, .02)))
flat(middle, LID, "c-lid-cap", "O", ALU, .056, .08, box(.006, -.272, .41, .272, .026))
flat(middle, LID, "c-lid-foam", "V", FOAM, .03, .056, box(.028, -.25, .388, .25, .02))
flat(middle, LID, "c-top", "L", PLY, .066, .086, box(.056, -.222, .36, .222, .044))
beads(middle, LID, "c-lid-ball", (.028, .386), (.058,), (-.248, .248), .032)

flat(coarse, T, "a-cage", "O", ALU, .126, .54, box(-.606, -.306, .606, .306, .046))
side(coarse, T, "a-flank", "H", PLY, -.31, .31, box(-.54, .185, .54, .5, (.07, .15, .07, .07)))
end(coarse, T, "a-end", "H", PLY, -.61, .61, box(.185, -.24, .5, .24, .07))
flat(coarse, T, "a-seam", "C", ALU, .54, .61, box(-.606, -.306, .606, .306, .046))
flat(coarse, T, "a-lid", "L", PLY, .61, .7285, box(-.606, -.306, .606, .306, .046))
flat(coarse, T, "a-top", "D", PLY, .71, .733, box(-.54, -.24, .54, .24, .07))
end(coarse, T, "a-handle", "D", ZINC, -.617, .617, box(.285, -.17, .4, .17, .045))
side(coarse, T, "a-seven", "M", PAINT, -.318, -.309, [(-.08, .45), (.09, .45), (.09, .39), (.03, .24), (-.04, .24), (.018, .386), (-.08, .386)])
for name, w0, w1 in (("r", -.25, -.19), ("l", .19, .25)):
    side(coarse, T, f"castor-front-{name}", "L", ZINC, w0, w1, [(.44, .14), (.57, .14), (.57, .1), (.52, .07), (.455, .07), (.44, .1)])
    side(coarse, T, f"castor-rear-{name}", "L", ZINC, w0, w1, [(-.58, .14), (-.45, .14), (-.45, .1), (-.5, .07), (-.565, .07), (-.58, .1)])
    side(coarse, "wheels-front", f"wheel-front-{name}", "D", PU, w0 + .004, w1 - .004, disc(.05, 12))
side(coarse, "wheels-rear", "wheel-rear-spare", "C", RUBBER, -.254, -.186, disc(.05, 12))
side(coarse, "wheels-rear", "wheel-rear-left", "D", PU, .194, .246, disc(.05, 12))

flat(coarse, B, "b-cage", "O", ALU, -.0095, .24, box(-.006, -.256, .606, .256, .046))
side(coarse, B, "b-flank", "H", PLY, -.26, .26, box(.056, .042, .544, .206, .055))
end(coarse, B, "b-end", "H", PLY, -.01, .61, box(.042, -.194, .206, .194, .055))
flat(coarse, B, "b-seam", "C", ALU, .24, .305, box(-.006, -.256, .606, .256, .046))
flat(coarse, B, "b-lid", "L", PLY, .305, .4, box(-.006, -.256, .606, .256, .046))
flat(coarse, B, "b-top", "H", PLY, .385, .405, box(.06, -.19, .54, .19, .06))
flat(coarse, B, "b-tape-cross", "O", TAPE, .405, .411, [(.2, -.15), (.28, -.14), (.274, -.05), (.4, -.056), (.41, .02), (.274, .028), (.284, .13), (.206, .12), (.198, .028), (.09, .036), (.1, -.042), (.198, -.05)])

well(coarse, C, "c-wall", "H", PLY, -.0095, .1, (-.006, -.276, .406, .276, .046), (.04, -.232, .36, .232, .03))
flat(coarse, C, "c-floor", "V", FOAM, 0, .045, box(.04, -.232, .36, .232, .03))
well(coarse, C, "c-seam", "C", ALU, .1, .169, (-.006, -.276, .406, .276, .046), (.04, -.232, .36, .232, .03))
flat(coarse, LID, "c-lid-wall", "L", PLY, .0005, .05, rim((.002, -.276, .414, .276, .046), (.048, -.232, .368, .232, .03)))
flat(coarse, LID, "c-lid-cap", "L", PLY, .05, .078, box(.002, -.276, .414, .276, .046))
flat(coarse, LID, "c-top", "H", PLY, .056, .088, box(.066, -.212, .35, .212, .05))

flat(tiny, T, "a-body", "H", PLY, .126, .5, box(-.611, -.311, .611, .311, .1))
flat(tiny, T, "a-seam", "C", ALU, .5, .63, box(-.611, -.311, .611, .311, .1))
flat(tiny, T, "a-lid", "D", PLY, .63, .7275, box(-.611, -.311, .611, .311, .1))
side(tiny, T, "castor-front", "D", ZINC, -.262, .262, [(.43, .14), (.565, .14), (.565, .09), (.53, .065), (.43, .065)])
side(tiny, T, "castor-rear", "D", ZINC, -.262, .262, [(-.59, .14), (-.455, .14), (-.455, .09), (-.49, .065), (-.59, .065)])
for name, w0, w1 in (("r", -.264, -.18), ("l", .18, .264)):
    side(tiny, "wheels-front", f"wheel-front-{name}", "L", PU, w0, w1, disc(.05, 12))
side(tiny, "wheels-rear", "wheel-rear-spare", "C", RUBBER, -.268, -.176, disc(.05, 12))
side(tiny, "wheels-rear", "wheel-rear-left", "L", PU, .18, .264, disc(.05, 12))
flat(tiny, B, "b-body", "H", PLY, -.011, .18, box(-.011, -.261, .611, .261, .1))
flat(tiny, B, "b-belt", "O", ALU, .18, .285, box(-.011, -.261, .611, .261, .1))
flat(tiny, B, "b-lid", "L", PLY, .285, .402, box(-.011, -.261, .611, .261, .1))
flat(tiny, C, "c-body", "H", PLY, -.011, .06, box(-.011, -.281, .411, .281, .1))
flat(tiny, C, "c-seam", "C", ALU, .06, .169, box(-.011, -.281, .411, .281, .1))
flat(tiny, LID, "c-lid", "L", PLY, .0005, .084, box(-.003, -.281, .419, .281, .1))

s.finish(
    ["A stack of three used flight cases: a trunk on four castors with a tall case behind and a low one ahead on its lid, each a pale metal cage with chamfered navy panels, a cyan seam at the lid joint and faceted balls at the corners; the replaced rear wheel is the odd cyan one.",
     "Ein Stapel aus drei gebrauchten Flightcases: eine Truhe auf vier Rollen, auf ihrem Deckel hinten ein hohes und vorn ein niedriges Case, jedes ein heller Metallkäfig mit gefasten marineblauen Platten, einer zyanblauen Fuge am Deckelstoss und facettierten Kugelecken; das ersetzte Hinterrad ist das einzige zyanblaue.",
     "Trunk 1.20 m long, 0.60 m deep and 0.60 m high on 100 mm wheels, upper case 600 by 500 by 400 mm, small case 400 by 540 by 250 mm; the stack is 1.15 m high. The lid of the small case turns about its rear edge and shows a hollow lined with foam.",
     "Truhe 1,20 m lang, 0,60 m tief und 0,60 m hoch auf 100-mm-Rädern, oberes Case 600 mal 500 mal 400 mm, kleines Case 400 mal 540 mal 250 mm; der Stapel ist 1,15 m hoch. Der Deckel des kleinen Cases dreht um seine Hinterkante und zeigt einen mit Schaumstoff ausgekleideten Hohlraum."],
    [["Aluminium angles, bands and flanges as one holo cage per case behind chamfered navy panels, the crushed foot corner of the trunk as a larger chamfer; the lid joint as a cyan strip of 20 to 23 mm; ball corners as gems with octagonal outlines; butterfly latches as cyan bow ties on dark dishes, handles as dark dishes with a holo grip; castors as one trailing fork and a faceted wheel each; foam as a visor lining 40 mm thick over a dark floor. Stencilled 07, 12 and 03 in magenta with their bridges, the two arrows on the trunk side and the one on its end as blunt magenta arrows 160 mm high; tape and label remains in holo; scratches as pale bent shards 14 to 20 mm wide on trunk, upper case and small case, three kick scuffs along the foot of the trunk.",
      "Aluminiumwinkel, Bänder und Flansche als ein Holo-Käfig je Case hinter gefasten marineblauen Platten, die gestauchte Fussecke der Truhe als grössere Fase; der Deckelstoss als zyanblauer Streifen von 20 bis 23 mm; Kugelecken als Steine mit achteckigem Umriss; Butterfly-Verschlüsse als zyanblaue Schleifen auf dunklen Schalen, Griffe als dunkle Schalen mit Holo-Griff; Rollen als je eine nachlaufende Gabel und ein facettiertes Rad; Schaumstoff als 40 mm starke Visierauskleidung über dunklem Boden. Schablonierte 07, 12 und 03 in Magenta mit ihren Stegen, die zwei Pfeile auf der Truhenseite und der eine auf ihrer Stirn als stumpfe magentafarbene Pfeile von 160 mm Höhe; Klebeband- und Etikettreste in Holo; Kratzer als helle geknickte Splitter von 14 bis 20 mm Breite auf Truhe, oberem und kleinem Case, drei Trittspuren am Fuss der Truhe.",
      "Rivets, the hairline scratches and the scratches on the pale lids, axles and swivel heads, hinges of the two closed cases.",
      "Nieten, die Haarkratzer und die Kratzer auf den hellen Deckeln, Achsen und Drehkränze, Scharniere der beiden geschlossenen Cases."],
     ["Cage 50 mm wide around the panels, seams 32 to 35 mm, gems 64 mm at all corners of the trunk and at the tops of the other two; each latch one cyan bow tie across its seam, each handle one dark dish; lid of the upper case as one pale belt; foam lining 55 mm; the 07 with strokes of 32 mm, the tape cross with arms of 64 mm; the long scratch of the trunk side as one pale shard 26 mm wide.",
      "Käfig 50 mm breit um die Platten, Fugen 32 bis 35 mm, Steine von 64 mm an allen Ecken der Truhe und oben an den beiden anderen; jeder Verschluss eine zyanblaue Schleife über seiner Fuge, jeder Griff eine dunkle Schale; der Deckel des oberen Cases als ein heller Gurt; Schaumauskleidung 55 mm; die 07 mit Strichen von 32 mm, das Klebebandkreuz mit Armen von 64 mm; der lange Kratzer der Truhenseite als ein heller Splitter von 26 mm Breite.",
      "Latch dishes, grips, hinges, the numbers 12 and 03, stencil bridges, arrows, the small scratches, label and tape remains on the trunk, scuffs, bottom balls of the upper cases, brake pedals.",
      "Verschlussschalen, Griffbügel, Scharniere, die Nummern 12 und 03, Schablonenstege, Pfeile, die kleinen Kratzer, Etikett- und Bandreste auf der Truhe, Trittspuren, untere Kugelecken der oberen Cases, Bremspedale."],
     ["Trunk and upper case as a cage with one panel per face; every case with a seam of 65 to 70 mm under a pale lid with an inset top; corners as chamfers of 46 mm; both end handles of the trunk as one dark slot; the small case as a navy wall 46 mm thick around a visor floor; number 07 as a single magenta seven with strokes of 60 mm, the tape cross with arms of 80 mm; castors as short blocks over 100 mm wheels.",
      "Truhe und oberes Case als Käfig mit einer Platte je Seite; jedes Case mit einer Fuge von 65 bis 70 mm unter einem hellen Deckel mit eingesetzter Oberseite; Ecken als Fasen von 46 mm; beide Stirngriffe der Truhe als ein dunkler Schlitz; das kleine Case als marineblaue Wand von 46 mm um einen Visierboden; die Nummer 07 als einzelne magentafarbene Sieben mit Strichen von 60 mm, das Klebebandkreuz mit Armen von 80 mm; Rollen als kurze Blöcke über 100-mm-Rädern.",
      "Ball corners, latches, handles of the two upper cases, foam lining and lid foam, tape on the trunk.",
      "Kugelecken, Verschlüsse, Griffe der beiden oberen Cases, Schaumauskleidung und Deckelschaum, Klebeband auf der Truhe."],
     ["Three stepped blocks with chamfers of 100 mm: body, band and lid each; the bands of trunk and small case cyan and 109 to 130 mm high, that of the upper case holo; castors as one block per axle with two wheels, the replaced one cyan.",
      "Drei gestufte Blöcke mit Fasen von 100 mm: je Körper, Band und Deckel; die Bänder von Truhe und kleinem Case zyanblau und 109 bis 130 mm hoch, das des oberen Cases in Holo; Rollen als ein Block je Achse mit zwei Rädern, das ersetzte zyanblau.",
      "Cage and panels, latches, handles, numbers, tape, the hollow of the small case, single forks.",
      "Käfig und Platten, Verschlüsse, Griffe, Nummern, Klebeband, der Hohlraum des kleinen Cases, einzelne Gabeln."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.05, 500: 0.03}, {50: 0.09, 100: 0.08, 200: 0.06, 500: 0.05})
paint_order(s)
