"""🍂 A used leaf collection cart: an open navy cage of crossed holo wires round a heap of leaf crystals with one cyan crest, on an odd pair of wheels with a magenta and a cyan light ring, the rake fan standing over its rear corner.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
from fine_lines import fine_lines
from paint_order import paint_order

DECK_Y = .302
LITTER, WIRE, TUBE, SPRING = "leaf-litter", "mesh-galvanised", "steel-galvanised", "spring-steel"


def outline(points):
    """🪢 The convex outline of flat points, counter-clockwise."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for chain, run in ((lower, points), (upper, reversed(points))):
        for q in run:
            while len(chain) > 1 and turn(chain[-2], chain[-1], q) <= 1e-9:
                chain.pop()
            chain.append(q)
    return lower[:-1] + upper[:-1]


def loft(sheet, bone, sid, swatch, start, end, mat):
    """💎 A faceted gem between two rings of equally many rest-pose points (ahead, up, left): one convex polyhedron on its bone and its true outline in every view."""
    f = sheet.fig.frames[bone]
    local = [[sum((p[i] - f["o"][i]) * f[axis][i] for i in range(3)) for axis in "uvw"] for p in start + end]
    n = len(start)
    faces = [[0, i, i + 1] for i in range(1, n - 1)] + [[n, n + i + 1, n + i] for i in range(1, n - 1)]
    for i in range(n):
        j = (i + 1) % n
        faces += [[i, j, n + j], [i, n + j, n + i]]
    middle = [sum(p[k] for p in local) / len(local) for k in range(3)]
    triangles = []
    for face in faces:
        p, q, r = (local[i] for i in face)
        a, b = [q[k] - p[k] for k in range(3)], [r[k] - p[k] for k in range(3)]
        normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        outward = sum(normal[k] * ((p[k] + q[k] + r[k]) / 3 - middle[k]) for k in range(3))
        triangles.append(face if outward >= 0 else [face[0], face[2], face[1]])
    sheet._solid(bone, sid, swatch, mat, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in local], "triangles": triangles})
    order = sheet._order(bone, local, 0)
    for view, i, j, k, sweep, shift in (("e", 0, 1, 2, "w", f["o"][2]), ("f", 1, 2, 0, "u", 0), ("p", 0, 2, 1, "v", 0)):
        span = {"z0": r4(shift + min(p[k] for p in local)), "z1": r4(shift + max(p[k] for p in local))}
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline([(p[i], p[j]) for p in local])], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, **span}}, view)


def strand(sheet, bone, sid, swatch, path, half, thick, upright=False):
    """🪝 One bent wire through rest-pose points (ahead, up, left): a box section swept along the bends, `half` wide in the panel and `thick` across it, as one closed body with its bent outline in every view."""
    f = sheet.fig.frames[bone]
    lean = lambda w, t: (w, 0, t) if upright else (0, w, t)
    rest = [[c + d for c, d in zip(p, lean(w, t))] for p in path for w, t in ((-half, -thick), (half, -thick), (half, thick), (-half, thick))]
    local = [[sum((p[i] - f["o"][i]) * f[axis][i] for i in range(3)) for axis in "uvw"] for p in rest]
    n = len(path)
    quads = [(0, 1, 2, 3), (4 * n - 1, 4 * n - 2, 4 * n - 3, 4 * n - 4)] + [(4 * k + i, 4 * k + 4 + i, 4 * k + 4 + (i + 1) % 4, 4 * k + (i + 1) % 4) for k in range(n - 1) for i in range(4)]
    triangles = [side for a, b, c, d in quads for side in ([a, b, c], [a, c, d])]
    volume = 0
    for a, b, c in triangles:
        p, q, r = local[a], local[b], local[c]
        volume += p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0])
    if volume < 0:
        triangles = [[a, c, b] for a, b, c in triangles]
    sheet._solid(bone, sid, swatch, WIRE, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in local], "triangles": triangles})
    order = sheet._order(bone, local, 0)
    band = lambda one, other: [local[4 * k + one] for k in range(n)] + [local[4 * k + other] for k in reversed(range(n))]
    along = {"e": band(0, 1), "f": band(0, 3) if upright else None, "p": None if upright else band(0, 3)}
    for view, i, j, k, sweep, shift in (("e", 0, 1, 2, "w", f["o"][2]), ("f", 1, 2, 0, "u", 0), ("p", 0, 2, 1, "v", 0)):
        span = {"z0": r4(shift + min(p[k] for p in local)), "z1": r4(shift + max(p[k] for p in local))}
        points = [(p[i], p[j]) for p in along[view]] if along[view] else outline([(p[i], p[j]) for p in local])
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, **span}}, view)


