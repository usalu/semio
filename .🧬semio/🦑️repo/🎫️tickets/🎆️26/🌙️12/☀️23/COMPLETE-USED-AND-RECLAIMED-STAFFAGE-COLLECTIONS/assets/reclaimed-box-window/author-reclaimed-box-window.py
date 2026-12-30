#!/usr/bin/env python3
"""🪟️ Authors the staffage asset `reclaimed-box-window`: a dismantled Gründerzeit box window 1.10 x 1.80 m with outer and inner casement pairs, transom lights and espagnolette bolts, leaning in an A-frame rack.

Every number of the document is chosen here by hand and written once to `🔣️.json` next to this file; run `python3 author-reclaimed-box-window.py`.

@see ../../brief.md — the contract of this completion wave
@see ../../reports/reclaimed-box-window.md — reference table, measurements and notes for the style modellers
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = os.path.join(HERE, "..", "..", "tags.json")

W_, H, D = 1.10, 1.80, 0.23
ZO = D / 2
OF_W, OF_D, OF_RW, OF_RD = 0.090, 0.045, 0.015, 0.020
IF_W, IF_D, IF_RW, IF_RD = 0.045, 0.045, 0.012, 0.020
LIN_T = 0.020
D_IF = D - IF_D
LEAF_W, LEAF_T, REB_W, REB_D = 0.055, 0.038, 0.010, 0.013
GLASS_T = 0.003
DF_O, DF_I = OF_D - OF_RD, D - IF_RD
XM = W_ / 2
OX0, OX1 = OF_W - OF_RW, W_ - OF_W + OF_RW
IX0, IX1 = IF_W - IF_RW, W_ - IF_W + IF_RW
OT_Y0, OT_Y1 = 1.20, 1.29
IT_Y0, IT_Y1 = 1.2225, 1.2675
OY0, OY1, OY2, OY3 = OX0, OT_Y0 + OF_RW, OT_Y1 - OF_RW, H - OF_W + OF_RW
IY0, IY1, IY2, IY3 = IX0, IT_Y0 + IF_RW, IT_Y1 - IF_RW, H - IF_W + IF_RW
BAR_Y, BAR_WEB, BAR_FL = 0.80, 0.014, 0.030
HINGE_R, HINGE_H = 0.007, 0.07
STRIP_W, STRIP_T = 0.045, 0.012
ROD_R = 0.006
HANDLE_Y = 0.62
LUG_L, LUG_H, LUG_T, LUG_D, LUG_CUT = 0.08, 0.03, 0.008, 0.060, 0.025
LUG_Y = (0.40, 1.40)
DRIP_P, DRIP_H, DRIP_Y = 0.035, 0.040, 0.095
RHO_PINE, RHO_GLASS, RHO_PUTTY, RHO_IRON, RHO_MORTAR = 520.0, 2500.0, 2000.0, 7850.0, 1800.0
LEAN = 5.0
TAN, COS, SIN = math.tan(math.radians(LEAN)), math.cos(math.radians(LEAN)), math.sin(math.radians(LEAN))
RUN_H, RUN_W, POST = 0.06, 0.06, 0.05
HB = RUN_H + 0.04
XT = (0.035, 1.065)
POST_TOP = 1.885
D_POST = POST / COS
RUN_Z0, RUN_Z1 = -0.25, 0.62
TIE_Z = (-0.15, 0.52)
BAR_A = (0.80, 0.85)
BEARER_X = 0.10
TRAVEL, LIFT, PARAPET = 2.0, 1.0, 0.90
OPEN_OUTER, OPEN_INNER = 90.0, 170.0
QP, CPE_D, CPE_A = 650.0, 0.8, -1.2
PINE, GLASS, PUTTY, IRON, MORTAR, AIR, RACK, BEARER = "painted-pine", "window-glass", "linseed-putty", "wrought-iron", "lime-mortar", "cavity-air", "rack-steel", "bearer-softwood"
RHO = {PINE: RHO_PINE, GLASS: RHO_GLASS, PUTTY: RHO_PUTTY, IRON: RHO_IRON, MORTAR: RHO_MORTAR}
REGION = {PINE: "painted-joinery", PUTTY: "painted-joinery", GLASS: "box-glazing", IRON: "iron-fittings", MORTAR: "iron-fittings", RACK: "rack-frame", BEARER: "bearer-timber", AIR: "box-glazing"}
TONE = {PINE: 0.62, GLASS: 0.9, PUTTY: 0.72, IRON: 0.2, MORTAR: 0.7, RACK: 0.34, BEARER: 0.5}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r(x, n=5):
    """🎯️ A number rounded for the document."""
    return round(x + 0.0, n)


def area(points):
    """📐️ Signed area of a polygon (shoelace)."""
    return 0.5 * sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))


def centroid(points):
    """⚖️ Centroid of a simple polygon."""
    a, n = area(points), len(points)
    cx = sum((points[i][0] + points[(i + 1) % n][0]) * (points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]) for i in range(n)) / (6 * a)
    cy = sum((points[i][1] + points[(i + 1) % n][1]) * (points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]) for i in range(n)) / (6 * a)
    return cx, cy


def perimeter(points):
    """🧵️ Perimeter of a polygon."""
    return sum(math.dist(points[i], points[(i + 1) % len(points)]) for i in range(len(points)))


def rect_pts(x0, y0, x1, y1):
    """⬛️ Counter-clockwise corners of an axis-aligned rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def zd(d):
    """↔️ Depth from the outside face of the box to rest world z (the outside is at +z, the room at -z)."""
    return ZO - d


def zf(y):
    """🧗️ World z of the face of the front rack leg the outside of the box leans on, at height y."""
    return ZO + (y - HB) * TAN


def zr(y):
    """🧱️ World z of the rear face of the front rack leg at height y."""
    return zf(y) + D_POST


ZA = zr(POST_TOP)


def zb(y):
    """🪞️ World z of the outer face of the rear rack leg, the mirror of the front leg about the apex plane."""
    return 2 * ZA - zf(y)


def zbi(y):
    """🔙️ World z of the inner face of the rear rack leg."""
    return 2 * ZA - zr(y)


HINGE = {"outer-a": (OX0 - HINGE_R, DF_O + OF_RD + HINGE_R), "outer-b": (OX1 + HINGE_R, DF_O + OF_RD + HINGE_R), "inner-a": (IX0 - HINGE_R, DF_I + LEAF_T - HINGE_R), "inner-b": (IX1 + HINGE_R, DF_I + LEAF_T - HINGE_R)}
LEAF = {"outer-a": (OX0, XM, OY0, OY1, DF_O), "outer-b": (XM, OX1, OY0, OY1, DF_O), "inner-a": (IX0, XM, IY0, IY1, DF_I), "inner-b": (XM, IX1, IY0, IY1, DF_I)}
ROD_D = {"outer": DF_O + LEAF_T + STRIP_T + ROD_R, "inner": DF_I + LEAF_T + STRIP_T + ROD_R}
GEAR_T, LEVER_T, LEVER_W, LEVER_L, KNOB_R = 0.016, 0.012, 0.016, 0.12, 0.012
HANDLE_D = {k: ROD_D[k] - ROD_R + GEAR_T + LEVER_T / 2 for k in ROD_D}
FRAMES = {"rack": ("std", 0.0, 0.0, 0.0), "bearer-a": ("std", 0.0, RUN_H, 0.0), "bearer-b": ("std", W_ - BEARER_X, RUN_H, 0.0), "window": ("std", 0.0, HB + H / 2, 0.0)}
for _leaf, (_x, _d) in HINGE.items():
    FRAMES[_leaf] = ("up", _x, HB + LEAF[_leaf][2], zd(_d))
for _k in ("outer", "inner"):
    FRAMES[f"handle-{_k}"] = ("up", XM, HB + HANDLE_Y, zd(HANDLE_D[_k]))
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def loc(bone, x, y, z):
    """🧭️ A rest world point in the local frame of a bone (`std`: u ahead, v up; `up`: u up, v back)."""
    kind, ox, oy, oz = FRAMES[bone]
    return (x - ox, y - oy, z - oz) if kind == "std" else (y - oy, -(x - ox), z - oz)


def world(bone, p):
    """🌍️ A bone-local point back in rest world coordinates."""
    kind, ox, oy, oz = FRAMES[bone]
    return (p[0] + ox, p[1] + oy, p[2] + oz) if kind == "std" else (ox - p[1], p[0] + oy, p[2] + oz)


def uv(bone, pts):
    """🔁️ Rest world (x, y) points as bone-local (u, v)."""
    return [[r(c) for c in loc(bone, x, y, 0)[:2]] for x, y in pts]


