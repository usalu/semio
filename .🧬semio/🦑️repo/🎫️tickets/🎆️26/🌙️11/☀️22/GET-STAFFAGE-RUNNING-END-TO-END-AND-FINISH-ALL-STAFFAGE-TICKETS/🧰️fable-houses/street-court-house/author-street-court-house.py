#!/usr/bin/env python3
"""🏀 Author script of the staffage house `street-court-house` (Street House with Rooftop Court): every hand-chosen number of the house is a named parameter below; the script builds the solids of each scale from them, derives every view, plan, section and elevation from those very solids and writes the asset document `🔣️.json` next to itself.

World frame of the asset: x ahead (north, the street side), y up, z left (west); the right side (-z) is east. Run: `python3 author-street-court-house.py`.
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "street-court-house"

X_REAR, X_FRONT = -10.0, 10.0
ZH = 4.5
SHIFT = 4.0
X_TOP_REAR, X_TIP = X_REAR + SHIFT, X_FRONT + SHIFT
T_CORE, T_INS, T_CLAD = 0.20, 0.16, 0.04
T_WALL = T_CORE + T_INS + T_CLAD
ZI = ZH - T_WALL
F0, F1, F2, RF = 0.15, 3.25, 6.35, 9.50
PARAPET = 9.80
CLEAR = 2.70
T_SLAB = 0.25
T_FLOOR = 0.15
RAFT_TOP, RAFT_BOTTOM, XPS_BOTTOM = -0.05, -0.35, -0.55
SOFFIT = 5.75
TERRACE = 6.40
TERRACE_PARAPET = 6.55
X_LOGGIA = 12.0
X_FASCIA = X_TIP - T_WALL
DATUM = -2.0
PLOT_X0, PLOT_X1, PLOT_ZH = -22.0, 18.0, 8.5
X_STREET = 14.0
X_KERB = 16.0
X_VERANDA = -13.0
GARDEN = -0.30
PATH_Z0, PATH_Z1 = -6.3, -4.5
STAIR_X0, STAIR_X1 = -4.5, -2.26
STAIR_LAND = -1.16
STAIR_Z0, STAIR_ZM0, STAIR_ZM1, STAIR_Z1 = 2.0, 3.0, 3.1, ZI
RISERS = 9
GOING = 0.28
COURT_X0, COURT_X1 = -1.0, 14.0
PIPE_D = 0.1143
PIPE_R = PIPE_D / 2
PIPE_Z = ZH - T_WALL / 2
FENCE_H = 4.0
ARCH_APEX = RF + FENCE_H - PIPE_R
ARCH_RISE = ARCH_APEX - PARAPET
ARCH_R = (PIPE_Z ** 2 + ARCH_RISE ** 2) / (2 * ARCH_RISE)
ARCH_CY = ARCH_APEX - ARCH_R
ARCH_XS = [round(COURT_X0 + 0.25 + i * (COURT_X1 - COURT_X0 - 0.5) / 6, 3) for i in range(7)]
PURLIN_D = 0.0603
SECTION_A_Z = 2.5
SECTION_B_X = -3.4
SECTION_C_X = 12.8
SLIDE_TRAVEL = 1.85
SCALES = (50, 100, 200, 500)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

PL = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}
VIEW = {"elevation": ("z", "x", "y", 1), "front": ("x", "z", "y", -1), "plan": ("y", "x", "z", -1)}
ORG = {"site": (0.0, 0.0), "house": (X_REAR, 0.0), "cantilever": (X_FRONT, (SOFFIT + PARAPET) / 2), "court-fence": (COURT_X0, PARAPET), "sliding-door": (-5.65, F0)}
EPS = 1e-6


def T(en, de):
    """🗣️ A bilingual text."""
    return {"en": en, "de": de}


def R(v):
    """🔟 A coordinate rounded to a tenth of a millimetre."""
    return round(v + 0.0, 4)


def area(ring):
    """📐 The signed area of a ring."""
    return sum(ring[i][0] * ring[(i + 1) % len(ring)][1] - ring[(i + 1) % len(ring)][0] * ring[i][1] for i in range(len(ring))) / 2


def ccw(ring, want=True):
    """🔄 The ring in the wanted orientation."""
    return list(ring) if (area(ring) > 0) == want else list(reversed(ring))


class Part:
    """🧱 One prismatic solid of the house: a polygon with holes in the plane across `axis`, pushed from `a0` to `a1` along it, with its material, role, tone, bone and physical labels."""

    def __init__(self, id, axis, a0, a1, poly, holes=(), **k):
        self.id, self.axis, self.a0, self.a1 = id, axis, min(a0, a1), max(a0, a1)
        self.poly = ccw([tuple(p) for p in poly])
        self.holes = [ccw([tuple(p) for p in h], False) for h in holes]
        self.mat = k.get("mat", "concrete")
        self.role = k.get("role", "body")
        self.tone = k.get("tone", 0.8)
        self.bone = k.get("bone", "house")
        self.region = k.get("region")
        self.layer = k.get("layer")
        self.cls = k.get("cls", "misc")
        self.sheet = k.get("sheet", False)
        self.slender = k.get("slender", False)
        self.opaque = k.get("opaque", self.role != "glazing")
        self.cut = k.get("cut", True)
        self.decor = k.get("decor")
        self.struct = k.get("struct")
        self.thermal = k.get("thermal", True)
        self.draw = k.get("draw", True)
        self.solidify = k.get("solidify", True)
        self.skip = k.get("skip", ())

    def rng(self, ax):
        """↔️ The extent of the part along a world axis."""
        if ax == self.axis:
            return (self.a0, self.a1)
        i = PL[self.axis].index(ax)
        vs = [p[i] for p in self.poly]
        return (min(vs), max(vs))

    def ring_to(self, ring, px, py):
        """🗺️ A ring of the profile in the paper axes of a view along the part's axis."""
        a = PL[self.axis]
        i, j = a.index(px), a.index(py)
        return [(p[i], p[j]) for p in ring]

    def proj(self, view):
        """📽️ The projection of the part in a view."""
        d, px, py, _ = VIEW[view]
        if self.axis == d:
            return [("poly", self.ring_to(self.poly, px, py), [self.ring_to(h, px, py) for h in self.holes])]
        (x0, x1), (y0, y1) = self.rng(px), self.rng(py)
        return [("rect", x0, y0, x1, y1)]

    def section(self, view, c, sign):
        """✂️ The cut faces of the part at the plane `c` of a view, what remains visible beyond it and whether the part lies wholly beyond."""
        d, px, py, _ = VIEW[view]
        lo, hi = self.rng(d)
        if sign * lo >= sign * c and sign * hi >= sign * c:
            return [], self.proj(view), True
        if sign * lo <= sign * c and sign * hi <= sign * c:
            return [], [], False
        if self.axis == d:
            return (self.proj(view) if self.cut else []), ([] if self.cut else self.proj(view)), False
        a = PL[self.axis]
        i = a.index(d)
        j = 1 - i
        t = a[j]
        ts, keep = [], []
        for ring in [self.poly] + self.holes:
            for n in range(len(ring)):
                p, q = ring[n], ring[(n + 1) % len(ring)]
                if (p[i] - c) * (q[i] - c) < 0:
                    ts.append(p[j] + (c - p[i]) * (q[j] - p[j]) / (q[i] - p[i]))
        for p in self.poly:
            if sign * p[i] > sign * c:
                keep.append(p[j])
        ts.sort()
        keep += ts

        def rect(t0, t1):
            x0, x1 = (t0, t1) if px == t else (self.a0, self.a1)
            y0, y1 = (t0, t1) if py == t else (self.a0, self.a1)
            return ("rect", x0, y0, x1, y1)

        cuts = [rect(ts[n], ts[n + 1]) for n in range(0, len(ts) - 1, 2)] if self.cut else []
        beyond = [rect(min(keep), max(keep))] if keep and max(keep) - min(keep) > 1e-6 else []
        return cuts, beyond, False

    def volume(self):
        """🧮 The volume of the part in cubic metres."""
        return (abs(area(self.poly)) - sum(abs(area(h)) for h in self.holes)) * (self.a1 - self.a0)

    def centroid(self):
        """🎯 The centre of the bounding box of the part (x, y, z)."""
        return tuple((self.rng(ax)[0] + self.rng(ax)[1]) / 2 for ax in "xyz")

    def solid(self):
        """🧊 The volume solid of the part in the rest frame of its bone."""
        ox, oy = ORG[self.bone]
        off = {"x": ox, "y": oy, "z": 0.0}
        a = PL[self.axis]
        ring = lambda r: [[R(p[0] - off[a[0]]), R(p[1] - off[a[1]])] for p in r]
        d = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "profile": ring(self.poly), "plane": {"z": "xy", "x": "yz", "y": "zx"}[self.axis], "from": R(self.a0 - off[self.axis]), "to": R(self.a1 - off[self.axis])}
        if self.holes:
            d["holes"] = [ring(h) for h in self.holes]
        if self.sheet:
            d["sheet"] = True
        if self.slender:
            d["slender"] = True
        return d


class Arch(Part):
    """🌈 One curved pipe of the court fence: a round tube along a circular arc in the plane x = `x`, springing from the parapet at z = ±PIPE_Z."""

    def __init__(self, id, x, **k):
        self.x = x
        self.t0 = math.asin(PIPE_Z / ARCH_R)
        self.n = k.pop("n", 24)
        super().__init__(id, "x", x - PIPE_R, x + PIPE_R, self.band(), **k)

    def at(self, t, r=ARCH_R):
        """📍 The point (y, z) of the arc at the angle `t` from the apex."""
        return (ARCH_CY + r * math.cos(t), r * math.sin(t))

    def band(self):
        """🎗️ The outline of the tube seen along x as a ring of (y, z)."""
        ts = [-self.t0 + 2 * self.t0 * i / self.n for i in range(self.n + 1)]
        return [self.at(t, ARCH_R + PIPE_R) for t in ts] + [self.at(t, ARCH_R - PIPE_R) for t in reversed(ts)]

    def proj(self, view):
        """🎚️ The projection of the tube: seen from the side it is a bar whose top is the round of the pipe that runs towards the viewer at the apex."""
        d, px, py, _ = VIEW[view]
        if d != "z":
            return super().proj(view)
        (x0, x1), (y0, y1) = self.rng(px), self.rng(py)
        return [("poly", [(x0, y0), (x1, y0)] + [(self.x + PIPE_R * math.cos(math.pi * i / 8), y1 - PIPE_R + PIPE_R * math.sin(math.pi * i / 8)) for i in range(9)], [])]

    def section(self, view, c, sign):
        """✂️ The oval cut of the tube by a lengthwise plane and the part of the arc beyond it."""
        d, px, py, _ = VIEW[view]
        lo, hi = self.rng(d)
        if d != "z" or not (lo < c < hi):
            return super().section(view, c, sign)
        t = math.asin(c / ARCH_R)
        y, _ = self.at(t)
        h = PIPE_R / math.cos(t)
        far = [self.at(u) for u in [-self.t0 + 2 * self.t0 * i / 96 for i in range(97)] if sign * ARCH_R * math.sin(u) > sign * c]
        ys = [p[0] for p in far] + [y]
        top = max(ys) + (PIPE_R if sign * 0 > sign * c else 0)
        return [("rect", self.x - PIPE_R, y - h, self.x + PIPE_R, y + h)], [("rect", self.x - PIPE_R, min(ys), self.x + PIPE_R, top)], False

    def volume(self):
        """🧮 The steel volume of the tube (wall 5 mm)."""
        return math.pi * (PIPE_R ** 2 - (PIPE_R - 0.005) ** 2) * 2 * self.t0 * ARCH_R

    def solid(self):
        """🧊 The tube as a loft of round sections along the arc."""
        ox, oy = ORG[self.bone]
        ts = [-self.t0 + 2 * self.t0 * i / self.n for i in range(self.n + 1)]
        sections = [{"at": [R(self.x - ox), R(self.at(t)[0] - oy), R(self.at(t)[1])], "rx": R(PIPE_R), "ry": R(PIPE_R)} for t in ts]
        return {"id": self.id, "kind": "loft", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "sections": sections, "capStart": True, "capEnd": True}


class Facet(Part):
    """🥅 One flat panel of the barrel net between two points of the arc: a thin sheet along x, turned about x into the chord."""

    THICK = 0.006

    def __init__(self, id, x0, x1, a, b, **k):
        self.a, self.b = a, b
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        n = ((b[1] - a[1]) / length * self.THICK / 2, -(b[0] - a[0]) / length * self.THICK / 2)
        super().__init__(id, "x", x0, x1, [(a[0] + n[0], a[1] + n[1]), (b[0] + n[0], b[1] + n[1]), (b[0] - n[0], b[1] - n[1]), (a[0] - n[0], a[1] - n[1])], **k)

    def solid(self):
        """🧊 The panel as a box turned about the bone axis."""
        ox, oy = ORG[self.bone]
        a, b = self.a, self.b
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        phi = FACET_TURN * math.atan2(-(b[0] - a[0]), b[1] - a[1])
        return {"id": self.id, "kind": "box", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "size": [R(self.a1 - self.a0), self.THICK, R(length)], "transform": {"rotation": [round(math.sin(phi / 2), 6), 0, 0, round(math.cos(phi / 2), 6)], "translation": [R((self.a0 + self.a1) / 2 - ox), R((a[0] + b[0]) / 2 - oy), R((a[1] + b[1]) / 2)]}, "sheet": True}


FACET_TURN = 1


def box(id, x0, x1, y0, y1, z0, z1, axis=None, **k):
    """📦 An axis-aligned box as a part."""
    ext = {"x": (x0, x1), "y": (y0, y1), "z": (z0, z1)}
    axis = axis or min("xyz", key=lambda a: abs(ext[a][1] - ext[a][0]))
    (p0, p1), (q0, q1) = ext[PL[axis][0]], ext[PL[axis][1]]
    return Part(id, axis, ext[axis][0], ext[axis][1], [(p0, q0), (p1, q0), (p1, q1), (p0, q1)], **k)


def wall(id, normal, n0, n1, h0, h1, y0, y1, openings=(), **k):
    """🧱 A vertical wall panel across `normal` between `n0` and `n1`, from `h0` to `h1` along the other horizontal axis and `y0` to `y1` in height; an opening that starts at the foot of the panel is a notch, every other a hole."""
    notches = sorted(o for o in openings if o[2] <= y0 + 1e-9)
    ring = [(h0, y0)]
    for a, b, _, top in notches:
        ring += [(a, y0), (a, top), (b, top), (b, y0)]
    ring += [(h1, y0), (h1, y1), (h0, y1)]
    holes = [[(a, c), (b, c), (b, d), (a, d)] for a, b, c, d in openings if c > y0 + 1e-9]
    conv = (lambda p: (p[1], p[0])) if normal == "x" else (lambda p: p)
    return Part(id, normal, n0, n1, [conv(p) for p in ring], [[conv(p) for p in h] for h in holes], **k)


def slab(id, y0, y1, x0, x1, z0, z1, notch=None, hole=None, **k):
    """🟫 A horizontal slab; `notch` (x0, x1, z) cuts a bay from the west edge inwards to z, `hole` (x0, x1, z0, z1) an opening."""
    ring = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
    if notch:
        a, b, zi = notch
        ring = [(x0, z0), (x1, z0), (x1, z1), (b, z1), (b, zi), (a, zi), (a, z1), (x0, z1)]
    holes = [[(hole[0], hole[2]), (hole[1], hole[2]), (hole[1], hole[3]), (hole[0], hole[3])]] if hole else []
    return Part(id, "y", y0, y1, [(p[1], p[0]) for p in ring], [[(p[1], p[0]) for p in h] for h in holes], **k)


def tube(id, x0, x1, y, z, d, **k):
    """🥢 A straight round pipe along x as a twelve-sided prism of the same section area."""
    r = d / 2 * math.sqrt(math.pi / (6 * math.sin(math.pi / 6)))
    return Part(id, "x", x0, x1, [(y + r * math.cos(i * math.pi / 6), z + r * math.sin(i * math.pi / 6)) for i in range(12)], slender=True, **k)


