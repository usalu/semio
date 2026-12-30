#!/usr/bin/env python3
"""⛓️ Authors the staffage asset `used-chain-post-fence`: four cast-iron chain posts 0.90 m high at 1.70 m centres with three sagging DIN 763 link chains along a lawn edge.

Every number is hand-chosen here once; the chain curves are the equilibrium of the modelled links between the modelled eyes.
Run: python3 author-used-chain-post-fence.py  (writes 🔣️.json next to this file).

See ../../brief.md and the staffage README (🎓️teaching/🏛️architecture/🧍️staffage/README.md).
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
PI = math.pi
SLUG = "used-chain-post-fence"
TAG_TITLES = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text."""
    return {"en": en, "de": de}


def r6(x):
    """✂️ Rounds to micrometres."""
    return round(x + 0.0, 6)


def pts(seq):
    """📍️ Rounds a point list."""
    return [[r6(a), r6(b)] for a, b in seq]


GROUND_U = 0.50
POST_LEN = 1.40
POST_X = [-2.55, -0.85, 0.85, 2.55]
LEAN = [0.0, 2.0, 0.0, 3.5]
EYE_H = 0.70
EYE_U = GROUND_U + EYE_H
EYE_C = 0.063
EYE_R = 0.021
EYE_BAR = 0.006
PIVOT_V = EYE_C + EYE_R
FOOT_W = 0.30
WIRE_R = 0.005
LINK_PITCH = 0.065
LINK_HALF = 0.014
LINK_SEAM = 0.0004
LINKS = 25
LINK_KG = (2 * 0.047 + 2 * PI * LINK_HALF) * PI * WIRE_R ** 2 * 7850
G = 9.80665
CHILD_N = 25 * G
SCALES = ["50", "100", "200", "500"]
FEATURE = {"50": 0.0075, "100": 0.015, "200": 0.03, "500": 0.075}
CHAIN_R = {"100": 0.015, "200": 0.019, "500": 0.0375}
CHAIN_LIFT = {"100": 0.0, "200": 0.0, "500": 0.0185}
SPAN_MATERIAL = ["chain-old", "chain-galv", "chain-old"]
SPAN_REGION = ["chain-old", "chain-galv", "chain-old"]
SPAN_TONE = [0.3, 0.6, 0.3]
DENS = {"cast-iron": 7200, "chain-old": 7850, "chain-galv": 7850, "concrete": 2300}

