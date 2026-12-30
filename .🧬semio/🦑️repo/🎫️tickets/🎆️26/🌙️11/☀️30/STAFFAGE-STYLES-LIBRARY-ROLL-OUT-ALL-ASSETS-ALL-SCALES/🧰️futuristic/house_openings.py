"""🪟️ Real openings of the futuristic houses: the plates of `house_studio.py` are typed with every pane on the face of its wall; this pass cuts the wall.

Per scale and for the 3D body only, before the file is written:
1. panes and doors on one wall that touch, or that share a frame plate, are one opening; it is a hole in the skin plate, and the frame plate becomes a ring that lines the reveal,
2. where the wall is no plate but the face of a closed block, that face becomes a plate of its own and the block starts behind it,
3. the closed core behind the hole is hollowed as one room as high as the storey, back to the lit heart (plates named `heart…`, typed per storey in the script of the house), so the opening ends on light,
4. pane, leaf and what is mounted on them move `INSET` behind the wall face in the order they had; a pane reaches a little under the edge of the wall, so no slit stays open.
A pane that closes the open end of a loggia has no wall round it: it moves back the same way at 1:50 and 1:100, and the core behind it is hollowed over its whole width.
The drawings keep their figures; a pane or frame that now stands inside the wall is no longer drawn edge-on, and behind a leaf without a frame plate a dark figure (`room-…`) shows the room when it opens.
House attributes: `flush` (names that are set back although the test finds no wall round them), `ends` (panes that close an open end though the test finds a wall round them), `loose` (names left as they are), `free` (solids never cut), `room` (depth of a room without a heart), `dark` (heart: scales at which it only gives the size of the room, which then ends on the dark core).
"""
import math, re
from shapely.geometry import Point, Polygon, MultiPolygon, box as rect
from shapely.affinity import translate
from shapely.ops import unary_union

INSET = {50: .09, 100: .09, 200: .06, 500: .06}
FACE = {50: .2, 100: .2, 200: .25, 500: .25}
LAP = .03
GLASS = ("glass", "triple-glazing")
E, F = ((1, 0), (0, 1)), ((0, 1), (1, 0))


def is_pane(name, material):
    return material in GLASS and not re.search("rail|guard|gate|rooflight|stair-house|light$|fan", name)


def is_leaf(name, material):
    return bool(re.search("door|^gate$", name)) and not re.search("frame|light|line|glow", name) and material != "skin" and not is_pane(name, material) and "stair" not in name


def is_frame(name):
    return bool(re.search("^frame-|-frame(-|$)", name))


def parts_of(shape, least=.004):
    shapes = shape.geoms if hasattr(shape, "geoms") else [shape]
    return [s for s in shapes if isinstance(s, Polygon) and s.area > least]


