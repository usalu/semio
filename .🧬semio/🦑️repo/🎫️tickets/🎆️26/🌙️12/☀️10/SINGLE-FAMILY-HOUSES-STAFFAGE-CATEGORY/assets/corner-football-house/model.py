"""🏗️ The solids of `corner-football-house` at one scale, built from the numbers of `plan.py`: terrain, walls, floors and roof as an EPS core between two concrete skins with the roundels pressed into the outer one, frames and panes, interior walls with door leaves, slabs with the void and the stair wells, both stairs, the roof with the pitch, the cage of turquoise pipes with its net, the swing.
@see plan.py"""
import math

import kernel
from kernel import between, mw, notched, pipe, rect, vp, xw, zw
from plan import *
import stability

kernel.BONES.update({"house": (X_GF_REAR, 4.85, 0.0, 0), "pool-water": (POOL_W[0], POOL_LEVEL, POOL_W[2], 0), "sliding-door": (SLIDE[0], Y_GF, HALF - FRAME_AT, 0), "swing-seat": (SWING[0], Y_SOFFIT, SWING[1], -90)})
LAYERS = (("relief", "skin", 0.0, RELIEF), ("skin", "skin", RELIEF, SKIN), ("eps", "eps", SKIN, CORE), ("inner-skin", "concrete", CORE, WALL))
"""🥪️ The layers of every outer wall from the facade plane inwards: the 30 mm of relief, the 60 mm outer skin, the EPS and the 60 mm inner skin."""

TONE = {"skin": 0.86, "eps": 0.97, "concrete": 0.62}
FRAME = 0.05
TERRAIN_IDS = ["terrain-soil", "terrain-soil-pool", "terrain-street", "terrain-kerb", "terrain-lawn", "terrain-forecourt", "terrain-gravel", "terrain-pad", "terrain-splash", "terrain-terrace"]
THERMAL_MERGED = {50: (), 100: ("terrain-splash",), 200: ("terrain-kerb", "terrain-splash"), 500: ("terrain-kerb", "terrain-splash", "terrain-pad")}
H = dict(interior=True)
TQ = "steel-turquoise"


def outline(name, ta, tb, side=None):
    """🧱️ Outline and lasting holes of one layer of a facade as a function of the depth, every corner solved in its layer: the skin of the two long faces runs through, the skin of the cross faces butts behind it, EPS and inner skins meet in their own planes, and all ends at the slanted planes are mitred."""
    layered = tb - ta < WALL
    behind = 0.0 if ta < SKIN else SKIN
    own = 0.0 if ta < SKIN else ta
    under = Y_SOFFIT if ta < SKIN else Y_UNDER
    top = Y_GF_CEIL if ta >= CORE else Y_UNDER if layered and side is None else Y_SOFFIT
    side = side or HALF - (SKIN if ta < SKIN and layered else WALL if ta >= CORE or not layered else CORE)

    def long_face(t):
        z = (HALF - t) * (-1 if name == "north" else 1)
        return [(behind, under), (X_GF_REAR + own, under), (X_GF_REAR + own, Y_SOIL_TOP), (xg(z) - own / SIN, Y_SOIL_TOP), (xg(z) - own / SIN, under), (xn(z) - behind / SIN, under), (xn(z) - behind / SIN, Y_PARAPET), (behind, Y_PARAPET)], []

    def cross_face(t):
        a, b = (FACES[name].station(z, t, 1) for z in (-side, side))
        return rect(a, b, Y_SOIL_TOP, top), []

    def end_face(t):
        a, b, c, d = (FACES[name].station(z, t, 1) for z in (-side, -ZI, ZI, side))
        ring = rect(a, d, Y_SOFFIT, Y_PARAPET) if name == "tail" else [(a, Y_SOFFIT), (d, Y_SOFFIT), (d, Y_PARAPET), (c, Y_PARAPET), (c, Y_ROOF), (b, Y_ROOF), (b, Y_PARAPET), (a, Y_PARAPET)]
        return ring, [rect(b, c, Y_US, Y_US_CEIL)]

    return long_face if name in BEAM else cross_face if name in ("east", "west") else end_face


def facade(els, fac, name, sc):
    """🥪️ One facade in its layers with every opening lined in concrete between the skins, and the drawn face of it with its roundels."""
    face, ops, region = FACES[name], openings(name), {"tail": "wall-east", "nose": "wall-west"}.get(name, f"wall-{name}")
    holes = [rect(*o[:4]) for o in ops]
    grown = [rect(a - LINING, b + LINING, ya - LINING, yb + LINING) for a, b, ya, yb, *_ in ops]
    ring, gaps = outline(name, 0.0, SKIN)(0.0)
    figures = roundels(name, ring, ops + [(g[0][0], g[1][0], g[0][1], g[2][1]) for g in gaps]) if sc <= 100 else []

    def add(id, ta, tb, mat, shape, cuts, **kw):
        els.append(mw(f"{name}-{id}", face, ta, tb, lambda t: (shape(t)[0], shape(t)[1] + cuts), mat, TONE[mat], fac=True, iw=True, **kw))

    if sc <= 100:
        for id, mat, ta, tb in LAYERS[:2] if name in ("tail", "nose") else LAYERS:
            add(id, ta, tb, mat, outline(name, ta, tb), grown if id == "eps" else holes, figures=figures if id == "relief" else (), th=(region, "build-up") if id == "skin" else None)
        for n, (hole, lining) in enumerate(zip(holes, grown), 1):
            add(f"lining-{n}", SKIN, CORE, "skin", lambda t, lining=lining: (lining, []), [hole])
    elif name not in ("tail", "nose"):
        add("wall", 0.0, WALL, "skin", outline(name, 0.0, WALL), holes, th=(region, "build-up"))
    for n, o in enumerate(ops, 1):
        glaze(els, name, n, o, region, sc)
    fac.append(dict(id=f"{name}-face", face=face, ring=outline(name, 0.0, SKIN, HALF)(0.0)[0], gaps=gaps, ops=ops, figures=figures, region=region))


