"""🍂️ Writes the asset document of the used three-bay compost bin row (`🔣️.json` next to this file) from hand-chosen numbers.

Run `python3 author-used-compost-bins.py`. Every part is stated once per scale in world metres (x ahead, y up, z to the left) on its bone;
the body solid, the side elevation, the front elevation and the plan of that scale are written from these numbers, so the three views and
the 3D model of a scale agree. Each scale has its own hand-written parts list (`parts_50`, `parts_100`, `parts_200`, `parts_500`) and its
own traces of use (`traces_*`). Texts live in `author_text.py`. See `../../reports/used-compost-bins.md` for the reference table.
"""
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from author_text import ANCHOR_TEXT, BONE_TEXT, CLIP_TEXT, HATCH_TEXT, LOAD_TEXT, MATERIALS, OPERATING, POSE_TEXT, REFERENCES, REGIONS, REP_DECISIONS, SECTION_TEXT, STRUCTURE_ASSUMPTIONS, SUMMARY, SYMBOL_TEXT, TAGS, THERMAL_ASSUMPTIONS, TITLE, VOLUME_DECISIONS, EMITTER_TEXT

SCALES = (50, 100, 200, 500)
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": None, "ground": 0.25}, 500: {"body": 0.14, "detail": None, "texture": 0.1, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
MASS_R = {50: 0.012, 100: 0.014, 200: 0.016, 500: 0.038}
REAR_MARK_Y = {50: 0.43, 100: 0.5175, 200: 0.375, 500: 0.5}

ZP = (-1.935, -0.645, 0.645, 1.935)
XR, XF = -0.645, 0.645
POST, POST_H = 0.09, 1.10
BAY_Z = (-1.29, 0.0, 1.29)
SLAT_T, SLAT_H = 0.024, 0.12
BOARD_T, BOARD_H, BOARD_HALF = 0.024, 0.16, 0.595
BOARD_X0, BOARD_X1 = 0.633, 0.657
STACK_X = 0.86
LIFT_Y = 1.26
FRONT_200, FRONT_500 = (0.627, 0.657), (0.582, 0.657)
MOVING = ("c", "d", "e", "f")
MOVING_K = {"c": 2, "d": 3, "e": 4, "f": 5}
MOVING_LAYER = {"f": 0, "e": 1, "d": 2, "c": 3}
DENSITY = {"larch-weathered": 600.0, "larch-rotten": 700.0, "larch-new": 590.0, "galv-rusted": 7850.0, "green-waste": 250.0, "compost-hot": 550.0, "compost-mature": 750.0}
SPECIFIC_HEAT = {"larch-weathered": 1600.0, "larch-rotten": 2100.0, "larch-new": 1600.0, "galv-rusted": 460.0, "green-waste": 2600.0, "compost-hot": 2900.0, "compost-mature": 2100.0}
HEAT_DEPTH = {"heap-fresh": 0.05, "heap-hot": 0.05, "heap-mature": 0.05}
SEC_POST = {"areaM2": 8.1e-3, "secondMomentM4": 5.4675e-6, "extremeFibreM": 0.045, "material": "larch-weathered", "title": SECTION_TEXT["post"]}
SEC_SLAT = {"areaM2": 2.88e-3, "secondMomentM4": 1.3824e-7, "extremeFibreM": 0.012, "material": "larch-weathered", "title": SECTION_TEXT["slat"]}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def r6(v):
    """🎯️ Rounds a number to micrometres for stable output."""
    return round(float(v) + 0.0, 6)


class Rig:
    """🦴️ A sagittal rig authored by world rest origins and world angles; the placements relative to the parents are derived."""

    def __init__(self):
        self.bones = {}
        self.order = []

    def add(self, bid, parent, x, y, z, angle, length, joint, section=None):
        """➕️ Adds a bone at the world rest origin (x, y, z) with the world angle `angle` in degrees."""
        self.bones[bid] = {"id": bid, "parent": parent, "x": x, "y": y, "z": z, "a": angle, "L": length, "joint": joint, "section": section, "kg": 0.0, "mu": 0.0, "mv": 0.0}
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
            e = {"id": bid, "parent": b["parent"], "title": BONE_TEXT(bid), "x": r6(rx), "y": r6(ry)}
            if abs(rz) > 1e-9:
                e["z"] = r6(rz)
            e.update({"angleDeg": r6(ra), "lengthM": r6(b["L"]), "joint": b["joint"]})
            if b["kg"] > 0:
                e["mass"] = {"kg": round(b["kg"], 3), "comX": r6(b["mu"] / b["kg"]), "comY": r6(b["mv"] / b["kg"]), "distribution": "point", "source": "authored-estimate", "reference": "compost-bin-typical"}
            if b["section"]:
                e["section"] = b["section"]
            out.append(e)
        return out


def pivot(letter):
    """🪃️ Lift travel and swing pivot of a removable board of bay 2: it rises in its channels to `LIFT_Y`, then turns a quarter turn about the pivot down onto the stack in front of the bay."""
    yc = BOARD_H * MOVING_K[letter] + BOARD_H / 2
    cx, cy = (BOARD_X0 + BOARD_X1) / 2, LIFT_Y
    tx, ty = STACK_X, BOARD_T / 2 + BOARD_T * MOVING_LAYER[letter]
    dx, dy = tx - cx, ty - cy
    a, b = -(dx + dy) / 2, (dx - dy) / 2
    return {"yc": yc, "lift": LIFT_Y - yc, "px": cx - a, "py": yc - b, "a": a, "b": b}


def build_rig():
    """🦴️ Ground, eight posts, four side walls, the rear wall, the fixed front boards of the three bays, four removable boards of bay 2 (lift and swing), three heaps and the stack of boards taken out of bay 3."""
    rig = Rig()
    fixed = {"type": "fixed"}
    rig.add("ground", None, 0, 0, 0, 0, 0, fixed)
    for i, z in enumerate(ZP, 1):
        rig.add(f"post-r{i}", "ground", XR, 0, z, 90, POST_H, fixed, SEC_POST)
        rig.add(f"post-f{i}", "ground", XF, 0, z, 90, POST_H, fixed, SEC_POST)
    for i, z in enumerate(ZP, 1):
        rig.add(f"wall-{i}", f"post-r{i}", -0.69, 0, z, 0, 1.38, fixed, SEC_SLAT)
    rig.add("wall-rear", "ground", -0.702, 0, 0, 0, 0.024, fixed)
    for b, z in enumerate(BAY_Z, 1):
        rig.add(f"boards-{b}", "ground", XF, 0, z, 0, 0.024, fixed)
    for letter in MOVING:
        pv = pivot(letter)
        rig.add(f"lift-2{letter}", "boards-2", XF, pv["yc"], 0, 0, 0.02, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.0})
        rig.add(f"board-2{letter}", f"lift-2{letter}", pv["px"], pv["py"], 0, 0, 0.04, {"type": "revolute", "minDeg": -90, "maxDeg": 0})
    for b, z in enumerate(BAY_Z, 1):
        rig.add(f"heap-{b}", "ground", 0, 0, z, 0, 0.05, fixed)
    rig.add("stack", "ground", STACK_X, 0, BAY_Z[2], 0, 0.05, fixed)
    return rig


RIG = build_rig()
ALL_VIEWS = ("elevation", "front", "plan")


