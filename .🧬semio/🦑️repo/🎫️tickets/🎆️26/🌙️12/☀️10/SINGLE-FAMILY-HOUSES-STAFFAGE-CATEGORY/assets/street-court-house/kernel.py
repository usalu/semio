"""🧮 Geometry kernel of the author script of `street-court-house`: prismatic parts and planar pipes, their projections and cuts, the painter that turns the parts of a scale into the shapes of a view, plan, section or elevation, and the lettering and dimension helpers of the drawings.

World frame: x ahead (north), y up, z left (west). A view is (depth axis, paper x, paper y, sign of the viewing direction along the depth axis).
"""
import copy
import math

PL = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}
VIEW = {"elevation": ("z", "x", "y", 1), "front": ("x", "z", "y", -1), "plan": ("y", "x", "z", -1)}
ORG = {"site": (0.0, 0.0)}
EPS = 1e-6
CAP = 0.74
FIGURE_GAP_MM = 0.6
LINE_GAP_MM = 0.9
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
HATCH_OF = {"concrete": "concrete", "skin": "concrete", "eps": "insulation", "soil": "soil", "gravel": "soil", "lawn": "soil", "paving": "soil", "asphalt": "soil", "larch": "timber"}
THIN_AS_LINE_M = {50: 0.012, 100: 0.03, 200: 0.1, 500: 0.25}
CUT_AS_LINE_M = {50: 0.0, 100: 0.0, 200: 0.0, 500: 0.1}
FIGURE_AT_MM = {50: 1.8, 100: 1.8, 200: 1.8, 500: 1.8}
TICK_MM = 1.5
LIGHT_CUT = {"plasterboard"}
DEPTH_PEN = ((0.6, 1.0), (6.0, 0.7), (1e9, 0.5))


def T(en, de=None):
    """🗣️ A bilingual text."""
    return {"en": en, "de": en if de is None else de}


def R(v):
    """🔟 A coordinate rounded to a tenth of a millimetre."""
    return round(v + 0.0, 4)


def area(ring):
    """📐 The signed area of a ring."""
    return sum(ring[i][0] * ring[(i + 1) % len(ring)][1] - ring[(i + 1) % len(ring)][0] * ring[i][1] for i in range(len(ring))) / 2


def ccw(ring, want=True):
    """🔄 The ring in the wanted orientation."""
    return list(ring) if (area(ring) > 0) == want else list(reversed(ring))


def clip(ring, i, c, keep_above=True):
    """🔪 The part of a ring on one side of the line coordinate `i` = `c`."""
    out = []
    s = 1 if keep_above else -1
    for n in range(len(ring)):
        p, q = ring[n], ring[(n + 1) % len(ring)]
        pin, qin = s * (p[i] - c) >= 0, s * (q[i] - c) >= 0
        if pin:
            out.append(p)
        if pin != qin:
            t = (c - p[i]) / (q[i] - p[i])
            out.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])))
    return out


