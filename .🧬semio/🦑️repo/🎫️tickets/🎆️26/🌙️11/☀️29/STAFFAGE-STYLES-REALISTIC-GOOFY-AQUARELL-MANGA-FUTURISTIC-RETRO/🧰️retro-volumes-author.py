"""📻 Retro volume atelier: the hand-set 3D bodies (`rendition.volumes["50"]`) of the six retro renditions.

Every solid below is modelled by hand for the retro style, in rest-pose world metres (x ahead, y up, z left) or in the
frame of its bone; the helpers only express a hand-set point, axis or section in the rest frame of the bone that carries
it and bend hand-set control points into curves. Nothing is read from the realistic solids or from the 2D shapes.
Run: python3 🧰️retro-volumes-author.py [chair lamp tree car human cat] (needs `🗑️generated/retro-rest.json` of `🧰️retro-rings.ts rest`).
"""
import json
import math
import sys
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
CATALOG = ROOT / "🎓️teaching" / "🏛️architecture" / "🧍️staffage" / "🗂️catalog"
REST = json.loads((TICKET / "🗑️generated" / "retro-rest.json").read_text())
TONE = {"cream": 0.92, "mustard": 0.68, "mustard-flat": 0.68, "burnt-orange": 0.5, "teal": 0.4, "brown-black": 0.1}
LIMB = [0.5, 0.5, 0.5, 0.5]
UPRIGHT = [-0.5, -0.5, -0.5, 0.5]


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


class Bench:
    """🪚 One styled body on the workbench."""

    def __init__(self, asset, folder):
        self.asset = asset
        self.folder = folder
        self.rest = REST[asset]
        self.body = []
        self.materials = {m["id"] for m in json.loads((CATALOG / folder / "🔣️.json").read_text())["asset"]["materials"]}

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

    def write(self, decisions):
        target = CATALOG / self.folder / "🎭️styles" / "retro" / "🔣️.json"
        document = json.loads(target.read_text())
        document["rendition"]["volumes"] = {"50": {"status": "authored", "denominator": 50, "body": self.body, "decisions": decisions}}
        target.write_text(dump(document) + "\n")
        print("wrote", self.asset, len(self.body), "solids")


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


# ───────────────────────────── café chair ─────────────────────────────


def chair():
    b = Bench("cafe-chair", "🛋️furniture/cafe-chair")
    for side, s in (("l", 1), ("r", -1)):
        b.lathe(f"leg-rear-{side}", "leg-rear", (0.0, 0.0, s * 0.205), (0.06, 0.445, s * 0.177), [(0, 0), (0, 0.008), (0.45, 0.021), (0.45, 0)], "brown-black", "steel-tube")
        b.lathe(f"leg-front-{side}", "leg-front", (0.455, 0.0, s * 0.216), (0.435, 0.448, s * 0.184), [(0, 0), (0, 0.008), (0.45, 0.021), (0.45, 0)], "brown-black", "steel-tube")
        b.rod(f"stretcher-{side}", "stretcher", (0.02, 0.15, s * 0.1956), (0.448, 0.15, s * 0.2055), 0.006, 0.006, "brown-black", "steel-tube")
        b.lathe_local(f"back-post-{side}", "back", (0.0, 0.0, s * 0.068), (0.36, -0.01, s * 0.121), [(0, 0), (0, 0.016), (0.365, 0.007), (0.365, 0)], "brown-black", "steel-tube")
    pad = blob([(-0.15, 0.05), (-0.188, 0.10), (-0.212, 0.30), (-0.205, 0.43), (-0.12, 0.474), (0.12, 0.474), (0.205, 0.43), (0.212, 0.30), (0.188, 0.10), (0.15, 0.05), (0.0, 0.045)], 6, 0.4)
    b.plate("seat-under", "seat", "zx", pad, 0.424, 0.449, "teal", "beech-timber", taper=(0.93, 1))
    b.plate("seat", "seat", "zx", pad, 0.449, 0.474, "teal", "beech-timber", taper=(1, 0.9))
    lobe = [(-0.004, 0.424), (0.10, 0.4406), (0.19, 0.42), (0.204, 0.358), (0.185, 0.25), (0.11, 0.188), (-0.004, 0.21), (-0.006, 0.317)]
    for side, s in (("l", 1), ("r", -1)):
        kidney = blob([(s * w, u) for w, u in lobe], 6, 0.42)
        half = math.radians(s * 6)
        b.plate_local(f"back-shell-{side}", "back", "zx", kidney, -0.011, 0.011, "mustard", "beech-timber", transform={"rotation": [round(math.sin(half), 6), 0, 0, round(math.cos(half), 6)], "translation": [0, 0.003, 0]})
        b.add(f"back-button-{side}", "ellipsoid", "back", "brown-black", "steel-tube", "detail", {"radii": [0.012, 0.005, 0.012]}, {"translation": [0.318, -0.026, s * 0.085]})
    b.write(
        {
            "essence": {"en": "Atomic-age café chair in the round: four splayed legs turned as tapers, a teal pillow pad whose seam is the welt, a mustard kidney back bent like a boomerang on a V of two posts.", "de": "Caféstuhl des Atomzeitalters als Körper: vier gespreizte, konisch gedrechselte Beine, ein petrolfarbenes Kissenpolster, dessen Naht der Keder ist, eine senfgelbe Nierenlehne, wie ein Bumerang gebogen, auf einem V aus zwei Stützen."},
            "proportions": {"en": "Seat height, depth, width and overall height as in the drawing; legs taper from 42 mm under the seat to 16 mm at the floor and splay to the side; the back is two lobes turned 12 degrees towards the sitter.", "de": "Sitzhöhe, Tiefe, Breite und Gesamthöhe wie in der Zeichnung; die Beine verjüngen sich von 42 mm unter dem Sitz auf 16 mm am Boden und spreizen seitlich; die Lehne besteht aus zwei um 12 Grad zum Sitzenden gedrehten Lappen."},
            "simplified": {"en": "The pad is two tapered plates meeting at the welt; the kidney is two flat lobes instead of one bent shell; stretchers are plain round rails.", "de": "Das Polster besteht aus zwei verjüngten Platten, die sich am Keder treffen; die Niere aus zwei ebenen Lappen statt einer gebogenen Schale; die Zargen sind einfache Rundstäbe."},
            "omitted": {"en": "Screws, glides, wood grain and weld seams.", "de": "Schrauben, Gleiter, Holzmaserung und Schweissnähte."},
        }
    )


