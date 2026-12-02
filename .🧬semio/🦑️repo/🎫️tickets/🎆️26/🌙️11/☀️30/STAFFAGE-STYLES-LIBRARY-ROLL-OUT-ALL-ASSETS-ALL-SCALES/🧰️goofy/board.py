"""🤡 Drawing board and modelling bench of the goofy roll-out: a `Figure` takes hand-placed parts in rest-pose metres (ahead, up, left), carries them into the frame of their bone and writes ONE scale (2D `representations[scale]` and 3D `volumes[scale]`) of `🗂️catalog/<category>/<slug>/🎭️styles/goofy/🔣️.json`, leaving every other scale of the file as it is.

Nothing is derived from the realistic asset or from another style: every number comes from the per-asset script (`<slug>.py` beside this file). A part that is a ball or a hose in space is typed once (`orb`, `slab`, `pill`, `limb`, `rope`, `pad`, `skin`) and stands as an ellipsoid or capsule in the body and as its three projections in the drawing, so the 3D silhouettes equal the 2D views; flat blobs (`blob`, `ell`, `cap`) and free solids (`ball`, `hose`, `stack`, `path`, `lathe`) are typed per view or per solid. `paint(view, ids…)` states the paint order of a view, far to near.

Usage in a script: `f = Figure("👤️humans/standing-adult", 100)`, parts, `f.paint("e", …)`, `f.write(decisions_2d, decisions_3d)`; frames come from `frames.ts` (run on demand).
See ../🎚️goofy-scale-rules.md
"""
import json
import math
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "../../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
GENERATED = os.path.normpath(os.path.join(HERE, "../🗑️generated/goofy"))
TONE = {"cherry": 0.45, "sunflower": 0.85, "sky": 0.7, "grass": 0.6, "cream": 0.95, "ink": 0.1, "shade": 0.4}
LIMB = [0.5, 0.5, 0.5, 0.5]
VIEW = {"e": "elevation", "f": "front", "p": "plan"}
AXES = {"e": (0, 1), "f": (2, 1), "p": (0, 2)}
X, Y, Z = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)
SCALES = ("50", "100", "200", "500")


def n(x, digits=4):
    return round(x + 0.0, digits)


def text(en, de):
    return {"en": en, "de": de}


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    length = math.sqrt(dot(v, v))
    return (v[0] / length, v[1] / length, v[2] / length)


