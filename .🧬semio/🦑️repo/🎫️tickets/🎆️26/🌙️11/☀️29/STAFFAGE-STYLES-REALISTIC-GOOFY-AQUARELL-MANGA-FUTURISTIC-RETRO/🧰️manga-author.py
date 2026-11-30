"""🖋️ Writes the handcrafted manga style document and the six manga renditions from the hand-drawn coordinate sheets `🧰️manga-<slug>.py`.

Every sheet is drawn by hand in rest-pose metres of its view (side elevation: ahead, up; front: left, up; plan: ahead, left). This tool only
changes the frame of the side elevation to the local frame of the bone each shape is bound to (the frame the staffage evaluator expects),
takes off the lift of the grounded rest pose (the cat stands 0.23 m above its pelvis origin), rounds to 0.1 mm and serialises. The rest affines come from the real rig solver through `🧰️manga-eval.ts`.

The 3D volumes of a rendition (`rendition.volumes`, written by `🧰️manga-volumes-author.py`) are kept as they are.

Usage: python3 🧰️manga-author.py [slug ...]
"""
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STAFFAGE = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))
ASSETS = {"standing-adult": "👤️humans", "apple-tree": "🌳️vegetation", "domestic-cat": "🐕️animals", "cafe-chair": "🛋️furniture", "city-car": "🚜️vehicles", "street-lamp": "🪑️objects"}
TONES = {"black": 0.04, "tone-dark": 0.5, "tone-light": 0.8, "white": 1.0}
CREATED = "2026-11-29"


def fmt(value):
    text = f"{value:.4f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


class Geometry:
    """📐️ One hand-drawn outline: vertices with an optional smooth flag, or an ellipse."""

    def __init__(self, kind, points=None, closed=True, ellipse=None):
        self.kind, self.points, self.closed, self.ellipse = kind, points, closed, ellipse


def P(points, closed=True):
    """📏️ A polygon or polyline of sharp vertices."""
    return Geometry("poly", [(p[0], p[1]) for p in points], closed)


def G(points, closed=True):
    """〰️ A contour of sharp vertices `(x, y)` and smooth vertices `(x, y, "s")`: straight between two sharp vertices, a cubic through smooth ones."""
    return Geometry("curve", list(points), closed)


def S(joints, bulge=0.4):
    """☁️ A scalloped contour: every edge between two hand-placed joints (clockwise) bulges outwards as one round bump with a sharp cusp at each joint, the manga way of drawing foliage and fur masses."""
    return Geometry("scallop", [(p[0], p[1]) for p in joints], True, ellipse=bulge)


def R(points):
    """🦴️ A profile typed directly in the local frame of its bone (along the bone, across it): the half profile of a revolved limb or tail segment."""
    return Geometry("local", [(p[0], p[1]) for p in points], True)


def L(sections, w=0.0):
    """🥖️ A loft typed in the local frame of its bone: sections `(along, across, half depth, half width)` perpendicular to the bone."""
    return Geometry("loft", [(u, v, rx, ry) for u, v, rx, ry in sections], True, ellipse=w)


def E(cx, cy, rx, ry, rot=0):
    """⭕️ An ellipse."""
    return Geometry("ellipse", ellipse=(cx, cy, rx, ry, rot))


