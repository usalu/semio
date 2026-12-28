"""📻 Retro-c drawing kit: one hand-set part is stated once and stands as the 2D shape of the three views and as the 3D solid of the same scale.

Every number of a figure is typed by hand in its own script (`<slug>.py`, one function per scale); this module only
bends hand-set control points into curves, expresses a hand-set world point, axis or section in the rest frame of the
bone that carries it and writes `representations[scale]` and `volumes[scale]` of the rendition file (other scales are kept).
Needs the study sheet of the asset: `<bun> retro-b-study.ts <category/slug> ../🗑️generated/retro/retro-c/study-<slug>.json`.

@see ../🎚️retro-scale-rules.md
"""
import json
import math
from pathlib import Path

import sys
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import engine

HERE = Path(__file__).resolve().parent
TICKET = HERE.parent
ROOT = TICKET.parents[6]
CATALOG = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog"
STUDY = TICKET / "🗑️generated" / "retro" / "retro-c"
TONE = {"cream": 0.92, "mustard": 0.68, "mustard-flat": 0.68, "burnt-orange": 0.5, "burnt-orange-flat": 0.5, "teal": 0.4, "teal-flat": 0.4, "brown-black": 0.1}
AUTHOR = "Semio staffage modelling artist (retro)"
CREATED = "2026-11-30"
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
VIEWS = ("elevation", "front", "plan")
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def r4(v):
    return round(v + 0.0, 4)


def r5(v):
    return round(v + 0.0, 5)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def add(a, b):
    return [x + y for x, y in zip(a, b)]


def mul(a, k):
    return [x * k for x in a]


def unit(a):
    k = math.sqrt(dot(a, a))
    return [x / k for x in a]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def matmul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def apply(m, v):
    return [dot(row, v) for row in m]


def quat(m):
    """🧭 The unit quaternion [x, y, z, w] of a rotation matrix (rows)."""
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]
    return [round(x, 6) for x in q]


