"""🧯 Retro: three used fire dampers, one burnt-orange casing on two teal ones with mustard flange frames round cream blades, beside a chequered wall section with its opening, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-fire-dampers.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG = "used-fire-dampers"
FOLDER = next(kit.CATALOG.glob("*/" + SLUG)).relative_to(kit.CATALOG).as_posix()
PA, SP, WA = "pallet", "spacers", "wall"
ZINC, BOARD, DRIVE, LIME, BLOCK, WOOD, WIRE, BRASS, TAPE, PLATE = "galvanised-steel", "calcium-silicate", "actuator-housing", "mortar", "aerated-concrete", "softwood", "cable-sheath", "brass", "sealing-tape", "aluminium"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
CASE, BOX = {1: TE, 2: TE, 3: OR}, {1: OR, 2: OR, 3: TE}
SEAT = {"damper-3": (-1, .6, 0), "blade-3": (-1, .6, 0)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used fire dampers: a burnt-orange casing standing across two teal ones, mustard flange frames round cream blades, brown-black drives with a mustard hub, cream mortar remnants as torn paper patches, a striped pallet and a wall section of mustard and cream blocks with a teal infill round its opening.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Brandschutzklappen gezeichnet: ein gebrannt-oranges Gehäuse quer über zwei petrolfarbenen, senfgelbe Flanschrahmen um cremefarbene Klappenblätter, braunschwarze Antriebe mit senfgelber Nabe, cremefarbene Mörtelreste wie gerissene Papierflicken, eine gestreifte Palette und ein Wandstück aus senfgelben und cremefarbenen Steinen mit petrolfarbener Ausmörtelung um die Öffnung."}


def quad(a0, b0, a1, b1):
    """▭ A rectangle between two hand-set corners."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def cut(a0, b0, a1, b1, c):
    """✂ A rectangle with cut corners."""
    return [(a0 + c, b0), (a1 - c, b0), (a1, b0 + c), (a1, b1 - c), (a1 - c, b1), (a0 + c, b1), (a0, b1 - c), (a0, b0 + c)]


