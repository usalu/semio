"""🏗️ The solids of `street-court-house` at each scale, built from the plan: terrain, slabs, exterior walls of EPS between concrete skins with their larch timbers and windows, the partitions the rooms leave over with their doors, the stair core, the outer stair to the court, furniture, veranda, the pipe arches with their net, railings and copings.
"""
import math

from kernel import ORG, Bend, Part, Pipe, box, expand, fillet, panel, rod, slab, wall
from plan import *

ORG.update({"house": (X_REAR, 0.0), "cantilever": (X_FRONT, (SOFFIT + PARAPET) / 2), "court-fence": (COURT_X0, PARAPET), "sliding-door": (-7.45, F0)})
SKIN, LARCH = 0.88, 0.6
BAY = (COURT_X1 - COURT_X0 - 0.5) / 6
COPING = 0.03
REVEAL = 0.12
NET_DROP = PIPE_R + STRAND_D / 2
ARCH_PIECES = {50: 32, 100: 24, 200: 20, 500: 12}
"""🌈 Straight pieces of one arch in the model of each scale."""
GLASS = dict(mat="glass", role="glazing", tone=0.62, region="glazing", cls="glass")
STEEL = dict(mat="pipe-steel", tone=0.3)
GALVANISED = dict(mat="steel", tone=0.55)
RAILING = dict(mat="rail-glass", role="glazing", tone=0.7, cls="railing", thermal=False)
SIDE = {"east": ("z", -ZH, 1, "wall-east"), "west": ("z", ZH, -1, "wall-west"), "south": ("x", X_REAR, 1, "wall-south"), "north": ("x", X_FRONT, -1, "wall-north"), "top-south": ("x", X_TOP_REAR, 1, "wall-south"), "front": ("x", X_TIP, -1, "wall-north")}


def layers_of(s):
    """🥪 The wall layers a scale models, outermost first: name, depth from the outermost plane (from, to), material."""
    if s <= 100:
        return [("outer-skin", RELIEF, D_SKIN, "skin"), ("eps", D_SKIN, D_EPS, "eps"), ("inner-skin", D_EPS, T_WALL, "concrete")]
    return [("wall", 0.0, T_WALL, "skin")]


def shown(o, s):
    """🔎 Whether a facade opening is modelled at a scale."""
    return s < 500 or min(o["b"] - o["a"], o["y1"] - o["y0"]) >= 1.0


def face_ring(side, d, top):
    """🔲 The face of one side at the depth `d` of its wall as (along, height) points, so that every layer meets its neighbour round each corner: the side walls run through from the garden to the tip of the cantilever, from the strip foundation to the parapet, step down behind the roof terrace and start on the soffit skin in the cantilever; the layers of the end walls stand between them and reach over the terrace parapet at the set-back."""
    base, low, bridge = Y_GROUND_SLAB, TERRACE_PARAPET - (PARAPET - top), Y_BRIDGE if top < PARAPET else SOFFIT
    if side in ("east", "west"):
        rear, step, front = X_REAR + d, X_TOP_REAR + d, X_FRONT - d
        tip = X_TIP - min(d, D_SKIN)
        return [(rear, base), (front, base), (front, bridge), (tip, bridge), (tip, top), (step, top), (step, low), (rear, low)]
    return {
        "south": lambda h: [(-h, base), (h, base), (h, low), (-h, low)],
        "north": lambda h: [(-h, base), (h, base), (h, bridge), (ZI, bridge), (ZI, F2 - T_FLOOR), (-ZI, F2 - T_FLOOR), (-ZI, bridge), (-h, bridge)] if h > ZI else [(-h, base), (h, base), (h, F2 - T_FLOOR), (-h, F2 - T_FLOOR)],
        "top-south": lambda h: ([(-h, low), (-ZI, low)] if h > ZI else []) + [(-ZI, F2 - shell.FLOOR_FINISH), (ZI, F2 - shell.FLOOR_FINISH)] + ([(ZI, low), (h, low)] if h > ZI else []) + [(h, top), (GATE_Z - 0.1, top), (GATE_Z - 0.1, RF - (PARAPET - top)), (-GATE_Z + 0.1, RF - (PARAPET - top)), (-GATE_Z + 0.1, top), (-h, top)],
        "front": lambda h: [(-h, bridge), (h, bridge), (h, top), (-h, top)],
    }[side](max(ZI, ZH - d))


def timbers(ring, holes, seed, jambs):
    """🪵 The larch timbers of one side as rectangles (u0, u1, v0, v1): thick and few, of irregular width with irregular wide concrete between them, one row over all storeys. A timber runs as high as its wall and stops short of the openings above and below which it stands; it never straddles a jamb, a step or a corner: where chance puts it there it moves to the nearest place that is free, or is left out. `jambs` are the openings of all walls one above the other in the same front, which share the row."""
    dice, out = shell.Dice(seed), []
    stops = sorted({p[0] for p in ring})
    keep = [(a - TIMBER_MARGIN, b + TIMBER_MARGIN) for a, b in jambs]
    for a, b in zip(stops, stops[1:]):
        at, last = a + TIMBER_EDGE, a + TIMBER_EDGE - min(TIMBER_GAPS)
        while at < b - TIMBER_EDGE:
            w = dice.pick(TIMBER_WIDTHS)
            free = lambda u: last + min(TIMBER_GAPS) <= u + 1e-9 and u + w <= b - TIMBER_EDGE + 1e-9 and all(u + w <= h0 + 1e-9 or u >= h1 - 1e-9 or h0 + TIMBER_MARGIN <= u and u + w <= h1 - TIMBER_MARGIN for h0, h1 in keep)
            places = [at] + [p for h0, h1 in keep for p in (h0 - w, h1, h0 + TIMBER_MARGIN, h1 - TIMBER_MARGIN - w) if abs(p - at) < TIMBER_MOVE]
            u0 = min(filter(free, places), key=lambda p: abs(p - at), default=None)
            if u0 is not None:
                u1 = last = u0 + w
                for low, high in shell.crossing(ring, (u0 + u1) / 2):
                    blocked = [(y0, y1) for h0, h1, y0, y1 in holes if h0 < u1 and u0 < h1]
                    out += [(u0, u1, v0, v1) for v0, v1 in shell.clear((low, high), blocked, TIMBER_MARGIN) if v1 - v0 >= TIMBER_SHORTEST]
            at = max(at, last if u0 is not None else at) + (0.0 if u0 is not None else w) + dice.pick(TIMBER_GAPS)
    return out


