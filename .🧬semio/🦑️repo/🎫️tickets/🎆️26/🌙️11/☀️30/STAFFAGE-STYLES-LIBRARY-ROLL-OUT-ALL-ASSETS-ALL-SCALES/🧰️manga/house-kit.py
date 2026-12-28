"""🏠️ Pen and chisel of the manga houses (lane fable-houses-manga) for the sheets of `author.py`.

A house sheet loads it with `exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())`, writes one `build(h)` that types
every wall, slab, pane, shadow plane, glint and pen stroke by hand in grounded rest-pose metres (x ahead, y up, z left) and ends with
`draw, model = sheet(build)`. One typed part stands in the body (box, extrude or loft) and in the three drawings (its true orthographic outline, painted
far to near by its own nearest point), so drawing and body are one figure. The kit only changes frames, orders the paint and serialises.
"""
import json
import math
import os
import sys

K_, W_, L_, D_ = "black", "white", "tone-light", "tone-dark"
_INK = {"black": 0.04, "tone-dark": 0.5, "tone-light": 0.8, "white": 1.0}
_PROUD = {"50": 0.005, "100": 0.008, "200": 0.015, "500": 0.03}
_FACE = {"S": ("side", -1, "elevation"), "N": ("side", 1, None), "E": ("front", 1, "front"), "W": ("front", -1, None), "T": ("top", 1, "plan"), "U": ("top", -1, None)}


from contextlib import contextmanager

import numpy as np

def _num(value):
    out = f"{value:.4f}".rstrip("0").rstrip(".")
    return "0" if out in ("-0", "") else out


