"""🛒️ Authoritative generator of the used park maintenance wheelbarrow (`used-wheelbarrow`): states every hand-chosen number of the rig, the four 2D drawings, the four 3D models, the thermal and the structural model and writes `🔣️.json` next to this file.

Run: `python3 author-used-wheelbarrow.py` (prints masses, areas, capacity and solid counts as `[DEBUG] ` lines).

All geometry is written in axle coordinates (u ahead, v up, w left, origin on the wheel axle), which is the rest frame of the bones `axle`, `chassis` and `wheel`; the tray bone lies along the tray floor.

@see ../../brief.md — the binding brief of the completion wave
@see ../../../../🌙️11/☀️22/USED-PARK-OBJECTS-STAFFAGE-COLLECTION/brief.md — what a used park object is
@see ./author_text.py — every bilingual text of the document
"""
import json
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import author_text as T

HERE = pathlib.Path(__file__).parent
G = 9.80665
AX, AY = 0.45, 0.20
R_TYRE = 0.20
ALPHA = math.atan2(0.27, 0.78)
CA, SA = math.cos(ALPHA), math.sin(ALPHA)
R_RAIL, R_LEG, R_STRUT, R_ROD = 0.016, 0.0135, 0.0125, 0.005
KG_M = {"rail": 1.4797, "leg": 1.2331, "strut": 1.1344, "rod": 0.6165}
STEEL, FRAME, RUBBER, RIM, GRIP = "steel-tray-weathered", "steel-frame-painted", "tyre-rubber", "steel-rim-painted", "grip-pvc-taped"
TONE = {STEEL: 0.58, FRAME: 0.34, RUBBER: 0.13, RIM: 0.66, GRIP: 0.22}
REGION = {STEEL: "tray-steel", FRAME: "frame-paint", RUBBER: "tyre-rubber", RIM: "wheel-rim", GRIP: "handle-grips"}
FLOOR_REAR = (-0.56, 0.06 + 0.34615 * 0.56 + 0.0155 / CA)
FLOOR_FRONT = (-0.19, 0.06 + 0.34615 * 0.19 + 0.0155 / CA)
RIM_REAR = (-0.66, 0.465)
RIM_FRONT = (0.27, 0.48)
TILT_PUSH = -10.0
ROLL_M = 3.0
LOAD_KG = 70.0


def rnd(x, n=5):
    """🔢️ Rounds a number for the document."""
    r = round(float(x), n)
    return 0.0 if r == 0 else r


def rail_v(u):
    """📏️ Height of the rail axis above the axle between the handle bend and the axle."""
    return 0.06 - 0.34615 * u


def rail_w(u):
    """↔️ Lateral position of the left rail axis between the handle bend and the axle."""
    return 0.085 + 0.195 * (-u / 0.78)


def tray_local(p):
    """🧭️ Axle coordinates to the frame of the tray bone (along the floor, normal to it, lateral)."""
    du, dv = p[0] - FLOOR_REAR[0], p[1] - FLOOR_REAR[1]
    return (du * CA - dv * SA, du * SA + dv * CA) + tuple(p[2:])