def glaze(els, name, n, o, region, sc):
    """🪟️ Frame, panes and door leaf of one opening, set back in the middle of the EPS so that the facade shows the cut-out only."""
    a, b, ya, yb, kind, _ = o
    face, f, at = FACES[name], FRAME if sc <= 200 else 0.0, FRAME_AT + (FRAME_T - PANE_T) / 2
    glass = dict(role="glazing", th=("glazing", None), wall=region, fac=True)

    def pane(id, u0, u1, t=at, y1=yb - f, **kw):
        q = [face.at(u0, t), face.at(u1, t), face.at(u1, t + PANE_T), face.at(u0, t + PANE_T)]
        els.append(vp(id, q, ya + f, y1, "glass", 0.25, **{**glass, **kw}))

    if f:
        els.append(mw(f"{name}-frame-{n}", face, FRAME_AT, FRAME_AT + FRAME_T * (2 if kind in ("pair", "panels") else 1), lambda t: (rect(a, b, ya, yb), [rect(a + f, b - f, ya + f, yb - f)]), "frame", 0.35, fac=True))
    if kind in ("win", "fixed", "gdoor"):
        pane(f"{name}-pane-{n}", a + f, b - f)
    elif kind == "pair":
        m = (a + b) / 2
        pane(f"{name}-pane-fixed-{n}", a + f, m + 0.03)
        pane(f"{name}-pane-sliding-{n}", m - 0.03, b - f, at + 0.07)
    elif kind == "panels":
        stops = [a + f, *(a + (b - a) * i / 4 for i in (1, 2, 3)), b - f]
        for i, (u0, u1) in enumerate(zip(stops, stops[1:])):
            if i == 2:
                pane("sliding-door-leaf", u0 - 0.03, u1 + 0.03, at + 0.07, bone="sliding-door")
            else:
                pane(f"dining-panel-{i + 1}", u0, u1)
    else:
        q = [face.at(u, t) for u, t in ((a + f, at), (b - f, at), (b - f, at + 0.06), (a + f, at + 0.06))]
        els.append(vp(f"{name}-door-{n}", q, ya + f, yb - f, "oak", 0.5, th=("glazing", None), fac=True, leaf=True))


def bearing(els, id, box, tip, doors, y0, y1, sc, **kw):
    """🧱️ An inner bearing wall: two 60 mm concrete skins on an EPS core, closed at its ends and lined at every door, or one solid from 1:200."""
    x0, x1, z0, z1 = box
    along = x1 is None or x1 - x0 > z1 - z0
    face = Face((0.0, z0), (1.0, 0.0), (0.0, 1.0)) if along else Face((x0, 0.0), (0.0, 1.0), (1.0, 0.0))
    s0, thick = (x0, z1 - z0) if along else (z0, x1 - x0)
    end = (lambda t: tip(z0 + t)) if tip else (lambda t: x1 if along else z1)
    grow = lambda g, c: (lambda t: (notched(s0 + c, end(t) - c, y0, y1, [(a - g, b + g, top + g) for a, b, top in doors]), []))
    add = lambda part, ta, tb, rings, mat: els.append(mw(f"{id}-{part}", face, ta, tb, rings, mat, 0.75 if mat == "concrete" else 0.97, iw=True, **kw))
    if sc > 100:
        return add("wall", 0.0, thick, grow(0.0, 0.0), "concrete")
    t = shell.INNER
    add("skin-1", 0.0, t, grow(0.0, 0.0), "concrete")
    add("eps", t, thick - t, grow(LINING, t), "eps")
    add("skin-2", thick - t, thick, grow(0.0, 0.0), "concrete")
    add("end-1", t, thick - t, lambda d: (rect(s0, s0 + t, y0, y1), []), "concrete")
    add("end-2", t, thick - t, lambda d: (rect(end(d) - t, end(d), y0, y1), []), "concrete")
    for n, (a, b, top) in enumerate(doors, 1):
        g = LINING
        add(f"lining-{n}", t, thick - t, lambda d: ([(a - g, y0), (a, y0), (a, top), (b, top), (b, y0), (b + g, y0), (b + g, top + g), (a - g, top + g)], []), "concrete")


def flight(id, x0, d, risers, going, y0, y1, z, sc, waist=0.2):
    """🪜️ One straight flight as a stepped solid with a sloped soffit: the foot at x0, rising in direction d; the last riser is the edge of the slab above."""
    r = (y1 - y0) / risers
    x1 = x0 + d * (risers - 1) * going
    top = [p for k in range(risers - 1) for p in ((x0 + d * k * going, y0 + (k + 1) * r), (x0 + d * (k + 1) * going, y0 + (k + 1) * r))] if sc <= 100 else [(x0, y0 + r), (x1, y1)]
    drop = waist * math.hypot(going, r) / going
    return xw(id, [(x0, y0)] + top + [(x1, y1 - r - drop), (x0 + d * drop * going / r, y0)], z[0], z[1], "concrete", 0.7)


def arch(n, a=HALF - 0.2, b=Y_FENCE - PIPE_R - Y_PARAPET):
    """🌈️ The one curve of the seven arches as (z, y): half an ellipse that leaves both parapets plumb; its stations share out turn and length evenly, so that it reads round at the feet and at the crown."""
    fine = [(-a * math.cos(math.pi * i / 2000), Y_PARAPET + b * math.sin(math.pi * i / 2000)) for i in range(2001)]
    along = [0.0]
    for p, q in zip(fine, fine[1:]):
        along.append(along[-1] + math.dist(p, q))
    turn = [math.pi / 2 - math.atan2(b * math.cos(math.pi * i / 2000), a * math.sin(math.pi * i / 2000)) for i in range(2001)]
    share = [0.5 * v / math.pi + 0.5 * d / along[-1] for v, d in zip(turn, along)]
    return [fine[min(range(2001), key=lambda i: abs(share[i] - k / n))] for k in range(n + 1)]


ARCH_SECTIONS, NET = {50: 48, 100: 36, 200: 36, 500: 16}, {50: 24, 100: 12, 200: 8, 500: 8}
"""🕸️ Pieces of an arch and equal fields of the net over it in the model of each scale."""

NET_IN = 0.08
"""🕸️ Distance of the net inside the centre line of the arches."""


GUARD_BEND, HANDRAIL_R = 0.3, 0.021


def spread(line, n):
    """📏️ The n - 1 points that divide an open polyline into equal lengths."""
    steps = [math.dist(p, q) for p, q in zip(line, line[1:])]
    out = []
    for k in range(1, n):
        left, i = sum(steps) * k / n, 0
        while left > steps[i]:
            left, i = left - steps[i], i + 1
        out.append(tuple(a + (b - a) * left / steps[i] for a, b in zip(line[i], line[i + 1])))
    return out


def pipes(sc):
    """🔵️ The centre lines of the turquoise pipes of one scale: (line, radius) of the arch, the guard of the stair head, the handrail and the frame of the gate."""
    rs, s = ROOF_STAIR, STAIR
    x, end, zo, yg = rs["x0"] + 4 * rs["going"] - 0.06, rs["x0"] + stair_run(rs), rs["z"][1] + 0.06, Y_ROOF + 1.0
    r, head, z = (Y_US - Y_GF) / s["risers"], s["x0"] - stair_run(s), s["z"][0] + 0.035
    rail = lambda at: Y_GF + 1.05 + (s["x0"] - at) / s["going"] * r
    lines = {
        "arch": ([(FENCE_X[0], y, z) for z, y in arch(ARCH_SECTIONS[sc])], PIPE_R),
        "guard": (shell.pipe_line([(x, yg, -ZI), (x, yg, zo), (end, yg, zo), (end, Y_ROOF, zo)], [GUARD_BEND] * 2, 0.05), RAIL_R),
        "gate": (shell.pipe_line([(FENCE_X[1], Y_ROOF, GATE[0]), (FENCE_X[1], Y_ROOF + 2.1, GATE[0]), (FENCE_X[1], Y_ROOF + 2.1, GATE[1]), (FENCE_X[1], Y_ROOF, GATE[1])], [GUARD_BEND] * 2, 0.05), RAIL_R),
        "handrail": (shell.pipe_line([(s["x0"] + 0.25, Y_GF, z), (s["x0"] + 0.25, rail(s["x0"] + 0.25), z), (head, rail(head), z), (head - 0.35, rail(head), z), (head - 0.35, Y_US, z)], [0.15] * 3, 0.025), HANDRAIL_R),
    }
    for id, (line, radius) in lines.items():
        assert sc > 200 or not shell.pipe_faults(line, 2 * radius), (sc, id, shell.pipe_faults(line, 2 * radius))
    return lines