def bands(outer, holes):
    """🪜 The members of a plate with rectangular openings: per column between the opening edges, the runs of solid cells joined along the height."""
    xs = sorted({p[0] for ring in [outer] + holes for p in ring})
    ys = sorted({p[1] for ring in [outer] + holes for p in ring})
    boxes = [(min(p[0] for p in h), min(p[1] for p in h), max(p[0] for p in h), max(p[1] for p in h)) for h in holes]
    out, columns = [], []
    for i in range(len(xs) - 1):
        runs, start = [], None
        for j in range(len(ys) - 1):
            cx, cy = (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2
            solid = not any(b[0] < cx < b[2] and b[1] < cy < b[3] for b in boxes)
            if solid and start is None:
                start = ys[j]
            if not solid and start is not None:
                runs.append((start, ys[j]))
                start = None
        if start is not None:
            runs.append((start, ys[-1]))
        columns.append((xs[i], xs[i + 1], runs))
    for x0, x1, runs in columns:
        if out and out[-1][4] == runs and abs(out[-1][2] - x0) < 1e-9:
            last = out.pop()
            out.append((last[0], last[1], x1, last[3], runs))
            for k in range(1, len(runs)):
                prev = out.pop(-2)
                out.insert(len(out) - 1, (prev[0], prev[1], x1, prev[3], runs))
            continue
        for y0, y1 in runs:
            out.append((x0, y0, x1, y1, runs))
    return [(a, b, c, d) for a, b, c, d, _ in out]


class Model:
    """🧰️ The body of one scale: its solids and, for each, the plate the three drawings take their outline from."""

    def __init__(self):
        self.solids, self.parts, self.shared = [], [], {}

    def add(self, s, part=None):
        """➕️ Adds a solid and its drawing part."""
        self.solids.append(s)
        if part:
            self.parts.append({"id": s["id"], "bone": s["bone"], "material": s["material"], "tone": s["tone"], "role": s["role"], **part})
        return s

    def solid(self, id_, bone, material, kind, tone=None, role=None, **fields):
        """🧊️ A volume solid of a bone in its rest frame."""
        s = {"id": id_, "kind": kind, "bone": bone, "material": material, "role": role or ("glazing" if material == GLASS else "body"), "tone": TONE[material] if tone is None else tone}
        s.update(fields)
        return s

    def box(self, id_, bone, material, x0, x1, y0, y1, d0, d1, tone=None, draw=True, **extra):
        """📦️ A box between window coordinates x, y (above the sill) and two depths from the outside face."""
        return self.wbox(id_, bone, material, x0, x1, HB + y0, HB + y1, zd(d1), zd(d0), tone, draw, **extra)

    def wbox(self, id_, bone, material, x0, x1, y0, y1, z0, z1, tone=None, draw=True, **extra):
        """🧱️ A box between rest world coordinates."""
        p, q = loc(bone, x0, y0, z0), loc(bone, x1, y1, z1)
        s = self.solid(id_, bone, material, "box", tone, size=[r(abs(q[i] - p[i])) for i in range(3)], transform={"translation": [r((p[i] + q[i]) / 2) for i in range(3)]}, **extra)
        return self.add(s, {"xy": rect_pts(x0, y0, x1, y1), "z": (z0, z1)} if draw else None)

    def vbar(self, id_, bone, material, prof_xd, y0, y1, tone=None, draw=True, **extra):
        """🪵️ A member along the height: its (x, depth) section swept between two heights above the sill."""
        pts = [loc(bone, x, HB, zd(d)) for x, d in prof_xd]
        a, b = loc(bone, 0, HB + y0, 0), loc(bone, 0, HB + y1, 0)
        if FRAMES[bone][0] == "std":
            s = self.solid(id_, bone, material, "extrude", tone, profile=[[r(p[2]), r(p[0])] for p in pts], plane="zx", **{"from": r(a[1]), "to": r(b[1])}, **extra)
        else:
            s = self.solid(id_, bone, material, "extrude", tone, profile=[[r(p[1]), r(p[2])] for p in pts], plane="yz", **{"from": r(a[0]), "to": r(b[0])}, **extra)
        xs, ds = [p[0] for p in prof_xd], [p[1] for p in prof_xd]
        return self.add(s, {"xy": rect_pts(min(xs), HB + y0, max(xs), HB + y1), "z": (zd(max(ds)), zd(min(ds)))} if draw else None)

    def hbar(self, id_, bone, material, prof_yd, x0, x1, tone=None, draw=True, span=None, tenon=0.0, lap=0.0, **extra):
        """🪚️ A member along the width: its (height, depth) section swept between two x; `span` is the width its drawing runs under the uprights, `tenon` the length it enters each upright to close the end of its rebate, `lap` the depth of the upright it shares there (counted once in the mass)."""
        s = self.xprism(id_, bone, material, [(zd(d), HB + y) for y, d in prof_yd], x0 - tenon, x1 + tenon, tone, draw, **extra)
        if tenon:
            ys = [y for y, _ in prof_yd]
            self.shared[id_] = 2 * tenon * lap * (max(ys) - min(ys))
            self.parts[-1]["xy"] = rect_pts(x0, HB + min(ys), x1, HB + max(ys))
        if span and draw:
            self.under(span)
        return s

    def under(self, span):
        """⤵️ Lets the drawing of the last part run through under the uprights it is tenoned into."""
        p = self.parts[-1]
        ys = [q[1] for q in p["xy"]]
        p["xy"], p["under"] = rect_pts(span[0], min(ys), span[1], max(ys)), True

    def xprism(self, id_, bone, material, prof_zy, x0, x1, tone=None, draw=True, holes=None, **extra):
        """🔺️ An outline in the rest world (z, y) plane swept along x."""
        def pts_of(ring):
            pts = [loc(bone, 0, y, z) for z, y in ring]
            return [[r(p[1]), r(p[2])] for p in pts] if FRAMES[bone][0] == "std" else [[r(p[2]), r(p[0])] for p in pts]
        a, b = loc(bone, x0, 0, 0), loc(bone, x1, 0, 0)
        span = sorted((a[0], b[0])) if FRAMES[bone][0] == "std" else sorted((a[1], b[1]))
        fields = {"profile": pts_of(prof_zy), "plane": "yz" if FRAMES[bone][0] == "std" else "zx", "from": r(span[0]), "to": r(span[1])}
        if holes:
            fields["holes"] = [pts_of(h) for h in holes]
        s = self.solid(id_, bone, material, "extrude", tone, **fields, **extra)
        zs, ys = [p[0] for p in prof_zy], [p[1] for p in prof_zy]
        return self.add(s, {"xy": rect_pts(x0, min(ys), x1, max(ys)), "z": (min(zs), max(zs)), "zy": prof_zy, "zy_holes": holes} if draw else None)

    def plate(self, id_, bone, material, outer, holes, d0, d1, tone=None, draw=True, **extra):
        """🟫️ An outline with holes in the window plane (x, height above the sill), extruded between two depths."""
        def pts_of(ring):
            return [[r(c) for c in loc(bone, x, HB + y, 0)[:2]] for x, y in ring]
        z0, z1 = loc(bone, 0, 0, zd(d1))[2], loc(bone, 0, 0, zd(d0))[2]
        fields = {"profile": pts_of(outer), "plane": "xy", "from": r(z0), "to": r(z1)}
        if holes:
            fields["holes"] = [pts_of(h) for h in holes]
        s = self.add(self.solid(id_, bone, material, "extrude", tone, **fields, **extra))
        if draw:
            xs, ys = [q[0] for q in outer], [q[1] for q in outer]
            common = {"bone": bone, "material": material, "tone": s["tone"], "role": s["role"], "z": (zd(d1), zd(d0))}
            if holes:
                self.parts.append({"id": id_, "whole": True, "xy": rect_pts(min(xs), HB + min(ys), max(xs), HB + max(ys)), **common})
                self.parts.append({"id": id_, "ring": True, "xy": [(x, HB + y) for x, y in outer], "holes": [[(x, HB + y) for x, y in h] for h in holes], **common})
            for n, (x0, y0, x1, y1) in enumerate(bands(outer, holes or [])):
                under = x0 > min(xs) + 1e-9 and x1 < max(xs) - 1e-9
                self.parts.append({"id": f"{id_}-{n + 1}" if holes else id_, "piece": bool(holes), "under": under, "xy": rect_pts(min(xs) if under else x0, HB + y0, max(xs) if under else x1, HB + y1), **common})
        return s

    def cyl(self, id_, bone, material, x, d, y0, y1, rad, tone=None, draw=True, **extra):
        """🛢️ An upright cylinder at window x and depth between two heights above the sill."""
        o = loc(bone, x, HB + y0, zd(d))
        axis = [0, 1, 0] if FRAMES[bone][0] == "std" else [1, 0, 0]
        s = self.solid(id_, bone, material, "revolve", tone, profile=[[0, rad], [r(y1 - y0), rad]], axis=axis, origin=[r(c) for c in o], **extra)
        return self.add(s, {"xy": rect_pts(x - rad, HB + y0, x + rad, HB + y1), "z": (zd(d) - rad, zd(d) + rad)} if draw else None)

    def rod(self, id_, bone, material, p0, p1, rad, tone=None, draw=True, **extra):
        """🥢️ A slender round rod between two rest world points."""
        a, b = loc(bone, *p0), loc(bone, *p1)
        s = self.solid(id_, bone, material, "capsule", tone, p0=[r(c) for c in a], p1=[r(c) for c in b], r0=rad, r1=rad, slender=True, **extra)
        return self.add(s, {"xy": rect_pts(min(p0[0], p1[0]) - rad, min(p0[1], p1[1]) - rad, max(p0[0], p1[0]) + rad, max(p0[1], p1[1]) + rad), "z": (min(p0[2], p1[2]) - rad, max(p0[2], p1[2]) + rad)} if draw else None)


def volume_of(s):
    """🧮️ Volume and bone-local centroid of a solid."""
    if s["kind"] == "box":
        return s["size"][0] * s["size"][1] * s["size"][2], s["transform"]["translation"]
    if s["kind"] == "extrude":
        a = abs(area(s["profile"])) - sum(abs(area(h)) for h in s.get("holes", []))
        c, m = centroid(s["profile"]), (s["from"] + s["to"]) / 2
        return a * (s["to"] - s["from"]), {"xy": (c[0], c[1], m), "yz": (m, c[0], c[1]), "zx": (c[1], m, c[0])}[s["plane"]]
    if s["kind"] == "revolve":
        h, rad = s["profile"][1][0], s["profile"][0][1]
        return math.pi * rad * rad * h, [s["origin"][i] + s["axis"][i] * h / 2 for i in range(3)]
    if s["kind"] == "capsule":
        return math.pi * s["r0"] ** 2 * math.dist(s["p0"], s["p1"]), [(s["p0"][i] + s["p1"][i]) / 2 for i in range(3)]
    return 4 / 3 * math.pi * s["radii"][0] * s["radii"][1] * s["radii"][2], s["transform"]["translation"]


def of_jamb(x_edge, sgn):
    """🚪️ Section of an outer frame jamb with its casement rebate (x, depth)."""
    return [(x_edge, 0), (x_edge + sgn * OF_W, 0), (x_edge + sgn * OF_W, OF_D - OF_RD), (x_edge + sgn * (OF_W - OF_RW), OF_D - OF_RD), (x_edge + sgn * (OF_W - OF_RW), OF_D), (x_edge, OF_D)]


def if_jamb(x_edge, sgn):
    """🚪 Section of an inner frame jamb with its casement rebate (x, depth)."""
    return [(x_edge, D_IF), (x_edge + sgn * IF_W, D_IF), (x_edge + sgn * IF_W, D - IF_RD), (x_edge + sgn * (IF_W - IF_RW), D - IF_RD), (x_edge + sgn * (IF_W - IF_RW), D), (x_edge, D)]


def transom(y0, y1, rw, d0, dr, d1):
    """➖️ Section of a transom rebated above and below (height, depth)."""
    return [(y0, d0), (y1, d0), (y1, dr), (y1 - rw, dr), (y1 - rw, d1), (y0 + rw, d1), (y0 + rw, dr), (y0, dr)]


def leaf_member(edge, sgn, df):
    """🪟 Section of a casement member 55 x 38 mm with its 10 x 13 mm glazing rebate on the outside (across, depth)."""
    return [(edge, df), (edge + sgn * (LEAF_W - REB_W), df), (edge + sgn * (LEAF_W - REB_W), df + REB_D), (edge + sgn * LEAF_W, df + REB_D), (edge + sgn * LEAF_W, df + LEAF_T), (edge, df + LEAF_T)]


def putty_fillet(edge, sgn, df):
    """📐 Section of a putty fillet: a right triangle of 10 mm legs on the rebate and on the glass (across, depth)."""
    e = edge + sgn * (LEAF_W - REB_W)
    return [(e, df + REB_D - GLASS_T), (e, df), (e + sgn * REB_W, df + REB_D - GLASS_T)]


def leaf_50(m, pre, bone, box, bar=None, missing=(), bare=()):
    """🖼️ One casement at 1:50: two stiles, two rails, an optional glazing bar, the panes in their rebates and the putty fillets."""
    x0, x1, y0, y1, df = box
    m.vbar(f"{pre}-stile-a", bone, PINE, leaf_member(x0, 1, df), y0, y1)
    m.vbar(f"{pre}-stile-b", bone, PINE, leaf_member(x1, -1, df), y0, y1)
    m.hbar(f"{pre}-rail-bottom", bone, PINE, leaf_member(y0, 1, df), x0 + LEAF_W, x1 - LEAF_W, span=(x0, x1), tenon=REB_W, lap=LEAF_T - REB_D)
    m.hbar(f"{pre}-rail-top", bone, PINE, leaf_member(y1, -1, df), x0 + LEAF_W, x1 - LEAF_W, span=(x0, x1), tenon=REB_W, lap=LEAF_T - REB_D)
    spans = [(y0, y1)]
    if bar is not None:
        hw, hf = BAR_WEB / 2, BAR_FL / 2
        m.hbar(f"{pre}-glazing-bar", bone, PINE, [(bar - hw, df), (bar + hw, df), (bar + hw, df + REB_D), (bar + hf, df + REB_D), (bar + hf, df + LEAF_T), (bar - hf, df + LEAF_T), (bar - hf, df + REB_D), (bar - hw, df + REB_D)], x0 + LEAF_W, x1 - LEAF_W)
        spans = [(y0, bar), (bar, y1)]
    play, shoulder = 0.002, LEAF_W - REB_W
    for k, (a, b) in enumerate(spans):
        lo = a + shoulder if a == y0 else a + BAR_WEB / 2
        hi = b - shoulder if b == y1 else b - BAR_WEB / 2
        name = f"{pre}-pane" if len(spans) == 1 else f"{pre}-pane-{k + 1}"
        if k not in missing:
            m.box(name, bone, GLASS, x0 + shoulder + play, x1 - shoulder - play, lo + play, hi - play, df + REB_D - GLASS_T, df + REB_D, sheet=True)
        if k in bare:
            continue
        m.vbar(f"{name}-putty-a", bone, PUTTY, putty_fillet(x0, 1, df), lo + REB_W, hi - REB_W, draw=False)
        m.vbar(f"{name}-putty-b", bone, PUTTY, putty_fillet(x1, -1, df), lo + REB_W, hi - REB_W, draw=False)
        if a == y0:
            m.hbar(f"{name}-putty-bottom", bone, PUTTY, putty_fillet(y0, 1, df), x0 + LEAF_W, x1 - LEAF_W, draw=False)
        if b == y1:
            m.hbar(f"{name}-putty-top", bone, PUTTY, putty_fillet(y1, -1, df), x0 + LEAF_W, x1 - LEAF_W, draw=False)


def lug_spans(thick_cut=LUG_CUT, length=LUG_L):
    """🔩️ The four wall lugs: side, index, x range; the lower one on side a is sawn off short."""
    out = []
    for k, y in enumerate(LUG_Y):
        out.append(("a", k, -(thick_cut if k == 0 else length), 0.0, y))
        out.append(("b", k, W_, W_ + length, y))
    return out


CRUST = {("a", 1): [(0.004, -0.006), (0.021, -0.009), (0.033, 0.003), (0.049, 0.001), (0.044, 0.036), (0.026, 0.040), (0.004, 0.035)], ("b", 0): [(0.005, -0.004), (0.030, -0.010), (0.056, -0.005), (0.050, 0.017), (0.038, 0.038), (0.005, 0.036)], ("b", 1): [(0.004, -0.008), (0.028, -0.005), (0.041, 0.010), (0.036, 0.034), (0.017, 0.041), (0.004, 0.034)]}
CRUST_T = 0.007


def mortar_crust(side, k, y):
    """🧱 The broken outline of the lime mortar that still grips one lug, measured from its tip (x, height above the sill), counter-clockwise."""
    pts = [((-LUG_L + e) if side == "a" else (W_ + LUG_L - e), y + v) for e, v in CRUST[(side, k)]]
    return pts if area(pts) > 0 else pts[::-1]


def rack_50(m, post=POST):
    """🏗️ The A-frame rack: two runners, two trestles of a front and a rear leg with a cross bar, the ridge rail and two base ties; the two wedge bearers on their own bones."""
    dp = post / COS
    for k, xt in zip("ab", XT):
        m.wbox(f"runner-{k}", "rack", RACK, xt - RUN_W / 2, xt + RUN_W / 2, 0, RUN_H, RUN_Z0, RUN_Z1, tone=0.3)
        m.xprism(f"leg-front-{k}", "rack", RACK, [(zf(RUN_H), RUN_H), (zf(POST_TOP), POST_TOP), (zf(POST_TOP) + dp, POST_TOP), (zf(RUN_H) + dp, RUN_H)], xt - post / 2, xt + post / 2, tone=0.36)
        m.xprism(f"leg-rear-{k}", "rack", RACK, [(zb(RUN_H) - dp, RUN_H), (zb(POST_TOP) - dp, POST_TOP), (zb(POST_TOP), POST_TOP), (zb(RUN_H), RUN_H)], xt - post / 2, xt + post / 2, tone=0.36)
        m.xprism(f"cross-bar-{k}", "rack", RACK, [(zf(BAR_A[0]) + dp, BAR_A[0]), (zb(BAR_A[0]) - dp, BAR_A[0]), (zb(BAR_A[1]) - dp, BAR_A[1]), (zf(BAR_A[1]) + dp, BAR_A[1])], xt - 0.02, xt + 0.02)
    m.wbox("ridge-rail", "rack", RACK, XT[0] + post / 2, XT[1] - post / 2, POST_TOP - post, POST_TOP, ZA - post / 2, ZA + post / 2, tone=0.36)
    for id_, zt in (("base-tie-front", TIE_Z[0]), ("base-tie-rear", TIE_Z[1])):
        m.wbox(id_, "rack", RACK, XT[0] + RUN_W / 2, XT[1] - RUN_W / 2, 0, post, zt - post / 2, zt + post / 2, tone=0.32)
    bearers(m)


def bearers(m, spans=((0.0, BEARER_X), (W_ - BEARER_X, W_))):
    """🌲️ The two softwood wedges under the sill: their top face has the lean of the rack so that the whole sill bears."""
    wedge = [(ZO - D * COS, RUN_H), (zf(RUN_H), RUN_H), (ZO, HB), (ZO - D * COS, HB + D * SIN)]
    for k, (x0, x1) in zip("ab", spans):
        m.xprism(f"bearer-{k}", f"bearer-{k}", BEARER, wedge, x0, x1)


def body_50():
    """🧰 The body at 1:50: every frame member with its rebate, the lining boards, eight casements with panes and putty, hinges, cover strips, espagnolette rods and handles, the drip, the lugs, the rack."""
    m = Model()
    rack_50(m)
    w = "window"
    m.vbar("outer-jamb-a", w, PINE, of_jamb(0, 1), 0, H, tone=0.55)
    m.vbar("outer-jamb-b", w, PINE, of_jamb(W_, -1), 0, H, tone=0.55)
    m.hbar("outer-sill", w, PINE, of_jamb(0, 1), OF_W, W_ - OF_W, tone=0.55, tenon=OF_RW, lap=OF_D - OF_RD)
    m.hbar("outer-head", w, PINE, of_jamb(H, -1), OF_W, W_ - OF_W, tone=0.55, tenon=OF_RW, lap=OF_D - OF_RD)
    m.hbar("outer-transom", w, PINE, transom(OT_Y0, OT_Y1, OF_RW, 0, OF_D - OF_RD, OF_D), OF_W, W_ - OF_W, tone=0.55, tenon=OF_RW, lap=OF_D - OF_RD)
    m.vbar("lining-jamb-a", w, PINE, rect_pts(0, OF_D, LIN_T, D_IF), 0, H, tone=0.5)
    m.vbar("lining-jamb-b", w, PINE, rect_pts(W_ - LIN_T, OF_D, W_, D_IF), 0, H, tone=0.5)
    m.hbar("lining-sill", w, PINE, rect_pts(0, OF_D, LIN_T, D_IF), LIN_T, W_ - LIN_T, tone=0.5)
    m.hbar("lining-head", w, PINE, rect_pts(H - LIN_T, OF_D, H, D_IF), LIN_T, W_ - LIN_T, tone=0.5)
    m.vbar("inner-jamb-a", w, PINE, if_jamb(0, 1), 0, H, tone=0.58)
    m.vbar("inner-jamb-b", w, PINE, if_jamb(W_, -1), 0, H, tone=0.58)
    m.hbar("inner-sill", w, PINE, if_jamb(0, 1), IF_W, W_ - IF_W, tone=0.58, tenon=IF_RW, lap=IF_D - IF_RD)
    m.hbar("inner-head", w, PINE, if_jamb(H, -1), IF_W, W_ - IF_W, tone=0.58, tenon=IF_RW, lap=IF_D - IF_RD)
    m.hbar("inner-transom", w, PINE, transom(IT_Y0, IT_Y1, IF_RW, D_IF, D - IF_RD, D), IF_W, W_ - IF_W, tone=0.58, tenon=IF_RW, lap=IF_D - IF_RD)
    leaf_50(m, "outer-top-a", w, (OX0, XM, OY2, OY3, DF_O))
    leaf_50(m, "outer-top-b", w, (XM, OX1, OY2, OY3, DF_O))
    leaf_50(m, "inner-top-a", w, (IX0, XM, IY2, IY3, DF_I))
    leaf_50(m, "inner-top-b", w, (XM, IX1, IY2, IY3, DF_I))
    for side, k, x0, x1, y in lug_spans():
        m.box(f"lug-{side}-{k + 1}", w, IRON, x0, x1, y, y + LUG_H, LUG_D, LUG_D + LUG_T, tone=0.24)
        if (side, k) != ("a", 0):
            m.plate(f"mortar-crust-{side}-{k + 1}", w, MORTAR, mortar_crust(side, k, y), None, LUG_D - CRUST_T, LUG_D + LUG_T + CRUST_T)
            m.shared[f"mortar-crust-{side}-{k + 1}"] = abs(area(mortar_crust(side, k, y))) * LUG_T * 0.75
    leaf_50(m, "outer-a", "outer-a", LEAF["outer-a"], bar=BAR_Y, missing=(1,), bare=(1,))
    leaf_50(m, "outer-b", "outer-b", LEAF["outer-b"], bar=BAR_Y)
    leaf_50(m, "inner-a", "inner-a", LEAF["inner-a"])
    leaf_50(m, "inner-b", "inner-b", LEAF["inner-b"])
    m.hbar("outer-a-drip", "outer-a", PINE, [(DRIP_Y, DF_O), (DRIP_Y + DRIP_H, DF_O), (DRIP_Y, DF_O - DRIP_P)], OX0 + 0.02, XM - 0.005, tone=0.55)
    m.parts[-1]["prism"] = True
    for leaf, (hx, hd) in HINGE.items():
        y0, y1 = LEAF[leaf][2], LEAF[leaf][3]
        for n, y in enumerate((y0 + 0.15, y1 - 0.15 - HINGE_H)):
            m.cyl(f"{leaf}-hinge-{n + 1}", leaf, IRON, hx, hd, y, y + HINGE_H, HINGE_R)
    for k in ("outer", "inner"):
        fittings(m, k, STRIP_T, True)
    return m


def fittings(m, k, strip_t, fine):
    """🗝️ The fittings of the active casement of one pair: cover strip, espagnolette rod with its gear case, and the lever handle on its own bone."""
    leaf, hb = f"{k}-b", f"handle-{k}"
    x0, x1, y0, y1, df = LEAF[leaf]
    face = df + LEAF_T
    m.box(f"{k}-cover-strip", leaf, PINE, XM - STRIP_W / 2, XM + STRIP_W / 2, y0, y1, face, face + strip_t)
    zrod = zd(ROD_D[k])
    m.rod(f"{k}-espagnolette-rod", leaf, IRON, (XM, HB + y0 - 0.008, zrod), (XM, HB + y1 + 0.008, zrod), ROD_R)
    g0 = ROD_D[k] - ROD_R
    m.box(f"{k}-gear-case", leaf, IRON, XM - 0.015, XM + 0.015, HANDLE_Y - 0.04, HANDLE_Y + 0.04, g0, g0 + GEAR_T)
    lw = LEVER_W if fine else 0.02
    lt = LEVER_T if fine else 0.015
    m.box(f"{k}-handle-lever", hb, IRON, XM - lw / 2, XM + lw / 2, HANDLE_Y - LEVER_L, HANDLE_Y + 0.01, g0 + GEAR_T, g0 + GEAR_T + lt)
    if fine:
        c = loc(hb, XM, HB + HANDLE_Y - LEVER_L, zd(g0 + GEAR_T + LEVER_T / 2))
        m.add(m.solid(f"{k}-handle-knob", hb, IRON, "ellipsoid", radii=[KNOB_R, KNOB_R, KNOB_R], transform={"translation": [r(v) for v in c]}), {"xy": rect_pts(XM - KNOB_R, HB + HANDLE_Y - LEVER_L - KNOB_R, XM + KNOB_R, HB + HANDLE_Y - LEVER_L + KNOB_R), "z": (c[2] + FRAMES[hb][3] - KNOB_R, c[2] + FRAMES[hb][3] + KNOB_R)})


B50 = body_50()
GROUPS = {}
for _s in B50.solids:
    if _s["material"] in RHO:
        _v, _c = volume_of(_s)
        _g = GROUPS.setdefault(_s["bone"], {"kg": 0.0, "m": [0.0, 0.0, 0.0], "by": {}})
        _kg = (_v - B50.shared.get(_s["id"], 0.0)) * RHO[_s["material"]]
        _w = world(_s["bone"], _c)
        _g["kg"] += _kg
        _g["by"][_s["material"]] = _g["by"].get(_s["material"], 0.0) + _kg
        for _i in range(3):
            _g["m"][_i] += _kg * _w[_i]
MASS_OF = {b: r(g["kg"], 3 if b.startswith("handle") else 2) for b, g in GROUPS.items()}
MASS = r(sum(MASS_OF.values()), 3)
COM = [sum(g["m"][i] for g in GROUPS.values()) / sum(g["kg"] for g in GROUPS.values()) for i in range(3)]
BY = {mat: sum(g["by"].get(mat, 0.0) for g in GROUPS.values()) for mat in RHO}
HANG = math.degrees(math.atan2(-COM[2], HB + H - COM[1]))


def com_local(bone):
    """🎯 Centre of mass of a bone's parts in its own (u, v)."""
    g = GROUPS[bone]
    p = loc(bone, *[g["m"][i] / g["kg"] for i in range(3)])
    return r(p[0], 4), r(p[1], 4)


A_OF, A_IF, A_LIN = OF_W * OF_D - OF_RW * OF_RD, IF_W * IF_D - IF_RW * IF_RD, LIN_T * (D_IF - OF_D)
SEC_AREA = 2 * (A_OF + A_IF + A_LIN)
_DC = (A_OF * OF_D / 2 + A_IF * (D - IF_D / 2) + A_LIN * D / 2) / (A_OF + A_IF + A_LIN)
SEC_I = 2 * (A_OF * (OF_D / 2 - _DC) ** 2 + A_IF * (D - IF_D / 2 - _DC) ** 2 + A_LIN * (D / 2 - _DC) ** 2 + LIN_T * (D_IF - OF_D) ** 3 / 12)
A_LEAF = LEAF_W * LEAF_T - REB_W * REB_D
I_LEAF = 2 * LEAF_W * LEAF_T ** 3 / 12
PANE_O = (XM - OX0 - 2 * (LEAF_W - REB_W)) * (OY1 - OY0 - 2 * (LEAF_W - REB_W))
PANE_I = (XM - IX0 - 2 * (LEAF_W - REB_W)) * (IY1 - IY0 - 2 * (LEAF_W - REB_W))
PANE_OT = (XM - OX0 - 2 * (LEAF_W - REB_W)) * (OY3 - OY2 - 2 * (LEAF_W - REB_W))
PANE_IT = (XM - IX0 - 2 * (LEAF_W - REB_W)) * (IY3 - IY2 - 2 * (LEAF_W - REB_W))
GLAZED = 2 * (PANE_O + PANE_I + PANE_OT + PANE_IT)
R_CAVITY = 0.18
U_BOX = 1 / (0.13 + GLASS_T / 1.0 + R_CAVITY + GLASS_T / 1.0 + 0.04)
U_SINGLE = 1 / (0.13 + GLASS_T / 1.0 + 0.04)
SIGHT = lambda x0, x1, y0, y1: (x1 - x0 - 2 * LEAF_W) * (y1 - y0 - 2 * LEAF_W)
A_GLAZING = 2 * SIGHT(OX0, XM, OY0, OY1) - 2 * BAR_FL * (XM - OX0 - 2 * LEAF_W) - (XM - OX0 - 2 * LEAF_W) * (OY1 - LEAF_W - BAR_Y - BAR_FL / 2) + 2 * SIGHT(OX0, XM, OY2, OY3) + 2 * SIGHT(IX0, XM, IY0, IY1) + 2 * SIGHT(IX0, XM, IY2, IY3)
AREA = {"box-glazing": r(2 * A_GLAZING, 2), "painted-joinery": 7.1, "iron-fittings": 0.16, "rack-frame": 2.5, "bearer-timber": 0.157}

if os.environ.get("PROBE"):
    AREA = {k: 99.0 for k in AREA}

MATERIALS = [
    {"id": GLASS, "title": T("Drawn sheet glass 3 mm, single glazing, wavy and dusty", "Gezogenes Fensterglas 3 mm, Einfachverglasung, wellig und verstaubt"), "emissivity": 0.84, "solarAbsorptivity": 0.1, "densityKgM3": RHO_GLASS, "conductivityWmK": 1.0, "specificHeatJKgK": 750, "elasticModulusPa": 70e9, "strengthPa": 45e6, "source": "literature", "reference": "en-572-1"},
    {"id": PINE, "title": T("Pine heartwood under several coats of white linseed oil paint, crazed and peeling in flakes", "Kiefernkernholz unter mehreren Schichten weißer Leinölfarbe, gerissen und in Schuppen abblätternd"), "emissivity": 0.9, "solarAbsorptivity": 0.45, "densityKgM3": RHO_PINE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "authored-estimate", "reference": "en-338"},
    {"id": PUTTY, "title": T("Linseed oil putty, hardened and painted over", "Leinölkitt, ausgehärtet und überstrichen"), "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": RHO_PUTTY, "conductivityWmK": 0.7, "specificHeatJKgK": 1000, "source": "authored-estimate"},
    {"id": IRON, "title": T("Forged and drawn iron of hinges, espagnolette bolts and wall lugs, painted over and rusty at the edges", "Geschmiedetes und gezogenes Eisen der Bänder, Baskülverschlüsse und Bankeisen, überstrichen und an den Kanten rostig"), "emissivity": 0.85, "solarAbsorptivity": 0.7, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 200e9, "strengthPa": 200e6, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": MORTAR, "title": T("Lime mortar of the old wall joint, broken off and still gripping the wall lugs", "Kalkmörtel der alten Wandfuge, abgebrochen und noch an den Bankeisen haftend"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_MORTAR, "conductivityWmK": 0.8, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10456"},
    {"id": AIR, "title": T("Still air between the outer and the inner casements", "Ruhende Luft zwischen Außen- und Innenflügeln"), "emissivity": 0.9, "solarAbsorptivity": 0.0, "densityKgM3": 1.2, "conductivityWmK": 0.025, "specificHeatJKgK": 1006, "source": "literature", "reference": "en-iso-10456"},
    {"id": RACK, "title": T("Painted hollow sections S235 of the A-frame rack", "Lackierte Hohlprofile S235 des A-Bocks"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-10025-2"},
    {"id": BEARER, "title": T("Weathered softwood wedge", "Verwitterter Nadelholzkeil"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "source": "literature", "reference": "en-iso-10456"},
]

REFERENCES = [
    {"id": "en-572-1", "citation": "EN 572-1:2012+A1:2016 Glass in building, basic soda-lime silicate glass products, part 1: definitions and general physical and mechanical properties (density 2500 kg/m3, Young's modulus 70 GPa, characteristic bending strength 45 N/mm2)."},
    {"id": "en-673", "citation": "EN 673:2011 Glass in building, determination of thermal transmittance (U value), calculation method: corrected emissivity of uncoated soda-lime glass 0.837; R_si 0.13 and R_se 0.04 m2K/W."},
    {"id": "en-iso-6946", "citation": "EN ISO 6946:2017 Building components and building elements, thermal resistance and thermal transmittance, calculation methods, Table 8: unventilated air layer with horizontal heat flow, 25 mm and thicker, R = 0.18 m2K/W."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3 (soda-lime glass 1.0 W/mK, 750 J/kgK; timber 500 kg/m3 0.13 W/mK, 1600 J/kgK; steel 50 W/mK, 450 J/kgK; air 1.23 kg/m3, 0.025 W/mK, 1008 J/kgK)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C24: characteristic bending strength 24 N/mm2, mean modulus of elasticity 11 kN/mm2, mean density 420 kg/m3; resinous pine heartwood of old joinery is taken denser, 520 kg/m3)."},
    {"id": "en-10025-2", "citation": "EN 10025-2:2019 Hot rolled products of structural steels, non-alloy structural steels (S235: yield strength 235 MPa, E = 210 GPa)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, Part 1-4 wind actions, Table 7.1 external pressure coefficients of vertical walls (cpe,10 zone D +0.8, zone A -1.2)."},
    {"id": "din-en-1991-1-4-na", "citation": "DIN EN 1991-1-4/NA:2010-12 German National Annex, Table NA.B.3: wind zone 2, inland, building height up to 10 m, peak velocity pressure qp = 0.65 kN/m2."},
    {"id": "ashrae-fundamentals", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 33 physical properties of materials: emissivity and solar absorptance of building surfaces (aged white paint about 0.9 and 0.3 to 0.5; typical rounded values, not table look-ups)."},
    {"id": "kastenfenster-typology", "citation": "Berlin box window (Kastendoppelfenster) of the Gründerzeit as described in the joinery and building conservation literature: two single-glazed casement layers in one lined box, both opening inwards, fixed transom, espagnolette (Baskül) bolts, historic U value about 2.5 to 3.0 W/(m2 K). Typology only; no dimension is taken from a document."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

LEAF_TITLE = {
    "outer-a": T("Outer casement on the hinge side a (two panes over a glazing bar, the upper one missing; drip moulding on its bottom rail)", "Äußerer Flügel auf der Bandseite a (zwei Scheiben über einer Sprosse, die obere fehlt; Wetterschenkel am unteren Schenkel)"),
    "outer-b": T("Outer casement on the hinge side b, the active leaf with cover strip and espagnolette (its drip moulding is lost)", "Äußerer Flügel auf der Bandseite b, der Gehflügel mit Schlagleiste und Baskül (sein Wetterschenkel fehlt)"),
    "inner-a": T("Inner casement on the hinge side a (one pane)", "Innerer Flügel auf der Bandseite a (eine Scheibe)"),
    "inner-b": T("Inner casement on the hinge side b, the active leaf with cover strip and espagnolette (cracked pane)", "Innerer Flügel auf der Bandseite b, der Gehflügel mit Schlagleiste und Baskül (gesprungene Scheibe)"),
}


def leaf_bone(leaf):
    """🦴️ The bone of one casement: upright along its hinge axis, turning about it."""
    hx, hd = HINGE[leaf]
    y0, y1 = LEAF[leaf][2], LEAF[leaf][3]
    a_side = leaf.endswith("-a")
    limit = 100 if leaf.startswith("outer") else 180
    cx, cy = com_local(leaf)
    return {"id": leaf, "parent": "window", "title": LEAF_TITLE[leaf], "x": r(hx), "y": r(y0 - H / 2), "z": r(zd(hd)), "angleDeg": 90, "lengthM": r(y1 - y0), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -limit if a_side else 0, "twistMaxDeg": 0 if a_side else limit},
            "mass": {"kg": MASS_OF[leaf], "comX": cx, "comY": cy, "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"},
            "section": {"areaM2": r(2 * A_LEAF, 6), "secondMomentM4": r(I_LEAF, 9), "extremeFibreM": LEAF_T / 2, "material": PINE, "title": T("Both stiles 55 x 38 mm with their glazing rebate", "Beide aufrechten Schenkel 55 x 38 mm mit Kittfalz")}}


def handle_bone(k):
    """🔧️ The bone of one espagnolette lever: on its spindle at handle height, hanging down when locked."""
    leaf = f"{k}-b"
    p = loc(leaf, XM, HB + HANDLE_Y, zd(HANDLE_D[k]))
    return {"id": f"handle-{k}", "parent": leaf, "title": T(f"Lever of the espagnolette of the {k} pair: hangs down when the rod is shot, turned level to release", f"Hebel des Basküls des {'äußeren' if k == 'outer' else 'inneren'} Flügelpaars: hängt bei ausgefahrener Stange nach unten, zum Öffnen waagerecht gedreht"), "x": r(p[0]), "y": r(p[1]), "z": r(p[2]), "angleDeg": 0, "lengthM": 0.09, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}, "mass": {"kg": MASS_OF[f"handle-{k}"], "comX": -0.06, "comY": 0, "distribution": "point", "source": "authored-estimate"}}


_WC = com_local("window")
BONES = [
    {"id": "rack", "parent": None, "title": T("A-frame rack of the component exchange, hollow sections S235 (yard equipment, stays on the ground; about 40 kg, not counted in the component mass)", "A-Bock der Bauteilbörse, Hohlprofile S235 (Hofausrüstung, bleibt am Boden; etwa 40 kg, nicht in der Bauteilmasse gezählt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": W_, "joint": {"type": "fixed"}},
    {"id": "bearer-a", "parent": "rack", "title": T("Softwood wedge on the runner a (stays on the rack)", "Nadelholzkeil auf der Kufe a (bleibt auf dem Bock)"), "x": 0, "y": RUN_H, "angleDeg": 0, "lengthM": BEARER_X, "joint": {"type": "fixed"}},
    {"id": "bearer-b", "parent": "rack", "title": T("Softwood wedge on the runner b (stays on the rack)", "Nadelholzkeil auf der Kufe b (bleibt auf dem Bock)"), "x": r(W_ - BEARER_X), "y": RUN_H, "angleDeg": 0, "lengthM": BEARER_X, "joint": {"type": "fixed"}},
    {"id": "travel", "parent": "rack", "title": T("Travel carrier (massless, moves the window from the rack to the wall opening)", "Fahrträger (masselos, bewegt das Fenster vom Bock zur Maueröffnung)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": TRAVEL}},
    {"id": "hoist", "parent": "travel", "title": T("Sling carrier of the hoist (massless, lifts and lowers the window)", "Anschlagträger des Hebezeugs (masselos, hebt und senkt das Fenster)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -HB, "maxM": 1.5}},
    {"id": "pivot", "parent": "hoist", "title": T("Tilt axis along the outer bottom edge of the box (lean against the rack legs, out of plumb when hanging)", "Kippachse entlang der äußeren Unterkante des Kastens (Anlehnen an die Bockbeine, Schiefhang beim Heben)"), "x": 0, "y": HB, "z": ZO, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -LEAN, "twistMaxDeg": 6.0}},
    {"id": "window", "parent": "pivot", "title": T("Box: outer frame 90 x 45 mm, lining boards 20 mm, inner frame 45 x 45 mm, two transoms and the four transom lights held shut by their turn buttons (bone at mid-height in the centre plane)", "Kasten: Außenrahmen 90 x 45 mm, Futterbretter 20 mm, Innenrahmen 45 x 45 mm, zwei Kämpfer und die vier von Vorreibern zugehaltenen Oberlichter (Knochen in halber Höhe in der Mittelebene)"), "x": 0, "y": H / 2, "z": -ZO, "angleDeg": 0, "lengthM": W_, "joint": {"type": "fixed"},
     "mass": {"kg": MASS_OF["window"], "comX": _WC[0], "comY": _WC[1], "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"},
     "section": {"areaM2": r(SEC_AREA, 6), "secondMomentM4": r(SEC_I, 8), "extremeFibreM": r(max(_DC, D - _DC), 4), "material": PINE, "title": T("Cut across the box: both jambs of the outer and of the inner frame and both lining boards acting together about the axis along the wall", "Schnitt durch den Kasten: beide Stiele des Außen- und des Innenrahmens und beide Futterbretter gemeinsam um die Achse längs der Wand")}},
    leaf_bone("outer-a"), leaf_bone("outer-b"), handle_bone("outer"), leaf_bone("inner-a"), leaf_bone("inner-b"), handle_bone("inner"),
]


def wa(x, y, z):
    """📍️ A point of the box (x, height above the sill, rest world z) in the frame of the window bone."""
    return {"x": r(x), "y": r(y - H / 2), "z": r(z)}


ANCHORS = [
    {"id": "bearer-contact-a", "bone": "window", **wa(BEARER_X / 2, 0, 0), "kind": "contact", "title": T("Sill of the box on the wedge a", "Sohle des Kastens auf dem Keil a"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_X, "footprintWidthM": D, "frictionCoefficient": 0.5},
    {"id": "bearer-contact-b", "bone": "window", **wa(W_ - BEARER_X / 2, 0, 0), "kind": "contact", "title": T("Sill of the box on the wedge b", "Sohle des Kastens auf dem Keil b"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_X, "footprintWidthM": D, "frictionCoefficient": 0.5},
    {"id": "rack-lean-a", "bone": "window", **wa(XT[0], 1.60, ZO), "kind": "contact", "title": T("Outside of the outer frame jamb a leaning on the rack leg", "Außenseite des äußeren Rahmenstiels a am Bockbein angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": POST, "footprintWidthM": POST, "frictionCoefficient": 0.4},
    {"id": "rack-lean-b", "bone": "window", **wa(XT[1], 1.60, ZO), "kind": "contact", "title": T("Outside of the outer frame jamb b leaning on the rack leg", "Außenseite des äußeren Rahmenstiels b am Bockbein angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": POST, "footprintWidthM": POST, "frictionCoefficient": 0.4},
    {"id": "sling-a", "bone": "window", **wa(0.30, H, 0), "kind": "support", "title": T("Webbing sling a round the head of the box, on the two-leg hoist", "Hebeband a um das Kopfstück des Kastens, am Zweistranggehänge"), "support": "pin"},
    {"id": "sling-b", "bone": "window", **wa(0.80, H, 0), "kind": "support", "title": T("Webbing sling b round the head of the box, on the two-leg hoist", "Hebeband b um das Kopfstück des Kastens, am Zweistranggehänge"), "support": "pin"},
    {"id": "sill-bed-a", "bone": "window", **wa(W_ / 4, 0, 0), "kind": "contact", "title": T("Parapet under the half a of the box sill", "Brüstung unter der Hälfte a der Kastensohle"), "support": "contact", "normalDeg": 90, "footprintLengthM": W_ / 2, "footprintWidthM": D, "frictionCoefficient": 0.6},
    {"id": "sill-bed-b", "bone": "window", **wa(3 * W_ / 4, 0, 0), "kind": "contact", "title": T("Parapet under the half b of the box sill", "Brüstung unter der Hälfte b der Kastensohle"), "support": "contact", "normalDeg": 90, "footprintLengthM": W_ / 2, "footprintWidthM": D, "frictionCoefficient": 0.6},
    {"id": "lug-tie-a", "bone": "window", **wa(-LUG_L / 2, LUG_Y[1] + LUG_H / 2, zd(LUG_D + LUG_T / 2)), "kind": "support", "title": T("Upper wall lug a in its mortar joint (holds the box across the wall)", "Oberes Bankeisen a in seiner Mörtelfuge (hält den Kasten quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "lug-tie-b", "bone": "window", **wa(W_ + LUG_L / 2, LUG_Y[1] + LUG_H / 2, zd(LUG_D + LUG_T / 2)), "kind": "support", "title": T("Upper wall lug b in its mortar joint (holds the box across the wall)", "Oberes Bankeisen b in seiner Mörtelfuge (hält den Kasten quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "wind-resultant-a", "bone": "window", **wa(W_ / 4, H / 2, ZO), "kind": "load", "title": T("Wind resultant on the half a of the outer glazing", "Windresultierende auf der Hälfte a der Außenverglasung")},
    {"id": "wind-resultant-b", "bone": "window", **wa(3 * W_ / 4, H / 2, ZO), "kind": "load", "title": T("Wind resultant on the half b of the outer glazing", "Windresultierende auf der Hälfte b der Außenverglasung")},
]


def binding(**over):
    """🌡️ The thermal binding of a pose: every region with its yard default, overrides by region id."""
    base = {
        "box-glazing": {"exposedFraction": 1, "sunlitFraction": 0.3},
        "painted-joinery": {"exposedFraction": 1, "sunlitFraction": 0.25},
        "iron-fittings": {"exposedFraction": 1, "sunlitFraction": 0.2},
        "rack-frame": {"exposedFraction": 1, "sunlitFraction": 0.3},
        "bearer-timber": {"exposedFraction": 0.6, "sunlitFraction": 0.1},
    }
    for key, value in over.items():
        base[key.replace("_", "-")] = value
    return {"regions": base, "emitters": {}}


SET = dict(
    box_glazing={"exposedFraction": 0.5, "sunlitFraction": 0.45, "contact": {"fraction": 0.5, "tempC": 20}},
    painted_joinery={"exposedFraction": 0.3, "sunlitFraction": 0.3, "contact": {"fraction": 0.45, "tempC": 20}},
    iron_fittings={"exposedFraction": 0.2, "sunlitFraction": 0.1, "contact": {"fraction": 0.6, "tempC": 20}},
)
AIRING = dict(SET, box_glazing={"exposedFraction": 1, "sunlitFraction": 0.2, "contact": {"fraction": 0.0, "tempC": 20}})
WIND_P = -QP * CPE_D * W_ * H / 2
WIND_S = -QP * CPE_A * W_ * H / 2
STORED_BONES = {"pivot": {"twistDeg": -LEAN}}
LIFTED_BONES = {"hoist": {"dy": LIFT}, "pivot": {"twistDeg": r(HANG, 3)}}
SET_BONES = {"travel": {"dx": TRAVEL}, "hoist": {"dy": r(PARAPET - HB)}}
INNER_OPEN = {**SET_BONES, "inner-a": {"twistDeg": -OPEN_INNER}, "inner-b": {"twistDeg": OPEN_INNER}, "handle-inner": {"angleDeg": 90}}
ALL_OPEN = {**INNER_OPEN, "outer-a": {"twistDeg": -OPEN_OUTER}, "outer-b": {"twistDeg": OPEN_OUTER}, "handle-outer": {"angleDeg": 90}}
SET_CONTACTS = ["sill-bed-a", "sill-bed-b", "lug-tie-a", "lug-tie-b"]


def wind(id_, title, anchor, f):
    """🌬️ One wind resultant across the wall."""
    return {"id": id_, "kind": "wind", "title": title, "anchor": anchor, "fxN": 0, "fyN": 0, "fzN": r(f, 1), "source": "literature", "reference": "en-1991-1-4"}


POSES = [
    {"id": "stored", "title": T("Stored in the A-frame rack", "Im A-Bock gelagert"), "description": T(f"The dismantled box window stands with its sill on two softwood wedges on the runners of the A-frame rack and leans {LEAN:.0f} degrees with the outside of its outer frame against the two front legs, the room side with the espagnolette lever towards the aisle, all eight casements shut, as the component exchange keeps it.", f"Das ausgebaute Kastenfenster steht mit seiner Sohle auf zwei Nadelholzkeilen auf den Kufen des A-Bocks und lehnt sich um {LEAN:.0f} Grad mit der Außenseite seines Außenrahmens an die beiden vorderen Beine, die Raumseite mit dem Baskülhebel zum Gang, alle acht Flügel geschlossen, so wie die Bauteilbörse es lagert."), "bones": STORED_BONES, "ground": "authored", "contacts": ["bearer-contact-a", "bearer-contact-b", "rack-lean-a", "rack-lean-b"], "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Lifted on two webbing slings", "An zwei Hebebändern angehoben"), "description": T(f"Two webbing slings round the head of the box hang the {MASS:.0f} kg window {LIFT:.1f} m above the wedges; it hangs {abs(HANG):.1f} degrees out of plumb until its centre of mass is below the slings. Rack and wedges stay on the ground.", f"Zwei Hebebänder um das Kopfstück des Kastens hängen das {MASS:.0f} kg schwere Fenster {LIFT:.1f} m über die Keile; es hängt {abs(HANG):.1f} Grad schief, bis sein Schwerpunkt unter den Bändern liegt. Bock und Keile bleiben am Boden."), "bones": LIFTED_BONES, "ground": "authored", "contacts": ["sling-a", "sling-b"], "thermal": binding(), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled on a parapet, shut", "Auf einer Brüstung wieder eingebaut, geschlossen"), "description": T(f"The box is set {TRAVEL:.1f} m along the yard plumb on a parapet {PARAPET:.2f} m high in its new wall opening; the wall lugs are bedded in the joints of the reveal, both casement pairs are shut and bolted. The room behind it is at 20 degC.", f"Der Kasten ist {TRAVEL:.1f} m weiter lotrecht auf eine {PARAPET:.2f} m hohe Brüstung in seine neue Maueröffnung gesetzt; die Bankeisen sind in die Fugen der Leibung eingemörtelt, beide Flügelpaare sind geschlossen und verriegelt. Der Raum dahinter hat 20 °C."), "bones": SET_BONES, "ground": "authored", "contacts": SET_CONTACTS, "thermal": binding(**SET), "loads": []},
    {"id": "reinstalled-inner-open", "title": T("Reinstalled with the inner casements open", "Wieder eingebaut mit offenen Innenflügeln"), "description": T(f"The inner lever is turned level and the inner casement pair is swung {OPEN_INNER:.0f} degrees into the room, as for cleaning the cavity or for the summer; the outer pair stays bolted.", f"Der innere Hebel ist waagerecht gedreht und das innere Flügelpaar um {OPEN_INNER:.0f} Grad in den Raum geschwenkt, wie zum Putzen des Zwischenraums oder für den Sommer; das äußere Paar bleibt verriegelt."), "bones": INNER_OPEN, "ground": "authored", "contacts": SET_CONTACTS, "thermal": binding(**SET), "loads": []},
    {"id": "reinstalled-open", "title": T("Reinstalled with both casement pairs open", "Wieder eingebaut mit beiden offenen Flügelpaaren"), "description": T(f"For airing both pairs are open: the inner casements stand {OPEN_INNER:.0f} degrees into the room and the smaller outer casements have swung {OPEN_OUTER:.0f} degrees inwards through the box, passing the inner frame with a few millimetres of air.", f"Zum Lüften sind beide Paare offen: die Innenflügel stehen {OPEN_INNER:.0f} Grad in den Raum und die kleineren Außenflügel sind um {OPEN_OUTER:.0f} Grad durch den Kasten nach innen geschwenkt, mit wenigen Millimetern Luft am Innenrahmen vorbei."), "bones": ALL_OPEN, "ground": "authored", "contacts": SET_CONTACTS, "thermal": binding(**AIRING), "loads": []},
    {"id": "reinstalled-wind-pressure", "title": T("Reinstalled under wind pressure", "Wieder eingebaut unter Winddruck"), "description": T(f"Wind pressure {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0.8) on the 1.10 x 1.80 m window; the outer casements pass it through their rebates to the outer frame, the box to the parapet and the wall lugs.", f"Winddruck {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0,8) auf das Fenster 1,10 x 1,80 m; die Außenflügel geben ihn über ihre Fälze an den Außenrahmen ab, der Kasten an Brüstung und Bankeisen."), "bones": SET_BONES, "ground": "authored", "contacts": SET_CONTACTS, "thermal": binding(**SET), "loads": [
        wind("wind-pressure-a", T(f"Wind pressure on the half a, {-WIND_P / 1000:.2f} kN", f"Winddruck auf die Hälfte a, {-WIND_P / 1000:.2f} kN"), "wind-resultant-a", WIND_P),
        wind("wind-pressure-b", T(f"Wind pressure on the half b, {-WIND_P / 1000:.2f} kN", f"Winddruck auf die Hälfte b, {-WIND_P / 1000:.2f} kN"), "wind-resultant-b", WIND_P)]},
    {"id": "reinstalled-wind-suction", "title": T("Reinstalled under wind suction at the building edge", "Wieder eingebaut unter Windsog an der Gebäudeecke"), "description": T(f"Wind suction {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1.2, edge zone A) pulls the outer casements outwards against their espagnolette bolt and hinges; the wall lugs and the friction on the parapet hold the box.", f"Windsog {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1,2, Randbereich A) zieht die Außenflügel nach außen gegen Baskül und Bänder; Bankeisen und Reibung auf der Brüstung halten den Kasten."), "bones": SET_BONES, "ground": "authored", "contacts": SET_CONTACTS, "thermal": binding(**SET), "loads": [
        wind("wind-suction-a", T(f"Wind suction on the half a, {WIND_S / 1000:.2f} kN", f"Windsog auf die Hälfte a, {WIND_S / 1000:.2f} kN"), "wind-resultant-a", WIND_S),
        wind("wind-suction-b", T(f"Wind suction on the half b, {WIND_S / 1000:.2f} kN", f"Windsog auf die Hälfte b, {WIND_S / 1000:.2f} kN"), "wind-resultant-b", WIND_S)]},
]

CLIPS = [
    {"id": "lift", "title": T("Lift out of the rack", "Aus dem Bock heben"), "description": T(f"The hoist takes the load at the two slings, pulls the box upright off the rack legs while its sill still rests on the wedges, lets it settle {abs(HANG):.1f} degrees out of plumb as it leaves them and lifts it {LIFT:.1f} m; rack and wedges stay where they are.", f"Das Hebezeug nimmt die Last an den beiden Bändern auf, zieht den Kasten von den Bockbeinen aufrecht, während seine Sohle noch auf den Keilen ruht, lässt ihn beim Abheben {abs(HANG):.1f} Grad schief einpendeln und hebt ihn {LIFT:.1f} m an; Bock und Keile bleiben stehen."), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "stored", "ease": "smooth"},
        {"t": 2.5, "pose": "stored", "ease": "smooth", "bones": {"pivot": {"twistDeg": 0}}},
        {"t": 3.5, "pose": "lifted", "ease": "smooth", "bones": {"hoist": {"dy": 0.05}}},
        {"t": 8, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": "bearer-contact-a", "fromS": 0, "toS": 3.5}, {"anchor": "bearer-contact-b", "fromS": 0, "toS": 3.5}, {"anchor": "rack-lean-a", "fromS": 0, "toS": 1}, {"anchor": "rack-lean-b", "fromS": 0, "toS": 1}, {"anchor": "sling-a", "fromS": 1, "toS": 8}, {"anchor": "sling-b", "fromS": 1, "toS": 8}],
     "phases": [{"id": "upright", "fromS": 0, "toS": 2.5, "title": T("Pull upright", "Aufrichten")}, {"id": "lift-off", "fromS": 2.5, "toS": 3.5, "title": T("Lift off the wedges", "Von den Keilen abheben")}, {"id": "hoist", "fromS": 3.5, "toS": 8, "title": T("Hoist", "Heben")}],
     "events": [{"t": 1, "kind": "contact-off", "title": T("Outer frame leaves the rack legs", "Außenrahmen verlässt die Bockbeine"), "target": "rack-lean-a"}, {"t": 3.5, "kind": "contact-off", "title": T("Sill leaves the wedges", "Sohle verlässt die Keile"), "target": "bearer-contact-a"}], "tracks": []},
    {"id": "airing", "title": T("Open both casement pairs and shut them again", "Beide Flügelpaare öffnen und wieder schließen"), "description": T(f"In the reinstalled window the inner lever is turned and the inner pair swings {OPEN_INNER:.0f} degrees into the room; then the outer lever is turned and the outer pair follows through the box to {OPEN_OUTER:.0f} degrees. After airing the outer pair is shut and bolted first, then the inner one.", f"Im wieder eingebauten Fenster wird der innere Hebel gedreht und das innere Paar schwenkt {OPEN_INNER:.0f} Grad in den Raum; dann wird der äußere Hebel gedreht und das äußere Paar folgt durch den Kasten bis {OPEN_OUTER:.0f} Grad. Nach dem Lüften wird zuerst das äußere Paar geschlossen und verriegelt, dann das innere."), "durationS": 16, "fps": 25, "loop": True, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "reinstalled", "ease": "smooth"},
        {"t": 1, "pose": "reinstalled", "ease": "smooth", "bones": {"handle-inner": {"angleDeg": 90}}},
        {"t": 4, "pose": "reinstalled-inner-open", "ease": "smooth"},
        {"t": 5, "pose": "reinstalled-inner-open", "ease": "smooth", "bones": {"handle-outer": {"angleDeg": 90}}},
        {"t": 8, "pose": "reinstalled-open", "ease": "smooth"},
        {"t": 10, "pose": "reinstalled-open", "ease": "smooth"},
        {"t": 12, "pose": "reinstalled-inner-open", "ease": "smooth", "bones": {"handle-outer": {"angleDeg": 90}}},
        {"t": 12.5, "pose": "reinstalled-inner-open", "ease": "smooth"},
        {"t": 15, "pose": "reinstalled", "ease": "smooth", "bones": {"handle-inner": {"angleDeg": 90}}},
        {"t": 16, "pose": "reinstalled", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 16} for a in SET_CONTACTS],
     "phases": [{"id": "inner-open", "fromS": 0, "toS": 4, "title": T("Open the inner pair", "Inneres Paar öffnen")}, {"id": "outer-open", "fromS": 4, "toS": 8, "title": T("Open the outer pair", "Äußeres Paar öffnen")}, {"id": "air", "fromS": 8, "toS": 10, "title": T("Air the room", "Lüften")}, {"id": "outer-shut", "fromS": 10, "toS": 12.5, "title": T("Shut the outer pair", "Äußeres Paar schließen")}, {"id": "inner-shut", "fromS": 12.5, "toS": 16, "title": T("Shut the inner pair", "Inneres Paar schließen")}],
     "events": [{"t": 1, "kind": "motion", "title": T("Inner espagnolette released", "Inneres Baskül gelöst")}, {"t": 5, "kind": "motion", "title": T("Outer espagnolette released", "Äußeres Baskül gelöst")}, {"t": 8, "kind": "motion", "title": T("Both pairs open", "Beide Paare offen")}, {"t": 16, "kind": "motion", "title": T("Both pairs bolted", "Beide Paare verriegelt")}], "tracks": []},
    {"id": "wind-gust", "title": T("Wind suction gust on the reinstalled window", "Windsogböe am wieder eingebauten Fenster"), "description": T("The suction at the building edge rises to its design value and falls again; the espagnolette bolt and the wall lugs take the outward pull.", "Der Sog an der Gebäudeecke steigt auf seinen Bemessungswert und fällt wieder; Baskül und Bankeisen nehmen den Zug nach außen auf."), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled-wind-suction", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-wind-suction", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in SET_CONTACTS],
     "phases": [{"id": "gust", "fromS": 0, "toS": 6, "title": T("Gust", "Böe")}], "events": [{"t": 3, "kind": "load-on", "title": T("Peak suction", "Sogspitze")}],
     "tracks": [{"target": "load:wind-suction-a", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}, {"target": "load:wind-suction-b", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}]},
]


def layer(id_, title, kind, material, t, resistance, capacity, source, reference):
    """🧅️ One layer of the glazing region, innermost first."""
    return {"id": id_, "title": title, "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r(resistance, 4), "heatCapacityJM2K": r(capacity, 1), "source": source, "reference": reference}


def region(id_, title, kind, material, length, capacity, geometry="vertical-plate", layers=None, source="authored-estimate", reference=None, sky=0.5):
    """🧾️ One passive thermal region."""
    out = {"id": id_, "title": title, "kind": kind, "model": "passive", "material": material, "areaM2": AREA[id_], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers or [], "heatCapacityJM2K": r(capacity, 0), "source": source}
    if reference:
        out["reference"] = reference
    return out


CAVITY_T = DF_I + REB_D - GLASS_T - (DF_O + REB_D)
REGIONS = [
    region("box-glazing", T("Double layer of single glazing: nine outer and inner panes of 3 mm sheet glass with the air of the box between them", "Doppelte Einfachverglasung: neun äußere und innere Scheiben aus 3 mm Fensterglas mit der Luft des Kastens dazwischen"), "glazing", GLASS, 0.4, 2 * GLASS_T * RHO_GLASS * 750, layers=[
        layer("cavity", T(f"Unventilated air of the box, {CAVITY_T * 1000:.0f} mm between the panes (the core)", f"Ruhende Luft des Kastens, {CAVITY_T * 1000:.0f} mm zwischen den Scheiben (der Kern)"), "air-gap", AIR, r(CAVITY_T, 3), R_CAVITY, CAVITY_T * 1.2 * 1006, "literature", "en-iso-6946"),
        layer("panes", T("Sheet glass 3 mm on both sides of the air: the outer and the inner panes (the shell)", "Fensterglas 3 mm auf beiden Seiten der Luft: die äußeren und die inneren Scheiben (die Schale)"), "glass", GLASS, GLASS_T, GLASS_T / 1.0, GLASS_T * RHO_GLASS * 750, "literature", "en-iso-10456")], reference="en-673"),
    region("painted-joinery", T("Frames, lining boards, casement members, cover strips and putty under white linseed oil paint that is crazed and peeling", "Rahmen, Futterbretter, Flügelhölzer, Schlagleisten und Kitt unter weißer, gerissener und abblätternder Leinölfarbe"), "surface", PINE, LEAF_W, 0.015 * RHO_PINE * 1600, reference="en-iso-10456"),
    region("iron-fittings", T("Hinges, espagnolette rods with gear cases and levers, wall lugs with their mortar crust", "Bänder, Baskülstangen mit Getriebekästen und Hebeln, Bankeisen mit ihrer Mörtelkruste"), "surface", IRON, 0.03, 0.004 * RHO_IRON * 450, reference="en-iso-10456"),
    region("rack-frame", T("Painted hollow sections of the A-frame rack", "Lackierte Hohlprofile des A-Bocks"), "surface", RACK, POST, 0.003 * RHO_IRON * 450, reference="en-iso-10456"),
    region("bearer-timber", T("Softwood wedges under the sill", "Nadelholzkeile unter der Sohle"), "surface", BEARER, BEARER_X, 0.02 * 450 * 1600, geometry="horizontal-plate-up", reference="en-iso-10456", sky=0.4),
]

THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 2, "groundTempC": 14, "relativeHumidity": 0.65, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325},
    "passengers": [], "operating": [], "regions": REGIONS, "emitters": [],
    "assumptions": [
        T("Reference case: a mild sunny day in the yard, air 15 degC, sky 2 degC, wind 2 m/s, sun 600 W/m2; all values are authored estimates. The window is a passive element: it draws no power and releases no heat.", "Referenzfall: ein milder sonniger Tag auf dem Hof, Luft 15 °C, Himmel 2 °C, Wind 2 m/s, Sonne 600 W/m2; alle Werte sind Schätzwerte. Das Fenster ist ein passives Bauteil: es nimmt keine Leistung auf und gibt keine Wärme ab."),
        T(f"The glazing is layered as nested shells, innermost first: the unventilated air of the box is the core (R = {R_CAVITY} m2K/W after EN ISO 6946), the outer and the inner panes of 3 mm glass are its shell, which the heat crosses twice. With R_si 0.13 and R_se 0.04 this gives U = {U_BOX:.1f} W/(m2 K) for the shut box window against {U_SINGLE:.1f} for one pane alone; the leaky rebates of an old window are not counted. `areaM2` is both faces of the nine panes inside their members ({A_GLAZING:.2f} m2 each way): the missing pane lets the yard air into the box, so the faces towards the cavity exchange too.", f"Die Verglasung ist als geschachtelte Schalen geschichtet, innen zuerst: die ruhende Luft des Kastens ist der Kern (R = {R_CAVITY} m2K/W nach EN ISO 6946), die äußeren und die inneren Scheiben aus 3 mm Glas sind seine Schale, die die Wärme zweimal durchquert. Mit R_si 0,13 und R_se 0,04 ergibt das U = {U_BOX:.1f} W/(m2 K) für das geschlossene Kastenfenster gegenüber {U_SINGLE:.1f} für eine Scheibe allein; die undichten Fälze eines alten Fensters sind nicht eingerechnet. `areaM2` sind beide Seiten der neun Scheiben innerhalb ihrer Hölzer (je {A_GLAZING:.2f} m2): die fehlende Scheibe lässt die Hofluft in den Kasten, also tauschen auch die Flächen zum Zwischenraum hin aus."),
        T("Old white linseed oil paint has yellowed and chalked: solar absorptance 0.45 instead of about 0.25 for a fresh white coat, emissivity 0.9; where it has peeled the grey pine shows. Dusty wavy sheet glass absorbs 0.10 of the sun; the iron fittings are painted over and rusty at the edges (0.7).", "Alte weiße Leinölfarbe ist vergilbt und kreidet: solare Absorption 0,45 statt etwa 0,25 für einen frischen weißen Anstrich, Emissionsgrad 0,9; wo sie abgeblättert ist, zeigt sich die graue Kiefer. Verstaubtes welliges Fensterglas absorbiert 0,10 der Sonne; die Eisenbeschläge sind überstrichen und an den Kanten rostig (0,7)."),
        T("In the reinstalled poses half of the glass area and a little less than half of the joinery face the 20 degC room; the back of the lining and the lugs sit in the masonry. With both pairs open for airing the glazing is bound to the outdoor air alone. Rack and wedges stay in the yard.", "In den Einbauposen liegen die Hälfte der Glasfläche und etwas weniger als die Hälfte des Holzwerks am 20 °C warmen Raum; die Rückseite des Futters und die Bankeisen sitzen im Mauerwerk. Sind beide Paare zum Lüften offen, ist die Verglasung allein an die Außenluft gebunden. Bock und Keile bleiben auf dem Hof."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
    T(f"Each pose names its own supports as contacts: stored, the sill on the two wedges (friction 0.5) and the outer frame against the two front legs of the rack (unilateral, normal {LEAN:.0f} degrees off the horizontal); lifted, two webbing slings round the head as pins of a two-leg hoist; reinstalled, the parapet in two halves (friction 0.6) and the two upper wall lugs that hold the box across the wall.", f"Jede Pose nennt ihre eigenen Auflager als Kontakte: gelagert die Sohle auf den beiden Keilen (Reibung 0,5) und der Außenrahmen an den beiden vorderen Bockbeinen (einseitig, Normale {LEAN:.0f} Grad gegen die Waagerechte); angehoben zwei Hebebänder um das Kopfstück als Gelenke eines Zweistranggehänges; wieder eingebaut die Brüstung in zwei Hälften (Reibung 0,6) und die beiden oberen Bankeisen, die den Kasten quer zur Wand halten."),
    T("The rack and the wedges are yard equipment, not part of the reclaimed component: they carry no segment mass and every pose shows the load path of the window alone. The rack weighs about 40 kg, each wedge about 0.6 kg.", "Bock und Keile sind Hofausrüstung, nicht Teil des gebrauchten Bauteils: sie tragen keine Segmentmasse, und jede Pose zeigt den Lastpfad des Fensters allein. Der Bock wiegt etwa 40 kg, jeder Keil etwa 0,6 kg."),
    T(f"Mass {MASS:.1f} kg from volume x density: box with the four transom lights {MASS_OF['window']:.1f} kg, outer casements {MASS_OF['outer-a']:.1f} and {MASS_OF['outer-b']:.1f} kg, inner casements {MASS_OF['inner-a']:.1f} and {MASS_OF['inner-b']:.1f} kg; of this pine {BY[PINE]:.1f} kg at 520 kg/m3, glass {BY[GLASS]:.1f} kg at 2500 kg/m3, putty {BY[PUTTY]:.1f} kg, iron {BY[IRON]:.1f} kg, mortar crust {BY[MORTAR]:.2f} kg. Each lever weighs {MASS_OF['handle-inner']:.2f} kg on its own bone.", f"Masse {MASS:.1f} kg aus Volumen x Dichte: Kasten mit den vier Oberlichtern {MASS_OF['window']:.1f} kg, Außenflügel {MASS_OF['outer-a']:.1f} und {MASS_OF['outer-b']:.1f} kg, Innenflügel {MASS_OF['inner-a']:.1f} und {MASS_OF['inner-b']:.1f} kg; davon Kiefer {BY[PINE]:.1f} kg mit 520 kg/m3, Glas {BY[GLASS]:.1f} kg mit 2500 kg/m3, Kitt {BY[PUTTY]:.1f} kg, Eisen {BY[IRON]:.1f} kg, Mörtelkruste {BY[MORTAR]:.2f} kg. Jeder Hebel wiegt {MASS_OF['handle-inner']:.2f} kg an eigenem Knochen."),
    T(f"The member section of the window bone is the cut across the box: both jambs of the outer frame (90 x 45 mm), of the inner frame (45 x 45 mm) and both lining boards (20 x 140 mm) acting together about the axis along the wall (A = {SEC_AREA * 1e4:.1f} cm2, I = {SEC_I * 1e8:.0f} cm4 with the parallel-axis terms), an upper bound because the boards are only nailed to the frames. A casement spans between hinges and espagnolette with its two stiles (A = {2 * A_LEAF * 1e4:.1f} cm2, I = {I_LEAF * 1e8:.1f} cm4). Old pine joinery is taken as C24 (E 11 GPa).", f"Der Stabquerschnitt des Fensterknochens ist der Schnitt durch den Kasten: beide Stiele des Außenrahmens (90 x 45 mm), des Innenrahmens (45 x 45 mm) und beide Futterbretter (20 x 140 mm) gemeinsam um die Achse längs der Wand (A = {SEC_AREA * 1e4:.1f} cm2, I = {SEC_I * 1e8:.0f} cm4 mit den Steiner-Anteilen), eine obere Schranke, weil die Bretter nur an die Rahmen genagelt sind. Ein Flügel spannt mit seinen zwei aufrechten Schenkeln zwischen Bändern und Baskül (A = {2 * A_LEAF * 1e4:.1f} cm2, I = {I_LEAF * 1e8:.1f} cm4). Altes Kiefernholz wird als C24 angesetzt (E 11 GPa)."),
    T("Wind on the reinstalled window after EN 1991-1-4 with qp = 0.65 kN/m2 (DIN NA wind zone 2, inland, up to 10 m): pressure cpe +0.8, suction cpe -1.2 at the building edge, each applied as two resultants at mid-height of the two halves of the 1.98 m2 window (authored estimate, not a code check).", "Wind auf das wieder eingebaute Fenster nach EN 1991-1-4 mit qp = 0,65 kN/m2 (DIN NA Windzone 2, Binnenland, bis 10 m): Druck cpe +0,8, Sog cpe -1,2 am Gebäuderand, jeweils als zwei Resultierende in halber Höhe der beiden Hälften des 1,98 m2 großen Fensters (Schätzwert, kein Normnachweis)."),
]}


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None, solid=None):
    """✏️ A shape of a representation with its role, order, fill, tone and binding."""
    s = {"id": id_, "bone": bone, "role": role, "z": r(z, 4), "filled": filled, "tone": tone}
    if region is not None:
        s["region"] = region
    if material is not None:
        s["material"] = material
    if pen is not None:
        s["penMm"] = pen
    if solid is not None:
        s["solid"] = solid
    s.update(geom)
    return s


def rect(x0, y0, x1, y1):
    """▭️ A rect geometry from two corners."""
    return {"kind": "rect", "x": r(min(x0, x1)), "y": r(min(y0, y1)), "w": r(abs(x1 - x0)), "h": r(abs(y1 - y0))}


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": [[r(p[0]), r(p[1])] for p in points], "closed": closed}


def path(rings):
    """〰️ A path geometry of closed rings (even-odd)."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r(p[0])} {r(p[1])}" for p in ring) + " Z" for ring in rings)}


def ext(z0, z1):
    """🌀️ A lateral extruded solid hint between two rest world z positions."""
    return {"kind": "extruded", "sweep": "w", "z0": r(min(z0, z1)), "z1": r(max(z0, z1))}


STATIC = ("rack", "bearer-a", "bearer-b")
ORDER = {"elevation": lambda p: 3.0 - p["z"][0], "front": lambda p: 2.0 + 0.5 * max(q[0] for q in p["xy"]), "plan": lambda p: 2.0 + 0.3 * max(q[1] for q in p["xy"])}


def part_shape(view, p, tone=None, order=None, role=None):
    """🧩️ The drawing of one part in one view: parts of the box and of the casements are plates carried by their bone (`prism`: a section in the (height, depth) plane swept along the width of an upright casement bone, so that its ends are right when the casement turns), parts of the rack are drawn flat where they stand."""
    material = p["material"]
    role = role or ("glazing" if material == GLASS else "body")
    z = ORDER[view](p) if order is None else order
    tone = p["tone"] if tone is None else tone
    common = dict(region=REGION[material], material=material)
    if p["bone"] not in STATIC and p.get("prism"):
        o = FRAMES[p["bone"]]
        xs = [q[0] for q in p["xy"]]
        g = poly([[r(y - o[2]), r(z - o[3])] for z, y in p["zy"]])
        return shape(p["id"], p["bone"], role, z, True, tone, g, solid={"kind": "extruded", "sweep": "v", "z0": r(o[1] - max(xs)), "z1": r(o[1] - min(xs))}, **common)
    if p["bone"] not in STATIC:
        g = path([uv(p["bone"], p["xy"])] + [uv(p["bone"], h) for h in p["holes"]]) if p.get("ring") else poly(uv(p["bone"], p["xy"]))
        return shape(p["id"], p["bone"], role, z, True, tone, g, solid=ext(*p["z"]), **common)
    xs, ys = [q[0] for q in p["xy"]], [q[1] for q in p["xy"]]
    if view == "elevation":
        return shape(p["id"], p["bone"], role, z, True, tone, poly(uv(p["bone"], p["xy"])), **common)
    if view == "plan":
        return shape(p["id"], p["bone"], role, z, True, tone, rect(min(xs), p["z"][0], max(xs), p["z"][1]), **common)
    if p.get("zy"):
        g = path([p["zy"]] + p["zy_holes"]) if p.get("zy_holes") else poly(p["zy"])
        return shape(p["id"], p["bone"], role, z, True, tone, g, **common)
    return shape(p["id"], p["bone"], role, z, True, tone, rect(p["z"][0], min(ys), p["z"][1], max(ys)), **common)


def drawing(m, view, skip=(), tones=None, whole=False, pick=None, orders=None, fixed_glass=True, edge_glass=()):
    """🖼 The filled parts of one view in paint order: far parts first, the glass under the members that hold it. A plate with openings is drawn as its members (`piece`), as one outline with its openings (`ring`) or as one filled piece (`whole`); `pick` chooses per part, `whole` for all. Without `fixed_glass` the panes of the box itself, which stay edge-on inside their members, are left out; the panes of the casements turn with them and stay. The panes of the bones in `edge_glass` are only ever seen edge-on or at a grazing angle in this view and are drawn as the opaque edge of the sheet (`detail`), so that the pane of the far casement does not show through the near one as a sliver."""
    out = []
    for p in m.parts:
        if not fixed_glass and p["material"] == GLASS and p["bone"] == "window":
            continue
        if any(p["id"].startswith(s) or p["id"].endswith(s) for s in skip):
            continue
        kind = "whole" if p.get("whole") else "ring" if p.get("ring") else "piece" if p.get("piece") else None
        if kind is not None and kind != (pick(p) if pick else ("whole" if whole else "piece")):
            continue
        order = ORDER[view](p) - 0.0005 if p.get("under") else None
        if p["id"] == "ridge-rail" and view == "plan":
            order = 3.5
        if orders and p["id"] in orders:
            order = orders[p["id"]]
        if p["material"] == GLASS and view == "elevation":
            order = 2.9
        if p["material"] == BEARER and view == "elevation":
            order = 2.89
        out.append(part_shape(view, p, (tones or {}).get(p["id"]), order, "detail" if p["material"] == GLASS and p["bone"] in edge_glass else None))
    return out


def stroke(id_, bone, pts, z, tone, region, zspan, pen=None, role="detail", closed=False, filled=False):
    """🖊️ A hand-drawn line or patch on a part: points in rest world (x, y), carried by the bone at the depth of the part."""
    return shape(id_, bone, role, z, filled, tone, poly(uv(bone, pts), closed=closed), region=region, pen=pen, solid=ext(*zspan))


def flake(id_, bone, x, y, s, zspan, z=3.3, turn=0):
    """🍂️ A flake where the paint has peeled to the grey wood: a small irregular patch."""
    base = [(-0.5, -0.3), (0.1, -0.5), (0.5, -0.1), (0.35, 0.4), (-0.15, 0.5), (-0.55, 0.15)]
    c, n = math.cos(turn), math.sin(turn)
    pts = [(x + s * (px * c - py * n), y + s * (px * n + py * c)) for px, py in base]
    return stroke(id_, bone, pts, z, 0.4, "painted-joinery", zspan, role="texture", closed=True, filled=True)


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18},
}
Z_INNER_FACE = (zd(DF_I + LEAF_T), zd(DF_I))
Z_OUTER_GLASS = (zd(DF_O + REB_D), zd(DF_O + REB_D - GLASS_T))
Z_INNER_GLASS = (zd(DF_I + REB_D), zd(DF_I + REB_D - GLASS_T))
Z_IF = (zd(D), zd(D_IF))
Z_LIN = (zd(D_IF), zd(OF_D))
VOID = rect_pts(OX0 + LEAF_W, HB + BAR_Y + BAR_FL / 2, XM - LEAF_W, HB + OY1 - LEAF_W)


def sight_lines(tag, z):
    """🔲️ The moulded sight edge of each inner casement: a fine line 12 mm inside the glass edge of the members."""
    out = []
    for leaf, box in (("inner-a", LEAF["inner-a"]), ("inner-b", LEAF["inner-b"]), ("window", (IX0, XM, IY2, IY3, DF_I)), ("window", (XM, IX1, IY2, IY3, DF_I))):
        x0, x1, y0, y1, _ = box
        e = LEAF_W - 0.012
        name = f"{tag}-{leaf}-{len(out) + 1}"
        out.append(stroke(name, leaf, rect_pts(x0 + e, HB + y0 + e, x1 - e, HB + y1 - e), z, 0.3, "painted-joinery", Z_INNER_FACE, closed=True))
    return out


def elevation_50():
    """🖼️ The room side at 1:50: inner frame and casements in front, the outer casements seen through the glass, the lever of the espagnolette, the hinges, the lugs, flaking paint, the cracked pane and the empty bay."""
    out = drawing(B50, "elevation")
    x0, y0, x1, y1 = VOID[0][0], VOID[0][1], VOID[2][0], VOID[2][1]
    out.append(stroke("empty-bay-shard-1", "outer-a", [(x0, y0 + 0.09), (x0 + 0.05, y0 + 0.03), (x0 + 0.11, y0)], 2.906, 0.35, "box-glazing", Z_OUTER_GLASS, role="texture"))
    out.append(stroke("empty-bay-shard-2", "outer-a", [(x1 - 0.08, y1), (x1 - 0.03, y1 - 0.06), (x1, y1 - 0.13)], 2.906, 0.35, "box-glazing", Z_OUTER_GLASS, role="texture"))
    cx, cy = XM + 0.10, HB + 0.26
    out.append(stroke("pane-crack", "inner-b", [(XM + LEAF_W, HB + 0.19), (cx, cy), (cx + 0.09, cy + 0.17), (cx + 0.21, cy + 0.26), (IX1 - LEAF_W, HB + 0.80)], 3.2, 0.3, "box-glazing", Z_INNER_GLASS, role="texture"))
    out.append(stroke("pane-crack-branch", "inner-b", [(cx + 0.09, cy + 0.17), (cx + 0.02, cy + 0.33), (cx + 0.06, cy + 0.50)], 3.2, 0.3, "box-glazing", Z_INNER_GLASS, role="texture"))
    out += sight_lines("sight", 3.25)
    spots = [("inner-a", IX0 + 0.02, 0.22, 0.03, 0.3), ("inner-a", IX0 + 0.03, 0.47, 0.022, 1.1), ("inner-a", IX0 + 0.025, 0.93, 0.028, 2.0), ("inner-a", 0.30, IY0 + 0.022, 0.03, 0.6), ("inner-a", 0.41, IY0 + 0.03, 0.02, 2.4), ("inner-a", XM - 0.03, 0.36, 0.024, 0.9),
             ("inner-b", IX1 - 0.022, 0.31, 0.03, 1.7), ("inner-b", IX1 - 0.03, 1.02, 0.024, 0.2), ("inner-b", 0.74, IY0 + 0.025, 0.032, 1.3), ("inner-b", 0.91, IY0 + 0.02, 0.02, 2.9), ("inner-b", 0.80, IY1 - 0.026, 0.022, 0.5)]
    for n, (bone, x, y, s, turn) in enumerate(spots):
        out.append(flake(f"paint-flake-{n + 1}", bone, x, HB + y, s, Z_INNER_FACE, turn=turn))
    for n, (x, y, s, turn) in enumerate(((0.016, 0.12, 0.022, 0.4), (0.014, 0.71, 0.02, 1.9), (W_ - 0.015, 0.52, 0.022, 2.6), (W_ - 0.016, 1.47, 0.02, 0.8), (0.35, 0.016, 0.024, 1.5), (0.78, 0.014, 0.02, 0.1), (0.24, IT_Y0 + 0.02, 0.02, 2.2), (0.66, H - 0.016, 0.022, 1.0))):
        out.append(flake(f"frame-flake-{n + 1}", "window", x, HB + y, s, Z_IF, z=3.14, turn=turn))
    for side, k, lx0, lx1, y in lug_spans():
        if side == "a" and k == 0:
            out.append(stroke("lug-sawn-edge", "window", [(lx0, HB + y - 0.004), (lx0 - 0.004, HB + y + 0.012), (lx0 + 0.002, HB + y + LUG_H + 0.004)], 3.3, 0.1, "iron-fittings", (zd(LUG_D + LUG_T), zd(LUG_D)), role="texture"))
    return out


STAIN_LINING = [
    [(0.09, 0.150, 0.010), (0.13, 0.142, 0.026), (0.21, 0.150, 0.034), (0.28, 0.158, 0.020), (0.34, 0.150, 0.008)],
    [(0.60, 0.098, 0.008), (0.65, 0.092, 0.024), (0.73, 0.084, 0.020), (0.80, 0.096, 0.026), (0.83, 0.102, 0.012)],
    [(1.04, 0.128, 0.014), (1.09, 0.134, 0.036), (1.16, 0.124, 0.030), (1.22, 0.112, 0.010)],
    [(1.50, 0.110, 0.008), (1.55, 0.102, 0.030), (1.63, 0.106, 0.018), (1.70, 0.098, 0.028), (1.73, 0.092, 0.012)],
]
STAIN_HEAD = [
    [(0.10, 0.140, 0.008), (0.15, 0.134, 0.028), (0.23, 0.142, 0.020), (0.30, 0.136, 0.026), (0.33, 0.130, 0.010)],
    [(0.50, 0.104, 0.010), (0.55, 0.098, 0.030), (0.62, 0.106, 0.022), (0.68, 0.112, 0.008)],
    [(0.80, 0.146, 0.008), (0.86, 0.138, 0.030), (0.95, 0.144, 0.018), (1.01, 0.150, 0.010)],
]


def smear(id_, spots, rotation, z):
    """🫓️ A smear of old wall mortar on the raw back of the box: a thin loft through a row of spots (x, height above the sill, depth, half width), so that its edge wanders."""
    sections = [{"at": [r(c) for c in loc("window", x, HB + y, zd(d))], "rx": 0.002, "ry": h, "rotation": rotation} for x, y, d, h in spots]
    return shape(id_, "window", "texture", z, True, 0.66, {"kind": "loft", "sections": sections}, region="painted-joinery")


NAIL_HEIGHTS = (0.07, 0.47, 0.88, 1.31, 1.73)
NAIL_DISC = ((-1.0, 0.12), (-0.7, 0.72), (0.0, 1.0), (0.7, 0.72), (1.0, 0.12))


def nail(id_, x, y, d, radius=0.005):
    """📌️ The head of one cut nail that holds the lining board on a frame: a dark dot of 10 mm on the raw back of the board, a loft through five chords of its circle."""
    sections = [{"at": [r(c) for c in loc("window", x, HB + y + radius * a, zd(d))], "rx": 0.001, "ry": r(radius * b), "rotation": [r(math.sqrt(0.5), 6), 0, 0, r(math.sqrt(0.5), 6)]} for a, b in NAIL_DISC]
    return shape(id_, "window", "detail", 2.61, True, 0.25, {"kind": "loft", "sections": sections}, region="iron-fittings")


def front_50():
    """🧍 The jamb side at 1:50: the lining board between the two frames with its raw, mortar-stained back, the lugs, the proud inner casement, the lever, the drip under the outer casement, the A of the rack."""
    out = drawing(B50, "front", fixed_glass=False, edge_glass=("inner-a", "inner-b"))
    zl, zh = Z_LIN
    for n, spots in enumerate(STAIN_LINING):
        out.append(smear(f"mortar-stain-{n + 1}", [(W_ - 0.003, y, d, h) for y, d, h in spots], [r(math.sqrt(0.5), 6), 0, 0, r(math.sqrt(0.5), 6)], 2.6))
    for n, y in enumerate(NAIL_HEIGHTS):
        for tag, d in (("outer", OF_D + 0.014), ("inner", D_IF - 0.014)):
            out.append(nail(f"lining-nail-{n + 1}-{tag}", W_ - 0.002, y, d))
    for n, (zz, tag) in enumerate(((zh, "outer"), (zl, "inner"))):
        out.append(shape(f"lining-joint-{tag}", "window", "detail", 2.62, False, 0.2, poly(uv("window", [(W_ - 0.002, HB + 0.0), (W_ - 0.002, HB + H)]), closed=False), region="painted-joinery", solid=ext(zz - 0.001, zz + 0.001)))
    return out


def plan_50():
    """🗺️ The top view at 1:50: the head of the box with outer frame, lining board and inner frame, the lugs to both sides, the proud inner casements with cover strip and lever, the drip of the one outer casement that kept it, the rack under it."""
    out = drawing(B50, "plan", skip=("-pane", "-pane-1", "-pane-2"))
    zl, zh = Z_LIN
    for tag, zz in (("outer", zh), ("inner", zl)):
        out.append(shape(f"head-joint-{tag}", "window", "detail", 2.7, False, 0.2, poly(uv("window", [(0.0, HB + H - 0.002), (W_, HB + H - 0.002)]), closed=False), region="painted-joinery", solid=ext(zz - 0.001, zz + 0.001)))
    for n, spots in enumerate(STAIN_HEAD):
        out.append(smear(f"head-mortar-{n + 1}", [(x, H - 0.003, d, h) for x, d, h in spots], [0.5, 0.5, 0.5, 0.5], 2.71))
    for n, x in enumerate((LIN_T, W_ - LIN_T)):
        out.append(shape(f"head-corner-joint-{n + 1}", "window", "detail", 2.72, False, 0.2, poly(uv("window", [(x, HB + H - 0.002), (x + 0.0015, HB + H - 0.002)]), closed=False), region="painted-joinery", solid=ext(zl, zh)))
    return out


def refs(m, extra=()):
    """♨️ The thermal list of a scale: every body solid is the surface of the region of its material, the panes are the two glass layers and the air of the box lies between them."""
    out = []
    for s in m.solids:
        t = {"id": f"th-{s['id']}", "of": s["id"], "region": REGION[s["material"]]}
        if s["material"] == GLASS:
            t["layer"] = "panes"
        out.append(t)
    return out + list(extra)


def cavity(m, bands):
    """💨️ The air of the box between the two glass layers as thermal solids, one per side of the meeting stiles."""
    out = []
    for name, x0, x1, y0, y1, d0, d1 in bands:
        s = m.wbox(name, "window", AIR, x0, x1, HB + y0, HB + y1, zd(d1), zd(d0), tone=0.95, draw=False)
        m.solids.remove(s)
        s["region"], s["layer"] = "box-glazing", "cavity"
        out.append(s)
    return out


def square_rod(id_, bone, material, a, b, rr, sc, member):
    """🧷️ A joint line as a square rod of the smallest feature between two bone-local points on one axis."""
    size = [r(max(abs(b[i] - a[i]), 2 * rr)) for i in range(3)]
    out = {"id": id_, "kind": "box", "bone": bone, "material": material, "role": "body", "tone": 0.35, "size": size, "transform": {"translation": [r((a[i] + b[i]) / 2) for i in range(3)]}, "member": member, "part": "joint"}
    if sc != 500:
        out["slender"] = True
    return out


def lean_joint(sc):
    """🦿️ The tilt joint along the outer bottom edge of the box as a slender rod of the smallest feature."""
    rr = {50: 0.004, 100: 0.0075, 200: 0.015, 500: 0.0375}[sc]
    a, b = loc("window", 0.1, HB + rr, ZO - rr), loc("window", W_ - 0.1, HB + rr, ZO - rr)
    return square_rod("st-tilt-joint", "window", PINE, a, b, rr, sc, "window")


def hinge_joint(sc, leaf):
    """🪛️ The hinge line of a casement as a slender rod on its axis, for the scales that have no knuckles."""
    rr = {100: 0.0075, 200: 0.015, 500: 0.0375}[sc]
    hx, hd = HINGE[leaf]
    y0, y1 = LEAF[leaf][2], LEAF[leaf][3]
    if sc == 500:
        hx = 0.09 + rr if leaf.endswith("-a") else W_ - 0.09 - rr
    a, b = loc(leaf, hx, HB + y0 + 0.1, zd(hd)), loc(leaf, hx, HB + y1 - 0.1, zd(hd))
    return square_rod(f"st-{leaf}-hinge-line", leaf, IRON, a, b, rr, sc, leaf)


LEAVES = ("outer-a", "outer-b", "inner-a", "inner-b")


def structure(sc, m):
    """🦴 The structural list of a scale: frame and lining members of the box, the members of each casement, hinges as joints, the tilt joint, rack and wedges."""
    out = []
    for s in m.solids:
        i, bone, mat = s["id"], s["bone"], s["material"]
        if mat == PINE and bone == "window" and not i.startswith(("outer-top", "inner-top")) and not (sc == 200 and i == "lining"):
            out.append({"id": f"st-{i}", "of": i, "member": "window", "part": "member"})
        elif mat == PINE and bone in LEAVES and not i.endswith(("drip", "cover-strip")):
            out.append({"id": f"st-{i}", "of": i, "member": bone, "part": "member"})
        elif "-hinge-" in i:
            out.append({"id": f"st-{i}", "of": i, "member": bone, "part": "joint"})
        elif mat == RACK:
            out.append({"id": f"st-{i}", "of": i, "member": "rack", "part": "member"})
        elif mat == BEARER:
            out.append({"id": f"st-{i}", "of": i, "member": bone, "part": "member"})
    if sc != 50:
        out += [hinge_joint(sc, leaf) for leaf in LEAVES]
    out.append(lean_joint(sc))
    return out


CAV_50 = [("th-cavity-a", 0.04, XM - 0.04, 0.04, H - 0.04, DF_O + LEAF_T + 0.012, DF_I - 0.012), ("th-cavity-b", XM + 0.04, W_ - 0.04, 0.04, H - 0.04, DF_O + LEAF_T + 0.012, DF_I - 0.012)]


def ring(x0, x1, y0, y1, band, bars=()):
    """⭕️ A casement as a plate: its outline and the openings between its members."""
    edges = [y0 + band] + [c for b, hw in bars for c in (b - hw, b + hw)] + [y1 - band]
    return rect_pts(x0, y0, x1, y1), [rect_pts(x0 + band, edges[i], x1 - band, edges[i + 1]) for i in range(0, len(edges), 2)]


def rack_coarse(m, post):
    """🪜️ The rack at 1:200 and 1:500: each trestle one A-shaped plate with its two openings, the ridge rail and the base ties."""
    dp = post / COS
    a_out = [(RUN_Z0, 0), (RUN_Z1, 0), (RUN_Z1, RUN_H), (zb(RUN_H), RUN_H), (zb(POST_TOP), POST_TOP), (zf(POST_TOP), POST_TOP), (zf(RUN_H), RUN_H), (RUN_Z0, RUN_H)]
    lo, hi, top = RUN_H + 0.004, BAR_A[0] - (post - 0.05) / 2, POST_TOP - (0.02 + dp - D_POST) / TAN
    b1 = BAR_A[1] + (post - 0.05) / 2
    holes = [[(zf(lo) + dp, lo), (zb(lo) - dp, lo), (zb(hi) - dp, hi), (zf(hi) + dp, hi)], [(zf(b1) + dp, b1), (zb(b1) - dp, b1), (zb(top) - dp, top), (zf(top) + dp, top)]]
    width = max(RUN_W, post)
    for k, xt in zip("ab", XT):
        m.xprism(f"trestle-{k}", "rack", RACK, a_out, xt - width / 2, xt + width / 2, holes=holes)
    m.wbox("ridge-rail", "rack", RACK, XT[0] + width / 2, XT[1] - width / 2, POST_TOP - post, POST_TOP, ZA - post / 2, ZA + post / 2, tone=0.36)
    front = TIE_Z[0] if post == POST else RUN_Z0 + post / 2
    for id_, zt in (("base-tie-front", front), ("base-tie-rear", TIE_Z[1])):
        m.wbox(id_, "rack", RACK, XT[0] + width / 2, XT[1] - width / 2, 0, post, zt - post / 2, zt + post / 2, tone=0.32)
    if post == POST:
        bearers(m)
    else:
        bearers(m, tuple((xt - width / 2, xt + width / 2) for xt in XT))


def body_100():
    """🧱 The body at 1:100: frame members as plain sections up to their rebate, each casement one plate with its openings and one sheet of glass, the fittings as rod, case and lever block."""
    m = Model()
    rack_50(m)
    w = "window"
    ob, ib = OF_W - OF_RW, IF_W - IF_RW
    for name, d0, d1, band, ys, tone in (("outer", 0, OF_D, ob, (OY1, OY2), 0.55), ("inner", D_IF, D, ib, (IY1, IY2), 0.58)):
        m.box(f"{name}-jamb-a", w, PINE, 0, band, 0, H, d0, d1, tone=tone)
        m.box(f"{name}-jamb-b", w, PINE, W_ - band, W_, 0, H, d0, d1, tone=tone)
        m.box(f"{name}-sill", w, PINE, band, W_ - band, 0, band, d0, d1, tone=tone)
        m.under((0, W_))
        m.box(f"{name}-head", w, PINE, band, W_ - band, H - band, H, d0, d1, tone=tone)
        m.under((0, W_))
        m.box(f"{name}-transom", w, PINE, band, W_ - band, ys[0], ys[1], d0, d1, tone=tone)
        m.under((0, W_))
    m.box("lining-jamb-a", w, PINE, 0, LIN_T, 0, H, OF_D, D_IF, tone=0.5)
    m.box("lining-jamb-b", w, PINE, W_ - LIN_T, W_, 0, H, OF_D, D_IF, tone=0.5)
    m.box("lining-sill", w, PINE, LIN_T, W_ - LIN_T, 0, LIN_T, OF_D, D_IF, tone=0.5)
    m.box("lining-head", w, PINE, LIN_T, W_ - LIN_T, H - LIN_T, H, OF_D, D_IF, tone=0.5)
    tops = {"outer-top-a": (OX0, XM, OY2, OY3, DF_O), "outer-top-b": (XM, OX1, OY2, OY3, DF_O), "inner-top-a": (IX0, XM, IY2, IY3, DF_I), "inner-top-b": (XM, IX1, IY2, IY3, DF_I)}
    for name, bone, box, bars, gy in [(k, w, v, (), None) for k, v in tops.items()] + [("outer-a", "outer-a", LEAF["outer-a"], ((BAR_Y, 0.015),), (OY0, BAR_Y)), ("outer-b", "outer-b", LEAF["outer-b"], ((BAR_Y, 0.015),), None), ("inner-a", "inner-a", LEAF["inner-a"], (), None), ("inner-b", "inner-b", LEAF["inner-b"], (), None)]:
        x0, x1, y0, y1, df = box
        outer, holes = ring(x0, x1, y0, y1, LEAF_W, bars)
        m.plate(f"{name}-frame", bone, PINE, outer, holes, df, df + LEAF_T)
        g0, g1 = gy or (y0, y1)
        m.box(f"{name}-pane", bone, GLASS, x0 + 0.047, x1 - 0.047, g0 + 0.047, g1 - (0.047 if g1 == y1 else 0.008), df + REB_D - GLASS_T, df + REB_D, sheet=True)
    for side, k, x0, x1, y in lug_spans():
        m.box(f"lug-{side}-{k + 1}", w, IRON, x0, x1, y, y + LUG_H, LUG_D, LUG_D + 0.015, tone=0.24)
    m.hbar("outer-a-drip", "outer-a", PINE, [(DRIP_Y, DF_O), (DRIP_Y + DRIP_H, DF_O), (DRIP_Y, DF_O - DRIP_P)], OX0 + 0.02, XM - 0.005, tone=0.55)
    m.parts[-1]["prism"] = True
    for k in ("outer", "inner"):
        fittings(m, k, 0.015, False)
    return m


def body_200():
    """🧊 The body at 1:200: each frame one plate with its two openings, the lining one ring, each casement a plate with a sheet, the top lights one plate per layer, lugs as blocks, the trestles as A plates."""
    m = Model()
    rack_coarse(m, POST)
    w = "window"
    ob, ib = OF_W - OF_RW, IF_W - IF_RW
    iy1, iy2, oy1 = 1.23, 1.26, 1.238
    m.plate("outer-frame", w, PINE, rect_pts(0, 0, W_, H), [rect_pts(ob, ob, W_ - ob, oy1), rect_pts(ob, OY2, W_ - ob, H - ob)], 0, OF_D, tone=0.55)
    m.plate("lining", w, PINE, rect_pts(0, 0, W_, H), [rect_pts(0.03, 0.03, W_ - 0.03, H - 0.03)], OF_D, D_IF, tone=0.5)
    m.plate("inner-frame", w, PINE, rect_pts(0, 0, W_, H), [rect_pts(ib, ib, W_ - ib, iy1), rect_pts(ib, iy2, W_ - ib, H - ib)], D_IF, D, tone=0.58)
    for name, x0, x1, y0, y1, df in (("outer-top", OX0, OX1, OY2, OY3, DF_O), ("inner-top", IX0, IX1, iy2, IY3, DF_I)):
        m.plate(f"{name}-frame", w, PINE, rect_pts(x0, y0, x1, y1), [rect_pts(x0 + LEAF_W, y0 + LEAF_W, XM - LEAF_W, y1 - LEAF_W), rect_pts(XM + LEAF_W, y0 + LEAF_W, x1 - LEAF_W, y1 - LEAF_W)], df, df + LEAF_T)
        m.box(f"{name}-pane", w, GLASS, x0 + 0.047, x1 - 0.047, y0 + 0.047, y1 - 0.047, df + REB_D - GLASS_T, df + REB_D, sheet=True)
    for leaf in LEAVES:
        x0, x1, y0, df = LEAF[leaf][0], LEAF[leaf][1], LEAF[leaf][2], LEAF[leaf][4]
        y1 = iy1 if leaf.startswith("inner") else oy1
        bars = ((BAR_Y, 0.015),) if leaf.startswith("outer") else ()
        outer, holes = ring(x0, x1, y0, y1, LEAF_W, bars)
        m.plate(f"{leaf}-frame", leaf, PINE, outer, holes, df, df + LEAF_T)
        g1 = BAR_Y - 0.008 if leaf == "outer-a" else y1 - 0.047
        m.box(f"{leaf}-pane", leaf, GLASS, x0 + 0.047, x1 - 0.047, y0 + 0.047, g1, df + REB_D - GLASS_T, df + REB_D, sheet=True)
    for side, k, x0, x1, y in lug_spans(thick_cut=0.03):
        m.box(f"lug-{side}-{k + 1}", w, IRON, x0, x1, y, y + LUG_H, LUG_D, LUG_D + 0.03, tone=0.24)
    m.box("outer-a-drip", "outer-a", PINE, OX0 + 0.02, XM - 0.005, DRIP_Y, DRIP_Y + DRIP_H, DF_O - DRIP_P, DF_O, tone=0.55)
    return m


B5, T5, L5, DI5 = 0.09, 0.075, 0.075, 0.175
LEAF_5 = {"outer-a": (B5, XM, B5, OT_Y0, 0.015), "outer-b": (XM, W_ - B5, B5, OT_Y0, 0.015), "inner-a": (B5, XM, B5, OT_Y0, DI5), "inner-b": (XM, W_ - B5, B5, OT_Y0, DI5)}


def body_500():
    """🧩 The body at 1:500, widened for print: the box one ring with its transom, each casement a 75 mm frame with its sheet, the top lights two sheets, four lug blocks, the rack of 75 mm members."""
    m = Model()
    rack_coarse(m, 0.075)
    w = "window"
    m.plate("box", w, PINE, rect_pts(0, 0, W_, H), [rect_pts(B5, B5, W_ - B5, OT_Y0), rect_pts(B5, OT_Y1, W_ - B5, H - B5)], 0, D, tone=0.55)
    for name, d in (("outer-top", 0.015 + T5 / 2), ("inner-top", D - 0.015 - T5 / 2)):
        m.box(f"{name}-pane", w, GLASS, B5, W_ - B5, OT_Y1, H - B5, d - GLASS_T / 2, d + GLASS_T / 2, sheet=True)
    for leaf in LEAVES:
        x0, x1, y0, y1, df = LEAF_5[leaf]
        outer, holes = ring(x0, x1, y0, y1, L5)
        m.plate(f"{leaf}-frame", leaf, PINE, outer, holes, df, df + T5)
        g1 = BAR_Y if leaf == "outer-a" else y1 - 0.06
        m.box(f"{leaf}-pane", leaf, GLASS, x0 + 0.06, x1 - 0.06, y0 + 0.06, g1, df + T5 / 2 - GLASS_T / 2, df + T5 / 2 + GLASS_T / 2, sheet=True)
    for side, k, x0, x1, y in lug_spans(thick_cut=0.09, length=0.09):
        m.box(f"lug-{side}-{k + 1}", w, IRON, x0, x1, y - 0.02, y + 0.055, LUG_D, LUG_D + 0.075, tone=0.24)
    return m


B100, B200, B500 = body_100(), body_200(), body_500()
BODY = {50: B50, 100: B100, 200: B200, 500: B500}
G_O, G_I = DF_O + REB_D, DF_I + REB_D - GLASS_T
G5_O, G5_I = 0.015 + T5 / 2 + GLASS_T / 2, DI5 + T5 / 2 - GLASS_T / 2
CAV = {
    50: CAV_50,
    100: [("th-cavity-a", OX0 + 0.047, XM - 0.047, OY0 + 0.047, BAR_Y - 0.008, G_O, G_I), ("th-cavity-b", XM + 0.047, OX1 - 0.047, OY0 + 0.047, OY1 - 0.047, G_O, G_I), ("th-cavity-top-a", OX0 + 0.047, XM - 0.047, OY2 + 0.047, OY3 - 0.047, G_O, G_I), ("th-cavity-top-b", XM + 0.047, OX1 - 0.047, OY2 + 0.047, OY3 - 0.047, G_O, G_I)],
    200: [("th-cavity-a", OX0 + 0.05, XM - 0.05, OY0 + 0.05, BAR_Y - 0.01, G_O, G_I), ("th-cavity-b", XM + 0.05, OX1 - 0.05, OY0 + 0.05, OY1 - 0.05, G_O, G_I), ("th-cavity-top", OX0 + 0.05, OX1 - 0.05, OY2 + 0.05, OY3 - 0.05, G_O, G_I)],
    500: [("th-cavity-a", B5 + 0.06, XM - 0.06, B5 + 0.06, BAR_Y, G5_O, G5_I), ("th-cavity-b", XM + 0.06, W_ - B5 - 0.06, B5 + 0.06, OT_Y0 - 0.06, G5_O, G5_I), ("th-cavity-top", B5, W_ - B5, OT_Y1, H - B5, G5_O, D - 0.015 - T5 / 2 - GLASS_T / 2)],
}


def coarse_elevation(sc):
    """🪞 The room side at a coarse scale: frames as outlines with their openings, the casements in front of them; the outer layer is drawn behind the inner one, so that it stands there when the inner casements are opened."""
    m = BODY[sc]
    if sc == 100:
        out = drawing(m, "elevation")
        out.append(stroke("empty-bay-shard-1", "outer-a", [(VOID[0][0], VOID[0][1] + 0.10), (VOID[0][0] + 0.06, VOID[0][1] + 0.03), (VOID[0][0] + 0.12, VOID[0][1])], 2.906, 0.35, "box-glazing", Z_OUTER_GLASS, role="texture"))
        out.append(stroke("empty-bay-shard-2", "outer-a", [(VOID[2][0] - 0.09, VOID[2][1]), (VOID[2][0] - 0.03, VOID[2][1] - 0.07), (VOID[2][0], VOID[2][1] - 0.14)], 2.906, 0.35, "box-glazing", Z_OUTER_GLASS, role="texture"))
        out += sight_lines("sight", 3.25)
        out.append(stroke("pane-crack", "inner-b", [(XM + LEAF_W, HB + 0.19), (XM + 0.19, HB + 0.43), (XM + 0.31, HB + 0.52), (IX1 - LEAF_W, HB + 0.80)], 3.2, 0.3, "box-glazing", Z_INNER_GLASS))
        return out
    if sc == 200:
        hidden = ("lining", "outer-top-frame")
        out = drawing(m, "elevation", skip=hidden, pick=lambda p: "ring" if p["bone"] == "window" else "piece", orders={"trestle-a": 2.3, "trestle-b": 2.3})
        out.append(stroke("meeting-joint", "inner-b", [(XM, HB + IY0), (XM, HB + 1.23)], 3.25, 0.25, "painted-joinery", Z_INNER_FACE))
        return out
    return drawing(m, "elevation", pick=lambda p: "ring", orders={"box": 2.5, "bearer-a": 2.2, "bearer-b": 2.2, "trestle-a": 2.3, "trestle-b": 2.3})


def proud(shapes):
    """🫸️ In the plan at 1:200 the inner frame is drawn out to the face of the proud inner casements, so that the 18 mm they stand proud are no sliver beside the transom lights when the box leans in the rack; with the casements open this is 0.09 mm on paper too much."""
    for s_ in shapes:
        if s_["id"] == "inner-frame":
            s_["solid"]["z0"] = r(zd(DF_I + LEAF_T))


def coarse_front(sc):
    """🧍‍ The jamb side at a coarse scale: the box edge-on against the A of the rack."""
    out = drawing(BODY[sc], "front", skip=("-pane", "base-tie-front", "base-tie-rear", "ridge-rail", "bearer-a", "bearer-b") if sc == 500 else ("-pane",) if sc == 200 else (), whole=sc >= 200, fixed_glass=sc != 100, edge_glass=("inner-a", "inner-b"))
    zl, zh = Z_LIN
    if sc in (100, 200):
        for tag, zz in (("outer", zh), ("inner", zl)):
            out.append(shape(f"lining-joint-{tag}", "window", "detail", 2.62, False, 0.2, poly(uv("window", [(W_ - 0.002, HB + 0.0), (W_ - 0.002, HB + H)]), closed=False), region="painted-joinery", solid=ext(zz - 0.001, zz + 0.001)))
    return out


def coarse_plan(sc):
    """🗺 The top view at a coarse scale: the head of the box over the runners and ties of the rack."""
    out = drawing(BODY[sc], "plan", skip=("-pane",), whole=sc >= 200)
    proud(out)
    zl, zh = Z_LIN
    if sc in (100, 200):
        for tag, zz in (("outer", zh), ("inner", zl)):
            out.append(shape(f"head-joint-{tag}", "window", "detail", 2.7, False, 0.2, poly(uv("window", [(0.0, HB + H - 0.002), (W_, HB + H - 0.002)]), closed=False), region="painted-joinery", solid=ext(zz - 0.001, zz + 0.001)))
    return out


VOLUME_DECISIONS = {
    50: [T("Body: outer frame 90 x 45 mm and inner frame 45 x 45 mm as extrusions of their rebated sections, two transoms rebated above and below, four lining boards 20 x 140 mm between the frames; eight casements of members 55 x 38 mm with a 10 x 13 mm glazing rebate, the two lower outer casements with a T-shaped glazing bar; nine panes of 3 mm glass as declared sheets in their rebates with 10 mm putty fillets, the upper bay of the outer casement a is empty and has lost its putty. The drip moulding survives on the outer casement a only.", "Körper: Außenrahmen 90 x 45 mm und Innenrahmen 45 x 45 mm als Extrusionen ihrer gefälzten Querschnitte, zwei oben und unten gefälzte Kämpfer, vier Futterbretter 20 x 140 mm zwischen den Rahmen; acht Flügel aus Hölzern 55 x 38 mm mit Kittfalz 10 x 13 mm, die beiden unteren Außenflügel mit T-förmiger Sprosse; neun Scheiben aus 3 mm Glas als erklärte Platten in ihren Fälzen mit 10-mm-Kittfasen, das obere Feld des Außenflügels a ist leer und hat seinen Kitt verloren. Der Wetterschenkel ist nur am Außenflügel a erhalten."),
         T("Fittings: two 14 mm hinge knuckles per lower casement on its turning axis, a 45 x 12 mm cover strip, a 12 mm espagnolette rod with a gear case 30 x 80 x 16 mm on each active casement, the lever with its knob on its own bone; four wall lugs 30 x 8 mm, the lower one on side a sawn off at 25 mm, the three others with a broken crust of lime mortar 22 mm thick. Rack: runners 60 x 60, legs 50 x 50 leaning 5 degrees to both sides, cross bars, ridge rail, two base ties; the wedges on their own bones. Thermal: every body solid is the surface of its region, the panes are the glass shell, two boxes of air inside the box are its core layer. Structure: frame, lining and casement members, the knuckles as joints, a tilt rod along the outer bottom edge. Turn buttons of the transom lights, keeps of the rods, screws and nails are below 7.5 mm and left out.", "Beschläge: je unterem Flügel zwei 14-mm-Bandrollen auf seiner Drehachse, eine Schlagleiste 45 x 12 mm, eine 12-mm-Baskülstange mit Getriebekasten 30 x 80 x 16 mm an jedem Gehflügel, der Hebel mit Knopf an eigenem Knochen; vier Bankeisen 30 x 8 mm, das untere der Seite a bei 25 mm abgesägt, die drei anderen mit einer abgebrochenen, 22 mm dicken Kruste aus Kalkmörtel. Bock: Kufen 60 x 60, Beine 50 x 50 mit 5 Grad Neigung nach beiden Seiten, Querriegel, Firstholm, zwei Fußstreben; die Keile an eigenen Knochen. Thermik: jeder Körper ist die Oberfläche seiner Region, die Scheiben sind die Glasschale, zwei Luftquader im Kasten ihre Kernschicht. Tragwerk: Rahmen-, Futter- und Flügelhölzer, die Bandrollen als Gelenke, ein Kippstab entlang der äußeren Unterkante. Vorreiber der Oberlichter, Schließkloben der Stangen, Schrauben und Nägel liegen unter 7,5 mm und entfallen.")],
    100: [T("Body: frame members are plain boxes up to their rebate edge (outer 75 x 45, inner 33 x 45 mm), the transoms 60 and 21 mm high, the lining boards stay 20 mm; each casement is one plate 38 mm thick with its openings (the outer lower ones with a 30 mm bar) and one 3 mm sheet, in the outer casement a only below the bar. Putty and hinge knuckles are below 15 mm and leave the body; the cover strip is 15 mm thick, the lever a block 20 x 15 mm without its knob, the lugs 15 mm thick.", "Körper: die Rahmenhölzer sind einfache Quader bis zu ihrer Falzkante (außen 75 x 45, innen 33 x 45 mm), die Kämpfer 60 und 21 mm hoch, die Futterbretter bleiben 20 mm; jeder Flügel ist eine 38 mm dicke Platte mit ihren Öffnungen (die unteren äußeren mit 30-mm-Sprosse) und einer 3-mm-Scheibe, im Außenflügel a nur unter der Sprosse. Kitt und Bandrollen liegen unter 15 mm und verlassen den Körper; die Schlagleiste ist 15 mm dick, der Hebel ein Block 20 x 15 mm ohne Knopf, die Bankeisen 15 mm dick."),
          T("Thermal: body solids by reference, four boxes of air between the panes of each bay. Structure: the same members, the hinges as 15 mm rods on the turning axes, the tilt rod.", "Thermik: Körper als Verweise, vier Luftquader zwischen den Scheiben jedes Felds. Tragwerk: dieselben Stäbe, die Bänder als 15-mm-Stäbe auf den Drehachsen, der Kippstab.")],
    200: [T("Body: the outer frame is one plate with its two openings (the lower one reaches 1.238 m, so that the top rails of the outer casements lie behind those of the inner ones and the inner transom, upright and leaning in the rack), the lining one ring widened from 20 to 30 mm, the inner frame one plate whose transom is widened from 21 to 30 mm; the four lower casements are plates with their sheets, the transom lights one plate and one sheet per layer; the lugs are 30 mm blocks, the sawn one 30 mm long; the drip is a 35 x 40 mm bar. Cover strips, rods and levers are below 30 mm and left out. Each trestle of the rack is one A-shaped plate with two openings.", "Körper: der Außenrahmen ist eine Platte mit ihren zwei Öffnungen (die untere reicht bis 1,238 m, damit die oberen Querschenkel der Außenflügel hinter denen der Innenflügel und dem inneren Kämpfer liegen, aufrecht wie geneigt im Bock), das Futter ein von 20 auf 30 mm verbreiterter Ring, der Innenrahmen eine Platte, deren Kämpfer von 21 auf 30 mm verbreitert ist; die vier unteren Flügel sind Platten mit ihren Scheiben, die Oberlichter je Ebene eine Platte und eine Scheibe; die Bankeisen sind 30-mm-Blöcke, das abgesägte 30 mm lang; der Wetterschenkel ist ein Stab 35 x 40 mm. Schlagleisten, Stangen und Hebel liegen unter 30 mm und entfallen. Jeder Bock ist eine A-förmige Platte mit zwei Öffnungen."),
          T("Thermal: body solids by reference, three boxes of air between the panes. Structure: frame and casement plates as members (the lining is cladding at this scale), 30 mm hinge rods, the tilt rod.", "Thermik: Körper als Verweise, drei Luftquader zwischen den Scheiben. Tragwerk: Rahmen- und Flügelplatten als Stäbe (das Futter ist in diesem Maßstab Bekleidung), 30-mm-Bandstäbe, der Kippstab.")],
    500: [T("Body, widened for print: frames and lining are one box ring 90 mm wide over the whole depth of 230 mm with its transom; each lower casement is a frame of 75 x 75 mm instead of 55 x 38 mm standing in the opening, with its sheet in the middle (the outer casement a glazed only below the height of the lost pane); the inner casements stand 20 mm proud of the box (18 mm in the original), so that an opened inner casement leaves a printable width of the opened outer one behind it; the transom lights are two sheets; the lugs are 90 x 75 x 75 mm blocks; legs, rail and ties of the rack are 75 instead of 50 mm.", "Körper, für den Druck verbreitert: Rahmen und Futter sind ein Kastenring von 90 mm Breite über die ganze Tiefe von 230 mm mit seinem Kämpfer; jeder untere Flügel ist ein Rahmen 75 x 75 mm statt 55 x 38 mm in der Öffnung mit seiner Scheibe in der Mitte (der Außenflügel a nur bis zur Höhe der verlorenen Scheibe verglast); die Innenflügel stehen 20 mm vor dem Kasten (im Original 18 mm), damit ein geöffneter Innenflügel hinter sich eine druckbare Breite des geöffneten Außenflügels lässt; die Oberlichter sind zwei Scheiben; die Bankeisen sind Blöcke 90 x 75 x 75 mm; Beine, Holm und Streben des Bocks messen 75 statt 50 mm."),
          T("Thermal: body solids by reference, three boxes of air between the sheets. Structure: box and casement frames as members, 75 mm hinge rods, the tilt rod. Minimal: a further merge would lose the two casement layers, the meeting stiles or the transom that identify a box window.", "Thermik: Körper als Verweise, drei Luftquader zwischen den Scheiben. Tragwerk: Kasten und Flügelrahmen als Stäbe, 75-mm-Bandstäbe, der Kippstab. Minimal: eine weitere Zusammenfassung verlöre die zwei Flügelebenen, die Mittelschenkel oder den Kämpfer, die ein Kastenfenster kenntlich machen.")],
}

REP_DECISIONS = {
    50: {
        "silhouette": T("Side elevation of the room side 1.10 x 1.80 m (22 x 36 mm on paper) leaning 5 degrees in the rack: inner frame, the inner casement pair with cover strip, espagnolette rod and lever, the two inner transom lights, the outer casements with their glazing bar seen through the glass, two lugs on each jamb. Front elevation: the 230 mm box edge-on with the lining board between the frames, the proud inner casement and the lever, against the A of the rack on its runner. Plan: the head of the box over runners, legs, ridge rail and ties.", "Seitenansicht der Raumseite 1,10 x 1,80 m (22 x 36 mm auf dem Papier) mit 5 Grad Neigung im Bock: Innenrahmen, das innere Flügelpaar mit Schlagleiste, Baskülstange und Hebel, die zwei inneren Oberlichter, die Außenflügel mit ihrer Sprosse durch das Glas gesehen, je zwei Bankeisen an den Seiten. Vorderansicht: der 230 mm tiefe Kasten von der Kante mit dem Futterbrett zwischen den Rahmen, dem vorstehenden Innenflügel und dem Hebel vor dem A des Bocks auf seiner Kufe. Draufsicht: das Kopfstück des Kastens über Kufen, Beinen, Firstholm und Streben."),
        "retained": T("The flakes where the paint has peeled on inner casements and inner frame, the crack with its branch in the pane of the inner casement b, the empty bay of the outer casement a with its two shards (no cell of its own: it is as light as the inner pane behind it and empty when the inner casement is open), the moulded sight edge of every inner casement, the hinge knuckles, the sawn edge of the short lug and the mortar crust on the three others; in the front elevation the mortar stains and the heads of the nails on the raw back of the lining, in the plan the mortar on the head board and the joints between frames and lining.", "Die Schuppen, wo die Farbe an Innenflügeln und Innenrahmen abgeblättert ist, der Sprung mit seinem Ast in der Scheibe des Innenflügels b, das leere Feld des Außenflügels a mit seinen zwei Scherben (keine eigene Zelle: es ist so hell wie die Innenscheibe dahinter und leer, wenn der Innenflügel offen steht), die profilierte Lichtkante jedes Innenflügels, die Bandrollen, die Sägekante des kurzen Bankeisens und die Mörtelkruste an den drei anderen; in der Vorderansicht die Mörtelflecken und die Köpfe der Nägel auf dem rohen Rücken des Futters, in der Draufsicht der Mörtel auf dem Kopfbrett und die Fugen zwischen Rahmen und Futter."),
        "merged": T("Each member is drawn as the rectangle of its section without the rebate step; the putty lies behind the members and is not drawn; the panes of both layers share one tone. In the front elevation the panes of the four casements turn with them, those of the inner pair, seen edge-on or at a grazing angle only, as the opaque edge of the sheet; the drip is its triangular section swept along the casement.", "Jedes Holz ist als Rechteck seines Querschnitts ohne den Falzabsatz gezeichnet; der Kitt liegt hinter den Hölzern und ist nicht gezeichnet; die Scheiben beider Ebenen teilen einen Tonwert. In der Vorderansicht drehen die Scheiben der vier Flügel mit ihnen, die des inneren Paars, nur von der Kante oder im Streiflicht gesehen, als undurchsichtige Kante der Platte; der Wetterschenkel ist sein dreieckiger Querschnitt, entlang des Flügels gezogen."),
        "omitted": T("Turn buttons of the transom lights, keeps of the espagnolette rods, screws, the nails of the glazing, the waviness of the glass.", "Vorreiber der Oberlichter, Schließkloben der Baskülstangen, Schrauben, die Stifte der Verglasung, die Welligkeit des Glases."),
        "thinElements": T("Open lines are 0.18 mm (sight edges, joints) and 0.1 mm (crack, shards); the lugs (30 mm, 0.6 mm on paper), hinge knuckles (14 mm, 0.28 mm), rod (12 mm, 0.24 mm) and lever (16 mm, 0.32 mm) are filled shapes at true size; paint flakes are filled patches of 20 to 30 mm, the ten nail heads on each lining board filled dots of 10 mm (0.2 mm).", "Offene Linien messen 0,18 mm (Lichtkanten, Fugen) und 0,1 mm (Sprung, Scherben); Bankeisen (30 mm, 0,6 mm auf dem Papier), Bandrollen (14 mm, 0,28 mm), Stange (12 mm, 0,24 mm) und Hebel (16 mm, 0,32 mm) sind gefüllte Formen in wahrer Größe; Farbschuppen sind gefüllte Flecken von 20 bis 30 mm, die zehn Nagelköpfe je Futterbrett gefüllte Punkte von 10 mm (0,2 mm)."),
        "hatching": T("No hatch: painted pine mid grey, glass light, iron dark.", "Keine Schraffur: gestrichene Kiefer mittelgrau, Glas hell, Eisen dunkel."),
        "styles": T("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm, glazing 0.13 mm; painted pine mid grey, the outer frame a little darker than the inner, iron dark, the rack darker than the timber, wedges warm grey.", "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm, Verglasung 0,13 mm; gestrichene Kiefer mittelgrau, der Außenrahmen etwas dunkler als der innere, Eisen dunkel, der Bock dunkler als das Holz, Keile warmgrau."),
        "overlays": T("Each thermal region has its own cells: glazing (the panes), joinery (frames, lining, casements), iron fittings (lugs and what the scale keeps of hinges, rods and levers), rack and wedges.", "Jede thermische Region hat eigene Zellen: Verglasung (die Scheiben), Holzwerk (Rahmen, Futter, Flügel), Eisenbeschläge (Bankeisen und was der Maßstab von Bändern, Stangen und Hebeln behält), Bock und Keile."),
    },
    100: {
        "silhouette": T("The same three views at 11 x 18 mm: each casement one frame with its opening, the frames as plain bands, the rack as at 1:50.", "Dieselben drei Ansichten mit 11 x 18 mm: jeder Flügel ein Rahmen mit seiner Öffnung, die Rahmen als einfache Bänder, der Bock wie bei 1:50."),
        "retained": T("The empty bay with its two shards, the crack as one line, the sight edge of the inner casements, cover strip, rod, gear case and lever, the four lugs with the short one, the drip, the joints of the lining.", "Das leere Feld mit seinen zwei Scherben, der Sprung als eine Linie, die Lichtkante der Innenflügel, Schlagleiste, Stange, Getriebekasten und Hebel, die vier Bankeisen mit dem kurzen, der Wetterschenkel, die Fugen des Futters."),
        "merged": T("Stiles and rails of a casement are one frame; the frame members end at their rebate edge. In the front elevation the panes of the casements turn with them, those of the inner pair as the opaque edge of the sheet.", "Aufrechte und waagerechte Schenkel eines Flügels sind ein Rahmen; die Rahmenhölzer enden an ihrer Falzkante. In der Vorderansicht drehen die Scheiben der Flügel mit ihnen, die des inneren Paars als undurchsichtige Kante der Platte."),
        "omitted": T("Paint flakes, hinge knuckles, the knob of the lever, mortar crust and stains.", "Farbschuppen, Bandrollen, der Knopf des Hebels, Mörtelkruste und -flecken."),
        "thinElements": T("Sight edges and joints are 0.13 mm lines, the crack 0.13 mm, the shards 0.1 mm; lugs (30 mm, 0.3 mm), rod (12 mm, 0.12 mm) and lever (20 mm, 0.2 mm) are filled shapes.", "Lichtkanten und Fugen sind 0,13-mm-Linien, der Sprung 0,13 mm, die Scherben 0,1 mm; Bankeisen (30 mm, 0,3 mm), Stange (12 mm, 0,12 mm) und Hebel (20 mm, 0,2 mm) sind gefüllte Formen."),
        "hatching": T("No hatch: painted pine mid grey, glass light, iron dark.", "Keine Schraffur: gestrichene Kiefer mittelgrau, Glas hell, Eisen dunkel."),
        "styles": T("Outline 0.25 mm, details 0.13 mm, glazing 0.1 mm; tones as at 1:50.", "Kontur 0,25 mm, Details 0,13 mm, Verglasung 0,1 mm; Tonwerte wie bei 1:50."),
        "overlays": T("Each thermal region has its own cells: glazing (the panes), joinery (frames, lining, casements), iron fittings (lugs and what the scale keeps of hinges, rods and levers), rack and wedges.", "Jede thermische Region hat eigene Zellen: Verglasung (die Scheiben), Holzwerk (Rahmen, Futter, Flügel), Eisenbeschläge (Bankeisen und was der Maßstab von Bändern, Stangen und Hebeln behält), Bock und Keile."),
    },
    200: {
        "silhouette": T("5.5 x 9 mm on paper: the box as three plates behind each other, the casements as frames, each trestle of the rack one A.", "5,5 x 9 mm auf dem Papier: der Kasten als drei Platten hintereinander, die Flügel als Rahmen, jeder Bock ein A."),
        "retained": T("Transom, meeting joint of the inner pair, the members of the outer casements with their glazing bar seen through the glass, the outer frame behind the inner one, the lugs, the joints of the lining.", "Kämpfer, Mittelfuge des inneren Paars, die durch das Glas gesehenen Schenkel der Außenflügel mit ihrer Sprosse, der Außenrahmen hinter dem inneren, die Bankeisen, die Fugen des Futters."),
        "merged": T("Each frame with its transom is one plate, the transom lights of a layer one plate, the lining one ring of 30 mm; in the side elevation the lining and the outer transom lights lie behind the inner layer in every pose and are not drawn, while outer frame and outer casements are drawn behind it and stand in the opening when the inner casements are open; the top rails of the outer casements lie behind those of the inner ones and the inner transom (they end at 1.238 and 1.23 m); in the plan the inner frame is drawn out to the face of the proud casements; the empty bay is only the shorter sheet of the outer casement a.", "Jeder Rahmen mit seinem Kämpfer ist eine Platte, die Oberlichter einer Ebene eine Platte, das Futter ein Ring von 30 mm; in der Seitenansicht liegen das Futter und die äußeren Oberlichter in jeder Pose hinter der inneren Ebene und sind nicht gezeichnet, Außenrahmen und Außenflügel dagegen sind dahinter gezeichnet und stehen in der Öffnung, wenn die Innenflügel offen sind; die oberen Querschenkel der Außenflügel liegen hinter denen der Innenflügel und dem inneren Kämpfer (sie enden bei 1,238 und 1,23 m); in der Draufsicht ist der Innenrahmen bis zur Fläche der vorstehenden Flügel gezeichnet; das leere Feld ist nur die kürzere Scheibe des Außenflügels a."),
        "omitted": T("Cover strips, espagnolette rods and levers, the crack, every surface mark.", "Schlagleisten, Baskülstangen und Hebel, der Sprung, jede Oberflächenspur."),
        "thinElements": T("The meeting joint and the lining joints are 0.1 mm lines; lugs are 30 mm blocks (0.15 mm), the lining ring 30 mm (0.15 mm).", "Mittelfuge und Futterfugen sind 0,1-mm-Linien; Bankeisen sind 30-mm-Blöcke (0,15 mm), der Futterring 30 mm (0,15 mm)."),
        "hatching": T("No hatch: painted pine mid grey, glass light, iron dark.", "Keine Schraffur: gestrichene Kiefer mittelgrau, Glas hell, Eisen dunkel."),
        "styles": T("Outline 0.18 mm, details 0.1 mm, glazing 0.1 mm; tones as at 1:50.", "Kontur 0,18 mm, Details 0,1 mm, Verglasung 0,1 mm; Tonwerte wie bei 1:50."),
        "overlays": T("Each thermal region has its own cells: glazing (the panes), joinery (frames, lining, casements), iron fittings (lugs and what the scale keeps of hinges, rods and levers), rack and wedges.", "Jede thermische Region hat eigene Zellen: Verglasung (die Scheiben), Holzwerk (Rahmen, Futter, Flügel), Eisenbeschläge (Bankeisen und was der Maßstab von Bändern, Stangen und Hebeln behält), Bock und Keile."),
    },
    500: {
        "silhouette": T("2.2 x 3.6 mm on paper: one box ring with its transom, four casement frames in two layers, glass, four lug blocks, the A of the rack; all members widened to 75 or 90 mm so that they print.", "2,2 x 3,6 mm auf dem Papier: ein Kastenring mit Kämpfer, vier Flügelrahmen in zwei Ebenen, Glas, vier Bankeisenblöcke, das A des Bocks; alle Hölzer auf 75 oder 90 mm verbreitert, damit sie drucken."),
        "retained": T("The division into two casements below a transom with glass above it, the box edge-on against the A of the rack, the lugs.", "Die Teilung in zwei Flügel unter einem Kämpfer mit Glas darüber, der Kasten von der Kante vor dem A des Bocks, die Bankeisen."),
        "merged": T("Outer frame, lining and inner frame are one ring; the transom lights are glass only.", "Außenrahmen, Futter und Innenrahmen sind ein Ring; die Oberlichter sind nur Glas."),
        "omitted": T("In the front elevation the wedges, ridge rail and base ties, which are hidden or below the print minimum; the outer casements stand behind the inner ones in the side elevation and the inner casements inside the box in the front elevation, and both show when they are opened; glazing bars, drip, fittings, every line inside the members.", "In der Vorderansicht die Keile, Firstholm und Fußstreben, die verdeckt sind oder unter dem Druckminimum liegen; die Außenflügel stehen in der Seitenansicht hinter den inneren und die Innenflügel in der Vorderansicht im Kasten, und beide zeigen sich, wenn sie geöffnet werden; Sprossen, Wetterschenkel, Beschläge, jede Linie innerhalb der Hölzer."),
        "thinElements": T("No open lines; the thinnest filled members are 75 mm (0.15 mm on paper, 0.075 mm at 1:1000).", "Keine offenen Linien; die dünnsten gefüllten Hölzer messen 75 mm (0,15 mm auf dem Papier, 0,075 mm bei 1:1000)."),
        "hatching": T("No hatch: painted pine mid grey, glass light, iron dark.", "Keine Schraffur: gestrichene Kiefer mittelgrau, Glas hell, Eisen dunkel."),
        "styles": T("Outline 0.13 mm, glazing 0.1 mm; tones as at 1:50.", "Kontur 0,13 mm, Verglasung 0,1 mm; Tonwerte wie bei 1:50."),
        "overlays": T("Each thermal region has its own cells: glazing (the panes), joinery (frames, lining, casements), iron fittings (lugs and what the scale keeps of hinges, rods and levers), rack and wedges.", "Jede thermische Region hat eigene Zellen: Verglasung (die Scheiben), Holzwerk (Rahmen, Futter, Flügel), Eisenbeschläge (Bankeisen und was der Maßstab von Bändern, Stangen und Hebeln behält), Bock und Keile."),
    },
}

RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
GEOMETRY = {
    50: lambda: {"elevation": elevation_50(), "front": front_50(), "plan": plan_50()},
    100: lambda: {"elevation": coarse_elevation(100), "front": coarse_front(100), "plan": coarse_plan(100)},
    200: lambda: {"elevation": coarse_elevation(200), "front": coarse_front(200), "plan": coarse_plan(200)},
    500: lambda: {"elevation": coarse_elevation(500), "front": coarse_front(500), "plan": coarse_plan(500)},
}


def representation(sc):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[sc]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": [], "geometry": GEOMETRY[sc](), "decisions": REP_DECISIONS[sc]}


def volume(sc):
    """🧊 The authored volume of one scale."""
    m = BODY[sc]
    air = [] if os.environ.get("NOCAV") else cavity(m, CAV[sc])
    return {"status": "authored", "denominator": sc, "body": m.solids, "thermal": refs(m, air), "structure": structure(sc, m), "decisions": VOLUME_DECISIONS[sc]}


def height_stored():
    """📏️ Height of the stored pose: the room-side top edge of the leaning box."""
    return HB + H * COS + D * SIN


def tags(ids, fresh):
    """🏷️ Tag objects: titles of existing ids from the shared table of the ticket, new ids with their handwritten titles."""
    with open(TAGS, encoding="utf-8") as handle:
        table = json.load(handle)
    return [{"id": i, "title": fresh[i] if i in fresh else table[i]} for i in ids]


NEW_TAGS = {
    "box-window": T("box window", "Kastenfenster"),
    "casement": T("casement", "Drehflügel"),
    "transom-light": T("transom light", "Oberlicht"),
    "espagnolette": T("espagnolette bolt", "Baskülverschluss"),
    "single-glazing": T("single glazing", "Einfachverglasung"),
    "putty": T("putty", "Kitt"),
    "peeling-paint": T("peeling paint", "abblätternde Farbe"),
}
PROVENANCE = {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": T("Typical Berlin box window of the Gründerzeit (about 1880 to 1910): two layers of single-glazed pine casements in one lined box, both opening inwards, a fixed transom with transom lights, espagnolette bolts on the active casements. Overall size, all section sizes, the box depth, the division, every fitting and every trace of use are authored estimates of the typical product; nothing is measured, no maker is meant. Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Typisches Berliner Kastenfenster der Gründerzeit (etwa 1880 bis 1910): zwei Ebenen einfach verglaster Kiefernflügel in einem gefütterten Kasten, beide nach innen öffnend, ein fester Kämpfer mit Oberlichtern, Baskülverschlüsse an den Gehflügeln. Gesamtgröße, alle Querschnitte, die Kastentiefe, die Teilung, jeder Beschlag und jede Gebrauchsspur sind Schätzwerte des typischen Erzeugnisses; nichts ist gemessen, kein Hersteller ist gemeint. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")}

ASSET = {
    "id": "reclaimed-box-window",
    "category": "components",
    "title": T("Reclaimed Box Window", "Gebrauchtes Kastenfenster"),
    "summary": T(f"A dismantled Gründerzeit box window of 1.10 x 1.80 m and 23 cm depth: an outer and an inner pine frame joined by lining boards, each with a pair of side-hung casements below a fixed transom and two transom lights above it, single glazing of 3 mm sheet glass in putty, espagnolette bolts with lever handles on the active casements, {MASS:.0f} kg, standing on two wedges and leaning 5 degrees in the A-frame rack of a component exchange. Its use shows in the white linseed oil paint peeling in flakes, one missing pane in an outer casement and one cracked pane in an inner one, the lost drip moulding of one outer casement, and the four wall lugs with mortar crust, one of them sawn off, by which the box is bedded again in a wall, casements opening into the room.", f"Ein ausgebautes Kastenfenster der Gründerzeit von 1,10 x 1,80 m und 23 cm Tiefe: ein äußerer und ein innerer Kiefernrahmen, durch Futterbretter verbunden, jeder mit einem Paar Drehflügel unter einem festen Kämpfer und zwei Oberlichtern darüber, Einfachverglasung aus 3 mm Fensterglas in Kitt, Baskülverschlüsse mit Hebelgriffen an den Gehflügeln, {MASS:.0f} kg, auf zwei Keilen stehend und mit 5 Grad Neigung in den A-Bock einer Bauteilbörse gelehnt. Sein Gebrauch zeigt sich an der in Schuppen abblätternden weißen Leinölfarbe, einer fehlenden Scheibe in einem Außenflügel und einer gesprungenen in einem Innenflügel, dem verlorenen Wetterschenkel eines Außenflügels und den vier Bankeisen mit Mörtelkruste, eines davon abgesägt, mit denen der Kasten wieder in eine Wand eingemörtelt wird, die Flügel in den Raum öffnend."),
    "tags": tags(["component", "reclaimed", "window", "box-window", "casement", "transom-light", "timber", "softwood", "pine", "glass", "single-glazing", "putty", "espagnolette", "peeling-paint", "gruenderzeit", "historic", "facade", "a-frame-rack"], NEW_TAGS),
    "provenance": PROVENANCE,
    "dimensions": {"heightM": r(height_stored(), 3), "widthM": r(W_ + 2 * LUG_L, 3), "depthM": r(RUN_Z1 - RUN_Z0, 3), "massKg": r(sum(MASS_OF.values()), 3)},
    "materials": MATERIALS,
    "rig": {"kind": "structural", "root": "rack", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {str(sc): representation(sc) for sc in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(sc): volume(sc) for sc in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

if __name__ == "__main__":
    with open(OUT, "w", encoding="utf-8") as handle:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    print(f"[DEBUG] wrote {OUT}")
    print(f"[DEBUG] mass {MASS:.2f} kg {MASS_OF}; by material { {k: round(v, 2) for k, v in BY.items()} }; com {[round(c, 4) for c in COM]}; hang {HANG:.3f} deg; height {height_stored():.3f} m")
    print(f"[DEBUG] section box A {SEC_AREA * 1e4:.2f} cm2 I {SEC_I * 1e8:.1f} cm4; leaf A {2 * A_LEAF * 1e4:.2f} cm2 I {I_LEAF * 1e8:.2f} cm4; glazed one side {GLAZED / 2:.3f} m2; U {U_BOX:.2f}")
    print(f"[DEBUG] solids { {sc: (len(v['body']), len(v['thermal']), len(v['structure'])) for sc, v in ((sc, ASSET['volumes'][str(sc)]) for sc in (50, 100, 200, 500))} }")