def rot(p, deg):
    """🔄️ Turns a point of the sagittal plane about the origin."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c)


def lerp(a, b, t):
    """➗️ Linear interpolation of two tuples."""
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(len(a)))


# ---------------------------------------------------------------- solids

def base(sid, bone, material, role="body", tone=None, **flags):
    """🧱️ The common members of a solid."""
    s = {"id": sid, "bone": bone, "material": material, "role": role, "tone": TONE[material] if tone is None else tone}
    s.update({k: v for k, v in flags.items() if v})
    return s


def capsule(sid, bone, p0, p1, r, material, role="body", **flags):
    """💊️ A round bar between two points."""
    return {**base(sid, bone, material, role, **flags), "kind": "capsule", "p0": [rnd(c) for c in p0], "p1": [rnd(c) for c in p1], "r0": r, "r1": r}


def box(sid, bone, size, at, material, role="detail", **flags):
    """📦️ A box centred at a point."""
    return {**base(sid, bone, material, role, **flags), "kind": "box", "size": [rnd(c) for c in size], "transform": {"translation": [rnd(c) for c in at]}}


def ellipsoid(sid, bone, radii, at, material, role="detail", **flags):
    """🥚️ An ellipsoid centred at a point."""
    return {**base(sid, bone, material, role, **flags), "kind": "ellipsoid", "radii": [rnd(c) for c in radii], "transform": {"translation": [rnd(c) for c in at]}}


def revolve(sid, bone, profile, material, role="body", origin=(0, 0, 0), **flags):
    """🌀️ A body of revolution about the lateral axis through `origin`."""
    return {**base(sid, bone, material, role, **flags), "kind": "revolve", "profile": [[rnd(a), rnd(b)] for a, b in profile], "axis": [0, 0, 1], "origin": [rnd(c) for c in origin]}


def chain(prefix, bone, points, r, material, **flags):
    """⛓️ A bent tube as capsules through the given points; the shared end spheres are the bends."""
    return [capsule(f"{prefix}-{i}", bone, points[i], points[i + 1], r, material, **flags) for i in range(len(points) - 1)]


def ring(front, rear, half_width, corner, n_long, n_short, n_corner, grow=0.0, lift=0.0):
    """⭕️ A rounded rectangle in the plane through the sagittal points `front` and `rear` and the lateral axis, counter-clockwise seen from above."""
    ex, ey = front[0] - rear[0], front[1] - rear[1]
    length = math.hypot(ex, ey)
    ex, ey = ex / length, ey / length
    nx, ny = -ey, ex
    a, b = length / 2 + grow, half_width + grow
    r = max(corner + grow, 0.004)
    cu, cv = (front[0] + rear[0]) / 2 + nx * lift, (front[1] + rear[1]) / 2 + ny * lift
    flat = []
    for k in range(n_short):
        flat.append((a, -(b - r) + 2 * (b - r) * k / n_short))
    for k in range(n_corner):
        t = math.pi / 2 * k / n_corner
        flat.append((a - r + r * math.cos(t), b - r + r * math.sin(t)))
    for k in range(n_long):
        flat.append((a - r - 2 * (a - r) * k / n_long, b))
    for k in range(n_corner):
        t = math.pi / 2 * (1 + k / n_corner)
        flat.append((-(a - r) + r * math.cos(t), b - r + r * math.sin(t)))
    for k in range(n_short):
        flat.append((-a, b - r - 2 * (b - r) * k / n_short))
    for k in range(n_corner):
        t = math.pi / 2 * (2 + k / n_corner)
        flat.append((-(a - r) + r * math.cos(t), -(b - r) + r * math.sin(t)))
    for k in range(n_long):
        flat.append((-(a - r) + 2 * (a - r) * k / n_long, -b))
    for k in range(n_corner):
        t = math.pi / 2 * (3 + k / n_corner)
        flat.append((a - r + r * math.cos(t), -(b - r) + r * math.sin(t)))
    return [(cu + x * ex, cv + x * ey, z) for x, z in flat]


def wall(t):
    """📐️ Front point, rear point, half width and corner radius of the tray wall at the share `t` of its height."""
    return lerp(FLOOR_FRONT, RIM_FRONT, t), lerp(FLOOR_REAR, RIM_REAR, t), 0.22 + 0.11 * t, 0.06 + 0.03 * t


def signed_volume(vertices, triangles):
    """🧮️ Signed volume of a closed triangle mesh."""
    total = 0.0
    for a, b, c in triangles:
        p, q, r = vertices[a], vertices[b], vertices[c]
        total += p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0])
    return total / 6


def area_of(vertices, triangles):
    """📐️ Surface area of a triangle mesh."""
    total = 0.0
    for a, b, c in triangles:
        p, q, r = vertices[a], vertices[b], vertices[c]
        e1 = [q[i] - p[i] for i in range(3)]
        e2 = [r[i] - p[i] for i in range(3)]
        total += 0.5 * math.sqrt((e1[1] * e2[2] - e1[2] * e2[1]) ** 2 + (e1[2] * e2[0] - e1[0] * e2[2]) ** 2 + (e1[0] * e2[1] - e1[1] * e2[0]) ** 2)
    return total


def skin(rings, close_start=True, close_end=True, turn=None):
    """🧵️ A closed mesh through consecutive rings of equal point count, with a fan at each end, oriented outward; from ring `turn` on the quads are split along their other diagonal, so that an inner skin running back down splits like the outer skin beside it."""
    n = len(rings[0])
    vertices = [p for r in rings for p in r]
    triangles = []
    for i in range(len(rings) - 1):
        for k in range(n):
            a, b = i * n + k, i * n + (k + 1) % n
            c, d = (i + 1) * n + (k + 1) % n, (i + 1) * n + k
            triangles += [(a, b, d), (b, c, d)] if turn is not None and i >= turn else [(a, b, c), (a, c, d)]
    for end, ringi in ((close_start, 0), (close_end, len(rings) - 1)):
        if not end:
            continue
        centre = tuple(sum(p[i] for p in rings[ringi]) / n for i in range(3))
        vertices.append(centre)
        ci = len(vertices) - 1
        for k in range(n):
            a, b = ringi * n + k, ringi * n + (k + 1) % n
            triangles.append((ci, b, a) if ringi == 0 else (ci, a, b))
    if signed_volume(vertices, triangles) < 0:
        triangles = [(a, c, b) for a, b, c in triangles]
    return vertices, triangles


def polyhedron(sid, bone, vertices, triangles, material, to_local=None, **flags):
    """🪨️ A closed triangle mesh, written in the frame of its bone."""
    local = [to_local(p) if to_local else p for p in vertices]
    if signed_volume(local, triangles) < 0:
        triangles = [(a, c, b) for a, b, c in triangles]
    return {**base(sid, bone, material, **flags), "kind": "polyhedron", "vertices": [[rnd(c, 6) for c in p] for p in local], "triangles": [list(t) for t in triangles]}


def dent(p, centre, radius, push):
    """🔨️ Moves a point by `push` with a smooth falloff around `centre`."""
    d = math.dist(p, centre)
    if d >= radius:
        return p
    f = math.cos(math.pi / 2 * d / radius) ** 2
    return tuple(p[i] + push[i] * f for i in range(3))


# ---------------------------------------------------------------- the tray per scale

DENT_AT = (-0.27, 0.335, -0.275)
LIP_AT = (0.27, 0.48, 0.0)
WALL_MM = 0.0012


def tray_50():
    """🛁️ The tray at 1:50: 1.2 mm shell with the rounded floor edge, the rolled rim bead, the dent in the right wall and the bent front lip."""
    counts = (10, 6, 5)
    outer = [ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts, grow=-0.022)]
    for t in (0.07, 0.2, 0.33, 0.46, 0.59, 0.72, 0.85, 0.955):
        f, b, w, c = wall(t)
        outer.append(ring(f, b, w, c, *counts))
    f, b, w, c = wall(1.0)
    bead = [ring(f, b, w, c, *counts, grow=0.006, lift=-0.014), ring(f, b, w, c, *counts, grow=0.011, lift=-0.008), ring(f, b, w, c, *counts, grow=0.009, lift=-0.001), ring(f, b, w, c, *counts, grow=0.003, lift=0.003)]
    inner = [ring(f, b, w, c, *counts, grow=-WALL_MM, lift=0.0)]
    for t in (0.85, 0.72, 0.59, 0.46, 0.33, 0.2, 0.07):
        f, b, w, c = wall(t)
        inner.append(ring(f, b, w, c, *counts, grow=-WALL_MM))
    inner.append(ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts, grow=-0.022 - WALL_MM, lift=WALL_MM))
    rings = outer + bead + inner

    def worn(p):
        q = dent(p, DENT_AT, 0.13, (0.0, -0.004, 0.022))
        return dent(q, LIP_AT, 0.16, (-0.012, -0.014, 0.0))

    rings = [[worn(p) for p in r] for r in rings]
    return rings, len(outer) + len(bead)


def tray_100():
    """🛁️ The tray at 1:100: shell with the floor edge, one mid ring and a 16 mm rim roll; the dent and the bent lip are below 15 mm."""
    counts = (4, 3, 3)
    outer = [ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts, grow=-0.02)]
    for t in (0.08, 0.52, 0.95):
        f, b, w, c = wall(t)
        outer.append(ring(f, b, w, c, *counts))
    f, b, w, c = wall(1.0)
    lip = [ring(f, b, w, c, *counts, grow=0.011, lift=-0.012), ring(f, b, w, c, *counts, grow=0.008, lift=0.003)]
    inner = [ring(f, b, w, c, *counts, grow=-WALL_MM)]
    for t in (0.52, 0.08):
        f, b, w, c = wall(t)
        inner.append(ring(f, b, w, c, *counts, grow=-WALL_MM))
    inner.append(ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts, grow=-0.02 - WALL_MM, lift=WALL_MM))
    return outer + lip + inner, len(outer) + len(lip)


def tray_200():
    """🛁️ The tray at 1:200: floor and rim outline joined by plane walls, still a shell so that the plan shows the hollow."""
    counts = (2, 1, 2)
    f, b, w, c = wall(1.0)
    outer = [ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts), ring(f, b, w, c, *counts, grow=0.008, lift=0.003)]
    inner = [ring(f, b, w, c, *counts, grow=-WALL_MM, lift=0.003), ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.06, *counts, grow=-WALL_MM, lift=WALL_MM)]
    return outer + inner, len(outer)


def tray_500():
    """🛁️ The tray at 1:500: one closed eight-sided mass from the floor to the rim."""
    counts = (1, 1, 1)
    f, b, w, c = wall(1.0)
    return [ring(FLOOR_FRONT, FLOOR_REAR, 0.22, 0.075, *counts), ring(f, b, w, 0.09, *counts, grow=0.008, lift=0.003)], 2


TRAY = {50: tray_50, 100: tray_100, 200: tray_200, 500: tray_500}


def tray_solid(scale):
    """🪣️ The tray polyhedron of one scale in the frame of the tray bone, with its rings in axle coordinates and the count of outer rings."""
    rings, n_outer = TRAY[scale]()
    vertices, triangles = skin(rings, turn=n_outer if scale != 500 else None)
    return polyhedron("tray-shell", "tray", vertices, triangles, STEEL, to_local=tray_local), rings, n_outer


def tray_measures():
    """⚖️ Outer skin area, total area, capacity and sheet centroid of the 1:50 tray."""
    rings, n_outer = tray_50()
    vertices, triangles = skin(rings, turn=n_outer)
    outer_v, outer_t = skin(rings[:n_outer], close_end=False)
    outer_area = area_of(outer_v, outer_t)
    f, b, w, c = wall(1.0)
    inner_v, inner_t = skin(rings[n_outer:])
    capacity = abs(signed_volume(inner_v, inner_t))
    cx = cy = total = 0.0
    for a, bb, cc in outer_t:
        p, q, r = outer_v[a], outer_v[bb], outer_v[cc]
        ar = area_of([p, q, r], [(0, 1, 2)])
        cx += ar * (p[0] + q[0] + r[0]) / 3
        cy += ar * (p[1] + q[1] + r[1]) / 3
        total += ar
    return outer_area, area_of(vertices, triangles), capacity, (cx / total, cy / total)


# ---------------------------------------------------------------- the frame per scale

G0 = {+1: (-1.16, 0.362, 0.302), -1: (-1.16, 0.38, -0.29)}
G1 = {+1: (-0.78, 0.33, 0.29), -1: (-0.78, 0.33, -0.29)}
BOW_U = 0.268
SPATIAL = ("tray", "chassis", "axle")
RING_FLAT = 0.012
LINE_D = 0.002


def side(s, p):
    """🪞️ A point of the left side mirrored to the side `s`."""
    return (p[0], p[1], s * p[2])


def leg_points(s):
    """🦵️ The U of one leg: rear top under the rail, the two ends of the foot, front top under the rail."""
    return [side(s, (-0.64, rail_v(-0.64) - 0.029, rail_w(-0.64))), side(s, (-0.585, -R_TYRE + R_LEG, 0.245)), side(s, (-0.455, -R_TYRE + R_LEG, 0.215)), side(s, (-0.36, rail_v(-0.36) - 0.029, rail_w(-0.36)))]


def strut_points(s):
    """📐️ One front strut from the rail beside the wheel up to the tray front wall."""
    d = (RIM_FRONT[0] - FLOOR_FRONT[0], RIM_FRONT[1] - FLOOR_FRONT[1])
    length = math.hypot(*d)
    n = (d[1] / length, -d[0] / length)
    at = lerp(FLOOR_FRONT, RIM_FRONT, (0.13 - FLOOR_FRONT[0]) / d[0])
    return [side(s, (0.06, 0.06, 0.085)), side(s, (at[0] + n[0] * 0.012, at[1] + n[1] * 0.012, 0.12))]


def names(solids):
    """🏷️ The ids of solids."""
    return [s["id"] for s in solids]


def frame_50():
    """🔩️ The frame at 1:50: every tube with its bends, legs, bent brace rod, struts, axle brackets, axle with nuts, bolts, grips and tape."""
    parts = {}
    for s, n in ((+1, "l"), (-1, "r")):
        parts[f"handle-{n}"] = chain(f"handle-{n}", "chassis", [G0[s], G1[s], side(s, (0.0, 0.06, 0.085))], R_RAIL, FRAME)
        parts[f"nose-{n}"] = chain(f"nose-{n}", "chassis", [side(s, (0.0, 0.06, 0.085)), side(s, (0.235, 0.06, 0.085)), side(s, (BOW_U, 0.06, 0.052))], R_RAIL, FRAME)
        parts[f"leg-{n}"] = chain(f"leg-{n}", "chassis", leg_points(s), R_LEG, FRAME)
        parts[f"strut-{n}"] = chain(f"strut-{n}", "chassis", strut_points(s), R_STRUT, FRAME)
        parts[f"bracket-{n}"] = [box(f"bracket-{n}", "chassis", (0.04, 0.08, 0.008), (0.0, 0.02, s * 0.085), FRAME, role="body")]
        direction = [G1[s][i] - G0[s][i] for i in range(3)]
        length = math.sqrt(sum(c * c for c in direction))
        direction = [c / length for c in direction]
        along = lambda d: tuple(G0[s][i] + direction[i] * d for i in range(3))
        parts[f"grip-{n}"] = [capsule(f"grip-{n}", "chassis", along(0.0), along(0.115), 0.019, GRIP)]
        tapes = ((0.004, 0.05), (0.085, 0.125)) if s > 0 else ((0.01, 0.04), (0.1, 0.122))
        parts[f"tape-{n}"] = [capsule(f"tape-{n}-{i}", "chassis", along(a), along(b), 0.0225, GRIP, role="detail", tone=0.3) for i, (a, b) in enumerate(tapes)]
        bolts = [ellipsoid(f"leg-bolt-{n}-{i}", "chassis", (0.008, 0.006, 0.008), side(s, (u, rail_v(u) + 0.017, rail_w(u))), FRAME, tone=0.25) for i, u in enumerate((-0.64, -0.36))]
        bolts += [ellipsoid(f"tray-bolt-{n}-{i}", "chassis", (0.009, 0.006, 0.009), side(s, (u, rail_v(u) + 0.0155 / CA + 0.002, rail_w(u))), FRAME, tone=0.25) for i, u in enumerate((-0.4, -0.25))]
        parts[f"bolts-{n}"] = bolts
    parts["bow"] = [capsule("bow-cross", "chassis", (BOW_U, 0.06, 0.052), (BOW_U, 0.06, -0.052), R_RAIL, FRAME)]
    brace_l = lerp(leg_points(+1)[0], leg_points(+1)[1], 0.69)
    brace_r = lerp(leg_points(-1)[0], leg_points(-1)[1], 0.69)
    parts["brace"] = chain("brace", "chassis", [brace_l, (brace_l[0] + 0.014, brace_l[1] - 0.012, 0.03), brace_r], R_ROD, FRAME, slender=True)
    parts["axle"] = [capsule("axle-rod", "axle", (0, 0, -0.088), (0, 0, 0.088), 0.01, FRAME, tone=0.28)]
    parts["nuts"] = [revolve(f"axle-nut-{n}", "axle", [(s * 0.09, 0.0), (s * 0.09, 0.015), (s * 0.102, 0.015), (s * 0.102, 0.0)][:: s], FRAME, role="detail", tone=0.25) for s, n in ((+1, "l"), (-1, "r"))]
    return parts


def frame_100():
    """🔩️ The frame at 1:100: tubes with the handle bend and a mitred nose, legs, struts, brackets thickened to 15 mm, axle and plain grips."""
    parts = {}
    for s, n in ((+1, "l"), (-1, "r")):
        parts[f"handle-{n}"] = chain(f"handle-{n}", "chassis", [G0[s], G1[s], side(s, (0.0, 0.06, 0.085))], R_RAIL, FRAME)
        parts[f"nose-{n}"] = chain(f"nose-{n}", "chassis", [side(s, (0.0, 0.06, 0.085)), side(s, (BOW_U, 0.06, 0.07))], R_RAIL, FRAME)
        parts[f"leg-{n}"] = chain(f"leg-{n}", "chassis", leg_points(s), R_LEG, FRAME)
        parts[f"strut-{n}"] = chain(f"strut-{n}", "chassis", strut_points(s), R_STRUT, FRAME)
        parts[f"bracket-{n}"] = [box(f"bracket-{n}", "chassis", (0.04, 0.08, 0.015), (0.0, 0.02, s * 0.085), FRAME, role="body")]
        d = [G1[s][i] - G0[s][i] for i in range(3)]
        parts[f"grip-{n}"] = [capsule(f"grip-{n}", "chassis", G0[s], tuple(G0[s][i] + d[i] * 0.3 for i in range(3)), 0.019, GRIP)]
    parts["bow"] = [capsule("bow-cross", "chassis", (BOW_U, 0.06, 0.07), (BOW_U, 0.06, -0.07), R_RAIL, FRAME)]
    parts["axle"] = [capsule("axle-rod", "axle", (0, 0, -0.09), (0, 0, 0.09), 0.01, FRAME, tone=0.28)]
    return parts


def frame_200():
    """🔩️ The frame at 1:200: 32 mm tubes at their true section, V legs and struts drawn 30 mm thick, a 30 mm axle that takes the brackets in."""
    parts = {}
    for s, n in ((+1, "l"), (-1, "r")):
        g0 = (-1.16, 0.37 if s > 0 else 0.38, s * 0.29)
        parts[f"handle-{n}"] = chain(f"handle-{n}", "chassis", [g0, G1[s], side(s, (0.0, 0.06, 0.085))], R_RAIL, FRAME)
        parts[f"nose-{n}"] = chain(f"nose-{n}", "chassis", [side(s, (0.0, 0.06, 0.085)), side(s, (BOW_U, 0.06, 0.085))], R_RAIL, FRAME)
        parts[f"leg-{n}"] = chain(f"leg-{n}", "chassis", [side(s, (-0.64, 0.25, 0.245)), side(s, (-0.52, -0.185, 0.23)), side(s, (-0.36, 0.155, 0.175))], 0.015, FRAME)
        parts[f"strut-{n}"] = chain(f"strut-{n}", "chassis", [side(s, (0.06, 0.06, 0.085)), side(s, (0.135, 0.355, 0.12))], 0.015, FRAME)
        parts[f"grip-{n}"] = [capsule(f"grip-{n}", "chassis", g0, lerp(g0, G1[s], 0.3), 0.019, GRIP)]
        parts[f"bracket-{n}"] = [box(f"bracket-{n}", "chassis", (0.04, 0.08, 0.03), (0.0, 0.02, s * 0.085), FRAME, role="body")]
    parts["bow"] = [capsule("bow-cross", "chassis", (BOW_U, 0.06, 0.085), (BOW_U, 0.06, -0.085), R_RAIL, FRAME)]
    parts["axle"] = [capsule("axle-rod", "axle", (0, 0, -0.085), (0, 0, 0.085), 0.015, FRAME, tone=0.28)]
    return parts


def frame_500():
    """🔩️ The frame at 1:500: one 75 mm bar per side from the grip to the axle, its last 0.16 m the grip, and one 75 mm leg per side."""
    parts = {}
    for s, n in ((+1, "l"), (-1, "r")):
        g0, a = (-1.1225, 0.37, s * 0.29), (0.0, 0.07, s * 0.115)
        mid = lerp(g0, a, 0.14)
        parts[f"handle-{n}"] = [capsule(f"handle-{n}-0", "chassis", mid, a, 0.0375, FRAME)]
        parts[f"grip-{n}"] = [capsule(f"grip-{n}", "chassis", g0, mid, 0.0375, GRIP)]
        parts[f"leg-{n}"] = [capsule(f"leg-{n}-0", "chassis", (-0.52, 0.19, s * 0.2), (-0.52, -R_TYRE + 0.0375, s * 0.23), 0.0375, FRAME)]
    parts["axle"] = [capsule("axle-rod", "axle", (0, 0, -0.085), (0, 0, 0.085), 0.0375, FRAME, tone=0.28)]
    return parts


FRAME_OF = {50: frame_50, 100: frame_100, 200: frame_200, 500: frame_500}


# ---------------------------------------------------------------- the wheel per scale

def wheel_50():
    """🛞️ The wheel at 1:50: 4.00-8 tyre with rounded shoulders, pressed steel rim with flanges and dished disc, hub and valve."""
    tyre = [(-0.042, 0.104), (-0.05, 0.128), (-0.05, 0.168), (-0.043, 0.186), (-0.028, 0.197), (0.0, 0.2), (0.028, 0.197), (0.043, 0.186), (0.05, 0.168), (0.05, 0.128), (0.042, 0.104), (-0.042, 0.104)]
    rim = [(-0.046, 0.114), (-0.04, 0.114), (-0.04, 0.1), (0.04, 0.1), (0.04, 0.114), (0.046, 0.114), (0.046, 0.09), (0.014, 0.074), (0.014, 0.024), (-0.014, 0.024), (-0.014, 0.074), (-0.046, 0.09), (-0.046, 0.114)]
    hub = [(-0.045, 0.0), (-0.045, 0.025), (0.045, 0.025), (0.045, 0.0)]
    return {"tyre": [revolve("tyre", "wheel", tyre, RUBBER)], "rim": [revolve("rim", "wheel", rim, RIM)], "hub": [revolve("hub", "wheel", hub, RIM, tone=0.4)], "valve": [capsule("valve", "wheel", (0.0, 0.1, -0.02), (0.0, 0.085, -0.04), 0.004, RUBBER, role="detail")]}


def wheel_100():
    """🛞️ The wheel at 1:100: tyre with one shoulder facet, rim disc and hub as one turned centre."""
    tyre = [(-0.044, 0.105), (-0.05, 0.17), (-0.03, 0.2), (0.03, 0.2), (0.05, 0.17), (0.044, 0.105), (-0.044, 0.105)]
    centre = [(-0.045, 0.0), (-0.045, 0.028), (-0.02, 0.04), (-0.02, 0.09), (-0.044, 0.105), (0.044, 0.105), (0.02, 0.09), (0.02, 0.04), (0.045, 0.028), (0.045, 0.0)]
    return {"tyre": [revolve("tyre", "wheel", tyre, RUBBER)], "rim": [revolve("rim", "wheel", centre, RIM)]}


def wheel_200():
    """🛞️ The wheel at 1:200: a tyre ring with chamfered tread and a flat centre disc."""
    tyre = [(-0.05, 0.11), (-0.05, 0.175), (-0.025, 0.2), (0.025, 0.2), (0.05, 0.175), (0.05, 0.11), (-0.05, 0.11)]
    centre = [(-0.035, 0.0), (-0.035, 0.11), (0.035, 0.11), (0.035, 0.0)]
    return {"tyre": [revolve("tyre", "wheel", tyre, RUBBER)], "rim": [revolve("rim", "wheel", centre, RIM)]}


def wheel_500():
    """🛞️ The wheel at 1:500: a square tyre ring 0.10 m wide around a 0.08 m centre disc."""
    tyre = [(-0.05, 0.11), (-0.05, 0.2), (0.05, 0.2), (0.05, 0.11), (-0.05, 0.11)]
    centre = [(-0.04, 0.0), (-0.04, 0.11), (0.04, 0.11), (0.04, 0.0)]
    return {"tyre": [revolve("tyre", "wheel", tyre, RUBBER)], "rim": [revolve("rim", "wheel", centre, RIM)]}


WHEEL_OF = {50: wheel_50, 100: wheel_100, 200: wheel_200, 500: wheel_500}


# ---------------------------------------------------------------- masses

def tube_mass(points, kg_m):
    """⚖️ Mass and centroid of a tube run through points."""
    kg = cx = cy = 0.0
    for a, b in zip(points, points[1:]):
        m = math.dist(a, b) * kg_m
        kg += m
        cx += m * (a[0] + b[0]) / 2
        cy += m * (a[1] + b[1]) / 2
    return kg, cx, cy


def masses():
    """⚖️ Bone masses from section times length times density (tubes by their metre weight), with the centres in axle coordinates."""
    kg = cx = cy = 0.0
    runs = []
    for s in (+1, -1):
        runs.append(([G0[s], G1[s], side(s, (0.0, 0.06, 0.085)), side(s, (0.235, 0.06, 0.085)), side(s, (BOW_U, 0.06, 0.052))], KG_M["rail"]))
        runs.append((leg_points(s), KG_M["leg"]))
        runs.append((strut_points(s), KG_M["strut"]))
    runs.append(([(BOW_U, 0.06, 0.052), (BOW_U, 0.06, -0.052)], KG_M["rail"]))
    runs.append(([lerp(leg_points(+1)[0], leg_points(+1)[1], 0.69), lerp(leg_points(-1)[0], leg_points(-1)[1], 0.69)], KG_M["rod"]))
    for points, kg_m in runs:
        m, mx, my = tube_mass(points, kg_m)
        kg, cx, cy = kg + m, cx + mx, cy + my
    extras = [(2 * 0.04 * 0.08 * 0.008 * 7850, 0.0, 0.02), (0.14, -1.1, 0.37), (0.26, -0.41, 0.2)]
    for m, x, y in extras:
        kg, cx, cy = kg + m, cx + m * x, cy + m * y
    outer_area, total_area, capacity, centroid = tray_measures()
    tray_kg = outer_area * 0.001 * 7850 + 0.65
    return {"chassis": (kg, cx / kg, cy / kg), "tray": (tray_kg, centroid[0], centroid[1]), "wheel": (3.5, 0.0, 0.0), "axle": (0.19 * math.pi * 0.01 ** 2 * 7850 + 0.07, 0.0, 0.0)}, outer_area, total_area, capacity


# ---------------------------------------------------------------- 2D

def to_view(view, bone, p):
    """🗺️ A point in axle coordinates as a 2D point of a view: bone-local in the side elevation, lateral and height in the front, ahead and lateral in the plan."""
    if view == "elevation":
        q = tray_local(p) if bone == "tray" else p
        return [rnd(q[0]), rnd(q[1])]
    if view == "front":
        return [rnd(p[2]), rnd(p[1] + AY)]
    return [rnd(p[0] + AX), rnd(p[2])]


def depth(view, solids_or_point):
    """🎚️ Paint order from the position along the view axis: the nearer part is painted later."""
    if isinstance(solids_or_point, tuple):
        c = solids_or_point
    else:
        pts = []
        for s in solids_or_point:
            if s["kind"] == "capsule":
                pts += [s["p0"], s["p1"]]
            elif s["kind"] in ("box", "ellipsoid"):
                pts.append(s["transform"]["translation"])
            elif s["kind"] == "revolve":
                pts.append([0, 0, sum(a for a, _ in s["profile"]) / len(s["profile"])])
        c = [sum(p[i] for p in pts) / len(pts) for i in range(3)]
    return rnd({"elevation": 10 - 10 * c[2], "front": 10 + 10 * c[0], "plan": 10 + 10 * c[1]}[view], 3)


def body_shape(sid, bone, solids, material, view, z, role="body", tone=None):
    """🧊️ A filled part drawn as the outline its body solids cast in the view."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": TONE[material] if tone is None else tone, "kind": "body", "of": names(solids), "region": REGION[material], "material": material}