class Part:
    """🧱 One prismatic solid: a polygon with holes in the plane across `axis`, pushed from `a0` to `a1` along it, with its material, role, tone, bone and the labels the lists and drawings read."""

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
        self.texture = k.get("texture", False)
        self.opaque = k.get("opaque", self.role != "glazing")
        self.cut = k.get("cut", True)
        self.uncut = set(k.get("uncut", ()))
        self.decor = k.get("decor")
        self.struct = k.get("struct", False)
        self.thermal = k.get("thermal", True)
        self.omit = set(k.get("omit", ()))
        self.solidify = k.get("solidify", True)
        self.hatch = k.get("hatch")
        self.rep = k.get("rep")
        self.steps = k.get("steps")

    def pieces(self, view):
        """✂️ The part as the painter takes it: a stepped wall seen against its run is split at its steps, so that each length has its own height and depth."""
        if not self.steps or view == "elevation":
            return [self]
        i, out = PL[self.axis].index("x"), []
        for n, (a, b) in enumerate(zip((None, *self.steps), (*self.steps, None))):
            c = copy.copy(self)
            c.id = self.id if n == 1 else f"{self.id}-length-{n + 1}"
            cut = lambda ring: clip(clip(ring, i, (a if a is not None else -1e6) + EPS), i, (b if b is not None else 1e6) - EPS, False)
            c.poly, c.holes = cut(self.poly), [h for h in map(cut, self.holes) if len(h) > 2]
            out.append(c)
        return out

    def moved(self, d, tag):
        """➡️ A copy of the part moved by the world vector `d`: one copy of a repeat, drawn and weighed but not written as a solid of its own."""
        c = copy.copy(self)
        c.id, c.rep, c.solidify = f"{self.id}-{tag}", None, False
        a = PL[self.axis]
        c.a0, c.a1 = self.a0 + d[self.axis], self.a1 + d[self.axis]
        c.poly = [(u + d[a[0]], v + d[a[1]]) for u, v in self.poly]
        c.holes = [[(u + d[a[0]], v + d[a[1]]) for u, v in h] for h in self.holes]
        return c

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
        cut = self.cut and view not in self.uncut
        if sign * lo >= sign * c and sign * hi >= sign * c:
            return [], self.proj(view), True
        if sign * lo <= sign * c and sign * hi <= sign * c:
            return [], [], False
        if self.axis == d:
            return (self.proj(view) if cut else []), ([] if cut else self.proj(view)), False
        a = PL[self.axis]
        i = a.index(d)
        j = 1 - i
        t = a[j]
        ts, far = [], []
        for ring in [self.poly] + self.holes:
            for n in range(len(ring)):
                p, q = ring[n], ring[(n + 1) % len(ring)]
                if (p[i] - c) * (q[i] - c) < 0:
                    ts.append(p[j] + (c - p[i]) * (q[j] - p[j]) / (q[i] - p[i]))
        for p, q in zip(self.poly, self.poly[1:] + self.poly[:1]):
            ends = [v[j] for v in (p, q) if sign * v[i] > sign * c]
            if len(ends) == 1 and abs(p[i] - q[i]) > 1e-9:
                ends.append(p[j] + (c - p[i]) * (q[j] - p[j]) / (q[i] - p[i]))
            if ends and max(ends) - min(ends) > 1e-6:
                far.append((min(ends), max(ends)))
        ts.sort()
        spans = []
        for a0, a1 in sorted(far):
            if spans and a0 <= spans[-1][1] + 1e-9:
                spans[-1][1] = max(spans[-1][1], a1)
            else:
                spans.append([a0, a1])

        def rect(t0, t1):
            x0, x1 = (t0, t1) if px == t else (self.a0, self.a1)
            y0, y1 = (t0, t1) if py == t else (self.a0, self.a1)
            return ("rect", x0, y0, x1, y1)

        cuts = [rect(ts[n], ts[n + 1]) for n in range(0, len(ts) - 1, 2) if ts[n + 1] - ts[n] > 1e-4] if cut else []
        beyond = [rect(*span) for span in spans]
        return cuts, beyond, False

    def volume(self, ahead_of=None):
        """🧮 The volume of the part in cubic metres; `ahead_of` counts only what lies at a larger world x."""
        rings = [self.poly] + self.holes
        length = self.a1 - self.a0
        if ahead_of is not None:
            if self.axis == "x":
                length = max(0.0, self.a1 - max(self.a0, ahead_of))
            else:
                i = PL[self.axis].index("x")
                rings = [clip(r, i, ahead_of) for r in rings]
        areas = [abs(area(r)) if len(r) > 2 else 0.0 for r in rings]
        return (areas[0] - sum(areas[1:])) * length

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
        if self.texture:
            d["texture"] = True
        return repeated(self, d)


def repeated(p, d):
    """🔁 The solid of a part with its repeat."""
    if p.rep:
        d["repeat"] = {"count": p.rep[0], "translation": [R(v) for v in p.rep[1]]}
    return d


def expand(parts):
    """🔁 The parts with every repeat laid out: the first copy carries the solid, the others are drawn and weighed only."""
    out = []
    for p in parts:
        out.append(p)
        if p.rep:
            n, (dx, dy, dz) = p.rep
            out += [p.moved({"x": dx * k, "y": dy * k, "z": dz * k}, k + 1) for k in range(1, n)]
    return out


def fillet(pts, radius, n=6):
    """🌙 A polyline whose inner corners are rounded with arcs of the given radius."""
    out = [pts[0]]
    for i in range(1, len(pts) - 1):
        a, b, c = pts[i - 1], pts[i], pts[i + 1]
        u = (a[0] - b[0], a[1] - b[1])
        v = (c[0] - b[0], c[1] - b[1])
        lu, lv = math.hypot(*u), math.hypot(*v)
        u, v = (u[0] / lu, u[1] / lu), (v[0] / lv, v[1] / lv)
        half = math.acos(max(-1.0, min(1.0, u[0] * v[0] + u[1] * v[1]))) / 2
        if half < 1e-3 or abs(half - math.pi / 2) < 1e-3:
            out.append(b)
            continue
        t = min(radius / math.tan(half), lu / 2, lv / 2)
        r = t * math.tan(half)
        w = (u[0] + v[0], u[1] + v[1])
        lw = math.hypot(*w)
        centre = (b[0] + w[0] / lw * r / math.sin(half), b[1] + w[1] / lw * r / math.sin(half))
        p0, p1 = (b[0] + u[0] * t, b[1] + u[1] * t), (b[0] + v[0] * t, b[1] + v[1] * t)
        a0 = math.atan2(p0[1] - centre[1], p0[0] - centre[0])
        a1 = math.atan2(p1[1] - centre[1], p1[0] - centre[0])
        da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [(centre[0] + r * math.cos(a0 + da * m / n), centre[1] + r * math.sin(a0 + da * m / n)) for m in range(n + 1)]
    out.append(pts[-1])
    return out