def terrain(els, sc):
    """🌱️ The site: one block of soil down to the datum, the two streets with their kerb, and one solid per surface of the garden: lawn, paved forecourt with carport and path, gravel bed with the play pad under the swing, splash strip along the north wall, and the raised terrace with the pool."""
    g = dict(bone="site", role="ground", floor=True)
    kw = KERB_W if sc < 500 else 2 * KERB_W
    kin = lambda z: xk(z) - kw / SIN
    zk = KERB_Z + kw
    T_ = dict(th=("terrain", None))
    pool, xf, xs, zp = rect(*POOL_O), xg(-HALF), xg(HALF), STEP[1]
    els.append(vp("terrain-soil", SITE, Y_DATUM, Y_SOIL_TOP, "soil", 0.58, holes=[pool], faces=["-u", "+u", "-w", "+w", "-v"], **T_, **g))
    els.append(vp("terrain-soil-pool", pool, Y_DATUM, POOL_FLOOR, "soil", 0.58, **g))
    street = [(SITE_X0, SITE_Z0), (xo(SITE_Z0), SITE_Z0), (xo(SITE_Z1), SITE_Z1), (xk(SITE_Z1), SITE_Z1), (xk(KERB_Z), KERB_Z), (SITE_X0, KERB_Z)]
    els.append(vp("terrain-street", street, Y_SOIL_TOP, -STREET_DROP, "asphalt", 0.45, **T_, **g))
    kerb = [(SITE_X0, KERB_Z), (xk(KERB_Z), KERB_Z), (xk(SITE_Z1), SITE_Z1), (kin(SITE_Z1), SITE_Z1), (kin(zk), zk), (SITE_X0, zk)]
    els.append(vp("terrain-kerb", kerb, Y_SOIL_TOP, 0.0, "stone", 0.8, **T_, **g))
    fore = [(xf, -HALF), (kin(-HALF), -HALF), (kin(zp), zp), (xg(zp), zp)]
    bed = [(xg(zp), zp), (BED_X, zp), (BED_X, HALF), (xs, HALF)]
    terrace = [(0.0, -HALF), (X_GF_REAR, -HALF), (X_GF_REAR, HALF), (xs, HALF), (xs, TERRACE_Z), (0.0, TERRACE_Z)]
    lawn = [(SITE_X0, zk), (kin(zk), zk), (kin(-HALF), -HALF), (xf, -HALF), (xf, -HALF - SPLASH), (X_GF_REAR, -HALF - SPLASH), (X_GF_REAR, -HALF), (0.0, -HALF), (0.0, TERRACE_Z), (xs, TERRACE_Z), (xs, HALF), (BED_X, HALF), (BED_X, zp), (kin(zp), zp), (kin(SITE_Z1), SITE_Z1), (SITE_X0, SITE_Z1)]
    els.append(vp("terrain-lawn", lawn, Y_SOIL_TOP, 0.0, "lawn", 0.82, **T_, **g))
    els.append(vp("terrain-forecourt", fore, Y_SOIL_TOP, 0.0, "paving", 0.76, **T_, **g))
    els.append(vp("terrain-gravel", bed, Y_SOIL_TOP, 0.0, "gravel", 0.7, holes=[rect(*PAD)], **T_, **g))
    els.append(vp("terrain-pad", rect(*PAD), Y_SOIL_TOP, 0.0, "epdm", 0.6, **T_, **g))
    els.append(vp("terrain-splash", rect(X_GF_REAR, xf, -HALF - SPLASH, -HALF), Y_SOIL_TOP, 0.0, "gravel", 0.7, **T_, **g))
    els.append(vp("terrain-terrace", terrace, Y_SOIL_TOP, Y_TERRACE, "paving", 0.76, holes=[pool], **T_, **g))
    els.append(vp("entrance-step", [(xg(STEP[0]), STEP[0]), (xg(STEP[0]) + STEP[2], STEP[0]), (xg(zp) + STEP[2], zp), (xg(zp), zp)], 0.0, Y_TERRACE, "stone", 0.85, bone="site"))
    top = Y_TERRACE - (0.05 if sc <= 100 else 0.0)
    els.append(vp("pool-floor", pool, POOL_FLOOR, POOL_DEPTH, "concrete", 0.6, bone="site"))
    els.append(vp("pool-shell", pool, POOL_DEPTH, top, "concrete", 0.6, holes=[rect(*POOL_W)], bone="site"))
    if sc <= 100:
        els.append(vp("pool-coping", pool, top, Y_TERRACE, "stone", 0.9, holes=[rect(*POOL_W)], bone="site"))
        rise = (POOL_LEVEL + 0.1 - POOL_DEPTH) / 4
        for k in range(3):
            els.append(vp(f"pool-step-{k + 1}", rect(POOL_W[0], POOL_W[0] + 0.3 * (3 - k), POOL_W[2], POOL_W[2] + 1.0), POOL_DEPTH + rise * k, POOL_DEPTH + rise * (k + 1), "concrete", 0.65, bone="site"))
        for n, box in enumerate(LOUNGERS, 1):
            els.append(vp(f"lounger-{n}", rect(*box), Y_TERRACE, Y_TERRACE + 0.35, "timber", 0.8, bone="site", furn=True))
    els.append(vp("pool-water", rect(*POOL_W), POOL_DEPTH, POOL_LEVEL, "water", 0.35, bone="pool-water", role="ground", th=("pool-water", None)))


