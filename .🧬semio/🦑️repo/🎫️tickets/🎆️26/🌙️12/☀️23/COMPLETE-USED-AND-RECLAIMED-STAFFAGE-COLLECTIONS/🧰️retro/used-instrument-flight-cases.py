"""🧳️ Retro: used instrument flight cases, a teal trunk on castors with a burnt-orange and a brown-black case on its lid, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-instrument-flight-cases.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, blob, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-instrument-flight-cases", "🪑️objects/used-instrument-flight-cases"
PLY, ALU, ZINC, GRIP, WHEEL, SPARE, FOAM, TAPE, PAINT = "laminate-ply", "aluminium", "zinc-steel", "grip-pvc", "wheel-pu", "wheel-rubber", "pe-foam", "tape", "stencil-paint"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used instrument flight cases: the trunk is a teal box, the upper case a burnt-orange one and the small case a brown-black one, all three in the same mustard frame with round-cornered panels, a dark slit at the lid joint and brown-black ball corners. Cream bow ties stand for the butterfly latches, chunky cream stencil numbers name the cases, the opened small case shows teal foam with a burnt-orange kidney pressed into it, and the one replaced castor wheel is mustard. Labels, tape and scratches are parts in the other ink.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Flightcases gezeichnet: die Truhe ist eine petrolfarbene, das obere Case eine gebranntorange und das kleine Case eine braunschwarze Kiste, alle drei im gleichen senfgelben Rahmen mit rundeckigen Feldern, dunklem Schlitz an der Deckelfuge und braunschwarzen Kugelecken. Cremefarbene Fliegen stehen für die Butterfly-Verschlüsse, kräftige cremefarbene Schablonenzahlen benennen die Cases, das geöffnete kleine Case zeigt petrolfarbenen Schaum mit eingedrückter gebranntoranger Niere, und das eine ersetzte Rollenrad ist senfgelb. Etiketten, Klebeband und Kratzer sind Teile in der anderen Farbe."}
ENDS = [("front", .51), ("rear", -.51)]
SIDES = [("r", -1), ("l", 1)]


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def soft(a0, a1, b0, b1, r):
    """▢ A rectangle whose corners are cut round with radius r."""
    if not r:
        return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]
    return [(a + r * math.cos(math.radians(t)), b + r * math.sin(math.radians(t))) for a, b, s in ((a1 - r, b1 - r, 0), (a0 + r, b1 - r, 90), (a0 + r, b0 + r, 180), (a1 - r, b0 + r, 270)) for t in (s, s + 30, s + 60, s + 90)]


def level(f, id, bone, plan, y0, y1, ink, material, role="body", **kw):
    """🧱️ A plan outline (ahead, left) pushed from height y0 to y1."""
    o = f.rest[bone]["o"]
    f.board(id, bone, [(x - o[0], z - o[2]) for x, z in plan], y0 - o[1], y1 - o[1], ink, material, order(min(p[1] for p in plan), max(p[0] for p in plan), y1), role=role, **kw)


def block(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, r=0, role="body", **kw):
    """📦️ A box between two positions ahead, up and across, its upright edges cut round by r."""
    level(f, id, bone, soft(x0, x1, z0, z1, r), y0, y1, ink, material, role, **kw)


def side(f, id, bone, outline, z0, z1, ink, material, role="body", **kw):
    """🪧️ An outline (ahead, up) pushed across from z0 to z1."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(p[0] for p in outline), max(p[1] for p in outline)), role=role, **kw)


