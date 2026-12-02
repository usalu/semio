"""📻 Retro-b board: the drawing board and workbench of worker retro-b in one, for one asset at all its scales.

Every number of a rendition is set by hand in the asset script that imports this module (`<slug>.py`); the helpers here only
bend hand-set control points into curves, express a hand-set point, axis or section in the rest frame of the bone that
carries it, and write one part both as the shape of the drawing and as the solid of the body, so the 2D cut-out and the
3D figure are one figure by construction. Nothing is read from the realistic shapes or solids; the study file gives the
rest frames and the valid ranges only. Needs `🗑️generated/retro/b/study-<slug>.json` of `retro-b-study.ts`.
@see ../🎚️retro-scale-rules.md
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
TICKET = HERE.parent
ROOT = TICKET.parents[6]
CATALOG = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog"
TONE = {"cream": 0.92, "mustard": 0.68, "mustard-flat": 0.68, "burnt-orange": 0.5, "burnt-orange-flat": 0.5, "teal": 0.4, "teal-flat": 0.4, "brown-black": 0.1}
CREATED = "2026-11-30"
AUTHOR = "Semio staffage modelling artist (retro)"
LIMB = [0.5, 0.5, 0.5, 0.5]
E, F, P = "elevation", "front", "plan"
ALL = f"{E} {F} {P}"


def r4(v):
    return round(v + 0.0, 4)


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


def mirror(points):
    return [(-x, y) for x, y in reversed(points)]


def flip(points):
    """🪞 Mirror of a plan outline across the centre plane (plan y is the lateral axis)."""
    return [(x, -y) for x, y in reversed(points)]


def taper(length, r0, r1, head=True, tail=False, start=0.0, n=4):
    """🥕 The half profile of a tapered limb: radius r0 at the joint, r1 at the far end, ball ends where asked."""
    ball = lambda at, r, a0, a1: [(at + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (a0 + (a1 - a0) * i / n for i in range(n))]
    points = ball(start, r0, 180, 90) if head else [(start, 0)]
    points += [(start, r0), (length, r1)]
    points += ball(length, r1, 90, 0)[1:] + [(length + r1, 0)] if tail else [(length, 0)]
    return points


def fair(stations, fine):
    """🪶 Hand-set stations of a soft body with `fine` - 1 faired stations between each pair: a cardinal spline through every number of the stations."""
    if fine <= 1:
        return list(stations)
    out = []
    m = len(stations)
    for i in range(m - 1):
        p0, p1, p2, p3 = stations[max(i - 1, 0)], stations[i], stations[i + 1], stations[min(i + 2, m - 1)]
        for j in range(fine):
            t = j / fine
            h = [2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2]
            out.append(tuple(h[0] * p1[k] + h[1] * 0.5 * (p2[k] - p0[k]) + h[2] * p2[k] + h[3] * 0.5 * (p3[k] - p1[k]) for k in range(len(p1))))
    return out + [stations[-1]]


AXES = {"along": ([0, 1, 0], [0, 0, 1], [1, 0, 0]), "upright": ([0, 0, 1], [1, 0, 0], [0, 1, 0])}


class Board:
    """🎨 One asset on the board: the drawing and the body of every scale."""

    def __init__(self, asset, folder):
        self.asset = asset
        self.folder = folder
        study = json.loads((TICKET / "🗑️generated" / "retro" / "b" / f"study-{asset}.json").read_text())
        self.rest = study["rest"]
        self.ranges = {scale: entry["validRange"] for scale, entry in study["scales"].items()}
        self.materials = set(study["materials"])
        self.representations = {}
        self.volumes = {}

    def sheet(self, scale, pen=None):
        """📄 Starts the drawing and the body of one scale."""
        self.scale = str(scale)
        self.pen = pen
        self.views = {E: [], F: [], P: []}
        self.body = []

    def basis(self, bone):
        f = self.rest[bone]
        return [f["u"], f["v"], f["w"]], f["o"]

    def loc(self, bone, p):
        rows, o = self.basis(bone)
        return [r5(x) for x in apply(rows, sub(p, o))]

    def local(self, bone, points):
        """📍 Side-elevation points (ahead, up) of the rest pose in the (u, v) frame of a sagittal bone."""
        rows, o = self.basis(bone)
        return [(dot(rows[0][:2], (x - o[0], y - o[1])), dot(rows[1][:2], (x - o[0], y - o[1]))) for x, y in points]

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

    def shape(self, views, shape):
        for view in views.split():
            if any(s["id"] == shape["id"] for s in self.views[view]):
                raise SystemExit(f"{self.asset} 1:{self.scale} {view}: duplicate {shape['id']}")
            placed = dict(shape)
            if isinstance(placed["z"], tuple):
                placed["z"] = placed["z"][(E, F, P).index(view)]
            self.views[view].append(placed)

    def base(self, id, bone, swatch, z, role="body", filled=True, hatch=None, pen=None, tone=None):
        if bone not in self.rest or swatch not in TONE:
            raise SystemExit(f"{self.asset}: {id} names an unknown bone or swatch")
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": TONE[swatch] if tone is None else tone, "swatch": swatch}
        if hatch:
            shape["hatch"] = hatch
        if pen or self.pen:
            shape["penMm"] = pen or self.pen
        return shape

    def solid(self, id, kind, bone, swatch, material, role, fields, transform=None):
        if any(s["id"] == id for s in self.body):
            raise SystemExit(f"{self.asset} 1:{self.scale}: duplicate solid {id}")
        if bone not in self.rest or material not in self.materials or swatch not in TONE:
            raise SystemExit(f"{self.asset}: solid {id} names an unknown bone, material or swatch")
        solid = {"id": id, "kind": kind, "bone": bone, "material": material, "role": role, "tone": TONE[swatch], "swatch": swatch, **fields}
        if transform:
            solid["transform"] = transform
        self.body.append(solid)

    def poly(self, views, id, bone, points, swatch, z, world=True, closed=True, **kw):
        """✏️ A flat outline of the drawing only. Elevation points are world rest metres (ahead, up) unless `world` is False (bone frame); front (left, up) and plan (ahead, left) are always world rest metres."""
        for view in views.split():
            pts = self.local(bone, points) if view == E and world else points
            self.shape(view, {**self.base(id, bone, swatch, z, filled=kw.pop("filled", closed), **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in pts], "closed": closed})

    def turned(self, id, bone, profile, swatch, material, z, role="body", flat=None, views=ALL, body=True, **kw):
        """🏺 A part turned on the lathe about its own bone: a half profile (along, radius), the same body in the three views and in the round."""
        hint = {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "mirror": True, **({"lateralScale": flat} if flat else {})}
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role=role, **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in profile], "closed": True, "solid": hint})
        if body:
            self.solid(id, "revolve", bone, swatch, material, role, {"profile": [[r5(x), r5(y)] for x, y in profile], "axis": [1, 0, 0], "origin": [0, 0, 0], **({"lateralScale": flat} if flat else {})})

    def loft(self, id, bone, mode, stations, swatch, material, z, role="body", fine=1, side=0.0, views=ALL, body=True, **kw):
        """🥚 A soft body through hand-set sections, the same in the drawing and in the round. `along`: (ahead, centre height, half height, half width, squareness) at the lateral position `side`; `upright`: (height, centre ahead, half depth, half width, squareness) at `side`; `own`: (along the bone, centre on its normal, half depth, half width, squareness) at `side` from the bone; `path`: (ahead, height, half extent across the path in the sagittal plane, half width, squareness) of sections that stand across the path through their centres at `side`."""
        rows, _ = self.basis(bone)
        sections = []
        for s, c, h0, h1, n in fair(stations, fine):
            if mode == "own":
                sections.append({"at": [r5(s), r5(c), r5(side)], "rx": r5(h0), "ry": r5(h1), "exponent": round(n, 3), "rotation": LIMB})
                continue
            if mode == "path":
                sections.append({"at": self.loc(bone, (s, c, side)), "rx": r5(h0), "ry": r5(h1), "exponent": round(n, 3)})
                continue
            a, b, normal = AXES[mode]
            centre = (s, c, side) if mode == "along" else (c, s, side)
            rx, ry = (h0, h1) if mode == "along" else (h1, h0)
            frame = matmul(rows, [[a[i], b[i], normal[i]] for i in range(3)])
            sections.append({"at": self.loc(bone, centre), "rx": r5(rx), "ry": r5(ry), "exponent": round(n, 3), "rotation": quat(frame)})
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role=role, **kw), "kind": "loft", "sections": sections})
        if body:
            self.solid(id, "loft", bone, swatch, material, role, {"sections": sections, "capStart": True, "capEnd": True})

    def slab(self, id, bone, points, z0, z1, swatch, material, z, role="body", world=True, views=ALL, body=True, **kw):
        """🧱 A plate swept across the asset between two lateral rest positions: a side profile (world rest metres, or the bone frame), the same body in the three views and in the round."""
        rows, o = self.basis(bone)
        if abs(rows[2][2]) < 0.999:
            raise SystemExit(f"{self.asset}: slab {id} needs a sagittal bone")
        pts = self.local(bone, points) if world else points
        if views:
            self.shape(views, {**self.base(id, bone, swatch, z, role=role, **kw), "kind": "poly", "points": [[r4(x), r4(y)] for x, y in pts], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}})
        if body:
            self.solid(id, "extrude", bone, swatch, material, role, {"profile": [[r5(x), r5(y)] for x, y in pts], "plane": "xy", "from": r5(z0 - o[2]), "to": r5(z1 - o[2])})

    def ball(self, id, bone, centre, radii, swatch, material, role="body", rotation=None):
        """🔮 An ellipsoid of the body with its semi-axes along the world axes (turned by `rotation`)."""
        self.solid(id, "ellipsoid", bone, swatch, material, role, {"radii": [r5(x) for x in radii]}, self.place(bone, rotation, centre))

    def rod(self, id, bone, p0, p1, r0, r1, swatch, material, role="body"):
        """🥢 A round rod of the body with ball ends between two world points."""
        self.solid(id, "capsule", bone, swatch, material, role, {"p0": self.loc(bone, p0), "p1": self.loc(bone, p1), "r0": r0, "r1": r1})

    def lathe(self, id, bone, p0, p1, profile, swatch, material, role="body"):
        """🏺 A profile [along, radius] of the body turned about the world line from p0 towards p1."""
        rows, _ = self.basis(bone)
        self.solid(id, "revolve", bone, swatch, material, role, {"profile": [[r5(x), r5(y)] for x, y in profile], "axis": [round(x, 6) for x in apply(rows, unit(sub(p1, p0)))], "origin": self.loc(bone, p0)})

    def plate(self, id, bone, plane, profile, a, b, swatch, material, role="body", taper=None, rotation=None, pivot=(0, 0, 0)):
        """🪟 A world outline of the body on a world plane ("xy" pushed along z, "yz" along x, "zx" along y) from a to b, optionally turned about `pivot`."""
        at = sub(pivot, apply(rotation, pivot)) if rotation else (0, 0, 0)
        fields = {"profile": [[r5(x), r5(y)] for x, y in profile], "plane": plane, "from": r5(a), "to": r5(b)}
        if taper:
            fields["taperTo"] = list(taper)
        self.solid(id, "extrude", bone, swatch, material, role, fields, self.place(bone, rotation, at))

    def close(self, drawing, body=None):
        """📕 Ends the scale with its decisions (the drawing's, and the body's when they differ)."""
        self.representations[self.scale] = {"status": "authored", "denominator": int(self.scale), "validRange": self.ranges[self.scale], "geometry": self.views, "decisions": drawing}
        self.volumes[self.scale] = {"status": "authored", "denominator": int(self.scale), "body": self.body, "decisions": body or drawing}
        print(f"{self.asset} 1:{self.scale}", {k: len(v) for k, v in self.views.items()}, len(self.body), "solids")

    def write(self, notes):
        document = {"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": self.asset, "style": "retro", "provenance": {"author": AUTHOR, "method": "handcrafted", "created": CREATED, "notes": notes}, "representations": self.representations, "volumes": self.volumes}}
        target = CATALOG / self.folder / "🎭️styles" / "retro" / "🔣️.json"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(dump(document) + "\n", encoding="utf-8")
        print("wrote", target.relative_to(ROOT))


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
    lines.append("    },")
    lines.append('    "volumes": {')
    volumes = list(rendition["volumes"].items())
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
    lines += ["    }", "  }", "}"]
    return "\n".join(lines)