def ring(x, y, z, ahead, left):
    """🛑 A level octagon in space, cut at 45 degrees."""
    cut = .29 * min(ahead, left) * 2
    return [(x + a, y, z + b) for a, b in ((-ahead, -left + cut), (-ahead + cut, -left), (ahead - cut, -left), (ahead, -left + cut), (ahead, left - cut), (ahead - cut, left), (-ahead + cut, left), (-ahead, left - cut))]


def comb(a0, a1, back, front, end, teeth, half):
    """🪮 A comb in one piece: a back from `a0` to `a1` between `back` and `front`, teeth of half width `half` running on to `end`."""
    points = [(a0, back), (a0, front)]
    for t in teeth:
        points += [(t - half, front), (t - half, end), (t + half, end), (t + half, front)]
    return points + [(a1, front), (a1, back)]


def lattice(a0, a1, low, high, teeth, half):
    """➕ One level wire between `low` and `high` with upright wires (at, foot, top) through it, all one plate."""
    under, over = [(a0, high), (a0, low)], [(a1, low), (a1, high)]
    for t, foot, top in teeth:
        under += [(t - half, low), (t - half, foot), (t + half, foot), (t + half, low)]
    for t, foot, top in reversed(teeth):
        over += [(t + half, high), (t + half, top), (t - half, top), (t - half, high)]
    return under + over


def octo(x, y, r):
    """🔩 The points of a tube section."""
    c = .414 * r
    return " ".join(f"{a:.4f} {b:.4f}" for a, b in ((x + r, y - c), (x + r, y + c), (x + c, y + r), (x - c, y + r), (x - r, y + c), (x - r, y - c), (x - c, y - r), (x + c, y - r)))


BAR = (-.78, 1.02)
s = Plant("used-leaf-collection-cart", TUBE, WIRE, "🪑️objects")
CAGE = ["-.65 .02 -.62 .02 -.62 .23 -.59 .26 .47 .26 .50 .29 .50 .972 .47 .972 .47 .32 .44 .29 -.59 .29 -.62 .32 -.62 .972 -.65 .972",
        "-.65 0 -.614 0 -.614 .22 -.58 .254 -.05 .254 -.025 .18 .025 .18 .05 .254 .39 .254 .50 .22 .53 .235 .53 .255 .50 .275 .50 .966 .464 .966 .464 .33 .43 .294 -.58 .294 -.614 .33 -.614 .966 -.65 .966",
        "-.65 0 -.594 0 -.594 .19 -.54 .246 -.06 .246 -.03 .175 .03 .175 .06 .246 .41 .246 .50 .22 .53 .235 .53 .26 .50 .285 .50 .95 .444 .95 .444 .35 .394 .302 -.544 .302 -.594 .35 -.594 .95 -.65 .95",
        "-.65 0 -.57 0 -.57 .23 .42 .23 .50 .22 .53 .235 .53 .27 .50 .30 .50 .93 .42 .93 .42 .31 -.57 .31 -.57 .93 -.65 .93"]
RAIL = ["-.65 .97 .50 .97 .50 .985 .485 1.0 -.635 1.0 -.65 .985",
        ".50 .964 .50 .982 .482 1.0 -.63 1.0 -.775 1.036 -.785 1.004 -.645 .964",
        ".50 .944 .50 .98 .48 1.0 -.62 1.0 -.77 1.042 -.79 .998 -.64 .944",
        ".50 .92 .50 .98 .48 1.0 -.62 1.0 -.77 1.055 -.79 .985 -.65 .92"]
