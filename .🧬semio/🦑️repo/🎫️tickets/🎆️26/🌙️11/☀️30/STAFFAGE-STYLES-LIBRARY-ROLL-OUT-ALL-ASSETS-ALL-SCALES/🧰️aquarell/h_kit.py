"""🏠 The kit of the houses lane on top of `board.py` and `c_kit.py`: a house on its site block painted in rest-world metres (x ahead = east, y up, z left = north).

The side elevation looks from the south (x to the right), the front from the east (z to the right), the plan from above (x to the right, z up); the light falls from the upper left of every view.
The kit places nothing itself: a sheet `<slug>.py` gives every wash its own box, its own sway (how far each edge bows, in metres, outward positive) and its own depth; the kit lays the spline, carries
the stroke into the frame of its bone, ranks the strokes of a view from far to near by the depth they were given and spells the soft bodies of the model.

Usage: `from h_kit import *`, `p = House("<slug>", 100, PALETTE)`, washes and bodies, `p.finish(decisions, volume_decisions, notes)`.
"""
import os, sys
from contextlib import contextmanager

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import board
from board import *
from c_kit import Kit
from garden import orient

board.AUTHOR = "Semio staffage aquarell modelling artist (Claude)"
board.CREATED = "2026-12-28"
FAR = -1e6


def edge(a, b, bows, normal):
    """〰️ The hand-set points between two corners: each bow pushes one evenly spaced point off the ruled line along `normal`."""
    bows = bows if isinstance(bows, (tuple, list)) else (bows,)
    count = len(bows) + 1
    return [(a[0] + (b[0] - a[0]) * (i + 1) / count + normal[0] * bow, a[1] + (b[1] - a[1]) * (i + 1) / count + normal[1] * bow) for i, bow in enumerate(bows)]


def quad(a0, b0, a1, b1, sway):
    """▭ A freehand rectangle: corners where the brush is lifted and the bows of top, right, bottom and left."""
    top, right, bottom, left = sway
    return [(a0, b1, K), *edge((a0, b1), (a1, b1), top, (0, 1)), (a1, b1, K), *edge((a1, b1), (a1, b0), right, (1, 0)), (a1, b0, K), *edge((a1, b0), (a0, b0), bottom, (0, -1)), (a0, b0, K), *edge((a0, b0), (a0, b1), left, (-1, 0))]


SWAYS = [((0.012, -0.008), 0.008, (-0.008, 0.01), 0.007), ((-0.006, 0.012), 0.006, (0.01, -0.006), 0.009), ((0.01, 0.004), -0.006, (0.006, 0.01), 0.006), ((0.004, -0.01, 0.008), 0.009, (-0.009, 0.007), -0.005), ((0.009, -0.005), 0.004, (0.008, -0.01), 0.008)]


def eased(points, r):
    """🫳 An outline whose corners are broken by the brush: three points on an arc of about `r` instead of each corner."""
    out = []
    for i, q in enumerate(points):
        a, b = points[i - 1], points[(i + 1) % len(points)]
        la, lb = math.dist(a, q), math.dist(b, q)
        k = min(r, 0.3 * la, 0.3 * lb)
        p0, p2 = [q[j] + (a[j] - q[j]) * k / la for j in (0, 1)], [q[j] + (b[j] - q[j]) * k / lb for j in (0, 1)]
        out += [tuple(p0), tuple(0.25 * p0[j] + 0.5 * q[j] + 0.25 * p2[j] for j in (0, 1)), tuple(p2)]
    return out