class Part:
    """🧩️ One physical part stated in world metres on its bone: a box, a prism with its profile in the sagittal plane, or an ellipsoid."""

    def __init__(self, pid, bone, kind, geo, material, region, tone, role="body", struct=None, views=ALL_VIEWS, flags=None, hatch=None, mass=True):
        self.id, self.bone, self.kind, self.geo = pid, bone, kind, geo
        self.material, self.region, self.tone, self.role = material, region, tone, role
        self.struct, self.views, self.flags, self.hatch, self.mass = struct, set(views), flags or {}, hatch, mass

    def bounds(self):
        """📦️ World bounding box ((x0, y0, z0), (x1, y1, z1))."""
        g = self.geo
        if self.kind == "box":
            return (g["x"][0], g["y"][0], g["z"][0]), (g["x"][1], g["y"][1], g["z"][1])
        if self.kind == "ext":
            xs, ys = [p[0] for p in g["profile"]], [p[1] for p in g["profile"]]
            return (min(xs), min(ys), g["z"][0]), (max(xs), max(ys), g["z"][1])
        (cx, cy, cz), (rx, ry, rz) = g["c"], g["r"]
        return (cx - rx, cy - ry, cz - rz), (cx + rx, cy + ry, cz + rz)

    def volume(self):
        """🧮️ Volume in cubic metres."""
        g = self.geo
        if self.kind == "box":
            return (g["x"][1] - g["x"][0]) * (g["y"][1] - g["y"][0]) * (g["z"][1] - g["z"][0])
        if self.kind == "ext":
            return shoelace(g["profile"]) * (g["z"][1] - g["z"][0])
        return 4 / 3 * math.pi * g["r"][0] * g["r"][1] * g["r"][2]

    def centre(self):
        """⚖️ World centre of volume."""
        g = self.geo
        if self.kind == "ext":
            cx, cy = centroid(g["profile"])
            return (cx, cy, (g["z"][0] + g["z"][1]) / 2)
        lo, hi = self.bounds()
        return tuple((a + b) / 2 for a, b in zip(lo, hi))

    def area(self):
        """📐️ Outer area of the part alone in square metres."""
        g = self.geo
        if self.kind == "box":
            a, b, c = (g[k][1] - g[k][0] for k in "xyz")
            return 2 * (a * b + b * c + c * a)
        if self.kind == "ext":
            pr = g["profile"]
            per = sum(math.dist(pr[i], pr[(i + 1) % len(pr)]) for i in range(len(pr)))
            return per * (g["z"][1] - g["z"][0]) + 2 * shoelace(pr)
        a, b, c = g["r"]
        p = 1.6075
        return 4 * math.pi * (((a * b) ** p + (a * c) ** p + (b * c) ** p) / 3) ** (1 / p)

    def local_profile(self):
        """🔁️ The sagittal outline of the part in the frame of its bone."""
        g = self.geo
        if self.kind == "box":
            pts = [(g["x"][0], g["y"][0]), (g["x"][1], g["y"][0]), (g["x"][1], g["y"][1]), (g["x"][0], g["y"][1])]
        else:
            pts = g["profile"]
        return [RIG.local(self.bone, x, y)[:2] for x, y in pts]

    def solid(self):
        """🧊️ The body solid in the rest frame of the bone."""
        g, b = self.geo, RIG.bones[self.bone]
        s = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        if self.kind == "box":
            lo, hi = self.bounds()
            cu, cv, cw = RIG.local(self.bone, (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2)
            sx, sy, sz = (hi[i] - lo[i] for i in range(3))
            su, sv = (sy, sx) if abs(b["a"] - 90) < 1e-9 else (sx, sy)
            s.update({"kind": "box", "size": [r6(su), r6(sv), r6(sz)], "transform": {"translation": [r6(cu), r6(cv), r6(cw)]}})
        elif self.kind == "ext":
            s.update({"kind": "extrude", "profile": [[r6(u), r6(v)] for u, v in self.local_profile()], "plane": "xy", "from": r6(g["z"][0] - b["z"]), "to": r6(g["z"][1] - b["z"])})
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
            return poly(self.local_profile())
        if view == "front":
            return poly([(lo[2], lo[1]), (hi[2], lo[1]), (hi[2], hi[1]), (lo[2], hi[1])])
        return poly([(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])])

    def depth(self, view):
        """📏️ Painting key: the nearer to the viewer, the later it is painted (side from the right, front from ahead, plan from above)."""
        lo, hi = self.bounds()
        return -lo[2] if view == "elevation" else hi[0] if view == "front" else hi[1]


def shoelace(pr):
    """🔺️ Area of a simple polygon."""
    return abs(sum(pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1] for i in range(len(pr)))) / 2


