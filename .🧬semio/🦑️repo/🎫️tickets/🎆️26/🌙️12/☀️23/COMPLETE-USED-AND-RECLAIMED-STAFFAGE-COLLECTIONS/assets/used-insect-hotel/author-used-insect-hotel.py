"""🐝️ Writes the asset document of the used insect hotel (`🔣️.json` next to this file) from hand-chosen numbers.

Run `python3 author-used-insect-hotel.py`. Every part is stated once per scale in world metres (x ahead, y up, z to the left) on its bone;
the body solid, the side elevation, the front elevation and the plan of that scale are written from these numbers, and every view gets its
own hand-drawn line work (`traces_*`). Each scale has its own parts list (`parts_50`, `parts_100`, `parts_200`, `parts_500`).
See `../../reports/used-insect-hotel.md` for the reference table.
"""
import json
import math
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
SCALES = (50, 100, 200, 500)
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": None, "ground": 0.25}, 500: {"body": 0.14, "detail": None, "texture": 0.1, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
MASS_R = {50: 0.01, 100: 0.012, 200: 0.016, 500: 0.038}
ALL_VIEWS = ("elevation", "front", "plan")
FRONT = ("elevation", "front")
SIDE = ("elevation", "front")

PZ = 0.405
SLOPE = 0.315 / 0.53
GUARD_X, GUARD_Y = 0.12, 1.235
BOX_OUT, FLAP_OPEN = 0.16, 100
WIRE, MESH_X = 0.001, 0.115
DENSITY = {"larch-weathered": 600.0, "larch-new": 590.0, "hardwood-drilled": 700.0, "clay-brick": 1800.0, "reed": 150.0, "pine-cone": 300.0, "bitumen-felt": 1100.0, "galv-rusted": 7850.0, "concrete-weathered": 2300.0}
SPECIFIC_HEAT = {"larch-weathered": 1600.0, "larch-new": 1600.0, "hardwood-drilled": 1600.0, "clay-brick": 1000.0, "reed": 1500.0, "pine-cone": 1600.0, "bitumen-felt": 1000.0, "galv-rusted": 460.0, "concrete-weathered": 1000.0}


def t(en, de):
    """💬️ A bilingual text."""
    return {"en": en, "de": de}


def r6(v):
    """🎯️ Rounds a number to micrometres for stable output."""
    return round(float(v) + 0.0, 6)


def under(z, ridge=1.565):
    """🏠️ Height of a roof plane at the lateral position z for a ridge height."""
    return ridge - SLOPE * abs(z)


SEC_POST = {"areaM2": 8.1e-3, "secondMomentM4": 5.4675e-6, "extremeFibreM": 0.045, "material": "larch-weathered", "title": t("Larch post 90 x 90 mm, C24", "Lärchenpfosten 90 x 90 mm, C24")}
BONE_TITLES = {
    "ground": t("Ground reference: the lawn edge the hotel stands on", "Bodenbezug: der Rasenrand, an dem das Hotel steht"),
    "footing-l": t("Left point footing: the visible top of the concrete that stays in the ground", "Linkes Punktfundament: die sichtbare Oberseite des Betons, der im Boden bleibt"),
    "footing-r": t("Right point footing: the visible top of the concrete that stays in the ground", "Rechtes Punktfundament: die sichtbare Oberseite des Betons, der im Boden bleibt"),
    "post-l": t("Left post from its post shoe up to the roof", "Linker Pfosten vom Pfostenschuh bis unter das Dach"),
    "post-r": t("Right post from its post shoe up to the roof", "Rechter Pfosten vom Pfostenschuh bis unter das Dach"),
    "cabinet": t("Cabinet between the posts: bottom, top, sides, back, divider, shelves and the two gable boards", "Kasten zwischen den Pfosten: Boden, Deckel, Seiten, Rückwand, Mittelwand, Fachböden und die beiden Giebelbretter"),
    "roof": t("Gable roof: two boarded planes with roofing felt and the ridge strip", "Satteldach: zwei verbretterte Flächen mit Dachpappe und Firststreifen"),
    "guard": t("Bird guard: mesh frame hinged under the eaves, swinging up and forward", "Vogelschutz: Gitterrahmen, unter der Traufe angeschlagen, schwingt nach vorn oben"),
    "reed-box": t("Removable reed cassette of the upper left compartment, sliding out forward", "Herausnehmbare Schilfkassette des oberen linken Fachs, nach vorn herausziehbar"),
    "fill-bricks": t("Three perforated bricks stacked in the lower left compartment", "Drei Lochziegel, im unteren linken Fach gestapelt"),
    "fill-logs": t("Two drilled log rounds in the lower right compartment", "Zwei gebohrte Stammscheiben im unteren rechten Fach"),
    "fill-block": t("Drilled hardwood block in the middle right compartment", "Gebohrter Hartholzblock im mittleren rechten Fach"),
    "fill-cones": t("What is left in the emptied upper right compartment: three pine cones", "Was im geleerten oberen rechten Fach liegen blieb: drei Kiefernzapfen"),
}


class Rig:
    """🦴️ A sagittal rig authored by world rest origins and world angles; the placements relative to the parents are derived."""

    def __init__(self):
        self.bones = {}
        self.order = []

    def add(self, bid, parent, x, y, z, angle, length, joint, section=None):
        """➕️ Adds a bone at the world rest origin (x, y, z) with the world angle `angle` in degrees."""
        self.bones[bid] = {"id": bid, "parent": parent, "x": x, "y": y, "z": z, "a": angle, "L": length, "joint": joint, "section": section, "kg": 0.0, "mu": 0.0, "mv": 0.0}
        self.order.append(bid)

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
            e = {"id": bid, "parent": b["parent"], "title": BONE_TITLES[bid], "x": r6(rx), "y": r6(ry)}
            if abs(rz) > 1e-9:
                e["z"] = r6(rz)
            e.update({"angleDeg": r6(ra), "lengthM": r6(b["L"]), "joint": b["joint"]})
            if b["kg"] > 0:
                e["mass"] = {"kg": round(b["kg"], 3), "comX": r6(b["mu"] / b["kg"]), "comY": r6(b["mv"] / b["kg"]), "distribution": "point", "source": "authored-estimate", "reference": "insect-hotel-typical"}
            if b["section"]:
                e["section"] = b["section"]
            out.append(e)
        return out


def build_rig():
    """🦴️ Ground, two footings, two posts, cabinet, roof, the hinged bird guard, the sliding reed cassette and the four fixed fillings."""
    rig = Rig()
    fixed = {"type": "fixed"}
    rig.add("ground", None, 0, 0, 0, 0, 0, fixed)
    rig.add("footing-l", "ground", 0, 0, PZ, 0, 0.15, fixed)
    rig.add("footing-r", "ground", 0, 0, -PZ, 0, 0.15, fixed)
    rig.add("post-l", "footing-l", 0, 0, PZ, 90, 1.32, fixed, SEC_POST)
    rig.add("post-r", "footing-r", 0, 0, -PZ, 90, 1.32, fixed, SEC_POST)
    rig.add("cabinet", "post-l", 0, 0.50, 0, 0, 0.10, fixed)
    rig.add("roof", "cabinet", 0, 1.25, 0, 0, 0.18, fixed)
    rig.add("guard", "cabinet", GUARD_X, GUARD_Y, 0, -90, 0.72, {"type": "revolute", "minDeg": 0, "maxDeg": 110})
    rig.add("reed-box", "cabinet", 0.08, 0.891, 0.214, 0, 0.08, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.2})
    rig.add("fill-bricks", "cabinet", 0, 0.528, 0.214, 0, 0.08, fixed)
    rig.add("fill-logs", "cabinet", 0, 0.528, -0.138, 0, 0.08, fixed)
    rig.add("fill-block", "cabinet", 0, 0.784, -0.138, 0, 0.08, fixed)
    rig.add("fill-cones", "cabinet", 0, 1.034, -0.138, 0, 0.08, fixed)
    return rig


RIG = build_rig()


def shoelace(pr):
    """🔺️ Area of a simple polygon."""
    return abs(sum(pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1] for i in range(len(pr)))) / 2


def centroid(pr):
    """🎯️ Centroid of a simple polygon."""
    cr = [pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1] for i in range(len(pr))]
    a = sum(cr) / 2
    return (sum((pr[i][0] + pr[(i + 1) % len(pr)][0]) * cr[i] for i in range(len(pr))) / (6 * a), sum((pr[i][1] + pr[(i + 1) % len(pr)][1]) * cr[i] for i in range(len(pr))) / (6 * a))


def perimeter(pr):
    """📏️ Perimeter of a polygon."""
    return sum(math.dist(pr[i], pr[(i + 1) % len(pr)]) for i in range(len(pr)))


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def rect(a0, a1, b0, b1):
    """▭️ The corners of an axis-parallel rectangle."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def strokes(segments):
    """〰️ Several open strokes as one path."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in seg) for seg in segments)}


def dots(centres, r):
    """⚫️ Several filled discs as one path."""
    return {"kind": "path", "d": " ".join(f"M {r6(x + r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x - r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x + r)} {r6(y)} Z" for x, y in centres)}


def rings(circles):
    """⭕️ Several circles as one path of open outlines."""
    return {"kind": "path", "d": " ".join(f"M {r6(x + r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x - r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x + r)} {r6(y)}" for x, y, r in circles)}


def quads(rects):
    """◼️ Several filled rectangles (a0, a1, b0, b1) as one path."""
    return {"kind": "path", "d": " ".join(f"M {r6(a0)} {r6(b0)} L {r6(a1)} {r6(b0)} L {r6(a1)} {r6(b1)} L {r6(a0)} {r6(b1)} Z" for a0, a1, b0, b1 in rects)}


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


def circle(cz, cy, r, n, phase=0.0, wobble=()):
    """🪵️ A polygon round (z, y) with n corners; `wobble` scales single radii for a grown outline."""
    return [(cz + r * (wobble[i % len(wobble)] if wobble else 1) * math.cos(phase + 2 * math.pi * i / n), cy + r * (wobble[i % len(wobble)] if wobble else 1) * math.sin(phase + 2 * math.pi * i / n)) for i in range(n)]


class Part:
    """🧩️ One physical part in world metres on its bone: a box, a gable prism (profile in the (z, y) plane swept ahead) or an ellipsoid."""

    def __init__(self, pid, bone, kind, geo, material, region, tone, struct=None, views=ALL_VIEWS, flags=None, hatch=None, role="body", prio=None):
        self.id, self.bone, self.kind, self.geo = pid, bone, kind, geo
        self.material, self.region, self.tone, self.role = material, region, tone, role
        self.struct, self.views, self.flags, self.hatch, self.prio = struct, set(views), flags or {}, hatch, prio
        self.kg = 0.0

    def bounds(self):
        """📦️ World bounding box ((x0, y0, z0), (x1, y1, z1))."""
        g = self.geo
        if self.kind == "box":
            return (g["x"][0], g["y"][0], g["z"][0]), (g["x"][1], g["y"][1], g["z"][1])
        if self.kind == "gab":
            zs, ys = [p[0] for p in g["profile"]], [p[1] for p in g["profile"]]
            return (g["x"][0], min(ys), min(zs)), (g["x"][1], max(ys), max(zs))
        (cx, cy, cz), (rx, ry, rz) = g["c"], g["r"]
        return (cx - rx, cy - ry, cz - rz), (cx + rx, cy + ry, cz + rz)

    def volume(self):
        """🧮️ Volume in cubic metres."""
        g = self.geo
        if self.kind == "box":
            return (g["x"][1] - g["x"][0]) * (g["y"][1] - g["y"][0]) * (g["z"][1] - g["z"][0])
        if self.kind == "gab":
            return (shoelace(g["profile"]) - sum(shoelace(h) for h in g.get("holes", ()))) * (g["x"][1] - g["x"][0])
        return 4 / 3 * math.pi * g["r"][0] * g["r"][1] * g["r"][2]

    def centre(self):
        """⚖️ World centre of volume."""
        g = self.geo
        if self.kind == "gab":
            cz, cy = centroid(g["profile"])
            return ((g["x"][0] + g["x"][1]) / 2, cy, cz)
        lo, hi = self.bounds()
        return tuple((a + b) / 2 for a, b in zip(lo, hi))

    def area(self):
        """📐️ Outer area of the part alone in square metres."""
        g = self.geo
        if self.kind == "box":
            a, b, c = (g[k][1] - g[k][0] for k in "xyz")
            return 2 * (a * b + b * c + c * a)
        if self.kind == "gab":
            return perimeter(g["profile"]) * (g["x"][1] - g["x"][0]) + 2 * shoelace(g["profile"])
        a, b, c = g["r"]
        p = 1.6075
        return 4 * math.pi * (((a * b) ** p + (a * c) ** p + (b * c) ** p) / 3) ** (1 / p)

    def side_profile(self):
        """🔁️ The sagittal outline of the part in the frame of its bone."""
        lo, hi = self.bounds()
        return [RIG.local(self.bone, x, y)[:2] for x, y in rect(lo[0], hi[0], lo[1], hi[1])]

    def solid(self):
        """🧊️ The body solid in the rest frame of the bone."""
        g, b = self.geo, RIG.bones[self.bone]
        upright = abs(math.cos(math.radians(b["a"]))) < 1e-9
        s = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        lo, hi = self.bounds()
        if self.kind == "box":
            cu, cv, cw = RIG.local(self.bone, (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2)
            sx, sy, sz = (hi[i] - lo[i] for i in range(3))
            su, sv = (sy, sx) if upright else (sx, sy)
            s.update({"kind": "box", "size": [r6(su), r6(sv), r6(sz)], "transform": {"translation": [r6(cu), r6(cv), r6(cw)]}})
        elif self.kind == "gab" and self.flags.get("sheet"):
            pr = g["profile"]
            phi = math.atan(SLOPE) * (1 if pr[0][0] > pr[1][0] else -1)
            cz, cy = sum(q[0] for q in pr) / 4, sum(q[1] for q in pr) / 4
            s.update({"kind": "box", "size": [r6(g["x"][1] - g["x"][0]), r6((pr[2][1] - pr[1][1]) * math.cos(phi)), r6(math.dist(pr[0], pr[1]))], "transform": {"rotation": [r6(math.sin(phi / 2)), 0, 0, r6(math.cos(phi / 2))], "translation": [r6((g["x"][0] + g["x"][1]) / 2 - b["x"]), r6(cy - b["y"]), r6(cz - b["z"])]}})
        elif self.kind == "gab":
            if upright:
                s.update({"kind": "extrude", "profile": [[r6(z - b["z"]), r6(y - b["y"])] for z, y in g["profile"]], "plane": "zx", "from": r6(-(g["x"][1] - b["x"])), "to": r6(-(g["x"][0] - b["x"]))})
            else:
                s.update({"kind": "extrude", "profile": [[r6(y - b["y"]), r6(z - b["z"])] for z, y in g["profile"]], "plane": "yz", "from": r6(g["x"][0] - b["x"]), "to": r6(g["x"][1] - b["x"])})
                if g.get("holes"):
                    s["holes"] = [[[r6(y - b["y"]), r6(z - b["z"])] for z, y in h] for h in g["holes"]]
        else:
            cu, cv, cw = RIG.local(self.bone, *g["c"])
            s.update({"kind": "ellipsoid", "radii": [r6(x) for x in g["r"]], "transform": {"translation": [r6(cu), r6(cv), r6(cw)]}})
        for key in ("slender", "sheet", "texture", "envelope"):
            if self.flags.get(key):
                s[key] = True
        return s

    def geometry(self, view):
        """✏️ The shape geometry in a view: bone-local in the side elevation, world (z, y) in the front elevation, world (x, z) in the plan."""
        g = self.geo
        lo, hi = self.bounds()
        if self.kind == "ell":
            (cx, cy, cz), (rx, ry, rz) = g["c"], g["r"]
            if view == "elevation":
                cu, cv, _ = RIG.local(self.bone, cx, cy)
                return {"kind": "ellipse", "cx": r6(cu), "cy": r6(cv), "rx": r6(rx), "ry": r6(ry)}
            if view == "front":
                return {"kind": "ellipse", "cx": r6(cz), "cy": r6(cy), "rx": r6(rz), "ry": r6(ry)}
            return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cz), "rx": r6(rx), "ry": r6(rz)}
        if view == "elevation":
            return poly(self.side_profile())
        if view == "front":
            return poly(g["profile"]) if self.kind == "gab" else poly(rect(lo[2], hi[2], lo[1], hi[1]))
        return poly(rect(lo[0], hi[0], lo[2], hi[2]))

    def depth(self, view):
        """📏️ Painting key: the nearer to the viewer, the later it is painted (side from the right, front from ahead, plan from above)."""
        lo, hi = self.bounds()
        return -lo[2] if view == "elevation" else hi[0] if view == "front" else hi[1]


