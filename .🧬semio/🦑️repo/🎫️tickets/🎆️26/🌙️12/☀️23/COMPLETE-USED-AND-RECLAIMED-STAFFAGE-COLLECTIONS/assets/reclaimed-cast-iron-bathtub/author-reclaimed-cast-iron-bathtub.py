"""🛁️ Authoritative chisel of the staffage asset `reclaimed-cast-iron-bathtub`: states every hand-chosen number and writes `🔣️.json` next to this file.

Run: `python3 author-reclaimed-cast-iron-bathtub.py` (prints the derived masses, centres, areas and volumes used in the report).

@see ../../brief.md — the contract of this completion wave
@see ../../../../../🌙️11/☀️22/RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION/brief.md — the content contract of the collection
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "reclaimed-cast-iron-bathtub"
G = 9.81

RHO_IRON = 7200.0
RHO_BRASS = 8500.0
RHO_WOOD = 420.0
RHO_WATER = 993.0

WALL = 0.007
EXP = 3.0
UC = 0.85
H_RIM = 0.470
SEAT = -0.012
FOOT_H = 0.135
Y_PAD = SEAT - FOOT_H
BEARER = 0.10
BEARER_Z = 0.31
BEARER_X0 = -0.95
BEARER_L = 2.35
Y_TUB = BEARER + H_RIM
X_TUB = 0.85
CRATE_X0 = 0.95
CRATE_LX = 0.38
CRATE_HZ = 0.34
CRATE_H = 0.25
BOARD = 0.018
FLOOR_Y = BEARER + BOARD
LIFT = 0.60
X_UPRIGHT = 1.75
WATER_L = 0.160
WATER_C = 38.0
BATHER_KG = 75.0
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

OUT = {
    50: [(0.000, 0.205, 0.600, 0.455), (0.004, 0.235, 0.635, 0.500), (0.014, 0.262, 0.668, 0.548), (0.032, 0.284, 0.696, 0.598), (0.060, 0.300, 0.718, 0.645), (0.100, 0.313, 0.738, 0.693),
         (0.160, 0.325, 0.759, 0.742), (0.230, 0.334, 0.778, 0.778), (0.310, 0.341, 0.795, 0.803), (0.385, 0.346, 0.812, 0.819), (0.422, 0.349, 0.822, 0.824)],
    100: [(0.000, 0.205, 0.600, 0.455), (0.014, 0.262, 0.668, 0.548), (0.060, 0.300, 0.718, 0.645), (0.160, 0.325, 0.759, 0.742), (0.310, 0.341, 0.795, 0.803), (0.422, 0.349, 0.822, 0.824)],
    200: [(0.000, 0.210, 0.605, 0.460), (0.030, 0.283, 0.695, 0.596), (0.160, 0.325, 0.759, 0.742), (0.420, 0.349, 0.822, 0.824)],
    500: [(0.000, 0.220, 0.610, 0.470), (0.100, 0.315, 0.740, 0.695), (0.415, 0.350, 0.822, 0.824)],
}
BEAD = {
    50: [(0.428, 0.356), (0.436, 0.368), (0.449, 0.375), (0.461, 0.371), (0.468, 0.362), (0.470, 0.352), (0.466, 0.346), (0.455, 0.3425)],
    100: [(0.432, 0.364), (0.449, 0.375), (0.464, 0.366), (0.470, 0.352), (0.458, 0.343)],
    200: [(0.445, 0.375), (0.470, 0.358), (0.448, 0.342)],
    500: [(0.445, 0.375), (0.470, 0.352)],
}
SPLIT = {50: 3, 100: 2}
SEGMENTS = {50: 48, 100: 32, 200: 20, 500: 12}

FEET = [("tap-l", 1.33, 0.20, 1, 1), ("tap-r", 1.33, -0.20, 1, -1), ("head-l", 0.44, 0.20, -1, 1), ("head-r", 0.44, -0.20, -1, -1)]
FOOT_SLICES = {
    50: [(0.000, 0.000, 0.045, 0.040, 4), (0.012, 0.000, 0.045, 0.040, 4), (0.016, 0.004, 0.034, 0.030, 2.5), (0.035, 0.014, 0.036, 0.031, 2.2), (0.055, 0.016, 0.031, 0.027, 2), (0.078, 0.010, 0.023, 0.021, 2),
         (0.097, 0.004, 0.018, 0.018, 2), (0.108, 0.006, 0.024, 0.024, 2), (0.120, 0.008, 0.030, 0.029, 2), (0.130, 0.008, 0.027, 0.026, 2), (0.135, 0.008, 0.018, 0.018, 2)],
    100: [(0.000, 0.000, 0.045, 0.040, 4), (0.015, 0.000, 0.045, 0.040, 4), (0.036, 0.014, 0.036, 0.031, 2), (0.096, 0.004, 0.018, 0.018, 2), (0.120, 0.008, 0.031, 0.030, 2), (0.135, 0.008, 0.020, 0.020, 2)],
    200: [(-0.032, 0.000, 0.046, 0.041, 4), (0.030, 0.012, 0.037, 0.032, 2), (0.096, 0.004, 0.019, 0.019, 2), (0.135, 0.008, 0.030, 0.030, 2)],
    500: [(-0.032, 0.000, 0.047, 0.042, 6), (0.135, 0.006, 0.039, 0.039, 6)],
}
FOOT_SEG = {50: 24, 100: 12, 200: 8, 500: 4}
LOBED = (0.108, 0.120, 0.130)

WASTE_U = 1.20
WASTE = {
    50: [(-0.045, 0.0), (-0.045, 0.024), (-0.014, 0.024), (-0.014, 0.032), (-0.002, 0.032), (-0.002, 0.024), (0.0075, 0.024), (0.0075, 0.035), (0.011, 0.035), (0.011, 0.0)],
    100: [(-0.045, 0.0), (-0.045, 0.027), (-0.012, 0.027), (-0.012, 0.032), (0.011, 0.032), (0.011, 0.0)],
    200: [(-0.045, 0.0), (-0.045, 0.026), (0.010, 0.026), (0.010, 0.0)],
    500: [(-0.053, 0.0), (-0.053, 0.038), (0.030, 0.038), (0.030, 0.0)],
}
OVERFLOW_V = 0.36
OVERFLOW = {
    50: [(1.640, 0.0), (1.640, 0.030), (1.646, 0.030), (1.646, 0.022), (1.690, 0.022), (1.690, 0.0)],
    100: [(1.640, 0.0), (1.640, 0.030), (1.650, 0.030), (1.650, 0.022), (1.690, 0.022), (1.690, 0.0)],
}
CHIP = (0.62, 0.035, 0.012, 0.010)


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def rnd(x, n=5):
    """🔢️ Rounded coordinate for the document."""
    v = round(x, n)
    return 0.0 if v == 0 else v


def tx(t):
    """🌍️ Bilingual text."""
    return {"en": t[0], "de": t[1]}


def spow(c, e):
    """📐️ Signed power of a cosine or sine for a superellipse of exponent e."""
    return math.copysign(abs(c) ** (2.0 / e), c) if abs(c) > 1e-12 else 0.0


def plan_ring(v, b, at, ah, n):
    """⭕️ One horizontal ring of the bath in tub coordinates: a superellipse with its own half length towards the tap end and towards the head end."""
    out = []
    for k in range(n):
        phi = 2 * math.pi * k / n
        c, s = spow(math.cos(phi), EXP), spow(math.sin(phi), EXP)
        out.append([rnd(UC + (at if c >= 0 else ah) * c), rnd(v), rnd(b * s)])
    return out


def inner_of(stations):
    """🧅️ The inside stations of the cast wall: every outside station moved by the wall thickness along the inward normal of the cross profile."""
    out = []
    for j, (v, b, at, ah) in enumerate(stations):
        if j == 0:
            nb, nv = 0.0, 1.0
        else:
            p0, p1 = stations[j - 1], stations[min(j + 1, len(stations) - 1)]
            db, dv = p1[1] - p0[1], p1[0] - p0[0]
            ln = math.hypot(db, dv)
            nb, nv = -dv / ln, db / ln
        out.append((v + WALL * nv, b + WALL * nb, at + WALL * nb, ah + WALL * nb))
    return out


def bead_stations(sc):
    """🥨️ The roll of the rim as stations: the width follows the bead, both half lengths are the width plus 0.475 m."""
    return [(v, b, b + 0.475, b + 0.475) for v, b in BEAD[sc]]


def mesh(rings, loop=False, pole0=None, pole1=None):
    """🕸️ A closed triangle shell through rings of equal count: consecutive rings are joined, a loop closes the last ring onto the first, poles close an end with a fan; the winding is turned outward."""
    n = len(rings[0])
    verts = [p for r in rings for p in r]
    tris = []
    m = len(rings)
    for j in range(m if loop else m - 1):
        jn = (j + 1) % m
        for k in range(n):
            a, b, c, d = j * n + k, j * n + (k + 1) % n, jn * n + k, jn * n + (k + 1) % n
            tris += [[a, b, d], [a, d, c]]
    if pole0 is not None:
        verts.append([rnd(x) for x in pole0])
        p = len(verts) - 1
        tris += [[p, (k + 1) % n, k] for k in range(n)]
    if pole1 is not None:
        verts.append([rnd(x) for x in pole1])
        p = len(verts) - 1
        base = (m - 1) * n
        tris += [[p, base + k, base + (k + 1) % n] for k in range(n)]
    if mesh_volume(verts, tris)[0] < 0:
        tris = [[a, c, b] for a, b, c in tris]
    return verts, tris


def mesh_volume(verts, tris):
    """⚖️ Signed volume and centroid of a closed triangle shell."""
    vol = cx = cy = cz = 0.0
    for a, b, c in tris:
        p, q, r = verts[a], verts[b], verts[c]
        d = p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0])
        vol += d / 6
        cx += d * (p[0] + q[0] + r[0]) / 24
        cy += d * (p[1] + q[1] + r[1]) / 24
        cz += d * (p[2] + q[2] + r[2]) / 24
    return vol, ((cx / vol, cy / vol, cz / vol) if vol else (0, 0, 0))


def mesh_area(verts, tris):
    """📐️ Surface area of a triangle shell."""
    s = 0.0
    for a, b, c in tris:
        p, q, r = verts[a], verts[b], verts[c]
        e1 = [q[i] - p[i] for i in range(3)]
        e2 = [r[i] - p[i] for i in range(3)]
        s += 0.5 * math.sqrt((e1[1] * e2[2] - e1[2] * e2[1]) ** 2 + (e1[2] * e2[0] - e1[0] * e2[2]) ** 2 + (e1[0] * e2[1] - e1[1] * e2[0]) ** 2)
    return s


def rings_of(stations, n):
    """🪜️ Plan rings of a run of stations."""
    return [plan_ring(v, b, at, ah, n) for v, b, at, ah in stations]


def shell_parts(sc):
    """🛁️ The cast shell of one scale as closed meshes: at 1:50 and 1:100 the dished bottom, the wall ring and the rolled rim, cut where the casting changes direction; at 1:200 and 1:500 one bowl."""
    n = SEGMENTS[sc]
    outer = OUT[sc]
    inner = inner_of(outer)
    bead = bead_stations(sc)
    c0 = UC + (outer[0][2] - outer[0][3]) / 2
    if sc in SPLIT:
        k = SPLIT[sc]
        bottom = mesh(rings_of(outer[:k + 1], n) + rings_of(list(reversed(inner[:k + 1])), n), pole0=[c0, 0, 0], pole1=[c0, WALL, 0])
        wall = mesh(rings_of(outer[k:], n) + rings_of(list(reversed(inner[k:])), n), loop=True)
        rim = mesh(rings_of([outer[-1]] + bead + [inner[-1]], n), loop=True)
        return {"bottom": bottom, "wall": wall, "rim": rim}
    return {"tub": full_shell(sc)}


def full_shell(sc):
    """🥣️ The whole shell of one scale as one closed mesh (the bowl of the coarse scales and the measure of mass and area at 1:50)."""
    n = SEGMENTS[sc]
    outer = OUT[sc]
    inner = inner_of(outer)
    c0 = UC + (outer[0][2] - outer[0][3]) / 2
    return mesh(rings_of(outer + bead_stations(sc) + list(reversed(inner)), n), pole0=[c0, 0, 0], pole1=[c0, WALL, 0])


def y_out(u, w):
    """📏️ Height of the outside of the 1:50 shell above a point of the plan (0 under the flat bottom)."""
    x, z = u - UC, abs(w)
    st = OUT[50]

    def level(v):
        for (v0, b0, t0, h0), (v1, b1, t1, h1) in zip(st, st[1:]):
            if v <= v1:
                f = (v - v0) / (v1 - v0)
                b, a = b0 + f * (b1 - b0), (t0 + f * (t1 - t0)) if x >= 0 else (h0 + f * (h1 - h0))
                return (abs(x) / a) ** EXP + (z / b) ** EXP
        return 0.0
    if level(0.0) <= 1:
        return 0.0
    lo, hi = 0.0, st[-1][0]
    for _ in range(50):
        mid = (lo + hi) / 2
        if level(mid) > 1:
            lo = mid
        else:
            hi = mid
    return hi


def foot_dir(su, sw):
    """🧭️ The splay direction of a foot in its own (v, w) plane: mostly sideways, a little towards its end of the bath."""
    return (su * 0.5, sw * math.sqrt(0.75))


def foot_mesh(sc, su, sw):
    """🦶️ One ball-and-claw foot as a closed mesh in its bone frame: u runs down the leg from the seat under the lug, the slices are superellipses whose centres draw the cabriole curve along the splay direction; at 1:50 the ball carries three claw lobes."""
    dv, dw = foot_dir(su, sw)
    n = FOOT_SEG[sc]
    rings = []
    for u, c, rd, rc, e in FOOT_SLICES[sc]:
        ring = []
        for k in range(n):
            phi = 2 * math.pi * (k + (0.5 if n == 4 else 0)) / n
            if n == 4:
                cc, ss = math.copysign(1, math.cos(phi)), math.copysign(1, math.sin(phi))
            else:
                cc, ss = math.copysign(abs(math.cos(phi)) ** (2.0 / e), math.cos(phi)), math.copysign(abs(math.sin(phi)) ** (2.0 / e), math.sin(phi))
            lobe = 1 + 0.13 * max(0.0, math.cos(3 * phi)) if sc == 50 and u in LOBED else 1
            a, b = c + rd * cc * lobe, rc * ss * lobe
            ring.append([rnd(u), rnd(a * dv - b * dw), rnd(a * dw + b * dv)])
        rings.append(ring)
    first, last = FOOT_SLICES[sc][0], FOOT_SLICES[sc][-1]
    return mesh(rings, pole0=[first[0], first[1] * dv, first[1] * dw], pole1=[last[0], last[1] * dv, last[1] * dw])


def boss_mesh(sc, us, ws, su, sw):
    """🔩️ One cast lug boss of the bath in tub coordinates: a flat seat 12 mm below the bottom plane, grown into the curved corner of the shell above it."""
    dv, dw = foot_dir(su, sw)
    n = {50: 16, 100: 8}[sc]

    def ring(scale, top):
        out = []
        for k in range(n):
            phi = 2 * math.pi * k / n
            cc, ss = math.copysign(abs(math.cos(phi)) ** 0.5, math.cos(phi)), math.copysign(abs(math.sin(phi)) ** 0.5, math.sin(phi))
            a, b = 0.050 * cc * scale, 0.045 * ss * scale
            u, w = us + a * dv - b * dw, ws + a * dw + b * dv
            out.append([rnd(u), rnd(y_out(u, w) + 0.004 if top else SEAT), rnd(w)])
        return out
    return mesh([ring(1, False), ring(1, True), ring(0.5, True)], pole0=[us, SEAT, ws], pole1=[us, y_out(us, ws) + 0.004, ws])


def revolve_volume(profile):
    """🌀️ Volume and axial centre of a full revolve of an open (axial, radial) profile closed through the axis (Pappus)."""
    pts = list(profile)
    vol = mom = 0.0
    for (a0, r0), (a1, r1) in zip(pts, pts[1:]):
        dv = math.pi * (a1 - a0) * (r0 * r0 + r0 * r1 + r1 * r1) / 3
        vol += dv
        mom += dv * (a0 + a1) / 2
    return abs(vol), (mom / vol if vol else 0.0)


def revolve_area(profile):
    """🌀️ Surface swept by an (axial, radial) profile."""
    return sum(math.pi * (r0 + r1) * math.hypot(a1 - a0, r1 - r0) for (a0, r0), (a1, r1) in zip(profile, profile[1:]))


def poly(sid, bone, material, tone, vt, role="body", **kw):
    """🪨️ A polyhedron solid."""
    s = {"id": sid, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "vertices": vt[0], "triangles": vt[1]}
    s.update(kw)
    return s


def box(sid, bone, material, tone, lo, hi, role="body", **kw):
    """📦️ A box solid between two corners of its bone frame."""
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone, "size": [rnd(hi[i] - lo[i]) for i in range(3)], "transform": {"translation": [rnd((hi[i] + lo[i]) / 2) for i in range(3)]}}
    s.update(kw)
    return s


BEARER_50 = [(-0.044, -0.05), (0.044, -0.05), (0.05, -0.044), (0.05, 0.044), (0.044, 0.05), (-0.044, 0.05), (-0.05, 0.044), (-0.05, -0.044)]
BEARER_100 = [(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)]


def bearer_solids(sc):
    """🪵️ The two squared bearers under the long sides of the rim: 100 x 100 mm softwood with worn arrises at 1:50."""
    out = []
    for side in "lr":
        bone = f"bearer-{side}"
        if sc in (50, 100):
            prof = BEARER_50 if sc == 50 else BEARER_100
            out.append({"id": bone, "kind": "extrude", "bone": bone, "material": "softwood", "role": "body", "tone": 0.62, "profile": [[rnd(a), rnd(b)] for a, b in prof], "plane": "yz", "from": 0, "to": BEARER_L})
        else:
            out.append(box(bone, bone, "softwood", 0.62, (0, -0.05, -0.05), (BEARER_L, 0.05, 0.05)))
    return out


def crate_solids(sc):
    """📦️ The slatted softwood crate of the feet in the crate bone frame (u along its 0.38 m side, v up from the bearers, w along its 0.68 m side), as groups for the drawing: bottom, posts, slats."""
    lx, hz, h, t = CRATE_LX, CRATE_HZ, CRATE_H, BOARD
    bottom, posts, slats = [], [], []
    if sc == 50:
        bw = (2 * hz - 2 * t - 4 * 0.016) / 5
        for i in range(5):
            z0 = -hz + t + i * (bw + 0.016)
            bottom.append(box(f"crate-board-{i + 1}", "crate", "softwood", 0.66, (t, 0, z0), (lx - t, t, z0 + bw)))
    elif sc == 100:
        bottom.append(box("crate-bottom", "crate", "softwood", 0.66, (t, 0, -hz + t), (lx - t, t, hz - t)))
    elif sc == 200:
        bottom.append(box("crate-bottom", "crate", "softwood", 0.66, (0, 0, -hz), (lx, t, hz), sheet=True))
    if sc in (50, 100):
        for i, (sx, sz) in enumerate(((0, -1), (0, 1), (1, -1), (1, 1))):
            x0 = t if sx == 0 else lx - t - 0.035
            z0 = -hz + t if sz < 0 else hz - t - 0.035
            posts.append(box(f"crate-post-{i + 1}", "crate", "softwood", 0.58, (x0, t, z0), (x0 + 0.035, h, z0 + 0.035)))
        for row in range(3):
            y0 = row * 0.09
            for name, x0 in (("back", 0.0), ("front", lx - t)):
                slats.append(box(f"crate-slat-{name}-{row + 1}", "crate", "softwood", 0.64, (x0, y0, -hz), (x0 + t, y0 + 0.07, hz)))
            for name, z0 in (("right", -hz), ("left", hz - t)):
                slats.append(box(f"crate-slat-{name}-{row + 1}", "crate", "softwood", 0.64, (t, y0, z0), (lx - t, y0 + 0.07, z0 + t)))
    elif sc == 200:
        slats.append({"id": "crate-walls", "kind": "extrude", "bone": "crate", "material": "softwood", "role": "body", "tone": 0.64, "profile": [[-hz, 0], [hz, 0], [hz, lx], [-hz, lx]],
                      "holes": [[[-hz + t, t], [hz - t, t], [hz - t, lx - t], [-hz + t, lx - t]]], "plane": "zx", "from": t, "to": h})
    else:
        slats.append(box("crate-block", "crate", "softwood", 0.64, (0, 0, -hz), (lx, h, hz)))
    return bottom, posts, slats


def tub_solids(sc):
    """🛁️ The solids of the tub bone at one scale with their thermal regions: shell, lug bosses, waste, overflow and the chip in the enamel of the rim."""
    out = []
    tones = {"bottom": 0.74, "wall": 0.78, "rim": 0.9, "tub": 0.8}
    for name, vt in shell_parts(sc).items():
        out.append((poly(name, "tub", "cast-iron-enamelled", tones[name], vt), "shell"))
    if sc in (50, 100):
        for name, us, ws, su, sw in FEET:
            out.append((poly(f"lug-{name}", "tub", "cast-iron-enamelled", 0.6, boss_mesh(sc, us, ws, su, sw)), "shell"))
    out.append(({"id": "waste", "kind": "revolve", "bone": "tub", "material": "brass-tarnished", "role": "detail" if sc != 500 else "body", "tone": 0.45, "profile": [[rnd(a), rnd(r)] for a, r in WASTE[sc]], "axis": [0, 1, 0], "origin": [WASTE_U, 0, 0]}, "fittings"))
    if sc in OVERFLOW:
        out.append(({"id": "overflow", "kind": "revolve", "bone": "tub", "material": "brass-tarnished", "role": "detail", "tone": 0.45, "profile": [[rnd(a), rnd(r)] for a, r in OVERFLOW[sc]], "axis": [1, 0, 0], "origin": [0, OVERFLOW_V, 0]}, "fittings"))
    if sc == 50:
        u, ru, rv, rw = CHIP
        b = 0.375 * (1 - (abs(u - UC) / 0.85) ** EXP) ** (1 / EXP)
        out.append(({"id": "rim-chip", "kind": "ellipsoid", "bone": "tub", "material": "cast-iron-rusted", "role": "detail", "tone": 0.2, "radii": [ru, rv, rw], "transform": {"translation": [u, 0.449, rnd(-(b - rw + 0.0012))]}}, "shell"))
    return out


def foot_solids(sc):
    """🦶️ The four feet, each on its own bone."""
    return [(poly(f"foot-{name}", f"foot-{name}", "cast-iron-painted", 0.3, foot_mesh(sc, su, sw)), "feet") for name, us, ws, su, sw in FEET]


SHELL_50 = full_shell(50)
V_SHELL, C_SHELL = mesh_volume(*SHELL_50)
A_SHELL = mesh_area(*SHELL_50)
BOSS_50 = [boss_mesh(50, us, ws, su, sw) for _, us, ws, su, sw in FEET]
V_BOSS = [mesh_volume(*b) for b in BOSS_50]
FOOT_50 = {name: foot_mesh(50, su, sw) for name, us, ws, su, sw in FEET}
V_FOOT = {k: mesh_volume(*m) for k, m in FOOT_50.items()}
A_FOOT = {k: mesh_area(*m) for k, m in FOOT_50.items()}
V_WASTE, CV_WASTE = revolve_volume(WASTE[50])
V_OVER, CU_OVER = revolve_volume(OVERFLOW[50])
M_SHELL = V_SHELL * RHO_IRON
M_BOSSES = sum(0.6 * v for v, _ in V_BOSS) * RHO_IRON
M_FIT = 0.45 * (V_WASTE + V_OVER) * RHO_BRASS
M_TUB = M_SHELL + M_BOSSES + M_FIT
TUB_COM = ((M_SHELL * C_SHELL[0] + sum(0.6 * v * RHO_IRON * c[0] for v, c in V_BOSS) + 0.45 * RHO_BRASS * (V_WASTE * WASTE_U + V_OVER * CU_OVER)) / M_TUB,
           (M_SHELL * C_SHELL[1] + sum(0.6 * v * RHO_IRON * c[1] for v, c in V_BOSS) + 0.45 * RHO_BRASS * (V_WASTE * CV_WASTE + V_OVER * OVERFLOW_V)) / M_TUB)
FOOT_FILL = 0.75
M_FOOT = {k: v * RHO_IRON * FOOT_FILL for k, (v, _) in V_FOOT.items()}
M_BEARER = (0.1 * 0.1 - 2 * 0.006 * 0.006) * BEARER_L * RHO_WOOD


def crate_mass():
    """⚖️ Mass and centre of the crate from its 1:50 boards."""
    m = mu = mv = 0.0
    for group in crate_solids(50):
        for s in group:
            vol = s["size"][0] * s["size"][1] * s["size"][2]
            m += vol * RHO_WOOD
            mu += vol * RHO_WOOD * s["transform"]["translation"][0]
            mv += vol * RHO_WOOD * s["transform"]["translation"][1]
    return m, mu / m, mv / m


M_CRATE, CRATE_CU, CRATE_CV = crate_mass()
K_SE = math.gamma(1 + 1 / EXP) ** 2 / math.gamma(1 + 2 / EXP)
INNER_50 = inner_of(OUT[50])


def inner_at(v):
    """📏️ Inside half width and half lengths of the bath at a height."""
    st = INNER_50
    for p0, p1 in zip(st, st[1:]):
        if v <= p1[0]:
            f = max(0.0, (v - p0[0]) / (p1[0] - p0[0]))
            return tuple(p0[i] + f * (p1[i] - p0[i]) for i in (1, 2, 3))
    return st[-1][1:]


def water_state(volume):
    """💧️ Level, centre and wetted inside area of a volume of water in the bath (plan areas of the superellipse halves, integrated in 1 mm layers)."""
    v, vol, mu, mv, wet = WALL, 0.0, 0.0, 0.0, 0.0
    b, at, ah = inner_at(v)
    wet += 2 * b * (at + ah) * K_SE
    dv = 0.001
    while vol < volume:
        b, at, ah = inner_at(v + dv / 2)
        a = 2 * b * (at + ah) * K_SE
        per = 2 * math.pi * math.sqrt((b * b + ((at + ah) / 2) ** 2) / 2) * 1.07
        vol += a * dv
        mu += a * dv * (UC + (at - ah) * 0.42)
        mv += a * dv * (v + dv / 2)
        wet += per * dv * 1.05
        v += dv
    return v, mu / vol, mv / vol, wet


LEVEL, WATER_U, WATER_V, WET_AREA = water_state(WATER_L)
LEVEL_BATHING = water_state(WATER_L + 0.9 * BATHER_KG / 1000.0)[0]
BRIM_L = 0.0
_v = WALL
while _v < OVERFLOW_V - 0.03:
    _b, _t, _h = inner_at(_v + 0.0005)
    BRIM_L += 2 * _b * (_t + _h) * K_SE * 0.001
    _v += 0.001
W_WATER = WATER_L * RHO_WATER * G
W_BATHER = BATHER_KG * G


def lying(name, alpha):
    """🛌️ Where the bone of a foot rests in the crate: leg axis along the crate floor, pointing ahead (alpha 0) or back (alpha 180), the lowest vertex of the 1:50 casting on the bottom boards."""
    vs = [p[1] for p in FOOT_50[name][0]]
    if alpha == 0:
        return (1.004, FLOOR_Y + 0.0004 - min(vs))
    return (1.276, FLOOR_Y + 0.0004 + max(vs))


REST = {}
for _name, _us, _ws, _su, _sw in FEET:
    _alpha = 0 if _su > 0 else 180
    _p = lying(_name, _alpha)
    REST[_name] = {"alpha": _alpha, "world": _p, "a": X_TUB - _p[0], "b": Y_TUB - _p[1], "rel": _alpha - 180, "dx": _us - (X_TUB - _p[0]), "dy": SEAT - (Y_TUB - _p[1]), "dang": -90 - (_alpha - 180)}


def attached():
    """🔧️ Bone offsets that bolt the four feet to their lugs."""
    out = {}
    for name, r in REST.items():
        out[f"foot-{name}-shift"] = {"dx": rnd(r["dx"])}
        out[f"foot-{name}-drop"] = {"dy": rnd(r["dy"])}
        out[f"foot-{name}"] = {"angleDeg": r["dang"]}
    return out


def in_crate(dx, dy):
    """📦️ Bone offsets that keep the four feet in the crate while the inverted bath is moved by (dx, dy)."""
    out = {}
    for name in REST:
        if dx:
            out[f"foot-{name}-shift"] = {"dx": rnd(dx)}
        if dy:
            out[f"foot-{name}-drop"] = {"dy": rnd(dy)}
    return out


def hull_points():
    """🧮️ The (u, v) outline points of the bath with its feet bolted on, in tub coordinates, for rolling it over: every solid of the tub and foot bones at all four scales, so that no scale passes the floor while it turns."""
    pts = {(WASTE_U, -0.045)}
    for sc in (50, 100, 200, 500):
        for vt in shell_parts(sc).values():
            pts.update((round(p[0], 4), round(p[1], 4)) for p in vt[0])
        for name, us, ws, su, sw in FEET:
            pts.update((round(us + p[1], 4), round(SEAT - p[0], 4)) for p in foot_mesh(sc, su, sw)[0])
            if sc in (50, 100):
                pts.update((round(p[0], 4), round(p[1], 4)) for p in boss_mesh(sc, us, ws, su, sw)[0])
        for a, r in WASTE[sc]:
            pts.update({(round(WASTE_U - r, 4), round(a, 4)), (round(WASTE_U + r, 4), round(a, 4))})
        for a, r in OVERFLOW.get(sc, ()):
            pts.update({(round(a, 4), round(OVERFLOW_V - r, 4)), (round(a, 4), round(OVERFLOW_V + r, 4))})
    return list(pts)


def roll():
    """🔄️ Turning the footed bath end over end as if it rolled on the floor without slipping (the clip carries it `CLEAR` above this track): from rim down (180 degrees) over its tap end (270) onto its feet (360), in steps of one degree; returns the bone origin per degree."""
    pts = hull_points()
    x, y, th = 0.0, H_RIM, 180.0

    def world(p, x, y, th):
        c, s = math.cos(math.radians(th)), math.sin(math.radians(th))
        return (x + p[0] * c - p[1] * s, y + p[0] * s + p[1] * c)
    pivot = max((p for p in pts if abs(p[1] - H_RIM) < 1e-6), key=lambda p: p[0])
    track = {180: (x, y)}
    for step in range(1, 181):
        px, py = world(pivot, x, y, th)
        th += 1.0
        qx, qy = world(pivot, 0, 0, th)
        x, y = px - qx, py - qy
        low = min(pts, key=lambda p: world(p, x, y, th)[1])
        ly = world(low, x, y, th)[1]
        if ly < -1e-9:
            y -= ly
            pivot = low
        track[180 + step] = (x, y)
    return track


TRACK = roll()
X_START = X_UPRIGHT - TRACK[360][0]
ROLL_STEP_DEG = 3
CLEAR = 0.04
ROLL_KEYS = [(180, X_START + TRACK[180][0], TRACK[180][1])] + [(th, X_START + TRACK[th][0], TRACK[th][1] + CLEAR) for th in range(180, 361, ROLL_STEP_DEG)] + [(360, X_START + TRACK[360][0], TRACK[360][1])]
X_END, Y_END = ROLL_KEYS[-1][1], ROLL_KEYS[-1][2]


def tub_at(x, y, th):
    """🎚️ Bone offsets that place the tub origin at a world point and angle."""
    out = {}
    if abs(x - X_TUB) > 1e-9:
        out["tub-travel"] = {"dx": rnd(x - X_TUB)}
    if abs(y - Y_TUB) > 1e-9:
        out["tub-lift"] = {"dy": rnd(y - Y_TUB)}
    if abs(th - 180) > 1e-9:
        out["tub"] = {"angleDeg": rnd(th - 180, 3)}
    return out


LIFTED = {**tub_at(X_TUB, Y_TUB + LIFT, 180), **in_crate(0, LIFT)}
DELIVERED = {**tub_at(X_START, H_RIM, 180), **in_crate(X_START - X_TUB, H_RIM - Y_TUB)}
FOOTED = {**tub_at(X_START, H_RIM, 180), **attached()}
UPRIGHT = {**tub_at(X_END, Y_END, 360), **attached()}

REFS = [
    ("en-1561", "EN 1561:2011 Founding, grey cast irons: EN-GJL-150 tensile strength 150 to 250 MPa, modulus of elasticity 78 to 103 GPa, density 7.10 to 7.30 g/cm3, thermal conductivity about 50 W/(m K), specific heat about 460 J/(kg K) (informative property annex)."),
    ("bs-1189", "BS 1189:1986 Specification for baths made from porcelain enamelled cast iron: material, vitreous enamel finish, sizes and the holes for waste, overflow and taps of cast-iron baths (nominal length 1700 mm among others)."),
    ("en-232", "EN 232:2012 Baths, connecting dimensions: the waste outlet hole and the overflow hole of baths and the clear space the waste fitting needs."),
    ("en-274-1", "EN 274-1:2002 Waste fittings for sanitary appliances, part 1: requirements; bath wastes with the outlet thread G 1 1/2 B (47.8 mm)."),
    ("din-4708-2", "DIN 4708-2:1994 Zentrale Wassererwaermungsanlagen, Regeln zur Ermittlung des Waermebedarfs: Table of draw-off points, bath 1700 x 750 mm (NB2) with 160 l per filling."),
    ("en-338", "EN 338:2016 Structural timber, strength classes, Table 1: C24 mean modulus of elasticity parallel to grain 11.0 GPa, mean density 420 kg/m3."),
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, actions on structures, part 1-1: densities and self-weights (fresh water 10 kN/m3, Annex A) and imposed loads of residential floors (category A)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, hygrothermal properties: design thermal conductivity and specific heat (cast iron 50 W/(m K), 450 J/(kg K); glass 1.0 W/(m K), 750 J/(kg K), 2500 kg/m3; brass 120 W/(m K), 380 J/(kg K), 8400 kg/m3; softwood 0.13 W/(m K), 1600 J/(kg K))."),
    ("ashrae-radiation", "ASHRAE Handbook, Fundamentals (2021), chapter on heat transfer, thermal radiation properties of surfaces: typical emissivities of white enamel and oil paint 0.90 to 0.95, oxidised and rusted iron 0.6 to 0.85, tarnished brass 0.2 to 0.6, weathered wood 0.90 (rounded typical values guided by this chapter, not table look-ups)."),
    ("en-iso-13786", "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth delta = sqrt(lambda T / (pi rho c)); half of it is taken as the effective storage depth of a thick exposed face."),
    ("din-33402-2", "DIN 33402-2:2020 Ergonomie, Koerpermasse des Menschen, Teil 2: Werte; body mass of adults, about 75 kg as a middle value."),
    ("din-1356-1", "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."),
]

TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("cast-iron", "cast iron", "Gusseisen"), ("bathtub", "bathtub", "Badewanne"), ("bath", "bath", "Bad"), ("bathroom", "bathroom", "Badezimmer"),
        ("sanitary", "sanitary", "Sanitär"), ("enamel", "enamel", "Emaille"), ("historic", "historic", "historisch"), ("interior", "interior", "Innenausbau"), ("crate", "crate", "Kiste"), ("brass", "brass", "Messing"),
        ("roll-top", "roll top", "Rollrand"), ("claw-foot", "claw foot", "Klauenfuß"), ("freestanding", "freestanding", "freistehend")]


def materials():
    """🧱️ The asset materials."""
    return [
        {"id": "cast-iron-enamelled", "title": tx(("Grey cast iron bath casting: white vitreous enamel inside and on the roll, dulled and chipped; old cream oil paint outside, chalked and flaking over rust", "Grauguss-Wannenguss: innen und am Wulst weißes Email, stumpf und abgeplatzt; außen alte cremefarbene Ölfarbe, gekreidet und über Rost abblätternd")), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 100e9, "strengthPa": 150e6, "source": "literature", "reference": "en-1561"},
        {"id": "cast-iron-painted", "title": tx(("Grey cast iron feet, black paint worn to rust at the claws", "Graugussfüße, schwarzer Anstrich, an den Klauen bis auf den Rost abgewetzt")), "emissivity": 0.9, "solarAbsorptivity": 0.85, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 100e9, "strengthPa": 150e6, "source": "literature", "reference": "en-1561"},
        {"id": "cast-iron-rusted", "title": tx(("Bare cast iron under chipped enamel, rusted", "Blankes Gusseisen unter abgeplatztem Email, angerostet")), "emissivity": 0.8, "solarAbsorptivity": 0.78, "densityKgM3": RHO_IRON, "conductivityWmK": 50, "specificHeatJKgK": 460, "source": "authored-estimate", "reference": "ashrae-radiation"},
        {"id": "brass-tarnished", "title": tx(("Brass waste and overflow, plating worn, tarnished", "Messing-Ablauf und -Überlauf, Beschichtung abgenutzt, angelaufen")), "emissivity": 0.4, "solarAbsorptivity": 0.6, "densityKgM3": RHO_BRASS, "conductivityWmK": 120, "specificHeatJKgK": 380, "source": "authored-estimate", "reference": "ashrae-radiation"},
        {"id": "softwood", "title": tx(("Weathered softwood C24 (bearers and crate)", "Verwittertes Nadelholz C24 (Kanthölzer und Kiste)")), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_WOOD, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
    ]


def span(values, pad):
    """📏️ Joint limits that hold every authored offset."""
    return rnd(min(values + [0.0]) - pad, 3), rnd(max(values + [0.0]) + pad, 3)


ALL_OFFSETS = [LIFTED, DELIVERED, FOOTED, UPRIGHT] + [tub_at(x, y, th) for th, x, y in ROLL_KEYS]


def travel_of(bone, key):
    """🦾️ Every offset a bone takes in the poses and clip keys."""
    return [o[bone][key] for o in ALL_OFFSETS if bone in o and key in o[bone]]


def rig():
    """🦴️ The rig: the yard as root, the two bearers and the crate fixed on it, the bath on a travel, a lift and a turn, and each foot on a slide along the bath, a slide across it and a turn, so that it lies in the crate or sits on its lug."""
    sec_tub = 2 * (2 * 0.33 + 0.35) * WALL
    bones = [{"id": "yard", "parent": None, "title": tx(("Yard (root)", "Hof (Wurzel)")), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}}]
    for side, z in (("l", BEARER_Z), ("r", -BEARER_Z)):
        bones.append({"id": f"bearer-{side}", "parent": "yard", "title": tx((f"Squared bearer under the {'left' if side == 'l' else 'right'} side of the rim", f"Kantholz unter der {'linken' if side == 'l' else 'rechten'} Randseite")), "x": BEARER_X0, "y": 0.05, "z": z, "angleDeg": 0, "lengthM": BEARER_L, "joint": {"type": "fixed"},
                      "mass": {"kg": rnd(M_BEARER, 3), "comX": rnd(BEARER_L / 2), "comY": 0, "distribution": "uniform", "source": "literature", "reference": "en-338"},
                      "section": {"areaM2": 0.01, "secondMomentM4": float(f"{0.1 ** 4 / 12:.5g}"), "extremeFibreM": 0.05, "material": "softwood", "title": tx(("Squared timber 100 x 100 mm", "Kantholz 100 x 100 mm"))}})
    bones.append({"id": "crate", "parent": "yard", "title": tx(("Slatted crate of the feet, on the bearer ends", "Lattenkiste der Füße, auf den Kantholzenden")), "x": CRATE_X0, "y": BEARER, "angleDeg": 0, "lengthM": CRATE_LX, "joint": {"type": "fixed"},
                  "mass": {"kg": rnd(M_CRATE, 3), "comX": rnd(CRATE_CU), "comY": rnd(CRATE_CV), "distribution": "point", "source": "literature", "reference": "en-338"}})
    lo, hi = span(travel_of("tub-travel", "dx"), 0.1)
    bones.append({"id": "tub-travel", "parent": "yard", "title": tx(("Travel of the bath along the floor (massless)", "Weg der Wanne längs des Bodens (masselos)")), "x": X_TUB, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": lo, "maxM": hi}})
    lo, hi = span(travel_of("tub-lift", "dy"), 0.05)
    bones.append({"id": "tub-lift", "parent": "tub-travel", "title": tx(("Lift of the bath (massless)", "Hub der Wanne (masselos)")), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": lo, "maxM": hi}})
    bones.append({"id": "tub", "parent": "tub-lift", "title": tx(("Bath (from the head end to the tap end, along the underside of its bottom)", "Wanne (vom Kopfende zum Armaturenende, längs der Unterseite ihres Bodens)")), "x": 0, "y": Y_TUB, "angleDeg": 180, "lengthM": 1.7, "joint": {"type": "revolute", "minDeg": -5, "maxDeg": 185},
                  "mass": {"kg": rnd(M_TUB, 3), "comX": rnd(TUB_COM[0]), "comY": rnd(TUB_COM[1]), "distribution": "point", "source": "authored-estimate", "reference": "en-1561"},
                  "section": {"areaM2": rnd(sec_tub, 6), "secondMomentM4": float(f"{2 * WALL * 0.40 ** 3 / 12 + 2 * 0.33 * WALL * 0.2 ** 2:.5g}"), "extremeFibreM": 0.25, "material": "cast-iron-enamelled", "title": tx(("Trough section of the 7 mm cast wall at mid-length", "Trogquerschnitt der 7-mm-Gusswand in Wannenmitte"))}})
    for name, us, ws, su, sw in FEET:
        r = REST[name]
        end = "tap" if su > 0 else "head"
        side = "left" if sw > 0 else "right"
        de = f"{'Armaturenende' if su > 0 else 'Kopfende'} {'links' if sw > 0 else 'rechts'}"
        lo, hi = span([r["dx"], r["dx"] * 0 + (X_START - X_TUB)], 0.05)
        lo2, hi2 = span([r["dy"], LIFT, H_RIM - Y_TUB], 0.05)
        alo, ahi = span([r["dang"]], 5)
        dv, dw = foot_dir(su, sw)
        bones += [
            {"id": f"foot-{name}-shift", "parent": "tub", "title": tx((f"Foot {end} {side}: slide along the bath (massless)", f"Fuß {de}: Schieber längs der Wanne (masselos)")), "x": rnd(r["a"]), "y": rnd(r["b"]), "z": ws, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": lo, "maxM": hi}},
            {"id": f"foot-{name}-drop", "parent": f"foot-{name}-shift", "title": tx((f"Foot {end} {side}: slide across the bath (massless)", f"Fuß {de}: Schieber quer zur Wanne (masselos)")), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": lo2, "maxM": hi2}},
            {"id": f"foot-{name}", "parent": f"foot-{name}-drop", "title": tx((f"Ball-and-claw foot, {end} end {side} (from the seat under the lug to the pad)", f"Klauenfuß {de} (vom Sitz unter der Knagge bis zur Standfläche)")), "x": 0, "y": 0, "angleDeg": r["rel"], "lengthM": FOOT_H, "joint": {"type": "revolute", "minDeg": alo, "maxDeg": ahi},
             "mass": {"kg": rnd(M_FOOT[name], 3), "comX": rnd(V_FOOT[name][1][0]), "comY": rnd(V_FOOT[name][1][1]), "distribution": "point", "source": "authored-estimate", "reference": "en-1561"},
             "section": {"areaM2": rnd(math.pi * 0.018 ** 2, 6), "secondMomentM4": float(f"{math.pi * 0.018 ** 4 / 4:.5g}"), "extremeFibreM": 0.018, "material": "cast-iron-painted", "title": tx(("Ankle of the foot, 36 mm round", "Fessel des Fußes, 36 mm rund"))}},
        ]
    return {"kind": "structural", "root": "yard", "bones": bones}


GRIPS = (("grip-head", 0.30, ("Hands of two carriers under the roll, head end", "Hände zweier Träger unter dem Wulst, Kopfende")), ("grip-tap", 1.40, ("Hands of two carriers under the roll, tap end", "Hände zweier Träger unter dem Wulst, Armaturenende")))
BEARER_PADS = [f"bearer-{s}-{e}" for s in "lr" for e in ("back", "front")]
FOOT_PADS = [f"pad-{name}" for name, *_ in FEET]


def anchors():
    """📍️ Ground contacts of the bearers, the carriers' grips under the roll, the pads of the feet and the points of the water and the bather."""
    out = []
    for s in "lr":
        for e, x in (("back", 0.45), ("front", 1.9)):
            out.append({"id": f"bearer-{s}-{e}", "bone": f"bearer-{s}", "x": x, "y": -0.05, "kind": "contact", "title": tx((f"{'Left' if s == 'l' else 'Right'} bearer on the yard, {e} half", f"{'Linkes' if s == 'l' else 'Rechtes'} Kantholz auf dem Hof, {'hintere' if e == 'back' else 'vordere'} Hälfte")), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.9, "footprintWidthM": 0.1, "frictionCoefficient": 0.5})
    for gid, u, title in GRIPS:
        out.append({"id": gid, "bone": "tub", "x": u, "y": 0.425, "kind": "support", "title": tx(title), "support": "pin"})
    for name, us, ws, su, sw in FEET:
        dv, dw = foot_dir(su, sw)
        out.append({"id": f"pad-{name}", "bone": f"foot-{name}", "x": FOOT_H, "y": rnd(0.008 * dv), "z": rnd(0.008 * dw), "kind": "contact", "title": tx((f"Pad of the foot at the {'tap' if su > 0 else 'head'} end, {'left' if sw > 0 else 'right'}", f"Standfläche des Fußes am {'Armaturenende' if su > 0 else 'Kopfende'}, {'links' if sw > 0 else 'rechts'}")), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.036, "footprintWidthM": 0.036, "frictionCoefficient": 0.4})
    out.append({"id": "water", "bone": "tub", "x": rnd(WATER_U), "y": rnd(WATER_V), "kind": "load", "title": tx(("Centre of the bath water", "Schwerpunkt des Badewassers"))})
    out.append({"id": "bather", "bone": "tub", "x": 0.72, "y": rnd(WALL), "kind": "load", "title": tx(("Bather on the floor of the bath", "Badende Person auf dem Wannenboden"))})
    return out