# ───────────────────────────── street lamp ─────────────────────────────


def lamp():
    b = Bench("street-lamp", "🪑️objects/street-lamp")
    foot = blob([(-0.2, -0.25), (-0.25, -0.2), (-0.25, 0.2), (-0.2, 0.25), (0.2, 0.25), (0.25, 0.2), (0.25, -0.2), (0.2, -0.25)], 4, 0.25)
    b.plate("plinth", "foundation", "zx", foot, 0.0, 0.05, "cream", "concrete", role="detail")
    b.plate("plinth-cone", "foundation", "zx", foot, 0.05, 0.15, "cream", "concrete", role="detail", taper=(1, 0.68))
    b.turned("pole", "pole", [(0, 0), (0, 0.12), (5.78, 0.042), (5.78, 0)], "teal", "galv-steel")
    b.turned("pole-sleeve", "pole", [(0, 0), (0, 0.126), (0.88, 0.113), (0.88, 0)], "brown-black", "galv-steel")
    b.turned("pole-band", "pole", [(0.88, 0), (0.88, 0.119), (1.04, 0.116), (1.04, 0)], "mustard", "galv-steel")
    b.ball("finial", "pole", (0, 5.93, 0), (0.07, 0.07, 0.07), "mustard", "galv-steel")
    wing = bez((-0.03, 5.33), (0.25, 5.36), (0.60, 5.56), (0.82, 5.775), 12) + [(0.82, 5.775)] + bez((0.82, 5.845), (0.55, 5.84), (0.25, 5.80), (-0.03, 5.62), 12) + [(-0.03, 5.62)]
    b.plate("arm-boomerang", "arm", "xy", wing, -0.052, 0.052, "mustard", "aluminium-anodised", holes=[arc(0.15, 5.52, 0.05, 0.05, n=16)])
    b.add("head-saucer", "revolve", "head", "teal", "aluminium-anodised", "body", {"profile": pts([(0, 0), (0, 0.105), (0.012, 0.128), (0.025, 0.137), (0.045, 0.122), (0.065, 0.092), (0.08, 0.055), (0.088, 0)]), "axis": [0, 1, 0], "origin": [0.2375, -0.025, 0], "lateralScale": 1.953})
    b.ball("head-lens", "head", (0.96, 5.776, 0), (0.18, 0.028, 0.09), "cream", "polycarbonate", role="detail")
    b.write(
        {
            "essence": {"en": "Atomic street lamp in the round: a turned needle mast on a cream pyramid plinth, a mustard boomerang bracket with a pierced eye, a flying-saucer lantern with a lens underneath.", "de": "Strassenleuchte des Atomzeitalters als Körper: gedrechselter Nadelmast auf cremefarbenem Pyramidensockel, senfgelber Bumerang-Ausleger mit durchbrochenem Auge, Leuchte als fliegende Untertasse mit Linse an der Unterseite."},
            "proportions": {"en": "Height 6 m, outreach and plinth as in the drawing; the mast tapers from 240 mm at the plinth to 84 mm under the finial ball; the saucer is an oval of 535 by 274 mm.", "de": "Höhe 6 m, Ausladung und Sockel wie in der Zeichnung; der Mast verjüngt sich von 240 mm am Sockel auf 84 mm unter der Kugel; die Untertasse ist ein Oval von 535 auf 274 mm."},
            "simplified": {"en": "The bracket is one flat plate 104 mm thick with a real hole; the saucer is one turned oval body instead of the drop of the plan; sleeve and band are turned collars on the mast.", "de": "Der Ausleger ist eine ebene, 104 mm dicke Platte mit echtem Loch; die Untertasse ein gedrechselter ovaler Körper statt des Tropfens im Grundriss; Hülse und Band sind gedrechselte Manschetten am Mast."},
            "omitted": {"en": "The halftone shadow strip of the mast and the crest stroke of the plan (print effects), service door, anchor bolts and screws.", "de": "Der Rasterschattenstreifen des Masts und der Kammstrich des Grundrisses (Druckeffekte), Wartungstür, Ankerbolzen und Schrauben."},
        }
    )


# ───────────────────────────── apple tree ─────────────────────────────

CROWNS = {
    "fol-core-low": ((0.0, 3.42, 0.0), (2.3, 0.95, 3.08), "teal", "apple-leaf-shade"),
    "fol-w1": ((-1.9, 3.35, -0.35), (1.53, 1.08, 2.35), "teal", "apple-leaf-sun"),
    "fol-e1": ((1.86, 3.38, 0.35), (1.53, 1.08, 2.35), "mustard", "apple-leaf-sun"),
    "fol-core-up": ((0.0, 4.45, 0.0), (1.6, 0.9, 2.0), "teal", "apple-leaf-shade"),
    "fol-w2": ((-1.25, 4.78, 0.9), (1.45, 1.12, 1.95), "mustard", "apple-leaf-sun"),
    "fol-e2": ((1.2, 4.95, -0.9), (1.45, 1.17, 1.95), "teal", "apple-leaf-sun"),
    "fol-top": ((0.0, 5.58, 0.0), (1.5, 0.815, 1.8), "teal", "apple-leaf-sun"),
}