def turned(v, axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    k = cross(axis, v)
    d = dot(axis, v) * (1 - c)
    return tuple(v[i] * c + k[i] * s + axis[i] * d for i in range(3))


def quaternion(columns):
    (a, d, g), (b, e, h), (c, f, i) = columns
    t = a + e + i
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = ((f - h) / s, (g - c) / s, (b - d) / s, s / 4)
    elif a > e and a > i:
        s = math.sqrt(1 + a - e - i) * 2
        q = (s / 4, (b + d) / s, (g + c) / s, (f - h) / s)
    elif e > i:
        s = math.sqrt(1 + e - a - i) * 2
        q = ((b + d) / s, s / 4, (f + h) / s, (g - c) / s)
    else:
        s = math.sqrt(1 + i - a - e) * 2
        q = ((g + c) / s, (f + h) / s, s / 4, (b - d) / s)
    length = math.sqrt(sum(x * x for x in q))
    return [n(q[0] / length, 6), n(q[1] / length, 6), n(q[2] / length, 6), n(-q[3] / length, 6)]


def spline(points, closed, k):
    count = len(points)
    at = (lambda i: points[i % count]) if closed else (lambda i: points[min(max(i, 0), count - 1)])
    d = "M%s %s" % (n(points[0][0]), n(points[0][1]))
    for i in range(count if closed else count - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        c1 = (p1[0] + (p2[0] - p0[0]) * k, p1[1] + (p2[1] - p0[1]) * k)
        c2 = (p2[0] - (p3[0] - p1[0]) * k, p2[1] - (p3[1] - p1[1]) * k)
        d += " C%s %s %s %s %s %s" % (n(c1[0]), n(c1[1]), n(c2[0]), n(c2[1]), n(p2[0]), n(p2[1]))
    return d + (" Z" if closed else "")


def tube(a0, a1, r, v=0.0, w=0.0, rw=None):
    """Loft sections of a hose along the bone with rounded ends."""
    rw = r if rw is None else rw
    return [{"at": [n(a), n(v), n(w)], "rx": n(r * s), "ry": n(rw * s), "rotation": LIMB} for a, s in ((a0 - 0.85 * r, 0.5), (a0 - 0.5 * r, 0.85), (a0, 1), (a1, 1), (a1 + 0.5 * r, 0.85), (a1 + 0.85 * r, 0.5))]


def slant(a0, a1, r, w0, w1):
    """Loft sections of a hose along the bone that drifts sideways from w0 to w1."""
    return [{"at": [n(a), 0.0, n(w)], "rx": n(r * s), "ry": n(r * s), "rotation": LIMB} for a, w, s in ((a0 - 0.85 * r, w0, 0.5), (a0 - 0.5 * r, w0, 0.85), (a0, w0, 1), (a1, w1, 1), (a1 + 0.5 * r, w1, 0.85), (a1 + 0.85 * r, w1, 0.5))]


def bulb(rows, w=0.0):
    """Loft sections (along, v, half depth, half width) along the bone."""
    return [{"at": [n(a), n(v), n(w)], "rx": n(rv), "ry": n(rw), "rotation": LIMB} for a, v, rv, rw in rows]


def lumpy(cx, cy, rx, ry, bumps, phase, dent=0.1):
    """Points of a lumpy ellipse outline."""
    return [(cx + rx * (1 - dent * (i % 2)) * math.cos(math.radians(phase + i * 180 / bumps)), cy + ry * (1 - dent * (i % 2)) * math.sin(math.radians(phase + i * 180 / bumps))) for i in range(2 * bumps)]


def frames_of(slug):
    path = os.path.join(GENERATED, "frames", slug.split("/")[-1] + ".json")
    if not os.path.exists(path):
        subprocess.run(["repo", "capacity", "run", "--memory=1500", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", os.path.join(HERE, "frames.ts"), slug], check=True)
    with open(path, encoding="utf8") as file:
        return json.load(file)


class Figure:
    def __init__(self, slug, scale, pen=None):
        self.slug, self.scale, self.pen = slug, str(scale), pen
        self.data = frames_of(slug)
        self.asset = self.data["id"]
        self.bones = self.data["bones"]
        self.flat = {}
        self.geometry = {"elevation": [], "front": [], "plan": []}
        self.solids = []

    # frames
    def local(self, bone, p):
        a, b, c, d, e, f = self.bones[bone]["affine"]
        det = a * d - b * c
        x, y = p[0] - e, p[1] - f
        return ((d * x - c * y) / det, (a * y - b * x) / det)

    def angle(self, bone):
        a, b = self.bones[bone]["affine"][:2]
        return math.degrees(math.atan2(b, a))

    def place(self, view, bone, points):
        return [self.local(bone, p) for p in points] if view == "e" else points

    def frame(self, bone):
        b = self.bones[bone]
        vec = lambda v: (v["x"], v["y"], v["z"]) if isinstance(v, dict) else tuple(v)
        return vec(b["o"]), vec(b["u"]), vec(b["v"]), vec(b["w"])

    def point(self, bone, p):
        o, u, v, w = self.frame(bone)
        d = (p[0] - o[0], p[1] - o[1], p[2] - o[2])
        return [n(dot(d, u)), n(dot(d, v)), n(dot(d, w))]

    def direction(self, bone, d):
        _, u, v, w = self.frame(bone)
        return (dot(d, u), dot(d, v), dot(d, w))

    def rotation(self, bone, xs, ys):
        return quaternion([self.direction(bone, a) for a in (xs, ys, cross(xs, ys))])

    # drawing: every definer registers a shape of a view under its id; paint() states the order
    def _flat(self, view, shape, sw, role):
        self.flat[(view, shape["id"])] = (shape, sw, role)

    def blob(self, view, id, bone, sw, points, k=1 / 6, role="body"):
        self._flat(view, {"id": id, "bone": bone, "kind": "path", "d": spline(self.place(view, bone, points), True, k)}, sw, role)

    def ell(self, view, id, bone, sw, cx, cy, rx, ry, rot=0.0, role="body"):
        (x, y), = self.place(view, bone, [(cx, cy)])
        shape = {"id": id, "bone": bone, "kind": "ellipse", "cx": n(x), "cy": n(y), "rx": n(rx), "ry": n(ry)}
        angle = rot - (self.angle(bone) if view == "e" else 0)
        if abs(rx - ry) > 1e-9 and abs(angle) > 1e-9:
            shape["rotationDeg"] = n(angle)
        self._flat(view, shape, sw, role)

    def cap(self, view, id, bone, sw, p, q, r0, r1=None, role="body"):
        (x0, y0), (x1, y1) = self.place(view, bone, [p, q])
        self._flat(view, {"id": id, "bone": bone, "kind": "capsule", "x0": n(x0), "y0": n(y0), "x1": n(x1), "y1": n(y1), "r0": n(r0), "r1": n(r0 if r1 is None else r1)}, sw, role)

    def loft(self, id, bone, sw, sections, role="body"):
        for view in "efp":
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, role)

    def paint(self, view, *ids):
        shapes = self.geometry[VIEW[view]]
        for id in ids:
            shape, sw, role = self.flat[(view, id)]
            head = {"id": id, "bone": shape["bone"], "role": role, "z": len(shapes) + 1, "filled": True, "tone": TONE[sw], "swatch": sw}
            shapes.append({**head, **({} if self.pen is None else {"penMm": self.pen}), **{k: v for k, v in shape.items() if k not in ("id", "bone")}})

    # body
    def solid(self, id, kind, bone, sw, mat, role, fields):
        self.solids.append({"id": id, "kind": kind, "bone": bone, "material": mat, "role": role, "tone": TONE[sw], "swatch": sw, **fields})

    def ball(self, id, bone, sw, mat, c, r, role="body", turn=None, axes=None, repeat=None, weights=None):
        """An ellipsoid with its radii along ahead, up, left, optionally turned about a world axis or laid along two own axes in space."""
        xs, ys = X, Y
        if turn is not None:
            xs, ys = turned(X, *turn), turned(Y, *turn)
        if axes is not None:
            xs = unit(axes[0])
            ys = unit(tuple(axes[1][i] - dot(axes[1], xs) * xs[i] for i in range(3)))
        q = self.rotation(bone, xs, ys)
        transform = {"translation": self.point(bone, c)}
        if abs(q[3]) < 0.999999:
            transform["rotation"] = q
        self.solid(id, "ellipsoid", bone, sw, mat, role, {"radii": [n(x) for x in r], "transform": transform, **({"repeat": repeat} if repeat else {}), **({"weights": weights} if weights else {})})

    def hose(self, id, bone, sw, mat, p, q, r0, r1=None, role="body", weights=None):
        """A capsule between two points in space."""
        self.solid(id, "capsule", bone, sw, mat, role, {"p0": self.point(bone, p), "p1": self.point(bone, q), "r0": r0, "r1": r0 if r1 is None else r1, **({"weights": weights} if weights else {})})

    def own_hose(self, id, bone, sw, mat, p0, p1, r0, r1=None, role="body"):
        """A capsule in the frame of its bone."""
        self.solid(id, "capsule", bone, sw, mat, role, {"p0": p0, "p1": p1, "r0": r0, "r1": r0 if r1 is None else r1})

    def own_ball(self, id, bone, sw, mat, t, r, role="body", repeat=None):
        """An ellipsoid in the frame of its bone."""
        self.solid(id, "ellipsoid", bone, sw, mat, role, {"radii": r, "transform": {"translation": t}, **({"repeat": repeat} if repeat else {})})

    def stack(self, id, bone, sw, mat, along, rows, exponent=2, cz=0.0, role="body", weights=None):
        """A loft of flat sections: along "y" the rows are (up, centre ahead, radius ahead, radius left), along "x" (ahead, centre up, radius up, radius left)."""
        xs, ys = (X, Z) if along == "y" else (Y, Z)
        q = self.rotation(bone, xs, ys)
        sections = []
        for a, c, r1, r2 in rows:
            p = (c, a, cz) if along == "y" else (a, c, cz)
            sections.append({"at": self.point(bone, p), "rx": r1, "ry": r2, **({"exponent": exponent} if exponent != 2 else {}), "rotation": q})
        self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True, **({"weights": weights} if weights else {})})

    def path(self, id, bone, sw, mat, points, role="body", sagittal=False):
        """A loft along a free path of (ahead, up, left, rx, ry); on a `sagittal` path every section keeps ry along left, so the skin does not twist."""
        sections = []
        for i, p in enumerate(points):
            section = {"at": self.point(bone, p[:3]), "rx": p[3], "ry": p[4]}
            if sagittal:
                a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
                t = unit((c[0] - a[0], c[1] - a[1], 0.0))
                section["rotation"] = self.rotation(bone, cross(Z, t), Z)
            sections.append(section)
        self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True})

    def lathe(self, id, bone, sw, mat, origin, axis, profile, scale=None, role="body", repeat=None):
        """A profile of (axial, radial) revolved about an axis through a point in space."""
        self.solid(id, "revolve", bone, sw, mat, role, {"profile": [[a, r] for a, r in profile], "axis": [n(x) for x in self.direction(bone, axis)], "origin": self.point(bone, origin), **({"transform": {"scale": scale}} if scale else {}), **({"repeat": repeat} if repeat else {})})

    # one part in space: the solid and its three projections
    def orb(self, id, bone, sw, mat, c, r, role="body", views="efp", weights=None, turn=None):
        """A ball in space (centre and radii ahead, up, left): an ellipsoid of the body and an ellipse in each named view."""
        self.ball(id, bone, sw, mat, c, r, role=role, weights=weights, turn=turn)
        for view in views:
            i, j = AXES[view]
            self.ell(view, id, bone, sw, c[i], c[j], r[i], r[j], role=role)

    def slab(self, id, bone, sw, mat, c, r, tilt, role="body", views="efp"):
        """A ball in space tipped by `tilt` degrees in the side plane (nose up positive; radii along its own length, thickness, left): an ellipsoid of the body, a turned ellipse in the elevation and the upright ellipses it casts in front and plan."""
        self.ball(id, bone, sw, mat, c, r, role=role, turn=(Z, tilt))
        s, k = math.sin(math.radians(tilt)), math.cos(math.radians(tilt))
        if "e" in views:
            self.ell("e", id, bone, sw, c[0], c[1], r[0], r[1], rot=tilt, role=role)
        if "f" in views:
            self.ell("f", id, bone, sw, c[2], c[1], r[2], math.hypot(r[0] * s, r[1] * k), role=role)
        if "p" in views:
            self.ell("p", id, bone, sw, c[0], c[2], math.hypot(r[0] * k, r[1] * s), r[2], role=role)

    def pill(self, id, bone, sw, mat, p, q, r0, r1=None, role="body", views="efp", weights=None):
        """A hose between two points in space: a capsule of the body and a capsule (or a disc, seen end-on) in each named view."""
        r1 = r0 if r1 is None else r1
        self.hose(id, bone, sw, mat, p, q, r0, r1, role=role, weights=weights)
        for view in views:
            i, j = AXES[view]
            if math.hypot(q[i] - p[i], q[j] - p[j]) < 1e-6:
                big = p if r0 >= r1 else q
                self.ell(view, id, bone, sw, big[i], big[j], max(r0, r1), max(r0, r1), role=role)
            else:
                self.cap(view, id, bone, sw, (p[i], p[j]), (q[i], q[j]), r0, r1, role=role)

    def rope(self, id, bone, sw, mat, points, role="body", sagittal=True):
        """A bent hose along a free path of (ahead, up, left, rx, ry): a loft of the body and the same sections as one loft shape for the three views."""
        self.path(id, bone, sw, mat, points, role=role, sagittal=sagittal)
        self.loft(id, bone, sw, self.solids[-1]["sections"], role=role)

    def pad(self, id, bone, sw, mat, rows, w=0.0, role="body"):
        """A cushion along its bone, rows of (along, v, half depth, half width) in the frame of the bone: one loft of the body and the same sections as one loft shape for the three views, so a lid that swings on its bone is right in every view and pose."""
        sections = bulb(rows, w=w)
        self.solid(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True})
        self.loft(id, bone, sw, sections, role=role)

    def skin(self, id, bone, sw, mat, along, rows, exponent=2, cz=0.0, role="body", weights=None):
        """A stack of flat sections (see `stack`) that is also the loft shape of the three views, with the same skin weights: body and drawing are one form in every pose."""
        self.stack(id, bone, sw, mat, along, rows, exponent=exponent, cz=cz, role=role, weights=weights)
        for view in "efp":
            self._flat(view, {"id": id, "bone": bone, "kind": "loft", "sections": self.solids[-1]["sections"], **({"weights": weights} if weights else {})}, sw, role)

    def limb(self, id, bone, sw, mat, a0, a1, r, w0=0.0, w1=0.0, v=0.0, role="body"):
        """A hose along its bone (from a0 to a1 along the bone, drifting sideways from w0 to w1): a capsule of the body and one loft for the three views."""
        self.own_hose(id, bone, sw, mat, [a0, v, w0], [a1, v, w1], r, role=role)
        self.loft(id, bone, sw, slant(a0, a1, r, w0, w1) if v == 0.0 else tube(a0, a1, r, v=v, w=w0), role=role)

    def write(self, decisions, body_decisions, notes=None, created="2026-11-30"):
        real = self.data["real"][self.scale]
        if real["volume"] != "authored":
            raise SystemExit("%s has no realistic body at 1:%s to measure against" % (self.asset, self.scale))
        drawn = real["status"] == "authored"
        if not drawn and any(self.geometry.values()):
            raise SystemExit("%s draws nothing at 1:%s (2D unavailable): model the body only, paint no view" % (self.asset, self.scale))
        folder = os.path.join(CATALOG, self.slug, "🎭️styles", "goofy")
        path = os.path.join(folder, "🔣️.json")
        if os.path.exists(path):
            with open(path, encoding="utf8") as file:
                document = json.load(file)
        else:
            document = {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": self.asset, "style": "goofy", "provenance": {"author": "Semio staffage content (goofy)", "method": "handcrafted", "created": created, "notes": notes}, "representations": {}, "volumes": {}}}
        rendition = document["rendition"]
        if notes is not None:
            rendition["provenance"]["notes"] = notes
        if drawn:
            rendition["representations"][self.scale] = {"status": "authored", "denominator": int(self.scale), "validRange": real["validRange"], "geometry": self.geometry, "decisions": decisions}
        rendition["volumes"][self.scale] = {"status": "authored", "denominator": int(self.scale), "body": self.solids, **({} if self.pen is None else {"outlineMm": round(self.pen * 2.5, 4)}), "decisions": body_decisions}
        for key in ("representations", "volumes"):
            rendition[key] = {scale: rendition[key][scale] for scale in SCALES if scale in rendition[key]}
        os.makedirs(folder, exist_ok=True)
        with open(path, "w", encoding="utf8") as file:
            file.write(dump(document))
        print(self.asset, "1:" + self.scale, {view: len(shapes) for view, shapes in self.geometry.items()}, len(self.solids), "solids")


def dump(document):
    """The rendition file: one shape, one solid and one decision per line."""
    j = lambda value: json.dumps(value, ensure_ascii=False)
    rows = lambda items, indent: [" " * indent + j(item) + ("," if i < len(items) - 1 else "") for i, item in enumerate(items)]
    keyed = lambda items, indent: [" " * indent + '"%s": %s%s' % (key, j(value), "," if i < len(items) - 1 else "") for i, (key, value) in enumerate(items.items())]
    r = document["rendition"]
    lines = ["{", '  "$schema": %s,' % j(document["$schema"]), '  "version": %s,' % j(document["version"]), '  "rendition": {', '    "asset": %s,' % j(r["asset"]), '    "style": %s,' % j(r["style"]), '    "provenance": %s,' % j(r["provenance"]), '    "representations": {']
    scales = list(r["representations"].items())
    for s, (scale, rep) in enumerate(scales):
        lines += ['      "%s": {' % scale, '        "status": %s,' % j(rep["status"]), '        "denominator": %s,' % j(rep["denominator"]), '        "validRange": %s,' % j(rep["validRange"]), '        "geometry": {']
        views = list(rep["geometry"].items())
        for v, (view, shapes) in enumerate(views):
            lines += ['          "%s": [' % view] + rows(shapes, 12) + ["          ]" + ("," if v < len(views) - 1 else "")]
        lines += ["        },", '        "decisions": {'] + keyed(rep["decisions"], 10) + ["        }", "      }" + ("," if s < len(scales) - 1 else "")]
    lines += ["    },", '    "volumes": {']
    scales = list(r["volumes"].items())
    for s, (scale, volume) in enumerate(scales):
        lines += ['      "%s": {' % scale, '        "status": %s,' % j(volume["status"]), '        "denominator": %s,' % j(volume["denominator"]), '        "body": ['] + rows(volume["body"], 10) + ["        ],"] + ([] if "outlineMm" not in volume else ['        "outlineMm": %s,' % j(volume["outlineMm"])]) + ['        "decisions": {'] + keyed(volume["decisions"], 10) + ["        }", "      }" + ("," if s < len(scales) - 1 else "")]
    lines += ["    }", "  }", "}", ""]
    return "\n".join(lines)
