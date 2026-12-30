"""🌬️ Authoritative generator of the used modular air handling unit: every hand-chosen number of the bag filter section and the plug-fan section of a 5000 m3/h unit on their base frames and bearers, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-air-handling-unit"


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂️ A number rounded to the hundredth of a millimetre."""
    return round(v + 0.0, 5)


XF, LF, GAP, LN = 0.08, 0.90, 0.30, 1.50
XN = XF + LF + GAP
XE = XN + LN
XEND = XE + 0.08
YB, BFH, HC, P, HALF = 0.10, 0.10, 1.00, 0.05, 0.50
Y0 = YB + BFH
YT = Y0 + HC
YI0, YI1 = Y0 + P, YT - P
AXY = Y0 + 0.50
TO, TI = 0.001, 0.001
TC = P - TO - TI
BEAR_X = (XF + 0.15, XF + 0.75, XN + 0.20, XN + 1.30)
BEAR_HALF = 0.60
FORK_X = (XN + 0.53, XN + 0.97)
LEG_X = (XN + 0.37, XN + 1.13)
FORK_W, FORK_TIP, HEEL, CARR, MAST_Z, MAST_TOP = 0.12, -0.52, 0.65, 0.70, 0.78, 1.15
LIFT = 0.40
F_RINGS, F_BAYS = (0.0, 0.60, 0.85), ((0.05, 0.60), (0.65, 0.85))
N_RINGS, N_BAYS = (0.0, 0.35, 1.10, 1.45), ((0.05, 0.35), (0.40, 1.10), (1.15, 1.45))
FD = (XF + 0.05, XF + 0.60)
ND = (XN + 0.40, XN + 1.10)
IN_HALF = 0.35
OUT_HZ, OUT_HY = 0.35, 0.25
FL = 0.03
ROWS = ((YI0 + 0.007, YI0 + 0.599), (YI0 + 0.606, YI0 + 0.893))
COLS = ((-0.443, 0.149), (0.156, 0.443))
POCKET_X = (XF + 0.15, XF + 0.65)
DENT_Y, DENT_H, DENT_D = 0.62, 0.07, 0.012
HANDLE_Y = (Y0 + P + 0.25, Y0 + P + 0.60)
HINGE_Y = (Y0 + P + 0.12, Y0 + P + 0.78)
ISO_Y = (0.84, 0.98)
DOOR_OPEN = 95
SET_DOWN = 3.20
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
BONES = {"floor": (0.0, 0.0, 0.0, "plain"), "bearers": (0.0, 0.0, 0.0, "plain"), "stacker": (XN, 0.0, 0.0, "plain"), "stacker-forks": (XN, 0.0, 0.0, "plain"), "carrier": (0.0, 0.0, 0.0, "plain"), "filter-slide": (XF, YB, 0.0, "plain"),
         "filter-section": (XF, YB, 0.0, "plain"), "fan-section": (XN, YB, 0.0, "plain"), "filter-door": (FD[1], YI0, -HALF, "up"), "fan-door": (ND[1], YI0, -HALF, "up")}

PANEL_KG_M2 = 7850 * TO + 7850 * TI + 90 * TC
M_FILTER_PARTS = {"sandwich panels 2.525 m2": 2.525 * PANEL_KG_M2, "aluminium frame 14.6 m at 1.35 kg/m": 19.7, "eight corner pieces": 1.2, "base frame C 100x50x3, 3.6 m at 4.57 kg/m": 16.5,
                  "filter mounting frame": 5.0, "four dust-laden bag filters": 8.0, "flange frame and fabric stub": 2.9, "pressure gauge and hinge halves": 0.7}
M_FAN_PARTS = {"sandwich panels 4.51 m2": 4.51 * PANEL_KG_M2, "aluminium frame 20.8 m at 1.35 kg/m": 28.1, "eight corner pieces": 1.2, "base frame C 100x50x3, 5.7 m at 4.57 kg/m": 26.0,
               "bulkhead 2 mm with inlet cone": 12.1, "impeller 500 mm": 9.5, "motor 2.2 kW, frame 100L": 24.0, "pedestal, skids and four mounts": 12.5, "isolator with cable stub": 1.6, "flange frame and fabric stub": 2.9}
M_FILTER = sum(M_FILTER_PARTS.values())
M_FAN = sum(M_FAN_PARTS.values())
M_FDOOR = 0.495 * PANEL_KG_M2 + 1.2 + 0.9
M_NDOOR = 0.63 * PANEL_KG_M2 + 1.4 + 0.9
M_BEARERS = 4 * 0.1 * 0.1 * 2 * BEAR_HALF * 450.0
M_UNIT = M_FILTER + M_FAN + M_FDOOR + M_NDOOR
M_STACKER, M_FORKS = 62.0, 33.0
M_TOTAL = M_UNIT + M_BEARERS + M_STACKER + M_FORKS
C_AREA = (100 + 2 * 47) * 3e-6
C_I = (3 * 100 ** 3 / 12 + 2 * 47 * 3 * 48.5 ** 2) * 1e-12
FLOW = 5000 / 3600
EXTRACT_C, ROOM_C = 22.0, 15.0
P_IN = 2000.0
RISE = P_IN / (1.2 * 1005 * FLOW)
P_PLATE = 2610.0
THRUST = 270.0


def loc(bone, p):
    """🧭️ A world rest point in the local frame of a bone."""
    bx, by, bz, kind = BONES[bone]
    if kind == "up":
        return [r6(p[1] - by), r6(-(p[0] - bx)), r6(p[2] - bz)]
    return [r6(p[0] - bx), r6(p[1] - by), r6(p[2] - bz)]


def ccw(pts):
    """🔄️ A polygon turned counter-clockwise."""
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1]))
    return pts if area > 0 else pts[::-1]


def circle(cx, cy, r, n=24):
    """⭕️ A regular polygon standing for a circle."""
    return [[r6(cx + r * math.cos(2 * math.pi * k / n)), r6(cy + r * math.sin(2 * math.pi * k / n))] for k in range(n)]


def rect_pts(a0, b0, a1, b1):
    """▭️ The four corners of a rectangle, counter-clockwise."""
    return [[r6(a0), r6(b0)], [r6(a1), r6(b0)], [r6(a1), r6(b1)], [r6(a0), r6(b1)]]


def R(x, y, w, h):
    """🟦️ Rectangle geometry in view coordinates."""
    return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}


def PL(points, closed=True):
    """🔷️ Polygon or polyline geometry in view coordinates."""
    return {"kind": "poly", "closed": closed, "points": [list(p) for p in points]}


def EL(cx, cy, rx, ry=None):
    """🥚️ Ellipse geometry in view coordinates."""
    return {"kind": "ellipse", "cx": cx, "cy": cy, "rx": rx, "ry": rx if ry is None else ry}


def RINGS(*rings):
    """🖼️ A filled outline with holes (even-odd) in view coordinates."""
    return {"kind": "rings", "rings": [[list(p) for p in ring] for ring in rings]}


def moved(geo, dx, dy):
    """🚚️ A view geometry translated and rounded, rings turned into a path."""
    k = geo["kind"]
    if k == "rect":
        return {"kind": "rect", "x": r6(geo["x"] + dx), "y": r6(geo["y"] + dy), "w": r6(geo["w"]), "h": r6(geo["h"])}
    if k == "ellipse":
        return {"kind": "ellipse", "cx": r6(geo["cx"] + dx), "cy": r6(geo["cy"] + dy), "rx": r6(geo["rx"]), "ry": r6(geo["ry"])}
    if k == "poly":
        return {"kind": "poly", "closed": geo["closed"], "points": [[r6(a + dx), r6(b + dy)] for a, b in geo["points"]]}
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r6(a + dx)} {r6(b + dy)}" for a, b in ring) + " Z" for ring in geo["rings"])}


class Model:
    """🧰️ One scale under construction: body, thermal and structure solids and the shapes of the three views."""

    def __init__(self, scale):
        """🆕️ An empty model of one scale."""
        self.scale = scale
        self.body, self.thermal, self.structure = [], [], []
        self.views = {"e": [], "f": [], "p": []}

    def solid(self, sid, bone, mat, tone, geom, region=None, layer=None, member=None, role="body", **flags):
        """🧱️ One body solid in the frame of its bone, with its thermal and structural references."""
        s = {"id": sid, "bone": bone, "material": mat, "role": role, "tone": tone}
        s.update(geom)
        s.update(flags)
        self.body.append(s)
        if region:
            t = {"id": "th-" + sid, "of": sid, "region": region}
            if layer:
                t["layer"] = layer
            self.thermal.append(t)
        if member:
            self.structure.append({"id": "member-" + sid, "of": sid, "member": member, "part": "member"})
        return s

    def shape(self, view, sid, bone, geo, near, tone, mat, region, role="body", filled=True, **extra):
        """✏️ One 2D shape from world view coordinates: elevation (x, y) becomes bone-local, front is (z, y), plan (x, z)."""
        bx, by, _, _ = BONES[bone]
        g = moved(geo, -bx, -by) if view == "e" else moved(geo, 0, 0)
        s = {"id": sid, "bone": bone, "role": role, "z": round(5 + near, 4), "filled": filled, "tone": tone, "material": mat}
        if region:
            s["regions" if isinstance(region, list) else "region"] = region
        s.update(g)
        s.update(extra)
        self.views[view].append(s)
        return s

    def line(self, view, sid, bone, pts, near, region, mat, role="detail", tone=0.25, closed=False):
        """🖋️ An unfilled stroke."""
        return self.shape(view, sid, bone, PL(pts, closed), near, tone, mat, region, role=role, filled=False)

    def door_shape(self, view, sid, bone, lo, hi, near, tone, mat, region, role="body", **extra):
        """🚪️ A box on a door bone as the same extruded solid placement in every view, so that it swings with the door."""
        a, b = loc(bone, lo), loc(bone, hi)
        u0, u1 = sorted((a[0], b[0]))
        v0, v1 = sorted((a[1], b[1]))
        s = {"id": sid, "bone": bone, "role": role, "z": round(5 + near, 4), "filled": True, "tone": tone, "material": mat}
        if region:
            s["regions" if isinstance(region, list) else "region"] = region
        s.update(kind="rect", x=u0, y=v0, w=r6(u1 - u0), h=r6(v1 - v0), solid={"kind": "extruded", "sweep": "w", "z0": r6(lo[2]), "z1": r6(hi[2])})
        s.update(extra)
        self.views[view].append(s)

    def box(self, sid, bone, mat, tone, lo, hi, region=None, views="", shape_id=None, shape_region=None, door_near=None, hatch=None, role="body", nosolid=False, **kw):
        """📦️ An axis-aligned box from its world corners, with its rectangle in the named views."""
        if not nosolid:
            c = [(a + b) / 2 for a, b in zip(lo, hi)]
            sz = [b - a for a, b in zip(lo, hi)]
            if BONES[bone][3] == "up":
                sz = [sz[1], sz[0], sz[2]]
            self.solid(sid, bone, mat, tone, {"kind": "box", "size": [r6(v) for v in sz], "transform": {"translation": loc(bone, c)}}, region=region, role=role, **kw)
        for v in views:
            near = {"e": -lo[2], "f": hi[0], "p": hi[1]}[v]
            extra = {"hatch": hatch[0]} if hatch and v in hatch[1] else {}
            reg = shape_region or region
            if BONES[bone][3] == "up":
                self.door_shape(v, shape_id or sid, bone, lo, hi, near if door_near is None else door_near[v], tone, mat, reg, role=role, **extra)
            else:
                geo = {"e": R(lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]), "f": R(lo[2], lo[1], hi[2] - lo[2], hi[1] - lo[1]), "p": R(lo[0], lo[2], hi[0] - lo[0], hi[2] - lo[2])}[v]
                self.shape(v, shape_id or sid, bone, geo, near, tone, mat, reg, role=role, **extra)

    def cyl(self, sid, bone, mat, tone, axis, c, r, a0, a1, region=None, views="", **kw):
        """🥫️ A cylinder along a world axis through c from a0 to a1, with its rectangle or circle in the named views."""
        i = "xyz".index(axis)
        o = list(c)
        o[i] = a0
        d = [0, 0, 0]
        d[i] = 1
        if BONES[bone][3] == "up":
            d = [d[1], -d[0], d[2]]
        self.solid(sid, bone, mat, tone, {"kind": "revolve", "profile": [[0, r6(r)], [r6(a1 - a0), r6(r)]], "axis": d, "origin": loc(bone, o)}, region=region, **kw)
        lo = [c[k] - r for k in range(3)]
        hi = [c[k] + r for k in range(3)]
        lo[i], hi[i] = a0, a1
        for v in views:
            near = {"e": -lo[2], "f": hi[0], "p": hi[1]}[v]
            if axis == {"e": "z", "f": "x", "p": "y"}[v]:
                geo = {"e": EL(c[0], c[1], r), "f": EL(c[2], c[1], r), "p": EL(c[0], c[2], r)}[v]
            else:
                geo = {"e": R(lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]), "f": R(lo[2], lo[1], hi[2] - lo[2], hi[1] - lo[1]), "p": R(lo[0], lo[2], hi[0] - lo[0], hi[2] - lo[2])}[v]
            self.shape(v, sid, bone, geo, near, tone, mat, region)

    def plate_x(self, sid, bone, mat, tone, x0, x1, y0, y1, z0, z1, holes=(), region=None, layer=None, member=None, **kw):
        """🪟️ A plate or ring standing across the air stream: a rectangle with holes in the (y, z) plane pushed from x0 to x1."""
        _, by, _, _ = BONES[bone]
        outer = rect_pts(y0 - by, z0, y1 - by, z1)
        hs = []
        for h in holes:
            if h[0] == "circle":
                hs.append(circle(h[1] - by, h[2], h[3])[::-1])
            else:
                hs.append(rect_pts(h[0] - by, h[2], h[1] - by, h[3])[::-1])
        geom = {"kind": "extrude", "plane": "yz", "profile": outer, "from": loc(bone, (x0, 0, 0))[0], "to": loc(bone, (x1, 0, 0))[0]}
        if hs:
            geom["holes"] = hs
        self.solid(sid, bone, mat, tone, geom, region=region, layer=layer, member=member, **kw)

    def volume(self, decisions):
        """🧊️ The authored volume of the scale."""
        return {"status": "authored", "denominator": self.scale, "body": self.body, "thermal": self.thermal, "structure": self.structure, "decisions": decisions}

    def geometry(self):
        """🖨️ The three views of the scale."""
        return {"elevation": self.views["e"], "front": self.views["f"], "plan": self.views["p"]}


def front_ring(y0, y1, z0, z1, holes):
    """🖼️ The front-view outline of a plate across the air stream with rectangular or round openings."""
    rings = [rect_pts(z0, y0, z1, y1)]
    for h in holes:
        rings.append(circle(h[2], h[1], h[3]) if h[0] == "circle" else rect_pts(h[2], h[0], h[3], h[1]))
    return RINGS(*rings)


def sandwich(M, pid, bone, lo, hi, axis, outer, views="", tone=0.84, holes=(), door_near=None, single=False):
    """🥪️ A 50 mm sandwich panel: outer sheet 1.0 mm, mineral wool 48 mm, inner sheet 1.0 mm as three nested solids (one solid when single), its outline in the named views."""
    i = "xyz".index(axis)
    if single:
        cuts = [(lo[i], hi[i], "", "coated-steel", None)]
    elif outer > 0:
        cuts = [(lo[i], hi[i] - TC - TO, "-inner", "galvanised-steel", "sheet"), (hi[i] - TC - TO, hi[i] - TO, "-core", "mineral-wool", "core"), (hi[i] - TO, hi[i], "-outer", "coated-steel", "sheet")]
    else:
        cuts = [(lo[i] + TO + TC, hi[i], "-inner", "galvanised-steel", "sheet"), (lo[i] + TO, lo[i] + TO + TC, "-core", "mineral-wool", "core"), (lo[i], lo[i] + TO, "-outer", "coated-steel", "sheet")]
    for a, b, suffix, mat, layer in cuts:
        l2, h2 = list(lo), list(hi)
        l2[i], h2[i] = a, b
        flags = {"sheet": True} if layer in ("sheet",) else {}
        t = tone if mat == "coated-steel" else (0.72 if mat == "galvanised-steel" else 0.9)
        reg = "panels"
        if holes:
            M.plate_x(pid + suffix, bone, mat, t, l2[0], h2[0], lo[1], hi[1], lo[2], hi[2], holes=holes, region=reg, layer=layer, **flags)
        else:
            M.box(pid + suffix, bone, mat, t, l2, h2, region=reg, layer=layer, **flags)
    for v in views:
        near = {"e": -lo[2], "f": hi[0], "p": hi[1]}[v]
        if BONES[bone][3] == "up":
            M.door_shape(v, pid, bone, lo, hi, near if door_near is None else door_near[v], tone, "coated-steel", "panels")
        elif holes and v == "f":
            M.shape(v, pid, bone, front_ring(lo[1], hi[1], lo[2], hi[2], holes), near, tone, "coated-steel", "panels")
        else:
            geo = {"e": R(lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]), "f": R(lo[2], lo[1], hi[2] - lo[2], hi[1] - lo[1]), "p": R(lo[0], lo[2], hi[0] - lo[0], hi[2] - lo[2])}[v]
            M.shape(v, pid, bone, geo, near, tone if not (v == "e" and lo[2] > 0) else 0.6, "coated-steel" if not (v == "e" and lo[2] > 0) else "galvanised-steel", "panels")


def bearers(M, half_x=0.05):
    """🪵️ The four squared timbers across the unit, two under each section."""
    for k, xc in enumerate(BEAR_X):
        M.box(f"bearer-{k}", "bearers", "softwood", 0.62, (xc - half_x, 0.0, -BEAR_HALF), (xc + half_x, YB, BEAR_HALF), region="bearers", views="ep" + ("f" if k == 3 else ""), hatch=("end-grain", "e") if M.scale == 50 else None, member="bearers")


def c_section(side, y0):
    """🧲️ The C 100 x 50 x 3 section of a base rail as (z, y) points, the web on the outer face, the open side towards the middle."""
    zo, zi, zw = side * HALF, side * (HALF - 0.05), side * (HALF - 0.003)
    return [(zo, y0), (zo, y0 + BFH), (zi, y0 + BFH), (zi, y0 + BFH - 0.003), (zw, y0 + BFH - 0.003), (zw, y0 + 0.003), (zi, y0 + 0.003), (zi, y0)]


def c_rail(M, sid, bone, x0, x1, side):
    """🧲️ A longitudinal base rail with its true C 100 x 50 x 3 section, the web on the outer face."""
    prof = [[y, z] for z, y in c_section(side, 0.0)]
    M.solid(sid, bone, "galvanised-steel", 0.6, {"kind": "extrude", "plane": "yz", "profile": ccw([[r6(a), r6(b)] for a, b in prof]), "from": loc(bone, (x0, 0, 0))[0], "to": loc(bone, (x1, 0, 0))[0]}, region="base-frames", member=bone)


def c_cross(M, sid, bone, x0, direction):
    """🧲️ A cross member of the base frame with its true C section, the web towards the end of the section."""
    bx = BONES[bone][0]
    a, b, w = x0 - bx, x0 - bx + direction * 0.05, x0 - bx + direction * 0.003
    prof = [[a, 0], [b, 0], [b, 0.003], [w, 0.003], [w, BFH - 0.003], [b, BFH - 0.003], [b, BFH], [a, BFH]]
    M.solid(sid, bone, "galvanised-steel", 0.6, {"kind": "extrude", "plane": "xy", "profile": ccw([[r6(p), r6(q)] for p, q in prof]), "from": -(HALF - 0.05), "to": HALF - 0.05}, region="base-frames", member=bone)


SECTIONS = (("f", "filter-section", XF, LF, F_RINGS, F_BAYS, 0), ("n", "fan-section", XN, LN, N_RINGS, N_BAYS, 1))


def ring_frame(M, sid, bone, x0, views, w=P):
    """🖼️ One frame ring of the aluminium profile round the cross-section of the casing, w wide."""
    hole = [(Y0 + w, YT - w, -HALF + w, HALF - w)]
    M.plate_x(sid, bone, "aluminium", 0.7, x0, x0 + w, Y0, YT, -HALF, HALF, holes=hole, region="frame", member=bone)
    for v in views:
        geo = {"e": R(x0, Y0, w, HC), "p": R(x0, -HALF, w, 2 * HALF), "f": front_ring(Y0, YT, -HALF, HALF, hole)}[v]
        M.shape(v, sid, bone, geo, {"e": HALF, "f": x0 + w, "p": YT - 0.01}[v], 0.7, "aluminium", "frame")