def depth(bone, p):
    """🍏 Where a point lies in a crown: below 1 inside, 1 on the skin."""
    c, r = CROWNS[bone][:2]
    return sum(((p[i] - c[i]) / r[i]) ** 2 for i in range(3))


def tree():
    b = Bench("apple-tree", "🌳️vegetation/apple-tree")
    for bone, (centre, radii, swatch, material) in CROWNS.items():
        b.ball(bone.replace("fol-", "crown-"), bone, centre, radii, swatch, material)
    b.turned("root-flare", "root-plate", [(0, 0), (0, 0.6), (0.03, 0.42), (0.09, 0.31), (0.2, 0.245), (0.41, 0.21), (0.41, 0)], "brown-black", "apple-bark")
    b.turned("trunk", "trunk", [(-0.02, 0), (-0.02, 0.21), (1.45, 0.15), (1.45, 0)], "brown-black", "apple-bark")
    b.rod("leader", "ld", (0.0, 1.56, 0), (-0.02, 3.86, 0), 0.15, 0.07, "brown-black", "apple-bark")
    b.rod("leader-tip", "ld-b", (-0.02, 3.76, 0), (-0.045, 5.3, 0), 0.07, 0.012, "brown-black", "apple-bark-young")
    scaffolds = [
        ("limb-w1a", "sc-w1a", (0.0, 1.55, 0.0), (-1.379, 2.707, -0.218), 0.1, 0.055),
        ("limb-w1b", "sc-w1b", (-1.379, 2.707, -0.218), (-2.944, 3.04, -0.218), 0.055, 0.014),
        ("limb-e1a", "sc-e1a", (0.0, 1.6, 0.0), (1.497, 2.77, 0.237), 0.1, 0.055),
        ("limb-e1b", "sc-e1b", (1.497, 2.77, 0.237), (3.062, 3.103, 0.237), 0.055, 0.014),
        ("limb-w2a", "sc-w2a", (-0.004, 2.1, 0.0), (-1.037, 4.042, 0.778), 0.085, 0.05),
        ("limb-w2b", "sc-w2b", (-1.037, 4.042, 0.778), (-2.098, 5.103, 0.778), 0.05, 0.014),
        ("limb-e2a", "sc-e2a", (-0.006, 2.3, 0.0), (1.002, 4.367, -0.76), 0.085, 0.05),
        ("limb-e2b", "sc-e2b", (1.002, 4.367, -0.76), (2.006, 5.482, -0.76), 0.05, 0.014),
        ("spur-w1", "spur-w1", (-2.631, 2.973, -0.218), (-2.735, 3.564, -0.417), 0.022, 0.008),
        ("spur-e1", "spur-e1", (2.749, 3.036, 0.237), (2.853, 3.627, 0.435), 0.022, 0.008),
        ("spur-w2", "spur-w2", (-1.78, 4.785, 0.778), (-2.055, 5.261, 1.338), 0.022, 0.008),
        ("spur-e2", "spur-e2", (1.705, 5.148, -0.76), (1.98, 5.624, -1.289), 0.022, 0.008),
        ("limb-n", "ld", (-0.005, 2.55, 0.0), (0.05, 3.25, 1.78), 0.07, 0.014),
        ("limb-s", "ld", (-0.005, 2.55, 0.0), (-0.05, 3.25, -1.78), 0.07, 0.014),
    ]
    for id, bone, p0, p1, r0, r1 in scaffolds:
        b.rod(id, bone, p0, p1, r0, r1, "brown-black", "apple-twig" if id.startswith("spur") else "apple-bark-young")
    apples = [("fol-w1", -2.75, 3.0, -2.15), ("fol-w1", -1.7, 2.72, 1.53), ("fol-w1", -2.2, 3.85, 1.68), ("fol-e1", 1.5, 2.75, -1.48), ("fol-e1", 2.7, 3.1, 2.22), ("fol-e1", 2.1, 3.9, -1.68), ("fol-w2", -1.9, 4.55, 2.6), ("fol-w2", -0.9, 5.3, 2.56), ("fol-e2", 1.75, 4.6, -2.61), ("fol-e2", 0.95, 5.5, -2.59), ("fol-top", -0.45, 5.95, -1.51), ("fol-top", 0.6, 5.7, 1.63), ("fol-core-low", 0.5, 2.9, 2.49), ("fol-core-low", -0.6, 3.05, -2.72), ("fol-core-up", 0.3, 4.45, 1.96), ("fol-core-up", -0.6, 4.65, -1.8)]
    for i, (bone, x, y, z) in enumerate(apples):
        buried = [o for o in CROWNS if o != bone and depth(o, (x, y, z)) < 0.9]
        if buried or not 0.85 < depth(bone, (x, y, z)) < 1.2:
            print(f"  apple-{i + 1:02d} sits badly: {depth(bone, (x, y, z)):.2f} {buried}")
        b.ball(f"apple-{i + 1:02d}", bone, (x, y, z), (0.105, 0.105, 0.105), "burnt-orange", "apple-fruit")
    almond = bez((-0.26, 0), (-0.1, 0.13), (0.1, 0.13), (0.26, 0), 6) + bez((0.26, 0), (0.1, -0.13), (-0.1, -0.13), (-0.26, 0), 6)
    leaves = [("fol-w1", (-2.5, 3.5, 1.79), (1, 0.45, 0)), ("fol-e1", (2.45, 3.55, -1.79), (1, -0.45, 0)), ("fol-w2", (-1.9, 5.74, 1.42), (1, 0.8, 0)), ("fol-e2", (2.06, 5.81, -1.54), (1, -0.8, 0)), ("fol-top", (0.5, 6.2, 1.0), (1, 0, 0.3)), ("fol-core-low", (-0.9, 3.5, 2.82), (1, 0.27, 0)), ("fol-core-up", (0.9, 4.65, 1.59), (1, -0.27, 0))]
    for i, (bone, p, hint) in enumerate(leaves):
        buried = [o for o in CROWNS if o != bone and depth(o, p) < 0.9]
        if buried or not 0.85 < depth(bone, p) < 1.2:
            print(f"  leaf-{i + 1} sits badly: {depth(bone, p):.2f} {buried}")
        c, r = CROWNS[bone][:2]
        b.plate(f"leaf-{i + 1}", bone, "xy", almond, -0.02, 0.04, "cream", "apple-leaf-sun", role="detail", rotation=facing([(p[k] - c[k]) / r[k] ** 2 for k in range(3)], hint), at=p)
    b.write(
        {
            "essence": {"en": "Lollipop apple tree in the round: seven flat-coloured balls of foliage, teal and mustard in turn, on a brown-black skeleton of tapered limbs, apples as burnt-orange beads and cream almond leaves on the skin of the balls.", "de": "Lolli-Apfelbaum als Körper: sieben Laubkugeln in Flächenfarbe, abwechselnd Petrol und Senfgelb, auf einem braunschwarzen Gerüst konischer Äste, Äpfel als gebranntorange Perlen und cremefarbene Mandelblätter auf der Haut der Kugeln."},
            "proportions": {"en": "Height 6.4 m and crown spread 6.8 by 6.2 m as in the drawing; every ball has the centre and radii of its oval in the three views and rides on its own foliage bone.", "de": "Höhe 6,4 m und Kronenausdehnung 6,8 auf 6,2 m wie in der Zeichnung; jede Kugel hat Mittelpunkt und Radien ihres Ovals in den drei Ansichten und sitzt an ihrem eigenen Laubknochen."},
            "simplified": {"en": "Foliage as ellipsoids, trunk flare turned on the lathe, limbs as straight tapered rods; apples and leaves keep their place in the side view and are pushed sideways onto the skin of their ball, so they can be seen.", "de": "Laub als Ellipsoide, Stammfuss gedrechselt, Äste als gerade konische Stäbe; Äpfel und Blätter behalten ihren Ort in der Seitenansicht und sind seitlich auf die Haut ihrer Kugel geschoben, damit sie sichtbar sind."},
            "omitted": {"en": "Twigs, individual leaves, bark, fruit stalks and the halftone of the two core ovals (a print effect).", "de": "Zweige, einzelne Blätter, Rinde, Fruchtstiele und der Raster der beiden Kernovale (ein Druckeffekt)."},
        }
    )