class Solid:
    """🧊️ One prism of the body: `y` = a plan (x, z) pushed up, `n` = a figure (across, up) on the wall frame (A, N) pushed along N."""

    def __init__(self, name, entry, kind, poly, lo, hi, frame=None):
        self.name, self.entry, self.kind, self.poly, self.lo, self.hi, self.frame = name, entry, kind, poly, lo, hi, frame
        self.touched = False

    def copy(self, name=None, **new):
        out = Solid(name or self.name, self.entry, self.kind, self.poly, self.lo, self.hi, self.frame)
        for key, value in new.items(): setattr(out, key, value)
        out.touched = True
        return out

    def box_in(self, frame):
        """📦️ The extent of the solid in a wall frame: (a0, a1, y0, y1, d0, d1)."""
        (ax, az), (nx, nz) = frame
        if self.kind == "y": pts, y0, y1 = list(self.poly.exterior.coords), self.lo, self.hi
        else:
            (bx, bz), (mx, mz) = self.frame
            y0, y1 = self.poly.bounds[1], self.poly.bounds[3]
            pts = [(a * bx + d * mx, a * bz + d * mz) for a in (self.poly.bounds[0], self.poly.bounds[2]) for d in (self.lo, self.hi)]
        aa, dd = [x * ax + z * az for x, z in pts], [x * nx + z * nz for x, z in pts]
        return min(aa), max(aa), y0, y1, min(dd), max(dd)

    def reach(self, frame, a0, a1, d):
        """📏️ The extent in a wall frame, its depth taken only between two places along the wall and from the wing nearest to the depth `d`."""
        b = self.box_in(frame)
        if self.kind != "y" or a1 <= b[0] or a0 >= b[1]: return b
        (ax, az), (nx, nz) = frame
        turned = lambda ring: [(x * ax + z * az, x * nx + z * nz) for x, z in ring.coords]
        strip = Polygon(turned(self.poly.exterior), [turned(r) for r in self.poly.interiors]).buffer(0).intersection(rect(a0, -999, a1, 999))
        wings = parts_of(strip, 0)
        if not wings: return b
        near = min(wings, key=lambda q: max(q.bounds[1] - d, d - q.bounds[3], 0)).bounds
        return (*b[:4], near[1], near[3])

    def holds(self, x, y, z):
        if self.kind == "y": return self.lo < y < self.hi and self.poly.contains(Point(x, z))
        (ax, az), (nx, nz) = self.frame
        return self.lo < x * nx + z * nz < self.hi and self.poly.contains(Point(x * ax + z * az, y))

    def upright(self):
        """🔃️ The same solid as a plan pushed up, when its figure is a rectangle."""
        if self.kind == "y": return self
        a0, y0, a1, y1 = self.poly.bounds
        if self.poly.interiors or self.poly.area < (a1 - a0) * (y1 - y0) * .9995: return None
        (ax, az), (nx, nz) = self.frame
        plan = Polygon([(a * ax + d * nx, a * az + d * nz) for a, d in ((a0, self.lo), (a1, self.lo), (a1, self.hi), (a0, self.hi))])
        return self.copy(kind="y", poly=plan, lo=y0, hi=y1, frame=None)

    def facing(self, frame):
        """🧱️ The same solid as a figure on the wall frame, when it is a plate of one thickness there."""
        if self.kind == "n" and self.frame == frame: return self
        a0, a1, y0, y1, d0, d1 = self.box_in(frame)
        return self.copy(kind="n", poly=rect(a0, y0, a1, y1), lo=d0, hi=d1, frame=frame) if self.upright() else None


class Opening:
    def __init__(self, frame, sign, pieces, frames, box):
        self.frame, self.sign, self.pieces, self.frames, self.hole = frame, sign, pieces, frames, box

    def world(self, a, d):
        (ax, az), (nx, nz) = self.frame
        return a * ax + d * nx, a * az + d * nz


def wall_frame(solid):
    """📐️ The wall frame of a thin plate: E or F for square walls, else the turned one along its long plan edge."""
    plan = solid.upright()
    if plan is None: return solid.frame
    ring = list(plan.poly.exterior.coords)
    p, q = max(zip(ring, ring[1:]), key=lambda e: math.dist(*e))
    deg = round(math.degrees(math.atan2(q[1] - p[1], q[0] - p[0])) % 180, 1) % 180
    if deg in (0, 90): return E if deg == 0 else F
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    if c < 0: c, s = -c, -s
    return (c, s), (-s, c)


