"""🏔️ Author script of the staffage house `hillside-badminton-house`: states every hand-chosen number of the house as a named
parameter and writes the asset document `🔣️.json` next to itself (and a probe copy without the house block under `🗑️generated`).

Run: `python3 author-hillside-badminton-house.py`. World frame: x ahead (east), y up, z left (north, uphill); the valley is at -z.

@see ../../design.md
@see ../../brief.md
"""
import json, math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "hillside-badminton-house"

# ---------------------------------------------------------------- parameters (metres)
SLOPE = 0.40
X_PLOT = (-11.0, 11.0)
Z_PLOT = (-10.0, 27.0)
Y_DATUM = -2.0
Z_STREET = -6.0
X_CUT = 6.5
RW = 0.4
XO = 4.5
WALL = 0.40
XI = XO - WALL
CLEAR = 2.6
SLAB_RC = 0.25
FIN = 0.15
LOGGIA = 2.0
STOREYS = [
    dict(id="cellar", ffl=0.10, zf=9.0, zb=16.0, en="Cellar", de="Keller"),
    dict(id="ground-floor", ffl=3.10, zf=6.0, zb=17.5, en="Ground floor", de="Erdgeschoss"),
    dict(id="upper-floor", ffl=6.10, zf=3.0, zb=20.5, en="First floor", de="1. Obergeschoss"),
    dict(id="top-floor", ffl=9.10, zf=-3.0, zb=20.5, en="Second floor", de="2. Obergeschoss"),
]
SHORT = {"cellar": "cellar", "ground-floor": "ground", "upper-floor": "upper", "top-floor": "top"}
ROOF_RC = (11.70, 11.95)
ROOF_TOP = 12.15
PARAPET_TOP = 12.45
PARAPET_T = 0.30
STAIR_X = (3.0, XI)
STAIR_Z0 = 10.5
RISERS = 17
GOING = 0.28
RISE = 3.0 / RISERS
STAIR_Z1 = STAIR_Z0 + (RISERS - 1) * GOING
PART = 0.15
WIN = 0.5
WIN_SILL = 1.5
WIN_STEP = 1.5
WIN_GRID = {"east": 0.5, "west": 0.3}
WIN_CLEAR = 0.1
KITCHEN_TALL_Z = (8.4, 9.6)
C1_Z = (10.2, 10.35)
C2_Z = (11.5, 11.65)
L1_X = (-0.075, 0.075)
COURT_Z = (-2.5, 14.9)
COURT_C = 6.2
COURT_L, COURT_W = 13.4, 6.1
ARCH_Z = [-2.5 + 2.9 * k for k in range(7)]
ARCH_R = 0.07
ARCH_FOOT = 4.35
ARCH_APEX_X = 1.0
ARCH_RISE = 6.0
VER_Z = (20.5, 22.6)
VER_X = (-4.5, 2.0)
VER_TOP = 9.04
RS_RISERS = 18
RS_RISE = (ROOF_TOP - VER_TOP) / RS_RISERS
RS_X0 = -4.2
RS_X1 = RS_X0 + (RS_RISERS - 1) * GOING
PATH_X = (7.0, 8.2)
PATH_STEPS = 63
PATH_GOING, PATH_RISE = 0.35, 0.14
ZC = 8.5
MINT = {50: 0.02, 100: 0.03, 200: 0.07, 500: 0.2}

MAT_TONE = {"concrete": 0.72, "insulation": 0.9, "cladding": 0.86, "finish": 0.8, "masonry": 0.78, "glass": 0.25, "frame": 0.35, "steel": 0.45,
            "emerald-steel": 0.4, "net": 0.93, "larch": 0.62, "soil": 0.55, "lawn": 0.7, "gravel": 0.66, "paving": 0.76, "asphalt": 0.42,
            "sports-floor": 0.6, "fitout": 0.84, "line-paint": 0.97}
DENS = {"concrete": 2400, "insulation": 100, "cladding": 1600, "finish": 2000, "masonry": 1400, "glass": 650, "frame": 700, "steel": 1100,
        "emerald-steel": 1085, "net": 30, "larch": 600, "sports-floor": 1300, "fitout": 500, "line-paint": 1300}
HATCH = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "larch": "timber", "masonry": "masonry", "lawn": "soil", "gravel": "soil"}


def T(en, de):
    return {"en": en, "de": de}


def terrain_y(z):
    return max(0.0, SLOPE * z)


def r6(v):
    return round(v + 0.0, 6)


# ---------------------------------------------------------------- elements
def B(E, id, x0, x1, y0, y1, z0, z1, mat, rg, role="body", bone="house", holes=None, hn=None, **fl):
    if x1 < x0: x0, x1 = x1, x0
    if z1 < z0: z0, z1 = z1, z0
    e = dict(t="box", id=id, x0=x0, x1=x1, y0=y0, y1=y1, z0=z0, z1=z1, mat=mat, rg=rg, role=role, bone=bone, holes=holes or [], hn=hn, fl=fl)
    E.append(e)
    return e


def PZY(E, id, x0, x1, prof, mat, rg, role="body", bone="house", **fl):
    prof = [p for k, p in enumerate(prof) if p != prof[k - 1]]
    zs = [p[0] for p in prof]; ys = [p[1] for p in prof]
    e = dict(t="pzy", id=id, x0=x0, x1=x1, prof=prof, y0=min(ys), y1=max(ys), z0=min(zs), z1=max(zs), mat=mat, rg=rg, role=role, bone=bone, fl=fl)
    E.append(e)
    return e


def PXY(E, id, z0, z1, prof, mat, rg, role="body", bone="house", **fl):
    xs = [p[0] for p in prof]; ys = [p[1] for p in prof]
    e = dict(t="pxy", id=id, z0=z0, z1=z1, prof=prof, y0=min(ys), y1=max(ys), x0=min(xs), x1=max(xs), mat=mat, rg=rg, role=role, bone=bone, fl=fl)
    E.append(e)
    return e


def arch_pt(th):
    a = (ARCH_FOOT - ARCH_APEX_X) if th <= math.pi / 2 else (ARCH_FOOT + ARCH_APEX_X)
    return (ARCH_APEX_X + a * math.cos(th), PARAPET_TOP + ARCH_RISE * math.sin(th))


def arch_line(n):
    return [arch_pt(math.pi * k / n) for k in range(n + 1)]


def arch_band(n, half):
    pts = arch_line(n); out = []; inn = []
    for k, (x, y) in enumerate(pts):
        a = pts[max(k - 1, 0)]; b = pts[min(k + 1, n)]
        tx, ty = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, ty)
        nx, ny = ty / l, -tx / l
        out.append((x + nx * half, y + ny * half)); inn.append((x - nx * half, y - ny * half))
    return out + inn[::-1]


def arch_y_at_x(c):
    a = (ARCH_FOOT - ARCH_APEX_X) if c >= ARCH_APEX_X else (ARCH_FOOT + ARCH_APEX_X)
    co = (c - ARCH_APEX_X) / a
    if abs(co) >= 1: return None
    th = math.acos(co)
    return PARAPET_TOP + ARCH_RISE * math.sin(th), th, a


def ARCH(E, id, z, n):
    e = dict(t="arch", id=id, z=z, n=n, x0=-ARCH_FOOT - ARCH_R, x1=ARCH_FOOT + ARCH_R, y0=PARAPET_TOP, y1=PARAPET_TOP + ARCH_RISE + ARCH_R,
             z0=z - ARCH_R, z1=z + ARCH_R, mat="emerald-steel", rg="court-fence", role="body", bone="house", fl=dict())
    E.append(e)
    return e


def wall(E, id, axis, a0, a1, t0, t1, y0, y1, layers, rg, doors=(), wins=(), split=(), glass_t=0.05, glass=True):
    """🧱️ A layered wall run along `axis` from a0 to a1, its thickness from the inside face t0 to the outside face t1; doors split it into
    piers and lintels, windows are holes with a glass unit."""
    sgn = 1 if t1 > t0 else -1
    cuts = sorted(set([a0, a1] + [c for c in split if a0 < c < a1] + [d[0] for d in doors] + [d[1] for d in doors]))
    assert all(any(c0 < w[0] and w[1] < c1 for c0, c1 in zip(cuts, cuts[1:])) for w in wins), id
    segs = []
    for k in range(len(cuts) - 1):
        s0, s1 = cuts[k], cuts[k + 1]
        door = next((d for d in doors if abs(d[0] - s0) < 1e-9 and abs(d[1] - s1) < 1e-9), None)
        segs.append((s0, s1, y0 + (door[2] if door else 0) if door else y0, door))
    t = t0
    for li, (th, mat) in enumerate(layers):
        tn = t + sgn * th
        for k, (s0, s1, yb, door) in enumerate(segs):
            if door: yb = door[3] + door[2] if len(door) > 3 else y0 + door[2]
            if yb >= y1 - 1e-9: continue
            holes = [(w[0], w[1], w[2], w[3]) for w in wins if w[0] > s0 and w[1] < s1 and w[2] > yb]
            nm = f"{id}-{mat}-{k}" if len(segs) > 1 else f"{id}-{mat}"
            if axis == "z": B(E, nm, t, tn, yb, y1, s0, s1, mat, rg, holes=holes, hn="x" if holes else None)
            else: B(E, nm, s0, s1, yb, y1, t, tn, mat, rg, holes=holes, hn="z" if holes else None)
        t = tn
    if glass:
        mid = (t0 + t1) / 2
        for k, w in enumerate(wins):
            if axis == "z": B(E, f"{id}-window-{k}", mid - glass_t / 2, mid + glass_t / 2, w[2], w[3], w[0], w[1], "glass", "glazing", role="glazing")
            else: B(E, f"{id}-window-{k}", w[0], w[1], w[2], w[3], mid - glass_t / 2, mid + glass_t / 2, "glass", "glazing", role="glazing")


def layers_for(scale):
    if scale == 50: return [(0.22, "concrete"), (0.14, "insulation"), (0.04, "cladding")]
    if scale == 100: return [(0.22, "concrete"), (0.18, "insulation")]
    return [(0.40, "concrete")]


def wall_abutments(s, side):
    """🧷️ The z intervals where something meets the inside face of a bridge wall at the height of its tiny windows: the support line of the
    cantilever, the ends of the cross partitions, the stair flight and the tall kitchen units."""
    i = STOREYS.index(s); out = [(support_z(i), support_z(i))] if i > 0 else []
    for (pid, axis, a0, a1, t0, doors) in partitions(s):
        if axis == "x" and abs(a1 - XI if side == "east" else a0 + XI) < 1e-9: out.append((t0, t0 + PART))
    if side == "east" and i < 3:
        flight = [z for y in (s["ffl"] + WIN_SILL, s["ffl"] + WIN_SILL + WIN) for sp in spans(stair_profile(s["ffl"], STAIR_Z0, RISERS, RISE, GOING), y, 1) for z in sp]
        out.append((min(flight), max(flight)))
    if side == "west" and i == 3: out.append(KITCHEN_TALL_Z)
    return out


def tiny_windows(s, side):
    """🪟️ The tiny windows of a bridge wall as (z0, z1, y0, y1): a 1.5 m grid behind the glazed front and above the terrain, without the
    positions where something meets the wall, so that no pane is crossed by a wall end, a stair or a joint."""
    out = []; y0 = s["ffl"] + WIN_SILL; blocked = wall_abutments(s, side)
    k = math.ceil((s["zf"] + LOGGIA + 0.46 - WIN_GRID[side]) / WIN_STEP - 1e-9)
    while True:
        z = r6(WIN_GRID[side] + WIN_STEP * k); k += 1
        if not (z + WIN < s["zb"] - 0.6 and SLOPE * (z + WIN) < y0 - 0.3): return out
        if not any(z < b + WIN_CLEAR - 1e-9 and z + WIN > a - WIN_CLEAR + 1e-9 for (a, b) in blocked): out.append((z, r6(z + WIN), y0, y0 + WIN))


def support_z(i):
    return STOREYS[i - 1]["zf"] if i > 0 else None


def sash_front(E, scale, id, x0, x1, y0, y1, g, track, bone="house"):
    z0 = g + 0.08 * track; z1 = z0 + 0.08
    if scale == 50:
        f = 0.06
        B(E, f"{id}-stile-a", x0, x0 + f, y0, y1, z0, z1, "frame", "glazing", bone=bone)
        B(E, f"{id}-stile-b", x1 - f, x1, y0, y1, z0, z1, "frame", "glazing", bone=bone)
        B(E, f"{id}-rail-a", x0 + f, x1 - f, y0, y0 + f, z0, z1, "frame", "glazing", bone=bone)
        B(E, f"{id}-rail-b", x0 + f, x1 - f, y1 - f, y1, z0, z1, "frame", "glazing", bone=bone)
        B(E, f"{id}-glass", x0 + f, x1 - f, y0 + f, y1 - f, z0 + 0.016, z0 + 0.064, "glass", "glazing", role="glazing", bone=bone)
    else:
        B(E, f"{id}-glass", x0, x1, y0, y1, z0, z1, "glass", "glazing", role="glazing", bone=bone)


def glazed_front(E, scale, s, slide_bone=None):
    sid = SHORT[s["id"]]; g = s["zf"] + LOGGIA; y0 = s["ffl"]; y1 = s["ffl"] + CLEAR
    if scale == 50:
        B(E, f"{sid}-front-sill", -XI, XI, y0, y0 + 0.07, g, g + 0.16, "frame", "glazing")
        B(E, f"{sid}-front-head", -XI, XI, y1 - 0.07, y1, g, g + 0.16, "frame", "glazing")
        y0 += 0.07; y1 -= 0.07
    sash_front(E, scale, f"{sid}-front-pane-1", -XI, -2.05, y0, y1, g, 0)
    sash_front(E, scale, f"{sid}-front-pane-2", -2.11, 0.0, y0, y1, g, 1, bone=slide_bone or "house")
    sash_front(E, scale, f"{sid}-front-pane-3", 0.0, 2.11, y0, y1, g, 1)
    sash_front(E, scale, f"{sid}-front-pane-4", 2.05, XI, y0, y1, g, 0)


def stair_profile(ffl, z0, risers, rise, going, waist=0.2):
    pts = [(z0, ffl)]
    for k in range(1, risers):
        pts.append((z0 + going * (k - 1), ffl + rise * k)); pts.append((z0 + going * k, ffl + rise * k))
    ze = z0 + going * (risers - 1); ye = ffl + rise * (risers - 1)
    pts.append((ze, ye - waist))
    zb = ze - (ye - waist - ffl) / (rise / going)
    pts.append((zb, ffl))
    return pts


def partitions(s):
    """🚪️ The interior partition runs of a storey: (id, axis, a0, a1, t0, y-top offset, doors)."""
    sid = s["id"]; zi0 = s["zf"] + LOGGIA + 0.16; zi1 = s["zb"] - WALL; D = 2.1
    if sid == "cellar":
        return [("p-garage", "z", 9.4, 15.6, 0.4, [(10.0, 10.9, D)]), ("p-tech-south", "x", 0.55, 2.85, 12.85, [(1.6, 2.5, D)]),
                ("p-tech-east", "z", 13.0, 15.6, 2.85, [])]
    runs = [("p-cross-1", "x", -XI, XI, C1_Z[0], [(1.0, 1.9, D)] + ([(-2.5, -1.6, D)] if sid == "upper-floor" else [])),
            ("p-stair", "z", STAIR_Z0, STAIR_Z1 + 0.02, 2.85, []),
            ("p-cross-2", "x", -XI, L1_X[1], C2_Z[0], [(-2.2, -1.3, D)]),
            ("p-spine", "z", C2_Z[1], zi1, L1_X[0], {"ground-floor": [(14.6, 15.5, D)], "upper-floor": [(14.6, 15.5, D), (17.4, 18.3, D)], "top-floor": [(13.9, 14.8, D), (17.0, 17.9, D)]}[sid]),
            ("p-east-back", "x", L1_X[1], XI, 15.2, [(1.0, 1.9, D)])]
    west = {"ground-floor": [14.05], "upper-floor": [14.05, 16.5], "top-floor": [13.5, 15.5]}[sid]
    for k, z in enumerate(west):
        runs.append((f"p-west-{k + 1}", "x", -XI, L1_X[0], z, []))
    return runs


