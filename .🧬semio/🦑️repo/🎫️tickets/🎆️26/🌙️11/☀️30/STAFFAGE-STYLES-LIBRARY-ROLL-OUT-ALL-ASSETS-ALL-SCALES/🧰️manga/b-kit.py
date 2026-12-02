"""🧰️ Frame helpers of worker manga-b for the sheets of `author.py`: one hand-typed part can stand in the drawing (as a `loft` shape, the projection of the part in all three views) and in the body (as the same loft solid).

A sheet loads it with `exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())`, then writes one `figure(k, scale)` and
`draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)`, `model = lambda m, scale: figure(Kit(SLUG, None, m), scale)`.
Nothing here invents geometry: every number is typed in the sheet, in grounded rest-pose metres (x ahead, y up, z left) or, for parts on a bone that
rests inclined (fingers, props), in the local frame of that bone (u along it, v its normal, w lateral). The kit only changes the frame and serialises.
"""
import json
import math
import os
import sys

_T2 = os.path.dirname(os.path.dirname(os.path.abspath(sys.argv[0])))
INKS = {"black": 0.04, "tone-dark": 0.5, "tone-light": 0.8, "white": 1.0}
_ALONG = {"y": ((1, 0, 0), (0, 0, 1), (0, -1, 0)), "x": ((0, 1, 0), (0, 0, 1), (1, 0, 0)), "z": ((1, 0, 0), (0, 1, 0), (0, 0, 1))}
_LIMB = ((0, 1, 0), (0, 0, 1), (1, 0, 0))


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _quat(m):
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]
    n = math.sqrt(sum(v * v for v in q))
    return [round(v / n, 5) for v in q]


def shade(sections, a, k, da=None):
    """🌗️ The shadow plane of a boxy loft typed in rest-pose metres: a smaller loft pushed to the corner away from the light (ahead and left), so one crisp corner band stands proud."""
    return [(s[0] + a * s[3], s[1], s[2] + (a if da is None else da) * s[4], s[3] * k, s[4] * k) for s in sections]


