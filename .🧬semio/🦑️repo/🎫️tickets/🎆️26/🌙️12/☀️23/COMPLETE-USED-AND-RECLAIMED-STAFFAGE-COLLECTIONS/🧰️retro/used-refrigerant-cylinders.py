"""🧯️ Retro: used recovery cylinders chained in a black steel pallet, teal and burnt-orange bodies under mustard caps with open guards, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-refrigerant-cylinders.md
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

SLUG = "used-refrigerant-cylinders"
FOLDER = next(kit.CATALOG.glob("*/" + SLUG)).relative_to(kit.CATALOG).as_posix()
PA, FO, SC, MA = "pallet", "forks", "scale", "machine"
R27, M27, L27, SV, M12, L12 = "cylinder-27-right", "cylinder-27-mid", "cylinder-27-left", "cylinder-12-service", "cylinder-12-mid", "cylinder-12-left"
GREY, YELLOW, BRASS, WHEEL, ZINC, FORK, RUBBER, ALU, HOUSE, ABS = "grey-enamel", "yellow-enamel", "brass", "handwheel-plastic", "galvanised-steel", "fork-steel", "hose-rubber", "platform-aluminium", "machine-housing", "display-abs"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
UPRIGHT = ("elevation", "front")
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used refrigerant recovery cylinders: teal bodies for the tall rear row, burnt orange for the short front row, mustard caps and open guards over a brown-black well with cream valves, an open brown-black steel frame around a cream deck on burnt-orange runners, burnt-orange forks, a teal recovery machine and one mustard and one burnt-orange hose.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Kältemittel-Recyclingflaschen gezeichnet: petrolfarbene Körper für die hohe hintere Reihe, gebranntorange für die niedrige vordere, senfgelbe Kappen und offene Schutzkragen über einer braunschwarzen Mulde mit cremefarbenen Ventilen, ein offener braunschwarzer Stahlrahmen um ein cremefarbenes Deck auf gebranntorangen Kufen, gebranntorange Gabelzinken, ein petrolfarbenes Absauggerät sowie ein senfgelber und ein gebranntoranger Schlauch."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (round(2 - near, 4), round(ahead, 4), round(up, 4))


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦️ A square-edged bar or casing between hand-set faces."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)


def prism(f, id, bone, outline, z0, z1, ink, material, **kw):
    """🔶️ A hand-set side outline swept across."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(p[0] for p in outline), max(p[1] for p in outline)), **kw)


def standing(f, id, bone, cx, cz, stations, ink, material, **kw):
    """🗼️ A turned part standing upright: stations (height, radius)."""
    r = max(s[1] for s in stations)
    f.stack(id, bone, [(y, cx, q, q, 2) for y, q in stations], ink, material, order(cz - r, cx + r, stations[-1][0]), zc=cz, **kw)


def lying(f, id, bone, y, z, stations, ink, material, **kw):
    """🥖️ A turned part lying ahead: stations (ahead, radius)."""
    r = max(s[1] for s in stations)
    f.run(id, bone, [(x, y, q, q, 2) for x, q in stations], ink, material, order(z - r, stations[-1][0], y + r), zc=z, **kw)


def hoop(f, id, bone, cx, cz, y0, y1, r0, r1, ink, material):
    """⭕️ An open rolled ring standing upright: a turned wall in the round, a ring with a hole in the plan."""
    z = order(cz - r1, cx + r1, y1)
    f.stack(id, bone, [(y0, cx, r1, r1, 2), (y1, cx, r1, r1, 2)], ink, material, z, zc=cz, views=UPRIGHT, d3=False)
    d = lambda points: "M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in points) + " Z"
    f.shape(("plan",), {**f.base(id, bone, ink, z), "kind": "path", "d": d(arc(cx, cz, r1, r1)) + " " + d(list(reversed(arc(cx, cz, r0, r0))))})
    ox, oy, oz = f.rest[bone]["o"]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": kit.pts([(y0 - oy, r0), (y1 - oy, r0), (y1 - oy, r1), (y0 - oy, r1), (y0 - oy, r0)]), "axis": [0, 1, 0], "origin": [kit.r5(cx - ox), 0, kit.r5(cz - oz)]})


def rolled(f, id, bone, cx, cz, r0, r1, a0, a1, y0, y1, ink, material, n=8, **kw):
    """🛡️ A rolled plate on a cylinder between two angles (degrees from ahead towards the left), pushed up from y0 to y1."""
    ox, oy, oz = f.rest[bone]["o"]
    ring = arc(cx, cz, r1, r1, a0, a1, n) + arc(cx, cz, r0, r0, a1, a0, n)
    f.board(id, bone, [(x - ox, z - oz) for x, z in ring], y0 - oy, y1 - oy, ink, material, order(min(p[1] for p in ring), max(p[0] for p in ring), y1), **kw)


def wire(f, id, bone, stations, ink, material, **kw):
    """🪢️ A cable, chain or stroke through hand-set points (x, y, z, radius)."""
    f.path(id, bone, stations, ink, material, order(min(s[2] - s[3] for s in stations), max(s[0] + s[3] for s in stations), max(s[1] + s[3] for s in stations)), **kw)


def hose(f, id, bone, u0, u1, v, w, r, ahead, ink, **kw):
    """🐍️ A hose piece along its own bone, `v` off the bone and `w` beside it."""
    f.limb(id, bone, [(u0, v, r, r, 2, w), (u1, v, r, r, 2, w)], ink, RUBBER, order(-.31 + w - r, ahead, .9), **kw)


