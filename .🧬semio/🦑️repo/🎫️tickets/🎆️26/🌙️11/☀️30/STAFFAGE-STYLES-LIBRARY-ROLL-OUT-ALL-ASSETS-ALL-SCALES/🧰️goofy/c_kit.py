"""🎈 Bench of goofy worker c for figures that move a lot (riders, dancers, sitters): every part is typed ONCE as a round body in space and stands as that solid in `volumes[scale]` and as one `loft` shape in the three views of `representations[scale]`, so the drawing is the projection of the body in every pose and clip instant (a flat ellipse on a leg lifted backwards would be seen edge-on).

Nothing is derived from the realistic asset or from another style: every number comes from the per-asset script beside this file. `Kit` extends the `Figure` of `board.py`; `finish()` states the paint order of each view far to near from the place of each part at rest, with hand-set `near` offsets where a part must paint over a nearer one.

Usage in a script: `k = Kit("👤️humans/dancer", 50)`, parts, `k.finish(...)`, `k.write(decisions_2d, decisions_3d, notes)`.
See ./board.py, ../🎚️goofy-scale-rules.md
"""
import math

from board import LIMB, X, Y, Z, Figure, cross, dot, n, text, unit  # noqa: F401

RIM = (-0.98, -0.87, -0.67, -0.36, 0.0, 0.36, 0.67, 0.87, 0.98)
AXIS = {"x": (X, Y, Z, 0, 1, 2), "y": (Y, X, Z, 1, 0, 2), "z": (Z, X, Y, 2, 0, 1)}