class Pipe(Part):
    """🌈 A round pipe along a smooth polyline that lies in the plane `axis` = `at`: a loft of round sections in the volume, a band of its true width seen across its plane, a bar seen from the side."""

    def __init__(self, id, axis, at, pts, radius, wall=None, **k):
        self.at, self.pts, self.r, self.wall = at, [tuple(p) for p in pts], radius, wall
        super().__init__(id, axis, at - radius, at + radius, self.band(), **k)

    def band(self):
        """🎗️ The outline of the pipe seen across its plane."""
        return ribbon(self.pts, self.r)

    def proj(self, view):
        """📽️ The pipe seen from the side: a bar whose end is round where the run turns back or leaves along the line of sight."""
        d, px, py, _ = VIEW[view]
        if d == self.axis:
            return super().proj(view)
        t = px if px != self.axis else py
        j = PL[self.axis].index(t)
        n = len(self.pts)
        ends = []
        for pick, sign in ((min, -1), (max, 1)):
            i = pick(range(n), key=lambda k: self.pts[k][j])
            a, b = self.pts[max(i - 1, 0)], self.pts[min(i + 1, n - 1)]
            turn = abs(b[j] - a[j]) < 0.5 * math.hypot(b[0] - a[0], b[1] - a[1])
            c = self.pts[i][j]
            ends.append([(c + sign * self.r * math.sin(m * math.pi / 8), self.at - sign * self.r * math.cos(m * math.pi / 8)) for m in range(9)] if turn else [(self.rng(t)[sign > 0], self.at - sign * self.r), (self.rng(t)[sign > 0], self.at + sign * self.r)])
        ring = ends[0] + ends[1]
        return [("poly", [(u, v) if px == t else (v, u) for u, v in ring], [])]

    def section(self, view, c, sign):
        """✂️ The oval cut of the pipe by a plane across its run and the part of the run beyond it."""
        d, px, py, _ = VIEW[view]
        lo, hi = self.rng(d)
        if d == self.axis or not (lo < c < hi):
            return super().section(view, c, sign)
        a = PL[self.axis]
        i = a.index(d)
        j = 1 - i
        t = a[j]
        far, cuts = [], []
        for n in range(len(self.pts) - 1):
            p, q = self.pts[n], self.pts[n + 1]
            for m in range(9):
                s = (p[0] + (q[0] - p[0]) * m / 8, p[1] + (q[1] - p[1]) * m / 8)
                if sign * s[i] > sign * c:
                    far.append(s)
            if (p[i] - c) * (q[i] - c) < 0:
                w = (c - p[i]) / (q[i] - p[i])
                run = math.hypot(q[0] - p[0], q[1] - p[1])
                half = self.r * run / max(abs(q[i] - p[i]), 1e-9)
                cuts.append((p[j] + w * (q[j] - p[j]), min(half, 4 * self.r)))

        def rect(t0, t1):
            x0, x1 = (t0, t1) if px == t else (self.a0, self.a1)
            y0, y1 = (t0, t1) if py == t else (self.a0, self.a1)
            return ("rect", x0, y0, x1, y1)

        ts = [s[j] for s in far] + [v for v, _ in cuts]
        beyond = [rect(min(ts) - (self.r if far else 0), max(ts) + (self.r if far else 0))] if far else []
        return ([rect(v - h, v + h) for v, h in cuts] if self.cut else []), beyond, False

    def length(self):
        """📏 The length of the run."""
        return sum(math.hypot(self.pts[n + 1][0] - self.pts[n][0], self.pts[n + 1][1] - self.pts[n][1]) for n in range(len(self.pts) - 1))

    def volume(self, ahead_of=None):
        """🧮 The steel volume of the pipe."""
        inner = self.r - self.wall if self.wall else 0.0
        v = math.pi * (self.r ** 2 - inner ** 2) * self.length()
        if ahead_of is None:
            return v
        lo, hi = self.rng("x")
        return v * max(0.0, min(1.0, (hi - ahead_of) / max(hi - lo, 1e-9)))

    def solid(self):
        """🧊 The pipe as a loft of round sections along its run."""
        ox, oy = ORG[self.bone]
        at = (lambda p: [R(self.at - ox), R(p[0] - oy), R(p[1])]) if self.axis == "x" else (lambda p: [R(p[0] - ox), R(p[1] - oy), R(self.at)])
        d = {"id": self.id, "kind": "loft", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "sections": [{"at": at(p), "rx": R(self.r), "ry": R(self.r)} for p in self.pts], "capStart": True, "capEnd": True}
        if self.slender:
            d["slender"] = True
        if self.texture:
            d["texture"] = True
        return repeated(self, d)

    def moved(self, d, tag):
        """➡️ A copy of the pipe moved by the world vector `d`."""
        c = super().moved(d, tag)
        a = PL[self.axis]
        c.at = self.at + d[self.axis]
        c.pts = [(u + d[a[0]], v + d[a[1]]) for u, v in self.pts]
        return c


