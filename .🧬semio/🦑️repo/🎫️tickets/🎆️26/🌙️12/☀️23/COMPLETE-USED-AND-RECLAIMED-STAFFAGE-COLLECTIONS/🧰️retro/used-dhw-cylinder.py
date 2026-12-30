"""🚀 Retro: used hot water cylinder as a teal rocket with a brown-black cap, mustard hems and a cream belt, the rusty flange open low at the front with its mustard lid swung beside it, cream lime drips under four mustard caps, one orange strap down to a mustard pallet and an orange hand truck behind; every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-dhw-cylinder.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-dhw-cylinder", "🧱️components/used-dhw-cylinder"
PAL, HOOP, LEFT, RIGHT, ANODE, TANK, NECK, LID, TRUCK = "pallet", "strap-hoop", "strap-leg-l", "strap-leg-r", "anode", "tank", "flange", "cover", "truck"
SHEET, CAP, RUST, ZINC, WEB, MAG, PINE, DARK, STEEL, TYRE = "casing-sheet", "cover-plastic", "flange-steel", "zinc-steel", "webbing", "magnesium", "pallet-pine", "tank-inside", "truck-steel", "tyre-rubber"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
DECK = .144
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used hot water storage cylinder: a teal casing between mustard hems with a cream belt, a brown-black domed cap and standing ring, four mustard connection caps with cream lime drips, a burnt-orange flange with a dark bore and a cream lime crust, its mustard lid swung aside, a cream dial, a burnt-orange strap with a mustard ratchet, the cream spent anode on a mustard and brown-black pallet and a burnt-orange hand truck with brown-black wheels.", "de": "Retro-Fassung, für jeden Maßstab von Hand auf dem Rig des gebrauchten Trinkwasserspeichers gezeichnet: ein petrolfarbener Mantel zwischen senfgelben Säumen mit cremefarbenem Gürtel, eine braunschwarze gewölbte Haube und ein braunschwarzer Standring, vier senfgelbe Anschlusskappen mit cremefarbenen Kalktropfen, ein orangefarbener Flansch mit dunkler Öffnung und cremefarbener Kalkkruste, sein senfgelber Deckel zur Seite geschwenkt, ein cremefarbenes Thermometer, ein orangefarbener Gurt mit senfgelber Ratsche, die cremefarbene verbrauchte Anode auf einer senfgelb-braunschwarzen Palette und eine orangefarbene Sackkarre mit braunschwarzen Rädern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (round(2 - near, 4), round(ahead, 4), round(up, 4))


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, z=None, **kw):
    """📦️ A square-edged bar between two corners in world rest metres."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, z or order(z0, x1, y1), **kw)


def lathe(f, id, bone, outline, ink, material, hollow=None, z=None, **kw):
    """🏺 A turned part about the upright axis of the cylinder: outer line (height above the deck, radius) upwards, `hollow` its inner line back down; the plan of the open strap hoop keeps its hole. Courses of the tank are ranked from the head down in the front and from the foot up in the plan, so that their edges bend the right way when it leans back."""
    r = max(q for _, q in outline)
    z = z or (order(-r, .3 - .01 * outline[0][0], DECK + outline[-1][0]) if bone == TANK else order(-r, r, DECK + outline[-1][0]))
    closed = [(outline[0][0], 0), *outline, (outline[-1][0], 0)]
    if not hollow:
        return f.turned(id, bone, closed, ink, material, z, **kw)
    f.turned(id, bone, closed, ink, material, z, d3=False, views=("elevation", "front") if bone == HOOP else kit.VIEWS, **kw)
    f.turned(id, bone, [*outline, *hollow], ink, material, z, views=())
    if bone != HOOP:
        return
    line = lambda points: "M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in points) + " Z"
    f.shape(("plan",), {**f.base(id, bone, ink, z), "kind": "path", "d": line(arc(0, 0, r, r)) + " " + line(arc(0, 0, hollow[0][1], hollow[0][1])[::-1])})


def nose(f, id, bone, y, z, stations, ink, material, rank=None, **kw):
    """🎯 A turned part lying ahead: stations (ahead, radius)."""
    r = max(q for _, q in stations)
    rank = rank or order(z - r, stations[-1][0], 1.7954 + stations[-1][0] / 100)
    f.run(id, bone, [(x, y, q, q, 2) for x, q in stations], ink, material, rank, zc=z, **kw)


def spindle(f, id, bone, x, y, stations, ink, material, z=None, **kw):
    """🧵 A turned part lying across: stations (lateral, radius) from right to left."""
    r = max(q for _, q in stations)
    f._loft(id, bone, [f.section(bone, (x, y, w), q, q, 2, (1, 0, 0), (0, 1, 0)) for w, q in stations], ink, material, z or order(stations[0][0], x + r, y + r), kw.pop("role", "body"), kit.VIEWS, True, kw)


