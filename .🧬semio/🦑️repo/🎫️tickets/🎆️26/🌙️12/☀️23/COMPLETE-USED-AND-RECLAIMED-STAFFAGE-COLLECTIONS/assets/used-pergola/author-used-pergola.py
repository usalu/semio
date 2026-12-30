"""🌹️ Writes the asset document of the used park pergola (`🔣️.json` next to this file) from hand-chosen numbers.

Run `python3 author-used-pergola.py`. A municipal larch pergola of 4.0 x 3.0 m: six posts 120 x 120 mm on galvanised U-shaped post
shoes, two beams 80 x 160 mm with eight knee braces 80 x 80 mm, nine notched rafters 60 x 120 mm (the middle one replaced in fresh
larch), a climbing rose at the front right corner post and brown rot at the foot of the front left corner post. Every scale has its
own hand-written parts list; drawings, solids, thermal and structural lists of a scale come from the parts of that scale, so the
three views and the 3D model of a scale agree. World frame: x ahead, y up, z to the left, ground at y = 0.
See `../../reports/used-pergola.md` for the reference table.
"""
import json
import math
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
SCALES = (50, 100, 200, 500)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
XP = {"1": -1.70, "2": 0.0, "3": 1.70}
ZR = {"a": 1.15, "b": -1.15}
POSTS = [r + k for r in "ab" for k in "123"]
BRACES = [("1", "1", 1), ("2l", "2", -1), ("2r", "2", 1), ("3", "3", -1)]
Y_SHOE, Y_POST, Y_BEAM, Y_RAFTER = 0.108, 2.30, 2.46, 2.55
RAFTER_X = [round(-1.88 + 0.47 * k, 4) for k in range(9)]
NEW = 4
BRACE_Y0, BRACE_LEG, BRACE_H = 1.80, 0.50, 0.04 * math.sqrt(2)
LARCH = 600.0
CANE_O = (1.79, 0.0, -1.19)
CROWN_O = (1.76, 2.558, -1.17)


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def r6(v):
    """🎯️ Rounds a number to micrometres for stable output."""
    return round(float(v) + 0.0, 6)


def t(en, de):
    """💬️ A bilingual text."""
    return {"en": en, "de": de}


class Rig:
    """🦴️ A planar (sagittal) rig authored by world rest origins and world angles; relative placements are derived."""

    def __init__(self):
        self.bones = {}
        self.order = []

    def add(self, bid, parent, x, y, z, angle, length, joint, title, section=None):
        """➕️ Adds a bone at the world rest origin (x, y, z) with the world angle `angle` (degrees)."""
        self.bones[bid] = {"id": bid, "parent": parent, "x": x, "y": y, "z": z, "a": angle, "L": length, "joint": joint, "title": title, "section": section, "kg": 0.0, "mu": 0.0, "mv": 0.0}
        self.order.append(bid)

    def world(self, bid, u, v, w=0.0):
        """🌍️ A bone-local point in world coordinates."""
        b = self.bones[bid]
        ca, sa = math.cos(math.radians(b["a"])), math.sin(math.radians(b["a"]))
        return (b["x"] + u * ca - v * sa, b["y"] + u * sa + v * ca, b["z"] + w)

    def local(self, bid, x, y, z=None):
        """📍️ A world point in the bone-local frame."""
        b = self.bones[bid]
        ca, sa = math.cos(math.radians(b["a"])), math.sin(math.radians(b["a"]))
        dx, dy = x - b["x"], y - b["y"]
        return (dx * ca + dy * sa, -dx * sa + dy * ca, (z - b["z"]) if z is not None else 0.0)

    def json(self):
        """🧾️ The rig bones with placements relative to their parents."""
        out = []
        for bid in self.order:
            b = self.bones[bid]
            if b["parent"] is None:
                rx, ry, rz, ra = b["x"], b["y"], b["z"], b["a"]
            else:
                rx, ry, rz = self.local(b["parent"], b["x"], b["y"], b["z"])
                ra = b["a"] - self.bones[b["parent"]]["a"]
            e = {"id": bid, "parent": b["parent"], "title": b["title"], "x": r6(rx), "y": r6(ry)}
            if abs(rz) > 1e-9:
                e["z"] = r6(rz)
            e.update({"angleDeg": r6(ra), "lengthM": r6(b["L"]), "joint": b["joint"]})
            if b["kg"] > 0:
                e["mass"] = {"kg": round(b["kg"], 3), "comX": r6(b["mu"] / b["kg"]), "comY": r6(b["mv"] / b["kg"]), "distribution": "point", "source": "authored-estimate", "reference": "din-68364" if not bid.startswith("rose") else "fll-fassadenbegruenung-2018"}
            if b["section"]:
                e["section"] = b["section"]
            out.append(e)
        return out


def hull(points):
    """🪢️ Convex hull (counter-clockwise) of 2D points, monotone chain."""
    pts = sorted(set((round(a, 7), round(b, 7)) for a, b in points))
    if len(pts) <= 2:
        return pts

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 1e-12:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 1e-12:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def circle_pts(n=24):
    """⭕️ Unit circle samples."""
    return [(math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)) for k in range(n)]


class Part:
    """🧩️ One physical part in the rest frame of its bone, with its material, thermal region, tone and structural role."""

    def __init__(self, pid, bone, kind, geo, material, region, tone, role="body", flags=None, kg=0.0, struct=None, views=("elevation", "front", "plan"), hatch=None):
        self.id, self.bone, self.kind, self.geo = pid, bone, kind, geo
        self.material, self.region, self.tone, self.role = material, region, tone, role
        self.flags = flags or {}
        self.kg, self.struct, self.views, self.hatch = kg, struct, set(views), hatch or {}

    def samples(self):
        """🔬️ Bone-local points whose convex hull is the part (for front and plan projections)."""
        g, k = self.geo, self.kind
        if k == "box":
            (cu, cv, cw), (su, sv, sw) = g["c"], g["s"]
            return [(cu + a * su / 2, cv + b * sv / 2, cw + c * sw / 2) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
        if k == "cyl":
            ax, (p, q), a0, a1, r = g["axis"], g["at"], g["a0"], g["a1"], g["r"]
            out = []
            for a in (a0, a1):
                for cx, cy in circle_pts():
                    out.append((a, p + r * cx, q + r * cy) if ax == "u" else (p + r * cx, q + r * cy, a))
            return out
        if k == "cap":
            dirs = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
            return [(c[0] + g["r"] * d[0], c[1] + g["r"] * d[1], c[2] + g["r"] * d[2]) for c in (g["p0"], g["p1"]) for d in dirs]
        if k == "ext":
            return [(u, v, w) for u, v in g["profile"] for w in (g["w0"], g["w1"])]
        if k == "extx":
            return [(u, v, w) for v, w in g["profile"] for u in (g["u0"], g["u1"])]
        if k == "spray":
            return g["pts"]
        if k == "ell":
            (cu, cv, cw), (ru, rv, rw) = g["c"], g["radii"]
            out = []
            for x, y in circle_pts(16):
                out += [(cu + ru * x, cv + rv * y, cw), (cu + ru * x, cv, cw + rw * y), (cu, cv + rv * x, cw + rw * y)]
            return out
        raise ValueError(k)

    def solid(self):
        """🧊️ The body solid of the part in the bone-local frame."""
        g, k = self.geo, self.kind
        s = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        if k == "box":
            s.update({"kind": "box", "size": [r6(x) for x in g["s"]], "transform": {"translation": [r6(x) for x in g["c"]]}})
        elif k == "cyl":
            ax, (p, q), a0, a1, r = g["axis"], g["at"], g["a0"], g["a1"], g["r"]
            s.update({"kind": "revolve", "profile": [[r6(a0), 0], [r6(a0), r6(r)], [r6(a1), r6(r)], [r6(a1), 0]], "axis": [1, 0, 0] if ax == "u" else [0, 0, 1], "origin": [0, r6(p), r6(q)] if ax == "u" else [r6(p), r6(q), 0]})
        elif k == "cap":
            s.update({"kind": "capsule", "p0": [r6(x) for x in g["p0"]], "p1": [r6(x) for x in g["p1"]], "r0": r6(g["r"]), "r1": r6(g["r"])})
        elif k == "ext":
            s.update({"kind": "extrude", "profile": [[r6(a), r6(b)] for a, b in g["profile"]], "plane": "xy", "from": r6(g["w0"]), "to": r6(g["w1"])})
        elif k == "extx":
            s.update({"kind": "extrude", "profile": [[r6(a), r6(b)] for a, b in g["profile"]], "plane": "yz", "from": r6(g["u0"]), "to": r6(g["u1"])})
        elif k == "spray":
            s.update({"kind": "extrude", "profile": [[r6(a), r6(b)] for a, b in g["profile"]], "plane": "xy", "from": r6(-g["t"] / 2), "to": r6(g["t"] / 2), "transform": {"rotation": [r6(x) for x in g["q"]], "translation": [r6(x) for x in g["c"]]}})
        elif k == "ell":
            s.update({"kind": "ellipsoid", "radii": [r6(x) for x in g["radii"]], "transform": {"translation": [r6(x) for x in g["c"]]}})
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                s[key] = True
        return s

    def elevation(self):
        """✏️ The side-elevation geometry in the bone's own (u, v) plane; a spray is drawn as the projection of its solid."""
        g, k = self.geo, self.kind
        if k == "spray":
            return {"kind": "body", "of": [self.id]}
        if k == "box":
            (cu, cv, _), (su, sv, _) = g["c"], g["s"]
            return {"kind": "rect", "x": r6(cu - su / 2), "y": r6(cv - sv / 2), "w": r6(su), "h": r6(sv)}
        if k == "cyl":
            ax, (p, q), a0, a1, r = g["axis"], g["at"], g["a0"], g["a1"], g["r"]
            if ax == "u":
                return {"kind": "rect", "x": r6(a0), "y": r6(p - r), "w": r6(a1 - a0), "h": r6(2 * r)}
            return {"kind": "ellipse", "cx": r6(p), "cy": r6(q), "rx": r6(r), "ry": r6(r)}
        if k == "cap":
            (u0, v0, _), (u1, v1, _) = g["p0"], g["p1"]
            if math.hypot(u1 - u0, v1 - v0) < 1e-6:
                return {"kind": "ellipse", "cx": r6(u0), "cy": r6(v0), "rx": r6(g["r"]), "ry": r6(g["r"])}
            return {"kind": "capsule", "x0": r6(u0), "y0": r6(v0), "x1": r6(u1), "y1": r6(v1), "r0": r6(g["r"]), "r1": r6(g["r"])}
        if k == "ext":
            return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in g["profile"]], "closed": True}
        if k == "extx":
            vs = [v for v, _ in g["profile"]]
            return {"kind": "rect", "x": r6(g["u0"]), "y": r6(min(vs)), "w": r6(g["u1"] - g["u0"]), "h": r6(max(vs) - min(vs))}
        if k == "ell":
            (cu, cv, _), (ru, rv, _) = g["c"], g["radii"]
            return {"kind": "ellipse", "cx": r6(cu), "cy": r6(cv), "rx": r6(ru), "ry": r6(rv)}
        raise ValueError(k)

    def area(self):
        """📐️ Analytic outer area of the part alone (m²), the first estimate behind `AREAS`."""
        g, k = self.geo, self.kind
        if k == "box":
            a, b, c = g["s"]
            return 2 * (a * b + b * c + c * a)
        if k == "cyl":
            return 2 * math.pi * g["r"] * abs(g["a1"] - g["a0"]) + 2 * math.pi * g["r"] ** 2
        if k == "cap":
            return 2 * math.pi * g["r"] * math.dist(g["p0"], g["p1"]) + 4 * math.pi * g["r"] ** 2
        if k in ("ext", "extx", "spray"):
            pr = g["profile"]
            length = g["t"] if k == "spray" else abs(g["w1"] - g["w0"]) if k == "ext" else abs(g["u1"] - g["u0"])
            per = sum(math.dist(pr[i], pr[(i + 1) % len(pr)]) for i in range(len(pr)))
            ar = abs(sum(pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1] for i in range(len(pr)))) / 2
            return per * length + 2 * ar
        a, b, c = g["radii"]
        return 4 * math.pi * (((a * b) ** 1.6075 + (a * c) ** 1.6075 + (b * c) ** 1.6075) / 3) ** (1 / 1.6075)


P120 = {"areaM2": 0.0144, "secondMomentM4": 1.728e-5, "extremeFibreM": 0.06, "material": "larch-weathered", "title": t("Larch post 120 x 120 mm, C24", "Lärchenpfosten 120 x 120 mm, C24")}
B160 = {"areaM2": 0.0128, "secondMomentM4": 2.7307e-5, "extremeFibreM": 0.08, "material": "larch-weathered", "title": t("Larch beam 80 x 160 mm on edge, C24", "Lärchenpfette 80 x 160 mm hochkant, C24")}
K80 = {"areaM2": 0.0064, "secondMomentM4": 3.413e-6, "extremeFibreM": 0.04, "material": "larch-weathered", "title": t("Larch knee brace 80 x 80 mm, C24", "Lärchenkopfband 80 x 80 mm, C24")}
R120 = {"areaM2": 0.0072, "secondMomentM4": 8.64e-6, "extremeFibreM": 0.06, "material": "larch-new", "title": t("Larch rafter 60 x 120 mm on edge, C24", "Lärchensparren 60 x 120 mm hochkant, C24")}