def centroid(pr):
    """🎯️ Centroid of a simple polygon."""
    a = sum(pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1] for i in range(len(pr))) / 2
    cx = sum((pr[i][0] + pr[(i + 1) % len(pr)][0]) * (pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1]) for i in range(len(pr))) / (6 * a)
    cy = sum((pr[i][1] + pr[(i + 1) % len(pr)][1]) * (pr[i][0] * pr[(i + 1) % len(pr)][1] - pr[(i + 1) % len(pr)][0] * pr[i][1]) for i in range(len(pr))) / (6 * a)
    return cx, cy


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def strokes(segments):
    """〰️ Several open strokes as one path."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in seg) for seg in segments)}


def dots(centres, r):
    """⚫️ Several filled discs as one path."""
    return {"kind": "path", "d": " ".join(f"M {r6(x + r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x - r)} {r6(y)} A {r6(r)} {r6(r)} 0 1 0 {r6(x + r)} {r6(y)} Z" for x, y in centres)}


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


def box(pid, bone, x, y, z, material, region, tone, **kw):
    """📦️ A box part between world coordinates."""
    return Part(pid, bone, "box", {"x": (r6(x[0]), r6(x[1])), "y": (r6(y[0]), r6(y[1])), "z": (r6(z[0]), r6(z[1]))}, material, region, tone, **kw)


def ext(pid, bone, profile, z, material, region, tone, **kw):
    """🔻️ A prism with its world (x, y) profile swept between two world z."""
    return Part(pid, bone, "ext", {"profile": [(r6(a), r6(b)) for a, b in profile], "z": (r6(z[0]), r6(z[1]))}, material, region, tone, **kw)


def ell(pid, bone, c, r, material, region, tone, **kw):
    """🥚️ An ellipsoid part at a world centre."""
    return Part(pid, bone, "ell", {"c": tuple(r6(v) for v in c), "r": tuple(r6(v) for v in r)}, material, region, tone, **kw)


W, R, N, G = "larch-weathered", "larch-rotten", "larch-new", "galv-rusted"
T_POST, T_SLAT, T_ROT, T_NEW, T_BOARD, T_GALV, T_FRESH, T_HOT, T_MATURE = 0.55, 0.66, 0.34, 0.86, 0.6, 0.48, 0.46, 0.3, 0.2
SIDE_Z = {1: (-2.004, -1.98), 2: (-0.714, -0.69), 3: (0.69, 0.714), 4: (1.98, 2.004)}
SIDE_X1 = {1: 0.69, 2: 0.602, 3: 0.602, 4: 0.69}
BATTEN_FACES = {1: ("l",), 2: ("r", "l"), 3: ("r", "l"), 4: ("r",)}


def moving_board(letter, x0, x1, material=W, region="front-boards", tone=T_BOARD):
    """🪵️ A removable board of bay 2 in its channels, on its own swing bone."""
    k = MOVING_K[letter]
    return box(f"board-2{letter}", f"board-2{letter}", (x0, x1), (BOARD_H * k, BOARD_H * (k + 1)), (-BOARD_HALF, BOARD_HALF), material, region, tone, struct="member")


def parts_50():
    """🔍️ 1:50, smallest feature 7.5 mm: every post with its weathered top slope and ground-sleeve collar, every slat, every channel batten, every front board, the heaps with their mounds and the stack of three boards."""
    out = []
    for i, z in enumerate(ZP, 1):
        out.append(ext(f"post-r{i}", f"post-r{i}", [(-0.69, 0), (-0.60, 0), (-0.60, 1.10), (-0.69, 1.085)], (z - 0.045, z + 0.045), W, "timber-posts", T_POST, struct="member"))
        out.append(ext(f"post-f{i}", f"post-f{i}", [(0.60, 0), (0.69, 0), (0.69, 1.085), (0.60, 1.10)], (z - 0.045, z + 0.045), W, "timber-posts", T_POST, struct="member"))
        for side, x in (("r", XR), ("f", XF)):
            out.append(box(f"sleeve-{side}{i}", f"post-{side}{i}", (x - 0.048, x + 0.048), (0, 0.15), (z - 0.048, z + 0.048), G, "sleeves", T_GALV, struct="joint"))
        for face in BATTEN_FACES[i]:
            z0, z1 = (z + 0.045, z + 0.075) if face == "l" else (z - 0.075, z - 0.045)
            out.append(box(f"batten-f{i}-{face}-rear", f"post-f{i}", (0.602, 0.632), (0, 1.0), (z0, z1), W, "timber-posts", T_POST, struct="joint", views=("front", "plan", "elevation")))
            out.append(box(f"batten-f{i}-{face}-front", f"post-f{i}", (0.658, 0.688), (0, 1.0), (z0, z1), W, "timber-posts", T_POST, struct="joint"))
    for i in (1, 2, 3, 4):
        for k in range(6):
            if i == 1 and k == 3:
                continue
            y0 = r6(0.04 + 0.165 * k)
            mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (N, "timber-new", T_NEW) if (i, k) == (1, 4) else (W, "timber-slats", T_SLAT)
            out.append(box(f"wall-{i}-slat-{k + 1}", f"wall-{i}", (-0.69, SIDE_X1[i]), (y0, y0 + (0.105 if k == 0 else SLAT_H)), SIDE_Z[i], mat, reg, tone, struct="member", views=ALL_VIEWS if k == 5 or (i, k) == (1, 2) else ("elevation", "front")))
    for k in range(6):
        y0 = r6(0.04 + 0.165 * k)
        mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (W, "timber-slats", T_SLAT)
        out.append(box(f"rear-slat-{k + 1}", "wall-rear", (-0.714, -0.69), (y0, y0 + (0.105 if k == 0 else SLAT_H)), (-2.004, 2.004), mat, reg, tone, struct="member", views=ALL_VIEWS if k == 5 else ("elevation", "front")))
    for b, zc in enumerate(BAY_Z, 1):
        for k, letter in enumerate("abcdef"):
            if (b == 3 and k > 2) or (b == 2 and k > 1):
                continue
            mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (N, "timber-new", T_NEW) if (b, k) == (1, 3) else (W, "front-boards", T_BOARD)
            out.append(box(f"board-{b}{letter}", f"boards-{b}", (BOARD_X0, BOARD_X1), (r6(BOARD_H * k), r6(BOARD_H * (k + 1))), (zc - BOARD_HALF, zc + BOARD_HALF), mat, reg, tone, struct="member"))
    for letter in MOVING:
        out.append(moving_board(letter, BOARD_X0, BOARD_X1))
    out.append(box("heap-1-base", "heap-1", (-0.69, 0.633), (0, 0.80), (-1.98, -0.714), "green-waste", "heap-fresh", T_FRESH, hatch="litter"))
    out.append(ell("heap-1-mound", "heap-1", (-0.03, 0.80, -1.347), (0.60, 0.30, 0.58), "green-waste", "heap-fresh", T_FRESH, hatch="litter"))
    out.append(ell("heap-1-clippings", "heap-1", (-0.36, 0.86, -1.66), (0.22, 0.16, 0.20), "green-waste", "heap-fresh", T_FRESH + 0.06))
    out.append(ell("heap-1-leaves", "heap-1", (0.30, 0.84, -1.04), (0.20, 0.13, 0.22), "green-waste", "heap-fresh", T_FRESH - 0.06))
    out.append(box("heap-2-base", "heap-2", (-0.69, 0.633), (0, 0.74), (-0.69, 0.69), "compost-hot", "heap-hot", T_HOT, hatch="crumb"))
    out.append(ell("heap-2-mound", "heap-2", (-0.03, 0.74, 0.0), (0.60, 0.20, 0.64), "compost-hot", "heap-hot", T_HOT, hatch="crumb"))
    out.append(ext("heap-3-rest", "heap-3", [(-0.69, 0), (0.633, 0), (0.633, 0.28), (0.35, 0.36), (-0.10, 0.44), (-0.50, 0.60), (-0.69, 0.62)], (0.714, 1.98), "compost-mature", "heap-mature", T_MATURE, hatch="humus"))
    for n, (dx, dz) in enumerate(((0.0, 0.0), (0.02, 0.03), (-0.015, -0.02)), 1):
        out.append(box(f"stack-board-{n}", "stack", (STACK_X - 0.08 + dx, STACK_X + 0.08 + dx), (r6(0.024 * (n - 1)), r6(0.024 * n)), (1.29 - BOARD_HALF + dz, 1.29 + BOARD_HALF + dz), W if n > 1 else R, "front-boards" if n > 1 else "timber-rotten", T_BOARD if n > 1 else T_ROT))
    return out


def parts_100():
    """🔎️ 1:100, smallest feature 15 mm: square posts with sleeves, each channel one block, five typified slats per wall (125 mm with 87.5 mm gaps), one panel per bay front, the four removable boards, two-part heaps, the stack as one block."""
    out = []
    for i, z in enumerate(ZP, 1):
        for side, x in (("r", XR), ("f", XF)):
            out.append(box(f"post-{side}{i}", f"post-{side}{i}", (x - 0.045, x + 0.045), (0, 1.10), (z - 0.045, z + 0.045), W, "timber-posts", T_POST, struct="member"))
            out.append(box(f"sleeve-{side}{i}", f"post-{side}{i}", (x - 0.048, x + 0.048), (0, 0.15), (z - 0.048, z + 0.048), G, "sleeves", T_GALV, struct="joint"))
        for face in BATTEN_FACES[i]:
            z0, z1 = (z + 0.045, z + 0.075) if face == "l" else (z - 0.075, z - 0.045)
            out.append(box(f"channel-f{i}-{face}", f"post-f{i}", (0.602, 0.688), (0, 1.0), (z0, z1), W, "timber-posts", T_POST, struct="joint"))
    for i in (1, 2, 3, 4):
        for k in range(5):
            if i == 1 and k == 3:
                continue
            y0 = r6(0.03 + 0.2125 * k)
            mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (N, "timber-new", T_NEW) if (i, k) == (1, 4) else (W, "timber-slats", T_SLAT)
            out.append(box(f"wall-{i}-slat-{k + 1}", f"wall-{i}", (-0.69, SIDE_X1[i]), (y0, y0 + 0.125), SIDE_Z[i], mat, reg, tone, struct="member", views=ALL_VIEWS if k == 4 or (i, k) == (1, 2) else ("elevation", "front")))
    for k in range(5):
        y0 = r6(0.03 + 0.2125 * k)
        mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (W, "timber-slats", T_SLAT)
        out.append(box(f"rear-slat-{k + 1}", "wall-rear", (-0.714, -0.69), (y0, y0 + 0.125), (-2.004, 2.004), mat, reg, tone, struct="member", views=ALL_VIEWS if k == 4 else ("elevation", "front")))
    for b, zc, top in ((1, BAY_Z[0], 0.96), (2, BAY_Z[1], 0.32), (3, BAY_Z[2], 0.48)):
        out.append(box(f"board-{b}a", f"boards-{b}", (BOARD_X0, BOARD_X1), (0, 0.16), (zc - BOARD_HALF, zc + BOARD_HALF), R, "timber-rotten", T_ROT, struct="member"))
        if b == 1:
            out.append(box("panel-1-low", "boards-1", (BOARD_X0, BOARD_X1), (0.16, 0.48), (zc - BOARD_HALF, zc + BOARD_HALF), W, "front-boards", T_BOARD, struct="member"))
            out.append(box("board-1d", "boards-1", (BOARD_X0, BOARD_X1), (0.48, 0.64), (zc - BOARD_HALF, zc + BOARD_HALF), N, "timber-new", T_NEW, struct="member"))
            out.append(box("panel-1-top", "boards-1", (BOARD_X0, BOARD_X1), (0.64, 0.96), (zc - BOARD_HALF, zc + BOARD_HALF), W, "front-boards", T_BOARD, struct="member"))
        else:
            out.append(box(f"panel-{b}", f"boards-{b}", (BOARD_X0, BOARD_X1), (0.16, top), (zc - BOARD_HALF, zc + BOARD_HALF), W, "front-boards", T_BOARD, struct="member"))
    for letter in MOVING:
        out.append(moving_board(letter, BOARD_X0, BOARD_X1))
    out.append(box("heap-1-base", "heap-1", (-0.69, 0.633), (0, 0.80), (-1.98, -0.714), "green-waste", "heap-fresh", T_FRESH, hatch="litter"))
    out.append(ell("heap-1-mound", "heap-1", (-0.05, 0.80, -1.36), (0.62, 0.30, 0.60), "green-waste", "heap-fresh", T_FRESH, hatch="litter"))
    out.append(box("heap-2-base", "heap-2", (-0.69, 0.633), (0, 0.74), (-0.69, 0.69), "compost-hot", "heap-hot", T_HOT, hatch="crumb"))
    out.append(ell("heap-2-mound", "heap-2", (-0.03, 0.74, 0.0), (0.60, 0.20, 0.64), "compost-hot", "heap-hot", T_HOT, hatch="crumb"))
    out.append(ext("heap-3-rest", "heap-3", [(-0.69, 0), (0.633, 0), (0.633, 0.28), (-0.10, 0.44), (-0.69, 0.62)], (0.714, 1.98), "compost-mature", "heap-mature", T_MATURE, hatch="humus"))
    out.append(box("stack-block", "stack", (STACK_X - 0.09, STACK_X + 0.09), (0, 0.072), (1.29 - 0.61, 1.29 + 0.61), W, "front-boards", T_BOARD))
    return out


def parts_200():
    """🗺️ 1:200, smallest feature 30 mm: posts taking in their channels, sleeves as foot blocks, four typified slats per wall (150 mm with 120 mm gaps, 30 mm thick), fronts as panels reaching the posts, heaps as one base and one low mound each."""
    out = []
    for i, z in enumerate(ZP, 1):
        for side, x in (("r", XR), ("f", XF)):
            out.append(box(f"post-{side}{i}", f"post-{side}{i}", (x - 0.045, x + 0.045), (0, 1.10), (z - 0.045, z + 0.045), W, "timber-posts", T_POST, struct="member"))
            out.append(box(f"sleeve-{side}{i}", f"post-{side}{i}", (x - 0.05, x + 0.05), (0, 0.15), (z - 0.05, z + 0.05), G, "sleeves", T_GALV, struct="joint"))
    side_z = {1: (-2.01, -1.98), 2: (-0.72, -0.69), 3: (0.69, 0.72), 4: (1.98, 2.01)}
    for i in (1, 2, 3, 4):
        for k in range(4):
            if i == 1 and k == 2:
                continue
            y0 = r6(0.03 + 0.27 * k)
            mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (N, "timber-new", T_NEW) if (i, k) == (1, 3) else (W, "timber-slats", T_SLAT)
            out.append(box(f"wall-{i}-slat-{k + 1}", f"wall-{i}", (-0.69, 0.69 if i in (1, 4) else 0.60), (y0, y0 + 0.15), side_z[i], mat, reg, tone, struct="member", views=ALL_VIEWS if k == 3 or (i, k) == (1, 1) else ("elevation", "front")))
    for k in range(4):
        y0 = r6(0.03 + 0.27 * k)
        mat, reg, tone = (R, "timber-rotten", T_ROT) if k == 0 else (W, "timber-slats", T_SLAT)
        out.append(box(f"rear-slat-{k + 1}", "wall-rear", (-0.72, -0.69), (y0, y0 + 0.15), (-2.01, 2.01), mat, reg, tone, struct="member", views=ALL_VIEWS if k == 3 else ("elevation", "front")))
    for b, zc, top in ((1, BAY_Z[0], 0.96), (2, BAY_Z[1], 0.32), (3, BAY_Z[2], 0.48)):
        xx = FRONT_200 if b == 2 else (0.63, 0.66)
        out.append(box(f"board-{b}a", f"boards-{b}", xx, (0, 0.16), (zc - 0.60, zc + 0.60), R, "timber-rotten", T_ROT, struct="member"))
        out.append(box(f"panel-{b}", f"boards-{b}", xx, (0.16, top), (zc - 0.60, zc + 0.60), W, "front-boards", T_BOARD, struct="member"))
    for letter in MOVING:
        k = MOVING_K[letter]
        out.append(box(f"board-2{letter}", f"board-2{letter}", FRONT_200, (BOARD_H * k, BOARD_H * (k + 1)), (-0.60, 0.60), W, "front-boards", T_BOARD, struct="member"))
    out.append(box("heap-1-base", "heap-1", (-0.69, 0.63), (0, 0.82), (-1.98, -0.72), "green-waste", "heap-fresh", T_FRESH))
    out.append(ell("heap-1-mound", "heap-1", (-0.03, 0.82, -1.35), (0.60, 0.28, 0.60), "green-waste", "heap-fresh", T_FRESH))
    out.append(box("heap-2-base", "heap-2", (-0.69, FRONT_200[0]), (0, 0.76), (-0.69, 0.69), "compost-hot", "heap-hot", T_HOT))
    out.append(ell("heap-2-mound", "heap-2", (-0.03, 0.76, 0.0), (0.58, 0.18, 0.62), "compost-hot", "heap-hot", T_HOT))
    out.append(ext("heap-3-rest", "heap-3", [(-0.69, 0), (0.63, 0), (0.63, 0.30), (-0.69, 0.62)], (0.72, 1.98), "compost-mature", "heap-mature", T_MATURE))
    out.append(box("stack-block", "stack", (STACK_X - 0.09, STACK_X + 0.09), (0, 0.072), (1.29 - 0.60, 1.29 + 0.60), W, "front-boards", T_BOARD))
    return out


def parts_500():
    """🛰️ 1:500, smallest feature 75 mm: posts on sleeve feet, every wall one closed 75 mm slab in bands of rot, grey and fresh timber, fronts as 75 mm panels, heaps as plain masses, the stack widened to 75 mm."""
    out = []
    for i, z in enumerate(ZP, 1):
        for side, x in (("r", XR), ("f", XF)):
            out.append(box(f"post-{side}{i}", f"post-{side}{i}", (x - 0.045, x + 0.045), (0.15, 1.10), (z - 0.045, z + 0.045), W, "timber-posts", T_POST, struct="member"))
            out.append(box(f"sleeve-{side}{i}", f"post-{side}{i}", (x - 0.045, x + 0.045), (0, 0.15), (z - 0.045, z + 0.045), G, "sleeves", T_GALV, struct="joint"))
    for i, z in enumerate(ZP, 1):
        zz = {1: (-2.004, -1.929), 2: (z - 0.0375, z + 0.0375), 3: (z - 0.0375, z + 0.0375), 4: (1.929, 2.004)}[i]
        out.append(box(f"wall-{i}-rot", f"wall-{i}", (-0.60, 0.60), (0, 0.16), zz, R, "timber-rotten", T_ROT, struct="member", views=("elevation", "front")))
        if i == 1:
            out.append(box("wall-1-low", "wall-1", (-0.60, 0.60), (0.16, 0.84), zz, W, "timber-slats", T_SLAT, struct="member", views=("elevation", "front")))
            out.append(box("wall-1-new", "wall-1", (-0.60, 0.60), (0.84, 1.0), zz, N, "timber-new", T_NEW, struct="member"))
        else:
            out.append(box(f"wall-{i}-field", f"wall-{i}", (-0.60, 0.60), (0.16, 1.0), zz, W, "timber-slats", T_SLAT, struct="member"))
    out.append(box("rear-rot", "wall-rear", (-0.714, -0.639), (0, 0.16), (-2.004, 2.004), R, "timber-rotten", T_ROT, struct="member", views=("elevation", "front")))
    out.append(box("rear-field", "wall-rear", (-0.714, -0.639), (0.16, 1.0), (-2.004, 2.004), W, "timber-slats", T_SLAT, struct="member"))
    for b, zc, top in ((1, BAY_Z[0], 0.96), (2, BAY_Z[1], 0.32), (3, BAY_Z[2], 0.48)):
        out.append(box(f"panel-{b}", f"boards-{b}", FRONT_500 if b == 2 else (0.6075, 0.6825), (0, top), (zc - 0.60, zc + 0.60), W, "front-boards", T_BOARD, struct="member"))
    for letter in MOVING:
        k = MOVING_K[letter]
        out.append(box(f"board-2{letter}", f"board-2{letter}", FRONT_500, (BOARD_H * k, BOARD_H * (k + 1)), (-0.60, 0.60), W, "front-boards", T_BOARD, struct="member"))
    out.append(box("heap-1-base", "heap-1", (-0.6075, 0.6075), (0, 0.85), (-1.8975, -0.6825), "green-waste", "heap-fresh", T_FRESH))
    out.append(ell("heap-1-mound", "heap-1", (0.0, 0.85, -1.29), (0.55, 0.25, 0.55), "green-waste", "heap-fresh", T_FRESH))
    out.append(box("heap-2-base", "heap-2", (-0.6075, FRONT_500[0]), (0, 0.90), (-0.6075, 0.6075), "compost-hot", "heap-hot", T_HOT))
    out.append(box("heap-3-rest", "heap-3", (-0.6075, 0.6075), (0, 0.45), (0.6825, 1.8975), "compost-mature", "heap-mature", T_MATURE))
    out.append(box("stack-block", "stack", (STACK_X - 0.09, STACK_X + 0.09), (0, 0.075), (1.29 - 0.60, 1.29 + 0.60), W, "front-boards", T_BOARD, views=("elevation", "plan")))
    return out


PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}
TZ = 9.0


def wl(i, x, y):
    """📍️ A world point of the side elevation in the frame of side wall i."""
    return RIG.local(f"wall-{i}", x, y)[:2]


def traces_50():
    """🩹️ 1:50 traces of use below the 3D feature: screw heads, rot fringes, drying checks, the butt joint of the rear slats, algae on the rear post tops, twigs and stalks on the fresh heap, a fork mark in the hot heap, chalk bay marks."""
    e, f, p = [], [], []
    ys = [0.04 + 0.165 * k for k in range(6)]
    heads = []
    for k, y0 in enumerate(ys):
        if k == 3:
            continue
        h = 0.105 if k == 0 else SLAT_H
        for x in (XR, XF):
            heads += [wl(1, x - 0.02, y0 + h * 0.3), wl(1, x + 0.02, y0 + h * 0.7)]
    e.append(shape("screws-wall-1", "wall-1", "detail", TZ, True, 0.2, dots(heads, 0.005), "timber-slats"))
    e.append(shape("rot-fringe-wall-1", "wall-1", "texture", TZ, False, 0.2, strokes([[wl(1, -0.66, 0.062), wl(1, -0.52, 0.05), wl(1, -0.40, 0.066), wl(1, -0.22, 0.052), wl(1, -0.05, 0.068)], [wl(1, 0.12, 0.055), wl(1, 0.30, 0.07), wl(1, 0.47, 0.052), wl(1, 0.64, 0.064)]]), "timber-rotten"))
    e.append(shape("checks-wall-1", "wall-1", "texture", TZ, False, 0.35, strokes([[wl(1, -0.45, 0.275), wl(1, -0.12, 0.281)], [wl(1, 0.18, 0.43), wl(1, 0.52, 0.437)], [wl(1, -0.30, 0.93), wl(1, 0.10, 0.925)], [wl(1, -0.58, 0.76), wl(1, -0.25, 0.766)]]), "timber-slats"))
    e.append(shape("broken-stub-wall-1", "wall-1", "detail", TZ, False, 0.3, strokes([[wl(1, -0.60, 0.56), wl(1, -0.612, 0.60), wl(1, -0.60, 0.64)], [wl(1, 0.60, 0.555), wl(1, 0.611, 0.59), wl(1, 0.60, 0.645)]]), "timber-posts"))
    e.append(shape("sleeve-rust-r1", "post-r1", "texture", TZ, False, 0.25, strokes([[(0.15, -0.03), (0.07, -0.026)], [(0.15, 0.02), (0.09, 0.024)]]), "sleeves"))
    e.append(shape("sleeve-rust-f1", "post-f1", "texture", TZ, False, 0.25, strokes([[(0.15, -0.025), (0.08, -0.02)], [(0.15, 0.03), (0.10, 0.027)]]), "sleeves"))
    e.append(shape("algae-r1", "post-r1", "texture", TZ, False, 0.3, strokes([[(1.02, 0.04), (1.08, 0.038)], [(1.00, 0.025), (1.07, 0.02)]]), "timber-posts"))
    z0, z1 = BAY_Z[0] - BOARD_HALF, BAY_Z[0] + BOARD_HALF
    f.append(shape("board-joints-1", "boards-1", "texture", TZ, False, 0.3, strokes([[(z0, 0.16 * k), (z1, 0.16 * k)] for k in range(1, 6)]), "front-boards"))
    f.append(shape("board-joints-2", "boards-2", "texture", TZ, False, 0.3, strokes([[(-BOARD_HALF, 0.16), (BOARD_HALF, 0.16)]]), "front-boards"))
    f.append(shape("board-joints-3", "boards-3", "texture", TZ, False, 0.3, strokes([[(BAY_Z[2] - BOARD_HALF, 0.16 * k), (BAY_Z[2] + BOARD_HALF, 0.16 * k)] for k in (1, 2)]), "front-boards"))
    f.append(shape("rot-fringe-1", "boards-1", "texture", TZ, False, 0.2, strokes([[(z0 + 0.05, 0.03), (z0 + 0.22, 0.05), (z0 + 0.4, 0.028), (z0 + 0.61, 0.055), (z0 + 0.83, 0.03), (z0 + 1.05, 0.048)]]), "timber-rotten"))
    f.append(shape("rot-fringe-2", "boards-2", "texture", TZ, False, 0.2, strokes([[(-0.52, 0.045), (-0.3, 0.03), (-0.08, 0.052), (0.17, 0.028), (0.4, 0.05), (0.55, 0.035)]]), "timber-rotten"))
    f.append(shape("rot-fringe-3", "boards-3", "texture", TZ, False, 0.2, strokes([[(0.76, 0.03), (0.98, 0.052), (1.2, 0.03), (1.45, 0.05), (1.7, 0.032), (1.84, 0.046)]]), "timber-rotten"))
    f.append(shape("chalk-mark-1", "boards-1", "detail", TZ, False, 0.92, strokes([[(-1.31, 0.70), (-1.29, 0.82)], [(-1.35, 0.73), (-1.31, 0.70)]]), "front-boards"))
    f.append(shape("chalk-mark-3", "boards-3", "detail", TZ, False, 0.92, strokes([[(1.25, 0.25), (1.29, 0.21), (1.33, 0.25)], [(1.29, 0.21), (1.29, 0.36)]]), "front-boards"))
    f.append(shape("knots-1", "boards-1", "detail", TZ, True, 0.25, dots([(-1.62, 0.25), (-0.95, 0.72), (-1.48, 0.88)], 0.007), "front-boards"))
    for i, z in enumerate(ZP, 1):
        f.append(shape(f"sleeve-bolt-f{i}", f"post-f{i}", "detail", TZ, True, 0.2, dots([(z, 0.045), (z, 0.11)], 0.006), "sleeves"))
    f.append(shape("twigs-front", "heap-1", "texture", TZ, False, 0.25, strokes([[(-1.62, 0.99), (-1.40, 1.07)], [(-1.25, 1.08), (-1.02, 1.0)], [(-1.52, 1.05), (-1.33, 1.02)]]), "heap-fresh"))
    p.append(shape("twigs-plan", "heap-1", "texture", TZ, False, 0.25, strokes([[(-0.35, -1.60), (-0.05, -1.22)], [(0.05, -1.55), (0.32, -1.25)], [(-0.22, -1.10), (0.18, -1.02)], [(-0.10, -1.75), (0.22, -1.82)], [(0.28, -1.48), (0.45, -1.70)]]), "heap-fresh"))
    p.append(shape("fork-marks-plan", "heap-2", "texture", TZ, False, 0.55, strokes([[(-0.25, -0.20), (-0.25, 0.06)], [(-0.19, -0.20), (-0.19, 0.06)], [(-0.13, -0.20), (-0.13, 0.06)], [(-0.07, -0.20), (-0.07, 0.06)]]), "heap-hot"))
    p.append(shape("spade-cut-plan", "heap-3", "texture", TZ, False, 0.5, strokes([[(0.36, 0.80), (0.33, 1.15), (0.37, 1.55), (0.34, 1.90)]]), "heap-mature"))
    p.append(shape("rear-butt-joint", "wall-rear", "detail", TZ, False, 0.25, strokes([[(-0.714, 0.645), (-0.69, 0.645)]]), "timber-slats"))
    return {"elevation": e, "front": f, "plan": p}


def traces_100():
    """🩹️ 1:100 traces: the rot fringe of the foot slats, the joints of the merged front panels, the stumps of the broken slat, twigs on the fresh heap."""
    e, f, p = [], [], []
    e.append(shape("rot-fringe-wall-1", "wall-1", "texture", TZ, False, 0.2, strokes([[wl(1, -0.62, 0.06), wl(1, -0.30, 0.075), wl(1, 0.0, 0.058), wl(1, 0.35, 0.078), wl(1, 0.62, 0.06)]]), "timber-rotten"))
    e.append(shape("broken-stub-wall-1", "wall-1", "detail", TZ, False, 0.3, strokes([[wl(1, -0.60, 0.69), wl(1, -0.615, 0.73), wl(1, -0.60, 0.77)], [wl(1, 0.60, 0.685), wl(1, 0.614, 0.72), wl(1, 0.60, 0.775)]]), "timber-posts"))
    z0, z1 = BAY_Z[0] - BOARD_HALF, BAY_Z[0] + BOARD_HALF
    f.append(shape("board-joints-1", "boards-1", "texture", TZ, False, 0.3, strokes([[(z0, 0.32), (z1, 0.32)], [(z0, 0.80), (z1, 0.80)]]), "front-boards"))
    f.append(shape("board-joints-3", "boards-3", "texture", TZ, False, 0.3, strokes([[(BAY_Z[2] - BOARD_HALF, 0.32), (BAY_Z[2] + BOARD_HALF, 0.32)]]), "front-boards"))
    f.append(shape("twigs-front", "heap-1", "texture", TZ, False, 0.25, strokes([[(-1.62, 0.99), (-1.40, 1.07)], [(-1.25, 1.08), (-1.02, 1.0)]]), "heap-fresh"))
    p.append(shape("twigs-plan", "heap-1", "texture", TZ, False, 0.25, strokes([[(-0.35, -1.60), (-0.05, -1.22)], [(0.05, -1.55), (0.32, -1.25)], [(-0.22, -1.10), (0.18, -1.02)]]), "heap-fresh"))
    p.append(shape("spade-cut-plan", "heap-3", "texture", TZ, False, 0.5, strokes([[(0.36, 0.80), (0.34, 1.35), (0.36, 1.90)]]), "heap-mature"))
    return {"elevation": e, "front": f, "plan": p}


def traces_200():
    """🩹️ 1:200 traces: one joint line across the full front panel and one twig stroke on the fresh heap."""
    f = [shape("board-joints-1", "boards-1", "texture", TZ, False, 0.3, strokes([[(BAY_Z[0] - 0.60, 0.48), (BAY_Z[0] + 0.60, 0.48)]]), "front-boards")]
    p = [shape("twigs-plan", "heap-1", "texture", TZ, False, 0.25, strokes([[(-0.30, -1.60), (0.25, -1.05)]]), "heap-fresh")]
    return {"elevation": [], "front": f, "plan": p}


def traces_500():
    """🩹️ 1:500: no traces below the feature are drawn; rot, fresh timber and the three composts read by tone."""
    return {"elevation": [], "front": [], "plan": []}


TRACES = {50: traces_50, 100: traces_100, 200: traces_200, 500: traces_500}
HATCHES = {
    50: [{"id": "litter", "title": HATCH_TEXT["litter"], "pattern": "stipple", "angleDeg": 0, "spacingMm": 1.1, "penMm": 0.13}, {"id": "crumb", "title": HATCH_TEXT["crumb"], "pattern": "dots", "angleDeg": 30, "spacingMm": 0.8, "penMm": 0.13}, {"id": "humus", "title": HATCH_TEXT["humus"], "pattern": "cross", "angleDeg": 45, "spacingMm": 0.7, "penMm": 0.1}],
    100: [{"id": "litter", "title": HATCH_TEXT["litter"], "pattern": "stipple", "angleDeg": 0, "spacingMm": 1.0, "penMm": 0.1}, {"id": "crumb", "title": HATCH_TEXT["crumb"], "pattern": "dots", "angleDeg": 30, "spacingMm": 0.8, "penMm": 0.1}, {"id": "humus", "title": HATCH_TEXT["humus"], "pattern": "cross", "angleDeg": 45, "spacingMm": 0.8, "penMm": 0.1}],
    200: [], 500: [],
}


def drawings(parts, s):
    """🗺️ Elevation, front and plan of scale 1:s: every part as a closed filled shape in its depth order, the removable boards as extruded solids on their swing bones, the ground lines and the traces of use."""
    views = {"elevation": [], "front": [], "plan": []}
    for p in parts:
        role = "body" if p.role == "body" or s == 500 else p.role
        for v in ALL_VIEWS:
            if v not in p.views:
                continue
            extra = {"hatch": p.hatch} if p.hatch and (v == "plan" or p.kind == "ell") and s <= 100 else {}
            if p.bone.startswith("board-2") and v != "elevation":
                lo, hi = p.bounds()
                extra["solid"] = {"kind": "extruded", "sweep": "w", "z0": lo[2], "z1": hi[2]}
                geo = poly(p.local_profile())
            else:
                geo = p.geometry(v)
            views[v].append(shape(p.id, p.bone, role, 5 + p.depth(v), True, p.tone, geo, p.region, p.material, **extra))
    views["elevation"].append(shape("ground-line", "heap-2", "ground", 0.1, False, 0.5, poly([(-1.1, 0), (1.35, 0)], False)))
    views["front"].append(shape("ground-line", "heap-2", "ground", 0.1, False, 0.5, poly([(-2.4, 0), (2.4, 0)], False)))
    for v, items in TRACES[s]().items():
        views[v] += items
    return views


def emitter_solid(s):
    """♨️ The outlet patch of the vapour plume: a shallow cap on the crown of the hot heap, slightly proud of it."""
    top = {50: 0.94, 100: 0.94, 200: 0.94, 500: 0.90}[s]
    ry = {50: 0.012, 100: 0.02, 200: 0.03, 500: 0.04}[s]
    return {"id": "steam-outlet", "kind": "ellipsoid", "bone": "heap-2", "material": "compost-hot", "role": "detail", "tone": 0.4, "radii": [0.22, ry, 0.22], "transform": {"translation": [-0.03 if s < 500 else 0.0, r6(top - ry * 0.4), 0]}, "region": "heap-hot", "tags": ["steam"]}


def volume(parts, s):
    """🧊️ The authored volume of scale 1:s: body solids, thermal references with the plume outlet, the structure of posts, slats, boards and channel battens with a mass marker per loaded bone."""
    body = [p.solid() for p in parts]
    thermal = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts] + [emitter_solid(s)]
    structure = [{"id": f"{'m' if p.struct == 'member' else 'j'}-{p.id}", "of": p.id, "member": p.bone, "part": p.struct} for p in parts if p.struct]
    for bid in RIG.order:
        b = RIG.bones[bid]
        if b["kg"] > 0:
            mr = MASS_R[s]
            structure.append({"id": f"mass-{bid}", "kind": "ellipsoid", "bone": bid, "material": "larch-weathered", "role": "detail", "tone": 0.3, "radii": [mr, mr, mr], "transform": {"translation": [r6(b["mu"] / b["kg"]), r6(REAR_MARK_Y[s] if bid == "wall-rear" else b["mv"] / b["kg"]), 0]}, "member": bid, "part": "mass"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


def masses(parts):
    """⚖️ Bone masses and centres from the 1:50 parts (volume times density)."""
    for p in parts:
        kg = p.volume() * DENSITY[p.material]
        if p.kind == "ell" and p.id.startswith("heap"):
            kg *= 0.5
        if p.material == "galv-rusted":
            kg = 0.86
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


AREAS = {}


def anchors():
    """📍️ Post feet in their ground sleeves, the heaps and stacks on the soil, the plume outlet, and the points where pressure, hands, fork and barrow act."""
    out = []
    for i in (1, 2, 3, 4):
        for side in ("r", "f"):
            out.append({"id": f"foot-{side}{i}", "bone": f"post-{side}{i}", "x": 0, "y": 0, "kind": "contact", "title": ANCHOR_TEXT["foot"](side, i), "support": "fixed", "normalDeg": 90, "footprintLengthM": 0.09, "footprintWidthM": 0.09, "frictionCoefficient": 0.6})
            out.append({"id": f"press-{side}{i}", "bone": f"post-{side}{i}", "x": 0.32, "y": 0, "kind": "load", "title": ANCHOR_TEXT["press"](side, i)})
    for b in (1, 2, 3):
        out.append({"id": f"heap-{b}-base", "bone": f"heap-{b}", "x": 0, "y": 0, "kind": "contact", "title": ANCHOR_TEXT["heap"](b), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.3, "footprintWidthM": 1.25, "frictionCoefficient": 0.6})
    out.append({"id": "stack-base", "bone": "stack", "x": 0, "y": 0, "kind": "contact", "title": ANCHOR_TEXT["stack"], "support": "contact", "normalDeg": 90, "footprintLengthM": 0.16, "footprintWidthM": 1.19, "frictionCoefficient": 0.5})
    pv = pivot("f")
    out.append({"id": "laid-board-base", "bone": "board-2f", "x": r6(pv["a"] + BOARD_T / 2), "y": r6(pv["b"]), "kind": "contact", "title": ANCHOR_TEXT["laid"], "support": "contact", "normalDeg": 90, "footprintLengthM": 0.16, "footprintWidthM": 1.19, "frictionCoefficient": 0.5})
    pc = pivot("c")
    for side, z in (("l", 0.40), ("r", -0.40)):
        out.append({"id": f"grip-{side}", "bone": "board-2c", "x": r6(pc["a"]), "y": r6(pc["b"] + BOARD_H / 2), "z": z, "kind": "load", "title": ANCHOR_TEXT["grip"](side)})
    out.append({"id": "steam-crown", "bone": "heap-2", "x": -0.03, "y": 0.94, "kind": "emitter", "title": ANCHOR_TEXT["steam"]})
    out.append({"id": "tip-1", "bone": "heap-1", "x": 0.2, "y": 1.02, "kind": "load", "title": ANCHOR_TEXT["tip"]})
    out.append({"id": "fork-2", "bone": "heap-2", "x": 0.633, "y": 0.55, "kind": "load", "title": ANCHOR_TEXT["fork"]})
    out.append({"id": "lean-f3", "bone": "post-f3", "x": 1.10, "y": 0, "kind": "load", "title": ANCHOR_TEXT["lean"]})
    return out


FEET = [f"foot-{side}{i}" for i in (1, 2, 3, 4) for side in ("r", "f")]
CONTACTS = FEET + ["heap-1-base", "heap-2-base", "heap-3-base", "stack-base"]
PRESS = {"in-service": {"f1": (240, 0), "f2": (760, 0), "f3": (590, 0), "f4": (70, 0), "r1": (-240, 0), "r2": (-760, 0), "r3": (-825, 0), "r4": (-305, 0)}}
PRESS["in-use"] = {k: (round(v[0] * 1.08), 0) for k, v in PRESS["in-service"].items()}
PRESS["maintenance"] = dict(PRESS["in-service"], f2=(340, 0), f3=(170, 0))
SIDE_PRESS = {"f1": -260, "r1": -260, "f4": 170, "r4": 170}
SUN = {
    "in-service": {"timber-posts": (1.0, 0.35), "timber-slats": (0.8, 0.3), "timber-rotten": (0.6, 0.1), "timber-new": (0.8, 0.45), "front-boards": (0.6, 0.6), "sleeves": (0.9, 0.2), "heap-fresh": (0.45, 0.4), "heap-hot": (0.42, 0.35), "heap-mature": (0.5, 0.2)},
    "maintenance": {"timber-posts": (1.0, 0.35), "timber-slats": (0.8, 0.3), "timber-rotten": (0.6, 0.1), "timber-new": (0.8, 0.45), "front-boards": (0.8, 0.6), "sleeves": (0.9, 0.2), "heap-fresh": (0.45, 0.4), "heap-hot": (0.55, 0.4), "heap-mature": (0.5, 0.2)},
    "in-use": {"timber-posts": (1.0, 0.2), "timber-slats": (0.8, 0.15), "timber-rotten": (0.6, 0.05), "timber-new": (0.8, 0.25), "front-boards": (0.6, 0.3), "sleeves": (0.9, 0.1), "heap-fresh": (0.45, 0.25), "heap-hot": (0.42, 0.2), "heap-mature": (0.5, 0.1)},
}
LEVEL = {"in-service": 0.5, "maintenance": 0.7, "in-use": 1.0}
STEAM = {"in-service": 0.4, "maintenance": 1.0, "in-use": 0.8}


def binding(pose):
    """🌬️ Thermal binding of a pose: exposed and sunlit shares per region, the soil and wall contact of heaps, sleeves and foot timber, the decomposition level and the plume."""
    out = {}
    for reg, (ex, sun) in SUN[pose].items():
        b = {"exposedFraction": ex, "sunlitFraction": sun}
        if reg.startswith("heap"):
            b["wettedness"] = {"heap-fresh": 0.5, "heap-hot": 0.8, "heap-mature": 0.4}[reg]
            b["contact"] = {"fraction": round(1 - ex, 2), "tempC": {"heap-fresh": 14, "heap-hot": 30, "heap-mature": 12}[reg]}
        if reg == "timber-rotten":
            b["wettedness"] = 0.6
            b["contact"] = {"fraction": 0.4, "tempC": 12}
        if reg == "sleeves":
            b["contact"] = {"fraction": 0.1, "tempC": 10}
        out[reg] = b
    return {"operating": {"decomposition": LEVEL[pose]}, "regions": out, "emitters": {"steam": STEAM[pose]}}


def pressure(pose):
    """🧱️ The pressure of the heaps on the fronts, the rear wall and the two outer walls as point loads on the posts at a third of the fill height."""
    out = []
    for key, (fx, _) in PRESS[pose].items():
        load = {"id": f"pressure-{key}", "kind": "imposed", "title": LOAD_TEXT["pressure"](key), "anchor": f"press-{key}", "fxN": fx, "fyN": 0, "source": "authored-estimate", "reference": "din-en-1991-4"}
        if key in SIDE_PRESS:
            load["fzN"] = SIDE_PRESS[key]
        out.append(load)
    return out


def maintenance_bones():
    """🪵️ The turning pose: boards f, e and d lifted out and laid on the stack, board c lifted clear of the posts in the worker's hands."""
    bones = {}
    for letter in ("f", "e", "d"):
        bones[f"lift-2{letter}"] = {"dy": r6(pivot(letter)["lift"])}
        bones[f"board-2{letter}"] = {"angleDeg": -90}
    bones["lift-2c"] = {"dy": r6(pivot("c")["lift"])}
    return bones