def stub(M, pre, bone, xf, direction, hy, hz, ragged_side, ragged_top, ragged_bottom):
    """✂️ The sawn fabric stub of a flexible connector: four strips of coated fabric on the flange, one cut running round them (side, top and bottom meet at the corners with one depth), each strip drawn in every view that shows it, also edge-on."""
    bx, by, _, _ = BONES[bone]
    t = 0.0015
    side = [(xf, AXY - hy), (xf, AXY + hy)] + [(xf + direction * d, AXY + hy - f * 2 * hy) for d, f in ragged_side]
    assert ragged_top[0][0] == ragged_top[-1][0] == ragged_side[0][0] and ragged_bottom[0][0] == ragged_bottom[-1][0] == ragged_side[-1][0]
    across = {}
    for name, rag in (("top", ragged_top), ("bottom", ragged_bottom)):
        across[name] = [(-hz - t, xf), (-hz - t, xf + direction * rag[0][0])] + [(-hz + f * 2 * hz, xf + direction * d) for d, f in rag[1:-1]] + [(hz + t, xf + direction * rag[-1][0]), (hz + t, xf)]
    for name, z0 in (("right", -hz - t), ("left", hz)):
        M.solid(f"{pre}-stub-{name}", bone, "connector-fabric", 0.32, {"kind": "extrude", "plane": "xy", "profile": ccw([[r6(a - bx), r6(b - by)] for a, b in side]), "from": r6(z0), "to": r6(z0 + t)}, region="connectors", sheet=True)
    for name, y0 in (("top", AXY + hy), ("bottom", AXY - hy - t)):
        M.solid(f"{pre}-stub-{name}", bone, "connector-fabric", 0.32, {"kind": "extrude", "plane": "zx", "profile": ccw([[r6(a), r6(b - bx)] for a, b in across[name]]), "from": r6(y0 - by), "to": r6(y0 - by + t)}, region="connectors", sheet=True)
        reach = max(d for d, *_ in (ragged_top if name == "top" else ragged_bottom))
        M.shape("e", f"{pre}-stub-{name}", bone, R(min(xf, xf + direction * reach), y0, reach, t), hz + t, 0.32, "connector-fabric", "connectors")
        M.shape("p", f"{pre}-stub-{name}", bone, PL([(b, a) for a, b in across[name]]), y0 + t, 0.32, "connector-fabric", "connectors")
    M.shape("e", f"{pre}-stub-right", bone, PL(side), hz + t, 0.32, "connector-fabric", "connectors")
    reach = max(d for d, _ in ragged_side)
    for name, z0 in (("right", -hz - t), ("left", hz)):
        M.shape("p", f"{pre}-stub-{name}", bone, R(min(xf, xf + direction * reach), z0, reach, t), AXY + hy, 0.32, "connector-fabric", "connectors")
    return side, across["top"]


RAG_IN = ([(0.040, 0.0), (0.028, 0.17), (0.050, 0.36), (0.032, 0.57), (0.046, 0.79), (0.022, 1.0)], [(0.040,), (0.024, 0.22), (0.050, 0.5), (0.030, 0.71), (0.040,)], [(0.022,), (0.046, 0.2), (0.030, 0.45), (0.050, 0.72), (0.022,)])
RAG_OUT = ([(0.034, 0.0), (0.050, 0.24), (0.026, 0.45), (0.044, 0.7), (0.030, 1.0)], [(0.034,), (0.048, 0.3), (0.026, 0.55), (0.040, 0.8), (0.034,)], [(0.030,), (0.046, 0.22), (0.028, 0.5), (0.048, 0.76), (0.030,)])


def door_fittings(M, pre, bone, x0, x1, post_bone):
    """🔑️ Two lever handles at the free edge and two hinges at the hinge edge of an inspection door."""
    near = {"e": HALF + 0.045, "f": x1 + 0.001, "p": YT + 0.001}
    for k, yh in enumerate(HANDLE_Y):
        M.box(f"{pre}-handle-{k}-base", bone, "polyamide", 0.22, (x0 + 0.02, yh - 0.03, -HALF - 0.012), (x0 + 0.065, yh + 0.03, -HALF), region="fittings", views="efp", door_near=near)
        M.box(f"{pre}-handle-{k}-lever", bone, "polyamide", 0.15, (x0 + 0.03, yh - 0.12, -HALF - 0.045), (x0 + 0.055, yh + 0.02, -HALF - 0.012), region="fittings", views="efp", door_near={"e": HALF + 0.046, "f": x1 + 0.002, "p": YT + 0.002})
    for k, hy in enumerate(HINGE_Y):
        M.box(f"{pre}-hinge-{k}-leaf", bone, "polyamide", 0.25, (x1 - 0.03, hy - 0.035, -HALF - 0.014), (x1, hy + 0.035, -HALF), region="fittings", views="efp", door_near=near)
        M.box(f"{pre}-hinge-{k}-post", post_bone, "polyamide", 0.25, (x1, hy - 0.035, -HALF - 0.014), (x1 + 0.03, hy + 0.035, -HALF), region="fittings", views="efp")
        M.cyl(f"{pre}-hinge-{k}-pin", post_bone, "galvanised-steel", 0.5, "y", (x1, 0, -HALF - 0.014), 0.008, hy - 0.04, hy + 0.04, region="fittings", views="ef")


def door_edges(M, y0, y1, spans):
    """🚪️ The outline of each inspection door as a stroke that swings with its leaf, so that the open leaf stays readable edge-on in line drawings."""
    for bone, pre, (x0, x1) in (("filter-door", "fd", spans[0]), ("fan-door", "nd", spans[1])):
        M.door_shape("e", f"{pre}-leaf-edge", bone, (x0, y0, -HALF), (x1, y1, -HALF + P), HALF + 0.0005, 0.25, "coated-steel", "panels", role="detail", filled=False)


def joints_and_masses(M, pads=True):
    """⚖️ The bearing pads of the base frames on the bearers, the hinge joints of the doors and one centre of mass per bone."""
    f = FEATURE[M.scale]
    pad, mr = max(f, 0.008), max(0.02, f / 2)
    for k, xc in enumerate(BEAR_X):
        bone = "filter-section" if k < 2 else "fan-section"
        c = (xc, YB, 0.0)
        M.structure.append({"id": f"joint-bearing-{k}", "kind": "box", "bone": bone, "material": "softwood", "role": "detail", "tone": 0.5, "size": [0.1, r6(pad), 2 * HALF], "transform": {"translation": loc(bone, c)}, "member": bone, "part": "joint"})
    for pre, bone, xh in (("fd", "filter-door", FD[1]), ("nd", "fan-door", ND[1])):
        for k, hy in enumerate(HINGE_Y[:1] if M.scale == 500 else HINGE_Y):
            hs, hh = max(0.04, 2 * f), max(0.07, f)
            M.structure.append({"id": f"joint-{pre}-hinge-{k}", "kind": "box", "bone": bone, "material": "polyamide", "role": "detail", "tone": 0.4, "size": [r6(hh), r6(hs), r6(max(0.04, f))],
                                "transform": {"translation": loc(bone, (xh, hy, -HALF + max(0.04, f) / 2))}, "member": bone, "part": "joint"})
    marks = [("filter-section", "galvanised-steel", (XF + 0.45, YB + 0.52, 0.0)), ("fan-section", "galvanised-steel", (XN + 0.78, YB + 0.50, 0.0)),
             ("filter-door", "coated-steel", ((FD[0] + FD[1]) / 2, AXY, -HALF + 0.025)), ("fan-door", "coated-steel", ((ND[0] + ND[1]) / 2, AXY, -HALF + 0.025))]
    if M.scale == 500:
        marks = marks[:2]
    marks += [("stacker", "stacker-steel", (XN + 0.75, 0.45, 0.74)), ("stacker-forks", "stacker-steel", (XN + 0.75, 0.20, 0.30))]
    marks += [("bearers", "softwood", (xc, YB / 2, 0.0)) for xc in BEAR_X]
    for k, (bone, mat, c) in enumerate(marks):
        M.structure.append({"id": f"mass-{bone}" + (f"-{BEAR_X.index(c[0])}" if bone == "bearers" else ""), "kind": "ellipsoid", "bone": bone, "material": mat, "role": "detail", "tone": 0.5, "radii": [r6(mr)] * 3, "transform": {"translation": loc(bone, c)}, "member": bone, "part": "mass"})


STEEL = ("stacker-steel", 0.36)


def blade(M, sid, x0, x1, tip):
    """🍴️ One fork arm lying across the unit: its top carries the base frame, its underside rises to the tip."""
    prof = [(YB, FORK_TIP), (YB - tip, FORK_TIP), (0.04, -0.20), (0.04, HEEL), (YB, HEEL)]
    M.solid(sid, "stacker-forks", STEEL[0], STEEL[1], {"kind": "extrude", "plane": "yz", "profile": ccw([[r6(a), r6(b)] for a, b in prof]), "from": r6(x0 - XN), "to": r6(x1 - XN)}, region="stacker", member="stacker-forks")
    M.shape("e", sid, "stacker-forks", R(x0, 0.04, x1 - x0, YB - 0.04), -FORK_TIP, STEEL[1], STEEL[0], "stacker")
    M.shape("p", sid, "stacker-forks", R(x0, FORK_TIP, x1 - x0, HEEL - FORK_TIP), YB, STEEL[1], STEEL[0], "stacker")
    if x0 > XN + 0.75:
        M.shape("f", sid, "stacker-forks", PL([(b, a) for a, b in prof]), x1, STEEL[1], STEEL[0], "stacker")


def stacker_50(M):
    """🏗️ The hand stacker of 1:50: straddle legs with load rollers, U-section mast with its hydraulic cylinder, pump, drawbar and castors; the fork carriage with its piston rod slides in the mast."""
    b, f, reg = "stacker", "stacker-forks", "stacker"
    steel, tone = STEEL
    for name, x in (("a", LEG_X[0]), ("b", LEG_X[1])):
        M.box(f"s-leg-{name}", b, steel, tone, (x - 0.04, 0.03, -0.36), (x + 0.04, 0.075, MAST_Z), region=reg, views="ep" + ("f" if name == "b" else ""), member=b)
        for k, xc in enumerate((x - 0.04, x + 0.03)):
            M.box(f"s-leg-{name}-cheek-{k}", b, steel, tone, (xc, 0.02, -0.45), (xc + 0.01, 0.065, -0.36), region=reg, views="ep")
        M.cyl(f"s-roller-{name}", b, "polyamide", 0.2, "x", (0, 0.035, -0.41), 0.035, x - 0.03, x + 0.03, region=reg, views="ep" + ("f" if name == "b" else ""))
    M.box("s-crossbeam", b, steel, tone, (LEG_X[0] + 0.04, 0.03, CARR), (LEG_X[1] - 0.04, 0.11, MAST_Z), region=reg, views="efp", member=b)
    for name, x, d in (("a", XN + 0.47, 1), ("b", XN + 1.03, -1)):
        prof = [(CARR, x), (MAST_Z, x), (MAST_Z, x + d * 0.05), (MAST_Z - 0.01, x + d * 0.05), (MAST_Z - 0.01, x + d * 0.01), (CARR + 0.01, x + d * 0.01), (CARR + 0.01, x + d * 0.05), (CARR, x + d * 0.05)]
        M.solid(f"s-post-{name}", b, steel, tone, {"kind": "extrude", "plane": "zx", "profile": ccw([[r6(q), r6(w - XN)] for q, w in prof]), "from": 0.11, "to": MAST_TOP}, region=reg, member=b)
        lo, hi = min(x, x + d * 0.05), max(x, x + d * 0.05)
        M.shape("e", f"s-post-{name}", b, R(lo, 0.11, hi - lo, MAST_TOP - 0.11), -CARR, tone, steel, reg)
        M.shape("p", f"s-post-{name}", b, R(lo, CARR, hi - lo, MAST_Z - CARR), MAST_TOP, tone, steel, reg)
        if d < 0:
            M.shape("f", f"s-post-{name}", b, R(CARR, 0.11, MAST_Z - CARR, MAST_TOP - 0.11), x, tone, steel, reg)
    M.box("s-top-bar", b, steel, tone, (XN + 0.48, 1.09, CARR + 0.01), (XN + 1.02, MAST_TOP, MAST_Z - 0.01), region=reg, views="ep", member=b)
    M.solid("s-cylinder", b, steel, 0.5, {"kind": "revolve", "profile": [[0, 0.024], [0, 0.034], [0.49, 0.034], [0.49, 0.024], [0, 0.024]], "axis": [0, 1, 0], "origin": [0.75, 0.11, 0.74]}, region=reg)
    M.shape("e", "s-cylinder", b, R(XN + 0.716, 0.11, 0.068, 0.49), -0.706, 0.5, steel, reg)
    M.box("s-pump", b, steel, tone, (XN + 0.67, 0.112, MAST_Z), (XN + 0.83, 0.26, 0.89), region=reg, views="efp")
    M.box("s-castor-plate", b, steel, tone, (XN + 0.45, 0.10, MAST_Z), (XN + 1.05, 0.112, 0.92), region=reg, views="efp")
    for name, x in (("a", XN + 0.50), ("b", XN + 1.00)):
        M.cyl(f"s-castor-{name}", b, "polyamide", 0.2, "x", (0, 0.05, 0.86), 0.05, x - 0.02, x + 0.02, region=reg, views="e" + ("f" if name == "b" else ""))
        M.box(f"s-castor-yoke-{name}", b, steel, tone, (x + 0.02, 0.04, 0.845), (x + 0.03, 0.10, 0.875), region=reg, views="e" + ("f" if name == "b" else ""))
    M.box("s-drawbar", b, steel, tone, (XN + 0.735, 0.26, 0.82), (XN + 0.765, 1.06, 0.85), region=reg, views="efp")
    M.cyl("s-grip", b, "rubber", 0.18, "x", (0, 1.075, 0.835), 0.015, XN + 0.60, XN + 0.90, region=reg, views="efp")
    for name, x in (("a", FORK_X[0]), ("b", FORK_X[1])):
        blade(M, f"s-fork-{name}", x - FORK_W / 2, x + FORK_W / 2, 0.018)
        M.box(f"s-shank-{name}", f, steel, tone, (x - FORK_W / 2, YB, HEEL - 0.03), (x + FORK_W / 2, 0.65, HEEL), region=reg, views="ep" + ("f" if name == "b" else ""), member=f)
    for k, y in enumerate((0.16, 0.57)):
        M.box(f"s-carriage-bar-{k}", f, steel, tone, (XN + 0.47, y, HEEL), (XN + 1.03, y + 0.06, CARR), region=reg, views="efp", member=f)
    M.box("s-rod-head", f, steel, tone, (XN + 0.71, 0.60, CARR), (XN + 0.79, 0.63, 0.77), region=reg, views="ep")
    M.cyl("s-piston-rod", f, "galvanised-steel", 0.75, "y", (XN + 0.75, 0, 0.74), 0.018, 0.13, 0.60, region=reg, views="e")


def stacker_100(M):
    """🏗️ The hand stacker of 1:100: legs with plain rollers, two solid posts under a top bar, cylinder, pump block, castors and drawbar; forks, shanks and two carriage bars."""
    b, f, reg = "stacker", "stacker-forks", "stacker"
    steel, tone = STEEL
    for name, x in (("a", LEG_X[0]), ("b", LEG_X[1])):
        M.box(f"s-leg-{name}", b, steel, tone, (x - 0.04, 0.02, -0.375), (x + 0.04, 0.075, MAST_Z), region=reg, views="ep" + ("f" if name == "b" else ""), member=b)
        M.cyl(f"s-roller-{name}", b, "polyamide", 0.2, "x", (0, 0.035, -0.41), 0.035, x - 0.03, x + 0.03, region=reg, views="ep" + ("f" if name == "b" else ""))
    M.box("s-crossbeam", b, steel, tone, (LEG_X[0] + 0.04, 0.02, CARR), (LEG_X[1] - 0.04, 0.115, MAST_Z), region=reg, views="efp", member=b)
    for name, x in (("a", XN + 0.47), ("b", XN + 0.98)):
        M.box(f"s-post-{name}", b, steel, tone, (x, 0.115, CARR), (x + 0.05, MAST_TOP, MAST_Z), region=reg, views="ep" + ("f" if name == "b" else ""), member=b)
        M.cyl(f"s-castor-{name}", b, "polyamide", 0.2, "x", (0, 0.05, 0.86), 0.05, x, x + 0.05, region=reg, views="e" + ("f" if name == "b" else ""))
    M.box("s-top-bar", b, steel, tone, (XN + 0.52, 1.09, CARR), (XN + 0.98, MAST_TOP, MAST_Z), region=reg, views="ep", member=b)
    M.cyl("s-cylinder", b, steel, 0.5, "y", (XN + 0.75, 0, 0.74), 0.034, 0.115, 0.57, region=reg, views="e")
    M.box("s-chassis", b, steel, tone, (XN + 0.45, 0.10, MAST_Z), (XN + 1.05, 0.16, 0.92), region=reg, views="efp")
    M.box("s-drawbar", b, steel, tone, (XN + 0.735, 0.16, 0.82), (XN + 0.765, 1.06, 0.85), region=reg, views="efp")
    M.box("s-grip", b, "rubber", 0.18, (XN + 0.60, 1.06, 0.82), (XN + 0.90, 1.09, 0.85), region=reg, views="efp")
    for name, x in (("a", FORK_X[0]), ("b", FORK_X[1])):
        blade(M, f"s-fork-{name}", x - FORK_W / 2, x + FORK_W / 2, 0.02)
        M.box(f"s-shank-{name}", f, steel, tone, (x - FORK_W / 2, YB, HEEL - 0.03), (x + FORK_W / 2, 0.65, HEEL), region=reg, views="ep" + ("f" if name == "b" else ""), member=f)
    for k, y in enumerate((0.16, 0.57)):
        M.box(f"s-carriage-bar-{k}", f, steel, tone, (XN + 0.47, y, HEEL), (XN + 1.03, y + 0.06, CARR), region=reg, views="efp", member=f)


def stacker_200(M):
    """🏗️ The hand stacker of 1:200: legs down to the floor, a chassis block, an open mast of two posts and a top bar, one drawbar; two square forks on one carriage plate."""
    b, f, reg = "stacker", "stacker-forks", "stacker"
    steel, tone = STEEL
    for name, x in (("a", LEG_X[0]), ("b", LEG_X[1])):
        M.box(f"s-leg-{name}", b, steel, tone, (x - 0.04, 0, -0.44), (x + 0.04, 0.07, CARR), region=reg, views="ep" + ("f" if name == "b" else ""), member=b)
    M.box("s-chassis", b, steel, tone, (LEG_X[0] - 0.04, 0, CARR), (LEG_X[1] + 0.04, 0.12, 0.90), region=reg, views="efp", member=b)
    for name, x in (("a", XN + 0.47), ("b", XN + 0.97)):
        M.box(f"s-post-{name}", b, steel, tone, (x, 0.12, CARR), (x + 0.06, MAST_TOP, MAST_Z), region=reg, views="ep" + ("f" if name == "b" else ""), member=b)
    M.box("s-top-bar", b, steel, tone, (XN + 0.53, 1.09, CARR), (XN + 0.97, MAST_TOP, MAST_Z), region=reg, views="ep", member=b)
    M.box("s-drawbar", b, steel, tone, (XN + 0.73, 0.12, 0.85), (XN + 0.77, 1.09, 0.89), region=reg, views="efp")
    for name, x in (("a", FORK_X[0]), ("b", FORK_X[1])):
        M.box(f"s-fork-{name}", f, steel, tone, (x - FORK_W / 2, 0.04, FORK_TIP), (x + FORK_W / 2, YB, HEEL), region=reg, views="ep" + ("f" if name == "b" else ""), member=f)
    M.box("s-carriage", f, steel, tone, (XN + 0.47, YB, HEEL - 0.03), (XN + 1.03, 0.65, CARR), region=reg, views="efp", member=f)


def stacker_500(M):
    """🏗️ The hand stacker of 1:500: two legs, one mast block with chassis and drawbar in it, one fork table with its carriage plate."""
    b, f, reg = "stacker", "stacker-forks", "stacker"
    steel, tone = STEEL
    for name, x0, x1 in (("a", XN + 0.36, XN + 0.435), ("b", XN + 1.065, XN + 1.14)):
        M.box(f"s-leg-{name}", b, steel, tone, (x0, 0, -0.44), (x1, 0.075, CARR), region=reg, member=b)
    M.box("s-mast", b, steel, tone, (XN + 0.36, 0, CARR), (XN + 1.14, MAST_TOP, 0.90), region=reg, views="efp", member=b)
    M.box("s-fork-table", f, steel, tone, (XN + 0.435, 0.025, -HALF), (XN + 1.065, YB, CARR), region=reg, views="e", member=f)
    M.shape("p", "s-fork-table", f, R(XN + 0.36, -HALF, 0.78, CARR + HALF), YB, tone, steel, reg)
    M.box("s-carriage", f, steel, tone, (XN + 0.435, YB, CARR - 0.075), (XN + 1.065, 0.65, CARR), region=reg, views="ef", member=f)


def outlet_patch(M, x1=XE):
    """💨️ The outlet patch of the exhaust-air emitter in the discharge opening."""
    pt = max(FEATURE[M.scale], 0.004)
    M.thermal.append({"id": "th-outlet-patch", "kind": "box", "bone": "fan-section", "material": "galvanised-steel", "role": "detail", "tone": 0.5, "size": [r6(pt), 0.3, 0.4],
                      "transform": {"translation": loc("fan-section", (x1 - pt / 2, AXY, 0.0))}, "region": "fan", "tags": ["exhaust-air"]})