LOWER = {
    "south": [(-3.7, 3.7, F0, 2.60, "win"), (-3.4, -1.0, 4.15, 5.65, "win"), (1.0, 3.4, 4.15, 5.65, "win")],
    "north": [(1.5, 2.6, F0, 2.40, "door"), (-3.6, -0.6, 1.95, 2.50, "win"), (-3.5, -0.5, 4.15, 5.35, "win"), (1.6, 3.2, 4.75, 5.35, "win")],
    "east": [(-7.5, -3.7, F0, 2.45, "slide"), (1.2, 3.6, 1.05, 2.35, "win"), (-8.6, -6.2, 4.15, 5.65, "win"), (-3.6, -2.4, 4.75, 5.65, "win"), (-0.4, 2.0, 4.15, 5.65, "win"), (3.8, 5.2, 4.15, 5.65, "win"), (7.0, 8.6, 4.15, 5.65, "win")],
    "west": [(-8.8, -6.6, 0.65, 2.45, "win"), (-3.75, -2.65, 1.2, 5.2, "win"), (1.0, 2.6, 1.05, 2.35, "win"), (6.8, 8.6, 1.05, 2.35, "win"), (-8.8, -6.8, 4.15, 5.65, "win"), (1.0, 3.4, 4.15, 5.65, "win"), (7.2, 8.4, 4.75, 5.65, "win")],
}
TINY_Y = (7.15, 7.55)
TINY = 0.4
TINY_BACK_SPAN = (0.5, 2.7, 4.9, 7.1, 9.3)
TINY_BEDROOM = (-3.9, -1.7)
TINY_CANTILEVER = (10.3, 11.1, 12.2, 13.0)
TOP = {
    "south": [(-3.6, 1.5, TERRACE, 8.75, "win")],
    "east": [(x, x + TINY, TINY_Y[0], TINY_Y[1], "tiny") for x in TINY_BEDROOM + TINY_BACK_SPAN],
    "east-cant": [(x, x + TINY, TINY_Y[0], TINY_Y[1], "tiny") for x in TINY_CANTILEVER],
    "west": [(-3.75, -2.65, 7.15, 8.65, "win")] + [(x, x + TINY, TINY_Y[0], TINY_Y[1], "tiny") for x in TINY_BACK_SPAN],
    "west-cant": [(x, x + TINY, TINY_Y[0], TINY_Y[1], "tiny") for x in TINY_CANTILEVER],
}
PARTITIONS = [
    ("gf-wall-a", "x", 5.88, 6.0, -ZI, 2.0, [(-3.6, -2.7), (-1.8, -0.9), (0.3, 1.3)], True, F0),
    ("gf-wall-b", "z", -2.32, -2.2, 6.0, 9.6, [], False, F0),
    ("gf-wall-c", "z", -0.42, -0.3, 6.0, 9.6, [(8.0, 8.9)], False, F0),
    ("gf-wall-d", "x", 7.28, 7.4, -2.2, -0.42, [], False, F0),
    ("gf-wall-e", "z", 1.88, 2.0, STAIR_X0, 5.88, [(2.0, 2.9)], True, F0),
    ("ff-spine", "z", -0.06, 0.06, -9.6, 6.0, [(-5.58, -4.68), (-3.4, -2.5), (0.3, 1.2), (4.0, 4.9)], True, F1),
    ("ff-wall-b1", "x", -4.62, -4.5, -ZI, -0.06, [], False, F1),
    ("ff-wall-bath", "x", -1.5, -1.38, -ZI, -0.06, [], False, F1),
    ("ff-wall-b3", "x", 2.88, 3.0, -ZI, -0.06, [], False, F1),
    ("ff-front", "x", 6.0, 6.12, -ZI, ZI, [(-2.5, -1.6), (2.0, 2.9)], True, F1),
    ("ff-wall-guest", "z", 0.94, 1.06, 6.12, 9.6, [], False, F1),
    ("ff-wall-b2", "x", -5.72, -5.6, 0.06, ZI, [(0.4, 1.3)], False, F1),
    ("ff-stair", "z", 1.88, 2.0, STAIR_X0, STAIR_LAND, [], True, F1),
    ("sf-wall-bed", "z", 0.48, 0.6, -5.6, 5.88, [(-2.0, -1.1), (4.85, 5.75)], True, F2),
    ("sf-wall-dress", "x", -0.5, -0.38, -ZI, 0.48, [(-3.0, -2.1)], False, F2),
    ("sf-wall-bath", "x", 2.0, 2.12, -ZI, 0.48, [(-2.5, -1.6)], False, F2),
    ("sf-wall-store", "x", 4.6, 4.72, -ZI, 0.48, [], False, F2),
    ("sf-wall-studio", "x", 5.88, 6.0, -ZI, ZI, [(1.2, 2.3)], True, F2),
    ("sf-stair", "z", 1.88, 2.0, STAIR_X0, STAIR_LAND, [], True, F2),
]
FURNITURE = [
    ("gf-kitchen-run", 0.8, 5.6, -ZI, -3.5, F0, 0.9, True), ("gf-kitchen-island", 1.6, 4.4, -2.3, -1.3, F0, 0.9, True), ("gf-kitchen-tall", 5.28, 5.88, -0.2, 0.2, F0, 2.1, True),
    ("gf-dining-table", -3.3, -0.9, -2.2, -1.2, F0, 0.75, False), ("gf-sofa", -9.0, -6.6, -3.6, -2.7, F0, 0.42, False), ("gf-sofa-chaise", -9.0, -8.1, -2.7, -1.2, F0, 0.42, False),
    ("gf-coffee-table", -7.6, -6.6, -2.2, -1.5, F0, 0.35, False), ("gf-sideboard", -9.55, -9.1, 0.4, 2.6, F0, 0.7, False), ("gf-hall-wardrobe", 6.2, 8.2, 3.5, ZI, F0, 2.1, True),
    ("gf-wc-pan", 8.95, 9.5, -1.5, -1.1, F0, 0.42, True), ("gf-wc-basin", 7.5, 7.9, -2.15, -1.65, F0, 0.85, True), ("gf-buffer-tank", 8.7, 9.5, -4.0, -3.2, F0, 1.8, True),
    ("gf-heat-pump-indoor", 6.2, 6.9, -4.05, -3.45, F0, 1.8, True), ("gf-pantry-shelf", 6.05, 6.4, -2.15, -0.5, F0, 2.0, True),
    ("ff-bed-1", -9.5, -7.5, -3.0, -1.2, F1, 0.5, False), ("ff-wardrobe-1", -5.25, -4.65, -4.0, -1.0, F1, 2.2, True), ("ff-bed-2", -9.5, -7.5, 1.2, 2.8, F1, 0.5, False),
    ("ff-wardrobe-2", -6.35, -5.75, 1.6, 4.0, F1, 2.2, True), ("ff-bath-tub", -4.4, -2.7, -4.05, -3.3, F1, 0.58, True), ("ff-bath-shower", -2.5, -1.55, -1.1, -0.1, F1, 0.1, True),
    ("ff-bath-basin", -4.45, -3.95, -2.4, -1.2, F1, 0.85, True), ("ff-bath-wc", -2.1, -1.55, -3.0, -2.6, F1, 0.42, True), ("ff-bed-3", 0.8, 2.8, -3.9, -2.3, F1, 0.5, False),
    ("ff-wardrobe-3", -1.3, -0.7, -3.9, -1.5, F1, 2.2, True), ("ff-desk", 3.2, 5.8, -4.05, -3.35, F1, 0.74, False), ("ff-bed-guest", 7.5, 9.5, -3.4, -1.8, F1, 0.5, False),
    ("ff-laundry-machines", 8.9, 9.55, 1.4, 2.8, F1, 0.9, True), ("ff-laundry-sink", 6.3, 7.5, 3.5, 4.05, F1, 0.9, True), ("ff-hall-bench", -0.6, 1.4, 3.6, 4.05, F1, 0.45, False),
    ("sf-bed", -3.6, -1.6, -3.4, -1.6, F2, 0.5, False), ("sf-wardrobe", -0.3, 0.3, -4.0, -0.2, F2, 2.2, True), ("sf-wardrobe-2", 1.4, 2.0, -4.0, -0.2, F2, 2.2, True),
    ("sf-bath-tub", 2.9, 4.5, -4.05, -3.3, F2, 0.58, True), ("sf-bath-basin", 2.2, 2.7, -1.8, -0.4, F2, 0.85, True), ("sf-bath-wc", 4.05, 4.55, -0.6, -0.2, F2, 0.42, True),
    ("sf-store-shelf", 5.48, 5.88, -4.05, -0.4, F2, 2.0, True), ("sf-sofa", 7.0, 7.9, -3.2, -0.6, F2, 0.42, False), ("sf-sofa-2", 7.9, 10.2, -4.0, -3.1, F2, 0.42, False),
    ("sf-bar", 6.1, 6.7, -1.4, 1.0, F2, 1.05, True), ("sf-table", 8.6, 10.8, 1.2, 2.3, F2, 0.75, False), ("sf-shelf", 6.05, 6.4, 2.6, 4.0, F2, 2.0, True),
]
ROOMS = {
    "ground-floor": [("Living", "Wohnen", -7.5, 0.9, 41.8, {}), ("Dining", "Essen", -1.2, 0.5, 30.5, {}), ("Kitchen", "Küche", 3.0, 0.4, 31.6, {}), ("Corridor", "Flur", 0.5, 3.3, 14.8, {}), ("Entrance hall", "Eingangshalle", 7.8, 1.5, 15.8, {}), ("WC", "WC", 8.42, -0.76, 3.9, {"compact": True}),
                     ("Technical room", "Technikraum", 7.8, -3.2, 6.4, {"compact": True}), ("Pantry", "Vorratsraum", 6.64, -1.3, 2.3, {"compact": True, "name": (7.06, -1.2, True), "area": (6.86, -2.02, False), "number_500": (6.95, -1.9)})],
    "first-floor": [("Bedroom 1", "Schlafzimmer 1", -7.8, -0.6, 20.1, {}), ("Bedroom 2", "Schlafzimmer 2", -7.9, 3.4, 15.7, {}), ("Bath", "Bad", -2.75, -2.0, 12.1, {}), ("Bedroom 3", "Schlafzimmer 3", 1.1, -1.1, 17.2, {}), ("Study", "Arbeitszimmer", 4.5, -1.8, 12.1, {}), ("Guest room", "Gästezimmer", 7.85, -0.4, 17.5, {}),
                    ("Laundry", "Waschküche", 7.6, 1.52, 10.6, {}), ("Gallery", "Galerie", 2.6, 1.6, 37.0, {})],
    "second-floor": [("Main bedroom", "Elternzimmer", -1.95, -0.55, 23.4, {}), ("Dressing room", "Ankleide", 0.8, 0.15, 10.9, {"compact_at": (100,), "number_500": (0.8, -1.4)}), ("Bath", "Bad", 3.75, -2.0, 11.4, {}), ("Store room", "Abstellraum", 5.1, -1.6, 5.3, {"turn": True, "number_500": (5.3, -1.6)}), ("Hall", "Flur", 2.0, 1.5, 30.3, {}), ("Studio", "Studio", 9.0, -1.0, 48.8, {}),
                     ("Loggia", "Loggia", 12.4, 0.6, 14.8, {"turn": True, "number_500": (12.8, 0.6)}), ("Roof terrace", "Dachterrasse", -7.85, 0.5, 29.5, {})],
}


def layers_of(s):
    """🥪 The wall layers a scale models, outermost first: name, depth from the outer face (from, to), material."""
    if s == 50:
        return [("cladding", 0.0, T_CLAD, "cladding"), ("insulation", T_CLAD, T_CLAD + T_INS, "mineral-wool"), ("core", T_CLAD + T_INS, T_WALL, "concrete")]
    if s == 100:
        return [("insulation", 0.0, T_CLAD + T_INS, "mineral-wool"), ("core", T_CLAD + T_INS, T_WALL, "concrete")]
    return [("wall", 0.0, T_WALL, "concrete")]


def shown(o, s):
    """🔎 Whether an opening is modelled at a scale."""
    small = min(o[1] - o[0], o[3] - o[2])
    return s <= 200 if o[4] == "tiny" else (s < 500 or small >= 1.0)


def ext_wall(out, id, normal, outer, inward, h0, h1, y0, y1, openings, region, s, tone, lo=True, hi=True, bone="house", ycore=None):
    """🏛️ One exterior wall with the layers of the scale, its corners resolved layer by layer, and the glazing of its openings."""
    ops = [o for o in openings if shown(o, s)]
    for name, d0, d1, mat in layers_of(s):
        shrink = d0 if normal == "z" else d1
        ya, yb = ycore if (name == "core" and ycore) else (y0, y1)
        structural = name in ("core", "wall")
        out.append(wall(f"{id}-{name}", normal, outer + inward * d0, outer + inward * d1, h0 + (shrink if lo else 0), h1 - (shrink if hi else 0), ya, yb, [o[:4] for o in ops], mat=mat, tone=0.78 if name == "core" else tone, region=region, layer="core" if name == "wall" else name, bone=bone, cls="wall", struct=structural))
    count = {}
    for o in ops:
        stem = "tiny-window" if o[4] == "tiny" else "opening"
        count[stem] = count.get(stem, 0) + 1
        glaze(out, f"{id}-{stem}-{count[stem]}", normal, outer, inward, o, region, s, bone)


def glaze(out, id, normal, outer, inward, o, region, s, bone):
    """🪟 The filling of one opening: a framed triple-glazed unit, a frameless tiny window, an entrance door or the sliding door with its fixed light."""
    h0, h1, y0, y1, kind = o
    d0, d1 = (0.06, 0.11) if s <= 100 else (0.20, 0.25)
    pane = lambda pid, a, b, c, d, e0, e1, b_=bone, **k: wall(pid, normal, outer + inward * e0, outer + inward * e1, a, b, c, d, mat="glass", role="glazing", tone=0.62, region="glazing", bone=b_, cls="glass", sheet=s == 500, **k)
    if kind == "door":
        out.append(wall(id + "-door", normal, outer + inward * 0.06, outer + inward * 0.14, h0, h1, y0, y1, mat="door", tone=0.35, region=region, bone=bone, cls="door", layer="insulation"))
    elif kind == "slide":
        mid = ORG["sliding-door"][0] + 0.05
        out.append(pane(id + "-fixed-glass", h0, mid + 0.05, y0, y1, d0, d1))
        out.append(pane("sliding-door-glass", mid - 0.05, h1, y0, y1, d1, d1 + 0.05, "sliding-door"))
    elif kind == "tiny":
        out.append(pane(id, h0, h1, y0, y1, d0, d1))
    elif kind == "win" and s == 50:
        i = 0.06
        out.append(wall(id + "-frame", normal, outer + inward * 0.05, outer + inward * 0.12, h0, h1, y0, y1, [(h0 + i, h1 - i, y0 + i, y1 - i)], mat="aluminium", role="detail", tone=0.3, region="glazing", bone=bone, cls="frame"))
        out.append(pane(id + "-glass", h0 + i, h1 - i, y0 + i, y1 - i, d0, d1))
    else:
        out.append(pane(id + "-glass", h0, h1, y0, y1, d0, d1))


def flight(id, f, r, x0, dirn, z0, z1, ground=False, **k):
    """🪜 One stair flight of nine risers as a stepped prism along z, rising from the level `f` in the direction `dirn` along x."""
    pts = [(x0, f) if ground else (x0, f - 0.16)]
    for i in range(RISERS - 1):
        pts.append((x0 + dirn * GOING * i, f + r * (i + 1)))
        pts.append((x0 + dirn * GOING * (i + 1), f + r * (i + 1)))
    xe = x0 + dirn * GOING * (RISERS - 1)
    pts.append((xe, f + r * (RISERS - 1) - 0.16))
    if ground:
        pts.append((x0 + dirn * 0.26, f))

    def treads(view, plane, sign):
        if view != "plan":
            return []
        return [[(x0 + dirn * GOING * i, z0), (x0 + dirn * GOING * i, z1)] for i in range(RISERS) if plane is None or f + r * (i + 1) < plane]

    return Part(id, "z", z0, z1, pts, cls="stair", cut=False, decor=treads, struct=True, tone=0.85, **k)