# ───────────────────────────── city car ─────────────────────────────


def car():
    b = Bench("city-car", "🚜️vehicles/city-car")
    hull = [(-1.955, 0.56, 0.16, 0.62, 4), (-1.93, 0.57, 0.23, 0.84, 4), (-1.84, 0.5725, 0.3225, 0.90, 5), (-1.6, 0.545, 0.355, 0.93, 5), (-0.4, 0.5575, 0.3675, 0.95, 5), (0.9, 0.5725, 0.3825, 0.93, 5), (1.4, 0.545, 0.355, 0.885, 4.5), (1.62, 0.5325, 0.3225, 0.84, 4), (1.80, 0.52, 0.28, 0.72, 3.5), (1.90, 0.51, 0.21, 0.56, 3), (1.955, 0.51, 0.13, 0.34, 2.5), (1.965, 0.51, 0.07, 0.15, 2)]
    b.along("hull", "chassis", hull, "burnt-orange", "paint", fine=4)
    for end, cx, face in (("f", 1.15, 0.925), ("r", -1.3, 0.95)):
        b.plate(f"wheel-well-{end}", "chassis", "xy", arc(cx, 0.3, 0.37, 0.37, 0, 180, 16) + [(cx - 0.37, 0.27), (cx + 0.37, 0.27)], -face, face, "brown-black", "plastic-trim")
    b.along("glasshouse", "chassis", [(0.97, 0.93, 0.05, 0.66, 4), (0.85, 0.98, 0.12, 0.72, 4), (0.65, 1.06, 0.22, 0.76, 4), (0.45, 1.11, 0.29, 0.78, 4), (0.2, 1.125, 0.325, 0.80, 4), (-1.3, 1.12, 0.32, 0.78, 4), (-1.5, 1.07, 0.27, 0.76, 4), (-1.7, 0.93, 0.13, 0.70, 4), (-1.82, 0.85, 0.05, 0.62, 4)], "teal", "glass", role="glazing", fine=3)
    b.along("roof", "chassis", [(0.47, 1.44, 0.016, 0.42, 2.5), (0.3, 1.45, 0.042, 0.58, 2.5), (-0.3, 1.455, 0.055, 0.64, 2.5), (-1.35, 1.445, 0.05, 0.63, 2.5), (-1.5, 1.425, 0.03, 0.56, 2.5)], "cream", "paint", role="detail", fine=4)
    b.along("pillar-b", "chassis", [(-0.37, 1.129, 0.329, 0.807, 4), (-0.27, 1.129, 0.329, 0.807, 4)], "cream", "paint", role="detail")
    b.along("pillar-c", "chassis", [(-1.22, 1.126, 0.326, 0.789, 4), (-1.3, 1.126, 0.326, 0.787, 4), (-1.5, 1.076, 0.276, 0.767, 4)], "cream", "paint", role="detail")
    b.along("door-line", "chassis", [(-0.327, 0.5585, 0.3715, 0.9535, 5), (-0.313, 0.5585, 0.3715, 0.9535, 5)], "brown-black", "plastic-trim", role="detail")
    b.along("flash", "chassis", [(-1.84, 0.62, 0.004, 0.908, 6), (-1.6, 0.635, 0.012, 0.938, 6), (-0.4, 0.665, 0.03, 0.958, 6), (0.9, 0.67, 0.03, 0.938, 6), (1.4, 0.67, 0.03, 0.893, 6), (1.62, 0.67, 0.008, 0.848, 6)], "cream", "paint", fine=4)
    for side, s in (("l", 1), ("r", -1)):
        z0, z1 = sorted((s * 0.83, s * 0.91))
        b.plate(f"fin-{side}", "chassis", "xy", [(-1.30, 0.80), (-1.964, 1.0), (-1.93, 0.70), (-1.5, 0.70)], z0, z1, "burnt-orange", "paint", role="detail")
        z0, z1 = sorted((s * 0.815, s * 0.925))
        b.plate(f"tail-lamp-{side}", "chassis", "xy", [(-1.955, 0.975), (-1.90, 0.965), (-1.89, 0.80), (-1.94, 0.78)], z0, z1, "mustard", "glass", role="detail")
        b.ball(f"headlamp-{side}", "chassis", (1.80, 0.70, s * 0.62), (0.09, 0.105, 0.105), "mustard", "glass", role="detail")
        b.block(f"door-handle-{side}", "chassis", (-0.15, 0.8125, s * 0.953), (0.18, 0.025, 0.02), 0.008, "cream", "alloy", role="detail")
        b.rod(f"bumper-front-{side}", "chassis", (1.93, 0.36, s * 0.36), (1.80, 0.36, s * 0.76), 0.058, 0.058, "cream", "alloy", role="detail")
        b.rod(f"bumper-rear-{side}", "chassis", (-1.925, 0.36, s * 0.45), (-1.875, 0.36, s * 0.82), 0.058, 0.058, "cream", "alloy", role="detail")
    b.rod("bumper-front", "chassis", (1.93, 0.36, -0.36), (1.93, 0.36, 0.36), 0.058, 0.058, "cream", "alloy", role="detail")
    b.rod("bumper-rear", "chassis", (-1.925, 0.36, -0.45), (-1.925, 0.36, 0.45), 0.058, 0.058, "cream", "alloy", role="detail")
    b.ball("grille", "chassis", (1.905, 0.53, 0), (0.07, 0.065, 0.44), "cream", "alloy", role="detail")
    bonnet = blob([(-0.70, 0.02), (-0.70, 0.40), (-0.63, 0.70), (-0.46, 0.86), (-0.2, 0.91), (0.2, 0.91), (0.46, 0.86), (0.63, 0.70), (0.70, 0.40), (0.70, 0.02), (0.0, 0.02)], 5, 0.3)
    b.plate_local("bonnet-lid", "bonnet", "zx", bonnet, -0.026, 0.02, "burnt-orange", "paint", role="detail", taper=(1, 0.97))
    b.plate_local("hatch-lid", "hatch", "xy", [(0.0, 0.0), (0.72, 0.0), (0.74, 0.03), (0.70, 0.055), (0.0, 0.055)], -0.6, 0.6, "cream", "paint", role="detail")
    b.plate_local("hatch-window", "hatch", "xy", [(0.06, -0.006), (0.46, -0.006), (0.46, 0.03), (0.06, 0.03)], -0.5, 0.5, "teal", "glass", role="glazing")
    star = [((0.105 if i % 2 == 0 else 0.03) * math.cos(math.radians(90 + i * 45)), (0.105 if i % 2 == 0 else 0.03) * math.sin(math.radians(90 + i * 45))) for i in range(8)]
    for end, zc in (("f", 0.8675), ("r", 0.8675)):
        for side, s in (("l", 1), ("r", -1)):
            wheel = lambda id, profile, swatch, material, role="body": b.add(f"{id}-{end}{side}", "revolve", f"wheel-{end}", swatch, material, role, {"profile": pts(profile), "axis": [0, 0, s], "origin": [0, 0, s * zc]})
            wheel("tyre", [(-0.0925, 0), (-0.0925, 0.255), (-0.07, 0.3), (0.07, 0.3), (0.0925, 0.255), (0.0925, 0)], "brown-black", "rubber")
            wheel("whitewall", [(0.09, 0), (0.09, 0.215), (0.099, 0.215), (0.099, 0)], "cream", "rubber")
            wheel("hubcap", [(0.095, 0), (0.095, 0.125), (0.108, 0.115), (0.118, 0.07), (0.121, 0)], "mustard", "alloy")
            z0, z1 = sorted((s * (zc + 0.1), s * (zc + 0.123)))
            b.plate_local(f"hub-star-{end}{side}", f"wheel-{end}", "xy", star, z0, z1, "brown-black", "alloy", role="detail")
    b.write(
        {
            "essence": {"en": "Finned bubble car in the round: one soft burnt-orange hull, a teal glass canopy under a cream floating roof, two tail fins with mustard lamps, pontoon headlamps, cream bumper bars and whitewall wheels with a star hubcap in dark round arches.", "de": "Kugelauto mit Flossen als Körper: ein weicher gebranntoranger Rumpf, eine petrolfarbene Glaskuppel unter einem schwebenden cremefarbenen Dach, zwei Heckflossen mit senfgelben Leuchten, Pontonscheinwerfer, cremefarbene Stossstangen und Weisswandräder mit Sternradkappe in dunklen runden Radhäusern."},
            "proportions": {"en": "Length 3.93 m, body width 1.90 m, height 1.50 m, wheelbase and tyre diameter as in the drawing; the wheels stand 0.13 m further out than drawn so they show in front of the round body; bonnet and tailgate are the swept plates of the drawing on their hinges.", "de": "Länge 3,93 m, Karosseriebreite 1,90 m, Höhe 1,50 m, Radstand und Reifendurchmesser wie in der Zeichnung; die Räder stehen 0,13 m weiter aussen als gezeichnet, damit sie vor dem runden Körper sichtbar sind; Motorhaube und Heckklappe sind die gezogenen Platten der Zeichnung an ihren Scharnieren."},
            "simplified": {"en": "The hull is one loft without cut arches, the arches are dark discs standing just proud of it; the glasshouse is one glass body with the B and C pillars as cream hoops; door line and speed flash are thin hoops and bands standing 4 to 8 mm proud.", "de": "Der Rumpf ist ein Loft ohne ausgeschnittene Radhäuser, die Radhäuser sind dunkle Scheiben, die knapp vorstehen; die Verglasung ist ein Glaskörper mit B- und C-Säule als cremefarbenen Reifen; Türfuge und Zierstreifen sind dünne Reifen und Bänder, die 4 bis 8 mm vorstehen."},
            "omitted": {"en": "The halftone of the sill and the ruled tint of the grille (print effects), wiper, door mirrors, exhaust, brakes and number plates.", "de": "Der Raster am Schweller und das Linienraster des Kühlergrills (Druckeffekte), Scheibenwischer, Aussenspiegel, Auspuff, Bremsen und Nummernschilder."},
        }
    )


