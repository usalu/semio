"""🗼️ Retro: used cooling tower on two bearers, a teal hood leaning in under a cream deck with an open round hole, a band of mustard louvres between dark pegs over an orange basin, and the flared teal fan ring lying beside it, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-cooling-tower.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, blob, matmul, apply, pts, turn, VIEWS, X, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-cooling-tower", "🧱️components/used-cooling-tower"
TW, LV, RG, FAN = "tower", "louvres", "fan-ring", "fan"
GRP, FILL, PVC, GALV, PAINT, ALU, WOOD = "grp-weathered", "pvc-fill-scaled", "pvc-grey", "galvanised-steel", "painted-steel", "aluminium", "spruce-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FACES = ("right", "left", "front", "rear")
CORNERS = (("rr", 0, -1), ("rl", 0, 1), ("fr", 1, -1), ("fl", 1, 1))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used cooling tower: a teal hood whose four walls lean in under an oversailing cream deck with a real round hole and a mustard collar of empty dark studs, a band of sloping mustard louvres with cream lime crusts between four brown-black pegs that thin towards the orange basin, dark skids on one orange and one mustard bearer, a cream trapezoid hatch, cream lime and chalk runs, and beside it the flared teal fan ring with orange bridge bars, a dark motor, four mustard paddle blades on the fan bone and dark guard hoops.", "de": "Retro-Fassung, für jeden Massstab von Hand gezeichnet auf dem Rig des gebrauchten Kühlturms: eine petrolfarbene Haube, deren vier Wände sich unter einem überstehenden cremefarbenen Deck mit echtem rundem Loch und senfgelbem Kragen mit leeren dunklen Stehbolzen nach innen neigen, ein Band schräger senfgelber Lamellen mit cremefarbenen Kalkkrusten zwischen vier braunschwarzen Pflöcken, die zur orangefarbenen Wanne hin dünner werden, dunkle Kufen auf einem orangefarbenen und einem senfgelben Kantholz, eine cremefarbene Trapezklappe, cremefarbene Kalk- und Kreidespuren und daneben der ausgestellte petrolfarbene Lüfterring mit orangefarbenen Brückenstäben, dunklem Motor, vier senfgelben Paddelschaufeln am Lüfterknochen und dunklen Schutzgitterreifen."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def block(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, z=None, **kw):
    """🧱️ A plate between two lateral positions with its two upper edges cut."""
    outline = [(x0, y0), (x1, y0), (x1, y1 - cut), (x1 - cut, y1), (x0 + cut, y1), (x0, y1 - cut)] if cut else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, z or order(z0, x1, y1), **kw)


def tilt(f, id, bone, sections, ink, material, z, role="body"):
    """📐️ A prism through level sections that may lean: (height, centre ahead, centre left, half length, half width, squareness)."""
    f._loft(id, bone, [f.section(bone, (x, y, zc), hz, hx, n, Z, X) for y, x, zc, hx, hz, n in sections], ink, material, z, role, VIEWS, True, {})


def ring(f, id, bone, cx, outer, inner, n, ink, material, z):
    """⭕️ A ring turned about the upright axis at (cx, 0): outer and inner stations (height, radius); open in the plan, a band in both elevations."""
    o = f.rest[bone]["o"]
    loop = [(y - o[1], r) for y, r in outer + inner]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": pts(loop + [loop[0]]), "axis": [0, 1, 0], "origin": [round(cx - o[0], 5), 0, 0]})
    band = lambda c: [(c - r, y) for y, r in outer] + [(c + r, y) for y, r in reversed(outer)]
    f.flat("elevation", id, bone, band(cx), ink, z[0], role="body")
    f.flat("front", id, bone, band(0), ink, z[1], role="body")
    big, small = max(r for _, r in outer), min(r for _, r in inner)
    d = lambda points: "M" + " L".join(f"{round(a, 4)} {round(b, 4)}" for a, b in points) + " Z"
    f.shape(("plan",), {**f.base(id, bone, ink, z[2]), "kind": "path", "d": d(arc(cx, 0, big, big, n=n)) + " " + d(list(reversed(arc(cx, 0, small, small, n=n))))})


def slat(f, id, face, a0, a1, y, half, thick, deg, ink, n=14):
    """🪟️ One sloping louvre board of one face: its outer edge high at the face, its inner edge low inside."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    inset = half * c + thick * s
    if face == "right":
        ends, xa, ya, z = [(a0, y, -.65 + inset), (a1, y, -.65 + inset)], (0, -s, c), (0, -c, -s), (2.65, a1, y)
    elif face == "left":
        ends, xa, ya, z = [(a0, y, .65 - inset), (a1, y, .65 - inset)], (0, -s, -c), (0, c, -s), (1.35, a1, y)
    elif face == "front":
        ends, xa, ya, z = [(1.3 - inset, y, a0), (1.3 - inset, y, a1)], (-c, -s, 0), (s, -c, 0), (2 - a0, 1.3, y)
    else:
        ends, xa, ya, z = [(inset, y, a0), (inset, y, a1)], (c, -s, 0), (s, c, 0), (2 - a0, 2 * inset, y)
    f._loft(id, LV, [f.section(LV, p, half, thick, n, xa, ya) for p in ends], ink, GRP, z, "body", VIEWS, True, {})


def deck(f, tag, side, r, n, y0, y1, cut):
    """🕳️ One half of the deck: its inner edge is bitten out by half of the round opening, so the two halves leave a real hole."""
    edge = [(0.0, 0.0)] + [(.65 + r * math.cos(math.radians(180 - 180 * i / n)), r * math.sin(math.radians(180 - 180 * i / n))) for i in range(n + 1)]
    edge += [(1.3, 0.0), (1.3, .65 - cut), (1.3 - cut, .65), (cut, .65), (0.0, .65 - cut)]
    f.board(f"deck-{tag}", TW, [(u, side * w) for u, w in edge], y0 - .1, y1 - .1, CR, GRP, order(-.65 if side < 0 else .2, 1.3, y1), role="detail")


def blade(f, id, y, outline, half, pitch, deg, ink, z):
    """🪃️ One fan paddle: a flat outline (out along the radius, across) pitched about its radius and turned to its place; drawn in the plan only, the ring hides it elsewhere."""
    rot = matmul(turn("y", deg), turn("x", pitch))
    f.plate(id, FAN, "zx", [(t, 2.1 + r) for r, t in outline], y - half, y + half, ink, ALU, rotation=rot, pivot=(2.1, y, 0))
    turned = [apply(rot, (r, 0, t)) for r, t in outline]
    f.flat("plan", id, FAN, [(2.1 + p[0], p[2]) for p in turned], ink, z, role="body")


