"""☀ Authoritative generator of the used solar collector pallet: six flat-plate collectors 2.05 x 1.15 x 0.09 m standing on their long edge in a timber transport frame, four as a pack, two loose with their mounting rails, drawn in 2D and modelled in 3D by hand for each of the four scales and written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "used-solar-collector-pallet"
exec(open(os.path.join(HERE, "author-texts.py"), encoding="utf8").read())

BONES = {"frame": (0.0, 0.0, 0), "stack": (0.12, 0.10, 90), "collector-b": (0.52, 0.10, 90), "collector-a": (0.65, 0.10, 90)}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
COL_T, COL_H, COL_L = 0.09, 1.15, 2.05
Y0, Y1 = 0.10, 1.25
ZE = COL_L / 2
RHO_TIMBER = 450.0
M_COLLECTOR, M_RAIL, M_FASTENERS = 40.0, 1.0, 0.8


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


def local(bone, x, y):
    """🧭 A world point of the rest pose in the (u, v) frame of its bone: upright bones run up with v pointing back."""
    ox, oy, deg = BONES[bone]
    return (y - oy, -(x - ox)) if deg == 90 else (x - ox, y - oy)


class Part:
    """🧱 One physical part of one scale: its 3D solid in the bone frame and its filled shapes in the three views, from the same hand-chosen numbers."""

    def __init__(self, pid, bone, kind, geo, material, tone, region, role="body", views="efp", reps=1, step=0.0, hatch=None, filled=True, front_last=False, **extra):
        self.id, self.bone, self.kind, self.geo, self.material, self.tone, self.region, self.role = pid, bone, kind, geo, material, tone, region, role
        self.views, self.reps, self.step, self.hatch, self.filled, self.front_last, self.extra = views, reps, step, hatch or {}, filled, front_last, extra

    def box(self):
        """📦 World bounds of the first instance at rest."""
        g = self.geo
        if self.kind in ("box", "ring", "tube", "patch"):
            return g[0], g[1]
        if self.kind == "cylz":
            cx, cy, z0, z1, r = g
            return (cx - r, cy - r, z0), (cx + r, cy + r, z1)
        pts, z0, z1 = g
        return (min(p[0] for p in pts), min(p[1] for p in pts), z0), (max(p[0] for p in pts), max(p[1] for p in pts), z1)

    def solid(self):
        """🧊 The volume solid in the rest frame of the bone."""
        ox, oy, deg = BONES[self.bone]
        up = deg == 90
        (x0, y0, z0), (x1, y1, z1) = self.box()
        base = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        u0, v0 = local(self.bone, x0, y0)
        u1, v1 = local(self.bone, x1, y1)
        ua, ub, va, vb = min(u0, u1), max(u0, u1), min(v0, v1), max(v0, v1)
        if self.kind == "box":
            s = dict(base, kind="box", size=[r6(ub - ua), r6(vb - va), r6(z1 - z0)], transform={"translation": [r6((ua + ub) / 2), r6((va + vb) / 2), r6((z0 + z1) / 2)]})
            if "radius" in self.extra:
                s["cornerRadius"] = self.extra["radius"]
        elif self.kind == "cylz":
            cx, cy, _, _, r = self.geo
            cu, cv = local(self.bone, cx, cy)
            s = dict(base, kind="revolve", profile=[[0, 0], [0, r], [r6(z1 - z0), r], [r6(z1 - z0), 0]], axis=[0, 0, 1], origin=[r6(cu), r6(cv), r6(z0)])
        elif self.kind == "ring":
            f = self.geo[2]
            outer = [[r6(z0), r6(ua)], [r6(z1), r6(ua)], [r6(z1), r6(ub)], [r6(z0), r6(ub)]]
            hole = [[r6(z0 + f), r6(ua + f)], [r6(z0 + f), r6(ub - f)], [r6(z1 - f), r6(ub - f)], [r6(z1 - f), r6(ua + f)]]
            s = dict(base, kind="extrude", plane="zx", profile=outer, holes=[hole], **{"from": r6(va), "to": r6(vb)})
        elif self.kind == "tube":
            t = self.geo[2]
            outer = [[r6(va), r6(z0)], [r6(vb), r6(z0)], [r6(vb), r6(z1)], [r6(va), r6(z1)]]
            hole = [[r6(va + t), r6(z0 + t)], [r6(va + t), r6(z1 - t)], [r6(vb - t), r6(z1 - t)], [r6(vb - t), r6(z0 + t)]]
            s = dict(base, kind="extrude", plane="yz", profile=outer, holes=[hole], **{"from": r6(ua), "to": r6(ub)})
        elif self.kind == "prism":
            s = dict(base, kind="extrude", plane="xy", profile=[[r6(a), r6(b)] for a, b in (local(self.bone, *p) for p in self.geo[0])], **{"from": r6(z0), "to": r6(z1)})
        elif self.kind == "patch":
            pts = [(p[1], local(self.bone, x0, p[0])[0]) for p in self.extra["outline"]]
            s = dict(base, kind="extrude", plane="zx", profile=[[r6(a), r6(b)] for a, b in pts], **{"from": r6(va), "to": r6(vb)})
        if self.reps > 1:
            s["repeat"] = {"count": self.reps, "translation": [0, r6(-self.step), 0] if up else [r6(self.step), 0, 0]}
        for key in ("slender", "sheet", "texture", "envelope", "sectionFaces"):
            if key in self.extra:
                s[key] = self.extra[key]
        return s

    def shapes(self, view):
        """✏ The shapes of every instance in one viewpoint: upright bones state the side profile with a lateral sweep so the part reads right when the collector tilts."""
        if view[0] not in self.views:
            return []
        out = []
        up = BONES[self.bone][2] == 90
        instances = range(self.reps)
        if view == "front" and self.front_last:
            instances = [self.reps - 1]
        for k in instances:
            (x0, y0, z0), (x1, y1, z1) = self.box()
            x0, x1 = x0 + k * self.step, x1 + k * self.step
            x1 += self.extra.get("proud", 0)
            depth = {"elevation": 5 - z0, "front": 5 + x1, "plan": 5 + y1}[view] + (self.extra.get("lift", {}).get(view, 0))
            sid = self.id if self.reps == 1 else f"{self.id}-{k}"
            s = {"id": sid, "bone": self.bone, "role": self.role, "z": round(depth, 4), "filled": self.filled, "tone": self.tone, "material": self.material, "region": self.region}
            if view in self.hatch:
                s["hatch"] = self.hatch[view]
            if "merges" in self.extra:
                del s["region"]
                s["regions"] = self.extra["merges"]
            u0, v0 = local(self.bone, x0, y0)
            u1, v1 = local(self.bone, x1, y1)
            ua, ub, va, vb = min(u0, u1), max(u0, u1), min(v0, v1), max(v0, v1)
            side = dict(s, kind="rect", x=r6(ua), y=r6(va), w=r6(ub - ua), h=r6(vb - va))
            sweep = {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
            if self.kind == "patch":
                pts = [[r6(local(self.bone, x0, p[0])[0]), r6(p[1])] for p in self.extra["outline"]]
                out.append(dict(s, kind="poly", closed=True, points=pts, solid={"kind": "extruded", "sweep": "v", "z0": r6(va), "z1": r6(vb)}))
            elif view == "elevation":
                if self.kind == "cylz":
                    cu, cv = local(self.bone, self.geo[0] + k * self.step, self.geo[1])
                    out.append(dict(s, kind="ellipse", cx=r6(cu), cy=r6(cv), rx=self.geo[4], ry=self.geo[4]))
                elif self.kind == "prism":
                    out.append(dict(s, kind="poly", closed=True, points=[[r6(a), r6(b)] for a, b in (local(self.bone, *p) for p in self.geo[0])]))
                else:
                    out.append(side)
            elif self.kind == "ring" and self.extra.get("flat"):
                out.append(dict(side, solid=sweep))
            elif self.kind == "ring":
                f = self.geo[2]
                for name, (ya, yb, za, zb) in (("bottom", (y0, y0 + f, z0, z1)), ("top", (y1 - f, y1, z0, z1)), ("near", (y0, y1, z0, z0 + f)), ("far", (y0, y1, z1 - f, z1))):
                    out.append(dict(s, id=f"{sid}-{name}", kind="rect", x=r6(ya - BONES[self.bone][1]), y=r6(va), w=r6(yb - ya), h=r6(vb - va), solid={"kind": "extruded", "sweep": "w", "z0": r6(za), "z1": r6(zb)}))
            elif up:
                out.append(dict(side, solid=sweep))
            elif view == "front":
                out.append(dict(s, kind="rect", x=r6(z0), y=r6(y0), w=r6(z1 - z0), h=r6(y1 - y0)))
            else:
                out.append(dict(s, kind="rect", x=r6(x0), y=r6(z0), w=r6(x1 - x0), h=r6(z1 - z0)))
        return out


def timber(pid, lo, hi, tone, **kw):
    """🪵 A softwood member of the transport frame."""
    return Part(pid, "frame", "box", (lo, hi), "softwood", tone, "timber", **kw)


BEARERS_Z = (-0.85, 0.0, 0.85)
POSTS_X = (("back", 0.02, 0.08), ("front", 0.78, 0.84))
ENDS_Z = (("near", -1.13, -1.07), ("far", 1.07, 1.13))
ENDS_200 = (("near", -1.15, -1.07), ("far", 1.07, 1.15))
FENCE_X = (("back", 0.08, 0.12), ("front", 0.74, 0.78))
FENCE_Y = (0.78, 0.86)
BRACE = [(0.02, 0.14), (0.84, 0.94), (0.84, 1.04), (0.02, 0.24)]
LOOSE = (("collector-b", 0.52, "b"), ("collector-a", 0.65, "a"))
STUB_Y = (0.15, 1.20)
STUB_D = 0.045
RAIL_Z = (-0.60, 0.60)
FOG = [(0.135, -0.97), (0.135, 0.18), (0.21, 0.31), (0.33, 0.22), (0.43, -0.12), (0.52, -0.42), (0.50, -0.78), (0.40, -0.97)]


def frame_50():
    """🪚 The timber transport frame at 1:50: three bearers, two sole plates, four posts, two top rails, two fence rails and two diagonal brace boards, each its own squared timber."""
    P = []
    for k, z in enumerate(BEARERS_Z):
        P.append(timber(f"bearer-{k}", (0.0, 0.0, z - 0.05), (0.86, 0.10, z + 0.05), 0.5, radius=0.003, hatch={"front": "end-grain"}))
    for side, a, b in POSTS_X:
        P.append(timber(f"sole-{side}", (a, 0.10, -1.13), (b, 0.14, 1.13), 0.58, hatch={"elevation": "end-grain"}))
        for end, c, d in ENDS_Z:
            P.append(timber(f"post-{side}-{end}", (a, 0.14, c), (b, 1.04, d), 0.62, radius=0.003))
    for end, c, d in ENDS_Z:
        P.append(timber(f"top-rail-{end}", (0.02, 1.04, c), (0.84, 1.10, d), 0.66, radius=0.003, hatch={"front": "end-grain"}))
    for side, a, b in FENCE_X:
        P.append(timber(f"fence-{side}", (a, FENCE_Y[0], -1.13), (b, FENCE_Y[1], 1.13), 0.7, hatch={"elevation": "end-grain"}))
    P.append(Part("brace-near", "frame", "prism", (BRACE, -1.15, -1.13), "softwood", 0.74, "timber"))
    P.append(Part("brace-far", "frame", "prism", (BRACE, 1.13, 1.15), "softwood", 0.74, "timber"))
    return P


def collector_50(bone, xb, pid, region, reps=1):
    """🔆 One collector at 1:50 (or the pack of four: every frame ring a closed solid of its own, frame against frame, the parts inside as a repeat): the aluminium frame ring, the recessed back sheet, the absorber behind the glass, the solar glass under the frame lip and the four capped header stubs."""
    kw = dict(reps=reps, step=COL_T)
    reg = (lambda own: region or own)
    P = [Part(f"{pid}-frame" if reps == 1 else f"{pid}-frame-{k}", bone, "ring", ((xb + k * COL_T, Y0, -ZE), (xb + (k + 1) * COL_T, Y1, ZE), 0.025), "anodised-aluminium", 0.72, reg("casing"), views="efp" if k == reps - 1 else "ep")
         for k in range(reps)]
    P += [Part(f"{pid}-back-sheet", bone, "box", ((xb + 0.004, Y0 + 0.025, -1.0), (xb + 0.0045, Y1 - 0.025, 1.0)), "aluminium-sheet", 0.6, reg("back"), views="", sheet=True, **kw),
         Part(f"{pid}-absorber", bone, "box", ((xb + 0.0525, Y0 + 0.025, -1.0), (xb + 0.053, Y1 - 0.025, 1.0)), "selective-absorber", 0.12, reg("cover"), views="fp", front_last=True, sheet=True, **kw),
         Part(f"{pid}-glass", bone, "box", ((xb + 0.0828, Y0 + 0.025, -1.0), (xb + 0.086, Y1 - 0.025, 1.0)), "solar-glass", 0.3, reg("cover"), role="glazing", views="fp", filled=False, front_last=True, sheet=True, **kw)]
    for e, sgn in (("near", -1), ("far", 1)):
        for h, y in zip(("low", "high"), STUB_Y):
            za, zb, zc = sorted((sgn * ZE, sgn * (ZE + 0.02)))[0], sorted((sgn * ZE, sgn * (ZE + 0.02)))[1], sgn * (ZE + 0.035)
            P.append(Part(f"{pid}-stub-{h}-{e}", bone, "cylz", (xb + STUB_D, y, za, zb, 0.011), "copper", 0.4, reg("connections"), **kw))
            P.append(Part(f"{pid}-cap-{h}-{e}", bone, "cylz", (xb + STUB_D, y, min(sgn * (ZE + 0.02), zc), max(sgn * (ZE + 0.02), zc), 0.014), "copper", 0.32, reg("connections"), **kw))
    return P


def parts_50():
    """🗂 The hand-chosen part list of 1:50, smallest feature 7.5 mm: every timber, every collector with frame, sheets, glass and capped stubs, the four hollow mounting rails and the fogged patch."""
    P = frame_50()
    P += collector_50("stack", 0.12, "stack", "stack", reps=4)
    for bone, xb, n in LOOSE:
        P += collector_50(bone, xb, f"collector-{n}", None)
        for k, z in enumerate(RAIL_Z):
            P.append(Part(f"rail-{n}-{k}", bone, "tube", ((xb - 0.04, Y0 + 0.008, z - 0.02), (xb, Y1 - 0.008, z + 0.02), 0.003), "anodised-aluminium", 0.64, "rails"))
            for end, ya, yb in (("low", Y0, Y0 + 0.008), ("high", Y1 - 0.008, Y1)):
                P.append(Part(f"rail-cap-{n}-{k}-{end}", bone, "box", ((xb - 0.04, ya, z - 0.02), (xb, yb, z + 0.02)), "polyamide", 0.25, "rails"))
    P.append(Part("fog-patch", "collector-a", "patch", ((0.736, 0.135, -0.97), (0.7365, 0.52, 0.31)), "solar-glass", 0.8, "cover", role="texture", views="f", texture=True, lift={"front": 0.01}, outline=FOG))
    return P


def collector_100(bone, xb, pid, region, depth=COL_T):
    """🔅 One collector (or the pack as one block) at 1:100: the frame ring, a 15 mm back panel standing for sheet and insulation, and a 15 mm dark glazed face flush with the frame."""
    reg = (lambda own: region or own)
    return [Part(f"{pid}-frame", bone, "ring", ((xb, Y0, -ZE), (xb + depth, Y1, ZE), 0.025), "anodised-aluminium", 0.72, reg("casing")),
            Part(f"{pid}-back-panel", bone, "box", ((xb + 0.0075, Y0 + 0.025, -1.0), (xb + 0.0225, Y1 - 0.025, 1.0)), "aluminium-sheet", 0.6, reg("back"), views=""),
            Part(f"{pid}-glazed-face", bone, "box", ((xb + depth - 0.0225, Y0 + 0.025, -1.0), (xb + depth - 0.0075, Y1 - 0.025, 1.0)), "selective-absorber", 0.16, reg("cover"), views="fp")]


def parts_100():
    """🗂 The hand-chosen part list of 1:100, smallest feature 15 mm: the frame timbers without rounded edges, the pack of four as one block, each loose collector as ring, back panel and glazed face, one capped stub cylinder per connection."""
    P = []
    for k, z in enumerate(BEARERS_Z):
        P.append(timber(f"bearer-{k}", (0.0, 0.0, z - 0.05), (0.86, 0.10, z + 0.05), 0.5))
    for side, a, b in POSTS_X:
        P.append(timber(f"sole-{side}", (a, 0.10, -1.13), (b, 0.14, 1.13), 0.58))
        for end, c, d in ENDS_Z:
            P.append(timber(f"post-{side}-{end}", (a, 0.14, c), (b, 1.04, d), 0.62))
    for end, c, d in ENDS_Z:
        P.append(timber(f"top-rail-{end}", (0.02, 1.04, c), (0.84, 1.10, d), 0.66))
    for side, a, b in FENCE_X:
        P.append(timber(f"fence-{side}", (a, FENCE_Y[0], -1.13), (b, FENCE_Y[1], 1.13), 0.7))
    P.append(Part("brace-near", "frame", "prism", (BRACE, -1.15, -1.13), "softwood", 0.74, "timber"))
    P.append(Part("brace-far", "frame", "prism", (BRACE, 1.13, 1.15), "softwood", 0.74, "timber"))
    P += collector_100("stack", 0.12, "stack", "stack", depth=0.36)
    for e, za, zb in (("near", -1.06, -ZE), ("far", ZE, 1.06)):
        for h, y in zip(("low", "high"), STUB_Y):
            P.append(Part(f"stack-stub-{h}-{e}", "stack", "cylz", (0.12 + STUB_D, y, za, zb, 0.014), "copper", 0.36, "stack", reps=4, step=COL_T))
    for bone, xb, n in LOOSE:
        P += collector_100(bone, xb, f"collector-{n}", None)
        for e, za, zb in (("near", -1.06, -ZE), ("far", ZE, 1.06)):
            for h, y in zip(("low", "high"), STUB_Y):
                P.append(Part(f"collector-{n}-stub-{h}-{e}", bone, "cylz", (xb + STUB_D, y, za, zb, 0.014), "copper", 0.36, "connections"))
        for k, z in enumerate(RAIL_Z):
            P.append(Part(f"rail-{n}-{k}", bone, "box", ((xb - 0.04, Y0, z - 0.02), (xb, Y1, z + 0.02)), "anodised-aluminium", 0.64, "rails"))
    return P


def parts_200():
    """🗂 The hand-chosen part list of 1:200, smallest feature 30 mm: bearers, sole plates, posts, top rails and fence rails, the posts and top rails 80 mm wide so that they take in the 20 mm brace board and the frame keeps its 2.30 m, the pack and the two loose collectors as ring with a 30 mm lip, 30 mm back panel and 30 mm glazed face, solid rails and one 30 mm block per pair of stubs."""
    P = []
    for k, z in enumerate(BEARERS_Z):
        P.append(timber(f"bearer-{k}", (0.0, 0.0, z - 0.05), (0.86, 0.10, z + 0.05), 0.5))
    for side, a, b in POSTS_X:
        P.append(timber(f"sole-{side}", (a, 0.10, -1.15), (b, 0.14, 1.15), 0.58))
        for end, c, d in ENDS_200:
            P.append(timber(f"post-{side}-{end}", (a, 0.14, c), (b, 1.04, d), 0.62))
    for end, c, d in ENDS_200:
        P.append(timber(f"top-rail-{end}", (0.02, 1.04, c), (0.84, 1.10, d), 0.66))
    for side, a, b in FENCE_X:
        P.append(timber(f"fence-{side}", (a, FENCE_Y[0], -1.15), (b, FENCE_Y[1], 1.15), 0.7))
    for bone, xb, pid, depth, reg in (("stack", 0.12, "stack", 0.36, "stack"), ("collector-b", 0.52, "collector-b", COL_T, None), ("collector-a", 0.65, "collector-a", COL_T, None)):
        P.append(Part(f"{pid}-frame", bone, "ring", ((xb, Y0, -ZE), (xb + depth, Y1, ZE), 0.03), "anodised-aluminium", 0.72, reg or "casing", flat=True, **({} if reg else {"merges": ["casing", "cover", "back"]})))
        P.append(Part(f"{pid}-back-panel", bone, "box", ((xb, Y0 + 0.03, -0.995), (xb + 0.03, Y1 - 0.03, 0.995)), "aluminium-sheet", 0.6, reg or "back", views=""))
        P.append(Part(f"{pid}-glazed-face", bone, "box", ((xb + depth - 0.03, Y0 + 0.03, -0.995), (xb + depth, Y1 - 0.03, 0.995)), "selective-absorber", 0.16, reg or "cover", views="fp", lift={"front": 0.002}, **({} if reg else {"proud": 0.005})))
        for e, za, zb in (("near", -1.06, -ZE), ("far", ZE, 1.06)):
            for h, y in zip(("low", "high"), STUB_Y):
                P.append(Part(f"{pid}-stubs-{h}-{e}", bone, "box", ((xb + 0.03, y - 0.015, za), (xb + depth - 0.03, y + 0.015, zb)), "copper", 0.36, reg or "connections"))
    for bone, xb, n in LOOSE:
        for k, z in enumerate(RAIL_Z):
            P.append(Part(f"rail-{n}-{k}", bone, "box", ((xb - 0.04, Y0, z - 0.02), (xb, Y1, z + 0.02)), "anodised-aluminium", 0.64, "rails"))
    return P


ALL_LOOSE = ["casing", "cover", "back", "connections", "rails"]
END_FRAME = [(0.02, 0.10), (0.095, 0.10), (0.095, 1.025), (0.765, 1.025), (0.765, 0.10), (0.84, 0.10), (0.84, 1.10), (0.02, 1.10)]


def parts_500():
    """🗂 The hand-chosen part list of 1:500, smallest feature 75 mm: one plinth, two end frames as inverted U plates, two fence rails widened to 75 mm, the pack as one block and each loose collector with its rails as one dark 130 mm slab."""
    return [
        timber("plinth", (0.0, 0.0, -1.15), (0.86, 0.10, 1.15), 0.5),
        Part("end-frame-near", "frame", "prism", (END_FRAME, -1.15, -1.06), "softwood", 0.62, "timber"),
        Part("end-frame-far", "frame", "prism", (END_FRAME, 1.06, 1.15), "softwood", 0.62, "timber"),
        timber("fence-back", (0.045, FENCE_Y[0], -1.06), (0.12, FENCE_Y[1], 1.06), 0.7),
        timber("fence-front", (0.74, FENCE_Y[0], -1.06), (0.815, FENCE_Y[1], 1.06), 0.7),
        Part("stack-block", "stack", "box", ((0.12, Y0, -1.06), (0.48, Y1, 1.06)), "anodised-aluminium", 0.72, "stack"),
        Part("collector-b-slab", "collector-b", "box", ((0.48, Y0, -1.06), (0.61, Y1, 1.06)), "selective-absorber", 0.3, "casing", merges=ALL_LOOSE),
        Part("collector-a-slab", "collector-a", "box", ((0.61, Y0, -1.06), (0.74, Y1, 1.06)), "selective-absorber", 0.2, "casing", merges=ALL_LOOSE),
    ]


PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}


def stroke(sid, bone, pts, region, role="detail", tone=0.25, z=9.0):
    """🖋 An open detail or texture stroke."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "closed": False, "points": [[r6(a), r6(b)] for a, b in pts], "region": region}