WIDE = [(.32, .35), (.314, .35), (.294, .35), (.27, .35)]
for side, hand in (("r", -1), ("l", 1)):
    spans = [f"{min(hand * a, hand * b)} {max(hand * a, hand * b)}" for a, b in WIDE]
    at = lambda a, b: f"{min(hand * a, hand * b)} {max(hand * a, hand * b)}"
    s.cut("\n".join([
        f"sail chassis cage-{side} H|" + "|".join(f"{z} {p}" for z, p in zip(spans, CAGE)),
        f"sail chassis rail-{side} L|" + "|".join(f"{z} {p}" for z, p in zip(spans, RAIL)),
        f"sail chassis handle-arm-{side} H|{at(.324, .346)} -.64 .998 -.776 1.034 -.784 1.006 -.64 .972|-|-|-",
        f"sail chassis foot-{side} D@rubber|{at(.314, .356)} -.656 0 -.614 0 -.614 .02 -.624 .032 -.646 .032 -.656 .02|-|-|-",
        f"sail chassis skid-{side} D|{at(.318, .352)} .39 .262 .41 .246 .50 .22 .53 .231 .53 .246 .502 .264|-|-|-",
        f"sail chassis bracket-{side} D|{at(.326, .344)} -.055 .262 -.022 .18 .022 .18 .055 .262|-|-|-",
        f"facet wheel-{side} tyre-upper-{side} D@rubber|-.05 .05 .2 0 .1414 .1414 0 .2 -.1414 .1414 -.2 0 -.118 0 -.0834 .0834 0 .118 .0834 .0834 .118 0|-.05 .05 .2 0 .1414 .1414 0 .2 -.1414 .1414 -.2 0 -.116 0 -.082 .082 0 .116 .082 .082 .116 0|-|-",
        f"facet wheel-{side} tyre-lower-{side} D@rubber|-.05 .05 .2 0 .1414 -.1414 0 -.2 -.1414 -.1414 -.2 0 -.118 0 -.0834 -.0834 0 -.118 .0834 -.0834 .118 0|-.05 .05 .2 0 .1414 -.1414 0 -.2 -.1414 -.1414 -.2 0 -.116 0 -.082 -.082 0 -.116 .082 -.082 .116 0|-|-",
        f"facet wheel-{side} tyre-{side} D@rubber|-|-|-.05 .05 .2 0 .1414 .1414 0 .2 -.1414 .1414 -.2 0 -.1414 -.1414 0 -.2 .1414 -.1414|-",
        f"facet wheel-{side} web-{side} H|-.014 .014 .078 0 .055 .055 0 .078 -.055 .055 -.078 0 -.055 -.055 0 -.078 .055 -.055|-|-|-",
        f"facet wheel-{side} hub-{side} L|-.046 .046 .03 0 .021 .021 0 .03 -.021 .021 -.03 0 -.021 -.021 0 -.03 .021 -.021|-|-|-",
        f"sail gate hinge-{side} D|{at(.17, .22)} {octo(.485, .9625, .012)}|-|-|-",
    ]))
