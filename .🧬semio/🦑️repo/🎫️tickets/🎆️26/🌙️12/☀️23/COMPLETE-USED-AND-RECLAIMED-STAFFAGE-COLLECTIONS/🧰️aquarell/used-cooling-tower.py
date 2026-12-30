"""🗼 Used open cooling tower in aquarell at 1:50, 1:100, 1:200 and 1:500: an upright box of bare paper with a pale neutral shadow half and a cool blue touch low on the right, a dark open band of louvres crusted with bare-paper lime between corner posts, a round hole in the deck with a blue collar, an ochre hatch, and beside it on the ground the flared fan ring with blue blades under pencil hoops."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, spline, stroke, slab, lathe, cut, turn
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🧱️components/used-cooling-tower"
GRP, FILL, PVC, GS, PS, AL, WD = "grp-weathered", "pvc-fill-scaled", "pvc-grey", "galvanised-steel", "painted-steel", "aluminium", "spruce-weathered"
INK = {"grp": (GRP, "paper", .95), "grpS": (GRP, "neutral-tint-pale", .84), "grp2": (GRP, "shadow-blue", .8), "grp3": (GRP, "neutral-tint", .55), "lime": (GRP, "paper", .95), "yellow": (GRP, "yellow-ochre-pale", .88), "yellow2": (GRP, "yellow-ochre", .68),
       "moss": (GRP, "sap-green", .68), "dirt": (GRP, "neutral-tint", .6), "dark": (FILL, "neutral-tint", .58), "core": (FILL, "sepia", .5), "pvc": (PVC, "neutral-tint", .6), "scale": (PVC, "paper", .95),
       "zinc": (GS, "ultramarine-pale", .8), "zinc2": (GS, "neutral-tint", .55), "rust": (GS, "burnt-sienna", .66), "white": (GS, "paper", .95), "motor": (PS, "neutral-tint", .55), "motor2": (PS, "sepia", .5),
       "blade": (AL, "shadow-blue", .78), "hub": (AL, "neutral-tint-pale", .85), "wood": (WD, "neutral-tint-pale", .84), "wood2": (WD, "burnt-sienna-pale", .86), "wood3": (WD, "neutral-tint", .55)}
NOTES = text("Used open cooling tower stored on two bearers with its fan ring set down beside it, painted wet: the chalked GRP stays bare paper with a pale neutral wash over the shadow half and a cool blue touch low in it, the louvre band stays a dark open breath with pale slats and bare paper for the limescale, the collar round the open deck hole is blue, the hatch has yellowed to ochre,"
             " the steel is pale ultramarine zinc with a neutral shade, the bearers are greyed wood with a warm remnant. The ochre of the hatch and the blue of the blades are the painter's choice.",
             "Gebrauchter offener Kühlturm, auf zwei Kanthölzern gelagert, der Lüfterring daneben abgestellt, nass gemalt: das gekreidete GFK bleibt blankes Papier mit heller neutraler Lavierung über der Schattenhälfte und kühlem blauem Tupfer unten darin,"
             " das Lamellenband bleibt ein dunkler offener Hauch mit hellen Lamellen und blankem Papier für den Kalk, der Kragen um die offene Decköffnung ist blau, die Luke ist zu Ocker vergilbt,"
             " der Stahl ist helles Ultramarin für Zink mit neutralem Schatten, die Kanthölzer sind vergrautes Holz mit warmem Rest. Den Ocker der Luke und das Blau der Schaufeln hat der Maler gewählt.")
SEEN = {"E": E_, "F": F_, "P": P_}
SWEEP = {"E": "w", "F": "u", "P": "v"}
AXES = {"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, count = [], len(points)
    for i in range(count):
        a, b, c, d = (points[(i + k) % count] for k in (-1, 0, 1, 2))
        out.append(b[:2])
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def origin(p, bone):
    return p.s.bones[bone]["frame"]["o"]


def model(p, id, bone, ink, axis, outline, lo, hi, role="body", holes=()):
    """✂️ A body cut from a hand-drawn outline in the frame of its bone."""
    material, swatch, tone = INK[ink]
    swap = (lambda q: q) if axis == "w" else (lambda q: (q[1], q[0]))
    taken = {solid["id"] for solid in p.solids}
    if id in taken: id = next(f"{id}-{i}" for i in range(2, 99) if f"{id}-{i}" not in taken)
    p.add(cut(id, bone, material, swatch, [swap(q) for q in smooth(outline)], {"w": "xy", "v": "zx", "u": "yz"}[axis], lo, hi, role=role, tone=tone, holes=[[[round(c, 5) for c in swap(q)] for q in smooth(hole)] for hole in holes] or None))


def sweep(p, zs, id, bone, ink, axis, outline, lo, hi, role="body", holes=(), solid=True, under=0):
    """🖌️ One wash in the frame of its bone, swept from lo to hi; `zs` names the paint order of every view that shows it, `under` lays opaque paper below."""
    material, swatch, tone = INK[ink]
    place = (lambda q: (q[1], q[0], *q[2:])) if axis == "u" else (lambda q: q)
    loops = [[place(q) for q in loop] for loop in (outline, *holes)]
    d = "".join(spline(loop, True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in loops)
    for key, z in zs.items():
        for k in range(under + 1):
            paper = k < under
            p.s._add(SEEN[key], {"id": f"{id}-paper-{k}" if paper else id, "bone": bone, "role": "texture" if paper else role, "z": round(z - (under - k) * .01, 4), "filled": True, "tone": .95 if paper else tone, "swatch": "paper" if paper else swatch,
                                 "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": axis, "z0": n(lo), "z1": n(hi)}})
    if solid: model(p, id, bone, ink, axis, outline, lo, hi, role, holes)


def wash(p, view, id, bone, ink, outline, z, lo, hi, role="body", holes=(), solid=True, under=0):
    """💧 A wash drawn in one view in world metres and swept through its true depth."""
    o, (a, b, c) = origin(p, bone), AXES[view]
    carry = lambda loop: [(q[0] - o[a], q[1] - o[b], *q[2:]) for q in loop]
    sweep(p, {view: z}, id, bone, ink, SWEEP[view], carry(outline), lo - o[c], hi - o[c], role, [carry(hole) for hole in holes], solid, under)


def touch(p, view, id, bone, ink, outline, z, lo, hi, solid=True, under=0):
    """🌘 A second touch without a line."""
    wash(p, view, id, bone, ink, outline, z, lo, hi, role="texture", solid=solid, under=under)


def body(p, view, id, bone, ink, outline, lo, hi, role="body", holes=()):
    """🧊 A body of the model only, cut from an outline drawn in one view in world metres."""
    o, (a, b, c) = origin(p, bone), AXES[view]
    carry = lambda loop: [(q[0] - o[a], q[1] - o[b], *q[2:]) for q in loop]
    model(p, id, bone, ink, SWEEP[view], carry(outline), lo - o[c], hi - o[c], role, [carry(hole) for hole in holes])


def bar(p, id, bone, ink, zs, x, y, z, bow=(0, 0, 0, 0), of="P", role="body", under=0, solid=True):
    """🪵 A member between hand-chosen faces with swayed edges in every view named in `zs`; the body is cut from the view `of`."""
    spans = {"E": (x, y, z), "F": (z, y, x), "P": (x, z, y)}
    for key, order in zs.items():
        a, b, c = spans[key]
        wash(p, key, id, bone, ink, quad(*a, *b, bow), order, *c, role=role, solid=False, under=under)
    if solid:
        a, b, c = spans[of]
        body(p, of, id, bone, ink, quad(*a, *b, bow), *c, role=role)


def line(p, view, id, bone, points, z, depth, radius=None, material=GS):
    """✏️ An open pencil stroke at its true depth; `radius` gives it a graphite wire in the model."""
    o, (a, b, c) = origin(p, bone), AXES[view]
    place = (lambda q: (q[1] - o[b], q[0] - o[a])) if view == "F" else (lambda q: (q[0] - o[a], q[1] - o[b]))
    d = spline([place(q) for q in (*points, *((q[0] + .002, q[1] + .002) for q in points[::-1]))], False, {len(points) - 1, len(points)})
    p.s._add(SEEN[view], {"id": id, "bone": bone, "role": "detail", "z": z, "filled": False, "tone": .35, "swatch": "graphite", "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": SWEEP[view], "z0": n(depth - o[c] - .002), "z1": n(depth - o[c] + .002)}})
    if radius:
        at = {"E": lambda q: (q[0], q[1], depth), "F": lambda q: (depth, q[1], q[0]), "P": lambda q: (q[0], depth, q[1])}[view]
        for k, (q, r) in enumerate(zip(points, points[1:])): p.add(stroke(f"{id}-{k}", bone, material, "graphite", p.local(bone, at(q)), p.local(bone, at(r)), radius, radius, role="detail", tone=.35))


def spun(p, id, bone, ink, profile, at, role="body"):
    """🏺 A turned body about a vertical axis through `at` (x, z): hand-placed (height, radius) in world metres."""
    o, (material, swatch, tone) = origin(p, bone), INK[ink]
    p.add(lathe(id, bone, material, swatch, [[h - o[1], r] for h, r in profile], [0, 1, 0], (at[0] - o[0], 0, at[1] - o[2]), role=role, tone=tone))


def pipe(p, id, bone, ink, x0, x1, radius, y, z, role="body"):
    """🚰 A stub that leaves the front face along x."""
    o, (material, swatch, tone) = origin(p, bone), INK[ink]
    p.add(lathe(id, bone, material, swatch, [[x0 - o[0], radius], [x1 - o[0], radius]], [1, 0, 0], (0, y - o[1], z - o[2]), role=role, tone=tone))


def hoop(p, id, y, radius, r):
    """⭕ One turned wire hoop of the guard over the ring."""
    o = origin(p, "fan-ring")
    p.add(lathe(id, "fan-ring", GS, "graphite", [[y - o[1] - r, radius - r], [y - o[1] + r, radius - r], [y - o[1] + r, radius + r], [y - o[1] - r, radius + r], [y - o[1] - r, radius - r]], [0, 1, 0], (2.1 - o[0], 0, 0), role="detail", tone=.35))


def slat(p, id, face, y, long, deep, thick, inset, ink="grpS"):
    """🪟 One sloping louvre slat of the model on one of the four faces, `y` above the sill of the band."""
    material, swatch, tone = INK[ink]
    c = .65 - inset
    size, at, q = {"right": ((long, thick, deep), (.65, y, -c), turn("u", 45)), "left": ((long, thick, deep), (.65, y, c), turn("u", -45)),
                   "front": ((deep, thick, long), (.65 + c, y, 0), turn("w", 45)), "rear": ((deep, thick, long), (.65 - c, y, 0), turn("w", -45))}[face]
    p.add(slab(id, "louvres", material, swatch, size, at, tone=tone, q=q))


def drip(p, view, id, bone, ink, x, y0, y1, wide, z, depth):
    """💧 One run that hangs from an edge and thins downward."""
    m = (y0 + y1) / 2
    touch(p, view, id, bone, ink, [(x - wide / 2, y0, K), (x + wide / 2, y0, K), (x + wide * .42, m + .012), (x + .003, y1), (x - wide * .36, m - .008)], z, depth - .002, depth, solid=False)


def hide(p, views, names):
    """🙈 Bodies that a view cannot see (inside the shell) leave its drawing."""
    for view in views: p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in names]


def s50(p):
    s = p.s
    s.ground(E_, "ground-ring", "ring-travel", [(1.53, 0.0), (2.1, .012), (2.68, 0.0), (2.78, -.03), (2.2, -.07), (1.6, -.05)])
    s.ground(P_, "ground-ring", "ring-travel", [(1.9, -.5), (2.3, -.53), (2.6, -.3), (2.64, .1), (2.78, -.25), (2.6, -.66), (2.1, -.7)])
    s.ground(E_, "ground", "travel", [(-.2, 0.0), (.6, .014), (1.44, 0.0), (1.52, -.03), (.7, -.075), (-.12, -.05)])
    s.ground(F_, "ground", "travel", [(-.78, 0.0), (0.0, .014), (.76, 0.0), (.9, -.03), (.2, -.08), (-.66, -.05)])
    s.ground(P_, "ground", "travel", [(.3, -.71), (1.0, -.72), (1.32, -.67), (1.33, .2), (1.5, -.3), (1.42, -.86), (.6, -.9)])

    bar(p, "bearer-rear", "bearer-rear", "wood", {"E": 1, "P": 1}, (.15, .25), (0.0, .1), (-.7, .7), (.002, .003, -.003, -.002), of="E")
    bar(p, "bearer-front", "bearer-front", "wood", {"E": 1, "F": 1, "P": 1}, (1.05, 1.15), (0.0, .1), (-.7, .7), (.003, -.002, -.002, .003), of="E")
    touch(p, "E", "bearer-rear-warm", "bearer-rear", "wood2", [(.19, .012, K), (.242, .012, K), (.243, .072), (.222, .04)], 1.1, -.706, -.7)
    touch(p, "E", "bearer-front-warm", "bearer-front", "wood2", [(1.085, .012, K), (1.142, .012, K), (1.143, .08), (1.12, .045)], 1.1, -.706, -.7)
    touch(p, "F", "bearer-front-warm", "bearer-front", "wood2", [(-.2, .01, K), (.69, .01, K), (.692, .06), (.4, .042), (.05, .03)], 1.1, 1.15, 1.156)
    touch(p, "E", "bearer-front-check", "bearer-front", "wood3", [(1.07, .05), (1.1, .058), (1.125, .052), (1.1, .044)], 1.2, -.702, -.7, solid=False)
    line(p, "E", "bearer-rear-grain", "bearer-rear", [(.17, .03), (.19, .062), (.225, .07)], 1.3, -.7)
    line(p, "F", "bearer-front-grain", "bearer-front", [(-.62, .062), (-.2, .07), (.25, .06)], 1.3, 1.15)

    bar(p, "skid-r", "tower", "zinc", {"E": 2, "F": 2}, (0.0, 1.3), (.1, .22), (-.65, -.59), (.003, -.003, -.003, .003), of="E")
    bar(p, "skid-l", "tower", "zinc", {"F": 2}, (0.0, 1.3), (.1, .22), (.59, .65), (.003, -.003, -.003, .003), of="E")
    bar(p, "cross-front", "tower", "zinc", {"F": 1.9}, (1.24, 1.3), (.108, .212), (-.59, .59), (.003, 0, -.003, 0), of="F")
    bar(p, "cross-rear", "tower", "zinc", {}, (0.0, .06), (.108, .212), (-.59, .59), of="F")
    touch(p, "E", "skid-shade", "tower", "zinc2", [(.72, .108, K), (1.29, .108, K), (1.291, .175), (1.02, .14)], 2.1, -.656, -.65)
    touch(p, "E", "skid-white-rust", "tower", "white", [(.16, .15), (.27, .165), (.4, .15), (.36, .2), (.2, .205)], 2.1, -.652, -.65, solid=False)
    touch(p, "E", "skid-rust", "tower", "rust", [(1.25, .2), (1.29, .205), (1.288, .15), (1.27, .12), (1.262, .16)], 2.2, -.652, -.65, solid=False)
    touch(p, "F", "cross-shade", "tower", "zinc2", [(.0, .114, K), (.585, .114, K), (.586, .17), (.3, .14)], 2.1, 1.3, 1.306)

    wash(p, "E", "basin", "tower", "grp", quad(0.0, 1.3, .22, .6, (.003, -.004, -.003, .004)), 3, -.65, .65, solid=False)
    wash(p, "F", "basin", "tower", "grp", quad(-.65, .65, .22, .6, (.003, -.004, -.003, .004)), 3, 0.0, 1.3, solid=False)
    body(p, "P", "basin", "tower", "grp", quad(0.0, 1.3, -.65, .65), .22, .6, holes=(quad(.03, 1.27, -.62, .62),))
    body(p, "P", "basin-floor", "tower", "grp", quad(.02, 1.28, -.63, .63), .22, .25)
    body(p, "P", "basin-silt", "tower", "dark", [(.1, -.5), (.6, -.56), (1.15, -.5), (1.2, .1), (1.1, .52), (.5, .56), (.12, .46), (.07, -.05)], .25, .262, role="texture")
    touch(p, "E", "basin-half", "tower", "grpS", [(.3, .228, K), (1.292, .228, K), (1.292, .59, K), (1.1, .52), (.8, .36)], 3.05, -.656, -.65)
    touch(p, "F", "basin-half", "tower", "grpS", [(-.3, .228, K), (.642, .228, K), (.642, .59, K), (.45, .52), (.15, .36)], 3.05, 1.3, 1.306)
    touch(p, "E", "basin-stain", "tower", "yellow", [(.02, .43), (.3, .445), (.7, .425), (1.28, .44), (1.28, .515), (.9, .51), (.5, .525), (.02, .51)], 3.15, -.652, -.65, solid=False)
    touch(p, "F", "basin-stain", "tower", "yellow", [(-.63, .445), (-.2, .43), (.3, .445), (.63, .435), (.63, .515), (.2, .522), (-.3, .51), (-.63, .52)], 3.15, 1.3, 1.302, solid=False)
    touch(p, "E", "basin-shade", "tower", "grp2", [(.55, .232, K), (1.288, .232, K), (1.289, .44), (1.2, .33), (.95, .27)], 3.1, -.66, -.65)
    touch(p, "F", "basin-shade", "tower", "grp2", [(-.05, .232, K), (.638, .232, K), (.639, .43), (.54, .32), (.28, .265)], 3.1, 1.3, 1.31)
    touch(p, "E", "basin-lime", "tower", "lime", [(.02, .455), (.25, .47), (.5, .45), (.8, .468), (1.08, .452), (1.28, .465), (1.28, .492), (1.0, .487), (.7, .5), (.4, .485), (.15, .497), (.02, .487)], 3.2, -.652, -.65, solid=False)
    touch(p, "F", "basin-lime", "tower", "lime", [(-.63, .47), (-.4, .456), (-.12, .474), (.2, .458), (.47, .472), (.63, .46), (.63, .49), (.3, .497), (0.0, .488), (-.3, .5), (-.63, .494)], 3.2, 1.3, 1.302, solid=False)
    for k, (x, y0, y1) in enumerate(((.19, .46, .34), (.52, .452, .27), (.98, .46, .3))): drip(p, "E", f"basin-run-{k}", "tower", "yellow", x, y0, y1, .018, 3.3, -.65)
    for k, (z, y0, y1) in enumerate(((-.36, .51, .35), (-.338, .51, .29), (.05, .47, .33))): drip(p, "F", f"basin-run-{k}", "tower", "yellow", z, y0, y1, .017, 3.3, 1.302)

    for id, x, z, zs in (("post-rr", (0.0, .125), (-.65, -.525), {"E": 3.4}), ("post-rl", (0.0, .125), (.525, .65), {}), ("post-fr", (1.175, 1.3), (-.65, -.525), {"E": 3.4, "F": 3.4}), ("post-fl", (1.175, 1.3), (.525, .65), {"F": 3.4})):
        bar(p, id, "tower", "grp", zs, x, (.6, 1.08), z, (0, -.003, 0, .003), of="P")
    touch(p, "E", "louvre-dark", "tower", "dark", quad(.125, 1.175, .6, 1.08, (0, .003, 0, -.003)), 3.2, -.6, -.59, solid=False)
    touch(p, "F", "louvre-dark", "tower", "dark", quad(-.525, .525, .6, 1.08, (0, .003, 0, -.003)), 3.2, 1.24, 1.25, solid=False)
    touch(p, "E", "louvre-core", "tower", "core", [(.13, 1.04), (.6, 1.047), (1.17, 1.04), (1.17, 1.076), (.13, 1.076)], 3.25, -.6, -.59, solid=False)
    touch(p, "F", "louvre-core", "tower", "core", [(-.52, 1.04), (.05, 1.046), (.52, 1.04), (.52, 1.076), (-.52, 1.076)], 3.25, 1.24, 1.25, solid=False)
    for k, (y, a, b) in enumerate(((.612, .004, -.003), (.731, -.003, .004), (.848, .005, .002), (.967, -.004, -.003))):
        touch(p, "E", f"slat-r-{k}", "louvres", "grpS", [(.131, y, K), (.65, y + a), (1.169, y, K), (1.169, y + .07, K), (.65, y + .068 + b), (.131, y + .07, K)], 3.6, -.6, -.58, solid=False, under=2)
        touch(p, "F", f"slat-f-{k}", "louvres", "grpS", [(-.519, y, K), (0.0, y + b), (.519, y, K), (.519, y + .07, K), (0.0, y + .068 + a), (-.519, y + .07, K)], 3.6, 1.23, 1.25, solid=False, under=2)
        touch(p, "E", f"slat-lime-r-{k}", "louvres", "lime", [(.14, y + .004), (.4, y + .006), (.7, y), (1.16, y + .005), (1.16, y + .022), (.9, y + .032 + a), (.62, y + .02), (.36, y + .036 + b), (.14, y + .024)], 3.7, -.602, -.6, solid=False)
        touch(p, "F", f"slat-lime-f-{k}", "louvres", "lime", [(-.51, y + .005), (-.2, y), (.2, y + .006), (.51, y + .003), (.51, y + .024), (.21, y + .034 + b), (-.08, y + .02), (-.33, y + .034 + a), (-.51, y + .022)], 3.7, 1.25, 1.252, solid=False)
        for face in ("right", "left", "front", "rear"): slat(p, f"slat-{face}-{k}", face, .062 + .118 * k, 1.04, .17, .014, .072)

    wash(p, "E", "casing", "tower", "grp", quad(0.0, 1.3, 1.08, 2.15, (.004, -.005, -.003, .005), .45), 4, -.65, .65, solid=False)
    wash(p, "F", "casing", "tower", "grp", quad(-.65, .65, 1.08, 2.15, (.004, -.005, -.003, .005), .55), 4, 0.0, 1.3, solid=False)
    body(p, "P", "casing", "tower", "grp", quad(0.0, 1.3, -.65, .65), 1.08, 2.11, holes=(quad(.06, 1.24, -.59, .59),))
    body(p, "P", "fill", "tower", "dark", quad(.06, 1.24, -.59, .59), 1.2, 1.8, role="texture")
    body(p, "P", "eliminator", "tower", "pvc", quad(.06, 1.24, -.59, .59), 1.94, 2.04, role="texture")
    wash(p, "P", "deck", "tower", "grp", quad(0.0, 1.3, -.65, .65, (-.004, -.004, .003, .004)), 4, 2.11, 2.15, holes=(ring(.65, 0, [.45, .447, .452, .449, .451, .448, .452, .45, .447, .451]),), under=2)
    touch(p, "P", "eliminator", "tower", "pvc", ring(.65, 0, [.456, .458, .455, .458, .456, .457, .455, .458]), 3.9, 1.94, 2.04, solid=False, under=2)
    touch(p, "P", "eliminator-lime", "tower", "scale", [(.49, -.27), (.53, -.32), (.6, -.335), (.65, -.37), (.72, -.36), (.76, -.32), (.7, -.27), (.6, -.25)], 3.95, 2.04, 2.042, solid=False)
    wash(p, "E", "collar", "tower", "grp2", quad(.12, 1.18, 2.15, 2.184, (0, 0, .002, 0)), 4.1, -.53, .53, solid=False)
    wash(p, "F", "collar", "tower", "grp2", quad(-.53, .53, 2.15, 2.184, (0, 0, .002, 0)), 4.1, .12, 1.18, solid=False)
    wash(p, "P", "collar", "tower", "grp2", ring(.65, 0, [.53, .527, .531, .528, .53, .527, .531, .529]), 4.2, 2.15, 2.184, holes=(ring(.65, 0, [.46, .462, .459, .461, .46, .458, .461, .46]),), solid=False)
    spun(p, "collar", "tower", "grp2", [(2.15, .46), (2.15, .53), (2.184, .53), (2.184, .46), (2.15, .46)], (.65, 0))
    for k, (x, z) in enumerate(((1.107, .189), (.839, .457), (.461, .457), (.193, .189), (.193, -.189), (.461, -.457), (.839, -.457), (1.107, -.189))):
        if z < 0: line(p, "E", f"stud-{k}", "tower", [(x, 2.184), (x + .002, 2.212)], 4.4, z, .006)
        else: p.add(stroke(f"stud-{k}-0", "tower", GS, "graphite", p.local("tower", (x, 2.184, z)), p.local("tower", (x + .002, 2.212, z)), .006, .006, role="detail", tone=.35))
        if x > .65: line(p, "F", f"stud-{k}", "tower", [(z, 2.184), (z + .002, 2.212)], 4.4, x)
    for id, x, z, zs in (("lug-rr", (.02, .1), (-.61, -.59), {"E": 4.3, "P": 4.3}), ("lug-rl", (.02, .1), (.59, .61), {"P": 4.3}), ("lug-fr", (1.2, 1.28), (-.61, -.59), {"E": 4.3, "F": 4.3, "P": 4.3}), ("lug-fl", (1.2, 1.28), (.59, .61), {"F": 4.3, "P": 4.3})):
        bar(p, id, "tower", "zinc2", zs, x, (2.15, 2.21), z, of="E", role="texture")

    wash(p, "E", "hatch", "tower", "yellow", quad(.4, .9, 1.37, 1.77, (.003, -.004, -.003, .004)), 4.3, -.668, -.65, under=1)
    touch(p, "E", "hatch-shade", "tower", "yellow2", [(.6, 1.382, K), (.888, 1.382, K), (.889, 1.6), (.83, 1.47), (.72, 1.41)], 4.35, -.674, -.668)
    for k, y in enumerate((1.47, 1.67)): touch(p, "E", f"hatch-latch-{k}", "tower", "pvc", [(.845, y - .02), (.885, y - .022), (.89, y + .02), (.85, y + .024)], 4.4, -.684, -.668)
    line(p, "E", "hatch-hinge", "tower", [(.415, 1.4), (.412, 1.57), (.416, 1.74)], 4.4, -.668)
    touch(p, "E", "casing-half", "tower", "grpS", [(.35, 1.088, K), (1.292, 1.088, K), (1.292, 2.1, K), (1.15, 1.9), (.98, 1.5), (.75, 1.25)], 4.05, -.656, -.65)
    touch(p, "F", "casing-half", "tower", "grpS", [(-.3, 1.088, K), (.642, 1.088, K), (.642, 2.1, K), (.5, 1.9), (.33, 1.5), (.1, 1.25)], 4.05, 1.3, 1.306)
    touch(p, "P", "deck-half", "tower", "grpS", [(1.292, -.642, K), (1.292, .5), (1.2, .3), (1.19, -.3), (1.0, -.55), (.6, -.6), (.05, -.642, K)], 4.05, 2.15, 2.154)
    touch(p, "E", "casing-shade", "tower", "grp2", [(.75, 1.092, K), (1.288, 1.092, K), (1.29, 1.95), (1.22, 1.6), (1.12, 1.3), (.95, 1.16)], 4.5, -.662, -.65)
    touch(p, "E", "casing-pool", "tower", "grp3", [(1.1, 1.096, K), (1.284, 1.096, K), (1.285, 1.3), (1.25, 1.16)], 4.6, -.668, -.662)
    touch(p, "F", "casing-shade", "tower", "grp2", [(.1, 1.092, K), (.638, 1.092, K), (.64, 1.9), (.57, 1.55), (.45, 1.25), (.3, 1.15)], 4.5, 1.3, 1.312)
    touch(p, "F", "casing-pool", "tower", "grp3", [(.46, 1.096, K), (.634, 1.096, K), (.635, 1.28), (.6, 1.15)], 4.6, 1.312, 1.318)
    touch(p, "E", "casing-yellowing", "tower", "yellow", [(.05, 1.78), (.2, 1.74), (.33, 1.82), (.3, 2.0), (.14, 2.06), (.05, 1.95)], 4.2, -.652, -.65, solid=False)
    for k, (x, y1) in enumerate(((.14, 1.92), (.33, 1.99), (1.02, 2.02), (1.19, 1.88))): drip(p, "E", f"chalk-{k}", "tower", "grpS", x, 2.14, y1, .02, 4.7, -.65)
    for k, (z, y1) in enumerate(((-.5, 1.94), (-.22, 2.02), (.31, 1.89))): drip(p, "F", f"chalk-{k}", "tower", "grpS", z, 2.14, y1, .02, 4.7, 1.3)
    line(p, "E", "panel-joint", "tower", [(.02, 1.865), (.3, 1.86), (.36, 1.862)], 4.4, -.65)
    line(p, "E", "panel-joint-right", "tower", [(.94, 1.862), (1.1, 1.858), (1.28, 1.864)], 4.4, -.65)
    line(p, "F", "panel-joint", "tower", [(-.63, 1.864), (-.2, 1.858), (.2, 1.862)], 4.4, 1.3)
    touch(p, "P", "deck-shade", "tower", "grp2", [(1.29, -.64, K), (1.291, .3), (1.21, -.1), (1.12, -.46), (.8, -.57), (.2, -.64, K)], 4.1, 2.15, 2.158)
    touch(p, "P", "deck-moss", "tower", "moss", [(.03, .44), (.08, .41), (.13, .45), (.19, .47), (.26, .53), (.2, .6), (.1, .62), (.04, .57)], 4.15, 2.15, 2.164)

    wash(p, "E", "spray-stub", "tower", "pvc", quad(1.3, 1.37, 1.81, 1.87), 5, -.03, .03, role="texture", solid=False)
    wash(p, "E", "spray-cap", "tower", "pvc", quad(1.365, 1.395, 1.79, 1.89, (0, .003, 0, 0)), 5.1, -.05, .05, solid=False)
    wash(p, "F", "spray-cap", "tower", "pvc", ring(0, 1.84, [.05, .048, .051, .049, .05, .048, .051]), 5.1, 1.365, 1.395, solid=False)
    wash(p, "P", "spray-stub", "tower", "pvc", quad(1.3, 1.395, -.05, .05, (0, .003, 0, 0)), 5, 1.79, 1.89, role="texture", solid=False)
    pipe(p, "spray-stub", "tower", "pvc", 1.3, 1.365, .03, 1.84, 0, role="texture")
    pipe(p, "spray-cap", "tower", "pvc", 1.365, 1.395, .05, 1.84, 0)
    touch(p, "F", "spray-scuff", "tower", "scale", [(-.03, 1.85), (-.005, 1.868), (.015, 1.862), (-.01, 1.846)], 5.2, 1.395, 1.396, solid=False)
    wash(p, "E", "outlet-stub", "tower", "pvc", quad(1.3, 1.386, .275, .365), 5, .255, .345, role="texture", solid=False)
    wash(p, "E", "outlet-blank", "tower", "zinc", quad(1.386, 1.416, .22, .42, (0, .003, 0, 0)), 5.1, .2, .4, solid=False)
    wash(p, "F", "outlet-blank", "tower", "zinc", ring(.3, .32, [.1, .098, .101, .099, .1, .097, .101, .099]), 5.1, 1.386, 1.416, solid=False)
    wash(p, "P", "outlet-stub", "tower", "pvc", quad(1.3, 1.386, .255, .345), 5, .275, .365, role="texture", solid=False)
    wash(p, "P", "outlet-blank", "tower", "zinc", quad(1.386, 1.416, .2, .4, (0, .003, 0, 0)), 5.1, .22, .42, solid=False)
    pipe(p, "outlet-stub", "tower", "pvc", 1.3, 1.386, .045, .32, .3, role="texture")
    pipe(p, "outlet-blank", "tower", "zinc", 1.386, 1.416, .1, .32, .3)
    touch(p, "F", "outlet-shade", "tower", "zinc2", [(.3, .228), (.36, .245), (.392, .3), (.39, .35), (.36, .3), (.33, .26)], 5.2, 1.416, 1.417, solid=False)
    touch(p, "F", "outlet-rust", "tower", "rust", [(.25, .36), (.275, .385), (.3, .37), (.29, .33), (.262, .335)], 5.25, 1.416, 1.417, solid=False)
    line(p, "F", "outlet-bolts", "tower", [(.235, .32), (.3, .325), (.365, .318)], 5.3, 1.417)
    wash(p, "E", "overflow", "tower", "pvc", quad(1.3, 1.36, .51, .57), 5, -.38, -.32, role="texture", solid=False)
    wash(p, "F", "overflow", "tower", "pvc", ring(-.35, .54, [.03, .029, .031, .03, .029, .031]), 5, 1.3, 1.36, role="texture", solid=False)
    wash(p, "P", "overflow", "tower", "pvc", quad(1.3, 1.36, -.38, -.32), 5, .51, .57, role="texture", solid=False)
    pipe(p, "overflow", "tower", "pvc", 1.3, 1.36, .03, .54, -.35, role="texture")
    wash(p, "F", "make-up", "tower", "pvc", ring(.48, .54, [.018, .017, .019, .018, .017]), 5, 1.3, 1.35, role="texture", solid=False)
    wash(p, "P", "make-up", "tower", "pvc", quad(1.3, 1.35, .462, .498), 5, .52, .56, role="texture", solid=False)
    pipe(p, "make-up", "tower", "pvc", 1.3, 1.35, .017, .54, .48, role="texture")

    wash(p, "E", "ring", "fan-ring", "grp", [(1.57, 0.0, K), (2.1, .003), (2.63, 0.0, K), (2.63, .025, K), (2.583, .03, K), (2.592, .17), (2.6, .304, K), (2.1, .308), (1.6, .304, K), (1.609, .16), (1.617, .03, K), (1.57, .025, K)], 6, -.53, .53, solid=False, under=1)
    wash(p, "F", "ring", "fan-ring", "grp", [(-.53, 0.0, K), (0.0, .003), (.53, 0.0, K), (.53, .025, K), (.483, .03, K), (.491, .16), (.5, .304, K), (0.0, .308), (-.5, .304, K), (-.492, .17), (-.483, .03, K), (-.53, .025, K)], 8, 1.57, 2.63, solid=False, under=2)
    wash(p, "P", "ring", "fan-ring", "grp", ring(2.1, 0, [.53, .527, .531, .528, .53, .526, .531, .529, .53, .528]), 6, 0.0, .304, holes=(ring(2.1, 0, [.464, .461, .465, .462, .464, .461, .465, .463]),), solid=False, under=2)
    spun(p, "ring", "fan-ring", "grp", [(0.0, .53), (.025, .53), (.03, .483), (.304, .5), (.304, .484), (0.0, .462), (0.0, .53)], (2.1, 0))
    touch(p, "E", "ring-shade", "fan-ring", "grp2", [(2.43, .12, K), (2.587, .12, K), (2.597, .29, K), (2.5, .292), (2.52, .22), (2.47, .16)], 6.1, -.4, -.3, solid=False)
    touch(p, "F", "ring-shade", "fan-ring", "grp2", [(.33, .12, K), (.487, .12, K), (.497, .29, K), (.39, .292), (.42, .21), (.38, .15)], 8.1, 2.5, 2.6, solid=False)
    touch(p, "P", "ring-shade", "fan-ring", "grp2", [(2.168, -.479), (2.2302, -.4859), (2.3885, -.412), (2.5121, -.2885), (2.5859, -.1302), (2.6011, .0438), (2.572, .115), (2.568, .041), (2.554, -.122), (2.485, -.27), (2.37, -.385), (2.222, -.454)], 6.1, .12, .29)
    touch(p, "E", "ring-pool", "fan-ring", "grp3", [(2.5, .034, K), (2.578, .034, K), (2.584, .1), (2.55, .06)], 6.2, -.3, -.29, solid=False)
    for k, (x, y1) in enumerate(((1.81, .15), (2.08, .21), (2.39, .12))): drip(p, "E", f"ring-dirt-{k}", "fan-ring", "dirt", x, .298, y1, .016, 6.3, -.5)
    for k, (z, y1) in enumerate(((-.31, .17), (.04, .1), (.27, .2))): drip(p, "F", f"ring-dirt-{k}", "fan-ring", "dirt", z, .298, y1, .016, 8.3, 2.6)
    line(p, "E", "ring-guard", "fan-ring", [(1.6, .31), (2.1, .322), (2.6, .31)], 6.4, 0)
    line(p, "F", "ring-guard", "fan-ring", [(-.5, .31), (0.0, .322), (.5, .31)], 8.4, 2.1)
    line(p, "E", "ring-rib-rear", "fan-ring", [(1.93, .05), (1.925, .17), (1.932, .28)], 6.4, -.5)
    line(p, "E", "ring-rib-front", "fan-ring", [(2.27, .05), (2.276, .18), (2.27, .28)], 6.4, -.5)
    line(p, "F", "ring-rib", "fan-ring", [(-.17, .05), (-.175, .17), (-.168, .28)], 8.4, 2.6)
    for id, at, radii in (("blade-front", (2.355, .07, 0), (.185, .012, .07)), ("blade-rear", (1.845, .07, 0), (.185, .012, .07)), ("blade-left", (2.1, .07, .255), (.07, .012, .185)), ("blade-right", (2.1, .07, -.255), (.07, .012, .185))): p.dab(id, "fan", "blade", 6.2, at, radii)
    p.dab("fan-hub", "fan", "hub", 6.25, (2.1, .0725, 0), (.07, .0275, .07))
    pool(p, {"blade-front", "blade-rear", "blade-left", "blade-right", "fan-hub"})
    hide(p, (E_, F_), {"blade-front", "blade-rear", "blade-left", "blade-right", "fan-hub"})
    touch(p, "P", "motor", "fan-ring", "motor", ring(2.1, 0, [.09, .088, .091, .089, .09, .088, .091]), 6.4, .1, .272, solid=False, under=1)
    spun(p, "motor", "fan-ring", "motor", [(.1, 0.0), (.1, .09), (.272, .09), (.272, 0.0)], (2.1, 0), role="texture")
    touch(p, "P", "motor-core", "fan-ring", "motor2", [(2.11, -.07), (2.165, -.04), (2.17, .01), (2.13, -.02)], 6.45, .272, .273, solid=False)
    bar(p, "terminal-box", "fan-ring", "motor2", {"P": 6.5}, (2.06, 2.14), (.16, .23), (.085, .14), of="P", role="texture")
    bar(p, "bridge-r", "fan-ring", "zinc", {"P": 6.6}, (1.615, 2.585), (.272, .292), (-.09, -.05), (-.002, 0, .002, 0), of="P", under=1)
    bar(p, "bridge-l", "fan-ring", "zinc", {"P": 6.6}, (1.615, 2.585), (.272, .292), (.05, .09), (.002, 0, -.002, 0), of="P", under=1)
    for k, (radii, wire) in enumerate((([.13, .128, .131, .129, .13, .128], .13), ([.25, .248, .252, .249, .251, .248, .25], .25), ([.37, .368, .372, .369, .371, .368, .37, .372], .37))):
        s.pencil(P_, f"guard-hoop-{k}", "fan-ring", ring(2.1, 0, radii), 6.8, closed=True)
        hoop(p, f"guard-hoop-{k}", .31, wire, .005)
    hoop(p, "guard-hoop-rim", .31, .494, .005)
    line(p, "P", "guard-rod-x", "fan-ring", [(1.61, .003), (2.1, -.004), (2.59, .002)], 6.8, .318, .005)
    line(p, "P", "guard-rod-z", "fan-ring", [(2.103, -.49), (2.096, 0.0), (2.102, .49)], 6.8, .318, .005)


def s100(p):
    s = p.s
    s.ground(E_, "ground-ring", "ring-travel", [(1.54, 0.0), (2.1, .018), (2.7, 0.0), (2.8, -.04), (2.2, -.1), (1.62, -.07)])
    s.ground(P_, "ground-ring", "ring-travel", [(1.95, -.51), (2.3, -.535), (2.61, -.3), (2.65, .1), (2.8, -.25), (2.6, -.68), (2.1, -.72)])
    s.ground(E_, "ground", "travel", [(-.22, 0.0), (.6, .02), (1.46, 0.0), (1.52, -.04), (.7, -.1), (-.12, -.07)])
    s.ground(F_, "ground", "travel", [(-.8, 0.0), (0.0, .02), (.78, 0.0), (.92, -.04), (.2, -.1), (-.66, -.07)])
    s.ground(P_, "ground", "travel", [(.35, -.72), (1.0, -.73), (1.33, -.67), (1.34, .15), (1.5, -.3), (1.42, -.88), (.6, -.92)])

    bar(p, "bearer-rear", "bearer-rear", "wood", {"E": 1, "P": 1}, (.15, .25), (0.0, .1), (-.7, .7), (.003, .004, -.004, -.003), of="E")
    bar(p, "bearer-front", "bearer-front", "wood", {"E": 1, "F": 1, "P": 1}, (1.05, 1.15), (0.0, .1), (-.7, .7), (.004, -.003, -.003, .004), of="E")
    touch(p, "E", "bearer-front-warm", "bearer-front", "wood2", [(1.08, .014, K), (1.14, .014, K), (1.141, .08), (1.112, .05)], 1.1, -.71, -.7)
    touch(p, "F", "bearer-front-warm", "bearer-front", "wood2", [(-.1, .014, K), (.685, .014, K), (.687, .066), (.3, .045)], 1.1, 1.15, 1.16)
    bar(p, "skid-r", "tower", "zinc", {"E": 2}, (0.0, 1.3), (.1, .22), (-.65, -.58), (.004, -.004, -.004, .004), of="E")
    bar(p, "skid-l", "tower", "zinc", {}, (0.0, 1.3), (.1, .22), (.58, .65), of="E")
    bar(p, "frame-front", "tower", "zinc", {"F": 2}, (1.23, 1.3), (.1, .22), (-.65, .65), (.004, -.004, -.004, .004), of="F")
    touch(p, "E", "skid-shade", "tower", "zinc2", [(.8, .112, K), (1.285, .112, K), (1.286, .18), (1.05, .15)], 2.1, -.662, -.65)
    touch(p, "F", "frame-shade", "tower", "zinc2", [(.1, .112, K), (.636, .112, K), (.637, .18), (.38, .15)], 2.1, 1.3, 1.312)

    wash(p, "E", "basin", "tower", "grp", quad(0.0, 1.3, .22, .6, (.004, -.005, -.004, .005)), 3, -.65, .65, solid=False)
    wash(p, "F", "basin", "tower", "grp", quad(-.65, .65, .22, .6, (.004, -.005, -.004, .005)), 3, 0.0, 1.3, solid=False)
    body(p, "P", "basin", "tower", "grp", quad(0.0, 1.3, -.65, .65), .22, .6, holes=(quad(.04, 1.26, -.61, .61),))
    body(p, "P", "basin-floor", "tower", "grp", quad(.02, 1.28, -.63, .63), .22, .26)
    body(p, "P", "basin-silt", "tower", "dark", [(.12, -.5), (.65, -.55), (1.16, -.48), (1.18, .3), (.7, .55), (.14, .44)], .26, .28, role="texture")
    touch(p, "E", "basin-half", "tower", "grpS", [(.4, .23, K), (1.29, .23, K), (1.29, .585, K), (1.05, .5), (.8, .35)], 3.05, -.656, -.65)
    touch(p, "F", "basin-half", "tower", "grpS", [(-.2, .23, K), (.64, .23, K), (.64, .585, K), (.4, .5), (.15, .35)], 3.05, 1.3, 1.306)
    touch(p, "E", "basin-stain", "tower", "yellow", [(.03, .43), (.6, .445), (1.27, .43), (1.27, .52), (.6, .53), (.03, .515)], 3.15, -.652, -.65, solid=False)
    touch(p, "F", "basin-stain", "tower", "yellow", [(-.62, .44), (0.0, .43), (.62, .44), (.62, .52), (0.0, .53), (-.62, .52)], 3.15, 1.3, 1.302, solid=False)
    touch(p, "E", "basin-shade", "tower", "grp2", [(.62, .236, K), (1.284, .236, K), (1.285, .43), (1.17, .31), (.9, .26)], 3.1, -.662, -.65)
    touch(p, "F", "basin-shade", "tower", "grp2", [(.02, .236, K), (.634, .236, K), (.635, .42), (.52, .31), (.3, .265)], 3.1, 1.3, 1.312)
    touch(p, "E", "basin-lime", "tower", "lime", [(.03, .45), (.4, .468), (.85, .452), (1.27, .464), (1.27, .5), (.8, .492), (.35, .505), (.03, .49)], 3.2, -.652, -.65, solid=False)
    touch(p, "F", "basin-lime", "tower", "lime", [(-.62, .464), (-.2, .45), (.25, .468), (.62, .455), (.62, .495), (.2, .504), (-.25, .49), (-.62, .5)], 3.2, 1.3, 1.302, solid=False)

    for id, x, z, zs in (("post-rr", (0.0, .125), (-.65, -.525), {"E": 3.4}), ("post-rl", (0.0, .125), (.525, .65), {}), ("post-fr", (1.175, 1.3), (-.65, -.525), {"E": 3.4, "F": 3.4}), ("post-fl", (1.175, 1.3), (.525, .65), {"F": 3.4})):
        bar(p, id, "tower", "grp", zs, x, (.6, 1.08), z, (0, -.004, 0, .004), of="P")
    touch(p, "E", "louvre-dark", "tower", "dark", quad(.125, 1.175, .6, 1.08, (0, .004, 0, -.004)), 3.2, -.6, -.59, solid=False)
    touch(p, "F", "louvre-dark", "tower", "dark", quad(-.525, .525, .6, 1.08, (0, .004, 0, -.004)), 3.2, 1.24, 1.25, solid=False)
    for k, (y, a) in enumerate(((.622, .006), (.776, -.005), (.93, .005))):
        touch(p, "E", f"slat-r-{k}", "louvres", "grpS", [(.135, y, K), (.66, y + a), (1.165, y, K), (1.165, y + .092, K), (.64, y + .09 - a), (.135, y + .092, K)], 3.6, -.6, -.58, solid=False, under=2)
        touch(p, "F", f"slat-f-{k}", "louvres", "grpS", [(-.515, y, K), (.02, y - a), (.515, y, K), (.515, y + .092, K), (-.02, y + .09 + a), (-.515, y + .092, K)], 3.6, 1.23, 1.25, solid=False, under=2)
        for face in ("right", "left", "front", "rear"): slat(p, f"slat-{face}-{k}", face, .07 + .155 * k, 1.03, .2, .02, .085)
    touch(p, "E", "slat-lime-low", "louvres", "lime", [(.15, .626), (.5, .632), (1.15, .628), (1.15, .66), (.8, .672), (.45, .656), (.15, .668)], 3.7, -.602, -.6, solid=False)
    touch(p, "E", "slat-lime-high", "louvres", "lime", [(.3, .934), (.7, .94), (1.15, .936), (1.15, .966), (.75, .978), (.3, .968)], 3.7, -.602, -.6, solid=False)
    touch(p, "F", "slat-lime-low", "louvres", "lime", [(-.5, .628), (-.1, .634), (.5, .63), (.5, .664), (.1, .674), (-.3, .658), (-.5, .668)], 3.7, 1.25, 1.252, solid=False)
    touch(p, "F", "slat-lime-mid", "louvres", "lime", [(-.5, .78), (-.05, .786), (.3, .782), (.3, .812), (-.1, .822), (-.5, .812)], 3.7, 1.25, 1.252, solid=False)

    wash(p, "E", "casing", "tower", "grp", quad(0.0, 1.3, 1.08, 2.15, (.005, -.007, -.004, .007), .42), 4, -.65, .65, solid=False)
    wash(p, "F", "casing", "tower", "grp", quad(-.65, .65, 1.08, 2.15, (.005, -.007, -.004, .007), .57), 4, 0.0, 1.3, solid=False)
    body(p, "P", "casing", "tower", "grp", quad(0.0, 1.3, -.65, .65), 1.08, 2.1, holes=(quad(.07, 1.23, -.58, .58),))
    body(p, "P", "fill", "tower", "dark", quad(.07, 1.23, -.58, .58), 1.2, 1.8, role="texture")
    body(p, "P", "eliminator", "tower", "pvc", quad(.07, 1.23, -.58, .58), 1.92, 2.04, role="texture")
    wash(p, "P", "deck", "tower", "grp", quad(0.0, 1.3, -.65, .65, (-.005, -.005, .004, .005)), 4, 2.1, 2.15, holes=(ring(.65, 0, [.45, .446, .453, .448, .452, .447, .451, .449]),), under=2)
    touch(p, "P", "eliminator", "tower", "pvc", ring(.65, 0, [.457, .459, .456, .459, .457, .458]), 3.9, 1.92, 2.04, solid=False, under=2)
    wash(p, "E", "collar", "tower", "grp2", quad(.12, 1.18, 2.15, 2.19, (0, 0, .003, 0)), 4.1, -.53, .53, solid=False)
    wash(p, "F", "collar", "tower", "grp2", quad(-.53, .53, 2.15, 2.19, (0, 0, .003, 0)), 4.1, .12, 1.18, solid=False)
    wash(p, "P", "collar", "tower", "grp2", ring(.65, 0, [.53, .526, .532, .528, .531, .527, .53]), 4.2, 2.15, 2.19, holes=(ring(.65, 0, [.455, .458, .454, .457, .455, .453, .457]),), solid=False)
    spun(p, "collar", "tower", "grp2", [(2.15, .455), (2.15, .53), (2.19, .53), (2.19, .455), (2.15, .455)], (.65, 0))
    for id, x, z, zs in (("lug-rr", (.02, .1), (-.615, -.585), {"E": 4.3, "P": 4.3}), ("lug-rl", (.02, .1), (.585, .615), {"P": 4.3}), ("lug-fr", (1.2, 1.28), (-.615, -.585), {"E": 4.3, "P": 4.3}), ("lug-fl", (1.2, 1.28), (.585, .615), {"P": 4.3})):
        bar(p, id, "tower", "zinc2", zs, x, (2.15, 2.21), z, of="E", role="texture")
    wash(p, "E", "hatch", "tower", "yellow", quad(.4, .9, 1.37, 1.77, (.004, -.005, -.004, .005)), 4.3, -.67, -.65, under=1)
    touch(p, "E", "hatch-shade", "tower", "yellow2", [(.62, 1.385, K), (.884, 1.385, K), (.885, 1.58), (.8, 1.45)], 4.35, -.682, -.67)
    touch(p, "E", "casing-half", "tower", "grpS", [(.45, 1.09, K), (1.29, 1.09, K), (1.29, 2.05, K), (1.1, 1.75), (.8, 1.3)], 4.05, -.656, -.65)
    touch(p, "F", "casing-half", "tower", "grpS", [(-.2, 1.09, K), (.64, 1.09, K), (.64, 2.05, K), (.45, 1.75), (.15, 1.3)], 4.05, 1.3, 1.306)
    touch(p, "P", "deck-half", "tower", "grpS", [(1.29, -.64, K), (1.29, .4), (1.2, -.2), (1.0, -.56), (.15, -.64, K)], 4.05, 2.15, 2.156)
    touch(p, "E", "casing-shade", "tower", "grp2", [(.8, 1.096, K), (1.284, 1.096, K), (1.285, 1.9), (1.2, 1.55), (1.0, 1.2)], 4.5, -.662, -.65)
    touch(p, "E", "casing-pool", "tower", "grp3", [(1.12, 1.1, K), (1.28, 1.1, K), (1.281, 1.27), (1.24, 1.15)], 4.6, -.672, -.662)
    touch(p, "F", "casing-shade", "tower", "grp2", [(.14, 1.096, K), (.634, 1.096, K), (.635, 1.85), (.55, 1.5), (.36, 1.2)], 4.5, 1.3, 1.312)
    for k, (x, y1) in enumerate(((.16, 1.9), (1.15, 1.94))): drip(p, "E", f"chalk-{k}", "tower", "grpS", x, 2.14, y1, .034, 4.7, -.65)
    drip(p, "F", "chalk-0", "tower", "grpS", -.42, 2.14, 1.92, .034, 4.7, 1.3)
    touch(p, "P", "deck-shade", "tower", "grp2", [(1.285, -.635, K), (1.286, .25), (1.2, -.15), (1.08, -.5), (.3, -.635, K)], 4.1, 2.15, 2.162)
    touch(p, "P", "deck-moss", "tower", "moss", [(.035, .44), (.12, .42), (.24, .5), (.2, .61), (.05, .6)], 4.15, 2.15, 2.17)

    wash(p, "E", "spray", "tower", "pvc", quad(1.3, 1.395, 1.79, 1.89, (0, .004, 0, 0)), 5, -.05, .05, role="texture", solid=False)
    wash(p, "F", "spray", "tower", "pvc", ring(0, 1.84, [.05, .047, .052, .049, .051, .048]), 5, 1.3, 1.395, role="texture", solid=False)
    wash(p, "P", "spray", "tower", "pvc", quad(1.3, 1.395, -.05, .05, (0, .004, 0, 0)), 5, 1.79, 1.89, role="texture", solid=False)
    pipe(p, "spray", "tower", "pvc", 1.3, 1.395, .05, 1.84, 0, role="texture")
    wash(p, "E", "outlet-stub", "tower", "pvc", quad(1.3, 1.386, .275, .365), 5, .255, .345, role="texture", solid=False)
    wash(p, "E", "outlet-blank", "tower", "zinc", quad(1.38, 1.416, .22, .42, (0, .004, 0, 0)), 5.1, .2, .4, solid=False)
    wash(p, "F", "outlet-blank", "tower", "zinc", ring(.3, .32, [.1, .097, .102, .099, .101, .098]), 5.1, 1.38, 1.416, solid=False)
    wash(p, "P", "outlet-blank", "tower", "zinc", quad(1.3, 1.416, .2, .4, (0, .004, 0, 0)), 5.1, .22, .42, solid=False)
    pipe(p, "outlet-stub", "tower", "pvc", 1.3, 1.38, .045, .32, .3, role="texture")
    pipe(p, "outlet-blank", "tower", "zinc", 1.38, 1.416, .1, .32, .3)
    touch(p, "F", "outlet-shade", "tower", "zinc2", [(.31, .23), (.375, .26), (.392, .33), (.35, .29)], 5.2, 1.416, 1.417, solid=False)
    wash(p, "E", "overflow", "tower", "pvc", quad(1.3, 1.36, .505, .575), 5, -.385, -.315, role="texture", solid=False)
    wash(p, "F", "overflow", "tower", "pvc", ring(-.35, .54, [.035, .033, .036, .034, .035]), 5, 1.3, 1.36, role="texture", solid=False)
    wash(p, "P", "overflow", "tower", "pvc", quad(1.3, 1.36, -.385, -.315), 5, .505, .575, role="texture", solid=False)
    pipe(p, "overflow", "tower", "pvc", 1.3, 1.36, .035, .54, -.35, role="texture")

    wash(p, "E", "ring", "fan-ring", "grp", [(1.57, 0.0, K), (2.1, .004), (2.63, 0.0, K), (2.63, .035, K), (2.58, .04, K), (2.6, .31, K), (2.1, .315), (1.6, .31, K), (1.62, .04, K), (1.57, .035, K)], 6, -.53, .53, solid=False, under=1)
    wash(p, "F", "ring", "fan-ring", "grp", [(-.53, 0.0, K), (0.0, .004), (.53, 0.0, K), (.53, .035, K), (.48, .04, K), (.5, .31, K), (0.0, .315), (-.5, .31, K), (-.48, .04, K), (-.53, .035, K)], 8, 1.57, 2.63, solid=False, under=2)
    wash(p, "P", "ring", "fan-ring", "grp", ring(2.1, 0, [.53, .526, .532, .528, .531, .527, .53, .528]), 6, 0.0, .31, holes=(ring(2.1, 0, [.46, .457, .462, .458, .461, .457, .46]),), solid=False, under=2)
    spun(p, "ring", "fan-ring", "grp", [(0.0, .53), (.035, .53), (.04, .48), (.31, .5), (.31, .48), (0.0, .458), (0.0, .53)], (2.1, 0))
    touch(p, "E", "ring-shade", "fan-ring", "grp2", [(2.42, .13, K), (2.586, .13, K), (2.596, .295, K), (2.49, .296), (2.5, .2)], 6.1, -.4, -.3, solid=False)
    touch(p, "F", "ring-shade", "fan-ring", "grp2", [(.32, .13, K), (.486, .13, K), (.496, .295, K), (.39, .296), (.4, .2)], 8.1, 2.5, 2.6, solid=False)
    touch(p, "P", "ring-shade", "fan-ring", "grp2", [(2.2, -.482), (2.4, -.41), (2.53, -.275), (2.6, -.1), (2.6, .07), (2.56, -.05), (2.47, -.27), (2.34, -.39)], 6.1, .13, .295)
    drip(p, "E", "ring-dirt", "fan-ring", "dirt", 2.02, .3, .13, .03, 6.3, -.5)
    line(p, "E", "ring-guard", "fan-ring", [(1.6, .316), (2.1, .326), (2.6, .316)], 6.4, 0)
    line(p, "F", "ring-guard", "fan-ring", [(-.5, .316), (0.0, .326), (.5, .316)], 8.4, 2.1)
    for id, at, radii in (("blade-front", (2.345, .075, 0), (.19, .016, .085)), ("blade-rear", (1.855, .075, 0), (.19, .016, .085)), ("blade-left", (2.1, .075, .245), (.085, .016, .19)), ("blade-right", (2.1, .075, -.245), (.085, .016, .19))): p.dab(id, "fan", "blade", 6.2, at, radii)
    pool(p, {"blade-front", "blade-rear", "blade-left", "blade-right"})
    hide(p, (E_, F_), {"blade-front", "blade-rear", "blade-left", "blade-right"})
    touch(p, "P", "motor", "fan-ring", "motor", ring(2.1, 0, [.095, .092, .097, .093, .096]), 6.4, .1, .27, solid=False, under=1)
    spun(p, "motor", "fan-ring", "motor", [(.1, 0.0), (.1, .095), (.27, .095), (.27, 0.0)], (2.1, 0), role="texture")
    bar(p, "bridge", "fan-ring", "zinc", {"P": 6.6}, (1.62, 2.58), (.27, .3), (-.09, .09), (-.004, 0, .004, 0), of="P", under=1)
    s.pencil(P_, "guard-hoop-inner", "fan-ring", ring(2.1, 0, [.2, .197, .202, .198, .201, .197]), 6.8, closed=True)
    s.pencil(P_, "guard-hoop-outer", "fan-ring", ring(2.1, 0, [.36, .357, .362, .358, .361, .357, .36]), 6.8, closed=True)
    hoop(p, "guard-hoop-inner", .316, .2, .006)
    hoop(p, "guard-hoop-outer", .316, .36, .006)
    hoop(p, "guard-hoop-rim", .316, .49, .006)
    line(p, "P", "guard-rod", "fan-ring", [(2.105, -.49), (2.095, 0.0), (2.104, .49)], 6.8, .322, .006)


def s200(p):
    s = p.s
    s.ground(E_, "ground-ring", "ring-travel", [(1.56, 0.0), (2.1, .025), (2.72, 0.0), (2.84, -.06), (2.2, -.14), (1.64, -.1)])
    s.ground(P_, "ground-ring", "ring-travel", [(2.0, -.52), (2.35, -.54), (2.62, -.3), (2.66, .05), (2.84, -.3), (2.6, -.72), (2.15, -.76)])
    s.ground(E_, "ground", "travel", [(-.25, 0.0), (.6, .03), (1.46, 0.0), (1.5, -.06), (.7, -.14), (-.12, -.1)])
    s.ground(F_, "ground", "travel", [(-.84, 0.0), (0.0, .03), (.8, 0.0), (.96, -.06), (.2, -.14), (-.7, -.1)])
    s.ground(P_, "ground", "travel", [(.4, -.73), (1.0, -.74), (1.34, -.68), (1.35, .1), (1.52, -.3), (1.44, -.92), (.7, -.96)])

    bar(p, "bearer-rear", "bearer-rear", "wood", {"E": 1, "P": 1}, (.15, .25), (0.0, .1), (-.7, .7), (.004, .005, -.004, -.004), of="E", role="texture")
    bar(p, "bearer-front", "bearer-front", "wood", {"E": 1, "F": 1, "P": 1}, (1.05, 1.15), (0.0, .1), (-.7, .7), (.004, -.004, -.004, .005), of="E", role="texture")
    touch(p, "F", "bearer-warm", "bearer-front", "wood2", [(.05, .0, K), (.69, .0, K), (.69, .07), (.35, .05)], 1.1, 1.15, 1.17)
    bar(p, "skid-r", "tower", "zinc", {"E": 2}, (0.0, 1.3), (.1, .22), (-.65, -.57), (.005, -.005, -.004, .005), of="E", role="texture")
    bar(p, "skid-l", "tower", "zinc", {}, (0.0, 1.3), (.1, .22), (.57, .65), of="E", role="texture")
    wash(p, "F", "frame-front", "tower", "zinc", quad(-.65, .65, .1, .22, (.005, -.005, -.004, .005)), 2, 1.2, 1.3, role="texture", solid=False)

    wash(p, "E", "basin", "tower", "grp", [(0.0, .22, K), (.7, .226), (1.3, .22, K), (1.292, .42), (1.3, .6, K), (.6, .596), (0.0, .6, K), (.008, .4)], 3, -.65, .65, solid=False)
    wash(p, "F", "basin", "tower", "grp", [(-.65, .22, K), (.05, .226), (.65, .22, K), (.642, .4), (.65, .6, K), (-.05, .596), (-.65, .6, K), (-.642, .42)], 3, 0.0, 1.3, solid=False)
    body(p, "P", "basin", "tower", "grp", quad(0.0, 1.3, -.65, .65), .22, .6, holes=(quad(.06, 1.24, -.59, .59),))
    body(p, "P", "basin-floor", "tower", "dark", quad(.04, 1.26, -.61, .61), .22, .3, role="texture")
    touch(p, "E", "basin-half", "tower", "grpS", [(.5, .235, K), (1.285, .235, K), (1.285, .57, K), (.95, .42)], 3.05, -.66, -.65)
    touch(p, "F", "basin-half", "tower", "grpS", [(-.1, .235, K), (.635, .235, K), (.635, .57, K), (.3, .42)], 3.05, 1.3, 1.31)
    touch(p, "E", "basin-stain", "tower", "yellow", [(.02, .45), (.4, .47), (.9, .45), (1.28, .465), (1.28, .54), (.8, .53), (.3, .55), (.02, .53)], 3.15, -.652, -.65, solid=False)
    touch(p, "E", "basin-shade", "tower", "grp2", [(.7, .245, K), (1.275, .245, K), (1.276, .42), (1.1, .31)], 3.1, -.67, -.65)
    touch(p, "F", "basin-shade", "tower", "grp2", [(.08, .245, K), (.625, .245, K), (.626, .42), (.45, .31)], 3.1, 1.3, 1.32)

    for id, x, z, zs in (("post-rr", (0.0, .13), (-.65, -.52), {"E": 3.4}), ("post-rl", (0.0, .13), (.52, .65), {}), ("post-fr", (1.17, 1.3), (-.65, -.52), {"E": 3.4, "F": 3.4}), ("post-fl", (1.17, 1.3), (.52, .65), {"F": 3.4})):
        bar(p, id, "tower", "grp", zs, x, (.6, 1.08), z, (0, -.005, 0, .005), of="P")
    touch(p, "E", "louvre-dark", "tower", "dark", quad(.13, 1.17, .6, 1.08, (0, .005, 0, -.005)), 3.2, -.6, -.59, solid=False)
    touch(p, "F", "louvre-dark", "tower", "dark", quad(-.52, .52, .6, 1.08, (0, .005, 0, -.005)), 3.2, 1.24, 1.25, solid=False)
    for k, (y, a) in enumerate(((.64, .008), (.86, -.007))):
        touch(p, "E", f"slat-r-{k}", "louvres", "grpS", [(.14, y, K), (.68, y + a), (1.16, y, K), (1.16, y + .12, K), (.62, y + .118 - a), (.14, y + .12, K)], 3.6, -.6, -.58, solid=False, under=2)
        touch(p, "F", f"slat-f-{k}", "louvres", "grpS", [(-.51, y, K), (.03, y - a), (.51, y, K), (.51, y + .12, K), (-.03, y + .118 + a), (-.51, y + .12, K)], 3.6, 1.23, 1.25, solid=False, under=2)
        for face in ("right", "left", "front", "rear"): slat(p, f"slat-{face}-{k}", face, .1 + .22 * k, 1.02, .24, .03, .102)
    touch(p, "E", "slat-lime", "louvres", "lime", [(.3, .645), (.7, .655), (1.14, .648), (1.14, .71), (.7, .725), (.3, .71)], 3.7, -.602, -.6, solid=False)
    touch(p, "F", "slat-lime", "louvres", "lime", [(-.5, .648), (-.1, .656), (.3, .65), (.3, .712), (-.1, .724), (-.5, .71)], 3.7, 1.25, 1.252, solid=False)

    wash(p, "E", "casing", "tower", "grp", [(0.0, 1.08, K), (.6, 1.086), (1.3, 1.08, K), (1.29, 1.6), (1.3, 2.15, K), (.7, 2.142), (0.0, 2.15, K), (.01, 1.65)], 4, -.65, .65, solid=False)
    wash(p, "F", "casing", "tower", "grp", [(-.65, 1.08, K), (.05, 1.086), (.65, 1.08, K), (.64, 1.65), (.65, 2.15, K), (-.05, 2.142), (-.65, 2.15, K), (-.64, 1.6)], 4, 0.0, 1.3, solid=False)
    body(p, "P", "casing", "tower", "grp", quad(0.0, 1.3, -.65, .65), 1.08, 2.07, holes=(quad(.08, 1.22, -.57, .57),))
    body(p, "P", "fill", "tower", "dark", quad(.08, 1.22, -.57, .57), 1.2, 1.9, role="texture")
    body(p, "P", "eliminator", "tower", "pvc", quad(.08, 1.22, -.57, .57), 1.9, 2.02, role="texture")
    wash(p, "P", "deck", "tower", "grp", [(0.0, -.65, K), (.6, -.642), (1.3, -.65, K), (1.292, .05), (1.3, .65, K), (.7, .642), (0.0, .65, K), (.008, -.05)], 4, 2.07, 2.15, holes=(ring(.65, 0, [.44, .434, .444, .437, .442, .435]),), under=2)
    touch(p, "P", "eliminator", "tower", "pvc", ring(.65, 0, [.45, .452, .449, .452, .45, .451]), 3.9, 1.9, 2.02, solid=False, under=2)
    wash(p, "E", "collar", "tower", "grp2", quad(.12, 1.18, 2.15, 2.21, (0, 0, .004, 0)), 4.1, -.53, .53, role="texture", solid=False)
    wash(p, "F", "collar", "tower", "grp2", quad(-.53, .53, 2.15, 2.21, (0, 0, .004, 0)), 4.1, .12, 1.18, role="texture", solid=False)
    wash(p, "P", "collar", "tower", "grp2", ring(.65, 0, [.53, .524, .534, .527, .532, .525]), 4.2, 2.15, 2.21, role="texture", holes=(ring(.65, 0, [.445, .44, .449, .442, .447, .441]),), solid=False)
    spun(p, "collar", "tower", "grp2", [(2.15, .445), (2.15, .53), (2.21, .53), (2.21, .445), (2.15, .445)], (.65, 0), role="texture")
    touch(p, "E", "hatch", "tower", "yellow", [(.41, 1.38, K), (.89, 1.375, K), (.895, 1.76, K), (.405, 1.765, K)], 4.3, -.68, -.65, under=1)
    touch(p, "E", "casing-half", "tower", "grpS", [(.55, 1.1, K), (1.285, 1.1, K), (1.285, 2.0, K), (1.0, 1.6)], 4.05, -.66, -.65)
    touch(p, "F", "casing-half", "tower", "grpS", [(-.1, 1.1, K), (.635, 1.1, K), (.635, 2.0, K), (.35, 1.6)], 4.05, 1.3, 1.31)
    touch(p, "P", "deck-half", "tower", "grpS", [(1.285, -.635, K), (1.285, .3), (1.15, -.4), (.3, -.635, K)], 4.05, 2.15, 2.16)
    touch(p, "E", "casing-shade", "tower", "grp2", [(.85, 1.11, K), (1.275, 1.11, K), (1.276, 1.8), (1.17, 1.45), (1.02, 1.2)], 4.5, -.67, -.65)
    touch(p, "F", "casing-shade", "tower", "grp2", [(.2, 1.11, K), (.625, 1.11, K), (.626, 1.8), (.52, 1.45), (.37, 1.2)], 4.5, 1.3, 1.32)
    touch(p, "P", "deck-shade", "tower", "grp2", [(1.275, -.625, K), (1.276, .1), (1.18, -.3), (1.0, -.54), (.5, -.625, K)], 4.1, 2.15, 2.17)
    touch(p, "P", "deck-moss", "tower", "moss", [(.04, .43), (.2, .45), (.24, .58), (.08, .61)], 4.15, 2.15, 2.18)

    wash(p, "E", "spray", "tower", "pvc", quad(1.3, 1.395, 1.785, 1.895), 5, -.055, .055, role="texture", solid=False)
    wash(p, "F", "spray", "tower", "pvc", ring(0, 1.84, [.055, .05, .057, .052, .056]), 5, 1.3, 1.395, role="texture", solid=False)
    wash(p, "P", "spray", "tower", "pvc", quad(1.3, 1.395, -.055, .055), 5, 1.785, 1.895, role="texture", solid=False)
    pipe(p, "spray", "tower", "pvc", 1.3, 1.395, .055, 1.84, 0, role="texture")
    wash(p, "E", "outlet", "tower", "zinc", quad(1.3, 1.416, .22, .42, (0, .005, 0, 0)), 5.1, .2, .4, solid=False)
    wash(p, "F", "outlet", "tower", "zinc", ring(.3, .32, [.1, .095, .103, .097, .101]), 5.1, 1.3, 1.416, solid=False)
    wash(p, "P", "outlet", "tower", "zinc", quad(1.3, 1.416, .2, .4, (0, .005, 0, 0)), 5.1, .22, .42, solid=False)
    pipe(p, "outlet", "tower", "zinc", 1.3, 1.416, .1, .32, .3)
    wash(p, "E", "overflow", "tower", "pvc", quad(1.3, 1.36, .5, .58), 5, -.39, -.31, role="texture", solid=False)
    wash(p, "F", "overflow", "tower", "pvc", ring(-.35, .54, [.04, .037, .042, .038]), 5, 1.3, 1.36, role="texture", solid=False)
    wash(p, "P", "overflow", "tower", "pvc", quad(1.3, 1.36, -.39, -.31), 5, .5, .58, role="texture", solid=False)
    pipe(p, "overflow", "tower", "pvc", 1.3, 1.36, .04, .54, -.35, role="texture")

    wash(p, "E", "ring", "fan-ring", "grp", [(1.57, 0.0, K), (2.1, .006), (2.63, 0.0, K), (2.6, .32, K), (2.1, .326), (1.6, .32, K)], 6, -.53, .53, solid=False, under=1)
    wash(p, "F", "ring", "fan-ring", "grp", [(-.53, 0.0, K), (0.0, .006), (.53, 0.0, K), (.5, .32, K), (0.0, .326), (-.5, .32, K)], 8, 1.57, 2.63, solid=False, under=2)
    wash(p, "P", "ring", "fan-ring", "grp", ring(2.1, 0, [.53, .524, .534, .527, .532, .525, .53]), 6, 0.0, .32, holes=(ring(2.1, 0, [.45, .445, .454, .447, .452, .446]),), solid=False, under=2)
    spun(p, "ring", "fan-ring", "grp", [(0.0, .53), (.32, .5), (.32, .47), (0.0, .45), (0.0, .53)], (2.1, 0))
    touch(p, "E", "ring-shade", "fan-ring", "grp2", [(2.4, .06, K), (2.6, .06, K), (2.59, .27, K), (2.48, .2)], 6.1, -.4, -.3, solid=False)
    touch(p, "F", "ring-shade", "fan-ring", "grp2", [(.3, .06, K), (.5, .06, K), (.49, .27, K), (.38, .2)], 8.1, 2.5, 2.6, solid=False)
    touch(p, "P", "ring-shade", "fan-ring", "grp2", [(2.24, -.49), (2.46, -.39), (2.6, -.2), (2.625, .0), (2.56, -.14), (2.42, -.34)], 6.1, .06, .27)
    line(p, "E", "ring-guard", "fan-ring", [(1.62, .33), (2.1, .345), (2.58, .33)], 6.4, 0)
    p.dab("rotor-x", "fan", "blade", 6.2, (2.1, .08, 0), (.44, .03, .09))
    p.dab("rotor-z", "fan", "blade", 6.2, (2.1, .08, 0), (.09, .03, .44))
    pool(p, {"rotor-x", "rotor-z"})
    hide(p, (E_, F_), {"rotor-x", "rotor-z"})
    touch(p, "P", "motor", "fan-ring", "motor", ring(2.1, 0, [.1, .096, .103, .098, .101]), 6.4, .12, .27, solid=False, under=1)
    spun(p, "motor", "fan-ring", "motor", [(.12, 0.0), (.12, .1), (.27, .1), (.27, 0.0)], (2.1, 0), role="texture")
    bar(p, "bridge", "fan-ring", "zinc", {"P": 6.6}, (1.63, 2.57), (.26, .32), (-.09, .09), (-.005, 0, .005, 0), of="P", role="texture", under=1)
    s.pencil(P_, "guard-hoop", "fan-ring", ring(2.1, 0, [.3, .294, .304, .297, .302, .295]), 6.8, closed=True)


def s500(p):
    s = p.s
    s.ground(E_, "ground-ring", "ring-travel", [(1.52, 0.0), (2.15, .045), (2.8, 0.0), (2.95, -.14), (1.7, -.19)])
    s.ground(P_, "ground-ring", "ring-travel", [(2.1, -.55), (2.6, -.35), (2.66, 0.0), (2.9, -.4), (2.5, -.85)])
    s.ground(E_, "ground", "travel", [(-.3, 0.0), (.6, .05), (1.5, 0.0), (1.58, -.14), (.2, -.2)])
    s.ground(F_, "ground", "travel", [(-.9, 0.0), (0.0, .05), (.85, 0.0), (1.05, -.14), (-.6, -.2)])
    s.ground(P_, "ground", "travel", [(.5, -.74), (1.34, -.7), (1.36, 0.0), (1.6, -.4), (1.4, -1.0)])

    bar(p, "bearer-rear", "bearer-rear", "wood", {"E": 1, "P": 1}, (.12, .28), (0.0, .1), (-.7, .7), (0, .008, 0, -.008), of="E", role="texture")
    bar(p, "bearer-front", "bearer-front", "wood", {"E": 1, "F": 1, "P": 1}, (1.02, 1.18), (0.0, .1), (-.7, .7), (0, -.008, 0, .008), of="E", role="texture")
    wash(p, "E", "tower", "tower", "grp", [(0.0, .1, K), (.7, .112), (1.3, .1, K), (1.285, 1.2), (1.3, 2.184, K), (.6, 2.17), (0.0, 2.184, K), (.015, 1.1)], 3, -.65, .65, solid=False)
    wash(p, "F", "tower", "tower", "grp", [(-.65, .1, K), (.05, .112), (.65, .1, K), (.635, 1.1), (.65, 2.184, K), (-.05, 2.17), (-.65, 2.184, K), (-.635, 1.2)], 3, 0.0, 1.3, solid=False)
    wash(p, "P", "tower", "tower", "grp", [(0.0, -.65, K), (.6, -.635), (1.3, -.65, K), (1.285, .05), (1.3, .65, K), (.7, .635), (0.0, .65, K), (.015, -.05)], 3, 2.05, 2.184, holes=(ring(.65, 0, [.44, .425, .45, .43, .445]),), under=2)
    body(p, "P", "base", "tower", "grp", quad(0.0, 1.3, -.65, .65), .1, .6)
    body(p, "P", "louvre", "tower", "dark", quad(.05, 1.25, -.6, .6), .6, 1.08, role="texture")
    body(p, "P", "casing", "tower", "grp", quad(0.0, 1.3, -.65, .65), 1.08, 2.05, holes=(quad(.12, 1.18, -.53, .53),))
    body(p, "P", "eliminator", "tower", "pvc", quad(.12, 1.18, -.53, .53), 1.08, 1.9, role="texture")
    touch(p, "E", "louvre", "tower", "dark", [(.03, .6, K), (.65, .615), (1.27, .6, K), (1.27, 1.08, K), (.65, 1.065), (.03, 1.08, K)], 3.2, -.6, -.59, solid=False)
    touch(p, "F", "louvre", "tower", "dark", [(-.62, .6, K), (0.0, .615), (.62, .6, K), (.62, 1.08, K), (0.0, 1.065), (-.62, 1.08, K)], 3.2, 1.24, 1.25, solid=False)
    touch(p, "P", "eliminator", "tower", "pvc", ring(.65, 0, [.455, .45, .46, .452, .457]), 2.9, 1.08, 1.9, solid=False, under=2)
    touch(p, "E", "tower-drop", "tower", "grp2", [(.8, 1.2, K), (1.23, 1.2, K), (1.235, 1.9), (1.05, 1.55)], 3.5, -.69, -.65)
    touch(p, "F", "tower-drop", "tower", "grp2", [(.15, 1.2, K), (.58, 1.2, K), (.585, 1.9), (.4, 1.55)], 3.5, 1.3, 1.34)
    touch(p, "P", "tower-drop", "tower", "grp2", [(1.22, -.58, K), (1.225, .0), (1.12, -.35), (.7, -.58, K)], 3.5, 2.184, 2.21)
    wash(p, "E", "outlet", "tower", "zinc", quad(1.3, 1.42, .2, .44, (0, .008, 0, 0)), 5, .18, .42, role="texture", solid=False)
    wash(p, "F", "outlet", "tower", "zinc", ring(.3, .32, [.12, .11, .125, .115]), 5, 1.3, 1.42, role="texture", solid=False)
    wash(p, "P", "outlet", "tower", "zinc", quad(1.3, 1.42, .18, .42, (0, .008, 0, 0)), 5, .2, .44, role="texture", solid=False)
    pipe(p, "outlet", "tower", "zinc", 1.3, 1.42, .12, .32, .3, role="texture")

    wash(p, "E", "ring", "fan-ring", "grp", [(1.57, 0.0, K), (2.1, .01), (2.63, 0.0, K), (2.61, .32, K), (2.1, .33), (1.59, .32, K)], 6, -.53, .53, solid=False, under=1)
    wash(p, "F", "ring", "fan-ring", "grp", [(-.53, 0.0, K), (0.0, .01), (.53, 0.0, K), (.51, .32, K), (0.0, .33), (-.51, .32, K)], 8, 1.57, 2.63, solid=False, under=2)
    wash(p, "P", "ring", "fan-ring", "grp", ring(2.1, 0, [.53, .52, .535, .525, .532]), 6, 0.0, .32, holes=(ring(2.1, 0, [.4, .39, .41, .395, .405]),), solid=False, under=2)
    spun(p, "ring", "fan-ring", "grp", [(0.0, .53), (.32, .51), (.32, .4), (0.0, .4), (0.0, .53)], (2.1, 0))
    touch(p, "E", "ring-drop", "fan-ring", "grp2", [(2.35, .04, K), (2.6, .04, K), (2.59, .28, K), (2.46, .2)], 6.1, -.4, -.3, solid=False)
    touch(p, "F", "ring-drop", "fan-ring", "grp2", [(.25, .04, K), (.5, .04, K), (.49, .28, K), (.36, .2)], 8.1, 2.5, 2.6, solid=False)
    touch(p, "P", "ring-drop", "fan-ring", "grp2", [(2.25, -.5), (2.5, -.38), (2.63, -.15), (2.6, .05), (2.5, -.2), (2.36, -.37)], 6.1, .04, .28)
    p.dab("rotor", "fan", "blade", 6.2, (2.1, .1, 0), (.4, .05, .09))
    pool(p, {"rotor"})
    hide(p, (E_, F_), {"rotor"})
    touch(p, "P", "motor", "fan-ring", "motor", ring(2.1, 0, [.11, .1, .115, .105]), 6.4, .15, .3, solid=False, under=1)
    spun(p, "motor", "fan-ring", "motor", [(.15, 0.0), (.15, .11), (.3, .11), (.3, 0.0)], (2.1, 0), role="texture")


SHEETS = [
    (50, s50,
     [("An upright box of bare paper on a zinc skid frame and two greyed bearers: the dark open louvre band with four pale slats per face and bare-paper lime on each, the basin with its ochre water stain, lime crust and runs, a pale neutral shadow half with a cool blue touch and a narrow dark pool low on the shadow side, an ochre hatch with two dark latches, a blue collar with eight empty studs round the open deck hole. Beside it the flared ring on the ground with blue blades, the dark motor under two zinc bridge bars and pencil hoops.",
       "Ein aufrechter Kasten aus blankem Papier auf verzinktem Kufenrahmen und zwei vergrauten Kanthölzern: das dunkle offene Lamellenband mit vier hellen Lamellen je Seite und Kalk als blankem Papier auf jeder, die Wanne mit ockerfarbenem Wasserrand, Kalkkruste und Läufen, eine helle neutrale Schattenhälfte mit kühlem blauem Tupfer und schmaler dunkler Lache unten auf der Schattenseite, eine ockerfarbene Luke mit zwei dunklen Riegeln, ein blauer Kragen mit acht leeren Stehbolzen um die offene Decköffnung."
       " Daneben der ausgestellte Ring am Boden mit blauen Schaufeln, dem dunklen Motor unter zwei verzinkten Brückenstäben und Bleistiftreifen."),
      ("True sizes; the slats are painted 70 mm high with 48 mm of dark between them, lime and chalk runs 17 to 20 mm wide, the ring flange 25 mm high instead of 8 mm.", "Wahre Masse; die Lamellen sind 70 mm hoch gemalt mit 48 mm Dunkel dazwischen, Kalk- und Kreideläufe 17 bis 20 mm breit, der Ringflansch 25 mm hoch statt 8 mm."),
      ("Slats are line-less brush strokes; the guard is three pencil hoops and two rods; panel joints and ring ribs are a few open pencil strokes.", "Lamellen sind Pinselstriche ohne Linie; das Schutzgitter sind drei Bleistiftreifen und zwei Stäbe; Plattenstösse und Ringrippen sind wenige offene Bleistiftstriche."),
      ("Spray header and laterals inside, fill supports, type plate, ring bolts, rear cross member in the drawing.", "Sprührohr und Verteilrohre im Innern, Füllkörperauflager, Typenschild, Ringschrauben, hinterer Querträger in der Zeichnung.")],
     [("Hollow throughout: basin with walls, floor and dark silt, an open louvre band of sixteen sloping slats between four posts, the casing as a shell under a deck with a round hole down to the dark eliminator, the collar a turned blue ring, the fan ring a turned open shell with blades, motor, bridge bars and wire hoops.",
       "Durchgehend hohl: Wanne mit Wänden, Boden und dunklem Schlamm, ein offenes Lamellenband aus sechzehn geneigten Lamellen zwischen vier Pfosten, das Gehäuse als Schale unter einem Deck mit runder Öffnung bis auf den dunklen Tropfenabscheider, der Kragen ein gedrehter blauer Ring, der Lüfterring eine gedrehte offene Schale mit Schaufeln, Motor, Brückenstäben und Drahtreifen."),
      ("The shadow halves stand 6 mm proud, the blue touches 12 mm, cut from the outline of the glaze; slats 14 mm thick, wires 10 mm, hatch 18 mm proud.", "Die Schattenhälften stehen 6 mm vor, die blauen Tupfer 12 mm, aus dem Umriss der Lasur geschnitten; Lamellen 14 mm dick, Drähte 10 mm, Luke 18 mm vorstehend."),
      ("Fill and eliminator are plain dark blocks; blades are flat soft bodies without pitch.", "Füllkörper und Abscheider sind schlichte dunkle Blöcke; die Schaufeln sind flache weiche Körper ohne Anstellung."),
      ("Ground washes, lime, chalk and dirt runs (paint on the surface), spray header inside, fill supports.", "Bodenlavierungen, Kalk-, Kreide- und Schmutzläufe (Farbe auf der Fläche), Sprührohr im Innern, Füllkörperauflager.")]),
    (100, s100,
     [("The same box with fewer strokes: three wider slats per face over the dark band, lime on two of them, one ochre stain with a lime crust on the basin, the neutral shadow half with one blue touch and one dark pool on the casing, the ochre hatch, the blue collar, the ring with blue blades under one bridge and two pencil hoops.",
       "Derselbe Kasten mit weniger Strichen: drei breitere Lamellen je Seite über dem dunklen Band, Kalk auf zweien, ein ockerfarbener Rand mit Kalkkruste an der Wanne, die neutrale Schattenhälfte mit einem blauen Tupfer und einer dunklen Lache am Gehäuse, die ockerfarbene Luke, der blaue Kragen, der Ring mit blauen Schaufeln unter einer Brücke und zwei Bleistiftreifen."),
      ("Slats painted 92 mm high, chalk runs 34 mm wide, collar 40 mm high, overflow 70 mm, ring flange 35 mm.", "Lamellen 92 mm hoch gemalt, Kreideläufe 34 mm breit, Kragen 40 mm hoch, Überlauf 70 mm, Ringflansch 35 mm."),
      ("Skids and cross member are one zinc wash in the front view; spray stub and cap are one dark stroke; the two bridge bars are one bar of 180 mm.", "Kufen und Querträger sind in der Vorderansicht eine Zinklavierung; Sprühstutzen und Kappe sind ein dunkler Strich; die zwei Brückenstäbe sind ein Stab von 180 mm."),
      ("Studs, latches, make-up stub, terminal box, panel joints, ring ribs, lime runs.", "Stehbolzen, Riegel, Nachspeisestutzen, Klemmenkasten, Plattenstösse, Ringrippen, Kalkläufe.")],
     [("Hollow basin, open band of twelve slats between four posts, casing shell under the deck with its round hole, turned collar and turned open ring with four blades, motor, one bridge and three wire hoops.", "Hohle Wanne, offenes Band aus zwölf Lamellen zwischen vier Pfosten, Gehäuseschale unter dem Deck mit runder Öffnung, gedrehter Kragen und gedrehter offener Ring mit vier Schaufeln, Motor, einer Brücke und drei Drahtreifen."),
      ("Second touches 12 mm proud; slats 20 mm thick and 200 mm deep, wires 12 mm, hatch 20 mm proud.", "Zweite Tupfer 12 mm vorstehend; Lamellen 20 mm dick und 200 mm tief, Drähte 12 mm, Luke 20 mm vorstehend."),
      ("The frame is two skids and one front beam; fill and eliminator are blocks.", "Der Rahmen besteht aus zwei Kufen und einem vorderen Balken; Füllkörper und Abscheider sind Blöcke."),
      ("Ground washes, lime and chalk, studs, latches, make-up stub, terminal box, rear cross member.", "Bodenlavierungen, Kalk und Kreide, Stehbolzen, Riegel, Nachspeisestutzen, Klemmenkasten, hinterer Querträger.")]),
    (200, s200,
     [("One wash per mass: basin, posts, casing, outlet and ring carry the pencil; bearers, skid, collar and the other stubs are line-less touches. The band stays dark with two pale slats per face and one stroke of lime, the water line of the basin is one ochre stain; one blue touch on casing, basin and ring, an ochre spot for the hatch, a green dot of moss on the deck.",
       "Eine Lavierung je Masse: Wanne, Pfosten, Gehäuse, Ablauf und Ring tragen den Bleistift; Kanthölzer, Kufe, Kragen und die übrigen Stutzen sind Tupfer ohne Linie. Das Band bleibt dunkel mit zwei hellen Lamellen je Seite und einem Strich Kalk, der Wasserrand der Wanne ist ein ockerfarbener Fleck; je ein blauer Tupfer auf Gehäuse, Wanne und Ring, ein ockerfarbener Fleck für die Luke, ein grüner Punkt Moos auf dem Deck."),
      ("Slats painted 120 mm high, collar 60 mm, spray stub 110 mm, overflow 80 mm; the outlet is one dark stroke of blank and stub.", "Lamellen 120 mm hoch gemalt, Kragen 60 mm, Sprühstutzen 110 mm, Überlauf 80 mm; der Ablauf ist ein dunkler Strich aus Blindflansch und Stutzen."),
      ("The fan is a blue cross of two strokes; the guard is one pencil hoop in the plan and one arc in the elevation.", "Der Lüfter ist ein blaues Kreuz aus zwei Strichen; das Schutzgitter ist ein Bleistiftreif im Grundriss und ein Bogen in der Ansicht."),
      ("Lugs, studs, latches, chalk runs, dirt runs, cross members.", "Ösen, Stehbolzen, Riegel, Kreideläufe, Schmutzläufe, Querträger.")],
     [("Still hollow: basin with a dark floor, open band of eight slats between four posts, casing shell, deck with round hole over the dark eliminator, collar, open ring with a cross of two blades, motor and bridge.", "Weiterhin hohl: Wanne mit dunklem Boden, offenes Band aus acht Lamellen zwischen vier Pfosten, Gehäuseschale, Deck mit runder Öffnung über dem dunklen Abscheider, Kragen, offener Ring mit einem Kreuz aus zwei Schaufeln, Motor und Brücke."),
      ("Second touches 20 mm proud, hatch 30 mm; slats 30 mm thick, walls 60 to 80 mm, skids 80 mm.", "Zweite Tupfer 20 mm vorstehend, Luke 30 mm; Lamellen 30 mm dick, Wände 60 bis 80 mm, Kufen 80 mm."),
      ("Collar 60 mm high; ring shell without flange.", "Kragen 60 mm hoch; Ringschale ohne Flansch."),
      ("Ground washes, lime, guard wires, cross members, lugs.", "Bodenlavierungen, Kalk, Schutzgitterdrähte, Querträger, Ösen.")]),
    (500, s500,
     [("A paper blot with a dark belt: the tower carries the pencil, the louvre band is one dark stroke across it, one blue drop sits above it on the right; the ring is a second small paper figure beside it with a blue rotor stroke and a dark motor dot, the bearers two grey dashes.",
       "Ein Papierfleck mit dunklem Gürtel: der Turm trägt den Bleistift, das Lamellenband ist ein dunkler Strich quer darüber, ein blauer Tropfen sitzt rechts darüber; der Ring ist eine zweite kleine Papierfigur daneben mit blauem Rotorstrich und dunklem Motorpunkt, die Kanthölzer zwei graue Striche."),
      ("Bearers painted 160 mm wide, outlet 240 mm, ring wall 130 mm, rotor 180 mm wide; skids, basin, collar and casing are one wash.", "Kanthölzer 160 mm breit gemalt, Ablauf 240 mm, Ringwand 130 mm, Rotor 180 mm breit; Kufen, Wanne, Kragen und Gehäuse sind eine Lavierung."),
      ("The rotor stroke stands for blades and bridge so that the fan keeps a figure of its own when it turns.", "Der Rotorstrich steht für Schaufeln und Brücke, damit der Lüfter beim Drehen eine eigene Figur behält."),
      ("Spray stub, overflow, hatch, slats, posts, guard, all traces of use but the dark band.", "Sprühstutzen, Überlauf, Luke, Lamellen, Pfosten, Schutzgitter, alle Gebrauchsspuren ausser dem dunklen Band.")],
     [("Three stacked masses: pale base, recessed dark band, casing shell under a deck with a round hole over a dark floor; the ring an open turned shell with one rotor body and the motor.", "Drei gestapelte Massen: heller Sockel, zurückgesetztes dunkles Band, Gehäuseschale unter einem Deck mit runder Öffnung über dunklem Boden; der Ring eine offene gedrehte Schale mit einem Rotorkörper und dem Motor."),
      ("Drops 40 mm proud; band recessed 50 mm; deck 150 mm thick, walls 120 mm, ring wall 110 to 130 mm.", "Tropfen 40 mm vorstehend; Band 50 mm zurückgesetzt; Deck 150 mm dick, Wände 120 mm, Ringwand 110 bis 130 mm."),
      ("The collar is part of the thick deck; the band is a solid dark core.", "Der Kragen ist Teil des dicken Decks; das Band ist ein massiver dunkler Kern."),
      ("Ground washes, stubs but the outlet, bridge, skids as separate bodies.", "Bodenlavierungen, Stutzen ausser dem Ablauf, Brücke, Kufen als eigene Körper.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
    print(scale, {view: len(shapes) for view, shapes in page.s.views.items()}, len(page.solids), page.s.ruler[str(scale)])