class House:
    """🖋️ One house at one scale: `a` is the drawing sheet (or None), `m` the body (or None)."""

    def __init__(self, a, m, scale, slug=None):
        self.a, self.m, self.s, self.material, self.count, self.slug = a, m, scale, None, 0, slug
        self.frames = json.load(open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(sys.argv[0]))), "🗑️generated/manga/eval", slug + ".json")))["frames"] if slug else {}
        self.lift = (a or m).lift
        self.shapes = {"elevation": [], "front": [], "plan": []}
        self.proud, self.turn = _PROUD[scale], None

    def on(self, *scales):
        return self.s in scales

    def mat(self, material):
        self.material = material

    def flat(self, view, id, bone, ink, near, rings, role="texture", region=None, hatch=None):
        """✒️ One outline of a drawing: rings of view metres (elevation x, y; front z, y; plan x, z), ranked by `near` (larger is nearer the eye)."""
        if self.a is None:
            return
        to = self.a.local(bone, view)
        self.count += 1
        shape = {"id": id, "bone": bone, "role": role, "z": 0, "filled": True, "tone": _INK[ink], "swatch": ink}
        if region:
            shape["region"] = region
        if hatch:
            shape["hatch"] = hatch
        typed = [[[round(v, 4) for v in to(p[0], p[1])] for p in ring] for ring in rings]
        if len(typed) == 1:
            shape = {"kind": "poly", **shape, "points": typed[0], "closed": True}
        else:
            shape = {"kind": "path", **shape, "d": " ".join("M " + " L ".join(f"{_num(x)} {_num(y)}" for x, y in ring) + " Z" for ring in typed)}
        us, vs = [p[0] for ring in rings for p in ring], [p[1] for ring in rings for p in ring]
        plain = role != "glazing" and len(rings) == 1 and len(rings[0]) == 4 and len(set(us)) == 2 and len(set(vs)) == 2
        self.shapes[view].append((near, self.count, shape, (min(us), max(us), min(vs), max(vs)), plain, rings))

    def cut(self, views, *ids):
        """✂️ Takes named outlines (a trailing `*` takes a whole row) off the drawings whose initial is in `views`: the hand's generalisation of a smaller scale (a part hidden behind nearer ones, or one that a `merge` redraws)."""
        if self.a is None:
            return
        for view in [name for name in self.shapes if name[0] in views]:
            gone = lambda name: any(name == id or (id.endswith("*") and name.startswith(id[:-1])) for id in ids)
            missing = [id for id in ids if not any(entry[2]["id"] == id or (id.endswith("*") and entry[2]["id"].startswith(id[:-1])) for entry in self.shapes[view])]
            if missing:
                raise SystemExit(f"cut: no {missing} in {view} at 1:{self.s}")
            self.shapes[view] = [entry for entry in self.shapes[view] if not gone(entry[2]["id"])]

    def trim(self, views, *ids):
        """🪒️ Takes slivers off the drawings (plates and frames seen edge-on), where they are there at this scale."""
        if self.a is None:
            return
        for view in [name for name in self.shapes if name[0] in views]:
            self.shapes[view] = [entry for entry in self.shapes[view] if not any(entry[2]["id"] == id or (id.endswith("*") and entry[2]["id"].startswith(id[:-1])) for id in ids)]

    def merge(self, view, id, bone, ink, ids, rings, role="body", region=None, near=None):
        """🫱🏻‍🫲🏽️ Redraws several outlines of one drawing as one hand-typed outline, ranked like the nearest of them unless `near` says otherwise."""
        if self.a is None:
            return
        rank = max(entry[0] for entry in self.shapes[view] if entry[2]["id"] in ids) if near is None else near
        self.cut(view[0], *ids)
        self.flat(view, id, bone, ink, rank, rings, role, region)

    @contextmanager
    def turned(self, x, z, deg):
        """🔃️ Everything typed inside stands in a frame turned about the vertical through (x, z): x runs along the turned front, z into the house. Only the body turns; the drawings of a turned part are typed as the eye sees them."""
        self.turn = (x, z, deg)
        try:
            yield
        finally:
            self.turn = None

    def _placed(self, centre=(0, 0, 0)):
        if self.turn is None:
            return {"centre": centre}
        x, z, deg = self.turn
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        return {"centre": (x + c * centre[0] - s * centre[2], centre[1], z + s * centre[0] + c * centre[2]), "rot": (("y", -deg),)}

    def _solid(self, role, role3, flags):
        role = role3 or role
        return {"role": role, "material": self.material, "flags": tuple(flags) + (("texture",) if role == "texture" else ())}

    def box(self, id, bone, ink, x, y, z, role="body", role3=None, views="efp", d3=True, region=None, flags=(), bias=0.0):
        """📦️ A box between two x, two y and two z."""
        if self.m and d3:
            self.m.box(id, bone, ink, size=(x[1] - x[0], y[1] - y[0], z[1] - z[0]), **self._placed(((x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (z[0] + z[1]) / 2)), **self._solid(role, role3, flags))
        views = "" if self.turn else views
        rect = lambda u, v: [[(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]]
        if "e" in views:
            self.flat("elevation", id, bone, ink, -z[0] + bias, rect(x, y), role, region)
        if "f" in views:
            self.flat("front", id, bone, ink, x[1] + bias, rect(z, y), role, region)
        if "p" in views:
            self.flat("plan", id, bone, ink, y[1] + bias, rect(x, z), role, region)

    def prism(self, id, bone, ink, plane, profile, t, holes=(), role="body", role3=None, views="efp", d3=True, region=None, flags=(), bias=0.0):
        """🔪️ A hand-typed outline pushed through from `t[0]` to `t[1]`: plane `side` typed (x, y) along z, `front` typed (z, y) along x, `top` typed (x, z) along y; `holes` are openings."""
        swap = plane != "side"
        ring = lambda points: [(p[1], p[0]) if swap else (p[0], p[1]) for p in points]
        if self.m and d3:
            self.m.ext(id, bone, ink, plane, ring(profile), t[0], t[1], holes=[ring(hole) for hole in holes] or None, **self._placed(), **self._solid(role, role3, flags))
        views = "" if self.turn else views
        us, vs = [p[0] for p in profile], [p[1] for p in profile]
        u, v = (min(us), max(us)), (min(vs), max(vs))
        rect = lambda a, b: [[(a[0], b[0]), (a[1], b[0]), (a[1], b[1]), (a[0], b[1])]]
        rings = [list(profile)] + [list(hole) for hole in holes]
        if plane == "side":
            shapes = {"e": ("elevation", -t[0], rings), "f": ("front", u[1], rect(t, v)), "p": ("plan", v[1], rect(u, t))}
        elif plane == "front":
            shapes = {"e": ("elevation", -u[0], rect(t, v)), "f": ("front", t[1], rings), "p": ("plan", v[1], rect(t, u))}
        else:
            shapes = {"e": ("elevation", -v[0], rect(u, t)), "f": ("front", u[1], rect(v, t)), "p": ("plan", t[1], rings)}
        for key, (view, near, outline) in shapes.items():
            if key in views:
                self.flat(view, id, bone, ink, near + bias, outline, role, region)

    def face(self, id, bone, ink, face, at, points, holes=(), role="texture", role3=None, t=None, d2=True, d3=True, bias=0.0):
        """🌗️ A plane of ink lying on a face (shadow plane, glint, pen stroke): `face` S (-z), N (+z) typed (x, y); E (+x), W (-x) typed (z, y); T (up), U (down) typed (x, z); `at` is the level of the face. A thin plate in the body, an outline in the view that looks at the face."""
        plane, sign, view = _FACE[face]
        t = self.proud if t is None else t
        points = [p for i, p in enumerate(points) if math.hypot(p[0] - points[i - 1][0], p[1] - points[i - 1][1]) > 2e-4]
        span = (at, at + t) if sign > 0 else (at - t, at)
        self.prism(id, bone, ink, plane, points, span, holes, role, role3, views={"elevation": "e", "front": "f", "plan": "p"}.get(view, "") if d2 else "", d3=d3, bias=bias)

    def pane(self, id, bone, face, u, v, t, gap=0.0, frame=None, ink=K_, rim=None):
        """🪟️ A pane of spot-black glass in an opening: `face` S/N typed u = x, E/W typed u = z, `v` its two heights, `t` its two depths; with `gap` a white frame fills the opening and the glass sits `gap` inside it, 10 mm proud of the frame on both sides. `rim` is the level of the wall face: then the frame lines the whole reveal in white from there to the glass, so that the cut still reads in a black wall."""
        along = face in "SN"
        if gap:
            glass = self.material
            self.material = frame or glass
            self.box(id + "-frame", bone, W_, u if along else t, v, t if along else u, role="detail", d3=rim is None)
            if rim is not None:
                self.prism(id + "-frame", bone, W_, "side" if along else "front", hole(u, v), (min(rim, t[0]), max(rim, t[1])), [hole((u[0] + gap, u[1] - gap), (v[0] + gap, v[1] - gap))], role="detail", views="")
            self.material = glass
            u, v, t = (u[0] + gap, u[1] - gap), (v[0] + gap, v[1] - gap), (t[0] - 0.01, t[1] + 0.01)
        self.box(id, bone, ink, u if along else t, v, t if along else u, role="glazing")

    def glint(self, id, bone, face, at, u, v, w, slant):
        """✨️ The white diagonal glint on black glass: starts at `u` on the lower edge `v[0]`, `w` wide, leaning `slant` to the upper edge `v[1]`."""
        self.face(id, bone, W_, face, at, [(u, v[0]), (u + w, v[0]), (u + w + slant, v[1]), (u + slant, v[1])])

    def pipe(self, id, bone, ink, points, r, role="body", views="efp"):
        """🧵️ A round tube through hand-typed centres (x, y, z): one loft in the body, one band of its true width in every drawing."""
        if self.m:
            self.m.put(id, bone, ink, "loft", {"sections": [{"at": list(p), "rx": r, "ry": r} for p in points], "capStart": True, "capEnd": True}, **self._solid(role, None, ()))
        for view, pick, near in (("elevation", lambda p: (p[0], p[1]), -min(p[2] for p in points) + r), ("front", lambda p: (p[2], p[1]), max(p[0] for p in points) + r), ("plan", lambda p: (p[0], p[2]), max(p[1] for p in points) + r)):
            if view[0] not in views:
                continue
            line = []
            for p in points:
                q = pick(p)
                if not line or math.hypot(q[0] - line[-1][0], q[1] - line[-1][1]) > 1e-6:
                    line.append(q)
            if len(line) == 1:
                c = line[0]
                ring = [(c[0] - r, c[1] - r), (c[0] + r, c[1] - r), (c[0] + r, c[1] + r), (c[0] - r, c[1] + r)]
            else:
                left, right = [], []
                for i, q in enumerate(line):
                    before, after = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
                    n1 = self._normal(before, q) if i > 0 else self._normal(q, after)
                    n2 = self._normal(q, after) if i < len(line) - 1 else n1
                    nx, ny = n1[0] + n2[0], n1[1] + n2[1]
                    k = r / max(0.5, (nx * n1[0] + ny * n1[1])) if (nx or ny) else 0
                    left.append((q[0] + nx * k, q[1] + ny * k))
                    right.append((q[0] - nx * k, q[1] - ny * k))
                ring = left + right[::-1]
            self.flat(view, id, bone, ink, near, [ring], role)

    def _band(self, line, r):
        """🎀️ The outline of a band of half width `r` along a flat line, mitred at every point."""
        left, right = [], []
        for i, q in enumerate(line):
            before, after = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
            n1 = self._normal(before, q) if i > 0 else self._normal(q, after)
            n2 = self._normal(q, after) if i < len(line) - 1 else n1
            nx, ny = n1[0] + n2[0], n1[1] + n2[1]
            k = r / max(0.5, (nx * n1[0] + ny * n1[1]))
            left.append((q[0] + nx * k, q[1] + ny * k))
            right.append((q[0] - nx * k, q[1] - ny * k))
        return left + right[::-1]

    def tube(self, id, bone, ink, points, r, runs, role="body"):
        """🧵️ One sweeping tube through centres (x, y, z), every section square to the line: one loft in the body; `runs` types per drawing which stretches (first, last point[, nearness]) the eye sees, each one band of true width fused into one line."""
        if self.m:
            sections, turn, last = [], None, None
            for i, p in enumerate(points):
                a, b = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
                n = math.dist(a, b)
                t = tuple((b[k] - a[k]) / n for k in range(3))
                c, w = last or (0, 0, 1), 0
                axis = (c[1] * t[2] - c[2] * t[1], c[2] * t[0] - c[0] * t[2], c[0] * t[1] - c[1] * t[0])
                w = 1 + sum(c[k] * t[k] for k in range(3))
                q = (*axis, w) if w > 1e-9 else (1, 0, 0, 0)
                n = math.sqrt(sum(v * v for v in q))
                q = tuple(v / n for v in q)
                if turn:
                    (x1, y1, z1, w1), (x2, y2, z2, w2) = q, turn
                    q = (w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2, w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2, w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2, w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2)
                turn, last = q, t
                sections.append({"at": list(p), "rx": r, "ry": r, "rotation": [round(v, 6) for v in q]})
            self.m.put(id, bone, ink, "loft", {"sections": sections, "capStart": True, "capEnd": True}, **self._solid(role, None, ()))
        pick = {"elevation": (lambda p: (p[0], p[1]), lambda p: -p[2]), "front": (lambda p: (p[2], p[1]), lambda p: p[0]), "plan": (lambda p: (p[0], p[2]), lambda p: p[1])}
        for view, stretches in runs.items():
            for n, run in enumerate(stretches):
                part = points[run[0]:run[1] + 1 if run[1] != -1 else None]
                flat, depth = pick[view]
                line = []
                for p in part:
                    q = flat(p)
                    if not line or math.hypot(q[0] - line[-1][0], q[1] - line[-1][1]) > 1e-3:
                        line.append(q)
                self.flat(view, id if n == 0 else f"{id}-{n + 1}", bone, ink, run[2] if len(run) > 2 else max(depth(p) for p in part) + r, [self._band(line, r)], role, id if len(stretches) > 1 else None)

    def clad(self, id, bone, face, outline, level, holes, figures, lit, floor, shade=None, thick=0.4, relief=0.03, region=None, views="", inlay=None, role="texture", floor3=None):
        """🪨️ One facade wall as a closed solid with its real openings: the body `thick` deep in the ink of the `floor` of the ornament, and in front of it the skin `relief` thick with the same openings and the few bold `figures` pressed through it. `lit` inks the drawing, `shade` the body on a face turned from the light. Without figures the wall is one slab. `views` adds the drawings in which its narrow side shows. `inlay` names another material whose figures are cast into the skin (a plate behind it, 30 mm deep); `role` "detail" gives the figures a contour; `floor3` inks the ornament of the body alone, on a black face for instance."""
        plane, sign, view = _FACE[face]
        view = "" if self.turn else {"elevation": "e", "front": "f"}.get(view, "")
        shade = shade or lit
        span = lambda a, b: (level - sign * a, level - sign * b) if sign < 0 else (level - b, level - a)
        if not figures:
            if shade == lit:
                self.prism(id, bone, lit, plane, outline, span(0, thick), holes, views=view + views, region=region)
            else:
                self.prism(id, bone, shade, plane, outline, span(0, thick), holes, views="", region=region)
                if view + views:
                    self.prism(id, bone, lit, plane, outline, span(0, thick), holes, views=view + views, d3=False, region=region)
            return
        if inlay:
            skin = self.material
            self.prism(id, bone, shade, plane, outline, span(relief + 0.03, thick), holes, views=views, region=region)
            self.mat(inlay)
            self.prism(id + "-inlay", bone, floor, plane, outline, span(relief, relief + 0.03), holes, views="")
            self.mat(skin)
        else:
            self.prism(id, bone, floor3 or floor, plane, outline, span(relief, thick), holes, views=views, region=region)
        if view:
            self.flat({"e": "elevation", "f": "front"}[view], id + "-figures", bone, floor, sign * level - relief if role == "texture" else sign * level + 0.001, figures, role)
            self.prism(id + "-skin", bone, lit, plane, outline, span(0, relief), list(holes) + list(figures), views=view, d3=False, region=region and region + "-skin")
        self.prism(id + "-skin", bone, shade, plane, outline, span(0, relief), list(holes) + list(figures), views="")

    def world(self, bone, p):
        """🌍️ A point of the rest frame of a bone (along it, its normal, lateral) in grounded rest-pose metres."""
        f = self.frames[bone]
        return tuple(f["o"][i] + (self.lift[i] if i < 2 else 0) + f["u"][i] * p[0] + f["v"][i] * p[1] + f["w"][i] * p[2] for i in range(3))

    def member(self, id, bone, ink, start, end, section, role="detail"):
        """🪢️ A straight member typed in the rest frame of its (moving) bone, as the realistic drawing binds ropes and seats: `section` is a diameter (round) or (w, h) of a bar; the drawing is a `member` shape in all three views, so every pose swings it, the body a capsule or a box."""
        a, b = self.world(bone, start), self.world(bone, end)
        round_ = not isinstance(section, tuple)
        if self.m:
            if round_:
                self.m.cap(id, bone, ink, a, b, section / 2, section / 2, **self._solid(role, None, ("slender",)))
            else:
                corners = [self.world(bone, (p[0] + du, p[1], p[2] + dw)) for p in (start, end) for du in (-section[0] / 2, section[0] / 2) for dw in (-section[1] / 2, section[1] / 2)]
                lo, hi = [min(c[i] for c in corners) for i in range(3)], [max(c[i] for c in corners) for i in range(3)]
                self.m.box(id, bone, ink, [(lo[i] + hi[i]) / 2 for i in range(3)], [hi[i] - lo[i] for i in range(3)], **self._solid(role, None, ()))
        if self.a is None:
            return
        for view, near in (("elevation", -min(a[2], b[2])), ("front", max(a[0], b[0])), ("plan", max(a[1], b[1]))):
            self.count += 1
            shape = {"kind": "member", "id": id, "bone": bone, "role": role, "z": 0, "filled": True, "tone": _INK[ink], "swatch": ink, "from": dict(zip("xyz", start)), "to": dict(zip("xyz", end)), "section": {"kind": "circle", "d": section} if round_ else {"kind": "rect", "w": section[0], "h": section[1]}}
            self.shapes[view].append((near + 0.05, self.count, shape, (0, 0, 0, 0), False, None))

    def body(self, id, bone, ink, of, near, role="glazing"):
        """🧊️ The outline of solids of this model in all three drawings (as the realistic drawing shows parts on turned bones): `of` names the solids, `near` ranks it in (elevation, front, plan)."""
        if self.a is None:
            return
        for view, rank in zip(("elevation", "front", "plan"), near):
            self.count += 1
            self.shapes[view].append((rank, self.count, {"kind": "body", "id": id, "bone": bone, "role": role, "z": 0, "filled": True, "tone": _INK[ink], "swatch": ink, "of": list(of)}, (0, 0, 0, 0), False, None))

    @staticmethod
    def _normal(a, b):
        d = math.hypot(b[0] - a[0], b[1] - a[1]) or 1
        return (-(b[1] - a[1]) / d, (b[0] - a[0]) / d)

    def spike(self, id, bone, ink, base, tip, r, role="texture", role3="ground"):
        """🌱️ A spike (grass tuft, pen tick): a capsule with one radius 0 in the body (ground by default, so the lawn does not widen the envelope), a triangle in every drawing."""
        if self.m:
            self.m.cap(id, bone, ink, base, tip, r, 0.0, **self._solid(role, role3, ()))
        self.flat("elevation", id, bone, ink, -base[2] + r, [[(base[0] - r, base[1]), (base[0] + r, base[1]), (tip[0], tip[1])]], role)
        self.flat("front", id, bone, ink, base[0] + r, [[(base[2] - r, base[1]), (base[2] + r, base[1]), (tip[2], tip[1])]], role)
        self.flat("plan", id, bone, ink, tip[1], [[(base[0] - r, base[2] - r), (base[0] + r, base[2] + r), (tip[0] + (tip[0] - base[0]) * 2, tip[2] + (tip[2] - base[2]) * 2)]], role)

    @staticmethod
    def _inside(rings, u, v):
        """🎯️ Which of the points lie in an even-odd outline."""
        hit = np.zeros(len(u), dtype=bool)
        for ring in rings:
            for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
                if b != d:
                    hit ^= ((b > v) != (d > v)) & (u < a + (v - b) * (c - a) / (d - b))
        return hit

    @staticmethod
    def _still(bone):
        """🧱️ A bone that only deflects: what is drawn on it may hide what lies behind for good; a slider, lid, swing or water may not."""
        return bone in ("site", "house") or "cantilever" in bone or "overhang" in bone

    @staticmethod
    def _beside(rings, box, step):
        """🪡️ Points 4 mm to both sides of every edge of an outline, one each `step` and one 6 mm from either end (never on a corner, where two outlines that share an edge would disagree), as far as they fall in `box`."""
        u, v = [], []
        for ring in rings:
            for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
                span = math.hypot(c - a, d - b)
                if span < 1e-9 or max(a, c) < box[0] or min(a, c) > box[1] or max(b, d) < box[2] or min(b, d) > box[3]:
                    continue
                t = np.concatenate([[0.006 / span], np.linspace(0, 1, int(span / step) + 2)[1:-1], [1 - 0.006 / span]]) if span > 0.02 else np.array([0.5])
                for side in (-0.004, 0.004):
                    u.append(a + t * (c - a) - side * (d - b) / span)
                    v.append(b + t * (d - b) + side * (c - a) / span)
        return (np.concatenate(u), np.concatenate(v)) if u else (np.zeros(0), np.zeros(0))

    def _hidden(self, rings, u, v, covers):
        """🫥️ Whether every point that lies in the outline also lies in one of the covering outlines."""
        own = self._inside(rings, u, v)
        u, v = u[own], v[own]
        bare = np.ones(len(u), dtype=bool)
        for reach, outline in covers:
            if not bare.any():
                break
            near = bare & (u >= reach[0]) & (u <= reach[1]) & (v >= reach[2]) & (v <= reach[3])
            near[near] = self._inside(outline, u[near], v[near])
            bare &= ~near
        return len(u) > 0 and not bare.any()

    def flush(self):
        """🙈️ Paints far to near; an outline wholly behind nearer penned outlines on still bones (or on its own bone) is not drawn, as in the realistic drawings; moving parts neither hide nor vanish. Hidden means: no point beside any edge of the outline or of its covers shows."""
        if self.a is None:
            return
        hidden = {}
        for view, shapes in self.shapes.items():
            seen, ordered, rank = set(), sorted(shapes, key=lambda entry: entry[:2]), 0
            for index, (_, _, shape, box, _, rings) in enumerate(ordered):
                if shape["id"] in seen:
                    raise SystemExit(f"duplicate shape id {shape['id']} in {view}")
                seen.add(shape["id"])
                if rings is not None and self._still(shape["bone"]):
                    covers = [(reach, outline) for _, _, cover, reach, _, outline in ordered[index + 1:] if outline is not None and cover["role"] != "texture" and reach[0] <= box[1] and reach[1] >= box[0] and reach[2] <= box[3] and reach[3] >= box[2] and (self._still(cover["bone"]) or cover["bone"] == shape["bone"]) and (cover["role"] != "glazing" or cover["swatch"] == K_)]
                    grid = np.meshgrid(np.linspace(box[0], box[1], 26)[1:-1], np.linspace(box[2], box[3], 26)[1:-1])
                    if covers and self._hidden(rings, grid[0].ravel(), grid[1].ravel(), covers):
                        step = max(0.03, math.hypot(box[1] - box[0], box[3] - box[2]) / 250)
                        edges = [self._beside(outline, box, step) for outline in [rings] + [outline for _, outline in covers]]
                        if self._hidden(rings, np.concatenate([e[0] for e in edges]), np.concatenate([e[1] for e in edges]), covers):
                            hidden.setdefault(view, []).append(shape["id"])
                            continue
                rank += 1
                shape["z"] = rank
                self.a.views[view].append(shape)
        if self.slug:
            file = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(sys.argv[0]))), "🗑️generated/manga/house-hidden", self.slug + ".json")
            os.makedirs(os.path.dirname(file), exist_ok=True)
            record = json.load(open(file)) if os.path.exists(file) else {}
            record[str(self.s)] = hidden
            json.dump(record, open(file, "w"), ensure_ascii=False)