class Bend(Part):
    """🌙 A round pipe bent in space along the centre line `pts` of (x, y, z) points: a loft of round sections in the volume; in a view a band of its true width per run, a new one where the run turns back on itself."""

    def __init__(self, id, pts, radius, wall=None, **k):
        self.pts, self.r, self.wall = pts, radius, wall
        ys, zs = [p[1] for p in pts], [p[2] for p in pts]
        super().__init__(id, "x", min(p[0] for p in pts) - radius, max(p[0] for p in pts) + radius, [(min(ys) - radius, min(zs) - radius), (max(ys) + radius, min(zs) - radius), (max(ys) + radius, max(zs) + radius), (min(ys) - radius, max(zs) + radius)], **k)

    def runs(self, view, pts=None):
        """〰️ The centre line on the paper of a view, split where it turns back on itself."""
        _, px, py, _ = VIEW[view]
        out = [[]]
        for p in pts or self.pts:
            q = (p["xyz".index(px)], p["xyz".index(py)])
            run = out[-1]
            if run and math.dist(run[-1], q) < 1e-3:
                continue
            if len(run) > 1 and (run[-1][0] - run[-2][0]) * (q[0] - run[-1][0]) + (run[-1][1] - run[-2][1]) * (q[1] - run[-1][1]) < -0.5 * math.dist(run[-2], run[-1]) * math.dist(run[-1], q):
                run = [run[-1]]
                out.append(run)
            run.append(q)
        return [run for run in out if len(run) > 1]

    def beyond(self, view, c, sign):
        """🔭 The lengths of the centre line beyond the plane `c` of a view and the points where the plane cuts it."""
        k = "xyz".index(VIEW[view][0])
        lengths, cuts = [[]], []
        for p, q in zip(self.pts, self.pts[1:]):
            ends = [sign * v[k] > sign * c for v in (p, q)]
            if ends[0] != ends[1]:
                t = (c - p[k]) / (q[k] - p[k])
                m = tuple(a + t * (b - a) for a, b in zip(p, q))
                cuts.append(m)
                lengths[-1] += [p, m] if ends[0] else [m, q]
                lengths += [[]] if ends[0] else []
            elif ends[0]:
                lengths[-1] += [p, q]
        return [length for length in lengths if length], cuts

    def proj(self, view, pts=None):
        """📽️ One band per run, round where the pipe turns into the line of sight, square at its two feet."""
        pts = pts or self.pts
        _, px, py, _ = VIEW[view]
        feet = [(p["xyz".index(px)], p["xyz".index(py)]) for p in (pts[0], pts[-1])]
        return [("poly", band(run, self.r, [min(math.dist(p, foot) for foot in feet) > 2e-3 for p in (run[0], run[-1])]), []) for run in self.runs(view, pts)]

    def section(self, view, c, sign):
        """✂️ The cut ovals of the pipe as squares of its diameter and the runs beyond the plane."""
        d, px, py, _ = VIEW[view]
        lo, hi = self.rng(d)
        if not lo < c < hi:
            return super().section(view, c, sign)
        lengths, cuts = self.beyond(view, c, sign)
        squares = [("rect", u - self.r, v - self.r, u + self.r, v + self.r) for u, v in ((m["xyz".index(px)], m["xyz".index(py)]) for m in cuts)]
        return squares if self.cut else [], [g for length in lengths for g in self.proj(view, length)], False

    def volume(self, ahead_of=None):
        """🧮 The steel volume of the pipe."""
        inner = self.r - self.wall if self.wall else 0.0
        return math.pi * (self.r ** 2 - inner ** 2) * sum(math.dist(a, b) for a, b in zip(self.pts, self.pts[1:]))

    def solid(self):
        """🧊 The pipe as a loft of round sections along its centre line."""
        ox, oy = ORG[self.bone]
        return {"id": self.id, "kind": "loft", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "sections": [{"at": [R(x - ox), R(y - oy), R(z)], "rx": R(self.r), "ry": R(self.r), "rotation": turn} for (x, y, z), turn in zip(self.pts, carried(self.pts))], "capStart": True, "capEnd": True}


def carried(pts):
    """🧭 The rotation (unit quaternion) of a section at every point of a line in space, square to the line and carried along it without twist, so that a tube keeps its full width on a straight run between two bends."""
    unit = lambda v: [c / math.hypot(*v) for c in v]
    cross = lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    steps = [unit([b - a for a, b in zip(p, q)]) for p, q in zip(pts, pts[1:])]
    along = [steps[0]] + [unit([a + b for a, b in zip(p, q)]) for p, q in zip(steps, steps[1:])] + [steps[-1]]
    out, x = [], min(([1, 0, 0], [0, 1, 0], [0, 0, 1]), key=lambda e: abs(sum(a * b for a, b in zip(e, along[0]))))
    for t in along:
        dot = sum(a * b for a, b in zip(x, t))
        x = unit([a - dot * b for a, b in zip(x, t)])
        y = cross(t, x)
        m = [[x[k], y[k], t[k]] for k in range(3)]
        w = 1 + m[0][0] + m[1][1] + m[2][2]
        squares = [1 + m[0][0] - m[1][1] - m[2][2], 1 - m[0][0] + m[1][1] - m[2][2], 1 - m[0][0] - m[1][1] + m[2][2]]
        products = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]]
        k = max(range(3), key=squares.__getitem__)
        q = [*products, w] if w > squares[k] else [*(squares[k] if n == k else m[n][k] + m[k][n] for n in range(3)), products[k]]
        out.append([round(c, 9) for c in unit(q)])
    return out