def interior(els, sc):
    """Interior walls of both storeys with their doors cut from the openings of the plan, door leaves and linings at 1:50."""
    fine = sc == 50
    for storey, id, (x0, x1, z0, z1), mat, height, tip in WALLS:
        y0 = LEVEL[storey]
        y1 = y0 + height if height else (Y_GF_CEIL if storey == G else Y_US_CEIL)
        along_x = x1 is None or x1 - x0 > z1 - z0
        doors = []
        for o in OPENINGS:
            if o[0] != storey or o[2] == "passage" and o[1] in ("passage-kitchen-dining", "passage-dining-living", "passage-hall-corridor", "passage-corridor-gallery"):
                continue
            axis, c, a, b = o[5], o[6], o[7], o[8]
            if axis == ("x" if along_x else "z") and (z0 if along_x else x0) - 1e-6 <= c <= (z1 if along_x else x1) + 1e-6 and (x0 if along_x else z0) - 1e-6 <= a and b <= (x1 or X_GLASS if along_x else z1) + 1e-6:
                doors.append((o, a, b, y0 + o[9]))
        nd = [(a, b, top) for _, a, b, top in doors]
        if mat == "shell":
            bearing(els, id, (x0, x1, z0, z1), {"gi": gi, "xr": xr}.get(tip), nd, y0, y1, sc, interior=id != "us-spine")
        elif along_x:
            els.append(xw(id, notched(x0, x1, y0, y1, nd), z0, z1, mat, 0.85, interior=True, iw=True))
        else:
            els.append(zw(id, notched(z0, z1, y0, y1, nd), x0, x1, mat, 0.85, interior=True, iw=True))
        if not fine:
            continue
        c = (z0 + z1) / 2 if along_x else (x0 + x1) / 2
        t0, t1 = (z0, z1) if along_x else (x0, x1)
        for o, a, b, top in doors:
            if o[2] == "passage":
                continue
            lining = [(a, y0), (a, top), (b, top), (b, y0), (b - 0.03, y0), (b - 0.03, top - 0.03), (a + 0.03, top - 0.03), (a + 0.03, y0)]
            els.append((xw if along_x else zw)(f"{o[1]}-frame", lining, t0 - 0.01, t1 + 0.01, "door", 0.9, **H))
            leaf = rect(a + 0.03, b - 0.03, c - 0.02, c + 0.02) if along_x else rect(c - 0.02, c + 0.02, a + 0.03, b - 0.03)
            els.append(vp(f"{o[1]}-leaf", leaf, y0, top - 0.03, "door", 0.9, leaf=True, **H))


FURNITURE = {"bed": (0.45, "oak"), "table": (0.75, "oak"), "desk": (0.75, "oak"), "chair": (0.45, "oak"), "sofa": (0.45, "oak"), "armchair": (0.45, "oak"), "bench": (0.45, "oak"), "wardrobe": (2.2, "oak"), "shelf": (2.0, "oak"), "kitchen-run": (0.9, "oak"), "island": (0.9, "oak"), "toilet": (0.42, "ceramic"), "basin": (0.85, "ceramic"), "bath": (0.58, "ceramic"), "shower": (0.05, "ceramic"), "washer": (0.85, "unit"), "tank": (1.8, "steel")}


def furniture(els, sc):
    """🛋️ Furniture and fittings of the layout as plain blocks at their real heights, and the three service shafts as storey-high boxes."""
    for storey, id, kind, r, (x0, x1, z0, z1) in FIXTURES:
        y0 = LEVEL[storey]
        if id.startswith("shaft-"):
            els.append(vp(id, rect(x0, x1, z0, z1), y0, Y_GF_CEIL if storey == G else Y_US_CEIL, "partition", 0.85, interior=True, iw=True))
        elif kind in FURNITURE or id == "living-table":
            h, mat = FURNITURE.get(kind, (0.4, "oak"))
            els.append(vp(id, rect(x0, x1, z0, z1), y0, y0 + LOW.get(id, h), mat, 0.8, furn=True, interior=room(r)[2] not in ("terrace", "loggia")))


def glass_fronts(els, fac, sc):
    """Storey-high glass fronts of the upper storey: the three children's rooms to the east loggia, study and gallery to the terrace, the master bedroom behind the nose."""
    mid = sc <= 100
    y0, y1 = Y_US, Y_US_CEIL
    for storey, id, a_room, b_room, axis, c, za, zb, zm, sliding_low in GLAZING:
        if axis == "skew":
            P = lambda z, t: (xa(z) - t / SIN, z)
            nout, region = (SIN, K * SIN), "wall-west"
        else:
            east = c == X_EAST_GLASS
            P = (lambda z, t: (c + t, z)) if east else (lambda z, t: (c + PART - t, z))
            nout, region = ((-1, 0), "wall-east") if east else ((1, 0), "wall-west")
        for nm, a, b, t in (("low", za, zm, 0.0), ("high", zm, zb, 0.0)):
            moving = (nm == "low") == sliding_low
            t = 0.07 if moving and mid else 0.01
            a, b = (a - (0.03 if nm == "high" else 0), b + (0.03 if nm == "low" else 0)) if moving and mid else (a, b)
            els.append(vp(f"{id}-pane-{'sliding' if moving else 'fixed'}", [P(a, t), P(b, t), P(b, t + PANE_T), P(a, t + PANE_T)], y0 + (FRAME if mid else 0), y1 - (FRAME if mid else 0), "glass", 0.25, role="glazing", th=("glazing", None), wall=region, fac=True))
        if mid:
            for nm, ya, yb in (("sill", y0, y0 + FRAME), ("head", y1 - FRAME, y1)):
                els.append(vp(f"{id}-frame-{nm}", [P(za, 0.0), P(zb, 0.0), P(zb, 0.15), P(za, 0.15)], ya, yb, "aluminium", 0.35, fac=True))
        fac.append(glass_face(id, P(za, 0.0), P(zb, 0.0), nout, [(math.dist(P(za, 0.0), P(a, 0.0)), math.dist(P(za, 0.0), P(b, 0.0)), y0, y1, "win") for a, b in ((za, zm), (zm, zb))]))
    c, za, zd0, zd1, zb, F = X_TERRACE, PLAY_Z + PART, -1.5, -0.6, -SPINE, FRAME
    G_ = dict(role="glazing", th=("glazing", None), wall="wall-west", fac=True)
    pane = lambda a, b: [(c + PART - 0.01 - PANE_T, a), (c + PART - 0.01, a), (c + PART - 0.01, b), (c + PART - 0.01 - PANE_T, b)]
    if mid:
        frame = [(za, y0), (zd0, y0), (zd0, y0 + D), (zd1, y0 + D), (zd1, y0), (zb, y0), (zb, y1), (za, y1)]
        els.append(zw("door-terrace-frame", frame, c, c + PART, "frame", 0.35, holes=[rect(zd0, zd1, y0 + D + F, y1 - F), rect(zd1 + F, zb - F, y0 + F, y1 - F)], fac=True))
        els.append(vp("door-terrace-fanlight", pane(zd0, zd1), y0 + D + F, y1 - F, "glass", 0.25, **G_))
        els.append(vp("door-terrace-sidelight", pane(zd1 + F, zb - F), y0 + F, y1 - F, "glass", 0.25, **G_))
        els.append(vp("door-terrace-leaf", pane(zd0, zd1), y0, y0 + D, "glass", 0.25, leaf=True, **G_))
    else:
        els.append(vp("door-terrace-pane", pane(za, zb), y0, y1, "glass", 0.25, **G_))
    ops = [(0.0, zd0 - za, y0, y1, "bar"), (zd0 - za, zd1 - za, y0 + D, y0 + D + F, "bar"), (zd0 - za, zd1 - za, y0, y0 + D, "win"), (zd0 - za, zd1 - za, y0 + D + F, y1, "win"), (zd1 - za, zb - za, y0, y1, "win")] if mid else [(0.0, zb - za, y0, y1, "win")]
    fac.append(glass_face("door-terrace", (c + PART, za), (c + PART, zb), (1, 0), ops))
    els.append(vp("us-terrace-post", rect(X_TERRACE, X_TERRACE + PART, PLAY_Z, PLAY_Z + PART), y0, y1, "frame", 0.35, fac=True))
    fac.append(glass_face("us-terrace-post", (X_TERRACE + PART, PLAY_Z), (X_TERRACE + PART, PLAY_Z + PART), (1, 0), [(0.0, PART, y0, y1, "bar")]))