REGIONS = ["shell", "feet", "fittings", "bearers", "crate"]
WET_SHARE = None


def binding(state):
    """🌬️ Region bindings: in the yard under the sky, carried, indoors empty, indoors filled."""
    if state == "yard":
        r = {"shell": {"exposedFraction": 0.99, "sunlitFraction": 0.3, "contact": {"fraction": 0.01, "tempC": 18}}, "feet": {"exposedFraction": 0.9, "sunlitFraction": 0.1, "contact": {"fraction": 0.1, "tempC": 18}},
             "fittings": {"exposedFraction": 1, "sunlitFraction": 0.4}, "bearers": {"exposedFraction": 0.72, "sunlitFraction": 0.3, "contact": {"fraction": 0.28, "tempC": 14}}, "crate": {"exposedFraction": 0.95, "sunlitFraction": 0.3, "contact": {"fraction": 0.05, "tempC": 18}}}
    elif state == "carried":
        r = {"shell": {"exposedFraction": 1, "sunlitFraction": 0.3}, "feet": {"exposedFraction": 0.9, "sunlitFraction": 0.1, "contact": {"fraction": 0.1, "tempC": 18}},
             "fittings": {"exposedFraction": 1, "sunlitFraction": 0.4}, "bearers": {"exposedFraction": 0.75, "sunlitFraction": 0.45, "contact": {"fraction": 0.25, "tempC": 14}}, "crate": {"exposedFraction": 0.95, "sunlitFraction": 0.3, "contact": {"fraction": 0.05, "tempC": 18}}}
    else:
        wet = state == "filled"
        shell = {"exposedFraction": 1, "sunlitFraction": 0, "wettedness": 1 if wet else 0}
        if wet:
            shell["contact"] = {"fraction": WET_SHARE, "tempC": WATER_C}
        feet = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 20}} if state != "delivered" else {"exposedFraction": 0.9, "sunlitFraction": 0.1, "contact": {"fraction": 0.1, "tempC": 18}}
        r = {"shell": shell, "feet": feet, "fittings": {"exposedFraction": 1, "sunlitFraction": 0},
             "bearers": {"exposedFraction": 0.75, "sunlitFraction": 0.45, "contact": {"fraction": 0.25, "tempC": 14}}, "crate": {"exposedFraction": 0.95, "sunlitFraction": 0.3, "contact": {"fraction": 0.05, "tempC": 18}}}
    return {"regions": r, "emitters": {}}