def swept(sid, bone, x0, x1, y0, y1, z0, z1, region, material, role, tone, z):
    """🧵 A thin filled mark on an upright bone, stated as its side profile with a lateral sweep."""
    ua, va = local(bone, x1, y0)
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "material": material, "region": region, "kind": "rect", "x": r6(ua), "y": r6(va), "w": r6(y1 - y0), "h": r6(x1 - x0),
            "solid": {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}}


def edge_strip(sid, bone, xa, xb, region, material, tone):
    """📏 The glazing lip or the back groove of the frame profile on the short side of a loose collector, the strip of the side elevation that stands for the cover or the back."""
    u0, v0 = local(bone, xb, Y0 + 0.004)
    return {"id": sid, "bone": bone, "role": "detail", "z": 6.02, "filled": True, "tone": tone, "material": material, "region": region, "kind": "rect", "x": r6(u0), "y": r6(v0), "w": r6(Y1 - Y0 - 0.008), "h": r6(xb - xa)}


def details_50():
    """🖋 The marks of use and make at 1:50: risers and headers of the harp absorbers behind the glass, the dirt band along the lower glass edge, the blank type plates, grain of the timbers and the joints of the pack."""
    e, f, p = [], [], []
    for bone, xb, n in LOOSE:
        for k in range(19):
            z = -0.9 + k * 0.1
            f.append(swept(f"riser-{n}-{k}", bone, xb + 0.053, xb + 0.057, Y0 + 0.06, Y1 - 0.06, z - 0.004, z + 0.004, "cover", "copper", "texture", 0.3, 5.057 + xb))
        for h, y in zip(("low", "high"), STUB_Y):
            f.append(swept(f"header-{n}-{h}", bone, xb + 0.053, xb + 0.057, y - 0.011, y + 0.011, -0.99, 0.99, "cover", "copper", "texture", 0.3, 5.0575 + xb))
        f.append(swept(f"dirt-band-{n}", bone, xb + 0.086, xb + 0.0865, Y0 + 0.025, Y0 + 0.065, -1.0, 1.0, "cover", "solar-glass", "texture", 0.55, 5.0985 + xb))
        e.append(edge_strip(f"cover-edge-{n}", bone, xb + 0.075, xb + COL_T, "cover", "anodised-aluminium", 0.5))
        e.append(edge_strip(f"back-edge-{n}", bone, xb, xb + 0.012, "back", "aluminium-sheet", 0.62))
        u0, v0 = local(bone, xb + 0.075, 0.62)
        e.append({"id": f"type-plate-{n}", "bone": bone, "role": "texture", "z": 6.03, "filled": True, "tone": 0.92, "material": "anodised-aluminium", "region": "casing", "kind": "rect", "x": r6(u0), "y": r6(v0), "w": 0.09, "h": 0.06})
        e.append(stroke(f"type-plate-line-{n}", bone, [local(bone, xb + 0.03, 0.665), local(bone, xb + 0.06, 0.665)], "casing", role="texture", z=6.04))
        e.append(stroke(f"gasket-{n}", bone, [local(bone, xb + 0.0828, Y0 + 0.004), local(bone, xb + 0.0828, Y1 - 0.004)], "casing", z=6.03))
    for k in range(4):
        x = 0.12 + k * COL_T
        e.append(stroke(f"stack-gasket-{k}", "stack", [local("stack", x + 0.0828, Y0 + 0.004), local("stack", x + 0.0828, Y1 - 0.004)], "stack", z=6.03))
    for side, a, b in POSTS_X:
        e.append(stroke(f"post-grain-{side}", "frame", [(a + 0.02, 0.2), (a + 0.024, 0.62), (a + 0.018, 1.0)], "timber", role="texture", z=6.2))
        f.append(stroke(f"post-grain-front-{side}", "frame", [(1.09, 0.2), (1.094, 0.6), (1.088, 1.0)], "timber", role="texture", z=5.9))
    e.append(stroke("brace-grain", "frame", [(0.08, 0.25), (0.78, 0.93)], "timber", role="texture", z=6.2))
    e.append(stroke("bearer-grain", "frame", [(0.03, 0.045), (0.45, 0.055), (0.83, 0.047)], "timber", role="texture", z=6.2))
    for k, (x, y) in enumerate(((0.05, 0.19), (0.05, 0.22), (0.81, 0.96), (0.81, 0.99))):
        e.append({"id": f"brace-nail-{k}", "bone": "frame", "role": "texture", "z": 6.21, "filled": True, "tone": 0.2, "material": "softwood", "region": "timber", "kind": "ellipse", "cx": x, "cy": y, "rx": 0.004, "ry": 0.004})
    f.append(stroke("fence-grain", "frame", [(-1.1, 0.815), (-0.2, 0.825), (0.6, 0.812), (1.1, 0.82)], "timber", role="texture", z=5.9))
    for end, c, d in ENDS_Z:
        p.append(stroke(f"top-rail-grain-{end}", "frame", [(0.05, (c + d) / 2 - 0.008), (0.8, (c + d) / 2 + 0.008)], "timber", role="texture", z=6.2))
    return e, f, p


