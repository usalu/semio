"""🏠 Bench of the goofy houses: every part is typed ONCE in site metres (ahead, up, left) as a round body (a soap-bar `pillow`, a `bar` hose, a `bead` ball, a bent `pipe`) and stands as that solid in `volumes[scale]` and as one `loft` shape in the three views of `representations[scale]`, so the drawing is the projection of the body in every pose.

Nothing is derived from the realistic house or from another style: every number comes from the per-house script beside this file. `finish()` states the paint order of each view far to near from the nearest face of each part, with hand-set `near` offsets.

Usage in a script: `k = House("garden-veranda-house", 50)`, parts, `k.publish(story_en, story_de, per_scale_notes)`.
See ./c_kit.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import json
import math
import os

from board import cross, dump, engine, n, text, unit
from c_kit import AXIS, Kit

SCALES = (50, 100, 200, 500)
FULL = {}
CEILING = (1, 0.75, 0.60, 0.40)
ARC = ((0.0, 1.0), (0.134, 0.5), (0.5, 0.134), (1.0, 0.0))


def soft(rows, c, start=True, end=True):
    """Rounds the ends of `prism` or `wedge` rows of (along, a0, a1, b0, b1): three more sections per end that draw both spans in by a quarter circle of radius c."""
    first, last = rows[0], rows[-1]
    c = min(c, 0.49 * (last[0] - first[0]) if start and end else last[0] - first[0] - 1e-3)
    c = min([c] + [0.45 * (row[k + 1] - row[k]) for row, on in ((first, start), (last, end)) if on for k in (1, 3)])
    head = [(first[0] + c * d, first[1] + c * s, first[2] - c * s, first[3] + c * s, first[4] - c * s) for d, s in ARC[:3]] + [(first[0] + c, *first[1:])] if start else [first]
    tail = [(last[0] - c, *last[1:])] + [(last[0] - c * d, last[1] + c * s, last[2] - c * s, last[3] + c * s, last[4] - c * s) for d, s in reversed(ARC[:3])] if end else [last]
    return head + list(rows[1:-1]) + tail


class House(Kit):
    def __init__(self, slug, scale):
        super().__init__("🏠️houses/" + slug, scale)
        self.i = SCALES.index(scale)
        self.soft = (0.22, 0.3, 0.42, 0.7)[self.i]
        self.box = {}
        self.terrain = set()
        self.under = set()
        self.sunk = ()
        self.back = {}
        self.part = "both"
        self.leaves = []
        self.hosts = []
        self.inner, self.boards = ("ink", "plasterboard"), ("shade", "screed")
        self.reveal, self.leaf, self.wall = self.pick(0.1, 0.11, 0.13, 0.16), self.pick(0.11, 0.12, 0.13, 0.14), self.pick(0.4, 0.42, 0.43, 0.46)

    def _both(self, id, bone, sw, mat, role, sections, centre, near, weights=None, solid=True):
        """Body and drawing are one loft, unless `part` says "drawn" (the wall round real openings is another body than its outline) or "body"."""
        if self.part == "body":
            return self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True})
        if self.part == "drawn":
            solid = False
        super()._both(id, bone, sw, mat, role, sections, centre, near, weights, solid)

    def bury(self, *ids):
        """Parts that sit in the ground (pool shells, cellars): elevation and front paint them before the terrain, so only what the terrain does not cover shows."""
        self.under.update(ids)

    def _flat(self, view, shape, sw, role, *more, **named):
        """Terrain and water are `ground` as solids (outside the body envelope, as in the realistic volume) but drawn as `body` shapes, as the realistic drawings do, so they count in the box of each view."""
        if role == "ground":
            self.terrain.add(shape["id"])
        return super()._flat(view, shape, sw, "body" if role == "ground" else role, *more, **named)

    def pick(self, *v):
        return v[self.i]

    def _keep(self, id, lo, hi, near):
        if self.part == "body":
            return
        self.box[id] = (tuple(lo), tuple(hi))
        self.near[id] = near or {}

    def pillow(self, id, bone, sw, mat, xs, ys, zs, along="y", e=4, ends=(1, 1), soft=None, role="body", near=None):
        """A soap bar between bounds (ahead, up, left): round super-elliptic sections along one axis, each end rounded (1) or cut flat (0)."""
        lo, hi = (xs[0], ys[0], zs[0]), (xs[1], ys[1], zs[1])
        axis, ax, ay, ia, ib, ic = AXIS[along]
        rb, rc = (hi[ib] - lo[ib]) / 2, (hi[ic] - lo[ic]) / 2
        cb, cc = (hi[ib] + lo[ib]) / 2, (hi[ic] + lo[ic]) / 2
        c = min(self.soft if soft is None else soft, 0.8 * rb, 0.8 * rc, (hi[ia] - lo[ia]) / 2)
        rows = [(lo[ia] + c * d, cb, rb - c * s, rc - c * s) for d, s in ARC] if ends[0] else [(lo[ia], cb, rb, rc)]
        rows += [(hi[ia] - c * d, cb, rb - c * s, rc - c * s) for d, s in reversed(ARC)] if ends[1] else [(hi[ia], cb, rb, rc)]
        rows = [r for j, r in enumerate(rows) if j == 0 or r[0] - rows[j - 1][0] > 1e-6]
        self.egg(id, bone, sw, mat, along, rows, exponent=e, cz=cc, role=role)
        self._keep(id, lo, hi, near)

    def bar(self, id, bone, sw, mat, p, q, r, r1=None, role="body", near=None):
        """A hose between two points."""
        r1 = r if r1 is None else r1
        self.rope(id, bone, sw, mat, p, q, r, r1, role=role)
        m = max(r, r1)
        self._keep(id, [min(p[i], q[i]) - m for i in range(3)], [max(p[i], q[i]) + m for i in range(3)], near)

    def blob(self, id, bone, sw, mat, c, r, along="y", role="body", near=None):
        """A ball: centre and radii (ahead, up, left)."""
        self.bead(id, bone, sw, mat, c, r, along=along, role=role)
        self._keep(id, [c[i] - r[i] for i in range(3)], [c[i] + r[i] for i in range(3)], near)

    def own_bar(self, id, bone, sw, mat, p, q, r, role="body", near=None):
        """A hose between two points of the frame of its bone (along, normal, lateral): for parts that swing or slide on their own bone."""
        a, b = self.world(bone, p), self.world(bone, q)
        self.own_rope(id, bone, sw, mat, p, q, r, role=role)
        self._keep(id, [min(a[i], b[i]) - r for i in range(3)], [max(a[i], b[i]) + r for i in range(3)], near)

    def own_pillow(self, id, bone, sw, mat, rows, e=3, role="body", near=None, shift=0.0):
        """A cushion along its bone: rows of (along, normal, half depth, half width) in the frame of the bone, pushed sideways by `shift`."""
        self.own(id, bone, sw, mat, rows, w=shift, role=role, exponent=e)
        m = max(max(r[2], r[3]) for r in rows)
        ends = [self.world(bone, (r[0], r[1], shift)) for r in rows]
        self._keep(id, [min(p[i] for p in ends) - m for i in range(3)], [max(p[i] for p in ends) + m for i in range(3)], near)

    def pipe(self, id, bone, sw, mat, knots, r, steps=5, role="body", near=None):
        """A bent hose through hand-set knots (ahead, up, left): one round loft whose sections stand square to the run, the first and last cut flat."""
        pts = []
        at = lambda i: knots[min(max(i, 0), len(knots) - 1)]
        for i in range(len(knots) - 1):
            p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
            for s in range(steps):
                t = s / steps
                pts.append(tuple(0.5 * (2 * p1[j] + (p2[j] - p0[j]) * t + (2 * p0[j] - 5 * p1[j] + 4 * p2[j] - p3[j]) * t * t + (3 * p1[j] - p0[j] - 3 * p2[j] + p3[j]) * t ** 3) for j in range(3)))
        pts.append(tuple(knots[-1]))
        # a fat hose cannot take a bend tighter than itself: thin the run until no section ring crosses the plane of its neighbour
        while len(pts) > 2:
            ts = [unit(tuple(pts[min(i + 1, len(pts) - 1)][j] - pts[max(i - 1, 0)][j] for j in range(3))) for i in range(len(pts))]
            bad = None
            for i in range(len(pts) - 1):
                d = tuple(pts[i + 1][j] - pts[i][j] for j in range(3))
                lean = 1.05 * r * math.sqrt(max(0.0, 1 - sum(ts[i][j] * ts[i + 1][j] for j in range(3)) ** 2)) + 1e-6
                if sum(d[j] * ts[i][j] for j in range(3)) <= lean or sum(d[j] * ts[i + 1][j] for j in range(3)) <= lean:
                    bad = i + 1 if i + 1 < len(pts) - 1 else i
                    break
            if bad is None or bad == 0:
                break
            del pts[bad]
        sections = []
        ref = None
        for i, p in enumerate(pts):
            a, b = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
            t = unit(tuple(b[j] - a[j] for j in range(3)))
            guess = ref if ref is not None else ((0.0, 0.0, 1.0) if abs(t[2]) < 0.9 else (1.0, 0.0, 0.0))
            side = unit(cross(guess, t)) if ref is None else unit(tuple(ref[j] - sum(ref[m] * t[m] for m in range(3)) * t[j] for j in range(3)))
            ref = side
            sections.append({"at": self.point(bone, p), "rx": n(r), "ry": n(r), "rotation": self.rotation(bone, side, cross(t, side))})
        mid = tuple(sum(p[j] for p in pts) / len(pts) for j in range(3))
        self._both(id, bone, sw, mat, role, sections, mid, None)
        self._keep(id, [min(p[j] for p in pts) - r for j in range(3)], [max(p[j] for p in pts) + r for j in range(3)], near)

    def own_pipe(self, id, bone, sw, mat, knots, r, steps=5, role="body", near=None):
        """A bent hose through knots of the frame of its bone (along, normal, lateral)."""
        self.pipe(id, bone, sw, mat, [self.world(bone, p) for p in knots], r, steps=steps, role=role, near=near)

    def hill(self, id, bone, sw, mat, rows, zs, e=6, role="ground", near=None):
        """A strip of terrain along the fall line: rows of (ahead, bottom, top) between two lateral bounds, one loft whose flat-topped sections follow the slope."""
        cz, rz = (zs[0] + zs[1]) / 2, (zs[1] - zs[0]) / 2
        self.egg(id, bone, sw, mat, "x", [(x, (lo + hi) / 2, (hi - lo) / 2, rz) for x, lo, hi in rows], exponent=e, cz=cz, role=role)
        self._keep(id, (rows[0][0], min(r[1] for r in rows), zs[0]), (rows[-1][0], max(r[2] for r in rows), zs[1]), near)

    def prism(self, id, bone, sw, mat, rows, e=4, role="body", near=None):
        """A mass whose section changes along the ahead axis: rows of (ahead, bottom, top, right, left), one loft of flat super-elliptic sections, so a front can run askew and a joint can be cut flat."""
        q = self.rotation(bone, (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
        sections = [{"at": self.point(bone, (x, (y0 + y1) / 2, (z0 + z1) / 2)), "rx": n((y1 - y0) / 2), "ry": n((z1 - z0) / 2), "exponent": e, "rotation": q} for x, y0, y1, z0, z1 in rows]
        self._both(id, bone, sw, mat, role, sections, None, None)
        self._keep(id, (min(r[0] for r in rows), min(r[1] for r in rows), min(r[3] for r in rows)), (max(r[0] for r in rows), max(r[2] for r in rows), max(r[4] for r in rows)), near)

    def wedge(self, id, bone, sw, mat, rows, ys=None, e=4, role="body", near=None):
        """A slab whose plan changes along the left axis: rows of (left, back, ahead) between two heights, one loft of flat super-elliptic sections, so an edge can run askew."""
        q = self.rotation(bone, (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
        rows = [(r[0], r[1], r[2], *(r[3:] or ys)) for r in rows]
        sections = [{"at": self.point(bone, ((x0 + x1) / 2, (y0 + y1) / 2, z)), "rx": n((x1 - x0) / 2), "ry": n((y1 - y0) / 2), "exponent": e, "rotation": q} for z, x0, x1, y0, y1 in rows]
        self._both(id, bone, sw, mat, role, sections, None, None)
        self._keep(id, (min(r[1] for r in rows), min(r[3] for r in rows), rows[0][0]), (max(r[2] for r in rows), max(r[4] for r in rows), rows[-1][0]), near)

    def tower(self, id, bone, sw, mat, rows, e=4, role="body", near=None):
        """A mass whose section changes with its height: rows of (up, back, ahead, right, left), one loft of flat super-elliptic sections."""
        q = self.rotation(bone, (1.0, 0.0, 0.0), (0.0, 0.0, 1.0))
        sections = [{"at": self.point(bone, ((x0 + x1) / 2, y, (z0 + z1) / 2)), "rx": n((x1 - x0) / 2), "ry": n((z1 - z0) / 2), "exponent": e, "rotation": q} for y, x0, x1, z0, z1 in rows]
        self._both(id, bone, sw, mat, role, sections, None, None)
        self._keep(id, (min(r[1] for r in rows), rows[0][0], min(r[3] for r in rows)), (max(r[2] for r in rows), rows[-1][0], max(r[4] for r in rows)), near)

    def relief(self, id, bone, sw, mat, face, run, rows, proud=0.045, sunk=0.12, e=6, role="body", near=None):
        """One figure of the facade lying on a wall `face` = (axis of the normal "x" or "z", place of the wall, side it looks to 1 or -1). It runs along the wall (`run` "s": rows of (along, low, high)) or up the wall (`run` "y": rows of (up, from, to))."""
        axis, at, out = face
        d0, d1 = sorted((at - out * sunk, at + out * proud))
        if run == "y":
            self.tower(id, bone, sw, mat, [(y, a, b, d0, d1) if axis == "z" else (y, d0, d1, a, b) for y, a, b in rows], e=e, role=role, near=near)
        elif axis == "z":
            self.prism(id, bone, sw, mat, [(s, a, b, d0, d1) for s, a, b in rows], e=e, role=role, near=near)
        else:
            self.wedge(id, bone, sw, mat, [(s, d0, d1, a, b) for s, a, b in rows], e=e, role=role, near=near)

    def pane(self, id, bone, face, span, height, sw="sky", mat="glass", proud=0.12, sunk=None, e=5, role="glazing", near=None):
        """One window or door leaf in a real opening of a wall face: `span` along the wall, `height` up. The leaf stands back behind the wall face, a leaf on a bone of its own (it slides) in front of the fixed ones; `finish` cuts the opening into the wall of the mass registered with `hollow` or `plate`. `proud` ranks it in the drawing, over the figures of its wall."""
        axis, at, out = face
        deep = self.reveal + (0 if self.moves(bone) else self.leaf)
        d = tuple(sorted((at - out * deep, at - out * (deep + self.leaf))))
        near = dict(near or {})
        if out == (-1 if axis == "z" else 1):
            view = "e" if axis == "z" else "f"
            near[view] = near.get(view, 0.0) + proud + deep
        self.part = "drawn"
        self.pillow(id, bone, sw, mat, *((span, height, d) if axis == "z" else (d, height, span)), along=axis, e=e, soft=0.1, role=role, near=near)
        self.part = "both"
        p, q = ((s, at) if axis == "z" else (at, s) for s in span)
        self.leaves.append((id, bone, sw, mat, role, p, q, (0.0, out) if axis == "z" else (out, 0.0), height))

    def on(self, face, back=False):
        """Where the front of a leaf lies that stands in the wall `face` (the `back` one of a pair, which a sliding leaf passes), and the rank of a mark on it in the drawings: for knobs and glints."""
        axis, at, out = face
        deep = self.reveal + (self.leaf + 0.01 if back else 0.0)
        return at - out * deep, {"e" if axis == "z" else "f": 0.45 + deep}

    @staticmethod
    def moves(bone):
        return not (bone in ("house", "site") or bone.endswith("cantilever") or bone.endswith("overhang"))

    def _taken(self, id):
        """Takes the body of a part away and keeps its drawing."""
        solid = next(s for s in self.solids if s["id"] == id)
        self.solids.remove(solid)
        return solid["bone"], solid["swatch"], solid["material"]

    def hollow(self, id, xs=None, zs=None, ys=None, seams="", glazed="", plates="", floor=None, ceiling=None, soffit=False, corners=None, bend=None, inner=None, depth=None, reach=None, shift=None, like=None):
        """The mass `id` becomes a house with rooms: walls with real openings round a dark room. The plan is a rectangle (ahead, left) or four `corners` counter-clockwise from (low ahead, low left). Sides are named "s" (low left), "e" (high ahead), "n" (high left), "w" (low ahead): on `seams` the mass goes on in another part, `glazed` ones end in a glass front from wall to wall (its leaves stand in no opening), `plates` have their own wall. `reach` lets a wall begin so many metres before and end so many metres after its side (start, end), where the neighbour turns a round corner or an opening lies across the seam; `shift` moves the end of the room at a seam inwards (or outwards, negative). `like` names the mass whose bone and colour a piece takes that has no body of its own. More than two heights in `ys` are storeys, each with its own row of openings."""
        corners = corners or [(xs[0], zs[0]), (xs[1], zs[0]), (xs[1], zs[1]), (xs[0], zs[1])]
        self.hosts.append(dict(id=id, corners=corners, ys=ys, seams=seams, glazed=glazed, plates=plates, floor=floor, ceiling=ceiling, soffit=soffit, bend=bend, inner=inner or self.inner, depth=depth, reach=reach or {}, shift=shift or {}, like=like, holes={}))

    def plate(self, id, p, q, ys, thick=None, like=None):
        """The free wall `id` (a bridge wall beside a loggia) from plan point p to q, its outer face on the right hand of the way from p to q, with real openings; it stays as it is when no leaf stands on it. `like` names the mass whose bone and colour a wall takes that has no body of its own."""
        self.hosts.append(dict(id=id, run=(p, q), ys=ys, thick=thick, like=like, holes={}))

    def _on(self, leaf, p, q):
        """Where a leaf stands on the wall from p to q: (from, to) along it, or None."""
        length = math.dist(p, q)
        u = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
        put = [((c[0] - p[0]) * u[0] + (c[1] - p[1]) * u[1], abs((c[0] - p[0]) * u[1] - (c[1] - p[1]) * u[0])) for c in leaf[5:7]]
        facing = leaf[7][0] * u[1] - leaf[7][1] * u[0]
        if facing < 0.9 or max(d for _, d in put) > 0.03 or min(t for t, _ in put) < -0.02 or max(t for t, _ in put) > length + 0.02:
            return None
        return tuple(sorted(t for t, _ in put))

    def dig(self, id, *pieces):
        """The terrain `id` keeps its drawing; its body becomes the hills `pieces` (name, rows, lateral bounds; one without a name keeps the old one) that leave the rooms of the house free; their edges are cut flat, so neighbours lie in one plane."""
        bone, sw, mat = self._taken(id)
        self.part = "body"
        for name, rows, zs in pieces:
            self.hill("%s-%s" % (id, name) if name else id, bone, sw, mat, rows, zs, e=200)
        self.part = "both"

    def _open(self):
        """Finds the wall of every leaf, joins neighbouring leaves to one opening, sets the leaves back into it and builds the walls, soffits and rooms."""
        lost = {leaf[0] for leaf in self.leaves}
        for host in self.hosts:
            if "run" in host:
                sides = {"run": host["run"]}
            else:
                c = host["corners"]
                sides = {}
                for j, name in enumerate("senw"):
                    if name not in host["seams"]:
                        (a, b), (d, e), (more, on) = c[j], c[(j + 1) % 4], host["reach"].get(name, (0, 0))
                        long = math.dist((a, b), (d, e))
                        u, v = (d - a) / long, (e - b) / long
                        sides[name] = ((a - u * more, b - v * more), (d + u * on, e + v * on))
                host["sides"] = sides
            for name, (p, q) in sides.items():
                found = []
                for leaf in self.leaves:
                    where = self._on(leaf, p, q)
                    if where and leaf[8][0] > host["ys"][0] - 0.01 and leaf[8][1] < host["ys"][-1] + 0.01:
                        found.append([where[0], where[1], *leaf[8], [leaf]])
                found.sort(key=lambda h: h[0])
                joined = []
                for h in found:
                    last = next((j for j in joined if h[0] < j[1] + 0.13 and h[2] < j[3] - 0.1 and h[3] > j[2] + 0.1), None)
                    if last:
                        last[1], last[2], last[3] = max(last[1], h[1]), min(last[2], h[2]), max(last[3], h[3])
                        last[4] += h[4]
                    else:
                        joined.append(h)
                host["holes"][name] = joined
                if "run" not in host and name in host["plates"]:
                    continue
                for h in joined:
                    self._glaze(h, p, q)
                    lost -= {leaf[0] for leaf in h[4]}
        for host in self.hosts:
            if not any(host["holes"].values()) and not host.get("glazed") and not ("corners" in host and host["like"]):
                continue
            host["look"] = next(h["look"] for h in self.hosts if h["id"] == host["like"]) if host.get("like") else self._taken(host["id"])
            self._walls(host) if "run" not in host else self._run(host["id"], host["look"], [("run", *host["run"])], host, False, self.wall if host["thick"] is None else host["thick"])
        if lost:
            print("  LEAF WITHOUT WALL", sorted(lost))

    def _glaze(self, hole, p, q):
        """The leaves of one opening: each reaches a little into the wall round it, never past its neighbour; under a leaf that slides away the drawing shows the room."""
        length = math.dist(p, q)
        u = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
        out = (u[1], -u[0])
        slides = any(self.moves(leaf[1]) for leaf in hole[4])
        for id, bone, sw, mat, role, a, b, _, height in hole[4]:
            t0, t1 = self._on((id, bone, sw, mat, role, a, b, out, height), p, q)
            rim = 0.07
            t0, t1 = t0 - (rim if t0 < hole[0] + 0.01 else 0), t1 + (rim if t1 > hole[1] - 0.01 else 0)
            y0, y1 = height[0] - rim, height[1] + rim
            front = self.reveal + (self.leaf + 0.01 if slides and not self.moves(bone) else 0.0)
            c = min(0.09, 0.8 * self.leaf)
            rows = [(front + self.leaf, 0.0), (front + 0.7 * c, 0.0), (front + 0.25 * c, 0.3 * c), (front, c)]
            turn = self.rotation(bone, (u[0], 0.0, u[1]), (0.0, 1.0, 0.0))
            mid = lambda d: (p[0] + u[0] * (t0 + t1) / 2 - out[0] * d, (y0 + y1) / 2, p[1] + u[1] * (t0 + t1) / 2 - out[1] * d)
            self.part = "body"
            self._both(id, bone, sw, mat, role, [{"at": self.point(bone, mid(d)), "rx": n((t1 - t0) / 2 - s), "ry": n((y1 - y0) / 2 - s), "exponent": 14, "rotation": turn} for d, s in rows], None, None)
            self.part = "both"
        if slides:
            seen = "e" if out[1] < -0.8 else "f" if out[0] > 0.8 else None
            if seen:
                fixed = next((leaf[1] for leaf in hole[4] if not self.moves(leaf[1])), "house")
                at = lambda t: (p[0] + u[0] * t, p[1] + u[1] * t)
                self.void("room-" + hole[4][0][0], fixed, seen, at(hole[0] + 0.02), at(hole[1] - 0.02), (hole[2] + 0.02, hole[3] - 0.02))

    def void(self, id, bone, view, p, q, height, proud=0.05):
        """The dark room behind a leaf that slides away, drawn only (the body has the room itself): from plan point p to q, seen in the elevation "e" or the front "f"."""
        sw, mat = self.inner
        xs, zs = sorted((p[0], q[0])), sorted((p[1], q[1]))
        deep = 2 * self.wall
        if view == "e":
            zs = (zs[0] + deep, zs[1] + deep + 0.1)
        else:
            xs = (xs[0] - deep - 0.1, xs[1] - deep)
        self.part = "drawn"
        self.pillow(id, bone, sw, mat, xs, height, zs, along="z" if view == "e" else "x", e=6, soft=0.02, near={view: deep + proud})
        self.part = "both"

    def _walls(self, host):
        """Walls, soffit and room of one mass."""
        names = "senw"
        c, y0, y1, t = host["corners"], host["ys"][0], host["ys"][-1], self.wall
        closed = [s not in host["seams"] + host["glazed"] + host["plates"] for s in names]
        runs = []
        if all(closed):
            runs = [[(s, c[j], c[(j + 1) % 4]) for j, s in enumerate(names)]]
        elif any(closed):
            first = next(j for j in range(4) if closed[j] and not closed[j - 1])
            for step in range(4):
                j = (first + step) % 4
                if closed[j]:
                    if not closed[j - 1]:
                        runs.append([])
                    runs[-1].append((names[j], *host["sides"][names[j]]))
        for j, run in enumerate(runs):
            self._run(host["id"] + ("" if len(runs) == 1 else "-" + run[0][0]), host["look"], run, host, all(closed), t)
        bone, sw, mat = host["look"]
        ground = y0 + (self.pick(0.24, 0.24, 0.26, 0.3) if host["soffit"] else 0.04)
        floor = host["floor"] if host["floor"] is not None else max(ground + 0.05, min([h[2] - 0.03 for row in host["holes"].values() for h in row] + [y0 + 0.5]))
        ceiling = min(y1 - 0.1, host["ceiling"]) if host["ceiling"] is not None else min(y1 - 0.12, max([h[3] + 0.06 for row in host["holes"].values() for h in row] + [y1 - 0.5]))
        self.part = "body"
        near_wall = lambda s: host["shift"].get(s, 0.0) if s in host["seams"] else 0.45 * t if s not in host["glazed"] else 0.02
        lines = [(c[j], c[(j + 1) % 4], s) for j, s in enumerate(names)]
        if host["soffit"]:
            self._slab(host["id"] + "-soffit", bone, sw, mat, lines, lambda s: 0.0 if s in host["seams"] else near_wall(s), (y0 + 0.015, ground + 0.02))
        depth = host["depth"] or self.pick(1.25, 1.25, 1.1, 1.0)
        size = lambda j: math.dist(c[j], c[(j + 1) % 4])
        small = lambda s: min(depth, 0.35 + t) if s in host["holes"] and max((h[1] - h[0] for h in host["holes"][s]), default=0) < 1.3 else depth
        far_wall = lambda s: min(small(s), (0.8 if "nwse"["senw".index(s)] in host["seams"] else 0.42) * (size(1) if s in "sn" else size(0))) if s in host["glazed"] or host["holes"].get(s) else near_wall(s)
        self._room(host["id"] + "-room", bone, *host["inner"], lines, near_wall, far_wall, (ground, floor, ceiling, y1 - 0.06))
        self.part = "both"

    @staticmethod
    def _inset(lines, by):
        """The four corners of a plan whose sides are each drawn in by `by(side)`."""
        moved = []
        for p, q, s in lines:
            length = math.dist(p, q)
            u = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
            moved.append(((p[0] - u[1] * by(s), p[1] + u[0] * by(s)), u))
        points = []
        for j in range(4):
            (a, u), (b, v) = moved[j - 1], moved[j]
            det = u[0] * v[1] - u[1] * v[0]
            k = ((b[0] - a[0]) * v[1] - (b[1] - a[1]) * v[0]) / det
            points.append((a[0] + u[0] * k, a[1] + u[1] * k))
        return points

    def _exact(self, bone, p):
        """A point of the site in the frame of its bone to a hundredth of a millimetre: wall and lintel lie in one plane, so no line shows between them."""
        o, *axes = self.frame(bone)
        return [round(sum((p[i] - o[i]) * axis[i] for i in range(3)), 6) + 0.0 for axis in axes]

    def _level(self, bone, points, y, e=30):
        """One level section through four plan corners of a rectangle (turned as it is)."""
        a, b, _, d = points
        u = unit((b[0] - a[0], 0.0, b[1] - a[1]))
        v = (-u[2], 0.0, u[0])
        mid = (sum(p[0] for p in points) / 4, y, sum(p[1] for p in points) / 4)
        return {"at": self.point(bone, mid), "rx": n(math.dist(a, b) / 2), "ry": n(abs((d[0] - a[0]) * v[0] + (d[1] - a[1]) * v[2]) / 2), "exponent": e, "rotation": self.rotation(bone, u, v)}

    def _askew(self, lines):
        (a, b, _), (_, c, _), *_ = lines
        return abs((b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1])) > 0.01

    def _block(self, id, bone, sw, mat, points, ys, e=30):
        """An upright block over four plan corners whose sides "s" and "n" are parallel: one loft from the one to the other."""
        a, b, c, d = points
        rows = []
        for p, q in ((a, b), (d, c)):
            u = unit((q[0] - p[0], 0.0, q[1] - p[1]))
            rows.append({"at": self.point(bone, ((p[0] + q[0]) / 2, (ys[0] + ys[1]) / 2, (p[1] + q[1]) / 2)), "rx": n(math.dist(p, q) / 2), "ry": n((ys[1] - ys[0]) / 2), "exponent": e, "rotation": self.rotation(bone, u, (0.0, 1.0, 0.0))})
        self._both(id, bone, sw, mat, "body", rows, None, None)

    def _slab(self, id, bone, sw, mat, lines, by, ys):
        points = self._inset(lines, by)
        if self._askew(lines):
            return self._block(id, bone, sw, mat, points, ys)
        self._both(id, bone, sw, mat, "body", [self._level(bone, points, y) for y in ys], None, None)

    def _room(self, id, bone, sw, mat, lines, wide, narrow, levels):
        """The room behind the openings in its own colour: a spool whose foot is the floor, whose neck is the back wall and whose head is the ceiling. In an askew plan floor and back wall are two bodies."""
        foot, floor, ceiling, top = levels
        full, neck = self._inset(lines, wide), self._inset(lines, narrow)
        if self._askew(lines):
            self._block(id + "-floor", bone, *self.boards, full, (foot, floor))
            return self._block(id, bone, sw, mat, neck, (floor - 0.02, top))
        if self.i == 0:
            self._slab(id + "-floor", bone, *self.boards, lines, wide, (floor - 0.06, floor + 0.012))
        rows = [(full, foot), (full, floor), (neck, floor + 0.004), (neck, ceiling - 0.004), (full, ceiling), (full, top)]
        self._both(id, bone, sw, mat, "body", [self._level(bone, *row) for row in rows], None, None)

    def _run(self, id, look, sides, host, ring, t):
        """One wall round its corners as two soft lofts: the wall itself, whose upper edge dips to the sill in every opening, and the lintels above the heads, which join it under the roof and overlap it by two centimetres beside each opening, all in one plane, so that no joint shows; more storeys (`host["ys"]` with more than two levels) give one more loft each. Openings have big round corners."""
        bone, sw, mat = look
        y0, y1 = host["ys"][0], host["ys"][-1]
        levels = [y0, *host["ys"][1:-1], y1]
        count = len(sides)
        bends = []
        for j, (name, p, q) in enumerate(sides):
            after = sides[(j + 1) % count][0]
            room = [math.dist(p, q) - h[1] for h in host["holes"].get(name, [])] + [h[0] for h in host["holes"].get(after, [])]
            lengths = [math.dist(a_, b_) * (0.5 if ring or 0 < i_ < count - 1 else 1) - 0.02 for i_ in (j, (j + 1) % count) for _, a_, b_ in (sides[i_],)]
            room += [length + 0.05 for length in lengths]
            bends.append(max(t + 0.04, min([host.get("bend") or self.pick(0.5, 0.55, 0.65, 0.8)] + [r - 0.05 for r in room])))
        round_ = self.pick(0.3, 0.32, 0.4, 0.6)
        stations = []
        for j, (name, p, q) in enumerate(sides):
            length = math.dist(p, q)
            u = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
            out = (u[1], -u[0])
            turns = lambda i: ring or 0 <= i < count - 1
            start = stop = 0.0
            if turns(j):
                r = sides[(j + 1) % count]
                v = unit((r[2][0] - r[1][0], 0.0, r[2][1] - r[1][1]))
                angle = math.acos(max(-1.0, min(1.0, u[0] * v[0] + u[1] * v[2])))
                stop = bends[j] * math.tan(angle / 2)
            if turns(j - 1) and (ring or j > 0):
                r = sides[j - 1]
                v = unit((r[2][0] - r[1][0], 0.0, r[2][1] - r[1][1]))
                start = bends[j - 1] * math.tan(math.acos(max(-1.0, min(1.0, u[0] * v[0] + u[1] * v[2]))) / 2)
            at = lambda s: (p[0] + u[0] * s, p[1] + u[1] * s)
            holes = host["holes"].get(name, [])
            for h in holes:
                h[0], h[1] = (max(h[0], start + 0.045) if h[0] > start - 0.12 else h[0]), (min(h[1], length - stop - 0.045) if h[1] < length - stop + 0.12 else h[1])
                if h[0] < start or h[1] > length - stop:
                    print("  OPENING IN THE CORNER", id, name, [round(v, 2) for v in h[:4]], "straight", round(start, 2), round(length - stop, 2))
            row = lambda h: sum(1 for level in levels[1:-1] if (h[2] + h[3]) / 2 > level)
            marks = {start: [], length - stop: []}
            for h in holes:
                c = min(round_, 0.32 * (h[1] - h[0]), 0.32 * (h[3] - h[2]))
                for a in (0.0, 22.5, 45.0, 67.5, 90.0):
                    d, lift = c * (1 - math.cos(math.radians(a))), c * (1 - math.sin(math.radians(a)))
                    for s in (h[0] + d, h[1] - d):
                        marks.setdefault(s, [])
                for s in (h[0] - 0.04, h[0] - 0.02, h[1] + 0.02, h[1] + 0.04):
                    marks.setdefault(s, [])
            for s in sorted(marks):
                gaps, over = {}, {}
                for h in holes:
                    if h[0] - 0.021 <= s <= h[1] + 0.021:
                        over[row(h)] = (h[3] - min(round_, 0.32 * (h[1] - h[0]), 0.32 * (h[3] - h[2])), h[2])
                    if h[0] - 1e-6 <= s <= h[1] + 1e-6:
                        c = min(round_, 0.32 * (h[1] - h[0]), 0.32 * (h[3] - h[2]))
                        d = min(s - h[0], h[1] - s)
                        lift = c - math.sqrt(max(0.0, c * c - (c - d) ** 2)) if d < c else 0.0
                        if row(h) in gaps:
                            print("  TWO OPENINGS ABOVE EACH OTHER IN ONE STOREY", id, name, round(s, 2))
                        gaps[row(h)], over[row(h)] = h[2] + lift, (h[3] - lift, h[2])
                stations.append((at(s), out, gaps, over))
            if stop:
                bend = bends[j]
                o = (at(length - stop)[0] - out[0] * bend, at(length - stop)[1] - out[1] * bend)
                steps = max(2, round(math.degrees(angle) / 15))
                for m in range(1, steps):
                    a = angle * m / steps
                    side = (out[0] * math.cos(a) + u[0] * math.sin(a), out[1] * math.cos(a) + u[1] * math.sin(a))
                    stations.append(((o[0] + side[0] * bend, o[1] + side[1] * bend), side, {}, {}))
        if ring:
            solid = [j for j in range(len(stations)) if not stations[j][2] and not stations[j - 1][2]]
            best = max(solid, key=lambda j: math.dist(stations[j][0], stations[j - 1][0]))
            a, b = stations[best - 1], stations[best]
            cut = (((a[0][0] + b[0][0]) / 2, (a[0][1] + b[0][1]) / 2), a[1], {}, {})
            stations = [cut] + stations[best:] + stations[:best] + [cut]
        clean = [stations[0]]
        for s in stations[1:]:
            if math.dist(s[0], clean[-1][0]) > 0.0015:
                clean.append(s)
        joints = [min(level, y1 - 0.06) for level in levels[1:]]
        rows = len(levels) - 1
        if not any(host["holes"].values()):
            bands = [lambda g, over: (y0, y1)]
        else:
            joint = lambda m, seen: min(joints[m], seen[m + 1] - 0.3) if m + 1 in seen else joints[m]
            lap = lambda m: 0.02 if m == rows - 1 else 0.12
            def band(m):
                low = (lambda g, over: y0) if m == 0 else (lambda g, over: over[m - 1][0] if m - 1 in over else joint(m - 1, {r: o[1] for r, o in over.items()}))
                high = (lambda g, over: y1) if m == rows else (lambda g, over: g[m] if m in g else joint(m, {r: over[r][1] for r in g}) + lap(m))
                return lambda g, over: (low(g, over), high(g, over))
            bands = [band(m) for m in range(rows + 1)]
        self.part = "body"
        for m, span in enumerate(bands):
            sections = []
            for (a, b), out, gaps, over in clean:
                lo, hi = span(gaps, over)
                sections.append({"at": self._exact(bone, (a - out[0] * t / 2, (lo + hi) / 2, b - out[1] * t / 2)), "rx": n(t / 2), "ry": n(max(0.03, (hi - lo) / 2)), "exponent": 40, "rotation": self.rotation(bone, (out[0], 0.0, out[1]), (0.0, 1.0, 0.0))})
            name = id if m == 0 else "%s-lintel%s" % (id, "" if rows == 1 else "-%d" % m)
            self._both(name, bone, sw, mat, "body", sections, None, None)
        self.part = "both"

    def rhombi(self, id, bone, sw, mat, face, at, centres, half, neck=0.05, **more):
        """A string of fat upright rhombi, one above the other at the place `at` along the wall: centres (up), half sizes (across, up)."""
        w, h = half
        rows = [(c + h * t, at - max(neck, w * f), at + max(neck, w * f)) for c in centres for t, f in ((-1, 0), (-0.94, 0.12), (-0.2, 0.86), (0, 0.96), (0.2, 0.86), (0.94, 0.12), (1, 0))]
        self.relief(id, bone, sw, mat, face, "y", [r for j, r in enumerate(rows) if j == 0 or r[0] - rows[j - 1][0] > 1e-3], **more)

    def hexagons(self, id, bone, sw, mat, face, at, centres, half, neck=0.05, **more):
        """A string of tall hexagons standing on their points, one above the other: centres (up), half sizes (across, up)."""
        w, h = half
        rows = [(c + h * t, at - max(neck, w * f), at + max(neck, w * f)) for c in centres for t, f in ((-1, 0), (-0.93, 0.18), (-0.56, 0.92), (-0.45, 1), (0.45, 1), (0.56, 0.92), (0.93, 0.18), (1, 0))]
        self.relief(id, bone, sw, mat, face, "y", [r for j, r in enumerate(rows) if j == 0 or r[0] - rows[j - 1][0] > 1e-3], **more)

    def rib(self, id, bone, sw, mat, face, run, across, along, c=0.12, **more):
        """One plank or rib on a wall, `across` its width, `along` its run, both ends rounded."""
        a, b = across
        c = min(c, 0.45 * (b - a), 0.45 * (along[1] - along[0]))
        rows = [(along[0] + c * d, a + c * s, b - c * s) for d, s in ARC] + [(along[1] - c * d, a + c * s, b - c * s) for d, s in reversed(ARC)]
        self.relief(id, bone, sw, mat, face, run, rows, **more)

    def line(self, id, bone, sw, mat, corners, bend, r, steps=7, **more):
        """The one pipe of a house: straight runs between typed corners (ahead, up, left), every corner one arc of the same radius `bend`, a clean round hose."""
        knots = [corners[0]]
        for a, b, c in zip(corners, corners[1:], corners[2:]):
            u, v = unit(tuple(a[j] - b[j] for j in range(3))), unit(tuple(c[j] - b[j] for j in range(3)))
            turn = math.acos(max(-1.0, min(1.0, sum(u[j] * v[j] for j in range(3)))))
            reach = bend / math.tan(turn / 2)
            m = unit(tuple(u[j] + v[j] for j in range(3)))
            o = tuple(b[j] + m[j] * bend / math.sin(turn / 2) for j in range(3))
            p, q = (unit(tuple(b[j] + w[j] * reach - o[j] for j in range(3))) for w in (u, v))
            sweep = math.pi - turn
            for s in range(steps + 1):
                t = s / steps
                f, g = math.sin((1 - t) * sweep) / math.sin(sweep), math.sin(t * sweep) / math.sin(sweep)
                knots.append(tuple(o[j] + bend * (f * p[j] + g * q[j]) for j in range(3)))
        knots.append(corners[-1])
        knots = [k for j, k in enumerate(knots) if j == 0 or math.dist(k, knots[j - 1]) > 0.02]
        self.pipe(id, bone, sw, mat, knots, r, steps=1, **more)

    def arch(self, id, bone, sw, mat, foot, crown, half, r, n=22, axis="z", plumb=0.0, **more):
        """A hoop: half an ellipse that springs plumb from two feet at the height `foot[1]` (after a straight piece `plumb`), `half` wide to each side of `foot`, up to the height `crown`; it stands across the left axis ("z") or the ahead axis ("x")."""
        x, y, z = foot
        ends = ([(x, y, z - half)], [(x, y, z + half)]) if axis == "z" else ([(x - half, y, z)], [(x + half, y, z)])
        y += plumb
        knots = []
        for j in range(n + 1):
            a = math.pi * j / n
            c, s = -half * math.cos(a), (crown - y) * math.sin(a)
            knots.append((x, y + s, z + c) if axis == "z" else (x + c, y + s, z))
        self.pipe(id, bone, sw, mat, ends[0] + knots + ends[1] if plumb else knots, r, steps=1, **more)

    def spot(self, origin, yaw, s, w, y=0.0):
        """The site point (ahead, up, left) of a plan frame turned by `yaw` degrees about `origin` (ahead, left): `s` along, `w` across."""
        a = math.radians(yaw)
        return (origin[0] + s * math.cos(a) - w * math.sin(a), y, origin[1] + s * math.sin(a) + w * math.cos(a))

    def turned(self, id, bone, sw, mat, origin, yaw, rows, e=4, role="body", near=None):
        """A mass turned in plan: rows of (along, bottom, top, right, left) in a plan frame turned by `yaw` degrees about `origin` (ahead, left), one loft of flat super-elliptic sections."""
        a = math.radians(yaw)
        q = self.rotation(bone, (0.0, 1.0, 0.0), (-math.sin(a), 0.0, math.cos(a)))
        sections = [{"at": self.point(bone, self.spot(origin, yaw, s, (w0 + w1) / 2, (y0 + y1) / 2)), "rx": n((y1 - y0) / 2), "ry": n((w1 - w0) / 2), "exponent": e, "rotation": q} for s, y0, y1, w0, w1 in rows]
        self._both(id, bone, sw, mat, role, sections, None, None)
        corners = [self.spot(origin, yaw, r[0], w) for r in rows for w in (r[3], r[4])]
        self._keep(id, (min(c[0] for c in corners), min(r[1] for r in rows), min(c[2] for c in corners)), (max(c[0] for c in corners), max(r[2] for r in rows), max(c[2] for c in corners)), near)

    def finish(self):
        """The paint order of each view, far to near. Elevation and front: parts in the ground first, then terrain forced behind (`back`), then everything by its nearest face, terrain included, so the ground in front of a part hides what lies below its line and a skin (lawn, paving, water) follows the soil it lies on. Plan: the land by area, then the rest by its top."""
        size = lambda i: -sum(self.box[i][1][j] - self.box[i][0][j] for j in range(3))
        keys = {"e": lambda i: -self.box[i][0][2], "f": lambda i: self.box[i][1][0], "p": lambda i: self.box[i][1][1]}
        soil = [i for i in self.terrain if "soil" in i]
        over = lambda i, s: all(self.box[i][0][j] < self.box[s][1][j] and self.box[s][0][j] < self.box[i][1][j] for j in (0, 2))
        for view in "efp":
            depth = lambda i: keys[view](i) + self.near[i].get(view, 0.0)
            if view == "p":
                land = lambda i: i in self.terrain and "water" not in i
                area = lambda i: (self.box[i][1][0] - self.box[i][0][0]) * (self.box[i][1][2] - self.box[i][0][2])
                order = sorted(self.box, key=lambda i: (0, -round(area(i), 1), round(keys[view](i), 3)) if land(i) else (1, round(depth(i), 3), size(i)))
            else:
                skin = lambda i: i in self.terrain and i not in soil
                base = lambda i: max([depth(i)] + [depth(s) for s in soil if over(i, s)]) if skin(i) else depth(i)
                group = lambda i: 0 if i in self.under else 1 if i in self.back.get(view, ()) else 2
                order = sorted(self.box, key=lambda i: (group(i), round(base(i), 3), skin(i), round(depth(i), 3), size(i)))
            self.paint(view, *order)

    def publish(self, essence, proportions, notes, omitted):
        self.under.update(i for i in self.sunk if i in self.box)
        self._open()
        self.finish()
        print("  low parts", sorted(i for i, b in self.box.items() if i not in self.terrain and i not in self.under and b[0][1] < -0.2))
        for name, body in (("body", [b for i, b in self.box.items() if i not in self.terrain]), ("drawn", list(self.box.values()))):
            print("  %s bounds (ahead, up, left)" % name, [round(min(b[0][j] for b in body), 2) for j in range(3)], [round(max(b[1][j] for b in body), 2) for j in range(3)])
        count = len(self.solids)
        FULL.setdefault(self.slug, count)
        print("  solids %d = %d %% of 1:50, ceiling %d %%%s" % (count, round(100 * count / FULL[self.slug]), 100 * CEILING[self.i], " CEILING!" if count > CEILING[self.i] * FULL[self.slug] else ""), "drawn", len(self.box))
        decisions = dict(essence=text(*essence), proportions=text(*proportions), simplified=text(*notes[self.i]), omitted=text(*omitted[self.i]))
        self.write(decisions, decisions, text(*essence), created="2026-12-28")
        path = engine.rendition(self.slug, "goofy")[1]
        with open(path, encoding="utf8") as file:
            document = json.load(file)
        document["rendition"]["provenance"]["notes"] = text(*essence)
        with open(path, "w", encoding="utf8") as file:
            file.write(dump(document))