class Kit:
    """🖋️ The pen and the chisel of one figure at one scale: `a` is the drawing sheet (or None), `m` the body (or None)."""

    def __init__(self, slug, a, m):
        fact = json.load(open(os.path.join(_T2, "🗑️generated/manga/eval", slug + ".json")))
        self.a, self.m, self.frames = a, m, fact["frames"]
        self.lift = (a or m).lift

    def mat(self, material):
        if self.m:
            self.m.material = material

    def W(self, bone, p):
        """🌍️ A point of the local frame of a bone in grounded rest-pose metres."""
        f = self.frames[bone]
        o = [f["o"][0] + self.lift[0], f["o"][1] + self.lift[1], f["o"][2]]
        return tuple(o[i] + f["u"][i] * p[0] + f["v"][i] * p[1] + f["w"][i] * p[2] for i in range(3))

    def local(self, bone, p):
        f = self.frames[bone]
        d = (p[0] - f["o"][0] - self.lift[0], p[1] - f["o"][1] - self.lift[1], p[2] - f["o"][2])
        return [round(_dot(d, f[axis]), 5) for axis in "uvw"]

    def _views(self, z):
        if z is None or self.a is None:
            return []
        zs = z if isinstance(z, (tuple, list)) else (z, z, z)
        return [(view, value) for view, value in zip(("elevation", "front", "plan"), zs) if value is not None]

    def _shape(self, z, id, bone, swatch, role, region, sections):
        for view, value in self._views(z):
            if any(s["id"] == id for s in self.a.views[view]):
                raise SystemExit(f"duplicate shape id {id} in {view}")
            shape = {"kind": "loft", "id": id, "bone": bone, "role": role, "z": value, "filled": True, "tone": INKS[swatch], "swatch": swatch}
            if region:
                shape["region"] = region
            shape["sections"] = sections
            self.a.views[view].append(shape)

    def loft(self, id, bone, swatch, along, sections, e=3, z=None, role="body", region=None, d3=True, material=None):
        """🥖️ A boxy loft typed in rest-pose metres, sections `(x, y, z, r1, r2[, exponent])` as `Model.loft`; `z` is the paint order in the drawing (one number or elevation, front, plan; None leaves a view or the whole drawing out)."""
        if self.m and d3:
            self.m.loft(id, bone, swatch, along, sections, exponent=e, role=role, **({"material": material} if material else {}))
        if self.a:
            f = self.frames[bone]
            cols = _ALONG[along]
            rotation = _quat([[_dot(f[axis], cols[j]) for j in range(3)] for axis in "uvw"])
            self._shape(z, id, bone, swatch, role, region, [{"at": self.local(bone, s[:3]), "rx": s[3], "ry": s[4], "exponent": s[5] if len(s) > 5 else e, "rotation": rotation} for s in sections])

    def limb(self, id, bone, swatch, sections, e=3, z=None, role="body", region=None, d3=True, material=None, turn=True):
        """🦴️ A loft typed in the local frame of its bone, sections `(u, v, w, half v, half w[, exponent])`; `turn=False` lets the sections stand perpendicular to the path instead (`rx` then lies across the path towards u, or w when the path runs along u)."""
        if self.m and d3:
            f = self.frames[bone]
            world = _quat([[sum(f["uvw"[k]][i] * _LIMB[j][k] for k in range(3)) for j in range(3)] for i in range(3)]) if turn else None
            out = []
            for s in sections:
                section = {"at": list(self.W(bone, s[:3])), "rx": s[3], "ry": s[4], "exponent": s[5] if len(s) > 5 else e}
                if world:
                    section["rotation"] = world
                out.append(section)
            self.m.put(id, bone, swatch, "loft", {"sections": out, "capStart": True, "capEnd": True}, role=role, **({"material": material} if material else {}))
        if self.a:
            self._shape(z, id, bone, swatch, role, region, [{"at": list(s[:3]), "rx": s[3], "ry": s[4], "exponent": s[5] if len(s) > 5 else e, **({"rotation": [0.5, 0.5, 0.5, 0.5]} if turn else {})} for s in sections])

    def cone(self, id, bone, swatch, p0, p1, r0, r1=0.0, z=None, role="texture", local=False, d3=True, material=None):
        """📌️ A spike or a tapered pen stroke as a body: a capsule in the body, a round two-section loft in the drawing; typed in rest-pose metres, or in the frame of the bone with `local`."""
        w0, w1 = (self.W(bone, p0), self.W(bone, p1)) if local else (p0, p1)
        if self.m and d3:
            self.m.cap(id, bone, swatch, w0, w1, r0, r1, role=role, **({"material": material} if material else {}))
        if self.a:
            self._shape(z, id, bone, swatch, role, None, [{"at": self.local(bone, w0), "rx": max(r0, 0.0004), "ry": max(r0, 0.0004)}, {"at": self.local(bone, w1), "rx": max(r1, 0.0004), "ry": max(r1, 0.0004)}])

    def box(self, *args, **kw):
        return self.m.box(*args, **kw) if self.m else None

    def ball(self, *args, **kw):
        return self.m.ball(*args, **kw) if self.m else None

    def cap(self, *args, **kw):
        return self.m.cap(*args, **kw) if self.m else None

    def rev(self, *args, **kw):
        return self.m.rev(*args, **kw) if self.m else None

    def ext(self, *args, **kw):
        return self.m.ext(*args, **kw) if self.m else None

    def el(self, *args, **kw):
        if self.a:
            self.a.add("elevation", *args, **kw)

    def fr(self, *args, **kw):
        if self.a:
            self.a.add("front", *args, **kw)

    def pl(self, *args, **kw):
        if self.a:
            self.a.add("plan", *args, **kw)


def at(points, dx=0.0, dy=0.0):
    """📍️ Hand-typed points of a part drawn about its own origin (a head about the head joint), moved to where that joint rests; smooth flags are kept."""
    return [(p[0] + dx, p[1] + dy, *p[2:]) for p in points]


def grounded(sheet_or_model, ground):
    """🪜️ Lets a sheet type heights above the ground when the rig rests with its root at the origin: `ground` is the rest height of the root above the soles."""
    sheet_or_model.lift = [0, ground]
    return sheet_or_model