BOARD_KG = BOARD_T * BOARD_H * 2 * BOARD_HALF * DENSITY[W]


def poses():
    """🧍️ In service (default), maintenance (turning: the front of bay 2 opened) and in use (a barrow load tipped into bay 1 on a cool morning while bay 2 steams)."""
    hold = [{"id": f"hold-board-{side}", "kind": "equipment", "title": LOAD_TEXT["hold"](side), "anchor": f"grip-{side}", "fxN": 0, "fyN": round(BOARD_KG * 9.80665 / 2, 1), "source": "authored-estimate", "reference": "compost-bin-typical"} for side in ("l", "r")]
    fork = [{"id": "fork-thrust", "kind": "equipment", "title": LOAD_TEXT["fork"], "anchor": "fork-2", "fxN": -180, "fyN": -60, "source": "authored-estimate", "reference": "compost-bin-typical"}]
    use = [
        {"id": "barrow-tip", "kind": "imposed", "title": LOAD_TEXT["tip"], "anchor": "tip-1", "fxN": 0, "fyN": -590, "source": "authored-estimate", "reference": "din-en-1991-1-1"},
        {"id": "lean-gardener", "kind": "occupant", "title": LOAD_TEXT["lean"], "anchor": "lean-f3", "fxN": -150, "fyN": -60, "source": "authored-estimate", "reference": "din-en-1991-1-1"},
    ]
    out = []
    for pid, bones, contacts, loads in (("in-service", {}, CONTACTS, []), ("maintenance", maintenance_bones(), CONTACTS + ["laid-board-base"], hold + fork), ("in-use", {}, CONTACTS, use)):
        out.append({"id": pid, "title": POSE_TEXT[pid][0], "description": POSE_TEXT[pid][1], "bones": bones, "ground": "authored", "contacts": contacts, "thermal": binding(pid), "loads": pressure(pid) + loads})
    return out