def glass_face(id, p, q, out, ops):
    """🪟️ The drawn face of a glass front from p to q, seen from the side `out` points to."""
    face = between(p, q)
    return dict(id=id, face=Face(face.o, face.d, (-out[0], -out[1])), ring=rect(0.0, math.dist(p, q), Y_US, Y_US_CEIL), gaps=[], ops=ops, figures=[], region="glazing", glass=True)


def band(nx0, nx1, z0, z1, cut=None):
    """⬛️ A field of a slab between two lines x(z), with one notch (x0, x1, z0, z1) cut into its northern or southern edge."""
    south = [(nx0(z1), z1), (nx1(z1), z1)][::-1]
    north = [(nx0(z0), z0), (nx1(z0), z0)]
    if cut:
        x0, x1, c0, c1 = cut
        if abs(c0 - z0) < 1e-9:
            north[1:1] = [(x0, z0), (x0, c1), (x1, c1), (x1, z0)]
        else:
            south[1:1] = [(x1, z1), (x1, c0), (x0, c0), (x0, z1)]
    return north + south


def roof_ties(els, well):
    """🪜️ The lattice girders between the two skins of the roof with the pitch, one zigzag of glass-fibre diagonals each: across the house from the bridge walls to the spine wall, over the dining hall along it from cross wall to cross wall; equal neighbours are one repeated solid. One girder lies in the plane of section B."""
    plate = next(p for p in stability.PLATES if p.house == "corner-football-house")
    every, d = stability.girder(plate.load * plate.span / 2, plate.arm)
    low, high = ROOF["core"]
    e = shell.INNER
    x0, x1, z1 = well[0] - e, well[1] + e, well[3] + e
    first = SEC_B - d / 2 - math.floor((SEC_B - WALL - 0.1) / every) * every
    runs = []
    for k in range(math.ceil((max(xn(-ZI), xn(ZI)) - first) / every)):
        x = first + k * every
        reach = lambda z: xn(z) - WALL / SIN - 0.05
        ends = [z for z in (-ZI + n * 0.05 for n in range(math.floor(2 * ZI / 0.05) + 1)) if x + d < reach(z)]
        if not ends:
            continue
        north = (max(-ZI, min(ends)), min(-SPINE, max(ends)))
        if x0 - d < x < x1 and north[0] < z1:
            north = (z1, north[1])
        south = (max(SPINE, min(ends)), min(ZI, max(ends)))
        fields = [("north", *north)] + ([] if VOID[0][0] - d < x < VOID[1][0] else [("south", *south)])
        for side, a, b in fields:
            if b - a < 0.4:
                continue
            last = next((r for r in runs if r[0] == side and abs(r[1] - a) + abs(r[2] - b) < 1e-6 and abs(r[3] + r[4] * every - x) < 1e-6), None)
            if last:
                last[4] += 1
            else:
                runs.append([side, a, b, x, 1])
    for n, (side, a, b, x, count) in enumerate(runs, 1):
        els.append(zw(f"tie-{side}-{n}", stability.lattice(a, b, low, high, d), x, x + d, "glass-fibre", 0.35, floor=True, rep=(count, (every, 0, 0)) if count > 1 else None, **H))
    count = math.floor((ZI - SPINE - 0.1) / every)
    els.append(xw("tie-hall", stability.lattice(VOID[0][0], VOID[1][0], low, high, d), SPINE + 0.1, SPINE + 0.1 + d, "glass-fibre", 0.35, floor=True, rep=(count, (0, 0, every)), **H))