def details_100():
    """🖋 The marks at 1:100: the three joints of the pack, the header line behind each glass and the fogged patch as one light field."""
    e, f, p = [], [], []
    for k in range(1, 4):
        x = 0.12 + k * COL_T
        e.append(stroke(f"stack-joint-{k}", "stack", [local("stack", x, Y0), local("stack", x, Y1)], "stack", z=6.03))
        p.append(stroke(f"stack-joint-plan-{k}", "stack", [(x, -ZE), (x, ZE)], "stack", z=6.3))
    for bone, xb, n in LOOSE:
        e.append(edge_strip(f"cover-edge-{n}", bone, xb + 0.07, xb + COL_T, "cover", "anodised-aluminium", 0.5))
        e.append(edge_strip(f"back-edge-{n}", bone, xb, xb + 0.02, "back", "aluminium-sheet", 0.62))
    fog = [(0.135, -0.97), (0.135, 0.15), (0.24, 0.30), (0.42, -0.10), (0.51, -0.60), (0.40, -0.97)]
    ua, va = local("collector-a", 0.733, Y0)
    f.append({"id": "fog-field", "bone": "collector-a", "role": "detail", "z": 6.5, "filled": True, "tone": 0.8, "material": "solar-glass", "region": "cover", "kind": "poly", "closed": True,
              "points": [[r6(y - Y0), r6(z)] for y, z in fog], "solid": {"kind": "extruded", "sweep": "v", "z0": r6(va), "z1": r6(va + 0.0005)}})
    return e, f, p