def local(bone, p):
    """🧲️ A point in axle coordinates in the frame of its bone (the tray bone lies along the floor, every other bone rests in axle coordinates)."""
    return tray_local(p) if bone == "tray" else tuple(p)


def stroke(sid, bone, view, points, z, role="detail", closed=False, tone=0.2):
    """✏️ A drawn line through 3D points of the part's surface. In the side elevation it is a polyline in the plane of its bone; in the front and the plan a line on the tray, the chassis or the tyre keeps its place on the body in every pose: a closed ring that lies in a plane normal to its bone is that ring swept 1 mm along the normal, an open line is a thread of 2 mm lofted through its points."""
    common = {"bone": bone, "role": role, "z": z, "filled": False, "tone": tone}
    if view == "elevation" or bone not in SPATIAL:
        return [{"id": sid, **common, "kind": "poly", "points": [to_view(view, bone, p) for p in points], "closed": closed}]
    q = [local(bone, p) for p in points]
    if closed:
        v = sum(p[1] for p in q) / len(q)
        assert view == "plan" and max(abs(p[1] - v) for p in q) < RING_FLAT, (sid, max(abs(p[1] - v) for p in q))
        return [{"id": sid, **common, "kind": "poly", "points": [[rnd(p[0]), rnd(p[2])] for p in q], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": rnd(v - 0.0005), "z1": rnd(v + 0.0005)}}]
    return [{"id": sid, **common, "kind": "loft", "sections": [{"at": [rnd(c) for c in p], "rx": LINE_D / 2, "ry": LINE_D / 2} for p in q]}]


def on_floor(u, w, lift=0.0015):
    """🧹️ The point of the inner tray floor at the forward position `u` (axle coordinates) and the lateral position `w`, `lift` above the floor line."""
    along = (u - FLOOR_REAR[0] - lift * SA) / CA
    return (u, FLOOR_REAR[1] - along * SA + lift * CA, w)


def on_wall(u, w, out=-0.002):
    """🧗️ The point of the front tray wall at the forward position `u` (axle coordinates) and the lateral position `w`, `out` in front of the wall line (negative: on the inner face)."""
    d = (RIM_FRONT[0] - FLOOR_FRONT[0], RIM_FRONT[1] - FLOOR_FRONT[1])
    length = math.hypot(*d)
    at = lerp(FLOOR_FRONT, RIM_FRONT, (u - FLOOR_FRONT[0]) / d[0])
    return (at[0] + out * d[1] / length, at[1] - out * d[0] / length, w)


def on_tyre(v, w):
    """🛞️ The point of the front of the tread at the height `v` above the axle and the lateral position `w`: the tread is crowned, 0.2 m at its middle and 10 mm less at its shoulders. The tread reads the same at every turn of the wheel, so its lines rest on the axle."""
    r = R_TYRE - 0.01 * (w / 0.046) ** 2
    return (math.sqrt(r * r - v * v), v, w)


FRONT_RUST = {50: ((0.07, 0.17), (0.3, 0.19), (0.62, 0.215), (0.94, 0.238)), 100: ((0.08, 0.17), (0.5, 0.205), (0.93, 0.236))}


def circle(c, r, n, axis="w", a0=0.0, a1=2 * math.pi):
    """⭕️ Points of a circle or arc about the lateral axis through `c`."""
    return [(c[0] + r * math.cos(a0 + (a1 - a0) * k / n), c[1] + r * math.sin(a0 + (a1 - a0) * k / n), c[2]) for k in range(n + (0 if a1 - a0 >= 2 * math.pi - 1e-9 else 1))]


def half(r, s):
    """✂️ The points of a ring on the side `s` (left +, right -), in order along the ring."""
    n = len(r)
    start = next(i for i in range(n) if r[i][2] * s <= 1e-9 and r[(i + 1) % n][2] * s > 1e-9)
    out = []
    for k in range(1, n + 1):
        p = r[(start + k) % n]
        if p[2] * s <= 1e-9:
            break
        out.append(p)
    return out


def drawings(scale, tray, rings, n_outer, frame, wheel):
    """🖼️ The three drawings of one scale: every part as the outline of its own solids, the lines of use and construction drawn over them."""
    views = {}
    for view in ("elevation", "front", "plan"):
        shapes = []
        tray_z = {"elevation": 10.0, "front": 8.5, "plan": 14.0}[view]
        shapes.append(body_shape("tray", "tray", [tray], STEEL, view, tray_z))
        for key, solids in frame.items():
            first = solids[0]
            minor = key.startswith(("bolts", "tape", "nuts"))
            z = depth(view, solids) + (0.3 if minor else 0.2 if key.startswith("grip") else 0.0)
            shapes.append(body_shape(key, first["bone"], solids, first["material"], view, rnd(z, 3), role="detail" if minor else "body", tone=first["tone"]))
        wz = {"elevation": 9.6, "front": 11.0, "plan": 11.5}[view]
        shapes.append(body_shape("tyre", "wheel", wheel["tyre"], RUBBER, view, wz))
        shapes.append(body_shape("rim", "wheel", wheel["rim"], RIM, view, wz + 0.05))
        if "hub" in wheel:
            shapes.append(body_shape("hub", "wheel", wheel["hub"], RIM, view, wz + 0.1, role="detail", tone=0.4))
        if "valve" in wheel:
            shapes.append(body_shape("valve", "wheel", wheel["valve"], RUBBER, view, wz + 0.15, role="detail"))
        shapes += lines(scale, view, rings, n_outer, tray_z, wz - 0.2)
        shapes.sort(key=lambda s: s["z"])
        views[view] = shapes
    return views


def lines(scale, view, rings, n_outer, tray_z, wz):
    """🖊️ The hand-drawn lines of one view and scale: rim bead, creases, dent, rust, crust, tread, rim and tape."""
    out = []
    z = tray_z + 0.4
    if scale == 500:
        return out
    top_inner = rings[n_outer]
    floor_inner = rings[-1]
    if scale == 50:
        under_bead = rings[8]
        if view == "elevation":
            out += stroke("rim-bead", "tray", view, half(under_bead, -1), z)
            out += stroke("dent-edge", "tray", view, [dent((DENT_AT[0] + 0.085 * math.cos(a), DENT_AT[1] + 0.06 * math.sin(a), DENT_AT[2]), DENT_AT, 0.13, (0, -0.004, 0.022)) for a in [0.5 + k * math.pi / 8 for k in range(12)]], z, role="texture")
            out += stroke("dent-crease-0", "tray", view, [(-0.33, 0.35, -0.27), (-0.275, 0.325, -0.25), (-0.215, 0.338, -0.27)], z, role="texture")
            out += stroke("dent-crease-1", "tray", view, [(-0.285, 0.372, -0.28), (-0.275, 0.325, -0.25), (-0.262, 0.29, -0.25)], z, role="texture")
            for i, (u, v, l) in enumerate(((-0.5, 0.43, 0.06), (-0.44, 0.435, 0.1), (-0.1, 0.44, 0.07), (0.02, 0.445, 0.11), (0.1, 0.45, 0.05), (0.17, 0.452, 0.08))):
                out += stroke(f"rust-run-{i}", "tray", view, [(u, v, -0.3), (u + 0.004, v - l * 0.5, -0.29), (u - 0.002, v - l, -0.28)], z, role="texture")
            out += stroke("lip-wear", "tray", view, [(0.2, 0.455, -0.3), (0.235, 0.438, -0.3), (0.262, 0.447, -0.3)], z, role="texture")
            out += stroke("scrape-0", "tray", view, [(-0.5, 0.3, -0.25), (-0.36, 0.25, -0.24)], z, role="texture")
            out += stroke("scrape-1", "tray", view, [(-0.14, 0.2, -0.24), (0.0, 0.3, -0.26)], z, role="texture")
            out += stroke("rim-flange", "wheel", view, circle((0, 0, -0.046), 0.114, 28), wz + 0.5, closed=True)
            out += stroke("rim-dish", "wheel", view, circle((0, 0, -0.03), 0.082, 24), wz + 0.5, closed=True)
            out += stroke("hub-cap", "wheel", view, circle((0, 0, -0.045), 0.025, 14), wz + 0.5, closed=True)
            for i in range(18):
                a = 2 * math.pi * i / 18
                out += stroke(f"tread-{i}", "wheel", view, [(0.188 * math.cos(a), 0.188 * math.sin(a), -0.04), (0.199 * math.cos(a + 0.06), 0.199 * math.sin(a + 0.06), -0.03)], wz + 0.5, role="texture")
            out += stroke("rim-rust", "wheel", view, circle((0, 0, -0.04), 0.1, 6, a0=3.6, a1=4.5), wz + 0.5, role="texture")
            for n, s in (("r", -1),):
                d = [G1[s][i] - G0[s][i] for i in range(3)]
                for i, f in enumerate((0.03, 0.055, 0.08, 0.255, 0.275)):
                    c = tuple(G0[s][k] + d[k] * f for k in range(3))
                    out += stroke(f"tape-turn-{n}-{i}", "chassis", view, [(c[0] - 0.004, c[1] + 0.021, c[2]), (c[0] + 0.004, c[1] - 0.021, c[2])], 14.0, role="texture")
            out += stroke("paint-chip-0", "chassis", view, [(-0.52, 0.228, -0.22), (-0.5, 0.236, -0.22), (-0.47, 0.21, -0.2), (-0.49, 0.218, -0.2)], 13.5, role="texture", closed=True)
            out += stroke("foot-wear", "chassis", view, [(-0.58, -0.178, -0.25), (-0.52, -0.176, -0.24), (-0.46, -0.178, -0.22)], 13.5, role="texture")
        if view == "front":
            fz = z
            out += stroke("rim-bead", "tray", view, rings[8][47:] + rings[8][:12], fz)
            knee = rings[1]
            out += stroke("floor-edge", "tray", view, knee[48:] + knee[:11], fz)
            for s, n in ((+1, "l"), (-1, "r")):
                out += stroke(f"corner-{n}", "tray", view, [side(s, (FLOOR_FRONT[0] - 0.02, FLOOR_FRONT[1] + 0.012, 0.165)), side(s, (0.04, 0.3, 0.215)), side(s, (0.215, 0.452, 0.265))], fz)
            for i, (w, v, l) in enumerate(((-0.2, 0.44, 0.09), (-0.11, 0.445, 0.05), (0.03, 0.43, 0.12), (0.14, 0.445, 0.07), (0.22, 0.44, 0.05))):
                out += stroke(f"rust-run-{i}", "tray", view, [(0.2, v, w), (0.15, v - l * 0.5, w + 0.004), (0.1, v - l, w - 0.003)], fz, role="texture")
            out += stroke("lip-kink-0", "tray", view, [(0.262, 0.452, -0.12), (0.25, 0.432, -0.06), (0.24, 0.42, 0.0)], fz, role="texture")
            out += stroke("lip-kink-1", "tray", view, [(0.24, 0.42, 0.0), (0.25, 0.436, 0.07), (0.262, 0.455, 0.125)], fz, role="texture")
            for i, v in enumerate((-0.15, -0.09, -0.03, 0.03, 0.09, 0.15)):
                out += stroke(f"tread-{i}", "axle", view, [on_tyre(v, -0.042), on_tyre(v + 0.012, -0.014), on_tyre(v, 0.014), on_tyre(v + 0.012, 0.042)], wz + 0.5, role="texture")
            out += stroke("mud-0", "axle", view, [on_tyre(-0.12, -0.046), on_tyre(-0.06, -0.046)], wz + 0.5, role="texture")
        if view == "plan":
            out += stroke("rim-inner", "chassis", view, top_inner, z, closed=True)
            out += stroke("floor-edge", "tray", view, floor_inner, z, closed=True)
            for i, k in enumerate((8, 23, 34, 49)):
                out += stroke(f"corner-{i}", "tray", view, [floor_inner[k], rings[-4][k], top_inner[k]], z)
            crust = [(-0.47, 0.03), (-0.4, 0.08), (-0.31, 0.06), (-0.27, 0.0), (-0.3, -0.07), (-0.39, -0.1), (-0.46, -0.05)]
            out += stroke("crust-0", "tray", view, [on_floor(u, w) for u, w in crust], z, role="texture", closed=True)
            out += stroke("crust-1", "tray", view, [on_floor(u, w) for u, w in ((-0.25, 0.09), (-0.22, 0.12), (-0.2, 0.08), (-0.23, 0.06))], z, role="texture", closed=True)
            for i, (u, w) in enumerate(((-0.42, -0.01), (-0.38, 0.03), (-0.34, -0.04), (-0.36, 0.0))):
                out += stroke(f"crust-grain-{i}", "tray", view, [on_floor(u, w), on_floor(u + 0.012, w + 0.006)], z, role="texture")
            out += stroke("dent-edge", "tray", view, [(-0.36, 0.4, -0.29), (-0.3, 0.36, -0.262), (-0.24, 0.36, -0.262), (-0.18, 0.4, -0.292)], z, role="texture")
            for i, (u0, w0, u1, w1) in enumerate(((-0.1, 0.1, 0.12, 0.16), (-0.08, -0.05, 0.16, -0.09), (0.0, 0.02, 0.2, 0.03))):
                out += stroke(f"scour-{i}", "tray", view, [on_wall(u0, w0), on_wall(u1, w1)], z, role="texture")
            for n, s in (("l", +1), ("r", -1)):
                d = [G1[s][i] - G0[s][i] for i in range(3)]
                for i, f in enumerate((0.03, 0.06, 0.09, 0.25, 0.28) if s > 0 else (0.04, 0.07, 0.27)):
                    c = tuple(G0[s][k] + d[k] * f for k in range(3))
                    out += stroke(f"tape-turn-{n}-{i}", "chassis", view, [(c[0] - 0.004, c[1] + 0.018, c[2] - 0.021), (c[0] + 0.004, c[1] + 0.018, c[2] + 0.021)], 13.6, role="texture")
    if scale == 100:
        if view == "elevation":
            out += stroke("rim-flange", "wheel", view, circle((0, 0, -0.044), 0.105, 20), wz + 0.5, closed=True)
            out += stroke("hub-cap", "wheel", view, circle((0, 0, -0.045), 0.028, 10), wz + 0.5, closed=True)
            out += stroke("dent-mark", "tray", view, [(-0.34, 0.35, -0.27), (-0.275, 0.318, -0.26), (-0.21, 0.34, -0.27)], z)
        if view == "front":
            out += stroke("floor-edge", "tray", view, [(FLOOR_FRONT[0], FLOOR_FRONT[1] + 0.012, -0.17), (FLOOR_FRONT[0], FLOOR_FRONT[1] + 0.012, 0.17)], z)
        if view == "plan":
            out += stroke("rim-inner", "chassis", view, top_inner, z, closed=True)
            out += stroke("floor-edge", "tray", view, floor_inner, z, closed=True)
    if scale == 200:
        if view == "plan":
            out += stroke("rim-inner", "chassis", view, top_inner, z, closed=True)
        if view == "elevation":
            out += stroke("rim-edge", "wheel", view, circle((0, 0, -0.05), 0.11, 12), wz + 0.3, closed=True)
        if view == "front":
            out += stroke("floor-edge", "tray", view, [(FLOOR_FRONT[0], FLOOR_FRONT[1], -0.18), (FLOOR_FRONT[0], FLOOR_FRONT[1], 0.18)], z)
    if scale in (50, 100) and view == "plan":
        floor = [tray_local(q) for q in floor_inner]
        out.append({"id": "floor-rust", "bone": "tray", "role": "detail", "z": tray_z + 0.2, "filled": True, "tone": 0.46, "kind": "poly", "points": [[rnd(q[0]), rnd(q[2])] for q in floor], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": rnd(floor[0][1]), "z1": rnd(floor[0][1] + 0.001)}, "region": "tray-steel", "material": STEEL, "hatch": "rust-stipple"})
    if scale in (50, 100) and view == "front":
        out.append({"id": "front-wall-rust", "bone": "tray", "role": "detail", "z": tray_z + 0.2, "filled": True, "tone": 0.52, "kind": "loft", "sections": [{"at": [rnd(c) for c in tray_local(on_wall(*lerp((FLOOR_FRONT[0], 0.0), (RIM_FRONT[0], 0.0), t), out=0.002))], "rx": 0.0008, "ry": ry, "exponent": 6} for t, ry in FRONT_RUST[scale]], "region": "tray-steel", "material": STEEL, "hatch": "rust-stipple"})
    return out


# ---------------------------------------------------------------- lists of a scale

def flat(parts):
    """📃️ Every solid of a part dictionary."""
    return [s for solids in parts.values() for s in solids]


def sphere(sid, bone, at, r, member):
    """⚫️ A mass marker."""
    return {**ellipsoid(sid, bone, (r, r, r), at, FRAME, tone=0.15), "member": member, "part": "mass"}


def volume_of(scale, mass):
    """🧊️ The authored volume of one scale with its body, thermal and structure lists and the drawings that show it."""
    tray, rings, n_outer = tray_solid(scale)
    frame, wheel = FRAME_OF[scale](), WHEEL_OF[scale]()
    body = [tray] + flat(frame) + flat(wheel)
    thermal = [{"id": f"th-{s['id']}", "of": s["id"], "region": REGION[s["material"]]} for s in body]
    feature = 0.15 * scale / 1000
    structure = []
    for s in body:
        sid = s["id"]
        if sid.startswith(("handle", "nose", "leg-l", "leg-r", "bow", "strut", "brace")):
            structure.append({"id": f"member-{sid}", "of": sid, "member": "chassis", "part": "member"})
        elif sid == "tray-shell":
            structure.append({"id": "member-tray", "of": sid, "member": "tray", "part": "member"})
        elif sid == "rim":
            structure.append({"id": "member-wheel", "of": sid, "member": "wheel", "part": "member"})
        elif sid == "tyre":
            structure.append({"id": "member-tyre", "of": sid, "member": "wheel", "part": "member"})
        elif sid == "axle-rod":
            structure.append({"id": "member-axle", "of": sid, "member": "axle", "part": "member"})
        elif sid.startswith(("bracket", "tray-bolt", "leg-bolt")) or sid == "hub":
            structure.append({"id": f"joint-{sid}", "of": sid, "member": "wheel" if sid == "hub" else "tray" if sid.startswith("tray-bolt") else "chassis", "part": "joint"})
    r = max(0.02, feature / 2)
    for bone, (kg, cx, cy) in mass.items():
        at = tray_local((cx, cy, 0.0)) if bone == "tray" else (cx, cy, 0.0)
        if bone == "chassis" and scale != 500:
            front = leg_points(-1)
            at = lerp(front[2], front[3], (cy - front[2][1]) / (front[3][1] - front[2][1]))
        if scale == 100:
            marker = ellipsoid(f"mass-{bone}", bone, (0.025, 0.035, 0.025), at, FRAME, tone=0.15)
        elif scale == 200:
            marker = box(f"mass-{bone}", bone, (0.05, 0.05, 0.06), at, FRAME, tone=0.15)
        else:
            marker = ellipsoid(f"mass-{bone}", bone, (r, r, r), at, FRAME, tone=0.15)
        structure.append({**marker, "member": bone, "part": "mass"})
    drawing = drawings(scale, tray, rings, n_outer, frame, wheel)
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": T.VOLUME_DECISIONS[scale]}, drawing


# ---------------------------------------------------------------- rig, anchors, poses, clips

def bow_low(tilt):
    """🎯️ The chassis-local point of the nose bow tube that is lowest at a chassis tilt."""
    d = rot((0.0, -1.0), -tilt)
    return (BOW_U + R_RAIL * d[0], 0.06 + R_RAIL * d[1])


def tip_angle():
    """📐️ The chassis tilt at which the nose bow meets the ground while the wheel still stands."""
    radius = math.hypot(BOW_U, 0.06)
    phi0 = math.degrees(math.atan2(0.06, BOW_U))
    return math.degrees(math.asin((-R_TYRE + R_RAIL) / radius)) - phi0


def stored_state():
    """🧍️ The stored stance on bow and tray lip: chassis tilt, the lift of the axle and the two contact points (chassis-local bow point, axle-coordinate lip point)."""
    rings, n_outer = tray_50()
    lip = [p for r in rings[n_outer - 4:n_outer] for p in r if p[0] > 0.2]

    def lows(tilt):
        bow = rot((BOW_U, 0.06), tilt)[1] - R_RAIL
        low = min(lip, key=lambda p: rot(p, tilt)[1])
        return bow, rot(low, tilt)[1], low

    lo, hi = -110.0, -70.0
    for _ in range(60):
        mid = (lo + hi) / 2
        bow, tray_low, _ = lows(mid)
        if bow < tray_low:
            hi = mid
        else:
            lo = mid
    tilt = (lo + hi) / 2
    bow, tray_low, low = lows(tilt)
    return tilt, -bow - R_TYRE, bow_low(tilt), low


def build():
    """🏗️ Assembles and writes the document."""
    mass, outer_area, tray_area, capacity = masses()
    total_kg = sum(m[0] for m in mass.values())
    tip = tip_angle()
    stored_tilt, stored_lift, bow_stored, lip_low = stored_state()
    bow_tip = bow_low(tip)
    print(f"[DEBUG] masses {[(k, round(v[0], 3), round(v[1], 3), round(v[2], 3)) for k, v in mass.items()]} total {total_kg:.3f} kg")
    print(f"[DEBUG] tray outer area {outer_area:.4f} m2, both faces {tray_area:.4f} m2, capacity {capacity * 1000:.1f} l")
    print(f"[DEBUG] tip {tip:.3f} deg, stored tilt {stored_tilt:.3f} deg, lift {stored_lift:.4f} m, lip {lip_low}")

    def segment(kg, cx, cy, source="literature", reference="din-en-10305-3"):
        return {"kg": rnd(kg, 3), "comX": rnd(cx, 4), "comY": rnd(cy, 4), "distribution": "point", "source": source, "reference": reference}

    tray_com = tray_local((mass["tray"][1], mass["tray"][2]))
    rail_area = math.pi * (0.016 ** 2 - 0.014 ** 2)
    rail_i = math.pi / 4 * (0.016 ** 4 - 0.014 ** 4)
    bones = [
        {"id": "axle", "parent": None, "title": T.BONES["axle"], "x": AX, "y": AY, "angleDeg": 0, "lengthM": 0.2, "joint": {"type": "fixed"}, "mass": segment(mass["axle"][0], 0, 0),
         "section": {"areaM2": rnd(math.pi * 0.01 ** 2, 7), "secondMomentM4": float(f"{math.pi / 4 * 0.01 ** 4:.4e}"), "extremeFibreM": 0.01, "material": FRAME, "title": T.SECTIONS["axle"]}},
        {"id": "chassis", "parent": "axle", "title": T.BONES["chassis"], "x": 0, "y": 0, "angleDeg": 0, "lengthM": BOW_U, "joint": {"type": "revolute", "minDeg": -100, "maxDeg": 4}, "mass": segment(*mass["chassis"]),
         "section": {"areaM2": rnd(2 * rail_area, 7), "secondMomentM4": float(f"{2 * rail_i:.4e}"), "extremeFibreM": 0.016, "material": FRAME, "title": T.SECTIONS["chassis"]}},
        {"id": "tray", "parent": "chassis", "title": T.BONES["tray"], "x": rnd(FLOOR_REAR[0]), "y": rnd(FLOOR_REAR[1]), "angleDeg": rnd(-math.degrees(ALPHA), 4), "lengthM": rnd(math.dist(FLOOR_REAR, FLOOR_FRONT), 4), "joint": {"type": "fixed"},
         "mass": segment(mass["tray"][0], tray_com[0], tray_com[1], reference="din-en-10346")},
        {"id": "wheel", "parent": "axle", "title": T.BONES["wheel"], "x": 0, "y": 0, "angleDeg": 0, "lengthM": R_TYRE, "joint": {"type": "revolute"}, "mass": segment(3.5, 0, 0, "authored-estimate", "wheel-4-00-8")},
    ]
    load_at = tray_local((-0.24, 0.3))
    lip_load = tray_local((0.2, 0.43))
    lip_local = tray_local(lip_low)

    def anchor(aid, bone, x, y, kind, z=None, **more):
        a = {"id": aid, "bone": bone, "x": rnd(x, 4), "y": rnd(y, 4), "kind": kind, "title": T.ANCHORS[aid]}
        if z is not None:
            a["z"] = z
        a.update(more)
        return a

    contact = {"support": "contact", "frictionCoefficient": 0.6}
    anchors = [
        anchor("wheel-ground", "axle", 0, -R_TYRE, "contact", footprintLengthM=0.06, footprintWidthM=0.07, **contact),
        anchor("foot-left", "chassis", -0.52, -R_TYRE, "contact", z=0.23, footprintLengthM=0.13, footprintWidthM=0.027, **contact),
        anchor("foot-right", "chassis", -0.52, -R_TYRE, "contact", z=-0.23, footprintLengthM=0.13, footprintWidthM=0.027, **contact),
        anchor("grip-left", "chassis", -1.1, 0.366, "support", z=0.3, support="pin"),
        anchor("grip-right", "chassis", -1.1, 0.372, "support", z=-0.29, support="pin"),
        anchor("bow-ground", "chassis", bow_tip[0], bow_tip[1], "contact", footprintLengthM=0.02, footprintWidthM=0.1, **contact),
        anchor("bow-ground-stored", "chassis", bow_stored[0], bow_stored[1], "contact", footprintLengthM=0.02, footprintWidthM=0.1, **contact),
        anchor("lip-ground", "tray", lip_local[0], lip_local[1], "contact", footprintLengthM=0.012, footprintWidthM=0.3, **contact),
        anchor("tray-load", "tray", load_at[0], load_at[1], "load"),
        anchor("lip-load", "tray", lip_load[0], lip_load[1], "load"),
    ]

    frame_area = sum(math.dist(a, b) * 2 * math.pi * r for points, r in [(p, R_RAIL) for s in (+1, -1) for p in ([G0[s], G1[s], side(s, (0.0, 0.06, 0.085)), side(s, (0.235, 0.06, 0.085)), side(s, (BOW_U, 0.06, 0.052))],)] + [(leg_points(s), R_LEG) for s in (+1, -1)] + [(strut_points(s), R_STRUT) for s in (+1, -1)] for a, b in zip(points, points[1:]))
    frame_area += 0.104 * 2 * math.pi * R_RAIL + 2 * 2 * 0.04 * 0.08 + 0.19 * 2 * math.pi * 0.01 - 2 * 0.115 * 2 * math.pi * R_RAIL
    areas = {"tray-steel": rnd(tray_area, 2), "frame-paint": rnd(frame_area, 2), "tyre-rubber": T.AREAS["tyre-rubber"], "wheel-rim": T.AREAS["wheel-rim"], "handle-grips": T.AREAS["handle-grips"]}
    print(f"[DEBUG] areas {areas}")

    def region(rid, kind, material, geometry, length, sky, layer_kind, thickness, resistance, capacity_j, source, reference, rated=False):
        r = {"id": rid, "title": T.REGIONS[rid], "kind": kind, "model": "passive", "material": material, "areaM2": areas[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky,
             "layers": [{"id": f"{rid}-layer", "title": T.LAYERS[rid], "kind": layer_kind, "material": material, "thicknessM": thickness, "resistanceM2KW": resistance, "heatCapacityJM2K": capacity_j, "source": source, "reference": reference}],
             "heatCapacityJM2K": capacity_j, "source": source, "reference": reference}
        if rated:
            r["ratedPowerW"] = 0
            r["ratedPowerBasis"] = "passive"
        return r

    regions = [
        region("tray-steel", "surface", STEEL, "horizontal-plate-up", 0.64, 0.6, "metal", 0.0005, 1e-05, 1766.3, "literature", "incropera-2018", rated=True),
        region("frame-paint", "surface", FRAME, "cylinder", 0.032, 0.35, "metal", 0.002, 4e-05, 7065.0, "literature", "ashrae-2017"),
        region("tyre-rubber", "tyre", RUBBER, "cylinder", 0.4, 0.3, "polymer", 0.008, 0.032, 17480.0, "literature", "iso-10456-2007"),
        region("wheel-rim", "surface", RIM, "vertical-plate", 0.22, 0.25, "metal", 0.0025, 5e-05, 8831.3, "literature", "ashrae-2017"),
        region("handle-grips", "surface", GRIP, "cylinder", 0.04, 0.5, "polymer", 0.003, 0.0176, 3900.0, "authored-estimate", "barrow-catalogue"),
    ]

    def binding(**given):
        defaults = {"tray-steel": (1, 0.45), "frame-paint": (0.95, 0.3), "tyre-rubber": (0.98, 0.2, (0.02, 40)), "wheel-rim": (1, 0.15), "handle-grips": (1, 0.5)}
        defaults.update(given)
        out = {}
        for rid, v in defaults.items():
            out[rid] = {"exposedFraction": v[0], "sunlitFraction": v[1]}
            if len(v) > 2:
                out[rid]["contact"] = {"fraction": v[2][0], "tempC": v[2][1]}
        return {"regions": out, "emitters": {}}

    def load(lid, anchor_id, kg, kind="carried"):
        return {"id": lid, "kind": kind, "title": T.LOADS[lid], "anchor": anchor_id, "fxN": 0, "fyN": rnd(-kg * G, 1), "source": "authored-estimate", "reference": "din-en-1991-1-1"}

    gravel = load("gravel", "tray-load", LOAD_KG)
    rest = load("gravel-rest", "lip-load", 12.0)
    loaded = binding(**{"tray-steel": (0.72, 0.25, (0.28, 22)), "handle-grips": (0.35, 0.2, (0.65, 33))})
    standing = binding(**{"tray-steel": (0.72, 0.25, (0.28, 22))})
    tipped = binding(**{"tray-steel": (0.9, 0.3, (0.1, 22)), "handle-grips": (0.35, 0.2, (0.65, 33)), "tyre-rubber": (0.98, 0.3, (0.02, 40))})
    upright = binding(**{"tray-steel": (1, 0.35), "frame-paint": (0.97, 0.35), "tyre-rubber": (1, 0.35), "wheel-rim": (1, 0.3), "handle-grips": (1, 0.6)})
    spin = -math.degrees(ROLL_M / R_TYRE)
    feet = ["wheel-ground", "foot-left", "foot-right"]
    hands = ["wheel-ground", "grip-left", "grip-right"]
    nose = ["wheel-ground", "bow-ground", "grip-left", "grip-right"]

    def pose(pid, bones_, contacts, thermal, loads, root=None, key=False):
        p = {"id": pid, "title": T.POSES[pid][0], "description": T.POSES[pid][1]}
        if key:
            p["key"] = True
        p["bones"] = bones_
        if root:
            p["root"] = root
        p.update({"ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads})
        return p

    stored_x = rnd(rot((BOW_U, 0.06), tip)[0] - rot((BOW_U, 0.06), stored_tilt)[0], 4)

    def rolled(pid, share):
        """🎳️ A key pose of the roll over the nose bow: `share` of the way from the tip angle to the stored tilt, the axle carried so that the bow stays on the ground where it landed."""
        tilt = tip + (stored_tilt - tip) * share
        root = {"x": rnd(rot((BOW_U, 0.06), tip)[0] - rot((BOW_U, 0.06), tilt)[0], 4), "y": rnd(-(rot((BOW_U, 0.06), tilt)[1] - R_RAIL) - R_TYRE, 4)}
        return pose(pid, {"chassis": {"angleDeg": rnd(tilt, 3)}}, ["bow-ground", "grip-left", "grip-right"], binding(**{"handle-grips": (0.35, 0.2, (0.65, 33))}), [], root=root, key=True)

    poses = [
        pose("in-service", {}, feet, binding(), []),
        pose("maintenance", {"chassis": {"angleDeg": rnd(stored_tilt, 3)}}, ["bow-ground-stored", "lip-ground"], upright, [], root={"x": stored_x, "y": rnd(stored_lift, 4)}),
        pose("in-use", {"chassis": {"angleDeg": TILT_PUSH}}, hands, loaded, [gravel]),
        pose("emptying", {"chassis": {"angleDeg": rnd(tip, 3)}}, nose, tipped, [rest]),
        pose("loaded", {}, feet, standing, [gravel], key=True),
        pose("pushed-far", {"chassis": {"angleDeg": TILT_PUSH}, "wheel": {"angleDeg": rnd(spin, 3)}}, hands, loaded, [gravel], root={"x": ROLL_M}, key=True),
        pose("emptying-far", {"chassis": {"angleDeg": rnd(tip, 3)}, "wheel": {"angleDeg": rnd(spin, 3)}}, nose, tipped, [gravel], root={"x": ROLL_M}, key=True),
        pose("emptied-far", {"wheel": {"angleDeg": rnd(spin, 3)}}, feet, binding(), [gravel], root={"x": ROLL_M}, key=True),
        pose("nose-down", {"chassis": {"angleDeg": rnd(tip, 3)}}, nose, binding(**{"handle-grips": (0.35, 0.2, (0.65, 33))}), [], key=True),
        rolled("nose-over-low", 0.25),
        rolled("nose-over", 0.5),
        rolled("nose-over-high", 0.75),
    ]

    def spans(*items):
        return [{"anchor": a, "fromS": f, "toS": t} for a, f, t in items]

    def phase(pid, f, t):
        return {"id": pid, "fromS": f, "toS": t, "title": T.PHASES[pid]}

    def event(t, kind, eid, target=None):
        e = {"t": t, "kind": kind, "title": T.EVENTS[eid]}
        if target:
            e["target"] = target
        return e

    clips = [
        {"id": "maintenance", "title": T.CLIPS["maintenance"][0], "description": T.CLIPS["maintenance"][1], "durationS": 6.0, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "linear"}, {"t": 0.8, "pose": "in-service", "ease": "in"}, {"t": 2.6, "pose": "nose-down", "ease": "linear"}, {"t": 3.05, "pose": "nose-over-low", "ease": "linear"}, {"t": 3.5, "pose": "nose-over", "ease": "linear"}, {"t": 3.95, "pose": "nose-over-high", "ease": "out"}, {"t": 4.4, "pose": "maintenance", "ease": "linear"}, {"t": 6.0, "pose": "maintenance", "ease": "linear"}],
         "contacts": spans(("wheel-ground", 0, 2.6), ("foot-left", 0, 0.8), ("foot-right", 0, 0.8), ("grip-left", 0.6, 4.6), ("grip-right", 0.6, 4.6), ("bow-ground", 2.6, 3.9), ("bow-ground-stored", 3.9, 6.0), ("lip-ground", 4.4, 6.0)),
         "phases": [phase("grasp", 0, 0.8), phase("lift-over", 0.8, 2.6), phase("stand-up", 2.6, 4.4), phase("stored", 4.4, 6.0)],
         "events": [event(0.8, "contact-off", "feet-leave", "foot-left"), event(2.6, "contact-on", "bow-lands", "bow-ground"), event(2.6, "contact-off", "wheel-leaves", "wheel-ground"), event(4.4, "contact-on", "lip-lands", "lip-ground")],
         "tracks": []},
        {"id": "push-and-empty", "title": T.CLIPS["push-and-empty"][0], "description": T.CLIPS["push-and-empty"][1], "durationS": 12.0, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "loaded", "ease": "linear"}, {"t": 0.6, "pose": "loaded", "ease": "smooth"}, {"t": 1.5, "pose": "in-use", "ease": "smooth"}, {"t": 5.5, "pose": "pushed-far", "ease": "smooth"}, {"t": 7.2, "pose": "emptying-far", "ease": "linear"}, {"t": 9.2, "pose": "emptying-far", "ease": "smooth"}, {"t": 11.0, "pose": "emptied-far", "ease": "linear"}, {"t": 12.0, "pose": "emptied-far", "ease": "linear"}],
         "contacts": spans(("wheel-ground", 0, 12.0), ("foot-left", 0, 0.6), ("foot-right", 0, 0.6), ("grip-left", 0.4, 11.2), ("grip-right", 0.4, 11.2), ("bow-ground", 7.2, 9.2), ("foot-left", 11.0, 12.0), ("foot-right", 11.0, 12.0)),
         "phases": [phase("grasp", 0, 0.6), phase("lift", 0.6, 1.5), phase("push", 1.5, 5.5), phase("tip", 5.5, 7.2), phase("pour", 7.2, 9.2), phase("set-down", 9.2, 12.0)],
         "events": [event(0.6, "contact-off", "feet-leave", "foot-left"), event(1.5, "motion", "rolls-off"), event(5.5, "motion", "stops"), event(7.2, "contact-on", "bow-lands", "bow-ground"), event(8.6, "load-off", "tray-empty", "gravel"), event(11.0, "contact-on", "feet-land", "foot-left")],
         "tracks": [{"target": "load:gravel", "ease": "smooth", "keys": [{"t": 0, "v": 1}, {"t": 6.6, "v": 1}, {"t": 8.6, "v": 0}, {"t": 12.0, "v": 0}]},
                    {"target": "region:tray-steel:exposedFraction", "ease": "smooth", "keys": [{"t": 0, "v": 0.72}, {"t": 6.6, "v": 0.72}, {"t": 8.6, "v": 1}, {"t": 12.0, "v": 1}]}]},
    ]

    volumes, representations = {}, {}
    pens = {50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": 0.18, "ground": 0.7}, 100: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.5},
            200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
    bands = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    for scale in (50, 100, 200, 500):
        volume, drawing = volume_of(scale, mass)
        volumes[str(scale)] = volume
        representations[str(scale)] = {"status": "authored", "denominator": scale, "validRange": {"minDenominator": bands[scale][0], "maxDenominator": bands[scale][1]}, "pens": pens[scale], "hatches": [{"id": "rust-stipple", "title": T.HATCH, "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.13}] if scale in (50, 100) else [], "geometry": drawing, "decisions": T.DECISIONS[scale]}
        print(f"[DEBUG] 1:{scale} body {len(volume['body'])} thermal {len(volume['thermal'])} structure {len(volume['structure'])}; 2D {[len(drawing[v]) for v in drawing]}; tray triangles {len(volume['body'][0]['triangles'])}")

    steel = {"densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000.0, "strengthPa": 235000000.0}
    materials = [
        {"id": STEEL, "title": T.MATERIALS[STEEL], "emissivity": 0.6, "solarAbsorptivity": 0.75, **steel, "source": "literature", "reference": "incropera-2018"},
        {"id": FRAME, "title": T.MATERIALS[FRAME], "emissivity": 0.9, "solarAbsorptivity": 0.82, **steel, "source": "literature", "reference": "ashrae-2017"},
        {"id": RUBBER, "title": T.MATERIALS[RUBBER], "emissivity": 0.93, "solarAbsorptivity": 0.92, "densityKgM3": 1150, "conductivityWmK": 0.25, "specificHeatJKgK": 1900, "source": "literature", "reference": "iso-10456-2007"},
        {"id": RIM, "title": T.MATERIALS[RIM], "emissivity": 0.88, "solarAbsorptivity": 0.7, **steel, "source": "literature", "reference": "ashrae-2017"},
        {"id": GRIP, "title": T.MATERIALS[GRIP], "emissivity": 0.92, "solarAbsorptivity": 0.85, "densityKgM3": 1300, "conductivityWmK": 0.17, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "barrow-catalogue"},
    ]
    tags = json.loads((HERE.parent.parent / "tags.json").read_text())
    asset = {
        "id": "used-wheelbarrow", "category": "objects", "title": T.TITLE, "summary": T.SUMMARY,
        "tags": [{"id": t, "title": tags[t] if t in tags else T.NEW_TAGS[t]} for t in T.TAGS],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion wave)", "method": "handcrafted", "created": "2026-12-23", "references": T.REFERENCES, "notes": T.NOTES},
        "dimensions": {"heightM": 0.683, "widthM": 1.455, "depthM": 0.682, "massKg": rnd(total_kg, 3)},
        "materials": materials, "rig": {"kind": "mechanical", "root": "axle", "bones": bones}, "anchors": anchors, "representations": representations, "symbols": [], "poses": poses, "clips": clips,
        "thermal": {"environment": {"airTempC": 26, "meanRadiantTempC": 30, "skyTempC": 12, "groundTempC": 34, "relativeHumidity": 0.5, "windMS": 1.5, "windDirectionDeg": 180, "solarWM2": 800, "diffuseFraction": 0.15, "pressurePa": 101325},
                    "referenceEnvironment": "summer-hot-sun", "passengers": [], "operating": [], "regions": regions, "emitters": [], "assumptions": T.THERMAL_ASSUMPTIONS},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": T.STRUCTURE_ASSUMPTIONS, "clinical": False},
        "volumes": volumes, "presentation": {"defaultPose": "in-service", "defaultClip": "push-and-empty", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"], "completion": "authored",
    }
    document = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    (HERE / "🔣️.json").write_text(json.dumps(document, ensure_ascii=False, separators=(",", ":")) + "\n")
    print(f"[DEBUG] wrote {HERE / '🔣️.json'}")


if __name__ == "__main__":
    build()