def timber_ring(side, top):
    """📐 The outline the timbers of one side fill: the face above the splash water and above the terrace, with a concrete edge over the soffit."""
    foot, sill = F0 + TIMBER_FOOT, SOFFIT + TIMBER_EDGE
    if side in ("east", "west"):
        low = TERRACE_PARAPET - (PARAPET - top)
        return [(X_REAR + RELIEF, foot), (X_FRONT - RELIEF, foot), (X_FRONT - RELIEF, sill), (X_TIP - RELIEF, sill), (X_TIP - RELIEF, top), (X_TOP_REAR + RELIEF, top), (X_TOP_REAR + RELIEF, low), (X_REAR + RELIEF, low)]
    low, high = {"south": (foot, TERRACE_PARAPET - (PARAPET - top)), "north": (foot, SOFFIT), "top-south": (TERRACE + TIMBER_FOOT, top), "front": (sill, top)}[side]
    h = ZH - RELIEF
    return [(-h, low), (h, low), (h, high), (-h, high)]


def ext_wall(out, side, s):
    """🏛️ One side of the house in the layers of the scale with the lining and the filling of its openings and the larch timbers cast into its outer skin."""
    normal, outer_face, inward, region = SIDE[side]
    bone = "cantilever" if side == "front" else "house"
    ops = [o for o in FACADE if o["wall"] == side and shown(o, s)]
    clear = [(-ZI, ZI, F2, CEILING)] if side == "front" else [(o["a"], o["b"], o["y0"], o["y1"]) for o in ops]
    top = PARAPET - (COPING if s <= 100 else 0.0)
    at = lambda d: outer_face + inward * d
    look = dict(region=region, bone=bone, cls="wall")
    if side == "front" and s > 100:
        for name, y0, y1 in (("bottom", SOFFIT, F2), ("top", CEILING, top)):
            out.append(wall(f"wall-front-{name}", normal, at(0.0), at(T_WALL), -ZI, ZI, y0, y1, mat="skin", tone=SKIN, layer="inner-skin", struct=True, **look))
        return
    for name, d0, d1, mat in layers_of(s)[: 1 if side == "front" else 3]:
        grow = T_LINING if name == "eps" else 0.0
        holes = [(a - grow, b + grow, y0 - grow, y1 + grow) for a, b, y0, y1 in clear]
        out.append(panel(f"wall-{side}-{name}", normal, at(d0), at(d1), face_ring(side, d0 if normal == "z" else d1, top), holes, mat=mat, tone=SKIN if mat == "skin" else 0.78 if mat == "concrete" else 0.97, layer="inner-skin" if name == "wall" else name, struct=mat != "eps", steps=(X_TOP_REAR + d0, X_FRONT - d0) if normal == "z" else None, **look))
    if s <= 100:
        for n, (u0, u1, v0, v1) in enumerate(timbers(timber_ring(side, top), clear, TIMBER_SEED[side], [(o["a"], o["b"]) for o in FACADE if o["wall"] in {side, TIMBER_WITH.get(side)} - {"front"}])):
            out.append(wall(f"timber-{side}-{n + 1:02d}", normal, at(0.0), at(RELIEF), u0, u1, v0, v1, mat="larch", role="detail", tone=LARCH, thermal=False, **{**look, "cls": "timber"}))
    for o in () if side == "front" else ops:
        glaze(out, o, normal, outer_face, inward, region, s, bone)


def glaze(out, o, normal, outer_face, inward, region, s, bone):
    """🪟 The filling of one opening: the concrete lining that ties the two skins, sill, frame and pane of a window, the two panes of a sliding door, the leaf of a door, the glazed entrance with its door or the sectional gate of the garage."""
    a, b, y0, y1, kind, id = o["a"], o["b"], o["y0"], o["y1"], o["kind"], o["id"]
    at = lambda d: outer_face + inward * d
    flat = lambda pid, h0, h1, v0, v1, d0, d1, holes=(), **k: wall(pid, normal, at(d0), at(d1), h0, h1, v0, v1, holes, bone=k.pop("bone", bone), **k)
    pane = lambda pid, h0, h1, v0, v1, d0=REVEAL + 0.02, d1=REVEAL + 0.07, **k: flat(pid, h0, h1, v0, v1, d0, d1, sheet=s == 500, **{**GLASS, **k})
    metal = dict(mat="frame", role="detail", tone=0.3, cls="frame")
    framed = s == 50
    layer = "outer-skin" if s <= 100 else "inner-skin"
    sill = kind == "win" and framed
    t = 0.02
    if sill:
        out.append(flat(id + "-sill", a, b, y0, y0 + t, 0.0, REVEAL + 0.09, region="glazing", **metal))
    foot = y0 + (t if sill else 0)
    if s <= 100:
        e = T_LINING
        out.append(flat(id + "-lining", a - e, b + e, y0 - e, y1 + e, D_SKIN, D_EPS, [(a, b, y0, y1)], mat="skin", tone=SKIN, cls="wall", struct=True, region=region, layer="outer-skin"))
    i = (0.04 if b - a <= SMALL else 0.06) if framed else 0.0
    if i:
        out.append(flat(id + "-frame", a, b, foot, y1, REVEAL, REVEAL + (0.12 if kind == "slide" else 0.09), [(a + i, b - i, foot + i, y1 - i)] if kind != "garage" else [], region="glazing", struct=id == "sliding-dining", **metal))
    leaf = dict(mat="door", tone=0.45, region=region, cls="door", layer=layer, omit=("plan",))
    if kind == "door":
        out.append(flat(id + "-leaf", a + i, b - i, foot, y1 - i, REVEAL, REVEAL + 0.08, **leaf))
    elif kind == "entry":
        m = a + ENTRY_DOOR
        out.append(flat(id + "-leaf", a + i, m, foot, y1 - i, REVEAL, REVEAL + 0.08, **leaf))
        if s <= 100:
            out.append(flat(id + "-mullion", m, m + 0.1, foot, y1 - i, REVEAL, REVEAL + 0.09, region="glazing", **metal))
        out.append(pane(id + "-sidelight-glass", m + (0.1 if s <= 100 else 0.0), b - i, foot + i, y1 - i))
    elif kind == "garage":
        lines = lambda view, plane, sign: [[(a, y0 + (y1 - y0) * n / 4), (b, y0 + (y1 - y0) * n / 4)] for n in range(1, 4)] if view == "front" else []
        out.append(flat(id + "-panel", a + i, b - i, foot, y1 - i, REVEAL + 0.02, REVEAL + 0.07, mat="frame", tone=0.4, region=region, cls="door", layer=layer, decor=lines, sheet=s == 500))
    elif kind == "slide":
        mid = (a + b) / 2
        moving = id == "sliding-dining"
        out.append(pane(id + "-fixed-glass", a + i, mid + 0.05, foot + i, y1 - i, REVEAL + 0.01, REVEAL + 0.06))
        out.append(pane("sliding-door-glass" if moving else id + "-sliding-glass", mid - 0.05, b - i, foot + i, y1 - i, REVEAL + 0.06, REVEAL + 0.11, **({"bone": "sliding-door"} if moving else {})))
    else:
        out.append(pane(id + "-glass", a + i, b - i, foot + i, y1 - i))