class Kit(Figure):
    def __init__(self, slug, scale, pen=None):
        super().__init__(slug, scale, pen)
        self.centre = {}
        self.near = {}

    def world(self, bone, p):
        o, u, v, w = self.frame(bone)
        return tuple(o[i] + u[i] * p[0] + v[i] * p[1] + w[i] * p[2] for i in range(3))

    def _both(self, id, bone, sw, mat, role, sections, centre, near, weights=None, solid=True):
        if solid:
            self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True, **({"weights": weights} if weights else {})})
        for view in "efp":
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections, **({"weights": weights} if weights else {})}, sw, role)
        self.centre[id] = centre
        self.near[id] = near or {}

    def egg(self, id, bone, sw, mat, along, rows, exponent=2, cz=0.0, role="body", near=None, weights=None):
        """A stack of round sections in space: along "y" the rows are (up, centre ahead, radius ahead, radius left), along "x" (ahead, centre up, radius up, radius left), along "z" (left, centre ahead, radius ahead, radius up)."""
        axis, xs, ys, ia, ib, ic = AXIS[along]
        q = self.rotation(bone, xs, ys)
        sections, points = [], []
        for a, c, r1, r2 in rows:
            p = [0.0, 0.0, 0.0]
            p[ia], p[ib], p[ic] = a, c, cz
            points.append(p)
            sections.append({"at": self.point(bone, p), "rx": n(r1), "ry": n(r2), **({"exponent": exponent} if exponent != 2 else {}), "rotation": q})
        mid = tuple(sum(p[i] for p in points) / len(points) for i in range(3))
        self._both(id, bone, sw, mat, role, sections, mid, near, weights)

    def bead(self, id, bone, sw, mat, c, r, along="y", role="body", near=None, weights=None):
        """A ball in space (centre and radii ahead, up, left): an ellipsoid of the body, drawn as a loft of nine round sections along one world axis."""
        self.ball(id, bone, sw, mat, c, r, role=role, weights=weights)
        axis, xs, ys, ia, ib, ic = AXIS[along]
        q = self.rotation(bone, xs, ys)
        sections = []
        for t in RIM:
            p = list(c)
            p[ia] = c[ia] + r[ia] * t
            s = math.sqrt(1 - t * t)
            sections.append({"at": self.point(bone, p), "rx": n(r[ib] * s), "ry": n(r[ic] * s), "rotation": q})
        self._both(id, bone, sw, mat, role, sections, tuple(c), near, weights, solid=False)

    def rope(self, id, bone, sw, mat, p, q, r0, r1=None, role="body", near=None, weights=None):
        """A hose between two points in space: a capsule of the body, drawn as a loft with rounded ends."""
        r1 = r0 if r1 is None else r1
        self.hose(id, bone, sw, mat, p, q, r0, r1, role=role, weights=weights)
        length = math.sqrt(sum((q[i] - p[i]) ** 2 for i in range(3)))
        d = tuple((q[i] - p[i]) / length for i in range(3))
        at = lambda t: self.point(bone, tuple(p[i] + d[i] * t for i in range(3)))
        sections = [{"at": at(t), "rx": n(r * s), "ry": n(r * s)} for t, r, s in ((-0.85 * r0, r0, 0.5), (-0.5 * r0, r0, 0.85), (0, r0, 1), (length, r1, 1), (length + 0.5 * r1, r1, 0.85), (length + 0.85 * r1, r1, 0.5))]
        self._both(id, bone, sw, mat, role, sections, tuple((p[i] + q[i]) / 2 for i in range(3)), near, weights, solid=False)

    def bend(self, id, bone, sw, mat, points, role="body", near=None, sagittal=True):
        """A hose along a bent path in space of (ahead, up, left, radius): one loft, body and drawing."""
        sections = []
        for i, p in enumerate(points):
            section = {"at": self.point(bone, p[:3]), "rx": n(p[3]), "ry": n(p[3])}
            if sagittal:
                a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
                t = unit((c[0] - a[0], c[1] - a[1], 0.0))
                section["rotation"] = self.rotation(bone, cross(Z, t), Z)
            sections.append(section)
        mid = tuple(sum(p[i] for p in points) / len(points) for i in range(3))
        self._both(id, bone, sw, mat, role, sections, mid, near)

    def own_bend(self, id, bone, sw, mat, points, role="body", near=None):
        """A hose along a bent path of (along, normal, lateral, radius) in the frame of its bone."""
        self.bend(id, bone, sw, mat, [(*self.world(bone, p[:3]), p[3]) for p in points], role=role, near=near, sagittal=False)

    def noodle(self, id, bone, sw, mat, a0, a1, r, w0=0.0, w1=0.0, v=0.0, role="body", near=None):
        """A hose along its bone (from a0 to a1, drifting sideways from w0 to w1): a capsule of the body and one loft."""
        self.limb(id, bone, sw, mat, a0, a1, r, w0=w0, w1=w1, v=v, role=role)
        self.centre[id] = self.world(bone, ((a0 + a1) / 2, v, (w0 + w1) / 2))
        self.near[id] = near or {}

    def own(self, id, bone, sw, mat, rows, w=0.0, role="body", near=None, exponent=2):
        """A stack of round sections along its bone: rows of (along, normal, half depth, half width) in the frame of the bone."""
        sections = [{"at": [n(a), n(v), n(w)], "rx": n(rv), "ry": n(rw), **({"exponent": exponent} if exponent != 2 else {}), "rotation": LIMB} for a, v, rv, rw in rows]
        mid = self.world(bone, (sum(r[0] for r in rows) / len(rows), sum(r[1] for r in rows) / len(rows), w))
        self._both(id, bone, sw, mat, role, sections, mid, near)

    def own_rope(self, id, bone, sw, mat, p, q, r, role="body", near=None):
        """A hose between two points of the frame of its bone (along, normal, lateral)."""
        self.rope(id, bone, sw, mat, self.world(bone, p), self.world(bone, q), r, role=role, near=near)

    def own_bead(self, id, bone, sw, mat, c, r, role="body", near=None):
        """A ball in the frame of its bone: centre and radii (along, normal, lateral)."""
        self.own_ball(id, bone, sw, mat, [n(x) for x in c], [n(x) for x in r], role=role)
        sections = [{"at": [n(c[0] + r[0] * t), n(c[1]), n(c[2])], "rx": n(r[1] * math.sqrt(1 - t * t)), "ry": n(r[2] * math.sqrt(1 - t * t)), "rotation": LIMB} for t in RIM]
        self._both(id, bone, sw, mat, role, sections, self.world(bone, c), near, solid=False)

    def wheel(self, id, bone, sw, mat, c, rx, ry, half, role="body", near=None):
        """A fat disc about the lateral axis in space (centre, radius ahead, radius up, half thickness): one loft with rounded shoulders."""
        q = self.rotation(bone, X, Y)
        sections = [{"at": self.point(bone, (c[0], c[1], c[2] + half * t)), "rx": n(rx * s), "ry": n(ry * s), "rotation": q} for t, s in ((-1, 0.8), (-0.6, 0.95), (-0.2, 1), (0.2, 1), (0.6, 0.95), (1, 0.8))]
        self._both(id, bone, sw, mat, role, sections, tuple(c), near)

    def finish(self):
        for view, axis, sign in (("e", 2, -1), ("f", 0, 1), ("p", 1, 1)):
            order = sorted(self.centre, key=lambda i: sign * self.centre[i][axis] + self.near[i].get(view, 0.0))
            self.paint(view, *order)