def trace(f, id, r, stations, ink, material=SHEET, proud=.003, lift=0, n=2, **kw):
    """💧 A mark on the casing through (degrees from ahead towards the left, height above the deck, half width), `proud` of the radius r."""
    dense = []
    for a, b in zip(stations, stations[1:]):
        steps = max(1, math.ceil(abs(b[0] - a[0]) / 8))
        dense += [tuple(p + (q - p) * k / steps for p, q in zip(a, b)) for k in range(steps)]
    stations = [*dense, stations[-1]]
    turnings = [math.radians(a) for a, _, _ in stations]
    spot = [(r * math.cos(a), DECK + h, r * math.sin(a)) for a, (_, h, _) in zip(turnings, stations)]
    out = []
    for i, a in enumerate(turnings):
        along = kit.unit(kit.sub(spot[min(i + 1, len(spot) - 1)], spot[max(i - 1, 0)]))
        normal = (math.cos(a), 0, math.sin(a))
        out.append(f.section(TANK, spot[i], stations[i][2], proud, n, kit.cross(normal, along), normal))
    mid = turnings[len(turnings) // 2]
    z = (2.3005 + lift if math.sin(mid) < -.2 else 1.7, .3005 + lift if math.cos(mid) > .2 else -.3, 1.79 + lift if math.cos(mid) > .2 else DECK + max(h for _, h, _ in stations))
    f._loft(id, TANK, out, ink, material, z, kw.pop("role", "body"), kit.VIEWS, True, kw)


def neck(f, outline, bore, floor, mouth):
    """🕳️ The open flange: an orange neck in the round with a dark lining, (ahead, radius) in world rest metres."""
    local = [(x - .27, r) for x, r in outline]
    end = outline[-1][0]
    f.turned("flange-neck", NECK, [(local[0][0], 0), *local, (local[-1][0], 0)], OR, RUST, order(-.09, end, 1.795), d3=False)
    f.turned("flange-neck", NECK, [*local, (local[-1][0], bore), (local[0][0], bore)], OR, RUST, 0, views=())
    f.turned("flange-bore", NECK, [(floor - .27, 0), (floor - .27, bore), (mouth - .27, bore), (mouth - .27, 0)], BB, DARK, order(-bore, end + .0001, 1.7945), d3=False)
    f.turned("flange-bore", NECK, [(floor - .27, 0), (floor - .27, bore), (mouth - .27, bore), (mouth - .27, bore - .006), (floor - .262, bore - .006), (floor - .262, 0)], BB, DARK, 0, views=())


def webs(f, thick, wide):
    """🧡 The two strap legs from the hoop to opposite pallet edges."""
    f.board("strap-leg-left", LEFT, [(0, -wide), (1.0817, -wide), (1.0817, wide), (0, wide)], -thick, 0, OR, WEB, order(.304, .6, 1.044))
    f.board("strap-leg-right", RIGHT, [(0, -wide), (1.0817, -wide), (1.0817, wide), (0, wide)], 0, thick, OR, WEB, order(-.354, 0, 1.044))


def pallet_blocks(f, y0, y1, flare):
    """🧱 The nine blocks, each a little narrower at its head."""
    for i, (x0, x1) in enumerate(((-.6, -.455), (-.0725, .0725), (.455, .6)), 1):
        for j, (z0, z1) in enumerate(((-.4, -.3), (-.0725, .0725), (.3, .4)), 1):
            f.slab(f"block-{i}{j}", PAL, [(x0, y0), (x1, y0), (x1 - flare, y1), (x0 + flare, y1)], z0, z1, OR, PINE, order(z0, x1, y1))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for i, (z0, z1) in enumerate(((-.4, -.3), (-.0725, .0725), (.3, .4)), 1):
        box(f, f"bottom-board-{i}", PAL, -.6, .6, 0, .022, z0, z1, BB, PINE)
    pallet_blocks(f, .022, .1, .008)
    for i, (x0, x1) in enumerate(((-.6, -.455), (-.0725, .0725), (.455, .6)), 1):
        box(f, f"cross-board-{i}", PAL, x0, x1, .1, .122, -.4, .4, BB, PINE)
    for i, (z0, z1, ink) in enumerate(((-.4, -.255, MU), (-.2138, -.1138, OR), (-.0725, .0725, MU), (.1138, .2138, MU), (.255, .4, MU)), 1):
        box(f, f"deck-board-{i}", PAL, -.6, .6, .122, .144, z0, z1, ink, PINE)

    spindle(f, "anode-rod", ANODE, .47, .164, [(-.18, .014), (-.165, .012), (-.02, .0135), (.045, .011), (.055, .008), (.17, .0095), (.18, .006), (.2, .005)], CR, MAG, role="detail")
    spindle(f, "anode-wire", ANODE, .47, .164, [(.2, .005), (.3, .004)], BB, MAG, slender=True)
    spindle(f, "anode-head", ANODE, .47, .164, [(-.2, .017), (-.194, .02), (-.186, .02), (-.18, .016)], BB, MAG)

    lathe(f, "strap-hoop", HOOP, [(.9, .3045), (.95, .3045)], OR, WEB, hollow=[(.95, .2965), (.9, .2965)])
    webs(f, .008, .025)
    f.board("ratchet", RIGHT, [(.3, -.03), (.42, -.03), (.42, .03), (.3, .03)], .008, .024, MU, ZINC, order(-.36, -.35, .5))
    f.board("ratchet-lever", RIGHT, [(.315, -.021), (.395, -.021), (.395, .021), (.315, .021)], .024, .034, BB, ZINC, order(-.361, -.349, .51))

    lathe(f, "standing-ring", TANK, [(0, .222), (.012, .216), (.05, .21)], BB, CAP, hollow=[(.05, .19), (0, .2)])
    lathe(f, "casing", TANK, [(.08, .294), (1.5, .294)], TE, SHEET)
    lathe(f, "casing-gap", TANK, [(1.532, .294), (1.546, .294)], TE, SHEET)
    lathe(f, "casing-head", TANK, [(1.556, .294), (1.63, .294)], TE, SHEET)
    lathe(f, "hem-foot", TANK, [(.05, .296), (.056, .3), (.076, .3), (.082, .2955)], MU, SHEET)
    lathe(f, "hem-head", TANK, [(1.628, .2955), (1.634, .3), (1.654, .3), (1.66, .296)], MU, SHEET)
    lathe(f, "belt", TANK, [(1.5, .2965), (1.532, .2965)], CR, SHEET, role="detail")
    lathe(f, "belt-line", TANK, [(1.546, .2966), (1.556, .2966)], OR, SHEET)
    lathe(f, "cap", TANK, [(1.66, .294), (1.666, .3), (1.678, .299), (1.692, .29), (1.704, .272), (1.712, .245), (1.717, .2), (1.72, .13), (1.722, .034)], BB, CAP)
    lathe(f, "cap-outlet", TANK, [(1.72, .034), (1.726, .02), (1.732, .024), (1.746, .024), (1.75, .019)], MU, ZINC)
    lathe(f, "cap-bead", TANK, [(1.706, .252), (1.717, .252), (1.7205, .24)], MU, CAP, z=(2.25, .2833, 1.8661))
    lathe(f, "cap-crown", TANK, [(1.71, .226), (1.722, .226), (1.7235, .13)], BB, CAP, z=(2.226, .2832, 1.8662))

    for name, h, tail in (("cold-inlet", .12, .055), ("coil-return", .3, .125), ("coil-flow", .8, .1), ("circulation", 1.1, .135)):
        trace(f, f"lime-{name}", .294, [(-90, h, .031), (-90, h - .02, .029), (-90.6, h - .035, .015), (-90.4, h - .02 - tail * .55, .006), (-90, h - .02 - tail * .85, .009), (-90, h - .02 - tail, .004)] if tail > .06 else [(-90, h, .03), (-90, h - .02, .028), (-90, h - .034, .012), (-90, h - .04, .006)], CR)
        spindle(f, f"stub-{name}", TANK, 0, DECK + h, [(-.36, .02), (-.355, .024), (-.337, .024), (-.334, .015), (-.306, .017), (-.302, .021), (-.288, .021)], MU, ZINC)
    trace(f, "sensor-pocket", .294, [(-90, .56, .008), (-90, .545, .008)], BB)
    trace(f, "casing-seam", .294, [(-119, .083, .005), (-119, 1.498, .005)], BB, n=6, slender=True)
    trace(f, "type-plate", .2985, [(-61, 1.45, .062), (-61, 1.34, .062)], CR, n=14, lift=.0002, role="detail")
    for i, (h, w) in enumerate(((1.427, .044), (1.401, .044), (1.374, .044)), 1):
        trace(f, f"type-line-{i}", .3015, [(-61, h + .0055, w), (-61, h - .0055, w)], OR if i == 1 else BB, n=14, lift=.0003)
    trace(f, "strap-rub-side", .294, [(-126, .872, .003), (-104, .868, .009), (-76, .873, .007), (-52, .867, .003)], CR)
    trace(f, "strap-rub-front", .294, [(-38, .87, .003), (-14, .866, .008), (12, .872, .009), (40, .868, .003)], CR)
    trace(f, "scratch-side-1", .294, [(-112, 1.0, .003), (-104, 1.1, .008), (-100, 1.15, .003)], CR)
    trace(f, "scratch-side-2", .294, [(-66, .52, .003), (-57, .63, .008), (-52, .68, .003)], CR)
    trace(f, "scratch-front-1", .294, [(28, .52, .003), (38, .63, .008), (43, .69, .003)], CR)
    trace(f, "scratch-front-2", .294, [(-40, .56, .003), (-32, .65, .008), (-27, .7, .003)], CR)
    trace(f, "scratch-front-3", .294, [(-28, 1.36, .003), (-20, 1.41, .008), (-13, 1.44, .003)], CR)

    trace(f, "lime-run-flange", .294, [(-4, .25, .036), (-4, .205, .032), (-4.6, .188, .014), (-4.2, .15, .007), (-4, .115, .012), (-4, .1, .005)], CR)
    trace(f, "lime-run-flange-short", .294, [(9, .24, .02), (8, .2, .013), (8, .17, .006), (8, .15, .009), (8, .138, .004)], CR, lift=.0001)
    neck(f, [(.27, .078), (.334, .072), (.342, .076), (.346, .09), (.36, .09)], .057, .302, .356)
    f.orb("lime-crust", NECK, (.333, .403, 0), (.02, .012, .036), CR, DARK, (2.03, .3602, 1.7944))
    f.orb("rust-run-bore", NECK, (.333, .412, .024), (.016, .01, .012), OR, DARK, (2.02, .3603, 1.7943))
    for i, a in enumerate((45, 90, 135, 180, 225, 270, 315), 1):
        y, z = .444 + .074 * math.sin(math.radians(a)), .074 * math.cos(math.radians(a))
        nose(f, f"flange-hole-{i}", NECK, y, z, [(.352, .0075), (.3605, .0075)], BB, RUST, order(z - .0075, .3605, 1.7946))
    nose(f, "lid", LID, .444, .15, [(.36, .086), (.363, .09), (.37, .09), (.372, .087)], MU, RUST)
    nose(f, "lid-bloom", LID, .436, .158, [(.368, .046), (.3735, .043)], OR, RUST, order(.112, .3735, 1.7948))
    f.orb("lid-lime", LID, (.373, .43, .144), (.003, .012, .026), CR, RUST, (1.9, .376, 1.7947))
    for i, a in enumerate((0, 45, 90, 135, 225, 270, 315), 1):
        y, z = .444 + .074 * math.sin(math.radians(a)), .15 + .074 * math.cos(math.radians(a))
        nose(f, f"lid-hole-{i}", LID, y, z, [(.366, .0075), (.3738, .0075)], BB, RUST, order(z - .0075, .3738, 1.7947))
    nose(f, "lid-bolt", LID, .444, .075, [(.37, .013), (.38, .011)], BB, ZINC)

    nose(f, "dial-case", TANK, 1.344, 0, [(.288, .036), (.294, .04), (.311, .04), (.315, .036)], BB, ZINC)
    nose(f, "dial-face", TANK, 1.344, 0, [(.308, .032), (.3158, .032)], CR, ZINC, role="detail")
    f.run("dial-hot", TANK, [(.31, 1.357, .011, .007, 2), (.3163, 1.357, .011, .007, 2)], OR, ZINC, (2.04, .3164, 1.79997), zc=.018)
    f.path("dial-needle", TANK, [(.3165, 1.338, .009, .003), (.3165, 1.36, -.02, .002)], BB, ZINC, (2.04, .3166, 1.79998), n=5)

    for tag, z in (("left", .17), ("right", -.17)):
        f.path(f"truck-rail-{tag}", TRUCK, [(-1.01, 0, z, .0165), (-1.01, .55, z, .016), (-1.01, 1.09, z, .0145), (-1.016, 1.135, z, .0145), (-1.034, 1.162, z, .0145), (-1.06, 1.172, z, .0145)], OR, STEEL, order(z - .015, -.995, 1.18))
        f.path(f"truck-grip-{tag}", TRUCK, [(-1.052, 1.172, z, .016), (-1.075, 1.172, z, .0155), (-1.13, 1.172, z, .0145), (-1.15, 1.172, z, .013)], BB, TYRE, order(z - .016, -1.05, 1.188))
    for i, y in enumerate((.258, .628, 1.008), 1):
        box(f, f"truck-bar-{i}", TRUCK, -.995, -.98, y, y + .04, -.185, .185, MU, STEEL, (2.186, -.98, y + .04))
    f.slab("truck-toe", TRUCK, [(-.995, 0), (-.68, 0), (-.68, .004), (-.7, .008), (-.995, .008)], -.185, .185, MU, STEEL, (2.187, -.68, .008))
    spindle(f, "truck-axle", TRUCK, -1.02, .108, [(-.21, .012), (.21, .012)], BB, ZINC)
    for tag, s in (("left", 1), ("right", -1)):
        ends = lambda *q: sorted((s * w, r) for w, r in q)
        spindle(f, f"wheel-{tag}", TRUCK, -1.02, .108, ends((.215, .1), (.222, .108), (.258, .108), (.265, .1)), BB, TYRE, (2.45, -.912, .216) if s < 0 else order(.215, -.912, .216))
        spindle(f, f"wheel-disc-{tag}", TRUCK, -1.02, .108, ends((.207, .062), (.267, .062)), CR, ZINC, (2.451, -.9121, .1) if s < 0 else order(.216, -.9121, .1))
        spindle(f, f"wheel-hub-{tag}", TRUCK, -1.02, .108, ends((.203, .026), (.27, .024)), OR, ZINC, (2.452, -.9122, .101) if s < 0 else order(.217, -.9122, .101))
    f.write(decisions(("The rocket: a teal cylinder between mustard hems with a cream belt and an orange line under a brown-black domed cap; low at the front the orange flange with its dark bore and cream lime crust and the mustard lid beside it as a figure eight; four mustard caps in a line, each over a cream lime drip; one orange strap falling to opposite corners of the mustard pallet; the orange hand truck behind it.", "Die Rakete: ein petrolfarbener Zylinder zwischen senfgelben Säumen mit cremefarbenem Gürtel und orangefarbener Linie unter einer braunschwarzen gewölbten Haube; unten vorn der orangefarbene Flansch mit dunkler Öffnung und cremefarbener Kalkkruste, der senfgelbe Deckel daneben als liegende Acht; vier senfgelbe Kappen in einer Reihe, jede über einem cremefarbenen Kalktropfen; ein orangefarbener Gurt zu gegenüberliegenden Ecken der senfgelben Palette; dahinter die orangefarbene Sackkarre."),
                      ("Height 1.75 m and diameter 0.60 m as built; the casing is 6 mm slimmer in radius so that hems and strap stand proud. Strap 50 x 8 mm instead of 50 x 3 mm, empty bolt holes 15 mm, scratches up to 16 mm wide, lime drips up to 62 mm wide. Pen 0.18 mm.", "Höhe 1,75 m und Durchmesser 0,60 m wie gebaut; der Mantel ist im Radius 6 mm schlanker, damit Säume und Gurt vorstehen. Gurt 50 x 8 mm statt 50 x 3 mm, leere Schraubenlöcher 15 mm, Kratzer bis 16 mm breit, Kalktropfen bis 62 mm breit. Stift 0,18 mm."),
                      ("Truck tubes are round and bend into the grips; blocks taper to their heads; the type plate has three bars; the dial has one hot field and a needle.", "Die Rohre der Karre sind rund und biegen in die Griffe; Klötze verjüngen sich nach oben; das Typenschild hat drei Balken; das Thermometer ein Warmfeld und einen Zeiger."),
                      ("Wood grain, nails, dial ticks, pits of the anode, the ribs of the cap.", "Maserung, Nägel, Teilstriche, Narben der Anode, die Rippen der Haube.")),
            decisions(("The same parts as flat inks in the round: the flange is an open neck with a dark lining 54 mm deep, standing ring and strap hoop are open rings.", "Dieselben Teile als flache Farben im Raum: der Flansch ist ein offener Hals mit dunkler Auskleidung, 54 mm tief, Standring und Gurtring sind offene Ringe."),
                      ("Standing ring wall 20 mm, strap 8 mm, belts and marks 2 to 6 mm proud of the casing.", "Wand des Standrings 20 mm, Gurt 8 mm, Gürtel und Spuren 2 bis 6 mm vor dem Mantel."),
                      ("Lime, scratches and labels are flat lenses and plates on the casing; the bore ends in a dark floor before the casing.", "Kalk, Kratzer und Schilder sind flache Linsen und Platten auf dem Mantel; die Öffnung endet in einem dunklen Boden vor dem Mantel."),
                      ("The tank, foam and coil inside, bolt threads, the ratchet drum.", "Behälter, Schaum und Wendel im Inneren, Gewinde, die Ratschentrommel.")), notes=NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (z0, z1) in enumerate(((-.4, -.3), (-.0725, .0725), (.3, .4)), 1):
        f.slab(f"runner-{i}", PAL, [(-.6, 0), (.6, 0), (.6, .1), (.455, .1), (.455, .028), (.0725, .028), (.0725, .1), (-.0725, .1), (-.0725, .028), (-.455, .028), (-.455, .1), (-.6, .1)], z0, z1, OR, PINE, order(z0, .6, .1))
    for i, (x0, x1) in enumerate(((-.6, -.455), (-.0725, .0725), (.455, .6)), 1):
        box(f, f"cross-board-{i}", PAL, x0, x1, .1, .12, -.4, .4, BB, PINE)
    for i, (z0, z1) in enumerate(((-.4, -.252), (-.21, -.115), (-.075, .075), (.115, .21), (.252, .4)), 1):
        box(f, f"deck-board-{i}", PAL, -.6, .6, .12, .144, z0, z1, OR if i == 2 else MU, PINE)

    spindle(f, "anode-rod", ANODE, .47, .16, [(-.17, .016), (.05, .016), (.06, .011), (.3, .01)], CR, MAG, role="detail")
    spindle(f, "anode-head", ANODE, .47, .164, [(-.2, .02), (-.17, .02)], BB, MAG)

    lathe(f, "strap-hoop", HOOP, [(.898, .308), (.952, .308)], OR, WEB, hollow=[(.952, .294), (.898, .294)])
    webs(f, .014, .027)
    f.board("ratchet", RIGHT, [(.29, -.03), (.43, -.03), (.43, .03), (.29, .03)], .014, .036, MU, ZINC, order(-.36, -.35, .5))

    lathe(f, "standing-ring", TANK, [(0, .222), (.05, .21)], BB, CAP, hollow=[(.05, .18), (0, .19)])
    lathe(f, "casing", TANK, [(.08, .294), (1.485, .294)], TE, SHEET)
    lathe(f, "casing-head", TANK, [(1.53, .294), (1.625, .294)], TE, SHEET)
    lathe(f, "hem-foot", TANK, [(.05, .3), (.085, .3)], MU, SHEET)
    lathe(f, "hem-head", TANK, [(1.62, .3), (1.655, .3)], MU, SHEET)
    lathe(f, "belt", TANK, [(1.485, .2985), (1.53, .2985)], CR, SHEET, role="detail")
    lathe(f, "cap", TANK, [(1.655, .3), (1.678, .298), (1.698, .28), (1.712, .24), (1.72, .16), (1.722, .04)], BB, CAP)
    lathe(f, "cap-outlet", TANK, [(1.72, .03), (1.75, .026)], MU, ZINC)

    for name, h, tail in (("cold-inlet", .12, .05), ("coil-return", .3, .13), ("coil-flow", .8, .13), ("circulation", 1.1, .13)):
        trace(f, f"lime-{name}", .295, [(-90, h, .038), (-90, h - .025, .034), (-90, h - .02 - tail * .5, .015), (-90, h - .02 - tail * .85, .017), (-90, h - .02 - tail, .007)] if tail > .06 else [(-90, h, .036), (-90, h - .022, .032), (-90, h - .035, .015)], CR, proud=.0055)
        spindle(f, f"stub-{name}", TANK, 0, DECK + h, [(-.36, .025), (-.33, .025), (-.328, .019), (-.288, .021)], MU, ZINC)
    trace(f, "type-plate", .2985, [(-61, 1.445, .064), (-61, 1.33, .064)], CR, n=14, lift=.0002, proud=.0055, role="detail")
    trace(f, "type-line", .304, [(-61, 1.412, .044), (-61, 1.382, .044)], OR, n=14, lift=.0003, proud=.004)
    trace(f, "scratch-side", .295, [(-66, .52, .007), (-56, .64, .015), (-51, .7, .007)], CR, proud=.0055)
    trace(f, "scratch-front", .295, [(27, .54, .007), (37, .66, .015), (42, .72, .007)], CR, proud=.0055)

    trace(f, "lime-run-flange", .295, [(-3, .24, .042), (-3, .195, .038), (-3, .165, .016), (-3, .125, .018), (-3, .1, .008)], CR, proud=.0055)
    neck(f, [(.27, .08), (.332, .076), (.34, .09), (.36, .09)], .06, .305, .355)
    f.orb("lime-crust", NECK, (.335, .4, 0), (.02, .016, .036), CR, DARK, (2.03, .3602, 1.7944))
    nose(f, "lid", LID, .444, .15, [(.36, .09), (.375, .09)], MU, RUST)
    nose(f, "lid-bloom", LID, .444, .156, [(.366, .045), (.379, .042)], OR, RUST, order(.111, .379, 1.7948))
    nose(f, "lid-bolt", LID, .444, .075, [(.364, .016), (.381, .016)], BB, ZINC)
    nose(f, "dial-case", TANK, 1.344, 0, [(.288, .045), (.312, .045)], BB, ZINC)
    nose(f, "dial-face", TANK, 1.344, 0, [(.296, .029), (.3155, .029)], CR, ZINC, role="detail")

    for tag, z in (("left", .17), ("right", -.17)):
        f.path(f"truck-rail-{tag}", TRUCK, [(-1.01, 0, z, .018), (-1.01, 1.09, z, .0165), (-1.02, 1.145, z, .0165), (-1.058, 1.17, z, .0165)], OR, STEEL, order(z - .016, -.994, 1.18))
        f.path(f"truck-grip-{tag}", TRUCK, [(-1.045, 1.17, z, .018), (-1.15, 1.17, z, .017)], BB, TYRE, order(z - .018, -1.045, 1.188))
    for i, y in enumerate((.258, .988), 1):
        box(f, f"truck-bar-{i}", TRUCK, -.998, -.98, y, y + .05, -.186, .186, MU, STEEL, (2.189, -.98, y + .05))
    box(f, "truck-toe", TRUCK, -.995, -.68, 0, .015, -.186, .186, MU, STEEL, (2.19, -.68, .015))
    spindle(f, "truck-axle", TRUCK, -1.02, .108, [(-.212, .016), (.212, .016)], BB, ZINC)
    for tag, s in (("left", 1), ("right", -1)):
        ends = lambda *q: sorted((s * w, r) for w, r in q)
        spindle(f, f"wheel-{tag}", TRUCK, -1.02, .108, ends((.21, .108), (.265, .108)), BB, TYRE, (2.45, -.912, .216) if s < 0 else order(.21, -.912, .216))
        spindle(f, f"wheel-disc-{tag}", TRUCK, -1.02, .108, ends((.206, .055), (.269, .055)), CR, ZINC, (2.451, -.9121, .1) if s < 0 else order(.211, -.9121, .1))
    f.write(decisions(("The teal rocket with black cap, mustard hems and one cream belt; the figure eight of dark orange flange and mustard lid; four mustard caps with cream drips; the orange strap and the orange truck.", "Die petrolfarbene Rakete mit schwarzer Haube, senfgelben Säumen und einem cremefarbenen Gürtel; die liegende Acht aus dunklem orangefarbenem Flansch und senfgelbem Deckel; vier senfgelbe Kappen mit cremefarbenen Tropfen; der orangefarbene Gurt und die orangefarbene Karre."),
                      ("Overall size as built. Strap 54 x 14 mm instead of 50 x 3 mm, lid 15 mm, caps 50 mm, hems 35 mm, scratches 30 mm, lime drips up to 76 mm wide, anode rod 32 mm. Pen 0.13 mm.", "Gesamtmaß wie gebaut. Gurt 54 x 14 mm statt 50 x 3 mm, Deckel 15 mm, Kappen 50 mm, Säume 35 mm, Kratzer 30 mm, Kalktropfen bis 76 mm breit, Anodenstab 32 mm. Stift 0,13 mm."),
                      ("Blocks and bottom boards are one runner each; two cross bars on the truck; the lid shows one rust bloom and its bolt; two scratches for five; the type plate has one bar.", "Klötze und Bodenbretter sind je eine Kufe; zwei Querstreben an der Karre; der Deckel zeigt einen Rostfleck und seine Schraube; zwei Kratzer statt fünf; das Typenschild hat einen Balken."),
                      ("Bolt holes, casing seam, strap rub, sensor pocket, needle, ratchet lever.", "Schraubenlöcher, Mantelfalz, Scheuerspur, Fühlerhülse, Zeiger, Ratschenhebel.")),
            decisions(("The same parts in the round: open neck with a dark lining, open standing ring, open hoop.", "Dieselben Teile im Raum: offener Hals mit dunkler Auskleidung, offener Standring, offener Gurtring."),
                      ("Standing ring wall 30 mm, toe plate 15 mm, marks 6 mm proud of the casing.", "Wand des Standrings 30 mm, Schaufel 15 mm, Spuren 6 mm vor dem Mantel."),
                      ("Runners are comb-shaped plates; wheels are plain discs with a cream disc through them.", "Kufen sind kammförmige Platten; Räder sind schlichte Scheiben mit durchgehender cremefarbener Scheibe."),
                      ("Tank, foam and coil inside, the hub of the wheels.", "Behälter, Schaum und Wendel im Inneren, die Naben der Räder.")))


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (z0, z1) in enumerate(((-.4, -.3), (-.0725, .0725), (.3, .4)), 1):
        box(f, f"runner-{i}", PAL, -.6, .6, 0, .095, z0, z1, OR, PINE)
    box(f, "deck", PAL, -.6, .6, .095, .144, -.4, .4, MU, PINE)
    lathe(f, "standing-ring", TANK, [(0, .22), (.05, .22)], BB, CAP)
    lathe(f, "casing", TANK, [(.05, .296), (1.4, .296)], TE, SHEET)
    lathe(f, "casing-head", TANK, [(1.46, .296), (1.59, .296)], TE, SHEET)
    lathe(f, "belt", TANK, [(1.4, .3), (1.46, .3)], CR, SHEET, role="detail")
    lathe(f, "hem-head", TANK, [(1.585, .3), (1.64, .3)], MU, SHEET)
    lathe(f, "cap", TANK, [(1.64, .3), (1.685, .285), (1.72, .22), (1.72, .04)], BB, CAP)
    lathe(f, "cap-outlet", TANK, [(1.715, .036), (1.75, .03)], MU, ZINC)
    for name, h in (("cold-inlet", .12), ("coil-return", .3), ("coil-flow", .8), ("circulation", 1.1)):
        spindle(f, f"stub-{name}", TANK, 0, DECK + h, [(-.36, .03), (-.28, .03)], MU, ZINC)
    trace(f, "lime-side", .298, [(-90, 1.1, .055), (-90, 1.05, .05), (-90, 1.0, .026), (-90, .93, .028), (-90, .9, .015)], CR, proud=.009)
    trace(f, "lime-front", .298, [(-3, .24, .06), (-3, .19, .054), (-3, .15, .027), (-3, .1, .029), (-3, .075, .015)], CR, proud=.009)
    neck(f, [(.27, .09), (.36, .09)], .058, .31, .354)
    nose(f, "lid", LID, .444, .15, [(.36, .09), (.39, .09)], MU, RUST)
    for tag, z0, z1 in (("left", .162, .21), ("right", -.21, -.162)):
        box(f, f"truck-rail-{tag}", TRUCK, -1.025, -.98, 0, 1.15, z0, z1, OR, STEEL)
        box(f, f"truck-grip-{tag}", TRUCK, -1.15, -.98, 1.142, 1.188, z0, z1, BB, TYRE)
    box(f, "truck-bar", TRUCK, -1.02, -.985, .94, 1.03, -.163, .163, MU, STEEL)
    box(f, "truck-toe", TRUCK, -.985, -.68, 0, .03, -.21, .21, MU, STEEL, (2.211, -.68, .03))
    for tag, s in (("left", 1), ("right", -1)):
        ends = lambda *q: sorted((s * w, r) for w, r in q)
        spindle(f, f"wheel-{tag}", TRUCK, -1.02, .108, ends((.21, .108), (.262, .108)), BB, TYRE, (2.45, -.912, .216) if s < 0 else order(.21, -.912, .216))
        spindle(f, f"wheel-disc-{tag}", TRUCK, -1.02, .108, ends((.209, .05), (.268, .05)), CR, ZINC, (2.451, -.9121, .1) if s < 0 else order(.211, -.9121, .1))
    f.write(decisions(("A teal cylinder under a black cap with a mustard hem and a cream belt; orange flange with a dark bore and the mustard lid beside it; four mustard caps; one cream lime drip on each face; the orange truck behind a mustard pallet.", "Ein petrolfarbener Zylinder unter schwarzer Haube mit senfgelbem Saum und cremefarbenem Gürtel; orangefarbener Flansch mit dunkler Öffnung und dem senfgelben Deckel daneben; vier senfgelbe Kappen; je ein cremefarbener Kalktropfen auf jeder Seite; die orangefarbene Karre hinter einer senfgelben Palette."),
                      ("Overall size as built. Caps 60 mm instead of 48 mm, lid 30 mm instead of 12 mm, hem 55 mm, belt 60 mm, truck tubes 48 mm instead of 30 mm, lime drips up to 110 mm wide. Pen 0.1 mm.", "Gesamtmaß wie gebaut. Kappen 60 mm statt 48 mm, Deckel 30 mm statt 12 mm, Saum 55 mm, Gürtel 60 mm, Rohre der Karre 48 mm statt 30 mm, Kalktropfen bis 110 mm breit. Stift 0,1 mm."),
                      ("The pallet is a slab on three runners; the truck keeps one cross bar; two lime drips stand for six.", "Die Palette ist eine Platte auf drei Kufen; die Karre behält eine Querstrebe; zwei Kalktropfen stehen für sechs."),
                      ("Strap, anode, dial, type plate, scratches, foot hem, as in the realistic drawing of this scale where the strap is left out.", "Gurt, Anode, Thermometer, Typenschild, Kratzer, Fußsaum; auch die realistische Zeichnung dieses Maßstabs lässt den Gurt weg.")),
            decisions(("The same parts in the round; the flange is an open neck, the truck an open frame.", "Dieselben Teile im Raum; der Flansch ist ein offener Hals, die Karre ein offener Rahmen."),
                      ("Toe plate 30 mm, marks 11 mm proud of the casing.", "Schaufel 30 mm, Spuren 11 mm vor dem Mantel."),
                      ("Standing ring as a plinth, truck tubes square.", "Standring als Sockel, Rohre der Karre eckig."),
                      ("Truck axle, gaps between the deck boards.", "Achse der Karre, Fugen zwischen den Deckbrettern.")))


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "deck", PAL, -.6, .6, 0, .144, -.4, .4, MU, PINE)
    lathe(f, "casing", TANK, [(0, .3), (1.59, .3)], TE, SHEET)
    lathe(f, "cap", TANK, [(1.59, .3), (1.69, .3), (1.75, .24)], BB, CAP)
    nose(f, "flange", NECK, .444, 0, [(.28, .1), (.36, .1)], OR, RUST)
    for tag, z0, z1 in (("left", .115, .205), ("right", -.205, -.115)):
        box(f, f"truck-rail-{tag}", TRUCK, -1.055, -.98, .008, 1.1, z0, z1, OR, STEEL)
    box(f, "truck-head", TRUCK, -1.055, -.98, 1.09, 1.188, -.205, .205, OR, STEEL)
    for tag, z0, z1 in (("left", .2, .28), ("right", -.28, -.2)):
        spindle(f, f"wheel-{tag}", TRUCK, -1.02, .108, [(z0, .108), (z1, .108)], BB, TYRE, (2.45, -.912, .216) if z0 < 0 else order(z0, -.912, .216))
    f.write(decisions(("Five colour blocks: teal cylinder, black cap, mustard pallet, one orange dot for the flange, the orange truck on black wheels.", "Fünf Farbblöcke: petrolfarbener Zylinder, schwarze Haube, senfgelbe Palette, ein orangefarbener Punkt für den Flansch, die orangefarbene Karre auf schwarzen Rädern."),
                      ("Overall size as built. Cap 160 mm high instead of 90 mm, flange 200 mm across instead of 180 mm, truck legs 90 x 75 mm instead of 30 mm, wheels 80 mm instead of 50 mm wide. Pen 0.1 mm.", "Gesamtmaß wie gebaut. Haube 160 mm hoch statt 90 mm, Flansch 200 mm statt 180 mm breit, Holme der Karre 90 x 75 mm statt 30 mm, Räder 80 mm statt 50 mm breit. Stift 0,1 mm."),
                      ("Standing ring and casing are one cylinder, the pallet one block, neck and lid one disc, the truck a portal of three bars.", "Standring und Mantel sind ein Zylinder, die Palette ein Block, Hals und Deckel eine Scheibe, die Karre ein Portal aus drei Balken."),
                      ("Bore, lid, caps, belt, lime, strap, anode, dial, outlet, toe plate.", "Öffnung, Deckel, Kappen, Gürtel, Kalk, Gurt, Anode, Thermometer, Abgang, Schaufel.")),
            decisions(("The same blocks in the round.", "Dieselben Blöcke im Raum."),
                      ("Sizes as in the drawing; no part under 75 mm.", "Maße wie in der Zeichnung; kein Teil unter 75 mm."),
                      ("Cap with one chamfer; closed flange stub.", "Haube mit einer Fase; geschlossener Flanschstutzen."),
                      ("Everything smaller than 75 mm.", "Alles, was kleiner als 75 mm ist.")))


for scale in (s50, s100, s200, s500):
    scale()