# ───────────────────────────── standing adult ─────────────────────────────


def human():
    b = Bench("standing-adult", "👤️humans/standing-adult")
    for side, s in (("l", 1), ("r", -1)):
        z = s * 0.085
        b.turned(f"thigh-{side}", f"thigh-{side}", taper(0.41325, 0.084, 0.056), "teal", "denim")
        b.turned(f"shank-{side}", f"shank-{side}", taper(0.345, 0.056, 0.036), "teal", "denim")
        b.turned(f"sock-{side}", f"shank-{side}", [(0.33, 0), (0.33, 0.027), (0.40375, 0.027), (0.40375, 0)], "mustard", "cotton-sock")
        b.turned(f"sleeve-{side}", f"arm-{side}", taper(0.3135, 0.05, 0.039), "burnt-orange", "fleece-sweatshirt", role="detail")
        b.turned(f"forearm-{side}", f"forearm-{side}", taper(0.225, 0.039, 0.029), "burnt-orange", "fleece-sweatshirt", role="detail")
        b.turned(f"hand-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.02), (0.0, 0.024), (0.045, 0.034), (0.085, 0.026), (0.108, 0.0)], "cream", "skin", role="detail", flat=0.5)
        b.along(f"shoe-{side}", f"foot-{side}", [(-0.066, 0.045, 0.045, 0.026, 3), (-0.05, 0.0525, 0.0525, 0.036, 4), (0.0, 0.0525, 0.0525, 0.046, 4), (0.04, 0.0475, 0.0475, 0.046, 4), (0.09, 0.034, 0.034, 0.045, 4), (0.15, 0.02, 0.02, 0.044, 4)], "brown-black", "canvas-sneaker", z=z)
        b.along(f"shoe-tip-{side}", f"toe-{side}", [(0.145, 0.02, 0.02, 0.044, 4), (0.19, 0.011, 0.011, 0.022, 3), (0.213, 0.004, 0.004, 0.005, 2)], "brown-black", "canvas-sneaker", z=z)
        b.ball(f"eye-{side}", "head", (0.113, 1.632, s * 0.03), (0.006, 0.012, 0.009), "brown-black", "hair", role="detail")
    b.upright("hips", "pelvis", [(0.80, -0.005, 0.098, 0.176, 5), (0.90, -0.005, 0.097, 0.174, 5), (0.96, -0.005, 0.092, 0.15, 5), (0.985, -0.005, 0.087, 0.124, 5)], "teal", "denim")
    b.upright("belt", "pelvis", [(0.955, -0.005, 0.096, 0.156, 5), (0.99, -0.005, 0.09, 0.128, 5)], "brown-black", "denim")
    b.upright("torso", "torso", [(0.97, -0.005, 0.083, 0.118, 3.5), (1.16, -0.012, 0.108, 0.156, 3.5), (1.36, -0.016, 0.134, 0.197, 3.5), (1.41, -0.018, 0.128, 0.203, 3.5), (1.46, -0.02, 0.10, 0.188, 3.5), (1.49, -0.02, 0.05, 0.08, 3)], "burnt-orange", "fleece-sweatshirt")
    b.lathe("neck", "neck", (-0.011, 1.44, 0), (0.008, 1.60, 0), [(0, 0), (0, 0.042), (0.161, 0.04), (0.161, 0)], "cream", "skin", role="detail")
    b.lathe("collar", "torso", (-0.011, 1.44, 0), (0.008, 1.60, 0), [(0.03, 0.03), (0.03, 0.078), (0.058, 0.066), (0.075, 0.047), (0.075, 0.03), (0.03, 0.03)], "cream", "fleece-sweatshirt", role="detail")
    b.plate("tie", "torso", "yz", [(1.452, 0.0), (1.40, 0.03), (1.15, 0.012), (1.12, 0.0), (1.15, -0.012), (1.40, -0.03)], 0.1, 0.122, "mustard", "fleece-sweatshirt", rotation=turn("z", -3.8), pivot=(0.1, 1.40, 0))
    b.ball("head", "head", (0.027, 1.616, 0), (0.095, 0.101, 0.079), "cream", "skin", role="detail")
    b.plate("nose", "head", "xy", [(0.116, 1.645), (0.142, 1.60), (0.112, 1.592)], -0.013, 0.013, "cream", "skin", role="detail")
    b.ball("hair", "head", (-0.002, 1.648, 0), (0.088, 0.082, 0.084), "brown-black", "hair", role="detail")
    b.ball("quiff", "head", (0.05, 1.698, 0), (0.055, 0.028, 0.062), "brown-black", "hair", role="detail", rotation=turn("z", 15))
    b.rod("mouth", "head", (0.1, 1.556, -0.02), (0.1, 1.556, 0.02), 0.005, 0.005, "brown-black", "skin", role="detail")
    b.write(
        {
            "essence": {"en": "Mid-century advertising figure in the round: an inverted-wedge burnt-orange torso on tapered teal legs, every limb turned like a table leg, pointed winkle-picker shoes, a pebble head with a brown-black quiff, a mustard tie.", "de": "Werbefigur der Jahrhundertmitte als Körper: gebranntoranger Keiloberkörper auf konischen petrolfarbenen Beinen, jedes Glied wie ein Tischbein gedrechselt, spitze Schuhe, Kieselkopf mit braunschwarzer Tolle, senfgelbe Krawatte."},
            "proportions": {"en": "Stature 1.72 m, joints and limb lengths of the rig; shoulders 0.41 m, waist 0.24 m; limbs taper by a third from joint to joint, exactly the turned bodies of the drawing.", "de": "Körperhöhe 1,72 m, Gelenke und Gliederlängen des Rigs; Schultern 0,41 m, Taille 0,24 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel, genau die gedrechselten Körper der Zeichnung."},
            "simplified": {"en": "Torso and hips are boxy lofts; the hand is one flat mitten; the collar is a turned cone ring instead of the V of the front view; hair is a cap and a quiff of two ellipsoids; the face is two eye beads, a nose wedge and a mouth rod.", "de": "Oberkörper und Hüfte sind kantige Lofts; die Hand ist ein flacher Fäustling; der Kragen ein gedrechselter Kegelring statt des V der Vorderansicht; das Haar eine Kappe und eine Tolle aus zwei Ellipsoiden; das Gesicht zwei Augenperlen, ein Nasenkeil und ein Mundstab."},
            "omitted": {"en": "Fingers, ears, clothing folds and the parting stroke of the plan.", "de": "Finger, Ohren, Kleiderfalten und der Scheitelstrich des Grundrisses."},
        }
    )


# ───────────────────────────── domestic cat ─────────────────────────────


def cat():
    b = Bench("domestic-cat", "🐕️animals/domestic-cat")
    fur = "short-fur"
    for side, s in (("f", 1), ("n", -1)):
        b.turned(f"thigh-h{side}", f"thigh-h{side}", taper(0.098, 0.04, 0.021, tail=True), "mustard-flat", fur)
        b.turned(f"shank-h{side}", f"shank-h{side}", taper(0.104, 0.021, 0.012, tail=True), "mustard-flat", fur)
        b.turned(f"hock-h{side}", f"metatarsus-h{side}", taper(0.07, 0.012, 0.0095, tail=True), "mustard-flat", fur)
        b.turned(f"paw-h{side}", f"paw-h{side}", [(-0.012, 0), (-0.008, 0.01), (0.0, 0.0135), (0.03, 0.0135), (0.04, 0.008), (0.043, 0)], "cream", fur, role="detail")
        b.turned(f"shoulder-f{side}", f"scapula-f{side}", taper(0.0665, 0.03, 0.025, tail=True), "mustard-flat", fur)
        b.turned(f"upper-arm-f{side}", f"humerus-f{side}", taper(0.09, 0.025, 0.016, tail=True), "mustard-flat", fur)
        b.turned(f"forearm-f{side}", f"forearm-f{side}", taper(0.0841, 0.016, 0.0105, tail=True), "mustard-flat", fur)
        b.turned(f"wrist-f{side}", f"metacarpus-f{side}", taper(0.04, 0.0105, 0.0095, tail=True), "mustard-flat", fur)
        b.turned(f"paw-f{side}", f"paw-f{side}", [(-0.012, 0), (-0.008, 0.01), (0.0, 0.0135), (0.028, 0.0135), (0.038, 0.008), (0.041, 0)], "cream", fur, role="detail")
        b.ball(f"eye-{side}", "head", (0.394, 0.052, s * 0.021), (0.014, 0.009, 0.009), "teal", "cornea", role="detail")
        b.ball(f"pupil-{side}", "head", (0.399, 0.052, s * 0.0282), (0.0022, 0.0065, 0.002), "brown-black", "cornea", role="texture")
        b.plate_local(f"ear-{side}", f"ear-{side}", "yz", [(-0.016, s * 0.004), (0.012, s * -0.016), (0.008, s * 0.024)], -0.008, 0.049, "mustard-flat", fur, taper=(1, 0))
        b.plate_local(f"ear-{side}-inner", f"ear-{side}", "yz", [(-0.0145, s * 0.004), (0.0035, s * -0.008), (0.001, s * 0.016)], -0.004, 0.036, "burnt-orange", "bare-skin", role="texture", taper=(1, 0))
        b.rod(f"whisker-{side}-up", "head", (0.416, 0.022, s * 0.01), (0.4, 0.03, s * 0.064), 0.0012, 0.0012, "brown-black", fur, role="detail", slender=True)
        b.rod(f"whisker-{side}-low", "head", (0.416, 0.02, s * 0.01), (0.4, 0.008, s * 0.062), 0.0012, 0.0012, "brown-black", fur, role="detail", slender=True)
    b.along("rump", "pelvis", [(-0.04, -0.018, 0.022, 0.02, 2.4), (-0.012, -0.03, 0.05, 0.042, 2.4), (0.06, -0.035, 0.06, 0.05, 2.4)], "mustard", fur)
    b.along("loin", "lumbar", [(0.04, -0.034, 0.058, 0.05, 2.4), (0.175, -0.046, 0.07, 0.06, 2.4)], "mustard", fur)
    b.along("ribs", "thorax-a", [(0.165, -0.046, 0.07, 0.06, 2.4), (0.252, -0.05, 0.072, 0.059, 2.4), (0.29, -0.046, 0.058, 0.05, 2.2), (0.318, -0.042, 0.03, 0.028, 2.2)], "mustard", fur)
    b.soft("neck", "neck", [((0.275, -0.045, 0), 0.05, 0.04, 2.2), ((0.288, -0.03, 0), 0.046, 0.036, 2.2), ((0.345, 0.03, 0), 0.036, 0.032, 2.2), ((0.352, 0.04, 0), 0.034, 0.03, 2.2)], "mustard-flat", fur)
    radii = [0.017, 0.0135, 0.012, 0.011, 0.0098, 0.0075]
    lengths = [0.064, 0.064, 0.063, 0.059, 0.05]
    for i in range(5):
        b.turned(f"tail-{i + 1}", f"tail-{i + 1}", taper(lengths[i], radii[i], radii[i + 1], tail=True), "brown-black" if i == 4 else "mustard-flat", fur)
    stripes = [("lumbar", 0.065, -0.0065, 0.033, 0.049), ("lumbar", 0.115, -0.008, 0.035, 0.054), ("lumbar", 0.165, -0.010, 0.037, 0.0575), ("thorax-a", 0.215, -0.011, 0.037, 0.057)]
    for i, (bone, x, yc, half, wide) in enumerate(stripes):
        b.along(f"stripe-{i + 1}", bone, [(x - 0.011, yc, half, wide, 2.4), (x + 0.011, yc, half, wide, 2.4)], "brown-black", fur, role="texture")
    b.ball("bib", "thorax-b", (0.302, -0.064, 0), (0.024, 0.042, 0.026), "cream", fur, role="texture")
    b.along("head", "head", [(0.326, 0.045, 0.014, 0.02, 2.2), (0.335, 0.043, 0.03, 0.034, 2.2), (0.356, 0.04, 0.042, 0.041, 2.2), (0.385, 0.037, 0.036, 0.033, 2.2), (0.41, 0.032, 0.02, 0.017, 2.2), (0.428, 0.029, 0.008, 0.007, 2)], "mustard-flat", fur, fine=3)
    b.along("muzzle", "head", [(0.39, 0.022, 0.018, 0.019, 2.2), (0.41, 0.024, 0.019, 0.0185, 2.2), (0.426, 0.026, 0.012, 0.011, 2.2), (0.431, 0.027, 0.004, 0.004, 2)], "cream", fur, role="texture")
    b.ball("nose", "head", (0.4305, 0.034, 0), (0.004, 0.004, 0.006), "brown-black", "bare-skin", role="texture")
    b.ball("chin", "jaw", (0.385, 0.004, 0), (0.027, 0.008, 0.017), "cream", fur, role="texture")
    b.write(
        {
            "essence": {"en": "Mid-century cat in the round, like a glazed ceramic figure: a sleek mustard body, limbs and tail turned as tapers, a wedge head with pyramid ears and teal almond eyes, brown-black saddle stripes and tail tip, cream paws, bib and muzzle.", "de": "Katze der Jahrhundertmitte als Körper, wie eine glasierte Keramikfigur: schlanker senfgelber Leib, Glieder und Schwanz als gedrechselte Kegel, Keilkopf mit Pyramidenohren und petrolfarbenen Mandelaugen, braunschwarze Sattelstreifen und Schwanzspitze, cremefarbene Pfoten, Latz und Schnauze."},
            "proportions": {"en": "Shoulder height, body length and width as in the drawing; every joint of the rig stays where it is and every limb segment is the turned body of the drawing, so walk, sit and stretch move as authored.", "de": "Schulterhöhe, Körperlänge und Breite wie in der Zeichnung; jedes Gelenk des Rigs bleibt an seinem Platz und jedes Gliedsegment ist der gedrechselte Körper der Zeichnung, sodass Gang, Sitzen und Strecken wie gezeichnet ablaufen."},
            "simplified": {"en": "Trunk as three soft bodies along the spine with rounded rump and chest; the tabby coat is four hoops that surface only on the back and fade into the flanks as wedges; ears are three-sided pyramids; eyes and pupils are beads.", "de": "Rumpf als drei weiche Körper entlang der Wirbelsäule mit gerundetem Hinterteil und Brust; das Tigerfell besteht aus vier Reifen, die nur am Rücken auftauchen und als Keile in den Flanken auslaufen; die Ohren sind dreiseitige Pyramiden; Augen und Pupillen sind Perlen."},
            "omitted": {"en": "Toes, claws, fur texture and the brow chevron of the plan; the whiskers are four thin rods.", "de": "Zehen, Krallen, Fellstruktur und der Stirnwinkel des Grundrisses; die Schnurrhaare sind vier dünne Stäbe."},
        }
    )


if __name__ == "__main__":
    makers = {"chair": chair, "lamp": lamp, "tree": tree, "car": car, "human": human, "cat": cat}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
