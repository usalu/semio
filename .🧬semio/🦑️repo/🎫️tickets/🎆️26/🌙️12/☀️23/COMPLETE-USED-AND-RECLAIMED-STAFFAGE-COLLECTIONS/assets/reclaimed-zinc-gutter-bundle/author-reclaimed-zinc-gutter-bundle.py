"""🌧️ Authoritative author script of the staffage asset `reclaimed-zinc-gutter-bundle`: every hand-chosen number of the five reclaimed half-round
titanium-zinc gutters of nominal size 333, the two DN 100 downpipes, the four fascia brackets, the stop end, the tie wires and the bearers, and the
whole asset document built from them. Run it to regenerate `🔣️.json` next to it.

@see ../../brief.md
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "🔣️.json"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

L = 3.0
T_ZN = 0.0007
RC = 0.07685
RB = 0.00965
RISE_F = 0.010
RISE_B = 0.025
SPLAY = 0.002
FOLD = 0.011
PITCH = 0.0205
N_STACK = 4
L_CUT = 2.80
BEARER = 0.08
BEARER_L = 0.60
BEARER_Z = -0.04
X_BEAR = (0.3, 2.7)
YB = BEARER
Y0 = YB + T_ZN / 2 + RC
Y3 = Y0 + 3 * PITCH
PIPE_R = 0.05
PIPE_RI = PIPE_R - T_ZN
PIPE_L = 2.0
PIPE_X0 = 0.5
PIPE1 = (0.0, Y3 - (RC - T_ZN / 2) + PIPE_R)
PIPE2 = (0.1245, YB + PIPE_R)
ZG = -0.195
BR_T = 0.004
BR_W = 0.025
BR_RI = RC + T_ZN / 2
BR_RO = BR_RI + BR_T
YG = YB + BR_RO
X_BRACKET = (0.3, 1.1, 1.9, 2.7)
ARM_TOP = 0.080
X_HOOK_REST = (0.3, 0.325, 2.675, 2.7)
OUTLET_R = 0.048
CUTS50 = [(2.552 + 0.016 * i, 2.568 + 0.016 * i, w) for i, w in enumerate((0.0265, 0.0416, 0.0473, 0.0473, 0.0416, 0.0265))]
CUTS100 = [(2.552, 2.584, 0.0358), (2.584, 2.616, 0.048), (2.616, 2.648, 0.0358)]
WIRE = 0.003
X_WIRE = (0.75, 2.25)
LIFT = 0.80
INSTALL = 2.40
RHO_ZN = 7200.0
RHO_ST = 7850.0
RHO_TIMBER = 450.0
GIRTH_NOMINAL = 0.333
WATER_AREA = math.pi * 0.0765 ** 2 / 2
G = 9.81
RAIN = WATER_AREA * 1000.0 * G


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(x):
    """🔢️ A number rounded to the micrometre for the document."""
    return round(x + 0.0, 6)


def pts(seq):
    """📍️ Rounded point lists."""
    return [[r6(a), r6(b)] for a, b in seq]


def arc(r, a0, a1, n, cy=0.0, cz=0.0):
    """🌙️ Points (z, y) on a circle from angle a0 to a1 in degrees, n segments."""
    return [(cz + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]


def strip(line, t):
    """📏️ The closed outline of a sheet of thickness t along an open centre line (mitred offsets on both sides)."""
    left, right = [], []
    n = len(line)
    for i, (x, y) in enumerate(line):
        ax, ay = (line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]) if i > 0 else (line[1][0] - x, line[1][1] - y)
        bx, by = (line[i + 1][0] - x, line[i + 1][1] - y) if i < n - 1 else (ax, ay)
        la, lb = math.hypot(ax, ay), math.hypot(bx, by)
        n1 = (-ay / la, ax / la)
        n2 = (-by / lb, bx / lb)
        mx, my = n1[0] + n2[0], n1[1] + n2[1]
        ml = math.hypot(mx, my)
        mx, my = mx / ml, my / ml
        k = (t / 2) / max(mx * n1[0] + my * n1[1], 0.35)
        left.append((x + mx * k, y + my * k))
        right.append((x - mx * k, y - my * k))
    return left + right[::-1]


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


def thin(poly_points, eps):
    """✂️ A convex ring without the vertices closer than eps to their predecessor."""
    out = []
    for q in poly_points:
        if not out or math.dist(q, out[-1]) > eps:
            out.append(q)
    if math.dist(out[0], out[-1]) <= eps:
        out.pop()
    return out


def grow(ring, d):
    """🎈️ A counter-clockwise convex ring offset outwards by d (mitred)."""
    out = []
    n = len(ring)
    for i in range(n):
        p0, p1, p2 = ring[i - 1], ring[i], ring[(i + 1) % n]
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


def move(points, dz, dy):
    """➡️ Points shifted in the cross-section plane."""
    return [(z + dz, y + dy) for z, y in points]


def area(p):
    """📐️ Shoelace area of a simple polygon."""
    return abs(sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p)))) / 2


def perimeter(p):
    """📏️ Perimeter of a closed polygon."""
    return sum(math.dist(p[i], p[(i + 1) % len(p)]) for i in range(len(p)))


def length(line):
    """📏️ Length of an open polyline."""
    return sum(math.dist(line[i], line[i + 1]) for i in range(len(line) - 1))


def box_zy(p):
    """🔲️ (zmin, zmax, ymin, ymax) of points."""
    return min(q[0] for q in p), max(q[0] for q in p), min(q[1] for q in p), max(q[1] for q in p)


def line_section(line, t):
    """🧮️ Area, centroid height and second moment about the horizontal centroid axis of a thin-walled open section."""
    a = sy = 0.0
    for i in range(len(line) - 1):
        l = math.dist(line[i], line[i + 1])
        a += l * t
        sy += l * t * (line[i][1] + line[i + 1][1]) / 2
    c = sy / a
    i2 = 0.0
    for i in range(len(line) - 1):
        l = math.dist(line[i], line[i + 1])
        dy = line[i + 1][1] - line[i][1]
        i2 += l * t * ((line[i][1] + line[i + 1][1]) / 2 - c) ** 2 + t * l * dy * dy / 12
    return a, c, i2


def gutter_line_50():
    """🌧️ Centre line of the gutter section at 1:50 about the circle centre: water fold, splayed back riser, half round in 16 chords, front riser, bead rolled outwards over 270 degrees."""
    back = [(RC + SPLAY + FOLD * math.sqrt(0.5), RISE_B - FOLD * math.sqrt(0.5)), (RC + SPLAY, RISE_B)]
    bead = [(-RC - RB + RB * math.cos(math.radians(a)), RISE_F + RB * math.sin(math.radians(a))) for a in (0, 45, 90, 135, 180, 225, 270)]
    return back + arc(RC, 0, -180, 16) + bead


def gutter_line_100():
    """🌧️ Centre line at 1:100: the 11 mm fold is gone, the half round has 10 chords, the 20 mm bead is a five-chord roll."""
    bead = [(-RC - RB + RB * math.cos(math.radians(a)), RISE_F + RB * math.sin(math.radians(a))) for a in (0, 54, 108, 162, 216, 270)]
    return [(RC + SPLAY, RISE_B)] + arc(RC, 0, -180, 10) + bead


def gutter_line_200():
    """🌧️ Centre line at 1:200: eight chords, the bead (20 mm, below the 30 mm feature) is the front riser drawn up to the bead top."""
    return [(RC + SPLAY, RISE_B)] + arc(RC, 0, -180, 8) + [(-RC, 0.020)]


def gutter_line_500():
    """🌧️ Centre line of the thermal sheet at 1:500: six chords and two straight risers."""
    return [(RC, RISE_B)] + arc(RC, 0, -180, 6) + [(-RC, 0.020)]


def pack(n, bead_column):
    """🥞️ Outline of the nested pack about the centre of the lowest gutter: outer face of the lowest, inner face of the uppermost gutter, n chords per half round, optionally with the column of the four beads."""
    ro, ri, up = RC + T_ZN / 2, RC - T_ZN / 2, 3 * PITCH
    out = [(ro + SPLAY, up + RISE_B)] + arc(ro, 0, -180, n)
    if bead_column:
        out += [(-RC - 2 * RB - T_ZN / 2, 0.0), (-RC - 2 * RB - T_ZN / 2, up + 0.020)]
    else:
        out += [(-ro, up + 0.020)]
    out += [(-ri, up + 0.020)] + arc(ri, -180, 0, n, cy=up) + [(ri + SPLAY, up + RISE_B)]
    return out


def dee(n, r):
    """🅳️ A filled half round with its risers about the circle centre (stop end, generalised bars): n chords."""
    return arc(r, 0, -180, n) + [(-r, 0.020), (r + SPLAY, RISE_B)]


def ring(n, r, c):
    """⭕️ A regular n-gon of circumradius r about c = (z, y)."""
    return [(c[0] + r * math.cos(2 * math.pi * k / n), c[1] + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def hook_50():
    """🪝️ Section of a gutter bracket at 1:50 about the gutter circle centre: 25 x 4 mm flat steel bent to a half round in 16 chords, cranked 10 mm outwards behind the water fold and run up as the nailing arm."""
    return arc(BR_RO, -180, 0, 16) + [(0.0915, 0.014), (0.0915, ARM_TOP), (0.0875, ARM_TOP), (0.0875, 0.016)] + arc(BR_RI, 0, -180, 16)


def hook_100():
    """🪝️ Section of a bracket at 1:100: the hook in 10 chords, crank and nailing arm."""
    return arc(BR_RO, -180, 0, 10) + [(0.0915, 0.014), (0.0915, ARM_TOP), (0.0875, ARM_TOP), (0.0875, 0.016)] + arc(BR_RI, 0, -180, 10)


def hook_200():
    """🪝️ Section of a bracket at 1:200: the hook in eight chords, the arm straight up the back without the crank."""
    return arc(BR_RO, -180, 0, 8) + [(0.0836, 0.004), (0.0836, ARM_TOP), (0.0796, ARM_TOP), (0.0796, 0.004)] + arc(BR_RI, 0, -180, 8)


def hook_500():
    """🪝️ Section of a bracket at 1:500: the hook in six chords and the straight arm."""
    return arc(BR_RO, -180, 0, 6) + [(0.0836, 0.004), (0.0836, ARM_TOP), (0.0796, ARM_TOP), (0.0796, 0.004)] + arc(BR_RI, 0, -180, 6)


def split(line, w):
    """✂️ The back and the front part of a gutter centre line that an opening of half width w in the trough bottom leaves."""
    yc = -math.sqrt(RC ** 2 - w ** 2)
    i = next(k for k, (z, y) in enumerate(line) if y < 0 and z < w)
    j = max(k for k, (z, y) in enumerate(line) if y < 0 and z > -w)
    return line[:i] + [(w, yc)], [(-w, yc)] + line[j + 1:]


def outlet_notch(cuts, y0, y1):
    """🕳️ The lone gutter in elevation (x, y) between its bottom y0 and an upper edge y1: the old outlet opening leaves a stepped notch in the bottom line, one step per slice, as deep as the sheet edge each slice keeps."""
    steps = [q for u0, u1, w in cuts for q in ((u0, -math.sqrt(RC ** 2 - w ** 2) - T_ZN / 2), (u1, -math.sqrt(RC ** 2 - w ** 2) - T_ZN / 2))]
    return [(0, YG - YB + y0), (cuts[0][0], YG - YB + y0)] + [(x, YG - YB + y) for x, y in steps] + [(cuts[-1][1], YG - YB + y0), (L, YG - YB + y0), (L, YG - YB + y1), (0, YG - YB + y1)]


def outlet_ring(cuts):
    """🕳️ The stepped outline in plan (x, z) of the old outlet opening that the slices of a scale cut."""
    return [q for u0, u1, w in cuts for q in ((u0, ZG - w), (u1, ZG - w))] + [q for u0, u1, w in reversed(cuts) for q in ((u1, ZG + w), (u0, ZG + w))]



def wire_rings(points):
    """➰️ Hole, centre line and outer ring of a tie wire drawn tight round the given section points."""
    h = thin(hull(points), 0.004)
    return h, grow(h, WIRE / 2), grow(h, WIRE)


LINE50 = gutter_line_50()
GIRTH = length(LINE50)
SEC_A, SEC_C, SEC_I = line_section(LINE50, T_ZN)
STOP50 = dee(16, RC + T_ZN / 2)
M_GUTTER = GIRTH * T_ZN * RHO_ZN * L
M_GUTTER_CUT = GIRTH * T_ZN * RHO_ZN * L_CUT
M_STOP = area(STOP50) * T_ZN * RHO_ZN
M_PIPE = GIRTH_NOMINAL * T_ZN * RHO_ZN * PIPE_L
HOOK_LEN = math.pi * (BR_RI + BR_RO) / 2 + math.hypot(0.0103, 0.015) + ARM_TOP - 0.015
M_BRACKET = HOOK_LEN * BR_W * BR_T * RHO_ST
M_BEARER = BEARER * BEARER * BEARER_L * RHO_TIMBER
STACK_POINTS_50 = move(strip(LINE50, T_ZN), 0, Y0) + move(strip(LINE50, T_ZN), 0, Y3) + ring(32, PIPE_R, PIPE1) + ring(32, PIPE_R, PIPE2)
WIRE50 = wire_rings(STACK_POINTS_50)
WIRE_LEN = perimeter(WIRE50[1])
M_WIRE = WIRE_LEN * math.pi * (WIRE / 2) ** 2 * RHO_ST
M_BUNDLE = 3 * M_GUTTER + M_GUTTER_CUT + 2 * M_PIPE + 2 * M_WIRE
M_GUTTER_BONE = M_GUTTER + M_STOP
M_BRACKETS = 4 * M_BRACKET
M_TOTAL = M_BUNDLE + M_GUTTER_BONE + M_BRACKETS + 2 * M_BEARER
COM_X_BUNDLE = (3 * M_GUTTER * L / 2 + M_GUTTER_CUT * L_CUT / 2 + (2 * M_PIPE + 2 * M_WIRE) * 1.5) / M_BUNDLE
COM_Y_BUNDLE = (M_GUTTER * (3 * (Y0 + SEC_C) + 3 * PITCH) + M_GUTTER_CUT * (Y3 + SEC_C) + M_PIPE * (PIPE1[1] + PIPE2[1])) / (M_BUNDLE - 2 * M_WIRE) - YB
COM_X_GUTTER = (M_GUTTER * L / 2 + M_STOP * L) / M_GUTTER_BONE
I_PIPE = math.pi * (PIPE_R - T_ZN / 2) ** 3 * T_ZN
A_PIPE = 2 * math.pi * (PIPE_R - T_ZN / 2) * T_ZN
PACK50 = pack(16, True)
AREA_GUTTER = 2 * GIRTH * L + 2 * area(STOP50)
AREA_PACK = perimeter(PACK50) * L + 2 * area(PACK50)
AREA_PIPES = 2 * (2 * math.pi * (PIPE_R + PIPE_RI) * PIPE_L + 2 * math.pi * (PIPE_R ** 2 - PIPE_RI ** 2))
AREA_BRACKET = 2 * (BR_W + BR_T) * HOOK_LEN + 2 * BR_W * BR_T
AREA_WIRE = WIRE_LEN * 4 * WIRE
AREA_FITTINGS = 4 * AREA_BRACKET + 2 * AREA_WIRE
AREA_BEARERS = 2 * (2 * BEARER * BEARER + 4 * BEARER * BEARER_L)
TOP = max(q[1] for q in WIRE50[2])
HEIGHT = TOP
GZ = box_zy(move(strip(LINE50, T_ZN), ZG, YG))
SZ = box_zy(move(strip(LINE50, T_ZN), 0, Y0))
WZ = box_zy(WIRE50[2])
STAY_REIN = G * (M_BUNDLE + 2 * M_BEARER)
STAY_REIN_B = G * (M_BUNDLE * COM_X_BUNDLE + M_BEARER * (X_BEAR[0] + X_BEAR[1]) - (M_BUNDLE + 2 * M_BEARER) * X_BEAR[0]) / (X_BEAR[1] - X_BEAR[0])
STAY_REIN_A = STAY_REIN - STAY_REIN_B
STAY_LIFT = G * (M_GUTTER_BONE + M_BRACKETS + 2 * M_BEARER)
STAY_LIFT_B = G * (M_GUTTER_BONE * COM_X_GUTTER + M_BRACKETS * 1.5 + M_BEARER * (X_BEAR[0] + X_BEAR[1]) - (M_GUTTER_BONE + M_BRACKETS + 2 * M_BEARER) * X_BEAR[0]) / (X_BEAR[1] - X_BEAR[0])
STAY_LIFT_A = STAY_LIFT - STAY_LIFT_B

# ----------------------------------------------------------------------------- constructors


def shape(sid, bone, role, z, filled, tone, geo, region=None, regions=None, material=None, pen=None):
    """✏️ One authored 2D shape."""
    s = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if regions:
        s["regions"] = regions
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


def path(d):
    """〰️ Path geometry."""
    return {"kind": "path", "d": d}


def seg(a, b):
    """➖️ One SVG line subpath."""
    return f"M {r6(a[0])} {r6(a[1])} L {r6(b[0])} {r6(b[1])}"


def solid(sid, bone, material, tone, geo, **extra):
    """🧊️ One volume solid."""
    s = {"id": sid, "bone": bone, "material": material, "role": "body", "tone": tone}
    s.update(geo)
    s.update(extra)
    return s


def prism(section, u0, u1, by, bz, hole=None):
    """🧊️ A cross-section given in world (z, y) extruded along the bone from u0 to u1; by and bz are the rest height and lateral place of the bone."""
    g = {"kind": "extrude", "profile": pts([(y - by, z - bz) for z, y in section]), "plane": "yz", "from": r6(u0), "to": r6(u1)}
    if hole:
        g["holes"] = [pts([(y - by, z - bz) for z, y in hole])]
    return g


def box(size, at):
    """🧊️ A box at a bone-local centre."""
    return {"kind": "box", "size": [r6(v) for v in size], "transform": {"translation": [r6(v) for v in at]}}


def ref(sid, of, **label):
    """🔗️ A reference to a body solid."""
    out = {"id": sid, "of": of}
    out.update(label)
    return out


def own(s, **label):
    """🏷️ A solid of the thermal or structure list with its labels."""
    out = dict(s)
    out.update(label)
    return out


ZN, GS, TB = "titanium-zinc-patinated", "galvanised-steel", "yard-softwood"
TONE = {"gutter": 0.62, "stack": 0.56, "stack-far": 0.48, "pipe": 0.66, "bracket": 0.3, "bearer": 0.4, "wire": 0.25, "stop": 0.7}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
GB = ("gutter", YB, ZG)
BB = ("bundle", YB, 0.0)


def ground(view):
    """➖️ The yard ground line, carried by a bearer."""
    if view == "elevation":
        return [shape("ground", "bearer-a", "ground", 0, False, 0.5, poly([(-X_BEAR[0] - 0.2, 0), (L - X_BEAR[0] + 0.2, 0)], closed=False))]
    return [shape("ground", "bearer-a", "ground", 0, False, 0.5, poly([(BEARER_Z - BEARER_L / 2 - 0.1, 0), (BEARER_Z + BEARER_L / 2 + 0.1, 0)], closed=False))]


def bearers_2d(view):
    """🪵️ The two squared-timber bearers of one view."""
    out = []
    for k, c in enumerate("ab"):
        if view == "elevation":
            g = rect(-BEARER / 2, 0, BEARER, BEARER)
        elif view == "front":
            g = rect(BEARER_Z - BEARER_L / 2, 0, BEARER_L, BEARER)
        else:
            g = rect(X_BEAR[k] - BEARER / 2, BEARER_Z - BEARER_L / 2, BEARER, BEARER_L)
        out.append(shape(f"bearer-{c}", f"bearer-{c}", "body", 0.3, True, TONE["bearer"], g, region="bearers", material=TB))
    return out


def bearers_3d():
    """🪵️ The two squared-timber bearers as boxes."""
    return [solid(f"bearer-{c}", f"bearer-{c}", TB, TONE["bearer"], box((BEARER, BEARER, BEARER_L), (0, BEARER / 2, BEARER_Z))) for c in "ab"]


def hooks_2d(view, section, pen, arm_from, under):
    """🪝️ The four brackets of one view from the section of the scale; `under` paints them behind the stack block."""
    z0, z1, y0, y1 = box_zy(section)
    out = []
    for k in range(4):
        b = f"hook-{k + 1}"
        if view == "elevation":
            out.append(shape(b, b, "body", 0.7 if under else 2.5, True, TONE["bracket"], rect(-BR_W / 2, YG - YB + y0, BR_W, -y0), region="fittings", material=GS, pen=pen))
            out.append(shape(f"{b}-arm", b, "body", 0.7 if under else 1.9, True, TONE["bracket"], rect(-BR_W / 2, YG - YB + arm_from, BR_W, y1 - arm_from), region="fittings", material=GS, pen=pen))
        elif view == "front":
            out.append(shape(b, b, "body", 1.95, True, TONE["bracket"], poly(move(section, ZG, YG)), region="fittings", material=GS, pen=pen))
        else:
            out.append(shape(b, b, "body", 1.9, True, TONE["bracket"], rect(X_HOOK_REST[k] - BR_W / 2, ZG + z0, BR_W, z1 - z0), region="fittings", material=GS, pen=pen))
    return out


def hooks_3d(section):
    """🪝️ The four brackets as extrusions of the section of the scale, each on its own bone."""
    return [solid(f"hook-{k + 1}", f"hook-{k + 1}", GS, TONE["bracket"], prism(move(section, ZG, YG), -BR_W / 2, BR_W / 2, YB, ZG)) for k in range(4)]


def gutter_3d(line, cuts):
    """🌧️ The lone gutter as sheet slices along its axis: whole section before and behind the old outlet, two side strips in every slice of the opening."""
    st = move(strip(line, T_ZN), ZG, YG)
    out = [solid("gutter", "gutter", ZN, TONE["gutter"], prism(st, 0, cuts[0][0], YB, ZG))]
    for n, (u0, u1, w) in enumerate(cuts):
        for side, part in zip(("back", "front"), split(line, w)):
            out.append(solid(f"gutter-outlet-{n + 1}-{side}", "gutter", ZN, TONE["gutter"], prism(move(strip(part, T_ZN), ZG, YG), u0, u1, YB, ZG)))
    out.append(solid("gutter-end", "gutter", ZN, TONE["gutter"], prism(st, cuts[-1][1], L - T_ZN, YB, ZG)))
    return out


HOOK_IDS = [f"hook-{k}" for k in (1, 2, 3, 4)]
HOOK_MEMBERS = [ref(f"st-{i}", i, member=i, part="member") for i in HOOK_IDS]
HOOK_REGIONS = [ref(f"th-{i}", i, region="fittings") for i in HOOK_IDS]

BEARER_MEMBERS = [ref(f"st-bearer-{c}", f"bearer-{c}", member=f"bearer-{c}", part="member") for c in "ab"]

# ----------------------------------------------------------------------------- 1:50

def rep_50():
    """🗺️ The drawings of 1:50: every gutter with bead and water fold, pipes as rings, brackets, stop end, tie wires, traces of use."""
    st = strip(LINE50, T_ZN)
    ybead = RISE_F + RB + T_ZN / 2
    ytop = RISE_B + T_ZN / 2
    ybot = -RC - T_ZN / 2
    el = bearers_2d("elevation")
    el.append(shape("pipe-beside", "bundle", "body", 0.5, True, TONE["pipe"], rect(PIPE_X0, PIPE2[1] - PIPE_R - YB, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    el.append(shape("pipe-in-trough", "bundle", "body", 0.6, True, TONE["pipe"], rect(PIPE_X0, PIPE1[1] - PIPE_R - YB, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    el.append(shape("stack-back-edge-3", "bundle", "body", 0.7, True, TONE["stack-far"], rect(0, Y0 - YB + 2 * PITCH + ybot, L, ytop - ybot), region="bundle-gutters", material=ZN))
    el.append(shape("stack-back-edge-4", "bundle", "body", 0.8, True, TONE["stack-far"], rect(0, Y3 - YB + ybot, L_CUT, ytop - ybot), region="bundle-gutters", material=ZN))
    for k in (3, 2, 1, 0):
        el.append(shape(f"stack-gutter-{k + 1}", "bundle", "body", 1.3 - 0.1 * k, True, TONE["stack"] + 0.02 * k, rect(0, Y0 - YB + k * PITCH + ybot, L_CUT if k == 3 else L, ybead - ybot), region="bundle-gutters", material=ZN, pen=0.18))
    el.append(shape("stack-solder", "bundle", "texture", 1.5, False, 0.3, path(" ".join(seg((x, Y0 - YB + ybot + 0.004), (x, Y0 - YB - 0.004)) for x in (0.03, L - 0.03))), region="bundle-gutters"))
    for k, x in enumerate(X_WIRE):
        el.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.6, False, TONE["wire"], poly([(x, WZ[2] + WIRE / 2 - YB), (x, WZ[3] - WIRE / 2 - YB)], closed=False), region="fittings", pen=0.13))
    el.append(shape("gutter-back-edge", "gutter", "body", 2, True, TONE["stack-far"], poly(outlet_notch(CUTS50, ybot, ytop)), region="gutter-reinstalled", material=ZN))
    el.append(shape("gutter", "gutter", "body", 2.1, True, TONE["gutter"], poly(outlet_notch(CUTS50, ybot, ybead)), region="gutter-reinstalled", material=ZN))
    el.append(shape("gutter-bead", "gutter", "detail", 2.2, False, 0.3, poly([(0, YG - YB), (L, YG - YB)], closed=False), region="gutter-reinstalled"))
    el.append(shape("gutter-solder", "gutter", "texture", 2.3, False, 0.3, path(seg((0.03, YG - YB + ybot + 0.004), (0.03, YG - YB - 0.004)) + " " + seg((L - 0.012, YG - YB + ybot + 0.004), (L - 0.012, YG - YB - 0.004))), region="gutter-reinstalled"))
    el += hooks_2d("elevation", hook_50(), 0.18, RISE_B + T_ZN / 2, False)
    el += ground("elevation")

    fr = bearers_2d("front")
    for k in range(N_STACK):
        fr.append(shape(f"stack-gutter-{k + 1}", "bundle", "body", 1 + 0.1 * k, True, TONE["stack"], poly(move(st, 0, Y0 + k * PITCH)), region="bundle-gutters", material=ZN, pen=0.18))
    for name, c in (("pipe-in-trough", PIPE1), ("pipe-beside", PIPE2)):
        fr.append(shape(name, "bundle", "body", 1.5, True, TONE["pipe"], path(sub(ring(32, PIPE_R, c)) + " " + sub(ring(32, PIPE_RI, c)[::-1])), region="downpipes", material=ZN, pen=0.18))
    for c in "ab":
        fr.append(shape(f"wire-{c}", "bundle", "detail", 1.7, False, TONE["wire"], poly(WIRE50[1]), region="fittings", pen=0.13))
    fr += hooks_2d("front", hook_50(), 0.18, 0, False)
    fr.append(shape("hook-nail-holes", "hook-4", "texture", 2.05, False, 0.2, path(seg((ZG + 0.0875, YG + 0.04), (ZG + 0.0915, YG + 0.04)) + " " + seg((ZG + 0.0875, YG + 0.065), (ZG + 0.0915, YG + 0.065))), region="fittings"))
    fr.append(shape("stop-end", "gutter", "body", 2.1, True, TONE["stop"], poly(move(STOP50, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.18))
    fr.append(shape("gutter", "gutter", "body", 2.2, True, TONE["gutter"], poly(move(st, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.18))
    fr.append(shape("stop-end-solder", "gutter", "texture", 2.3, False, 0.3, poly(move(arc(RC - 0.006, -8, -172, 14), ZG, YG), closed=False), region="gutter-reinstalled"))
    fr += ground("front")

    pl = bearers_2d("plan")
    pl.append(shape("pipe-beside", "bundle", "body", 1, True, TONE["pipe"], rect(PIPE_X0, PIPE2[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    pl.append(shape("stack-gutter-3", "bundle", "body", 1, True, TONE["stack-far"], rect(0, SZ[0], L, SZ[1] - SZ[0]), region="bundle-gutters", material=ZN))
    pl.append(shape("stack-gutter-4", "bundle", "body", 1.2, True, TONE["stack"], rect(0, SZ[0], L_CUT, SZ[1] - SZ[0]), region="bundle-gutters", material=ZN))
    pl.append(shape("stack-edges", "bundle", "detail", 1.3, False, 0.3, path(seg((0, -RC), (L_CUT, -RC)) + " " + seg((0, RC + SPLAY), (L_CUT, RC + SPLAY))), region="bundle-gutters"))
    pl.append(shape("stack-solder", "bundle", "texture", 1.35, False, 0.3, path(seg((0.03, -RC + 0.004), (0.03, RC - 0.004)) + " " + seg((L - 0.03, -RC + 0.004), (L - 0.03, RC - 0.004))), region="bundle-gutters"))
    pl.append(shape("pipe-in-trough", "bundle", "body", 1.5, True, TONE["pipe"], rect(PIPE_X0, PIPE1[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    pl.append(shape("pipe-seams", "bundle", "texture", 1.6, False, 0.3, path(seg((PIPE_X0, 0.012), (PIPE_X0 + PIPE_L, 0.012)) + " " + seg((PIPE_X0, PIPE2[0] + 0.012), (PIPE_X0 + PIPE_L, PIPE2[0] + 0.012))), region="downpipes"))
    for k, x in enumerate(X_WIRE):
        pl.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.7, False, TONE["wire"], poly([(x, WZ[0] + WIRE / 2), (x, WZ[1] - WIRE / 2)], closed=False), region="fittings", pen=0.13))
    pl += hooks_2d("plan", hook_50(), 0.18, 0, False)
    pl.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], path(sub([(0, GZ[0]), (L, GZ[0]), (L, GZ[1]), (0, GZ[1])]) + " " + sub(outlet_ring(CUTS50))), region="gutter-reinstalled", material=ZN))
    pl.append(shape("gutter-edges", "gutter", "detail", 2.1, False, 0.3, path(seg((0, ZG - RC), (L, ZG - RC)) + " " + seg((0, ZG + RC + SPLAY), (L, ZG + RC + SPLAY))), region="gutter-reinstalled"))
    pl.append(shape("gutter-solder", "gutter", "texture", 2.3, False, 0.3, path(seg((0.03, ZG - RC + 0.004), (0.03, ZG + RC - 0.004)) + " " + seg((L - 0.012, ZG - RC + 0.004), (L - 0.012, ZG + RC - 0.004))), region="gutter-reinstalled"))
    return {"elevation": el, "front": fr, "plan": pl}


def body_50():
    """🧊️ The body of 1:50: four nested sheets, two hollow pipes, the gutter with stop end, four cranked brackets on their own bones, the outlet opening cut in six slices, two tie wires."""
    st = strip(LINE50, T_ZN)
    hole, _, outer = WIRE50
    out = bearers_3d()
    out.append(solid("stack-gutters", "bundle", ZN, TONE["stack"], prism(move(st, 0, Y0), 0, L, YB, 0), repeat={"count": 3, "translation": [0, PITCH, 0]}))
    out.append(solid("stack-gutter-cut", "bundle", ZN, TONE["stack"] + 0.04, prism(move(st, 0, Y3), 0, L_CUT, YB, 0)))
    out.append(solid("pipe-in-trough", "bundle", ZN, TONE["pipe"], prism(ring(32, PIPE_R, PIPE1), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(32, PIPE_RI, PIPE1))))
    out.append(solid("pipe-beside", "bundle", ZN, TONE["pipe"], prism(ring(32, PIPE_R, PIPE2), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(32, PIPE_RI, PIPE2))))
    for k, x in enumerate(X_WIRE):
        out.append(solid(f"wire-{'ab'[k]}", "bundle", GS, TONE["wire"], prism(outer, x - WIRE / 2, x + WIRE / 2, YB, 0, hole), slender=True))
    out += gutter_3d(LINE50, CUTS50)
    out.append(solid("stop-end", "gutter", ZN, TONE["stop"], prism(move(STOP50, ZG, YG), L - T_ZN, L, YB, ZG), sheet=True))
    out += hooks_3d(hook_50())
    return out


def thermal_50():
    """🌡️ The thermal list of 1:50: body surfaces by region, the nested gutters as one closed pack."""
    out = [ref(f"th-{s['id']}", s["id"], region="gutter-reinstalled") for s in gutter_3d(LINE50, CUTS50)] + [ref("th-stop-end", "stop-end", region="gutter-reinstalled")]
    out.append(own(solid("th-pack", "bundle", ZN, TONE["stack"], prism(move(PACK50, 0, Y0), 0, L, YB, 0)), region="bundle-gutters"))
    out += [ref("th-pipe-in-trough", "pipe-in-trough", region="downpipes"), ref("th-pipe-beside", "pipe-beside", region="downpipes")]
    out += HOOK_REGIONS + [ref("th-wire-a", "wire-a", region="fittings"), ref("th-wire-b", "wire-b", region="fittings")]
    out += [ref(f"th-bearer-{c}", f"bearer-{c}", region="bearers") for c in "ab"]
    return out


def structure_50():
    """🏗️ The structure list of 1:50: the sheets, pipes and wires are the members themselves."""
    out = [ref(f"st-{i}", i, member="bundle", part="member") for i in ("stack-gutters", "stack-gutter-cut", "pipe-in-trough", "pipe-beside", "wire-a", "wire-b")]
    out += [ref(f"st-{s['id']}", s["id"], member="gutter", part="member") for s in gutter_3d(LINE50, CUTS50)] + HOOK_MEMBERS
    return out + BEARER_MEMBERS


# ----------------------------------------------------------------------------- 1:100

LINE100 = gutter_line_100()
STOP100 = dee(10, RC + T_ZN / 2)
WIRE100 = wire_rings(move(strip(LINE100, T_ZN), 0, Y0) + move(strip(LINE100, T_ZN), 0, Y3) + ring(24, PIPE_R, PIPE1) + ring(24, PIPE_R, PIPE2))
PACK100 = pack(10, True)


def rep_100():
    """🗺️ The drawings of 1:100: gutters with a simplified bead and no fold, the three lower gutters one outline in side view, brackets with nailing arms, the outlet opening."""
    st = strip(LINE100, T_ZN)
    sz, gz, wz = box_zy(move(st, 0, Y0)), box_zy(move(st, ZG, YG)), box_zy(WIRE100[2])
    ybead, ytop, ybot = RISE_F + RB + T_ZN / 2, RISE_B + T_ZN / 2, -RC - T_ZN / 2
    el = bearers_2d("elevation")
    el.append(shape("pipes", "bundle", "body", 0.5, True, TONE["pipe"], rect(PIPE_X0, PIPE2[1] - PIPE_R - YB, PIPE_L, PIPE1[1] + PIPE_R - PIPE2[1] + PIPE_R), region="downpipes", material=ZN))
    el.append(shape("stack-top", "bundle", "body", 0.8, True, TONE["stack-far"], rect(0, Y3 - YB + ybot, L_CUT, ytop - ybot), region="bundle-gutters", material=ZN))
    el.append(shape("stack-lower", "bundle", "body", 1, True, TONE["stack"], rect(0, Y0 - YB + ybot, L, 2 * PITCH + ytop - ybot), region="bundle-gutters", material=ZN))
    el.append(shape("stack-beads", "bundle", "detail", 1.1, False, 0.3, path(" ".join(seg((0, Y0 - YB + k * PITCH + ybead), (L, Y0 - YB + k * PITCH + ybead)) for k in (0, 1))), region="bundle-gutters"))
    for k, x in enumerate(X_WIRE):
        el.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.6, False, TONE["wire"], poly([(x, wz[2] + WIRE / 2 - YB), (x, wz[3] - WIRE / 2 - YB)], closed=False), region="fittings"))
    el.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], rect(0, YG - YB + ybot, L, ytop - ybot), region="gutter-reinstalled", material=ZN))
    el += hooks_2d("elevation", hook_100(), 0.2, RISE_B + T_ZN / 2, False)
    el += ground("elevation")

    fr = bearers_2d("front")
    for k in range(N_STACK):
        fr.append(shape(f"stack-gutter-{k + 1}", "bundle", "body", 1 + 0.1 * k, True, TONE["stack"], poly(move(st, 0, Y0 + k * PITCH)), region="bundle-gutters", material=ZN, pen=0.13))
    for name, c in (("pipe-in-trough", PIPE1), ("pipe-beside", PIPE2)):
        fr.append(shape(name, "bundle", "body", 1.5, True, TONE["pipe"], path(sub(ring(24, PIPE_R, c)) + " " + sub(ring(24, PIPE_RI, c)[::-1])), region="downpipes", material=ZN, pen=0.1))
    for c in "ab":
        fr.append(shape(f"wire-{c}", "bundle", "detail", 1.7, False, TONE["wire"], poly(WIRE100[1]), region="fittings"))
    fr += hooks_2d("front", hook_100(), 0.2, 0, False)
    fr.append(shape("stop-end", "gutter", "body", 2.1, True, TONE["stop"], poly(move(STOP100, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.13))
    fr.append(shape("gutter", "gutter", "body", 2.2, True, TONE["gutter"], poly(move(st, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.13))
    fr += ground("front")

    pl = bearers_2d("plan")
    pl.append(shape("pipe-beside", "bundle", "body", 1, True, TONE["pipe"], rect(PIPE_X0, PIPE2[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    pl.append(shape("stack-lower", "bundle", "body", 1, True, TONE["stack-far"], rect(0, sz[0], L, sz[1] - sz[0]), region="bundle-gutters", material=ZN))
    pl.append(shape("stack-top", "bundle", "body", 1.2, True, TONE["stack"], rect(0, sz[0], L_CUT, sz[1] - sz[0]), region="bundle-gutters", material=ZN))
    pl.append(shape("pipe-in-trough", "bundle", "detail", 1.5, False, 0.3, rect(PIPE_X0, PIPE1[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes"))
    for k, x in enumerate(X_WIRE):
        pl.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.7, False, TONE["wire"], poly([(x, wz[0] + WIRE / 2), (x, wz[1] - WIRE / 2)], closed=False), region="fittings"))
    pl += hooks_2d("plan", hook_100(), 0.2, 0, False)
    pl.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], path(sub([(0, gz[0]), (L, gz[0]), (L, gz[1]), (0, gz[1])]) + " " + sub(outlet_ring(CUTS100))), region="gutter-reinstalled", material=ZN))
    pl.append(shape("gutter-bead", "gutter", "detail", 2.1, False, 0.3, poly([(0, ZG - RC), (L, ZG - RC)], closed=False), region="gutter-reinstalled"))
    return {"elevation": el, "front": fr, "plan": pl}


def body_100():
    """🧊️ The body of 1:100: the sheets with a five-chord bead, 24-sided pipes, brackets with crank and arm, the outlet opening cut in three slices."""
    st = strip(LINE100, T_ZN)
    hole, _, outer = WIRE100
    out = bearers_3d()
    out.append(solid("stack-gutters", "bundle", ZN, TONE["stack"], prism(move(st, 0, Y0), 0, L, YB, 0), repeat={"count": 3, "translation": [0, PITCH, 0]}))
    out.append(solid("stack-gutter-cut", "bundle", ZN, TONE["stack"] + 0.04, prism(move(st, 0, Y3), 0, L_CUT, YB, 0)))
    out.append(solid("pipe-in-trough", "bundle", ZN, TONE["pipe"], prism(ring(24, PIPE_R, PIPE1), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(24, PIPE_RI, PIPE1))))
    out.append(solid("pipe-beside", "bundle", ZN, TONE["pipe"], prism(ring(24, PIPE_R, PIPE2), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(24, PIPE_RI, PIPE2))))
    for k, x in enumerate(X_WIRE):
        out.append(solid(f"wire-{'ab'[k]}", "bundle", GS, TONE["wire"], prism(outer, x - WIRE / 2, x + WIRE / 2, YB, 0, hole), slender=True))
    out += gutter_3d(LINE100, CUTS100)
    out.append(solid("stop-end", "gutter", ZN, TONE["stop"], prism(move(STOP100, ZG, YG), L - T_ZN, L, YB, ZG), sheet=True))
    out += hooks_3d(hook_100())
    return out


def thermal_100():
    """🌡️ The thermal list of 1:100."""
    out = [ref(f"th-{s['id']}", s["id"], region="gutter-reinstalled") for s in gutter_3d(LINE100, CUTS100)] + [ref("th-stop-end", "stop-end", region="gutter-reinstalled")]
    out.append(own(solid("th-pack", "bundle", ZN, TONE["stack"], prism(move(PACK100, 0, Y0), 0, L, YB, 0)), region="bundle-gutters"))
    out += [ref("th-pipe-in-trough", "pipe-in-trough", region="downpipes"), ref("th-pipe-beside", "pipe-beside", region="downpipes")]
    out += HOOK_REGIONS + [ref("th-wire-a", "wire-a", region="fittings"), ref("th-wire-b", "wire-b", region="fittings")]
    out += [ref(f"th-bearer-{c}", f"bearer-{c}", region="bearers") for c in "ab"]
    return out


def structure_100():
    """🏗️ The structure list of 1:100."""
    out = [ref(f"st-{i}", i, member="bundle", part="member") for i in ("stack-gutters", "stack-gutter-cut", "pipe-in-trough", "pipe-beside", "wire-a", "wire-b")]
    out += [ref(f"st-{s['id']}", s["id"], member="gutter", part="member") for s in gutter_3d(LINE100, CUTS100)] + HOOK_MEMBERS
    return out + BEARER_MEMBERS


# ----------------------------------------------------------------------------- 1:200

LINE200 = gutter_line_200()
STOP200 = dee(8, RC + T_ZN / 2)
PACK200 = pack(8, False)
WIRE200 = wire_rings(move(PACK200, 0, Y0) + ring(16, PIPE_R, PIPE1) + ring(16, PIPE_R, PIPE2))


def rep_200():
    """🗺️ The drawings of 1:200: the four nested gutters are one crescent pack, the gutter an eight-chord trough without bead, brackets with straight arms."""
    st = strip(LINE200, T_ZN)
    pk = move(PACK200, 0, Y0)
    pz, gz, wz = box_zy(pk), box_zy(move(st, ZG, YG)), box_zy(WIRE200[2])
    el = bearers_2d("elevation")
    el.append(shape("pipe-beside", "bundle", "body", 0.5, True, TONE["pipe"], rect(PIPE_X0, PIPE2[1] - PIPE_R - YB, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    el.append(shape("pack", "bundle", "body", 1, True, TONE["stack"], rect(0, pz[2] - YB, L, pz[3] - pz[2]), region="bundle-gutters", material=ZN))
    for k, x in enumerate(X_WIRE):
        el.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.6, False, TONE["wire"], poly([(x, wz[2] + WIRE / 2 - YB), (x, wz[3] - WIRE / 2 - YB)], closed=False), region="fittings"))
    el.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], rect(0, gz[2] - YB, L, gz[3] - gz[2]), region="gutter-reinstalled", material=ZN))
    el += hooks_2d("elevation", hook_200(), 0.2, RISE_B + T_ZN / 2, False)
    el += ground("elevation")

    fr = bearers_2d("front")
    fr.append(shape("pack", "bundle", "body", 1, True, TONE["stack"], poly(pk), region="bundle-gutters", material=ZN))
    for name, c in (("pipe-in-trough", PIPE1), ("pipe-beside", PIPE2)):
        fr.append(shape(name, "bundle", "body", 1.5, True, TONE["pipe"], path(sub(ring(16, PIPE_R, c)) + " " + sub(ring(16, PIPE_RI, c)[::-1])), region="downpipes", material=ZN, pen=0.1))
    for c in "ab":
        fr.append(shape(f"wire-{c}", "bundle", "detail", 1.7, False, TONE["wire"], poly(WIRE200[1]), region="fittings"))
    fr += hooks_2d("front", hook_200(), 0.2, 0, False)
    fr.append(shape("stop-end", "gutter", "body", 2.1, True, TONE["stop"], poly(move(STOP200, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.1))
    fr.append(shape("gutter", "gutter", "body", 2.2, True, TONE["gutter"], poly(move(st, ZG, YG)), region="gutter-reinstalled", material=ZN, pen=0.1))
    fr += ground("front")

    pl = bearers_2d("plan")
    pl.append(shape("pipe-beside", "bundle", "body", 1, True, TONE["pipe"], rect(PIPE_X0, PIPE2[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    pl.append(shape("pack", "bundle", "body", 1, True, TONE["stack"], rect(0, pz[0], L, pz[1] - pz[0]), region="bundle-gutters", material=ZN))
    pl.append(shape("pipe-in-trough", "bundle", "body", 1.5, True, TONE["pipe"], rect(PIPE_X0, PIPE1[0] - PIPE_R, PIPE_L, 2 * PIPE_R), region="downpipes", material=ZN))
    for k, x in enumerate(X_WIRE):
        pl.append(shape(f"wire-{'ab'[k]}", "bundle", "detail", 1.7, False, TONE["wire"], poly([(x, wz[0] + WIRE / 2), (x, wz[1] - WIRE / 2)], closed=False), region="fittings"))
    pl += hooks_2d("plan", hook_200(), 0.2, 0, False)
    pl.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], rect(0, gz[0], L, gz[1] - gz[0]), region="gutter-reinstalled", material=ZN))
    return {"elevation": el, "front": fr, "plan": pl}


def body_200():
    """🧊️ The body of 1:200: one crescent pack, 16-sided pipes, the trough sheet, its stop end, the tie wires."""
    st = strip(LINE200, T_ZN)
    hole, _, outer = WIRE200
    out = bearers_3d()
    out.append(solid("pack", "bundle", ZN, TONE["stack"], prism(move(PACK200, 0, Y0), 0, L, YB, 0)))
    out.append(solid("pipe-in-trough", "bundle", ZN, TONE["pipe"], prism(ring(16, PIPE_R, PIPE1), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(16, PIPE_RI, PIPE1))))
    out.append(solid("pipe-beside", "bundle", ZN, TONE["pipe"], prism(ring(16, PIPE_R, PIPE2), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(16, PIPE_RI, PIPE2))))
    for k, x in enumerate(X_WIRE):
        out.append(solid(f"wire-{'ab'[k]}", "bundle", GS, TONE["wire"], prism(outer, x - WIRE / 2, x + WIRE / 2, YB, 0, hole), slender=True))
    out.append(solid("gutter", "gutter", ZN, TONE["gutter"], prism(move(st, ZG, YG), 0, L - T_ZN, YB, ZG)))
    out.append(solid("stop-end", "gutter", ZN, TONE["stop"], prism(move(STOP200, ZG, YG), L - T_ZN, L, YB, ZG), sheet=True))
    out += hooks_3d(hook_200())
    return out


def thermal_200():
    """🌡️ The thermal list of 1:200: the body surfaces themselves."""
    out = [ref("th-gutter", "gutter", region="gutter-reinstalled"), ref("th-stop-end", "stop-end", region="gutter-reinstalled"), ref("th-pack", "pack", region="bundle-gutters")]
    out += [ref("th-pipe-in-trough", "pipe-in-trough", region="downpipes"), ref("th-pipe-beside", "pipe-beside", region="downpipes"), ref("th-wire-a", "wire-a", region="fittings"), ref("th-wire-b", "wire-b", region="fittings")] + HOOK_REGIONS
    out += [ref(f"th-bearer-{c}", f"bearer-{c}", region="bearers") for c in "ab"]
    return out


def structure_200():
    """🏗️ The structure list of 1:200."""
    out = [ref(f"st-{i}", i, member="bundle", part="member") for i in ("pack", "pipe-in-trough", "pipe-beside", "wire-a", "wire-b")]
    out += [ref("st-gutter", "gutter", member="gutter", part="member")] + HOOK_MEMBERS
    return out + BEARER_MEMBERS


# ----------------------------------------------------------------------------- 1:500

R500 = RC + T_ZN / 2
BLOCK500 = arc(R500, 0, -180, 6) + [(-R500, 3 * PITCH + 0.020), (R500 + SPLAY, 3 * PITCH + RISE_B)]
BAR500 = arc(R500, 0, -180, 6) + [(-R500, 0.020), (R500 + SPLAY, RISE_B)]
WIRE500 = wire_rings(move(BLOCK500, 0, Y0) + ring(12, PIPE_R, PIPE2))


def rep_500():
    """🗺️ The drawings of 1:500: three filled masses on two bearers: the stack with its pipe as one half-round block, the pipe beside it as a bar, the gutter as a filled half round."""
    bk, br, pp = move(BLOCK500, 0, Y0), move(BAR500, ZG, YG), ring(12, PIPE_R, PIPE2)
    bz, gz = box_zy(bk), box_zy(br)
    lobe = [bk[-1], (bk[-1][0], Y0 + 0.008), pp[2], pp[1], pp[0], pp[11], pp[10], pp[9], pp[8], pp[7]] + bk[1:-1]
    el = bearers_2d("elevation")
    el.append(shape("block", "bundle", "body", 1, True, TONE["stack"], rect(0, bz[2] - YB, L, bz[3] - bz[2]), regions=["bundle-gutters", "downpipes", "fittings"], material=ZN))
    el += hooks_2d("elevation", hook_500(), 0.2, RISE_B, True)
    el.append(shape("gutter", "gutter", "body", 0.8, True, TONE["gutter"], rect(0, gz[2] - YB, L, gz[3] - gz[2]), region="gutter-reinstalled", material=ZN))
    el += ground("elevation")
    fr = bearers_2d("front")
    fr.append(shape("block", "bundle", "body", 1, True, TONE["stack"], poly(lobe), regions=["bundle-gutters", "downpipes", "fittings"], material=ZN))
    fr += hooks_2d("front", hook_500(), 0.2, 0, False)
    fr.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], poly(br), region="gutter-reinstalled", material=ZN))
    fr += ground("front")
    pl = bearers_2d("plan")
    zp = PIPE2[0] + PIPE_R
    pl.append(shape("block", "bundle", "body", 1, True, TONE["stack"], poly([(0, bz[0]), (L, bz[0]), (L, bz[1]), (PIPE_X0 + PIPE_L, bz[1]), (PIPE_X0 + PIPE_L, zp), (PIPE_X0, zp), (PIPE_X0, bz[1]), (0, bz[1])]), regions=["bundle-gutters", "downpipes", "fittings"], material=ZN))
    pl += hooks_2d("plan", hook_500(), 0.2, 0, False)
    pl.append(shape("gutter", "gutter", "body", 2, True, TONE["gutter"], rect(0, gz[0], L, gz[1] - gz[0]), region="gutter-reinstalled", material=ZN))
    return {"elevation": el, "front": fr, "plan": pl}


def body_500():
    """🧊️ The body of 1:500: five masses and the four brackets."""
    out = bearers_3d()
    out.append(solid("block", "bundle", ZN, TONE["stack"], prism(move(BLOCK500, 0, Y0), 0, L, YB, 0)))
    out.append(solid("pipe-beside", "bundle", ZN, TONE["pipe"], prism(ring(12, PIPE_R, PIPE2), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0)))
    out.append(solid("gutter", "gutter", ZN, TONE["gutter"], prism(move(BAR500, ZG, YG), 0, L, YB, ZG)))
    out += hooks_3d(hook_500())
    return out


def thermal_500():
    """🌡️ The thermal list of 1:500: the true thin shells so that the exchange surface stays, in six and twelve chords."""
    hole, _, outer = WIRE500
    out = [own(solid("th-gutter", "gutter", ZN, TONE["gutter"], prism(move(strip(gutter_line_500(), T_ZN), ZG, YG), 0, L - T_ZN, YB, ZG)), region="gutter-reinstalled")]
    out.append(own(solid("th-stop-end", "gutter", ZN, TONE["stop"], prism(move(dee(6, R500), ZG, YG), L - T_ZN, L, YB, ZG), sheet=True), region="gutter-reinstalled"))
    out.append(own(solid("th-pack", "bundle", ZN, TONE["stack"], prism(move(pack(6, False), 0, Y0), 0, L, YB, 0)), region="bundle-gutters"))
    out.append(own(solid("th-pipe-in-trough", "bundle", ZN, TONE["pipe"], prism(ring(12, PIPE_R, PIPE1), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(12, PIPE_RI, PIPE1))), region="downpipes"))
    out.append(own(solid("th-pipe-beside", "bundle", ZN, TONE["pipe"], prism(ring(12, PIPE_R, PIPE2), PIPE_X0, PIPE_X0 + PIPE_L, YB, 0, ring(12, PIPE_RI, PIPE2))), region="downpipes"))
    for k, x in enumerate(X_WIRE):
        out.append(own(solid(f"th-wire-{'ab'[k]}", "bundle", GS, TONE["wire"], prism(outer, x - WIRE / 2, x + WIRE / 2, YB, 0, hole), slender=True), region="fittings"))
    out += [ref(f"th-bearer-{c}", f"bearer-{c}", region="bearers") for c in "ab"]
    out += HOOK_REGIONS
    return out


def structure_500():
    """🏗️ The structure list of 1:500."""
    return [ref("st-block", "block", member="bundle", part="member"), ref("st-pipe-beside", "pipe-beside", member="bundle", part="member"), ref("st-gutter", "gutter", member="gutter", part="member")] + BEARER_MEMBERS + HOOK_MEMBERS


# ----------------------------------------------------------------------------- texts of the scales

PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}

REP_DECISIONS = {
    50: {
        "silhouette": T("Side view of the 3.00 m bundle (60 mm on paper): the lone gutter with its four brackets in front, behind it the four nested gutters stepping up by their beads, the top one sawn off 200 mm short. End view: the true 0.7 mm sections with bead and water fold, the two pipe rings, the stop end as a filled half round, the wire loop. Plan: two troughs side by side, a pipe in one and a pipe beside.", "Seitenansicht des 3,00 m langen Bündels (60 mm auf Papier): vorn die einzelne Rinne mit ihren vier Haltern, dahinter die vier geschachtelten Rinnen, die sich um ihre Wulste nach oben staffeln, die oberste 200 mm kürzer abgesägt. Stirnansicht: die wahren 0,7-mm-Querschnitte mit Wulst und Wasserfalz, die zwei Rohrringe, der Rinnenboden als gefüllter Halbkreis, die Drahtschlaufe. Draufsicht: zwei Rinnen nebeneinander, ein Rohr in der einen, ein Rohr daneben."),
        "retained": T("Bead (20 mm), water fold (11 mm), the 20.5 mm nesting pitch, the 10 mm rise of the back edge, the 25 x 4 mm brackets with crank and nailing arm, the stop end, the tie wires, the short-sawn gutter.", "Wulst (20 mm), Wasserfalz (11 mm), der Schachtelabstand von 20,5 mm, die um 10 mm höhere Hinterkante, die Halter 25 x 4 mm mit Kröpfung und Nagelarm, der Rinnenboden, die Bindedrähte, die kürzer gesägte Rinne."),
        "merged": T("The longitudinal seam of each pipe is a texture line; in plan only the nailing arm of a bracket shows behind the water fold.", "Die Längsnaht jedes Rohrs ist eine Texturlinie; in der Draufsicht zeigt sich von einem Halter nur der Nagelarm hinter dem Wasserfalz."),
        "omitted": T("The twisted wire ends, the screw holes as holes (they are texture strokes), dents below 7.5 mm.", "Die verdrillten Drahtenden, die Schraubenlöcher als Löcher (sie sind Texturstriche), Beulen unter 7,5 mm."),
        "thinElements": T("The 0.7 mm sheet is a filled section of true thickness under a 0.18 mm pen in the end view; the 3 mm tie wire is a 0.13 mm stroke; the old outlet opening is cut out of the plan outline and notches the bottom line of the side view in six steps, the solder bands of the former joints are strokes inside it.", "Das 0,7-mm-Blech ist in der Stirnansicht ein gefüllter Querschnitt wahrer Dicke unter einer 0,18-mm-Feder; der 3-mm-Bindedraht ist ein 0,13-mm-Strich; die alte Stutzenöffnung ist aus dem Umriss der Draufsicht ausgeschnitten und kerbt die Unterkante der Seitenansicht in sechs Stufen, die Lötbänder der früheren Stöße sind Striche darin."),
        "hatching": T("No hatch: every face is a view; tones tell patinated zinc, galvanised steel and grey timber apart.", "Keine Schraffur: jede Fläche ist eine Ansicht; Grautöne unterscheiden patiniertes Zink, verzinkten Stahl und graues Holz."),
        "styles": T("Outline 0.35 mm, sheet sections, brackets and nested bands 0.18 mm, wires 0.13 mm, solder and seams 0.1 mm texture.", "Kontur 0,35 mm, Blechquerschnitte, Halter und geschachtelte Bänder 0,18 mm, Drähte 0,13 mm, Lot und Nähte 0,1 mm Textur."),
        "overlays": T("The lone gutter, the nested gutters, the pipes, the steel fittings and the bearers are their own region cells.", "Die einzelne Rinne, die geschachtelten Rinnen, die Rohre, die Stahlteile und die Unterleger sind eigene Regionenzellen."),
    },
    100: {
        "silhouette": T("The bundle 30 x 2.5 mm on paper: the lone gutter with four bracket marks in front of the stepped stack; end view with the four nested sections, their beads as small rolls, two pipe rings and the stop end.", "Das Bündel 30 x 2,5 mm auf Papier: die einzelne Rinne mit vier Halterstrichen vor dem gestaffelten Stapel; Stirnansicht mit den vier geschachtelten Querschnitten, den Wulsten als kleinen Rollen, zwei Rohrringen und dem Rinnenboden."),
        "retained": T("The bead as a five-chord roll, the nesting pitch (0.2 mm), the short top gutter, the brackets with their nailing arms, the outlet opening, the wires.", "Die Wulst als Rolle aus fünf Sehnen, der Schachtelabstand (0,2 mm), die kurze oberste Rinne, die Halter mit Nagelarm, die Stutzenöffnung, die Drähte."),
        "merged": T("The three lower gutters are one outline in side view and plan; both pipes are one band in the side view.", "Die drei unteren Rinnen sind in Seitenansicht und Draufsicht ein Umriss; beide Rohre sind in der Seitenansicht ein Band."),
        "omitted": T("Water fold (11 mm), solder bands, pipe seams, nail holes.", "Wasserfalz (11 mm), Lötbänder, Rohrnähte, Nagellöcher."),
        "thinElements": T("Sheet sections of true thickness under a 0.13 mm pen; wires as 0.13 mm strokes.", "Blechquerschnitte wahrer Dicke unter einer 0,13-mm-Feder; Drähte als 0,13-mm-Striche."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.25 mm, sections and wires 0.13 mm, brackets 0.2 mm, pipe rings 0.1 mm so that the 39 mm between the two pipes stays white up to 1:150.", "Kontur 0,25 mm, Querschnitte und Drähte 0,13 mm, Halter 0,2 mm, Rohrringe 0,1 mm, damit die 39 mm zwischen den zwei Rohren bis 1:150 weiß bleiben."),
        "overlays": T("Region cells as at 1:50.", "Regionenzellen wie bei 1:50."),
    },
    200: {
        "silhouette": T("The bundle 15 x 1.2 mm on paper: the nested gutters as one crescent pack with the pipe in it, the pipe beside it, the lone gutter as an open trough with its closed end, on two bearers.", "Das Bündel 15 x 1,2 mm auf Papier: die geschachtelten Rinnen als ein sichelförmiges Paket mit dem Rohr darin, das Rohr daneben, die einzelne Rinne als offene Mulde mit geschlossenem Ende, auf zwei Unterlegern."),
        "retained": T("The half-round trough, the higher back edge, the open pipe ends, the tie wires as strokes.", "Die halbrunde Mulde, die höhere Hinterkante, die offenen Rohrenden, die Bindedrähte als Striche."),
        "merged": T("The four gutters (pitch 20.5 mm, below the 30 mm feature) are one pack between the outer face of the lowest and the inner face of the uppermost; the 200 mm saw cut of the top gutter is a 20 mm step and merges.", "Die vier Rinnen (Abstand 20,5 mm, unter der Einzelheit von 30 mm) sind ein Paket zwischen der Außenfläche der untersten und der Innenfläche der obersten; der 200-mm-Sägeschnitt der obersten Rinne ist eine 20-mm-Stufe und geht auf."),
        "omitted": T("Beads (20 mm), water folds, the crank of the brackets, all texture.", "Wulste (20 mm), Wasserfalze, die Kröpfung der Halter, alle Texturen."),
        "thinElements": T("The trough sheet and the pipe walls keep 0.7 mm under a 0.1 mm pen; wires as 0.1 mm strokes. The 25 x 4 mm brackets are drawn at true size under a 0.2 mm pen so that they print up to 1:350.", "Das Muldenblech und die Rohrwände behalten 0,7 mm unter einer 0,1-mm-Feder; Drähte als 0,1-mm-Striche. Die Halter 25 x 4 mm sind in wahrer Größe unter einer 0,2-mm-Feder gezeichnet, damit sie bis 1:350 drucken."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.18 mm, thin sections and wires 0.1 mm.", "Kontur 0,18 mm, dünne Querschnitte und Drähte 0,1 mm."),
        "overlays": T("Pack, pipes, gutter, wires and bearers keep their cells.", "Paket, Rohre, Rinne, Drähte und Unterleger behalten ihre Zellen."),
    },
    500: {
        "silhouette": T("The bundle 6 x 0.5 mm on paper: three long filled masses on two bearers. End view: a tall half-round block with the round lobe of the pipe leaning against it, and a lower half round beside them.", "Das Bündel 6 x 0,5 mm auf Papier: drei lange gefüllte Massen auf zwei Unterlegern. Stirnansicht: ein hoher halbrunder Block mit der runden Ausbuchtung des angelehnten Rohrs und daneben ein niedrigerer Halbkreis."),
        "retained": T("The half-round undersides, the height of the nested stack, the 2 m pipe shorter than the 3 m gutters, the bearers.", "Die halbrunden Unterseiten, die Höhe des geschachtelten Stapels, das 2-m-Rohr kürzer als die 3-m-Rinnen, die Unterleger."),
        "merged": T("In the side view the lone gutter (106 mm high) lies within the outline of the stack behind it (164 mm) and the two read as one mass until the gutter is raised. Widening: the 0.7 mm sheets cannot print, so the open trough of the lone gutter is filled to a solid half round 154 mm wide (0.31 mm on paper), the nested stack and the pipe lying in it are one filled block, and the hollow pipe leaning against it is a solid bar of 100 mm drawn in one outline with the block.", "In der Seitenansicht liegt die einzelne Rinne (106 mm hoch) im Umriss des Stapels dahinter (164 mm), beide lesen sich als eine Masse, bis die Rinne angehoben wird. Verbreiterung: die 0,7-mm-Bleche sind nicht druckbar, daher ist die offene Mulde der einzelnen Rinne zu einem vollen Halbkreis von 154 mm Breite (0,31 mm auf Papier) gefüllt, der geschachtelte Stapel und das darin liegende Rohr sind ein gefüllter Block, und das angelehnte hohle Rohr ist ein voller Stab von 100 mm, mit dem Block in einem Umriss gezeichnet."),
        "omitted": T("Beads, folds, stop end, wires and the saw cut: all below the 75 mm feature.", "Wulste, Falze, Rinnenboden, Drähte und der Sägeschnitt: alle unter der Einzelheit von 75 mm."),
        "thinElements": T("The four brackets at true size (25 x 4 mm) under a 0.2 mm pen, two on each bearer under the gutter; every other shape is a filled mass.", "Die vier Halter in wahrer Größe (25 x 4 mm) unter einer 0,2-mm-Feder, je zwei auf jedem Unterleger unter der Rinne; jede andere Form ist eine gefüllte Masse."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Body pen 0.13 mm, brackets 0.2 mm.", "Körperfeder 0,13 mm, Halter 0,2 mm."),
        "overlays": T("The block carries the cells of the nested gutters, the pipes and the fittings; gutter and bearers keep theirs.", "Der Block trägt die Zellen der geschachtelten Rinnen, der Rohre und der Stahlteile; Rinne und Unterleger behalten ihre."),
    },
}

VOL_DECISIONS = {
    50: [
        T("Body: every gutter is its true section of 0.7 mm titanium zinc extruded over its length as a declared sheet: half round of 153 mm opening in 16 chords, 10 mm front riser, 20 mm bead rolled outwards over 270 degrees, 25 mm back riser splayed 2 mm, 11 mm water fold. Three gutters of 3.00 m are a repeat at the 20.5 mm pitch at which bead rests on bead; the fourth is sawn to 2.80 m. The downpipes are hollow 32-sided tubes of 100 mm, 2.00 m long, one in the trough, one beside the stack under its water folds.", "Körper: jede Rinne ist ihr wahrer Querschnitt aus 0,7 mm Titanzink, über ihre Länge extrudiert und als Blech deklariert: Halbkreis mit 153 mm Öffnung in 16 Sehnen, 10 mm vordere Aufkantung, 20-mm-Wulst über 270 Grad nach außen gerollt, 25 mm hintere Aufkantung mit 2 mm Schrägstellung, 11 mm Wasserfalz. Drei Rinnen von 3,00 m sind eine Wiederholung im Abstand von 20,5 mm, in dem Wulst auf Wulst liegt; die vierte ist auf 2,80 m abgesägt. Die Fallrohre sind hohle 32-eckige Rohre von 100 mm, 2,00 m lang, eines in der Mulde, eines neben dem Stapel."),
        T("Lone gutter: the same section with the soldered stop end (0.7 mm half round) at its far end; the old outlet opening of 96 mm is cut through the trough bottom at 2.60 m as six slices of 16 mm, each leaving two side strips of the sheet. Four brackets of 25 x 4 mm flat steel, each on its own bone: a half-round hook under the gutter, a 10 mm crank behind the water fold and an upright nailing arm 80 mm above the springing. Stored they stand bunched in two pairs on the bearers with the gutter lying in them; reinstalled the inner two slide to 0.80 m spacing. Two tie wires of 3 mm hug the stack and both pipes.", "Einzelne Rinne: derselbe Querschnitt mit dem angelöteten Rinnenboden (0,7-mm-Halbkreis) am hinteren Ende; die alte Stutzenöffnung von 96 mm ist bei 2,60 m als sechs Scheiben von 16 mm durch den Muldenboden geschnitten, jede lässt zwei seitliche Blechstreifen stehen. Vier Halter aus Flachstahl 25 x 4 mm, jeder auf eigenem Knochen: ein halbrunder Haken unter der Rinne, eine 10-mm-Kröpfung hinter dem Wasserfalz und ein aufrechter Nagelarm bis 80 mm über dem Kämpfer. Gelagert stehen sie paarweise gebündelt auf den Unterlegern, die Rinne liegt darin; wiedereingebaut gleiten die inneren zwei auf 0,80 m Abstand. Zwei Bindedrähte von 3 mm umschließen den Stapel und beide Rohre."),
        T("Thermal: gutter, stop end, pipes, brackets, wires and bearers are the body surfaces; the four nested gutters are one closed pack (outer face of the lowest, inner face of the uppermost, the column of beads), because the crescent gaps between them hold still air.", "Thermik: Rinne, Rinnenboden, Rohre, Halter, Drähte und Unterleger sind die Körperoberflächen; die vier geschachtelten Rinnen sind ein geschlossenes Paket (Außenfläche der untersten, Innenfläche der obersten, die Säule der Wulste), weil die sichelförmigen Spalte dazwischen ruhende Luft halten."),
        T("Structure: the sheets and tubes are the members themselves; the wires tie the pipe beside the stack to it, the brackets carry the lone gutter. Supports are the pose contacts.", "Tragwerk: die Bleche und Rohre sind selbst die Stäbe; die Drähte binden das Rohr neben dem Stapel an diesen, die Halter tragen die einzelne Rinne. Auflager sind die Kontakte der Posen."),
    ],
    100: [
        T("Body: the sheets keep 0.7 mm; the half round has 10 chords, the bead is a five-chord roll, the 11 mm water fold is below the 15 mm feature and left out. Pipes are 24-sided. The outlet opening is cut as three slices of 32 mm. A bracket is its hook in 10 chords with crank and nailing arm, 25 x 4 mm as it is drawn.", "Körper: die Bleche behalten 0,7 mm; der Halbkreis hat 10 Sehnen, die Wulst ist eine Rolle aus fünf Sehnen, der 11-mm-Wasserfalz liegt unter der Einzelheit von 15 mm und entfällt. Die Rohre sind 24-eckig. Die Stutzenöffnung ist als drei Scheiben von 32 mm geschnitten. Ein Halter ist sein Haken in 10 Sehnen mit Kröpfung und Nagelarm, 25 x 4 mm wie gezeichnet."),
        T("Thermal: body surfaces by region, the nested gutters as one closed pack in 10 chords.", "Thermik: Körperoberflächen je Region, die geschachtelten Rinnen als ein geschlossenes Paket in 10 Sehnen."),
        T("Structure: sheets, tubes, wires and brackets as at 1:50.", "Tragwerk: Bleche, Rohre, Drähte und Halter wie bei 1:50."),
    ],
    200: [
        T("Body: the 20.5 mm nesting pitch is below the 30 mm feature, so the four gutters are one crescent pack in eight chords; the pipes are hollow 16-sided tubes; the lone gutter is an eight-chord trough sheet without bead and without the outlet opening, with its stop end; the brackets keep their true 25 x 4 mm flat as hooks in eight chords with a straight arm (the crank is gone), as thin as they are drawn; the tie wires stay as slender rings.", "Körper: der Schachtelabstand von 20,5 mm liegt unter der Einzelheit von 30 mm, daher sind die vier Rinnen ein sichelförmiges Paket in acht Sehnen; die Rohre sind hohle 16-eckige Rohre; die einzelne Rinne ist ein Muldenblech in acht Sehnen ohne Wulst und ohne Stutzenöffnung, mit Rinnenboden; die Halter behalten ihren wahren Flachstahl 25 x 4 mm als Haken in acht Sehnen mit geradem Arm (die Kröpfung entfällt), so dünn wie gezeichnet; die Bindedrähte bleiben als schlanke Ringe."),
        T("Thermal: the body surfaces themselves; the fittings region is the brackets and the two wires.", "Thermik: die Körperoberflächen selbst; die Region der Stahlteile sind die Halter und die zwei Drähte."),
        T("Structure: pack, tubes and wires as the bundle member, the trough sheet as the gutter member.", "Tragwerk: Paket, Rohre und Drähte als Bündelstab, das Muldenblech als Rinnenstab."),
    ],
    500: [
        T("Body: five masses and four brackets. The stack with the pipe lying in it is one half-round block in six chords, the pipe beside it a solid 12-sided bar, the lone gutter a solid half-round bar (widening: its 153 mm trough is filled, because a 0.7 mm sheet is 0.0014 mm on paper); bearers 80 x 80 mm; the brackets are six-chord hooks with a straight arm at their true 25 x 4 mm, on their own bones so that the raised gutter rests on them. Wires and stop end are below the 75 mm feature.", "Körper: fünf Massen und vier Halter. Der Stapel mit dem darin liegenden Rohr ist ein halbrunder Block in sechs Sehnen, das Rohr daneben ein voller 12-eckiger Stab, die einzelne Rinne ein voller halbrunder Stab (Verbreiterung: ihre 153-mm-Mulde ist gefüllt, weil ein 0,7-mm-Blech auf Papier 0,0014 mm misst); Unterleger 80 x 80 mm; die Halter sind Haken in sechs Sehnen mit geradem Arm in ihren wahren 25 x 4 mm, auf eigenen Knochen, damit die angehobene Rinne auf ihnen ruht. Drähte und Rinnenboden liegen unter der Einzelheit von 75 mm."),
        T("Thermal: the exchange surface of sheet metal is both of its faces, so the thermal model keeps the true shells in six and twelve chords: the trough sheet with stop end, the closed pack, both hollow pipes, the wires as slender rings.", "Thermik: die Austauschfläche von Blech sind seine beiden Seiten, daher behält das Thermikmodell die wahren Schalen in sechs und zwölf Sehnen: das Muldenblech mit Rinnenboden, das geschlossene Paket, beide hohlen Rohre, die Drähte als schlanke Ringe."),
        T("Structure: the block and the bar are the bundle member, the half-round bar the gutter member, bearers and brackets carry them; the list is minimal, one solid per part that carries.", "Tragwerk: der Block und der Stab sind der Bündelstab, der halbrunde Stab der Rinnenstab, Unterleger und Halter tragen sie; die Liste ist minimal, ein Körper je tragendem Teil."),
    ],
}

# ----------------------------------------------------------------------------- materials, rig, anchors

MATERIALS = [
    {"id": ZN, "title": T("Titanium zinc sheet 0.7 mm, weathered to a blue-grey carbonate patina", "Titanzinkblech 0,7 mm, zu blaugrauer Karbonatpatina bewittert"), "emissivity": 0.25, "solarAbsorptivity": 0.6, "densityKgM3": RHO_ZN, "conductivityWmK": 110, "specificHeatJKgK": 400, "elasticModulusPa": 80000000000, "strengthPa": 100000000, "source": "literature", "reference": "en-988"},
    {"id": GS, "title": T("Hot-dip galvanised steel of brackets and tie wire, dulled", "Feuerverzinkter Stahl der Halter und des Bindedrahts, stumpf geworden"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "literature", "reference": "en-iso-10456"},
    {"id": TB, "title": T("Yard softwood of the bearers, weathered grey", "Lagerholz der Unterleger, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "source": "authored-estimate", "reference": "en-iso-10456"},
]


def sci(x):
    """🔬️ Six significant digits."""
    return float(f"{x:.6e}")


BONES = [
    {"id": "yard", "parent": None, "title": T("Yard ground (massless reference)", "Lagerplatzboden (masseloser Bezug)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "bearer-a", "parent": "yard", "title": T("Squared-timber bearer at the near end", "Kantholz-Unterleger am vorderen Ende"), "x": X_BEAR[0], "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}, "mass": {"kg": r6(M_BEARER), "comX": 0, "comY": BEARER / 2, "distribution": "point", "source": "authored-estimate", "reference": "en-iso-10456"}},
    {"id": "bearer-b", "parent": "yard", "title": T("Squared-timber bearer at the stop-end side", "Kantholz-Unterleger auf der Seite des Rinnenbodens"), "x": X_BEAR[1], "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}, "mass": {"kg": r6(M_BEARER), "comX": 0, "comY": BEARER / 2, "distribution": "point", "source": "authored-estimate", "reference": "en-iso-10456"}},
    {"id": "bundle", "parent": "yard", "title": T("Tied bundle: four nested gutters, two downpipes, two tie wires (lifts vertically)", "Gebundenes Bündel: vier geschachtelte Rinnen, zwei Fallrohre, zwei Bindedrähte (hebt sich senkrecht)"), "x": 0, "y": YB, "angleDeg": 0, "lengthM": L, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}, "mass": {"kg": r6(M_BUNDLE), "comX": r6(COM_X_BUNDLE), "comY": r6(COM_Y_BUNDLE), "distribution": "uniform", "source": "literature", "reference": "en-612"}, "section": {"areaM2": sci(4 * SEC_A + 2 * A_PIPE), "secondMomentM4": sci(4 * SEC_I + 2 * I_PIPE), "extremeFibreM": r6(RC + SEC_C), "material": ZN, "title": T("Four gutters of size 333 and two pipes DN 100 side by side, not composite", "Vier Rinnen Nenngröße 333 und zwei Rohre DN 100 nebeneinander, nicht verbunden")}},
    {"id": "gutter-carrier", "parent": "yard", "title": T("Reinstallation carrier (massless, raises the lone gutter to the eaves)", "Einbauträger (masselos, hebt die einzelne Rinne an die Traufe)"), "x": 0, "y": YB, "z": ZG, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.0}},
    {"id": "gutter", "parent": "gutter-carrier", "title": T("Lone gutter with soldered stop end (axis along the trough)", "Einzelne Rinne mit angelötetem Rinnenboden (Achse längs der Mulde)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "joint": {"type": "fixed"}, "mass": {"kg": r6(M_GUTTER_BONE), "comX": r6(COM_X_GUTTER), "comY": r6(YG - YB + SEC_C), "distribution": "uniform", "source": "literature", "reference": "en-612"}, "section": {"areaM2": sci(SEC_A), "secondMomentM4": sci(SEC_I), "extremeFibreM": r6(RC + SEC_C), "material": ZN, "title": T("Half-round gutter size 333, 0.7 mm titanium zinc", "Halbrunde Rinne Nenngröße 333, 0,7 mm Titanzink")}},
    {"id": "brackets", "parent": "gutter", "title": T("Bracket set of the lone gutter (massless carrier of the four hooks)", "Haltersatz der einzelnen Rinne (masseloser Träger der vier Haken)"), "x": 1.5, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
] + [
    {"id": f"hook-{k + 1}", "parent": "brackets", "title": T(f"Gutter bracket {k + 1}: hook of 25 x 4 mm flat steel with nailing arm" + ("" if k in (0, 3) else " (slides along the gutter to its station)"), f"Rinnenhalter {k + 1}: Haken aus Flachstahl 25 x 4 mm mit Nagelarm" + ("" if k in (0, 3) else " (gleitet längs der Rinne an seinen Platz)")), "x": r6(X_HOOK_REST[k] - 1.5), "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"} if k in (0, 3) else {"type": "prismatic", "axisDeg": 0, "minM": -0.8 if k == 2 else 0, "maxM": 0 if k == 2 else 0.8}, "mass": {"kg": r6(M_BRACKET), "comX": 0, "comY": r6(YG - YB - 0.03), "distribution": "point", "source": "authored-estimate", "reference": "en-1462"}}
    for k in range(4)
]

ANCHORS = [
    {"id": "bearer-a-ground", "bone": "bearer-a", "x": 0, "y": 0, "kind": "contact", "title": T("Near bearer on the yard ground", "Vorderer Unterleger auf dem Lagerplatz"), "support": "contact", "footprintLengthM": BEARER, "footprintWidthM": BEARER_L},
    {"id": "bearer-b-ground", "bone": "bearer-b", "x": 0, "y": 0, "kind": "contact", "title": T("Far bearer on the yard ground", "Hinterer Unterleger auf dem Lagerplatz"), "support": "contact", "footprintLengthM": BEARER, "footprintWidthM": BEARER_L},
    {"id": "grip-a", "bone": "bundle", "x": 0.25, "y": 0, "kind": "support", "title": T("Hands of the first carrier under the stack", "Hände des ersten Trägers unter dem Stapel"), "support": "pin"},
    {"id": "grip-b", "bone": "bundle", "x": 2.75, "y": 0, "kind": "support", "title": T("Hands of the second carrier under the stack", "Hände des zweiten Trägers unter dem Stapel"), "support": "roller", "normalDeg": 90},
] + [
    {"id": f"bracket-{k + 1}", "bone": "gutter", "x": x, "y": 0, "kind": "support", "title": T(f"Fascia bracket {k + 1} screwed to the eaves board", f"Stirnbretthalter {k + 1}, an das Traufbrett geschraubt"), "support": "pin" if k == 0 else "roller", **({} if k == 0 else {"normalDeg": 90})}
    for k, x in enumerate(X_BRACKET)
]

# ----------------------------------------------------------------------------- thermal

CONTACT = r6(2 * BEARER * BEARER_L / AREA_BEARERS)


def binding(gutter_sun, pack_sun, pipe_sun, fit_sun, bearer_sun):
    """🌤️ The region binding of a pose."""
    return {"regions": {
        "gutter-reinstalled": {"exposedFraction": 1, "sunlitFraction": gutter_sun},
        "bundle-gutters": {"exposedFraction": 1, "sunlitFraction": pack_sun},
        "downpipes": {"exposedFraction": 1, "sunlitFraction": pipe_sun},
        "fittings": {"exposedFraction": 1, "sunlitFraction": fit_sun},
        "bearers": {"exposedFraction": 1, "sunlitFraction": bearer_sun, "contact": {"fraction": CONTACT, "tempC": 18}},
    }, "emitters": {}}


def region(rid, en, de, material, a, length_m, geometry, sky, cap, reference):
    """🌡️ One passive thermal region."""
    return {"id": rid, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": round(a, 4), "characteristicLengthM": length_m, "geometry": geometry, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": cap, "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": reference}


CAP_SHEET = round(RHO_ZN * 400 * T_ZN / 2)
THERMAL = {
    "environment": {"airTempC": 20, "meanRadiantTempC": 20, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 1, "windDirectionDeg": 0, "solarWM2": 500, "diffuseFraction": 0.2, "pressurePa": 101325},
    "operating": [],
    "regions": [
        region("gutter-reinstalled", "Lone gutter with stop end, both faces of the sheet", "Einzelne Rinne mit Rinnenboden, beide Blechseiten", ZN, AREA_GUTTER, 0.153, "horizontal-plate-up", 0.5, CAP_SHEET, "en-988"),
        region("bundle-gutters", "Four nested gutters as one pack", "Vier geschachtelte Rinnen als ein Paket", ZN, AREA_PACK, 0.153, "horizontal-plate-up", 0.4, CAP_SHEET * 4, "en-988"),
        region("downpipes", "Two downpipes, outer and inner faces", "Zwei Fallrohre, Außen- und Innenflächen", ZN, AREA_PIPES, 0.1, "cylinder", 0.4, CAP_SHEET, "en-988"),
        region("fittings", "Brackets and tie wires of galvanised steel", "Halter und Bindedrähte aus verzinktem Stahl", GS, AREA_FITTINGS, 0.025, "vertical-plate", 0.4, round(RHO_ST * 450 * BR_T / 2), "en-iso-10456"),
        region("bearers", "Two squared-timber bearers", "Zwei Kantholz-Unterleger", TB, AREA_BEARERS, BEARER, "vertical-plate", 0.3, 18000, "en-iso-13786"),
    ],
    "emitters": [],
    "assumptions": [
        T("Weathered titanium zinc carries a matt blue-grey zinc carbonate patina: emissivity about 0.25 and solar absorptance about 0.6, against roughly 0.05 and 0.3 for bright rolled zinc; both are authored estimates guided by the ASHRAE radiation tables. A reclaimed gutter therefore heats less in the sun than its bright metal suggests and radiates more.", "Bewittertes Titanzink trägt eine matte blaugraue Zinkkarbonat-Patina: Emissionsgrad etwa 0,25 und solarer Absorptionsgrad etwa 0,6, gegenüber rund 0,05 und 0,3 für walzblankes Zink; beides sind Schätzungen nach den ASHRAE-Strahlungstabellen. Eine gebrauchte Rinne strahlt daher mehr ab als blankes Metall."),
        T("A 0.7 mm sheet stores 2.0 kJ/m²K (7200 kg/m³ x 400 J/kgK x 0.7 mm); the regions count both faces, so each face carries half of it. The pack of four nested gutters carries the heat of four sheets on its envelope; the crescent gaps between nested gutters hold still air and are not counted as exchange surface.", "Ein 0,7-mm-Blech speichert 2,0 kJ/m²K (7200 kg/m³ x 400 J/kgK x 0,7 mm); die Regionen zählen beide Seiten, jede trägt die Hälfte. Das Paket aus vier geschachtelten Rinnen trägt die Wärme von vier Blechen auf seiner Hülle; die sichelförmigen Spalte zwischen den Rinnen halten ruhende Luft und zählen nicht als Austauschfläche."),
        T("Nothing is a device: every region is passive with 0 W. Reinstalled at the eaves the gutter faces the sky with its trough; rainwater in it is a load, not a thermal region.", "Nichts ist ein Gerät: jede Region ist passiv mit 0 W. An der Traufe wiedereingebaut zeigt die Rinne mit ihrer Mulde zum Himmel; das Regenwasser darin ist eine Last, keine thermische Region."),
    ],
    "passengers": [],
}

# ----------------------------------------------------------------------------- poses, clips, structure


def ground_load(k, newtons, en, de):
    """🟫️ The known yard reaction under one bearer, applied as a load where the asset is two separately supported bodies."""
    return {"id": f"yard-under-bearer-{'ab'[k]}", "kind": "carried", "title": T(f"Yard ground under bearer {'AB'[k]}: {newtons:.1f} N ({en})", f"Lagerplatz unter Unterleger {'AB'[k]}: {newtons:.1f} N ({de})".replace(".", ",")), "anchor": f"bearer-{'ab'[k]}-ground", "fxN": 0, "fyN": round(newtons, 2), "source": "authored-estimate", "reference": "en-612"}


REIN_GROUND = [ground_load(0, STAY_REIN_A, "the bundle left in the yard", "das im Lager verbliebene Bündel"), ground_load(1, STAY_REIN_B, "the bundle left in the yard", "das im Lager verbliebene Bündel")]
LIFT_GROUND = [ground_load(0, STAY_LIFT_A, "bearers and lone gutter left behind", "zurückgebliebene Unterleger und einzelne Rinne"), ground_load(1, STAY_LIFT_B, "bearers and lone gutter left behind", "zurückgebliebene Unterleger und einzelne Rinne")]
RAIN_LOAD = {"id": "rainwater", "kind": "imposed", "title": T(f"Rainwater, trough full to the springing: 91.9 cm² x 9.81 kN/m³ = {RAIN:.1f} N/m", f"Regenwasser, Mulde bis zum Kämpfer gefüllt: 91,9 cm² x 9,81 kN/m³ = {RAIN:.1f} N/m".replace(f"{RAIN:.1f}", f"{RAIN:.1f}".replace(".", ","))), "fxN": 0, "fyN": 0, "distributed": {"bone": "gutter", "fromM": 0, "toM": L, "wxNPerM": 0, "wyNPerM": -round(RAIN, 2)}, "source": "literature", "reference": "en-12056-3"}
GROUND = ["bearer-a-ground", "bearer-b-ground"]
BRACKET_CONTACTS = [f"bracket-{k}" for k in (1, 2, 3, 4)]
UP = {"gutter-carrier": {"dy": INSTALL}, "hook-2": {"dx": r6(X_BRACKET[1] - X_HOOK_REST[1])}, "hook-3": {"dx": r6(X_BRACKET[2] - X_HOOK_REST[2])}}

POSES = [
    {"id": "stored", "title": T("Stored on bearers", "Auf Unterlegern gelagert"), "description": T("Four gutters nested bead on bead with a downpipe in the trough and a second one beside them, tied twice with wire; next to the bundle the gutter with stop end, lying in its four brackets, which stand bunched in two pairs on the two squared timbers.", "Vier Rinnen Wulst auf Wulst geschachtelt mit einem Fallrohr in der Mulde und einem zweiten daneben, zweimal mit Draht gebunden; neben dem Bündel die Rinne mit Rinnenboden, in ihren vier Haltern liegend, die paarweise gebündelt auf den zwei Kanthölzern stehen."), "bones": {}, "ground": "authored", "contacts": GROUND, "thermal": binding(0.4, 0.3, 0.35, 0.2, 0.1), "loads": []},
    {"id": "gripped", "key": True, "title": T("Gripped by two carriers", "Von zwei Trägern gefasst"), "description": T("Two people have their hands under the ends of the tied bundle and take its weight; nothing has moved yet.", "Zwei Personen haben die Hände unter den Enden des gebundenen Bündels und übernehmen sein Gewicht; noch hat sich nichts bewegt."), "bones": {}, "ground": "authored", "contacts": ["grip-a", "grip-b"], "thermal": binding(0.4, 0.3, 0.35, 0.2, 0.1), "loads": LIFT_GROUND},
    {"id": "lifted", "title": T("Carried by two people", "Von zwei Personen getragen"), "description": T(f"The tied bundle of {M_BUNDLE:.0f} kg is carried {LIFT:.2f} m above the bearers on four hands, 0.25 m from each end; the bearers and the lone gutter stay behind.", f"Das gebundene Bündel von {M_BUNDLE:.0f} kg wird {LIFT:.2f} m über den Unterlegern auf vier Händen getragen, 0,25 m von jedem Ende; die Unterleger und die einzelne Rinne bleiben zurück.".replace(f"{LIFT:.2f}", f"{LIFT:.2f}".replace(".", ","))), "bones": {"bundle": {"dy": LIFT}}, "ground": "authored", "contacts": ["grip-a", "grip-b"], "thermal": binding(0.45, 0.4, 0.4, 0.25, 0.3), "loads": LIFT_GROUND},
    {"id": "reinstalled", "title": T("Reinstalled at the eaves, dry", "An der Traufe wiedereingebaut, trocken"), "description": T(f"The gutter with stop end hangs {INSTALL:.2f} m higher in its four fascia brackets at 0.80 m spacing with 0.30 m overhangs and carries only itself; the bundle stays in the yard.", f"Die Rinne mit Rinnenboden hängt {INSTALL:.2f} m höher in ihren vier Stirnbretthaltern im Abstand 0,80 m mit 0,30 m Überstand und trägt nur sich selbst; das Bündel bleibt im Lager.".replace(f"{INSTALL:.2f}", f"{INSTALL:.2f}".replace(".", ","))), "bones": UP, "ground": "authored", "contacts": BRACKET_CONTACTS, "thermal": binding(0.5, 0.35, 0.35, 0.3, 0.1), "loads": REIN_GROUND},
    {"id": "reinstalled-rain", "title": T("Reinstalled, full of rainwater", "Wiedereingebaut, voll Regenwasser"), "description": T(f"As reinstalled, with the trough full to the springing in a cloudburst: {RAIN:.0f} N/m of water on the 3 m gutter.", f"Wie wiedereingebaut, die Mulde bei Starkregen bis zum Kämpfer gefüllt: {RAIN:.0f} N/m Wasser auf der 3-m-Rinne."), "bones": UP, "ground": "authored", "contacts": BRACKET_CONTACTS, "thermal": binding(0.0, 0.0, 0.0, 0.0, 0.0), "loads": [RAIN_LOAD] + REIN_GROUND},
]

CLIPS = [
    {"id": "lift", "title": T("Lift off the bearers", "Abheben von den Unterlegern"), "description": T("Two carriers reach under the tied bundle, take its weight and raise it 0.80 m; bearers and lone gutter stay.", "Zwei Träger greifen unter das gebundene Bündel, übernehmen sein Gewicht und heben es 0,80 m an; Unterleger und einzelne Rinne bleiben."), "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "step"}, {"t": 1, "pose": "gripped", "ease": "smooth"}, {"t": 3.5, "pose": "lifted", "ease": "step"}, {"t": 4, "pose": "lifted", "ease": "step"}],
     "contacts": [{"anchor": "bearer-a-ground", "fromS": 0, "toS": 1}, {"anchor": "bearer-b-ground", "fromS": 0, "toS": 1}, {"anchor": "grip-a", "fromS": 1, "toS": 4}, {"anchor": "grip-b", "fromS": 1, "toS": 4}],
     "phases": [{"id": "gripping", "fromS": 0, "toS": 1, "title": T("Reaching under", "Untergreifen")}, {"id": "lifting", "fromS": 1, "toS": 3.5, "title": T("Lifting", "Anheben")}, {"id": "carrying", "fromS": 3.5, "toS": 4, "title": T("Carrying", "Tragen")}],
     "events": [{"t": 1, "kind": "contact-off", "title": T("Bundle leaves the bearers", "Bündel verlässt die Unterleger"), "target": "bearer-a-ground"}], "tracks": []},
    {"id": "cloudburst", "title": T("Cloudburst fills the gutter", "Starkregen füllt die Rinne"), "description": T("The water in the reinstalled gutter rises from nothing to the springing in five seconds, holds, and drains again.", "Das Wasser in der wiedereingebauten Rinne steigt in fünf Sekunden von null bis zum Kämpfer, steht und läuft wieder ab."), "durationS": 10, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-rain", "ease": "smooth"}, {"t": 10, "pose": "reinstalled-rain", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in BRACKET_CONTACTS],
     "phases": [{"id": "filling", "fromS": 0, "toS": 5, "title": T("Filling", "Füllen")}, {"id": "full", "fromS": 5, "toS": 7, "title": T("Full", "Voll")}, {"id": "draining", "fromS": 7, "toS": 10, "title": T("Draining", "Ablaufen")}],
     "events": [{"t": 5, "kind": "load-on", "title": T("Water at the springing", "Wasser am Kämpfer"), "target": "rainwater"}],
     "tracks": [{"target": "load:rainwater", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 1}, {"t": 7, "v": 1}, {"t": 10, "v": 0}]}]},
]

STRUCTURE = {
    "gravityMS2": G,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        T(f"Titanium zinc to EN 988 (0.2 % proof stress at least 100 MPa, modulus about 80 GPa), 0.7 mm; gutter size 333 to EN 612 as modelled: girth {GIRTH * 1000:.0f} mm, A = {SEC_A * 1e6:.0f} mm², I = {SEC_I * 1e8:.1f} cm⁴ about the horizontal centroid axis, {GIRTH * T_ZN * RHO_ZN:.2f} kg/m. Masses are section x density of the modelled sheets; a pipe is taken with its nominal girth of 333 mm including the seam.", f"Titanzink nach EN 988 (0,2-%-Dehngrenze mindestens 100 MPa, E-Modul etwa 80 GPa), 0,7 mm; Rinne Nenngröße 333 nach EN 612 wie modelliert: Zuschnitt {GIRTH * 1000:.0f} mm, A = {SEC_A * 1e6:.0f} mm², I = {SEC_I * 1e8:.1f} cm⁴ um die waagrechte Schwerachse, {GIRTH * T_ZN * RHO_ZN:.2f} kg/m. Massen sind Querschnitt x Dichte der modellierten Bleche; ein Rohr ist mit seinem Nennzuschnitt von 333 mm einschließlich Naht angesetzt.".replace(".", ",").replace("0,2-%", "0,2-%")),
        T("Stored: bundle and lone gutter rest on two bearers 2.40 m apart with 0.30 m overhangs. Carried: two people hold the bundle 0.25 m from its ends (pin and roller). Reinstalled: four fascia brackets at 0.80 m (EN 1462, spacing within the 0.90 m of the trade rules), the first as a pin, the others as rollers; the gutter is a three-span beam with 0.30 m overhangs.", "Gelagert: Bündel und einzelne Rinne liegen auf zwei Unterlegern im Abstand 2,40 m mit 0,30 m Überstand. Getragen: zwei Personen halten das Bündel 0,25 m von seinen Enden (Festlager und Rollenlager). Wiedereingebaut: vier Stirnbretthalter im Abstand 0,80 m (EN 1462, Abstand innerhalb der 0,90 m der Fachregeln), der erste als Festlager, die übrigen als Rollenlager; die Rinne ist ein Dreifeldträger mit 0,30 m Überstand."),
        T(f"Rainwater: the trough full to the springing holds the nominal cross-section of 91.9 cm² of EN 612, {RAIN:.1f} N/m; it is applied over the whole length.", f"Regenwasser: die bis zum Kämpfer gefüllte Mulde fasst den Nennquerschnitt von 91,9 cm² nach EN 612, {RAIN:.1f} N/m; es wirkt über die ganze Länge.".replace(f"{RAIN:.1f}", f"{RAIN:.1f}".replace(".", ","))),
        T("The solver treats each pose as one rigid body on supports of equal stiffness. Where the asset is two separately supported bodies (the gutter at the eaves and the bundle in the yard; the carried bundle and what stays on the ground), the statically determinate yard reactions under the bearers are applied as known loads (yard-under-bearer), so that brackets and hands carry exactly their own body; among the four brackets the solver shares by equal stiffness, not by continuous-beam coefficients.", "Der Löser behandelt jede Pose als einen starren Körper auf Auflagern gleicher Steifigkeit. Wo das Asset zwei getrennt gelagerte Körper ist (die Rinne an der Traufe und das Bündel im Lager; das getragene Bündel und das am Boden Verbliebene), werden die statisch bestimmten Bodenreaktionen unter den Unterlegern als bekannte Lasten angesetzt (yard-under-bearer), damit Halter und Hände genau ihren eigenen Körper tragen; unter den vier Haltern verteilt der Löser nach gleicher Steifigkeit, nicht nach Durchlaufträgerbeiwerten."),
    ],
    "clinical": False,
}

REFERENCES = [
    {"id": "en-612", "citation": "EN 612:2005 Eaves gutters with bead stiffened fronts and rainwater pipes with seamed joints made of metal sheet: half-round gutter of nominal size 333 (girth 333 mm, top width 153 mm, bead diameter at least 18 mm, back edge higher than the bead, cross-section 92 cm2), round rainwater pipe of nominal size 100; minimum thickness of zinc sheet 0.70 mm for both."},
    {"id": "din-18461", "citation": "DIN 18461:1989-09 Hängedachrinnen, Regenfallrohre außerhalb von Gebäuden und Zubehörteile aus Metallblech: the German predecessor of EN 612 with the dimension tables of the half-round gutter 333 (d1 153 mm, bead 20 mm, water fold 11 mm, back 10 mm higher) and the pipe 100."},
    {"id": "en-988", "citation": "EN 988:1996 Zinc and zinc alloys, specification for rolled flat products for building: titanium zinc, density 7.2 kg/dm3, 0.2 % proof stress at least 100 N/mm2, tensile strength at least 150 N/mm2, thermal expansion 0.022 mm/mK; thermal conductivity about 110 W/mK and specific heat about 400 J/kgK from manufacturers' data sheets."},
    {"id": "en-1462", "citation": "EN 1462:2004 Brackets for eaves gutters, requirements and testing: bracket classes by load; flat steel brackets of 25 x 4 mm for gutters of size 333."},
    {"id": "en-12056-3", "citation": "EN 12056-3:2000 Gravity drainage systems inside buildings, part 3: roof drainage, layout and calculation (capacity of eaves gutters from their cross-section, design rainfall)."},
    {"id": "zvshk-fachregeln", "citation": "ZVSHK, Fachregeln des Klempner-Handwerks (Richtlinien für die Ausführung von Klempnerarbeiten an Dach und Fassade): spacing of gutter brackets at most 900 mm, soldered stop ends and joints, fall of the gutter 1 to 3 mm/m."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3 (softwood 500 kg/m3: lambda 0.13 W/mK, c 1600 J/kgK; steel 50 W/mK, 450 J/kgK)."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth; about 25 mm of yard timber taken as storage depth of a bearer face."},
    {"id": "ashrae-fundamentals", "citation": "ASHRAE Handbook Fundamentals (2021), thermal radiation properties of building materials (bright and oxidised zinc and galvanised steel, weathered wood; rounded values guided by the chapter, not table look-ups)."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

NEW_TAGS = {"zinc": T("zinc", "Zink"), "gutter": T("gutter", "Dachrinne"), "downpipe": T("downpipe", "Fallrohr")}


def tag(slug):
    """🏷️ A tag with its title from the shared tag list, or a new handwritten one."""
    return {"id": slug, "title": TAGS[slug] if slug in TAGS else NEW_TAGS[slug]}


def representation(scale, geometry):
    """🗺️ One authored representation."""
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": geometry, "decisions": REP_DECISIONS[scale]}


def volume(scale, body, thermal, structure):
    """🔧️ One authored volume."""
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": VOL_DECISIONS[scale]}


ASSET = {
    "id": "reclaimed-zinc-gutter-bundle",
    "category": "components",
    "title": T("Reclaimed Zinc Gutter Bundle", "Gebrauchtes Zinkrinnenbündel"),
    "summary": T(
        "Five reclaimed half-round gutters of titanium zinc, nominal size 333, 3 m long, with a blue-grey patina and the solder of their old joints: four nested bead on bead with two DN 100 downpipes and tied twice with wire, the fifth with its soldered stop end and four fascia brackets beside them on two squared timbers; carried by two people, and the fifth gutter reinstalled at the eaves on its brackets, full of rainwater in a cloudburst.",
        "Fünf gebrauchte halbrunde Dachrinnen aus Titanzink, Nenngröße 333, 3 m lang, mit blaugrauer Patina und dem Lot ihrer alten Stöße: vier Wulst auf Wulst geschachtelt mit zwei Fallrohren DN 100 und zweimal mit Draht gebunden, die fünfte mit angelötetem Rinnenboden und vier Stirnbretthaltern daneben auf zwei Kanthölzern; von zwei Personen getragen, und die fünfte Rinne an der Traufe in ihren Haltern wiedereingebaut, bei Starkregen voll Regenwasser.",
    ),
    "tags": [tag(s) for s in ("component", "reclaimed", "zinc", "sheet-metal", "gutter", "downpipe", "roof", "rain", "bundle", "stored", "weathered")],
    "provenance": with_source_statement({
        "author": "Semio staffage component authors",
        "method": "handcrafted",
        "created": "2026-12-23",
        "references": REFERENCES,
        "notes": T(
            f"Gutters of nominal size 333 modelled with a girth of {GIRTH * 1000:.0f} mm (153 mm opening, 20 mm bead, 11 mm water fold, back 5 mm above the bead top), 0.7 mm, 3.00 m, one sawn to 2.80 m; pipes 100 mm x 2.00 m; brackets 25 x 4 mm at 0.80 m; nesting pitch 20.5 mm. Dimensions after EN 612 and DIN 18461, arrangement and traces of use are authored estimates; nothing is measured.",
            f"Rinnen der Nenngröße 333, modelliert mit einem Zuschnitt von {GIRTH * 1000:.0f} mm (153 mm Öffnung, 20-mm-Wulst, 11 mm Wasserfalz, Hinterkante 5 mm über der Wulstoberkante), 0,7 mm, 3,00 m, eine auf 2,80 m gesägt; Rohre 100 mm x 2,00 m; Halter 25 x 4 mm im Abstand 0,80 m; Schachtelabstand 20,5 mm. Maße nach EN 612 und DIN 18461, Anordnung und Gebrauchsspuren sind Schätzungen; nichts ist gemessen.",
        ),
    }),
    "dimensions": {"heightM": round(HEIGHT, 3), "widthM": L, "depthM": BEARER_L, "massKg": round(M_TOTAL, 2)},
    "materials": MATERIALS,
    "rig": {"kind": "structural", "root": "yard", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {"50": representation(50, rep_50()), "100": representation(100, rep_100()), "200": representation(200, rep_200()), "500": representation(500, rep_500())},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {"50": volume(50, body_50(), thermal_50(), structure_50()), "100": volume(100, body_100(), thermal_100(), structure_100()), "200": volume(200, body_200(), thermal_200(), structure_200()), "500": volume(500, body_500(), thermal_500(), structure_500())},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}


def main():
    """🖨️ Writes the document and prints the measurement table."""
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}
    OUT.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    rows = [
        ("girth modelled (m)", GIRTH), ("girth nominal (m)", GIRTH_NOMINAL), ("opening inside (m)", 2 * (RC - T_ZN / 2)), ("bead outer diameter (m)", 2 * RB + T_ZN),
        ("section area (m2)", SEC_A), ("centroid above centre (m)", SEC_C), ("second moment (m4)", SEC_I), ("gutter mass per m (kg)", GIRTH * T_ZN * RHO_ZN),
        ("gutter 3 m (kg)", M_GUTTER), ("stop end (kg)", M_STOP), ("pipe 2 m (kg)", M_PIPE), ("bracket (kg)", M_BRACKET), ("wire (kg)", M_WIRE), ("bearer (kg)", M_BEARER),
        ("bundle bone (kg)", M_BUNDLE), ("total (kg)", M_TOTAL), ("bundle com x, y", (COM_X_BUNDLE, COM_Y_BUNDLE)), ("height (m)", HEIGHT), ("stack top (m)", Y3 + RISE_B + T_ZN / 2),
        ("gutter z range", GZ[:2]), ("stack z range", SZ[:2]), ("wire z range", WZ[:2]), ("rain (N/m)", RAIN),
        ("area gutter", AREA_GUTTER), ("area pack", AREA_PACK), ("area pipes", AREA_PIPES), ("area fittings", AREA_FITTINGS), ("area bearers", AREA_BEARERS),
        ("yard reactions reinstalled A/B (N)", (STAY_REIN_A, STAY_REIN_B)), ("yard reactions lifted A/B (N)", (STAY_LIFT_A, STAY_LIFT_B)),
    ]
    for name, value in rows:
        print(f"{name:36s} {value}")
    print(f"written {OUT}")


if __name__ == "__main__":
    main()
