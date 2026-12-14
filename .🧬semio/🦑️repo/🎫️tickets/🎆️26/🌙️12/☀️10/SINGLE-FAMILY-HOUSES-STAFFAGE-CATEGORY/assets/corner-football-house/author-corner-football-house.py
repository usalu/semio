#!/usr/bin/env python3
"""🏟️ Authors the staffage asset `corner-football-house` (Corner House with Football Roof): states every hand-chosen number of the house as a named parameter, builds the solids of the four scales, cuts the architectural drawing set from them and writes the asset document next to this script.

Run: python3 author-corner-football-house.py   (writes 🔣️.json and 🗑️generated/probe.json)

Frame: world x ahead (south, towards the street), y up, z left (east); plan x to the right, z up the page; north is -x.
"""
import json
import math
import os
import sys

# ───────────────────────────── parameters (metres) ─────────────────────────────
ANGLE = 75.0
K = 1.0 / math.tan(math.radians(ANGLE))
SIN = math.sin(math.radians(ANGLE))
HALF = 7.6
WALL = 0.40
T_CLAD, T_INS, T_CONC = 0.04, 0.16, 0.20
PANE_T, PANE_AT = 0.048, 0.10
Y_DATUM = -3.0
Y_SOIL_TOP = -0.30
Y_FOUND = -1.0
Y_GF = 0.15
Y_GF_CEIL = 2.95
Y_SOFFIT = 2.75
Y_US = 3.40
Y_US_CEIL = 6.20
Y_ROOF_SLAB = 6.50
Y_ROOF_INS = 6.70
Y_ROOF = 6.75
Y_PARAPET = 7.85
COPING_T = 0.02
Y_NOSE_RAIL = 7.92
Y_FENCE = 10.75
Y_ANNEX_ROOF = 3.40
Y_ANNEX_PARAPET = 3.70
US_LEN = 28.4
CANT = 8.0
X_GF_FRONT = US_LEN - CANT
X_GF_REAR = 3.0
X_GLASS = 25.2
ANNEX_Z = 11.6
ANNEX_X0 = 9.6
PITCH = (1.6, 21.6, -6.0, 6.0)
FENCE_X = (0.2, 22.8)
RIBS = 7
PIPE_R = 0.05715
SPIRAL_C = (26.05, -5.6)
SPIRAL_R = 1.1
SPIRAL_OPEN_R = 1.2
SPIRAL_RISERS = 20
SPIRAL_STEP_DEG = 22.0
SPIRAL_START_DEG = 72.0
STAIR_X0, STAIR_RISERS, STAIR_GOING = 6.0, 19, 0.29
STAIR_Z = (-1.225, -0.125)
SWING = (22.0, 3.5)
SWING_ROPE = 2.25
POOL_O = (4.3, 8.7, 8.8, 11.6)
POOL_W = (4.5, 8.5, 9.0, 11.4)
POOL_FLOOR, POOL_DEPTH, POOL_LEVEL = -1.65, -1.45, -0.10
TERRACE = (3.0, 9.6, 7.6, 12.6)
SITE_X0, SITE_Z0, SITE_Z1 = -9.0, -17.1, 19.6
KERB_Z = -13.6
KERB_X = 34.4
STREET_W = 3.5
KERB_W = 0.15
STREET_DROP = 0.12
SLIDE = (3.9, 8.9)
SEC_A, SEC_B, SEC_C = -0.8, 9.0, 26.05
FOOTING = 3.0


def xg(z):
    return X_GF_FRONT - (z + HALF) * K


def xn(z):
    return US_LEN - (z + HALF) * K


def xa(z):
    return X_GLASS - (z + HALF) * K


def xk(z):
    return KERB_X - (z + HALF) * K


def xo(z):
    return KERB_X + STREET_W / SIN - (z + HALF) * K


SK = WALL / SIN
X_ANNEX1 = xg(HALF)
GF = [(X_GF_REAR, -HALF), (X_GF_FRONT, -HALF), (X_ANNEX1, HALF), (X_ANNEX1, ANNEX_Z), (ANNEX_X0, ANNEX_Z), (ANNEX_X0, HALF), (X_GF_REAR, HALF)]
US = [(0.0, -HALF), (US_LEN, -HALF), (xn(HALF), HALF), (0.0, HALF)]
SITE = [(SITE_X0, SITE_Z0), (xo(SITE_Z0), SITE_Z0), (xo(SITE_Z1), SITE_Z1), (SITE_X0, SITE_Z1)]

# ───────────────────────────── geometry helpers ─────────────────────────────


def R(v):
    return round(v + 0.0, 4)


def area(poly):
    return 0.5 * sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))