s.cut(f"""
facet axle axle-rod L|-.49 .49 {octo(0, 0, .0125)}|-.49 .49 {octo(0, 0, .015)}|-.49 .49 {octo(0, 0, .025)}|-.44 .44 {octo(0, 0, .038)}
sail chassis top-rear H|-.32 .32 -.65 .97 -.62 .97 -.62 .99 -.63 1.0 -.65 1.0|-.314 .314 -.65 .964 -.614 .964 -.614 .984 -.63 1.0 -.65 1.0|-.294 .294 -.65 .944 -.594 .944 -.594 .98 -.614 1.0 -.65 1.0|-.27 .27 -.65 .92 -.57 .92 -.57 .97 -.60 1.0 -.65 1.0
sail chassis top-front L|-.32 .32 .47 .97 .50 .97 .50 1.0 .48 1.0 .47 .99|-.314 .314 .464 .964 .50 .964 .50 1.0 .48 1.0 .464 .984|-.294 .294 .444 .944 .50 .944 .50 1.0 .464 1.0 .444 .98|-.27 .27 .42 .92 .50 .92 .50 1.0 .45 1.0 .42 .97
sail chassis bed-rear H|-.32 .32 -.65 .26 -.63 .26 -.62 .27 -.62 .29 -.65 .29|-|-|-
sail chassis bed-front H|-.32 .32 .47 .27 .48 .26 .50 .26 .50 .29 .47 .29|-|-|-
sail chassis deck D@plywood-film-faced|-.32 .32 -.62 .272 .47 .272 .47 .302 -.62 .302|-.314 .314 -.645 .262 .495 .262 .495 .29 .483 .302 -.633 .302 -.645 .29|-.294 .294 -.645 .25 .495 .25 .495 .302 -.645 .302|-.27 .27 -.64 .235 .49 .235 .49 .30 -.64 .30
sail chassis deck-worn O@plywood-film-faced|-.17 .13 .36 .302 .46 .302 .46 .305 .36 .305|-|-|-
sail chassis handle-bar O|-.36 .36 {octo(*BAR, .0135)}|-|-|-
sail chassis grip-r D@rubber|-.30 -.05 {octo(*BAR, .019)}|-|-|-
sail chassis grip-l D@rubber|.07 .30 {octo(*BAR, .019)}|-|-|-
sail chassis grip D@rubber|-|-.36 .36 {octo(*BAR, .018)}|-.36 .36 {octo(*BAR, .026)}|-.36 .36 {octo(*BAR, .0375)}
sail chassis rack-cup D|-.424 -.34 -.657 .172 -.647 .162 -.623 .162 -.613 .172 -.613 .235 -.657 .235|-.426 -.34 -.661 .172 -.651 .162 -.619 .162 -.609 .172 -.609 .24 -.661 .24|-.435 -.32 -.67 .16 -.60 .16 -.60 .25 -.67 .25|-
sail chassis rack-clip D|-.422 -.34 -.657 .895 -.613 .895 -.613 .92 -.657 .92|-|-|-
turn rake rake-handle L@ash-wood|1 0 .014 1.21 .014|1 0 .016 1.30 .016|1 0 .025 1.31 .025|1 0 .034 1.31 .034
turn rake rake-ferrule D@{SPRING}|1 1.2 .019 1.29 .019 1.315 .03|-|-|-
slab gate gate-portal L|-.012 .012 .6575 -.31 .0175 -.31 .0075 -.30 .0075 .30 .0175 .31 .6575 .31 .6575 .282 .05 .282 .0355 .268 .0355 -.268 .05 -.282 .6575 -.282|-.016 .016 .6575 -.308 .0225 -.308 .0075 -.293 .0075 .293 .0225 .308 .6575 .308 .6575 .27 .06 .27 .045 .255 .045 -.255 .06 -.27 .6575 -.27|-.0225 .0225 .6575 -.288 .0275 -.288 .0075 -.268 .0075 .268 .0275 .288 .6575 .288 .6575 .235 .08 .235 .06 .215 .06 -.215 .08 -.235 .6575 -.235|-.03 .03 .6575 -.262 .0075 -.262 .0075 .262 .6575 .262 .6575 .182 .0875 .182 .0875 -.182 .6575 -.182
slab gate gate-foot H|-.012 .012 .63 -.282 .63 .282 .6575 .282 .6575 -.282|-.016 .016 .62 -.27 .62 .27 .6575 .27 .6575 -.27|-|-
slab gate patch C|.013 .024 .4425 .14 .4425 .20 .4625 .22 .5225 .22 .5425 .20 .5425 .14 .5225 .12 .4625 .12|.017 .035 .43 .13 .43 .21 .455 .235 .53 .235 .555 .21 .555 .13 .53 .105 .455 .105|-|-
slab gate drop-bolt D|.013 .026 .59 -.015 .59 .015 .655 .015 .665 .005 .665 -.005 .655 -.015|-|-|-
""")
by = dict(zip((50, 100, 200, 500), s.sheets))
chassis = lambda sheet, sid, swatch, points, z0, z1: sheet.plate("chassis", sid, swatch, [(x, y - .2) for x, y in points], z0, z1, mat=WIRE, role="body")
swap = lambda points: [(b, a) for a, b in points]

