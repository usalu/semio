"""🚧️ Authors the realistic asset `used-pram-gate-barrier`: an offset entrance barrier (Umlaufsperre) of two removable red-white tubular steel bows across a water-bound park path, with rig, poses, clips, thermal, structure, 2D drawings and 3D models at four scales.

Run `python3 author-used-pram-gate-barrier.py`; it writes `🔣️.json` next to itself.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-PARK-OBJECTS-STAFFAGE-COLLECTION/brief.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
G = 9.80665
RHO_S = 7850.0
RHO_C = 2400.0
RHO_G = 1900.0

D = 0.0603
T = 0.0025
R = D / 2
DK = 0.0424
TK = 0.0025
RK = DK / 2
RB = 0.15
H = 1.0
YC = H - R
YT = YC - RB
YK = 0.5
ZO = 1.5 - R
ZI = R
SPAN = ZO - ZI
XA = -0.78
XB = 0.78
SP = 0.40
SLO = 0.070
SLT = 0.0032
SLI = SLO - 2 * SLT
FF = 0.30
FD = 0.50
PX = 1.6
PZ = 1.5
PT = 0.10
RUT_D = 0.025
RUT_HW = 0.30
RUT_A = 0.5
BK = 0.025
BKW = 0.4
LUG_U, LUG_V, LUG_W = 0.06, 0.05, 0.04
LUG_Y = 0.03
RW = 0.06
PLAY_DEG = math.degrees((SLI - D) / SP)

A60 = math.pi / 4 * (D ** 2 - (D - 2 * T) ** 2)
I60 = math.pi / 64 * (D ** 4 - (D - 2 * T) ** 4)
AK = math.pi / 4 * (DK ** 2 - (DK - 2 * TK) ** 2)
IK = math.pi / 64 * (DK ** 4 - (DK - 2 * TK) ** 4)
L_POST = SP + YT
L_BEND = math.pi / 2 * RB
L_TOP = SPAN - 2 * RB
L_RAIL = L_TOP + 2 * L_BEND
L_KNEE = SPAN - D
M_LUG = LUG_U * LUG_V * LUG_W * RHO_S * 0.35
M_POST = A60 * L_POST * RHO_S
M_RAIL = A60 * L_RAIL * RHO_S
M_KNEE = AK * L_KNEE * RHO_S
M_BOW = 2 * M_POST + M_RAIL + M_KNEE + M_LUG
M_TOTAL = 2 * M_BOW
M_FOOT = FF * FF * FD * RHO_C
RAIL_COM_V = (L_TOP * 0 + 2 * L_BEND * (-RB + RB * 2 * math.sqrt(2) / math.pi * math.sin(math.pi / 4))) / L_RAIL
LINE_LOAD = 1000.0
RAIL_N = LINE_LOAD * 1.5
SIGMA_RAIL = RAIL_N / 2 * YC / (I60 / R)
DEFL_RAIL = RAIL_N / 2 * YC ** 3 / (3 * 210e9 * I60)

BOWS = {"a": {"x": XA, "zo": -ZO, "zi": -ZI, "sg": -1}, "b": {"x": XB, "zo": ZO, "zi": ZI, "sg": 1}}
ID = ((1, 0, 0), (0, 1, 0), (0, 0, 1))
UP = ((0, 1, 0), (-1, 0, 0), (0, 0, 1))
LAT = ((0, 0, 1), (0, 1, 0), (-1, 0, 0))
FRAMES = {"ground": ((0, 0, 0),) + ID, "path": ((0, 0, 0),) + ID}
for _n, _b in BOWS.items():
    _zmin = min(_b["zo"], _b["zi"])
    FRAMES[f"bow-{_n}-lift"] = ((_b["x"], 0, 0),) + ID
    FRAMES[f"bow-{_n}"] = ((_b["x"], 0, 0),) + ID
    FRAMES[f"bow-{_n}-post-outer"] = ((_b["x"], -SP, _b["zo"]),) + UP
    FRAMES[f"bow-{_n}-post-inner"] = ((_b["x"], -SP, _b["zi"]),) + UP
    FRAMES[f"bow-{_n}-rail"] = ((_b["x"], YC, _zmin),) + LAT
    FRAMES[f"bow-{_n}-knee"] = ((_b["x"], YK, _zmin),) + LAT


def t(en, de):
    """🗣️ One bilingual text."""
    return {"en": en, "de": de}


def r(x, n=5):
    """🎯️ Rounds a number for the document."""
    v = round(x + 0.0, n)
    return 0.0 if v == 0 else v


def rv(p, n=5):
    """📍️ Rounds a vector."""
    return [r(c, n) for c in p]


def ldir(bone, d):
    """🧭️ A world direction in the rest frame (u, v, w) of a bone."""
    _, u, v, w = FRAMES[bone]
    return [sum(d[i] * a[i] for i in range(3)) for a in (u, v, w)]


def loc(bone, p):
    """🗺️ A world point in the rest frame (u, v, w) of a bone."""
    o = FRAMES[bone][0]
    return ldir(bone, [p[i] - o[i] for i in range(3)])


def qmul(a, b):
    """✖️ Quaternion product a*b ([x, y, z, w])."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


LIMB = [0.5, 0.5, 0.5, 0.5]


def arc(d):
    """🧲️ The shortest rotation that turns the bone axis u into the unit direction d (bone-local)."""
    n = math.sqrt(sum(c * c for c in d))
    tx, ty, tz = (c / n for c in d)
    if tx < -0.999999:
        return [0, 1, 0, 0]
    q = [0, -tz, ty, 1 + tx]
    m = math.sqrt(sum(c * c for c in q))
    return [c / m for c in q]


def sections(bone, pts, tans, rad):
    """⭕️ Round loft sections through world points, each normal to its world tangent."""
    return [{"at": rv(loc(bone, p)), "rx": r(rad), "ry": r(rad), "exponent": 2, "rotation": rv(qmul(arc(ldir(bone, tn)), LIMB), 6)} for p, tn in zip(pts, tans)]


def rut_centre(x):
    """〰️ Lateral position of the worn line through the chicane at x: round the free end of bow A on the left, round the free end of bow B on the right."""
    if abs(x) <= XB:
        return -RUT_A * math.sin(math.pi * x / (2 * XB))
    return (1 if x < 0 else -1) * RUT_A * math.cos(math.pi / 2 * (abs(x) - XB) / (PX - XB)) ** 2


def rut_fade(x):
    """🌫️ How much of the rut depth remains at x: full between the bows, none at the cut edges of the sample."""
    return 1.0 if abs(x) <= 1.2 else math.cos(math.pi / 2 * (abs(x) - 1.2) / (PX - 1.2)) ** 2


def rut(x, z):
    """🕳️ Depth of the worn line below the path surface at (x, z)."""
    q = ((z - rut_centre(x)) / RUT_HW) ** 2
    return RUT_D * rut_fade(x) * (1 - q) ** 2 if q < 1 else 0.0


def knee_x(n, z):
    """🥴️ Forward set of the knee rail of bow A at lateral z: rammed 25 mm out of line at mid-span by a cargo bike; bow B is straight."""
    if n != "a":
        return 0.0
    q = (z + (ZO + ZI) / 2) / BKW
    return BK * math.cos(math.pi / 2 * q) ** 2 if abs(q) < 1 else 0.0


def knee_dx(n, z):
    """📐️ Slope dx/dz of the bent knee rail."""
    if n != "a":
        return 0.0
    q = (z + (ZO + ZI) / 2) / BKW
    return -BK * math.pi / (2 * BKW) * math.sin(math.pi * q) if abs(q) < 1 else 0.0


HOLES = [(XA - FF / 2, XA + FF / 2, -PZ, -ZO + FF / 2), (XA - FF / 2, XA + FF / 2, -ZI - FF / 2, -ZI + FF / 2), (XB - FF / 2, XB + FF / 2, ZI - FF / 2, ZI + FF / 2), (XB - FF / 2, XB + FF / 2, ZO - FF / 2, PZ)]
FOOTS = [("a-outer", XA, -ZO), ("a-inner", XA, -ZI), ("b-inner", XB, ZI), ("b-outer", XB, ZO)]


def lines(lo, hi, step, fixed):
    """📏️ Grid lines from lo to hi about every step that contain every fixed line."""
    out = sorted(set([lo, hi] + [f for f in fixed if lo < f < hi]))
    n = round((hi - lo) / step)
    for k in range(1, n):
        c = lo + (hi - lo) * k / n
        if all(abs(c - f) > step * 0.45 for f in out):
            out.append(c)
    return sorted(out)


def path_mesh(step):
    """🟫️ The water-bound path sample as a closed mesh: the worn line dished into its top, a flat cut 0.1 m below, the four foundation collars cut out; returns world vertices, triangles, top area."""
    xs = lines(-PX, PX, step, [h[0] for h in HOLES] + [h[1] for h in HOLES])
    zs = lines(-PZ, PZ, step, [h[2] for h in HOLES] + [h[3] for h in HOLES])
    nx, nz = len(xs), len(zs)
    inside = lambda i, j: 0 <= i < nx - 1 and 0 <= j < nz - 1 and not any(h[0] - 1e-9 <= xs[i] and xs[i + 1] <= h[1] + 1e-9 and h[2] - 1e-9 <= zs[j] and zs[j + 1] <= h[3] + 1e-9 for h in HOLES)
    index = {}
    verts = []

    def vid(top, i, j):
        key = (top, i, j)
        if key not in index:
            index[key] = len(verts)
            verts.append((xs[i], -rut(xs[i], zs[j]) if top else -PT, zs[j]))
        return index[key]

    tris = []
    area = 0.0
    for i in range(nx - 1):
        for j in range(nz - 1):
            if not inside(i, j):
                continue
            c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            a, b, cc, d = (vid(True, *q) for q in c)
            tris += [[a, b, cc], [a, cc, d]]
            area += tri_area(verts[a], verts[b], verts[cc]) + tri_area(verts[a], verts[cc], verts[d])
            a2, b2, c2, d2 = (vid(False, *q) for q in c)
            tris += [[a2, c2, b2], [a2, d2, c2]]
            for (p, q), (ni, nj) in (((c[0], c[1]), (i - 1, j)), ((c[1], c[2]), (i, j + 1)), ((c[2], c[3]), (i + 1, j)), ((c[3], c[0]), (i, j - 1))):
                if inside(ni, nj):
                    continue
                pt, qt, pb, qb = vid(True, *p), vid(True, *q), vid(False, *p), vid(False, *q)
                tris += [[qt, pt, pb], [qt, pb, qb]]
    edges = {}
    for tri in tris:
        for p, q in ((tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])):
            edges[(p, q)] = edges.get((p, q), 0) + 1
    assert all(n == 1 and (q, p) in edges for (p, q), n in edges.items()), "path mesh is not a closed manifold"
    vol = sum((p[0] * (q[1] * s[2] - q[2] * s[1]) - p[1] * (q[0] * s[2] - q[2] * s[0]) + p[2] * (q[0] * s[1] - q[1] * s[0])) / 6 for p, q, s in ((verts[a], verts[b], verts[c]) for a, b, c in tris))
    assert vol > 0, "path mesh is inside out"
    return verts, tris, area


def tri_area(p, q, s):
    """📐️ Area of a triangle."""
    u = [q[k] - p[k] for k in range(3)]
    w = [s[k] - p[k] for k in range(3)]
    c = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]]
    return math.sqrt(sum(x * x for x in c)) / 2


def ngon(cz, cx, rad, n):
    """🔵️ A regular polygon about (cz, cx) in the (w, u) profile plane of the ground bone."""
    return [[cz + rad * math.cos(2 * math.pi * k / n), cx + rad * math.sin(2 * math.pi * k / n)] for k in range(n)]


def path_outline():
    """🧩️ The plan outline of the path sample with its two edge notches, in (z, x)."""
    a, b = HOLES[0], HOLES[3]
    return [[-PZ, -PX], [-PZ, a[0]], [a[3], a[0]], [a[3], a[1]], [-PZ, a[1]], [-PZ, PX], [PZ, PX], [PZ, b[1]], [b[2], b[1]], [b[2], b[0]], [PZ, b[0]], [PZ, -PX]]


def hole_rect(h):
    """⬜️ A foundation cut-out of the path as a (z, x) ring."""
    return [[h[2], h[0]], [h[3], h[0]], [h[3], h[1]], [h[2], h[1]]]