def stays(feet):
    """🪨️ Ground reactions of what stays in the yard while the bath is away: the bearers, the crate and, while they lie in it, the feet. They lie on their own, so the supports of the pose carry the bath alone."""
    out = []
    for s in "lr":
        out.append({"id": f"yard-under-bearer-{s}", "kind": "imposed", "title": tx((f"Yard reaction under the {'left' if s == 'l' else 'right'} bearer", f"Bodenreaktion unter dem {'linken' if s == 'l' else 'rechten'} Kantholz")), "bone": f"bearer-{s}", "x": rnd(BEARER_L / 2), "y": 0, "fxN": 0, "fyN": rnd(M_BEARER * G, 3), "source": "literature", "reference": "en-1991-1-1"})
    out.append({"id": "bearers-under-crate", "kind": "imposed", "title": tx(("Bearer reaction under the crate", "Auflagerkraft der Kanthölzer unter der Kiste")), "bone": "crate", "x": rnd(CRATE_CU), "y": rnd(CRATE_CV), "fxN": 0, "fyN": rnd(M_CRATE * G, 3), "source": "literature", "reference": "en-1991-1-1"})
    if feet:
        for name, *_ in FEET:
            out.append({"id": f"crate-under-foot-{name}", "kind": "imposed", "title": tx((f"Crate reaction under the foot {name}", f"Auflagerkraft der Kiste unter dem Fuß {name}")), "bone": f"foot-{name}", "x": rnd(V_FOOT[name][1][0]), "y": rnd(V_FOOT[name][1][1]), "fxN": 0, "fyN": rnd(M_FOOT[name] * G, 3), "source": "literature", "reference": "en-1991-1-1"})
    return out