def end(f, id, bone, outline, x0, x1, ink, material, role="body", **kw):
    """🚪️ An outline (left, up) pushed ahead from x0 to x1."""
    o = f.rest[bone]["o"]
    z = order(min(p[0] for p in outline), x1, max(p[1] for p in outline))
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, z, role, **kw), "kind": "poly", "points": kit.pts([(y - o[1], w - o[2]) for w, y in outline], kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": kit.r5(x0 - o[0]), "z1": kit.r5(x1 - o[0])}})
    f.plate(id, bone, "yz", [(y, w) for w, y in outline], x0, x1, ink, material, role)


def bead(f, id, bone, x, y, z, r, ink, material, **kw):
    """🔮️ A ball corner."""
    f.orb(id, bone, (x, y, z), (r, r, r), ink, material, order(z - r, x + r, y + r), **kw)


def corners(f, name, bone, xs, y, zs, r, **kw):
    """🎱️ The four ball corners of one level of a case."""
    for i, x in enumerate(xs):
        for j, z in enumerate(zs):
            bead(f, f"{name}-{'rf'[i]}{'rl'[j]}", bone, x, y, z, r, BB, ZINC, **kw)


def cell(unit, a, b, w, h):
    """🔢️ A sign drawn in a unit cell, set at (a, b) with width w and height h."""
    return [(a + u * w, b + v * h) for u, v in unit]


def flip(unit):
    """🪞️ The mirrored sign of a unit cell."""
    return [(1 - u, v) for u, v in reversed(unit)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.16)
    zero = [(.43, 0), (.24, 0), (.07, .09), (0, .25), (0, .75), (.07, .91), (.24, 1), (.43, 1), (.43, .82), (.34, .8), (.28, .7), (.28, .3), (.34, .2), (.43, .18)]
    seven = [(0, 1), (1, 1), (1, .82), (.56, 0), (.22, 0), (.66, .8), (0, .8)]
    one = [(.3, 0), (.64, 0), (.64, 1), (.4, 1), (.1, .82), (.1, .64), (.3, .73)]
    two = [(0, .7), (.06, .88), (.24, 1), (.74, 1), (.94, .88), (1, .72), (.94, .56), (.44, .2), (1, .2), (1, 0), (0, 0), (0, .17), (.64, .62), (.7, .72), (.63, .81), (.38, .81), (.3, .7)]
    three = [(0, .84), (.2, 1), (.72, 1), (.96, .88), (.96, .64), (.82, .51), (1, .38), (1, .14), (.74, 0), (.2, 0), (0, .16), (.14, .29), (.32, .19), (.6, .19), (.7, .29), (.6, .41), (.34, .41), (.34, .6), (.56, .6), (.66, .7), (.58, .81), (.32, .81), (.14, .71)]
    tie = [(-1, .92), (-.84, 1), (-.24, .34), (.24, .34), (.84, 1), (1, .92), (1, -.92), (.84, -1), (.24, -.34), (-.24, -.34), (-.84, -1), (-1, -.92)]
    arrow = [(.5, 1), (1, .58), (.68, .58), (.68, 0), (.32, 0), (.32, .58), (0, .58)]

    block(f, "a-base-frame", "trunk", -.602, .602, .126, .574, -.302, .302, MU, ALU, .012)
    block(f, "a-joint", "trunk", -.597, .597, .574, .583, -.297, .297, BB, ALU, .012)
    block(f, "a-lid-frame", "trunk", -.602, .602, .583, .73, -.302, .302, MU, ALU, .012)
    for s, m in SIDES:
        side(f, f"a-base-panel-{s}", "trunk", soft(-.562, .562, .168, .538, .036), *sorted((m * .299, m * .305)), TE, PLY)
        side(f, f"a-lid-panel-{s}", "trunk", soft(-.562, .562, .613, .698, .026), *sorted((m * .299, m * .305)), TE, PLY)
    for n, m in (("f", 1), ("b", -1)):
        end(f, f"a-base-panel-{n}", "trunk", soft(-.262, .262, .168, .538, .036), *sorted((m * .599, m * .605)), TE, PLY)
        end(f, f"a-lid-panel-{n}", "trunk", soft(-.262, .262, .613, .698, .026), *sorted((m * .599, m * .605)), TE, PLY)
    block(f, "a-top-panel", "trunk", -.562, .562, .728, .7325, -.262, .262, TE, PLY, .036)
    corners(f, "a-ball-bottom", "trunk", (-.581, .581), .147, (-.281, .281), .03)
    corners(f, "a-ball-top", "trunk", (-.581, .581), .709, (-.281, .281), .03)
    for i, x in enumerate((-.33, .33)):
        side(f, f"a-latch-{i + 1}-dish", "trunk", soft(x - .086, x + .086, .501, .628, .022), -.31, -.3, BB, ZINC)
        side(f, f"a-latch-{i + 1}-wing", "trunk", [(x + u * .062, .54 + v * .027) for u, v in tie], -.316, -.309, CR, ZINC, role="detail")
        side(f, f"a-latch-{i + 1}-hook", "trunk", [(x - .012, .556), (x + .012, .556), (x + .03, .616), (x - .03, .616)], -.314, -.309, MU, ZINC)
    for n, m in (("f", 1), ("b", -1)):
        for s, z in (("r", -.14), ("l", .14)):
            end(f, f"a-handle-{n}{s}-dish", "trunk", soft(z - .075, z + .075, .3455, .4505, .026), *sorted((m * .6, m * .609)), BB, ZINC)
            end(f, f"a-handle-{n}{s}-grip", "trunk", [(z - .056, .392), (z - .044, .372), (z + .044, .372), (z + .056, .392), (z + .056, .414), (z + .04, .414), (z + .034, .394), (z - .034, .394), (z - .04, .414), (z - .056, .414)], *sorted((m * .608, m * .616)), MU, GRIP)
    for i, x in enumerate((-.42, 0, .42)):
        block(f, f"a-hinge-{i + 1}", "trunk", x - .035, x + .035, .568, .588, .3, .316, BB, ZINC)
    side(f, "a-stencil-0a", "trunk", cell(zero, -.13, .27, .1, .16), -.3075, -.303, CR, PAINT, role="detail")
    side(f, "a-stencil-0b", "trunk", cell(flip(zero), -.13, .27, .1, .16), -.3075, -.303, CR, PAINT, role="detail")
    side(f, "a-stencil-7", "trunk", cell(seven, 0, .27, .1, .16), -.3075, -.303, CR, PAINT, role="detail")
    for i, x in enumerate((.42, .49)):
        side(f, f"a-arrow-{i + 1}", "trunk", cell(arrow, x, .29, .054, .14), -.3075, -.303, CR, PAINT, role="detail")
    end(f, "a-arrow-end", "trunk", cell(arrow, -.027, .32, .054, .14), .603, .6075, CR, PAINT, role="detail")
    side(f, "a-label-ghost", "trunk", [(-.53, .228), (-.4, .222), (-.396, .318), (-.526, .324)], -.307, -.303, MU, TAPE)
    side(f, "a-label-rest", "trunk", [(-.528, .276), (-.49, .284), (-.462, .272), (-.446, .32), (-.526, .324)], -.3085, -.305, CR, TAPE, role="detail")
    side(f, "a-lid-tape", "trunk", [(-.17, .632), (-.03, .64), (-.034, .682), (-.174, .674)], -.307, -.303, OR, TAPE)
    side(f, "a-scratch-long", "trunk", [(-.36, .196), (-.1, .206), (.24, .222), (-.1, .218)], -.307, -.303, CR, PLY)
    side(f, "a-scratch-short", "trunk", [(.17, .47), (.25, .508), (.3, .512), (.24, .519)], -.307, -.303, CR, PLY)
    end(f, "a-scratch-end", "trunk", [(-.23, .212), (-.06, .238), (.12, .222), (-.06, .252)], .603, .607, CR, PLY)
    for i, (x, w) in enumerate([(-.47, .07), (-.24, .045), (-.05, .085), (.2, .05), (.4, .075)]):
        side(f, f"a-scuff-{i + 1}", "trunk", [(x, .138), (x + w, .134), (x + w * .7, .15)], -.305, -.301, BB, ALU)
    block(f, "a-top-tape", "trunk", .062, .15, .731, .7345, -.115, -.065, CR, TAPE, role="detail")

    for n, x in ENDS:
        wheels, axle = f"wheels-{n}", x - .035
        for s, m in SIDES:
            z, spare = m * .22, n == "rear" and s == "r"
            f.stack(f"castor-{n}-{s}-crown", "trunk", [(.103, x - .004, .034, .024, 4), (.114, x, .04, .034, 4), (.122, x, .0525, .0425, 8), (.128, x, .0525, .0425, 8)], OR, ZINC, order(z - .0425, x + .0525, .128), zc=z)
            for c, d in (("r", -1), ("l", 1)):
                side(f, f"castor-{n}-{s}-cheek-{c}", "trunk", [(x + .036, .11), (x + .016, .086), (axle + .013, .045), (axle + .006, .036), (axle - .006, .036), (axle - .013, .045), (axle - .016, .076), (x - .045, .1), (x - .045, .11)], *sorted((z + d * .0185, z + d * .0235)), OR, ZINC)
            f.wheel(f"wheel-{n}-{s}", wheels, .05, 0, z - .016, z + .016, MU if spare else BB, SPARE if spare else WHEEL, order(z - .016, axle + .05, .1), n=28)
            side(f, f"wheel-{n}-{s}-hub", wheels, [(axle + .036 * math.cos(math.radians(a)), .05 + .036 * math.sin(math.radians(a))) for a in (78, 102, 198, 222, 318, 342)], z - .0178, z + .0178, BB if spare else CR, SPARE if spare else WHEEL)
            if n == "front":
                side(f, f"castor-{n}-{s}-brake", "trunk", [(x + .03, .102), (x + .066, .092), (x + .072, .1), (x + .034, .116)], z - .016, z + .016, MU, ZINC)

    block(f, "b-base-frame", "case-b", -.572, .032, .7365, 1.0345, -.252, .252, MU, ALU, .012)
    block(f, "b-joint", "case-b", -.567, .027, 1.0345, 1.0425, -.247, .247, BB, ALU, .012)
    block(f, "b-lid-frame", "case-b", -.572, .032, 1.0425, 1.1405, -.252, .252, MU, ALU, .012)
    for s, m in SIDES:
        side(f, f"b-base-panel-{s}", "case-b", soft(-.536, -.004, .774, 1.002, .032), *sorted((m * .249, m * .255)), OR, PLY)
        side(f, f"b-lid-panel-{s}", "case-b", soft(-.536, -.004, 1.066, 1.112, .018), *sorted((m * .249, m * .255)), OR, PLY)
    for n, a, b in (("f", .029, .035), ("b", -.575, -.569)):
        end(f, f"b-base-panel-{n}", "case-b", soft(-.216, .216, .774, 1.002, .032), a, b, OR, PLY)
        end(f, f"b-lid-panel-{n}", "case-b", soft(-.216, .216, 1.066, 1.112, .018), a, b, OR, PLY)
    block(f, "b-top-panel", "case-b", -.536, -.004, 1.139, 1.1435, -.216, .216, OR, PLY, .032)
    corners(f, "b-ball-bottom", "case-b", (-.552, .012), .7565, (-.232, .232), .0285)
    corners(f, "b-ball-top", "case-b", (-.552, .012), 1.121, (-.232, .232), .0285)
    for i, x in enumerate((-.42, -.12)):
        side(f, f"b-latch-{i + 1}-dish", "case-b", soft(x - .054, x + .054, .9775, 1.0795, .018), -.259, -.25, BB, ZINC)
        side(f, f"b-latch-{i + 1}-wing", "case-b", [(x + u * .041, 1.007 + v * .02) for u, v in tie], -.266, -.258, CR, ZINC, role="detail")
        side(f, f"b-latch-{i + 1}-hook", "case-b", [(x - .009, 1.02), (x + .009, 1.02), (x + .02, 1.069), (x - .02, 1.069)], -.264, -.258, MU, ZINC)
        block(f, f"b-hinge-{i + 1}", "case-b", x - .035, x + .035, 1.0285, 1.0485, .25, .266, BB, ZINC)
    for n, m, x in (("f", 1, .03), ("b", -1, -.57)):
        end(f, f"b-handle-{n}-dish", "case-b", soft(-.075, .075, .836, .941, .026), *sorted((x, x + m * .009)), BB, ZINC)
        end(f, f"b-handle-{n}-grip", "case-b", [(-.056, .8825), (-.044, .8625), (.044, .8625), (.056, .8825), (.056, .9045), (.04, .9045), (.034, .8845), (-.034, .8845), (-.04, .9045), (-.056, .9045)], *sorted((x + m * .008, x + m * .016)), MU, GRIP)
    side(f, "b-stencil-1", "case-b", cell(one, -.362, .816, .078, .13), -.2575, -.253, CR, PAINT, role="detail")
    side(f, "b-stencil-2", "case-b", cell(two, -.268, .816, .086, .13), -.2575, -.253, CR, PAINT, role="detail")
    side(f, "b-scratch", "case-b", [(-.51, .944), (-.44, .97), (-.4, .974), (-.45, .982)], -.257, -.253, CR, PLY)
    side(f, "b-label-ghost", "case-b", [(-.32, 1.07), (-.22, 1.074), (-.222, 1.108), (-.322, 1.104)], -.257, -.253, TE, TAPE)
    level(f, "b-tape-a", "case-b", [(-.41, -.118), (-.19, -.09), (-.196, -.042), (-.416, -.07)], 1.142, 1.1455, CR, TAPE, role="detail")
    level(f, "b-tape-b", "case-b", [(-.342, -.18), (-.29, -.176), (-.302, .03), (-.354, .026)], 1.143, 1.147, CR, TAPE, role="detail")
    level(f, "b-top-label", "case-b", [(-.19, .06), (-.06, .052), (-.054, .144), (-.184, .152)], 1.142, 1.1455, TE, TAPE)
    level(f, "b-top-scratch", "case-b", [(-.5, .11), (-.38, .162), (-.27, .172), (-.38, .176)], 1.142, 1.145, CR, PLY)

    block(f, "c-floor", "case-c", .168, .572, .7365, .7665, -.272, .272, MU, ALU, .012)
    for s, a, b in (("r", -.27, -.259), ("l", .259, .27)):
        block(f, f"c-wall-{s}", "case-c", .17, .57, .7665, .8865, a, b, BB, PLY)
        block(f, f"c-rim-{s}", "case-c", .168, .572, .8865, .9075, min(a, a - .002 if a < 0 else a), max(b, b + .002 if b > 0 else b), MU, ALU)
    for n, a, b, a2, b2 in (("b", .17, .181, .168, .181), ("f", .559, .57, .559, .572)):
        block(f, f"c-wall-{n}", "case-c", a, b, .7665, .8865, -.259, .259, BB, PLY)
        block(f, f"c-rim-{n}", "case-c", a2, b2, .8865, .9075, -.259, .259, MU, ALU)
    for i, (x, dx) in enumerate(((.168, 1), (.572, -1))):
        for j, (z, dz) in enumerate(((-.272, 1), (.272, -1))):
            level(f, f"c-post-{'bf'[i]}{'rl'[j]}", "case-c", [(x, z), (x + dx * .032, z), (x + dx * .032, z + dz * .004), (x + dx * .004, z + dz * .004), (x + dx * .004, z + dz * .032), (x, z + dz * .032)], .7665, .8865, MU, ALU)
            level(f, f"lid-post-{'bf'[i]}{'rl'[j]}", "lid-c", [(x, z), (x + dx * .032, z), (x + dx * .032, z + dz * .004), (x + dx * .004, z + dz * .004), (x + dx * .004, z + dz * .032), (x, z + dz * .032)], .9305, .9625, MU, ALU)
    block(f, "c-foam", "case-c", .181, .559, .7665, .786, -.259, .259, TE, FOAM)
    level(f, "c-foam-pressed", "case-c", blob([(.24, -.2), (.4, -.215), (.505, -.13), (.49, 0), (.415, .06), (.44, .15), (.38, .212), (.28, .195), (.262, .1), (.3, .02), (.225, -.08)], 6), .785, .7885, OR, FOAM)
    corners(f, "c-ball-bottom", "case-c", (.186, .554), .7555, (-.254, .254), .0275)
    for i, z in enumerate((-.15, .15)):
        end(f, f"c-latch-{i + 1}-dish", "case-c", soft(z - .054, z + .054, .8475, .9075, .016), .57, .579, OR, ZINC)
        end(f, f"c-latch-{i + 1}-wing", "case-c", [(z + u * .041, .8785 + v * .02) for u, v in tie], .578, .586, CR, ZINC, role="detail")
        end(f, f"lid-keeper-{i + 1}", "lid-c", soft(z - .054, z + .054, .9095, .9495, .014), .57, .578, OR, ZINC)
        end(f, f"lid-hook-{i + 1}", "lid-c", [(z - .009, .9095), (z + .009, .9095), (z + .02, .94), (z - .02, .94)], .577, .582, MU, ZINC)
        block(f, f"c-hinge-{i + 1}", "case-c", .154, .17, .9005, .9165, z * 1.133 - .035, z * 1.133 + .035, BB, ZINC)
    for s, m in SIDES:
        side(f, f"c-handle-{s}-dish", "case-c", soft(.295, .445, .771, .876, .026), *sorted((m * .27, m * .279)), OR, ZINC)
        side(f, f"c-handle-{s}-grip", "case-c", [(.314, .8175), (.326, .7975), (.414, .7975), (.426, .8175), (.426, .8395), (.41, .8395), (.404, .8195), (.336, .8195), (.33, .8395), (.314, .8395)], *sorted((m * .278, m * .286)), CR, GRIP, role="detail")
    end(f, "c-stencil-0a", "case-c", cell(zero, -.062, .777, .054, .084), .57, .575, CR, PAINT, role="detail")
    end(f, "c-stencil-0b", "case-c", cell(flip(zero), -.062, .777, .054, .084), .57, .575, CR, PAINT, role="detail")
    end(f, "c-stencil-3", "case-c", cell(three, .01, .777, .054, .084), .57, .575, CR, PAINT, role="detail")
    for s, a, b in (("r", -.27, -.259), ("l", .259, .27)):
        block(f, f"lid-wall-{s}", "lid-c", .17, .57, .9305, .9625, a, b, BB, PLY)
        block(f, f"lid-rim-{s}", "lid-c", .168, .572, .9095, .9305, a - (.002 if a < 0 else 0), b + (.002 if b > 0 else 0), MU, ALU)
    for n, a, b, a2, b2 in (("b", .17, .181, .168, .181), ("f", .559, .57, .559, .572)):
        block(f, f"lid-wall-{n}", "lid-c", a, b, .9305, .9625, -.259, .259, BB, PLY)
        block(f, f"lid-rim-{n}", "lid-c", a2, b2, .9095, .9305, -.259, .259, MU, ALU)
    block(f, "lid-foam", "lid-c", .181, .559, .946, .9625, -.259, .259, TE, FOAM)
    block(f, "lid-top-frame", "lid-c", .168, .572, .9625, .9905, -.272, .272, MU, ALU, .012)
    block(f, "lid-top-panel", "lid-c", .204, .536, .989, .9925, -.236, .236, BB, PLY, .032)
    corners(f, "lid-ball-top", "lid-c", (.186, .554), .9725, (-.254, .254), .0265)
    level(f, "lid-label", "lid-c", [(.25, .03), (.37, .022), (.376, .15), (.256, .158)], .991, .9945, CR, TAPE, role="detail")
    level(f, "lid-scratch", "lid-c", [(.24, -.19), (.4, -.12), (.5, -.105), (.4, -.106)], .991, .994, MU, PLY)
    drawn = decisions(
        ("Three packed boxes as a colour-block print: a teal trunk, a burnt-orange case behind and a small brown-black case ahead, all in one mustard frame with round-cornered panels, a dark slit between the two bands of each lid joint and a brown-black ball on every corner. Cream bow ties sit on dark latch dishes, cream stencil numbers 07, 12 and 03 on the faces.", "Drei gepackte Kisten als Farbflächendruck: eine petrolfarbene Truhe, dahinter ein gebranntoranges und davor ein kleines braunschwarzes Case, alle im gleichen senfgelben Rahmen mit rundeckigen Feldern, dunklem Schlitz zwischen den zwei Bändern jeder Deckelfuge und braunschwarzer Kugel an jeder Ecke. Cremefarbene Fliegen sitzen auf dunklen Verschlussschalen, cremefarbene Schablonenzahlen 07, 12 und 03 auf den Flächen."),
        ("Envelope 1.232 x 0.632 x 1.15 m as built. The frame is widened inwards from 28 to about 40 mm, the ball corners from 52 to 53 to 60 mm, the numbers from 100 to 130 mm and from 120 to 160 mm; panels stand 3 mm proud of the frame instead of 2 mm behind it.", "Hüllmass 1,232 x 0,632 x 1,15 m wie gebaut. Der Rahmen ist nach innen von 28 auf rund 40 mm verbreitert, die Kugelecken von 52 auf 53 bis 60 mm, die Zahlen von 100 auf 130 mm und von 120 auf 160 mm; die Felder stehen 3 mm vor dem Rahmen statt 2 mm dahinter."),
        ("Angle, flange and lid profile of an edge are one mustard frame, plate and swivel head of a castor one flared crown; the butterfly latch is a dish, a bow tie and a wedge-shaped hook. The replaced wheel is mustard with a dark hub, the others are dark with a cream three-cornered hub that shows the turning.", "Winkel, Flansch und Deckelprofil einer Kante sind ein senfgelber Rahmen, Platte und Drehkopf einer Rolle eine ausgestellte Krone; der Butterfly-Verschluss ist Schale, Fliege und keilförmiger Haken. Das ersetzte Rad ist senfgelb mit dunkler Nabe, die übrigen sind dunkel mit cremefarbener dreieckiger Nabe, die das Drehen zeigt."),
        ("Rivets, axle bolts, the hexagon grain of the film and most of the small scratches.", "Nieten, Achsbolzen, die Wabenprägung des Films und die meisten kleinen Kratzer."))
    modelled = decisions(
        ("The print in the round: unlit solids in five inks. The small case is hollow, with four walls, rim, floor and foam in base and lid, so that it opens.", "Der Druck als Körper: unbeleuchtete Volumen in fünf Farben. Das kleine Case ist hohl, mit vier Wänden, Rand, Boden und Schaum in Unterteil und Deckel, damit es sich öffnet."),
        ("Trunk and upper case are closed blocks of frame, slit and panels; walls of the small case 11 mm, foam 20 and 16 mm, corner angles 32 mm.", "Truhe und oberes Case sind geschlossene Blöcke aus Rahmen, Schlitz und Feldern; Wände des kleinen Cases 11 mm, Schaum 20 und 16 mm, Eckwinkel 32 mm."),
        ("Numbers, labels, tape and scratches are plates 2 to 4 mm proud; ball corners are full balls.", "Zahlen, Etiketten, Klebeband und Kratzer sind 2 bis 4 mm starke Platten; die Kugelecken sind volle Kugeln."),
        ("The inside of the two closed cases, rivets and axle bolts.", "Das Innere der zwei geschlossenen Cases, Nieten und Achsbolzen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.12)
    zero = [(.42, 0), (.2, 0), (0, .16), (0, .84), (.2, 1), (.42, 1), (.42, .78), (.33, .7), (.33, .3), (.42, .22)]
    seven = [(0, 1), (1, 1), (1, .76), (.58, 0), (.16, 0), (.56, .74), (0, .74)]
    one = [(.3, 0), (.72, 0), (.72, 1), (.4, 1), (.06, .78), (.06, .56), (.3, .66)]
    two = [(0, .66), (.18, 1), (.8, 1), (1, .8), (1, .58), (.56, .25), (1, .25), (1, 0), (0, 0), (0, .22), (.62, .66), (.55, .76), (.4, .76), (.34, .66)]
    three = [(0, .8), (.2, 1), (.8, 1), (1, .84), (1, .62), (.86, .5), (1, .38), (1, .16), (.8, 0), (.2, 0), (0, .2), (.2, .36), (.4, .24), (.62, .3), (.56, .4), (.3, .4), (.3, .6), (.56, .6), (.62, .7), (.4, .76), (.2, .64)]
    tie = [(-1, 1), (-.26, .36), (.26, .36), (1, 1), (1, -1), (.26, -.36), (-.26, -.36), (-1, -1)]

    block(f, "a-base-frame", "trunk", -.603, .603, .127, .57, -.303, .303, MU, ALU, .014)
    block(f, "a-joint", "trunk", -.596, .596, .57, .586, -.296, .296, BB, ALU, .014)
    block(f, "a-lid-frame", "trunk", -.603, .603, .586, .731, -.303, .303, MU, ALU, .014)
    for s, m in SIDES:
        side(f, f"a-base-panel-{s}", "trunk", soft(-.55, .55, .18, .524, .045), *sorted((m * .298, m * .308)), TE, PLY)
        side(f, f"a-lid-panel-{s}", "trunk", soft(-.55, .55, .622, .69, .026), *sorted((m * .298, m * .308)), TE, PLY)
    for n, m in (("f", 1), ("b", -1)):
        end(f, f"a-base-panel-{n}", "trunk", soft(-.25, .25, .18, .524, .045), *sorted((m * .598, m * .608)), TE, PLY)
        end(f, f"a-lid-panel-{n}", "trunk", soft(-.25, .25, .622, .69, .026), *sorted((m * .598, m * .608)), TE, PLY)
        for s, z in (("r", -.14), ("l", .14)):
            end(f, f"a-handle-{n}{s}", "trunk", soft(z - .078, z + .078, .342, .454, .03), *sorted((m * .604, m * .612)), BB, ZINC)
            if n == "f":
                end(f, f"a-grip-{n}{s}", "trunk", [(z - .054, .394), (z - .036, .366), (z + .036, .366), (z + .054, .394)], .611, .615, MU, GRIP)
    block(f, "a-top-panel", "trunk", -.55, .55, .729, .735, -.25, .25, TE, PLY, .045)
    corners(f, "a-ball-bottom", "trunk", (-.575, .575), .153, (-.275, .275), .036, steps=6)
    corners(f, "a-ball-top", "trunk", (-.575, .575), .702, (-.275, .275), .036, steps=6)
    for i, x in enumerate((-.33, .33)):
        side(f, f"a-latch-{i + 1}-dish", "trunk", soft(x - .09, x + .09, .496, .632, .03), -.312, -.3, BB, ZINC)
        side(f, f"a-latch-{i + 1}-wing", "trunk", [(x + u * .066, .562 + v * .044) for u, v in tie], -.316, -.311, CR, ZINC, role="detail")
    side(f, "a-stencil-0a", "trunk", cell(zero, -.16, .246, .13, .2), -.311, -.304, CR, PAINT, role="detail")
    side(f, "a-stencil-0b", "trunk", cell(flip(zero), -.16, .246, .13, .2), -.311, -.304, CR, PAINT, role="detail")
    side(f, "a-stencil-7", "trunk", cell(seven, .01, .246, .13, .2), -.311, -.304, CR, PAINT, role="detail")
    side(f, "a-label", "trunk", [(-.51, .23), (-.37, .222), (-.364, .33), (-.504, .338)], -.311, -.304, MU, TAPE)
    side(f, "a-scratch", "trunk", [(.2, .212), (.36, .228), (.5, .262), (.36, .252)], -.31, -.304, CR, PLY)

    for n, x in ENDS:
        wheels, axle = f"wheels-{n}", x - .035
        for s, m in SIDES:
            z, spare = m * .22, n == "rear" and s == "r"
            side(f, f"castor-{n}-{s}-fork", "trunk", [(x + .045, .127), (x + .038, .1), (axle + .018, .064), (axle - .018, .064), (x - .05, .1), (x - .05, .127)], z - .028, z + .028, OR, ZINC)
            f.wheel(f"wheel-{n}-{s}", wheels, .05, 0, z - .018, z + .018, MU if spare else BB, SPARE if spare else WHEEL, order(z - .018, axle + .05, .1), n=22)
            side(f, f"wheel-{n}-{s}-hub", wheels, [(axle + .03 * math.cos(math.radians(a)), .05 + .03 * math.sin(math.radians(a))) for a in (90, 210, 330)], z - .022, z + .022, BB if spare else CR, SPARE if spare else WHEEL)

    block(f, "b-base-frame", "case-b", -.573, .033, .7355, 1.031, -.253, .253, MU, ALU, .014)
    block(f, "b-joint", "case-b", -.566, .026, 1.031, 1.046, -.246, .246, BB, ALU, .014)
    block(f, "b-lid-frame", "case-b", -.573, .033, 1.046, 1.1415, -.253, .253, MU, ALU, .014)
    for s, m in SIDES:
        side(f, f"b-base-panel-{s}", "case-b", soft(-.526, -.014, .784, .992, .04), *sorted((m * .248, m * .258)), OR, PLY)
        side(f, f"b-lid-panel-{s}", "case-b", soft(-.526, -.014, 1.074, 1.112, .015), *sorted((m * .248, m * .258)), OR, PLY)
    for n, a, b in (("f", .028, .038), ("b", -.578, -.568)):
        end(f, f"b-base-panel-{n}", "case-b", soft(-.206, .206, .784, .992, .04), a, b, OR, PLY)
        end(f, f"b-lid-panel-{n}", "case-b", soft(-.206, .206, 1.074, 1.112, .015), a, b, OR, PLY)
    end(f, "b-handle-f", "case-b", soft(-.078, .078, .832, .944, .03), .034, .044, BB, ZINC)
    end(f, "b-handle-b", "case-b", soft(-.078, .078, .832, .944, .03), -.584, -.574, BB, ZINC)
    block(f, "b-top-panel", "case-b", -.526, -.014, 1.139, 1.1445, -.206, .206, OR, PLY, .04)
    corners(f, "b-ball-bottom", "case-b", (-.546, .006), .7635, (-.226, .226), .035, steps=6)
    corners(f, "b-ball-top", "case-b", (-.546, .006), 1.1135, (-.226, .226), .035, steps=6)
    for i, x in enumerate((-.42, -.12)):
        side(f, f"b-latch-{i + 1}-dish", "case-b", soft(x - .062, x + .062, .972, 1.084, .024), -.262, -.25, BB, ZINC)
        side(f, f"b-latch-{i + 1}-wing", "case-b", [(x + u * .046, 1.028 + v * .036) for u, v in tie], -.266, -.261, CR, ZINC, role="detail")
    side(f, "b-stencil-1", "case-b", cell(one, -.374, .804, .09, .15), -.261, -.254, CR, PAINT, role="detail")
    side(f, "b-stencil-2", "case-b", cell(two, -.266, .804, .11, .15), -.261, -.254, CR, PAINT, role="detail")
    level(f, "b-tape", "case-b", [(-.43, -.12), (-.18, -.082), (-.188, -.026), (-.438, -.064)], 1.1425, 1.1485, CR, TAPE, role="detail")

    block(f, "c-floor", "case-c", .167, .573, .7355, .7705, -.273, .273, MU, ALU, .014)
    for s, a, b in (("r", -.27, -.25), ("l", .25, .27)):
        block(f, f"c-wall-{s}", "case-c", .17, .57, .7705, .8805, a, b, BB, PLY)
        block(f, f"c-rim-{s}", "case-c", .167, .573, .8805, .9065, a - (.003 if a < 0 else 0), b + (.003 if b > 0 else 0), MU, ALU)
        block(f, f"lid-wall-{s}", "lid-c", .17, .57, .9365, .9605, a, b, BB, PLY)
        block(f, f"lid-rim-{s}", "lid-c", .167, .573, .9105, .9365, a - (.003 if a < 0 else 0), b + (.003 if b > 0 else 0), MU, ALU)
    for n, a, b, a2, b2 in (("b", .17, .19, .167, .19), ("f", .55, .57, .55, .573)):
        block(f, f"c-wall-{n}", "case-c", a, b, .7705, .8805, -.25, .25, BB, PLY)
        block(f, f"c-rim-{n}", "case-c", a2, b2, .8805, .9065, -.25, .25, MU, ALU)
        block(f, f"lid-wall-{n}", "lid-c", a, b, .9365, .9605, -.25, .25, BB, PLY)
        block(f, f"lid-rim-{n}", "lid-c", a2, b2, .9105, .9365, -.25, .25, MU, ALU)
    for i, (x, dx) in enumerate(((.166, 1), (.574, -1))):
        for j, (z, dz) in enumerate(((-.274, 1), (.274, -1))):
            level(f, f"c-post-{'bf'[i]}{'rl'[j]}", "case-c", [(x, z), (x + dx * .036, z), (x + dx * .036, z + dz * .012), (x + dx * .012, z + dz * .036), (x, z + dz * .036)], .7705, .8805, MU, ALU)
    block(f, "c-foam", "case-c", .19, .55, .7705, .7925, -.25, .25, TE, FOAM)
    level(f, "c-foam-pressed", "case-c", blob([(.25, -.19), (.42, -.2), (.5, -.1), (.42, .03), (.44, .15), (.34, .2), (.26, .12), (.3, 0), (.23, -.09)], 4), .7915, .7965, OR, FOAM)
    corners(f, "c-ball-bottom", "case-c", (.192, .548), .7605, (-.248, .248), .033, steps=6)
    for i, z in enumerate((-.15, .15)):
        end(f, f"c-latch-{i + 1}-dish", "case-c", soft(z - .062, z + .062, .838, .9065, .02), .57, .58, OR, ZINC)
        end(f, f"c-latch-{i + 1}-wing", "case-c", [(z + u * .046, .873 + v * .024) for u, v in tie], .579, .585, CR, ZINC, role="detail")
    for s, m in SIDES:
        side(f, f"c-handle-{s}", "case-c", soft(.292, .448, .776, .874, .03), *sorted((m * .268, m * .282)), OR, ZINC)
    end(f, "c-stencil-0a", "case-c", cell(zero, -.078, .775, .072, .1), .57, .577, CR, PAINT, role="detail")
    end(f, "c-stencil-0b", "case-c", cell(flip(zero), -.078, .775, .072, .1), .57, .577, CR, PAINT, role="detail")
    end(f, "c-stencil-3", "case-c", cell(three, .01, .775, .072, .1), .57, .577, CR, PAINT, role="detail")
    block(f, "lid-foam", "lid-c", .19, .55, .944, .9605, -.25, .25, TE, FOAM)
    block(f, "lid-top-frame", "lid-c", .167, .573, .9605, .9915, -.273, .273, MU, ALU, .014)
    block(f, "lid-top-panel", "lid-c", .212, .528, .99, .9945, -.228, .228, BB, PLY, .04)
    corners(f, "lid-ball-top", "lid-c", (.192, .548), .9665, (-.248, .248), .032, steps=6)
    level(f, "lid-label", "lid-c", [(.25, .02), (.39, .01), (.396, .15), (.256, .16)], .9935, .9975, CR, TAPE, role="detail")
    drawn = decisions(
        ("The poster: teal, burnt-orange and brown-black box in one mustard frame, dark joint slit, brown-black balls, large cream bow ties across the joints and block numbers 07, 12 and 03.", "Das Plakat: petrolfarbene, gebranntorange und braunschwarze Kiste in einem senfgelben Rahmen, dunkler Fugenschlitz, braunschwarze Kugeln, grosse cremefarbene Fliegen quer über den Fugen und Blockzahlen 07, 12 und 03."),
        ("Envelope 1.23 x 0.632 x 1.15 m. The frame is about 50 mm wide instead of 28 mm, the joint slit 15 mm, the balls 64 to 72 mm instead of 52 mm, the numbers 100 to 200 mm high, the walls of the small case 20 mm instead of 9 mm; everything is thickened inwards.", "Hüllmass 1,23 x 0,632 x 1,15 m. Der Rahmen ist rund 50 mm breit statt 28 mm, der Fugenschlitz 15 mm, die Kugeln 64 bis 72 mm statt 52 mm, die Zahlen 100 bis 200 mm hoch, die Wände des kleinen Cases 20 mm statt 9 mm; alles ist nach innen verdickt."),
        ("Against 1:50: the bow tie carries the whole latch and moves onto the joint, crown and cheeks of a castor are one wedge-shaped fork, the lid of the small case has no corner angles; one label, one scratch, one tape strip and the mustard replacement wheel stand for the wear.", "Gegenüber 1:50: die Fliege trägt den ganzen Verschluss und rückt auf die Fuge, Krone und Wangen einer Rolle sind eine keilförmige Gabel, der Deckel des kleinen Cases hat keine Eckwinkel; ein Etikett, ein Kratzer, ein Klebestreifen und das senfgelbe Ersatzrad stehen für die Abnutzung."),
        ("Hooks, hinges, brakes, arrows, scuffs, keepers and the grips other than those of the trunk front.", "Haken, Scharniere, Bremsen, Pfeile, Schrammen, Schliesskappen und die Griffbügel ausser denen der Truhenstirn."))
    modelled = decisions(
        ("The poster in the round: unlit solids; the small case is hollow in base and lid.", "Das Plakat als Körper: unbeleuchtete Volumen; das kleine Case ist in Unterteil und Deckel hohl."),
        ("Two closed blocks with proud panels, one shell of 20 mm walls with a rim of 26 mm, forks 56 mm and wheels 36 mm wide.", "Zwei geschlossene Blöcke mit vorstehenden Feldern, eine Schale aus 20-mm-Wänden mit 26 mm hohem Rand, Gabeln 56 mm und Räder 36 mm breit."),
        ("Panels, dishes and numbers stand 3 to 13 mm proud; forks are full wedges over the wheels.", "Felder, Schalen und Zahlen stehen 3 bis 13 mm vor; die Gabeln sind volle Keile über den Rädern."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    block(f, "a-frame", "trunk", -.6, .6, .128, .731, -.3, .3, MU, ALU)
    block(f, "a-base-belt", "trunk", -.603, .603, .184, .53, -.303, .303, TE, PLY)
    block(f, "a-joint", "trunk", -.6025, .6025, .566, .59, -.3025, .3025, BB, ALU)
    block(f, "a-lid-belt", "trunk", -.603, .603, .626, .682, -.303, .303, TE, PLY)
    block(f, "a-top-panel", "trunk", -.54, .54, .729, .737, -.24, .24, TE, PLY)
    corners(f, "a-ball-bottom", "trunk", (-.569, .569), .159, (-.269, .269), .042, steps=5)
    corners(f, "a-ball-top", "trunk", (-.569, .569), .697, (-.269, .269), .042, steps=5)
    for i, x in enumerate((-.33, .33)):
        side(f, f"a-latch-{i + 1}-dish", "trunk", soft(x - .1, x + .1, .478, .648, 0), -.309, -.3, BB, ZINC)
        side(f, f"a-latch-{i + 1}-wing", "trunk", [(x - .072, .62), (x, .584), (x + .072, .62), (x + .072, .506), (x, .542), (x - .072, .506)], -.313, -.308, CR, ZINC, role="detail")
    for s, z in (("r", -.14), ("l", .14)):
        end(f, f"a-handle-f{s}", "trunk", soft(z - .08, z + .08, .33, .45, 0), .6, .609, BB, ZINC)
        end(f, f"a-handle-b{s}", "trunk", soft(z - .08, z + .08, .33, .45, 0), -.609, -.6, BB, ZINC)
    side(f, "a-stencil-0a", "trunk", [(-.12, .23), (-.2, .23), (-.2, .45), (-.12, .45), (-.12, .4), (-.145, .4), (-.145, .28), (-.12, .28)], -.309, -.302, CR, PAINT, role="detail")
    side(f, "a-stencil-0b", "trunk", [(-.1, .23), (-.1, .28), (-.075, .28), (-.075, .4), (-.1, .4), (-.1, .45), (-.02, .45), (-.02, .23)], -.309, -.302, CR, PAINT, role="detail")
    side(f, "a-stencil-7", "trunk", [(.03, .45), (.19, .45), (.19, .4), (.12, .23), (.055, .23), (.12, .395), (.03, .395)], -.309, -.302, CR, PAINT, role="detail")
    for n, x in ENDS:
        wheels, axle = f"wheels-{n}", x - .035
        for s, m in SIDES:
            z, spare = m * .22, n == "rear" and s == "r"
            side(f, f"castor-{n}-{s}-fork", "trunk", [(x + .045, .128), (x + .02, .082), (x - .05, .082), (x - .05, .128)], z - .042, z + .042, OR, ZINC)
            f.wheel(f"wheel-{n}-{s}", wheels, .05, 0, z - .02, z + .02, MU if spare else BB, SPARE if spare else WHEEL, order(z - .02, axle + .05, .1), n=14)
    block(f, "b-frame", "case-b", -.57, .03, .7355, 1.1415, -.25, .25, MU, ALU)
    block(f, "b-base-belt", "case-b", -.573, .033, .79, .994, -.253, .253, OR, PLY)
    block(f, "b-joint", "case-b", -.5725, .0325, 1.026, 1.05, -.2525, .2525, BB, ALU)
    block(f, "b-lid-belt", "case-b", -.573, .033, 1.076, 1.106, -.253, .253, OR, PLY)
    block(f, "b-top-panel", "case-b", -.512, -.028, 1.139, 1.1465, -.192, .192, OR, PLY)
    corners(f, "b-ball-bottom", "case-b", (-.54, 0), .7685, (-.22, .22), .04, steps=5)
    corners(f, "b-ball-top", "case-b", (-.54, 0), 1.1085, (-.22, .22), .04, steps=5)
    for i, x in enumerate((-.42, -.12)):
        side(f, f"b-latch-{i + 1}", "case-b", [(x - .072, 1.092), (x, 1.06), (x + .072, 1.092), (x + .072, .966), (x, .998), (x - .072, .966)], -.258, -.25, CR, ZINC, role="detail")
    block(f, "c-floor", "case-c", .167, .573, .7355, .7805, -.273, .273, MU, ALU)
    for s, a, b in (("r", -.27, -.234), ("l", .234, .27)):
        block(f, f"c-wall-{s}", "case-c", .17, .57, .7805, .8705, a, b, BB, PLY)
        block(f, f"c-rim-{s}", "case-c", .167, .573, .8705, .9065, a - (.003 if a < 0 else 0), b + (.003 if b > 0 else 0), MU, ALU)
        block(f, f"lid-wall-{s}", "lid-c", .17, .57, .9105, .9505, a, b, BB, PLY)
    for n, a, b, a2, b2 in (("b", .17, .206, .167, .206), ("f", .534, .57, .534, .573)):
        block(f, f"c-wall-{n}", "case-c", a, b, .7805, .8705, -.234, .234, BB, PLY)
        block(f, f"c-rim-{n}", "case-c", a2, b2, .8705, .9065, -.234, .234, MU, ALU)
        block(f, f"lid-wall-{n}", "lid-c", a, b, .9105, .9505, -.234, .234, BB, PLY)
    block(f, "c-foam", "case-c", .206, .534, .7805, .81, -.234, .234, TE, FOAM)
    corners(f, "c-ball-bottom", "case-c", (.2, .54), .7685, (-.24, .24), .04, steps=5)
    for i, z in enumerate((-.15, .15)):
        end(f, f"c-latch-{i + 1}", "case-c", [(z - .066, .904), (z, .884), (z + .066, .904), (z + .066, .822), (z, .842), (z - .066, .822)], .57, .577, CR, ZINC, role="detail")
    side(f, "c-handle", "case-c", soft(.29, .45, .786, .866, 0), -.277, -.268, OR, ZINC)
    block(f, "lid-foam", "lid-c", .206, .534, .93, .9505, -.234, .234, TE, FOAM)
    block(f, "lid-top-frame", "lid-c", .167, .573, .9505, .9915, -.273, .273, MU, ALU)
    block(f, "lid-top-panel", "lid-c", .224, .516, .99, .9965, -.216, .216, BB, PLY)
    corners(f, "lid-ball-top", "lid-c", (.199, .541), .9585, (-.241, .241), .038, steps=5)
    drawn = decisions(
        ("The stencil: three boxes striped in their own ink and mustard, a dark joint line, dark corner balls, cream bow ties across the joints and the number 07 in straight cuts on the trunk.", "Die Schablone: drei Kisten, gestreift in ihrer eigenen Farbe und Senfgelb, eine dunkle Fugenlinie, dunkle Eckkugeln, cremefarbene Fliegen quer über den Fugen und die Zahl 07 in geraden Schnitten auf der Truhe."),
        ("Envelope 1.22 x 0.623 x 1.15 m. Bands 26 to 56 mm high, balls 76 to 84 mm instead of 52 mm, bow ties 132 to 144 mm wide, the number 220 mm high with strokes of about 55 mm, walls of the small case 36 mm instead of 9 mm.", "Hüllmass 1,22 x 0,623 x 1,15 m. Bänder 26 bis 56 mm hoch, Kugeln 76 bis 84 mm statt 52 mm, Fliegen 132 bis 144 mm breit, die Zahl 220 mm hoch mit Strichen von rund 55 mm, Wände des kleinen Cases 36 mm statt 9 mm."),
        ("Against 1:100: the upright frame bars are gone and the panels run round each box as belts; the latches of the two upper cases are bow ties without a dish, the lid of the small case has one mustard band at its top. The mustard replacement wheel stays as the trace of use.", "Gegenüber 1:100: die stehenden Rahmenstäbe fehlen und die Felder laufen als Gürtel um jede Kiste; die Verschlüsse der zwei oberen Cases sind Fliegen ohne Schale, der Deckel des kleinen Cases hat oben ein senfgelbes Band. Das senfgelbe Ersatzrad bleibt als Gebrauchsspur."),
        ("Numbers 12 and 03, wheel hubs, labels, tape, scratches, the pressed kidney, the handles of the upper case and the far handle of the small case.", "Die Zahlen 12 und 03, Radnaben, Etiketten, Klebeband, Kratzer, die eingedrückte Niere, die Griffe des oberen Cases und der abgewandte Griff des kleinen Cases."))
    modelled = decisions(
        ("The stencil in the round: unlit solids; the small case stays hollow in base and lid.", "Die Schablone als Körper: unbeleuchtete Volumen; das kleine Case bleibt in Unterteil und Deckel hohl."),
        ("Belts stand 3 mm proud of the mustard blocks, walls 36 mm, foam 30 and 20 mm, forks 84 mm and wheels 40 mm wide.", "Die Gürtel stehen 3 mm vor den senfgelben Blöcken, Wände 36 mm, Schaum 30 und 20 mm, Gabeln 84 mm und Räder 40 mm breit."),
        ("Forks are cut wedges, latches and the number plates of 7 to 13 mm.", "Die Gabeln sind geschnittene Keile, Verschlüsse und Zahl Platten von 7 bis 13 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    block(f, "a-box", "trunk", -.609, .609, .128, .728, -.309, .309, TE, PLY)
    block(f, "a-joint-band", "trunk", -.612, .612, .53, .62, -.312, .312, MU, ALU)
    block(f, "a-foot-band", "trunk", -.612, .612, .128, .2, -.312, .312, MU, ALU)
    for i, x in enumerate((-.33, .33)):
        side(f, f"a-latch-{i + 1}", "trunk", soft(x - .1, x + .1, .49, .66, 0), -.313, -.3, BB, ZINC)
    for n, x in ENDS:
        for s, m in SIDES:
            z = m * .22
            block(f, f"castor-{n}-{s}", "trunk", x - .0625, x + .0425, .06, .128, z - .0425, z + .0425, OR, ZINC)
            f.wheel(f"wheel-{n}-{s}", f"wheels-{n}", .05, 0, z - .04, z + .04, BB, WHEEL, order(z - .04, x + .015, .1), n=10)
    block(f, "b-box", "case-b", -.581, .041, .728, 1.1385, -.261, .261, OR, PLY)
    block(f, "b-joint-band", "case-b", -.583, .043, .99, 1.07, -.263, .263, MU, ALU)
    block(f, "c-floor", "case-c", .159, .581, .728, .79, -.281, .281, MU, ALU)
    for s, a, b in (("r", -.281, -.201), ("l", .201, .281)):
        block(f, f"c-wall-{s}", "case-c", .159, .581, .79, .9065, a, b, BB, PLY)
    for n, a, b in (("b", .159, .239), ("f", .501, .581)):
        block(f, f"c-wall-{n}", "case-c", a, b, .79, .9065, -.201, .201, BB, PLY)
    block(f, "c-foam", "case-c", .239, .501, .79, .83, -.201, .201, TE, FOAM)
    block(f, "lid-band", "lid-c", .159, .581, .9105, .96, -.281, .281, MU, ALU)
    block(f, "lid-top", "lid-c", .159, .581, .96, .9885, -.281, .281, BB, PLY)
    drawn = decisions(
        ("Pictogram: a teal, a burnt-orange and a brown-black box stepped on each other, each with one mustard band at the lid joint, on four castors.", "Piktogramm: eine petrolfarbene, eine gebranntorange und eine braunschwarze Kiste, gestuft aufeinander, jede mit einem senfgelben Band an der Deckelfuge, auf vier Rollen."),
        ("Envelope 1.224 x 0.625 x 1.14 m, the box outlines widened by 9 to 12 mm on every side as in the realistic drawing. Joint bands 80 to 90 mm instead of 44 mm, foot band 72 mm, latches 200 x 170 mm, castors 105 x 85 mm with wheels 80 mm wide instead of 32 mm.", "Hüllmass 1,224 x 0,625 x 1,14 m, die Kistenkonturen allseitig um 9 bis 12 mm verbreitert wie in der realistischen Zeichnung. Fugenbänder 80 bis 90 mm statt 44 mm, Fussband 72 mm, Verschlüsse 200 x 170 mm, Rollen 105 x 85 mm mit 80 mm statt 32 mm breiten Rädern."),
        ("Against 1:200: one band per box, the balls and the frame go into the outline, the latches of the trunk are two dark blocks, all wheels are dark.", "Gegenüber 1:200: ein Band je Kiste, Kugeln und Rahmen gehen in der Kontur auf, die Verschlüsse der Truhe sind zwei dunkle Blöcke, alle Räder sind dunkel."),
        ("Numbers, bow ties, handles, the latches of the two upper cases and every trace of use.", "Zahlen, Fliegen, Griffe, die Verschlüsse der zwei oberen Cases und jede Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: unlit solids; the base of the small case is an open tray with foam, its lid a slab.", "Das Piktogramm als Körper: unbeleuchtete Volumen; das Unterteil des kleinen Cases ist eine offene Wanne mit Schaum, sein Deckel eine Platte."),
        ("Walls of the tray 80 mm, bands 2 to 3 mm proud of the boxes.", "Wände der Wanne 80 mm, Bänder 2 bis 3 mm vor den Kisten."),
        ("Castors are blocks over plain wheel discs.", "Die Rollen sind Blöcke über glatten Radscheiben."),
        ("Everything the drawing of this scale omits; the lid is not hollow.", "Alles, was die Zeichnung dieses Massstabs weglässt; der Deckel ist nicht hohl."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