REFS = [
    ("fgsv-era-2010", "FGSV (2010). Empfehlungen für Radverkehrsanlagen (ERA), Forschungsgesellschaft für Straßen- und Verkehrswesen, Köln, section 11.1.10 Poller, Umlaufsperren und sonstige Einbauten (offset barriers only where unavoidable; the two barriers at least 1.50 m apart and not overlapping, so that cycles with trailers, cargo bikes and wheelchairs can pass; conspicuous red-white marking)."),
    ("din-18040-3-2014", "DIN 18040-3:2014-12 Barrierefreies Bauen - Planungsgrundlagen - Teil 3: Öffentlicher Verkehrs- und Freiraum (offset barriers: clear passage at least 0.90 m, at least 1.50 m between the barriers, a 1.50 x 1.50 m manoeuvring area; contrasting marking and a detectable lower edge for long-cane users)."),
    ("din-en-1991-1-1-na-2010", "DIN EN 1991-1-1/NA:2010-12 National Annex, Eurocode 1: Actions on structures - Part 1-1, Table 6.12DE (horizontal line load on barriers and parapets at handrail height: 1.0 kN/m for areas open to the public of categories C1 to C4)."),
    ("en-10219-2-2006", "EN 10219-2:2006 Cold formed welded structural hollow sections of non-alloy and fine grain steels - Part 2: Tolerances, dimensions and sectional properties (CHS 60.3 x 2.5: A 4.54 cm2, 3.56 kg/m, I 19.0 cm4; CHS 42.4 x 2.5: A 3.13 cm2, 2.46 kg/m, I 6.26 cm4)."),
    ("en-10025-2-2019", "EN 10025-2:2019 Hot rolled products of structural steels - Part 2: Non-alloy structural steels (S235: yield strength 235 MPa, E 210 GPa)."),
    ("en-iso-1461-2022", "EN ISO 1461:2022 Hot dip galvanized coatings on fabricated iron and steel articles (zinc coating of bows, spigots and ground sleeves; the dull grey patina that forms outdoors within a few years)."),
    ("din-en-206-2021", "DIN EN 206:2021 and DIN 1045-2:2023 Concrete - Specification, performance, production and conformity (C20/25 for unreinforced point foundations of street furniture in the ground)."),
    ("fll-wassergebundene-wege-2007", "FLL (2007). Fachbericht zu Planung, Bau und Instandhaltung von wassergebundenen Wegen, Forschungsgesellschaft Landschaftsentwicklung Landschaftsbau, Bonn (water-bound surfacing of crushed stone 0/8 to 0/11 mm on a base course; wear lines and hollows form where traffic is channelled)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (steel 50 W/mK, 7800 kg/m3, 450 J/kgK; concrete 2400 kg/m3, 2.0 W/mK, 1000 J/kgK; gravel and crushed stone 2.0 W/mK, 1700-2200 kg/m3, 910-1180 J/kgK)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (Table A.11: total hemispherical emissivity of oxidised steel about 0.79, of galvanised sheet 0.2-0.3 new, of paints 0.9-0.95, of concrete and stone 0.9-0.95; solar absorptivity of metals and paints)."),
    ("berdahl-bretz-1997", "Berdahl, P., Bretz, S. E. (1997). Preliminary survey of the solar reflectance of cool roofing materials. Energy and Buildings 25(2), 149-158 (white coatings reflect about 0.8 new and lose 0.1-0.2 of their reflectance by chalking and soiling within a few years outdoors; red coatings reflect 0.2-0.4)."),
    ("oke-1987", "Oke, T. R. (1987). Boundary Layer Climates, 2nd ed., Routledge (Table 1.1: albedo of light dry soil and gravel 0.2-0.4, emissivity 0.90-0.98)."),
    ("municipal-barrier-catalogues", "Street-furniture catalogues of German manufacturers (catalogue-typical data, no brand): Umlaufsperren and Wegesperren as bows of steel tube 60 mm diameter, 1000 to 2000 mm long and 1000 mm above ground with a knee rail of 42 mm tube, hot-dip galvanised and white powder-coated with red reflective bands, either concreted in or removable in ground sleeves 400 mm deep with a padlock or triangular-key lock; 18 to 30 kg per bow."),
]