def grid_decor(x0, x1, y0, y1, z0, z1, step):
    """🕸️ The mesh lines of a net panel in every view: a square grid of the given pitch over the box of the panel."""
    ext = {"x": (x0, x1), "y": (y0, y1), "z": (z0, z1)}

    def lines(view, plane, sign):
        _, px, py, _ = VIEW[view]
        (a0, a1), (b0, b1) = ext[px], ext[py]
        out = []
        n = int((a1 - a0) / step)
        m = int((b1 - b0) / step)
        if a1 - a0 > step:
            out += [[(a0 + (a1 - a0) * i / n, b0), (a0 + (a1 - a0) * i / n, b1)] for i in range(1, n)]
        if b1 - b0 > step:
            out += [[(a0, b0 + (b1 - b0) * i / m), (a1, b0 + (b1 - b0) * i / m)] for i in range(1, m)]
        return out

    return lines


def build(s):
    """🏗️ Every solid of the house at the scale 1:`s`, each scale its own abstraction of the same building."""
    out = []
    fine, mid = s == 50, s <= 100
    light, dark = 0.93, 0.42
    add = out.append

    add(box("terrain-soil", PLOT_X0, PLOT_X1, DATUM, XPS_BOTTOM, -PLOT_ZH, PLOT_ZH, axis="y", mat="soil", role="ground", tone=0.55, bone="site", region="terrain", cls="terrain"))
    add(slab("terrain-fill", XPS_BOTTOM, -0.25, X_VERANDA, PLOT_X1, -PLOT_ZH, PLOT_ZH, hole=(X_REAR, X_FRONT, -ZH, ZH), mat="gravel", role="ground", tone=0.6, bone="site", region="terrain", cls="terrain"))
    add(box("terrain-garden", PLOT_X0, X_VERANDA, XPS_BOTTOM, GARDEN, -PLOT_ZH, PLOT_ZH, axis="y", mat="lawn", role="ground", tone=0.7, bone="site", region="terrain", cls="terrain"))
    add(box("terrain-lawn-west", X_VERANDA, X_FRONT, -0.25, 0.0, ZH, PLOT_ZH, axis="y", mat="lawn", role="ground", tone=0.7, bone="site", region="terrain", cls="terrain"))
    add(box("terrain-lawn-east", X_VERANDA, X_FRONT, -0.25, 0.0, -PLOT_ZH, PATH_Z0, axis="y", mat="lawn", role="ground", tone=0.7, bone="site", region="terrain", cls="terrain"))
    paving = [(X_VERANDA, PATH_Z0), (X_FRONT, PATH_Z0), (X_FRONT, -PLOT_ZH), (X_STREET, -PLOT_ZH), (X_STREET, PLOT_ZH), (X_FRONT, PLOT_ZH), (X_FRONT, -ZH), (X_REAR, -ZH), (X_REAR, ZH), (X_VERANDA, ZH)]
    add(Part("terrain-paving", "y", -0.25, 0.0, [(p[1], p[0]) for p in paving], mat="paving", role="ground", tone=0.82, bone="site", region="terrain", cls="terrain"))
    add(Part("terrain-street", "z", -PLOT_ZH, PLOT_ZH, [(X_STREET, -0.25), (PLOT_X1, -0.25), (PLOT_X1, -0.12), (X_KERB + 0.15, -0.12), (X_KERB, 0.0), (X_STREET, 0.0)], mat="asphalt", role="ground", tone=0.45, bone="site", region="terrain", cls="terrain"))

    if mid:
        add(slab("raft-insulation", XPS_BOTTOM, RAFT_BOTTOM, -9.8, 9.8, -4.3, 4.3, mat="xps", tone=0.9, cls="insulation"))
        add(slab("raft", RAFT_BOTTOM, RAFT_TOP, -9.8, 9.8, -4.3, 4.3, cls="slab", struct=True, tone=0.78))
        add(slab("ground-floor-finish", RAFT_TOP, F0, -9.6, 9.6, -ZI, ZI, mat="screed", tone=0.88, cls="floor"))
    else:
        add(slab("raft", XPS_BOTTOM, F0, -9.6, 9.6, -ZI, ZI, cls="slab", struct=True, tone=0.78))
    void = (STAIR_X0, STAIR_LAND, STAIR_Z0)
    if mid:
        add(slab("first-floor-slab", F1 - T_FLOOR - T_SLAB, F1 - T_FLOOR, -9.6, 9.6, -ZI, ZI, notch=void, cls="slab", struct=True, tone=0.78))
        add(slab("first-floor-finish", F1 - T_FLOOR, F1, -9.6, 9.6, -ZI, ZI, notch=void, mat="screed", tone=0.88, cls="floor"))
        add(slab("second-floor-slab", 5.95, 6.20, X_TOP_REAR, X_FRONT, -ZI, ZI, notch=void, cls="slab", struct=True, tone=0.78))
        add(slab("second-floor-finish", 6.20, F2, X_TOP_REAR + T_WALL, X_FRONT, -ZI, ZI, notch=void, mat="screed", tone=0.88, cls="floor"))
        add(slab("cantilever-floor-finish", 6.20, F2, X_FRONT, X_LOGGIA - 0.07, -ZI, ZI, mat="screed", tone=0.88, cls="floor", bone="cantilever"))
        if mid:
            add(slab("loggia-deck", 6.20, F2, X_LOGGIA - 0.07, X_FASCIA, -ZI, ZI, mat="larch", role="detail", tone=0.72, cls="floor", bone="cantilever", region="cantilever-soffit", layer="soffit-cladding"))
    else:
        add(slab("first-floor-slab", F1 - T_FLOOR - T_SLAB, F1, -9.6, 9.6, -ZI, ZI, notch=void, cls="slab", struct=True, tone=0.78))
        add(slab("second-floor-slab", 5.95, F2, X_TOP_REAR, X_FRONT, -ZI, ZI, notch=void, cls="slab", struct=True, tone=0.78))
    add(slab("terrace-roof-slab", 5.95, 6.20, -9.6, X_TOP_REAR, -ZI, ZI, cls="slab", struct=True, tone=0.78, region="roof", layer="roof-slab"))
    if fine:
        add(slab("terrace-roof-insulation", 6.20, 6.36, -9.6, X_TOP_REAR, -ZI, ZI, mat="mineral-wool", tone=0.9, cls="insulation", region="roof", layer="roof-insulation"))
        add(slab("terrace-roof-deck", 6.36, TERRACE, -9.6, X_TOP_REAR, -ZI, ZI, mat="court-surface", tone=0.7, cls="floor", region="roof", layer="roof-surface"))
    else:
        add(slab("terrace-roof-deck", 6.20, TERRACE, -9.6, X_TOP_REAR, -ZI, ZI, mat="court-surface", tone=0.7, cls="floor", region="roof", layer="roof-surface"))
    if s <= 200:
        add(slab("cantilever-floor-slab", 5.95, 6.20 if mid else F2, X_FRONT, X_FASCIA, -ZI, ZI, cls="slab", struct=True, tone=0.78, bone="cantilever", region="cantilever-soffit", layer="soffit-slab"))
        if fine:
            add(slab("cantilever-soffit-insulation", SOFFIT + T_CLAD, 5.95, X_FRONT, X_FASCIA, -ZI, ZI, mat="mineral-wool", tone=0.9, cls="insulation", bone="cantilever", region="cantilever-soffit", layer="soffit-insulation"))
            add(slab("cantilever-soffit-cladding", SOFFIT, SOFFIT + T_CLAD, X_FRONT, X_FASCIA, -ZI, ZI, mat="cladding", tone=dark, cls="cladding", bone="cantilever", region="cantilever-soffit", layer="soffit-cladding"))
        else:
            add(slab("cantilever-soffit-insulation", SOFFIT, 5.95, X_FRONT, X_FASCIA, -ZI, ZI, mat="mineral-wool", tone=dark, cls="insulation", bone="cantilever", region="cantilever-soffit", layer="soffit-insulation"))
    else:
        add(slab("cantilever-floor-slab", SOFFIT, F2, X_FRONT, X_FASCIA, -ZI, ZI, cls="slab", struct=True, tone=dark, bone="cantilever", region="cantilever-soffit", layer="soffit-slab"))
    hatch = (STAIR_X0 - 0.12, STAIR_LAND + 0.12, STAIR_Z0 - 0.12)
    top = 9.30 if mid else RF
    add(slab("roof-slab", 9.05, top, X_TOP_REAR + T_WALL, X_FRONT, -ZI, ZI, notch=void if s <= 200 else None, cls="slab", struct=True, tone=0.78, region="roof", layer="roof-slab"))
    add(slab("cantilever-roof-slab", 9.05, top, X_FRONT, X_FASCIA, -ZI, ZI, cls="slab", struct=True, tone=0.78, bone="cantilever", region="roof", layer="roof-slab"))
    if fine:
        add(slab("roof-insulation", 9.30, 9.46, X_TOP_REAR + T_WALL, X_FRONT, -ZI, ZI, notch=hatch, mat="mineral-wool", tone=0.9, cls="insulation", region="roof", layer="roof-insulation"))
        add(slab("roof-court-floor", 9.46, RF, X_TOP_REAR + T_WALL, X_FRONT, -ZI, ZI, notch=hatch, mat="court-surface", tone=0.66, cls="floor", region="roof", layer="roof-surface"))
        add(slab("cantilever-roof-insulation", 9.30, 9.46, X_FRONT, X_FASCIA, -ZI, ZI, mat="mineral-wool", tone=0.9, cls="insulation", bone="cantilever", region="roof", layer="roof-insulation"))
        add(slab("cantilever-roof-court-floor", 9.46, RF, X_FRONT, X_FASCIA, -ZI, ZI, mat="court-surface", tone=0.66, cls="floor", bone="cantilever", region="roof", layer="roof-surface"))
    elif mid:
        add(slab("roof-court-floor", 9.30, RF, X_TOP_REAR + T_WALL, X_FRONT, -ZI, ZI, notch=hatch, mat="court-surface", tone=0.66, cls="floor", region="roof", layer="roof-surface"))
        add(slab("cantilever-roof-court-floor", 9.30, RF, X_FRONT, X_FASCIA, -ZI, ZI, mat="court-surface", tone=0.66, cls="floor", bone="cantilever", region="roof", layer="roof-surface"))
    if s <= 200:
        a, b, zi = hatch
        ring = [(a, zi), (b, zi), (b, ZI), (b - 0.12, ZI), (b - 0.12, zi + 0.12), (a + 0.12, zi + 0.12), (a + 0.12, ZI), (a, ZI)]
        add(Part("stair-hatch-upstand", "y", 9.30 if mid else RF, PARAPET, [(p[1], p[0]) for p in ring], tone=0.78, cls="wall", region="roof", layer="roof-slab"))
        add(box("stair-hatch-glass", a, b, PARAPET, PARAPET + 0.05, zi, ZI + 0.1, axis="y", mat="glass", role="glazing", tone=0.62, region="glazing", cls="glass"))

    core = (RAFT_TOP, 5.95)
    ext_wall(out, "lower-east", "z", -ZH, 1, X_REAR, X_FRONT, XPS_BOTTOM, 5.95, LOWER["east"], "wall-east", s, light, ycore=core)
    ext_wall(out, "lower-west", "z", ZH, -1, X_REAR, X_FRONT, XPS_BOTTOM, 5.95, LOWER["west"], "wall-west", s, light, ycore=core)
    ext_wall(out, "lower-south", "x", X_REAR, 1, -ZH, ZH, XPS_BOTTOM, 5.95, LOWER["south"], "wall-south", s, light, ycore=core)
    ext_wall(out, "lower-north", "x", X_FRONT, -1, -ZH, ZH, XPS_BOTTOM, 5.95, LOWER["north"], "wall-north", s, light, ycore=core)
    ext_wall(out, "terrace-parapet-south", "x", X_REAR, 1, -ZH, ZH, 5.95, TERRACE_PARAPET, [], "wall-south", s, light)
    ext_wall(out, "terrace-parapet-east", "z", -ZH, 1, X_REAR, X_TOP_REAR, 5.95, TERRACE_PARAPET, [], "wall-east", s, light, hi=False)
    ext_wall(out, "terrace-parapet-west", "z", ZH, -1, X_REAR, X_TOP_REAR, 5.95, TERRACE_PARAPET, [], "wall-west", s, light, hi=False)
    ext_wall(out, "top-east", "z", -ZH, 1, X_TOP_REAR, X_FRONT, 5.95, PARAPET, TOP["east"], "wall-east", s, dark, hi=False)
    ext_wall(out, "top-west", "z", ZH, -1, X_TOP_REAR, X_FRONT, 5.95, PARAPET, TOP["west"], "wall-west", s, dark, hi=False)
    ext_wall(out, "top-south", "x", X_TOP_REAR, 1, -ZH, ZH, 6.20 if mid else F2, PARAPET, TOP["south"], "wall-south", s, dark)
    ext_wall(out, "cantilever-east", "z", -ZH, 1, X_FRONT, X_TIP, SOFFIT, PARAPET, TOP["east-cant"], "wall-east", s, dark, lo=False, hi=False, bone="cantilever")
    ext_wall(out, "cantilever-west", "z", ZH, -1, X_FRONT, X_TIP, SOFFIT, PARAPET, TOP["west-cant"], "wall-west", s, dark, lo=False, hi=False, bone="cantilever")
    add(box("cantilever-fascia-bottom", X_FASCIA, X_TIP, SOFFIT, F2, -ZI, ZI, axis="x", tone=dark, cls="wall", bone="cantilever", region="wall-north", layer="cladding" if fine else "core", struct=True))
    add(box("cantilever-fascia-top", X_FASCIA, X_TIP, 9.05, PARAPET, -ZI, ZI, axis="x", tone=dark, cls="wall", bone="cantilever", region="wall-north", layer="cladding" if fine else "core", struct=True))

    if fine:
        cuts = [-ZI, -2.05, 0.0, 2.05, ZI]
        front = dict(mat="glass", role="glazing", tone=0.62, region="glazing", bone="cantilever", cls="glass")
        for i in (0, 2, 3):
            add(wall(f"loggia-glass-{i + 1}", "x", X_LOGGIA - 0.06, X_LOGGIA - 0.01, cuts[i], cuts[i + 1], F2, 9.05, **front))
        add(wall("loggia-glass-2", "x", X_LOGGIA - 0.11, X_LOGGIA - 0.06, cuts[1] - 0.1, cuts[2] + 0.1, F2, 9.05, **front))
    else:
        add(wall("loggia-glass", "x", X_LOGGIA - 0.06, X_LOGGIA - 0.01, -ZI, ZI, F2, 9.05, mat="glass", role="glazing", tone=0.62, region="glazing", bone="cantilever", cls="glass", sheet=s == 500))
    rail = dict(mat="glass", role="glazing", tone=0.7, cls="railing", sheet=s >= 200, thermal=False)
    add(box("loggia-railing", X_FASCIA + 0.2, X_FASCIA + 0.22, F2, F2 + 1.05, -ZI, ZI, axis="x", bone="cantilever", **rail))
    add(box("terrace-railing-south", X_REAR + 0.19, X_REAR + 0.21, TERRACE_PARAPET, TERRACE + 1.05, -ZH + 0.19, ZH - 0.19, axis="x", **rail))
    add(box("terrace-railing-east", X_REAR + 0.21, X_TOP_REAR, TERRACE_PARAPET, TERRACE + 1.05, -ZH + 0.19, -ZH + 0.21, axis="z", **rail))
    add(box("terrace-railing-west", X_REAR + 0.21, X_TOP_REAR, TERRACE_PARAPET, TERRACE + 1.05, ZH - 0.21, ZH - 0.19, axis="z", **rail))

    for id, normal, n0, n1, h0, h1, doors, main, f in PARTITIONS:
        if s >= 200 and not main:
            continue
        add(wall(id, normal, n0, n1, h0, h1, f, f + CLEAR, [(a, b, f, f + 2.1) for a, b in doors], mat="plasterboard", tone=0.9, cls="partition"))
        if fine:
            for n, (a, b) in enumerate(doors):
                if b - a <= 0.95:
                    m = (n0 + n1) / 2
                    add(wall(f"{id}-door-{n + 1}", normal, m - 0.0225, m + 0.0225, a, b, f, f + 2.1, mat="door", tone=0.6, role="detail", cls="door"))
    if s <= 200:
        for k, (f, top_level) in enumerate(((F0, F1), (F1, F2), (F2, RF))):
            r = (top_level - f) / (2 * RISERS)
            name = ("ground", "first", "second")[k]
            add(flight(f"stair-{name}-lower-flight", f, r, STAIR_X0, 1, STAIR_ZM1, STAIR_Z1, ground=k == 0))
            add(box(f"stair-{name}-landing", STAIR_X1, STAIR_LAND, f + r * RISERS - 0.18, f + r * RISERS, STAIR_Z0, STAIR_Z1, axis="y", cls="stair", struct=True, tone=0.85))
            add(flight(f"stair-{name}-upper-flight", f + r * RISERS, r, STAIR_X1, -1, STAIR_Z0, STAIR_ZM0))
    if mid:
        for id, x0, x1, z0, z1, f, h, fixed in FURNITURE:
            if fine or fixed:
                add(box(id, x0, x1, f, f + h, z0, z1, axis="y", mat="fitout", role="detail", tone=0.8, cls="furniture"))

    if fine:
        pitch = 0.148
        for i in range(20):
            add(box(f"veranda-board-{i + 1:02d}", X_VERANDA + i * pitch, X_VERANDA + i * pitch + 0.14, 0.122, F0, -ZH, ZH, axis="y", mat="larch", role="detail", tone=0.72, cls="veranda"))
        add(box("veranda-board-21", X_VERANDA + 20 * pitch, X_REAR, 0.122, F0, -ZH, ZH, axis="y", mat="larch", role="detail", tone=0.72, cls="veranda"))
        for j in range(16):
            z = -ZH + 0.05 + j * (2 * ZH - 0.16) / 15
            add(box(f"veranda-joist-{j + 1:02d}", X_VERANDA, X_REAR, 0.0, 0.122, z, z + 0.06, axis="z", mat="larch", role="detail", tone=0.6, cls="veranda"))
        add(box("veranda-step-upper", X_VERANDA - 0.3, X_VERANDA, GARDEN, 0.0, -ZH, ZH, axis="x", mat="larch", role="detail", tone=0.72, cls="veranda"))
        add(box("veranda-step-lower", X_VERANDA - 0.6, X_VERANDA - 0.3, GARDEN, -0.15, -ZH, ZH, axis="y", mat="larch", role="detail", tone=0.72, cls="veranda"))
    elif s == 100:
        add(box("veranda-deck", X_VERANDA, X_REAR, 0.0, F0, -ZH, ZH, axis="y", mat="larch", role="detail", tone=0.72, cls="veranda"))
        add(box("veranda-step-upper", X_VERANDA - 0.3, X_VERANDA, GARDEN, 0.0, -ZH, ZH, axis="x", mat="larch", role="detail", tone=0.72, cls="veranda"))
        add(box("veranda-step-lower", X_VERANDA - 0.6, X_VERANDA - 0.3, GARDEN, -0.15, -ZH, ZH, axis="y", mat="larch", role="detail", tone=0.72, cls="veranda"))
    else:
        add(box("veranda-deck", X_VERANDA, X_REAR, 0.0, F0, -ZH, ZH, axis="y", mat="larch", role="body" if s == 500 else "detail", tone=0.72, cls="veranda"))
        if s == 200:
            add(Part("veranda-steps", "z", -ZH, ZH, [(X_VERANDA, GARDEN), (X_VERANDA, 0.0), (X_VERANDA - 0.3, 0.0), (X_VERANDA - 0.3, -0.15), (X_VERANDA - 0.6, -0.15), (X_VERANDA - 0.6, GARDEN)], mat="larch", role="detail", tone=0.72, cls="veranda"))

    pipe = dict(mat="pipe-steel", tone=0.3, bone="court-fence", cls="pipe", struct=True)
    for i, x in enumerate(ARCH_XS):
        add(Arch(f"court-pipe-{i + 1}", x, n=24 if fine else 16 if s == 100 else 12 if s == 200 else 8, **pipe))
        if fine:
            for side, z in (("east", -PIPE_Z), ("west", PIPE_Z)):
                add(box(f"court-pipe-{i + 1}-plate-{side}", x - 0.12, x + 0.12, PARAPET, PARAPET + 0.015, z - 0.12, z + 0.12, axis="y", mat="pipe-steel", role="detail", tone=0.3, bone="court-fence", cls="pipe"))
    if mid:
        for name, z in (("ridge", 0.0), ("east", -3.0), ("west", 3.0)):
            add(tube(f"court-purlin-{name}", ARCH_XS[0], ARCH_XS[-1], ARCH_CY + math.sqrt(ARCH_R ** 2 - z ** 2), z, PURLIN_D, **pipe))
    t0 = math.asin(PIPE_Z / ARCH_R)
    n = 24 if fine else 16 if s == 100 else 12 if s == 200 else 8
    ts = [-t0 + 2 * t0 * i / n for i in range(n + 1)]
    arc = lambda r: [(ARCH_CY + r * math.cos(t), r * math.sin(t)) for t in ts]
    net = dict(mat="net", role="glazing", tone=0.9, bone="court-fence", cls="net", sheet=True, thermal=False)
    step = 0.5 if fine else 1.0 if s == 100 else 2.0
    add(Part("court-net-barrel", "x", ARCH_XS[0], ARCH_XS[-1], arc(ARCH_R + 0.003) + list(reversed(arc(ARCH_R - 0.003))), decor=grid_decor(ARCH_XS[0], ARCH_XS[-1], PARAPET, ARCH_APEX, -PIPE_Z, PIPE_Z, step) if s <= 200 else None, solidify=False, skip=("front",), **net))
    pts = arc(ARCH_R)
    for i in range(n):
        add(Facet(f"court-net-panel-{i + 1:02d}", ARCH_XS[0], ARCH_XS[-1], pts[i], pts[i + 1], draw=False, **net))
    for name, x in (("south", ARCH_XS[0]), ("north", ARCH_XS[-1])):
        add(Part(f"court-net-gable-{name}", "x", x - 0.003, x + 0.003, arc(ARCH_R), **net))
    if mid:
        add(box("court-hoop-post", -0.5, -0.38, RF, RF + 3.05, -0.06, 0.06, axis="y", mat="pipe-steel", role="detail", tone=0.3, cls="hoop"))
        add(box("court-hoop-arm", -0.38, 0.30, RF + 2.93, RF + 3.05, -0.05, 0.05, axis="z", mat="pipe-steel", role="detail", tone=0.3, cls="hoop"))
        add(box("court-hoop-backboard", 0.30, 0.34, RF + 2.75, RF + 3.65, -0.6, 0.6, axis="x", mat="glass", role="detail", tone=0.85, cls="hoop"))
    if fine:
        add(box("court-hoop-bracket", 0.34, 0.52, RF + 3.03, RF + 3.05, -0.05, 0.05, axis="y", mat="pipe-steel", role="detail", tone=0.3, cls="hoop"))
        cx = 0.34 + 0.15 + 0.225
        circle = lambda r: [(r * math.sin(i * math.pi / 8), cx + r * math.cos(i * math.pi / 8)) for i in range(16)]
        add(Part("court-hoop-ring", "y", RF + 3.03, RF + 3.05, circle(0.235), [circle(0.215)], mat="pipe-steel", role="detail", tone=0.3, cls="hoop"))
    add(box("heat-pump-unit", -3.3, -2.2, RF, RF + 0.95, -3.6, -3.1, axis="z", mat="casing", role="detail" if s < 500 else "body", tone=0.75, cls="equipment", region="heat-pump"))
    return out


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
HATCH_OF = {"concrete": "concrete", "mineral-wool": "insulation", "xps": "insulation", "soil": "soil", "gravel": "soil", "lawn": "soil", "larch": "timber"}
HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 1.0), ("insulation", "Insulation", "Dämmung", "cross", 45, 1.2), ("soil", "Ground", "Erdreich", "lines", 45, 1.6), ("timber", "Timber", "Holz", "lines", 0, 0.8)],
    100: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 0.8), ("insulation", "Insulation", "Dämmung", "cross", 45, 0.9), ("soil", "Ground", "Erdreich", "lines", 45, 1.2), ("timber", "Timber", "Holz", "lines", 0, 0.6)],
    200: [], 500: [],
}