def details_200():
    """🖋 The marks at 1:200: the middle joint of the pack in side elevation and plan and the fence rail edge across the glazed face."""
    e = [stroke("stack-joint-mid", "stack", [local("stack", 0.30, Y0), local("stack", 0.30, Y1)], "stack", z=6.03)]
    p = [stroke("stack-joint-plan-mid", "stack", [(0.30, -ZE), (0.30, ZE)], "stack", z=6.3)]
    return e, [], p


def representation(scale):
    """🖨 The authored representation of one scale: the shapes of its own part list, its own marks, pens, hatches and decisions."""
    geo = {"elevation": [], "front": [], "plan": []}
    for part in PARTS[scale]():
        for view in geo:
            geo[view] += part.shapes(view)
    e, f, p = {50: details_50, 100: details_100, 200: details_200}.get(scale, lambda: ([], [], []))()
    geo["elevation"] += e
    geo["front"] += f
    geo["plan"] += p
    pens = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
            100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
            200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25},
            500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}[scale]
    hatches = [{"id": "end-grain", "title": T("Sawn end grain of the squared softwood", "Gesägtes Hirnholz der Nadelholz-Kanthölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}] if scale == 50 else []
    rng = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": rng[0], "maxDenominator": rng[1]}, "pens": pens, "hatches": hatches, "geometry": geo, "decisions": DECISIONS_2D[scale]}


def own(sid, bone, kind_geo, material, tone, **labels):
    """🧩 A solid that only the thermal or the structure list has, from the same constructors as the body."""
    kind, geo = kind_geo
    extra = {k: labels.pop(k) for k in ("sheet", "slender", "reps", "step", "sectionFaces") if k in labels}
    s = Part(sid, bone, kind, geo, material, tone, None, role="detail", **extra).solid()
    s.update(labels)
    return s


def thermal_list(scale, parts):
    """🌡 The thermal list of one scale: every region by its body solids, at 1:50 the nested layers of cover and back, at 1:500 a ring, a glass sheet and a back sheet of the true collector inside each merged slab."""
    out = []
    for part in parts:
        if part.extra.get("texture"):
            continue
        entry = {"id": f"th-{part.id}", "of": part.id, "region": part.region}
        if scale == 50 and part.bone != "stack":
            for suffix, layer in (("-back-sheet", "sheet"), ("-absorber", "absorber"), ("-glass", "glass")):
                if part.id.endswith(suffix):
                    entry["layer"] = layer
        if scale == 500 and part.bone != "stack" and part.bone != "frame":
            continue
        if scale == 50 and (part.id.startswith("rail-") or part.bone == "stack" and (part.id.startswith("stack-frame-") or part.id.endswith(("-back-sheet", "-absorber", "-glass")))):
            continue
        out.append(entry)
    if scale == 50:
        out.append(own("th-stack-block", "stack", ("box", ((0.12, Y0, -ZE), (0.48, Y1, ZE))), "anodised-aluminium", 0.72, region="stack"))
        for bone, xb, n in LOOSE:
            for k, z in enumerate(RAIL_Z):
                out.append(own(f"th-rail-{n}-{k}", bone, ("box", ((xb - 0.04, Y0, z - 0.02), (xb, Y1, z + 0.02))), "anodised-aluminium", 0.64, region="rails"))
    for bone, xb, n in LOOSE:
        if scale == 50:
            out.append(own(f"th-collector-{n}-insulation", bone, ("box", ((xb + 0.0045, Y0 + 0.025, -1.0), (xb + 0.0525, Y1 - 0.025, 1.0))), "mineral-wool", 0.8, region="back", layer="insulation"))
            out.append(own(f"th-collector-{n}-air-gap", bone, ("box", ((xb + 0.053, Y0 + 0.025, -1.0), (xb + 0.0828, Y1 - 0.025, 1.0))), "solar-glass", 0.9, region="cover", layer="air-gap"))
        if scale == 500:
            out.append(own(f"th-collector-{n}-casing", bone, ("ring", ((xb, Y0, -ZE), (xb + COL_T, Y1, ZE), 0.075)), "anodised-aluminium", 0.72, region="casing"))
            out.append(own(f"th-collector-{n}-cover", bone, ("box", ((xb + COL_T - 0.0032, Y0 + 0.075, -0.95), (xb + COL_T, Y1 - 0.075, 0.95))), "solar-glass", 0.3, region="cover", sheet=True))
            out.append(own(f"th-collector-{n}-back", bone, ("box", ((xb, Y0 + 0.075, -0.95), (xb + 0.0005, Y1 - 0.075, 0.95))), "aluminium-sheet", 0.6, region="back", sheet=True))
            out.append(own(f"th-collector-{n}-connections", bone, ("box", ((xb + 0.0075, Y1 - 0.15, ZE - 0.075), (xb + 0.0825, Y1 - 0.075, ZE))), "copper", 0.36, region="connections"))
            for k, z in enumerate(RAIL_Z):
                out.append(own(f"th-rail-{n}-{k}", bone, ("box", ((xb - 0.04, Y0, z - 0.02), (xb, Y1, z + 0.02))), "anodised-aluminium", 0.64, region="rails", slender=True))
    return out


def structure_list(scale, parts):
    """🏗 The structural idealisation of one scale: the timbers as the frame member, the aluminium frame rings of the pack and of the loose collectors and their rails as members, bearing pads on the three bearers as joints, and the centres of mass."""
    out = []
    ft = FEATURE[scale]
    face = {50: 0.025, 100: 0.03, 200: 0.035, 500: 0.075}[scale]
    for part in parts:
        if part.bone == "frame":
            out.append({"id": f"member-{part.id}", "of": part.id, "member": "frame", "part": "member"})
        elif part.id.startswith("rail-"):
            out.append({"id": f"member-{part.id}", "of": part.id, "member": part.bone, "part": "member"})
    out.append(own("member-stack", "stack", ("ring", ((0.12, Y0, -ZE), (0.48, Y1, ZE), face)), "anodised-aluminium", 0.3, member="stack", part="member"))
    out.append(own("joint-stack-bearer", "stack", ("box", ((0.12, Y0 - ft / 2, -0.90), (0.48, Y0 + ft / 2, -0.80))), "softwood", 0.5, member="stack", part="joint", reps=1))
    for k, z in enumerate(BEARERS_Z[1:]):
        out.append(own(f"joint-stack-bearer-{k + 1}", "stack", ("box", ((0.12, Y0 - ft / 2, z - 0.05), (0.48, Y0 + ft / 2, z + 0.05))), "softwood", 0.5, member="stack", part="joint"))
    for bone, xb, n in LOOSE:
        out.append(own(f"member-collector-{n}", bone, ("ring", ((xb, Y0, -ZE), (xb + COL_T, Y1, ZE), face)), "anodised-aluminium", 0.3, member=bone, part="member"))
        if scale == 500:
            for k, z in enumerate(RAIL_Z):
                out.append(own(f"member-rail-{n}-{k}", bone, ("box", ((xb - 0.04, Y0, z - 0.02), (xb, Y1, z + 0.02))), "anodised-aluminium", 0.3, member=bone, part="member", slender=True))
        for k, z in enumerate(BEARERS_Z):
            out.append(own(f"joint-collector-{n}-bearer-{k}", bone, ("box", ((xb, Y0 - ft / 2, z - 0.05), (xb + COL_T, Y0 + ft / 2, z + 0.05))), "softwood", 0.5, member=bone, part="joint"))
    mr = max(0.03, ft)
    marks = [("mass-frame", "frame", (COM_FRAME[0], COM_FRAME[1]), "softwood"), ("mass-stack", "stack", (0.30, 0.675), "anodised-aluminium"),
             ("mass-collector-b", "collector-b", (0.52 + 0.043, 0.675), "anodised-aluminium"), ("mass-collector-a", "collector-a", (0.65 + 0.043, 0.675), "anodised-aluminium")]
    for mid, bone, (x, y), material in marks:
        u, v = local(bone, x, y)
        out.append({"id": mid, "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [r6(u), r6(v), 0]}, "member": bone, "part": "mass"})
    return out


def volume(scale):
    """🧊 The authored volume of one scale: body, thermal and structure lists and the decisions."""
    parts = PARTS[scale]()
    return {"status": "authored", "denominator": scale, "body": [p.solid() for p in parts], "thermal": thermal_list(scale, parts), "structure": structure_list(scale, parts), "decisions": DECISIONS_3D[scale]}


def frame_mass():
    """⚖ Mass and centre of the timber frame from its 1:50 sections and the density of C24 softwood."""
    m = mx = my = 0.0
    for part in frame_50():
        (x0, y0, z0), (x1, y1, z1) = part.box()
        v = (x1 - x0) * (y1 - y0) * (z1 - z0)
        if part.kind == "prism":
            pts = part.geo[0]
            v = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1]))) / 2 * (z1 - z0)
        m, mx, my = m + v * RHO_TIMBER, mx + v * RHO_TIMBER * (x0 + x1) / 2, my + v * RHO_TIMBER * (y0 + y1) / 2
    return m + M_FASTENERS, mx / m, my / m


M_FRAME, *COM_FRAME = frame_mass()
M_LOOSE = M_COLLECTOR + 2 * M_RAIL
M_STACK = 4 * M_COLLECTOR
M_TOTAL = M_FRAME + M_STACK + 2 * M_LOOSE
S = math.sqrt(0.5)
ROOF = {"collector-a": (2.25, 2.40), "collector-b": (2.25 + 0.13 - 1.17 * S, 2.40 + 1.17 * S)}


def binding(pose):
    """🌬 The region binding of a pose: shaded under the canopy of the yard when stored or lifted, the glass in full sun on the roof at noon, nothing sunlit at dawn."""
    sun = pose == "reinstalled"
    roof = pose.startswith("reinstalled")
    return {
        "cover": {"exposedFraction": 1, "sunlitFraction": 1 if sun else 0},
        "back": {"exposedFraction": 1, "sunlitFraction": 0},
        "casing": {"exposedFraction": 0.97, "sunlitFraction": 0.5 if sun else 0, "contact": {"fraction": 0.03, "tempC": 20}},
        "connections": {"exposedFraction": 1, "sunlitFraction": 0.5 if sun else 0},
        "rails": {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 25 if roof else 20}},
        "stack": {"exposedFraction": 0.95, "sunlitFraction": 0, "contact": {"fraction": 0.05, "tempC": 20}},
        "timber": {"exposedFraction": 0.92, "sunlitFraction": 0, "contact": {"fraction": 0.08, "tempC": 18}},
    }