ROOMS = {
    "cellar": [("Garage", "Garage", -4.1, 0.4, 9.4, 15.6), ("Entrance hall", "Eingangshalle", 0.55, 4.1, 9.4, 12.85), ("Technical room", "Technikraum", 0.55, 2.85, 13.0, 15.6)],
    "ground-floor": [("Guest room", "Gästezimmer", -4.1, 4.1, 8.16, 10.2), ("Corridor", "Flur", -4.1, 2.85, 10.35, 11.5), ("Stair hall", "Treppe", 0.075, 2.85, 11.5, 15.2), ("Bathroom", "Bad", -4.1, -0.075, 11.65, 14.05), ("Bathroom", "Bad", -4.1, -0.075, 14.2, 17.1), ("Laundry", "Waschküche", 0.075, 4.1, 15.35, 17.1), ("Loggia", "Loggia", -4.1, 4.1, 6.0, 8.0)],
    "upper-floor": [("Bedroom west", "Schlafzimmer West", -4.1, -0.075, 5.16, 10.2), ("Bedroom east", "Schlafzimmer Ost", 0.075, 4.1, 5.16, 10.2), ("Corridor", "Flur", -4.1, 2.85, 10.35, 11.5), ("Stair hall", "Treppe", 0.075, 2.85, 11.5, 15.2), ("Bathroom", "Bad", -4.1, -0.075, 11.65, 14.05), ("Dressing room", "Ankleide", -4.1, -0.075, 14.2, 16.5), ("Study", "Arbeitszimmer", -4.1, -0.075, 16.65, 20.1), ("Hobby room", "Hobbyraum", 0.075, 4.1, 15.35, 20.1), ("Loggia", "Loggia", -4.1, 4.1, 3.0, 5.0)],
    "top-floor": [("Living", "Wohnen", -4.1, 4.1, -0.84, 5.0), ("Cooking and dining", "Kochen und Essen", -4.1, 4.1, 5.0, 10.2), ("Corridor", "Flur", -4.1, 2.85, 10.35, 11.5), ("Stair hall", "Treppe", 0.075, 2.85, 11.5, 15.2), ("Pantry", "Vorratsraum", -4.1, -0.075, 11.65, 13.5), ("Shower room", "Duschbad", -4.1, -0.075, 13.65, 15.5), ("Study", "Arbeitszimmer", -4.1, -0.075, 15.65, 20.1), ("Hobby room", "Hobbyraum", 0.075, 4.1, 15.35, 20.1), ("Loggia", "Loggia", -4.1, 4.1, -3.0, -1.0)],
}


def terrain(E, scale):
    lay = 0.2 if scale != 500 else 0.0
    nat = lambda z: terrain_y(z)
    sf = dict(sectionFaces=["-u", "+u", "-v", "-w", "+w"])
    B(E, "terrain-street", X_PLOT[0], X_PLOT[1], -0.2, 0.0, Z_PLOT[0], Z_STREET, "asphalt", "terrain", role="ground", bone="site", sectionFaces=["-u", "+u", "-w"])
    for nm, xa, xb in (("west", X_PLOT[0], -X_CUT), ("east", X_CUT, X_PLOT[1])):
        PZY(E, f"terrain-hill-{nm}", xa, xb, [(Z_PLOT[0], Y_DATUM), (Z_PLOT[1], Y_DATUM), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (0, -lay if lay else 0), (Z_STREET, -lay if lay else 0), (Z_STREET, -0.2), (Z_PLOT[0], -0.2)],
            "soil", "terrain", role="ground", bone="site", **sf)
        if lay: PZY(E, f"terrain-lawn-{nm}", xa, xb, [(Z_STREET, -lay), (0, -lay), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (Z_PLOT[1], nat(Z_PLOT[1])), (0, 0), (Z_STREET, 0)], "lawn", "terrain", role="ground", bone="site", sectionFaces=["-u", "+u", "+w"])
    B(E, "terrain-forecourt", -X_CUT, X_CUT, Y_DATUM, -0.2, Z_PLOT[0], 9.0, "soil", "terrain", role="ground", bone="site", sectionFaces=["-v", "-w"])
    B(E, "terrain-forecourt-paving", -X_CUT + RW, X_CUT - RW, -0.2, 0.0, Z_STREET, 9.0, "paving", "terrain", role="ground", bone="site")
    for nm, sx in (("west", -1), ("east", 1)):
        xa, xb = sorted((sx * XO, sx * X_CUT))
        PZY(E, f"terrain-flank-{nm}", xa, xb, [(9.0, Y_DATUM), (Z_PLOT[1], Y_DATUM), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (9.0, nat(9.0) - lay)], "soil", "terrain", role="ground", bone="site", sectionFaces=["-v", "+w"])
        if lay: PZY(E, f"terrain-flank-lawn-{nm}", xa, xb, [(9.0, nat(9.0) - lay), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (Z_PLOT[1], nat(Z_PLOT[1])), (9.0, nat(9.0))], "lawn", "terrain", role="ground", bone="site", sectionFaces=["+w"])
        xa, xb = sorted((sx * (X_CUT - RW), sx * X_CUT))
        PZY(E, f"retaining-wall-{nm}", xa, xb, [(0.0, -0.2), (9.0, -0.2), (9.0, 3.8), (0.0, 0.2)], "concrete", "site-walls")
        xa, xb = sorted((sx * XO, sx * (X_CUT - RW)))
        B(E, f"retaining-wall-front-{nm}", xa, xb, -0.2, 3.8, 8.6, 9.0, "concrete", "site-walls")
    zb = STOREYS[3]["zb"]
    core = [(9.0, Y_DATUM), (Z_PLOT[1], Y_DATUM), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (zb, nat(zb) - lay), (zb, 5.7), (17.5, 5.7), (17.5, 2.7), (16.0, 2.7), (16.0, -0.35), (9.0, -0.35)]
    PZY(E, "terrain-core", -XO, XO, core, "soil", "terrain", role="ground", bone="site", sectionFaces=["-v", "+w"])
    if lay:
        PZY(E, "terrain-veranda-gravel", -XO, XO, [(zb, nat(zb) - lay), (VER_Z[1], nat(VER_Z[1]) - lay), (VER_Z[1], nat(VER_Z[1])), (zb, nat(zb))], "gravel", "terrain", role="ground", bone="site")
        PZY(E, "terrain-garden-lawn", -XO, XO, [(VER_Z[1], nat(VER_Z[1]) - lay), (Z_PLOT[1], nat(Z_PLOT[1]) - lay), (Z_PLOT[1], nat(Z_PLOT[1])), (VER_Z[1], nat(VER_Z[1]))], "lawn", "terrain", role="ground", bone="site", sectionFaces=["+w"])
    ze = PATH_STEPS * PATH_GOING
    if scale in (50, 100):
        pts = [(0.0, 0.0)]
        for k in range(1, PATH_STEPS + 1):
            pts.append((PATH_GOING * (k - 1), PATH_RISE * k)); pts.append((PATH_GOING * k, PATH_RISE * k))
        pts.append((ze, SLOPE * ze - 0.1)); pts.append((0.0, -0.1))
        PZY(E, "garden-stair-path", PATH_X[0], PATH_X[1], pts, "paving", "terrain", role="ground", bone="site")["onhill"] = True
    else:
        h = 0.1 if scale == 200 else 0.2
        PZY(E, "garden-stair-path", PATH_X[0], PATH_X[1], [(0.0, -0.1), (0.0, h), (ze, SLOPE * ze + h), (ze, SLOPE * ze - 0.1)], "paving", "terrain", role="ground", bone="site")["onhill"] = True


def shell(E, scale):
    L = layers_for(scale); gt = 0.05 if scale == 50 else 0.08; tt = MINT[scale]
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]; zf, zb = s["zf"], s["zb"]
        y0 = ffl - FIN; y1 = ffl + CLEAR
        rc0 = ffl - (0.45 if i == 0 else 0.40)
        hole = [(STAIR_X[0], STAIR_X[1], STAIR_Z0, STAIR_Z1)] if i > 0 else []
        B(E, f"{sid}-slab", -XO, XO, rc0, ffl if scale != 50 else y0, zf, zb, "concrete", "soffit" if i else "wall-north", holes=hole, hn="y" if hole else None)
        if scale == 50:
            zi = zb - WALL
            if i == 0:
                B(E, f"{sid}-floor", -XI, XI, y0, ffl, zf + WALL, zi, "finish", "interior")
            else:
                B(E, f"{sid}-floor", -XI, STAIR_X[0], y0, ffl, zf, zi, "finish", "interior")
                B(E, f"{sid}-floor-stair-south", STAIR_X[0], XI, y0, ffl, zf, STAIR_Z0, "finish", "interior")
                B(E, f"{sid}-floor-stair-north", STAIR_X[0], XI, y0, ffl, STAIR_Z1, zi, "finish", "interior")
        wy0 = ffl if scale != 50 else y0
        sp = [support_z(i)] if (i > 0 and scale != 200) else []
        wall(E, f"{sid}-wall-east", "z", zf, zb, XI, XO, wy0, y1, L, "wall-east", wins=tiny_windows(s, "east"), split=sp, glass_t=gt)
        wall(E, f"{sid}-wall-west", "z", zf, zb, -XI, -XO, wy0, y1, L, "wall-west", wins=tiny_windows(s, "west"), split=sp, glass_t=gt)
        back_doors = [(0.0, 2.0, 2.2 + (ffl - wy0))] if i == 3 else []
        wall(E, f"{sid}-wall-north", "x", -XI, XI, zb - WALL, zb, wy0, y1, L, "wall-north", doors=back_doors)
        if i == 0:
            wall(E, f"{sid}-wall-south", "x", -XI, XI, zf + WALL, zf, wy0, y1, L, "wall-south", doors=[(-3.7, -0.3, 2.3 + (ffl - wy0)), (1.3, 2.4, 2.2 + (ffl - wy0))])
            zm = zf + WALL / 2
            B(E, "garage-door", -3.7, -0.3, wy0, ffl + 2.3, zm - gt / 2, zm + gt / 2, "frame", "wall-south")
            B(E, "entrance-door", 1.3, 2.4, wy0, ffl + 2.2, zm - gt / 2 - 0.01, zm + gt / 2 + 0.01, "frame", "wall-south")
        else:
            glazed_front(E, scale, s, slide_bone="slide-top" if i == 3 else None)
            rt = max(0.02, tt)
            B(E, f"{sid}-loggia-railing", -XI, XI, ffl, ffl + 1.1, zf + 0.05, zf + 0.05 + rt, "glass", "railings", role="glazing")
            zs = support_z(i)
            if scale == 50:
                B(E, f"{sid}-soffit-insulation", -XO, XO, rc0 - 0.10, rc0, zf, zs, "insulation", "soffit")
                B(E, f"{sid}-soffit-cladding", -XO, XO, rc0 - 0.12, rc0 - 0.10, zf, zs, "cladding", "soffit")
            else:
                B(E, f"{sid}-soffit", -XO, XO, rc0 - 0.12, rc0, zf, zs, "insulation", "soffit")
        if i == 3:
            zc = zb - WALL / 2; h = 2.2
            if scale == 50:
                B(E, "garden-door-sill", 0.0, 2.0, ffl - FIN, ffl, zc - 0.08, zc + 0.08, "frame", "glazing")
                sash_front(E, scale, "garden-door-fixed", 0.94, 2.0, ffl, ffl + h, zc, 0)
                sash_front(E, scale, "garden-door-slide", 0.0, 1.0, ffl, ffl + h, zc - 0.16, 1, bone="slide-garden")
            else:
                sash_front(E, scale, "garden-door-fixed", 0.94, 2.0, wy0, ffl + h, zc, 0)
                sash_front(E, scale, "garden-door-slide", 0.0, 1.0, wy0, ffl + h, zc - 0.16, 1, bone="slide-garden")
    if scale == 200:
        B(E, "roof-slab", -XO, XO, ROOF_RC[0], ROOF_TOP, -3.0, 20.5, "concrete", "roof")
    else:
        B(E, "roof-slab", -XO, XO, ROOF_RC[0], ROOF_RC[1], -3.0, 20.5, "concrete", "roof")
        xi = XO - PARAPET_T
        B(E, "roof-insulation", -xi, xi, ROOF_RC[1], ROOF_TOP - 0.03, -3.0 + PARAPET_T, 20.5 - PARAPET_T, "insulation", "roof")
        B(E, "court-floor", -xi, xi, ROOF_TOP - 0.03, ROOF_TOP, -3.0 + PARAPET_T, COURT_Z[1], "sports-floor", "roof")
        B(E, "roof-pavers", -xi, xi, ROOF_TOP - 0.03, ROOF_TOP, COURT_Z[1], 20.5 - PARAPET_T, "paving", "roof")
    parapets(E, ROOF_RC[1] if scale != 200 else ROOF_TOP)


def parapets(E, y0):
    xi = XO - PARAPET_T
    B(E, "parapet-west", -XO, -xi, y0, PARAPET_TOP, -3.0, 20.5, "concrete", "roof")
    B(E, "parapet-east", xi, XO, y0, PARAPET_TOP, -3.0, 20.5, "concrete", "roof")
    B(E, "parapet-south", -xi, xi, y0, PARAPET_TOP, -3.0, -3.0 + PARAPET_T, "concrete", "roof")
    B(E, "parapet-north-west", -xi, RS_X1, y0, PARAPET_TOP, 20.5 - PARAPET_T, 20.5, "concrete", "roof")
    B(E, "parapet-north-east", RS_X1 + 1.1, xi, y0, PARAPET_TOP, 20.5 - PARAPET_T, 20.5, "concrete", "roof")


def interior(E, scale):
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]
        for (pid, axis, a0, a1, t0, doors) in partitions(s):
            wall(E, f"{sid}-{pid}", axis, a0, a1, t0, t0 + PART, ffl, ffl + CLEAR, [(PART, "masonry")], "interior", doors=[(d[0], d[1], d[2]) for d in doors])
        if i < 3:
            PZY(E, f"{sid}-stair", STAIR_X[0], STAIR_X[1], stair_profile(ffl, STAIR_Z0, RISERS, RISE, GOING), "concrete", "interior")
    if scale in (50, 100):
        f = STOREYS[3]["ffl"]
        B(E, "kitchen-island", -2.5, -0.1, f, f + 0.92, 6.5, 7.4, "fitout", "interior")
        B(E, "kitchen-counter", -XI, -3.5, f, f + 0.92, 5.6, 9.6, "fitout", "interior")
        if scale == 50: B(E, "kitchen-tall-units", -XI, -3.5, f + 0.92, f + 2.2, KITCHEN_TALL_Z[0], KITCHEN_TALL_Z[1], "fitout", "interior")
        B(E, "heat-pump-tank", 0.7, 1.4, 0.1, 1.9, 14.8, 15.5, "fitout", "interior")


def court(E, scale):
    y = ROOF_TOP
    n = {50: 32, 100: 24, 200: 16, 500: 12}[scale]
    for k, z in enumerate(ARCH_Z):
        ARCH(E, f"court-arch-{k + 1}", z, n)
    if scale == 500: return
    line = arch_line(n)
    for k in range(n):
        a, b = line[k], line[k + 1]; l = math.dist(a, b); nx, ny = (b[1] - a[1]) / l * 0.0075, -(b[0] - a[0]) / l * 0.0075
        e = PXY(E, f"court-net-{k + 1:02d}", COURT_Z[0], COURT_Z[1], [(a[0] + nx, a[1] + ny), (b[0] + nx, b[1] + ny), (b[0] - nx, b[1] - ny), (a[0] - nx, a[1] - ny)], "net", "court-fence", role="texture", sheet=True, texture=True)
        e["rbox"] = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, l, math.atan2(b[1] - a[1], b[0] - a[0]))
    xi = XO - PARAPET_T
    south = [(-xi, PARAPET_TOP)] + line[::-1] + [(xi, PARAPET_TOP)]
    PXY(E, "court-net-south", COURT_Z[0] - 0.01, COURT_Z[0] + 0.01, [(-ARCH_FOOT, PARAPET_TOP)] + line[::-1][1:-1] + [(ARCH_FOOT, PARAPET_TOP)], "net", "court-fence", role="texture", sheet=True, texture=True)
    north = [(-xi, y), (-0.5, y), (-0.5, y + 2.1), (0.5, y + 2.1), (0.5, y), (xi, y), (xi, PARAPET_TOP), (ARCH_FOOT, PARAPET_TOP)] + line[1:-1] + [(-ARCH_FOOT, PARAPET_TOP), (-xi, PARAPET_TOP)]
    PXY(E, "court-net-north", COURT_Z[1] - 0.01, COURT_Z[1] + 0.01, north, "net", "court-fence", role="texture", sheet=True, texture=True)
    pt = 0.04 if scale != 200 else 0.07
    for nm, sx in (("west", -1), ("east", 1)):
        B(E, f"badminton-post-{nm}", sx * 3.05 - pt / 2, sx * 3.05 + pt / 2, y, y + 1.55, COURT_C - pt / 2, COURT_C + pt / 2, "steel", "court-fence")
    B(E, "badminton-net", -3.05, 3.05, y + 0.79, y + 1.55, COURT_C - 0.01, COURT_C + 0.01, "net", "court-fence", role="texture", sheet=True, texture=True)
    if scale in (50, 100):
        w = 0.04 if scale == 50 else 0.05; t = 0.008 if scale == 50 else 0.015
        hl, hw = COURT_L / 2, COURT_W / 2
        def zline(nm, x, za, zb): B(E, f"court-line-{nm}", x - w / 2, x + w / 2, y, y + t, za, zb, "line-paint", "roof", role="texture", texture=True)
        def xline(nm, z, xa, xb): B(E, f"court-line-{nm}", xa, xb, y, y + t, z - w / 2, z + w / 2, "line-paint", "roof", role="texture", texture=True)
        zline("side-west", -hw + w / 2, COURT_C - hl, COURT_C + hl); zline("side-east", hw - w / 2, COURT_C - hl, COURT_C + hl)
        zline("singles-west", -hw + 0.46 - w / 2, COURT_C - hl + w, COURT_C + hl - w); zline("singles-east", hw - 0.46 + w / 2, COURT_C - hl + w, COURT_C + hl - w)
        for nm, sg in (("south", -1), ("north", 1)):
            xline(f"base-{nm}", COURT_C + sg * (hl - w / 2), -hw + w, hw - w)
            xline(f"long-service-{nm}", COURT_C + sg * (hl - 0.76 - w / 2), -hw + w, hw - w)
            xline(f"short-service-{nm}", COURT_C + sg * (1.98 + w / 2), -hw + w, hw - w)
            za, zb = sorted((COURT_C + sg * (1.98 + w), COURT_C + sg * (hl - w)))
            zline(f"centre-{nm}", 0.0, za, zb)