def flight(id, x0, x1, f, z0, dirn, ground=False, **k):
    """🪜 One stair flight of nine risers as a stepped prism across x, rising from the level `f` at `z0` in the direction `dirn` along z; the ninth riser is the edge of the landing it meets."""
    n = RISERS // 2 - 1
    pts = [(f, z0) if ground else (f - 0.16, z0)]
    for i in range(n):
        pts += [(f + RISE * (i + 1), z0 + dirn * GOING * i), (f + RISE * (i + 1), z0 + dirn * GOING * (i + 1))]
    pts.append((f + RISE * n - 0.16, z0 + dirn * GOING * n))
    if ground:
        pts.append((f, z0 + dirn * 0.26))

    def treads(view, plane, sign):
        if view != "plan":
            return []
        return [[(x0, z0 + dirn * GOING * i), (x1, z0 + dirn * GOING * i)] for i in range(n + 1) if plane is None or f + RISE * (i + 1) < plane]

    return Part(id, "x", x0, x1, pts, cls="stair", uncut=("plan",), decor=treads, struct=k.pop("struct", True), tone=k.pop("tone", 0.85), **k)


def point_on(pts, i, t):
    """📍 The point at the share `t` of the segment `i` of a polyline."""
    (a0, b0), (a1, b1) = pts[i], pts[i + 1]
    return (a0 + (a1 - a0) * t, b0 + (b1 - b0) * t)


def nosing(f, z0, dirn, z):
    """📈 The height of the nosing line of a flight that starts at the level `f` at `z0`."""
    return f + RISE + (z - z0) * dirn * RISE / GOING


def arch_y(z, drop=0.0):
    """🌈 The height above the plan position z of the axis of an arch, or of the net that hangs `drop` inside it."""
    return PARAPET + (ARCH_RISE - drop) * math.sqrt(max(0.0, 1.0 - (z / (PIPE_Z - drop)) ** 2))


def arch_pts(n, drop=0.0):
    """🌈 Points (y, z) of the half ellipse of an arch from parapet to parapet, or of the net `drop` inside it."""
    turns = [math.pi * i / n for i in range(n + 1)]
    return [(PARAPET + (ARCH_RISE - drop) * math.sin(t), -(PIPE_Z - drop) * math.cos(t)) for t in turns]


def terrain(add):
    """🌍 The plot as a slim plate: the subsoil with the pit of the house, the gravel bed between and under its strip foundations, and one solid per surface: the lawn around house and garden, the gravel under the veranda with the splash strip along the west wall, the paved side path, the forecourt rising to the house and the street."""
    ground = dict(role="ground", bone="site", region="terrain", cls="terrain")
    plot = [(PLOT_X0, -PLOT_ZH), (PLOT_X1, -PLOT_ZH), (PLOT_X1, PLOT_ZH), (PLOT_X0, PLOT_ZH)]
    house = [(X_REAR, -ZH), (X_FRONT, -ZH), (X_FRONT, ZH), (X_REAR, ZH)]
    west = ZH + STRIP
    rear, front, half = X_REAR + RELIEF, X_FRONT - RELIEF, ZH - RELIEF
    add(slab("terrain-soil", DATUM, Y_GROUND_SLAB, plot, [house], mat="soil", tone=0.55, **ground))
    add(slab("terrain-house-bed", DATUM, FOOT, house, mat="gravel", tone=0.6, **ground))
    for n, ((_, x0), (x1, _)) in enumerate(zip(FOOTINGS_X, FOOTINGS_X[1:])):
        add(slab(f"terrain-bay-bed-{n + 1}", FOOT, Y_GROUND_SLAB, rect(x0, x1, -FOOTING_Z, FOOTING_Z), mat="gravel", tone=0.6, **ground))
    add(slab("terrain-lawn", -0.25, 0.0, [(PLOT_X0, -PLOT_ZH), (X_STREET, -PLOT_ZH), (X_STREET, PATH_Z0), (X_VERANDA, PATH_Z0), (X_VERANDA, west), (X_STREET, west), (X_STREET, PLOT_ZH), (PLOT_X0, PLOT_ZH)], mat="lawn", tone=0.7, **ground))
    add(slab("terrain-gravel", -0.25, 0.0, [(X_VERANDA, PATH_Z0), (ARM_X1, PATH_Z0), (ARM_X1, -half), (rear, -half), (rear, half), (front, half), (front, west), (X_VERANDA, west)], mat="gravel", tone=0.6, **ground))
    add(slab("terrain-path", -0.25, 0.0, [(ARM_X1, PATH_Z0), (X_STREET, PATH_Z0), (X_STREET, -half), (ARM_X1, -half)], mat="paving", tone=0.82, **ground))
    add(Part("terrain-forecourt", "z", -half, west, [(front, -0.25), (X_STREET, -0.25), (X_STREET, 0.0), (front, APRON)], mat="paving", tone=0.82, **ground))
    add(Part("terrain-street", "z", -PLOT_ZH, PLOT_ZH, [(X_STREET, -0.25), (PLOT_X1, -0.25), (PLOT_X1, -0.12), (X_KERB + 0.15, -0.12), (X_KERB, 0.0), (X_STREET, 0.0)], mat="asphalt", tone=0.45, **ground))