def loops(rings):
    """🧵 An outline and its openings as one path."""
    return " ".join("M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in ring) + " Z" for ring in rings)


def ranks(bone, z0, x1, y1):
    """🪜 The paint order of a part in the three views; the upper damper is ranked at its seat in the wall."""
    return tuple(round(r + s, 4) for r, s in zip((2 - z0, x1, y1), SEAT.get(bone, (0, 0, 0))))


def sheet(f, id, bone, plane, outline, a, b, ink, material, holes=(), key=()):
    """🧩 A plate in the damper frame (dampers) or in world rest metres: `xy` outline (ahead, up) swept across, `yz` outline (left, up) swept ahead, `zx` outline (ahead, left) swept up; `key` names the views with a key line."""
    ox, oy, oz = f.rest[bone]["o"]
    dx, dy = (ox, oy) if bone.startswith("damper") else (0, 0)
    move = {"xy": (dx, dy), "yz": (0, dy), "zx": (dx, 0)}[plane]
    push = {"xy": 0, "yz": dx, "zx": dy}[plane]
    outline, *holes = [[(u + move[0], v + move[1]) for u, v in ring] for ring in (outline, *holes)]
    a, b = a + push, b + push
    p, q = [s[0] for s in outline], [s[1] for s in outline]
    (x0, x1), (y0, y1), (z0, z1) = {"xy": ((min(p), max(p)), (min(q), max(q)), (a, b)), "yz": ((a, b), (min(q), max(q)), (min(p), max(p))), "zx": ((min(p), max(p)), (a, b), (min(q), max(q)))}[plane]
    face = {"xy": "elevation", "yz": "front", "zx": "plan"}[plane]
    side = {"elevation": quad(x0, y0, x1, y1), "front": quad(z0, y0, z1, y1), "plan": quad(x0, z0, x1, z1)}
    for view, rank in zip(kit.VIEWS, ranks(bone, z0, x1, y1)):
        rings = [outline, *holes] if view == face else [side[view]]
        if view == "elevation":
            rings = [[(u - ox, v - oy) for u, v in ring] for ring in rings]
        geometry = {"kind": "path", "d": loops(rings)} if len(rings) > 1 else {"kind": "poly", "points": pts(rings[0], kit.r4), "closed": True}
        f.shape((view,), {**f.base(id, bone, ink, rank, "detail" if view in key else "body"), **geometry})
    local = {"xy": lambda u, v: (u - ox, v - oy), "yz": lambda u, v: (v - oy, u - oz), "zx": lambda u, v: (v - oz, u - ox)}[plane]
    shift = {"xy": oz, "yz": ox, "zx": oy}[plane]
    f.solid(id, "extrude", bone, ink, material, "body", {"profile": pts([local(*s) for s in outline]), "plane": plane, "from": kit.r5(a - shift), "to": kit.r5(b - shift), **({"holes": [pts([local(*s) for s in h]) for h in holes]} if holes else {})})


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦 A square part between hand-set faces."""
    sheet(f, id, bone, "xy", quad(x0, y0, x1, y1), z0, z1, ink, material, **kw)


def disc(f, id, bone, cx, cy, r, z0, z1, ink, material, n):
    """🪙 A round part lying across a damper, round in the side elevation and in the body."""
    sheet(f, id, bone, "xy", arc(cx, cy, r, r, n=n), z0, z1, ink, material)


def blade(f, n, half, high, width):
    """🚪 The board in its closed place, one piece that turns about the axle."""
    bone = f"blade-{n}"
    x, y, _ = f.rest[bone]["o"]
    f.slab(f"d{n}-blade", bone, quad(x - half, y - high, x + half, y + high), -width, width, CR, BOARD, ranks(bone, -width, x + half, y + high), role="detail")


def soot(f, n, outline, face, proud):
    """🔥 A soot flame on the front face of a blade: hand-set (above the axle, left)."""
    bone = f"blade-{n}"
    x, y, _ = f.rest[bone]["o"]
    f.board(f"d{n}-soot", bone, outline, -face - proud, -face, BB, BOARD, ranks(bone, min(w for _, w in outline), x + face + proud, y + max(u for u, _ in outline)))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        box(f, f"skid-{i}", PA, 0, 1.2, 0, .022, z0, z1, MU, WOOD)
        for k, foot in enumerate([[(0, .022), (.145, .022), (.133, .1), (0, .1)], [(.5275, .022), (.6725, .022), (.661, .1), (.539, .1)], [(1.055, .022), (1.2, .022), (1.2, .1), (1.067, .1)]], 1):
            if i == 1 and k == 2:
                foot = [(.5275, .022), (.622, .022), (.661, .068), (.661, .1), (.539, .1)]
            sheet(f, f"block-{k}-{i}", PA, "xy", foot, z0, z1, OR, WOOD)
    sheet(f, "fork-break", PA, "xy", [(.604, .022), (.622, .022), (.661, .068), (.661, .09)], -.403, -.4, CR, WOOD, key=("elevation",))
    for k, x in enumerate((0, .5275, 1.055), 1):
        box(f, f"cross-board-{k}", PA, x, x + .145, .1, .122, -.4, .4, OR, WOOD)
    for k, (z0, z1) in enumerate([(-.4, -.26), (-.228, -.128), (-.074, .074), (.128, .228), (.26, .4)], 1):
        box(f, f"deck-{k}", PA, 0, 1.2, .122, .144, z0, z1, MU if k % 2 else OR, WOOD)
    for side, z in (("right", -.14), ("left", .14)):
        sheet(f, f"batten-{side}", SP, "xy", [(.07, .504), (1.13, .504), (1.118, .544), (.082, .544)], z - .03, z + .03, OR, WOOD)
    for id, z0, z1, y0, y1, ink in [("base-right", .5, 1.1, 0, .25, MU), ("base-left", 1.1, 1.5, 0, .25, CR), ("second-right", .5, .85, .25, .5, CR), ("second-left", .85, 1.5, .25, .5, MU), ("jamb-right", .5, .75, .5, .75, MU), ("jamb-left", 1.25, 1.5, .5, .75, CR), ("shoulder-right", .5, .75, .75, .9, CR), ("shoulder-left", 1.25, 1.5, .75, .9, MU), ("lintel", .5, 1.5, .9, 1.15, MU)]:
        box(f, f"wall-{id}", WA, .92, 1.12, y0, y1, z0, z1, ink, BLOCK, key=() if ink != CR else ("elevation", "front") if z0 == .5 and y0 >= .5 else ("front",))
    sheet(f, "wall-infill", WA, "yz", quad(.75, .5, 1.25, .9), .92, 1.12, TE, LIME, holes=[quad(.8, .55, 1.2, .85)])
    flames = {1: [(-.075, .02), (-.06, .085), (.01, .07), (.085, .1), (.035, .045), (.055, .005), (-.02, .012)], 2: [(-.08, .06), (-.07, .13), (.0, .118), (.06, .14), (.02, .09), (.095, .052), (-.01, .055)], 3: [(-.07, -.005), (-.08, .065), (-.01, .05), (.05, .08), (.025, .025), (.1, -.01), (-.005, .0)]}
    tops = {1: [[(.07, -.175), (.15, -.19), (.245, -.15), (.268, -.05), (.2, .015), (.105, -.03)], [(.1, .085), (.2, .07), (.26, .12), (.235, .18), (.125, .188)]], 2: [[(.08, -.085), (.18, -.122), (.272, -.055), (.268, .085), (.185, .15), (.09, .105)]], 3: [[(.07, -.19), (.145, -.178), (.162, -.1), (.088, -.072)], [(.145, 0), (.262, -.038), (.278, .1), (.21, .178), (.118, .138)]]}
    rights = {1: [[(.07, .028), (.15, .018), (.235, .048), (.254, .1), (.19, .118), (.078, .085)]], 2: [[(.092, .188), (.185, .182), (.262, .208), (.27, .272), (.18, .286), (.084, .256)]], 3: [[(.066, .036), (.128, .028), (.152, .09), (.125, .122), (.07, .108)], [(.2, .198), (.272, .188), (.28, .262), (.215, .284)]]}
    lefts = {1: [(.08, .05), (.2, .038), (.272, .12), (.2, .2), (.096, .172)], 2: [(.07, .182), (.165, .16), (.252, .2), (.238, .28), (.096, .268)], 3: [(.088, .03), (.242, .048), (.262, .13), (.15, .152), (.08, .1)]}
    stubs = {1: [(.42, .268), (.414, .292), (.392, .318)], 2: [(.42, .268), (.424, .296), (.44, .32)], 3: [(.42, .268), (.41, .29), (.386, .316)]}
    tapes = {1: [], 2: [(-.19, -.02, .309), (.06, .2, .307), (-.1, .12, -.022)], 3: [(-.2, .03, .31), (-.05, .17, -.021)]}
    for n in (1, 2, 3):
        d, x0, y0 = f"damper-{n}", *f.rest[f"damper-{n}"]["o"][:2]
        hole = quad(-.192, .008, .192, .292)
        sheet(f, f"d{n}-casing", d, "yz", quad(-.2, 0, .2, .3), .014, .486, CASE[n], ZINC, holes=[hole])
        for end, a, b in (("rear", 0, .014), ("front", .486, .5)):
            sheet(f, f"d{n}-flange-{end}", d, "yz", cut(-.23, -.03, .23, .33, .012), a, b, MU, ZINC, holes=[hole])
        sheet(f, f"d{n}-stop-upper", d, "yz", [(-.192, .18), (-.176, .18), (-.176, .276), (.176, .276), (.176, .18), (.192, .18), (.192, .292), (-.192, .292)], .134, .149, BB, ZINC)
        sheet(f, f"d{n}-stop-lower", d, "yz", [(-.192, .008), (.192, .008), (.192, .12), (.176, .12), (.176, .024), (-.176, .024), (-.176, .12), (-.192, .12)], .194, .209, BB, ZINC)
        blade(f, n, .02, .141, .19)
        soot(f, n, flames[n], .02, .003)
        for side, a, b in (("right", -.21, -.2), ("left", .2, .21)):
            disc(f, f"d{n}-bearing-{side}", d, .17, .15, .018, a, b, MU, ZINC, 20)
        sheet(f, f"d{n}-bracket", d, "xy", cut(.36, .02, .48, .28, .01), -.208, -.2, MU, ZINC)
        sheet(f, f"d{n}-actuator", d, "xy", [(.375, .04), (.387, .025), (.453, .025), (.465, .04), (.458, .264), (.448, .275), (.392, .275), (.382, .264)], -.288, -.208, BB, DRIVE)
        disc(f, f"d{n}-hub", d, .42, .075, .026, -.298, -.288, MU, DRIVE, 24)
        box(f, f"d{n}-label-ghost", d, .396, .444, .15, .236, -.291, -.288, OR, DRIVE)
        sheet(f, f"d{n}-release", d, "xy", cut(.295, .19, .355, .27, .008), -.24, -.2, BOX[n], DRIVE)
        disc(f, f"d{n}-release-button", d, .325, .23, .013, -.244, -.24, CR, DRIVE, 16)
        box(f, f"d{n}-probe", d, .318, .332, .224, .236, -.192, -.105, BB, ZINC)
        box(f, f"d{n}-fusible-link", d, .316, .334, .212, .248, -.105, -.091, OR, BRASS)
        f.path(f"d{n}-cable", d, [(x0 + x, y0 + y, -.248, .006) for x, y in stubs[n]], BB, WIRE, ranks(d, -.254, x0 + .446, y0 + .32))
        box(f, f"d{n}-type-plate", d, .295, .355, .058, .102, -.203, -.2, CR, PLATE, key=("elevation",))
        for k, lump in enumerate(tops[n], 1):
            sheet(f, f"d{n}-mortar-top-{k}", d, "zx", lump, .3, .312, CR, LIME, key=("plan",))
        for k, lump in enumerate(rights[n], 1):
            sheet(f, f"d{n}-mortar-right-{k}", d, "xy", lump, -.212, -.2, CR, LIME, key=("elevation",))
        sheet(f, f"d{n}-mortar-left", d, "xy", lefts[n], .2, .212, CR, LIME)
        for k, (a, b, y) in enumerate(tapes[n], 1):
            box(f, f"d{n}-tape-{k}", d, .5, .502, y - .006, y + .006, a, b, BB, TAPE)
    f.write(decisions(
        ("A stepped stack of three boxes: one burnt-orange casing across two teal ones, each closed by a cream blade in a mustard frame and carrying an upright brown-black drive; beside it a chequered wall section with an empty opening of the same size.", "Ein gestufter Stapel aus drei Kästen: ein gebrannt-oranges Gehäuse quer über zwei petrolfarbenen, jedes mit cremefarbenem Klappenblatt im senfgelben Rahmen und stehendem braunschwarzem Antrieb; daneben ein geschachtes Wandstück mit leerer Öffnung gleicher Grösse."),
        ("Outer sizes as the asset. Drawn thicker than real: casing sheet 8 mm, flanges 14 mm, blade stops 16 mm, probe 12 mm, cable stub 12 mm. The drive narrows from 90 to 76 mm towards the top, pallet blocks from 145 to 122 mm, flange corners are cut by 12 mm.", "Aussenmasse wie das Asset. Dicker als echt gezeichnet: Gehäuseblech 8 mm, Flansche 14 mm, Klappenanschläge 16 mm, Fühler 12 mm, Kabelstummel 12 mm. Der Antrieb verjüngt sich nach oben von 90 auf 76 mm, die Palettenklötze von 145 auf 122 mm, die Flanschecken sind um 12 mm gekappt."),
        ("Mortar remnants are cream patches of 12 mm, different on each damper; soot is one flame per blade; the label ghost is one orange field; the fork damage is a cut corner with a cream break; the blockwork alternates mustard and cream.", "Mörtelreste sind cremefarbene Flicken von 12 mm, an jeder Klappe andere; der Russ ist eine Flamme je Blatt; der Etikettenschatten ist ein oranges Feld; der Staplerschaden ist eine gekappte Ecke mit cremefarbenem Bruch; das Mauerwerk wechselt zwischen Senfgelb und Creme."),
        ("Axle, bolts, corner holes, lock seams, thermal-break slots, nails, wood grain, dust and rasp marks.", "Achse, Schrauben, Ecklöcher, Falznähte, Schlitze der thermischen Trennung, Nägel, Holzmaserung, Staub und Raspelspuren.")),
        decisions(
        ("The cut-out in the round: every ink mass of the drawing is one unlit solid.", "Der Scherenschnitt als Körper: jede Farbfläche der Zeichnung ist ein unbeleuchtetes Volumen."),
        ("Same sizes and thickenings as the drawing; labels, tape and soot stand 2 to 3 mm proud, hub and bearings 10 mm.", "Gleiche Masse und Verdickungen wie die Zeichnung; Schilder, Band und Russ stehen 2 bis 3 mm vor, Nabe und Lager 10 mm."),
        ("Each casing is an open tube with both flange frames, the blade a separate board that turns between its two U-shaped stops; the infill is a ring one can look through.", "Jedes Gehäuse ist ein offenes Rohr mit beiden Flanschrahmen, das Blatt eine eigene Platte, die zwischen ihren zwei U-förmigen Anschlägen dreht; die Ausmörtelung ist ein Ring, durch den man hindurchsieht."),
        ("Everything the drawing omits, and the linkage between drive and blade.", "Alles, was die Zeichnung weglässt, und das Gestänge zwischen Antrieb und Blatt.")), NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        box(f, f"skid-{i}", PA, 0, 1.2, 0, .024, z0, z1, MU, WOOD)
        for k, foot in enumerate([[(0, .024), (.145, .024), (.125, .1), (0, .1)], [(.5275, .024), (.6725, .024), (.655, .1), (.545, .1)], [(1.055, .024), (1.2, .024), (1.2, .1), (1.075, .1)]], 1):
            if i == 1 and k == 2:
                foot = [(.5275, .024), (.61, .024), (.655, .074), (.655, .1), (.545, .1)]
            sheet(f, f"block-{k}-{i}", PA, "xy", foot, z0, z1, OR, WOOD)
    for k, (z0, z1, ink) in enumerate([(-.4, -.275, MU), (-.225, .225, OR), (.275, .4, MU)], 1):
        box(f, f"deck-{k}", PA, 0, 1.2, .122, .144, z0, z1, ink, WOOD)
    for k, x in enumerate((0, .5275, 1.055), 1):
        box(f, f"cross-board-{k}", PA, x, x + .145, .1, .122, -.4, .4, OR, WOOD)
    for side, z in (("right", -.14), ("left", .14)):
        sheet(f, f"batten-{side}", SP, "xy", [(.07, .504), (1.13, .504), (1.112, .544), (.088, .544)], z - .03, z + .03, OR, WOOD)
    for id, z0, z1, y0, y1, ink in [("base", .5, 1.5, 0, .5, MU), ("jamb-right", .5, .75, .5, .9, CR), ("jamb-left", 1.25, 1.5, .5, .9, CR), ("lintel", .5, 1.5, .9, 1.15, MU)]:
        box(f, f"wall-{id}", WA, .92, 1.12, y0, y1, z0, z1, ink, BLOCK, key=() if ink != CR else ("elevation", "front") if z0 == .5 and y0 >= .5 else ("front",))
    sheet(f, "wall-infill", WA, "yz", quad(.75, .5, 1.25, .9), .92, 1.12, TE, LIME, holes=[quad(.8, .55, 1.2, .85)])
    flames = {1: [(-.07, .01), (-.06, .1), (.07, .095), (.02, .05), (.06, .005)], 2: [(-.07, .04), (-.075, .13), (.05, .14), (.015, .085), (.085, .045)], 3: [(-.075, -.02), (-.06, .07), (.045, .075), (.02, .02), (.085, -.025)]}
    tops = {1: [(.075, -.175), (.22, -.165), (.255, -.03), (.115, .005)], 2: [(.095, -.085), (.255, -.065), (.265, .095), (.11, .115)], 3: [(.13, -.005), (.265, -.035), (.275, .125), (.145, .155)]}
    rights = {1: [(.07, .022), (.235, .03), (.255, .112), (.078, .1)], 2: [(.085, .19), (.262, .2), (.27, .28), (.095, .274)], 3: [(.065, .03), (.155, .026), (.158, .122), (.07, .114)]}
    lefts = {1: [(.08, .042), (.262, .06), (.242, .192), (.095, .182)], 2: [(.07, .172), (.255, .182), (.242, .28), (.088, .274)], 3: [(.088, .03), (.252, .04), (.264, .142), (.088, .13)]}
    for n in (1, 2, 3):
        d = f"damper-{n}"
        hole = quad(-.186, .014, .186, .286)
        sheet(f, f"d{n}-casing", d, "yz", quad(-.2, 0, .2, .3), .026, .474, CASE[n], ZINC, holes=[hole])
        for end, a, b in (("rear", 0, .026), ("front", .474, .5)):
            sheet(f, f"d{n}-flange-{end}", d, "yz", cut(-.23, -.03, .23, .33, .018), a, b, MU, ZINC, holes=[hole])
        sheet(f, f"d{n}-stop", d, "yz", [(-.186, .014), (.186, .014), (.186, .115), (.164, .115), (.164, .036), (-.164, .036), (-.164, .115), (-.186, .115)], .194, .216, BB, ZINC)
        blade(f, n, .02, .134, .184)
        soot(f, n, flames[n], .02, .006)
        sheet(f, f"d{n}-actuator", d, "xy", [(.365, .025), (.475, .025), (.462, .275), (.378, .275)], -.28, -.2, BB, DRIVE)
        disc(f, f"d{n}-hub", d, .42, .08, .03, -.288, -.28, MU, DRIVE, 20)
        box(f, f"d{n}-release", d, .29, .35, .19, .27, -.24, -.2, BOX[n], DRIVE)
        box(f, f"d{n}-probe", d, .31, .332, .219, .241, -.186, -.09, OR, BRASS)
        sheet(f, f"d{n}-mortar-top", d, "zx", tops[n], .3, .315, CR, LIME, key=("plan",))
        sheet(f, f"d{n}-mortar-right", d, "xy", rights[n], -.215, -.2, CR, LIME, key=("elevation",))
        sheet(f, f"d{n}-mortar-left", d, "xy", lefts[n], .2, .215, CR, LIME)
    f.write(decisions(
        ("The stepped stack keeps its three inks: burnt orange across teal, mustard frames, brown-black drives with one mustard hub; the wall section is a mustard base and lintel with two cream jambs round a teal infill.", "Der gestufte Stapel behält seine drei Farben: Orange quer über Petrol, senfgelbe Rahmen, braunschwarze Antriebe mit einer senfgelben Nabe; das Wandstück besteht aus senfgelbem Sockel und Sturz mit zwei cremefarbenen Leibungen um eine petrolfarbene Ausmörtelung."),
        ("Outer sizes as the asset. Widened for the scale: casing sheet 14 mm, flanges 26 mm, lower blade stop 22 mm, probe 22 mm. The drive with its bracket is one wedge from 110 to 84 mm, the hub 60 mm across.", "Aussenmasse wie das Asset. Für den Massstab verbreitert: Gehäuseblech 14 mm, Flansche 26 mm, unterer Klappenanschlag 22 mm, Fühler 22 mm. Der Antrieb ist mit seiner Konsole ein Keil von 110 auf 84 mm, die Nabe misst 60 mm."),
        ("One four-cornered mortar patch of 15 mm per face, one angular soot flame per blade, probe and fusible link in one bar, five deck boards as three, nine wall blocks as base, two jambs and lintel.", "Ein viereckiger Mörtelflicken von 15 mm je Seite, eine kantige Russflamme je Blatt, Fühler und Schmelzlot in einem Stab, fünf Deckbretter als drei, neun Wandsteine als Sockel, zwei Leibungen und Sturz."),
        ("Upper blade stop, bearings, cable stub, type plate, label ghost, release button, sealing tape and the cream break of the damaged block.", "Oberer Klappenanschlag, Lager, Kabelstummel, Typenschild, Etikettenschatten, Auslöseknopf, Dichtband und der cremefarbene Bruch des beschädigten Klotzes.")),
        decisions(
        ("Fewer, thicker cut-outs: each ink mass of the drawing is one unlit solid.", "Weniger, dickere Ausschnitte: jede Farbfläche der Zeichnung ist ein unbeleuchtetes Volumen."),
        ("Same sizes as the drawing; soot stands 6 mm, the hub 8 mm and mortar 15 mm proud.", "Gleiche Masse wie die Zeichnung; der Russ steht 6 mm, die Nabe 8 mm und der Mörtel 15 mm vor."),
        ("Casings stay open tubes between two frames with a turning blade; the pallet keeps its fork openings.", "Die Gehäuse bleiben offene Rohre zwischen zwei Rahmen mit drehendem Blatt; die Palette behält ihre Gabelöffnungen."),
        ("Everything the drawing omits.", "Alles, was die Zeichnung weglässt.")))


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        for k, foot in enumerate([[(0, 0), (.145, 0), (.115, .1), (0, .1)], [(.5275, 0), (.6725, 0), (.65, .1), (.55, .1)], [(1.055, 0), (1.2, 0), (1.2, .1), (1.085, .1)]], 1):
            sheet(f, f"block-{k}-{i}", PA, "xy", foot, z0, z1, OR, WOOD)
    box(f, "deck", PA, 0, 1.2, .1, .144, -.4, .4, MU, WOOD)
    for side, z0, z1 in (("right", -.17, -.11), ("left", .11, .17)):
        box(f, f"batten-{side}", SP, .07, 1.13, .504, .544, z0, z1, OR, WOOD)
    sheet(f, "wall-plate", WA, "yz", quad(.5, 0, 1.5, 1.15), .92, 1.12, MU, BLOCK, holes=[quad(.74, .49, 1.26, .91)])
    sheet(f, "wall-infill", WA, "yz", quad(.74, .49, 1.26, .91), .92, 1.12, TE, LIME, holes=[quad(.8, .55, 1.2, .85)])
    crusts = {1: [(.07, -.15), (.27, -.13), (.26, .06), (.08, .03)], 2: [(.08, -.08), (.27, -.1), (.25, .1), (.07, .12)], 3: [(.08, -.06), (.25, -.09), (.27, .14), (.1, .12)]}
    sides = {1: [(.07, .03), (.26, .05), (.25, .15), (.08, .12)], 2: [(.08, .16), (.26, .17), (.27, .27), (.09, .26)], 3: [(.07, .04), (.23, .03), (.25, .14), (.08, .15)]}
    for n in (1, 2, 3):
        d = f"damper-{n}"
        hole = quad(-.175, .025, .175, .275)
        sheet(f, f"d{n}-casing", d, "yz", quad(-.2, 0, .2, .3), .04, .46, CASE[n], ZINC, holes=[hole])
        for end, a, b in (("rear", 0, .04), ("front", .46, .5)):
            sheet(f, f"d{n}-flange-{end}", d, "yz", quad(-.23, -.03, .23, .33), a, b, MU, ZINC, holes=[hole])
        blade(f, n, .025, .123, .173)
        sheet(f, f"d{n}-drive", d, "xy", [(.32, .025), (.455, .025), (.44, .275), (.335, .275)], -.28, -.2, BB, DRIVE)
        disc(f, f"d{n}-hub", d, .3875, .095, .036, -.29, -.28, MU, DRIVE, 14)
        sheet(f, f"d{n}-mortar-top", d, "zx", crusts[n], .3, .312, CR, LIME, key=("plan",))
        sheet(f, f"d{n}-mortar-right", d, "xy", sides[n], -.212, -.2, CR, LIME, key=("elevation",))
    f.write(decisions(
        ("Three framed boxes in burnt orange and teal with a cream blade and a brown-black drive, on a mustard pallet with burnt-orange blocks; the wall section is one mustard plate with a teal ring round its opening.", "Drei gerahmte Kästen in Orange und Petrol mit cremefarbenem Blatt und braunschwarzem Antrieb auf einer senfgelben Palette mit orangen Klötzen; das Wandstück ist eine senfgelbe Platte mit einem petrolfarbenen Ring um die Öffnung."),
        ("Outer sizes as the asset. Widened: flanges 40 mm, casing walls 25 mm, blade 50 mm, infill ring 60 mm, hub 72 mm across; the drive with bracket and release is one wedge from 135 to 105 mm.", "Aussenmasse wie das Asset. Verbreitert: Flansche 40 mm, Gehäusewände 25 mm, Blatt 50 mm, Ausmörtelungsring 60 mm, Nabe 72 mm; der Antrieb ist mit Konsole und Auslöser ein Keil von 135 auf 105 mm."),
        ("One enlarged mortar patch on the top and one on the drive side of each casing, no remnant on the far side; the pallet is a closed deck on nine splayed blocks.", "Ein vergrösserter Mörtelflicken oben und einer auf der Antriebsseite jedes Gehäuses, keiner auf der abgewandten Seite; die Palette ist ein geschlossenes Deck auf neun ausgestellten Klötzen."),
        ("Soot, blade stops, probe, release box, block courses, skid boards and board gaps.", "Russ, Klappenanschläge, Fühler, Auslösekasten, Steinlagen, Kufenbretter und Brettfugen.")),
        decisions(
        ("The stack as thick unlit cut-outs, open where the ducts are open.", "Der Stapel als dicke, unbeleuchtete Ausschnitte, offen, wo die Kanäle offen sind."),
        ("Same sizes and widenings as the drawing; mortar stands 12 mm, the hub 10 mm proud.", "Gleiche Masse und Verbreiterungen wie die Zeichnung; der Mörtel steht 12 mm, die Nabe 10 mm vor."),
        ("Each casing is an open tube with two frames and a turning blade; blocks stand apart so that the fork openings stay open on all sides.", "Jedes Gehäuse ist ein offenes Rohr mit zwei Rahmen und drehendem Blatt; die Klötze stehen einzeln, damit die Gabelöffnungen allseitig offen bleiben."),
        ("Everything the drawing omits.", "Alles, was die Zeichnung weglässt.")))


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "pallet-slab", PA, 0, 1.2, 0, .144, -.4, .4, OR, WOOD)
    box(f, "batten-slab", SP, .1, 1.1, .425, .5, -.18, .18, OR, WOOD)
    sheet(f, "wall-plate", WA, "yz", quad(.5, 0, 1.5, 1.15), .92, 1.12, MU, BLOCK, holes=[quad(.69, .4, 1.31, .96)])
    sheet(f, "wall-infill", WA, "yz", quad(.69, .4, 1.31, .96), .92, 1.12, TE, LIME, holes=[quad(.77, .48, 1.23, .88)])
    mouth = quad(-.155, .045, .155, .255)
    for n, rear, joint, front, low in ((1, 0, .4, .52, -.03), (2, -.02, .38, .5, -.03), (3, 0, .38, .5, -.07)):
        d = f"damper-{n}"
        sheet(f, f"d{n}-casing", d, "yz", quad(-.23, low, .23, .33), rear, joint, CASE[n], ZINC, holes=[mouth])
        sheet(f, f"d{n}-frame", d, "yz", quad(-.23, low, .23, .33), joint, front, MU, ZINC, holes=[mouth])
        blade(f, n, .0375, .105, .155)
        box(f, f"d{n}-drive", d, .23, .36, 0, .3, -.305, -.23, BB, DRIVE)
    f.write(decisions(
        ("A burnt-orange box across two teal ones, each with a mustard front frame round a cream blade and one brown-black drive; beside it a mustard wall plate with a teal ring round its opening.", "Ein oranger Kasten quer über zwei petrolfarbenen, jeder mit senfgelbem Frontrahmen um ein cremefarbenes Blatt und einem braunschwarzen Antrieb; daneben eine senfgelbe Wandplatte mit petrolfarbenem Ring um die Öffnung."),
        ("Casings take their flange outline of 460 x 360 mm with walls of 75 mm and lower openings 310 x 210 mm; the front frame is widened to 120 mm, the blade to 75 mm, the infill ring to 80 mm. The lower casings are 20 mm longer so that they meet, the upper one is 40 mm deeper so that it stands on them.", "Die Gehäuse nehmen ihren Flanschumriss von 460 x 360 mm an, mit 75 mm dicken Wänden und Öffnungen von 310 x 210 mm; der Frontrahmen ist auf 120 mm, das Blatt auf 75 mm, der Ausmörtelungsring auf 80 mm verbreitert. Die unteren Gehäuse sind 20 mm länger, damit sie sich berühren, das obere ist 40 mm tiefer, damit es auf ihnen steht."),
        ("Front flange and casing are two colour fields, the rear flange is absorbed; pallet and battens are one slab each, the batten slab is hidden between the casings; the drive is one upright bar of 130 mm.", "Frontflansch und Gehäuse sind zwei Farbfelder, der hintere Flansch geht im Gehäuse auf; Palette und Latten sind je eine Platte, die Lattenplatte liegt verdeckt zwischen den Gehäusen; der Antrieb ist ein stehender Balken von 130 mm."),
        ("Mortar remnants, hub, fork openings, soot and all smaller parts.", "Mörtelreste, Nabe, Gabelöffnungen, Russ und alle kleineren Teile.")),
        decisions(
        ("Three open boxes, their blades, their drives, a slab and a plate with a hole.", "Drei offene Kästen, ihre Blätter, ihre Antriebe, eine Platte und eine Wandscheibe mit Loch."),
        ("Same widened sizes as the drawing.", "Gleiche verbreiterte Masse wie die Zeichnung."),
        ("Casings are open from end to end with the blade recessed, the infill is a ring the damper passes through.", "Die Gehäuse sind von Ende zu Ende offen mit zurückgesetztem Blatt, die Ausmörtelung ist ein Ring, durch den die Klappe geht."),
        ("Everything the drawing omits.", "Alles, was die Zeichnung weglässt.")))


for draw in (s50, s100, s200, s500):
    draw()