MATERIALS = [
    {"id": "cast-iron", "title": T("Grey cast iron EN-GJL-200, black-green alkyd paint flaking over rust", "Grauguss EN-GJL-200, schwarzgrüner Alkydlack, über Rost abblätternd"), "emissivity": 0.9, "solarAbsorptivity": 0.86, "densityKgM3": 7200, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 100e9, "strengthPa": 200e6, "source": "literature", "reference": "en-1561"},
    {"id": "chain-old", "title": T("Round steel link chain, old black paint worn to brown rust", "Rundstahlkette, alter schwarzer Anstrich bis auf braunen Rost abgegriffen"), "emissivity": 0.85, "solarAbsorptivity": 0.82, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 360e6, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "chain-galv", "title": T("Round steel link chain, hot-dip galvanised replacement with dull zinc patina", "Rundstahlkette, feuerverzinkter Ersatz mit stumpfer Zinkpatina"), "emissivity": 0.45, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 360e6, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "concrete", "title": T("Site-mixed footing concrete C20/25, earth-damp, mossy at the top", "Fundamentbeton C20/25, erdfeucht eingebracht, oben bemoost"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": 2300, "conductivityWmK": 1.65, "specificHeatJKgK": 1000, "elasticModulusPa": 30e9, "strengthPa": 20e6, "source": "literature", "reference": "iso-10456-2007"},
]

ROOT = [(-0.35, 0.0), (-0.35, 0.050), (-0.33, 0.050), (-0.33, 0.035), (0.0, 0.035), (0.0, 0.0)]
PLINTH_OUT = [(0.0, 0.075), (0.025, 0.075), (0.025, 0.066), (0.105, 0.066), (0.108, 0.070), (0.117, 0.070), (0.120, 0.064), (0.135, 0.052), (0.150, 0.046), (0.160, 0.044)]
PLINTH_IN = [(0.160, 0.034), (0.150, 0.034), (0.105, 0.055), (0.0, 0.055)]
SHAFT_OUT = [(0.160, 0.042), (0.620, 0.034)]
SHAFT_IN = [(0.620, 0.025), (0.160, 0.033)]
COLLAR_OUT = [(0.620, 0.040), (0.625, 0.046), (0.635, 0.046), (0.640, 0.040), (0.760, 0.040), (0.765, 0.034), (0.775, 0.029), (0.790, 0.028)]
BALL_C, BALL_R = 0.842, 0.050
FINIAL_OUT = [(0.790, 0.028), (0.8006, 0.028)] + [(BALL_C + BALL_R * math.sin(math.radians(t)), BALL_R * math.cos(math.radians(t))) for t in (-45, -30, -15, 0, 15, 30, 45, 60, 75)] + [(0.893, 0.012), (0.900, 0.009)]
STUB_OUT = [(0.790, 0.028), (0.800, 0.028), (0.807, 0.021), (0.802, 0.012)]
STUB_TIP = 0.806
BROKEN = [True, False, False, False]

ROOT_100 = [(-0.35, 0.0), (-0.35, 0.035), (0.0, 0.035), (0.0, 0.0)]
PLINTH_100 = [(0.0, 0.075), (0.025, 0.075), (0.025, 0.066), (0.120, 0.066), (0.160, 0.044)]
SHAFT_100 = [(0.160, 0.042), (0.620, 0.034)]
HEAD_100 = [(0.620, 0.046), (0.640, 0.046), (0.640, 0.040), (0.760, 0.040), (0.790, 0.028), (0.800, 0.028), (0.811, 0.0368), (0.848, 0.052), (0.885, 0.0368), (0.900, 0.0)]
HEAD_100_BROKEN = [(0.620, 0.046), (0.640, 0.046), (0.640, 0.040), (0.760, 0.040), (0.790, 0.028), (0.805, 0.028)]
EYE_BAR_100 = 0.0075
POST_200 = [(-0.35, 0.035), (0.0, 0.035), (0.0, 0.072), (0.130, 0.072), (0.160, 0.042), (0.760, 0.038), (0.790, 0.030), (0.795, 0.030), (0.812, 0.050), (0.880, 0.050), (0.900, 0.025)]
POST_200_BROKEN = [(-0.35, 0.035), (0.0, 0.035), (0.0, 0.072), (0.130, 0.072), (0.160, 0.042), (0.760, 0.038), (0.790, 0.030), (0.805, 0.030)]
LUG_200 = (0.038, 0.060, 0.030)
POST_500 = [(-0.35, 0.0375), (0.0, 0.0375), (0.0, 0.075), (0.130, 0.075), (0.130, 0.050), (0.780, 0.050), (0.780, 0.060), (0.900, 0.060)]
POST_500_BROKEN = [(-0.35, 0.0375), (0.0, 0.0375), (0.0, 0.075), (0.130, 0.075), (0.130, 0.050), (0.805, 0.050)]


def up(profile):
    """⬆️ Shifts a profile given in heights above ground to bone coordinates."""
    return [(h + GROUND_U, r) for h, r in profile]


def area_centroid(poly):
    """📐️ Signed area and centroid of a polygon."""
    a = cx = cy = 0.0
    n = len(poly)
    for i in range(n):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % n]
        c = x0 * y1 - x1 * y0
        a += c
        cx += (x0 + x1) * c
        cy += (y0 + y1) * c
    a /= 2
    return a, cx / (6 * a), cy / (6 * a)


def revolve_volume(poly):
    """🌀️ Volume and axial centroid of a closed (axial, radial) polygon revolved about the axis (Pappus)."""
    a, ca, cr = area_centroid(poly)
    return abs(a) * cr * 2 * PI, ca


def revolve_area(line):
    """🎨️ Surface of an (axial, radial) polyline revolved about the axis."""
    return sum(PI * (r0 + r1) * math.hypot(u1 - u0, r1 - r0) for (u0, r0), (u1, r1) in zip(line, line[1:]))


def solid_of(outline):
    """🧱️ The closed polygon of a solid of revolution from its outer edge."""
    return [(outline[0][0], 0.0)] + list(outline) + [(outline[-1][0], 0.0)]


def shell_of(outer, inner):
    """🥚️ The closed loop of a hollow casting from its outer and inner edges."""
    return list(outer) + list(inner)


def finial_outline(i):
    """🎱️ The outer edge of the finial of post i: the ball, or the broken stub."""
    return STUB_OUT if BROKEN[i] else FINIAL_OUT


def finial_tip(i):
    """📍️ The height of the last point on the axis of the finial."""
    return STUB_TIP if BROKEN[i] else 0.900


def post_frame(i):
    """🧭️ Origin and absolute angle of post i."""
    return (POST_X[i], -GROUND_U), 90.0 + LEAN[i]


def to_world(frame, u, v):
    """🌍️ A bone-local point in world coordinates."""
    (ox, oy), a = frame
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return ox + u * c - v * s, oy + u * s + v * c


def to_local(frame, x, y):
    """🏠️ A world point in bone-local coordinates."""
    (ox, oy), a = frame
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    dx, dy = x - ox, y - oy
    return dx * c + dy * s, -dx * s + dy * c


def segment_links():
    """🔗️ Per chain segment the number of links, the inner start of its first link and its length."""
    out = []
    n = 0
    while n < LINKS:
        k = min(2, LINKS - n)
        start = -EYE_BAR if n == 0 else 0.0
        end = start + k * LINK_PITCH
        length = end - EYE_BAR if n + k == LINKS else end
        if n + k == LINKS and n == 0:
            raise ValueError("one segment")
        out.append((k, start, r6(length if n + k == LINKS else end)))
        n += k
    return out


SEGS = segment_links()
NSEG = len(SEGS)


def hang(d, load_joint=None, load=0.0):
    """🪢️ Absolute angles of the rigid chain segments hanging between two points d apart, with an optional point load at a joint, in units of one link weight."""
    dx, dy = d
    lengths = [s[2] for s in SEGS]
    weights = [float(s[0]) for s in SEGS]

    def angles(h, v):
        out = []
        cum = 0.0
        for j, w in enumerate(weights):
            extra = load if load_joint is not None and j >= load_joint else 0.0
            out.append(math.atan2(cum + w / 2 + extra - v, h))
            cum += w
        return out

    def end(h, v):
        a = angles(h, v)
        return sum(l * math.cos(t) for l, t in zip(lengths, a)), sum(l * math.sin(t) for l, t in zip(lengths, a))

    def solve_v(h):
        lo, hi = -1e4, 1e4
        for _ in range(200):
            mid = (lo + hi) / 2
            if end(h, mid)[1] > dy:
                lo = mid
            else:
                hi = mid
        return (lo + hi) / 2

    lo, hi = 1e-3, 1e5
    for _ in range(200):
        mid = math.sqrt(lo * hi)
        if end(mid, solve_v(mid))[0] < dx:
            lo = mid
        else:
            hi = mid
    h = math.sqrt(lo * hi)
    v = solve_v(h)
    return [math.degrees(t) for t in angles(h, v)], h, v


def pivots(k):
    """📌️ The two eye bar centres span k hangs between."""
    return to_world(post_frame(k), EYE_U, -PIVOT_V), to_world(post_frame(k + 1), EYE_U, PIVOT_V)


def span_rest(k):
    """📐️ Chord angle, chord length and rest angles of span k."""
    p0, p1 = pivots(k)
    d = (p1[0] - p0[0], p1[1] - p0[1])
    angles, h, v = hang(d)
    return math.degrees(math.atan2(d[1], d[0])), math.hypot(*d), angles, h, v


REST = [span_rest(k) for k in range(3)]


def chain_points(k, angles=None):
    """〰️ The joints of span k in world coordinates."""
    p = pivots(k)[0]
    out = [p]
    for (n, s, l), a in zip(SEGS, angles or REST[k][2]):
        p = (p[0] + l * math.cos(math.radians(a)), p[1] + l * math.sin(math.radians(a)))
        out.append(p)
    return out


def seg_id(k, j):
    """🏷️ The bone id of segment j of span k."""
    return f"chain-{k + 1}-{j + 1:02d}"


def offsets(k, target):
    """🎚️ Pose offsets that bring the segments of span k from rest to the absolute target angles."""
    rest = REST[k][2]
    out = {}
    for j in range(NSEG):
        prev_t = target[j - 1] if j else REST[k][0]
        prev_r = rest[j - 1] if j else REST[k][0]
        delta = (target[j] - prev_t) - (rest[j] - prev_r)
        if abs(delta) > 1e-7:
            out[seg_id(k, j)] = {"angleDeg": round(delta, 5)}
    return out


SIT_JOINT = 6
SIT_ANGLES = hang((pivots(0)[1][0] - pivots(0)[0][0], pivots(0)[1][1] - pivots(0)[0][1]), SIT_JOINT, CHILD_N / (LINK_KG * G))[0]
DROP_ANGLES = [-90.0, -90.0, -90.0, -90.0, -75.0, -18.0] + [0.0] * (NSEG - 6)


def quaternion(x, y, z):
    """🧭️ The unit quaternion [x, y, z, w] of the rotation whose columns are the given axes."""
    m = [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
    tr = m[0][0] + m[1][1] + m[2][2]
    if tr > 0:
        s = math.sqrt(tr + 1) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]
    n = math.sqrt(sum(c * c for c in q))
    return [round(c / n, 9) for c in q]


def link_sections(start, flat):
    """💍️ The loft sections of one link: a 10 mm round bar bent to a 65 x 18 mm long link, lying in the (u, w) plane when flat, else in (u, v); the bar starts and ends at the butt weld in the middle of one long side, its two capped ends 0.4 mm apart, so the link is one closed body without a repeated section; every section stands square to the bar with one axis square to the plane of the link."""
    c0, c1 = start + 0.009, start + LINK_PITCH - 0.009
    seam = start + LINK_PITCH / 2
    path = [(seam + LINK_SEAM / 2, LINK_HALF, 90)]
    path += [(c1 + LINK_HALF * math.cos(math.radians(t)), LINK_HALF * math.sin(math.radians(t)), t) for t in (90, 60, 30, 0, -30, -60, -90)]
    path += [(c0 + LINK_HALF * math.cos(math.radians(t)), LINK_HALF * math.sin(math.radians(t)), t) for t in (-90, -120, -150, -180, -210, -240, -270)]
    path.append((seam - LINK_SEAM / 2, LINK_HALF, -270))
    out = []
    for u, a, t in path:
        tu, ta = math.sin(math.radians(t)), -math.cos(math.radians(t))
        if flat:
            q = quaternion((0, 1, 0), (-ta, 0, tu), (tu, 0, ta))
            at = [r6(u), 0.0, r6(a)]
        else:
            q = quaternion((0, 0, 1), (ta, -tu, 0), (tu, ta, 0))
            at = [r6(u), r6(a), 0.0]
        out.append({"at": at, "rx": WIRE_R, "ry": WIRE_R, "rotation": q})
    return out


def rev(id, bone, material, role, tone, profile, origin=(0, 0, 0), axis=(1, 0, 0), **extra):
    """🌀️ A revolve solid."""
    s = {"id": id, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": tone, "profile": pts(profile), "axis": list(axis), "origin": [r6(c) for c in origin]}
    s.update(extra)
    return s


def box(id, bone, material, role, tone, size, at, **extra):
    """📦️ A box."""
    s = {"id": id, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone, "size": [r6(c) for c in size], "transform": {"translation": [r6(c) for c in at]}}
    s.update(extra)
    return s


def ell(id, bone, material, radius, at, **extra):
    """⚫️ A mass marker."""
    s = {"id": id, "kind": "ellipsoid", "bone": bone, "material": material, "role": "body", "tone": 0.5, "radii": [radius] * 3, "transform": {"translation": [r6(c) for c in at]}}
    s.update(extra)
    return s


def ring(bar):
    """⭕️ The closed section loop of an eye ring bar of the given radius."""
    return [(bar * math.sin(2 * PI * n / 12), EYE_R + bar * math.cos(2 * PI * n / 12)) for n in range(12)] + [(0.0, EYE_R + bar)]


def ring_sections(v, bar):
    """🔘️ The loft sections of an eye ring around (EYE_U, v) in the plane of the post: a round bar of the given radius bent to a circle of radius EYE_R, every section square to the bar."""
    out = []
    for t in range(90, -271, -15):
        tu, ta = math.sin(math.radians(t)), -math.cos(math.radians(t))
        out.append({"at": [r6(EYE_U + EYE_R * math.cos(math.radians(t))), r6(v + EYE_R * math.sin(math.radians(t))), 0.0], "rx": bar, "ry": bar, "rotation": quaternion((0, 0, 1), (ta, -tu, 0), (tu, ta, 0))})
    return out


def eyes(i, bar):
    """👁️ The two forged eye rings of post i."""
    out = []
    for side, v in (("a", EYE_C), ("b", -EYE_C)):
        out.append(rev(f"eye-{i + 1}-{side}", f"post-{i + 1}", "chain-old", "detail", 0.3, ring(bar), (EYE_U, v, 0.0), (0, 0, 1)))
    return out


def footing(i):
    """🧱️ The concrete point footing of post i."""
    return box(f"footing-{i + 1}", f"post-{i + 1}", "concrete", "body", 0.72, (GROUND_U, FOOT_W, FOOT_W), (GROUND_U / 2, 0, 0))


def chain_links(k):
    """⛓️ The 25 links of span k as round-bar lofts on their segment bones."""
    out = []
    n = 0
    for j, (count, start, length) in enumerate(SEGS):
        for c in range(count):
            out.append({"id": f"link-{k + 1}-{n + 1:02d}", "kind": "loft", "bone": seg_id(k, j), "material": SPAN_MATERIAL[k], "role": "detail", "tone": SPAN_TONE[k], "sections": link_sections(start + c * LINK_PITCH, n % 2 == 0), "capStart": True, "capEnd": True})
            n += 1
    return out


def chain_rods(k, radius, lift=0.0):
    """➖️ The chain of span k typified as one round rod per segment; `lift` sets a widened rod off towards the upper side of its bone, so that its underside stays the underside of the links."""
    return [{"id": f"chain-rod-{k + 1}-{j + 1:02d}", "kind": "capsule", "bone": seg_id(k, j), "material": SPAN_MATERIAL[k], "role": "body", "tone": SPAN_TONE[k], "p0": [0.0, lift, 0.0], "p1": [length, lift, 0.0], "r0": radius, "r1": radius} for j, (count, start, length) in enumerate(SEGS)]


def body50():
    """🔍️ The 1:50 body: every casting of the posts, the eye rings, the footings and every chain link."""
    b = []
    for i in range(4):
        bone = f"post-{i + 1}"
        b.append(footing(i))
        b.append(rev(f"root-{i + 1}", bone, "cast-iron", "body", 0.25, up(ROOT)))
        b.append(rev(f"plinth-{i + 1}", bone, "cast-iron", "body", 0.25, up(shell_of(PLINTH_OUT, PLINTH_IN) + [PLINTH_OUT[0]])))
        b.append(rev(f"shaft-{i + 1}", bone, "cast-iron", "body", 0.25, up(shell_of(SHAFT_OUT, SHAFT_IN) + [SHAFT_OUT[0]])))
        b.append(rev(f"collar-{i + 1}", bone, "cast-iron", "body", 0.25, up(solid_of(COLLAR_OUT))))
        b.append(rev(f"finial-{i + 1}", bone, "cast-iron", "body", 0.25, up([(0.790, 0.0)] + finial_outline(i) + [(finial_tip(i), 0.0)])))
        b += eyes(i, EYE_BAR)
    for k in range(3):
        b += chain_links(k)
    return b


def body100():
    """🔍️ The 1:100 body."""
    b = []
    for i in range(4):
        bone = f"post-{i + 1}"
        b.append(footing(i))
        b.append(rev(f"root-{i + 1}", bone, "cast-iron", "body", 0.25, up(ROOT_100)))
        b.append(rev(f"plinth-{i + 1}", bone, "cast-iron", "body", 0.25, up(solid_of(PLINTH_100))))
        b.append(rev(f"shaft-{i + 1}", bone, "cast-iron", "body", 0.25, up(solid_of(SHAFT_100))))
        head = HEAD_100_BROKEN if BROKEN[i] else HEAD_100
        b.append(rev(f"head-{i + 1}", bone, "cast-iron", "body", 0.25, up([(0.620, 0.0)] + head + ([(head[-1][0], 0.0)] if head[-1][1] else []))))
        b += eyes(i, EYE_BAR_100)
    for k in range(3):
        b += chain_rods(k, CHAIN_R["100"])
    return b


def post_profile(i, scale):
    """🗼️ The outer edge of the whole post of a coarse scale."""
    if scale == "200":
        return POST_200_BROKEN if BROKEN[i] else POST_200
    return POST_500_BROKEN if BROKEN[i] else POST_500


def lugs(i):
    """🔩️ The eye lugs of post i at 1:200."""
    return [box(f"lug-{i + 1}-{side}", f"post-{i + 1}", "chain-old", "body", 0.3, LUG_200, (EYE_U, v, 0.0)) for side, v in (("a", 0.066), ("b", -0.066))]


def body200():
    """🔍️ The 1:200 body."""
    b = []
    for i in range(4):
        b.append(footing(i))
        b.append(rev(f"post-{i + 1}", f"post-{i + 1}", "cast-iron", "body", 0.25, up(solid_of(post_profile(i, "200")))))
        b += lugs(i)
    for k in range(3):
        b += chain_rods(k, CHAIN_R["200"])
    return b


def body500():
    """🔍️ The 1:500 body."""
    b = []
    for i in range(4):
        b.append(footing(i))
        b.append(rev(f"post-{i + 1}", f"post-{i + 1}", "cast-iron", "body", 0.25, up(solid_of(post_profile(i, "500")))))
    for k in range(3):
        b += chain_rods(k, CHAIN_R["500"], CHAIN_LIFT["500"])
    return b


def post_mass(i):
    """⚖️ Iron, eye and concrete mass of post i with the centre along the bone, from the 1:50 parts."""
    parts = [(ROOT, "cast-iron"), (shell_of(PLINTH_OUT, PLINTH_IN), "cast-iron"), (shell_of(SHAFT_OUT, SHAFT_IN), "cast-iron"), (solid_of(COLLAR_OUT), "cast-iron"), ([(0.790, 0.0)] + finial_outline(i) + [(finial_tip(i), 0.0)], "cast-iron")]
    iron = mom = 0.0
    for poly, material in parts:
        v, c = revolve_volume(up(poly))
        iron += v * DENS[material]
        mom += v * DENS[material] * c
    eye = 2 * (2 * PI * EYE_R) * PI * EYE_BAR ** 2 * DENS["chain-old"]
    root_v = revolve_volume(up(ROOT))[0]
    conc = (GROUND_U * FOOT_W * FOOT_W - root_v) * DENS["concrete"]
    total = iron + eye + conc
    com = (mom + eye * EYE_U + conc * GROUND_U / 2) / total
    return round(iron, 3), round(eye, 3), round(conc, 2), round(total, 3), round(com, 4)


POST_MASS = [post_mass(i) for i in range(4)]


def shape(kind, id, bone, role, z, tone, region=None, material=None, filled=True, **geom):
    """✏️ A 2D shape."""
    s = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    if isinstance(region, list):
        s["regions"] = region
    elif region:
        s["region"] = region
    if material:
        s["material"] = material
    s["kind"] = kind
    for k, v in geom.items():
        if k == "points":
            s[k] = pts(v)
        elif isinstance(v, float):
            s[k] = r6(v)
        else:
            s[k] = v
    return s


def P(id, bone, role, z, tone, region, material, points, closed=True, filled=True, **kw):
    """🔺️ A polygon shape."""
    return shape("poly", id, bone, role, z, tone, region, material, filled, points=points, closed=closed, **kw)


def R(id, bone, role, z, tone, region, material, x, y, w, h, filled=True, **kw):
    """▭️ A rectangle shape."""
    return shape("rect", id, bone, role, z, tone, region, material, filled, x=x, y=y, w=w, h=h, **kw)


def E(id, bone, role, z, tone, region, material, cx, cy, rad, filled=True, **kw):
    """⚪️ A circle shape."""
    return shape("ellipse", id, bone, role, z, tone, region, material, filled, cx=cx, cy=cy, rx=rad, ry=rad, **kw)


class Views:
    """🖼️ Collects the elevation, front and plan shapes of one scale."""

    def __init__(self):
        self.e, self.f, self.p = [], [], []

    def turned(self, i, id, role, z, tone, outline, plan=None, region="post-iron", material="cast-iron", **kw):
        """🌀️ A turned part of post i from its outer edge (heights above ground): mirrored in the elevation and the front, a circle of radius `plan` at its widest height in the plan."""
        bone = f"post-{i + 1}"
        frame = post_frame(i)
        line = up(outline)
        self.e.append(P(id, bone, role, z, tone, region, material, [(u, -r) for u, r in line] + [(u, r) for u, r in reversed(line)], **kw))
        ys = [to_world(frame, u, 0.0)[1] for u, r in line]
        self.f.append(P(id, bone, role, z + 0.01 * i, tone, region, material, [(-r, y) for (u, r), y in zip(line, ys)] + [(r, y) for (u, r), y in reversed(list(zip(line, ys)))], **kw))
        if plan is not None:
            u_wide = max(line, key=lambda q: q[1])[0]
            self.p.append(E(id, bone, role, plan, tone, region, material, to_world(frame, u_wide, 0.0)[0], 0.0, max(r for u, r in line), **kw))

    def footing(self, i, hatch=None):
        """🧱️ The footing block of post i in the three views."""
        bone = f"post-{i + 1}"
        frame = post_frame(i)
        kw = {"hatch": hatch} if hatch else {}
        self.e.append(R(f"footing-{i + 1}", bone, "body", 1.0, 0.72, "footing-concrete", "concrete", 0.0, -FOOT_W / 2, GROUND_U, FOOT_W, **kw))
        corners = [to_world(frame, u, v) for u in (0.0, GROUND_U) for v in (-FOOT_W / 2, FOOT_W / 2)]
        x0, x1 = min(c[0] for c in corners), max(c[0] for c in corners)
        y0, y1 = min(c[1] for c in corners), max(c[1] for c in corners)
        self.f.append(R(f"footing-{i + 1}", bone, "body", 1.0 + 0.01 * i, 0.72, "footing-concrete", "concrete", -FOOT_W / 2, y0, FOOT_W, y1 - y0, **kw))
        self.p.append(R(f"footing-{i + 1}", bone, "body", 1.0, 0.72, "footing-concrete", "concrete", x0, -FOOT_W / 2, x1 - x0, FOOT_W, **kw))

    def eye_rings(self, i, bar):
        """👁️ The eye rings of post i: the bent bar with its open eye in the elevation, edge-on bars in the front and the plan."""
        bone = f"post-{i + 1}"
        frame = post_frame(i)
        for side, v in (("a", EYE_C), ("b", -EYE_C)):
            self.e.append(shape("loft", f"eye-{i + 1}-{side}", bone, "detail", 3.5, 0.3, "post-iron", "chain-old", sections=ring_sections(v, bar)))
            cx, cy = to_world(frame, EYE_U, v)
            reach = EYE_R + bar
            self.f.append(R(f"eye-{i + 1}-{side}", bone, "detail", 3.5 + 0.01 * i, 0.3, "post-iron", "chain-old", -bar, cy - reach, 2 * bar, 2 * reach))
            self.p.append(R(f"eye-{i + 1}-{side}", bone, "detail", 3.5, 0.3, "post-iron", "chain-old", cx - reach, -bar, 2 * reach, 2 * bar))

    def all(self, s):
        """➕️ The same three-dimensional shape in every view."""
        self.e.append(s)
        self.f.append(dict(s))
        self.p.append(dict(s))

    def links(self, k):
        """⛓️ Every link of span k as the loft of its solid."""
        for s in chain_links(k):
            flat = s["sections"][0]["at"][1] == 0.0
            for view, z in ((self.e, 4.0), (self.f, 1.8), (self.p, 4.0)):
                view.append(shape("loft", s["id"], s["bone"], "detail", z + (0.1 if flat else 0.0), SPAN_TONE[k], SPAN_REGION[k], SPAN_MATERIAL[k], sections=s["sections"]))

    def rods(self, k, radius, lift=0.0, role="body"):
        """➖️ The typified chain of span k as one round bar per segment, set off by `lift` as its solid."""
        for j, (count, start, length) in enumerate(SEGS):
            for view, z in ((self.e, 4.0), (self.f, 1.8), (self.p, 4.0)):
                view.append(shape("member", f"chain-rod-{k + 1}-{j + 1:02d}", seg_id(k, j), role, z, SPAN_TONE[k], SPAN_REGION[k], SPAN_MATERIAL[k], **{"from": {"x": 0.0, "y": lift, "z": 0.0}, "to": {"x": length, "y": lift, "z": 0.0}, "section": {"kind": "circle", "d": r6(2 * radius)}}))

    def stroke(self, view, id, i, role, z, tone, points, pen=None, material="cast-iron", region="post-iron"):
        """〰️ An open trace-of-use stroke on post i in bone coordinates (elevation) or world coordinates (front, plan)."""
        kw = {"penMm": pen} if pen else {}
        getattr(self, view).append(P(id, f"post-{i + 1}", role, z, tone, region, material, points, closed=False, filled=False, **kw))


def traces50(v):
    """🩹️ The traces of use drawn at 1:50: rust runs under the eyes, flaking paint on the plinths, mower scuffs, moss on the footings, the break of the first finial."""
    for i in range(4):
        g = GROUND_U
        v.stroke("e", f"rust-run-{i + 1}-a", i, "texture", 3.6, 0.55, [(g + 0.672, 0.036), (g + 0.650, 0.039), (g + 0.628, 0.036), (g + 0.580, 0.030)])
        v.stroke("e", f"rust-run-{i + 1}-b", i, "texture", 3.6, 0.55, [(g + 0.672, -0.036), (g + 0.652, -0.040), (g + 0.630, -0.035), (g + 0.600, -0.031)])
        v.stroke("e", f"flaking-{i + 1}", i, "texture", 3.6, 0.6, [(g + 0.034, -0.066), (g + 0.050, -0.040), (g + 0.040, -0.012), (g + 0.058, 0.018), (g + 0.044, 0.044), (g + 0.060, 0.066)])
        v.stroke("e", f"mower-scuff-{i + 1}", i, "texture", 3.6, 0.6, [(g + 0.012, -0.075), (g + 0.012, -0.030)])
        v.stroke("e", f"moss-{i + 1}", i, "texture", 1.5, 0.45, [(g - 0.004, 0.085), (g - 0.012, 0.105), (g - 0.005, 0.125), (g - 0.014, 0.148)], material="concrete", region="footing-concrete")
        y = lambda h: to_world(post_frame(i), g + h, 0.0)[1]
        x = lambda h: to_world(post_frame(i), g + h, 0.0)[0]
        v.stroke("f", f"flaking-{i + 1}", i, "texture", 3.6 + 0.01 * i, 0.6, [(-0.066, y(0.036)), (-0.036, y(0.052)), (-0.008, y(0.040)), (0.022, y(0.058)), (0.046, y(0.044)), (0.066, y(0.060))])
        v.stroke("f", f"shaft-rust-{i + 1}", i, "texture", 3.6 + 0.01 * i, 0.55, [(0.012, y(0.300)), (0.018, y(0.360)), (0.010, y(0.420))])
        v.stroke("p", f"moss-{i + 1}", i, "texture", 1.5, 0.45, [(x(0.0) - 0.135, 0.100), (x(0.0) - 0.115, 0.125), (x(0.0) - 0.085, 0.112), (x(0.0) - 0.060, 0.135)], material="concrete", region="footing-concrete")
        if not BROKEN[i]:
            v.stroke("p", f"lichen-{i + 1}", i, "texture", 5.2, 0.5, [(x(0.842) - 0.030, 0.012), (x(0.842) - 0.012, 0.028), (x(0.842) + 0.010, 0.022)])
            v.stroke("e", f"lichen-{i + 1}", i, "texture", 3.6, 0.5, [(g + 0.868, -0.030), (g + 0.882, -0.012), (g + 0.886, 0.012)])
    g = GROUND_U
    v.stroke("e", "break-edge", 0, "detail", 3.7, 0.5, [(g + 0.800, -0.028), (g + 0.806, -0.014), (g + 0.801, 0.0), (g + 0.807, 0.015), (g + 0.800, 0.028)], pen=0.13)


def views50():
    """🔍️ The 2D drawings of 1:50."""
    v = Views()
    for i in range(4):
        v.footing(i, "concrete-stipple")
        v.turned(i, f"root-{i + 1}", "body", 0.5, 0.25, ROOT[1:-1])
        v.turned(i, f"plinth-{i + 1}", "body", 2.0, 0.25, PLINTH_OUT, plan=3.0)
        v.turned(i, f"shaft-{i + 1}", "body", 2.1, 0.25, SHAFT_OUT)
        v.turned(i, f"collar-{i + 1}", "body", 2.2, 0.25, COLLAR_OUT, plan=4.8)
        v.turned(i, f"finial-{i + 1}", "body", 2.3, 0.25, finial_outline(i) + [(finial_tip(i), 0.0)], plan=5.0)
        v.eye_rings(i, EYE_BAR)
        x = to_world(post_frame(i), GROUND_U + 0.111, 0.0)[0]
        v.p.append(E(f"plinth-bead-{i + 1}", f"post-{i + 1}", "detail", 3.1, 0.3, "post-iron", "cast-iron", x, 0.0, 0.066, filled=False, penMm=0.13))
    for k in range(3):
        v.links(k)
    traces50(v)
    return v


def views100():
    """🔍️ The 2D drawings of 1:100."""
    v = Views()
    for i in range(4):
        v.footing(i, "concrete-stipple")
        v.turned(i, f"root-{i + 1}", "body", 0.5, 0.25, ROOT_100[1:-1])
        v.turned(i, f"plinth-{i + 1}", "body", 2.0, 0.25, PLINTH_100, plan=3.0)
        v.turned(i, f"shaft-{i + 1}", "body", 2.1, 0.25, SHAFT_100)
        v.turned(i, f"head-{i + 1}", "body", 2.2, 0.25, HEAD_100_BROKEN if BROKEN[i] else HEAD_100, plan=5.0)
        v.eye_rings(i, EYE_BAR_100)
        g = GROUND_U
        v.stroke("e", f"rust-run-{i + 1}", i, "texture", 3.6, 0.55, [(g + 0.610, 0.034), (g + 0.540, 0.030)])
        v.stroke("e", f"flaking-{i + 1}", i, "texture", 3.6, 0.6, [(g + 0.040, -0.060), (g + 0.060, -0.020), (g + 0.042, 0.022), (g + 0.060, 0.060)])
    for k in range(3):
        v.rods(k, CHAIN_R["100"])
    return v


def views200():
    """🔍️ The 2D drawings of 1:200."""
    v = Views()
    for i in range(4):
        bone = f"post-{i + 1}"
        frame = post_frame(i)
        v.footing(i)
        v.turned(i, f"post-{i + 1}", "body", 2.0, 0.25, post_profile(i, "200"), plan=3.0)
        for side, c in (("a", 0.066), ("b", -0.066)):
            du, dv, dw = LUG_200
            v.e.append(R(f"lug-{i + 1}-{side}", bone, "body", 3.5, 0.3, "post-iron", "chain-old", EYE_U - du / 2, c - dv / 2, du, dv))
            cx, cy = to_world(frame, EYE_U, c)
            v.f.append(R(f"lug-{i + 1}-{side}", bone, "body", 3.5 + 0.01 * i, 0.3, "post-iron", "chain-old", -dw / 2, cy - du / 2, dw, du))
            v.p.append(R(f"lug-{i + 1}-{side}", bone, "body", 3.5, 0.3, "post-iron", "chain-old", cx - dv / 2, -dw / 2, dv, dw))
    for k in range(3):
        v.rods(k, CHAIN_R["200"])
    return v


def views500():
    """🔍️ The 2D drawings of 1:500."""
    v = Views()
    for i in range(4):
        v.footing(i)
        v.turned(i, f"post-{i + 1}", "body", 2.0, 0.25, post_profile(i, "500"), plan=3.0)
    for k in range(3):
        v.rods(k, CHAIN_R["500"], CHAIN_LIFT["500"])
    return v


def thermal_list(body):
    """🌡️ The thermal list: every body solid on its region."""
    out = []
    for s in body:
        if s["id"].startswith("footing"):
            region = "footing-concrete"
        elif s["id"].startswith(("link", "chain-rod")):
            region = SPAN_REGION[int(s["id"].split("-")[-2]) - 1]
        else:
            region = "post-iron"
        out.append({"id": "th-" + s["id"], "of": s["id"], "region": region})
    return out


def structure_list(scale, body):
    """🏗️ The load path of one scale: footing blocks as supports, roots and plinths as joints, the hollow shaft as member, the eyes as joints, every chain piece as a tension member, one mass per post."""
    ids = {s["id"] for s in body}
    mr = {"50": 0.02, "100": 0.025, "200": 0.03, "500": 0.0375}[scale]
    st = []
    for i in range(4):
        n = i + 1
        bone = f"post-{n}"
        st.append({"id": f"support-footing-{n}", "of": f"footing-{n}", "member": bone, "part": "support", "anchor": f"footing-soil-{n}"})
        if scale == "50":
            st.append({"id": f"joint-root-{n}", "of": f"root-{n}", "member": bone, "part": "joint"})
            st.append({"id": f"joint-plinth-{n}", "of": f"plinth-{n}", "member": bone, "part": "joint"})
            st.append({"id": f"member-shaft-{n}", "of": f"shaft-{n}", "member": bone, "part": "member"})
            st.append({"id": f"joint-collar-{n}", "of": f"collar-{n}", "member": bone, "part": "joint"})
        else:
            rr = 0.0375 if scale == "500" else 0.035
            top = {"100": 0.76, "200": 0.76, "500": 0.78}[scale]
            st.append(rev(f"joint-root-{n}", bone, "cast-iron", "body", 0.25, up([(-0.35, 0.0), (-0.35, rr), (0.0, rr), (0.0, 0.0)]), member=bone, part="joint"))
            sr = 0.049 if scale == "500" else rr + 0.001
            st.append(rev(f"member-shaft-{n}", bone, "cast-iron", "body", 0.25, up([(0.0, 0.0), (0.0, sr), (top, sr), (top, 0.0)]), member=bone, part="member"))
        for side in ("a", "b"):
            for kind in ("eye", "lug"):
                if f"{kind}-{n}-{side}" in ids:
                    st.append({"id": f"joint-{kind}-{n}-{side}", "of": f"{kind}-{n}-{side}", "member": bone, "part": "joint"})
        st.append(ell(f"mass-post-{n}", bone, "cast-iron", mr, (POST_MASS[i][4], 0.0, 0.0), member=bone, part="mass"))
    for s in body:
        if s["id"].startswith(("link", "chain-rod")):
            st.append({"id": "member-" + s["id"], "of": s["id"], "member": s["bone"], "part": "member"})
    return st


REF = {
    "en-1561": "EN 1561:2011 Founding - Grey cast irons (EN-GJL-200: tensile strength 200 MPa, density about 7200 kg/m3, modulus about 100 GPa, conductivity about 50 W/mK).",
    "din-763": "DIN 763:2020 Round steel link chains, long link, not tested (nominal size 10: wire 10 mm, pitch (inner length) 65 mm, inner width 18 mm, outer width 38 mm, about 1.75 kg/m; the non-load chain of barriers and enclosures, black or hot-dip galvanised).",
    "din-1045-2": "DIN 1045-2:2008 / DIN EN 206 Concrete - specification, performance, production and conformity (C20/25 for unreinforced point footings of street furniture; density 2300 kg/m3).",
    "en-1991-1-1": "EN 1991-1-1:2002 + NA Germany: densities, self-weight, imposed loads (horizontal loads on barriers, category C areas 1.0 kN/m at handrail height; used as the order of magnitude of the pull a sitting child puts on the chain).",
    "en-iso-1461": "EN ISO 1461:2009 Hot dip galvanized coatings on fabricated iron and steel articles (coating of the replacement chain, at least 55 micrometres on 6 mm and thicker steel).",
    "fll-2018": "FLL (2018). Empfehlungen für Planung, Bau und Instandhaltung von Wegen und Plätzen; and municipal Grünflächenamt practice: low post-and-chain barriers 0.6 to 0.9 m high at 1.5 to 2.0 m centres along lawn edges, posts in point footings 30 x 30 x 50 cm, re-set plumb when leaning.",
    "iso-10456-2007": "ISO 10456:2007 Building materials and products - hygrothermal properties - tabulated design values (concrete 2300 kg/m3, 1.65 W/mK, 1000 J/kgK; steel 50 W/mK, 450 J/kgK; cast iron 50 W/mK).",
    "incropera-2018": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity and solar absorptance of painted, rusted and weathered galvanised steel surfaces).",
    "irvine-1981": "Irvine, H. M. (1981). Cable Structures, MIT Press (catenary of a hanging chain, horizontal force H = w c^2 / (8 s) of a shallow span, the out-of-plane pendulum mode of a sagging cable).",
    "chain-post-catalogue-typical": "Catalogue-typical data of German cast-iron chain posts of the historic municipal type (no brand): overall length 1.20 to 1.30 m of which 0.30 to 0.40 m root set in concrete, 0.85 to 0.95 m above ground, round plinth 130 to 150 mm, tapered shaft 85 to 70 mm, ball finial about 100 mm, two cast-in forged eyes at about 0.70 m, hollow casting of about 10 mm wall with a solid root, 25 to 35 kg.",
}

TAGS = [("used", None), ("park", None), ("public-space", None), ("boundary", T("boundary", "Einfriedung")), ("barrier", None), ("chain-fence", T("chain fence", "Kettenabsperrung")), ("chain-post", T("chain post", "Kettenpfosten")), ("link-chain", T("link chain", "Gliederkette")), ("cast-iron", None), ("historic", None), ("point-footing", None), ("lawn-edge", T("lawn edge", "Rasenkante")), ("rust", None), ("galvanised", None)]


def tags():
    """🏷️ The tag objects: existing ids take the archive's title, new ids the handwritten one."""
    out = []
    for id, title in TAGS:
        if id in TAG_TITLES:
            title = TAG_TITLES[id]
        if title is None:
            raise KeyError(id)
        out.append({"id": id, "title": title})
    return out


def bbox():
    """📦️ World extents of the 1:50 body at rest: x, y and z ranges."""
    xs, ys = [], []
    for i in range(4):
        frame = post_frame(i)
        for u in (0.0, GROUND_U):
            for v in (-FOOT_W / 2, FOOT_W / 2):
                x, y = to_world(frame, u, v)
                xs.append(x)
                ys.append(y)
        for h, r in PLINTH_OUT + finial_outline(i) + [(finial_tip(i), 0.0)]:
            for v in (-r, r):
                x, y = to_world(frame, GROUND_U + h, v)
                xs.append(x)
                ys.append(y)
    return (min(xs), max(xs)), (min(ys), max(ys))


def build():
    """🏗️ Assembles the asset document."""
    bones = [{"id": "ground", "parent": None, "title": T("Lawn edge datum (the ground the footings stand in)", "Bezug Rasenkante (der Boden, in dem die Fundamente stehen)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}}]
    ro, ri = 0.038, 0.029
    for i in range(4):
        iron, eye, conc, total, com = POST_MASS[i]
        leaning = LEAN[i] != 0
        title = T(f"Post {i + 1} with its concrete footing" + (f", leaning {LEAN[i]:g} degrees towards post {i}" if leaning else ", plumb") + (", finial ball broken off" if BROKEN[i] else ""), f"Pfosten {i + 1} mit Betonfundament" + (f", {LEAN[i]:g} Grad zu Pfosten {i} geneigt".replace(".", ",") if leaning else ", lotrecht") + (", Kugelaufsatz abgebrochen" if BROKEN[i] else ""))
        bones.append({"id": f"post-{i + 1}", "parent": "ground", "title": title, "x": POST_X[i], "y": -GROUND_U, "angleDeg": 90 + LEAN[i], "lengthM": POST_LEN, "joint": {"type": "revolute", "minDeg": -8, "maxDeg": 8} if leaning else {"type": "fixed"},
                      "mass": {"kg": total, "comX": com, "comY": 0, "distribution": "point", "source": "literature", "reference": "chain-post-catalogue-typical"},
                      "section": {"areaM2": r6(PI * (ro ** 2 - ri ** 2)), "secondMomentM4": round(PI / 4 * (ro ** 4 - ri ** 4), 9), "extremeFibreM": ro, "material": "cast-iron", "title": T("Hollow cast shaft 76 x 9 mm at mid height", "Hohlgussschaft 76 x 9 mm in halber Höhe")}})
    for k in range(3):
        chord_deg, chord, angles, h, v = REST[k]
        post_deg = 90 + LEAN[k]
        bones.append({"id": f"swivel-{k + 1}", "parent": f"post-{k + 1}", "title": T(f"Bearing of chain {k + 1} in the eye of post {k + 1}; its axis is the line to the eye of post {k + 2}, about which the chain swings", f"Lager der Kette {k + 1} in der Öse von Pfosten {k + 1}; seine Achse ist die Linie zur Öse von Pfosten {k + 2}, um die die Kette schwingt"), "x": EYE_U, "y": -PIVOT_V, "angleDeg": round(chord_deg - post_deg, 6), "lengthM": 2 * EYE_BAR, "joint": {"type": "revolute", "minDeg": -5, "maxDeg": 5, "twistMinDeg": -60, "twistMaxDeg": 60}})
        for j, (count, start, length) in enumerate(SEGS):
            prev = angles[j - 1] if j else chord_deg
            bones.append({"id": seg_id(k, j), "parent": seg_id(k, j - 1) if j else f"swivel-{k + 1}", "title": T(f"Chain {k + 1}, links {2 * j + 1}" + (f" and {2 * j + 2}" if count == 2 else ""), f"Kette {k + 1}, Glied {2 * j + 1}" + (f" und {2 * j + 2}" if count == 2 else "")), "x": SEGS[j - 1][2] if j else 0, "y": 0, "angleDeg": round(angles[j] - prev, 6), "lengthM": length, "joint": {"type": "revolute", "minDeg": -170, "maxDeg": 170},
                          "mass": {"kg": round(count * LINK_KG, 4), "comX": r6(start + count * LINK_PITCH / 2), "comY": 0, "distribution": "point", "source": "literature", "reference": "din-763"},
                          "section": {"areaM2": r6(2 * PI * WIRE_R ** 2), "secondMomentM4": round(2 * PI / 4 * WIRE_R ** 4, 12), "extremeFibreM": WIRE_R, "material": SPAN_MATERIAL[k], "title": T("Two 10 mm round bars of a link", "Zwei Rundstäbe 10 mm eines Glieds")}})
    rig = {"kind": "mechanical", "root": "ground", "bones": bones}
    total = round(sum(b["mass"]["kg"] for b in bones if "mass" in b), 2)
    anchors = []
    for i in range(4):
        anchors.append({"id": f"footing-soil-{i + 1}", "bone": f"post-{i + 1}", "x": GROUND_U, "y": 0, "kind": "support", "title": T(f"Footing of post {i + 1} held by the soil, fixity idealised at ground level", f"Fundament von Pfosten {i + 1} im Boden gehalten, Einspannung in Geländehöhe idealisiert"), "support": "fixed", "footprintLengthM": FOOT_W, "footprintWidthM": FOOT_W})
    anchors.append({"id": "plumb-hold", "bone": "post-4", "x": GROUND_U + 0.78, "y": 0, "kind": "support", "title": T("Hands of the depot worker holding post 4 plumb at the neck while the pit is packed", "Hände des Bauhofmitarbeiters, die Pfosten 4 am Hals im Lot halten, während die Grube verfüllt wird"), "support": "pin"})
    anchors.append({"id": "sit-point", "bone": seg_id(0, SIT_JOINT), "x": 0, "y": 0, "kind": "load", "title": T("A child sitting on chain 1 between links 12 and 13", "Ein Kind sitzt auf Kette 1 zwischen Glied 12 und 13")})
    for k in range(3):
        anchors.append({"id": f"hook-{k + 1}", "bone": seg_id(k, NSEG - 1), "x": SEGS[-1][2], "y": 0, "kind": "attachment", "title": T(f"Last link of chain {k + 1} in the eye of post {k + 2}", f"Letztes Glied der Kette {k + 1} in der Öse von Pfosten {k + 2}")})
    region_ids = ("post-iron", "chain-old", "chain-galv", "footing-concrete")
    sun = {"post-iron": 0.45, "chain-old": 0.5, "chain-galv": 0.5, "footing-concrete": 0.08}

    def regions(sunlit, dug=False, sitting=False):
        out = {}
        for rid in region_ids:
            b = {"exposedFraction": 1.0, "sunlitFraction": sun[rid] if sunlit else 0.0}
            if rid == "post-iron":
                b["contact"] = {"fraction": 0.2, "tempC": 16}
            if rid == "footing-concrete":
                b["contact"] = {"fraction": 0.8 if dug else 0.93, "tempC": 14}
            if rid == "chain-old" and sitting:
                b["contact"] = {"fraction": 0.04, "tempC": 32}
            out[rid] = b
        return out

    def pose(id, title, description, contacts, bones=None, loads=None, key=False, **kw):
        p = {"id": id, "title": title, "description": description, "bones": bones or {}, "ground": "authored", "contacts": contacts, "thermal": {"regions": regions(True, **kw), "emitters": {}}, "loads": loads or []}
        if key:
            p["key"] = True
        return p

    feet = [f"footing-soil-{i + 1}" for i in range(4)]
    drop = offsets(2, DROP_ANGLES)
    reset = dict(drop)
    reset["post-4"] = {"angleDeg": -LEAN[3]}
    poses = [
        pose("in-service", T("In service along the lawn edge", "Im Betrieb an der Rasenkante"), T("Four cast-iron posts at 1.70 m centres with three chains of 25 links each on a summer afternoon: post 2 leans 2 degrees and end post 4 leans 3.5 degrees inwards, so chain 1 hangs 0.27 m, the galvanised replacement chain 2 only 0.15 m and chain 3 0.31 m; post 1 has lost its ball.", "Vier Gusspfosten im Achsabstand 1,70 m mit drei Ketten von je 25 Gliedern an einem Sommernachmittag: Pfosten 2 neigt sich um 2 Grad und Endpfosten 4 um 3,5 Grad nach innen, deshalb hängt Kette 1 0,27 m durch, die verzinkte Ersatzkette 2 nur 0,15 m und Kette 3 0,31 m; Pfosten 1 hat seine Kugel verloren."), feet),
        pose("in-use", T("In use: a child sitting on chain 1", "In Benutzung: ein Kind sitzt auf Kette 1"), T("A 25 kg child sits on the slack chain 1 between its 12th and 13th link: the chain is drawn into a V 0.31 m deep and pulls on the eyes of posts 1 and 2 with about 0.3 kN each way, the pull that leaned post 2 over the years.", "Ein Kind von 25 kg sitzt auf der schlaffen Kette 1 zwischen dem 12. und 13. Glied: die Kette wird zu einem 0,31 m tiefen V gezogen und zieht an den Ösen der Pfosten 1 und 2 mit je etwa 0,3 kN, der Zug, der Pfosten 2 über die Jahre geneigt hat."), feet, bones=offsets(0, SIT_ANGLES), sitting=True,
             loads=[{"id": "child-sitting", "kind": "occupant", "title": T("Child sitting on the chain (25 kg)", "Kind sitzt auf der Kette (25 kg)"), "anchor": "sit-point", "fxN": 0, "fyN": round(-CHILD_N, 3), "source": "authored-estimate", "reference": "en-1991-1-1"}]),
        pose("chain-unhooked", T("Chain 3 unhooked", "Kette 3 ausgehängt"), T("The end link of chain 3 is opened and taken out of the eye of post 4; the chain hangs from post 3 and its last seven links lie on the lawn.", "Das Endglied der Kette 3 ist geöffnet und aus der Öse von Pfosten 4 genommen; die Kette hängt an Pfosten 3, ihre letzten sieben Glieder liegen auf dem Rasen."), feet, bones=drop, key=True),
        pose("maintenance", T("Maintenance: end post re-set plumb", "Wartung: Endpfosten neu ins Lot gesetzt"), T("The depot has unhooked chain 3, dug the footing of post 4 free on the lawn side and levered the post with its concrete block back to plumb; one worker holds it at the neck while the pit is packed with earth-damp concrete. Posts 1 to 3 stay as they are.", "Der Bauhof hat Kette 3 ausgehängt, das Fundament von Pfosten 4 rasenseitig freigegraben und den Pfosten mit seinem Betonklotz wieder ins Lot gehebelt; ein Mitarbeiter hält ihn am Hals, während die Grube mit erdfeuchtem Beton verfüllt wird. Die Pfosten 1 bis 3 bleiben, wie sie sind."), feet + ["plumb-hold"], bones=reset, dug=True),
    ]
    period = 0.93
    amps = [0, 20, -16, 12.5, -9.5, 7, -5, 3.3, -2, 1, 0]
    swing_keys = [{"t": 0, "pose": "in-use", "ease": "smooth"}, {"t": 0.6, "pose": "in-use", "ease": "smooth"}]
    t0 = 1.0
    for n, a in enumerate(amps[1:]):
        key = {"t": round(t0 + n * period / 2, 3), "pose": "in-service", "ease": "smooth"}
        if a:
            key["bones"] = {"swivel-1": {"twistDeg": a}}
        swing_keys.append(key)
    dur = round(swing_keys[-1]["t"] + 0.6, 3)
    swing_keys.append({"t": dur, "pose": "in-service", "ease": "smooth"})
    clips = [
        {"id": "maintenance", "title": T("Re-setting the end post", "Endpfosten neu setzen"), "description": T("Chain 3 is unhooked from post 4 and lowered to the lawn, then the leaning end post is levered back to plumb with its footing and held while the pit is packed.", "Kette 3 wird an Pfosten 4 ausgehängt und auf den Rasen abgelassen, dann wird der geneigte Endpfosten mit seinem Fundament ins Lot gehebelt und gehalten, während die Grube verfüllt wird."), "durationS": 12, "fps": 12, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 1, "pose": "in-service", "ease": "smooth"}, {"t": 5, "pose": "chain-unhooked", "ease": "linear"}, {"t": 6, "pose": "chain-unhooked", "ease": "smooth"}, {"t": 11, "pose": "maintenance", "ease": "linear"}, {"t": 12, "pose": "maintenance", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in feet] + [{"anchor": "plumb-hold", "fromS": 6, "toS": 12}],
         "phases": [{"id": "unhook", "fromS": 0, "toS": 1, "title": T("End link opened", "Endglied geöffnet")}, {"id": "lower", "fromS": 1, "toS": 6, "title": T("Chain lowered to the lawn", "Kette auf den Rasen abgelassen")}, {"id": "plumb", "fromS": 6, "toS": 12, "title": T("Post levered to plumb and held", "Pfosten ins Lot gehebelt und gehalten")}],
         "events": [{"t": 1, "kind": "motion", "title": T("Chain 3 leaves the eye of post 4", "Kette 3 verlässt die Öse von Pfosten 4")}, {"t": 6, "kind": "contact-on", "title": T("The worker takes post 4 at the neck", "Der Mitarbeiter fasst Pfosten 4 am Hals"), "target": "plumb-hold"}, {"t": 11, "kind": "motion", "title": T("Post 4 is plumb", "Pfosten 4 steht im Lot")}],
         "tracks": []},
        {"id": "chain-swinging", "title": T("Chain swinging after the child hops off", "Kette schwingt nach dem Abspringen aus"), "description": T("The child slides off chain 1; the chain falls back into its curve and swings out sideways about the line of its two eyes with a period of 0.93 s, dying away within ten swings.", "Das Kind rutscht von Kette 1; die Kette fällt in ihre Kurve zurück und schwingt um die Linie ihrer beiden Ösen mit einer Periode von 0,93 s seitlich aus, nach zehn Schwüngen ist sie zur Ruhe gekommen."), "durationS": dur, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": swing_keys,
         "contacts": [{"anchor": a, "fromS": 0, "toS": dur} for a in feet],
         "phases": [{"id": "sitting", "fromS": 0, "toS": 0.6, "title": T("Child sitting", "Kind sitzt")}, {"id": "release", "fromS": 0.6, "toS": 1.0, "title": T("Chain released", "Kette entlastet")}, {"id": "swing-out", "fromS": 1.0, "toS": dur, "title": T("Swinging out", "Ausschwingen")}],
         "events": [{"t": 0.6, "kind": "load-off", "title": T("The child hops off", "Das Kind springt ab"), "target": "child-sitting"}, {"t": 1.0, "kind": "motion", "title": T("Largest swing, 20 degrees", "Größter Ausschlag, 20 Grad")}],
         "tracks": [{"target": "load:child-sitting", "ease": "linear", "keys": [{"t": 0, "v": 1}, {"t": 0.6, "v": 1}, {"t": 0.8, "v": 0}]}]},
    ]

    def region(id, en, de, material, area, length, geom, sky, layer):
        lid, len_, lde, lk, t = layer
        m = next(m for m in MATERIALS if m["id"] == material)
        cap = round(t * m["densityKgM3"] * m["specificHeatJKgK"])
        return {"id": id, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geom, "skyViewFactor": sky,
                "layers": [{"id": lid, "title": T(len_, lde), "kind": lk, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / m["conductivityWmK"]), "heatCapacityJM2K": cap, "source": "literature", "reference": "iso-10456-2007"}],
                "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "incropera-2018"}

    thermal = {
        "environment": {"airTempC": 26, "meanRadiantTempC": 29, "skyTempC": 10, "groundTempC": 31, "relativeHumidity": 0.45, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 750, "diffuseFraction": 0.2, "pressurePa": 101325},
        "passengers": [], "operating": [],
        "regions": [
            region("post-iron", "Painted cast-iron posts with their eyes (flaking, rusty)", "Gestrichene Gusspfosten mit ihren Ösen (abblätternd, rostig)", "cast-iron", AREAS["post-iron"], 0.08, "cylinder", 0.5, ("cast-wall", "Cast-iron wall about 10 mm", "Gusswand etwa 10 mm", "metal", 0.010)),
            region("chain-old", "Old rusty link chains 1 and 3", "Alte rostige Gliederketten 1 und 3", "chain-old", AREAS["chain-old"], 0.01, "cylinder", 0.55, ("bar-old", "Round bar 10 mm, half as thermally active depth", "Rundstab 10 mm, die Hälfte als thermisch wirksame Tiefe", "metal", 0.005)),
            region("chain-galv", "Galvanised replacement chain 2", "Verzinkte Ersatzkette 2", "chain-galv", AREAS["chain-galv"], 0.01, "cylinder", 0.55, ("bar-galv", "Round bar 10 mm, half as thermally active depth", "Rundstab 10 mm, die Hälfte als thermisch wirksame Tiefe", "metal", 0.005)),
            region("footing-concrete", "Concrete point footings in the lawn", "Beton-Punktfundamente im Rasen", "concrete", AREAS["footing-concrete"], 0.3, "horizontal-plate-up", 0.9, ("footing-skin", "Thermally active concrete 100 mm", "Thermisch wirksamer Beton 100 mm", "masonry", 0.10)),
        ],
        "emitters": [],
        "assumptions": [
            T("Reference case: a clear summer afternoon in a German city park, 26 degC air, 750 W/m2 of sun; nothing is heated, no temperature is authored and every surface follows its heat balance. The asset has no rated power (0 W).", "Referenzfall: ein klarer Sommernachmittag in einem deutschen Stadtpark, Luft 26 degC, 750 W/m2 Sonne; nichts ist beheizt, es wird keine Temperatur festgelegt und jede Oberfläche folgt ihrer Wärmebilanz. Das Objekt hat keine Nennleistung (0 W)."),
            T("Weathering: the dark alkyd paint of the posts has chalked and flaked over rust (solar absorptance 0.86 against about 0.92 new, emissivity 0.9); the old chains are worn to brown rust (0.82 / 0.85); the replacement chain has a dull zinc patina (emissivity 0.45 against about 0.25 for bright zinc, absorptance 0.65). Authored estimates after Incropera 2018. In sun the dark post reaches the highest temperature, the thin bright chain stays close to the air.", "Verwitterung: der dunkle Alkydlack der Pfosten ist gekreidet und über Rost abgeblättert (solarer Absorptionsgrad 0,86 gegenüber etwa 0,92 neu, Emissionsgrad 0,9); die alten Ketten sind bis auf braunen Rost abgegriffen (0,82 / 0,85); die Ersatzkette hat eine stumpfe Zinkpatina (Emissionsgrad 0,45 gegenüber etwa 0,25 für blankes Zink, Absorptionsgrad 0,65). Schätzwerte nach Incropera 2018. In der Sonne erreicht der dunkle Pfosten die höchste Temperatur, die dünne helle Kette bleibt nahe an der Lufttemperatur."),
            T("Ground: the footings and the cast-in roots of the posts exchange with the soil at 14 to 16 degC through their contact fraction; only the top faces of the footings see the sky. With the pit of post 4 dug open the contact share of the footings drops.", "Boden: die Fundamente und die einbetonierten Pfostenfüße tauschen über ihren Kontaktanteil mit dem Erdreich bei 14 bis 16 degC; nur die Oberseiten der Fundamente sehen den Himmel. Bei aufgegrabener Grube von Pfosten 4 sinkt der Kontaktanteil der Fundamente."),
        ],
    }
    structure = {"gravityMS2": G, "dynamics": "quasi-static", "supports": feet, "assumptions": [
        T("Each post is one rigid body with its concrete footing (cast iron and eyes about 29 to 32 kg, concrete about 100 kg); the soil holds the footing, idealised as a fixed support at ground level. dimensions.massKg includes the four footings because the footing moves with the post when it is re-set.", "Jeder Pfosten ist mit seinem Betonfundament ein starrer Körper (Guss und Ösen etwa 29 bis 32 kg, Beton etwa 100 kg); der Boden hält das Fundament, idealisiert als Einspannung in Geländehöhe. dimensions.massKg enthält die vier Fundamente, weil das Fundament beim Neusetzen mit dem Pfosten bewegt wird."),
        T("The chains are rigs of 13 pinned pieces of two links each. Their rest angles are the exact equilibrium of the modelled links between the modelled eyes (H = 18 N, 35 N and 16 N for chains 1 to 3); the sitting pose is the equilibrium with 245 N at the joint of links 12 and 13 (H about 0.29 kN). The rig is a tree: every chain hangs on the post it starts from, so the free-body cuts hand the whole chain weight and the child to that post and show no force in the far eye; the horizontal pulls named here are from the equilibrium solution, not from the cuts.", "Die Ketten sind Ketten aus 13 gelenkig verbundenen Stücken zu je zwei Gliedern. Ihre Ruhewinkel sind das exakte Gleichgewicht der modellierten Glieder zwischen den modellierten Ösen (H = 18 N, 35 N und 16 N für die Ketten 1 bis 3); die Sitzpose ist das Gleichgewicht mit 245 N am Gelenk der Glieder 12 und 13 (H etwa 0,29 kN). Das Skelett ist ein Baum: jede Kette hängt an dem Pfosten, an dem sie beginnt, die Freischnitte geben daher das ganze Kettengewicht und das Kind an diesen Pfosten und zeigen keine Kraft in der fernen Öse; die hier genannten Horizontalzüge stammen aus der Gleichgewichtslösung, nicht aus den Schnitten."),
        T("In maintenance post 4 stands plumb on the floor of its opened pit and is held at the neck by a worker (pin) until the packing carries it; chain 3 hangs from post 3 with its tail on the lawn. Grey cast iron EN-GJL-200 is brittle: the ball of post 1 broke off at the 56 mm neck under a blow, a brittle fracture without warning; the stub is left as it broke.", "Bei der Wartung steht Pfosten 4 lotrecht auf der Sohle seiner geöffneten Grube und wird von einem Mitarbeiter am Hals gehalten (Gelenk), bis die Verfüllung trägt; Kette 3 hängt an Pfosten 3, ihr Ende liegt auf dem Rasen. Grauguss EN-GJL-200 ist spröde: die Kugel von Pfosten 1 ist unter einem Schlag am Hals von 56 mm abgebrochen, ein Sprödbruch ohne Vorankündigung; der Stumpf ist geblieben, wie er brach."),
    ], "clinical": False}
    pens = {"50": {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5}, "100": {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35}, "200": {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25}, "500": {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
    stipple = lambda spacing, pen: [{"id": "concrete-stipple", "title": T("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": spacing, "penMm": pen}]
    hatches = {"50": stipple(0.8, 0.13), "100": stipple(0.6, 0.1), "200": [], "500": []}
    ranges = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}
    views = {"50": views50(), "100": views100(), "200": views200(), "500": views500()}
    bodies = {"50": body50(), "100": body100(), "200": body200(), "500": body500()}
    reps, vols = {}, {}
    for s in SCALES:
        v = views[s]
        reps[s] = {"status": "authored", "denominator": int(s), "validRange": {"minDenominator": ranges[s][0], "maxDenominator": ranges[s][1]}, "pens": pens[s], "hatches": hatches[s], "geometry": {"elevation": v.e, "front": v.f, "plan": v.p}, "decisions": REP_DECISIONS[s]}
        vols[s] = {"status": "authored", "denominator": int(s), "body": bodies[s], "thermal": thermal_list(bodies[s]), "structure": structure_list(s, bodies[s]), "decisions": VOL_DECISIONS[s]}
    (x0, x1), (y0, y1) = bbox()
    asset = {
        "id": SLUG, "category": "components",
        "title": T("Used Chain Post Fence", "Gebrauchte Kettenabsperrung"),
        "summary": T("A low post-and-chain barrier along a lawn edge as it stands after decades in a municipal park: four hollow cast-iron posts of the historic type, 0.90 m above ground with round plinth, tapered shaft and ball finial, at 1.70 m centres in concrete point footings 30 x 30 x 50 cm, joined by three long-link chains of 25 links of 10 mm round steel hooked into forged eyes at 0.70 m. Post 2 leans 2 degrees and the end post 3.5 degrees inwards, so the chains sag 0.27, 0.15 and 0.31 m; chain 2 is a galvanised replacement, the first post has lost its ball, the paint flakes over rust. In service, with a child sitting on a chain, with the end post re-set plumb by the depot, and with the chain swinging out.", "Eine niedrige Pfosten-Ketten-Absperrung an einer Rasenkante, wie sie nach Jahrzehnten in einem städtischen Park steht: vier hohle Gusseisenpfosten historischer Bauart, 0,90 m über dem Boden mit rundem Sockel, verjüngtem Schaft und Kugelaufsatz, im Achsabstand 1,70 m in Beton-Punktfundamenten 30 x 30 x 50 cm, verbunden durch drei langgliedrige Ketten aus je 25 Gliedern Rundstahl 10 mm, eingehängt in geschmiedete Ösen auf 0,70 m. Pfosten 2 neigt sich um 2 Grad und der Endpfosten um 3,5 Grad nach innen, die Ketten hängen deshalb 0,27, 0,15 und 0,31 m durch; Kette 2 ist ein verzinkter Ersatz, der erste Pfosten hat seine Kugel verloren, der Anstrich blättert über Rost ab. Im Betrieb, mit einem Kind auf einer Kette, mit vom Bauhof neu ins Lot gesetztem Endpfosten und mit ausschwingender Kette."),
        "tags": tags(),
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion, row 26)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": k, "citation": v} for k, v in REF.items()],
                       "notes": T("Heights: 0.90 m above ground to the top of the finial, the footings 0.50 m below ground; the leaning footing of post 4 dips 9 mm deeper, so the drawn height is 1.409 m. The length is measured over the footings of the end posts. dimensions.massKg is everything modelled: four posts with eyes, three chains and the four concrete footings, each mass section x density of the 1:50 parts (cast iron, eyes and chains alone about 133 kg). Post dimensions are catalogue-typical of the type, the chain is DIN 763 size 10, the footing municipal practice; loads and weathering are authored estimates; nothing is measured.", "Höhen: 0,90 m über dem Boden bis zur Spitze des Aufsatzes, die Fundamente 0,50 m unter dem Boden; das geneigte Fundament von Pfosten 4 taucht 9 mm tiefer, die gezeichnete Höhe ist daher 1,409 m. Die Länge ist über die Fundamente der Endpfosten gemessen. dimensions.massKg umfasst alles Modellierte: vier Pfosten mit Ösen, drei Ketten und die vier Betonfundamente, jede Masse Querschnitt mal Dichte der Teile 1:50 (Guss, Ösen und Ketten allein etwa 133 kg). Die Pfostenmaße sind typenüblich, die Kette ist DIN 763 Größe 10, das Fundament kommunale Praxis; Lasten und Verwitterung sind Schätzwerte; nichts ist gemessen.")}),
        "dimensions": {"heightM": round(y1 - y0, 3), "widthM": round(x1 - x0, 3), "depthM": FOOT_W, "massKg": total},
        "materials": MATERIALS, "rig": rig, "anchors": anchors, "representations": reps, "symbols": [], "poses": poses, "clips": clips,
        "thermal": thermal, "structure": structure, "volumes": vols,
        "presentation": {"defaultPose": "in-service", "defaultClip": "maintenance", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


def iron_area(i):
    """🎨️ Outer surface of the castings and eyes of post i."""
    a = revolve_area(up(ROOT)) + revolve_area(up(PLINTH_OUT)) + revolve_area(up(SHAFT_OUT)) + revolve_area(up(COLLAR_OUT)) + revolve_area(up(finial_outline(i) + [(finial_tip(i), 0.0)]))
    return a + 2 * (2 * PI * EYE_R) * (2 * PI * EYE_BAR)


LINK_AREA = (2 * 0.047 + 2 * PI * LINK_HALF) * 2 * PI * WIRE_R
AREAS = {"post-iron": round(sum(iron_area(i) for i in range(4)), 3), "chain-old": round(2 * LINKS * LINK_AREA, 3), "chain-galv": round(LINKS * LINK_AREA, 3), "footing-concrete": round(4 * (2 * FOOT_W * FOOT_W + 4 * FOOT_W * GROUND_U), 3)}

D = T
REP_DECISIONS = {
    "50": {
        "silhouette": D("Side elevation 108 x 18 mm above 10 mm of footing: four posts with stepped plinth, bead, cove, tapered shaft, astragal, eye band, neck and ball (post 1 ends in its broken neck), posts 2 and 4 leaning with their tilted footing blocks, two eye rings per post and three chains drawn link by link, face-on and edge-on links alternating, each in its own sag. Front: one post over its footing, the chains behind it. Plan: four footing squares, plinth, collar and ball circles, the eyes as bars and the chains as links.", "Seitenansicht 108 x 18 mm über 10 mm Fundament: vier Pfosten mit gestuftem Sockel, Wulst, Kehle, verjüngtem Schaft, Halsring, Ösenband, Hals und Kugel (Pfosten 1 endet im abgebrochenen Hals), die Pfosten 2 und 4 geneigt mit ihren gekippten Fundamentklötzen, je zwei Ösenringe und drei Ketten Glied für Glied, abwechselnd von vorn und von der Kante gesehen, jede in ihrem eigenen Durchhang. Vorderansicht: ein Pfosten über seinem Fundament, die Ketten dahinter. Grundriss: vier Fundamentquadrate, Sockel-, Halsring- und Kugelkreise, die Ösen als Stege und die Ketten als Glieder."),
        "retained": D("Every casting of the post, the cast-in root in the footing, both eyes, all 75 links, the footing blocks; as traces of use the two leans, the broken finial with its break edge, rust runs below the eyes, flaking paint on the plinths, mower scuffs at the plinth foot, moss on the footing tops and lichen on the balls.", "Jedes Gussteil des Pfostens, der einbetonierte Fuß im Fundament, beide Ösen, alle 75 Glieder, die Fundamentklötze; als Gebrauchsspuren die beiden Neigungen, der abgebrochene Aufsatz mit Bruchkante, Rostläufer unter den Ösen, abblätternder Anstrich an den Sockeln, Mäherschrammen am Sockelfuß, Moos auf den Fundamentoberseiten und Flechten auf den Kugeln."),
        "merged": D("The foot flange of the root is drawn with the root; the opened end link that hooks each chain into its eye is drawn as an ordinary link.", "Der Fußflansch ist mit dem Pfostenfuß gezeichnet; das geöffnete Endglied, das jede Kette in ihre Öse hängt, ist als gewöhnliches Glied gezeichnet."),
        "omitted": D("The casting seam, the foundry mark and the weld of the links (below 7.5 mm); the lawn itself.", "Die Gussnaht, das Gießereizeichen und die Schweißnaht der Glieder (unter 7,5 mm); der Rasen selbst."),
        "thinElements": D("Links are 10 mm bars (0.2 mm on paper) drawn as filled lofts of their solids; eye rings are the filled outline of their bent 12 mm bar (0.24 mm) around the open eye of 30 mm; traces are 0.13 mm strokes.", "Glieder sind Stäbe von 10 mm (0,2 mm auf dem Papier), als gefüllte Körper ihrer Volumen gezeichnet; Ösenringe sind der gefüllte Umriss ihres gebogenen 12-mm-Stabs (0,24 mm) um das offene Auge von 30 mm; Spuren sind Striche von 0,13 mm."),
        "hatching": D("Concrete dots in the footings; iron and steel stay plain tone.", "Betonpunkte in den Fundamenten; Guss und Stahl bleiben ohne Schraffur."),
        "styles": D("Cast iron dark 0.25, old chain 0.3, galvanised chain light 0.6, concrete 0.72; body 0.35, detail 0.18, texture 0.13.", "Guss dunkel 0,25, alte Kette 0,3, verzinkte Kette hell 0,6, Beton 0,72; Körper 0,35, Detail 0,18, Textur 0,13."),
        "overlays": D("Posts and eyes = post-iron, chains 1 and 3 = chain-old, chain 2 = chain-galv, footings = footing-concrete.", "Pfosten und Ösen = post-iron, Ketten 1 und 3 = chain-old, Kette 2 = chain-galv, Fundamente = footing-concrete."),
    },
    "100": {
        "silhouette": D("54 x 9 mm above 5 mm of footing: posts as plinth with one step and cone, shaft, and a head of collar band, neck and ball (post 1 without ball); eye rings; each chain as a 30 mm bar bent in 13 pieces along its sag.", "54 x 9 mm über 5 mm Fundament: Pfosten aus Sockel mit einer Stufe und Kegel, Schaft und einem Kopf aus Halsband, Hals und Kugel (Pfosten 1 ohne Kugel); Ösenringe; jede Kette als Stab von 30 mm, in 13 Stücken entlang ihres Durchhangs geknickt."),
        "retained": D("Footings, roots, plinths, shafts, heads, eye rings, chains; both leans and the missing ball; one rust run and the flaking line per post.", "Fundamente, Pfostenfüße, Sockel, Schäfte, Köpfe, Ösenringe, Ketten; beide Neigungen und die fehlende Kugel; je Pfosten ein Rostläufer und die Abblätterungslinie."),
        "merged": D("Bead and cove into the plinth cone, astragal and eye band into one collar, button into the ball; the links of a chain into a bar of 30 mm, between the 10 mm bar and the 38 mm width of the links; the eye bar is drawn 15 mm.", "Wulst und Kehle in den Sockelkegel, Halsring und Ösenband in einen Bund, Knopf in die Kugel; die Glieder einer Kette in einen Stab von 30 mm, zwischen dem 10-mm-Stab und der Gliedbreite von 38 mm; der Ösenstab ist mit 15 mm gezeichnet."),
        "omitted": D("Single links, the foot flange, mower scuffs, moss and lichen.", "Einzelne Glieder, der Fußflansch, Mäherschrammen, Moos und Flechten."),
        "thinElements": D("Chain bars are 0.3 mm, eye rings the filled outline of their 15 mm bar (0.15 mm) around the open eye.", "Kettenstäbe sind 0,3 mm, Ösenringe der gefüllte Umriss ihres 15-mm-Stabs (0,15 mm) um das offene Auge."),
        "hatching": D("Concrete dots in the footings.", "Betonpunkte in den Fundamenten."),
        "styles": D("Tones as 1:50; body 0.25, detail 0.13, texture 0.1.", "Tonwerte wie 1:50; Körper 0,25, Detail 0,13, Textur 0,1."),
        "overlays": D("As 1:50.", "Wie 1:50."),
    },
    "200": {
        "silhouette": D("27 x 4.5 mm above 2.5 mm of footing: each post one outline of plinth, tapered shaft and ball (post 1 a plain stump), the eyes as lugs, each chain a 38 mm bar in its sag; the leans still read.", "27 x 4,5 mm über 2,5 mm Fundament: jeder Pfosten ein Umriss aus Sockel, verjüngtem Schaft und Kugel (Pfosten 1 ein glatter Stumpf), die Ösen als Laschen, jede Kette ein Stab von 38 mm in ihrem Durchhang; die Neigungen sind noch lesbar."),
        "retained": D("Footings, posts, eye lugs, chains, both leans, the missing ball, the lighter galvanised chain.", "Fundamente, Pfosten, Ösenlaschen, Ketten, beide Neigungen, die fehlende Kugel, die hellere verzinkte Kette."),
        "merged": D("Root, plinth, shaft, collar and ball into one turned outline; each eye ring into a lug of 60 x 38 x 30 mm; the chain into a bar of its true outer width.", "Pfostenfuß, Sockel, Schaft, Bund und Kugel in einen gedrehten Umriss; jeder Ösenring in eine Lasche von 60 x 38 x 30 mm; die Kette in einen Stab ihrer wahren Außenbreite."),
        "omitted": D("Mouldings, eye holes and every surface trace (below 30 mm).", "Profilierungen, Ösenlöcher und alle Oberflächenspuren (unter 30 mm)."),
        "thinElements": D("Chain bars are 0.19 mm filled strips.", "Kettenstäbe sind gefüllte Streifen von 0,19 mm."),
        "hatching": D("None: a hatch does not print at this size.", "Keine: eine Schraffur druckt in dieser Größe nicht."),
        "styles": D("Tones as 1:50; body 0.18.", "Tonwerte wie 1:50; Körper 0,18."),
        "overlays": D("As 1:50; the lugs belong to post-iron.", "Wie 1:50; die Laschen gehören zu post-iron."),
    },
    "500": {
        "silhouette": D("10.8 x 1.8 mm: four posts as a 150 mm plinth, a 100 mm shaft and a 120 mm head (post 1 without head), widened from 84 to 68 mm shaft and 100 mm ball so that they print down to 1:1000; three chains as 75 mm bars, twice the width of the links, in their three different sags; footing blocks below the ground line.", "10,8 x 1,8 mm: vier Pfosten als Sockel von 150 mm, Schaft von 100 mm und Kopf von 120 mm (Pfosten 1 ohne Kopf), verbreitert gegenüber 84 bis 68 mm Schaft und 100 mm Kugel, damit sie bis 1:1000 drucken; drei Ketten als Stäbe von 75 mm, der doppelten Gliedbreite, in ihren drei verschiedenen Durchhängen; Fundamentklötze unter der Geländelinie."),
        "retained": D("Posts, chains, footings; the lean of posts 2 and 4, the missing head of post 1 and the lighter chain 2.", "Pfosten, Ketten, Fundamente; die Neigung der Pfosten 2 und 4, der fehlende Kopf von Pfosten 1 und die hellere Kette 2."),
        "merged": D("The post into three cylinders, the eyes into the chain ends, which reach into the shaft.", "Der Pfosten in drei Zylinder, die Ösen in die Kettenenden, die in den Schaft reichen."),
        "omitted": D("Eyes, mouldings, taper and all surface traces.", "Ösen, Profilierungen, Verjüngung und alle Oberflächenspuren."),
        "thinElements": D("Chain bars are 0.15 mm filled strips; with the 0.15 mm pen they stay above 0.2 mm at 1:1000.", "Kettenstäbe sind gefüllte Streifen von 0,15 mm; mit dem Stift von 0,15 mm bleiben sie bei 1:1000 über 0,2 mm."),
        "hatching": D("None.", "Keine."),
        "styles": D("Tones as 1:50; body 0.15.", "Tonwerte wie 1:50; Körper 0,15."),
        "overlays": D("As 1:50.", "Wie 1:50."),
    },
}

VOL_DECISIONS = {
    "50": [
        D("Body at 1:50 (feature 7.5 mm): per post the concrete footing block 30 x 30 x 50 cm, the solid root with foot flange, the hollow plinth with step, bead and cove, the hollow tapered shaft of 9 mm wall, the solid collar with astragal, eye band and neck, the ball finial with button (post 1: the broken neck stub) and two forged eye rings of 12 mm bar; per chain 25 long links DIN 763 size 10, each a 10 mm round bar lofted around its 65 x 18 mm opening, alternately flat and upright, on 13 pinned segment bones.", "Körper 1:50 (Merkmal 7,5 mm): je Pfosten der Fundamentklotz 30 x 30 x 50 cm, der massive Fuß mit Flansch, der hohle Sockel mit Stufe, Wulst und Kehle, der hohle verjüngte Schaft mit 9 mm Wand, der massive Bund mit Halsring, Ösenband und Hals, der Kugelaufsatz mit Knopf (Pfosten 1: der abgebrochene Halsstumpf) und zwei geschmiedete Ösenringe aus 12-mm-Stab; je Kette 25 lange Glieder DIN 763 Größe 10, jedes ein Rundstab von 10 mm um seine Öffnung von 65 x 18 mm geführt, abwechselnd liegend und stehend, auf 13 gelenkigen Segmentknochen."),
        D("Thermal at 1:50: every body solid on its region; the hollow plinth and shaft are closed by footing, root and collar, so only outer faces count.", "Thermik 1:50: jeder Körper auf seiner Region; Sockel und Schaft sind hohl und durch Fundament, Fuß und Bund geschlossen, es zählen nur Außenflächen."),
        D("Structure at 1:50: the footing block as fixed support, root and plinth as joints, the hollow shaft as member, the collar and the eye rings as joints, every link as a tension member of its segment bone, one mass marker per post at the centre of iron and concrete.", "Tragwerk 1:50: der Fundamentklotz als Einspannung, Fuß und Sockel als Knoten, der hohle Schaft als Stab, Bund und Ösenringe als Knoten, jedes Glied als Zugstab seines Segmentknochens, je Pfosten eine Massenmarke im Schwerpunkt von Guss und Beton."),
    ],
    "100": [
        D("Body at 1:100 (feature 15 mm): footing, a plain root, a solid plinth with one step and cone, a solid shaft, a head of collar, neck and ball, eye rings with a 15 mm bar, and the chain as one round rod of 30 mm per segment bone with rounded ends that overlap at the joints.", "Körper 1:100 (Merkmal 15 mm): Fundament, ein glatter Fuß, ein massiver Sockel mit einer Stufe und Kegel, ein massiver Schaft, ein Kopf aus Bund, Hals und Kugel, Ösenringe mit Stab von 15 mm und die Kette als ein Rundstab von 30 mm je Segmentknochen mit gerundeten Enden, die sich an den Gelenken überlappen."),
        D("Thermal at 1:100: the body solids on their regions.", "Thermik 1:100: die Körper auf ihren Regionen."),
        D("Structure at 1:100: footing support, a root joint and one shaft member of 72 mm from ground to eye band per post, the eye rings as joints, the chain rods as members, one mass per post.", "Tragwerk 1:100: Fundamentauflager, je Pfosten ein Fußknoten und ein Schaftstab von 72 mm vom Boden bis zum Ösenband, die Ösenringe als Knoten, die Kettenstäbe als Stäbe, je Pfosten eine Masse."),
    ],
    "200": [
        D("Body at 1:200 (feature 30 mm): footing, the post as one turned body of root, plinth, shaft and ball, each eye as a lug of 60 x 38 x 30 mm, the chain as rods of 38 mm, the true outer width of the links.", "Körper 1:200 (Merkmal 30 mm): Fundament, der Pfosten als ein gedrehter Körper aus Fuß, Sockel, Schaft und Kugel, jede Öse als Lasche von 60 x 38 x 30 mm, die Kette als Stäbe von 38 mm, der wahren Außenbreite der Glieder."),
        D("Thermal at 1:200: the body solids on their regions; only the total area is compared.", "Thermik 1:200: die Körper auf ihren Regionen; verglichen wird nur die Gesamtfläche."),
        D("Structure at 1:200: footing support, root joint, shaft member, lugs as joints, chain rods as members, one mass per post.", "Tragwerk 1:200: Fundamentauflager, Fußknoten, Schaftstab, Laschen als Knoten, Kettenstäbe als Stäbe, je Pfosten eine Masse."),
    ],
    "500": [
        D("Body at 1:500 (feature 75 mm): footing, the post as three cylinders (plinth 150 mm, shaft widened to 100 mm, head widened to 120 mm; post 1 without head) over a 75 mm root, the chain as rods of 75 mm whose rounded ends reach into the shafts, so no eye is needed; the rods are set 18.5 mm off towards the upper side of the chain, so their underside is the underside of the 38 mm links and the unhooked chain lies on the lawn, not in it. The widening of 16 to 32 mm on the shaft, 20 mm on the ball and 37 mm on the chain keeps every part at the smallest feature.", "Körper 1:500 (Merkmal 75 mm): Fundament, der Pfosten als drei Zylinder (Sockel 150 mm, Schaft auf 100 mm verbreitert, Kopf auf 120 mm verbreitert; Pfosten 1 ohne Kopf) über einem Fuß von 75 mm, die Kette als Stäbe von 75 mm, deren gerundete Enden in die Schäfte reichen, sodass keine Öse nötig ist; die Stäbe sind um 18,5 mm zur Oberseite der Kette versetzt, ihre Unterseite ist also die Unterseite der 38-mm-Glieder und die ausgehängte Kette liegt auf dem Rasen, nicht darin. Die Verbreiterung von 16 bis 32 mm am Schaft, 20 mm an der Kugel und 37 mm an der Kette hält jedes Teil am kleinsten Merkmal."),
        D("Thermal at 1:500: the body solids on their regions; only the total area is compared.", "Thermik 1:500: die Körper auf ihren Regionen; verglichen wird nur die Gesamtfläche."),
        D("Structure at 1:500: footing support, root joint, a shaft member of 98 mm inside the widened shaft, which the lifted chain rods meet, chain rods as members, one mass per post.", "Tragwerk 1:500: Fundamentauflager, Fußknoten, ein Schaftstab von 98 mm im verbreiterten Schaft, den die angehobenen Kettenstäbe treffen, Kettenstäbe als Stäbe, je Pfosten eine Masse."),
    ],
}

if __name__ == "__main__":
    doc = build()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    for k in range(3):
        chord_deg, chord, angles, h, v = REST[k]
        low = min(p[1] for p in chain_points(k))
        print(f"[DEBUG] chain {k + 1}: chord {chord:.4f} m at {chord_deg:.3f} deg, H {h * LINK_KG * G:.1f} N, lowest joint {low:.3f} m, sag {max(pivots(k)[0][1], pivots(k)[1][1]) - low:.3f} m, end angles {angles[0]:.1f} {angles[-1]:.1f}")
    sit = chain_points(0, SIT_ANGLES)
    print("[DEBUG] sitting: seat height", round(sit[SIT_JOINT][1], 3), "end error", [round(a - b, 6) for a, b in zip(sit[-1], pivots(0)[1])])
    drop = chain_points(2, DROP_ANGLES)
    print("[DEBUG] dropped chain: tail", [round(c, 3) for c in drop[-1]], "low", round(min(p[1] for p in drop), 4))
    print("[DEBUG] post masses (iron, eyes, concrete, total, com)", POST_MASS, "link kg", round(LINK_KG, 4), "total", doc["asset"]["dimensions"])
    print("[DEBUG] areas", AREAS)