def document():
    """📄 The whole asset document."""
    def chain(n, x, title_en, title_de):
        return [
            {"id": f"carrier-{n}", "parent": "floor", "title": T(f"Way of collector {n.upper()} across the yard to the roof (massless)", f"Weg des Kollektors {n.upper()} über den Hof zum Dach (masselos)"),
             "x": x, "y": Y0, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3}},
            {"id": f"lift-{n}", "parent": f"carrier-{n}", "title": T(f"Lift of collector {n.upper()} (massless)", f"Hub des Kollektors {n.upper()} (masselos)"),
             "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4}},
            {"id": f"collector-{n}", "parent": f"lift-{n}", "title": T(title_en, title_de), "x": 0, "y": 0, "angleDeg": 90, "lengthM": COL_H, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 45},
             "mass": {"kg": M_LOOSE, "comX": 0.575, "comY": -0.043, "distribution": "uniform", "source": "authored-estimate", "reference": "collector-data-sheets"},
             "section": {"areaM2": 0.00055, "secondMomentM4": 3.7e-7, "extremeFibreM": 0.045, "material": "anodised-aluminium", "title": T("Two aluminium frame profiles 90 mm deep, wall 1.5 mm", "Zwei Aluminium-Rahmenprofile 90 mm tief, Wand 1,5 mm")}},
        ]
    rig = {"kind": "mechanical", "root": "floor", "bones": [
        {"id": "floor", "parent": None, "title": T("Yard floor (massless, fixed root)", "Hofboden (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "fixed"}},
        {"id": "frame", "parent": "floor", "title": T("Timber transport frame of squared softwood: three bearers, two sole plates, four posts, two top rails, two fence rails and two braces (stays behind)", "Transportgestell aus Nadelholz-Kanthölzern: drei Lagerhölzer, zwei Schwellen, vier Pfosten, zwei Riegel, zwei Längsholme und zwei Streben (bleibt stehen)"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.86, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_FRAME), "comX": r6(COM_FRAME[0]), "comY": r6(COM_FRAME[1]), "distribution": "uniform", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": 0.03, "secondMomentM4": 2.5e-5, "extremeFibreM": 0.05, "material": "softwood", "title": T("Three bearers 100 x 100 mm", "Drei Lagerhölzer 100 x 100 mm")}},
        {"id": "stack", "parent": "frame", "title": T("Pack of four collectors standing on their long edge, frame against frame (stays behind)", "Paket aus vier Kollektoren hochkant auf der Längskante, Rahmen an Rahmen (bleibt stehen)"),
         "x": 0.12, "y": Y0, "angleDeg": 90, "lengthM": COL_H, "joint": {"type": "fixed"},
         "mass": {"kg": M_STACK, "comX": 0.575, "comY": -0.18, "distribution": "uniform", "source": "authored-estimate", "reference": "collector-data-sheets"},
         "section": {"areaM2": 0.0022, "secondMomentM4": 1.48e-6, "extremeFibreM": 0.045, "material": "anodised-aluminium", "title": T("Eight aluminium frame profiles 90 mm deep, wall 1.5 mm", "Acht Aluminium-Rahmenprofile 90 mm tief, Wand 1,5 mm")}},
    ] + chain("b", 0.52, "Loose collector B with its two mounting rails clipped to the back (reinstalled above A)", "Loser Kollektor B mit seinen zwei hinten angeklemmten Montageschienen (oberhalb von A wieder eingebaut)")
      + chain("a", 0.65, "Loose collector A with the fogged pane and its two mounting rails (lifted by two people, reinstalled at the eaves)", "Loser Kollektor A mit der beschlagenen Scheibe und seinen zwei Montageschienen (von zwei Personen gehoben, an der Traufe wieder eingebaut)")}
    anchors = []
    for k, (x, z) in enumerate(((0.05, -0.85), (0.05, 0.85), (0.81, -0.85), (0.81, 0.85))):
        anchors.append({"id": f"ground-{k}", "bone": "frame", "x": x, "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.10, "frictionCoefficient": 0.5,
                        "title": T(f"{'Back' if x < 0.4 else 'Front'} end of the {'near' if z < 0 else 'far'} bearer on the yard floor", f"{'Hinteres' if x < 0.4 else 'Vorderes'} Ende des {'vorderen' if z < 0 else 'hinteren'} Lagerholzes auf dem Hofboden")})
    for k, z in enumerate((-ZE, ZE)):
        anchors.append({"id": f"grip-{k}", "bone": "collector-a", "x": 0.25, "y": -0.045, "z": z, "kind": "support", "support": "pin",
                        "title": T(f"Hands of the {'near' if k == 0 else 'far'} carrier at the short side of collector A", f"Hände des {'vorderen' if k == 0 else 'hinteren'} Trägers an der Schmalseite des Kollektors A")})
    for n in "ab":
        for k, z in enumerate(RAIL_Z):
            anchors.append({"id": f"hook-{n}-{k}", "bone": f"collector-{n}", "x": 0.575, "y": 0.04, "z": z, "kind": "support", "support": "pin",
                            "title": T(f"Roof hooks under the {'near' if k == 0 else 'far'} rail of collector {n.upper()}", f"Dachhaken unter der {'vorderen' if k == 0 else 'hinteren'} Schiene des Kollektors {n.upper()}")})
    ground = [f"ground-{k}" for k in range(4)]
    hooks = [f"hook-{n}-{k}" for n in "ab" for k in range(2)]
    fluid = [{"id": f"fluid-{n}", "kind": "carried", "title": T(f"Heat-transfer fluid 0.95 l in collector {n.upper()}", f"Wärmeträger 0,95 l im Kollektor {n.upper()}"), "bone": f"collector-{n}", "x": 0.575, "y": -0.04, "fxN": 0, "fyN": -9.6, "source": "authored-estimate", "reference": "collector-data-sheets"} for n in "ab"]
    wind = [{"id": f"wind-{n}", "kind": "wind", "title": T(f"Wind pressure 0.5 kN/m2 on the 2.36 m2 of collector {n.upper()}, normal to the glass", f"Winddruck 0,5 kN/m2 auf die 2,36 m2 des Kollektors {n.upper()}, senkrecht zum Glas"), "bone": f"collector-{n}", "x": 0.575, "y": -0.09, "fxN": -834, "fyN": -834, "source": "authored-estimate", "reference": "en-1991-1-4"} for n in "ab"]
    rein = {}
    for n, x in (("a", 0.65), ("b", 0.52)):
        rx, ry = ROOF[f"collector-{n}"]
        rein[f"carrier-{n}"] = {"dx": r6(rx - 0)}
        rein[f"lift-{n}"] = {"dy": r6(ry)}
        rein[f"collector-{n}"] = {"angleDeg": 45}
    off, rated = {"solar-circuit": 0}, {"solar-circuit": 1}
    poses = [
        {"id": "stored", "title": T("Stored in the transport frame", "Im Transportgestell gelagert"), "description": POSE_TEXT["stored"], "bones": {}, "ground": "authored", "contacts": ground,
         "thermal": {"operating": off, "regions": binding("stored"), "emitters": {}}, "loads": []},
        {"id": "lifted", "title": T("Collector A lifted out by two people", "Kollektor A von zwei Personen herausgehoben"), "description": POSE_TEXT["lifted"], "bones": {"lift-a": {"dy": 0.80}}, "ground": "authored", "contacts": ground + ["grip-0", "grip-1"],
         "thermal": {"operating": off, "regions": binding("lifted"), "emitters": {}}, "loads": []},
        {"id": "reinstalled", "title": T("Two collectors reinstalled at 45 degrees, in the noon sun", "Zwei Kollektoren unter 45 Grad wieder eingebaut, in der Mittagssonne"), "description": POSE_TEXT["reinstalled"], "bones": rein, "ground": "authored", "contacts": ground + hooks,
         "thermal": {"operating": rated, "regions": binding("reinstalled"), "emitters": {}}, "loads": fluid + wind},
        {"id": "reinstalled-dawn", "title": T("Two collectors reinstalled, at dawn", "Zwei Kollektoren wieder eingebaut, in der Morgendämmerung"), "description": POSE_TEXT["reinstalled-dawn"], "bones": rein, "ground": "authored", "contacts": ground + hooks,
         "thermal": {"operating": off, "regions": binding("reinstalled-dawn"), "emitters": {}}, "loads": fluid},
    ]
    clips = [
        {"id": "lift", "title": T("Lift collector A out of the frame", "Kollektor A aus dem Gestell heben"), "description": CLIP_TEXT["lift"], "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in ground] + [{"anchor": "grip-0", "fromS": 2, "toS": 10}, {"anchor": "grip-1", "fromS": 2, "toS": 10}],
         "phases": [{"id": "grip", "fromS": 0, "toS": 2, "title": T("Taking hold", "Anfassen")}, {"id": "lift", "fromS": 2, "toS": 8, "title": T("Lifting", "Heben")}, {"id": "hold", "fromS": 8, "toS": 10, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.1, "kind": "contact-off", "title": T("Collector A leaves the bearers", "Kollektor A verlässt die Lagerhölzer"), "target": "collector-a"}], "tracks": []},
        {"id": "sun-up", "title": T("Heating up in the morning sun", "Aufheizen in der Morgensonne"), "description": CLIP_TEXT["sun-up"], "durationS": 3600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-dawn", "ease": "step"}, {"t": 300, "pose": "reinstalled", "ease": "step"}, {"t": 3600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 3600} for a in ground + hooks],
         "phases": [{"id": "dawn", "fromS": 0, "toS": 300, "title": T("Dawn", "Dämmerung")}, {"id": "warm-up", "fromS": 300, "toS": 2700, "title": T("Warming up", "Aufheizen")}, {"id": "rated", "fromS": 2700, "toS": 3600, "title": T("Rated flow 65/50 degC", "Nennbetrieb 65/50 °C")}],
         "events": [{"t": 300, "kind": "operating", "title": T("Sun reaches the glass, the pump starts", "Sonne erreicht das Glas, die Pumpe läuft an"), "target": "solar-circuit"}, {"t": 2700, "kind": "operating", "title": T("Collector outlet reaches 65 degC", "Kollektoraustritt erreicht 65 °C"), "target": "solar-circuit"}],
         "tracks": [{"target": "operating:solar-circuit", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 300, "v": 0}, {"t": 2700, "v": 1}, {"t": 3600, "v": 1}]}]},
    ]
    tags_known = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf8"))
    tags = [{"id": t, "title": tags_known.get(t) or NEW_TAGS[t]} for t in TAGS]
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Solar Thermal Collector Pallet", "Palette gebrauchter Solarkollektoren"), "summary": SUMMARY, "tags": tags, "provenance": PROVENANCE,
        "dimensions": {"heightM": 1.25, "widthM": 0.86, "depthM": 2.30, "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": rig,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "anchors": anchors,
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": structure_model(M_FRAME, M_TOTAL),
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    for s in (50, 100, 200, 500):
        v = doc["asset"]["volumes"][str(s)]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])}")
    print(f"[DEBUG] frame {M_FRAME:.2f} kg com {COM_FRAME}; stack {M_STACK}; loose {M_LOOSE}; total {M_TOTAL:.2f} kg")