def spline(points, steps=6):
    """🧵️ Samples of the Catmull-Rom spline through open points."""
    out = []
    n = len(points)
    for i in range(n - 1):
        p0, p1, p2, p3 = points[max(i - 1, 0)], points[i], points[i + 1], points[min(i + 2, n - 1)]
        for s in range(steps):
            t = s / steps
            out.append(tuple(0.5 * (2 * p1[k] + (p2[k] - p0[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t * t + (3 * p1[k] - p0[k] - 3 * p2[k] + p3[k]) * t ** 3) for k in (0, 1)))
    out.append((points[-1][0], points[-1][1]))
    return out


def K(points, width, peak=0.35, tail=0.0, head=0.0):
    """🖋️ A G-pen stroke as a filled shape: the pen runs through `points`, swells to `width` at the fraction `peak` of its length and tapers to `head` at the start and `tail` at the end."""
    line = spline(points) if len(points) > 2 else [points[0], points[1]] if False else spline(points, 8)
    lengths = [0.0]
    for a, b in zip(line, line[1:]):
        lengths.append(lengths[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
    total = lengths[-1]
    left, right = [], []
    for i, p in enumerate(line):
        a, b = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        norm = math.hypot(dx, dy) or 1
        t = lengths[i] / total
        swell = math.sin(math.pi / 2 * t / peak) if t < peak else math.cos(math.pi / 2 * (t - peak) / (1 - peak))
        end = head if t < peak else tail
        half = (end + (width - end) * max(swell, 0) ** 0.8) / 2
        left.append((p[0] - dy / norm * half, p[1] + dx / norm * half))
        right.append((p[0] + dy / norm * half, p[1] - dx / norm * half))
    ring = left + right[::-1]
    return Geometry("poly", ring, True)


def KL(points, width, **options):
    """🖋️ A G-pen stroke typed in the local frame of its bone (along the bone, across it), for strokes that ride on a revolved limb."""
    stroke = K(points, width, **options)
    stroke.kind = "local"
    return stroke


def mx(points):
    """🪞️ The points mirrored across the vertical axis of the view, in reversed order."""
    return [(-p[0], *p[1:]) for p in points][::-1]


def my(points):
    """🪞️ The points mirrored across the horizontal axis of the view, in reversed order."""
    return [(p[0], -p[1], *p[2:]) for p in points][::-1]


class Sheet:
    """📄️ The drawing sheet of one asset: collects the shapes of the three views."""

    def __init__(self, slug):
        self.slug = slug
        dump = os.path.join(HERE, "🗑️generated/manga-eval", slug + ".json")
        if not os.path.exists(dump):
            subprocess.run(["node", "--experimental-transform-types", os.path.join(HERE, "🧰️manga-eval.ts"), slug], check=True, capture_output=True)
        data = json.load(open(dump))
        self.affines = data["affines"]
        self.lift = data["lift"]
        self.views = {"elevation": [], "front": [], "plan": []}
        self.pens = {}

    def local(self, bone, view):
        lx, ly = self.lift
        if view == "front":
            return lambda x, y: (x, y - ly)
        if view == "plan":
            return lambda x, y: (x - lx, y)
        a, b, c, d, e, f = self.affines[bone]
        det = a * d - b * c
        return lambda x, y: ((d * (x - lx - e) - c * (y - ly - f)) / det, (-b * (x - lx - e) + a * (y - ly - f)) / det)

    def add(self, view, id, bone, geometry, swatch, role="body", z=0, filled=None, hatch=None, pen=None, region=None, solid=None):
        if bone not in self.affines:
            raise SystemExit(f"{self.slug}: unknown bone {bone} of shape {id}")
        if any(shape["id"] == id for shape in self.views[view]):
            raise SystemExit(f"{self.slug}: duplicate shape id {id} in {view}")
        to = (lambda x, y: (x, y)) if geometry.kind == "local" else self.local(bone, "elevation" if solid is not None else view)
        closed = geometry.closed if geometry.kind != "ellipse" else True
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": closed if filled is None else filled, "tone": TONES[swatch], "swatch": swatch}
        if region is not None:
            shape["region"] = region
        if hatch is not None:
            shape["hatch"] = hatch
        pen = self.pens.get(role) if pen is None else pen
        if pen is not None:
            shape["penMm"] = pen
        if solid is not None:
            shape["solid"] = solid
        if geometry.kind == "loft":
            shape = {"kind": "loft", **shape, "sections": [{"at": [u, v, geometry.ellipse], "rx": rx, "ry": ry, "rotation": [0.5, 0.5, 0.5, 0.5]} for u, v, rx, ry in geometry.points]}
        elif geometry.kind == "ellipse":
            cx, cy, rx, ry, rot = geometry.ellipse
            a, b, c, d, _, _ = self.affines[bone]
            x, y = to(cx, cy)
            turn = math.degrees(math.atan2(b, a)) if view == "elevation" else 0
            if view == "elevation" and (abs(a * c + b * d) > 1e-6 or abs(math.hypot(a, b) - 1) > 1e-6):
                raise SystemExit(f"{self.slug}: ellipse {id} on the skewed bone {bone}")
            shape = {"kind": "ellipse", **shape, "cx": round(x, 4), "cy": round(y, 4), "rx": rx, "ry": ry}
            if (rot - turn) % 180 != 0 and rx != ry:
                shape["rotationDeg"] = round(rot - turn, 3)
        elif geometry.kind == "scallop":
            joints = geometry.points
            d = []
            for i, p in enumerate(joints):
                q = joints[(i + 1) % len(joints)]
                dx, dy = q[0] - p[0], q[1] - p[1]
                nx, ny = -dy * geometry.ellipse, dx * geometry.ellipse
                c1, c2, end = to(p[0] + dx * 0.15 + nx, p[1] + dy * 0.15 + ny), to(p[0] + dx * 0.85 + nx, p[1] + dy * 0.85 + ny), to(q[0], q[1])
                if i == 0:
                    start = to(p[0], p[1])
                    d.append(f"M {fmt(start[0])} {fmt(start[1])}")
                d.append(f"C {fmt(c1[0])} {fmt(c1[1])} {fmt(c2[0])} {fmt(c2[1])} {fmt(end[0])} {fmt(end[1])}")
            shape = {"kind": "path", **shape, "d": " ".join(d) + " Z"}
        elif geometry.kind in ("poly", "local"):
            shape = {"kind": "poly", **shape, "points": [[round(v, 4) for v in to(p[0], p[1])] for p in geometry.points], "closed": geometry.closed}
        else:
            points = geometry.points
            n = len(points)
            smooth = [len(p) > 2 for p in points]
            xy = [to(p[0], p[1]) for p in points]

            def tangent(i):
                if not smooth[i]:
                    return (0.0, 0.0)
                before = xy[(i - 1) % n] if geometry.closed or i > 0 else xy[i]
                after = xy[(i + 1) % n] if geometry.closed or i < n - 1 else xy[i]
                return ((after[0] - before[0]) / 6, (after[1] - before[1]) / 6)

            d = [f"M {fmt(xy[0][0])} {fmt(xy[0][1])}"]
            for i in range(n if geometry.closed else n - 1):
                j = (i + 1) % n
                if not smooth[i] and not smooth[j]:
                    if j != 0:
                        d.append(f"L {fmt(xy[j][0])} {fmt(xy[j][1])}")
                    continue
                ti, tj = tangent(i), tangent(j)
                d.append(f"C {fmt(xy[i][0] + ti[0])} {fmt(xy[i][1] + ti[1])} {fmt(xy[j][0] - tj[0])} {fmt(xy[j][1] - tj[1])} {fmt(xy[j][0])} {fmt(xy[j][1])}")
            if geometry.closed:
                d.append("Z")
            shape = {"kind": "path", **shape, "d": " ".join(d)}
        self.views[view].append(shape)

    def all(self, views, *args, **kwargs):
        for view in views:
            self.add(view, *args, **kwargs)

    def el(self, *args, **kwargs):
        self.add("elevation", *args, **kwargs)

    def fr(self, *args, **kwargs):
        self.add("front", *args, **kwargs)

    def pl(self, *args, **kwargs):
        self.add("plan", *args, **kwargs)


def text(en, de):
    return {"en": en, "de": de}


def dump(value, indent=0):
    """🧾️ JSON with one shape per line, so the files stay readable and diffable."""
    pad = "  " * indent
    if isinstance(value, dict) and ("kind" in value and "bone" in value or set(value) == {"en", "de"} and len(json.dumps(value, ensure_ascii=False)) < 140 or all(not isinstance(v, (dict, list)) for v in value.values())):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, dict):
        return "{\n" + ",\n".join(f"{pad}  {json.dumps(key, ensure_ascii=False)}: {dump(item, indent + 1)}" for key, item in value.items()) + f"\n{pad}}}"
    if isinstance(value, list) and value and isinstance(value[0], dict):
        return "[\n" + ",\n".join(f"{pad}  {dump(item, indent + 1)}" for item in value) + f"\n{pad}]"
    return json.dumps(value, ensure_ascii=False)


def write(path, document):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write(dump(document) + "\n")


def load(name):
    scope = {"P": P, "G": G, "S": S, "R": R, "L": L, "KL": KL, "E": E, "K": K, "mx": mx, "my": my, "text": text, "math": math}
    exec(compile(open(os.path.join(HERE, name)).read(), name, "exec"), scope)
    return scope


def main():
    wanted = sys.argv[1:]
    if not wanted:
        write(os.path.join(STAFFAGE, "🗂️catalog/🎭️styles/manga/🔣️.json"), {"$schema": "../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "style": load("🧰️manga-style.py")["STYLE"]})
        print("style manga")
    for slug, category in ASSETS.items():
        if wanted and slug not in wanted:
            continue
        sheet_file = f"🧰️manga-{slug}.py"
        if not os.path.exists(os.path.join(HERE, sheet_file)):
            continue
        scope = load(sheet_file)
        sheet = Sheet(slug)
        sheet.pens = scope.get("PENS", {})
        scope["draw"](sheet)
        document = {
            "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",
            "version": "semio.staffage-style/v1",
            "rendition": {
                "asset": slug,
                "style": "manga",
                "provenance": {"author": "semio manga atelier (Claude)", "method": "handcrafted", "created": CREATED, "notes": scope["NOTES"]},
                "representations": {"50": {"status": "authored", "denominator": 50, "validRange": {"minDenominator": 20, "maxDenominator": 75}, "geometry": sheet.views, "decisions": scope["DECISIONS"]}},
            },
        }
        target = os.path.join(STAFFAGE, "🗂️catalog", category, slug, "🎭️styles/manga/🔣️.json")
        if os.path.exists(target) and "volumes" in json.load(open(target))["rendition"]:
            document["rendition"]["volumes"] = json.load(open(target))["rendition"]["volumes"]
        write(target, document)
        print("rendition", slug, {view: len(shapes) for view, shapes in sheet.views.items()})


main()