a = by[50]
chassis(a, "wire-up-l", "holo", comb(-.635, .485, .985, .974, .285, (-.465, -.31, -.155, .05, .185, .32), .008), .322, .334)
chassis(a, "wire-level-l", "holo", swap(comb(.40, .85, -.64, -.625, .48, (.46, .62, .79), .008)), .334, .346)
chassis(a, "wire-up-r-rear", "holo", comb(-.635, -.29, .985, .974, .285, (-.465, -.31), .008), -.334, -.322)
chassis(a, "wire-up-r-front", "holo", comb(.03, .485, .985, .974, .285, (.05, .185, .32), .008), -.334, -.322)
for i, (y, dip) in enumerate(((.46, .425), (.62, .55), (.79, .685))):
    strand(a, "chassis", f"wire-bent-{i}", "holo", [(-.64, y, -.34), (-.30, y, -.34), (-.13, dip, -.30), (.04, y, -.34), (.485, y, -.34)], .008, .006)
strand(a, "chassis", "dent-rear", "holo", [(-.215, .30, -.316), (-.205, .56, -.304), (-.18, .865, -.29)], .008, .006, upright=True)
strand(a, "chassis", "dent-front", "holo", [(-.045, .30, -.316), (-.055, .56, -.304), (-.08, .865, -.29)], .008, .006, upright=True)
strand(a, "chassis", "dent-torn", "cyan", [(-.305, .966, -.328), (-.13, .825, -.29), (.045, .966, -.328)], .014, .008)
a.bar("chassis", "wire-up-rear", "holo", swap(comb(-.33, .33, .785, .774, .085, (-.16, 0, .16), .008)), -.641, -.632, mat=WIRE, role="body")
a.bar("chassis", "wire-level-rear", "holo", comb(.20, .65, -.335, -.325, .33, (.26, .42, .59), .008), -.632, -.623, mat=WIRE, role="body")
a.slab("gate", "wire-up-gate", "holo", swap(comb(-.295, .295, .012, .025, .645, (-.155, 0, .155), .008)), -.009, .001, mat=WIRE, role="body")
a.slab("gate", "wire-level-gate", "holo", comb(.12, .54, -.305, -.29, .295, (.1725, .3425, .5025), .008), .001, .011, mat=WIRE, role="body")

a = by[100]
chassis(a, "wire-up-l", "holo", comb(-.63, .48, .985, .97, .28, (-.39, -.14, .10, .29), .0125), .316, .332)
chassis(a, "wire-level-l", "holo", swap(comb(.46, .81, -.64, -.62, .475, (.50, .74), .0125)), .332, .347)
chassis(a, "wire-up-r-rear", "holo", comb(-.63, -.30, .985, .97, .28, (-.39,), .0125), -.332, -.316)
chassis(a, "wire-up-r-front", "holo", comb(.03, .48, .985, .97, .28, (.10, .29), .0125), -.332, -.316)
for i, (y, dip) in enumerate(((.50, .44), (.74, .62))):
    strand(a, "chassis", f"wire-bent-{i}", "holo", [(-.64, y, -.3395), (-.31, y, -.3395), (-.135, dip, -.2945), (.04, y, -.3395), (.48, y, -.3395)], .0125, .0075)
