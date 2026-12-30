"""🍄 Used roof exhaust fan in aquarell at 1:50, 1:100, 1:200 and 1:500: a wide pale mushroom hat with a cool crescent low on the right, a blue cage with the dark wheel behind pencil hoops, one sepia strap over the crown, two green lifting belts, an ochre pallet, and beside it the new roof curb as a pale zinc box round a dark well. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, spline, blob, stroke, lathe, cut
from garden import Garden, orient
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-roof-exhaust-fan", "floor"
AL, GS, MH, GP, CS, WD, SS, PW = "aluminium", "galvanised-steel", "motor-housing", "grey-plastic", "cable-sheath", "softwood", "steel-strap", "polyester-webbing"
INK = {"hat": (AL, "neutral-tint-pale", .8), "hat2": (AL, "shadow-blue", .8), "hat3": (AL, "neutral-tint", .5), "light": (AL, "paper", .95), "grease": (AL, "sepia", .5), "scratch": (AL, "ultramarine", .6),
       "zinc": (GS, "ultramarine-pale", .8), "zinc2": (GS, "neutral-tint", .55), "cut": (GS, "burnt-sienna", .7), "wheel": (GS, "neutral-tint", .6), "wheel2": (GS, "sepia", .5), "light-zinc": (GS, "paper", .8), "well": (GS, "neutral-tint", .6), "well2": (GS, "sepia", .45),
       "motor": (MH, "neutral-tint", .55), "box": (GP, "paper", .95), "box2": (GP, "shadow-blue", .8), "knob": (GP, "neutral-tint", .6), "cable": (CS, "sepia", .5),
       "wood": (WD, "yellow-ochre-pale", .88), "wood2": (WD, "yellow-ochre", .66), "warm": (WD, "burnt-sienna-pale", .88), "warm2": (WD, "burnt-sienna", .62),
       "strap": (SS, "sepia", .5), "belt": (PW, "sap-green", .7), "belt2": (PW, "sap-green-pale", .85)}
NOTES = text("Used roof exhaust fan strapped on its pallet beside a new roof curb, painted wet: the spun aluminium hat stays a pale grey wash with a cool blue crescent on the turn-away and bare paper where the light and the chalky patches lie, the cage is a blue breath with the dark wheel behind pencil hoops, a sepia steel strap crosses the crown, two lifting belts of sap green hang over the shoulder, the pallet is ochre and sienna, and the curb is pale zinc with an ochre timber frame round a dark well. The green of the belts and the ochre of the wood are chosen by the painter.",
             "Gebrauchter Dachventilator, auf seine Palette gebunden, neben einem neuen Dachsockel, nass gemalt: der gedrückte Aluminiumhut bleibt eine hellgraue Lavierung mit kühler blauer Mondsichel auf der abgewandten Seite"
             " und blankem Papier, wo das Licht und die kreidigen Stellen liegen, der Korb ist ein blauer Hauch mit dem dunklen Laufrad hinter Bleistiftreifen, ein Stahlband in Sepia quert den Scheitel,"
             " zwei saftgrüne Hebebänder hängen über der Schulter, die Palette ist Ocker und Siena, der Sockel helles Zink mit ockerfarbenem Holzrahmen um einen dunklen Schacht."
             " Das Grün der Bänder und den Ocker des Holzes hat der Maler gewählt.")
SEEN = {"E": E_, "F": F_, "P": P_}
SWEEP = {"E": "w", "F": "u", "P": "v"}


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


def bent(points, steps=3):
    """🌊 The hand-placed points of a band with softly bent stretches between them."""
    out, last = [], len(points) - 1
    for i in range(last):
        a, b, c, d = points[max(0, i - 1)], points[i], points[i + 1], points[min(last, i + 2)]
        for k in range(steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in range(len(b))))
    return [*out, points[-1]]


def band(p, zs, id, bone, ink, points, rx, ry):
    """🎗️ One brush line of flat section through points (u, v, w) of a bone that turns, the same body in the drawing and in the model."""
    material, swatch, tone = INK[ink]
    for key, z in zs.items(): p.tube(id, bone, [(*q, rx, ry, 6) for q in points], swatch, material, tone, z, line=False, views=(SEEN[key],), solid=False, tips=False)
    p.tube(id, bone, [(*q, rx, ry, 6) for q in points], swatch, material, tone, 0, line=False, views=(), tips=False)


def model(p, id, bone, ink, axis, outline, lo, hi, role="body", holes=()):
    """✂️ A body cut from a hand-drawn outline in the frame of its bone."""
    material, swatch, tone = INK[ink]
    swap = (lambda q: q) if axis == "w" else (lambda q: (q[1], q[0]))
    taken = {solid["id"] for solid in p.solids}
    if id in taken: id = next(f"{id}-{i}" for i in range(2, 99) if f"{id}-{i}" not in taken)
    p.add(cut(id, bone, material, swatch, [swap(q) for q in smooth(outline)], {"w": "xy", "v": "zx", "u": "yz"}[axis], lo, hi, role=role, tone=tone, holes=[[[round(c, 5) for c in swap(q)] for q in smooth(hole)] for hole in holes] or None))


def sweep(p, zs, id, bone, ink, axis, outline, lo, hi, role="body", holes=(), solid=True, under=0):
    """🖌️ One wash in the frame of its bone, swept from lo to hi: axis w takes (u, v), axis v takes (u, w), axis u takes (w, v); `zs` names the paint order of every view that shows it, `under` lays opaque paper below."""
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


def origin(p, bone):
    return p.s.bones[bone]["frame"]["o"]


def wash(p, view, id, bone, ink, outline, z, lo, hi, role="body", holes=(), solid=True, under=0):
    """💧 A wash drawn in one view in world metres and swept through its true depth."""
    o = origin(p, bone)
    a, b, c = {"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}[view]
    carry = lambda loop: [(q[0] - o[a], q[1] - o[b], *q[2:]) for q in loop]
    sweep(p, {view: z}, id, bone, ink, SWEEP[view], carry(outline), lo - o[c], hi - o[c], role, [carry(hole) for hole in holes], solid, under)


def touch(p, view, id, bone, ink, outline, z, lo, hi, solid=True):
    """🌘 A second touch without a line."""
    wash(p, view, id, bone, ink, outline, z, lo, hi, role="texture", solid=solid)


def bar(p, id, bone, ink, zs, x, y, z, bow=(0, 0, 0, 0), of="P", role="body", hole=None, under=0, solid=True):
    """🪵 A member between hand-chosen faces with swayed edges in every view named in `zs`; the body is cut from the view `of`."""
    spans = {"E": (x, y, z), "F": (z, y, x), "P": (x, z, y)}
    for key, order in zs.items():
        a, b, c = spans[key]
        wash(p, key, id, bone, ink, quad(*a, *b, bow), order, *c, role=role, holes=(hole,) if hole and key == "P" else (), solid=False, under=under)
    if solid:
        a, b, c = spans[of]
        o, (i, j, k) = origin(p, bone), {"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}[of]
        move = lambda loop: [(q[0] - o[i], q[1] - o[j], *q[2:]) for q in loop]
        model(p, id, bone, ink, SWEEP[of], move(quad(*a, *b, bow)), c[0] - o[k], c[1] - o[k], role, (move(hole),) if hole else ())


def line(p, view, id, bone, points, z, depth, radius=None, material=GS):
    """✏️ An open pencil stroke at its true depth; `radius` gives it a graphite wire in the model."""
    o = origin(p, bone)
    a, b, c = {"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}[view]
    place = (lambda q: (q[1] - o[b], q[0] - o[a])) if view == "F" else (lambda q: (q[0] - o[a], q[1] - o[b]))
    d = spline([place(q) for q in (*points, *((q[0] + .002, q[1] + .002) for q in points[::-1]))], False, {len(points) - 1, len(points)})
    p.s._add(SEEN[view], {"id": id, "bone": bone, "role": "detail", "z": z, "filled": False, "tone": .35, "swatch": "graphite", "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": SWEEP[view], "z0": n(depth - o[c] - .002), "z1": n(depth - o[c] + .002)}})
    if radius:
        at = {"E": lambda q: (q[0], q[1], depth), "F": lambda q: (depth, q[1], q[0]), "P": lambda q: (q[0], depth, q[1])}[view]
        for k, (q, r) in enumerate(zip(points, points[1:])): p.add(stroke(f"{id}-{k}", bone, material, "graphite", p.local(bone, at(q)), p.local(bone, at(r)), radius, radius, role="detail", tone=.35))


def spun(p, id, bone, ink, profile, role="body", at=(0, 0), axis=(0, 1, 0), base=0.0):
    """🏺 A turned body of the model about a vertical axis: hand-placed (height, radius) in world metres."""
    o = origin(p, bone)
    material, swatch, tone = INK[ink]
    if bone == "impeller": p.add(lathe(id, bone, material, swatch, [[h - o[1], r] for h, r in profile], [1, 0, 0], (0, 0, 0), role=role, tone=tone))
    else: p.add(lathe(id, bone, material, swatch, [[h - o[1], r] for h, r in profile], [0, 1, 0], (at[0] - o[0], 0, at[1] - o[2]), role=role, tone=tone))


def shell(outer, wall):
    """🎩 The closed loop of a hollow hat from its outer (height, radius) points and the wall thickness."""
    inner = [(h - (wall if r < .3 else wall * .4), max(r - (wall if r > .1 else 0), 0)) for h, r in outer[1:]]
    first = (outer[0][0], outer[0][1] - wall)
    return [*outer, *inner[::-1], first, outer[0]]


def glide(p, id, ink, outer, points, thick, steps=3):
    """🌙 One brush stroke laid round the hat as a soft lens: hand-placed (degrees from ahead to the left, height, half breadth) on the turned profile `outer`."""
    material, swatch, tone = INK[ink]
    placed = []
    for a, h, breadth in bent(points, steps):
        (h0, r0), (h1, r1) = next((q, w) for q, w in zip(outer, outer[1:]) if q[0] <= h <= w[0])
        radius, length = r0 + (r1 - r0) * (h - h0) / (h1 - h0), math.hypot(h1 - h0, r1 - r0)
        c, d, up, out = math.cos(math.radians(a)), math.sin(math.radians(a)), (h1 - h0) / length, (r1 - r0) / length
        slope, normal, along = (out * c, up, out * d), (-up * c, out, -up * d), (-d, 0, c)
        placed.append({"at": [round(q, 5) for q in p.local("unit", (radius * c, h, radius * d))], "rx": round(max(breadth, .002), 5), "ry": round(max(thick * min(1, breadth / thick / 2.5), .001), 5),
                       "rotation": [round(q, 6) for q in orient([[slope[k], normal[k], along[k]] for k in range(3)])]})
    p.add({"id": id, "kind": "loft", "bone": "unit", "material": material, "role": "texture", "tone": tone, "swatch": swatch, "sections": placed, "capStart": True, "capEnd": True})


def spot(p, id, ink, x, h, z, slope, along, across, thick):
    """🕊️ A flat spot on the slope of the hat, tilted outward by `slope` degrees."""
    r, a = math.hypot(x, z), math.radians(slope) / 2
    q = [z / r * math.sin(a), 0, -x / r * math.sin(a), math.cos(a)]
    material, swatch, tone = INK[ink]
    p.add(blob(id, "unit", material, swatch, p.local("unit", (x, h, z)), (along, thick, across), role="texture", tone=tone, q=q))


def wires(p, id, count, first, radius, y0, y1, r):
    """🪺 The upright wires of the bird guard as thin graphite strokes round the axis."""
    for k in range(count):
        a = math.radians(first + 360 / count * k)
        p.add(stroke(f"{id}-{k}", "guard", GS, "graphite", p.local("guard", (radius * math.cos(a), y0, radius * math.sin(a))), p.local("guard", (radius * math.cos(a), y1, radius * math.sin(a))), r, r, role="detail", tone=.35))


def hoop(p, id, y, radius, r):
    """⭕ One turned hoop of the guard."""
    p.add(lathe(id, "guard", GS, "graphite", [[y - .144 - r, radius - r], [y - .144 + r, radius - r], [y - .144 + r, radius + r], [y - .144 - r, radius + r], [y - .144 - r, radius - r]], [0, 1, 0], (0, 0, 0), role="detail", tone=.35))


def straps(p, left, right, half, wide, zs):
    """🎗️ Both halves of the steel strap in the plane x 0.15 m, each on its own bone: hand-placed (left, up) points from the deck edge to the crown."""
    for name, path, side in (("left", left, .3), ("right", right, -.3)):
        band(p, zs[name], f"strap-{name}", f"strap-{name}", "strap", [(0, y - .144, z - side) for z, y in bent(path)], wide, half)


def belts(p, front, rear, half, wide, run, eye, eyehalf, thick, zs):
    """🪢 Both lifting belts: two legs up the side of the fan to the shoulder, the run under the base plate and the folded eye with its two arms."""
    for name, y in (("left", .156), ("right", .18)):
        bone, z = f"sling-{name}", zs[name]
        for part, path in (("front", front), ("rear", rear)): band(p, z[part], f"{bone}-{part}", bone, "belt", [(a, b - y, 0) for a, b in bent(path)], half, wide)
        band(p, z["run"], f"{bone}-run", bone, "belt", [(-.3, .144 - y - run / 2, 0), (.3, .144 - y - run / 2, 0)], wide, run / 2)
        for arm, points in (("rear", eye[:2]), ("front", eye[:0:-1])): band(p, z["eye"], f"{bone}-eye-{arm}", f"{bone}-eye", "belt", [(*q[:2], 0) for q in points], eyehalf, thick)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.43, 0.0), (-.1, .006), (.3, 0.0), (.5, .005), (.56, -.02), (.1, -.03), (-.4, -.025)])
    s.ground(E_, "ground-curb", ROOT, [(-1.4, 0.0), (-1.0, .005), (-.6, 0.0), (-.47, -.012), (-.8, -.028), (-1.36, -.022)])
    s.ground(F_, "ground", ROOT, [(-.44, 0.0), (-.1, .006), (.3, 0.0), (.5, .005), (.56, -.02), (.1, -.03), (-.4, -.025)])
    s.ground(P_, "ground", ROOT, [(-.3, -.302), (.1, -.315), (.41, -.3), (.408, .05), (.42, .22), (.47, -.02), (.46, -.36), (.2, -.4), (-.2, -.36)])
    s.ground(P_, "ground-curb", ROOT, [(-1.3, -.42), (-.9, -.425), (-.54, -.42), (-.535, 0.0), (-.54, .3), (-.49, 0.0), (-.5, -.47), (-.9, -.49), (-1.24, -.46)])

    bar(p, "curb-wall", "curb", "zinc", {"F": .3}, (-1.253, -.68), (.01, .4), (-.293, .293), (0, .003, 0, -.003), solid=False)
    wash(p, "E", "curb-wall", "curb", "zinc", quad(-1.253, -.667, .01, .4, (0, .003, 0, -.003)), 1, -.28, .28, solid=False)
    touch(p, "E", "curb-light", "curb", "light-zinc", [(-1.236, .36), (-1.2, .374), (-1.06, .33), (-1.11, .25), (-1.17, .17), (-1.225, .12), (-1.238, .23)], 1.05, -.296, -.29)
    bar(p, "curb-wall-body", "curb", "zinc", {}, (-1.253, -.667), (.01, .4), (-.293, .293), (.002, .002, -.002, .002), hole=quad(-1.205, -.715, -.245, .245))
    bar(p, "curb-frame", "curb", "wood", {"E": 1.2, "F": .35, "P": 1.5}, (-1.2515, -.6685), (.398, .427), (-.291, .291), (.001, .001, -.001, -.001), hole=quad(-1.205, -.715, -.245, .245, (.002, -.002, .003, 0)))
    bar(p, "curb-flange", "curb", "zinc", {"E": 1.1, "F": .32, "P": 1}, (-1.38, -.54), (0.0, .013), (-.42, .42), (.002, .002, -.002, .002))
    touch(p, "E", "curb-shade", "curb", "zinc2", [(-.672, .018, K), (-.671, .2), (-.676, .378, K), (-.7, .24), (-.752, .12), (-.88, .05), (-1.08, .018, K)], 1.15, -.298, -.288)
    touch(p, "E", "curb-cool", "curb", "hat2", [(-1.246, .392, K), (-1.02, .39), (-.69, .392, K), (-.86, .372), (-1.1, .378)], 1.12, -.297, -.288)
    touch(p, "F", "curb-shade", "curb", "zinc2", [(.287, .018, K), (.288, .22), (.284, .38, K), (.262, .25), (.21, .12), (.1, .05), (-.1, .018, K)], .31, -.672, -.662)
    line(p, "E", "curb-seam-1", "curb", [(-1.13, .03), (-1.127, .2), (-1.131, .384)], 1.3, -.296, .003)
    line(p, "E", "curb-seam-2", "curb", [(-.8, .1), (-.803, .25), (-.799, .386)], 1.3, -.296, .003)
    touch(p, "P", "curb-well", "curb", "well", quad(-1.203, -.717, -.243, .243, (.003, -.003, -.003, .003)), 1.1, .012, .02)
    touch(p, "P", "curb-well-core", "curb", "well2", [(-1.198, -.13, K), (-1.198, .238, K), (-.8, .237, K), (-.95, .18), (-1.1, .13), (-1.16, .02)], 1.2, .02, .026)
    touch(p, "P", "curb-frame-shade", "curb", "wood2", [(-.669, -.288, K), (-.668, .1), (-.672, .27, K), (-.69, .05), (-.708, -.24, K), (-.95, -.262), (-1.2, -.288, K)], 1.6, .422, .4292)
    for k, (a, b) in enumerate((((-1.252, .29), (-1.207, .247)), ((-.668, .29), (-.713, .247)), ((-1.252, -.29), (-1.207, -.247)), ((-.668, -.29), (-.713, -.247))), 1): line(p, "P", f"curb-mitre-{k}", "curb", [a, b], 1.7, .4268, .0024, WD)
    touch(p, "P", "curb-flange-shade", "curb", "zinc2", [(-.546, -.414, K), (-.544, -.1), (-.55, .25, K), (-.575, -.05), (-.61, -.35), (-.9, -.385), (-1.22, -.414, K)], 1.05, .012, .018)

    for tag, z0, z1, bow in (("near", -.3, -.2, (0, .002, .002, -.002)), ("mid", -.05, .05, (.001, .002, -.002, .002)), ("far", .2, .3, (0, -.002, .002, .001))):
        bar(p, f"bottom-board-{tag}", "pallet", "wood", {"E": 2, "F": 2} if tag == "near" else {"F": 2}, (-.4, .4), (0.0, .022), (z0, z1), bow, under=1)
        for i, (x0, x1) in enumerate(((-.4, -.3), (-.05, .05), (.3, .4))):
            bar(p, f"block-{tag}-{i}", "pallet", "warm", {**({"E": 2.1} if tag == "near" else {}), **({"F": 2.1} if i == 2 else {})}, (x0, x1), (.022, .1), (z0, z1), (0, .002, 0, -.002), under=1)
    for i, (x0, x1) in enumerate(((-.4, -.3), (-.05, .05), (.3, .4))):
        bar(p, f"stringer-{i}", "pallet", "wood", {"E": 2.2, "P": 2, **({"F": 2.2} if i == 2 else {})}, (x0, x1), (.1, .122), (-.3, .3), (0, .002, .001, -.002), under=1)
    decks = ((-.3, -.2, (.002, .002, -.002, .003)), (-.175, -.075, (-.002, .003, .002, .001)), (-.05, .05, (.001, -.002, .003, -.002)), (.075, .175, (.003, .002, 0, .002)), (.2, .3, (-.002, .001, -.002, .002)))
    for k, (z0, z1, bow) in enumerate(decks, 1):
        bar(p, f"deck-{k}", "pallet", "wood", {"F": 2.3, "P": 2.3, **({"E": 2.3} if k == 1 else {})}, (-.4, .4), (.122, .144), (z0, z1), bow, under=1)
    touch(p, "E", "block-shade-0", "pallet", "warm2", [(-.303, .026, K), (-.302, .06), (-.306, .096, K), (-.325, .06), (-.36, .026, K)], 2.15, -.306, -.3)
    touch(p, "E", "block-shade-1", "pallet", "warm2", [(.046, .026, K), (.047, .07), (.03, .096, K), (.018, .055), (-.03, .026, K)], 2.15, -.306, -.3)
    touch(p, "E", "block-shade-2", "pallet", "warm2", [(.396, .026, K), (.397, .06), (.394, .097, K), (.35, .078), (.36, .05), (.33, .026, K)], 2.15, -.306, -.3)
    touch(p, "F", "block-end-1", "pallet", "warm2", [(-.204, .026, K), (-.203, .07), (-.21, .097, K), (-.23, .06), (-.27, .026, K)], 2.15, .4, .406)
    touch(p, "F", "block-end-2", "pallet", "warm2", [(.046, .026, K), (.047, .06), (.042, .096, K), (.02, .07), (-.01, .026, K)], 2.15, .4, .406)
    touch(p, "F", "block-end-3", "pallet", "warm2", [(.296, .026, K), (.297, .07), (.293, .097, K), (.262, .082), (.255, .05), (.225, .026, K)], 2.15, .4, .406)
    touch(p, "E", "board-split-stain", "pallet", "warm2", [(.18, .003, K), (.3, .003), (.394, .003, K), (.39, .013), (.31, .011)], 2.05, -.305, -.3)
    touch(p, "E", "deck-near-shade", "pallet", "wood2", [(.396, .125, K), (.396, .141, K), (.28, .134), (.12, .125, K)], 2.35, -.305, -.3)
    line(p, "E", "board-split", "pallet", [(.09, .013), (.2, .011), (.3, .016), (.396, .014)], 2.4, -.304, .0024, WD)
    touch(p, "P", "deck-shade-1", "pallet", "wood2", [(.395, -.296, K), (.397, -.25), (.394, -.21, K), (.33, -.235), (.2, -.27), (-.05, -.296, K)], 2.4, .144, .149)
    touch(p, "P", "deck-shade-2", "pallet", "wood2", [(.396, -.17, K), (.394, -.12), (.396, -.08, K), (.36, -.12), (.25, -.152), (.05, -.17, K)], 2.4, .144, .149)
    touch(p, "P", "deck-shade-4", "pallet", "wood2", [(.396, .08, K), (.395, .12), (.35, .105), (.12, .08, K)], 2.4, .144, .149)
    touch(p, "P", "deck-warm-5", "pallet", "warm", [(-.39, .21), (-.33, .205), (-.24, .215), (-.21, .24), (-.3, .262), (-.385, .25)], 2.4, .144, .149)
    line(p, "P", "deck-crack", "pallet", [(-.398, -.235), (-.35, -.24), (-.29, -.232), (-.24, -.24)], 2.5, .146, .0026, WD)
    line(p, "P", "deck-grain-1", "pallet", [(.31, .245), (.35, .25), (.395, .246)], 2.5, .146, .0024, WD)
    line(p, "P", "deck-grain-2", "pallet", [(-.395, .01), (-.33, .004), (-.27, .012)], 2.5, .146, .0024, WD)
    bar(p, "strap-under", "pallet", "strap", {"E": 2.6}, (.142, .158), (.115, .146), (-.307, .307), of="E", role="texture", solid=False)
    bar(p, "strap-under-body", "pallet", "strap", {}, (.142, .158), (.116, .121), (-.307, .307), of="P", role="texture")
    for tag, z0, z1 in (("near", -.307, -.301), ("far", .301, .307)): bar(p, f"strap-side-{tag}", "pallet", "strap", {"F": 2.6}, (.142, .158), (.116, .146), (z0, z1), of="E", role="texture")

    cage = [(-.286, .172, K), (0.0, .17), (.286, .172, K), (.29, .26), (.288, .35, K), (0.0, .352), (-.288, .35, K), (-.291, .26)]
    for view, bow in (("E", .002), ("F", -.002)):
        wash(p, view, "cage", "guard", "zinc", [(a + (bow if len(q) == 0 else 0), b, *q) for a, b, *q in cage], 3, -.27, .27, role="texture", solid=False, under=2)
        wash(p, view, "nozzle", "unit", "zinc", [(-.155, .174, K), (0.0, .172), (.155, .174, K), (.138, .196), (.124, .216), (.12, .236, K), (0.0, .238), (-.12, .236, K), (-.123, .216), (-.137, .195)], 3.2, -.15, .15, solid=False)
        touch(p, view, "nozzle-shade", "unit", "zinc2", [(.146, .178, K), (.128, .2), (.116, .23, K), (.09, .215), (.06, .19), (.02, .178, K)], 3.25, -.15, .15, solid=False)
        for k, a in ((1, -.19), (2, .19)): wash(p, view, f"post-{k}", "unit", "zinc2", [(a - .009, .174, K), (a - .008, .26), (a - .009, .348, K), (a + .008, .348, K), (a + .009, .25), (a + .008, .174, K)], 3.3, -.198, .198, role="texture", solid=False)
        touch(p, view, "hat-cast", "unit", "zinc2", [(-.287, .35, K), (.287, .35, K), (.288, .29), (.262, .275), (.18, .312), (.05, .322), (-.12, .318), (-.24, .33)], 5.2, -.28, .28, solid=False)
        for k, y in enumerate((.19, .219, .248, .278, .309), 1): line(p, view, f"hoop-{k}", "guard", [(-.291, y + .003), (-.16, y - .001), (.02, y - .003), (.17, y), (.291, y + .003)], 6, -.29 if view == "E" else .29)
        for k, a in enumerate((-.284, -.241, -.16, -.056, .058, .162, .241, .285), 1): line(p, view, f"upright-{k}", "guard", [(a, .174), (a + (.002 if k % 2 else -.002), .26), (a, .346)], 6, -.29 if view == "E" else .29)
    for k, y in enumerate((.19, .22, .25, .28, .31, .34), 1): hoop(p, f"hoop-{k}", y, .29, .003)
    wires(p, "wire", 16, 11.25, .29, .174, .39, .003)
    spun(p, "nozzle", "unit", "zinc", [(.174, .158), (.196, .139), (.216, .126), (.236, .122), (.236, .114), (.216, .118), (.196, .131), (.174, .15), (.174, .158)])
    for k, (x, z) in enumerate(((.19, .19), (-.19, .19), (-.19, -.19), (.19, -.19)), 1): p.add(stroke(f"post-{k}", "unit", GS, "neutral-tint", p.local("unit", (x, .176, z)), p.local("unit", (x, .4, z)), .009, .009, role="texture", tone=.55))
    spun(p, "top-plate", "unit", "zinc2", [(.402, .02), (.402, .3), (.41, .3), (.41, .02), (.402, .02)])
    spun(p, "motor", "unit", "motor", [(.41, 0), (.41, .074), (.425, .081), (.555, .08), (.58, .06), (.58, 0)])
    p.cloud("shroud", "impeller", "zinc", (3.4, 3.4, 0), (0, .226, 0, .127, .127), (0, .246, 0, .129, .129), (0, .25, 0, .2, .2), (0, .262, 0, .2, .2))
    p.cloud("back-plate", "impeller", "wheel", (3.9, 3.9, 0), (0, .336, 0, .199, .199), (0, .348, 0, .201, .201), (0, .361, 0, .2, .2))
    for id in ("shroud", "back-plate"): p.s.views[P_] = [shape for shape in p.s.views[P_] if shape["id"] != id]
    pool(p, {"back-plate"})
    blade = ((.13, -3, K), (.152, 8), (.176, 23), (.199, 45, K), (.2, 52, K), (.182, 36), (.156, 22), (.13, 6, K))
    for k in range(7):
        spread = [(q * math.sin(math.radians(a + 360 / 7 * k)), q * math.cos(math.radians(a + 360 / 7 * k)), *hard) for q, a, *hard in blade]
        sweep(p, {"E": 3.6 - min(q[0] for q in spread), "F": 3.6 - min(q[1] for q in spread)}, f"blade-{k + 1}", "impeller", "wheel", "u", spread, .012, .09, role="texture")
    bar(p, "base-plate", "unit", "zinc", {"E": 6.2, "F": 6.2, "P": 4}, (-.2975, .2975), (.144, .174), (-.2975, .2975), (.0, .002, .002, -.002), under=1, solid=False)
    bar(p, "base-plate-body", "unit", "zinc", {}, (-.2975, .2975), (.144, .174), (-.2975, .2975), (.002, .002, -.002, .002), hole=ring(0, 0, [.155, .153, .156, .154, .155, .154, .156, .153]))
    touch(p, "E", "base-shade", "unit", "zinc2", [(.293, .147, K), (.294, .171, K), (.2, .166), (.05, .155), (-.06, .147, K)], 6.25, -.303, -.297)
    touch(p, "F", "base-shade", "unit", "zinc2", [(.293, .147, K), (.294, .171, K), (.21, .165), (.12, .152), (.055, .147, K)], 6.25, .297, .303)
    touch(p, "P", "base-shade", "unit", "zinc2", [(.292, -.293, K), (.294, -.24), (.29, -.19, K), (.27, -.24), (.215, -.278), (.18, -.293, K)], 4.1, .174, .179)
    for k, (x, z) in enumerate(((.272, .273), (-.273, .272), (-.272, -.273), (.273, -.272)), 1):
        touch(p, "P", f"screw-rust-{k}", "unit", "cut", [(x - .004, z + .018), (x + .018, z + .01), (x + .02, z - .012), (x + .004, z - .021), (x - .018, z - .012), (x - .018, z + .008)], 4.2, .174, .178)
        touch(p, "P", f"screw-{k}", "unit", "cable", ring(x, z, [.0115, .012, .011, .0118, .012, .0112]), 4.3, .174, .19)
    for view, name in (("E", "near"), ("F", "front")):
        for k, a in ((1, -.272), (2, .272)):
            touch(p, view, f"screw-{name}-{k}", "unit", "cable", quad(a - .01, a + .01, .174, .189, (0, .001, .001, 0)), 6.3, -.28, .28, solid=False)
    bar(p, "switch-bracket", "unit", "zinc", {"F": 6.3, "E": 6.35}, (.2975, .3035), (.144, .309), (-.045, .045), (0, .001, .001, 0), of="F", under=1)
    bar(p, "switch-box", "unit", "box", {"E": 6.5, "F": 6.5}, (.3035, .3655), (.199, .299), (-.04, .04), (.001, .002, -.002, -.001), of="F", under=2)
    touch(p, "E", "switch-shade", "unit", "box2", [(.3625, .203, K), (.363, .25), (.361, .29, K), (.35, .25), (.335, .22), (.312, .203, K)], 6.55, -.045, -.04)
    touch(p, "F", "switch-shade", "unit", "box2", [(.0365, .203, K), (.037, .25), (.035, .293, K), (.027, .25), (.012, .22), (-.02, .203, K)], 6.55, .3655, .369)
    wash(p, "E", "knob", "unit", "knob", quad(.3655, .3855, .228, .27, (0, .001, 0, 0)), 6.6, -.022, .022, role="texture", solid=False)
    touch(p, "F", "knob", "unit", "knob", ring(0, .249, [.022, .0215, .0225, .022, .0215, .0222, .0225, .0218]), 6.6, .3655, .381)
    touch(p, "P", "knob", "unit", "knob", quad(.36, .386, -.022, .022, (0, 0, 0, 0)), 4.5, .228, .27, solid=False)
    touch(p, "F", "knob-grip", "unit", "cable", quad(-.006, .006, .231, .267, (0, .001, 0, 0)), 6.7, .381, .3865)
    touch(p, "E", "cable-tail", "unit", "cable", [(.326, .2, K), (.34, .2, K), (.342, .178), (.339, .157, K), (.328, .16, K), (.327, .18)], 6.45, .012, .028, solid=False)
    touch(p, "F", "cable-tail", "unit", "cable", [(.013, .2, K), (.027, .2, K), (.029, .178), (.026, .157, K), (.015, .16, K), (.014, .18)], 6.45, .326, .34, solid=False)
    touch(p, "E", "cable-motor", "unit", "cable", quad(.327, .34, .296, .35, (0, .001, 0, .001)), 6.45, -.028, -.012, solid=False)
    touch(p, "F", "cable-motor", "unit", "cable", quad(-.027, -.014, .296, .35, (0, .001, 0, .001)), 6.45, .326, .34, solid=False)
    p.add(stroke("cable-tail", "unit", CS, "sepia", (.333, .058, .02), (.334, .02, .021), .007, .007, role="texture", tone=.5), stroke("cable-motor", "unit", CS, "sepia", (.333, .15, -.02), (.331, .25, -.02), .007, .007, role="texture", tone=.5))

    wash(p, "E", "hat", "unit", "hat", [(-.375, .345, K), (-.2, .342), (.02, .346), (.22, .343), (.375, .344, K), (.3755, .374), (.367, .407), (.343, .446), (.3, .488), (.238, .538), (.168, .583), (.088, .615), (0.0, .624), (-.092, .613), (-.172, .58), (-.242, .534), (-.302, .486), (-.346, .442), (-.369, .404), (-.376, .372)], 7, -.1, .1, solid=False, under=2)
    wash(p, "F", "hat", "unit", "hat", [(-.375, .344, K), (-.21, .346), (-.01, .342), (.2, .346), (.375, .345, K), (.376, .373), (.369, .405), (.346, .443), (.303, .486), (.243, .534), (.172, .581), (.09, .614), (-.003, .624), (-.089, .614), (-.168, .583), (-.239, .537), (-.3, .489), (-.343, .445), (-.367, .406), (-.3755, .374)], 7, -.1, .1, solid=False, under=2)
    wash(p, "P", "hat", "unit", "hat", ring(0, 0, [.375, .373, .376, .374, .375, .373, .375, .376, .374, .373, .376, .374]), 7, .344, .5, solid=False, under=3)
    touch(p, "E", "hat-shade", "unit", "hat2", [(.366, .349, K), (.369, .376), (.357, .415), (.32, .463), (.262, .51), (.19, .556), (.225, .5), (.262, .45), (.245, .405), (.17, .372), (.02, .35, K)], 7.1, -.1, .1, solid=False)
    touch(p, "E", "hat-core", "unit", "hat3", [(.367, .349, K), (.368, .376), (.352, .413), (.33, .43), (.337, .398), (.3, .368), (.19, .35, K)], 7.2, -.1, .1, solid=False)
    touch(p, "E", "hat-light", "unit", "light", [(-.28, .478), (-.2, .545), (-.1, .592), (-.05, .6), (-.12, .562), (-.2, .505), (-.26, .456)], 7.15, -.1, .1, solid=False)
    touch(p, "F", "hat-shade", "unit", "hat2", [(.366, .35, K), (.37, .375), (.358, .412), (.324, .46), (.268, .507), (.21, .543), (.235, .49), (.28, .44), (.268, .398), (.2, .37), (.08, .35, K)], 7.1, -.1, .1, solid=False)
    touch(p, "F", "hat-core", "unit", "hat3", [(.367, .35, K), (.368, .374), (.355, .408), (.338, .422), (.343, .392), (.31, .366), (.22, .35, K)], 7.2, -.1, .1, solid=False)
    touch(p, "F", "hat-light", "unit", "light", [(-.33, .43), (-.27, .49), (-.18, .55), (-.1, .588), (-.13, .55), (-.21, .49), (-.29, .425)], 7.15, -.1, .1, solid=False)
    touch(p, "P", "hat-shade", "unit", "hat2", [(.33, .15), (.365, .04), (.356, -.1), (.3, -.215), (.2, -.31), (.07, -.36), (-.07, -.362), (.08, -.3), (.2, -.2), (.265, -.08), (.29, .05)], 7.1, .344, .5, solid=False)
    touch(p, "P", "hat-core", "unit", "hat3", [(.352, -.1), (.302, -.206), (.21, -.3), (.1, -.35), (.19, -.268), (.272, -.17), (.33, -.05)], 7.2, .344, .5, solid=False)
    touch(p, "P", "hat-light", "unit", "light", [(-.24, .14), (-.17, .23), (-.06, .285), (.02, .28), (-.07, .23), (-.14, .15), (-.18, .06), (-.23, .07)], 7.15, .344, .5, solid=False)
    touch(p, "E", "chalk-1", "unit", "light", [(-.225, .425), (-.17, .44), (-.12, .432), (-.09, .41), (-.13, .392), (-.19, .398)], 7.3, -.1, .1, solid=False)
    touch(p, "F", "chalk-2", "unit", "light", [(-.05, .46), (-.005, .475), (.045, .465), (.05, .44), (.0, .428), (-.045, .438)], 7.3, -.1, .1, solid=False)
    touch(p, "P", "chalk-1", "unit", "light", [(-.23, -.12), (-.17, -.09), (-.11, -.12), (-.1, -.18), (-.15, -.215), (-.215, -.185)], 7.3, .344, .5, solid=False)
    touch(p, "P", "chalk-2", "unit", "light", [(.255, .035), (.295, .03), (.31, -.015), (.29, -.05), (.258, -.04), (.245, 0.0)], 7.3, .344, .5, solid=False)
    touch(p, "P", "dropping", "unit", "light", [(.03, .105), (.055, .115), (.085, .095), (.12, .098), (.085, .075), (.06, .055), (.045, .075), (.02, .085)], 7.35, .344, .5, solid=False)
    touch(p, "P", "dropping-eye", "unit", "grease", ring(.06, .087, [.009, .01, .008, .0095, .009]), 7.36, .344, .5, solid=False)
    for view, runs in (("E", ((-.3, .39), (-.09, .4), (.085, .385))), ("F", ((-.25, .392), (.06, .386), (.26, .4)))):
        for k, (a, top) in enumerate(runs, 1): touch(p, view, f"grease-{k}", "unit", "grease", [(a - .009, .351), (a - .007, .366), (a - .001, top - .008), (a + .005, top - .01), (a + .006, .366), (a + .009, .352), (a, .347)], 7.4, -.1, .1, solid=False)
        line(p, view, f"rim-{view}", "unit", [(-.372, .374), (-.2, .371), (.02, .373), (.15, .371)], 7.45, -.1 if view == "E" else .1)
    touch(p, "P", "strap-scratch", "unit", "scratch", [(.181, -.2, K), (.186, -.06), (.183, .08), (.19, .17, K), (.192, .05), (.193, -.08)], 7.4, .344, .5, solid=False)
    line(p, "P", "hat-crown", "unit", [(-.03, .078), (-.075, .04), (-.082, -.02), (-.05, -.07), (.01, -.088)], 7.5, .5)
    hat = [(.344, .375), (.374, .375), (.406, .368), (.426, .358), (.444, .345), (.467, .324), (.489, .3), (.513, .271), (.536, .24), (.56, .206), (.582, .17), (.601, .131), (.614, .09), (.622, .045), (.624, 0.0)]
    spun(p, "hat", "unit", "hat", shell(hat, .006))
    glide(p, "hat-shade", "hat2", hat, [(-88, .378, .008), (-62, .402, .034), (-28, .424, .052), (5, .434, .058), (38, .416, .044), (64, .392, .024), (84, .372, .008)], .011)
    glide(p, "hat-core", "hat3", hat, [(-60, .352, .006), (-38, .362, .022), (-10, .367, .032), (20, .36, .023), (44, .351, .006)], .02)
    glide(p, "hat-light", "light", hat, [(118, .47, .008), (140, .5, .03), (165, .525, .042), (192, .52, .034), (216, .49, .008)], .008)
    spot(p, "chalk-1", "light", -.17, .553, -.15, 34, .05, .036, .006)
    spot(p, "chalk-2", "light", .285, .504, -.01, 43, .034, .042, .009)
    spot(p, "dropping", "light", .065, .614, .088, 14, .045, .018, .005)
    spot(p, "dropping-eye", "grease", .06, .617, .087, 14, .01, .01, .006)
    for k, a in enumerate((8, 47, 100, 167, 214, 256, 312), 1): p.add(stroke(f"grease-{k}", "unit", AL, "sepia", (.374 * math.cos(math.radians(a)), .206, .374 * math.sin(math.radians(a))), (.374 * math.cos(math.radians(a)), .236 + .006 * (k % 3), .374 * math.sin(math.radians(a))), .008, .003, role="texture", tone=.5))

    belts(p, [(.302, .144), (.318, .25), (.33, .345), (.331, .376), (.322, .409), (.294, .449), (.238, .496), (.156, .543), (.128, .556)], [(-.302, .144), (-.316, .245), (-.33, .343), (-.3315, .375), (-.323, .408), (-.296, .447), (-.24, .494), (-.158, .542), (-.128, .556)], .004, .013, .008,
          [(-.13, .004), (0.0, .238), (.13, .004)], .0115, .003,
          {"left": {"front": {"E": 2.5, "F": 8.5, "P": 8.5}, "rear": {"E": 2.5, "F": 2.7, "P": 8.5}, "run": {"F": 2.35, "P": 2.6}, "eye": {"E": 2.7, "F": 8.6, "P": 8.6}},
           "right": {"front": {"E": 8.5, "F": 8.5, "P": 8.5}, "rear": {"E": 8.5, "F": 2.7, "P": 8.5}, "run": {"F": 2.35, "P": 2.6}, "eye": {"E": 8.6, "F": 8.6, "P": 8.6}}})
    for key, z in (("E", 2.75), ("F", 8.7), ("P", 8.7)):
        p.disc("link", "sling-left-eye", (0, .254), -.005, .005, (.029, .029), "neutral-tint", GS, .55, z, line=False, views=(SEEN[key],), solid=key == "E")
        p.disc("link-eye", "sling-left-eye", (0, .254), -.0065, .0065, (.015, .015), "paper", GS, .95, z + .02, line=False, views=(SEEN[key],), solid=key == "E")
    straps(p, [(.302, .144), (.324, .24), (.348, .345), (.3485, .376), (.341, .409), (.315, .45), (.264, .496), (.194, .547), (.082, .589), (0.0, .601)], [(-.302, .144), (-.325, .242), (-.348, .346), (-.349, .375), (-.342, .408), (-.316, .449), (-.265, .495), (-.195, .546), (-.083, .588), (0.0, .601)], .004, .009,
           {"left": {"E": 2.4, "F": 8.8, "P": 8.8}, "right": {"E": 8.8, "F": 8.8, "P": 8.8}})
    band(p, {"E": 2.45, "F": 8.9, "P": 8.9}, "strap-seal", "strap-left", "knob", [(0, .463, -.288), (0, .464, -.25)], .014, .005)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.44, 0.0), (-.05, .01), (.3, 0.0), (.52, .008), (.58, -.034), (.1, -.05), (-.4, -.04)])
    s.ground(E_, "ground-curb", ROOT, [(-1.4, 0.0), (-1.0, .008), (-.6, 0.0), (-.47, -.018), (-.85, -.05), (-1.34, -.04)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (-.05, .01), (.32, 0.0), (.52, .008), (.59, -.034), (.1, -.05), (-.4, -.04)])
    s.ground(P_, "ground", ROOT, [(-.25, -.302), (.15, -.32), (.41, -.3), (.41, .2), (.49, -.05), (.47, -.38), (.1, -.42), (-.2, -.36)])
    s.ground(P_, "ground-curb", ROOT, [(-1.28, -.422), (-.85, -.43), (-.54, -.42), (-.535, .28), (-.475, -.05), (-.5, -.49), (-.9, -.51), (-1.2, -.47)])

    well = quad(-1.203, -.717, -.243, .243, (.004, -.004, .005, .002))
    bar(p, "curb-wall", "curb", "zinc", {"F": .3}, (-1.253, -.68), (.014, .374), (-.293, .293), (0, .004, 0, -.004), solid=False)
    wash(p, "E", "curb-wall", "curb", "zinc", quad(-1.253, -.667, .014, .374, (0, .004, 0, -.004)), 1, -.28, .28, solid=False)
    touch(p, "E", "curb-light", "curb", "light-zinc", [(-1.23, .33), (-1.15, .345), (-1.09, .3), (-1.16, .2), (-1.226, .13)], 1.05, -.301, -.29)
    bar(p, "curb-wall-body", "curb", "zinc", {}, (-1.253, -.667), (.014, .374), (-.293, .293), (.003, .003, -.003, .003), hole=well)
    bar(p, "curb-frame", "curb", "wood", {"E": 1.2, "F": .35, "P": 1.5}, (-1.255, -.665), (.368, .4), (-.294, .294), (.003, .003, -.003, -.003), hole=well)
    bar(p, "curb-flange", "curb", "zinc", {"E": 1.1, "F": .32, "P": 1}, (-1.38, -.54), (0.0, .022), (-.425, .425), (.003, .003, -.003, .003))
    touch(p, "E", "curb-shade", "curb", "zinc2", [(-.674, .028, K), (-.673, .2), (-.68, .34, K), (-.725, .17), (-.84, .07), (-1.02, .028, K)], 1.15, -.301, -.288)
    touch(p, "F", "curb-shade", "curb", "zinc2", [(.285, .028, K), (.286, .2), (.28, .34, K), (.24, .18), (.14, .075), (-.04, .028, K)], .31, -.672, -.658)
    touch(p, "P", "curb-well", "curb", "well", quad(-1.2, -.72, -.24, .24, (.004, -.004, -.004, .004)), 1.1, .02, .032)
    touch(p, "P", "curb-well-core", "curb", "well2", [(-1.19, -.05, K), (-1.19, .23, K), (-.86, .228, K), (-1.02, .15), (-1.13, .07)], 1.2, .032, .042)
    touch(p, "P", "curb-frame-shade", "curb", "wood2", [(-.671, -.286, K), (-.67, .12), (-.7, -.02), (-.708, -.248, K), (-1.0, -.262), (-1.12, -.286, K)], 1.6, .398, .409)
    touch(p, "P", "curb-flange-shade", "curb", "zinc2", [(-.552, -.41, K), (-.55, .08), (-.595, -.15), (-.63, -.36), (-.86, -.382), (-1.08, -.41, K)], 1.05, .02, .032)
    line(p, "E", "curb-seam", "curb", [(-1.05, .05), (-1.046, .2), (-1.051, .355)], 1.3, -.298, .005)

    for tag, z0, z1 in (("near", -.3, -.2), ("mid", -.05, .05), ("far", .2, .3)):
        bar(p, f"bottom-board-{tag}", "pallet", "wood", {}, (-.4, .4), (0.0, .024), (z0, z1), (.002, .003, .002, -.003))
        for i, (x0, x1) in enumerate(((-.4, -.3), (-.05, .05), (.3, .4))): bar(p, f"block-{tag}-{i}", "pallet", "warm", {}, (x0, x1), (.024, .1), (z0, z1), (.002, .002, -.002, .002))
    bar(p, "bottom-board", "pallet", "wood", {"E": 2}, (-.4, .4), (0.0, .026), (-.3, -.2), (0, .002, .003, -.002), solid=False, under=1)
    for i, (x0, x1) in enumerate(((-.4, -.3), (-.05, .05), (.3, .4))): bar(p, f"blocks-{i}", "pallet", "warm", {"E": 2.1}, (x0, x1), (.026, .11), (-.3, -.2), (0, .003, 0, -.003), solid=False, under=1)
    for i, (z0, z1) in enumerate(((-.3, -.2), (-.05, .05), (.2, .3))): bar(p, f"runner-{i}", "pallet", "warm", {"F": 2.1}, (.3, .4), (0.0, .11), (z0, z1), (0, .003, 0, -.003), solid=False, under=1)
    bar(p, "deck", "pallet", "wood", {"E": 2.3, "F": 2.3, "P": 2.3}, (-.4, .4), (.104, .144), (-.3, .3), (.003, .004, -.003, -.004), under=1)
    touch(p, "E", "block-shade-0", "pallet", "warm2", [(-.304, .03, K), (-.303, .1, K), (-.33, .06), (-.37, .03, K)], 2.15, -.31, -.3)
    touch(p, "E", "block-shade-2", "pallet", "warm2", [(.394, .03, K), (.396, .1, K), (.35, .076), (.325, .03, K)], 2.15, -.31, -.3)
    touch(p, "F", "runner-shade-0", "pallet", "warm2", [(-.205, .006, K), (-.204, .1, K), (-.24, .05), (-.28, .006, K)], 2.15, .4, .41)
    touch(p, "F", "runner-shade-2", "pallet", "warm2", [(.294, .006, K), (.296, .1, K), (.258, .07), (.225, .006, K)], 2.15, .4, .41)
    touch(p, "P", "deck-shade", "pallet", "wood2", [(.392, -.292, K), (.395, -.05), (.39, .19, K), (.35, .02), (.31, -.16), (.16, -.25), (-.12, -.292, K)], 2.4, .144, .153)
    touch(p, "P", "deck-warm", "pallet", "warm", [(-.388, .17), (-.33, .15), (-.27, .19), (-.25, .27), (-.33, .285), (-.386, .25)], 2.4, .144, .153)
    for k, z in ((1, -.187), (2, .063)): line(p, "P", f"deck-joint-{k}", "pallet", [(-.396, z), (-.05, z + .004), (.396, z - .002)], 2.5, .148, .004, WD)
    bar(p, "strap-under", "pallet", "strap", {"E": 2.6}, (.137, .163), (.1, .148), (-.31, .31), of="E", role="texture", solid=False)
    for tag, z0, z1 in (("near", -.31, -.3), ("far", .3, .31)): bar(p, f"strap-side-{tag}", "pallet", "strap", {"F": 2.6}, (.137, .163), (.1, .148), (z0, z1), of="E", role="texture")

    for view in ("E", "F"):
        wash(p, view, "cage", "guard", "zinc", [(-.285, .172, K), (0.0, .169), (.285, .172, K), (.292, .26), (.287, .352, K), (-.287, .352, K), (-.291, .265)], 3, -.27, .27, role="texture", solid=False, under=2)
        touch(p, view, "hat-cast", "unit", "zinc2", [(-.284, .35, K), (.286, .35, K), (.287, .25), (.25, .235), (.215, .3), (.05, .318), (-.2, .322)], 5.2, -.28, .28, solid=False)
        for k, y in enumerate((.205, .255, .305), 1): line(p, view, f"hoop-{k}", "guard", [(-.291, y + .004), (0.0, y - .004), (.291, y + .003)], 6, -.29 if view == "E" else .29)
        for k, a in enumerate((-.268, -.111, .111, .268), 1): line(p, view, f"upright-{k}", "guard", [(a, .174), (a + .002, .26), (a, .346)], 6, -.29 if view == "E" else .29)
    for k, y in enumerate((.205, .255, .305), 1): hoop(p, f"hoop-{k}", y, .288, .005)
    wires(p, "wire", 8, 22.5, .288, .174, .392, .005)
    for k, (x, z) in enumerate(((.19, .19), (-.19, .19), (-.19, -.19), (.19, -.19)), 1): p.add(stroke(f"post-{k}", "unit", GS, "neutral-tint", p.local("unit", (x, .176, z)), p.local("unit", (x, .39, z)), .012, .012, role="texture", tone=.55))
    spun(p, "top-plate", "unit", "zinc2", [(.392, .02), (.392, .3), (.408, .3), (.408, .02), (.392, .02)])
    spun(p, "motor", "unit", "motor", [(.408, 0), (.408, .08), (.57, .08), (.58, .05), (.58, 0)])
    p.cloud("wheel-neck", "impeller", "zinc", (3.4, 3.4, 0), (0, .18, 0, .15, .15), (0, .21, 0, .127, .127), (0, .252, 0, .125, .125))
    p.cloud("wheel", "impeller", "wheel", (3.6, 3.6, 0), (0, .248, 0, .196, .196), (0, .275, 0, .203, .203), (0, .33, 0, .202, .202), (0, .362, 0, .198, .198))
    for id in ("wheel-neck", "wheel"): p.s.views[P_] = [shape for shape in p.s.views[P_] if shape["id"] != id]
    pool(p, {"wheel", "wheel-neck"})
    bar(p, "base-plate", "unit", "zinc", {"E": 6.2, "F": 6.2, "P": 4}, (-.2975, .2975), (.144, .176), (-.2975, .2975), (.0, .003, .003, -.003), under=1)
    touch(p, "E", "base-shade", "unit", "zinc2", [(.291, .149, K), (.292, .172, K), (.16, .164), (.0, .149, K)], 6.25, -.307, -.297)
    touch(p, "F", "base-shade", "unit", "zinc2", [(.291, .149, K), (.292, .172, K), (.18, .165), (.06, .149, K)], 6.25, .297, .307)
    for k, (x, z) in enumerate(((.273, .274), (-.274, .273), (-.273, -.274), (.274, -.273)), 1): touch(p, "P", f"screw-{k}", "unit", "cut", ring(x, z, [.018, .019, .017, .0185, .018, .0175]), 4.3, .174, .194)
    bar(p, "switch-box", "unit", "box", {"E": 6.5, "F": 6.5}, (.2975, .366), (.194, .302), (-.045, .045), (.002, .003, -.003, -.002), of="F", under=2)
    touch(p, "E", "switch-shade", "unit", "box2", [(.361, .2, K), (.362, .29, K), (.344, .25), (.312, .2, K)], 6.55, -.054, -.045)
    touch(p, "F", "switch-shade", "unit", "box2", [(.041, .2, K), (.041, .295, K), (.029, .24), (-.015, .2, K)], 6.55, .366, .373)
    touch(p, "F", "knob", "unit", "knob", ring(-.002, .25, [.023, .0225, .0235, .023, .0225, .0232]), 6.6, .366, .386)
    touch(p, "E", "knob", "unit", "knob", quad(.366, .386, .226, .273, (0, .001, 0, 0)), 6.6, -.023, .023, solid=False)
    touch(p, "E", "cable-tail", "unit", "cable", quad(.32, .343, .16, .196, (0, .002, 0, .001)), 6.45, .01, .03)

    wash(p, "E", "hat", "unit", "hat", [(-.375, .345, K), (0.0, .341), (.375, .344, K), (.373, .39), (.344, .446), (.27, .513), (.15, .592), (0.0, .624), (-.155, .589), (-.276, .508), (-.348, .44), (-.376, .385)], 7, -.1, .1, solid=False, under=2)
    wash(p, "F", "hat", "unit", "hat", [(-.375, .344, K), (.02, .347), (.375, .345, K), (.376, .386), (.349, .441), (.277, .51), (.158, .588), (-.004, .624), (-.147, .593), (-.268, .514), (-.343, .447), (-.373, .391)], 7, -.1, .1, solid=False, under=2)
    wash(p, "P", "hat", "unit", "hat", ring(0, 0, [.375, .372, .376, .373, .375, .372, .374, .376, .373]), 7, .344, .5, solid=False, under=3)
    touch(p, "E", "hat-shade", "unit", "hat2", [(.36, .355, K), (.362, .39), (.33, .443), (.24, .518), (.17, .555), (.235, .48), (.25, .42), (.17, .376), (.02, .355, K)], 7.1, -.1, .1, solid=False)
    touch(p, "E", "hat-core", "unit", "hat3", [(.36, .355, K), (.361, .388), (.334, .425), (.31, .384), (.2, .355, K)], 7.2, -.1, .1, solid=False)
    touch(p, "F", "hat-shade", "unit", "hat2", [(.36, .357, K), (.364, .386), (.336, .438), (.27, .496), (.2, .53), (.27, .45), (.24, .392), (.1, .357, K)], 7.1, -.1, .1, solid=False)
    touch(p, "P", "hat-shade", "unit", "hat2", [(.345, .1), (.352, -.05), (.3, -.195), (.19, -.3), (.03, -.352), (.13, -.25), (.24, -.12), (.285, .02)], 7.1, .344, .5, solid=False)
    touch(p, "E", "hat-light", "unit", "light", [(-.28, .468), (-.2, .53), (-.09, .583), (-.08, .55), (-.18, .485), (-.25, .43)], 7.15, -.1, .1, solid=False)
    touch(p, "F", "hat-light", "unit", "light", [(-.3, .447), (-.22, .515), (-.1, .575), (-.1, .54), (-.2, .47), (-.27, .415)], 7.15, -.1, .1, solid=False)
    touch(p, "P", "hat-light", "unit", "light", [(-.25, .1), (-.18, .22), (-.05, .28), (.0, .25), (-.09, .18), (-.16, .06), (-.21, .03)], 7.15, .344, .5, solid=False)
    touch(p, "P", "chalk", "unit", "light", [(-.23, -.1), (-.15, -.08), (-.1, -.14), (-.13, -.21), (-.21, -.18)], 7.3, .344, .5, solid=False)
    touch(p, "E", "grease-1", "unit", "grease", [(-.318, .352), (-.31, .39), (-.296, .392), (-.284, .354), (-.3, .347)], 7.4, -.1, .1, solid=False)
    touch(p, "F", "grease-1", "unit", "grease", [(-.262, .353), (-.25, .394), (-.238, .39), (-.228, .352), (-.244, .347)], 7.4, -.1, .1, solid=False)
    hat = [(.344, .375), (.374, .375), (.41, .366), (.444, .345), (.49, .3), (.536, .24), (.582, .17), (.612, .095), (.622, .045), (.624, 0.0)]
    spun(p, "hat", "unit", "hat", shell(hat, .012))
    glide(p, "hat-shade", "hat2", hat, [(-84, .385, .012), (-55, .41, .042), (-18, .431, .06), (18, .43, .056), (50, .405, .032), (78, .38, .012)], .019)
    glide(p, "hat-core", "hat3", hat, [(-48, .355, .01), (-22, .366, .032), (6, .368, .034), (32, .355, .01)], .03)
    glide(p, "hat-light", "light", hat, [(128, .48, .012), (155, .515, .042), (182, .52, .044), (208, .49, .012)], .014)
    spot(p, "chalk", "light", -.165, .556, -.145, 34, .065, .05, .011)
    for k, a in enumerate((28, 95, 160, 236, 300), 1): p.add(stroke(f"grease-{k}", "unit", AL, "sepia", (.37 * math.cos(math.radians(a)), .212, .37 * math.sin(math.radians(a))), (.37 * math.cos(math.radians(a)), .242, .37 * math.sin(math.radians(a))), .014, .006, role="texture", tone=.5))

    belts(p, [(.304, .144), (.332, .345), (.331, .385), (.296, .45), (.2, .523), (.126, .56)], [(-.304, .144), (-.333, .346), (-.33, .386), (-.294, .452), (-.198, .525), (-.126, .56)], .007, .016, .012,
          [(-.13, .004), (0.0, .238), (.13, .004)], .0155, .005,
          {"left": {"front": {"E": 2.5, "F": 8.5, "P": 8.5}, "rear": {"E": 2.5, "F": 2.7, "P": 8.5}, "run": {"P": 2.6}, "eye": {"E": 2.7, "F": 8.6, "P": 8.6}},
           "right": {"front": {"E": 8.5, "F": 8.5, "P": 8.5}, "rear": {"E": 8.5, "F": 2.7, "P": 8.5}, "run": {"P": 2.6}, "eye": {"E": 8.6, "F": 8.6, "P": 8.6}}})
    straps(p, [(.304, .144), (.351, .347), (.349, .388), (.318, .452), (.2, .55), (.09, .592), (0.0, .605)], [(-.304, .144), (-.352, .346), (-.348, .389), (-.316, .454), (-.198, .551), (-.088, .593), (0.0, .605)], .006, .013,
           {"left": {"E": 2.4, "F": 8.8, "P": 8.8}, "right": {"E": 8.8, "F": 8.8, "P": 8.8}})


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.44, 0.0), (0.0, .02), (.42, 0.0), (.6, -.03), (.2, -.1), (-.36, -.08)])
    s.ground(E_, "ground-curb", ROOT, [(-1.4, 0.0), (-1.0, .015), (-.56, 0.0), (-.45, -.04), (-.9, -.1), (-1.32, -.08)])
    s.ground(F_, "ground", ROOT, [(-.44, 0.0), (0.0, .02), (.44, 0.0), (.62, -.03), (.2, -.1), (-.36, -.08)])
    s.ground(P_, "ground", ROOT, [(-.2, -.31), (.25, -.32), (.41, -.28), (.42, .16), (.53, -.12), (.46, -.42), (.1, -.44)])
    s.ground(P_, "ground-curb", ROOT, [(-1.22, -.425), (-.7, -.43), (-.535, -.4), (-.53, .2), (-.44, -.12), (-.5, -.52), (-.9, -.54)])

    bar(p, "curb-wall", "curb", "zinc", {"F": .3}, (-1.253, -.69), (.03, .4), (-.294, .294), (0, .006, .004, -.006), solid=False)
    wash(p, "E", "curb-wall", "curb", "zinc", quad(-1.255, -.665, .03, .4, (0, .006, .004, -.006)), 1, -.28, .28, solid=False)
    bar(p, "curb-wall-body", "curb", "zinc", {"P": 1.5}, (-1.255, -.665), (.03, .4), (-.294, .294), (.004, .005, -.005, .004), hole=quad(-1.19, -.73, -.23, .23, (.006, -.005, .005, .004)))
    bar(p, "curb-flange", "curb", "zinc", {"E": 1.1, "F": .32, "P": 1}, (-1.38, -.54), (0.0, .042), (-.42, .42), (.004, .005, -.004, .004), role="texture")
    touch(p, "E", "curb-shade", "curb", "zinc2", [(-.69, .05, K), (-.688, .34, K), (-.77, .18), (-1.0, .05, K)], 1.15, -.31, -.288)
    touch(p, "F", "curb-shade", "curb", "zinc2", [(.27, .05, K), (.272, .33, K), (.19, .17), (-.02, .05, K)], .31, -.672, -.645)
    touch(p, "P", "curb-well", "curb", "well", [(-1.185, -.225, K), (-.735, -.225, K), (-.74, .0), (-.735, .225, K), (-1.185, .225, K), (-1.18, 0.0)], 1.1, .04, .06)
    touch(p, "P", "curb-rim", "curb", "wood", [(-.672, -.285, K), (-.67, .2), (-.705, .05), (-.722, -.24, K), (-.95, -.25), (-1.16, -.285, K)], 1.6, .398, .418)

    for i, (x0, x1) in enumerate(((-.4, -.3), (-.05, .05), (.3, .4))): bar(p, f"feet-{i}", "pallet", "warm", {"E": 2}, (x0, x1), (0.0, .1), (-.3, .3), (0, .004, 0, -.004), role="texture", under=1)
    bar(p, "feet-front", "pallet", "warm", {"F": 2}, (.3, .4), (0.0, .1), (-.3, .3), (0, .004, 0, -.004), role="texture", under=2, solid=False)
    bar(p, "deck", "pallet", "wood", {"E": 2.3, "F": 2.3, "P": 2.3}, (-.4, .4), (.094, .144), (-.3, .3), (.004, .006, -.004, -.006), under=1)
    touch(p, "E", "deck-shade", "pallet", "warm2", [(.386, .01, K), (.388, .085, K), (.34, .06), (.31, .01, K)], 2.4, -.318, -.3)
    touch(p, "F", "deck-shade", "pallet", "warm2", [(.286, .01, K), (.288, .085, K), (.2, .055), (.06, .01, K)], 2.4, .4, .418)
    touch(p, "P", "deck-shade", "pallet", "wood2", [(.38, -.28, K), (.384, .15), (.33, -.05), (.24, -.2), (.0, -.28, K)], 2.4, .144, .16)

    for view in ("E", "F"): wash(p, view, "cage", "guard", "zinc", [(-.28, .16, K), (.28, .16, K), (.292, .26), (.28, .36, K), (-.28, .36, K), (-.292, .25)], 3, -.27, .27, role="texture", solid=False, under=2)
    spun(p, "cage", "guard", "zinc", [(.16, .25), (.16, .289), (.232, .291), (.232, .252), (.16, .25)], role="texture")
    for k, a in enumerate((45, 135, 225, 315), 1): p.add(stroke(f"post-{k}", "unit", GS, "neutral-tint", (.262 * math.cos(math.radians(a)), .08, .262 * math.sin(math.radians(a))), (.262 * math.cos(math.radians(a)), .24, .262 * math.sin(math.radians(a))), .02, .02, role="texture", tone=.55))
    p.cloud("wheel", "impeller", "wheel", (3.6, 3.6, 0), (0, .242, 0, .19, .19), (0, .28, 0, .206, .206), (0, .362, 0, .2, .2))
    p.s.views[P_] = [shape for shape in p.s.views[P_] if shape["id"] != "wheel"]
    pool(p, {"wheel"})
    bar(p, "base-plate", "unit", "zinc", {"E": 6.2, "F": 6.2, "P": 4}, (-.2975, .2975), (.144, .184), (-.2975, .2975), (.0, .005, .004, -.005), under=2, role="texture")
    bar(p, "switch", "unit", "knob", {"E": 6.5, "F": 6.5}, (.29, .385), (.19, .3), (-.05, .05), (.004, .004, -.004, -.003), of="F", role="texture")

    wash(p, "E", "hat", "unit", "hat", [(-.374, .344, K), (.02, .339), (.374, .345, K), (.35, .44), (.225, .549), (0.0, .624), (-.235, .543), (-.355, .432)], 7, -.1, .1, solid=False, under=2)
    wash(p, "F", "hat", "unit", "hat", [(-.374, .345, K), (-.02, .349), (.374, .344, K), (.356, .433), (.232, .544), (.004, .624), (-.222, .55), (-.349, .441)], 7, -.1, .1, solid=False, under=2)
    wash(p, "P", "hat", "unit", "hat", ring(0, 0, [.375, .37, .376, .371, .375, .37, .374, .372]), 7, .344, .5, solid=False, under=3)
    touch(p, "E", "hat-shade", "unit", "hat2", [(.345, .372, K), (.33, .44), (.2, .54), (.235, .45), (.17, .39), (.0, .372, K)], 7.1, -.1, .1, solid=False)
    touch(p, "F", "hat-shade", "unit", "hat2", [(.345, .374, K), (.322, .44), (.22, .515), (.24, .43), (.08, .374, K)], 7.1, -.1, .1, solid=False)
    touch(p, "P", "hat-shade", "unit", "hat2", [(.325, .06), (.31, -.12), (.2, -.27), (.02, -.33), (.15, -.18), (.25, -.03)], 7.1, .344, .5, solid=False)
    touch(p, "P", "hat-light", "unit", "light", [(-.25, .08), (-.17, .21), (-.03, .26), (-.09, .15), (-.17, .02)], 7.15, .344, .5, solid=False)
    hat = [(.344, .375), (.38, .374), (.44, .347), (.488, .3), (.538, .238), (.585, .165), (.614, .085), (.624, 0.0)]
    spun(p, "hat", "unit", "hat", shell(hat, .02))
    glide(p, "hat-shade", "hat2", hat, [(-72, .39, .02), (-38, .42, .062), (2, .44, .085), (36, .425, .055), (62, .395, .02)], .034)
    glide(p, "hat-light", "light", hat, [(135, .475, .02), (165, .515, .05), (200, .49, .02)], .024)

    belts(p, [(.306, .144), (.336, .35), (.3, .455), (.2, .535), (.125, .567)], [(-.306, .144), (-.336, .351), (-.301, .453), (-.198, .536), (-.125, .567)], .011, .024, .016,
          [(-.13, .006), (0.0, .232), (.13, .006)], .023, .009,
          {"left": {"front": {"E": 2.5, "F": 8.5, "P": 8.5}, "rear": {"E": 2.5, "F": 2.7, "P": 8.5}, "run": {"P": 2.6}, "eye": {"E": 2.7, "F": 8.6, "P": 8.6}},
           "right": {"front": {"E": 8.5, "F": 8.5, "P": 8.5}, "rear": {"E": 8.5, "F": 2.7, "P": 8.5}, "run": {"P": 2.6}, "eye": {"E": 8.6, "F": 8.6, "P": 8.6}}})
    straps(p, [(.306, .13), (.353, .35), (.323, .458), (.2, .56), (.08, .602), (0.0, .61)], [(-.306, .13), (-.354, .351), (-.321, .46), (-.198, .561), (-.078, .602), (0.0, .61)], .01, .02,
           {"left": {"E": 2.4, "F": 8.8, "P": 8.8}, "right": {"E": 8.8, "F": 8.8, "P": 8.8}})


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.42, 0.0), (.02, .03), (.5, 0.0), (.66, -.09), (-.3, -.17)])
    s.ground(E_, "ground-curb", ROOT, [(-1.4, 0.0), (-.96, .03), (-.52, 0.0), (-.5, -.11), (-1.3, -.16)])
    s.ground(F_, "ground", ROOT, [(-.42, 0.0), (0.0, .03), (.46, 0.0), (.66, -.09), (-.3, -.17)])
    s.ground(P_, "ground", ROOT, [(-.1, -.31), (.41, -.31), (.42, .1), (.6, -.2), (.4, -.5)])
    s.ground(P_, "ground-curb", ROOT, [(-1.1, -.43), (-.53, -.42), (-.52, .1), (-.4, -.2), (-.56, -.6)])
    bar(p, "curb-flange", "curb", "zinc", {"E": 1, "F": .3, "P": 1}, (-1.38, -.54), (0.0, .09), (-.42, .42), (.0, .008, -.008, -.008), role="texture")
    bar(p, "curb-wall", "curb", "zinc", {"E": 1.1, "F": .31}, (-1.245, -.677), (.07, .4), (-.28, .28), (0, .01, .006, -.01), role="texture", solid=False)
    bar(p, "curb-wall-body", "curb", "zinc", {"P": 1.2}, (-1.245, -.675), (.08, .4), (-.285, .285), (.008, .01, -.008, .008), role="texture", hole=quad(-1.16, -.76, -.2, .2, (.01, -.01, .01, .008)))
    touch(p, "E", "curb-shade", "curb", "zinc2", [(-.71, .05, K), (-.705, .3, K), (-.82, .17), (-.98, .05, K)], 1.2, -.32, -.28)
    touch(p, "P", "curb-well", "curb", "well", [(-1.165, -.2), (-.96, -.215), (-.76, -.2), (-.75, .0), (-.76, .2), (-.97, .21), (-1.16, .2), (-1.17, .0)], 1.1, .08, .12)
    bar(p, "pallet", "pallet", "wood", {"E": 2, "F": 2, "P": 2}, (-.4, .4), (0.0, .16), (-.3, .3), (.0, .01, .008, -.01), role="texture", under=2)
    touch(p, "E", "pallet-drop", "pallet", "warm2", [(.36, .02, K), (.365, .12), (.25, .09), (.12, .02, K)], 2.1, -.332, -.3)
    touch(p, "F", "pallet-drop", "pallet", "warm2", [(.265, .02, K), (.27, .12), (.16, .09), (.05, .02, K)], 2.1, .4, .43)
    touch(p, "P", "pallet-drop", "pallet", "wood2", [(.37, -.27, K), (.38, .02), (.3, -.13), (.14, -.27, K)], 2.1, .16, .19)
    p.cloud("wheel", "impeller", "wheel", (3, 3, 0), (0, .15, 0, .262, .262), (0, .25, 0, .278, .278), (0, .37, 0, .27, .27))
    p.s.views[P_] = [shape for shape in p.s.views[P_] if shape["id"] != "wheel"]
    pool(p, {"wheel"})
    wash(p, "E", "hat", "unit", "hat", [(-.372, .335, K), (.0, .328), (.372, .338, K), (.342, .45), (.2, .562), (.0, .624), (-.215, .555), (-.35, .44)], 7, -.1, .1, solid=False, under=2)
    wash(p, "F", "hat", "unit", "hat", [(-.372, .338, K), (.0, .345), (.372, .335, K), (.35, .441), (.21, .557), (.005, .624), (-.198, .563), (-.34, .451)], 7, -.1, .1, solid=False, under=2)
    wash(p, "P", "hat", "unit", "hat", ring(0, 0, [.375, .368, .376, .37, .374, .369, .375]), 7, .344, .5, solid=False, under=3)
    touch(p, "E", "hat-drop", "unit", "hat2", [(.31, .385, K), (.29, .45), (.2, .52), (.16, .43), (.03, .385, K)], 7.1, -.1, .1, solid=False)
    touch(p, "F", "hat-drop", "unit", "hat2", [(.31, .388, K), (.28, .45), (.18, .51), (.17, .43), (.06, .388, K)], 7.1, -.1, .1, solid=False)
    touch(p, "P", "hat-drop", "unit", "hat2", [(.3, .02), (.27, -.15), (.13, -.27), (-.03, -.3), (.08, -.17), (.22, -.06)], 7.1, .344, .5, solid=False)
    hat = [(.334, .372), (.38, .372), (.445, .343), (.5, .287), (.557, .21), (.602, .12), (.624, 0.0)]
    spun(p, "hat", "unit", "hat", [(.334, 0.0), *hat])
    glide(p, "hat-drop", "hat2", hat, [(-64, .4, .03), (-28, .425, .08), (10, .435, .095), (48, .41, .03)], .05)
    straps(p, [(.31, .12), (.35, .36), (.318, .47), (.18, .578), (0.0, .612)], [(-.31, .12), (-.35, .361), (-.316, .472), (-.178, .579), (0.0, .612)], .013, .036,
           {"left": {"E": 1.9, "F": 8.8, "P": 8.8}, "right": {"E": 8.8, "F": 8.8, "P": 8.8}})


SHEETS = [
    (50, s50,
     [("A wide pale grey hat with a bare light on the upper left, a cool blue crescent and a narrow dark pool low on the right; under it a blue breath of a cage with seven dark blades, two posts and the inlet cone behind five pencil hoops and eight uprights. One sepia strap with its seal runs over the crown, two sap-green belts climb to the shoulder with folded eyes, the paper switch box holds a dark round knob. The curb beside it is pale zinc with an ochre frame round a dark well.",
       "Ein breiter hellgrauer Hut mit blankem Licht oben links, kühler blauer Mondsichel und schmaler dunkler Lache unten rechts; darunter ein blauer Hauch von Korb mit sieben dunklen Schaufeln, zwei Pfosten und dem Einlaufkegel hinter fünf Bleistiftreifen und acht Stäben."
       " Ein Band in Sepia mit seiner Plombe läuft über den Scheitel, zwei saftgrüne Bänder steigen mit umgelegten Schlaufen zur Schulter, der Schalterkasten aus Papier trägt einen dunklen runden Knopf. Der Sockel daneben ist helles Zink mit ockerfarbenem Rahmen um einen dunklen Schacht."),
      ("Fan, pallet and curb keep their true sizes; strap 18 mm and belts 26 mm wide instead of 16 and 24, the curb flange 13 mm thick instead of 1, blades 10 to 20 mm.",
       "Ventilator, Palette und Sockel behalten ihre Maße; Band 18 mm und Hebebänder 26 mm breit statt 16 und 24, der Sockelflansch 13 mm dick statt 1, Schaufeln 10 bis 20 mm."),
      ("The cage is one wash with pencil strokes for its wires; the curb behind the fan is painted out under the cage in the front view; the cut screws are sepia dots on sienna blooms.",
       "Der Korb ist eine Lavierung mit Bleistiftstrichen für die Drähte; der Sockel hinter dem Ventilator ist in der Vorderansicht unter dem Korb abgedeckt; die gekappten Schrauben sind Sepiapunkte auf Blüten in Siena."),
      ("Nails, washers, cowl brackets, the motor under the hat, mineral wool, the wire ends.", "Nägel, Scheiben, Haubenhalter, der Motor unter dem Hut, Mineralwolle, die Enden der Drähte.")],
     [("A hollow turned hat with three soft lenses laid round its slope: the blue crescent, the dark pool under it and the light on the far side; motor and plate under it, seven blades between shroud and back plate on the impeller bone, guard of six hoops and sixteen wires, base plate with its round inlet, switch with knob and cut cable, pallet board by board, straps and belts on their own bones, the curb an open ring with a dark floor.",
       "Ein hohler gedrehter Hut mit drei weichen Linsen auf seiner Schräge: der blauen Mondsichel, der dunklen Lache darunter und dem Licht auf der Gegenseite; darunter Motor und Platte, sieben Schaufeln zwischen Deckscheibe und Rückscheibe auf dem Laufradknochen,"
       " Gitter aus sechs Reifen und sechzehn Drähten, Grundplatte mit rundem Einlauf, Schalter mit Knopf und gekapptem Kabel, die Palette Brett für Brett, Bänder auf eigenen Knochen, der Sockel ein offener Ring mit dunklem Boden."),
      ("Hat wall 6 mm, wires 6 mm, strap 8 mm and belts 8 mm thick, second touches 4 to 15 mm proud.", "Hutwand 6 mm, Drähte 6 mm, Stahlband 8 mm und Hebebänder 8 mm dick, zweite Lavierungen 4 bis 15 mm vorstehend."),
      ("Curb sheets and wool are one wall; the screws are short stubs; the shroud is a closed disc.", "Sockelbleche und Wolle sind eine Wand; die Schrauben sind kurze Stummel; die Deckscheibe ist geschlossen."),
      ("Ground wash, cowl brackets, hub and shaft, nails, the scratch and the pencil lines on the hat.", "Bodenlavierung, Haubenhalter, Nabe und Welle, Nägel, der Kratzer und die Bleistiftlinien auf dem Hut.")]),
    (100, s100,
     [("Pale hat with one light, a blue crescent and a small dark pool; the wheel is one dark band behind three hoops and four uprights; one strap, two green belts, a paper switch with its knob; ochre deck on sienna blocks; the zinc curb with ochre frame and dark well.",
       "Heller Hut mit einem Licht, blauer Mondsichel und kleiner dunkler Lache; das Laufrad ist ein dunkles Band hinter drei Reifen und vier Stäben; ein Stahlband, zwei grüne Bänder, ein Schalter aus Papier mit Knopf; ockerfarbenes Deck auf Klötzen in Siena; der Zinksockel mit Ockerrahmen und dunklem Schacht."),
      ("Strap painted 26 mm and belts 32 mm wide, curb flange 22 mm thick, screws 36 mm across.", "Stahlband 26 mm und Hebebänder 32 mm breit gemalt, Sockelflansch 22 mm dick, Schrauben 36 mm im Durchmesser."),
      ("Deck boards are one slab with two joints; screw and rust are one sienna dot; the cable tail is one dark dab.", "Die Deckbretter sind eine Platte mit zwei Fugen; Schraube und Rost sind ein Punkt in Siena; der Kabelrest ist ein dunkler Tupfer."),
      ("Blades, posts in the drawing, seal, link, bird dropping, scratch, splits, motor cable.", "Schaufeln, Pfosten in der Zeichnung, Plombe, Ring, Vogelkot, Kratzer, Risse, Motorkabel.")],
     [("Hollow turned hat with three soft lenses as touches, one dark wheel with its neck on the impeller bone, three hoops and eight wires, posts and motor inside, one deck slab on nine blocks and three boards, open curb ring with a dark floor.",
       "Hohler gedrehter Hut mit drei weichen Linsen als Tupfer, ein dunkles Laufrad mit Hals auf dem Laufradknochen, drei Reifen und acht Drähte, innen Pfosten und Motor, eine Deckplatte auf neun Klötzen und drei Brettern, offener Sockelring mit dunklem Boden."),
      ("Hat wall 12 mm, wires 10 mm, touches 7 to 26 mm proud.", "Hutwand 12 mm, Drähte 10 mm, Tupfer 7 bis 26 mm vorstehend."),
      ("The base plate is closed; the wheel is a full soft drum.", "Die Grundplatte ist geschlossen; das Laufrad ist eine volle weiche Trommel."),
      ("Ground wash, blades, brackets, nozzle, seal, link.", "Bodenlavierung, Schaufeln, Halter, Düse, Plombe, Ring.")]),
    (200, s200,
     [("One wash per mass: the pale hat with one blue touch, a blue cage band with the dark wheel in it, one dark switch dab, the ochre deck on three warm feet, the zinc curb with its dark well; a sepia strap and two green belts as single brush lines.",
       "Eine Lavierung je Masse: der helle Hut mit einem blauen Tupfer, ein blaues Korbband mit dem dunklen Laufrad darin, ein dunkler Tupfer als Schalter, das ockerfarbene Deck auf drei warmen Füßen, der Zinksockel mit dunklem Schacht; ein Stahlband in Sepia und zwei grüne Bänder als einzelne Pinselstriche."),
      ("Strap painted 40 mm (0.2 mm on paper), belts 48 mm, base plate 40 mm high, flange 42 mm.", "Stahlband 40 mm (0,2 mm auf dem Papier) gemalt, Hebebänder 48 mm, Grundplatte 40 mm hoch, Flansch 42 mm."),
      ("The timber frame of the curb is one ochre touch on its rim; boards, blocks and stringers are deck and feet.", "Der Holzrahmen des Sockels ist ein Ockertupfer auf seinem Rand; Bretter, Klötze und Querhölzer sind Deck und Füße."),
      ("Hoops, screws, knob, cables, chalk, grease, all pencil details.", "Reifen, Schrauben, Knopf, Kabel, Kreide, Fett, alle Bleistiftdetails.")],
     [("Hollow hat with a blue and a light crescent, an open cage ring at the foot with four stout posts and the dark wheel above it, deck slab on three feet, switch block, open curb ring with a dark floor, belts and strap halves on their own bones.",
       "Hohler Hut mit blauer und heller Mondsichel, ein offener Korbring am Fuß mit vier kräftigen Pfosten und dem dunklen Laufrad darüber, Deckplatte auf drei Füßen, Schalterblock, offener Sockelring mit dunklem Boden, Bänder und Bandhälften auf eigenen Knochen."),
      ("Hat wall 20 mm, posts 40 mm thick, touches 16 to 34 mm proud.", "Hutwand 20 mm, Pfosten 40 mm dick, Tupfer 16 bis 34 mm vorstehend."),
      ("The guard is only its lower ring, so that the wheel stays visible.", "Vom Gitter bleibt nur der untere Ring, damit das Laufrad sichtbar bleibt."),
      ("Ground wash, motor, top plate, wires.", "Bodenlavierung, Motor, Deckplatte des Ventilators, Drähte.")]),
    (500, s500,
     [("One pencil contour: the pale hat with a blue drop. Without a line the dark wheel band under it, the ochre pallet with a sienna drop, one sepia strap, and the zinc curb as flange, wall and dark well.",
       "Eine Bleistiftkontur: der helle Hut mit blauem Tropfen. Ohne Linie das dunkle Laufradband darunter, die ockerfarbene Palette mit einem Tropfen Siena, ein Stahlband in Sepia und der Zinksockel als Flansch, Wand und dunkler Schacht."),
      ("Wheel painted 556 mm across so that it fills the cage, strap 72 mm wide, flange 90 mm high.", "Laufrad 556 mm im Durchmesser gemalt, damit es den Korb füllt, Stahlband 72 mm breit, Flansch 90 mm hoch."),
      ("Cage, posts and wheel are one dark band; pallet and base plate one slab.", "Korb, Pfosten und Laufrad sind ein dunkles Band; Palette und Grundplatte eine Platte."),
      ("Switch (0.13 mm on paper), lifting belts, screws, timber frame, all traces of use.", "Schalter (0,13 mm auf dem Papier), Hebebänder, Schrauben, Holzrahmen, alle Gebrauchsspuren.")],
     [("A closed turned hat with one blue lens on its slope, the dark wheel on the impeller bone, the pallet block, two strap halves on their own bones, the curb as flange and open ring with a dark floor.",
       "Ein geschlossener gedrehter Hut mit einer blauen Linse auf seiner Schräge, das dunkle Laufrad auf dem Laufradknochen, der Palettenblock, zwei Bandhälften auf eigenen Knochen, der Sockel als Flansch und offener Ring mit dunklem Boden."),
      ("Touches 30 to 50 mm proud.", "Tupfer 30 bis 50 mm vorstehend."),
      ("The hat is not hollow at this scale.", "Der Hut ist in diesem Maßstab nicht hohl."),
      ("Ground wash, switch, guard, lifting belts.", "Bodenlavierung, Schalter, Gitter, Hebebänder.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
