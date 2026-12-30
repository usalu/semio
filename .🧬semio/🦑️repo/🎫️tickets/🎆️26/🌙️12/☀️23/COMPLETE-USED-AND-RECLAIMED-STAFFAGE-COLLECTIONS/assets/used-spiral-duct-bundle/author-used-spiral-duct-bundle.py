"""🌀️ Authoritative author script of the staffage asset `used-spiral-duct-bundle`: every hand-chosen number of the six used galvanised spiral ducts
DN 315, DN 250 and DN 160 strapped in a pyramid, the tee, the two sleeves, the lone run with its bend and ring hangers, the wedges and bearers, the winch truck, the two hanger frames, and the
whole asset document built from them. Run it to regenerate `🔣️.json` next to it.

@see ../../brief.md
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "🔣️.json"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
ORIENT = 1.0

L = 3.0
YB = 0.08
BEARER = 0.08
BEARER_L = 1.45
BEARER_Z = 0.05
X_BEAR = (0.5, 2.5)
ZP = 0.20
R3, R2, R1 = 0.1581, 0.1255, 0.0805
T3, T2, T1 = 0.0006, 0.0005, 0.0005
Y3 = YB + R3
Y2 = Y3 + math.sqrt((R3 + R2) ** 2 - R3 ** 2)
Y1 = Y2 + math.sqrt((R2 + R1) ** 2 - R3 ** 2)
ZR = ZP - 2 * R3 - 0.2 * R3 - 0.18 - 0.12 - 0.2 * R1
YR = YB + R1
PIPES = {
    "duct-315-left": ("bundle", ZP + 2 * R3, Y3, R3, T3),
    "duct-315-middle": ("bundle", ZP, Y3, R3, T3),
    "duct-315-right": ("bundle", ZP - 2 * R3, Y3, R3, T3),
    "duct-250-left": ("bundle", ZP + R3, Y2, R2, T2),
    "duct-250-right": ("bundle", ZP - R3, Y2, R2, T2),
    "duct-160-apex": ("bundle", ZP, Y1, R1, T1),
    "run-duct": ("run", ZR, YR, R1, T1),
}
BUNDLE_KEYS = [k for k in PIPES if k != "run-duct"]
OFF = {"bundle": (YB, 0.0), "run": (YB, ZR), "bearer-a": (0.0, 0.0), "bearer-b": (0.0, 0.0), "truck": (0.0, 0.83), "fork": (0.0, 0.83), "frame-a": (0.0, -1.02), "frame-b": (0.0, -1.02)}
LEAD = 0.125
SEAM_FACTOR = 1.15
RHO_ST = 7850.0
RHO_TIMBER = 450.0
RHO_PET = 1380.0
G = 9.81

WEDGE_BIG = (0.18, 0.075)
WEDGE_SMALL = (0.12, 0.05)
WEDGES = [
    (1, PIPES["duct-315-left"][1] + R3 * 0.2, 1, WEDGE_BIG),
    (2, PIPES["duct-315-right"][1] - R3 * 0.2, -1, WEDGE_BIG),
    (3, ZR + R1 * 0.2, 1, WEDGE_SMALL),
    (4, ZR - R1 * 0.2, -1, WEDGE_SMALL),
]

FIT_R1 = 0.080
FIT_T = 0.0005
BEAD_R1 = 0.086
BEND_RM = 0.160
BEND_STRAIGHT = 0.013
BEND_INSERT = 0.040
BEND_LEG = 0.053
BEND_CU = -BEND_STRAIGHT
BEND_AXIS_U = BEND_CU - BEND_RM
BEND_TOP_V = R1 + BEND_RM + BEND_LEG

TEE_R = 0.125
TEE_T = 0.0006
TEE_U0, TEE_U1 = L - 0.04, L + 0.30
TEE_BEAD_R = 0.1315
TEE_BEADS = ((L, L + 0.008), (L + 0.252, L + 0.26))
TEE_UB = L + 0.13
TEE_TOP = 0.215
TEE_BRANCH_BEAD = (0.167, 0.175)
TEE_Z = PIPES["duct-250-left"][1]

SLEEVE_R = 0.1575
SLEEVE_T = 0.0006
SLEEVE_BEAD_R = 0.1641
SLEEVE_A = ("duct-315-middle", L - 0.04, L + 0.054, L, L + 0.014)
SLEEVE_B = ("duct-315-left", -0.054, 0.04, -0.014, 0.0)

X_STRAP = (0.9, 2.1)
STRAP_W = 0.016
STRAP_T = 0.0008

X_HANGER = (0.6, 2.4)
RING_T = 0.002
RING_W = 0.025
RING_R = R1 + RING_T
LUG = (0.025, 0.016, 0.018)
ROD_R = 0.004
ROD_L = 0.17
ROD_TOP = R1 + RING_R + ROD_L

TAPE_T = 0.001
TAPE_RUN = ("run-duct", L - 0.07, L - 0.02, -30.0, 210.0)
TAPE_315 = ("duct-315-right", 0.03, 0.08, 105.0, 255.0)
TAPE_250 = ("duct-250-left", L - 0.05, L, -30.0, 120.0)

DENT_A = dict(key="duct-315-right", u0=1.05, u1=1.55, at=155.0, sigma=28.0, depth=0.018)
DENT_B = dict(key="duct-250-right", u0=2.78, u1=L, at=130.0, sigma=35.0, depth=0.022)

LIFT = 0.60
INSTALL = 2.10

TRUCK_X = 1.5
TRUCK_Z = OFF["truck"][1]
FORK_X = (1.2, 1.8)
MAST = 0.06
MAST_TOP = 1.0
MAST_Z = (0.80, 0.86)
LEG_H = 0.03
TINE_W = 0.10
TINE_Z = (-0.24, 0.76)
PLATE_Z = (0.76, 0.80)
PLATE_X = (1.14, 1.86)
PLATE_TOP = 0.23
WHEEL_R = 0.075
WHEEL_X = ((1.13, 1.17), (1.83, 1.87))
WINCH = ((1.42, 1.58), (0.88, 1.0), (0.86, 0.97))

FRAME_Z = OFF["frame-a"][1]
FRAME_W = 0.52
PLANK = 0.08
FRAME_T = 0.04
FRAME_HEAD = YB + INSTALL + ROD_TOP
FRAME_H = FRAME_HEAD + PLANK
FRAME_X = {"frame-a": X_HANGER[0] + FRAME_T / 2, "frame-b": X_HANGER[1] - 1.5 * FRAME_T}
FRAME_V = {"frame-a": (0.0, FRAME_T), "frame-b": (-2 * FRAME_T, -FRAME_T)}
FRAME_V_500 = {"frame-a": (0.0, 0.075), "frame-b": (-0.15, -0.075)}
BONE_X = {"truck": TRUCK_X, "fork": TRUCK_X}

ROOM_C = 20.0
SUPPLY_C = 30.0
VELOCITY = 4.0
FLOW_M3S = math.pi * 0.08 ** 2 * VELOCITY
RETURN_FULL = 29.1
RETURN_HALF = 28.2


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(x):
    """🔢️ A number rounded to the micrometre for the document."""
    return round(x + 0.0, 6)


def pts(seq):
    """📍️ Rounded point lists."""
    return [[r6(a), r6(b)] for a, b in seq]


def ring(n, r, c):
    """⭕️ A regular n-gon of circumradius r about c = (z, y), first vertex at angle 0."""
    return [(c[0] + r * math.cos(2 * math.pi * k / n), c[1] + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def arc(c, r, a0, a1, step=7.5):
    """🌙️ Points (z, y) on a circle about c from angle a0 to a1 in degrees."""
    n = max(1, round(abs(a1 - a0) / step))
    return [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), c[1] + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]


def hull(points):
    """🎁️ Convex hull (Andrew), counter-clockwise."""
    p = sorted(set((round(a, 7), round(b, 7)) for a, b in points))

    def half(seq):
        h = []
        for q in seq:
            while len(h) >= 2 and (h[-1][0] - h[-2][0]) * (q[1] - h[-2][1]) - (h[-1][1] - h[-2][1]) * (q[0] - h[-2][0]) <= 0:
                h.pop()
            h.append(q)
        return h
    lo, up = half(p), half(p[::-1])
    return lo[:-1] + up[:-1]


def thin(ring_points, eps):
    """✂️ A convex ring without the vertices closer than eps to their predecessor."""
    out = []
    for q in ring_points:
        if not out or math.dist(q, out[-1]) > eps:
            out.append(q)
    if math.dist(out[0], out[-1]) <= eps:
        out.pop()
    return out


def grow(ring_points, d):
    """🎈️ A counter-clockwise convex ring offset outwards by d (mitred)."""
    out = []
    n = len(ring_points)
    for i in range(n):
        p0, p1, p2 = ring_points[i - 1], ring_points[i], ring_points[(i + 1) % n]
        a = (p1[0] - p0[0], p1[1] - p0[1])
        b = (p2[0] - p1[0], p2[1] - p1[1])
        la, lb = math.hypot(*a), math.hypot(*b)
        n1 = (a[1] / la, -a[0] / la)
        n2 = (b[1] / lb, -b[0] / lb)
        mx, my = n1[0] + n2[0], n1[1] + n2[1]
        ml = math.hypot(mx, my)
        mx, my = mx / ml, my / ml
        k = d / (mx * n1[0] + my * n1[1])
        out.append((p1[0] + mx * k, p1[1] + my * k))
    return out


def perimeter(p):
    """📏️ Perimeter of a closed polygon."""
    return sum(math.dist(p[i], p[(i + 1) % len(p)]) for i in range(len(p)))


def box_zy(p):
    """🔲️ (zmin, zmax, ymin, ymax) of points."""
    return min(q[0] for q in p), max(q[0] for q in p), min(q[1] for q in p), max(q[1] for q in p)


# ----------------------------------------------------------------------------- constructors

def shape(sid, bone, role, z, tone, geo, region, material=None, filled=True, pen=None, also=()):
    """✏️ One authored 2D shape; `also` names further regions it stands for at a scale that merges them into it."""
    s = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    if also:
        s["regions"] = [region, *also]
    else:
        s["region"] = region
    if material:
        s["material"] = material
    if pen is not None:
        s["penMm"] = pen
    s.update(geo)
    return s


def rect(x, y, w, h):
    """⬛️ Rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def poly(p, closed=True):
    """🔷️ Poly geometry."""
    return {"kind": "poly", "points": pts(p), "closed": closed}


def sub(p):
    """🔷️ One SVG polygon subpath."""
    return "M " + " L ".join(f"{r6(x)} {r6(y)}" for x, y in p) + " Z"


def line(p):
    """〰️ One open SVG polyline subpath."""
    return "M " + " L ".join(f"{r6(x)} {r6(y)}" for x, y in p)


def path(d):
    """〰️ Path geometry."""
    return {"kind": "path", "d": d}


def annulus(n, c, ro, ri):
    """🍩️ A ring as a path of two subpaths."""
    return path(sub(ring(n, ro, c)) + " " + sub(ring(n, ri, c)[::-1]))


def solid(sid, bone, material, tone, geo, **extra):
    """🧊️ One volume solid."""
    s = {"id": sid, "bone": bone, "material": material, "role": "body", "tone": tone}
    s.update(geo)
    s.update(extra)
    return s


def prism(section, u0, u1, bone, hole=None):
    """🧊️ A cross-section given in world (z, y) extruded along the bone from u0 to u1."""
    by, bz = OFF[bone]
    g = {"kind": "extrude", "profile": pts([(y - by, z - bz) for z, y in section]), "plane": "yz", "from": r6(u0), "to": r6(u1)}
    if hole:
        g["holes"] = [pts([(y - by, z - bz) for z, y in hole])]
    return g


def upright(section, v0, v1, bone, hole=None):
    """🧊️ A cross-section given in world (z, x) extruded upwards along the bone normal from bone-local v0 to v1."""
    by, bz = OFF[bone]
    g = {"kind": "extrude", "profile": pts([(z - bz, x) for z, x in section]), "plane": "zx", "from": r6(v0), "to": r6(v1)}
    if hole:
        g["holes"] = [pts([(z - bz, x) for z, x in hole])]
    return g


def box(size, at):
    """🧊️ A box at a bone-local centre."""
    return {"kind": "box", "size": [r6(v) for v in size], "transform": {"translation": [r6(v) for v in at]}}


def mesh(outer, inner=None):
    """🕸️ A closed triangle shell through stations of rings (bone-local u, v, w): a wall between outer and inner rings with annular ends, or a solid with fan caps."""
    m, n = len(outer), len(outer[0])
    verts = [p for st in outer for p in st] + ([p for st in inner for p in st] if inner else [])
    tris = []

    def idx(layer, s, k):
        return (layer * m + s) * n + k % n

    def quad(a, b, c, d):
        tris.append((a, b, c))
        tris.append((a, c, d))
    for s in range(m - 1):
        for k in range(n):
            quad(idx(0, s, k), idx(0, s, k + 1), idx(0, s + 1, k + 1), idx(0, s + 1, k))
            if inner:
                quad(idx(1, s, k), idx(1, s + 1, k), idx(1, s + 1, k + 1), idx(1, s, k + 1))
    if inner:
        for k in range(n):
            quad(idx(0, 0, k), idx(1, 0, k), idx(1, 0, k + 1), idx(0, 0, k + 1))
            quad(idx(0, m - 1, k), idx(0, m - 1, k + 1), idx(1, m - 1, k + 1), idx(1, m - 1, k))
    else:
        for s, flip in ((0, True), (m - 1, False)):
            c = len(verts)
            verts.append(tuple(sum(p[i] for p in outer[s]) / n for i in range(3)))
            for k in range(n):
                tris.append((c, idx(0, s, k + 1), idx(0, s, k)) if flip else (c, idx(0, s, k), idx(0, s, k + 1)))

    def det(a, b, c):
        return a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
    volume = sum(det(verts[a], verts[b], verts[c]) for a, b, c in tris) / 6
    if volume * ORIENT < 0:
        tris = [(a, c, b) for a, b, c in tris]
    return {"kind": "polyhedron", "vertices": [[r6(v) for v in p] for p in verts], "triangles": [list(t) for t in tris]}


def tube(sid, key, n, u0=0.0, u1=L, hollow=True, tone=None, **extra):
    """🧻️ A straight length of one duct as a prism with its bore."""
    bone, zc, yc, ro, t = PIPES[key]
    return solid(sid, bone, GS, TONE[key] if tone is None else tone, prism(ring(n, ro, (zc, yc)), u0, u1, bone, ring(n, ro - t, (zc, yc)) if hollow else None), **extra)


def dent_radius(dent, theta_deg, f):
    """🥊️ Radius of a dented duct at an angle for the depth share f."""
    ro = PIPES[dent["key"]][3]
    d = (theta_deg - dent["at"] + 180.0) % 360.0 - 180.0
    return ro - dent["depth"] * f * math.exp(-(d / dent["sigma"]) ** 2)


def dent_shares(dent, m):
    """📉️ The depth share at m + 1 stations: a bell for a dent in the run of a duct, a rise to the rim for a knocked end."""
    if dent["u1"] >= L:
        return [(s / m) ** 2 for s in range(m + 1)]
    return [math.sin(math.pi * s / m) ** 2 for s in range(m + 1)]


def dent_rings(dent, n, m):
    """🥊️ Stations (u, share, outer ring (z, y)) of a dented length."""
    _, zc, yc, ro, t = PIPES[dent["key"]]
    out = []
    for s, f in enumerate(dent_shares(dent, m)):
        u = dent["u0"] + (dent["u1"] - dent["u0"]) * s / m
        out.append((u, f, [(dent_radius(dent, 360.0 * k / n, f), 360.0 * k / n) for k in range(n)]))
    return out


def dent_mesh(sid, dent, n, m):
    """🥊️ The dented length of a duct as a shell."""
    bone, zc, yc, ro, t = PIPES[dent["key"]]
    by, bz = OFF[bone]
    outer, inner = [], []
    for u, f, polar in dent_rings(dent, n, m):
        outer.append([(u, yc - by + r * math.sin(math.radians(a)), zc - bz + r * math.cos(math.radians(a))) for r, a in polar])
        inner.append([(u, yc - by + (r - t) * math.sin(math.radians(a)), zc - bz + (r - t) * math.cos(math.radians(a))) for r, a in polar])
    return solid(sid, bone, GS, TONE[dent["key"]], mesh(outer, inner))


def dent_edge(dent, m, axis, sign):
    """📐️ The silhouette edge of a dented length along u: the extreme of y (axis 1) or z (axis 0) in world coordinates at each station, from a fine ring."""
    _, zc, yc, ro, t = PIPES[dent["key"]]
    out = []
    for u, f, polar in dent_rings(dent, 360, m):
        values = [(zc + r * math.cos(math.radians(a)), yc + r * math.sin(math.radians(a)))[axis] for r, a in polar]
        out.append((u, max(values) if sign > 0 else min(values)))
    return out