strand(a, "chassis", "dent-rear", "holo", [(-.215, .30, -.31), (-.19, .85, -.283)], .0125, .008, upright=True)
strand(a, "chassis", "dent-front", "holo", [(-.055, .30, -.31), (-.08, .85, -.283)], .0125, .008, upright=True)
strand(a, "chassis", "dent-torn", "cyan", [(-.32, .962, -.324), (-.135, .80, -.285), (.05, .962, -.324)], .02, .01)
a.bar("chassis", "wire-up-rear", "holo", swap(comb(-.33, .33, .785, .77, .08, (-.11, .11), .0125)), -.645, -.632, mat=WIRE, role="body")
a.bar("chassis", "wire-level-rear", "holo", comb(.26, .61, -.335, -.32, .33, (.30, .54), .0125), -.632, -.619, mat=WIRE, role="body")
a.slab("gate", "wire-up-gate", "holo", swap(comb(-.29, .29, .015, .03, .64, (-.10, .10), .0125)), -.013, 0, mat=WIRE, role="body")
a.slab("gate", "wire-level-gate", "holo", comb(.18, .50, -.30, -.285, .29, (.2225, .4625), .0125), 0, .013, mat=WIRE, role="body")

a = by[200]
chassis(a, "mesh-l", "holo", lattice(-.62, .47, .60, .645, ((-.36, .28, .97), (.18, .28, .97)), .0225), .305, .335)
chassis(a, "mesh-r", "holo", [(-.62, .60), (-.3825, .60), (-.3825, .28), (-.3375, .28), (-.3375, .60), (-.09, .47), (.1575, .60), (.1575, .28), (.2025, .28), (.2025, .60), (.47, .60), (.47, .645), (.2025, .645), (.2025, .97), (.1575, .97), (.1575, .645), (-.09, .52), (-.3375, .645), (-.3375, .97), (-.3825, .97), (-.3825, .645), (-.62, .645)], -.335, -.305)
strand(a, "chassis", "dent-torn", "cyan", [(-.36, .925, -.32), (-.09, .735, -.275), (.18, .925, -.32)], .034, .016)
a.bar("chassis", "mesh-rear", "holo", swap(lattice(-.32, .32, .40, .445, ((0, .08, .77),), .0225)), -.637, -.607, mat=WIRE, role="body")
a.slab("gate", "gate-foot", "holo", [(.6575, -.26), (.6575, .26), (.605, .26), (.605, .0225), (.03, .0225), (.03, -.0225), (.605, -.0225), (.605, -.26)], -.015, .015, mat=WIRE, role="body")

for scale, spokes in {50: ((-29.4, "hull-lift"), (-14.7, "holo"), (0, "hull-lift"), (14.7, "holo"), (29.4, "hull-lift")), 100: ((-24.5, "holo"), (0, "hull-lift"), (24.5, "holo"))}.items():
    half, thick = {50: (6.6, .008), 100: (11.5, .0125)}[scale]
    for i, (angle, swatch) in enumerate(spokes):
        polar = lambda r, d: (1.27 + r * cos(radians(angle + d)), r * sin(radians(angle + d)))
        by[scale].plate("rake", f"tine-{i}", swatch, [polar(.035, -half), polar(.33, -half), polar(.33, half), polar(.035, half)], -thick, thick, mat=SPRING, role="body")
by[50].plate("rake", "tine-brace", "hull-deep", [(1.394, -.112), (1.43, -.062), (1.443, 0), (1.43, .062), (1.394, .112), (1.378, .1), (1.412, .054), (1.423, 0), (1.412, -.054), (1.378, -.1)], -.013, .013, mat=SPRING, role="body")
by[200].plate("rake", "fan", "holo", [(1.27, -.028), (1.537, -.194), (1.588, -.09), (1.49, -.045), (1.60, -.05), (1.60, .05), (1.49, .045), (1.588, .09), (1.537, .194), (1.27, .028)], -.025, .025, mat=SPRING, role="body")
by[500].plate("rake", "fan", "holo", [(1.27, -.04), (1.537, -.194), (1.60, -.075), (1.60, .075), (1.537, .194), (1.27, .04)], -.036, .036, mat=SPRING, role="body")