def role2d(p, s):
    """🖋️ The line role a part is drawn with at a scale."""
    if p.role == "ground" or s == 500:
        return "body"
    return p.role


def geom(g, ox, oy):
    """✏️ A projected outline as the geometry members of a shape."""
    if g[0] == "rect":
        _, x0, y0, x1, y1 = g
        return {"kind": "rect", "x": R(min(x0, x1) - ox), "y": R(min(y0, y1) - oy), "w": R(abs(x1 - x0)), "h": R(abs(y1 - y0))}
    _, ring, holes = g
    if not holes:
        return {"kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in ring], "closed": True}
    d = " ".join("M " + " L ".join(f"{R(x - ox)} {R(y - oy)}" for x, y in r) + " Z" for r in [ring] + holes)
    return {"kind": "path", "d": d}


def bbox(gs):
    """🔲 The bounding box of projected outlines."""
    xs, ys = [], []
    for g in gs:
        if g[0] == "rect":
            xs += [g[1], g[3]]
            ys += [g[2], g[4]]
        else:
            xs += [p[0] for p in g[1]]
            ys += [p[1] for p in g[1]]
    return (min(xs), min(ys), max(xs), max(ys))


def covers(g, b):
    """🙈 Whether an opaque projected outline covers a box completely."""
    x0, y0, x1, y1 = b
    if g[0] == "rect":
        return min(g[1], g[3]) <= x0 + 1e-9 and max(g[1], g[3]) >= x1 - 1e-9 and min(g[2], g[4]) <= y0 + 1e-9 and max(g[2], g[4]) >= y1 - 1e-9
    _, ring, holes = g
    cx, cy = (x0 + x1) / 2 + 1.3e-4, (y0 + y1) / 2 + 0.7e-4
    inside = False
    for r in [ring] + holes:
        for n in range(len(r)):
            (ax, ay), (bx, by) = r[n], r[(n + 1) % len(r)]
            if (ay > cy) != (by > cy) and cx < ax + (cy - ay) * (bx - ax) / (by - ay):
                inside = not inside
            if min(ax, bx) < x1 - 1e-9 and max(ax, bx) > x0 + 1e-9 and min(ay, by) < y1 - 1e-9 and max(ay, by) > y0 + 1e-9:
                return False
    return inside


def render(parts, view, s, facing="forward", plane=None, drawing=False):
    """🖼️ The shapes of one view of the parts: painter's order from far to near, parts wholly hidden behind one nearer opaque part left out, cut faces on top with the hatch of their material."""
    d, px, py, sg = VIEW[view]
    sign = sg if facing == "forward" else -sg
    items = []
    for p in parts:
        if not p.draw or (view in p.skip and plane is None):
            continue
        lo, hi = p.rng(d)
        near, far = min(sign * lo, sign * hi), max(sign * lo, sign * hi)
        if plane is None:
            cuts, beyond, full = [], p.proj(view), True
        else:
            cuts, beyond, full = p.section(view, plane + EPS, sign)
            if not cuts and not beyond:
                continue
            near = max(near, sign * plane)
        items.append([near, far, p, cuts, beyond, full])
    occluders = [(far, g) for near, far, p, cuts, beyond, full in items if full and p.opaque for g in beyond]
    kept, culled = [], []
    for it in items:
        near, far, p, cuts, beyond, full = it
        if beyond and not cuts:
            b = bbox(beyond)
            if any(ofar <= near + 1e-9 and covers(g, b) for ofar, g in occluders if g is not beyond[0]):
                culled.append(it)
                continue
        kept.append(it)
    if plane is None:
        seen = {it[2].region for it in kept}
        for it in culled:
            if it[2].region and it[2].region not in seen:
                seen.add(it[2].region)
                kept.append(it)
    kept.sort(key=lambda it: (-it[0], -it[1]))
    shapes = []
    dark = s >= 200
    for n, (near, far, p, cuts, beyond, full) in enumerate(kept):
        ox, oy = ORG[p.bone] if view == "elevation" else (0.0, 0.0)
        role = "ground" if drawing and p.role == "ground" else role2d(p, s)
        base = {"bone": p.bone, "role": role, "filled": True, "tone": p.tone, "material": p.mat}
        if p.role == "ground":
            base["penMm"] = PENS[s]["ground"]
        if p.region:
            base["region"] = p.region
        pen = base.get("penMm") or PENS[s][role] or 0.1
        need = THIN_AS_LINE_M.get(s, 0.0)
        for m, g in enumerate(beyond):
            id = p.id if m == 0 else f"{p.id}-far-{m}"
            b = bbox([g])
            w, h = b[2] - b[0], b[3] - b[1]
            if min(w, h) < need and (g[0] == "rect" or len(g[1]) == 4 or isinstance(p, Arch)):
                line = [((b[0] + b[2]) / 2, b[1]), ((b[0] + b[2]) / 2, b[3])] if w < h else [(b[0], (b[1] + b[3]) / 2), (b[2], (b[1] + b[3]) / 2)]
                shapes.append({"id": id, **base, "filled": False, "penMm": max(pen, 0.13, round(min(w, h) * 1000 / s, 3)), "z": n + 1, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
                continue
            shapes.append({"id": id, **base, "z": n + 1, **geom(g, ox, oy)})
        if p.decor and beyond:
            for m, line in enumerate(p.decor(view, plane, sign)):
                shapes.append({"id": f"{p.id}-line-{m + 1}", "bone": p.bone, "role": "texture" if PENS[s]["texture"] else "detail" if PENS[s]["detail"] else "body", "filled": False, "tone": 0.35, "z": n + 1.5, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
        for m, g in enumerate(cuts):
            b = bbox([g])
            w, h = b[2] - b[0], b[3] - b[1]
            if min(w, h) < CUT_AS_LINE_M.get(s, 0.0) and (g[0] == "rect" or len(g[1]) == 4):
                line = [((b[0] + b[2]) / 2, b[1]), ((b[0] + b[2]) / 2, b[3])] if w < h else [(b[0], (b[1] + b[3]) / 2), (b[2], (b[1] + b[3]) / 2)]
                shapes.append({"id": f"{p.id}-cut-{m + 1}", **base, "filled": False, "penMm": max(pen, 0.13), "z": len(kept) + n + 2, "cut": True, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
                continue
            c = {"id": f"{p.id}-cut-{m + 1}", **base, "z": len(kept) + n + 2, "cut": True, **geom(g, ox, oy)}
            if role != "glazing":
                if dark:
                    c["tone"] = 0.22
                elif p.mat in HATCH_OF:
                    c["hatch"] = HATCH_OF[p.mat]
            shapes.append(c)
    return shapes


PLAN_UP = 1
THIN_AS_LINE_M = {50: 0.012, 100: 0.03, 200: 0.1, 500: 0.25}
CUT_AS_LINE_M = {500: 0.1}
STOREY_NUMBER = {"ground-floor": 0, "first-floor": 1, "second-floor": 2}
FIGURE_MM = 1.8
FIGURE_AT_MM = {50: 2.5, 100: 1.8, 200: 1.8, 500: 1.8}
NAME_MM = {50: 3.5, 100: 2.5, 200: 2.0}
AREA_MM = {50: 2.5, 100: 1.8, 200: 1.8}
COMPACT_NAME_MM = {50: 3.0, 100: 2.0}
COMPACT_AREA_MM = {50: 2.0, 100: 1.5}
CAP = 0.74
LINE_GAP_MM = 0.9
FIGURE_GAP_MM = 0.6
LEGEND_PITCH_MM = 2.8
CUTS_X = (SECTION_B_X, SECTION_C_X)
FLOOR_LEVEL_AT = {"ground-floor": (7.8, 3.0), "first-floor": (4.0, 3.05), "second-floor": (3.0, 3.05)}


def label(id, x, y, en, de=None, size=FIGURE_MM, anchor="middle", turn=False, bold=False):
    """🔤 A text of a drawing in both languages: `(x, y)` is the anchor on the baseline in the metres of the forward view, `size` the paper height in millimetres; `turn` stands it upright, readable from the right."""
    d = {"kind": "text", "id": id, "x": R(x), "y": R(y), "text": T(en, en if de is None else de), "sizeMm": size, "anchor": anchor}
    if turn:
        d["rotationDeg"] = 90
    if bold:
        d["weight"] = "bold"
    return d


def centred(id, s, cx, cy, en, de=None, size=None, turn=False, bold=False, mirror=False):
    """🎯 A text whose capital box is centred on a point; in a reverse drawing an upright text keeps its capitals towards the paper left."""
    size = size or FIGURE_AT_MM[s]
    u = s / 1000 * CAP * size / 2
    return label(id, cx + (-u if mirror else u), cy, en, de, size, "middle", True, bold) if turn else label(id, cx, cy - u, en, de, size, "middle", False, bold)


def metres(v):
    """📐 A length in metres with two decimals, English with the dot, German with the comma."""
    en = f"{abs(v):.2f}"
    return en, en.replace(".", ",")


def height(v):
    """🔺 A level in metres above the finished ground floor with its sign."""
    if abs(v) < 5e-3:
        return "±0.00", "±0,00"
    en, de = metres(v)
    sign = "+" if v > 0 else "−"
    return sign + en, sign + de


def square_metres(a):
    """🟦 An area in square metres with one decimal."""
    en = f"{a:.1f} m²"
    return en, en.replace(".", ",")


def stroke(id, pts, s, closed=False, pen=None):
    """〰️ An annotation line of a drawing in the frame of the site bone."""
    role = "detail" if PENS[s]["detail"] else "body"
    d = {"id": id, "bone": "site", "role": role, "filled": False, "tone": 0.1, "z": 9000, "kind": "poly", "points": [[R(x), R(y)] for x, y in pts], "closed": closed}
    if pen:
        d["penMm"] = pen
    return d


def chain(id, s, stops, at, along_x=True, mirror=False, avoid=()):
    """📏 A dimension chain through the stops along one paper axis at the offset `at`, with ticks and the lengths in metres: the figure of a horizontal chain stands above its line, the figure of a vertical chain is turned and stands on the paper left of its line, in a reverse drawing too; a figure that would lie on one of the `avoid` positions (the cut lines of the sections) moves to the middle of the longer free part of its segment."""
    out = []
    pt = (lambda v, o=0.0: (v, at + o)) if along_x else (lambda v, o=0.0: (at + o, v))
    out.append(stroke(f"{id}-line", [pt(stops[0]), pt(stops[-1])], s, pen=0.13))
    k = s / 50
    u = s / 1000
    for n, v in enumerate(stops):
        out.append(stroke(f"{id}-tick-{n + 1}", [pt(v, -0.12 * k), pt(v, 0.12 * k)], s, pen=0.13))
    for n in range(len(stops) - 1):
        en, de = metres(stops[n + 1] - stops[n])
        need = ((0.66 * (len(en) - 1) + 0.24) * FIGURE_AT_MM[s] * 1.04 + 1.0) * u
        lo, hi = sorted((stops[n], stops[n + 1]))
        for a in avoid:
            if lo < a < hi and abs((lo + hi) / 2 - a) < need / 2:
                lo, hi = (lo, a) if a - lo > hi - a else (a, hi)
        if hi - lo < need:
            continue
        mid = (lo + hi) / 2
        if along_x:
            out.append(label(f"{id}-text-{n + 1}", mid, at + FIGURE_GAP_MM * u, en, de, FIGURE_AT_MM[s]))
        else:
            out.append(label(f"{id}-text-{n + 1}", at + (1 if mirror else -1) * FIGURE_GAP_MM * u, mid, en, de, FIGURE_AT_MM[s], turn=True))
    return out


def level(id, s, x, y, towards=1):
    """🔺 A level mark with its height above the finished ground floor; the mark runs from `x` towards +x or -x of the forward view and carries its figure above its line behind the triangle."""
    k = towards * s / 50
    en, de = height(y - F0)
    return [stroke(f"{id}-mark", [(x, y), (x + 1.1 * k, y)], s, pen=0.13), stroke(f"{id}-tri", [(x + 0.15 * k, y + 0.18 * abs(k)), (x + 0.3 * k, y), (x + 0.45 * k, y + 0.18 * abs(k))], s, closed=True, pen=0.13), label(f"{id}-text", x + 0.525 * k, y + FIGURE_GAP_MM * s / 1000, en, de, FIGURE_AT_MM[s], "start" if towards > 0 else "end")]


def arc(cx, cy, r, a0, a1, n=10):
    """🌙 Points of a circular arc in degrees."""
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def north_arrow(s, x, z):
    """🧭 The north arrow of a plan: north is +x, the street side."""
    k = s / 50
    return [stroke("north-arrow-shaft", [(x, z), (x + 1.4 * k, z)], s, pen=0.18), stroke("north-arrow-head", [(x + 1.0 * k, z + 0.25 * k), (x + 1.4 * k, z), (x + 1.0 * k, z - 0.25 * k)], s, pen=0.18), label("north-arrow-text", x + 1.7 * k, z - s / 1000 * CAP * 2.5 / 2, "N", size=2.5, anchor="start")]


def stacked(id, s, cx, cz, name, area, name_mm, area_mm, turn=False, bold=False):
    """🏷️ A name and, below it in the smaller size, its area as two texts around a centre; `turn` stands both upright side by side, the name on the left."""
    u = s / 1000
    a, b = (LINE_GAP_MM + CAP * name_mm) / 2 * u, (LINE_GAP_MM + CAP * area_mm) / 2 * u
    if turn:
        return [centred(f"{id}-name", s, cx - b, cz, *name, size=name_mm, turn=True, bold=bold), centred(f"{id}-area", s, cx + a, cz, *area, size=area_mm, turn=True)]
    return [centred(f"{id}-name", s, cx, cz + b, *name, size=name_mm, bold=bold), centred(f"{id}-area", s, cx, cz - a, *area, size=area_mm)]


def plan_margins(s):
    """📐 Where the outer annotations of a floor plan or roof plan stand: z of the length chain, x of the width chain and the place (x, z) of the north arrow; at 1:500 they hug the plot as in the site plan."""
    if s == 500:
        return (-PLOT_ZH - 3.0, PLOT_X0 - 3.0, (6.0, PLOT_ZH + 4.0))
    return (-ZH - 1.6 * s / 50, X_VERANDA - 0.6 - 1.2 * s / 50, (X_TIP + 1.0, ZH + 1.6 * s / 50))


def room_notes(s, storey):
    """🚪 The lettering of the rooms of a storey: at 1:50 and 1:100 the full name with the area below it, at 1:200 and 1:500 the room number with a legend of numbers, names and areas below the plan."""
    out = []
    u = s / 1000
    foot = plan_margins(s)[0] if s == 500 else -PLOT_ZH
    for n, (en, de, cx, cz, a, how) in enumerate(ROOMS[storey]):
        id, number = f"room-{n + 1}", f"{STOREY_NUMBER[storey]}.{n + 1}"
        if s >= 200:
            nx, nz = how.get("number_500" if s == 500 else "number", (cx, cz))
            out.append(centred(f"{id}-number", s, nx, nz, number, turn=s == 500 and how.get("turn", False)))
            aen, ade = square_metres(a)
            out.append(label(f"{id}-legend", PLOT_X0, foot - (3.0 + (n + 2) * LEGEND_PITCH_MM) * u, f"{number} {en} {aen}", f"{number} {de} {ade}", anchor="start"))
            continue
        compact = how.get("compact") or (s in how.get("compact_at", ()))
        name_mm, area_mm = (COMPACT_NAME_MM[s], COMPACT_AREA_MM[s]) if compact else (NAME_MM[s], AREA_MM[s])
        if "name" in how:
            (x1, z1, t1), (x2, z2, t2) = how["name"], how["area"]
            out.append(centred(f"{id}-name", s, x1, z1, en, de, size=name_mm, turn=t1))
            out.append(centred(f"{id}-area", s, x2, z2, *square_metres(a), size=area_mm, turn=t2))
        else:
            out += stacked(id, s, cx, cz, (en, de), square_metres(a), name_mm, area_mm, how.get("turn", False))
    if s >= 200:
        out.append(label("room-legend-title", PLOT_X0, foot - (3.0 + LEGEND_PITCH_MM) * u, "Rooms", "Räume", anchor="start", bold=True))
    return out


def plan_notes(s, storey, f):
    """🗒️ The annotations of a floor plan: room names with areas, door swings, the stair arrow, the outline of the storey above, dimension chains, the level and the north arrow."""
    out = room_notes(s, storey)
    if s <= 100:
        for id, normal, n0, n1, h0, h1, doors, main, level_ in PARTITIONS:
            if level_ != f:
                continue
            for n, (a, b) in enumerate(doors):
                if b - a > 0.95:
                    continue
                m, w = (n0 + n1) / 2, b - a
                pts = [(m + w * math.cos(t), a + w * math.sin(t)) for t in [math.pi / 2 * i / 8 for i in range(9)]] if normal == "x" else [(a + w * math.cos(t), m + w * math.sin(t)) for t in [math.pi / 2 * i / 8 for i in range(9)]]
                hinge = (m, a) if normal == "x" else (a, m)
                out.append(stroke(f"{id}-swing-{n + 1}", [hinge] + pts, s, pen=0.13))
    r_up = f + 1.0
    zc = (STAIR_ZM1 + STAIR_Z1) / 2
    out.append(stroke("stair-arrow", [(STAIR_X0 - 0.3, zc), (STAIR_X0 + 5 * GOING, zc)], s, pen=0.13))
    out.append(stroke("stair-arrow-head", [(STAIR_X0 + 5 * GOING - 0.2, zc + 0.12), (STAIR_X0 + 5 * GOING, zc), (STAIR_X0 + 5 * GOING - 0.2, zc - 0.12)], s, pen=0.13))
    if s <= 200:
        out.append(stroke("stair-break", [(STAIR_X0 + (r_up - f) / ((F1 - F0) / 18) * GOING - 0.1, STAIR_ZM1), (STAIR_X0 + (r_up - f) / ((F1 - F0) / 18) * GOING + 0.1, STAIR_Z1)], s, pen=0.13))
    if f < F2:
        ring = [(X_TOP_REAR, -ZH), (X_TIP, -ZH), (X_TIP, ZH), (X_TOP_REAR, ZH)]
        dashes = []
        for i in range(4):
            (ax, ay), (bx, by) = ring[i], ring[(i + 1) % 4]
            length = math.hypot(bx - ax, by - ay)
            m = int(length / (0.5 * s / 50))
            for j in range(0, m, 2):
                dashes.append(f"M {R(ax + (bx - ax) * j / m)} {R(ay + (by - ay) * j / m)} L {R(ax + (bx - ax) * (j + 1) / m)} {R(ay + (by - ay) * (j + 1) / m)}")
        out.append({"id": "overhead-top-storey", "bone": "site", "role": "detail", "filled": False, "tone": 0.1, "z": 9000, "penMm": 0.13, "kind": "path", "d": " ".join(dashes)})
    x_stops = sorted({X_REAR, X_FRONT} | ({X_TOP_REAR, X_TIP} if f == F2 else set()))
    length_at, width_at, north_at = plan_margins(s)
    out += chain("dim-length", s, x_stops, length_at, avoid=CUTS_X)
    out += chain("dim-width", s, [-ZH, -ZI, ZI, ZH] if s <= 200 else [-ZH, ZH], width_at, False, avoid=(SECTION_A_Z,))
    if s <= 100:
        stops = {X_TOP_REAR if f == F2 else X_REAR, X_TIP if f == F2 else X_FRONT}
        for o in (LOWER["east"] if f < F2 else TOP["east"] + TOP["east-cant"]):
            if o[2] < f + 1.0 < o[3]:
                stops |= {o[0], o[1]}
        out += chain("dim-openings", s, sorted(stops), -ZH - 0.8 * s / 50, avoid=CUTS_X)
    out.append(centred("floor-level", s, *FLOOR_LEVEL_AT[storey], *height(f - F0)))
    out += north_arrow(s, *north_at)
    return out


def court_lines(s):
    """🏀 The markings of the basketball half-court on the roof."""
    out = []
    x0, x1, zc = COURT_X0 + 0.25, COURT_X1 - 0.6, ZI - 0.15
    bx = 0.715
    out.append(stroke("court-boundary", [(x0, -zc), (x1, -zc), (x1, zc), (x0, zc)], s, closed=True, pen=0.18))
    out.append(stroke("court-key", [(x0, -2.45), (x0 + 5.8, -2.45), (x0 + 5.8, 2.45), (x0, 2.45)], s, pen=0.18))
    out.append(stroke("court-free-throw-circle", arc(x0 + 5.8, 0, 1.8, -90, 90, 16), s, pen=0.18))
    out.append(stroke("court-arc", [(x0, -3.9)] + arc(bx, 0, 3.9, -90, 90, 20) + [(x0, 3.9)], s, pen=0.18))
    out.append(stroke("court-no-charge", arc(bx, 0, 1.25, -90, 90, 12), s, pen=0.18))
    return out


def roof_notes(s):
    """🗒️ The annotations of the roof plan: the court named beside the roof (its net fills the court itself), the roof terrace, the levels, the chains and north."""
    out = court_lines(s)
    u = s / 1000
    width = metres(2 * ZI)
    length = metres(COURT_X1 - COURT_X0)
    out += stacked("court", s, 5.0, ZH + 4.2 * u, ("Sports court", "Sportplatz"), tuple(f"{l} × {w} m" for l, w in zip(length, width)), NAME_MM[s], AREA_MM[s])
    out += stacked("terrace", s, -7.85, 0.8, ("Roof terrace", "Dachterrasse"), square_metres(ROOMS["second-floor"][7][4]), NAME_MM[s], AREA_MM[s])
    out.append(centred("terrace-level", s, -7.85, -1.6, *height(TERRACE - F0)))
    out.append(centred("roof-level", s, -2.25, -0.6, *height(RF - F0)))
    out += chain("dim-length", s, [X_REAR, X_TOP_REAR, COURT_X0, X_TIP], -ZH - 1.6 * s / 50, avoid=CUTS_X)
    out += chain("dim-width", s, [-ZH, ZH], X_VERANDA - 0.6 - 1.2 * s / 50, False, avoid=(SECTION_A_Z,))
    out += north_arrow(s, X_TIP + 1.0, ZH + 1.6 * s / 50)
    return out


def site_notes(s):
    """🗒️ The annotations of the site plan: the name of the house, plot, street, garden, access, levels, chains and north."""
    out = [stroke("plot-boundary", [(PLOT_X0, -PLOT_ZH), (X_STREET, -PLOT_ZH), (X_STREET, PLOT_ZH), (PLOT_X0, PLOT_ZH)], s, closed=True, pen=0.25)]
    out.append(stroke("site-access", [(15.6, 2.05), (10.6, 2.05)], s, pen=0.25))
    out.append(stroke("site-access-head", [(11.6, 2.75), (10.6, 2.05), (11.6, 1.35)], s, pen=0.25))
    u = s / 1000
    out.append(label("site-name", PLOT_X0, PLOT_ZH + 1.5 * u, "Street House with Rooftop Court", "Stadthaus mit Dachsportfeld", size=2.5, anchor="start", bold=True))
    out.append(centred("site-garden", s, -17.5, 3.0, "Garden", "Garten"))
    out.append(centred("site-garden-level", s, -17.5, -3.0, *height(GARDEN - F0)))
    out.append(centred("site-street", s, (X_KERB + PLOT_X1) / 2, -4.5, "Street", "Strasse", turn=True))
    out.append(centred("site-street-level", s, (X_KERB + PLOT_X1) / 2, 5.5, *height(-F0), turn=True))
    out.append(centred("site-terrace-level", s, -7.9, 0.0, *height(TERRACE - F0)))
    out.append(centred("site-roof-level", s, -3.5, 0.8, *height(RF - F0)))
    out += chain("dim-plot-length", s, [PLOT_X0, X_VERANDA, X_REAR, X_FRONT, X_STREET], -PLOT_ZH - 3.0)
    out += chain("dim-plot-width", s, [-PLOT_ZH, -ZH, ZH, PLOT_ZH], PLOT_X0 - 3.0, False)
    out += north_arrow(s, 6.0, PLOT_ZH + 4.0)
    return out


def height_notes(s, front, mirror=False, storeys=False):
    """🗒️ The heights of a section or an elevation: level marks of the floors, the court and the crown of the pipes on one side, on the other the chains of the heights above the ground at the entrance (the storey heights in a section, parapet and fence in an elevation, and the overall height)."""
    out = []
    k = s / 50
    top = RF + FENCE_H
    marks, towards, chains = (ZH + 0.5 * k, 1, -ZH) if front else (X_VERANDA - 1.0 - 0.2 * k, -1, X_TIP)
    for n, y in enumerate((F0, F1, F2, RF, top) if s <= 200 else (F0, RF, top)):
        out += level(f"level-{n + 1}", s, marks, y, towards)
    if s <= 200:
        out += chain("dim-heights", s, [F0, F1, F2, RF, top] if storeys else [0.0, PARAPET, top], chains - towards * 0.35 * k, False, mirror)
    out += chain("dim-height", s, [0.0, top], chains - towards * (0.7 if s <= 200 else 0.35) * k, False, mirror)
    return out


def drawings_of(parts, s):
    """📚 The architectural drawing set of a scale, every drawing derived from the solids of that scale."""
    out = []

    def add(id, kind, en, de, view, facing="forward", plane=None, label=None, storey=None, notes=()):
        d = {"id": id, "kind": kind, "title": T(en, de), "viewpoint": view, "facing": facing}
        if plane is not None:
            d["section"] = {"plane": plane, "label": T(*label) if isinstance(label, tuple) else T(label, label)}
        if storey:
            d["storey"] = storey
        d["geometry"] = render(parts, view, s, facing, plane, True) + list(notes)
        out.append(d)

    if s == 500:
        add("site-plan", "site-plan", "Site plan", "Lageplan", "plan", notes=site_notes(s))
    add("ground-floor-plan", "floor-plan", "Ground floor plan", "Grundriss Erdgeschoss", "plan", plane=R(F0 + 1.0), label=("GF", "EG"), storey="ground-floor", notes=plan_notes(s, "ground-floor", F0))
    add("first-floor-plan", "floor-plan", "First floor plan", "Grundriss 1. Obergeschoss", "plan", plane=R(F1 + 1.0), label=("1F", "1.OG"), storey="first-floor", notes=plan_notes(s, "first-floor", F1))
    add("second-floor-plan", "floor-plan", "Second floor plan", "Grundriss 2. Obergeschoss", "plan", plane=R(F2 + 1.0), label=("2F", "2.OG"), storey="second-floor", notes=plan_notes(s, "second-floor", F2))
    if s <= 200:
        add("roof-plan", "roof-plan", "Roof plan with the court", "Dachaufsicht mit Sportfeld", "plan", notes=roof_notes(s))
    add("section-a", "section", "Longitudinal section A-A", "Längsschnitt A-A", "elevation", plane=SECTION_A_Z, label="A-A", notes=height_notes(s, False, storeys=True))
    if s <= 200:
        add("section-b", "section", "Cross section B-B through the stair", "Querschnitt B-B durch die Treppe", "front", plane=SECTION_B_X, label="B-B", notes=height_notes(s, True, storeys=True))
        add("section-c", "section", "Cross section C-C through the cantilever", "Querschnitt C-C durch die Auskragung", "front", plane=SECTION_C_X, label="C-C", notes=height_notes(s, True, storeys=True))
    add("east-elevation", "elevation", "East elevation", "Ansicht Ost", "elevation", notes=height_notes(s, False))
    add("west-elevation", "elevation", "West elevation", "Ansicht West", "elevation", "reverse", notes=height_notes(s, False, True))
    add("north-elevation", "elevation", "North elevation (street)", "Ansicht Nord (Strasse)", "front", notes=height_notes(s, True))
    add("south-elevation", "elevation", "South elevation (garden)", "Ansicht Süd (Garten)", "front", "reverse", notes=height_notes(s, True, True))
    return out


MATERIALS = [
    ("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.6, 2500, 2.3, 1000, 33e9, "en-1992-1-1"),
    ("mineral-wool", "Mineral wool 035", "Mineralwolle 035", 0.9, 0.5, 100, 0.035, 840, None, "en-iso-10456"),
    ("xps", "Extruded polystyrene under the raft", "XPS unter der Bodenplatte", 0.9, 0.5, 35, 0.036, 1450, None, "en-iso-10456"),
    ("cladding", "Ventilated fibre-cement and render facade skin", "Hinterlüftete Faserzement- und Putzfassade", 0.9, 0.5, 1800, 0.8, 1000, None, "en-iso-10456"),
    ("glass", "Triple glazing 4-16-4-16-4, argon, low-e", "Dreifachverglasung 4-16-4-16-4, Argon, Low-E", 0.84, 0.15, 640, 0.03, 750, 70e9, "en-iso-10077-1"),
    ("aluminium", "Thermally broken aluminium frame, anthracite", "Thermisch getrennter Aluminiumrahmen, anthrazit", 0.85, 0.7, 2700, 160, 880, 70e9, "en-iso-10077-1"),
    ("door", "Insulated door leaf, oak veneer", "Gedämmtes Türblatt, Eiche furniert", 0.9, 0.6, 450, 0.13, 1600, None, "en-iso-10456"),
    ("screed", "Cement screed on impact-sound insulation", "Zementestrich auf Trittschalldämmung", 0.9, 0.6, 1400, 1.4, 1000, None, "en-iso-10456"),
    ("plasterboard", "Plasterboard partition on metal studs", "Gipskarton-Ständerwand", 0.9, 0.4, 400, 0.25, 1000, None, "en-iso-10456"),
    ("court-surface", "EPDM sports surface on drainage screed", "EPDM-Sportbelag auf Drainestrich", 0.92, 0.75, 1200, 0.25, 1500, None, "en-14877"),
    ("fitout", "Joinery, sanitary ware and furniture", "Schreinerarbeiten, Sanitär und Möbel", 0.9, 0.5, 250, 0.14, 1600, None, "en-iso-10456"),
    ("larch", "Larch decking and substructure", "Lärchenholz, Dielen und Unterkonstruktion", 0.9, 0.6, 590, 0.13, 1600, 11e9, "en-338"),
    ("pipe-steel", "Steel pipe S355, cobalt blue RAL 5013", "Stahlrohr S355, kobaltblau RAL 5013", 0.9, 0.8, 7850, 50, 450, 210e9, "en-10210-2"),
    ("net", "Knotless polyamide ball-stop and safety net, mesh 45 mm", "Knotenloses Polyamid-Ballfang- und Schutznetz, Masche 45 mm", 0.9, 0.3, 15, 0.25, 1700, None, "en-1263-1"),
    ("casing", "Powder-coated steel casing of the heat pump", "Pulverbeschichtetes Stahlgehäuse der Wärmepumpe", 0.85, 0.5, 180, 50, 450, None, "ecodesign-813-2013"),
    ("soil", "Compacted subsoil", "Gewachsener Boden", 0.93, 0.8, 1800, 1.5, 1000, None, "en-iso-13370"),
    ("gravel", "Gravel sub-base", "Kiestragschicht", 0.9, 0.7, 1900, 2.0, 1000, None, "en-iso-13370"),
    ("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1500, 1.2, 1200, None, "en-iso-13370"),
    ("paving", "Concrete pavers on a gravel bed", "Betonpflaster auf Kiesbett", 0.9, 0.65, 2200, 1.6, 1000, None, "en-iso-13370"),
    ("asphalt", "Asphalt carriageway with kerb", "Asphaltfahrbahn mit Bordstein", 0.93, 0.9, 2300, 0.7, 1000, None, "en-iso-13370"),
]
DENSITY = {m[0]: m[5] for m in MATERIALS}
REFERENCES = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m², balconies 4.0 kN/m², category C4 areas for physical activities 5.0 kN/m²)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m² on the flat roof)."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m²)."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Eurocode 2, Part 1-1: C30/37, E_cm 33 GPa; deflection limit span/250 under quasi-permanent loads (7.4.1); deep beams (5.3.1, 9.7)."),
    ("en-10210-2", "EN 10210-2:2019 Hot finished steel structural hollow sections: CHS 114.3 x 5 (A 17.2 cm², I 257 cm⁴, 13.5 kg/m), CHS 60.3 x 4 (5.55 kg/m), S355."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance, calculation methods (surface resistances 0.13 and 0.04 m²K/W)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, tabulated design values of hygrothermal properties."),
    ("en-iso-10077-1", "EN ISO 10077-1:2017 Thermal performance of windows: triple glazing with two low-e coatings and argon, U_g about 0.6 W/m²K."),
    ("en-iso-13370", "EN ISO 13370:2017 Thermal performance of buildings, heat transfer via the ground (ground conductivities)."),
    ("en-iso-13786", "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics (areal heat capacity)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise at most 0.19 m (here 0.172 and 0.175), going at least 0.26 m (here 0.28), step rule 2R + G = 0.59 to 0.65 m, clear width 1.00 m."),
    ("din-1356-1", "DIN 1356-1:1995 Building drawings, types of drawings, contents and basic principles of presentation (scales, line groups, symbols for doors, windows and stairs)."),
    ("fiba-rules", "FIBA Official Basketball Rules 2022 and FIBA 3x3 rules: court width 15 m, free-throw line 5.80 m from the end line, restricted area 4.90 m wide, ring at 3.05 m; the roof court is a recreational half-court of 15 m length on the 9 m wide roof with a reduced arc."),
    ("en-1263-1", "EN 1263-1:2014 Temporary works equipment, safety nets, safety requirements and test methods (net as fall protection of the court edge)."),
    ("en-14877", "EN 14877:2013 Synthetic surfaces for outdoor sports areas."),
    ("en-338", "EN 338:2016 Structural timber, strength classes (larch C24, mean density 590 kg/m³ for decking)."),
    ("ecodesign-813-2013", "Commission Regulation (EU) No 813/2013, ecodesign of space heaters: air-to-water heat pump of about 9 kW heating capacity with about 2.8 kW electrical input at the design point (catalogue-typical)."),
    ("neufert", "Neufert, Bauentwurfslehre, 42nd edition 2019: room sizes of dwellings, door 0.90 x 2.10 m, storey heights, kitchen and bathroom fittings."),
]
REGIONS = [
    ("wall-north", "North facade (street)", "Nordfassade (Strasse)", "wall", "vertical-plate", 0.5, "walls", 0.0),
    ("wall-south", "South facade (garden)", "Südfassade (Garten)", "wall", "vertical-plate", 0.5, "walls", 1.0),
    ("wall-east", "East facade", "Ostfassade", "wall", "vertical-plate", 0.5, "walls", 0.5),
    ("wall-west", "West facade", "Westfassade", "wall", "vertical-plate", 0.5, "walls", 0.3),
    ("glazing", "Triple glazing of windows, loggia front and roof hatch", "Dreifachverglasung von Fenstern, Loggiafront und Dachluke", "glazing", "vertical-plate", 0.5, "glass", 0.4),
    ("roof", "Flat roofs: court and roof terrace", "Flachdächer: Sportfeld und Dachterrasse", "surface", "horizontal-plate-up", 1.0, "roof", 1.0),
    ("cantilever-soffit", "Floor of the cantilever: exposed soffit and loggia deck", "Boden der Auskragung: freie Untersicht und Loggiaboden", "surface", "horizontal-plate-down", 0.05, "soffit", 0.0),
    ("terrain", "Terrain: lawn, paving and street", "Gelände: Rasen, Belag und Strasse", "surface", "horizontal-plate-up", 0.9, None, 0.7),
    ("heat-pump", "Air-to-water heat pump, outdoor unit on the roof", "Luft-Wasser-Wärmepumpe, Aussengerät auf dem Dach", "surface", "vertical-plate", 0.8, None, 0.8),
]
LAYERS = {
    "walls": [("core", "Concrete wall 200 mm", "Betonwand 200 mm", "masonry", "concrete", 0.20, 0.087, 500000), ("insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("cladding", "Facade skin 40 mm", "Fassadenhaut 40 mm", "shell", "cladding", 0.04, 0.05, 72000)],
    "roof": [("roof-slab", "Concrete slab 250 mm", "Betondecke 250 mm", "masonry", "concrete", 0.25, 0.109, 625000), ("roof-insulation", "Insulation 160 mm", "Dämmung 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("roof-surface", "Sports surface 40 mm", "Sportbelag 40 mm", "shell", "court-surface", 0.04, 0.16, 72000)],
    "soffit": [("soffit-slab", "Concrete slab 250 mm", "Betondecke 250 mm", "masonry", "concrete", 0.25, 0.109, 625000), ("soffit-insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("soffit-cladding", "Outer lining: soffit panel 40 mm, larch deck of the loggia", "Äussere Bekleidung: Untersichtsplatte 40 mm, Lärchendeck der Loggia", "shell", "cladding", 0.04, 0.05, 72000)],
    "glass": [("glass-unit", "Triple glazing unit 48 mm", "Dreifachglas 48 mm", "glass", "glass", 0.05, 1.5, 30000)],
}
AREAS = {"wall-north": 82.0, "wall-south": 68.0, "wall-east": 205.0, "wall-west": 207.0, "glazing": 132.0, "roof": 196.0, "cantilever-soffit": 47.0, "terrain": 515.0, "heat-pump": 3.6}
SUN = {r[0]: r[7] for r in REGIONS}


def masses(parts):
    """⚖️ Mass and centre of mass (world x, y) of the parts of every bone."""
    out = {}
    for p in parts:
        if p.bone == "site" or not p.solidify:
            continue
        m = p.volume() * DENSITY[p.mat]
        c = p.centroid()
        t = out.setdefault(p.bone, [0.0, 0.0, 0.0])
        t[0] += m
        t[1] += m * c[0]
        t[2] += m * c[1]
    return {b: (t[0], t[1] / t[0], t[2] / t[0]) for b, t in out.items()}


def rig(mass):
    """🦴 The rig: the site, the house on it, the cantilever as a bridge-wall member, the court fence and the sliding door."""
    def bone(id, parent, en, de, length, joint=None, section=None, uniform=False):
        ox, oy = ORG[id]
        px, py = ORG[parent] if parent else (0.0, 0.0)
        b = {"id": id, "parent": parent, "title": T(en, de), "x": R(ox - px), "y": R(oy - py), "angleDeg": 0, "lengthM": length, "joint": joint or {"type": "fixed"}}
        if id in mass:
            kg, cx, cy = mass[id]
            b["mass"] = {"kg": round(kg, 1), "comX": R(cx - ox), "comY": R(cy - oy), "distribution": "uniform" if uniform else "point", "source": "authored-estimate", "reference": "en-1991-1-1"}
        if section:
            b["section"] = section
        return b

    depth = PARAPET - SOFFIT
    wall_section = {"areaM2": R(2 * T_CORE * depth), "secondMomentM4": R(2 * T_CORE * depth ** 3 / 12), "extremeFibreM": R(depth / 2), "material": "concrete", "title": T("Two storey-high bridge walls 200 x 4050 mm", "Zwei geschosshohe Brückenwände 200 x 4050 mm")}
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site (fixed root: plot, terrain and street edge)", "Grundstück (feste Wurzel: Parzelle, Gelände und Strassenrand)", 18.0),
        bone("house", "site", "House on its raft foundation", "Haus auf seiner Bodenplatte", 20.0),
        bone("cantilever", "house", "Cantilever of the top storey: two bridge walls with floor and roof slab", "Auskragung des obersten Geschosses: zwei Brückenwände mit Boden- und Dachplatte", SHIFT, section=wall_section, uniform=True),
        bone("court-fence", "house", "Court fence: seven curved pipes, purlins and net", "Platzzaun: sieben gebogene Rohre, Pfetten und Netz", 15.0, uniform=True),
        bone("sliding-door", "house", "Sliding glass door of the dining room", "Glasschiebetür des Essraums", 1.95, joint={"type": "prismatic", "axisDeg": 0, "minM": -SLIDE_TRAVEL, "maxM": 0}),
    ]}


def anchors():
    """📍 The supports under the raft and the load points."""
    hx = ORG["house"][0]
    return [
        {"id": "foundation-south", "bone": "house", "x": R(-9.5 - hx), "y": XPS_BOTTOM, "z": 0, "kind": "support", "title": T("Raft foundation, south strip resultant (fixed laterally and against rotation)", "Bodenplatte, Resultierende des Südstreifens (seitlich und drehfest eingespannt)"), "support": "fixed", "footprintLengthM": 0.6, "footprintWidthM": 8.6},
        {"id": "foundation-north", "bone": "house", "x": R(9.5 - hx), "y": XPS_BOTTOM, "z": 0, "kind": "support", "title": T("Raft foundation, north strip resultant (roller)", "Bodenplatte, Resultierende des Nordstreifens (Rollenlager)"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.6, "footprintWidthM": 8.6},
        {"id": "cantilever-tip", "bone": "cantilever", "x": SHIFT, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")},
        {"id": "court-centre", "bone": "court-fence", "x": 7.5, "y": R(RF - PARAPET), "z": 0, "kind": "load", "title": T("Centre of the court", "Mitte des Sportfelds")},
    ]


def thermal_model():
    """🌡️ The thermal model: conditioned envelope regions with their layers, passive terrain and the heat pump with its nameplate."""
    regions = []
    for id, en, de, kind, shape, sky, layers, sun in REGIONS:
        r = {"id": id, "title": T(en, de), "kind": kind, "model": "conditioned" if layers else "passive", "material": {"walls": "cladding", "glass": "glass", "roof": "court-surface", "soffit": "cladding", None: "lawn" if id == "terrain" else "casing"}[layers], "areaM2": AREAS[id], "characteristicLengthM": {"terrain": 17.0, "heat-pump": 0.95, "roof": 9.0, "cantilever-soffit": 4.0, "glazing": 2.4}.get(id, 9.8), "geometry": shape, "skyViewFactor": sky,
             "layers": [{"id": lid, "title": T(len_, lde), "kind": lk, "material": lm, "thicknessM": th, "resistanceM2KW": res, "heatCapacityJM2K": cap, "source": "literature", "reference": "en-iso-10456"} for lid, len_, lde, lk, lm, th, res, cap in (LAYERS[layers] if layers else [])],
             "heatCapacityJM2K": {"glass": 30000, None: 300000 if id == "terrain" else 8000}.get(layers, 72000), "source": "authored-estimate", "reference": "en-iso-6946"}
        if layers:
            r["conditioned"] = {"interiorTempC": 21, "interiorFilmM2KW": 0.13 if layers in ("walls", "glass") else 0.10 if layers == "roof" else 0.17}
        if id == "heat-pump":
            r["ratedPowerW"] = 2800
            r["ratedPowerBasis"] = "electrical-input"
            r["reference"] = "ecodesign-813-2013"
        if id == "cantilever-soffit":
            r["ratedPowerW"] = 600
            r["ratedPowerBasis"] = "electrical-input"
        regions.append(r)
    return {
        "environment": {"airTempC": 5, "meanRadiantTempC": 5, "skyTempC": -8, "groundTempC": 8, "relativeHumidity": 0.7, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 450, "diffuseFraction": 0.25, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": [],
        "assumptions": [
            T("Envelope regions are conditioned elements with an interior at 21 degC: walls U about 0.21 W/(m²K) (R_si 0.13 + 0.087 + 4.571 + 0.05 + R_se 0.04), roofs U about 0.20, the cantilever floor U about 0.20, triple glazing U about 0.6 W/(m²K) (R 1.5 plus surface films). Engineering estimates in the sense of EN ISO 6946, not an energy certificate.", "Hüllflächen sind konditionierte Bauteile mit 21 °C Innenraum: Wände U etwa 0,21 W/(m²K) (R_si 0,13 + 0,087 + 4,571 + 0,05 + R_se 0,04), Dächer U etwa 0,20, der Boden der Auskragung U etwa 0,20, Dreifachverglasung U etwa 0,6 W/(m²K) (R 1,5 plus Übergangswiderstände). Ingenieurschätzungen im Sinn der EN ISO 6946, kein Energieausweis."),
            T("The nameplate power is the electrical input of the air-to-water heat pump (2.8 kW, outdoor unit on the rear roof) and 0.6 kW of installed lighting, stated on the cantilever floor whose soffit carries the forecourt downlights; both are authored estimates from catalogue-typical values.", "Die Nennleistung ist die elektrische Aufnahme der Luft-Wasser-Wärmepumpe (2,8 kW, Aussengerät auf dem hinteren Dach) und 0,6 kW installierte Beleuchtung, angegeben am Boden der Auskragung, dessen Untersicht die Vorplatzleuchten trägt; beides Schätzwerte nach katalogüblichen Angaben."),
            T("The terrain is a passive surface of lawn, paving and asphalt; its cut faces at the plot boundary and its base are section faces and exchange no heat.", "Das Gelände ist eine passive Fläche aus Rasen, Belag und Asphalt; seine Schnittflächen an der Parzellengrenze und seine Basis sind Schnittflächen und tauschen keine Wärme aus."),
        ],
    }


def binding(scale=1.0, **over):
    """☀️ The thermal binding of a pose: every region exposed, sunlit by its orientation."""
    return {"regions": {r: {"exposedFraction": 1, "sunlitFraction": round(over.get(r, SUN[r]) * scale, 3)} for r in SUN}, "emitters": {}}


def load(id, kind, en, de, bone, a, b, wy, ref, wz=None):
    """🏋️ A distributed load along a bone."""
    d = {"bone": bone, "fromM": a, "toM": b, "wxNPerM": 0, "wyNPerM": wy}
    if wz is not None:
        d["wzNPerM"] = wz
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": d, "source": "literature", "reference": ref}


def poses():
    """🧍 The poses: self-weight, live load, snow, wind and the open sliding door."""
    w = 2 * ZI
    live = [
        load("imposed-floors", "imposed", "Imposed load 2.0 kN/m² on the first and second floor", "Nutzlast 2,0 kN/m² auf dem ersten und zweiten Obergeschoss", "house", 0.4, 19.6, -2000 * w * 2, "en-1991-1-1"),
        load("imposed-court", "imposed", "Imposed load 5.0 kN/m² on the roof court over the house", "Nutzlast 5,0 kN/m² auf dem Dachsportfeld über dem Haus", "house", 9.0, 20.0, -5000 * w, "en-1991-1-1"),
        load("imposed-court-cantilever", "imposed", "Imposed load 5.0 kN/m² on the roof court over the cantilever", "Nutzlast 5,0 kN/m² auf dem Dachsportfeld über der Auskragung", "cantilever", 0.0, SHIFT, -5000 * w, "en-1991-1-1"),
        load("imposed-studio-cantilever", "imposed", "Imposed load 2.0 kN/m² on the studio floor of the cantilever", "Nutzlast 2,0 kN/m² auf dem Studioboden der Auskragung", "cantilever", 0.0, 2.0, -2000 * w, "en-1991-1-1"),
        load("imposed-loggia", "imposed", "Imposed load 4.0 kN/m² on the loggia", "Nutzlast 4,0 kN/m² auf der Loggia", "cantilever", 2.0, 3.6, -4000 * w, "en-1991-1-1"),
    ]
    snow = [
        load("snow-roof", "snow", "Snow 1.0 kN/m² on the roofs over the house", "Schnee 1,0 kN/m² auf den Dächern über dem Haus", "house", 0.0, 20.0, -1000 * 2 * ZH, "en-1991-1-3"),
        load("snow-cantilever", "snow", "Snow 1.0 kN/m² on the roof of the cantilever", "Schnee 1,0 kN/m² auf dem Dach der Auskragung", "cantilever", 0.0, SHIFT, -1000 * 2 * ZH, "en-1991-1-3"),
    ]
    wind = [
        load("wind-house", "wind", "Wind 0.6 kN/m² on the east facade of the house", "Wind 0,6 kN/m² auf die Ostfassade des Hauses", "house", 0.0, 20.0, 0, "en-1991-1-4", wz=600 * PARAPET),
        load("wind-cantilever", "wind", "Wind 0.6 kN/m² on the east wall of the cantilever", "Wind 0,6 kN/m² auf die Ostwand der Auskragung", "cantilever", 0.0, SHIFT, 0, "en-1991-1-4", wz=600 * (PARAPET - SOFFIT)),
    ]

    def pose(id, en, de, den, dde, loads=(), bones=None, thermal=None):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": thermal or binding(), "loads": list(loads)}

    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight; all glazing closed.", "Das Haus unter Eigengewicht; alle Verglasungen geschlossen."),
        pose("live-load", "Imposed loads", "Nutzlasten", "Category A imposed loads on the floors (2.0 kN/m²), 4.0 kN/m² on the loggia and 5.0 kN/m² (category C4) on the roof court.", "Nutzlasten der Kategorie A auf den Decken (2,0 kN/m²), 4,0 kN/m² auf der Loggia und 5,0 kN/m² (Kategorie C4) auf dem Dachsportfeld.", live),
        pose("snow", "Snow", "Schnee", "Illustrative lowland snow load of 1.0 kN/m² on all flat roofs; overcast sky.", "Beispielhafte Schneelast des Flachlands von 1,0 kN/m² auf allen Flachdächern; bedeckter Himmel.", snow, thermal=binding(0.0)),
        pose("wind", "Wind", "Wind", "Illustrative peak velocity pressure of 0.6 kN/m² on the east facade.", "Beispielhafter Böengeschwindigkeitsdruck von 0,6 kN/m² auf die Ostfassade.", wind),
        pose("glazing-open", "Sliding door open", "Schiebetür offen", "The glass sliding door of the dining room has slid 1.85 m behind its fixed light; the garden path enters the house.", "Die Glasschiebetür des Essraums ist 1,85 m hinter ihr Festfeld geschoben; der Gartenweg führt ins Haus.", bones={"sliding-door": {"dx": -SLIDE_TRAVEL}}),
    ]


def clips():
    """🎞️ The clips: a day of sun, the sliding door opening and the live load ramping on the court."""
    def clip(id, en, de, den, dde, dur, keys, phases, events, tracks, loop=False):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}

    day = {"wall-east": [0, 0.9, 0.5, 0, 0], "roof": [0, 0.6, 1, 0.6, 0], "wall-south": [0, 0.3, 1, 0.3, 0], "wall-west": [0, 0, 0.3, 0.9, 0], "glazing": [0, 0.5, 0.4, 0.5, 0], "terrain": [0, 0.4, 0.7, 0.4, 0], "heat-pump": [0, 0.7, 0.8, 0.3, 0]}
    return [
        clip("sun-and-shade", "Sun and shade", "Sonne und Schatten", "A day of sun moves over the house: the east facade in the morning, roof and garden front at noon, the west facade in the evening; the north front and the soffit of the cantilever stay in shade.", "Ein Sonnentag wandert über das Haus: morgens die Ostfassade, mittags Dach und Gartenfront, abends die Westfassade; Nordfront und Untersicht der Auskragung bleiben im Schatten.", 12,
             [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 12, "pose": "self-weight", "ease": "smooth"}], [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}],
             [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}], [{"target": f"region:{r}:sunlitFraction", "ease": "smooth", "keys": [{"t": 3 * i, "v": v} for i, v in enumerate(vs)]} for r, vs in day.items()], True),
        clip("doors-open", "Sliding door opens", "Schiebetür öffnet", "The glass sliding door of the dining room slides open along its track, holds and closes again.", "Die Glasschiebetür des Essraums gleitet in ihrer Schiene auf, hält und schliesst wieder.", 8,
             [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 3, "pose": "glazing-open", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}, {"t": 8, "pose": "self-weight", "ease": "smooth"}], [{"id": "opening", "fromS": 0, "toS": 3, "title": T("Opening", "Öffnen")}, {"id": "open", "fromS": 3, "toS": 5, "title": T("Open", "Offen")}, {"id": "closing", "fromS": 5, "toS": 8, "title": T("Closing", "Schliessen")}],
             [{"t": 3, "kind": "motion", "title": T("Door fully open", "Tür ganz offen")}], []),
        clip("load-ramp", "Load ramp on the court", "Lastaufbau auf dem Sportfeld", "The imposed loads rise smoothly from zero to their full value and hold: the hogging moment over the support of the cantilever grows with the crowd on the court.", "Die Nutzlasten steigen weich von null auf ihren vollen Wert und halten: Das Stützmoment über dem Auflager der Auskragung wächst mit den Menschen auf dem Sportfeld.", 6,
             [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}],
             [{"t": 4, "kind": "load-on", "title": T("Imposed loads at full value", "Nutzlasten vollständig")}], [{"target": f"load:{l}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for l in ("imposed-floors", "imposed-court", "imposed-court-cantilever", "imposed-studio-cantilever", "imposed-loggia")]),
    ]


def own(solid_part, **labels):
    """🏷️ A solid of the thermal or structure list with its own geometry."""
    return {**solid_part.solid(), **labels}


def volume_of(parts, s, mass):
    """🧊 The three solid lists of a scale: the body, the thermal model made spatial and the structural idealisation."""
    parts = [p for p in parts if p.solidify]
    body = [p.solid() for p in parts]
    faces = ["-u", "+u", "-w", "+w", "-v"]
    thermal = []
    for p in parts:
        if p.region and p.thermal:
            t = {"id": "th-" + p.id, "of": p.id, "region": p.region}
            if p.cls == "terrain":
                t["sectionFaces"] = faces
            if p.layer:
                t["layer"] = p.layer
            thermal.append(t)
    structure = [{"id": "member-" + p.id, "of": p.id, "member": p.bone, "part": "member"} for p in parts if p.struct or p.id in ("sliding-door-glass", "terrain-soil")]
    k = {50: 0.0, 100: 0.02, 200: 0.05, 500: 0.1}[s]
    for side, z0, z1 in (("east", -ZH + T_CLAD + T_INS, -ZI), ("west", ZI, ZH - T_CLAD - T_INS)):
        structure.append(own(box(f"joint-cantilever-root-{side}", X_FRONT - 0.1 - k, X_FRONT + 0.1 + k, SOFFIT + 0.2, PARAPET, z0, z1, axis="x", bone="cantilever", tone=0.2), member="cantilever", part="joint"))
    for name, x in (("south", -9.5), ("north", 9.5)):
        structure.append(own(box(f"support-foundation-{name}", x - 0.3 - k, x + 0.3 + k, XPS_BOTTOM, RAFT_BOTTOM + 0.1, -4.3, 4.3, axis="y", tone=0.62), member="house", part="support", anchor=f"foundation-{name}"))
    r = {50: 0.2, 100: 0.25, 200: 0.3, 500: 0.4}[s]
    for b in ("house", "cantilever"):
        kg, cx, cy = mass[b]
        ox, oy = ORG[b]
        structure.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "concrete", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [R(cx - ox), R(cy - oy), 0]}, "member": b, "part": "mass"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


VOLUME_DECISIONS = {
    50: [T("Body for a 7.5 mm feature: every exterior wall is three layers (200 mm concrete, 160 mm mineral wool, 40 mm facade skin) with its openings, framed triple glazing, the frameless glass front of the loggia with one sliding pane, frameless tiny windows, slabs with their floor build-ups, partitions with door leaves, the three dog-leg stairs step by step, furniture and sanitary ware, the larch veranda board by board on its joists, the seven curved pipes on base plates with three purlins, net and hoop, and the terrain in seven clean prisms.", "Körper für 7,5 mm Mindestmaß: Jede Aussenwand hat drei Schichten (200 mm Beton, 160 mm Mineralwolle, 40 mm Fassadenhaut) mit ihren Öffnungen, gerahmte Dreifachverglasung, die rahmenlose Glasfront der Loggia mit einer Schiebescheibe, rahmenlose kleine Fenster, Decken mit Bodenaufbauten, Trennwände mit Türblättern, die drei zweiläufigen Treppen Stufe für Stufe, Möbel und Sanitär, die Lärchenveranda Diele für Diele auf ihren Lagerhölzern, die sieben gebogenen Rohre auf Fussplatten mit drei Pfetten, Netz und Korb sowie das Gelände in sieben klaren Prismen."),
         T("Thermal: the envelope regions are the body layers themselves, nested per layer; structure: the concrete walls, slabs and stairs, the pipes, the two bridge-wall joints at the root of the cantilever and the two strips of the raft as supports.", "Thermisch: Die Hüllregionen sind die Körperschichten selbst, je Schicht verschachtelt; Tragwerk: die Betonwände, Decken und Treppen, die Rohre, die beiden Brückenwandgelenke an der Wurzel der Auskragung und die zwei Streifen der Bodenplatte als Auflager.")],
    100: [T("Body for a 15 mm feature: walls as structural wall plus one insulated skin, glazing without frames, partitions with openings instead of leaves, fixed furniture only, the veranda as one deck with two steps, the hoop as post, arm and board; the curved pipes keep their true diameter.", "Körper für 15 mm Mindestmaß: Wände als Tragwand plus eine gedämmte Haut, Verglasung ohne Rahmen, Trennwände mit Öffnungen statt Türblättern, nur feste Einbauten, die Veranda als ein Deck mit zwei Stufen, der Korb als Pfosten, Arm und Brett; die gebogenen Rohre behalten ihren wahren Durchmesser."),
          T("Thermal and structure follow the body solids of this scale; the wall regions are one shell each.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs; die Wandregionen sind je eine Schale.")],
    200: [T("Body for a 30 mm feature: solid 400 mm walls, slabs merged with their build-ups, the main partitions only, the stairs, the veranda and its steps as one stepped prism, pipes and net without purlins; furniture, frames and the hoop are left out.", "Körper für 30 mm Mindestmaß: massive Wände von 400 mm, Decken mit ihren Aufbauten vereint, nur die Haupttrennwände, die Treppen, Veranda und Stufen als ein gestuftes Prisma, Rohre und Netz ohne Pfetten; Möbel, Rahmen und Korb entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
    500: [T("Body for a 75 mm feature: the massing of the two shifted volumes as wall shells with the large openings as recessed glass, slabs, the main partitions, the veranda as one plate, the seven pipes as single curved rods under the net; tiny windows, stairs, secondary partitions and the roof hatch are left out.", "Körper für 75 mm Mindestmaß: die Masse der zwei verschobenen Volumen als Wandschalen mit den grossen Öffnungen als zurückgesetztes Glas, Decken, die Haupttrennwände, die Veranda als eine Platte, die sieben Rohre als einzelne gebogene Stäbe unter dem Netz; kleine Fenster, Treppen, Nebentrennwände und die Dachluke entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
}


def rep_decisions(s):
    """📝 The design decisions of the representation of a scale."""
    what = {50: ("every layer of the walls, frames, boards and furniture", "jede Wandschicht, Rahmen, Dielen und Möbel"), 100: ("structural wall and insulated skin, glazing, fixed furniture", "Tragwand und gedämmte Haut, Verglasung, feste Einbauten"), 200: ("solid walls as poché, glazing, main partitions and stairs", "massive Wände als Poché, Verglasung, Haupttrennwände und Treppen"), 500: ("the two shifted volumes, large glazing, main partitions, veranda, pipes and net", "die zwei verschobenen Volumen, grosse Verglasung, Haupttrennwände, Veranda, Rohre und Netz")}[s]
    return {
        "silhouette": T(f"True orthographic views of the 1:{s} body: the side elevation from the east, the street front from the north and the roof plan, each shape the projection of one solid, painted from far to near. The top storey stands 4 m out over the forecourt; the seven cobalt pipes arch over the court.", f"Wahre orthogonale Ansichten des Körpers 1:{s}: die Seitenansicht von Osten, die Strassenfront von Norden und die Dachaufsicht, jede Form die Projektion eines Körpers, von hinten nach vorn gemalt. Das oberste Geschoss steht 4 m über dem Vorplatz; die sieben kobaltblauen Rohre wölben sich über das Sportfeld."),
        "retained": T(f"Retained at this scale: {what[0]}; the terrain with lawn, paving, garden step and street edge.", f"In diesem Maßstab erhalten: {what[1]}; das Gelände mit Rasen, Belag, Gartenstufe und Strassenrand."),
        "merged": T("Layers and parts below the smallest feature of the scale are merged into their carrier (see the decisions of the volume of this scale).", "Schichten und Teile unter dem Mindestmaß des Maßstabs sind in ihren Träger eingegangen (siehe die Entscheidungen des Volumens dieses Maßstabs)."),
        "omitted": T("Parts wholly hidden behind one nearer part are not drawn; reinforcement, services and loose objects are never modelled.", "Teile, die ganz hinter einem näheren Teil liegen, werden nicht gezeichnet; Bewehrung, Haustechnik und lose Gegenstände sind nie modelliert."),
        "thinElements": T("The net is a translucent sheet with its mesh as a typified grid; glass railings are sheets at their true 20 mm; the pipes are drawn at their true 114 mm.", "Das Netz ist eine durchscheinende Fläche mit seiner Masche als typisiertes Raster; Glasgeländer sind Scheiben in wahren 20 mm; die Rohre sind in wahren 114 mm gezeichnet."),
        "hatching": T("Cut concrete is stippled, insulation cross-hatched, ground and timber lined in the plans and sections of 1:50 and 1:100; at 1:200 cut elements are a solid poché, at 1:500 nothing is hatched.", "Geschnittener Beton ist gepunktet, Dämmung kreuzschraffiert, Erdreich und Holz liniert in den Grundrissen und Schnitten 1:50 und 1:100; bei 1:200 sind geschnittene Bauteile ein Vollton-Poché, bei 1:500 wird nichts schraffiert."),
        "styles": T("The lower volume is light render, the cantilevered top storey dark fibre cement, the pipes a deep cobalt tone, glass a middle grey.", "Das untere Volumen ist heller Putz, das auskragende Obergeschoss dunkler Faserzement, die Rohre ein tiefer Kobaltton, Glas ein mittleres Grau."),
        "overlays": T("Thermal overlays colour the facades by orientation, the glazing, the roofs, the soffit of the cantilever and the terrain; structural overlays show the bridge-wall cantilever with its hogging moment at the support.", "Thermik-Überlagerungen färben die Fassaden nach Himmelsrichtung, die Verglasung, die Dächer, die Untersicht der Auskragung und das Gelände; Statik-Überlagerungen zeigen die Brückenwand-Auskragung mit ihrem Stützmoment am Auflager."),
    }


def representation_of(parts, s):
    """🗺️ The representation of a scale: pens, hatches, the three standard views and the drawing set."""
    band = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": band[0], "maxDenominator": band[1]}, "pens": PENS[s],
            "hatches": [{"id": id, "title": T(en, de), "pattern": pat, "angleDeg": ang, "spacingMm": sp, "penMm": 0.1} for id, en, de, pat, ang, sp in HATCHES[s]],
            "geometry": {v: render(parts, v, s) for v in ("elevation", "front", "plan")}, "drawings": drawings_of(parts, s), "decisions": rep_decisions(s)}


def document():
    """📄 The whole asset document."""
    models = {s: build(s) for s in SCALES}
    mass = masses(models[50])
    tag = lambda id, en, de: {"id": id, "title": T(en, de)}
    total = round(sum(round(m[0], 1) for m in mass.values()), 1)
    asset = {
        "id": SLUG, "category": "houses", "title": T("Street House with Rooftop Court", "Stadthaus mit Dachsportfeld"),
        "summary": T("A three-storey single-family house on a 9 x 20 m footprint on a narrow street plot: two storeys in light render carry a dark top storey that is shifted 4 m towards the street and cantilevers over the forecourt and the entrance as two storey-high concrete bridge walls with rows of tiny windows, a fully glazed front and a loggia. The flat roof is a basketball half-court of 15 x 9 m fenced by seven curved cobalt-blue pipes (CHS 114.3) that arch 4 m high and carry a safety net; a roof terrace lies behind the top storey and a larch veranda follows the garden front. Modelled with its plot, garden step and street edge, floor plans, sections and elevations at four scales.", "Ein dreigeschossiges Einfamilienhaus auf 9 x 20 m Grundfläche auf einer schmalen Strassenparzelle: Zwei hell verputzte Geschosse tragen ein dunkles Obergeschoss, das 4 m zur Strasse verschoben ist und als zwei geschosshohe Beton-Brückenwände mit Reihen kleiner Fenster, einer vollverglasten Front und einer Loggia über Vorplatz und Eingang auskragt. Das Flachdach ist ein Basketball-Halbfeld von 15 x 9 m, eingefasst von sieben gebogenen kobaltblauen Rohren (Rundrohr 114,3), die sich 4 m hoch wölben und ein Schutznetz tragen; hinter dem Obergeschoss liegt eine Dachterrasse, und eine Lärchenveranda folgt der Gartenfront. Modelliert mit Parzelle, Gartenstufe und Strassenrand, Grundrissen, Schnitten und Ansichten in vier Maßstäben."),
        "tags": [tag("house", "house", "Haus"), tag("single-family", "single-family", "Einfamilienhaus"), tag("street-plot", "street plot", "Strassenparzelle"), tag("plain-site", "plain site", "ebenes Grundstück"), tag("cantilever", "cantilever", "Auskragung"), tag("bridge-wall", "bridge wall", "Brückenwand"), tag("flat-roof", "flat roof", "Flachdach"), tag("rooftop-court", "rooftop court", "Dachsportfeld"), tag("basketball", "basketball", "Basketball"), tag("curved-pipes", "curved pipes", "gebogene Rohre"), tag("loggia", "loggia", "Loggia"), tag("veranda", "veranda", "Veranda"), tag("triple-glazing", "triple glazing", "Dreifachverglasung")],
        "provenance": {"author": "Semio staffage house authors (02)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": id, "citation": c} for id, c in REFERENCES], "notes": T("Every number is a named parameter of the author script next to the candidate; the drawings are derived from the solids of their scale. The dimensions are those of the site model, the house with its terrain block of 40 x 17 m and 15.5 m from the underside of the soil to the crown of the pipes; in the three standard views the terrain is drawn with the ground pen.", "Jede Zahl ist ein benannter Parameter des Autorenskripts neben dem Kandidaten; die Zeichnungen sind aus den Körpern ihres Maßstabs abgeleitet. Die Abmessungen sind jene des Geländemodells, des Hauses mit seinem Geländeblock von 40 x 17 m und 15,5 m von der Unterkante des Erdreichs bis zum Scheitel der Rohre; in den drei Standardansichten ist das Gelände mit dem Geländestift gezeichnet.")},
        "dimensions": {"heightM": R(RF + FENCE_H - DATUM), "widthM": R(PLOT_X1 - PLOT_X0), "depthM": R(2 * PLOT_ZH), "massKg": total},
        "materials": [dict({"id": id, "title": T(en, de), "emissivity": em, "solarAbsorptivity": ab, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "source": "literature", "reference": ref}, **({"elasticModulusPa": e} if e else {})) for id, en, de, em, ab, rho, lam, cp, e, ref in MATERIALS],
        "rig": rig(mass), "anchors": anchors(),
        "representations": {str(s): representation_of(models[s], s) for s in SCALES},
        "symbols": [], "poses": poses(), "clips": clips(), "thermal": thermal_model(),
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-south", "foundation-north"], "assumptions": [
            T("The top storey is a box of two storey-high reinforced concrete bridge walls (200 mm, 4.05 m deep with the parapet) tied by the floor and roof slabs; it back-spans 16 m over the lower volume and cantilevers 4 m over the forecourt. The cantilever bone carries the mass of everything beyond the north facade, uniformly along its 4 m, with the section of the two walls (A 1.62 m², I 2.214 m⁴, E 33 GPa); it is clamped at its root, so the result shows the hogging moment over the support and the tip deflection by Euler-Bernoulli bending (shear deformation of the deep wall is neglected and would roughly double the tiny value).", "Das oberste Geschoss ist ein Kasten aus zwei geschosshohen Stahlbeton-Brückenwänden (200 mm, mit Attika 4,05 m hoch), die Boden- und Dachplatte verbinden; es spannt 16 m über dem unteren Volumen zurück und kragt 4 m über den Vorplatz aus. Der Knochen der Auskragung trägt die Masse von allem jenseits der Nordfassade gleichmässig auf seinen 4 m, mit dem Querschnitt der zwei Wände (A 1,62 m², I 2,214 m⁴, E 33 GPa); er ist an seiner Wurzel eingespannt, sodass das Ergebnis das Stützmoment über dem Auflager und die Durchbiegung der Spitze nach Euler-Bernoulli zeigt (die Schubverformung der hohen Wand ist vernachlässigt und würde den winzigen Wert etwa verdoppeln)."),
            T("The house is a rigid block on its raft; the raft pressure is represented by two strip resultants 19 m apart (the south one fixed, the north one a roller). Imposed, snow and wind loads are line loads along the bones from the stated area loads times the loaded width; they are illustrative values guided by EN 1991, not a code verification.", "Das Haus ist ein starrer Block auf seiner Bodenplatte; die Sohlpressung ist durch zwei Streifenresultierende im Abstand von 19 m dargestellt (die südliche eingespannt, die nördliche ein Rollenlager). Nutz-, Schnee- und Windlasten sind Linienlasten entlang der Knochen aus den genannten Flächenlasten mal Lastbreite; es sind beispielhafte Werte nach dem Vorbild der EN 1991, kein Normnachweis."),
        ], "clinical": False},
        "volumes": {str(s): volume_of(models[s], s, mass) for s in SCALES},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": ["terrain-soil", "terrain-fill", "terrain-garden", "terrain-lawn-west", "terrain-lawn-east", "terrain-paving", "terrain-street"]},
            "storeys": [{"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": F0, "heightM": CLEAR, "belowGrade": False}, {"id": "first-floor", "title": T("First floor", "1. Obergeschoss"), "floorLevelM": F1, "heightM": CLEAR, "belowGrade": False}, {"id": "second-floor", "title": T("Second floor", "2. Obergeschoss"), "floorLevelM": F2, "heightM": CLEAR, "belowGrade": False}],
            "cantilevers": [{"id": "street-cantilever", "storey": "second-floor", "spanM": SHIFT, "structure": "bridge-wall", "roof": "court"}],
            "pipes": [{"id": "court-pipes", "role": "court-fence", "colour": T("cobalt blue", "Kobaltblau"), "ral": "RAL 5013", "outerDiameterM": PIPE_D}],
            "features": ["veranda", "loggia", "rooftop-court"],
            "court": {"sport": "basketball", "lengthM": COURT_X1 - COURT_X0, "widthM": 2 * ZH, "fenceHeightM": FENCE_H},
            "grossFloorAreaM2": 540,
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, models, mass


if __name__ == "__main__":
    doc, models, mass = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    for s in SCALES:
        rep = doc["asset"]["representations"][str(s)]
        vol = doc["asset"]["volumes"][str(s)]
        print(f"1:{s} body {len(vol['body'])} thermal {len(vol['thermal'])} structure {len(vol['structure'])} shapes {[len(rep['geometry'][v]) for v in ('elevation', 'front', 'plan')]} drawings {len(rep['drawings'])}")
    for b, (kg, cx, cy) in mass.items():
        print(f"mass {b}: {kg:.0f} kg at x {cx:.2f} y {cy:.2f}")
    print("bytes", os.path.getsize(os.path.join(HERE, "🔣️.json")))