def slabs(add, s):
    """🟫 The strip foundations, the floors and the roofs, each two concrete skins on an EPS core under its finish; the stair well is a bay cut from the west edge of the two upper floors. Upper skin and finish of the second floor and the roof run on into the cantilever, whose underside is the pigmented soffit skin."""
    layered = s <= 100
    e = shell.INNER
    well = lambda x0, x1, e=0.0: [(x0, -ZI), (x1, -ZI), (x1, ZI), (CORE_X1 + e, ZI), (CORE_X1 + e, STAIR_Z0 - e), (CORE_X0 - e, STAIR_Z0 - e), (CORE_X0 - e, ZI), (x0, ZI)]
    well_edge = [(CORE_X0 - e, ZI), (CORE_X0 - e, STAIR_Z0 - e), (CORE_X1 + e, STAIR_Z0 - e), (CORE_X1 + e, ZI), (CORE_X1, ZI), (CORE_X1, STAIR_Z0), (CORE_X0, STAIR_Z0), (CORE_X0, ZI)]
    bay = lambda x0, x1: rect(x0, x1, -ZI, ZI)
    con = dict(cls="slab", struct=True, tone=0.78)
    ins = dict(mat="eps", tone=0.97, cls="insulation")
    screed = dict(mat="screed", tone=0.88, cls="floor", sheet=s == 500)
    paved = dict(mat="paving", tone=0.82, cls="floor")
    larch = dict(mat="larch", role="detail" if s < 500 else "body", tone=0.72, cls="floor", sheet=s == 500)
    foot = dict(cls="footing", struct=True, tone=0.74)
    add(slab("strip-foundations", FOOT, Y_GROUND_SLAB, rect(X_REAR, X_FRONT, -ZH, ZH), [rect(x0, x1, -FOOTING_Z, FOOTING_Z) for (_, x0), (x1, _) in zip(FOOTINGS_X, FOOTINGS_X[1:])], **foot))

    def deck(id, y0, y1, ring, finish, roof=False, open_below=False, labels=None, core=None, **k):
        labels = labels or {}
        for part, a, b in shell.slab(y0, y1, roof) if layered else [("over", y0, y1 - (shell.ROOF_FINISH if roof else shell.FLOOR_FINISH)), ("finish", y1 - (shell.ROOF_FINISH if roof else shell.FLOOR_FINISH), y1)]:
            if part == "under" and open_below or part == "finish" and finish is None:
                continue
            a = Y_BRIDGE if part == "core" and open_below else a
            if part == "core" and core:
                add(slab(f"{id}-edge", a, b, well_edge, **con))
            add(slab(f"{id}-{part}", a, b, core if part == "core" and core else ring, **{**(ins if part == "core" else finish if part == "finish" else con), **({"layer": labels[part]} if part in labels else {}), **k}))

    roofing = dict(region="roof", labels={"under": "roof-under", "core": "roof-eps", "over": "roof-over", "finish": "roof-surface"})
    soffit = dict(bone="cantilever", region="cantilever-soffit", labels={"core": "soffit-eps", "over": "soffit-over"})
    set_back, street, tip, under = (X_TOP_REAR + RELIEF, X_FRONT - RELIEF, X_TIP - D_SKIN, F2 - T_FLOOR) if layered else (X_TOP_REAR, X_FRONT, X_FASCIA, F2 - T_FLOOR)
    deck("ground-floor", Y_GROUND_SLAB, F0, bay(-XI, XI), screed)
    deck("first-floor", F1 - T_FLOOR, F1, well(-XI, XI), screed, core=well(-XI, XI, e))
    deck("second-floor", under, F2, well(set_back, street), None, core=well(set_back, street, e))
    add(slab("second-floor-finish", F2 - shell.FLOOR_FINISH, F2, well(X_TOP_REAR + T_WALL, X_GLASS), **screed))
    deck("terrace-roof", under, TERRACE, bay(-XI, set_back), paved, True, **roofing)
    deck("cantilever-floor", SOFFIT, F2, bay(street, tip), None, open_below=layered, **soffit)
    add(slab("loggia-deck", F2 - shell.FLOOR_FINISH, F2, bay(X_GLASS, tip), layer="soffit-skin", bone="cantilever", region="cantilever-soffit", **larch))
    if layered:
        add(slab("cantilever-soffit-skin", SOFFIT, Y_BRIDGE, rect(street, X_TIP - RELIEF, -ZH + RELIEF, ZH - RELIEF), mat="skin", layer="soffit-skin", bone="cantilever", region="cantilever-soffit", **{**con, "tone": SKIN}))
    deck("roof", CEILING, RF, bay(X_TOP_REAR + T_WALL, street), None, True, **roofing)
    deck("cantilever-roof", CEILING, RF, bay(street, X_FASCIA), None, True, bone="cantilever", **roofing)
    top = dict(cls="floor", region="roof", layer="roof-surface")
    add(slab("roof-deck", RF - shell.ROOF_FINISH, RF, bay(X_TOP_REAR + T_WALL, COURT_X0), mat="paving", tone=0.82, **top))
    add(slab("roof-court-floor", RF - shell.ROOF_FINISH, RF, bay(COURT_X0, X_FASCIA), mat="court-surface", tone=0.66, **top))


def line_band(pts, w):
    """➖ The outline of a painted line of the width `w` along an open polyline of (x, z) points, as (z, x) points of a slab profile."""
    left, right = [], []
    n = len(pts)
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, n - 1)]
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        nx, nz = -(b[1] - a[1]) / length * w / 2, (b[0] - a[0]) / length * w / 2
        left.append((p[1] + nz, p[0] + nx))
        right.append((p[1] - nz, p[0] - nx))
    return left + right[::-1]