def veranda(E, scale):
    f = VER_TOP
    if scale == 50:
        for k in range(14):
            z0 = VER_Z[0] + 0.006 + 0.15 * k
            B(E, f"veranda-board-{k + 1:02d}", VER_X[0], VER_X[1], f - 0.028, f, z0, z0 + 0.138, "larch", "veranda")
        for k in range(12):
            x0 = VER_X[0] + 0.05 + k * (6.5 - 0.16) / 11
            B(E, f"veranda-joist-{k + 1:02d}", x0, x0 + 0.06, f - 0.188, f - 0.028, VER_Z[0], VER_Z[1], "larch", "veranda")
        B(E, "veranda-beam", VER_X[0], VER_X[1], f - 0.388, f - 0.188, 20.85, 20.95, "larch", "veranda")
        for k, x in enumerate((-4.38, -2.24, -0.1, 1.88)):
            B(E, f"veranda-post-{k + 1}", x - 0.06, x + 0.06, 8.2, f - 0.388, 20.84, 20.96, "larch", "veranda")
    elif scale == 100:
        B(E, "veranda-deck", VER_X[0], VER_X[1], f - 0.03, f, VER_Z[0], VER_Z[1], "larch", "veranda")
        for k in range(6):
            x0 = VER_X[0] + 0.05 + k * (6.5 - 0.18) / 5
            B(E, f"veranda-joist-{k + 1:02d}", x0, x0 + 0.08, f - 0.19, f - 0.03, VER_Z[0], VER_Z[1], "larch", "veranda")
        B(E, "veranda-beam", VER_X[0], VER_X[1], f - 0.39, f - 0.19, 20.85, 20.95, "larch", "veranda")
        for k, x in enumerate((-4.38, -2.24, -0.1, 1.88)):
            B(E, f"veranda-post-{k + 1}", x - 0.06, x + 0.06, 8.2, f - 0.39, 20.84, 20.96, "larch", "veranda")
    else:
        B(E, "veranda-deck", VER_X[0], VER_X[1], f - 0.2, f, VER_Z[0], VER_Z[1], "larch", "veranda")
        if scale == 200:
            for k, x in enumerate((-4.3, 1.8)):
                B(E, f"veranda-post-{k + 1}", x - 0.1, x + 0.1, 8.2, f - 0.2, 20.8, 21.0, "larch", "veranda")
    if scale != 500:
        for k in range(3):
            B(E, f"veranda-step-{k + 1}", VER_X[1] + 0.35 * k, VER_X[1] + 0.35 * (k + 1), 8.2, f - 0.14 * (k + 1), 20.6, 21.8, "larch", "veranda")
    pts = [(RS_X0, VER_TOP)]
    if scale == 500:
        pts = [(RS_X0, VER_TOP), (RS_X1, ROOF_TOP), (RS_X1 + 1.1, ROOF_TOP), (RS_X1 + 1.1, ROOF_TOP - 0.25), (RS_X1, ROOF_TOP - 0.25), (RS_X0 + 0.4, VER_TOP)]
        PXY(E, "court-stair", 20.5, 21.5, pts, "steel", "court-stair")
        return
    for k in range(1, RS_RISERS):
        pts.append((RS_X0 + GOING * (k - 1), VER_TOP + RS_RISE * k)); pts.append((RS_X0 + GOING * k, VER_TOP + RS_RISE * k))
    ye = VER_TOP + RS_RISE * (RS_RISERS - 1)
    pts.append((RS_X1, ye - 0.25)); pts.append((RS_X1 - (ye - 0.25 - VER_TOP) / (RS_RISE / GOING), VER_TOP))
    PXY(E, "court-stair", 20.5, 21.5, pts, "steel", "court-stair")
    B(E, "court-stair-landing", RS_X1, RS_X1 + 1.1, ROOF_TOP - 0.15, ROOF_TOP, 20.5, 21.5, "steel", "court-stair")
    rt = max(0.02, MINT[scale])
    PXY(E, "court-stair-railing", 21.5, 21.5 + rt, [(RS_X0, VER_TOP + RS_RISE), (RS_X1, ROOF_TOP), (RS_X1 + 1.1, ROOF_TOP), (RS_X1 + 1.1, ROOF_TOP + 1.0), (RS_X1, ROOF_TOP + 1.0), (RS_X0, VER_TOP + RS_RISE + 1.0)], "glass", "railings", role="glazing")
    B(E, "heat-pump", 4.8, 5.9, 0.0, 0.9, 8.0, 8.6, "steel", "heat-pump")


def massing(E):
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]; zf, zb = s["zf"], s["zb"]
        rc0 = ffl - (0.45 if i == 0 else 0.40)
        B(E, f"{sid}-slab", -XO, XO, rc0, ffl, zf, zb, "concrete", "soffit" if i else "wall-north")
        for nm, sx in (("east", 1), ("west", -1)):
            xa, xb = sorted((sx * XI, sx * XO)); wins = tiny_windows(s, nm)
            B(E, f"{sid}-wall-{nm}", xa, xb, ffl, ffl + CLEAR, zf, zb, "concrete", f"wall-{nm}", holes=wins, hn="x" if wins else None)
            for k, w in enumerate(wins):
                xa, xb = sorted((sx * (XI - 0.1), sx * (XI + 0.1)))
                B(E, f"{sid}-wall-{nm}-window-{k}", xa, xb, w[2], w[3], w[0], w[1], "glass", "glazing", role="glazing")
        g = zf + (LOGGIA if i else 0.2)
        B(E, f"{sid}-wall-north", -XI, XI, ffl, ffl + CLEAR, zb - WALL, zb, "concrete", "wall-north")
        B(E, f"{sid}-front-glass" if i else "garage-door", -XI, XI, ffl, ffl + CLEAR, g, g + 0.2, "glass" if i else "frame", "glazing" if i else "wall-south", role="glazing" if i else "body")
        if i:
            B(E, f"{sid}-loggia-railing", -XI, XI, ffl, ffl + 1.1, zf, zf + 0.2, "glass", "railings", role="glazing")
    B(E, "roof-slab", -XO, XO, ROOF_RC[0], ROOF_TOP, -3.0, 20.5, "concrete", "roof")
    parapets(E, ROOF_TOP)
    B(E, "heat-pump", 4.8, 5.9, 0.0, 0.9, 8.0, 8.6, "steel", "heat-pump")


def interior_thermal(E, scale):
    """🌡️ The interior of a coarser scale as a few thermal-only room bodies per storey (the fit-out the envelope encloses)."""
    d = {100: 0.3, 200: 0.4, 500: 0.6}[scale]
    for i, s in enumerate(STOREYS):
        g = s["zf"] + (LOGGIA + 0.16 if i else WALL)
        n = {100: 4, 200: 3, 500: 3}[scale]; z0 = g + d; z1 = s["zb"] - WALL - d; w = (z1 - z0 - (n - 1) * d) / n
        for k in range(n):
            B(E, f"{SHORT[s['id']]}-interior-{k + 1}", -XI + d, XI - d, s["ffl"] + d, s["ffl"] + CLEAR - d, z0 + k * (w + d), z0 + k * (w + d) + w, "finish", "interior")["thonly"] = True


def build(scale):
    E = []
    if scale != 50: interior_thermal(E, scale)
    terrain(E, scale)
    if scale == 500: massing(E)
    else:
        shell(E, scale); interior(E, scale)
    court(E, scale); veranda(E, scale)
    dbg = [t for t in os.environ.get("HBH_SKIP", "").split(",") if t]
    E = [e for e in E if not any(t in e["id"] for t in dbg)]
    ids = set()
    for e in E:
        e.setdefault("thonly", False)
        if e["thonly"]: e["tone"] = 0.8; continue
        assert e["id"] not in ids, e["id"]
        ids.add(e["id"])
        e["tone"] = MAT_TONE[e["mat"]]
    return E


# ---------------------------------------------------------------- rig frames
ORIGIN = {"site": (0.0, 0.0, ZC), "house": (-4.5, -0.1, 12.0), "slide-top": (-2.11, 9.1, -0.92), "slide-garden": (0.0, 9.1, 20.22)}


def loc(bone, x, y, z):
    o = ORIGIN[bone]
    return [r6(x - o[0]), r6(y - o[1]), r6(z - o[2])]


