"""🧺 The kit of aquarell worker c on top of `board.py`: one hand-placed body for the drawing and the model at once.

Figures that ride, sit or dance do not rest in the pose they are drawn in, so every part is placed in the frame of its bone (u along the bone, v its normal, w lateral, left +)
and the kit lays the same placed sections into the three views (a `loft` shape) and into the body (a `loft` solid). It only spells what the sheet places: no number of its own.

Usage in a sheet: `from c_kit import *`, `k = Kit("<category>/<slug>", 100)`, parts, `k.write(decisions, volume_decisions, notes)`.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from board import *

IDENT = [0, 0, 0, 1]


def zof(z, view):
    """🪜 The paint order of a part in one view: one number for all three, or (elevation, front, plan)."""
    return z[ALL.index(view)] if isinstance(z, (tuple, list)) else z


def arc(cx, cy, steps):
    """🧭 Points on a freehand arc about a centre: one hand-chosen (angle in degrees, radius) per point."""
    return [(cx + q * math.cos(math.radians(a)), cy + q * math.sin(math.radians(a))) for a, q in steps]


class Kit:
    """🎒 One asset at one scale: the sheet of the board plus the list of solids that grows with it."""

    def __init__(self, path, scale):
        self.s = Sheet(path, scale)
        self.solids = []

    def world(self, bone, point):
        """🌍 A point of a bone frame (u, v, w) in the rest pose of the world (x ahead, y up, z left)."""
        frame = self.s.bones[bone]["frame"]
        return [frame["o"][k] + sum(point[i] * frame[axis][k] for i, axis in enumerate("uvw")) for k in range(3)]

    def _loft(self, id, bone, sections, rotation, swatch, tone, z, role, views):
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": []}
        for u, v, w, rx, ry, *exponent in sections:
            section = {"at": [n(u), n(v), n(w)], "rx": max(n(rx), 0.0005), "ry": max(n(ry), 0.0005)}
            if exponent: section["exponent"] = exponent[0]
            if rotation: section["rotation"] = rotation
            shape["sections"].append(section)
        for view in views:
            self.s._add(view, dict(shape, z=zof(z, view)))

    def soft(self, id, bone, sections, swatch, material, tone, z, line=True, views=ALL, cap=None, flow=3, proud=(0, 0), solid=True, role="body", flip_plan=False):
        """🫧 A soft body along its bone, the same in the drawing and in the model: sections (u, v, w, half depth, half width[, exponent]). `line=False` is a second wash (role `texture`); `proud` (dv, dw) lets the model body of a second wash stand out of the first wash by that much; `flip_plan` lays the wash on the other side in the plan, where the shadow side is the right of the asset."""
        role = role if line else "texture"
        for view in views:
            placed = [(q[0], q[1], -q[2], *q[3:]) for q in sections] if flip_plan and view == P_ else sections
            self.s.loft(id, bone, placed, swatch, tone, zof(z, view), role=role, views=(view,), line=True, cap=cap, flow=flow)
        if solid:
            moved = [(q[0], q[1] + proud[0], q[2] + proud[1], *q[3:]) for q in sections]
            self.solids.append(soft(id, bone, material, swatch, moved, role=role, tone=tone, flow=flow, tips=True if cap is None else cap))

    def dot(self, id, bone, at, radius, swatch, material, tone, z, line=False, views=ALL, solid=True, squash=(1, 1)):
        """⚫ A touch of the brush tip: a small round body at `at` (u, v, w)."""
        u, v, w = at
        self.soft(id, bone, [(u - 0.1 * radius, v, w, radius * squash[0], radius * squash[1]), (u + 0.1 * radius, v, w, radius * squash[0], radius * squash[1])], swatch, material, tone, z, line=line, views=views, cap=(0.9 * radius, 0.9 * radius), flow=0, solid=solid)

    def tube(self, id, bone, points, swatch, material, tone, z, line=True, views=ALL, solid=True, role="body", tips=True):
        """🖌️ One brush line through placed points (u, v, w, half thickness in the plane of the path, half width across it): a loft whose sections stand across the path, thinned at both ends."""
        role = role if line else "texture"
        sections = list(points)
        if tips:
            a, b, y, z_ = points[0], points[1], points[-2], points[-1]
            back = lambda p, q, t: tuple(p[i] + (p[i] - q[i]) * t for i in range(3))
            length = lambda p, q: sum((p[i] - q[i]) ** 2 for i in range(3)) ** 0.5
            sections = [back(a, b, 0.55 * min(a[3], a[4]) / length(a, b)) + (a[3] * 0.55, a[4] * 0.55)] + sections + [back(z_, y, 0.55 * min(z_[3], z_[4]) / length(z_, y)) + (z_[3] * 0.55, z_[4] * 0.55)]
        if views:
            self._loft(id, bone, sections, None, swatch, tone, z, role, views)
        if solid:
            self.solids.append(soft(id, bone, material, swatch, sections, role=role, tone=tone, limb=False))

    def disc(self, id, bone, centre, w0, w1, radii, swatch, material, tone, z, line=True, views=ALL, solid=True, role="body"):
        """🥏 A round slice across the bone plane: centre (u, v), from w0 to w1, half extents (along u, along v)."""
        role = role if line else "texture"
        soften = 0.25 * (w1 - w0)
        sections = [(centre[0], centre[1], w0, radii[0] * 0.93, radii[1] * 0.93), (centre[0], centre[1], w0 + soften, radii[0], radii[1]), (centre[0], centre[1], w1 - soften, radii[0], radii[1]), (centre[0], centre[1], w1, radii[0] * 0.93, radii[1] * 0.93)]
        if views:
            self._loft(id, bone, sections, IDENT, swatch, tone, z, role, views)
        if solid:
            self.solids.append(soft(id, bone, material, swatch, sections, role=role, tone=tone, rot=IDENT))

    def flat(self, id, bone, points, swatch, tone, z, role="detail", filled=False, closed=False, views=ALL, curve=True, holes=()):
        """✏️ A stroke or a flat wash placed in the frame of its bone (u, v, w): the side elevation takes (u, v), front and plan the rest position in the world."""
        for view in views:
            rings = []
            for ring_ in (points, *holes):
                if view == E_: rings.append([(p[0], p[1]) for p in ring_])
                else:
                    carried = [self.world(bone, p) for p in ring_]
                    rings.append([(c[2], c[1]) for c in carried] if view == F_ else [(c[0], c[2]) for c in carried])
            shape = {"id": id, "bone": bone, "role": role, "z": zof(z, view), "filled": filled, "tone": tone, "swatch": swatch}
            if curve or holes:
                shape.update(kind="path", d="".join(spline(ring_, closed) if curve else "M" + "L".join(f"{n(x)},{n(y)}" for x, y in ring_) + ("Z" if closed else "") for ring_ in rings))
            else:
                shape.update(kind="poly", points=[[n(x), n(y)] for x, y in rings[0]], closed=closed)
            self.s._add(view, shape)

    def pencil(self, id, bone, points, z, views=ALL, material=None, radius=0.004):
        """✏️ A graphite stroke through points (u, v, w) of its bone; with a `material` it is a thin stroke of the model too."""
        self.flat(id, bone, points, "graphite", 0.35, z, views=views)
        if material:
            self.solids.append(stroke(id, bone, material, "graphite", points[0], points[-1], radius, radius, role="detail", tone=0.3))

    def add(self, *solids):
        """🧊 Solids that only the model has (rings, blobs)."""
        self.solids.extend(solids)

    def write(self, decisions, volume_decisions, notes):
        self.s.decisions, self.s.volume_decisions, self.s.notes = decisions, volume_decisions, notes
        self.s.body(self.solids)
        self.s.write()
