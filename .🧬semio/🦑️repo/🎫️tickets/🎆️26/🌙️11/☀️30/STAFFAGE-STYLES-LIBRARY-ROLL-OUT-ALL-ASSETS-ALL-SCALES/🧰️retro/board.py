"""📻 Retro drawing board and workbench for every scale: `Atelier` (2D shapes) and `Bench` (3D solids) of one asset at one scale.

Every coordinate an asset script passes in is set by hand (rest-pose world metres or the frame of its bone); the helpers only bend hand-set
control points into curves and express a hand-set point, axis or section in the rest frame of the bone that carries it. `write()` sets only
`representations[scale]` / `volumes[scale]` of the rendition file; every other scale stays as it is. A new asset gets a new file.
Needs `../🗑️generated/retro/rest/<slug>.json` of `rest.ts`. Rules: `../🎚️retro-scale-rules.md`.
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[7]
CATALOG = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog"
STUDY = HERE.parent / "🗑️generated" / "retro" / "rest"
TONE = {"cream": 0.92, "mustard": 0.68, "mustard-flat": 0.68, "burnt-orange": 0.5, "burnt-orange-flat": 0.5, "teal": 0.4, "teal-flat": 0.4, "brown-black": 0.1}
LIMB = [0.5, 0.5, 0.5, 0.5]
UPRIGHT = [-0.5, -0.5, -0.5, 0.5]
CREATED = "2026-11-30"
AUTHOR = "Semio staffage modelling artist (retro)"


def study(asset):
    return json.loads((STUDY / f"{asset}.json").read_text())


def r4(v):
    return round(v + 0.0, 4)


def vec(v):
    return (v["x"], v["y"]) if isinstance(v, dict) else (v[0], v[1])


def mirror(points):
    return [(-x, y) for x, y in reversed(points)]


def flip(points):
    """🪞 Mirror of a plan outline across the centre plane (plan y is the lateral axis)."""
    return [(x, -y) for x, y in reversed(points)]


def oval(cx, cy, rx, ry, n=16):
    return arc(cx, cy, rx, ry, n=n)


def r5(v):
    return round(v + 0.0, 5)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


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


def facing(normal, along):
    """🍃 The rotation that lays a plate drawn in its own x, y plane onto a surface: own z to `normal`, own x to `along` as far as the surface allows."""
    n = unit(normal)
    a = unit(sub(along, [dot(along, n) * k for k in n]))
    b = cross(n, a)
    return [[a[i], b[i], n[i]] for i in range(3)]


def arc(cx, cy, rx, ry, a0=0, a1=360, n=28):
    full = abs(a1 - a0) >= 360
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n if full else n + 1)]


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


def taper(length, r0, r1, head=True, tail=False, start=0.0):
    """🥕 The half profile of a tapered limb: radius r0 at the joint, r1 at the far end, ball ends where asked."""
    ball = lambda at, r, a0, a1: [(at + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (a0 + (a1 - a0) * i / 4 for i in range(4))]
    points = ball(start, r0, 180, 90) if head else [(start, 0)]
    points += [(start, r0), (length, r1)]
    points += ball(length, r1, 90, 0)[1:] + [(length + r1, 0)] if tail else [(length, 0)]
    return points


def fair(stations, fine):
    """🪶 Hand-set stations of a soft body with `fine` - 1 faired stations between each pair: a cardinal spline through every number of the stations."""
    out = []
    m = len(stations)
    for i in range(m - 1):
        p0, p1, p2, p3 = stations[max(i - 1, 0)], stations[i], stations[i + 1], stations[min(i + 2, m - 1)]
        for j in range(fine):
            t = j / fine
            h = [2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2]
            out.append(tuple(h[0] * p1[k] + h[1] * 0.5 * (p2[k] - p0[k]) + h[2] * p2[k] + h[3] * 0.5 * (p3[k] - p1[k]) for k in range(len(p1))))
    return out + [stations[-1]]


def pts(points):
    return [[r5(a), r5(b)] for a, b in points]


SCALES = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}


def target(folder):
    return CATALOG / folder / "🎭️styles" / "retro" / "🔣️.json"


def document(asset, folder, notes=None):
    """📄 The rendition file of the asset, or a new one with its provenance notes."""
    path = target(folder)
    if path.exists():
        return json.loads(path.read_text())
    if notes is None:
        raise SystemExit(f"{asset}: a new rendition needs provenance notes (en, de)")
    return {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": asset, "style": "retro", "provenance": {"author": AUTHOR, "method": "handcrafted", "created": CREATED, "notes": notes}, "representations": {}, "volumes": {}}}


def store(folder, doc):
    order = lambda entries: {key: entries[key] for key in sorted(entries, key=int)}
    doc["rendition"]["representations"] = order(doc["rendition"]["representations"])
    doc["rendition"]["volumes"] = order(doc["rendition"].get("volumes", {}))
    path = target(folder)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(dump(doc) + "\n")


class Atelier:
    """🎨 The drawing of one asset at one scale on the drawing board."""

    def __init__(self, asset, folder, scale, pen=None):
        self.pen = pen
        self.asset = asset
        self.folder = folder
        self.scale = str(scale)
        self.study = study(asset)
        self.rest = self.study["rest"]
        self.views = {"elevation": [], "front": [], "plan": []}

    def local(self, bone, points):
        f = self.rest[bone]
        (ox, oy), (ux, uy), (vx, vy) = vec(f["o"]), vec(f["u"]), vec(f["v"])
        return [((x - ox) * ux + (y - oy) * uy, (x - ox) * vx + (y - oy) * vy) for x, y in points]

    def put(self, views, shape):
        for view in views.split():
            if any(s["id"] == shape["id"] for s in self.views[view]):
                raise SystemExit(f"{self.asset} {view}: duplicate {shape['id']}")
            placed = dict(shape)
            if isinstance(placed["z"], tuple):
                placed["z"] = placed["z"][("elevation", "front", "plan").index(view)]
            self.views[view].append(placed)

    def base(self, id, bone, swatch, z, role="body", filled=True, hatch=None, pen=None, tone=None):
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": TONE[swatch] if tone is None else tone, "swatch": swatch}
        if hatch:
            shape["hatch"] = hatch
        if pen or self.pen:
            shape["penMm"] = pen or self.pen
        return shape

    def poly(self, views, id, bone, points, swatch, z, world=True, closed=True, **kw):
        """✏️ A flat outline. Elevation points are world rest metres (ahead, up) unless `world` is False (bone frame); front (left, up) and plan (ahead, left) are always world rest metres."""
        for view in views.split():
            pts = self.local(bone, points) if view == "elevation" and world else points
            self.put(view, {**self.base(id, bone, swatch, z, filled=kw.pop("filled", closed), **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in pts], "closed": closed})

    def turned(self, views, id, bone, profile, swatch, z, flat=1.0, **kw):
        """🏺 A limb turned on the lathe about its bone: a half profile (along, radius) in the bone frame, the same body in all three views."""
        solid = {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "mirror": True}
        if flat != 1.0:
            solid["lateralScale"] = flat
        self.put(views, {**self.base(id, bone, swatch, z, **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in profile], "closed": True, "solid": solid})

    def slab(self, views, id, bone, points, z0, z1, swatch, z, world=True, **kw):
        """🧱 A plate swept across the asset between two lateral positions: profile in the bone frame, the same body in all three views."""
        pts = self.local(bone, points) if world else points
        self.put(views, {**self.base(id, bone, swatch, z, **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in pts], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}})

    def loft(self, views, id, bone, sections, swatch, z, world=True, **kw):
        """🥚 A soft body through oval sections (centre ahead/up in world rest metres, half depth, half width, squareness)."""
        out = []
        for (x, y), rx, ry, n in sections:
            (u, v) = self.local(bone, [(x, y)])[0] if world else (x, y)
            out.append({"at": [r4(u), r4(v), 0], "rx": rx, "ry": ry, "exponent": n, "rotation": [0.5, 0.5, 0.5, 0.5]})
        self.put(views, {**self.base(id, bone, swatch, z, **kw), "kind": "loft", "sections": out})

    def write(self, decisions, notes=None):
        doc = document(self.asset, self.folder, notes)
        valid = self.study["scales"][self.scale]["validRange"]
        doc["rendition"]["representations"][self.scale] = {"status": "authored", "denominator": int(self.scale), "validRange": valid, "geometry": self.views, "decisions": decisions}
        store(self.folder, doc)
        print("drew", self.asset, f"1:{self.scale}", {k: len(v) for k, v in self.views.items()})


class Bench:
    """🪚 The styled body of one asset at one scale on the workbench."""

    def __init__(self, asset, folder, scale):
        self.asset = asset
        self.folder = folder
        self.scale = str(scale)
        self.study = study(asset)
        self.rest = self.study["rest"]
        self.body = []
        self.materials = set(self.study["materials"])

    def basis(self, bone):
        f = self.rest[bone]
        return [f["u"], f["v"], f["w"]], f["o"]

    def loc(self, bone, p):
        rows, o = self.basis(bone)
        return [r5(x) for x in apply(rows, sub(p, o))]

    def place(self, bone, rotation=None, at=(0, 0, 0)):
        """📌 The transform that carries a solid drawn in world rest metres (turned by `rotation`, moved to `at`) into the frame of its bone."""
        rows, o = self.basis(bone)
        m = matmul(rows, rotation) if rotation else rows
        out = {}
        q = quat(m)
        if abs(q[3]) < 0.9999995:
            out["rotation"] = q
        t = [r5(x) for x in apply(rows, sub(at, o))]
        if any(abs(x) > 1e-9 for x in t):
            out["translation"] = t
        return out

    def add(self, id, kind, bone, swatch, material, role, fields, transform=None):
        if any(s["id"] == id for s in self.body):
            raise SystemExit(f"{self.asset}: duplicate {id}")
        if bone not in self.rest or material not in self.materials or swatch not in TONE:
            raise SystemExit(f"{self.asset}: {id} names an unknown bone, material or swatch")
        solid = {"id": id, "kind": kind, "bone": bone, "material": material, "role": role, "tone": TONE[swatch], "swatch": swatch, **fields}
        if transform:
            solid["transform"] = transform
        self.body.append(solid)

    def ball(self, id, bone, centre, radii, swatch, material, role="body", rotation=None):
        """🔮 An ellipsoid with its semi-axes along the world axes (turned by `rotation`)."""
        self.add(id, "ellipsoid", bone, swatch, material, role, {"radii": [r5(x) for x in radii]}, self.place(bone, rotation, centre))

    def block(self, id, bone, centre, size, radius, swatch, material, role="body", rotation=None):
        self.add(id, "box", bone, swatch, material, role, {"size": [r5(x) for x in size], "cornerRadius": radius}, self.place(bone, rotation, centre))

    def rod(self, id, bone, p0, p1, r0, r1, swatch, material, role="body", **extra):
        """🥢 A tapered round rod with ball ends between two world points."""
        self.add(id, "capsule", bone, swatch, material, role, {"p0": self.loc(bone, p0), "p1": self.loc(bone, p1), "r0": r0, "r1": r1, **extra})

    def lathe(self, id, bone, p0, p1, profile, swatch, material, role="body"):
        """🏺 A profile [along, radius] turned about the world line from p0 towards p1."""
        rows, _ = self.basis(bone)
        self.add(id, "revolve", bone, swatch, material, role, {"profile": pts(profile), "axis": [round(x, 6) for x in apply(rows, unit(sub(p1, p0)))], "origin": self.loc(bone, p0)})

    def lathe_local(self, id, bone, p0, p1, profile, swatch, material, role="body"):
        self.add(id, "revolve", bone, swatch, material, role, {"profile": pts(profile), "axis": [round(x, 6) for x in unit(sub(p1, p0))], "origin": [r5(x) for x in p0]})

    def turned(self, id, bone, profile, swatch, material, role="body", flat=None):
        """🪵 A limb turned on the lathe about its own bone."""
        self.add(id, "revolve", bone, swatch, material, role, {"profile": pts(profile), "axis": [1, 0, 0], "origin": [0, 0, 0], **({"lateralScale": flat} if flat else {})})

    def plate(self, id, bone, plane, profile, a, b, swatch, material, role="body", taper=None, holes=None, rotation=None, pivot=(0, 0, 0), at=None):
        """🧱 A world outline on a world plane ("xy" pushed along z, "yz" along x, "zx" along y) from a to b, optionally turned about `pivot` or drawn about its own origin, turned and set down at `at`."""
        at = at or (sub(pivot, apply(rotation, pivot)) if rotation else (0, 0, 0))
        fields = {"profile": pts(profile), "plane": plane, "from": r5(a), "to": r5(b)}
        if holes:
            fields["holes"] = [pts(h) for h in holes]
        if taper:
            fields["taperTo"] = list(taper)
        self.add(id, "extrude", bone, swatch, material, role, fields, self.place(bone, rotation, at))

    def plate_local(self, id, bone, plane, profile, a, b, swatch, material, role="body", taper=None, transform=None):
        """🪟 An outline on a plane of the bone frame ("xy" = u, v pushed along w; "yz" = v, w along u; "zx" = w, u along v)."""
        fields = {"profile": pts(profile), "plane": plane, "from": r5(a), "to": r5(b)}
        if taper:
            fields["taperTo"] = list(taper)
        self.add(id, "extrude", bone, swatch, material, role, fields, transform)

    def along(self, id, bone, sections, swatch, material, role="body", z=0.0, fine=1):
        """🥖 A soft body through sections standing across the world x axis: (x, centre height, half height, half width, squareness)."""
        out = [{"at": [r5(x), r5(y), r5(z)], "rx": r5(h), "ry": r5(w), "exponent": n, "rotation": LIMB} for x, y, h, w, n in fair(sections, fine)]
        self.add(id, "loft", bone, swatch, material, role, {"sections": out, "capStart": True, "capEnd": True}, self.place(bone))

    def upright(self, id, bone, sections, swatch, material, role="body", z=0.0, fine=1):
        """🗼 A soft body through level sections stacked along the world y axis: (y, centre ahead, half depth, half width, squareness)."""
        out = [{"at": [r5(x), r5(y), r5(z)], "rx": r5(w), "ry": r5(d), "exponent": n, "rotation": UPRIGHT} for y, x, d, w, n in fair(sections, fine)]
        self.add(id, "loft", bone, swatch, material, role, {"sections": out, "capStart": True, "capEnd": True}, self.place(bone))

    def soft(self, id, bone, sections, swatch, material, role="body"):
        """🥚 A soft body through sections standing across its own bone: (world centre, half depth, half width, squareness)."""
        out = [{"at": self.loc(bone, c), "rx": rx, "ry": ry, "exponent": n, "rotation": LIMB} for c, rx, ry, n in sections]
        self.add(id, "loft", bone, swatch, material, role, {"sections": out, "capStart": True, "capEnd": True})

    def write(self, decisions, notes=None):
        doc = document(self.asset, self.folder, notes)
        doc["rendition"].setdefault("volumes", {})[self.scale] = {"status": "authored", "denominator": int(self.scale), "body": self.body, "decisions": decisions}
        store(self.folder, doc)
        print("built", self.asset, f"1:{self.scale}", len(self.body), "solids")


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