class Wires(Part):
    """🕸️ A row of equal straight wires of the guard mesh between two world points, repeated by a world step."""

    def __init__(self, pid, a, b, step=(0, 0, 0), count=1):
        super().__init__(pid, "guard", "wires", {"a": a, "b": b, "step": step, "count": count}, G, "shoes", T_GALV, views=(), role="texture")

    def bounds(self):
        """📦️ World bounding box of the whole row."""
        g, r = self.geo, WIRE / 2
        ends = [tuple(p[i] + g["step"][i] * k for i in range(3)) for p in (g["a"], g["b"]) for k in (0, g["count"] - 1)]
        return tuple(min(p[i] for p in ends) - r for i in range(3)), tuple(max(p[i] for p in ends) + r for i in range(3))

    def volume(self):
        """🧮️ Volume of all wires in cubic metres."""
        return math.pi * WIRE ** 2 / 4 * math.dist(self.geo["a"], self.geo["b"]) * self.geo["count"]

    def area(self):
        """📐️ Outer area of all wires in square metres."""
        return math.pi * WIRE * math.dist(self.geo["a"], self.geo["b"]) * self.geo["count"]

    def solid(self):
        """🧊️ The slender rod in the frame of the guard with its repeat."""
        g = self.geo
        p0, p1 = (RIG.local(self.bone, *g[k]) for k in ("a", "b"))
        s = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone, "kind": "capsule", "p0": [r6(v) for v in p0], "p1": [r6(v) for v in p1], "r0": WIRE / 2, "r1": WIRE / 2, "slender": True}
        if g["count"] > 1:
            far = RIG.local(self.bone, *(g["a"][i] + g["step"][i] for i in range(3)))
            s["repeat"] = {"count": g["count"], "translation": [r6(far[i] - p0[i]) for i in range(3)]}
        return s


def box(pid, bone, x, y, z, material, region, tone, **kw):
    """📦️ A box part between world coordinates."""
    return Part(pid, bone, "box", {"x": (r6(x[0]), r6(x[1])), "y": (r6(y[0]), r6(y[1])), "z": (r6(z[0]), r6(z[1]))}, material, region, tone, **kw)


def gab(pid, bone, profile, x, material, region, tone, holes=None, **kw):
    """🏠️ A prism with its world (z, y) profile swept between two world x."""
    geo = {"profile": [(r6(a), r6(b)) for a, b in profile], "x": (r6(x[0]), r6(x[1]))}
    if holes:
        geo["holes"] = [[(r6(a), r6(b)) for a, b in h] for h in holes]
    return Part(pid, bone, "gab", geo, material, region, tone, **kw)


def ell(pid, bone, c, r, material, region, tone, **kw):
    """🥚️ An ellipsoid part at a world centre."""
    return Part(pid, bone, "ell", {"c": tuple(r6(v) for v in c), "r": tuple(r6(v) for v in r)}, material, region, tone, **kw)


W, N, H, B, RD, PC, F, G, C = "larch-weathered", "larch-new", "hardwood-drilled", "clay-brick", "reed", "pine-cone", "bitumen-felt", "galv-rusted", "concrete-weathered"
T_POST, T_BOARD, T_BACK, T_NEW, T_FELT, T_BARE, T_GUARD, T_BRICK, T_LOG, T_BLOCK, T_REED, T_CONE, T_GALV, T_PAD = 0.56, 0.64, 0.3, 0.88, 0.24, 0.46, 0.5, 0.42, 0.6, 0.7, 0.8, 0.36, 0.5, 0.82
BRICK_Z, BRICK_H = (0.094, 0.334), 0.113
LOG_A, LOG_B = (-0.238, 0.626, 0.10), (-0.041, 0.621, 0.095)
LOG_WOBBLE = (1.0, 0.985, 1.0, 1.012, 0.99, 1.0, 1.0, 0.98, 1.01, 1.0, 0.992, 1.0)
TORN_X, TORN_Z = 0.09, -0.22


def brick_holes(y0):
    """🧱️ The eight vertical perforations of one brick laid on its side: four by two openings of 35 x 28 mm between 20 and 19 mm webs."""
    return [rect(BRICK_Z[0] + 0.02 + 0.055 * i, BRICK_Z[0] + 0.055 + 0.055 * i, y0 + 0.019 + 0.047 * j, y0 + 0.047 + 0.047 * j) for j in range(2) for i in range(4)]


def post_profile(side, y0, ridge=1.565, z_in=0.36):
    """🪵️ The front outline of a post: square foot, top cut to the pitch of the roof plane above."""
    return [(side * z_in, y0), (side * 0.45, y0), (side * 0.45, under(0.45, ridge)), (side * z_in, under(z_in, ridge))]


def roof_plane(side, bottom_ridge, top_ridge, z_eave=0.53, z_ridge=0.0):
    """🏠️ The front outline of one layer of a roof plane between two ridge heights."""
    return [(side * z_eave, under(z_eave, bottom_ridge)), (side * z_ridge, under(z_ridge, bottom_ridge)), (side * z_ridge, under(z_ridge, top_ridge)), (side * z_eave, under(z_eave, top_ridge))]


def gable_profile(ridge=1.565, z_in=0.36):
    """🔺️ The front outline of a gable board between the posts, from the cabinet top to the underside of the roof."""
    return [(-z_in, 1.25), (z_in, 1.25), (z_in, under(z_in, ridge)), (0, ridge), (-z_in, under(z_in, ridge))]


def mesh_50():
    """🕸️ 1:50: every second wire of the 25 mm mesh, three uprights and two cross wires cut by the hole before the upper left compartment, torn at the welds; five torn ends curl into it, each from the wire it belongs to and at least 27 mm clear of every other wire, so that the drawn mesh prints from 1:20 to 1:75."""
    x, bent = MESH_X, MESH_X + 0.003
    rows = [
        Wires("mesh-upright-edge", (x, 0.545, -0.30), (x, 1.205, -0.30)),
        Wires("mesh-uprights", (x, 0.545, -0.10), (x, 1.205, -0.10), (0, 0, 0.05), 9),
        Wires("mesh-uprights-cut-low", (x, 0.545, -0.25), (x, 1.055, -0.25), (0, 0, 0.05), 3),
        Wires("mesh-uprights-cut-top", (x, 1.18, -0.25), (x, 1.205, -0.25), (0, 0, 0.05), 3),
        Wires("mesh-cross", (x, 0.555, -0.31), (x, 0.555, 0.31), (0, 0.05, 0), 11),
        Wires("mesh-cross-cut", (x, 1.105, -0.10), (x, 1.105, 0.31), (0, 0.05, 0), 2),
    ]
    for n, curl in enumerate((((1.055, -0.25), (1.085, -0.262), (1.105, -0.25)), ((1.18, -0.15), (1.16, -0.165), (1.142, -0.152)), ((1.155, -0.30), (1.15, -0.271), (1.13, -0.264)), ((1.105, -0.10), (1.118, -0.13), (1.108, -0.15)), ((1.055, -0.20), (1.08, -0.19))), 1):
        for k, (p, q) in enumerate(zip(curl, curl[1:])):
            rows.append(Wires(f"mesh-curl-{n}-{'ab'[k]}", (x if k == 0 else bent, *p), (bent, *q)))
    return rows


def mesh_100():
    """🕸️ 1:100: every fourth wire of the mesh, one upright and one cross wire cut by the hole."""
    x = MESH_X
    return [
        Wires("mesh-upright-edge", (x, 0.545, -0.30), (x, 1.205, -0.30)),
        Wires("mesh-uprights", (x, 0.545, -0.10), (x, 1.205, -0.10), (0, 0, 0.10), 5),
        Wires("mesh-upright-cut-low", (x, 0.545, -0.20), (x, 1.055, -0.20)),
        Wires("mesh-cross", (x, 0.655, -0.31), (x, 0.655, 0.31), (0, 0.10, 0), 5),
        Wires("mesh-cross-cut", (x, 1.155, -0.10), (x, 1.155, 0.31)),
    ]


def mesh_200():
    """🕸️ 1:200: four uprights and three cross wires stand for the mesh; the hole is below what the drawing can hold."""
    x = MESH_X
    return [Wires("mesh-uprights", (x, 0.545, -0.18), (x, 1.205, -0.18), (0, 0, 0.12), 4), Wires("mesh-cross", (x, 0.71, -0.30), (x, 0.71, 0.30), (0, 0.165, 0), 3)]