def open_walls(house, scale, talk=print):
    """🪟️ Cuts every opening of one scale into the body of its sheet and returns how many there are."""
    sheet, entries = house.sheets[scale], {}
    for entry in sheet.body: entries[entry["id"]] = entry
    solids = []
    for plane, prof, s0, s1, swatch, ground, name in house.parts[scale]:
        if plane == "raw" or ground: continue
        lo, hi = sorted((s0, s1))
        if plane == "p": solids.append(Solid(name, entries[name], "y", Polygon(prof), lo, hi))
        elif plane == "e": solids.append(Solid(name, entries[name], "n", Polygon(prof), lo, hi, E))
        else: solids.append(Solid(name, entries[name], "n", Polygon([(z, y) for y, z in prof]), lo, hi, F))
    loose, flush, ends, free = (re.compile(getattr(house, key, None) or "^$") for key in ("loose", "flush", "ends", "free"))
    hearts = [s for s in solids if s.name.startswith("heart")]
    thin = lambda s: (lambda b: b[5] - b[4] < .3)(s.box_in(wall_frame(s)))
    glass = [s for s in solids if (is_pane(s.name, s.entry["material"]) or is_leaf(s.name, s.entry["material"])) and thin(s) and not loose.search(s.name)]
    frames = [s for s in solids if is_frame(s.name)]
    marks = [s for s in solids if s.entry["bone"] != "site" and s.name not in {g.name for g in glass + frames + hearts}]
    airy = lambda s: s.entry["material"] in ("safety-glass", "rail-glass", "water") or s.entry["role"] == "glazing" and s.entry["material"] != "skin" or re.search("rail|guard|light|glow|pipe|net|line|^r[dh]-|^hex-|^rib-|^timber-|^swing|^stair-|bench|pod", s.name)
    walls = [s for s in marks if not airy(s) and not free.search(s.name)]
    faces = {g.name: g.facing(wall_frame(g)) for g in glass + frames}
    groups = []
    for g in glass:
        me = faces[g.name]
        a0, y0, a1, y1 = me.poly.bounds
        mid = ((a0 + a1) / 2, (y0 + y1) / 2)
        spot = lambda d: (*Opening(me.frame, 1, 0, 0, 0).world(mid[0], d), mid[1])
        def wall_at(d):
            x, z, y = spot(d)
            return next((w for w in walls if w.holds(x, y, z)), None)
        sign, wall = 0, None
        for step in (.02, .05, .09, .14, .2):
            low, high = wall_at(me.lo - step), wall_at(me.hi + step)
            if low and not high: sign, wall = 1, low
            elif high and not low: sign, wall = -1, high
            elif low and high and low is high:
                b = low.box_in(me.frame)
                sign, wall = (1 if b[5] - me.hi < me.lo - b[4] else -1), low
            if sign: break
        if not sign:
            talk(f"  ? 1:{scale} {g.name}: no wall behind it")
            continue
        b = wall.reach(me.frame, a0 + .05, a1 - .05, me.lo - .1 if sign > 0 else me.hi + .1)
        face = b[5] if sign > 0 else b[4]
        groups.append([me.frame, sign, face, [me], me.poly])
    for fr in frames:
        me = faces[fr.name]
        own = [g for g in groups if g[0] == me.frame and abs((me.lo + me.hi) / 2 - g[2]) < .12 and me.poly.buffer(.02).contains(g[3][0].poly)]
        if not own:
            talk(f"  ? 1:{scale} {fr.name}: frame without a pane")
            continue
        for g in own[1:]: groups.remove(g)
        own[0][3] = [p for g in own for p in g[3]]
        own[0][4] = me.poly
        own[0].append(me)
    closes = lambda g: any(ends.search(p.name) for p in g[3])
    joined = True
    while joined:
        joined = False
        for i, g in enumerate(groups):
            for h in groups[i + 1:]:
                if len(g) == 5 and len(h) == 5 and g[0] == h[0] and g[1] == h[1] and abs(g[2] - h[2]) < .02 and g[4].buffer(.1 if closes(g) and closes(h) else .004).intersects(h[4]):
                    g[3] += h[3]; g[4] = rect(*unary_union([g[4], h[4]]).bounds) if closes(g) else unary_union([g[4].buffer(.004, join_style=2), h[4].buffer(.004, join_style=2)]).buffer(-.004, join_style=2)
                    groups.remove(h); joined = True
                    break
            if joined: break
    pool, done, views = list(walls), {}, set()
    for stage, g in [("face", g) for g in groups] + [("room", g) for g in groups]:
        frame, sign, face, panes, hole = g[:5]
        lining = g[5] if len(g) > 5 else None
        A, N = frame
        at = lambda a, d: (a * A[0] + d * N[0], a * A[1] + d * N[1])
        inward = lambda t: face - sign * t
        a0, y0, a1, y1 = hole.bounds
        beside = 0
        for a, y in ((a0 - .14, (y0 + y1) / 2), (a1 + .14, (y0 + y1) / 2), ((a0 + a1) / 2, y0 - .14), ((a0 + a1) / 2, y1 + .14)):
            x, z = at(a, inward(.02)); u, v = at(a, inward(-.08))
            beside += any(w.holds(x, y, z) for w in walls) and not any(w.holds(u, y, v) for w in walls)
        seated = (beside >= 2 or any(flush.search(p.name) for p in panes)) and not any(ends.search(p.name) for p in panes)
        centre = ((a0 + a1) / 2, (y0 + y1) / 2)
        heart = None
        for h in hearts:
            for a in (centre[0], a0 + .1, a1 - .1):
                b = h.reach(frame, a - .05, a + .05, inward(.4))
                front = b[5] if sign > 0 else b[4]
                if b[0] < a < b[1] and b[2] < centre[1] < b[3] and .3 < (face - front) * sign < 4 and (heart is None or (face - front) * sign < heart[1]): heart = (h, (face - front) * sign)
        depth = heart[1] + .02 if heart else getattr(house, "room", .7)
        low, high = (heart[0].box_in(frame)[2:4]) if heart else (y0 - .02, y1 + .02)
        if heart: low, high = low if y0 > low - .1 else y0 - .02, high if y1 < high + .1 else y1 + .02
        cut = hole if seated else rect(a0, y0, a1, y1)
        fresh, covered = [], []
        for w in sorted(pool, key=lambda w: (lambda b: b[5] - b[4])(w.box_in(frame))):
            b = w.reach(frame, a0 + .02, a1 - .02, inward(.1))
            near, far = ((face - b[5], face - b[4]) if sign > 0 else (b[4] - face, b[5] - face))
            if b[0] > a1 - .01 or b[1] < a0 + .01 or b[2] > y1 - .01 or b[3] < y0 + .01 or far < .005 or near > depth - .005 or near < -.4 and w.kind == "n" and w.frame != frame and far < .3:
                fresh.append(w); continue
            plate = w if w.kind == "n" and w.frame == frame else None
            if plate is None or plate.hi - plate.lo >= .45:
                plan = w.upright()
                if plan and far - near < .45 and plan.poly.area > .9 * plan.poly.minimum_rotated_rectangle.area and b[1] - b[0] > 2 * (far - near): plate = plan.facing(frame)
            if plate is not None and plate.hi - plate.lo < .45:
                if abs(near) < .015: covered.append(Polygon(plate.poly.exterior))
                figure = plate.poly.difference(cut)
                fresh += [plate.copy(name=w.name if k == 0 else f"{w.name}-{k + 1}", poly=q) for k, q in enumerate(parts_of(figure))]
                continue
            foot = w.poly if w.kind == "y" else Polygon([(a * w.frame[0][0] + d * w.frame[1][0], a * w.frame[0][1] + d * w.frame[1][1]) for a, d in ((w.poly.bounds[0], w.lo), (w.poly.bounds[2], w.lo), (w.poly.bounds[2], w.hi), (w.poly.bounds[0], w.hi))])
            if foot.intersection(Polygon([at(a0, inward(0)), at(a1, inward(0)), at(a1, inward(depth)), at(a0, inward(depth))])).area < .02:
                fresh.append(w); continue
            shown = rect(max(b[0], a0), max(b[2], y0), min(b[1], a1), min(b[3], y1)).difference(unary_union(covered))
            if stage == "face" and abs(near) < .015 and seated and shown.area > .01:
                block = w.upright()
                if block is None: raise ValueError(f"1:{scale} {w.name}: the wall face of {panes[0].name} is no upright block")
                t = FACE[scale]
                local = Polygon([(x * A[0] + z * A[1], x * N[0] + z * N[1]) for x, z in block.poly.exterior.coords])
                row = lambda t0, t1: local.intersection(rect(-99, min(inward(t0), inward(t1)), 99, max(inward(t0), inward(t1))))
                inner, outer = row(0, .001), row(-.001, 0)
                open_ = [q.bounds for q in parts_of(inner, 0)]
                for q in parts_of(outer, 0): open_ = [r for e in open_ for r in ((e[0], 0, min(e[2], q.bounds[0]), 0), (max(e[0], q.bounds[2]), 0, e[2], 0)) if r[2] - r[0] > .02]
                edge = max(open_, key=lambda e: min(a1, e[2]) - max(a0, e[0]))
                band = Polygon([at(a, d) for a, d in ((edge[0], inward(-.01)), (edge[2], inward(-.01)), (edge[2], inward(t)), (edge[0], inward(t)))])
                skin = rect(edge[0], block.lo, edge[2], block.hi).difference(cut)
                fresh += [block.copy(name=f"{w.name}-face-{panes[0].name}" + (f"-{k + 1}" if k else ""), kind="n", frame=frame, poly=q, lo=min(face, inward(t)), hi=max(face, inward(t))) for k, q in enumerate(parts_of(skin))]
                rest = [block.copy(poly=q) for q in parts_of(block.poly.difference(band))]
            else: rest = [w]
            for w in rest: fresh += [w] if stage == "face" else hollow(w, [at(a0, inward(-.5)), at(a1, inward(-.5)), at(a1, inward(depth)), at(a0, inward(depth))], low, high, scale, panes[0].name)
        pool = fresh
        if stage == "face": continue
        front = max(p.hi for p in panes) if sign > 0 else min(p.lo for p in panes)
        shift = -sign * (max((front - face) * sign, 0) + INSET[scale]) if seated or scale < 200 else 0
        union = unary_union([p.poly for p in panes])
        for p in panes:
            grown = p.poly.union(p.poly.buffer(LAP, join_style=2).difference(hole.buffer(-.001, join_style=2))) if seated and p.entry["bone"] == panes[0].entry["bone"] or seated and lining is None else p.poly
            grown = max(parts_of(grown), key=lambda q: q.area)
            if grown.interiors: grown = Polygon(grown.exterior)
            others = [q for q in panes if q is not p and min(q.hi, p.hi) - max(q.lo, p.lo) > .001]
            if others: grown = max(parts_of(grown.difference(unary_union([q.poly.buffer(LAP + .001, join_style=2) for q in others if not q.poly.intersects(p.poly.buffer(-.01))]).difference(p.poly.buffer(.0005, join_style=2)))), key=lambda q: q.area)
            if shift or not grown.equals(p.poly): done[p.name] = p.copy(poly=grown, lo=p.lo + shift, hi=p.hi + shift)
            if seated: views.add((p.name, frame))
        riders = [m for m in marks if not is_frame(m.name) and seated and re.search("line|handle", m.name) and (lambda b: b[0] > a0 - .01 and b[1] < a1 + .01 and b[2] > y0 - .01 and b[3] < y1 + .01 and abs((b[4] + b[5]) / 2 - face) < .2)(m.box_in(frame))]
        for m in riders:
            q = m.facing(frame)
            if q: done[m.name] = q.copy(lo=q.lo + shift, hi=q.hi + shift); views.add((m.name, frame))
        if lining is not None:
            ring = parts_of(lining.poly.difference(union.buffer(.002, join_style=2).buffer(-.002, join_style=2)), .001)
            deep = max((face - (p.lo + shift if sign > 0 else p.hi + shift)) * sign for p in panes) + .02
            pieces = [lining.copy(name=lining.name if k == 0 else f"{lining.name}-{k + 1}", poly=q, lo=min(inward(.02), inward(deep)), hi=max(inward(.02), inward(deep))) for k, q in enumerate(ring)]
            done[lining.name] = pieces
            views.add((lining.name, frame))
        if "--walls" in __import__("sys").argv:
            talk(f"  1:{scale} {'+'.join(p.name for p in panes)}: {'seated' if seated else 'end pane'} ({beside}), {'heart ' + heart[0].name if heart else 'no heart'} {depth:.2f}")
    made = {}
    for w in pool:
        if w.touched: made.setdefault(w.entry["id"], []).append(w)
    for name, w in done.items(): made[name] = w if isinstance(w, list) else [w]
    lost = {w.entry["id"] for w in walls} - {w.entry["id"] for w in pool}
    body = []
    for entry in sheet.body:
        if entry["id"] in lost: continue
        body += [emit(house, w, name) for w, name in named(made[entry["id"]], entry["id"])] if entry["id"] in made else [entry]
    ids = [s["id"] for s in body]
    twice = {i for i in ids if ids.count(i) > 1}
    if twice: raise ValueError(f"1:{scale}: solids named twice {twice}")
    dark = [s.name for s in hearts if scale in getattr(house, "dark", {}).get(s.name, ())]
    sheet.body = [entry for entry in body if entry["id"] not in dark]
    for name, frame in views:
        keep = {E: ("elevation",), F: ("front",)}.get(frame, ("elevation", "front"))
        for view in sheet.geometry:
            if view not in keep: sheet.geometry[view] = [s for s in sheet.geometry[view] if s["id"] != name]
    still = {"house", "cantilever", "east-cantilever"}
    for g in groups:
        for leaf in g[3] if len(g) == 5 else []:
            if leaf.entry["bone"] in still: continue
            plane, prof, s0, s1 = next(part[:4] for part in house.parts[scale] if part[6] == leaf.name)
            views_ = {E: "e", F: "f"}.get(g[0], "ef")
            house.add(scale, plane, "house", f"room-{leaf.name}", "hull-deep", leaf.entry["material"], prof, s0, s1, ("r=body", "v=" + views_))
            sheet.body.pop(); house.parts[scale].pop()
            for view in sheet.geometry:
                under = next((s["z"] for s in sheet.geometry[view] if s["id"] == leaf.name), None)
                for s in sheet.geometry[view]:
                    if s["id"] == f"room-{leaf.name}" and under is not None: s["z"] = under - .5
    return len(groups)