def stamp(f, id, bone, cx, cz, a, r0, y0, r1, y1, r, **kw):
    """🔏️ One punched stroke of the test stamp up the slope of a shoulder."""
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    wire(f, id, bone, [(cx + r0 * c, y0, cz + r0 * s, r), (cx + r1 * c, y1, cz + r1 * s, r)], BB, YELLOW, **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for side, z0, z1 in [("right", -.44, -.36), ("left", .36, .44)]:
        z = order(z0, .68, .1)
        f.slab(f"runner-{side}", PA, [(0, 0), (.68, 0), (.68, .1), (0, .1)], z0, z1, OR, ZINC, z, d3=False)
        f.solid(f"runner-{side}", "extrude", PA, OR, ZINC, "body", {"profile": [[0, z0], [.1, z0], [.1, z1], [0, z1]], "holes": [[[.012, z0 + .012], [.012, z1 - .012], [.088, z1 - .012], [.088, z0 + .012]]], "plane": "yz", "from": 0, "to": .68})
        f.flat("front", f"runner-{side}-mouth", PA, [(z0 + .012, .012), (z1 - .012, .012), (z1 - .012, .088), (z0 + .012, .088)], BB, .681, role="body")
    wire(f, "runner-rust-1", PA, [(.05, .016, -.441, .005), (.13, .03, -.441, .005), (.2, .014, -.441, .005)], BB, ZINC, slender=True)
    wire(f, "runner-rust-2", PA, [(.47, .012, -.441, .005), (.53, .026, -.441, .005), (.62, .018, -.441, .005)], BB, ZINC, slender=True)
    box(f, "deck", PA, 0, .68, .1, .14, -.5, .5, CR, ZINC, role="detail")
    for side, z0, z1 in [("right", -.5, -.46), ("left", .46, .5)]:
        prism(f, f"post-rear-{side}", PA, [(0, .14), (.044, .14), (.032, .84), (0, .84)], z0, z1, BB, ZINC)
        prism(f, f"post-front-{side}", PA, [(.636, .14), (.68, .14), (.68, .84), (.648, .84)], z0, z1, BB, ZINC)
        for level, y0, y1 in [("mid", .44, .48), ("top", .8, .84)]:
            box(f, f"rail-{side}-{level}", PA, .03, .65, y0, y1, z0 + .004, z1 - .004, BB, ZINC)
    for level, y0, y1 in [("mid", .44, .48), ("top", .8, .84)]:
        box(f, f"rail-rear-{level}", PA, .002, .036, y0, y1, -.46, .46, BB, ZINC)
    links = []
    for i in range(12):
        z = -.46 + i * .0766
        links += [(.66, .42, z, .005), (.66, .42, z + .014, .011), (.66, .42, z + .056, .011), (.66, .42, z + .07, .005)]
    wire(f, "chain", PA, links, MU, ZINC)

    def tall(b, cz):
        cx = .239
        hoop(f, f"{b}-foot-ring", b, cx, cz, .14, .186, .113, .125, MU, GREY)
        standing(f, f"{b}-shell", b, cx, cz, [(.152, .055), (.164, .1), (.186, .134), (.215, .149), (.565, .149)], TE, GREY)
        standing(f, f"{b}-girth-weld", b, cx, cz, [(.384, .1505), (.396, .1505)], MU, GREY)
        standing(f, f"{b}-shoulder", b, cx, cz, [(.565, .14), (.588, .135), (.61, .116), (.626, .092)], MU, YELLOW)
        standing(f, f"{b}-well", b, cx, cz, [(.62, .102), (.632, .102)], BB, YELLOW)
        hoop(f, f"{b}-guard-band", b, cx, cz, .632, .655, .083, .095, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-left", b, cx, cz, .083, .095, 40, 140, .655, .737, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-right", b, cx, cz, .083, .095, 220, 320, .655, .737, MU, YELLOW)
        hoop(f, f"{b}-guard-hoop", b, cx, cz, .737, .753, .079, .095, MU, YELLOW)
        standing(f, f"{b}-boss", b, cx, cz, [(.632, .032), (.66, .026)], CR, BRASS, role="detail")
        for name, dz, ink in [("liquid", -.03, TE), ("vapour", .03, OR)]:
            box(f, f"{b}-valve-{name}", b, cx - .013, cx + .013, .66, .71, cz + dz - .013, cz + dz + .013, CR, BRASS, role="detail")
            standing(f, f"{b}-wheel-{name}", b, cx, cz + dz, [(.71, .02), (.716, .023), (.727, .023)], ink, WHEEL)
            lying(f, f"{b}-port-{name}", b, .685, cz + dz, [(cx + .013, .009), (cx + .04, .009), (cx + .042, .012), (cx + .056, .012)], MU, BRASS)

    def short(b, cz):
        cx = .509
        hoop(f, f"{b}-foot-ring", b, cx, cz, .14, .181, .088, .1, MU, GREY)
        standing(f, f"{b}-shell", b, cx, cz, [(.152, .042), (.162, .078), (.18, .103), (.202, .114), (.485, .114)], OR, GREY)
        standing(f, f"{b}-girth-weld", b, cx, cz, [(.337, .1155), (.348, .1155)], MU, GREY)
        standing(f, f"{b}-shoulder", b, cx, cz, [(.485, .106), (.503, .103), (.519, .093), (.53, .082)], MU, YELLOW)
        standing(f, f"{b}-well", b, cx, cz, [(.524, .092), (.535, .092)], BB, YELLOW)
        hoop(f, f"{b}-guard-band", b, cx, cz, .535, .554, .073, .085, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-left", b, cx, cz, .073, .085, 42, 138, .554, .64, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-right", b, cx, cz, .073, .085, 222, 318, .554, .64, MU, YELLOW)
        hoop(f, f"{b}-guard-hoop", b, cx, cz, .64, .656, .069, .085, MU, YELLOW)
        standing(f, f"{b}-boss", b, cx, cz, [(.535, .032), (.56, .026)], CR, BRASS, role="detail")
        for name, dz, ink in [("liquid", -.03, TE), ("vapour", .03, OR)]:
            box(f, f"{b}-valve-{name}", b, cx - .013, cx + .013, .56, .61, cz + dz - .013, cz + dz + .013, CR, BRASS, role="detail")
            standing(f, f"{b}-wheel-{name}", b, cx, cz + dz, [(.61, .02), (.616, .023), (.627, .023)], ink, WHEEL)
            lying(f, f"{b}-port-{name}", b, .585, cz + dz, [(cx + .013, .009), (cx + .04, .009), (cx + .042, .012), (cx + .056, .012)], MU, BRASS)

    tall(R27, -.31)
    tall(M27, 0)
    tall(L27, .31)
    short(SV, -.31)
    short(M12, 0)
    short(L12, .31)
    rolled(f, f"{R27}-label", R27, .239, -.31, .143, .152, 250, 283, .295, .37, CR, GREY, role="detail")
    rolled(f, f"{R27}-label-stub", R27, .239, -.31, .143, .152, 283, 296, .33, .37, CR, GREY, n=4, role="detail")
    rolled(f, f"{R27}-scuff-1", R27, .239, -.31, .144, .1515, 236, 256, .24, .25, CR, GREY, n=4)
    rolled(f, f"{R27}-scuff-2", R27, .239, -.31, .144, .1515, 286, 304, .512, .522, CR, GREY, n=4)
    rolled(f, f"{R27}-run", R27, .239, -.31, .143, .152, 255, 263, .53, .567, MU, YELLOW, n=3)
    rolled(f, f"{R27}-foot-rust", R27, .239, -.31, .119, .1275, 248, 288, .142, .156, OR, GREY)
    rolled(f, f"{R27}-cheek-chip", R27, .239, -.31, .09, .097, 294, 314, .71, .73, CR, YELLOW, n=4)
    rolled(f, f"{SV}-label-side", SV, .509, -.31, .108, .117, 249, 280, .238, .312, CR, GREY, role="detail")
    rolled(f, f"{SV}-label-side-stub", SV, .509, -.31, .108, .117, 280, 295, .238, .274, CR, GREY, n=4, role="detail")
    rolled(f, f"{SV}-scuff-1", SV, .509, -.31, .109, .1165, 236, 262, .208, .218, CR, GREY, n=4)
    rolled(f, f"{SV}-scuff-2", SV, .509, -.31, .109, .1165, 282, 306, .384, .394, CR, GREY, n=4)
    rolled(f, f"{SV}-run", SV, .509, -.31, .108, .117, 284, 294, .45, .487, MU, YELLOW, n=3)
    rolled(f, f"{SV}-foot-rust", SV, .509, -.31, .094, .1025, 246, 290, .142, .156, BB, GREY)
    rolled(f, f"{SV}-cheek-chip", SV, .509, -.31, .08, .087, 228, 250, .612, .632, CR, YELLOW, n=4)
    rolled(f, f"{SV}-label-front", SV, .509, -.31, .108, .117, -20, 14, .355, .405, CR, GREY, role="detail")
    rolled(f, f"{M12}-label-front", M12, .509, 0, .108, .117, -18, 20, .245, .315, CR, GREY, role="detail")
    rolled(f, f"{M12}-label-front-stub", M12, .509, 0, .108, .117, 20, 32, .28, .315, CR, GREY, n=4, role="detail")
    rolled(f, f"{L12}-label-front", L12, .509, .31, .108, .117, -14, 21, .225, .285, CR, GREY, role="detail")
    rolled(f, f"{M12}-chain-rub", M12, .509, 0, .109, .1165, -42, 30, .439, .449, CR, GREY)
    rolled(f, f"{L12}-chain-rub", L12, .509, .31, .109, .1165, -28, 46, .437, .447, CR, GREY)
    rolled(f, f"{M12}-scuff", M12, .509, 0, .109, .1165, -44, -20, .2, .21, CR, GREY, n=4)
    rolled(f, f"{L12}-scuff", L12, .509, .31, .109, .1165, 18, 44, .362, .372, CR, GREY, n=4)
    rolled(f, f"{L12}-run", L12, .509, .31, .108, .117, -34, -24, .455, .487, MU, YELLOW, n=3)
    rolled(f, f"{M12}-foot-rust", M12, .509, 0, .094, .1025, -24, 28, .142, .156, BB, GREY)
    for b, cz, turn in [(SV, -.31, (-24, -12, 0)), (M12, 0, (-6, 6, 18)), (L12, .31, (10, 22, 34))]:
        for i, a in enumerate(turn, 1):
            stamp(f, f"{b}-stamp-{i}", b, .509, cz, a, .1055, .492, .1, .509, .004)

    for side, z0, z1 in [("right", -.23, -.13), ("left", .13, .23)]:
        prism(f, f"fork-{side}-blade", FO, [(-.08, 0), (.72, 0), (.72, .014), (.5, .04), (-.08, .04)], z0, z1, OR, FORK)
        prism(f, f"fork-{side}-shank", FO, [(-.096, 0), (-.08, 0), (-.08, .462), (-.14, .462), (-.14, .427), (-.12, .427), (-.12, .024)], z0, z1, OR, FORK)
    prism(f, "platform", SC, [(.826, .012), (1.054, .012), (1.06, .02), (1.06, .045), (.82, .045), (.82, .02)], -.43, -.19, MU, ALU)
    for name, x, z in [("rear-right", .85, -.4), ("rear-left", .85, -.22), ("front-right", 1.03, -.4), ("front-left", 1.03, -.22)]:
        standing(f, f"platform-foot-{name}", SC, x, z, [(0, .022), (.012, .018)], BB, RUBBER)
    wire(f, "display-cable", SC, [(.94, .022, -.192, .006), (.945, .012, -.16, .006), (.94, .015, -.128, .006)], BB, RUBBER)
    prism(f, "display", SC, [(.86, 0), (1.02, 0), (1.02, .02), (1.01, .028), (.87, .028), (.86, .02)], -.13, -.04, BB, ABS)
    box(f, "display-screen", SC, .885, .965, .026, .031, -.112, -.058, CR, ABS)

    prism(f, "machine-housing", MA, [(1.775, .02), (2.195, .02), (2.195, .305), (2.17, .33), (1.8, .33), (1.775, .305)], -.43, -.19, TE, HOUSE)
    box(f, "machine-belt", MA, 1.7735, 2.1965, .182, .2, -.4325, -.1875, CR, HOUSE)
    for i, y in enumerate([.05, .08, .11, .14], 1):
        box(f, f"machine-louvre-{i}", MA, 1.99, 2.15, y, y + .013, -.4335, -.42, MU, HOUSE)
    box(f, "machine-switch", MA, 1.815, 1.87, .235, .268, -.4345, -.42, OR, HOUSE)
    lying(f, "machine-grille", MA, .125, -.31, [(2.18, .092), (2.1985, .092)], BB, HOUSE)
    for i, (y, h) in enumerate([(.068, .062), (.098, .082), (.128, .087), (.158, .08)], 1):
        box(f, f"machine-grille-bar-{i}", MA, 2.196, 2.203, y - .006, y + .006, -.31 - h, -.31 + h, MU, HOUSE)
    for name, x, z in [("rear-right", 1.815, -.39), ("rear-left", 1.815, -.23), ("front-right", 2.155, -.39), ("front-left", 2.155, -.23)]:
        standing(f, f"machine-foot-{name}", MA, x, z, [(0, .024), (.02, .018)], BB, RUBBER)
    prism(f, "machine-handle-post-rear", MA, [(1.862, .33), (1.89, .33), (1.885, .374), (1.865, .374)], -.322, -.298, BB, HOUSE)
    prism(f, "machine-handle-post-front", MA, [(2.08, .33), (2.108, .33), (2.105, .374), (2.085, .374)], -.322, -.298, BB, HOUSE)
    prism(f, "machine-handle", MA, [(1.865, .372), (2.105, .372), (2.105, .388), (2.097, .396), (1.873, .396), (1.865, .388)], -.324, -.296, OR, HOUSE)
    for name, z in [("liquid", -.34), ("vapour", -.28)]:
        lying(f, f"machine-port-{name}", MA, .27, z, [(1.755, .009), (1.776, .009)], MU, BRASS)
    for name, z in [("liquid", -.395), ("vapour", -.225)]:
        lying(f, f"machine-gauge-{name}", MA, .27, z, [(1.763, .03), (1.776, .03)], CR, ABS, role="detail")
        wire(f, f"machine-needle-{name}", MA, [(1.7625, .262, z - .008, .003), (1.7625, .288, z + .01, .003)], BB, ABS)

    for name, w, ink in [("liquid", -.03, MU), ("vapour", .03, OR)]:
        hose(f, f"hose-{name}-fitting-valve", "hose-1", -.004, .034, 0, w, .012, -.002, BB)
        hose(f, f"hose-{name}-1", "hose-1", .03, .407, 0, w, .007, -.004, ink, slender=True)
        hose(f, f"hose-{name}-2", "hose-2", -.007, .077, .001, w, .007, .062, ink)
        hose(f, f"hose-{name}-3", "hose-3", -.007, .37, 0, w, .007, .063, ink, slender=True)
        hose(f, f"hose-{name}-fitting-machine", "hose-3", .366, .404, 0, w, .012, .064, BB)
    drawn = decisions(
        ("Six squat bottles in two rows behind a black frame: three tall teal ones, three short burnt-orange ones, all under a mustard cap; the guard stands open to front and rear and shows a brown-black well with cream twin valves, one teal and one burnt-orange handwheel. A chunky mustard chain closes the front.", "Sechs gedrungene Flaschen in zwei Reihen hinter einem schwarzen Rahmen: drei hohe petrolfarbene, drei niedrige gebranntorange, alle unter senfgelber Kappe; der Schutzkragen ist vorn und hinten offen und zeigt eine braunschwarze Mulde mit cremefarbenem Doppelventil, einem petrolfarbenen und einem gebranntorangen Handrad. Eine kräftige senfgelbe Kette schliesst die Front."),
        ("Envelope as the asset: bodies 298 x 613 and 228 x 516 mm, pallet 1.00 x 0.68 x 0.84 m, machine 0.42 m. Caps start 8 to 9 mm inside the body so that a ring of body colour stays visible from above; posts taper inwards from 44 to 32 mm, guards are 12 mm thick inwards (true 3 mm), the chain swells from 10 to 22 mm twelve times, hoses are 14 mm (true 12 mm), fittings 24 mm.", "Hüllmass wie das Asset: Körper 298 x 613 und 228 x 516 mm, Palette 1,00 x 0,68 x 0,84 m, Gerät 0,42 m. Die Kappen beginnen 8 bis 9 mm innerhalb des Körpers, damit von oben ein Ring der Körperfarbe sichtbar bleibt; Pfosten verjüngen sich nach innen von 44 auf 32 mm, Schutzkragen sind nach innen 12 mm stark (wahr 3 mm), die Kette schwillt zwölfmal von 10 auf 22 mm an, Schläuche sind 14 mm stark (wahr 12 mm), ihre Anschlüsse 24 mm."),
        ("The grey enamel becomes two inks, one per size; the weld is one mustard band; labels are cream plates, three of them torn to a step, two on the sides, three on the front; scuffs and chain rubs are cream bars 10 mm high, paint runs three mustard tongues, rust orange or brown-black bands at foot rings and runner, the test stamp three brown-black strokes per front cylinder, two chipped cheeks a cream corner. The rubber hoses take the colours of charging hoses, mustard and burnt orange.", "Der graue Lack wird zu zwei Farben, eine je Grösse; die Schweissnaht ist ein senfgelbes Band; Etiketten sind cremefarbene Flächen, drei davon stufig abgerissen, zwei an den Seiten, drei vorn; Schrammen und Kettenspuren sind cremefarbene, 10 mm hohe Streifen, Lacknasen drei senfgelbe Zungen, Rost orange oder braunschwarze Bänder an Fussringen und Kufe, der Prüfstempel drei braunschwarze Striche je vordere Flasche, zwei abgeplatzte Kragenwangen eine cremefarbene Ecke. Die Gummischläuche tragen die Farben von Füllschläuchen, Senfgelb und Gebranntorange."),
        ("Chequer pattern of the deck, chain hooks, wheel spokes, marks of the two rear bottles that nobody sees, text of any kind.", "Riffelmuster des Decks, Kettenhaken, Handradspeichen, Spuren der beiden verdeckten hinteren Flaschen, jede Schrift."))
    modelled = decisions(
        ("The same parts in the round, unlit spot colours: guards are open rolled walls with two hand openings, runners open tubes, the frame open on all sides.", "Dieselben Teile als Körper in unbeleuchteten Schmuckfarben: Schutzkragen sind offene gerollte Wände mit zwei Grifföffnungen, Kufen offene Rohre, der Rahmen ist allseitig offen."),
        ("Bodies and caps are round lofts through four or five hand-set stations; bands, hoops and foot rings are turned walls 12 to 16 mm thick; cheeks span 96 to 100 degrees.", "Körper und Kappen sind runde Lofts durch vier oder fünf handgesetzte Stationen; Bänder, Reifen und Fussringe sind gedrehte Wände von 12 bis 16 mm; die Wangen umspannen 96 bis 100 Grad."),
        ("Labels, scuffs, runs and rust are rolled plates 2 to 3 mm proud of the body; the chain is one bar with twelve swellings; every hose is three straight pieces on its three bones.", "Etiketten, Schrammen, Lacknasen und Rost sind gerollte Platten, 2 bis 3 mm vor dem Körper; die Kette ist ein Stab mit zwölf Verdickungen; jeder Schlauch besteht aus drei geraden Stücken auf seinen drei Knochen."),
        ("Everything the drawing of this scale omits; the bodies are closed and carry no inner skin.", "Alles, was die Zeichnung dieses Massstabs weglässt; die Körper sind geschlossen und haben keine Innenhaut."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    box(f, "runner-right", PA, 0, .68, 0, .1, -.44, -.36, OR, ZINC)
    box(f, "runner-left", PA, 0, .68, 0, .1, .36, .44, OR, ZINC)
    box(f, "runner-rust", PA, .06, .2, .008, .038, -.443, -.43, BB, ZINC)
    box(f, "deck", PA, 0, .68, .1, .14, -.5, .5, CR, ZINC, role="detail")
    for side, z0, z1 in [("right", -.5, -.46), ("left", .46, .5)]:
        prism(f, f"post-rear-{side}", PA, [(0, .14), (.046, .14), (.036, .84), (0, .84)], z0, z1, BB, ZINC)
        prism(f, f"post-front-{side}", PA, [(.634, .14), (.68, .14), (.68, .84), (.644, .84)], z0, z1, BB, ZINC)
        box(f, f"rail-{side}-mid", PA, .034, .646, .44, .48, z0 + .002, z1 - .002, BB, ZINC)
        box(f, f"rail-{side}-top", PA, .034, .646, .8, .84, z0 + .002, z1 - .002, BB, ZINC)
    box(f, "rail-rear-mid", PA, .002, .038, .44, .48, -.46, .46, BB, ZINC)
    box(f, "rail-rear-top", PA, .002, .038, .8, .84, -.46, .46, BB, ZINC)
    wire(f, "chain", PA, [(.66, .42, -.46, .015), (.66, .42, .46, .015)], MU, ZINC)

    def tall(b, cz):
        cx = .239
        standing(f, f"{b}-foot-ring", b, cx, cz, [(.14, .125), (.184, .125)], MU, GREY)
        standing(f, f"{b}-shell", b, cx, cz, [(.17, .11), (.19, .137), (.215, .149), (.565, .149)], TE, GREY)
        standing(f, f"{b}-shoulder", b, cx, cz, [(.565, .134), (.6, .124), (.626, .094)], MU, YELLOW)
        standing(f, f"{b}-well", b, cx, cz, [(.618, .108), (.638, .108)], BB, YELLOW)
        hoop(f, f"{b}-guard-band", b, cx, cz, .638, .668, .075, .095, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-left", b, cx, cz, .075, .095, 40, 140, .668, .753, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-right", b, cx, cz, .075, .095, 220, 320, .668, .753, MU, YELLOW)
        box(f, f"{b}-valves", b, cx - .016, cx + .016, .638, .7, cz - .05, cz + .05, CR, BRASS, role="detail")
        standing(f, f"{b}-wheel-liquid", b, cx, cz - .03, [(.7, .026), (.73, .026)], TE, WHEEL)
        standing(f, f"{b}-wheel-vapour", b, cx, cz + .03, [(.7, .026), (.73, .026)], OR, WHEEL)

    def short(b, cz):
        cx = .509
        standing(f, f"{b}-foot-ring", b, cx, cz, [(.14, .1), (.18, .1)], MU, GREY)
        standing(f, f"{b}-shell", b, cx, cz, [(.168, .08), (.182, .105), (.202, .114), (.485, .114)], OR, GREY)
        standing(f, f"{b}-shoulder", b, cx, cz, [(.485, .1), (.512, .094), (.53, .08)], MU, YELLOW)
        standing(f, f"{b}-well", b, cx, cz, [(.522, .097), (.541, .097)], BB, YELLOW)
        hoop(f, f"{b}-guard-band", b, cx, cz, .541, .568, .065, .085, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-left", b, cx, cz, .065, .085, 42, 138, .568, .656, MU, YELLOW)
        rolled(f, f"{b}-guard-cheek-right", b, cx, cz, .065, .085, 222, 318, .568, .656, MU, YELLOW)
        box(f, f"{b}-valves", b, cx - .016, cx + .016, .541, .602, cz - .048, cz + .048, CR, BRASS, role="detail")
        standing(f, f"{b}-wheel-liquid", b, cx, cz - .03, [(.602, .026), (.632, .026)], TE, WHEEL)
        standing(f, f"{b}-wheel-vapour", b, cx, cz + .03, [(.602, .026), (.632, .026)], OR, WHEEL)

    tall(R27, -.31)
    tall(M27, 0)
    tall(L27, .31)
    short(SV, -.31)
    short(M12, 0)
    short(L12, .31)
    rolled(f, f"{R27}-label", R27, .239, -.31, .14, .153, 250, 288, .28, .37, CR, GREY, role="detail")
    rolled(f, f"{SV}-label-side", SV, .509, -.31, .105, .118, 246, 292, .23, .31, CR, GREY, role="detail")
    rolled(f, f"{M12}-label-front", M12, .509, 0, .105, .118, -20, 26, .25, .33, CR, GREY, role="detail")
    rolled(f, f"{L12}-label-front", L12, .509, .31, .105, .118, -28, 14, .215, .285, CR, GREY, role="detail")
    rolled(f, f"{R27}-scuff", R27, .239, -.31, .14, .1525, 262, 300, .505, .53, CR, GREY, n=5)
    rolled(f, f"{SV}-foot-rust", SV, .509, -.31, .09, .104, 246, 296, .14, .165, BB, GREY)
    rolled(f, f"{M12}-foot-rust", M12, .509, 0, .09, .104, -26, 30, .14, .165, BB, GREY)
    rolled(f, f"{L12}-run", L12, .509, .31, .104, .118, 16, 34, .445, .488, MU, YELLOW, n=3)

    for side, z0, z1 in [("right", -.23, -.13), ("left", .13, .23)]:
        prism(f, f"fork-{side}-blade", FO, [(-.08, 0), (.72, 0), (.72, .02), (.5, .04), (-.08, .04)], z0, z1, OR, FORK)
        prism(f, f"fork-{side}-shank", FO, [(-.12, 0), (-.08, 0), (-.08, .462), (-.14, .462), (-.14, .425), (-.12, .425)], z0, z1, OR, FORK)
    box(f, "platform", SC, .82, 1.06, 0, .045, -.43, -.19, MU, ALU)
    box(f, "display", SC, .86, 1.02, 0, .03, -.13, -.04, BB, ABS)
    prism(f, "machine-housing", MA, [(1.775, 0), (2.195, 0), (2.195, .3), (2.165, .33), (1.805, .33), (1.775, .3)], -.43, -.19, TE, HOUSE)
    box(f, "machine-belt", MA, 1.772, 2.198, .178, .208, -.434, -.186, CR, HOUSE)
    box(f, "machine-louvre-1", MA, 1.99, 2.15, .05, .08, -.434, -.42, MU, HOUSE)
    box(f, "machine-louvre-2", MA, 1.99, 2.15, .11, .14, -.434, -.42, MU, HOUSE)
    lying(f, "machine-grille", MA, .09, -.31, [(2.18, .078), (2.2, .078)], BB, HOUSE)
    lying(f, "machine-grille-hub", MA, .09, -.31, [(2.198, .034), (2.205, .034)], MU, HOUSE)
    box(f, "machine-handle-post-rear", MA, 1.865, 1.89, .33, .372, -.323, -.297, BB, HOUSE)
    box(f, "machine-handle-post-front", MA, 2.08, 2.105, .33, .372, -.323, -.297, BB, HOUSE)
    box(f, "machine-handle", MA, 1.865, 2.105, .37, .396, -.325, -.295, OR, HOUSE)
    box(f, "machine-ports", MA, 1.755, 1.776, .255, .285, -.355, -.265, MU, BRASS)
    for name, w, ink in [("liquid", -.03, MU), ("vapour", .03, OR)]:
        hose(f, f"hose-{name}-1", "hose-1", 0, .41, 0, w, .01, -.005, ink, slender=True)
        hose(f, f"hose-{name}-2", "hose-2", -.01, .08, .004, w, .01, .065, ink)
        hose(f, f"hose-{name}-3", "hose-3", -.01, .4, 0, w, .01, .066, ink, slender=True)
    drawn = decisions(
        ("Teal behind burnt orange, all capped in mustard, inside a thin black frame with one mustard chain; the guards are two mustard ears over a brown-black well, between them a cream valve bar with a teal and an orange knob.", "Petrol hinter Gebranntorange, alle mit senfgelber Kappe, in einem dünnen schwarzen Rahmen mit einer senfgelben Kette; die Schutzkragen sind zwei senfgelbe Ohren über braunschwarzer Mulde, dazwischen ein cremefarbener Ventilbalken mit petrolfarbenem und orangem Knopf."),
        ("Envelope as the asset. Thickened for the 20 mm carrier and the 30 mm feature: guard walls 20 mm inwards (true 3 mm), handwheels 52 x 30 mm (true 44 x 15 mm), chain 30 mm (true 16 mm), hoses 20 mm (true 12 mm), belt and louvres 30 mm; caps start 14 to 15 mm inside the body.", "Hüllmass wie das Asset. Für den 20-mm-Träger und das 30-mm-Merkmal verstärkt: Kragenwände nach innen 20 mm (wahr 3 mm), Handräder 52 x 30 mm (wahr 44 x 15 mm), Kette 30 mm (wahr 16 mm), Schläuche 20 mm (wahr 12 mm), Gürtel und Lüftungsschlitze 30 mm; die Kappen beginnen 14 bis 15 mm innerhalb des Körpers."),
        ("Against 1:50: hoop and cheeks are one ear each, boss, valves and ports one cream bar, foot rings closed discs, the chain a plain bar; labels go from five to four without torn steps, rust from five marks to three, scuffs from six to one 25 mm high, paint runs from three to one; the grille is a black disc with a mustard hub.", "Gegenüber 1:50: Reif und Wangen sind je ein Ohr, Stutzen, Ventile und Anschlüsse ein cremefarbener Balken, Fussringe geschlossene Scheiben, die Kette ein glatter Stab; Etiketten von fünf auf vier ohne Abriss, Rost von fünf Spuren auf drei, Schrammen von sechs auf eine von 25 mm Höhe, Lacknasen von drei auf eine; das Lüftergitter ist eine schwarze Scheibe mit senfgelber Nabe."),
        ("Girth welds, test stamps, chain rubs, chipped cheeks, hose fittings, gauges, switch, all small feet, display cable and screen.", "Schweissnähte, Prüfstempel, Kettenspuren, abgeplatzte Wangen, Schlauchanschlüsse, Manometer, Schalter, alle kleinen Füsse, Anzeigekabel und Bildschirm."))
    modelled = decisions(
        ("The drawing in the round: open guards with two ears, an open frame, free-standing bottles.", "Die Zeichnung als Körper: offene Schutzkragen mit zwei Ohren, ein offener Rahmen, frei stehende Flaschen."),
        ("Round lofts through three or four stations, turned guard bands 20 mm thick, rolled ears, square bars for the frame.", "Runde Lofts durch drei oder vier Stationen, gedrehte Kragenbänder von 20 mm Stärke, gerollte Ohren, kantige Stäbe für den Rahmen."),
        ("Labels, rust and the paint run are rolled plates 3.5 to 4 mm proud; runners are solid bars; each hose is three pieces on its three bones.", "Etiketten, Rost und die Lacknase sind gerollte Platten, 3,5 bis 4 mm vorstehend; Kufen sind volle Balken; jeder Schlauch besteht aus drei Stücken auf seinen drei Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box(f, "runner-right", PA, 0, .68, 0, .1, -.45, -.36, OR, ZINC)
    box(f, "runner-left", PA, 0, .68, 0, .1, .36, .45, OR, ZINC)
    box(f, "deck", PA, 0, .68, .09, .14, -.5, .5, CR, ZINC, role="detail")
    for side, z0, z1 in [("right", -.5, -.46), ("left", .46, .5)]:
        box(f, f"post-rear-{side}", PA, 0, .042, .14, .84, z0, z1, BB, ZINC)
        box(f, f"post-front-{side}", PA, .638, .68, .14, .84, z0, z1, BB, ZINC)
        box(f, f"rail-{side}-mid", PA, .04, .64, .44, .48, z0 + .001, z1 - .001, BB, ZINC)
        box(f, f"rail-{side}-top", PA, .04, .64, .8, .84, z0 + .001, z1 - .001, BB, ZINC)
    box(f, "rail-rear-mid", PA, .001, .041, .44, .48, -.46, .46, BB, ZINC)
    box(f, "rail-rear-top", PA, .001, .041, .8, .84, -.46, .46, BB, ZINC)
    box(f, "chain", PA, .642, .678, .4, .44, -.46, .46, MU, ZINC)

    def tall(b, cz):
        standing(f, f"{b}-shell", b, .239, cz, [(.14, .122), (.18, .122), (.215, .149), (.565, .149)], TE, GREY)
        standing(f, f"{b}-shoulder", b, .239, cz, [(.565, .128), (.622, .096)], MU, YELLOW)
        standing(f, f"{b}-well", b, .239, cz, [(.61, .114), (.646, .114)], BB, YELLOW)
        hoop(f, f"{b}-guard", b, .239, cz, .646, .753, .063, .095, MU, YELLOW)
        box(f, f"{b}-valves", b, .214, .264, .646, .74, cz - .05, cz + .05, CR, BRASS)

    def short(b, cz):
        standing(f, f"{b}-shell", b, .509, cz, [(.14, .096), (.175, .096), (.205, .114), (.485, .114)], OR, GREY)
        standing(f, f"{b}-shoulder", b, .509, cz, [(.485, .094), (.53, .084)], MU, YELLOW)
        standing(f, f"{b}-well", b, .509, cz, [(.516, .1), (.55, .1)], BB, YELLOW)
        hoop(f, f"{b}-guard", b, .509, cz, .55, .656, .057, .085, MU, YELLOW)
        box(f, f"{b}-valves", b, .484, .534, .55, .645, cz - .046, cz + .046, CR, BRASS)

    tall(R27, -.31)
    tall(M27, 0)
    tall(L27, .31)
    short(SV, -.31)
    short(M12, 0)
    short(L12, .31)
    rolled(f, f"{SV}-label-side", SV, .509, -.31, .1, .12, 242, 298, .25, .34, CR, GREY, n=6)
    rolled(f, f"{M12}-label-front", M12, .509, 0, .1, .12, -30, 26, .25, .34, CR, GREY, n=6)

    for side, z0, z1 in [("right", -.23, -.13), ("left", .13, .23)]:
        box(f, f"fork-{side}-blade", FO, -.08, .72, 0, .045, z0, z1, OR, FORK)
        box(f, f"fork-{side}-shank", FO, -.13, -.08, 0, .462, z0, z1, OR, FORK)
    box(f, "platform", SC, .82, 1.06, 0, .05, -.43, -.19, MU, ALU)
    box(f, "display", SC, .86, 1.02, 0, .04, -.13, -.04, BB, ABS)
    prism(f, "machine-housing", MA, [(1.775, 0), (2.195, 0), (2.195, .285), (2.15, .33), (1.82, .33), (1.775, .285)], -.43, -.19, TE, HOUSE)
    box(f, "machine-belt", MA, 1.77, 2.2, .16, .21, -.435, -.185, CR, HOUSE)
    box(f, "machine-handle-post-rear", MA, 1.865, 1.905, .33, .365, -.33, -.29, BB, HOUSE)
    box(f, "machine-handle-post-front", MA, 2.065, 2.105, .33, .365, -.33, -.29, BB, HOUSE)
    box(f, "machine-handle", MA, 1.865, 2.105, .362, .4, -.33, -.29, BB, HOUSE)
    box(f, "machine-ports", MA, 1.745, 1.776, .245, .295, -.36, -.26, MU, BRASS)
    for name, w, ink in [("liquid", -.03, MU), ("vapour", .03, OR)]:
        hose(f, f"hose-{name}-1", "hose-1", 0, .43, .012, w, .018, -.009, ink, slender=True)
        hose(f, f"hose-{name}-2", "hose-2", -.028, .078, .013, w, .018, .075, ink)
        hose(f, f"hose-{name}-3", "hose-3", -.02, .4, .004, w, .018, .077, ink, slender=True)
    drawn = decisions(
        ("Two rows of capped drums in a black cage on orange runners: teal above, burnt orange in front, a mustard collar on each, open at the top with a cream valve block on black.", "Zwei Reihen gekappter Trommeln in einem schwarzen Käfig auf orangen Kufen: oben Petrol, davor Gebranntorange, auf jeder ein senfgelber Kragen, oben offen mit cremefarbenem Ventilblock auf Schwarz."),
        ("Envelope as the asset, the hose loop 16 mm above it. Thickened for the 36 mm carrier and the 50 mm feature: collar walls 28 to 32 mm inwards (true 3 mm), valve block 50 mm deep, chain 36 x 40 mm (true 16 mm), hoses 36 mm (true 12 mm), handle 40 mm (true 24 mm), belt 50 mm, fork blade 45 mm, fork shank 50 mm (true 40 mm).", "Hüllmass wie das Asset, die Schlauchschlaufe 16 mm darüber. Für den 36-mm-Träger und das 50-mm-Merkmal verstärkt: Kragenwände nach innen 28 bis 32 mm (wahr 3 mm), Ventilblock 50 mm tief, Kette 36 x 40 mm (wahr 16 mm), Schläuche 36 mm (wahr 12 mm), Griff 40 mm (wahr 24 mm), Gürtel 50 mm, Gabelblatt 45 mm, Gabelrücken 50 mm (wahr 40 mm)."),
        ("Against 1:100: foot ring and body are one drum with a waist at the foot, the two ears close to a round open collar, valves and handwheels are one cream block, posts are straight; two labels of about 110 x 90 mm remain, one on the side and one in front.", "Gegenüber 1:100: Fussring und Körper sind eine Trommel mit eingezogenem Fuss, die zwei Ohren schliessen sich zu einem runden offenen Kragen, Ventile und Handräder sind ein cremefarbener Block, Pfosten sind gerade; zwei Etiketten von etwa 110 x 90 mm bleiben, eines an der Seite und eines vorn."),
        ("Rust, scuffs, paint runs, hand openings, handwheel colours, louvres, fan grille.", "Rost, Schrammen, Lacknasen, Grifföffnungen, Handradfarben, Lüftungsschlitze, Lüftergitter."))
    modelled = decisions(
        ("The drawing in the round, collars hollow down to the black well, frame and forks open.", "Die Zeichnung als Körper, Kragen hohl bis zur schwarzen Mulde, Rahmen und Gabel offen."),
        ("Drums and caps are round lofts through two to four stations, collars turned walls, everything else square bars.", "Trommeln und Kappen sind runde Lofts durch zwei bis vier Stationen, Kragen gedrehte Wände, alles übrige kantige Stäbe."),
        ("The well is a black disc 34 to 36 mm high that keeps cap and collar apart; labels stand 6 mm proud; the hoses run 12 mm clear of the rail.", "Die Mulde ist eine schwarze Scheibe von 34 bis 36 mm Höhe, die Kappe und Kragen trennt; Etiketten stehen 6 mm vor; die Schläuche laufen 12 mm frei vor dem Holm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "runner-right", PA, 0, .68, 0, .07, -.5, -.36, BB, ZINC)
    box(f, "runner-left", PA, 0, .68, 0, .07, .36, .5, BB, ZINC)
    box(f, "deck", PA, 0, .68, .06, .14, -.5, .5, CR, ZINC, role="detail")
    for side, z0, z1 in [("right", -.5, -.42), ("left", .42, .5)]:
        box(f, f"post-rear-{side}", PA, 0, .08, .14, .84, z0, z1, BB, ZINC)
        box(f, f"post-front-{side}", PA, .6, .68, .14, .84, z0, z1, BB, ZINC)
        box(f, f"rail-{side}", PA, .078, .602, .76, .84, z0 + .001, z1 - .001, BB, ZINC)
    box(f, "rail-rear", PA, .001, .079, .76, .84, -.42, .42, BB, ZINC)
    box(f, "chain", PA, .624, .679, .37, .45, -.42, .42, MU, ZINC)
    for b, cz in [(R27, -.31), (M27, 0), (L27, .31)]:
        standing(f, f"{b}-shell", b, .239, cz, [(.14, .149), (.565, .149)], TE, GREY)
        standing(f, f"{b}-shoulder", b, .239, cz, [(.565, .115), (.753, .095)], MU, YELLOW)
    for b, cz in [(SV, -.31), (M12, 0), (L12, .31)]:
        standing(f, f"{b}-shell", b, .509, cz, [(.14, .114), (.485, .114)], OR, GREY)
        standing(f, f"{b}-shoulder", b, .509, cz, [(.485, .09), (.656, .08)], MU, YELLOW)
    for side, z0, z1 in [("right", -.23, -.13), ("left", .13, .23)]:
        box(f, f"fork-{side}-blade", FO, -.06, .66, 0, .06, z0, z1, OR, FORK)
        box(f, f"fork-{side}-shank", FO, -.14, -.06, 0, .462, z0, z1, OR, FORK)
    box(f, "platform", SC, .82, 1.06, 0, .08, -.43, -.19, MU, ALU)
    box(f, "machine-housing", MA, 1.775, 2.195, 0, .3, -.43, -.19, TE, HOUSE)
    box(f, "machine-handle", MA, 1.865, 2.105, .3, .396, -.36, -.26, BB, HOUSE)
    hose(f, "hoses-1", "hose-1", 0, .43, .015, 0, .03, 0, OR, slender=True)
    hose(f, "hoses-2", "hose-2", -.045, .1, 0, 0, .03, .086, OR)
    hose(f, "hoses-3", "hose-3", -.03, .4, 0, 0, .03, .085, OR, slender=True)
    drawn = decisions(
        ("A black cage with six mustard-capped drums, teal behind burnt orange, a mustard bar for the chain; beside it the mustard scale and the teal machine with a black grip.", "Ein schwarzer Käfig mit sechs senfgelb gekappten Trommeln, Petrol hinter Gebranntorange, ein senfgelber Balken als Kette; daneben die senfgelbe Waage und das petrolfarbene Gerät mit schwarzem Griff."),
        ("Envelope as the asset, the hose loop 20 mm above it. Widened for the 80 mm carrier: posts, rails and chain 80 mm (true 40 and 16 mm), scale 80 mm high (true 45 mm), fork shank 80 mm (true 40 mm), handle block 100 mm wide, runners 140 mm wide, both hoses as one strand of 60 mm (true two of 12 mm).", "Hüllmass wie das Asset, die Schlauchschlaufe 20 mm darüber. Für den 80-mm-Träger verbreitert: Pfosten, Holme und Kette 80 mm (wahr 40 und 16 mm), Waage 80 mm hoch (wahr 45 mm), Gabelrücken 80 mm (wahr 40 mm), Griffblock 100 mm breit, Kufen 140 mm breit, beide Schläuche als ein Strang von 60 mm (wahr zwei von 12 mm)."),
        ("Against 1:200: a bottle is one straight drum and one tapered cap that holds shoulder, collar and valves; the runners join the frame in black under the cream deck, the mid rails are gone, handle and posts of the machine are one block.", "Gegenüber 1:200: eine Flasche ist eine gerade Trommel und eine konische Kappe, die Schulter, Kragen und Ventile zusammenfasst; die Kufen teilen das Schwarz des Rahmens unter dem cremefarbenen Deck, die mittleren Holme entfallen, Griff und Pfosten des Geräts sind ein Block."),
        ("Valves, wells, labels, display, machine belt and ports, every trace of use.", "Ventile, Mulden, Etiketten, Anzeige, Gürtel und Anschlüsse des Geräts, alle Gebrauchsspuren."))
    modelled = decisions(
        ("The drawing in the round, the cage open on four sides and the two fork slits open under the deck.", "Die Zeichnung als Körper, der Käfig nach vier Seiten offen und die Gabelschlitze unter dem Deck frei."),
        ("Drums and caps are round lofts of two stations, everything else square bars; the caps taper by 10 to 20 mm.", "Trommeln und Kappen sind runde Lofts aus zwei Stationen, alles übrige kantige Stäbe; die Kappen verjüngen sich um 10 bis 20 mm."),
        ("Caps are closed because the collar opening would be 0.3 mm on paper; the hose strand is three round bars on its three bones.", "Die Kappen sind geschlossen, weil die Kragenöffnung auf dem Papier 0,3 mm gross wäre; der Schlauchstrang besteht aus drei runden Stäben auf seinen drei Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