def mat(i, en, de, eps, alpha, rho, k, cp, e=None, fs=None, src="literature", ref="iso-10456-2007"):
    """🧱️ One material."""
    m = {"id": i, "title": t(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": cp}
    if e:
        m["elasticModulusPa"] = e
    if fs:
        m["strengthPa"] = fs
    m["source"] = src
    m["reference"] = ref
    return m


MATERIALS = [
    mat("steel-white-coated", "Galvanised S235 steel tube, white powder coat chalked and soiled", "Verzinktes Stahlrohr S235, weiße Pulverbeschichtung kreidend und verschmutzt", 0.9, 0.35, RHO_S, 50, 460, 210e9, 235e6, "authored-estimate", "berdahl-bretz-1997"),
    mat("steel-red-banded", "Galvanised S235 steel tube with faded red reflective bands", "Verzinktes Stahlrohr S235 mit ausgeblichenen roten Reflexbändern", 0.9, 0.62, RHO_S, 50, 460, 210e9, 235e6, "authored-estimate", "berdahl-bretz-1997"),
    mat("steel-scuffed-zinc", "Steel tube scuffed to the dull zinc by handlebars and pedals", "Stahlrohr, von Lenkern und Pedalen bis auf das matte Zink abgescheuert", 0.45, 0.7, RHO_S, 50, 460, 210e9, 235e6, "authored-estimate", "incropera-2018"),
    mat("steel-rusted", "Steel with rust where the coating is gone", "Stahl mit Rost, wo die Beschichtung fehlt", 0.82, 0.82, RHO_S, 50, 460, 210e9, 235e6, "literature", "incropera-2018"),
    mat("steel-galvanised-weathered", "Hot-dip galvanised steel of spigots and ground sleeves with dull patina", "Feuerverzinkter Stahl der Einsteckenden und Bodenhülsen mit matter Patina", 0.45, 0.7, RHO_S, 50, 460, 210e9, 235e6, "authored-estimate", "en-iso-1461-2022"),
    mat("concrete-c20", "Concrete C20/25 of the point foundations", "Beton C20/25 der Punktfundamente", 0.92, 0.6, RHO_C, 2.0, 1000, 30e9, 20e6, "literature", "iso-10456-2007"),
    mat("gravel-water-bound", "Water-bound surfacing of compacted crushed limestone", "Wassergebundene Decke aus verdichtetem Kalksteinbrechsand", 0.93, 0.68, RHO_G, 2.0, 1000, None, None, "literature", "oke-1987"),
]
W = {"white": "steel-white-coated", "red": "steel-red-banded", "scuff": "steel-scuffed-zinc", "rust": "steel-rusted", "galv": "steel-galvanised-weathered", "conc": "concrete-c20", "gravel": "gravel-water-bound"}
TONE = {"white": 0.93, "red": 0.42, "scuff": 0.62, "rust": 0.3, "galv": 0.55, "conc": 0.7, "gravel": 0.82}
REG = {"white": "white-coat", "red": "red-bands", "scuff": "scuffed-zinc", "rust": "rust-feet", "galv": "rust-feet", "conc": "footings", "gravel": "gravel-path"}
REGION_IDS = ["white-coat", "red-bands", "scuffed-zinc", "rust-feet", "footings", "gravel-path"]


def sec(area, inertia, fibre, material, en, de):
    """📏️ A member section."""
    return {"areaM2": r(area, 7), "secondMomentM4": r(inertia, 10), "extremeFibreM": r(fibre, 5), "material": material, "title": t(en, de)}


def mass(kg, comx, comy, dist):
    """⚖️ A segment mass."""
    return {"kg": r(kg, 3), "comX": r(comx, 4), "comY": r(comy, 4), "distribution": dist, "source": "literature", "reference": "en-10219-2-2006"}


SEC60 = lambda: sec(A60, I60, R, "steel-white-coated", "Circular hollow section 60.3 x 2.5 mm, S235 (EN 10219-2)", "Rundrohr 60,3 x 2,5 mm, S235 (EN 10219-2)")
SEC42 = lambda: sec(AK, IK, RK, "steel-white-coated", "Circular hollow section 42.4 x 2.5 mm, S235 (EN 10219-2)", "Rundrohr 42,4 x 2,5 mm, S235 (EN 10219-2)")


def bone(i, parent, en, de, x, y, angle, length, joint, z=None, abd=None, m=None, s=None):
    """🦴️ One bone."""
    b = {"id": i, "parent": parent, "title": t(en, de), "x": r(x), "y": r(y)}
    if z is not None:
        b["z"] = r(z)
    b["angleDeg"] = angle
    if abd is not None:
        b["abductionDeg"] = abd
    b["lengthM"] = r(length)
    b["joint"] = joint
    if m:
        b["mass"] = m
    if s:
        b["section"] = s
    return b


FIXED = {"type": "fixed"}
NAME = {"a": ("A (right half of the path)", "A (rechte Weghälfte)"), "b": ("B (left half of the path)", "B (linke Weghälfte)")}


def bow_bones(n):
    """🦴️ The bones of one bow: lift out of the sleeves, rock in the sleeves, two posts, top rail, knee rail."""
    b = BOWS[n]
    zmin = min(b["zo"], b["zi"])
    en, de = NAME[n]
    return [
        bone(f"bow-{n}-lift", "ground", f"Bow {en}: lifting out of the ground sleeves and carrying aside", f"Bügel {de}: Ausheben aus den Bodenhülsen und Beiseitetragen", b["x"], 0, 0, 0.05, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.6, "swayMinM": -2.0, "swayMaxM": 0.0}),
        bone(f"bow-{n}", f"bow-{n}-lift", f"Bow {en}: rocking in the worn sleeves, laid flat when removed", f"Bügel {de}: Wackeln in den ausgeschlagenen Hülsen, ausgebaut flach abgelegt", 0, 0, 0, 0.05, {"type": "revolute", "minDeg": -2, "maxDeg": 92}),
        bone(f"bow-{n}-post-outer", f"bow-{n}", f"Bow {en}: post at the path edge with spigot and lock lug", f"Bügel {de}: Pfosten am Wegrand mit Einsteckende und Schlosslasche", 0, -SP, 90, L_POST, FIXED, z=b["zo"], m=mass(M_POST + M_LUG, L_POST / 2, 0, "uniform"), s=SEC60()),
        bone(f"bow-{n}-post-inner", f"bow-{n}", f"Bow {en}: post at the free end in the middle of the path with spigot", f"Bügel {de}: Pfosten am freien Ende in Wegmitte mit Einsteckende", 0, -SP, 90, L_POST, FIXED, z=b["zi"], m=mass(M_POST, L_POST / 2, 0, "uniform"), s=SEC60()),
        bone(f"bow-{n}-rail", f"bow-{n}", f"Bow {en}: top rail with its two bends", f"Bügel {de}: Holm mit seinen zwei Bögen", 0, YC, 0, SPAN, FIXED, z=zmin, abd=90, m=mass(M_RAIL, SPAN / 2, RAIL_COM_V, "point"), s=SEC60()),
        bone(f"bow-{n}-knee", f"bow-{n}", f"Bow {en}: knee rail", f"Bügel {de}: Knieholm", 0, YK, 0, SPAN, FIXED, z=zmin, abd=90, m=mass(M_KNEE, SPAN / 2, 0, "uniform"), s=SEC42()),
    ]


RIG = {"kind": "structural", "root": "ground", "bones": [
    bone("ground", None, "Point foundations and ground sleeves (stay in the ground)", "Punktfundamente und Bodenhülsen (bleiben im Boden)", 0, 0, 0, 0, FIXED),
    bone("path", "ground", "Sample of the water-bound path with its worn line", "Ausschnitt der wassergebundenen Wegedecke mit ihrer Trittspur", 0, 0, 0, 0, FIXED),
] + bow_bones("a") + bow_bones("b")}


def anchor(i, b, x, y, kind, en, de, z=None, **kw):
    """📍️ One anchor."""
    a = {"id": i, "bone": b, "x": r(x), "y": r(y)}
    if z is not None:
        a["z"] = r(z)
    a["kind"] = kind
    a["title"] = t(en, de)
    a.update(kw)
    return a


ANCHORS = []
for _n in ("a", "b"):
    _N = _n.upper()
    ANCHORS += [
        anchor(f"sleeve-{_n}-outer", f"bow-{_n}-post-outer", SP, 0, "support", f"Bow {_N}: edge post clamped in its ground sleeve at path level", f"Bügel {_N}: Randpfosten in seiner Bodenhülse auf Wegniveau eingespannt", support="fixed", footprintLengthM=SLO, footprintWidthM=SLO),
        anchor(f"sleeve-{_n}-inner", f"bow-{_n}-post-inner", SP, 0, "support", f"Bow {_N}: free-end post clamped in its ground sleeve at path level", f"Bügel {_N}: Pfosten am freien Ende in seiner Bodenhülse auf Wegniveau eingespannt", support="fixed", footprintLengthM=SLO, footprintWidthM=SLO),
    ]
ANCHORS += [
    anchor("hands-a-outer", "bow-a-rail", 0.3, 0, "support", "Depot worker's hand on the top rail of bow A near the path edge", "Hand des Bauhofmitarbeiters am Holm von Bügel A nahe dem Wegrand", support="pin"),
    anchor("hands-a-inner", "bow-a-rail", SPAN - 0.3, 0, "support", "Depot worker's hand on the top rail of bow A near the free end", "Hand des Bauhofmitarbeiters am Holm von Bügel A nahe dem freien Ende", support="pin"),
    anchor("rest-a-outer", "bow-a-post-outer", SP + 0.45, R, "contact", "Edge post of bow A lying on the verge", "Randpfosten von Bügel A auf dem Bankett liegend", support="contact", normalDeg=90, footprintLengthM=0.8, footprintWidthM=D, frictionCoefficient=0.5),
    anchor("rest-a-inner", "bow-a-post-inner", SP + 0.45, R, "contact", "Free-end post of bow A lying on the verge", "Pfosten am freien Ende von Bügel A auf dem Bankett liegend", support="contact", normalDeg=90, footprintLengthM=0.8, footprintWidthM=D, frictionCoefficient=0.5),
    anchor("grip-b", "bow-b-rail", 0.3, R, "load", "Where a passing cyclist steadies a hand on the top rail of bow B", "Wo sich ein durchfahrender Radfahrer mit der Hand am Holm von Bügel B abstützt"),
    anchor("pedal-b", "bow-b-post-inner", SP + 0.2, 0, "load", "Where pedals and panniers strike the free-end post of bow B", "Wo Pedale und Packtaschen den Pfosten am freien Ende von Bügel B treffen"),
    anchor("rail-centre-b", "bow-b-rail", SPAN / 2, 0, "load", "Middle of the top rail of bow B (line load)", "Mitte des Holms von Bügel B (Holmlast)"),
]


def rb(e, s, **kw):
    """🌞️ One region binding."""
    b = {"exposedFraction": e, "sunlitFraction": s}
    b.update(kw)
    return b


def bind(*bs):
    """🌡️ The region bindings of one pose."""
    return {"regions": dict(zip(REGION_IDS, bs)), "emitters": {}}


def load(i, kind, en, de, anchor_, fx, fy, src="authored-estimate", ref="fgsv-era-2010"):
    """🧲️ One applied load at an anchor."""
    return {"id": i, "kind": kind, "title": t(en, de), "anchor": anchor_, "fxN": r(fx, 1), "fyN": r(fy, 1), "source": src, "reference": ref}


def shape(i, bone_, role, z, filled, tone, geom, key, **kw):
    """✏️ One 2D shape bound to a bone, region and material of the part key."""
    s = {"id": i, "bone": bone_, "role": role, "z": z, "filled": filled, "tone": tone}
    s.update(geom)
    if key:
        s["region"] = REG[key]
        s["material"] = W[key]
    s.update(kw)
    return s


def g_rect(x0, y0, x1, y1):
    """⬛️ Rect geometry from two corners."""
    return {"kind": "rect", "x": r(min(x0, x1)), "y": r(min(y0, y1)), "w": r(abs(x1 - x0)), "h": r(abs(y1 - y0))}


def g_poly(points, closed=True):
    """🔺️ Poly geometry."""
    return {"kind": "poly", "points": [rv(p) for p in points], "closed": closed}


def g_ell(cx, cy, rx, ry):
    """⚪️ Ellipse geometry."""
    return {"kind": "ellipse", "cx": r(cx), "cy": r(cy), "rx": r(rx), "ry": r(ry)}


def g_path(segs):
    """〰️ Path geometry of open strokes (list of point lists)."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r(p[0])} {r(p[1])}" for p in seg) for seg in segs)}


def el(bone_, pts):
    """🧭️ World side-elevation points (x, y) in the (u, v) plane of a sagittal bone."""
    out = []
    for x, y in pts:
        q = loc(bone_, (x, y, FRAMES[bone_][0][2]))
        out.append((q[0], q[1]))
    return out


class Scale:
    """🏗️ Collects the three solid lists and the three drawings of one scale; every tube is stated once and goes into the body, the thermal and structure lists and, as the same bar or loft, into all three views."""

    def __init__(self, s):
        self.s = s
        self.body, self.th, self.st = [], [], []
        self.e, self.f, self.p = [], [], []
        self.z = 3.0

    def solid(self, sol, key, member=None, part="member", faces=None):
        """➕️ A body solid with its thermal reference and, when it bears, its structure reference."""
        self.body.append(sol)
        ref = {"id": "th-" + sol["id"], "of": sol["id"], "region": REG[key]}
        if faces:
            ref["sectionFaces"] = faces
        self.th.append(ref)
        if member:
            self.st.append({"id": "st-" + sol["id"], "of": sol["id"], "member": member, "part": part})

    def draw3(self, sh):
        """🖊️ One 3D-true shape (bar or loft) in all three views."""
        for view in (self.e, self.f, self.p):
            view.append(dict(sh))

    def tube(self, i, bone_, key, a, b, rad, bear=True, part="member", faces=None, **kw):
        """🪈️ A straight tube between two world points: a round loft of two sections and the same bar in the drawings."""
        d = [b[k] - a[k] for k in range(3)]
        sol = {"id": i, "kind": "loft", "bone": bone_, "material": W[key], "role": "body", "tone": TONE[key], "sections": sections(bone_, [a, b], [d, d], rad), "capStart": True, "capEnd": True}
        sol.update(kw)
        self.solid(sol, key, bone_ if bear else None, part, faces)
        self.z += 0.01
        la, lb = loc(bone_, a), loc(bone_, b)
        geom = {"kind": "member", "from": dict(zip("xyz", rv(la))), "to": dict(zip("xyz", rv(lb))), "section": {"kind": "circle", "d": r(2 * rad)}} if bear and part == "member" else {"kind": "body", "of": [i]}
        self.draw3(shape(i, bone_, "body", r(self.z, 3), True, TONE[key], geom, key))

    def curve(self, i, bone_, key, pts, tans, rad, bear=True, **kw):
        """➰️ A bent tube through world points with their tangents: a round loft, and the same loft in the drawings."""
        secs = sections(bone_, pts, tans, rad)
        sol = {"id": i, "kind": "loft", "bone": bone_, "material": W[key], "role": "body", "tone": TONE[key], "sections": secs, "capStart": True, "capEnd": True}
        sol.update(kw)
        self.solid(sol, key, bone_ if bear else None)
        self.z += 0.01
        self.draw3(shape(i, bone_, "body", r(self.z, 3), True, TONE[key], {"kind": "loft", "sections": secs}, key))

    def ball(self, i, bone_, c, rad, part):
        """🟠️ A joint or mass marker of the structure list at a world point."""
        self.st.append({"id": i, "kind": "ellipsoid", "bone": bone_, "material": W["white"], "role": "detail", "tone": 0.3, "radii": [r(rad)] * 3, "transform": {"translation": rv(loc(bone_, c))}, "member": bone_, "part": part})


def bend_start(x, zmin, yt, rb, n):
    """↪️ The bend at the low-z end of a bow, from the post going up to the rail going towards +z: world points and tangents."""
    out = []
    for k in range(n + 1):
        a = math.pi / 2 * k / n
        out.append(((x, yt + rb * math.sin(a), zmin + rb - rb * math.cos(a)), (0, math.cos(a), math.sin(a))))
    return [p for p, _ in out], [d for _, d in out]


def bend_end(x, zmax, yt, rb, n):
    """↩️ The bend at the high-z end of a bow, from the rail going towards +z to the post going down: world points and tangents."""
    out = []
    for k in range(n + 1):
        a = math.pi / 2 * k / n
        out.append(((x, yt + rb * math.cos(a), zmax - rb + rb * math.sin(a)), (0, -math.sin(a), math.cos(a))))
    return [p for p, _ in out], [d for _, d in out]


def box(i, bone_, key, lo, hi, role="body"):
    """📦️ A box solid from its world corners (axis-aligned bones only)."""
    _, u, v, w = FRAMES[bone_]
    size = [sum(abs(a[k]) * (hi[k] - lo[k]) for k in range(3)) for a in (u, v, w)]
    return {"id": i, "kind": "box", "bone": bone_, "material": W[key], "role": role, "tone": TONE[key], "size": rv(size), "transform": {"translation": rv(loc(bone_, [(lo[k] + hi[k]) / 2 for k in range(3)]))}}


def extrude(i, key, profile, y0, y1, holes=None):
    """🧊️ A vertical extrusion of a (z, x) outline on the ground bone."""
    s = {"id": i, "kind": "extrude", "bone": "ground", "material": W[key], "role": "body", "tone": TONE[key], "profile": [rv(p) for p in profile], "plane": "zx", "from": r(y0), "to": r(y1)}
    if holes:
        s["holes"] = [[rv(p) for p in h] for h in holes]
    return s


SPIGOT_FACES = ["+v", "-v", "+w", "-w", "-u"]
S5 = ["+u", "-u", "+w", "-w", "-v"]
S6 = S5 + ["+v"]


def square(cx, cz):
    """🟧️ The (z, x) outline of a foundation about (cx, cz)."""
    return [[cz - FF / 2, cx - FF / 2], [cz + FF / 2, cx - FF / 2], [cz + FF / 2, cx + FF / 2], [cz - FF / 2, cx + FF / 2]]


def posts(k, n, outer, inner, rad=R):
    """🪵️ The banded posts of one bow from hand-chosen (y0, y1, part) bands."""
    b = BOWS[n]
    for end, bands in (("outer", outer), ("inner", inner)):
        z = b["z" + end[0]]
        for j, (y0, y1, key) in enumerate(bands):
            k.tube(f"bow-{n}-post-{end}-{j + 1}-{key}", f"bow-{n}-post-{end}", key, (b["x"], y0, z), (b["x"], y1, z), rad, faces=["+u"] if key == "rust" else None)


def spigots(k, n, rad=R):
    """🔩️ The galvanised spigots of one bow in their sleeves: joints of the structure."""
    b = BOWS[n]
    for end in ("outer", "inner"):
        z = b["z" + end[0]]
        k.tube(f"bow-{n}-spigot-{end}", f"bow-{n}-post-{end}", "galv", (b["x"], -SP, z), (b["x"], 0, z), rad, part="joint", faces=SPIGOT_FACES)


def rail_parts(n):
    """🧮️ Which end of the rail of a bow is the outer one: the bend at the low-z end and the bend at the high-z end with their part keys."""
    return ("red", "scuff") if n == "a" else ("scuff", "red")


def knee(k, n, keys, bent, step):
    """🦵️ The knee rail of one bow in equal colour bands, following its set when bent."""
    b = BOWS[n]
    z0, z1 = min(b["zo"], b["zi"]), max(b["zo"], b["zi"])
    m = len(keys)
    for j, key in enumerate(keys):
        a, c = z0 + (z1 - z0) * j / m, z0 + (z1 - z0) * (j + 1) / m
        i = f"bow-{n}-knee-{j + 1}-{key}"
        if bent and n == "a":
            cnt = max(1, round((c - a) / step))
            zs = [a + (c - a) * q / cnt for q in range(cnt + 1)]
            k.curve(i, f"bow-{n}-knee", key, [(b["x"] + knee_x(n, z), YK, z) for z in zs], [(knee_dx(n, z), 0, 1) for z in zs], RK)
        else:
            k.tube(i, f"bow-{n}-knee", key, (b["x"], YK, a), (b["x"], YK, c), RK)


def lug(k, n):
    """🔒️ The lock lug with its padlock at the foot of the edge post, on the side away from the path."""
    b = BOWS[n]
    bn = f"bow-{n}-post-outer"
    zc = b["zo"] + b["sg"] * (R + LUG_W / 2 - 0.005)
    lo = (b["x"] - LUG_V / 2, LUG_Y, zc - LUG_W / 2)
    hi = (b["x"] + LUG_V / 2, LUG_Y + LUG_U, zc + LUG_W / 2)
    k.solid(box(f"bow-{n}-lock-lug", bn, "scuff", lo, hi), "scuff")
    k.z += 0.01
    k.draw3(shape(f"bow-{n}-lock-lug", bn, "body", r(k.z, 3), True, TONE["scuff"], {"kind": "body", "of": [f"bow-{n}-lock-lug"]}, "scuff"))


def markers(k, n, joint_r, mass_r, welds, rail_r=None, knee_r=None):
    """🟣️ Weld joints and mass markers of one bow."""
    b = BOWS[n]
    for end in ("outer", "inner"):
        z = b["z" + end[0]]
        bn = f"bow-{n}-post-{end}"
        if welds:
            k.ball(f"j-bow-{n}-knee-{end}", bn, (b["x"], YK, z), joint_r, "joint")
            k.ball(f"j-bow-{n}-rail-{end}", f"bow-{n}-rail", (b["x"], YT, z), joint_r, "joint")
        else:
            k.ball(f"j-bow-{n}-knee-{end}", f"bow-{n}-knee", (b["x"], YK, z), joint_r, "joint")
        k.ball(f"mass-bow-{n}-post-{end}", bn, (b["x"], -SP + L_POST / 2, z), mass_r, "mass")
    zm = (b["zo"] + b["zi"]) / 2
    k.ball(f"mass-bow-{n}-rail", f"bow-{n}-rail", (b["x"], YC + RAIL_COM_V, zm), rail_r or mass_r, "mass")
    k.ball(f"mass-bow-{n}-knee", f"bow-{n}-knee", (b["x"] + knee_x(n, zm) * (1 if k.s <= 100 else 0), YK, zm), knee_r or mass_r, "mass")


def ground_drawings(k, hc, hg, sleeves, sleeve_bottom, merged=False):
    """🌍️ The foundations and the path sample in the three views, drawn for the scale: collars as squares on the path, sleeves as hidden outlines where the scale shows them."""
    e, f, p = k.e, k.f, k.p
    e.append(shape("path", "path", "body", 1.0, True, TONE["gravel"], g_rect(-PX, -PT, PX, 0), "gravel", **hg))
    f.append(shape("path", "path", "body", 1.0, True, TONE["gravel"], g_rect(-PZ, -PT, PZ, 0), "gravel", **hg))
    p.append(shape("path", "path", "body", 1.0, True, TONE["gravel"], g_poly([(q[1], q[0]) for q in path_outline()]), "gravel", **hg))
    for n, x in (("a", XA), ("b", XB)):
        e.append(shape(f"footing-{n}", "ground", "body", 1.2, True, TONE["conc"], g_rect(x - FF / 2, -FD, x + FF / 2, 0), "conc", **hc))
        if sleeves:
            e.append(shape(f"sleeve-{n}", "ground", "detail", 1.3, False, 0.35, g_rect(x - SLO / 2, sleeve_bottom, x + SLO / 2, 0), "conc"))
    if merged:
        f.append(shape("footing-inner-pair", "ground", "body", 1.2, True, TONE["conc"], g_rect(-ZI - FF / 2, -FD, ZI + FF / 2, 0), "conc", **hc))
    for i, x, z in FOOTS:
        if not (merged and i.endswith("inner")):
            f.append(shape(f"footing-{i}", "ground", "body", 1.2, True, TONE["conc"], g_rect(z - FF / 2, -FD, z + FF / 2, 0), "conc", **hc))
        p.append(shape(f"footing-{i}", "ground", "body", 1.2, True, TONE["conc"], g_rect(x - FF / 2, z - FF / 2, x + FF / 2, z + FF / 2), "conc", **hc))
        if sleeves:
            f.append(shape(f"sleeve-{i}", "ground", "detail", 1.3, False, 0.35, g_rect(z - SLO / 2, sleeve_bottom, z + SLO / 2, 0), "conc"))
            p.append(shape(f"sleeve-{i}", "ground", "detail", 1.3, False, 0.35, g_ell(x, z, SLO / 2, SLO / 2), "conc"))


def rut_drawings(k, n, levels):
    """👣️ The worn line in the three views: its long profile, its cross profile at bow A and its plan contours."""
    xs = [-1.5 + 3.0 * q / n for q in range(n + 1)]
    k.e.append(shape("worn-line-profile", "path", "texture", 1.1, False, 0.4, g_poly([(x, -rut(x, rut_centre(x))) for x in xs], False), "gravel"))
    zc = rut_centre(XA)
    zs = [zc - RUT_HW + 2 * RUT_HW * q / 12 for q in range(13)]
    k.f.append(shape("worn-line-section", "path", "texture", 1.1, False, 0.4, g_poly([(z, -rut(XA, z)) for z in zs], False), "gravel"))
    for lv in levels:
        off = RUT_HW * math.sqrt(1 - math.sqrt(lv / RUT_D))
        xr = [-1.2 + 2.4 * q / n for q in range(n + 1)]
        for sg, nm in ((1, "left"), (-1, "right")):
            k.p.append(shape(f"worn-line-{int(lv * 1000)}-{nm}", "path", "detail", 1.1, False, 0.4, g_poly([(x, rut_centre(x) + sg * off) for x in xr], False), "gravel"))


def scale50():
    """🔬️ 1:50, authored for 7.5 mm: every colour band, the bent knee rail, lock lugs, sleeves, spigots, collars and the dished worn line."""
    k = Scale(50)
    for i, x, z in FOOTS:
        ring = ngon(z, x, SLO / 2, 24)
        k.solid(extrude(f"footing-{i}", "conc", square(x, z), -SP, 0, [ring]), "conc", faces=S5)
        k.solid(box(f"footing-base-{i}", "ground", "conc", (x - FF / 2, -FD, z - FF / 2), (x + FF / 2, -SP, z + FF / 2)), "conc", faces=S6)
        k.solid(extrude(f"sleeve-{i}", "galv", ring, -SP, 0, [ngon(z, x, SLI / 2, 24)]), "conc", faces=S5)
    pv, pt_, _ = path_mesh(0.1)
    k.solid({"id": "path", "kind": "polyhedron", "bone": "path", "material": W["gravel"], "role": "body", "tone": TONE["gravel"], "vertices": [rv(p, 6) for p in pv], "triangles": pt_}, "gravel", faces=S5)
    for n in ("a", "b"):
        b = BOWS[n]
        zmin, zmax = min(b["zo"], b["zi"]), max(b["zo"], b["zi"])
        spigots(k, n)
        posts(k, n,
              [(0, 0.08, "rust"), (0.08, 0.32, "white"), (0.32, 0.57, "red"), (0.57, YT, "white")],
              [(0, 0.08, "rust"), (0.08, 0.32, "scuff"), (0.32, 0.57, "red"), (0.57, YT, "white")])
        ks, ke = rail_parts(n)
        k.curve(f"bow-{n}-bend-low-{ks}", f"bow-{n}-rail", ks, *bend_start(b["x"], zmin, YT, RB, 8), R)
        tops = ["white", "red", "white", "red", "white"]
        for j, key in enumerate(tops):
            a, c = zmin + RB + L_TOP * j / 5, zmin + RB + L_TOP * (j + 1) / 5
            k.tube(f"bow-{n}-top-{j + 1}-{key}", f"bow-{n}-rail", key, (b["x"], YC, a), (b["x"], YC, c), R)
        k.curve(f"bow-{n}-bend-high-{ke}", f"bow-{n}-rail", ke, *bend_end(b["x"], zmax, YT, RB, 8), R)
        knee(k, n, ["white", "red", "white"], True, 0.05)
        lug(k, n)
        markers(k, n, 0.035, 0.03, True, 0.02, 0.025)
    ground_drawings(k, {"hatch": "concrete-dots"}, {"hatch": "gravel-stipple"}, True, -SP)
    rut_drawings(k, 30, (0.008, 0.018))
    pi = "bow-b-post-inner"
    k.e.append(shape("pedal-scratches", pi, "texture", 5.0, False, 0.3, g_path([el(pi, [(XB - 0.02, 0.13), (XB + 0.015, 0.15)]), el(pi, [(XB - 0.025, 0.19), (XB + 0.02, 0.2)]), el(pi, [(XB - 0.015, 0.25), (XB + 0.025, 0.27)]), el(pi, [(XB - 0.02, 0.29), (XB + 0.01, 0.3)])]), "scuff"))
    k.e.append(shape("rust-runs", pi, "texture", 5.1, False, 0.25, g_path([el(pi, [(XB - 0.012, 0.08), (XB - 0.014, 0.03)]), el(pi, [(XB + 0.01, 0.08), (XB + 0.012, 0.045)])]), "rust"))
    k.f.append(shape("pedal-scratches", pi, "texture", 5.0, False, 0.3, g_path([[(ZI - 0.02, 0.12), (ZI + 0.02, 0.14)], [(ZI - 0.022, 0.17), (ZI + 0.015, 0.185)], [(ZI - 0.018, 0.22), (ZI + 0.022, 0.24)], [(ZI - 0.02, 0.27), (ZI + 0.018, 0.29)]]), "scuff"))
    k.f.append(shape("sticker-residue", "bow-b-rail", "texture", 5.2, True, 0.78, g_rect(0.62, YC - 0.022, 0.71, YC + 0.022), "white"))
    k.f.append(shape("sticker-residue-torn", "bow-b-rail", "texture", 5.3, False, 0.35, g_path([[(0.62, YC + 0.01), (0.65, YC - 0.005), (0.68, YC + 0.012), (0.71, YC - 0.008)]]), "white"))
    k.f.append(shape("padlock-shackle", "bow-b-post-outer", "texture", 5.4, False, 0.25, g_path([[(ZO + R + 0.01, LUG_Y), (ZO + R + 0.01, LUG_Y - 0.018), (ZO + R + 0.028, LUG_Y - 0.018), (ZO + R + 0.028, LUG_Y)]]), "scuff"))
    k.p.append(shape("sticker-residue", "bow-b-rail", "texture", 5.2, True, 0.78, g_rect(XB - 0.018, 0.62, XB + 0.018, 0.71), "white"))
    k.p.append(shape("handlebar-scratches", "bow-b-rail", "texture", 5.5, False, 0.3, g_path([[(XB - 0.02, ZI + 0.06), (XB + 0.02, ZI + 0.075)], [(XB - 0.022, ZI + 0.1), (XB + 0.018, ZI + 0.11)], [(XB - 0.018, ZI + 0.135), (XB + 0.022, ZI + 0.15)]]), "scuff"))
    for j, (x, z) in enumerate(((-0.35, 0.62), (0.12, -0.18), (0.5, -0.66), (-1.05, 0.3))):
        k.p.append(shape(f"chewing-gum-{j + 1}", "path", "texture", 1.15, True, 0.5, g_ell(x, z, 0.012, 0.012), "gravel"))
    return k


def scale100():
    """🔎️ 1:100, authored anew for 15 mm: the top rail in three bands, bends of four segments, the sleeves merged into the foundations, a coarser worn line."""
    k = Scale(100)
    for i, x, z in FOOTS:
        k.solid(extrude(f"footing-{i}", "conc", square(x, z), -SP, 0, [ngon(z, x, R, 16)]), "conc", faces=S5)
        k.solid(box(f"footing-base-{i}", "ground", "conc", (x - FF / 2, -FD, z - FF / 2), (x + FF / 2, -SP, z + FF / 2)), "conc", faces=S6)
    pv, pt_, _ = path_mesh(0.2)
    k.solid({"id": "path", "kind": "polyhedron", "bone": "path", "material": W["gravel"], "role": "body", "tone": TONE["gravel"], "vertices": [rv(p, 6) for p in pv], "triangles": pt_}, "gravel", faces=S5)
    for n in ("a", "b"):
        b = BOWS[n]
        zmin, zmax = min(b["zo"], b["zi"]), max(b["zo"], b["zi"])
        spigots(k, n)
        posts(k, n,
              [(0, 0.08, "rust"), (0.08, 0.32, "white"), (0.32, 0.57, "red"), (0.57, YT, "white")],
              [(0, 0.08, "rust"), (0.08, 0.32, "scuff"), (0.32, 0.57, "red"), (0.57, YT, "white")])
        ks, ke = rail_parts(n)
        k.curve(f"bow-{n}-bend-low-{ks}", f"bow-{n}-rail", ks, *bend_start(b["x"], zmin, YT, RB, 4), R)
        for j, key in enumerate(["white", "red", "white"]):
            a, c = zmin + RB + L_TOP * j / 3, zmin + RB + L_TOP * (j + 1) / 3
            k.tube(f"bow-{n}-top-{j + 1}-{key}", f"bow-{n}-rail", key, (b["x"], YC, a), (b["x"], YC, c), R)
        k.curve(f"bow-{n}-bend-high-{ke}", f"bow-{n}-rail", ke, *bend_end(b["x"], zmax, YT, RB, 4), R)
        knee(k, n, ["white", "red", "white"], True, 0.12)
        lug(k, n)
        markers(k, n, 0.035, 0.035, True, 0.028, 0.035)
    ground_drawings(k, {"hatch": "concrete-dots"}, {}, False, 0)
    rut_drawings(k, 16, (0.012,))
    return k


def scale200():
    """🔭️ 1:200, authored anew for 30 mm: each post in two or three bands, the whole top rail with its bends as one red tube, a straight knee rail, plain foundation blocks, a flat path sample."""
    k = Scale(200)
    for i, x, z in FOOTS:
        k.solid(box(f"footing-{i}", "ground", "conc", (x - FF / 2, -FD, z - FF / 2), (x + FF / 2, 0, z + FF / 2)), "conc", faces=S5)
    k.solid(extrude("path", "gravel", path_outline(), -PT, 0, [hole_rect(HOLES[1]), hole_rect(HOLES[2])]), "gravel", faces=S5)
    k.body[-1]["bone"] = "path"
    for n in ("a", "b"):
        b = BOWS[n]
        zmin, zmax = min(b["zo"], b["zi"]), max(b["zo"], b["zi"])
        spigots(k, n)
        posts(k, n, [(0, 0.08, "rust"), (0.08, YT, "white")], [(0, 0.08, "rust"), (0.08, 0.32, "scuff"), (0.32, YT, "white")])
        p0, t0 = bend_start(b["x"], zmin, YT, RB, 3)
        p1, t1 = bend_end(b["x"], zmax, YT, RB, 3)
        k.curve(f"bow-{n}-rail-red", f"bow-{n}-rail", "red", p0 + p1, t0 + t1, R)
        knee(k, n, ["white"], False, 1)
        markers(k, n, 0.04, 0.04, True)
    ground_drawings(k, {}, {}, False, 0)
    return k


def scale500():
    """🛰️ 1:500, authored anew for 75 mm: each bow as one widened white tube of 100 mm (0.2 mm on paper) drawn inside the true outline, with rust feet, the scuffed band of the free-end post and a widened red knee rail; foundations and a flat path sample."""
    k = Scale(500)
    for i, x, z in FOOTS:
        k.solid(box(f"footing-{i}", "ground", "conc", (x - FF / 2, -FD, z - FF / 2), (x + FF / 2, 0, z + FF / 2)), "conc", faces=S5)
    k.solid(extrude("path", "gravel", path_outline(), -PT, 0, [hole_rect(HOLES[1]), hole_rect(HOLES[2])]), "gravel", faces=S5)
    k.body[-1]["bone"] = "path"
    yc, yt = H - RW, H - RW - RB
    for n in ("a", "b"):
        b = BOWS[n]
        zo, zi = b["sg"] * (1.5 - RW), b["sg"] * RW
        zmin, zmax = min(zo, zi), max(zo, zi)
        x = b["x"]
        for end, z in (("outer", zo), ("inner", zi)):
            bn = f"bow-{n}-post-{end}"
            k.tube(f"bow-{n}-spigot-{end}", bn, "galv", (x, -SP, z), (x, 0, z), RW, bear=False, faces=SPIGOT_FACES)
            k.st.append({"id": f"st-bow-{n}-spigot-{end}", "of": f"bow-{n}-spigot-{end}", "member": bn, "part": "joint"})
            k.st.append({"id": f"st-bow-{n}-post-{end}", "kind": "loft", "bone": bn, "material": W["white"], "role": "body", "tone": TONE["white"], "sections": sections(bn, [(x, 0, z), (x, yt, z)], [(0, 1, 0)] * 2, R), "capStart": True, "capEnd": True, "slender": True, "member": bn, "part": "member"})
        k.tube(f"bow-{n}-scuffed-band", f"bow-{n}-post-inner", "scuff", (x, 0, zi), (x, 0.32, zi), RW, bear=False)
        y_lo, y_hi = (0, 0.32) if n == "a" else (0.32, 0)
        p0, t0 = bend_start(x, zmin, yt, RB, 3)
        p1, t1 = bend_end(x, zmax, yt, RB, 3)
        pts = [(x, y_lo, zmin)] + p0 + p1 + [(x, y_hi, zmax)]
        tans = [(0, 1, 0)] + t0 + t1 + [(0, -1, 0)]
        k.curve(f"bow-{n}-hoop", f"bow-{n}-rail", "white", pts, tans, RW, bear=False)
        k.st.append({"id": f"st-bow-{n}-rail", "kind": "loft", "bone": f"bow-{n}-rail", "material": W["white"], "role": "body", "tone": TONE["white"], "sections": sections(f"bow-{n}-rail", p0 + p1, t0 + t1, R), "capStart": True, "capEnd": True, "slender": True, "member": f"bow-{n}-rail", "part": "member"})
        k.tube(f"bow-{n}-knee", f"bow-{n}-knee", "red", (x, YK, zmin), (x, YK, zmax), RW, bear=False)
        k.st.append({"id": f"st-bow-{n}-knee", "kind": "loft", "bone": f"bow-{n}-knee", "material": W["white"], "role": "body", "tone": TONE["white"], "sections": sections(f"bow-{n}-knee", [(x, YK, zmin), (x, YK, zmax)], [(0, 0, 1)] * 2, RK), "capStart": True, "capEnd": True, "slender": True, "member": f"bow-{n}-knee", "part": "member"})
        for end, z in (("outer", zo), ("inner", zi)):
            k.ball(f"j-bow-{n}-knee-{end}", f"bow-{n}-knee", (x, YK, z), 0.045, "joint")
            k.ball(f"mass-bow-{n}-post-{end}", f"bow-{n}-post-{end}", (x, -SP + L_POST / 2, z), 0.045, "mass")
        k.ball(f"mass-bow-{n}-rail", f"bow-{n}-rail", (x, yc, (zo + zi) / 2), 0.045, "mass")
        k.ball(f"mass-bow-{n}-knee", f"bow-{n}-knee", (x, YK, (zo + zi) / 2), 0.045, "mass")
    ground_drawings(k, {}, {}, False, 0, True)
    return k


SCALES = {50: scale50(), 100: scale100(), 200: scale200(), 500: scale500()}

PERIM = math.pi * D
PERIM_K = math.pi * DK
CAP = math.pi * R * R
LUG_AREA = LUG_V * LUG_U + 2 * (LUG_W - 0.005) * LUG_U + 2 * (LUG_W - 0.005) * LUG_V
_, _, PATH_AREA = path_mesh(0.1)
AREA = {
    "white-coat": 2 * (PERIM * ((0.32 - 0.08) + 2 * (YT - 0.57) + 3 * L_TOP / 5) + PERIM_K * 2 * SPAN / 3),
    "red-bands": 2 * (PERIM * (2 * 0.25 + L_BEND + 2 * L_TOP / 5) + PERIM_K * SPAN / 3),
    "scuffed-zinc": 2 * (PERIM * (0.24 + L_BEND) + LUG_AREA),
    "rust-feet": 4 * PERIM * 0.08,
    "footings": 4 * (FF * FF - math.pi * SLI ** 2 / 4),
    "gravel-path": PATH_AREA,
}
OVERRIDE_AREA = {}
AREA.update(OVERRIDE_AREA)


def layer(i, en, de, kind, m, thick, k, rho, cp, ref="iso-10456-2007"):
    """🧶️ One region layer with its one-hour areal heat capacity rho*cp*min(d, sqrt(a*3600))."""
    a = k / (rho * cp)
    return {"id": i, "title": t(en, de), "kind": kind, "material": m, "thicknessM": thick, "resistanceM2KW": r(thick / k, 6), "heatCapacityJM2K": round(rho * cp * min(thick, math.sqrt(a * 3600))), "source": "literature", "reference": ref}


def region(i, en, de, m, area, lc, geom, svf, lay, src, ref, **kw):
    """🔥️ One passive region."""
    g = {"id": i, "title": t(en, de), "kind": "surface", "model": "passive", "material": m, "areaM2": r(area, 3)}
    g.update(kw)
    g.update({"characteristicLengthM": lc, "geometry": geom, "skyViewFactor": svf, "layers": [lay], "heatCapacityJM2K": lay["heatCapacityJM2K"], "source": src, "reference": ref})
    return g


def wall(i, key):
    """🧱️ The 2.5 mm tube wall as the one layer of a tube region."""
    return layer(i, "Tube wall 2.5 mm", "Rohrwand 2,5 mm", "metal", W[key], T, 50, RHO_S, 460)


THERMAL = {
    "environment": {"airTempC": 28, "meanRadiantTempC": 32, "skyTempC": 14, "groundTempC": 40, "relativeHumidity": 0.4, "windMS": 2.0, "windDirectionDeg": 225, "solarWM2": 820, "diffuseFraction": 0.15, "pressurePa": 101325},
    "referenceEnvironment": "summer-hot-sun",
    "passengers": [],
    "operating": [],
    "regions": [
        region("white-coat", "White powder-coated bands of the bows, chalked and soiled", "Weiß pulverbeschichtete Bänder der Bügel, kreidend und verschmutzt", W["white"], AREA["white-coat"], D, "cylinder", 0.5, wall("white-tube-wall", "white"), "authored-estimate", "berdahl-bretz-1997"),
        region("red-bands", "Faded red reflective bands of the bows", "Ausgeblichene rote Reflexbänder der Bügel", W["red"], AREA["red-bands"], D, "cylinder", 0.5, wall("red-tube-wall", "red"), "authored-estimate", "berdahl-bretz-1997"),
        region("scuffed-zinc", "Free-end bends and posts scuffed to the zinc, lock lugs", "Bis aufs Zink abgescheuerte Bögen und Pfosten am freien Ende, Schlosslaschen", W["scuff"], AREA["scuffed-zinc"], D, "cylinder", 0.5, wall("scuffed-tube-wall", "scuff"), "authored-estimate", "incropera-2018"),
        region("rust-feet", "Rusting post feet above the path (the spigots below are in the sleeves)", "Rostende Pfostenfüße über dem Weg (die Einsteckenden darunter stecken in den Hülsen)", W["rust"], AREA["rust-feet"], D, "cylinder", 0.35, wall("rusted-tube-wall", "rust"), "literature", "incropera-2018"),
        region("footings", "Exposed tops of the concrete foundation collars with the sleeve rims", "Freiliegende Oberseiten der Betonfundamentkragen mit den Hülsenrändern", W["conc"], AREA["footings"], FF, "horizontal-plate-up", 0.9, layer("foundation-concrete", "Concrete of the foundations", "Fundamentbeton", "masonry", W["conc"], FD, 2.0, RHO_C, 1000), "literature", "iso-10456-2007"),
        region("gravel-path", "Water-bound path surface with the worn line through the chicane", "Wassergebundene Wegedecke mit der Trittspur durch die Umlaufsperre", W["gravel"], AREA["gravel-path"], 3.0, "horizontal-plate-up", 0.95, layer("surfacing", "Water-bound surfacing 0.1 m", "Wassergebundene Decke 0,1 m", "masonry", W["gravel"], PT, 2.0, RHO_G, 1000), "literature", "oke-1987"),
    ],
    "emitters": [],
    "assumptions": [
        t("Passive surfaces only: absorbed sun, long-wave exchange with sky and ground, convection and heat capacity; the barrier draws no power (0 W) and has no emitters.", "Nur passive Flächen: absorbierte Sonne, Langwellenaustausch mit Himmel und Boden, Konvektion und Wärmekapazität; die Sperre nimmt keine Leistung auf (0 W) und hat keine Emitter."),
        t("Weathered surfaces differ from new ones: the chalked and soiled white powder coat absorbs about 0.35 of the sun instead of about 0.2 new, the faded red bands about 0.62 instead of about 0.7 (Berdahl and Bretz 1997); where handlebars, pedals and panniers scuffed the coat off the free-end bends and posts the dull zinc patina absorbs about 0.7 with an emissivity near 0.45 instead of 0.9, and the feet rust where strimmers and dogs took the coating (Incropera, oxidised steel 0.8).", "Verwitterte Flächen unterscheiden sich von neuen: die kreidende, verschmutzte weiße Pulverbeschichtung absorbiert etwa 0,35 der Sonne statt etwa 0,2 im Neuzustand, die ausgeblichenen roten Bänder etwa 0,62 statt etwa 0,7 (Berdahl und Bretz 1997); wo Lenker, Pedale und Packtaschen die Beschichtung an den Bögen und Pfosten der freien Enden abgescheuert haben, absorbiert die matte Zinkpatina etwa 0,7 bei einem Emissionsgrad um 0,45 statt 0,9, und die Füße rosten, wo Freischneider und Hunde die Beschichtung abgetragen haben (Incropera, oxidierter Stahl 0,8)."),
        t("The thermal story of a summer afternoon: the 2.5 mm tube walls (about 9 kJ/m2K) follow the sun within minutes, so the red bands and above all the scuffed zinc with its low emissivity get noticeably hotter to the hand than the white bands beside them, while the pale water-bound path stays cooler than asphalt and the foundations stay near ground temperature.", "Die thermische Geschichte eines Sommernachmittags: die 2,5 mm dünnen Rohrwände (etwa 9 kJ/m2K) folgen der Sonne binnen Minuten, sodass die roten Bänder und vor allem das abgescheuerte Zink mit seinem niedrigen Emissionsgrad für die Hand spürbar heißer werden als die weißen Bänder daneben, während die helle wassergebundene Decke kühler bleibt als Asphalt und die Fundamente nahe der Bodentemperatur bleiben."),
        t("areaM2 is the outer surface of each region's 1:50 solids: the tube bands by their jackets, the foundations and the path sample only by their tops (their faces against the surrounding ground are section faces), the sleeves by their rims. Sunlit fractions are scenario data of each pose.", "areaM2 ist die Außenfläche der 1:50-Körper jeder Region: die Rohrbänder mit ihren Mantelflächen, Fundamente und Wegausschnitt nur mit ihren Oberseiten (ihre Flächen gegen das umgebende Erdreich sind Schnittflächen), die Hülsen mit ihren Rändern. Besonnte Anteile sind Szenariodaten jeder Pose."),
    ],
}

TH_SERVICE = bind(rb(1.0, 0.5), rb(1.0, 0.5), rb(1.0, 0.45), rb(1.0, 0.3), rb(1.0, 0.65), rb(1.0, 0.8))
TH_REMOVED = bind(rb(0.97, 0.6, contact={"fraction": 0.03, "tempC": 27}), rb(0.97, 0.6, contact={"fraction": 0.03, "tempC": 27}), rb(0.97, 0.55, contact={"fraction": 0.03, "tempC": 27}), rb(1.0, 0.4), rb(1.0, 0.7), rb(1.0, 0.85))
SERVICE = ["sleeve-a-outer", "sleeve-a-inner", "sleeve-b-outer", "sleeve-b-inner"]
B_ONLY = ["sleeve-b-outer", "sleeve-b-inner"]
LIFT = 0.45
ASIDE = -1.8
ROCK_USE = -0.3
ROCK_LOAD = -r(PLAY_DEG + math.degrees(DEFL_RAIL / YC), 2)
CYCLIST_LOADS = [
    load("hand-on-rail", "occupant", "Cyclist steadying a hand on the top rail while threading the bike through", "Radfahrer stützt sich beim Durchfädeln des Rads mit einer Hand am Holm ab", "grip-b", 80, -150),
    load("pedal-strike", "live", "Pedal and pannier striking the free-end post", "Pedal und Packtasche schlagen an den Pfosten am freien Ende", "pedal-b", 200, 0),
]

POSES = [
    {"id": "in-service", "title": t("In service across the park path", "Im Einsatz quer über dem Parkweg"), "description": t("Both bows stand locked in their ground sleeves, 1.5 m apart and not overlapping, each closing one half of the 3 m water-bound path at the park entrance on a summer afternoon; the worn line snakes round the two free ends.", "Beide Bügel stehen abgeschlossen in ihren Bodenhülsen, 1,5 m auseinander und ohne Überlappung, jeder sperrt an einem Sommernachmittag eine Hälfte des 3 m breiten wassergebundenen Wegs am Parkeingang; die Trittspur schlängelt sich um die beiden freien Enden."),
     "bones": {}, "ground": "authored", "contacts": SERVICE, "thermal": TH_SERVICE, "loads": []},
    {"id": "maintenance", "title": t("Bow A removed for the depot vehicle", "Bügel A für das Bauhoffahrzeug ausgebaut"), "description": t("The depot crew has unlocked bow A, pulled its two spigots 0.4 m out of the sleeves and laid it flat on the verge beside the path, so the mowing tractor can drive straight through the right half; the open sleeves and the foundations stay in the ground, bow B stays locked.", "Der Bauhof hat Bügel A aufgeschlossen, seine zwei Einsteckenden 0,4 m aus den Hülsen gezogen und ihn flach auf das Bankett neben dem Weg gelegt, damit der Mähtraktor gerade durch die rechte Hälfte fahren kann; die offenen Hülsen und die Fundamente bleiben im Boden, Bügel B bleibt abgeschlossen."),
     "bones": {"bow-a-lift": {"dy": r(R), "dz": ASIDE}, "bow-a": {"angleDeg": 90}}, "ground": "authored", "contacts": ["rest-a-outer", "rest-a-inner"] + B_ONLY, "thermal": TH_REMOVED, "loads": []},
    {"id": "in-use", "title": t("Cyclist threading through", "Radfahrer fädelt sich durch"), "description": t("A cyclist walks the bike through the chicane, one hand on the top rail of bow B, a pedal and the pannier knocking against its free-end post: the bow rocks in its worn sleeves and the coat on that post is scuffed to the zinc.", "Ein Radfahrer schiebt das Rad durch die Umlaufsperre, eine Hand am Holm von Bügel B, ein Pedal und die Packtasche stoßen an dessen Pfosten am freien Ende: der Bügel wackelt in seinen ausgeschlagenen Hülsen und die Beschichtung an diesem Pfosten ist bis aufs Zink abgescheuert."),
     "bones": {"bow-b": {"angleDeg": ROCK_USE}}, "ground": "authored", "contacts": SERVICE, "thermal": TH_SERVICE, "loads": CYCLIST_LOADS},
    {"id": "rail-load", "title": t("Line load on the top rail", "Holmlast am Holm"), "description": t("People crowding at the entrance lean on bow B: the horizontal line load of 1.0 kN/m of DIN EN 1991-1-1/NA on its 1.5 m rail pushes the bow to the stop of its sleeve play and bends the two posts elastically.", "Am Eingang drängende Menschen lehnen sich an Bügel B: die horizontale Holmlast von 1,0 kN/m nach DIN EN 1991-1-1/NA auf seinem 1,5 m langen Holm drückt den Bügel an den Anschlag seines Hülsenspiels und biegt die zwei Pfosten elastisch."),
     "bones": {"bow-b": {"angleDeg": ROCK_LOAD}}, "ground": "authored", "contacts": SERVICE, "thermal": TH_SERVICE,
     "loads": [load("barrier-line-load", "imposed", "Horizontal line load 1.0 kN/m on the 1.5 m top rail (DIN EN 1991-1-1/NA)", "Horizontale Holmlast 1,0 kN/m auf dem 1,5 m langen Holm (DIN EN 1991-1-1/NA)", "rail-centre-b", RAIL_N, 0, src="literature", ref="din-en-1991-1-1-na-2010")]},
    {"id": "lifted", "key": True, "title": t("Bow A lifted out of its sleeves", "Bügel A aus den Hülsen gehoben"), "description": t("A depot worker holds bow A by the top rail, the spigots clear of the sleeves.", "Ein Bauhofmitarbeiter hält Bügel A am Holm, die Einsteckenden frei über den Hülsen."),
     "bones": {"bow-a-lift": {"dy": LIFT}}, "ground": "authored", "contacts": ["hands-a-outer", "hands-a-inner"] + B_ONLY, "thermal": TH_SERVICE, "loads": []},
    {"id": "carried", "key": True, "title": t("Bow A carried to the verge", "Bügel A zum Bankett getragen"), "description": t("The worker has carried bow A 1.8 m sideways off the path.", "Der Mitarbeiter hat Bügel A 1,8 m seitlich vom Weg getragen."),
     "bones": {"bow-a-lift": {"dy": LIFT, "dz": ASIDE}}, "ground": "authored", "contacts": ["hands-a-outer", "hands-a-inner"] + B_ONLY, "thermal": TH_SERVICE, "loads": []},
]

CLIPS = [
    {"id": "lift-out", "title": t("Removing bow A", "Bügel A ausbauen"), "description": t("The worker opens the padlock, lifts bow A straight out of its two sleeves, carries it sideways off the path and lays it flat on the verge.", "Der Mitarbeiter öffnet das Vorhängeschloss, hebt Bügel A senkrecht aus seinen zwei Hülsen, trägt ihn seitlich vom Weg und legt ihn flach auf das Bankett."),
     "durationS": 26, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 5, "pose": "in-service", "ease": "smooth"}, {"t": 9, "pose": "lifted", "ease": "smooth"}, {"t": 15, "pose": "carried", "ease": "smooth"},
              {"t": 18.5, "pose": "carried", "ease": "smooth", "bones": {"bow-a-lift": {"dy": 0.3, "dz": ASIDE}, "bow-a": {"angleDeg": 45}}},
              {"t": 22, "pose": "maintenance", "ease": "linear"}, {"t": 26, "pose": "maintenance", "ease": "linear"}],
     "contacts": [{"anchor": "sleeve-a-outer", "fromS": 0, "toS": 5.5}, {"anchor": "sleeve-a-inner", "fromS": 0, "toS": 5.5}, {"anchor": "sleeve-b-outer", "fromS": 0, "toS": 26}, {"anchor": "sleeve-b-inner", "fromS": 0, "toS": 26},
                  {"anchor": "hands-a-outer", "fromS": 5, "toS": 22}, {"anchor": "hands-a-inner", "fromS": 5, "toS": 22}, {"anchor": "rest-a-outer", "fromS": 21.5, "toS": 26}, {"anchor": "rest-a-inner", "fromS": 21.5, "toS": 26}],
     "phases": [{"id": "unlock", "fromS": 0, "toS": 5, "title": t("Padlock opened", "Vorhängeschloss geöffnet")}, {"id": "lift", "fromS": 5, "toS": 9, "title": t("Lift out of the sleeves", "Aus den Hülsen heben")}, {"id": "carry", "fromS": 9, "toS": 15, "title": t("Carry to the verge", "Zum Bankett tragen")}, {"id": "lay", "fromS": 15, "toS": 22, "title": t("Lay flat", "Flach ablegen")}, {"id": "lying", "fromS": 22, "toS": 26, "title": t("Lying on the verge", "Auf dem Bankett liegend")}],
     "events": [{"t": 5, "kind": "contact-on", "title": t("Worker takes the weight", "Mitarbeiter übernimmt das Gewicht"), "target": "hands-a-outer"}, {"t": 5.5, "kind": "contact-off", "title": t("Spigots leave the sleeves", "Einsteckenden verlassen die Hülsen"), "target": "sleeve-a-outer"}, {"t": 21.5, "kind": "contact-on", "title": t("Posts touch the verge", "Pfosten berühren das Bankett"), "target": "rest-a-outer"}],
     "tracks": []},
    {"id": "cyclist-passing", "title": t("Cyclist passing", "Radfahrer passiert"), "description": t("A cyclist threads the bike through the chicane: a hand comes down on the top rail of bow B, the pedal knocks the free-end post, the bow rocks in its worn sleeves, rattles back and comes to rest.", "Ein Radfahrer fädelt das Rad durch die Umlaufsperre: eine Hand greift an den Holm von Bügel B, das Pedal stößt an den Pfosten am freien Ende, der Bügel wackelt in seinen ausgeschlagenen Hülsen, klappert zurück und kommt zur Ruhe."),
     "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 1.2, "pose": "in-service", "ease": "smooth"}, {"t": 1.6, "pose": "in-use", "ease": "smooth"}, {"t": 2.4, "pose": "in-use", "ease": "smooth"},
              {"t": 2.7, "pose": "in-service", "ease": "smooth", "bones": {"bow-b": {"angleDeg": 0.15}}}, {"t": 3.0, "pose": "in-service", "ease": "smooth", "bones": {"bow-b": {"angleDeg": -0.06}}}, {"t": 3.4, "pose": "in-service", "ease": "smooth"}, {"t": 4, "pose": "in-service", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 4} for a in SERVICE],
     "phases": [{"id": "approach", "fromS": 0, "toS": 1.2, "title": t("Approach", "Annäherung")}, {"id": "squeeze", "fromS": 1.2, "toS": 2.4, "title": t("Squeezing past bow B", "Vorbeizwängen an Bügel B")}, {"id": "rattle", "fromS": 2.4, "toS": 4, "title": t("Bow rattles back", "Bügel klappert zurück")}],
     "events": [{"t": 1.2, "kind": "load-on", "title": t("Hand on the rail", "Hand am Holm"), "target": "hand-on-rail"}, {"t": 1.5, "kind": "load-on", "title": t("Pedal strikes the post", "Pedal trifft den Pfosten"), "target": "pedal-strike"}, {"t": 2.4, "kind": "load-off", "title": t("Cyclist is through", "Radfahrer ist durch"), "target": "hand-on-rail"}],
     "tracks": [{"target": "load:hand-on-rail", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 1.2, "v": 0}, {"t": 1.6, "v": 1}, {"t": 2.3, "v": 1}, {"t": 2.5, "v": 0}, {"t": 4, "v": 0}]},
                {"target": "load:pedal-strike", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 1.5, "v": 0}, {"t": 1.58, "v": 1}, {"t": 1.7, "v": 0}, {"t": 4, "v": 0}]}]},
    {"id": "rail-load-check", "title": t("Leaning crowd", "Andrängende Menge"), "description": t("The line load builds up on the top rail of bow B, is held and released; the bow goes to the stop of its sleeve play and comes back.", "Die Holmlast baut sich am Holm von Bügel B auf, wird gehalten und gelöst; der Bügel geht an den Anschlag seines Hülsenspiels und kommt zurück."),
     "durationS": 10, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 3, "pose": "rail-load", "ease": "smooth"}, {"t": 7, "pose": "rail-load", "ease": "smooth"}, {"t": 10, "pose": "in-service", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in SERVICE],
     "phases": [{"id": "build-up", "fromS": 0, "toS": 3, "title": t("Load builds up", "Last baut sich auf")}, {"id": "hold", "fromS": 3, "toS": 7, "title": t("Load held", "Last gehalten")}, {"id": "release", "fromS": 7, "toS": 10, "title": t("Released", "Gelöst")}],
     "events": [{"t": 3, "kind": "load-on", "title": t("1.0 kN/m reached", "1,0 kN/m erreicht"), "target": "barrier-line-load"}, {"t": 10, "kind": "load-off", "title": t("Rail released", "Holm entlastet"), "target": "barrier-line-load"}],
     "tracks": [{"target": "load:barrier-line-load", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 7, "v": 1}, {"t": 10, "v": 0}]}]},
]

STRUCTURE = {
    "gravityMS2": G,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        t(f"In service each bow ({M_BOW:.1f} kg) is clamped by its two 0.40 m spigots in galvanised ground sleeves 70 x 3.2 mm set in C20/25 point foundations 0.30 x 0.30 x 0.50 m (fixed supports at path level); the foundations ({M_FOOT:.0f} kg of concrete each) stay in the ground and are not part of the mass. The sleeves are worn: {1000 * (SLI - D):.1f} mm of play lets a bow rock {PLAY_DEG:.2f} degrees before it bears.", f"Im Einsatz ist jeder Bügel ({M_BOW:.1f} kg) mit seinen zwei 0,40 m langen Einsteckenden in verzinkten Bodenhülsen 70 x 3,2 mm in C20/25-Punktfundamenten 0,30 x 0,30 x 0,50 m eingespannt (feste Auflager auf Wegniveau); die Fundamente (je {M_FOOT:.0f} kg Beton) bleiben im Boden und gehören nicht zur Masse. Die Hülsen sind ausgeschlagen: {1000 * (SLI - D):.1f} mm Spiel lassen einen Bügel {PLAY_DEG:.2f} Grad wackeln, bevor er anliegt."),
        t(f"Line load: 1.0 kN/m (DIN EN 1991-1-1/NA, Table 6.12DE, public areas) on the 1.5 m rail is {RAIL_N:.0f} N at 0.97 m, shared by two cantilevering posts CHS 60.3 x 2.5 (W {I60 / R * 1e6:.2f} cm3): {SIGMA_RAIL / 1e6:.0f} MPa at the sleeve, below the 235 MPa yield of S235, with {1000 * DEFL_RAIL:.1f} mm elastic deflection at the rail on top of the sleeve play.", f"Holmlast: 1,0 kN/m (DIN EN 1991-1-1/NA, Tabelle 6.12DE, öffentliche Flächen) auf dem 1,5 m langen Holm sind {RAIL_N:.0f} N in 0,97 m Höhe, verteilt auf zwei auskragende Pfosten Rundrohr 60,3 x 2,5 (W {I60 / R * 1e6:.2f} cm3): {SIGMA_RAIL / 1e6:.0f} MPa an der Hülse, unter der Streckgrenze von 235 MPa des S235, mit {1000 * DEFL_RAIL:.1f} mm elastischer Durchbiegung am Holm zusätzlich zum Hülsenspiel."),
        t("In use a cyclist steadies about 150 N down and 80 N forward on the top rail and a pedal or pannier knocks the free-end post with about 200 N at 0.2 m: small loads, but repeated thousands of times they wore the sleeves and the coat. The 25 mm set of the knee rail of bow A is the mark of one harder hit by a loaded cargo bike. Maintenance: one worker lifts the bow by the top rail (two hands, pins) and lays it on the verge, where it rests on its two posts.", "Im Gebrauch stützt sich ein Radfahrer mit etwa 150 N nach unten und 80 N nach vorn am Holm ab, und ein Pedal oder eine Packtasche stößt mit etwa 200 N in 0,2 m Höhe an den Pfosten am freien Ende: kleine Lasten, die aber tausendfach wiederholt die Hülsen und die Beschichtung verschlissen haben. Die 25 mm bleibende Verformung des Knieholms von Bügel A ist die Spur eines härteren Stoßes durch ein beladenes Lastenrad. Wartung: ein Mitarbeiter hebt den Bügel am Holm (zwei Hände, Gelenke) und legt ihn auf das Bankett, wo er auf seinen zwei Pfosten liegt."),
        t(f"Members: posts and top rail CHS 60.3 x 2.5 ({A60 * 1e4:.2f} cm2, {I60 * 1e8:.1f} cm4), knee rail CHS 42.4 x 2.5 ({AK * 1e4:.2f} cm2, {IK * 1e8:.2f} cm4), S235, bent cold with a 150 mm centre-line radius and welded; masses are section times length times 7850 kg/m3: posts 2 x {M_POST:.2f} kg, rail with bends {M_RAIL:.2f} kg, knee rail {M_KNEE:.2f} kg, lock lug {M_LUG:.2f} kg.", f"Glieder: Pfosten und Holm Rundrohr 60,3 x 2,5 ({A60 * 1e4:.2f} cm2, {I60 * 1e8:.1f} cm4), Knieholm Rundrohr 42,4 x 2,5 ({AK * 1e4:.2f} cm2, {IK * 1e8:.2f} cm4), S235, kalt gebogen mit 150 mm Achsradius und geschweißt; Massen sind Querschnitt mal Länge mal 7850 kg/m3: Pfosten 2 x {M_POST:.2f} kg, Holm mit Bögen {M_RAIL:.2f} kg, Knieholm {M_KNEE:.2f} kg, Schlosslasche {M_LUG:.2f} kg."),
    ],
    "clinical": False,
}

OVERLAY = t("Every shape carries one region (white-coat, red-bands, scuffed-zinc, rust-feet, footings or gravel-path) and its material, so the thermal view paints the white and the red bands, the scuffed zinc, the rusting feet, the foundation collars and the path apart.", "Jede Form trägt eine Region (white-coat, red-bands, scuffed-zinc, rust-feet, footings oder gravel-path) und ihr Material, sodass die Thermalansicht die weißen und die roten Bänder, das abgescheuerte Zink, die rostenden Füße, die Fundamentkragen und den Weg getrennt einfärbt.")


def decisions(sil, ret, mer, omi, thin, hat, sty):
    """📝️ The eight decision texts of a representation."""
    return {"silhouette": sil, "retained": ret, "merged": mer, "omitted": omi, "thinElements": thin, "hatching": hat, "styles": sty, "overlays": OVERLAY}


HATCH = {
    50: [{"id": "concrete-dots", "title": t("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.1},
         {"id": "gravel-stipple", "title": t("Gravel stipple", "Kiespunktierung"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.1}],
    100: [{"id": "concrete-dots", "title": t("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.1}],
    200: [],
    500: [],
}
PENS = {50: {"body": 0.35, "detail": 0.25, "texture": 0.13, "glazing": 0.2, "ground": 0.7},
        100: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": 0.2, "ground": 0.5},
        200: {"body": 0.18, "detail": 0.13, "texture": 0.1, "glazing": 0.2, "ground": 0.35},
        500: {"body": 0.18, "detail": None, "texture": None, "glazing": 0.2, "ground": 0.25}}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

REP_DEC = {
    50: decisions(
        t("Barrier 64 x 30 mm in plan and 20 mm high on paper with its whole construction: in the front elevation the two bows side by side, each a 60 mm tube bent with 150 mm radius into a hoop 1.5 m long and 1.0 m high with a 42 mm knee rail, in the side elevation edge-on and 1.56 m apart, in the plan offset across the two halves of the 3 m path; spigots, sleeves and foundations below the path level.", "Sperre 64 x 30 mm im Grundriss und 20 mm hoch auf dem Papier mit ihrer ganzen Konstruktion: in der Vorderansicht die zwei Bügel nebeneinander, jeder ein 60-mm-Rohr, mit 150 mm Radius zu einem 1,5 m langen und 1,0 m hohen Bügel gebogen, mit 42-mm-Knieholm, in der Seitenansicht hochkant und 1,56 m auseinander, im Grundriss versetzt über die zwei Hälften des 3 m breiten Wegs; Einsteckenden, Hülsen und Fundamente unter dem Wegniveau."),
        t("Every colour band of the red-white coat at its true length, the bends scuffed to the zinc at the free ends, the rusting 80 mm feet, the knee rail of bow A with its 25 mm set, the lock lugs, the 70 mm sleeves, the 0.3 m foundation collars exposed in the worn surfacing and the 25 mm worn line as profile and contours.", "Jedes Farbband der rot-weißen Beschichtung in wahrer Länge, die bis aufs Zink abgescheuerten Bögen an den freien Enden, die rostenden 80-mm-Füße, der Knieholm von Bügel A mit seinen 25 mm bleibender Verformung, die Schlosslaschen, die 70-mm-Hülsen, die in der abgetretenen Decke freiliegenden 0,3-m-Fundamentkragen und die 25 mm tiefe Trittspur als Profil und Höhenlinien."),
        t("The two posts of a bow coincide in the side elevation; every tube is one bar or one bent loft that is drawn in its true outline in all three views.", "Die zwei Pfosten eines Bügels decken sich in der Seitenansicht; jedes Rohr ist ein Stab oder ein gebogener Loft, der in allen drei Ansichten in seinem wahren Umriss gezeichnet wird."),
        t("Weld seams, the padlock body behind its shackle, the bore of the tubes and the base course below the surfacing.", "Schweißnähte, der Schlosskörper hinter seinem Bügel, das Rohrinnere und die Tragschicht unter der Decke."),
        t("Sleeves are unfilled hidden outlines; pedal and handlebar scratches, rust runs, the torn sticker and the padlock shackle are texture strokes; chewing-gum spots are 0.5 mm dots.", "Hülsen sind ungefüllte verdeckte Umrisse; Pedal- und Lenkerkratzer, Rostläufer, der abgerissene Aufkleber und der Schlossbügel sind Texturstriche; Kaugummiflecken sind 0,5-mm-Punkte."),
        t("Concrete stipple every 0.8 mm, gravel stipple every 0.7 mm.", "Betonpunktierung alle 0,8 mm, Kiespunktierung alle 0,7 mm."),
        t("White coat 0.93, red bands 0.42, scuffed zinc 0.62, rust 0.3, galvanised spigots 0.55, concrete 0.7, water-bound surfacing 0.82.", "Weiße Beschichtung 0,93, rote Bänder 0,42, abgescheuertes Zink 0,62, Rost 0,3, verzinkte Einsteckenden 0,55, Beton 0,7, wassergebundene Decke 0,82.")),
    100: decisions(
        t("Barrier 32 x 15 mm in plan, 10 mm high: the two hoops with knee rails, their bends as four-segment arcs, foundations with the spigots in them, the path sample.", "Sperre 32 x 15 mm im Grundriss, 10 mm hoch: die zwei Bügel mit Knieholmen, ihre Bögen als viersegmentige Kreisbögen, Fundamente mit den Einsteckenden darin, der Wegausschnitt."),
        t("The red-white banding of posts and knee rail, the scuffed zinc at the free ends, the rust feet (0.8 mm), the 25 mm set of the knee rail of bow A (0.25 mm), the lock lugs, the worn line as one contour.", "Die rot-weiße Bänderung von Pfosten und Knieholm, das abgescheuerte Zink an den freien Enden, die Rostfüße (0,8 mm), die 25 mm Verformung des Knieholms von Bügel A (0,25 mm), die Schlosslaschen, die Trittspur als eine Höhenlinie."),
        t("The five bands of the top rail are merged into three of 0.38 m; the sleeve (3.2 mm wall) is merged into the foundation.", "Die fünf Bänder des Holms sind zu dreien von 0,38 m zusammengefasst; die Hülse (3,2 mm Wand) ist im Fundament aufgegangen."),
        t("Scratches, stickers, chewing gum, the padlock shackle, the sleeve outlines and the gravel stipple.", "Kratzer, Aufkleber, Kaugummi, der Schlossbügel, die Hülsenumrisse und die Kiespunktierung."),
        t("The 42 mm knee rail is a filled bar of 0.42 mm; the worn line is a detail stroke.", "Der 42-mm-Knieholm ist ein gefüllter Stab von 0,42 mm; die Trittspur ist ein Detailstrich."),
        t("Concrete stipple every 0.7 mm.", "Betonpunktierung alle 0,7 mm."),
        t("Tones as at 1:50.", "Töne wie bei 1:50.")),
    200: decisions(
        t("Barrier 16 x 7.5 mm in plan, 5 mm high: two hoops of 0.3 mm tube with straight knee rails on foundation blocks and a flat path sample.", "Sperre 16 x 7,5 mm im Grundriss, 5 mm hoch: zwei Bügel aus 0,3-mm-Rohr mit geraden Knieholmen auf Fundamentblöcken und ebenem Wegausschnitt."),
        t("The red-white reading as white posts under a red top rail, the scuffed band of the free-end posts, the rust feet (0.4 mm).", "Die rot-weiße Lesart als weiße Pfosten unter rotem Holm, das abgescheuerte Band der Pfosten am freien Ende, die Rostfüße (0,4 mm)."),
        t("The bands of each post are merged into one white length, the top rail with both bends into one red tube, the knee rail into one white bar; its 25 mm set and the 25 mm worn line are below the 30 mm feature and generalised away.", "Die Bänder jedes Pfostens sind zu einer weißen Länge zusammengefasst, der Holm mit beiden Bögen zu einem roten Rohr, der Knieholm zu einem weißen Stab; seine 25 mm Verformung und die 25 mm tiefe Trittspur liegen unter dem 30-mm-Merkmal und sind weggeneralisiert."),
        t("Lock lugs, sleeves, all texture.", "Schlosslaschen, Hülsen, jede Textur."),
        t("The knee rail is a filled bar of 0.21 mm, just above the 0.2 mm printable feature.", "Der Knieholm ist ein gefüllter Stab von 0,21 mm, knapp über dem druckbaren Merkmal von 0,2 mm."),
        t("No hatches.", "Keine Schraffuren."),
        t("Tones as at 1:50.", "Töne wie bei 1:50.")),
    500: decisions(
        t("Barrier 6.4 x 3 mm in plan, 2 mm high: each bow one clean hoop, the two offset across the path sample.", "Sperre 6,4 x 3 mm im Grundriss, 2 mm hoch: jeder Bügel ein klarer Bogen, die zwei versetzt über dem Wegausschnitt."),
        t("The characteristic offset of the two hoops, their rounded corners, the knee rail, the dark feet and the foundation collars.", "Der kennzeichnende Versatz der zwei Bügel, ihre runden Ecken, der Knieholm, die dunklen Füße und die Fundamentkragen."),
        t("Each bow is one white hoop with a red knee rail, rust feet and the scuffed band of the free-end post; all colour bands are merged into that reading.", "Jeder Bügel ist ein weißer Bogen mit rotem Knieholm, Rostfüßen und dem abgescheuerten Band des Pfostens am freien Ende; alle Farbbänder sind in dieser Lesart aufgegangen."),
        t("Lock lugs, sleeves, the set of the knee rail, the worn line, all texture.", "Schlosslaschen, Hülsen, die Verformung des Knieholms, die Trittspur, jede Textur."),
        t("Widening: the 60 mm tubes and the 42 mm knee rail are drawn as filled bars of 120 mm (0.24 mm on paper, so that with the 0.18 mm pen they still print at 1:1000, the end of the band), placed inside the true outline so that the hoop keeps its 1.5 x 1.0 m; the 80 mm rust feet are below the feature and omitted, and the two middle foundations, which overlap by 0.24 m in the front elevation, are drawn there as one block.", "Verbreiterung: die 60-mm-Rohre und der 42-mm-Knieholm sind als gefüllte Stäbe von 120 mm gezeichnet (0,24 mm auf dem Papier, sodass sie mit dem 0,18-mm-Stift auch bei 1:1000, dem Ende des Bandes, noch drucken), innerhalb des wahren Umrisses, sodass der Bügel seine 1,5 x 1,0 m behält; die 80-mm-Rostfüße liegen unter dem Merkmal und entfallen, und die zwei mittleren Fundamente, die sich in der Vorderansicht um 0,24 m überdecken, sind dort als ein Block gezeichnet."),
        t("No hatches.", "Keine Schraffuren."),
        t("Tones as at 1:50.", "Töne wie bei 1:50.")),
}

VOL_DEC = {
    50: [t("Body, authored for 7.5 mm: each bow as round lofts of the true 60.3 mm tube, cut where the colour changes: posts in four bands (rust foot, white, red, white; at the free end the lower band scuffed to the zinc), bends of eight segments on a 150 mm centre-line radius (red at the path edge, scuffed at the free end), the top rail in five red-white bands of 0.23 m, the 42.4 mm knee rail in three bands, on bow A following its 25 mm set; lock lugs 50 x 60 x 40 mm; spigots 0.40 m in hollow sleeves 70 x 3.2 mm standing on the bottom of their holes in the 0.30 x 0.30 x 0.50 m foundations; the path sample as a height field of about 0.1 m stations with the 25 mm worn line dished in and the four collars cut out.", "Körper, für 7,5 mm gebaut: jeder Bügel aus runden Lofts des wahren 60,3-mm-Rohrs, geteilt, wo die Farbe wechselt: Pfosten in vier Bändern (Rostfuß, weiß, rot, weiß; am freien Ende das untere Band bis aufs Zink abgescheuert), Bögen aus acht Segmenten mit 150 mm Achsradius (rot am Wegrand, abgescheuert am freien Ende), der Holm in fünf rot-weißen Bändern von 0,23 m, der 42,4-mm-Knieholm in drei Bändern, an Bügel A seiner 25 mm Verformung folgend; Schlosslaschen 50 x 60 x 40 mm; Einsteckenden 0,40 m in hohlen Hülsen 70 x 3,2 mm, auf dem Grund ihrer Löcher in den Fundamenten 0,30 x 0,30 x 0,50 m stehend; der Wegausschnitt als Höhenfeld mit etwa 0,1 m Stationen, die 25 mm tiefe Trittspur eingemuldet und die vier Kragen ausgeschnitten."),
         t("Thermal: six passive regions as the surfaces of their body solids; the faces of foundations, sleeves and path sample against the surrounding ground and the faces of the spigots inside their sleeves are section faces (the spigots are built in while the barrier stands); the top cap of each rust foot is a cut through the continuing tube. Structure: the tube lofts are the members of their post, rail and knee bones, the spigots the joints by which a bow is clamped in its sleeves, welds at the knee rail and at the bend tangents are joints, masses sit at the centres; the supports are the pose contacts (sleeves in service, hands while lifting, the verge when laid down).", "Thermik: sechs passive Regionen als Oberflächen ihrer Körper; die Flächen von Fundamenten, Hülsen und Wegausschnitt gegen das umgebende Erdreich und die Flächen der Einsteckenden in ihren Hülsen sind Schnittflächen (die Einsteckenden sind eingebaut, solange die Sperre steht); die obere Kappe jedes Rostfußes ist ein Schnitt durch das weiterlaufende Rohr. Tragwerk: die Rohr-Lofts sind die Glieder ihrer Pfosten-, Holm- und Knieholmknochen, die Einsteckenden die Gelenke, mit denen ein Bügel in seinen Hülsen eingespannt ist, Schweißstellen am Knieholm und an den Bogenansätzen sind Gelenke, Massen sitzen in den Schwerpunkten; die Auflager sind die Posenkontakte (Hülsen im Einsatz, Hände beim Heben, das Bankett beim Ablegen).")],
    100: [t("Body, authored anew for 15 mm: the top rail in three bands of 0.38 m, the bends as four-segment arcs, the knee rail of bow A with its 25 mm set in coarser stations, the sleeves (3.2 mm wall) merged into foundations with a 60 mm hole for the spigot, the path height field with about 0.2 m stations.", "Körper, neu für 15 mm gebaut: der Holm in drei Bändern von 0,38 m, die Bögen als viersegmentige Kreisbögen, der Knieholm von Bügel A mit seinen 25 mm Verformung in gröberen Stationen, die Hülsen (3,2 mm Wand) in Fundamenten mit 60-mm-Loch für das Einsteckende aufgegangen, das Weg-Höhenfeld mit etwa 0,2 m Stationen."),
          t("Thermal and structure as at 1:50 on the solids of this scale, mass markers resized.", "Thermik und Tragwerk wie bei 1:50 auf den Körpern dieses Maßstabs, Massenmarker angepasst.")],
    200: [t("Body, authored anew for 30 mm: each post as a rust foot and one white length (the free-end post with its scuffed band), the top rail with both bends as one red loft of three-segment arcs, a straight white knee rail (the 25 mm set is below the feature), plain foundation blocks with the spigots in them, the path sample as a flat slab (the 25 mm worn line is below the feature); no lock lugs.", "Körper, neu für 30 mm gebaut: jeder Pfosten als Rostfuß und eine weiße Länge (der Pfosten am freien Ende mit seinem abgescheuerten Band), der Holm mit beiden Bögen als ein roter Loft mit dreisegmentigen Kreisbögen, ein gerader weißer Knieholm (die 25 mm Verformung liegen unter dem Merkmal), einfache Fundamentblöcke mit den Einsteckenden darin, der Wegausschnitt als ebene Platte (die 25 mm tiefe Trittspur liegt unter dem Merkmal); keine Schlosslaschen."),
          t("Thermal: one surface per solid (only the total area is compared at this scale); structure as at 1:50 with 80 mm joints.", "Thermik: eine Fläche je Körper (bei diesem Maßstab wird nur die Gesamtfläche verglichen); Tragwerk wie bei 1:50 mit 80-mm-Gelenken.")],
    500: [t("Body, authored anew for 75 mm and widened: each bow is one white hoop of 120 mm tube (0.24 mm on paper instead of the true 60.3 mm), its centre line moved 30 mm inwards so that the outline stays 1.5 x 1.0 m, with the scuffed band of the free-end post (the 80 mm rust feet are below the feature and omitted), a red knee rail widened from 42.4 to 120 mm and widened spigots in plain foundation blocks; flat path sample. The model is minimal for this scale.", "Körper, neu für 75 mm gebaut und verbreitert: jeder Bügel ist ein weißer Bogen aus 120-mm-Rohr (0,24 mm auf dem Papier statt der wahren 60,3 mm), seine Achse 30 mm nach innen gerückt, damit der Umriss 1,5 x 1,0 m bleibt, mit dem abgescheuerten Band des Pfostens am freien Ende (die 80-mm-Rostfüße liegen unter dem Merkmal und entfallen), einem von 42,4 auf 120 mm verbreiterten roten Knieholm und verbreiterten Einsteckenden in einfachen Fundamentblöcken; ebener Wegausschnitt. Das Modell ist für diesen Maßstab minimal."),
          t("Thermal: one surface per solid (only the total area is compared at this scale). Structure is its own load path, not the widened body: posts, rail with bends and knee rail as slender members at their true sections 60.3 and 42.4 mm inside the widened tubes, the spigots as joints, knee-rail welds and mass markers.", "Thermik: eine Fläche je Körper (bei diesem Maßstab wird nur die Gesamtfläche verglichen). Das Tragwerk ist sein eigener Lastpfad, nicht der verbreiterte Körper: Pfosten, Holm mit Bögen und Knieholm als schlanke Glieder in ihren wahren Querschnitten 60,3 und 42,4 mm innerhalb der verbreiterten Rohre, die Einsteckenden als Gelenke, Knieholm-Schweißstellen und Massenmarker.")],
}


def representation(s, k):
    """🖨️ The authored representation of one scale."""
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGE[s][0], "maxDenominator": RANGE[s][1]}, "pens": PENS[s], "hatches": HATCH[s],
            "geometry": {"elevation": k.e, "front": k.f, "plan": k.p}, "decisions": REP_DEC[s]}


TAG_TITLES = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
NEW_TAGS = {"boundary": t("boundary", "Einfriedung"), "chicane-barrier": t("chicane barrier", "Umlaufsperre"), "removable": t("removable", "herausnehmbar"), "red-white": t("red and white", "rot-weiß"), "water-bound-path": t("water-bound path", "wassergebundener Weg"), "entrance": t("entrance", "Eingang")}
TAG_IDS = ["used", "park", "public-space", "boundary", "cycling", "accessibility", "barrier", "chicane-barrier", "entrance", "street-furniture", "steel", "tube", "galvanised", "powder-coated", "red-white", "ground-sleeve", "removable", "path", "water-bound-path", "weathered"]
TAGS = [{"id": i, "title": TAG_TITLES[i] if i in TAG_TITLES else NEW_TAGS[i]} for i in TAG_IDS]

SUMMARY = t(
    f"An offset entrance barrier (Umlaufsperre) of the municipal catalogue type across a 3 m water-bound park path: two removable bows of 60.3 mm steel tube, each 1.5 m long and 1.0 m high with a 42.4 mm knee rail, white powder-coated with red reflective bands, standing 1.5 m apart without overlap in ground sleeves in concrete point foundations, {M_BOW:.1f} kg each. Years of bicycles, prams and trailers squeezing through scuffed the coat to the zinc at the two free ends, rusted the feet, wore the sleeves loose, bent one knee rail 25 mm and trod a 25 mm line into the surfacing that snakes round the bows and bares the foundation collars; the depot unlocks one bow and lays it on the verge to let its vehicles through.",
    f"Eine Umlaufsperre vom Typ der kommunalen Kataloge quer über einem 3 m breiten wassergebundenen Parkweg: zwei herausnehmbare Bügel aus 60,3-mm-Stahlrohr, jeder 1,5 m lang und 1,0 m hoch mit 42,4-mm-Knieholm, weiß pulverbeschichtet mit roten Reflexbändern, 1,5 m auseinander und ohne Überlappung in Bodenhülsen in Betonpunktfundamenten stehend, je {M_BOW:.1f} kg. Jahre sich durchzwängender Fahrräder, Kinderwagen und Anhänger haben die Beschichtung an den zwei freien Enden bis aufs Zink abgescheuert, die Füße rosten lassen, die Hülsen ausgeschlagen, einen Knieholm um 25 mm verbogen und eine 25 mm tiefe Spur in die Decke getreten, die sich um die Bügel schlängelt und die Fundamentkragen freilegt; der Bauhof schließt einen Bügel auf und legt ihn auf das Bankett, um seine Fahrzeuge durchzulassen.")

PROVENANCE = {
    "author": "Semio staffage content (used and reclaimed completion)",
    "method": "handcrafted",
    "created": "2026-12-23",
    "references": [{"id": i, "citation": c} for i, c in REFS],
    "notes": t(
        f"Catalogue type of German municipal offset barriers (no brand): two bows of CHS 60.3 x 2.5 S235, 1.50 m long over all and 1.00 m above the path, bent with a 150 mm centre-line radius, knee rail CHS 42.4 x 2.5 at 0.50 m, hot-dip galvanised and white powder-coated with red reflective bands, spigots 0.40 m in ground sleeves 70 x 3.2 mm in C20/25 foundations 0.30 x 0.30 x 0.50 m, locked with a padlock at a lug of the edge post. Layout after ERA 2010 and DIN 18040-3: 1.50 m clear between the bows (1.56 m on centres), no overlap, each bow closing one 1.5 m half of the 3.0 m path. Masses section x length x 7850 kg/m3: posts 2 x {M_POST:.2f} kg, rail with bends {M_RAIL:.2f} kg, knee rail {M_KNEE:.2f} kg, lug {M_LUG:.2f} kg; bow {M_BOW:.2f} kg, both bows {M_TOTAL:.1f} kg; the foundations (4 x {M_FOOT:.0f} kg) and the path sample are not included. Traces of use: coat scuffed to the zinc on the free-end bends and the lower free-end posts, feet rusting over 80 mm, {1000 * (SLI - D):.1f} mm of sleeve play, the knee rail of bow A set 25 mm, a worn line 25 mm deep and 0.6 m wide round the free ends, the foundation collars exposed, stickers and chewing gum. An older installation: it has no detectable lower edge for long-cane users as DIN 18040-3 asks today. All numbers are literature or authored estimates; nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        f"Katalogtyp deutscher kommunaler Umlaufsperren (ohne Marke): zwei Bügel aus Rundrohr 60,3 x 2,5 S235, über alles 1,50 m lang und 1,00 m über dem Weg, mit 150 mm Achsradius gebogen, Knieholm Rundrohr 42,4 x 2,5 auf 0,50 m, feuerverzinkt und weiß pulverbeschichtet mit roten Reflexbändern, Einsteckenden 0,40 m in Bodenhülsen 70 x 3,2 mm in C20/25-Fundamenten 0,30 x 0,30 x 0,50 m, mit Vorhängeschloss an einer Lasche des Randpfostens gesichert. Anordnung nach ERA 2010 und DIN 18040-3: 1,50 m lichter Abstand der Bügel (1,56 m Achsabstand), keine Überlappung, jeder Bügel sperrt eine 1,5-m-Hälfte des 3,0 m breiten Wegs. Massen Querschnitt x Länge x 7850 kg/m3: Pfosten 2 x {M_POST:.2f} kg, Holm mit Bögen {M_RAIL:.2f} kg, Knieholm {M_KNEE:.2f} kg, Lasche {M_LUG:.2f} kg; Bügel {M_BOW:.2f} kg, beide Bügel {M_TOTAL:.1f} kg; die Fundamente (4 x {M_FOOT:.0f} kg) und der Wegausschnitt sind nicht enthalten. Gebrauchsspuren: Beschichtung an den Bögen der freien Enden und den unteren Pfosten der freien Enden bis aufs Zink abgescheuert, Füße über 80 mm rostend, {1000 * (SLI - D):.1f} mm Hülsenspiel, der Knieholm von Bügel A um 25 mm verbogen, eine 25 mm tiefe und 0,6 m breite Trittspur um die freien Enden, die Fundamentkragen freigelegt, Aufkleber und Kaugummi. Eine ältere Anlage: ihr fehlt die tastbare Unterkante für Langstocknutzer, die DIN 18040-3 heute verlangt. Alle Zahlen sind Literaturwerte oder Schätzungen des Autors; nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}

ASSET = {
    "id": "used-pram-gate-barrier",
    "category": "components",
    "title": t("Used Park Entrance Barrier", "Gebrauchte Umlaufsperre"),
    "summary": SUMMARY,
    "tags": TAGS,
    "provenance": PROVENANCE,
    "dimensions": {"heightM": r(H + FD), "widthM": r(2 * PX), "depthM": r(2 * (ZO + FF / 2)), "massKg": r(M_TOTAL, 1)},
    "materials": MATERIALS,
    "rig": RIG,
    "anchors": ANCHORS,
    "representations": {str(s): representation(s, SCALES[s]) for s in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(s): {"status": "authored", "denominator": s, "body": SCALES[s].body, "thermal": SCALES[s].th, "structure": SCALES[s].st, "decisions": VOL_DEC[s]} for s in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "in-service", "defaultClip": "cyclist-passing", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

if __name__ == "__main__":
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as fh:
        json.dump(doc, fh, ensure_ascii=False, separators=(",", ":"))
        fh.write("\n")
    print(f"[DEBUG] A60 {A60 * 1e4:.3f} cm2 {A60 * RHO_S:.3f} kg/m I60 {I60 * 1e8:.2f} cm4 AK {AK * 1e4:.3f} cm2 {AK * RHO_S:.3f} kg/m IK {IK * 1e8:.2f} cm4")
    print(f"[DEBUG] masses post {M_POST:.3f} rail {M_RAIL:.3f} knee {M_KNEE:.3f} lug {M_LUG:.3f} bow {M_BOW:.3f} total {M_TOTAL:.3f} footing {M_FOOT:.1f}")
    print(f"[DEBUG] play {PLAY_DEG:.3f} deg sigma {SIGMA_RAIL / 1e6:.1f} MPa defl {DEFL_RAIL * 1000:.2f} mm rock-load {ROCK_LOAD} rail com v {RAIL_COM_V:.4f}")
    for kk, v in AREA.items():
        print(f"[DEBUG] area {kk}: {v:.4f}")
    for s, k in SCALES.items():
        print(f"[DEBUG] 1:{s} body {len(k.body)} thermal {len(k.th)} structure {len(k.st)} 2D {len(k.e)}/{len(k.f)}/{len(k.p)}")
    print(f"[DEBUG] dims {ASSET['dimensions']}")