def parts_50():
    """🔍️ 1:50, smallest feature 7.5 mm: pads, post shoes of base and two straps, posts cut to the roof pitch, every cabinet board, both gable boards, roof boards with felt (one strip torn off) and ridge strip, the four battens of the guard, the reed cassette of 12 mm boards with its half bundle and three loose stems, three perforated bricks (one chipped), two log rounds, the drilled block and three cones."""
    out = []
    for name, side in (("l", 1), ("r", -1)):
        zc = side * PZ
        out.append(box(f"pad-{name}", f"footing-{name}", (-0.15, 0.15), (0, 0.02), (zc - 0.15, zc + 0.15), C, "footings", T_PAD, struct="member"))
        out.append(box(f"shoe-{name}-base", f"post-{name}", (-0.053, 0.053), (0.02, 0.04), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, struct="joint", views=SIDE))
        out.append(box(f"shoe-{name}-front", f"post-{name}", (0.045, 0.053), (0.04, 0.20), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, struct="joint", views=SIDE))
        out.append(box(f"shoe-{name}-rear", f"post-{name}", (-0.053, -0.045), (0.04, 0.20), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, struct="joint", views=("elevation",)))
        out.append(gab(f"post-{name}", f"post-{name}", post_profile(side, 0.04), (-0.045, 0.045), W, "timber-frame", T_POST, struct="member", views=SIDE))
    out.append(box("bottom", "cabinet", (-0.10, 0.10), (0.50, 0.528), (-0.36, 0.36), N, "timber-new", T_NEW, struct="member", views=SIDE))
    out.append(box("top", "cabinet", (-0.085, 0.10), (1.222, 1.25), (-0.34, 0.34), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-l", "cabinet", (-0.10, 0.10), (0.528, 1.25), (0.34, 0.36), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-r", "cabinet", (-0.10, 0.10), (0.528, 1.25), (-0.36, -0.34), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("back", "cabinet", (-0.10, -0.085), (0.528, 1.25), (-0.34, 0.34), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(box("divider", "cabinet", (-0.085, 0.10), (0.528, 1.222), (0.064, 0.088), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-a", "cabinet", (-0.085, 0.10), (0.867, 0.891), (0.088, 0.34), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-b", "cabinet", (-0.085, 0.10), (0.76, 0.784), (-0.34, 0.064), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-c", "cabinet", (-0.085, 0.10), (1.01, 1.034), (-0.34, 0.064), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(gab("gable-rear", "cabinet", gable_profile(), (-0.10, -0.085), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(gab("gable-front", "cabinet", gable_profile(), (0.08, 0.10), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    for name, side in (("l", 1), ("r", -1)):
        out.append(gab(f"roof-board-{name}", "roof", roof_plane(side, 1.565, 1.587), (-0.13, 0.18), W, "timber-frame", T_BARE, struct="member", hatch=("bare-board", ("plan",))))
    out.append(gab("felt-l", "roof", roof_plane(1, 1.587, 1.592), (-0.13, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    out.append(gab("felt-r-rear", "roof", roof_plane(-1, 1.587, 1.592), (-0.13, TORN_X), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    out.append(gab("felt-r-front", "roof", roof_plane(-1, 1.587, 1.592, z_eave=-TORN_Z), (TORN_X, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    cap = [(-0.07, under(0.07, 1.592)), (0, 1.592), (0.07, under(0.07, 1.592)), (0.07, under(0.07, 1.60)), (0, 1.60), (-0.07, under(0.07, 1.60))]
    out.append(gab("ridge-strip", "roof", cap, (-0.13, 0.18), F, "roof-felt", T_FELT - 0.08))
    out.append(box("guard-top", "guard", (0.10, 0.12), (1.205, 1.235), (-0.34, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-bottom", "guard", (0.10, 0.12), (0.515, 0.545), (-0.34, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-l", "guard", (0.10, 0.12), (0.545, 1.205), (0.31, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-r", "guard", (0.10, 0.12), (0.545, 1.205), (-0.34, -0.31), W, "timber-frame", T_GUARD, struct="member"))
    out += mesh_50()
    out.append(box("case-bottom", "reed-box", (-0.08, 0.08), (0.891, 0.903), (0.094, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-top", "reed-box", (-0.08, 0.08), (1.199, 1.211), (0.094, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-l", "reed-box", (-0.08, 0.08), (0.903, 1.199), (0.322, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-r", "reed-box", (-0.08, 0.08), (0.903, 1.199), (0.094, 0.106), W, "timber-frame", T_BOARD))
    out.append(box("case-back", "reed-box", (-0.08, -0.068), (0.903, 1.199), (0.106, 0.322), W, "timber-frame", T_BACK, views=FRONT))
    out.append(box("reed-bundle", "reed-box", (-0.068, 0.075), (0.903, 1.065), (0.106, 0.322), RD, "nest-stems", T_REED))
    for n, (zc, x0, x1) in enumerate(((0.148, -0.066, 0.079), (0.207, -0.05, 0.07), (0.281, -0.068, 0.062)), 1):
        out.append(gab(f"loose-stem-{n}", "reed-box", circle(zc, 1.065 + 0.006 * math.cos(math.pi / 8), 0.006, 8, math.pi / 8), (x0, x1), RD, "nest-stems", T_REED + 0.08, views=SIDE))
    for k in range(3):
        y0 = 0.528 + BRICK_H * k
        outline = rect(BRICK_Z[0], BRICK_Z[1], y0, y0 + BRICK_H)
        if k == 2:
            outline = [(BRICK_Z[0], y0), (BRICK_Z[1], y0), (BRICK_Z[1], y0 + BRICK_H - 0.025), (BRICK_Z[1] - 0.03, y0 + BRICK_H), (BRICK_Z[0], y0 + BRICK_H)]
        out.append(gab(f"brick-{k + 1}", "fill-bricks", outline, (-0.035, 0.08), B, "bricks", T_BRICK + 0.04 * (k % 2), holes=brick_holes(y0), views=FRONT))
    out.append(gab("log-a", "fill-logs", circle(LOG_A[0], LOG_A[1], LOG_A[2], 24, -math.pi / 2, LOG_WOBBLE), (-0.07, 0.08), H, "nest-wood", T_LOG, views=FRONT))
    out.append(gab("log-b", "fill-logs", circle(LOG_B[0], LOG_B[1], LOG_B[2], 24, -math.pi / 2, LOG_WOBBLE[3:] + LOG_WOBBLE[:3]), (-0.07, 0.076), H, "nest-wood", T_LOG - 0.06, views=FRONT))
    out.append(box("block", "fill-block", (-0.07, 0.08), (0.784, 1.004), (-0.335, 0.059), H, "nest-wood", T_BLOCK, views=FRONT))
    out.append(ell("cone-1", "fill-cones", (0.03, 1.055, -0.25), (0.03, 0.022, 0.022), PC, "cones", T_CONE, views=FRONT))
    out.append(ell("cone-2", "fill-cones", (0.045, 1.055, -0.12), (0.022, 0.022, 0.032), PC, "cones", T_CONE + 0.06, views=FRONT))
    out.append(ell("cone-3", "fill-cones", (-0.01, 1.055, -0.02), (0.028, 0.022, 0.022), PC, "cones", T_CONE, views=FRONT))
    return out


def parts_100():
    """🔎️ 1:100, smallest feature 15 mm: shoe straps drawn 15 mm thick, bricks without perforations, the cassette of 15 mm boards without loose stems, sixteen-sided logs, two cones, no ridge strip."""
    out = []
    for name, side in (("l", 1), ("r", -1)):
        zc = side * PZ
        out.append(box(f"pad-{name}", f"footing-{name}", (-0.15, 0.15), (0, 0.02), (zc - 0.15, zc + 0.15), C, "footings", T_PAD, struct="member"))
        out.append(box(f"shoe-{name}-base", f"post-{name}", (-0.06, 0.06), (0.02, 0.04), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, struct="joint", views=SIDE))
        out.append(box(f"shoe-{name}-front", f"post-{name}", (0.045, 0.06), (0.04, 0.20), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, struct="joint", views=SIDE))
        out.append(box(f"shoe-{name}-rear", f"post-{name}", (-0.06, -0.045), (0.04, 0.20), (zc - 0.03, zc + 0.03), G, "shoes", T_GALV, views=("elevation",)))
        out.append(gab(f"post-{name}", f"post-{name}", post_profile(side, 0.04), (-0.045, 0.045), W, "timber-frame", T_POST, struct="member", views=SIDE))
    out.append(box("bottom", "cabinet", (-0.10, 0.10), (0.50, 0.53), (-0.36, 0.36), N, "timber-new", T_NEW, struct="member", views=SIDE))
    out.append(box("top", "cabinet", (-0.085, 0.10), (1.22, 1.25), (-0.34, 0.34), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-l", "cabinet", (-0.10, 0.10), (0.53, 1.25), (0.34, 0.36), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-r", "cabinet", (-0.10, 0.10), (0.53, 1.25), (-0.36, -0.34), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("back", "cabinet", (-0.10, -0.085), (0.53, 1.25), (-0.34, 0.34), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(box("divider", "cabinet", (-0.085, 0.10), (0.53, 1.22), (0.064, 0.088), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-a", "cabinet", (-0.085, 0.10), (0.867, 0.891), (0.088, 0.34), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-b", "cabinet", (-0.085, 0.10), (0.76, 0.784), (-0.34, 0.064), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-c", "cabinet", (-0.085, 0.10), (1.01, 1.034), (-0.34, 0.064), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(gab("gable-rear", "cabinet", gable_profile(), (-0.10, -0.085), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(gab("gable-front", "cabinet", gable_profile(), (0.08, 0.10), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    for name, side in (("l", 1), ("r", -1)):
        out.append(gab(f"roof-board-{name}", "roof", roof_plane(side, 1.565, 1.595), (-0.13, 0.18), W, "timber-frame", T_BARE, struct="member"))
    out.append(gab("felt-l", "roof", roof_plane(1, 1.595, 1.60), (-0.13, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    out.append(gab("felt-r-rear", "roof", roof_plane(-1, 1.595, 1.60), (-0.13, TORN_X), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    out.append(gab("felt-r-front", "roof", roof_plane(-1, 1.595, 1.60, z_eave=-TORN_Z), (TORN_X, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}, hatch=("felt-grit", ("plan",))))
    out.append(box("guard-top", "guard", (0.10, 0.12), (1.205, 1.235), (-0.34, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-bottom", "guard", (0.10, 0.12), (0.515, 0.545), (-0.34, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-l", "guard", (0.10, 0.12), (0.545, 1.205), (0.31, 0.34), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-r", "guard", (0.10, 0.12), (0.545, 1.205), (-0.34, -0.31), W, "timber-frame", T_GUARD, struct="member"))
    out += mesh_100()
    out.append(box("case-bottom", "reed-box", (-0.08, 0.08), (0.891, 0.906), (0.094, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-top", "reed-box", (-0.08, 0.08), (1.196, 1.211), (0.094, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-l", "reed-box", (-0.08, 0.08), (0.906, 1.196), (0.319, 0.334), W, "timber-frame", T_BOARD))
    out.append(box("case-r", "reed-box", (-0.08, 0.08), (0.906, 1.196), (0.094, 0.109), W, "timber-frame", T_BOARD))
    out.append(box("case-back", "reed-box", (-0.08, -0.065), (0.906, 1.196), (0.109, 0.319), W, "timber-frame", T_BACK, views=FRONT))
    out.append(box("reed-bundle", "reed-box", (-0.065, 0.075), (0.906, 1.07), (0.109, 0.319), RD, "nest-stems", T_REED))
    for k in range(3):
        y0 = 0.53 + 0.112 * k
        slots = [rect(0.12 + 0.105 * i, 0.20 + 0.105 * i, y0 + 0.036, y0 + 0.076) for i in range(2)]
        out.append(gab(f"brick-{k + 1}", "fill-bricks", rect(BRICK_Z[0], BRICK_Z[1], y0, y0 + 0.112), (-0.035, 0.08), B, "bricks", T_BRICK + 0.04 * (k % 2), holes=slots, views=FRONT))
    out.append(gab("log-a", "fill-logs", circle(-0.238, 0.628, 0.10, 16, -math.pi / 2), (-0.07, 0.08), H, "nest-wood", T_LOG, views=FRONT))
    out.append(gab("log-b", "fill-logs", circle(-0.041, 0.623, 0.095, 16, -math.pi / 2), (-0.07, 0.076), H, "nest-wood", T_LOG - 0.06, views=FRONT))
    out.append(box("block", "fill-block", (-0.07, 0.08), (0.784, 1.004), (-0.335, 0.059), H, "nest-wood", T_BLOCK, views=FRONT))
    out.append(ell("cone-1", "fill-cones", (0.03, 1.058, -0.24), (0.032, 0.025, 0.025), PC, "cones", T_CONE, views=FRONT))
    out.append(ell("cone-2", "fill-cones", (0.03, 1.058, -0.07), (0.025, 0.025, 0.035), PC, "cones", T_CONE + 0.06, views=FRONT))
    return out


def parts_200():
    """🗺️ 1:200, smallest feature 30 mm: pads 30 mm high, each shoe one foot block, all boards 30 mm, the bricks one stack, the cassette a bundle block under two cheeks and a lid, twelve-sided logs, one lump of cones."""
    out = []
    for name, side in (("l", 1), ("r", -1)):
        zc = side * PZ
        out.append(box(f"pad-{name}", f"footing-{name}", (-0.15, 0.15), (0, 0.03), (zc - 0.15, zc + 0.15), C, "footings", T_PAD, struct="member"))
        out.append(box(f"shoe-{name}", f"post-{name}", (-0.06, 0.06), (0.03, 0.20), (zc - 0.045, zc + 0.045), G, "shoes", T_GALV, struct="joint", views=SIDE))
        out.append(gab(f"post-{name}", f"post-{name}", post_profile(side, 0.20), (-0.045, 0.045), W, "timber-frame", T_POST, struct="member", views=SIDE))
    out.append(box("bottom", "cabinet", (-0.10, 0.10), (0.50, 0.53), (-0.36, 0.36), N, "timber-new", T_NEW, struct="member", views=SIDE))
    out.append(box("top", "cabinet", (-0.07, 0.10), (1.22, 1.25), (-0.33, 0.33), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-l", "cabinet", (-0.10, 0.10), (0.53, 1.25), (0.33, 0.36), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("side-r", "cabinet", (-0.10, 0.10), (0.53, 1.25), (-0.36, -0.33), W, "timber-frame", T_BOARD, struct="member", views=SIDE))
    out.append(box("back", "cabinet", (-0.10, -0.07), (0.53, 1.25), (-0.33, 0.33), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(box("divider", "cabinet", (-0.07, 0.10), (0.53, 1.22), (0.06, 0.09), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-a", "cabinet", (-0.07, 0.10), (0.865, 0.895), (0.09, 0.33), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-b", "cabinet", (-0.07, 0.10), (0.755, 0.785), (-0.33, 0.06), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(box("shelf-c", "cabinet", (-0.07, 0.10), (1.005, 1.035), (-0.33, 0.06), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    out.append(gab("gable-rear", "cabinet", gable_profile(), (-0.10, -0.07), W, "timber-frame", T_BACK, struct="member", views=FRONT))
    out.append(gab("gable-front", "cabinet", gable_profile(), (0.07, 0.10), W, "timber-frame", T_BOARD, struct="member", views=FRONT))
    for name, side in (("l", 1), ("r", -1)):
        out.append(gab(f"roof-board-{name}", "roof", roof_plane(side, 1.565, 1.595), (-0.13, 0.18), W, "timber-frame", T_BARE, struct="member"))
    out.append(gab("felt-l", "roof", roof_plane(1, 1.595, 1.60), (-0.13, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}))
    out.append(gab("felt-r-rear", "roof", roof_plane(-1, 1.595, 1.60), (-0.13, TORN_X), F, "roof-felt", T_FELT, flags={"sheet": True}))
    out.append(gab("felt-r-front", "roof", roof_plane(-1, 1.595, 1.60, z_eave=-TORN_Z), (TORN_X, 0.18), F, "roof-felt", T_FELT, flags={"sheet": True}))
    out.append(box("guard-top", "guard", (0.10, 0.13), (1.205, 1.235), (-0.33, 0.33), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-bottom", "guard", (0.10, 0.13), (0.515, 0.545), (-0.33, 0.33), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-l", "guard", (0.10, 0.13), (0.545, 1.205), (0.30, 0.33), W, "timber-frame", T_GUARD, struct="member"))
    out.append(box("guard-stile-r", "guard", (0.10, 0.13), (0.545, 1.205), (-0.33, -0.30), W, "timber-frame", T_GUARD, struct="member"))
    out += mesh_200()
    out.append(box("reed-bundle", "reed-box", (-0.08, 0.075), (0.895, 1.07), (0.10, 0.32), RD, "nest-stems", T_REED))
    out.append(box("case-l", "reed-box", (-0.08, 0.08), (1.07, 1.18), (0.29, 0.32), W, "timber-frame", T_BOARD))
    out.append(box("case-r", "reed-box", (-0.08, 0.08), (1.07, 1.18), (0.10, 0.13), W, "timber-frame", T_BOARD))
    out.append(box("case-top", "reed-box", (-0.08, 0.08), (1.18, 1.21), (0.10, 0.32), W, "timber-frame", T_BOARD))
    out.append(box("brick-stack", "fill-bricks", (-0.035, 0.08), (0.53, 0.865), (0.10, 0.32), B, "bricks", T_BRICK, views=FRONT))
    out.append(gab("log-a", "fill-logs", circle(-0.225, 0.63, 0.10, 12, -math.pi / 2), (-0.07, 0.08), H, "nest-wood", T_LOG, views=FRONT))
    out.append(gab("log-b", "fill-logs", circle(-0.04, 0.625, 0.095, 12, -math.pi / 2), (-0.07, 0.08), H, "nest-wood", T_LOG - 0.06, views=FRONT))
    out.append(box("block", "fill-block", (-0.07, 0.08), (0.785, 1.005), (-0.32, 0.05), H, "nest-wood", T_BLOCK, views=FRONT))
    out.append(ell("cone-rest", "fill-cones", (0.02, 1.063, -0.15), (0.04, 0.03, 0.07), PC, "cones", T_CONE, views=FRONT))
    return out


def parts_500():
    """🛰️ 1:500, smallest feature 75 mm, drawn from 100 mm up so that it prints to 1:1000: pads 100 mm high, each shoe a foot block, each post a stub below a cheek that takes in the cabinet side, bottom, top and back 100 mm, the attic one closed gable block, each roof plane one felt-covered slab of 100 mm, one block for bricks, reed and drilled wood each, the emptied compartment one dark field; the guard of 20 mm battens has no body. The parts are painted thin last."""
    out = []
    out.append(box("back", "cabinet", (-0.10, 0.0), (0.60, 1.15), (-0.34, 0.34), W, "timber-frame", T_BACK, struct="member", views=SIDE, prio=0.0))
    out.append(gab("gable-block", "cabinet", gable_profile(1.495, 0.34), (-0.10, 0.10), W, "timber-frame", T_BOARD, struct="member", views=SIDE, prio=0.02))
    out.append(box("brick-stack", "fill-bricks", (0.0, 0.10), (0.60, 0.875), (0.075, 0.34), B, "bricks", T_BRICK, views=FRONT, prio=0.04))
    out.append(box("reed-block", "reed-box", (0.0, 0.10), (0.875, 1.15), (0.075, 0.34), RD, "nest-stems", T_REED, prio=0.06))
    out.append(box("wood-block", "fill-logs", (0.0, 0.10), (0.60, 1.0), (-0.34, 0.075), H, "nest-wood", T_LOG, views=FRONT, prio=0.08))
    out.append(box("cone-field", "fill-cones", (0.0, 0.10), (1.0, 1.15), (-0.34, 0.075), PC, "cones", T_CONE - 0.1, views=FRONT, prio=0.10))
    out.append(box("bottom", "cabinet", (-0.10, 0.10), (0.50, 0.60), (-0.34, 0.34), N, "timber-new", T_NEW, struct="member", views=SIDE, prio=0.12))
    out.append(box("top", "cabinet", (-0.10, 0.10), (1.15, 1.25), (-0.34, 0.34), W, "timber-frame", T_BOARD, struct="member", views=SIDE, prio=0.14))
    for n, (name, side) in enumerate((("l", 1), ("r", -1))):
        zc, pr = side * PZ, 0.2 + 0.1 * n
        out.append(box(f"pad-{name}", f"footing-{name}", (-0.15, 0.15), (0, 0.10), (zc - 0.15, zc + 0.15), C, "footings", T_PAD, struct="member", prio=pr))
        out.append(box(f"post-{name}", f"post-{name}", (-0.05, 0.05), (0.22, 0.50), (min(side * 0.34, side * 0.45), max(side * 0.34, side * 0.45)), W, "timber-frame", T_POST, struct="member", views=SIDE, prio=pr + 0.02))
        out.append(gab(f"cheek-{name}", f"post-{name}", post_profile(side, 0.50, 1.495, 0.34), (-0.10, 0.10), W, "timber-frame", T_POST, struct="member", views=SIDE, prio=pr + 0.04))
        out.append(box(f"shoe-{name}", f"post-{name}", (-0.07, 0.07), (0.10, 0.22), (zc - 0.065, zc + 0.065), G, "shoes", T_GALV, struct="joint", views=SIDE, prio=pr + 0.06))
    for n, (name, side) in enumerate((("l", 1), ("r", -1))):
        out.append(gab(f"roof-{name}", "roof", roof_plane(side, 1.495, 1.60), (-0.13, 0.18), F, "roof-felt", T_FELT, struct="member", prio=0.5 + 0.1 * n))
    return out


PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}
TZ = 9.0
JIT = (0.0, 0.004, -0.003, 0.002, -0.004, 0.003, -0.001, 0.004, -0.002, 0.001, 0.003, -0.004)
FACE = 5.101


def el(bone, x, y):
    """📍️ A world point of the side elevation in the frame of a bone."""
    return RIG.local(bone, x, y)[:2]


def ribbon(p, q, half):
    """➰️ The four corners of a straight strip of half width `half` from p to q."""
    n = math.dist(p, q)
    a, b = (p[1] - q[1]) / n * half, (q[0] - p[0]) / n * half
    return [(p[0] + a, p[1] + b), (q[0] + a, q[1] + b), (q[0] - a, q[1] - b), (p[0] - a, p[1] - b)]


def outlines(cells):
    """🔲️ Several closed outlines as one path."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in cell) + " Z" for cell in cells)}


def guard_fittings(view):
    """🪝️ Hinges, hook and screws on the front face of the guard as shallow solids, seen from ahead while it hangs and from above once it is swung up."""
    u = lambda y: GUARD_Y - y
    hook = [(u(0.518), 0.0), (u(0.535), 0.0), (u(0.543), 0.012), (u(0.535), 0.02)]
    z = TZ + 2 if view == "front" else 5 + GUARD_Y + 0.001
    on_face = {"solid": {"kind": "extruded", "sweep": "v", "z0": 0, "z1": 0.003}}
    return [
        shape("hinges", "guard", "detail", z, True, 0.2, outlines([rect(u(1.235), u(1.208), -0.25, -0.20), rect(u(1.235), u(1.208), 0.20, 0.25)]), "timber-frame", **on_face),
        shape("hook", "guard", "detail", z, True, 0.2, outlines([ribbon(p, q, 0.0015) for p, q in zip(hook, hook[1:])]), "timber-frame", **on_face),
        shape("guard-screws", "guard", "detail", z, True, 0.2, dots([(u(y), w) for y in (0.53, 1.22) for w in (-0.325, 0.325)], 0.004), "timber-frame", **on_face),
    ]


def mesh_shapes(rows, view, tone):
    """🕸️ The guard mesh in the front elevation or the plan: every row of wires is drawn as the very rods of the volume (a `body` shape), so that it swings with the flap and is the outline the body is held against wherever the opened flap stands free; its own pen of 0.2 mm on paper keeps the 1 mm wires printable."""
    return [shape(row.id, "guard", "detail", TZ + 1 if view == "front" else 5 + GUARD_Y - 0.001, True, tone, {"kind": "body", "of": [row.id]}, "shoes", G, penMm=0.2) for row in rows]


def drill(centre, r, rows):
    """🕳️ Drill-hole centres on the face of a log round: (ring radius share, count, start angle) per ring, slightly off the true circle."""
    out = []
    for share, count, start in rows:
        for i in range(count):
            a = start + 2 * math.pi * i / count
            rr = r * share + JIT[(i + count) % len(JIT)]
            out.append((centre[0] + rr * math.cos(a), centre[1] + rr * math.sin(a)))
    return out


def traces_50():
    """🩹️ 1:50 line work below the 3D feature, each view on its own: the mesh with its torn hole and curled wire ends, hinges and hook, perforations, drill holes open and sealed with loam, growth rings and drying cracks, stem ends, cobweb and straw in the emptied compartment, lacewing slots, water stains under the torn felt, checks, screws, rust and algae; felt laps, nails, moss and leaves on the roof."""
    e, f, p = [], [], []
    f += mesh_shapes(mesh_50(), "front", 0.4)
    p += mesh_shapes(mesh_50(), "plan", 0.4)
    f += guard_fittings("front")
    p += guard_fittings("plan")
    holes = [(h[0][0], h[1][0], h[0][1], h[2][1]) for k in range(3) for h in brick_holes(0.528 + BRICK_H * k)]
    f.append(shape("brick-holes", "fill-bricks", "detail", FACE, True, 0.12, quads(holes), "bricks"))
    f.append(shape("brick-crack", "fill-bricks", "texture", FACE, False, 0.2, strokes([[(0.205, 0.641), (0.212, 0.668), (0.203, 0.70), (0.21, 0.754)], [(0.304, 0.867), (0.318, 0.855), (0.334, 0.842)]]), "bricks"))
    f.append(shape("brick-webs", "fill-bricks", "detail", FACE + 0.005, True, 0.85, quads([(0.169, 0.204, 0.547, 0.575), (0.224, 0.259, 0.707, 0.735)]), "bricks"))
    open_a = drill(LOG_A[:2], LOG_A[2], ((0.78, 9, 0.2), (0.5, 6, 0.9), (0.2, 3, 0.4)))
    open_b = drill(LOG_B[:2], LOG_B[2], ((0.76, 8, 1.1), (0.45, 5, 0.3), (0.0, 1, 0.0)))
    sealed = [open_a[1], open_a[4], open_a[10], open_a[15], open_b[2], open_b[6], open_b[9], open_b[12]]
    f.append(shape("log-rings", "fill-logs", "texture", FACE, False, 0.4, rings([(LOG_A[0] + 0.006, LOG_A[1] - 0.004, 0.066), (LOG_A[0] + 0.008, LOG_A[1] - 0.006, 0.034), (LOG_B[0] - 0.005, LOG_B[1] + 0.004, 0.06), (LOG_B[0] - 0.007, LOG_B[1] + 0.006, 0.028)]), "nest-wood"))
    f.append(shape("log-cracks", "fill-logs", "texture", FACE, False, 0.15, strokes([[(LOG_A[0] + 0.008, LOG_A[1] - 0.006), (LOG_A[0] + 0.04, LOG_A[1] + 0.03), (LOG_A[0] + 0.062, LOG_A[1] + 0.074)], [(LOG_A[0] + 0.008, LOG_A[1] - 0.006), (LOG_A[0] - 0.05, LOG_A[1] - 0.045)], [(LOG_B[0] - 0.007, LOG_B[1] + 0.006), (LOG_B[0] - 0.04, LOG_B[1] + 0.05), (LOG_B[0] - 0.052, LOG_B[1] + 0.078)]]), "nest-wood"))
    f.append(shape("log-holes", "fill-logs", "detail", FACE + 0.002, True, 0.1, dots([c for c in open_a + open_b if c not in sealed], 0.0045), "nest-wood"))
    f.append(shape("log-holes-sealed", "fill-logs", "detail", FACE + 0.002, True, 0.86, dots(sealed, 0.0045), "nest-wood"))
    grid = [(-0.31 + 0.037 * i + JIT[(i + 3 * j) % 12], 0.81 + 0.034 * j + JIT[(2 * i + j) % 12]) for j in range(6) for i in range(10)]
    plugged = [grid[k] for k in (2, 7, 13, 14, 21, 26, 33, 38, 40, 47, 52, 55)]
    f.append(shape("block-holes", "fill-block", "detail", FACE, True, 0.1, dots([c for i, c in enumerate(grid) if c not in plugged and i % 3], 0.004), "nest-wood"))
    f.append(shape("block-holes-fine", "fill-block", "detail", FACE, True, 0.1, dots([c for i, c in enumerate(grid) if c not in plugged and not i % 3], 0.0025), "nest-wood"))
    f.append(shape("block-holes-sealed", "fill-block", "detail", FACE, True, 0.88, dots(plugged, 0.004), "nest-wood"))
    f.append(shape("block-crack", "fill-block", "texture", FACE, False, 0.15, strokes([[(-0.335, 0.905), (-0.27, 0.912), (-0.20, 0.90), (-0.125, 0.915), (-0.06, 0.908)], [(0.059, 0.84), (0.0, 0.846), (-0.05, 0.838)]]), "nest-wood"))
    stems = [(0.116 + 0.0186 * i + (0.0093 if j % 2 else 0), 0.912 + 0.0165 * j) for j in range(10) for i in range(11 if j % 2 == 0 else 10)]
    capped = [stems[k] for k in (3, 9, 17, 24, 30, 41, 44, 58, 63, 71, 77, 85, 92, 99)]
    f.append(shape("stem-bores", "reed-box", "detail", FACE, True, 0.15, dots([c for c in stems if c not in capped], 0.0048), "nest-stems"))
    f.append(shape("stem-caps", "reed-box", "detail", FACE, True, 0.5, dots(capped, 0.0048), "nest-stems"))
    f.append(shape("stem-fray", "reed-box", "texture", FACE, False, 0.3, strokes([[(0.12, 1.066), (0.13, 1.082)], [(0.175, 1.066), (0.17, 1.09)], [(0.24, 1.066), (0.252, 1.085)], [(0.30, 1.066), (0.296, 1.08)], [(0.11, 1.19), (0.125, 1.165), (0.118, 1.14)]]), "nest-stems"))
    f.append(shape("cobweb", "cabinet", "texture", FACE, False, 0.7, strokes([[(-0.34, 1.16), (-0.27, 1.222)], [(-0.34, 1.12), (-0.22, 1.222)], [(-0.34, 1.19), (-0.30, 1.19), (-0.285, 1.222)], [(-0.34, 1.15), (-0.31, 1.165), (-0.262, 1.2)], [(0.064, 1.17), (0.02, 1.222)]]), "timber-frame"))
    f.append(shape("straw-rest", "fill-cones", "texture", FACE, False, 0.75, strokes([[(-0.32, 1.036), (-0.27, 1.05)], [(-0.21, 1.037), (-0.16, 1.047), (-0.14, 1.04)], [(-0.09, 1.036), (-0.05, 1.052)], [(0.0, 1.038), (0.05, 1.044)]]), "cones"))
    f.append(shape("cone-scales", "fill-cones", "texture", FACE, False, 0.15, strokes([[(-0.262, 1.045), (-0.25, 1.065), (-0.238, 1.045)], [(-0.14, 1.047), (-0.12, 1.066), (-0.10, 1.047)], [(-0.032, 1.045), (-0.02, 1.065), (-0.008, 1.045)]]), "cones"))
    f.append(shape("lacewing-slots", "cabinet", "detail", FACE, True, 0.1, quads([(-0.126, -0.114, 1.29, 1.37), (-0.006, 0.006, 1.31, 1.42), (0.114, 0.126, 1.29, 1.37)]), "timber-frame"))
    f.append(shape("water-stain", "cabinet", "texture", FACE, False, 0.3, strokes([[(-0.33, 1.33), (-0.325, 1.27)], [(-0.30, 1.35), (-0.297, 1.262)], [(-0.27, 1.36), (-0.268, 1.29)], [(-0.245, 1.375), (-0.243, 1.31)]]), "timber-frame"))
    f.append(shape("gable-screws", "cabinet", "detail", FACE, True, 0.2, dots([(-0.33, 1.265), (0.33, 1.265), (-0.18, 1.265), (0.18, 1.265), (0.0, 1.265)], 0.004), "timber-frame"))
    f.append(shape("bottom-screws", "cabinet", "detail", FACE, True, 0.25, dots([(-0.35, 0.514), (0.35, 0.514), (0.076, 0.514)], 0.004), "timber-new"))
    for name, side in (("l", 1), ("r", -1)):
        zc = side * PZ
        f.append(shape(f"post-checks-{name}", f"post-{name}", "texture", FACE, False, 0.3, strokes([[(zc - 0.02, 0.32), (zc - 0.017, 0.58)], [(zc + 0.018, 0.66), (zc + 0.022, 1.0)], [(zc - 0.008, 1.02), (zc - 0.004, 1.24)], [(zc + 0.01, 0.24), (zc + 0.012, 0.44)]]), "timber-frame"))
        f.append(shape(f"post-screws-{name}", f"post-{name}", "detail", FACE, True, 0.2, dots([(zc, 0.56), (zc, 0.86), (zc, 1.18)], 0.005), "timber-frame"))
        f.append(shape(f"shoe-bolts-{name}", f"post-{name}", "detail", FACE, True, 0.15, dots([(zc, 0.08), (zc, 0.16)], 0.007), "shoes"))
        f.append(shape(f"shoe-rust-{name}", f"post-{name}", "texture", FACE, False, 0.25, strokes([[(zc - 0.02, 0.07), (zc - 0.022, 0.042)], [(zc + 0.015, 0.15), (zc + 0.018, 0.10)], [(zc + 0.024, 0.06), (zc + 0.025, 0.042)]]), "shoes"))
        f.append(shape(f"post-algae-{name}", f"post-{name}", "texture", FACE, False, 0.35, strokes([[(zc - 0.04, 0.22), (zc - 0.035, 0.27)], [(zc - 0.028, 0.21), (zc - 0.026, 0.25)], [(zc + 0.036, 0.215), (zc + 0.038, 0.26)]]), "timber-frame"))
    e.append(shape("post-checks-side", "post-r", "texture", TZ, False, 0.3, strokes([[el("post-r", -0.02, 0.30), el("post-r", -0.016, 0.47)], [el("post-r", 0.012, 0.25), el("post-r", 0.016, 0.49)]]), "timber-frame"))
    e.append(shape("post-algae-side", "post-r", "texture", TZ, False, 0.35, strokes([[el("post-r", -0.04, 0.21), el("post-r", -0.038, 0.3)], [el("post-r", -0.03, 0.21), el("post-r", -0.027, 0.27)], [el("post-r", -0.018, 0.21), el("post-r", -0.017, 0.245)]]), "timber-frame"))
    e.append(shape("shoe-bolt-ends", "post-r", "detail", TZ, True, 0.15, quads([(0.073, 0.087, -0.061, -0.053), (0.153, 0.167, -0.061, -0.053), (0.073, 0.087, 0.053, 0.059), (0.153, 0.167, 0.053, 0.059)]), "shoes"))
    e.append(shape("side-screws", "cabinet", "detail", TZ, True, 0.2, dots([el("cabinet", -0.075, 0.60), el("cabinet", 0.075, 0.60), el("cabinet", -0.075, 0.88), el("cabinet", 0.075, 0.88), el("cabinet", -0.075, 1.16), el("cabinet", 0.075, 1.16)], 0.004), "timber-frame"))
    e.append(shape("side-checks", "cabinet", "texture", TZ, False, 0.3, strokes([[el("cabinet", 0.07, 0.66), el("cabinet", 0.073, 0.84)], [el("cabinet", -0.066, 0.93), el("cabinet", -0.07, 1.12)], [el("cabinet", 0.082, 0.95), el("cabinet", 0.08, 1.1)]]), "timber-frame"))
    e.append(shape("side-streaks", "cabinet", "texture", TZ, False, 0.35, strokes([[el("cabinet", 0.09, 1.22), el("cabinet", 0.088, 1.12)], [el("cabinet", -0.09, 1.22), el("cabinet", -0.092, 1.05)], [el("cabinet", -0.08, 1.22), el("cabinet", -0.081, 1.15)]]), "timber-frame"))
    e.append(shape("felt-lap-side", "roof", "texture", TZ, False, 0.55, strokes([[el("roof", -0.13, 1.43), el("roof", TORN_X, 1.43)]]), "roof-felt"))
    e.append(shape("felt-nails-side", "roof", "detail", TZ, True, 0.7, dots([el("roof", -0.11 + 0.045 * i, 1.445) for i in range(5)] + [el("roof", -0.11 + 0.06 * i, 1.29) for i in range(4)], 0.0035), "roof-felt"))
    e.append(shape("torn-edge-side", "roof", "texture", TZ, False, 0.15, strokes([[el("roof", TORN_X, 1.274), el("roof", TORN_X + 0.008, 1.31), el("roof", TORN_X - 0.004, 1.35), el("roof", TORN_X + 0.006, 1.40), el("roof", TORN_X, 1.452)], [el("roof", TORN_X, 1.454), el("roof", 0.12, 1.46), el("roof", 0.15, 1.452), el("roof", 0.18, 1.458)]]), "roof-felt"))
    e.append(shape("bare-board-joints", "roof", "texture", TZ, False, 0.25, strokes([[el("roof", TORN_X + 0.004, 1.33), el("roof", 0.18, 1.33)], [el("roof", TORN_X + 0.004, 1.40), el("roof", 0.18, 1.40)]]), "timber-frame"))
    e.append(shape("bare-nail-holes", "roof", "detail", TZ, True, 0.1, dots([el("roof", 0.11, 1.30), el("roof", 0.15, 1.302), el("roof", 0.12, 1.365), el("roof", 0.16, 1.37), el("roof", 0.13, 1.43)], 0.003), "timber-frame"))
    e.append(shape("moss-eaves-side", "roof", "texture", TZ, False, 0.12, strokes([[el("roof", -0.125, 1.28), el("roof", -0.11, 1.288), el("roof", -0.095, 1.279)], [el("roof", -0.07, 1.279), el("roof", -0.055, 1.286), el("roof", -0.04, 1.28)], [el("roof", -0.12, 1.30), el("roof", -0.10, 1.305)]]), "roof-felt"))
    e.append(shape("hinge-side", "guard", "detail", TZ, True, 0.2, poly([el("guard", 0.12, 1.205), el("guard", 0.126, 1.205), el("guard", 0.126, 1.245), el("guard", 0.12, 1.245)]), "timber-frame"))
    p.append(shape("felt-laps", "roof", "texture", TZ, False, 0.6, strokes([[(-0.13, 0.27), (0.18, 0.27)], [(-0.13, -0.27), (TORN_X, -0.27)]]), "roof-felt"))
    p.append(shape("felt-nails", "roof", "detail", TZ, True, 0.75, dots([(-0.11 + 0.055 * i, 0.285) for i in range(6)] + [(-0.11 + 0.05 * i, -0.285) for i in range(4)] + [(-0.11 + 0.07 * i, 0.052 * (1 if i % 2 else -1)) for i in range(5)], 0.0035), "roof-felt"))
    p.append(shape("torn-edge", "roof", "texture", TZ, False, 0.1, strokes([[(TORN_X, -0.53), (TORN_X + 0.007, -0.46), (TORN_X - 0.005, -0.40), (TORN_X + 0.006, -0.33), (TORN_X - 0.003, -0.27), (TORN_X, TORN_Z)], [(TORN_X, TORN_Z), (0.12, TORN_Z - 0.008), (0.15, TORN_Z + 0.004), (0.18, TORN_Z - 0.005)]]), "roof-felt"))
    p.append(shape("bare-nail-holes", "roof", "detail", TZ, True, 0.1, dots([(0.105, -0.50), (0.165, -0.50), (0.105, -0.39), (0.165, -0.385), (0.107, -0.27), (0.163, -0.262)], 0.003), "timber-frame"))
    p.append(shape("felt-shred", "roof", "detail", TZ, True, T_FELT, poly([(0.135, -0.36), (0.168, -0.352), (0.174, -0.318), (0.15, -0.30), (0.128, -0.325)]), "roof-felt"))
    p.append(shape("moss", "roof", "detail", TZ, True, 0.1, dots([(-0.115, 0.50), (-0.10, 0.47), (-0.118, 0.44), (-0.09, 0.51), (-0.12, -0.49), (-0.105, -0.51), (-0.095, -0.455), (-0.118, -0.42), (-0.06, 0.515), (-0.02, -0.518), (0.06, 0.52), (-0.12, 0.10), (-0.118, -0.07)], 0.007), "roof-felt"))
    p.append(shape("lichen", "roof", "texture", TZ, False, 0.7, rings([(0.02, 0.38, 0.016), (0.10, 0.16, 0.012), (-0.05, -0.16, 0.018), (0.04, -0.40, 0.011), (0.13, 0.43, 0.009)]), "roof-felt"))
    p.append(shape("leaves", "roof", "texture", TZ, False, 0.85, strokes([[(-0.02, 0.21), (0.0, 0.225), (0.022, 0.214), (0.0, 0.2), (-0.02, 0.21)], [(-0.02, 0.21), (0.022, 0.214)], [(0.07, -0.12), (0.085, -0.10), (0.105, -0.108), (0.09, -0.127), (0.07, -0.12)]]), "roof-felt"))
    p.append(shape("pad-edges", "footing-l", "texture", TZ, False, 0.5, strokes([[(-0.15, 0.545), (-0.138, 0.552)], [(0.10, 0.555), (0.15, 0.548)]]), "footings"))
    return {"elevation": e, "front": f, "plan": p}


def traces_100():
    """🩹️ 1:100 line work: every second wire of the mesh with the torn hole, two perforation slots per brick, a handful of drill holes per log and block, one growth ring and crack, stem ends in a coarse stagger, the slots of the gable, the felt lap and the torn edge."""
    e, f, p = [], [], []
    f += mesh_shapes(mesh_100(), "front", 0.4)
    p += mesh_shapes(mesh_100(), "plan", 0.4)
    f.append(shape("brick-holes", "fill-bricks", "detail", FACE, True, 0.12, quads([(0.12 + 0.105 * i, 0.20 + 0.105 * i, 0.566 + 0.112 * k, 0.606 + 0.112 * k) for k in range(3) for i in range(2)]), "bricks"))
    f.append(shape("log-rings", "fill-logs", "texture", FACE, False, 0.4, rings([(-0.232, 0.624, 0.055), (-0.046, 0.627, 0.05)]), "nest-wood"))
    f.append(shape("log-cracks", "fill-logs", "texture", FACE, False, 0.15, strokes([[(-0.23, 0.62), (-0.198, 0.656), (-0.176, 0.70)], [(-0.048, 0.627), (-0.081, 0.671), (-0.093, 0.699)]]), "nest-wood"))
    f.append(shape("log-holes", "fill-logs", "detail", FACE + 0.002, True, 0.1, dots(drill((-0.238, 0.628), 0.10, ((0.7, 5, 0.3), (0.28, 2, 1.2))) + drill((-0.041, 0.623), 0.095, ((0.68, 5, 1.0), (0.2, 1, 0.5))), 0.007), "nest-wood"))
    f.append(shape("block-holes", "fill-block", "detail", FACE, True, 0.1, dots([(-0.29 + 0.062 * i + JIT[i], 0.84 + 0.055 * j + JIT[i + j]) for j in range(3) for i in range(6) if (i + j) % 4], 0.0065), "nest-wood"))
    f.append(shape("block-holes-sealed", "fill-block", "detail", FACE, True, 0.88, dots([(-0.29 + 0.062 * i + JIT[i], 0.84 + 0.055 * j + JIT[i + j]) for j in range(3) for i in range(6) if not (i + j) % 4], 0.0065), "nest-wood"))
    f.append(shape("block-crack", "fill-block", "texture", FACE, False, 0.15, strokes([[(-0.335, 0.925), (-0.20, 0.915), (-0.07, 0.928)]]), "nest-wood"))
    f.append(shape("stem-bores", "reed-box", "detail", FACE, True, 0.15, dots([(0.128 + 0.034 * i + (0.017 if j % 2 else 0), 0.924 + 0.032 * j) for j in range(5) for i in range(6 if j % 2 == 0 else 5)], 0.0075), "nest-stems"))
    f.append(shape("stem-fray", "reed-box", "texture", FACE, False, 0.3, strokes([[(0.15, 1.071), (0.16, 1.10)], [(0.22, 1.071), (0.212, 1.105)], [(0.285, 1.071), (0.29, 1.095)]]), "nest-stems"))
    f.append(shape("cobweb", "cabinet", "texture", FACE, False, 0.7, strokes([[(-0.34, 1.13), (-0.25, 1.22)], [(-0.34, 1.18), (-0.30, 1.22)]]), "timber-frame"))
    f.append(shape("lacewing-slots", "cabinet", "detail", FACE, True, 0.1, quads([(-0.13, -0.11, 1.29, 1.37), (-0.01, 0.01, 1.31, 1.42), (0.11, 0.13, 1.29, 1.37)]), "timber-frame"))
    f.append(shape("water-stain", "cabinet", "texture", FACE, False, 0.3, strokes([[(-0.32, 1.34), (-0.316, 1.265)], [(-0.27, 1.365), (-0.266, 1.28)]]), "timber-frame"))
    for name, side in (("l", 1), ("r", -1)):
        zc = side * PZ
        f.append(shape(f"post-checks-{name}", f"post-{name}", "texture", FACE, False, 0.3, strokes([[(zc - 0.015, 0.34), (zc - 0.012, 0.62)], [(zc + 0.016, 0.74), (zc + 0.02, 1.08)]]), "timber-frame"))
        f.append(shape(f"shoe-bolts-{name}", f"post-{name}", "detail", FACE, True, 0.15, dots([(zc, 0.12)], 0.009), "shoes"))
    e.append(shape("felt-lap-side", "roof", "texture", TZ, False, 0.55, strokes([[el("roof", -0.13, 1.43), el("roof", TORN_X, 1.43)]]), "roof-felt"))
    e.append(shape("torn-edge-side", "roof", "texture", TZ, False, 0.15, strokes([[el("roof", TORN_X, 1.28), el("roof", TORN_X + 0.01, 1.36), el("roof", TORN_X, 1.455)]]), "roof-felt"))
    e.append(shape("bare-board-joints", "roof", "texture", TZ, False, 0.25, strokes([[el("roof", TORN_X + 0.006, 1.365), el("roof", 0.18, 1.365)]]), "timber-frame"))
    e.append(shape("side-checks", "cabinet", "texture", TZ, False, 0.3, strokes([[el("cabinet", 0.072, 0.68), el("cabinet", 0.075, 0.90)], [el("cabinet", -0.07, 0.92), el("cabinet", -0.073, 1.14)]]), "timber-frame"))
    p.append(shape("felt-laps", "roof", "texture", TZ, False, 0.6, strokes([[(-0.13, 0.27), (0.18, 0.27)], [(-0.13, -0.27), (TORN_X, -0.27)]]), "roof-felt"))
    p.append(shape("ridge", "roof", "detail", TZ, False, 0.1, strokes([[(-0.13, 0.0), (0.18, 0.0)]]), "roof-felt"))
    p.append(shape("torn-edge", "roof", "texture", TZ, False, 0.1, strokes([[(TORN_X, -0.53), (TORN_X + 0.01, -0.42), (TORN_X - 0.006, -0.31), (TORN_X, TORN_Z)]]), "roof-felt"))
    p.append(shape("moss", "roof", "detail", TZ, True, 0.1, dots([(-0.11, 0.49), (-0.105, 0.44), (-0.11, -0.48), (-0.10, -0.43), (-0.03, 0.51)], 0.011), "roof-felt"))
    return {"elevation": e, "front": f, "plan": p}


def traces_200():
    """🩹️ 1:200 line work: four upright and three cross wires for the mesh, two bed joints in the brick stack, three drill holes per log and a row in the block, one stroke of stem ends, the ridge and the torn edge."""
    e, f, p = [], [], []
    f += mesh_shapes(mesh_200(), "front", 0.45)
    p += mesh_shapes(mesh_200(), "plan", 0.45)
    f.append(shape("brick-joints", "fill-bricks", "texture", FACE, False, 0.2, strokes([[(0.10, 0.642), (0.32, 0.642)], [(0.10, 0.754), (0.32, 0.754)]]), "bricks"))
    f.append(shape("log-holes", "fill-logs", "detail", FACE + 0.002, True, 0.1, dots([(-0.26, 0.66), (-0.19, 0.60), (-0.225, 0.585), (-0.07, 0.65), (-0.02, 0.60), (-0.05, 0.575)], 0.011), "nest-wood"))
    f.append(shape("block-holes", "fill-block", "detail", FACE, True, 0.1, dots([(-0.26, 0.93), (-0.17, 0.86), (-0.08, 0.93), (0.0, 0.86)], 0.011), "nest-wood"))
    f.append(shape("stem-rows", "reed-box", "texture", FACE, False, 0.3, strokes([[(0.115, 0.955), (0.305, 0.955)], [(0.115, 1.015), (0.305, 1.015)]]), "nest-stems"))
    e.append(shape("torn-edge-side", "roof", "texture", TZ, False, 0.15, strokes([[el("roof", TORN_X, 1.29), el("roof", TORN_X, 1.46)]]), "roof-felt"))
    p.append(shape("ridge", "roof", "detail", TZ, False, 0.1, strokes([[(-0.13, 0.0), (0.18, 0.0)]]), "roof-felt"))
    p.append(shape("torn-edge", "roof", "texture", TZ, False, 0.1, strokes([[(TORN_X, -0.53), (TORN_X, TORN_Z)]]), "roof-felt"))
    return {"elevation": e, "front": f, "plan": p}


def traces_500():
    """🩹️ 1:500: no line work below the feature; fillings, fresh bottom board and felt read by tone."""
    return {"elevation": [], "front": [], "plan": []}


TRACES = {50: traces_50, 100: traces_100, 200: traces_200, 500: traces_500}
HATCH_TEXT = {"felt-grit": t("Mineral grit of the roofing felt", "Besandung der Dachpappe"), "bare-board": t("Bare roof board where the felt is torn off", "Blankes Dachbrett an der abgerissenen Pappe")}
HATCHES = {
    50: [{"id": "felt-grit", "title": HATCH_TEXT["felt-grit"], "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.1}, {"id": "bare-board", "title": HATCH_TEXT["bare-board"], "pattern": "lines", "angleDeg": 90, "spacingMm": 0.7, "penMm": 0.1}],
    100: [{"id": "felt-grit", "title": HATCH_TEXT["felt-grit"], "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.1}],
    200: [], 500: [],
}


def drawings(parts, s):
    """🗺️ Elevation, front and plan of scale 1:s: every part as a closed filled shape in its depth order (the battens of the guard as extruded solids on their hinge bone, the marks on the face of the house below them in paint order), the ground lines and the line work of the scale."""
    views = {"elevation": [], "front": [], "plan": []}
    for p in parts:
        for v in ALL_VIEWS:
            if v not in p.views:
                continue
            extra = {}
            if p.hatch and v in p.hatch[1] and any(h["id"] == p.hatch[0] for h in HATCHES[s]):
                extra["hatch"] = p.hatch[0]
            if p.bone == "guard" and v != "elevation":
                lo, hi = p.bounds()
                extra["solid"] = {"kind": "extruded", "sweep": "w", "z0": lo[2], "z1": hi[2]}
                geo = poly(p.side_profile())
            else:
                geo = p.geometry(v)
            views[v].append(shape(p.id, p.bone, "body", 5 + (p.depth(v) if p.prio is None else p.prio), True, p.tone, geo, p.region, p.material, **extra))
    views["elevation"].append(shape("ground-line", "footing-l", "ground", 0.1, False, 0.5, poly([(-0.45, 0), (0.5, 0)], False)))
    views["front"].append(shape("ground-line", "footing-l", "ground", 0.1, False, 0.5, poly([(-0.85, 0), (0.85, 0)], False)))
    for v, items in TRACES[s]().items():
        views[v] += items
    return views


def volume(parts, s):
    """🧊️ The authored volume of scale 1:s: body solids, thermal references, the structure of pads, shoes, posts, cabinet and roof boards with a mass marker per loaded bone."""
    body = [p.solid() for p in parts]
    thermal = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts]
    structure = [{"id": f"{'m' if p.struct == 'member' else 'j'}-{p.id}", "of": p.id, "member": p.bone, "part": p.struct} for p in parts if p.struct]
    for bid in RIG.order:
        b = RIG.bones[bid]
        if b["kg"] > 0:
            mr = MASS_R[s]
            mu, mv = MASS_AT.get(bid, (b["mu"] / b["kg"], b["mv"] / b["kg"]))
            structure.append({"id": f"mass-{bid}", "kind": "ellipsoid", "bone": bid, "material": "larch-weathered", "role": "detail", "tone": 0.3, "radii": [mr, mr, mr], "transform": {"translation": [r6(mu), r6(mv), 0]}, "member": bid, "part": "mass"})
    if s == 500:
        structure.append({"id": "m-guard-top", "kind": "box", "bone": "guard", "material": W, "role": "body", "tone": T_GUARD, "slender": True, "size": [0.03, 0.02, 0.68], "transform": {"translation": [0.015, -0.01, 0]}, "member": "guard", "part": "member"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


MASS_AT = {}


def masses(parts):
    """⚖️ Bone masses and centres from the 1:50 parts (volume times density)."""
    for p in parts:
        kg = p.volume() * DENSITY[p.material]
        cu, cv, _ = RIG.local(p.bone, *p.centre())
        b = RIG.bones[p.bone]
        b["kg"] += kg
        b["mu"] += kg * cu
        b["mv"] += kg * cv
        p.kg = kg


def extent(parts):
    """📦️ World bounding box of the rest pose."""
    los, his = zip(*(p.bounds() for p in parts))
    return [min(q[i] for q in los) for i in range(3)], [max(q[i] for q in his) for i in range(3)]


TITLE = t("Used Insect Hotel", "Gebrauchtes Insektenhotel")
SUMMARY = t(
    "A timber insect hotel 1.60 m high as it stands at the sunny edge of a municipal park after some eight summers: a larch cabinet 0.72 m wide and 0.20 m deep between two 90 mm posts in galvanised post shoes on point footings, under a boarded gable roof with roofing felt. Behind a hinged bird guard of welded mesh its compartments hold three perforated bricks, two drilled log rounds, a drilled hardwood block and a removable reed cassette. The timber is grey and checked, many drill holes are sealed with loam, the logs have cracked, a strip of felt is torn off the roof, a woodpecker has torn the mesh and emptied one compartment down to three cones, the reed cassette is half pulled empty, and the bottom board is a fresh replacement.",
    "Ein hölzernes Insektenhotel von 1,60 m Höhe, wie es nach rund acht Sommern am sonnigen Rand eines Stadtparks steht: ein Lärchenkasten, 0,72 m breit und 0,20 m tief, zwischen zwei 90-mm-Pfosten in verzinkten Pfostenschuhen auf Punktfundamenten, unter einem verbretterten Satteldach mit Dachpappe. Hinter einem aufklappbaren Vogelschutz aus Punktschweißgitter liegen in den Fächern drei Lochziegel, zwei gebohrte Stammscheiben, ein gebohrter Hartholzblock und eine herausnehmbare Schilfkassette. Das Holz ist grau und rissig, viele Bohrlöcher sind mit Lehm verschlossen, die Stammscheiben sind gerissen, ein Streifen Dachpappe ist abgerissen, ein Specht hat das Gitter aufgerissen und ein Fach bis auf drei Zapfen geleert, die Schilfkassette ist zur Hälfte leer gezupft, und das Bodenbrett ist frisch ersetzt.",
)
_KNOWN = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
_NEW = {
    "insect-hotel": t("insect hotel", "Insektenhotel"),
    "nesting-aid": t("nesting aid", "Nisthilfe"),
    "wild-bees": t("wild bees", "Wildbienen"),
    "biodiversity": t("biodiversity", "Artenvielfalt"),
    "perforated-brick": t("perforated brick", "Lochziegel"),
    "drilled-log": t("drilled log", "gebohrte Stammscheibe"),
    "roofing-felt": t("roofing felt", "Dachpappe"),
    "wire-mesh": t("wire mesh", "Drahtgitter"),
    "post-shoe": t("post shoe", "Pfostenschuh"),
    "point-footing": t("point footing", "Punktfundament"),
    "refill": t("refill", "Nachfüllen"),
    "sunlit": t("sunlit", "besonnt"),
}
TAGS = [{"id": k, "title": _KNOWN.get(k) or _NEW[k]} for k in ("used", "park", "public-space", "garden", "maintenance", "wildlife", "insect-hotel", "nesting-aid", "wild-bees", "biodiversity", "timber", "larch", "hardwood", "reed", "brick", "perforated-brick", "drilled-log", "gable-roof", "roofing-felt", "wire-mesh", "post-shoe", "point-footing", "galvanised-steel", "concrete", "refill", "sunlit", "weathered", "passive", "outdoor")]
REFERENCES = [
    {"id": "din-en-338", "citation": "DIN EN 338:2016 Structural timber - Strength classes (C24: characteristic bending strength 24 N/mm2, mean modulus of elasticity parallel to the grain 11 000 N/mm2)."},
    {"id": "din-en-350", "citation": "DIN EN 350:2016 Durability of wood and wood-based products (European larch heartwood: durability class 3 to 4; posts kept clear of the ground in post shoes)."},
    {"id": "din-en-1991-1-1", "citation": "DIN EN 1991-1-1:2010 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads (Annex A: densities of timber, masonry units and concrete; horizontal loads from persons leaning)."},
    {"id": "din-en-1991-1-4", "citation": "DIN EN 1991-1-4:2010 Eurocode 1: Actions on structures - Part 1-4: Wind actions, with the German national annex (peak velocity pressure about 0.65 kN/m2 inland below 10 m in wind zone 2; force coefficient about 1.3 for a free-standing board)."},
    {"id": "din-en-771-1", "citation": "DIN EN 771-1:2015 Specification for masonry units - Part 1: Clay masonry units, with DIN 20000-401 (vertically perforated brick, format 2 DF 240 x 115 x 113 mm, gross density class 1.2)."},
    {"id": "din-en-13707", "citation": "DIN EN 13707:2013 Flexible sheets for waterproofing - Reinforced bitumen sheets for roof waterproofing (sanded bitumen roofing felt, about 4 to 5 mm with overlap, nailed on boarding)."},
    {"id": "din-en-iso-1461", "citation": "DIN EN ISO 1461:2022 Hot dip galvanized coatings on fabricated iron and steel articles (zinc coat of post shoes; red rust at cut edges and bolt holes after years outdoors)."},
    {"id": "iso-10456-2007", "citation": "DIN EN ISO 10456:2010 Building materials and products - Hygrothermal properties - Tabulated design values (timber 500 to 700 kg/m3: 0.13 to 0.18 W/(m K), 1600 J/(kg K); bitumen felt 0.23 W/(m K), 1000 J/(kg K); fired clay 1800 kg/m3: about 0.8 W/(m K); concrete 2300 kg/m3: about 1.6 W/(m K))."},
    {"id": "vdi-heat-atlas-2010", "citation": "VDI e. V. (2010). VDI Heat Atlas, 2nd ed., Springer, sections D6 and K1 (emissivities: weathered wood 0.85 to 0.94, bitumen felt 0.90 to 0.93, red brick 0.90 to 0.93, concrete 0.88 to 0.94, weathered zinc 0.2 to 0.3, rusted steel 0.6 to 0.85)."},
    {"id": "nesting-aid-guidance", "citation": "Guidance of German and Austrian nature conservation bodies and municipalities on nesting aids for wild bees, as summarised by one web search on 24 December 2026 (pages not opened): drill holes 2 to 9 mm, mostly 3 to 6 mm, 5 to 12 cm deep and closed at the back, at least 1 cm apart, in seasoned hardwood because softwood and fresh wood crack and cracked holes are avoided; hollow stems 10 to 15 cm long, closed at one end, bore up to 10 mm."},
    {"id": "insect-hotel-typical", "citation": "Catalogue-typical data of German municipal insect hotels on posts (types, not brands): height 1.5 to 1.8 m, cabinet 0.6 to 0.9 m wide and 0.15 to 0.25 m deep of 20 to 28 mm larch or Douglas fir boards, posts 9 x 9 cm in post shoes set in concrete, boarded gable roof with roofing felt and 5 to 8 cm overhang, welded mesh 25 x 25 mm as bird guard 2 cm in front of the fillings, face turned south-east to south; authored estimate where not taken from a standard."},
]
MATERIALS = [
    {"id": W, "title": t("European larch, untreated, weathered silver-grey with drying checks", "Europäische Lärche, unbehandelt, silbergrau verwittert mit Trockenrissen"), "emissivity": 0.9, "solarAbsorptivity": 0.75, "densityKgM3": 600, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": N, "title": t("European larch, planed, fresh reddish-yellow replacement board", "Europäische Lärche, gehobelt, frisches rötlich-gelbes Ersatzbrett"), "emissivity": 0.88, "solarAbsorptivity": 0.55, "densityKgM3": 590, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": H, "title": t("Seasoned beech and oak, drilled across the grain and on the end grain, greyed and cracked", "Abgelagerte Buche und Eiche, quer zur Faser und im Hirnholz gebohrt, vergraut und gerissen"), "emissivity": 0.9, "solarAbsorptivity": 0.72, "densityKgM3": 700, "conductivityWmK": 0.18, "specificHeatJKgK": 1600, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": B, "title": t("Fired clay of vertically perforated bricks, dusty and chipped", "Gebrannter Ton der Hochlochziegel, staubig und bestoßen"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": 1800, "conductivityWmK": 0.8, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": RD, "title": t("Bundle of dry reed and bamboo stems, bulk", "Bündel trockener Schilf- und Bambushalme, lose Schüttdichte"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 150, "conductivityWmK": 0.06, "specificHeatJKgK": 1500, "source": "authored-estimate", "reference": "insect-hotel-typical"},
    {"id": PC, "title": t("Dry pine cones, opened", "Trockene Kiefernzapfen, geöffnet"), "emissivity": 0.9, "solarAbsorptivity": 0.8, "densityKgM3": 300, "conductivityWmK": 0.1, "specificHeatJKgK": 1600, "source": "authored-estimate", "reference": "insect-hotel-typical"},
    {"id": F, "title": t("Sanded bitumen roofing felt, grit partly washed off, with moss and lichen", "Besandete Bitumen-Dachpappe, Besandung teils abgewaschen, mit Moos und Flechten"), "emissivity": 0.92, "solarAbsorptivity": 0.88, "densityKgM3": 1100, "conductivityWmK": 0.23, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": G, "title": t("Hot-dip galvanised steel 8 mm, dull zinc with red rust at edges and bolts", "Feuerverzinkter Stahl 8 mm, stumpfes Zink mit Rotrost an Kanten und Schrauben"), "emissivity": 0.45, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "authored-estimate", "reference": "vdi-heat-atlas-2010"},
    {"id": C, "title": t("Concrete of the point footings, weathered with algae", "Beton der Punktfundamente, verwittert mit Algen"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": 2300, "conductivityWmK": 1.6, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "iso-10456-2007"},
]
REGIONS = {
    "timber-frame": {"title": t("Posts, cabinet, roof boards, guard frame and cassette, weathered larch", "Pfosten, Kasten, Dachbretter, Schutzrahmen und Kassette, verwitterte Lärche"), "material": W, "L": 0.75, "geometry": "vertical-plate", "sky": 0.4, "ref": "vdi-heat-atlas-2010"},
    "timber-new": {"title": t("Replaced bottom board, fresh larch", "Ersetztes Bodenbrett, frische Lärche"), "material": N, "L": 0.2, "geometry": "horizontal-plate-down", "sky": 0.1, "ref": "vdi-heat-atlas-2010"},
    "roof-felt": {"title": t("Roofing felt on both roof planes and the ridge strip", "Dachpappe auf beiden Dachflächen und der Firststreifen"), "material": F, "L": 0.6, "geometry": "horizontal-plate-up", "sky": 0.9, "ref": "vdi-heat-atlas-2010"},
    "bricks": {"title": t("Perforated bricks, faces and perforations", "Lochziegel, Stirnflächen und Lochungen"), "material": B, "L": 0.34, "geometry": "vertical-plate", "sky": 0.2, "ref": "vdi-heat-atlas-2010"},
    "nest-wood": {"title": t("Drilled log rounds and hardwood block", "Gebohrte Stammscheiben und Hartholzblock"), "material": H, "L": 0.22, "geometry": "vertical-plate", "sky": 0.2, "ref": "vdi-heat-atlas-2010"},
    "nest-stems": {"title": t("Reed bundle and loose stems in the cassette", "Schilfbündel und lose Halme in der Kassette"), "material": RD, "L": 0.16, "geometry": "vertical-plate", "sky": 0.2, "ref": "insect-hotel-typical"},
    "cones": {"title": t("Pine cones left in the emptied compartment", "Kiefernzapfen im geleerten Fach"), "material": PC, "L": 0.05, "geometry": "sphere", "sky": 0.1, "ref": "insect-hotel-typical"},
    "shoes": {"title": t("Post shoes and wire mesh of the guard, galvanised steel with rust", "Pfostenschuhe und Drahtgitter des Vogelschutzes, verzinkter Stahl mit Rost"), "material": G, "L": 0.16, "geometry": "vertical-plate", "sky": 0.3, "ref": "vdi-heat-atlas-2010"},
    "footings": {"title": t("Visible tops of the point footings", "Sichtbare Oberseiten der Punktfundamente"), "material": C, "L": 0.3, "geometry": "horizontal-plate-up", "sky": 0.6, "ref": "vdi-heat-atlas-2010"},
}
AREAS = {"timber-frame": 4.6, "timber-new": 0.35, "roof-felt": 0.72, "bricks": 0.59, "nest-wood": 0.65, "nest-stems": 0.2, "cones": 0.02, "shoes": 0.175, "footings": 0.41}
SUN = {
    "in-service": {"timber-frame": (1.0, 0.3), "timber-new": (1.0, 0.1), "roof-felt": (1.0, 0.8), "bricks": (0.5, 0.45), "nest-wood": (0.5, 0.45), "nest-stems": (0.5, 0.4), "cones": (1.0, 0.3), "shoes": (0.9, 0.3), "footings": (0.85, 0.4)},
    "maintenance": {"timber-frame": (1.0, 0.2), "timber-new": (1.0, 0.05), "roof-felt": (1.0, 0.5), "bricks": (0.5, 0.2), "nest-wood": (0.5, 0.2), "nest-stems": (0.9, 0.3), "cones": (1.0, 0.1), "shoes": (0.9, 0.2), "footings": (0.85, 0.2)},
    "in-use": {"timber-frame": (1.0, 0.45), "timber-new": (1.0, 0.15), "roof-felt": (1.0, 0.9), "bricks": (0.5, 0.5), "nest-wood": (0.5, 0.5), "nest-stems": (0.5, 0.5), "cones": (1.0, 0.6), "shoes": (0.9, 0.5), "footings": (0.85, 0.6)},
}
ANCHOR_TEXT = {
    "foot-l": t("Left point footing in the ground", "Linkes Punktfundament im Boden"),
    "foot-r": t("Right point footing in the ground", "Rechtes Punktfundament im Boden"),
    "wind": t("Centre of the wind pressure on the cabinet face", "Schwerpunkt des Winddrucks auf die Kastenfront"),
    "lean": t("Where a visitor leans a hand on the left post", "Stelle am linken Pfosten, an der sich eine Besucherin mit der Hand abstützt"),
    "flap-hold": t("Bottom batten of the guard where a hand or the prop holds it open", "Unterer Rahmenstab des Vogelschutzes, an dem eine Hand oder die Stütze ihn offen hält"),
    "grip-l": t("Left hand under the reed cassette", "Linke Hand unter der Schilfkassette"),
    "grip-r": t("Right hand under the reed cassette", "Rechte Hand unter der Schilfkassette"),
}
POSE_TEXT = {
    "in-service": (t("In service at the park edge", "Im Einsatz am Parkrand"), t("The hotel stands on its two post shoes over the point footings, face to the south-east, guard hooked shut. The characteristic gust of a storm pushes on the cabinet face and bends both posts at their shoes.", "Das Hotel steht auf seinen zwei Pfostenschuhen über den Punktfundamenten, Front nach Südosten, der Vogelschutz ist eingehakt. Die charakteristische Böe eines Sturms drückt auf die Kastenfront und biegt beide Pfosten an ihren Schuhen.")),
    "maintenance": (t("Refill in late winter", "Nachfüllen im Spätwinter"), t("The depot gardener has unhooked the guard and swung it up under the eaves, where one hand holds it, and has pulled the half-empty reed cassette out of its compartment to restock it with cut stems; the cassette still rests with its rear edge on the shelf and in two hands.", "Die Gärtnerin des Betriebshofs hat den Vogelschutz ausgehakt und unter die Traufe hochgeklappt, wo eine Hand ihn hält, und die halb leere Schilfkassette aus ihrem Fach gezogen, um sie mit geschnittenen Halmen aufzufüllen; die Kassette liegt noch mit der Hinterkante auf dem Fachboden und in zwei Händen.")),
    "in-use": (t("In use on a sunny May morning", "In Benutzung an einem sonnigen Maimorgen"), t("The low sun stands full on the face, mason bees fly at the drilled wood and the stems; a visitor leans a hand on the left post to look into the holes while a light breeze passes.", "Die tiefe Sonne steht voll auf der Front, Mauerbienen fliegen das gebohrte Holz und die Halme an; eine Besucherin stützt sich mit der Hand am linken Pfosten ab, um in die Löcher zu schauen, während eine leichte Brise weht.")),
}
LOAD_TEXT = {
    "gust": t("Characteristic storm gust on cabinet and gable, 0.65 kN/m2 on 0.86 m2 with force coefficient 1.3", "Charakteristische Sturmböe auf Kasten und Giebel, 0,65 kN/m2 auf 0,86 m2 mit Kraftbeiwert 1,3"),
    "breeze": t("Light breeze of 5 m/s on the face", "Leichte Brise von 5 m/s auf die Front"),
    "lean": t("A visitor leaning a hand on the post", "Eine Besucherin stützt sich mit der Hand am Pfosten ab"),
    "flap": t("Hand holding the opened guard at its bottom batten: half of its weight", "Hand hält den geöffneten Vogelschutz am unteren Stab: die Hälfte seines Gewichts"),
    "grip-l": t("Left hand carrying a third of the cassette", "Linke Hand trägt ein Drittel der Kassette"),
    "grip-r": t("Right hand carrying a third of the cassette", "Rechte Hand trägt ein Drittel der Kassette"),
}
CLIP_TEXT = {
    "m": (t("Opening for the refill", "Öffnen zum Nachfüllen"), t("The guard is unhooked and swings up and forward on its two hinges until it lies under the eaves; then the reed cassette is drawn out of its compartment into both hands.", "Der Vogelschutz wird ausgehakt und schwingt an seinen zwei Bändern nach vorn oben, bis er unter der Traufe liegt; dann wird die Schilfkassette aus ihrem Fach in beide Hände gezogen.")),
    "u": (t("A sunny morning with a breeze", "Ein sonniger Morgen mit Brise"), t("A visitor leans on the post and looks into the holes; a gust lifts the hooked guard by the play of its hook and lets it fall back.", "Eine Besucherin lehnt sich an den Pfosten und schaut in die Löcher; eine Böe hebt den eingehakten Vogelschutz um das Spiel seines Hakens und lässt ihn zurückfallen.")),
    "ph-unhook": t("Unhooking the guard", "Vogelschutz aushaken"),
    "ph-swing": t("Swinging the guard up", "Vogelschutz hochklappen"),
    "ph-draw": t("Drawing the cassette out", "Kassette herausziehen"),
    "ph-hold": t("Holding guard and cassette", "Vogelschutz und Kassette halten"),
    "ev-hook": t("The hook is lifted out of its eye", "Der Haken wird aus der Öse gehoben"),
    "ev-flap": t("A hand takes the weight of the guard", "Eine Hand übernimmt das Gewicht des Vogelschutzes"),
    "ev-box": t("Both hands take the cassette", "Beide Hände übernehmen die Kassette"),
    "ph-look": t("Leaning and looking", "Anlehnen und Schauen"),
    "ph-gust": t("A gust rattles the guard", "Eine Böe rüttelt am Vogelschutz"),
    "ph-calm": t("Calm in the sun", "Ruhe in der Sonne"),
    "ev-lean-on": t("The visitor leans on the post", "Die Besucherin lehnt sich an den Pfosten"),
    "ev-lean-off": t("The visitor steps back", "Die Besucherin tritt zurück"),
    "ev-gust": t("The guard lifts off its stop", "Der Vogelschutz hebt vom Anschlag ab"),
    "ev-sun": t("The sun reaches the stems", "Die Sonne erreicht die Halme"),
}
THERMAL_ASSUMPTIONS = [
    t("Reference case: a hot sunny day (28 degC air, 800 W/m2), the weather in which the dark felt roof and the sunlit face decide whether the brood cells behind them overheat; every value is an engineering estimate, nothing is measured.", "Bezugsfall: ein heißer Sonnentag (28 Grad C Luft, 800 W/m2), das Wetter, in dem das dunkle Pappdach und die besonnte Front entscheiden, ob die Brutzellen dahinter überhitzen; alle Werte sind Ingenieurschätzungen, nichts ist gemessen."),
    t("The hotel is passive: no rated power, no emitter. Weathered grey larch absorbs more sun (0.75) than the fresh bottom board (0.55); the felt has lost part of its light grit and absorbs 0.88; the galvanised shoes have an emissivity of 0.45 between zinc patina and rust.", "Das Hotel ist passiv: keine Nennleistung, kein Emitter. Grau verwitterte Lärche nimmt mehr Sonne auf (0,75) als das frische Bodenbrett (0,55); die Pappe hat einen Teil ihrer hellen Besandung verloren und absorbiert 0,88; die verzinkten Schuhe haben einen Emissionsgrad von 0,45 zwischen Zinkpatina und Rost."),
    t("Region areas are the outer surfaces the air reaches at 1:50, taken from the measured model; the fillings stand with their backs against the back board, so the poses expose half of their surface. In the refill pose the guard shades the face and the drawn cassette is exposed on all sides.", "Die Regionsflächen sind die von der Luft erreichten Außenflächen des Modells 1:50, aus dem vermessenen Modell übernommen; die Füllungen stehen mit dem Rücken an der Rückwand, daher legen die Posen die Hälfte ihrer Oberfläche frei. In der Nachfüllpose beschattet der Vogelschutz die Front, und die herausgezogene Kassette liegt allseitig frei."),
]
STRUCTURE_ASSUMPTIONS = [
    t("Two posts 90 x 90 mm of larch (C24 values, service class 3) stand 40 mm clear of the ground in galvanised post shoes whose stems are cast into point footings; they act as cantilevers from the shoe. Only the visible 20 mm of each footing is modelled and counted in the mass; the concrete below stays in the ground.", "Zwei Pfosten 90 x 90 mm aus Lärche (Werte C24, Nutzungsklasse 3) stehen 40 mm über dem Boden in verzinkten Pfostenschuhen, deren Dorne in Punktfundamente einbetoniert sind; sie wirken als Kragarme ab dem Schuh. Nur die sichtbaren 20 mm jedes Fundaments sind modelliert und in der Masse gezählt; der Beton darunter bleibt im Boden."),
    t("Governing action is wind on the face: 0.65 kN/m2 peak velocity pressure times force coefficient 1.3 on 0.86 m2 gives 0.73 kN at 0.90 m, a moment of about 0.33 kNm per post and a bending stress of about 2.7 N/mm2, far below the 24 N/mm2 of C24 (DIN EN 1991-1-4, estimate).", "Maßgebend ist Wind auf die Front: 0,65 kN/m2 Böengeschwindigkeitsdruck mal Kraftbeiwert 1,3 auf 0,86 m2 ergibt 0,73 kN in 0,90 m Höhe, ein Moment von etwa 0,33 kNm je Pfosten und eine Biegespannung von etwa 2,7 N/mm2, weit unter den 24 N/mm2 von C24 (DIN EN 1991-1-4, Schätzung)."),
    t("Masses are volume times density (weathered larch 600, fresh larch 590, seasoned hardwood 700, fired clay 1800 on the net volume of the perforated bricks, reed bundle 150, cones 300, felt 1100, steel 7850, concrete 2300 kg/m3). The cabinet hangs between the posts on screws; the fillings rest on bottom board and shelves.", "Massen sind Volumen mal Dichte (verwitterte Lärche 600, frische Lärche 590, abgelagertes Hartholz 700, gebrannter Ton 1800 auf das Nettovolumen der Lochziegel, Schilfbündel 150, Zapfen 300, Pappe 1100, Stahl 7850, Beton 2300 kg/m3). Der Kasten hängt verschraubt zwischen den Pfosten; die Füllungen liegen auf Bodenbrett und Fachböden."),
    t("In use a visitor leans 150 N on a post at 1.0 m (DIN EN 1991-1-1, estimate) in a breeze of 5 m/s. In the refill pose one hand holds the opened guard at its bottom batten with half its weight and two hands carry two thirds of the cassette, whose rear edge still lies on the shelf.", "In Benutzung stützt sich eine Besucherin mit 150 N in 1,0 m Höhe am Pfosten ab (DIN EN 1991-1-1, Schätzung), bei einer Brise von 5 m/s. In der Nachfüllpose hält eine Hand den geöffneten Vogelschutz am unteren Stab mit dessen halbem Gewicht, und zwei Hände tragen zwei Drittel der Kassette, deren Hinterkante noch auf dem Fachboden liegt."),
]
REP_DECISIONS = {
    50: {
        "silhouette": t("True size: pads, post shoes of base and straps, posts cut to the roof pitch, every board of the cabinet, the gable board, roof boards with felt and ridge strip, the four battens of the guard, cassette, bricks with their perforations and chipped corner, log rounds, block and cones.", "Wahre Größe: Fundamentplatten, Pfostenschuhe aus Fuß und Laschen, Pfosten mit Dachschräge, jedes Brett des Kastens, das Giebelbrett, Dachbretter mit Pappe und Firststreifen, die vier Stäbe des Vogelschutzes, Kassette, Ziegel mit Lochung und abgeschlagener Ecke, Stammscheiben, Block und Zapfen."),
        "retained": t("Height 1.60 m, roof 1.06 m wide and 0.31 m deep, cabinet 0.72 x 0.75 x 0.20 m, posts 90 mm at 0.81 m centres, compartments of 0.25 and 0.40 m width.", "Höhe 1,60 m, Dach 1,06 m breit und 0,31 m tief, Kasten 0,72 x 0,75 x 0,20 m, Pfosten 90 mm im Achsabstand 0,81 m, Fächer von 0,25 und 0,40 m Breite."),
        "merged": t("The reed bundle is one block with its stem ends drawn on the face; the 25 mm mesh is drawn with every second wire.", "Das Schilfbündel ist ein Block mit aufgezeichneten Halmenden; das 25-mm-Gitter ist mit jedem zweiten Draht gezeichnet."),
        "omitted": t("Screw shanks, hinge pins, the stems of the post shoes and the concrete below ground, the bores of the drill holes as bodies.", "Schraubenschäfte, Bandstifte, die Dorne der Pfostenschuhe und der Beton im Boden, die Bohrgänge als Körper."),
        "thinElements": t("The mesh wires of 1 mm are drawn as the rods of the body with a pen of 0.2 mm, so that they swing with the guard and print; hinges, hook, drill holes, loam plugs, cracks, checks, cobweb, straw, felt laps and nails are strokes and dots inside the outlines.", "Die Gitterdrähte von 1 mm sind als die Stäbe des Körpers mit 0,2 mm Stift gezeichnet, damit sie mit dem Vogelschutz schwingen und druckbar bleiben; Bänder, Haken, Bohrlöcher, Lehmverschlüsse, Risse, Trockenrisse, Spinnweben, Stroh, Pappstöße und Nägel sind Striche und Punkte innerhalb der Umrisse."),
        "hatching": t("Stipple for the grit of the felt and lines for the bare roof boards, in the plan only.", "Punktierung für die Besandung der Pappe und Linien für die blanken Dachbretter, nur im Grundriss."),
        "styles": t("Tones separate dark felt, grey larch, the shadowed back board, the pale fresh bottom board, clay, hardwood, pale reed and dark cones; open holes are black, sealed ones pale.", "Tonwerte trennen dunkle Pappe, graue Lärche, die verschattete Rückwand, das helle frische Bodenbrett, Ton, Hartholz, helles Schilf und dunkle Zapfen; offene Löcher sind schwarz, verschlossene hell."),
        "overlays": t("Wind, leaning hand and the holding forces of the refill come from the structural view, sun and surface temperatures from the thermal view.", "Wind, abstützende Hand und die Haltekräfte beim Nachfüllen kommen aus der Tragwerksansicht, Sonne und Oberflächentemperaturen aus der Thermikansicht."),
    },
    100: {
        "silhouette": t("Shoe straps 15 mm thick, bricks as plain blocks, the cassette of 15 mm boards, sixteen-sided logs, two cones; no ridge strip, no loose stems.", "Schuhlaschen 15 mm dick, Ziegel als glatte Blöcke, die Kassette aus 15-mm-Brettern, sechzehneckige Stammscheiben, zwei Zapfen; kein Firststreifen, keine losen Halme."),
        "retained": t("Height 1.60 m, roof 1.06 x 0.31 m, cabinet 0.72 x 0.75 x 0.20 m, all five compartments, the torn strip of felt, the fresh bottom board.", "Höhe 1,60 m, Dach 1,06 x 0,31 m, Kasten 0,72 x 0,75 x 0,20 m, alle fünf Fächer, der abgerissene Pappstreifen, das frische Bodenbrett."),
        "merged": t("Eight perforations per brick became two slots; the mesh is drawn with every fourth wire; three cones became two.", "Aus acht Lochungen je Ziegel wurden zwei Schlitze; das Gitter ist mit jedem vierten Draht gezeichnet; aus drei Zapfen wurden zwei."),
        "omitted": t("Ridge strip, loose stems, the chipped brick corner, screws, hook, rust and algae.", "Firststreifen, lose Halme, die abgeschlagene Ziegelecke, Schrauben, Haken, Rost und Algen."),
        "thinElements": t("Mesh, a handful of drill holes, one growth ring and crack per log, stem ends, slots, felt lap and torn edge are strokes and dots.", "Gitter, eine Handvoll Bohrlöcher, ein Jahrring und Riss je Scheibe, Halmenden, Schlitze, Pappstoß und Risskante sind Striche und Punkte."),
        "hatching": t("Stipple for the felt in the plan.", "Punktierung für die Pappe im Grundriss."),
        "styles": t("Same tone order as 1:50.", "Gleiche Tonfolge wie 1:50."),
        "overlays": t("Loads and temperatures from the structural and thermal views.", "Lasten und Temperaturen aus der Tragwerks- und der Thermikansicht."),
    },
    200: {
        "silhouette": t("Pads 30 mm high, each shoe one foot block, boards drawn 30 mm, the bricks one stack, the cassette a bundle under two cheeks and a lid, twelve-sided logs, one lump of cones.", "Fundamentplatten 30 mm hoch, jeder Schuh ein Fußblock, Bretter 30 mm gezeichnet, die Ziegel ein Stapel, die Kassette ein Bündel unter zwei Wangen und einem Deckel, zwölfeckige Stammscheiben, ein Zapfenhäufchen."),
        "retained": t("Height 1.60 m, roof 1.06 x 0.31 m, posts, the five compartments with the emptied one open, the torn strip of felt.", "Höhe 1,60 m, Dach 1,06 x 0,31 m, Pfosten, die fünf Fächer mit dem geleerten offen, der abgerissene Pappstreifen."),
        "merged": t("Boards of 15 to 28 mm are widened to 30 mm inwards; three bricks are one stack; the guard battens are 30 mm square.", "Bretter von 15 bis 28 mm sind nach innen auf 30 mm verbreitert; drei Ziegel sind ein Stapel; die Stäbe des Vogelschutzes sind 30 mm im Quadrat."),
        "omitted": t("Perforations, hinges, loose stems, growth rings, cracks, cobweb, slots of the gable.", "Lochungen, Bänder, lose Halme, Jahrringe, Risse, Spinnweben, Schlitze des Giebels."),
        "thinElements": t("Four wires each way, two bed joints, a few drill holes and two rows of stem ends.", "Vier Drähte je Richtung, zwei Lagerfugen, einige Bohrlöcher und zwei Reihen Halmenden."),
        "hatching": t("None.", "Keine."),
        "styles": t("Tones carry felt, larch, fresh board and the four fillings.", "Tonwerte tragen Pappe, Lärche, frisches Brett und die vier Füllungen."),
        "overlays": t("Loads and temperatures from the structural and thermal views.", "Lasten und Temperaturen aus der Tragwerks- und der Thermikansicht."),
    },
    500: {
        "silhouette": t("Widened to 75 mm so that it prints: pads 75 mm high, posts 110 mm taking in the cabinet sides, bottom, top and back 75 mm, the attic one closed block, roof planes 87 mm, the guard a frame of 75 mm battens, one block per filling.", "Auf 75 mm verbreitert, damit es druckt: Fundamentplatten 75 mm hoch, Pfosten 110 mm einschließlich der Kastenseiten, Boden, Deckel und Rückwand 75 mm, der Dachraum ein geschlossener Block, Dachflächen 87 mm, der Vogelschutz ein Rahmen aus 75-mm-Stäben, ein Block je Füllung."),
        "retained": t("Height 1.60 m, roof 1.06 x 0.31 m, the gable outline on two posts, the emptied compartment as a void, tones of the fillings.", "Höhe 1,60 m, Dach 1,06 x 0,31 m, der Giebelumriss auf zwei Pfosten, das geleerte Fach als Leerraum, Tonwerte der Füllungen."),
        "merged": t("Logs and block are two blocks, bricks one, reed one; divider and shelves are taken into the fillings; the torn strip of felt is closed.", "Stammscheiben und Block sind zwei Blöcke, Ziegel einer, Schilf einer; Mittelwand und Fachböden gehen in den Füllungen auf; der abgerissene Pappstreifen ist geschlossen."),
        "omitted": t("Post shoes, mesh, every trace below 75 mm.", "Pfostenschuhe, Gitter, jede Spur unter 75 mm."),
        "thinElements": t("None.", "Keine."),
        "hatching": t("None.", "Keine."),
        "styles": t("Plain tones only.", "Nur glatte Tonwerte."),
        "overlays": t("Loads and temperatures from the structural and thermal views.", "Lasten und Temperaturen aus der Tragwerks- und der Thermikansicht."),
    },
}
VOLUME_DECISIONS = {
    50: [t("Body for 7.5 mm: every board at its true section, posts and roof as prisms of the gable section, bricks as prisms with eight real perforations, logs as 24-sided prisms with a grown outline, the felt as declared sheets of 4.3 mm with one strip of 90 x 310 mm torn off, the cassette hollow with its bundle filling the lower 55 %. The guard is its four battens with every second wire of the welded 25 mm mesh as a slender rod of 1 mm, cut and curled where it is torn open.", "Körper für 7,5 mm: jedes Brett im wahren Querschnitt, Pfosten und Dach als Prismen des Giebelschnitts, Ziegel als Prismen mit acht echten Lochungen, Stammscheiben als 24-eckige Prismen mit gewachsenem Umriss, die Pappe als deklarierte Bahnen von 4,3 mm mit einem abgerissenen Streifen von 90 x 310 mm, die Kassette hohl mit einem Bündel in den unteren 55 %. Der Vogelschutz besteht aus seinen vier Stäben und jedem zweiten Draht des 25-mm-Punktschweißgitters als schlankem Stab von 1 mm, abgerissen und aufgebogen, wo es aufgerissen ist."), t("Thermal and structure reference the body solids; one mass marker per loaded bone.", "Thermik und Tragwerk verweisen auf die Körper; ein Massenmarker je belastetem Knochen.")],
    100: [t("Body for 15 mm: shoe straps widened from 8 to 15 mm, cassette boards from 12 to 15 mm, bricks without perforations, sixteen-sided logs, two cones, no ridge strip and no loose stems, every fourth wire of the mesh as a slender rod of true 1 mm section with the hole left open; the felt stays a declared sheet so that the torn strip still reads.", "Körper für 15 mm: Schuhlaschen von 8 auf 15 mm verbreitert, Kassettenbretter von 12 auf 15 mm, Ziegel ohne Lochung, sechzehneckige Stammscheiben, zwei Zapfen, kein Firststreifen und keine losen Halme, jeder vierte Draht des Gitters als schlanker Stab im wahren Querschnitt von 1 mm mit offenem Loch; die Pappe bleibt eine deklarierte Bahn, damit der abgerissene Streifen lesbar bleibt."), t("Thermal and structure reference the widened solids.", "Thermik und Tragwerk verweisen auf die verbreiterten Körper.")],
    200: [t("Body for 30 mm: pads 30 mm, each shoe one block of 120 x 90 x 170 mm with the post starting above it, all boards 30 mm, the bricks one stack, the cassette as bundle, two cheeks and lid, twelve-sided logs, one lump of cones, four upright and three cross wires of true 1 mm section for the mesh; the felt stays a declared sheet.", "Körper für 30 mm: Fundamentplatten 30 mm, jeder Schuh ein Block von 120 x 90 x 170 mm, über dem der Pfosten beginnt, alle Bretter 30 mm, die Ziegel ein Stapel, die Kassette als Bündel, zwei Wangen und Deckel, zwölfeckige Stammscheiben, ein Zapfenhäufchen, vier senkrechte und drei waagerechte Drähte im wahren Querschnitt von 1 mm für das Gitter; die Pappe bleibt eine deklarierte Bahn."), t("Thermal and structure reference the widened solids.", "Thermik und Tragwerk verweisen auf die verbreiterten Körper.")],
    500: [t("Body for 75 mm: pads 75 mm high, posts 110 x 100 mm taking in the cabinet sides and shoes, bottom, top and back 75 mm, the attic one closed gable block, roof planes 87 mm thick below the true roof surface, the guard a frame of 75 mm battens widened forward to 0.175 m, one block per filling with the emptied compartment left open.", "Körper für 75 mm: Fundamentplatten 75 mm hoch, Pfosten 110 x 100 mm einschließlich Kastenseiten und Schuhen, Boden, Deckel und Rückwand 75 mm, der Dachraum ein geschlossener Giebelblock, Dachflächen 87 mm dick unter der wahren Dachoberfläche, der Vogelschutz ein Rahmen aus 75-mm-Stäben, nach vorn auf 0,175 m verbreitert, ein Block je Füllung, das geleerte Fach bleibt offen."), t("Thermal and structure reference the widened solids; the felt is a declared sheet on each roof plane.", "Thermik und Tragwerk verweisen auf die verbreiterten Körper; die Pappe ist eine deklarierte Bahn je Dachfläche.")],
}
SYMBOL_TEXT = {
    "title": t("Insect hotel, true extent", "Insektenhotel, wahre Ausdehnung"),
    "description": t("The gable outline on its two posts and the roof rectangle with its ridge, for site plans.", "Der Giebelumriss auf seinen zwei Pfosten und das Dachrechteck mit First, für Lagepläne."),
    "note": t("True size: 1.60 m high, roof 1.06 m wide and 0.31 m deep.", "Wahre Größe: 1,60 m hoch, Dach 1,06 m breit und 0,31 m tief."),
}


def anchors():
    """📍️ The two footings in the ground and the points where wind, a leaning hand and the hands of the refill act."""
    out = []
    for name in ("l", "r"):
        out.append({"id": f"foot-{name}", "bone": f"footing-{name}", "x": 0, "y": 0, "kind": "contact", "title": ANCHOR_TEXT[f"foot-{name}"], "support": "fixed", "normalDeg": 90, "footprintLengthM": 0.3, "footprintWidthM": 0.3, "frictionCoefficient": 0.6})
    out.append({"id": "wind-centre", "bone": "cabinet", "x": 0.10, "y": 0.40, "kind": "load", "title": ANCHOR_TEXT["wind"]})
    out.append({"id": "lean-post", "bone": "post-l", "x": 1.0, "y": -0.045, "kind": "load", "title": ANCHOR_TEXT["lean"]})
    out.append({"id": "flap-hold", "bone": "guard", "x": 0.705, "y": -0.01, "kind": "load", "title": ANCHOR_TEXT["flap-hold"]})
    for name, z in (("l", 0.09), ("r", -0.09)):
        out.append({"id": f"grip-{name}", "bone": "reed-box", "x": 0.04, "y": 0, "z": z, "kind": "load", "title": ANCHOR_TEXT[f"grip-{name}"]})
    return out


CONTACTS = ["foot-l", "foot-r"]


def binding(pose):
    """🌬️ Thermal binding of a pose: exposed and sunlit shares per region; the fillings lean with their backs on the back board, the pads lie in the lawn."""
    out = {}
    for reg, (ex, sun) in SUN[pose].items():
        b = {"exposedFraction": ex, "sunlitFraction": sun}
        if reg == "footings":
            b["contact"] = {"fraction": round(1 - ex, 2), "tempC": 18}
        out[reg] = b
    return {"operating": {}, "regions": out, "emitters": {}}


def load(lid, kind, text, anchor, fx, fy, ref):
    """🏋️ One point load at an anchor."""
    return {"id": lid, "kind": kind, "title": LOAD_TEXT[text], "anchor": anchor, "fxN": fx, "fyN": fy, "source": "authored-estimate", "reference": ref}


def poses():
    """🧍️ In service (default, storm gust), maintenance (guard up, cassette drawn for the refill) and in use (sunlit, a visitor leaning)."""
    g = 9.80665
    flap_kg, box_kg = RIG.bones["guard"]["kg"], RIG.bones["reed-box"]["kg"]
    service = [load("storm-gust", "imposed", "gust", "wind-centre", -730, 0, "din-en-1991-1-4")]
    maint = [load("hold-guard", "equipment", "flap", "flap-hold", 0, round(flap_kg * g / 2, 1), "insect-hotel-typical"), load("hold-box-l", "equipment", "grip-l", "grip-l", 0, round(box_kg * g / 3, 1), "insect-hotel-typical"), load("hold-box-r", "equipment", "grip-r", "grip-r", 0, round(box_kg * g / 3, 1), "insect-hotel-typical")]
    use = [load("breeze", "imposed", "breeze", "wind-centre", -17, 0, "din-en-1991-1-4"), load("lean-visitor", "occupant", "lean", "lean-post", 150, -40, "din-en-1991-1-1")]
    out = []
    for pid, bones, loads in (("in-service", {}, service), ("maintenance", {"guard": {"angleDeg": FLAP_OPEN}, "reed-box": {"dx": BOX_OUT}}, maint), ("in-use", {}, use)):
        out.append({"id": pid, "title": POSE_TEXT[pid][0], "description": POSE_TEXT[pid][1], "bones": bones, "ground": "authored", "contacts": CONTACTS, "thermal": binding(pid), "loads": loads})
    return out


def clips():
    """🎞️ Opening for the refill (guard up, then cassette out) and a sunny morning with a visitor and a gust that rattles the guard."""
    ct = CLIP_TEXT
    up = {"guard": {"angleDeg": FLAP_OPEN}}
    ramp = lambda a, b, n: [{"t": 0, "v": 0}, {"t": a, "v": 0}, {"t": b, "v": 1}, {"t": n, "v": 1}]
    m = {"id": "opening-for-refill", "title": ct["m"][0], "description": ct["m"][1], "durationS": 16, "fps": 12, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 2, "pose": "in-service", "ease": "smooth"}, {"t": 7, "pose": "in-service", "ease": "smooth", "bones": up}, {"t": 8, "pose": "in-service", "ease": "smooth", "bones": up}, {"t": 13, "pose": "maintenance", "ease": "linear"}, {"t": 16, "pose": "maintenance", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 16} for a in CONTACTS],
         "phases": [{"id": "unhook", "fromS": 0, "toS": 2, "title": ct["ph-unhook"]}, {"id": "swing", "fromS": 2, "toS": 8, "title": ct["ph-swing"]}, {"id": "draw", "fromS": 8, "toS": 13, "title": ct["ph-draw"]}, {"id": "hold", "fromS": 13, "toS": 16, "title": ct["ph-hold"]}],
         "events": [{"t": 2, "kind": "motion", "title": ct["ev-hook"]}, {"t": 3, "kind": "load-on", "title": ct["ev-flap"], "target": "hold-guard"}, {"t": 9, "kind": "load-on", "title": ct["ev-box"], "target": "hold-box-l"}],
         "tracks": [{"target": "load:hold-guard", "ease": "smooth", "keys": ramp(2, 3, 16)}, {"target": "load:hold-box-l", "ease": "smooth", "keys": ramp(8, 9, 16)}, {"target": "load:hold-box-r", "ease": "smooth", "keys": ramp(8, 9, 16)}, {"target": "load:storm-gust", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 16, "v": 0}]}]}
    rattle = lambda a: {"guard": {"angleDeg": a}}
    u = {"id": "sunny-morning", "title": ct["u"][0], "description": ct["u"][1], "durationS": 20, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-use", "ease": "linear"}, {"t": 11, "pose": "in-use", "ease": "smooth"}, {"t": 11.6, "pose": "in-use", "ease": "smooth", "bones": rattle(3)}, {"t": 12.3, "pose": "in-use", "ease": "smooth"}, {"t": 12.9, "pose": "in-use", "ease": "smooth", "bones": rattle(1.5)}, {"t": 13.5, "pose": "in-use", "ease": "linear"}, {"t": 20, "pose": "in-use", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 20} for a in CONTACTS],
         "phases": [{"id": "looking", "fromS": 0, "toS": 10, "title": ct["ph-look"]}, {"id": "gust", "fromS": 10, "toS": 14, "title": ct["ph-gust"]}, {"id": "calm", "fromS": 14, "toS": 20, "title": ct["ph-calm"]}],
         "events": [{"t": 2, "kind": "load-on", "title": ct["ev-lean-on"], "target": "lean-visitor"}, {"t": 9, "kind": "load-off", "title": ct["ev-lean-off"], "target": "lean-visitor"}, {"t": 11, "kind": "motion", "title": ct["ev-gust"]}, {"t": 15, "kind": "thermal", "title": ct["ev-sun"]}],
         "tracks": [{"target": "load:lean-visitor", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 2, "v": 0}, {"t": 2.8, "v": 1}, {"t": 8.2, "v": 1}, {"t": 9, "v": 0}, {"t": 20, "v": 0}]},
                    {"target": "load:breeze", "ease": "smooth", "keys": [{"t": 0, "v": 1}, {"t": 10.5, "v": 1}, {"t": 11.5, "v": 5}, {"t": 13, "v": 2}, {"t": 14, "v": 1}, {"t": 20, "v": 1}]}]}
    return [m, u]


def symbol():
    """🔣️ The true-extent symbol for site plans at 1:200 and 1:500: gable outline on two posts, roof rectangle with ridge."""
    house = [(-0.36, 0.50), (0.36, 0.50), (0.36, 1.25), (0.53, 1.25), (0.53, 1.285), (0, 1.60), (-0.53, 1.285), (-0.53, 1.25), (-0.36, 1.25)]
    g = {"elevation": [shape("hotel", "ground", "body", 2, True, 0.6, poly(rect(-0.10, 0.12, 0.50, 1.25))), shape("roof", "ground", "body", 3, True, 0.3, poly(rect(-0.13, 0.18, 1.25, 1.60))), shape("post", "ground", "body", 1, True, 0.5, poly(rect(-0.045, 0.045, 0, 0.50))), shape("pad", "ground", "body", 1, True, 0.8, poly(rect(-0.15, 0.15, 0, 0.02)))],
         "front": [shape("hotel", "ground", "body", 2, True, 0.6, poly(house)), shape("post-l", "ground", "body", 1, True, 0.5, poly(rect(0.36, 0.45, 0, 1.25))), shape("post-r", "ground", "body", 1, True, 0.5, poly(rect(-0.45, -0.36, 0, 1.25))), shape("pad-l", "ground", "body", 1, True, 0.8, poly(rect(0.255, 0.555, 0, 0.02))), shape("pad-r", "ground", "body", 1, True, 0.8, poly(rect(-0.555, -0.255, 0, 0.02)))],
         "plan": [shape("pad-l", "ground", "body", 1, True, 0.8, poly(rect(-0.15, 0.15, 0.255, 0.555))), shape("pad-r", "ground", "body", 1, True, 0.8, poly(rect(-0.15, 0.15, -0.555, -0.255))), shape("roof", "ground", "body", 2, True, 0.3, poly(rect(-0.13, 0.18, -0.53, 0.53))), shape("ridge", "ground", "body", 3, False, 0.1, poly([(-0.13, 0), (0.18, 0)], False))]}
    return [{"id": "used-insect-hotel-true-extent", "title": SYMBOL_TEXT["title"], "description": SYMBOL_TEXT["description"], "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [], "geometry": g, "dimensionalNote": SYMBOL_TEXT["note"]}]


def thermal(parts):
    """🌡️ Thermal model: nine passive regions of timber, felt, clay, hardwood, reed, cones, steel and concrete under the summer sun."""
    kg = {}
    for p in parts:
        kg.setdefault(p.region, {}).setdefault(p.material, 0.0)
        kg[p.region][p.material] += p.kg
    regs = []
    for rid, meta in REGIONS.items():
        area = AREAS[rid]
        cap = sum(m * SPECIFIC_HEAT[mat] for mat, m in kg[rid].items()) / area
        regs.append({"id": rid, "title": meta["title"], "kind": "surface", "model": "passive", "material": meta["material"], "areaM2": area, "characteristicLengthM": meta["L"], "geometry": meta["geometry"], "skyViewFactor": meta["sky"], "layers": [], "heatCapacityJM2K": round(cap), "source": "authored-estimate", "reference": meta["ref"]})
    env = {"airTempC": 28, "meanRadiantTempC": 30, "skyTempC": 14, "groundTempC": 36, "relativeHumidity": 0.45, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.15, "pressurePa": 101325}
    return {"environment": env, "referenceEnvironment": "summer-hot-sun", "operating": [], "passengers": [], "regions": regs, "emitters": [], "assumptions": THERMAL_ASSUMPTIONS}


def main():
    """🚀️ Builds and writes the document."""
    per = {s: PARTS[s]() for s in SCALES}
    masses(per[50])
    lo, hi = extent(per[50])
    total = sum(b["kg"] for b in RIG.bones.values())
    reps, vols = {}, {}
    for s in SCALES:
        lo_, hi_ = RANGES[s]
        reps[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": lo_, "maxDenominator": hi_}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": drawings(per[s], s), "decisions": REP_DECISIONS[s]}
        vols[str(s)] = volume(per[s], s)
    notes = t("Nothing is measured: dimensions are catalogue-typical estimates of the type, material data are literature values. Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Nichts ist gemessen: Maße sind katalogtypische Schätzungen des Typs, Stoffwerte sind Literaturwerte. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")
    asset = {
        "id": "used-insect-hotel", "category": "objects", "title": TITLE, "summary": SUMMARY, "tags": TAGS,
        "provenance": {"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": notes},
        "dimensions": {"heightM": r6(hi[1]), "widthM": r6(hi[0] - lo[0]), "depthM": r6(hi[2] - lo[2]), "massKg": round(total, 1)},
        "materials": MATERIALS,
        "rig": {"kind": "structural", "root": "ground", "bones": RIG.json()},
        "anchors": anchors(),
        "representations": reps,
        "symbols": symbol(),
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(per[50]),
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [], "assumptions": STRUCTURE_ASSUMPTIONS, "clinical": False},
        "volumes": vols,
        "presentation": {"defaultPose": "in-service", "defaultClip": "sunny-morning", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print("[DEBUG] extent", [round(x, 4) for x in lo], [round(x, 4) for x in hi], "mass", round(total, 1))
    print("[DEBUG] bone masses", {k: round(b["kg"], 2) for k, b in RIG.bones.items() if b["kg"]})
    est = {}
    for p in per[50]:
        est[p.region] = est.get(p.region, 0.0) + p.area()
    print("[DEBUG] part-sum areas", {k: round(v, 2) for k, v in est.items()})
    for s in SCALES:
        v = vols[str(s)]
        print("[DEBUG] scale", s, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]))


if __name__ == "__main__":
    main()
