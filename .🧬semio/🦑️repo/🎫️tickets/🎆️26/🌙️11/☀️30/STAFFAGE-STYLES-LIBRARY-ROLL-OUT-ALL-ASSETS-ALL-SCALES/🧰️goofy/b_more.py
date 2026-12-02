"""🎈 Bench extras of the goofy worker b on top of `board.py`: a `Fig` whose hand-placed numbers are standing metres (a rig that rests with its root at the origin is lifted by `lift`, so the soles are typed at y = 0) and parts that are typed once and stand as one loft in the body and in the three views (`lump`, `own_lump`, `own_orb`, `own_pill`, `rope`).

Nothing here derives a form: every number comes from the per-asset script beside this file.
See ./board.py and ../🎚️goofy-scale-rules.md
"""
import json
import math
import os

from board import CATALOG, LIMB, SCALES, X, Y, Z, Figure, cross, dump, n, text, turned, unit  # noqa: F401

RING = ((-0.985, 0.17), (-0.9, 0.436), (-0.7, 0.714), (-0.38, 0.925), (0.0, 1.0), (0.38, 0.925), (0.7, 0.714), (0.9, 0.436), (0.985, 0.17))


class Fig(Figure):
    def __init__(self, slug, scale, lift=0.0, pen=None):
        super().__init__(slug, scale, pen)
        self.lift = lift

    def frame(self, bone):
        o, u, v, w = super().frame(bone)
        return (o[0], o[1] + self.lift, o[2]), u, v, w

    def local(self, bone, p):
        return super().local(bone, (p[0], p[1] - self.lift))

    def _both(self, id, bone, sw, mat, sections, role, weights, views):
        extra = {"weights": weights} if weights else {}
        self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True, **extra})
        for view in views:
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections, **extra}, sw, role)

    def lump(self, id, bone, sw, mat, along, rows, exponent=2, cz=0.0, role="body", weights=None, views="efp"):
        """A stack of flat round sections in space, the body and the drawing alike: along "y" the rows are (up, centre ahead, radius ahead, radius left), along "x" (ahead, centre up, radius up, radius left), along "z" (left, centre ahead, centre up, radius ahead, radius up)."""
        xs, ys = {"y": (X, Z), "x": (Y, Z), "z": (X, Y)}[along]
        q = self.rotation(bone, xs, ys)
        sections = []
        for row in rows:
            if along == "z":
                a, c, h, r1, r2 = row
                p = (c, h, a)
            else:
                a, c, r1, r2 = row
                p = (c, a, cz) if along == "y" else (a, c, cz)
            sections.append({"at": self.point(bone, p), "rx": r1, "ry": r2, **({"exponent": exponent} if exponent != 2 else {}), "rotation": q})
        self._both(id, bone, sw, mat, sections, role, weights, views)

    def worb(self, id, bone, sw, mat, c, r, role="body", turn=None, views="efp", weights=None):
        """A ball in space (centre and radii ahead, up, left, optionally turned about a world axis): an ellipsoid of the body and one loft through nine of its level sections for the views, so it stays the same ball on a bone that turns."""
        self.ball(id, bone, sw, mat, c, r, role=role, turn=turn, weights=weights)
        xs, ys = (X, Y) if turn is None else (turned(X, *turn), turned(Y, *turn))
        q = self.rotation(bone, xs, cross(xs, ys))
        sections = [{"at": self.point(bone, tuple(c[i] + ys[i] * r[1] * a for i in range(3))), "rx": n(r[0] * s), "ry": n(r[2] * s), "rotation": q} for a, s in RING]
        extra = {"weights": weights} if weights else {}
        for view in views:
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections, **extra}, sw, role)

    def order(self, view, *ids):
        """Paints the named parts of a view far to near; a part the scale does not have is skipped, so one list serves the four scales."""
        self.paint(view, *[id for id in ids if (view, id) in self.flat])

    def write_body(self, body_decisions):
        """Writes the 3D body alone, for a scale at which the asset has no drawing (the rendition file must exist already)."""
        path = os.path.join(CATALOG, self.slug, "🎭️styles", "goofy", "🔣️.json")
        with open(path, encoding="utf8") as file:
            document = json.load(file)
        volumes = document["rendition"]["volumes"]
        volumes[self.scale] = {"status": "authored", "denominator": int(self.scale), "body": self.solids, **({} if self.pen is None else {"outlineMm": round(self.pen * 2.5, 4)}), "decisions": body_decisions}
        document["rendition"]["volumes"] = {scale: volumes[scale] for scale in SCALES if scale in volumes}
        with open(path, "w", encoding="utf8") as file:
            file.write(dump(document))
        print(self.asset, "1:" + self.scale, "body only,", len(self.solids), "solids")

    def own_lump(self, id, bone, sw, mat, rows, w=0.0, exponent=2, role="body", views="efp"):
        """A stack along its bone in the frame of the bone: rows of (along, normal, half depth, half width)."""
        sections = [{"at": [n(a), n(v), n(w)], "rx": rv, "ry": rw, **({"exponent": exponent} if exponent != 2 else {}), "rotation": LIMB} for a, v, rv, rw in rows]
        self._both(id, bone, sw, mat, sections, role, None, views)

    def own_orb(self, id, bone, sw, mat, t, r, role="body", views="efp", repeat=None):
        """A ball in the frame of its bone (radii along the bone, its normal, sideways): an ellipsoid of the body and one loft through nine of its sections for the views."""
        self.own_ball(id, bone, sw, mat, [n(x) for x in t], [n(x) for x in r], role=role, repeat=repeat)
        sections = [{"at": [n(t[0] + r[0] * a), n(t[1]), n(t[2])], "rx": n(r[1] * s), "ry": n(r[2] * s), "rotation": LIMB} for a, s in RING]
        for view in views:
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, role)

    def own_pill(self, id, bone, sw, mat, p, q, r0, r1=None, role="body", views="efp"):
        """A hose between two points in the frame of its bone: a capsule of the body and one loft with round ends for the views."""
        r1 = r0 if r1 is None else r1
        self.own_hose(id, bone, sw, mat, [n(x) for x in p], [n(x) for x in q], r0, r1, role=role)
        length = math.sqrt(sum((q[i] - p[i]) ** 2 for i in range(3)))
        d = [(q[i] - p[i]) / length for i in range(3)]
        at = lambda t: [n(p[i] + d[i] * t) for i in range(3)]
        sections = [{"at": at(t), "rx": n(r), "ry": n(r)} for t, r in ((-0.92 * r0, 0.39 * r0), (-0.6 * r0, 0.8 * r0), (0.0, r0), (length, r1), (length + 0.6 * r1, 0.8 * r1), (length + 0.92 * r1, 0.39 * r1))]
        for view in views:
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, role)

    def wpill(self, id, bone, sw, mat, p, q, r0, r1=None, role="body", views="efp"):
        """A hose between two points in space: a capsule of the body and one loft with round ends for the views, so it stays the same hose on a bone that turns."""
        r1 = r0 if r1 is None else r1
        self.hose(id, bone, sw, mat, p, q, r0, r1, role=role)
        length = math.sqrt(sum((q[i] - p[i]) ** 2 for i in range(3)))
        d = [(q[i] - p[i]) / length for i in range(3)]
        at = lambda t: self.point(bone, tuple(p[i] + d[i] * t for i in range(3)))
        sections = [{"at": at(t), "rx": n(r), "ry": n(r)} for t, r in ((-0.92 * r0, 0.39 * r0), (-0.6 * r0, 0.8 * r0), (0.0, r0), (length, r1), (length + 0.6 * r1, 0.8 * r1), (length + 0.92 * r1, 0.39 * r1))]
        for view in views:
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, role)

    def rope(self, id, bone, sw, mat, points, role="body", sagittal=False, views="efp"):
        """A loft along a free path in space of (ahead, up, left, rx, ry), the body and the drawing alike; `sagittal` keeps ry along left."""
        sections = []
        for i, p in enumerate(points):
            section = {"at": self.point(bone, p[:3]), "rx": p[3], "ry": p[4]}
            if sagittal:
                a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
                t = unit((c[0] - a[0], c[1] - a[1], 0.0))
                section["rotation"] = self.rotation(bone, cross(Z, t), Z)
            sections.append(section)
        self._both(id, bone, sw, mat, sections, role, None, views)