def rect(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def circle(cx, cz, r, n=24, a0=0.0):
    return [(cx + r * math.cos(math.radians(a0) + 2 * math.pi * i / n), cz + r * math.sin(math.radians(a0) + 2 * math.pi * i / n)) for i in range(n)]


def isect(p, d, q, e):
    den = d[0] * e[1] - d[1] * e[0]
    t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den
    return (p[0] + d[0] * t, p[1] + d[1] * t)


def scan(poly, c, axis):
    """Sorted crossings of the polygon boundary with the line coordinate[axis] = c, as values of the other coordinate."""
    out = []
    n = len(poly)
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        ca, cb = a[axis], b[axis]
        if (ca <= c < cb) or (cb <= c < ca):
            t = (c - ca) / (cb - ca)
            out.append(a[1 - axis] + t * (b[1 - axis] - a[1 - axis]))
    return sorted(out)


def spans(poly, holes, c, axis):
    xs = scan(poly, c, axis)
    segs = [(xs[i], xs[i + 1]) for i in range(0, len(xs) - 1, 2)]
    for h in holes:
        hs = scan(h, c, axis)
        for i in range(0, len(hs) - 1, 2):
            a, b = hs[i], hs[i + 1]
            nxt = []
            for s0, s1 in segs:
                if b <= s0 or a >= s1:
                    nxt.append((s0, s1))
                else:
                    if a > s0:
                        nxt.append((s0, a))
                    if b < s1:
                        nxt.append((b, s1))
            segs = nxt
    return [(a, b) for a, b in segs if b - a > 1e-6]


class Edge:
    """One edge of a counter-clockwise outline (plan x, z): stations are world coordinates along the edge (x for an edge along x, z otherwise), t is the inward offset."""

    def __init__(self, p0, p1):
        self.p0, self.p1 = p0, p1
        dx, dz = p1[0] - p0[0], p1[1] - p0[1]
        self.L = math.hypot(dx, dz)
        self.d = (dx / self.L, dz / self.L)
        self.n = (-self.d[1], self.d[0])
        self.axis = "x" if abs(dz) < 1e-9 else "z" if abs(dx) < 1e-9 else "skew"
        self.k = 0 if self.axis == "x" else 1
        self.sign = 1 if (p1[self.k] - p0[self.k]) > 0 else -1

    def pt(self, w, t):
        if self.axis == "x":
            return (w, self.p0[1] + self.n[1] * t)
        if self.axis == "z":
            return (self.p0[0] + self.n[0] * t, w)
        return (self.p0[0] + (w - self.p0[1]) * self.d[0] / self.d[1] + t / self.n[0], w)

    def w0(self, c):
        return self.p0[self.k] + self.sign * c

    def w1(self, c):
        return self.p1[self.k] - self.sign * c

    def line(self, t):
        return ((self.p0[0] + self.n[0] * t, self.p0[1] + self.n[1] * t), self.d)


# ───────────────────────────── element model ─────────────────────────────
BONES = {
    "site": (0.0, 0.0, 0.0, 0),
    "house": (X_GF_REAR, 4.85, 0.0, 0),
    "pool-water": (POOL_W[0], POOL_LEVEL, POOL_W[2], 0),
    "sliding-door": (SLIDE[0], Y_GF, HALF - 0.16, 0),
    "swing-seat": (SWING[0], Y_SOFFIT, SWING[1], -90),
}


class El(dict):
    __getattr__ = dict.get


def vp(id, poly, y0, y1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="vp", poly=[tuple(p) for p in poly], holes=[list(h) for h in (holes or [])], y0=y0, y1=y1, mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def xw(id, prof, z0, z1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="xw", poly=[tuple(p) for p in prof], holes=[list(h) for h in (holes or [])], z0=min(z0, z1), z1=max(z0, z1), mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def zw(id, prof, x0, x1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="zw", poly=[tuple(p) for p in prof], holes=[list(h) for h in (holes or [])], x0=min(x0, x1), x1=max(x0, x1), mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def pipe(id, pts, r, mat, tone=0.45, **kw):
    return El(id=id, kind="pipe", pts=[tuple(p) for p in pts], r=r, mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def copies(e):
    """World-space copies of an element (its repeat expanded)."""
    n, (dx, dy, dz) = e.rep or (1, (0, 0, 0))
    out = []
    for i in range(n):
        c = El(e)
        c["rep"] = None
        c["id"] = e.id if n == 1 else f"{e.id}-{i + 1}"
        ox, oy, oz = dx * i, dy * i, dz * i
        if e.kind == "vp":
            c["poly"] = [(x + ox, z + oz) for x, z in e.poly]
            c["holes"] = [[(x + ox, z + oz) for x, z in h] for h in e.holes]
            c["y0"], c["y1"] = e.y0 + oy, e.y1 + oy
        elif e.kind == "xw":
            c["poly"] = [(x + ox, y + oy) for x, y in e.poly]
            c["holes"] = [[(x + ox, y + oy) for x, y in h] for h in e.holes]
            c["z0"], c["z1"] = e.z0 + oz, e.z1 + oz
        elif e.kind == "zw":
            c["poly"] = [(z + oz, y + oy) for z, y in e.poly]
            c["holes"] = [[(z + oz, y + oy) for z, y in h] for h in e.holes]
            c["x0"], c["x1"] = e.x0 + ox, e.x1 + ox
        else:
            c["pts"] = [(x + ox, y + oy, z + oz) for x, y, z in e.pts]
        out.append(c)
    return out


def bbox(e):
    """(x0, x1, y0, y1, z0, z1) of one copy."""
    if e.kind == "vp":
        xs, zs = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (min(xs), max(xs), e.y0, e.y1, min(zs), max(zs))
    if e.kind == "xw":
        xs, ys = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (min(xs), max(xs), min(ys), max(ys), e.z0, e.z1)
    if e.kind == "zw":
        zs, ys = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (e.x0, e.x1, min(ys), max(ys), min(zs), max(zs))
    xs, ys, zs = [p[0] for p in e.pts], [p[1] for p in e.pts], [p[2] for p in e.pts]
    return (min(xs) - e.r, max(xs) + e.r, min(ys) - e.r, max(ys) + e.r, min(zs) - e.r, max(zs) + e.r)


def volume(e):
    n = (e.rep or (1, 0))[0]
    if e.kind == "pipe":
        return n * math.pi * e.r * e.r * sum(math.dist(e.pts[i], e.pts[i + 1]) for i in range(len(e.pts) - 1))
    a = abs(area(e.poly)) - sum(abs(area(h)) for h in e.holes)
    t = (e.y1 - e.y0) if e.kind == "vp" else (e.z1 - e.z0) if e.kind == "xw" else (e.x1 - e.x0)
    return n * a * t


def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that no stretch of the tube is wrung to a waist where the centre line passes the bone axis."""
    out, x = [], None
    for k in range(len(pts)):
        a, b = pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)]
        L = math.dist(a, b)
        t = [(b[i] - a[i]) / L for i in range(3)]
        if x is None:
            x = [1 - t[0] * t[0], -t[1] * t[0], -t[2] * t[0]]
            if math.hypot(*x) < 1e-6:
                x = [-t[0] * t[2], -t[1] * t[2], 1 - t[2] * t[2]]
        d = sum(x[i] * t[i] for i in range(3))
        x = [x[i] - d * t[i] for i in range(3)]
        L = math.hypot(*x)
        x = [v / L for v in x]
        y = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]]
        m = [[x[0], y[0], t[0]], [x[1], y[1], t[1]], [x[2], y[2], t[2]]]
        tr = m[0][0] + m[1][1] + m[2][2]
        if tr > 0:
            q = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1], 1 + tr]
        elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
            q = [1 + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0], m[2][1] - m[1][2]]
        elif m[1][1] > m[2][2]:
            q = [m[0][1] + m[1][0], 1 + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1], m[0][2] - m[2][0]]
        else:
            q = [m[0][2] + m[2][0], m[1][2] + m[2][1], 1 + m[2][2] - m[0][0] - m[1][1], m[1][0] - m[0][1]]
        L = math.sqrt(sum(v * v for v in q))
        out.append([round(v / L + 0.0, 6) for v in q])
    return out


def solid(e):
    """The volume solid of an element in the frame of its bone."""
    ox, oy, oz, ang = BONES[e.bone]
    s = {"id": e.id, "bone": e.bone, "material": e.mat, "role": e.role, "tone": e.tone}
    for flag in ("slender", "sheet", "texture", "envelope"):
        if e.get(flag):
            s[flag] = True
    if e.faces:
        s["sectionFaces"] = e.faces
    P2 = lambda pts: [[R(a), R(b)] for a, b in pts]
    if e.kind == "vp":
        if ang == -90:
            s.update(kind="extrude", plane="yz", profile=P2([(x - ox, z - oz) for x, z in e.poly]), **{"from": R(-(e.y1 - oy)), "to": R(-(e.y0 - oy))})
            hs = [P2([(x - ox, z - oz) for x, z in h]) for h in e.holes]
        else:
            s.update(kind="extrude", plane="zx", profile=P2([(z - oz, x - ox) for x, z in e.poly]), **{"from": R(e.y0 - oy), "to": R(e.y1 - oy)})
            hs = [P2([(z - oz, x - ox) for x, z in h]) for h in e.holes]
    elif e.kind == "xw":
        s.update(kind="extrude", plane="xy", profile=P2([(x - ox, y - oy) for x, y in e.poly]), **{"from": R(e.z0 - oz), "to": R(e.z1 - oz)})
        hs = [P2([(x - ox, y - oy) for x, y in h]) for h in e.holes]
    elif e.kind == "zw":
        s.update(kind="extrude", plane="yz", profile=P2([(y - oy, z - oz) for z, y in e.poly]), **{"from": R(e.x0 - ox), "to": R(e.x1 - ox)})
        hs = [P2([(y - oy, z - oz) for z, y in h]) for h in e.holes]
    else:
        loc = (lambda x, y, z: [R(-(y - oy)), R(x - ox), R(z - oz)]) if ang == -90 else (lambda x, y, z: [R(x - ox), R(y - oy), R(z - oz)])
        at = [loc(*p) for p in e.pts]
        s.update(kind="loft", sections=[{"at": a, "rx": e.r, "ry": e.r, "rotation": q} for a, q in zip(at, untwisted(at))], capStart=True, capEnd=True)
        hs = []
    if hs:
        s["holes"] = hs
    if e.rep:
        n, (dx, dy, dz) = e.rep
        s["repeat"] = {"count": n, "translation": [R(dx), R(dy), R(dz)]}
    return s


# ───────────────────────────── builders ─────────────────────────────
LAYERS = {
    50: [("render", "render", 0.0, T_CLAD, 0.88, "render"), ("insulation", "insulation", T_CLAD, T_CLAD + T_INS, 0.95, "insulation"), ("concrete", "concrete", T_CLAD + T_INS, WALL, 0.62, "concrete")],
    100: [("insulation", "insulation", 0.0, T_CLAD + T_INS, 0.9, None), ("concrete", "concrete", T_CLAD + T_INS, WALL, 0.62, False)],
    200: [("wall", "render", 0.0, WALL, 0.86, None)],
    500: [("wall", "render", 0.0, WALL, 0.86, None)],
}


def notched(a0, a1, y0, y1, doors):
    pts = [(a0, y0)]
    for a, b, top in sorted(doors):
        pts += [(a, y0), (a, top), (b, top), (b, y0)]
    return pts + [(a1, y0), (a1, y1), (a0, y1)]


def ring(els, facades, prefix, poly, specs, sc, cut=0.6, pane_at=PANE_AT):
    """Layered outer walls along a counter-clockwise outline: one extrusion with holes per layer on an axis-parallel edge, cells between z stations on a skew edge, mitred corner blocks, and one pane, leaf or repeat of panes per opening."""
    n = len(poly)
    edges = [Edge(poly[i], poly[(i + 1) % n]) for i in range(n)]
    layers = LAYERS[sc]
    for i, e in enumerate(edges):
        sp = specs[i]
        if sp.get("skip"):
            continue
        name, y0, y1, region = sp["name"], sp["y0"], sp["y1"], sp["region"]
        ops = []
        for op in sp.get("ops", []):
            a, b, ya, yb, kind = op[:5]
            cnt, pitch = (op[5], op[6]) if len(op) > 5 else (1, 0.0)
            glazed = op[7] if len(op) > 7 else cnt
            for j in range(cnt):
                ops.append((a + j * pitch, b + j * pitch, ya, yb, kind if j < glazed else "open"))
            if kind in ("win", "gdoor") and glazed > 0:
                q = [e.pt(a, pane_at), e.pt(b, pane_at), e.pt(b, pane_at + PANE_T), e.pt(a, pane_at + PANE_T)]
                pid = f"{prefix}-{name}-{sp.get('pane', 'pane')}"
                els.append(vp(f"{pid}-{len([x for x in els if x.id.startswith(pid)]) + 1}", q, ya, yb, "glass", 0.25, role="glazing", th=("glazing", None), wall=region, fac=True, rep=(glazed, (pitch, 0, 0)) if glazed > 1 else None))
            elif kind == "door":
                q = [e.pt(a, pane_at), e.pt(b, pane_at), e.pt(b, pane_at + 0.05), e.pt(a, pane_at + 0.05)]
                els.append(vp(f"{prefix}-{name}-door", q, ya, yb, "timber", 0.5, th=(region, layers[0][5]), fac=True, leaf=("skew", a, b, 0)))
        wa, wb = e.w0(0.0 if specs[(i - 1) % n].get("skip") and False else cut), e.w1(cut)
        lo, hi = min(wa, wb), max(wa, wb)
        for lname, mat, ta, tb, tone, tl in layers:
            lid = f"{prefix}-{name}-{lname}"
            th = None if tl is False else (region, tl)
            if e.axis == "skew":
                st = sorted(set([lo, hi] + [v for o in ops for v in o[:2]]))
                for c in range(len(st) - 1):
                    za, zb = st[c], st[c + 1]
                    q = [e.pt(za, ta), e.pt(zb, ta), e.pt(zb, tb), e.pt(za, tb)]
                    op = next((o for o in ops if o[0] <= za + 1e-9 and o[1] >= zb - 1e-9), None)
                    if op is None:
                        els.append(vp(f"{lid}-{c + 1}", q, y0, y1, mat, tone, th=th, fac=True))
                    else:
                        if op[2] > y0 + 1e-9:
                            els.append(vp(f"{lid}-{c + 1}-sill", q, y0, op[2], mat, tone, th=th, fac=True))
                        if op[3] < y1 - 1e-9:
                            els.append(vp(f"{lid}-{c + 1}-head", q, op[3], y1, mat, tone, th=th, fac=True))
            else:
                holes = [[(a, ya), (b, ya), (b, yb), (a, yb)] for a, b, ya, yb, _ in ops]
                prof = [(lo, y0), (hi, y0), (hi, y1), (lo, y1)]
                if e.axis == "x":
                    els.append(xw(lid, prof, e.p0[1] + e.n[1] * ta, e.p0[1] + e.n[1] * tb, mat, tone, holes=holes, th=th, fac=True))
                else:
                    els.append(zw(lid, prof, e.p0[0] + e.n[0] * ta, e.p0[0] + e.n[0] * tb, mat, tone, holes=holes, th=th, fac=True))
        facades.append(dict(id=f"{prefix}-{name}", p0=e.p0, p1=e.p1, y0=y0, y1=y1, ops=ops, region=region, nout=(-e.n[0], -e.n[1]), edge=e))
    for i in range(n):
        prev, cur = edges[i - 1], edges[i]
        sp, sc_ = specs[(i - 1) % n], specs[i]
        if sp.get("skip") and sc_.get("skip"):
            continue
        for lname, mat, ta, tb, tone, tl in layers:
            if sc_.get("skip"):
                X = [isect(*prev.line(t), *cur.line(0.0)) for t in (ta, tb)]
                q = [prev.pt(prev.w1(cut), ta), X[0], X[1], prev.pt(prev.w1(cut), tb)]
                y0, y1, region = sp["y0"], sp["y1"], sp["region"]
            elif sp.get("skip"):
                X = [isect(*cur.line(t), *prev.line(0.0)) for t in (ta, tb)]
                q = [X[0], cur.pt(cur.w0(cut), ta), cur.pt(cur.w0(cut), tb), X[1]]
                y0, y1, region = sc_["y0"], sc_["y1"], sc_["region"]
            else:
                V = [isect(*prev.line(t), *cur.line(t)) for t in (ta, tb)]
                q = [prev.pt(prev.w1(cut), ta), V[0], cur.pt(cur.w0(cut), ta), cur.pt(cur.w0(cut), tb), V[1], prev.pt(prev.w1(cut), tb)]
                y0, y1, region = min(sp["y0"], sc_["y0"]), max(sp["y1"], sc_["y1"]), sp["region"]
            els.append(vp(f"{prefix}-corner-{i + 1}-{lname}", q, y0, y1, mat, tone, th=None if tl is False else (region, tl), fac=True))
    return edges


def offset(poly, t):
    n = len(poly)
    edges = [Edge(poly[i], poly[(i + 1) % n]) for i in range(n)]
    return [isect(*edges[i - 1].line(t), *edges[i].line(t)) for i in range(n)]


def iwx(els, id, x0, x1, z0, z1, y0, y1, doors=(), sc=50, mat="concrete", tone=0.75):
    els.append(xw(id, notched(x0, x1, y0, y1, doors), z0, z1, mat, tone, interior=True))
    if sc <= 100:
        zc = (z0 + z1) / 2
        for k, (a, b, top) in enumerate(doors):
            if b - a < 1.2:
                els.append(vp(f"{id}-leaf-{k + 1}", rect(a, b, zc - 0.02, zc + 0.02), y0, top, "timber", 0.55, interior=True, leaf=("x", a, b, zc), skipsolid=sc == 100))


def iwz(els, id, z0, z1, x0, x1, y0, y1, doors=(), sc=50, mat="concrete", tone=0.75):
    els.append(zw(id, notched(z0, z1, y0, y1, doors), x0, x1, mat, tone, interior=True))
    if sc <= 100:
        xc = (x0 + x1) / 2
        for k, (a, b, top) in enumerate(doors):
            if b - a < 1.2:
                els.append(vp(f"{id}-leaf-{k + 1}", rect(xc - 0.02, xc + 0.02, a, b), y0, top, "timber", 0.55, interior=True, leaf=("z", a, b, xc), skipsolid=sc == 100))


def arch(n, a=HALF - 0.2, b=Y_FENCE - PIPE_R - Y_PARAPET, p=2.5):
    pts = []
    for i in range(n + 1):
        t = math.pi * i / n
        c, s = math.cos(t), math.sin(t)
        pts.append((-a * math.copysign(abs(c) ** (2 / p), c), Y_PARAPET + b * abs(s) ** (2 / p)))
    return pts


def terrain(els, sc):
    g = dict(bone="site", role="ground")
    side = ["-u", "+u", "-w", "+w", "-v"]
    kw = KERB_W if sc < 500 else 2 * KERB_W
    kin = lambda z: xk(z) - kw / SIN
    zk = KERB_Z + kw
    els.append(vp("terrain-subsoil", SITE, Y_DATUM, POOL_FLOOR, "soil", 0.55, th=("terrain", None), faces=side, **g))
    els.append(vp("terrain-soil", SITE, POOL_FLOOR, Y_SOIL_TOP, "soil", 0.58, holes=[rect(*POOL_O)], th=("terrain", None), faces=side, **g))
    street = [(SITE_X0, SITE_Z0), (xo(SITE_Z0), SITE_Z0), (xo(SITE_Z1), SITE_Z1), (xk(SITE_Z1), SITE_Z1), (xk(KERB_Z), KERB_Z), (SITE_X0, KERB_Z)]
    els.append(vp("terrain-street", street, Y_SOIL_TOP, -(STREET_DROP if sc < 500 else 0.15), "paving", 0.45, th=("terrain", None), **g))
    kerb = [(SITE_X0, KERB_Z), (xk(KERB_Z), KERB_Z), (xk(SITE_Z1), SITE_Z1), (kin(SITE_Z1), SITE_Z1), (kin(zk), zk), (SITE_X0, zk)]
    els.append(vp("terrain-kerb", kerb, Y_SOIL_TOP, 0.0, "paving", 0.8, th=("terrain", None), **g))
    lawn = {
        "west": [(SITE_X0, zk), (kin(zk), zk), (kin(-HALF), -HALF), (SITE_X0, -HALF)],
        "north": rect(SITE_X0, X_GF_REAR, -HALF, HALF),
        "east": [(SITE_X0, HALF), (TERRACE[0], HALF), (TERRACE[0], TERRACE[3]), (TERRACE[1], TERRACE[3]), (TERRACE[1], ANNEX_Z), (X_ANNEX1, ANNEX_Z), (X_ANNEX1, HALF), (kin(HALF), HALF), (kin(SITE_Z1), SITE_Z1), (SITE_X0, SITE_Z1)],
        "front": [(xg(2.0), 2.0), (kin(2.0), 2.0), (kin(HALF), HALF), (xg(HALF), HALF)],
    }
    for k, poly in lawn.items():
        els.append(vp(f"terrain-lawn-{k}", poly, Y_SOIL_TOP, 0.0, "lawn", 0.82, th=("terrain", None), **g))
    els.append(vp("terrain-forecourt", [(xg(-HALF), -HALF), (kin(-HALF), -HALF), (kin(2.0), 2.0), (xg(2.0), 2.0)], Y_SOIL_TOP, 0.0, "gravel", 0.7, th=("terrain", None), **g))
    els.append(vp("terrain-pool-terrace", rect(*TERRACE), Y_SOIL_TOP, 0.0, "paving", 0.76, holes=[rect(*POOL_O)], th=("terrain", None), **g))
    top = -0.05 if sc <= 100 else 0.0
    els.append(vp("pool-floor", rect(*POOL_O), POOL_FLOOR, POOL_DEPTH, "concrete", 0.6, bone="site"))
    els.append(vp("pool-shell", rect(*POOL_O), POOL_DEPTH, top, "concrete", 0.6, holes=[rect(*POOL_W)], bone="site"))
    if sc <= 100:
        els.append(vp("pool-coping", rect(*POOL_O), top, 0.0, "paving", 0.9, holes=[rect(*POOL_W)], bone="site"))
        rise = (POOL_LEVEL + 0.1 - POOL_DEPTH) / 4
        for k in range(3):
            els.append(vp(f"pool-step-{k + 1}", rect(POOL_W[0], POOL_W[0] + 0.3 * (3 - k), POOL_W[2], POOL_W[2] + 1.0), POOL_DEPTH + rise * k, POOL_DEPTH + rise * (k + 1), "concrete", 0.65, bone="site"))
    els.append(vp("pool-water", rect(*POOL_W), POOL_DEPTH, POOL_LEVEL, "water", 0.35, bone="pool-water", role="ground", th=("pool-water", None)))


THERMAL_MERGED = {50: (), 100: (), 200: ("terrain-kerb",), 500: ("terrain-kerb", "terrain-pool-terrace")}
TERRAIN_IDS = ["terrain-subsoil", "terrain-soil", "terrain-street", "terrain-kerb", "terrain-lawn-west", "terrain-lawn-north", "terrain-lawn-east", "terrain-lawn-front", "terrain-forecourt", "terrain-pool-terrace"]
TINY = dict(x0=1.6, pitch=1.2, rows=((4.4, 4.8), (5.3, 5.7)))


def gf_specs():
    r = dict(y0=Y_SOIL_TOP, y1=Y_GF_CEIL)
    a = dict(y0=Y_SOIL_TOP, y1=Y_ANNEX_PARAPET)
    return [
        dict(name="west", region="wall-west", ops=[(4.3, 6.7, 1.05, 2.45, "win"), (8.35, 9.15, 1.75, 2.35, "win"), (14.35, 16.75, 1.05, 2.45, "win")], **r),
        dict(name="south", region="wall-south", ops=[(-1.95, -0.85, Y_GF, 2.35, "door"), (-0.7, -0.3, Y_GF, 2.35, "win"), (1.2, 6.2, Y_GF, 2.55, "win")], **r),
        dict(name="annex-south", region="wall-south", ops=[(8.8, 10.0, 1.05, 2.45, "win")], **a),
        dict(name="annex-east", region="wall-east", ops=[(11.8, 14.8, 1.95, 2.55, "win")], **a),
        dict(name="annex-north", region="wall-north", ops=[(8.4, 9.4, 1.05, 2.45, "win"), (9.7, 10.7, Y_GF, 2.35, "gdoor")], **a),
        dict(name="east", region="wall-east", ops=[(SLIDE[0], SLIDE[1], Y_GF, 2.55, "slide")], **r),
        dict(name="north", region="wall-north", ops=[(-6.3, -4.3, 1.05, 2.45, "win"), (-2.4, -1.4, Y_GF, 2.35, "win"), (1.2, 6.2, Y_GF, 2.55, "win")], **r),
    ]


def us_specs():
    r = dict(y0=Y_SOFFIT, y1=Y_PARAPET)
    t = TINY
    west = [(t["x0"], t["x0"] + 0.4, ya, yb, "win", 22, t["pitch"], 20) for ya, yb in t["rows"]]
    east = [(t["x0"], t["x0"] + 0.4, ya, yb, "win", 16, t["pitch"], 16) for ya, yb in t["rows"]] + [(22.0, 22.4, ya, yb, "open", 2, t["pitch"], 0) for ya, yb in t["rows"]]
    return [
        dict(name="west", region="wall-west", ops=west, pane="tiny-window", **r),
        dict(name="nose", region="wall-south", skip=True, **r),
        dict(name="east", region="wall-east", ops=east, pane="tiny-window", **r),
        dict(name="north", region="wall-north", ops=[(-6.6, -3.3, Y_US, 6.0, "win"), (-2.2, -0.5, Y_US, 6.0, "win"), (1.2, 6.2, Y_US, 6.0, "win")], **r),
    ]


LEAVES = {}


def build(sc):
    """Every solid of the house and its site at one scale, with the facades of the outer walls."""
    els, fac = [], []
    fine, mid = sc == 50, sc <= 100
    terrain(els, sc)
    H = dict(interior=True)
    # ground floor
    ring(els, fac, "gf", GF, gf_specs(), sc, pane_at=PANE_AT if sc < 500 else 0.15)
    gin = offset(GF, WALL)
    els.append(vp("foundation", GF, Y_FOUND, Y_SOIL_TOP, "concrete", 0.55, holes=[offset(GF, 0.7 if sc < 500 else 1.0)], **H))
    els.append(vp("footing-north", rect(X_GF_REAR + 0.35 - FOOTING / 2, X_GF_REAR + 0.35 + FOOTING / 2, -HALF, HALF), Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **H))
    els.append(vp("footing-south", [(xg(-HALF) - 0.35 - FOOTING / 2, -HALF), (xg(-HALF) - 0.35 + FOOTING / 2, -HALF), (xg(HALF) - 0.35 + FOOTING / 2, HALF), (xg(HALF) - 0.35 - FOOTING / 2, HALF)], Y_FOUND, Y_FOUND + 0.5, "concrete", 0.55, **H))
    if fine:
        els.append(vp("gf-slab", gin, Y_SOIL_TOP, -0.02, "concrete", 0.6, **H))
        els.append(vp("gf-floor", gin, -0.02, Y_GF, "screed", 0.85, **H))
    else:
        els.append(vp("gf-slab", gin, Y_SOIL_TOP, Y_GF, "concrete", 0.6, **H))
    # sliding glazing of the living room: fixed leaf and sliding leaf in two tracks
    zs = HALF - 0.16
    mid_x = (SLIDE[0] + SLIDE[1]) / 2
    els.append(vp("gf-east-pane-fixed", rect(mid_x - 0.05, SLIDE[1], zs - 0.06, zs), Y_GF, 2.55, "glass", 0.25, role="glazing", th=("glazing", None), wall="wall-east", fac=True))
    els.append(vp("sliding-door-leaf", rect(SLIDE[0], mid_x + 0.05, zs, zs + 0.06), Y_GF, 2.55, "glass", 0.25, role="glazing", bone="sliding-door", th=("glazing", None), wall="wall-east", fac=True))
    g0, g1 = Y_GF, Y_GF_CEIL
    D = 2.25
    if sc < 500:
        iwx(els, "gf-spine", X_GF_REAR + WALL, 15.5, -0.125, 0.125, g0, g1, [(4.2, 5.1, D), (12.0, 12.9, D)], sc)
        iwx(els, "gf-band", X_GF_REAR + WALL, 17.7, -2.7, -2.55, g0, g1, [(6.4, 7.3, D), (8.3, 9.2, D), (10.3, 11.2, D), (14.0, 14.9, D)], sc, "partition", 0.85)
        iwx(els, "gf-annex-wall", ANNEX_X0 + WALL, 16.1, HALF - WALL, HALF, g0, g1, [(11.0, 11.9, D)], sc)
        for k, x in enumerate((7.6, 9.75, 13.4, 17.55)):
            iwz(els, f"gf-cross-{k + 1}", -HALF + WALL, -2.7, x, x + 0.15, g0, g1, (), sc, "partition", 0.85)
        iwz(els, "gf-living-wall", 0.125, HALF - WALL, 10.0, 10.15, g0, g1, [(2.5, 4.5, 2.35)], sc, "partition", 0.85)
        # main stair
        r = (Y_US - Y_GF) / STAIR_RISERS
        x1 = STAIR_X0 + (STAIR_RISERS - 1) * STAIR_GOING
        if sc <= 100:
            prof = []
            for k in range(STAIR_RISERS - 1):
                prof += [(STAIR_X0 + k * STAIR_GOING, Y_GF + k * r), (STAIR_X0 + k * STAIR_GOING, Y_GF + (k + 1) * r)]
            prof += [(x1, Y_US - r), (x1, Y_GF_CEIL), (STAIR_X0 + 0.55, Y_GF)]
        else:
            prof = [(STAIR_X0, Y_GF), (x1, Y_US), (x1, Y_GF_CEIL), (STAIR_X0 + 0.55, Y_GF)]
        els.append(xw("stair", prof, STAIR_Z[0], STAIR_Z[1], "concrete", 0.7, **H))
    els.append(vp("heat-pump", rect(10.0, 10.7, -7.15, -6.55), g0, 1.95, "steel", 0.5, th=("heat-pump", None), **H))
    els.append(vp("pool-pump", rect(12.6, 13.2, -7.15, -6.75), g0, 0.55, "steel", 0.45, th=("pool-pump", None), **H))
    # annex roof
    ain = rect(ANNEX_X0 + WALL, X_ANNEX1 - WALL, HALF, ANNEX_Z - WALL)
    if fine:
        els.append(vp("annex-slab", ain, Y_GF_CEIL, 3.2, "concrete", 0.6, th=("roof", "slab"), **H))
        els.append(vp("annex-roof-gravel", ain, 3.2, Y_ANNEX_ROOF, "roof-gravel", 0.72, th=("roof", "turf")))
    else:
        els.append(vp("annex-roof-gravel", ain, Y_GF_CEIL, Y_ANNEX_ROOF, "roof-gravel", 0.72, th=("roof", None)))
    # upper storey
    ring(els, fac, "us", US, us_specs(), sc, pane_at=PANE_AT if sc < 500 else 0.15)
    zi = HALF - WALL
    floor = [(WALL, -zi), (xn(-zi), -zi), (xn(zi), zi), (WALL, zi)]
    well = rect(7.3, STAIR_X0 + (STAIR_RISERS - 1) * STAIR_GOING, STAIR_Z[0], STAIR_Z[1])
    xni = lambda z: xn(z) - SK
    roof = [(WALL, -zi), (xni(-zi), -zi), (xni(zi), zi), (WALL, zi)]
    hole = circle(SPIRAL_C[0], SPIRAL_C[1], SPIRAL_OPEN_R, 24, 7.5)
    cant = [(xg(-zi), -zi), (xn(-zi), -zi), (xn(zi), zi), (xg(zi), zi)]
    over = rect(WALL, X_GF_REAR, -zi, zi)
    heated = [(WALL, -zi), (xa(-zi), -zi), (xa(zi), zi), (WALL, zi)]
    logg = [(xa(-zi), -zi), (xn(-zi), -zi), (xn(zi), zi), (xa(zi), zi)]
    core = [(WALL, -zi), (xa(-zi) - 0.2, -zi), (xa(zi) - 0.2, zi), (WALL, zi)]
    mid_slab = [(X_GF_REAR, -zi), (xg(-zi), -zi), (xg(zi), zi), (X_GF_REAR, zi)]
    if fine:
        els.append(vp("us-slab", mid_slab, Y_GF_CEIL, 3.23, "concrete", 0.6, holes=[well], **H))
        els.append(vp("us-slab-north", over, Y_GF_CEIL, 3.23, "concrete", 0.6, th=("soffit", "slab"), **H))
        els.append(vp("us-slab-south", cant, Y_GF_CEIL, 3.23, "concrete", 0.6, th=("soffit", "slab"), **H))
        els.append(vp("us-floor", heated, 3.23, Y_US, "screed", 0.85, holes=[well], **H))
        els.append(vp("loggia-deck", logg, 3.23, Y_US, "timber", 0.7, th=("soffit", "cladding")))
        for nm, poly in (("cantilever", cant), ("west", over)):
            els.append(vp(f"soffit-{nm}-insulation", poly, Y_SOFFIT + 0.04, Y_GF_CEIL, "insulation", 0.95, th=("soffit", "insulation")))
            els.append(vp(f"soffit-{nm}-cladding", poly, Y_SOFFIT, Y_SOFFIT + 0.04, "render", 0.8, th=("soffit", "cladding")))
        els.append(vp("roof-slab", roof, Y_US_CEIL, Y_ROOF_SLAB, "concrete", 0.6, holes=[hole], th=("roof", "slab"), **H))
        els.append(vp("roof-insulation", roof, Y_ROOF_SLAB, Y_ROOF_INS, "insulation", 0.95, holes=[hole], th=("roof", "insulation"), **H))
        els.append(vp("roof-turf", roof, Y_ROOF_INS, Y_ROOF, "roof-turf", 0.5, holes=[hole], th=("roof", "turf")))
    else:
        els.append(vp("us-slab", mid_slab, Y_GF_CEIL, Y_US, "concrete", 0.6, holes=[well] if sc < 500 else [], **H))
        els.append(vp("us-slab-north", over, Y_GF_CEIL, Y_US, "concrete", 0.6, th=("soffit", None), **H))
        els.append(vp("us-slab-south", cant, Y_GF_CEIL, Y_US, "concrete", 0.6, th=("soffit", None), **H))
        for nm, poly in (("cantilever", cant), ("west", over)):
            els.append(vp(f"soffit-{nm}-cladding", poly, Y_SOFFIT, Y_GF_CEIL, "render", 0.8, th=("soffit", None)))
        els.append(vp("roof-turf", roof, Y_US_CEIL, Y_ROOF, "roof-turf", 0.5, holes=[hole], th=("roof", None)))
    if sc == 500:
        els.append(vp("us-spine-fin", [(xa(-0.125), -0.125), (xn(-0.125), -0.125), (xn(0.125), 0.125), (xa(0.125), 0.125)], Y_US, Y_US_CEIL, "concrete", 0.75, th=("wall-south", None)))
    else:
        u0, u1 = Y_US, Y_US_CEIL
        D2 = Y_US + 2.1
        fin_x = 25.9
        iwx(els, "us-spine", WALL, 23.0, -0.125, 0.125, u0, u1, [(3.0, 3.9, D2), (6.2, 7.1, D2), (12.4, 13.3, D2), (17.0, 17.9, D2)], sc)
        iwx(els, "us-spine-fin", 23.0, fin_x, -0.125, 0.125, u0, u1, [(24.0, 25.5, Y_US + 2.2)], sc)
        els[-1].update(th=("wall-south", "concrete" if fine else None), interior=False)
        els.append(vp("us-spine-tip", [(fin_x, -0.125), (xn(-0.125), -0.125), (xn(0.125), 0.125), (fin_x, 0.125)], u0, u1, "concrete", 0.75, th=("wall-south", "concrete" if fine else None)))
        iwx(els, "us-band", WALL, 23.6, -2.7, -2.55, u0, u1, [(3.4, 4.3, D2), (7.6, 8.5, D2), (12.4, 13.3, D2), (17.5, 18.4, D2), (19.6, 20.5, D2)], sc, "partition", 0.85)
        xai = lambda z: xa(z) - PANE_T / SIN
        els.append(vp("us-band-tip", [(23.6, -2.7), (xai(-2.7), -2.7), (xai(-2.55), -2.55), (23.6, -2.55)], u0, u1, "partition", 0.85, **H))
        for k, x in enumerate((4.8, 7.2, 12.0, 16.8, 19.2)):
            iwz(els, f"us-cross-west-{k + 1}", -zi, -2.7, x - 0.075, x + 0.075, u0, u1, [(-4.0, -3.1, D2)] if k == 0 else (), sc, "partition", 0.85)
        for k, x in enumerate((6.0, 12.0, 15.6)):
            iwz(els, f"us-cross-east-{k + 1}", 0.125, zi, x - 0.075, x + 0.075, u0, u1, (), sc, "partition", 0.85)
        if mid:
            els.append(vp("stairwell-guard", rect(7.3, well[1][0], STAIR_Z[0] - 0.02, STAIR_Z[0]), u0, u0 + 1.0, "glass", 0.3, role="glazing", sheet=True, **H))
    if mid:
        for nm, q in (("north", rect(0.0, WALL, -HALF, HALF)), ("west", [(WALL, -HALF), US[1], (xn(-zi), -zi), (WALL, -zi)]), ("east", [(WALL, zi), (xn(zi), zi), US[2], (WALL, HALF)])):
            els.append(vp(f"us-coping-{nm}", q, Y_PARAPET, Y_PARAPET + COPING_T, "aluminium", 0.9))
        ax0, ax1 = ANNEX_X0, X_ANNEX1
        cop = [(ax0, HALF), (ax0 + WALL, HALF), (ax0 + WALL, ANNEX_Z - WALL), (ax1 - WALL, ANNEX_Z - WALL), (ax1 - WALL, HALF), (ax1, HALF), (ax1, ANNEX_Z), (ax0, ANNEX_Z)]
        els.append(vp("annex-coping", cop, Y_ANNEX_PARAPET, Y_ANNEX_PARAPET + COPING_T, "aluminium", 0.9))
    # glass front of the upper storey and the loggia
    panels = [(-zi, -4.84), (-4.84, -2.48), (-2.48, -0.125), (0.125, 2.48), (2.48, 4.84), (4.84, zi)]
    for k, (za, zb) in enumerate(panels):
        q = [(xa(za), za), (xa(zb), zb), (xa(zb) - PANE_T / SIN, zb), (xa(za) - PANE_T / SIN, za)]
        els.append(vp(f"us-front-pane-{k + 1}", q, Y_US if sc < 500 else Y_US, Y_US_CEIL, "glass", 0.25, role="glazing", th=("glazing", None), wall="wall-south", fac=True))
    fac.append(dict(id="us-front", p0=(xa(-zi), -zi), p1=(xa(zi), zi), y0=Y_US, y1=Y_US_CEIL, ops=[(za, zb, Y_US, Y_US_CEIL, "win") for za, zb in panels], region="glazing", nout=(SIN, K * SIN), glass=True))
    para = Edge((xn(-HALF), -HALF), (xn(HALF), HALF))
    for lname, mat, ta, tb, tone, tl in LAYERS[sc]:
        q = [para.pt(-zi, ta), para.pt(zi, ta), para.pt(zi, tb), para.pt(-zi, tb)]
        els.append(vp(f"us-nose-parapet-{lname}", q, Y_US_CEIL, Y_ROOF, mat, tone, th=None if tl is False else ("wall-south", tl), fac=True))
    fac.append(dict(id="us-nose-parapet", p0=(xn(-zi), -zi), p1=(xn(zi), zi), y0=Y_US_CEIL, y1=Y_ROOF, ops=[], region="wall-south", nout=(SIN, K * SIN)))
    q = [(xn(-zi) - 0.07 / SIN, -zi), (xn(zi) - 0.07 / SIN, zi), (xn(zi) - 0.09 / SIN, zi), (xn(-zi) - 0.09 / SIN, -zi)]
    els.append(vp("roof-railing-glass", q, Y_ROOF, Y_NOSE_RAIL if mid else Y_PARAPET, "glass", 0.4, role="glazing"))
    fac.append(dict(id="us-nose-floor-edge", p0=(xn(-zi), -zi), p1=(xn(zi), zi), y0=Y_SOFFIT, y1=Y_US, ops=[], region="soffit", nout=(SIN, K * SIN)))
    for nm, za, zb in (("west", -zi, -0.125), ("east", 0.125, zi)):
        q = [(xn(za) - 0.07 / SIN, za), (xn(zb) - 0.07 / SIN, zb), (xn(zb) - 0.09 / SIN, zb), (xn(za) - 0.09 / SIN, za)]
        els.append(vp(f"loggia-railing-{nm}", q, Y_US, Y_US + 1.1, "glass", 0.4, role="glazing"))
    # spiral stair to the roof and its guard
    cx, cz = SPIRAL_C
    T = "steel-turquoise"
    crook_r, crook_h, crook_deg = SPIRAL_OPEN_R + 0.05, 0.55, SPIRAL_START_DEG + (SPIRAL_RISERS - 1) * SPIRAL_STEP_DEG + 210.0
    crook_n = 12 if mid else 8
    crook = [(cx + crook_r * (1 - math.cos(math.radians(90.0 * i / crook_n))) * math.cos(math.radians(crook_deg)), Y_ROOF + 0.5 + crook_h * math.sin(math.radians(90.0 * i / crook_n)), cz + crook_r * (1 - math.cos(math.radians(90.0 * i / crook_n))) * math.sin(math.radians(crook_deg))) for i in range(crook_n + 1)]
    els.append(pipe("spiral-column", [(cx, Y_US, cz)] + crook, 0.084, T))
    rise = (Y_ROOF - Y_US) / SPIRAL_RISERS
    if sc <= 200:
        step = 1 if mid else 2
        for k in range(step, SPIRAL_RISERS, step):
            a0 = SPIRAL_START_DEG + (k - step) * SPIRAL_STEP_DEG
            a1 = a0 + SPIRAL_STEP_DEG * step + 2.0
            m = max(2, int((a1 - a0) / 12) + 1)
            arc = [(cx + SPIRAL_R * math.cos(math.radians(a0 + (a1 - a0) * i / m)), cz + SPIRAL_R * math.sin(math.radians(a0 + (a1 - a0) * i / m))) for i in range(m + 1)]
            q = [(cx + 0.05 * math.cos(math.radians(a0)), cz + 0.05 * math.sin(math.radians(a0)))] + arc + [(cx + 0.05 * math.cos(math.radians(a1)), cz + 0.05 * math.sin(math.radians(a1)))]
            els.append(vp(f"spiral-tread-{k // step}", q, Y_US + k * rise - (0.05 if mid else rise * step), Y_US + k * rise, "timber", 0.6))
        a0 = SPIRAL_START_DEG + (SPIRAL_RISERS - 1) * SPIRAL_STEP_DEG
        a1 = a0 + 60.0
        arc = [(cx + SPIRAL_OPEN_R * math.cos(math.radians(a0 + (a1 - a0) * i / 5)), cz + SPIRAL_OPEN_R * math.sin(math.radians(a0 + (a1 - a0) * i / 5))) for i in range(6)]
        q = [(cx + 0.05 * math.cos(math.radians(a0)), cz + 0.05 * math.sin(math.radians(a0)))] + arc + [(cx + 0.05 * math.cos(math.radians(a1)), cz + 0.05 * math.sin(math.radians(a1)))]
        els.append(vp("spiral-landing", q, Y_ROOF - (0.05 if mid else 0.1), Y_ROOF, "timber", 0.6))
    ga0 = SPIRAL_START_DEG + (SPIRAL_RISERS - 1) * SPIRAL_STEP_DEG + 60.0
    m = 24 if mid else 12
    hoop = [(cx + (SPIRAL_OPEN_R + 0.05) * math.cos(math.radians(ga0 + 300.0 * i / m)), Y_ROOF + 1.05, cz + (SPIRAL_OPEN_R + 0.05) * math.sin(math.radians(ga0 + 300.0 * i / m))) for i in range(m + 1)]
    els.append(pipe("spiral-guard-hoop", hoop, {50: 0.03, 100: 0.03, 200: 0.03, 500: 0.084}[sc], T))
    posts = 6 if sc < 500 else 3
    for i in range(0, m + 1, m // posts):
        x, _, z = hoop[i]
        els.append(pipe(f"spiral-guard-post-{i // (m // posts) + 1}", [(x, Y_ROOF, z), (x, Y_ROOF + 1.05, z)], 0.03 if sc < 500 else 0.04, T))
    # football cage: ribs, net, goals
    nseg = {50: 48, 100: 32, 200: 24, 500: 16}[sc]
    prof = arch(nseg)
    step = (FENCE_X[1] - FENCE_X[0]) / (RIBS - 1)
    els.append(pipe("fence-rib", [(FENCE_X[0], y, z) for z, y in prof], PIPE_R, T, rep=(RIBS, (step, 0, 0))))
    q = nseg // 4
    for nm, (z, y) in (("ridge", prof[nseg // 2]), ("purlin-west", prof[nseg - q]), ("purlin-east", prof[q])):
        els.append(pipe(f"fence-{nm}", [(FENCE_X[0], y, z), (FENCE_X[1], y, z)], PIPE_R, T))
    band = prof + [(z * (1 - 0.01 / (HALF - 0.2)), Y_PARAPET + (y - Y_PARAPET) * (1 - 0.01 / (Y_FENCE - Y_PARAPET))) for z, y in reversed(prof)]
    N = dict(role="texture", texture=True, sheet=True)
    els.append(zw("fence-net", band, FENCE_X[0], FENCE_X[1], "net", 0.93, role="texture", texture=True))
    inner = [(z * 0.995, y) for z, y in prof]
    els.append(zw("fence-net-west", [(-zi, Y_PARAPET)] + inner[1:-1] + [(zi, Y_PARAPET)], FENCE_X[0] - 0.005, FENCE_X[0] + 0.005, "net", 0.93, **N))
    gate = [(-zi, Y_ROOF), (2.0, Y_ROOF), (2.0, Y_ROOF + 2.1), (3.2, Y_ROOF + 2.1), (3.2, Y_ROOF), (zi, Y_ROOF), (zi, Y_PARAPET)] + list(reversed(inner[1:-1])) + [(-zi, Y_PARAPET)]
    els.append(zw("fence-net-east", gate, FENCE_X[1] - 0.005, FENCE_X[1] + 0.005, "net", 0.93, **N))
    if sc <= 200:
        Wm = "steel-white"
        for nm, gx, dx in (("north", PITCH[0], -1.0), ("south", PITCH[1], 1.0)):
            gy = Y_ROOF + 2.0
            els.append(pipe(f"goal-{nm}-post-west", [(gx, Y_ROOF, -1.5), (gx, gy, -1.5)], 0.04, Wm, 0.95))
            els.append(pipe(f"goal-{nm}-post-east", [(gx, Y_ROOF, 1.5), (gx, gy, 1.5)], 0.04, Wm, 0.95))
            els.append(pipe(f"goal-{nm}-crossbar", [(gx, gy - 0.04, -1.54), (gx, gy - 0.04, 1.54)], 0.04, Wm, 0.95))
            if mid:
                for s, z in (("west", -1.5), ("east", 1.5)):
                    els.append(pipe(f"goal-{nm}-stay-{s}", [(gx, gy - 0.04, z), (gx + dx, Y_ROOF + 0.04, z)], 0.03, Wm, 0.95))
                    els.append(pipe(f"goal-{nm}-base-{s}", [(gx, Y_ROOF + 0.04, z), (gx + dx, Y_ROOF + 0.04, z)], 0.03, Wm, 0.95))
                els.append(pipe(f"goal-{nm}-base-back", [(gx + dx, Y_ROOF + 0.04, -1.53), (gx + dx, Y_ROOF + 0.04, 1.53)], 0.03, Wm, 0.95))
    # swing under the cantilever, light channel
    sx, sz = SWING
    for s, dz in (("west", -0.22), ("east", 0.22)):
        if sc <= 200:
            els.append(vp(f"swing-hanger-{s}", rect(sx - 0.03, sx + 0.03, sz + dz - 0.03, sz + dz + 0.03), Y_SOFFIT - 0.05, Y_GF_CEIL, "steel", 0.4))
        els.append(pipe(f"swing-rope-{s}", [(sx, Y_SOFFIT - (0.03 if sc <= 200 else 0.0), sz + dz), (sx, Y_SOFFIT - SWING_ROPE, sz + dz)], 0.008, "rope", 0.5, bone="swing-seat", slender=True, **(dict(role="texture", texture=True) if sc == 500 else {})))
    st = 0.03 if sc <= 200 else 0.08
    els.append(vp("swing-seat", rect(sx - 0.1, sx + 0.1, sz - 0.27, sz + 0.27), Y_SOFFIT - SWING_ROPE - st, Y_SOFFIT - SWING_ROPE, "timber", 0.6, bone="swing-seat"))
    lw, lh = (0.08, 0.04) if sc <= 200 else (0.3, 0.2)
    els.append(vp("light-channel", rect(xg(-4.0) + 0.3, xn(-4.0) - 0.6, -4.0 - lw / 2, -4.0 + lw / 2), Y_SOFFIT - lh, Y_SOFFIT, "aluminium", 0.9, th=("lighting", None)))
    LEAVES[sc] = [e for e in els if e.skipsolid]
    return [e for e in els if not e.skipsolid], fac




# ───────────────────────────── 2D drawings ─────────────────────────────
PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18},
}
CUT_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
HATCH_OF = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "timber": "timber", "gravel": "gravel", "partition": "partition"}
CUT_TONE = {"concrete": 0.82, "insulation": 0.97, "render": 0.35, "partition": 0.9, "soil": 0.9, "lawn": 0.75, "paving": 0.7, "gravel": 0.85, "glass": 0.6, "timber": 0.85, "screed": 0.7, "steel": 0.2, "steel-turquoise": 0.3, "steel-white": 0.9, "roof-turf": 0.4, "roof-gravel": 0.5, "water": 0.65, "aluminium": 0.3, "rope": 0.4, "net": 0.9}


def T(en, de):
    return {"en": en, "de": de}


def r3(v):
    v = round(v, 3)
    return 0.0 if v == 0 else v


PRINT_FEATURE_MM = 0.24
TEXT_MM = 1.8
AREA_MM = 1.5
GLYPH = 0.52
PRINT_MIN_MM = 0.2


def thinness(ring):
    """📏 Narrowest width of a ring in metres: the smaller of its bounding box side and twice its area over its perimeter."""
    hs, vs = [q[0] for q in ring], [q[1] for q in ring]
    area = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2
    per = sum(math.dist(a, b) for a, b in zip(ring, ring[1:] + ring[:1]))
    return min(max(hs) - min(hs), max(vs) - min(vs), 2 * area / per if per else 0.0)


class Sheet:
    """📄 Collects the shapes of one drawing, names them uniquely and ranks them by their painter key."""

    def __init__(self, view, sc):
        self.view, self.sc, self.items, self.ids, self.texts = view, sc, [], {}, []

    def text(self, id, x, y, en, de, size=TEXT_MM, anchor="middle", rotation=0):
        self.texts.append({"kind": "text", "id": id, "x": r3(x), "y": r3(y), "text": T(en, de), "sizeMm": size, "anchor": anchor, **({"rotationDeg": rotation} if rotation else {})})

    def add(self, id, rings, key=0.0, role="body", tone=0.9, filled=True, closed=True, bone="site", **kw):
        rings = [r for r in rings if len(r) >= (3 if closed else 2)]
        if not rings:
            return
        if filled and closed and len(rings) == 1 and thinness(rings[0]) < PRINT_FEATURE_MM * self.sc / 1000:
            filled, rings = False, [rings[0] + [rings[0][0]]]
            closed = False
        n = self.ids.get(id, 0)
        self.ids[id] = n + 1
        sid = id if n == 0 else f"{id}-{n + 1}"
        ox, oy, oz, ang = BONES.get(bone, (0, 0, 0, 0))
        if self.view == "E" and bone != "site":
            f = (lambda p: (-(p[1] - oy), p[0] - ox)) if ang == -90 else (lambda p: (p[0] - ox, p[1] - oy))
            rings = [[f(p) for p in r] for r in rings]
        s = {"id": sid, "bone": bone, "role": role, "z": 0, "filled": filled, "tone": tone}
        for k in ("region", "material", "hatch", "penMm", "cut"):
            if kw.get(k) is not None:
                s[k] = kw[k]
        if len(rings) == 1:
            s.update(kind="poly", points=[[r3(a), r3(b)] for a, b in rings[0]], closed=closed)
        else:
            s.update(kind="path", d=" ".join("M" + " L".join(f"{r3(a)},{r3(b)}" for a, b in r) + " Z" for r in rings))
        self.items.append((key, len(self.items), s))

    def line(self, id, pts, key=1e6, role="texture", **kw):
        self.add(id, [pts], key, role, 0.2, False, False, **kw)

    def out(self):
        res = []
        ordered = sorted(self.items, key=lambda t: (t[0], t[1]))
        thr, boxes = PRINT_MIN_MM * self.sc / 1000, []
        for _, _, s in ordered:
            b = None
            if s["kind"] == "poly" and s["filled"] and len(s["points"]) == 4:
                hs, vs = sorted({q[0] for q in s["points"]}), sorted({q[1] for q in s["points"]})
                if len(hs) == 2 and len(vs) == 2:
                    b = [hs[0], hs[1], vs[0], vs[1]]
            boxes.append(b)
        for i, a in enumerate(boxes):
            if a is None:
                continue
            for j, b in enumerate(boxes[i + 1:], i + 1):
                if b is None or ordered[j][2]["bone"] != ordered[i][2]["bone"]:
                    continue
                for k in (0, 2):
                    m = 2 - k
                    if b[m] <= a[m] + 1e-6 and b[m + 1] >= a[m + 1] - 1e-6 and b[k] < a[k + 1] and b[k + 1] > a[k]:
                        if 1e-6 < b[k] - a[k] < thr:
                            a[k] = b[k]
                        if 1e-6 < a[k + 1] - b[k + 1] < thr:
                            a[k + 1] = b[k + 1]
            ordered[i][2]["points"] = [[r3(a[0]), r3(a[2])], [r3(a[1]), r3(a[2])], [r3(a[1]), r3(a[3])], [r3(a[0]), r3(a[3])]]
        for rank, (_, _, s) in enumerate(ordered):
            s["z"] = rank
            res.append(s)
        return res + self.texts


def box2(a0, a1, b0, b1):
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def tube(pts, r, a, b, d, n=8):
    """🧪 Outline of a round pipe of radius r seen along the world axis d on the paper axes (a, b): the centre line widened to r, each end closed by the half ellipse of its end face (flat where the pipe ends in the paper plane, a half circle where it runs towards the viewer), a pipe that only runs towards the viewer a circle."""
    def bulge(i):
        p, q = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        return r * abs(q[d] - p[d]) / (math.dist(p, q) or 1.0)

    q = []
    for i, p in enumerate(pts):
        if q and math.hypot(p[a] - q[-1][0], p[b] - q[-1][1]) < 1e-6:
            q[-1] = (q[-1][0], q[-1][1], max(q[-1][2], bulge(i)))
        else:
            q.append((p[a], p[b], bulge(i)))
    if len(q) == 1:
        return circle(q[0][0], q[0][1], r, 12)
    far = max(q, key=lambda p: math.hypot(p[0] - q[0][0], p[1] - q[0][1]))
    l = math.hypot(far[0] - q[0][0], far[1] - q[0][1])
    u = ((far[0] - q[0][0]) / l, (far[1] - q[0][1]) / l)
    cap = lambda c, t, nn, bg: [(c[0] + nn[0] * r * math.cos(math.pi * k / n) + t[0] * bg * math.sin(math.pi * k / n), c[1] + nn[1] * r * math.cos(math.pi * k / n) + t[1] * bg * math.sin(math.pi * k / n)) for k in range(1, n)] if bg > 1e-6 else []
    if all(abs((p[0] - q[0][0]) * u[1] - (p[1] - q[0][1]) * u[0]) < 1e-6 for p in q):
        s = [(p[0] - q[0][0]) * u[0] + (p[1] - q[0][1]) * u[1] for p in q]
        lo, hi = min(s), max(s)
        blo, bhi = max(p[2] for p, v in zip(q, s) if v < lo + 1e-6), max(p[2] for p, v in zip(q, s) if v > hi - 1e-6)
        at = lambda v, w: (q[0][0] + u[0] * v - u[1] * w, q[0][1] + u[1] * v + u[0] * w)
        nn = (u[1], -u[0])
        return [at(lo, -r), at(hi, -r)] + cap(at(hi, 0), u, nn, bhi) + [at(hi, r), at(lo, r)] + cap(at(lo, 0), (-u[0], -u[1]), (-nn[0], -nn[1]), blo)
    left, right, tan = [], [], []
    for i, p in enumerate(q):
        g, h = q[max(i - 1, 0)], q[min(i + 1, len(q) - 1)]
        l = math.hypot(h[0] - g[0], h[1] - g[1])
        t = ((h[0] - g[0]) / l, (h[1] - g[1]) / l)
        tan.append(t)
        left.append((p[0] - t[1] * r, p[1] + t[0] * r))
        right.append((p[0] + t[1] * r, p[1] - t[0] * r))
    t0, t1 = tan[0], tan[-1]
    return left + cap(q[-1], t1, (-t1[1], t1[0]), q[-1][2]) + right[::-1] + cap(q[0], (-t0[0], -t0[1]), (t0[1], -t0[0]), q[0][2])


def proj(e, view):
    """Rings of the projection of one element copy: view E (x, y), F (z, y), P (x, z)."""
    b = bbox(e)
    if e.kind == "vp":
        if view == "P":
            return [e.poly] + e.holes
        return [box2(b[0], b[1], e.y0, e.y1)] if view == "E" else [box2(b[4], b[5], e.y0, e.y1)]
    if e.kind == "xw":
        if view == "E":
            return [e.poly] + e.holes
        return [box2(e.z0, e.z1, b[2], b[3])] if view == "F" else [box2(b[0], b[1], e.z0, e.z1)]
    if e.kind == "zw":
        if view == "F":
            return [e.poly] + e.holes
        return [box2(e.x0, e.x1, b[2], b[3])] if view == "E" else [box2(e.x0, e.x1, b[4], b[5])]
    return [tube(e.pts, e.r, *{"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}[view])]


def clip_poly(poly, axis, c, keep):
    out = []
    n = len(poly)
    inside = (lambda p: p[axis] >= c - 1e-9) if keep > 0 else (lambda p: p[axis] <= c + 1e-9)
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        if inside(a):
            out.append(a)
        if inside(a) != inside(b) and abs(b[axis] - a[axis]) > 1e-12:
            t = (c - a[axis]) / (b[axis] - a[axis])
            out.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
    return out if len(out) >= 3 and abs(area(out)) > 1e-9 else None


def clip(e, ax, c, keep):
    """The part of an element copy on one side of an axis plane (ax 'x', 'y' or 'z'; keep +1 above, -1 below), or None."""
    b = bbox(e)
    lo, hi = {"x": (b[0], b[1]), "y": (b[2], b[3]), "z": (b[4], b[5])}[ax]
    if (keep > 0 and hi <= c + 1e-9) or (keep < 0 and lo >= c - 1e-9):
        return None
    if (keep > 0 and lo >= c - 1e-9) or (keep < 0 and hi <= c + 1e-9):
        return e
    o = El(e)
    rng = lambda a0, a1: (max(a0, c), a1) if keep > 0 else (a0, min(a1, c))
    if e.kind == "pipe":
        k = {"x": 0, "y": 1, "z": 2}[ax]
        pts = [p for p in e.pts if (p[k] >= c if keep > 0 else p[k] <= c)]
        if len(pts) < 2:
            return None
        o["pts"] = pts
        return o
    plane_axis = {"vp": {"x": 0, "z": 1}, "xw": {"x": 0, "y": 1}, "zw": {"z": 0, "y": 1}}[e.kind].get(ax)
    if plane_axis is None:
        if e.kind == "vp":
            o["y0"], o["y1"] = rng(e.y0, e.y1)
        elif e.kind == "xw":
            o["z0"], o["z1"] = rng(e.z0, e.z1)
        else:
            o["x0"], o["x1"] = rng(e.x0, e.x1)
        return o
    poly = clip_poly(e.poly, plane_axis, c, keep)
    if poly is None:
        return None
    o["poly"] = poly
    o["holes"] = [h for h in (clip_poly(h, plane_axis, c, keep) for h in e.holes) if h]
    return o


def cut_face(e, ax, c):
    """Rings groups of the cut of one element copy by an axis plane, in the coordinates of the drawing that looks along that axis."""
    b = bbox(e)
    lo, hi = {"x": (b[0], b[1]), "y": (b[2], b[3]), "z": (b[4], b[5])}[ax]
    if not (lo + 1e-6 < c < hi - 1e-6):
        return []
    if e.kind == "pipe":
        k = {"x": 0, "y": 1, "z": 2}[ax]
        o = [i for i in range(3) if i != k]
        pick = (lambda p: (p[0], p[2])) if ax == "y" else (lambda p: (p[2], p[1])) if ax == "x" else (lambda p: (p[0], p[1]))
        out = []
        for i in range(len(e.pts) - 1):
            p, q = e.pts[i], e.pts[i + 1]
            if (p[k] - c) * (q[k] - c) < 0:
                t = (c - p[k]) / (q[k] - p[k])
                m = tuple(p[j] + t * (q[j] - p[j]) for j in range(3))
                out.append([circle(*pick(m), e.r, 12)])
        return out
    if e.kind == "vp":
        if ax == "y":
            return [[e.poly] + e.holes]
        return [[box2(a, bb, e.y0, e.y1)] for a, bb in spans(e.poly, e.holes, c, 1 if ax == "z" else 0)]
    if e.kind == "xw":
        if ax == "z":
            return [[e.poly] + e.holes]
        if ax == "y":
            return [[box2(a, bb, e.z0, e.z1)] for a, bb in spans(e.poly, e.holes, c, 1)]
        return [[box2(e.z0, e.z1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 0)]
    if ax == "x":
        return [[e.poly] + e.holes]
    if ax == "y":
        return [[box2(e.x0, e.x1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 1)]
    return [[box2(e.x0, e.x1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 0)]


def cut_style(mat, sc):
    if sc >= 200:
        return (0.25 if mat not in ("soil", "glass", "water", "lawn", "gravel", "paving") else CUT_TONE[mat]), None
    if sc == 100 and mat == "concrete":
        return 0.4, None
    return CUT_TONE.get(mat, 0.8), HATCH_OF.get(mat)


def view_shape(sh, e, rings, key, sc, drawing=False):
    kw = dict(region=e.th[0] if e.th else None, material=e.mat, bone=e.bone if e.bone in ("swing-seat", "sliding-door") else "site")
    if e.kind == "pipe" and sc == 500 and 2 * e.r < 0.2:
        k = {"E": (0, 1), "F": (2, 1), "P": (0, 2)}[sh.view]
        sh.line(e.id, [(p[k[0]], p[k[1]]) for p in e.pts], key, "texture" if e.role == "texture" else "detail", **kw)
    elif e.role == "texture":
        for r in rings[:1]:
            sh.add(e.id, [r + [r[0]]], key, "texture", 0.6, False, False, **kw)
    elif e.role == "glazing":
        sh.add(e.id, rings, key, "glazing", e.tone, **kw)
    else:
        sh.add(e.id, rings, key, "body" if e.role in ("body", "ground") else e.role, min(0.97, e.tone + (0.12 if drawing else 0.0)), **kw)


THROUGH = {"us-west": 26.8, "us-west-inner": 26.8}


def through(f):
    """🕳️ The openings of a facade that one sees through to the sky: the last unglazed pair of the west bridge wall looks across the loggia and out of the open nose, so the wall is drawn with holes there, as its solid is."""
    return [o for o in f["ops"] if o[4] == "open" and abs(o[0] - THROUGH.get(f["id"], math.inf)) < 1e-6]


def near(b, view, facing):
    if view == "E":
        return -b[4] if facing == "forward" else b[5]
    return b[1] if facing == "forward" else -b[0]


def facade_shapes(sh, f, view, facing, sc):
    t = {("E", "forward"): (0, -1), ("E", "reverse"): (0, 1), ("F", "forward"): (1, 0), ("F", "reverse"): (-1, 0)}[(view, facing)]
    k = 0 if view == "E" else 1
    d = 1 - k
    facing_ = f["nout"][0] * t[0] + f["nout"][1] * t[1]
    h0, h1 = f["p0"][k], f["p1"][k]
    key = max(near((f["p0"][0], f["p0"][0], 0, 0, f["p0"][1], f["p0"][1]), view, facing), near((f["p1"][0], f["p1"][0], 0, 0, f["p1"][1], f["p1"][1]), view, facing))
    region = None if f.get("glass") else f["region"]
    holes = [box2(min(f["edge"].pt(o[0], 0.0)[k], f["edge"].pt(o[1], 0.0)[k]), max(f["edge"].pt(o[0], 0.0)[k], f["edge"].pt(o[1], 0.0)[k]), o[2], o[3]) for o in through(f)]
    if abs(h1 - h0) < 0.02:
        hb = f["p0"][k] - f["nout"][k] * WALL
        sh.add(f["id"], [box2(min(h0, hb), max(h0, hb), f["y0"], f["y1"])], key - WALL, "body", 0.92, region=region, material="render")
        return
    if not f.get("glass"):
        sh.add(f["id"], [box2(min(h0, h1), max(h0, h1), f["y0"], f["y1"])] + holes, key - (0.0 if facing_ > 0.05 else WALL), "body", 0.92, region=region, material="render")
    if facing_ <= 0.05:
        return
    e = f["edge"]
    for a, b, ya, yb, kind in [o for o in f["ops"] if o not in through(f)]:
        ha, hb = e.pt(a, 0.0)[k], e.pt(b, 0.0)[k]
        box = [box2(min(ha, hb), max(ha, hb), ya, yb)]
        if kind in ("win", "gdoor", "slide"):
            sh.add(f["id"] + "-glass", box, key + 0.001, "glazing", 0.3, region="glazing", material="glass")
            if kind == "slide" and sc <= 100:
                m = (ha + hb) / 2
                sh.line(f["id"] + "-mullion", [(m, ya), (m, yb)], key + 0.002, "detail")
        elif kind == "door":
            sh.add(f["id"] + "-door", box, key + 0.001, "detail", 0.55, material="timber")
        else:
            sh.add(f["id"] + "-void", box, key + 0.001, "detail", 0.3)


def extra_facades(zi=HALF - WALL):
    w = Edge((xa(-zi), -zi), (xn(-zi), -zi))
    e = Edge((xa(zi), zi), (xn(zi), zi))
    t = TINY
    opw = [(t["x0"] + j * t["pitch"], t["x0"] + j * t["pitch"] + 0.4, ya, yb, "open") for j in (20, 21) for ya, yb in t["rows"]]
    ope = [(22.0 + j * t["pitch"], 22.4 + j * t["pitch"], ya, yb, "open") for j in (0, 1) for ya, yb in t["rows"]]
    return [
        dict(id="us-west-inner", p0=w.p0, p1=w.p1, y0=Y_US, y1=Y_US_CEIL, ops=opw, region="wall-west", nout=(0, 1), edge=w),
        dict(id="us-east-inner", p0=e.p0, p1=e.p1, y0=Y_US, y1=Y_US_CEIL, ops=ope, region="wall-east", nout=(0, -1), edge=e),
    ]


def elevation(els, fac, view, facing, sc, drawing=False):
    sh = Sheet(view, sc)
    for e0 in els:
        if e0.fac and not e0.id.startswith("us-corner-2") and not e0.id.startswith("us-corner-3"):
            continue
        if e0.interior and not e0.th:
            continue
        for e in copies(e0):
            view_shape(sh, e, proj(e, view), near(bbox(e), view, facing) + (-50 if e0.interior else 0), sc, drawing)
    for f in fac + extra_facades():
        if "edge" not in f:
            f["edge"] = Edge(f["p0"], f["p1"])
        facade_shapes(sh, f, view, facing, sc)
    return sh


def top_view(els, sc, drawing=False):
    sh = Sheet("P", sc)
    for e0 in els:
        if e0.interior or e0.leaf:
            continue
        for e in copies(e0):
            view_shape(sh, e, proj(e, "P"), bbox(e)[3], sc, drawing)
    x0, x1, z0, z1 = PITCH
    mx = (x0 + x1) / 2
    k = Y_ROOF + 0.001
    marks = [[(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)], [(mx, z0), (mx, z1)]]
    if sc <= 200:
        marks += [circle(mx, 0, 1.5, 24) + [(mx + 1.5, 0)], [(x0, -3), (x0 + 3, -3), (x0 + 3, 3), (x0, 3)], [(x1, -3), (x1 - 3, -3), (x1 - 3, 3), (x1, 3)]]
    for i, m in enumerate(marks):
        sh.line(f"pitch-line-{i + 1}", m, k)
    return sh


def section(els, ax, c, sc):
    view, facing = ("E", "forward") if ax == "z" else ("F", "forward")
    keep = 1 if ax == "z" else -1
    sh = Sheet(view, sc)
    for e0 in els:
        for e1 in copies(e0):
            e = clip(e1, ax, c, keep)
            if e is None:
                continue
            view_shape(sh, e, proj(e, view), near(bbox(e), view, facing), sc, True)
            if e0.role == "texture":
                continue
            tone, hatch = cut_style(e0.mat, sc)
            for rings in cut_face(e1, ax, c):
                sh.add(e0.id + "-cut", rings, 1e5, "glazing" if e0.role == "glazing" else "body", tone, region=None, material=e0.mat, hatch=None if e0.role == "glazing" else hatch, penMm=CUT_PEN[sc], cut=True, bone=e0.bone if e0.bone in ("swing-seat", "sliding-door") else "site")
    return sh


def floor_plan(els, h, lo, sc):
    sh = Sheet("P", sc)
    for e0 in els:
        if e0.leaf or e0.role == "texture":
            continue
        if sc >= 100 and e0.id in ("us-slab-north", "us-slab-south") and h > Y_US:
            continue
        if sc >= 100 and e0.id == "us-slab" and h > Y_US:
            zi = HALF - WALL
            e0 = El(e0, poly=[(WALL, -zi), (xn(-zi), -zi), (xn(zi), zi), (WALL, zi)])
        for e1 in copies(e0):
            b = bbox(e1)
            if b[3] <= lo + 1e-9 and not (lo < 0.2 and e0.bone in ("site", "pool-water")):
                continue
            e = clip(e1, "y", h, -1)
            if e is None:
                continue
            view_shape(sh, e, proj(e, "P"), bbox(e)[3], sc, True)
            tone, hatch = cut_style(e0.mat, sc)
            for rings in cut_face(e1, "y", h):
                sh.add(e0.id + "-cut", rings, 1e5, "glazing" if e0.role == "glazing" else "body", tone, material=e0.mat, hatch=None if e0.role == "glazing" else hatch, penMm=CUT_PEN[sc], cut=True, bone=e0.bone if e0.bone == "sliding-door" else "site")
    return sh


# ───────────────────────────── annotations ─────────────────────────────


def arrow(sh, id, a, b, size=0.25, key=2e5):
    d = math.dist(a, b)
    ux, uy = (b[0] - a[0]) / d, (b[1] - a[1]) / d
    sh.line(id, [a, b], key)
    sh.line(id + "-head", [(b[0] - ux * size - uy * size * 0.4, b[1] - uy * size + ux * size * 0.4), b, (b[0] - ux * size + uy * size * 0.4, b[1] - uy * size - ux * size * 0.4)], key)


def chain(sh, id, pts_h, v, vertical=False, tick=0.15, key=2e5, avoid=(), reverse=False):
    """📏 A dimension chain: one line with a tick at every station and a figure in metres per segment, turned by 90 degrees on a vertical chain and moved off the lines listed in avoid."""
    pts_h = sorted(set(round(p, 3) for p in pts_h))
    P = (lambda h, o: (v + o, h)) if vertical else (lambda h, o: (h, v + o))
    sh.line(id, [P(pts_h[0], 0), P(pts_h[-1], 0)], key)
    for i, h in enumerate(pts_h):
        sh.line(f"{id}-tick-{i + 1}", [P(h, -tick), P(h, tick)], key)
    th = TEXT_MM * sh.sc / 1000
    for i, (a, b) in enumerate(zip(pts_h, pts_h[1:])):
        fig = f"{b - a:.2f}" if sh.sc <= 100 else f"{b - a:.1f}"
        w = len(fig) * GLYPH * th
        if b - a < w + 0.4 * th:
            continue
        m, pad = (a + b) / 2, w / 2 + 0.9 * th
        for c in avoid:
            if abs(m - c) < pad:
                m = next((q for q in ((c - pad, c + pad) if vertical else (c + pad, c - pad)) if a + w / 2 <= q <= b - w / 2), None)
                break
        if m is None:
            continue
        x, y = (v + (1 if reverse else -1) * (tick + 0.3 * th), m) if vertical else (m, v + tick + 0.3 * th)
        sh.text(f"{id}-figure-{i + 1}", x, y, fig, fig.replace(".", ","), rotation=90 if vertical else 0)


def level_mark(sh, id, h, y, size=0.25, key=2e5, value=None, beside=False):
    """🔻 A level mark; its figure in metres with sign stands above the mark in plan and beside it in sections and elevations."""
    sh.line(id, [(h - size, y + size), (h, y), (h + size, y + size), (h - size, y + size)], key)
    sh.line(id + "-line", [(h - 3 * size, y), (h + 3 * size, y)], key)
    if value is not None:
        fig = "±0.00" if abs(value) < 0.005 else f"{value:+.2f}".replace("-", "−")
        th = TEXT_MM * sh.sc / 1000
        x, t = (h + size + 0.4 * th, y + 0.45 * th) if beside else (h, y + size + 0.4 * th)
        sh.text(id + "-figure", x, t, fig, fig.replace(".", ","), anchor="start" if beside else "middle")


def north_arrow(sh, x, z, size=1.2, key=2e5):
    sh.add("north-arrow", [[(x - size, z), (x + size * 0.4, z + size * 0.35), (x, z), (x + size * 0.4, z - size * 0.35)]], key, "detail", 0.2)
    sh.line("north-arrow-ring", circle(x, z, size * 1.1, 24) + [(x + size * 1.1, z)], key)


def section_marks(sh, sc, key=2e5):
    x0, x1 = SITE_X0 + 1.0, xo(SEC_A) - 1.0
    sh.line("section-a-line-1", [(x0, SEC_A), (x0 + 3.0, SEC_A)], key, "detail")
    sh.line("section-a-line-2", [(x1 - 3.0, SEC_A), (x1, SEC_A)], key, "detail")
    arrow(sh, "section-a-arrow-1", (x0, SEC_A), (x0, SEC_A + 1.0), 0.35)
    arrow(sh, "section-a-arrow-2", (x1, SEC_A), (x1, SEC_A + 1.0), 0.35)
    for nm, x in (("b", SEC_B), ("c", SEC_C)):
        z0, z1 = SITE_Z0 + 4.5, SITE_Z1 - 1.0
        sh.line(f"section-{nm}-line-1", [(x, z0), (x, z0 + 3.0)], key, "detail")
        sh.line(f"section-{nm}-line-2", [(x, z1 - 3.0), (x, z1)], key, "detail")
        arrow(sh, f"section-{nm}-arrow-1", (x, z0), (x - 1.0, z0), 0.35)
        arrow(sh, f"section-{nm}-arrow-2", (x, z1), (x - 1.0, z1), 0.35)


def door_symbols(sh, els, y0, y1, key=1.5e5):
    for e in els:
        if not e.leaf or not (y0 - 0.01 <= e.y0 <= y1):
            continue
        kind, a, b, c = e.leaf
        w = b - a
        n = 8
        if kind == "x":
            s = -1 if c < -1 else 1
            hinge = (a, c)
            arc = [(a + w * math.cos(math.pi / 2 * i / n), c + s * w * math.sin(math.pi / 2 * i / n)) for i in range(n + 1)]
        elif kind == "z":
            hinge = (c, a)
            arc = [(c + w * math.sin(math.pi / 2 * i / n), a + w * math.cos(math.pi / 2 * i / n)) for i in range(n + 1)]
        else:
            p, q = e.poly[0], e.poly[1]
            w = math.dist(p, q)
            ux, uz = (q[0] - p[0]) / w, (q[1] - p[1]) / w
            hinge = p
            arc = [(p[0] + w * (ux * math.cos(math.pi / 2 * i / n) - SIN * math.sin(math.pi / 2 * i / n)), p[1] + w * (uz * math.cos(math.pi / 2 * i / n) - K * SIN * math.sin(math.pi / 2 * i / n))) for i in range(n + 1)]
        sh.line(e.id + "-swing", arc, key)
        sh.line(e.id + "-open", [hinge, arc[-1]], key, "detail")


def stair_symbols(sh, storey, sc, key=1.5e5):
    x1 = STAIR_X0 + (STAIR_RISERS - 1) * STAIR_GOING
    zc = (STAIR_Z[0] + STAIR_Z[1]) / 2
    last = 7 if storey == "ground-floor" else STAIR_RISERS
    step = 1 if sc <= 100 else 3
    for k in range(0, last, step):
        x = STAIR_X0 + k * STAIR_GOING
        sh.line(f"stair-riser-{k + 1}", [(x, STAIR_Z[0]), (x, STAIR_Z[1])], key, "detail")
    arrow(sh, "stair-arrow", (STAIR_X0, zc), (STAIR_X0 + (last - 1) * STAIR_GOING + 0.2, zc), 0.25, key)
    if storey == "ground-floor":
        xb = STAIR_X0 + 6.3 * STAIR_GOING
        sh.line("stair-break", [(xb - 0.15, STAIR_Z[0]), (xb + 0.15, STAIR_Z[1])], key, "detail")


def fixtures(sh, storey, sc, key=1.4e5):
    """Sanitary and kitchen fittings and built-in furniture as plan symbols (1:50 and 1:100)."""
    def R4(id, x0, x1, z0, z1):
        sh.line(id, box2(x0, x1, z0, z1) + [(x0, z0)], key, "detail")

    def wc(id, x, z, dz):
        R4(id + "-cistern", x - 0.19, x + 0.19, z, z + dz * 0.18)
        sh.line(id + "-bowl", [(x - 0.18, z + dz * 0.18)] + [(x + 0.18 * math.cos(math.pi * (1 - i / 8)), z + dz * (0.18 + 0.45 * math.sin(math.pi * i / 8))) for i in range(9)], key, "detail")

    def basin(id, x, z, dz):
        R4(id, x - 0.3, x + 0.3, z, z + dz * 0.45)
        sh.line(id + "-bowl", circle(x, z + dz * 0.22, 0.14, 12) + [(x + 0.14, z + dz * 0.22)], key)

    zi = HALF - WALL
    if storey == "ground-floor":
        R4("kitchen-counter", 10.4, 14.6, zi - 0.65, zi)
        R4("kitchen-hob", 11.2, 11.8, zi - 0.58, zi - 0.08)
        R4("kitchen-sink", 12.6, 13.4, zi - 0.55, zi - 0.12)
        R4("kitchen-island", 11.4, 13.8, 3.7, 4.7)
        R4("kitchen-fridge", 10.2, 10.85, zi - 1.4, zi - 0.7) if False else None
        wc("guest-wc", 8.3, -zi, 1)
        basin("guest-basin", 9.3, -zi, 1)
        R4("guest-shower", 7.8, 8.7, -3.65, -2.75)
        sh.line("guest-shower-fall", [(7.8, -3.65), (8.7, -2.75)], key)
        R4("guest-wardrobe", 3.45, 4.05, -6.9, -4.5)
        R4("cloak-rail", 18.0, 18.55, -6.6, -4.4)
        R4("technical-tank", 11.2, 12.0, -7.1, -6.3)
        sh.line("technical-tank-circle", circle(11.6, -6.7, 0.36, 16) + [(11.96, -6.7)], key)
        R4("pool-room-sauna", 13.4, 15.85, 9.1, 11.15)
        R4("pool-room-bench", 13.5, 15.75, 10.5, 11.05)
        R4("pool-room-shower", 10.1, 11.0, 10.2, 11.1)
    else:
        for nm, x0 in (("master-bath", 4.875), ("bath-2", 16.875)):
            R4(nm + "-tub", x0 + 0.1, x0 + 0.9, -zi + 0.05, -zi + 1.85)
            sh.line(nm + "-tub-inner", box2(x0 + 0.18, x0 + 0.82, -zi + 0.15, -zi + 1.75) + [(x0 + 0.18, -zi + 0.15)], key)
            wc(nm + "-wc", x0 + 1.7, -zi, 1)
            basin(nm + "-basin", x0 + 1.75, -2.7, -1)
            R4(nm + "-shower", x0 + 1.25, x0 + 2.2, -4.9, -3.95) if False else None
        for nm, x0, x1 in (("master", 0.45, 3.2), ("bedroom-2", 9.0, 11.85), ("bedroom-3", 13.8, 16.65)):
            R4(nm + "-wardrobe", x0, x1, -3.35, -2.75)
        R4("bedroom-4-wardrobe", 21.0, 23.2, -3.35, -2.75)
        R4("library-shelf", 12.15, 15.45, zi - 0.4, zi)
        R4("gym-mirror-wall", 0.45, 5.85, zi - 0.12, zi)


def site_lines(sh, sc, key=1.2e5):
    """Edges of the site surfaces: kerb, street, forecourt, pool terrace and the plot boundary."""
    kw = KERB_W if sc < 500 else 2 * KERB_W
    kin = lambda z: xk(z) - kw / SIN
    zk = KERB_Z + kw
    sh.line("kerb-line-outer", [(SITE_X0, KERB_Z), (xk(KERB_Z), KERB_Z), (xk(SITE_Z1), SITE_Z1)], key, "detail")
    sh.line("kerb-line-inner", [(SITE_X0, zk), (kin(zk), zk), (kin(SITE_Z1), SITE_Z1)], key, "detail")
    sh.line("forecourt-edge", [(xg(2.0), 2.0), (kin(2.0), 2.0)], key, "detail")
    sh.line("forecourt-edge-west", [(xg(-HALF), -HALF), (kin(-HALF), -HALF)], key)
    sh.line("terrace-edge", [(TERRACE[0], HALF), (TERRACE[0], TERRACE[3]), (TERRACE[1], TERRACE[3]), (TERRACE[1], ANNEX_Z)], key, "detail")
    sh.line("site-boundary", SITE + [SITE[0]], key, "detail")


ROOMS = {
    "ground-floor": [
        ("living", 6.7, 3.8, 6.0, "Living room", "Wohnzimmer", 46.7),
        ("kitchen", 12.9, 2.2, 6.0, "Kitchen and dining", "Kochen und Essen", 48.2),
        ("hall", 12.4, -1.75, 5.0, "Entrance hall", "Eingangshalle", 36.1),
        ("guest", 5.8, -5.0, 3.4, "Guest room", "Gästezimmer", 18.9),
        ("shower", 8.3, -5.6, 1.1, "Shower", "Duschbad", 9.0),
        ("technical", 11.65, -4.6, 3.3, "Plant room", "Technikraum", 15.8),
        ("office", 15.5, -5.0, 3.8, "Study", "Arbeitszimmer", 18.0),
        ("cloakroom", 18.3, -3.6, 1.1, "Cloakroom", "Garderobe", 7.0),
        ("pool-room", 11.8, 8.7, 3.2, "Pool room", "Poolraum", 18.7),
    ],
    "upper-floor": [
        ("master-bedroom", 2.6, -5.0, 4.2, "Master bedroom", "Elternzimmer", 19.5),
        ("master-bath", 6.0, -4.6, 2.2, "Master bath", "Elternbad", 10.1),
        ("bedroom-2", 10.5, -5.0, 2.8, "Bedroom 2", "Schlafzimmer 2", 20.9),
        ("bedroom-3", 14.4, -5.0, 4.5, "Bedroom 3", "Schlafzimmer 3", 20.9),
        ("bath-2", 18.0, -4.6, 2.2, "Bathroom", "Bad", 10.1),
        ("bedroom-4", 21.6, -5.0, 4.0, "Bedroom 4", "Schlafzimmer 4", 23.5),
        ("gym", 3.2, 3.8, 4.9, "Gym", "Fitnessraum", 39.1),
        ("hobby", 7.4, 3.8, 2.8, "Hobby room", "Hobbyraum", 41.4),
        ("library", 13.8, 3.8, 3.4, "Library", "Bibliothek", 24.4),
        ("sky-lounge", 19.0, 3.8, 6.0, "Sky lounge", "Sky-Lounge", 46.0),
        ("corridor", 15.0, -1.75, 8.0, "Corridor", "Flur", 56.0),
        ("loggia", 24.85, -1.9, 2.2, "Loggia", "Loggia", 46.0),
    ],
}


def room_names(sh, storey, sc):
    """🔤 Room name and floor area as two bilingual text shapes per room; a room narrower than its name at the scale carries a number that the legend beside the north arrow resolves."""
    h, ha, n = TEXT_MM * sc / 1000, AREA_MM * sc / 1000, 0
    for id, x, z, w, en, de, area in ROOMS[storey]:
        fig = f"{area:.1f} m²"
        if sc >= 500:
            if max(len(en), len(de)) * GLYPH * h <= w:
                sh.text(f"room-{id}-name", x, z - 0.35 * h, en, de)
            continue
        if max(len(en), len(de)) * GLYPH * h <= w:
            sh.text(f"room-{id}-name", x, z + 0.3 * h, en, de)
        else:
            n += 1
            sh.text(f"room-{id}-name", x, z + 0.3 * h, str(n), str(n))
            sh.text(f"room-{id}-legend", SITE_X0 + 5.5, SITE_Z1 - 2.5 - n * 1.7 * h, f"{n} {en}", f"{n} {de}", anchor="start")
        sh.text(f"room-{id}-area", x, z - 0.3 * h - 0.8 * ha, fig, fig.replace(".", ","), size=AREA_MM)


def plan_notes(sh, storey, els, sc):
    room_names(sh, storey, sc)
    y0, y1 = (Y_GF, Y_GF_CEIL) if storey == "ground-floor" else (Y_US, Y_US_CEIL)
    if sc <= 100:
        door_symbols(sh, els + LEAVES.get(sc, []), y0, y1)
        fixtures(sh, storey, sc)
    stair_symbols(sh, storey, sc)
    section_marks(sh, sc)
    north_arrow(sh, SITE_X0 + 3.0, SITE_Z1 - 3.0)
    poly = GF if storey == "ground-floor" else US
    xs = sorted(set(p[0] for p in poly))
    zs = sorted(set(p[1] for p in poly))
    specs, edges = (gf_specs(), [Edge(GF[i], GF[(i + 1) % len(GF)]) for i in range(len(GF))]) if storey == "ground-floor" else (us_specs(), [Edge(US[i], US[(i + 1) % 4]) for i in range(4)])
    ox = [v for sp, e in zip(specs, edges) if e.axis == "x" and e.p0[1] < 0 for o in sp.get("ops", []) for v in (o[0], o[1])] if sc <= 100 and storey == "ground-floor" else []
    oz = [v for sp, e in zip(specs, edges) if e.axis == "z" and e.p0[0] < 4 for o in sp.get("ops", []) for v in (o[0], o[1])] if sc <= 100 else []
    gap = max(0.8, 1.6 * TEXT_MM * sc / 1000 + 0.35)
    zb = max(SITE_Z0 + 5.0, KERB_Z + 0.6 + gap)
    xb = SITE_X0 + 3.5
    chain(sh, "dimension-x-outer", [xs[0], xs[-1]], zb - gap, avoid=(SEC_B, SEC_C))
    if len(set(xs + ox)) > 2:
        chain(sh, "dimension-x-walls", xs + ox, zb, avoid=(SEC_B, SEC_C))
    chain(sh, "dimension-z-outer", [zs[0], zs[-1]], xb - gap, True, avoid=(SEC_A,))
    if len(set(zs + oz)) > 2:
        chain(sh, "dimension-z-walls", zs + oz, xb, True, avoid=(SEC_A,))
    if storey == "ground-floor":
        site_lines(sh, sc)
        ov = US + [US[0]]
        sh.line("upper-storey-over", ov, 1.3e5)
        level_mark(sh, "level-entrance", xg(-2.6) + 1.4, -2.6, value=Y_GF)
    if storey == "upper-floor":
        sh.line("roof-opening-over", circle(SPIRAL_C[0], SPIRAL_C[1], SPIRAL_OPEN_R, 24) + [(SPIRAL_C[0] + SPIRAL_OPEN_R, SPIRAL_C[1])], 1.3e5)


def section_notes(sh, view, sc, reverse=False):
    """📐 Level figures outside the terrain block and two height chains (storeys, overall) for a section or an elevation."""
    th, last = TEXT_MM * sc / 1000, -1e9
    size = max(0.2, 0.6 * th)
    h1 = (xo(SITE_Z0) if view == "E" else SITE_Z1) - 1.0 - 4.5 * th - 4 * size
    for i, y in enumerate((0.0, Y_GF, Y_US, Y_ROOF, Y_PARAPET, Y_FENCE)):
        if y - last >= 1.6 * th + 0.2:
            level_mark(sh, f"level-{i + 1}", h1, y, size, value=y, beside=True)
            last = y
    h0 = (SITE_X0 if view == "E" else SITE_Z0) + 1.0 + th
    cuts = tuple(lvl + 1.0 for _, _, _, lvl, _ in STOREYS)
    chain(sh, "dimension-heights", [0.0, Y_GF, Y_GF_CEIL, Y_US, Y_US_CEIL, Y_ROOF, Y_PARAPET, Y_FENCE], h0, True, avoid=cuts, reverse=reverse)
    chain(sh, "dimension-height-overall", [0.0, Y_FENCE], h0 - 2.2 * th - 0.3, True, avoid=cuts, reverse=reverse)


# ───────────────────────────── physical model ─────────────────────────────
DENSITY = {"concrete": 2500, "insulation": 60, "render": 1400, "glass": 625, "screed": 2000, "timber": 500, "steel": 7850, "steel-turquoise": 1320, "steel-white": 1500, "roof-turf": 1200, "roof-gravel": 1800, "partition": 1000, "net": 30, "aluminium": 700, "rope": 1100, "paving": 2300}
XF = xg(0.0)
BEAM_I = 2 * T_CONC * (Y_PARAPET - Y_SOFFIT) ** 3 / 12 + 0.25 * (Y_ROOF_SLAB - Y_GF_CEIL) ** 3 / 12
BEAM_A = 2 * T_CONC * (Y_PARAPET - Y_SOFFIT) + 0.25 * (Y_ROOF_SLAB - Y_GF_CEIL)
STIFF = 0.35
LIVE_FLOOR, LIVE_LOGGIA, LIVE_COURT, SNOW, WIND = 2000.0, 4000.0, 5000.0, 1000.0, 600.0
WIDTH = 2 * HALF


def masses(els):
    """Mass of the house per structural bone from the 1:50 solids: every solid is shared between the zones by its extent along x."""
    out = {"north-overhang": 0.0, "house": 0.0, "south-cantilever": 0.0, "swing-seat": 0.0}
    for e in els:
        if e.bone in ("site", "pool-water"):
            continue
        m = volume(e) * DENSITY[e.mat]
        if e.bone == "swing-seat":
            out["swing-seat"] += m
            continue
        b = bbox(e)
        zc = (b[4] + b[5]) / 2
        x0, x1 = b[0], max(b[1], b[0] + 1e-6)
        cuts = [(x0, min(x1, X_GF_REAR), "north-overhang"), (max(x0, X_GF_REAR), min(x1, xg(zc)), "house"), (max(x0, xg(zc)), x1, "south-cantilever")]
        if b[3] <= Y_SOFFIT + 1e-6:
            cuts = [(x0, x1, "house")]
        for a, c, k in cuts:
            if c > a:
                out[k] += m * (c - a) / (x1 - x0)
    return out


def struct_solids(sc, els):
    st = []
    zi = HALF - WALL
    walls = (("west", -zi - T_CONC, -zi), ("spine", -0.125, 0.125), ("east", zi, zi + T_CONC))
    zones = (("north-overhang", lambda z: 0.0, lambda z: X_GF_REAR), ("house", lambda z: X_GF_REAR, xg), ("south-cantilever", xg, xn))

    def add(e, member, part, anchor=None):
        s = solid(e)
        s.update(member=member, part=part)
        if anchor:
            s["anchor"] = anchor
        st.append(s)

    y0, y1 = {50: (Y_SOFFIT, Y_PARAPET), 100: (Y_GF_CEIL, Y_ROOF_SLAB), 200: (Y_GF_CEIL, Y_ROOF_SLAB), 500: (Y_SOFFIT, Y_ROOF)}[sc]
    for bone, f0, f1 in zones:
        if sc <= 100:
            for nm, z0, z1 in walls:
                h0, h1 = (Y_GF_CEIL, Y_ROOF_SLAB) if nm == "spine" else (y0, y1)
                add(vp(f"beam-{bone}-{nm}", [(f0(z0), z0), (f1(z0), z0), (f1(z1), z1), (f0(z1), z1)], h0, h1, "concrete", 0.6), bone, "member")
            add(vp(f"slab-{bone}", [(f0(-zi), -zi), (f1(-zi), -zi), (f1(zi), zi), (f0(zi), zi)], Y_GF_CEIL, 3.23 if sc == 50 else Y_US, "concrete", 0.7), bone, "member")
            if sc == 50:
                add(vp(f"roof-slab-{bone}", [(f0(-zi), -zi), (f1(-zi), -zi), (f1(zi), zi), (f0(zi), zi)], Y_US_CEIL, Y_ROOF_SLAB, "concrete", 0.7), bone, "member")
        else:
            add(vp(f"girder-{bone}", [(f0(-zi), -zi - T_CONC), (f1(-zi - T_CONC), -zi - T_CONC), (f1(zi + T_CONC), zi + T_CONC), (f0(zi), zi + T_CONC)], y0, y1, "concrete", 0.6), bone, "member")
    tw = {50: T_CONC, 100: T_CONC, 200: WALL, 500: WALL}[sc]
    wb = {50: Y_SOIL_TOP, 100: Y_GF, 200: Y_SOIL_TOP, 500: Y_GF}[sc]
    add(vp("bearing-wall-north", rect(X_GF_REAR + WALL - tw, X_GF_REAR + WALL, -HALF + T_CONC, HALF - T_CONC), wb, Y_GF_CEIL, "concrete", 0.6), "house", "member")
    q = [(xg(-zi) - (WALL - tw) / SIN, -zi - T_CONC), (xg(zi) - (WALL - tw) / SIN, zi + T_CONC), (xg(zi) - SK, zi + T_CONC), (xg(-zi) - SK, -zi - T_CONC)]
    add(vp("bearing-wall-south", q, wb, Y_GF_CEIL, "concrete", 0.6), "house", "member")
    ft = Y_FOUND + {50: 0.5, 100: 0.5, 200: 0.6, 500: 0.7}[sc]
    fw = FOOTING if sc <= 100 else FOOTING - 0.2 if sc == 200 else FOOTING + 0.2
    add(vp("support-north", rect(X_GF_REAR + 0.35 - fw / 2, X_GF_REAR + 0.35 + fw / 2, -HALF, HALF), Y_FOUND, ft, "concrete", 0.5), "house", "support", "foundation-north")
    q = [(xg(-HALF) - 0.35 - fw / 2, -HALF), (xg(-HALF) - 0.35 + fw / 2, -HALF), (xg(HALF) - 0.35 + fw / 2, HALF), (xg(HALF) - 0.35 - fw / 2, HALF)]
    add(vp("support-south", q, Y_FOUND, ft, "concrete", 0.5), "house", "support", "foundation-south")
    for nm, x in (("north", lambda z: X_GF_REAR), ("south", lambda z: xg(z) - SK)):
        add(vp(f"stem-{nm}", [(x(-HALF), -HALF), (x(-HALF) + SK, -HALF), (x(HALF) + SK, HALF), (x(HALF), HALF)], ft, wb, "concrete", 0.55), "house", "member")
    st.append({"id": "member-site", "of": "terrain-subsoil", "member": "site", "part": "member"})
    st.append({"id": "member-pool-water", "of": "pool-water", "member": "pool-water", "part": "member"})
    st.append({"id": "member-sliding-door", "of": "sliding-door-leaf", "member": "sliding-door", "part": "member"})
    ids = {e.id for e in els}
    for s in ("west", "east"):
        if f"swing-rope-{s}" in ids:
            st.append({"id": f"member-swing-rope-{s}", "of": f"swing-rope-{s}", "member": "swing-seat", "part": "member"})
            if f"swing-hanger-{s}" in ids:
                st.append({"id": f"joint-swing-hanger-{s}", "of": f"swing-hanger-{s}", "member": "south-cantilever", "part": "joint"})
    if "swing-seat" in ids:
        st.append({"id": "member-swing-seat", "of": "swing-seat", "member": "swing-seat", "part": "member"})
    return st


def facade_area(fac, region):
    a = 0.0
    for f in fac:
        if f["region"] != region or f.get("glass"):
            continue
        a += math.dist(f["p0"], f["p1"]) * (f["y1"] - max(f["y0"], 0.0))
        e = f.get("edge") or Edge(f["p0"], f["p1"])
        for o in f["ops"]:
            a -= math.dist(e.pt(o[0], 0), e.pt(o[1], 0)) * (o[3] - o[2])
    return a


def glazing_area(fac):
    a = 0.0
    for f in fac:
        e = f.get("edge") or Edge(f["p0"], f["p1"])
        for o in f["ops"]:
            if o[4] in ("win", "gdoor", "slide"):
                a += math.dist(e.pt(o[0], 0), e.pt(o[1], 0)) * (o[3] - o[2])
    return a


# ───────────────────────────── document ─────────────────────────────
REF = {
    "en-1991-1-1": "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight and imposed loads (category A floors 2.0 kN/m2, balconies 4.0 kN/m2, category C4 areas for physical activities 5.0 kN/m2; reinforced concrete 25 kN/m3).",
    "en-1991-1-3": "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m2 on a flat roof).",
    "en-1991-1-4": "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m2).",
    "en-1992-1-1": "EN 1992-1-1:2004 Eurocode 2, Part 1-1: C30/37, E_cm = 33 GPa; deflection limit span/250 under quasi-permanent load (7.4.1); deep beams and wall beams.",
    "en-10210-2": "EN 10210-2:2006 Hot finished structural hollow sections: CHS 114.3 x 5.0 (13.5 kg/m), CHS 168.3 x 6.3 (25.2 kg/m), CHS 60.3 x 3.2 (4.51 kg/m), S355.",
    "en-iso-6946": "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance (surface resistances 0.13 and 0.04 m2K/W; layered walls and roofs).",
    "en-673": "EN 673:2011 Glass in building, determination of thermal transmittance: triple glazing 4-18-4-18-4 with argon and two low-e coatings, U_g about 0.6 W/m2K.",
    "din-18065": "DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, step rule 2R + G = 590 to 650 mm, clear width 1.0 m in dwellings.",
    "fa-pitch-sizes": "The Football Association: Guide to pitch and goalpost dimensions; small-sided five-a-side pitches from 25 x 16 m down to compact courts, futsal goals 3 x 2 m; here a compact 20 x 12 m court.",
    "en-15288-1": "EN 15288-1:2018 Swimming pools, safety requirements for design (pool steps, surrounds); plunge pool 4.0 x 2.4 m, 1.35 m deep.",
    "ral-5018": "RAL 5018 Turquoise blue, RAL Classic colour collection.",
    "en-1176-2": "EN 1176-2:2017 Playground equipment, swings: ground clearance of the seat at rest at least 350 mm, here 470 mm.",
    "heat-pump-catalogues": "Manufacturers' catalogues of brine-to-water heat pumps of 10 to 12 kW heating capacity: electrical input 2.5 to 3.5 kW; pool filter pumps 0.55 to 0.75 kW.",
}


def material(id, en, de, eps, sol, rho, lam, cp, E=None, ref="en-iso-6946"):
    m = {"id": id, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": sol, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp}
    if E:
        m["elasticModulusPa"] = E
    m.update(source="literature", reference=ref)
    return m


MATERIALS = [
    material("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.93, 0.65, 2500, 2.3, 880, 33e9, "en-1992-1-1"),
    material("insulation", "Mineral wool insulation", "Mineralwolldämmung", 0.9, 0.6, 60, 0.035, 1030),
    material("render", "White mineral render on carrier board", "Weisser mineralischer Putz auf Trägerplatte", 0.9, 0.3, 1400, 0.87, 1000),
    material("partition", "Lightweight partition wall", "Leichte Trennwand", 0.9, 0.4, 1000, 0.4, 1000),
    material("screed", "Floor screed with finish", "Estrich mit Belag", 0.9, 0.6, 2000, 1.4, 1000),
    material("glass", "Triple glazing unit 4-18-4-18-4", "Dreifach-Isolierverglasung 4-18-4-18-4", 0.84, 0.12, 625, 0.032, 750, 70e9, "en-673"),
    material("timber", "Larch timber", "Lärchenholz", 0.9, 0.6, 500, 0.13, 1600, 11e9),
    material("steel", "Structural steel S355, galvanised", "Baustahl S355, verzinkt", 0.3, 0.5, 7850, 50, 480, 210e9, "en-10210-2"),
    material("steel-turquoise", "Steel tube S355, coated turquoise blue RAL 5018", "Stahlrohr S355, türkisblau RAL 5018 beschichtet", 0.9, 0.55, 7850, 50, 480, 210e9, "ral-5018"),
    material("steel-white", "Steel tube, coated white", "Stahlrohr, weiss beschichtet", 0.9, 0.25, 7850, 50, 480, 210e9, "en-10210-2"),
    material("aluminium", "Aluminium sheet, anodised", "Aluminiumblech, eloxiert", 0.8, 0.4, 2700, 160, 880, 70e9),
    material("net", "Knotless polypropylene ball-stop net, mesh 100 mm", "Knotenloses Ballfangnetz aus Polypropylen, Masche 100 mm", 0.9, 0.5, 30, 0.2, 1900),
    material("rope", "Polyester rope 16 mm", "Polyesterseil 16 mm", 0.9, 0.5, 1100, 0.2, 1300),
    material("roof-turf", "Artificial turf on shock pad over the roof build-up", "Kunstrasen auf Elastikschicht über dem Dachaufbau", 0.95, 0.75, 1200, 0.4, 1400),
    material("roof-gravel", "Gravel ballast over the roof build-up", "Kiesschüttung über dem Dachaufbau", 0.92, 0.6, 1800, 0.7, 900),
    material("soil", "Subsoil", "Baugrund", 0.94, 0.7, 1800, 1.5, 1200),
    material("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.96, 0.75, 1500, 1.0, 1500),
    material("gravel", "Gravel surface", "Kiesbelag", 0.92, 0.6, 1800, 0.7, 900),
    material("paving", "Concrete paving", "Betonpflaster", 0.93, 0.65, 2300, 1.6, 900),
    material("water", "Pool water", "Beckenwasser", 0.96, 0.9, 1000, 0.6, 4180),
]


def layer(id, en, de, kind, mat, t, lam):
    m = next(x for x in MATERIALS if x["id"] == mat)
    return {"id": id, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": round(t / lam, 3), "heatCapacityJM2K": round(m["densityKgM3"] * m["specificHeatJKgK"] * t), "source": "literature", "reference": "en-iso-6946"}


WALL_LAYERS = [layer("concrete", "Concrete 200 mm", "Beton 200 mm", "masonry", "concrete", T_CONC, 2.3), layer("insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "insulation", T_INS, 0.035), layer("render", "Render on board 40 mm", "Putz auf Platte 40 mm", "shell", "render", T_CLAD, 0.87)]
ROOF_LAYERS = [layer("slab", "Concrete slab 300 mm", "Betondecke 300 mm", "masonry", "concrete", 0.30, 2.3), layer("insulation", "Insulation 200 mm", "Dämmung 200 mm", "insulation", "insulation", 0.20, 0.035), layer("turf", "Turf build-up 50 mm", "Rasenaufbau 50 mm", "polymer", "roof-turf", 0.05, 0.4)]
SOFFIT_LAYERS = [layer("slab", "Concrete slab 280 mm", "Betondecke 280 mm", "masonry", "concrete", 0.28, 2.3), layer("insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "insulation", 0.16, 0.035), layer("cladding", "Soffit board 40 mm", "Untersichtplatte 40 mm", "shell", "render", 0.04, 0.87)]
GLASS_LAYERS = [dict(layer("unit", "Triple glazing unit 48 mm", "Dreifachverglasung 48 mm", "glass", "glass", PANE_T, 0.032), reference="en-673")]


def regions(area_of):
    def reg(id, en, de, kind, model, mat, geo, sky, layers, cap, length, ref="en-iso-6946", **kw):
        r = {"id": id, "title": T(en, de), "kind": kind, "model": model, "material": mat, "areaM2": round(area_of[id], 2), "characteristicLengthM": length, "geometry": geo, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": cap}
        r.update(kw)
        r.update(source="authored-estimate", reference=ref)
        return r

    cond = {"conditioned": {"interiorTempC": 21, "interiorFilmM2KW": 0.13}}
    wc = sum(l["heatCapacityJM2K"] for l in WALL_LAYERS)
    return [
        reg("roof", "Roof with the football pitch and the annex roof", "Dach mit dem Fussballfeld und Anbaudach", "surface", "conditioned", "roof-turf", "horizontal-plate-up", 0.9, ROOF_LAYERS, sum(l["heatCapacityJM2K"] for l in ROOF_LAYERS), 15.0, **cond),
        reg("wall-west", "West walls (street side, bridge wall with tiny windows)", "Westwände (Strassenseite, Brückenwand mit kleinen Fenstern)", "wall", "conditioned", "render", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-east", "East walls (garden side, bridge wall and annex)", "Ostwände (Gartenseite, Brückenwand und Anbau)", "wall", "conditioned", "render", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-north", "North walls (rear garden)", "Nordwände (hinterer Garten)", "wall", "conditioned", "render", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-south", "South walls (entrance wall, nose parapet and spine fin)", "Südwände (Eingangswand, Brüstung der Nase und Wandscheibe)", "wall", "conditioned", "render", "vertical-plate", 0.5, WALL_LAYERS, wc, 3.0, **cond),
        reg("glazing", "Triple glazing (U about 0.6 W/m2K)", "Dreifachverglasung (U etwa 0,6 W/m2K)", "glazing", "conditioned", "glass", "vertical-plate", 0.5, GLASS_LAYERS, GLASS_LAYERS[0]["heatCapacityJM2K"], 2.5, "en-673", **cond),
        reg("soffit", "Exposed floor of the upper storey: cantilever soffit, north overhang and loggia deck", "Freiliegende Decke des Obergeschosses: Untersicht der Auskragung, Nordüberstand und Loggiaboden", "surface", "conditioned", "render", "horizontal-plate-down", 0.0, SOFFIT_LAYERS, sum(l["heatCapacityJM2K"] for l in SOFFIT_LAYERS), 8.0, **cond),
        reg("terrain", "Terrain: lawn, forecourt, pool terrace and street", "Gelände: Rasen, Vorplatz, Poolterrasse und Strasse", "surface", "passive", "lawn", "horizontal-plate-up", 0.85, [], 300000, 30.0),
        reg("pool-water", "Plunge pool water, heated to 26 degC", "Wasser des Tauchbeckens, auf 26 °C beheizt", "water", "fixed", "water", "horizontal-plate-up", 0.8, [], 4180000, 3.0, "en-15288-1", fixed={"surfaceTempC": 26}),
        reg("heat-pump", "Brine heat pump in the technical room (electrical input 3 kW)", "Sole-Wärmepumpe im Technikraum (elektrische Aufnahme 3 kW)", "surface", "operating", "steel", "vertical-plate", 0.0, [], 4000, 1.8, "heat-pump-catalogues", operating={"key": "heat-pump", "heatW": 250}, ratedPowerW=3000, ratedPowerBasis="electrical-input"),
        reg("pool-pump", "Pool filter pump in the technical room (0.75 kW)", "Pool-Filterpumpe im Technikraum (0,75 kW)", "surface", "operating", "steel", "vertical-plate", 0.0, [], 4000, 0.5, "heat-pump-catalogues", operating={"key": "pool-pump", "heatW": 150}, ratedPowerW=750, ratedPowerBasis="electrical-input"),
        reg("lighting", "LED light channel under the cantilever (house lighting 1.2 kW in total)", "LED-Lichtkanal unter der Auskragung (Hausbeleuchtung gesamt 1,2 kW)", "lamp", "operating", "aluminium", "horizontal-plate-down", 0.0, [], 2000, 0.1, "heat-pump-catalogues", operating={"key": "lighting", "heatW": 120}, ratedPowerW=1200, ratedPowerBasis="electrical-input"),
    ]


SUN = {"roof": 1.0, "wall-west": 0.1, "wall-east": 0.6, "wall-north": 0.0, "wall-south": 0.5, "glazing": 0.5, "soffit": 0.0, "terrain": 0.7, "pool-water": 0.8, "heat-pump": 0.0, "pool-pump": 0.0, "lighting": 0.0}


def binding(light=0, sun=None):
    return {"regions": {k: {"exposedFraction": 1, "sunlitFraction": (sun or SUN)[k]} for k in SUN}, "emitters": {}, "operating": {"heat-pump": 1, "pool-pump": 1, "lighting": light}}


def dist(id, en, de, kind, bone, a, b, w, ref):
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": {"bone": bone, "fromM": a, "toM": b, "wxNPerM": 0, "wyNPerM": -round(w)}, "source": "literature", "reference": ref}


def poses():
    lc = (LIVE_COURT + (LIVE_FLOOR * (CANT - 3.2) + LIVE_LOGGIA * 3.2) / CANT) * WIDTH
    lb = (LIVE_COURT + LIVE_FLOOR) * WIDTH
    L = XF - X_GF_REAR

    def pose(id, en, de, den, dde, bones=None, loads=None, light=0):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": binding(light), "loads": loads or []}

    live = [dist("live-cantilever", "Imposed load on the cantilever: court 5.0, floor 2.0, loggia 4.0 kN/m2", "Nutzlast auf der Auskragung: Spielfeld 5,0, Geschoss 2,0, Loggia 4,0 kN/m2", "live", "south-cantilever", 0, CANT, lc, "en-1991-1-1"), dist("live-back-span", "Imposed load on the back span: court 5.0 and floor 2.0 kN/m2", "Nutzlast auf dem Rückfeld: Spielfeld 5,0 und Geschoss 2,0 kN/m2", "live", "house", 0, L, lb, "en-1991-1-1"), dist("live-overhang", "Imposed load on the north overhang", "Nutzlast auf dem Nordüberstand", "live", "north-overhang", 0, X_GF_REAR, lb, "en-1991-1-1")]
    snow = [dist(f"snow-{k}", "Snow 1.0 kN/m2 on the roof", "Schnee 1,0 kN/m2 auf dem Dach", "snow", b, 0, l, SNOW * WIDTH, "en-1991-1-3") for k, b, l in (("cantilever", "south-cantilever", CANT), ("back-span", "house", L), ("overhang", "north-overhang", X_GF_REAR))]
    wind = [
        {"id": "wind-upper", "kind": "wind", "title": T("Wind 0.6 kN/m2 on the glazed south front of the upper storey", "Wind 0,6 kN/m2 auf die verglaste Südfront des Obergeschosses"), "anchor": "wind-upper", "fxN": -round(WIND * WIDTH * (Y_PARAPET - Y_SOFFIT)), "fyN": 0, "source": "literature", "reference": "en-1991-1-4"},
        {"id": "wind-ground", "kind": "wind", "title": T("Wind 0.6 kN/m2 on the entrance wall", "Wind 0,6 kN/m2 auf die Eingangswand"), "anchor": "wind-ground", "fxN": -round(WIND * WIDTH * Y_SOFFIT), "fyN": 0, "source": "literature", "reference": "en-1991-1-4"},
    ]
    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight; sliding glazing closed, swing at rest.", "Das Haus unter Eigengewicht; Schiebeverglasung geschlossen, Schaukel in Ruhe."),
        pose("live-load", "Imposed load", "Nutzlast", "Imposed loads of EN 1991-1-1: 2.0 kN/m2 on the floors, 4.0 kN/m2 on the loggia and 5.0 kN/m2 on the rooftop pitch, over the full 15.2 m width.", "Nutzlasten nach EN 1991-1-1: 2,0 kN/m2 auf den Geschossen, 4,0 kN/m2 auf der Loggia und 5,0 kN/m2 auf dem Spielfeld, über die volle Breite von 15,2 m.", loads=live),
        pose("snow", "Snow", "Schnee", "Illustrative lowland snow load of 1.0 kN/m2 on the flat roof.", "Beispielhafte Flachland-Schneelast von 1,0 kN/m2 auf dem Flachdach.", loads=snow),
        pose("wind", "Wind", "Wind", "Illustrative peak velocity pressure of 0.6 kN/m2 from the south on the glazed front and the entrance wall.", "Beispielhafter Böengeschwindigkeitsdruck von 0,6 kN/m2 aus Süden auf Glasfront und Eingangswand.", loads=wind),
        pose("glazing-open", "Sliding glazing open", "Schiebeverglasung offen", "The sliding leaf of the living room glazing has run 2.4 m along its track in front of the fixed leaf; light channel on.", "Der Schiebeflügel der Wohnzimmerverglasung ist 2,4 m in seiner Schiene vor den festen Flügel gefahren; Lichtkanal an.", bones={"sliding-door": {"dx": 2.4}}, light=1),
        pose("swing-out", "Swing at its turning point", "Schaukel im Umkehrpunkt", "The swing under the cantilever at 25 degrees from the vertical.", "Die Schaukel unter der Auskragung bei 25 Grad aus der Lotrechten.", bones={"swing-seat": {"angleDeg": 25}}),
    ]


def clips():
    period = round(2 * math.pi * math.sqrt(SWING_ROPE / 9.81), 2)

    def clip(id, en, de, den, dde, dur, loop, keys, phases, events, tracks):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}

    day = {"roof": [0.2, 1, 1, 1, 0.2], "wall-east": [0.9, 0.7, 0.1, 0, 0], "wall-south": [0.2, 0.6, 0.9, 0.6, 0.2], "wall-west": [0, 0, 0.1, 0.7, 0.9], "glazing": [0.3, 0.5, 0.7, 0.5, 0.3], "terrain": [0.3, 0.7, 0.9, 0.7, 0.3], "pool-water": [0.9, 0.9, 0.6, 0.1, 0]}
    return [
        clip("sun-and-shade", "Sun and shade over a day", "Sonne und Schatten über einen Tag", "The sun travels from the east over the south to the west: the east walls and the pool lose the sun, the glazed south front peaks at noon, the street side gains it in the evening.", "Die Sonne wandert von Osten über Süden nach Westen: Ostwände und Pool verlieren die Sonne, die verglaste Südfront hat mittags ihr Maximum, die Strassenseite gewinnt sie am Abend.", 12, False, [{"t": 0, "pose": "self-weight", "ease": "linear"}, {"t": 12, "pose": "self-weight", "ease": "linear"}], [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}], [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}], [{"target": f"region:{k}:sunlitFraction", "ease": "smooth", "keys": [{"t": 3 * i, "v": v} for i, v in enumerate(vs)]} for k, vs in day.items()]),
        clip("swing", "Swing", "Schaukeln", f"The swing is a pendulum of {SWING_ROPE} m: one period of {period} s between plus and minus 25 degrees.", f"Die Schaukel ist ein Pendel von {SWING_ROPE} m: eine Periode von {period} s zwischen plus und minus 25 Grad.", period, True, [{"t": 0, "pose": "swing-out", "ease": "smooth"}, {"t": round(period / 2, 3), "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": -25}}}, {"t": period, "pose": "swing-out", "ease": "smooth"}], [{"id": "back", "fromS": 0, "toS": round(period / 2, 3), "title": T("Backward", "Zurück")}, {"id": "forth", "fromS": round(period / 2, 3), "toS": period, "title": T("Forward", "Vor")}], [{"t": round(period / 4, 3), "kind": "motion", "title": T("Through the vertical", "Durch die Lotrechte")}], []),
        clip("doors-open", "Sliding glazing opens", "Schiebeverglasung öffnet", "The sliding leaf of the living room glazing runs 2.4 m in its track.", "Der Schiebeflügel der Wohnzimmerverglasung fährt 2,4 m in seiner Schiene.", 5, False, [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 4, "pose": "glazing-open", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}], [{"id": "slide", "fromS": 0, "toS": 4, "title": T("Slide", "Schieben")}, {"id": "open", "fromS": 4, "toS": 5, "title": T("Open", "Offen")}], [{"t": 4, "kind": "motion", "title": T("Fully open", "Ganz offen")}], []),
        clip("load-ramp", "Imposed load ramps up", "Nutzlast baut sich auf", "The imposed load on the cantilever, the back span and the overhang rises smoothly from zero to its full value and holds.", "Die Nutzlast auf Auskragung, Rückfeld und Überstand steigt weich von null auf den vollen Wert und hält.", 6, False, [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], [{"t": 4, "kind": "load-on", "title": T("Full imposed load", "Volle Nutzlast")}], [{"target": f"load:{k}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for k in ("live-cantilever", "live-back-span", "live-overhang")]),
    ]


def rig(m):
    L = XF - X_GF_REAR
    sec = {"areaM2": round(BEAM_A, 3), "secondMomentM4": round(BEAM_I * STIFF, 3), "extremeFibreM": round((Y_PARAPET - Y_SOFFIT) / 2, 3), "material": "concrete", "title": T("Three wall beams (two 200 mm bridge walls 5.1 m deep, one 250 mm spine wall 3.55 m deep), 35 % of the gross stiffness for cracking, creep and the window perforation", "Drei Wandträger (zwei 200-mm-Brückenwände 5,1 m hoch, eine 250-mm-Mittelwand 3,55 m hoch), 35 % der Bruttosteifigkeit für Rissbildung, Kriechen und die Fensterlochung")}

    def mass(kg, l):
        return {"kg": round(kg), "comX": round(l / 2, 3), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "en-1991-1-1"}

    fixed = {"type": "fixed"}
    return {"kind": "structural", "root": "site", "bones": [
        {"id": "site", "parent": None, "title": T("Site: terrain, streets and pool (fixed root, not part of the mass)", "Grundstück: Gelände, Strassen und Pool (feste Wurzel, nicht Teil der Masse)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": round(xo(SITE_Z0), 3), "joint": fixed},
        {"id": "house", "parent": "site", "title": T("House: ground floor and the back span of the wall beams between the two bearing walls", "Haus: Erdgeschoss und das Rückfeld der Wandträger zwischen den beiden tragenden Wänden"), "x": X_GF_REAR, "y": 4.85, "angleDeg": 0, "lengthM": round(L, 3), "joint": fixed, "mass": mass(m["house"], L), "section": sec},
        {"id": "south-cantilever", "parent": "house", "title": T("South cantilever of 8 m over carport and entrance", "Südauskragung von 8 m über Carport und Eingang"), "x": round(L, 3), "y": 0, "angleDeg": 0, "lengthM": CANT, "joint": fixed, "mass": mass(m["south-cantilever"], CANT), "section": sec},
        {"id": "north-overhang", "parent": "house", "title": T("North overhang of 3 m over the garden terrace", "Nordüberstand von 3 m über der Gartenterrasse"), "x": 0, "y": 0, "angleDeg": 180, "lengthM": X_GF_REAR, "joint": fixed, "mass": mass(m["north-overhang"], X_GF_REAR), "section": sec},
        {"id": "swing-seat", "parent": "south-cantilever", "title": T("Swing: pendulum under the cantilever", "Schaukel: Pendel unter der Auskragung"), "x": round(SWING[0] - XF, 3), "y": round(Y_SOFFIT - 4.85, 3), "z": SWING[1], "angleDeg": -90, "lengthM": SWING_ROPE, "joint": {"type": "revolute", "minDeg": -40, "maxDeg": 40}, "mass": {"kg": round(m["swing-seat"], 1), "comX": 2.2, "comY": 0, "distribution": "point", "source": "authored-estimate", "reference": "en-1176-2"}},
        {"id": "sliding-door", "parent": "house", "title": T("Sliding leaf of the living room glazing", "Schiebeflügel der Wohnzimmerverglasung"), "x": round(SLIDE[0] - X_GF_REAR, 3), "y": round(Y_GF - 4.85, 3), "z": round(HALF - 0.16, 3), "angleDeg": 0, "lengthM": 2.55, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 2.4}},
        {"id": "pool-water", "parent": "site", "title": T("Pool water", "Beckenwasser"), "x": POOL_W[0], "y": POOL_LEVEL, "z": POOL_W[2], "angleDeg": 0, "lengthM": POOL_W[1] - POOL_W[0], "joint": fixed},
    ]}


ANCHORS = [
    {"id": "foundation-north", "bone": "house", "x": 0.35, "y": round(Y_FOUND - 4.85, 3), "kind": "support", "title": T("Strip foundation under the north bearing wall, pin", "Streifenfundament unter der nördlichen tragenden Wand, Festlager"), "support": "pin", "footprintLengthM": FOOTING, "footprintWidthM": WIDTH},
    {"id": "foundation-south", "bone": "house", "x": round(XF - X_GF_REAR - 0.35, 3), "y": round(Y_FOUND - 4.85, 3), "kind": "support", "title": T("Strip foundation under the entrance wall, roller", "Streifenfundament unter der Eingangswand, Rollenlager"), "support": "roller", "normalDeg": 90, "footprintLengthM": FOOTING, "footprintWidthM": WIDTH},
    {"id": "wind-upper", "bone": "south-cantilever", "x": CANT, "y": 0.45, "kind": "load", "title": T("Wind resultant on the south front of the upper storey", "Windresultierende auf der Südfront des Obergeschosses")},
    {"id": "wind-ground", "bone": "house", "x": round(XF - X_GF_REAR, 3), "y": round(Y_SOFFIT / 2 - 4.85, 3), "kind": "load", "title": T("Wind resultant on the entrance wall", "Windresultierende auf der Eingangswand")},
]

HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.6, 0.1), ("insulation", "Insulation", "Dämmung", "cross", 45, 1.2, 0.1), ("soil", "Ground", "Erdreich", "stipple", 0, 1.5, 0.1), ("timber", "Timber", "Holz", "lines", 0, 0.8, 0.1), ("gravel", "Gravel", "Kies", "dots", 0, 1.2, 0.1), ("partition", "Lightweight wall", "Leichtwand", "lines", 135, 1.0, 0.1)],
    100: [("insulation", "Insulation", "Dämmung", "cross", 45, 0.9, 0.1), ("soil", "Ground", "Erdreich", "stipple", 0, 1.5, 0.1), ("timber", "Timber", "Holz", "lines", 0, 0.8, 0.1), ("gravel", "Gravel", "Kies", "dots", 0, 1.2, 0.1), ("partition", "Lightweight wall", "Leichtwand", "lines", 135, 0.8, 0.1), ("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.0, 0.1)],
    200: [],
    500: [],
}

ELEVATIONS = [
    ("elevation-west", "E", "forward", "West elevation (side street)", "Westansicht (Seitenstrasse)"),
    ("elevation-east", "E", "reverse", "East elevation (pool garden)", "Ostansicht (Poolgarten)"),
    ("elevation-south", "F", "forward", "South elevation (corner street, cantilever)", "Südansicht (Eckstrasse, Auskragung)"),
    ("elevation-north", "F", "reverse", "North elevation (rear garden)", "Nordansicht (hinterer Garten)"),
]
VIEWPOINT = {"E": "elevation", "F": "front", "P": "plan"}
STOREYS = [("ground-floor", "Ground floor", "Erdgeschoss", Y_GF, Y_US - Y_GF), ("upper-floor", "Upper floor", "Obergeschoss", Y_US, Y_ROOF - Y_US)]


SECTIONS = (("section-a", "z", SEC_A, "Longitudinal section A-A through the main stair and the cantilever", "Längsschnitt A-A durch Haupttreppe und Auskragung"), ("section-b", "x", SEC_B, "Cross section B-B through the main stair", "Querschnitt B-B durch die Haupttreppe"), ("section-c", "x", SEC_C, "Cross section C-C through the cantilever and the spiral stair", "Querschnitt C-C durch Auskragung und Wendeltreppe"))


def drawings(els, fac, sc):
    out = []

    def add(id, kind, en, de, sh, facing="forward", section=None, storey=None):
        d = {"id": id, "kind": kind, "title": T(en, de), "viewpoint": VIEWPOINT[sh.view], "facing": facing}
        if section:
            d["section"] = {"plane": section[0], "label": T(section[1], section[2]), "retained": "far"}
        if storey:
            d["storey"] = storey
        d["geometry"] = sh.out()
        out.append(d)

    cut_els = els
    for sid, en, de, lvl, _ in STOREYS:
        sh = floor_plan(cut_els, lvl + 1.0, lvl - 0.05, sc)
        plan_notes(sh, sid, cut_els, sc)
        add(f"{sid}-plan", "floor-plan", f"{en} plan", f"Grundriss {de}", sh, section=(round(lvl + 1.0, 3), en, de), storey=sid)
    for id, ax, c, en, de in SECTIONS if sc < 500 else SECTIONS[:1]:
        sh = section(cut_els, ax, c, sc)
        section_notes(sh, sh.view, sc)
        add(id, "section", en, de, sh, section=(c, id[-1].upper() + "-" + id[-1].upper(), id[-1].upper() + "-" + id[-1].upper()))
    if sc < 500:
        sh = top_view(els, sc, True)
        site_lines(sh, sc)
        section_marks(sh, sc)
        north_arrow(sh, SITE_X0 + 3.0, SITE_Z1 - 3.0)
        px, th = FENCE_X[0] + 4.5 * (FENCE_X[1] - FENCE_X[0]) / (RIBS - 1), TEXT_MM * sc / 1000
        sh.text("pitch-name", px, 3.0 + 0.3 * th, "Sports pitch", "Sportplatz")
        sh.text("pitch-size", px, 3.0 - 0.3 * th - 0.8 * AREA_MM * sc / 1000, "20 × 12 m", "20 × 12 m", size=AREA_MM)
        add("roof-plan", "roof-plan", "Roof plan with the football pitch", "Dachaufsicht mit dem Fussballfeld", sh)
    else:
        sh = top_view(els, sc, True)
        site_lines(sh, sc)
        north_arrow(sh, SITE_X0 + 4.0, SITE_Z1 - 4.0, 2.0)
        sh.line("access-arrow", [(xk(-1.4) - 0.5, -1.4), (xg(-1.4) + 1.0, -1.4)], 2e5, "detail")
        sh.line("access-arrow-head", [(xg(-1.4) + 2.5, -2.0), (xg(-1.4) + 1.0, -1.4), (xg(-1.4) + 2.5, -0.8)], 2e5, "detail")
        th = TEXT_MM * sc / 1000
        sh.text("site-name", SITE_X0 + 8.0, SITE_Z1 - 4.0, "Corner House with Football Roof", "Eckhaus mit Fussballdach", anchor="start")
        sh.text("north-letter", SITE_X0 + 4.0, SITE_Z1 - 7.6, "N", "N")
        level_mark(sh, "level-garden", SITE_X0 + 10.0, SITE_Z1 - 7.5, 0.6 * th, value=0.0)
        level_mark(sh, "level-roof", (PITCH[0] + PITCH[1]) / 2 + 5.65, 3.0, 0.6 * th, value=Y_ROOF)
        add("site-plan", "site-plan", "Site plan", "Lageplan", sh)
    for id, v, facing, en, de in ELEVATIONS:
        sh = elevation(els, fac, v, facing, sc, True)
        section_notes(sh, v, sc, facing == "reverse")
        add(id, "elevation", en, de, sh, facing)
    return out


REP_DECISIONS = {
    50: ("1:50: walls in their three layers (render, insulation, concrete), every pane, the tiny windows of the bridge walls one by one, door leaves, every tread of both stairs, copings, the goals with stays, 48-segment ribs.", "1:50: Wände in drei Schichten (Putz, Dämmung, Beton), jede Scheibe, die kleinen Fenster der Brückenwände einzeln, Türblätter, jede Stufe beider Treppen, Abdeckungen, Tore mit Streben, Rippen in 48 Segmenten."),
    100: ("1:100: walls in two layers (insulation with finish, concrete), panes, stepped stairs, copings, goals, 32-segment ribs; door leaves and floor finishes are merged.", "1:100: Wände in zwei Schichten (Dämmung mit Putz, Beton), Scheiben, gestufte Treppen, Abdeckungen, Tore, Rippen in 32 Segmenten; Türblätter und Bodenbeläge sind zusammengefasst."),
    200: ("1:200: walls as one solid, stair as a ramp, spiral treads in pairs, goals as three tubes, 24-segment ribs.", "1:200: Wände als ein Körper, Treppe als Rampe, Wendelstufen paarweise, Tore als drei Rohre, Rippen in 24 Segmenten."),
    500: ("1:500: massing of two volumes with openings as recesses over solid cores, the seven ribs as single strokes, no goals, no swing, no interior.", "1:500: Massenmodell aus zwei Volumen mit Öffnungen als Nischen über vollen Kernen, die sieben Rippen als Einzelstriche, keine Tore, keine Schaukel, kein Inneres."),
}


def rep_decisions(sc):
    en, de = REP_DECISIONS[sc]
    return {
        "silhouette": T(en, de),
        "retained": T("The trapezoid upper storey with its 75 degree nose and 8 m cantilever, the ground floor with the pool annex, the parapet, the cage of seven turquoise ribs, the loggia with the spiral stair, and the site block with both streets, kerb, forecourt, lawns, pool terrace and pool.", "Das trapezförmige Obergeschoss mit 75-Grad-Nase und 8 m Auskragung, das Erdgeschoss mit Poolanbau, die Attika, der Käfig aus sieben türkisen Rippen, die Loggia mit Wendeltreppe und der Geländeblock mit beiden Strassen, Randstein, Vorplatz, Rasen, Poolterrasse und Pool."),
        "merged": T("An outer wall is one rectangle per facade with its openings on top; the terrain is drawn as the outline of each of its prisms; the net is one outline.", "Eine Aussenwand ist je Fassade ein Rechteck mit ihren Öffnungen darauf; das Gelände ist als Umriss jedes seiner Prismen gezeichnet; das Netz ist ein Umriss."),
        "omitted": T("Interior walls, slabs and the main stair are left out of the outside views; reveals, gutters, fixings, door hardware and the net mesh are not modelled; room names and dimension figures are not lettered because the shape grammar has no text.", "Innenwände, Decken und Haupttreppe fehlen in den Aussenansichten; Laibungen, Rinnen, Befestigungen, Beschläge und die Netzmaschen sind nicht modelliert; Raumnamen und Masszahlen sind nicht beschriftet, weil die Formgrammatik keinen Text kennt."),
        "thinElements": T("Ropes, the net, glass railings and the pipes below the printable width are single strokes or outlines at the minimum pen.", "Seile, Netz, Glasgeländer und die Rohre unter der druckbaren Breite sind Einzelstriche oder Umrisse im Mindeststift."),
        "hatching": T("Cut concrete is hatched at 45 degrees, insulation cross-hatched, ground stippled, timber lined and partitions lined at 135 degrees at 1:50 and 1:100; 1:200 and 1:500 use a solid dark poché.", "Geschnittener Beton ist unter 45 Grad schraffiert, Dämmung kreuzschraffiert, Erdreich gepunktet, Holz liniert und Leichtwände unter 135 Grad liniert bei 1:50 und 1:100; 1:200 und 1:500 nutzen eine volle dunkle Schnittfläche."),
        "styles": T("Realistic style; the ribs keep their turquoise blue RAL 5018 through the material and a mid tone.", "Realistischer Stil; die Rippen behalten ihr Türkisblau RAL 5018 über Material und mittleren Ton."),
        "overlays": T("Plans carry door swings, stair arrows and risers, fittings, dimension chains, the north arrow, the section markers and the outline of the storey above; sections and elevations carry level marks at ground, finished floors, roof, parapet and fence top and a height chain.", "Grundrisse tragen Türschläge, Treppenpfeile und Stufen, Einbauten, Massketten, Nordpfeil, Schnittmarken und den Umriss des Geschosses darüber; Schnitte und Ansichten tragen Höhenkoten an Gelände, Fertigböden, Dach, Attika und Zaunoberkante sowie eine Höhenkette."),
    }


VOL_DECISIONS = {
    50: ("Body for a 7.5 mm feature: three wall layers per facade as extrusions with the openings as holes (cells on the skew walls), 72 tiny panes as repeats, 19 + 19 stair steps, door leaves, 48-segment ribs of 114.3 mm.", "Body für 7,5 mm: drei Wandschichten je Fassade als Extrusionen mit Öffnungen als Löchern (Zellen an den schrägen Wänden), 72 kleine Scheiben als Wiederholung, 19 + 19 Stufen, Türblätter, Rippen 114,3 mm in 48 Segmenten."),
    100: ("Body for a 15 mm feature: two wall layers, panes, stepped stair, no door leaves, 32-segment ribs.", "Body für 15 mm: zwei Wandschichten, Scheiben, gestufte Treppe, keine Türblätter, Rippen in 32 Segmenten."),
    200: ("Body for a 30 mm feature: single wall layer, ramp stair, paired spiral treads, plain goals, 24-segment ribs.", "Body für 30 mm: eine Wandschicht, Rampentreppe, gepaarte Wendelstufen, schlichte Tore, Rippen in 24 Segmenten."),
    500: ("Body for a 75 mm feature: massing with solid cores behind the walls so that openings read as recesses; ribs in 16 segments.", "Body für 75 mm: Massenmodell mit vollen Kernen hinter den Wänden, sodass Öffnungen als Nischen lesbar sind; Rippen in 16 Segmenten."),
}


def area_table(fac):
    zi = HALF - WALL
    roof = abs(area(US)) + (X_ANNEX1 - ANNEX_X0) * (ANNEX_Z - HALF)
    a = {r: facade_area(fac, r) for r in ("wall-west", "wall-east", "wall-north", "wall-south")}
    a["wall-south"] += 2 * (xn(0.0) - xa(0.0)) * (Y_US_CEIL - Y_US) - 2 * 1.5 * 2.2
    a.update(roof=roof, glazing=glazing_area(fac), soffit=(XF - X_GF_REAR + CANT) * 0 + abs(area(US)) - abs(area(GF)) + (X_ANNEX1 - ANNEX_X0) * (ANNEX_Z - HALF), terrain=abs(area(SITE)) - abs(area(GF)), **{"pool-water": (POOL_W[1] - POOL_W[0]) * (POOL_W[3] - POOL_W[2]), "heat-pump": 2 * (0.7 + 0.6) * 1.8 + 0.42, "pool-pump": 2 * (0.6 + 0.4) * 0.4 + 0.24, "lighting": 0.0})
    return a


INNER = {"pool-water": ["-u", "+u", "-w", "+w", "-v"], "wall-west": ["+w"], "wall-east": ["-w"], "wall-north": ["+u"], "wall-south": ["-u"], "roof": ["-v"], "soffit": ["+v"]}
AREA_OVERRIDE = {"wall-east": 165.0, "wall-north": 110.0, "wall-south": 76.15, "heat-pump": 5.52, "pool-pump": 1.28, "lighting": 1.36}


def document():
    built = {sc: build(sc) for sc in (50, 100, 200, 500)}
    els50, fac50 = built[50]
    m = masses(els50)
    areas = area_table(fac50)
    lc = next(e for e in els50 if e.id == "light-channel")
    b = bbox(lc)
    areas["lighting"] = (b[1] - b[0]) * (2 * (b[3] - b[2]) + (b[5] - b[4]))
    areas.update(AREA_OVERRIDE)
    reps, vols = {}, {}
    ranges = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    for sc, (els, fac) in built.items():
        reps[str(sc)] = {
            "status": "authored", "denominator": sc, "validRange": {"minDenominator": ranges[sc][0], "maxDenominator": ranges[sc][1]}, "pens": PENS[sc],
            "hatches": [{"id": i, "title": T(en, de), "pattern": p, "angleDeg": a, "spacingMm": s, "penMm": w} for i, en, de, p, a, s, w in HATCHES[sc]],
            "geometry": {"elevation": elevation(els, fac, "E", "forward", sc).out(), "front": elevation(els, fac, "F", "forward", sc).out(), "plan": top_view(els, sc).out()},
            "drawings": drawings(els, fac, sc), "decisions": rep_decisions(sc),
        }
        th = []
        for e in els:
            if e.th and e.id not in THERMAL_MERGED[sc]:
                t = {"id": "th-" + e.id, "of": e.id, "region": e.th[0]}
                if e.th[1]:
                    t["layer"] = e.th[1]
                inner = e.faces or INNER.get(e.wall or e.th[0])
                if inner:
                    t["sectionFaces"] = inner
                th.append(t)
        vols[str(sc)] = {"status": "authored", "denominator": sc, "body": [solid(e) for e in els], "thermal": th, "structure": struct_solids(sc, els), "decisions": [T(*VOL_DECISIONS[sc]), T("Thermal: every envelope solid is referenced into its region (roof, four wall orientations, glazing, soffit, terrain, pool water, plant); structure: the three wall beams with the floor slab per bone (north overhang, back span, south cantilever), the two bearing walls and the two strip foundations as supports.", "Thermik: jeder Hüllkörper ist seiner Region zugewiesen (Dach, vier Wandrichtungen, Verglasung, Untersicht, Gelände, Poolwasser, Technik); Tragwerk: die drei Wandträger mit der Bodenplatte je Knochen (Nordüberstand, Rückfeld, Südauskragung), die zwei tragenden Wände und die zwei Streifenfundamente als Auflager.")]}
    xs = [p[0] for p in SITE]
    level = lambda en, de: [{"v": 0, "title": T("Off", "Aus")}, {"v": 1, "title": T(en, de)}]
    gfa = abs(area(GF)) + abs(area(US))
    asset = {
        "id": "corner-football-house", "category": "houses",
        "title": T("Corner House with Football Roof", "Eckhaus mit Fussballdach"),
        "summary": T("A two-storey single-family house on a street corner: its polygonal upper storey follows the 75 degree plot corner and cantilevers 8 m as a bridge wall with tiny windows over carport and entrance; the whole roof is a five-a-side football pitch of 20 x 12 m in a cage of curved turquoise pipes with a net; a swing hangs under the cantilever and a plunge pool lies in the side garden.", "Ein zweigeschossiges Einfamilienhaus an einer Strassenecke: Das polygonale Obergeschoss folgt der 75-Grad-Grundstücksecke und kragt als Brückenwand mit kleinen Fenstern 8 m über Carport und Eingang aus; das ganze Dach ist ein Kleinfeld-Fussballplatz von 20 x 12 m in einem Käfig aus geschwungenen türkisen Rohren mit Netz; unter der Auskragung hängt eine Schaukel, im Seitengarten liegt ein Tauchbecken."),
        "tags": [{"id": i, "title": T(en, de)} for i, en, de in (("house", "house", "Haus"), ("single-family", "single family", "Einfamilienhaus"), ("plain", "plain site", "ebenes Grundstück"), ("street-corner", "street corner", "Strassenecke"), ("cantilever", "cantilever", "Auskragung"), ("bridge-wall", "bridge wall", "Brückenwand"), ("flat-roof", "flat roof", "Flachdach"), ("rooftop-court", "rooftop court", "Sportfeld auf dem Dach"), ("football", "football", "Fussball"), ("pipes", "curved pipes", "geschwungene Rohre"), ("pool", "pool", "Pool"), ("swing", "swing", "Schaukel"), ("loggia", "loggia", "Loggia"), ("carport", "carport", "Carport"))],
        "provenance": {"author": "Semio staffage house authors (07)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": k, "citation": v} for k, v in REF.items()], "notes": T(f"Site block {round(max(xs) - min(xs), 2)} x {SITE_Z1 - SITE_Z0} m down to {Y_DATUM} m; y = 0 is the finished ground at the entrance, the ground floor lies at +0.15 m, the upper floor at +3.40 m, the pitch at +6.75 m. North is -x: the cantilever points south to the corner street, the side street runs along the west (-z). Dimensions and mass: the dimensions are those of the whole site model; the mass is the house without terrain and pool water.", f"Geländeblock {round(max(xs) - min(xs), 2)} x {SITE_Z1 - SITE_Z0} m bis {Y_DATUM} m; y = 0 ist das fertige Gelände am Eingang, das Erdgeschoss liegt auf +0,15 m, das Obergeschoss auf +3,40 m, das Spielfeld auf +6,75 m. Norden ist -x: die Auskragung zeigt nach Süden zur Eckstrasse, die Seitenstrasse verläuft im Westen (-z). Abmessungen und Masse: die Abmessungen gelten für das ganze Geländemodell; die Masse ist das Haus ohne Gelände und Poolwasser.")},
        "dimensions": {"heightM": round(Y_FENCE - Y_DATUM, 3), "widthM": round(max(xs) - min(xs), 3), "depthM": round(SITE_Z1 - SITE_Z0, 3), "massKg": round(sum(round(v, 1) if k == "swing-seat" else round(v) for k, v in m.items()), 1)},
        "materials": MATERIALS, "rig": rig(m), "anchors": ANCHORS, "representations": reps, "symbols": [], "poses": poses(), "clips": clips(),
        "thermal": {
            "environment": {"airTempC": 24, "meanRadiantTempC": 26, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325},
            "passengers": [],
            "operating": [{"id": "heat-pump", "title": T("Heat pump", "Wärmepumpe"), "levels": level("Rated", "Nennlast")}, {"id": "pool-pump", "title": T("Pool pump", "Poolpumpe"), "levels": level("Running", "In Betrieb")}, {"id": "lighting", "title": T("Lighting", "Beleuchtung"), "levels": level("On", "An")}],
            "regions": regions(areas), "emitters": [],
            "assumptions": [T("Walls, roof, soffit and glazing are conditioned elements with 21 degC inside: wall 200 mm concrete, 160 mm mineral wool and render (U about 0.21 W/m2K), roof 300 mm concrete, 200 mm insulation and turf build-up (U about 0.17), soffit 160 mm mineral wool (U about 0.21), triple glazing U about 0.6 W/m2K (EN 673).", "Wände, Dach, Untersicht und Verglasung sind konditionierte Bauteile mit 21 °C innen: Wand 200 mm Beton, 160 mm Mineralwolle und Putz (U etwa 0,21 W/m2K), Dach 300 mm Beton, 200 mm Dämmung und Rasenaufbau (U etwa 0,17), Untersicht 160 mm Mineralwolle (U etwa 0,21), Dreifachverglasung U etwa 0,6 W/m2K (EN 673)."), T("Installed power: brine heat pump 3.0 kW electrical input (about 11 kW heat), pool filter pump 0.75 kW, lighting 1.2 kW, all estimates from manufacturers' catalogues; the casing heat of the machines is 5 to 20 % of their input. The pool is held at 26 degC.", "Installierte Leistung: Sole-Wärmepumpe 3,0 kW elektrische Aufnahme (etwa 11 kW Wärme), Pool-Filterpumpe 0,75 kW, Beleuchtung 1,2 kW, alles Schätzwerte nach Herstellerkatalogen; die Gehäusewärme der Maschinen beträgt 5 bis 20 % ihrer Aufnahme. Der Pool wird auf 26 °C gehalten.")],
        },
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-north", "foundation-south"], "clinical": False, "assumptions": [
            T(f"The upper storey is a bridge: two 200 mm reinforced concrete side walls from the soffit to the top of the parapet ({Y_PARAPET - Y_SOFFIT:.1f} m deep, pierced only by 0.4 x 0.4 m windows in a 1.2 m grid) and a 250 mm spine wall ({Y_ROOF_SLAB - Y_GF_CEIL:.2f} m), gross I = {BEAM_I:.2f} m4, of which {STIFF * 100:.0f} % ({BEAM_I * STIFF:.2f} m4) is used with E = 33 GPa for cracking, creep and the perforation. It rests on the north bearing wall (x = 3.0 m, pin) and the entrance wall (x = {XF:.2f} m on the centre line, roller) with a back span of {XF - X_GF_REAR:.2f} m, {(XF - X_GF_REAR) / CANT:.2f} times the 8 m cantilever, and overhangs 3 m to the north.", f"Das Obergeschoss ist eine Brücke: zwei 200-mm-Stahlbeton-Seitenwände von der Untersicht bis Oberkante Attika ({Y_PARAPET - Y_SOFFIT:.1f} m hoch, nur von 0,4 x 0,4 m Fenstern im 1,2-m-Raster durchbrochen) und eine 250-mm-Mittelwand ({Y_ROOF_SLAB - Y_GF_CEIL:.2f} m), Brutto-I = {BEAM_I:.2f} m4, davon werden {STIFF * 100:.0f} % ({BEAM_I * STIFF:.2f} m4) mit E = 33 GPa für Rissbildung, Kriechen und Lochung angesetzt. Es liegt auf der nördlichen tragenden Wand (x = 3,0 m, Festlager) und der Eingangswand (x = {XF:.2f} m in der Mittelachse, Rollenlager) mit einem Rückfeld von {XF - X_GF_REAR:.2f} m, dem {(XF - X_GF_REAR) / CANT:.2f}-Fachen der 8-m-Auskragung, und kragt 3 m nach Norden aus."),
            T("Masses are the volumes of the 1:50 solids times their densities, shared between the bones by their extent along x and spread uniformly along each bone; terrain, pool shell and water belong to the site and carry no mass in the model. The skew support line is taken at its centre-line position.", "Die Massen sind die Volumen der 1:50-Körper mal ihre Dichten, nach ihrer Ausdehnung in x auf die Knochen verteilt und gleichmässig längs jedes Knochens angesetzt; Gelände, Poolschale und Wasser gehören zum Grundstück und tragen im Modell keine Masse. Die schräge Auflagerlinie wird an ihrer Lage in der Mittelachse angesetzt."),
        ]},
        "volumes": vols,
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": TERRAIN_IDS},
            "storeys": [{"id": i, "title": T(en, de), "floorLevelM": lvl, "heightM": round(h, 3), "belowGrade": False} for i, en, de, lvl, h in STOREYS],
            "cantilevers": [{"id": "south-cantilever", "storey": "upper-floor", "spanM": CANT, "structure": "bridge-wall", "roof": "court"}, {"id": "north-overhang", "storey": "upper-floor", "spanM": X_GF_REAR, "structure": "bridge-wall", "roof": "court"}],
            "pipes": [{"id": "turquoise-pipe", "role": "court-fence", "colour": T("turquoise blue", "Türkisblau"), "ral": "RAL 5018", "outerDiameterM": round(2 * PIPE_R, 4)}],
            "features": ["pool", "swing", "loggia", "rooftop-court"],
            "court": {"sport": "football", "lengthM": PITCH[1] - PITCH[0], "widthM": PITCH[3] - PITCH[2], "fenceHeightM": round(Y_FENCE - Y_ROOF, 3)},
            "grossFloorAreaM2": round(gfa),
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, built, m, areas


if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    doc, built, m, areas = document()
    with open(os.path.join(here, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    if "--stats" in sys.argv:
        for sc, (els, fac) in built.items():
            r = doc["asset"]["representations"][str(sc)]
            print(sc, "solids", len(els), "thermal", len(doc["asset"]["volumes"][str(sc)]["thermal"]), "structure", len(doc["asset"]["volumes"][str(sc)]["structure"]), "views", [len(r["geometry"][k]) for k in ("elevation", "front", "plan")], "drawings", [(d["id"], len(d["geometry"])) for d in r["drawings"]])
        print("mass", {k: round(v) for k, v in m.items()}, "areas", {k: round(v, 1) for k, v in areas.items()})