def scale_50():
    """🔬️ The 1:50 model (smallest feature 7.5 mm): every profile, panel layer, fitting and trace of the two sections."""
    M = Model(50)
    bearers(M)
    stacker_50(M)
    for pre, bone, a, L, rings, bays, last in SECTIONS:
        c_rail(M, f"{pre}-base-rail-right", bone, a, a + L, -1)
        c_rail(M, f"{pre}-base-rail-left", bone, a, a + L, 1)
        M.shape("e", f"{pre}-base-rail-right", bone, R(a, YB, L, BFH), HALF, 0.6, "galvanised-steel", "base-frames")
        crosses = [(a, 1), (a + L, -1)] + ([(a + 0.75, 1)] if last else [])
        for k, (x, d) in enumerate(crosses):
            c_cross(M, f"{pre}-base-cross-{k}", bone, x, d)
        M.shape("f", f"{pre}-base-cross-1", bone, R(-HALF + 0.05, YB, 2 * HALF - 0.1, BFH), a + L, 0.6, "galvanised-steel", "base-frames")
        for name, side in (("right", -1), ("left", 1)):
            M.shape("f", f"{pre}-base-rail-{name}", bone, PL(c_section(side, YB)), a + L, 0.6, "galvanised-steel", "base-frames")
        for k, x in enumerate(rings):
            ring_frame(M, f"{pre}-ring-{k}", bone, a + x, "ep" + ("f" if k == len(rings) - 1 else ""))
        for name, sy, sz, views in (("top-right", 1, -1, "ep"), ("bottom-right", -1, -1, "e"), ("top-left", 1, 1, "p"), ("bottom-left", -1, 1, "")):
            y0 = YT - P if sy > 0 else Y0
            z0 = -HALF if sz < 0 else HALF - P
            M.box(f"{pre}-rail-{name}", bone, "aluminium", 0.7, (a + P, y0, z0), (a + L - P, y0 + P, z0 + P), region="frame", views=views)
        n = 0
        for ex, sx in ((a, -1), (a + L, 1)):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    lo = [ex - 0.001 if sx < 0 else ex - P, Y0 - 0.001 if sy < 0 else YT - P, -HALF - 0.001 if sz < 0 else HALF - P]
                    hi = [lo[0] + P + 0.001, lo[1] + P + 0.001, lo[2] + P + 0.001]
                    M.box(f"{pre}-corner-{n}", bone, "polyamide", 0.3, lo, hi, region="frame", views=("e" if sz < 0 else "") + ("p" if sy > 0 else "") + ("f" if sx > 0 else ""), role="detail")
                    n += 1
        for j, (b0, b1) in enumerate(bays):
            x0, x1 = a + b0, a + b1
            sandwich(M, f"{pre}-roof-{j}", bone, (x0, YT - P, -HALF + P), (x1, YT, HALF - P), "y", 1, views="p")
            sandwich(M, f"{pre}-floor-{j}", bone, (x0, Y0, -HALF + P), (x1, Y0 + P, HALF - P), "y", -1)
            sandwich(M, f"{pre}-back-{j}", bone, (x0, YI0, HALF - P), (x1, YI1, HALF), "z", 1, views="e")
    sandwich(M, "f-side-1", "filter-section", (XF + 0.65, YI0, -HALF), (XF + 0.85, YI1, -HALF + P), "z", -1, views="e")
    sandwich(M, "n-side-2", "fan-section", (XN + 1.15, YI0, -HALF), (XN + 1.45, YI1, -HALF + P), "z", -1, views="e")
    dented_panel(M, 50)
    sandwich(M, "f-end", "filter-section", (XF, YI0, -HALF + P), (XF + P, YI1, HALF - P), "x", -1, views="f", holes=[(AXY - IN_HALF, AXY + IN_HALF, -IN_HALF, IN_HALF)])
    sandwich(M, "n-end", "fan-section", (XE - P, YI0, -HALF + P), (XE, YI1, HALF - P), "x", 1, views="f", holes=[(AXY - OUT_HY, AXY + OUT_HY, -OUT_HZ, OUT_HZ)])
    sandwich(M, "fd-leaf", "filter-door", (FD[0], YI0, -HALF), (FD[1], YI1, -HALF + P), "z", -1, views="efp", tone=0.86, door_near={"e": HALF, "f": FD[1], "p": YT - 0.01})
    sandwich(M, "nd-leaf", "fan-door", (ND[0], YI0, -HALF), (ND[1], YI1, -HALF + P), "z", -1, views="efp", tone=0.86, door_near={"e": HALF, "f": ND[1], "p": YT - 0.01})
    M.structure.append({"id": "member-fd-leaf", "of": "fd-leaf-core", "member": "filter-door", "part": "member"})
    M.structure.append({"id": "member-nd-leaf", "of": "nd-leaf-core", "member": "fan-door", "part": "member"})
    door_fittings(M, "fd", "filter-door", FD[0], FD[1], "filter-section")
    door_fittings(M, "nd", "fan-door", ND[0], ND[1], "fan-section")
    filter_bank_50(M)
    fan_set_50(M)
    for pre, bone, xa, xb, hy, hz, d, rag in (("f", "filter-section", XF - FL, XF, IN_HALF, IN_HALF, -1, RAG_IN), ("n", "fan-section", XE, XE + FL, OUT_HY, OUT_HZ, 1, RAG_OUT)):
        M.plate_x(f"{pre}-flange", bone, "galvanised-steel", 0.68, xa, xb, AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, holes=[(AXY - hy, AXY + hy, -hz, hz)], region="connectors")
        M.shape("e", f"{pre}-flange", bone, R(xa, AXY - hy - FL, FL, 2 * (hy + FL)), hz + FL, 0.68, "galvanised-steel", "connectors")
        M.shape("p", f"{pre}-flange", bone, R(xa, -hz - FL, FL, 2 * (hz + FL)), AXY + hy + FL, 0.68, "galvanised-steel", "connectors")
        if d > 0:
            M.shape("f", f"{pre}-flange", bone, front_ring(AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, [(AXY - hy, AXY + hy, -hz, hz)]), xb, 0.68, "galvanised-steel", "connectors")
        stub(M, pre, bone, xa if d < 0 else xb, d, hy, hz, *rag)
    M.box("n-isolator", "fan-section", "polyamide", 0.5, (XN + 1.33, ISO_Y[0], -HALF - 0.07), (XN + 1.43, ISO_Y[1], -HALF), region="fittings", views="efp")
    M.cyl("n-isolator-knob", "fan-section", "polyamide", 0.18, "z", (XN + 1.38, 0.91, 0), 0.0225, -HALF - 0.10, -HALF - 0.07, region="fittings", views="efp")
    M.cyl("n-cable-stub", "fan-section", "cable-sheath", 0.12, "y", (XN + 1.38, 0, -HALF - 0.035), 0.009, 0.74, 0.84, region="fittings", views="efp")
    M.box("n-plate-ghost", "fan-section", "label-ghost", 0.93, (XN + 1.18, 0.82, -HALF - 0.0004), (XN + 1.30, 0.90, -HALF), role="detail", texture=True, sheet=True)
    M.box("f-manometer", "filter-section", "polyamide", 0.45, (XF + 0.69, 0.78, -HALF - 0.03), (XF + 0.81, 0.94, -HALF), region="fittings", views="efp")
    for k, (lo, hi) in enumerate((((XF + LF, YT - 0.03, -0.42), (XF + LF + 0.002, YT - 0.021, -0.05)), ((XF + LF, 0.60, -0.48), (XF + LF + 0.002, 1.05, -0.471)), ((XF + LF, Y0 + 0.02, 0.10), (XF + LF + 0.002, Y0 + 0.029, 0.44)))):
        M.box(f"f-gasket-{k}", "filter-section", "sealing-foam", 0.2, lo, hi, views="f", role="detail", texture=True)
    outlet_patch(M)
    joints_and_masses(M)
    details_50(M)
    return M


def dented_panel(M, scale, x0=0.05, x1=0.35, ya=YI0, yb=YI1):
    """🔨️ The fixed panel beside the fan door with its horizontal dent: a crease pressed into the outer sheet and the wool over the width of the panel."""
    bone, by = "fan-section", YB
    d = DENT_D if scale == 50 else 0.015
    zo = -HALF
    line = [(ya - by, zo), (DENT_Y - DENT_H - by, zo), (DENT_Y - by, zo + d), (DENT_Y + DENT_H - by, zo), (yb - by, zo)]
    def band(a, b):
        """🧵️ The profile between the dented line shifted inwards by a and by b."""
        return ccw([[r6(y), r6(z + a)] for y, z in line] + [[r6(y), r6(z + b)] for y, z in line[::-1]])
    flat = lambda a, b: ccw([[r6(y), r6(z + a)] for y, z in line] + [[r6(yb - by), r6(zo + b)], [r6(ya - by), r6(zo + b)]])
    if scale == 50:
        M.solid("n-side-0-outer", bone, "coated-steel", 0.84, {"kind": "extrude", "plane": "yz", "profile": band(0, TO), "from": x0, "to": x1}, region="panels", layer="sheet", sheet=True)
        M.solid("n-side-0-core", bone, "mineral-wool", 0.9, {"kind": "extrude", "plane": "yz", "profile": flat(TO, TO + TC), "from": x0, "to": x1}, region="panels", layer="core")
        M.box("n-side-0-inner", bone, "galvanised-steel", 0.72, (XN + x0, YI0, zo + TO + TC), (XN + x1, YI1, zo + P), region="panels", layer="sheet", sheet=True)
    else:
        M.solid("n-side-0", bone, "coated-steel", 0.84, {"kind": "extrude", "plane": "yz", "profile": flat(0, P), "from": x0, "to": x1}, region="panels")
    M.shape("e", "n-side-0", bone, R(XN + x0, ya, x1 - x0, yb - ya), HALF, 0.84, "coated-steel", "panels")


def filter_bank_50(M):
    """🧺️ The filter wall: mounting frame, four header frames (one full, two half, one quarter cell) and their bag pockets as wedges."""
    bone = "filter-section"
    holes = [(ROWS[r][0] + 0.015, ROWS[r][1] - 0.015, COLS[c][0] + 0.015, COLS[c][1] - 0.015) for r in range(2) for c in range(2)]
    M.plate_x("f-filter-wall", bone, "galvanised-steel", 0.66, XF + 0.10, XF + 0.125, YI0, YI1, -HALF + P, HALF - P, holes=holes, region="filters")
    M.shape("e", "f-filter-wall", bone, R(XF + 0.10, YI0, 0.025, YI1 - YI0), HALF - P, 0.66, "galvanised-steel", "filters")
    M.shape("f", "f-filter-wall", bone, front_ring(YI0, YI1, -HALF + P, HALF - P, holes), XF + 0.125, 0.66, "galvanised-steel", "filters")
    for r, (y0, y1) in enumerate(ROWS):
        for c, (z0, z1) in enumerate(COLS):
            hid = f"f-header-{r}{c}"
            hole = [(y0 + 0.02, y1 - 0.02, z0 + 0.02, z1 - 0.02)]
            M.plate_x(hid, bone, "galvanised-steel", 0.7, XF + 0.125, XF + 0.15, y0, y1, z0, z1, holes=hole, region="filters")
            if c == 0:
                M.shape("e", hid, bone, R(XF + 0.125, y0, 0.025, y1 - y0), -z0, 0.7, "galvanised-steel", "filters")
            M.shape("f", hid, bone, front_ring(y0, y1, z0, z1, hole), XF + 0.15, 0.7, "galvanised-steel", "filters")
            n = 6 if z1 - z0 > 0.4 else 3
            pw = (z1 - z0 - 0.04) / n
            for k in range(n):
                zc = z0 + 0.02 + pw * (k + 0.5)
                prof = [[zc - pw / 2 + 0.002, POCKET_X[0] - XF], [zc + pw / 2 - 0.002, POCKET_X[0] - XF], [zc + 0.006, POCKET_X[1] - XF], [zc - 0.006, POCKET_X[1] - XF]]
                pid = f"f-pocket-{r}{c}-{k}"
                M.solid(pid, bone, "filter-media", 0.5, {"kind": "extrude", "plane": "zx", "profile": ccw([[r6(p), r6(q)] for p, q in prof]), "from": r6(y0 + 0.02 - YB), "to": r6(y1 - 0.02 - YB)}, region="filters")
                if c == 0 and k == 0:
                    M.shape("e", pid, bone, R(POCKET_X[0], y0 + 0.02, POCKET_X[1] - POCKET_X[0], y1 - y0 - 0.04), -(zc - pw / 2), 0.5, "filter-media", "filters", hatch="filter-dust")
                M.shape("f", pid, bone, R(zc - pw / 2 + 0.002, y0 + 0.02, pw - 0.004, y1 - y0 - 0.04), POCKET_X[1], 0.5, "filter-media", "filters")


CONE = [(0.0, 0.25), (0.03, 0.21), (0.07, 0.18), (0.124, 0.166)]
SHROUD = [(0.0, 0.170), (0.02, 0.175), (0.04, 0.20), (0.06, 0.25)]


def mirrored(x0, profile):
    """🪞️ The side view of a body of revolution about the fan axis from its outer profile."""
    return [(x0 + a, AXY + r) for a, r in profile] + [(x0 + a, AXY - r) for a, r in profile[::-1]]


def fan_set_50(M):
    """🌀️ The plug fan: bulkhead with inlet cone, free-running backward-curved impeller, motor on its pedestal on skids and rubber mounts."""
    bone, reg = "fan-section", "fan"
    ax = loc(bone, (0, AXY, 0))[1]
    M.plate_x("n-bulkhead", bone, "galvanised-plate", 0.64, XN + 0.374, XN + 0.376, YI0, YI1, -HALF + P, HALF - P, holes=[("circle", AXY, 0.0, 0.25)], region=reg, sheet=True)
    M.shape("f", "n-bulkhead", bone, R(-HALF + P, YI0, 2 * (HALF - P), YI1 - YI0), XN + 0.376, 0.5, "galvanised-steel", reg)
    M.line("e", "n-bulkhead", bone, [(XN + 0.375, YI0), (XN + 0.375, AXY - 0.25)], HALF - P, reg, "galvanised-steel", tone=0.3)
    M.line("e", "n-bulkhead-top", bone, [(XN + 0.375, AXY + 0.25), (XN + 0.375, YI1)], HALF - P, reg, "galvanised-steel", tone=0.3)
    inner = [(a, r - 0.002) for a, r in CONE[::-1]]
    M.solid("n-inlet-cone", bone, "galvanised-steel", 0.68, {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in CONE + inner + CONE[:1]], "axis": [1, 0, 0], "origin": [r6(0.376), ax, 0]}, region=reg)
    M.shape("e", "n-inlet-cone", bone, PL(mirrored(XN + 0.376, CONE)), 0.25, 0.68, "galvanised-steel", reg)
    inner = [(a + 0.003 * (1 if k < 3 else 0), r - 0.003 * (0 if k == 0 else 1)) for k, (a, r) in enumerate(SHROUD[::-1])]
    M.solid("n-shroud", bone, "painted-steel", 0.55, {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in SHROUD + inner + SHROUD[:1]], "axis": [1, 0, 0], "origin": [r6(0.47), ax, 0]}, region=reg)
    M.shape("e", "n-shroud", bone, PL(mirrored(XN + 0.47, SHROUD)), 0.251, 0.55, "painted-steel", reg)
    phi = math.atan2(-0.25 * math.sin(math.radians(35)), 0.25 * math.cos(math.radians(35)) - 0.17)
    mid = ((0.17 + 0.25 * math.cos(math.radians(35))) / 2, -0.25 * math.sin(math.radians(35)) / 2)
    chord = math.hypot(0.25 * math.cos(math.radians(35)) - 0.17, 0.25 * math.sin(math.radians(35)))
    M.solid("n-blades", bone, "painted-steel", 0.5, {"kind": "box", "size": [0.14, r6(chord), 0.003], "transform": {"rotation": [r6(math.sin(phi / 2)), 0, 0, r6(math.cos(phi / 2))], "translation": [0.60, r6(ax + mid[0]), r6(mid[1])]},
                                                      "repeat": {"count": 7, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / 7), "origin": [0.60, ax, 0]}}, region=reg, sheet=True)
    M.shape("e", "n-blades", bone, R(XN + 0.53, AXY - 0.25, 0.14, 0.5), 0.25, 0.5, "painted-steel", reg)
    M.cyl("n-backplate", bone, "painted-steel", 0.55, "x", (0, AXY, 0), 0.25, XN + 0.67, XN + 0.674, region=reg, sheet=True)
    M.shape("f", "n-backplate", bone, EL(0, AXY, 0.25), XN + 0.674, 0.55, "painted-steel", reg)
    M.cyl("n-hub", bone, "painted-steel", 0.45, "x", (0, AXY, 0), 0.05, XN + 0.60, XN + 0.70, region=reg, views="e")
    M.cyl("n-motor-body", bone, "motor-casing", 0.4, "x", (0, AXY, 0), 0.095, XN + 0.70, XN + 1.00, region="motor", views="e")
    M.cyl("n-motor-cowl", bone, "motor-casing", 0.36, "x", (0, AXY, 0), 0.10, XN + 1.00, XN + 1.06, region="motor", views="ef")
    M.box("n-terminal-box", bone, "motor-casing", 0.42, (XN + 0.80, AXY + 0.085, -0.055), (XN + 0.91, AXY + 0.155, 0.055), region="motor", views="ef")
    for k, x in enumerate((XN + 0.74, XN + 0.88)):
        M.box(f"n-motor-foot-{k}", bone, "motor-casing", 0.4, (x, AXY - 0.10, -0.08), (x + 0.04, AXY - 0.085, 0.08), region="motor", views="e" + ("f" if k else ""))
    yb, yt = YI0 + 0.06, AXY - 0.108
    M.box("n-pedestal-top", bone, "painted-steel", 0.5, (XN + 0.70, yt, -0.12), (XN + 1.02, AXY - 0.10, 0.12), region=reg, views="f")
    side = [(XN + 0.66, yb), (XN + 1.06, yb), (XN + 1.02, yt), (XN + 0.70, yt)]
    for name, z0 in (("right", -0.12), ("left", 0.115)):
        M.solid(f"n-pedestal-side-{name}", bone, "painted-steel", 0.5, {"kind": "extrude", "plane": "xy", "profile": ccw([[r6(a - XN), r6(b - YB)] for a, b in side]), "from": z0, "to": r6(z0 + 0.005)}, region=reg, sheet=True)
    M.shape("e", "n-pedestal-side-right", bone, PL(side[:2] + [(XN + 1.02, AXY - 0.10), (XN + 0.70, AXY - 0.10)]), 0.12, 0.5, "painted-steel", reg)
    for name, z0 in (("right", -0.14), ("left", 0.10)):
        M.box(f"n-skid-{name}", bone, "painted-steel", 0.46, (XN + 0.62, YI0 + 0.03, z0), (XN + 1.10, yb, z0 + 0.04), region=reg, views=("e" if z0 < 0 else "") + "f")
    k = 0
    for x in (XN + 0.66, XN + 1.06):
        for z in (-0.12, 0.12):
            M.cyl(f"n-mount-{k}", bone, "rubber", 0.2, "y", (x, 0, z), 0.025, YI0, YI0 + 0.03, region=reg, views=("e" if z < 0 else "") + ("f" if x > XN + 1 else ""))
            k += 1