HEAP = {
    50: [("mound-rear", "visor", "holo", -.33, .01, .26, .285, .19, .33, .02, .01), ("mound-mid", "visor", "cyan", -.05, -.005, .25, .27, .22, .39, -.03, .02), ("mound-front", "visor", "holo", .20, .01, .245, .28, .17, .30, .02, -.02)],
    100: [("mound-rear", "visor", "holo", -.32, .01, .27, .285, .19, .33, .02, 0), ("mound-mid", "visor", "cyan", -.04, 0, .25, .265, .22, .39, -.03, 0), ("mound-front", "visor", "holo", .20, .01, .245, .28, .17, .30, .02, 0)],
    200: [("mound-rear", "visor", "cyan", -.24, .005, .34, .285, .20, .38, .03, 0), ("mound-front", "visor", "holo", .15, .005, .29, .28, .16, .31, .02, 0)],
    500: [("mound", "visor", "cyan", -.07, 0, .50, .29, .16, .37, -.06, 0)],
}
for scale, mounds in HEAP.items():
    for sid, low, high, x, z, ahead, left, shoulder, top, lean, drift in mounds:
        loft(by[scale], "leaves", sid, low, ring(x, DECK_Y, z, ahead, left), ring(x + lean * .4, DECK_Y + shoulder, z + drift * .4, ahead * .84, left * .84), LITTER)
        loft(by[scale], "leaves", sid + "-crest", high, ring(x + lean * .4, DECK_Y + shoulder, z + drift * .4, ahead * .8, left * .8), ring(x + lean, DECK_Y + top, z + drift, ahead * .4, left * .4), LITTER)
for sid, swatch, x, z, ahead, left, top in (("lump-a", "holo", -.49, .19, .095, .09, .23), ("lump-b", "hull-lift", .37, -.18, .08, .09, .19), ("lump-c", "holo", .07, .19, .09, .085, .31), ("lump-d", "hull-lift", -.19, -.18, .09, .085, .30)):
    loft(by[50], "leaves", sid, swatch, ring(x, DECK_Y, z, ahead, left), ring(x, DECK_Y + top, z * .9, ahead * .45, left * .45), LITTER)

for scale, (outer, inner, reach) in {50: (.114, .072, .043), 100: (.114, .05, .046), 200: (.118, .055, .06), 500: (.2, .09, .05)}.items():
    by[scale].ring("wheel-r", "ring-r", "magenta", (0, 0), outer, inner, -reach, reach, mat="steel-red-paint" if scale < 500 else "rubber", role="body")
    by[scale].ring("wheel-l", "ring-l", "cyan", (0, 0), outer, inner, -reach, reach, mat=TUBE if scale < 500 else "rubber", role="body")