def box2(a0, b0, a1, b1):
    """▫️ The four corners of an opening."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def grown(openings, least):
    """🔍 The openings as a coarser scale shows them: enlarged about their centres to `least`, as `window` enlarges its pane."""
    out = []
    for a0, a1, y0, y1 in openings:
        ca, cy, ha, hy = (a0 + a1) / 2, (y0 + y1) / 2, max(a1 - a0, least) / 2, max(y1 - y0, least) / 2
        out.append((ca - ha, ca + ha, cy - hy, cy + hy))
    return out


def bent(corners, radius, r, steps=8):
    """〰️ One line with equal bends: straight between hand-placed corners (x, y, z), every inner corner an arc of `radius` in `steps` parts; returns the stations (x, y, z, r) of a pipe. A corner may carry its own radius as fourth number."""
    out = [(*corners[0][:3], r)]
    for a, q, b in zip(corners, corners[1:], corners[2:]):
        R = q[3] if len(q) > 3 else radius
        da, db = [a[i] - q[i] for i in range(3)], [b[i] - q[i] for i in range(3)]
        la, lb = math.hypot(*da), math.hypot(*db)
        da, db = [v / la for v in da], [v / lb for v in db]
        angle = math.acos(max(-1, min(1, sum(x * y for x, y in zip(da, db)))))
        if angle > math.pi - 0.02: continue
        t = R / math.tan(angle / 2)
        mid = [x + y for x, y in zip(da, db)]
        lm = math.hypot(*mid)
        centre = [q[i] + mid[i] / lm * R / math.sin(angle / 2) for i in range(3)]
        e1 = [(q[i] + da[i] * t - centre[i]) / R for i in range(3)]
        e2 = [-v for v in da]
        sweep = math.pi - angle
        for k in range(steps + 1):
            f_ = sweep * k / steps
            out.append((*[centre[i] + R * (e1[i] * math.cos(f_) + e2[i] * math.sin(f_)) for i in range(3)], r))
    out.append((*corners[-1][:3], r))
    near = lambda a, b: math.dist(a[:3], b[:3]) < 1.2 * r
    if near(out[0], out[1]): out.pop(0)
    if near(out[-1], out[-2]): out.pop()
    return out


def inset(outline, depth):
    """🧱 The outline (counter-clockwise, x to the right and z up) drawn inwards by `depth`, one number or one per edge, its corners mitred."""
    n = len(outline)
    depth = depth if isinstance(depth, (list, tuple)) else [depth] * n
    lines = []
    for (a, b), d in zip(zip(outline, outline[1:] + outline[:1]), depth):
        l_ = math.dist(a, b)
        u = ((b[0] - a[0]) / l_, (b[1] - a[1]) / l_)
        lines.append(((a[0] - u[1] * d, a[1] + u[0] * d), u))
    out = []
    for (p, u), (q, v) in zip(lines[-1:] + lines[:-1], lines):
        k = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0])
        out.append((p[0] + u[0] * k, p[1] + u[1] * k))
    return out


def lattice(a0, a1, y0, y1, openings, size, step, figure, bare=(), gap=0.05):
    """🔶 The figures of one wall in offset rows, whole ones only and never on an opening (from, to, sill, head): `size` (wide, high) and `step` (along, up) are hand-set, `figure(x, y, wide, high)` draws one, and a small hand-set nudge keeps the brush from printing the same mark twice."""
    (w, h), (dx, dy) = size, step
    nudge = (0.02, -0.03, 0.01, 0.03, -0.02)
    rows = int((y1 - y0 - h) / dy + 1e-6) + 1
    foot = y0 + (y1 - y0 - h - (rows - 1) * dy) / 2 + h / 2
    count = int((a1 - a0 - w) / dx + 1e-6) + 1
    out = []
    for r_ in range(rows):
        odd = r_ % 2
        first = (a0 + a1) / 2 - (count - 1) * dx / 2 + odd * dx / 2
        for i in range(count - odd):
            if (r_, i) in bare: continue
            x, y = first + i * dx + nudge[(r_ + 2 * i) % 5] * w, foot + r_ * dy
            if any(x + w / 2 + gap > o[0] and x - w / 2 - gap < o[1] and y + h / 2 + gap > o[2] and y - h / 2 - gap < o[3] for o in openings): continue
            out.append(figure(x, y, w * (1 + nudge[(3 * r_ + i) % 5]), h))
    return out


def upright(a0, a1, foot, top, openings, steps, widths, beat=0, margin=(0.14, 0.38), gap=0.08, ends=(0.0, 0.05, 0.02, 0.09, 0.03)):
    """🪵 Upright strokes of one wall in a hand-set irregular rhythm (`steps` between them, their `widths`), each from foot to top and lifted off the paper where a window sits."""
    out, x, i = [], a0 + 0.55 * steps[beat % len(steps)], beat
    while x < a1 - widths[i % len(widths)] - 0.12:
        w = widths[i % len(widths)]
        low, high = (foot(x) if callable(foot) else foot) + margin[0] + ends[i % 5], top - margin[1] - ends[(i + 2) % 5]
        spans = [(low, high)]
        for o in openings:
            if x + w + 0.05 > o[0] and x - 0.05 < o[1]: spans = [s for a, b in spans for s in ((a, min(b, o[2] - gap)), (max(a, o[3] + gap), b)) if s[1] - s[0] > 0.3]
        out += [[(x, a), (x + w, a + 0.01), (x + w - 0.01, b), (x + 0.01, b - 0.015)] for a, b in spans]
        x += steps[i % len(steps)] + w * 0.4
        i += 1
    return out


def band(stations, half):
    """🎗️ The plan outline of a thin upright plate that follows a line of stations (x, y, z, …) with `half` its thickness on both sides."""
    q = [(p[0], p[2]) for p in stations]
    left, right = [], []
    for i, c in enumerate(q):
        a, b = q[max(0, i - 1)], q[min(len(q) - 1, i + 1)]
        l_ = math.hypot(b[0] - a[0], b[1] - a[1])
        nx, nz = -(b[1] - a[1]) / l_ * half, (b[0] - a[0]) / l_ * half
        left.append((c[0] + nx, c[1] + nz)); right.append((c[0] - nx, c[1] - nz))
    return left + right[::-1]


class House(Kit):
    """🏡 One house at one scale."""

    def __init__(self, slug, scale, palette):
        self.slug = slug
        super().__init__("🏠️houses/" + slug, scale)
        self.palette, self.depth, self.scale = palette, {E_: {}, F_: {}, P_: {}}, int(scale)
        self.terrain, self.drawn, self.built = ("soil", "lawn", "path", "street", "slope"), {E_: [], F_: [], P_: []}, []
        self.floor = 0.0
        self.level = {50: 3, 100: 2, 200: 1, 500: 0}[self.scale]
        self.brush, self.turn, self.nth = None, None, 0
        self.cuts, self.plates, self.shells = [], [], []

    def loaded(self, sway):
        """🖌️ The same hand on a smaller sheet: with `brush` set, a sway written for 1:50 keeps at most (9, 2, 1, 1) bows per edge and bows (1, 1.6, 2.6, 6) times as far, so the edge stays 1 to 2 % of the form on paper with fewer placed points."""
        if not self.brush: return sway
        keep, far = (1, 1, 2, 9)[self.level], (6, 2.6, 1.6, 1)[self.level]
        return tuple(tuple(b * far for b in (edge_ if isinstance(edge_, (tuple, list)) else (edge_,))[:keep]) for edge_ in sway)

    def at(self, level):
        """🔍 Whether this scale is at least as rich as `level` (3: 1:50, 2: 1:100, 1: 1:200, 0: 1:500)."""
        return self.level >= level

    def here(self, bone, point):
        frame = self.s.bones[bone]["frame"]
        return tuple(sum((p - o) * s for p, o, s in zip(point, frame["o"], frame[a])) for a in "uvw")

    def _rank(self, view, id, depth, points=None):
        self.depth[view][id] = depth
        if points and depth != FAR and not id.startswith(self.terrain): self.drawn[view] += [q[:2] for q in points]

    def agreement(self):
        """📏 How far the box of the modelled house (ground solids and what lies under the lawn level `floor` left out) leaves the box of the drawn house (terrain washes and ground washes left out), per view, relative to the drawn extent."""
        out = {}
        for view, (i, j) in ((E_, (0, 1)), (F_, (2, 1)), (P_, (0, 2))):
            a = [f(q[k] for q in self.drawn[view]) for f in (min, max) for k in (0, 1)]
            b = [f(max(q[k], self.floor) if k == 1 else q[k] for q in self.built) for f in (min, max) for k in (i, j)]
            out[view] = max(abs(a[n] - b[n]) / (a[2 + n % 2] - a[n % 2]) for n in range(4))
        return out

    def wash(self, view, id, bone, ink, points, depth, role="body", hatch=None, holes=(), curve=True):
        """💧 A first wash inside its pencil line, placed in the coordinates of the view."""
        _, swatch, tone = self.palette[ink]
        self.s.wash(view, id, bone, points, swatch, tone, 0, role=role, hatch=hatch, holes=holes, curve=curve)
        self._rank(view, id, depth, points)

    def reserve(self, view, id, bone, points, depth):
        """⬜ Opaque paper under a wash that stands in front of washes of its own bone: the style knocks the paper out once per bone, so a wall or roof would let the parts of the same bone behind it show through; role `glazing` is the one the style paints flat and without a line."""
        self.s._stroke(view, id, bone, [q[:2] for q in points], "paper", 0.97, 0, "glazing", True, False, True, None)
        self.depth[view][id] = depth

    def touch(self, view, id, bone, ink, points, depth, hatch=None):
        """🌊 A second wash without a line."""
        _, swatch, tone = self.palette[ink]
        self.s.glaze(view, id, bone, points, swatch, tone, 0, hatch=hatch)
        self._rank(view, id, depth, points)

    def line(self, view, id, bone, points, depth, closed=False):
        """✏️ A graphite stroke."""
        self.s.pencil(view, id, bone, points, 0, closed=closed)
        self._rank(view, id, depth, points)

    def cast(self, view, id, bone, points):
        """🌫️ The ultramarine wash on the ground."""
        self.s.ground(view, id, bone, points)
        self._rank(view, id, FAR)

    def rect(self, view, id, bone, ink, a0, b0, a1, b1, sway, depth, role="body", hatch=None):
        """▭ A freehand rectangular wash."""
        (self.touch if role == "texture" else self.wash)(view, id, bone, ink, quad(a0, b0, a1, b1, self.loaded(sway)), depth, **({} if role == "texture" else {"role": role}), hatch=hatch)


    def mass(self, id, bone, ink, X, Y, Z, role="body", exp=12, ease=0.05, swell=(0.0, 0.0), lean=(0.0, 0.0)):
        """🧊 A soft block of the model: a loft rising along y through rounded sections, eased at foot and head, swelling and leaning by hand."""
        material, swatch, tone = self.palette[ink]
        cx, cz, hx, hz = (X[0] + X[1]) / 2, (Z[0] + Z[1]) / 2, (X[1] - X[0]) / 2, (Z[1] - Z[0]) / 2
        e = min(ease, 0.3 * (Y[1] - Y[0]), 0.45 * hx, 0.45 * hz)
        rings = [(cx, Y[0], cz, hx - 0.7 * e, hz - 0.7 * e), (cx, Y[0] + e, cz, hx, hz), (cx + lean[0], (Y[0] + Y[1]) / 2, cz + lean[1], hx + swell[0], hz + swell[1]), (cx, Y[1] - e, cz, hx, hz), (cx, Y[1], cz, hx - 0.7 * e, hz - 0.7 * e)]
        frame = self.s.bones[bone]["frame"]
        q = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
        self.add(soft(id, bone, material, swatch, [(*self.here(bone, ring_[:3]), ring_[3], ring_[4], exp) for ring_ in rings], rot=q, tone=tone, role=role))
        if role != "ground": self.built += [(X[0] - max(swell[0], 0), Y[0], Z[0] - max(swell[1], 0)), (X[1] + max(swell[0], 0), Y[1], Z[1] + max(swell[1], 0))]

    def rings(self, id, bone, ink, rings, role="body", exp=12):
        """🪜 A soft body of the model through hand-placed level rings (centre x, y, centre z, half x, half z), rising along y: vaults, gables, tapering things."""
        material, swatch, tone = self.palette[ink]
        frame = self.s.bones[bone]["frame"]
        q = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
        self.add(soft(id, bone, material, swatch, [(*self.here(bone, r[:3]), r[3], r[4], exp) for r in rings], rot=q, tone=tone, role=role))
        if role != "ground": self.built += [(r[0] + s * r[3], r[1], r[2] + s * r[4]) for r in rings for s in (-1, 1)]

    def prism(self, id, bone, ink, outline, Y, role="body", radius=0.05):
        """🔷 A body of the model with a hand-placed plan outline (world x, z, counter-clockwise seen from above) pushed from Y[0] to Y[1], corners eased; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1])) < 0: outline = outline[::-1]
        placed = [self.here(bone, (x, Y[0], z)) for x, z in outline]
        top = self.here(bone, (outline[0][0], Y[1], outline[0][1]))[1]
        self.add(cut(id, bone, material, swatch, [(q[2], q[0]) for q in placed], "zx", placed[0][1], top, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for x, z in outline for y in Y]

    def section(self, id, bone, ink, profile, X, role="body", radius=0.05):
        """⛰️ A body of the model with a hand-placed long section (world z, y) pushed across from X[0] to X[1]: hills, banks, ramps; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(profile, profile[1:] + profile[:1])) < 0: profile = profile[::-1]
        placed = [self.here(bone, (X[0], y, z)) for z, y in profile]
        far = self.here(bone, (X[1], profile[0][1], profile[0][0]))[0]
        self.add(cut(id, bone, material, swatch, [(q[1], q[2]) for q in placed], "yz", placed[0][0], far, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for z, y in profile for x in X]

    def face(self, id, bone, ink, profile, Z, role="body", radius=0.05):
        """📐 A body of the model with a hand-placed cross section (world x, y) pushed along from Z[0] to Z[1]: stairs, gables; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        placed = [self.here(bone, (x, y, Z[0])) for x, y in profile]
        far = self.here(bone, (profile[0][0], profile[0][1], Z[1]))[2]
        self.add(cut(id, bone, material, swatch, [(q[0], q[1]) for q in placed], "xy", placed[0][2], far, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for x, y in profile for z in Z]

    def block(self, id, bone, ink, X, Y, Z, e=None, f=None, p=None, role="body", solid="body", hatch=None, **body):
        """🧱 A mass: its wash in every view that is given a sway (elevation `e`, front `f`, plan `p`) and its soft body."""
        if e is not None: self.rect(E_, id, bone, ink, X[0], Y[0], X[1], Y[1], e, -Z[0], role, hatch)
        if f is not None: self.rect(F_, id, bone, ink, Z[0], Y[0], Z[1], Y[1], f, X[1], role, hatch)
        if p is not None: self.rect(P_, id, bone, ink, X[0], Z[0], X[1], Z[1], p, Y[1], role, hatch)
        if solid: self.mass(id, bone, ink, X, Y, Z, role=solid, **body)

    def pane(self, id, bone, ink, face, a0, a1, y0, y1, at, sway=None, proud=0.03, thick=0.07, role="glazing", solid="glazing", lift=0.01):
        """🪟 A flat touch on a face: `s`/`n` at z = `at` from x a0 to a1, `e`/`w` at x = `at` from z a0 to a1; drawn where the view shows the face (south in the elevation, east in the front), a thin body proud of the face in the model."""
        if sway is not None and face == "s": self.rect(E_, id, bone, ink, a0, y0, a1, y1, sway, -at + lift, role)
        if sway is not None and face == "e": self.rect(F_, id, bone, ink, a0, y0, a1, y1, sway, at + lift, role)
        if not solid: return
        out = {"s": -1, "n": 1, "e": 1, "w": -1}[face] * (proud - thick / 2)
        if face in "sn": self.mass(id, bone, ink, (a0, a1), (y0, y1), (at + out - thick / 2, at + out + thick / 2), role=solid, ease=0.02)
        else: self.mass(id, bone, ink, (at + out - thick / 2, at + out + thick / 2), (y0, y1), (a0, a1), role=solid, ease=0.02)

    def lid(self, id, bone, ink, X, Z, at, sway=None, proud=0.03, thick=0.07, role="texture", solid="texture", lift=0.01):
        """🔝 A flat touch on a horizontal face at y = `at`, drawn in the plan."""
        if sway is not None: self.rect(P_, id, bone, ink, X[0], Z[0], X[1], Z[1], sway, at + lift, role)
        if solid: self.mass(id, bone, ink, X, (at + proud - thick, at + proud), Z, role=solid, ease=0.02)

    def many(self, view, id, bone, ink, figures, depth, role="texture"):
        """🖌️ Several figures set down with one loaded brush: one wash of the drawing with as many blots as figures."""
        if not figures: return
        _, swatch, tone = self.palette[ink]
        rings = [[(*q[:2], K) for q in ring_] for ring_ in figures]
        self.s._stroke(view, id, bone, rings[0], swatch, tone, 0, role, True, False, True, None, rings[1:] or ())
        self._rank(view, id, depth, [q for ring_ in rings for q in ring_])

    def pipe(self, id, bone, ink, points, views=ALL, role="body", line=True, again=None):
        """🟡 One brush line through placed world points (x, y, z, radius): the same soft body in the three views and in the model."""
        material, swatch, tone = self.palette[ink]
        placed = [self.here(bone, q[:3]) for q in points]
        unit = lambda v: tuple(c / math.hypot(*v) for c in v)
        cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
        side, sections = None, []
        for i, q in enumerate(placed):  # the section is carried along the line without turning about it, so the pipe keeps its thickness between two bends
            along = unit(tuple(sum(c) for c in zip(*(unit(tuple(b - a for a, b in zip(placed[j], placed[j + 1]))) for j in (i - 1, i) if 0 <= j < len(placed) - 1))))
            if side is None: side = unit(cross(along, (0.0, 1.0, 0.0) if abs(along[1]) < 0.9 else (1.0, 0.0, 0.0)))
            dot = sum(a * b for a, b in zip(side, along))
            side = unit(tuple(a - dot * b for a, b in zip(side, along)))
            up = cross(along, side)
            sections.append({"at": [round(c, 5) for c in q], "rx": points[i][3], "ry": points[i][3], "rotation": [round(c, 6) for c in orient([[side[k], up[k], along[k]] for k in range(3)])]})
        role_ = role if line else "texture"
        for view in views: self.s._add(view, {"id": id, "bone": bone, "role": role_, "z": 0, "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": sections})
        self.add({"id": id, "kind": "loft", "bone": bone, "material": material, "role": role_, "tone": tone, "swatch": swatch, "sections": sections, "capStart": True, "capEnd": True})
        if again:  # the same pipe set down several times in equal steps
            frame, step = self.s.bones[bone]["frame"], again[1]
            self.solids[-1]["repeat"] = {"count": again[0], "translation": [round(sum(step[k] * frame[f_][k] for k in range(3)), 5) for f_ in "uvw"]}
            self.built += [tuple(q[k] + step[k] * (again[0] - 1) + d for k in range(3)) for q in points for d in (-q[3], q[3])]
        for view, depth in ((E_, -min(q[2] for q in points)), (F_, max(q[0] for q in points)), (P_, max(q[1] for q in points))):
            if view in views: self._rank(view, id, depth, [{E_: (q[0] + d, q[1] + d), F_: (q[2] + d, q[1] + d), P_: (q[0] + d, q[2] + d)}[view] for q in points for d in (-q[3], q[3])])
        self.built += [(q[0] + d, q[1] + d, q[2] + d) for q in points for d in (-q[3], q[3])]

    @contextmanager
    def turned(self, x, z, degrees):
        """🧭 Everything modelled and everything drawn in the plan inside this block is turned about the vertical axis through (x, z), counter-clockwise in the plan."""
        before, self.turn = self.turn, (x, z, math.radians(degrees))
        yield
        self.turn = before

    def spot(self, x, z):
        """📌 Where a plan point of the block that is turned now lies in the world."""
        if not self.turn: return x, z
        cx, cz, a = self.turn
        return cx + (x - cx) * math.cos(a) - (z - cz) * math.sin(a), cz + (x - cx) * math.sin(a) + (z - cz) * math.cos(a)

    def back(self, x, z):
        """📍 Where a world point lies in the block that is turned now."""
        if not self.turn: return x, z
        cx, cz, a = self.turn
        return cx + (x - cx) * math.cos(a) + (z - cz) * math.sin(a), cz - (x - cx) * math.sin(a) + (z - cz) * math.cos(a)

    def raw(self, solid, corners, role):
        """🌍 A solid whose numbers are world metres (x east, y up, z north), carried into the frame of its bone and turned with the block."""
        frame = self.s.bones[solid["bone"]]["frame"]
        cx, cz, a = self.turn or (0.0, 0.0, 0.0)
        c, s_ = math.cos(a), math.sin(a)
        spun = lambda q: (cx + (q[0] - cx) * c - (q[2] - cz) * s_, q[1], cz + (q[0] - cx) * s_ + (q[2] - cz) * c)
        base = spun((0.0, 0.0, 0.0))
        axes = [tuple(q - o for q, o in zip(spun(unit), base)) for unit in ((1, 0, 0), (0, 1, 0), (0, 0, 1))]
        rows = [[sum(axis[k] * frame[f_][k] for k in range(3)) for axis in axes] for f_ in "uvw"]
        q, t = orient(rows), self.here(solid["bone"], base)
        solid["transform"] = move(t if any(abs(v) > 1e-6 for v in t) else None, q if abs(q[3]) < 1 - 1e-9 else None)
        if not solid["transform"]: solid.pop("transform")
        self.add(solid)
        if role != "ground": self.built += [spun(q) for q in corners]

    def cube(self, id, bone, ink, X, Y, Z, role="body", r=None, again=None):
        """🧱 A block of the model with softly broken edges (the radius grows with the brush); `again` (count, (dx, dy, dz)) sets the same block down several times in equal steps."""
        material, swatch, tone = self.palette[ink]
        size = [b - a for a, b in (X, Y, Z)]
        r = min({3: 0.05, 2: 0.06, 1: 0.09, 0: 0.14}[self.level] if r is None else r, 0.3 * min(size))
        solid = slab(id, bone, material, swatch, [round(v, 4) for v in size], [0, 0, 0], role=role, tone=tone, round=r)
        middle = [(a + b) / 2 for a, b in (X, Y, Z)]
        self.raw(solid, [(x, y, z) for x in X for y in Y for z in Z], role)
        at = self.spot(middle[0], middle[2])
        if again:
            frame, step = self.s.bones[bone]["frame"], again[1]
            a = self.turn[2] if self.turn else 0.0
            step = (step[0] * math.cos(a) - step[2] * math.sin(a), step[1], step[0] * math.sin(a) + step[2] * math.cos(a))
            solid["repeat"] = {"count": again[0], "translation": [round(sum(step[k] * frame[f_][k] for k in range(3)), 5) for f_ in "uvw"]}
        solid["transform"] = {**solid.get("transform", {}), "translation": [round(v, 5) for v in self.here(bone, (at[0], middle[1], at[1]))]}

    def push(self, id, bone, ink, plane, outline, lo, hi, holes=(), role="body", soft_=0.0, again=None):
        """✂️ A hand-drawn outline pushed through a thickness, with real openings: `side` (x, y) along z, `front` (z, y) along x, `plan` (x, z) along y; `soft_` breaks its corners, `again` (count, step) sets it down several times."""
        material, swatch, tone = self.palette[ink]
        flip = {"side": lambda q: (q[0], q[1]), "front": lambda q: (q[1], q[0]), "plan": lambda q: (q[1], q[0])}[plane]
        area = lambda ring_: sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(ring_, ring_[1:] + ring_[:1]))
        way = lambda ring_: ring_ if area(ring_) > 0 else ring_[::-1]
        profile = way([flip(q) for q in (eased(outline, soft_) if soft_ else outline)])
        solid = cut(id, bone, material, swatch, profile, {"side": "xy", "front": "yz", "plan": "zx"}[plane], lo, hi, role=role, tone=tone, holes=[[[round(c, 5) for c in q] for q in way([flip(q) for q in hole])] for hole in holes] or None)
        world = {"side": lambda q, t: (q[0], q[1], t), "front": lambda q, t: (t, q[1], q[0]), "plan": lambda q, t: (q[0], t, q[1])}[plane]
        self.raw(solid, [world(q, t) for q in outline for t in (lo, hi)], role)
        if again:
            frame, step = self.s.bones[bone]["frame"], again[1]
            solid["repeat"] = {"count": again[0], "translation": [round(sum(step[k] * frame[f_][k] for k in range(3)), 5) for f_ in "uvw"]}

    def ring_wall(self, id, bone, ink, outline, inner, Y, role="body"):
        """🏰 A parapet: the outline of the roof with the roof field left open."""
        self.push(id, bone, ink, "plan", outline, *Y, holes=(inner,), role=role)

    def facade(self, id, bone, ink, face, at, field, frame=(), figures=(), mark="mark", thick=0.05, draw=True, model=True, depth=None, role="texture"):
        """🏺 The one facade of the house: a plate of outer skin with its ornament cut out of it, standing on walls painted in the second pigment, so every figure shows that pigment in its depth; in the view that shows the face (`s` elevation, `e` front) all figures are one loaded brush, one wash without a line. `field` is the outline (along, up); the windows that stand in the plate cut it by themselves, `frame` are open holes without a pane (from, to, sill, head)."""
        view = {"s": E_, "e": F_}.get(face)
        if draw and view and figures:
            _, swatch, tone = self.palette[mark]
            rings = [[(*q[:2], K) for q in ring_] for ring_ in figures]
            self.s._stroke(view, id, bone, rings[0], swatch, tone, 0, role, True, False, True, None, rings[1:] or ())
            self._rank(view, id, (-at if face == "s" else at) + 0.02 if depth is None else depth, [q for ring_ in rings for q in ring_])
        if model: self.plates.append((self.turn, id, bone, ink, face, at, [tuple(q[:2]) for q in field], list(frame), [[tuple(q[:2]) for q in ring_] for ring_ in figures], thick))

    def shell(self, id, bone, ink, outline, Y, thick=None, tops=None, open=(), room=None, deep=1.1, floor=None):
        """🏚️ The walls of one mass round an empty room, along its plan outline (x, z): an edge in which a window stands is a wall of its own with the opening cut through it, the blind edges between are one wall that turns the corners; `tops` lowers or lifts the head of single edges, edges in `open` have no wall (where another mass goes on). Behind every window the room stays empty until its heart, a body in the pigment `room` from room[0] to room[1] that stands `deep` behind the walls (one number or one per edge); `floor` is the level of a floor."""
        outline, thick = [tuple(q) for q in outline], thick or {3: 0.3, 2: 0.3, 1: 0.4, 0: 0.45}[self.level]
        if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1])) < 0: raise ValueError(f"{id}: the outline runs clockwise")
        self.shells.append((self.turn, id, bone, ink, outline, Y, thick, tops or {}, tuple(open)))
        if room: self.push(id + "-room", bone, "room", "plan", inset(outline, deep), *room, role="detail")
        if floor is not None: self.push(id + "-floor", bone, "floor", "plan", inset(outline, thick - 0.02), floor - 0.12, floor, role="texture")

    def _holes(self, face, at, field, near=0.13):
        """🔎 The windows of the model that stand in a wall, as openings (from, to, sill, head) in the frame of the block that is turned now; neighbours of one height are one opening."""
        a0, a1, y0, y1 = min(q[0] for q in field), max(q[0] for q in field), min(q[1] for q in field), max(q[1] for q in field)
        found = []
        for face_, ends, sill, head in self.standing:
            placed = [self.back(*end) for end in ends]
            along, off = [[q[k] for q in placed] for k in ((0, 1) if face in "sn" else (1, 0))]
            if any(abs(v - at) > near for v in off): continue
            o = (min(along), max(along), sill, head)
            if o[0] < a1 - 1e-6 and o[1] > a0 + 1e-6 and o[2] < y1 and o[3] > y0: found.append(o)
        found.sort()
        out = []
        for o in found:
            touching = [i for i, q in enumerate(out) if o[0] <= q[1] + 0.03 and o[1] >= q[0] - 0.03 and o[2] < q[3] and o[3] > q[2]]
            for i in touching: o = (min(o[0], out[i][0]), max(o[1], out[i][1]), min(o[2], out[i][2]), max(o[3], out[i][3]))
            out = [q for i, q in enumerate(out) if i not in touching] + [o]
        for o in out: assert o[0] > a0 + 0.02 and o[1] < a1 - 0.02 and o[2] > y0 + 0.02 and o[3] < y1 - 0.02, f"{self.slug} 1:{self.scale}: the opening {o} leaves the wall {face} at {at} ({a0} to {a1}, {y0} to {y1})"
        return out

    def _plate(self, id, bone, ink, face, at, field, holes, figures, thick):
        """🧱 One wall or one plate of skin with its openings."""
        lo, hi = sorted((at, at - {"s": -1, "n": 1, "e": 1, "w": -1}[face] * thick))
        clear = [f_ for f_ in figures if not any(max(q[0] for q in f_) > o[0] - 0.03 and min(q[0] for q in f_) < o[1] + 0.03 and max(q[1] for q in f_) > o[2] - 0.03 and min(q[1] for q in f_) < o[3] + 0.03 for o in holes)]
        self.push(id, bone, ink, "side" if face in "sn" else "front", field, lo, hi, holes=[box2(o[0], o[2], o[1], o[3]) for o in holes] + clear)

    def raise_walls(self):
        """🏗️ Builds every wall once all windows of this scale are known: a window cuts the plates and walls it stands in, one that is left out leaves its wall closed."""
        before, ids = self.turn, {solid["id"] for solid in self.solids}
        self.standing = [cut_[1:] for cut_ in self.cuts if cut_[0] in ids]
        for turn_, id, bone, ink, face, at, field, frame, figures, thick in self.plates:
            self.turn = turn_
            self._plate(id, bone, ink, face, at, field, frame + self._holes(face, at, field), figures, thick)
        for turn_, id, bone, ink, outline, Y, thick, tops, gone in self.shells:
            self.turn = turn_
            n = len(outline)
            inner = inset(outline, thick)
            edges = []
            for i in range(n):
                a, b = outline[i], outline[(i + 1) % n]
                dx, dz = b[0] - a[0], b[1] - a[1]
                if abs(dz) < 1e-6 or abs(dx) < 1e-6:
                    face = ("s" if dx > 0 else "n") if abs(dz) < 1e-6 else "e" if dz > 0 else "w"
                    frame_, at, span = turn_, a[1] if face in "sn" else a[0], (a[0], b[0]) if face in "sn" else (a[1], b[1])
                else:
                    assert turn_ is None, f"{id}: a slanted edge inside a turned block"
                    face, frame_, at, span = "s", (a[0], a[1], math.atan2(dz, dx)), a[1], (a[0], a[0] + math.hypot(dx, dz))
                self.turn, head = frame_, tops.get(i, Y[1])
                holes = [] if i in gone else self._holes(face, at, box2(min(span), Y[0], max(span), head))
                edges.append({"face": face, "turn": frame_, "at": at, "span": span, "head": head, "holes": holes, "kind": "open" if i in gone else "cut" if holes else "blind"})
            bulge = lambda i: (lambda a, q, b: (q[0] - a[0]) * (b[1] - q[1]) - (q[1] - a[1]) * (b[0] - q[0]))(outline[i - 1], outline[i], outline[(i + 1) % n]) > 0
            unit = lambda i: ((outline[(i + 1) % n][0] - outline[i][0]) / math.dist(outline[i], outline[(i + 1) % n]), (outline[(i + 1) % n][1] - outline[i][1]) / math.dist(outline[i], outline[(i + 1) % n]))
            slanted = lambda i: abs(sum(p * q for p, q in zip(unit(i - 1), unit(i)))) > 0.01
            reach = lambda i: sum((inner[i][k] - outline[i][k]) * unit(i)[k] for k in (0, 1))  # how far a corner that is not square takes from both its walls
            spot_ = lambda i, k, d: (outline[i][0] + unit(k)[0] * d, outline[i][1] + unit(k)[1] * d)
            for i in range(n):
                if self.level and slanted(i) and edges[i]["kind"] == edges[i - 1]["kind"] == "cut": self.push(f"{id}-corner{i + 1}", bone, ink, "plan", [spot_(i, (i - 1) % n, -reach(i)), outline[i], spot_(i, i, reach(i)), inner[i]], *Y)
            for i, e in enumerate(edges):
                if e["kind"] != "cut": continue
                sign = 1 if e["span"][1] > e["span"][0] else -1
                ends = list(e["span"])
                for k, (corner, other) in enumerate(((i, (i - 1) % n), ((i + 1) % n, (i + 1) % n))):
                    kind = edges[other]["kind"]
                    first = kind == "blind" or kind == "cut" and i < other
                    if kind == "open": move_ = 0.0
                    elif slanted(corner): move_ = 0.0 if not self.level and i < other else -reach(corner)
                    elif bulge(corner): move_ = 0.0 if first else -thick
                    else: move_ = thick if first else 0.0
                    ends[k] += move_ * sign * (-1 if k == 0 else 1)
                self.turn = e["turn"]
                self._plate(f"{id}-{e['face']}{i + 1}", bone, ink, e["face"], e["at"], box2(min(ends), Y[0], max(ends), e["head"]), e["holes"], [], thick)
            self.turn = turn_
            if all(e["kind"] == "blind" and e["head"] == Y[1] for e in edges):
                self.push(id, bone, ink, "plan", outline, *Y, holes=(inner,))
                continue
            join = lambda i: edges[i]["kind"] == "blind" and edges[i - 1]["kind"] == "blind" and edges[i]["head"] == edges[i - 1]["head"]
            for i in range(n):
                if edges[i]["kind"] != "blind" or join(i): continue
                run = [i]
                while join((run[-1] + 1) % n) and len(run) < n: run.append((run[-1] + 1) % n)
                outer, inside = [outline[k] for k in run], [inner[k] for k in run]
                last = (run[-1] + 1) % n
                outer.append(outline[last]); inside.append(inner[last])
                for end, corner, edge_, other in ((0, i, i, i - 1), (-1, last, run[-1], last)):
                    a, b = outline[edge_], outline[(edge_ + 1) % n]
                    l_ = math.dist(a, b)
                    u = ((b[0] - a[0]) / l_, (b[1] - a[1]) / l_)
                    if edges[other]["kind"] == "cut" and slanted(corner):  # the wall without a window turns the corner that is not square
                        far = spot_(corner, other % n, reach(corner) if end else -reach(corner))
                        if end: outer.append(far)
                        else: outer.insert(0, far)
                    elif edges[other]["kind"] == "cut" and bulge(corner):  # the wall with the window holds the corner
                        t = (inner[corner][0] - a[0]) * u[0] + (inner[corner][1] - a[1]) * u[1]
                        outer[end] = (a[0] + u[0] * t, a[1] + u[1] * t)
                    elif edges[other]["kind"] != "blind": inside[end] = (outline[corner][0] - u[1] * thick, outline[corner][1] + u[0] * thick)
                self.push(f"{id}-blind{i + 1}", bone, ink, "plan", outer + inside[::-1], Y[0], edges[i]["head"])
        self.turn = before

    def window(self, id, bone, face, a0, a1, y0, y1, at, ink="glass", glint=False, least=0.0, back=0, draw=True, model=True, line=False, solid="glazing", again=None):
        """🪟 A chosen window at its place: enlarged about its centre to `least` where the scale asks for it, one flat pane set back into the opening it cuts through its wall (`back` 1 on the rear track of a sliding pair), one slanted reflection where the pane is large; `again` (count, step) sets the same pane into equal openings of one wall."""
        thick = {3: 0.06, 2: 0.07, 1: 0.1, 0: 0.14}[self.level]
        proud = -{3: 0.1, 2: 0.13, 1: 0.12, 0: 0.15}[self.level] - back * (thick + 0.02)
        a0, a1, y0, y1 = grown([(a0, a1, y0, y1)], least)[0]
        view = {"s": E_, "e": F_}.get(face)
        if draw and view:
            depth = (-at if face == "s" else at) + 0.03
            self.rect(view, id, bone, ink, a0, y0, a1, y1, (0.006, 0.005, 0.006, 0.005), depth, "body" if line else "glazing")
            if glint:
                w, h = a1 - a0, y1 - y0
                self.touch(view, id + "-glint", bone, "glint", [(a0 + 0.56 * w, y0 + 0.02 * h, K), (a1 - 0.03 * w, y0 + 0.02 * h, K), (a1 - 0.03 * w, y0 + 0.93 * h, K), (a0 + 0.86 * w, y0 + 0.62 * h), (a0 + 0.72 * w, y0 + 0.3 * h)], depth + 0.001)
        if not model: return
        out = {"s": -1, "n": 1, "e": 1, "w": -1}[face]
        b0, b1 = sorted((at + out * proud, at + out * (proud - thick)))
        for k in range(again[0] if again else 1):
            step = [c * k for c in again[1]] if again else (0.0, 0.0, 0.0)
            ends = [self.spot(a + step[0], at + step[2]) if face in "sn" else self.spot(at + step[0], a + step[2]) for a in (a0, a1)]
            self.cuts.append((id, face, ends, y0 + step[1], y1 + step[1]))
        if face in "sn": self.cube(id, bone, ink, (a0, a1), (y0, y1), (b0, b1), role=solid, r=0.012, again=again)
        else: self.cube(id, bone, ink, (b0, b1), (y0, y1), (a0, a1), role=solid, r=0.012, again=again)
        if glint:
            w, h = a1 - a0, y1 - y0
            if face in "nw": pts = [(a1 - 0.56 * w, y0), (a0, y0), (a0, y0 + 0.93 * h), (a0 + 0.14 * w, y0 + 0.62 * h), (a0 + 0.28 * w, y0 + 0.3 * h)]
            else: pts = [(a0 + 0.56 * w, y0), (a1, y0), (a1, y0 + 0.93 * h), (a0 + 0.86 * w, y0 + 0.62 * h), (a0 + 0.72 * w, y0 + 0.3 * h)]
            c0, c1 = sorted((at + out * (proud + 0.012), at + out * (proud - 0.02)))
            self.push(id + "-glint", bone, "glint", "side" if face in "sn" else "front", pts, c0, c1, role="texture")

    def lay(self, view, id, bone, ink, a0, b0, a1, b1, depth, role="body", sway=None, cover=False, hatch=None):
        """▭ A freehand rectangle whose sway is the next one of the hand (`SWAYS`); `cover` lays bare paper under it where it hides parts of its own bone."""
        if sway is None: sway, self.nth = SWAYS[self.nth % len(SWAYS)], self.nth + 1
        if cover: self.reserve(view, id + "-paper", bone, quad(a0, b0, a1, b1, self.loaded(sway)), depth - 1e-4)
        self.rect(view, id, bone, ink, a0, b0, a1, b1, sway, depth, role, hatch)

    def form(self, view, id, bone, ink, points, depth, role="body", cover=False, hatch=None, holes=(), curve=True):
        """🖌️ A hand-placed wash of any outline, with the same `cover`."""
        if cover: self.reserve(view, id + "-paper", bone, points, depth - 1e-4)
        if role == "texture": self.touch(view, id, bone, ink, points, depth, hatch)
        else: self.wash(view, id, bone, ink, points, depth, role=role, hatch=hatch, holes=holes, curve=curve)

    def lump(self, id, bone, ink, X, Y, Z, role="texture", **body):
        """🫧 A body only the model has (a second wash standing proud of its first)."""
        self.mass(id, bone, ink, X, Y, Z, role=role, **body)

    def leave(self, cuts):
        """✂️ The generalisation of this scale named by hand: per view (and "model" for the solids) the ids left out, as words with `*`, `?` and `[…]` for numbered rows; every word must name a part, and the names go into the decisions."""
        import fnmatch
        self.left = {}
        for where, words in cuts.items():
            parts = self.solids if where == "model" else self.s.views[where]
            for word in words.split():
                hit = [part for part in parts if fnmatch.fnmatchcase(part["id"], word)]
                assert hit, f"{self.slug} 1:{self.s.scale} {where}: nothing is called {word}"
                for part in hit: parts.remove(part)
                self.left.setdefault("model" if where == "model" else "drawing", []).extend(part["id"] for part in hit)

    def credit(self, notes):
        """🖋️ The provenance of the file says which house was painted and when."""
        import json
        _, file = board.engine.rendition(self.s.path, "aquarell")
        source = open(file, encoding="utf-8").read()
        for key, value in (("notes", notes), ("created", board.CREATED), ("author", board.AUTHOR)): source = board._set(source, ["rendition", "provenance"], key, json.dumps(value, ensure_ascii=False))
        with open(file, "w", encoding="utf-8") as out: out.write(source)

    def tell(self, essence, body, proportions, gone, notes, marks=None):
        """🗣️ The decisions of this scale in both languages: what this drawing and this body are (one pair per scale, 1:50 first), the measures, the marks of the facade, what went (one pair per scale)."""
        i = 3 - self.level
        brush = (("Wall layers are one wash, frames none; a large pane is one flat touch with one slanted reflection, a small window one touch of full pigment at its true place and size; treads and boards are a few graphite strokes.", "Wandschichten sind eine Lavierung, Rahmen entfallen; eine grosse Scheibe ist ein flacher Tupfer mit einer schrägen Spiegelung, ein kleines Fenster ein Tupfer in vollem Pigment an seinem wahren Ort und in seiner wahren Grösse; Stufen und Dielen sind wenige Graphitstriche."),
                 ("As 1:50 with a brush twice as wide: fewer and larger marks, half the graphite strokes, small windows not under 0.6 m.", "Wie 1:50 mit doppelt so breitem Pinsel: weniger und grössere Marken, halb so viele Graphitstriche, kleine Fenster nicht unter 0,6 m."),
                 ("One wash per mass and one shade on the side away from the light; the skin is smooth, small windows are 0.8 m touches.", "Eine Lavierung je Masse und ein Schatten auf der lichtabgewandten Seite; die Haut ist glatt, kleine Fenster sind Tupfer von 0,8 m."),
                 ("The masses are blots with one drop of shade; the few windows that carry the front are touches of at least 1.2 m.", "Die Massen sind Flecken mit einem Schattentropfen; die wenigen Fenster, die die Ansicht tragen, sind Tupfer von mindestens 1,2 m."))[i]
        solid = (("Every mass is walls round an empty room: each window and door is an opening cut through the wall, its pane set back into the reveal, and behind it one looks into the dark of the room; the facade is one plate of skin per wall with the ornament cut out of it, roofs lie inside their parapet.", "Jede Masse besteht aus Wänden um einen leeren Raum: Jedes Fenster und jede Tür ist eine durch die Wand geschnittene Öffnung, die Scheibe sitzt zurückgesetzt in der Laibung, dahinter blickt man in das Dunkel des Raums; die Fassade ist je Wand eine Platte Haut, aus der das Ornament ausgeschnitten ist, Dächer liegen in ihrer Attika."),
                 ("As 1:50 with fewer and larger marks and fewer treads.", "Wie 1:50 mit weniger und grösseren Marken und weniger Stufen."),
                 ("Smooth walls with cut openings, panes set back, roofs; stairs are ramps or few treads.", "Glatte Wände mit geschnittenen Öffnungen, zurückgesetzte Scheiben, Dächer; Treppen sind Rampen oder wenige Stufen."),
                 ("Blocks with their largest openings only.", "Blöcke nur mit ihren grössten Öffnungen."))[i]
        join = lambda *pairs: tuple(" ".join(pair[k] for pair in pairs if pair) for k in (0, 1))
        facade = marks if marks and self.level >= 2 else None
        self.finish({"essence": essence[i], "proportions": proportions, "simplified": join(facade, brush), "omitted": gone[i]}, {"essence": body[i], "proportions": proportions, "simplified": join(facade, solid), "omitted": gone[i]}, notes)

    def finish(self, decisions, volume_decisions, notes):
        """💾 Ranks every view from far to near and writes the scale."""
        import re
        self.raise_walls()
        named = lambda ids: ", ".join(dict.fromkeys(re.sub(r"(-[a-z])?-?\d+$", "", id).replace("-", " ") for id in ids))
        also = lambda entry, ids: {**entry, "omitted": (entry["omitted"][0] + " Left out by hand at this scale: " + named(ids) + ".", entry["omitted"][1] + " In diesem Massstab von Hand weggelassen (Teilnamen des Modells): " + named(ids) + ".")} if ids else entry
        left = getattr(self, "left", {})
        decisions, volume_decisions = also(decisions, left.get("drawing")), also(volume_decisions, left.get("model"))
        for view, shapes in self.s.views.items():
            order = sorted(range(len(shapes)), key=lambda i: (self.depth[view].get(shapes[i]["id"], 0), i))
            ranked = [shapes[i] for i in order]
            for z, shape in enumerate(ranked): shape["z"] = 0 if shape["role"] == "ground" else z + 1
            shapes[:] = ranked
        if self.s.scale != 50:  # the count of a compound against the typical count of one object (scale rules), said in the decisions
            count = max(len([shape for shape in shapes if shape["role"] != "ground"]) for shapes in self.s.views.values())
            sizes = [max(max(n[0::2]) - min(n[0::2]), max(n[1::2]) - min(n[1::2])) for shapes in self.s.views.values() for shape in shapes for n in [[float(x) for x in re.findall(r"-?\d+\.?\d*", shape.get("d", ""))]] if len(n) >= 4]
            least = f"{min(sizes) * 1000 / self.s.scale:.1f}"
            more = lambda entry, en, de: {**entry, "simplified": (entry["simplified"][0] + " " + en, entry["simplified"][1] + " " + de)}
            decisions = more(decisions, f"Count: {count} washes in the fullest view, more than the typical count of one object at this scale, because a house with its plot is a compound of objects (terrain, street, each box of the house, its glazing, its chosen windows, the marks of its facade, pool, deck, court, pipe); each of them follows the wash ladder of this scale on its own, and the smallest wash measures {least} mm on paper.", f"Anzahl: {count} Lavierungen in der vollsten Ansicht, mehr als die typische Anzahl eines Objekts in diesem Massstab, weil ein Haus mit Grundstück eine Gruppe von Objekten ist (Gelände, Strasse, jeder Kasten des Hauses, seine Verglasung, seine gewählten Fenster, die Marken seiner Fassade, Pool, Deck, Spielfeld, Rohr); jedes folgt für sich der Lavierungsleiter dieses Massstabs, und die kleinste Lavierung misst {least.replace('.', ',')} mm auf dem Papier.")
            volume_decisions = more(volume_decisions, f"Count: {len(self.solids)} solids, more than the typical count of one object at this scale, for the same reason: every box, pane, facade plate, terrain wedge and pipe of the compound is one solid on its bone, as the drawing of this scale shows it.", f"Anzahl: {len(self.solids)} Körper, mehr als die typische Anzahl eines Objekts in diesem Massstab, aus demselben Grund: Jeder Kasten, jede Scheibe, jede Fassadenplatte, jeder Geländekeil und jedes Rohr der Gruppe ist ein Körper an seinem Knochen, wie ihn die Zeichnung dieses Massstabs zeigt.")
        words = lambda entry: {key: text(*entry[key]) for key in ("essence", "proportions", "simplified", "omitted")}
        self.write(words(decisions), words(volume_decisions), text(*notes))
        self.credit(text(*notes))
        os.makedirs(os.path.join(board.GENERATED, "terrain"), exist_ok=True)
        with open(os.path.join(board.GENERATED, "terrain", self.slug + ".txt"), "w", encoding="utf-8") as file: file.write(",".join(self.terrain))
        print("  house proper, 3D box against 2D box: " + ", ".join(f"{view} {100 * d:.1f} %" for view, d in self.agreement().items()))
