"""☀️ Reclaimed photovoltaic module pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: a grey aluminium stack dragged with dark joints between sienna board corners, green straps round it, and one loose module on top, ochre-yellowed on its back and a mosaic of blue cells on its face. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, spline, text, stroke, slab, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-pv-module-pallet", "yard"
AL, SG, CE, BS, PO, SW, BO, PET = "aluminium-anodised", "solar-glass", "cell-encapsulant", "backsheet-yellowed", "box-polymer", "pallet-softwood", "solid-board", "pet-strap"
INK = {"alu": (AL, "neutral-tint-pale", .85), "cool": (AL, "shadow-blue", .7), "joint": (AL, "neutral-tint", .6), "bare": (AL, "paper", .95), "foot": (AL, "neutral-tint", .55),
       "pane": (SG, "paper", .95), "glass": (SG, "ultramarine-pale", .9), "deep": (SG, "ultramarine", .68), "dirt": (SG, "burnt-sienna-pale", .95),
       "cell": (CE, "ultramarine-pale", .95), "cell2": (CE, "ultramarine", .68),
       "back": (BS, "yellow-ochre-pale", .9), "back2": (BS, "yellow-ochre", .68), "back3": (BS, "burnt-sienna", .5), "hide": (BS, "paper", .95),
       "box": (PO, "neutral-tint", .55), "box2": (PO, "sepia", .5),
       "wood": (SW, "burnt-sienna-pale", .9), "wood2": (SW, "burnt-sienna", .65), "grey": (SW, "neutral-tint-pale", .85), "grey2": (SW, "neutral-tint", .6),
       "card": (BO, "burnt-sienna-pale", .95), "card2": (BO, "burnt-sienna", .6), "scuff": (BO, "paper", .95), "strap": (PET, "sap-green", .75)}
NOTES = text("Twenty-five reclaimed photovoltaic modules on a pallet, painted wet: the strapped frames are one pale neutral wash with their joints dragged over it, cool shadow-blue pooling low on the right, the board corners and the pallet blocks warm sienna, the straps single sap-green strokes. The loose top module shows a yellowed ochre back with two browned patches and, turned to the sun, a mosaic of ultramarine cells on bare paper with a dirt band along the eave.",
             "Fünfundzwanzig gebrauchte Photovoltaikmodule auf einer Palette, nass gemalt: die umreiften Rahmen sind eine blasse neutrale Lavierung mit darübergezogenen Fugen, unten rechts sammelt sich kühles Schattenblau, Kantenschutz und Palettenklötze sind warmes Siena, die Bänder einzelne Striche in Saftgrün."
             " Das lose oberste Modul zeigt eine ockergelb vergilbte Rückseite mit zwei gebräunten Flecken und, zur Sonne gedreht, ein Mosaik ultramarinblauer Zellen auf blankem Papier mit einem Schmutzband an der Traufe.")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def drag(a, b, y, w, bow=0.0):
    """🖌️ One dragged brush line from a to b at height y: full at the start, running out in a point."""
    return [(a, y + w * .32, K), (a + (b - a) * .2, y + w * .5 - bow * .6), (a + (b - a) * .6, y + w * .3 + bow), (b, y + bow * .4, K), (a + (b - a) * .64, y - w * .24 + bow), (a + (b - a) * .24, y - w * .46 - bow * .6), (a, y - w * .4, K)]


def upright(ring_):
    """↕️ The same line dragged the other way."""
    return [(q[1], q[0], *q[2:]) for q in ring_]


def ribbon(points, w):
    """➰ The closed contour of a bent brush line of width w through placed points."""
    left, right = [], []
    for i, (x, y) in enumerate(points):
        a, b = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = (dx * dx + dy * dy) ** .5
        end = (K,) if i in (0, len(points) - 1) else ()
        left.append((x - dy / length * w / 2, y + dx / length * w / 2, *end))
        right.append((x + dy / length * w / 2, y - dx / length * w / 2, *end))
    return left + right[::-1]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, count = [], len(points)
    for i in range(count):
        a, b, c, d = (points[(i + k) % count] for k in (-1, 0, 1, 2))
        out.append(tuple(b[:2]))
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def lay(p, view, id, bone, ink, z, *rings, role="texture"):
    """💧 One brush load of one or several patches in a view, in rest metres of the paper; `role="body"` gives it the pencil."""
    _, swatch, tone = INK[ink]
    d = "".join(spline(p.s._local(view, bone, [q[:2] for q in ring_]), True, {i for i, q in enumerate(ring_) if len(q) > 2}) for ring_ in rings)
    p.s._add(view, {"id": id, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": d})


def face(p, views, id, bone, ink, z, v0, v1, *rings, role="texture"):
    """🔄 A wash on the loose module (u from the ridge, w to the left) swept through its true depth v0 to v1, so that it turns over with its bone in front and plan."""
    _, swatch, tone = INK[ink]
    d = "".join(spline([q[:2] for q in ring_], True, {i for i, q in enumerate(ring_) if len(q) > 2}) for ring_ in rings)
    for view in views:
        p.s._add(view, {"id": id, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": "v", "z0": n(v0), "z1": n(v1)}})


def line(p, view, id, bone, z, *points):
    """✏️ An open pencil stroke of 0.14 mm."""
    p.s.pencil(view, id, bone, list(points), z)
    p.s.views[view][-1]["penMm"] = .14


def box(p, id, bone, ink, x, y, z, round=.004, role="body", **extra):
    """🧱 A softened block between world extents (low, high) ahead, up and left."""
    material, swatch, tone = INK[ink]
    a, b = p.local(bone, (x[0], y[0], z[0])), p.local(bone, (x[1], y[1], z[1]))
    p.add(slab(id, bone, material, swatch, [abs(b[k] - a[k]) for k in range(3)], [(a[k] + b[k]) / 2 for k in range(3)], role=role, tone=tone, round=round, **extra))


def plate(p, id, bone, ink, v0, v1, outline, role="texture", hole=None, **extra):
    """🪟 A thin body of the model cut from an outline (u, w) of a lying bone between two depths v."""
    material, swatch, tone = INK[ink]
    p.add(cut(id, bone, material, swatch, [(q[1], q[0]) for q in smooth(outline)], "zx", v0, v1, role=role, tone=tone, holes=[[[q[1], q[0]] for q in smooth(hole)]] if hole else None, **extra))


def flank(p, view, id, bone, ink, lo, hi, outline, role="texture"):
    """🌘 A second touch on an upright face of the pallet load, cut from its painted outline between two world depths (elevation: z, front: x)."""
    material, swatch, tone = INK[ink]
    ox, oy, _ = p.s.bones[bone]["frame"]["o"]
    if view == E_: p.add(cut(id, bone, material, swatch, [(a - ox, b - oy) for a, b in smooth(outline)], "xy", lo, hi, role=role, tone=tone))
    else: p.add(cut(id, bone, material, swatch, [(b - oy, a) for a, b in smooth(outline)], "yz", lo - ox, hi - ox, role=role, tone=tone))


def run(p, id, bone, ink, r, *points, role="body"):
    """〰️ A bent round line of the model as short brush strokes through points (u, v, w)."""
    material, swatch, tone = INK[ink]
    for k, (a, b) in enumerate(zip(points, points[1:])):
        p.add(stroke(f"{id}-{k + 1}", bone, material, swatch, a, b, r, r, role=role, tone=tone))


def cells(rows, u, w, du, dw, hu, hw, wobble):
    """🟦 Two brush loads of cells, pale and deep, from a hand-painted map: one line per cell row from the ridge, one letter per cell."""
    pale, deep = [], []
    for i, row in enumerate(rows):
        for j, letter in enumerate(row):
            a, b = wobble[(i * 5 + j * 3) % len(wobble)], wobble[(i * 2 + j * 7 + 3) % len(wobble)]
            cu, cw = u + i * du + a * .4, w + j * dw + b * .4
            (deep if letter == "o" else pale).append([(cu - hu + a, cw - hw, K), (cu + hu, cw - hw + b, K), (cu + hu - b, cw + hw, K), (cu - hu, cw + hw - a, K)])
    return pale, deep


def mosaic(p, id, bone, u, w, du, dw, hu, hw, v0, v1, rows):
    """🧊 The cells of the model, one repeated tile per run of equal cells in a row."""
    for i, row in enumerate(rows):
        j = 0
        while j < len(row):
            k = j
            while k < len(row) and row[k] == row[j]: k += 1
            ink = "cell2" if row[j] == "o" else "cell"
            material, swatch, tone = INK[ink]
            extra = {"repeat": {"count": k - j, "translation": [0, 0, dw]}} if k - j > 1 else {}
            p.add(slab(f"{id}-{i + 1}-{j + 1}", bone, material, swatch, [2 * hu, v1 - v0, 2 * hw], [u + i * du, (v0 + v1) / 2, w + j * dw], role="texture" if ink == "cell2" else "body", tone=tone, **extra))
            j = k


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.12, 0.0), (.4, .008), (1.1, .002), (1.86, .004), (1.92, -.018), (1.2, -.03), (.4, -.026), (-.08, -.02)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (-.1, .008), (.4, .002), (.66, .004), (.7, -.018), (.2, -.03), (-.3, -.026), (-.57, -.02)])
    s.ground(P_, "ground", ROOT, [(.1, -.51), (.8, -.515), (1.71, -.51), (1.715, 0.0), (1.71, .4), (1.78, .3), (1.8, -.2), (1.78, -.55), (1.3, -.6), (.6, -.585), (.16, -.56)])
    pallet50(p)
    stack50(p)
    module50(p)


def pallet50(p):
    blocks = [(0.0, .145), (.7775, .9225), (1.555, 1.7)]
    lay(p, E_, "blocks", "pallet", "wood", 1, quad(0.0, .145, .02, .102, (0, .002, 0, .002)), quad(.778, .921, .02, .102, (0, -.002, 0, -.003)), quad(1.555, 1.7, .02, .102, (0, 0, 0, .003)), role="body")
    lay(p, E_, "block-touch", "pallet", "wood2", 1.1, [(.09, .028), (.138, .027, K), (.137, .094, K), (.115, .08), (.1, .05)], [(.84, .027), (.914, .028, K), (.912, .093, K), (.88, .088), (.868, .05)], [(1.61, .028), (1.692, .027, K), (1.691, .094, K), (1.65, .086), (1.632, .05)])
    lay(p, E_, "skid", "pallet", "grey", 1.2, [(0.0, 0.0, K), (.6, .002), (1.2, 0.0), (1.7, .001, K), (1.699, .022, K), (1.1, .024), (.5, .021), (.001, .023, K)], role="body")
    lay(p, E_, "deck", "pallet", "grey", 1.3, [(0.0, .1, K), (.5, .102), (1.2, .099), (1.7, .1, K), (1.7, .144, K), (1.0, .143), (.4, .145), (0.0, .143, K)], role="body")
    lay(p, E_, "deck-touch", "pallet", "grey2", 1.4, drag(1.692, .74, .112, .017))
    lay(p, E_, "deck-warm", "pallet", "wood", 1.4, [(.03, .126), (.2, .124), (.34, .128), (.3, .141), (.12, .142), (.035, .139)])
    line(p, E_, "deck-joint", "pallet", 1.5, (.02, .122), (.5, .12), (1.0, .1225), (1.68, .121))
    lay(p, F_, "blocks", "pallet", "wood", 1, quad(-.505, -.405, 0.0, .102, (.001, .002, 0, 0)), quad(-.05, .05, 0.0, .102, (0, -.002, 0, .002)), quad(.405, .505, 0.0, .102, (.001, 0, 0, -.002)), role="body")
    lay(p, F_, "block-touch", "pallet", "wood2", 1.1, [(-.44, .028), (-.413, .027, K), (-.413, .094, K), (-.43, .075)], [(0.0, .028), (.043, .027, K), (.042, .094, K), (.018, .078)], [(.44, .027), (.497, .028, K), (.496, .094, K), (.468, .084), (.455, .05)])
    lay(p, F_, "cross", "pallet", "grey", 1.2, [(-.505, .1, K), (0.0, .102), (.505, .1, K), (.504, .122, K), (.1, .121), (-.505, .123, K)], role="body")
    lay(p, F_, "deck", "pallet", "grey", 1.3, *(quad(z - .05, z + .05, .121, .144, (0, 0, b, 0)) for z, b in ((-.455, .001), (-.303, -.001), (-.152, .001), (0.0, 0.0), (.152, -.001), (.303, .001), (.455, 0.0))), role="body")
    lay(p, F_, "deck-touch", "pallet", "grey2", 1.4, [(.262, .125), (.346, .125, K), (.346, .14, K), (.29, .138)], [(.42, .125), (.498, .125, K), (.498, .14, K), (.44, .139)], drag(.498, .02, .111, .016))
    line(p, F_, "skid-joint", "pallet", 1.5, (-.5, .022), (-.45, .0235), (-.41, .022))
    lay(p, P_, "cross", "pallet", "grey2", 1, *(quad(a, b, -.505, .505, (0, .002, 0, -.002)) for a, b in blocks))
    lay(p, P_, "deck", "pallet", "grey", 1.1, *(quad(0.0, 1.7, z - .05, z + .05, (b, 0, -b, 0)) for z, b in ((-.455, .001), (-.303, -.001), (-.152, .001), (0.0, 0.0), (.152, -.001), (.303, .001), (.455, 0.0))), role="body")
    for name, z in (("right", -.455), ("centre", 0.0), ("left", .455)):
        box(p, f"skid-{name}", "pallet", "grey", (0.0, 1.7), (0.0, .022), (z - .05, z + .05))
        box(p, f"blocks-{name}", "pallet", "wood", (.002, .143), (.02, .102), (z - .048, z + .048), .008, repeat={"count": 3, "translation": [.7775, 0, 0]})
    box(p, "cross-boards", "pallet", "grey", (0.0, .145), (.1, .122), (-.505, .505), repeat={"count": 3, "translation": [.7775, 0, 0]})
    box(p, "deck-boards", "pallet", "grey", (0.0, 1.7), (.122, .144), (-.505, -.405), repeat={"count": 7, "translation": [0, 0, .15167]})
    for k, outline in enumerate(([(.06, .028), (.137, .028, K), (.137, .094, K), (.1, .085)], [(.84, .028), (.914, .028, K), (.913, .093, K), (.872, .08)], [(1.61, .028), (1.692, .028, K), (1.691, .094, K), (1.64, .08)])):
        flank(p, E_, f"block-touch-{k + 1}", "pallet", "wood2", -.507, -.49, outline)
    for k, outline in enumerate(([(-.45, .028), (-.41, .028, K), (-.41, .094, K), (-.44, .08)], [(0.0, .028), (.044, .028, K), (.043, .094, K), (.012, .08)], [(.44, .028), (.498, .028, K), (.497, .094, K), (.455, .08)])):
        flank(p, F_, f"block-face-{k + 1}", "pallet", "wood2", 1.69, 1.704, outline)
    flank(p, E_, "deck-touch", "pallet", "grey2", -.507, -.495, drag(1.692, .74, .112, .017))


def stack50(p):
    lay(p, E_, "stack", "stock", "alu", 2, [(.076, .144, K), (.5, .146), (1.1, .144), (1.625, .145, K), (1.623, .6), (1.626, 1.104, K), (1.0, 1.102), (.5, 1.105), (.077, 1.103, K), (.079, .7)], role="body")
    lay(p, E_, "stack-cool", "stock", "cool", 2.1, [(.62, .152), (1.1, .15), (1.616, .152, K), (1.615, .5), (1.612, .84), (1.585, .93), (1.545, .84), (1.5, .66), (1.36, .53), (1.2, .47), (1.04, .33), (.8, .25), (.66, .2)])
    lay(p, E_, "stack-pool", "stock", "cool", 2.15, [(1.15, .154), (1.4, .152), (1.614, .154, K), (1.613, .4), (1.6, .58), (1.55, .53), (1.5, .37), (1.36, .29), (1.2, .22)])
    lay(p, E_, "stack-light", "stock", "bare", 2.2, drag(.09, .7, 1.084, .024, .001), drag(.09, .5, 1.044, .022), drag(.09, .82, .964, .023, -.001), drag(.09, .4, .884, .022), drag(.09, .32, .764, .021))
    lay(p, E_, "stack-joints", "stock", "joint", 2.3, *(drag(a, b, .144 + .04 * k, w, c) for k, a, b, w, c in (
        (1, 1.61, .3, .013, .001), (2, 1.614, .1, .014, 0), (3, 1.612, .22, .013, -.001), (4, .09, 1.6, .012, .001), (5, 1.614, .14, .014, 0), (6, 1.61, .42, .013, .001), (7, .088, 1.612, .012, -.001), (8, 1.613, .2, .014, .001),
        (9, 1.612, .1, .012, 0), (10, .09, 1.58, .011, .001), (11, 1.614, .36, .013, -.001), (12, 1.61, .1, .012, .001), (13, 1.612, .24, .012, 0), (14, .09, 1.61, .011, -.001), (15, 1.614, .5, .012, .001), (16, 1.612, .12, .012, 0),
        (17, .09, 1.5, .011, .001), (18, 1.612, .3, .012, -.001), (19, 1.61, .1, .011, 0), (20, .092, 1.44, .011, .001), (21, 1.612, .56, .012, 0), (22, 1.61, .1, .011, -.001), (23, .1, 1.4, .011, .001))))
    lay(p, E_, "corner-rear", "protectors", "card", 2.5, quad(.016, .077, .144, 1.104, (0, .002, 0, .002)), role="body")
    lay(p, E_, "corner-front", "protectors", "card", 2.5, quad(1.623, 1.684, .144, 1.104, (0, -.002, 0, -.002)), role="body")
    lay(p, E_, "corner-touch", "protectors", "card2", 2.6, upright(drag(.16, .56, .058, .022, .002)), [(1.655, .154), (1.677, .153, K), (1.676, .6), (1.678, .98, K), (1.664, .8), (1.662, .5), (1.65, .3)])
    lay(p, E_, "corner-scuffs", "protectors", "scuff", 2.65, [(.02, .3), (.045, .315), (.04, .345), (.02, .35)], [(.03, .55), (.058, .57), (.05, .596), (.028, .59)], [(.02, .9), (.04, .915), (.036, .96), (.02, .95)], [(1.632, .34), (1.656, .36), (1.648, .39), (1.63, .38)], [(1.65, .6), (1.679, .61), (1.678, .65), (1.655, .636)], [(1.63, .94), (1.65, .95), (1.646, .98), (1.63, .975)])
    line(p, E_, "scuff-rear", "protectors", 2.7, (.024, .87), (.043, .91), (.038, .96))
    line(p, E_, "scuff-front", "protectors", 2.7, (1.632, .32), (1.659, .36), (1.65, .4))
    lay(p, E_, "strap-rear", "straps", "strap", 2.8, [(.366, .121, K), (.384, .121, K), (.385, .5), (.383, .8), (.385, 1.106, K), (.366, 1.106, K), (.365, .7), (.367, .4)])
    lay(p, E_, "strap-front", "straps", "strap", 2.8, [(1.316, .121, K), (1.334, .121, K), (1.333, .4), (1.335, .8), (1.334, 1.106, K), (1.315, 1.106, K), (1.317, .7), (1.315, .4)])
    lay(p, E_, "girth", "straps", "strap", 2.85, [(.015, .641, K), (.5, .639), (1.1, .642), (1.685, .64, K), (1.685, .659, K), (1.1, .66), (.5, .658), (.015, .66, K)])
    lay(p, F_, "stack", "stock", "alu", 2, [(-.444, .144, K), (0.0, .146), (.444, .144, K), (.446, .6), (.444, 1.104, K), (.1, 1.102), (-.443, 1.104, K), (-.445, .7)], role="body")
    lay(p, F_, "stack-cool", "stock", "cool", 2.1, [(-.12, .152), (.2, .15), (.436, .152, K), (.437, .5), (.432, .82), (.41, .89), (.375, .78), (.34, .6), (.23, .46), (.08, .37), (-.02, .25), (-.1, .2)])
    lay(p, F_, "stack-pool", "stock", "cool", 2.15, [(.12, .154), (.3, .152), (.434, .154, K), (.433, .4), (.42, .54), (.38, .48), (.33, .33), (.22, .25), (.14, .2)])
    lay(p, F_, "stack-light", "stock", "bare", 2.2, drag(-.436, -.05, 1.084, .024), drag(-.436, -.2, 1.004, .022, .001), drag(-.436, -.12, .924, .023), drag(-.436, -.28, .804, .021))
    lay(p, F_, "stack-joints", "stock", "joint", 2.3, *(drag(a, b, .144 + .04 * k, w, c) for k, a, b, w, c in (
        (1, .434, -.3, .013, .001), (2, .436, -.43, .014, 0), (3, -.434, .43, .013, -.001), (4, .434, -.38, .012, .001), (5, .436, -.24, .014, 0), (6, .434, -.43, .013, .001), (7, -.436, .42, .012, -.001), (8, .435, -.36, .014, 0),
        (9, .434, -.43, .012, 0), (10, .435, -.2, .011, .001), (11, -.434, .43, .013, 0), (12, .434, -.42, .012, 0), (13, .434, -.3, .012, 0), (14, -.436, .4, .011, -.001), (15, .436, -.12, .012, .001), (16, .434, -.42, .012, 0),
        (17, -.436, .36, .011, .001), (18, .434, -.34, .012, 0), (19, .434, -.43, .011, 0), (20, -.434, .3, .011, .001), (21, .434, -.1, .012, 0), (22, .434, -.42, .011, 0), (23, -.43, .34, .011, .001))))
    lay(p, F_, "corner-right", "protectors", "card", 2.5, quad(-.504, -.443, .144, 1.104, (0, .002, 0, .002)), role="body")
    lay(p, F_, "corner-left", "protectors", "card", 2.5, quad(.443, .504, .144, 1.104, (0, -.002, 0, -.002)), role="body")
    lay(p, F_, "corner-touch", "protectors", "card2", 2.6, upright(drag(.16, .5, -.458, .02, .001)), [(.472, .154), (.497, .153, K), (.496, .6), (.498, 1.0, K), (.484, .8), (.482, .5), (.468, .3)])
    lay(p, F_, "corner-scuffs", "protectors", "scuff", 2.65, [(-.5, .3), (-.475, .315), (-.48, .345), (-.5, .35)], [(-.47, .76), (-.45, .78), (-.455, .81), (-.474, .8)], [(.45, .4), (.476, .42), (.468, .45), (.45, .44)], [(.46, .9), (.482, .91), (.48, .95), (.458, .94)])
    line(p, F_, "scuff-left", "protectors", 2.7, (.45, .38), (.479, .42), (.47, .46))
    lay(p, F_, "girth", "straps", "strap", 2.85, [(-.505, .641, K), (0.0, .639), (.505, .641, K), (.505, .66, K), (.1, .658), (-.505, .66, K)])
    top = ["......", "......", "...o..", "o.....", "oo..o.", "o.o...", "ooo...", "oo.o.o", "oooo..", "ooooo."]
    lay(p, P_, "stack", "stock", "alu", 2, quad(.025, 1.675, -.495, .495, (.002, -.002, -.002, .002)), role="body")
    lay(p, P_, "stack-pane", "stock", "pane", 2.1, quad(.04, 1.66, -.482, .482, (.001, 0, -.001, 0)))
    pale, deep = cells(top, .1345, -.3975, .159, .159, .07, .07, (.002, -.003, .001, .004, -.002, .003, -.001))
    lay(p, P_, "stack-cells", "stock", "cell", 2.2, *pale)
    lay(p, P_, "stack-cells-deep", "stock", "cell2", 2.2, *deep)
    for name, x, z, sx, sz in (("rear-right", .016, -.504, 1, 1), ("rear-left", .016, .504, 1, -1), ("front-right", 1.684, -.504, -1, 1), ("front-left", 1.684, .504, -1, -1)):
        lay(p, P_, f"corner-{name}", "protectors", "card", 2.5, [(x, z, K), (x + sx * .061, z, K), (x + sx * .061, z + sz * .012, K), (x + sx * .012, z + sz * .012, K), (x + sx * .012, z + sz * .061, K), (x, z + sz * .061, K)], role="body")
        a, b, c, d = sorted((x, x + sx * .008)), sorted((z, z + sz * .061)), sorted((x, x + sx * .061)), sorted((z, z + sz * .008))
        box(p, f"corner-{name}-end", "protectors", "card", a, (.144, 1.104), b, .002)
        box(p, f"corner-{name}-side", "protectors", "card", c, (.144, 1.104), d, .002)
    lay(p, P_, "strap-tops", "straps", "strap", 2.6, quad(.366, .384, -.505, .505, (0, .001, 0, -.001)), quad(1.316, 1.334, -.505, .505, (0, -.001, 0, .001)))
    box(p, "stack-core", "stock", "joint", (.037, 1.663), (.144, 1.07), (-.483, .483), .002)
    for k, (y, count, dx, dz) in enumerate(((.1455, 5, 0, .001), (.3455, 4, -.002, -.001), (.5055, 6, .002, 0), (.7455, 4, 0, .002), (.9055, 4, -.001, -.002))):
        box(p, f"frames-{k + 1}", "stock", "alu", (.026 + dx, 1.674 + dx), (y, y + .029), (-.493 + dz, .493 + dz), .003, repeat={"count": count, "translation": [0, .04, 0]})
    plate(p, "top-frame", "stock", "alu", .921, .96, quad(0.0, 1.65, -.495, .495), role="body", hole=quad(.013, 1.637, -.482, .482))
    plate(p, "top-pane", "stock", "pane", .93, .954, quad(.012, 1.638, -.483, .483), role="body")
    mosaic(p, "top-cell", "stock", .1095, -.3975, .159, .159, .07, .07, .953, .957, top)
    for k, (a, b, c) in enumerate(((.62, -.12, .1), (.7, -.08, .06), (.94, 0.0, .18), (1.04, .07, .3), (1.1, .16, .34), (1.2, .2, .5), (1.32, .26, .62), (1.38, .27, .8), (1.42, .31, .9), (1.45, .33, 1.04), (1.5, .36, 1.2), (1.52, .385, 1.3))):
        y = .1475 + .04 * k
        box(p, f"cool-right-{k + 1}", "stock", "cool", (a, 1.618), (y, y + .025), (-.499, -.49), .002, role="texture")
        box(p, f"cool-front-{k + 1}", "stock", "cool", (1.67, 1.679), (y, y + .025), (b, .44), .002, role="texture")
        box(p, f"cool-left-{k + 1}", "stock", "cool", (.08, 1.6 - c), (y, y + .025), (.49, .499), .002, role="texture")
    flank(p, E_, "corner-front-touch", "protectors", "card2", -.506, -.5, [(1.655, .154), (1.679, .153, K), (1.679, .62, K), (1.679, .98, K), (1.664, .8), (1.662, .5), (1.65, .3)])
    flank(p, E_, "corner-rear-touch", "protectors", "card2", -.506, -.5, upright(drag(.16, .56, .058, .022, .002)))
    flank(p, F_, "corner-left-touch", "protectors", "card2", 1.68, 1.687, [(.472, .154), (.499, .153, K), (.499, .6, K), (.499, 1.0, K), (.484, .8), (.482, .5), (.468, .3)])
    flank(p, F_, "corner-right-touch", "protectors", "card2", 1.68, 1.687, upright(drag(.16, .5, -.458, .02, .001)))
    for name, x in (("rear", .375), ("front", 1.325)):
        for side, z in (("right", (-.507, -.503)), ("left", (.503, .507))):
            box(p, f"strap-{name}-{side}", "straps", "strap", (x - .009, x + .009), (.121, 1.106), z, 0)
        box(p, f"strap-{name}-top", "straps", "strap", (x - .009, x + .009), (1.1035, 1.106), (-.505, .505), 0)
    for side, z in (("right", (-.5055, -.502)), ("left", (.502, .5055))): box(p, f"girth-{side}", "straps", "strap", (.014, 1.686), (.641, .66), z, 0)
    for side, x in (("rear", (.013, .017)), ("front", (1.683, 1.688))): box(p, f"girth-{side}", "straps", "strap", x, (.641, .66), (-.505, .505), 0)


def module50(p):
    FP = (F_, P_)
    lay(p, E_, "module", "module", "alu", 5, [(.025, 1.106, K), (.8, 1.1045), (1.675, 1.106, K), (1.675, 1.145, K), (1.1, 1.1465), (.5, 1.144), (.025, 1.145, K)], role="body")
    lay(p, E_, "module-glass", "module", "deep", 5.1, [(.034, 1.1065, K), (.8, 1.106), (1.668, 1.1065, K), (1.667, 1.12, K), (1.0, 1.119), (.4, 1.121), (.034, 1.119, K)])
    lay(p, E_, "module-bites", "module", "bare", 5.2, quad(1.215, 1.285, 1.106, 1.122), quad(.415, .485, 1.106, 1.122))
    lay(p, E_, "rail-upper", "rail-upper", "alu", 5.5, quad(1.304, 1.346, 1.145, 1.186, (0, .001, 0, -.001)), role="body")
    lay(p, E_, "rail-lower", "rail-lower", "alu", 5.5, quad(.354, .396, 1.145, 1.186, (0, -.001, 0, .001)), role="body")
    lay(p, E_, "rail-upper-cool", "rail-upper", "cool", 5.6, [(1.322, 1.149), (1.342, 1.149, K), (1.341, 1.178), (1.33, 1.172)])
    lay(p, E_, "rail-lower-cool", "rail-lower", "cool", 5.6, [(.372, 1.149), (.392, 1.149, K), (.391, 1.178), (.38, 1.172)])
    lay(p, E_, "leg-upper", "leg-upper", "alu", 5.4, [(.526, 1.15, K), (.9, 1.151), (1.302, 1.15, K), (1.302, 1.18, K), (.9, 1.179), (.526, 1.18, K)], role="body")
    lay(p, E_, "leg-lower", "leg-lower", "alu", 5.4, quad(.051, .352, 1.15, 1.18, (.001, 0, -.001, 0)), role="body")
    lay(p, E_, "foot-upper", "leg-upper", "foot", 5.45, quad(.511, .528, 1.146, 1.184))
    lay(p, E_, "foot-lower", "leg-lower", "foot", 5.45, quad(.036, .053, 1.146, 1.184))
    sun = [".....o", "......", "o.....", "..o...", "o....o", ".oo..o", "oo..oo", "ooo.oo", "ooooo.", "oooooo"]
    rim = quad(0.0, 1.65, -.495, .495, (.002, -.001, -.002, .001))
    for k in (1, 2): face(p, FP, f"glass-paper-{k}", "module", "pane", 4.8 + k * .01, -.04, -.007, quad(.002, 1.648, -.493, .493))
    face(p, FP, "glass-frame", "module", "alu", 5, -.04, -.0065, rim, role="body")
    face(p, FP, "glass-pane", "module", "pane", 5.1, -.0062, -.004, quad(.015, 1.635, -.482, .482))
    pale, deep = cells(sun, .1095, -.3975, .159, .159, .07, .07, (-.002, .003, .001, -.004, .002, -.001, .003))
    face(p, FP, "glass-cells", "module", "cell", 5.2, -.0038, -.002, *pale)
    face(p, FP, "glass-cells-deep", "module", "cell2", 5.2, -.0038, -.002, *deep)
    face(p, FP, "glass-dirt", "module", "dirt", 5.3, -.0018, -.001, [(1.636, -.482, K), (1.636, .482, K), (1.606, .48), (1.592, .31), (1.61, .12), (1.586, -.06), (1.6, -.27), (1.588, -.42), (1.606, -.48)])
    face(p, FP, "glass-bites", "module", "bare", 5.4, -.0009, -.0002, quad(.39, .46, -.496, -.478), quad(.39, .46, .478, .496), quad(1.19, 1.26, -.496, -.478), quad(1.19, 1.26, .478, .496))
    face(p, (F_,), "ridge", "module-back", "alu", 5.5, -.04, 0.0, quad(0.0, .011, -.495, .495), role="body")
    for k in (1, 2, 3): face(p, (P_,), f"back-paper-{k}", "module-back", "hide", 5.8 + k * .01, -.036, -.0075, quad(.002, 1.648, -.493, .493))
    face(p, (P_,), "back-frame", "module-back", "alu", 6, -.0385, -.0075, rim, role="body")
    face(p, (P_,), "back-frame-cool", "module-back", "cool", 6.05, -.0388, -.0075, [(.006, -.488, K), (.9, -.488), (1.3, -.487, K), (.9, -.471), (.026, -.47, K), (.025, 0.0), (.012, .4, K), (.006, .2)])
    face(p, (P_,), "back-sheet-light", "module-back", "hide", 6.08, -.0389, -.0075, quad(.03, 1.62, -.465, .465))
    face(p, (P_,), "back-sheet", "module-back", "back", 6.1, -.039, -.0075, [(.03, -.465, K), (.8, -.467), (1.62, -.465, K), (1.618, .1), (1.62, .465, K), (.9, .463), (.03, .465, K), (.032, 0.0)], role="body")
    face(p, (P_,), "back-shade", "module-back", "back2", 6.12, -.0391, -.0075, [(.038, -.457, K), (.5, -.459), (.98, -.452), (1.08, -.436), (.9, -.415), (.66, -.41), (.46, -.35), (.36, -.27), (.23, -.24), (.15, -.12), (.13, .08), (.085, .24), (.05, .27), (.037, .1)])
    face(p, (P_,), "browning", "module-back", "back2", 6.15, -.0392, -.0075, [(.49, .17), (.56, .15), (.64, .165), (.665, .235), (.62, .305), (.54, .315), (.485, .25)], [(1.12, -.33), (1.2, -.35), (1.28, -.32), (1.295, -.24), (1.23, -.17), (1.145, -.182), (1.105, -.26)])
    face(p, (P_,), "browning-core", "module-back", "back3", 6.16, -.0393, -.0075, [(.52, .2), (.58, .19), (.615, .235), (.59, .275), (.54, .27)], [(1.16, -.3), (1.22, -.31), (1.25, -.26), (1.215, -.215), (1.16, -.235)])
    face(p, (P_,), "label-ghost", "module-back", "hide", 6.15, -.0392, -.0075, quad(.82, .96, -.052, .05, (.002, 0, -.002, .001)))
    plus = [(.23, .03), (.4, .034), (.6, .028), (.69, .055), (.705, .115), (.68, .18), (.59, .203), (.45, .198), (.36, .2)]
    minus = [(.23, -.03), (.42, -.026), (.62, -.034), (.7, -.06), (.712, -.12), (.69, -.178), (.6, -.196), (.46, -.204), (.36, -.2)]
    face(p, (P_,), "cables", "module-back", "box", 6.2, -.0395, -.0075, ribbon(plus, .012), ribbon(minus, .012))
    face(p, (P_,), "connectors", "module-back", "box2", 6.25, -.0396, -.0075, quad(.304, .376, .19, .211), quad(.304, .376, -.211, -.19))
    face(p, (P_,), "junction-box", "module-back", "box", 6.3, -.0397, -.0075, quad(.12, .236, -.056, .056, (.001, -.001, -.001, .001)), role="body")
    face(p, (P_,), "junction-core", "module-back", "box2", 6.35, -.0398, -.0075, [(.128, -.049, K), (.2, -.048), (.19, -.022), (.155, -.012), (.146, .03), (.128, .04, K)])
    for name, view in (("upper", FP), ("lower", (P_,))):
        face(p, view, f"rail-{name}", f"rail-{name}", "alu", 7, -.04, 0.0, [(0.0, -.505, K), (.04, -.505, K), (.0385, -.1), (.04, .505, K), (0.0, .505, K), (.0015, .1)], role="body")
        face(p, (P_,), f"rail-{name}-cool", f"rail-{name}", "cool", 7.05, -.0402, -.002, [(.004, -.498, K), (.016, -.498, K), (.018, -.1), (.012, .3), (.004, .42, K)])
    for name, end in (("upper", .757), ("lower", .282)):
        for side, w in (("right", -.4), ("left", .4)):
            face(p, FP, f"leg-{name}-{side}", f"leg-{name}", "alu", 6.8, -.015, .015, [(-.02, w - .016, K), (end * .5, w - .0145), (end, w - .015, K), (end, w + .015, K), (end * .5, w + .0165), (-.02, w + .015, K)], role="body")
            face(p, FP, f"foot-{name}-{side}", f"leg-{name}", "foot", 6.9, -.02, .02, quad(end - .002, end + .015, w - .04, w + .04))
            box(p, f"bracket-{name}-{side}", f"rail-{name}", "foot", *(((1.263, 1.306) if name == "upper" else (.313, .356)), (1.147, 1.181), (w - .023, w + .023)), .003, role="detail")
            x = 1.283 if name == "upper" else .333
            box(p, f"leg-{name}-{side}", f"leg-{name}", "alu", (x - end, x + .015), (1.15, 1.18), (w - .015, w + .015), .005)
            box(p, f"foot-{name}-{side}", f"leg-{name}", "foot", (x - end - .015, x - end), (1.145, 1.185), (w - .04, w + .04), .004)
    for name, x in (("upper", 1.305), ("lower", .355)):
        box(p, f"rail-{name}", f"rail-{name}", "alu", (x, x + .04), (1.145, 1.184), (-.505, .505), .004)
        box(p, f"rail-{name}-cool", f"rail-{name}", "cool", (x + .022, x + .043), (1.147, 1.187), (-.499, .42), .003, role="texture")
    hole, slot = quad(.013, 1.637, -.482, .482), quad(.03, 1.62, -.465, .465)
    plate(p, "glass-frame", "module", "alu", -.036, 0.0, rim, role="body", hole=hole)
    plate(p, "glass-pane", "module", "pane", -.0062, -.0035, quad(.012, 1.638, -.483, .483), role="body")
    mosaic(p, "glass-cell", "module", .1095, -.3975, .159, .159, .07, .07, -.0035, -.0012, sun)
    plate(p, "glass-dirt", "module", "dirt", -.0014, -.0004, [(1.636, -.482, K), (1.636, .482, K), (1.606, .48), (1.592, .31), (1.61, .12), (1.586, -.06), (1.6, -.27), (1.588, -.42), (1.606, -.48)])
    for k, (u, w) in enumerate(((.425, -.487), (.425, .487), (1.225, -.487), (1.225, .487))): plate(p, f"bite-{k + 1}", "module", "bare", -.018, .0004, quad(u - .035, u + .035, w - .0095, w + .0095))
    plate(p, "back-flange", "module-back", "alu", -.04, -.035, rim, role="body", hole=slot)
    plate(p, "back-flange-cool", "module-back", "cool", -.042, -.039, [(.004, -.491, K), (.9, -.491), (1.4, -.49, K), (.9, -.471), (.026, -.47, K), (.025, 0.0), (.01, .4, K), (.004, .2)])
    plate(p, "back-sheet", "module-back", "back", -.012, -.0065, quad(.012, 1.638, -.483, .483), role="body")
    plate(p, "back-shade", "module-back", "back2", -.0145, -.011, [(.032, -.463, K), (.5, -.461), (.98, -.455), (1.08, -.436), (.9, -.415), (.66, -.41), (.46, -.35), (.36, -.27), (.23, -.24), (.15, -.12), (.13, .08), (.085, .24), (.05, .27), (.034, .1)])
    plate(p, "browning-1", "module-back", "back2", -.0145, -.011, [(.49, .17), (.56, .15), (.64, .165), (.665, .235), (.62, .305), (.54, .315), (.485, .25)])
    plate(p, "browning-2", "module-back", "back2", -.0145, -.011, [(1.12, -.33), (1.2, -.35), (1.28, -.32), (1.295, -.24), (1.23, -.17), (1.145, -.182), (1.105, -.26)])
    plate(p, "browning-core-1", "module-back", "back3", -.016, -.013, [(.52, .2), (.58, .19), (.615, .235), (.59, .275), (.54, .27)])
    plate(p, "browning-core-2", "module-back", "back3", -.016, -.013, [(1.16, -.3), (1.22, -.31), (1.25, -.26), (1.215, -.215), (1.16, -.235)])
    plate(p, "label-ghost", "module-back", "hide", -.014, -.011, quad(.82, .96, -.052, .05, (.002, 0, -.002, .001)))
    box(p, "junction-box", "module-back", "box", (1.439, 1.555), (1.115, 1.137), (-.056, .056), .008)
    plate(p, "junction-core", "module-back", "box2", -.034, -.03, [(.128, -.049, K), (.2, -.048), (.19, -.022), (.155, -.012), (.146, .03), (.128, .04, K)])
    run(p, "cable-plus", "module-back", "box", .0055, *((u, -.018, w) for u, w in plus))
    run(p, "cable-minus", "module-back", "box", .0055, *((u, -.018, w) for u, w in minus))
    for name, w in (("plus", .2), ("minus", -.2)): p.add(stroke(f"connector-{name}", "module-back", PO, "sepia", (.312, -.019, w), (.37, -.019, w), .01, .01, role="detail", tone=.5))


def s100(p):
    s, FP = p.s, (F_, P_)
    s.ground(E_, "ground", ROOT, [(-.14, 0.0), (.5, .012), (1.2, .002), (1.9, .004), (1.96, -.03), (1.1, -.05), (.3, -.042), (-.1, -.03)])
    s.ground(F_, "ground", ROOT, [(-.62, 0.0), (0.0, .012), (.5, .002), (.72, .004), (.76, -.03), (.2, -.05), (-.35, -.042), (-.58, -.03)])
    s.ground(P_, "ground", ROOT, [(.12, -.515), (.9, -.52), (1.715, -.515), (1.72, .1), (1.715, .38), (1.8, .25), (1.82, -.3), (1.78, -.6), (1.1, -.62), (.4, -.59)])
    lay(p, E_, "blocks", "pallet", "wood", 1, quad(0.0, .148, 0.0, .11, (0, .003, 0, 0)), quad(.775, .925, 0.0, .11, (0, -.003, 0, .003)), quad(1.552, 1.7, 0.0, .11, (0, 0, 0, -.003)), role="body")
    lay(p, E_, "block-touch", "pallet", "wood2", 1.1, [(.075, .03), (.138, .03, K), (.136, .098, K), (.1, .08)], [(.84, .03), (.914, .03, K), (.912, .098, K), (.87, .08)], [(1.61, .03), (1.69, .03, K), (1.69, .098, K), (1.64, .08)])
    lay(p, E_, "skid", "pallet", "grey", 1.2, [(0.0, 0.0, K), (.8, .003), (1.7, 0.0, K), (1.7, .028, K), (.9, .03), (0.0, .027, K)])
    lay(p, E_, "deck", "pallet", "grey", 1.3, [(0.0, .1, K), (.6, .103), (1.7, .1, K), (1.7, .144, K), (.9, .142), (0.0, .144, K)], role="body")
    lay(p, E_, "deck-touch", "pallet", "grey2", 1.4, drag(1.688, .84, .121, .03))
    lay(p, F_, "blocks", "pallet", "wood", 1, quad(-.505, -.402, 0.0, .11, (0, .003, 0, 0)), quad(-.052, .052, 0.0, .11, (0, -.003, 0, .002)), quad(.402, .505, 0.0, .11, (0, 0, 0, -.003)), role="body")
    lay(p, F_, "block-touch", "pallet", "wood2", 1.1, [(0.0, .012), (.043, .012, K), (.042, .098, K), (.014, .08)], [(.44, .012), (.495, .012, K), (.494, .098, K), (.462, .08)])
    lay(p, F_, "deck", "pallet", "grey", 1.3, [(-.505, .1, K), (0.0, .103), (.505, .1, K), (.505, .144, K), (0.0, .142), (-.505, .144, K)], role="body")
    lay(p, F_, "deck-gaps", "pallet", "grey2", 1.4, *(quad(z - .017, z + .017, .122, .143) for z in (-.379, -.2275, -.076, .076, .2275, .379)))
    lay(p, P_, "deck", "pallet", "grey", 1.1, quad(0.0, 1.7, -.505, .505, (.003, -.003, -.003, .003)), role="body")
    lay(p, P_, "deck-gaps", "pallet", "grey2", 1.2, *(quad(0.004, 1.696, z - .018, z + .018) for z in (-.379, -.2275, -.076, .076, .2275, .379)))
    for name, z in (("right", -.455), ("centre", 0.0), ("left", .455)):
        box(p, f"skid-{name}", "pallet", "grey", (0.0, 1.7), (0.0, .026), (z - .05, z + .05), .006)
        box(p, f"blocks-{name}", "pallet", "wood", (.002, .146), (.02, .104), (z - .048, z + .048), .012, repeat={"count": 3, "translation": [.776, 0, 0]})
    box(p, "cross-boards", "pallet", "grey", (0.0, .148), (.1, .123), (-.505, .505), .006, repeat={"count": 3, "translation": [.776, 0, 0]})
    box(p, "deck-boards", "pallet", "grey", (0.0, 1.7), (.12, .144), (-.505, -.397), .006, repeat={"count": 7, "translation": [0, 0, .15033]})
    for k, outline in enumerate(([(.07, .03), (.138, .03, K), (.137, .098, K), (.1, .08)], [(.84, .03), (.914, .03, K), (.913, .098, K), (.87, .08)], [(1.6, .03), (1.692, .03, K), (1.691, .098, K), (1.64, .08)])):
        flank(p, E_, f"block-touch-{k + 1}", "pallet", "wood2", -.511, -.49, outline)
    for k, outline in enumerate(([(-.004, .012), (.044, .012, K), (.043, .098, K), (.012, .08)], [(.43, .012), (.498, .012, K), (.497, .098, K), (.455, .08)])):
        flank(p, F_, f"block-face-{k + 1}", "pallet", "wood2", 1.69, 1.708, outline)
    lay(p, E_, "stack", "stock", "alu", 2, [(.085, .144, K), (.9, .147), (1.615, .144, K), (1.618, .7), (1.615, 1.104, K), (.8, 1.101), (.085, 1.104, K), (.088, .6)], role="body")
    lay(p, E_, "stack-cool", "stock", "cool", 2.1, [(.56, .16), (1.1, .157), (1.6, .16, K), (1.598, .55), (1.59, .86), (1.55, .93), (1.5, .8), (1.44, .58), (1.24, .47), (1.02, .4), (.84, .27), (.64, .22)])
    lay(p, E_, "stack-light", "stock", "bare", 2.2, drag(.1, .78, 1.064, .048, .002), drag(.1, .52, .904, .045), drag(.1, .36, .744, .042))
    lay(p, E_, "stack-joints", "stock", "joint", 2.3, *(drag(a, b, .144 + .08 * k, w, c) for k, a, b, w, c in ((1, 1.6, .26, .03, .002), (2, 1.602, .1, .031, -.002), (3, .1, 1.58, .028, .002), (4, 1.6, .34, .03, 0), (5, 1.602, .11, .028, .002), (6, .1, 1.6, .026, -.002), (7, 1.6, .44, .028, .002), (8, 1.6, .1, .026, 0), (9, .11, 1.46, .025, .002), (10, 1.6, .3, .026, -.002), (11, .1, 1.38, .025, .002))))
    lay(p, E_, "corner-rear", "protectors", "card", 2.5, quad(.016, .086, .144, 1.104, (0, .003, 0, .003)), role="body")
    lay(p, E_, "corner-front", "protectors", "card", 2.5, quad(1.614, 1.684, .144, 1.104, (0, -.003, 0, -.003)), role="body")
    lay(p, E_, "corner-touch", "protectors", "card2", 2.6, [(1.638, .16), (1.672, .158, K), (1.67, .6), (1.672, .96, K), (1.65, .7), (1.646, .4)], [(.03, .16), (.07, .158, K), (.068, .34), (.062, .46), (.044, .32)])
    lay(p, E_, "corner-scuffs", "protectors", "scuff", 2.65, [(.022, .84), (.06, .86), (.052, .93), (.022, .92)], [(1.622, .5), (1.656, .52), (1.65, .57), (1.622, .56)])
    lay(p, E_, "straps", "straps", "strap", 2.8, [(.359, .121, K), (.391, .121, K), (.389, .6), (.391, 1.106, K), (.359, 1.106, K), (.361, .6)], [(1.309, .121, K), (1.341, .121, K), (1.343, .6), (1.341, 1.106, K), (1.309, 1.106, K), (1.307, .6)])
    lay(p, E_, "girth", "straps", "strap", 2.85, [(.015, .634, K), (.8, .63), (1.685, .634, K), (1.685, .666, K), (.8, .663), (.015, .666, K)])
    lay(p, F_, "stack", "stock", "alu", 2, [(-.436, .144, K), (0.0, .147), (.436, .144, K), (.439, .6), (.436, 1.104, K), (0.0, 1.101), (-.436, 1.104, K), (-.438, .7)], role="body")
    lay(p, F_, "stack-cool", "stock", "cool", 2.1, [(-.14, .16), (.2, .157), (.421, .16, K), (.42, .55), (.412, .84), (.38, .9), (.345, .76), (.3, .54), (.16, .43), (.03, .33), (-.08, .23)])
    lay(p, F_, "stack-light", "stock", "bare", 2.2, drag(-.42, 0.0, 1.064, .046, .002), drag(-.42, -.14, .904, .044))
    lay(p, F_, "stack-joints", "stock", "joint", 2.3, *(drag(a, b, .144 + .08 * k, w, c) for k, a, b, w, c in ((1, .42, -.3, .03, .002), (2, .421, -.42, .031, -.002), (3, -.42, .41, .028, .002), (4, .42, -.26, .03, 0), (5, .421, -.42, .028, .002), (6, -.42, .42, .026, 0), (7, .42, -.18, .028, .002), (8, .42, -.42, .026, 0), (9, -.42, .34, .025, .002), (10, .42, -.3, .026, -.002), (11, -.42, .3, .025, .002))))
    lay(p, F_, "corner-right", "protectors", "card", 2.5, quad(-.504, -.434, .144, 1.104, (0, .003, 0, .003)), role="body")
    lay(p, F_, "corner-left", "protectors", "card", 2.5, quad(.434, .504, .144, 1.104, (0, -.003, 0, -.003)), role="body")
    lay(p, F_, "corner-touch", "protectors", "card2", 2.6, [(.456, .16), (.492, .158, K), (.49, .6), (.492, 1.0, K), (.47, .7), (.466, .4)])
    lay(p, F_, "corner-scuffs", "protectors", "scuff", 2.65, [(-.498, .34), (-.46, .36), (-.468, .42), (-.498, .41)])
    lay(p, F_, "girth", "straps", "strap", 2.85, [(-.505, .634, K), (0.0, .631), (.505, .634, K), (.505, .666, K), (0.0, .663), (-.505, .666, K)])
    top = ["...", "..o", "o..", "oo.", "ooo"]
    lay(p, P_, "stack", "stock", "alu", 2, quad(.025, 1.675, -.495, .495, (.004, -.003, -.004, .003)), role="body")
    lay(p, P_, "stack-pane", "stock", "pane", 2.1, quad(.05, 1.65, -.47, .47))
    pale, deep = cells(top, .218, -.314, .316, .314, .141, .14, (.005, -.006, .003, .008, -.004))
    lay(p, P_, "stack-cells", "stock", "cell", 2.2, *pale)
    lay(p, P_, "stack-cells-deep", "stock", "cell2", 2.2, *deep)
    lay(p, P_, "corners", "protectors", "card", 2.5, *([(x, z, K), (x + sx * .07, z, K), (x + sx * .07, z + sz * .03, K), (x + sx * .03, z + sz * .03, K), (x + sx * .03, z + sz * .07, K), (x, z + sz * .07, K)] for x, z, sx, sz in ((.016, -.504, 1, 1), (.016, .504, 1, -1), (1.684, -.504, -1, 1), (1.684, .504, -1, -1))))
    lay(p, P_, "strap-tops", "straps", "strap", 2.6, quad(.359, .391, -.505, .505, (0, .002, 0, -.002)), quad(1.309, 1.341, -.505, .505, (0, -.002, 0, .002)))
    for name, x, z, sx, sz in (("rear-right", .016, -.504, 1, 1), ("rear-left", .016, .504, 1, -1), ("front-right", 1.684, -.504, -1, 1), ("front-left", 1.684, .504, -1, -1)):
        box(p, f"corner-{name}-end", "protectors", "card", sorted((x, x + sx * .014)), (.144, 1.104), sorted((z, z + sz * .07)), .004)
        box(p, f"corner-{name}-side", "protectors", "card", sorted((x, x + sx * .07)), (.144, 1.104), sorted((z, z + sz * .014)), .004)
    box(p, "stack-core", "stock", "joint", (.045, 1.655), (.144, 1.07), (-.475, .475), .004)
    for k, (y, count, dx, dz) in enumerate(((.146, 4, .002, 0), (.466, 3, -.002, .002), (.706, 4, 0, -.002))):
        box(p, f"frames-{k + 1}", "stock", "alu", (.028 + dx, 1.672 + dx), (y, y + .052), (-.491 + dz, .491 + dz), .008, repeat={"count": count, "translation": [0, .08, 0]})
    plate(p, "top-frame", "stock", "alu", .885, .96, quad(0.0, 1.65, -.494, .494), role="body", hole=quad(.026, 1.624, -.468, .468))
    plate(p, "top-pane", "stock", "pane", .9, .95, quad(.024, 1.626, -.47, .47), role="body")
    mosaic(p, "top-cell", "stock", .193, -.314, .316, .314, .141, .14, .948, .956, top)
    for k, (a, b, c) in enumerate(((.58, -.12, 1.4), (.86, .02, 1.2), (1.08, .13, 1.0), (1.26, .24, .72), (1.36, .28, .6), (1.44, .33, .42), (1.48, .36, .3))):
        y = .151 + .08 * k
        box(p, f"cool-right-{k + 1}", "stock", "cool", (a, 1.606), (y, y + .043), (-.502, -.485), .006, role="texture")
        box(p, f"cool-front-{k + 1}", "stock", "cool", (1.665, 1.682), (y, y + .043), (b, .428), .006, role="texture")
        box(p, f"cool-left-{k + 1}", "stock", "cool", (.094, c), (y, y + .043), (.485, .502), .006, role="texture")
    flank(p, E_, "corner-front-touch", "protectors", "card2", -.508, -.498, [(1.638, .16), (1.678, .158, K), (1.678, .6, K), (1.678, .96, K), (1.65, .7), (1.646, .4)])
    flank(p, F_, "corner-left-touch", "protectors", "card2", 1.678, 1.69, [(.456, .16), (.498, .158, K), (.498, .6, K), (.498, 1.0, K), (.47, .7), (.466, .4)])
    for name, x in (("rear", .375), ("front", 1.325)):
        for side, z in (("right", (-.511, -.498)), ("left", (.498, .511))): box(p, f"strap-{name}-{side}", "straps", "strap", (x - .016, x + .016), (.121, 1.106), z, .003)
        box(p, f"strap-{name}-top", "straps", "strap", (x - .016, x + .016), (1.1, 1.1065), (-.505, .505), 0)
    for side, z in (("right", (-.51, -.498)), ("left", (.498, .51))): box(p, f"girth-{side}", "straps", "strap", (.012, 1.688), (.634, .666), z, .003)
    for side, x in (("rear", (.01, .02)), ("front", (1.68, 1.69))): box(p, f"girth-{side}", "straps", "strap", x, (.634, .666), (-.505, .505), .003)
    lay(p, E_, "module", "module", "alu", 5, [(.025, 1.105, K), (.8, 1.104), (1.675, 1.105, K), (1.675, 1.147, K), (.9, 1.149), (.025, 1.147, K)], role="body")
    lay(p, E_, "module-glass", "module", "deep", 5.1, [(.04, 1.106, K), (.8, 1.106), (1.66, 1.106, K), (1.655, 1.129, K), (.9, 1.126), (.04, 1.13, K)])
    lay(p, E_, "rail-upper", "rail-upper", "alu", 5.5, quad(1.301, 1.349, 1.143, 1.187), role="body")
    lay(p, E_, "rail-lower", "rail-lower", "alu", 5.5, quad(.351, .399, 1.143, 1.187), role="body")
    lay(p, E_, "leg-upper", "leg-upper", "joint", 5.4, [(.511, 1.148, K), (.9, 1.15), (1.302, 1.148, K), (1.302, 1.182, K), (.9, 1.18), (.511, 1.182, K)])
    lay(p, E_, "leg-lower", "leg-lower", "joint", 5.4, quad(.036, .352, 1.148, 1.182, (.002, 0, -.002, 0)))
    sun = ["..o", "...", "o.o", "ooo", "ooo"]
    rim = quad(0.0, 1.65, -.495, .495, (.004, -.003, -.004, .003))
    for k in (1, 2): face(p, FP, f"glass-paper-{k}", "module", "pane", 4.8 + k * .01, -.04, -.007, quad(.004, 1.646, -.491, .491))
    face(p, FP, "glass-frame", "module", "alu", 5, -.04, -.0065, rim, role="body")
    face(p, FP, "glass-pane", "module", "pane", 5.1, -.0062, -.004, quad(.025, 1.625, -.47, .47))
    pale, deep = cells(sun, .193, -.314, .316, .314, .141, .14, (-.004, .007, .003, -.008, .005))
    face(p, FP, "glass-cells", "module", "cell", 5.2, -.0038, -.002, *pale)
    face(p, FP, "glass-cells-deep", "module", "cell2", 5.2, -.0038, -.002, *deep)
    face(p, FP, "glass-dirt", "module", "dirt", 5.3, -.0018, -.001, [(1.626, -.47, K), (1.626, .47, K), (1.588, .46), (1.574, .2), (1.594, -.02), (1.572, -.28), (1.59, -.46)])
    face(p, (F_,), "ridge", "module-back", "alu", 5.5, -.042, 0.0, quad(0.0, .02, -.495, .495), role="body")
    for k in (1, 2, 3): face(p, (P_,), f"back-paper-{k}", "module-back", "hide", 5.8 + k * .01, -.036, -.0075, quad(.004, 1.646, -.491, .491))
    face(p, (P_,), "back-frame", "module-back", "alu", 6, -.0385, -.0075, rim, role="body")
    face(p, (P_,), "back-sheet-light", "module-back", "hide", 6.08, -.0389, -.0075, quad(.036, 1.614, -.459, .459))
    face(p, (P_,), "back-sheet", "module-back", "back", 6.1, -.039, -.0075, quad(.036, 1.614, -.459, .459, (-.003, .003, .003, -.003)))
    face(p, (P_,), "back-shade", "module-back", "back2", 6.12, -.0391, -.0075, [(.05, -.446, K), (.6, -.449), (1.02, -.43), (.98, -.39), (.72, -.38), (.5, -.31), (.36, -.2), (.22, -.14), (.18, .06), (.11, .22), (.06, .2), (.052, -.1)])
    face(p, (P_,), "browning", "module-back", "back2", 6.15, -.0392, -.0075, [(1.1, -.3), (1.2, -.34), (1.29, -.29), (1.29, -.19), (1.19, -.15), (1.1, -.2)], [(.5, .22), (.58, .19), (.66, .23), (.64, .31), (.54, .32)])
    plus, minus = [(.23, .045), (.45, .055), (.66, .04), (.72, .12)], [(.23, -.045), (.43, -.038), (.65, -.05), (.73, -.13)]
    face(p, (P_,), "cables", "module-back", "box", 6.2, -.0395, -.0075, ribbon(plus, .024), ribbon(minus, .024))
    face(p, (P_,), "junction-box", "module-back", "box", 6.3, -.0397, -.0075, quad(.115, .238, -.062, .062, (.002, 0, -.002, 0)), role="body")
    face(p, (P_,), "junction-core", "module-back", "box2", 6.35, -.0398, -.0075, [(.123, -.054, K), (.2, -.05), (.17, -.01), (.123, .04, K)])
    for name, view in (("upper", FP), ("lower", (P_,))):
        face(p, view, f"rail-{name}", f"rail-{name}", "alu", 7, -.04, 0.0, [(-.004, -.505, K), (.044, -.505, K), (.041, 0.0), (.044, .505, K), (-.004, .505, K), (-.001, 0.0)], role="body")
    face(p, (P_,), "rail-upper-cool", "rail-upper", "cool", 7.05, -.0402, -.002, [(.002, -.49, K), (.02, -.49, K), (.022, 0.0), (.004, .36, K)])
    for name, end, x in (("upper", .772, 1.283), ("lower", .297, .333)):
        for side, w in (("right", -.4), ("left", .4)):
            face(p, FP, f"leg-{name}-{side}", f"leg-{name}", "joint", 6.8, -.017, .017, [(-.02, w - .018, K), (end * .5, w - .015), (end, w - .018, K), (end, w + .018, K), (end * .5, w + .017), (-.02, w + .018, K)])
            box(p, f"leg-{name}-{side}", f"leg-{name}", "joint", (x - end, x + .02), (1.148, 1.182), (w - .017, w + .017), .008)
    for name, x in (("upper", 1.301), ("lower", .351)):
        box(p, f"rail-{name}", f"rail-{name}", "alu", (x, x + .048), (1.143, 1.183), (-.505, .505), .007)
        box(p, f"rail-{name}-cool", f"rail-{name}", "cool", (x + .026, x + .052), (1.147, 1.188), (-.496, .38), .006, role="texture")
    plate(p, "glass-frame", "module", "alu", -.036, 0.0, rim, role="body", hole=quad(.026, 1.624, -.469, .469))
    plate(p, "glass-pane", "module", "pane", -.0085, -.005, quad(.024, 1.626, -.471, .471), role="body")
    mosaic(p, "glass-cell", "module", .193, -.314, .316, .314, .141, .14, -.006, -.0015, sun)
    plate(p, "glass-dirt", "module", "dirt", -.0025, -.0005, [(1.624, -.468, K), (1.624, .468, K), (1.588, .46), (1.574, .2), (1.594, -.02), (1.572, -.28), (1.59, -.46)])
    plate(p, "back-flange", "module-back", "alu", -.042, -.035, rim, role="body", hole=quad(.036, 1.614, -.459, .459))
    plate(p, "back-sheet", "module-back", "back", -.016, -.008, quad(.024, 1.626, -.471, .471), role="body")
    plate(p, "back-shade", "module-back", "back2", -.022, -.014, [(.04, -.456, K), (.6, -.453), (1.02, -.43), (.98, -.39), (.72, -.38), (.5, -.31), (.36, -.2), (.22, -.14), (.18, .06), (.11, .22), (.06, .2), (.043, -.1)])
    plate(p, "browning-1", "module-back", "back2", -.022, -.014, [(1.1, -.3), (1.2, -.34), (1.29, -.29), (1.29, -.19), (1.19, -.15), (1.1, -.2)])
    plate(p, "browning-2", "module-back", "back2", -.022, -.014, [(.5, .22), (.58, .19), (.66, .23), (.64, .31), (.54, .32)])
    box(p, "junction-box", "module-back", "box", (1.437, 1.56), (1.119, 1.142), (-.062, .062), .01)
    plate(p, "junction-core", "module-back", "box2", -.042, -.034, [(.123, -.054, K), (.2, -.05), (.17, -.01), (.123, .04, K)])
    run(p, "cable-plus", "module-back", "box", .011, *((u, -.022, w) for u, w in plus))
    run(p, "cable-minus", "module-back", "box", .011, *((u, -.022, w) for u, w in minus))


def s200(p):
    s, FP = p.s, (F_, P_)
    s.ground(E_, "ground", ROOT, [(-.18, 0.0), (.6, .02), (1.3, .004), (1.98, .006), (2.04, -.06), (1.0, -.1), (.1, -.08)])
    s.ground(F_, "ground", ROOT, [(-.66, 0.0), (0.0, .02), (.5, .004), (.8, .006), (.84, -.06), (.2, -.1), (-.5, -.075)])
    s.ground(P_, "ground", ROOT, [(.2, -.52), (1.0, -.53), (1.72, -.52), (1.73, .3), (1.82, .2), (1.85, -.4), (1.76, -.63), (.9, -.64)])
    lay(p, E_, "pallet", "pallet", "wood", 1, [(0.0, 0.0, K), (.15, 0.0, K), (.153, .088, K), (.45, .092), (.772, .088, K), (.775, 0.0, K), (.925, 0.0, K), (.928, .088, K), (1.25, .084), (1.547, .088, K), (1.55, 0.0, K), (1.7, 0.0, K), (1.7, .144, K), (.8, .14), (0.0, .144, K)], role="body")
    lay(p, E_, "pallet-touch", "pallet", "wood2", 1.1, drag(1.67, .98, .116, .046), [(1.59, .034), (1.665, .032, K), (1.665, .09, K), (1.61, .086)])
    lay(p, F_, "pallet", "pallet", "wood", 1, [(-.505, 0.0, K), (-.4, 0.0, K), (-.398, .088, K), (-.22, .091), (-.055, .088, K), (-.053, 0.0, K), (.053, 0.0, K), (.055, .088, K), (.22, .085), (.398, .088, K), (.4, 0.0, K), (.505, 0.0, K), (.505, .144, K), (0.0, .14), (-.505, .144, K)], role="body")
    lay(p, F_, "pallet-touch", "pallet", "wood2", 1.1, drag(.478, .08, .116, .046), [(.42, .034), (.474, .032, K), (.474, .09, K), (.432, .086)])
    lay(p, P_, "pallet", "pallet", "wood", 1, quad(0.0, 1.7, -.505, .505, (.006, -.005, -.006, .005)), role="body")
    box(p, "pallet-deck", "pallet", "wood", (0.0, 1.7), (.088, .144), (-.505, .505), .012)
    for name, z in (("right", (-.505, -.4)), ("centre", (-.053, .053)), ("left", (.4, .505))): box(p, f"pallet-feet-{name}", "pallet", "wood", (0.0, .15), (0.0, .1), z, .015, repeat={"count": 3, "translation": [.775, 0, 0]})
    flank(p, E_, "pallet-touch", "pallet", "wood2", -.517, -.49, [(.9, .098), (1.2, .096), (1.45, .1), (1.6, .03), (1.688, .03, K), (1.688, .13, K), (1.3, .134), (.95, .126)])
    flank(p, F_, "pallet-face", "pallet", "wood2", 1.685, 1.712, [(.06, .1), (.3, .098), (.42, .03), (.496, .03, K), (.496, .13, K), (.25, .134)])
    lay(p, E_, "stack", "stock", "alu", 2, [(.022, .144, K), (.8, .15), (1.678, .144, K), (1.683, .6), (1.678, 1.104, K), (.9, 1.099), (.022, 1.104, K), (.028, .6)], role="body")
    lay(p, E_, "stack-cool", "stock", "cool", 2.1, [(.62, .178), (1.2, .172), (1.645, .176, K), (1.643, .6), (1.62, .88), (1.54, .92), (1.47, .7), (1.32, .5), (1.04, .42), (.78, .3)])
    lay(p, E_, "stack-light", "stock", "bare", 2.2, drag(.06, .66, 1.0, .1, .005))
    lay(p, E_, "stack-joints", "stock", "joint", 2.3, drag(1.64, .24, .384, .05, .007), drag(.07, 1.6, .624, .046, -.008), drag(1.64, .5, .864, .044, .008))
    lay(p, E_, "straps", "straps", "strap", 2.8, [(.345, .13, K), (.405, .13, K), (.401, .6), (.405, 1.106, K), (.345, 1.106, K), (.349, .6)], [(1.295, .13, K), (1.355, .13, K), (1.359, .6), (1.355, 1.106, K), (1.295, 1.106, K), (1.299, .6)])
    lay(p, F_, "stack", "stock", "alu", 2, [(-.498, .144, K), (0.0, .149), (.498, .144, K), (.502, .6), (.498, 1.104, K), (0.0, 1.099), (-.498, 1.104, K), (-.503, .6)], role="body")
    lay(p, F_, "stack-cool", "stock", "cool", 2.1, [(-.16, .178), (.2, .172), (.465, .176, K), (.463, .6), (.445, .84), (.39, .88), (.33, .66), (.22, .47), (.03, .39), (-.1, .28)])
    lay(p, F_, "stack-light", "stock", "bare", 2.2, drag(-.46, -.02, 1.0, .1, .005))
    lay(p, F_, "stack-joints", "stock", "joint", 2.3, drag(.46, -.38, .384, .05, .006), drag(-.46, .44, .624, .046, -.007), drag(.46, -.16, .864, .044, .007))
    lay(p, P_, "stack-top", "stock", "glass", 2, quad(.022, 1.678, -.497, .497, (.006, -.005, -.006, .005)), role="body")
    lay(p, P_, "stack-top-deep", "stock", "deep", 2.1, [(.52, -.455), (1.1, -.458), (1.64, -.455, K), (1.638, -.1), (1.62, .2), (1.56, .26), (1.47, .04), (1.3, -.12), (1.06, -.2), (.76, -.34)])
    lay(p, P_, "strap-tops", "straps", "strap", 2.6, quad(.345, .405, -.505, .505, (0, .004, 0, -.004)), quad(1.295, 1.355, -.505, .505, (0, -.004, 0, .004)))
    box(p, "stack-core", "stock", "joint", (.05, 1.65), (.144, 1.05), (-.47, .47), .01)
    for k, (y, h, dx, dz) in enumerate(((.146, .204, .003, 0), (.416, .178, -.003, .004), (.654, .18, .003, -.004), (.893, .206, -.002, .002))):
        box(p, f"frames-{k + 1}", "stock", "alu", (.026 + dx, 1.674 + dx), (y, y + h), (-.49 + dz, .49 + dz), .02)
    plate(p, "stack-glass", "stock", "glass", .94, .958, quad(.012, 1.638, -.483, .483), role="body")
    plate(p, "stack-glass-deep", "stock", "deep", .952, .961, [(.495, -.46), (1.075, -.466), (1.63, -.466, K), (1.625, -.1), (1.6, .2), (1.535, .26), (1.445, .04), (1.275, -.12), (1.035, -.2), (.735, -.34)])
    for k, (y0, y1, a, b, c) in enumerate(((.17, .336, [(.62, 1.0), (.84, .9)], [(-.16, .3), (-.02, .25)], [(1.05, .6), (.86, .5)]), (.432, .582, [(1.12, .5), (1.3, .4)], [(.1, .2), (.22, .15)], [(.66, .3), (.5, .2)]), (.67, .822, [(1.38, .2), (1.48, .1)], [(.27, .1), (.35, .05)], [(.4, .1), (.24, .1)]))):
        (al, _), (ah, _) = a
        (bl, _), (bh, _) = b
        (cl, _), (ch, _) = c
        flank(p, E_, f"cool-right-{k + 1}", "stock", "cool", -.507, -.48, [(al, y0), ((al + 1.645) / 2, y0 - .004), (1.645, y0, K), (1.645, y1, K), ((ah + 1.645) / 2, y1 - .005), (ah, y1 - .012)])
        flank(p, F_, f"cool-front-{k + 1}", "stock", "cool", 1.665, 1.69, [(bl, y0), ((bl + .465) / 2, y0 - .004), (.465, y0, K), (.465, y1, K), ((bh + .465) / 2, y1 - .005), (bh, y1 - .012)])
        flank(p, E_, f"cool-left-{k + 1}", "stock", "cool", .48, .507, [(.06, y0, K), ((cl + .06) / 2, y0 - .004), (cl, y0), (ch, y1 - .012), ((ch + .06) / 2, y1 - .005), (.06, y1, K)])
    for name, x in (("rear", .375), ("front", 1.325)):
        for side, z in (("right", (-.515, -.485)), ("left", (.485, .515))): box(p, f"strap-{name}-{side}", "straps", "strap", (x - .03, x + .03), (.13, 1.106), z, .008)
        box(p, f"strap-{name}-top", "straps", "strap", (x - .03, x + .03), (1.09, 1.1075), (-.505, .505), .002)
    lay(p, E_, "module", "module", "alu", 5, [(.025, 1.1, K), (.8, 1.097), (1.675, 1.1, K), (1.675, 1.158, K), (.9, 1.162), (.025, 1.158, K)], role="body")
    lay(p, E_, "module-glass", "module", "deep", 5.1, [(.05, 1.1, K), (.9, 1.099), (1.65, 1.1, K), (1.64, 1.131, K), (.8, 1.128), (.05, 1.134, K)])
    lay(p, E_, "rail-upper", "rail-upper", "joint", 5.5, quad(1.294, 1.356, 1.148, 1.196))
    lay(p, E_, "rail-lower", "rail-lower", "joint", 5.5, quad(.344, .406, 1.148, 1.196))
    lay(p, E_, "leg-upper", "leg-upper", "joint", 5.4, [(.511, 1.136, K), (.9, 1.139), (1.31, 1.136, K), (1.31, 1.19, K), (.9, 1.186), (.511, 1.19, K)])
    lay(p, E_, "leg-lower", "leg-lower", "joint", 5.4, quad(.036, .36, 1.136, 1.19, (.003, 0, -.003, 0)))
    rim = quad(0.0, 1.65, -.495, .495, (.006, -.005, -.006, .005))
    for k in (1, 2): face(p, FP, f"glass-paper-{k}", "module", "pane", 4.8 + k * .01, -.04, -.007, quad(.006, 1.644, -.489, .489))
    face(p, FP, "glass", "module", "glass", 5, -.04, -.0065, rim, role="body")
    face(p, (F_,), "glass-deep", "module", "deep", 5.1, -.006, -.004, [(1.61, -.455, K), (1.614, 0.0), (1.61, .455, K), (1.2, .458), (.86, .44), (.8, .39), (1.02, .27), (1.22, .06), (1.36, -.16), (1.48, -.42)])
    face(p, (P_,), "glass-deep", "module", "deep", 5.1, -.006, -.004, [(1.61, .455, K), (1.614, 0.0), (1.61, -.455, K), (1.2, -.458), (.86, -.44), (.8, -.39), (1.02, -.27), (1.22, -.06), (1.36, .16), (1.48, .42)])
    face(p, FP, "glass-light", "module", "pane", 5.2, -.0038, -.002, [(.14, .4, K), (.3, .27), (.52, .02), (.6, -.24, K), (.42, 0.0), (.2, .26)])
    face(p, (F_,), "ridge", "module-back", "alu", 5.5, -.055, 0.0, quad(0.0, .03, -.495, .495), role="body")
    for k in (1, 2, 3): face(p, (P_,), f"back-paper-{k}", "module-back", "hide", 5.8 + k * .01, -.036, -.0075, quad(.006, 1.644, -.489, .489))
    face(p, (P_,), "back", "module-back", "back", 6, -.0385, -.0075, rim, role="body")
    face(p, (P_,), "back-touch", "module-back", "back2", 6.1, -.039, -.0075, [(.05, -.45, K), (.6, -.455), (1.08, -.43), (1.04, -.36), (.72, -.33), (.5, -.2), (.34, -.02), (.24, .2), (.12, .27), (.055, .1)])
    face(p, (P_,), "junction-box", "module-back", "box", 6.3, -.0395, -.0075, quad(.11, .24, -.068, .068, (.003, 0, -.003, 0)))
    for name, view in (("upper", FP), ("lower", (P_,))): face(p, view, f"rail-{name}", f"rail-{name}", "joint", 7, -.045, 0.0, [(-.011, -.505, K), (.05, -.505, K), (.046, 0.0), (.05, .505, K), (-.011, .505, K), (-.007, 0.0)])
    for name, end, x in (("upper", .772, 1.283), ("lower", .297, .333)):
        for side, w in (("right", -.4), ("left", .4)):
            for view, z in ((F_, 4.5), (P_, 6.8)): face(p, (view,), f"leg-{name}-{side}", f"leg-{name}", "joint", z, -.025, .029, [(-.02, w - .03, K), (end * .5, w - .026), (end, w - .03, K), (end, w + .03, K), (end * .5, w + .028), (-.02, w + .03, K)])
            box(p, f"leg-{name}-{side}", f"leg-{name}", "joint", (x - end, x + .025), (1.136, 1.19), (w - .028, w + .028), .014)
    for name, x in (("upper", 1.295), ("lower", .345)): box(p, f"rail-{name}", f"rail-{name}", "joint", (x, x + .06), (1.146, 1.196), (-.505, .505), .014)
    plate(p, "module-glass", "module", "glass", -.03, 0.0, rim, role="body")
    plate(p, "module-glass-deep", "module", "deep", -.004, .006, [(1.63, -.475, K), (1.632, 0.0), (1.63, .475, K), (1.2, .472), (.86, .45), (.8, .39), (1.02, .27), (1.22, .06), (1.36, -.16), (1.48, -.42)])
    plate(p, "module-glass-light", "module", "pane", -.004, .005, [(.14, .4, K), (.3, .27), (.52, .02), (.6, -.24, K), (.42, 0.0), (.2, .26)])
    plate(p, "module-back", "module-back", "back", -.056, -.03, rim, role="body")
    plate(p, "module-back-touch", "module-back", "back2", -.068, -.05, [(.02, -.475, K), (.6, -.472), (1.08, -.44), (1.04, -.36), (.72, -.33), (.5, -.2), (.34, -.02), (.24, .2), (.12, .27), (.03, .1)])
    box(p, "junction-box", "module-back", "box", (1.435, 1.565), (1.14, 1.178), (-.068, .068), .016)


def s500(p):
    s, FP = p.s, (F_, P_)
    s.ground(E_, "ground", ROOT, [(-.25, 0.0), (.9, .04), (2.2, 0.0), (1.9, -.16), (.2, -.17)])
    s.ground(F_, "ground", ROOT, [(-.72, 0.0), (.1, .04), (1.0, 0.0), (.7, -.16), (-.5, -.17)])
    s.ground(P_, "ground", ROOT, [(.3, -.53), (1.73, -.54), (1.75, .2), (1.94, -.1), (1.84, -.72), (.8, -.74)])
    lay(p, E_, "pallet", "pallet", "wood2", 1, [(0.0, 0.0, K), (.19, 0.0, K), (.2, .075, K), (.74, .075, K), (.75, 0.0, K), (.95, 0.0, K), (.96, .075, K), (1.5, .075, K), (1.51, 0.0, K), (1.7, 0.0, K), (1.7, .16, K), (0.0, .16, K)])
    lay(p, E_, "stack", "stock", "alu", 2, [(.025, .15, K), (.9, .165), (1.675, .15, K), (1.69, .6), (1.675, 1.104, K), (.8, 1.09), (.025, 1.104, K), (.04, .6)], role="body")
    lay(p, E_, "stack-shade", "stock", "cool", 2.1, [(.2, .17, K), (.95, .178), (1.662, .168, K), (1.674, .5), (1.668, .79, K), (1.44, .63), (1.1, .47), (.66, .29)])
    lay(p, E_, "module", "module", "deep", 5, [(.02, 1.1, K), (.8, 1.09), (1.68, 1.1, K), (1.68, 1.21, K), (.9, 1.2), (.02, 1.21, K)])
    lay(p, E_, "leg-upper", "leg-upper", "joint", 4.5, quad(.511, 1.31, 1.1, 1.2))
    lay(p, E_, "leg-lower", "leg-lower", "joint", 4.5, quad(.036, .37, 1.1, 1.2))
    lay(p, F_, "pallet", "pallet", "wood2", 1, [(-.505, 0.0, K), (-.36, 0.0, K), (-.35, .075, K), (-.08, .075, K), (-.075, 0.0, K), (.075, 0.0, K), (.08, .075, K), (.35, .075, K), (.36, 0.0, K), (.505, 0.0, K), (.505, .16, K), (-.505, .16, K)])
    lay(p, F_, "stack", "stock", "alu", 2, [(-.49, .15, K), (0.0, .165), (.49, .15, K), (.505, .6), (.49, 1.104, K), (0.0, 1.09), (-.49, 1.104, K), (-.504, .6)], role="body")
    lay(p, F_, "stack-shade", "stock", "cool", 2.1, [(-.4, .17, K), (.05, .178), (.478, .168, K), (.49, .4), (.485, .64, K), (.33, .5), (.12, .41), (-.16, .25)])
    lay(p, P_, "pallet", "pallet", "wood2", 1, quad(0.0, 1.7, -.505, .505))
    lay(p, P_, "stack-top", "stock", "glass", 2, quad(.025, 1.675, -.495, .495, (.015, -.012, -.015, .012)))
    lay(p, P_, "stack-drop", "stock", "deep", 2.1, [(.76, -.35), (1.15, -.405), (1.53, -.39), (1.6, -.18), (1.56, .06), (1.42, .09), (1.22, -.04), (.96, -.19)])
    rim = quad(0.0, 1.65, -.495, .495, (.015, -.012, -.015, .012))
    for k in (1, 2): face(p, FP, f"glass-paper-{k}", "module", "pane", 4.8 + k * .01, -.075, -.007, quad(.015, 1.635, -.48, .48))
    face(p, FP, "glass", "module", "glass", 5, -.1, -.0065, rim)
    face(p, (F_,), "glass-drop", "module", "deep", 5.1, -.006, -.004, [(1.5, -.3), (1.57, .04), (1.53, .36), (1.24, .41), (.96, .38), (.93, .28), (1.08, .08), (1.28, -.16)])
    face(p, (P_,), "glass-drop", "module", "deep", 5.1, -.006, -.004, [(1.5, .3), (1.57, -.04), (1.53, -.36), (1.24, -.41), (.96, -.38), (.93, -.28), (1.08, -.08), (1.28, .16)])
    for k in (1, 2, 3): face(p, (P_,), f"back-paper-{k}", "module-back", "hide", 5.8 + k * .01, -.08, -.0075, quad(.01, 1.64, -.485, .485))
    face(p, (P_,), "back", "module-back", "back", 6, -.1, -.0075, rim, role="body")
    face(p, (P_,), "back-drop", "module-back", "back2", 6.1, -.101, -.0075, [(.12, -.385), (.5, -.405), (.9, -.36), (.76, -.2), (.5, -.05), (.26, .09), (.11, .05), (.075, -.18)])
    for name, end, x in (("upper", .772, 1.283), ("lower", .297, .333)):
        for side, w in (("right", -.39), ("left", .39)):
            for view, z in ((F_, 4.5), (P_, 6.8)): face(p, (view,), f"leg-{name}-{side}", f"leg-{name}", "joint", z, -.035, .065, quad(-.02, end, w - .05, w + .05))
            box(p, f"leg-{name}-{side}", f"leg-{name}", "joint", (x - end, x + .02), (1.11, 1.206), (w - .05, w + .05), .02)
    box(p, "pallet-deck", "pallet", "wood2", (0.0, 1.7), (.07, .16), (-.505, .505), .02)
    for name, z in (("right", (-.505, -.36)), ("centre", (-.075, .075)), ("left", (.36, .505))): box(p, f"pallet-feet-{name}", "pallet", "wood2", (0.0, .19), (0.0, .1), z, .02, repeat={"count": 3, "translation": [.755, 0, 0]})
    box(p, "stack", "stock", "alu", (.028, 1.66), (.14, 1.1), (-.475, .475), .05)
    flank(p, E_, "shade-right", "stock", "cool", -.492, -.44, [(.2, .15, K), (1.656, .15, K), (1.656, .79, K), (1.44, .63), (1.1, .47), (.66, .29)])
    flank(p, F_, "shade-front", "stock", "cool", 1.62, 1.677, [(-.4, .15, K), (.471, .15, K), (.471, .64, K), (.33, .5), (.12, .41), (-.16, .25)])
    flank(p, E_, "shade-left", "stock", "cool", .44, .492, [(.032, .15, K), (1.36, .15, K), (.96, .28), (.58, .43), (.26, .56), (.032, .7, K)])
    plate(p, "stack-glass", "stock", "glass", .93, .958, quad(.03, 1.62, -.46, .46), role="body")
    plate(p, "stack-glass-drop", "stock", "deep", .95, .9605, [(.735, -.35), (1.125, -.405), (1.505, -.39), (1.575, -.18), (1.535, .06), (1.395, .09), (1.195, -.04), (.935, -.19)])
    plate(p, "module-glass", "module", "glass", -.05, 0.0, rim, role="body")
    plate(p, "module-glass-drop", "module", "deep", -.004, .012, [(1.52, -.32), (1.6, .04), (1.55, .39), (1.24, .43), (.94, .39), (.92, .28), (1.08, .08), (1.28, -.17)])
    plate(p, "module-back", "module-back", "back", -.085, -.05, rim, role="body")
    plate(p, "module-back-drop", "module-back", "back2", -.105, -.08, [(.1, -.4), (.5, -.425), (.92, -.37), (.77, -.2), (.5, -.04), (.26, .1), (.1, .06), (.055, -.18)])


SHEETS = [
    (50, s50,
     [("The stack is one pale neutral wash; its twenty-three joints are dragged across it as dry brush lines of uneven length, the cool shade pools low on the right and a few frame edges at the upper left stay bare paper. The loose module carries the picture: ochre back with box and cable loops, and a face of sixty cells painted one by one in two loads of ultramarine.", "Der Stapel ist eine blasse neutrale Lavierung; seine dreiundzwanzig Fugen sind als trockene Pinselstriche ungleicher Länge darübergezogen, der kühle Schatten sammelt sich unten rechts und einige Rahmenkanten oben links bleiben blankes Papier. Das lose Modul trägt das Bild: ockerfarbene Rückseite mit Dose und Kabelschlaufen und eine Vorderseite aus sechzig einzeln gemalten Zellen in zwei Tönen Ultramarin."),
      ("Overall sizes of the asset; joints painted 11 to 14 mm, cells 140 mm with 19 mm of bare paper between them, straps 19 mm, cables 12 mm.", "Gesamtmaße des Objekts; Fugen 11 bis 14 mm gemalt, Zellen 140 mm mit 19 mm blankem Papier dazwischen, Bänder 19 mm, Kabel 12 mm."),
      ("Blocks are sienna, boards greyed; frame lips and back flange are one border; three scuffs per board corner become paper flecks.", "Klötze sind Siena, Bretter vergraut; Rahmenlippe und hinterer Flansch sind ein Rand; je drei Schürfstellen am Kantenschutz werden Papierflecken."),
      ("Rail slots, hinge brackets in the drawing, tube walls, screws.", "Schienennuten, Gelenkwinkel in der Zeichnung, Rohrwände, Schrauben.")],
     [("Twenty-three softened frames float round a dark core, so every joint is a real shadow; the cool shade is a flight of blue strips laid on the lower frames; the top module is a hollow frame with cells on one side and the yellowed sheet, box and cables sunk in the other.", "Dreiundzwanzig weiche Rahmen liegen um einen dunklen Kern, sodass jede Fuge ein echter Schatten ist; der kühle Schatten ist eine Treppe blauer Streifen auf den unteren Rahmen; das oberste Modul ist ein hohler Rahmen mit Zellen auf der einen und versenkter vergilbter Folie, Dose und Kabeln auf der anderen Seite."),
      ("Frames 29 mm high in the 40 mm pitch; blue strips 4 mm, sienna touches 2 to 4 mm proud.", "Rahmen 29 mm hoch im 40-mm-Raster; blaue Streifen 4 mm, Sienatupfer 2 bis 4 mm vorstehend."),
      ("Cables are short round strokes; protectors are two thin boards each.", "Kabel sind kurze runde Striche; der Kantenschutz besteht aus je zwei dünnen Platten."),
      ("Hidden laminates of the strapped modules, scuffs, pencil strokes, ground wash.", "Verdeckte Laminate der umreiften Module, Schürfstellen, Bleistiftstriche, Bodenlavierung.")]),
    (100, s100,
     [("Every second joint is dragged, broader and looser; the face of the module is a mosaic of fifteen large cells, its back an ochre sheet with a pooled corner and two browned patches.", "Jede zweite Fuge ist gezogen, breiter und lockerer; die Vorderseite des Moduls ist ein Mosaik aus fünfzehn großen Zellen, die Rückseite eine ockerfarbene Folie mit gesammelter Ecke und zwei gebräunten Flecken."),
      ("Joints 25 to 31 mm, straps 32 mm, cables 24 mm, legs 35 mm, protectors 70 mm wide.", "Fugen 25 bis 31 mm, Bänder 32 mm, Kabel 24 mm, Beine 35 mm, Kantenschutz 70 mm breit."),
      ("Two modules share one layer, four cells one tile, deck and cross boards one band with six dark gaps; each cable is one bent stroke.", "Zwei Module teilen eine Lage, vier Zellen eine Kachel, Deck- und Querbretter sind ein Band mit sechs dunklen Fugen; jedes Kabel ist ein gebogener Strich."),
      ("Connectors, label ghost, clamp bites, leg feet and brackets, pencil details.", "Stecker, Etikettenschatten, Klemmenabdrücke, Füße und Winkel der Beine, Bleistiftdetails.")],
     [("Eleven thick layers with deep joints round a dark core, seven steps of blue on three sides, a hollow top module with large tiles.", "Elf dicke Lagen mit tiefen Fugen um einen dunklen Kern, sieben blaue Stufen auf drei Seiten, ein hohles oberstes Modul mit großen Kacheln."),
      ("Layers 52 mm in the 80 mm pitch; second touches 7 to 10 mm proud.", "Lagen 52 mm im 80-mm-Raster; zweite Tupfer 7 bis 10 mm vorstehend."),
      ("Rails and legs are plain soft bars; the straps stand 13 mm thick.", "Schienen und Beine sind glatte weiche Stäbe; die Bänder sind 13 mm dick."),
      ("Clamp bites, connectors, brackets, feet, ground wash.", "Klemmenabdrücke, Stecker, Winkel, Füße, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: sienna pallet with two fork openings, neutral stack, ochre back or blue face of the loose module; three broad joints and one light keep the stack layered.", "Eine Lavierung je Masse: sienafarbene Palette mit zwei Gabelöffnungen, neutraler Stapel, ockerfarbene Rückseite oder blaue Vorderseite des losen Moduls; drei breite Fugen und ein Licht halten den Stapel geschichtet."),
      ("Joints and straps about 60 mm (0.3 mm on paper), module 58 mm thick instead of 40, legs 54 to 60 mm.", "Fugen und Bänder etwa 60 mm (0,3 mm auf dem Papier), Modul 58 mm dick statt 40, Beine 54 bis 60 mm."),
      ("Six modules form one layer; the cells melt into one swayed pool of ultramarine under one paper reflection.", "Sechs Module bilden eine Lage; die Zellen verschmelzen zu einer geschwungenen Ultramarinfläche unter einem Papierreflex."),
      ("Edge protectors, girth strap, cables, cell grid, browned patches, pencil details.", "Kantenschutz, Gurtband, Kabel, Zellraster, gebräunte Flecken, Bleistiftdetails.")],
     [("Four swollen layers round a dark core with a blue touch on each of the lower three, green straps, and a two-faced module, blue below and ochre above.", "Vier geschwollene Lagen um einen dunklen Kern mit je einem blauen Tupfer auf den unteren drei, grüne Bänder und ein zweiseitiges Modul, unten blau und oben ocker."),
      ("Touches 15 to 25 mm proud; module 56 mm, rails and legs 50 to 60 mm.", "Tupfer 15 bis 25 mm vorstehend; Modul 56 mm, Schienen und Beine 50 bis 60 mm."),
      ("The pallet is one deck on nine soft feet; frame and laminate are one sheet per side.", "Die Palette ist ein Deck auf neun weichen Füßen; Rahmen und Laminat sind eine Tafel je Seite."),
      ("Protectors, girth, cables, ground wash.", "Kantenschutz, Gurtband, Kabel, Bodenlavierung.")]),
    (500, s500,
     [("A pale blot with one cool blue shade that climbs from the pallet to the right edge, a sienna comb under it and one ultramarine stroke on top: the loose module, the sign of the object.", "Ein blasser Fleck mit einem kühlen blauen Schatten, der von der Palette zur rechten Kante ansteigt, darunter ein sienafarbener Kamm und obenauf ein Ultramarinstrich: das lose Modul, das Zeichen des Objekts."),
      ("Module and legs painted 100 to 110 mm (0.2 mm on paper), pallet 160 mm high with openings of 75 mm.", "Modul und Beine 100 bis 110 mm gemalt (0,2 mm auf dem Papier), Palette 160 mm hoch mit Öffnungen von 75 mm."),
      ("Only the stack, and in plan the ochre back, carries the pencil; the rails go into the module.", "Nur der Stapel und im Grundriss die ockerfarbene Rückseite tragen den Bleistift; die Schienen gehen im Modul auf."),
      ("Joints, straps, protectors, junction box, cables, every trace of use.", "Fugen, Bänder, Kantenschutz, Anschlussdose, Kabel, alle Gebrauchsspuren.")],
     [("One softened block with a cool blue shade that climbs to the edge on three sides, a deck on nine feet and a two-faced module on four legs.", "Ein weicher Block mit einem kühlen blauen Schatten auf drei Seiten, der zur Kante ansteigt, ein Deck auf neun Füßen und ein zweiseitiges Modul auf vier Beinen."),
      ("Shades 17 mm proud and flush with the edges of the block, legs 100 mm thick so that they still stand when the module is set up.", "Schatten 17 mm vorstehend und bündig mit den Kanten des Blocks, Beine 100 mm dick, damit sie beim aufgestellten Modul noch stehen."),
      ("Rails, frame and laminate are the two halves of the module.", "Schienen, Rahmen und Laminat sind die beiden Hälften des Moduls."),
      ("Joints, straps, protectors, box, cables, ground wash.", "Fugen, Bänder, Kantenschutz, Dose, Kabel, Bodenlavierung.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