def water_load():
    """💧️ The filling."""
    return {"id": "bath-water", "kind": "imposed", "title": tx((f"Bath water, {WATER_L * 1000:.0f} l at {WATER_C:.0f} degC", f"Badewasser, {WATER_L * 1000:.0f} l bei {WATER_C:.0f} degC")), "anchor": "water", "fxN": 0, "fyN": rnd(-W_WATER, 3), "source": "literature", "reference": "din-4708-2"}


def bather_load():
    """🧖️ The bather, a load at an anchor."""
    return {"id": "bather-weight", "kind": "occupant", "title": tx((f"Bather, {BATHER_KG:.0f} kg, sitting in the water", f"Badende Person, {BATHER_KG:.0f} kg, im Wasser sitzend")), "anchor": "bather", "fxN": 0, "fyN": rnd(-W_BATHER, 3), "source": "authored-estimate", "reference": "din-33402-2"}


def poses():
    """🧍️ Stored, lifted, reinstalled, filled, bathing and the two key poses of setting it up."""
    def pose(pid, title, desc, bones, contacts, thermal, loads, key=False):
        p = {"id": pid}
        if key:
            p["key"] = True
        p.update({"title": tx(title), "description": tx(desc), "bones": bones, "ground": "authored", "contacts": contacts, "thermal": binding(thermal), "loads": loads})
        return p
    return [
        pose("stored", ("Stored upside down on bearers", "Kopfüber auf Kanthölzern gelagert"), ("The bath lies upside down with the long sides of its roll on two squared bearers in the yard of the component exchange, the waste tail and the four lug bosses up; its four unbolted feet lie in a slatted crate on the bearer ends.", "Die Wanne liegt kopfüber mit den Längsseiten ihres Wulstes auf zwei Kanthölzern im Hof der Bauteilbörse, Ablaufstutzen und die vier Knaggen nach oben; ihre vier abgeschraubten Füße liegen in einer Lattenkiste auf den Kantholzenden."), {}, BEARER_PADS, "yard", []),
        pose("lifted", ("Lifted by four carriers", "Von vier Trägern angehoben"), (f"Four carriers grip under the roll at both ends and hold the inverted bath level {LIFT:.1f} m above the bearers; bearers, crate and feet stay in the yard.", f"Vier Träger greifen an beiden Enden unter den Wulst und halten die umgedrehte Wanne waagerecht {LIFT:.1f} m über den Kanthölzern; Kanthölzer, Kiste und Füße bleiben im Hof.".replace("0.6", "0,6")), LIFTED, [g[0] for g in GRIPS], "carried", stays(True)),
        pose("reinstalled", ("Reinstalled on its four feet", "Auf ihren vier Füßen wieder aufgestellt"), ("The feet are bolted to the lugs again and the bath stands empty on a bathroom floor, the rim 0.62 m above it; bearers and crate lie in the yard.", "Die Füße sind wieder an die Knaggen geschraubt und die Wanne steht leer auf einem Badezimmerboden, der Rand 0,62 m darüber; Kanthölzer und Kiste liegen im Hof."), UPRIGHT, FOOT_PADS, "indoors", stays(False)),
        pose("filled", ("Filled with warm water", "Mit warmem Wasser gefüllt"), (f"{WATER_L * 1000:.0f} l of water at {WATER_C:.0f} degC stand {(LEVEL - WALL) * 100:.0f} cm deep in the bath and warm the cast wall from inside; the four feet carry bath and water.", f"{WATER_L * 1000:.0f} l Wasser von {WATER_C:.0f} degC stehen {(LEVEL - WALL) * 100:.0f} cm tief in der Wanne und erwärmen die Gusswand von innen; die vier Füße tragen Wanne und Wasser."), UPRIGHT, FOOT_PADS, "filled", stays(False) + [water_load()]),
        pose("bathing", ("In use with a bather", "In Gebrauch mit badender Person"), (f"A bather of {BATHER_KG:.0f} kg sits in the water, which rises to {(LEVEL_BATHING - WALL) * 100:.0f} cm, still below the overflow; the feet carry bath, water and bather.", f"Eine badende Person von {BATHER_KG:.0f} kg sitzt im Wasser, das auf {(LEVEL_BATHING - WALL) * 100:.0f} cm steigt und unter dem Überlauf bleibt; die Füße tragen Wanne, Wasser und Person."), UPRIGHT, FOOT_PADS, "filled", stays(False) + [water_load(), bather_load()]),
        pose("delivered-key", ("Set down upside down in the bathroom", "Kopfüber im Bad abgesetzt"), ("The inverted bath is set down on its roll on the bathroom floor; the feet are still in the crate.", "Die umgedrehte Wanne ist auf ihrem Wulst auf dem Badezimmerboden abgesetzt; die Füße liegen noch in der Kiste."), DELIVERED, [g[0] for g in GRIPS], "delivered", stays(True), key=True),
        pose("footed-key", ("Feet bolted on, still upside down", "Füße angeschraubt, noch kopfüber"), ("With the lugs up the four feet are bolted on; the bath is ready to be turned over its tap end.", "Mit den Knaggen nach oben werden die vier Füße angeschraubt; die Wanne ist bereit, über ihr Armaturenende gedreht zu werden."), FOOTED, [g[0] for g in GRIPS], "indoors", stays(False), key=True),
    ]