def details_50(M):
    """🖋️ The hand line work of 1:50, each view on its own: creases, seams, fins, grooves, ghosts and dust."""
    f, n = "filter-section", "fan-section"
    x0, x1 = XN + 0.05, XN + 0.35
    M.line("e", "dent-crease-top", n, [(x0 + 0.01, DENT_Y + DENT_H), (x0 + 0.11, DENT_Y + DENT_H + 0.006), (x0 + 0.22, DENT_Y + DENT_H - 0.004), (x1 - 0.01, DENT_Y + DENT_H + 0.002)], HALF + 0.002, "panels", "coated-steel")
    M.line("e", "dent-crease-floor", n, [(x0 + 0.005, DENT_Y - 0.004), (x0 + 0.10, DENT_Y + 0.005), (x0 + 0.20, DENT_Y - 0.006), (x1 - 0.005, DENT_Y + 0.003)], HALF + 0.002, "panels", "coated-steel", tone=0.15)
    M.line("e", "dent-crease-bottom", n, [(x0 + 0.01, DENT_Y - DENT_H), (x0 + 0.13, DENT_Y - DENT_H - 0.005), (x0 + 0.24, DENT_Y - DENT_H + 0.004), (x1 - 0.01, DENT_Y - DENT_H)], HALF + 0.002, "panels", "coated-steel")
    for k, (a, b) in enumerate(((0.09, 0.03), (0.17, -0.02), (0.25, 0.025))):
        M.line("e", f"dent-buckle-{k}", n, [(x0 + a, DENT_Y + 0.02), (x0 + a + b, DENT_Y - 0.03)], HALF + 0.002, "panels", "coated-steel", role="texture", tone=0.4)
    for k, xa in enumerate((FORK_X[0] - 0.04, FORK_X[1] + 0.01)):
        M.line("e", f"fork-scratch-{k}", n, [(xa, YB + 0.012), (xa + 0.07, YB + 0.02), (xa + 0.12, YB + 0.014)], HALF + 0.002, "base-frames", "galvanised-steel", role="texture", tone=0.35)
    M.line("e", "plate-ghost", n, [(XN + 1.18, 0.82), (XN + 1.30, 0.82), (XN + 1.30, 0.90), (XN + 1.18, 0.90)], HALF + 0.002, "panels", "coated-steel", tone=0.45, closed=True)
    for k, x in enumerate((XN + 1.19, XN + 1.29)):
        M.shape("e", f"plate-rivet-hole-{k}", n, EL(x, 0.86, 0.004), HALF + 0.003, 0.1, "coated-steel", "panels", role="detail", filled=False)
    M.line("e", "manometer-window", f, [(XF + 0.71, 0.81), (XF + 0.79, 0.81), (XF + 0.79, 0.92), (XF + 0.71, 0.92)], HALF + 0.032, "fittings", "polyamide", closed=True)
    M.line("e", "manometer-tube", f, [(XF + 0.725, 0.83), (XF + 0.775, 0.90)], HALF + 0.032, "fittings", "polyamide", role="texture")
    M.line("e", "isolator-pointer", n, [(XN + 1.38, 0.91), (XN + 1.38, 0.93)], HALF + 0.101, "fittings", "polyamide", tone=0.8)
    for pre, bone, a, L in (("f", f, XF, LF), ("n", n, XN, LN)):
        M.line("e", f"{pre}-groove-top", bone, [(a + P, YT - 0.012), (a + L - P, YT - 0.012)], HALF + 0.002, "frame", "aluminium", role="texture", tone=0.45)
        M.line("e", f"{pre}-groove-bottom", bone, [(a + P, Y0 + 0.012), (a + L - P, Y0 + 0.012)], HALF + 0.002, "frame", "aluminium", role="texture", tone=0.45)
        for name, z in (("right", -HALF + 0.012), ("left", HALF - 0.012)):
            M.line("p", f"{pre}-groove-{name}", bone, [(a + P, z), (a + L - P, z)], YT + 0.002, "frame", "aluminium", role="texture", tone=0.45)
        M.line("f", f"{pre}-groove-ring", bone, [(-HALF + 0.012, Y0 + 0.012), (HALF - 0.012, Y0 + 0.012), (HALF - 0.012, YT - 0.012), (-HALF + 0.012, YT - 0.012)], a + L + 0.0005, "frame", "aluminium", role="texture", tone=0.45, closed=True)
        for k, z in enumerate((-0.30, 0.30)):
            M.shape("f", f"{pre}-base-bolt-{k}", bone, EL(z, YB + 0.05, 0.009), a + L + 0.0005, 0.2, "galvanised-steel", "base-frames", role="detail", filled=False)
    for r, (y0, y1) in enumerate(ROWS):
        for k in range(1, 4 if r == 0 else 2):
            y = y0 + (y1 - y0) * k / (4 if r == 0 else 2)
            M.line("e", f"pocket-seam-{r}-{k}", f, [(POCKET_X[0] + 0.01, y), (POCKET_X[1] - 0.02, y)], 0.424, "filters", "filter-media", role="texture", tone=0.3)
        for c, (z0, z1) in enumerate(COLS):
            cnt = 6 if z1 - z0 > 0.4 else 3
            pw = (z1 - z0 - 0.04) / cnt
            for k in range(cnt):
                zc = z0 + 0.02 + pw * (k + 0.5)
                M.line("f", f"pocket-tip-{r}{c}-{k}", f, [(zc, y0 + 0.03), (zc, y1 - 0.03)], POCKET_X[1] + 0.001, "filters", "filter-media", tone=0.3)
    for k, dy in enumerate((-0.06, -0.02, 0.02, 0.06)):
        M.line("e", f"motor-fin-{k}", n, [(XN + 0.72, AXY + dy), (XN + 0.98, AXY + dy)], 0.096, "motor", "motor-casing", role="texture", tone=0.2)
    for k in range(5):
        xa = XN + 0.545 + 0.025 * k
        M.line("e", f"blade-edge-{k}", n, [(xa, AXY - 0.24), (xa + 0.012, AXY), (xa, AXY + 0.24)], 0.2505, "fan", "painted-steel", role="texture", tone=0.25)
    M.line("e", "backplate-edge", n, [(XN + 0.672, AXY - 0.25), (XN + 0.672, AXY + 0.25)], 0.2505, "fan", "painted-steel", tone=0.2)
    M.line("e", "pedestal-top-edge", n, [(XN + 0.70, AXY - 0.108), (XN + 1.02, AXY - 0.108)], 0.121, "fan", "painted-steel", tone=0.25)
    M.shape("f", "wheel-rim", n, EL(0, AXY, 0.25), XN + 0.6745, 0.25, "painted-steel", "fan", role="detail", filled=False)
    for k, z in enumerate((-0.12, 0.12)):
        M.line("f", f"pedestal-edge-{k}", n, [(z, YI0 + 0.06), (z, AXY - 0.108)], XN + 1.0605, "fan", "painted-steel")
    door_edges(M, YI0, YI1, (FD, ND))
    for k, r in enumerate((0.035, 0.065)):
        M.shape("f", f"cowl-slot-{k}", n, EL(0, AXY, r), XN + 1.061, 0.15, "motor-casing", "motor", role="texture", filled=False)
    for k, (sz, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        M.shape("f", f"flange-bolt-{k}", n, EL(sz * (OUT_HZ + 0.015), AXY + sy * (OUT_HY + 0.015), 0.005), XE + FL + 0.001, 0.15, "galvanised-steel", "connectors", role="detail", filled=False)
    for k, xc in enumerate(BEAR_X):
        M.line("e", f"bearer-ring-{k}", "bearers", [(xc - 0.03, 0.02), (xc + 0.015, 0.045), (xc - 0.012, 0.082)], BEAR_HALF + 0.001, "bearers", "softwood", role="texture", tone=0.35)
    for k, (za, zb, y) in enumerate(((-0.56, -0.2, 0.03), (-0.1, 0.33, 0.062), (0.2, 0.57, 0.035))):
        M.line("f", f"bearer-grain-{k}", "bearers", [(za, y), (zb, y + 0.006)], BEAR_X[3] + 0.051, "bearers", "softwood", role="texture", tone=0.35)
    for pre, bone, xa, d in (("f", f, XF - FL, -1), ("n", n, XE + FL, 1)):
        hy = IN_HALF if d < 0 else OUT_HY
        for k, fy in enumerate((0.3, 0.68)):
            y = AXY - hy + fy * 2 * hy
            M.line("e", f"{pre}-stub-fold-{k}", bone, [(xa, y), (xa + d * 0.022, y + 0.012)], 0.3525, "connectors", "connector-fabric", role="texture", tone=0.6)
        for k, z in enumerate((-0.17, 0.12)):
            M.line("p", f"{pre}-stub-fold-{k}", bone, [(xa, z), (xa + d * 0.02, z + 0.014)], AXY + hy + 0.002, "connectors", "connector-fabric", role="texture", tone=0.6)
    for k, (xa, za, xb, zb) in enumerate(((XF + 0.2, -0.3, XF + 0.52, -0.24), (XN + 0.5, 0.1, XN + 1.0, 0.16), (XN + 1.2, -0.2, XN + 1.42, -0.17))):
        M.line("p", f"roof-dust-{k}", f if k == 0 else n, [(xa, za), (xb, zb)], YT + 0.002, "panels", "coated-steel", role="texture", tone=0.5)


def base_ring(M, pre, bone, a, L):
    """🧲️ The base frame of a section as one ring of 50 x 100 mm bars."""
    outer = rect_pts(-HALF, 0, HALF, L)
    hole = rect_pts(-HALF + 0.05, 0.05, HALF - 0.05, L - 0.05)[::-1]
    M.solid(f"{pre}-base", bone, "galvanised-steel", 0.6, {"kind": "extrude", "plane": "zx", "profile": outer, "holes": [hole], "from": 0, "to": BFH}, region="base-frames", member=bone)
    M.shape("e", f"{pre}-base", bone, R(a, YB, L, BFH), HALF, 0.6, "galvanised-steel", "base-frames")
    M.shape("f", f"{pre}-base", bone, R(-HALF, YB, 2 * HALF, BFH), a + L, 0.6, "galvanised-steel", "base-frames")


W100 = 0.06


def scale_100():
    """🔎️ The 1:100 model (smallest feature 15 mm): frame rings drawn 60 mm wide, single panels over the full width, one block per handle and hinge."""
    M = Model(100)
    w = W100
    ya, yb = Y0 + w, YT - w
    bearers(M)
    stacker_100(M)
    for pre, bone, a, L, rings, bays, last in SECTIONS:
        base_ring(M, pre, bone, a, L)
        edges = []
        for k, x in enumerate(rings):
            x0 = a if k == 0 else (a + L - w if k == len(rings) - 1 else a + x - 0.005)
            edges.append(x0)
            ring_frame(M, f"{pre}-ring-{k}", bone, x0, "ep" + ("f" if k == len(rings) - 1 else ""), w)
        for j in range(len(rings) - 1):
            x0, x1 = edges[j] + w, edges[j + 1]
            sandwich(M, f"{pre}-roof-{j}", bone, (x0, yb, -HALF), (x1, YT, HALF), "y", 1, views="ep", single=True)
            sandwich(M, f"{pre}-floor-{j}", bone, (x0, Y0, -HALF), (x1, ya, HALF), "y", -1, views="e", single=True)
            sandwich(M, f"{pre}-back-{j}", bone, (x0, ya, HALF - P), (x1, yb, HALF), "z", 1, views="e", single=True)
    sandwich(M, "f-side-1", "filter-section", (XF + 0.655, ya, -HALF), (XF + LF - w, yb, -HALF + P), "z", -1, views="e", single=True)
    sandwich(M, "n-side-2", "fan-section", (XN + 1.155, ya, -HALF), (XE - w, yb, -HALF + P), "z", -1, views="e", single=True)
    dented_panel(M, 100, w, 0.345, ya, yb)
    sandwich(M, "f-end", "filter-section", (XF, YI0, -HALF + P), (XF + P, YI1, HALF - P), "x", -1, holes=[(AXY - IN_HALF, AXY + IN_HALF, -IN_HALF, IN_HALF)], single=True)
    sandwich(M, "n-end", "fan-section", (XE - P, YI0, -HALF + P), (XE, YI1, HALF - P), "x", 1, views="f", holes=[(AXY - OUT_HY, AXY + OUT_HY, -OUT_HZ, OUT_HZ)], single=True)
    for pre, bone, post, x0, x1 in (("fd", "filter-door", "filter-section", XF + w, FD[1] - 0.005), ("nd", "fan-door", "fan-section", ND[0] + 0.005, ND[1] - 0.005)):
        sandwich(M, f"{pre}-leaf", bone, (x0, ya, -HALF), (x1, yb, -HALF + P), "z", -1, views="efp", tone=0.86, door_near={"e": HALF, "f": x1, "p": YT - 0.01}, single=True)
        M.structure.append({"id": f"member-{pre}-leaf", "of": f"{pre}-leaf", "member": bone, "part": "member"})
        for k, yh in enumerate(HANDLE_Y):
            M.box(f"{pre}-handle-{k}", bone, "polyamide", 0.18, (x0 + 0.02, yh - 0.12, -HALF - 0.045), (x0 + 0.065, yh + 0.03, -HALF), region="fittings", views="efp", door_near={"e": HALF + 0.045, "f": x1 + 0.001, "p": YT + 0.001})
        for k, hy in enumerate(HINGE_Y):
            M.box(f"{pre}-hinge-{k}", post, "polyamide", 0.25, (x1 - 0.025, hy - 0.035, -HALF - 0.015), (x1 + 0.035, hy + 0.035, -HALF), region="fittings", views="efp")
    holes = [(ROWS[r][0] + 0.02, ROWS[r][1] - 0.02, COLS[c][0] + 0.02, COLS[c][1] - 0.02) for r in range(2) for c in range(2)]
    M.plate_x("f-filter-wall", "filter-section", "galvanised-steel", 0.68, XF + 0.10, XF + 0.15, YI0, YI1, -HALF + P, HALF - P, holes=holes, region="filters")
    M.shape("e", "f-filter-wall", "filter-section", R(XF + 0.10, YI0, 0.05, YI1 - YI0), HALF - P, 0.68, "galvanised-steel", "filters")
    M.shape("f", "f-filter-wall", "filter-section", R(-HALF + P, YI0, 2 * (HALF - P), YI1 - YI0), XF + 0.15, 0.68, "galvanised-steel", "filters")
    M.shape("e", "f-pockets", "filter-section", R(POCKET_X[0], ROWS[0][0] + 0.02, POCKET_X[1] - POCKET_X[0], ROWS[1][1] - ROWS[0][0] - 0.04), HALF - P - 0.01, 0.5, "filter-media", "filters")
    for r, (y0, y1) in enumerate(ROWS):
        for c, (z0, z1) in enumerate(COLS):
            cnt = 4 if z1 - z0 > 0.4 else 2
            pw = (z1 - z0 - 0.04) / cnt
            for k in range(cnt):
                zc = z0 + 0.02 + pw * (k + 0.5)
                prof = [[zc - pw / 2 + 0.004, POCKET_X[0] - XF], [zc + pw / 2 - 0.004, POCKET_X[0] - XF], [zc + 0.01, POCKET_X[1] - XF], [zc - 0.01, POCKET_X[1] - XF]]
                pid = f"f-pocket-{r}{c}-{k}"
                M.solid(pid, "filter-section", "filter-media", 0.5, {"kind": "extrude", "plane": "zx", "profile": ccw([[r6(p), r6(q)] for p, q in prof]), "from": r6(y0 + 0.02 - YB), "to": r6(y1 - 0.02 - YB)}, region="filters")
                M.shape("f", pid, "filter-section", R(zc - pw / 2 + 0.004, y0 + 0.02, pw - 0.008, y1 - y0 - 0.04), POCKET_X[1], 0.5, "filter-media", "filters")
    bone, reg, ax = "fan-section", "fan", AXY - YB
    M.plate_x("n-bulkhead", bone, "galvanised-plate", 0.64, XN + 0.374, XN + 0.376, YI0, YI1, -HALF + P, HALF - P, holes=[("circle", AXY, 0.0, 0.25)], region=reg, sheet=True)
    M.shape("f", "n-bulkhead", bone, R(-HALF + P, YI0, 2 * (HALF - P), YI1 - YI0), XN + 0.376, 0.5, "galvanised-plate", reg)
    cone = [(0.0, 0.25), (0.06, 0.185), (0.124, 0.166)]
    M.solid("n-inlet-cone", bone, "galvanised-steel", 0.68, {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in cone + [(a, r - 0.002) for a, r in cone[::-1]] + cone[:1]], "axis": [1, 0, 0], "origin": [0.376, ax, 0]}, region=reg)
    M.shape("e", "n-inlet-cone", bone, PL(mirrored(XN + 0.376, cone)), 0.25, 0.68, "galvanised-steel", reg)
    wheel = [(0.204, 0.0), (0.204, 0.25), (0.06, 0.25), (0.0, 0.17), (0.0, 0.15), (0.13, 0.05), (0.13, 0.0)]
    M.solid("n-wheel", bone, "painted-steel", 0.55, {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in wheel], "axis": [1, 0, 0], "origin": [0.47, ax, 0]}, region=reg)
    M.shape("e", "n-wheel", bone, PL(mirrored(XN + 0.47, [(0.0, 0.17), (0.06, 0.25), (0.204, 0.25)])), 0.251, 0.55, "painted-steel", reg)
    M.shape("f", "n-wheel", bone, EL(0, AXY, 0.25), XN + 0.674, 0.55, "painted-steel", reg)
    M.cyl("n-motor", bone, "motor-casing", 0.4, "x", (0, AXY, 0), 0.10, XN + 0.674, XN + 1.06, region="motor", views="ef")
    M.box("n-terminal-box", bone, "motor-casing", 0.42, (XN + 0.80, AXY + 0.085, -0.055), (XN + 0.91, AXY + 0.155, 0.055), region="motor", views="ef")
    side = [(XN + 0.66, YI0 + 0.06), (XN + 1.06, YI0 + 0.06), (XN + 1.02, AXY - 0.10), (XN + 0.70, AXY - 0.10)]
    M.solid("n-pedestal", bone, "painted-steel", 0.5, {"kind": "extrude", "plane": "xy", "profile": ccw([[r6(p - XN), r6(q - YB)] for p, q in side]), "from": -0.12, "to": 0.12}, region=reg)
    M.shape("e", "n-pedestal", bone, PL(side), 0.12, 0.5, "painted-steel", reg)
    M.shape("f", "n-pedestal", bone, R(-0.12, YI0 + 0.06, 0.24, AXY - 0.10 - YI0 - 0.06), XN + 1.06, 0.5, "painted-steel", reg)
    for name, z0 in (("right", -0.14), ("left", 0.10)):
        M.box(f"n-skid-{name}", bone, "painted-steel", 0.46, (XN + 0.62, YI0, z0), (XN + 1.10, YI0 + 0.06, z0 + 0.04), region=reg, views=("e" if z0 < 0 else "") + "f")
    for pre, sec, xa, xb, hy, hz, d in (("f", "filter-section", XF - FL, XF, IN_HALF, IN_HALF, -1), ("n", "fan-section", XE, XE + FL, OUT_HY, OUT_HZ, 1)):
        M.plate_x(f"{pre}-flange", sec, "galvanised-steel", 0.68, xa, xb, AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, holes=[(AXY - hy, AXY + hy, -hz, hz)], region="connectors")
        M.shape("e", f"{pre}-flange", sec, R(xa, AXY - hy - FL, FL, 2 * (hy + FL)), hz + FL, 0.68, "galvanised-steel", "connectors")
        M.shape("p", f"{pre}-flange", sec, R(xa, -hz - FL, FL, 2 * (hz + FL)), AXY + hy + FL, 0.68, "galvanised-steel", "connectors")
        if d > 0:
            M.shape("f", f"{pre}-flange", sec, front_ring(AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, [(AXY - hy, AXY + hy, -hz, hz)]), xb, 0.68, "galvanised-steel", "connectors")
        sa, sb = (xa - 0.04, xa) if d < 0 else (xb, xb + 0.04)
        M.plate_x(f"{pre}-stub", sec, "connector-fabric", 0.32, sa, sb, AXY - hy - 0.0015, AXY + hy + 0.0015, -hz - 0.0015, hz + 0.0015, holes=[(AXY - hy, AXY + hy, -hz, hz)], region="connectors")
        M.shape("e", f"{pre}-stub", sec, R(sa, AXY - hy, 0.04, 2 * hy), hz, 0.32, "connector-fabric", "connectors")
        M.shape("p", f"{pre}-stub", sec, R(sa, -hz, 0.04, 2 * hz), AXY + hy, 0.32, "connector-fabric", "connectors")
    M.box("n-isolator", "fan-section", "polyamide", 0.5, (XN + 1.33, ISO_Y[0], -HALF - 0.09), (XN + 1.43, ISO_Y[1], -HALF), region="fittings", views="efp")
    M.box("f-manometer", "filter-section", "polyamide", 0.45, (XF + 0.72, 0.78, -HALF - 0.03), (XF + 0.84, 0.94, -HALF), region="fittings", views="efp")
    outlet_patch(M)
    joints_and_masses(M)
    M.line("e", "dent-crease", "fan-section", [(XN + w + 0.01, DENT_Y), (XN + 0.18, DENT_Y + 0.008), (XN + 0.335, DENT_Y - 0.004)], HALF + 0.002, "panels", "coated-steel")
    M.line("e", "pocket-seam", "filter-section", [(POCKET_X[0] + 0.02, ROWS[0][1] + 0.003), (POCKET_X[1] - 0.03, ROWS[0][1] + 0.003)], 0.424, "filters", "filter-media", tone=0.3)
    M.shape("f", "wheel-rim", "fan-section", EL(0, AXY, 0.25), XN + 0.6745, 0.25, "painted-steel", "fan", role="detail", filled=False)
    M.line("f", "pedestal-outline", "fan-section", [(-0.12, YI0 + 0.06), (-0.12, AXY - 0.10), (0.12, AXY - 0.10), (0.12, YI0 + 0.06)], XN + 1.0605, "fan", "painted-steel")
    door_edges(M, ya, yb, ((XF + w, FD[1] - 0.005), (ND[0] + 0.005, ND[1] - 0.005)))
    M.line("f", "cowl-ring", "fan-section", circle(0, AXY, 0.06, 12), XN + 1.061, "motor", "motor-casing", tone=0.15, closed=True)
    for pre, bone, a, L in (("f", "filter-section", XF, LF), ("n", "fan-section", XN, LN)):
        M.line("p", f"{pre}-ridge", bone, [(a + w, 0.0), (a + L - w, 0.0)], YT + 0.002, "panels", "coated-steel", tone=0.5)
    return M


