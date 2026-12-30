"""🧺️ Retro: used folding clothes airer, a teal rack with burnt-orange wings on a two-ink scissor of legs, packed against a mustard tub of striped seventies linen, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-clothes-airer.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-clothes-airer", "🪑️objects/used-clothes-airer"
TUBE, WIRE, PP, TUB, TAPE, ZINC, PEG, RUST = "steel-coated", "wire-pvc", "pp-yellowed", "pp-basket", "cloth-tape", "zinc-steel", "beech-peg", "rust"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
CLOTH = {"tea-towel-1": "cotton-woven", "tea-towel-2": "cotton-woven", "tea-towel-3": "cotton-woven", "guest-towel-1": "cotton-terry", "guest-towel-2": "cotton-terry", "pillowcase": "cotton-percale"}
ORDER = {"tea-towel-1": (6, 5, 2), "guest-towel-1": (1, 1, 3), "tea-towel-2": (5, 6, 4), "pillowcase": (2, 2, 5), "tea-towel-3": (4, 4, 6), "guest-towel-2": (3, 3, 7)}
BX, BZ = -.16, .0665
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used folding clothes airer: teal rack, burnt-orange wings, a scissor of one brown-black and one teal leg frame, mustard plastic fittings and a mustard laundry tub, teal and mustard inside, with a burnt-orange floor and rim. The linen carries the stripes of the seventies in the same five inks. Traces of use are parts of their own: a missing wing rail, a sagging rail, a taped foot, rust collars, a chipped rim.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Wäscheständers gezeichnet: petrolfarbener Rost, orangebraune Flügel, eine Schere aus einem schwarzbraunen und einem petrolfarbenen Beinrahmen, senfgelbe Kunststoffteile und ein senfgelber Wäschekorb, innen petrolfarben und senfgelb, mit orangebraunem Boden und Rand. Die Wäsche trägt die Streifen der Siebzigerjahre in denselben fünf Farben. Gebrauchsspuren sind eigene Teile: ein fehlender Flügelstab, ein durchhängender Stab, ein umklebter Fuss, Rostkragen, ein ausgebrochener Rand."}


def spot(f, bone, u, v, w):
    """📍️ A point of a bone frame in the world metres of the rest pose."""
    rows, o = f.basis(bone)
    return [o[i] + u * rows[0][i] + v * rows[1][i] + w * rows[2][i] for i in range(3)]


def rank(points, lift):
    """🎚️ The paint order of the folded pack: side view and plan by the height over the rack plane, front view by the reach ahead."""
    over = max((y - .2759) * .2588 - (z + .1831) * .9659 + r for _, y, z, r, *_ in points)
    ahead = max(p[0] + p[-1] for p in points)
    return (40 + 100 * over + lift, 40 + 10 * ahead + lift, 40 + 100 * over + lift)


def bar(f, id, bone, stations, ink, material, lift=0.0, n=2, **kw):
    """🪈️ A bar through hand-set stations of its bone frame: (along, normal, lateral, radius)."""
    points = [(*spot(f, bone, u, v, w), r) for u, v, w, r in stations]
    f.path(id, bone, points, ink, material, rank(points, lift), n=n, **kw)


def block(f, id, bone, stations, ink, material, lift=0.0, n=2, **kw):
    """🧱️ A body across the airer through level sections: (along, normal, lateral, half along, half normal)."""
    u, v, _ = f.basis(bone)[0]
    points = [(*spot(f, bone, a, b, w), hb, ha) for a, b, w, ha, hb in stations]
    f._loft(id, bone, [f.section(bone, p[:3], ha, hb, n, u, v) for p, (_, _, _, ha, hb) in zip(points, stations)], ink, material, rank(points, lift), "body", kit.VIEWS, True, kw)


def pair(draw, f, id, bone, stations, ink, material, **kw):
    """👯️ The same part on the left and on the right side."""
    for side, m in (("l", 1), ("r", -1)):
        draw(f, f"{id}-{side}", bone, [(a, b, m * w, *rest) for a, b, w, *rest in stations], ink, material, **kw)


def loop(half):
    """🪝️ A bent tube that is the same left and right, from its left half."""
    return list(half) + [(u, v, -w, r) for u, v, w, r in reversed(half)]


def oval(length, width, r, n):
    """🍞️ A rounded rectangle in the (lateral, ahead) plane of the tub."""
    out = []
    for su, sw, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            out.append((sw * (width / 2 - r) + r * math.sin(a), su * (length / 2 - r) + r * math.cos(a)))
    return out


def hoop(f, id, outer, inner, y0, y1, flare, ink, z, role="body"):
    """🥣️ An open wall of the tub, which never moves: the outline at its foot with the hollow cut out, flaring upwards; its side and front are the flared outline, its plan the ring between the upper outline and the lower hollow."""
    half = max(u for _, u in outer), max(w for w, _ in outer)
    for view, m, at in (("elevation", half[0], 0), ("front", half[1], BZ)):
        f.shape((view,), {**f.base(id, "basket", ink, z, role), "kind": "poly", "points": kit.pts([(at - m, y0), (at + m, y0), (at + m * flare, y1), (at - m * flare, y1)], kit.r4), "closed": True})
    ring = lambda points, k: "M" + " L".join(f"{kit.r4(BX + u * k)} {kit.r4(BZ + w * k)}" for w, u in points) + " Z"
    f.shape(("plan",), {**f.base(id, "basket", ink, z, role), "kind": "path", "d": ring(outer, flare) + (" " + ring(inner[::-1], 1) if inner else "")})
    f.solid(id, "extrude", "basket", ink, TUB, role, {"profile": kit.pts(outer), **({"holes": [kit.pts(inner)]} if inner else {}), "plane": "zx", "from": y0, "to": y1, **({"taperTo": [1, flare]} if flare != 1 else {})})


def skin(f, outer, inner, y0, y1, flare, z):
    """📦️ The inside of the tub as four walls mitred in the round corners, long ones teal and short ones mustard, so that every inner corner shows as a change of ink."""
    n = len(outer) // 4
    for k, (name, ink) in enumerate((("left", TE), ("back", MU), ("right", TE), ("ahead", MU))):
        reach = [(k * n + n // 2 + i) % (4 * n) for i in range(n + 1)]
        a, b = [outer[i] for i in reach], [inner[i] for i in reversed(reach)]
        id = f"tub-lining-{name}"
        for view, axis, at in (("elevation", 1, 0), ("front", 0, BZ)):
            lo, hi = min(q[axis] for q in a + b), max(q[axis] for q in a + b)
            f.shape((view,), {**f.base(id, "basket", ink, z), "kind": "poly", "points": kit.pts([(at + lo, y0), (at + hi, y0), (at + hi * flare, y1), (at + lo * flare, y1)], kit.r4), "closed": True})
        edge = [(w * flare, u * flare) for w, u in a] + b
        f.shape(("plan",), {**f.base(id, "basket", ink, z), "kind": "path", "d": "M" + " L".join(f"{kit.r4(BX + u)} {kit.r4(BZ + w)}" for w, u in edge) + " Z"})
        f.solid(id, "extrude", "basket", ink, TUB, "body", {"profile": kit.pts(a + b), "plane": "zx", "from": y0, "to": y1, "taperTo": [1, flare]})


def cloth(f, id, x, y0, y1, half, z0, z1, ink, stripes=(), proud=.0015, key="detail"):
    """🧣️ One piece of linen lying in the tub, its hem on the left (it hangs down once the piece swings over its rail), with woven stripes that go through."""
    order = ORDER[id]
    for name, a, b, colour, extra, up in [(id, z0, z1, ink, 0, 0)] + [(f"{id}-stripe-{i}", p, q, c, proud, .2 + i * .1) for i, (p, q, c) in enumerate(stripes)]:
        sections = [f.section(id, (BX + x, (y0 + y1) / 2, BZ + z), half - extra, (y1 - y0) / 2 + extra, 12, kit.X, kit.Y) for z in (a, b)]
        f._loft(name, id, sections, colour, CLOTH[id], tuple(o + up for o in order), key if colour == CR and not extra else "body", kit.VIEWS, True, {})


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    hoop(f, "tub-wall", oval(.554, .375, .054, 6), oval(.542, .363, .048, 6), 0, .262, 1.119, MU, (10, 10, 11))
    skin(f, oval(.5425, .3635, .048, 6), oval(.534, .355, .044, 6), .002, .258, 1.119, (9, 9, 12))
    hoop(f, "tub-floor", oval(.546, .367, .05, 6), None, 0, .003, 1, OR, (.5, .5, .5))
    rim = oval(.636, .436, .068, 6)
    hoop(f, "tub-rim", rim[:7] + [(.218, .156), (.207, .147), (.204, .126), (.209, .106), (.218, .1)] + rim[7:], oval(.602, .402, .052, 6), .252, .27, 1, OR, (13, 13, 13))
    for i, x in enumerate((-.2, -.1, 0, .1, .2)):
        for side, m, near in (("r", -1, 12), ("l", 1, 7)):
            f.path(f"tub-slot-{side}-{i}", "basket", [(BX + .93 * x, .058, BZ + m * .1873, .0075), (BX + x, .186, BZ + m * .1979, .008)], BB, TUB, (near, 7, 1))
    for i, z in enumerate((-.09, 0, .09)):
        for side, m, near in (("a", -1, 7), ("b", 1, 12)):
            f.path(f"tub-slot-{side}-{i}", "basket", [(BX + m * .2791, .058, BZ + .93 * z, .0075), (BX + m * .2905, .15, BZ + z, .008)], BB, TUB, (7, near, 1))
    for side, m, near in (("a", -1, 7), ("b", 1, 12)):
        f.path(f"tub-grip-{side}", "basket", [(BX + m * .302, .213, BZ - .052, .009), (BX + m * .302, .219, BZ, .012), (BX + m * .302, .213, BZ + .052, .009)], BB, TUB, (7, near, 1))
    f.path("cable-tie", "basket", [(BX + .312, .236, BZ + .15, .005), (BX + .319, .252, BZ + .15, .006), (BX + .316, .2695, BZ + .15, .005)], BB, TUB, (14, 14, 14))
    cloth(f, "tea-towel-1", 0, .002, .012, .246, -.176, .170, OR, [(.096, .110, CR), (.122, .150, CR)])
    cloth(f, "guest-towel-1", -.08, .008, .022, .15, -.096, .152, TE, [(.104, .132, MU)])
    cloth(f, "tea-towel-2", 0, .018, .030, .248, -.174, .172, TE, [(.09, .124, CR), (.138, .148, CR)])
    cloth(f, "pillowcase", -.03, .025, .037, .2, -.131, .168, CR, [(.112, .124, OR), (.146, .154, OR)])
    cloth(f, "tea-towel-3", 0, .032, .044, .244, -.172, .174, MU, [(.092, .104, TE), (.112, .124, OR), (.132, .144, TE)])
    cloth(f, "guest-towel-2", .07, .040, .054, .15, -.156, .092, OR, [(.040, .068, MU)])
    pair(bar, f, "leg-a-side", "leg-a", [(-.012, 0, .243, .0095), (.16, 0, .243, .0102), (.5589, 0, .243, .0118), (.86, 0, .243, .0098), (1.07, 0, .243, .0088)], BB, TUBE)
    bar(f, "leg-a-floor", "leg-a", loop([(1.056, 0, .243, .0088), (1.0878, 0, .243, .0088), (1.109, 0, .2342, .0088), (1.1178, 0, .213, .009)]), BB, TUBE)
    block(f, "leg-a-sleeve-l", "leg-a", [(1.1178, 0, .108, .0105, .0105), (1.1178, 0, .115, .013, .013), (1.1178, 0, .192, .013, .013), (1.1178, 0, .199, .0105, .0105)], MU, PP)
    block(f, "leg-a-taped-foot", "leg-a", [(1.1178, 0, -.104, .0115, .0115), (1.1178, 0, -.128, .013, .013), (1.1178, 0, -.15, .0118, .0118), (1.1178, 0, -.176, .013, .013), (1.1178, 0, -.202, .0112, .0112)], OR, TAPE)
    bar(f, "leg-a-tape", "leg-a", [(.292, 0, -.243, .0118), (.31, 0, -.243, .0135), (.33, 0, -.243, .0124), (.352, 0, -.243, .0138), (.37, 0, -.243, .0118)], OR, TAPE)
    pair(bar, f, "leg-b-side", "leg-b", [(-.511, 0, .221, .0085), (-.3, 0, .221, .0092), (0, 0, .221, .0101), (.3, 0, .221, .0095), (.522, 0, .221, .0085), (.549, .013, .222, .0085)], TE, TUBE)
    bar(f, "leg-b-floor", "leg-b", loop([(-.497, 0, .221, .0085), (-.5289, 0, .221, .0085), (-.5501, 0, .2122, .0085), (-.5589, 0, .191, .009)]), TE, TUBE)
    pair(block, f, "leg-b-sleeve", "leg-b", [(-.5589, 0, .088, .0105, .0105), (-.5589, 0, .095, .013, .013), (-.5589, 0, .172, .013, .013), (-.5589, 0, .179, .0105, .0105)], MU, PP)
    pair(block, f, "rivet", "leg-a", [(.5589, 0, .209, .008, .008), (.5589, 0, .249, .008, .008), (.5589, 0, .251, .0145, .0145), (.5589, 0, .257, .0115, .0115)], MU, ZINC, lift=.4)
    pair(block, f, "catch", "leg-b", [(.5503, .016, .212, .012, .0075), (.5503, .016, .273, .012, .0075)], MU, PP, n=5)
    pair(bar, f, "frame-side", "airer", [(-.51, 0, .206, .0098), (-.51, 0, .235, .0098), (-.5012, 0, .2562, .0098), (-.48, 0, .265, .0098), (.48, 0, .265, .0098), (.5012, 0, .2562, .0098), (.51, 0, .235, .0098), (.51, 0, .206, .0098)], TE, TUBE, lift=.05)
    for end, u in (("a", -.51), ("b", .51)):
        bar(f, f"frame-end-{end}", "airer", [(u, 0, -.214, .0098), (u, 0, .214, .0098)], TE, TUBE, lift=.05)
    for i, w in enumerate((-.176, -.132, -.088, -.044, 0, .044, .088, .132, .176, .22)):
        bar(f, f"rail-{i + 1}", "airer", [(-.505, 0, w, .0042), (.505, 0, w, .0042)], BB, WIRE, slender=True, pen=.1)
    bar(f, "rail-sagging", "airer", [(-.505, 0, -.22, .0042), (-.3, -.009, -.22, .0042), (-.12, -.015, -.22, .0042), (.08, -.0145, -.22, .0042), (.3, -.0075, -.22, .0042), (.505, 0, -.22, .0042)], BB, WIRE, slender=True, pen=.1)
    for i, (w, u) in enumerate(((.088, .468), (.176, .455), (.22, .474), (-.088, .462))):
        bar(f, f"rust-{i + 1}", "airer", [(u, 0, w, .0045), (u + .012, 0, w, .0075), (.503, 0, w, .0085)], OR, RUST, lift=.1)
    for i, (u, w) in enumerate(((.3, .176), (.34, .176), (-.1, -.132))):
        bar(f, f"peg-{i + 1}", "airer", [(u, .009, w, .0055), (u, -.012, w, .008), (u, -.03, w, .006), (u + .003, -.064, w, .0045)], MU, PEG)
    pair(block, f, "pivot-saddle", "airer", [(-.36, -.006, .231, .015, .020), (-.36, -.008, .242, .0185, .024), (-.36, -.008, .266, .0185, .024), (-.36, -.006, .275, .013, .017)], MU, PP, n=5)
    for bone, q, rails in (("wing-a", .01, (-.198, -.154, -.11, -.066, -.022, .022, .066, .11, .198)), ("wing-b", -.01, (-.198, -.154, -.11, -.066, -.022, .022, .066, .11, .154, .198))):
        bar(f, f"{bone}-hoop", bone, loop([(0, q, .257, .0082), (.345, q, .257, .0078), (.3627, q, .2497, .0078), (.37, q, .232, .0078)]), OR, TUBE, lift=.05)
        bar(f, f"{bone}-rod", bone, [(.02, q, -.257, .0052), (.02, q, .257, .0052)], OR, TUBE)
        for i, w in enumerate(rails):
            bar(f, f"{bone}-rail-{i + 1}", bone, [(.018, q, w, .0042), (.368, q, w, .0042)], OR, WIRE, slender=True, pen=.1)
        pair(block, f, f"{bone}-knuckle", bone, [(0, 0, .241, .013, .013), (0, 0, .249, .020, .020), (0, 0, .262, .0175, .0175), (0, 0, .272, .020, .020), (0, 0, .283, .020, .020)], MU, PP)
    drawn = decisions(
        ("A flat pack of two orange grids over a teal rack leans on a mustard tub, the dark leg hoop standing out at one end; opened it is a level line on a scissor of two inks with six striped cloths hanging at different lengths.", "Ein flaches Paket aus zwei orangebraunen Gittern über einem petrolfarbenen Rost lehnt an einem senfgelben Korb, der dunkle Beinbügel steht an einem Ende vor; aufgestellt ist es eine waagrechte Linie auf einer zweifarbigen Schere mit sechs gestreiften Tüchern in verschiedenen Längen."),
        ("Envelope 1.32 x 0.57 x 0.56 m. Legs swell to 24 mm at the rivet and thin to 18 mm at the floor; rails thickened from 4.5 to 8.4 mm, linen from 6 to 8 mm up to 10 to 14 mm, the tub wall from 2.5 to 10 mm inwards.", "Hüllmass 1,32 x 0,57 x 0,56 m. Die Beine schwellen am Niet auf 24 mm und werden zum Boden 18 mm dünn; Stäbe von 4,5 auf 8,4 mm verdickt, Wäsche von 6 bis 8 mm auf 10 bis 14 mm, die Korbwand von 2,5 auf 10 mm nach innen."),
        ("Hinge knuckles are spools with a waist, pegs small clubs, the taped foot a lumpy orange roll; the linen has woven stripes instead of folds and hems; rust is four orange collars, the chipped rim one wedge of 56 x 14 mm.", "Gelenkknöpfe sind Spulen mit Taille, Klammern kleine Keulen, der umklebte Fuss eine unebene orangebraune Rolle; die Wäsche hat Webstreifen statt Falten und Säumen; der Rost sind vier orangebraune Kragen, der ausgebrochene Rand ein Keil von 56 x 14 mm."),
        ("Ratchets inside the hinges, tube end plugs, seams of the linen, ribs of the tub.", "Rasten in den Gelenken, Stopfen der Rohrenden, Nähte der Wäsche, Rippen des Korbs."))
    modelled = decisions(
        ("109 unlit solids: every tube, rail and cloth is a body of its own on the bone that moves it; the tub is an open shell whose inside is teal on the long walls and mustard on the short ones, with an orange floor, so its corners show.", "109 unbeleuchtete Volumen: jedes Rohr, jeder Stab und jedes Tuch ist ein eigener Körper auf dem Knochen, der es bewegt; der Korb ist eine offene Schale, innen an den langen Wänden petrolfarben und an den kurzen senfgelb, mit orangebraunem Boden, so dass seine Ecken sichtbar sind."),
        ("As drawn; the cloths lie one in the other in the tub so that the stack keeps its true height of 54 mm.", "Wie gezeichnet; die Tücher liegen im Korb ineinander, damit der Stapel seine wahre Höhe von 54 mm behält."),
        ("Stripes go through the cloth and stand 1.5 mm proud on both faces; slots of the tub are dark bars that show on both faces of its wall, grips are set halfway into it.", "Streifen gehen durch das Tuch und stehen auf beiden Seiten 1,5 mm vor; Schlitze des Korbs sind dunkle Stäbe, die auf beiden Seiten der Wand sichtbar sind, Griffe zur Hälfte in sie gesetzt."),
        ("Everything the drawing omits; the slots do not pierce the wall.", "Alles, was die Zeichnung weglässt; die Schlitze durchbrechen die Wand nicht."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    hoop(f, "tub-wall", oval(.556, .376, .05, 4), oval(.536, .356, .042, 4), 0, .25, 1.115, MU, (10, 10, 11))
    skin(f, oval(.5365, .3565, .042, 4), oval(.522, .342, .036, 4), .003, .246, 1.115, (9, 9, 12))
    hoop(f, "tub-floor", oval(.54, .36, .044, 4), None, 0, .004, 1, OR, (.5, .5, .5))
    hoop(f, "tub-rim", oval(.636, .436, .064, 4), oval(.588, .388, .044, 4), .24, .27, 1, OR, (13, 13, 13))
    for i, x in enumerate((-.17, 0, .17)):
        for side, m, near in (("r", -1, 12), ("l", 1, 7)):
            f.path(f"tub-slot-{side}-{i}", "basket", [(BX + .94 * x, .062, BZ + m * .188, .012), (BX + x, .175, BZ + m * .1965, .015)], BB, TUB, (near, 7, 1))
    for side, m, near in (("a", -1, 7), ("b", 1, 12)):
        f.path(f"tub-grip-{side}", "basket", [(BX + m * .292, .19, BZ - .06, .013), (BX + m * .292, .197, BZ, .017), (BX + m * .292, .19, BZ + .06, .013)], BB, TUB, (7, near, 1))
    cloth(f, "tea-towel-1", 0, .003, .019, .244, -.174, .166, OR, [(.1, .142, CR)], .002)
    cloth(f, "guest-towel-1", -.08, .009, .027, .15, -.096, .152, TE, [(.094, .13, MU)], .002)
    cloth(f, "tea-towel-2", 0, .016, .034, .246, -.172, .168, TE, [(.09, .136, CR)], .002)
    cloth(f, "pillowcase", -.03, .023, .041, .2, -.131, .166, CR, [(.112, .14, OR)], .002)
    cloth(f, "tea-towel-3", 0, .030, .048, .242, -.17, .17, MU, [(.076, .106, TE), (.128, .15, OR)], .002)
    cloth(f, "guest-towel-2", .07, .038, .056, .15, -.156, .092, OR, [(.03, .066, MU)], .002)
    pair(bar, f, "leg-a-side", "leg-a", [(-.012, 0, .243, .0115), (.5589, 0, .243, .0135), (1.09, 0, .243, .0105)], BB, TUBE)
    bar(f, "leg-a-floor", "leg-a", loop([(1.075, 0, .243, .0105), (1.106, 0, .234, .0105), (1.115, 0, .205, .0108)]), BB, TUBE)
    block(f, "leg-a-sleeve-l", "leg-a", [(1.115, 0, .1, .0152, .0152), (1.115, 0, .2, .0152, .0152)], MU, PP)
    block(f, "leg-a-taped-foot", "leg-a", [(1.115, 0, -.096, .0152, .0152), (1.115, 0, -.15, .0135, .0135), (1.115, 0, -.204, .0152, .0152)], OR, TAPE)
    pair(bar, f, "leg-b-side", "leg-b", [(-.53, 0, .217, .0105), (0, 0, .217, .0122), (.515, 0, .217, .0108), (.549, .012, .218, .0105)], TE, TUBE)
    bar(f, "leg-b-floor", "leg-b", loop([(-.516, 0, .217, .0105), (-.547, 0, .208, .0105), (-.556, 0, .18, .0108)]), TE, TUBE)
    pair(block, f, "leg-b-sleeve", "leg-b", [(-.556, 0, .08, .0152, .0152), (-.556, 0, .178, .0152, .0152)], MU, PP)
    pair(block, f, "rivet", "leg-a", [(.5589, 0, .206, .0165, .0165), (.5589, 0, .2605, .0165, .0165)], MU, ZINC, lift=.4)
    pair(block, f, "catch", "leg-b", [(.5503, .012, .208, .0155, .0125), (.5503, .012, .274, .0155, .0125)], MU, PP, n=5)
    pair(bar, f, "frame-side", "airer", [(-.51, 0, .2, .012), (-.509, 0, .24, .012), (-.485, 0, .264, .012), (.485, 0, .264, .012), (.509, 0, .24, .012), (.51, 0, .2, .012)], TE, TUBE, lift=.05)
    for end, u in (("a", -.51), ("b", .51)):
        bar(f, f"frame-end-{end}", "airer", [(u, 0, -.21, .012), (u, 0, .21, .012)], TE, TUBE, lift=.05)
    for i, w in enumerate((-.132, -.044, .022, .088, .176)):
        bar(f, f"rail-{i + 1}", "airer", [(-.505, 0, w, .0075), (.505, 0, w, .0075)], BB, WIRE, slender=True)
    bar(f, "rail-sagging", "airer", [(-.505, 0, -.212, .0075), (-.1, -.021, -.212, .0075), (.1, -.02, -.212, .0075), (.505, 0, -.212, .0075)], BB, WIRE, slender=True)
    for i, (w, u) in enumerate(((.176, .444), (-.044, .456))):
        bar(f, f"rust-{i + 1}", "airer", [(u, 0, w, .0085), (.503, 0, w, .0155)], OR, RUST, lift=.1)
    pair(block, f, "pivot-saddle", "airer", [(-.36, -.008, .228, .0205, .0235), (-.36, -.008, .2735, .0205, .0225)], MU, PP, n=5)
    for bone, q, rails in (("wing-a", .01, (-.198, -.11, -.022, .066)), ("wing-b", -.01, (-.198, -.11, -.022, .066, .154))):
        bar(f, f"{bone}-hoop", bone, loop([(0, q, .256, .0102), (.342, q, .256, .0098), (.367, q, .23, .0098)]), OR, TUBE, lift=.05)
        for i, w in enumerate(rails):
            bar(f, f"{bone}-rail-{i + 1}", bone, [(.012, q, w, .0075), (.366, q, w, .0075)], OR, WIRE, slender=True)
        bar(f, f"{bone}-rod", bone, [(.018, q, -.256, .0085), (.018, q, .256, .0085)], OR, TUBE)
        pair(block, f, f"{bone}-knuckle", bone, [(0, 0, .238, .015, .015), (0, 0, .25, .0215, .0215), (0, 0, .2825, .0215, .0215)], MU, PP)
    drawn = decisions(
        ("Two orange combs folded over a teal rack with dark rails, the mustard tub behind; opened, a scissor of a dark and a teal hoop carries six cloths with one or two broad stripes.", "Zwei orangebraune Kämme über einem petrolfarbenen Rost mit dunklen Stäben gefaltet, dahinter der senfgelbe Korb; aufgestellt trägt eine Schere aus einem dunklen und einem petrolfarbenen Bügel sechs Tücher mit einem oder zwei breiten Streifen."),
        ("Envelope 1.32 x 0.57 x 0.56 m. Tubes thickened to 21 to 27 mm, rails to 15 mm, linen to 16 to 18 mm, the tub wall to 17 mm inwards.", "Hüllmass 1,32 x 0,57 x 0,56 m. Rohre auf 21 bis 27 mm verdickt, Stäbe auf 15 mm, Wäsche auf 16 bis 18 mm, die Korbwand auf 17 mm nach innen."),
        ("Against 1:50: rack rails 11 to 6, wing rails 10 to 5 (9 to 4 where one is missing), kept where the linen hangs; tub slots 16 to 6; bends one chord; rust collars 4 to 2 of 31 mm; the sag enlarged from 14 to 21 mm.", "Gegenüber 1:50: Stäbe des Rosts 11 auf 6, der Flügel 10 auf 5 (9 auf 4, wo einer fehlt), dort behalten, wo die Wäsche hängt; Korbschlitze 16 auf 6; Bögen eine Sehne; Rostkragen 4 auf 2 von 31 mm; der Durchhang von 14 auf 21 mm vergrössert."),
        ("Pegs, the tape winding on the leg, the cable tie and the chip of the rim, the thin second stripes.", "Klammern, die Klebebandwicklung am Bein, der Kabelbinder und der Ausbruch am Rand, die dünnen zweiten Streifen."))
    modelled = decisions(
        ("73 unlit solids; the tub stays an open shell with a lining in two inks, an orange floor and a rim, the wings stay open grids.", "73 unbeleuchtete Volumen; der Korb bleibt eine offene Schale mit zweifarbigem Futter, orangebraunem Boden und Rand, die Flügel bleiben offene Gitter."),
        ("As drawn; floor tubes moved 3 mm up the legs so that the thicker sleeves stand on the floor.", "Wie gezeichnet; die Bodenrohre 3 mm die Beine hinauf versetzt, damit die dickeren Hülsen auf dem Boden stehen."),
        ("Stripes stand 2 mm proud on both faces of a cloth; the linen lies one in the other in the tub.", "Streifen stehen auf beiden Seiten eines Tuchs 2 mm vor; die Wäsche liegt im Korb ineinander."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    hoop(f, "tub-wall", oval(.566, .384, .04, 2), oval(.54, .358, .034, 2), 0, .24, 1.09, MU, (10, 10, 11))
    skin(f, oval(.5405, .3585, .034, 2), oval(.514, .332, .026, 2), .003, .236, 1.09, (9, 9, 12))
    hoop(f, "tub-floor", oval(.53, .348, .032, 2), None, 0, .006, 1, OR, (.5, .5, .5))
    hoop(f, "tub-rim", oval(.634, .434, .056, 2), oval(.55, .35, .036, 2), .222, .27, 1, OR, (13, 13, 13))
    cloth(f, "tea-towel-1", 0, .004, .034, .238, -.168, .16, OR, [(.084, .136, CR)], .003)
    cloth(f, "guest-towel-1", -.08, .01, .04, .15, -.096, .148, TE)
    cloth(f, "tea-towel-2", 0, .017, .047, .24, -.166, .162, TE, [(.084, .136, CR)], .003)
    cloth(f, "pillowcase", -.03, .024, .054, .198, -.131, .15, CR)
    cloth(f, "tea-towel-3", 0, .031, .061, .236, -.164, .164, MU, [(.084, .136, TE)], .003)
    cloth(f, "guest-towel-2", .07, .038, .068, .15, -.15, .092, OR)
    pair(bar, f, "leg-a-side", "leg-a", [(-.008, 0, .243, .0165), (.5589, 0, .243, .0195), (1.095, 0, .24, .0165)], BB, TUBE)
    bar(f, "leg-a-floor", "leg-a", [(1.1106, 0, -.257, .0185), (1.1106, 0, .257, .0185)], BB, TUBE)
    pair(bar, f, "leg-b-side", "leg-b", [(-.538, 0, .204, .0165), (0, 0, .204, .0185), (.53, .004, .204, .0165)], TE, TUBE)
    bar(f, "leg-b-floor", "leg-b", [(-.5517, 0, -.22, .0185), (-.5517, 0, .22, .0185)], TE, TUBE)
    pair(block, f, "catch", "leg-b", [(.538, .017, .195, .025, .02), (.538, .017, .272, .025, .02)], MU, PP, n=5)
    pair(bar, f, "frame-side", "airer", [(-.51, 0, .263, .018), (.51, 0, .263, .018)], TE, TUBE, n=4, lift=.05)
    for end, u in (("a", -.51), ("b", .51)):
        bar(f, f"frame-end-{end}", "airer", [(u, 0, -.262, .018), (u, 0, .262, .018)], TE, TUBE, n=4, lift=.05)
    for i, w in enumerate((-.132, -.044, .088, .176)):
        bar(f, f"rail-{i + 1}", "airer", [(-.505, 0, w, .0125), (.505, 0, w, .0125)], BB, WIRE, slender=True)
    pair(block, f, "pivot-saddle", "airer", [(-.36, -.006, .222, .027, .027), (-.36, -.006, .2705, .027, .024)], MU, PP, n=5)
    for bone, q, rails in (("wing-a", .01, (-.11, .066)), ("wing-b", -.01, (-.11, .022, .154))):
        pair(bar, f, f"{bone}-arm", bone, [(0, q, .25, .0165), (.366, q, .25, .0155)], OR, TUBE, lift=.05)
        bar(f, f"{bone}-outer", bone, [(.361, q, -.2635, .0165), (.361, q, .2635, .0165)], OR, TUBE, lift=.05)
        for i, w in enumerate(rails):
            bar(f, f"{bone}-rail-{i + 1}", bone, [(.01, q, w, .0125), (.36, q, w, .0125)], OR, WIRE, slender=True)
        pair(block, f, f"{bone}-knuckle", bone, [(0, 0, .226, .026, .026), (0, 0, .2805, .026, .026)], MU, PP)
    drawn = decisions(
        ("Teal ladder with two orange ladders folded on it, four mustard knuckles, the dark hoop of the legs standing out; opened, one line on an X with six colour fields under it.", "Petrolfarbene Leiter, darauf zwei orangebraune Leitern gefaltet, vier senfgelbe Knöpfe, der dunkle Beinbügel steht vor; aufgestellt eine Linie auf einem X mit sechs Farbfeldern darunter."),
        ("Envelope 1.32 x 0.57 x 0.56 m. Tubes thickened to 33 to 39 mm, rails to 25 mm, linen to 30 mm, the tub wall to 26 mm inwards; the inner leg frame moved 17 mm inwards so that both frames stay apart.", "Hüllmass 1,32 x 0,57 x 0,56 m. Rohre auf 33 bis 39 mm verdickt, Stäbe auf 25 mm, Wäsche auf 30 mm, die Korbwand auf 26 mm nach innen; der innere Beinrahmen 17 mm nach innen versetzt, damit beide Rahmen getrennt bleiben."),
        ("Against 1:100: rack rails 6 to 4, wing rails 5 to 3 and 4 to 2, so that gaps stay open between them in the plan of the folded pack and the missing rail is one wide gap in the grid; one stripe on each tea towel, none on the guest towels and the pillowcase; all bends square.", "Gegenüber 1:100: Stäbe des Rosts 6 auf 4, der Flügel 5 auf 3 und 4 auf 2, so dass im Grundriss des gefalteten Pakets Lücken offen bleiben und der fehlende Stab eine breite Lücke im Gitter ist; ein Streifen auf jedem Geschirrtuch, keiner auf Gästetüchern und Kissenbezug; alle Bögen eckig."),
        ("Foot sleeves, tape, rust, sag, rivets, hinge rods, slots and grips of the tub.", "Fusshülsen, Klebeband, Rost, Durchhang, Niete, Gelenkstäbe, Schlitze und Griffe des Korbs."))
    modelled = decisions(
        ("49 unlit solids; rack, wings and leg frames stay open, the tub is a hollow shell with a teal and mustard lining and an orange floor.", "49 unbeleuchtete Volumen; Rost, Flügel und Beinrahmen bleiben offen, der Korb ist eine hohle Schale mit petrolfarbenem und senfgelbem Futter und orangebraunem Boden."),
        ("As drawn; floor tubes moved 7 mm up the legs so that they stand on the floor.", "Wie gezeichnet; die Bodenrohre 7 mm die Beine hinauf versetzt, damit sie auf dem Boden stehen."),
        ("Catches and pivot saddles are mustard blocks of about 50 mm; stripes stand 3 mm proud.", "Rasten und Drehlager sind senfgelbe Blöcke von rund 50 mm; Streifen stehen 3 mm vor."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    hoop(f, "tub-wall", oval(.58, .396, .06, 1), oval(.53, .346, .045, 1), 0, .2, 1.07, MU, (10, 10, 11))
    skin(f, oval(.531, .347, .045, 2), oval(.48, .296, .03, 2), .004, .19, 1.07, (9, 9, 12))
    hoop(f, "tub-floor", oval(.5, .316, .04, 1), None, 0, .01, 1, OR, (.5, .5, .5))
    hoop(f, "tub-rim", oval(.634, .434, .07, 1), oval(.5, .3, .03, 1), .18, .27, 1, OR, (13, 13, 13))
    cloth(f, "tea-towel-1", 0, .004, .054, .225, -.155, .145, OR)
    cloth(f, "guest-towel-1", -.08, .012, .062, .145, -.096, .115, TE)
    cloth(f, "tea-towel-2", 0, .02, .07, .227, -.153, .147, TE)
    cloth(f, "pillowcase", -.03, .028, .078, .195, -.131, .125, CR, key="body")
    cloth(f, "tea-towel-3", 0, .036, .086, .223, -.151, .149, MU)
    cloth(f, "guest-towel-2", .07, .044, .094, .145, -.115, .092, OR)
    pair(bar, f, "leg-a-side", "leg-a", [(0, .002, .236, .03), (.5589, 0, .236, .034), (1.07, 0, .236, .03)], BB, TUBE)
    bar(f, "leg-a-floor", "leg-a", [(1.0943, 0, -.262, .031), (1.0943, 0, .262, .031)], BB, TUBE)
    pair(bar, f, "leg-b-side", "leg-b", [(-.51, 0, .174, .028), (0, 0, .174, .032), (.53, .006, .174, .028)], TE, TUBE)
    bar(f, "leg-b-floor", "leg-b", [(-.5354, 0, -.2, .031), (-.5354, 0, .2, .031)], TE, TUBE)
    block(f, "rack", "airer", [(0, 0, -.272, .525, .024), (0, 0, .272, .525, .024)], TE, TUBE, n=14)
    for i, w in enumerate((-.088, .132)):
        block(f, f"rack-rail-{i + 1}", "airer", [(0, 0, w - .035, .49, .028), (0, 0, w + .035, .49, .028)], BB, WIRE, n=14)
    for bone, q in (("wing-a", .014), ("wing-b", -.014)):
        block(f, f"{bone}-leaf", bone, [(.192, q, -.262, .186, .022), (.192, q, .262, .186, .022)], OR, TUBE, n=14)
        pair(block, f, f"{bone}-knuckle", bone, [(0, 0, .2, .036, .034), (0, 0, .2745, .036, .034)], MU, PP)
    drawn = decisions(
        ("Pictogram: a teal board with two orange leaves and four mustard knuckles in front of a mustard tub; opened, a teal and orange line on a dark and teal X with six colour fields under it.", "Piktogramm: ein petrolfarbenes Brett mit zwei orangebraunen Blättern und vier senfgelben Knöpfen vor einem senfgelben Korb; aufgestellt eine petrolfarbene und orangebraune Linie auf einem dunklen und petrolfarbenen X mit sechs Farbfeldern darunter."),
        ("Envelope 1.32 x 0.57 x 0.56 m. Leg tubes 56 to 68 mm, rack and leaves 44 to 48 mm thick, linen 50 mm: below the 80 mm of the rule, because the folded pack is only 0.1 m deep.", "Hüllmass 1,32 x 0,57 x 0,56 m. Beinrohre 56 bis 68 mm, Rost und Blätter 44 bis 48 mm dick, Wäsche 50 mm: unter den 80 mm der Regel, weil das gefaltete Paket nur 0,1 m tief ist."),
        ("Against 1:200: rack and wings are closed plates, two dark bands of 70 mm stand for the rails; the cloths are single colour fields, shortened to 0.21 to 0.30 m so that they lie inside the thickened tub.", "Gegenüber 1:200: Rost und Flügel sind geschlossene Platten, zwei dunkle Bänder von 70 mm stehen für die Stäbe; die Tücher sind einzelne Farbfelder, auf 0,21 bis 0,30 m gekürzt, damit sie im verdickten Korb liegen."),
        ("Single rails and with them the missing one, stripes, catches, pivot saddles.", "Einzelne Stäbe und mit ihnen der fehlende, Streifen, Rasten, Drehlager."))
    modelled = decisions(
        ("28 unlit solids; the tub is still an open shell with a lining in two inks, the leg frames are still open hoops.", "28 unbeleuchtete Volumen; der Korb ist noch eine offene Schale mit zweifarbigem Futter, die Beinrahmen sind noch offene Bügel."),
        ("As drawn; floor tubes moved 24 mm up the legs so that they stand on the floor, the inner frame moved 47 mm inwards.", "Wie gezeichnet; die Bodenrohre 24 mm die Beine hinauf versetzt, damit sie auf dem Boden stehen, der innere Rahmen 47 mm nach innen versetzt."),
        ("The dark bands stand 4 mm proud on both faces of the rack plate, so the rack reads as a grid from above and below.", "Die dunklen Bänder stehen auf beiden Seiten der Rostplatte 4 mm vor, so liest sich der Rost von oben und unten als Gitter."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