def cross(f, id, y0, y1, reach, arm, waist, ink, z):
    """✚️ The whole fan as one cross of four paddles with a waist at the hub: plan only, as the blades."""
    outline = []
    for k in range(4):
        a = math.radians(90 * k)
        for u, v in ((waist, -waist), (reach * .55, -arm), (reach, -arm * .8), (reach, arm * .8), (reach * .55, arm)):
            outline.append((2.1 + u * math.cos(a) - v * math.sin(a), u * math.sin(a) + v * math.cos(a)))
    f.plate(id, FAN, "zx", [(w, u) for u, w in outline], y0, y1, ink, ALU)
    f.flat("plan", id, FAN, outline, ink, z, role="body")


def s50():
    f = Fig(SLUG, FOLDER, 50)
    face = lambda y: -.65 + .015 * (y - 1.08) / 1.05
    block(f, "bearer-rear-timber", "bearer-rear", .15, .25, 0, .1, -.7, .7, OR, WOOD, cut=.012)
    block(f, "bearer-front-timber", "bearer-front", 1.05, 1.15, 0, .1, -.7, .7, MU, WOOD, cut=.012)
    f.slab("skid-r", TW, [(.04, .1), (1.26, .1), (1.3, .22), (0, .22)], -.65, -.59, BB, GALV, order(-.65, 1.3, .22))
    f.slab("skid-l", TW, [(.04, .1), (1.26, .1), (1.3, .22), (0, .22)], .59, .65, BB, GALV, order(.59, 1.3, .22))
    block(f, "cross-rear", TW, 0, .06, .1, .22, -.59, .59, TE, GALV)
    block(f, "cross-front", TW, 1.24, 1.3, .1, .22, -.59, .59, TE, GALV)
    block(f, "basin-floor", TW, .02, 1.28, .22, .24, -.63, .63, BB, GRP)
    block(f, "basin-wall-r", TW, 0, 1.3, .22, .6, -.65, -.63, OR, GRP)
    block(f, "basin-wall-l", TW, 0, 1.3, .22, .6, .63, .65, OR, GRP)
    block(f, "basin-wall-rear", TW, 0, .02, .22, .6, -.63, .63, OR, GRP)
    block(f, "basin-wall-front", TW, 1.28, 1.3, .22, .6, -.63, .63, OR, GRP)
    for tag, ahead, s in CORNERS:
        x = lambda h: 1.3 - h if ahead else h
        tilt(f, f"post-{tag}", TW, [(.6, x(.042), s * .608, .042, .042, 8), (.84, x(.05), s * .6, .05, .05, 8), (1.08, x(.0625), s * .5875, .0625, .0625, 8)], BB, GRP, order(-.65 if s < 0 else .525, 1.3 if ahead else .125, 1.08))
    for name in FACES:
        a0, a1 = (.11, 1.19) if name in ("right", "left") else (-.54, .54)
        for i, y in enumerate((.668, .786, .904, 1.018), 1):
            slat(f, f"louvres-{name}-{i}", name, a0, a1, y, .08, .009, 45, MU)
            sag = .006 if i % 2 else -.004
            top = y + .062
            if name == "right":
                line = [(.14, top, -.655, .006), (.62, top - sag, -.656, .009), (1.16, top, -.655, .006)]
            elif name == "left":
                line = [(.14, top, .655, .006), (.7, top - sag, .656, .009), (1.16, top, .655, .006)]
            elif name == "front":
                line = [(1.305, top, -.5, .006), (1.306, top - sag, .05, .009), (1.305, top, .5, .006)]
            else:
                line = [(.008, top, -.5, .006), (.009, top - sag, -.08, .009), (.008, top, .5, .006)]
            near = {"right": -.67, "left": .64, "front": -.5, "rear": -.5}[name]
            f.path(f"lime-crust-{name}-{i}", LV, line, CR, GRP, order(near, 1.31 if name == "front" else 1.19 if name != "rear" else .0, top + .01), role="detail", slender=True)
    block(f, "fill", TW, .03, 1.27, 1.13, 1.73, -.62, .62, MU, FILL)
    f.path("spray-header", TW, [(.03, 1.84, 0, .03), (.7, 1.84, 0, .034), (1.38, 1.84, 0, .03)], TE, PVC, order(-.03, 1.38, 1.87))
    for k, x in enumerate((.2, .5, .8, 1.1), 1):
        f.path(f"spray-lateral-{k}", TW, [(x, 1.84, -.6, .012), (x, 1.84, 0, .018), (x, 1.84, .6, .012)], MU, PVC, order(-.6, x + .02, 1.86))
    f.run("spray-cap", TW, [(1.38, 1.84, .05, .05, 2), (1.395, 1.84, .05, .05, 2)], OR, PVC, order(-.05, 1.395, 1.89))
    block(f, "eliminator", TW, .03, 1.27, 1.94, 2.06, -.62, .62, BB, PVC)
    f.board("eliminator-lime", TW, blob([(.74, .05), (.86, .02), (.97, .1), (.93, .22), (.8, .27), (.7, .17)], n=4), 1.96, 1.97, CR, PVC, order(.02, .97, 2.07), role="detail")
    tilt(f, "casing-r", TW, [(1.08, .65, -.64, .65, .01, 14), (2.13, .65, -.625, .635, .01, 14)], TE, GRP, order(-.65, 1.3, 2.13))
    tilt(f, "casing-l", TW, [(1.08, .65, .64, .65, .01, 14), (2.13, .65, .625, .635, .01, 14)], TE, GRP, order(.63, 1.3, 2.13))
    tilt(f, "casing-rear", TW, [(1.08, .01, 0, .01, .63, 14), (2.13, .025, 0, .01, .615, 14)], TE, GRP, order(-.63, .02, 2.13))
    tilt(f, "casing-front", TW, [(1.08, 1.29, 0, .01, .63, 14), (2.13, 1.275, 0, .01, .615, 14)], TE, GRP, order(-.63, 1.3, 2.13))
    f.slab("hatch", TW, [(.4, 1.37), (.9, 1.37), (.875, 1.77), (.425, 1.77)], -.662, -.64, CR, GRP, order(-.662, .9, 1.77), role="detail")
    for i, y in enumerate((1.47, 1.67), 1):
        block(f, f"hatch-latch-{i}", TW, .845, .9, y - .018, y + .018, -.672, -.662, MU, GRP, z=order(-.672, .9, y), role="detail")
    for i, (x, y1, r) in enumerate(((.16, 1.9, .012), (.235, 1.98, .01), (1.09, 1.86, .013)), 1):
        f.path(f"chalk-streak-{i}", TW, [(x, 2.125, face(2.125) - .003, r), (x + .004, y1 + .06, face(y1 + .06) - .003, r * .8), (x, y1, face(y1) - .002, .004)], CR, GRP, order(-.66, 1.29, 2.12), role="detail")
    f.slab("water-line-r", TW, [(.05, .45), (1.25, .45), (1.25, .478), (1.02, .492), (.8, .474), (.56, .497), (.31, .476), (.05, .488)], -.66, -.65, CR, GRP, order(-.66, 1.25, .5), role="detail")
    f.slab("water-line-front", TW, [(1.3, .45), (1.31, .45), (1.31, .482), (1.3, .482)], -.6, .6, CR, GRP, order(-.6, 1.31, .482), role="detail")
    for i, (x, y1, r) in enumerate(((.33, .3, .012), (.61, .26, .014), (1.07, .33, .011)), 1):
        f.path(f"lime-run-{i}", TW, [(x, .455, -.656, r), (x + .005, y1 + .07, -.656, r * .8), (x, y1, -.654, .004)], CR, GRP, order(-.67, 1.26, .46), role="detail")
    f.path("overflow-lime-run", TW, [(1.306, .51, -.35, .013), (1.306, .38, -.345, .01), (1.304, .28, -.35, .004)], CR, GRP, order(-.37, 1.32, .5), role="detail")
    deck(f, "r", -1, .46, 18, 2.13, 2.15, .03)
    deck(f, "l", 1, .46, 18, 2.13, 2.15, .03)
    f.board("deck-moss", TW, [(.03, -.62), (.22, -.62), (.25, -.53), (.165, -.44), (.1, -.37), (.03, -.39)], 2.05, 2.062, TE, GRP, order(-.62, .25, 2.162))
    ring(f, "collar", TW, .65, [(2.15, .53), (2.184, .53)], [(2.184, .46), (2.15, .46)], 36, MU, GRP, order(-.53, 1.18, 2.184))
    for i in range(8):
        a = math.radians(22.5 + 45 * i)
        x, z = .65 + .495 * math.cos(a), .495 * math.sin(a)
        f.path(f"collar-stud-{i + 1}", TW, [(x, 2.18, z, .008), (x, 2.209, z, .006)], BB, GALV, order(z - .008, x + .008, 2.209), role="detail")
    for tag, x0, s in (("rr", .02, -1), ("rl", .02, 1), ("fr", 1.2, -1), ("fl", 1.2, 1)):
        f.slab(f"lug-{tag}", TW, [(x0, 2.15), (x0 + .08, 2.15), (x0 + .064, 2.21), (x0 + .016, 2.21)], min(s * .595, s * .607), max(s * .595, s * .607), BB, GALV, order(-.607 if s < 0 else .595, x0 + .08, 2.21))
    f.run("outlet-stub", TW, [(1.3, .32, .045, .045, 2), (1.4, .32, .045, .045, 2)], TE, PVC, order(.255, 1.4, .365), zc=.3)
    f.run("outlet-blank", TW, [(1.4, .32, .1, .1, 2), (1.416, .32, .1, .1, 2)], MU, GALV, order(.2, 1.416, .42), zc=.3)
    f.run("overflow-stub", TW, [(1.3, .54, .03, .03, 2), (1.36, .54, .03, .03, 2)], TE, PVC, order(-.38, 1.36, .57), zc=-.35)
    f.run("make-up-stub", TW, [(1.3, .54, .016, .016, 2), (1.35, .54, .016, .016, 2)], TE, PVC, order(.464, 1.35, .556), zc=.48)
    ring(f, "ring-shell", RG, 2.1, [(0, .53), (.014, .53), (.014, .492), (.05, .476), (.12, .468), (.2, .476), (.27, .492), (.304, .5)], [(.304, .486), (.2, .462), (.12, .454), (0, .462)], 40, TE, GRP, (2.53, 2.63, .304))
    shell = lambda y: .468 + .032 * ((y - .12) / .184) ** 2
    for i, (deg, y1, r) in enumerate(((-90, .07, .011), (-62, .12, .009), (14, .09, .01)), 1):
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        at = lambda y, w: (2.1 + (shell(y) + .003) * c, y, (shell(y) + .003) * s, w)
        f.path(f"ring-dirt-run-{i}", RG, [at(.295, r), at(y1 + .08, r * .8), at(y1, .004)], OR, GRP, (2.54, 2.64, .305))
    for tag, z0 in (("r", -.09), ("l", .05)):
        block(f, f"bridge-{tag}", RG, 1.622, 2.578, .272, .292, z0, z0 + .04, OR, GALV, z=(2 - z0, 2.578, .292))
    f.stack("motor", RG, [(.1, 2.1, .074, .074, 2), (.118, 2.1, .09, .09, 2), (.25, 2.1, .09, .09, 2), (.272, 2.1, .068, .068, 2)], BB, PAINT, (2.09, 2.19, .28))
    block(f, "terminal-box", RG, 2.06, 2.14, .16, .23, .085, .14, MU, PAINT, cut=.01)
    f.stack("fan-hub", FAN, [(.045, 2.1, .055, .055, 2), (.06, 2.1, .07, .07, 2), (.1, 2.1, .07, .07, 2)], OR, ALU, (2.07, 2.17, .1))
    paddle = blob([(.06, -.028), (.2, -.068), (.37, -.074), (.44, -.03), (.432, .04), (.31, .07), (.16, .05), (.06, .028)], n=4)
    for i, deg in enumerate((25, 115, 205, 295), 1):
        blade(f, f"fan-blade-{i}", .066, paddle, .006, 15, deg, MU, .07 + i / 1000)
    for i, r in enumerate((.13, .25, .37, .495), 1):
        ring(f, f"guard-ring-{i}", RG, 2.1, [(.302, r + .005), (.312, r + .005)], [(.312, r - .005), (.302, r - .005)], 32, BB, GALV, (2.52, 2.62, .312))
    f.path("guard-rod-x", RG, [(1.6, .316, 0, .004), (2.6, .316, 0, .004)], BB, GALV, (2.0, 2.6, .32), slender=True)
    f.path("guard-rod-z", RG, [(2.1, .316, -.5, .004), (2.1, .316, .5, .004)], BB, GALV, (2.5, 2.1, .32), slender=True)
    drawn = decisions(
        ("A square teal hood leaning in under a cream lid with a round hole, a band of mustard louvres between dark pegs over an orange basin, and the flared teal ring with its dark hoops lying beside it: the used tower is told by the ring taken off, the empty dark studs, the cream lime crusts and the capped orange stub.", "Eine quadratische petrolfarbene Haube, die sich unter einem cremefarbenen Deckel mit rundem Loch nach innen neigt, ein Band senfgelber Lamellen zwischen dunklen Pflöcken über einer orangefarbenen Wanne und daneben der ausgestellte petrolfarbene Ring mit seinen dunklen Reifen: den gebrauchten Turm erzählen der abgenommene Ring, die leeren dunklen Stehbolzen, die cremefarbenen Kalkkrusten und der orangefarben verschlossene Stutzen."),
        ("Envelope 2.63 x 1.40 x 2.21 m. The hood leans in by 15 mm to the deck, the pegs grow from 84 mm at the basin to 125 mm under the hood, walls are 20 mm, the ring has a waist of 936 mm under a mouth of 1000 mm.", "Hüllmass 2,63 x 1,40 x 2,21 m. Die Haube neigt sich bis zum Deck um 15 mm nach innen, die Pflöcke wachsen von 84 mm an der Wanne auf 125 mm unter der Haube, die Wände sind 20 mm stark, der Ring hat eine Taille von 936 mm unter einer Mündung von 1000 mm."),
        ("The 8 mm laminate is drawn as walls of 20 mm; header and stub are one teal pipe; lime, chalk and dirt are cream and orange strokes that thin out downwards, three of each kind; the lime on the eliminator is one cream patch; the moss is one teal lobe.", "Das 8-mm-Laminat ist als 20 mm starke Wand gezeichnet; Sprührohr und Stutzen sind ein petrolfarbenes Rohr; Kalk, Kreide und Schmutz sind nach unten dünner werdende cremefarbene und orangefarbene Striche, je drei; der Kalk auf dem Tropfenabscheider ist ein cremefarbener Fleck; das Moos ist ein petrolfarbener Lappen."),
        ("Supports of fill and eliminator, panel joints, ring ribs, hatch hinges, the flanges of the skid tubes and the plume outlet.", "Auflager von Füllkörper und Tropfenabscheider, Plattenfugen, Ringrippen, Klappenscharniere, die Flansche der Kufenrohre und der Schwadenaustritt."))
    modelled = decisions(
        ("The same parts as solids in four spot colours and dark: basin, hood and ring are hollow, the louvre band and the deck hole are open, the fan paddles turn on their own bone inside the ring.", "Dieselben Teile als Körper in vier Schmuckfarben und Dunkel: Wanne, Haube und Ring sind hohl, Lamellenband und Decköffnung sind offen, die Lüfterpaddel drehen am eigenen Knochen im Ring."),
        ("Slats are boards of 160 x 18 mm at 45 degrees, the deck is 20 mm, the collar 70 x 34 mm, the paddles 12 mm thick and pitched by 15 degrees.", "Die Lamellen sind Bretter von 160 x 18 mm unter 45 Grad, das Deck ist 20 mm stark, der Kragen 70 x 34 mm, die Paddel sind 12 mm stark und um 15 Grad angestellt."),
        ("Hood and basin are four separate walls each with a dark floor in the basin; traces of use are thin solids 3 to 10 mm proud of their face.", "Haube und Wanne bestehen je aus vier einzelnen Wänden, die Wanne mit dunklem Boden; die Gebrauchsspuren sind dünne Körper, 3 bis 10 mm vor ihrer Fläche."),
        ("Everything the drawing of this scale omits; running water and plume have no body.", "Alles, was die Zeichnung dieses Massstabs weglässt; laufendes Wasser und Schwaden haben keinen Körper."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    face = lambda y: -.65 + .018 * (y - 1.08) / 1.04
    block(f, "bearer-rear-timber", "bearer-rear", .15, .25, 0, .1, -.7, .7, OR, WOOD, cut=.02)
    block(f, "bearer-front-timber", "bearer-front", 1.05, 1.15, 0, .1, -.7, .7, MU, WOOD, cut=.02)
    f.slab("skid-r", TW, [(.05, .1), (1.25, .1), (1.3, .22), (0, .22)], -.65, -.59, BB, GALV, order(-.65, 1.3, .22))
    f.slab("skid-l", TW, [(.05, .1), (1.25, .1), (1.3, .22), (0, .22)], .59, .65, BB, GALV, order(.59, 1.3, .22))
    block(f, "cross-rear", TW, 0, .06, .1, .22, -.59, .59, TE, GALV)
    block(f, "cross-front", TW, 1.24, 1.3, .1, .22, -.59, .59, TE, GALV)
    block(f, "basin-floor", TW, .03, 1.27, .22, .25, -.62, .62, BB, GRP)
    block(f, "basin-wall-r", TW, 0, 1.3, .22, .6, -.65, -.62, OR, GRP)
    block(f, "basin-wall-l", TW, 0, 1.3, .22, .6, .62, .65, OR, GRP)
    block(f, "basin-wall-rear", TW, 0, .03, .22, .6, -.62, .62, OR, GRP)
    block(f, "basin-wall-front", TW, 1.27, 1.3, .22, .6, -.62, .62, OR, GRP)
    for tag, ahead, s in CORNERS:
        x = lambda h: 1.3 - h if ahead else h
        tilt(f, f"post-{tag}", TW, [(.6, x(.045), s * .605, .045, .045, 6), (1.08, x(.0625), s * .5875, .0625, .0625, 6)], BB, GRP, order(-.65 if s < 0 else .525, 1.3 if ahead else .125, 1.08))
    for name in FACES:
        a0, a1 = (.11, 1.19) if name in ("right", "left") else (-.54, .54)
        for i, y in enumerate((.67, .787, .904, 1.016), 1):
            slat(f, f"louvres-{name}-{i}", name, a0, a1, y, .075, .015, 45, MU)
        for i, top in ((1, .735), (3, .97)):
            if name == "right":
                line = [(.15, top, -.658, .015), (1.15, top, -.658, .015)]
            elif name == "left":
                line = [(.15, top, .658, .015), (1.15, top, .658, .015)]
            elif name == "front":
                line = [(1.308, top, -.5, .015), (1.308, top, .5, .015)]
            else:
                line = [(.015, top, -.5, .015), (.015, top, .5, .015)]
            near = {"right": -.68, "left": .64, "front": -.5, "rear": -.5}[name]
            f.path(f"lime-crust-{name}-{i}", LV, line, CR, GRP, order(near, 1.33 if name == "front" else 1.19 if name != "rear" else .0, top + .02), role="detail", slender=True)
    block(f, "fill", TW, .04, 1.26, 1.13, 1.73, -.61, .61, MU, FILL)
    f.path("spray-header", TW, [(.04, 1.84, 0, .03), (1.365, 1.84, 0, .03)], TE, PVC, order(-.03, 1.365, 1.87))
    f.run("spray-cap", TW, [(1.365, 1.84, .05, .05, 2), (1.395, 1.84, .05, .05, 2)], OR, PVC, order(-.05, 1.395, 1.89))
    block(f, "eliminator", TW, .04, 1.26, 1.94, 2.06, -.61, .61, BB, PVC)
    f.board("eliminator-lime", TW, [(.72, .04), (.9, .02), (.98, .14), (.88, .27), (.72, .22)], 1.96, 1.99, CR, PVC, order(.02, .98, 2.09), role="detail")
    tilt(f, "casing-r", TW, [(1.08, .65, -.635, .65, .015, 14), (2.12, .65, -.617, .632, .015, 14)], TE, GRP, order(-.65, 1.3, 2.12))
    tilt(f, "casing-l", TW, [(1.08, .65, .635, .65, .015, 14), (2.12, .65, .617, .632, .015, 14)], TE, GRP, order(.62, 1.3, 2.12))
    tilt(f, "casing-rear", TW, [(1.08, .015, 0, .015, .62, 14), (2.12, .033, 0, .015, .602, 14)], TE, GRP, order(-.62, .03, 2.12))
    tilt(f, "casing-front", TW, [(1.08, 1.285, 0, .015, .62, 14), (2.12, 1.267, 0, .015, .602, 14)], TE, GRP, order(-.62, 1.3, 2.12))
    f.slab("hatch", TW, [(.4, 1.37), (.9, 1.37), (.87, 1.77), (.43, 1.77)], -.67, -.64, CR, GRP, order(-.67, .9, 1.77), role="detail")
    for i, (x, y1) in enumerate(((.2, 1.92), (1.08, 1.84)), 1):
        f.path(f"chalk-streak-{i}", TW, [(x, 2.11, face(2.11) - .004, .016), (x, y1, face(y1) - .004, .008)], CR, GRP, order(-.67, 1.29, 2.11), role="detail")
    f.slab("water-line-r", TW, [(.05, .44), (1.25, .44), (1.25, .475), (.9, .492), (.5, .478), (.05, .49)], -.67, -.65, CR, GRP, order(-.67, 1.25, .5), role="detail")
    f.slab("water-line-front", TW, [(1.3, .44), (1.32, .44), (1.32, .48), (1.3, .48)], -.6, .6, CR, GRP, order(-.6, 1.32, .48), role="detail")
    for i, (x, y1) in enumerate(((.36, .29), (.98, .33)), 1):
        f.path(f"lime-run-{i}", TW, [(x, .445, -.66, .016), (x, y1, -.658, .008)], CR, GRP, order(-.68, 1.26, .45), role="detail")
    deck(f, "r", -1, .46, 12, 2.12, 2.15, .04)
    deck(f, "l", 1, .46, 12, 2.12, 2.15, .04)
    f.board("deck-moss", TW, [(.03, -.62), (.24, -.62), (.26, -.5), (.12, -.38), (.03, -.4)], 2.05, 2.08, TE, GRP, order(-.62, .26, 2.18))
    ring(f, "collar", TW, .65, [(2.15, .53), (2.184, .53)], [(2.184, .455), (2.15, .455)], 24, MU, GRP, order(-.53, 1.18, 2.184))
    for i in range(4):
        a = math.radians(45 + 90 * i)
        x, z = .65 + .492 * math.cos(a), .492 * math.sin(a)
        f.path(f"collar-stud-{i + 1}", TW, [(x, 2.18, z, .016), (x, 2.21, z, .015)], BB, GALV, order(z - .016, x + .016, 2.21), role="detail")
    for tag, x0, s in (("rr", .02, -1), ("rl", .02, 1), ("fr", 1.19, -1), ("fl", 1.19, 1)):
        f.slab(f"lug-{tag}", TW, [(x0, 2.15), (x0 + .09, 2.15), (x0 + .07, 2.21), (x0 + .02, 2.21)], min(s * .585, s * .615), max(s * .585, s * .615), BB, GALV, order(-.615 if s < 0 else .585, x0 + .09, 2.21))
    f.run("outlet-stub", TW, [(1.3, .32, .045, .045, 2), (1.386, .32, .045, .045, 2)], TE, PVC, order(.255, 1.386, .365), zc=.3)
    f.run("outlet-blank", TW, [(1.386, .32, .1, .1, 2), (1.416, .32, .1, .1, 2)], MU, GALV, order(.2, 1.416, .42), zc=.3)
    f.run("overflow-stub", TW, [(1.3, .54, .03, .03, 2), (1.36, .54, .03, .03, 2)], TE, PVC, order(-.38, 1.36, .57), zc=-.35)
    ring(f, "ring-shell", RG, 2.1, [(0, .53), (.03, .53), (.03, .485), (.12, .468), (.24, .484), (.304, .5)], [(.304, .47), (.12, .438), (0, .455)], 28, TE, GRP, (2.53, 2.63, .304))
    for i, (deg, y1) in enumerate(((-90, .08), (-58, .13)), 1):
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        f.path(f"ring-dirt-run-{i}", RG, [(2.1 + .502 * c, .29, .502 * s, .015), (2.1 + .478 * c, y1, .478 * s, .008)], OR, GRP, (2.54, 2.64, .305))
    for tag, z0 in (("r", -.1), ("l", .06)):
        block(f, f"bridge-{tag}", RG, 1.64, 2.56, .26, .29, z0, z0 + .04, OR, GALV, z=(2 - z0, 2.56, .29))
    f.stack("motor", RG, [(.1, 2.1, .08, .08, 2), (.13, 2.1, .09, .09, 2), (.26, 2.1, .09, .09, 2)], BB, PAINT, (2.09, 2.19, .27))
    f.stack("fan-hub", FAN, [(.045, 2.1, .07, .07, 2), (.1, 2.1, .07, .07, 2)], OR, ALU, (2.07, 2.17, .1))
    paddle = [(.06, -.03), (.22, -.075), (.4, -.07), (.44, 0), (.4, .07), (.22, .06), (.06, .03)]
    for i, deg in enumerate((25, 115, 205, 295), 1):
        blade(f, f"fan-blade-{i}", .07, paddle, .015, 12, deg, MU, .07 + i / 1000)
    for i, r in enumerate((.2, .35, .485), 1):
        ring(f, f"guard-ring-{i}", RG, 2.1, [(.29, r + .015), (.32, r + .015)], [(.32, r - .015), (.29, r - .015)], 24, BB, GALV, (2.52, 2.62, .32))
    drawn = decisions(
        ("Teal hood under a cream lid with a round hole, mustard louvres between dark pegs, orange basin, and beside it the teal ring with three dark hoops: the ring taken off, four empty studs, the cream water line and the orange cap still tell the used tower.", "Petrolfarbene Haube unter cremefarbenem Deckel mit rundem Loch, senfgelbe Lamellen zwischen dunklen Pflöcken, orangefarbene Wanne und daneben der petrolfarbene Ring mit drei dunklen Reifen: der abgenommene Ring, vier leere Stehbolzen, die cremefarbene Wasserlinie und die orangefarbene Kappe erzählen weiterhin den gebrauchten Turm."),
        ("Envelope 2.63 x 1.40 x 2.21 m. Walls and deck are 30 mm, the hood leans in by 18 mm, the pegs grow from 90 to 125 mm, slats are 150 x 30 mm, lugs 30 mm thick.", "Hüllmass 2,63 x 1,40 x 2,21 m. Wände und Deck sind 30 mm stark, die Haube neigt sich um 18 mm nach innen, die Pflöcke wachsen von 90 auf 125 mm, die Lamellen messen 150 x 30 mm, die Ösen sind 30 mm stark."),
        ("Eight studs are counted down to four of 30 mm, sixteen lime crusts to eight bars of 30 mm, three lime runs, chalk streaks and dirt runs to two each of 32 mm, four guard hoops to three of 30 mm; header and stub are one pipe; hatch, lugs, blank, cap and paddles are thickened to 30 mm.", "Acht Stehbolzen sind auf vier von 30 mm heruntergezählt, sechzehn Kalkkrusten auf acht Stäbe von 30 mm, je drei Kalkläufer, Kreidestreifen und Schmutzläufer auf je zwei von 32 mm, vier Gitterreifen auf drei von 30 mm; Sprührohr und Stutzen sind ein Rohr; Klappe, Ösen, Blindflansch, Kappe und Paddel sind auf 30 mm verstärkt."),
        ("Spray laterals, make-up stub, terminal box, hatch latches, guard rods, the lime run under the overflow, supports, panel joints and ring ribs.", "Sprühäste, Nachspeisestutzen, Klemmenkasten, Klappenverschlüsse, Gitterstäbe, der Kalkläufer unter dem Überlauf, Auflager, Plattenfugen und Ringrippen."))
    modelled = decisions(
        ("The same parts as solids: hollow basin with a dark floor, hollow hood, open louvre band, open deck hole over the dark eliminator, hollow ring with the paddles on the fan bone.", "Dieselben Teile als Körper: hohle Wanne mit dunklem Boden, hohle Haube, offenes Lamellenband, offene Decköffnung über dem dunklen Tropfenabscheider, hohler Ring mit den Paddeln am Lüfterknochen."),
        ("Collar 75 x 34 mm, ring wall 30 mm with a waist of 936 mm, paddles 30 mm thick pitched by 12 degrees, bridge bars 40 x 30 mm.", "Kragen 75 x 34 mm, Ringwand 30 mm mit einer Taille von 936 mm, Paddel 30 mm stark und um 12 Grad angestellt, Brückenstäbe 40 x 30 mm."),
        ("Slats are straight boards without the rounded edge; the motor is one dark drum; the lime patch is a plate of 30 mm on the eliminator.", "Die Lamellen sind gerade Bretter ohne gerundete Kante; der Motor ist eine dunkle Trommel; der Kalkfleck ist eine 30-mm-Platte auf dem Tropfenabscheider."),
        ("Everything the drawing of this scale omits; running water and plume have no body.", "Alles, was die Zeichnung dieses Massstabs weglässt; laufendes Wasser und Schwaden haben keinen Körper."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    block(f, "bearer-rear-timber", "bearer-rear", .15, .25, 0, .1, -.7, .7, OR, WOOD)
    block(f, "bearer-front-timber", "bearer-front", 1.05, 1.15, 0, .1, -.7, .7, MU, WOOD)
    block(f, "skid-r", TW, 0, 1.3, .1, .22, -.65, -.59, BB, GALV)
    block(f, "skid-l", TW, 0, 1.3, .1, .22, .59, .65, BB, GALV)
    block(f, "basin-floor", TW, .05, 1.25, .22, .27, -.6, .6, BB, GRP)
    block(f, "basin-wall-r", TW, 0, 1.3, .22, .6, -.65, -.6, OR, GRP)
    block(f, "basin-wall-l", TW, 0, 1.3, .22, .6, .6, .65, OR, GRP)
    block(f, "basin-wall-rear", TW, 0, .05, .22, .6, -.6, .6, OR, GRP)
    block(f, "basin-wall-front", TW, 1.25, 1.3, .22, .6, -.6, .6, OR, GRP)
    for tag, ahead, s in CORNERS:
        x = lambda h: 1.3 - h if ahead else h
        tilt(f, f"post-{tag}", TW, [(.6, x(.05), s * .6, .05, .05, 5), (1.08, x(.0625), s * .5875, .0625, .0625, 5)], BB, GRP, order(-.65 if s < 0 else .525, 1.3 if ahead else .125, 1.08))
    for name in FACES:
        a0, a1 = (.11, 1.19) if name in ("right", "left") else (-.54, .54)
        slat(f, f"louvres-{name}-1", name, a0, a1, .72, .09, .025, 50, MU, 8)
        slat(f, f"louvres-{name}-2", name, a0, a1, .96, .09, .025, 50, MU, 8)
    block(f, "fill", TW, .06, 1.24, 1.13, 1.73, -.59, .59, MU, FILL)
    block(f, "eliminator", TW, .06, 1.24, 1.94, 2.06, -.59, .59, BB, PVC)
    tilt(f, "casing-r", TW, [(1.08, .65, -.625, .65, .025, 14), (2.1, .65, -.605, .63, .025, 14)], TE, GRP, order(-.65, 1.3, 2.1))
    tilt(f, "casing-l", TW, [(1.08, .65, .625, .65, .025, 14), (2.1, .65, .605, .63, .025, 14)], TE, GRP, order(.6, 1.3, 2.1))
    tilt(f, "casing-rear", TW, [(1.08, .025, 0, .025, .6, 14), (2.1, .045, 0, .025, .58, 14)], TE, GRP, order(-.6, .05, 2.1))
    tilt(f, "casing-front", TW, [(1.08, 1.275, 0, .025, .6, 14), (2.1, 1.255, 0, .025, .58, 14)], TE, GRP, order(-.6, 1.3, 2.1))
    f.slab("hatch", TW, [(.38, 1.35), (.92, 1.35), (.88, 1.79), (.42, 1.79)], -.69, -.635, CR, GRP, order(-.69, .92, 1.79), role="detail")
    block(f, "water-line-r", TW, .06, 1.24, .43, .49, -.69, -.65, CR, GRP, role="detail")
    deck(f, "r", -1, .46, 8, 2.1, 2.15, .05)
    deck(f, "l", 1, .46, 8, 2.1, 2.15, .05)
    ring(f, "collar", TW, .65, [(2.13, .53), (2.184, .53)], [(2.184, .46), (2.13, .46)], 16, MU, GRP, order(-.53, 1.18, 2.184))
    f.run("spray-cap", TW, [(1.3, 1.84, .05, .05, 2), (1.395, 1.84, .05, .05, 2)], OR, PVC, order(-.05, 1.395, 1.89))
    f.run("outlet-stub", TW, [(1.3, .32, .05, .05, 2), (1.366, .32, .05, .05, 2)], TE, PVC, order(.25, 1.366, .37), zc=.3)
    f.run("outlet-blank", TW, [(1.366, .32, .1, .1, 2), (1.416, .32, .1, .1, 2)], MU, GALV, order(.2, 1.416, .42), zc=.3)
    ring(f, "ring-shell", RG, 2.1, [(0, .53), (.05, .53), (.05, .49), (.14, .47), (.304, .5)], [(.304, .45), (.14, .42), (0, .44)], 16, TE, GRP, (2.53, 2.63, .304))
    block(f, "bridge", RG, 1.66, 2.54, .22, .27, -.07, .07, OR, GALV, z=(2.07, 2.54, .27))
    f.stack("motor", RG, [(.1, 2.1, .09, .09, 2), (.22, 2.1, .09, .09, 2)], BB, PAINT, (2.09, 2.19, .22))
    cross(f, "fan-blades", .045, .095, .43, .09, .07, MU, .095)
    ring(f, "guard-ring-1", RG, 2.1, [(.27, .275), (.32, .275)], [(.32, .225), (.27, .225)], 14, BB, GALV, (2.52, 2.62, .32))
    ring(f, "guard-ring-2", RG, 2.1, [(.27, .5), (.32, .5)], [(.32, .45), (.27, .45)], 16, BB, GALV, (2.52, 2.62, .32))
    drawn = decisions(
        ("Three stripes and a ring: orange basin, two mustard slats between dark pegs, teal hood under a cream lid with a round hole, and beside it the teal ring with a dark rim; the orange cap, the mustard blank and the cream water line remain of the used state.", "Drei Streifen und ein Ring: orangefarbene Wanne, zwei senfgelbe Lamellen zwischen dunklen Pflöcken, petrolfarbene Haube unter cremefarbenem Deckel mit rundem Loch und daneben der petrolfarbene Ring mit dunklem Rand; vom Gebrauchszustand bleiben die orangefarbene Kappe, der senfgelbe Blindflansch und die cremefarbene Wasserlinie."),
        ("Envelope 2.63 x 1.40 x 2.18 m. Walls, deck and basin floor are 50 mm, the hood leans in by 20 mm, pegs grow from 100 to 125 mm, the collar is 70 x 54 mm.", "Hüllmass 2,63 x 1,40 x 2,18 m. Wände, Deck und Wannenboden sind 50 mm stark, die Haube neigt sich um 20 mm nach innen, die Pflöcke wachsen von 100 auf 125 mm, der Kragen misst 70 x 54 mm."),
        ("Four slats per face are two boards of 180 x 50 mm at 50 degrees; hub and four paddles are one mustard cross of 50 mm on the fan bone; two bridge bars are one of 140 x 50 mm; the guard is two hoops of 50 mm; stub and cap are one orange plug; the water line is one cream bar of 60 mm on the near face; the hatch is thickened to 55 mm.", "Vier Lamellen je Seite sind zwei Bretter von 180 x 50 mm unter 50 Grad; Nabe und vier Paddel sind ein senfgelbes Kreuz von 50 mm am Lüfterknochen; zwei Brückenstäbe sind einer von 140 x 50 mm; das Gitter besteht aus zwei Reifen von 50 mm; Stutzen und Kappe sind ein orangefarbener Stopfen; die Wasserlinie ist ein cremefarbener Balken von 60 mm auf der nahen Seite; die Klappe ist auf 55 mm verstärkt."),
        ("Lugs, studs, cross members, spray header, overflow, lime crusts and runs, chalk, dirt, moss and the lime patch.", "Ösen, Stehbolzen, Querträger, Sprührohr, Überlauf, Kalkkrusten und -läufer, Kreide, Schmutz, Moos und der Kalkfleck."))
    modelled = decisions(
        ("The same stripes as solids: the basin is a tub with a dark floor, the hood four walls, the lid has its hole over the dark eliminator, the louvre band stays open between the pegs, the ring is hollow with the cross turning inside.", "Dieselben Streifen als Körper: die Wanne ist ein Trog mit dunklem Boden, die Haube vier Wände, der Deckel hat sein Loch über dem dunklen Tropfenabscheider, das Lamellenband bleibt zwischen den Pflöcken offen, der Ring ist hohl, darin dreht das Kreuz."),
        ("Ring wall 50 mm with a waist of 940 mm, motor drum of 180 mm, cross of 860 mm with arms of 180 mm.", "Ringwand 50 mm mit einer Taille von 940 mm, Motortrommel von 180 mm, Kreuz von 860 mm mit 180 mm breiten Armen."),
        ("The skids are plain bars without the splayed ends; fill and eliminator are plain blocks inside.", "Die Kufen sind schlichte Balken ohne ausgestellte Enden; Füllkörper und Tropfenabscheider sind schlichte Blöcke im Inneren."),
        ("Everything the drawing of this scale omits; running water and plume have no body.", "Alles, was die Zeichnung dieses Massstabs weglässt; laufendes Wasser und Schwaden haben keinen Körper."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    block(f, "bearer-rear-timber", "bearer-rear", .15, .25, 0, .1, -.7, .7, OR, WOOD)
    block(f, "bearer-front-timber", "bearer-front", 1.05, 1.15, 0, .1, -.7, .7, MU, WOOD)
    block(f, "skid-r", TW, 0, 1.3, .1, .22, -.65, -.55, BB, GALV)
    block(f, "skid-l", TW, 0, 1.3, .1, .22, .55, .65, BB, GALV)
    block(f, "basin", TW, 0, 1.3, .22, .6, -.65, .65, OR, GRP)
    for tag, ahead, s in CORNERS:
        block(f, f"post-{tag}", TW, 1.17 if ahead else 0, 1.3 if ahead else .13, .6, 1.08, min(s * .52, s * .65), max(s * .52, s * .65), BB, GRP)
    slat(f, "louvres-right", "right", .13, 1.17, .84, .11, .05, 40, MU, 6)
    slat(f, "louvres-left", "left", .13, 1.17, .84, .11, .05, 40, MU, 6)
    slat(f, "louvres-front", "front", -.52, .52, .84, .11, .05, 40, MU, 6)
    slat(f, "louvres-rear", "rear", -.52, .52, .84, .11, .05, 40, MU, 6)
    f.stack("casing", TW, [(1.08, .65, .65, .65, 14), (2.05, .65, .625, .625, 14)], TE, GRP, order(-.65, 1.3, 2.05))
    f.stack("eliminator", TW, [(1.95, .65, .45, .45, 2), (2.07, .65, .45, .45, 2)], BB, PVC, order(-.45, 1.1, 2.07))
    deck(f, "r", -1, .45, 5, 2.05, 2.15, .08)
    deck(f, "l", 1, .45, 5, 2.05, 2.15, .08)
    ring(f, "collar", TW, .65, [(2.084, .53), (2.184, .53)], [(2.184, .43), (2.084, .43)], 10, MU, GRP, order(-.53, 1.18, 2.184))
    f.run("spray-cap", TW, [(1.3, 1.84, .05, .05, 2), (1.395, 1.84, .05, .05, 2)], OR, PVC, order(-.05, 1.395, 1.89))
    block(f, "outlet-block", TW, 1.3, 1.416, .22, .42, .2, .4, MU, GALV)
    ring(f, "ring-shell", RG, 2.1, [(0, .53), (.11, .5), (.22, .53)], [(.22, .43), (.11, .4), (0, .43)], 10, TE, GRP, (2.53, 2.63, .22))
    ring(f, "guard-rim", RG, 2.1, [(.22, .53), (.32, .53)], [(.32, .43), (.22, .43)], 10, BB, GALV, (2.54, 2.64, .32))
    block(f, "bridge", RG, 1.68, 2.52, .12, .22, -.1, .1, OR, GALV, z=(2.1, 2.52, .22))
    cross(f, "fan-blades", .02, .12, .41, .1, .08, MU, .12)
    drawn = decisions(
        ("A teal block under a cream lid with a dark round eye in a mustard collar, one mustard slat between dark pegs over the orange basin, and the teal ring with its dark rim beside it.", "Ein petrolfarbener Block unter cremefarbenem Deckel mit dunklem rundem Auge in senfgelbem Kragen, eine senfgelbe Lamelle zwischen dunklen Pflöcken über der orangefarbenen Wanne und daneben der petrolfarbene Ring mit dunklem Rand."),
        ("Envelope 2.63 x 1.40 x 2.18 m. Deck and collar are 100 mm, pegs 130 mm, skids 100 mm wide, the ring wall is 100 mm with a rim of 100 mm.", "Hüllmass 2,63 x 1,40 x 2,18 m. Deck und Kragen sind 100 mm stark, die Pflöcke 130 mm, die Kufen 100 mm breit, die Ringwand ist 100 mm stark mit einem Rand von 100 mm."),
        ("The louvres of a face are one board of 220 x 100 mm at 40 degrees with daylight above and below; the eliminator is a dark disc of 900 mm in the well; stub and cap are one orange plug of 100 mm; outlet and blank are one mustard block of 200 mm; the guard is the dark rim; the fan is one mustard cross of 100 mm; the bridge is one bar of 200 x 100 mm.", "Die Lamellen einer Seite sind ein Brett von 220 x 100 mm unter 40 Grad mit Tageslicht darüber und darunter; der Tropfenabscheider ist eine dunkle Scheibe von 900 mm im Schacht; Stutzen und Kappe sind ein orangefarbener Stopfen von 100 mm; Auslauf und Blindflansch sind ein senfgelber Block von 200 mm; das Gitter ist der dunkle Rand; der Lüfter ist ein senfgelbes Kreuz von 100 mm; die Brücke ist ein Stab von 200 x 100 mm."),
        ("Hatch, lugs, studs, motor, fill, header, overflow and every trace of lime, chalk, dirt and moss.", "Klappe, Ösen, Stehbolzen, Motor, Füllkörper, Sprührohr, Überlauf und jede Spur von Kalk, Kreide, Schmutz und Moos."))
    modelled = decisions(
        ("The same few masses as solids in four spot colours and dark; the louvre band stays open between the pegs and the ring is an open hoop.", "Dieselben wenigen Massen als Körper in vier Schmuckfarben und Dunkel; das Lamellenband bleibt zwischen den Pflöcken offen und der Ring ist ein offener Reif."),
        ("The hood narrows by 25 mm to the deck; the dark eye lies 80 mm below the lid; the ring has a waist of 1000 mm.", "Die Haube verjüngt sich zum Deck um 25 mm; das dunkle Auge liegt 80 mm unter dem Deckel; der Ring hat eine Taille von 1000 mm."),
        ("Basin and hood are closed blocks; only the deck hole is recessed down to the dark disc.", "Wanne und Haube sind geschlossene Blöcke; nur die Decköffnung ist bis zur dunklen Scheibe vertieft."),
        ("Everything the drawing of this scale omits; running water and plume have no body.", "Alles, was die Zeichnung dieses Massstabs weglässt; laufendes Wasser und Schwaden haben keinen Körper."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