def clips():
    """🎞️ Opening the front of bay 2 board by board (maintenance) and a steaming morning with a barrow load (life in use)."""
    ct = CLIP_TEXT
    state = {}
    keys = [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 2, "pose": "in-service", "ease": "smooth"}]
    t = 2
    for letter in ("f", "e", "d"):
        state[f"lift-2{letter}"] = {"dy": r6(pivot(letter)["lift"])}
        t += 4
        keys.append({"t": t, "pose": "in-service", "ease": "smooth", "bones": json.loads(json.dumps(state))})
        state[f"board-2{letter}"] = {"angleDeg": -90}
        t += 5
        keys.append({"t": t, "pose": "in-service", "ease": "smooth", "bones": json.loads(json.dumps(state))})
    keys.append({"t": 34, "pose": "maintenance", "ease": "linear"})
    keys.append({"t": 38, "pose": "maintenance", "ease": "linear"})
    m = {"id": "opening-bay-2", "title": ct["m"][0], "description": ct["m"][1], "durationS": 38, "fps": 10, "loop": False, "rootMotion": "none", "keys": keys,
         "contacts": [{"anchor": a, "fromS": 0, "toS": 38} for a in CONTACTS] + [{"anchor": "laid-board-base", "fromS": 11, "toS": 38}],
         "phases": [{"id": "approach", "fromS": 0, "toS": 2, "title": ct["ph-approach"]}, {"id": "board-f", "fromS": 2, "toS": 11, "title": ct["ph-f"]}, {"id": "board-e", "fromS": 11, "toS": 20, "title": ct["ph-e"]}, {"id": "board-d", "fromS": 20, "toS": 29, "title": ct["ph-d"]}, {"id": "board-c", "fromS": 29, "toS": 38, "title": ct["ph-c"]}],
         "events": [{"t": 2, "kind": "motion", "title": ct["ev-first"]}, {"t": 11, "kind": "contact-on", "title": ct["ev-laid"], "target": "laid-board-base"}, {"t": 30, "kind": "load-on", "title": ct["ev-hold"], "target": "hold-board-l"}, {"t": 34, "kind": "thermal", "title": ct["ev-open"]}],
         "tracks": [{"target": "load:hold-board-l", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 29, "v": 0}, {"t": 30, "v": 1}, {"t": 38, "v": 1}]}, {"target": "load:hold-board-r", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 29, "v": 0}, {"t": 30, "v": 1}, {"t": 38, "v": 1}]}, {"target": "load:fork-thrust", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 38, "v": 0}]}]}
    u = {"id": "steaming-morning", "title": ct["u"][0], "description": ct["u"][1], "durationS": 24, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-use", "ease": "linear"}, {"t": 24, "pose": "in-use", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 24} for a in CONTACTS],
         "phases": [{"id": "steaming", "fromS": 0, "toS": 8, "title": ct["ph-steam"]}, {"id": "tipping", "fromS": 8, "toS": 16, "title": ct["ph-tip"]}, {"id": "resting", "fromS": 16, "toS": 24, "title": ct["ph-rest"]}],
         "events": [{"t": 8, "kind": "load-on", "title": ct["ev-tip-on"], "target": "barrow-tip"}, {"t": 12, "kind": "load-off", "title": ct["ev-tip-off"], "target": "barrow-tip"}, {"t": 16, "kind": "load-on", "title": ct["ev-lean-on"], "target": "lean-gardener"}, {"t": 22, "kind": "load-off", "title": ct["ev-lean-off"], "target": "lean-gardener"}, {"t": 4, "kind": "thermal", "title": ct["ev-gust"]}],
         "tracks": [{"target": "load:barrow-tip", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 8, "v": 0}, {"t": 9, "v": 1}, {"t": 11, "v": 1}, {"t": 12, "v": 0}, {"t": 24, "v": 0}]},
                    {"target": "load:lean-gardener", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 16, "v": 0}, {"t": 16.8, "v": 1}, {"t": 21.2, "v": 1}, {"t": 22, "v": 0}, {"t": 24, "v": 0}]},
                    {"target": "emitter:steam", "ease": "smooth", "keys": [{"t": 0, "v": 0.8}, {"t": 4, "v": 0.45}, {"t": 8, "v": 0.8}, {"t": 14, "v": 1.0}, {"t": 20, "v": 0.6}, {"t": 24, "v": 0.8}]}]}
    return [m, u]