def turn(axis, deg):
    """🔄 The rotation matrix of a turn by deg degrees about a world axis ("x", "y", "z")."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return {"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]], "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis]


IDENTITY = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]


def arc(cx, cy, rx, ry, a0=0, a1=360, n=28, rot=0):
    """🌙 Points of an elliptic arc from a0 to a1 degrees, the ellipse turned by rot degrees."""
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    full = abs(a1 - a0) >= 360
    out = []
    for i in range(n if full else n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        x, y = rx * math.cos(a), ry * math.sin(a)
        out.append((cx + x * c - y * s, cy + x * s + y * c))
    return out


def bez(p0, c1, c2, p3, n=10, last=False):
    """🪃 A cubic curve through hand-set control points, without its end point unless `last`."""
    out = []
    for i in range(n + (1 if last else 0)):
        t = i / n
        k = [(1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t**3]
        out.append(tuple(sum(k[j] * p[c] for j, p in enumerate((p0, c1, c2, p3))) for c in (0, 1)))
    return out


def blob(ctrl, n=7, tension=0.5):
    """🫘 A closed soft outline (kidney, boomerang, pebble) through hand-set points: a closed cardinal spline."""
    out = []
    m = len(ctrl)
    for i in range(m):
        p0, p1, p2, p3 = ctrl[(i - 1) % m], ctrl[i], ctrl[(i + 1) % m], ctrl[(i + 2) % m]
        for j in range(n):
            t = j / n
            h = [2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2]
            out.append(tuple(h[0] * p1[k] + h[1] * tension * (p2[k] - p0[k]) + h[2] * p2[k] + h[3] * tension * (p3[k] - p1[k]) for k in (0, 1)))
    return out


def taper(length, r0, r1, head=True, tail=False, start=0.0, n=4):
    """🥕 The half profile of a tapered limb: radius r0 at the joint, r1 at the far end, ball ends where asked (n points per ball)."""
    ball = lambda at, r, a0, a1: [(at + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (a0 + (a1 - a0) * i / n for i in range(n))]
    points = ball(start, r0, 180, 90) if head else [(start, 0)]
    points += [(start, r0), (length, r1)]
    points += ball(length, r1, 90, 0)[1:] + [(length + r1, 0)] if tail else [(length, 0)]
    return points


def fair(stations, fine):
    """🪶 Hand-set stations of a soft body with `fine` - 1 faired stations between each pair: a cardinal spline through every number of the stations."""
    if fine <= 1:
        return [tuple(s) for s in stations]
    out = []
    m = len(stations)
    for i in range(m - 1):
        p0, p1, p2, p3 = stations[max(i - 1, 0)], stations[i], stations[i + 1], stations[min(i + 2, m - 1)]
        for j in range(fine):
            t = j / fine
            h = [2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2]
            out.append(tuple(h[0] * p1[k] + h[1] * 0.5 * (p2[k] - p0[k]) + h[2] * p2[k] + h[3] * 0.5 * (p3[k] - p1[k]) for k in range(len(p1))))
    return out + [tuple(stations[-1])]


def pts(points, r=r5):
    return [[r(a), r(b)] for a, b in points]


class Fig:
    """🎨 One figure of one scale on the board: every part goes to the drawing (three views) and to the body."""

    def __init__(self, slug, folder, scale, pen=None):
        self.slug, self.folder, self.scale, self.pen = slug, folder, scale, pen
        cache = STUDY / f"study-{slug}.json"
        study = json.loads(engine.cached(cache, folder, HERE / "retro-c-study.ts", folder, str(cache)).read_text(encoding="utf-8"))
        self.rest = study["rest"]
        self.materials = set(study["materials"])
        self.views = {v: [] for v in VIEWS}
        self.body = []

    # ── frames ──

    def basis(self, bone):
        f = self.rest[bone]
        return [f["u"], f["v"], f["w"]], f["o"]

    def loc(self, bone, p):
        rows, o = self.basis(bone)
        return [r5(x) for x in apply(rows, sub(p, o))]

    def loc2(self, bone, points):
        """📐 Side-elevation world points (ahead, up) in the (u, v) plane of a sagittal bone."""
        rows, o = self.basis(bone)
        return [(dot(rows[0][:2], (x - o[0], y - o[1])), dot(rows[1][:2], (x - o[0], y - o[1]))) for x, y in points]

    def place(self, bone, rotation=None, at=(0, 0, 0)):
        """📌 The transform that carries a solid drawn in world rest metres (turned by `rotation`, moved to `at`) into the frame of its bone."""
        rows, o = self.basis(bone)
        out = {}
        q = quat(matmul(rows, rotation or IDENTITY))
        if abs(q[3]) < 0.9999995:
            out["rotation"] = q
        t = [r5(x) for x in apply(rows, sub(at, o))]
        if any(abs(x) > 1e-9 for x in t):
            out["translation"] = t
        return out

    def section(self, bone, centre, rx, ry, n, xa, ya):
        """🍥 One loft section: world centre, half extents along the world directions `xa` and `ya`, squareness n."""
        rows, _ = self.basis(bone)
        xa, ya = unit(xa), unit(ya)
        na = cross(xa, ya)
        world = [[xa[i], ya[i], na[i]] for i in range(3)]
        out = {"at": self.loc(bone, centre), "rx": r5(rx), "ry": r5(ry), "rotation": quat(matmul(rows, world))}
        if n != 2:
            out["exponent"] = n
        return out

    # ── bookkeeping ──

    def shape(self, views, shape):
        for view in views:
            if any(s["id"] == shape["id"] for s in self.views[view]):
                raise SystemExit(f"{self.slug} {self.scale} {view}: duplicate {shape['id']}")
            placed = dict(shape)
            if isinstance(placed["z"], tuple):
                placed["z"] = placed["z"][VIEWS.index(view)]
            self.views[view].append(placed)

    def base(self, id, bone, swatch, z, role="body", filled=True, hatch=None, pen=None, tone=None):
        if bone not in self.rest or swatch not in TONE:
            raise SystemExit(f"{self.slug}: {id} names an unknown bone or swatch")
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": TONE[swatch] if tone is None else tone, "swatch": swatch}
        if hatch:
            shape["hatch"] = hatch
        if pen or self.pen:
            shape["penMm"] = pen or self.pen
        return shape

    def solid(self, id, kind, bone, swatch, material, role, fields, transform=None):
        if any(s["id"] == id for s in self.body):
            raise SystemExit(f"{self.slug} {self.scale}: duplicate solid {id}")
        if bone not in self.rest or material not in self.materials or swatch not in TONE:
            raise SystemExit(f"{self.slug}: solid {id} names an unknown bone, material or swatch ({bone}, {material}, {swatch})")
        solid = {"id": id, "kind": kind, "bone": bone, "material": material, "role": role, "tone": TONE[swatch], "swatch": swatch, **fields}
        if transform:
            solid["transform"] = transform
        self.body.append(solid)

    # ── parts that are drawing and body at once ──

    def turned(self, id, bone, profile, swatch, material, z, role="body", flat=None, views=VIEWS, d3=True, **kw):
        """🏺 A part turned on the lathe about its own bone: half profile (along, radius) in the bone frame."""
        hint = {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "mirror": True}
        if flat:
            hint["lateralScale"] = flat
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role, **kw), "kind": "poly", "points": pts(profile, r4), "closed": True, "solid": hint})
        if d3:
            loop = list(profile) + [profile[0]] if profile[0][1] > 0 and profile[-1][1] > 0 else profile
            self.solid(id, "revolve", bone, swatch, material, role, {"profile": pts(loop), "axis": [1, 0, 0], "origin": [0, 0, 0], **({"lateralScale": flat} if flat else {})})

    def stack(self, id, bone, sections, swatch, material, z, role="body", lean=None, zc=0.0, fine=1, views=VIEWS, d3=True, **kw):
        """🗼 A soft body through level sections stacked upwards in world rest metres: (height, centre ahead, half depth, half width, squareness)."""
        out = [self.section(bone, (x, y, zc), w, d, n, Z, X) for y, x, d, w, n in fair(sections, fine)]
        self._loft(id, bone, out, swatch, material, z, role, views, d3, kw)

    def run(self, id, bone, sections, swatch, material, z, role="body", zc=0.0, fine=1, views=VIEWS, d3=True, **kw):
        """🥖 A soft body through upright sections standing across the world x axis: (ahead, centre height, half height, half width, squareness)."""
        out = [self.section(bone, (x, y, zc), h, w, n, Y, Z) for x, y, h, w, n in fair(sections, fine)]
        self._loft(id, bone, out, swatch, material, z, role, views, d3, kw)

    def limb(self, id, bone, sections, swatch, material, z, role="body", fine=1, views=VIEWS, d3=True, **kw):
        """🦴 A soft body through sections standing across its own bone, in the bone frame: (along, normal, half depth, half width, squareness[, lateral])."""
        out = []
        for s in fair(sections, fine):
            u, v, rv, rw, n = s[:5]
            section = {"at": [r5(u), r5(v), r5(s[5] if len(s) > 5 else 0)], "rx": r5(rv), "ry": r5(rw), "rotation": [0.5, 0.5, 0.5, 0.5]}
            if n != 2:
                section["exponent"] = n
            out.append(section)
        self._loft(id, bone, out, swatch, material, z, role, views, d3, kw)

    def path(self, id, bone, stations, swatch, material, z, role="body", n=2, views=VIEWS, d3=True, **kw):
        """🪈 A round bar through world points: (x, y, z, radius); sections stand across the run of the bar."""
        out = []
        for i, (x, y, zz, r) in enumerate(stations):
            a, b = stations[max(i - 1, 0)], stations[min(i + 1, len(stations) - 1)]
            along = unit(sub(b[:3], a[:3]))
            side = unit(cross(along, Z if abs(along[2]) < 0.9 else X))
            up = cross(side, along)
            out.append(self.section(bone, (x, y, zz), r, r, n, up, cross(along, up)))
        self._loft(id, bone, out, swatch, material, z, role, views, d3, kw)

    def _loft(self, id, bone, sections, swatch, material, z, role, views, d3, kw):
        slender = kw.pop("slender", False)
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role, **kw), "kind": "loft", "sections": sections})
        if d3:
            self.solid(id, "loft", bone, swatch, material, role, {"sections": sections, "capStart": True, "capEnd": True, **({"slender": True} if slender else {})})

    def orb(self, id, bone, centre, radii, swatch, material, z, role="body", rotation=None, steps=7, views=VIEWS, d3=True, **kw):
        """🔮 An ellipsoid with its semi-axes ahead, up and across (turned by `rotation`): the body is the ellipsoid, the drawing its stack of level cuts."""
        rot = rotation or IDENTITY
        ax, ay, az = ([row[i] for row in rot] for i in range(3))
        if views:
            sections = []
            for i in range(steps):
                t = math.radians(-82 + 164 * i / (steps - 1))
                c = add(centre, mul(ay, radii[1] * math.sin(t)))
                sections.append(self.section(bone, c, radii[2] * math.cos(t), radii[0] * math.cos(t), 2, az, ax))
            self.shape(views, {**self.base(id, bone, swatch, z, role, **kw), "kind": "loft", "sections": sections})
        if d3:
            self.solid(id, "ellipsoid", bone, swatch, material, role, {"radii": [r5(x) for x in radii]}, self.place(bone, rotation, centre))

    def slab(self, id, bone, profile, z0, z1, swatch, material, z, role="body", world=True, views=VIEWS, d3=True, **kw):
        """🧱 A plate with a side-elevation outline (world rest metres, or bone frame) swept across the asset between two lateral rest positions."""
        local = self.loc2(bone, profile) if world else profile
        rows, o = self.basis(bone)
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role, **kw), "kind": "poly", "points": pts(local, r4), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r5(z0), "z1": r5(z1)}})
        if d3:
            a, b = sorted(((z0 - o[2]) * rows[2][2], (z1 - o[2]) * rows[2][2]))
            self.solid(id, "extrude", bone, swatch, material, role, {"profile": pts(local), "plane": "xy", "from": r5(a), "to": r5(b)})

    def board(self, id, bone, profile, v0, v1, swatch, material, z, role="body", views=VIEWS, d3=True, **kw):
        """🪧 A plate with an outline in the (along, lateral) plane of its bone, swept along the bone normal from v0 to v1 (bone frame, metres)."""
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role, **kw), "kind": "poly", "points": pts(profile, r4), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r5(v0), "z1": r5(v1)}})
        if d3:
            self.solid(id, "extrude", bone, swatch, material, role, {"profile": pts([(w, u) for u, w in profile]), "plane": "zx", "from": r5(v0), "to": r5(v1)})

    def wheel(self, id, bone, r_out, r_in, z0, z1, swatch, material, z, role="body", n=28, views=VIEWS, d3=True, **kw):
        """⭕ A ring (r_in > 0) or disc about the lateral axis of its bone between two lateral rest positions."""
        rows, o = self.basis(bone)
        if views:
            ring = arc(0, 0, r_out, r_out, n=n)
            if r_in > 0:
                d = lambda points: "M" + " L".join(f"{r4(x)} {r4(y)}" for x, y in points) + " Z"
                geometry = {"kind": "path", "d": d(ring) + " " + d(list(reversed(arc(0, 0, r_in, r_in, n=n))))}
            else:
                geometry = {"kind": "poly", "points": pts(ring, r4), "closed": True}
            hint = {"kind": "extruded", "sweep": "w", "z0": r5(z0), "z1": r5(z1)}
            self.shape([v for v in views if v == "elevation"], {**self.base(id, bone, swatch, z, role, **kw), **geometry, "solid": hint})
            self.shape([v for v in views if v != "elevation"], {**self.base(id, bone, swatch, z, role, **kw), "kind": "poly", "points": pts(ring, r4), "closed": True, "solid": hint})
        if d3:
            a, b = sorted(((z0 - o[2]) * rows[2][2], (z1 - o[2]) * rows[2][2]))
            profile = [(a, r_in), (a, r_out), (b, r_out), (b, r_in), (a, r_in)] if r_in > 0 else [(a, 0), (a, r_out), (b, r_out), (b, 0)]
            self.solid(id, "revolve", bone, swatch, material, role, {"profile": pts(profile), "axis": [0, 0, 1], "origin": [0, 0, 0]})

    # ── drawing only ──

    def flat(self, views, id, bone, points, swatch, z, role="detail", closed=True, world=True, **kw):
        """✏️ A flat outline of one view: elevation points are world rest metres (ahead, up) unless `world` is False (bone frame); front (left, up) and plan (ahead, left) are world rest metres."""
        for view in views.split():
            p = self.loc2(bone, points) if view == "elevation" and world else points
            self.shape((view,), {**self.base(id, bone, swatch, z, role, filled=kw.pop("filled", closed), **kw), "kind": "poly", "points": pts(p, r4), "closed": closed})

    # ── body only ──

    def ball(self, id, bone, centre, radii, swatch, material, role="detail", rotation=None):
        self.solid(id, "ellipsoid", bone, swatch, material, role, {"radii": [r5(x) for x in radii]}, self.place(bone, rotation, centre))

    def rod(self, id, bone, p0, p1, r0, r1, swatch, material, role="detail", **extra):
        self.solid(id, "capsule", bone, swatch, material, role, {"p0": self.loc(bone, p0), "p1": self.loc(bone, p1), "r0": r0, "r1": r1, **extra})

    def plate(self, id, bone, plane, profile, a, b, swatch, material, role="body", rotation=None, pivot=(0, 0, 0)):
        """🧩 A world outline on a world plane ("xy" pushed along z, "yz" along x, "zx" along y) from a to b, optionally turned about `pivot`."""
        at = sub(pivot, apply(rotation, pivot)) if rotation else (0, 0, 0)
        self.solid(id, "extrude", bone, swatch, material, role, {"profile": pts(profile), "plane": plane, "from": r5(a), "to": r5(b)}, self.place(bone, rotation, at))

    # ── file ──

    def write(self, drawn, modelled, notes=None):
        published, target = engine.rendition(self.folder, "retro")
        key = str(self.scale)
        if published.exists():
            document = json.loads(published.read_text(encoding="utf-8"))
        else:
            if notes is None:
                raise SystemExit(f"{self.slug}: the first scale written states the provenance notes")
            document = {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": self.slug, "style": "retro", "provenance": {"author": AUTHOR, "method": "handcrafted", "created": CREATED, "notes": notes}, "representations": {}, "volumes": {}}}
        rendition = document["rendition"]
        if notes is not None:
            rendition["provenance"]["notes"] = notes
        if drawn is not None:
            asset = json.loads((CATALOG / self.folder / "🔣️.json").read_text())["asset"]
            valid_range = asset["representations"][key]["validRange"]
            rendition["representations"][key] = {"status": "authored", "denominator": self.scale, "validRange": valid_range, "geometry": self.views, "decisions": drawn}
        rendition.setdefault("volumes", {})[key] = {"status": "authored", "denominator": self.scale, "body": self.body, "decisions": modelled}
        for part in ("representations", "volumes"):
            rendition[part] = {k: rendition[part][k] for k in sorted(rendition[part], key=int)}
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(dump(document) + "\n")
        print("wrote", self.slug, f"1:{self.scale}", {k: len(v) for k, v in self.views.items()}, len(self.body), "solids")


def dump(document):
    """🗞️ The rendition as JSON with one shape and one solid per line."""
    compact = lambda value: json.dumps(value, ensure_ascii=False, separators=(", ", ": "))
    rendition = document["rendition"]
    lines = ["{", f'  "$schema": {compact(document["$schema"])},', f'  "version": {compact(document["version"])},', '  "rendition": {', f'    "asset": {compact(rendition["asset"])},', f'    "style": {compact(rendition["style"])},', f'    "provenance": {compact(rendition["provenance"])},', '    "representations": {']
    scales = list(rendition["representations"].items())
    for s, (scale, representation) in enumerate(scales):
        lines.append(f'      "{scale}": {{')
        lines += [f'        "{key}": {compact(representation[key])},' for key in ("status", "denominator", "validRange")]
        lines.append('        "geometry": {')
        views = list(representation["geometry"].items())
        for index, (view, shapes) in enumerate(views):
            lines.append(f'          "{view}": [')
            lines += [f"            {compact(shape)}{',' if i < len(shapes) - 1 else ''}" for i, shape in enumerate(shapes)]
            lines.append("          ]" + ("," if index < len(views) - 1 else ""))
        lines.append("        },")
        lines.append('        "decisions": {')
        decisions = list(representation["decisions"].items())
        lines += [f'          "{key}": {compact(value)}{"," if i < len(decisions) - 1 else ""}' for i, (key, value) in enumerate(decisions)]
        lines += ["        }", "      }" + ("," if s < len(scales) - 1 else "")]
    volumes = list(rendition.get("volumes", {}).items())
    lines.append("    }" + ("," if volumes else ""))
    if volumes:
        lines.append('    "volumes": {')
        for s, (scale, volume) in enumerate(volumes):
            lines.append(f'      "{scale}": {{')
            lines += [f'        "{key}": {compact(volume[key])},' for key in ("status", "denominator")]
            lines.append('        "body": [')
            lines += [f"          {compact(solid)}{',' if i < len(volume['body']) - 1 else ''}" for i, solid in enumerate(volume["body"])]
            lines.append("        ],")
            lines.append('        "decisions": {')
            decisions = list(volume["decisions"].items())
            lines += [f'          "{key}": {compact(value)}{"," if i < len(decisions) - 1 else ""}' for i, (key, value) in enumerate(decisions)]
            lines += ["        }", "      }" + ("," if s < len(volumes) - 1 else "")]
        lines.append("    }")
    lines += ["  }", "}"]
    return "\n".join(lines)


def texts(en, de):
    return {"en": en, "de": de}


def decisions(essence, proportions, simplified, omitted):
    """🗒️ The four decisions of a scale, each (en, de)."""
    return {"essence": texts(*essence), "proportions": texts(*proportions), "simplified": texts(*simplified), "omitted": texts(*omitted)}