s.finish(
    ["A used leaf collection cart of a parks depot: an open navy cage with crossed holo wires, a heap of leaf crystals with a cyan crest inside, one old rim as a magenta light ring and its replacement as a cyan one, the leaf rake standing over the rear corner.",
     "Ein gebrauchter Laubsammelwagen eines Grünflächenbauhofs: ein offener marineblauer Käfig mit gekreuzten Holo-Drähten, darin ein Haufen aus Laubkristallen mit zyanblauem Kamm, die alte Felge als magentafarbener Lichtring und ihr Ersatz als zyanblauer, der Laubbesen über der hinteren Ecke stehend.",
     "The cage is one and a half times as long as high and rides on two wheels under its middle and two thin rear legs; the push bar rakes back from the rear top, the rake reaches a cage height above the rail, the heap fills a good half of the cage and stays clear of its corners.",
     "Der Käfig ist anderthalbmal so lang wie hoch und ruht auf zwei Rädern unter seiner Mitte und zwei dünnen hinteren Stützen; der Schiebebügel ragt oben nach hinten, der Besen reicht eine Käfighöhe über den Holm, der Haufen füllt gut die Hälfte des Käfigs und lässt die Ecken frei."],
    [["Leg, bottom rail and front post of a side as one U plate with 45° corners under a paler top rail; every mesh panel as two crossed combs of 16 mm wires on a 155 to 170 mm grid; the heap as three two-tier mounds and four lumps; the fan as five tine blades under a brace. Traces: the bent field of the right side as a V: its cyan top wire torn off the rail and hanging 140 mm into the gap, the level wires below sagging with it and pressed 40 mm inward, two bent uprights ending on the cyan wire, the wire patch as a cyan plate low on the gate, two separate torn grips, the worn deck edge in holo, the odd pair of light rings.",
      "Stütze, Untergurt und Frontpfosten einer Seite als eine U-Platte mit 45°-Ecken unter einem helleren Obergurt; jedes Gitterfeld als zwei gekreuzte Kämme aus 16-mm-Drähten im Raster von 155 bis 170 mm; der Haufen als drei zweistufige Hügel und vier Klumpen; der Fächer als fünf Zinkenklingen unter einer Strebe. Spuren: das verbogene Feld der rechten Seite als V: sein zyanblauer oberer Draht vom Holm abgerissen und 140 mm in die Lücke hängend, die Querdrähte darunter mit ihm durchhängend und 40 mm nach innen gedrückt, zwei verbogene Stäbe, die am zyanblauen Draht enden, der Drahtflicken als zyanblaue Platte unten an der Klappe, zwei getrennte zerrissene Griffe, die abgewetzte Bodenkante in Holo, das ungleiche Paar Lichtringe.",
      "The true 50 mm mesh, middle cross members under the deck, valves, rust runs, cracks and the roundness of tubes and leaves.",
      "Das wahre 50-mm-Gitter, die mittleren Querträger unter dem Boden, Ventile, Rostläufer, Risse und die Rundung von Rohren und Laub."],
     ["Bracket, skid and foot belong to the U plate, rail and push-bar arm are one kinked plate; wires 25 mm on a wider grid, the cyan V of the torn top wire and the patch grow, three mounds of two tiers, three tine blades.",
      "Lasche, Kufe und Fuss gehören zur U-Platte, Obergurt und Bügelarm sind eine geknickte Platte; Drähte 25 mm in weiterem Raster, das zyanblaue V des abgerissenen oberen Drahts und der Flicken wachsen, drei zweistufige Hügel, drei Zinkenklingen.",
      "Wheel webs and hubs, hinge eyes, drop bolt, clip of the rack, lumps, worn deck edge, gap between the grips.",
      "Radscheiben und Naben, Scharnieraugen, Fallriegel, Halterklammer, Klumpen, abgewetzte Bodenkante, Lücke zwischen den Griffen."],
     ["Tubes 56 mm; each mesh panel is one plate of a level wire with one or two uprights of 45 mm, in the right one the level wire sags as a V and the torn cyan top wire hangs as a second V below the rail; two mounds, the higher with the cyan crest; tyre as one octagon with its light ring standing proud; the fan as one plate with three lobes.",
      "Rohre 56 mm; jedes Gitterfeld ist eine Platte aus einem Querdraht mit einem oder zwei Stäben von 45 mm, im rechten hängt der Querdraht als V durch, und der abgerissene zyanblaue obere Draht hängt als zweites V unter dem Holm; zwei Hügel, der höhere mit dem zyanblauen Kamm; Reifen als ein Achteck mit vorstehendem Lichtring; der Fächer als eine Platte mit drei Lappen.",
      "Uprights of the bent field, patch, third mound, single tines.",
      "Stäbe des verbogenen Felds, Flicken, dritter Hügel, einzelne Zinken."],
     ["The cage as an 80 mm tube outline without wires, open so that the one mound with its cyan crest fills it with light; each wheel one light ring of 110 mm, magenta right and cyan left; push bar 75 mm, rake as a 68 mm staff with a plain fan.",
      "Der Käfig als 80 mm starker Rohrumriss ohne Drähte, offen, sodass der eine Hügel mit zyanblauem Kamm ihn mit Licht füllt; jedes Rad ein Lichtring von 110 mm, rechts magenta und links zyanblau; Schiebebügel 75 mm, der Besen als 68 mm starker Stab mit glattem Fächer.",
      "Mesh wires, bent field, foot of the gate, tyres, rack.",
      "Gitterdrähte, verbogenes Feld, Fuss der Klappe, Reifen, Halter."]])
fine_lines(s, {50: .12, 100: .09, 200: .07, 500: .04}, {500: .08})
paint_order(s)