def dent_curve(dent, f, a0, a1, inset=0.0, step=5.0):
    """🌘️ The dented outline (z, y) between two angles for the depth share f."""
    _, zc, yc, ro, t = PIPES[dent["key"]]
    n = round((a1 - a0) / step)
    return [(zc + (dent_radius(dent, a0 + (a1 - a0) * k / n, f) - inset) * math.cos(math.radians(a0 + (a1 - a0) * k / n)), yc + (dent_radius(dent, a0 + (a1 - a0) * k / n, f) - inset) * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]


def bend_path(arc_segments):
    """↪️ Stations (u, v, tangent u, tangent v) of the bend centre line in the run bone: inserted spigot, quarter turn upwards, upright spigot."""
    out = [(BEND_INSERT, R1, -1.0, 0.0)]
    for k in range(arc_segments + 1):
        phi = math.radians(-90.0 - 90.0 * k / arc_segments)
        out.append((BEND_CU + BEND_RM * math.cos(phi), R1 + BEND_RM + BEND_RM * math.sin(phi), math.sin(phi), -math.cos(phi)))
    out.append((BEND_AXIS_U, BEND_TOP_V, 0.0, 1.0))
    return out


def bend_mesh(sid, n, arc_segments, hollow=True, from_end=False):
    """↪️ The pressed 90 degree bend as one shell along its centre line."""
    stations = bend_path(arc_segments)
    if from_end:
        stations = [(0.0, R1, -1.0, 0.0)] + stations[1:]

    def rings(r):
        return [[(cu - r * math.cos(2 * math.pi * k / n) * tv, cv + r * math.cos(2 * math.pi * k / n) * tu, r * math.sin(2 * math.pi * k / n)) for k in range(n)] for cu, cv, tu, tv in stations]
    return solid(sid, "run", GS, TONE["fitting"], mesh(rings(FIT_R1), rings(FIT_R1 - FIT_T) if hollow else None))


def bend_outline(arc_segments, from_u=0.0):
    """↪️ The side outline (u, v) of the bend outside the duct end, in the run bone."""
    stations = [(from_u, R1, -1.0, 0.0)] + bend_path(arc_segments)[1:]
    lower = [(cu + FIT_R1 * tv, cv - FIT_R1 * tu) for cu, cv, tu, tv in stations]
    upper = [(cu - FIT_R1 * tv, cv + FIT_R1 * tu) for cu, cv, tu, tv in stations]
    return lower + upper[::-1]


def branch_mesh(sid, n, hollow=True):
    """🍴️ The DN 160 branch of the tee as a shell whose lower rim is cut to the saddle of the DN 250 body."""
    by, bz = OFF["bundle"]

    def rings(r):
        bottom = [(TEE_UB + r * math.cos(2 * math.pi * k / n), Y2 - by + math.sqrt(TEE_R ** 2 - (r * math.sin(2 * math.pi * k / n)) ** 2), TEE_Z + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
        top = [(p[0], Y2 - by + TEE_TOP, p[2]) for p in bottom]
        return [bottom, top]
    return solid(sid, "bundle", GS, TONE["fitting"], mesh(rings(FIT_R1), rings(FIT_R1 - FIT_T) if hollow else None))


def branch_front(n=12):
    """🍴️ The front outline (z, y) of the tee branch standing on the saddle."""
    bottom = [(TEE_Z - FIT_R1 + 2 * FIT_R1 * k / n, Y2 + math.sqrt(TEE_R ** 2 - (-FIT_R1 + 2 * FIT_R1 * k / n) ** 2)) for k in range(n + 1)]
    return bottom + [(TEE_Z + FIT_R1, Y2 + TEE_TOP), (TEE_Z - FIT_R1, Y2 + TEE_TOP)]


def arc_strip(key, a0, a1, t=TAPE_T):
    """🩹️ The section (z, y) of a tape remnant lying on a duct between two angles."""
    _, zc, yc, ro, _ = PIPES[key]
    return arc((zc, yc), ro + t, a0, a1) + arc((zc, yc), ro, a1, a0)


def wedge_section(w):
    """🔺️ The triangle (z, y) of a wedge on the bearers."""
    _, tip, direction, (length, height) = w
    return [(tip, YB), (tip + direction * length, YB), (tip + direction * length, YB + height)]


def seams(c, r, phase, lead, inset, segments, flip=False, u0=0.0, u1=L):
    """🌀️ The visible half turns of the helical lock seam of a duct as one path: x along the duct, the other coordinate across its visible half."""
    out = []
    x = u0 + phase
    while x + lead / 2 <= u1:
        out.append(line([(x + lead / 2 * i / segments, c + (r - inset) * math.cos(math.pi * i / segments) * (-1 if flip else 1)) for i in range(segments + 1)]))
        x += lead
    return " ".join(out)


def blotch(x, y, s, turn):
    """☁️ One white-rust bloom as a loose cluster of seven short strokes."""
    spots = ((-0.8, 0.1, 0.5), (-0.35, 0.42, 0.3), (0.1, 0.18, 0.62), (0.55, 0.4, 0.28), (-0.5, -0.3, 0.4), (0.05, -0.2, 0.3), (0.6, -0.08, 0.45))
    out = []
    for k, (dx, dy, length) in enumerate(spots):
        lean = (0.12, -0.08, 0.05, -0.14)[(k + turn) % 4]
        out.append(line([(x + s * dx, y + 0.6 * s * dy), (x + s * (dx + 0.45 * length), y + 0.6 * s * dy + s * lean * length)]))
    return " ".join(out)


def edges_2d(view, until=L):
    """📏️ The edges between the bands of the pyramid that a view shows inside its outline."""
    if view == "elevation":
        rows = [(Y3 - YB + R3, L), (Y2 - YB + R2, until)]
        return shape("bundle-edges", "bundle", "detail", 1.35, 0.2, path(" ".join(line([(0, v), (x1, v)]) for v, x1 in rows)), "bundle-ducts", filled=False)
    rows = [(ZP + R1, L), (ZP - R1, L), (ZP + R3 + R2, L), (ZP - R3 - R2, until)]
    return shape("bundle-edges", "bundle", "detail", 1.2, 0.2, path(" ".join(line([(0, z), (x1, z)]) for z, x1 in rows)), "bundle-ducts", filled=False)


GS, PET, TAPE, TB = "galvanised-steel-white-rust", "pet-strap", "sealing-tape", "yard-softwood"
TRUCK_STEEL = "painted-truck-steel"
TONE = {"truck": 0.34, "fork": 0.44, "frame-a": 0.5, "frame-b": 0.56, "duct-315-left": 0.6, "duct-315-middle": 0.56, "duct-315-right": 0.64, "duct-250-left": 0.62, "duct-250-right": 0.68, "duct-160-apex": 0.72, "run-duct": 0.7,
        "fitting": 0.58, "bore": 0.3, "hanger": 0.3, "bearer": 0.4, "wedge": 0.46, "strap": 0.18, "tape": 0.24}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REGION = {"bundle": "bundle-ducts", "run": "run-duct", "truck": "truck", "fork": "truck", "frame-a": "frames", "frame-b": "frames"}
HULL = {n: thin(hull([q for k in BUNDLE_KEYS for q in ring(n, PIPES[k][3], (PIPES[k][1], PIPES[k][2]))]), 0.004) for n in (48, 32, 24, 16)}
HZ = box_zy(grow(HULL[48], STRAP_T))
ELEVATION_Z = {"duct-315-left": 0.4, "duct-315-middle": 0.6, "duct-160-apex": 0.8, "duct-250-left": 0.7, "duct-250-right": 1.0, "duct-315-right": 1.2, "run-duct": 2.0}
PLAN_Z = {"duct-315-left": 0.5, "duct-315-middle": 0.5, "duct-315-right": 0.5, "duct-250-left": 0.8, "duct-250-right": 0.8, "duct-160-apex": 1.0, "run-duct": 0.5}
PHASE = {"duct-315-left": 0.03, "duct-315-middle": 0.07, "duct-315-right": 0.05, "duct-250-left": 0.02, "duct-250-right": 0.09, "duct-160-apex": 0.04, "run-duct": 0.06}

# ----------------------------------------------------------------------------- shared 2D parts


def ground(view):
    """➖️ The yard ground line, carried by a bearer."""
    if view == "elevation":
        return [shape("ground", "bearer-a", "ground", 0, 0.5, poly([(BEND_AXIS_U - 0.3 - X_BEAR[0], 0), (TEE_U1 + 0.2 - X_BEAR[0], 0)], closed=False), "timber", filled=False)]
    return [shape("ground", "bearer-a", "ground", 0, 0.5, poly([(FRAME_Z - FRAME_W / 2 - 0.1, 0), (WINCH[2][1] + 0.1, 0)], closed=False), "timber", filled=False)]


def bearers_2d(view, wedges=True, wedge_pen=0.18):
    """🪵️ The two squared-timber bearers of one view with their four wedges each."""
    out = []
    for k, c in enumerate("ab"):
        bone = f"bearer-{c}"
        if view == "elevation":
            g = rect(-BEARER / 2, 0, BEARER, BEARER)
        elif view == "front":
            g = rect(BEARER_Z - BEARER_L / 2, 0, BEARER_L, BEARER)
        else:
            g = rect(X_BEAR[k] - BEARER / 2, BEARER_Z - BEARER_L / 2, BEARER, BEARER_L)
        out.append(shape(bone, bone, "body", 0.2, TONE["bearer"], g, "timber", TB))
        if not wedges:
            continue
        if view == "elevation":
            for i, tip, direction, (length, height) in WEDGES:
                out.append(shape(f"wedge-{c}-{i}", bone, "body", {1: 0.25, 2: 1.3, 3: 1.9, 4: 2.6}[i], TONE["wedge"], rect(-BEARER / 2, YB, BEARER, height), "timber", TB, pen=wedge_pen))
        elif view == "front":
            out.append(shape(f"wedges-{c}", bone, "body", 0.4, TONE["wedge"], path(" ".join(sub(wedge_section(w)) for w in WEDGES)), "timber", TB, pen=wedge_pen))
        else:
            boxes = [[(X_BEAR[k] - BEARER / 2, w[1]), (X_BEAR[k] + BEARER / 2, w[1]), (X_BEAR[k] + BEARER / 2, w[1] + w[2] * w[3][0]), (X_BEAR[k] - BEARER / 2, w[1] + w[2] * w[3][0])] for w in WEDGES]
            out.append(shape(f"wedges-{c}", bone, "body", 0.3, TONE["wedge"], path(" ".join(sub(b) for b in boxes)), "timber", TB, pen=wedge_pen))
    return out


def bearers_3d(wedges=True):
    """🪵️ The two bearers as boxes and their wedges as triangular prisms."""
    out = []
    for c in "ab":
        bone = f"bearer-{c}"
        out.append(solid(bone, bone, TB, TONE["bearer"], box((BEARER, BEARER, BEARER_L), (0, BEARER / 2, BEARER_Z))))
        for w in wedges and WEDGES or []:
            out.append(solid(f"wedge-{c}-{w[0]}", bone, TB, TONE["wedge"], prism(wedge_section(w), -BEARER / 2, BEARER / 2, bone)))
    return out


def pipe_2d(view, key, n, hollow=True, u0=0.0, u1=L, sid=None, z=None, pen=None, also=()):
    """🧻️ One duct in one view: a band in the side elevation and the plan, a ring (or a disc) in the front."""
    bone, zc, yc, ro, t = PIPES[key]
    by = OFF[bone][0]
    if view == "elevation":
        return shape(sid or key, bone, "body", ELEVATION_Z[key] if z is None else z, TONE[key], rect(u0, yc - by - ro, u1 - u0, 2 * ro), REGION[bone], GS, pen=pen, also=also)
    if view == "plan":
        return shape(sid or key, bone, "body", PLAN_Z[key] if z is None else z, TONE[key], rect(u0, zc - ro, u1 - u0, 2 * ro), REGION[bone], GS, pen=pen, also=also)
    return shape(sid or key, bone, "body", 1.0 if z is None else z, TONE[key], annulus(n, (zc, yc), ro, ro - t) if hollow else poly(ring(n, ro, (zc, yc))), REGION[bone], GS, pen=pen, also=also)


def pair_250(view, n, hollow, also=()):
    """👯️ The two DN 250 ducts of the middle row as one shape of the front or the plan, for scales at which the space between them is below the printable gap."""
    a, b = PIPES["duct-250-left"], PIPES["duct-250-right"]
    if view == "front":
        d = " ".join((sub(ring(n, p[3], (p[1], p[2]))) + " " + sub(ring(n, p[3] - p[4], (p[1], p[2]))[::-1])) if hollow else sub(ring(n, p[3], (p[1], p[2]))) for p in (a, b))
        return shape("ducts-250", "bundle", "body", 1.0, TONE["duct-250-left"], path(d), "bundle-ducts", GS, pen=0.1 if hollow else None, also=also)
    d = " ".join(sub([(0, p[1] - p[3]), (L, p[1] - p[3]), (L, p[1] + p[3]), (0, p[1] + p[3])]) for p in (a, b))
    return shape("ducts-250", "bundle", "body", 0.8, TONE["duct-250-left"], path(d), "bundle-ducts", GS, also=also)


def seam_2d(view, key, lead, inset, segments):
    """🌀️ The lock seam of one duct as texture strokes over its band."""
    bone, zc, yc, ro, t = PIPES[key]
    if view == "elevation":
        return shape(f"{key}-seam", bone, "texture", ELEVATION_Z[key] + 0.05, 0.35, path(seams(yc - OFF[bone][0], ro, PHASE[key], lead, inset, segments)), REGION[bone], filled=False)
    return shape(f"{key}-seam", bone, "texture", PLAN_Z[key] + 0.05, 0.35, path(seams(zc, ro, PHASE[key] + lead / 4, lead, inset, segments, flip=True)), REGION[bone], filled=False)


def strap_2d(view, n, as_stroke, pen):
    """🎗️ The two straps of one view: a band across the bundle in elevation and plan, the hull ring in the front."""
    out = []
    z0, z1, y0, y1 = box_zy(grow(HULL[n], STRAP_T))
    for k, x in enumerate(X_STRAP):
        sid = f"strap-{'ab'[k]}"
        if view == "front":
            out.append(shape(sid, "bundle", "detail", 1.2, TONE["strap"], poly(grow(HULL[n], STRAP_T / 2)), "straps", filled=False, pen=pen))
        elif as_stroke:
            ends = [(x, y0 - YB), (x, y1 - YB)] if view == "elevation" else [(x, z0), (x, z1)]
            out.append(shape(sid, "bundle", "detail", 1.4 if view == "elevation" else 1.5, TONE["strap"], poly(ends, closed=False), "straps", filled=False, pen=pen))
        elif view == "elevation":
            out.append(shape(sid, "bundle", "body", 1.4, TONE["strap"], rect(x - STRAP_W / 2, y0 - YB, STRAP_W, y1 - y0), "straps", PET, pen=pen))
        else:
            out.append(shape(sid, "bundle", "body", 1.5, TONE["strap"], rect(x - STRAP_W / 2, z0, STRAP_W, z1 - z0), "straps", PET, pen=pen))
    return out


def straps_3d(n):
    """🎗️ The two PET straps drawn tight round the six ducts."""
    if n == 24:
        return [solid(f"strap-{'ab'[k]}", "bundle", PET, TONE["strap"], prism(grow(HULL[n], STRAP_T), x - STRAP_W / 2, x + STRAP_W / 2, "bundle", HULL[n]), slender=True) for k, x in enumerate(X_STRAP)]
    outer, inner = grow(HULL[n], STRAP_T), HULL[n]
    return [solid(f"strap-{'ab'[k]}", "bundle", PET, TONE["strap"], mesh([[(u, y - YB, z) for z, y in outer] for u in (x - STRAP_W / 2, x + STRAP_W / 2)], [[(u, y - YB, z) for z, y in inner] for u in (x - STRAP_W / 2, x + STRAP_W / 2)])) for k, x in enumerate(X_STRAP)]


def hangers_2d(view, n, width, lugs, rod_pen):
    """🪝️ The two ring hangers left on the run: clamp ring, bolted lugs, cut threaded rod."""
    out = []
    for k, x in enumerate(X_HANGER):
        h = f"hanger-{'ab'[k]}"
        if view == "elevation":
            out.append(shape(f"{h}-ring", "run", "body", 2.2, TONE["hanger"], rect(x - width / 2, R1 - RING_R, width, 2 * RING_R), "run-hangers", GS, pen=0.18))
            out.append(shape(f"{h}-rod", "run", "detail", 2.2, TONE["hanger"], poly([(x, R1 + RING_R), (x, ROD_TOP)], closed=False), "run-hangers", filled=False, pen=rod_pen))
            if lugs:
                out.append(shape(f"{h}-lug-near", "run", "body", 2.3, TONE["hanger"] + 0.1, rect(x - LUG[0] / 2, R1 - LUG[1] / 2, LUG[0], LUG[1]), "run-hangers", GS, pen=0.13))
        elif view == "front":
            out.append(shape(f"{h}-ring", "run", "body", 1.3, TONE["hanger"], annulus(n, (ZR, YR), RING_R, R1), "run-hangers", GS, pen=0.18))
            out.append(shape(f"{h}-rod", "run", "detail", 1.3, TONE["hanger"], poly([(ZR, YR + RING_R), (ZR, YB + ROD_TOP)], closed=False), "run-hangers", filled=False, pen=rod_pen))
            if lugs:
                out.append(shape(f"{h}-lug-near", "run", "body", 1.35, TONE["hanger"] + 0.1, rect(ZR - RING_R - LUG[2] + 0.0005, YR - LUG[1] / 2, LUG[2], LUG[1]), "run-hangers", GS, pen=0.13))
                out.append(shape(f"{h}-lug-far", "run", "body", 1.35, TONE["hanger"] + 0.1, rect(ZR + RING_R - 0.0005, YR - LUG[1] / 2, LUG[2], LUG[1]), "run-hangers", GS, pen=0.13))
        else:
            out.append(shape(f"{h}-ring", "run", "body", 0.7, TONE["hanger"], rect(x - width / 2, ZR - RING_R, width, 2 * RING_R), "run-hangers", GS, pen=0.18))
            if lugs:
                out.append(shape(f"{h}-lug-near", "run", "body", 0.75, TONE["hanger"] + 0.1, rect(x - LUG[0] / 2, ZR - RING_R - LUG[2] + 0.0005, LUG[0], LUG[2]), "run-hangers", GS, pen=0.13))
                out.append(shape(f"{h}-lug-far", "run", "body", 0.75, TONE["hanger"] + 0.1, rect(x - LUG[0] / 2, ZR + RING_R - 0.0005, LUG[0], LUG[2]), "run-hangers", GS, pen=0.13))
    return out


def hangers_3d(n, width, lugs):
    """🪝️ The two ring hangers: band ring round the duct, two bolted lugs, the cut M8 rod standing on the ring (8 mm: a full part at 1:50, a declared slender one below its feature)."""
    out = []
    for k, x in enumerate(X_HANGER):
        h = f"hanger-{'ab'[k]}"
        out.append(solid(f"{h}-ring", "run", GS, TONE["hanger"], prism(ring(n, RING_R, (ZR, YR)), x - width / 2, x + width / 2, "run", ring(n, R1, (ZR, YR)))))
        out.append(solid(f"{h}-rod", "run", GS, TONE["hanger"], upright(ring(12, ROD_R, (ZR, x)), R1 + RING_R - 0.0005, ROD_TOP, "run"), **({} if lugs else {"slender": True})))
        if lugs:
            out.append(solid(f"{h}-lug-near", "run", GS, TONE["hanger"] + 0.1, box(LUG, (x, R1, -(RING_R + LUG[2] / 2 - 0.0005)))))
            out.append(solid(f"{h}-lug-far", "run", GS, TONE["hanger"] + 0.1, box(LUG, (x, R1, RING_R + LUG[2] / 2 - 0.0005))))
    return out


def tapes_3d(widen=0.0):
    """🩹️ The three sealing-tape remnants as 1 mm shells lying on their ducts; `widen` lengthens each along its duct, away from the duct end."""
    out = []
    for sid, (key, u0, u1, a0, a1) in (("tape-run", TAPE_RUN), ("tape-315", TAPE_315), ("tape-250", TAPE_250)):
        u0, u1 = (u0, u1 + widen) if u0 < 1.0 else (u0 - widen, u1)
        bone, zc, yc, ro, _ = PIPES[key]
        by, bz = OFF[bone]
        stations = []
        for j in range(round((a1 - a0) / 7.5) + 1):
            a = math.radians(a0 + 7.5 * j)
            lo, hi = (yc - by + ro * math.sin(a), zc - bz + ro * math.cos(a)), (yc - by + (ro + TAPE_T) * math.sin(a), zc - bz + (ro + TAPE_T) * math.cos(a))
            stations.append([(u0, *lo), (u1, *lo), (u1, *hi), (u0, *hi)])
        out.append(solid(sid, bone, TAPE, TONE["tape"], mesh(stations)))
    return out


def tapes_2d(view, ragged):
    """🩹️ The sealing-tape remnants of one view; the side elevation and the plan show the torn edge when `ragged`."""
    out = []
    for sid, (key, u0, u1, a0, a1), z_el, z_pl, z_fr in (("tape-run", TAPE_RUN, 2.1, 0.6, 1.5), ("tape-315", TAPE_315, 1.3, 0.6, 0.95), ("tape-250", TAPE_250, 0.75, 0.9, 1.55)):
        bone, zc, yc, ro, _ = PIPES[key]
        by = OFF[bone][0]
        visible = [a for a in (a0 + (a1 - a0) * k / 60 for k in range(61))]
        if view == "front":
            out.append(shape(sid, bone, "body", z_fr, TONE["tape"], poly(arc_strip(key, a0, a1)), "tape", TAPE, pen=0.18))
            continue
        if view == "elevation":
            seen = [yc - by + (ro + TAPE_T) * math.sin(math.radians(a)) for a in visible if 90.0 <= a % 360.0 <= 270.0]
        else:
            seen = [zc + (ro + TAPE_T) * math.cos(math.radians(a)) for a in visible if 0.0 <= a % 360.0 <= 180.0]
        lo, hi = min(seen), max(seen)
        if ragged:
            teeth = [(u0, lo), (u0 + 0.012, lo + 0.006), (u0 + 0.02, lo - 0.0), (u0 + 0.031, lo + 0.009), (u1 - 0.008, lo + 0.003), (u1, lo + 0.011)]
            g = poly(teeth + [(u1, hi), (u0, hi)])
        else:
            g = rect(u0, lo, u1 - u0, hi - lo)
        out.append(shape(sid, bone, "body", z_el if view == "elevation" else z_pl, TONE["tape"], g, "tape", TAPE, pen=0.13))
    return out


def tee_2d(view, n, beads, hollow=True):
    """🍴️ The tee left plugged into the left DN 250 duct: body, beads, branch."""
    out = []
    v2 = Y2 - YB
    if view == "elevation":
        out.append(shape("tee-branch", "bundle", "body", 0.62, TONE["fitting"], rect(TEE_UB - FIT_R1, v2 + 0.1, 2 * FIT_R1, TEE_TOP - 0.1), "bundle-ducts", GS))
        out.append(shape("tee-main", "bundle", "body", 0.66, TONE["fitting"], rect(L, v2 - TEE_R, TEE_U1 - L, 2 * TEE_R), "bundle-ducts", GS))
        if beads:
            d = " ".join(line([((a + b) / 2, v2 - TEE_BEAD_R + 0.004), ((a + b) / 2, v2 + TEE_BEAD_R - 0.004)]) for a, b in TEE_BEADS)
            d += " " + line([(TEE_UB - BEAD_R1 + 0.004, v2 + sum(TEE_BRANCH_BEAD) / 2), (TEE_UB + BEAD_R1 - 0.004, v2 + sum(TEE_BRANCH_BEAD) / 2)])
            out.append(shape("tee-beads", "bundle", "detail", 0.68, 0.25, path(d), "bundle-ducts", filled=False, pen=0.18))
            out.append(shape("tee-saddle", "bundle", "detail", 0.69, 0.3, poly([(TEE_UB - FIT_R1, v2 + TEE_R), (TEE_UB - 0.05, v2 + 0.104), (TEE_UB, v2 + 0.097), (TEE_UB + 0.05, v2 + 0.104), (TEE_UB + FIT_R1, v2 + TEE_R)], closed=False), "bundle-ducts", filled=False, pen=0.13))
    elif view == "front":
        out.append(shape("tee-branch", "bundle", "body", 1.6, TONE["fitting"], poly(branch_front()), "bundle-ducts", GS, pen=0.18))
        out.append(shape("tee-main", "bundle", "body", 1.62, TONE["fitting"], annulus(n, (TEE_Z, Y2), TEE_R, TEE_R - TEE_T) if hollow else poly(ring(n, TEE_R, (TEE_Z, Y2))), "bundle-ducts", GS, pen=0.18))
        if beads:
            out.append(shape("tee-beads", "bundle", "detail", 1.64, 0.25, poly(ring(n, (TEE_R + TEE_BEAD_R) / 2, (TEE_Z, Y2))), "bundle-ducts", filled=False, pen=0.13))
            out.append(shape("tee-branch-bead", "bundle", "detail", 1.66, 0.25, poly([(TEE_Z - BEAD_R1 + 0.004, Y2 + sum(TEE_BRANCH_BEAD) / 2), (TEE_Z + BEAD_R1 - 0.004, Y2 + sum(TEE_BRANCH_BEAD) / 2)], closed=False), "bundle-ducts", filled=False, pen=0.18))
    else:
        out.append(shape("tee-main", "bundle", "body", 0.8, TONE["fitting"], rect(L, TEE_Z - TEE_R, TEE_U1 - L, 2 * TEE_R), "bundle-ducts", GS))
        if beads:
            d = " ".join(line([((a + b) / 2, TEE_Z - TEE_BEAD_R + 0.004), ((a + b) / 2, TEE_Z + TEE_BEAD_R - 0.004)]) for a, b in TEE_BEADS)
            out.append(shape("tee-beads", "bundle", "detail", 0.85, 0.25, path(d), "bundle-ducts", filled=False, pen=0.18))
        if hollow:
            out.append(shape("tee-branch-bore", "bundle", "body", 0.93, TONE["bore"], poly(ring(n // 2, FIT_R1 - FIT_T, (TEE_UB, TEE_Z))), "bundle-ducts", GS, pen=0.13))
        out.append(shape("tee-branch", "bundle", "body", 0.95, TONE["fitting"], annulus(n // 2, (TEE_UB, TEE_Z), FIT_R1, FIT_R1 - FIT_T) if hollow else poly(ring(n // 2, FIT_R1, (TEE_UB, TEE_Z))), "bundle-ducts", GS, pen=0.18))
        if beads:
            out.append(shape("tee-branch-bead", "bundle", "detail", 0.97, 0.25, poly(ring(n // 2, (FIT_R1 + BEAD_R1) / 2, (TEE_UB, TEE_Z))), "bundle-ducts", filled=False, pen=0.13))
    return out


def tee_3d(n, mesh_n, beads, hollow=True, inserted=True):
    """🍴️ The tee: DN 250 body with spigot ends, the saddle-cut DN 160 branch, the stop beads."""
    c = (TEE_Z, Y2)
    out = [solid("tee-main", "bundle", GS, TONE["fitting"], prism(ring(n, TEE_R, c), TEE_U0 if inserted else L, TEE_U1, "bundle", ring(n, TEE_R - TEE_T, c) if hollow else None))]
    out.append(branch_mesh("tee-branch", mesh_n, hollow))
    if beads:
        for k, (a, b) in enumerate(TEE_BEADS):
            out.append(solid(f"tee-bead-{'ab'[k]}", "bundle", GS, TONE["fitting"] - 0.08, prism(ring(n, TEE_BEAD_R, c), a, b, "bundle", ring(n, TEE_R, c))))
        out.append(solid("tee-branch-bead", "bundle", GS, TONE["fitting"] - 0.08, upright(ring(24, BEAD_R1, (TEE_Z, TEE_UB)), Y2 - YB + TEE_BRANCH_BEAD[0], Y2 - YB + TEE_BRANCH_BEAD[1], "bundle", ring(24, FIT_R1, (TEE_Z, TEE_UB)))))
    return out


def sleeves_2d(view, n, beads):
    """🔗️ The two DN 315 sleeves left in duct ends."""
    out = []
    for sid, (key, u0, u1, b0, b1) in (("sleeve-a", SLEEVE_A), ("sleeve-b", SLEEVE_B)):
        _, zc, yc, ro, _ = PIPES[key]
        a, b = (L, u1) if u1 > L else (u0, 0.0)
        mid = (b0 + b1) / 2
        if view == "elevation":
            out.append(shape(sid, "bundle", "body", 0.3 if sid == "sleeve-b" else 0.9, TONE["fitting"], rect(a, yc - YB - SLEEVE_R, b - a, 2 * SLEEVE_R), "bundle-ducts", GS))
            if beads:
                out.append(shape(f"{sid}-bead", "bundle", "detail", 0.35 if sid == "sleeve-b" else 0.95, 0.25, poly([(mid, yc - YB - SLEEVE_BEAD_R + 0.004), (mid, yc - YB + SLEEVE_BEAD_R - 0.004)], closed=False), "bundle-ducts", filled=False, pen=0.25))
        elif view == "front":
            out.append(shape(sid, "bundle", "body", 0.5 if sid == "sleeve-b" else 1.5, TONE["fitting"], annulus(n, (zc, yc), SLEEVE_R, SLEEVE_R - SLEEVE_T), "bundle-ducts", GS, pen=0.18))
            if beads:
                out.append(shape(f"{sid}-bead", "bundle", "detail", 0.55 if sid == "sleeve-b" else 1.55, 0.25, poly(ring(n, (SLEEVE_BEAD_R + R3) / 2, (zc, yc))), "bundle-ducts", filled=False, pen=0.13))
        else:
            out.append(shape(sid, "bundle", "body", 0.5, TONE["fitting"], rect(a, zc - SLEEVE_R, b - a, 2 * SLEEVE_R), "bundle-ducts", GS))
            if beads:
                out.append(shape(f"{sid}-bead", "bundle", "detail", 0.55, 0.25, poly([(mid, zc - SLEEVE_BEAD_R + 0.004), (mid, zc + SLEEVE_BEAD_R - 0.004)], closed=False), "bundle-ducts", filled=False, pen=0.25))
    return out


def sleeves_3d(n, beads):
    """🔗️ The two sleeves: a short tube pushed 40 mm into the duct end, with its stop bead."""
    out = []
    for sid, (key, u0, u1, b0, b1) in (("sleeve-a", SLEEVE_A), ("sleeve-b", SLEEVE_B)):
        c = (PIPES[key][1], PIPES[key][2])
        out.append(solid(sid, "bundle", GS, TONE["fitting"], prism(ring(n, SLEEVE_R, c), u0, u1, "bundle", ring(n, SLEEVE_R - SLEEVE_T, c))))
        if beads:
            out.append(solid(f"{sid}-bead", "bundle", GS, TONE["fitting"] - 0.08, prism(ring(n, SLEEVE_BEAD_R, c), b0, b1, "bundle", ring(n, SLEEVE_R, c))))
    return out


def bend_2d(view, n, arc_segments, beads, hollow=True):
    """↪️ The bend left on the near end of the run."""
    out = []
    if view == "elevation":
        out.append(shape("bend", "run", "body", 2.0, TONE["fitting"], poly(bend_outline(arc_segments)), "run-duct", GS))
        if beads:
            d = line([(-0.004, R1 - BEAD_R1 + 0.004), (-0.004, R1 + BEAD_R1 - 0.004)]) + " " + line([(BEND_AXIS_U - BEAD_R1 + 0.004, R1 + BEND_RM + 0.009), (BEND_AXIS_U + BEAD_R1 - 0.004, R1 + BEND_RM + 0.009)])
            out.append(shape("bend-beads", "run", "detail", 2.1, 0.25, path(d), "run-duct", filled=False, pen=0.18))
            out.append(shape("bend-press-seam", "run", "texture", 2.12, 0.35, poly([(BEND_CU + BEND_RM * math.cos(math.radians(a)), R1 + BEND_RM + BEND_RM * math.sin(math.radians(a))) for a in (-92, -105, -120, -135, -150, -165, -178)], closed=False), "run-duct", filled=False))
    elif view == "front":
        half = [q for q in ring(n, FIT_R1, (ZR, YR)) if q[1] <= YR + 1e-9]
        half.sort(key=lambda q: q[0])
        out.append(shape("bend", "run", "body", 0.5, TONE["bore"] if hollow else TONE["fitting"], poly(half + [(ZR + FIT_R1, YB + BEND_TOP_V), (ZR - FIT_R1, YB + BEND_TOP_V)]), "run-duct", GS, pen=0.18))
        if beads:
            out.append(shape("bend-beads", "run", "detail", 0.55, 0.25, poly([(ZR - BEAD_R1 + 0.004, YR + BEND_RM + 0.009), (ZR + BEAD_R1 - 0.004, YR + BEND_RM + 0.009)], closed=False), "run-duct", filled=False, pen=0.18))
    else:
        out.append(shape("bend", "run", "body", 0.5, TONE["fitting"], poly([(0, ZR - FIT_R1), (0, ZR + FIT_R1)] + arc((BEND_AXIS_U, ZR), FIT_R1, 90.0, 270.0, 360.0 / (n // 2))), "run-duct", GS))
        if hollow:
            out.append(shape("bend-bore", "run", "body", 0.58, TONE["bore"], poly(ring(n // 2, FIT_R1 - FIT_T, (BEND_AXIS_U, ZR))), "run-duct", GS, pen=0.13))
            out.append(shape("bend-mouth", "run", "body", 0.6, TONE["fitting"], annulus(n // 2, (BEND_AXIS_U, ZR), FIT_R1, FIT_R1 - FIT_T), "run-duct", GS, pen=0.18))
        if beads:
            out.append(shape("bend-beads", "run", "detail", 0.62, 0.25, path(line([(-0.004, ZR - BEAD_R1 + 0.004), (-0.004, ZR + BEAD_R1 - 0.004)]) + " " + sub(ring(n // 2, (FIT_R1 + BEAD_R1) / 2, (BEND_AXIS_U, ZR)))), "run-duct", filled=False, pen=0.13))
    return out


def bend_3d(mesh_n, arc_segments, beads, hollow=True):
    """↪️ The bend: one pressed shell with its two stop beads."""
    out = [bend_mesh("bend", mesh_n, arc_segments, hollow, from_end=not hollow)]
    if beads:
        out.append(solid("bend-bead-a", "run", GS, TONE["fitting"] - 0.08, prism(ring(24, BEAD_R1, (ZR, YR)), -0.008, 0.0, "run", ring(24, FIT_R1, (ZR, YR)))))
        out.append(solid("bend-bead-b", "run", GS, TONE["fitting"] - 0.08, upright(ring(24, BEAD_R1, (ZR, BEND_AXIS_U)), R1 + BEND_RM + 0.005, R1 + BEND_RM + 0.013, "run", ring(24, FIT_R1, (ZR, BEND_AXIS_U)))))
    return out


def block(sid, bone, x, y, z, material=None):
    """🧱️ A box given by its world ranges at rest on an unturned bone."""
    by, bz = OFF[bone]
    size = [b - a for a, b in (x, y, z)]
    at = [sum(x) / 2 - BONE_X.get(bone, 0.0), sum(y) / 2 - by, sum(z) / 2 - bz]
    return solid(sid, bone, material or TRUCK_STEEL, TONE[bone], box(size, at))


def wheel(sid, x, n):
    """🛞️ One rear wheel of the winch truck beside its mast."""
    return solid(sid, "truck", TRUCK_STEEL, 0.2, prism(ring(n, WHEEL_R, (TRUCK_Z, WHEEL_R)), x[0] - TRUCK_X, x[1] - TRUCK_X, "truck"))


def truck_3d(wheel_n):
    """🛻️ The hand winch truck: two masts on ground legs, two ties, wheels and winch; on its lift bone the carriage plate with two tines."""
    out = []
    for c, x in zip("ab", FORK_X):
        out.append(block(f"truck-mast-{c}", "truck", (x - MAST / 2, x + MAST / 2), (0.0, MAST_TOP), MAST_Z))
        out.append(block(f"truck-leg-{c}", "truck", (x - MAST / 2, x + MAST / 2), (0.0, LEG_H), (TINE_Z[0], MAST_Z[0])))
        out.append(block(f"fork-tine-{c}", "fork", (x - TINE_W / 2, x + TINE_W / 2), (LEG_H, YB), TINE_Z))
    inner = (FORK_X[0] + MAST / 2, FORK_X[1] - MAST / 2)
    out.append(block("truck-tie-low", "truck", inner, (0.03, 0.09), MAST_Z))
    out.append(block("truck-tie-top", "truck", inner, (MAST_TOP - MAST, MAST_TOP), MAST_Z))
    out += [wheel(f"truck-wheel-{c}", x, wheel_n) for c, x in zip("ab", WHEEL_X)]
    out.append(block("truck-winch", "truck", *WINCH))
    out.append(block("fork-plate", "fork", PLATE_X, (LEG_H, PLATE_TOP), PLATE_Z))
    return out


def truck_500():
    """🛻️ The winch truck of 1:500: a portal of 75 mm bars and a fork of two 75 mm tines on a 75 mm carriage."""
    a, b = FORK_X[0] - 0.0375, FORK_X[1] + 0.0375
    z = (0.80, 0.875)
    out = [block("truck-mast-a", "truck", (a, a + 0.075), (0.0, MAST_TOP), z), block("truck-mast-b", "truck", (b - 0.075, b), (0.0, MAST_TOP), z)]
    out += [block("truck-tie-low", "truck", (a + 0.075, b - 0.075), (0.0, 0.075), z), block("truck-tie-top", "truck", (a + 0.075, b - 0.075), (MAST_TOP - 0.075, MAST_TOP), z)]
    out += [block(f"fork-tine-{c}", "fork", (x - 0.05, x + 0.05), (0.005, YB), (TINE_Z[0], 0.725)) for c, x in zip("ab", FORK_X)]
    out.append(block("truck-winch", "truck", WINCH[0], WINCH[1], (0.875, WINCH[2][1])))
    return out + [block("fork-plate", "fork", PLATE_X, (0.005, PLATE_TOP), (0.725, 0.80))]


def frames_3d(planks, spans):
    """🚪️ The two timber hanger frames, lying on top of each other at rest: four planks each, or one piece with its opening."""
    out = []
    for f in ("frame-a", "frame-b"):
        v0, v1 = spans[f]
        w = FRAME_W / 2
        if planks:
            vm, t = (v0 + v1) / 2, v1 - v0
            for part, u0, u1, z0, z1 in (("sill", 0.0, PLANK, -w, w), ("post-right", PLANK, FRAME_HEAD, -w, PLANK - w), ("post-left", PLANK, FRAME_HEAD, w - PLANK, w), ("head", FRAME_HEAD, FRAME_H, -w, w)):
                out.append(solid(f"{f}-{part}", f, TB, TONE[f], box((u1 - u0, t, z1 - z0), ((u0 + u1) / 2, vm, (z0 + z1) / 2))))
            continue
        outer = [(-w, 0.0), (w, 0.0), (w, FRAME_H), (-w, FRAME_H)]
        inner = [(PLANK - w, PLANK), (w - PLANK, PLANK), (w - PLANK, FRAME_HEAD), (PLANK - w, FRAME_HEAD)]
        out.append(solid(f, f, TB, TONE[f], {"kind": "extrude", "profile": pts(outer), "plane": "zx", "from": r6(v0), "to": r6(v1), "holes": [pts(inner)]}))
    return out


def hanger_stubs_500():
    """🪝️ The hangers of 1:500: ring and rod as one bar 75 mm wide between the run and the head of its frame."""
    return [solid(f"hanger-{c}", "run", GS, TONE["hanger"], box((0.075, ROD_TOP - R1, 0.075), (x, (ROD_TOP + R1) / 2, 0.0))) for c, x in zip("ab", (FRAME_X["frame-a"] - 0.0375, FRAME_X["frame-b"] + 0.1125))]


AID_ORDER = {
    "elevation": {"truck-base": 0.05, "truck": 0.1, "fork": 0.15, "frame-a": 3.0, "frame-b": 3.1},
    "front": {"truck-base": 0.08, "truck": 0.12, "fork": 0.1, "frame-a": 0.3, "frame-b": 0.31},
    "plan": {"truck-base": 0.1, "fork": 0.15, "truck": 1.6, "frame-a": 0.1, "frame-b": 0.2},
}


def cast(sid, bone, z, of, region, material, pen=None, tone=None):
    """🧊️ A 2D shape that is the projection of the named body solids of its scale, right at every angle of its bone."""
    return shape(sid, bone, "body", z, tone or TONE[bone], {"kind": "body", "of": of}, region, material, pen=pen)


def aids_2d(view, body, pen=None):
    """🛻️ The winch truck and the two hanger frames of one view, cast from their solids; the frames of 1:50 show their plank joints."""
    ids = [(b["id"], b["bone"]) for b in body]
    order = AID_ORDER[view]
    out = []
    legs = [i for i, b in ids if b == "truck" and "leg" in i]
    if legs:
        out.append(cast("truck-base", "truck", order["truck-base"], legs, "truck", TRUCK_STEEL, pen))
    out.append(cast("truck", "truck", order["truck"], [i for i, b in ids if b == "truck" and "leg" not in i], "truck", TRUCK_STEEL, pen))
    out.append(cast("fork", "fork", order["fork"], [i for i, b in ids if b == "fork"], "truck", TRUCK_STEEL, pen))
    for f in ("frame-a", "frame-b"):
        parts = [i for i, b in ids if b == f]
        if len(parts) == 1:
            out.append(cast(f, f, order[f], parts, "frames", TB, pen))
        else:
            out += [cast(p, f, order[f] + 0.01 * k, [p], "frames", TB, pen) for k, p in enumerate(parts)]
    return out


def rims_200():
    """⭕️ The six duct ends of the 1:200 end view as line rings: the filled wall of 0.5 mm alone is invisible on paper."""
    return [shape(f"{k}-rim", "bundle", "texture", 1.1, 0.2, poly(ring(24, PIPES[k][3] - 0.004, (PIPES[k][1], PIPES[k][2]))), "bundle-ducts", filled=False, pen=0.1) for k in BUNDLE_KEYS]


def dented_bands(view, m_a, m_b):
    """🥊️ The two dented ducts as outlines of one view: the right DN 315 with the dent in its flank, the right DN 250 with its knocked end."""
    a, b = PIPES[DENT_A["key"]], PIPES[DENT_B["key"]]
    if view == "elevation":
        top = dent_edge(DENT_B, m_b, 1, 1)
        g = poly([(0, b[2] - YB - b[3]), (L, b[2] - YB - b[3])] + [(u, y - YB) for u, y in reversed(top)] + [(0, b[2] - YB + b[3])])
        return [pipe_2d("elevation", DENT_A["key"], 0), shape(DENT_B["key"], "bundle", "body", ELEVATION_Z[DENT_B["key"]], TONE[DENT_B["key"]], g, "bundle-ducts", GS)]
    out = []
    for dent, m in ((DENT_A, m_a), (DENT_B, m_b)):
        _, zc, yc, ro, t = PIPES[dent["key"]]
        edge = dent_edge(dent, m, 0, -1)
        g = poly([(0, zc + ro), (L, zc + ro)] + ([] if dent["u1"] >= L else [(L, zc - ro)]) + list(reversed(edge)) + [(0, zc - ro)])
        out.append(shape(dent["key"], "bundle", "body", PLAN_Z[dent["key"]], TONE[dent["key"]], g, "bundle-ducts", GS))
    return out


def dent_front(n, hollow_inset=True):
    """🥊️ What the two dents show in the front view: the bulge seen through the bore of the DN 315, the knocked rim of the DN 250."""
    out = []
    _, zc, yc, ro, t = PIPES[DENT_A["key"]]
    out.append(shape("duct-315-right-dent", "bundle", "body", 0.9, TONE["bore"], poly(arc((zc, yc), ro - t / 2, 85.0, 225.0, 5.0) + dent_curve(DENT_A, 1.0, 85.0, 225.0, t)[::-1]), "bundle-ducts", GS, pen=0.13))
    _, zc, yc, ro, t = PIPES[DENT_B["key"]]
    out.append(shape("duct-250-right-dent", "bundle", "body", 1.4, TONE[DENT_B["key"]] - 0.12, poly(arc((zc, yc), ro - t / 2, 45.0, 215.0, 5.0) + dent_curve(DENT_B, 1.0, 45.0, 215.0)[::-1]), "bundle-ducts", GS, pen=0.13))
    out.append(shape("duct-250-right-rim", "bundle", "body", 1.45, TONE[DENT_B["key"]], path(sub(dent_curve(DENT_B, 1.0, 0.0, 355.0)) + " " + sub(dent_curve(DENT_B, 1.0, 0.0, 355.0, t)[::-1])), "bundle-ducts", GS, pen=0.18))
    return out


def dent_marks(view, detail):
    """🥊️ The crease of the flank dent and the fold lines of the knocked end as line work."""
    out = []
    _, zc, yc, ro, t = PIPES[DENT_A["key"]]
    um = (DENT_A["u0"] + DENT_A["u1"]) / 2
    if view == "elevation":
        crease = [(um + 0.19 * math.cos(math.radians(a)), yc - YB + (ro - 0.006) * math.sin(math.radians(DENT_A["at"] + 30.0 * math.sin(math.radians(a))))) for a in range(0, 360, 20)]
        out.append(shape("duct-315-right-crease", "bundle", "detail", 1.26, 0.3, poly(crease), "bundle-ducts", filled=False, pen=0.13))
        if detail:
            d = " ".join(line([(um + dx - 0.05, yc - YB + ro * math.sin(math.radians(155.0)) + dy), (um + dx + 0.05, yc - YB + ro * math.sin(math.radians(155.0)) + dy)]) for dx, dy in ((-0.03, 0.02), (0.02, 0.0), (-0.01, -0.022)))
            out.append(shape("duct-315-right-dent-shade", "bundle", "texture", 1.27, 0.35, path(d), "bundle-ducts", filled=False))
            _, zc, yc, ro, t = PIPES[DENT_B["key"]]
            d = line([(DENT_B["u0"] + 0.02, yc - YB + 0.065), (L - 0.06, yc - YB + 0.085), (L - 0.004, yc - YB + 0.08)]) + " " + line([(DENT_B["u0"] + 0.07, yc - YB + 0.1), (L - 0.004, yc - YB + 0.104)])
            out.append(shape("duct-250-right-fold", "bundle", "detail", 1.06, 0.3, path(d), "bundle-ducts", filled=False, pen=0.13))
    else:
        crease = [(um + 0.19 * math.cos(math.radians(a)), zc + (ro - 0.006) * math.cos(math.radians(DENT_A["at"] - 14.0 + 16.0 * math.sin(math.radians(a))))) for a in range(0, 360, 20)]
        out.append(shape("duct-315-right-crease", "bundle", "detail", 0.56, 0.3, poly(crease), "bundle-ducts", filled=False, pen=0.13))
        if detail:
            _, zc, yc, ro, t = PIPES[DENT_B["key"]]
            d = line([(DENT_B["u0"] + 0.03, zc - 0.07), (L - 0.05, zc - 0.088), (L - 0.004, zc - 0.084)])
            out.append(shape("duct-250-right-fold", "bundle", "detail", 0.86, 0.3, path(d), "bundle-ducts", filled=False, pen=0.13))
    return out


def rust_2d(view):
    """☁️ White-rust blooms as texture on the faces the view shows."""
    if view == "elevation":
        v3, v2, vr = Y3 - YB, Y2 - YB, R1
        bundle = " ".join(blotch(x, y, s, k) for k, (x, y, s) in enumerate(((0.34, v3 + 0.1, 0.05), (0.78, v3 + 0.06, 0.035), (1.92, v3 + 0.11, 0.06), (2.55, v3 + 0.08, 0.04), (0.6, v2 + 0.07, 0.04), (1.6, v2 + 0.085, 0.05), (2.3, v2 + 0.06, 0.03))))
        run = " ".join(blotch(x, y, s, k) for k, (x, y, s) in enumerate(((0.95, vr + 0.02, 0.035), (1.75, vr - 0.015, 0.045), (2.72, vr + 0.03, 0.03))))
        return [shape("bundle-white-rust", "bundle", "texture", 1.28, 0.8, path(bundle), "bundle-ducts", filled=False), shape("run-white-rust", "run", "texture", 2.06, 0.8, path(run), "run-duct", filled=False)]
    z3l, z3r, z2r, z1 = PIPES["duct-315-left"][1], PIPES["duct-315-right"][1], PIPES["duct-250-right"][1], ZP
    low = " ".join(blotch(x, y, s, k) for k, (x, y, s) in enumerate(((0.45, z3l + 0.085, 0.04), (1.7, z3l + 0.1, 0.035), (2.4, z3r - 0.1, 0.04), (0.9, z3r - 0.09, 0.03))))
    top = " ".join(blotch(x, y, s, k) for k, (x, y, s) in enumerate(((1.2, z1 + 0.01, 0.04), (2.6, z1 - 0.02, 0.03))))
    run = " ".join(blotch(x, y, s, k) for k, (x, y, s) in enumerate(((1.3, ZR + 0.02, 0.04), (2.2, ZR - 0.02, 0.03))))
    return [shape("bundle-white-rust", "bundle", "texture", 0.57, 0.8, path(low), "bundle-ducts", filled=False), shape("apex-white-rust", "bundle", "texture", 1.07, 0.8, path(top), "bundle-ducts", filled=False), shape("run-white-rust", "run", "texture", 0.57, 0.8, path(run), "run-duct", filled=False)]


def refs(body, skip=()):
    """🔗️ Thermal and structure references to every body solid by its region and bone."""
    thermal, structure = [], []
    for s in body:
        sid = s["id"]
        if sid.startswith("hanger"):
            region = "run-hangers"
        elif sid.startswith("strap"):
            region = "straps"
        elif sid.startswith("tape"):
            region = "tape"
        elif s["bone"].startswith("bearer"):
            region = "timber"
        elif s["bone"] in ("truck", "fork", "frame-a", "frame-b"):
            region = REGION[s["bone"]]
        else:
            region = REGION[s["bone"]]
        if sid not in skip:
            thermal.append({"id": f"th-{sid}", "of": sid, "region": region})
        structure.append({"id": f"st-{sid}", "of": sid, "member": s["bone"], "part": "member"})
    return thermal, structure


def outlet_patch(depth):
    """💨️ The outlet patch of the supply-air emitter: a plug of one smallest feature in the open far end of the run."""
    return dict(solid("th-outlet-patch", "run", GS, 0.5, prism(ring(12, 0.07, (ZR, YR)), L - depth, L, "run"), role="detail"), region="run-duct", tags=["supply-air"])


def own(s, region):
    """🏷️ A solid of the thermal list that is not a body solid, with its region."""
    out = dict(s)
    out["id"] = f"th-{s['id']}"
    out["region"] = region
    return out


VISIBLE_EL = ("duct-160-apex", "duct-250-right", "duct-315-right", "run-duct")
VISIBLE_PL = ("duct-315-left", "duct-315-right", "duct-250-left", "duct-250-right", "duct-160-apex", "run-duct")
ROUND = [k for k in PIPES if k not in (DENT_A["key"], DENT_B["key"])]

# ----------------------------------------------------------------------------- 1:50


def rep_50():
    """🗺️ The drawings of 1:50: every duct with its lock seam, both dents, beads, tape remnants, white rust, straps, hangers with lugs and rods."""
    n = 48
    el = bearers_2d("elevation") + [pipe_2d("elevation", k, n) for k in ROUND] + dented_bands("elevation", 6, 4)
    el += [seam_2d("elevation", k, LEAD, 0.004, 6) for k in VISIBLE_EL]
    el += sleeves_2d("elevation", n, True) + tee_2d("elevation", n, True) + dent_marks("elevation", True) + rust_2d("elevation") + [edges_2d("elevation", DENT_B["u0"])]
    el += strap_2d("elevation", n, False, 0.13) + tapes_2d("elevation", True) + bend_2d("elevation", n, 6, True) + hangers_2d("elevation", n, RING_W, True, 0.18) + aids_2d("elevation", B50) + ground("elevation")
    fr = bearers_2d("front") + [pipe_2d("front", k, n, pen=0.18) for k in PIPES] + dent_front(n)
    fr += sleeves_2d("front", n, True) + tee_2d("front", n, True) + strap_2d("front", n, False, 0.13) + tapes_2d("front", True) + bend_2d("front", n, 6, True) + hangers_2d("front", n, RING_W, True, 0.18) + aids_2d("front", B50) + ground("front")
    pl = bearers_2d("plan") + [pipe_2d("plan", k, n) for k in ROUND] + dented_bands("plan", 6, 4)
    pl += [seam_2d("plan", k, LEAD, 0.004, 6) for k in VISIBLE_PL]
    pl += sleeves_2d("plan", n, True) + tee_2d("plan", n, True) + dent_marks("plan", True) + rust_2d("plan") + [edges_2d("plan", DENT_B["u0"])]
    pl += strap_2d("plan", n, False, 0.13) + tapes_2d("plan", True) + bend_2d("plan", n, 6, True) + hangers_2d("plan", n, RING_W, True, 0.18) + aids_2d("plan", B50)
    return {"elevation": el, "front": fr, "plan": pl}


def body_50():
    """🧊️ The body of 1:50: hollow ducts in 48 chords with their true wall, the dents as shells, fittings with stop beads, straps, tape sheets, hangers, wedges."""
    n = 48
    out = bearers_3d()
    out += [tube(k, k, n) for k in ROUND if k != "run-duct"]
    out += [tube(DENT_A["key"], DENT_A["key"], n, 0.0, DENT_A["u0"]), dent_mesh("duct-315-right-dent", DENT_A, 24, 6), tube("duct-315-right-end", DENT_A["key"], n, DENT_A["u1"], L)]
    out += [tube(DENT_B["key"], DENT_B["key"], n, 0.0, DENT_B["u0"]), dent_mesh("duct-250-right-dent", DENT_B, 24, 4)]
    out += tee_3d(n, 24, True) + sleeves_3d(n, True) + straps_3d(n)
    out += [tube("run-duct", "run-duct", n)] + bend_3d(24, 6, True) + hangers_3d(n, RING_W, True) + tapes_3d() + truck_3d(24) + frames_3d(True, FRAME_V)
    return out


# ----------------------------------------------------------------------------- 1:100


def rep_100():
    """🗺️ The drawings of 1:100: ducts in 32 chords with the seam, the dents as outline and crease, fittings without beads, straps and rods as strokes."""
    n = 32
    el = bearers_2d("elevation") + [pipe_2d("elevation", k, n) for k in ROUND] + dented_bands("elevation", 4, 2)
    el += [seam_2d("elevation", k, 2 * LEAD, 0.007, 4) for k in VISIBLE_EL]
    el += sleeves_2d("elevation", n, False) + tee_2d("elevation", n, False) + dent_marks("elevation", False) + [edges_2d("elevation", DENT_B["u0"])]
    el += strap_2d("elevation", n, True, 0.18) + tapes_2d("elevation", False) + bend_2d("elevation", n, 4, False) + hangers_2d("elevation", n, RING_W, False, 0.13) + aids_2d("elevation", B100) + ground("elevation")
    fr = bearers_2d("front", True, 0.1) + [pipe_2d("front", k, n, pen=0.13) for k in PIPES] + dent_front(n)
    fr += sleeves_2d("front", n, False) + tee_2d("front", n, False) + strap_2d("front", n, False, 0.13) + tapes_2d("front", False) + bend_2d("front", n, 4, False) + hangers_2d("front", n, RING_W, False, 0.13) + aids_2d("front", B100) + ground("front")
    pl = bearers_2d("plan", True, 0.1) + [pipe_2d("plan", k, n) for k in ROUND] + dented_bands("plan", 4, 2)
    pl += [seam_2d("plan", k, 2 * LEAD, 0.007, 4) for k in VISIBLE_PL]
    pl += sleeves_2d("plan", n, False) + tee_2d("plan", n, False) + dent_marks("plan", False) + [edges_2d("plan", DENT_B["u0"])]
    pl += strap_2d("plan", n, True, 0.18) + tapes_2d("plan", False) + bend_2d("plan", n, 4, False) + hangers_2d("plan", n, RING_W, False, 0.13) + aids_2d("plan", B100)
    return {"elevation": el, "front": fr, "plan": pl}


def body_100():
    """🧊️ The body of 1:100: hollow ducts in 32 chords, both dents as coarser shells, plain fittings without beads, straps, tape sheets, hangers as ring and rod."""
    n = 32
    out = bearers_3d()
    out += [tube(k, k, n) for k in ROUND if k != "run-duct"]
    out += [tube(DENT_A["key"], DENT_A["key"], n, 0.0, DENT_A["u0"]), dent_mesh("duct-315-right-dent", DENT_A, 16, 4), tube("duct-315-right-end", DENT_A["key"], n, DENT_A["u1"], L)]
    out += [tube(DENT_B["key"], DENT_B["key"], n, 0.0, DENT_B["u0"]), dent_mesh("duct-250-right-dent", DENT_B, 16, 2)]
    out += tee_3d(n, 16, False) + sleeves_3d(n, False) + straps_3d(n)
    out += [tube("run-duct", "run-duct", n)] + bend_3d(16, 4, False) + hangers_3d(n, RING_W, False) + tapes_3d() + truck_3d(16) + frames_3d(False, FRAME_V)
    return out


# ----------------------------------------------------------------------------- 1:200

RING_W_200 = 0.03
MERGED_200 = {"run-duct": ("tape",), "duct-315-right": ("tape",), "duct-250-left": ("tape",)}


def rep_200():
    """🗺️ The drawings of 1:200: six round ducts and the run in 24 chords, tee, sleeves and bend as plain tubes, straps and rods as strokes, hanger rings 30 mm wide."""
    n = 24
    el = bearers_2d("elevation") + [pipe_2d("elevation", k, n, also=MERGED_200.get(k, ())) for k in PIPES] + sleeves_2d("elevation", n, False) + tee_2d("elevation", n, False)
    el += [edges_2d("elevation")] + strap_2d("elevation", n, True, 0.1) + bend_2d("elevation", n, 3, False) + hangers_2d("elevation", n, RING_W_200, False, 0.1) + aids_2d("elevation", B200) + ground("elevation")
    fr = bearers_2d("front", True, 0.1) + [pipe_2d("front", k, n, pen=0.1, also=MERGED_200.get(k, ())) for k in PIPES if "250" not in k] + [pair_250("front", n, True, ("tape",))] + sleeves_2d("front", n, False) + tee_2d("front", n, False)
    fr += strap_2d("front", n, False, 0.1) + bend_2d("front", n, 3, False) + hangers_2d("front", n, RING_W_200, False, 0.1) + rims_200() + aids_2d("front", B200) + ground("front")
    pl = bearers_2d("plan", True, 0.1) + [pipe_2d("plan", k, n, also=MERGED_200.get(k, ())) for k in PIPES if "250" not in k] + [pair_250("plan", n, True, ("tape",))] + sleeves_2d("plan", n, False) + tee_2d("plan", n, False)
    pl += [edges_2d("plan")] + strap_2d("plan", n, True, 0.1) + bend_2d("plan", n, 3, False) + hangers_2d("plan", n, RING_W_200, False, 0.1) + aids_2d("plan", B200)
    return {"elevation": el, "front": fr, "plan": pl}


def body_200():
    """🧊️ The body of 1:200: round hollow ducts in 24 chords without dents, plain fittings, straps, wedges, hangers with a ring widened to 30 mm."""
    n = 24
    out = bearers_3d()
    out += [tube(k, k, n) for k in PIPES if k != "run-duct"]
    out += tee_3d(n, 12, False) + sleeves_3d(n, False) + straps_3d(n)
    out += [tube("run-duct", "run-duct", n)] + bend_3d(12, 3, False) + hangers_3d(n, RING_W_200, False) + truck_3d(12) + frames_3d(False, FRAME_V)
    return out


def thermal_200(body):
    """🌡️ The thermal list of 1:200: the body surfaces and the tape remnants as sheets of their own."""
    thermal, _ = refs(body)
    return thermal + [own(s, "tape") for s in tapes_3d()] + [outlet_patch(0.03)]


# ----------------------------------------------------------------------------- 1:500


def rep_500():
    """🗺️ The drawings of 1:500: the pyramid as one filled block in the outline of its six ducts, the tee stub with its branch, the run with its bend, two bearers."""
    n = 16
    z0, z1, y0, y1 = box_zy(HULL[n])
    also = ("straps", "tape")
    run = ("tape",)

    def hangers(z):
        return [cast(f"hanger-{c}", "run", z, [f"hanger-{c}"], "run-hangers", GS, tone=TONE["hanger"]) for c in "ab"]
    el = bearers_2d("elevation", False) + [shape("bundle-block", "bundle", "body", 1.0, TONE["duct-315-right"], rect(0, y0 - YB, L, y1 - y0), "bundle-ducts", GS, also=also), pipe_2d("elevation", "run-duct", n, also=run)]
    el += tee_2d("elevation", n, False, False) + bend_2d("elevation", n, 3, False, False) + hangers(2.2) + aids_2d("elevation", B500) + ground("elevation")
    fr = bearers_2d("front", False) + [shape("bundle-block", "bundle", "body", 1.0, TONE["duct-315-right"], poly(HULL[n]), "bundle-ducts", GS, also=also), pipe_2d("front", "run-duct", n, hollow=False, also=run)]
    fr += tee_2d("front", n, False, False) + bend_2d("front", n, 3, False, False) + hangers(1.3) + aids_2d("front", B500) + ground("front")
    pl = bearers_2d("plan", False) + [shape("bundle-block", "bundle", "body", 0.5, TONE["duct-160-apex"], rect(0, z0, L, z1 - z0), "bundle-ducts", GS, also=also), pipe_2d("plan", "run-duct", n, also=run)]
    pl += tee_2d("plan", n, False, False) + bend_2d("plan", n, 3, False, False) + hangers(0.7) + aids_2d("plan", B500)
    return {"elevation": el, "front": fr, "plan": pl}


def body_500():
    """🧊️ The body of 1:500: the pyramid as one solid prism in the hull of its six ducts, the tee as a solid stub with its branch, the run as a solid bar with a solid elbow, two bearers."""
    n = 16
    out = bearers_3d(False)
    out.append(solid("bundle-block", "bundle", GS, TONE["duct-315-right"], prism(HULL[n], 0.0, L, "bundle"), envelope=True))
    out += [dict(s, envelope=True) for s in tee_3d(n, 8, False, hollow=False, inserted=False)]
    out += [tube("run-duct", "run-duct", n, hollow=False)] + bend_3d(8, 3, False, hollow=False) + hanger_stubs_500() + truck_500() + frames_3d(False, FRAME_V_500)
    return out


def thermal_500(body):
    """🌡️ The thermal list of 1:500: the true hollow shells of ducts and fittings, hangers, straps and tape, and the bearers."""
    n = 16
    out = [own(tube(k, k, n), REGION[PIPES[k][0]]) for k in PIPES]
    out += [own(s, "bundle-ducts") for s in tee_3d(n, 8, False)] + [own(s, "run-duct") for s in bend_3d(8, 3, False)]
    out += [own(s, "run-hangers") for s in hangers_3d(n, RING_W, False) if s["id"].endswith("rod")] + [own(s, "straps") for s in straps_3d(24)] + [own(s, "tape") for s in tapes_3d(0.025)]
    out += [{"id": f"th-{s['id']}", "of": s["id"], "region": REGION.get(s["bone"], "timber")} for s in body if s["bone"] not in ("bundle", "run")]
    return out + [outlet_patch(0.075)]


# ----------------------------------------------------------------------------- masses, areas


def duct_mass(ro, t):
    """⚖️ Mass per metre of a spiral duct: the plain cylinder times the share the four-fold lock seam adds."""
    return math.pi * (2 * ro - t) * t * RHO_ST * SEAM_FACTOR


def tube_area(ro, t, length):
    """📐️ Both faces of an open tube with its two cut edges."""
    return 2 * math.pi * (2 * ro - t) * length + 2 * math.pi * (ro ** 2 - (ro - t) ** 2)


M_DUCT = {k: duct_mass(p[3], p[4]) * L for k, p in PIPES.items()}
BEND_LEN = BEND_INSERT + BEND_STRAIGHT + math.pi / 2 * BEND_RM + BEND_LEG
M_BEND = 2 * math.pi * FIT_R1 * BEND_LEN * FIT_T * RHO_ST * 1.15
M_TEE = (2 * math.pi * TEE_R * (TEE_U1 - TEE_U0) * TEE_T + 2 * math.pi * FIT_R1 * 0.105 * FIT_T) * RHO_ST * 1.15
M_SLEEVE = 2 * math.pi * SLEEVE_R * 0.094 * SLEEVE_T * RHO_ST * 1.25
M_HANGER = (2 * math.pi * (R1 + RING_T / 2) * RING_W * RING_T + 4 * LUG[0] * LUG[2] * 0.0025 + math.pi * ROD_R ** 2 * ROD_L * 0.8) * RHO_ST + 0.04
STRAP_LEN = perimeter(grow(HULL[48], STRAP_T / 2))
M_STRAP = STRAP_LEN * STRAP_W * STRAP_T * RHO_PET
M_TAPE = 0.02
M_BEARER = BEARER * BEARER * BEARER_L * RHO_TIMBER
M_WEDGES = sum(0.5 * w[3][0] * w[3][1] * BEARER * RHO_TIMBER for w in WEDGES)
M_BEARER_BONE = M_BEARER + M_WEDGES
BUNDLE_PARTS = [(M_DUCT[k], L / 2, PIPES[k][2] - YB) for k in BUNDLE_KEYS] + [(M_TEE, (TEE_U0 + TEE_U1) / 2, Y2 - YB + 0.01), (M_SLEEVE, L + 0.007, R3), (M_SLEEVE, -0.007, R3),
                                                                             (M_STRAP, X_STRAP[0], 0.3), (M_STRAP, X_STRAP[1], 0.3), (M_TAPE, 0.055, R3), (M_TAPE, L - 0.025, Y2 - YB)]
M_BUNDLE = sum(p[0] for p in BUNDLE_PARTS)
COM_BUNDLE = (sum(p[0] * p[1] for p in BUNDLE_PARTS) / M_BUNDLE, sum(p[0] * p[2] for p in BUNDLE_PARTS) / M_BUNDLE)
RUN_PARTS = [(M_DUCT["run-duct"], L / 2, R1), (M_BEND, -0.09, R1 + 0.08), (M_HANGER, X_HANGER[0], R1 + 0.03), (M_HANGER, X_HANGER[1], R1 + 0.03), (M_TAPE, L - 0.045, R1)]
M_RUN = sum(p[0] for p in RUN_PARTS)
COM_RUN = (sum(p[0] * p[1] for p in RUN_PARTS) / M_RUN, sum(p[0] * p[2] for p in RUN_PARTS) / M_RUN)
TRUCK_PARTS = [(2 * 7.0 * MAST_TOP, 0.5, 0.0), (2 * 4.4 * 1.04, LEG_H / 2, -0.55), (2 * 7.0 * 0.54, 0.515, 0.0), (2 * 1.2, WHEEL_R, 0.0), (6.0, 0.94, 0.085)]
FORK_PARTS = [(2 * 8.6, 0.055, -0.57), (9.0, 0.13, -0.05)]
M_TRUCK = sum(p[0] for p in TRUCK_PARTS)
M_FORK = sum(p[0] for p in FORK_PARTS)
M_FRAME = (2 * FRAME_W + 2 * (FRAME_HEAD - PLANK)) * PLANK * FRAME_T * RHO_TIMBER
M_TOTAL = M_BUNDLE + M_RUN + 2 * M_BEARER_BONE + M_TRUCK + M_FORK + 2 * M_FRAME
A_BUNDLE = sum(2 * math.pi * (PIPES[k][3] - PIPES[k][4] / 2) * PIPES[k][4] for k in BUNDLE_KEYS)
I_BUNDLE = sum(math.pi * (PIPES[k][3] - PIPES[k][4] / 2) ** 3 * PIPES[k][4] for k in BUNDLE_KEYS)
A_RUN = 2 * math.pi * (R1 - T1 / 2) * T1
I_RUN = math.pi * (R1 - T1 / 2) ** 3 * T1
SPAN = X_BEAR[1] - X_BEAR[0]


def yard(mass_x):
    """🟫️ The two yard reactions (A, B) in newtons under the bearers for bodies (mass, x) resting on them, the bearers included."""
    total = sum(m for m, _ in mass_x) + 2 * M_BEARER_BONE
    b = (sum(m * (x - X_BEAR[0]) for m, x in mass_x) + M_BEARER_BONE * SPAN) / SPAN
    return G * (total - b), G * b


STAY_LIFT = yard([(M_RUN, COM_RUN[0])])
STAY_REIN = yard([(M_BUNDLE, COM_BUNDLE[0])])
AREA = {
    "bundle-ducts": sum(tube_area(PIPES[k][3], PIPES[k][4], L) for k in BUNDLE_KEYS) + tube_area(TEE_R, TEE_T, TEE_U1 - TEE_U0) + tube_area(FIT_R1, FIT_T, 0.105) + 2 * tube_area(SLEEVE_R, SLEEVE_T, 0.094) - 4 * math.pi * TEE_R * 0.04 - 8 * math.pi * SLEEVE_R * 0.04,
    "run-duct": tube_area(R1, T1, L) + tube_area(FIT_R1, FIT_T, BEND_LEN) - 4 * math.pi * FIT_R1 * BEND_INSERT,
    "run-hangers": 2 * (2 * math.pi * (RING_R + R1) * RING_W + 2 * math.pi * (RING_R ** 2 - R1 ** 2) + 4 * (LUG[0] * LUG[1] + LUG[0] * LUG[2] + LUG[1] * LUG[2]) + 2 * math.pi * ROD_R * ROD_L),
    "straps": 2 * STRAP_LEN * 2 * (STRAP_W + STRAP_T),
    "tape": sum(2 * math.radians(a1 - a0) * PIPES[key][3] * (u1 - u0) + 2 * TAPE_T * (u1 - u0 + math.radians(a1 - a0) * PIPES[key][3]) for key, u0, u1, a0, a1 in (TAPE_RUN, TAPE_315, TAPE_250)),
    "timber": 2 * (2 * BEARER * BEARER + 4 * BEARER * BEARER_L) + 2 * sum(w[3][0] * w[3][1] + BEARER * (w[3][1] + math.hypot(*w[3])) for w in WEDGES),
    "truck": 2 * 4 * MAST * MAST_TOP + 2 * 2 * (MAST + LEG_H) * 1.04 + 2 * 4 * MAST * 0.54 + 2 * (2 * math.pi * WHEEL_R ** 2 + 2 * math.pi * WHEEL_R * 0.04) + 0.09 + 2 * 2 * (TINE_W + 0.05) * 1.0 + 2 * 0.72 * 0.2 + 2 * 0.92 * 0.04 - 4 * MAST * 1.0 - 4 * MAST * MAST - 4 * MAST * 0.2,
    "frames": 2 * (1.5 * (FRAME_W * FRAME_H - (FRAME_W - 2 * PLANK) * (FRAME_HEAD - PLANK)) + FRAME_T * 2 * (FRAME_W + FRAME_H + FRAME_W - 2 * PLANK + FRAME_HEAD - PLANK)),
}
HEIGHT = MAST_TOP
DEPTH = WINCH[2][1] - (FRAME_Z - FRAME_W / 2)
X_MIN = BEND_AXIS_U - BEAD_R1
WIDTH = TEE_U1 - X_MIN

# ----------------------------------------------------------------------------- texts of the scales

PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}

REP_DECISIONS = {
    50: {
        "silhouette": T("Side view of the 3.56 m lot (71 mm on paper): in front the DN 160 run on the bearers with its bend turned up at the near end and the two cut hanger rods, behind it the stepped bands of the pyramid (DN 315, DN 250, DN 160) with the tee beyond the far end. End view: six thin rings in a 3-2-1 pyramid inside the strap, the tee with its branch, the knocked rim of the right DN 250, the run with ring hanger and wedges beside. Plan: bands side by side, the bend mouth and the tee branch as rings. Behind the pyramid stands the hand winch truck with its tines under the bottom row, in front lie the two timber hanger frames that carry the reinstalled run.", "Seitenansicht des 3,56 m langen Postens (71 mm auf Papier): vorn der Strang DN 160 auf den Unterlegern mit seinem am vorderen Ende nach oben gedrehten Bogen und den zwei abgetrennten Gewindestangen, dahinter die gestuften Bänder der Pyramide (DN 315, DN 250, DN 160) mit dem T-Stück jenseits des hinteren Endes. Stirnansicht: sechs dünne Ringe als 3-2-1-Pyramide im Umreifungsband, das T-Stück mit seinem Abzweig, der eingedrückte Rand des rechten DN 250, daneben der Strang mit Rohrschelle und Keilen. Draufsicht: Bänder nebeneinander, Bogenmündung und T-Abzweig als Ringe. Hinter der Pyramide steht der Handwindenstapler mit den Zinken unter der unteren Lage, vorn liegen die zwei Hängerahmen aus Holz, die den wiedereingebauten Strang tragen."),
        "retained": T("The true 0.5 and 0.6 mm walls, the lock seam at its 125 mm lead, both dents, the stop beads of tee, bend and sleeves, three sealing-tape remnants with torn edges, white-rust blooms, straps, wedges, clamp rings with lugs and cut M8 rods; every plank of the hanger frames, masts, legs, ties, wheels, winch and fork of the truck.", "Die wahren Wandstärken von 0,5 und 0,6 mm, der Wickelfalz mit 125 mm Steigung, beide Beulen, die Anschlagsicken von T-Stück, Bogen und Muffen, drei Dichtbandreste mit Risskanten, Weißrostblüten, Umreifungsbänder, Keile, Schellenringe mit Laschen und abgetrennte Gewindestangen M8; jede Bohle der Hängerahmen, Masten, Radarme, Riegel, Räder, Winde und Gabel des Staplers."),
        "merged": T("The lock seam (8 mm wide, 2 mm proud) is a texture stroke per visible half turn; bolt and nut of a hanger lug are one block; the rubber lip gaskets of the fittings are part of their spigots.", "Der Wickelfalz (8 mm breit, 2 mm hoch) ist ein Texturstrich je sichtbarer halber Windung; Schraube und Mutter einer Schellenlasche sind ein Block; die Lippendichtungen der Formstücke gehören zu ihren Stutzen."),
        "omitted": T("Rivets and screws of the old joints, the strap seals, the thread of the rods, the press seam of the tee, the screws of the frames in the floor and at the rods, rope and crank of the winch.", "Niete und Schrauben der alten Verbindungen, die Verschlusshülsen der Bänder, das Gewinde der Stangen, die Pressnaht des T-Stücks, die Schrauben der Rahmen im Boden und an den Stangen, Seil und Kurbel der Winde."),
        "thinElements": T("Duct walls are filled rings of true thickness under a 0.18 mm pen in the end view; the 0.8 mm strap is a 0.13 mm outline there and a 16 mm band in the other views; beads and the 8 mm rods are 0.18 mm strokes; the 1 mm tape is a filled strip.", "Rohrwände sind in der Stirnansicht gefüllte Ringe wahrer Dicke unter einer 0,18-mm-Feder; das 0,8-mm-Band ist dort ein 0,13-mm-Umriss und in den anderen Ansichten ein 16-mm-Streifen; Sicken und die 8-mm-Stangen sind 0,18-mm-Striche; das 1-mm-Dichtband ist ein gefüllter Streifen."),
        "hatching": T("No hatch: every face is a view; tones tell the ducts of the three rows, fittings, dark strap and tape, hangers and grey timber apart.", "Keine Schraffur: jede Fläche ist eine Ansicht; Grautöne unterscheiden die Rohre der drei Lagen, Formstücke, dunkles Band und Dichtband, Schellen und graues Holz."),
        "styles": T("Outline 0.35 mm, rings, beads, rods and hangers 0.18 mm, crease, tape and strap edges 0.13 mm, seam and white rust 0.1 mm texture.", "Kontur 0,35 mm, Ringe, Sicken, Stangen und Schellen 0,18 mm, Beulenrand, Dichtband und Bandkanten 0,13 mm, Falz und Weißrost 0,1 mm Textur."),
        "overlays": T("Bundle ducts, run, hangers, straps, tape, timber, truck and frames are their own region cells; the supply-air jet leaves the far end of the run.", "Bündelrohre, Strang, Schellen, Bänder, Dichtband, Holz, Stapler und Rahmen sind eigene Regionenzellen; der Zuluftstrahl verlässt das hintere Ende des Strangs."),
    },
    100: {
        "silhouette": T("The same lot at 36 mm: run with bend and two rods in front of the three stepped bands, tee at the far end; end view with six rings, tee branch, knocked rim and the run beside, between the winch truck and the two lying frames.", "Derselbe Posten mit 36 mm: Strang mit Bogen und zwei Stangen vor den drei gestuften Bändern, T-Stück am hinteren Ende; Stirnansicht mit sechs Ringen, T-Abzweig, eingedrücktem Rand und dem Strang daneben, zwischen Windenstapler und den zwei liegenden Rahmen."),
        "retained": T("True walls, the lock seam as every second turn (250 mm), both dents as outline and crease, tape remnants, straps, wedges, clamp rings and rods.", "Wahre Wandstärken, der Wickelfalz als jede zweite Windung (250 mm), beide Beulen als Umriss und Rand, Dichtbandreste, Bänder, Keile, Schellenringe und Stangen."),
        "merged": T("Fittings are plain tubes without stop beads; the hanger is ring and rod without lugs; each hanger frame is one piece with its opening.", "Formstücke sind glatte Rohre ohne Anschlagsicken; die Schelle ist Ring und Stange ohne Laschen; jeder Hängerahmen ist ein Stück mit seiner Öffnung."),
        "omitted": T("Beads (8 mm), lugs (16 mm), white rust, the torn edge of the tape, shading strokes of the dent.", "Sicken (8 mm), Laschen (16 mm), Weißrost, die Risskante des Dichtbands, Schattenstriche der Beule."),
        "thinElements": T("Walls are filled rings under a 0.13 mm pen; straps are 0.18 mm strokes and rods 0.13 mm strokes in elevation and plan; the seam is a 0.1 mm stroke kept 7 mm inside the band.", "Wände sind gefüllte Ringe unter einer 0,13-mm-Feder; Bänder sind 0,18-mm-Striche und Stangen 0,13-mm-Striche in Ansicht und Draufsicht; der Falz ist ein 0,1-mm-Strich, 7 mm innerhalb des Bandes gehalten."),
        "hatching": T("No hatch; tones as at 1:50.", "Keine Schraffur; Grautöne wie bei 1:50."),
        "styles": T("Outline 0.25 mm, rings and rods 0.13 mm, straps 0.18 mm, seam 0.1 mm texture.", "Kontur 0,25 mm, Ringe und Stangen 0,13 mm, Bänder 0,18 mm, Falz 0,1 mm Textur."),
        "overlays": T("The same eight region cells as at 1:50.", "Dieselben acht Regionenzellen wie bei 1:50."),
    },
    200: {
        "silhouette": T("18 mm on paper: the run with its bend and rods before three stepped bands, the tee stub at the far end; six rings in the end view, the run and the wedges beside, the winch truck behind and the lying frames in front.", "18 mm auf Papier: der Strang mit Bogen und Stangen vor drei gestuften Bändern, der T-Stutzen am hinteren Ende; sechs Ringe in der Stirnansicht, daneben Strang und Keile, dahinter der Windenstapler und davor die liegenden Rahmen."),
        "retained": T("Round hollow ducts, tee with branch, sleeves as stubs, bend, straps, wedges, hangers, winch truck and hanger frames.", "Runde hohle Rohre, T-Stück mit Abzweig, Muffen als Stutzen, Bogen, Bänder, Keile, Schellen, Windenstapler und Hängerahmen."),
        "merged": T("The clamp ring is widened from 25 to 30 mm, the smallest feature of the scale.", "Der Schellenring ist von 25 auf 30 mm verbreitert, das kleinste Merkmal des Maßstabs."),
        "omitted": T("Both dents (18 and 22 mm deep), lock seam, tape, beads, lugs, white rust.", "Beide Beulen (18 und 22 mm tief), Wickelfalz, Dichtband, Sicken, Laschen, Weißrost."),
        "thinElements": T("Walls are filled rings of true thickness, which is invisible on paper (0.003 mm); a 0.1 mm line therefore runs along each of the six duct ends in the end view, 4 mm inside the outside. Straps and rods are 0.1 mm strokes.", "Wände sind gefüllte Ringe wahrer Dicke, die auf Papier unsichtbar ist (0,003 mm); in der Stirnansicht läuft deshalb an jedem der sechs Rohrenden eine 0,1-mm-Linie, 4 mm innerhalb der Außenseite. Bänder und Stangen sind 0,1-mm-Striche."),
        "hatching": T("No hatch; three duct tones, dark fittings, grey timber.", "Keine Schraffur; drei Rohrtöne, dunkle Formstücke, graues Holz."),
        "styles": T("Outline 0.18 mm, rings, straps and rods 0.1 mm.", "Kontur 0,18 mm, Ringe, Bänder und Stangen 0,1 mm."),
        "overlays": T("Region cells as at 1:50; the tape region has no cell at this scale.", "Regionenzellen wie bei 1:50; die Dichtbandregion hat in diesem Maßstab keine Zelle."),
    },
    500: {
        "silhouette": T("7 mm on paper: one long block with the tee stub at one end and the low run with its upturned bend in front; the end view is the rounded triangle that the six ducts of the pyramid fill, with the run beside it on the bearer, the portal of the winch truck behind and the two lying frames in front.", "7 mm auf Papier: ein langer Block mit dem T-Stutzen an einem Ende und davor der niedrige Strang mit seinem aufwärts gedrehten Bogen; die Stirnansicht ist das gerundete Dreieck, das die sechs Rohre der Pyramide füllen, mit dem Strang daneben auf dem Unterleger, dahinter das Portal des Windenstaplers und davor die zwei liegenden Rahmen."),
        "retained": T("The 3-2-1 pyramid of the three diameters, the lone run, the bend, the tee with its branch, the two bearers, the hangers as bars, the truck and the two frames.", "Die 3-2-1-Pyramide der drei Durchmesser, der einzelne Strang, der Bogen, das T-Stück mit Abzweig, die zwei Unterleger, die Schellen als Stäbe, der Stapler und die zwei Rahmen."),
        "merged": T("The six strapped ducts are one filled block in their common hull: the spaces between them (65 to 129 mm) are below the printable gap. Run, tee and bend are drawn filled, because a 0.5 mm wall is a thousandth of a millimetre on paper (the stated widening of the wall to the full section). Ring and rod of a hanger are one bar widened to 75 mm, the frame planks are thickened from 40 to 75 mm and the truck sections widened from 60 to 75 mm.", "Die sechs umreiften Rohre sind ein gefüllter Block in ihrer gemeinsamen Hülle: die Zwischenräume (65 bis 129 mm) liegen unter dem druckbaren Abstand. Strang, T-Stück und Bogen sind gefüllt gezeichnet, weil eine Wand von 0,5 mm ein Tausendstel Millimeter auf Papier ist (die erklärte Verbreiterung der Wand auf den vollen Querschnitt). Ring und Stange einer Schelle sind ein auf 75 mm verbreiterter Stab, die Rahmenbohlen sind von 40 auf 75 mm verdickt und die Staplerprofile von 60 auf 75 mm verbreitert."),
        "omitted": T("Wedges (50 and 75 mm), sleeves (54 mm), straps, tape, dents, seam, white rust, wheels and ground legs of the truck: all below the 75 mm feature.", "Keile (50 und 75 mm), Muffen (54 mm), Bänder, Dichtband, Beulen, Falz, Weißrost, Räder und Radarme des Staplers: alle unter dem Merkmal von 75 mm."),
        "thinElements": T("None: every shape is filled and at least 0.15 mm of paper across.", "Keine: jede Form ist gefüllt und mindestens 0,15 mm auf Papier breit."),
        "hatching": T("No hatch; duct tones and grey timber.", "Keine Schraffur; Rohrtöne und graues Holz."),
        "styles": T("Outline 0.13 mm only.", "Nur Kontur 0,13 mm."),
        "overlays": T("Bundle, run, hanger, timber, truck and frame cells; straps and tape have no cell at this scale.", "Zellen für Bündel, Strang, Schellen, Holz, Stapler und Rahmen; Bänder und Dichtband haben in diesem Maßstab keine Zelle."),
    },
}

VOL_DECISIONS = {
    50: [
        T("Body: every duct is a hollow prism of 48 chords with its true wall (0.6 mm for DN 315, 0.5 mm for DN 250 and DN 160), 3.00 m long: three DN 315 on the bearers, two DN 250 in their valleys, one DN 160 at the apex. The right DN 315 carries a dent of 18 mm in its flank between 1.05 and 1.55 m and the right DN 250 an end knocked in by 22 mm over its last 0.22 m; both are triangle shells of 24 chords joined to the round lengths.", "Körper: jedes Rohr ist ein hohles Prisma mit 48 Sehnen und seiner wahren Wand (0,6 mm bei DN 315, 0,5 mm bei DN 250 und DN 160), 3,00 m lang: drei DN 315 auf den Unterlegern, zwei DN 250 in ihren Mulden, ein DN 160 an der Spitze. Das rechte DN 315 trägt zwischen 1,05 und 1,55 m eine 18 mm tiefe Beule in der Flanke, das rechte DN 250 ein auf den letzten 0,22 m um 22 mm eingedrücktes Ende; beide sind Dreiecksschalen mit 24 Sehnen, an die runden Längen angeschlossen."),
        T("Fittings: the tee DN 250/160 is plugged 40 mm into the left DN 250 (body 340 mm, two stop beads, branch cut to the saddle of the body and standing 215 mm above the axis with its own bead); a sleeve with a centre bead sits in the far end of the middle DN 315 and one in the near end of the left DN 315. Two PET straps of 16 x 0.8 mm run round the hull of the six ducts; three tape remnants are 1 mm sheets on their ducts.", "Formstücke: das T-Stück DN 250/160 steckt 40 mm im linken DN 250 (Körper 340 mm, zwei Anschlagsicken, Abzweig auf den Sattel des Körpers geschnitten und 215 mm über der Achse endend, mit eigener Sicke); eine Muffe mit Mittelsicke steckt im hinteren Ende des mittleren DN 315 und eine im vorderen Ende des linken DN 315. Zwei PET-Bänder von 16 x 0,8 mm laufen um die Hülle der sechs Rohre; drei Dichtbandreste sind 1-mm-Bleche auf ihren Rohren."),
        T("Run: the DN 160 duct lies beside the pyramid between two wedges; the pressed 90 degree bend (centre radius 160 mm) is one shell plugged 40 mm into its near end and turned up, with two stop beads. Two clamp rings of 25 x 2 mm with two bolted lugs each sit at 0.60 and 2.40 m, each with 170 mm of cut M8 rod standing on it. Thermal and structure lists refer to these solids.", "Strang: das Rohr DN 160 liegt neben der Pyramide zwischen zwei Keilen; der gepresste 90-Grad-Bogen (Achsradius 160 mm) ist eine Schale, 40 mm in das vordere Ende gesteckt und nach oben gedreht, mit zwei Anschlagsicken. Zwei Schellenringe 25 x 2 mm mit je zwei verschraubten Laschen sitzen bei 0,60 und 2,40 m, auf jedem stehen 170 mm abgetrennte Gewindestange M8. Thermik- und Tragwerksliste verweisen auf diese Körper."),
        T("Timber: two bearers of 80 x 80 x 1450 mm, each with four softwood wedges (180 x 75 mm under the outer DN 315, 120 x 50 mm at the run) whose slope of 5 in 12 is tangent to its duct.", "Holz: zwei Unterleger 80 x 80 x 1450 mm, jeder mit vier Nadelholzkeilen (180 x 75 mm unter den äußeren DN 315, 120 x 50 mm am Strang), deren Neigung von 5 zu 12 ihr Rohr berührt."),
        T("Yard aids: the hand winch truck has two masts 60 x 60 mm and 1.00 m high on ground legs, two ties, two wheels of 150 mm and a winch box; its carriage with two tines 100 x 50 mm lies under the bottom row and rises with the bundle. Two hanger frames of planks 80 x 40 mm, 0.52 m wide and 2.59 m high, lie on each other beside the run; tilted up on their sills they stand 1.80 m apart, and the cut hanger rods end at their heads.", "Hilfsmittel des Lagers: der Handwindenstapler hat zwei Masten 60 x 60 mm von 1,00 m Höhe auf Radarmen, zwei Riegel, zwei Räder von 150 mm und einen Windenkasten; sein Hubschlitten mit zwei Zinken 100 x 50 mm liegt unter der unteren Lage und steigt mit dem Bündel. Zwei Hängerahmen aus Bohlen 80 x 40 mm, 0,52 m breit und 2,59 m hoch, liegen aufeinander neben dem Strang; auf ihren Schwellen hochgekippt stehen sie 1,80 m auseinander, und die abgetrennten Schellenstangen enden an ihren Kopfhölzern."),
    ],
    100: [
        T("Body: hollow ducts in 32 chords with their true wall; the two dents are shells of 16 chords with five and three stations. Tee, sleeves and bend are plain tubes: beads of 8 mm are below the 15 mm feature.", "Körper: hohle Rohre mit 32 Sehnen und wahrer Wand; die zwei Beulen sind Schalen mit 16 Sehnen und fünf bzw. drei Stationen. T-Stück, Muffen und Bogen sind glatte Rohre: Sicken von 8 mm liegen unter dem Merkmal von 15 mm."),
        T("Hangers are ring and rod, the 16 mm lugs are left out; straps and rods keep their true section as declared slender parts, the tape remnants as declared sheets.", "Schellen sind Ring und Stange, die 16-mm-Laschen entfallen; Bänder und Stangen behalten ihren wahren Querschnitt als erklärte schlanke Teile, die Dichtbandreste als erklärte Bleche."),
        T("Thermal and structure lists refer to the body solids; wedges, bearers and truck as at 1:50, each hanger frame one piece with its opening.", "Thermik- und Tragwerksliste verweisen auf die Körper; Keile, Unterleger und Stapler wie bei 1:50, jeder Hängerahmen ein Stück mit seiner Öffnung."),
    ],
    200: [
        T("Body: round hollow ducts in 24 chords with their true wall; dents of 18 and 22 mm are below the 30 mm feature and left out, so each duct is one prism. Tee with a branch of 12 chords, sleeves as 94 mm tubes, bend as a shell of 12 chords and three arc segments.", "Körper: runde hohle Rohre mit 24 Sehnen und wahrer Wand; Beulen von 18 und 22 mm liegen unter dem Merkmal von 30 mm und entfallen, jedes Rohr ist ein Prisma. T-Stück mit Abzweig aus 12 Sehnen, Muffen als 94-mm-Rohre, Bogen als Schale mit 12 Sehnen und drei Bogensegmenten."),
        T("The clamp ring is widened from 25 to 30 mm; rods and straps stay true as slender parts; the tape remnants exist only in the thermal list as sheets.", "Der Schellenring ist von 25 auf 30 mm verbreitert; Stangen und Bänder bleiben als schlanke Teile wahr; die Dichtbandreste gibt es nur in der Thermikliste als Bleche."),
        T("Truck and hanger frames keep their true sections (60 mm, 80 x 40 mm); the wheels have 12 chords. Structure refers to the body solids.", "Stapler und Hängerahmen behalten ihre wahren Querschnitte (60 mm, 80 x 40 mm); die Räder haben 12 Sehnen. Das Tragwerk verweist auf die Körper."),
    ],
    500: [
        T("Body: the strapped pyramid is one solid prism in the convex hull of its six ducts (16 chords each), the run a solid bar of 16 chords at its true diameter (the stated widening: walls are drawn as the full section, the ends are closed), the tee as a solid 300 mm stub with an eight-sided branch, the bend as a solid elbow of eight chords, two bearers. Each hanger is one bar of 75 x 75 mm from the run to its rod end, set under the middle of the frame head; the frames are 75 mm thick instead of 40 mm, the truck is a portal of 75 mm bars with a fork of 75 mm. Wedges, sleeves, straps, tape, wheels and ground legs are below the 75 mm feature and left out.", "Körper: die umreifte Pyramide ist ein volles Prisma in der konvexen Hülle ihrer sechs Rohre (je 16 Sehnen), der Strang ein voller Stab mit 16 Sehnen in seinem wahren Durchmesser (die erklärte Verbreiterung: Wände sind als voller Querschnitt gezeichnet, die Enden sind geschlossen), das T-Stück als voller 300-mm-Stutzen mit achteckigem Abzweig, der Bogen als voller Krümmer mit acht Sehnen, zwei Unterleger. Jede Schelle ist ein Stab von 75 x 75 mm vom Strang bis zum Stangenende, unter die Mitte des Kopfholzes gesetzt; die Rahmen sind 75 statt 40 mm dick, der Stapler ist ein Portal aus 75-mm-Stäben mit einer Gabel von 75 mm. Keile, Muffen, Bänder, Dichtband, Räder und Radarme liegen unter dem Merkmal von 75 mm und entfallen."),
        T("Thermal: the list keeps the true hollow shells of ducts, tee and bend, the hanger rods, the straps and the tape remnants (widened from 50 to 75 mm, the smallest feature), because the exchange surface of an open tube is both faces of its wall.", "Thermik: die Liste behält die wahren hohlen Schalen von Rohren, T-Stück und Bogen, die Schellenstangen, die Bänder und die Dichtbandreste (von 50 auf 75 mm verbreitert, das kleinste Merkmal), weil die Austauschfläche eines offenen Rohrs beide Seiten seiner Wand ist."),
        T("Structure refers to the body solids.", "Das Tragwerk verweist auf die Körper."),
    ],
}

# ----------------------------------------------------------------------------- materials, rig, anchors

MATERIALS = [
    {"id": GS, "title": T("Hot-dip galvanised sheet steel Z275, dulled, with white-rust blooms", "Feuerverzinktes Stahlblech Z275, stumpf geworden, mit Weißrostblüten"), "emissivity": 0.3, "solarAbsorptivity": 0.65, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "authored-estimate", "reference": "en-10346"},
    {"id": PET, "title": T("PET strapping 16 x 0.8 mm, black", "PET-Umreifungsband 16 x 0,8 mm, schwarz"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": RHO_PET, "conductivityWmK": 0.24, "specificHeatJKgK": 1200, "elasticModulusPa": 10000000000, "source": "authored-estimate", "reference": "en-13394"},
    {"id": TAPE, "title": T("Remnants of grey fabric sealing tape, brittle", "Reste von grauem Gewebedichtband, versprödet"), "emissivity": 0.9, "solarAbsorptivity": 0.75, "densityKgM3": 950, "conductivityWmK": 0.2, "specificHeatJKgK": 1500, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": TRUCK_STEEL, "title": T("Painted steel sections of the hand winch truck, scuffed", "Lackierte Stahlprofile des Handwindenstaplers, abgewetzt"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": TB, "title": T("Yard softwood of bearers, wedges and hanger frames, weathered grey", "Lagerholz der Unterleger, Keile und Hängerahmen, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "source": "authored-estimate", "reference": "en-iso-10456"},
]


def sci(x):
    """🔬️ Six significant digits."""
    return float(f"{x:.6e}")


def bearer_bone(k):
    """🪵️ One bearer bone with its four wedges."""
    c = "ab"[k]
    return {"id": f"bearer-{c}", "parent": "yard", "title": T(f"Squared-timber bearer {c.upper()} with its four wedges", f"Kantholz-Unterleger {c.upper()} mit seinen vier Keilen"), "x": X_BEAR[k], "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
            "mass": {"kg": r6(M_BEARER_BONE), "comX": 0, "comY": 0.045, "distribution": "point", "source": "authored-estimate", "reference": "en-iso-10456"}}


def frame_bone(f, rest, lo, hi):
    """🚪️ One hanger frame, hinged at its sill: flat on the yard at rest, upright when reinstalled."""
    n = f[-1].upper()
    return {"id": f, "parent": "yard", "title": T(f"Timber hanger frame {n} (tilts up on its sill)", f"Hängerahmen {n} aus Holz (kippt über seine Schwelle hoch)"), "x": r6(FRAME_X[f]), "y": 0, "z": FRAME_Z, "angleDeg": rest, "lengthM": r6(FRAME_H), "joint": {"type": "revolute", "minDeg": lo, "maxDeg": hi},
            "mass": {"kg": r6(M_FRAME), "comX": r6(FRAME_H / 2), "comY": r6(sum(FRAME_V[f]) / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-iso-10456"},
            "section": {"areaM2": sci(2 * PLANK * FRAME_T), "secondMomentM4": sci(2 * PLANK * FRAME_T ** 3 / 12), "extremeFibreM": FRAME_T / 2, "material": TB, "title": T("Two planks 80 x 40 mm", "Zwei Bohlen 80 x 40 mm")}}


def com(parts):
    """🎯️ Mass centre (y, z) of parts (mass, y, z)."""
    total = sum(p[0] for p in parts)
    return tuple(r6(sum(p[0] * p[i] for p in parts) / total) for i in (1, 2))


BONES = [
    {"id": "yard", "parent": None, "title": T("Yard ground (massless reference)", "Lagerplatzboden (masseloser Bezug)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    bearer_bone(0),
    bearer_bone(1),
    {"id": "bundle", "parent": "yard", "title": T("Strapped pyramid: three DN 315, two DN 250, one DN 160, tee, two sleeves, two straps (lifts vertically)", "Umreifte Pyramide: drei DN 315, zwei DN 250, ein DN 160, T-Stück, zwei Muffen, zwei Bänder (hebt sich senkrecht)"), "x": 0, "y": YB, "angleDeg": 0, "lengthM": L,
     "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.5}, "mass": {"kg": r6(M_BUNDLE), "comX": r6(COM_BUNDLE[0]), "comY": r6(COM_BUNDLE[1]), "distribution": "uniform", "source": "authored-estimate", "reference": "en-1506"},
     "section": {"areaM2": sci(A_BUNDLE), "secondMomentM4": sci(I_BUNDLE), "extremeFibreM": R3, "material": GS, "title": T("Six spiral ducts side by side, not composite", "Sechs Wickelfalzrohre nebeneinander, nicht verbunden")}},
    {"id": "run", "parent": "yard", "title": T("Lone run: DN 160 duct with bend and two ring hangers (rises into the hanger frames)", "Einzelner Strang: Rohr DN 160 mit Bogen und zwei Rohrschellen (steigt in die Hängerahmen)"), "x": 0, "y": YB, "z": ZR, "angleDeg": 0, "lengthM": L,
     "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.2, "swayMinM": -0.7, "swayMaxM": 0}, "mass": {"kg": r6(M_RUN), "comX": r6(COM_RUN[0]), "comY": r6(COM_RUN[1]), "distribution": "uniform", "source": "authored-estimate", "reference": "en-1506"},
     "section": {"areaM2": sci(A_RUN), "secondMomentM4": sci(I_RUN), "extremeFibreM": R1, "material": GS, "title": T("Spiral duct DN 160, 0.5 mm", "Wickelfalzrohr DN 160, 0,5 mm")}},
    {"id": "truck", "parent": "yard", "title": T("Hand winch truck: masts, ground legs, wheels, winch (stands still)", "Handwindenstapler: Masten, Radarme, Räder, Winde (steht still)"), "x": TRUCK_X, "y": 0, "z": TRUCK_Z, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"},
     "mass": {"kg": r6(M_TRUCK), "comX": 0, "comY": com(TRUCK_PARTS)[0], "distribution": "point", "source": "authored-estimate", "reference": "en-iso-10456"}},
    {"id": "fork", "parent": "truck", "title": T("Carriage with two tines (lifts vertically)", "Hubschlitten mit zwei Zinken (hebt sich senkrecht)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.7},
     "mass": {"kg": r6(M_FORK), "comX": 0, "comY": com(FORK_PARTS)[0], "distribution": "point", "source": "authored-estimate", "reference": "en-iso-10456"}},
    frame_bone("frame-a", 0, 0, 90),
    frame_bone("frame-b", 180, -90, 0),
]

ANCHORS = [
    {"id": "bearer-a-ground", "bone": "bearer-a", "x": 0, "y": 0, "z": BEARER_Z, "kind": "contact", "title": T("Near bearer on the yard ground", "Vorderer Unterleger auf dem Lagerplatz"), "support": "contact", "footprintLengthM": BEARER, "footprintWidthM": BEARER_L},
    {"id": "bearer-b-ground", "bone": "bearer-b", "x": 0, "y": 0, "z": BEARER_Z, "kind": "contact", "title": T("Far bearer on the yard ground", "Hinterer Unterleger auf dem Lagerplatz"), "support": "contact", "footprintLengthM": BEARER, "footprintWidthM": BEARER_L},
    {"id": "truck-ground-a", "bone": "truck", "x": r6(FORK_X[0] - TRUCK_X), "y": 0, "z": -0.55, "kind": "contact", "title": T("Near ground leg of the winch truck", "Vorderer Radarm des Windenstaplers"), "support": "contact", "footprintLengthM": MAST, "footprintWidthM": 1.1},
    {"id": "truck-ground-b", "bone": "truck", "x": r6(FORK_X[1] - TRUCK_X), "y": 0, "z": -0.55, "kind": "contact", "title": T("Far ground leg of the winch truck", "Hinterer Radarm des Windenstaplers"), "support": "contact", "footprintLengthM": MAST, "footprintWidthM": 1.1},
    {"id": "frames-ground", "bone": "yard", "x": r6((sum(FRAME_X.values())) / 2), "y": 0, "z": FRAME_Z, "kind": "contact", "title": T("The two hanger frames lying flat on the yard", "Die zwei flach auf dem Lagerplatz liegenden Hängerahmen"), "support": "contact", "footprintLengthM": 3.0, "footprintWidthM": FRAME_W},
    {"id": "frame-a-foot", "bone": "frame-a", "x": 0, "y": r6(FRAME_T / 2), "kind": "contact", "title": T("Sill of hanger frame A, screwed to the floor", "Schwelle des Hängerahmens A, am Boden verschraubt"), "support": "contact", "footprintLengthM": FRAME_T, "footprintWidthM": FRAME_W},
    {"id": "frame-b-foot", "bone": "frame-b", "x": 0, "y": r6(-1.5 * FRAME_T), "kind": "contact", "title": T("Sill of hanger frame B, screwed to the floor", "Schwelle des Hängerahmens B, am Boden verschraubt"), "support": "contact", "footprintLengthM": FRAME_T, "footprintWidthM": FRAME_W},
    {"id": "hanger-a", "bone": "run", "x": X_HANGER[0], "y": r6(ROD_TOP), "kind": "attachment", "title": T("Top of the first cut rod, bolted to the head of frame A", "Oberes Ende der ersten abgetrennten Stange, am Kopfholz des Rahmens A verschraubt")},
    {"id": "hanger-b", "bone": "run", "x": X_HANGER[1], "y": r6(ROD_TOP), "kind": "attachment", "title": T("Top of the second cut rod, bolted to the head of frame B", "Oberes Ende der zweiten abgetrennten Stange, am Kopfholz des Rahmens B verschraubt")},
    {"id": "outlet", "bone": "run", "x": L, "y": R1, "kind": "emitter", "title": T("Centre of the open far end of the run", "Mitte des offenen hinteren Strangendes")},
]

# ----------------------------------------------------------------------------- thermal

CONTACT = r6(2 * BEARER * BEARER_L / AREA["timber"])
CAP_SHEET = round(RHO_ST * 460 * T1 / 2)
CIRCUIT = {"key": "airflow", "rows": [{"v": 0.5, "supplyTempC": SUPPLY_C, "returnTempC": RETURN_HALF}, {"v": 1, "supplyTempC": SUPPLY_C, "returnTempC": RETURN_FULL}], "flowPosition": 0.5, "filmM2KW": 0.05}


def binding(level):
    """🌤️ The thermal binding of a pose: everything in the unlit hall, the bearers on the floor, the air flow at its level."""
    regions = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in AREA}
    regions["timber"] = {"exposedFraction": r6(1 - CONTACT), "sunlitFraction": 0, "contact": {"fraction": CONTACT, "tempC": 18}}
    return {"operating": {"airflow": level}, "regions": regions, "emitters": {"supply-air": level}}


def region(rid, en, de, material, length_m, geometry, cap, reference, **extra):
    """🌡️ One thermal region."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(AREA[rid], 3), "characteristicLengthM": length_m, "geometry": geometry, "skyViewFactor": 0.2, "layers": [], "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": reference}
    out.update(extra)
    return out


THERMAL = {
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": 19, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "airflow", "title": T("Supply air through the reinstalled run", "Zuluft durch den wiedereingebauten Strang"), "levels": [
            {"v": 0, "title": T("Fan off, stored or still", "Ventilator aus, gelagert oder stehend")},
            {"v": 0.5, "title": T(f"Half flow, {FLOW_M3S * 1800:.0f} m3/h at {SUPPLY_C:.0f} degC", f"Halber Strom, {FLOW_M3S * 1800:.0f} m3/h bei {SUPPLY_C:.0f} °C")},
            {"v": 1, "title": T(f"Design flow, {FLOW_M3S * 3600:.0f} m3/h at {SUPPLY_C:.0f} degC ({VELOCITY:.0f} m/s)", f"Auslegungsstrom, {FLOW_M3S * 3600:.0f} m3/h bei {SUPPLY_C:.0f} °C ({VELOCITY:.0f} m/s)")}]},
    ],
    "regions": [
        region("bundle-ducts", "Six strapped ducts with tee and sleeves, both faces of the sheet", "Sechs umreifte Rohre mit T-Stück und Muffen, beide Blechseiten", GS, 0.25, "cylinder", CAP_SHEET, "en-10346", ratedPowerW=0, ratedPowerBasis="passive"),
        region("run-duct", "Run DN 160 with its bend, both faces of the sheet", "Strang DN 160 mit seinem Bogen, beide Blechseiten", GS, 0.16, "cylinder", round(RHO_ST * 460 * T1), "en-10346", model="hydronic", hydronic=CIRCUIT,
               layers=[{"id": "sheet", "title": T("Galvanised sheet steel 0.5 mm", "Verzinktes Stahlblech 0,5 mm"), "kind": "metal", "material": GS, "thicknessM": T1, "resistanceM2KW": r6(T1 / 50), "heatCapacityJM2K": round(RHO_ST * 460 * T1), "source": "literature", "reference": "en-10346"}]),
        region("run-hangers", "Two clamp rings with lugs and cut rods", "Zwei Schellenringe mit Laschen und abgetrennten Stangen", GS, 0.025, "vertical-plate", round(RHO_ST * 460 * RING_T / 2), "en-12236"),
        region("straps", "Two PET straps", "Zwei PET-Umreifungsbänder", PET, STRAP_W, "vertical-plate", round(RHO_PET * 1200 * STRAP_T / 2), "en-13394"),
        region("tape", "Three remnants of sealing tape", "Drei Dichtbandreste", TAPE, 0.05, "vertical-plate", round(950 * 1500 * TAPE_T), "en-iso-10456"),
        region("truck", "Hand winch truck with its fork", "Handwindenstapler mit seiner Gabel", TRUCK_STEEL, MAST, "vertical-plate", round(RHO_ST * 460 * 0.004), "en-iso-10456"),
        region("frames", "Two timber hanger frames", "Zwei Hängerahmen aus Holz", TB, PLANK, "vertical-plate", 12000, "en-iso-13786"),
        region("timber", "Two bearers with eight wedges", "Zwei Unterleger mit acht Keilen", TB, BEARER, "vertical-plate", 18000, "en-iso-13786"),
    ],
    "emitters": [
        {"id": "supply-air", "kind": "vent", "title": T("Supply air leaving the open end of the run", "Zuluft am offenen Ende des Strangs"), "anchor": "outlet", "directionDeg": 0, "diameterM": 0.16, "operatingKey": "airflow", "volumeFlowM3S": r6(FLOW_M3S), "temperatureRiseK": r6(RETURN_FULL - ROOM_C), "source": "authored-estimate", "reference": "recknagel-2019"},
    ],
    "assumptions": [
        T(f"Stored and lifted, everything has the {ROOM_C:.0f} degC of the hall. Reinstalled, the run carries {FLOW_M3S * 3600:.0f} m3/h of supply air at {SUPPLY_C:.0f} degC ({VELOCITY:.0f} m/s in DN 160, the upper end of quiet branch ducts). The air stream is the circuit of the model: the uninsulated sheet takes its temperature through an air-side film of 0.05 m2K/W and loses about 90 W to the room, which cools the air by 0.9 K at design flow and 1.8 K at half flow.", f"Gelagert und gehoben hat alles die {ROOM_C:.0f} °C der Halle. Wiedereingebaut führt der Strang {FLOW_M3S * 3600:.0f} m3/h Zuluft mit {SUPPLY_C:.0f} °C ({VELOCITY:.0f} m/s in DN 160, die obere Grenze leiser Verteilleitungen). Der Luftstrom ist der Kreis des Modells: das ungedämmte Blech übernimmt seine Temperatur über einen luftseitigen Film von 0,05 m2K/W und verliert etwa 90 W an den Raum, was die Luft bei Auslegungsstrom um 0,9 K und bei halbem Strom um 1,8 K abkühlt."),
        T("A duct is a passive component and draws no power (passive, 0 W); the fan belongs to the plant. Shown alone, the supply air leaves the open end as a free jet; the bend at the other end is where the riser joins.", "Ein Rohr ist ein passives Bauteil und nimmt keine Leistung auf (passiv, 0 W); der Ventilator gehört zur Anlage. Allein dargestellt verlässt die Zuluft das offene Ende als Freistrahl; am Bogen des anderen Endes schließt die Steigleitung an."),
        T("Dulled galvanising with white rust (zinc hydroxide carbonate) is taken with an emissivity of 0.3 against about 0.1 for bright new zinc; an authored estimate guided by published tables. Open tubes exchange on both faces of the wall, so the areas count inside and outside; each face carries half the heat of the sheet.", "Stumpfe Verzinkung mit Weißrost (Zinkhydroxidkarbonat) ist mit einem Emissionsgrad von 0,3 angesetzt, gegenüber etwa 0,1 für blankes neues Zink; eine Schätzung nach veröffentlichten Tabellen. Offene Rohre tauschen auf beiden Wandseiten aus, die Flächen zählen daher innen und außen; jede Seite trägt die halbe Wärme des Blechs."),
    ],
}

# ----------------------------------------------------------------------------- poses, clips, structure


def ground_load(k, newtons, en, de):
    """🟫️ The known yard reaction under one bearer, applied as a load where the asset is two separately supported bodies."""
    return {"id": f"yard-under-bearer-{'ab'[k]}", "kind": "carried", "title": T(f"Yard ground under bearer {'AB'[k]}: {newtons:.0f} N ({en})", f"Lagerplatz unter Unterleger {'AB'[k]}: {newtons:.0f} N ({de})"), "anchor": f"bearer-{'ab'[k]}-ground", "fxN": 0, "fyN": round(newtons, 2), "source": "authored-estimate", "reference": "en-1506"}


def aid_load(lid, anchor, newtons, en, de):
    """🟫️ The known floor reaction under a yard aid that stands apart in the pose."""
    return {"id": lid, "kind": "carried", "title": T(f"{en}: {newtons:.0f} N", f"{de}: {newtons:.0f} N"), "anchor": anchor, "fxN": 0, "fyN": round(newtons, 2), "source": "authored-estimate", "reference": "en-iso-10456"}


TRUCK_GROUND = [aid_load(f"yard-under-truck-{c}", f"truck-ground-{c}", G * (M_TRUCK + M_FORK) / 2, f"Yard ground under leg {c.upper()} of the unloaded truck", f"Lagerplatz unter Radarm {c.upper()} des leeren Staplers") for c in "ab"]
FRAMES_GROUND = [aid_load("yard-under-frames", "frames-ground", G * 2 * M_FRAME, "Yard ground under the two lying frames", "Lagerplatz unter den zwei liegenden Rahmen")]
LIFT_GROUND = FRAMES_GROUND + [ground_load(k, STAY_LIFT[k], "bearers, wedges and run left behind", "zurückgebliebene Unterleger, Keile und Strang") for k in (0, 1)]
REIN_GROUND = TRUCK_GROUND + [ground_load(k, STAY_REIN[k], "the bundle left in the yard", "das im Lager verbliebene Bündel") for k in (0, 1)]
GROUND = ["bearer-a-ground", "bearer-b-ground"]
TRUCK = ["truck-ground-a", "truck-ground-b"]
FEET = ["frame-a-foot", "frame-b-foot"]
UP = {"run": {"dy": INSTALL, "dz": r6(FRAME_Z - ZR)}, "frame-a": {"angleDeg": 90}, "frame-b": {"angleDeg": -90}}

POSES = [
    {"id": "stored", "title": T("Stored on bearers", "Auf Unterlegern gelagert"), "description": T("Three DN 315, two DN 250 and one DN 160 lie strapped as a pyramid on two squared timbers between wedges, the tee still plugged into one DN 250 and a sleeve in two duct ends; beside them the DN 160 run with its bend and its two ring hangers, wedged on the same timbers. The hand winch truck stands behind with its tines under the bottom row, and the two timber hanger frames lie flat in front.", "Drei DN 315, zwei DN 250 und ein DN 160 liegen als Pyramide umreift auf zwei Kanthölzern zwischen Keilen, das T-Stück steckt noch in einem DN 250 und je eine Muffe in zwei Rohrenden; daneben der Strang DN 160 mit seinem Bogen und seinen zwei Rohrschellen, auf denselben Hölzern verkeilt. Der Handwindenstapler steht dahinter, die Zinken unter der unteren Lage, und die zwei Hängerahmen aus Holz liegen flach davor."), "bones": {}, "ground": "authored", "contacts": GROUND, "thermal": binding(0), "loads": TRUCK_GROUND + FRAMES_GROUND},
    {"id": "gripped", "key": True, "title": T("Forks under the bundle", "Gabel unter dem Bündel"), "description": T("The two tines of the winch truck between the bearers take the weight of the pyramid; nothing has moved yet.", "Die zwei Zinken des Windenstaplers zwischen den Unterlegern übernehmen das Gewicht der Pyramide; noch hat sich nichts bewegt."), "bones": {}, "ground": "authored", "contacts": TRUCK, "thermal": binding(0), "loads": LIFT_GROUND},
    {"id": "lifted", "title": T("Lifted on the winch truck", "Auf dem Windenstapler angehoben"), "description": T(f"The strapped pyramid of {M_BUNDLE:.0f} kg rides {LIFT:.2f} m above the bearers on the two tines of the hand winch truck, 0.60 m apart, whose legs stand on the yard; bearers, wedges, run and frames stay behind.", f"Die umreifte Pyramide von {M_BUNDLE:.0f} kg liegt {LIFT:.2f} m über den Unterlegern auf den zwei Zinken des Handwindenstaplers im Abstand 0,60 m, dessen Radarme auf dem Lagerplatz stehen; Unterleger, Keile, Strang und Rahmen bleiben zurück.".replace(f"{LIFT:.2f}", f"{LIFT:.2f}".replace(".", ","))), "bones": {"bundle": {"dy": LIFT}, "fork": {"dy": LIFT}}, "ground": "authored", "contacts": TRUCK, "thermal": binding(0), "loads": LIFT_GROUND},
    {"id": "reinstalled", "title": T("Reinstalled on its ring hangers, supply air flowing", "An seinen Rohrschellen wiedereingebaut, Zuluft strömt"), "description": T(f"The run hangs {INSTALL:.2f} m higher on its two ring hangers 1.80 m apart in the two timber frames, which have been tilted up on their sills and screwed to the floor; its bend is turned up to the riser, and it carries {FLOW_M3S * 3600:.0f} m3/h of supply air at {SUPPLY_C:.0f} degC that leaves the open end as a jet; the bundle stays in the yard.", f"Der Strang hängt {INSTALL:.2f} m höher an seinen zwei Rohrschellen im Abstand 1,80 m in den zwei Holzrahmen, die auf ihren Schwellen hochgekippt und am Boden verschraubt sind; sein Bogen ist nach oben zur Steigleitung gedreht, und er führt {FLOW_M3S * 3600:.0f} m3/h Zuluft mit {SUPPLY_C:.0f} °C, die das offene Ende als Strahl verlässt; das Bündel bleibt im Lager.".replace(f"{INSTALL:.2f}", f"{INSTALL:.2f}".replace(".", ","))), "bones": UP, "ground": "authored", "contacts": FEET, "thermal": binding(1), "loads": REIN_GROUND},
    {"id": "reinstalled-off", "title": T("Reinstalled, fan off", "Wiedereingebaut, Ventilator aus"), "description": T("The same place in the hanger frames with the fan off: the run hangs cold at room temperature and carries only itself.", "Derselbe Platz in den Hängerahmen bei abgeschaltetem Ventilator: der Strang hängt kalt bei Raumtemperatur und trägt nur sich selbst."), "bones": UP, "ground": "authored", "contacts": FEET, "thermal": binding(0), "loads": REIN_GROUND},
]

CLIPS = [
    {"id": "lift", "title": T("Lift off the bearers", "Abheben von den Unterlegern"), "description": T("The winch truck takes the weight of the strapped pyramid on its tines after one second and raises it 0.60 m; bearers, wedges, run and frames stay.", "Der Windenstapler übernimmt nach einer Sekunde das Gewicht der umreiften Pyramide auf seine Zinken und hebt sie 0,60 m an; Unterleger, Keile, Strang und Rahmen bleiben."), "durationS": 5, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "step"}, {"t": 1, "pose": "gripped", "ease": "smooth"}, {"t": 4.5, "pose": "lifted", "ease": "step"}, {"t": 5, "pose": "lifted", "ease": "step"}],
     "contacts": [{"anchor": "bearer-a-ground", "fromS": 0, "toS": 1}, {"anchor": "bearer-b-ground", "fromS": 0, "toS": 1}, {"anchor": "truck-ground-a", "fromS": 1, "toS": 5}, {"anchor": "truck-ground-b", "fromS": 1, "toS": 5}],
     "phases": [{"id": "tensioning", "fromS": 0, "toS": 1, "title": T("Winch taking up the slack", "Winde wird gespannt")}, {"id": "lifting", "fromS": 1, "toS": 4.5, "title": T("Lifting", "Anheben")}, {"id": "holding", "fromS": 4.5, "toS": 5, "title": T("Holding", "Halten")}],
     "events": [{"t": 1, "kind": "contact-off", "title": T("Bundle leaves the bearers", "Bündel verlässt die Unterleger"), "target": "bearer-a-ground"}], "tracks": []},
    {"id": "fan-start", "title": T("Fan start after reinstallation", "Ventilatorstart nach dem Wiedereinbau"), "description": T(f"The reinstalled run hangs cold; the fan starts after thirty seconds and runs up to the design flow in one minute, and the {SUPPLY_C:.0f} degC air warms the sheet within the next minutes while the jet builds up at the open end.", f"Der wiedereingebaute Strang hängt kalt; der Ventilator startet nach dreißig Sekunden und läuft in einer Minute auf den Auslegungsstrom hoch, die Luft mit {SUPPLY_C:.0f} °C erwärmt das Blech in den folgenden Minuten, während sich am offenen Ende der Strahl aufbaut."), "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in FEET],
     "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design flow", "Auslegungsstrom")}],
     "events": [{"t": 30, "kind": "operating", "title": T("Fan starts", "Ventilator startet"), "target": "airflow"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "airflow"}],
     "tracks": [{"target": "operating:airflow", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]},
                {"target": "emitter:supply-air", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]}]},
]

STRUCTURE = {
    "gravityMS2": G,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        T(f"Spiral ducts to EN 1506 of galvanised sheet DX51D+Z275 (EN 10346, yield at least 140 MPa): DN 315 with 0.6 mm, DN 250 and DN 160 with 0.5 mm. Mass per metre is the plain cylinder times {SEAM_FACTOR:.2f} for the four-fold lock seam: {duct_mass(R1, T1):.2f}, {duct_mass(R2, T2):.2f} and {duct_mass(R3, T3):.2f} kg/m. Fittings, hangers, straps and timber are section times density with allowances; all masses sum to the stated total.", f"Wickelfalzrohre nach EN 1506 aus verzinktem Blech DX51D+Z275 (EN 10346, Streckgrenze mindestens 140 MPa): DN 315 mit 0,6 mm, DN 250 und DN 160 mit 0,5 mm. Die Masse je Meter ist der glatte Zylinder mal {SEAM_FACTOR:.2f} für den vierfachen Wickelfalz: {duct_mass(R1, T1):.2f}, {duct_mass(R2, T2):.2f} und {duct_mass(R3, T3):.2f} kg/m. Formstücke, Schellen, Bänder und Holz sind Querschnitt mal Dichte mit Zuschlägen; alle Massen summieren sich zur angegebenen Gesamtmasse.".replace(".", ",").replace("DN 160 mit 0,5 mm,", "DN 160 mit 0,5 mm.").replace("EN 10346, ", "EN 10346, ")),
        T("Stored: pyramid and run rest on two bearers 2.00 m apart with 0.50 m overhangs. Lifted: two tines of the winch truck 0.60 m apart under the bottom row; the ground legs reach under the whole pyramid, so its mass centre lies between them and the masts. Reinstalled: two ring hangers 1.80 m apart on threaded rods in two timber frames that stand on their sills, within the 3 m usually allowed for this diameter; the run is a single-span beam with 0.60 m overhangs.", "Gelagert: Pyramide und Strang liegen auf zwei Unterlegern im Abstand 2,00 m mit 0,50 m Überstand. Gehoben: zwei Zinken des Windenstaplers im Abstand 0,60 m unter der unteren Lage; die Radarme reichen unter die ganze Pyramide, ihr Schwerpunkt liegt daher zwischen Radarmenden und Masten. Wiedereingebaut: zwei Rohrschellen im Abstand 1,80 m an Gewindestangen in zwei Holzrahmen, die auf ihren Schwellen stehen, innerhalb der für diesen Durchmesser üblichen 3 m; der Strang ist ein Einfeldträger mit 0,60 m Überstand."),
        T("The solver treats each pose as one rigid body on supports of equal stiffness. Where parts of the asset stand apart (bearers, winch truck, hanger frames), the statically determinate yard reactions under those that do not carry the subject of the pose are applied as known loads (yard-under-bearer, yard-under-truck, yard-under-frames), so that bearers, truck and frames carry exactly their own body.", "Der Löser behandelt jede Pose als einen starren Körper auf Auflagern gleicher Steifigkeit. Wo Teile des Assets für sich stehen (Unterleger, Windenstapler, Hängerahmen), werden die statisch bestimmten Bodenreaktionen unter denen, die den Gegenstand der Pose nicht tragen, als bekannte Lasten angesetzt (yard-under-bearer, yard-under-truck, yard-under-frames), damit Unterleger, Stapler und Rahmen genau ihren eigenen Körper tragen."),
    ],
    "clinical": False,
}

REFERENCES = [
    {"id": "en-1506", "citation": "EN 1506:2007 Ventilation for buildings, sheet metal air ducts and duct fittings with circular cross-section, dimensions: nominal sizes 160, 250 and 315 with their diameter tolerances, spigot and socket dimensions of fittings; wall thickness is not fixed by the standard (0.5 to 0.6 mm are manufacturer-typical for these sizes)."},
    {"id": "en-12237", "citation": "EN 12237:2003 Ventilation for buildings, ductwork, strength and leakage of circular sheet metal ducts (tightness classes, joints sealed with gaskets or tape)."},
    {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming: DX51D+Z275, coating 275 g/m2, yield strength at least 140 MPa."},
    {"id": "en-12236", "citation": "EN 12236:2002 Ventilation for buildings, ductwork hangers and supports, requirements for strength (hanger spacing, clamp rings on threaded rods)."},
    {"id": "en-13394", "citation": "EN 13394:2001 Packaging, specification for non-metallic strapping: polyester strapping, widths and breaking strengths."},
    {"id": "duct-weight-sheets", "citation": "Retailers' data sheets for 0.5 mm galvanised spiral duct as quoted by one web search on 2026-12-24 (150 mm: 6.42 kg per 3 m, that is 2.14 kg/m or 1.15 times the plain cylinder; tolerance of listed weights +/- 10 %); the sheets themselves were not opened."},
    {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th ed., ITM 2019 (air velocities in branch ducts, heat loss of uninsulated sheet-metal ducts, supply temperatures of warm-air heating)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3 (softwood 500 kg/m3: lambda 0.13 W/mK, c 1600 J/kgK; steel 50 W/mK, 450 J/kgK; plastics)."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth; about 25 mm of yard timber taken as storage depth of a bearer face."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

NEW_TAGS = {"air-duct": T("air duct", "Luftkanal"), "spiral-duct": T("spiral duct", "Wickelfalzrohr"), "duct-fitting": T("duct fitting", "Formstück"), "white-rust": T("white rust", "Weißrost"), "dented": T("dented", "verbeult")}


def tag(slug):
    """🏷️ A tag with its title from the shared tag list, or a new handwritten one."""
    return {"id": slug, "title": TAGS[slug] if slug in TAGS else NEW_TAGS[slug]}


def representation(scale, geometry):
    """🗺️ One authored representation."""
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[scale]}


def volume(scale, body, thermal=None):
    """🔧️ One authored volume: the thermal and structure lists refer to the body unless a thermal list of its own is given."""
    referred, structure = refs(body)
    return {"status": "authored", "denominator": scale, "body": body, "thermal": referred + [outlet_patch(scale * 0.00015)] if thermal is None else thermal, "structure": structure, "decisions": VOL_DECISIONS[scale]}


B50, B100, B200, B500 = body_50(), body_100(), body_200(), body_500()
ASSET = {
    "id": "used-spiral-duct-bundle",
    "category": "components",
    "title": T("Used Spiral Duct Bundle", "Gebrauchtes Wickelfalzrohrbündel"),
    "summary": T(
        f"A dismantled lot of galvanised spiral ducts as a component exchange stores it: three DN 315, two DN 250 and one DN 160 of 3 m, strapped as a pyramid on two squared timbers between wedges, with a tee DN 250/160 and two sleeves still plugged into duct ends, remnants of sealing tape, a dented flank, a knocked end and blooms of white rust; beside it a DN 160 run with its 90 degree bend and two ring hangers on cut threaded rods. A hand winch truck stands with its tines under the pyramid, and two timber hanger frames lie beside it. {M_TOTAL:.0f} kg in all, {M_BUNDLE + M_RUN:.0f} kg of it ducts. Poses: stored, lifted on the winch truck, and the run reinstalled on its ring hangers in the two upright frames with {FLOW_M3S * 3600:.0f} m3/h of supply air at {SUPPLY_C:.0f} degC flowing.",
        f"Ein ausgebauter Posten verzinkter Wickelfalzrohre, wie ihn eine Bauteilbörse lagert: drei DN 315, zwei DN 250 und ein DN 160 von 3 m, als Pyramide umreift auf zwei Kanthölzern zwischen Keilen, mit einem T-Stück DN 250/160 und zwei Muffen, die noch in Rohrenden stecken, Dichtbandresten, einer verbeulten Flanke, einem eingedrückten Ende und Weißrostblüten; daneben ein Strang DN 160 mit seinem 90-Grad-Bogen und zwei Rohrschellen an abgetrennten Gewindestangen. Ein Handwindenstapler steht mit den Zinken unter der Pyramide, daneben liegen zwei Hängerahmen aus Holz. {M_TOTAL:.0f} kg insgesamt, davon {M_BUNDLE + M_RUN:.0f} kg Rohre. Posen: gelagert, auf dem Windenstapler angehoben, und der Strang an seinen Rohrschellen in den zwei aufgerichteten Rahmen wiedereingebaut, durchströmt von {FLOW_M3S * 3600:.0f} m3/h Zuluft mit {SUPPLY_C:.0f} °C.",
    ),
    "tags": [tag(s) for s in ("component", "reclaimed", "used", "hvac", "ventilation", "supply-air", "air-duct", "spiral-duct", "duct-fitting", "galvanised-steel", "sheet-metal", "white-rust", "dented", "bundle", "strapped", "stored-on-bearers", "pipe-clamp", "softwood", "dismantled", "operating", "thermal")],
    "provenance": with_source_statement({
        "author": "Semio staffage component authors",
        "method": "handcrafted",
        "created": "2026-12-24",
        "references": REFERENCES,
        "notes": T(
            f"Nominal sizes after EN 1506; wall thicknesses of 0.5 and 0.6 mm, the 125 mm lead of the lock seam, the fitting lengths (tee 340 mm, bend with 160 mm centre radius, sleeve 94 mm), the hanger of 25 x 2 mm on M8 rod, the winch truck (65 kg, tines 0.60 m apart) and the two frames of 80 x 40 mm planks, the masses ({duct_mass(R1, T1):.2f}, {duct_mass(R2, T2):.2f}, {duct_mass(R3, T3):.2f} kg/m with a seam share taken from one retailer figure quoted by a web search) and every trace of use are authored estimates of manufacturer-typical products; nothing is measured.",
            f"Nennweiten nach EN 1506; Wandstärken von 0,5 und 0,6 mm, die Falzsteigung von 125 mm, die Formstücklängen (T-Stück 340 mm, Bogen mit 160 mm Achsradius, Muffe 94 mm), die Schelle 25 x 2 mm an Gewindestange M8, der Windenstapler (65 kg, Zinken im Abstand 0,60 m) und die zwei Rahmen aus Bohlen 80 x 40 mm, die Massen (mit einem Falzanteil aus einer von einer Websuche zitierten Händlerangabe) und alle Gebrauchsspuren sind Schätzungen herstellertypischer Produkte; nichts ist gemessen.",
        ),
    }),
    "dimensions": {"heightM": round(HEIGHT, 3), "widthM": round(WIDTH, 3), "depthM": round(DEPTH, 3), "massKg": round(M_TOTAL, 2)},
    "materials": MATERIALS,
    "rig": {"kind": "structural", "root": "yard", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {"50": representation(50, rep_50()), "100": representation(100, rep_100()), "200": representation(200, rep_200()), "500": representation(500, rep_500())},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {"50": volume(50, B50), "100": volume(100, B100), "200": volume(200, B200, thermal_200(B200)), "500": volume(500, B500, thermal_500(B500))},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}


def main():
    """🖨️ Writes the document and prints the measurement table."""
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}
    OUT.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    rows = [("mass per m 160/250/315", (duct_mass(R1, T1), duct_mass(R2, T2), duct_mass(R3, T3))), ("tee, sleeve, bend, hanger, strap", (M_TEE, M_SLEEVE, M_BEND, M_HANGER, M_STRAP)), ("bearer bone", M_BEARER_BONE),
            ("bundle, run, total", (M_BUNDLE, M_RUN, M_TOTAL)), ("com bundle, run", (COM_BUNDLE, COM_RUN)), ("y of rows", (Y3, Y2, Y1)), ("height, width", (HEIGHT, WIDTH)), ("areas", AREA),
            ("yard lifted, reinstalled", (STAY_LIFT, STAY_REIN)), ("flow m3/s", FLOW_M3S), ("solids 50/100/200/500", [len(b) for b in (B50, B100, B200, B500)])]
    for name, value in rows:
        print(f"{name:36s} {value}")
    print(f"written {OUT}")


if __name__ == "__main__":
    main()