def hole(u, v):
    """⬜️ A rectangle between two u and two v."""
    return [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]


def shade(u, v, openings):
    """🌘️ The outline of a cast shadow that hangs from `v[1]` down to `v[0]` along a wall and leaves out every opening that reaches below it."""
    out = [(u[0], v[1]), (u[0], v[0])]
    for ring in sorted(openings):
        a, b, top = min(p[0] for p in ring), max(p[0] for p in ring), max(p[1] for p in ring)
        if v[0] < top:
            out += [(a, v[0]), (a, top), (b, top), (b, v[0])]
    return out + [(u[1], v[0]), (u[1], v[1])]


def route(corners, radius, n):
    """↪️ The centres of one line through hand-typed corners, every bend the same arc of `radius` in `n` steps."""
    out = [tuple(corners[0])]
    for a, b, c in zip(corners, corners[1:], corners[2:]):
        la, lc = math.dist(a, b), math.dist(b, c)
        u, v = tuple((a[k] - b[k]) / la for k in range(3)), tuple((c[k] - b[k]) / lc for k in range(3))
        half = math.acos(max(-1, min(1, sum(u[k] * v[k] for k in range(3))))) / 2
        cut, reach = radius / math.tan(half), radius / math.sin(half)
        m = tuple(u[k] + v[k] for k in range(3))
        size = math.sqrt(sum(k * k for k in m))
        o = tuple(b[k] + m[k] / size * reach for k in range(3))
        start = tuple(b[k] + u[k] * cut - o[k] for k in range(3))
        end = tuple(b[k] + v[k] * cut - o[k] for k in range(3))
        sweep = math.pi - 2 * half
        for i in range(n + 1):
            f, g = math.sin((1 - i / n) * sweep) / math.sin(sweep), math.sin(i / n * sweep) / math.sin(sweep)
            out.append(tuple(round(o[k] + start[k] * f + end[k] * g, 5) for k in range(3)))
    return out + [tuple(corners[-1])]