def clips():
    """🎞️ The lift out of the yard, setting the bath up in the bathroom and one bath."""
    roll_keys = []
    t0, raise_s, turn_s = 2.2, 0.3, 5.4
    dt = turn_s / (len(ROLL_KEYS) - 3)
    t_end = t0 + raise_s + turn_s + raise_s
    for i, (th, x, y) in enumerate(ROLL_KEYS):
        o = {"tub-travel": {"dx": rnd(x - X_TUB)}, "tub-lift": {"dy": rnd(y - Y_TUB)}, "tub": {"angleDeg": th - 180}}
        t = t0 if i == 0 else t_end if i == len(ROLL_KEYS) - 1 else t0 + raise_s + (i - 1) * dt
        roll_keys.append({"t": rnd(t, 3), "pose": "footed-key", "ease": "linear", "bones": o})
    grips = [g[0] for g in GRIPS]
    return [
        {"id": "lift", "title": tx(("Lift off the bearers", "Von den Kanthölzern heben")), "description": tx((f"Four carriers take the inverted bath by its roll and raise it {LIFT:.1f} m; bearers, crate and feet stay where they lie.", f"Vier Träger fassen die umgedrehte Wanne am Wulst und heben sie {LIFT:.1f} m an; Kanthölzer, Kiste und Füße bleiben liegen.".replace("0.6", "0,6"))),
         "durationS": 3, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.5, "pose": "stored", "ease": "smooth"}, {"t": 3, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 0.6} for a in BEARER_PADS] + [{"anchor": a, "fromS": 0.4, "toS": 3} for a in grips],
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.5, "title": tx(("Taking hold", "Zufassen"))}, {"id": "raise", "fromS": 0.5, "toS": 3, "title": tx(("Raising", "Anheben"))}],
         "events": [{"t": 0.6, "kind": "contact-off", "title": tx(("Roll leaves the bearers", "Wulst verlässt die Kanthölzer"))}], "tracks": []},
        {"id": "set-up", "title": tx(("Set up in the bathroom", "Im Bad aufstellen")), "description": tx((f"The carried bath is set down upside down on the bathroom floor (a cut for the way there), the feet are bolted to the upturned lugs (a cut), then the carriers raise it {CLEAR * 1000:.0f} mm, turn it end over end over its tap end just clear of the floor and set it down on its feet.", f"Die getragene Wanne wird kopfüber auf dem Badezimmerboden abgesetzt (ein Schnitt für den Weg dorthin), die Füße werden an die nach oben zeigenden Knaggen geschraubt (ein Schnitt), dann heben die Träger sie {CLEAR * 1000:.0f} mm an, wenden sie knapp über dem Boden über ihr Armaturenende und setzen sie auf ihre Füße ab.")),
         "durationS": rnd(t_end + 0.8, 3), "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "lifted", "ease": "step"}, {"t": 1.0, "pose": "delivered-key", "ease": "step"}] + roll_keys + [{"t": rnd(t_end + 0.8, 3), "pose": "reinstalled", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": rnd(t_end, 3)} for a in grips] + [{"anchor": a, "fromS": rnd(t_end, 3), "toS": rnd(t_end + 0.8, 3)} for a in FOOT_PADS],
         "phases": [{"id": "carried", "fromS": 0, "toS": 1.0, "title": tx(("Carried", "Getragen"))}, {"id": "feet", "fromS": 1.0, "toS": t0, "title": tx(("Bolting the feet on", "Füße anschrauben"))}, {"id": "turn", "fromS": t0, "toS": rnd(t_end, 3), "title": tx(("Turning over the tap end", "Wenden über das Armaturenende"))}, {"id": "stand", "fromS": rnd(t_end, 3), "toS": rnd(t_end + 0.8, 3), "title": tx(("Standing", "Stehen"))}],
         "events": [{"t": 1.0, "kind": "motion", "title": tx(("Set down in the bathroom (cut)", "Im Bad abgesetzt (Schnitt)"))}, {"t": t0, "kind": "motion", "title": tx(("Feet bolted on (cut)", "Füße angeschraubt (Schnitt)"))}, {"t": rnd(t0 + raise_s + turn_s / 2, 3), "kind": "motion", "title": tx(("Upright on its tap end", "Senkrecht auf dem Armaturenende"))}, {"t": rnd(t_end, 3), "kind": "contact-on", "title": tx(("All four feet on the floor", "Alle vier Füße am Boden"))}], "tracks": []},
        {"id": "bath", "title": tx(("One bath", "Ein Bad")), "description": tx((f"The bath is filled with {WATER_L * 1000:.0f} l at {WATER_C:.0f} degC, a bather gets in, soaks and gets out, and the water is let off.", f"Die Wanne wird mit {WATER_L * 1000:.0f} l von {WATER_C:.0f} degC gefüllt, eine Person steigt ein, badet und steigt aus, und das Wasser wird abgelassen.")),
         "durationS": 16, "fps": 25, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 4, "pose": "filled", "ease": "smooth"}, {"t": 6, "pose": "bathing", "ease": "smooth"}, {"t": 10, "pose": "bathing", "ease": "smooth"}, {"t": 12, "pose": "filled", "ease": "smooth"}, {"t": 16, "pose": "reinstalled", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 16} for a in FOOT_PADS],
         "phases": [{"id": "fill", "fromS": 0, "toS": 4, "title": tx(("Filling", "Füllen"))}, {"id": "soak", "fromS": 4, "toS": 12, "title": tx(("Bathing", "Baden"))}, {"id": "drain", "fromS": 12, "toS": 16, "title": tx(("Draining", "Ablassen"))}],
         "events": [{"t": 4, "kind": "load-on", "title": tx(("Filled", "Gefüllt"))}, {"t": 6, "kind": "load-on", "title": tx(("Bather in the water", "Person im Wasser"))}, {"t": 12, "kind": "load-off", "title": tx(("Bather out", "Person ausgestiegen"))}, {"t": 16, "kind": "load-off", "title": tx(("Drained", "Abgelassen"))}],
         "tracks": [{"target": "region:shell:wettedness", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 13, "v": 1}, {"t": 16, "v": 0}]}]},
    ]


