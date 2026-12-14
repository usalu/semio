"""🏠 Bench of the goofy houses: every part is typed ONCE in site metres (ahead, up, left) as a round body (a soap-bar `pillow`, a `bar` hose, a `bead` ball, a bent `pipe`) and stands as that solid in `volumes[scale]` and as one `loft` shape in the three views of `representations[scale]`, so the drawing is the projection of the body in every pose.

Nothing is derived from the realistic house or from another style: every number comes from the per-house script beside this file. `finish()` states the paint order of each view far to near from the nearest face of each part, with hand-set `near` offsets.

Usage in a script: `k = House("garden-veranda-house", 50)`, parts, `k.publish(story_en, story_de, per_scale_notes)`.
See ./c_kit.py, ./board.py and ../🎚️goofy-scale-rules.md
"""
import json
import math
import os

from board import CATALOG, cross, dump, n, text, unit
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
        self.finish()
        print("  low parts", sorted(i for i, b in self.box.items() if i not in self.terrain and i not in self.under and b[0][1] < -0.2))
        for name, body in (("body", [b for i, b in self.box.items() if i not in self.terrain]), ("drawn", list(self.box.values()))):
            print("  %s bounds (ahead, up, left)" % name, [round(min(b[0][j] for b in body), 2) for j in range(3)], [round(max(b[1][j] for b in body), 2) for j in range(3)])
        count = len(self.box)
        FULL.setdefault(self.slug, count)
        print("  parts %d = %d %% of 1:50, ceiling %d %%%s" % (count, round(100 * count / FULL[self.slug]), 100 * CEILING[self.i], " CEILING!" if count > CEILING[self.i] * FULL[self.slug] else ""))
        decisions = dict(essence=text(*essence), proportions=text(*proportions), simplified=text(*notes[self.i]), omitted=text(*omitted[self.i]))
        self.write(decisions, decisions, text(*essence), created="2026-12-12")
        path = os.path.join(CATALOG, self.slug, "🎭️styles", "goofy", "🔣️.json")
        with open(path, encoding="utf8") as file:
            document = json.load(file)
        document["rendition"]["provenance"]["notes"] = text(*essence)
        with open(path, "w", encoding="utf8") as file:
            file.write(dump(document))