def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that the tube is not wrung to a waist where the centre line passes the bone axis (the apex of an arch)."""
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
        out.append([r6(v / L) for v in q])
    return out


def solid(e):
    b = e["bone"]; o = ORIGIN[b]
    s = dict(id=e["id"], kind=None, bone=b, material=e["mat"], role=e["role"], tone=e["tone"])
    if e["t"] == "box" and not e["holes"]:
        s["kind"] = "box"; s["size"] = [r6(e["x1"] - e["x0"]), r6(e["y1"] - e["y0"]), r6(e["z1"] - e["z0"])]
        s["transform"] = {"translation": loc(b, (e["x0"] + e["x1"]) / 2, (e["y0"] + e["y1"]) / 2, (e["z0"] + e["z1"]) / 2)}
    elif e["t"] == "box":
        s["kind"] = "extrude"
        if e["hn"] == "x":
            R = lambda z0, z1, y0, y1: [[r6(y0 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z1 - o[2])], [r6(y0 - o[1]), r6(z1 - o[2])]]
            s["profile"] = R(e["z0"], e["z1"], e["y0"], e["y1"]); s["holes"] = [R(*h) for h in e["holes"]]; s["plane"] = "yz"; s["from"] = r6(e["x0"] - o[0]); s["to"] = r6(e["x1"] - o[0])
        elif e["hn"] == "z":
            R = lambda x0, x1, y0, y1: [[r6(x0 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y1 - o[1])], [r6(x0 - o[0]), r6(y1 - o[1])]]
            s["profile"] = R(e["x0"], e["x1"], e["y0"], e["y1"]); s["holes"] = [R(*h) for h in e["holes"]]; s["plane"] = "xy"; s["from"] = r6(e["z0"] - o[2]); s["to"] = r6(e["z1"] - o[2])
        else:
            R = lambda x0, x1, z0, z1: [[r6(z0 - o[2]), r6(x0 - o[0])], [r6(z1 - o[2]), r6(x0 - o[0])], [r6(z1 - o[2]), r6(x1 - o[0])], [r6(z0 - o[2]), r6(x1 - o[0])]]
            s["profile"] = R(e["x0"], e["x1"], e["z0"], e["z1"]); s["holes"] = [R(*h) for h in e["holes"]]; s["plane"] = "zx"; s["from"] = r6(e["y0"] - o[1]); s["to"] = r6(e["y1"] - o[1])
    elif e["t"] == "pzy":
        s["kind"] = "extrude"; s["profile"] = [[r6(y - o[1]), r6(z - o[2])] for (z, y) in e["prof"]]; s["plane"] = "yz"; s["from"] = r6(e["x0"] - o[0]); s["to"] = r6(e["x1"] - o[0])
    elif e["t"] == "pxy" and e.get("rbox"):
        cx, cy, l, ang = e["rbox"]
        s["kind"] = "box"; s["size"] = [r6(l), 0.015, r6(e["z1"] - e["z0"])]
        s["transform"] = {"rotation": [0.0, 0.0, r6(math.sin(ang / 2)), r6(math.cos(ang / 2))], "translation": loc(b, cx, cy, (e["z0"] + e["z1"]) / 2)}
    elif e["t"] == "pxy":
        s["kind"] = "extrude"; s["profile"] = [[r6(x - o[0]), r6(y - o[1])] for (x, y) in e["prof"]]; s["plane"] = "xy"; s["from"] = r6(e["z0"] - o[2]); s["to"] = r6(e["z1"] - o[2])
    elif e["t"] == "arch":
        line = arch_line(e["n"])
        s["kind"] = "loft"; s["sections"] = [dict(at=loc(b, x, y, e["z"]), rx=ARCH_R, ry=ARCH_R, rotation=q) for (x, y), q in zip(line, untwisted([(x, y, e["z"]) for (x, y) in line]))]; s["capStart"] = True; s["capEnd"] = True
    s.update(e["fl"])
    return s


def volume(e):
    if e["t"] == "box": return (e["x1"] - e["x0"]) * (e["y1"] - e["y0"]) * (e["z1"] - e["z0"]) - sum((h[1] - h[0]) * (h[3] - h[2]) for h in e["holes"]) * {"x": e["x1"] - e["x0"], "y": e["y1"] - e["y0"], "z": e["z1"] - e["z0"], None: 0}[e["hn"]]
    if e["t"] in ("pzy", "pxy"):
        p = e["prof"]; a = abs(sum(p[k][0] * p[(k + 1) % len(p)][1] - p[(k + 1) % len(p)][0] * p[k][1] for k in range(len(p)))) / 2
        return a * ((e["x1"] - e["x0"]) if e["t"] == "pzy" else (e["z1"] - e["z0"]))
    if e["t"] == "arch":
        l = arch_line(64); return math.pi * ARCH_R ** 2 * sum(math.dist(l[k], l[k + 1]) for k in range(64))


# ---------------------------------------------------------------- cuts and projections
def spans(prof, c, ax):
    """📏️ The intervals of the other coordinate where the line `ax = c` lies inside the polygon."""
    hits = []
    n = len(prof)
    for k in range(n):
        a, b = prof[k], prof[(k + 1) % n]
        u0, u1 = a[ax], b[ax]
        if (u0 <= c < u1) or (u1 <= c < u0):
            t = (c - u0) / (u1 - u0); hits.append(a[1 - ax] + t * (b[1 - ax] - a[1 - ax]))
    hits.sort()
    return [(hits[k], hits[k + 1]) for k in range(0, len(hits) - 1, 2) if hits[k + 1] - hits[k] > 1e-9]


def slab_range(prof, a, b, ax):
    """📐️ The extent of the other coordinate of the polygon inside the slab a <= ax <= b."""
    vals = [p[1 - ax] for p in prof if a - 1e-9 <= p[ax] <= b + 1e-9]
    for c in (a + 1e-7, b - 1e-7):
        for s in spans(prof, c, ax): vals += [s[0], s[1]]
    return (min(vals), max(vals)) if vals else None


def rect(x0, y0, x1, y1):
    return dict(kind="rect", x=r6(min(x0, x1)), y=r6(min(y0, y1)), w=r6(abs(x1 - x0)), h=r6(abs(y1 - y0)))


def poly(pts, closed=True):
    return dict(kind="poly", points=[[r6(p[0]), r6(p[1])] for p in pts], closed=closed)


def path_rect_holes(x0, y0, x1, y1, holes):
    d = f"M {r6(x0)} {r6(y0)} L {r6(x1)} {r6(y0)} L {r6(x1)} {r6(y1)} L {r6(x0)} {r6(y1)} Z"
    for (a0, a1, b0, b1) in holes: d += f" M {r6(a0)} {r6(b0)} L {r6(a1)} {r6(b0)} L {r6(a1)} {r6(b1)} L {r6(a0)} {r6(b1)} Z"
    return dict(kind="path", d=d)


def subtract(iv, cuts):
    out = [iv]
    for (c0, c1) in cuts:
        nxt = []
        for (a, b) in out:
            if c1 <= a or c0 >= b: nxt.append((a, b)); continue
            if c0 > a: nxt.append((a, c0))
            if c1 < b: nxt.append((c1, b))
        out = nxt
    return out


def cut_shapes(e, mode, c):
    """✂️ The cut faces of an element: mode `plan` cuts at height c (coordinates x, z), `front` at x = c (z, y), `elev` at z = c (x, y)."""
    out = []
    if e["t"] == "box":
        ax = {"plan": ("y0", "y1"), "front": ("x0", "x1"), "elev": ("z0", "z1")}[mode]
        if not (e[ax[0]] + 1e-9 < c < e[ax[1]] - 1e-9): return out
        n = {"plan": "y", "front": "x", "elev": "z"}[mode]
        u, v = {"plan": (("x0", "x1"), ("z0", "z1")), "front": (("z0", "z1"), ("y0", "y1")), "elev": (("x0", "x1"), ("y0", "y1"))}[mode]
        U = (e[u[0]], e[u[1]]); V = (e[v[0]], e[v[1]])
        hn = e["hn"]
        if not e["holes"]: return [rect(U[0], V[0], U[1], V[1])]
        if hn == n:
            hs = e["holes"] if n != "y" else e["holes"]
            if n == "x": hs = e["holes"]
            return [path_rect_holes(U[0], V[0], U[1], V[1], hs)]
        # holes (a0, a1, b0, b1): hn x -> (z, y); hn z -> (x, y); hn y -> (x, z)
        axes = {"x": ("z", "y"), "z": ("x", "y"), "y": ("x", "z")}[hn]
        ncoord = n
        if ncoord == axes[0]:
            cuts = [(h[2], h[3]) for h in e["holes"] if h[0] < c < h[1]]; along = axes[1]
        else:
            cuts = [(h[0], h[1]) for h in e["holes"] if h[2] < c < h[3]]; along = axes[0]
        uname = u[0][0]; vname = v[0][0]
        if along == uname:
            return [rect(a, V[0], b, V[1]) for (a, b) in subtract(U, cuts)]
        return [rect(U[0], a, U[1], b) for (a, b) in subtract(V, cuts)]
    if e["t"] == "pzy":
        if mode == "front":
            return [poly(e["prof"])] if e["x0"] + 1e-9 < c < e["x1"] - 1e-9 else []
        if mode == "elev": return [rect(e["x0"], a, e["x1"], b) for (a, b) in spans(e["prof"], c, 0)]
        return [rect(e["x0"], a, e["x1"], b) for (a, b) in spans(e["prof"], c, 1)]
    if e["t"] == "pxy":
        if mode == "elev":
            return [poly(e["prof"])] if e["z0"] + 1e-9 < c < e["z1"] - 1e-9 else []
        if mode == "front": return [rect(e["z0"], a, e["z1"], b) for (a, b) in spans(e["prof"], c, 0)]
        return [rect(a, e["z0"], b, e["z1"]) for (a, b) in spans(e["prof"], c, 1)]
    if e["t"] == "arch":
        if mode == "front":
            r = arch_y_at_x(c)
            if not r: return []
            y, th, a = r
            tx, ty = -a * math.sin(th), ARCH_RISE * math.cos(th); l = math.hypot(tx, ty)
            ry = ARCH_R / max(abs(tx) / l, 0.2)
            return [dict(kind="ellipse", cx=r6(e["z"]), cy=r6(y), rx=ARCH_R, ry=r6(ry))]
        if mode == "plan":
            if not (PARAPET_TOP < c < PARAPET_TOP + ARCH_RISE): return []
            th = math.asin((c - PARAPET_TOP) / ARCH_RISE)
            res = []
            for t in (th, math.pi - th):
                x, _ = arch_pt(t); a = (ARCH_FOOT - ARCH_APEX_X) if t <= math.pi / 2 else (ARCH_FOOT + ARCH_APEX_X)
                tx, ty = -a * math.sin(t), ARCH_RISE * math.cos(t); l = math.hypot(tx, ty)
                res.append(dict(kind="ellipse", cx=r6(x), cy=r6(e["z"]), rx=r6(ARCH_R / max(abs(ty) / l, 0.2)), ry=ARCH_R))
            return res
    return out


def view_pieces(e, mode, facing, c):
    """👁️ The visible faces of an element beyond the cut c as (depth key, geometry, bbox or None); a larger key is nearer."""
    out = []
    t = e["t"]
    if e.get("thonly"): return out
    pk = lambda top: (-900 + top / 1000 if e.get("onhill") else -1000 + top / 1000) if e["role"] == "ground" else top
    if mode == "plan":
        if t == "box":
            if c is not None and e["y1"] > c - 1e-9: return out
            g = path_rect_holes(e["x0"], e["z0"], e["x1"], e["z1"], e["holes"]) if e["holes"] and e["hn"] == "y" else rect(e["x0"], e["z0"], e["x1"], e["z1"])
            out.append((pk(e["y1"]), g, (e["x0"], e["z0"], e["x1"], e["z1"]) if g["kind"] == "rect" else None))
        elif t in ("pzy", "pxy"):
            ax = 0
            us = sorted(set([p[0] for p in e["prof"]] + ([v for sp in spans(e["prof"], c, 1) for v in sp] if c is not None else [])))
            for k in range(len(us) - 1):
                rg = slab_range(e["prof"], us[k], us[k + 1], 0)
                if not rg: continue
                top = rg[1]
                if c is not None and top > c - 1e-9: continue
                bb = (e["x0"], us[k], e["x1"], us[k + 1]) if t == "pzy" else (us[k], e["z0"], us[k + 1], e["z1"])
                out.append((pk(top), rect(*bb), bb))
        elif t == "arch":
            if c is not None: return out
            bb = (e["x0"], e["z0"], e["x1"], e["z1"]); out.append((e["y1"], rect(*bb), bb))
        return out
    if e["mat"] == "line-paint": return out
    along = "z" if mode == "elev" else "x"
    lo, hi = e[along + "0"], e[along + "1"]
    towards_plus = (mode == "elev") == (facing == "forward")
    if c is not None:
        if towards_plus and hi <= c + 1e-9: return out
        if not towards_plus and lo >= c - 1e-9: return out
        if lo < c - 1e-9 < hi - 2e-9 and t == "box": return out
        if t in ("pzy",) and mode == "front" and lo < c < hi: return out
        if t in ("pxy",) and mode == "elev" and lo < c < hi: return out
    key = (lambda near: 1000.0) if (e.get("onhill") and mode == "front" and not towards_plus) else (lambda near: -near) if towards_plus else (lambda near: near)
    near = (max(lo, c) if c is not None else lo) if towards_plus else (min(hi, c) if c is not None else hi)
    if t == "box":
        U = (e["x0"], e["x1"]) if mode == "elev" else (e["z0"], e["z1"])
        if e["holes"] and e["hn"] == along:
            out.append((key(near), path_rect_holes(U[0], e["y0"], U[1], e["y1"], e["holes"]), None))
        else:
            bb = (U[0], e["y0"], U[1], e["y1"]); out.append((key(near), rect(*bb), bb))
    elif (t == "pzy" and mode == "front") or (t == "pxy" and mode == "elev"):
        out.append((key(near), poly(e["prof"]), None))
    elif t in ("pzy", "pxy"):
        us = sorted(set(p[0] for p in e["prof"]))
        W = (e["x0"], e["x1"]) if t == "pzy" else (e["z0"], e["z1"])
        for k in range(len(us) - 1):
            a, b = us[k], us[k + 1]
            if c is not None:
                if towards_plus:
                    if b <= c + 1e-9: continue
                    a = max(a, c)
                else:
                    if a >= c - 1e-9: continue
                    b = min(b, c)
            rg = slab_range(e["prof"], a, b, 0)
            if not rg or rg[1] - rg[0] < 1e-9: continue
            bb = (W[0], rg[0], W[1], rg[1]); out.append((key(a if towards_plus else b), rect(*bb), bb))
    elif t == "arch":
        if mode == "elev": out.append((key(near), poly(arch_band(e["n"], ARCH_R)), None))
        else:
            crown = [(e["z"] + ARCH_R * math.cos(math.pi * k / 8), e["y1"] - ARCH_R + ARCH_R * math.sin(math.pi * k / 8)) for k in range(9)]
            out.append((key(near), poly([(e["z0"], e["y0"]), (e["z1"], e["y0"])] + crown), (e["z0"], e["y0"], e["z1"], e["y1"])))
    return out


def bbox_of(g):
    if g["kind"] == "rect": return (g["x"], g["y"], g["x"] + g["w"], g["y"] + g["h"])
    if g["kind"] == "poly":
        xs = [p[0] for p in g["points"]]; ys = [p[1] for p in g["points"]]; return (min(xs), min(ys), max(xs), max(ys))
    if g["kind"] == "ellipse": return (g["cx"] - g["rx"], g["cy"] - g["ry"], g["cx"] + g["rx"], g["cy"] + g["ry"])
    return None


def covered(bb, faces):
    """🙈️ Whether the rectangle bb lies inside the union of the rectangles `faces`."""
    near = [o for o in faces if o[0] < bb[2] - 1e-9 and o[2] > bb[0] + 1e-9 and o[1] < bb[3] - 1e-9 and o[3] > bb[1] + 1e-9]
    if any(o[0] <= bb[0] + 1e-9 and o[1] <= bb[1] + 1e-9 and o[2] >= bb[2] - 1e-9 and o[3] >= bb[3] - 1e-9 for o in near): return True
    us = sorted(set([bb[0], bb[2]] + [u for o in near for u in (o[0], o[2]) if bb[0] < u < bb[2]]))
    vs = sorted(set([bb[1], bb[3]] + [v for o in near for v in (o[1], o[3]) if bb[1] < v < bb[3]]))
    return bool(near) and all(any(o[0] <= (u0 + u1) / 2 <= o[2] and o[1] <= (v0 + v1) / 2 <= o[3] for o in near) for u0, u1 in zip(us, us[1:]) if u1 - u0 > 1e-9 for v0, v1 in zip(vs, vs[1:]) if v1 - v0 > 1e-9)


def draw(E, mode, facing="forward", c=None, std=False, hatch=True, poche=None, skip=lambda e: False, site_c=None):
    """🖊️ One drawing of the element list: the cut faces at c (heavy, hatched, `cut`) over the painter-sorted faces beyond it. A face
    in front hides what its rectangle covers; a wall pierced by tiny windows hides, together with the faces in front, what lies behind it, except the
    panes set in its own thickness. A thermal region that is hidden altogether keeps one face, behind a pierced wall a plain one whose edges cross no pane."""
    items = []
    for n, e in enumerate(E):
        if skip(e): continue
        if e["fl"].get("texture") and std and e["mat"] != "net": continue
        for (k, g, bb) in view_pieces(e, mode, facing, site_c if (site_c is not None and e["bone"] == "site") else c):
            items.append([k, n, e, g, bb, False])
        if site_c is not None and e["bone"] == "site":
            for g in cut_shapes(e, mode, site_c): items.append([1e6, n, e, g, None, True])
    items.sort(key=lambda it: (it[0], it[1]))
    keep = []
    solid_after = []
    pierced_after = []
    culled = []
    along = {"elev": "z", "front": "x"}.get(mode); across = {"elev": "x", "front": "z"}.get(mode)
    inside = lambda bb, o: o[0] <= bb[0] + 1e-9 and o[1] <= bb[1] + 1e-9 and o[2] >= bb[2] - 1e-9 and o[3] >= bb[3] - 1e-9
    for it in reversed(items):
        e = it[2]
        face = (e[across + "0"], e["y0"], e[across + "1"], e["y1"]) if (along and not it[5] and e["t"] == "box" and e["holes"] and e["hn"] == along) else None
        bb = it[4] or bbox_of(it[3]) or face
        own = lambda o: e["role"] == "glazing" and e[along + "0"] < o[5] + WALL and e[along + "1"] > o[4] - WALL
        pierced = [o for o in pierced_after if not own(o)]
        hidden = bb is not None and (any(inside(bb, o) for o in solid_after) or (any(o[0] < bb[2] and o[2] > bb[0] and o[1] < bb[3] and o[3] > bb[1] for o in pierced) and covered(bb, solid_after + pierced)))
        if not hidden: keep.append(it)
        else: culled.append(it + [face])
        if it[4] and e["role"] != "glazing" and not e["fl"].get("texture"): solid_after.append(it[4])
        elif face: pierced_after.append(face + (e[along + "0"], e[along + "1"]))
    have = set(it[2]["rg"] for it in keep)
    panes = [bbox_of(it[3]) for it in keep if it[2]["role"] == "glazing" and it[3]["kind"] == "rect"]
    clear = lambda it: all((inside(p, b) and (it[6] or it[3]["kind"] == "rect")) or b[0] >= p[2] - 1e-9 or b[2] <= p[0] + 1e-9 or b[1] >= p[3] - 1e-9 or b[3] <= p[1] + 1e-9 for b in [it[4] or bbox_of(it[3]) or it[6]] for p in panes)
    for rg in sorted(set(it[2]["rg"] for it in culled) - have, key=[it[2]["rg"] for it in culled].index):
        shown = [it for it in culled if it[2]["rg"] == rg]
        it = next((c for c in shown if clear(c)), shown[0]) if pierced_after else shown[0]
        keep.append(it[:3] + [rect(*it[6]) if it[6] else it[3]] + it[4:6])
    keep.sort(key=lambda it: (-it[0], -it[1]))
    keep.reverse()
    shapes = []
    used = {}
    def add(e, g, z, cut, face=False):
        base = e["id"] + ("-cut" if cut else ""); used[base] = used.get(base, 0) + 1
        sid = base if used[base] == 1 else f"{base}-{used[base]}"
        role = e["role"] if (std or cut or e["role"] in ("ground", "glazing", "texture")) else "detail"
        if (std or (mode != "plan" and not cut)) and role == "ground": role = "detail"
        if cut and e["role"] not in ("ground", "glazing"): role = "body"
        if face and e["mat"] in HATCH: sh_hatch = HATCH[e["mat"]]
        else: sh_hatch = None
        sh = dict(id=sid, bone=e["bone"], role=role, z=z, filled=not e["fl"].get("texture") or e["mat"] == "line-paint", tone=e["tone"], region=e["rg"], material=e["mat"])
        if cut:
            sh["cut"] = True
            if poche is not None and e["role"] not in ("glazing",): sh["tone"] = poche if e["mat"] in ("concrete", "masonry") else sh["tone"]
            elif hatch and e["mat"] in HATCH: sh["hatch"] = HATCH[e["mat"]]
        if sh_hatch: sh["hatch"] = sh_hatch
        sh.update(g)
        if mode == "elev" and e["bone"] != "site":
            o = ORIGIN[e["bone"]]
            shift(sh, -o[0], -o[1])
        shapes.append(sh)
    z = 0
    for it in keep:
        z += 1; add(it[2], it[3], z, False, it[5])
    if c is not None:
        for e in E:
            if skip(e): continue
            if e.get("thonly"): continue
            for g in cut_shapes(e, mode, c):
                z += 1; add(e, g, z, True)
    return zshift(shapes, mode)


def zshift(shapes, mode):
    for sh in shapes:
        if mode == "plan": shift(sh, 0, -ZC)
        elif mode == "front": shift(sh, -ZC, 0)
    return shapes


def shift(sh, dx, dy):
    k = sh["kind"]
    if k == "text": sh["x"] = r6(sh["x"] + dx); sh["y"] = r6(sh["y"] + dy)
    elif k == "rect": sh["x"] = r6(sh["x"] + dx); sh["y"] = r6(sh["y"] + dy)
    elif k == "poly": sh["points"] = [[r6(p[0] + dx), r6(p[1] + dy)] for p in sh["points"]]
    elif k == "ellipse": sh["cx"] = r6(sh["cx"] + dx); sh["cy"] = r6(sh["cy"] + dy)
    elif k == "path":
        tok = sh["d"].split(); out = []; i = 0
        while i < len(tok):
            if tok[i] in ("M", "L"): out += [tok[i], str(r6(float(tok[i + 1]) + dx)), str(r6(float(tok[i + 2]) + dy))]; i += 3
            elif tok[i] == "A": out += tok[i:i + 6] + [str(r6(float(tok[i + 6]) + dx)), str(r6(float(tok[i + 7]) + dy))]; i += 8
            else: out.append(tok[i]); i += 1
        sh["d"] = " ".join(out)


# ---------------------------------------------------------------- annotations of the drawings
def stroke(id, pts, z=9000, role="texture", pen=None, closed=False, bone="site", filled=False, tone=0.0):
    s = dict(id=id, bone=bone, role=role, z=z, filled=filled, tone=tone)
    if pen: s["penMm"] = pen
    s.update(poly(pts, closed))
    return s


def arc_path(id, cx, cy, r, a0, a1, z=9000, role="detail"):
    x0, y0 = cx + r * math.cos(math.radians(a0)), cy + r * math.sin(math.radians(a0))
    x1, y1 = cx + r * math.cos(math.radians(a1)), cy + r * math.sin(math.radians(a1))
    sweep = 1 if a1 > a0 else 0
    return dict(id=id, bone="house", role=role, z=z, filled=False, tone=0.0, kind="path", d=f"M {r6(x0)} {r6(y0)} A {r6(r)} {r6(r)} 0 0 {sweep} {r6(x1)} {r6(y1)}")


def txt(id, x, y, en, de=None, anchor="middle", size=None, weight=None, rot=None):
    """🔤️ A text of a drawing; a figure without a German form swaps the decimal point for a comma."""
    t = dict(id=f"text-{id}", kind="text", x=r6(x), y=r6(y), text=T(en, en.replace(".", ",") if de is None else de), anchor=anchor)
    if size: t["sizeMm"] = size
    if weight: t["weight"] = weight
    if rot: t["rotationDeg"] = rot
    return t


def level_text(y):
    """🎚️ A level relative to the finished floor of the ground floor (±0.00)."""
    v = round(y - DATUM_FFL, 2)
    return "±0.00" if abs(v) < 0.005 else f"{v:+.2f}".replace("-", "−")


def north_arrow(x, z, s):
    return [stroke("north-arrow-shaft", [(x, z - s), (x, z + s)]), stroke("north-arrow-head", [(x - 0.35 * s, z + 0.3 * s), (x, z + s), (x + 0.35 * s, z + 0.3 * s)], closed=True, filled=True, tone=0.1),
            stroke("north-arrow-bar", [(x - 0.3 * s, z - s), (x + 0.3 * s, z - s)])]


def chain(id, pts, off, horizontal, tick, avoid=()):
    """↔️ A dimension chain: the line at `off` with a tick at every station and the figure of every bay in metres; the figures of a vertical chain stand upright against it, readable from the right, clear of the lines in `avoid`."""
    out = []; k = tick / 0.12; w = 5 * GLYPH * TEXT_FIGURE_MM * k * 0.05; gap = 0.6 * tick
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]
        if horizontal: out.append(txt(f"{id}-{i}", (a + b) / 2, off + (0.8 if b - a > 8 * tick else 2.2) * tick, f"{b - a:.2f}", size=TEXT_FIGURE_MM))
        elif b - a >= w + 2.4 * tick:
            y = (a + b) / 2
            for v in sorted(avoid):
                if y - w / 2 - gap < v < y + w / 2 + gap: y = v + w / 2 + gap if v + w + 2 * gap < b - tick else v - w / 2 - gap
            out.append(txt(f"{id}-{i}", off - 0.8 * tick, y, f"{b - a:.2f}", size=TEXT_FIGURE_MM, rot=90))
    if horizontal:
        out.append(stroke(f"{id}-line", [(pts[0], off), (pts[-1], off)]))
        for j, p in enumerate(pts): out.append(stroke(f"{id}-tick-{j}", [(p - tick, off - tick), (p + tick, off + tick)]))
    else:
        out.append(stroke(f"{id}-line", [(off, pts[0]), (off, pts[-1])]))
        for j, p in enumerate(pts): out.append(stroke(f"{id}-tick-{j}", [(off - tick, p - tick), (off + tick, p + tick)]))
    return out


def level_mark(id, u, y, s, side=1):
    return [txt(id, u + side * 3.3 * s, y + 0.25 * s, level_text(y), anchor="start" if side > 0 else "end", size=TEXT_FIGURE_MM),
            stroke(f"{id}-line", [(u, y), (u + side * 3 * s, y)]), stroke(f"{id}-triangle", [(u + side * s, y), (u + side * 1.5 * s, y + s), (u + side * 2 * s, y)], closed=True, filled=True, tone=0.1)]


GLYPH = 0.52
TEXT_MM = 1.8
TEXT_FIGURE_MM = 1.5
DATUM_FFL = STOREYS[1]["ffl"]
SEC_A_X = 3.5
SEC_B_Z = 12.5
SEC_C_Z = 0.9


def plan_annotations(scale, s, site=False):
    k = scale / 50.0
    out = []
    zf, zb = (s["zf"], s["zb"]) if s else (-3.0, 20.5)
    far = site or scale == 500
    out += north_arrow(X_PLOT[1] - 1.5 if far else 7.6, (Z_PLOT[1] - 2.5) if far else zb + 1.0, 0.8 * k if not far else 1.6)
    if site:
        for y in range(1, 11):
            z = y / SLOPE
            out.append(stroke(f"contour-west-{y}", [(X_PLOT[0], z), (-X_CUT if z < 9 else -XO, z)]))
            out.append(stroke(f"contour-east-{y}", [(X_CUT if z < 9 else XO, z), (PATH_X[0], z)]))
            out.append(stroke(f"contour-east-far-{y}", [(PATH_X[1], z), (X_PLOT[1], z)]))
        out.append(stroke("plot-boundary", [(X_PLOT[0] + 0.5, Z_STREET), (X_PLOT[1] - 0.5, Z_STREET), (X_PLOT[1] - 0.5, Z_PLOT[1] - 0.5), (X_PLOT[0] + 0.5, Z_PLOT[1] - 0.5)], closed=True, role="detail"))
        out.append(stroke("street-axis", [(X_PLOT[0], -8.0), (X_PLOT[1], -8.0)]))
        out += [txt("street", -3.0, -7.5, "Street", "Strasse"), txt("forecourt", -3.0, -5.0, "Forecourt", "Vorplatz"), txt("garden", -8.6, 18.3, "Garden", "Garten"),
                txt("level-street", 4.5, -7.5, level_text(0.0), size=TEXT_FIGURE_MM), txt("level-garden", -8.6, 25.4, level_text(terrain_y(Z_PLOT[1])), size=TEXT_FIGURE_MM), txt("level-roof", 0.0, 17.4, level_text(ROOF_TOP), size=TEXT_FIGURE_MM),
                txt("north", X_PLOT[1] - 3.4, Z_PLOT[1] - 2.9, "N", "N", weight="bold"),
                txt("name", 0.0, Z_PLOT[0] - 1.6, "Hillside House with Badminton Roof", "Hanghaus mit Badmintondach", weight="bold")]
        out += [stroke("access-arrow-shaft", [(1.85, -5.5), (1.85, 8.0)], role="detail"), stroke("access-arrow-head", [(1.5, 7.2), (1.85, 8.0), (2.2, 7.2)], closed=True, filled=True, tone=0.1, role="detail")]
        return out
    t = 0.12 * k
    if scale == 500: return out + [txt("north", X_PLOT[1] - 3.4, Z_PLOT[1] - 2.9, "N", "N", weight="bold"), txt("level", 0.0, zf - 1.8, f"{s['en']} {level_text(s['ffl'])}", f"{s['de']} {level_text(s['ffl']).replace('.', ',')}", weight="bold")]
    cz = zf - 0.3 * k - 0.25
    if s: out.append(txt("level", 0.0, cz, f"{s['en']} FFL {level_text(s['ffl'])}", f"{s['de']} OKFF {level_text(s['ffl']).replace('.', ',')}", weight="bold"))
    else: out += [txt("level", 0.0, cz, f"Roof {level_text(ROOF_TOP)}", f"Dach {level_text(ROOF_TOP).replace('.', ',')}", weight="bold"), txt("court", 0.0, COURT_Z[1] + 2.2, "Badminton court 13.40 x 6.10 m", "Badmintonfeld 13,40 x 6,10 m")]
    out += chain("dim-outer-x", [-XO, XO], zf - 1.6 * k - 0.4, True, t)
    out += chain("dim-wall-x", [-XO, -XI, XI, XO], zf - 0.9 * k - 0.4, True, t)
    zs = [zf, zb]
    if s and s["id"] != "cellar": zs = [zf, zf + LOGGIA, C1_Z[0], zb]
    out += chain("dim-outer-z", [zf, zb], X_PLOT[0] - 1.2 * k - 0.2, False, t, (SEC_B_Z, SEC_C_Z))
    if len(zs) > 2: out += chain("dim-rooms-z", zs, X_PLOT[0] - 0.5 * k - 0.2, False, t, (SEC_B_Z, SEC_C_Z))
    return out


def obstacle_boxes(shapes):
    """🚧️ The boxes of annotation shapes a text must stay clear of."""
    out = []
    for g in shapes:
        if g["kind"] == "path":
            v = [float(t) for t in g["d"].split() if t not in ("M", "L", "A", "Z")]; pts = [(v[0], v[1]), (v[-2], v[-1])]
            out.append((min(q[0] for q in pts), min(q[1] for q in pts), max(q[0] for q in pts), max(q[1] for q in pts)))
        elif g["kind"] != "text": out.append(bbox_of(g))
    return out


def room_labels(scale, s, obstacles):
    """🏷️ The room names with their areas in a floor plan as two texts each, placed in the free spot of the room nearest to its centre, clear of walls, fittings, door swings and section lines; at 1:200 every room carries its number and a legend below the plot gives the names."""
    out = []; line = TEXT_MM * scale / 1000.0; n = STOREYS.index(s); m = 0.1 + 0.25 * line; g = 0.07
    obstacles = obstacles + [(-XO, SEC_B_Z - 0.02, XO, SEC_B_Z + 0.02), (-XO, SEC_C_Z - 0.02, XO, SEC_C_Z + 0.02), (SEC_A_X - 0.02, -99, SEC_A_X + 0.02, 99)]
    for k, (en, de, x0, x1, z0, z1) in enumerate(ROOMS[s["id"]]):
        area = f"{(x1 - x0) * (z1 - z0):.1f} m²"; number = f"{n - 1 if n else 'U'}.{k + 1:02d}"
        if scale == 200:
            col, row = divmod(k, 5)
            out.append(txt(f"legend-{k + 1}", X_PLOT[0] + 6.5 * col, Z_PLOT[0] - 1.2 - 1.5 * line * row, f"{number} {en}", f"{number} {de}", anchor="start"))
            en = de = number
        w = max(len(en), len(de), len(area)) * GLYPH * line; h = 1.9 * line
        best = None
        nx = max(1, int(((x1 - x0) - 2 * m - w) / 0.05) + 1); nz = max(1, int(((z1 - z0) - 2 * m - h) / 0.05) + 1)
        for i in range(nx):
            for j in range(nz):
                bx = x0 + m + i * 0.05 if nx > 1 else (x0 + x1 - w) / 2; bz = z0 + m + j * 0.05 if nz > 1 else (z0 + z1 - h) / 2
                hit = sum(max(0.0, min(bx + w, o[2] + g) - max(bx, o[0] - g)) * max(0.0, min(bz + h, o[3] + g) - max(bz, o[1] - g)) for o in obstacles)
                d = (bx + w / 2 - (x0 + x1) / 2) ** 2 + (bz + h / 2 - (z0 + z1) / 2) ** 2
                if best is None or (hit, d) < best[0]: best = ((hit, d), bx, bz)
        (hit, _), bx, bz = best
        LABEL_HITS.append((scale, s["id"], en, round(hit, 3), round(min(x1 - x0 - w, z1 - z0 - h), 2)))
        cx = bx + w / 2
        out.append(txt(f"room-{k + 1}-name", cx, bz + 1.1 * line, en, de)); out.append(txt(f"room-{k + 1}-area", cx, bz + 0.1 * line, area, size=TEXT_FIGURE_MM))
    return out


LABEL_HITS = []


def door_symbols(scale, s):
    out = []; n = 0
    for (pid, axis, a0, a1, t0, doors) in partitions(s):
        for d in doors:
            n += 1; w = d[1] - d[0]
            if axis == "x":
                out.append(stroke(f"door-leaf-{n}", [(d[0], t0 + PART), (d[0], t0 + PART + w)], role="detail", bone="house"))
                out.append(arc_path(f"door-swing-{n}", d[0], t0 + PART, w, 90, 0))
            else:
                out.append(stroke(f"door-leaf-{n}", [(t0 + PART, d[0]), (t0 + PART + w, d[0])], role="detail", bone="house"))
                out.append(arc_path(f"door-swing-{n}", t0 + PART, d[0], w, 0, 90))
    if s["id"] == "cellar":
        out.append(stroke("door-leaf-entrance", [(1.3, 9.4), (1.3, 10.5)], role="detail", bone="house")); out.append(arc_path("door-swing-entrance", 1.3, 9.4, 1.1, 90, 0))
    else:
        out.append(stroke("stair-arrow-shaft", [(3.55, STAIR_Z0 + 0.1), (3.55, STAIR_Z1 - 0.2)], role="detail", bone="house") if s["id"] != "top-floor" else stroke("stair-arrow-shaft", [(3.55, STAIR_Z0 + 0.3), (3.55, STAIR_Z1 - 0.2)], role="detail", bone="house"))
    if s["id"] != "top-floor":
        out.append(stroke("stair-arrow-head", [(3.35, STAIR_Z0 + 1.6), (3.55, STAIR_Z0 + 2.1), (3.75, STAIR_Z0 + 1.6)], role="detail", bone="house"))
        out.append(stroke("stair-break", [(STAIR_X[0], STAIR_Z0 + 1.35), (STAIR_X[1], STAIR_Z0 + 1.75)], role="detail", bone="house"))
        if s["id"] == "cellar": out.append(stroke("stair-arrow-shaft", [(3.55, STAIR_Z0 + 0.1), (3.55, STAIR_Z0 + 2.1)], role="detail", bone="house"))
    return out


def fitting(id, x0, z0, x1, z1, r=0.0):
    s = dict(id=id, bone="house", role="texture", z=8000, filled=False, tone=0.0)
    s.update(rect(x0, z0, x1, z1))
    if r: s["r"] = r
    return s


def furniture(s):
    sid = s["id"]; out = []
    def bed(nm, x, z, w=1.8, l=2.0):
        out.append(fitting(f"{nm}", x, z, x + w, z + l)); out.append(fitting(f"{nm}-pillow", x + 0.1, z + l - 0.5, x + w - 0.1, z + l - 0.1, 0.05))
    def bath(nm, x, z):
        out.append(fitting(f"{nm}-tub", x, z, x + 0.8, z + 1.8, 0.1)); out.append(fitting(f"{nm}-basin", x + 2.6, z, x + 3.8, z + 0.5, 0.05)); out.append(fitting(f"{nm}-wc", x + 1.5, z, x + 1.9, z + 0.6, 0.15)); out.append(fitting(f"{nm}-shower", x + 2.9, z + 1.4, x + 3.9, z + 2.3))
    if sid == "cellar":
        out.append(fitting("car", -3.3, 9.9, -1.45, 14.5, 0.3)); out.append(fitting("bicycles", -0.6, 12.5, 0.2, 14.4)); out.append(fitting("heat-pump-controls", 1.6, 15.0, 2.6, 15.5)); out.append(fitting("wardrobe", 0.6, 9.5, 1.15, 11.5))
    if sid == "ground-floor":
        bed("guest-bed", -3.4, 8.2); out.append(fitting("guest-desk", 1.6, 8.3, 3.2, 9.0)); bath("bath", -4.05, 11.7)
        out.append(fitting("sauna", -4.05, 15.0, -2.0, 17.05)); out.append(fitting("sauna-bench", -4.0, 15.05, -3.4, 17.0)); out.append(fitting("washing-machines", 2.6, 16.4, 4.0, 17.05)); out.append(fitting("lounger", -1.7, 14.4, -1.0, 16.4, 0.1))
    if sid == "upper-floor":
        bed("bed-west", -3.2, 8.1); bed("bed-east", 1.2, 8.1); bath("bath", -4.05, 11.7)
        out.append(fitting("wardrobe-west", -4.05, 5.3, -3.45, 7.6)); out.append(fitting("wardrobe-east", 3.45, 5.3, 4.05, 7.6))
        out.append(fitting("dressing-shelves", -4.05, 14.25, -3.45, 16.45)); out.append(fitting("study-desk", -4.0, 18.0, -3.2, 19.8)); out.append(fitting("hobby-table", 1.0, 17.0, 3.0, 18.2))
    if sid == "top-floor":
        out.append(fitting("sofa", -3.6, 0.2, -2.6, 3.0, 0.15)); out.append(fitting("sofa-return", -2.6, 0.2, -0.6, 1.2, 0.15)); out.append(fitting("coffee-table", -2.1, 1.8, -0.9, 2.6))
        out.append(fitting("armchair", 1.6, 0.6, 2.5, 1.5, 0.15)); out.append(fitting("dining-table", 1.0, 6.0, 2.1, 8.6))
        for k in range(3):
            out.append(fitting(f"chair-west-{k}", 0.45, 6.2 + 0.8 * k, 0.9, 6.65 + 0.8 * k, 0.05)); out.append(fitting(f"chair-east-{k}", 2.2, 6.2 + 0.8 * k, 2.65, 6.65 + 0.8 * k, 0.05))
        out.append(fitting("hob", -1.9, 6.65, -1.1, 7.25, 0.03)); out.append(fitting("sink", -3.95, 6.4, -3.6, 7.2, 0.05)); out.append(fitting("pantry-shelves", -4.05, 11.7, -3.55, 13.45))
        out.append(fitting("wc", -4.0, 14.2, -3.4, 14.6, 0.15)); out.append(fitting("shower", -1.1, 13.7, -0.1, 14.7)); out.append(fitting("office-desk", -4.0, 17.5, -3.2, 19.5)); out.append(fitting("garden-sofa", 2.9, 16.5, 3.9, 18.9, 0.15))
    return out


def section_annotations(scale, mode):
    k = scale / 50.0; out = []
    for s in STOREYS:
        out += level_mark(f"level-{SHORT[s['id']]}", *((Z_PLOT[0] + 1.0 + 0.5 * k, s["ffl"], 0.2 * k, 1) if mode == "front" else (X_PLOT[1] - 0.3, s["ffl"], 0.15 * k, -1)))
    out += level_mark("level-roof", *((Z_PLOT[0] + 1.0 + 0.5 * k, ROOF_TOP, 0.2 * k, 1) if mode == "front" else (X_PLOT[1] - 0.3, ROOF_TOP, 0.15 * k, -1)))
    t = 0.12 * k
    if mode == "front":
        n = int(Z_PLOT[1] / (0.75 * k))
        for i in range(n):
            a, b = i * 0.75 * k, i * 0.75 * k + 0.5 * k
            out.append(stroke(f"terrain-natural-{i + 1}", [(a, SLOPE * a), (b, SLOPE * b)], pen=None))
        out += chain("dim-height", [0.0] + [s["ffl"] for s in STOREYS] + [ROOF_TOP, PARAPET_TOP], Z_PLOT[0] + 1.0, False, t, [q["ffl"] + 1.0 for q in STOREYS])
        out += chain("dim-cantilevers", [-3.0, 3.0, 6.0, 9.0], PARAPET_TOP + ARCH_RISE + 1.2, True, t)
    else:
        out += chain("dim-height", [0.0] + [s["ffl"] for s in STOREYS] + [ROOF_TOP, PARAPET_TOP], X_PLOT[0] - 0.3 - 0.25 * k, False, t, [q["ffl"] + 1.0 for q in STOREYS])
        out += chain("dim-width", [-XO, -XI, XI, XO], PARAPET_TOP + ARCH_RISE + 1.2, True, t)
    return out


def elevation_annotations(scale, mode):
    """🔡️ The lettering of an elevation: the level of every storey and of the roof outside the terrain block, and the overall heights from the street to the parapet and to the crown of the arches."""
    k = scale / 50.0; out = []; t = 0.12 * k; lo, hi = (Z_PLOT if mode == "front" else X_PLOT)
    for id, y in [(SHORT[s["id"]], s["ffl"]) for s in STOREYS] + [("roof", ROOF_TOP)]:
        out += level_mark(f"level-{id}", *((lo - 0.3, y, 0.15 * k, -1) if mode == "front" else (hi + 0.3, y, 0.15 * k, 1)))
    crown = round(PARAPET_TOP + ARCH_RISE + ARCH_R, 2)
    off = (hi + 0.3 + 0.5 * k) if mode == "front" else (lo - 0.3 - 0.25 * k)
    out += chain("dim-height", [0.0, PARAPET_TOP, crown], off, False, t)
    out += chain("dim-height-total", [0.0, crown], off + 0.7 * k * (1 if mode == "front" else -1), False, t)
    return out


def path_lines(scale, c=None):
    """🪜 The garden stair in a plan as strokes (its faces merge with the terrain region): both cheeks and the risers visible below the cut height c."""
    step = {50: 1, 100: 1, 200: 2, 500: 4}[scale]
    kmax = PATH_STEPS if c is None else max(0, min(PATH_STEPS, int(c / PATH_RISE)))
    if kmax < step: return []
    out = [stroke(f"garden-stair-cheek-{nm}", [(x, 0.0), (x, kmax * PATH_GOING)]) for nm, x in (("west", PATH_X[0]), ("east", PATH_X[1]))]
    return out + [stroke(f"garden-stair-riser-{k}", [(PATH_X[0], k * PATH_GOING), (PATH_X[1], k * PATH_GOING)]) for k in range(0, kmax + 1, step)]


def court_lines_2d(scale):
    out = []; hl, hw = COURT_L / 2, COURT_W / 2; c = COURT_C
    def ln(nm, a, b): out.append(stroke(f"court-{nm}", [a, b], bone="house", z=7000))
    out.append(stroke("court-outline", [(-hw, c - hl), (hw, c - hl), (hw, c + hl), (-hw, c + hl)], closed=True, bone="house", z=7000))
    ln("singles-west", (-hw + 0.46, c - hl), (-hw + 0.46, c + hl)); ln("singles-east", (hw - 0.46, c - hl), (hw - 0.46, c + hl))
    for nm, sg in (("south", -1), ("north", 1)):
        ln(f"long-service-{nm}", (-hw, c + sg * (hl - 0.76)), (hw, c + sg * (hl - 0.76))); ln(f"short-service-{nm}", (-hw, c + sg * 1.98), (hw, c + sg * 1.98)); ln(f"centre-{nm}", (0, c + sg * 1.98), (0, c + sg * hl))
    ln("net", (-3.05, c), (3.05, c))
    return out


# ---------------------------------------------------------------- representations
PENS = {50: dict(body=0.5, detail=0.25, texture=0.13, glazing=0.18, ground=0.5), 100: dict(body=0.35, detail=0.18, texture=0.1, glazing=0.13, ground=0.35),
        200: dict(body=0.25, detail=0.13, texture=0.1, glazing=0.1, ground=0.25), 500: dict(body=0.18, detail=0.1, texture=0.1, glazing=0.1, ground=0.18)}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def hatches(scale):
    return [dict(id="concrete", title=T("Reinforced concrete", "Stahlbeton"), pattern="lines", angleDeg=45, spacingMm=1.2, penMm=0.1),
            dict(id="insulation", title=T("Insulation", "Dämmung"), pattern="cross", angleDeg=45, spacingMm=0.8, penMm=0.1),
            dict(id="soil", title=T("Ground", "Erdreich"), pattern="stipple", angleDeg=0, spacingMm=1.4, penMm=0.1),
            dict(id="timber", title=T("Timber", "Holz"), pattern="lines", angleDeg=0, spacingMm=0.6, penMm=0.1),
            dict(id="masonry", title=T("Masonry partition", "Mauerwerk Trennwand"), pattern="lines", angleDeg=135, spacingMm=0.9, penMm=0.1)]


def drawings(E, scale):
    D = []
    poche = 0.12 if scale >= 200 else None
    def dr(id, kind, en, de, vp, facing, geom, section=None, storey=None, extra=None):
        d = dict(id=id, kind=kind, title=T(en, de), viewpoint=vp, facing=facing)
        if section: d["section"] = section
        if storey: d["storey"] = storey
        d["geometry"] = geom + zshift(extra or [], {"plan": "plan", "front": "front", "elevation": "elev"}[vp])
        D.append(d)
    not_site = lambda e: False
    if scale != 500:
        for s in STOREYS:
            h = s["ffl"] + 1.0
            g = draw(E, "plan", c=h, poche=poche)
            fit = door_symbols(scale, s) + (furniture(s) if scale != 200 else [])
            x = fit + plan_annotations(scale, s) + path_lines(scale, h) + room_labels(scale, s, obstacle_boxes(fit) + [(STAIR_X[0] - 0.2, STAIR_Z0 - 0.3, STAIR_X[1], STAIR_Z1 + 0.3)] + [(b[0], b[1] + ZC, b[2], b[3] + ZC) for b in (bbox_of(q) for q in g if q.get("material") == "fitout" and not q.get("cut")) if b and (b[2] - b[0]) * (b[3] - b[1]) < 12])
            dr(f"{s['id']}-plan", "floor-plan", f"{s['en']} plan", f"Grundriss {s['de']}", "plan", "forward", g, dict(plane=r6(h), label=T(s["en"], s["de"]), retained="far"), s["id"], extra=x)
        dr("roof-plan", "roof-plan", "Roof plan with badminton court", "Dachaufsicht mit Badmintonfeld", "plan", "forward", draw(E, "plan"), extra=court_lines_2d(scale) + plan_annotations(scale, None) + path_lines(scale))
        dr("section-a", "section", "Section A-A, longitudinal through the stair and the three cantilevers", "Schnitt A-A, längs durch Treppe und die drei Auskragungen", "front", "forward",
           draw(E, "front", c=SEC_A_X, poche=poche), dict(plane=SEC_A_X, label=T("A-A", "A-A"), retained="far"), extra=section_annotations(scale, "front"))
        dr("section-b", "section", "Section B-B, cross section through the stair", "Schnitt B-B, quer durch die Treppe", "elevation", "forward",
           draw(E, "elev", c=SEC_B_Z, poche=poche), dict(plane=r6(SEC_B_Z - ZC), label=T("B-B", "B-B"), retained="far"), extra=section_annotations(scale, "elev"))
        dr("section-c", "section", "Section C-C, cross section through the top cantilever", "Schnitt C-C, quer durch die oberste Auskragung", "elevation", "forward",
           draw(E, "elev", c=SEC_C_Z, poche=poche), dict(plane=r6(SEC_C_Z - ZC), label=T("C-C", "C-C"), retained="far"), extra=section_annotations(scale, "elev"))
    else:
        dr("site-plan", "site-plan", "Site plan", "Lageplan", "plan", "forward", draw(E, "plan"), extra=plan_annotations(scale, None, site=True) + path_lines(scale))
        for s in STOREYS:
            h = s["ffl"] + 1.0
            dr(f"{s['id']}-plan", "floor-plan", f"{s['en']} plan", f"Grundriss {s['de']}", "plan", "forward", draw(E, "plan", c=h, poche=poche), dict(plane=r6(h), label=T(s["en"], s["de"]), retained="far"), s["id"], extra=plan_annotations(scale, s) + path_lines(scale, h))
        dr("section-a", "section", "Section A-A, longitudinal through the three cantilevers", "Schnitt A-A, längs durch die drei Auskragungen", "front", "forward",
           draw(E, "front", c=SEC_A_X, poche=poche), dict(plane=SEC_A_X, label=T("A-A", "A-A"), retained="far"), extra=[g for q in STOREYS + [dict(id="roof", ffl=ROOF_TOP)] for g in level_mark(f"level-{SHORT.get(q['id'], 'roof')}", Z_PLOT[0] - 0.3, q["ffl"], 1.5, -1)])
    dr("south-elevation", "elevation", "South elevation (valley front)", "Ansicht Süd (Talseite)", "elevation", "forward", draw(E, "elev"), extra=elevation_annotations(scale, "elev"))
    back = lambda e: e["bone"] == "site" and e["z0"] >= 22.0 and False
    dr("north-elevation", "elevation", "North elevation (hill side)", "Ansicht Nord (Hangseite)", "elevation", "reverse", draw(E, "elev", facing="reverse", site_c=VER_Z[1] + 0.4), extra=elevation_annotations(scale, "elev"))
    dr("east-elevation", "elevation", "East elevation", "Ansicht Ost", "front", "forward", draw(E, "front"), extra=elevation_annotations(scale, "front"))
    dr("west-elevation", "elevation", "West elevation", "Ansicht West", "front", "reverse", draw(E, "front", facing="reverse"), extra=elevation_annotations(scale, "front"))
    return D


def decisions(scale):
    d = {50: ("every wall layer, sash, board and tread", "jede Wandschicht, jeder Flügel, jedes Brett und jede Stufe"), 100: ("structural wall and insulation, panes, typified joists", "Tragwand und Dämmung, Scheiben, typisierte Balken"),
         200: ("solid walls and slabs, panes, the deck as one plate", "massive Wände und Decken, Scheiben, das Deck als eine Platte"), 500: ("storey masses with recessed glazing, the arches as strokes", "Geschossmassen mit zurückgesetzter Verglasung, die Bögen als Striche")}[scale]
    return dict(
        silhouette=T(f"Four boxes stepping out of a 40 % slope, each 3 m (the top one 6 m) further over the valley, under seven emerald arches; at 1:{scale}: {d[0]}. The side elevation is the valley front seen from the south, the front elevation the east side, the plan the roof.",
                     f"Vier Boxen treten aus einem 40-%-Hang, jede 3 m (die oberste 6 m) weiter über das Tal, unter sieben smaragdgrünen Bögen; in 1:{scale}: {d[1]}. Die Seitenansicht ist die Talfront von Süden, die Vorderansicht die Ostseite, der Grundriss die Dachaufsicht."),
        retained=T("Storey boxes, cantilevers, loggias with glass railings, tiny windows of the bridge walls, court arches, veranda, roof stair, terrain with forecourt cut and garden stair.", "Geschossboxen, Auskragungen, Loggien mit Glasgeländern, kleine Fenster der Brückenwände, Bögen des Spielfelds, Veranda, Dachtreppe, Gelände mit Vorplatz-Einschnitt und Gartentreppe."),
        merged=T(d[0], d[1]),
        omitted=T("The painted court lines are drawn in the roof plan only; furniture is drawn in the floor plans only.", "Die Spielfeldlinien sind nur in der Dachaufsicht gezeichnet; Möbel stehen nur in den Grundrissen."),
        thinElements=T("Glass railings, panes and the deck keep at least the printable thickness of this scale; the arches keep their real 140 mm.", "Glasgeländer, Scheiben und Deck behalten mindestens die druckbare Dicke dieses Massstabs; die Bögen behalten ihre echten 140 mm."),
        hatching=T("Cut concrete with a 45 degree hatch, insulation crossed, ground stippled, timber lined; at 1:200 the cut walls are a solid poché.", "Geschnittener Beton mit 45-Grad-Schraffur, Dämmung gekreuzt, Erdreich gepunktet, Holz liniert; in 1:200 sind die geschnittenen Wände ein volles Poché."),
        styles=T("Realistic style only.", "Nur der realistische Stil."),
        overlays=T("The drawing set adds dimension chains with their figures in metres, level marks relative to the finished floor of the ground floor (±0.00), room names with areas, the north arrow and section markers.", "Der Plansatz ergänzt Massketten mit Masszahlen in Metern, Höhenkoten bezogen auf den Fertigfussboden des Erdgeschosses (±0,00), Raumnamen mit Flächen, Nordpfeil und Schnittmarken."))


def representation(E, scale):
    return dict(status="authored", denominator=scale, validRange=dict(minDenominator=RANGE[scale][0], maxDenominator=RANGE[scale][1]), pens=PENS[scale], hatches=hatches(scale),
                geometry=dict(elevation=draw(E, "elev", std=True), front=draw(E, "front", std=True), plan=draw(E, "plan", std=True) + zshift(path_lines(scale), "plan")),
                drawings=drawings(E, scale), decisions=decisions(scale))


# ---------------------------------------------------------------- physics
REGIONS = ["roof", "wall-south", "wall-east", "wall-west", "wall-north", "glazing", "soffit", "railings", "court-fence", "veranda", "court-stair", "site-walls", "heat-pump", "terrain", "interior"]
AREA = {r: 1.0 for r in REGIONS}
AREA_FILE = os.path.join(HERE, "areas.json")
if os.path.exists(AREA_FILE): AREA.update(json.load(open(AREA_FILE)))


def cant_bone(e):
    """🌉️ The share of an element that hangs in the three cantilevers: {bone: fraction}."""
    if e["bone"] != "house": return {}
    yc = (e["y0"] + e["y1"]) / 2; out = {}
    zones = [("ground-cantilever", 2.5, 5.7, 9.0), ("upper-cantilever", 5.5, 8.7, 6.0), ("top-cantilever", 8.5, 99.0, 3.0)]
    for (b, ya, yb, zs) in zones:
        if ya <= yc < yb and e["z0"] < zs:
            if b == "upper-cantilever" and yc >= 8.5: continue
            if b == "ground-cantilever" and yc >= 5.5: continue
            out[b] = (min(e["z1"], zs) - e["z0"]) / max(e["z1"] - e["z0"], 1e-9)
    return out


def masses(E):
    m = {"house": 0.0, "ground-cantilever": 0.0, "upper-cantilever": 0.0, "top-cantilever": 0.0}
    com = {"house": [0.0, 0.0, 0.0]}
    for e in E:
        if e["bone"] == "site" or e["mat"] not in DENS or e["thonly"]: continue
        kg = volume(e) * DENS[e["mat"]]
        fr = cant_bone(e) if e["bone"] == "house" else {}
        rest = 1.0
        for b, f in fr.items(): m[b] += kg * f; rest -= f
        m["house"] += kg * rest
        for i, k in enumerate(("x", "y", "z")): com["house"][i] += kg * rest * (e[k + "0"] + e[k + "1"]) / 2
    com["house"] = [c / m["house"] for c in com["house"]]
    return m, com


E_C = 33e9
SEC = dict(areaM2=1.32, secondMomentM4=0.99, extremeFibreM=1.5, material="concrete", title=T("Two bridge walls 220 x 3000 mm, C30/37", "Zwei Brückenwände 220 x 3000 mm, C30/37"))
CANT = [("ground-cantilever", "ground-floor", 4.4, 9.0, 3.0), ("upper-cantilever", "upper-floor", 7.4, 6.0, 3.0), ("top-cantilever", "top-floor", 10.4, 3.0, 6.0)]
LIVE = {"ground-cantilever": 2000 * 7 + 4000 * 2, "upper-cantilever": 2000 * 7 + 4000 * 2, "top-cantilever": 2000 * 9 + 5000 * 9}


def materials():
    def m(id, en, de, eps, a, rho=None, k=None, cp=None, E=None, f=None):
        d = dict(id=id, title=T(en, de), emissivity=eps, solarAbsorptivity=a)
        if rho: d["densityKgM3"] = rho
        if k: d["conductivityWmK"] = k
        if cp: d["specificHeatJKgK"] = cp
        if E: d["elasticModulusPa"] = E
        if f: d["strengthPa"] = f
        d["source"] = "literature"; d["reference"] = "en-iso-10456"
        return d
    return [m("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.65, 2400, 2.3, 1000, E_C, 30e6),
            m("insulation", "Mineral wool insulation", "Mineralwolldämmung", 0.9, 0.6, 100, 0.035, 1030),
            m("cladding", "Fibre-cement cladding, off-white", "Faserzementbekleidung, gebrochen weiss", 0.9, 0.35, 1600, 0.6, 1000),
            m("finish", "Screed and floor finish", "Estrich und Bodenbelag", 0.9, 0.6, 2000, 1.4, 1000),
            m("masonry", "Lightweight masonry partition", "Leichte Mauerwerkstrennwand", 0.9, 0.5, 1400, 0.5, 1000),
            m("glass", "Triple glazing unit 4-16-4-16-4, argon, low-e (U 0.6)", "Dreifachverglasung 4-16-4-16-4, Argon, Low-E (U 0,6)", 0.84, 0.12, 650, 0.03, 750, 70e9),
            m("frame", "Aluminium frame and door leaf, thermally broken, anthracite", "Aluminiumrahmen und Türblatt, thermisch getrennt, anthrazit", 0.85, 0.8, 700, 1.5, 880),
            m("steel", "Galvanised steel (stair, posts, heat-pump casing), equivalent density of the hollow parts", "Verzinkter Stahl (Treppe, Pfosten, Wärmepumpengehäuse), Ersatzdichte der Hohlteile", 0.3, 0.55, 1100, 50, 450, 210e9, 355e6),
            m("emerald-steel", "Steel pipe CHS 139.7 x 5 S355, coated emerald green RAL 6001 (equivalent density of the tube)", "Stahlrohr RO 139,7 x 5 S355, smaragdgrün RAL 6001 beschichtet (Ersatzdichte des Rohrs)", 0.9, 0.7, 1085, 50, 450, 210e9, 355e6),
            m("net", "Knotless polypropylene ball net, emerald, 45 mm mesh", "Knotenloses Polypropylen-Ballfangnetz, smaragdgrün, Masche 45 mm", 0.9, 0.5, 30, 0.2, 1900),
            m("larch", "Larch, untreated", "Lärche, unbehandelt", 0.9, 0.6, 600, 0.13, 1600, 11e9, 24e6),
            m("soil", "Ground, compacted moraine", "Erdreich, verdichtete Moräne", 0.93, 0.7, 1900, 2.0, 1000),
            m("lawn", "Topsoil with lawn", "Oberboden mit Rasen", 0.95, 0.75, 1500, 1.2, 1500),
            m("gravel", "Gravel bed", "Kiesbett", 0.9, 0.6, 1700, 0.9, 900),
            m("paving", "Concrete pavers", "Betonpflaster", 0.9, 0.6, 2200, 1.6, 1000),
            m("asphalt", "Asphalt", "Asphalt", 0.93, 0.9, 2300, 0.7, 920),
            m("sports-floor", "Acrylic sports floor on elastic layer, green", "Acryl-Sportbelag auf Elastikschicht, grün", 0.9, 0.7, 1300, 0.4, 1400),
            m("fitout", "Built-in furniture and tank", "Einbaumöbel und Speicher", 0.9, 0.5, 500, 0.2, 1500),
            m("line-paint", "Court line paint, white", "Spielfeld-Linienfarbe, weiss", 0.9, 0.25, 1300, 0.4, 1400)]


def regions():
    def lay(id, en, de, kind, mat, r, c): return dict(id=id, title=T(en, de), kind=kind, material=mat, resistanceM2KW=r, heatCapacityJM2K=c, source="literature", reference="en-iso-6946")
    wall_l = [lay("structure", "Concrete 220 mm", "Beton 220 mm", "masonry", "concrete", 0.096, 528000), lay("insulation", "Mineral wool 140 mm", "Mineralwolle 140 mm", "insulation", "insulation", 4.0, 14400), lay("cladding", "Cladding 40 mm", "Bekleidung 40 mm", "shell", "cladding", 0.067, 64000)]
    roof_l = [lay("structure", "Concrete 250 mm", "Beton 250 mm", "masonry", "concrete", 0.109, 600000), lay("insulation", "Insulation 170 mm", "Dämmung 170 mm", "insulation", "insulation", 4.86, 17500), lay("surface", "Sports floor 30 mm", "Sportbelag 30 mm", "shell", "sports-floor", 0.075, 54600)]
    soffit_l = [lay("structure", "Concrete 250 mm", "Beton 250 mm", "masonry", "concrete", 0.109, 600000), lay("insulation", "Mineral wool 100 mm", "Mineralwolle 100 mm", "insulation", "insulation", 2.86, 10300), lay("cladding", "Cladding 20 mm", "Bekleidung 20 mm", "shell", "cladding", 0.033, 32000)]
    glass_l = [lay("unit", "Triple glazing, U 0.6", "Dreifachverglasung, U 0,6", "glass", "glass", 1.497, 22500)]
    cond = dict(interiorTempC=20, interiorFilmM2KW=0.13)
    def reg(id, en, de, kind, model, mat, L, geom, sky, layers, cap, **kw):
        d = dict(id=id, title=T(en, de), kind=kind, model=model, material=mat, areaM2=AREA[id], characteristicLengthM=L, geometry=geom, skyViewFactor=sky, layers=layers, heatCapacityJM2K=cap)
        if model == "conditioned": d["conditioned"] = cond
        d.update(kw); d["source"] = "authored-estimate"; d["reference"] = "en-iso-6946"
        return d
    return [
        reg("roof", "Flat roof with the badminton court and parapets", "Flachdach mit Badmintonfeld und Attika", "surface", "conditioned", "sports-floor", 9.0, "horizontal-plate-up", 0.95, roof_l, 672000),
        reg("wall-south", "Cellar front with garage and entrance door", "Kellerfront mit Garagentor und Eingangstür", "wall", "conditioned", "cladding", 2.8, "vertical-plate", 0.4, wall_l, 606000),
        reg("wall-east", "East bridge walls", "Brückenwände Ost", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.5, wall_l, 606000),
        reg("wall-west", "West bridge walls", "Brückenwände West", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.5, wall_l, 606000),
        reg("wall-north", "Hill-side walls", "Hangseitige Wände", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.4, wall_l, 606000),
        reg("glazing", "Triple glazing of the valley fronts, garden door and tiny windows", "Dreifachverglasung der Talfronten, Gartentür und kleinen Fenster", "glazing", "conditioned", "glass", 2.6, "vertical-plate", 0.5, glass_l, 22500),
        reg("soffit", "Exposed undersides of the three cantilevers", "Freie Untersichten der drei Auskragungen", "wall", "conditioned", "cladding", 6.0, "horizontal-plate-down", 0.0, soffit_l, 642000),
        reg("railings", "Glass-plate railings of the loggias and the roof stair", "Glasgeländer der Loggien und der Dachtreppe", "glazing", "passive", "glass", 1.1, "vertical-plate", 0.5, [], 50000),
        reg("court-fence", "Emerald arches with ball net and the court lighting", "Smaragdgrüne Bögen mit Ballfangnetz und Spielfeldbeleuchtung", "surface", "passive", "emerald-steel", 0.14, "cylinder", 0.9, [], 30000, ratedPowerW=600, ratedPowerBasis="electrical-input"),
        reg("veranda", "Larch veranda", "Lärchenveranda", "surface", "passive", "larch", 2.1, "horizontal-plate-up", 0.8, [], 27000),
        reg("court-stair", "Steel stair from the veranda to the court", "Stahltreppe von der Veranda zum Spielfeld", "surface", "passive", "steel", 1.0, "vertical-plate", 0.6, [], 40000),
        reg("site-walls", "Retaining walls of the forecourt cut", "Stützmauern des Vorplatz-Einschnitts", "wall", "passive", "concrete", 3.0, "vertical-plate", 0.4, [], 900000),
        reg("heat-pump", "Air-source heat pump, outdoor unit (3 kW electrical input)", "Luft-Wasser-Wärmepumpe, Ausseneinheit (3 kW elektrische Aufnahme)", "surface", "passive", "steel", 0.9, "vertical-plate", 0.4, [], 20000, ratedPowerW=3000, ratedPowerBasis="electrical-input"),
        reg("terrain", "Terrain: slope, lawn, forecourt, street and garden stair", "Gelände: Hang, Rasen, Vorplatz, Strasse und Gartentreppe", "surface", "passive", "lawn", 20.0, "horizontal-plate-up", 0.9, [], 1500000),
        reg("interior", "Interior: floors, partitions, stairs and fit-out", "Innenausbau: Böden, Trennwände, Treppen und Einbauten", "surface", "passive", "finish", 3.0, "vertical-plate", 0.0, [], 300000,
            hidden=T("Inside the closed envelope; seen through the glazing only.", "Im geschlossenen Gebäude; nur durch die Verglasung sichtbar.")),
    ]


SUN = {"roof": 1, "wall-south": 0.3, "wall-east": 0.5, "wall-west": 0, "wall-north": 0, "glazing": 0.7, "soffit": 0, "railings": 1, "court-fence": 1, "veranda": 0.6, "court-stair": 0.5, "site-walls": 0.3, "heat-pump": 0, "terrain": 0.8, "interior": 0}


def binding(sun=1.0):
    return dict(regions={r: dict(exposedFraction=0 if r == "interior" else 1, sunlitFraction=round(SUN[r] * sun, 3)) for r in REGIONS}, emitters={})


def asset():
    VOL = {s: build(s) for s in (50, 100, 200, 500)}
    m, com = masses(VOL[50])
    for b in m: m[b] = round(m[b], 0)
    total = sum(m.values())
    oh = ORIGIN["house"]
    bones = [
        dict(id="site", parent=None, title=T("Site (fixed root: terrain, street, forecourt)", "Grundstück (feste Wurzel: Gelände, Strasse, Vorplatz)"), x=0, y=0, angleDeg=0, lengthM=11.0, joint=dict(type="fixed")),
        dict(id="house", parent="site", title=T("House on its raft in the hill", "Haus auf seiner Bodenplatte im Hang"), x=oh[0], y=oh[1], z=r6(oh[2] - ZC), angleDeg=0, lengthM=9.0, joint=dict(type="fixed"),
             mass=dict(kg=m["house"], comX=r6(com["house"][0] - oh[0]), comY=r6(com["house"][1] - oh[1]), distribution="point", source="authored-estimate", reference="en-1991-1-1"), section=SEC),
    ]
    for (b, st, y, zs, L) in CANT:
        bones.append(dict(id=b, parent="house", title=T(f"Cantilever of the {st.replace('-', ' ')} (bridge walls, {L:.0f} m)", f"Auskragung {dict(STOREYS_DE)[st]} (Brückenwände, {L:.0f} m)"), x=r6(4.21 - oh[0]), y=r6(y - oh[1]), z=r6(zs - oh[2]), angleDeg=0, abductionDeg=-90, lengthM=L,
                          joint=dict(type="fixed"), mass=dict(kg=m[b], comX=L / 2, comY=0, distribution="uniform", source="authored-estimate", reference="en-1991-1-1"), section=SEC))
    for (b, en, de, lo, hi) in (("slide-top", "Sliding glass panel of the living room", "Schiebeflügel des Wohnzimmers", -1.95, 0.0), ("slide-garden", "Sliding glass panel of the garden door", "Schiebeflügel der Gartentür", 0.0, 0.95)):
        o = ORIGIN[b]
        bones.append(dict(id=b, surfaceOnly=True, parent="house", title=T(en, de), x=r6(o[0] - oh[0]), y=r6(o[1] - oh[1]), z=r6(o[2] - oh[2]), angleDeg=0, lengthM=2.11 if b == "slide-top" else 1.0, joint=dict(type="prismatic", axisDeg=0, minM=lo, maxM=hi)))
    anchors = [dict(id="foundation", bone="house", x=4.5, y=-0.25, z=0.0, kind="support", title=T("Raft and strip foundations in the hill, fixed", "Bodenplatte und Streifenfundamente im Hang, eingespannt"), support="fixed"),
               dict(id="roof-centre", bone="house", x=4.5, y=r6(ROOF_TOP - oh[1]), z=r6(10.0 - oh[2]), kind="load", title=T("Centre of the roof behind the cantilever", "Dachmitte hinter der Auskragung")),
               dict(id="valley-face", bone="house", x=4.5, y=r6(10.4 - oh[1]), z=r6(-3.0 - oh[2]), kind="load", title=T("Valley face of the second floor", "Talfassade des 2. Obergeschosses"))]
    for (b, st, y, zs, L) in CANT:
        anchors.append(dict(id=f"{b}-tip", bone=b, x=L, y=0, z=0, kind="load", title=T(f"Tip of the {b.replace('-', ' ')}", f"Spitze: {b}")))

    def dist(id, b, L, w, kind, en, de, ref):
        return dict(id=id, kind=kind, title=T(en, de), fxN=0, fyN=0, distributed=dict(bone=b, fromM=0, toM=L, wxNPerM=0, wyNPerM=-w), source="literature", reference=ref)
    live = [dist(f"live-{b}", b, L, LIVE[b], "live", f"Imposed load on the {b.replace('-', ' ')}: {LIVE[b] / 1000:.0f} kN/m", f"Nutzlast auf {b}: {LIVE[b] / 1000:.0f} kN/m", "en-1991-1-1") for (b, st, y, zs, L) in CANT]
    live.append(dict(id="live-house", kind="live", title=T("Imposed load on the floors and the court behind the cantilevers", "Nutzlast auf Geschossdecken und Spielfeld hinter den Auskragungen"), anchor="roof-centre", fxN=0, fyN=-1.6e6, source="literature", reference="en-1991-1-1"))
    snow = [dist("snow-top-cantilever", "top-cantilever", 6.0, 9000, "snow", "Snow 1.0 kN/m² on the cantilevering roof", "Schnee 1,0 kN/m² auf dem auskragenden Dach", "en-1991-1-3"),
            dict(id="snow-roof", kind="snow", title=T("Snow 1.0 kN/m² on the roof behind the cantilever", "Schnee 1,0 kN/m² auf dem Dach hinter der Auskragung"), anchor="roof-centre", fxN=0, fyN=-157500, source="literature", reference="en-1991-1-3")]
    wind = [dict(id="wind-valley-face", kind="wind", title=T("Wind 0.6 kN/m² on the valley faces (93 m²), towards the hill", "Wind 0,6 kN/m² auf die Talfassaden (93 m²), hangwärts"), anchor="valley-face", fxN=0, fyN=0, fzN=55800, source="literature", reference="en-1991-1-4")]

    def pose(id, en, de, den, dde, bones=None, loads=None, sun=1.0):
        return dict(id=id, title=T(en, de), description=T(den, dde), bones=bones or {}, ground="authored", contacts=[], thermal=binding(sun), loads=loads or [])
    poses = [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight, glazing closed, midday sun.", "Das Haus unter Eigengewicht, Verglasung geschlossen, Mittagssonne."),
        pose("live-load", "Live load", "Nutzlast", "EN 1991-1-1: 2.0 kN/m² on the floors, 4.0 kN/m² on the loggias, 5.0 kN/m² on the roof court.", "EN 1991-1-1: 2,0 kN/m² auf den Decken, 4,0 kN/m² auf den Loggien, 5,0 kN/m² auf dem Dachspielfeld.", loads=live),
        pose("snow", "Snow", "Schnee", "EN 1991-1-3, illustrative lowland value 1.0 kN/m² on the roof.", "EN 1991-1-3, illustrativer Flachlandwert 1,0 kN/m² auf dem Dach.", loads=snow, sun=0.2),
        pose("wind", "Wind from the valley", "Wind vom Tal", "EN 1991-1-4, illustrative peak pressure 0.6 kN/m² on the valley faces.", "EN 1991-1-4, illustrativer Spitzendruck 0,6 kN/m² auf die Talfassaden.", loads=wind, sun=0.5),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding panel of the living room and the garden door are open.", "Der Schiebeflügel des Wohnzimmers und die Gartentür sind offen.", bones={"slide-top": dict(dx=-1.95), "slide-garden": dict(dx=0.95)}),
    ]
    sun_track = lambda r, vals: dict(target=f"region:{r}:sunlitFraction", ease="smooth", keys=[dict(t=t, v=v) for t, v in zip((0, 6, 12, 18, 24), vals)])
    clips = [
        dict(id="sun-and-shade", title=T("Sun and shade", "Sonne und Schatten"), description=T("A day of sun over the house: east wall in the morning, valley glazing at noon, west wall in the evening.", "Ein Sonnentag über dem Haus: Ostwand am Morgen, Talverglasung am Mittag, Westwand am Abend."),
             durationS=24, fps=30, loop=True, rootMotion="none", keys=[dict(t=0, pose="self-weight", ease="smooth"), dict(t=24, pose="self-weight", ease="smooth")], contacts=[],
             phases=[dict(id="morning", fromS=0, toS=8, title=T("Morning", "Morgen")), dict(id="noon", fromS=8, toS=16, title=T("Noon", "Mittag")), dict(id="evening", fromS=16, toS=24, title=T("Evening", "Abend"))],
             events=[dict(t=12, kind="thermal", title=T("Solar noon", "Sonnenhöchststand"))],
             tracks=[sun_track("wall-east", (0, 0.9, 0.3, 0, 0)), sun_track("wall-west", (0, 0, 0.3, 0.9, 0)), sun_track("glazing", (0, 0.4, 0.8, 0.4, 0)), sun_track("roof", (0, 0.7, 1, 0.7, 0)), sun_track("terrain", (0, 0.6, 0.9, 0.6, 0)), sun_track("court-fence", (0, 0.8, 1, 0.8, 0))]),
        dict(id="doors-open", title=T("Doors open", "Türen öffnen"), description=T("The sliding panel of the living room and the garden door slide open in their tracks and close again.", "Der Schiebeflügel des Wohnzimmers und die Gartentür fahren in ihren Schienen auf und wieder zu."),
             durationS=8, fps=30, loop=True, rootMotion="none", keys=[dict(t=0, pose="self-weight", ease="smooth"), dict(t=3, pose="glazing-open", ease="smooth"), dict(t=5, pose="glazing-open", ease="smooth"), dict(t=8, pose="self-weight", ease="smooth")], contacts=[],
             phases=[dict(id="open", fromS=0, toS=3, title=T("Open", "Öffnen")), dict(id="hold", fromS=3, toS=5, title=T("Hold", "Halten")), dict(id="close", fromS=5, toS=8, title=T("Close", "Schliessen"))],
             events=[dict(t=3, kind="motion", title=T("Panels fully open", "Flügel ganz offen"))], tracks=[]),
        dict(id="load-ramp", title=T("Load ramp", "Lastaufbau"), description=T("The live load on floors, loggias and court rises from zero to its full value and holds.", "Die Nutzlast auf Decken, Loggien und Spielfeld steigt von null auf den vollen Wert und hält."),
             durationS=6, fps=30, loop=False, rootMotion="none", keys=[dict(t=0, pose="live-load", ease="smooth"), dict(t=6, pose="live-load", ease="smooth")], contacts=[],
             phases=[dict(id="ramp", fromS=0, toS=4, title=T("Ramp", "Aufbau")), dict(id="hold", fromS=4, toS=6, title=T("Hold", "Halten"))], events=[dict(t=4, kind="load-on", title=T("Live load at full value", "Nutzlast vollständig"))],
             tracks=[dict(target=f"load:{l['id']}", ease="smooth", keys=[dict(t=0, v=0), dict(t=4, v=1), dict(t=6, v=1)]) for l in live]),
    ]
    volumes = {}; reps = {}
    for sc, E in VOL.items():
        body = [solid(e) for e in E if not e.get("thonly")]
        thermal = [dict(solid(e), id=f"th-{e['id']}", region=e["rg"]) if e["rg"] == "interior" else dict(id=f"th-{e['id']}", of=e["id"], region=e["rg"]) for e in E if sc == 50 or e["rg"] != "interior" or e["thonly"]]
        st = []
        for e in E:
            if e["mat"] != "concrete" or e["bone"] != "house": continue
            east = "-wall-east" in e["id"] and "window" not in e["id"]; west = ("-wall-west" in e["id"] and "window" not in e["id"] and sc in (50, 100)) or ("-wall-north" in e["id"] and sc == 50); slab = e["id"].endswith("-slab") and e["id"] not in ("cellar-slab", "roof-slab")
            if not (east or west or slab): continue
            mem = "house"
            for (b, stn, y, zs, L) in CANT:
                if (e["id"].startswith(SHORT[stn] + "-wall-east") or e["id"] == SHORT[stn] + "-slab") and (e["z1"] <= zs + 1e-6 or sc in (200, 500)): mem = b
            st.append(dict(id=f"member-{e['id']}", of=e["id"], member=mem, part="member"))
        st.append(dict(id="support-foundation", of="cellar-slab", member="house", part="support", anchor="foundation"))
        st.append(dict(id="member-site", of="terrain-core", member="site", part="member"))
        volumes[str(sc)] = dict(status="authored", denominator=sc, body=body, thermal=thermal, structure=st, decisions=[decisions(sc)["merged"], decisions(sc)["thinElements"]])
        reps[str(sc)] = representation(E, sc)
    top = PARAPET_TOP + ARCH_RISE + ARCH_R
    gfa = sum(9.0 * (s["zb"] - s["zf"]) for s in STOREYS)
    tg = lambda id, en, de: dict(id=id, title=T(en, de))
    a = dict(
        id=SLUG, category="houses", title=T("Hillside House with Badminton Roof", "Hanghaus mit Badmintondach"),
        summary=T("A three-storey house with a street-level cellar on a 40 % slope: four 9 m wide boxes step into the hill and each reaches 3 m (the top one 6 m) further over the valley as a storey-high bridge wall with rows of tiny windows; the valley fronts are loggias with triple glazing and glass-plate railings. The flat roof carries a badminton court (13.4 x 6.1 m plus run-out) under seven asymmetric emerald-green arches of 139.7 mm pipe with a ball net; a larch veranda at the uphill garden exit of the top storey leads by a steel stair to the court. Terrain, forecourt cut, retaining walls and the garden stair are part of the model, with floor plans, sections and elevations at every scale.",
                  "Ein dreigeschossiges Haus mit strassenebenem Keller an einem 40-%-Hang: vier 9 m breite Boxen treten in den Hang und ragen als geschosshohe Brückenwände mit Reihen kleiner Fenster je 3 m (die oberste 6 m) weiter über das Tal; die Talfronten sind Loggien mit Dreifachverglasung und Glasgeländern. Das Flachdach trägt ein Badmintonfeld (13,4 x 6,1 m plus Auslauf) unter sieben asymmetrischen smaragdgrünen Bögen aus 139,7-mm-Rohr mit Ballfangnetz; eine Lärchenveranda am hangseitigen Gartenausgang des Dachgeschosses führt über eine Stahltreppe zum Spielfeld. Gelände, Vorplatz-Einschnitt, Stützmauern und Gartentreppe gehören zum Modell, mit Grundrissen, Schnitten und Ansichten in jedem Massstab."),
        tags=[tg("house", "house", "Haus"), tg("single-family", "single-family", "Einfamilienhaus"), tg("hillside", "hillside", "Hanglage"), tg("slope", "slope", "Hang"), tg("street-access", "street access", "Strassenzugang"), tg("cantilever", "cantilever", "Auskragung"),
              tg("bridge-wall", "bridge wall", "Brückenwand"), tg("flat-roof", "flat roof", "Flachdach"), tg("rooftop-court", "rooftop court", "Dachspielfeld"), tg("badminton", "badminton", "Badminton"), tg("loggia", "loggia", "Loggia"), tg("veranda", "veranda", "Veranda"),
              tg("emerald-pipes", "emerald pipes", "smaragdgrüne Rohre"), tg("triple-glazing", "triple glazing", "Dreifachverglasung"), tg("conditioned", "conditioned", "klimatisiert")],
        provenance=dict(author="Semio staffage house authors (05)", method="handcrafted", created="2026-12-10", notes=dict(en="The dimensions are those of the site model: the house together with its 22 x 37 m terrain block of the 40 % slope, from the underside of the block to the crown of the court arches.", de="Die Abmessungen sind die des Geländemodells: das Haus samt seinem 22 x 37 m grossen Geländeblock des 40-%-Hangs, von der Blockunterseite bis zum Scheitel der Spielfeldbögen."), references=[
            dict(id="en-1991-1-1", citation="EN 1991-1-1:2002 Actions on structures, densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m2, balconies 4.0 kN/m2, C4 5.0 kN/m2)."),
            dict(id="en-1991-1-3", citation="EN 1991-1-3:2003 Snow loads (illustrative lowland value 1.0 kN/m2)."),
            dict(id="en-1991-1-4", citation="EN 1991-1-4:2005 Wind actions (illustrative peak velocity pressure 0.6 kN/m2)."),
            dict(id="en-1992-1-1", citation="EN 1992-1-1:2004 Design of concrete structures (C30/37, E_cm 33 GPa; deflection limit span/250)."),
            dict(id="en-10210-2", citation="EN 10210-2:2006 Hot finished structural hollow sections, CHS 139.7 x 5: A 21.2 cm2, I 481 cm4, 16.6 kg/m."),
            dict(id="en-iso-6946", citation="EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance."),
            dict(id="en-iso-10456", citation="EN ISO 10456:2007 Building materials and products, tabulated design values."),
            dict(id="en-iso-10077-1", citation="EN ISO 10077-1:2017 Thermal performance of windows: triple glazing with two low-e coatings and argon, U_g about 0.6 W/m2K."),
            dict(id="bwf-laws", citation="Badminton World Federation, Laws of Badminton, law 1: court 13.40 x 6.10 m, net 1.55 m at the posts, short service line 1.98 m from the net."),
            dict(id="din-18065", citation="DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, 2 R + G = 590 to 650 mm.")]),
        dimensions=dict(heightM=r6(top - Y_DATUM), widthM=X_PLOT[1] - X_PLOT[0], depthM=Z_PLOT[1] - Z_PLOT[0], massKg=total),
        materials=materials(), rig=dict(kind="structural", root="site", bones=bones), volumes=volumes, anchors=anchors, representations=reps, symbols=[], poses=poses, clips=clips,
        thermal=dict(environment=dict(airTempC=0, meanRadiantTempC=0, skyTempC=-12, groundTempC=4, relativeHumidity=0.8, windMS=3, windDirectionDeg=90, solarWM2=500, diffuseFraction=0.25, pressurePa=101325),
                     passengers=[], operating=[], regions=regions(), emitters=[],
                     assumptions=[T("Winter reference day: air 0 degC, sky -12 degC, wind 3 m/s from the valley, 500 W/m2 normal irradiance; interior 20 degC with R_si 0.13 m2K/W.", "Winter-Referenztag: Luft 0 °C, Himmel -12 °C, Wind 3 m/s vom Tal, 500 W/m2 Normalstrahlung; Innenraum 20 °C mit R_si 0,13 m2K/W."),
                                  T("Walls U about 0.23, roof 0.19, cantilever soffits 0.31, triple glazing 0.6 W/m2K; earth-touching walls are counted with the terrain. The heat pump counts its electrical input (3 kW), the court lighting 0.6 kW.", "Wände U etwa 0,23, Dach 0,19, Untersichten der Auskragungen 0,31, Dreifachverglasung 0,6 W/m2K; erdberührte Wände zählen zum Gelände. Die Wärmepumpe zählt mit ihrer elektrischen Aufnahme (3 kW), die Spielfeldbeleuchtung mit 0,6 kW.")]),
        structure=dict(gravityMS2=9.81, dynamics="quasi-static", supports=["foundation"], assumptions=[
            T("Each storey box is a pair of storey-high reinforced-concrete bridge walls (220 mm, C30/37) that cantilever 3, 3 and 6 m beyond the front of the box below and back-span 8.5, 14.5 and 17.5 m into the hill; the tiny windows keep the walls working as deep beams. The boxes are fixed to the raft and strip foundations in the hill. The three cantilevers are members of their own with the mass of everything that hangs in them.",
              "Jede Geschossbox ist ein Paar geschosshoher Stahlbeton-Brückenwände (220 mm, C30/37), die 3, 3 und 6 m über die Front der Box darunter auskragen und 8,5, 14,5 und 17,5 m in den Hang zurückspannen; die kleinen Fenster erhalten die Scheibenwirkung. Die Boxen sind in Bodenplatte und Streifenfundamenten im Hang eingespannt. Die drei Auskragungen sind eigene Stäbe mit der Masse von allem, was in ihnen hängt.")], clinical=False),
        presentation=dict(defaultPose="self-weight", defaultClip="sun-and-shade", defaultScale=200),
        exports=["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        building=dict(site=dict(terrain="slope", access="street", slopePercent=40, terrainSolids=["terrain-street", "terrain-hill-west", "terrain-hill-east", "terrain-forecourt", "terrain-forecourt-paving", "terrain-flank-west", "terrain-flank-east", "terrain-core", "garden-stair-path"]),
                      storeys=[dict(id=s["id"], title=T(s["en"], s["de"]), floorLevelM=s["ffl"], heightM=CLEAR, belowGrade=(s["id"] == "cellar")) for s in STOREYS],
                      cantilevers=[dict(id=b, storey=st, spanM=L, structure="bridge-wall", roof="court" if b == "top-cantilever" else "plain") for (b, st, y, zs, L) in CANT],
                      pipes=[dict(id="court-arches", role="court-fence", colour=T("emerald green", "Smaragdgrün"), ral="RAL 6001", outerDiameterM=0.1397)],
                      features=["cellar", "veranda", "loggia", "rooftop-court"], court=dict(sport="badminton", lengthM=COURT_L, widthM=COURT_W, fenceHeightM=r6(PARAPET_TOP + ARCH_RISE - ROOF_TOP)), grossFloorAreaM2=round(gfa, 1)),
        completion="authored")
    return a, VOL, m


STOREYS_DE = [("ground-floor", "Erdgeschoss"), ("upper-floor", "1. Obergeschoss"), ("top-floor", "2. Obergeschoss")]


def main():
    a, VOL, m = asset()
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": a}
    with open(os.path.join(HERE, "🔣️.json"), "w") as f: json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    gen = os.path.join(HERE, "🗑️generated"); os.makedirs(gen, exist_ok=True)
    stats = dict(masses=m, solids={str(s): len(E) for s, E in VOL.items()}, shapes={k: {v: len(r["geometry"][v]) for v in ("elevation", "front", "plan")} for k, r in a["representations"].items()},
                 drawings={k: [(d["id"], len(d["geometry"])) for d in r["drawings"]] for k, r in a["representations"].items()})
    for (b, st, y, zs, L) in CANT:
        w = m[b] * 9.81 / L; wl = w + LIVE[b]
        stats[b] = dict(deadKNm=round(w / 1000, 1), serviceKNm=round(wl / 1000, 1), supportMomentKNm=round(wl * L * L / 2 / 1000, 0), tipDeflectionMm=round(wl * L ** 4 / (8 * E_C * SEC["secondMomentM4"]) * 1000, 2), limitMm=round(L / 250 * 1000, 1))
    stats["labelHits"] = [h for h in LABEL_HITS if h[3] > 0 or h[4] < 0.2]
    json.dump(stats, open(os.path.join(gen, "stats.json"), "w"), indent=1)
    print(json.dumps(stats)[:3000])


if __name__ == "__main__":
    main()