def symbol():
    """🔣️ The true-extent symbol for site plans at 1:200 and 1:500: the comb of walls with its three bays."""
    stack_e, stack_p = poly([(0.77, 0), (0.96, 0), (0.96, 0.075), (0.77, 0.075)]), poly([(0.77, 0.69), (0.96, 0.69), (0.96, 1.89), (0.77, 1.89)])
    g = {"elevation": [shape("row", "ground", "body", 2, True, 0.6, poly([(-0.714, 0), (0.69, 0), (0.69, 1.10), (-0.714, 1.10)])), shape("stack", "ground", "body", 3, True, 0.6, stack_e)],
         "front": [shape("row", "ground", "body", 2, True, 0.6, poly([(-2.004, 0), (2.004, 0), (2.004, 1.10), (-2.004, 1.10)]))],
         "plan": [shape("row", "ground", "body", 2, True, 0.6, poly([(-0.714, -2.004), (0.69, -2.004), (0.69, 2.004), (-0.714, 2.004)])), shape("stack", "ground", "body", 3, True, 0.6, stack_p)] + [shape(f"bay-{b}", "ground", "body", 3, True, tone, poly([(-0.60, zc - 0.60), (0.60, zc - 0.60), (0.60, zc + 0.60), (-0.60, zc + 0.60)])) for b, zc, tone in ((1, BAY_Z[0], T_FRESH), (2, BAY_Z[1], T_HOT), (3, BAY_Z[2], T_MATURE))]}
    return [{"id": "used-compost-bins-true-extent", "title": SYMBOL_TEXT["title"], "description": SYMBOL_TEXT["description"], "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [], "geometry": g, "dimensionalNote": SYMBOL_TEXT["note"]}]


def thermal(parts):
    """🌡️ Thermal model: timber, steel sleeves and three composts; the hot heap releases its decomposition heat, its crown the vapour plume."""
    kg = {}
    for p in parts:
        kg.setdefault(p.region, {}).setdefault(p.material, 0.0)
        kg[p.region][p.material] += p.kg
    regs = []
    for rid, meta in REGIONS.items():
        area = AREAS[rid]
        if rid in HEAT_DEPTH:
            cap = HEAT_DEPTH[rid] * DENSITY[meta["material"]] * SPECIFIC_HEAT[meta["material"]]
        else:
            cap = sum(m * SPECIFIC_HEAT[mat] for mat, m in kg[rid].items()) / area
        r = {"id": rid, "title": meta["title"], "kind": meta["kind"], "model": "operating" if rid == "heap-hot" else "passive", "material": meta["material"], "areaM2": area, "characteristicLengthM": meta["L"], "geometry": meta["geometry"], "skyViewFactor": meta["sky"], "layers": [], "heatCapacityJM2K": round(cap)}
        if rid == "heap-hot":
            r.update({"operating": {"key": "decomposition", "heatW": 450}, "ratedPowerW": 0, "ratedPowerBasis": "passive"})
        r.update({"source": "authored-estimate", "reference": meta["ref"]})
        regs.append(r)
    env = {"airTempC": 9, "meanRadiantTempC": 9, "relativeHumidity": 0.8, "windMS": 0.8, "windDirectionDeg": 0, "solarWM2": 350, "diffuseFraction": 0.35, "pressurePa": 101325, "skyTempC": -4, "groundTempC": 10}
    emitters = [{"id": "steam", "kind": "plume", "title": EMITTER_TEXT, "anchor": "steam-crown", "directionDeg": 90, "diameterM": 0.44, "operatingKey": "decomposition", "volumeFlowM3S": 0.004, "temperatureRiseK": 22, "vapourKgPerKg": 0.03, "region": "heap-hot", "source": "authored-estimate", "reference": "haug-1993"}]
    return {"environment": env, "referenceEnvironment": "spring-mild-sun", "operating": [OPERATING], "passengers": [], "regions": regs, "emitters": emitters, "assumptions": THERMAL_ASSUMPTIONS}


AREAS.update({"timber-posts": 4.2, "timber-slats": 13.0, "timber-rotten": 4.6, "timber-new": 0.85, "front-boards": 5.1, "sleeves": 0.53, "heap-fresh": 7.9, "heap-hot": 7.2, "heap-mature": 5.2})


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
    asset = {
        "id": "used-compost-bins", "category": "objects", "title": TITLE, "summary": SUMMARY, "tags": TAGS,
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES}),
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
        "presentation": {"defaultPose": "in-service", "defaultClip": "steaming-morning", "defaultScale": 100},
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