def build_rig():
    """🦴️ The rig: ground, six posts, two beams, eight knee braces, the rafter row, the replaced rafter and the rose (canes, crown)."""
    rig = Rig()
    rig.add("ground", None, 0, 0, 0, 0, 0, {"type": "fixed"}, t("Ground reference: the water-bound gravel and the six point footings that stay behind", "Bodenbezug: die wassergebundene Decke und die sechs Punktfundamente, die zurückbleiben"))
    side = {"a": ("left", "linken"), "b": ("right", "rechten")}
    place = {"1": ("rear", "hinten"), "2": ("middle", "Mitte"), "3": ("front", "vorn")}
    for p in POSTS:
        r, k = p[0], p[1]
        rig.add(f"post-{p}", "ground", XP[k], 0, ZR[r], 90, Y_POST, {"type": "fixed"}, t(f"Post {p.upper()} of the {side[r][0]} row ({place[k][0]}), from the footing through its steel shoe up to the beam", f"Pfosten {p.upper()} der {side[r][1]} Reihe ({place[k][1]}), vom Fundament über den Stahlschuh bis zur Pfette"), P120)
    for r in "ab":
        rig.add(f"beam-{r}", f"post-{r}2", -2.0, 2.38, ZR[r], 0, 4.0, {"type": "fixed"}, t(f"Beam of the {side[r][0]} row on its three posts, from the rear end to the front end", f"Pfette der {side[r][1]} Reihe auf ihren drei Pfosten, vom hinteren zum vorderen Ende"), B160)
        for name, k, s in BRACES:
            x0 = XP[k] + s * 0.06
            rig.add(f"brace-{r}{name}", f"post-{r}{k}", x0, BRACE_Y0, ZR[r], 45 if s > 0 else 135, BRACE_LEG * math.sqrt(2), {"type": "fixed"}, t(f"Knee brace {r.upper()}{name} from the post face up to the beam underside", f"Kopfband {r.upper()}{name} von der Pfostenfläche hinauf zur Pfettenunterseite"), K80)
    rig.add("rafters", "beam-b", RAFTER_X[0], 2.49, 0, 0, 0.06, {"type": "fixed"}, t("Row of the eight original rafters, placed at the first (rear) rafter", "Reihe der acht ursprünglichen Sparren, am ersten (hinteren) Sparren angesetzt"))
    rig.add("rafter-new", "beam-b", RAFTER_X[NEW], 2.49, 0, 0, 0.06, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.8}, t("Replaced middle rafter in fresh larch, lifts straight up out of its notches", "Ersetzter mittlerer Sparren aus frischer Lärche, hebt sich senkrecht aus seinen Kerven"), R120)
    rig.add("rose-cane", "ground", CANE_O[0], CANE_O[1], CANE_O[2], 90, 2.558, {"type": "fixed"}, t("Climbing rose: stool and canes tied up the front right corner post", "Kletterrose: Stock und Triebe, am vorderen rechten Eckpfosten aufgebunden"))
    rig.add("rose-crown", "rose-cane", CROWN_O[0], CROWN_O[1], CROWN_O[2], 180, 1.2, {"type": "revolute", "minDeg": -6, "maxDeg": 6}, t("Rose crown: leader and foliage lying on the rafters, swaying at the post head", "Rosenkrone: Leittrieb und Laub auf den Sparren, schwingt am Pfostenkopf"))
    return rig


class Maker:
    """🏗️ Builds parts from world coordinates for a rig and collects them."""

    def __init__(self, rig):
        self.rig, self.parts = rig, []

    def add(self, pid, bone, kind, geo, mat, reg, tone, **kw):
        """➕️ Appends a part."""
        self.parts.append(Part(pid, bone, kind, geo, mat, reg, tone, **kw))

    def box(self, pid, bone, xs, ys, zs, mat, reg, tone, **kw):
        """📦️ An axis-parallel box given by its world intervals, on a bone that rests at a multiple of 90 degrees."""
        c = self.rig.local(bone, (xs[0] + xs[1]) / 2, (ys[0] + ys[1]) / 2, (zs[0] + zs[1]) / 2)
        dx, dy, dz = xs[1] - xs[0], ys[1] - ys[0], zs[1] - zs[0]
        size = (dy, dx, dz) if self.rig.bones[bone]["a"] % 180 == 90 else (dx, dy, dz)
        self.add(pid, bone, "box", {"c": c, "s": size}, mat, reg, tone, **kw)

    def ell(self, pid, bone, c, radii, mat, reg, tone, **kw):
        """🫧️ An axis-parallel ellipsoid given by its world centre and world radii."""
        rx, ry, rz = radii
        self.add(pid, bone, "ell", {"c": self.rig.local(bone, *c), "radii": (ry, rx, rz) if self.rig.bones[bone]["a"] % 180 == 90 else (rx, ry, rz)}, mat, reg, tone, **kw)

    def chain(self, pid, bone, pts, r, mat, reg, tone, kgs=None, **kw):
        """🪢️ A bent rod as capsules between consecutive world points."""
        for i in range(len(pts) - 1):
            self.add(f"{pid}-{i + 1}", bone, "cap", {"p0": self.rig.local(bone, *pts[i]), "p1": self.rig.local(bone, *pts[i + 1]), "r": r}, mat, reg, tone, kg=(kgs or 0.0) / (len(pts) - 1), **kw)

    def ext(self, pid, bone, profile, zs, mat, reg, tone, **kw):
        """🔷️ A prism of a world (x, y) profile between two world z."""
        bz = self.rig.bones[bone]["z"]
        self.add(pid, bone, "ext", {"profile": [self.rig.local(bone, x, y)[:2] for x, y in profile], "w0": zs[0] - bz, "w1": zs[1] - bz}, mat, reg, tone, **kw)


def lobe_point(c, radii, d):
    """🌸️ The point of an ellipsoid surface in the direction d from its centre."""
    n = math.sqrt(sum(x * x for x in d))
    return tuple(c[i] + radii[i] * d[i] / n for i in range(3))


def brace_profile(k, s):
    """📐️ World outline of a knee brace: plumb cut on the post face, level cut under the beam."""
    x0 = XP[k] + s * 0.06
    return [(x0, BRACE_Y0 - BRACE_H), (x0, BRACE_Y0 + BRACE_H), (x0 + s * (BRACE_LEG - BRACE_H), Y_POST), (x0 + s * (BRACE_LEG + BRACE_H), Y_POST)]


def rafter_profile(notch, bevel):
    """🪚️ Rafter outline in the (v, w) plane of its bone: 120 mm deep, 3.0 m long, cogged 30 mm over both beams, lower end corners cut."""
    lo, hi, half = -0.06, 0.06, 1.5
    pts = [(lo + bevel[1], -half), (hi, -half), (hi, half), (lo + bevel[1], half), (lo, half - bevel[0])] if bevel else [(lo, -half), (hi, -half), (hi, half), (lo, half)]
    if notch:
        pts += [(lo, 1.19), (lo + notch, 1.19), (lo + notch, 1.11), (lo, 1.11), (lo, -1.11), (lo + notch, -1.11), (lo + notch, -1.19), (lo, -1.19)]
    if bevel:
        pts.append((lo, -half + bevel[0]))
    return pts


