"""🌬️ Author script of the used hall unit heater: states every hand-chosen number and writes `🔣️.json` next to it.

World frame of the staffage (x ahead = the louvre face, y up, z left), stored pose = rest pose with every bone at angle 0, so a
bone-local point is the world point minus the bone origin. Every scale has its own parts function; a part states its solid and
the shapes it casts in the three views, so drawing and model are written from the same hand-chosen numbers.

@see ../../brief.md
@see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))

FY = 0.504
PIVOT_X = 0.300
LOUVRE_Y = [0.279 + 0.09 * k for k in range(6)]
BONES = {"yard": (0.0, 0.0, 0.0), "pallet": (-0.40, 0.0, 0.0), "unit": (-0.037, 0.194, 0.0), "bracket": (-0.395, 0.144, 0.0), "fan": (-0.045, FY, 0.0)}
for _k, _y in enumerate(LOUVRE_Y):
    BONES[f"louvre-{_k + 1}"] = (PIVOT_X, _y, 0.0)
BOTTOM_X = [(-0.40, -0.30), (-0.0725, 0.0725), (0.30, 0.40)]
ROWS_Z = [(-0.60, -0.455), (-0.0725, 0.0725), (0.455, 0.60)]
TOP_X = [(-0.40, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.40)]
BATTEN_Z = [(-0.27, -0.19), (0.19, 0.27)]
GX0, GR0, GX1, GR1 = -0.042, 0.25, -0.146, 0.072
SPOKE_T = [math.radians(22.5 + 45 * k) for k in range(8)]


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """🎯️ Rounds a number to micrometres for the document."""
    return round(v + 0.0, 6)


def loc(bone, x, y, z):
    """📍️ The bone-local point of a world point at rest."""
    o = BONES[bone]
    return [r6(x - o[0]), r6(y - o[1]), r6(z - o[2])]


def guard_r(x):
    """🧺️ The radius of the guard cone at the world position `x`."""
    return GR0 + (GR1 - GR0) * (GX0 - x) / (GX0 - GX1)


def base(sid, bone, mat, role, tone, **extra):
    """🧱️ The common members of a solid."""
    d = {"id": sid, "bone": bone, "material": mat, "role": role, "tone": tone}
    d.update(extra)
    return d


def box(sid, bone, mat, role, tone, bb, **extra):
    """📦️ A box given by its world bounds at rest."""
    x0, x1, y0, y1, z0, z1 = bb
    d = base(sid, bone, mat, role, tone, **extra)
    d.update({"kind": "box", "size": [r6(x1 - x0), r6(y1 - y0), r6(z1 - z0)], "transform": {"translation": loc(bone, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)}})
    return d


def cyl(sid, bone, mat, role, tone, axis, a0, a1, r, p, q, **extra):
    """🛢️ A solid cylinder along the world `axis` from `a0` to `a1` of radius `r`; (p, q) are the two other world coordinates in the order x, y, z."""
    d = base(sid, bone, mat, role, tone, **extra)
    o = BONES[bone]
    k = "xyz".index(axis)
    world = [p, q]
    world.insert(k, 0.0)
    origin = loc(bone, *world)
    origin[k] = 0.0
    vec = [0, 0, 0]
    vec[k] = 1
    d.update({"kind": "revolve", "profile": [[r6(a0 - o[k]), 0], [r6(a0 - o[k]), r], [r6(a1 - o[k]), r], [r6(a1 - o[k]), 0]], "axis": vec, "origin": origin})
    return d


def cone(sid, bone, mat, role, tone, a0, r0, a1, r1, **extra):
    """🔺️ A truncated cone about the fan axis from the world x `a0` (radius `r0`) to `a1` (radius `r1`)."""
    d = base(sid, bone, mat, role, tone, **extra)
    o = BONES[bone]
    origin = loc(bone, 0, FY, 0)
    origin[0] = 0.0
    d.update({"kind": "revolve", "profile": [[r6(a0 - o[0]), 0], [r6(a0 - o[0]), r0], [r6(a1 - o[0]), r1], [r6(a1 - o[0]), 0]], "axis": [1, 0, 0], "origin": origin})
    return d


def ring(sid, bone, mat, role, tone, a0, a1, r0, r1, **extra):
    """⭕️ A ring about the fan axis (world x through the fan centre) as a closed-loop revolve."""
    d = base(sid, bone, mat, role, tone, **extra)
    ox = BONES[bone][0]
    origin = loc(bone, 0, FY, 0)
    origin[0] = 0.0
    u0, u1 = r6(a0 - ox), r6(a1 - ox)
    d.update({"kind": "revolve", "profile": [[u0, r0], [u0, r1], [u1, r1], [u1, r0], [u0, r0]], "axis": [1, 0, 0], "origin": origin})
    return d


def ext(sid, bone, mat, role, tone, plane, profile, frm, to, holes=None, **extra):
    """🧊️ An extrude in bone-local profile coordinates."""
    d = base(sid, bone, mat, role, tone, **extra)
    d.update({"kind": "extrude", "plane": plane, "profile": [[r6(a), r6(b)] for a, b in profile], "from": r6(frm), "to": r6(to)})
    if holes:
        d["holes"] = [[[r6(a), r6(b)] for a, b in h] for h in holes]
    return d


def rect_pts(a0, a1, b0, b1):
    """▭️ The four corners of a rectangle, counter-clockwise."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def circle_pts(ca, cb, r, n=48):
    """🔵️ A polygon of `n` points on a circle."""
    return [(ca + r * math.cos(2 * math.pi * k / n), cb + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def ref(sid, of, **extra):
    """🔗️ A reference to a body solid."""
    d = {"id": sid, "of": of}
    d.update(extra)
    return d


def erect(bone, x0, x1, y0, y1):
    """📐️ An elevation rectangle from world bounds."""
    o = BONES[bone]
    return {"kind": "rect", "x": r6(x0 - o[0]), "y": r6(y0 - o[1]), "w": r6(x1 - x0), "h": r6(y1 - y0)}


def wrect(a0, a1, b0, b1):
    """📐️ A front (z, y) or plan (x, z) rectangle in world rest coordinates."""
    return {"kind": "rect", "x": r6(a0), "y": r6(b0), "w": r6(a1 - a0), "h": r6(b1 - b0)}


def ell(cx, cy, r):
    """⭕️ A circle."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(r), "ry": r6(r)}


def lines(segments, ox=0.0, oy=0.0):
    """〰️ An open path of straight segments ((a0, b0), (a1, b1)), shifted by (-ox, -oy)."""
    return {"kind": "path", "d": " ".join(f"M {r6(a0 - ox)} {r6(b0 - oy)} L {r6(a1 - ox)} {r6(b1 - oy)}" for (a0, b0), (a1, b1) in segments)}


def frame_d(a0, a1, b0, b1, t):
    """🖼️ The path of a rectangular frame of wall `t`: outer ring and inner ring (even-odd hole)."""
    ring_of = lambda p, q, s, u: f"M {r6(p)} {r6(s)} L {r6(q)} {r6(s)} L {r6(q)} {r6(u)} L {r6(p)} {r6(u)} Z"
    return {"kind": "path", "d": ring_of(a0, a1, b0, b1) + " " + ring_of(a0 + t, a1 - t, b0 + t, b1 - t)}


class Model:
    """🗂️ One scale: its three solid lists and the parts its drawings are made of."""

    def __init__(self):
        self.body, self.th, self.st, self.parts = [], [], [], []

    def add(self, solid, region, bb=None, views="efp", el=None, fr=None, pl=None, hatch=None, filled=True, pen=None, regions=None, sid=None, thermal=True, extruded=None, draw_role=None):
        """➕️ Adds a body solid (or only a drawing when `solid` is a bare description), its thermal reference and the shapes it casts in `views`."""
        if "kind" in solid:
            self.body.append(solid)
            if thermal:
                self.th.append(ref(f"th-{solid['id']}", solid["id"], region=region))
        if bb is not None and views:
            self.parts.append({"id": sid or solid["id"], "bone": solid["bone"], "material": solid.get("material"), "role": draw_role or solid["role"], "tone": solid["tone"], "bb": bb, "region": region, "regions": regions, "views": views, "el": el, "fr": fr, "pl": pl, "hatch": hatch, "filled": filled, "pen": pen, "extruded": extruded})
        return solid

    def bx(self, sid, bone, mat, role, tone, bb, region, views="efp", solid_extra=None, **kw):
        """📦️ Adds a box and its three rectangles."""
        return self.add(box(sid, bone, mat, role, tone, bb, **(solid_extra or {})), region, bb, views, **kw)

    def views(self):
        """✏️ The three drawings: every part as the rectangle (or stated outline) it casts, painted from far to near, coincident outlines of one material drawn once."""
        out = {}
        for v, key in (("e", lambda p: -p["bb"][4]), ("f", lambda p: p["bb"][1]), ("p", lambda p: p["bb"][3])):
            shapes, seen = [], {}
            for p in sorted([q for q in self.parts if v in q["views"]], key=key):
                x0, x1, y0, y1, z0, z1 = p["bb"]
                geom = p[{"e": "el", "f": "fr", "p": "pl"}[v]]
                if geom is None:
                    geom = erect(p["bone"], x0, x1, y0, y1) if v == "e" or p["extruded"] else wrect(z0, z1, y0, y1) if v == "f" else wrect(x0, x1, z0, z1)
                d = {"id": p["id"], "bone": p["bone"], "role": p["role"], "z": 0, "filled": p["filled"], "tone": p["tone"]}
                if p["regions"]:
                    d["regions"] = p["regions"]
                else:
                    d["region"] = p["region"]
                if p["material"] and p["filled"]:
                    d["material"] = p["material"]
                if p["hatch"]:
                    d["hatch"] = p["hatch"]
                if p["pen"]:
                    d["penMm"] = p["pen"]
                d.update(geom)
                if p["extruded"] and v != "e":
                    d["solid"] = {"kind": "extruded", "sweep": "w", "z0": p["extruded"][0], "z1": p["extruded"][1]}
                mark = json.dumps([p["bone"], p["material"], p["filled"], geom], sort_keys=True)
                if mark in seen:
                    shapes[seen[mark]] = None
                seen[mark] = len(shapes)
                shapes.append(d)
            shapes = [s for s in shapes if s is not None]
            for k, s in enumerate(shapes):
                s["z"] = k + 1
            out[v] = shapes
        return out["e"], out["f"], out["p"]


WOOD, STEEL, PAINT, FINS, ALU, MOTOR, WIRE, PIPE, CAP, PLATE, SOOT, RUST = "pallet-softwood", "bracket-steel", "hammer-finish", "aluminium-fins", "louvre-aluminium", "motor-paint", "guard-wire", "steel-pipe", "pe-cap", "plate-aluminium", "soot", "rust"


def mass_markers(m, r):
    """⚖️ The mass markers at the centres of mass of the three loaded bones."""
    for sid, bone, (x, y) in (("pallet", "pallet", (0.40, 0.08)), ("unit", "unit", (0.16, 0.31)), ("bracket-post", "bracket", (0.022, 0.36)), ("bracket-arm-lower", "bracket", (0.31, 0.022)), ("bracket-arm-upper", "bracket", (0.31, 0.698))):
        d = base(f"mass-{sid}", bone, STEEL, "body", 0.2, member=bone, part="mass")
        d.update({"kind": "ellipsoid", "radii": [r, r, r], "transform": {"translation": [x, y, 0]}})
        m.st.append(d)


def outlet(m, t):
    """💨️ The outlet patch of the warm air jet in the louvre opening, `t` thick."""
    m.th.append(box("outlet-warm-air-jet", "unit", ALU, "detail", 0.6, (0.313 - t, 0.313, 0.234, 0.774, -0.27, 0.27), tags=["warm-air-jet"], region="louvres"))


def louvre(m, k, thick, pen=None, **extra):
    """🪟️ One louvre blade on its own bone: 85 mm chord about the pivot, `thick` deep, 539 mm long between the casing cheeks."""
    bone = f"louvre-{k}"
    y = LOUVRE_Y[k - 1]
    bb = (PIVOT_X - 0.0425, PIVOT_X + 0.0425, y - thick / 2, y + thick / 2, -0.2695, 0.2695)
    m.add(box(f"louvre-blade-{k}", bone, ALU, "detail", 0.75, bb, **extra), "louvres", bb, extruded=(-0.2695, 0.2695), pen=pen)


def fan_wheel(m, thick, bearing_r):
    """🌀️ Hub and five pitched sickle blades of the 450 mm axial impeller on the fan bone."""
    hub = base("fan-hub", "fan", MOTOR, "detail", 0.15)
    hub.update({"kind": "revolve", "profile": [[0, 0], [0, 0.07], [0.035, 0.07], [0.045, 0.045], [0.045, 0]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    m.add(hub, "fan")
    q = [0, r6(math.sin(math.radians(12.5))), 0, r6(math.cos(math.radians(12.5)))]
    blades = base("fan-blades", "fan", MOTOR, "detail", 0.2, sheet=True)
    blades.update({"kind": "box", "size": [thick, 0.155, 0.12], "transform": {"rotation": q, "translation": [0.02, 0.145, 0]}, "repeat": {"count": 5, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / 5), "origin": [0, 0, 0]}})
    m.add(blades, "fan")
    m.st.append(ref("m-fan-hub", "fan-hub", member="fan", part="member"))
    j = base("j-fan-bearing", "fan", MOTOR, "body", 0.2, member="fan", part="joint")
    j.update({"kind": "revolve", "profile": [[-0.02, 0], [-0.02, bearing_r], [0.01, bearing_r], [0.01, 0]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    m.st.append(j)


def guard_wires(m, hoop_x, spokes, pen):
    """🧺️ The wire basket of the fan guard: hoops at the world positions `hoop_x` on the cone and `spokes` straight wires from the mounting ring to the motor, 4 mm wire."""
    ox, oy = BONES["unit"][0], BONES["unit"][1]
    for k, x in enumerate(hoop_x):
        r = guard_r(x)
        m.add(ring(f"guard-hoop-{k + 1}", "unit", WIRE, "detail", 0.2, x - 0.002, x + 0.002, r - 0.002, r + 0.002, slender=True), "fan", (x - 0.002, x + 0.002, FY - r, FY + r, -r, r), views="ep", filled=False, pen=pen, el=lines([((x, FY - r), (x, FY + r))], ox, oy), pl=lines([((x, -r), (x, r))]))
    thetas = SPOKE_T[:: 8 // spokes]
    sp = base("guard-spokes", "unit", WIRE, "detail", 0.2, slender=True)
    t0 = thetas[0]
    sp.update({"kind": "capsule", "p0": loc("unit", GX0, FY + GR0 * math.cos(t0), GR0 * math.sin(t0)), "p1": loc("unit", GX1, FY + GR1 * math.cos(t0), GR1 * math.sin(t0)), "r0": 0.002, "r1": 0.002, "repeat": {"count": spokes, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / spokes), "origin": loc("unit", GX0, FY, 0)}})
    el_seg = sorted({(r6(FY + GR0 * math.cos(t)), r6(FY + GR1 * math.cos(t))) for t in thetas})
    pl_seg = sorted({(r6(GR0 * math.sin(t)), r6(GR1 * math.sin(t))) for t in thetas})
    m.add(sp, "fan", (GX1, GX0, FY - GR0, FY + GR0, -GR0, GR0), views="ep", filled=False, pen=pen, el=lines([((GX0, a), (GX1, b)) for a, b in el_seg], ox, oy), pl=lines([((GX0, a), (GX1, b)) for a, b in pl_seg]))


def pallet_fine(m, merged_deck):
    """🪵️ The EUR pallet of EN 13698-1 and the two battens the casing stands on; `merged_deck` joins stringers and top boards into one deck."""
    for k, (a, b) in enumerate(BOTTOM_X):
        m.bx(f"bottom-board-{k + 1}", "pallet", WOOD, "body", 0.5, (a, b, 0, 0.022, -0.60, 0.60), "pallet")
    for k, (a, b) in enumerate(BOTTOM_X):
        bb = (a, b, 0.022, 0.100, -0.60, -0.455)
        m.add(box(f"blocks-{k + 1}", "pallet", WOOD, "body", 0.45, bb, repeat={"count": 3, "translation": [0, 0, 0.5275]}), "pallet")
        for j, (c, d) in enumerate(ROWS_Z):
            m.add({"id": f"block-{k + 1}-{j + 1}", "bone": "pallet", "material": WOOD, "role": "body", "tone": 0.45}, "pallet", (a, b, 0.022, 0.100, c, d))
    if merged_deck:
        m.bx("deck", "pallet", WOOD, "body", 0.55, (-0.40, 0.40, 0.100, 0.144, -0.60, 0.60), "pallet")
    else:
        for k, (a, b) in enumerate(ROWS_Z):
            m.bx(f"stringer-{k + 1}", "pallet", WOOD, "body", 0.5, (-0.40, 0.40, 0.100, 0.122, a, b), "pallet")
        for k, (a, b) in enumerate(TOP_X):
            m.bx(f"top-board-{k + 1}", "pallet", WOOD, "body", 0.55, (a, b, 0.122, 0.144, -0.60, 0.60), "pallet")
    for k, (a, b) in enumerate(BATTEN_Z):
        m.bx(f"batten-{k + 1}", "pallet", WOOD, "body", 0.6, (-0.10, 0.38, 0.144, 0.194, a, b), "pallet")
    for s in m.body:
        if s["bone"] == "pallet":
            m.st.append(ref(f"m-{s['id']}", s["id"], member="pallet", part="member"))


def yoke_rust(m):
    """🟤️ The rust of the yoke where the black paint has gone: the cut free ends of both arms, the foot and the head of the upright and the lower weld, as 2 mm films on the right side and on the cut faces (side and front view) and as marks on the upper arm (plan)."""
    film = {"solid_extra": {"texture": True}, "hatch": "rust"}
    for sid, x0, x1, y0, y1 in (("arm-upper-end", 0.018, 0.178, 0.824, 0.864), ("upright-head", -0.387, -0.347, 0.744, 0.864), ("upright-foot", -0.387, -0.347, 0.144, 0.304), ("arm-lower-weld", -0.347, -0.227, 0.144, 0.184)):
        m.bx(f"rust-{sid}", "bracket", RUST, "texture", 0.7, (x0, x1, y0, y1, -0.022, -0.02), "bracket", views="e", **film)
    for nm, y0 in (("lower", 0.144), ("upper", 0.824)):
        m.bx(f"rust-arm-{nm}-cut", "bracket", RUST, "texture", 0.7, (0.178, 0.18, y0, y0 + 0.04, -0.02, 0.02), "bracket", views="f", **film)
    for sid, x0, x1 in (("arm-upper-end-top", 0.018, 0.178), ("arm-upper-weld-top", -0.347, -0.227)):
        m.add({"id": f"rust-{sid}", "bone": "bracket", "material": RUST, "role": "texture", "tone": 0.7}, "bracket", (x0, x1, 0.864, 0.866, -0.02, 0.02), views="p", hatch="rust")


def scale50():
    """🔍️ The 1:50 model: the pallet board by board, the battens, the yoke bracket of hollow sections with its drilled column plate and pivot bearings, the casing frame with back panel, coil, six louvres, the impeller, the wire guard, capped stubs, terminal box with the cut cable, type plate, soot and the rust of the yoke."""
    m = Model()
    pallet_fine(m, False)
    plate_holes = [circle_pts(v, w, 0.007, 16) for v in (0.06, 0.66) for w in (-0.035, 0.035)]
    m.add(ext("column-plate", "bracket", STEEL, "body", 0.35, "yz", rect_pts(0, 0.72, -0.06, 0.06), 0, 0.008, holes=plate_holes), "bracket", (-0.395, -0.387, 0.144, 0.864, -0.06, 0.06))
    shs = rect_pts(-0.02, 0.02, 0.008, 0.048)
    shs_in = rect_pts(-0.017, 0.017, 0.011, 0.045)
    m.add(ext("upright", "bracket", STEEL, "body", 0.4, "zx", shs, 0, 0.72, holes=[shs_in]), "bracket", (-0.387, -0.347, 0.144, 0.864, -0.02, 0.02))
    for nm, v0 in (("lower", 0.0), ("upper", 0.68)):
        m.add(ext(f"arm-{nm}", "bracket", STEEL, "body", 0.4, "yz", rect_pts(v0, v0 + 0.04, -0.02, 0.02), 0.048, 0.573, holes=[rect_pts(v0 + 0.003, v0 + 0.037, -0.017, 0.017)]), "bracket", (-0.347, 0.178, 0.144 + v0, 0.184 + v0, -0.02, 0.02))
    for nm, y0 in (("lower", 0.184), ("upper", 0.814)):
        m.add(cyl(f"pivot-bearing-{nm}", "bracket", STEEL, "detail", 0.25, "y", y0, y0 + 0.01, 0.03, 0.138, 0.0), "bracket", (0.108, 0.168, y0, y0 + 0.01, -0.03, 0.03))
    m.add(ext("casing-shell", "unit", PAINT, "body", 0.72, "yz", rect_pts(0, 0.62, -0.31, 0.31), 0, 0.35, holes=[rect_pts(0.04, 0.58, -0.27, 0.27)]), "casing", (-0.037, 0.313, 0.194, 0.814, -0.31, 0.31), fr=frame_d(-0.31, 0.31, 0.194, 0.814, 0.04))
    m.add(ext("back-panel", "unit", PAINT, "body", 0.5, "yz", rect_pts(0.04, 0.58, -0.27, 0.27), 0, 0.01, holes=[circle_pts(0.31, 0, 0.235)]), "casing")
    m.bx("coil", "unit", FINS, "detail", 0.3, (0.133, 0.203, 0.234, 0.774, -0.27, 0.27), "coil", hatch="fins")
    for k in range(1, 7):
        louvre(m, k, 0.008)
    m.add(ring("guard-ring", "unit", WIRE, "body", 0.2, -0.047, -0.037, 0.245, 0.255), "fan", (-0.047, -0.037, FY - 0.255, FY + 0.255, -0.255, 0.255), views="ep")
    guard_wires(m, [-0.065, -0.090, -0.115], 8, 0.13)
    m.add(cyl("fan-motor", "unit", MOTOR, "detail", 0.12, "x", -0.150, -0.045, 0.07, FY, 0.0), "fan", (-0.150, -0.045, FY - 0.07, FY + 0.07, -0.07, 0.07), views="ep")
    fan_wheel(m, 0.004, 0.015)
    for nm, y in (("return", 0.314), ("flow", 0.694)):
        m.add(cyl(f"stub-{nm}", "unit", PIPE, "detail", 0.4, "z", -0.37, -0.31, 0.017, 0.168, y), "water-connections", (0.151, 0.185, y - 0.017, y + 0.017, -0.37, -0.31), views="fp")
        m.add(cyl(f"cap-{nm}", "unit", CAP, "detail", 0.25, "z", -0.39, -0.37, 0.021, 0.168, y), "water-connections", (0.147, 0.189, y - 0.021, y + 0.021, -0.39, -0.37), el={"kind": "ellipse", "cx": 0.205, "cy": r6(y - 0.194), "rx": 0.021, "ry": 0.021})
    m.bx("terminal-box", "unit", MOTOR, "detail", 0.2, (-0.017, 0.083, 0.46, 0.54, -0.36, -0.31), "casing")
    cable = base("cut-cable", "unit", CAP, "detail", 0.15, slender=True)
    cable.update({"kind": "capsule", "p0": loc("unit", 0.033, 0.462, -0.335), "p1": loc("unit", 0.033, 0.24, -0.335), "r0": 0.005, "r1": 0.005})
    m.add(cable, "casing", (0.028, 0.038, 0.24, 0.46, -0.34, -0.33), filled=False, pen=0.2, el=lines([((0.033, 0.46), (0.033, 0.24))], -0.037, 0.194), fr=lines([((-0.335, 0.46), (-0.335, 0.24))]), views="ef")
    m.bx("type-plate", "unit", PLATE, "texture", 0.85, (-0.017, 0.083, 0.63, 0.69, -0.312, -0.31), "casing", views="e", solid_extra={"texture": True})
    m.bx("soot-side", "unit", SOOT, "texture", 0.15, (0.213, 0.313, 0.60, 0.814, -0.312, -0.31), "casing", views="e", solid_extra={"texture": True}, hatch="soot")
    m.bx("soot-top", "unit", SOOT, "texture", 0.15, (0.213, 0.313, 0.814, 0.816, -0.31, 0.31), "casing", views="p", solid_extra={"texture": True}, hatch="soot")
    yoke_rust(m)
    outlet(m, 0.008)
    for sid in ("column-plate", "upright", "arm-lower", "arm-upper"):
        m.st.append(ref(f"m-{sid}", sid, member="bracket", part="member"))
    m.st += [ref("j-pivot-lower", "pivot-bearing-lower", member="bracket", part="joint"), ref("j-pivot-upper", "pivot-bearing-upper", member="bracket", part="joint")]
    m.st += [ref("m-casing-shell", "casing-shell", member="unit", part="member"), ref("m-back-panel", "back-panel", member="unit", part="member"), ref("m-guard-ring", "guard-ring", member="unit", part="member"), ref("m-guard-spokes", "guard-spokes", member="unit", part="member"), ref("m-fan-motor", "fan-motor", member="unit", part="member")]
    mass_markers(m, 0.025)
    return m


def scale100():
    """🔍️ The 1:100 model: the pallet with one deck over nine blocks, the bracket of solid bars with the plate at 15 mm and the pivot bosses on the arms, the casing frame with a 15 mm back panel, louvres at 15 mm, a guard of two hoops and four spokes, the stubs with their caps as one."""
    m = Model()
    pallet_fine(m, False)
    m.bx("column-plate", "bracket", STEEL, "body", 0.35, (-0.395, -0.380, 0.144, 0.864, -0.06, 0.06), "bracket")
    m.bx("upright", "bracket", STEEL, "body", 0.4, (-0.380, -0.347, 0.144, 0.864, -0.02, 0.02), "bracket")
    low = [(0.048, 0), (0.573, 0), (0.573, 0.05), (0.493, 0.05), (0.493, 0.04), (0.048, 0.04)]
    up = [(0.048, 0.72), (0.573, 0.72), (0.573, 0.67), (0.493, 0.67), (0.493, 0.68), (0.048, 0.68)][::-1]
    for nm, prof, y0, y1 in (("lower", low, 0.144, 0.194), ("upper", up, 0.814, 0.864)):
        m.add(ext(f"arm-{nm}", "bracket", STEEL, "body", 0.4, "xy", prof, -0.02, 0.02), "bracket", (-0.347, 0.178, y0, y1, -0.02, 0.02), el={"kind": "poly", "points": [[r6(a), r6(b)] for a, b in prof], "closed": True})
    m.add(ext("casing-shell", "unit", PAINT, "body", 0.72, "yz", rect_pts(0, 0.62, -0.31, 0.31), 0, 0.35, holes=[rect_pts(0.04, 0.58, -0.27, 0.27)]), "casing", (-0.037, 0.313, 0.194, 0.814, -0.31, 0.31), fr=frame_d(-0.31, 0.31, 0.194, 0.814, 0.04))
    m.add(ext("back-panel", "unit", PAINT, "body", 0.5, "yz", rect_pts(0.04, 0.58, -0.27, 0.27), 0, 0.015, holes=[circle_pts(0.31, 0, 0.235, 32)]), "casing")
    m.bx("coil", "unit", FINS, "detail", 0.3, (0.133, 0.203, 0.234, 0.774, -0.27, 0.27), "coil", hatch="fins")
    for k in range(1, 7):
        louvre(m, k, 0.015)
    m.add(ring("guard-ring", "unit", WIRE, "body", 0.2, -0.052, -0.037, 0.24, 0.255), "fan", (-0.052, -0.037, FY - 0.255, FY + 0.255, -0.255, 0.255), views="ep")
    guard_wires(m, [-0.077, -0.115], 4, 0.1)
    m.add(cyl("fan-motor", "unit", MOTOR, "detail", 0.12, "x", -0.150, -0.045, 0.07, FY, 0.0), "fan", (-0.150, -0.045, FY - 0.07, FY + 0.07, -0.07, 0.07), views="ep")
    fan_wheel(m, 0.005, 0.02)
    for nm, y in (("return", 0.314), ("flow", 0.694)):
        m.add(cyl(f"stub-{nm}", "unit", PIPE, "detail", 0.4, "z", -0.39, -0.31, 0.021, 0.168, y), "water-connections", (0.147, 0.189, y - 0.021, y + 0.021, -0.39, -0.31), el={"kind": "ellipse", "cx": 0.205, "cy": r6(y - 0.194), "rx": 0.021, "ry": 0.021})
    m.bx("terminal-box", "unit", MOTOR, "detail", 0.2, (-0.017, 0.083, 0.46, 0.54, -0.36, -0.31), "casing")
    outlet(m, 0.015)
    for sid in ("column-plate", "upright", "arm-lower", "arm-upper"):
        m.st.append(ref(f"m-{sid}", sid, member="bracket", part="member"))
    m.st += [ref("m-casing-shell", "casing-shell", member="unit", part="member"), ref("m-back-panel", "back-panel", member="unit", part="member"), ref("m-guard-ring", "guard-ring", member="unit", part="member"), ref("m-guard-spokes", "guard-spokes", member="unit", part="member"), ref("m-fan-motor", "fan-motor", member="unit", part="member")]
    mass_markers(m, 0.03)
    return m


def scale200():
    """🔍️ The 1:200 model: the pallet as a deck on nine blocks that take the bottom boards in, the bracket as post and two 50 mm arms, the casing as a hollow frame with back panel and coil block, three typified louvres, the guard as one dished cone with the motor, widened stubs and the terminal box."""
    m = Model()
    m.bx("deck", "pallet", WOOD, "body", 0.55, (-0.40, 0.40, 0.100, 0.144, -0.60, 0.60), "pallet")
    for k, (a, b) in enumerate(BOTTOM_X):
        for j, (c, d) in enumerate(ROWS_Z):
            m.bx(f"block-{k + 1}-{j + 1}", "pallet", WOOD, "body", 0.48, (a, b, 0, 0.100, c, d), "pallet")
    for k, (a, b) in enumerate(BATTEN_Z):
        m.bx(f"batten-{k + 1}", "pallet", WOOD, "body", 0.6, (-0.10, 0.38, 0.144, 0.194, a, b), "pallet")
    m.bx("post", "bracket", STEEL, "body", 0.4, (-0.395, -0.347, 0.144, 0.864, -0.03, 0.03), "bracket")
    m.bx("arm-lower", "bracket", STEEL, "body", 0.4, (-0.347, 0.178, 0.144, 0.194, -0.025, 0.025), "bracket")
    m.bx("arm-upper", "bracket", STEEL, "body", 0.4, (-0.347, 0.178, 0.814, 0.864, -0.025, 0.025), "bracket")
    m.add(ext("casing-shell", "unit", PAINT, "body", 0.72, "yz", rect_pts(0, 0.62, -0.31, 0.31), 0, 0.35, holes=[rect_pts(0.04, 0.58, -0.27, 0.27)]), "casing", (-0.037, 0.313, 0.194, 0.814, -0.31, 0.31), fr=frame_d(-0.31, 0.31, 0.194, 0.814, 0.04))
    m.add(ext("back-panel", "unit", PAINT, "body", 0.5, "yz", rect_pts(0.04, 0.58, -0.27, 0.27), 0, 0.03, holes=[circle_pts(0.31, 0, 0.225, 24)]), "casing")
    m.bx("coil", "unit", FINS, "detail", 0.3, (0.133, 0.203, 0.234, 0.774, -0.27, 0.27), "coil")
    for k in (1, 3, 5):
        louvre(m, k, 0.03, pen=0.2, envelope=True)
    gb = (-0.150, -0.037, FY - 0.255, FY + 0.255, -0.255, 0.255)
    trap = [(-0.037, FY - 0.255), (-0.037, FY + 0.255), (-0.150, FY + 0.07), (-0.150, FY - 0.07)]
    m.add(cone("guard-basket", "unit", WIRE, "body", 0.25, -0.150, 0.07, -0.037, 0.255, envelope=True), "fan", gb, views="ep", el={"kind": "poly", "points": [[r6(x + 0.037), r6(y - 0.194)] for x, y in trap], "closed": True}, pl={"kind": "poly", "points": [[r6(x), r6(y - FY)] for x, y in trap], "closed": True})
    for nm, y in (("return", 0.314), ("flow", 0.694)):
        m.add(cyl(f"stub-{nm}", "unit", PIPE, "detail", 0.4, "z", -0.39, -0.31, 0.03, 0.168, y), "water-connections", (0.138, 0.198, y - 0.03, y + 0.03, -0.39, -0.31), pen=0.2, el={"kind": "ellipse", "cx": 0.205, "cy": r6(y - 0.194), "rx": 0.03, "ry": 0.03})
    m.bx("terminal-box", "unit", MOTOR, "detail", 0.2, (-0.017, 0.083, 0.46, 0.54, -0.38, -0.31), "casing", pen=0.2)
    outlet(m, 0.03)
    for s in m.body:
        if s["bone"] in ("pallet", "bracket"):
            m.st.append(ref(f"m-{s['id']}", s["id"], member=s["bone"], part="member"))
    m.st += [ref("m-casing-shell", "casing-shell", member="unit", part="member"), ref("m-back-panel", "back-panel", member="unit", part="member"), ref("m-guard-basket", "guard-basket", member="unit", part="member")]
    mass_markers(m, 0.04)
    return m


def scale500():
    """🔍️ The 1:500 model: the pallet as one slab, the casing with the battens under it as one block, the bracket as a post and two arms widened to 75 mm, the fan with its guard as one drum."""
    m = Model()
    m.bx("pallet", "pallet", WOOD, "body", 0.5, (-0.40, 0.40, 0, 0.144, -0.60, 0.60), "pallet")
    m.bx("post", "bracket", STEEL, "body", 0.4, (-0.395, -0.320, 0.144, 0.864, -0.0375, 0.0375), "bracket", pen=0.2)
    m.bx("arm-lower", "bracket", STEEL, "body", 0.4, (-0.320, -0.037, 0.144, 0.219, -0.0375, 0.0375), "bracket", pen=0.2)
    m.bx("arm-upper", "bracket", STEEL, "body", 0.4, (-0.320, 0.178, 0.789, 0.864, -0.0375, 0.0375), "bracket", pen=0.2)
    m.bx("unit-block", "unit", PAINT, "body", 0.72, (-0.037, 0.313, 0.144, 0.814, -0.31, 0.31), "casing", thermal=False, regions=["casing", "coil", "louvres", "water-connections"])
    m.add(cyl("fan-drum", "unit", WIRE, "body", 0.25, "x", -0.150, -0.037, 0.20, FY, 0.0), "fan", (-0.150, -0.037, FY - 0.20, FY + 0.20, -0.20, 0.20), views="ep", pen=0.2)
    m.th += [
        ext("th-casing", "unit", PAINT, "body", 0.72, "yz", rect_pts(-0.05, 0.62, -0.31, 0.31), 0, 0.35, holes=[rect_pts(0.075, 0.545, -0.235, 0.235)], region="casing"),
        box("th-coil", "unit", FINS, "detail", 0.3, (0.118, 0.193, 0.269, 0.739, -0.235, 0.235), region="coil"),
        box("th-water-stubs", "unit", PIPE, "detail", 0.4, (0.131, 0.206, 0.467, 0.542, -0.385, -0.31), region="water-connections"),
    ]
    for k in (1, 3, 5):
        y = LOUVRE_Y[k - 1]
        m.th.append(box(f"th-louvre-{k}", f"louvre-{k}", ALU, "detail", 0.75, (0.238, 0.313, y - 0.0375, y + 0.0375, -0.235, 0.235), region="louvres"))
    outlet(m, 0.075)
    for s in m.body:
        if s["bone"] in ("pallet", "bracket"):
            m.st.append(ref(f"m-{s['id']}", s["id"], member=s["bone"], part="member"))
    m.st.append(ext("m-casing-frame", "unit", PAINT, "body", 0.72, "yz", rect_pts(0, 0.62, -0.31, 0.31), 0, 0.35, holes=[rect_pts(0.075, 0.545, -0.235, 0.235)], member="unit", part="member"))
    mass_markers(m, 0.05)
    return m


exec(open(os.path.join(HERE, "author-used-hall-unit-heater-texts.py"), encoding="utf-8").read())


def build():
    """🏗️ Assembles the asset document and writes it."""
    vols, reps = {}, {}
    for den, fn in ((50, scale50), (100, scale100), (200, scale200), (500, scale500)):
        m = fn()
        el, fr, pl = m.views()
        vols[str(den)] = {"status": "authored", "denominator": den, "body": m.body, "thermal": m.th, "structure": m.st, "decisions": VOLUME_DECISIONS[den]}
        reps[str(den)] = {"status": "authored", "denominator": den, "validRange": VALID[den], "pens": PENS[den], "hatches": HATCHES[den], "geometry": {"elevation": el, "front": fr, "plan": pl}, "decisions": REP_DECISIONS[den]}
    asset = {
        "id": "used-hall-unit-heater",
        "category": "components",
        "title": T("Used Hall Unit Heater", "Gebrauchter Hallen-Lufterhitzer"),
        "summary": SUMMARY,
        "tags": [{"id": t, "title": TAGS.get(t) or NEW_TAGS[t]} for t in TAG_IDS],
        "provenance": PROVENANCE,
        "dimensions": {"heightM": 0.864, "widthM": 0.8, "depthM": 1.2, "massKg": 83.5},
        "materials": MATERIALS,
        "rig": RIG,
        "volumes": vols,
        "anchors": ANCHORS,
        "representations": reps,
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": THERMAL,
        "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print("[DEBUG] wrote", OUT, {k: (len(v["body"]), len(v["thermal"]), len(v["structure"])) for k, v in vols.items()})


if __name__ == "__main__":
    build()
