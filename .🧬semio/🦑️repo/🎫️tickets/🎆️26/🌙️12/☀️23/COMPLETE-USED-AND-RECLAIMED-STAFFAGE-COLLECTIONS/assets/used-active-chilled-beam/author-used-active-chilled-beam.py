"""❄ Authoritative generator of the used active chilled beams: every hand-chosen number of the two 3.0 x 0.6 x 0.21 m induction beams stacked face up on two bearers with foam blocks between them, the upper one with its perforated front plate hinged open, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-active-chilled-beam"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


H = 0.21
HALF = 0.30
LW = 1.5
TS = 0.0008
BEARER = 0.08
BEARER_HALF = 0.35
FOAM = 0.08
REST_Z = 0.9
YA = BEARER
YB = YA + H + FOAM
PLATE_W = 0.54
PLATE_HALF = PLATE_W / 2
FOLD = 0.018
OPEN_DEG = 100.0
HX = -PLATE_HALF
HY = YB + H
PLENUM_HALF = 0.11
PLENUM_Q = 0.13
SPIGOT_Q = 0.0655
SPIGOT_R = 0.0625
SPIGOT_Z = -1.56
PACK_HALF = 0.14
PACK_Q0, PACK_Q1 = 0.155, 0.20
PACK_Z = 1.36
TUBE_R = 0.006
TUBE_US = (-0.11, -0.055, 0.0, 0.055, 0.11)
ROW_Q = (0.166, 0.189)
HEADER_Z = -1.39
STUB_R = 0.0075
STUB_Z = -1.555
GUIDE = ((0.145, 0.155), (0.235, 0.197))
SLOT_U = (0.240, 0.258)
SLOT_W = ((-1.44, -0.52), (-0.46, 0.46), (0.52, 1.44))
BRACKET_Z = (-1.0, 1.0)
BRACKET_OUT = 0.025
ROD_U = HALF + 0.0125
ROD_Q = -0.05
HINGE_Z = (-1.2, 0.0, 1.2)
SLOT_DUST = {
    "a": {"hinge": (((-1.42, 0.0), (-1.30, 0.031), (-1.12, 0.044), (-0.97, 0.027), (-0.78, 0.038), (-0.60, 0.0)), ((-0.40, 0.0), (-0.22, 0.036), (-0.03, 0.050), (0.18, 0.033), (0.33, 0.0)), ((0.56, 0.0), (0.74, 0.029), (0.95, 0.041), (1.20, 0.048), (1.41, 0.0))),
          "latch": (((-1.40, 0.0), (-1.18, 0.040), (-0.94, 0.052), (-0.70, 0.030), (-0.55, 0.0)), ((-0.43, 0.0), (-0.27, 0.028), (0.02, 0.043), (0.25, 0.049), (0.44, 0.0)), ((0.60, 0.0), (0.81, 0.045), (1.03, 0.032), (1.22, 0.037), (1.36, 0.0)))},
    "b": {"hinge": (((-1.43, 0.0), (-1.29, 0.046), (-1.08, 0.058), (-0.86, 0.040), (-0.70, 0.047), (-0.54, 0.0)), ((-0.45, 0.0), (-0.31, 0.037), (-0.10, 0.030), (0.12, 0.054), (0.30, 0.042), (0.42, 0.0)), ((0.53, 0.0), (0.68, 0.050), (0.88, 0.062), (1.06, 0.039), (1.31, 0.0))),
          "latch": (((-1.36, 0.0), (-1.21, 0.036), (-1.00, 0.050), (-0.79, 0.056), (-0.55, 0.0)), ((-0.44, 0.0), (-0.24, 0.057), (-0.02, 0.043), (0.16, 0.034), (0.36, 0.0)), ((0.55, 0.0), (0.70, 0.033), (0.92, 0.046), (1.15, 0.060), (1.29, 0.041), (1.42, 0.0)))},
}
SIDE_DUST = {
    "a": (((-0.93, 0.0), (-0.82, 0.026), (-0.70, 0.044), (-0.57, 0.021), (-0.48, 0.029), (-0.40, 0.0)), ((0.21, 0.0), (0.36, 0.039), (0.50, 0.024), (0.62, 0.033), (0.72, 0.0))),
    "b": (((-0.79, 0.0), (-0.66, 0.023), (-0.53, 0.034), (-0.41, 0.052), (-0.29, 0.031), (-0.19, 0.0)), ((0.35, 0.0), (0.47, 0.028), (0.60, 0.046), (0.73, 0.022), (0.81, 0.0)), ((1.03, 0.0), (1.17, 0.025), (1.32, 0.036), (1.41, 0.0))),
}
BEAMS = (("a", "beam-a", YA), ("b", "beam-b", YB))
ORIGIN = {"floor": (0.0, 0.0), "bearers": (0.0, 0.0), "foam": (0.0, YA + H), "beam-a": (0.0, YA + H / 2), "beam-b": (0.0, YB + H / 2)}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
INSTALL_X = 1.2
INSTALL_FACE = 2.70
INSTALL_Y = INSTALL_FACE + H / 2

STEEL = 7850.0
PERF_OPEN = 0.23
N_FINS = round(2 * PACK_Z / 0.003)
M_PARTS = {
    "casing": (2 * HALF + 2 * H + 2 * 0.03) * 2 * LW * TS * STEEL,
    "end-caps": 2 * 2 * HALF * H * TS * STEEL,
    "plenum": (2 * PLENUM_HALF + 2 * PLENUM_Q) * 2 * LW * TS * STEEL,
    "guides": 2 * 0.0995 * 2 * LW * TS * STEEL,
    "tubes": 10 * 2.775 * 0.114 + 5 * 0.012 + 2 * 0.4 * 0.21,
    "fins": N_FINS * 2 * PACK_HALF * (PACK_Q1 - PACK_Q0) * 0.00012 * 2700,
    "tube-sheets": 2 * 0.30 * 0.053 * 0.0015 * STEEL,
    "spigot-brackets-rods": 0.25 + 4 * 0.063 + 4 * 0.035,
    "nozzles": 118 * 0.002,
}
M_PLATE = PLATE_W * 2 * 1.497 * TS * STEEL * (1 - PERF_OPEN) + 2 * (2 * 1.497 + PLATE_W) * FOLD * TS * STEEL
M_BODY = sum(M_PARTS.values())
M_BEAM = M_BODY + M_PLATE
M_BEARERS = 2 * BEARER * BEARER * 2 * BEARER_HALF * 450.0
M_FOAM = 2 * 2 * HALF * FOAM * 0.10 * 30.0
M_TOTAL = 2 * M_BEAM + M_BEARERS + M_FOAM
SEC_A = (2 * HALF + 2 * H + 0.06) * TS
SEC_YC = (2 * H * TS * H / 2 + 0.06 * TS * H) / SEC_A
SEC_I = 2 * HALF * TS * SEC_YC ** 2 + 2 * (TS * H ** 3 / 12 + TS * H * (H / 2 - SEC_YC) ** 2) + 0.06 * TS * (H - SEC_YC) ** 2
WATER_N = 10 * 2.775 * math.pi * 0.00565 ** 2 * 1000 * 9.81
PRIMARY_M3S = 0.025
INDUCTION = 3.5
SLOT_M3S = PRIMARY_M3S * (1 + INDUCTION) / 2
ROOM_C, PRIMARY_C, FLOW_C, RETURN_C, OFFCOIL_C = 26.0, 16.0, 16.0, 19.0, 19.0
MIX_C = (PRIMARY_C + INDUCTION * OFFCOIL_C) / (1 + INDUCTION)
Q_WATER = PRIMARY_M3S * INDUCTION * 1.2 * 1006 * (ROOM_C - OFFCOIL_C)
Q_AIR = PRIMARY_M3S * 1.2 * 1006 * (ROOM_C - PRIMARY_C)
AREA = {"casing": 10.2, "plates": 6.48, "coils": 2 * N_FINS * 2 * 2 * PACK_HALF * (PACK_Q1 - PACK_Q0), "plenums": 4.3, "bearers": 0.5, "foam": 0.5}

CO, SI = math.cos(math.radians(OPEN_DEG)), math.sin(math.radians(OPEN_DEG))


def plate_world(u, v):
    """🚪 World stored coordinates of a point of the open plate, given in the frame of its hinge bone."""
    return (HX + u * CO - v * SI, HY + u * SI + v * CO)


TOP = max(plate_world(PLATE_W, 0)[1], plate_world(PLATE_W, -FOLD)[1])
XMIN = min(plate_world(PLATE_W, 0)[0], -BEARER_HALF)


class Model:
    """🧰 One scale in the making: body solids and the shapes of the three views, with the paint order taken from where each part lies at rest."""

    def __init__(self, scale):
        self.scale = scale
        self.body = []
        self.views = {"e": [], "f": [], "p": []}
        self.n = 0

    def frame(self, bone, pts, yb=None):
        """📐 Local and world points of a section: beams are given as (u, q) with q measured from the back panel, the plate in its hinge frame, the rest in world coordinates."""
        if bone == "plate-b":
            return [(r6(u), r6(v)) for u, v in pts], [plate_world(u, v) for u, v in pts]
        if bone in ("beam-a", "beam-b"):
            y0 = YA if bone == "beam-a" else YB
            return [(r6(u), r6(q - H / 2)) for u, q in pts], [(u, y0 + q) for u, q in pts]
        ox, oy = ORIGIN[bone]
        return [(r6(x - ox), r6(y - oy)) for x, y in pts], list(pts)

    def shape(self, sid, bone, local, world, z0, z1, material, tone, region, role="body", views="efp", hatch=None, geo=None, filled=True, pen=None, over="", stroked=""):
        """✏ The drawing of a prism in the named views: its section swept from z0 to z1."""
        for v in views:
            self.n += 1
            depth = {"e": 5 - z0, "f": 5 + max(p[0] for p in world), "p": 5 + max(p[1] for p in world)}[v] + self.n * 1e-5 + (3 if v in over else 0)
            xs, ys = [q[0] for q in world], [q[1] for q in world]
            us, vs = [q[0] for q in local], [q[1] for q in local]
            thin = min({"e": (max(us) - min(us), max(vs) - min(vs)), "f": (z1 - z0, max(ys) - min(ys)), "p": (max(xs) - min(xs), z1 - z0)}[v])
            inked = filled and v not in stroked and thin * 1000 / RANGES[self.scale][1] + (pen or PENS[self.scale][role]) >= 0.205
            s = {"id": sid, "bone": bone, "role": role, "z": round(depth, 5), "filled": inked, "tone": tone, "material": material}
            if isinstance(region, list):
                s["regions"] = region
            else:
                s["region"] = region
            s.update(geo if geo else {"kind": "poly", "closed": True, "points": [[a, b] for a, b in local]})
            s["solid"] = {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
            if hatch and v in hatch[1]:
                s["hatch"] = hatch[0]
            if pen:
                s["penMm"] = pen
            self.views[v].append(s)

    def prism(self, sid, bone, pts, z0, z1, material, tone, region, role="body", views="efp", hatch=None, solid=True, holes=None, over="", stroked="", **flags):
        """🧊 A prism along the beam: an extrude of its section and its drawing in the three views."""
        local, world = self.frame(bone, pts)
        if solid:
            s = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": tone, "plane": "xy", "profile": [[a, b] for a, b in ccw(local)], "from": r6(z0), "to": r6(z1)}
            if holes:
                s["holes"] = holes
            s.update(flags)
            self.body.append(s)
        if views:
            self.shape(sid, bone, local, world, z0, z1, material, tone, region, role, views, hatch, over=over, stroked=stroked)

    def rect(self, sid, bone, u0, u1, q0, q1, z0, z1, material, tone, region, **kw):
        """▭ A prism of rectangular section."""
        self.prism(sid, bone, [(u0, q0), (u1, q0), (u1, q1), (u0, q1)], z0, z1, material, tone, region, **kw)

    def cyl(self, sid, bone, u, q, r, z0, z1, material, tone, region, bore=None, role="body", views="efp", **flags):
        """🛢 A cylinder along the beam, hollow with a bore: a revolve and a circle swept from z0 to z1."""
        local, world = self.frame(bone, [(u - r, q - r), (u + r, q + r)])
        cu, cv = r6((local[0][0] + local[1][0]) / 2), r6((local[0][1] + local[1][1]) / 2)
        profile = [[r6(z0), r6(bore)], [r6(z1), r6(bore)], [r6(z1), r], [r6(z0), r], [r6(z0), r6(bore)]] if bore else [[r6(z0), r], [r6(z1), r]]
        s = {"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": profile, "axis": [0, 0, 1], "origin": [cu, cv, 0]}
        s.update(flags)
        self.body.append(s)
        if views:
            self.shape(sid, bone, local, world, z0, z1, material, tone, region, role, views, geo={"kind": "ellipse", "cx": cu, "cy": cv, "rx": r, "ry": r})

    def rod(self, sid, bone, u, z, r, q0, q1, material, tone, region, role="detail", views="efp"):
        """🔩 A round rod standing on the back of a beam: a revolve about its own axis, drawn as its side view."""
        local, world = self.frame(bone, [(u - r, q0), (u + r, q0), (u + r, q1), (u - r, q1)])
        self.body.append({"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": [[local[0][1], r], [local[2][1], r]], "axis": [0, 1, 0], "origin": [r6(u), 0, r6(z)]})
        if views:
            self.shape(sid, bone, local, world, z - r, z + r, material, tone, region, role, views)

    def mark(self, sid, bone, u0, u1, q0, q1, z0, z1, material, region, views, tone=0.2, role="detail", hatch=None, pen=None, stroked=""):
        """🖊 A hand-drawn mark that lies on a face of a turning part: a thin strip placed in space, so it shows only from the side it lies on."""
        local, world = self.frame(bone, [(u0, q0), (u1, q0), (u1, q1), (u0, q1)])
        self.shape(sid, bone, local, world, z0, z1, material, tone, region, role, views, hatch, pen=pen, stroked=stroked)

    def smudge(self, sid, bone, outline, place, sweep, lo, hi, host, material, region, views, tone=0.45):
        """🌫 Dust lying on a face, drawn as a run of fine strokes 20 mm apart that die away towards both ends: `outline` is the hand-drawn reach (position along the beam, reach) of the strokes, `place` puts one point of it into the plane of the face, and the run is painted directly over its host section."""
        _, world = self.frame(bone, host)
        strokes, w = [], math.ceil(outline[0][0] / 0.02 + 0.5) * 0.02
        while w < outline[-1][0]:
            (wa, ra), (wb, rb) = next(pair for pair in zip(outline, outline[1:]) if pair[0][0] <= w <= pair[1][0])
            reach = ra + (rb - ra) * (w - wa) / (wb - wa)
            if reach >= 0.006:
                corners = (place(w - 0.0005, 0.0), place(w - 0.0005, reach), place(w + 0.0005, reach), place(w + 0.0005, 0.0))
                strokes.append("M " + " L ".join(f"{r6(x)} {r6(y)}" for x, y in corners) + " Z")
            w += 0.02
        for v in views:
            self.n += 1
            depth = 5 + max(p[0 if v == "f" else 1] for p in world) + self.n * 1e-5
            self.views[v].append({"id": sid, "bone": bone, "role": "texture", "z": round(depth, 5), "filled": False, "tone": tone, "material": material, "region": region, "kind": "path", "d": " ".join(strokes),
                                  "solid": {"kind": "extruded", "sweep": sweep, "z0": r6(lo), "z1": r6(hi)}})

    def flat(self, sid, bone, pts, material, region, role="detail", tone=0.25, closed=False, filled=False, z=9.0, geo=None, view="e", pen=None):
        """🖋 A flat stroke or patch of the side elevation in world coordinates."""
        self.n += 1
        local, _ = self.frame(bone, pts) if pts else (None, None)
        s = {"id": sid, "bone": bone, "role": role, "z": round(z + self.n * 1e-5, 5), "filled": filled, "tone": tone, "material": material, "region": region}
        s.update(geo if geo else {"kind": "poly", "closed": closed, "points": [[a, b] for a, b in local]})
        if pen:
            s["penMm"] = pen
        self.views[view].append(s)

    def geometry(self):
        """🗂 The three shape lists."""
        return {"elevation": self.views["e"], "front": self.views["f"], "plan": self.views["p"]}


def ccw(pts):
    """🔄 The points in counter-clockwise order."""
    area = sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1] for i in range(len(pts)))
    return list(pts) if area > 0 else list(reversed(pts))


def circle(cx, cy, r, n=20):
    """⭕ A regular polygon standing for a circle, clockwise, as a hole."""
    return [[r6(cx + r * math.cos(-2 * math.pi * k / n)), r6(cy + r * math.sin(-2 * math.pi * k / n))] for k in range(n)]


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """📦 A box solid from bounds in the frame of a beam (u, q, w), of the plate (u, v, w) or in world coordinates."""
    if bone in ("beam-a", "beam-b"):
        oy = H / 2
        ox = 0.0
    elif bone == "plate-b":
        ox, oy = 0.0, 0.0
    else:
        ox, oy = ORIGIN[bone]
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone,
         "size": [r6(hi[0] - lo[0]), r6(hi[1] - lo[1]), r6(hi[2] - lo[2])],
         "transform": {"translation": [r6((lo[0] + hi[0]) / 2 - ox), r6((lo[1] + hi[1]) / 2 - oy), r6((lo[2] + hi[2]) / 2)]}}
    s.update(extra)
    return s


def guide(m, k, bone, side, name):
    """📐 One inclined guide plate between coil and discharge slot: a true 0.8 mm sheet turned 25 degrees."""
    (u0, q0), (u1, q1) = GUIDE
    length, angle = math.hypot(u1 - u0, q1 - q0), math.atan2(q1 - q0, side * (u1 - u0))
    m.body.append({"id": f"{k}-guide-{name}", "kind": "box", "bone": bone, "material": "galvanised-steel", "role": "detail", "tone": 0.55, "size": [r6(length), TS, 2.98], "sheet": True,
                   "transform": {"rotation": [0, 0, r6(math.sin(angle / 2)), r6(math.cos(angle / 2))], "translation": [r6(side * (u0 + u1) / 2), r6((q0 + q1) / 2 - H / 2), 0]}})
    m.prism(f"{k}-guide-{name}", bone, [(side * u0, q0), (side * u1, q1), (side * u1, q1 + 0.001), (side * u0, q0 + 0.001)], -1.49, 1.49, "galvanised-steel", 0.55, "casing", role="detail", solid=False)


def shell(m, k, bone, tone=0.9, flange=0.03, t=TS):
    """🧱 The folded casing as its five flat sheets: back panel, two side walls and the two 30 mm face flanges, so the open face shows what lies inside."""
    m.rect(f"{k}-casing-back", bone, -HALF, HALF, 0, t, -LW, LW, "painted-steel", tone, "casing", sheet=True)
    for side, name in ((-1, "right"), (1, "left")):
        u0, u1 = sorted((side * HALF, side * (HALF - t)))
        m.rect(f"{k}-casing-side-{name}", bone, u0, u1, t, H, -LW, LW, "painted-steel", tone, "casing", sheet=True)
        u0, u1 = sorted((side * (HALF - t), side * (HALF - flange)))
        m.rect(f"{k}-casing-flange-{name}", bone, u0, u1, H - t, H, -LW, LW, "painted-steel", tone, "casing", sheet=True)


def stack_aids(m, hatch=False, foam_half=0.05, bearer_half=BEARER / 2, bearer_views="efp"):
    """🪵 The two softwood bearers and the two foam blocks."""
    for i, zc in enumerate((-REST_Z, REST_Z)):
        m.rect(f"bearer-{i}", "bearers", -BEARER_HALF, BEARER_HALF, 0, BEARER, zc - bearer_half, zc + bearer_half, "softwood", 0.6, "bearers", hatch=("end-grain", "f") if hatch else None, over="ef", views=bearer_views)
        m.rect(f"foam-{i}", "foam", -HALF, HALF, YA + H, YA + H + FOAM, zc - foam_half, zc + foam_half, "pe-foam", 0.78, "foam", hatch=("foam-cells", "ef") if hatch else None, over="ef")


def geometry_and_body_50():
    """🖨 The 1:50 model and drawing: every part of the two beams at its true size."""
    m = Model(50)
    stack_aids(m, hatch=True)
    for k, bone, y0 in BEAMS:
        shell(m, k, bone)
        holes = [circle(0, SPIGOT_Q - H / 2, SPIGOT_R), circle(TUBE_US[0], ROW_Q[0] - H / 2, 0.0085, 10), circle(TUBE_US[4], ROW_Q[1] - H / 2, 0.0085, 10)]
        m.rect(f"{k}-cap-connection", bone, -HALF + TS, HALF - TS, TS, H - TS, -LW, -LW + TS, "painted-steel", 0.88, "casing", holes=holes)
        m.rect(f"{k}-cap-plain", bone, -HALF + TS, HALF - TS, TS, H - TS, LW - TS, LW, "painted-steel", 0.88, "casing", sheet=True)
        m.body.append({"id": f"{k}-plenum", "kind": "extrude", "bone": bone, "material": "galvanised-steel", "role": "detail", "tone": 0.62, "plane": "xy",
                       "profile": [[-PLENUM_HALF, r6(TS - H / 2)], [PLENUM_HALF, r6(TS - H / 2)], [PLENUM_HALF, r6(PLENUM_Q - H / 2)], [-PLENUM_HALF, r6(PLENUM_Q - H / 2)]],
                       "holes": [[[r6(-PLENUM_HALF + TS), r6(2 * TS - H / 2)], [r6(-PLENUM_HALF + TS), r6(PLENUM_Q - TS - H / 2)], [r6(PLENUM_HALF - TS), r6(PLENUM_Q - TS - H / 2)], [r6(PLENUM_HALF - TS), r6(2 * TS - H / 2)]]],
                       "from": r6(-LW + TS), "to": r6(LW - TS)})
        m.rect(f"{k}-plenum", bone, -PLENUM_HALF, PLENUM_HALF, TS, PLENUM_Q, -LW + TS, LW - TS, "galvanised-steel", 0.62, "plenums", role="detail", solid=False)
        for side, name in ((1, "left"), (-1, "right")):
            guide(m, k, bone, side, name)
            a, b = sorted((side * PLENUM_HALF, side * (PLENUM_HALF + 0.01)))
            m.body.append({"id": f"{k}-nozzles-{name}", "kind": "revolve", "bone": bone, "material": "nozzle-plastic", "role": "detail", "tone": 0.25, "profile": [[a, 0.006], [b, 0.006]], "axis": [1, 0, 0],
                           "origin": [0, r6(0.115 - H / 2), -1.45], "repeat": {"count": 59, "translation": [0, 0, 0.05]}})
        m.rect(f"{k}-fin-pack", bone, -PACK_HALF, PACK_HALF, PACK_Q0, PACK_Q1, -PACK_Z, PACK_Z, "aluminium-fin", 0.7, "coils", role="detail", hatch=("fins", "p"))
        for name, z0 in (("connection", -PACK_Z - 0.0015), ("plain", PACK_Z)):
            m.rect(f"{k}-tube-sheet-{name}", bone, -0.15, 0.15, 0.15, 0.203, z0, z0 + 0.0015, "galvanised-steel", 0.5, "coils", role="detail", sheet=True)
        for row, q in enumerate(ROW_Q):
            for i, u in enumerate(TUBE_US):
                m.body.append({"id": f"{k}-tube-{row}-{i}", "kind": "revolve", "bone": bone, "material": "copper", "role": "detail", "tone": 0.42, "profile": [[HEADER_Z, TUBE_R], [1.385, TUBE_R]], "axis": [0, 0, 1], "origin": [u, r6(q - H / 2), 0]})
                m.mark(f"{k}-tube-{row}-{i}", bone, u - TUBE_R, u + TUBE_R, q - TUBE_R, q + TUBE_R, HEADER_Z, 1.385, "copper", "coils", "p", tone=0.42)
            m.body.append({"id": f"{k}-header-{row}", "kind": "revolve", "bone": bone, "material": "copper", "role": "detail", "tone": 0.4, "profile": [[-0.118, STUB_R], [0.118, STUB_R]], "axis": [1, 0, 0], "origin": [0, r6(q - H / 2), HEADER_Z]})
            m.mark(f"{k}-header-{row}", bone, -0.118, 0.118, q - STUB_R, q + STUB_R, HEADER_Z - STUB_R, HEADER_Z + STUB_R, "copper", "coils", "p", tone=0.4)
            u = TUBE_US[0] if row == 0 else TUBE_US[4]
            m.cyl(f"{k}-pipe-{row}", bone, u, q, STUB_R, STUB_Z, HEADER_Z, "copper", 0.4, "coils", role="detail")
            m.cyl(f"{k}-pipe-cap-{row}", bone, u, q, 0.010, STUB_Z - 0.010, STUB_Z + 0.010, "cap-plastic", 0.22, "coils", role="detail")
        for i, u in enumerate(TUBE_US):
            m.body.append({"id": f"{k}-bend-{i}", "kind": "capsule", "bone": bone, "material": "copper", "role": "detail", "tone": 0.42, "p0": [u, r6(ROW_Q[0] - H / 2), 1.385], "p1": [u, r6(ROW_Q[1] - H / 2), 1.385], "r0": TUBE_R, "r1": TUBE_R})
            m.mark(f"{k}-bend-{i}", bone, u - TUBE_R, u + TUBE_R, ROW_Q[0] - TUBE_R, ROW_Q[1] + TUBE_R, 1.379, 1.391, "copper", "coils", "p", tone=0.42)
        m.cyl(f"{k}-spigot", bone, 0, SPIGOT_Q, SPIGOT_R, SPIGOT_Z, -LW + 0.004, "galvanised-steel", 0.6, "casing", bore=SPIGOT_R - 0.001)
        m.cyl(f"{k}-spigot-seal", bone, 0, SPIGOT_Q, SPIGOT_R + 0.004, -1.545, -1.535, "epdm", 0.15, "casing", bore=SPIGOT_R, role="detail", slender=True)
        for i, zc in enumerate(BRACKET_Z):
            for side, name in ((1, "left"), (-1, "right")):
                u0, u1 = sorted((side * HALF, side * (HALF + BRACKET_OUT)))
                m.rect(f"{k}-bracket-{i}-{name}", bone, u0, u1, 0, 0.008, zc - 0.02, zc + 0.02, "galvanised-steel", 0.5, "casing", role="detail")
                m.rod(f"{k}-rod-{i}-{name}", bone, side * ROD_U, zc, 0.004, ROD_Q, 0.016, "zinc-plated-steel", 0.35, "casing")
                m.rod(f"{k}-nut-{i}-{name}", bone, side * ROD_U, zc, 0.0075, 0.008, 0.016, "zinc-plated-steel", 0.3, "casing")
        for i, zc in enumerate(HINGE_Z):
            m.cyl(f"{k}-hinge-{i}", bone, HX, H, 0.004, zc - 0.02, zc + 0.02, "zinc-plated-steel", 0.3, "plates", role="detail")
        m.body.append(box(f"{k}-type-plate", bone, (HALF, 0.08, -1.30), (HALF + 0.0004, 0.13, -1.20), "aluminium", 0.82, role="detail", texture=True, sheet=True))
        m.mark(f"{k}-type-plate", bone, HALF, HALF + 0.0004, 0.08, 0.13, -1.30, -1.20, "aluminium", "casing", "f", tone=0.82)
        for j, q in enumerate((0.115, 0.098)):
            m.mark(f"{k}-type-plate-line-{j}", bone, HALF + 0.0004, HALF + 0.0006, q - 0.0005, q + 0.0005, -1.285, -1.215 - 0.02 * j, "aluminium", "casing", "f", role="texture", pen=0.1)
        m.mark(f"{k}-side-seam", bone, HALF, HALF + 0.0003, 0.1895, 0.1905, -LW, LW, "painted-steel", "casing", "f", tone=0.3, pen=0.13)
        for j, outline in enumerate(SIDE_DUST[k]):
            m.smudge(f"{k}-side-dust-{j}", bone, outline, lambda w, reach: (0.172 - reach - H / 2, w), "u", HALF, HALF + 0.0003, [(HALF, 0), (HALF, H)], "painted-steel", "casing", "f")
        m.mark(f"{k}-tape-remnant", bone, -SPIGOT_R - 0.0006, SPIGOT_R + 0.0006, SPIGOT_Q - SPIGOT_R - 0.0006, SPIGOT_Q + SPIGOT_R + 0.0006, -1.528, -1.504, "aluminium-tape", "casing", "fp", tone=0.4)
    plate_50(m, "a", "beam-a")
    plate_50(m, "b", "plate-b")
    m.body.append(box("b-fin-dent", "beam-b", (0.02, PACK_Q1, 0.35), (0.09, PACK_Q1 + 0.0003, 0.62), "aluminium-fin", 0.45, role="detail", texture=True, sheet=True))
    m.mark("b-fin-dent", "beam-b", 0.02, 0.09, PACK_Q1, PACK_Q1 + 0.0003, 0.35, 0.62, "aluminium-fin", "coils", "p", tone=0.45, hatch=("bent-fins", "p"))
    m.mark("b-fin-dent-2", "beam-b", -0.03, 0.03, PACK_Q1, PACK_Q1 + 0.0003, 0.47, 0.71, "aluminium-fin", "coils", "p", tone=0.45, hatch=("bent-fins", "p"))
    m.body.append(box("b-fin-dent-2", "beam-b", (-0.03, PACK_Q1, 0.47), (0.02, PACK_Q1 + 0.0003, 0.71), "aluminium-fin", 0.45, role="detail", texture=True, sheet=True))
    elevation_marks_50(m)
    return m


def plate_50(m, k, bone):
    """🚪 A perforated front plate at 1:50: the sheet with its six discharge slots and the four 18 mm stiffening folds; fixed in the face of the lower beam, on its hinge bone at the upper one."""
    if bone == "plate-b":
        u0, v1 = 0.0, 0.0
    else:
        u0, v1 = HX, H
    slots = []
    for a, b in ((PLATE_HALF - SLOT_U[1], PLATE_HALF - SLOT_U[0]), (PLATE_HALF + SLOT_U[0], PLATE_HALF + SLOT_U[1])):
        for wa, wb in SLOT_W:
            slots.append([[wa, r6(u0 + a)], [wa, r6(u0 + b)], [wb, r6(u0 + b)], [wb, r6(u0 + a)]])
    yoff = 0.0 if bone == "plate-b" else H / 2
    m.body.append({"id": f"{k}-plate-sheet", "kind": "extrude", "bone": bone, "material": "perforated-steel", "role": "body", "tone": 0.93, "plane": "zx",
                   "profile": [[-1.497, r6(u0)], [1.497, r6(u0)], [1.497, r6(u0 + PLATE_W)], [-1.497, r6(u0 + PLATE_W)]], "holes": slots, "from": r6(v1 - TS - yoff), "to": r6(v1 - yoff)})
    m.rect(f"{k}-plate-sheet", bone, u0, u0 + PLATE_W, v1 - TS, v1, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="e")
    plate_strips(m, k, bone, u0, v1 - TS, v1, SLOT_W, ("perforation", "fp"))
    for name, a, b in (("hinge", 0.0, TS), ("latch", PLATE_W - TS, PLATE_W)):
        m.rect(f"{k}-plate-fold-{name}", bone, u0 + a, u0 + b, v1 - FOLD, v1, -1.497, 1.497, "perforated-steel", 0.86, "plates", role="detail", views="fp", stroked="fp", sheet=True)
    for name, z0 in (("connection", -1.497), ("plain", 1.497 - TS)):
        m.rect(f"{k}-plate-fold-{name}", bone, u0, u0 + PLATE_W, v1 - FOLD, v1, z0, z0 + TS, "perforated-steel", 0.86, "plates", role="detail", stroked="fp", sheet=True)
    for name, edge, inward in (("hinge", PLATE_HALF - SLOT_U[0], 1), ("latch", PLATE_HALF + SLOT_U[0], -1)):
        for j, outline in enumerate(SLOT_DUST[k][name]):
            pts = [(u0 + edge + inward * reach, w) for w, reach in outline]
            m.smudge(f"{k}-slot-dust-{name}-{j}", bone, outline, lambda w, reach: (u0 + edge + inward * reach, w), "v", v1 - yoff - TS - 0.0002, v1 - yoff + 0.0002, [(u0, v1), (u0 + PLATE_W, v1)], "perforated-steel", "plates", "fp")
            for face, lo in (("room", v1 - yoff), ("coil", v1 - yoff - TS - 0.0003)):
                if k == "b" or face == "room":
                    m.body.append({"id": f"{k}-slot-dust-{name}-{j}-{face}", "kind": "extrude", "bone": bone, "material": "perforated-steel", "role": "detail", "tone": 0.6, "plane": "zx", "profile": [[a, b] for a, b in ccw([(r6(w), r6(u)) for u, w in pts])], "from": r6(lo), "to": r6(lo + 0.0003), "texture": True, "sheet": True})


def plate_strips(m, k, bone, u0, v0, v1, slots, hatch=None):
    """🕳 A slotted plate as the front and the plan draw it: the perforated field, the two margins and the bridges between the slots, so the slots stay open."""
    a, b = PLATE_HALF - SLOT_U[1], PLATE_HALF - SLOT_U[0]
    m.rect(f"{k}-plate-field", bone, u0 + b, u0 + PLATE_W - b, v0, v1, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="fp", hatch=hatch)
    for name, c, d in (("hinge", 0.0, a), ("latch", PLATE_W - a, PLATE_W)):
        m.rect(f"{k}-plate-margin-{name}", bone, u0 + c, u0 + d, v0, v1, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="fp")
    ends = [-1.497] + [w for pair in slots for w in pair] + [1.497]
    for name, c, d in (("hinge", a, b), ("latch", PLATE_W - b, PLATE_W - a)):
        for j in range(0, len(ends), 2):
            m.rect(f"{k}-plate-bridge-{name}-{j // 2}", bone, u0 + c, u0 + d, v0, v1, ends[j], ends[j + 1], "perforated-steel", 0.93, "plates", solid=False, views="fp")


def slotted_tray(k, bone, u0, v0, v1, slots, yoff):
    """🕳 A plate with real discharge slots: a polygon in the plate plane with the slots as holes, pushed through its thickness."""
    holes = []
    for a, b in ((PLATE_HALF - SLOT_U[1], PLATE_HALF - SLOT_U[0]), (PLATE_HALF + SLOT_U[0], PLATE_HALF + SLOT_U[1])):
        for wa, wb in slots:
            holes.append([[wa, r6(u0 + a)], [wa, r6(u0 + b)], [wb, r6(u0 + b)], [wb, r6(u0 + a)]])
    return {"id": f"{k}-plate", "kind": "extrude", "bone": bone, "material": "perforated-steel", "role": "body", "tone": 0.93, "plane": "zx",
            "profile": [[-1.497, r6(u0)], [1.497, r6(u0)], [1.497, r6(u0 + PLATE_W)], [-1.497, r6(u0 + PLATE_W)]], "holes": holes, "from": r6(v0 - yoff), "to": r6(v1 - yoff)}


def elevation_marks_50(m):
    """🖋 The hand-drawn lines of the 1:50 side elevation: what the connection ends of the two beams show."""
    for k, bone, y0 in BEAMS:
        cy = y0 + SPIGOT_Q
        lu, lv = 0.0, r6(SPIGOT_Q - H / 2)
        m.flat(f"{k}-spigot-bore", bone, None, "galvanised-steel", "plenums", tone=0.18, filled=True, geo={"kind": "ellipse", "cx": lu, "cy": lv, "rx": 0.056, "ry": 0.056})
        m.flat(f"{k}-spigot-bead", bone, None, "galvanised-steel", "casing", geo={"kind": "ellipse", "cx": lu, "cy": lv, "rx": 0.0595, "ry": 0.0595})
        m.flat(f"{k}-plenum-floor-seen", bone, [(-0.05, 0.02), (0.05, 0.02)], "galvanised-steel", "plenums", role="texture", tone=0.5)
        for j, (u, q) in enumerate(((-0.285, 0.015), (0.285, 0.015), (-0.285, 0.195), (0.285, 0.195))):
            m.flat(f"{k}-cap-rivet-{j}", bone, None, "painted-steel", "casing", geo={"kind": "ellipse", "cx": u, "cy": r6(q - H / 2), "rx": 0.004, "ry": 0.004})
        m.flat(f"{k}-cap-dust", bone, [(-0.26, 0.150), (-0.14, 0.153)], "painted-steel", "casing", role="texture", tone=0.5)
        m.flat(f"{k}-cap-scratch", bone, [(0.16, 0.06), (0.25, 0.10)], "painted-steel", "casing", role="texture", tone=0.45)
        for row, q in enumerate(ROW_Q):
            u = TUBE_US[0] if row == 0 else TUBE_US[4]
            m.flat(f"{k}-pipe-cap-cross-{row}", bone, [(u - 0.006, q), (u + 0.006, q)], "cap-plastic", "coils", role="texture", tone=0.7)
        for side, name in ((1, "left"), (-1, "right")):
            for j in range(3):
                q = ROD_Q + 0.008 + 0.012 * j
                m.flat(f"{k}-rod-thread-{name}-{j}", bone, [(side * ROD_U - 0.004, q), (side * ROD_U + 0.004, q + 0.003)], "zinc-plated-steel", "casing", role="texture", tone=0.6)
    for j, x in enumerate((-0.22, 0.02, 0.21)):
        m.flat(f"bearer-grain-{j}", "bearers", [(x - 0.10, 0.022 + 0.018 * j), (x + 0.11, 0.028 + 0.018 * j)], "softwood", "bearers", role="texture", tone=0.4)
    m.flat("bearer-check", "bearers", [(0.27, 0.03), (0.35, 0.036)], "softwood", "bearers", role="texture", tone=0.3)


def geometry_and_body_100():
    """🖨 The 1:100 model and drawing: sheets stay sheets, the plate is its 18 mm tray, the coil one pack, rods and brackets blocks of 15 mm."""
    m = Model(100)
    stack_aids(m)
    for k, bone, y0 in BEAMS:
        shell(m, k, bone)
        m.rect(f"{k}-cap-connection", bone, -HALF + TS, HALF - TS, TS, H - TS, -LW, -LW + TS, "painted-steel", 0.88, "casing", holes=[circle(0, SPIGOT_Q - H / 2, SPIGOT_R, 16)])
        m.rect(f"{k}-cap-plain", bone, -HALF + TS, HALF - TS, TS, H - TS, LW - TS, LW, "painted-steel", 0.88, "casing", sheet=True)
        m.rect(f"{k}-plenum", bone, -PLENUM_HALF, PLENUM_HALF, TS, PLENUM_Q, -LW + TS, LW - TS, "galvanised-steel", 0.62, "plenums", role="detail",
               holes=[[[r6(-PLENUM_HALF + TS), r6(2 * TS - H / 2)], [r6(-PLENUM_HALF + TS), r6(PLENUM_Q - TS - H / 2)], [r6(PLENUM_HALF - TS), r6(PLENUM_Q - TS - H / 2)], [r6(PLENUM_HALF - TS), r6(2 * TS - H / 2)]]])
        for side, name in ((1, "left"), (-1, "right")):
            guide(m, k, bone, side, name)
        m.rect(f"{k}-coil", bone, -0.145, 0.145, 0.155, 0.20, -1.39, 1.39, "aluminium-fin", 0.7, "coils", role="detail")
        for row, (u, q) in enumerate(((-0.11, 0.166), (0.11, 0.189))):
            m.cyl(f"{k}-pipe-{row}", bone, u, q, 0.010, -1.565, -1.39, "copper", 0.4, "coils", role="detail")
        m.cyl(f"{k}-spigot", bone, 0, SPIGOT_Q, SPIGOT_R, SPIGOT_Z, -LW + 0.004, "galvanised-steel", 0.6, "casing", bore=SPIGOT_R - 0.001)
        for i, zc in enumerate(BRACKET_Z):
            for side, name in ((1, "left"), (-1, "right")):
                u0, u1 = sorted((side * HALF, side * (HALF + 0.025)))
                m.rect(f"{k}-bracket-{i}-{name}", bone, u0, u1, 0, 0.015, zc - 0.02, zc + 0.02, "galvanised-steel", 0.5, "casing", role="detail")
                u0, u1 = sorted((side * (HALF + 0.005), side * (HALF + 0.020)))
                m.rect(f"{k}-rod-{i}-{name}", bone, u0, u1, ROD_Q, 0, zc - 0.0075, zc + 0.0075, "zinc-plated-steel", 0.35, "casing", role="detail")
        m.mark(f"{k}-side-seam", bone, HALF, HALF + 0.0003, 0.1895, 0.1905, -LW, LW, "painted-steel", "casing", "f", tone=0.3, pen=0.13)
        m.flat(f"{k}-spigot-bore", bone, None, "galvanised-steel", "plenums", tone=0.18, filled=True, geo={"kind": "ellipse", "cx": 0.0, "cy": r6(SPIGOT_Q - H / 2), "rx": 0.054, "ry": 0.054})
    long_slots = ((-1.44, 1.44),)
    m.body.append(slotted_tray("a", "beam-a", HX, H - FOLD, H, long_slots, H / 2))
    m.body.append(slotted_tray("b", "plate-b", 0.0, -FOLD, 0.0, long_slots, 0.0))
    m.rect("a-plate", "beam-a", HX, HX + PLATE_W, H - FOLD, H, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="e")
    m.rect("b-plate", "plate-b", 0, PLATE_W, -FOLD, 0, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="e")
    plate_strips(m, "a", "beam-a", HX, H - FOLD, H, long_slots)
    plate_strips(m, "b", "plate-b", 0.0, -FOLD, 0.0, long_slots)
    return m


def geometry_and_body_200():
    """🖨 The 1:200 model and drawing: open shell with its 30 mm flanges, coil pack and plate of 30 mm, bracket blocks of 30 mm."""
    m = Model(200)
    stack_aids(m)
    for k, bone, y0 in BEAMS:
        shell(m, k, bone)
        m.rect(f"{k}-cap-connection", bone, -HALF + TS, HALF - TS, TS, H - TS, -LW, -LW + TS, "painted-steel", 0.88, "casing", holes=[circle(0, SPIGOT_Q - H / 2, SPIGOT_R, 12)])
        m.rect(f"{k}-cap-plain", bone, -HALF + TS, HALF - TS, TS, H - TS, LW - TS, LW, "painted-steel", 0.88, "casing", sheet=True)
        m.rect(f"{k}-coil", bone, -0.15, 0.15, 0.15, 0.18, -LW + TS, LW - TS, "aluminium-fin", 0.7, "coils", role="body")
        m.cyl(f"{k}-spigot", bone, 0, SPIGOT_Q, SPIGOT_R, SPIGOT_Z, -LW + 0.004, "galvanised-steel", 0.6, "casing", bore=SPIGOT_R - 0.001)
        for i, zc in enumerate(BRACKET_Z):
            for side, name in ((1, "left"), (-1, "right")):
                u0, u1 = sorted((side * HALF, side * (HALF + 0.03)))
                m.rect(f"{k}-bracket-{i}-{name}", bone, u0, u1, -0.03, 0.03, zc - 0.03, zc + 0.03, "galvanised-steel", 0.5, "casing")
    long_slots = ((-1.44, 1.44),)
    m.body.append(slotted_tray("a", "beam-a", HX, H - 0.03, H, long_slots, H / 2))
    m.body.append(slotted_tray("b", "plate-b", 0.0, -0.03, 0.0, long_slots, 0.0))
    m.rect("a-plate", "beam-a", HX, HX + PLATE_W, H - 0.03, H, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="e")
    m.rect("b-plate", "plate-b", 0, PLATE_W, -0.03, 0, -1.497, 1.497, "perforated-steel", 0.93, "plates", solid=False, views="e")
    plate_strips(m, "a", "beam-a", HX, H - 0.03, H, long_slots)
    plate_strips(m, "b", "plate-b", 0.0, -0.03, 0.0, long_slots)
    return m


def geometry_and_body_500():
    """🖨 The 1:500 model and drawing: each beam one block, the open plate a leaning slab of 75 mm, the spigots stubs of 75 mm."""
    m = Model(500)
    stack_aids(m, foam_half=0.075, bearer_half=0.075)
    merged = ["casing", "plates", "coils"]
    m.rect("a-block", "beam-a", -HALF, HALF, 0, H, -LW, LW, "painted-steel", 0.9, merged)
    m.rect("b-block", "beam-b", -HALF, HALF, 0, H, -LW, LW, "painted-steel", 0.9, ["casing", "coils"])
    m.rect("b-plate", "plate-b", 0, PLATE_W, -0.075, 0, -1.497, 1.497, "perforated-steel", 0.93, "plates")
    for k, bone, y0 in BEAMS:
        m.cyl(f"{k}-spigot", bone, 0, 0.075, 0.07, -LW - 0.075, -LW, "galvanised-steel", 0.6, "casing")
    return m


def thermal_and_structure(m, plate_ids, casing_ids, coil_q=(PACK_Q0, PACK_Q1), mass_r=None, plate_t=FOLD):
    """🌡 The thermal and structural lists of one scale: closed envelopes of the casings, the plates as sheets, coil packs and plena inside, the emitter patches at the discharge slots; members, bearing pads, the hinge and the centres of mass."""
    f = FEATURE[m.scale]
    th, st = [], []
    for k, bone, y0 in BEAMS:
        th.append(dict(box(f"th-{k}-casing", bone, (-HALF, 0, -LW), (HALF, H - 0.001, LW), "painted-steel", 0.9), region="casing"))
        th.append(dict(box(f"th-{k}-coil", bone, (-PACK_HALF, coil_q[0], -PACK_Z), (PACK_HALF, coil_q[1], PACK_Z), "aluminium-fin", 0.7), region="coils"))
        th.append(dict(box(f"th-{k}-plenum", bone, (-PLENUM_HALF, TS, -LW + TS), (PLENUM_HALF, PLENUM_Q, LW - TS), "galvanised-steel", 0.62), region="plenums"))
        for side, name in ((1, "left"), (-1, "right")):
            uc = side * (SLOT_U[0] + SLOT_U[1]) / 2
            half = max(0.01, f / 2)
            th.append(dict(box(f"th-{k}-outlet-{name}", bone, (uc - half, H, -0.3), (uc + half, H + max(f, 0.004), 0.3), "perforated-steel", 0.5, role="detail"), region="plates", tags=[f"jet-{k}-{name}"]))
        st.append({"id": f"member-{k}", "of": casing_ids[k], "member": bone, "part": "member"})
    th.append(dict(box("th-a-plate", "beam-a", (HX, H - 0.001, -1.497), (HX + PLATE_W, H, 1.497), "perforated-steel", 0.93, sheet=True), region="plates"))
    th.append(dict(box("th-b-plate", "plate-b", (0, -0.001, -1.497), (PLATE_W, 0, 1.497), "perforated-steel", 0.93, sheet=True), region="plates"))
    for i in range(2):
        th.append({"id": f"th-bearer-{i}", "of": f"bearer-{i}", "region": "bearers"})
        th.append({"id": f"th-foam-{i}", "of": f"foam-{i}", "region": "foam"})
        st.append({"id": f"member-bearer-{i}", "of": f"bearer-{i}", "member": "bearers", "part": "member"})
        st.append({"id": f"member-foam-{i}", "of": f"foam-{i}", "member": "foam", "part": "member"})
    st.append({"id": "member-plate-b", "of": plate_ids, "member": "plate-b", "part": "member"})
    pad = max(f, 0.008)
    for i, zc in enumerate((-REST_Z, REST_Z)):
        st.append(dict(box(f"joint-a-bearing-{i}", "beam-a", (-HALF, -pad / 2, zc - 0.04), (HALF, pad / 2, zc + 0.04), "softwood", 0.5, role="detail"), member="beam-a", part="joint"))
        st.append(dict(box(f"joint-b-bearing-{i}", "beam-b", (-HALF, -pad / 2, zc - 0.05), (HALF, pad / 2, zc + 0.05), "pe-foam", 0.5, role="detail"), member="beam-b", part="joint"))
        st.append(dict(box(f"joint-foam-seat-{i}", "foam", (-HALF, YA + H - pad / 2, zc - 0.05), (HALF, YA + H + pad / 2, zc + 0.05), "pe-foam", 0.5, role="detail"), member="foam", part="joint"))
    hr = max(f / 2, 0.006)
    st.append(dict(box("joint-plate-hinge", "plate-b", (-hr, -hr, -1.22), (hr, hr, 1.22), "zinc-plated-steel", 0.5, role="detail"), member="plate-b", part="joint"))
    mr = mass_r if mass_r else max(0.02, f / 2)
    for k, bone, y0 in BEAMS:
        st.append({"id": f"mass-{k}", "kind": "ellipsoid", "bone": bone, "material": "painted-steel", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [0, 0, 0]}, "member": bone, "part": "mass"})
    st.append({"id": "mass-plate-b", "kind": "ellipsoid", "bone": "plate-b", "material": "perforated-steel", "role": "detail", "tone": 0.5, "radii": [plate_t / 2, plate_t / 2, plate_t / 2], "transform": {"translation": [PLATE_HALF, r6(-plate_t / 2), 0]}, "member": "plate-b", "part": "mass"})
    for i, zc in enumerate((-REST_Z, REST_Z)):
        st.append({"id": f"mass-bearer-{i}", "kind": "ellipsoid", "bone": "bearers", "material": "softwood", "role": "detail", "tone": 0.5, "radii": [mr, mr, mr], "transform": {"translation": [0, BEARER / 2, zc]}, "member": "bearers", "part": "mass"})
    return th, st


def volume(m, plate_ids, casing_ids, **kw):
    """🧊 The authored volume of one scale."""
    th, st = thermal_and_structure(m, plate_ids, casing_ids, **kw)
    return {"status": "authored", "denominator": m.scale, "body": m.body, "thermal": th, "structure": st, "decisions": DECISIONS_3D[m.scale]}


exec(open(os.path.join(HERE, "author-used-active-chilled-beam-texts.py"), encoding="utf8").read())

if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print("[DEBUG] beam body " + ", ".join(f"{k} {v:.2f}" for k, v in M_PARTS.items()))
    print(f"[DEBUG] body {M_BODY:.2f} kg, plate {M_PLATE:.2f} kg, beam {M_BEAM:.2f} kg, bearers {M_BEARERS:.2f}, foam {M_FOAM:.2f}, total {M_TOTAL:.2f} kg")
    print(f"[DEBUG] section A {SEC_A:.6f} yc {SEC_YC:.4f} I {SEC_I:.4e}; top {TOP:.4f} xmin {XMIN:.4f}; fins {N_FINS} area {AREA['coils']:.1f}; mix {MIX_C:.2f} C, water {Q_WATER:.0f} W air {Q_AIR:.0f} W, slot {SLOT_M3S:.4f} m3/s; water {WATER_N:.1f} N")
    for s in ("50", "100", "200", "500"):
        v = doc["asset"]["volumes"][s]
        g = doc["asset"]["representations"][s]["geometry"]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])} shapes {len(g['elevation'])}/{len(g['front'])}/{len(g['plan'])}")