def named(pieces, name):
    """🏷️ The first piece keeps the id of its plate, the others count on."""
    used, out = set(), []
    for k, w in enumerate(sorted(pieces, key=lambda w: "-face-" in w.name)):
        label = w.name if "-face-" in w.name else name
        n, own = 1, label
        while own in used: n += 1; own = f"{label}-{n}"
        used.add(own); out.append((w, own))
    return out


def hollow(solid, corners, low, high, scale, who):
    """🕳️ A block without the room between two heights: the slab below, the storey round the room, the slab above. From 1:200 a small square rest between two wall plates, hidden on every side, is left out."""
    out, blocks = [], [solid]
    if solid.kind == "n" and solid.upright() is None:
        bottom, top = solid.poly.bounds[1], solid.poly.bounds[3]
        cut = lambda a, b: parts_of(solid.poly.intersection(rect(-999, a, 999, b)))
        blocks = []
        for a, b in ((bottom, max(low, bottom)), (max(low, bottom), min(high, top)), (min(high, top), top)):
            blocks += [solid.copy(poly=q) for q in cut(a, b)] if b - a > .002 else []
    for block in blocks:
        plain = block.upright()
        bottom, top = (plain.lo, plain.hi) if plain else (block.poly.bounds[1], block.poly.bounds[3])
        a, b = max(low, bottom), min(high, top)
        if b - a < .01: out.append(block); continue
        if plain is None: raise ValueError(f"1:{scale} {solid.name}: the storey behind {who} is no upright block")
        rest = plain.poly.difference(Polygon(corners))
        if rest.area > plain.poly.area - 1e-4: out.append(block); continue
        if a - bottom > .002: out.append(plain.copy(hi=a))
        out += [plain.copy(poly=q, lo=a, hi=b) for q in parts_of(rest, .02) if scale < 200 or q.area > .5 or q.area < .98 * q.minimum_rotated_rectangle.area]
        if top - b > .002: out.append(plain.copy(lo=b))
    return out