def court_marks():
    """🏀 The centre lines of the markings of the half-court as polylines of (x, z) points: boundary, key, free-throw circle, arc and no-charge semicircle; the hoop stands at the street end."""
    x0, x1, zc = COURT_X0 + 0.6, COURT_X1 - 0.6, ZI - 0.15
    ring = x1 - 1.575
    circle = lambda cx, r, a0, a1, n: [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
    return {"boundary": [(x0, -zc), (x1, -zc), (x1, zc), (x0, zc)], "key": [(x1, -2.45), (x1 - 5.8, -2.45), (x1 - 5.8, 2.45), (x1, 2.45)], "free-throw-circle": circle(x1 - 5.8, 1.8, 90, 270, 16), "arc": [(x1, -3.9)] + circle(ring, 3.9, 270, 90, 20) + [(x1, 3.9)], "no-charge": circle(ring, 1.25, 270, 90, 12)}


def envelope(add, out, s):
    """🧱 The exterior walls with their openings, the frame of the cantilever front with the parapet over the loggia, the glass front, copings and glass railings."""
    fine, mid = s == 50, s <= 100
    cope = COPING if mid else 0.0
    low_top, top = TERRACE_PARAPET - cope, PARAPET - cope
    for side in SIDE:
        ext_wall(out, side, s)
    if mid:
        edge = dict(cls="wall", bone="cantilever", region="wall-north")
        inner = dict(edge, tone=0.78, layer="inner-skin", struct=True)
        add(box("fascia-inner-skin", X_FASCIA, X_FASCIA + shell.INNER, CEILING, top, -ZI, ZI, axis="x", **inner))
        add(box("fascia-under-skin", X_FASCIA + shell.INNER, X_TIP - D_SKIN, CEILING, CEILING + shell.INNER, -ZI, ZI, axis="x", **inner))
        add(box("fascia-eps", X_FASCIA + shell.INNER, X_TIP - D_SKIN, CEILING + shell.INNER, top, -ZI, ZI, axis="x", mat="eps", tone=0.97, layer="eps", **edge))
    front = dict(GLASS, bone="cantilever", sheet=s == 500)
    if fine:
        for n, o in enumerate(o for o in FACADE if o["wall"] == "front"):
            slide = o["kind"] == "slide"
            add(wall(f"loggia-glass-{n + 1}", "x", X_GLASS + (0.01 if slide else 0.06), X_GLASS + (0.06 if slide else 0.11), o["a"] - (0.1 if slide else 0), o["b"] + (0.1 if slide else 0), F2, CEILING, **front))
    else:
        add(wall("loggia-glass", "x", X_GLASS + 0.04, X_GLASS + 0.09, -ZI, ZI, F2, CEILING, **front))
    rail = dict(RAILING, sheet=s >= 200)
    m = T_WALL / 2
    add(box("loggia-railing", X_FASCIA + 0.09, X_FASCIA + 0.11, F2, F2 + RAIL, -ZI, ZI, axis="x", bone="cantilever", **rail))
    add(box("terrace-railing-south", X_REAR + m - 0.01, X_REAR + m + 0.01, TERRACE_PARAPET, TERRACE + RAIL, -ZH + m - 0.01, ZH - m + 0.01, axis="x", **rail))
    for side, z in (("east", -ZH + m), ("west", ZH - m)):
        add(box(f"terrace-railing-{side}", X_REAR + m + 0.01, X_TOP_REAR, TERRACE_PARAPET, TERRACE + RAIL, z - 0.01, z + 0.01, axis="z", **rail))
        add(box(f"roof-railing-{side}", X_TOP_REAR + m + 0.01, ARCH_XS[0] - PIPE_R, PARAPET, RF + RAIL, z - 0.01, z + 0.01, axis="z", **rail))
    for side, z0, z1 in (("east", -ZH + m - 0.01, -GATE_Z + 0.1), ("west", GATE_Z - 0.1, ZH - m + 0.01)):
        add(box(f"roof-railing-south-{side}", X_TOP_REAR + m - 0.01, X_TOP_REAR + m + 0.01, PARAPET, RF + RAIL, z0, z1, axis="x", **rail))
    if mid:
        e = 0.02
        cap = dict(mat="coping", role="detail", tone=0.6, cls="coping")
        add(Part("coping-terrace", "y", low_top, TERRACE_PARAPET, [(p[1], p[0]) for p in [(X_REAR - e, -ZH - e), (X_TOP_REAR + RELIEF, -ZH - e), (X_TOP_REAR + RELIEF, -ZI + e), (-XI + e, -ZI + e), (-XI + e, ZI - e), (X_TOP_REAR + RELIEF, ZI - e), (X_TOP_REAR + RELIEF, ZH + e), (X_REAR - e, ZH + e)]], **cap))
        g = GATE_Z - 0.1
        if fine:
            add(box("coping-gate-sill", X_TOP_REAR - e, X_TOP_REAR + T_WALL + e, RF - cope, RF, -g, g, axis="y", **cap))
            for side, z0, z1 in (("east", -g, -g + 0.02), ("west", g - 0.02, g)):
                add(box(f"coping-gate-jamb-{side}", X_TOP_REAR - e, X_TOP_REAR + T_WALL + e, RF, top, z0, z1, axis="z", **cap))
        add(Part("coping-roof", "y", top, PARAPET, [(p[1], p[0]) for p in [(X_TOP_REAR - e, -g), (X_TOP_REAR - e, -ZH - e), (X_TIP + e, -ZH - e), (X_TIP + e, ZH + e), (X_TOP_REAR - e, ZH + e), (X_TOP_REAR - e, g), (X_TOP_REAR + T_WALL + e, g), (X_TOP_REAR + T_WALL + e, ZI - e), (X_FASCIA - e, ZI - e), (X_FASCIA - e, -ZI + e), (X_TOP_REAR + T_WALL + e, -ZI + e), (X_TOP_REAR + T_WALL + e, -g)]], struct=True, **cap))


def interior(add, s):
    """🚪 Partitions with their door openings, frames and leaves; the dog-leg stair with its spine wall, guard, handrails and the cupboard under its upper flight; the furniture and the two service shafts."""
    fine, mid = s == 50, s <= 100
    white = dict(mat="door-white", role="detail", cls="door")
    for storey, f in LEVEL.items():
        tag = storey.split("-")[0]
        doors = [o for o in of(INNER, storey) if o["kind"] == "door" or o["height"] < clear(storey)]
        for n, (x0, x1, z0, z1, along) in enumerate(partitions(storey)):
            normal, n0, n1, h0, h1 = ("z", z0, z1, x0, x1) if along == "x" else ("x", x0, x1, z0, z1)
            thick = n1 - n0
            if s == 500 and thick < 0.19:
                continue
            mine = []
            for o in doors:
                (px, pz), (qx, qz) = o["line"]
                if x0 - 1e-9 <= (px + qx) / 2 <= x1 + 1e-9 and z0 - 1e-9 <= (pz + qz) / 2 <= z1 + 1e-9:
                    mine.append((o, *sorted((px, qx) if along == "x" else (pz, qz))))
            core = thick >= 0.19
            t = shell.INNER
            for name, a0, a1, mat in [("-skin-1", n0, n0 + t, "concrete"), ("-eps", n0 + t, n1 - t, "eps"), ("-skin-2", n1 - t, n1, "concrete")] if core and mid else [("", n0, n1, "concrete" if core else "plasterboard")]:
                add(wall(f"{tag}-wall-{n + 1:02d}{name}", normal, a0, a1, *((h0 + t, h1 - t) if mat == "eps" else (h0, h1)), f, f + clear(storey), [(a, b, f, f + DOOR_H) for _, a, b in mine], mat=mat, tone={"concrete": 0.78, "eps": 0.97}.get(mat, 0.9), cls="partition", struct=mat == "concrete"))
            for end, a, b in (("start", h0, h0 + t), ("end", h1 - t, h1)) if core and mid else ():
                add(wall(f"{tag}-wall-{n + 1:02d}-{end}", normal, n0 + t, n1 - t, a, b, f, f + clear(storey), mat="concrete", tone=0.78, cls="partition"))
            if mid:
                for o, a, b in mine:
                    if o["kind"] != "door":
                        continue
                    add(wall(f"{tag}-{o['id']}-frame", normal, n0 - 0.01, n1 + 0.01, a, b, f, f + DOOR_H, [(a + 0.04, b - 0.04, f, f + DOOR_H - 0.04)], tone=0.55, **{**white, "cls": "door-frame"}))
                    c = (n0 + n1) / 2
                    add(wall(f"{tag}-{o['id']}-leaf", normal, c - 0.02, c + 0.02, a + 0.04, b - 0.04, f, f + DOOR_H - 0.04, omit=("plan",), **({"mat": "glass", "role": "glazing", "tone": 0.62, "cls": "door"} if o["glazed"] else {**white, "tone": 0.9})))
    plaster = dict(mat="plasterboard", tone=0.9, cls="partition")
    add(box("stair-spine", SPINE_X0, SPINE_X1, F0, F2 + 1.0, STAIR_Z0, STAIR_ZL, axis="x", **plaster))
    add(box("stair-guard", SPINE_X1, CORE_X1, F2, F2 + 1.0, STAIR_Z0 - 0.1, STAIR_Z0, axis="z", **plaster))
    a, b = CUPBOARD_DOOR
    add(wall("stair-cupboard-wall", "z", STAIR_Z0, STAIR_Z0 + 0.1, CORE_X0, SPINE_X0, F0, F0 + 2.85, [(a, b, F0, F0 + 2.0)], **plaster))
    if mid:
        add(wall("stair-cupboard-leaf", "z", STAIR_Z0 + 0.03, STAIR_Z0 + 0.07, a, b, F0, F0 + 2.0, omit=("plan",), tone=0.9, **white))
    mid_level = RISE * RISERS / 2
    for name, f in (("ground", F0), ("first", F1)):
        add(flight(f"stair-{name}-lower-flight", SPINE_X1, CORE_X1, f, STAIR_Z0, 1, ground=name == "ground"))
        add(box(f"stair-{name}-landing", CORE_X0, CORE_X1, f + mid_level - 0.18, f + mid_level, STAIR_ZL, ZI, axis="y", cls="stair", struct=True, tone=0.85, uncut=("plan",)))
        add(flight(f"stair-{name}-upper-flight", CORE_X0, SPINE_X0, f + mid_level, STAIR_ZL, -1))
        if s <= 200:
            rail = dict(STEEL, role="detail", cls="handrail")
            lower = [(nosing(f, STAIR_Z0, 1, STAIR_Z0 + 0.06) + 0.9, STAIR_Z0 + 0.06), (f + mid_level + 0.9, STAIR_ZL), (f + mid_level + 0.9, STAIR_ZL + 0.5)]
            upper = [(f + mid_level + 0.9, STAIR_ZL + 0.5), (f + mid_level + 0.9 + RISE, STAIR_ZL), (nosing(f + mid_level, STAIR_ZL, -1, STAIR_Z0 + 0.16) + 0.9, STAIR_Z0 + 0.16)]
            off = 0.07 if fine else RAIL_D / 2
            for part, x, wall_x, pts, at in (("lower", CORE_X1 - off, CORE_X1, lower, ((0, 0.2), (1, 0.6))), ("upper", CORE_X0 + off, CORE_X0, upper, ((0, 0.4), (1, 0.8)))):
                add(Pipe(f"stair-{name}-{part}-handrail", "x", x, fillet(pts, 0.15, 6 if fine else 3), RAIL_D / 2, 0.003, **rail))
                if fine:
                    for m, (y, z) in enumerate(point_on(pts, i, t) for i, t in at):
                        add(rod(f"stair-{name}-{part}-handrail-bracket-{m + 1}", "x", min(x, wall_x), max(x, wall_x), y, z, 0.016, 6, mat="pipe-steel", tone=0.3, role="detail", cls="handrail"))
    if mid:
        for f in FIXTURES:
            if f["solid"] and (fine or f["kind"] in FIXED):
                x0, x1, z0, z1 = f["box"]
                y = TERRACE if f["room"] == "terrace" else LEVEL[f["storey"]]
                shaft = f["kind"] == "shaft"
                add(box(f"{f['storey'].split('-')[0]}-{f['id']}", x0, x1, y, y + f["h"], z0, z1, axis="y", mat=MATERIAL.get(f["kind"], "fitout"), role="body" if shaft else "detail", tone=0.9 if shaft else 0.8, cls="partition" if shaft else "furniture", cut=shaft))


def court_stair(add, s):
    """🪜 The outer stair from the roof terrace to the court, a light steel stair: two flights of open grating treads between flat stringers along the east edge of the terrace, a half landing on two posts, a head platform that lies on the parapet and roofs the terrace door, glass guards and sky-blue pipe handrails. At 1:200 and 1:500 each flight is one stepped prism."""
    fine, mid = s == 50, s <= 100
    half = TERRACE + RISE * RISERS / 2
    n = RISERS // 2 - 1
    steel = dict(GALVANISED, cls="stair")
    slope = RISE / GOING
    lanes = (("lower", OUT_X0, OUT_XM0, TERRACE, OUT_Z_FOOT, -1), ("upper", OUT_XM1, OUT_X1, half, OUT_Z_LAND, 1))
    for name, x0, x1, f, z0, dirn in lanes:
        if not mid:
            add(flight(f"court-stair-{name}-flight", x0, x1, f, z0, dirn, ground=name == "lower", mat="steel", struct=False))
            continue
        za, zb = sorted((z0, z0 + dirn * GOING))
        add(box(f"court-stair-{name}-tread", x0 + 0.02, x1 - 0.02, f + RISE - 0.04, f + RISE, za, zb, axis="y", rep=(n, (0, RISE, dirn * GOING)), uncut=("plan",), **steel))
        top = lambda z: f + RISE + 0.03 + (z - z0) * dirn * slope
        z1 = z0 + dirn * GOING * n
        if name == "lower":
            ring = [(f, z0 + 0.02), (top(z0 + 0.02), z0 + 0.02), (top(z1), z1), (top(z1) - 0.3, z1), (f, z0 - (0.27 - RISE) / slope)]
        else:
            ring = [(top(z0) - 0.3, z0), (top(z0), z0), (top(z1), z1), (top(z1) - 0.3, z1)]
        for side, x in (("south", x0), ("north", x1 - 0.02)):
            add(Part(f"court-stair-{name}-stringer-{side}", "x", x, x + 0.02, ring, uncut=("plan",), **steel))
    plate = {50: 0.06, 100: 0.06, 200: 0.06, 500: 0.16}[s]
    edge = X_TOP_REAR - (0.02 if mid else 0.0)
    add(box("court-stair-landing", OUT_X0, edge, half - plate, half, -ZI, OUT_Z_LAND, axis="y", uncut=("plan",), **steel))
    add(box("court-stair-platform", OUT_XM1, edge, RF - plate, RF, OUT_Z_FOOT, OUT_Z_HEAD, axis="y", uncut=("plan",), **steel))
    if s <= 200:
        for name, x in (("south", OUT_X0 + 0.06), ("north", OUT_X1 - 0.06)):
            add(rod(f"court-stair-post-{name}", "y", TERRACE, half - plate, -ZI + 0.08, x, 0.0761, 12, **steel))
    if s == 500:
        return
    glass = dict(RAILING, sheet=s >= 200)
    drop = 0.1
    low = lambda z: nosing(TERRACE, OUT_Z_FOOT, -1, z)
    lower_line = [(low(OUT_Z_FOOT), OUT_Z_FOOT), (half, OUT_Z_LAND)]
    centre_line = [(half, OUT_Z_LAND - GOING), (RF, OUT_Z_FOOT), (RF, OUT_Z_HEAD)]
    panel_of = lambda line: [(y - drop, z) for y, z in line] + [(y + GUARD, z) for y, z in reversed(line)]
    add(Part("court-stair-outer-guard", "x", OUT_X0 - 0.028, OUT_X0 - 0.012, panel_of(lower_line + [(half, -ZI)]), **glass))
    add(Part("court-stair-inner-guard", "x", OUT_XM0 + 0.012, OUT_XM0 + 0.028, panel_of(lower_line), **glass))
    add(Part("court-stair-centre-guard", "x", OUT_XM1 - 0.028, OUT_XM1 - 0.012, panel_of(centre_line), **glass))
    for name, z, x0, x1, y in (("landing", -ZI + 0.02, OUT_X0, edge, half), ("platform", OUT_Z_HEAD - 0.02, OUT_XM1, edge, RF)):
        add(box(f"court-stair-{name}-guard", x0, x1, y - drop, y + GUARD, z - 0.008, z + 0.008, axis="z", **glass))
    for name, corners in court_rails().items():
        add(Bend(f"court-stair-{name}-handrail", shell.pipe_line(corners, [RAIL_BEND] * (len(corners) - 2), RAIL_STEP[s]), RAIL_D / 2, 0.003, **dict(STEEL, role="detail", cls="handrail")))


GUARD, RAIL_SLOT, RAIL_BEND, RAIL_STEP = 1.03, 0.008, 0.15, {50: 0.03, 100: 0.03, 200: 0.03}
"""🌙 Height of the glass guards of the court stair, how deep their edge sits in the slot of the handrail, bend radius of the handrails of the court stair (3.5 diameters) and the piece length in their bends."""


def court_rails():
    """🌙 The two handrails of the court stair as corners (x, y, z), one pipe per side: the outer springs plumb from the terrace, climbs the lower flight, turns round the half landing, climbs along the wall and ends plumb on the platform; the inner springs from the half landing, climbs the open side of the upper flight, turns along the platform to the wall and ends plumb there."""
    half = TERRACE + RISE * RISERS / 2
    over = GUARD + RAIL_D / 2 - RAIL_SLOT
    xo, xi, xw, back, end = OUT_X0 - 0.02, OUT_XM1 - 0.02, X_TOP_REAR - 0.08, -ZI + 0.02, OUT_Z_HEAD - 0.02
    foot, turn, head = OUT_Z_FOOT + 0.2, OUT_Z_LAND - GOING, OUT_Z_FOOT + 0.02
    slope = RISE / GOING
    return {
        "outer": [(xo, TERRACE, foot), (xo, nosing(TERRACE, OUT_Z_FOOT, -1, foot) + over, foot), (xo, half + over, OUT_Z_LAND), (xo, half + over, back), (xw, half + over, back), (xw, half + over, turn), (xw, half + over + (head - turn) * slope, head), (xw, RF, head)],
        "inner": [(xi, half, turn), (xi, half + over, turn), (xi, RF + over, OUT_Z_FOOT), (xi, RF + over, end), (xw, RF + over, end), (xw, RF, end)],
    }


def veranda(add, s):
    """🪵 The larch veranda along the garden front with its arm to the dining room door: one riser above the lawn, so its whole edge is a step into the garden. At 1:50 it is boards on joists."""
    larch = dict(mat="larch", role="body" if s == 500 else "detail", tone=0.72, cls="veranda")
    ring = [(X_VERANDA, PATH_Z0), (ARM_X1, PATH_Z0), (ARM_X1, -ZH), (X_REAR + RELIEF, -ZH), (X_REAR + RELIEF, ZH), (X_VERANDA, ZH)]
    if s != 50:
        add(slab("veranda-deck", 0.0, F0, ring, **larch))
        return
    pitch, gap = 0.15, 0.008
    add(box("veranda-board", X_VERANDA, X_VERANDA + pitch - gap, 0.122, F0, PATH_Z0, ZH, axis="y", rep=(round((X_REAR - X_VERANDA) / pitch), (pitch, 0, 0)), **larch))
    add(box("veranda-arm-board", X_REAR, X_REAR + pitch - gap, 0.122, F0, PATH_Z0, -ZH, axis="y", rep=(round((ARM_X1 - X_REAR) / pitch), (pitch, 0, 0)), **larch))
    joist = {**larch, "tone": 0.6}
    add(box("veranda-arm-joist", X_VERANDA, ARM_X1 - gap, 0.0, 0.122, PATH_Z0 + 0.05, PATH_Z0 + 0.11, axis="x", rep=(3, (0, 0, 0.6)), **joist))
    count = 16
    add(box("veranda-joist", X_VERANDA, X_REAR - gap, 0.0, 0.122, -ZH + 0.08, -ZH + 0.14, axis="x", rep=(count, (0, 0, (2 * ZH - 0.22) / (count - 1))), **joist))


def court(add, s):
    """🏀 The court fence: seven equal sky-blue pipe arches springing plumb from base plates bolted into both skins of the parapets, three purlins, the net as a typified mesh of strands from the parapets to the pipes (the hoops of a bay are one set of chords repeated from bay to bay) with one gate frame in the south gable, whose leaf is a curtain of the same net, the painted lines of the half-court, the hoop at the street end and the heat pump beside the court."""
    fine, mid = s == 50, s <= 100
    pipe = dict(STEEL, bone="court-fence", cls="pipe", struct=True)
    x0, x1 = ARCH_XS[0], ARCH_XS[-1]
    along = lambda count: (count, (BAY, 0, 0))
    add(Pipe("court-pipe", "x", x0, arch_pts(ARCH_PIECES[s]), PIPE_R, 0.005, rep=along(7), **pipe))
    if fine:
        plate = dict(GALVANISED, role="detail", bone="court-fence", cls="pipe")
        for side, z in (("east", -PIPE_Z), ("west", PIPE_Z)):
            add(box(f"court-pipe-plate-{side}", x0 - 0.12, x0 + 0.12, PARAPET, PARAPET + 0.015, z - 0.17, z + 0.17, axis="y", rep=along(7), **plate))
            for m, (dx, dz) in enumerate(((-0.09, -0.14), (0.09, -0.14), (0.09, 0.14), (-0.09, 0.14))):
                add(box(f"court-pipe-bolt-{side}-{m + 1}", x0 + dx - 0.015, x0 + dx + 0.015, PARAPET + 0.015, PARAPET + 0.04, z + dz - 0.015, z + dz + 0.015, axis="y", rep=along(7), **plate))
    for name, z in (("ridge", 0.0), ("east", -3.0), ("west", 3.0)):
        add(rod(f"court-purlin-{name}", "x", x0, x1, arch_y(z), z, PURLIN_D, 12 if mid else 6, slender=s == 500, **pipe))
    net = dict(mat="net", role="texture", tone=0.45, bone="court-fence", cls="net", slender=True, texture=True, thermal=False, opaque=False, cut=False)
    pitch = {50: 0.6, 100: 1.2, 200: 2.4, 500: 4.0}[s]
    count = round(2 * PIPE_Z / pitch)
    edge = PIPE_Z - NET_DROP
    zs = [-edge + 2 * edge * k / count for k in range(1, count)]
    for k, z in enumerate([-edge] + zs + [edge]):
        add(rod(f"court-net-line-{k + 1:02d}", "x", x0, x1, max(arch_y(z, NET_DROP), PARAPET + STRAND_D), z, STRAND_D, 6, **net))
    hoops = {50: 3, 100: 1, 200: 0, 500: 0}[s]
    for k in range(1, hoops + 1):
        add(Pipe(f"court-net-hoop-{k}", "x", x0 + BAY * k / (hoops + 1), arch_pts(ARCH_PIECES[s], NET_DROP), STRAND_D / 2, rep=along(6), **net))
    gate_top = RF + 2.1
    for name, x, foot in (("south", x0, RF), ("north", x1, PARAPET)):
        for k, z in enumerate(zs):
            add(rod(f"court-net-{name}-post-{k + 1:02d}", "y", foot if abs(z) < ZI else PARAPET, arch_y(z, NET_DROP), z, x, STRAND_D, 6, **net))
        for k in range(int((ARCH_RISE + PARAPET - foot) / pitch) + 1):
            y = foot + STRAND_D + k * pitch
            half = min(ZI if y < PARAPET else edge, edge * math.sqrt(max(0.0, 1.0 - max(0.0, (y - PARAPET) / (ARCH_RISE - NET_DROP)) ** 2)))
            if half > 0.3:
                add(rod(f"court-net-{name}-row-{k + 1:02d}", "z", -half, half, x, y, STRAND_D, 6, **net))
    add(Pipe("court-gate-frame", "x", x0, fillet([(RF, -GATE_Z), (gate_top, -GATE_Z), (gate_top, GATE_Z), (RF, GATE_Z)], 0.2, 8 if mid else 6), PURLIN_D / 2, 0.004, mat="pipe-steel", tone=0.3, role="detail" if s < 500 else "body", bone="court-fence", cls="pipe", slender=s == 500))
    if fine:
        for side, z in (("east", -GATE_Z), ("west", GATE_Z)):
            add(box(f"court-gate-foot-{side}", x0 - 0.08, x0 + 0.08, RF, RF + 0.012, z - 0.08, z + 0.08, axis="y", **plate))
    if mid:
        paint = dict(mat="line-paint", role="texture", tone=1.0, cls="marking", texture=True, thermal=False, cut=False, omit=("standard", "drawing", "plan", "elevation"))
        for name, line in court_marks().items():
            if name == "boundary":
                (xa, za), _, (xb, zb), _ = line
                add(slab(f"court-line-{name}", RF, RF + 0.003, rect(xa - 0.025, xb + 0.025, za - 0.025, zb + 0.025), [rect(xa + 0.025, xb - 0.025, za + 0.025, zb - 0.025)], **paint))
            else:
                add(Part(f"court-line-{name}", "y", RF, RF + 0.003, line_band(line, 0.05), **paint))
    hoop = dict(GALVANISED, role="detail" if s < 500 else "body", cls="hoop")
    add(box("court-hoop-post", 13.45, 13.57, RF, RF + 3.05, -0.06, 0.06, axis="y", **hoop))
    add(box("court-hoop-arm", 12.24, 13.45, RF + 2.93, RF + 3.05, -0.05, 0.05, axis="z", **hoop))
    add(box("court-hoop-backboard", 12.20, 12.24, RF + 2.75, RF + 3.65, -0.6, 0.6, axis="x", mat="rail-glass", role=hoop["role"], tone=0.85, cls="hoop", sheet=s == 500))
    if fine:
        add(box("court-hoop-bracket", 12.02, 12.20, RF + 3.03, RF + 3.05, -0.05, 0.05, axis="y", **hoop))
        cx = 12.20 - 0.15 - 0.225
        circle = lambda r: [(r * math.sin(i * math.pi / 8), cx + r * math.cos(i * math.pi / 8)) for i in range(16)]
        add(Part("court-hoop-ring", "y", RF + 3.03, RF + 3.05, circle(0.235), [circle(0.215)], **hoop))
    add(box("heat-pump-unit", -4.6, -3.5, RF, RF + 0.95, 2.9, 3.4, axis="z", mat="casing", role="detail" if s < 500 else "body", tone=0.75, cls="equipment", region="heat-pump"))


def build(s):
    """🏗️ Every solid of the house at the scale 1:`s`, each scale its own abstraction of the same building; a repeated part is followed by its copies."""
    faults = shell.pipe_faults([(0.0, *p) for p in arch_pts(ARCH_PIECES[s])], PIPE_D)
    faults += [f for corners in court_rails().values() for f in shell.pipe_faults(shell.pipe_line(corners, [RAIL_BEND] * (len(corners) - 2), RAIL_STEP[min(s, 200)]), RAIL_D)]
    assert s == 500 or not faults, faults
    out = []
    add = out.append
    terrain(add)
    slabs(add, s)
    envelope(add, out, s)
    first = len(out)
    interior(add, s)
    for p in out[first:]:
        p.omit.add("elevation")
    court_stair(add, s)
    veranda(add, s)
    court(add, s)
    out = expand(out)
    ids = [p.id for p in out]
    assert len(ids) == len(set(ids)), sorted(i for i in set(ids) if ids.count(i) > 1)
    return out