def straighten(pts, tolerance=5e-4):
    """📏 A polyline without the points that lie on the line between their neighbours."""
    if len(pts) < 3:
        return pts
    (ax, ay), (bx, by) = pts[0], pts[-1]
    length = math.hypot(bx - ax, by - ay)
    off = [abs((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / length if length > 1e-9 else math.dist(pts[0], (x, y)) for x, y in pts[1:-1]]
    n = max(range(len(off)), key=off.__getitem__) + 1
    return straighten(pts[:n + 1], tolerance)[:-1] + straighten(pts[n:], tolerance) if off[n - 1] > tolerance else [pts[0], pts[-1]]


def band(pts, r, caps, sharp=0.6):
    """🎗️ The outline a round pipe of the radius `r` casts along a run of the paper: mitred in its bends, rounded on the outer side of a sharp corner, where it passes through the line of sight, and with a round end where `caps` asks for one."""
    pts = straighten(pts)
    turns = [math.atan2(b[1] - a[1], b[0] - a[0]) for a, b in zip(pts, pts[1:])]
    at = lambda p, angle, reach=r: (p[0] + reach * math.cos(angle), p[1] + reach * math.sin(angle))
    sweep = lambda p, a, b: [at(p, a + (b - a) * m / 6) for m in range(7)]
    quarter = math.pi / 2
    left, right = [at(pts[0], turns[0] + quarter)], [at(pts[0], turns[0] - quarter)]
    for p, a, b in zip(pts[1:], turns, turns[1:]):
        turn = (b - a + math.pi) % (2 * math.pi) - math.pi
        mitre = r / math.cos(turn / 2)
        for side, q in ((left, quarter), (right, -quarter)):
            side += sweep(p, a + q, a + q + turn) if abs(turn) > sharp and turn * q < 0 else [at(p, a + q + turn / 2, mitre)]
    left.append(at(pts[-1], turns[-1] + quarter))
    right.append(at(pts[-1], turns[-1] - quarter))
    head = sweep(pts[-1], turns[-1] + quarter, turns[-1] - quarter)[1:-1] if caps[1] else []
    tail = sweep(pts[0], turns[0] - quarter, turns[0] - 3 * quarter)[1:-1] if caps[0] else []
    return left + head + right[::-1] + tail


def ribbon(pts, r):
    """🎗️ The outline of a band of the half width `r` along an open polyline of the paper."""
    left, right = [], []
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        nx, ny = -(b[1] - a[1]) / length * r, (b[0] - a[0]) / length * r
        left.append((p[0] + nx, p[1] + ny))
        right.append((p[0] - nx, p[1] - ny))
    return left + right[::-1]


def box(id, x0, x1, y0, y1, z0, z1, axis=None, **k):
    """📦 An axis-aligned box as a part."""
    ext = {"x": (x0, x1), "y": (y0, y1), "z": (z0, z1)}
    axis = axis or min("xyz", key=lambda a: abs(ext[a][1] - ext[a][0]))
    (p0, p1), (q0, q1) = ext[PL[axis][0]], ext[PL[axis][1]]
    return Part(id, axis, ext[axis][0], ext[axis][1], [(p0, q0), (p1, q0), (p1, q1), (p0, q1)], **k)


def panel(id, normal, n0, n1, ring, openings=(), **k):
    """🧱 A vertical wall panel across `normal` between `n0` and `n1` whose face is the ring of (along, height) points; an opening (a, b, y0, y1) that starts on the lowest edge of the ring is a notch, every other a hole."""
    base = min(p[1] for p in ring)
    notches = sorted(o for o in openings if o[2] <= base + 1e-9)
    out = []
    for n, p in enumerate(ring):
        out.append(p)
        q = ring[(n + 1) % len(ring)]
        if abs(p[1] - base) < 1e-9 and abs(q[1] - base) < 1e-9:
            inner = [o for o in notches if min(p[0], q[0]) - 1e-9 <= o[0] and o[1] <= max(p[0], q[0]) + 1e-9]
            for a, b, _, top in (inner if q[0] > p[0] else inner[::-1]):
                out += [(a, base), (a, top), (b, top), (b, base)] if q[0] > p[0] else [(b, base), (b, top), (a, top), (a, base)]
    holes = [[(a, c), (b, c), (b, d), (a, d)] for a, b, c, d in [o[:4] for o in openings] if c > base + 1e-9]
    conv = (lambda p: (p[1], p[0])) if normal == "x" else (lambda p: p)
    return Part(id, normal, n0, n1, [conv(p) for p in out], [[conv(p) for p in h] for h in holes], **k)


def wall(id, normal, n0, n1, h0, h1, y0, y1, openings=(), **k):
    """🧱 A rectangular wall panel from `h0` to `h1` along the wall and `y0` to `y1` in height."""
    return panel(id, normal, n0, n1, [(h0, y0), (h1, y0), (h1, y1), (h0, y1)], openings, **k)


def slab(id, y0, y1, ring, holes=(), **k):
    """🟫 A horizontal slab over a ring of (x, z) points."""
    return Part(id, "y", y0, y1, [(p[1], p[0]) for p in ring], [[(p[1], p[0]) for p in h] for h in holes], **k)


def rod(id, axis, a0, a1, u, v, d, sides=12, **k):
    """🥢 A straight round bar along a world axis as a prism of the same section area, centred at (`u`, `v`) of its profile plane."""
    r = d / 2 * math.sqrt(math.pi / (sides / 2 * math.sin(2 * math.pi / sides)))
    return Part(id, axis, a0, a1, [(u + r * math.cos(i * 2 * math.pi / sides), v + r * math.sin(i * 2 * math.pi / sides)) for i in range(sides)], **k)


def merge_rects(rects):
    """🧩 The outline of the union of axis-aligned rectangles as rings (outer rings and holes)."""
    xs = sorted({R(v) for r in rects for v in (r[0], r[2])})
    ys = sorted({R(v) for r in rects for v in (r[1], r[3])})
    xi, yi = {v: n for n, v in enumerate(xs)}, {v: n for n, v in enumerate(ys)}
    fill = set()
    for x0, y0, x1, y1 in rects:
        for a in range(xi[R(min(x0, x1))], xi[R(max(x0, x1))]):
            for b in range(yi[R(min(y0, y1))], yi[R(max(y0, y1))]):
                fill.add((a, b))
    edges = {}
    for a, b in fill:
        for (p, q), other in ((((a, b), (a + 1, b)), (a, b - 1)), (((a + 1, b), (a + 1, b + 1)), (a + 1, b)), (((a + 1, b + 1), (a, b + 1)), (a, b + 1)), (((a, b + 1), (a, b)), (a - 1, b))):
            if other not in fill:
                edges.setdefault(p, []).append(q)
    rings = []
    while edges:
        start = next(iter(edges))
        ring, at, came = [start], start, None
        while True:
            nexts = edges[at]
            if len(nexts) == 1 or came is None:
                to = nexts[0]
            else:
                dx, dy = at[0] - came[0], at[1] - came[1]
                to = max(nexts, key=lambda q: dx * (q[1] - at[1]) - dy * (q[0] - at[0]))
            nexts.remove(to)
            if not nexts:
                del edges[at]
            came, at = at, to
            if at == start:
                break
            ring.append(at)
        pts = [(xs[a], ys[b]) for a, b in ring]
        slim = [p for n, p in enumerate(pts) if not ((pts[n - 1][0] == p[0] == pts[(n + 1) % len(pts)][0]) or (pts[n - 1][1] == p[1] == pts[(n + 1) % len(pts)][1]))]
        rings.append(slim)
    return rings


def geom(g, ox, oy):
    """✏️ A projected outline as the geometry members of a shape."""
    if g[0] == "rect":
        _, x0, y0, x1, y1 = g
        return {"kind": "rect", "x": R(min(x0, x1) - ox), "y": R(min(y0, y1) - oy), "w": R(abs(x1 - x0)), "h": R(abs(y1 - y0))}
    _, ring, holes = g
    if not holes:
        return {"kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in ring], "closed": True}
    return {"kind": "path", "d": rings_path([ring] + holes, ox, oy)}


def rings_path(rings, ox=0.0, oy=0.0):
    """〰️ Rings as the subpaths of one path."""
    return " ".join("M " + " L ".join(f"{R(x - ox)} {R(y - oy)}" for x, y in r) + " Z" for r in rings)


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


def crop_outline(g, window):
    """🪟 A projected outline cut down to a window (x0, y0, x1, y1) of the paper, or nothing."""
    x0, y0, x1, y1 = window
    if g[0] == "rect":
        a0, b0, a1, b1 = max(min(g[1], g[3]), x0), max(min(g[2], g[4]), y0), min(max(g[1], g[3]), x1), min(max(g[2], g[4]), y1)
        return ("rect", a0, b0, a1, b1) if a1 - a0 > 1e-6 and b1 - b0 > 1e-6 else None
    rings = []
    for ring in [g[1]] + g[2]:
        for i, c, above in ((0, x0, True), (0, x1, False), (1, y0, True), (1, y1, False)):
            ring = clip(ring, i, c, above) if len(ring) > 2 else []
        rings.append(ring)
    return ("poly", rings[0], [r for r in rings[1:] if len(r) > 2]) if len(rings[0]) > 2 else None


def render(parts, view, s, facing="forward", plane=None, context="standard", window=None, buried=()):
    """🖼️ The shapes of one view of the parts: painter's order from far to near, parts wholly hidden behind one nearer opaque part left out, the cut faces on top, those of one material merged into one poché with its hatch. An elevation (`context` "elevation") shows no interior, its glass is opaque, and `buried` bands (u0, u1, level) cut away what stands in the ground."""
    d, px, py, sg = VIEW[view]
    sign = sg if facing == "forward" else -sg
    drawing = context != "standard"
    items = []
    front = min((min(sign * v for v in p.rng(d)) for p in parts if p.cls == "wall"), default=0.0)
    for p in (piece for part in parts for piece in part.pieces(view)):
        if context in p.omit or (context == "elevation" and p.role == "ground"):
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
        if window and p.role == "ground":
            beyond = [g for g in (crop_outline(g, window) for g in beyond) if g]
            cuts = [g for g in (crop_outline(g, window) for g in cuts) if g]
            if not cuts and not beyond:
                continue
        if buried and p.role != "ground":
            beyond = [c for g in beyond for c in (crop_outline(g, (u0, level, u1, 1e6)) for u0, u1, level in buried) if c]
            if not beyond and not cuts:
                continue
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
    if plane is None and not drawing:
        seen = {it[2].region for it in kept}
        for it in culled:
            if it[2].region and it[2].region not in seen:
                seen.add(it[2].region)
                kept.append(it)
    kept.sort(key=lambda it: (-it[0], -it[1]))
    shapes, merged = [], {}
    dark = s >= 200
    for n, (near, far, p, cuts, beyond, full) in enumerate(kept):
        ox, oy = ORG[p.bone] if view == "elevation" else (0.0, 0.0)
        role = "ground" if drawing and p.role == "ground" else "body" if p.role == "ground" or (s == 500 and p.role != "texture") else "detail" if context == "elevation" and p.cls == "glass" and PENS[s]["detail"] else p.role
        base = {"bone": p.bone, "role": role, "filled": True, "tone": p.tone, "material": p.mat}
        if p.role == "ground":
            base["penMm"] = (PENS[s]["detail"] or 0.13) if context == "plan" else PENS[s]["ground"]
        elif context == "elevation":
            rank = next(n for n, (limit, _) in enumerate(DEPTH_PEN) if near - front < limit)
            base["tone"] = round(max(0.0, p.tone - 0.12 * rank), 2)
            if role == "body":
                base["penMm"] = max(0.13, round(PENS[s]["body"] * DEPTH_PEN[rank][1], 3))
        if p.region and not drawing:
            base["region"] = p.region
        pen = base.get("penMm") or PENS[s][role] or 0.1
        need = THIN_AS_LINE_M.get(s, 0.0)
        if isinstance(p, Bend) and 2 * p.r < need:
            lengths = [p.pts] if full else p.beyond(view, plane + EPS, sign)[0]
            for m, run in enumerate(run for length in lengths for run in p.runs(view, length)):
                shapes.append({"id": f"{p.id}-run-{m + 1}", **base, "filled": False, "penMm": max(0.1, round(2 * p.r * 1000 / s, 3)), "z": n + 1, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in run], "closed": False})
            beyond = []
        for m, g in enumerate(beyond):
            id = p.id if m == 0 else f"{p.id}-far-{m}"
            if isinstance(p, Pipe) and VIEW[view][0] == p.axis and g[0] == "poly" and 2 * p.r < need:
                shapes.append({"id": id, **base, "filled": False, "penMm": max(0.1, round(2 * p.r * 1000 / s, 3)), "z": n + 1, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in p.ring_to(p.pts, px, py)], "closed": False})
                continue
            b = bbox([g])
            w, h = b[2] - b[0], b[3] - b[1]
            if max(w, h) < need:
                continue
            if min(w, h) < need and (g[0] == "rect" or len(g[1]) == 4 or isinstance(p, Pipe)):
                line = [((b[0] + b[2]) / 2, b[1]), ((b[0] + b[2]) / 2, b[3])] if w < h else [(b[0], (b[1] + b[3]) / 2), (b[2], (b[1] + b[3]) / 2)]
                shapes.append({"id": id, **base, "filled": False, "penMm": max(pen, 0.13, round(min(w, h) * 1000 / s, 3)), "z": n + 1, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
                continue
            if context == "elevation" and p.cls == "glass":
                shapes.append({"id": f"{id}-room", "bone": p.bone, "role": "glazing", "filled": True, "tone": 0.5, "z": n + 0.9, **geom(g, ox, oy)})
            shapes.append({"id": id, **base, "z": n + 1, **geom(g, ox, oy)})
        if p.decor and beyond:
            for m, line in enumerate(p.decor(view, plane, sign)):
                shapes.append({"id": f"{p.id}-line-{m + 1}", "bone": p.bone, "role": "texture" if PENS[s]["texture"] else "detail" if PENS[s]["detail"] else "body", "filled": False, "tone": 0.35, "z": n + 1.5, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
        for m, g in enumerate(cuts):
            b = bbox([g])
            w, h = b[2] - b[0], b[3] - b[1]
            if min(w, h) < max(CUT_AS_LINE_M.get(s, 0.0), need) and (g[0] == "rect" or len(g[1]) == 4):
                line = [((b[0] + b[2]) / 2, b[1]), ((b[0] + b[2]) / 2, b[3])] if w < h else [(b[0], (b[1] + b[3]) / 2), (b[2], (b[1] + b[3]) / 2)]
                shapes.append({"id": f"{p.id}-cut-{m + 1}", **{k: v for k, v in base.items() if k != "region"}, "filled": False, "penMm": max(pen, 0.13), "z": 2 * len(kept) + n + 2, "cut": True, "kind": "poly", "points": [[R(x - ox), R(y - oy)] for x, y in line], "closed": False})
                continue
            hatch = None if role == "glazing" or dark else p.hatch or HATCH_OF.get(p.mat)
            tone = 0.0 if dark and role != "glazing" else p.tone
            if g[0] == "rect":
                merged.setdefault((p.bone, p.mat, role, hatch, tone, base.get("penMm")), []).append((g[1] - ox, g[2] - oy, g[3] - ox, g[4] - oy))
                continue
            c = {"id": f"{p.id}-cut-{m + 1}", **{k: v for k, v in base.items() if k != "region" and not (dark and k == "material")}, "tone": tone, "z": 2 * len(kept) + n + 2, "cut": True, **geom(g, ox, oy)}
            if hatch:
                c["hatch"] = hatch
            shapes.append(c)
    for n, ((bone, mat, role, hatch, tone, pen), rects) in enumerate(sorted(merged.items(), key=lambda kv: str(kv[0]))):
        c = {"id": f"cut-{mat}-{bone}-{n + 1}", "bone": bone, "role": role, "filled": True, "tone": tone, "z": len(kept) + n + 2, "cut": True, "kind": "path", "d": rings_path(merge_rects(rects))}
        if not dark or role == "glazing":
            c["material"] = mat
        if pen:
            c["penMm"] = pen
        if hatch:
            c["hatch"] = hatch
        if mat in LIGHT_CUT and not dark:
            del c["cut"]
            c["penMm"] = PENS[s]["body"]
        shapes.append(c)
    return shapes


def label(id, x, y, en, de=None, size=1.8, anchor="middle", turn=False, bold=False):
    """🔤 A text of a drawing in both languages: (`x`, `y`) is the anchor on the baseline in the metres of the forward view, `size` the paper height in millimetres; `turn` stands it upright, readable from the right."""
    d = {"kind": "text", "id": id, "x": R(x), "y": R(y), "text": T(en, de), "sizeMm": size, "anchor": anchor}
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


def stacked(id, s, cx, cy, name, figure, name_mm, figure_mm, turn=False, bold=False):
    """🏷️ A name and, below it in the smaller size, a figure as two texts around a centre; `turn` stands both upright side by side, the name on the left."""
    u = s / 1000
    a, b = (LINE_GAP_MM + CAP * name_mm) / 2 * u, (LINE_GAP_MM + CAP * figure_mm) / 2 * u
    if turn:
        return [centred(f"{id}-name", s, cx - b, cy, *name, size=name_mm, turn=True, bold=bold), centred(f"{id}-area", s, cx + a, cy, *figure, size=figure_mm, turn=True)]
    return [centred(f"{id}-name", s, cx, cy + b, *name, size=name_mm, bold=bold), centred(f"{id}-area", s, cx, cy - a, *figure, size=figure_mm)]


def metres(v):
    """📐 A length in metres with two decimals, English with the dot, German with the comma."""
    en = f"{abs(v):.2f}"
    return en, en.replace(".", ",")


def square_metres(a):
    """🟦 An area in square metres with one decimal."""
    en = f"{a:.1f} m²"
    return en, en.replace(".", ",")


def stroke(id, pts, s, closed=False, pen=None, tone=0.1):
    """〰️ An annotation line of a drawing in the frame of the site bone."""
    role = "detail" if PENS[s]["detail"] else "body"
    d = {"id": id, "bone": "site", "role": role, "filled": False, "tone": tone, "z": 9000, "kind": "poly", "points": [[R(x), R(y)] for x, y in pts], "closed": closed}
    if pen:
        d["penMm"] = pen
    return d


def dashed(id, pts, s, on=0.25, off=0.15, closed=False, pen=0.13):
    """🪡 A dashed annotation line through points: dashes of `on` and gaps of `off` paper-independent metres at 1:50, scaled with the drawing."""
    k = s / 50
    segs = []
    ring = list(pts) + ([pts[0]] if closed else [])
    for n in range(len(ring) - 1):
        (ax, ay), (bx, by) = ring[n], ring[n + 1]
        length = math.hypot(bx - ax, by - ay)
        m = max(1, round((length + off * k) / ((on + off) * k)))
        unit = length / (m * (on + off) - off)
        for i in range(m):
            t0, t1 = i * (on + off) * unit / length, (i * (on + off) + on) * unit / length
            segs.append(f"M {R(ax + (bx - ax) * t0)} {R(ay + (by - ay) * t0)} L {R(ax + (bx - ax) * t1)} {R(ay + (by - ay) * t1)}")
    return {"id": id, "bone": "site", "role": "detail" if PENS[s]["detail"] else "body", "filled": False, "tone": 0.1, "z": 9000, "penMm": pen, "kind": "path", "d": " ".join(segs)}


def arc(cx, cy, r, a0, a1, n=24):
    """🌗 Points of a circular arc in degrees."""
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def chain(id, s, stops, at, along_x=True, mirror=False, avoid=()):
    """📏 A dimension chain through the stops along one paper axis at the offset `at`, with ticks and the lengths in metres: the figure of a horizontal chain stands above its line, the figure of a vertical chain is turned and stands on the paper left of its line, in a reverse drawing too; a figure that would lie on one of the `avoid` positions (the cut lines of the sections) moves to the middle of the longer free part of its segment, and a figure too long for its segment is left out."""
    out = []
    stops = sorted({R(v) for v in stops})
    pt = (lambda v, o=0.0: (v, at + o)) if along_x else (lambda v, o=0.0: (at + o, v))
    out.append(stroke(f"{id}-line", [pt(stops[0]), pt(stops[-1])], s, pen=0.13))
    u = s / 1000
    h = TICK_MM * u / 2 / math.sqrt(2)
    for n, v in enumerate(stops):
        out.append(stroke(f"{id}-tick-{n + 1}", [pt(v - h, -h), pt(v + h, h)], s, pen=0.18))
    for n in range(len(stops) - 1):
        en, de = metres(stops[n + 1] - stops[n])
        need = ((0.66 * (len(en) - 1) + 0.24) * FIGURE_AT_MM[s] * 1.04 + 1.0) * u
        lo, hi = stops[n], stops[n + 1]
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
