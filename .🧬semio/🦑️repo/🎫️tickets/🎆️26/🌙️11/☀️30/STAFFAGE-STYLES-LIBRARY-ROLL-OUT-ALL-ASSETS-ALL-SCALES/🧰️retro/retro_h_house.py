"""🏡 Retro house kit: the drawing kit of `retro_c_kit` for buildings, whose parts are stated in world rest metres (x ahead, y up, z left).

Every number of a house is typed by hand in its own script (`<slug>.py`); this module only expresses a hand-set plate, wall, profile,
post or pipe in the rest frame of the bone that carries it (2D shape of the three views and 3D solid at once) and ranks the shapes of
each view by what really hides what (nearer over farther along the view direction), so no paint order is typed by hand.
Needs the study sheet: `<bun> retro-c-study.ts 🏠️houses/<slug> ../🗑️generated/retro/houses/study-<slug>.json`.

@see ../🎚️retro-scale-rules.md
@see ../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/🎭️styles-brief.md
"""
import retro_c_kit as kit
from retro_c_kit import VIEWS, Fig, apply, arc, bez, blob, decisions, pts, r4, r5, sub, texts  # noqa: F401

kit.STUDY = kit.TICKET / "🗑️generated" / "retro" / "houses"
kit.CREATED = "2026-12-12"
EPS = 0.004
SCREEN = {"elevation": (0, 1, 2, -1), "front": (2, 1, 0, 1), "plan": (0, 2, 1, 1)}


def rect(a0, a1, b0, b1):
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def soft(x0, x1, z0, z1, r, n=5):
    """📺 A rectangle with quarter-round corners of radius r (the television-screen cut of a plot, a pad or a pool)."""
    out = []
    for cx, cz, a in ((x1 - r, z1 - r, 0), (x0 + r, z1 - r, 90), (x0 + r, z0 + r, 180), (x1 - r, z0 + r, 270)):
        out += arc(cx, cz, r, r, a, a + 90, n=n)
    return out


def rhombus(w, h):
    """♦️ A standing rhombus round its centre."""
    return [(w / 2, 0), (0, h / 2), (-w / 2, 0), (0, -h / 2)]


def hexagon(w, h, shoulder):
    """⬡ A tall hexagon round its centre, pointed above and below, with upright flanks up to the shoulder height."""
    return [(w / 2, -shoulder / 2), (w / 2, shoulder / 2), (0, h / 2), (-w / 2, shoulder / 2), (-w / 2, -shoulder / 2), (0, -h / 2)]


def roundel(r, n=16):
    """⚪ A disc round its centre."""
    return arc(0, 0, r, r, n=n)


def clear(figure, centre, keep_out, gap=0.08):
    """🚧 True when a convex figure at a centre stays clear of every box (a0, a1, y0, y1) by the gap (separating axes)."""
    shape = [(centre[0] + a, centre[1] + y) for a, y in figure]
    edges = [(1, 0), (0, 1)] + [(q[1] - p[1], p[0] - q[0]) for p, q in zip(shape, shape[1:] + shape[:1])]
    for a0, a1, y0, y1 in keep_out:
        box = rect(a0 - gap, a1 + gap, y0 - gap, y1 + gap)
        apart = False
        for nx, ny in edges:
            one, two = [nx * a + ny * y for a, y in shape], [nx * a + ny * y for a, y in box]
            apart = apart or max(one) <= min(two) + 1e-9 or max(two) <= min(one) + 1e-9
        if not apart:
            return False
    return True


def lattice(figure, axis, pitch, rows, span, keep_out=(), stagger=True, gap=0.08):
    """🏁 Centres of an ornament: hand-set row heights, columns at the pitch on both sides of the axis (every second row shifted by half a pitch), whole figures only inside the span (a0, a1) and clear of the boxes."""
    half = max(a for a, _ in figure)
    out = []
    for n, y in enumerate(rows):
        first = axis + (pitch / 2 if stagger and n % 2 else 0)
        k0 = -int((first - span[0]) / pitch) - 1
        for k in range(k0, k0 + int((span[1] - span[0]) / pitch) + 3):
            a = first + k * pitch
            if a - half >= span[0] - 1e-9 and a + half <= span[1] + 1e-9 and clear(figure, (a, y), keep_out, gap):
                out.append((r4(a), r4(y)))
    return out


def band(line, t):
    """🎗️ The plan outline of a thin upright sheet along an open line (x, z): the line itself and its copy moved by t to the left of the run (negative: to the right), mitred at the corners."""
    import math
    other = []
    for i, p in enumerate(line):
        runs = [(q[0] - o[0], q[1] - o[1]) for o, q in ((line[i - 1], p) if i else (None, None), (p, line[i + 1]) if i < len(line) - 1 else (None, None)) if o]
        normals = [(-b / math.hypot(a, b), a / math.hypot(a, b)) for a, b in runs]
        n = (sum(q[0] for q in normals), sum(q[1] for q in normals))
        k = t * len(normals) / (n[0] ** 2 + n[1] ** 2) * (1 if len(normals) == 1 else 1)
        other.append((p[0] + n[0] * k, p[1] + n[1] * k))
    return [(r4(a), r4(b)) for a, b in list(line) + other[::-1]]


def bent(corners, radius, n=8):
    """🪈 A centreline through hand-set corners with one bend radius (a number or one per inner corner): (x, y, z) stations, n chords per bend."""
    import math
    out = [tuple(corners[0])]
    for i in range(1, len(corners) - 1):
        p, r = corners[i], radius[i - 1] if isinstance(radius, (list, tuple)) else radius
        a, b = kit.unit(sub(corners[i - 1], p)), kit.unit(sub(corners[i + 1], p))
        angle = math.acos(max(-1, min(1, kit.dot(a, b))))
        run = r / math.tan(angle / 2)
        centre = kit.add(p, kit.mul(kit.unit(kit.add(a, b)), r / math.sin(angle / 2)))
        start, end = sub(kit.add(p, kit.mul(a, run)), centre), sub(kit.add(p, kit.mul(b, run)), centre)
        sweep = math.pi - angle
        for k in range(n + 1):
            t = sweep * k / n
            w0, w1 = math.sin(sweep - t) / math.sin(sweep), math.sin(t) / math.sin(sweep)
            out.append(tuple(centre[j] + w0 * start[j] + w1 * end[j] for j in range(3)))
    out.append(tuple(corners[-1]))
    return [q for i, q in enumerate(out) if i == 0 or math.dist(q, out[i - 1]) > 0.02]