def slabs(els, sc, well, stair_head):
    """🍞️ Every floor and the roof as shells: lower skin, EPS, upper skin and finish; one solid rib over the spine wall, 60 mm edges round void and stair wells, a deeper core in both overhangs and the pigmented lower skin as their soffit."""
    F = dict(floor=True)
    at = lambda x: (lambda z: x)
    back = lambda x, t: (lambda z: x(z) - t / SIN)
    nose, tail, lower_e, lower_w = back(xn, SKIN), at(SKIN), at(X_GF_REAR + CORE), back(xg, CORE)
    void = (VOID[0][0], VOID[1][0], SPINE, ZI)
    wells = (min(p[0] for p in well), max(p[0] for p in well), min(p[1] for p in well), -SPINE)
    heated = [(X_EAST_GLASS, -ZI), (X_TERRACE + PART, -ZI), (X_TERRACE + PART, SPINE), (xa(SPINE), SPINE), (xa(ZI), ZI), (X_EAST_GLASS, ZI)]
    if sc > 100:
        open_ = sc < 500
        ring = band(at(0.0), xn, -ZI, ZI, void if open_ else None)
        els.append(vp("us-slab", ring, Y_GF_CEIL, Y_US, "skin", 0.8, holes=[well] if open_ else [], **F))
        for nm, poly in (("east", rect(0.0, GX, -ZI, ZI)), ("west", band(gi, xn, -ZI, ZI))):
            els.append(vp(f"soffit-{nm}", poly, Y_SOFFIT, Y_GF_CEIL, "skin", 0.8, th=("soffit", "build-up"), **F))
        els.append(vp("roof-turf", band(at(WALL), back(xn, WALL), -ZI, ZI, stair_head if open_ else None), Y_US_CEIL, Y_ROOF, "roof-turf", 0.5, th=("roof", "build-up"), **F))
        els.append(vp("gf-slab", kernel.offset(GF, WALL), Y_SOIL_TOP, Y_GF, "concrete", 0.6, **F, **H))
        return
    add = lambda id, poly, level, mat, holes=(), **kw: els.append(vp(id, poly, *level, mat, {"concrete": 0.6, "eps": 0.95, "skin": 0.8, "screed": 0.85, "timber": 0.7, "roof-turf": 0.5}[mat], holes=holes, **F, **kw))
    e = shell.INNER
    a, b, c, d = wells[0] - e, wells[1] + e, wells[2] - e, -SPINE
    add("us-slab-core-north", [(tail(-ZI), -ZI), (nose(-ZI), -ZI), (nose(d), d), (b, d), (b, c), (a, c), (a, d), (tail(d), d)], FLOOR["core"], "eps", **H)
    add("us-slab-core-east", band(tail, at(void[0] - e), SPINE, ZI), FLOOR["core"], "eps", **H)
    add("us-slab-core-west", band(at(void[1] + e), nose, SPINE, ZI), FLOOR["core"], "eps", **H)
    add("us-slab-rib", band(tail, nose, -SPINE, SPINE), FLOOR["core"], "concrete", **H)
    add("us-slab-under", band(lower_e, lower_w, -ZI, ZI, void), FLOOR["under"], "concrete", [well], **H)
    add("us-slab-over", band(tail, nose, -ZI, ZI, void), FLOOR["over"], "concrete", [well], **H)
    x0, x1, z0, z1 = wells
    add("well-edge", [(x0 - e, z1), (x0 - e, z0 - e), (x1 + e, z0 - e), (x1 + e, z1), (x1, z1), (x1, z0), (x0, z0), (x0, z1)], FLOOR["core"], "concrete", **H)
    for nm, x in (("east", void[0] - e), ("west", void[1])):
        add(f"void-edge-{nm}", rect(x, x + e, SPINE, ZI), FLOOR["core"], "concrete", **H)
    for nm, x0, x1, outer0, outer1 in (("east", tail, lower_e, tail, at(X_GF_REAR)), ("west", lower_w, nose, xg, nose)):
        z = HALF - SKIN
        add(f"soffit-{nm}", band(outer0, outer1, -z, z), (Y_SOFFIT, Y_UNDER), "skin", th=("soffit", "build-up"))
        add(f"soffit-{nm}-eps", band(x0, x1, -ZI, ZI), (Y_UNDER, FLOOR["core"][0]), "eps", **H)
    top = FLOOR["finish"]
    add("us-floor", [heated[0], *heated[1:5], (VOID[1][0], ZI), VOID[1], VOID[0], (VOID[0][0], ZI), heated[5]], top, "screed", [well], **H)
    for nm, poly in (("loggia-east", band(tail, at(X_EAST_GLASS), -ZI, ZI)), ("terrace", band(at(X_TERRACE + PART), nose, -ZI, SPINE)), ("loggia-master", band(xa, nose, SPINE, ZI))):
        add(f"{nm}-deck", poly, top, "timber")
    inner, edge = at(WALL), back(xn, WALL)
    x0, x1, z0, z1 = stair_head
    add("roof-core-north", band(inner, edge, -ZI, -SPINE, (x0 - e, x1 + e, z0, z1 + e)), ROOF["core"], "eps", **H)
    add("roof-core-south", band(inner, edge, SPINE, ZI), ROOF["core"], "eps", **H)
    add("roof-core-rib", band(inner, edge, -SPINE, SPINE), ROOF["core"], "concrete", **H)
    add("roof-under", band(tail, nose, -ZI, ZI, stair_head), ROOF["under"], "concrete", **H)
    add("roof-over", band(inner, edge, -ZI, ZI, stair_head), ROOF["over"], "concrete", **H)
    add("roof-turf", band(inner, edge, -ZI, ZI, stair_head), ROOF["finish"], "roof-turf", th=("roof", "build-up"))
    add("roof-well-edge", [(x0 - e, z0), (x0, z0), (x0, z1), (x1, z1), (x1, z0), (x1 + e, z0), (x1 + e, z1 + e), (x0 - e, z1 + e)], ROOF["core"], "concrete", **H)
    if sc == 50:
        roof_ties(els, stair_head)
    low = ROOF["core"][0]
    for nm, line, sign, high in (("tail", at(0.0), 1, Y_PARAPET), ("nose", xn, -1 / SIN, Y_ROOF)):
        for id, mat, ta, tb in LAYERS[2:]:
            near, far = sorted((ta * sign, tb * sign))
            els.append(vp(f"{nm}-parapet-{id}", band(lambda z: line(z) + near, lambda z: line(z) + far, -ZI, ZI), low, high, mat, TONE[mat]))
    add("gf-slab-core-north", band(at(GX), gi, -ZI, -SPINE), BASE["core"], "eps", **H)
    add("gf-slab-core-south", band(at(GX), gi, SPINE, ZI), BASE["core"], "eps", **H)
    add("gf-slab-core-rib", band(at(GX), gi, -SPINE, SPINE), BASE["core"], "concrete", **H)
    for part, mat in (("under", "concrete"), ("over", "concrete"), ("finish", "screed")):
        add(f"gf-slab-{part}", band(at(GX), gi, -ZI, ZI), BASE[part], mat, **H)