def body_shape(sid, bone, of, tone, region, material, z, role="body"):
    """✏️ A drawn part that is the projection of its solids."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "region": region, "material": material, "kind": "body", "of": of}


def stroke(sid, points, z, role="detail"):
    """🖋️ An open stroke on the outside of the bath in tub coordinates (side elevation only)."""
    return {"id": sid, "bone": "tub", "role": role, "z": z, "filled": False, "tone": 0.3, "region": "shell", "material": "cast-iron-enamelled", "kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in points], "closed": False}


def views(sc, body):
    """🗺️ The three drawings of one scale: every part is the projection of its own solids of this scale, painted from far to near as it lies in the yard; the side elevation adds the hand-drawn traces on the painted outside."""
    ids = {s["id"] for s in body}
    crate = crate_solids(sc)
    out = []
    z = 1.0

    def add(sid, bone, of, tone, region, material, role="body"):
        nonlocal z
        of = [o for o in of if o in ids]
        if of:
            out.append(body_shape(sid, bone, of, tone, region, material, rnd(z, 2), role))
            z += 0.1
    add("bearer-l", "bearer-l", ["bearer-l"], 0.62, "bearers", "softwood")
    add("bearer-r", "bearer-r", ["bearer-r"], 0.62, "bearers", "softwood")
    if sc in SPLIT:
        add("rim", "tub", ["rim"], 0.92, "shell", "cast-iron-enamelled")
        add("wall", "tub", ["wall"], 0.78, "shell", "cast-iron-enamelled")
        add("bottom", "tub", ["bottom"], 0.72, "shell", "cast-iron-enamelled")
        for name, *_ in FEET:
            add(f"lug-{name}", "tub", [f"lug-{name}"], 0.6, "shell", "cast-iron-enamelled", "detail")
    else:
        add("tub", "tub", ["tub"], 0.8, "shell", "cast-iron-enamelled")
    add("waste", "tub", ["waste"], 0.45, "fittings", "brass-tarnished", "detail" if sc != 500 else "body")
    add("overflow", "tub", ["overflow"], 0.45, "fittings", "brass-tarnished", "detail")
    add("rim-chip", "tub", ["rim-chip"], 0.2, "shell", "cast-iron-rusted", "detail")
    add("crate-bottom", "crate", [s["id"] for s in crate[0]], 0.66, "crate", "softwood")
    add("crate-posts", "crate", [s["id"] for s in crate[1]], 0.58, "crate", "softwood")
    for name, *_ in FEET:
        add(f"foot-{name}", f"foot-{name}", [f"foot-{name}"], 0.3, "feet", "cast-iron-painted")
    add("crate-slats", "crate", [s["id"] for s in crate[2]], 0.64, "crate", "softwood")
    elevation = list(out)
    if sc == 50:
        elevation += [
            stroke("roll-shadow", [(0.10, 0.424), (0.40, 0.4215), (0.85, 0.421), (1.30, 0.4215), (1.60, 0.424)], 9.0),
            stroke("flake-1", [(0.42, 0.30), (0.47, 0.325), (0.53, 0.318), (0.56, 0.29), (0.52, 0.268), (0.45, 0.275), (0.42, 0.30)], 9.1, "texture"),
            stroke("flake-2", [(0.98, 0.19), (1.03, 0.214), (1.10, 0.205), (1.12, 0.178), (1.06, 0.16), (1.00, 0.168), (0.98, 0.19)], 9.2, "texture"),
            stroke("flake-3", [(1.28, 0.33), (1.33, 0.348), (1.38, 0.335), (1.37, 0.31), (1.31, 0.305), (1.28, 0.33)], 9.3, "texture"),
            stroke("rust-run-1", [(0.50, 0.268), (0.502, 0.22), (0.498, 0.17)], 9.4, "texture"),
            stroke("rust-run-2", [(1.05, 0.16), (1.052, 0.12), (1.049, 0.085)], 9.5, "texture"),
            stroke("limescale-line", [(0.25, 0.385), (0.60, 0.383), (1.10, 0.383), (1.50, 0.385)], 9.6, "texture"),
        ]
    elif sc == 100:
        elevation += [
            stroke("roll-shadow", [(0.12, 0.42), (0.85, 0.418), (1.58, 0.42)], 9.0),
            stroke("flake-1", [(0.42, 0.30), (0.50, 0.325), (0.56, 0.29), (0.48, 0.268), (0.42, 0.30)], 9.1),
            stroke("flake-2", [(0.98, 0.19), (1.06, 0.214), (1.12, 0.178), (1.02, 0.162), (0.98, 0.19)], 9.2),
        ]
    return {"elevation": elevation, "front": [dict(s) for s in out], "plan": [dict(s) for s in out]}


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

DECISIONS = {
    50: {
        "silhouette": ("The roll-top bath upside down: the rolled rim on two squared bearers, the bulging wall, the dished bottom with four lug bosses and the brass waste tail on top, the slipper slope of the head end longer than the steep tap end; beside it on the bearer ends the slatted crate with the four ball-and-claw feet. Every part is drawn as the projection of its own solid of this scale, so the three views stay true when the bath is lifted, turned over its tap end and stood on its feet.", "Die Rollrandwanne kopfüber: der gerollte Wulst auf zwei Kanthölzern, die bauchige Wand, der gewölbte Boden mit vier Knaggen und dem Messing-Ablaufstutzen obenauf, die flache Schräge des Kopfendes länger als das steile Armaturenende; daneben auf den Kantholzenden die Lattenkiste mit den vier Klauenfüßen. Jedes Teil ist als Projektion seines eigenen Körpers dieses Maßstabs gezeichnet, so bleiben die drei Ansichten richtig, wenn die Wanne gehoben, über ihr Armaturenende gewendet und auf ihre Füße gestellt wird."),
        "retained": ("Roll, wall and bottom as three parts of the casting, the four lug bosses, waste with backnut and flange, overflow, the chip in the enamel of the roll, each foot with lug plate, knee, ankle and clawed ball, every board, slat and post of the crate, the worn arrises of the bearers.", "Wulst, Wand und Boden als drei Teile des Gussstücks, die vier Knaggen, Ablauf mit Gegenmutter und Flansch, Überlauf, die Abplatzung im Email des Wulstes, jeder Fuß mit Knaggenplatte, Knie, Fessel und Klauenkugel, jedes Brett, jede Latte und jeder Pfosten der Kiste, die abgenutzten Kanten der Kanthölzer."),
        "merged": ("The 1 mm of enamel is one with the 6 mm of iron of the wall; the nails of the crate and the bolts of the feet are not drawn.", "Das 1 mm Email ist eins mit den 6 mm Eisen der Wand; die Nägel der Kiste und die Schrauben der Füße sind nicht gezeichnet."),
        "omitted": ("Taps and supply pipes (the bath has no tap holes; they stand beside it), plug and chain, the dovetail slots of the lugs.", "Armaturen und Zuleitungen (die Wanne hat keine Hahnlöcher; sie stehen daneben), Stopfen und Kette, die Schwalbenschwanznuten der Knaggen."),
        "thinElements": ("The 7 mm wall is drawn at its true thickness as part of the closed shell; the 18 mm crate boards are above the smallest feature.", "Die 7-mm-Wand ist in wahrer Dicke als Teil der geschlossenen Schale gezeichnet; die 18-mm-Kistenbretter liegen über dem kleinsten Merkmal."),
        "hatching": ("No hatches. In the side elevation fine strokes mark the shadow under the roll, three patches of flaking paint, two rust runs and the old limescale line.", "Keine Schraffuren. In der Seitenansicht markieren feine Striche den Schatten unter dem Wulst, drei Flecken abblätternder Farbe, zwei Rostläufer und die alte Kalklinie."),
        "styles": ("Tones: enamel roll lightest, painted wall and bottom a step darker, brass mid grey, feet and the chip dark, softwood mid.", "Töne: Emailwulst am hellsten, gestrichene Wand und Boden eine Stufe dunkler, Messing mittelgrau, Füße und Abplatzung dunkel, Nadelholz mittel."),
        "overlays": ("Thermal colours fill the same parts by region; forces act at the bearer contacts, the grips under the roll and the foot pads.", "Thermische Farben füllen dieselben Teile nach Region; Kräfte greifen an den Kantholzkontakten, den Griffen unter dem Wulst und den Fußflächen an."),
    },
    100: {
        "silhouette": ("The inverted bath with its roll on the two bearers, the lug bosses and the waste tail on the bottom, and the crate with the feet on the bearer ends; all parts are projections of the 1:100 solids, which are modelled anew with fewer rings and a five-point roll.", "Die umgedrehte Wanne mit dem Wulst auf den zwei Kanthölzern, Knaggen und Ablaufstutzen auf dem Boden, und die Kiste mit den Füßen auf den Kantholzenden; alle Teile sind Projektionen der 1:100-Körper, die mit weniger Ringen und einem Fünf-Punkt-Wulst neu modelliert sind."),
        "retained": ("Roll, wall, bottom, lug bosses, waste, overflow, feet with plate, knee, ankle and ball, crate posts and slats.", "Wulst, Wand, Boden, Knaggen, Ablauf, Überlauf, Füße mit Platte, Knie, Fessel und Kugel, Kistenpfosten und Latten."),
        "merged": ("The bottom boards of the crate are one plate, the claw lobes are one ball, backnut and flange of the waste are one 64 mm collar, the arrises of the bearers are square.", "Die Bodenbretter der Kiste sind eine Platte, die Klauen sind eine Kugel, Gegenmutter und Flansch des Ablaufs sind ein 64-mm-Bund, die Kanten der Kanthölzer sind scharf."),
        "omitted": ("The chip in the enamel, the rust runs and the limescale line.", "Die Abplatzung im Email, die Rostläufer und die Kalklinie."),
        "thinElements": ("The cast wall keeps its 7 mm inside the closed shell; the 18 mm slats are above the 15 mm feature.", "Die Gusswand behält ihre 7 mm in der geschlossenen Schale; die 18-mm-Latten liegen über dem 15-mm-Merkmal."),
        "hatching": ("No hatches; the shadow under the roll and two paint flakes are detail strokes.", "Keine Schraffuren; der Schatten unter dem Wulst und zwei Farbabplatzungen sind Detailstriche."),
        "styles": ("Tones as at 1:50.", "Töne wie bei 1:50."),
        "overlays": ("As at 1:50.", "Wie bei 1:50."),
    },
    200: {
        "silhouette": ("One bowl with the roll as its lower edge on the two bearers, the waste stub on top, and the crate as a closed board box with the feet in it.", "Eine Schale mit dem Wulst als unterer Kante auf den zwei Kanthölzern, der Ablaufstutzen obenauf, und die Kiste als geschlossener Bretterkasten mit den Füßen darin."),
        "retained": ("Bowl with roll, waste stub, the four feet as plate, knee, ankle and ball, crate walls and bottom, bearers.", "Schale mit Wulst, Ablaufstutzen, die vier Füße als Platte, Knie, Fessel und Kugel, Kistenwände und Boden, Kanthölzer."),
        "merged": ("Roll, wall and bottom are one casting; the lug bosses are part of the feet, which reach 32 mm higher into the corner of the bottom; the slats of the crate are closed walls.", "Wulst, Wand und Boden sind ein Gussstück; die Knaggen sind Teil der Füße, die 32 mm höher in die Bodenecke reichen; die Latten der Kiste sind geschlossene Wände."),
        "omitted": ("Overflow, chip, paint flakes, slat gaps, crate posts.", "Überlauf, Abplatzung, Farbabplatzungen, Lattenfugen, Kistenpfosten."),
        "thinElements": ("The crate walls and its bottom keep their 18 mm as a hollow box and a declared sheet; the cast wall keeps 7 mm inside the closed bowl.", "Die Kistenwände und ihr Boden behalten ihre 18 mm als Hohlkasten und deklarierte Platte; die Gusswand behält 7 mm in der geschlossenen Schale."),
        "hatching": ("None.", "Keine."),
        "styles": ("Three tones: bath light, timber mid, feet dark.", "Drei Töne: Wanne hell, Holz mittel, Füße dunkel."),
        "overlays": ("As at 1:50.", "Wie bei 1:50."),
    },
    500: {
        "silhouette": ("A few filled shapes: the bowl of the bath with its slipper outline on the two bearers and the block of the crate beside it. The waste is widened to a 76 mm stub so that it prints, which is 28 mm more than its true diameter, and its tail stands 53 mm instead of 45 mm above the bottom, so that what the bowl leaves in sight of it still prints at 1:350, the fine end of the range.", "Wenige gefüllte Formen: die Schale der Wanne mit ihrem Schrägumriss auf den zwei Kanthölzern und der Block der Kiste daneben. Der Ablauf ist auf einen 76-mm-Stutzen verbreitert, damit er druckbar ist, das sind 28 mm mehr als sein wahrer Durchmesser, und sein Stutzen steht 53 mm statt 45 mm über dem Boden, damit das, was die Schale von ihm sichtbar lässt, auch bei 1:350, dem feinen Ende des Bereichs, noch druckbar ist."),
        "retained": ("Bowl, widened waste stub, bearers, crate block, each foot as one tapered block.", "Schale, verbreiterter Ablaufstutzen, Kanthölzer, Kistenblock, jeder Fuß als ein verjüngter Block."),
        "merged": ("The whole casting is one bowl of twelve sides with a two-point roll; the crate with its boards is one block that encloses the feet while they lie in it; a foot is one block from the corner of the bottom to the pad, widened to 78 mm at the pad (true ball 60 mm).", "Das ganze Gussstück ist eine zwölfseitige Schale mit Zwei-Punkt-Wulst; die Kiste mit ihren Brettern ist ein Block, der die Füße umschließt, solange sie darin liegen; ein Fuß ist ein Block von der Bodenecke bis zur Standfläche, an der Standfläche auf 78 mm verbreitert (wahre Kugel 60 mm)."),
        "omitted": ("Overflow, lug bosses, chip, every trace of paint and rust.", "Überlauf, Knaggen, Abplatzung, alle Farb- und Rostspuren."),
        "thinElements": ("No thin element is drawn on its own.", "Kein dünnes Element ist für sich gezeichnet."),
        "hatching": ("None.", "Keine."),
        "styles": ("Two tones: bath light, timber and feet darker.", "Zwei Töne: Wanne hell, Holz und Füße dunkler."),
        "overlays": ("As at 1:50, merged per part.", "Wie bei 1:50, je Teil zusammengefasst."),
    },
}

VOLUME_DECISIONS = {
    50: [("The 1:50 body is the casting as found: the shell with its true 7 mm wall as three closed meshes cut where the casting changes direction (the dished bottom, the bulging wall ring of 48 sides and the roll of the rim with eight points on its section), four lug bosses grown into the corners of the bottom, the brass waste with flange, backnut and G 1 1/2 tail, the overflow at the tap end, the chip in the enamel on the flank of the roll, and the four ball-and-claw feet with lug plate, knee, ankle and a ball with three claw lobes. The bearers are 100 x 100 mm squared timbers with worn arrises; the crate is built board by board: five bottom boards, four posts and three 70 mm slats on each side.", "Der 1:50-Körper ist das Gussstück im vorgefundenen Zustand: die Schale mit ihrer wahren 7-mm-Wand als drei geschlossene Netze, getrennt, wo das Gussstück die Richtung wechselt (der gewölbte Boden, der bauchige Wandring mit 48 Seiten und der Wulst des Randes mit acht Punkten im Querschnitt), vier in die Bodenecken gewachsene Knaggen, der Messingablauf mit Flansch, Gegenmutter und G-1-1/2-Stutzen, der Überlauf am Armaturenende, die Abplatzung im Email an der Flanke des Wulstes und die vier Klauenfüße mit Knaggenplatte, Knie, Fessel und einer Kugel mit drei Klauen. Die Kanthölzer sind 100 x 100 mm mit abgenutzten Kanten; die Kiste ist Brett für Brett gebaut: fünf Bodenbretter, vier Pfosten und je Seite drei 70-mm-Latten."),
         ("Thermal: every body solid is its own thermal surface ({of} references) in five regions. Structure: bottom, wall and roll are the member of the tub bone, the lug bosses its joints, each foot and each bearer the member of its bone, the posts and slats of the crate its members, with a marker at every centre of mass; waste, overflow and chip carry nothing and are absent.", "Thermik: jeder Körper ist seine eigene thermische Oberfläche ({of}-Verweise) in fünf Regionen. Tragwerk: Boden, Wand und Wulst sind das Stabglied des Wannenknochens, die Knaggen seine Knoten, jeder Fuß und jedes Kantholz das Stabglied seines Knochens, Pfosten und Latten der Kiste ihre Stabglieder, mit einer Marke in jedem Schwerpunkt; Ablauf, Überlauf und Abplatzung tragen nichts und fehlen.")],
    100: [("At 1:100 (15 mm feature) the shell is modelled anew with 32 sides, six stations up the wall and a five-point roll, still as bottom, wall and roll with the true 7 mm wall; the lug bosses have eight sides, the feet six slices of twelve sides without claw lobes, the waste a 54 mm tail on a 64 mm collar that merges backnut and flange, the chip is left out, the bearers are square and the bottom of the crate is one plate under the same posts and slats.", "Bei 1:100 (15-mm-Merkmal) ist die Schale mit 32 Seiten, sechs Stationen die Wand hinauf und einem Fünf-Punkt-Wulst neu modelliert, weiterhin als Boden, Wand und Wulst mit der wahren 7-mm-Wand; die Knaggen haben acht Seiten, die Füße sechs Scheiben mit zwölf Seiten ohne Klauen, der Ablauf ein 54-mm-Stutzen auf einem 64-mm-Bund, der Gegenmutter und Flansch verschmilzt, die Abplatzung entfällt, die Kanthölzer sind scharfkantig und der Kistenboden ist eine Platte unter denselben Pfosten und Latten."),
          ("Thermal and structure lists follow the solids of this scale by references, as at 1:50.", "Thermik- und Tragwerksliste folgen den Körpern dieses Maßstabs über Verweise, wie bei 1:50.")],
    200: [("At 1:200 (30 mm feature) the casting is one hollow bowl of twenty sides with four stations and a three-point roll; the overflow and the lug bosses are left out, the feet take the bosses in and are four slices of eight sides, the waste is a plain 52 mm stub, and the crate is a hollow board box (walls as one extrusion with a hole, the 18 mm bottom a declared sheet).", "Bei 1:200 (30-mm-Merkmal) ist das Gussstück eine hohle Schale mit zwanzig Seiten, vier Stationen und einem Drei-Punkt-Wulst; Überlauf und Knaggen entfallen, die Füße nehmen die Knaggen auf und sind vier Scheiben mit acht Seiten, der Ablauf ist ein glatter 52-mm-Stutzen, und die Kiste ist ein hohler Bretterkasten (Wände als eine Extrusion mit Loch, der 18-mm-Boden ein deklariertes Blatt)."),
          ("Thermal and structure lists reference these solids; the bowl is the member of the tub bone.", "Thermik- und Tragwerksliste verweisen auf diese Körper; die Schale ist das Stabglied des Wannenknochens.")],
    500: [("At 1:500 (75 mm feature) the casting is one hollow bowl of twelve sides with three stations and a two-point roll, the waste a 76 mm stub 53 mm long (widened from 48 mm and lengthened from 45 mm so that the fittings region keeps a printable solid), each foot one tapered block of four sides from the corner of the bottom to a 78 mm pad, the bearers plain bars and the crate one solid block that encloses the feet lying in it.", "Bei 1:500 (75-mm-Merkmal) ist das Gussstück eine hohle zwölfseitige Schale mit drei Stationen und einem Zwei-Punkt-Wulst, der Ablauf ein 76-mm-Stutzen von 53 mm Länge (von 48 mm verbreitert und von 45 mm verlängert, damit die Region der Armaturen einen druckbaren Körper behält), jeder Fuß ein verjüngter vierseitiger Block von der Bodenecke bis zu einer 78-mm-Standfläche, die Kanthölzer glatte Stäbe und die Kiste ein massiver Block, der die darin liegenden Füße umschließt."),
          ("Thermal and structure lists reference these solids. The model is already minimal: one solid per bone and region.", "Thermik- und Tragwerksliste verweisen auf diese Körper. Das Modell ist bereits minimal: ein Körper je Knochen und Region.")],
}


def volume(sc):
    """🧊️ One authored volume: body, thermal (references with regions) and structure (members, joints, masses)."""
    tub = tub_solids(sc)
    feet = foot_solids(sc)
    bottom, posts, slats = crate_solids(sc)
    bearers = bearer_solids(sc)
    body = [s for s, _ in tub] + [s for s, _ in feet] + bearers + bottom + posts + slats
    region_of = {s["id"]: r for s, r in tub + feet}
    region_of.update({s["id"]: "bearers" for s in bearers})
    region_of.update({s["id"]: "crate" for s in bottom + posts + slats})
    thermal = [{"id": f"th-{s['id']}", "of": s["id"], "region": region_of[s["id"]]} for s in body]
    structure = []
    for s, _ in tub:
        if s["id"] in ("bottom", "wall", "rim", "tub"):
            structure.append({"id": f"st-{s['id']}", "of": s["id"], "member": "tub", "part": "member"})
        elif s["id"].startswith("lug-"):
            structure.append({"id": f"st-{s['id']}", "of": s["id"], "member": "tub", "part": "joint"})
    for s, _ in feet:
        structure.append({"id": f"st-{s['id']}", "of": s["id"], "member": s["bone"], "part": "member"})
    for s in bearers:
        structure.append({"id": f"st-{s['id']}", "of": s["id"], "member": s["bone"], "part": "member"})
    for s in bottom + posts + slats:
        structure.append({"id": f"st-{s['id']}", "of": s["id"], "member": "crate", "part": "member"})
    rm = {50: 0.02, 100: 0.025, 200: 0.035, 500: 0.05}[sc]

    def mass(sid, bone, material, at):
        structure.append({"id": sid, "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.1, "radii": [rm, rm, rm], "transform": {"translation": [rnd(a) for a in at]}, "member": bone, "part": "mass"})
    mass("mass-tub", "tub", "cast-iron-enamelled", (TUB_COM[0], TUB_COM[1], 0))
    for name, *_ in FEET:
        c = V_FOOT[name][1]
        mass(f"mass-foot-{name}", f"foot-{name}", "cast-iron-painted", c)
    for s in "lr":
        mass(f"mass-bearer-{s}", f"bearer-{s}", "softwood", (BEARER_L / 2, 0, 0))
    mass("mass-crate", "crate", "softwood", (CRATE_CU, CRATE_CV, 0))
    return {"status": "authored", "denominator": sc, "body": body, "thermal": thermal, "structure": structure, "decisions": [tx(d) for d in VOLUME_DECISIONS[sc]]}


def representation(sc, vol):
    """🗺️ One authored representation."""
    lo, hi = RANGE[sc]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": [], "geometry": views(sc, vol["body"]), "decisions": {k: tx(v) for k, v in DECISIONS[sc].items()}}


def estimate_areas():
    """📐️ The outer areas of the five regions from the 1:50 model."""
    boss = sum(mesh_area(*b) for b in BOSS_50) * 0.5
    crate = 0.0
    for group in crate_solids(50):
        for s in group:
            a, b, c = s["size"]
            crate += 2 * (a * b + b * c + a * c)
    return {"shell": round(A_SHELL + boss, 3), "feet": round(sum(A_FOOT.values()), 3), "fittings": round(revolve_area(WASTE[50]) + revolve_area(OVERFLOW[50]), 3),
            "bearers": round(2 * (0.4 * BEARER_L + 2 * 0.01), 3), "crate": round(crate * 0.9, 3)}


AREAS_FILE = os.path.join(HERE, "areas.json")


def thermal_model(areas):
    """🌡️ Five passive regions with the data of the aged surfaces."""
    def region(rid, title, material, area, char, geom, sky, cap, src, ref, layers=None, extra=None):
        r = {"id": rid, "title": tx(title), "kind": "surface", "model": "passive", "material": material, "areaM2": area, "characteristicLengthM": char, "geometry": geom, "skyViewFactor": sky, "layers": layers or [], "heatCapacityJM2K": cap, "source": src, "reference": ref}
        if extra:
            r.update(extra)
        return r
    cap_wall = round((0.006 * RHO_IRON * 460 + 0.001 * 2500 * 750) / 2)
    return {
        "environment": {"airTempC": 18, "meanRadiantTempC": 18, "skyTempC": 6, "groundTempC": 16, "relativeHumidity": 0.6, "windMS": 1.5, "windDirectionDeg": 90, "solarWM2": 550, "diffuseFraction": 0.25, "pressurePa": 101325},
        "operating": [],
        "regions": [
            region("shell", ("Cast shell: enamel inside and on the roll, old paint outside", "Gussschale: Email innen und am Wulst, alte Farbe außen"), "cast-iron-enamelled", areas["shell"], 0.47, "vertical-plate", 0.35, cap_wall, "authored-estimate", "en-iso-10456", extra={"ratedPowerW": 0, "ratedPowerBasis": "passive"}),
            region("feet", ("Four cast ball-and-claw feet", "Vier gegossene Klauenfüße"), "cast-iron-painted", areas["feet"], 0.135, "cylinder", 0.3, round(0.012 * RHO_IRON * 460), "authored-estimate", "en-iso-10456"),
            region("fittings", ("Brass waste and overflow", "Messing-Ablauf und -Überlauf"), "brass-tarnished", areas["fittings"], 0.05, "cylinder", 0.5, round(0.003 * RHO_BRASS * 380), "authored-estimate", "en-iso-10456"),
            region("bearers", ("Weathered softwood bearers", "Verwitterte Kanthölzer aus Nadelholz"), "softwood", areas["bearers"], 0.1, "horizontal-plate-up", 0.6, 24000, "authored-estimate", "en-iso-13786"),
            region("crate", ("Weathered softwood crate", "Verwitterte Lattenkiste aus Nadelholz"), "softwood", areas["crate"], 0.25, "vertical-plate", 0.5, round(0.009 * RHO_WOOD * 1600), "authored-estimate", "en-iso-10456"),
        ],
        "emitters": [],
        "assumptions": [
            tx((f"The wall is 6 mm of grey cast iron (7200 kg/m3, 460 J/(kg K), 50 W/(m K)) with about 1 mm of vitreous enamel (glass: 2500 kg/m3, 750 J/(kg K), 1.0 W/(m K)); its resistance of 0.0011 m2K/W is negligible, so both faces follow the water. The area of the shell counts both faces, inside and outside, so each square metre stores half of the wall: {cap_wall} J/(m2 K).", f"Die Wand besteht aus 6 mm Grauguss (7200 kg/m3, 460 J/(kg K), 50 W/(m K)) mit etwa 1 mm Email (Glas: 2500 kg/m3, 750 J/(kg K), 1,0 W/(m K)); ihr Widerstand von 0,0011 m2K/W ist vernachlässigbar, beide Seiten folgen also dem Wasser. Die Fläche der Schale zählt beide Seiten, innen und außen, jeder Quadratmeter speichert daher die halbe Wand: {cap_wall} J/(m2 K).")),
            tx(("Aged surfaces differ from new ones: the white enamel, dulled by scouring and limescale, and the chalked cream oil paint both emit about 0.9; the one shell region takes the solar absorptance of the weathered paint, 0.6 (new cream paint about 0.4, new white enamel about 0.25), because upside down in the yard only the painted outside sees the sun and indoors no sun reaches the bath. Tarnished brass emits about 0.4 instead of 0.05 when polished; the black feet absorb 0.85 (authored estimates after ASHRAE).", "Gealterte Oberflächen unterscheiden sich von neuen: das weiße Email, durch Scheuern und Kalk stumpf, und die gekreidete cremefarbene Ölfarbe strahlen beide mit etwa 0,9; die eine Schalenregion erhält die solare Absorption der verwitterten Farbe, 0,6 (neue cremefarbene Farbe etwa 0,4, neues weißes Email etwa 0,25), weil kopfüber im Hof nur die gestrichene Außenseite die Sonne sieht und drinnen keine Sonne die Wanne erreicht. Angelaufenes Messing strahlt mit etwa 0,4 statt 0,05 im polierten Zustand; die schwarzen Füße absorbieren 0,85 (Schätzungen nach ASHRAE).")),
            tx((f"Filled, {WET_SHARE:.2f} of the shell area (the inside up to the water line of {WATER_L * 1000:.0f} l, {WET_AREA:.2f} m2) is in contact with water at {WATER_C:.0f} degC and the surface is wet; the pads of the feet stand on a 20 degC floor.", f"Gefüllt stehen {WET_SHARE:.2f} der Schalenfläche (die Innenseite bis zur Wasserlinie von {WATER_L * 1000:.0f} l, {WET_AREA:.2f} m2) in Kontakt mit Wasser von {WATER_C:.0f} degC und die Oberfläche ist nass; die Standflächen der Füße stehen auf einem 20 degC warmen Boden.".replace("0.", "0,"))),
            tx(("Timber stores heat in about 36 mm (half the 24 h penetration depth for 0.13 W/(m K), 420 kg/m3, 1600 J/(kg K)), the 18 mm crate boards in half their thickness. Reference case: a mild sunny day in the yard; the reinstalled poses stand indoors out of the sun. The bath is no device and has no nameplate (0 W).", "Holz speichert Wärme in etwa 36 mm (die Hälfte der 24-h-Eindringtiefe für 0,13 W/(m K), 420 kg/m3, 1600 J/(kg K)), die 18-mm-Kistenbretter in ihrer halben Dicke. Referenzfall: ein milder sonniger Tag im Hof; die wieder eingebauten Posen stehen drinnen ohne Sonne. Die Wanne ist kein Gerät und hat kein Typenschild (0 W).")),
        ],
        "passengers": [],
    }


def main():
    """🏁️ Write the document."""
    global WET_SHARE
    areas = estimate_areas()
    if os.path.exists(AREAS_FILE):
        areas.update(json.load(open(AREAS_FILE)))
    WET_SHARE = round(WET_AREA / areas["shell"], 2)
    mass_total = M_TUB + sum(M_FOOT.values()) + 2 * M_BEARER + M_CRATE
    m_feet = sum(M_FOOT.values())
    volumes = {str(sc): volume(sc) for sc in (50, 100, 200, 500)}
    asset = {
        "id": SLUG, "category": "components",
        "title": tx(("Reclaimed Cast-Iron Bathtub", "Gebrauchte Gusseisenbadewanne")),
        "summary": tx((f"A freestanding roll-top bath of enamelled grey cast iron from about 1910, 1.70 x 0.75 m, 0.47 m deep with a 7 mm wall, a slipper slope at the head end, brass waste and overflow and four ball-and-claw feet, {M_TUB + m_feet:.0f} kg. The enamel is chipped on the roll, the cream paint of the outside flakes over rust. In the yard it lies upside down on two squared bearers with its unbolted feet in a slatted crate; four carriers lift it by the roll, and reinstalled it stands 0.62 m high on its feet, filled with {WATER_L * 1000:.0f} l of water at {WATER_C:.0f} degC.", f"Eine freistehende Rollrandwanne aus emailliertem Grauguss von etwa 1910, 1,70 x 0,75 m, 0,47 m tief mit 7 mm Wand, flacher Schräge am Kopfende, Messing-Ablauf und -Überlauf und vier Klauenfüßen, {M_TUB + m_feet:.0f} kg. Das Email ist am Wulst abgeplatzt, die cremefarbene Farbe der Außenseite blättert über Rost. Im Hof liegt sie kopfüber auf zwei Kanthölzern, ihre abgeschraubten Füße in einer Lattenkiste; vier Träger heben sie am Wulst, und wieder eingebaut steht sie 0,62 m hoch auf ihren Füßen, gefüllt mit {WATER_L * 1000:.0f} l Wasser von {WATER_C:.0f} degC.")),
        "tags": [{"id": i, "title": {"en": en, "de": de}} for i, en, de in TAGS],
        "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in REFS],
                       "notes": tx((f"Dimensions authored after typical single-ended roll-top baths of the 1700 mm size; no single object was measured and no maker is reproduced. Shell {M_SHELL:.1f} kg from the volume of the 1:50 mesh at 7200 kg/m3, lug bosses {M_BOSSES:.1f} kg, fittings {M_FIT:.1f} kg, each foot {m_feet / 4:.2f} kg (hollow-backed casting, {FOOT_FILL:.2f} of its envelope); capacity to 30 mm below the overflow {BRIM_L * 1000:.0f} l.", f"Maße nach typischen einseitig geneigten Rollrandwannen der Größe 1700 mm; kein einzelnes Objekt wurde gemessen und kein Hersteller nachgebildet. Schale {M_SHELL:.1f} kg aus dem Volumen des 1:50-Netzes bei 7200 kg/m3, Knaggen {M_BOSSES:.1f} kg, Armaturen {M_FIT:.1f} kg, jeder Fuß {m_feet / 4:.2f} kg (rückseitig hohler Guss, {FOOT_FILL:.2f} seiner Hülle); Fassungsvermögen bis 30 mm unter dem Überlauf {BRIM_L * 1000:.0f} l."))}),
        "dimensions": {"heightM": rnd(Y_TUB + 0.045, 4), "widthM": BEARER_L, "depthM": 0.75, "massKg": round(mass_total, 3)},
        "materials": materials(),
        "rig": rig(),
        "anchors": anchors(),
        "representations": {str(sc): representation(sc, volumes[str(sc)]) for sc in (50, 100, 200, 500)},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal_model(areas),
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [],
                      "assumptions": [
                          tx(("Each pose names its own supports: stored, the four ground contacts of the two bearers carry everything (the bath on the bearers, the crate with the feet on their ends); lifted, the hands of two carriers at each end of the roll are pins; reinstalled, filled and bathing, the four pads of the feet stand on the floor.", "Jede Pose nennt ihre eigenen Auflager: gelagert tragen die vier Bodenkontakte der zwei Kanthölzer alles (die Wanne auf den Kanthölzern, die Kiste mit den Füßen auf deren Enden); gehoben sind die Hände je zweier Träger an beiden Enden des Wulstes Gelenklager; wieder eingebaut, gefüllt und beim Baden stehen die vier Fußflächen auf dem Boden.")),
                          tx((f"What stays in the yard lies on its own: its ground reactions are entered as upward loads at the centres of the bearers, the crate and, while they lie in it, the feet, so the carriers lift the bath alone ({M_TUB:.1f} kg = {M_TUB * G:.0f} N, {M_TUB * G / 4:.0f} N per carrier) and the feet carry bath, water ({W_WATER:.0f} N) and bather ({W_BATHER:.0f} N): about {(M_TUB * G + m_feet * G + W_WATER + W_BATHER) / 4:.0f} N per foot, {(M_TUB * G + m_feet * G + W_WATER + W_BATHER) / 4 / (math.pi * 0.018 ** 2) / 1e6:.1f} MPa in the 36 mm ankle.", f"Was im Hof bleibt, liegt für sich: seine Bodenreaktionen sind als aufwärts gerichtete Lasten in den Schwerpunkten der Kanthölzer, der Kiste und, solange sie darin liegen, der Füße angesetzt, so heben die Träger nur die Wanne ({M_TUB:.1f} kg = {M_TUB * G:.0f} N, {M_TUB * G / 4:.0f} N je Träger) und die Füße tragen Wanne, Wasser ({W_WATER:.0f} N) und Person ({W_BATHER:.0f} N): etwa {(M_TUB * G + m_feet * G + W_WATER + W_BATHER) / 4:.0f} N je Fuß, {(M_TUB * G + m_feet * G + W_WATER + W_BATHER) / 4 / (math.pi * 0.018 ** 2) / 1e6:.1f} MPa in der 36-mm-Fessel.")),
                          tx(("The bath is a monocoque casting: the shell itself is the member of the tub bone, idealised as a trough section of two 0.40 m webs and a 0.66 m bottom of 7 mm, grey cast iron with E = 100 GPa and a tensile strength of 150 MPa (EN 1561); it spans 0.89 m between the foot stations with overhangs to both ends. Masses come from the volumes of the 1:50 solids times density and sum to the mass of the asset.", "Die Wanne ist ein selbsttragendes Gussstück: die Schale selbst ist das Stabglied des Wannenknochens, idealisiert als Trogquerschnitt aus zwei 0,40-m-Stegen und einem 0,66-m-Boden von 7 mm, Grauguss mit E = 100 GPa und einer Zugfestigkeit von 150 MPa (EN 1561); sie spannt 0,89 m zwischen den Fußstationen mit Kragarmen zu beiden Enden. Die Massen stammen aus den Volumen der 1:50-Körper mal Dichte und summieren sich zur Masse des Assets.")),
                      ], "clinical": False},
        "volumes": volumes,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    gaps = {}
    for sc in (50, 100, 200, 500):
        for name, us, ws, su, sw in FEET:
            vs = [p[1] for p in foot_mesh(sc, su, sw)[0]]
            r = REST[name]
            low = r["world"][1] + min(vs) if r["alpha"] == 0 else r["world"][1] - max(vs)
            gaps[f"{sc}:{name}"] = round(low - FLOOR_Y, 5)
    counts = {sc: {k: len(volumes[str(sc)][k]) for k in ("body", "thermal", "structure")} for sc in (50, 100, 200, 500)}
    tris = {sc: sum(len(s.get("triangles", [])) for s in volumes[str(sc)]["body"]) for sc in (50, 100, 200, 500)}
    print(json.dumps({"M_SHELL": M_SHELL, "V_SHELL": V_SHELL, "A_SHELL": A_SHELL, "M_BOSSES": M_BOSSES, "M_FIT": M_FIT, "M_TUB": M_TUB, "TUB_COM": TUB_COM, "M_FOOT": M_FOOT, "M_BEARER": M_BEARER, "M_CRATE": M_CRATE, "mass_total": mass_total,
                      "LEVEL": LEVEL, "LEVEL_BATHING": LEVEL_BATHING, "BRIM_L": BRIM_L, "WATER": (WATER_U, WATER_V), "WET_AREA": WET_AREA, "WET_SHARE": WET_SHARE, "areas": areas, "REST": REST, "X_START": X_START, "X_END": X_END, "Y_END": Y_END,
                      "ROLL_KEYS": ROLL_KEYS, "foot_gaps": gaps, "counts": counts, "polyhedron_triangles": tris, "bytes": os.path.getsize(os.path.join(HERE, "🔣️.json"))}, indent=1))


if __name__ == "__main__":
    main()