class House(Fig):
    """🏠 One house of one scale: parts in world rest metres on axis-parallel bones, or in the frame of their bone (`local`); water prints teal and lawn mustard by material."""

    def __init__(self, slug, scale):
        super().__init__(slug, f"🏠️houses/{slug}", scale)
        self.bb = {}
        self.frame_mat = "frame" if "frame" in self.materials else "aluminium"
        self.marks = {}
        self.frame_sw = "brown-black"
        self.glass_sw = None
        self.calls = {}
        self.openings = []
        self.reveal = 0.1
        self.cuts = {}

    def _keep(self, id, bone, kind, args, local, kw):
        """🗃️ Remembers how a part was stated, so that `open` can state it again with its openings."""
        rows, _ = self.basis(bone)
        if not local and all(abs(rows[i][j] - (1 if i == j else 0)) < 1e-9 for i in range(3) for j in range(3)):
            self.calls[id] = (kind, bone, args, dict(kw))

    def _frame(self, bone, local):
        rows, o = self.basis(bone)
        if local:
            return (0, 0, 0)
        if any(abs(rows[i][j] - (1 if i == j else 0)) > 1e-9 for i in range(3) for j in range(3)):
            raise SystemExit(f"{self.slug}: bone {bone} is turned, state its parts in its own frame (local=True)")
        return o

    def _note(self, id, bone, lo, hi, local, layer):
        if local:
            rows, o = self.basis(bone)
            cols = [[rows[j][i] for j in range(3)] for i in range(3)]
            corners = [[sum(cols[i][k] * (lo, hi)[(n >> k) & 1][k] for k in range(3)) + o[i] for i in range(3)] for n in range(8)]
            lo, hi = [min(c[i] for c in corners) for i in range(3)], [max(c[i] for c in corners) for i in range(3)]
        self.bb[id] = (list(lo), list(hi), layer)

    def _put(self, id, bone, hint, profile, solid, sw, mat, role, role3, views, d3, kw):
        if mat == "water":
            sw = "teal"
        elif mat == "lawn" and sw.startswith("teal"):
            sw = "mustard"
        if role3 == "ground" and sw == "mustard":
            sw = "mustard-flat"
        if role3 == "ground" and sw == "teal":
            sw = "teal-flat"
        holes = kw.pop("holes", None)
        if views and holes:
            ring = lambda points: "M" + " L".join(f"{r4(a)} {r4(b)}" for a, b in points) + " Z"
            self.shape(views, {**self.base(id, bone, sw, 0, role, **kw), "kind": "path", "d": " ".join(ring(q) for q in [profile] + holes), "solid": hint})
        elif views:
            self.shape(views, {**self.base(id, bone, sw, 0, role, **kw), "kind": "poly", "points": pts(profile, r4), "closed": True, "solid": hint})
        if d3:
            self.solid(id, solid.pop("kind"), bone, sw, mat, role3 or role, solid, solid.pop("transform", None))

    def box(self, id, bone, x, y, z, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """📦 A box between two corners; on a bone turned by quarter turns the world box is restated in the frame of the bone."""
        self._keep(id, bone, "box", (x, y, z), local, dict(sw=sw, mat=mat, role=role, role3=role3, views=views, d3=d3, layer=layer, **kw))
        rows, _ = self.basis(bone)
        if not local and any(abs(rows[i][j] - (1 if i == j else 0)) > 1e-9 for i in range(3) for j in range(3)):
            if any(min(abs(abs(c) - 1), abs(c)) > 1e-9 for row in rows for c in row):
                raise SystemExit(f"{self.slug}: bone {bone} is turned freely, state {id} in its own frame (local=True)")
            a, b = self.loc(bone, (x[0], y[0], z[0])), self.loc(bone, (x[1], y[1], z[1]))
            self._note(id, bone, (min(x), min(y), min(z)), (max(x), max(y), max(z)), False, layer)
            (u0, u1), (v0, v1), (w0, w1) = (sorted((a[i], b[i])) for i in range(3))
        else:
            o = self._frame(bone, local)
            (u0, u1), (v0, v1), (w0, w1) = (sorted((a - o[i], b - o[i])) for i, (a, b) in enumerate((x, y, z)))
            self._note(id, bone, (u0, v0, w0) if local else (min(x), min(y), min(z)), (u1, v1, w1) if local else (max(x), max(y), max(z)), local, layer)
        solid = {"kind": "box", "size": [r5(u1 - u0), r5(v1 - v0), r5(w1 - w0)], "transform": {"translation": [r5((u0 + u1) / 2), r5((v0 + v1) / 2), r5((w0 + w1) / 2)]}}
        self._put(id, bone, {"kind": "extruded", "sweep": "v", "z0": r5(v0), "z1": r5(v1)}, rect(u0, u1, w0, w1), solid, sw, mat, role, role3, views, d3, kw)

    def plate(self, id, bone, outline, y0, y1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """🧩 A level plate with a plan outline (x, z) between two heights."""
        self._keep(id, bone, "plate", (outline, y0, y1), local, dict(sw=sw, mat=mat, role=role, role3=role3, views=views, d3=d3, layer=layer, **kw))
        o = self._frame(bone, local)
        p = [(x - o[0], z - o[2]) for x, z in outline]
        xs, zs = [q[0] for q in outline], [q[1] for q in outline]
        self._note(id, bone, (min(xs), y0, min(zs)), (max(xs), y1, max(zs)), local, layer)
        solid = {"kind": "extrude", "profile": pts([(w, u) for u, w in p]), "plane": "zx", "from": r5(y0 - o[1]), "to": r5(y1 - o[1])}
        if kw.get("holes"):
            kw["holes"] = [[(x - o[0], z - o[2]) for x, z in hole] for hole in kw["holes"]]
            solid["holes"] = [pts([(w, u) for u, w in hole]) for hole in kw["holes"]]
        self._put(id, bone, {"kind": "extruded", "sweep": "v", "z0": r5(y0 - o[1]), "z1": r5(y1 - o[1])}, p, solid, sw, mat, role, role3, views, d3, kw)

    def side(self, id, bone, profile, z0, z1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """📐 A part with a side-elevation profile (x, y) swept across between two lateral positions."""
        self._keep(id, bone, "side", (profile, z0, z1), local, dict(sw=sw, mat=mat, role=role, role3=role3, views=views, d3=d3, layer=layer, **kw))
        o = self._frame(bone, local)
        p = [(x - o[0], y - o[1]) for x, y in profile]
        xs, ys = [q[0] for q in profile], [q[1] for q in profile]
        self._note(id, bone, (min(xs), min(ys), z0), (max(xs), max(ys), z1), local, layer)
        base = self.basis(bone)[1][2] if local else 0
        solid = {"kind": "extrude", "profile": pts(p), "plane": "xy", "from": r5(z0 - o[2]), "to": r5(z1 - o[2])}
        if kw.get("holes"):
            kw["holes"] = [[(x - o[0], y - o[1]) for x, y in hole] for hole in kw["holes"]]
            solid["holes"] = [pts(hole) for hole in kw["holes"]]
        self._put(id, bone, {"kind": "extruded", "sweep": "w", "z0": r5(z0 + base), "z1": r5(z1 + base)}, p, solid, sw, mat, role, role3, views, d3, kw)

    def cross(self, id, bone, profile, x0, x1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """🪟 A part with a front-elevation profile (z, y) swept ahead between two positions."""
        self._keep(id, bone, "cross", (profile, x0, x1), local, dict(sw=sw, mat=mat, role=role, role3=role3, views=views, d3=d3, layer=layer, **kw))
        o = self._frame(bone, local)
        p = [(y - o[1], z - o[2]) for z, y in profile]
        zs, ys = [q[0] for q in profile], [q[1] for q in profile]
        self._note(id, bone, (x0, min(ys), min(zs)), (x1, max(ys), max(zs)), local, layer)
        solid = {"kind": "extrude", "profile": pts(p), "plane": "yz", "from": r5(x0 - o[0]), "to": r5(x1 - o[0])}
        if kw.get("holes"):
            kw["holes"] = [[(y - o[1], z - o[2]) for z, y in hole] for hole in kw["holes"]]
            solid["holes"] = [pts(hole) for hole in kw["holes"]]
        self._put(id, bone, {"kind": "extruded", "sweep": "u", "z0": r5(x0 - o[0]), "z1": r5(x1 - o[0])}, p, solid, sw, mat, role, role3, views, d3, kw)

    def pane(self, id, bone, face, a0, a1, y0, y1, big=False, frame=0.07, slides=False, sw=None, mat="glass", frame_mat=None, framed=None, layer=0, wall=0.4, hidden=False):
        """🪟 A pane in an opening of a wall (`face` = position of the wall face, +1 or -1 for the side it looks to, "x" or "z" for its normal): its front stands the `reveal` behind the face, a leaf that `slides` stands behind its fixed neighbour; `hidden` keeps an opening out of the drawing that looks at its face when another wall stands before it; at 1:50 it sits in a brown-black frame, at 1:100 only the large panes keep it, coarser the pane alone; drawn in the view that looks along its normal. The hole through the wall (`wall` deep) and through every figure on it is cut by `open`."""
        at, sign, axis = face
        level = {50: 3, 100: 2, 200: 1, 500: 0}[self.scale]
        views = () if (axis == "z") == (sign > 0) else ("elevation",) if axis == "z" else ("front",)
        views = () if hidden else views
        t = 0.02 if level >= 1 else 0.04
        back = -self.reveal - (4 * t + 0.01 if slides else 2 * t)
        d0, d1, d2 = at + sign * back, at + sign * (back + 1.5 * t), at + sign * (back + 2 * t)
        span = lambda lo, hi, a, b, v0, v1: {"x": (a, b), "y": (v0, v1), "z": (lo, hi)} if axis == "z" else {"x": (lo, hi), "y": (v0, v1), "z": (a, b)}
        colour = sw or self.glass_sw or ("teal" if big and level >= 1 else "teal-flat")
        role = "glazing" if mat == "glass" else "body"
        self.openings.append((id, axis, sign, at, wall, a0, a1, y0, y1, hidden))
        if (level == 3 or (level == 2 and big)) if framed is None else framed:
            ring = lambda k: rect(a0 + k, a1 - k, y0 + k, y1 - k)
            self._ring(id + "-frame", bone, axis, ring(0), ring(frame), sorted((d0, d2)), self.frame_sw, frame_mat or self.frame_mat, views, layer)
            self.box(id, bone, **span(at + sign * (back + 0.5 * t), d1, a0 + frame - 0.004, a1 - frame + 0.004, y0 + frame - 0.004, y1 - frame + 0.004), sw=colour, mat=mat, role=role, views=views, layer=layer + 1)
        else:
            self.box(id, bone, **span(d0, at + sign * (back + t), a0, a1, y0, y1), sw=colour, mat=mat, role=role, views=views, layer=layer)

    def _ring(self, id, bone, axis, outer, inner, depth, sw, mat, views, layer):
        """🖼️ A window frame, one flat ring across a wall normal (outlines along the wall and up); on a bone turned by quarter turns it is restated in the frame of the bone."""
        rows, _ = self.basis(bone)
        if all(abs(rows[i][j] - (1 if i == j else 0)) < 1e-9 for i in range(3) for j in range(3)):
            return (self.side if axis == "z" else self.cross)(id, bone, outer, *depth, sw, mat, views=views, layer=layer, holes=[inner])
        world = lambda a, y, d: (a, y, d) if axis == "z" else (d, y, a)
        local = [[self.loc(bone, world(a, y, depth[0])) for a, y in q] for q in (outer, inner)]
        far = self.loc(bone, world(*outer[0], depth[1]))
        n = max(range(3), key=lambda k: abs(far[k] - local[0][0][k]))
        if any(abs(q[n] - local[0][0][n]) > 1e-6 for ring in local for q in ring):
            raise SystemExit(f"{self.slug}: bone {bone} is turned freely, {id} cannot stand on it")
        lo, hi = sorted((local[0][0][n], far[n]))
        flat = [[tuple(q[k] for k in range(3) if k != n) for q in ring] for ring in local]
        typed = [[(b, a) for a, b in ring] if n == 1 else ring for ring in flat]
        solid = {"kind": "extrude", "profile": pts(typed[0]), "plane": ("yz", "zx", "xy")[n], "from": r5(lo), "to": r5(hi), "holes": [pts(typed[1])]}
        corners = [world(a, y, d) for a, y in outer for d in depth]
        self._note(id, bone, [min(q[k] for q in corners) for k in range(3)], [max(q[k] for q in corners) for k in range(3)], False, layer)
        self._put(id, bone, {"kind": "extruded", "sweep": "uvw"[n], "z0": r5(lo), "z1": r5(hi)}, flat[0], solid, sw, mat, "body", None, views, True, {"holes": [flat[1]]})

    def turned(self, id, bone, line, plane, profile, start, end, sw, mat, role="detail", holes=None):
        """🔃 A solid of the body stated in the frame of a facade that stands at any angle: `line` is its foot from the first to the last corner (x, z) with the house on the left, s runs along it, y up, d into the house; plane "wall" takes a profile (s, y) and two depths, "run" a profile (d, y) and two positions along the line. The drawings of a turned part are typed as the eye sees them."""
        import math
        (x0, z0), (x1, z1) = line
        n = math.hypot(x1 - x0, z1 - z0)
        half, o = math.atan2(-(z1 - z0) / n, (x1 - x0) / n) / 2, self._frame(bone, False)
        ring = lambda q: pts(q) if plane == "wall" else pts([(y, d) for d, y in q])
        fields = {"profile": ring(profile), "plane": "xy" if plane == "wall" else "yz", "from": r5(start), "to": r5(end)}
        if holes:
            fields["holes"] = [ring(q) for q in holes]
        self.solid(id, "extrude", bone, sw, mat, role, fields, {"rotation": [0, round(math.sin(half), 8), 0, round(math.cos(half), 8)], "translation": [r5(x0 - o[0]), r5(-o[1]), r5(z0 - o[2])]})

    def turned_pane(self, id, bone, line, s0, s1, y0, y1, sw, mat, role="glazing", frame=None):
        """🪟 The body of a pane (or a door) in a turned facade, as deep in its opening as `pane` sets it; `frame` is the width of its brown-black frame. The opening is kept for the `turned_wall` on the same line."""
        t = 0.04 if self.scale == 50 else 0.02
        self.cuts.setdefault(line, []).append((s0, s1, y0, y1))
        d = self.reveal
        if frame:
            ring = lambda k: rect(s0 + k, s1 - k, y0 + k, y1 - k)
            self.turned(id + "-frame", bone, line, "wall", ring(0), d, d + 2 * t, self.frame_sw, self.frame_mat, "body", [ring(frame)])
            self.turned(id, bone, line, "wall", ring(frame - 0.004), d + 0.5 * t, d + 1.5 * t, sw, mat, role)
        else:
            self.turned(id, bone, line, "wall", rect(s0, s1, y0, y1), d + t, d + 2 * t, sw, mat, role)

    def turned_wall(self, id, bone, line, s0, s1, y0, y1, sw, mat, thick=0.4):
        """🧱 The body of a wall on a turned line with every opening that its panes have asked for."""
        from shapely.geometry import Polygon
        from shapely.ops import unary_union
        left = Polygon(rect(s0, s1, y0, y1)).difference(unary_union([Polygon(rect(*q)) for q in self.cuts.get(line, [])])).simplify(1e-5)
        ring = lambda q: [(r4(a), r4(b)) for a, b in list(q.coords)[:-1]]
        self.turned(id, bone, line, "wall", ring(left.exterior), 0, thick, sw, mat, "detail", [ring(q) for q in left.interiors] or None)

    def room(self, id, bone, outline, y0, y1, sw, mat, floor=None, views=(), drawn=None, layer=-1):
        """🛋️ What one sees through an opening: the empty space behind the walls ends on this heart, a solid with a plan outline (x, z) in its own ink; `floor` is (outline, foot, head, swatch, material) of the finished floor round it, `drawn` the wider outline of the drawings, whose edges lie behind walls."""
        self.plate(id, bone, outline, y0, y1, sw, mat, role="detail", views=() if drawn else views, layer=layer)
        if drawn:
            self.plate(id + "-drawn", bone, drawn, y0, y1, sw, mat, role="detail", views=views, d3=False, layer=layer)
        if floor:
            self.plate(id + "-floor", bone, floor[0], floor[1], floor[2], floor[3], floor[4], role="detail", views=(), layer=layer)

    def open(self):
        """✂️ Cuts every opening through the wall it stands in and through the figures pressed on that wall: each flat part (box, `side`, `cross`) lying between the inner face of the wall and 0.12 m before the outer one is stated again without the area of the openings, in the drawing and in the body alike. A part that reaches deeper cannot be cut and is named."""
        from shapely.geometry import Polygon
        from shapely.ops import unary_union
        panes = {id for id, *_ in self.openings} | {id + "-frame" for id, *_ in self.openings}
        faces = {}
        for id, axis, sign, at, wall, a0, a1, y0, y1, hidden in self.openings:
            again = next((s.get("repeat") for s in self.body if s["id"] == id), None) or {"count": 1, "translation": [0, 0, 0]}
            for k in range(again["count"]):
                dx, dy, dz = (k * v for v in again["translation"])
                da, dn = (dx, dz) if axis == "z" else (dz, dx)
                faces.setdefault((axis, sign, r4(at + dn), wall), []).append((Polygon(rect(a0 + da, a1 + da, y0 + dy, y1 + dy)), hidden))
        whole = []
        for (axis, sign, at, wall), holes in faces.items():
            area, shown = unary_union([q for q, _ in holes]), unary_union([q for q, hidden in holes if not hidden])
            zone = sorted((at + sign * 0.12, at - sign * (wall + 0.03)))
            core = sorted((at - sign * 0.01, at - sign * (wall - 0.01)))
            for id, (kind, bone, args, kw) in list(self.calls.items()):
                if id in panes or id.startswith("room") or kw["role"] == "glazing" or kw["role3"] == "ground" or not (kw["d3"] or kw["views"]):
                    continue
                if not isinstance(args[0], (list, tuple)):
                    if kind != ("side" if axis == "z" else "cross"):
                        continue
                    depth, shape = args[1:], args[0]
                elif kind == "box":
                    x, y, z = (sorted(q) for q in args)
                    depth, shape = (z, Polygon(rect(*x, *y))) if axis == "z" else (x, Polygon(rect(*z, *y)))
                elif kind == ("side" if axis == "z" else "cross"):
                    depth, shape = sorted(args[1:]), Polygon(args[0], kw.get("holes") or [])
                else:
                    lo, hi, _ = self.bb[id]
                    a = 0 if axis == "z" else 2
                    strip = rect(*sorted((lo[a] - 1, hi[a] + 1)), *core) if axis == "z" else rect(*core, lo[a] - 1, hi[a] + 1)
                    within = Polygon(args[0]).buffer(0).intersection(Polygon(strip)) if kind == "plate" else Polygon(rect(lo[0], hi[0], lo[2], hi[2])).intersection(Polygon(strip))
                    sides = [Polygon(rect(q.bounds[a // 2], q.bounds[a // 2 + 2], lo[1], hi[1])) for q in getattr(within, "geoms", [within]) if q.area > 1e-6]
                    if kw["d3"] and any(q.intersection(area).area > 1e-3 for q in sides):
                        whole.append(id)
                    continue
                if shape.intersection(area).area < 1e-5 or depth[1] <= zone[0] or depth[0] >= zone[1]:
                    continue
                if depth[0] < zone[0] - 1e-6 or depth[1] > zone[1] + 1e-6:
                    if min(depth[1], core[1]) - max(depth[0], core[0]) > 0:
                        whole.append(id)
                    continue
                cut = lambda holes: sorted((q for q in (lambda left: getattr(left, "geoms", [left]))(shape.difference(holes).buffer(-0.01, join_style=2).buffer(0.01, join_style=2).simplify(1e-4)) if q.area > 4e-4), key=lambda q: -q.area)
                view = ("elevation",) if axis == "z" and sign < 0 else ("front",) if axis == "x" and sign > 0 else ()
                self._recut(id, "side" if axis == "z" else "cross", bone, cut(area), cut(shown), depth, kw, view if shape.intersection(shown).area > 1e-5 else ())
        if whole:
            print("  not cut, too deep:", " ".join(dict.fromkeys(whole)))

    def _recut(self, id, kind, bone, pieces, shown, depth, kw, seen):
        """🪚 States a flat part again as the pieces that are left of it: one solid per piece, one shape in the drawing that looks at the opened face; the drawings that see the part edge-on or from behind keep it closed."""
        place = next((n for n, s in enumerate(self.body) if s["id"] == id), len(self.body))
        repeat = next((s.get("repeat") for s in self.body if s["id"] == id), None)
        self.body = [s for s in self.body if s["id"] != id]
        order = {view: next((n for n, s in enumerate(self.views[view]) if s["id"] == id), None) for view in seen}
        for view in seen:
            self.views[view] = [s for s in self.views[view] if s["id"] != id]
        from shapely.geometry import MultiPolygon
        ring = lambda q: [(r4(a), r4(b)) for a, b in list(q.coords)[:-1]]
        rings = [ring(q) for piece in shown for q in (piece.exterior, *piece.interiors)]
        set_ = getattr(self, kind)
        plain = {k: v for k, v in kw.items() if k not in ("holes", "views", "d3")}
        bb = self.bb[id]
        if kw["d3"]:
            before = len(self.body)
            for n, piece in enumerate(pieces):
                set_(id if n == 0 else f"{id}-piece-{n + 1}", bone, ring(piece.exterior), *depth, views=(), holes=[ring(q) for q in piece.interiors] or None, **plain)
                self.calls.pop(f"{id}-piece-{n + 1}", None)
                if repeat:
                    self.body[-1]["repeat"] = repeat
            new, self.body = self.body[before:], self.body[:before]
            self.body[place:place] = new
        drawn = tuple(view for view in seen if order[view] is not None)
        if drawn:
            set_(id, bone, rings[0], *depth, views=drawn, d3=False, holes=rings[1:] or None, **plain)
            for view in drawn:
                self.views[view].insert(order[view], self.views[view].pop())
        self.bb[id] = bb
        self.calls[id] = (kind, bone, (MultiPolygon(pieces), *depth), {**kw, "holes": None})

    def ornament(self, id, bone, face, figure, centres, sw, mat="skin", out=0.0, t=0.02, layer=1, hollow=None):
        """🎴 The pressed ornament of a facade as paper figures pasted on it: one print shape for the whole facade, one repeated solid per unbroken run of a row; `hollow` is the inner outline of a figure that is only a ring."""
        if not centres:
            raise SystemExit(f"{self.slug}: {id} has no figure")
        at, sign, axis = face
        d0, d1 = sorted((at + sign * out, at + sign * (out + t)))
        o = self._frame(bone, False)
        view = None if (axis == "z") == (sign > 0) else "elevation" if axis == "z" else "front"
        rows = {}
        for a, y in centres:
            rows.setdefault(y, []).append(a)
        n = 0
        for y, row in sorted(rows.items()):
            row.sort()
            step = min((b - a for a, b in zip(row, row[1:])), default=0)
            runs = [[row[0]]]
            for a in row[1:]:
                (runs[-1].append(a) if a - runs[-1][-1] < step + 1e-3 else runs.append([a]))
            for run in runs:
                n += 1
                set_ = (lambda q: [(run[0] + a - o[0], y + b - o[1]) for a, b in q]) if axis == "z" else (lambda q: [(y + b - o[1], run[0] + a - o[2]) for a, b in q])
                plane, k = ("xy", 2) if axis == "z" else ("yz", 0)
                fields = {"profile": pts(set_(figure)), "plane": plane, "from": r5(d0 - o[k]), "to": r5(d1 - o[k])}
                if hollow:
                    fields["holes"] = [pts(set_(hollow))]
                if len(run) > 1:
                    fields["repeat"] = {"count": len(run), "translation": [r5(step), 0, 0] if axis == "z" else [0, 0, r5(step)]}
                self.solid(f"{id}-{n}", "extrude", bone, sw, mat, "detail", fields)
        lo_a, hi_a = min(a for a, _ in centres) + min(a for a, _ in figure), max(a for a, _ in centres) + max(a for a, _ in figure)
        lo_y, hi_y = min(y for _, y in centres) + min(y for _, y in figure), max(y for _, y in centres) + max(y for _, y in figure)
        self.bb[id] = ([lo_a, lo_y, d0], [hi_a, hi_y, d1], layer) if axis == "z" else ([d0, lo_y, lo_a], [d1, hi_y, hi_a], layer)
        if view:
            place = (lambda a, y: (a - o[0], y - o[1])) if axis == "z" else (lambda a, y: (y - o[1], a - o[2]))
            d = " ".join("M" + " L".join("{} {}".format(*map(r4, place(a + u, y + v))) for u, v in q) + " Z" for a, y in centres for q in ([figure, hollow] if hollow else [figure]))
            hint = {"kind": "extruded", "sweep": "w" if axis == "z" else "u", "z0": r5(d0 - (0 if axis == "z" else o[0])), "z1": r5(d1 - (0 if axis == "z" else o[0]))}
            self.shape((view,), {**self.base(id, bone, sw, 0, "texture"), "kind": "path", "d": d, "solid": hint})

    def ribs(self, id, bone, face, span, top, foot, beat, sw, mat="skin", lying=False, spine=0.12, out=0.0, t=0.03, layer=1, views=None, clip=None):
        """🪵 Irregular ribs or timbers of a facade as one paper comb pasted on it: the beat is a hand-set round of (gap, width); upright ribs hang from a spine under `top` and end at `foot` (a height or a function of the rib's two edges), lying ribs start at a spine at span[0], run to span[1] and climb from `foot` to `top` (a negative spine for a run to the right hand end); `clip` trims the bars to two positions, so that the ribs of neighbouring faces keep one beat."""
        at, sign, axis = face
        a, n, bars = (foot if lying else span[0]), 0, []
        while True:
            gap, width = beat[n % len(beat)]
            if a + gap + width > (top if lying else span[1]) - 0.04:
                break
            bars.append((a + gap, a + gap + width))
            a, n = a + gap + width, n + 1
        if clip:
            bars = [(max(a, clip[0]), min(b, clip[1])) for a, b in bars if min(b, clip[1]) - max(a, clip[0]) > 0.04]
            if not bars:
                raise SystemExit(f"{self.slug}: {id} keeps no rib between {clip}")
        comb = []
        if lying:
            comb = [(span[0], bars[0][0]), (span[0], bars[-1][1])]
            for y0, y1 in reversed(bars):
                end = span[1](y0, y1) if callable(span[1]) else span[1]
                comb += [(end, y1), (end, y0)] + ([(span[0] + spine, y0)] if y0 != bars[0][0] else [])
                if y0 != bars[0][0]:
                    comb.append((span[0] + spine, max(b[1] for b in bars if b[1] <= y0)))
        else:
            comb = [(bars[-1][1], top), (bars[0][0], top)]
            for a0, a1 in bars:
                low = foot(a0, a1) if callable(foot) else foot
                comb += ([(a0, top - spine)] if a0 != bars[0][0] else []) + [(a0, low), (a1, low)] + ([(a1, top - spine)] if a1 != bars[-1][1] else [])
        d0, d1 = sorted((at + sign * out, at + sign * (out + t)))
        if views is None:
            views = () if (axis == "z") == (sign > 0) else ("elevation",) if axis == "z" else ("front",)
        (self.side if axis == "z" else self.cross)(id, bone, comb, d0, d1, sw, mat, views=views, layer=layer)

    def tube(self, id, bone, line, r, sw, mat, role="body", layer=0, views=VIEWS, closed=False, **kw):
        """🪈 One smooth round pipe along world stations: the section is carried along the line without twist."""
        self._note(id, bone, [min(p[i] for p in line) - r for i in range(3)], [max(p[i] for p in line) + r for i in range(3)], False, layer)
        sections, up, m = [], None, len(line)
        for i, p in enumerate(line):
            a, b = line[i - 1 if i or closed else 0], line[(i + 1) % m if closed else min(i + 1, m - 1)]
            before, after = sub(p, a) if a != p else sub(b, p), sub(b, p) if b != p else sub(p, a)
            along = kit.unit(kit.add(kit.unit(before), kit.unit(after)))
            if up is None:
                up = (0, 1, 0) if abs(along[1]) < 0.7 else (1, 0, 0)
            up = kit.unit(sub(up, kit.mul(along, kit.dot(up, along))))
            sections.append(self.section(bone, p, r, r, 2, up, kit.cross(along, up)))
        if closed:
            sections.append(dict(sections[0]))
        self._loft(id, bone, sections, sw, mat, 0, role, views, True, kw)

    def stripes(self, view, id, bone, outlines, sw, depth, role="body", layer=0, **kw):
        """🦓 One flat shape of one view made of several separate outlines in world rest metres (elevation: ahead, up; front: left, up; plan: ahead, left), ranked at its depth (near and far position along the view direction); the drawing of a solid that is set again."""
        o = self._frame(bone, False) if view == "elevation" else (0, 0, 0)
        a, b, d, _ = SCREEN[view]
        lo, hi = [0, 0, 0], [0, 0, 0]
        points = [q for outline in outlines for q in outline]
        lo[a], hi[a], lo[b], hi[b], lo[d], hi[d] = min(q[0] for q in points), max(q[0] for q in points), min(q[1] for q in points), max(q[1] for q in points), min(depth), max(depth)
        self.bb[id] = (lo, hi, layer)
        ring = lambda outline: "M" + " L".join(f"{r4(p - o[0])} {r4(q - o[1])}" for p, q in outline) + " Z"
        self.shape((view,), {**self.base(id, bone, sw, 0, role, **kw), "kind": "path", "d": " ".join(ring(outline) for outline in outlines)})

    def arches(self, id, bone, first, step, count, foot, half, rise, r, sw, mat, n=16, layer=0, lie="ahead", plumb=0.0):
        """🌈 Equal half-ellipse pipe arches springing plumb from two parapets, set in a row: one repeated pipe, drawn as one arch where the view looks along the row and as one shape of bars in the other two. `lie` names the direction of the row (ahead: the arches stand across, left: they stand along); `plumb` is the height of the upright feet below the curve."""
        import math
        turn = [(half * math.cos(math.pi * k / n), foot + plumb + rise * math.sin(math.pi * k / n)) for k in range(n + 1)]
        if plumb:
            turn = [(half, foot)] + turn + [(-half, foot)]
        rise = rise + plumb
        along = lie == "ahead"
        self.tube(id, bone, [(first, y, a) if along else (a, y, first) for a, y in turn], r, sw, mat, views=("front",) if along else ("elevation",), layer=layer)
        self.again(id, count, (step, 0, 0) if along else (0, 0, step))
        row = [first + step * k for k in range(count)]
        ends = (row[0] - r, row[-1] + r)
        self.stripes("elevation" if along else "front", id + "-side", bone, [rect(a - r, a + r, foot, foot + rise + r) for a in row], sw, (-half - r, half + r), layer=layer)
        self.stripes("plan", id + "-plan", bone, [rect(a - r, a + r, -half - r, half + r) if along else rect(-half - r, half + r, a - r, a + r) for a in row], sw, (foot, foot + rise + r), layer=layer)

    def again(self, id, count, step):
        """🔁 Sets a placed solid again: count copies in all, each moved by the step (ahead, up, across) from the last."""
        next(solid for solid in self.body if solid["id"] == id)["repeat"] = {"count": count, "translation": [r5(v) for v in step]}

    def post(self, id, bone, x, z, levels, sw, mat, role="body", layer=0, square=2, **kw):
        """🥕 An upright turned or tapered post: levels are (height, radius) from foot to head."""
        r = max(q[1] for q in levels)
        self._note(id, bone, (x - r, levels[0][0], z - r), (x + r, levels[-1][0], z + r), False, layer)
        self.stack(id, bone, [(y, x, q, q, square) for y, q in levels], sw, mat, 0, role, zc=z, **kw)

    def pipe(self, id, bone, stations, sw, mat, role="body", layer=0, **kw):
        """🪈 A round pipe through world points (x, y, z, radius)."""
        r = max(s[3] for s in stations)
        self._note(id, bone, [min(s[i] for s in stations) - r for i in range(3)], [max(s[i] for s in stations) + r for i in range(3)], False, layer)
        self.path(id, bone, stations, sw, mat, 0, role, **kw)

    def bead(self, id, bone, centre, radii, sw, mat, role="body", layer=0, **kw):
        """🔮 A bead or disc: ellipsoid with semi-axes ahead, up and across."""
        self._note(id, bone, [c - q for c, q in zip(centre, radii)], [c + q for c, q in zip(centre, radii)], False, layer)
        self.orb(id, bone, centre, radii, sw, mat, 0, role, **kw)

    def mark(self, view, id, bone, points, sw, on, role="texture", closed=True, **kw):
        """✏️ A flat print mark of one view in world rest metres (elevation: ahead, up; front: left, up; plan: ahead, left), painted right over the part `on` (or over the last painted of several parts)."""
        o = self._frame(bone, False) if view == "elevation" else (0, 0, 0)
        self.shape((view,), {**self.base(id, bone, sw, 0, role, filled=kw.pop("filled", closed), **kw), "kind": "poly", "points": pts([(p - o[0], q - o[1]) for p, q in points], r4), "closed": closed})
        self.marks[(view, id)] = on

    def rank(self):
        """🎨 Paint order of every view: a part is painted after every part it overlaps on the sheet and lies in front of; where depth does not decide, the higher layer, then the nearer front."""
        for view, (a, b, d, sign) in SCREEN.items():
            shapes = {s["id"]: s for s in self.views[view]}
            ids = [i for i in shapes if (view, i) not in self.marks]
            near = {i: sorted((sign * self.bb[i][0][d], sign * self.bb[i][1][d])) for i in ids}
            after = {i: set() for i in ids}
            for n, i in enumerate(ids):
                for j in ids[n + 1:]:
                    (li, hi, yi), (lj, hj, yj) = self.bb[i], self.bb[j]
                    yi, yj = (y.get(view, 0) if isinstance(y, dict) else y for y in (yi, yj))
                    if min(hi[a], hj[a]) - max(li[a], lj[a]) <= EPS or min(hi[b], hj[b]) - max(li[b], lj[b]) <= EPS:
                        continue
                    if near[i][0] >= near[j][1] - EPS and near[i][1] > near[j][1] + EPS:
                        after[i].add(j)
                    elif near[j][0] >= near[i][1] - EPS and near[j][1] > near[i][1] + EPS:
                        after[j].add(i)
                    elif yi != yj:
                        after[i if yi > yj else j].add(j if yi > yj else i)
            order, left = [], list(ids)
            while left:
                ready = [i for i in left if not (after[i] & set(left))] or left
                pick = min(ready, key=lambda i: (near[i][1], near[i][0], ids.index(i)))
                order.append(pick)
                left.remove(pick)
            mine = [(m, on if isinstance(on, (list, tuple)) else (on,)) for (v, m), on in self.marks.items() if v == view]
            missing = [m for m, on in mine if any(o not in order for o in on)]
            if missing:
                raise SystemExit(f"{self.slug} {view}: marks {missing} name a part that is not drawn there")
            over = {m: max(order.index(o) for o in on) for m, on in mine}
            final = []
            for n, i in enumerate(order):
                final.append(i)
                final += [m for m, _ in mine if over[m] == n]
            for n, i in enumerate(final):
                shapes[i]["z"] = n + 1
            self.views[view] = [shapes[i] for i in final]

    def fit(self):
        """📏 The envelope of the drawing (per view) and of the body (per axis, without ground solids) against the realistic boxes of the study sheet, as the worst edge deviation in percent of the realistic extent."""
        import json
        sheet = json.loads((kit.STUDY / f"study-{self.slug}.json").read_text()).get("scales", {}).get(str(self.scale))
        if sheet is None:
            return print("  envelope: light study sheet, checked by the proof")
        worst = lambda mine, real: max(max(abs(mine[2 * k] - real[2 * k]), abs(mine[2 * k + 1] - real[2 * k + 1])) / (real[2 * k + 1] - real[2 * k]) for k in range(len(real) // 2)) * 100
        out = []
        for view, (a, b, _, _) in SCREEN.items():
            ids = [s["id"] for s in self.views[view] if (view, s["id"]) not in self.marks and s["role"] != "ground"]
            mine = [min(self.bb[i][0][a] for i in ids), max(self.bb[i][1][a] for i in ids), min(self.bb[i][0][b] for i in ids), max(self.bb[i][1][b] for i in ids)]
            real = sheet["default"][view]["box"] if "default" in sheet else sheet["boxes"][view]
            out.append(f"{view} {worst(mine, real):.1f} %")
        ids = [s["id"] for s in self.body if s["role"] != "ground" and s["id"] in self.bb]
        lo, hi = [min(self.bb[i][0][k] for i in ids) for k in range(3)], [max(self.bb[i][1][k] for i in ids) for k in range(3)]
        b3 = sheet["bounds3"]
        rlo, rhi = (b3["min"], b3["max"]) if isinstance(b3, dict) else b3
        out.append("3D " + " ".join(f"{n} {max(abs(lo[k] - rlo[j]), abs(hi[k] - rhi[j])) / (rhi[j] - rlo[j]) * 100:.1f} %" for n, k, j in (("left", 2, 0), ("up", 1, 1), ("ahead", 0, 2))))
        print("  envelope:", " | ".join(out))

    def calm(self, limit=100000):
        """🧯 One decision per part for all views and the body: a treated part whose box asks for more than the limit of halftone dots in any view (16 000 mm2 of paper) prints in the solid twin of its ink; the screen stays on the smaller masses."""
        flat = {"teal": "teal-flat", "burnt-orange": "burnt-orange-flat", "mustard": "mustard-flat"}
        heavy = set()
        for view, (a, b, _, _) in SCREEN.items():
            for shape in self.views[view]:
                if shape["id"] in self.bb and shape["swatch"] in flat:
                    lo, hi, _ = self.bb[shape["id"]]
                    if (hi[a] - lo[a]) * (hi[b] - lo[b]) * (1000 / self.scale) ** 2 / 0.16 > limit:
                        heavy.add(shape["id"])
        for part in [x for view in self.views.values() for x in view] + self.body:
            if part["id"] in heavy and part.get("swatch") in flat:
                part["swatch"] = flat[part["swatch"]]
        if heavy:
            print("  solid instead of halftone:", " ".join(sorted(heavy)))

    def budget(self, limit=20000):
        """🔵 Dot budget: the engine lays one path item per halftone dot, so every fill of a treated swatch or a hatch is estimated per view as the paper area of its box over the screen of 0.4 mm squared; prints the total per view and every part above the limit."""
        treated = {"teal", "burnt-orange", "mustard"}
        for view, (a, b, _, _) in SCREEN.items():
            rows = []
            for shape in self.views[view]:
                if shape["id"] in self.bb and (shape["swatch"] in treated or shape.get("hatch")):
                    lo, hi, _ = self.bb[shape["id"]]
                    rows.append((round((hi[a] - lo[a]) * (hi[b] - lo[b]) * (1000 / self.scale) ** 2 / 0.16), shape["id"], shape["swatch"]))
            rows.sort(reverse=True)
            print(f"  dots {view}: {sum(r[0] for r in rows)}", " ".join(f"{id}={n}" for n, id, _ in rows if n > limit))

    def write(self, drawn, modelled, notes=None):
        """💾 Ranks, checks and writes the scale; a scale that keeps more parts than the ladder of the figure rules says so in its decisions, with the reason."""
        import json
        self.open()
        self.rank()
        self.fit()
        self.calm()
        self.budget()
        target = kit.engine.rendition(self.folder, "retro")[0]
        top = {100: 75, 200: 45, 500: 25}.get(self.scale)
        if top is not None and target.exists():
            full = len(json.loads(target.read_text())["rendition"]["volumes"]["50"]["body"])
            share = round(100 * len(self.body) / full)
            if share > top:
                long = max(max(b[1][k] for b in self.bb.values()) - min(b[0][k] for b in self.bb.values()) for k in (0, 2))
                paper, carrier = round(long * 1000 / self.scale), {100: 20, 200: 36, 500: 80}[self.scale]
                more = (f" Above the ladder of the figure rules ({share} % of the solids of 1:50, ladder up to {top} %): the plot is {paper} mm long on paper at this scale, thin carriers are at least {carrier} mm, and what is kept is the architecture itself (walls with their chosen windows, the one facade, glazing, guards, pipe, stairs, terrain), each part still readable in print.", f" Über der Leiter der Figurenregeln ({share} % der Körper von 1:50, Leiter bis {top} %): das Grundstück ist in diesem Massstab {paper} mm lang auf dem Papier, dünne Träger sind mindestens {carrier} mm stark, und was bleibt, ist die Architektur selbst (Wände mit ihren gewählten Fenstern, die eine Fassade, Verglasung, Brüstungen, Rohr, Treppen, Gelände), jedes Teil im Druck noch lesbar.")
                drawn = {**drawn, "simplified": {"en": drawn["simplified"]["en"] + more[0], "de": drawn["simplified"]["de"] + more[1]}}
                modelled = drawn
        if self.scale == 100:
            drawn = {**drawn, "simplified": {"en": drawn["simplified"]["en"] + " Small panes stand in their openings without frames, only the large ones keep theirs; roof copings, where 1:50 has them, are dropped.", "de": drawn["simplified"]["de"] + " Kleine Scheiben stehen ohne Rahmen in ihren Öffnungen, nur die grossen behalten ihn; Dachabdeckungen, wo 1:50 sie hat, entfallen."}}
            modelled = drawn
        super().write(drawn, modelled, notes)