def frame_50(m):
    """🪵️ 1:50 timber frame: shoes part by part, posts, the rotted foot, bevelled beams, braces, cogged rafters."""
    for p in POSTS:
        b, x, z = f"post-{p}", XP[p[1]], ZR[p[0]]
        m.add(f"stub-{p}", b, "cyl", {"axis": "u", "at": (0, 0), "a0": 0.0, "a1": 0.10, "r": 0.02415}, "galv-steel", "post-bases", 0.45, kg=0.44, struct="joint", views=("elevation", "front"))
        m.box(f"plate-{p}", b, (x - 0.07, x + 0.07), (0.10, Y_SHOE), (z - 0.07, z + 0.07), "galv-steel", "post-bases", 0.5, kg=1.23, struct="joint")
        for sd, sg in (("l", 1), ("r", -1)):
            m.box(f"strap-{p}-{sd}", b, (x - 0.03, x + 0.03), (Y_SHOE, 0.308), (z + sg * 0.06, z + sg * 0.068) if sg > 0 else (z - 0.068, z - 0.06), "galv-steel", "post-bases", 0.5, kg=0.754, views=("elevation", "front"))
            for i, u in enumerate((0.168, 0.258)):
                m.add(f"bolt-{p}-{sd}{i + 1}", b, "cyl", {"axis": "w", "at": (u, 0), "a0": sg * 0.068 if sg > 0 else -0.076, "a1": sg * 0.076 if sg > 0 else -0.068, "r": 0.0095}, "galv-steel", "post-bases", 0.3, role="detail", kg=0.075, views=("elevation", "front"))
        if p == "b1":
            m.add("rot-b1", b, "ext", {"profile": [(0.108, -0.050), (0.108, 0.042), (0.16, 0.040), (0.22, 0.047), (0.29, 0.055), (0.36, 0.06), (0.36, -0.06), (0.25, -0.06), (0.17, -0.055)], "w0": -0.06, "w1": 0.06}, "larch-rot", "timber-rot", 0.3, kg=1.55, struct="member")
            m.box(f"post-{p}", b, (x - 0.06, x + 0.06), (0.36, Y_POST), (z - 0.06, z + 0.06), "larch-weathered", "timber-weathered", 0.62, kg=0.0144 * 1.94 * LARCH, struct="member")
        else:
            m.box(f"post-{p}", b, (x - 0.06, x + 0.06), (Y_SHOE, Y_POST), (z - 0.06, z + 0.06), "larch-weathered", "timber-weathered", 0.62, kg=0.0144 * 2.192 * LARCH, struct="member")
    for r in "ab":
        z = ZR[r]
        m.ext(f"beam-{r}", f"beam-{r}", [(-2.0, 2.46), (2.0, 2.46), (2.0, 2.36), (1.90, 2.30), (-1.90, 2.30), (-2.0, 2.36)], (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.6, kg=0.0128 * 4.0 * LARCH, struct="member", hatch={"front": "end-grain"})
        for name, k, s in BRACES:
            m.ext(f"brace-{r}{name}", f"brace-{r}{name}", brace_profile(k, s), (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.58, kg=0.0064 * 0.7071 * LARCH, struct="member")
    for k, x in enumerate(RAFTER_X):
        new = k == NEW
        m.add("rafter-new" if new else f"rafter-{k + 1}", "rafter-new" if new else "rafters", "extx", {"profile": rafter_profile(0.03, (0.08, 0.05)), "u0": (0 if new else x - RAFTER_X[0]) - 0.03, "u1": (0 if new else x - RAFTER_X[0]) + 0.03}, "larch-new" if new else "larch-weathered", "timber-new" if new else "timber-weathered", 0.88 if new else 0.66, kg=0.0072 * 3.0 * LARCH, struct="member", hatch={"elevation": "end-grain"})


def frame_100(m):
    """🪵️ 1:100 timber frame: shoe as pin and 15 mm plate, posts, the rotted foot as a taper, bevelled beams, braces, cogged rafters."""
    for p in POSTS:
        b, x, z = f"post-{p}", XP[p[1]], ZR[p[0]]
        m.add(f"stub-{p}", b, "cyl", {"axis": "u", "at": (0, 0), "a0": 0.0, "a1": 0.093, "r": 0.02415}, "galv-steel", "post-bases", 0.45, struct="joint", views=("elevation", "front"))
        m.box(f"plate-{p}", b, (x - 0.07, x + 0.07), (0.093, Y_SHOE), (z - 0.07, z + 0.07), "galv-steel", "post-bases", 0.5, struct="joint")
        for sd, zs in (("l", (z + 0.06, z + 0.075)), ("r", (z - 0.075, z - 0.06))):
            m.box(f"strap-{p}-{sd}", b, (x - 0.03, x + 0.03), (Y_SHOE, 0.308), zs, "galv-steel", "post-bases", 0.5, views=("elevation", "front"))
        if p == "b1":
            m.add("rot-b1", b, "ext", {"profile": [(0.108, -0.048), (0.108, 0.042), (0.36, 0.06), (0.36, -0.06)], "w0": -0.06, "w1": 0.06}, "larch-rot", "timber-rot", 0.3, struct="member")
        m.box(f"post-{p}", b, (x - 0.06, x + 0.06), (0.36 if p == "b1" else Y_SHOE, Y_POST), (z - 0.06, z + 0.06), "larch-weathered", "timber-weathered", 0.62, struct="member")
    for r in "ab":
        z = ZR[r]
        m.ext(f"beam-{r}", f"beam-{r}", [(-2.0, 2.46), (2.0, 2.46), (2.0, 2.36), (1.90, 2.30), (-1.90, 2.30), (-2.0, 2.36)], (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.6, struct="member")
        for name, k, s in BRACES:
            m.ext(f"brace-{r}{name}", f"brace-{r}{name}", brace_profile(k, s), (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.58, struct="member")
    for k, x in enumerate(RAFTER_X):
        new = k == NEW
        m.add("rafter-new" if new else f"rafter-{k + 1}", "rafter-new" if new else "rafters", "extx", {"profile": rafter_profile(0.03, (0.09, 0.06)), "u0": (0 if new else x - RAFTER_X[0]) - 0.03, "u1": (0 if new else x - RAFTER_X[0]) + 0.03}, "larch-new" if new else "larch-weathered", "timber-new" if new else "timber-weathered", 0.88 if new else 0.66, struct="member")


def frame_200(m):
    """🪵️ 1:200 timber frame: the shoe as one 60 mm steel pin, posts, the rotted foot as a necked block, bevelled beams, braces, plain rafters."""
    for p in POSTS:
        b, x, z = f"post-{p}", XP[p[1]], ZR[p[0]]
        m.add(f"stub-{p}", b, "cyl", {"axis": "u", "at": (0, 0), "a0": 0.0, "a1": Y_SHOE, "r": 0.03}, "galv-steel", "post-bases", 0.45, struct="joint")
        if p == "b1":
            m.box("rot-b1", b, (x - 0.05, x + 0.05), (Y_SHOE, 0.36), (z - 0.06, z + 0.06), "larch-rot", "timber-rot", 0.3, struct="member")
        m.box(f"post-{p}", b, (x - 0.06, x + 0.06), (0.36 if p == "b1" else Y_SHOE, Y_POST), (z - 0.06, z + 0.06), "larch-weathered", "timber-weathered", 0.62, struct="member")
    for r in "ab":
        z = ZR[r]
        m.ext(f"beam-{r}", f"beam-{r}", [(-2.0, 2.46), (2.0, 2.46), (1.90, 2.30), (-1.90, 2.30)], (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.6, struct="member")
        for name, k, s in BRACES:
            m.ext(f"brace-{r}{name}", f"brace-{r}{name}", brace_profile(k, s), (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.58, struct="member")
    for k, x in enumerate(RAFTER_X):
        new = k == NEW
        m.box("rafter-new" if new else f"rafter-{k + 1}", "rafter-new" if new else "rafters", (x - 0.03, x + 0.03), (Y_BEAM, Y_RAFTER), (-1.5, 1.5), "larch-new" if new else "larch-weathered", "timber-new" if new else "timber-weathered", 0.88 if new else 0.66, struct="member")


def frame_500(m):
    """🪵️ 1:500 timber frame: shoe blocks, posts, the rotted foot as a dark block, plain beams, braces, nine rafters as slender bars of their true 60 mm."""
    for p in POSTS:
        b, x, z = f"post-{p}", XP[p[1]], ZR[p[0]]
        m.box(f"shoe-{p}", b, (x - 0.06, x + 0.06), (0, Y_SHOE), (z - 0.06, z + 0.06), "galv-steel", "post-bases", 0.45, struct="joint")
        if p == "b1":
            m.box("rot-b1", b, (x - 0.06, x + 0.06), (Y_SHOE, 0.42), (z - 0.06, z + 0.06), "larch-rot", "timber-rot", 0.3, struct="member")
        m.box(f"post-{p}", b, (x - 0.06, x + 0.06), (0.42 if p == "b1" else Y_SHOE, Y_POST), (z - 0.06, z + 0.06), "larch-weathered", "timber-weathered", 0.62, struct="member")
    for r in "ab":
        z = ZR[r]
        m.box(f"beam-{r}", f"beam-{r}", (-2.0, 2.0), (Y_POST, Y_BEAM), (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.6, struct="member")
        for name, k, s in BRACES:
            m.ext(f"brace-{r}{name}", f"brace-{r}{name}", brace_profile(k, s), (z - 0.04, z + 0.04), "larch-weathered", "timber-weathered", 0.58, struct="member")
    for k, x in enumerate(RAFTER_X):
        new = k == NEW
        m.box("rafter-new" if new else f"rafter-{k + 1}", "rafter-new" if new else "rafters", (x - 0.03, x + 0.03), (Y_BEAM, 2.56), (-1.5, 1.5), "larch-new" if new else "larch-weathered", "timber-new" if new else "timber-weathered", 0.88 if new else 0.66, struct="member", flags={"slender": True})


SPRAY_FINE = [(0.00, 1.00), (0.16, 0.52), (0.62, 0.74), (0.45, 0.30), (0.98, 0.12), (0.48, -0.08), (0.80, -0.58), (0.28, -0.42), (0.10, -0.98), (-0.18, -0.45), (-0.70, -0.72), (-0.46, -0.20), (-1.00, 0.05), (-0.50, 0.22), (-0.72, 0.70), (-0.20, 0.50)]
SPRAY_COARSE = [(0.00, 1.00), (0.24, 0.44), (0.95, 0.35), (0.44, -0.06), (0.62, -0.85), (0.00, -0.46), (-0.60, -0.80), (-0.42, -0.02), (-1.00, 0.30), (-0.26, 0.42)]
SPRAY_FINE = [(x * 1.3, y * 1.3) if i % 2 else (x, y) for i, (x, y) in enumerate(SPRAY_FINE)]
SPRAY_COARSE = [(x * 1.25, y * 1.25) if i % 2 else (x, y) for i, (x, y) in enumerate(SPRAY_COARSE)]
POST_C = (1.70, -1.15)
LIMIT = {"x": 2.155, "y": 2.905, "z": -1.655}


def frac(i, k):
    """🎲️ A fixed pseudo-random number in [0, 1) for the i-th element of series k."""
    return (i * 0.6180339887 + k * 0.7548776662 + i * k * 0.5698402910) % 1.0


def cross(a, b):
    """✖️ Numeric cross product."""
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    """📏️ A vector scaled to length one."""
    n = math.sqrt(sum(x * x for x in a))
    return tuple(x / n for x in a)


def along(path, s):
    """🧵️ The point at the share s of the length of a polyline."""
    lens = [math.dist(path[i], path[i + 1]) for i in range(len(path) - 1)]
    d = s * sum(lens)
    for i, ln in enumerate(lens):
        if d <= ln or i == len(lens) - 1:
            f = min(1.0, d / ln)
            return tuple(path[i][j] + f * (path[i + 1][j] - path[i][j]) for j in range(3))
        d -= ln


def quaternion(a, b, n):
    """🧭️ The unit quaternion [x, y, z, w] of the rotation whose matrix has the columns a, b, n."""
    m00, m10, m20 = a
    m01, m11, m21 = b
    m02, m12, m22 = n
    tr = m00 + m11 + m22
    if tr > 0:
        s = math.sqrt(tr + 1.0) * 2
        q = ((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
    elif m00 > m11 and m00 > m22:
        s = math.sqrt(1.0 + m00 - m11 - m22) * 2
        q = (0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    elif m11 > m22:
        s = math.sqrt(1.0 + m11 - m00 - m22) * 2
        q = ((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
    else:
        s = math.sqrt(1.0 + m22 - m00 - m11) * 2
        q = ((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
    return q


def spray(m, pid, bone, at, normal, spin, size, thick, profile, tone, kg=0.0):
    """🍃️ A leafy spray: the lobed outline of a cluster of leaflets as a plate of leaf depth, centred at a world point with a world normal and a spin about it, pushed back inside the envelope `LIMIT` of the rose where it would leave it."""
    n = unit(normal)
    a0 = unit(cross(n, (0.0, 0.0, 1.0)) if abs(n[2]) < 0.9 else cross(n, (1.0, 0.0, 0.0)))
    b0 = cross(n, a0)
    a = tuple(a0[i] * math.cos(spin) + b0[i] * math.sin(spin) for i in range(3))
    b = cross(n, a)
    ang = math.radians(m.rig.bones[bone]["a"])
    loc = lambda v: (v[0] * math.cos(ang) + v[1] * math.sin(ang), -v[0] * math.sin(ang) + v[1] * math.cos(ang), v[2])
    outline = [(x * size, y * size) for x, y in profile]
    corners = [tuple(at[i] + a[i] * x + b[i] * y + n[i] * h for i in range(3)) for x, y in outline for h in (-thick / 2, thick / 2)]
    at = (at[0] - max(0.0, max(c[0] for c in corners) - LIMIT["x"]), at[1] - max(0.0, max(c[1] for c in corners) - LIMIT["y"]), at[2] + max(0.0, LIMIT["z"] - min(c[2] for c in corners)))
    pts = [m.rig.local(bone, *(at[i] + a[i] * x + b[i] * y + n[i] * h for i in range(3))) for x, y in outline for h in (-thick / 2, thick / 2)]
    m.add(pid, bone, "spray", {"profile": outline, "t": thick, "c": m.rig.local(bone, *at), "q": quaternion(loc(a), loc(b), loc(n)), "pts": pts, "frame": (at, a, b, n)}, "rose-leaf", "rose-foliage", tone, kg=kg)


def helix(y0, y1, turns, start):
    """🌀️ World points of a cane winding round post B3 on a square path 78 mm from its axis, eight points a turn."""
    count = max(2, round(turns * 8))
    out = []
    for i in range(count + 1):
        th = math.radians(start) + 2 * math.pi * turns * i / count
        c, s = math.cos(th), -math.sin(th)
        k = 0.078 / max(abs(c), abs(s))
        out.append((POST_C[0] + c * k, y0 + (y1 - y0) * i / count, POST_C[1] + s * k))
    return out


ROSE = {
    50: {"t": 0.03, "size": (0.10, 0.165), "spread": 0.22, "profile": SPRAY_FINE, "r": (0.012, 0.008, 0.006, 0.008, 0.006, 0.005), "bloom": 0.045, "post": 22, "garland": 8, "shoot": 4, "leader": 12, "br9": 10, "br8": 9, "br7": 7, "over": 5, "ups": 7, "per-up": 2, "hangs": 3, "per-hang": 3, "blooms": 26, "turns": 2.25},
    100: {"t": 0.035, "size": (0.13, 0.20), "spread": 0.22, "profile": SPRAY_FINE, "r": (0.012, 0.008, 0.0075, 0.008, 0.0075, 0.0075), "bloom": 0.05, "post": 13, "garland": 5, "shoot": 2, "leader": 8, "br9": 6, "br8": 5, "br7": 4, "over": 3, "ups": 5, "per-up": 1, "hangs": 3, "per-hang": 2, "blooms": 14, "turns": 2.25},
    200: {"t": 0.05, "size": (0.17, 0.25), "spread": 0.2, "profile": SPRAY_COARSE, "r": (0.015, 0.015, 0, 0.015, 0.015, 0.015), "bloom": 0.055, "post": 8, "garland": 3, "shoot": 0, "leader": 5, "br9": 4, "br8": 3, "br7": 3, "over": 2, "ups": 3, "per-up": 1, "hangs": 2, "per-hang": 1, "blooms": 6, "turns": 1.25},
    500: {"t": 0.09, "size": (0.25, 0.34), "spread": 0.15, "profile": SPRAY_COARSE, "r": (0.0375, 0, 0, 0.0375, 0.0375, 0.0375), "bloom": 0, "post": 4, "garland": 0, "shoot": 0, "leader": 3, "br9": 2, "br8": 1, "br7": 2, "over": 1, "ups": 0, "per-up": 0, "hangs": 0, "per-hang": 0, "blooms": 0, "turns": 0},
}
UPS = [((1.50, -1.08), 0.20, (0.04, 0.03)), ((1.15, -0.98), 0.17, (-0.05, 0.04)), ((1.88, -0.80), 0.19, (0.03, -0.05)), ((1.41, -0.60), 0.15, (-0.03, 0.05)), ((0.80, -0.90), 0.12, (0.04, 0.02)), ((1.80, -1.12), 0.20, (-0.02, -0.04)), ((1.88, -0.30), 0.12, (0.04, 0.04))]
HANGS = [[(1.15, -0.98), (1.17, -0.93, 0.11), (1.18, -0.92, 0.31), (1.17, -0.93, 0.50)], [(1.88, 0.15), (1.93, 0.22, 0.06), (1.95, 0.26, 0.26), (1.95, 0.27, 0.42)], [(1.88, -1.48), (1.90, -1.56, 0.11), (1.91, -1.58, 0.31), (1.91, -1.57, 0.46)]]
TP = [("tp-crown-1", "rose-crown", (1.15, 2.60, -0.98)), ("tp-crown-2", "rose-crown", (1.41, 2.60, -0.50)), ("tp-post", "rose-cane", (1.778, 1.20, -1.15))]


def rose(m, s):
    """🌹️ The climbing rose of scale 1:s: a stool, a main cane winding up post B3, a second cane hanging off the beam end, a young shoot, the leader with three branches along rafters, upright and hanging shoots, leafy sprays along all of them and blooms on the sprays."""
    cfg = ROSE[s]
    r_main, r_second, r_shoot, r_leader, r_branch, r_twig = cfg["r"]
    y_top = Y_RAFTER + (r_leader if s != 50 else 0.008)
    kgf = 7.1 / 112 if s == 50 else 0.0
    count = [0]

    def leaves(path, n, mode, bone, series, lo=0.12, hi=0.95):
        made = []
        for i in range(n):
            at = along(path, lo + (hi - lo) * (i + 0.5) / n)
            size = cfg["size"][0] + (cfg["size"][1] - cfg["size"][0]) * frac(i, series)
            psi = 2.399963 * i + series
            tilt = math.radians(12 + 26 * frac(i, series + 1))
            if mode == "flat":
                normal = (math.sin(tilt) * math.cos(psi), math.cos(tilt), math.sin(tilt) * math.sin(psi))
            elif mode == "wall":
                d = unit((at[0] - POST_C[0], 0.0, at[2] - POST_C[1]))
                jit = (frac(i, series + 2) - 0.5) * 0.9
                d = (d[0] * math.cos(jit) - d[2] * math.sin(jit), 0.0, d[0] * math.sin(jit) + d[2] * math.cos(jit))
                normal = (d[0] * math.cos(tilt), math.sin(tilt), d[2] * math.cos(tilt))
            else:
                normal = (math.cos(psi) * math.cos(tilt), math.sin(tilt) * 0.5, math.sin(psi) * math.cos(tilt))
            if mode == "flat" and series < 33:
                at = (at[0] + (frac(i, series + 4) - 0.5) * cfg["spread"], at[1], at[2] + (frac(i, series + 5) - 0.5) * cfg["spread"])
            count[0] += 1
            pid = f"spray-{count[0]}"
            spray(m, pid, bone, at, normal, psi * 1.7, size * (0.75 if mode == "hang" else 1.0), cfg["t"], cfg["profile"], 0.36 + 0.14 * frac(i, series + 3), kg=kgf)
            made.append(m.parts[-1])
        return made

    hosts = []
    if s == 500:
        main = [(1.88, 0.0375, -1.33), (1.86, 1.3, -1.31), (1.7975, 2.5875, -1.2475), (CROWN_O[0], y_top, CROWN_O[2])]
    else:
        m.ell("rose-stool", "rose-cane", (1.82, 0.035, -1.19), (0.07 if s < 200 else 0.08, 0.035, 0.07 if s < 200 else 0.08), "rose-cane", "rose-canes", 0.3, kg=0.8 if s == 50 else 0.0)
        main = [(1.80, 0.04, -1.19)] + helix(0.42, 2.0, cfg["turns"], 0) + [(1.70, 2.20, -1.228), (1.71, 2.34, -1.19 - r_main - 0.002), (1.73, 2.47, -1.19 - r_main - 0.002), (CROWN_O[0], y_top, CROWN_O[2])]
    m.chain("cane-1", "rose-cane", main, r_main, "rose-cane", "rose-canes", 0.33, kgs=3.4 if s == 50 else 0.0, struct="member")
    hosts += leaves(main, cfg["post"], "wall", "rose-cane", 1, 0.2, 0.9)
    if r_second:
        second = [(1.84, 0.04, -1.22), (1.80, 0.8, -1.25), (1.82, 1.6, -1.26), (1.88, 2.25, -1.24), (1.95, 2.50, -1.23), (2.04, 2.42, -1.24), (2.08, 2.20, -1.25), (2.09, 1.95, -1.25)] if s < 200 else [(1.84, 0.04, -1.22), (1.82, 1.6, -1.26), (1.95, 2.50, -1.23), (2.08, 2.20, -1.25), (2.09, 1.95, -1.25)]
        m.chain("cane-2", "rose-cane", second, r_second, "rose-cane", "rose-canes", 0.36, kgs=1.6 if s == 50 else 0.0)
        hosts += leaves(second, cfg["garland"], "hang", "rose-cane", 5, 0.55, 0.98)
    if r_shoot:
        shoot = [(1.86, 0.04, -1.16), (1.90, 0.8, -1.10), (1.97, 1.5, -1.02), (2.0, 1.78, -0.98)] if s == 50 else [(1.86, 0.04, -1.16), (1.92, 1.0, -1.08), (2.0, 1.78, -0.98)]
        m.chain("cane-3", "rose-cane", shoot, r_shoot, "rose-cane", "rose-canes", 0.4, kgs=0.6 if s == 50 else 0.0)
        leaves(shoot, cfg["shoot"], "hang", "rose-cane", 9, 0.5, 0.97)
    top = lambda x, z: (x, y_top, z)
    leader = [top(CROWN_O[0], CROWN_O[2]), top(1.50, -1.08), top(1.15, -0.98), top(0.80, -0.90), top(0.50, -0.84)]
    m.chain("leader", "rose-crown", leader if s < 200 else [leader[0], leader[2], leader[4]], r_leader, "rose-cane", "rose-canes", 0.33, kgs=1.0 if s == 50 else 0.0, struct="member")
    hosts += leaves(leader, cfg["leader"], "flat", "rose-crown", 13, 0.1, 0.98)
    for name, path, series in (("br9", [top(1.80, -1.12), top(1.88, -0.80), top(1.88, -0.30), top(1.88, 0.15)], 17), ("br8", [top(1.50, -1.08), top(1.41, -0.70), top(1.41, -0.20), top(1.41, 0.10)], 21), ("br7", [top(1.15, -0.98), top(0.94, -0.50), top(0.94, -0.15)], 25), ("over", [top(CROWN_O[0], CROWN_O[2]), top(1.86, -1.35), top(1.88, -1.48)], 29)):
        if r_branch:
            m.chain(f"branch-{name}", "rose-crown", path, r_branch, "rose-cane", "rose-canes", 0.36, kgs=0.3 if s == 50 else 0.0)
        hosts += leaves(path, cfg[name], "flat", "rose-crown", series, 0.25, 0.98)
    for i, ((x, z), height, (dx, dz)) in enumerate(UPS[: cfg["ups"]]):
        twig = [top(x, z), (x + dx, y_top + height, z + dz)]
        m.chain(f"twig-{i + 1}", "rose-crown", twig, r_twig, "rose-cane", "rose-canes", 0.4)
        hosts += leaves(twig, cfg["per-up"], "flat", "rose-crown", 33 + i, 0.55, 1.0)
    for i, pts in enumerate(HANGS[: cfg["hangs"]]):
        path = [top(*pts[0])] + [(x, y_top - d, z) for x, z, d in pts[1:]]
        m.chain(f"hang-{i + 1}", "rose-crown", path, r_twig, "rose-cane", "rose-canes", 0.4)
        leaves(path, cfg["per-hang"], "hang", "rose-crown", 41 + i, 0.45, 1.0)
    pin = cfg["size"][1] * 0.85
    spray(m, "spray-apex", "rose-crown", (1.60, 3.2, -1.02), (0.5, 0.75, 0.3), 0.4, pin, cfg["t"], cfg["profile"], 0.46, kg=kgf)
    apex = [top(1.56, -1.06), m.parts[-1].geo["frame"][0]]
    m.chain("twig-apex", "rose-crown", apex, r_twig, "rose-cane", "rose-canes", 0.4)
    hosts += leaves(apex, 2 if s < 500 else 1, "flat", "rose-crown", 49, 0.3, 0.8)
    spray(m, "spray-eave", "rose-crown", (1.88, y_top - 0.5 * pin, -2.2), (1.0, 0.0, 0.0), 1.1, pin, cfg["t"], cfg["profile"], 0.4, kg=kgf)
    spray(m, "spray-garland", "rose-cane", (2.6, 2.30 if s == 500 else 2.12, -1.235 if s == 500 else -1.25), (0.0, 0.0, -1.0), 0.6, pin, cfg["t"], cfg["profile"], 0.42, kg=kgf)
    step = max(1, len(hosts) // max(1, cfg["blooms"]))
    for i in range(cfg["blooms"]):
        host = hosts[(i * step + i % 2) % len(hosts)]
        at, a, b, n = host.geo["frame"]
        off = (0.35 * (frac(i, 51) - 0.5), 0.35 * (frac(i, 52) - 0.5))
        size = max(abs(x) for x, _ in host.geo["profile"])
        rb = cfg["bloom"]
        c = tuple(at[j] + n[j] * (cfg["t"] / 2 + 0.85 * rb) + a[j] * off[0] * size + b[j] * off[1] * size for j in range(3))
        c = (min(c[0], LIMIT["x"] - rb), min(c[1], LIMIT["y"] - rb), max(c[2], LIMIT["z"] + rb))
        m.ell(f"bloom-{i + 1}", host.bone, c, (rb, rb, rb), "rose-petal", "rose-foliage", 0.93, role="detail", kg=0.02 if s == 50 else 0.0)


def parts_of(rig, s):
    """🧩️ The parts list of scale 1:s."""
    m = Maker(rig)
    {50: frame_50, 100: frame_100, 200: frame_200, 500: frame_500}[s](m)
    rose(m, s)
    return m.parts


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": None, "ground": 0.25}, 500: {"body": 0.14, "detail": 0.1, "texture": 0.1, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {50: [{"id": "end-grain", "title": t("End grain of the sawn timber", "Hirnholz des Schnittholzes"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.6, "penMm": 0.1}], 100: [], 200: [], 500: []}


def shape(sid, bone, role, z, filled, tone, geo, region=None, material=None, **extra):
    """✏️ One authored 2D shape."""
    s = {"id": sid, "bone": bone, "role": role, "z": round(z, 4), "filled": filled, "tone": tone}
    s.update(geo)
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    s.update(extra)
    return s


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def strokes(segments):
    """〰️ Several open strokes as one path."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in seg) for seg in segments)}


def view_geometry(rig, part, view):
    """🗺️ The geometry of a part in a view: elevation in the bone plane; front (world z, y) and plan (world x, z) as true projections."""
    if view == "elevation":
        return part.elevation()
    g, k, bone = part.geo, part.kind, part.bone
    if k == "spray":
        return part.elevation()
    pick = (lambda q: (q[2], q[1])) if view == "front" else (lambda q: (q[0], q[2]))
    if k == "cap":
        (a0, b0), (a1, b1) = pick(rig.world(bone, *g["p0"])), pick(rig.world(bone, *g["p1"]))
        if math.hypot(a1 - a0, b1 - b0) < 1e-6:
            return {"kind": "ellipse", "cx": r6(a0), "cy": r6(b0), "rx": r6(g["r"]), "ry": r6(g["r"])}
        return {"kind": "capsule", "x0": r6(a0), "y0": r6(b0), "x1": r6(a1), "y1": r6(b1), "r0": r6(g["r"]), "r1": r6(g["r"])}
    if k == "ell":
        ru, rv, rw = g["radii"]
        rx, ry = (rv, ru) if rig.bones[bone]["a"] % 180 == 90 else (ru, rv)
        cx, cy = pick(rig.world(bone, *g["c"]))
        return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rw if view == "front" else rx), "ry": r6(ry if view == "front" else rw)}
    if k == "extx" and view == "front":
        return poly([pick(rig.world(bone, g["u0"], v, w)) for v, w in g["profile"]])
    return poly(hull([pick(rig.world(bone, *q)) for q in part.samples()]))


def depth(rig, part, view):
    """📏️ A painting key: nearer to the viewer paints later (elevation from the right, front from ahead, plan from above)."""
    ws = [rig.world(part.bone, *p) for p in part.samples()]
    if view == "elevation":
        return -min(p[2] for p in ws)
    if view == "front":
        return max(p[0] for p in ws)
    return max(p[1] for p in ws)


def on(rig, bone, pts):
    """📍️ World (x, y) points in the elevation frame of a bone."""
    return [rig.local(bone, x, y)[:2] for x, y in pts]


def traces(rig, s):
    """🩹️ Traces of use below the 3D feature, drawn as detail and texture strokes: drying checks, rust runs, splash dirt, the rot, carved initials, tie wires, pegs."""
    e, f, p = [], [], []
    tz = 9.5
    if s == 50:
        e.append(shape("checks-beam-b", "beam-b", "texture", tz, False, 0.3, strokes([[(0.35, 0.02), (0.9, 0.026), (1.4, 0.015)], [(1.9, -0.03), (2.6, -0.022), (3.1, -0.035)], [(2.9, 0.04), (3.7, 0.03)]]), "timber-weathered"))
        e.append(shape("checks-post-b2", "post-b2", "texture", tz, False, 0.3, strokes([[(0.5, 0.01), (1.1, 0.018), (1.6, 0.005)], [(1.75, -0.025), (2.2, -0.02)]]), "timber-weathered"))
        e.append(shape("checks-post-b1", "post-b1", "texture", tz, False, 0.3, strokes([[(0.6, 0.0), (1.2, 0.012), (1.55, 0.004)]]), "timber-weathered"))
        e.append(shape("rot-fibres", "post-b1", "texture", tz, False, 0.15, strokes([[(0.13, 0.03), (0.21, 0.036)], [(0.12, -0.04), (0.2, -0.046), (0.27, -0.05)], [(0.3, 0.045), (0.4, 0.05)], [(0.33, -0.052), (0.44, -0.054)]]), "timber-rot"))
        for k in "123":
            e.append(shape(f"rust-run-b{k}", f"post-b{k}", "texture", tz, False, 0.25, strokes([[(0.158, 0.004), (0.118, 0.007)], [(0.248, -0.003), (0.2, 0.0)]]), "post-bases"))
            if k != "3":
                e.append(shape(f"splash-b{k}", f"post-b{k}", "texture", tz, False, 0.35, strokes([[(0.33, -0.05), (0.33, -0.02)], [(0.35, 0.01), (0.35, 0.05)], [(0.38, -0.03), (0.38, 0.02)]]), "timber-weathered"))
        e.append(shape("initials", "post-b2", "detail", tz, False, 0.25, strokes([[(1.36, -0.03), (1.30, -0.03), (1.30, -0.005), (1.36, -0.005)], [(1.36, 0.01), (1.30, 0.022), (1.36, 0.034)], [(1.325, 0.014), (1.325, 0.03)]]), "timber-weathered"))
        for name, k, sg in BRACES:
            for end, (dx, dy) in (("foot", (0.045, 0.02)), ("head", (BRACE_LEG - 0.02, BRACE_LEG - 0.045))):
                x, y = XP[k] + sg * (0.06 + dx), BRACE_Y0 + dy
                u, v = rig.local(f"brace-b{name}", x, y)[:2]
                e.append(shape(f"peg-b{name}-{end}", f"brace-b{name}", "detail", tz, True, 0.25, {"kind": "ellipse", "cx": r6(u), "cy": r6(v), "rx": 0.009, "ry": 0.009}, "timber-weathered"))
        for i, y in enumerate((0.95, 1.92)):
            e.append(shape(f"tie-wire-{i + 1}", "rose-cane", "detail", tz, False, 0.2, poly(on(rig, "rose-cane", [(1.64, y), (1.70, y - 0.012), (1.784, y)]), False), "rose-canes"))
        e.append(shape("label-new", "rafter-new", "texture", tz, False, 0.4, strokes([[(-0.018, 0.02), (0.018, 0.02)], [(-0.018, -0.005), (0.018, -0.005)]]), "timber-new"))
        f.append(shape("checks-rafter-9", "rafters", "texture", tz, False, 0.3, strokes([[(-0.15, 2.50), (0.4, 2.506), (0.9, 2.496)], [(0.2, 2.52), (1.3, 2.516)]]), "timber-weathered"))
        f.append(shape("checks-post-a3", "post-a3", "texture", tz, False, 0.3, strokes([[(1.16, 0.7), (1.168, 1.3), (1.155, 1.8)]]), "timber-weathered"))
        f.append(shape("algae-a3", "post-a3", "texture", tz, False, 0.35, strokes([[(1.10, 0.33), (1.13, 0.33)], [(1.16, 0.36), (1.2, 0.36)], [(1.11, 0.4), (1.15, 0.4)]]), "timber-weathered"))
        for k, x in ((1, 0.0), (2, 0.012), (3, -0.01)):
            rx = RAFTER_X[k]
            p.append(shape(f"checks-rafter-{k + 1}", "rafters", "texture", tz, False, 0.3, strokes([[(rx + x, -1.25), (rx + x + 0.008, -0.5), (rx + x - 0.004, 0.2)], [(rx - x, 0.5), (rx - x + 0.006, 1.2)]]), "timber-weathered"))
        for r in "ab":
            p.append(shape(f"moss-beam-{r}", f"beam-{r}", "texture", tz, False, 0.4, strokes([[(-1.99, ZR[r] - 0.02), (-1.93, ZR[r] - 0.02)], [(-1.98, ZR[r] + 0.015), (-1.92, ZR[r] + 0.015)]]), "timber-weathered"))
    elif s == 100:
        e.append(shape("checks-beam-b", "beam-b", "texture", tz, False, 0.3, strokes([[(0.4, 0.02), (1.4, 0.012)], [(2.0, -0.03), (3.1, -0.03)]]), "timber-weathered"))
        e.append(shape("checks-post-b2", "post-b2", "texture", tz, False, 0.3, strokes([[(0.5, 0.01), (1.6, 0.012)]]), "timber-weathered"))
        e.append(shape("rot-fibres", "post-b1", "texture", tz, False, 0.15, strokes([[(0.13, 0.0), (0.3, 0.0)], [(0.2, -0.035), (0.42, -0.035)]]), "timber-rot"))
        e.append(shape("tie-wire-1", "rose-cane", "detail", tz, False, 0.2, poly(on(rig, "rose-cane", [(1.64, 1.92), (1.784, 1.92)]), False), "rose-canes"))
        f.append(shape("checks-rafter-9", "rafters", "texture", tz, False, 0.3, strokes([[(-0.1, 2.50), (1.2, 2.50)]]), "timber-weathered"))
        p.append(shape("checks-rafter-2", "rafters", "texture", tz, False, 0.3, strokes([[(RAFTER_X[1], -1.25), (RAFTER_X[1], 0.2)]]), "timber-weathered"))
    elif s == 200:
        e.append(shape("rot-mark", "post-b1", "texture", tz, False, 0.15, strokes([[(0.14, 0.0), (0.33, 0.0)]]), "timber-rot"))
    return {"elevation": e, "front": f, "plan": p}


def drawings(rig, parts, s):
    """🗺️ Elevation, front and plan shapes of scale 1:s: one filled shape per part, the ground lines and the traces of use."""
    views = {"elevation": [], "front": [], "plan": []}
    for part in parts:
        for v in views:
            if v not in part.views:
                continue
            role = part.role if not (part.role == "detail" and s == 500) else "body"
            extra = {"hatch": part.hatch[v]} if v in part.hatch and HATCHES[s] else {}
            views[v].append(shape(part.id, part.bone, role, 5 + depth(rig, part, v) + (0.002 if role != "body" else 0), True, part.tone, view_geometry(rig, part, v), part.region, part.material, **extra))
    views["elevation"].append(shape("ground-line", "post-b2", "ground", 0.1, False, 0.5, poly(on(rig, "post-b2", [(-2.5, 0), (2.7, 0)]), False)))
    views["front"].append(shape("ground-line", "post-b2", "ground", 0.1, False, 0.5, poly([(-2.1, 0), (2.0, 0)], False)))
    for v, items in traces(rig, s).items():
        views[v] += items
    return views


MARKER = {"rose-cane": (1.778, 1.20, -1.15), "rose-crown": (1.15, 2.57, -0.98)}
MASS_R = {50: 0.018, 100: 0.02, 200: 0.03, 500: 0.0375}


def volume(rig, parts, s):
    """🧊️ The authored volume of scale 1:s: body solids, thermal references with the transpiration outlets, structure references with joints and mass markers."""
    body = [p.solid() for p in parts]
    thermal = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts]
    er = {50: 0.04, 100: 0.045, 200: 0.05, 500: 0.06}[s]
    for aid, bone, c in TP:
        thermal.append({"id": f"th-{aid}", "kind": "ellipsoid", "bone": bone, "material": "rose-leaf", "role": "detail", "tone": 0.5, "radii": [er, er, er], "transform": {"translation": [r6(x) for x in rig.local(bone, *c)]}, "region": "rose-foliage", "tags": ["transpiration-rose"]})
    structure = [{"id": f"{'m' if p.struct == 'member' else 'j'}-{p.id}", "of": p.id, "member": p.bone, "part": p.struct} for p in parts if p.struct]
    jr = 0.033 if s == 50 else max(0.04, FEATURE[s] / 2 + 0.001)
    ball = {"kind": "ellipsoid", "material": "larch-weathered", "role": "detail", "tone": 0.3}
    for p in POSTS:
        structure.append({"id": f"j-head-{p}", "bone": f"post-{p}", **ball, "radii": [jr, jr, jr], "transform": {"translation": [Y_POST, 0, 0]}, "member": f"beam-{p[0]}", "part": "joint"})
    for r in "ab":
        for name, _, _ in BRACES:
            for end, u in (("foot", 0.0), ("head", BRACE_LEG * math.sqrt(2)))[1 if s == 500 else 0:]:
                structure.append({"id": f"j-brace-{r}{name}-{end}", "bone": f"brace-{r}{name}", **ball, "radii": [jr, jr, jr], "transform": {"translation": [r6(u), 0, 0]}, "member": f"brace-{r}{name}", "part": "joint"})
    for bid in rig.order:
        b = rig.bones[bid]
        if b["kg"] > 0:
            mr = MASS_R[s]
            structure.append({"id": f"mass-{bid}", "bone": bid, **ball, "radii": [mr, mr, mr], "transform": {"translation": [r6(x) for x in (rig.local(bid, *MARKER[bid]) if bid in MARKER else (b["mu"] / b["kg"], b["mv"] / b["kg"], 0))]}, "member": bid, "part": "mass"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


def masses(rig, parts):
    """⚖️ Bone masses and centres from the 1:50 parts (section x length x density)."""
    for p in parts:
        if p.kg <= 0:
            continue
        sm = p.samples()
        b = rig.bones[p.bone]
        b["kg"] += p.kg
        b["mu"] += p.kg * sum(a for a, _, _ in sm) / len(sm)
        b["mv"] += p.kg * sum(c for _, c, _ in sm) / len(sm)


def extent(rig, parts):
    """📦️ World bounding box of the rest pose of a parts list."""
    pts = []
    for p in parts:
        if p.kind == "ell":
            (cu, cv, cw), (ru, rv, rw) = p.geo["c"], p.geo["radii"]
            pts += [rig.world(p.bone, cu + a * ru, cv + b * rv, cw + c * rw) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
        else:
            pts += [rig.world(p.bone, *q) for q in p.samples()]
    return [min(q[i] for q in pts) for i in range(3)], [max(q[i] for q in pts) for i in range(3)]


BASES = [f"base-{p}" for p in POSTS]
CONTACTS = BASES + ["rose-root"]
RAFTER_N = 0.0072 * 3.0 * LARCH * 9.80665


def anchors(rig):
    """📍️ Contacts at the six shoes and the rose stool, the two hand holds of the replaced rafter, the load points and the transpiration outlets."""
    out = []
    for p in POSTS:
        out.append({"id": f"base-{p}", "bone": f"post-{p}", "x": 0, "y": 0, "kind": "contact", "title": t(f"Shoe of post {p.upper()} cast into its point footing", f"Schuh von Pfosten {p.upper()}, in sein Punktfundament einbetoniert"), "support": "fixed", "normalDeg": 90, "footprintLengthM": 0.4, "footprintWidthM": 0.4, "frictionCoefficient": 0.6})
    out.append({"id": "rose-root", "bone": "rose-cane", "x": 0, "y": 0, "kind": "contact", "title": t("Rose stool rooted in the planting pit beside the corner post", "Rosenstock, in der Pflanzgrube neben dem Eckpfosten verwurzelt"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.3, "footprintWidthM": 0.3, "frictionCoefficient": 0.6})
    for sd, z, en, de in (("l", 1.30, "left", "links"), ("r", -1.30, "right", "rechts")):
        out.append({"id": f"lift-{sd}", "bone": "rafter-new", "x": 0, "y": -0.06, "z": z, "kind": "load", "title": t(f"Hand hold under the {en} end of the replaced rafter", f"Griffstelle unter dem Ende des ersetzten Sparrens {de}")})
    u, v, _ = rig.local("post-b2", 0.06, 1.2)
    out.append({"id": "lean-post", "bone": "post-b2", "x": r6(u), "y": r6(v), "kind": "load", "title": t("Shoulder height on the front face of the middle right post", "Schulterhöhe an der Vorderfläche des mittleren rechten Pfostens")})
    out.append({"id": "hang-rafter", "bone": "rafters", "x": 0.47, "y": -0.06, "kind": "load", "title": t("Underside of the second rafter at mid span, where children hang", "Unterseite des zweiten Sparrens in Feldmitte, wo Kinder sich anhängen")})
    for aid, bone, c in TP:
        u, v, w = rig.local(bone, *c)
        out.append({"id": aid, "bone": bone, "x": r6(u), "y": r6(v), "z": r6(w), "kind": "emitter", "title": t("Transpiration of the rose foliage", "Transpiration des Rosenlaubs")})
    return out


SUN = {
    "in-service": {"timber-weathered": (1.0, 0.5), "timber-new": (1.0, 0.55), "timber-rot": (1.0, 0.1), "post-bases": (0.85, 0.3), "rose-foliage": (1.0, 0.6), "rose-canes": (0.9, 0.1)},
    "maintenance": {"timber-weathered": (1.0, 0.45), "timber-new": (1.0, 0.7), "timber-rot": (1.0, 0.1), "post-bases": (0.85, 0.3), "rose-foliage": (1.0, 0.55), "rose-canes": (0.9, 0.1)},
    "in-use": {"timber-weathered": (1.0, 0.55), "timber-new": (1.0, 0.6), "timber-rot": (1.0, 0.05), "post-bases": (0.85, 0.2), "rose-foliage": (1.0, 0.65), "rose-canes": (0.9, 0.1)},
    "winter-snow": {"timber-weathered": (0.85, 0.0), "timber-new": (0.7, 0.0), "timber-rot": (1.0, 0.0), "post-bases": (0.85, 0.0), "rose-foliage": (0.6, 0.0), "rose-canes": (0.9, 0.0)},
}


def binding(pose):
    """🌬️ Thermal binding of a pose: exposed and sunlit shares per region, wet rot, shoes in contact with the footing, transpiration strength."""
    cold = pose == "winter-snow"
    out = {}
    for reg, (ex, sun) in SUN[pose].items():
        b = {"exposedFraction": ex, "sunlitFraction": sun}
        if reg == "timber-rot":
            b["wettedness"] = 0.6 if not cold else 0.9
        if reg == "post-bases":
            b["contact"] = {"fraction": 0.15, "tempC": 22 if not cold else 1}
        if cold and reg in ("timber-weathered", "timber-new", "rose-foliage"):
            b["contact"] = {"fraction": 0.15 if reg == "timber-weathered" else 0.3, "tempC": 0}
        out[reg] = b
    return {"regions": out, "emitters": {"transpiration-rose": 0.05 if cold else 0.85}}


def poses():
    """🧍️ In service (default), maintenance (the replaced rafter lifted out of its notches), in use (shade, a leaning visitor, a hanging child) and winter snow."""
    hold = [{"id": f"hold-{sd}", "kind": "equipment", "title": t(f"Worker on a ladder carrying the {en} end of the rafter", f"Bauhofmitarbeiter auf der Leiter trägt das Sparrenende {de}"), "anchor": f"lift-{sd}", "fxN": 0, "fyN": round(RAFTER_N / 2, 1), "source": "authored-estimate", "reference": "din-68364"} for sd, en, de in (("l", "left", "links"), ("r", "right", "rechts"))]
    use = [
        {"id": "lean-visitor", "kind": "occupant", "title": t("Visitor leaning against the middle post in the shade", "Besucherin lehnt im Schatten am mittleren Pfosten"), "anchor": "lean-post", "fxN": -150, "fyN": -60, "source": "authored-estimate", "reference": "din-en-1991-1-1"},
        {"id": "hang-child", "kind": "occupant", "title": t("Child of 30 kg hanging from the second rafter", "Kind von 30 kg hängt am zweiten Sparren"), "anchor": "hang-rafter", "fxN": 0, "fyN": -294, "source": "authored-estimate", "reference": "din-en-1991-1-1"},
    ]
    snow = [{"id": f"snow-{r}", "kind": "snow", "title": t(f"Snow on rafters and rose canes, carried to the {en} beam (175 N/m)", f"Schnee auf Sparren und Rosentrieben, auf die {de} Pfette abgetragen (175 N/m)"), "distributed": {"bone": f"beam-{r}", "fromM": 0, "toM": 4.0, "wxNPerM": 0, "wyNPerM": -175}, "fxN": 0, "fyN": 0, "source": "literature", "reference": "din-en-1991-1-3"} for r, en, de in (("a", "left", "linke"), ("b", "right", "rechte"))]
    out = []
    for pid, bones, loads in (("in-service", {}, []), ("maintenance", {"rafter-new": {"dy": 0.45}}, hold), ("in-use", {}, use), ("winter-snow", {}, snow)):
        out.append({"id": pid, "title": POSE_TEXT[pid][0], "description": POSE_TEXT[pid][1], "bones": bones, "ground": "authored", "contacts": CONTACTS, "thermal": binding(pid), "loads": loads})
    return out


def clips():
    """🎞️ Lifting the replaced rafter out of its notches (maintenance) and a breezy afternoon in the shade (life in use)."""
    lift = {"id": "rafter-lift-out", "title": t("Lifting the replaced rafter out", "Ersetzten Sparren ausheben"), "description": t("Two depot workers on ladders loosen the two screws of the middle rafter, take hold under its ends and lift it 0.45 m straight up out of its notches to check the seat on the beams; everything else stays.", "Zwei Bauhofmitarbeiter auf Leitern lösen die beiden Schrauben des mittleren Sparrens, fassen unter seine Enden und heben ihn 0,45 m senkrecht aus den Kerven, um das Auflager auf den Pfetten zu prüfen; alles andere bleibt."), "durationS": 30, "fps": 10, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 8, "pose": "in-service", "ease": "smooth"}, {"t": 24, "pose": "maintenance", "ease": "linear"}, {"t": 30, "pose": "maintenance", "ease": "linear"}],
            "contacts": [{"anchor": a, "fromS": 0, "toS": 30} for a in CONTACTS],
            "phases": [{"id": "unscrewing", "fromS": 0, "toS": 6, "title": t("Unscrewing", "Lösen der Schrauben")}, {"id": "taking-hold", "fromS": 6, "toS": 8, "title": t("Taking hold", "Anfassen")}, {"id": "lifting", "fromS": 8, "toS": 24, "title": t("Lifting", "Anheben")}, {"id": "held", "fromS": 24, "toS": 30, "title": t("Held above the beams", "Über den Pfetten gehalten")}],
            "events": [{"t": 8, "kind": "load-on", "title": t("Both workers carry the rafter", "Beide Mitarbeiter tragen den Sparren"), "target": "hold-l"}, {"t": 8, "kind": "motion", "title": t("The rafter leaves its notches", "Der Sparren verlässt die Kerven")}, {"t": 24, "kind": "motion", "title": t("The rafter is held still", "Der Sparren wird ruhig gehalten")}],
            "tracks": []}
    sway = lambda a: {"rose-crown": {"angleDeg": a}}
    use = {"id": "shade-afternoon", "title": t("Afternoon in the shade", "Nachmittag im Schatten"), "description": t("A breezy summer afternoon: the rose crown sways a little on the rafters, a visitor leans against the middle post, a child hangs from a rafter for a few seconds and drops off again.", "Ein luftiger Sommernachmittag: die Rosenkrone schwingt leicht auf den Sparren, eine Besucherin lehnt am mittleren Pfosten, ein Kind hängt ein paar Sekunden an einem Sparren und lässt wieder los."), "durationS": 24, "fps": 25, "loop": True, "rootMotion": "none",
           "keys": [{"t": 0, "pose": "in-use", "ease": "smooth"}, {"t": 5, "pose": "in-use", "ease": "smooth", "bones": sway(1.4)}, {"t": 11, "pose": "in-use", "ease": "smooth", "bones": sway(-0.9)}, {"t": 17, "pose": "in-use", "ease": "smooth", "bones": sway(1.0)}, {"t": 24, "pose": "in-use", "ease": "smooth"}],
           "contacts": [{"anchor": a, "fromS": 0, "toS": 24} for a in CONTACTS],
           "phases": [{"id": "leaning", "fromS": 0, "toS": 9, "title": t("Leaning in the shade", "Anlehnen im Schatten")}, {"id": "hanging", "fromS": 9, "toS": 15, "title": t("A child hangs from the rafter", "Ein Kind hängt am Sparren")}, {"id": "breeze", "fromS": 15, "toS": 24, "title": t("Breeze in the rose", "Wind in der Rose")}],
           "events": [{"t": 1, "kind": "load-on", "title": t("The visitor leans against the post", "Die Besucherin lehnt sich an den Pfosten"), "target": "lean-visitor"}, {"t": 9, "kind": "load-on", "title": t("The child grabs the rafter", "Das Kind greift den Sparren"), "target": "hang-child"}, {"t": 14, "kind": "load-off", "title": t("The child drops off", "Das Kind lässt los"), "target": "hang-child"}, {"t": 21, "kind": "load-off", "title": t("The visitor walks on", "Die Besucherin geht weiter"), "target": "lean-visitor"}],
           "tracks": [{"target": "load:lean-visitor", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 1, "v": 0}, {"t": 2, "v": 1}, {"t": 20, "v": 1}, {"t": 21, "v": 0}, {"t": 24, "v": 0}]},
                      {"target": "load:hang-child", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 9, "v": 0}, {"t": 9.6, "v": 1}, {"t": 13.6, "v": 1}, {"t": 14, "v": 0}, {"t": 24, "v": 0}]}]}
    return [lift, use]


def symbol(lo, hi):
    """🔣️ The true-extent symbol for site plans at 1:200 and 1:500."""
    roof = lambda a0, a1: poly([(a0, Y_POST), (a1, Y_POST), (a1, Y_RAFTER), (a0, Y_RAFTER)])
    post = lambda a: poly([(a - 0.06, 0), (a + 0.06, 0), (a + 0.06, Y_POST), (a - 0.06, Y_POST)])
    rose = lambda a0, a1, b0, b1: {"kind": "ellipse", "cx": r6((a0 + a1) / 2), "cy": r6((b0 + b1) / 2), "rx": r6((a1 - a0) / 2), "ry": r6((b1 - b0) / 2)}
    g = {"elevation": [shape("roof", "ground", "body", 3, True, 0.65, roof(lo[0], 2.0)), shape("rose", "ground", "body", 4, True, 0.42, rose(0.25, hi[0], 2.5, hi[1]))] + [shape(f"post-{k}", "ground", "body", 2, True, 0.6, post(x)) for k, x in XP.items()],
         "front": [shape("roof", "ground", "body", 3, True, 0.65, roof(-1.5, hi[2])), shape("rose", "ground", "body", 4, True, 0.42, rose(lo[2], -0.06, 2.5, hi[1]))] + [shape(f"post-{r}", "ground", "body", 2, True, 0.6, post(z)) for r, z in ZR.items()],
         "plan": [shape("roof", "ground", "body", 3, True, 0.65, poly([(lo[0], -1.5), (2.0, -1.5), (2.0, hi[2]), (lo[0], hi[2])])), shape("rose", "ground", "body", 4, True, 0.42, rose(0.25, hi[0], lo[2], -0.06))]}
    return [{"id": "used-pergola-true-extent", "title": t("Pergola, true extent", "Pergola, wahre Ausdehnung"), "description": t("The pergola at real size for site plans: the 4.0 x 3.0 m rafter field as one rectangle and the rose over its front right corner as one ellipse; side view with the beam band and three posts, front view with the rafter band and two posts.", "Die Pergola in wahrer Größe für Lagepläne: das Sparrenfeld 4,0 x 3,0 m als ein Rechteck und die Rose über seiner vorderen rechten Ecke als eine Ellipse; Seitenansicht mit Pfettenband und drei Pfosten, Ansicht mit Sparrenband und zwei Pfosten."), "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [], "geometry": g, "dimensionalNote": t("True extent of the timber 4.0 x 3.0 m and 2.55 m high; with the rose 4.16 x 3.16 m and 2.91 m.", "Wahre Ausdehnung des Holzes 4,0 x 3,0 m und 2,55 m hoch; mit der Rose 4,16 x 3,16 m und 2,91 m.")}]


SPECIFIC_HEAT = {"larch-weathered": 1600, "larch-new": 1600, "larch-rot": 2200, "galv-steel": 460, "rose-leaf": 3500, "rose-petal": 3500, "rose-cane": 2400}
AREAS = {}


def thermal(areas, heat):
    """🌡️ Thermal model: five passive regions and the transpiring rose foliage; the pergola draws no power."""
    regs = []
    for rid, meta in REGIONS.items():
        r = {"id": rid, "title": meta["title"], "kind": meta["kind"], "model": meta.get("model", "passive"), "material": meta["material"], "areaM2": round(areas[rid], 3)}
        if "leaf" in meta:
            r["areaBasis"] = "exchange"
        r.update({"characteristicLengthM": meta["L"], "geometry": meta["geometry"], "skyViewFactor": meta["sky"], "layers": [], "heatCapacityJM2K": meta.get("cap") or round(heat[rid] / areas[rid])})
        if "leaf" in meta:
            r["leaf"] = meta["leaf"]
        r.update({"source": "authored-estimate", "reference": meta["ref"]})
        if rid == "timber-weathered":
            r.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regs.append(r)
    env = {"airTempC": 28, "meanRadiantTempC": 30, "relativeHumidity": 0.45, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.15, "pressurePa": 101325, "skyTempC": 14, "groundTempC": 38}
    emitter = {"id": "transpiration-rose", "kind": "transpiration", "title": t("Transpiration of the rose foliage (crown and post)", "Transpiration des Rosenlaubs (Krone und Pfosten)"), "anchor": TP[0][0], "anchors": [a for a, _, _ in TP], "directionDeg": 90, "diameterM": 0.5, "region": "rose-foliage", "source": "authored-estimate", "reference": "monteith-unsworth-2013"}
    return {"environment": env, "referenceEnvironment": "summer-hot-sun", "operating": [], "passengers": [], "regions": regs, "emitters": [emitter], "assumptions": THERMAL_ASSUMPTIONS}


TITLE = t("Used Park Pergola", "Gebrauchte Pergola")
SUMMARY = t(
    "A municipal larch pergola of 4.0 x 3.0 m as it stands after some eighteen years over a gravel sitting area of a city park: six posts 120 x 120 mm on hot-dip galvanised U-shaped post shoes that keep the end grain 108 mm above the ground, two beams 80 x 160 mm with eight pegged knee braces and nine cogged rafters 60 x 120 mm at 0.47 m, 2.55 m high. The timber is silver-grey and checked, the foot of the front left corner post has brown rot behind its shoe straps, the middle rafter was replaced in fresh larch, and a climbing rose tied to the front right corner post has spread over a quarter of the rafters. The pergola is passive (0 W); its story is the shade and the sun-heated grey timber.",
    "Eine kommunale Lärchenpergola von 4,0 x 3,0 m, wie sie nach etwa achtzehn Jahren über einem Kiesplatz im Stadtpark steht: sechs Pfosten 120 x 120 mm auf feuerverzinkten U-Pfostenschuhen, die das Hirnholz 108 mm über dem Boden halten, zwei Pfetten 80 x 160 mm mit acht verdübelten Kopfbändern und neun aufgekämmte Sparren 60 x 120 mm im Abstand von 0,47 m, 2,55 m hoch. Das Holz ist silbergrau und rissig, der Fuß des vorderen linken Eckpfostens hat Braunfäule hinter den Laschen seines Schuhs, der mittlere Sparren wurde in frischer Lärche ersetzt, und eine am vorderen rechten Eckpfosten aufgebundene Kletterrose hat sich über ein Viertel der Sparren gelegt. Die Pergola ist passiv (0 W); ihr Thema sind der Schatten und das sonnenerwärmte graue Holz.",
)
TAGS = [{"id": i, "title": t(en, de)} for i, en, de in (("used", "used", "gebraucht"), ("park", "park", "Park"), ("public-space", "public space", "öffentlicher Raum"), ("garden", "garden", "Garten"), ("pergola", "pergola", "Pergola"), ("shade", "shade", "Schatten"), ("timber", "timber", "Holz"), ("larch", "larch", "Lärche"), ("weathered", "weathered", "verwittert"), ("climber", "climber", "Kletterer"), ("rose", "rose", "Rose"), ("galvanised-steel", "galvanised steel", "verzinkter Stahl"), ("street-furniture", "street furniture", "Stadtmobiliar"))]
REFERENCES = [
    {"id": "din-en-338", "citation": "DIN EN 338:2016 Structural timber - Strength classes (C24: fm,k 24 MPa, E0,mean 11 GPa, characteristic density 350 kg/m3, mean density 420 kg/m3 for the class; European larch is graded into C24 and above)."},
    {"id": "din-68364", "citation": "DIN 68364:2003 Kennwerte von Holzarten - Rohdichte, Elastizitaetsmodul und Festigkeiten (European larch, Larix decidua: mean density about 600 kg/m3 at 12 % moisture, E about 13.8 GPa)."},
    {"id": "din-en-350", "citation": "DIN EN 350:2016 Durability of wood and wood-based products - Testing and classification (larch heartwood: durability class 3 to 4 against fungi; sapwood not durable)."},
    {"id": "din-68800-2", "citation": "DIN 68800-2:2012 Holzschutz - Teil 2: Vorbeugende bauliche Massnahmen im Hochbau (keep end grain clear of the ground and of splash water, drain and ventilate supports; post feet on steel shoes with clearance to the ground)."},
    {"id": "din-en-1995-1-1", "citation": "DIN EN 1995-1-1:2010 Eurocode 5: Design of timber structures - Part 1-1: General (service class 3 for timber exposed to the weather; kmod, notched members, dowel-type fasteners)."},
    {"id": "din-en-1991-1-1", "citation": "DIN EN 1991-1-1:2010 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads (roofs of category H: concentrated load Qk 1.0 kN for maintenance; horizontal loads from persons on barriers and partitions)."},
    {"id": "din-en-1991-1-3", "citation": "DIN EN 1991-1-3:2010 with DIN EN 1991-1-3/NA:2019, Snow loads: zone 2 at low altitude sk = 0.85 kN/m2, mu1 = 0.8, s = 0.68 kN/m2 on the covered plan area."},
    {"id": "din-en-1991-1-4", "citation": "DIN EN 1991-1-4:2010 with National Annex, Wind actions on structures (open frames and lattice structures; noted, not posed)."},
    {"id": "din-en-10219-2", "citation": "DIN EN 10219-2:2019 Cold formed welded steel structural hollow sections - Part 2 (CHS 48.3 x 4: 4.37 kg/m) and DIN EN 10058:2019 Hot rolled flat steel bars (flat 60 x 8: 3.77 kg/m)."},
    {"id": "din-en-iso-1461", "citation": "DIN EN ISO 1461:2022 Hot dip galvanized coatings on fabricated iron and steel articles (zinc coat 70 to 85 um on 3 to 8 mm sections; dull grey patina after years outdoors)."},
    {"id": "fll-fassadenbegruenung-2018", "citation": "FLL (2018). Fassadenbegruenungsrichtlinien - Richtlinien fuer die Planung, Bau und Instandhaltung von Fassadenbegruenungen. Forschungsgesellschaft Landschaftsentwicklung Landschaftsbau, Bonn: climbing roses as scramblers that must be tied to their support, growth height 3 to 5 m, fresh mass of a grown plant in the order of 10 to 20 kg."},
    {"id": "wood-handbook-2021", "citation": "Forest Products Laboratory (2021). Wood Handbook: Wood as an Engineering Material. General Technical Report FPL-GTR-282, USDA Forest Service (thermal conductivity and specific heat of softwoods against density and moisture; weathering to grey; strength loss by brown rot)."},
    {"id": "vdi-heat-atlas-2010", "citation": "VDI e. V. (2010). VDI Heat Atlas, 2nd ed., Springer, sections D6 and K1 (emissivities: planed wood 0.8 to 0.9, weathered zinc 0.2 to 0.3)."},
    {"id": "iso-10456-2007", "citation": "DIN EN ISO 10456:2010 Building materials and products - Hygrothermal properties (timber 500 to 700 kg/m3: 0.13 to 0.18 W/(m K), 1600 J/(kg K); steel 50 W/(m K), 450 J/(kg K))."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (solar absorptivity of wood, galvanised metal and vegetation)."},
    {"id": "jones-2014", "citation": "Jones, H. G. (2014). Plants and Microclimate, 3rd ed., Cambridge University Press (leaf energy balance, leaf area index, stomatal conductance)."},
    {"id": "monteith-unsworth-2013", "citation": "Monteith, J. L. and Unsworth, M. H. (2013). Principles of Environmental Physics, 4th ed., Academic Press (Penman-Monteith leaf transpiration)."},
    {"id": "pergola-catalogue-typical", "citation": "Catalogue-typical data of German municipal and garden-construction pergolas of the 2000s (types, not brands): larch or Douglas fir, posts 120 x 120 mm at 1.5 to 2.5 m, beams 80 x 160 mm, rafters 60 x 120 mm at 0.4 to 0.6 m with 0.3 to 0.4 m overhang and cut ends, clear height 2.2 to 2.4 m, U-shaped hot-dip galvanised post shoes with a 100 mm stand-off cast into point footings 0.4 x 0.4 x 0.8 m of C20/25."},
]
MATERIALS = [
    {"id": "larch-weathered", "title": t("European larch, silver-grey and checked after 18 years outdoors", "Europäische Lärche, silbergrau und rissig nach 18 Jahren im Freien"), "emissivity": 0.9, "solarAbsorptivity": 0.75, "densityKgM3": 600, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "din-68364"},
    {"id": "larch-new", "title": t("European larch, freshly sawn and still reddish yellow", "Europäische Lärche, frisch gesägt und noch rötlich gelb"), "emissivity": 0.88, "solarAbsorptivity": 0.55, "densityKgM3": 600, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "din-68364"},
    {"id": "larch-rot", "title": t("Larch with brown rot at the post foot, dark, soft and damp", "Lärche mit Braunfäule am Pfostenfuß, dunkel, weich und feucht"), "emissivity": 0.93, "solarAbsorptivity": 0.85, "densityKgM3": 450, "conductivityWmK": 0.2, "specificHeatJKgK": 2200, "elasticModulusPa": 6000000000, "strengthPa": 10000000, "source": "authored-estimate", "reference": "wood-handbook-2021"},
    {"id": "galv-steel", "title": t("Hot-dip galvanised steel S235 with dull grey zinc patina and rust at the bolts", "Feuerverzinkter Stahl S235 mit stumpfgrauer Zinkpatina und Rost an den Schrauben"), "emissivity": 0.28, "solarAbsorptivity": 0.8, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "authored-estimate", "reference": "vdi-heat-atlas-2010"},
    {"id": "rose-leaf", "title": t("Glossy dark green rose leaflets", "Glänzende dunkelgrüne Rosenfiederblättchen"), "emissivity": 0.96, "solarAbsorptivity": 0.6, "source": "authored-estimate", "reference": "jones-2014"},
    {"id": "rose-petal", "title": t("Pale pink rose petals", "Blassrosa Rosenblütenblätter"), "emissivity": 0.95, "solarAbsorptivity": 0.45, "source": "authored-estimate", "reference": "jones-2014"},
    {"id": "rose-cane", "title": t("Brown-green rose canes with prickles", "Braungrüne Rosentriebe mit Stacheln"), "emissivity": 0.94, "solarAbsorptivity": 0.7, "densityKgM3": 700, "conductivityWmK": 0.14, "specificHeatJKgK": 2400, "elasticModulusPa": 4000000000, "strengthPa": 40000000, "source": "authored-estimate", "reference": "wood-handbook-2021"},
]
REGIONS = {
    "timber-weathered": {"title": t("Grey weathered larch: posts, beams, knee braces and the eight original rafters", "Grau verwitterte Lärche: Pfosten, Pfetten, Kopfbänder und die acht ursprünglichen Sparren"), "kind": "surface", "material": "larch-weathered", "L": 0.12, "geometry": "vertical-plate", "sky": 0.6, "ref": "wood-handbook-2021"},
    "timber-new": {"title": t("Replaced middle rafter in fresh larch", "Ersetzter mittlerer Sparren aus frischer Lärche"), "kind": "surface", "material": "larch-new", "L": 0.12, "geometry": "horizontal-plate-up", "sky": 0.8, "ref": "wood-handbook-2021"},
    "timber-rot": {"title": t("Rotted, damp foot of the front left corner post", "Fauler, feuchter Fuß des vorderen linken Eckpfostens"), "kind": "surface", "material": "larch-rot", "L": 0.12, "geometry": "vertical-plate", "sky": 0.3, "ref": "wood-handbook-2021"},
    "post-bases": {"title": t("Galvanised post shoes: pins, plates, straps and bolts", "Verzinkte Pfostenschuhe: Dorne, Platten, Laschen und Schrauben"), "kind": "surface", "material": "galv-steel", "L": 0.2, "geometry": "vertical-plate", "sky": 0.3, "ref": "vdi-heat-atlas-2010"},
    "rose-foliage": {"title": t("Rose foliage and blooms on the rafters and up the corner post", "Rosenlaub und Blüten auf den Sparren und am Eckpfosten"), "kind": "foliage", "model": "leaf", "material": "rose-leaf", "L": 0.03, "geometry": "horizontal-plate-up", "sky": 0.8, "cap": 700, "leaf": {"stomatalConductanceMaxMS": 0.006, "leafAreaIndex": 2.2, "photosynthesis": "c3"}, "ref": "jones-2014"},
    "rose-canes": {"title": t("Rose stool, canes and leader", "Rosenstock, Triebe und Leittrieb"), "kind": "stem", "material": "rose-cane", "L": 0.02, "geometry": "cylinder", "sky": 0.3, "ref": "wood-handbook-2021"},
}
POSE_TEXT = {
    "in-service": (t("In service in the park", "Im Park in Betrieb"), t("The pergola stands on its six shoes over the gravel sitting area: grey checked larch, the fresh middle rafter, the rotted foot of the front left corner post and the rose in bloom over the front right corner.", "Die Pergola steht auf ihren sechs Schuhen über dem Kiesplatz: graue, rissige Lärche, der frische mittlere Sparren, der faule Fuß des vorderen linken Eckpfostens und die blühende Rose über der vorderen rechten Ecke.")),
    "maintenance": (t("Replaced rafter lifted out by the depot", "Ersetzter Sparren vom Bauhof ausgehoben"), t("Two depot workers on ladders have loosened the screws of the middle rafter and hold it 0.45 m above its notches to inspect the seat on the beams; each carries half of its 13 kg. Frame and rose stay in place.", "Zwei Bauhofmitarbeiter auf Leitern haben die Schrauben des mittleren Sparrens gelöst und halten ihn 0,45 m über seinen Kerven, um das Auflager auf den Pfetten zu prüfen; jeder trägt die Hälfte seiner 13 kg. Gerüst und Rose bleiben an ihrem Platz.")),
    "in-use": (t("Shade in use", "Schatten in Benutzung"), t("A summer afternoon: a visitor leans against the middle right post in the shade of rafters and rose (150 N sideways, 60 N down) and a child of 30 kg hangs from the second rafter at mid span.", "Ein Sommernachmittag: eine Besucherin lehnt im Schatten von Sparren und Rose am mittleren rechten Pfosten (150 N seitlich, 60 N nach unten), und ein Kind von 30 kg hängt in Feldmitte am zweiten Sparren.")),
    "winter-snow": (t("Winter under snow", "Winter unter Schnee"), t("Snow lies on the rafters and on the bare rose canes; the two beams each carry 175 N/m to their posts. No sun, the surfaces are near freezing.", "Schnee liegt auf den Sparren und auf den kahlen Rosentrieben; die beiden Pfetten tragen je 175 N/m zu ihren Pfosten ab. Keine Sonne, die Oberflächen sind nahe dem Gefrierpunkt.")),
}


def dec(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """🧾️ The eight decisions of a representation."""
    return {"silhouette": silhouette, "retained": retained, "merged": merged, "omitted": omitted, "thinElements": thin, "hatching": hatching, "styles": styles, "overlays": overlays}


STYLES_TEXT = t("Timber in mid grey tones, the replaced rafter light, the rotted foot dark, steel mid grey, foliage darker with light blooms; the outline of every part in the body pen.", "Holz in mittleren Grautönen, der ersetzte Sparren hell, der faule Fuß dunkel, Stahl mittelgrau, Laub dunkler mit hellen Blüten; der Umriss jedes Teils im Körperstift.")
OVERLAYS_TEXT = t("Thermal, force and moment views colour the same shapes by their regions and bones; loads of the poses are drawn at their anchors.", "Thermische, Kraft- und Momentenansicht färben dieselben Formen nach Regionen und Knochen; die Lasten der Posen stehen an ihren Ankern.")
REP_DECISIONS = {
    50: dec(
        t("The pergola at true size: posts 120 mm on shoes with a 48 mm pin, 140 mm plate, two 60 x 8 mm straps and four bolt heads each; beams 80 x 160 mm with cut lower end corners, knee braces 80 x 80 mm with plumb and level cuts, nine rafters 60 x 120 mm cogged 30 mm over the beams with cut ends; the rose as a stool, a main cane winding twice round the corner post, a second cane hanging off the beam end, a young shoot, a leader with four branches along the rafters, upright and hanging shoots, 105 leafy sprays of 0.20 to 0.33 m and 26 blooms of 90 mm.", "Die Pergola in wahrer Größe: Pfosten 120 mm auf Schuhen mit 48-mm-Dorn, 140-mm-Platte, zwei Laschen 60 x 8 mm und je vier Schraubenköpfen; Pfetten 80 x 160 mm mit abgeschrägten unteren Endecken, Kopfbänder 80 x 80 mm mit Lot- und Waageschnitt, neun Sparren 60 x 120 mm, 30 mm auf die Pfetten aufgekämmt, mit Zierschnitt; die Rose als Stock, ein Haupttrieb, der sich zweimal um den Eckpfosten windet, ein zweiter Trieb, der vom Pfettenkopf herabhängt, ein Jungtrieb, ein Leittrieb mit vier Ästen längs der Sparren, aufrechte und hängende Triebe, 105 Laubbüschel von 0,20 bis 0,33 m und 26 Blüten von 90 mm."),
        t("Rot at the foot of post B1 as a necked dark foot, the fresh rafter as the light one, drying checks, rust runs under the bolts, splash dirt on the post feet, pegs of the braces, carved initials, two tie wires of the rose.", "Fäule am Fuß von Pfosten B1 als eingeschnürter dunkler Fuß, der frische Sparren als der helle, Trockenrisse, Rostläufer unter den Schrauben, Spritzschmutz an den Pfostenfüßen, Holznägel der Kopfbänder, eingeritzte Initialen, zwei Bindedrähte der Rose."),
        t("Leaflets are merged into lobed sprays with gaps between them through which canes and timber show; nuts and washers into the bolt heads.", "Fiederblättchen sind zu gelappten Laubbüscheln zusammengefasst, zwischen denen Triebe und Holz sichtbar bleiben; Muttern und Scheiben zu den Schraubenköpfen."),
        t("The footings below ground, the rafter screws, prickles and single leaves.", "Die Fundamente unter Gelände, die Sparrenschrauben, Stacheln und einzelne Blätter."),
        t("Checks, rust runs, fibres of the rot and tie wires are open strokes in the texture and detail pens; in plan the straps hide in the plate outline.", "Risse, Rostläufer, Fäulnisfasern und Bindedrähte sind offene Striche in Textur- und Detailstift; im Grundriss verschwinden die Laschen im Plattenumriss."),
        t("End grain hatch at 45 degrees on the rafter ends in the side elevation and on the beam ends in the front elevation.", "Hirnholzschraffur unter 45 Grad auf den Sparrenköpfen in der Seitenansicht und auf den Pfettenköpfen in der Vorderansicht."), STYLES_TEXT, OVERLAYS_TEXT),
    100: dec(
        t("Drawn for 15 mm: posts, beams with cut ends, braces and the nine cogged rafters at true section; each shoe a 48 mm pin under a 15 mm plate; the rose with its three canes, leader, branches and shoots, 62 sprays of 0.26 to 0.40 m and 14 blooms of 100 mm.", "Für 15 mm gezeichnet: Pfosten, Pfetten mit Zierschnitt, Kopfbänder und die neun aufgekämmten Sparren im wahren Querschnitt; jeder Schuh ein 48-mm-Dorn unter einer 15-mm-Platte; die Rose mit ihren drei Trieben, Leittrieb, Ästen und Seitentrieben, 62 Laubbüscheln von 0,26 bis 0,40 m und 14 Blüten von 100 mm."),
        t("The rotted foot as a tapered dark block, the fresh rafter light, two checks, one tie wire, the straps of the shoes.", "Der faule Fuß als verjüngter dunkler Block, der frische Sparren hell, zwei Risse, ein Bindedraht, die Laschen der Schuhe."),
        t("Plate and straps thickened from 8 to 15 mm; the sprays are fewer and a fifth larger than at 1:50; the young shoot widened from 12 to 15 mm.", "Platte und Laschen von 8 auf 15 mm verstärkt; die Laubbüschel sind weniger und um ein Fünftel größer als bei 1:50; der Jungtrieb von 12 auf 15 mm verbreitert."),
        t("Bolts, pegs, rust runs, initials, half of the blooms.", "Schrauben, Holznägel, Rostläufer, Initialen, die Hälfte der Blüten."),
        t("Checks and the rot fibres are open texture strokes, the tie wire an open detail stroke.", "Risse und Fäulnisfasern sind offene Texturstriche, der Bindedraht ein offener Detailstrich."),
        t("No hatch: the end grain faces are 0.6 mm wide on paper.", "Keine Schraffur: die Hirnholzflächen sind auf dem Papier 0,6 mm breit."), STYLES_TEXT, OVERLAYS_TEXT),
    200: dec(
        t("Drawn for 30 mm: posts on one steel pin of 60 mm each, beams as a band with raked ends, braces, nine plain rafters 60 x 90 mm lying on the beams; the rose with two canes of 30 mm, leader, branches and shoots, 38 sprays of 0.34 to 0.50 m with a simpler five-lobed outline and six blooms of 110 mm.", "Für 30 mm gezeichnet: Pfosten auf je einem Stahldorn von 60 mm, Pfetten als Band mit geschrägten Enden, Kopfbänder, neun glatte Sparren 60 x 90 mm auf den Pfetten; die Rose mit zwei Trieben von 30 mm, Leittrieb, Ästen und Seitentrieben, 38 Laubbüscheln von 0,34 bis 0,50 m mit einfacherem fünflappigem Umriss und sechs Blüten von 110 mm."),
        t("The rotted foot as a dark block necked by 20 mm with one mark, the fresh rafter light.", "Der faule Fuß als dunkler, um 20 mm eingeschnürter Block mit einem Strich, der frische Sparren hell."),
        t("Pin, plate and straps are one pin widened from 48 to 60 mm; the cog of the rafters is merged into the rafter height (the rafter starts on the beam); the canes are widened from 24 to 30 mm and the main cane winds once round the post instead of twice.", "Dorn, Platte und Laschen sind ein von 48 auf 60 mm verbreiterter Dorn; die Kerve der Sparren ist in der Sparrenhöhe aufgegangen (der Sparren beginnt auf der Pfette); die Triebe sind von 24 auf 30 mm verbreitert, und der Haupttrieb windet sich einmal statt zweimal um den Pfosten."),
        t("Rafter end cuts, the young shoot with its sprays, checks, wires, pegs.", "Zierschnitte der Sparren, der Jungtrieb mit seinen Laubbüscheln, Risse, Drähte, Holznägel."),
        t("Only the rot mark remains as an open stroke.", "Nur der Fäulnisstrich bleibt als offener Strich."),
        t("No hatch.", "Keine Schraffur."), STYLES_TEXT, OVERLAYS_TEXT),
    500: dec(
        t("Drawn for 75 mm: six posts 120 mm standing on steel-toned shoe blocks, two plain beams, eight braces, nine rafters as slender bars of their true 60 mm lying on the beams, and the rose as one cane of 75 mm, a leader with four branches along the rafters and seventeen leafy sprays of 0.5 to 0.7 m on post, beam end and rafters.", "Für 75 mm gezeichnet: sechs Pfosten 120 mm auf stahlgrauen Schuhblöcken, zwei glatte Pfetten, acht Kopfbänder, neun Sparren als schlanke Stäbe in ihren wahren 60 mm auf den Pfetten und die Rose als ein Trieb von 75 mm, ein Leittrieb mit vier Ästen längs der Sparren und siebzehn Laubbüschel von 0,5 bis 0,7 m an Pfosten, Pfettenkopf und Sparren."),
        t("The rotted foot as a dark block, the fresh rafter as the light middle one of the nine.", "Der faule Fuß als dunkler Block, der frische Sparren als der helle mittlere der neun."),
        t("The cane stands 0.15 m off the post corner so that post and cane print apart. Widened: the shoe pin from 48 to the 120 mm of the post, the cane from 24 to 75 mm. The dark rotted foot is drawn 0.31 m high instead of 0.25 m. The rafters keep their true 60 mm as declared slender bars (0.12 mm on paper), the 105 sprays are typified as seventeen large ones of 90 mm depth.", "Der Trieb steht 0,15 m neben der Pfostenecke, damit Pfosten und Trieb getrennt drucken. Verbreitert: der Schuhdorn von 48 auf die 120 mm des Pfostens, der Trieb von 24 auf 75 mm. Der dunkle faule Fuß ist 0,31 m statt 0,25 m hoch gezeichnet. Die Sparren behalten als erklärte schlanke Stäbe ihre wahren 60 mm (0,12 mm auf dem Papier), die 105 Laubbüschel sind zu siebzehn großen von 90 mm Tiefe typisiert."),
        t("End cuts, cogs, blooms, the young shoot, every stroke of wear.", "Zierschnitte, Kerven, Blüten, der Jungtrieb, jeder Gebrauchsstrich."),
        t("No open strokes besides the ground line.", "Keine offenen Striche außer der Bodenlinie."),
        t("No hatch.", "Keine Schraffur."), STYLES_TEXT, OVERLAYS_TEXT),
}
VOLUME_DECISIONS = {
    50: [t("Body for 7.5 mm: every shoe as a turned pin, an 8 mm plate, two 8 mm straps and four bolt heads; posts as boxes, the rotted foot of post B1 as an extruded necked profile; beams and braces as extrusions of their true outlines, rafters as extrusions with two 30 mm cogs and cut ends; the rose as an ellipsoid stool, capsule chains for canes, leader, branches and shoots, 105 sprays as lobed plates of 30 mm leaf depth, each turned on its own, and 26 bloom spheres of 90 mm.", "Körper für 7,5 mm: jeder Schuh als gedrehter Dorn, 8-mm-Platte, zwei 8-mm-Laschen und vier Schraubenköpfe; Pfosten als Quader, der faule Fuß von Pfosten B1 als extrudiertes eingeschnürtes Profil; Pfetten und Kopfbänder als Extrusionen ihrer wahren Umrisse, Sparren als Extrusionen mit zwei 30-mm-Kerven und Zierschnitt; die Rose als Ellipsoid-Stock, Kapselketten für Triebe, Leittrieb, Äste und Seitentriebe, 105 Laubbüschel als gelappte, 30 mm tiefe, frei gedrehte Platten und 26 Blütenkugeln von 90 mm."),
         t("Thermal list: every body solid by reference in its region, plus three transpiration outlets inside the foliage. Structure list: posts, rotted foot, beams, braces, rafters, the main cane and the leader as members, pins and plates as joints, a joint ball at every post head and brace end, one mass marker per bone.", "Thermische Liste: jeder Körper als Verweis in seiner Region, dazu drei Transpirationsauslässe im Laub. Tragwerksliste: Pfosten, fauler Fuß, Pfetten, Kopfbänder, Sparren, Haupttrieb und Leittrieb als Stäbe, Dorne und Platten als Knoten, eine Knotenkugel an jedem Pfostenkopf und Kopfbandende, ein Massenpunkt je Knochen.")],
    100: [t("Body for 15 mm: shoe as pin, 15 mm plate and two straps thickened to 15 mm (bolts left out), the rotted foot as a four-point taper, rafters with cogs and a larger end cut; rose with the same canes, 62 sprays of 35 mm depth and 14 blooms of 100 mm.", "Körper für 15 mm: Schuh als Dorn, 15-mm-Platte und zwei auf 15 mm verstärkte Laschen (Schrauben entfallen), der faule Fuß als Vierpunkt-Verjüngung, Sparren mit Kerven und größerem Zierschnitt; Rose mit denselben Trieben, 62 Laubbüscheln von 35 mm Tiefe und 14 Blüten von 100 mm."),
          t("Thermal and structure lists follow the body of this scale by reference; joint balls of 80 mm.", "Thermische und Tragwerksliste folgen dem Körper dieses Maßstabs als Verweise; Knotenkugeln von 80 mm.")],
    200: [t("Body for 30 mm: each shoe one pin of 60 mm, the rotted foot a block necked to 100 mm, beams with raked ends, rafters as plain boxes 60 x 90 mm lying on the beams (cog merged), the rose with canes of 30 mm, 38 five-lobed sprays of 50 mm depth and six blooms of 110 mm.", "Körper für 30 mm: jeder Schuh ein Dorn von 60 mm, der faule Fuß ein auf 100 mm eingeschnürter Block, Pfetten mit geschrägten Enden, Sparren als glatte Quader 60 x 90 mm auf den Pfetten (Kerve aufgegangen), die Rose mit Trieben von 30 mm, 38 fünflappigen Laubbüscheln von 50 mm Tiefe und sechs Blüten von 110 mm."),
          t("Thermal and structure lists follow the body of this scale by reference.", "Thermische und Tragwerksliste folgen dem Körper dieses Maßstabs als Verweise.")],
    500: [t("Body for 75 mm: shoe blocks of the post section, plain beams, braces at their true 80 mm, the nine rafters as declared `slender` bars 60 x 100 mm lying on the beams, the rose as one cane, a leader and four branches of 75 mm and seventeen sprays of 90 mm depth. The model is the minimum that still shows posts, braces, rafters, the fresh rafter, the rot and the rose.", "Körper für 75 mm: Schuhblöcke im Pfostenquerschnitt, glatte Pfetten, Kopfbänder in ihren wahren 80 mm, die neun Sparren als erklärte schlanke (`slender`) Stäbe 60 x 100 mm auf den Pfetten, die Rose als ein Trieb, ein Leittrieb und vier Äste von 75 mm und siebzehn Laubbüschel von 90 mm Tiefe. Das Modell ist das Minimum, das noch Pfosten, Kopfbänder, Sparren, den frischen Sparren, die Fäule und die Rose zeigt."),
          t("Thermal and structure lists follow the body of this scale by reference; of the brace joints only the heads under the beams remain.", "Thermische und Tragwerksliste folgen dem Körper dieses Maßstabs als Verweise; von den Kopfbandknoten bleiben nur die Köpfe unter den Pfetten.")],
}
STRUCTURE_ASSUMPTIONS = [
    t("Two parallel frames: three larch posts 120 x 120 mm (C24) per row at 1.70 m carry a beam 80 x 160 mm, stiffened along the row by four pegged knee braces 80 x 80 mm at 45 degrees with 0.50 m legs. Each post stands on a hot-dip galvanised U-shaped shoe (pin CHS 48.3 x 4, plate 140 x 140 x 8, straps 60 x 8, two M12 bolts) cast into a point footing 0.4 x 0.4 x 0.8 m of C20/25; the footings stay in the ground and are not part of the asset. Across the rows only the rafters and the fixity of the shoes stiffen the pergola.", "Zwei parallele Rahmen: drei Lärchenpfosten 120 x 120 mm (C24) je Reihe im Abstand von 1,70 m tragen eine Pfette 80 x 160 mm, längs der Reihe durch vier verdübelte Kopfbänder 80 x 80 mm unter 45 Grad mit 0,50 m Schenkeln ausgesteift. Jeder Pfosten steht auf einem feuerverzinkten U-Pfostenschuh (Dorn RO 48,3 x 4, Platte 140 x 140 x 8, Laschen 60 x 8, zwei Schrauben M12), einbetoniert in ein Punktfundament 0,4 x 0,4 x 0,8 m aus C20/25; die Fundamente bleiben im Boden und gehören nicht zum Asset. Quer zu den Reihen steifen nur die Sparren und die Einspannung der Schuhe aus."),
    t("Nine rafters 60 x 120 mm span 2.30 m between the beams with 0.35 m overhangs, cogged 30 mm and screwed. Masses are section x length x 600 kg/m3 (larch at about 15 % moisture, DIN 68364): post 18.9 kg, beam 30.7 kg, brace 2.7 kg, rafter 13.0 kg; a shoe is 3.5 kg of steel; the rose is 15.8 kg fresh mass (FLL), 8.8 kg on the canes at the post and 7.0 kg lying on the rafters. The rig carries the eight old rafters on one row bone.", "Neun Sparren 60 x 120 mm spannen 2,30 m zwischen den Pfetten mit 0,35 m Überstand, 30 mm aufgekämmt und verschraubt. Massen sind Querschnitt x Länge x 600 kg/m3 (Lärche bei etwa 15 % Feuchte, DIN 68364): Pfosten 18,9 kg, Pfette 30,7 kg, Kopfband 2,7 kg, Sparren 13,0 kg; ein Schuh hat 3,5 kg Stahl; die Rose hat 15,8 kg Frischmasse (FLL), 8,8 kg an den Trieben am Pfosten und 7,0 kg auf den Sparren. Das Rig trägt die acht alten Sparren an einem Reihenknochen."),
    t("The brown rot has taken about 12 mm from two faces of the foot of post B1 over 0.25 m; the remaining section of about 96 x 120 mm under 0.5 kN of dead load stays far below the compressive strength, so the pergola is still in service and the depot watches the foot.", "Die Braunfäule hat am Fuß von Pfosten B1 auf 0,25 m etwa 12 mm von zwei Flächen genommen; der Restquerschnitt von etwa 96 x 120 mm bleibt unter 0,5 kN Eigenlast weit unter der Druckfestigkeit, die Pergola ist also weiter in Betrieb, und der Bauhof beobachtet den Fuß."),
    t("In use a leaning visitor (150 N horizontal, 60 N down at 1.2 m) and a child of 30 kg hanging at mid span of a rafter (294 N, below the 1.0 kN maintenance point load of DIN EN 1991-1-1) are authored estimates. Snow is 0.68 kN/m2 (DIN EN 1991-1-3/NA, zone 2) on 1.6 m2 of rafters and about 0.4 m2 of canes, 175 N/m per beam. In maintenance the two workers are applied carrying forces of half the rafter weight each, because supports of the archive are springs of equal stiffness that would share the weight of the whole pergola with the hands. Wind on the open frame is noted, not posed.", "In Benutzung sind eine anlehnende Besucherin (150 N horizontal, 60 N nach unten in 1,2 m Höhe) und ein Kind von 30 kg, das in Feldmitte an einem Sparren hängt (294 N, unter der Wartungs-Einzellast von 1,0 kN nach DIN EN 1991-1-1), Autorenschätzungen. Schnee sind 0,68 kN/m2 (DIN EN 1991-1-3/NA, Zone 2) auf 1,6 m2 Sparren und etwa 0,4 m2 Triebe, 175 N/m je Pfette. In der Wartung sind die beiden Mitarbeiter als Tragkräfte von je der halben Sparrenlast angesetzt, weil Lager des Archivs gleich steife Federn sind, die das Gewicht der ganzen Pergola mit den Händen teilen würden. Wind auf das offene Gerüst ist vermerkt, nicht als Pose angesetzt."),
]
THERMAL_ASSUMPTIONS = [
    t("Five regions are passive surfaces (solar gain, long-wave exchange with sky and ground, convection in the park breeze, heat capacity of the section); the rose foliage is a leaf surface that transpires through one emitter spread over three outlets. The pergola draws no power (passive, 0 W).", "Fünf Regionen sind passive Flächen (Solargewinn, langwelliger Austausch mit Himmel und Boden, Konvektion im Parkwind, Wärmekapazität des Querschnitts); das Rosenlaub ist eine Blattfläche, die über einen auf drei Auslässe verteilten Emitter transpiriert. Die Pergola nimmt keine Leistung auf (passiv, 0 W)."),
    t("Weathered surfaces differ from new ones: silver-grey larch absorbs about 0.75 of the sun against 0.55 for the fresh reddish rafter, so the old rafters run several kelvin warmer in full sun; the damp rotted foot absorbs 0.85 but stays cool by evaporation (wettedness 0.6); the dull zinc patina emits 0.28 against 0.05 to 0.13 when new (VDI Heat Atlas, Incropera). All values are authored estimates from the cited literature.", "Verwitterte Flächen unterscheiden sich von neuen: silbergraue Lärche absorbiert etwa 0,75 der Sonne gegenüber 0,55 beim frischen rötlichen Sparren, die alten Sparren werden in voller Sonne also mehrere Kelvin wärmer; der feuchte faule Fuß absorbiert 0,85, bleibt aber durch Verdunstung kühl (Benetzung 0,6); die stumpfe Zinkpatina emittiert 0,28 gegenüber 0,05 bis 0,13 im Neuzustand (VDI-Wärmeatlas, Incropera). Alle Werte sind Autorenschätzungen aus der zitierten Literatur."),
    t("Sunlit shares per pose are for a summer afternoon with the sun from the south-west: rafters and beam tops in the sun, post faces half shaded, the shoes and the rotted foot in the shade of beams and rose. The shade the pergola gives is its use; the foliage shades about a quarter of the rafter field.", "Die besonnten Anteile je Pose gelten für einen Sommernachmittag mit Sonne aus Südwest: Sparren und Pfettenoberseiten in der Sonne, Pfostenflächen halb beschattet, die Schuhe und der faule Fuß im Schatten von Pfetten und Rose. Der Schatten, den die Pergola spendet, ist ihr Gebrauch; das Laub beschattet etwa ein Viertel des Sparrenfelds."),
]


def main():
    """🚀️ Builds and writes the document."""
    rig = build_rig()
    per = {s: parts_of(rig, s) for s in SCALES}
    masses(rig, per[50])
    lo, hi = extent(rig, per[50])
    areas, heat = {}, {}
    for p in per[50]:
        areas[p.region] = areas.get(p.region, 0.0) + p.area()
        heat[p.region] = heat.get(p.region, 0.0) + p.kg * SPECIFIC_HEAT[p.material]
    print("[DEBUG] analytic areas", {k: round(v, 3) for k, v in areas.items()})
    areas.update(AREAS)
    total = sum(b["kg"] for b in rig.bones.values())
    reps, vols = {}, {}
    for s in SCALES:
        reps[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": drawings(rig, per[s], s), "decisions": REP_DECISIONS[s]}
        vols[str(s)] = volume(rig, per[s], s)
    asset = {
        "id": "used-pergola", "category": "components", "title": TITLE, "summary": SUMMARY, "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES}),
        "dimensions": {"heightM": r6(hi[1]), "widthM": r6(hi[0] - lo[0]), "depthM": r6(hi[2] - lo[2]), "massKg": round(total, 2)},
        "materials": MATERIALS,
        "rig": {"kind": "structural", "root": "ground", "bones": rig.json()},
        "anchors": anchors(rig),
        "representations": reps,
        "symbols": symbol(lo, hi),
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(areas, heat),
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [], "assumptions": STRUCTURE_ASSUMPTIONS, "clinical": False},
        "volumes": vols,
        "presentation": {"defaultPose": "in-service", "defaultClip": "shade-afternoon", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print("[DEBUG] extent", [round(x, 4) for x in lo], [round(x, 4) for x in hi], "mass", round(total, 2))
    print("[DEBUG] bone masses", {k: round(b["kg"], 2) for k, b in rig.bones.items() if b["kg"]})
    for s in SCALES:
        v = vols[str(s)]
        print("[DEBUG] scale", s, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]), "shapes", [len(reps[str(s)]["geometry"][k]) for k in ("elevation", "front", "plan")])


if __name__ == "__main__":
    main()