def casing_slabs(M, pre, bone, a, L, t, pieces, door, sill, reg=("panels", "frame", "base-frames"), ea=None, eb=None):
    """🧱️ A hollow casing as slabs of thickness t: roof, floor, rear wall and the pieces of the operating side, which run up to the roof edge, with the door leaf on its bone; the drawing shows casing and base frame as one filled outline."""
    reg = list(reg)
    ea, eb = a if ea is None else ea, a + L if eb is None else eb
    M.box(f"{pre}-base", bone, "galvanised-steel", 0.6, (a, YB, -HALF), (a + L, Y0, HALF), region="base-frames", member=bone)
    M.box(f"{pre}-roof", bone, "coated-steel", 0.84, (a, YT - t, -HALF + t), (a + L, YT, HALF), region="panels")
    M.box(f"{pre}-floor", bone, "coated-steel", 0.84, (a, Y0, -HALF), (a + L, Y0 + t, HALF), region="panels", member=bone)
    M.box(f"{pre}-back", bone, "coated-steel", 0.84, (a, Y0 + t, HALF - t), (a + L, YT - t, HALF), region="panels")
    for k, x0, x1, y0 in pieces:
        M.box(f"{pre}-side-{k}", bone, "coated-steel", 0.84, (x0, Y0 + t, -HALF), (x1, y0, -HALF + t), region="panels", member=bone)
    dpre, dbone, x0, x1 = door
    M.box(f"{dpre}-leaf", dbone, "coated-steel", 0.9, (x0, sill, -HALF), (x1, YT, -HALF + t), region="panels", views="efp", door_near={"e": HALF, "f": x1, "p": YT - 0.01}, member=dbone)
    M.shape("e", f"{pre}-casing", bone, R(ea, YB, eb - ea, YT - YB), HALF - 0.001, 0.84, "coated-steel", reg)
    M.shape("p", f"{pre}-casing", bone, R(ea, -HALF, eb - ea, 2 * HALF), YT - 0.001, 0.84, "coated-steel", reg)


def frame_thermal(M, pre, bone, a, L):
    """🌡️ The aluminium frame as thermal-only rings at the two ends of a section, where the scale merges the profiles into the slabs."""
    t = max(P, FEATURE[M.scale])
    for k, x in enumerate((a, a + L - t)):
        outer = rect_pts(Y0 - YB, -HALF, YT - YB, HALF)
        hole = rect_pts(Y0 + t - YB, -HALF + t, YT - t - YB, HALF - t)[::-1]
        M.thermal.append({"id": f"th-{pre}-frame-{k}", "kind": "extrude", "bone": bone, "material": "aluminium", "role": "body", "tone": 0.7, "plane": "yz", "profile": outer, "holes": [hole], "from": r6(x - BONES[bone][0]), "to": r6(x + t - BONES[bone][0]), "region": "frame"})


def scale_200():
    """🔭️ The 1:200 model (smallest feature 30 mm): each casing as 50 mm slabs with the frame merged into them on a solid plinth, the contents as blocks."""
    M = Model(200)
    bearers(M)
    stacker_200(M)
    for pre, bone, a, L, pieces, door in (("f", "filter-section", XF, LF, ((1, XF + 0.60, XF + LF, YT),), ("fd", "filter-door", XF, FD[1])),
                                          ("n", "fan-section", XN, LN, ((0, XN, XN + 0.40, YT), (2, XN + 1.10, XE, YT)), ("nd", "fan-door", ND[0], ND[1]))):
        casing_slabs(M, pre, bone, a, L, P, pieces, door, YI0)
        frame_thermal(M, pre, bone, a, L)
        dpre, dbone, x0, x1 = door
        for k, yh in enumerate(HANDLE_Y):
            M.box(f"{dpre}-handle-{k}", dbone, "polyamide", 0.18, (x0 + 0.02, yh - 0.12, -HALF - 0.045), (x0 + 0.065, yh + 0.03, -HALF), region="fittings", views="efp", door_near={"e": HALF + 0.045, "f": x1 + 0.001, "p": YT + 0.001})
    M.shape("f", "f-casing", "filter-section", R(-HALF, YB, 2 * HALF, YT - YB), XF + LF, 0.84, "coated-steel", ["panels", "frame", "base-frames"])
    hole = [(AXY - OUT_HY, AXY + OUT_HY, -OUT_HZ, OUT_HZ)]
    M.shape("f", "n-casing", "fan-section", front_ring(YB, YT, -HALF, HALF, hole), XE, 0.84, "coated-steel", ["panels", "frame", "base-frames"])
    M.plate_x("f-end", "filter-section", "coated-steel", 0.84, XF, XF + P, YI0, YI1, -HALF + P, HALF - P, holes=[(AXY - IN_HALF, AXY + IN_HALF, -IN_HALF, IN_HALF)], region="panels")
    M.plate_x("n-end", "fan-section", "coated-steel", 0.84, XE - P, XE, YI0, YI1, -HALF + P, HALF - P, holes=hole, region="panels")
    cells = [(r, c, y0, y1, z0, z1) for r, (y0, y1) in enumerate(ROWS) for c, (z0, z1) in enumerate(COLS)]
    openings = [(y0 + 0.023, y1 - 0.023, z0 + 0.023, z1 - 0.023) for _, _, y0, y1, z0, z1 in cells]
    M.plate_x("f-filter-wall", "filter-section", "galvanised-steel", 0.68, XF + 0.12, XF + 0.17, YI0, YI1, -HALF + P, HALF - P, holes=openings, region="filters")
    M.shape("e", "f-filter-wall", "filter-section", R(XF + 0.12, YI0, 0.05, YI1 - YI0), HALF - P, 0.68, "galvanised-steel", "filters")
    M.shape("f", "f-filter-wall", "filter-section", R(-HALF + P, YI0, 2 * (HALF - P), YI1 - YI0), XF + 0.17, 0.68, "galvanised-steel", "filters")
    for r, c, y0, y1, z0, z1 in cells:
        M.box(f"f-bags-{r}{c}", "filter-section", "filter-media", 0.5, (XF + 0.17, y0 + 0.012, z0 + 0.012), (XF + 0.65, y1 - 0.012, z1 - 0.012), region="filters", views=("e" if c == 0 else "") + "f")
    bone, ax = "fan-section", AXY - YB
    M.plate_x("n-bulkhead", bone, "galvanised-plate", 0.64, XN + 0.36, XN + 0.39, YI0, YI1, -HALF + P, HALF - P, holes=[("circle", AXY, 0.0, 0.25)], region="fan")
    M.shape("e", "n-bulkhead", bone, R(XN + 0.36, YI0, 0.03, YI1 - YI0), HALF - P, 0.64, "galvanised-plate", "fan")
    M.shape("f", "n-bulkhead", bone, R(-HALF + P, YI0, 2 * (HALF - P), YI1 - YI0), XN + 0.39, 0.5, "galvanised-plate", "fan")
    wheel = [(0.284, 0.0), (0.284, 0.25), (0.14, 0.25), (0.08, 0.17), (0.0, 0.25), (0.0, 0.22), (0.08, 0.14), (0.2, 0.05), (0.2, 0.0)]
    M.solid("n-wheel", bone, "painted-steel", 0.55, {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in wheel], "axis": [1, 0, 0], "origin": [0.39, ax, 0]}, region="fan")
    M.shape("e", "n-wheel", bone, PL(mirrored(XN + 0.39, [(0.0, 0.25), (0.08, 0.17), (0.14, 0.25), (0.284, 0.25)])), 0.251, 0.55, "painted-steel", "fan")
    M.shape("f", "n-wheel", bone, EL(0, AXY, 0.25), XN + 0.674, 0.55, "painted-steel", "fan")
    M.cyl("n-motor", bone, "motor-casing", 0.4, "x", (0, AXY, 0), 0.10, XN + 0.674, XN + 1.06, region="motor", views="ef")
    M.box("n-pedestal", bone, "painted-steel", 0.5, (XN + 0.70, YI0, -0.12), (XN + 1.02, AXY - 0.10, 0.12), region="fan", views="ef")
    for pre, sec, xa, xb, hy, hz, d in (("f", "filter-section", 0.0, XF, IN_HALF, IN_HALF, -1), ("n", "fan-section", XE, XEND, OUT_HY, OUT_HZ, 1)):
        M.plate_x(f"{pre}-connector", sec, "galvanised-steel", 0.6, xa, xb, AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, holes=[(AXY - hy, AXY + hy, -hz, hz)], region="connectors")
        M.shape("e", f"{pre}-connector", sec, R(xa, AXY - hy - FL, xb - xa, 2 * (hy + FL)), hz + FL, 0.6, "galvanised-steel", "connectors")
        M.shape("p", f"{pre}-connector", sec, R(xa, -hz - FL, xb - xa, 2 * (hz + FL)), AXY + hy + FL, 0.6, "galvanised-steel", "connectors")
        if d > 0:
            M.shape("f", f"{pre}-connector", sec, front_ring(AXY - hy - FL, AXY + hy + FL, -hz - FL, hz + FL, [(AXY - hy, AXY + hy, -hz, hz)]), xb, 0.6, "galvanised-steel", "connectors")
    M.box("n-isolator", "fan-section", "polyamide", 0.5, (XN + 1.36, ISO_Y[0], -HALF - 0.09), (XN + 1.47, ISO_Y[1], -HALF), region="fittings", views="efp")
    outlet_patch(M)
    joints_and_masses(M)
    return M


SILL_500 = 0.39


def scale_500():
    """🛰️ The 1:500 model (smallest feature 75 mm): each casing as a hollow box of 75 mm slabs on a solid plinth, the contents as three blocks, the bearers widened."""
    M = Model(500)
    t = 0.075
    bearers(M, half_x=0.075)
    stacker_500(M)
    for pre, bone, a, L, pieces, door in (("f", "filter-section", XF, LF, ((0, XF, FD[1], SILL_500), (1, XF + 0.60, XF + LF, YT)), ("fd", "filter-door", XF, FD[1])),
                                          ("n", "fan-section", XN, LN, ((0, XN, XN + 0.40, YT), (1, ND[0], ND[1], SILL_500), (2, XN + 1.10, XE, YT)), ("nd", "fan-door", ND[0], ND[1]))):
        reg = ["panels", "frame", "base-frames", "connectors", "fittings"] + (["filters"] if pre == "f" else ["fan", "motor"])
        casing_slabs(M, pre, bone, a, L, t, pieces, door, SILL_500, reg=reg, ea=0.0 if pre == "f" else XN, eb=XF + LF if pre == "f" else XEND)
        M.shape("f", f"{pre}-casing", bone, R(-HALF, YB, 2 * HALF, YT - YB), a + L, 0.84, "coated-steel", reg)
        frame_thermal(M, pre, bone, a, L)
    M.plate_x("f-end", "filter-section", "coated-steel", 0.84, XF, XF + t, Y0 + t, YT - t, -HALF + t, HALF - t, holes=[(AXY - IN_HALF, AXY + IN_HALF, -IN_HALF, IN_HALF)], region="panels")
    M.plate_x("n-end", "fan-section", "coated-steel", 0.84, XE - t, XE, Y0 + t, YT - t, -HALF + t, HALF - t, holes=[(AXY - OUT_HY, AXY + OUT_HY, -OUT_HZ, OUT_HZ)], region="panels")
    M.box("f-filter-bank", "filter-section", "filter-media", 0.5, (XF + 0.12, Y0 + t, -HALF + t), (XF + 0.65, YT - t, HALF - t), region="filters")
    M.cyl("n-wheel", "fan-section", "painted-steel", 0.55, "x", (0, AXY, 0), 0.25, XN + 0.375, XN + 0.674, region="fan")
    M.box("n-motor", "fan-section", "motor-casing", 0.4, (XN + 0.674, Y0 + t, -0.12), (XN + 1.06, AXY + 0.10, 0.12), region="motor")
    for pre, sec, xa, xb, hy, hz in (("f", "filter-section", 0.0, XF, IN_HALF, IN_HALF), ("n", "fan-section", XE, XEND, OUT_HY, OUT_HZ)):
        M.plate_x(f"{pre}-connector", sec, "galvanised-steel", 0.84, xa, xb, YB, YT, -HALF, HALF, holes=[(AXY - hy, AXY + hy, -hz, hz)], region="connectors")
    M.thermal.append({"id": "th-fittings", "kind": "box", "bone": "fan-section", "material": "polyamide", "role": "detail", "tone": 0.5, "size": [0.1, 0.14, 0.075], "transform": {"translation": loc("fan-section", (XN + 1.38, 0.91, -HALF + 0.0375))}, "region": "fittings"})
    outlet_patch(M)
    joints_and_masses(M)
    return M