def tidy(ring):
    pts = [(round(a, 4) + 0.0, round(b, 4) + 0.0) for a, b in ring]
    pts = [p for p, q in zip(pts, pts[1:] + pts[:1]) if math.dist(p, q) > .0015]
    turn = lambda p, q, r: abs((q[0] - p[0]) * (r[1] - q[1]) - (q[1] - p[1]) * (r[0] - q[0])) > 1e-6
    return [q for p, q, r in zip(pts[-1:] + pts[:-1], pts, pts[1:] + pts[:1]) if turn(p, q, r)]


def emit(house, solid, name):
    """🧱️ The solid as an entry of the body, in the frame of its bone; a turned wall carries its rotation."""
    entry, bone = solid.entry, house.fig.frames[solid.entry["bone"]]
    axes, o = (bone["u"], bone["v"], bone["w"]), bone["o"]
    base = {k: entry[k] for k in ("id", "bone", "material", "role", "tone", "swatch")}
    base["id"] = name
    r4 = lambda n: round(n, 4) + 0.0
    ccw = lambda ring: ring if sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(ring, ring[1:] + ring[:1])) > 0 else ring[::-1]
    rings = [list(solid.poly.exterior.coords)[:-1]] + [list(r.coords)[:-1] for r in solid.poly.interiors]
    square = solid.kind == "y" or solid.frame in (E, F)
    if square:
        def space(p, d):
            if solid.kind == "y": return p[0], d, p[1]
            (ax, az), (nx, nz) = solid.frame
            return p[0] * ax + d * nx, p[1], p[0] * az + d * nz
        local = lambda q: tuple(sum((q[i] - o[i]) * axis[i] for i in range(3)) for axis in axes)
        near = [[local(space(p, solid.lo)) for p in ring] for ring in rings]
        far = local(space(rings[0][0], solid.hi))
        k = max(range(3), key=lambda i: abs(far[i] - near[0][0][i]))
        plane, i, j = {2: ("xy", 0, 1), 0: ("yz", 1, 2), 1: ("zx", 2, 0)}[k]
        cuts = [ccw([list(p) for p in tidy([(q[i], q[j]) for q in ring])]) for ring in near]
        s0, s1 = sorted((near[0][0][k], far[k]))
        turn = {}
    else:
        if any(abs(axes[n][n] - 1) > 1e-6 for n in range(3)): raise ValueError(f"{name}: a turned wall on a turned bone")
        (c, s), _ = solid.frame
        a0, y0, a1, y1 = solid.poly.bounds
        m, g, mid = (a0 + a1) / 2, (y0 + y1) / 2, (solid.lo + solid.hi) / 2
        half = -math.atan2(s, c) / 2
        cuts = [ccw([list(p) for p in tidy([(a - m, y - g) for a, y in ring])]) for ring in rings]
        plane, s0, s1 = "xy", solid.lo - mid, solid.hi - mid
        turn = {"transform": {"translation": [r4(m * c - mid * s - o[0]), r4(g - o[1]), r4(m * s + mid * c - o[2])], "rotation": [0, round(math.sin(half), 6), 0, round(math.cos(half), 6)]}}
    holes = {"holes": cuts[1:]} if len(cuts) > 1 else {}
    return {**base, "kind": "extrude", "plane": plane, "profile": cuts[0], **holes, "from": r4(s0), "to": r4(s1), **turn}
