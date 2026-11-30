"""📻 Retro atelier: the hand-set drawing of the retro style document and of the six approval renditions.

Every coordinate below is drawn by hand for the retro style (rest-pose model metres); the helpers only bend hand-set
control points into curves and express a side-elevation point in the frame of its bone. Nothing is read from the
realistic shapes. Run through `🧰️retro-build.sh` (needs `🗑️generated/retro-rest.json` of `🧰️retro-rings.ts rest`).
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
CREATED = "2026-11-29"
AUTHOR = "Semio staffage modelling artist (retro)"


def r4(v):
    return round(v + 0.0, 4)


def vec(v):
    return (v["x"], v["y"]) if isinstance(v, dict) else (v[0], v[1])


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
        out.append((sum(k[j] * p[0] for j, p in enumerate((p0, c1, c2, p3))), sum(k[j] * p[1] for j, p in enumerate((p0, c1, c2, p3)))))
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


class Atelier:
    """🎨 One rendition on the drawing board."""

    def __init__(self, asset, folder, pen=None):
        self.pen = pen
        self.asset = asset
        self.folder = folder
        self.rest = REST[asset]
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

    def write(self, notes, decisions):
        document = {
            "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",
            "version": "semio.staffage-style/v1",
            "rendition": {
                "asset": self.asset,
                "style": "retro",
                "provenance": {"author": AUTHOR, "method": "handcrafted", "created": CREATED, "notes": notes},
                "representations": {"50": {"status": "authored", "denominator": 50, "validRange": {"minDenominator": 20, "maxDenominator": 75}, "geometry": self.views, "decisions": decisions}},
            },
        }
        target = CATALOG / self.folder / "🎭️styles" / "retro" / "🔣️.json"
        target.parent.mkdir(parents=True, exist_ok=True)
        volumes = json.loads(target.read_text())["rendition"].get("volumes") if target.exists() else None
        target.write_text(dump(document, volumes) + "\n")
        print("wrote", self.asset, {k: len(v) for k, v in self.views.items()})


def dump(document, volumes=None):
    """🗞️ The rendition as JSON with one shape per line; the 3D `volumes` of `🧰️retro-volumes-author.py` are carried over, one solid per line."""
    compact = lambda value: json.dumps(value, ensure_ascii=False, separators=(", ", ": "))
    rendition = document["rendition"]
    representation = rendition["representations"]["50"]
    lines = ["{", f'  "$schema": {compact(document["$schema"])},', f'  "version": {compact(document["version"])},', '  "rendition": {', f'    "asset": {compact(rendition["asset"])},', f'    "style": {compact(rendition["style"])},', f'    "provenance": {compact(rendition["provenance"])},', '    "representations": {', '      "50": {']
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
    lines += ["        }", "      }", "    }" + ("," if volumes else "")]
    if volumes:
        lines.append('    "volumes": {')
        for s, (scale, volume) in enumerate(volumes.items()):
            lines.append(f'      "{scale}": {{')
            lines += [f'        "{key}": {compact(volume[key])},' for key in ("status", "denominator")]
            lines.append('        "body": [')
            lines += [f"          {compact(solid)}{',' if i < len(volume['body']) - 1 else ''}" for i, solid in enumerate(volume["body"])]
            lines += ["        ],", '        "decisions": {']
            decided = list(volume["decisions"].items())
            lines += [f'          "{key}": {compact(value)}{"," if i < len(decided) - 1 else ""}' for i, (key, value) in enumerate(decided)]
            lines += ["        }", "      }" + ("," if s < len(volumes) - 1 else "")]
        lines.append("    }")
    lines += ["  }", "}"]
    return "\n".join(lines)


def taper(length, r0, r1, head=True, tail=False, start=0.0):
    """🥕 The half profile of a tapered limb: radius r0 at the joint, r1 at the far end, ball ends where asked."""
    ball = lambda at, r, a0, a1: [(at + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (a0 + (a1 - a0) * i / 4 for i in range(4))]
    points = ball(start, r0, 180, 90) if head else [(start, 0)]
    points += [(start, r0), (length, r1)]
    points += ball(length, r1, 90, 0)[1:] + [(length + r1, 0)] if tail else [(length, 0)]
    return points


# ───────────────────────────── style document ─────────────────────────────


def style():
    document = {
        "$schema": "../../../🧬️schema/🎭️style/🔣️.json",
        "version": "semio.staffage-style/v1",
        "style": {
            "id": "retro",
            "title": {"en": "Retro", "de": "Retro"},
            "summary": {
                "en": "Mid-century print illustration of the 1950s and 60s: flat spot colours in mustard, teal and burnt orange on cream paper, a brown-black key plate printed slightly out of register, halftone dots on the shadow side, and atomic-age geometry with tapered legs, triangular torsos, boomerang and kidney shapes, lollipop trees and finned cars.",
                "de": "Druckillustration der 1950er- und 60er-Jahre: flächige Schmuckfarben in Senfgelb, Petrol und Gebranntorange auf cremefarbenem Papier, eine braunschwarze Konturplatte mit leichtem Passerversatz, Rasterpunkte auf der Schattenseite und die Geometrie des Atomzeitalters mit konischen Beinen, dreieckigen Oberkörpern, Bumerang- und Nierenformen, Lollibäumen und Autos mit Heckflossen.",
            },
            "rendition": "file",
            "envelope": {"tolerance": 0.1},
            "pens": {"50": {"body": 0.28, "detail": 0.2, "texture": 0.13, "glazing": 0.13, "ground": 0.4}},
            "hatches": [
                {"id": "shade", "title": {"en": "Halftone shade", "de": "Rasterschatten"}, "pattern": "dots", "angleDeg": 45, "spacingMm": 0.45, "penMm": 0.16},
                {"id": "rule", "title": {"en": "Ruled tint", "de": "Linienraster"}, "pattern": "lines", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.18},
            ],
            "swatches": {
                "cream": {"title": {"en": "Cream", "de": "Creme"}, "light": "#f3e3b8", "dark": "#efe0b9", "treated": False},
                "mustard": {"title": {"en": "Mustard", "de": "Senfgelb"}, "light": "#dba21c", "dark": "#e6b033", "treated": True},
                "mustard-flat": {"title": {"en": "Mustard, solid", "de": "Senfgelb, Vollton"}, "light": "#dba21c", "dark": "#e6b033", "treated": False},
                "teal": {"title": {"en": "Teal", "de": "Petrol"}, "light": "#1c8582", "dark": "#2e9f9a", "treated": True},
                "burnt-orange": {"title": {"en": "Burnt orange", "de": "Gebranntorange"}, "light": "#cb5422", "dark": "#dd6a36", "treated": True},
                "brown-black": {"title": {"en": "Brown-black", "de": "Braunschwarz"}, "light": "#2d1e15", "dark": "#7a6250", "treated": False},
            },
            "ink": {"light": "#2d1e15", "dark": "#f3e3b8"},
            "paper": {"light": "#fbf4e2", "dark": "#211710"},
            "paint": {
                "fill": {"kind": "halftone", "spacingMm": 0.4, "angleDeg": 45, "misregisterMm": 0.22},
                "outline": {"factor": 1, "cap": "round", "join": "round", "texture": "uniform", "roles": ["detail"], "lineRoles": ["body", "detail", "glazing"]},
                "light": {"azimuthDeg": 135},
            },
        },
    }
    target = CATALOG / "🎭️styles" / "retro" / "🔣️.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n")
    print("wrote style retro")


# ───────────────────────────── café chair ─────────────────────────────


def chair():
    a = Atelier("cafe-chair", "🛋️furniture/cafe-chair")
    E, F, P = "elevation", "front", "plan"
    a.poly(E, "leg-rear", "leg-rear", [(0.004, -0.008), (0.449, -0.021), (0.449, 0.021), (0.004, 0.008)], "brown-black", 1, world=False)
    a.poly(E, "leg-front", "leg-front", [(0.004, -0.008), (0.4481, -0.021), (0.4481, 0.021), (0.004, 0.008)], "brown-black", 1.1, world=False)
    a.poly(E, "stretcher", "stretcher", [(0.004, -0.006), (0.4242, -0.006), (0.4242, 0.006), (0.004, 0.006)], "brown-black", 0.9, world=False)
    a.poly(E, "back-post", "back", [(0.0, -0.016), (0.40, -0.007), (0.40, 0.007), (0.0, 0.016)], "brown-black", 1.2, world=False)
    seat_side = [(0.046, 0.428), (0.40, 0.424)] + bez((0.40, 0.424), (0.455, 0.424), (0.478, 0.436), (0.474, 0.452), 6) + bez((0.474, 0.452), (0.47, 0.468), (0.43, 0.474), (0.36, 0.474), 6) + [(0.36, 0.474), (0.09, 0.467), (0.05, 0.458)]
    a.poly(E, "seat", "seat", seat_side, "teal", 2)
    a.poly(E, "seat-welt", "seat", [(0.06, 0.444), (0.455, 0.447)], "brown-black", 2.1, closed=False, role="detail", pen=0.13)
    back_side = bez((0.036, 0.625), (0.016, 0.69), (0.004, 0.77), (-0.002, 0.845), 8) + bez((-0.002, 0.845), (-0.003, 0.868), (-0.006, 0.882), (-0.012, 0.882), 4) + bez((-0.012, 0.882), (-0.016, 0.80), (-0.004, 0.70), (0.014, 0.622), 8) + bez((0.014, 0.622), (0.02, 0.612), (0.034, 0.614), (0.036, 0.625), 3)
    a.poly(E, "back-shell", "back", back_side, "mustard", 3)

    for side, s in (("l", 1), ("r", -1)):
        a.poly(F, f"leg-rear-{side}", "leg-rear", [(s * 0.199, 0), (s * 0.211, 0), (s * 0.196, 0.445), (s * 0.158, 0.445)], "brown-black", 1)
        a.poly(F, f"leg-front-{side}", "leg-front", [(s * 0.209, 0), (s * 0.2225, 0), (s * 0.205, 0.448), (s * 0.163, 0.448)], "brown-black", 2)
        a.poly(F, f"back-post-{side}", "back", [(s * 0.052, 0.445), (s * 0.084, 0.445), (s * 0.128, 0.80), (s * 0.114, 0.80)], "brown-black", 3)
    seat_front = [(-0.19, 0.424), (0.19, 0.424)] + bez((0.19, 0.424), (0.212, 0.426), (0.216, 0.44), (0.214, 0.452), 5) + bez((0.214, 0.452), (0.21, 0.468), (0.19, 0.474), (0.16, 0.474), 5) + [(0.16, 0.474), (-0.16, 0.474)] + bez((-0.16, 0.474), (-0.19, 0.474), (-0.21, 0.468), (-0.214, 0.452), 5) + bez((-0.214, 0.452), (-0.216, 0.44), (-0.212, 0.426), (-0.19, 0.424), 5)
    a.poly(F, "seat", "seat", seat_front, "teal", 4)
    a.poly(F, "seat-welt", "seat", [(-0.2, 0.446), (0.2, 0.446)], "brown-black", 4.1, closed=False, role="detail", pen=0.13)
    kidney = blob([(-0.204, 0.80), (-0.19, 0.862), (-0.10, 0.883), (0.0, 0.868), (0.10, 0.883), (0.19, 0.862), (0.204, 0.80), (0.185, 0.69), (0.11, 0.628), (0.0, 0.648), (-0.11, 0.628), (-0.185, 0.69)], 6, 0.42)
    a.poly(F, "back-shell", "back", kidney, "mustard", 5)
    a.poly(F, "back-button-l", "back", arc(-0.085, 0.76, 0.012, 0.012, n=10), "brown-black", 5.1)
    a.poly(F, "back-button-r", "back", arc(0.085, 0.76, 0.012, 0.012, n=10), "brown-black", 5.1)

    for side, s in (("l", 1), ("r", -1)):
        a.poly(P, f"leg-rear-{side}", "leg-rear", arc(-0.001, s * 0.2, 0.011, 0.011, n=10), "brown-black", 1)
        a.poly(P, f"leg-front-{side}", "leg-front", arc(0.455, s * 0.2115, 0.011, 0.011, n=10), "brown-black", 1)
        a.poly(P, f"stretcher-{side}", "stretcher", [(0.02, s * 0.196), (0.448, s * 0.205), (0.448, s * 0.211), (0.02, s * 0.202)], "brown-black", 0.9)
    seat_plan = blob([(0.05, -0.15), (0.10, -0.188), (0.30, -0.212), (0.43, -0.205), (0.474, -0.12), (0.474, 0.12), (0.43, 0.205), (0.30, 0.212), (0.10, 0.188), (0.05, 0.15), (0.045, 0.0)], 6, 0.4)
    a.poly(P, "seat", "seat", seat_plan, "teal", 2)
    a.poly(P, "seat-welt", "seat", bez((0.10, -0.14), (0.30, -0.19), (0.44, -0.16), (0.44, 0.0), 8) + bez((0.44, 0.0), (0.44, 0.16), (0.30, 0.19), (0.10, 0.14), 8, last=True), "brown-black", 2.1, closed=False, role="detail", pen=0.13)
    boomerang = bez((0.07, -0.196), (0.005, -0.15), (-0.01, -0.06), (-0.012, 0.0), 9) + bez((-0.012, 0.0), (-0.01, 0.06), (0.005, 0.15), (0.07, 0.196), 9) + bez((0.07, 0.196), (0.078, 0.204), (0.068, 0.208), (0.058, 0.2), 3) + bez((0.058, 0.2), (0.03, 0.13), (0.024, 0.06), (0.024, 0.0), 9) + bez((0.024, 0.0), (0.024, -0.06), (0.03, -0.13), (0.058, -0.2), 9) + bez((0.058, -0.2), (0.068, -0.208), (0.078, -0.204), (0.07, -0.196), 3)
    a.poly(P, "back-shell", "back", boomerang, "mustard", 3)
    a.write(
        {"en": "Drawn as a 1950s café chair: splayed tapered legs, a teal seat pad and a mustard kidney back on a V of two posts.", "de": "Als Caféstuhl der 1950er gezeichnet: gespreizte konische Beine, petrolfarbenes Sitzpolster und senfgelbe Nierenlehne auf einem V aus zwei Stützen."},
        {
            "essence": {"en": "Atomic-age café chair: four splayed tapered legs, a soft teal pad, a mustard kidney back.", "de": "Caféstuhl des Atomzeitalters: vier gespreizte konische Beine, weiches petrolfarbenes Polster, senfgelbe Nierenlehne."},
            "proportions": {"en": "Seat height, depth and overall width and height as measured; legs taper from 42 mm under the seat to 16 mm at the floor; the back is a kidney 0.41 m wide.", "de": "Sitzhöhe, Tiefe sowie Gesamtbreite und -höhe wie gemessen; die Beine verjüngen sich von 42 mm unter dem Sitz auf 16 mm am Boden; die Lehne ist eine 0,41 m breite Niere."},
            "simplified": {"en": "Seat frame and apron merged into one pad; the back panel and rails merged into one kidney shell; stretchers as plain side rails.", "de": "Sitzrahmen und Zarge zu einem Polster verschmolzen; Lehnenbrett und Riegel zu einer Nierenschale; Zargen als einfache Seitenstreben."},
            "omitted": {"en": "Screws, glides, wood grain and weld seams.", "de": "Schrauben, Gleiter, Holzmaserung und Schweissnähte."},
        },
    )


# ───────────────────────────── street lamp ─────────────────────────────


def lamp():
    a = Atelier("street-lamp", "🪑️objects/street-lamp")
    E, F, P = "elevation", "front", "plan"
    foot = [(-0.25, 0), (0.25, 0), (0.25, 0.05), (0.17, 0.15), (-0.17, 0.15), (-0.25, 0.05)]
    a.poly(f"{E} {F}", "plinth", "foundation", foot, "cream", 1, role="detail")
    pole = [(-0.12, 0.12), (0.12, 0.12), (0.042, 5.9), (-0.042, 5.9)]
    a.poly(f"{E} {F}", "pole", "pole", pole, "teal", 2)
    shade = [(0.035, 1.0), (0.105, 1.0), (0.042, 5.9), (0.012, 5.9)]
    a.poly(f"{E} {F}", "pole-shade", "pole", shade, "teal", 2.1, hatch="shade")
    sleeve = [(-0.12, 0.12), (0.12, 0.12), (0.107, 1.0), (-0.107, 1.0)]
    a.poly(f"{E} {F}", "pole-sleeve", "pole", sleeve, "brown-black", 2.2)
    band = [(-0.108, 1.0), (0.108, 1.0), (0.105, 1.16), (-0.105, 1.16)]
    a.poly(f"{E} {F}", "pole-band", "pole", band, "mustard", 2.3)
    a.poly(f"{E} {F}", "finial", "pole", arc(0, 5.93, 0.07, 0.07, n=16), "mustard", 2.4)
    wing = bez((-0.03, 5.33), (0.25, 5.36), (0.60, 5.56), (0.82, 5.775), 12) + [(0.82, 5.775), (0.82, 5.845)] + bez((0.82, 5.845), (0.55, 5.84), (0.25, 5.80), (-0.03, 5.62), 12) + [(-0.03, 5.62)]
    a.poly(E, "arm-boomerang", "arm", wing, "mustard", 3)
    a.poly(E, "arm-eye", "arm", arc(0.13, 5.52, 0.05, 0.05, n=12), "cream", 3.1, role="detail")
    saucer = [(0.69, 5.80)] + bez((0.69, 5.80), (0.76, 5.85), (0.84, 5.863), (0.96, 5.863), 6) + bez((0.96, 5.863), (1.08, 5.863), (1.17, 5.85), (1.225, 5.80), 6) + [(1.225, 5.80), (1.17, 5.775), (0.745, 5.775)]
    a.poly(E, "head-saucer", "head", saucer[1:], "teal", 4)
    lens = [(0.78, 5.775), (1.14, 5.775)] + bez((1.14, 5.775), (1.08, 5.74), (0.84, 5.74), (0.78, 5.775), 8)
    a.poly(E, "head-lens", "head", lens, "cream", 4.1, role="detail")

    a.poly(F, "arm-boomerang", "arm", [(-0.03, 5.33), (0.03, 5.33), (0.05, 5.80), (0.03, 5.845), (-0.03, 5.845), (-0.05, 5.80)], "mustard", 3)
    saucer_f = bez((-0.137, 5.80), (-0.10, 5.85), (-0.05, 5.863), (0.0, 5.863), 6) + bez((0.0, 5.863), (0.05, 5.863), (0.10, 5.85), (0.137, 5.80), 6) + [(0.137, 5.80), (0.105, 5.775), (-0.105, 5.775)]
    a.poly(F, "head-saucer", "head", saucer_f, "teal", 4)
    a.poly(F, "head-lens", "head", [(-0.09, 5.775), (0.09, 5.775)] + bez((0.09, 5.775), (0.06, 5.74), (-0.06, 5.74), (-0.09, 5.775), 8), "cream", 4.1, role="detail")

    plinth = blob([(-0.25, -0.2), (-0.2, -0.25), (0.2, -0.25), (0.25, -0.2), (0.25, 0.2), (0.2, 0.25), (-0.2, 0.25), (-0.25, 0.2)], 4, 0.25)
    a.poly(P, "plinth", "foundation", plinth, "cream", 1, role="detail")
    a.poly(P, "pole-sleeve", "pole", arc(0, 0, 0.12, 0.12, n=20), "brown-black", 2)
    a.poly(P, "arm-boomerang", "arm", [(0.0, -0.05), (0.82, -0.03), (0.82, 0.03), (0.0, 0.05)], "mustard", 3)
    a.poly(P, "finial", "pole", arc(0, 0, 0.07, 0.07, n=16), "mustard", 3.2)
    drop = blob([(0.69, 0.0), (0.76, -0.085), (0.92, -0.137), (1.10, -0.118), (1.205, -0.05), (1.225, 0.0), (1.205, 0.05), (1.10, 0.118), (0.92, 0.137), (0.76, 0.085)], 5, 0.42)
    a.poly(P, "head-saucer", "head", drop, "teal", 4)
    a.poly(P, "head-crest", "head", bez((0.80, -0.04), (0.95, -0.085), (1.08, -0.07), (1.15, 0.0), 8, last=True), "cream", 4.1, closed=False, role="detail")
    a.write(
        {"en": "Drawn as a mid-century street lamp: a tapered teal mast on a cream plinth, a mustard boomerang bracket and a flying-saucer lantern.", "de": "Als Strassenleuchte der Jahrhundertmitte gezeichnet: konischer petrolfarbener Mast auf cremefarbenem Sockel, senfgelber Bumerang-Ausleger und Leuchte als fliegende Untertasse."},
        {
            "essence": {"en": "Atomic street lamp: needle mast, boomerang bracket, saucer lantern with a glowing lens.", "de": "Atomzeitalter-Strassenleuchte: Nadelmast, Bumerang-Ausleger, Untertassenleuchte mit leuchtender Linse."},
            "proportions": {"en": "Height 6 m, outreach and plinth as measured; the mast tapers from 240 mm at the plinth to 84 mm under the finial.", "de": "Höhe 6 m, Ausladung und Sockel wie gemessen; der Mast verjüngt sich von 240 mm am Sockel auf 84 mm unter der Kugel."},
            "simplified": {"en": "Bracket and strut merged into one boomerang with a pierced eye; luminaire housing, gear tray and glass merged into saucer and lens; the shadow of the mast is one halftone strip.", "de": "Ausleger und Strebe zu einem Bumerang mit Auge verschmolzen; Leuchtengehäuse, Geräteträger und Glas zu Untertasse und Linse; der Mastschatten ist ein Rasterstreifen."},
            "omitted": {"en": "Service door, anchor bolts, cable entry and fixing screws.", "de": "Wartungstür, Ankerbolzen, Kabeleinführung und Befestigungsschrauben."},
        },
    )


# ───────────────────────────── apple tree ─────────────────────────────


def tree():
    a = Atelier("apple-tree", "🌳️vegetation/apple-tree")
    E, F, P = "elevation", "front", "plan"
    crowns = [
        ("fol-core-low", (0.0, 3.42, 0.0), (2.3, 0.95, 3.08), "teal", 1.0, "shade"),
        ("fol-w1", (-1.9, 3.35, -0.35), (1.53, 1.08, 2.35), "teal", 2.0, None),
        ("fol-e1", (1.86, 3.38, 0.35), (1.53, 1.08, 2.35), "mustard", 2.1, None),
        ("fol-core-up", (0.0, 4.45, 0.0), (1.6, 0.9, 2.0), "teal", 3.0, "shade"),
        ("fol-w2", (-1.25, 4.78, 0.9), (1.45, 1.12, 1.95), "mustard", 4.0, None),
        ("fol-e2", (1.2, 4.95, -0.9), (1.45, 1.17, 1.95), "teal", 4.1, None),
        ("fol-top", (0.0, 5.58, 0.0), (1.5, 0.815, 1.8), "teal", 5.0, None),
    ]
    for bone, (cx, cy, cz), (rx, ry, rz), swatch, z, hatch in crowns:
        name = bone.replace("fol-", "crown-")
        a.poly(E, name, bone, arc(cx, cy, rx, ry, n=36), swatch, z, hatch=hatch)
        a.poly(F, name, bone, arc(cz, cy, rz, ry, n=36), swatch, z, hatch=hatch)
    for bone, (cx, cy, cz), (rx, ry, rz), swatch, z, hatch in sorted(crowns, key=lambda c: c[1][1]):
        a.poly(P, bone.replace("fol-", "crown-"), bone, arc(cx, cz, rx, rz, n=36), swatch, 1 + cy, hatch=hatch)

    a.poly(f"{E} {F}", "root-flare", "root-plate", [(-0.6, 0), (0.6, 0)] + bez((0.6, 0), (0.33, 0.06), (0.23, 0.2), (0.21, 0.41), 6, last=True) + bez((-0.21, 0.41), (-0.23, 0.2), (-0.33, 0.06), (-0.6, 0), 6), "brown-black", 6)
    a.poly(f"{E} {F}", "trunk", "trunk", [(-0.21, 0.33), (0.21, 0.33), (0.15, 1.8), (-0.15, 1.8)], "brown-black", 6.1)
    a.poly(f"{E} {F}", "leader", "ld", [(-0.15, 1.56), (0.15, 1.56), (0.05, 3.86), (-0.09, 3.86)], "brown-black", 6.2)
    a.poly(f"{E} {F}", "leader-tip", "ld-b", [(-0.09, 3.76), (0.05, 3.76), (-0.035, 5.3), (-0.055, 5.3)], "brown-black", 6.3)
    limbs = {"sc-w1a": (1.8, 0.1, 0.055), "sc-e1a": (1.9, 0.1, 0.055), "sc-w2a": (2.2, 0.085, 0.05), "sc-e2a": (2.3, 0.085, 0.05), "sc-w1b": (1.6, 0.055, 0.014), "sc-e1b": (1.6, 0.055, 0.014), "sc-w2b": (1.5, 0.05, 0.014), "sc-e2b": (1.5, 0.05, 0.014), "spur-w1": (0.6, 0.022, 0.008), "spur-e1": (0.6, 0.022, 0.008), "spur-w2": (0.55, 0.022, 0.008), "spur-e2": (0.55, 0.022, 0.008)}
    for bone, (length, r0, r1) in limbs.items():
        a.poly(E, bone.replace("sc-", "limb-"), bone, [(0, -r0), (length, -r1), (length, r1), (0, r0)], "brown-black", 6.4, world=False)
    front_limbs = [("limb-w1a", "sc-w1a", (0.0, 1.55), (-0.218, 2.707), 0.1, 0.055), ("limb-w1b", "sc-w1a", (-0.218, 2.707), (-1.75, 3.02), 0.055, 0.014), ("limb-e1a", "sc-e1a", (0.0, 1.6), (0.237, 2.77), 0.1, 0.055), ("limb-e1b", "sc-e1a", (0.237, 2.77), (1.78, 3.08), 0.055, 0.014), ("limb-w2a", "sc-w2a", (0.0, 2.1), (0.778, 4.042), 0.085, 0.05), ("limb-w2b", "sc-w2a", (0.778, 4.042), (1.55, 5.05), 0.05, 0.014), ("limb-e2a", "sc-e2a", (0.0, 2.3), (-0.76, 4.367), 0.085, 0.05), ("limb-e2b", "sc-e2a", (-0.76, 4.367), (-1.55, 5.4), 0.05, 0.014)]
    for id, bone, (x0, y0), (x1, y1), r0, r1 in front_limbs:
        a.poly(F, id, bone, [(x0 - r0, y0), (x1 - r1, y1), (x1 + r1, y1), (x0 + r0, y0)], "brown-black", 6.4)
    plan_limbs = [("limb-w1a", "sc-w1a", (0.0, 0.0), (-1.379, -0.218), 0.1, 0.055), ("limb-w1b", "sc-w1b", (-1.379, -0.218), (-2.944, -0.218), 0.055, 0.014), ("limb-e1a", "sc-e1a", (0.0, 0.0), (1.497, 0.237), 0.1, 0.055), ("limb-e1b", "sc-e1b", (1.497, 0.237), (3.062, 0.237), 0.055, 0.014), ("limb-w2a", "sc-w2a", (0.0, 0.0), (-1.037, 0.778), 0.085, 0.05), ("limb-w2b", "sc-w2b", (-1.037, 0.778), (-2.098, 0.778), 0.05, 0.014), ("limb-e2a", "sc-e2a", (0.0, 0.0), (1.002, -0.76), 0.085, 0.05), ("limb-e2b", "sc-e2b", (1.002, -0.76), (2.006, -0.76), 0.05, 0.014), ("limb-n", "ld", (0.0, 0.0), (0.05, 1.78), 0.07, 0.014), ("limb-s", "ld", (0.0, 0.0), (-0.05, -1.78), 0.07, 0.014)]
    for id, bone, (x0, y0), (x1, y1), r0, r1 in plan_limbs:
        dx, dy = x1 - x0, y1 - y0
        k = math.hypot(dx, dy)
        nx, ny = -dy / k, dx / k
        a.poly(P, id, bone, [(x0 + nx * r0, y0 + ny * r0), (x1 + nx * r1, y1 + ny * r1), (x1 - nx * r1, y1 - ny * r1), (x0 - nx * r0, y0 - ny * r0)], "brown-black", 8)
    a.poly(P, "trunk", "root-plate", arc(0, 0, 0.19, 0.19, n=18), "brown-black", 8.2)
    apples = [("fol-w1", -2.75, 3.0, -2.15), ("fol-w1", -1.7, 2.72, 1.53), ("fol-w1", -2.2, 3.85, 1.68), ("fol-e1", 1.5, 2.75, -1.48), ("fol-e1", 2.7, 3.1, 2.22), ("fol-e1", 2.1, 3.9, -1.68), ("fol-w2", -1.9, 4.55, 2.6), ("fol-w2", -0.9, 5.3, 2.56), ("fol-e2", 1.75, 4.6, -2.61), ("fol-e2", 0.95, 5.5, -2.59), ("fol-top", -0.45, 5.95, -1.51), ("fol-top", 0.6, 5.7, 1.63), ("fol-core-low", 0.5, 2.9, 2.49), ("fol-core-low", -0.6, 3.05, -2.72), ("fol-core-up", 0.3, 4.45, 1.96), ("fol-core-up", -0.6, 4.65, -1.8)]
    for i, (bone, x, y, z) in enumerate(apples):
        a.poly(E, f"apple-{i + 1:02d}", bone, arc(x, y, 0.105, 0.105, n=12), "burnt-orange", 7)
        a.poly(F, f"apple-{i + 1:02d}", bone, arc(z, y, 0.105, 0.105, n=12), "burnt-orange", 7)
        a.poly(P, f"apple-{i + 1:02d}", bone, arc(x, z, 0.105, 0.105, n=12), "burnt-orange", 9)
    leaves = [("fol-w1", -2.5, 3.5, 1.79, 25), ("fol-e1", 2.45, 3.55, -1.79, -25), ("fol-w2", -1.9, 5.74, 1.42, 40), ("fol-e2", 2.06, 5.81, -1.54, -40), ("fol-top", 0.5, 6.2, 1.0, 0), ("fol-core-low", -0.9, 3.5, 2.82, 15), ("fol-core-up", 0.9, 4.65, 1.59, -15)]
    for i, (bone, x, y, z, turn) in enumerate(leaves):
        almond = lambda cx, cy, rot: [(cx + px * math.cos(math.radians(rot)) - py * math.sin(math.radians(rot)), cy + px * math.sin(math.radians(rot)) + py * math.cos(math.radians(rot))) for px, py in bez((-0.26, 0), (-0.1, 0.13), (0.1, 0.13), (0.26, 0), 6) + bez((0.26, 0), (0.1, -0.13), (-0.1, -0.13), (-0.26, 0), 6)]
        a.poly(E, f"leaf-{i + 1}", bone, almond(x, y, turn), "cream", 7.1, role="detail", pen=0.13)
        a.poly(F, f"leaf-{i + 1}", bone, almond(z, y, -turn), "cream", 7.1, role="detail", pen=0.13)
        a.poly(P, f"leaf-{i + 1}", bone, almond(x, z, turn * 2), "cream", 9.1, role="detail", pen=0.13)
    a.write(
        {"en": "Drawn as a mid-century lollipop tree: overlapping teal and mustard discs on a brown-black branch skeleton, apples as burnt-orange dots.", "de": "Als Lollibaum der Jahrhundertmitte gezeichnet: überlappende petrolfarbene und senfgelbe Scheiben auf braunschwarzem Astgerüst, Äpfel als gebranntorange Punkte."},
        {
            "essence": {"en": "Lollipop apple tree: seven overlapping ovals of flat colour, the branch skeleton printed over them as the key plate.", "de": "Lolli-Apfelbaum: sieben überlappende Ovale in Flächenfarbe, das Astgerüst als Konturplatte darübergedruckt."},
            "proportions": {"en": "Height 6.4 m and crown spread 6.8 by 6.2 m as measured; each cluster of foliage is one ellipsoid on its own bone, so the three views agree.", "de": "Höhe 6,4 m und Kronenausdehnung 6,8 auf 6,2 m wie gemessen; jede Laubgruppe ist ein Ellipsoid an ihrem eigenen Knochen, damit die drei Ansichten übereinstimmen."},
            "simplified": {"en": "Foliage as ovals, limbs as straight tapers, sixteen apples as dots, leaves as seven cream almonds.", "de": "Laub als Ovale, Äste als gerade Kegel, sechzehn Äpfel als Punkte, Blätter als sieben cremefarbene Mandeln."},
            "omitted": {"en": "Twigs, individual leaves, bark and fruit stalks.", "de": "Zweige, einzelne Blätter, Rinde und Fruchtstiele."},
        },
    )


# ───────────────────────────── city car ─────────────────────────────


def car():
    a = Atelier("city-car", "🚜️vehicles/city-car")
    E, F, P = "elevation", "front", "plan"
    arch = lambda cx, r=0.37: arc(cx, 0.3, r, r, 0, 180, 12)
    hull = [(-1.93, 0.36)] + bez((-1.93, 0.36), (-1.95, 0.50), (-1.955, 0.62), (-1.93, 0.74), 5) + bez((-1.93, 0.74), (-1.92, 0.84), (-1.9, 0.89), (-1.84, 0.895), 5) + [(-1.84, 0.895), (0.95, 0.955)] + bez((0.95, 0.955), (1.4, 0.93), (1.72, 0.86), (1.86, 0.76), 8) + bez((1.86, 0.76), (1.95, 0.68), (1.96, 0.5), (1.93, 0.36), 6) + [(1.93, 0.36), (1.80, 0.24), (1.52, 0.19)] + arch(1.15) + [(0.78, 0.19), (-0.93, 0.19)] + arch(-1.3) + [(-1.67, 0.19), (-1.86, 0.25)]
    a.poly(E, "hull", "chassis", hull, "burnt-orange", 2)
    sill = [(0.78, 0.19), (-0.93, 0.19), (-0.93, 0.36), (0.78, 0.36)]
    a.poly(E, "sill-shade", "chassis", sill, "burnt-orange", 2.1, hatch="shade")
    cabin = [(0.97, 0.95)] + bez((0.97, 0.95), (0.72, 1.25), (0.55, 1.44), (0.30, 1.47), 8) + bez((0.30, 1.47), (-0.3, 1.51), (-1.0, 1.5), (-1.5, 1.44), 10) + [(-1.5, 1.44), (-1.89, 0.895), (-1.89, 0.8), (0.97, 0.8)]
    a.poly(E, "cabin", "chassis", cabin, "cream", 1.5, role="detail")
    a.poly(E, "window-front", "chassis", [(0.80, 0.97)] + bez((0.80, 0.97), (0.62, 1.2), (0.48, 1.36), (0.30, 1.385), 6) + [(0.30, 1.385), (-0.27, 1.40), (-0.27, 0.97)], "teal", 3, role="glazing")
    a.poly(E, "window-rear", "chassis", [(-0.37, 0.97), (-0.37, 1.40)] + bez((-0.37, 1.40), (-0.8, 1.40), (-1.1, 1.38), (-1.22, 1.33), 6) + [(-1.22, 1.33), (-1.38, 0.97)], "teal", 3, role="glazing")
    a.poly(E, "door-line", "chassis", [(-0.32, 0.955), (-0.32, 0.30)], "brown-black", 3.1, closed=False, role="detail")
    a.poly(E, "door-handle", "chassis", [(-0.24, 0.80), (-0.06, 0.80), (-0.06, 0.825), (-0.24, 0.825)], "cream", 3.2, role="detail")
    a.poly(E, "flash", "chassis", [(1.55, 0.70), (-1.25, 0.66), (-1.55, 0.60), (1.55, 0.64)], "cream", 3.2)
    fin = [(-1.38, 0.90), (-1.964, 1.0), (-1.93, 0.74), (-1.80, 0.80)]
    a.poly(E, "fin", "chassis", fin, "burnt-orange", 4.5, role="detail")
    a.poly(E, "tail-lamp", "chassis", [(-1.955, 0.975), (-1.90, 0.965), (-1.89, 0.80), (-1.94, 0.78)], "mustard", 4.6, role="detail")
    a.poly(E, "headlamp", "chassis", arc(1.83, 0.70, 0.075, 0.095, n=16), "mustard", 4.6, role="detail")
    a.poly(E, "bumper-front", "chassis", blob([(1.80, 0.30), (1.93, 0.31), (1.965, 0.36), (1.93, 0.41), (1.80, 0.42), (1.77, 0.36)], 4, 0.4), "cream", 4.7, role="detail")
    a.poly(E, "bumper-rear", "chassis", blob([(-1.80, 0.30), (-1.77, 0.36), (-1.80, 0.42), (-1.93, 0.41), (-1.964, 0.36), (-1.93, 0.31)], 4, 0.4), "cream", 4.7, role="detail")
    a.slab(f"{E} {F} {P}", "bonnet-lid", "bonnet", [(0.02, -0.022), (0.86, -0.03), (0.915, -0.012), (0.9, 0.012), (0.6, 0.024), (0.02, 0.016)], -0.70, 0.70, "burnt-orange", 2.6, world=False, role="detail")
    a.slab(f"{E} {F} {P}", "hatch-lid", "hatch", [(0.0, 0.0), (0.72, 0.0), (0.74, 0.03), (0.70, 0.055), (0.0, 0.055)], -0.6, 0.6, "cream", 2.6, world=False, role="detail")
    a.slab(f"{E} {F} {P}", "hatch-window", "hatch", [(0.06, 0.012), (0.46, 0.012), (0.46, 0.056), (0.06, 0.056)], -0.5, 0.5, "teal", 2.7, world=False, role="glazing")
    for end in ("f", "r"):
        bone = f"wheel-{end}"
        a.poly(E, f"tyre-{end}", bone, arc(0, 0, 0.3, 0.3, n=32), "brown-black", 5, world=False)
        a.poly(E, f"whitewall-{end}", bone, arc(0, 0, 0.215, 0.215, n=28), "cream", 5.1, world=False)
        a.poly(E, f"hubcap-{end}", bone, arc(0, 0, 0.125, 0.125, n=20), "mustard", 5.2, world=False)
        star = []
        for i in range(8):
            r = 0.105 if i % 2 == 0 else 0.03
            star.append((r * math.cos(math.radians(90 + i * 45)), r * math.sin(math.radians(90 + i * 45))))
        a.poly(E, f"hub-star-{end}", bone, star, "brown-black", 5.3, world=False, role="detail")

    for end, z in (("r", 0.5), ("f", 0.6)):
        for side, s in (("l", 1), ("r", -1)):
            x0, x1 = sorted((s * 0.775, s * 0.96))
            a.poly(F, f"tyre-{end}{side}", f"axle-{end}", blob([(x0, 0.04), (x0 + 0.03, 0), (x1 - 0.03, 0), (x1, 0.04), (x1, 0.56), (x1 - 0.03, 0.6), (x0 + 0.03, 0.6), (x0, 0.56)], 3, 0.3), "brown-black", z)
    body_f = blob([(-0.90, 0.24), (-0.6, 0.19), (0.6, 0.19), (0.90, 0.24), (0.95, 0.5), (0.93, 0.80), (0.82, 0.93), (0.0, 0.955), (-0.82, 0.93), (-0.93, 0.80), (-0.95, 0.5)], 6, 0.4)
    a.poly(F, "hull", "chassis", body_f, "burnt-orange", 2)
    cabin_f = [(-0.80, 0.93)] + bez((-0.80, 0.93), (-0.74, 1.2), (-0.68, 1.4), (-0.55, 1.47), 8) + bez((-0.55, 1.47), (-0.2, 1.51), (0.2, 1.51), (0.55, 1.47), 8) + bez((0.55, 1.47), (0.68, 1.4), (0.74, 1.2), (0.80, 0.93), 8, last=True)
    a.poly(F, "cabin", "chassis", cabin_f, "cream", 1.5, role="detail")
    a.poly(F, "windscreen", "chassis", [(-0.69, 0.99), (0.69, 0.99)] + bez((0.69, 0.99), (0.66, 1.2), (0.62, 1.36), (0.52, 1.40), 6) + [(0.52, 1.40), (-0.52, 1.40)] + bez((-0.52, 1.40), (-0.62, 1.36), (-0.66, 1.2), (-0.69, 0.99), 6), "teal", 3, role="glazing")
    a.poly(F, "wiper", "chassis", [(-0.05, 1.0), (0.32, 1.12)], "brown-black", 3.1, closed=False, role="detail", pen=0.13)
    grille = blob([(-0.42, 0.52), (-0.25, 0.47), (0.0, 0.46), (0.25, 0.47), (0.42, 0.52), (0.44, 0.58), (0.25, 0.60), (0.0, 0.585), (-0.25, 0.60), (-0.44, 0.58)], 5, 0.4)
    a.poly(F, "grille", "chassis", grille, "cream", 4, hatch="rule", role="detail")
    a.poly(F, "headlamp-l", "chassis", arc(0.70, 0.70, 0.105, 0.105, n=18), "mustard", 4.2, role="detail")
    a.poly(F, "headlamp-r", "chassis", arc(-0.70, 0.70, 0.105, 0.105, n=18), "mustard", 4.2, role="detail")
    a.poly(F, "bumper-front", "chassis", [(-0.89, 0.30), (0.89, 0.30)] + arc(0.89, 0.36, 0.055, 0.06, -90, 90, 8)[1:-1] + [(0.89, 0.42), (-0.89, 0.42)] + arc(-0.89, 0.36, 0.055, 0.06, 90, 270, 8)[1:-1], "cream", 4.4, role="detail")
    a.poly(F, "fin-l", "chassis", [(0.80, 0.9), (0.90, 1.0), (0.93, 0.80)], "burnt-orange", 1.2, role="detail")
    a.poly(F, "fin-r", "chassis", [(-0.80, 0.9), (-0.90, 1.0), (-0.93, 0.80)], "burnt-orange", 1.2, role="detail")

    for end, x in (("r", -1.3), ("f", 1.15)):
        for side, s in (("l", 1), ("r", -1)):
            y0, y1 = sorted((s * 0.775, s * 0.96))
            a.poly(P, f"tyre-{end}{side}", f"axle-{end}", [(x - 0.3, y0), (x + 0.3, y0), (x + 0.3, y1), (x - 0.3, y1)], "brown-black", 0.5)
    half = [(-1.964, 0.0), (-1.955, 0.6), (-1.93, 0.86), (-1.6, 0.94), (-0.4, 0.95), (0.9, 0.93), (1.55, 0.86), (1.86, 0.66), (1.965, 0.3), (1.965, 0.0)]
    body_p = blob(half + flip(half)[1:-1], 5, 0.42)
    a.poly(P, "hull", "chassis", body_p, "burnt-orange", 2)
    a.poly(P, "bumper-front", "chassis", bez((1.85, -0.68), (1.99, -0.4), (1.99, 0.4), (1.85, 0.68), 10, last=True) + bez((1.81, 0.64), (1.93, 0.36), (1.93, -0.36), (1.81, -0.64), 10, last=True), "cream", 1.8, role="detail")
    a.poly(P, "bumper-rear", "chassis", bez((-1.9, -0.8), (-1.985, -0.5), (-1.985, 0.5), (-1.9, 0.8), 10, last=True) + bez((-1.86, 0.76), (-1.93, 0.45), (-1.93, -0.45), (-1.86, -0.76), 10, last=True), "cream", 1.8, role="detail")
    roof_half = [(-1.5, 0.0), (-1.5, 0.5), (-1.35, 0.62), (-0.3, 0.64), (0.3, 0.6), (0.44, 0.45), (0.46, 0.0)]
    a.poly(P, "glasshouse", "chassis", blob([(-1.72, 0.0), (-1.7, 0.6), (-1.5, 0.76), (-0.3, 0.8), (0.6, 0.76), (0.93, 0.6), (0.97, 0.0), (0.93, -0.6), (0.6, -0.76), (-0.3, -0.8), (-1.5, -0.76), (-1.7, -0.6)], 5, 0.4), "teal", 3, role="glazing")
    a.poly(P, "roof", "chassis", blob(roof_half + flip(roof_half)[1:-1], 5, 0.4), "cream", 3.2, role="detail")
    a.poly(P, "fin-l", "chassis", [(-1.38, 0.86), (-1.964, 0.93), (-1.93, 0.80)], "burnt-orange", 3.4, role="detail")
    a.poly(P, "fin-r", "chassis", [(-1.38, -0.86), (-1.964, -0.93), (-1.93, -0.80)], "burnt-orange", 3.4, role="detail")
    a.poly(P, "headlamp-l", "chassis", arc(1.74, 0.62, 0.1, 0.09, n=14), "mustard", 3.5, role="detail")
    a.poly(P, "headlamp-r", "chassis", arc(1.74, -0.62, 0.1, 0.09, n=14), "mustard", 3.5, role="detail")
    a.write(
        {"en": "Drawn as a late-1950s bubble car: burnt-orange hull with tail fins, cream roof and bumpers, teal glass, whitewall tyres with mustard hubcaps.", "de": "Als Kugelauto der späten 1950er gezeichnet: gebranntoranger Rumpf mit Heckflossen, cremefarbenes Dach und Stossstangen, petrolfarbenes Glas, Weisswandreifen mit senfgelben Radkappen."},
        {
            "essence": {"en": "Finned bubble car: a rounded two-tone body, a speed flash along the flank, whitewall tyres with a star hubcap that shows the roll.", "de": "Kugelauto mit Flossen: rundlicher zweifarbiger Körper, Zierstreifen an der Flanke, Weisswandreifen mit Sternradkappe, die das Rollen zeigt."},
            "proportions": {"en": "Length 3.93 m, width 1.90 m, height 1.50 m, wheelbase and tyre diameter as measured; bonnet and tailgate stay on their hinges as swept plates.", "de": "Länge 3,93 m, Breite 1,90 m, Höhe 1,50 m, Radstand und Reifendurchmesser wie gemessen; Motorhaube und Heckklappe bleiben als gezogene Platten an ihren Scharnieren."},
            "simplified": {"en": "Body as one hull with round wheel arches; glasshouse as two side windows; grille as one ruled kidney; lamps as discs.", "de": "Karosserie als ein Rumpf mit runden Radhäusern; Verglasung als zwei Seitenfenster; Kühlergrill als eine linierte Niere; Leuchten als Scheiben."},
            "omitted": {"en": "Door mirrors, exhaust, brakes, wheel spokes, number plates and panel gaps other than the door line.", "de": "Aussenspiegel, Auspuff, Bremsen, Speichen, Nummernschilder und Fugen ausser der Türfuge."},
        },
    )


# ───────────────────────────── standing adult ─────────────────────────────


def human():
    a = Atelier("standing-adult", "👤️humans/standing-adult")
    E, F, P = "elevation", "front", "plan"
    ALL = f"{E} {F} {P}"
    for side, s, far in (("l", 1, True), ("r", -1, False)):
        d = 0 if far else 1
        a.turned(ALL, f"thigh-{side}", f"thigh-{side}", taper(0.41325, 0.084, 0.056), "teal", 1 + d)
        a.turned(ALL, f"shank-{side}", f"shank-{side}", taper(0.345, 0.056, 0.036), "teal", 1.1 + d)
        a.turned(ALL, f"sock-{side}", f"shank-{side}", [(0.345, 0), (0.345, 0.027), (0.40375, 0.027), (0.40375, 0)], "mustard", 1.05 + d)
        a.turned(ALL, f"sleeve-{side}", f"arm-{side}", taper(0.3135, 0.05, 0.039), "burnt-orange", (0.5 if far else 6, 5, 5), role="detail")
        a.turned(ALL, f"forearm-{side}", f"forearm-{side}", taper(0.225, 0.039, 0.029), "burnt-orange", (0.51 if far else 6.1, 5.1, 5.1), role="detail")
        a.turned(ALL, f"hand-{side}", f"hand-{side}", [(-0.03, 0), (-0.03, 0.02), (0.0, 0.024), (0.045, 0.034), (0.085, 0.026), (0.108, 0.0)], "cream", (0.49 if far else 5.9, 5.2, 4.9), flat=0.5, role="detail")
        shoe = [(-0.064, 0.0), (0.15, 0.0), (0.15, 0.04), (0.05, 0.085), (0.03, 0.105), (-0.04, 0.105), (-0.066, 0.06)]
        a.poly(E, f"shoe-{side}", f"foot-{side}", shoe, "brown-black", 1.2 + d)
        a.poly(E, f"shoe-tip-{side}", f"toe-{side}", [(0.15, 0.0), (0.213, 0.0), (0.15, 0.04)], "brown-black", 1.21 + d)
        z = s * 0.085
        a.poly(F, f"shoe-{side}", f"foot-{side}", [(z - 0.046, 0.0), (z + 0.046, 0.0), (z + 0.04, 0.07), (z + 0.028, 0.1), (z - 0.028, 0.1), (z - 0.04, 0.07)], "brown-black", 2.5)
        a.poly(F, f"shoe-tip-{side}", f"toe-{side}", [(z - 0.044, 0.0), (z + 0.044, 0.0), (z + 0.03, 0.04), (z - 0.03, 0.04)], "brown-black", 2.6)
        a.poly(P, f"shoe-{side}", f"foot-{side}", blob([(-0.064, z - 0.03), (0.0, z - 0.046), (0.15, z - 0.044), (0.15, z + 0.044), (0.0, z + 0.046), (-0.064, z + 0.03)], 4, 0.35), "brown-black", 1)
        a.poly(P, f"shoe-tip-{side}", f"toe-{side}", [(0.15, z - 0.044), (0.213, z), (0.15, z + 0.044)], "brown-black", 1.01)

    a.poly(E, "hips", "pelvis", [(-0.098, 0.80), (0.088, 0.80), (0.08, 0.985), (-0.09, 0.985)], "teal", 3)
    a.poly(E, "belt", "pelvis", [(-0.09, 0.955), (0.08, 0.955), (0.08, 0.985), (-0.09, 0.985)], "brown-black", 4.2)
    a.poly(E, "torso", "torso", [(-0.088, 0.97), (0.078, 0.97), (0.118, 1.355), (0.085, 1.455), (0.03, 1.49), (-0.07, 1.49), (-0.13, 1.44), (-0.15, 1.36)], "burnt-orange", 4)
    a.poly(E, "neck", "neck", [(-0.052, 1.45), (0.03, 1.45), (0.046, 1.59), (-0.034, 1.59)], "cream", 3.5, role="detail")
    a.poly(E, "collar", "torso", [(-0.075, 1.49), (0.03, 1.49), (0.062, 1.44), (0.01, 1.475)], "cream", 4.3, role="detail")
    head = blob([(-0.068, 1.63), (-0.05, 1.69), (0.02, 1.716), (0.085, 1.70), (0.118, 1.655), (0.122, 1.61), (0.10, 1.545), (0.055, 1.515), (0.0, 1.53), (-0.05, 1.57)], 6, 0.45)
    a.poly(E, "head", "head", head, "cream", 5, role="detail")
    a.poly(E, "nose", "head", [(0.116, 1.645), (0.142, 1.60), (0.112, 1.592)], "cream", 5.05, role="detail")
    hair = bez((0.10, 1.692), (0.05, 1.72), (-0.04, 1.725), (-0.068, 1.67), 8) + bez((-0.068, 1.67), (-0.085, 1.62), (-0.075, 1.575), (-0.05, 1.56), 6) + bez((-0.05, 1.56), (-0.04, 1.60), (-0.01, 1.64), (0.02, 1.655), 6) + bez((0.02, 1.655), (0.05, 1.665), (0.085, 1.665), (0.10, 1.692), 5)
    a.poly(E, "hair", "head", hair, "brown-black", 5.1, role="detail")
    a.poly(E, "eye", "head", arc(0.088, 1.632, 0.009, 0.012, n=10), "brown-black", 5.2, role="detail")
    a.poly(E, "mouth", "head", [(0.085, 1.562), (0.112, 1.568)], "brown-black", 5.2, closed=False, role="detail")

    a.poly(F, "hips", "pelvis", [(-0.168, 0.80), (0.168, 0.80), (0.16, 0.90), (0.122, 0.985), (-0.122, 0.985), (-0.16, 0.90)], "teal", 3)
    a.poly(F, "belt", "pelvis", [(-0.124, 0.955), (0.124, 0.955), (0.12, 0.985), (-0.12, 0.985)], "brown-black", 4.2)
    a.poly(F, "torso", "torso", [(-0.118, 0.97), (0.118, 0.97), (0.203, 1.40), (0.185, 1.465), (0.07, 1.49), (-0.07, 1.49), (-0.185, 1.465), (-0.203, 1.40)], "burnt-orange", 4)
    a.poly(F, "neck", "neck", [(-0.045, 1.45), (0.045, 1.45), (0.04, 1.59), (-0.04, 1.59)], "cream", 3.5, role="detail")
    a.poly(F, "collar", "torso", [(-0.07, 1.49), (0.0, 1.41), (0.07, 1.49), (0.04, 1.495), (0.0, 1.455), (-0.04, 1.495)], "cream", 4.3, role="detail")
    a.poly(F, "tie", "torso", [(0.0, 1.452), (0.03, 1.40), (0.012, 1.15), (0.0, 1.12), (-0.012, 1.15), (-0.03, 1.40)], "mustard", 4.25)
    head_f = blob([(0.0, 1.716), (0.058, 1.70), (0.079, 1.645), (0.07, 1.575), (0.035, 1.525), (0.0, 1.512), (-0.035, 1.525), (-0.07, 1.575), (-0.079, 1.645), (-0.058, 1.70)], 6, 0.45)
    a.poly(F, "head", "head", head_f, "cream", 6, role="detail")
    hair_f = bez((-0.079, 1.62), (-0.09, 1.70), (-0.04, 1.725), (0.0, 1.72), 8) + bez((0.0, 1.72), (0.04, 1.725), (0.09, 1.70), (0.079, 1.62), 8) + bez((0.079, 1.62), (0.07, 1.665), (0.045, 1.688), (0.01, 1.675), 6) + bez((0.01, 1.675), (-0.03, 1.66), (-0.06, 1.655), (-0.079, 1.62), 6)
    a.poly(F, "hair", "head", hair_f, "brown-black", 6.1, role="detail")
    a.poly(F, "eye-l", "head", arc(0.03, 1.63, 0.009, 0.012, n=10), "brown-black", 6.2, role="detail")
    a.poly(F, "eye-r", "head", arc(-0.03, 1.63, 0.009, 0.012, n=10), "brown-black", 6.2, role="detail")
    a.poly(F, "nose", "head", [(0.0, 1.625), (0.012, 1.585), (-0.008, 1.585)], "cream", 6.2, role="detail")
    a.poly(F, "mouth", "head", bez((-0.024, 1.556), (-0.01, 1.545), (0.01, 1.545), (0.024, 1.556), 5, last=True), "brown-black", 6.2, closed=False, role="detail")

    a.poly(P, "hips", "pelvis", blob([(-0.098, -0.12), (0.0, -0.165), (0.088, -0.12), (0.088, 0.12), (0.0, 0.165), (-0.098, 0.12)], 5, 0.4), "teal", 3)
    a.poly(P, "torso", "torso", blob([(-0.15, 0.0), (-0.13, -0.15), (-0.03, -0.2), (0.07, -0.16), (0.118, -0.06), (0.118, 0.06), (0.07, 0.16), (-0.03, 0.2), (-0.13, 0.15)], 5, 0.4), "burnt-orange", 4)
    a.poly(P, "tie", "torso", [(0.085, -0.03), (0.122, 0.0), (0.085, 0.03)], "mustard", 4.1)
    a.poly(P, "neck", "neck", arc(0.0, 0.0, 0.05, 0.05, n=14), "cream", 4.5, role="detail")
    a.poly(P, "head", "head", blob([(-0.068, 0.0), (-0.045, -0.062), (0.02, -0.079), (0.085, -0.062), (0.122, 0.0), (0.085, 0.062), (0.02, 0.079), (-0.045, 0.062)], 5, 0.45), "cream", 7, role="detail")
    a.poly(P, "nose", "head", [(0.116, -0.014), (0.142, 0.0), (0.116, 0.014)], "cream", 7.05, role="detail")
    a.poly(P, "hair", "head", blob([(-0.072, 0.0), (-0.048, -0.066), (0.02, -0.082), (0.075, -0.06), (0.1, 0.0), (0.075, 0.06), (0.02, 0.082), (-0.048, 0.066)], 5, 0.45), "brown-black", 7.1, role="detail")
    a.poly(P, "parting", "head", bez((-0.05, 0.03), (0.0, 0.04), (0.05, 0.035), (0.09, 0.02), 6, last=True), "cream", 7.2, closed=False, role="detail")
    a.write(
        {"en": "Drawn as a mid-century advertising figure: triangular burnt-orange torso, tapered teal legs on pointed shoes, pebble head with a brown-black quiff and a mustard tie.", "de": "Als Werbefigur der Jahrhundertmitte gezeichnet: dreieckiger gebranntoranger Oberkörper, konische petrolfarbene Beine auf spitzen Schuhen, Kieselkopf mit braunschwarzer Tolle und senfgelber Krawatte."},
        {
            "essence": {"en": "Mid-century figure: an inverted-triangle torso on tapered legs, limbs turned like table legs, a pebble head with one dot for the eye.", "de": "Figur der Jahrhundertmitte: Oberkörper als umgekehrtes Dreieck auf konischen Beinen, Glieder wie gedrechselte Tischbeine, Kieselkopf mit einem Punkt als Auge."},
            "proportions": {"en": "Stature 1.72 m, shoulder and hip joints, limb lengths and foot length as measured; shoulders 0.41 m, waist 0.24 m; limbs taper by a third from joint to joint.", "de": "Körperhöhe 1,72 m, Schulter- und Hüftgelenke, Gliederlängen und Fusslänge wie gemessen; Schultern 0,41 m, Taille 0,24 m; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."},
            "simplified": {"en": "Every limb segment is one lathe-turned taper that reads the same in all three views and every pose; the hand is one mitten; the face is an eye, a nose wedge and a mouth stroke.", "de": "Jedes Gliedsegment ist ein gedrechselter Kegel, der in allen drei Ansichten und jeder Pose gleich gelesen wird; die Hand ist ein Fäustling; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich."},
            "omitted": {"en": "Fingers, ears, clothing folds, hood and pockets.", "de": "Finger, Ohren, Kleiderfalten, Kapuze und Taschen."},
        },
    )


# ───────────────────────────── domestic cat ─────────────────────────────


def cat():
    a = Atelier("domestic-cat", "🐕️animals/domestic-cat", pen=0.13)
    E, F, P = "elevation", "front", "plan"
    ALL = f"{E} {F} {P}"
    for side, far in (("f", True), ("n", False)):
        d = 0 if far else 3
        hind = lambda k: (k + d, 1 + k / 10, 1 + k / 10)
        fore = lambda k: (k + d, 3 + k / 10, 1 + k / 10)
        a.turned(ALL, f"thigh-h{side}", f"thigh-h{side}", taper(0.098, 0.04, 0.021, tail=True), "mustard-flat", hind(1))
        a.turned(ALL, f"shank-h{side}", f"shank-h{side}", taper(0.104, 0.021, 0.012, tail=True), "mustard-flat", hind(0.9))
        a.turned(ALL, f"hock-h{side}", f"metatarsus-h{side}", taper(0.07, 0.012, 0.0095, tail=True), "mustard-flat", hind(0.8))
        a.turned(ALL, f"paw-h{side}", f"paw-h{side}", [(-0.012, 0), (-0.008, 0.01), (0.0, 0.0135), (0.03, 0.0135), (0.04, 0.008), (0.043, 0)], "cream", hind(0.85), role="detail", pen=0.1)
        a.turned(ALL, f"shoulder-f{side}", f"scapula-f{side}", taper(0.0665, 0.03, 0.025, tail=True), "mustard-flat", fore(1))
        a.turned(ALL, f"upper-arm-f{side}", f"humerus-f{side}", taper(0.09, 0.025, 0.016, tail=True), "mustard-flat", fore(0.95))
        a.turned(ALL, f"forearm-f{side}", f"forearm-f{side}", taper(0.0841, 0.016, 0.0105, tail=True), "mustard-flat", fore(0.9))
        a.turned(ALL, f"wrist-f{side}", f"metacarpus-f{side}", taper(0.04, 0.0105, 0.0095, tail=True), "mustard-flat", fore(0.8))
        a.turned(ALL, f"paw-f{side}", f"paw-f{side}", [(-0.012, 0), (-0.008, 0.01), (0.0, 0.0135), (0.028, 0.0135), (0.038, 0.008), (0.041, 0)], "cream", fore(0.85), role="detail", pen=0.1)
    a.loft(ALL, "rump", "pelvis", [((-0.012, -0.03), 0.05, 0.042, 2.4), ((0.06, -0.035), 0.06, 0.05, 2.4)], "mustard", (2, 1.5, 2))
    a.loft(ALL, "loin", "lumbar", [((0.04, -0.034), 0.058, 0.05, 2.4), ((0.175, -0.046), 0.07, 0.06, 2.4)], "mustard", (2.1, 2, 2.1))
    a.loft(ALL, "ribs", "thorax-a", [((0.165, -0.046), 0.07, 0.06, 2.4), ((0.252, -0.05), 0.072, 0.059, 2.4), ((0.29, -0.046), 0.058, 0.05, 2.2)], "mustard", (2.2, 2.2, 2.2))
    a.loft(ALL, "neck", "neck", [((0.288, -0.03), 0.046, 0.036, 2.2), ((0.345, 0.03), 0.036, 0.032, 2.2)], "mustard-flat", (2.4, 3.6, 2.4))
    radii = [0.017, 0.0135, 0.012, 0.011, 0.0098, 0.0075]
    lengths = [0.064, 0.064, 0.063, 0.059, 0.05]
    for i in range(5):
        a.turned(ALL, f"tail-{i + 1}", f"tail-{i + 1}", taper(lengths[i], radii[i], radii[i + 1], tail=True), "brown-black" if i == 4 else "mustard-flat", (1.9 - i * 0.01, 0.5 - i * 0.01, 1.9 - i * 0.01))

    stripes = [(0.065, 0.028, 0.03), (0.115, 0.027, 0.032), (0.165, 0.026, 0.034), (0.215, 0.023, 0.034)]
    for i, (x, top, depth) in enumerate(stripes):
        bone = "lumbar" if x < 0.17 else "thorax-a"
        a.poly(E, f"stripe-{i + 1}", bone, [(x - 0.014, top - 0.001), (x + 0.014, top - 0.002), (x + 0.004, top - depth * 1.3)], "brown-black", 2.6)
        a.poly(P, f"stripe-{i + 1}", bone, [(x - 0.012, 0.0), (x + 0.0, -0.047), (x + 0.012, -0.047), (x + 0.012, 0.0), (x + 0.012, 0.047), (x + 0.0, 0.047)], "brown-black", 2.6)
    a.poly(E, "bib", "thorax-b", bez((0.30, -0.02), (0.325, -0.05), (0.318, -0.09), (0.285, -0.108), 6) + bez((0.285, -0.108), (0.29, -0.08), (0.285, -0.05), (0.30, -0.02), 5), "cream", 2.5, role="texture")
    a.poly(F, "bib", "thorax-b", [(0.0, -0.012), (0.026, -0.055), (0.0, -0.108), (-0.026, -0.055)], "cream", 3.5, role="texture")

    head = [(0.326, 0.03), (0.332, 0.062), (0.358, 0.082), (0.392, 0.074), (0.4295, 0.036), (0.424, 0.016), (0.398, 0.004), (0.35, -0.004)]
    a.poly(E, "head", "head", blob(head, 4, 0.3), "mustard-flat", 3)
    a.poly(E, "muzzle", "head", [(0.398, 0.045), (0.4295, 0.036), (0.424, 0.016), (0.398, 0.004), (0.385, 0.02)], "cream", 3.1, role="texture")
    a.poly(E, "nose", "head", [(0.42, 0.041), (0.4295, 0.036), (0.421, 0.029)], "brown-black", 3.2, role="texture")
    a.poly(E, "eye", "head", bez((0.37, 0.05), (0.378, 0.062), (0.392, 0.062), (0.398, 0.052), 5) + bez((0.398, 0.052), (0.39, 0.044), (0.378, 0.042), (0.37, 0.05), 5), "teal", 3.2, role="detail")
    a.poly(E, "pupil", "head", [(0.385, 0.06), (0.3875, 0.052), (0.385, 0.044), (0.3825, 0.052)], "brown-black", 3.3, role="texture")
    a.poly(E, "chin", "jaw", [(0.36, 0.008), (0.41, 0.012), (0.412, 0.002), (0.39, -0.005), (0.358, -0.003)], "cream", 2.9, role="texture")
    a.poly(E, "ear-f", "ear-f", [(-0.008, -0.016), (0.049, 0.001), (-0.008, 0.01)], "mustard-flat", 2.8, world=False)
    a.poly(E, "ear-n", "ear-n", [(-0.008, -0.012), (0.049, 0.003), (-0.008, 0.014)], "mustard-flat", 3.4, world=False)
    a.poly(E, "ear-n-inner", "ear-n", [(-0.002, -0.006), (0.034, 0.003), (-0.002, 0.009)], "burnt-orange", 3.5, world=False, role="texture")

    face = [(-0.041, 0.058), (-0.03, 0.078), (0.0, 0.082), (0.03, 0.078), (0.041, 0.058), (0.03, 0.022), (0.0, -0.004), (-0.03, 0.022)]
    a.poly(F, "head", "head", blob(face, 4, 0.3), "mustard-flat", 5)
    a.poly(F, "muzzle", "head", [(-0.02, 0.03), (0.0, 0.04), (0.02, 0.03), (0.016, 0.008), (0.0, -0.002), (-0.016, 0.008)], "cream", 5.1, role="texture")
    a.poly(F, "nose", "head", [(-0.007, 0.036), (0.007, 0.036), (0.0, 0.026)], "brown-black", 5.2, role="texture")
    for side, s in (("f", 1), ("n", -1)):
        a.poly(F, f"eye-{side}", "head", bez((s * 0.008, 0.046), (s * 0.014, 0.06), (s * 0.028, 0.064), (s * 0.034, 0.058), 5) + bez((s * 0.034, 0.058), (s * 0.028, 0.046), (s * 0.016, 0.042), (s * 0.008, 0.046), 5), "teal", 5.2, role="detail")
        a.poly(F, f"pupil-{side}", "head", [(s * 0.021, 0.061), (s * 0.0235, 0.053), (s * 0.021, 0.045), (s * 0.0185, 0.053)], "brown-black", 5.3, role="texture")
        a.poly(F, f"ear-{side}", f"ear-{side}", [(s * 0.046, 0.058), (s * 0.038, 0.119), (s * 0.008, 0.074)], "mustard-flat", 4.8)
        a.poly(F, f"ear-{side}-inner", f"ear-{side}", [(s * 0.039, 0.066), (s * 0.035, 0.104), (s * 0.017, 0.076)], "burnt-orange", 4.85, role="texture")
        a.poly(F, f"whiskers-{side}", "head", [(s * 0.064, 0.03), (s * 0.014, 0.02), (s * 0.062, 0.008)], "brown-black", 5.4, closed=False, role="detail")
        a.poly(P, f"ear-{side}", f"ear-{side}", [(0.338, s * 0.046), (0.363, s * 0.03), (0.342, s * 0.008)], "mustard-flat", 5.4)
    a.poly(P, "head", "head", blob([(0.326, 0.0), (0.332, -0.032), (0.352, -0.041), (0.385, -0.034), (0.424, -0.012), (0.4295, 0.0), (0.424, 0.012), (0.385, 0.034), (0.352, 0.041), (0.332, 0.032)], 4, 0.3), "mustard-flat", 3)
    a.poly(P, "muzzle", "head", [(0.398, -0.02), (0.424, -0.012), (0.4295, 0.0), (0.424, 0.012), (0.398, 0.02)], "cream", 3.1, role="texture")
    a.poly(P, "nose", "head", [(0.42, -0.006), (0.4295, 0.0), (0.42, 0.006)], "brown-black", 3.2, role="texture")
    a.poly(P, "brow", "head", [(0.348, 0.0), (0.372, -0.02), (0.38, -0.02), (0.36, 0.0), (0.38, 0.02), (0.372, 0.02)], "brown-black", 3.2, role="texture")
    a.write(
        {"en": "Drawn as a mid-century cat: a mustard tabby with brown-black wedge stripes and tail tip, cream paws and bib, teal almond eyes, limbs turned as tapers.", "de": "Als Katze der Jahrhundertmitte gezeichnet: senfgelbe Tigerkatze mit braunschwarzen Keilstreifen und Schwanzspitze, cremefarbenen Pfoten und Latz, petrolfarbenen Mandelaugen, Glieder als gedrechselte Kegel."},
        {
            "essence": {"en": "Stylised mid-century cat: a wedge head with triangle ears and an almond eye, a sleek body, tapered legs and a boomerang tail with a dark tip.", "de": "Stilisierte Katze der Jahrhundertmitte: Keilkopf mit Dreiecksohren und Mandelauge, schlanker Körper, konische Beine und Bumerangschwanz mit dunkler Spitze."},
            "proportions": {"en": "Shoulder height, body length and width as measured; every joint of the rig stays where it is, so the walk, the sit and the stretch move as authored.", "de": "Schulterhöhe, Körperlänge und Breite wie gemessen; jedes Gelenk des Rigs bleibt an seinem Platz, sodass Gang, Sitzen und Strecken wie gezeichnet ablaufen."},
            "simplified": {"en": "Trunk as three soft bodies lofted along the spine, each leg and tail segment as one turned taper; the tabby coat is four wedges.", "de": "Rumpf als drei weiche Körper entlang der Wirbelsäule, jedes Bein- und Schwanzsegment als ein gedrechselter Kegel; das Tigerfell besteht aus vier Keilen."},
            "omitted": {"en": "Toes, claws, fur texture and the inner far ear; whiskers only in the front view.", "de": "Zehen, Krallen, Fellstruktur und das Innere des fernen Ohrs; Schnurrhaare nur in der Vorderansicht."},
        },
    )


if __name__ == "__main__":
    wanted = sys.argv[1:] or ["style", "chair", "lamp", "tree", "car", "human", "cat"]
    for name in wanted:
        {"style": style, "chair": chair, "lamp": lamp, "tree": tree, "car": car, "human": human, "cat": cat}[name]()