def D(*pairs):
    """📝️ The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, pairs)}


DECISIONS_2D = {
    50: D(
        ("Side elevation from the operating side, 57 x 24 mm on paper: the filter section (0.9 m) and the fan section (1.5 m) 0.3 m apart on their base frames and four bearer ends, each a frame of 50 mm profiles with dark corner pieces round panels and one inspection door with two lever handles and two hinges, the dented panel left of the fan door, isolator, cable stub and label ghost right of it, the pressure gauge on the filter section and a ragged fabric stub on a flange at each outer end. Front, 30 x 24 mm, looking against the air flow at the discharge end: frame ring, end panel with the 700 x 500 mm opening and its flange, the fan cowl and impeller backplate inside, handles, hinges and isolator standing proud on the left. Plan, 57 x 30 mm: roof panels inside the frame, the bearer ends, the fittings of the operating side and the two stubs.",
         "Seitenansicht von der Bedienseite, auf Papier 57 x 24 mm: Filterteil (0,9 m) und Ventilatorteil (1,5 m) mit 0,3 m Abstand auf ihren Grundrahmen und vier Kantholzenden, jeder ein Rahmen aus 50 mm Profilen mit dunklen Eckstücken um Paneele und eine Revisionstür mit zwei Hebelgriffen und zwei Scharnieren, links der Ventilatortür das eingedellte Paneel, rechts davon Reparaturschalter, Kabelstumpf und Schildschatten, am Filterteil das Differenzdruckmanometer und an jedem äußeren Ende ein ausgefranster Stoffstumpf an einem Flansch. Vorderansicht, 30 x 24 mm, gegen die Luftrichtung auf das Ausblasende: Rahmenring, Stirnpaneel mit der Öffnung 700 x 500 mm und ihrem Flansch, darin Lüfterhaube und Laufradrückwand, links vorstehend Griffe, Scharniere und Schalter. Grundriss, 57 x 30 mm: Dachpaneele im Rahmen, die Kantholzenden, die Beschläge der Bedienseite und die zwei Stümpfe."),
        ("Every part at its true size: frame profiles 50 x 50 mm, panels 50 mm, base frames 100 mm, bearers 100 x 100 x 1200 mm, doors 550 and 700 mm wide, handles, hinges, isolator, gauge, flanges 30 mm, fabric stubs 22 to 50 mm long; behind the fan section the hand stacker with legs, rollers, U-section mast, cylinder, forks and drawbar; behind the doors the filter wall with four header frames and eighteen pockets, the bulkhead, inlet cone, impeller, motor, pedestal, skids and mounts, so that an open door shows them.",
         "Jedes Teil in wahrer Größe: Rahmenprofile 50 x 50 mm, Paneele 50 mm, Grundrahmen 100 mm, Kanthölzer 100 x 100 x 1200 mm, Türen 550 und 700 mm breit, Griffe, Scharniere, Schalter, Manometer, Flansche 30 mm, Stoffstümpfe 22 bis 50 mm lang; hinter dem Ventilatorteil der Hochhubwagen mit Radarmen, Rollen, U-Mast, Zylinder, Gabel und Deichsel; hinter den Türen die Filterwand mit vier Kopfrahmen und achtzehn Taschen, Trennwand, Einströmdüse, Laufrad, Motor, Konsole, Kufen und Schwingungsdämpfer, damit eine offene Tür sie zeigt."),
        ("The three layers of a sandwich panel are one shape; the far frame rails, the rear panels and the far pockets lie behind the near parts.", "Die drei Schichten eines Sandwichpaneels sind eine Form; die hinteren Rahmenholme, die Rückwandpaneele und die hinteren Taschen liegen hinter den vorderen Teilen."),
        ("Panel screws, door seals, the cable inside the unit, the hoses of the gauge and the seven blades as single shapes (drawn as edge lines).", "Paneelschrauben, Türdichtungen, das Kabel im Gerät, die Schläuche des Manometers und die sieben Schaufeln als einzelne Formen (als Kantenlinien gezeichnet)."),
        ("The 2 mm bulkhead, the 4 mm backplate and the 8 mm pedestal plate are drawn as strokes in the side elevation; the 1.5 mm fabric of the stubs is seen flat on in elevation and plan and lies under the flange in the front; the label ghost is an outline.",
         "Die 2 mm Trennwand, die 4 mm Laufradrückwand und die 8 mm Konsolenplatte sind in der Seitenansicht als Striche gezeichnet; der 1,5 mm Stoff der Stümpfe ist in Ansicht und Grundriss flächig zu sehen und liegt in der Vorderansicht unter dem Flansch; der Schildschatten ist ein Umriss."),
        ("The sawn bearer ends carry a 45 degree end-grain hatch; the dust-laden side of the nearest filter pocket carries a dot hatch.", "Die gesägten Kantholzenden tragen eine Hirnholzschraffur unter 45 Grad; die staubbeladene Seite der vordersten Filtertasche trägt eine Punktschraffur."),
        ("Body pen 0.35 mm, detail 0.18 mm, texture 0.1 mm; tones: panels 0.84, doors 0.86, frame 0.7, corner pieces 0.3, base frames 0.6, bearers 0.62, handles 0.15 to 0.22, fabric 0.32, filter pockets 0.5, impeller 0.55, motor 0.4.",
         "Körperstift 0,35 mm, Details 0,18 mm, Textur 0,1 mm; Töne: Paneele 0,84, Türen 0,86, Rahmen 0,7, Eckstücke 0,3, Grundrahmen 0,6, Kanthölzer 0,62, Griffe 0,15 bis 0,22, Stoff 0,32, Filtertaschen 0,5, Laufrad 0,55, Motor 0,4."),
        ("Every shape names its thermal region; door parts carry solid placements and swing with their door in all three views.", "Jede Form nennt ihre Wärmeregion; Türteile tragen Körperplatzierungen und schwingen in allen drei Ansichten mit ihrer Tür."),
    ),
    100: D(
        ("Side elevation 29 x 12 mm, front 15 x 12 mm, plan 29 x 15 mm: two framed sections on base frames and bearers, doors with handles and hinges, the dent as one crease, isolator, gauge, flanges and stubs.",
         "Seitenansicht 29 x 12 mm, Vorderansicht 15 x 12 mm, Grundriss 29 x 15 mm: zwei gerahmte Teile auf Grundrahmen und Kanthölzern, Türen mit Griffen und Scharnieren, die Delle als eine Knicklinie, Schalter, Manometer, Flansche und Stümpfe."),
        ("Frame rings, panels, doors, base frames, bearers, one block per handle and hinge, isolator, gauge, flanges and 40 mm stubs; inside the filter wall, ten pockets, bulkhead, cone, impeller, motor, pedestal and skids; the hand stacker with legs, rollers, posts, cylinder, forks and drawbar.",
         "Rahmenringe, Paneele, Türen, Grundrahmen, Kanthölzer, ein Block je Griff und Scharnier, Schalter, Manometer, Flansche und Stümpfe von 40 mm; innen Filterwand, zehn Taschen, Trennwand, Düse, Laufrad, Motor, Konsole und Kufen; der Hochhubwagen mit Radarmen, Rollen, Pfosten, Zylinder, Gabel und Deichsel."),
        ("The longitudinal frame rails are merged into roof and floor panels, which run over the full width; mounting frame and header frames are one filter wall; the pockets are paired; shroud, blades, backplate and hub are one impeller; motor, cowl and feet one cylinder; the base frame is one ring of 50 x 100 mm bars.",
         "Die Längsholme des Rahmens sind in Dach- und Bodenpaneele aufgegangen, die über die volle Breite laufen; Aufnahmerahmen und Kopfrahmen sind eine Filterwand; die Taschen sind paarweise zusammengefasst; Deckscheibe, Schaufeln, Rückwand und Nabe sind ein Laufrad; Motor, Haube und Füße ein Zylinder; der Grundrahmen ist ein Ring aus Stäben 50 x 100 mm."),
        ("Corner pieces, hinge pins, cable stub, label ghost, gasket remnants, rubber mounts and the ragged edge of the stubs.", "Eckstücke, Scharnierstifte, Kabelstumpf, Schildschatten, Dichtungsreste, Schwingungsdämpfer und der ausgefranste Rand der Stümpfe."),
        ("Hinges are drawn 15 mm proud; the 2 mm bulkhead shows only in the front view; the 1.5 mm fabric is seen flat on.", "Scharniere sind 15 mm vorstehend gezeichnet; die 2 mm Trennwand zeigt sich nur in der Vorderansicht; der 1,5 mm Stoff ist flächig zu sehen."),
        ("None.", "Keine."),
        ("Body pen 0.25 mm, detail 0.13 mm; the tones of 1:50.", "Körperstift 0,25 mm, Details 0,13 mm; die Töne von 1:50."),
        ("Every shape names its thermal region.", "Jede Form nennt ihre Wärmeregion."),
    ),
    200: D(
        ("Side elevation 14 x 6 mm, front 8 x 6 mm, plan 14 x 8 mm: two boxes on plinths and bearers with their door leaves, handles, isolator and a connector ring at each outer end.",
         "Seitenansicht 14 x 6 mm, Vorderansicht 8 x 6 mm, Grundriss 14 x 8 mm: zwei Kästen auf Sockeln und Kanthölzern mit ihren Türblättern, Griffen, Schalter und einem Anschlussring an jedem äußeren Ende."),
        ("Roof, floor, rear wall and the fixed pieces of the operating side as 50 mm slabs, both doors, four handles, isolator, end panels with their openings, base blocks, bearers, connector rings; inside the open filter wall, four bag blocks, bulkhead, impeller, motor and pedestal; the hand stacker as legs, chassis, open mast, drawbar and forks.",
         "Dach, Boden, Rückwand und die festen Stücke der Bedienseite als 50 mm Platten, beide Türen, vier Griffe, Schalter, Stirnpaneele mit ihren Öffnungen, Sockelblöcke, Kanthölzer, Anschlussringe; innen die offene Filterwand, vier Taschenblöcke, Trennwand, Laufrad, Motor und Konsole; der Hochhubwagen als Radarme, Fahrgestell, offener Mast, Deichsel und Gabel."),
        ("The aluminium frame is merged into the slabs; flange and fabric stub are one ring 80 mm long; the pockets of a filter cell are one block; cone and impeller are one body; the base frame is a solid plinth.",
         "Der Aluminiumrahmen ist in den Platten aufgegangen; Flansch und Stoffstumpf sind ein 80 mm langer Ring; die Taschen einer Filterzelle sind ein Block; Düse und Laufrad sind ein Körper; der Grundrahmen ist ein massiver Sockel."),
        ("Hinges, gauge, dent, cable stub, corner pieces and every seam.", "Scharniere, Manometer, Delle, Kabelstumpf, Eckstücke und alle Fugen."),
        ("The bulkhead is drawn 30 mm thick instead of 2 mm.", "Die Trennwand ist 30 mm statt 2 mm dick gezeichnet."),
        ("None.", "Keine."),
        ("One body pen of 0.18 mm; the tones of 1:50.", "Ein Körperstift von 0,18 mm; die Töne von 1:50."),
        ("The slabs list panels and frame as merged regions.", "Die Platten führen Paneele und Rahmen als zusammengeführte Regionen."),
    ),
    500: D(
        ("Side elevation 5.7 x 2.4 mm, front 3 x 2.4 mm, plan 5.7 x 3 mm: two filled blocks of 0.9 and 1.5 m with a 0.3 m gap on their plinths and four bearers, the connector stubs merged into the blocks; the proportions 2.4 : 1.0 : 1.0 of the casing stay true.",
         "Seitenansicht 5,7 x 2,4 mm, Vorderansicht 3 x 2,4 mm, Grundriss 5,7 x 3 mm: zwei gefüllte Blöcke von 0,9 und 1,5 m mit 0,3 m Abstand auf ihren Sockeln und vier Kanthölzern, die Anschlussstümpfe in den Blöcken aufgegangen; die Proportionen 2,4 : 1,0 : 1,0 des Gehäuses bleiben wahr."),
        ("One block per section with its plinth, the two door leaves that still swing, four bearers and the hand stacker as mast block with carriage plate and one fork table that covers its two legs.", "Ein Block je Teil mit seinem Sockel, die zwei weiterhin schwingenden Türblätter, vier Kanthölzer und der Hochhubwagen als Mastblock mit Rückenplatte und ein Gabeltisch, der die zwei Radarme überdeckt."),
        ("Frame, panels, base frame, fittings and contents of a section are one block. Widening: each block is drawn 80 mm longer at its outer end for the 80 mm of flange and fabric stub (0.76 m wide in reality, here over the full cross-section, so that it prints up to 1:1000); the bearers are drawn 150 mm wide instead of 100 mm, the door leaves 75 mm thick instead of 50 mm (out of the depth of the block), they start 0.19 m above the base frame and run up to the roof edge, 810 mm high instead of 900 mm, and the filter door takes the 50 mm end frame in, 600 mm instead of 550 mm.",
         "Rahmen, Paneele, Grundrahmen, Beschläge und Inhalt eines Teils sind ein Block. Verbreiterung: jeder Block ist an seinem äußeren Ende um die 80 mm von Flansch und Stoffstumpf länger gezeichnet (in Wirklichkeit 0,76 m breit, hier über den vollen Querschnitt, damit es bis 1:1000 druckt); die Kanthölzer sind 150 mm statt 100 mm breit gezeichnet, die Türblätter 75 mm statt 50 mm dick (aus der Tiefe des Blocks), sie beginnen 0,19 m über dem Grundrahmen und reichen bis zur Dachkante, 810 mm statt 900 mm hoch, und die Filtertür nimmt den 50 mm Endrahmen auf, 600 mm statt 550 mm."),
        ("Handles, hinges, isolator, gauge, dent and every detail.", "Griffe, Scharniere, Schalter, Manometer, Delle und alle Details."),
        ("No part below 75 mm (0.15 mm on paper) remains.", "Kein Teil unter 75 mm (0,15 mm auf Papier) bleibt."),
        ("None.", "Keine."),
        ("One body pen of 0.13 mm; blocks 0.84, doors 0.9, bearers 0.62.", "Ein Körperstift von 0,13 mm; Blöcke 0,84, Türen 0,9, Kanthölzer 0,62."),
        ("Each block lists panels, frame, base frame, connector, fittings and its contents as merged regions.", "Jeder Block führt Paneele, Rahmen, Grundrahmen, Anschluss, Beschläge und seinen Inhalt als zusammengeführte Regionen."),
    ),
}

DECISIONS_3D = {
    50: [
        T("Body: each section is hollow and built as the real casing: frame rings and longitudinal rails of the 50 mm aluminium profile with eight corner pieces, every sandwich panel as outer sheet 1.0 mm, mineral wool 48 mm and inner sheet 1.0 mm, base frames with their true C 100 x 50 x 3 section, doors on their own bones with handles and hinge halves; the dent is a crease of 12 mm pressed into outer sheet and wool of the panel beside the fan door; the sawn fabric stubs are four 1.5 mm strips with ragged edges on each flange; inside, the filter wall with header frames and eighteen pocket wedges, the 2 mm bulkhead with inlet cone, the impeller with shroud, seven blades, backplate and hub, the motor with cowl, terminal box and feet on its pedestal, skids and four rubber mounts. Label ghost and gasket remnants are texture sheets. The hand stacker stands on its own two bones: straddle legs with load rollers, two U 80 x 50 x 10 mast posts, top bar, hollow cylinder, pump, drawbar and castors stay on the floor; tapered forks, shanks, carriage bars and piston rod rise with the fan section.",
          "Körper: jeder Teil ist hohl und wie das wirkliche Gehäuse gebaut: Rahmenringe und Längsholme aus dem 50 mm Aluminiumprofil mit acht Eckstücken, jedes Sandwichpaneel als Außenblech 1,0 mm, Mineralwolle 48 mm und Innenblech 1,0 mm, Grundrahmen mit ihrem wahren Querschnitt C 100 x 50 x 3, Türen an eigenen Knochen mit Griffen und Scharnierhälften; die Delle ist ein 12 mm tiefer Knick in Außenblech und Wolle des Paneels neben der Ventilatortür; die abgesägten Stoffstümpfe sind vier 1,5 mm Streifen mit ausgefransten Rändern an jedem Flansch; innen die Filterwand mit Kopfrahmen und achtzehn Taschenkeilen, die 2 mm Trennwand mit Einströmdüse, das Laufrad mit Deckscheibe, sieben Schaufeln, Rückwand und Nabe, der Motor mit Haube, Klemmenkasten und Füßen auf Konsole, Kufen und vier Gummidämpfern. Schildschatten und Dichtungsreste sind Texturbleche. Der Hochhubwagen steht auf zwei eigenen Knochen: Radarme mit Lastrollen, zwei Mastpfosten U 80 x 50 x 10, Kopfträger, hohler Zylinder, Pumpe, Deichsel und Lenkrollen bleiben am Boden; konische Zinken, Gabelrücken, Schlittenträger und Kolbenstange steigen mit dem Ventilatorteil."),
        T("Thermal: every surface refers to its body solid; the three layers of each panel are the nested layers of the region panels; the outlet patch of the exhaust-air emitter stands in the discharge opening.",
          "Thermisch: jede Oberfläche verweist auf ihren Körper; die drei Schichten jedes Paneels sind die geschachtelten Schichten der Region Paneele; der Austrittsfleck des Fortluft-Emitters steht in der Ausblasöffnung."),
        T("Structure: base rails, cross members and frame rings are the member of each section, the wool core of each door leaf the door member, the bearers four timbers; joint pads where the base frames bear on the bearers and at the four hinges; one centre of mass per section, door and bearer.",
          "Tragwerk: Grundrahmenholme, Querträger und Rahmenringe sind der Stab jedes Teils, der Wollkern jedes Türblatts der Türstab, die Kanthölzer vier Hölzer; Gelenkplatten, wo die Grundrahmen auf den Kanthölzern liegen, und an den vier Scharnieren; ein Massenmittelpunkt je Teil, Tür und Kantholz."),
    ],
    100: [
        T("Body: a new abstraction for the 15 mm feature: frame rings with single 50 mm panels between them, roof and floor panels over the full width in place of the longitudinal rails, the base frame as one ring of bars, one block per handle and per hinge, a straight 40 mm stub tube on each flange, the dent 15 mm deep; inside one filter wall, ten paired pocket wedges, bulkhead, cone, the impeller as one body of revolution, the motor as one cylinder with its terminal box, the pedestal as a block on two skids; the stacker with solid posts, one chassis block and no piston rod.",
          "Körper: eine neue Abstraktion für das 15 mm Merkmal: Rahmenringe mit einschichtigen 50 mm Paneelen dazwischen, Dach- und Bodenpaneele über die volle Breite anstelle der Längsholme, der Grundrahmen als ein Ring aus Stäben, ein Block je Griff und je Scharnier, ein gerades 40 mm Stumpfrohr an jedem Flansch, die Delle 15 mm tief; innen eine Filterwand, zehn gepaarte Taschenkeile, Trennwand, Düse, das Laufrad als ein Rotationskörper, der Motor als ein Zylinder mit Klemmenkasten, die Konsole als Block auf zwei Kufen; der Hochhubwagen mit vollen Pfosten, einem Fahrgestellblock und ohne Kolbenstange."),
        T("Thermal: every surface refers to its body solid; the panel layers are merged into the one panel solid.", "Thermisch: jede Oberfläche verweist auf ihren Körper; die Paneelschichten sind im einen Paneelkörper aufgegangen."),
        T("Structure: base ring and frame rings per section, the door leaves, the bearers; pads and masses of 15 mm.", "Tragwerk: Grundrahmenring und Rahmenringe je Teil, die Türblätter, die Kanthölzer; Gelenkplatten und Massen von 15 mm."),
    ],
    200: [
        T("Body: a new abstraction for the 30 mm feature: each casing is six 50 mm slabs (roof, floor, rear wall, end panel with its opening and the fixed pieces of the operating side) with the frame merged into them, the door leaf on its bone, a solid plinth for the base frame, one handle block per handle, the isolator, a connector ring of 80 mm for flange and stub; inside a filter wall with one opening per filter cell, so that the four bag blocks behind it show through the intake, a 30 mm bulkhead, cone and impeller as one body, motor cylinder and pedestal block; the stacker with its rollers and castors merged into legs and chassis, one carriage plate and two square forks.",
          "Körper: eine neue Abstraktion für das 30 mm Merkmal: jedes Gehäuse besteht aus sechs 50 mm Platten (Dach, Boden, Rückwand, Stirnpaneel mit Öffnung und die festen Stücke der Bedienseite), in denen der Rahmen aufgegangen ist, das Türblatt an seinem Knochen, ein massiver Sockel für den Grundrahmen, ein Block je Griff, der Schalter, ein Anschlussring von 80 mm für Flansch und Stumpf; innen eine Filterwand mit einer Öffnung je Filterzelle, durch die die vier Taschenblöcke im Ansaug sichtbar sind, eine 30 mm Trennwand, Düse und Laufrad als ein Körper, Motorzylinder und Konsolenblock; der Hochhubwagen mit in Radarmen und Fahrgestell aufgegangenen Rollen, einer Schlittenplatte und zwei rechteckigen Zinken."),
        T("Thermal: surfaces refer to the body; the aluminium frame is kept as thermal-only rings at the ends of each section.", "Thermisch: Oberflächen verweisen auf den Körper; der Aluminiumrahmen bleibt als rein thermische Ringe an den Enden jedes Teils erhalten."),
        T("Structure: the plinth is the member of each section, the door leaves hang on hinge joints, the bearers; pads and masses of 30 mm.", "Tragwerk: der Sockel ist der Stab jedes Teils, die Türblätter hängen an Scharniergelenken, die Kanthölzer; Gelenkplatten und Massen von 30 mm."),
    ],
    500: [
        T("Body: the model is minimal for the 75 mm feature and stays hollow: each casing is a box of 75 mm slabs on a solid plinth with its door leaf widened to 75 mm (the filter door takes the end frame in), the contents are three blocks (filter bank, impeller, motor with pedestal), the bearers are widened to 150 mm and each connector is an 80 mm slab over the full cross-section of the casing, as drawn; the stacker is a mast block 200 mm deep, two legs 75 mm wide and one fork table between them with its carriage plate.",
          "Körper: das Modell ist für das 75 mm Merkmal minimal und bleibt hohl: jedes Gehäuse ist ein Kasten aus 75 mm Platten auf massivem Sockel mit auf 75 mm verbreitertem Türblatt (die Filtertür nimmt den Endrahmen auf), der Inhalt sind drei Blöcke (Filterbank, Laufrad, Motor mit Konsole), die Kanthölzer sind auf 150 mm verbreitert und jeder Anschluss ist wie gezeichnet eine 80 mm Platte über den vollen Gehäusequerschnitt; der Hochhubwagen ist ein 200 mm tiefer Mastblock, zwei 75 mm breite Radarme und ein Gabeltisch dazwischen mit seiner Rückenplatte."),
        T("Thermal: surfaces refer to the body; frame and fittings are thermal-only solids inside the slabs.", "Thermisch: Oberflächen verweisen auf den Körper; Rahmen und Beschläge sind rein thermische Körper in den Platten."),
        T("Structure: plinths, door leaves and bearers; pads and masses of 75 mm.", "Tragwerk: Sockel, Türblätter und Kanthölzer; Gelenkplatten und Massen von 75 mm."),
    ],
}

PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [
    {"id": "end-grain", "title": T("Sawn end grain of the softwood bearers", "Gesägtes Hirnholz der Nadelholz-Kanthölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "filter-dust", "title": T("Dust-laden filter medium", "Staubbeladenes Filtermedium"), "pattern": "dots", "angleDeg": 30, "spacingMm": 0.5, "penMm": 0.1},
]


def representation(scale, geometry):
    """🖨️ The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


SUMMARY = T(
    f"Two dismantled sections of a modular central air handling unit for 5000 m3/h as a reuse dealer offers them: a bag filter section 0.9 m long and a plug-fan section 1.5 m long, together 2.4 x 1.0 x 1.0 m, each a frame of 50 mm aluminium profiles with 50 mm sandwich panels of sheet steel and mineral wool on a galvanised base frame, each with one hinged inspection door with two lever handles. Inside hang four dust-laden bag filters and stands a 500 mm free-running impeller with its 2.2 kW motor on a pedestal. The flexible connectors were sawn off and left a ragged fabric stub on each flange, the panel beside the fan door carries a horizontal dent, the type plate is gone and left its ghost with two rivet holes, the motor cable is cut below the isolator, gasket remnants stick to the joint face and the base frame is scratched by forks. The sections stand 0.3 m apart on four squared timbers, {M_FILTER + M_FDOOR:.0f} kg and {M_FAN + M_NDOOR:.0f} kg; a hand stacker with its forks under the fan section lifts them, and reinstalled they are coupled and extract {FLOW * 3600:.0f} m3/h of room air.",
    f"Zwei ausgebaute Teile eines modularen Zentrallüftungsgeräts für 5000 m3/h, wie ein Gebrauchtteilehändler sie anbietet: ein Taschenfilterteil von 0,9 m und ein Ventilatorteil mit freilaufendem Rad von 1,5 m Länge, zusammen 2,4 x 1,0 x 1,0 m, jeder ein Rahmen aus 50 mm Aluminiumprofilen mit 50 mm Sandwichpaneelen aus Stahlblech und Mineralwolle auf einem verzinkten Grundrahmen, jeder mit einer Revisionstür an Scharnieren mit zwei Hebelgriffen. Innen hängen vier staubbeladene Taschenfilter und steht ein freilaufendes Laufrad von 500 mm mit seinem 2,2 kW Motor auf einer Konsole. Die elastischen Stutzen wurden abgesägt und hinterließen an jedem Flansch einen ausgefransten Stoffstumpf, das Paneel neben der Ventilatortür trägt eine waagrechte Delle, das Typenschild fehlt und hinterließ seinen Schatten mit zwei Nietlöchern, das Motorkabel ist unter dem Reparaturschalter gekappt, an der Trennfläche kleben Dichtungsreste und der Grundrahmen ist von Gabelzinken zerkratzt. Die Teile stehen mit 0,3 m Abstand auf vier Kanthölzern, {M_FILTER + M_FDOOR:.0f} kg und {M_FAN + M_NDOOR:.0f} kg; ein Hochhubwagen mit der Gabel unter dem Ventilatorteil hebt sie, und wieder eingebaut sind sie gekuppelt und fördern {FLOW * 3600:.0f} m3/h Abluft.")

PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion, row 54)", "method": "handcrafted", "created": "2026-12-24",
    "references": [
        {"id": "en-1886", "citation": "EN 1886:2007 Ventilation for buildings, air handling units, mechanical performance (casing strength, air leakage, thermal transmittance classes T1 to T5 and thermal bridging classes TB1 to TB5 of framed panel casings)."},
        {"id": "en-13053", "citation": "EN 13053:2019 Ventilation for buildings, air handling units, rating and performance for units, components and sections (velocity classes of the casing cross-section, fan and filter sections)."},
        {"id": "ahu-catalogues", "citation": "Class-typical data of modular air handling units of European makers of the 1995 to 2015 generation, from general knowledge and not from an opened catalogue: frame of 50 mm aluminium profiles with plastic corner pieces, 50 mm double-skin panels (outer sheet 1.0 mm coated, inner sheet 0.8 to 1.0 mm galvanised, mineral wool 90 kg/m3), base frame of galvanised C 100 profiles, sections delivered apart and bolted together on site; a unit of 5000 m3/h has a cross-section of about 1.0 x 1.0 m, bag filters in cells of 592 and 287 mm and a direct-driven free-running impeller of 450 to 500 mm with a 2.2 kW motor; sections weigh 120 to 160 kg per metre; the unit of this asset is a typical member of the family, not one model (authored-estimate)."},
        {"id": "en-15805", "citation": "EN 15805:2009 Particulate air filters for general ventilation, standardised dimensions (face sizes 592 x 592, 287 x 592 and 287 x 287 mm, header frame 25 mm)."},
        {"id": "en-iso-16890-1", "citation": "EN ISO 16890-1:2016 Air filters for general ventilation, technical specifications, requirements and classification based on particulate matter efficiency (bag filters ePM1 and ePM10)."},
        {"id": "iso-5801", "citation": "ISO 5801:2017 Fans, performance testing using standardized airways (fan pressure, air power and efficiency of free-running impellers)."},
        {"id": "iec-60072-1", "citation": "IEC 60072-1:1991 Dimensions and output series for rotating electrical machines, frame numbers 56 to 400 (frame 100L: shaft height 100 mm, foot spacing 160 x 140 mm)."},
        {"id": "iec-60034-30-1", "citation": "IEC 60034-30-1:2014 Rotating electrical machines, efficiency classes of line operated AC motors (2.2 kW four-pole: IE2 84.3 percent)."},
        {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275, density 7850 kg/m3)."},
        {"id": "en-13162", "citation": "EN 13162:2012+A1:2015 Thermal insulation products for buildings, factory made mineral wool products (boards of 90 kg/m3, lambda 0.037 to 0.040 W/mK)."},
        {"id": "en-755-2", "citation": "EN 755-2:2016 Aluminium and aluminium alloys, extruded rod/bar, tube and profiles, mechanical properties (EN AW-6060 T66: proof strength 160 MPa, E 70 GPa)."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C24 softwood, mean density 420 kg/m3 (450 kg/m3 used for the air-dry bearers), E0,mean 11 GPa, fm,k 24 MPa."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (mineral wool, softwood 0.13 W/mK, steel 50 W/mK, aluminium alloys 160 W/mK, polyamide 0.25 W/mK)."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018 (emissivities: coated sheet 0.9, weathered galvanised steel 0.28, anodised aluminium 0.8, plastics and fabrics 0.9, wood 0.9; forced convection in ducts)."},
        {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th ed., ITM 2019 (air handling units, face velocities of filters, pressure losses, motor heat in the air stream)."},
        {"id": "iso-3691-5", "citation": "ISO 3691-5:2014 Industrial trucks, safety requirements and verification, pedestrian-propelled trucks (hand stackers lifted and moved by hand)."},
        {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for representing areas on cuts and sections (hatching)."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and basic principles of presentation."},
    ],
    "notes": T(
        "Dimensions, sheet gauges, masses, air flow, pressures and motor data are typical values of modular air handling units for 5000 m3/h (authored estimates after the cited class-typical data, EN 1886 and EN 13053, nothing is measured), and so are size and mass of the hand stacker (95 kg, lift 0.42 m). No make is meant, the type plate is missing and no label carries text. The ducts and the plant-room floor are not part of the asset: they are represented by the loads at the two flanges and by the eight base contacts. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Maße, Blechdicken, Massen, Luftstrom, Drücke und Motordaten sind typische Werte modularer Lüftungsgeräte für 5000 m3/h (Schätzwerte nach den zitierten klassentypischen Daten, EN 1886 und EN 13053, nichts ist gemessen), ebenso Größe und Masse des Hochhubwagens (95 kg, Hub 0,42 m). Kein Fabrikat ist gemeint, das Typenschild fehlt und kein Schild trägt Text. Kanäle und Zentralenboden gehören nicht zum Asset: sie sind durch die Lasten an den zwei Flanschen und die acht Grundrahmenkontakte dargestellt. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}


def mat(mid, en, de, e, a, rho, k, c, src="literature", ref="incropera-2018", E=None, s=None):
    """🧪️ One material with its radiative, thermal and, where it bears load, mechanical data."""
    m = {"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
    if E:
        m.update(elasticModulusPa=E, strengthPa=s)
    m.update(source=src, reference=ref)
    return m


MATERIALS = [
    mat("coated-steel", "Coil-coated galvanised sheet steel 1.0 mm, light grey, chalked and scuffed", "Bandbeschichtetes verzinktes Stahlblech 1,0 mm, lichtgrau, gekreidet und verschrammt", 0.9, 0.5, 7850, 50, 460, E=210e9, s=140e6),
    mat("galvanised-steel", "Hot-dip galvanised sheet and profile steel DX51D+Z275, dull", "Feuerverzinktes Blech und Profil DX51D+Z275, matt", 0.28, 0.65, 7850, 50, 460, E=210e9, s=140e6),
    mat("galvanised-plate", "Galvanised steel plate 2 mm of the fan bulkhead", "Verzinktes Stahlblech 2 mm der Ventilatortrennwand", 0.28, 0.65, 7850, 50, 460, E=210e9, s=140e6),
    mat("label-ghost", "Unfaded coating where the type plate sat", "Unverblichene Beschichtung an der Stelle des Typenschilds", 0.9, 0.45, 7850, 50, 460),
    mat("mineral-wool", "Mineral-wool board 90 kg/m3 inside the panels", "Mineralwollplatte 90 kg/m3 in den Paneelen", 0.9, 0.6, 90, 0.04, 840, ref="en-13162"),
    mat("aluminium", "Anodised aluminium frame profile 50 x 50 mm, EN AW-6060, dull", "Eloxiertes Aluminium-Rahmenprofil 50 x 50 mm, EN AW-6060, matt", 0.8, 0.4, 2700, 160, 900, ref="en-755-2", E=70e9, s=160e6),
    mat("polyamide", "Black glass-fibre reinforced polyamide of corner pieces, handles, hinges and switch housing", "Schwarzes glasfaserverstärktes Polyamid der Eckstücke, Griffe, Scharniere und des Schaltergehäuses", 0.92, 0.9, 1350, 0.25, 1500, ref="en-iso-10456"),
    mat("filter-media", "Synthetic bag filter medium, grey with dust", "Synthetisches Taschenfiltermedium, grau von Staub", 0.9, 0.8, 250, 0.045, 1300, src="authored-estimate", ref="en-iso-16890-1"),
    mat("painted-steel", "Painted steel of impeller and motor pedestal", "Lackierter Stahl von Laufrad und Motorkonsole", 0.9, 0.7, 7850, 50, 460, E=210e9, s=235e6),
    mat("motor-casing", "Painted die-cast aluminium motor housing with fins", "Lackiertes Aluminiumdruckguss-Motorgehäuse mit Rippen", 0.9, 0.7, 2700, 120, 900),
    mat("connector-fabric", "PVC-coated polyester fabric of the flexible connector, sawn through", "PVC-beschichtetes Polyestergewebe des elastischen Stutzens, durchgesägt", 0.92, 0.85, 1250, 0.17, 1200),
    mat("softwood", "Air-dry softwood bearers C24", "Lufttrockene Nadelholz-Kanthölzer C24", 0.9, 0.6, 450, 0.13, 1600, ref="en-338", E=11e9, s=24e6),
    mat("stacker-steel", "Painted steel S235 of the hand stacker, chipped", "Lackierter Stahl S235 des Hochhubwagens, abgestoßen", 0.9, 0.7, 7850, 50, 460, E=210e9, s=235e6),
    mat("rubber", "Natural rubber of the vibration mounts", "Naturkautschuk der Schwingungsdämpfer", 0.93, 0.9, 1100, 0.16, 1900),
    mat("sealing-foam", "Remnants of the black foam gasket 9 x 2 mm on the joint face", "Reste der schwarzen Schaumstoffdichtung 9 x 2 mm auf der Trennfläche", 0.92, 0.9, 120, 0.05, 1500),
    mat("cable-sheath", "Black PVC sheath of the cut motor cable", "Schwarzer PVC-Mantel des gekappten Motorkabels", 0.92, 0.9, 1400, 0.17, 1100),
]

AREA = {"panels": 17.0, "frame": 5.0, "base-frames": 3.5, "fittings": 0.27, "connectors": 1.2, "filters": 9.7, "fan": 3.3, "motor": 0.335, "bearers": 2.0, "stacker": 3.2}


def circuit(share, film):
    """🌀️ The extract-air stream as the circuit of a region: the air temperature where the region stands, the room air warmed by the given share of the motor heat."""
    return {"key": "fan", "rows": [{"v": 0.5, "supplyTempC": r6(EXTRACT_C + share * RISE / 4), "returnTempC": r6(EXTRACT_C + share * RISE / 4)}, {"v": 1, "supplyTempC": r6(EXTRACT_C + share * RISE), "returnTempC": r6(EXTRACT_C + share * RISE)}], "flowPosition": 0.5, "filmM2KW": film}


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456", gauge=False):
    """🧶️ One thermal layer from thickness, conductivity, density and specific heat; only the panel layers state their thickness as the gauge of their sheets."""
    out = {"id": lid, "title": T(en, de), "kind": kind, "material": material, "resistanceM2KW": round(t / k, 6), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}
    if gauge:
        out["thicknessM"] = t
    return out


def region(rid, en, de, kind, model, material, length, geometry, layers, extra, src="authored-estimate", ref="ahu-catalogues"):
    """🔥️ One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


THERMAL = {
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": ROOM_C, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "fan", "title": T("Extract air through the unit", "Abluft durch das Gerät"), "levels": [
            {"v": 0, "title": T("Fan off, stored or still", "Ventilator aus, gelagert oder stehend")},
            {"v": 0.5, "title": T("Half speed, 2500 m3/h", "Halbe Drehzahl, 2500 m3/h")},
            {"v": 1, "title": T("Design flow, 5000 m3/h of 22 degC extract air, 2.0 kW at the motor terminals", "Auslegungsstrom, 5000 m3/h Abluft mit 22 °C, 2,0 kW an den Motorklemmen")}]},
    ],
    "regions": [
        region("panels", "Sandwich panels and door leaves, both faces", "Sandwichpaneele und Türblätter, beide Seiten", "surface", "hydronic", "coated-steel", 1.0, "vertical-plate",
               [layer("core", "Mineral wool 48 mm, 90 kg/m3", "Mineralwolle 48 mm, 90 kg/m3", "insulation", "mineral-wool", TC, 0.04, 90, 840, ref="en-13162", gauge=True),
                layer("sheet", "Sheet steel 1.0 mm on both faces: coated outside, galvanised inside", "Stahlblech 1,0 mm auf beiden Seiten: außen beschichtet, innen verzinkt", "metal", "coated-steel", TO, 50, 7850, 460, ref="en-10346", gauge=True)],
               {"hydronic": circuit(0.5, 0.08)}),
        region("frame", "Aluminium frame profiles with corner pieces, a thermal bridge without break", "Aluminium-Rahmenprofile mit Eckstücken, eine Wärmebrücke ohne Trennung", "surface", "hydronic", "aluminium", 1.0, "vertical-plate",
               [layer("profile", "Hollow aluminium profile 50 mm, 2 mm walls round an air chamber", "Aluminium-Hohlprofil 50 mm, 2 mm Wände um eine Luftkammer", "metal", "aluminium", P, 0.3, 300, 900, src="authored-estimate", ref="en-1886")],
               {"hydronic": circuit(0.5, 0.08)}, ref="en-1886"),
        region("base-frames", "Galvanised base frames", "Verzinkte Grundrahmen", "surface", "passive", "galvanised-steel", 0.1, "vertical-plate",
               [layer("profile", "Galvanised C profile 3 mm", "Verzinktes C-Profil 3 mm", "metal", "galvanised-steel", 0.003, 50, 7850, 460, ref="en-10346")], {}),
        region("fittings", "Handles, hinges, isolator, cable stub and pressure gauge", "Griffe, Scharniere, Reparaturschalter, Kabelstumpf und Manometer", "surface", "passive", "polyamide", 0.1, "vertical-plate",
               [layer("housing", "Polyamide housing 3 mm", "Polyamidgehäuse 3 mm", "polymer", "polyamide", 0.003, 0.25, 1350, 1500)], {}),
        region("connectors", "Flange frames with the sawn fabric stubs", "Flanschrahmen mit den abgesägten Stoffstümpfen", "surface", "hydronic", "galvanised-steel", 0.7, "vertical-plate",
               [layer("flange", "Galvanised flange profile 1.5 mm", "Verzinktes Flanschprofil 1,5 mm", "metal", "galvanised-steel", 0.0015, 50, 7850, 460, ref="en-10346")],
               {"hydronic": circuit(0.5, 0.06)}),
        region("filters", "Filter wall with four bag filters, 18 pockets", "Filterwand mit vier Taschenfiltern, 18 Taschen", "surface", "hydronic", "filter-media", 0.5, "vertical-plate",
               [layer("medium", "Filter medium 4 mm with its dust cake", "Filtermedium 4 mm mit Staubkuchen", "insulation", "filter-media", 0.004, 0.045, 250, 1300, src="authored-estimate", ref="en-iso-16890-1")],
               {"hydronic": circuit(0, 0.03)}, ref="en-15805"),
        region("fan", "Bulkhead, inlet cone, impeller and pedestal in the air stream", "Trennwand, Einströmdüse, Laufrad und Konsole im Luftstrom", "surface", "hydronic", "painted-steel", 0.5, "vertical-plate",
               [layer("steel", "Sheet steel 3 mm", "Stahlblech 3 mm", "metal", "painted-steel", 0.003, 50, 7850, 460, ref="en-10346")],
               {"hydronic": circuit(1, 0.03)}, ref="iso-5801"),
        region("motor", "Motor 2.2 kW, frame 100L, with cowl and terminal box", "Motor 2,2 kW, Baugröße 100L, mit Haube und Klemmenkasten", "engine", "operating", "motor-casing", 0.2, "cylinder",
               [layer("housing", "Finned die-cast housing 6 mm", "Verripptes Druckgussgehäuse 6 mm", "metal", "motor-casing", 0.006, 120, 2700, 900)],
               {"operating": {"key": "fan", "heatW": round(P_IN * (1 - 0.843))}, "ratedPowerW": P_PLATE, "ratedPowerBasis": "electrical-input"}, ref="iec-60034-30-1"),
        region("bearers", "Four squared softwood bearers", "Vier Nadelholz-Kanthölzer", "surface", "passive", "softwood", 0.1, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", "softwood", 0.02, 0.13, 450, 1600, ref="en-338")], {}, src="literature", ref="en-338"),
        region("stacker", "Hand stacker with mast, legs and forks", "Hochhubwagen mit Mast, Radarmen und Gabel", "surface", "passive", "stacker-steel", 0.1, "vertical-plate",
               [layer("steel", "Painted steel 5 mm", "Lackierter Stahl 5 mm", "metal", "stacker-steel", 0.005, 50, 7850, 460, src="authored-estimate", ref="iso-3691-5")], {}, ref="iso-3691-5"),
    ],
    "emitters": [
        {"id": "exhaust-air", "kind": "vent", "title": T("Extract air leaving the discharge opening", "Abluft an der Ausblasöffnung"), "anchor": "outlet", "directionDeg": 0, "diameterM": 0.67, "operatingKey": "fan", "volumeFlowM3S": r6(FLOW), "temperatureRiseK": r6(EXTRACT_C + RISE - ROOM_C), "source": "authored-estimate", "reference": "en-13053"},
    ],
    "assumptions": [
        T(f"Stored, lifted and inspected, the unit is cold and at the {ROOM_C:.0f} degC of the hall. Reinstalled as the extract unit of a plant in a {ROOM_C:.0f} degC plant room, it draws {FLOW * 3600:.0f} m3/h of {EXTRACT_C:.0f} degC room air through the bag filters ({FLOW / 0.77:.1f} m/s on 0.77 m2 of filter face) and the impeller; the motor takes {P_IN / 1000:.1f} kW at the duty point (about 800 Pa total pressure, fan 65 percent, motor 84 percent), all of which ends as heat in the air and warms it by {RISE:.1f} K. The air stream is the circuit of the model: panels, frame, filters and fan parts take its temperature through their layers and an air-side film.",
          f"Gelagert, gehoben und geprüft ist das Gerät kalt und hat die {ROOM_C:.0f} °C der Halle. Als Abluftgerät einer Anlage in einer {ROOM_C:.0f} °C kalten Zentrale wieder eingebaut, saugt es {FLOW * 3600:.0f} m3/h Raumluft mit {EXTRACT_C:.0f} °C durch die Taschenfilter ({FLOW / 0.77:.1f} m/s auf 0,77 m2 Filterfläche) und das Laufrad; der Motor nimmt im Betriebspunkt {P_IN / 1000:.1f} kW auf (etwa 800 Pa Gesamtdruck, Ventilator 65 Prozent, Motor 84 Prozent), die ganz als Wärme in der Luft enden und sie um {RISE:.1f} K erwärmen. Der Luftstrom ist der Kreis des Modells: Paneele, Rahmen, Filter und Ventilatorteile übernehmen seine Temperatur durch ihre Schichten und einen luftseitigen Film."),
        T(f"The nameplate counts the electrical input of the 2.2 kW motor at rated load, {P_PLATE:.0f} W at 84.3 percent (IE2); the motor housing releases its losses of about {P_IN * (1 - 0.843):.0f} W into the air stream. The 50 mm panels have a thermal transmittance of about 0.7 W/m2K, so their outer face stays within 1 K of the plant room, while the unbroken aluminium frame is a thermal bridge and shows warmer.",
          f"Das Typenschild zählt die elektrische Aufnahme des 2,2 kW Motors bei Nennlast, {P_PLATE:.0f} W bei 84,3 Prozent (IE2); das Motorgehäuse gibt seine Verluste von etwa {P_IN * (1 - 0.843):.0f} W an den Luftstrom ab. Die 50 mm Paneele haben einen Wärmedurchgangskoeffizienten von etwa 0,7 W/m2K, ihre Außenseite bleibt daher innerhalb von 1 K der Zentrale, während der ungetrennte Aluminiumrahmen eine Wärmebrücke ist und wärmer erscheint."),
        T("Worn surfaces carry the emissivities of their state (Incropera): chalked coil coating 0.9, dull galvanising 0.28 (about 0.1 when new), anodised aluminium 0.8, dust-laden filter medium 0.9. The area of the panels counts both faces, because the stored sections stand open at their joint faces and openings.",
          "Gealterte Oberflächen haben die Emissionsgrade ihres Zustands (Incropera): gekreidete Bandbeschichtung 0,9, matte Verzinkung 0,28 (neu etwa 0,1), eloxiertes Aluminium 0,8, staubbeladenes Filtermedium 0,9. Die Fläche der Paneele zählt beide Seiten, weil die gelagerten Teile an Trennflächen und Öffnungen offen stehen."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T(f"No support is permanent: each pose names its contacts. Stored, the filter section of {M_FILTER + M_FDOOR:.0f} kg and the fan section of {M_FAN + M_NDOOR:.0f} kg stand with their base frames on two 100 x 100 mm softwood bearers each, which rest with their eight ends on the floor (contacts, friction 0.5); lifted, the fan section lies with its base frame on the two forks of the hand stacker 0.44 m apart, whose two load rollers and two castors stand on the floor in every pose; reinstalled, both sections stand with the four corners of their base frames on the plant-room floor.",
      f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert stehen der Filterteil von {M_FILTER + M_FDOOR:.0f} kg und der Ventilatorteil von {M_FAN + M_NDOOR:.0f} kg mit ihren Grundrahmen auf je zwei Nadelholz-Kanthölzern 100 x 100 mm, die mit ihren acht Enden auf dem Boden liegen (Kontakte, Reibung 0,5); gehoben liegt der Ventilatorteil mit seinem Grundrahmen auf den zwei 0,44 m auseinander stehenden Zinken des Hochhubwagens, dessen zwei Lastrollen und zwei Lenkrollen in jeder Pose auf dem Boden stehen; eingebaut stehen beide Teile mit den vier Ecken ihrer Grundrahmen auf dem Zentralenboden."),
    T(f"The solver treats the whole asset as one rigid body: in the lifted pose the filter section on its bearers and the {M_BEARERS / 2:.1f} kg of the two free bearers share the contacts with the wheels of the stacker, in the stored poses the wheels take a share of the unit that the bearers really carry, and in the reinstalled poses the {M_BEARERS + M_STACKER + M_FORKS:.1f} kg of bearers and stacker left beside the unit are counted in the reactions ({100 * (M_BEARERS + M_STACKER + M_FORKS) / M_TOTAL:.1f} percent of the asset weight).",
      f"Der Löser behandelt das ganze Asset als einen starren Körper: in der gehobenen Pose teilen sich der Filterteil auf seinen Kanthölzern und die {M_BEARERS / 2:.1f} kg der zwei freien Kanthölzer die Kontakte mit den Rollen des Hochhubwagens, in den Lagerposen nehmen die Rollen einen Teil des Geräts auf, den in Wirklichkeit die Kanthölzer tragen, und in den Einbauposen gehen die {M_BEARERS + M_STACKER + M_FORKS:.1f} kg der neben dem Gerät bleibenden Kanthölzer und des Hochhubwagens in die Reaktionen ein ({100 * (M_BEARERS + M_STACKER + M_FORKS) / M_TOTAL:.1f} Prozent des Assetgewichts)."),
    T(f"The load path of a section is its base frame: two C 100 x 50 x 3 rails (together A {2 * C_AREA * 1e4:.1f} cm2, I {2 * C_I * 1e8:.0f} cm4) under the frame rings; a door leaf spans as a sandwich of its two sheets between two hinges. Reinstalled and running, the pressure difference between suction and discharge opening pushes the unit with about {THRUST:.0f} N against the air flow, and each duct connection hangs with 30 N on its flange.",
      f"Der Lastpfad eines Teils ist sein Grundrahmen: zwei Holme C 100 x 50 x 3 (zusammen A {2 * C_AREA * 1e4:.1f} cm2, I {2 * C_I * 1e8:.0f} cm4) unter den Rahmenringen; ein Türblatt spannt als Sandwich seiner zwei Bleche zwischen zwei Scharnieren. Eingebaut und in Betrieb schiebt der Druckunterschied zwischen Ansaug- und Ausblasöffnung das Gerät mit etwa {THRUST:.0f} N gegen die Luftrichtung, und jeder Kanalanschluss hängt mit 30 N an seinem Flansch."),
], "clinical": False}

NEW_TAGS = {
    "air-handling-unit": T("air handling unit", "Lüftungsgerät"),
    "bag-filter": T("bag filter", "Taschenfilter"),
    "plug-fan": T("plug fan", "freilaufendes Rad"),
    "flexible-connector": T("flexible connector", "elastischer Stutzen"),
    "base-frame": T("base frame", "Grundrahmen"),
    "inspection-door": T("inspection door", "Revisionstür"),
    "dented": T("dented", "eingedellt"),
    "hand-stacker": T("hand stacker", "Hochhubwagen"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "ventilation", "air-handling", "air-handling-unit", "extract-air", "bag-filter", "plug-fan", "fan", "electric-motor", "sandwich-panel", "mineral-wool", "aluminium", "galvanised-steel", "sheet-steel",
           "inspection-door", "hinged-door", "flexible-connector", "base-frame", "dented", "dismantled", "two-part", "section", "timber", "hand-stacker", "operating", "thermal"]


def tags():
    """🏷️ The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(regions, on_bearers):
    """🌬️ The region binding of a pose: everything indoors and unlit; the bearers on the floor, the base frames on bearers or floor."""
    out = {}
    for r in regions:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if r == "bearers":
            b = {"exposedFraction": 0.75, "sunlitFraction": 0, "contact": {"fraction": 0.25, "tempC": ROOM_C}}
        if r == "base-frames":
            b = {"exposedFraction": 0.94 if on_bearers else 0.8, "sunlitFraction": 0, "contact": {"fraction": 0.06 if on_bearers else 0.2, "tempC": ROOM_C}}
        out[r] = b
    return out


def door_bone(bid, parent, x0, x1, mass, en, de):
    """🚪️ The bone of an inspection door: it points up along the hinge line at the downstream edge of the leaf and turns about it."""
    w = x1 - x0
    a_o, a_i = w * TO, w * TI
    return {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x1 - BONES[parent][0]), "y": r6(YI0 - YB), "z": -HALF, "angleDeg": 90, "lengthM": r6(YI1 - YI0),
            "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": 110},
            "mass": {"kg": r6(mass), "comX": r6((YI1 - YI0) / 2), "comY": r6(w / 2), "distribution": "point", "source": "authored-estimate", "reference": "ahu-catalogues"},
            "section": {"areaM2": r6(a_o + a_i), "secondMomentM4": float(f"{a_o * a_i / (a_o + a_i) * (P - 0.001) ** 2:.4e}"), "extremeFibreM": P / 2, "material": "coated-steel", "title": T(f"Sandwich of two sheets {w * 1000:.0f} x 1.0 mm, 49 mm apart", f"Sandwich aus zwei Blechen {w * 1000:.0f} x 1,0 mm im Abstand von 49 mm")}}


def section_bone(bid, parent, x, y, L, mass, com, en, de):
    """📦️ The bone of one casing section: it runs along the base frame and is raised and lowered."""
    return {"id": bid, "parent": parent, "title": T(en, de), "x": x, "y": y, "angleDeg": 0, "lengthM": L, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -YB, "maxM": 2.0},
            "mass": {"kg": r6(mass), "comX": com[0], "comY": com[1], "distribution": "point", "source": "authored-estimate", "reference": "ahu-catalogues"},
            "section": {"areaM2": r6(2 * C_AREA), "secondMomentM4": float(f"{2 * C_I:.4e}"), "extremeFibreM": 0.05, "material": "galvanised-steel", "title": T("Two base rails C 100 x 50 x 3", "Zwei Grundrahmenholme C 100 x 50 x 3")}}


def document():
    """📄️ The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "bearers", "parent": "floor", "title": T("Four squared softwood bearers 100 x 100 x 1200 mm, two under each section (stay on the floor when a section is lifted)", "Vier Nadelholz-Kanthölzer 100 x 100 x 1200 mm, je zwei unter einem Teil (bleiben beim Anheben am Boden liegen)"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": XE, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_BEARERS), "comX": r6(sum(BEAR_X) / 4), "comY": YB / 2, "distribution": "point", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": 0.01, "secondMomentM4": r6(0.1 ** 4 / 12), "extremeFibreM": 0.05, "material": "softwood", "title": T("Squared timber 100 x 100 mm", "Kantholz 100 x 100 mm")}},
        {"id": "stacker", "parent": "floor", "title": T("Hand stacker standing behind the fan section with its legs under it (stays where it is when the unit is carried off)", "Hochhubwagen, steht hinter dem Ventilatorteil, die Radarme darunter (bleibt stehen, wenn das Gerät weggebracht wird)"),
         "x": XN, "y": 0, "angleDeg": 0, "lengthM": LN, "joint": {"type": "fixed"},
         "mass": {"kg": M_STACKER, "comX": 0.75, "comY": 0.45, "distribution": "point", "source": "authored-estimate", "reference": "iso-3691-5"},
         "section": {"areaM2": 0.00336, "secondMomentM4": 1.03e-06, "extremeFibreM": 0.0225, "material": "stacker-steel", "title": T("Two straddle legs, tube 80 x 45 x 8 mm", "Zwei Radarme, Rohr 80 x 45 x 8 mm")}},
        {"id": "stacker-forks", "parent": "stacker", "title": T("Fork carriage of the stacker, raised in the mast by the hydraulic cylinder", "Gabelschlitten des Hochhubwagens, vom Hydraulikzylinder im Mast gehoben"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": LN,
         "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.42},
         "mass": {"kg": M_FORKS, "comX": 0.75, "comY": 0.20, "distribution": "point", "source": "authored-estimate", "reference": "iso-3691-5"},
         "section": {"areaM2": 0.0144, "secondMomentM4": 4.32e-06, "extremeFibreM": 0.03, "material": "stacker-steel", "title": T("Two fork arms 120 x 60 mm", "Zwei Gabelzinken 120 x 60 mm")}},
        {"id": "carrier", "parent": "floor", "title": T("Travel of the unit from the dealer's bearers to its place in the plant room (massless)", "Weg des Geräts von den Kanthölzern des Händlers an seinen Platz in der Zentrale (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01,
         "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 6.0}},
        section_bone("fan-section", "carrier", XN, YB, LN, M_FAN, (0.78, 0.50), "Fan section 1.5 m: casing on its base frame with bulkhead, inlet cone, impeller, motor on its pedestal, isolator and discharge flange", "Ventilatorteil 1,5 m: Gehäuse auf seinem Grundrahmen mit Trennwand, Einströmdüse, Laufrad, Motor auf Konsole, Reparaturschalter und Ausblasflansch"),
        {"id": "filter-slide", "parent": "carrier", "title": T("Coupling travel of the filter section towards the fan section, 0.3 m (massless)", "Kupplungsweg des Filterteils zum Ventilatorteil, 0,3 m (masselos)"), "x": XF, "y": YB, "angleDeg": 0, "lengthM": 0.01,
         "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": GAP}},
        section_bone("filter-section", "filter-slide", 0, 0, LF, M_FILTER, (0.45, 0.52), "Filter section 0.9 m: casing on its base frame with filter wall, four bag filters, pressure gauge and intake flange", "Filterteil 0,9 m: Gehäuse auf seinem Grundrahmen mit Filterwand, vier Taschenfiltern, Manometer und Ansaugflansch"),
        door_bone("filter-door", "filter-section", FD[0], FD[1], M_FDOOR, "Inspection door of the filter section, 550 x 900 mm, hinged at its downstream edge", "Revisionstür des Filterteils, 550 x 900 mm, an ihrer abströmseitigen Kante angeschlagen"),
        door_bone("fan-door", "fan-section", ND[0], ND[1], M_NDOOR, "Inspection door of the fan section, 700 x 900 mm, hinged at its downstream edge", "Revisionstür des Ventilatorteils, 700 x 900 mm, an ihrer abströmseitigen Kante angeschlagen"),
    ]
    anchors, ground, base = [], [], []
    for k, xc in enumerate(BEAR_X):
        for z, name, de in ((-0.55, "right", "rechtes"), (0.55, "left", "linkes")):
            aid = f"bearer-ground-{k}-{name}"
            ground.append(aid)
            anchors.append({"id": aid, "bone": "bearers", "x": r6(xc), "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.10, "frictionCoefficient": 0.5,
                            "title": T(f"Bearer {k + 1}, {name} end on the hall floor", f"Kantholz {k + 1}, {de} Ende auf dem Hallenboden")})
    wheels = []
    for name, x, z, en, de in (("roller-a", LEG_X[0], -0.41, "Load roller under the leg towards the filter section", "Lastrolle am Radarm zum Filterteil hin"), ("roller-b", LEG_X[1], -0.41, "Load roller under the leg towards the discharge", "Lastrolle am Radarm zum Ausblas hin"),
                               ("castor-a", XN + 0.50, 0.86, "Castor towards the filter section", "Lenkrolle zum Filterteil hin"), ("castor-b", XN + 1.00, 0.86, "Castor towards the discharge", "Lenkrolle zum Ausblas hin")):
        wheels.append(f"stacker-{name}")
        anchors.append({"id": f"stacker-{name}", "bone": "stacker", "x": r6(x - XN), "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.04, "footprintWidthM": 0.03, "frictionCoefficient": 0.3,
                        "title": T(f"{en}, on the hall floor", f"{de}, auf dem Hallenboden")})
    for pre, bone, L, en, de in (("filter", "filter-section", LF, "filter section", "Filterteils"), ("fan", "fan-section", LN, "fan section", "Ventilatorteils")):
        k = 0
        for x in (0.05, L - 0.05):
            for z in (-0.45, 0.45):
                aid = f"base-{pre}-{k}"
                base.append(aid)
                anchors.append({"id": aid, "bone": bone, "x": r6(x), "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.05, "frictionCoefficient": 0.5,
                                "title": T(f"Corner {k + 1} of the base frame of the {en} on the plant-room floor", f"Ecke {k + 1} des Grundrahmens des {de} auf dem Zentralenboden")})
                k += 1
    anchors.append({"id": "outlet", "bone": "fan-section", "x": LN, "y": r6(AXY - YB), "z": 0, "kind": "emitter", "title": T("Centre of the discharge opening", "Mitte der Ausblasöffnung")})
    anchors.append({"id": "intake-flange", "bone": "filter-section", "x": 0, "y": r6(AXY - YB), "z": 0, "kind": "load", "title": T("Intake flange, where the extract duct is connected", "Ansaugflansch, an dem der Abluftkanal anschließt")})
    anchors.append({"id": "discharge-flange", "bone": "fan-section", "x": LN, "y": r6(AXY - YB), "z": 0, "kind": "load", "title": T("Discharge flange, where the exhaust duct is connected", "Ausblasflansch, an dem der Fortluftkanal anschließt")})
    off = {"fan": 0}
    placed = {"carrier": {"dx": SET_DOWN}, "filter-slide": {"dx": GAP}, "filter-section": {"dy": -YB}, "fan-section": {"dy": -YB}}
    opened = {"filter-door": {"twistDeg": DOOR_OPEN}, "fan-door": {"twistDeg": DOOR_OPEN}}
    service = [
        {"id": "fan-thrust", "kind": "imposed", "title": T(f"Pressure thrust of the running fan, {THRUST:.0f} N against the air flow", f"Druckschub des laufenden Ventilators, {THRUST:.0f} N gegen die Luftrichtung"), "bone": "fan-section", "x": 0.375, "y": r6(AXY - YB), "z": 0, "fxN": -THRUST, "fyN": 0, "source": "authored-estimate", "reference": "iso-5801"},
        {"id": "intake-duct", "kind": "imposed", "title": T("Flexible duct connection on the intake flange, 30 N", "Elastischer Kanalanschluss am Ansaugflansch, 30 N"), "anchor": "intake-flange", "fxN": 0, "fyN": -30, "source": "authored-estimate"},
        {"id": "discharge-duct", "kind": "imposed", "title": T("Flexible duct connection on the discharge flange, 30 N", "Elastischer Kanalanschluss am Ausblasflansch, 30 N"), "anchor": "discharge-flange", "fxN": 0, "fyN": -30, "source": "authored-estimate"},
    ]
    still = {"operating": off, "regions": binding(regions, True), "emitters": {"exhaust-air": 0}}
    poses = [
        {"id": "stored", "title": T("Stored on bearers", "Auf Kanthölzern gelagert"), "description": T(
            "Dismantled into its two sections, the unit stands in the hall of the dealer: filter section and fan section 0.3 m apart on two squared timbers each, doors shut, the joint faces open, a ragged fabric stub on each outer flange; a hand stacker stands ready behind the fan section with its forks under the base frame.",
            "In seine zwei Teile zerlegt steht das Gerät in der Halle des Händlers: Filterteil und Ventilatorteil mit 0,3 m Abstand auf je zwei Kanthölzern, die Türen geschlossen, die Trennflächen offen, an jedem äußeren Flansch ein ausgefranster Stoffstumpf; hinter dem Ventilatorteil steht ein Hochhubwagen bereit, die Gabel unter dem Grundrahmen."),
         "bones": {}, "ground": "authored", "contacts": ground + wheels, "thermal": still, "loads": []},
        {"id": "doors-open", "title": T("Both inspection doors open", "Beide Revisionstüren offen"), "description": T(
            f"For a buyer both doors stand open at {DOOR_OPEN} degrees on their hinges: the filter section shows its four dust-grey bag filters, the fan section the impeller on the inlet cone and the motor on its pedestal.",
            f"Für einen Käufer stehen beide Türen an ihren Scharnieren {DOOR_OPEN} Grad offen: der Filterteil zeigt seine vier staubgrauen Taschenfilter, der Ventilatorteil das Laufrad an der Einströmdüse und den Motor auf seiner Konsole."),
         "bones": opened, "ground": "authored", "contacts": ground + wheels, "thermal": still, "loads": []},
        {"id": "lifted", "title": T("Fan section lifted by the hand stacker", "Ventilatorteil vom Hochhubwagen angehoben"), "description": T(
            f"The hand stacker stands on the floor behind the fan section, its legs and forks between the two bearers; the forks have lifted the {M_FAN + M_NDOOR:.0f} kg fan section 0.40 m by its base frame, the filter section and all four bearers stay on the floor.",
            f"Der Hochhubwagen steht hinter dem Ventilatorteil auf dem Boden, Radarme und Gabel zwischen den zwei Kanthölzern; die Gabel hat den {M_FAN + M_NDOOR:.0f} kg schweren Ventilatorteil an seinem Grundrahmen 0,40 m angehoben, der Filterteil und alle vier Kanthölzer bleiben am Boden."),
         "bones": {"fan-section": {"dy": LIFT}, "stacker-forks": {"dy": LIFT}}, "ground": "authored", "contacts": ground[:4] + wheels, "thermal": still, "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled, coupled, fan running", "Wieder eingebaut, gekuppelt, Ventilator läuft"), "description": T(
            f"Set down on the plant-room floor beside the bearers, the filter section pushed against the fan section and bolted to it: the fan extracts {FLOW * 3600:.0f} m3/h of {EXTRACT_C:.0f} degC room air through the bag filters, the motor draws {P_IN / 1000:.1f} kW and the air leaves the discharge opening {RISE:.1f} K warmer.",
            f"Neben den Kanthölzern auf dem Zentralenboden abgesetzt, der Filterteil an den Ventilatorteil geschoben und mit ihm verschraubt: der Ventilator saugt {FLOW * 3600:.0f} m3/h Raumluft mit {EXTRACT_C:.0f} °C durch die Taschenfilter, der Motor nimmt {P_IN / 1000:.1f} kW auf, und die Luft verlässt die Ausblasöffnung um {RISE:.1f} K wärmer."),
         "bones": placed, "ground": "authored", "contacts": base + wheels, "thermal": {"operating": {"fan": 1}, "regions": binding(regions, False), "emitters": {"exhaust-air": 1}}, "loads": service},
        {"id": "reinstalled-off", "title": T("Reinstalled, coupled, fan off", "Wieder eingebaut, gekuppelt, Ventilator aus"), "description": T(
            "The same place in the plant room with the fan off: the coupled unit stands cold on its base frames, only its weight and the two duct connections load the floor.",
            "Derselbe Platz in der Zentrale bei abgeschaltetem Ventilator: das gekuppelte Gerät steht kalt auf seinen Grundrahmen, nur sein Gewicht und die zwei Kanalanschlüsse belasten den Boden."),
         "bones": placed, "ground": "authored", "contacts": base + wheels, "thermal": {"operating": off, "regions": binding(regions, False), "emitters": {"exhaust-air": 0}}, "loads": service[1:]},
    ]
    clips = [
        {"id": "lift", "title": T("Lift the fan section", "Ventilatorteil anheben"), "description": T(
            "The forks of the hand stacker already lie under the base frame; after two seconds of pumping they take the weight and raise the fan section 0.40 m clear of its bearers in five seconds.",
            "Die Gabel des Hochhubwagens liegt schon unter dem Grundrahmen; nach zwei Sekunden Pumpen übernimmt sie das Gewicht und hebt den Ventilatorteil in fünf Sekunden 0,40 m über seine Kanthölzer."),
         "durationS": 9, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 7, "pose": "lifted", "ease": "smooth"}, {"t": 9, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 9} for a in ground[:4]] + [{"anchor": a, "fromS": 0, "toS": 2.2} for a in ground[4:]] + [{"anchor": a, "fromS": 0, "toS": 9} for a in wheels],
         "phases": [{"id": "take-up", "fromS": 0, "toS": 2, "title": T("Taking up the weight", "Last aufnehmen")}, {"id": "hoist", "fromS": 2, "toS": 7, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 7, "toS": 9, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.2, "kind": "contact-off", "title": T("Base frame leaves the bearers", "Grundrahmen verlässt die Kanthölzer"), "target": "fan-section"}],
         "tracks": []},
        {"id": "open-doors", "title": T("Open and shut the inspection doors", "Revisionstüren öffnen und schließen"), "description": T(
            f"The lever handles are turned after one second, both doors swing open to {DOOR_OPEN} degrees within three seconds, stay open for the look at filters and fan and are shut again.",
            f"Nach einer Sekunde werden die Hebelgriffe gedreht, beide Türen schwingen in drei Sekunden auf {DOOR_OPEN} Grad auf, bleiben für den Blick auf Filter und Ventilator offen und werden wieder geschlossen."),
         "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "doors-open", "ease": "smooth"}, {"t": 7, "pose": "doors-open", "ease": "smooth"}, {"t": 10, "pose": "stored", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in ground + wheels],
         "phases": [{"id": "unlatch", "fromS": 0, "toS": 1, "title": T("Unlatching", "Entriegeln")}, {"id": "open", "fromS": 1, "toS": 4, "title": T("Opening", "Öffnen")}, {"id": "look", "fromS": 4, "toS": 7, "title": T("Inspecting", "Prüfen")}, {"id": "shut", "fromS": 7, "toS": 10, "title": T("Shutting", "Schließen")}],
         "events": [{"t": 1, "kind": "motion", "title": T("Latches released", "Verschlüsse gelöst"), "target": "filter-door"}, {"t": 10, "kind": "motion", "title": T("Doors latched", "Türen verriegelt"), "target": "fan-door"}],
         "tracks": []},
        {"id": "fan-start", "title": T("Fan start after reinstallation", "Ventilatorstart nach dem Wiedereinbau"), "description": T(
            f"The coupled unit stands cold; the fan starts after thirty seconds and runs up to the design flow in one minute, and the {EXTRACT_C:.0f} degC extract air warms panels, frame, filters and fan over the next minutes.",
            f"Das gekuppelte Gerät steht kalt; der Ventilator startet nach dreißig Sekunden und läuft in einer Minute auf den Auslegungsstrom hoch, und die Abluft mit {EXTRACT_C:.0f} °C erwärmt Paneele, Rahmen, Filter und Ventilator in den folgenden Minuten."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in base + wheels],
         "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design flow", "Auslegungsstrom")}],
         "events": [{"t": 30, "kind": "operating", "title": T("Fan starts", "Ventilator startet"), "target": "fan"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "fan"}],
         "tracks": [{"target": "operating:fan", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]},
                    {"target": "emitter:exhaust-air", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]}]},
    ]
    models = {50: scale_50(), 100: scale_100(), 200: scale_200(), 500: scale_500()}
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Modular Air Handling Unit", "Gebrauchtes modulares Lüftungsgerät"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": YT, "widthM": XEND, "depthM": r6(BEAR_HALF + 0.92), "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "floor", "bones": bones},
        "volumes": {str(k): m.volume(DECISIONS_3D[k]) for k, m in models.items()},
        "anchors": anchors,
        "representations": {str(k): representation(k, m.geometry()) for k, m in models.items()},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, models


if __name__ == "__main__":
    doc, models = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print(f"[DEBUG] filter {M_FILTER:.1f} + door {M_FDOOR:.1f} kg; fan {M_FAN:.1f} + door {M_NDOOR:.1f} kg; unit {M_UNIT:.1f} kg; bearers {M_BEARERS:.1f} kg; total {M_TOTAL:.1f} kg; rise {RISE:.2f} K")
    print("[DEBUG] solids " + "; ".join(f"1:{k} {len(m.body)}/{len(m.thermal)}/{len(m.structure)}" for k, m in models.items()))
