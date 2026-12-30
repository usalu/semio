"""🎐️ Retro: used four-way ceiling cassette upside down on a Euro pallet, teal box with a cream pan and a mustard fan star in the black mouth, its yellowed panel as a mustard square beside it, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-ceiling-cassette-fan-coil.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, VIEWS, arc, blob, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-ceiling-cassette-fan-coil", "🧱️components/used-ceiling-cassette-fan-coil"
PAL, STRIPS, UNIT, FAN, PANEL, GRILLE = "pallet", "strips", "unit", "fan", "panel", "grille"
WOOD, FOAM, STEEL, EPS, ABS, SLEEVE, COPPER, PVC, LACQUER, YELLOWED, LABEL = "softwood", "pe-foam", "galvanised-steel", "eps", "abs-black", "elastomer-foam", "copper", "pvc", "painted-steel", "abs-yellowed", "aluminium-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
PX = 1.225
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used ceiling cassette fan coil: a teal box with cut corners upside down on a pallet of mustard and orange boards, the cream drain pan with four black slots, a mustard fan star in the round black mouth, copper stubs in burnt orange, four black hanger rods, and the yellowed panel as a mustard square with a black and cream grille.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Kassetten-Klimakonvektors gezeichnet: ein petrolfarbener Kasten mit gebrochenen Ecken kopfüber auf einer Palette aus senfgelben und orangen Brettern, die cremefarbene Kondensatwanne mit vier schwarzen Schlitzen, ein senfgelber Ventilatorstern in der runden schwarzen Öffnung, Kupferstutzen in Gebranntorange, vier schwarze Gewindestangen und die vergilbte Blende als senfgelbes Quadrat mit schwarz-cremefarbenem Gitter."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, c=0.0, **kw):
    """📦️ A box between two lateral positions whose side outline has corners cut by c."""
    outline = [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def rings(outline, holes):
    """🧵️ A path of one outline and its openings."""
    return " ".join("M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in ring) + " Z" for ring in [outline] + [list(reversed(h)) for h in holes])


def tray(f, id, bone, outline, holes, y0, y1, ink, material, role="body", views=VIEWS, **kw):
    """🍽️ A level plate with openings: world plan points (ahead, left) between two heights; the openings are cut in plan and in the body, the side views show the edge."""
    ox, oy, oz = f.rest[bone]["o"]
    at = lambda ring: [(x - ox, z - oz) for x, z in ring]
    edge, cut = at(outline), [at(h) for h in holes]
    z = order(min(p[1] for p in outline), max(p[0] for p in outline), y1)
    hint = {"kind": "extruded", "sweep": "v", "z0": kit.r5(y0 - oy), "z1": kit.r5(y1 - oy)}
    base = f.base(id, bone, ink, z, role, **kw)
    f.shape([v for v in views if v != "plan"], {**base, "kind": "poly", "points": pts(edge, kit.r4), "closed": True, "solid": hint})
    f.shape(("plan",), {**base, "kind": "path", "d": rings(edge, cut), "solid": hint} if cut else {**base, "kind": "poly", "points": pts(edge, kit.r4), "closed": True, "solid": hint})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts([(w, u) for u, w in edge]), "plane": "zx", "from": hint["z0"], "to": hint["z1"], **({"holes": [pts([(w, u) for u, w in h]) for h in cut]} if cut else {})})


def leaf(f, id, bone, outline, u0, u1, ink, material, z, role="body", views=VIEWS, holes=(), **kw):
    """🍃️ A plate standing across its bone: outline (normal, lateral) in the bone frame swept along the bone from u0 to u1."""
    geometry = {"kind": "path", "d": rings(outline, holes)} if holes else {"kind": "poly", "points": pts(outline, kit.r4), "closed": True}
    f.shape(views, {**f.base(id, bone, ink, z, role, **kw), **geometry, "solid": {"kind": "extruded", "sweep": "u", "z0": kit.r5(u0), "z1": kit.r5(u1)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": pts(outline), "plane": "yz", "from": kit.r5(u0), "to": kit.r5(u1), **({"holes": [pts(h) for h in holes]} if holes else {})})


def bell(f, id, loop, ink, material, n):
    """🔔️ The flared mouth ring standing in the pan: (height, radius) stations about the vertical axis of the unit, seen in plan only."""
    oy = f.rest[UNIT]["o"][1]
    heights, radii = [y for y, _ in loop], [r for _, r in loop]
    f.shape(("plan",), {**f.base(id, UNIT, ink, max(heights)), "kind": "path", "d": rings(arc(0, 0, max(radii), max(radii), n=n), [arc(0, 0, min(radii), min(radii), n=n)]), "solid": {"kind": "extruded", "sweep": "v", "z0": kit.r5(min(heights) - oy), "z1": kit.r5(max(heights) - oy)}})
    f.solid(id, "revolve", UNIT, ink, material, "body", {"profile": pts([(y - oy, r) for y, r in loop + [loop[0]]]), "axis": [0, 1, 0], "origin": [0, 0, 0]})


def vane(f, side, profile, half, ink=CR):
    """🪟️ One louvre on its own pivot: section (across, up) in the bone frame, swept along the slot."""
    bone = f"louvre-{side}"
    o = f.rest[bone]["o"]
    x1, z0 = (o[0] + .03, -half) if side in ("front", "rear") else (o[0] + half, o[2] - .03)
    f.shape(VIEWS, {**f.base(f"{bone}-blade", bone, ink, order(z0, x1, o[1] + max(v for _, v in profile)), "detail"), "kind": "poly", "points": pts(profile, kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": kit.r5(o[2] - half), "z1": kit.r5(o[2] + half)}})
    f.solid(f"{bone}-blade", "extrude", bone, ink, YELLOWED, "body", {"profile": pts(profile), "plane": "xy", "from": -half, "to": half})


def throats(f, holes, wall, y0, y1):
    """🕳️ The black throats of the pan slots: a sleeve in each opening, or a filled bar where the wall leaves no gap."""
    for name, hole in zip(("front", "left", "rear", "right"), holes):
        (x0, z0), (x1, z1) = hole[0], hole[2]
        tray(f, f"slot-throat-{name}", UNIT, hole, [oblong(x0 + wall, x1 - wall, z0 + wall, z1 - wall)] if wall else [], y0, y1, BB, SLEEVE, role="texture")


def lug(f, name, sx, sz, profile):
    """🪝️ One hanging lug, 60 mm long: section (up from the pallet foam, out from the casing) at one of the four places."""
    x0 = .30 if sx > 0 else -.36
    outline = [(.174 + y - f.rest[UNIT]["o"][1], sz * (.42 + d)) for y, d in profile]
    near = min(w for _, w in outline)
    leaf(f, f"lug-{name}", UNIT, outline, x0, x0 + .06, MU, STEEL, order(near, x0 + .06, .174 + max(y for y, _ in profile)))


def hanger(f, name, sections, side=0.0, nut=False, face=.42):
    """🔩️ One hanger rod lying on the pan: stations (along, half thickness) on its own bone, resting on the pan whatever its thickness; in the elevation the two near ones are painted over everything up to the lateral face: the casing, or the open lugs too where the rod end and its nut stand before the leg."""
    bone = f"rod-{name}"
    o, sx = f.rest[bone]["o"], 1 if "front" in name else -1
    lateral = side if o[2] > 0 else -side
    lateral = lateral if sx > 0 else -lateral
    r = max(t for _, t in sections)
    near = lambda reach: o[2] + lateral - reach if o[2] > 0 else -face + (o[2] + lateral - reach) * .03
    z = order(near(r), max(o[0], o[0] - sx * .4), .464 + 2 * r + .001)
    f.limb(bone, bone, [(u, -sx * (t - .005), t, t, 2, lateral) for u, t in sections], BB, STEEL, z, slender=True)
    if nut:
        f.limb(f"{bone}-nut", bone, [(.018, 0, .0085, .013, 6), (.034, 0, .0085, .013, 6)], MU, STEEL, order(near(.013), z[1], .479))


def octagon(a, b):
    """🛑️ A square of half side a whose sides end at b, as plan points."""
    return [(a, -b), (a, b), (b, a), (-b, a), (-a, b), (-a, -b), (-b, -a), (b, -a)]


def plate_outline(r, n):
    """📺️ The 950 mm panel with television corners of radius r, as plan points."""
    k = .475 - r
    return arc(PX + k, k, r, r, 0, 90, n) + arc(PX - k, k, r, r, 90, 180, n) + arc(PX - k, -k, r, r, 180, 270, n) + arc(PX + k, -k, r, r, 270, 360, n)


def oblong(x0, x1, z0, z1):
    """▭️ A level rectangle as plan points."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def spin(outline, deg):
    """🌀️ Fan points (ahead, left) turned about the shaft, written in the fan frame."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return [(-(x * c - z * s), x * s + z * c) for x, z in outline]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        box(f, f"skid-{i}", PAL, -.6, .6, 0, .022, z0, z1, OR, WOOD)
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"block-{j}-{i}", PAL, x0, x1, .022, .1, z0, z1, MU, WOOD, .008)
    box(f, "stringer-1", PAL, -.6, -.455, .1, .122, -.4, .4, BB, WOOD)
    box(f, "stringer-2", PAL, -.0725, .0725, .1, .122, -.4, .4, BB, WOOD)
    box(f, "stringer-3", PAL, .455, .6, .1, .122, -.4, .4, BB, WOOD)
    box(f, "deck-board-1", PAL, -.6, .6, .122, .144, -.4, -.255, MU, WOOD)
    box(f, "deck-board-2", PAL, -.6, .6, .122, .144, -.21375, -.11375, OR, WOOD)
    box(f, "deck-board-3", PAL, -.6, .6, .122, .144, -.0725, .0725, MU, WOOD)
    box(f, "deck-board-4", PAL, -.6, .6, .122, .144, .11375, .21375, OR, WOOD)
    box(f, "deck-board-5", PAL, -.6, .6, .122, .144, .255, .4, MU, WOOD)
    for i, z in enumerate([-.3275, -.164, 0, .164, .3275], 1):
        tray(f, f"nail-rear-{i}", PAL, arc(-.528, z, .009, .009, n=8), [], .143, .146, BB, WOOD)
        tray(f, f"nail-front-{i}", PAL, arc(.528, z, .009, .009, n=8), [], .143, .146, BB, WOOD)
    box(f, "foam-sheet", PAL, -.44, .44, .144, .174, -.4, .4, CR, FOAM, .006, role="detail")

    tray(f, "casing-plate", UNIT, octagon(.42, .35), [], .174, .194, TE, STEEL)
    tray(f, "casing-wall", UNIT, octagon(.42, .35), [octagon(.4, .338)], .194, .404, TE, STEEL)
    tray(f, "lining-floor", UNIT, octagon(.4, .338), [], .194, .202, BB, SLEEVE, views=("plan",))
    tray(f, "lining-wall", UNIT, octagon(.4, .338), [octagon(.39, .332)], .202, .404, BB, SLEEVE, views=("plan",))
    slots = [oblong(.335, .395, -.28, .28), oblong(-.28, .28, .335, .395), oblong(-.395, -.335, -.28, .28), oblong(-.28, .28, -.395, -.335)]
    tray(f, "drain-pan", UNIT, octagon(.42, .35), [arc(0, 0, .235, .235, n=36)] + slots, .404, .464, CR, EPS, role="detail")
    throats(f, slots, .01, .404, .462)
    bell(f, "bellmouth", [(.404, .235), (.464, .235), (.464, .219), (.444, .204), (.424, .197), (.404, .195)], BB, ABS, 36)
    leaf(f, "fan-motor", FAN, arc(0, 0, .065, .065, n=16), 0, .106, OR, STEEL, .3, views=())
    leaf(f, "fan-backplate", FAN, arc(0, 0, .21, .21, n=32), .106, .114, BB, ABS, order(-.21, .21, .308), views=("plan",))
    blade = [(.066, .004), (.112, -.012), (.158, -.058), (.166, -.102), (.128, -.128), (.108, -.086), (.074, -.046), (.056, -.03)]
    for i in range(7):
        leaf(f, f"fan-blade-{i + 1}", FAN, spin(blade, 360 / 7 * i), .114, .2, MU, ABS, order(-.2, .2, .394), views=("plan",))
    f.shape(("plan",), {**f.base("fan-hub", FAN, OR, .4), "kind": "poly", "points": pts(arc(0, 0, .052, .052, n=20), kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": .114, "z1": .206}})
    f.solid("fan-hub", "revolve", FAN, OR, ABS, "body", {"profile": pts([(.114, 0), (.114, .052), (.17, .05), (.196, .034), (.206, .012), (.206, 0)]), "axis": [1, 0, 0], "origin": [0, 0, 0]})
    tray(f, "lime-tide-mark", UNIT, arc(0, 0, .3, .3, 28, 292, 26) + arc(.012, -.01, .262, .262, 286, 34, 22), [], .463, .466, MU, EPS, role="texture")
    tray(f, "pump-float", UNIT, arc(.318, .318, .026, .026, n=12), [], .462, .467, TE, EPS)
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        lug(f, name, sx, sz, [(.045, 0), (.045, .036), (.049, .04), (.055, .04), (.055, .01), (.1, .008), (.1, 0)])
    for name, y in (("supply", .262), ("return", .332)):
        f.run(f"sleeve-{name}", UNIT, [(.42, y, .023, .023, 2), (.444, y, .023, .023, 2), (.45, y, .017, .017, 2)], BB, SLEEVE, order(-.243, .45, y + .023), zc=-.22)
        f.run(f"stub-{name}", UNIT, [(.446, y, .012, .012, 2), (.461, y, .012, .012, 2), (.477, y, .005, .02, 3), (.49, y, .004, .021, 4)], OR, COPPER, order(-.241, .49, y + .012), zc=-.22)
    f.run("drain-stub", UNIT, [(.42, .229, .015, .015, 2), (.458, .229, .015, .015, 2), (.459, .229, .019, .019, 2), (.47, .229, .019, .019, 2)], MU, PVC, order(.201, .47, .248), zc=.22)
    box(f, "control-box", UNIT, -.2, .06, .214, .354, -.473, -.42, OR, LACQUER, .012)
    box(f, "type-plate", UNIT, -.172, -.062, .25, .322, -.475, -.473, CR, LABEL, .006, role="detail")
    box(f, "type-plate-stripe", UNIT, -.158, -.092, .292, .306, -.476, -.475, BB, LABEL)
    box(f, "cable-gland", UNIT, .06, .082, .24, .266, -.46, -.434, BB, SLEEVE)
    f.slab("dust-line", UNIT, [(-.35, .404), (-.35, .392), (-.27, .386), (-.19, .392), (-.1, .38), (.0, .391), (.09, .384), (.18, .393), (.26, .378), (.35, .39), (.35, .404)], -.423, -.42, BB, STEEL, order(-.423, .35, .404), role="texture")
    f.slab("scuff", UNIT, [(.1, .296), (.15, .31), (.21, .318), (.28, .308), (.222, .336), (.16, .33)], -.423, -.42, CR, STEEL, order(-.423, .28, .336), role="texture")
    for i, (x, w, y) in enumerate([(-.3, .012, .414), (.13, .01, .424), (.24, .014, .41)], 1):
        f.slab(f"lime-run-{i}", UNIT, [(x - w, .464), (x + w, .464), (x + w * .5, y + .012), (x, y), (x - w * .5, y + .014)], -.423, -.42, MU, EPS, order(-.423, x + w, .4639), role="texture")
    leaf(f, "lime-run-front", UNIT, [(.145, .07), (.145, .1), (.108, .092), (.092, .086), (.11, .079)], .42, .423, MU, EPS, order(.07, .423, .4639), role="texture")

    p_slots = [oblong(PX + .34, PX + .41, -.284, .284), oblong(PX - .284, PX + .284, .34, .41), oblong(PX - .41, PX - .34, -.284, .284), oblong(PX - .284, PX + .284, -.41, -.34)]
    tray(f, "panel-frame", PANEL, plate_outline(.08, 7), [oblong(PX - .29, PX + .29, -.29, .29)] + p_slots, .055, .1, MU, YELLOWED)
    for i, lobe in enumerate([[(-.47, .3), (-.43, .3), (-.365, .33), (-.325, .4), (-.3, .468), (-.38, .468), (-.444, .438)], [(.3, .43), (.345, .37), (.425, .302), (.468, .33), (.455, .405), (.41, .452), (.34, .468)], [(-.35, -.425), (-.24, -.436), (-.13, -.43), (-.07, -.452), (-.16, -.47), (-.31, -.47)]], 1):
        tray(f, f"yellowing-{i}", PANEL, [(PX + x, z) for x, z in blob(lobe, 4)], [], .0995, .102, OR, YELLOWED, role="texture")
    tray(f, "receiver-window", PANEL, arc(PX + .4, -.4, .026, .026, n=14), [], .0995, .102, BB, ABS)
    box(f, "grille-plate", GRILLE, PX - .29, PX + .29, .063, .096, -.29, .29, BB, YELLOWED)
    for i in range(9):
        x = PX - .252 + .056 * i
        box(f, f"grille-slat-{i + 1}", GRILLE, x - .015, x + .015, .096, .1, -.264, .264, CR, YELLOWED)
    box(f, "grille-latch", GRILLE, PX + .252, PX + .276, .096, .101, -.036, .036, OR, YELLOWED)
    for side in ("front", "left", "rear", "right"):
        vane(f, side, [(-.031, -.004), (-.012, .003), (.01, .003), (.031, -.003), (.01, -.009), (-.012, -.009)], .278)
    box(f, "foam-strip-1", STRIPS, PX - .3, PX - .25, 0, .055, -.475, .475, TE, FOAM, .005)
    box(f, "foam-strip-2", STRIPS, PX + .25, PX + .3, 0, .055, -.475, .475, TE, FOAM, .005)
    for name in ("front-left", "front-right", "rear-left", "rear-right"):
        hanger(f, name, [(0, .005), (.4, .005)], nut=True, face=.46)
    drawn = decisions(
        ("A teal box with cut corners lies upside down on mustard and orange boards. On top the cream pan is an emblem: four black slots round a black mouth with a seven-bladed mustard star and an orange hub. Beside it the wider yellowed panel, a mustard square with television corners, cream louvres and a black grille with cream slats.", "Ein petrolfarbener Kasten mit gebrochenen Ecken liegt kopfüber auf senfgelben und orangen Brettern. Oben ist die cremefarbene Wanne ein Emblem: vier schwarze Schlitze um eine schwarze Öffnung mit siebenflügeligem senfgelbem Stern und oranger Nabe. Daneben die breitere vergilbte Blende, ein senfgelbes Quadrat mit Fernseherecken, cremefarbenen Lamellen und schwarzem Gitter mit cremefarbenen Stegen."),
        ("Body 0.84 x 0.84 x 0.29 m with 70 mm corner cuts, panel 0.95 m wide with 80 mm corner radii, pallet 1.2 x 0.8 x 0.144 m. The crimped stub ends flare to 42 mm width and 8 mm height; the grille slats are 30 mm wide, the lugs 10 mm thick, the rods 10 mm.", "Gerät 0,84 x 0,84 x 0,29 m mit 70 mm Eckschnitten, Blende 0,95 m breit mit 80 mm Eckradien, Palette 1,2 x 0,8 x 0,144 m. Die gequetschten Stutzenenden weiten sich auf 42 mm Breite bei 8 mm Höhe; die Gitterstege sind 30 mm breit, die Laschen 10 mm stark, die Stangen 10 mm."),
        ("Nine broad slats stand for fourteen. Traces are cut shapes: a mustard lime tide mark round the mouth and four lime runs on the pan edge, a wavy black dust line under the pan, one cream scuff, three orange lobes of deeper yellowing on the panel, ten nail heads on the pallet.", "Neun breite Stege stehen für vierzehn. Die Spuren sind Scherenschnitte: ein senfgelber Kalkrand um die Öffnung und vier Kalkläufer an der Wannenkante, eine wellige schwarze Staublinie unter der Wanne, eine cremefarbene Schramme, drei orange Flecken stärkerer Vergilbung auf der Blende, zehn Nagelköpfe auf der Palette."),
        ("The hidden coil and condensate pump, the shroud of the fan wheel, sheet folds, screws, the thread of the rods and the wood grain.", "Das verdeckte Register und die Kondensatpumpe, die Deckscheibe des Laufrads, Blechfalze, Schrauben, das Gewinde der Stangen und die Holzmaserung."))
    modelled = decisions(
        ("The same emblem as a hollow body: plate, open wall and pan with real slots and a real mouth, so the star is seen down inside the black bell; the panel has real slots and a loose grille.", "Dasselbe Emblem als hohler Körper: Deckblech, offene Wand und Wanne mit echten Schlitzen und echter Öffnung, sodass der Stern unten in der schwarzen Einströmdüse zu sehen ist; die Blende hat echte Schlitze und ein loses Gitter."),
        ("Extruded plates with openings for pan, wall and panel, walls 20 mm; a turned flare for the mouth; lofts for stubs, sleeves and rods; seven upright blades of 86 mm height on a disc.", "Extrudierte Platten mit Öffnungen für Wanne, Wand und Blende, Wände 20 mm; ein gedrehter Trichter für die Öffnung; Lofts für Stutzen, Schläuche und Stangen; sieben stehende Schaufeln von 86 mm Höhe auf einer Scheibe."),
        ("Traces are plates 2 to 3 mm proud of the face they mark; slots, mouth and casing are lined in black, so that the openings read as depth from every side.", "Die Spuren sind Platten, die 2 bis 3 mm vor ihrer Fläche liegen; Schlitze, Mündung und Gehäuse sind innen schwarz ausgekleidet, sodass die Öffnungen von jeder Seite als Tiefe lesbar sind."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        box(f, f"skid-{i}", PAL, -.6, .6, 0, .03, z0, z1, OR, WOOD)
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"block-{j}-{i}", PAL, x0, x1, .03, .1, z0, z1, BB, WOOD)
    box(f, "deck-board-1", PAL, -.6, .6, .1, .144, -.4, -.25, MU, WOOD)
    box(f, "deck-board-2", PAL, -.6, .6, .1, .144, -.215, -.11, OR, WOOD)
    box(f, "deck-board-3", PAL, -.6, .6, .1, .144, -.075, .075, MU, WOOD)
    box(f, "deck-board-4", PAL, -.6, .6, .1, .144, .11, .215, OR, WOOD)
    box(f, "deck-board-5", PAL, -.6, .6, .1, .144, .25, .4, MU, WOOD)
    box(f, "foam-sheet", PAL, -.44, .44, .144, .174, -.4, .4, CR, FOAM, role="detail")

    tray(f, "casing-plate", UNIT, octagon(.42, .345), [], .174, .204, TE, STEEL)
    tray(f, "casing-wall", UNIT, octagon(.42, .345), [octagon(.4, .333)], .204, .399, TE, STEEL)
    tray(f, "lining-floor", UNIT, octagon(.4, .333), [], .204, .219, BB, SLEEVE, views=("plan",))
    tray(f, "lining-wall", UNIT, octagon(.4, .333), [octagon(.38, .32)], .219, .399, BB, SLEEVE, views=("plan",))
    slots = [oblong(.322, .388, -.27, .27), oblong(-.27, .27, .322, .388), oblong(-.388, -.322, -.27, .27), oblong(-.27, .27, -.388, -.322)]
    tray(f, "drain-pan", UNIT, octagon(.42, .345), [arc(0, 0, .232, .232, n=24)] + slots, .399, .464, CR, EPS, role="detail")
    throats(f, slots, .015, .399, .461)
    bell(f, "bellmouth", [(.399, .232), (.464, .232), (.464, .21), (.43, .194), (.399, .194)], BB, ABS, 24)
    leaf(f, "fan-backplate", FAN, arc(0, 0, .205, .205, n=22), .09, .114, BB, ABS, order(-.205, .205, .308), views=("plan",))
    blade = [(.06, .012), (.13, -.012), (.176, -.074), (.158, -.112), (.112, -.09), (.052, -.052)]
    for i in range(5):
        leaf(f, f"fan-blade-{i + 1}", FAN, spin(blade, 72 * i + 10), .114, .195, MU, ABS, order(-.2, .2, .389), views=("plan",))
    leaf(f, "fan-hub", FAN, arc(0, 0, .058, .058, n=14), .114, .21, OR, ABS, order(-.058, .058, .404), views=("plan",))
    tray(f, "lime-tide-mark", UNIT, arc(0, 0, .3, .3, 40, 250, 16) + arc(.012, -.004, .252, .252, 240, 50, 12), [], .463, .468, MU, EPS, role="texture")
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        lug(f, name, sx, sz, [(.034, 0), (.034, .04), (.06, .04), (.076, .016), (.076, 0)])
    f.run("stub-supply", UNIT, [(.42, .26, .017, .017, 2), (.452, .26, .017, .017, 2), (.49, .26, .009, .026, 4)], OR, COPPER, order(-.246, .49, .277), zc=-.22)
    f.run("stub-return", UNIT, [(.42, .334, .017, .017, 2), (.452, .334, .017, .017, 2), (.49, .334, .009, .026, 4)], OR, COPPER, order(-.246, .49, .351), zc=-.22)
    f.run("drain-stub", UNIT, [(.42, .23, .018, .018, 2), (.47, .23, .018, .018, 2)], MU, PVC, order(.202, .47, .248), zc=.22)
    box(f, "control-box", UNIT, -.2, .06, .214, .354, -.471, -.42, OR, LACQUER, .016)
    box(f, "type-plate", UNIT, -.168, -.048, .248, .322, -.475, -.471, CR, LABEL, role="detail")
    f.slab("dust-line", UNIT, [(-.345, .399), (-.345, .378), (-.2, .384), (-.08, .366), (.08, .382), (.24, .362), (.345, .376), (.345, .399)], -.424, -.42, BB, STEEL, order(-.424, .345, .399), role="texture")
    f.slab("scuff", UNIT, [(.098, .29), (.15, .304), (.21, .31), (.282, .3), (.23, .334), (.16, .33)], -.424, -.42, CR, STEEL, order(-.424, .282, .334), role="texture")
    f.slab("lime-run", UNIT, [(.17, .464), (.226, .464), (.208, .428), (.196, .41), (.184, .43)], -.424, -.42, MU, EPS, order(-.424, .226, .4639), role="texture")

    p_slots = [oblong(PX + .336, PX + .412, -.284, .284), oblong(PX - .284, PX + .284, .336, .412), oblong(PX - .412, PX - .336, -.284, .284), oblong(PX - .284, PX + .284, -.412, -.336)]
    tray(f, "panel-frame", PANEL, plate_outline(.08, 4), [oblong(PX - .29, PX + .29, -.29, .29)] + p_slots, .055, .1, MU, YELLOWED)
    tray(f, "yellowing-1", PANEL, [(PX + x, z) for x, z in [(-.468, .3), (-.38, .31), (-.32, .38), (-.3, .468), (-.4, .468), (-.45, .435)]], [], .099, .103, OR, YELLOWED, role="texture")
    tray(f, "yellowing-2", PANEL, [(PX + x, z) for x, z in [(.3, .44), (.35, .35), (.44, .3), (.468, .36), (.44, .43), (.36, .468)]], [], .099, .103, OR, YELLOWED, role="texture")
    tray(f, "receiver-window", PANEL, arc(PX + .392, -.392, .032, .032, n=10), [], .099, .103, BB, ABS)
    box(f, "grille-plate", GRILLE, PX - .29, PX + .29, .063, .095, -.29, .29, BB, YELLOWED)
    for i, x in enumerate([-.235, -.141, -.047, .047, .141, .235], 1):
        box(f, f"grille-slat-{i}", GRILLE, PX + x - .025, PX + x + .025, .095, .1, -.26, .26, CR, YELLOWED)
    for side in ("front", "left", "rear", "right"):
        vane(f, side, [(-.032, -.007), (-.012, .001), (.012, .001), (.032, -.007), (.012, -.015), (-.012, -.015)], .278)
    box(f, "foam-strip-1", STRIPS, PX - .3, PX - .25, 0, .055, -.475, .475, TE, FOAM)
    box(f, "foam-strip-2", STRIPS, PX + .25, PX + .3, 0, .055, -.475, .475, TE, FOAM)
    for name in ("front-left", "front-right", "rear-left", "rear-right"):
        hanger(f, name, [(0, .0075), (.4, .0075)])
    drawn = decisions(
        ("The emblem in fewer cuts: teal box, cream pan with four slots, black mouth with a five-bladed mustard star; beside it the mustard panel with six cream slats on black, on a pallet of alternating boards over black blocks.", "Das Emblem in weniger Schnitten: petrolfarbener Kasten, cremefarbene Wanne mit vier Schlitzen, schwarze Öffnung mit fünfflügeligem senfgelbem Stern; daneben die senfgelbe Blende mit sechs cremefarbenen Stegen auf Schwarz, auf einer Palette aus abwechselnden Brettern über schwarzen Klötzen."),
        ("Outer sizes as at 1:50. Thickened: casing plate 30 mm, walls 40 mm with their black lining, copper stubs 34 mm ending in a 52 mm blade, lugs a 26 mm wedge, rods 15 mm, skids 30 mm, slats 50 mm wide.", "Aussenmasse wie in 1:50. Verstärkt: Deckblech 30 mm, Wände mit schwarzer Auskleidung 40 mm, Kupferstutzen 34 mm mit 52 mm breitem Quetschende, Laschen als 26 mm starker Keil, Stangen 15 mm, Kufen 30 mm, Stege 50 mm breit."),
        ("Against 1:50: five blades instead of seven, six slats instead of nine, stringers and deck boards are one layer, one lime run instead of four, two lobes of yellowing instead of three, a straight-cut type plate.", "Gegenüber 1:50: fünf statt sieben Schaufeln, sechs statt neun Stege, Querbretter und Deckbretter sind eine Lage, ein Kalkläufer statt vier, zwei Vergilbungsflecken statt drei, ein gerade geschnittenes Typenschild."),
        ("Black sleeves of the stubs, nuts, nail heads, cable gland, pump float, grille latch and motor.", "Schwarze Schläuche der Stutzen, Muttern, Nagelköpfe, Kabelverschraubung, Schwimmer der Pumpe, Gitterriegel und Motor."))
    modelled = decisions(
        ("The same cut-out as a hollow box with open slots and mouth; the star turns on its own bone, grille and louvres hang on theirs.", "Derselbe Scherenschnitt als hohler Kasten mit offenen Schlitzen und offener Mündung; der Stern dreht auf seinem eigenen Knochen, Gitter und Lamellen hängen an ihren."),
        ("Extruded plates with openings, walls 20 mm plus 20 mm lining; a turned flare of three steps; round lofts for stubs and rods.", "Extrudierte Platten mit Öffnungen, Wände 20 mm plus 20 mm Auskleidung; ein gedrehter Trichter in drei Stufen; runde Lofts für Stutzen und Stangen."),
        ("Traces are plates 4 mm proud of their face; slots and casing are lined in black, 15 to 20 mm thick.", "Die Spuren sind Platten, die 4 mm vor ihrer Fläche liegen; Schlitze und Gehäuse sind 15 bis 20 mm stark schwarz ausgekleidet."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"foot-{j}-{i}", PAL, x0, x1, 0, .1, z0, z1, BB, WOOD)
    box(f, "deck-right", PAL, -.6, .6, .1, .144, -.4, -.14, OR, WOOD)
    box(f, "deck-middle", PAL, -.6, .6, .1, .144, -.14, .14, MU, WOOD)
    box(f, "deck-left", PAL, -.6, .6, .1, .144, .14, .4, OR, WOOD)
    box(f, "foam-sheet", PAL, -.44, .44, .144, .174, -.4, .4, CR, FOAM)

    tray(f, "casing-plate", UNIT, octagon(.42, .34), [], .174, .21, TE, STEEL)
    tray(f, "casing-wall", UNIT, octagon(.42, .34), [octagon(.39, .322)], .21, .394, TE, STEEL)
    tray(f, "lining-floor", UNIT, octagon(.39, .322), [], .21, .24, BB, SLEEVE, views=("plan",))
    tray(f, "lining-wall", UNIT, octagon(.39, .322), [octagon(.36, .304)], .24, .394, BB, SLEEVE, views=("plan",))
    slots = [oblong(.312, .372, -.24, .24), oblong(-.24, .24, .312, .372), oblong(-.372, -.312, -.24, .24), oblong(-.24, .24, -.372, -.312)]
    tray(f, "drain-pan", UNIT, octagon(.42, .34), [arc(0, 0, .22, .22, n=16)] + slots, .394, .464, CR, EPS)
    throats(f, slots, 0, .394, .459)
    bell(f, "bellmouth", [(.394, .22), (.464, .22), (.464, .19), (.394, .19)], BB, ABS, 16)
    leaf(f, "fan-disc", FAN, arc(0, 0, .216, .216, n=16), .1, .15, BB, ABS, order(-.216, .216, .344), views=("plan",))
    leaf(f, "fan-star", FAN, [(r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for r, a in [(.182, 0), (.074, 36), (.182, 72), (.074, 108), (.182, 144), (.074, 180), (.182, 216), (.074, 252), (.182, 288), (.074, 324)]], .15, .24, MU, ABS, order(-.182, .182, .434), views=("plan",))
    for name, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        lug(f, name, sx, sz, [(.027, 0), (.027, .04), (.063, .04), (.063, 0)])
    box(f, "stub-pair", UNIT, .42, .49, .244, .35, -.246, -.194, OR, COPPER)
    f.run("drain-stub", UNIT, [(.42, .235, .024, .024, 2), (.47, .235, .024, .024, 2)], MU, PVC, order(.196, .47, .259), zc=.22)
    box(f, "control-box", UNIT, -.2, .06, .214, .354, -.475, -.42, OR, LACQUER, .02)

    p_slots = [oblong(PX + .332, PX + .416, -.27, .27), oblong(PX - .27, PX + .27, .332, .416), oblong(PX - .416, PX - .332, -.27, .27), oblong(PX - .27, PX + .27, -.416, -.332)]
    tray(f, "panel-frame", PANEL, plate_outline(.08, 2), [oblong(PX - .28, PX + .28, -.28, .28)] + p_slots, .055, .1, MU, YELLOWED)
    box(f, "grille-plate", GRILLE, PX - .28, PX + .28, .06, .092, -.28, .28, BB, YELLOWED)
    for i, x in enumerate([-.165, 0, .165], 1):
        box(f, f"grille-slat-{i}", GRILLE, PX + x - .04, PX + x + .04, .092, .1, -.23, .23, CR, YELLOWED)
    for side in ("front", "left", "rear", "right"):
        vane(f, side, [(-.042, -.032), (.042, -.032), (.042, -.002), (-.042, -.002)], .268)
    box(f, "foam-strip-1", STRIPS, PX - .3, PX - .25, 0, .055, -.475, .475, TE, FOAM)
    box(f, "foam-strip-2", STRIPS, PX + .25, PX + .3, 0, .055, -.475, .475, TE, FOAM)
    for name in ("front-left", "front-right", "rear-left", "rear-right"):
        hanger(f, name, [(0, .014), (.4, .014)], side=.021)
    drawn = decisions(
        ("Two squares side by side: the teal box with its cream pan, four slots and a mustard star in a black disc, and the mustard panel with cream louvres and three cream bars on a black field.", "Zwei Quadrate nebeneinander: der petrolfarbene Kasten mit cremefarbener Wanne, vier Schlitzen und senfgelbem Stern in schwarzer Scheibe und die senfgelbe Blende mit cremefarbenen Lamellen und drei cremefarbenen Balken auf schwarzem Feld."),
        ("Outer sizes kept. Thickened: casing walls 60 mm with their black lining, lugs 36 mm, louvres 84 x 30 mm, rods 28 mm and moved 21 mm sideways so that front and rear stay apart; the bars of the grille are 80 mm wide.", "Aussenmasse beibehalten. Verstärkt: Gehäusewände mit schwarzer Auskleidung 60 mm, Laschen 36 mm, Lamellen 84 x 30 mm, Stangen 28 mm und um 21 mm seitlich versetzt, damit vordere und hintere getrennt bleiben; die Gitterbalken sind 80 mm breit."),
        ("Against 1:100: the deck is three bands on nine black feet; the fan is one five-pointed star; the two stubs are one orange block; three bars stand for the slats; the pan slots are black bars.", "Gegenüber 1:100: das Deck besteht aus drei Bändern auf neun schwarzen Füssen; der Ventilator ist ein fünfzackiger Stern; die zwei Stutzen sind ein oranger Block; drei Balken stehen für die Stege; die Schlitze der Wanne sind schwarze Balken."),
        ("Bottom boards, hub, type plate, receiver window and all traces of use.", "Bodenbretter, Nabe, Typenschild, Empfängerfenster und alle Gebrauchsspuren."))
    modelled = decisions(
        ("The two squares as hollow bodies; mouth and panel slots are open, and star, louvres, grille and rods move on their own bones.", "Die zwei Quadrate als hohle Körper; Mündung und Blendenschlitze sind offen, und Stern, Lamellen, Gitter und Stangen bewegen sich auf eigenen Knochen."),
        ("Extruded plates with openings, walls 30 mm plus 30 mm lining; round lofts only for the drain stub and the rods.", "Extrudierte Platten mit Öffnungen, Wände 30 mm plus 30 mm Auskleidung; runde Lofts nur für den Ablaufstutzen und die Stangen."),
        ("The four pan slots are filled with black bars 5 mm below the rim.", "Die vier Wannenschlitze sind 5 mm unter dem Rand mit schwarzen Balken gefüllt."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "pallet", PAL, -.6, .6, 0, .174, -.42, .42, OR, WOOD)
    tray(f, "casing", UNIT, oblong(-.42, .42, -.42, .42), [], .174, .344, TE, STEEL)
    tray(f, "mouth", UNIT, arc(0, 0, .25, .25, n=12), [], .344, .364, BB, ABS, role="texture", views=("plan",))
    tray(f, "pan", UNIT, oblong(-.42, .42, -.42, .42), [arc(0, 0, .25, .25, n=12)], .344, .464, CR, EPS)
    tray(f, "mouth-ring", UNIT, arc(0, 0, .25, .25, n=12), [arc(0, 0, .16, .16, n=12)], .364, .462, BB, ABS, role="texture", views=("plan",))
    leaf(f, "fan", FAN, arc(0, 0, .11, .11, n=8), .17, .25, MU, ABS, order(-.11, .11, .444), views=("plan",))
    box(f, "stub-block", UNIT, .42, .495, .244, .344, -.27, -.17, OR, COPPER)
    tray(f, "panel", PANEL, oblong(PX - .475, PX + .475, -.475, .475), [oblong(PX - .28, PX + .28, -.28, .28)], 0, .1, MU, YELLOWED)
    box(f, "grille", GRILLE, PX - .28, PX + .28, .0, .096, -.28, .28, BB, YELLOWED)
    drawn = decisions(
        ("A sign of two squares: a teal box with a cream lid, a black ring and a mustard dot, on an orange block, and a mustard frame round a black field.", "Ein Zeichen aus zwei Quadraten: ein petrolfarbener Kasten mit cremefarbenem Deckel, schwarzem Ring und senfgelbem Punkt auf einem orangen Block und ein senfgelber Rahmen um ein schwarzes Feld."),
        ("Outer sizes kept; the pallet is widened from 0.80 to 0.84 m under the box, the cream pan is 120 mm high instead of 60 mm, the panel stands on the floor as a slab of 100 mm, the stub block is 100 x 75 mm.", "Aussenmasse beibehalten; die Palette ist unter dem Kasten von 0,80 auf 0,84 m verbreitert, die cremefarbene Wanne 120 mm statt 60 mm hoch, die Blende steht als 100 mm starke Platte auf dem Boden, der Stutzenblock misst 100 x 75 mm."),
        ("Against 1:200: pallet and foam are one block, the fan is one dot, the grille one field, the stubs one block, the corners are square.", "Gegenüber 1:200: Palette und Schaumplatte sind ein Block, der Ventilator ist ein Punkt, das Gitter ein Feld, die Stutzen sind ein Block, die Ecken sind rechtwinklig."),
        ("Slots, louvres, lugs, rods, control box, drain stub and foam strips.", "Schlitze, Lamellen, Laschen, Stangen, Schaltkasten, Ablaufstutzen und Schaumstreifen."))
    modelled = decisions(
        ("The sign in the round: nine unlit solids, the mouth is a real opening in the pan and the grille a loose field in its frame.", "Das Zeichen als Körper: neun unbeleuchtete Volumen, die Mündung ist eine echte Öffnung in der Wanne und das Gitter ein loses Feld in seinem Rahmen."),
        ("Extruded blocks; the mouth is a twelve-sided opening of 500 mm, lined by a black ring 90 mm thick, 100 mm deep.", "Extrudierte Blöcke; die Mündung ist eine zwölfeckige Öffnung von 500 mm, 100 mm tief, mit einem 90 mm starken schwarzen Ring ausgekleidet."),
        ("The casing under the pan is closed; a black disc is the floor of the mouth.", "Das Gehäuse unter der Wanne ist geschlossen; eine schwarze Scheibe ist der Grund der Mündung."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