def build(sc):
    """Every solid of the house and its site at one scale, with the facades of the outer walls."""
    els, fac = [], []
    fine, mid = sc == 50, sc <= 100
    terrain(els, sc)
    for name in FACES:
        facade(els, fac, name, sc)
    els.append(vp("foundation", GF, Y_FOUND, Y_SOIL_TOP, "concrete", 0.55, holes=[kernel.offset(GF, 0.7 if sc < 500 else 1.0)], floor=True, **H))
    fi = 0.7 if sc < 500 else 1.0
    zf, hw, kw = HALF - fi, FOOTING / 2, dict(floor=True, **H)
    xw_ = lambda z: xg(z) - 0.35
    els.append(vp("footing-east-outer", rect(X_GF_REAR + 0.35 - hw, X_GF_REAR, -HALF, HALF), Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **kw))
    els.append(vp("footing-east-inner", rect(X_GF_REAR + fi, X_GF_REAR + 0.35 + hw, -zf, zf), Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **kw))
    els.append(vp("footing-west-outer", [(xg(-HALF), -HALF), (xw_(-HALF) + hw, -HALF), (xw_(HALF) + hw, HALF), (xg(HALF), HALF)], Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **kw))
    els.append(vp("footing-west-inner", [(xw_(-zf) - hw, -zf), (xg(-zf) - fi / SIN, -zf), (xg(zf) - fi / SIN, zf), (xw_(zf) - hw, zf)], Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **kw))
    x0 = X_GF_REAR + 0.35 + hw
    els.append(vp("footing-spine", [(x0, -0.35), (xw_(-0.35) - hw, -0.35), (xw_(0.35) - hw, 0.35), (x0, 0.35)], Y_FOUND, Y_SOIL_TOP, "concrete", 0.55, **kw))
    s, lines = STAIR, pipes(sc)
    run = stair_run(s)
    well = rect(s["x0"] - run, s["well"], s["z"][0] - 0.1, s["z"][1])
    rs = ROOF_STAIR
    rwell_x0 = rs["x0"] + 4 * rs["going"]
    rhead = rs["x0"] + stair_run(rs)
    if sc < 500:
        interior(els, sc)
        els.append(flight("stair", s["x0"], -1, s["risers"], s["going"], Y_GF, Y_US, s["z"], sc))
        els[-1].update(interior=True, stair=True)
        els.append(flight("pitch-stair", rs["x0"], 1, rs["risers"], rs["going"], Y_US, Y_ROOF, rs["z"], sc))
        els[-1].update(stair=True)
    for id, (x0, x1, z0, z1) in (("heat-pump", (11.3, 12.0, -7.15, -6.55)), ("pool-pump", (12.8, 13.4, -5.6, -5.2))):
        els.append(vp(id, rect(x0, x1, z0, z1), Y_GF, Y_GF + (1.8 if id == "heat-pump" else 0.4), "unit", 0.5, th=(id, None), **H))
    if mid:
        furniture(els, sc)
    slabs(els, sc, well, (rwell_x0, rhead, -ZI, rs["z"][1]))
    if mid:
        (x0, x1, z0, z1), w, mx, L = PITCH, 0.08, (PITCH[0] + PITCH[1]) / 2, dict(role="texture", texture=True)
        box = lambda a, b: [(a, -3.0), (b, -3.0), (b, 3.0), (a, 3.0), (a, 3.0 - w), (b - math.copysign(w, b - a), 3.0 - w), (b - math.copysign(w, b - a), -3.0 + w), (a, -3.0 + w)]
        els.append(vp("pitch-line-outline", rect(x0, x1, z0, z1), Y_ROOF, Y_ROOF + 0.005, "line-paint", 0.97, holes=[rect(x0 + w, x1 - w, z0 + w, z1 - w)], **L))
        els.append(vp("pitch-line-halfway", rect(mx - w / 2, mx + w / 2, z0 + w, z1 - w), Y_ROOF, Y_ROOF + 0.005, "line-paint", 0.97, **L))
        els.append(vp("pitch-line-box-east", box(x0 + w, x0 + 3.0), Y_ROOF, Y_ROOF + 0.005, "line-paint", 0.97, **L))
        els.append(vp("pitch-line-box-west", box(x1 - w, x1 - 3.0), Y_ROOF, Y_ROOF + 0.005, "line-paint", 0.97, **L))
    if sc == 500:
        els.append(vp("us-spine-fin", [(X_TERRACE, -SPINE), (xr(-SPINE), -SPINE), (xr(SPINE), SPINE), (X_TERRACE, SPINE)], Y_US, Y_US_CEIL, "concrete", 0.75))
    glass_fronts(els, fac, sc)
    if not mid:
        els.append(vp("tail-parapet", rect(0.0, WALL, -ZI, ZI), Y_US_CEIL, Y_PARAPET, "skin", 0.86, th=("wall-east", "build-up")))
        els.append(vp("nose-parapet", [(xn(-ZI) - SK, -ZI), (xn(-ZI), -ZI), (xn(ZI), ZI), (xn(ZI) - SK, ZI)], Y_US_CEIL, Y_ROOF, "skin", 0.86, th=("wall-west", "build-up")))
    G_ = dict(role="glazing")
    q = [(xn(-ZI) - 0.07 / SIN, -ZI), (xn(ZI) - 0.07 / SIN, ZI), (xn(ZI) - 0.09 / SIN, ZI), (xn(-ZI) - 0.09 / SIN, -ZI)]
    els.append(vp("roof-railing-glass", q, Y_ROOF + (COPING_T if mid else 0.0), Y_NOSE_RAIL, "safety-glass", 0.4, **G_))
    if mid:
        els.append(vp("us-coping-nose", [(XN_N, -ZI), (XN_S, ZI), (XN_S - SK, ZI), (XN_N - SK, -ZI)], Y_ROOF, Y_ROOF + COPING_T, "aluminium", 0.9))
    for nm, za, zb in (("terrace", -ZI, -SPINE), ("loggia", SPINE, ZI)):
        q = [(xn(za) - 0.07 / SIN, za), (xn(zb) - 0.07 / SIN, zb), (xn(zb) - 0.09 / SIN, zb), (xn(za) - 0.09 / SIN, za)]
        els.append(vp(f"{nm}-railing-glass", q, Y_US, Y_US + 1.1, "safety-glass", 0.4, **G_))
    els.append(vp("loggia-east-railing-glass", rect(0.07, 0.09, -ZI, ZI), Y_US, Y_US + 1.1, "safety-glass", 0.4, **G_))
    if mid:
        coping = lambda z0, z1: [(-0.01, z0), (xn(z0), z0), (xn(z1), z1), (-0.01, z1)]
        els.append(vp("us-coping-north", coping(-HALF - 0.01, -ZI + 0.01), Y_PARAPET, Y_PARAPET + COPING_T, "aluminium", 0.9))
        els.append(vp("us-coping-south", coping(ZI - 0.01, HALF + 0.01), Y_PARAPET, Y_PARAPET + COPING_T, "aluminium", 0.9))
        els.append(vp("us-coping-east", rect(-0.01, WALL + 0.01, -ZI + 0.01, ZI - 0.01), Y_PARAPET, Y_PARAPET + COPING_T, "aluminium", 0.9))
    if sc < 500:
        zo = rs["z"][1]
        els.append(vp("pitch-stair-glass", rect(rs["x0"], rhead, zo, zo + 0.02), Y_US, Y_US_CEIL, "safety-glass", 0.4, **G_))
        yg = Y_ROOF + 1.0
        els.append(pipe("stair-guard", lines["guard"][0], RAIL_R, TQ))
        els.append(vp("stair-guard-glass-east", rect(rwell_x0 - 0.07, rwell_x0 - 0.05, -ZI, zo - 0.2), Y_ROOF, yg - 0.03, "safety-glass", 0.4, **G_))
        els.append(vp("stair-guard-glass-south", rect(rwell_x0 + 0.2, rhead - 0.3, zo + 0.05, zo + 0.07), Y_ROOF, yg - 0.03, "safety-glass", 0.4, **G_))
        if fine:
            els.append(vp("stair-guard-base", rect(rhead - 0.08, rhead + 0.08, zo - 0.02, zo + 0.14), Y_ROOF, Y_ROOF + 0.012, "steel", 0.4))
            els.append(vp("stair-guard-wall-plate", rect(rwell_x0 - 0.14, rwell_x0 + 0.02, -ZI, -ZI + 0.012), yg - 0.08, yg + 0.08, "steel", 0.4))
        if mid:
            els.append(pipe("stair-handrail", lines["handrail"][0], HANDRAIL_R, TQ, **H))
    prof = arch(ARCH_SECTIONS[sc])
    step = (FENCE_X[1] - FENCE_X[0]) / (RIBS - 1)
    els.append(pipe("fence-rib", lines["arch"][0], PIPE_R, TQ, rep=(RIBS, (step, 0, 0))))
    if fine:
        for nm, z in (("north", prof[-1][0]), ("south", prof[0][0])):
            els.append(vp(f"fence-foot-{nm}", rect(FENCE_X[0] - 0.1, FENCE_X[0] + 0.1, z - 0.1, z + 0.1), Y_PARAPET + COPING_T, Y_PARAPET + COPING_T + 0.012, "steel", 0.4, rep=(RIBS, (step, 0, 0))))
            for i, (dx, dz) in enumerate(((-0.075, -0.075), (0.075, -0.075), (0.075, 0.075), (-0.075, 0.075)), 1):
                els.append(vp(f"fence-bolt-{nm}-{i}", rect(FENCE_X[0] + dx - 0.012, FENCE_X[0] + dx + 0.012, z + dz - 0.012, z + dz + 0.012), Y_PARAPET + COPING_T + 0.012, Y_PARAPET + COPING_T + 0.03, "steel", 0.3, rep=(RIBS, (step, 0, 0)), tiny=True))
    for nm, (z, y) in zip(("purlin-north", "ridge", "purlin-south"), spread(prof, 4)):
        els.append(pipe(f"fence-{nm}", [(FENCE_X[0], y, z), (FENCE_X[1], y, z)], PIPE_R, TQ))
    N = dict(role="texture", texture=True, slender=True)
    cr = {50: 0.006, 100: 0.008, 200: 0.012, 500: 0.03}[sc]
    inner = arch(ARCH_SECTIONS[sc], HALF - 0.2 - NET_IN, Y_FENCE - PIPE_R - Y_PARAPET - NET_IN)
    cords = spread(inner, NET[sc])
    for k, (z, y) in enumerate(cords, 1):
        if k % (NET[sc] // 4):
            els.append(pipe(f"net-cord-{k}", [(FENCE_X[0], y, z), (FENCE_X[1], y, z)], cr, "net", 0.8, **N))
    hoops = {50: 4, 100: 2, 200: 1, 500: 1}[sc]
    first, count, pitch = (step / 2, RIBS - 1, step) if hoops == 1 else (step / hoops, (RIBS - 1) * hoops - 1, step / hoops)
    els.append(pipe("net-hoop", [(FENCE_X[0] + first, y, z) for z, y in inner], cr, "net", 0.8, rep=(count, (pitch, 0, 0)), **N))
    gate, gy, top = GATE, Y_ROOF + 2.1, Y_PARAPET + (COPING_T if mid else 0.0)
    for end, x in (("east", FENCE_X[0]), ("west", FENCE_X[1])):
        door = end == "west" and sc <= 200
        for k, (z, y) in enumerate(cords, 1):
            low = gy if door and gate[0] < z < gate[1] else top if end == "east" or abs(z) > ZI else Y_ROOF
            if y - low > 42 * cr:
                els.append(pipe(f"net-{end}-strand-{k}", [(x, low, z), (x, y, z)], cr, "net", 0.8, **N))
        for i, yy in enumerate((gy, Y_PARAPET + 1.6)):
            zz = (HALF - 0.2 - NET_IN) * math.sqrt(1 - ((yy - Y_PARAPET) / (Y_FENCE - PIPE_R - Y_PARAPET - NET_IN)) ** 2)
            els.append(pipe(f"net-{end}-band-{i + 1}", [(x, yy, -zz), (x, yy, zz)], cr, "net", 0.8, **N))
    if sc <= 200:
        els.append(pipe("cage-gate-frame", lines["gate"][0], RAIL_R, TQ))
        for i in range(1, 6 if mid else 1):
            z = gate[0] + (gate[1] - gate[0]) * i / 6
            els.append(pipe(f"cage-gate-strand-{i}", [(FENCE_X[1], Y_ROOF + 0.05, z), (FENCE_X[1], gy if 1 < i < 5 else gy - 0.05, z)], cr, "net", 0.8, **N))
        for i, yy in enumerate((0.05, 0.75, 1.4) if mid else (), 1):
            els.append(pipe(f"cage-gate-cord-{i}", [(FENCE_X[1], Y_ROOF + yy, gate[0]), (FENCE_X[1], Y_ROOF + yy, gate[1])], cr, "net", 0.8, **N))
        if fine:
            for nm, z in (("north", gate[0]), ("south", gate[1])):
                els.append(vp(f"cage-gate-foot-{nm}", rect(FENCE_X[1] - 0.08, FENCE_X[1] + 0.08, z - 0.08, z + 0.08), Y_ROOF, Y_ROOF + 0.012, "steel", 0.4))
    if sc <= 200:
        Wm = "steel-white"
        for nm, gx, dx in (("east", PITCH[0], -0.8), ("west", PITCH[1], 0.8)):
            gy = Y_ROOF + 2.0
            els.append(pipe(f"goal-{nm}-post-north", [(gx, Y_ROOF, -1.5), (gx, gy, -1.5)], 0.04, Wm, 0.95))
            els.append(pipe(f"goal-{nm}-post-south", [(gx, Y_ROOF, 1.5), (gx, gy, 1.5)], 0.04, Wm, 0.95))
            els.append(pipe(f"goal-{nm}-crossbar", [(gx, gy - 0.04, -1.54), (gx, gy - 0.04, 1.54)], 0.04, Wm, 0.95))
            if mid:
                for sd, z in (("north", -1.5), ("south", 1.5)):
                    els.append(pipe(f"goal-{nm}-stay-{sd}", [(gx, gy - 0.04, z), (gx + dx, Y_ROOF + 0.04, z)], 0.03, Wm, 0.95))
                    els.append(pipe(f"goal-{nm}-base-{sd}", [(gx, Y_ROOF + 0.04, z), (gx + dx, Y_ROOF + 0.04, z)], 0.03, Wm, 0.95))
                els.append(pipe(f"goal-{nm}-base-back", [(gx + dx, Y_ROOF + 0.04, -1.53), (gx + dx, Y_ROOF + 0.04, 1.53)], 0.03, Wm, 0.95))
    sx, sz = SWING
    for sd, dz in (("north", -0.22), ("south", 0.22)):
        if sc <= 200:
            els.append(vp(f"swing-hanger-{sd}", rect(sx - 0.03, sx + 0.03, sz + dz - 0.03, sz + dz + 0.03), Y_SOFFIT - 0.04, Y_GF_CEIL, "steel", 0.4))
        els.append(pipe(f"swing-rope-{sd}", [(sx, Y_SOFFIT - (0.03 if sc <= 200 else 0.0), sz + dz), (sx, Y_SOFFIT - SWING_ROPE, sz + dz)], 0.008, "rope", 0.5, bone="swing-seat", slender=True, **(dict(role="texture", texture=True) if sc == 500 else {})))
    st = 0.03 if sc <= 200 else 0.08
    els.append(vp("swing-seat", rect(sx - 0.1, sx + 0.1, sz - 0.27, sz + 0.27), Y_SOFFIT - SWING_ROPE - st, Y_SOFFIT - SWING_ROPE, "timber", 0.6, bone="swing-seat"))
    lw, lh = (0.08, 0.04) if sc <= 200 else (0.3, 0.2)
    els.append(vp("light-channel", rect(xg(-0.8) + 0.4, xn(-0.8) - 0.6, -0.8 - lw / 2, -0.8 + lw / 2), Y_SOFFIT - lh, Y_SOFFIT, "aluminium", 0.9, th=("lighting", None)))
    return els, fac