def field(shape, across, rows, outline, openings, margin):
    """💠️ The figures of an ornament that stand whole on a wall: `shape(u, v)` types one figure, `across` lists the axes of a row, `rows` its (height, shift of the axes); a figure that comes nearer than `margin` to an opening or to the edge of the outline is left out."""
    def far(ring):
        us, vs = [p[0] for p in ring], [p[1] for p in ring]
        box = (min(us) - margin, max(us) + margin, min(vs) - margin, max(vs) + margin)
        for hole in openings:
            hu, hv = [p[0] for p in hole], [p[1] for p in hole]
            if box[0] < max(hu) and box[1] > min(hu) and box[2] < max(hv) and box[3] > min(hv):
                return False
        corners = [np.array([box[0], box[1], box[0], box[1]]), np.array([box[2], box[2], box[3], box[3]])]
        return bool(House._inside([list(outline)], *corners).all())
    return [ring for v, shift in rows for u in across for ring in [shape(u + shift, v)] if far(ring)]


def grooves(cuts, low, high, openings, margin, lying=False):
    """〽️ Straight joints between irregular ribs: `cuts` types (axis, width) of every joint, `low` and `high` its ends (a number or a rule of the axis); a joint stops `margin` before an opening and goes on behind it. `lying` turns ribs and joints by a right angle."""
    out = []
    for c, w in cuts:
        a, b = (low(c) if callable(low) else low), (high(c) if callable(high) else high)
        gaps = []
        for ring in openings:
            us, vs = [p[1 if lying else 0] for p in ring], [p[0 if lying else 1] for p in ring]
            if min(us) - margin < c + w / 2 and max(us) + margin > c - w / 2:
                gaps.append((min(vs) - margin, max(vs) + margin))
        for g, k in sorted(gaps) + [(b, b)]:
            if min(g, b) - a > 3 * w:
                out.append(hole((a, min(g, b)), (c - w / 2, c + w / 2)) if lying else hole((c - w / 2, c + w / 2), (a, min(g, b))))
            a = max(a, k)
    return out


def sheet(build, slug=None):
    """📄️ The `draw` and `model` of a sheet from its one hand-typed `build(h)`; `slug` loads the rest frames for parts typed on moving bones."""
    def draw(a, scale):
        h = House(a, None, scale, slug)
        build(h)
        h.flush()

    def model(m, scale):
        build(House(None, m, scale, slug))

    return draw, model


def decisions(table):
    """🗒️ `{scale: (essence, proportions, simplified, omitted)}` with every entry an (en, de) pair."""
    return {scale: {key: text(*pair) for key, pair in zip(("essence", "proportions", "simplified", "omitted"), rows)} for scale, rows in table.items()}
