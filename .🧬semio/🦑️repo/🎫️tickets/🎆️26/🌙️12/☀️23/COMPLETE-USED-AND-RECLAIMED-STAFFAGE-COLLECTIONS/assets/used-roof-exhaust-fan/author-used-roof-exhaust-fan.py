"""🌀 Authoritative generator of the used roof exhaust fan: every hand-chosen number of the horizontal-discharge roof fan of size 400 (0.75 m cowl, 0.48 m high, 3000 m3/h) strapped on its 800 x 600 mm pallet, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

import importlib.util

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("fan_texts", os.path.join(HERE, "author-used-roof-exhaust-fan-texts.py"))
_texts = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_texts)
DECISIONS_2D, DECISIONS_3D, TEXT, REFERENCES, NEW_TAGS = _texts.DECISIONS_2D, _texts.DECISIONS_3D, _texts.TEXT, _texts.REFERENCES, _texts.NEW_TAGS
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-roof-exhaust-fan"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


PX, PZ, Y0 = 0.40, 0.30, 0.144
BOARD, BLOCK_H, BW = 0.022, 0.078, 0.10
ROW_X = (-0.35, 0.0, 0.35)
ROW_Z = (-0.25, 0.0, 0.25)
DECK_Z = (-0.25, -0.125, 0.0, 0.125, 0.25)
PLATE = 0.2975
SKIRT, SHEET = 0.03, 0.002
HOLE = 0.155
POST_C, POST_R = 0.19, 0.008
TOP_R, TOP_Y0, TOP_Y1 = 0.30, 0.26, 0.2625
GUARD_R, WIRE = 0.29, 0.002
HOOP_Y0, HOOP_STEP, HOOPS, WIRES = 0.045, 0.03, 7, 16
COWL_KEYS = [(0.375, 0.200), (0.375, 0.230), (0.368, 0.262), (0.345, 0.300), (0.300, 0.345), (0.240, 0.392), (0.170, 0.438), (0.090, 0.470), (0.0, 0.480)]


def spun(keys, sub=3):
    """🌀 The spun cowl profile: the hand-chosen key points joined by a smooth curve above the straight rim."""
    pts = [keys[0]]
    ext = [keys[1]] + keys[1:] + [(-keys[-2][0], keys[-2][1])]
    for k in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[k - 1], ext[k], ext[k + 1], ext[k + 2]
        for j in range(sub):
            t = j / sub
            pts.append(tuple(round(0.5 * (2 * p1[i] + (p2[i] - p0[i]) * t + (2 * p0[i] - 5 * p1[i] + 4 * p2[i] - p3[i]) * t * t + (3 * p1[i] - p0[i] - 3 * p2[i] + p3[i]) * t ** 3), 6) for i in (0, 1)))
    return pts + [keys[-1]]


COWL = spun(COWL_KEYS)
COWL_T = 0.0015
HEIGHT = 0.48
MOTOR_R, MOTOR_TOP = 0.08, 0.44
IY = 0.105
IMP_R, EYE_R, IMP_H = 0.20, 0.125, 0.113
BLADES = 7
SCREW = 0.27
SW_X0, SW_X1, SW_Y0, SW_Y1, SW_Z = 0.3005, 0.3655, 0.055, 0.155, 0.04
KNOB_R, KNOB_X = 0.022, 0.3855
STRAP_X, STRAP_T = 0.15, 0.0005
STRAP_W = {50: 0.016, 100: 0.016, 200: 0.03, 500: 0.075}
TWIST = 105.0
CURB_X, CURB_R, CURB_IN, FLANGE_R = -0.96, 0.293, 0.245, 0.42
CURB_TOP = {50: 0.428, 100: 0.40, 200: 0.40, 500: 0.40}
SLING_Z, SLING_END, SLING_HINGE = 0.1875, 0.13, 0.415
SLING_L = {50: 0.24, 100: 0.25, 200: 0.24, 500: 0.24}
SLING_T = {50: 0.005, 100: 0.005, 200: 0.0015, 500: 0.0015}
SLING_W = {50: 0.024, 100: 0.025, 200: 0.025, 500: 0.025}
SLING_REST, SLING_LEAN = 120.0, 51.4
WIDTH_Z = 0.845
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
ORIGIN = {"floor": (0.0, 0.0, 0.0), "pallet": (0.0, 0.0, 0.0), "strap-left": (STRAP_X, Y0, PZ), "strap-right": (STRAP_X, Y0, -PZ), "curb": (CURB_X, 0.0, 0.0), "sling-left": (0.0, Y0 + 0.012, SLING_Z), "sling-right": (0.0, Y0 + 0.036, -SLING_Z), "unit": (0.0, Y0, 0.0), "guard": (0.0, Y0, 0.0)}

WOOD, STEEL, ALU = 450.0, 7850.0, 2700.0
FLOW_M3S, EXHAUST_C, OUT_C = 3000.0 / 3600.0, 22.0, 5.0
MOTOR_W, MOTOR_LOSS_W = 550.0, 160.0
WIND_N, SUCTION_N = 60.0, 15.0
CURB_DY, LIFT_DY = 0.256, 0.60


def cowl_area():
    """📐 The outer surface of the spun cowl from its profile, in square metres."""
    return sum(math.pi * (a[0] + b[0]) * math.hypot(a[0] - b[0], a[1] - b[1]) for a, b in zip(COWL, COWL[1:]))


M_PALLET_PARTS = {"bottom-boards": 3 * 2 * PX * BW * BOARD * WOOD, "blocks": 9 * BW * BW * BLOCK_H * WOOD, "stringers": 3 * 2 * PZ * BW * BOARD * WOOD, "deck": 5 * 2 * PX * BW * BOARD * WOOD, "nails": 0.25}
M_PALLET = sum(M_PALLET_PARTS.values())
M_STRAP_HALF = 0.07
M_UNIT_PARTS = {
    "base-plate": ((2 * PLATE) ** 2 - math.pi * HOLE ** 2) * SHEET * STEEL,
    "skirt": 4 * 2 * PLATE * (SKIRT - SHEET) * SHEET * STEEL,
    "inlet-nozzle": math.pi * (HOLE + 0.12) * 0.07 * SHEET * STEEL,
    "posts": 4 * 0.23 * math.pi * (POST_R ** 2 - 0.006 ** 2) * STEEL,
    "top-plate": math.pi * TOP_R ** 2 * (TOP_Y1 - TOP_Y0) * STEEL,
    "brackets": 4 * 0.082 * 0.03 * 0.008 * STEEL,
    "motor": 9.5,
    "cowl": cowl_area() * COWL_T * ALU,
    "switch": 0.45 + 0.09 * 0.165 * 0.003 * STEEL,
    "cables-screws": 0.30,
}
M_UNIT = sum(M_UNIT_PARTS.values())
M_GUARD = (HOOPS * 2 * math.pi * GUARD_R + WIRES * 0.23) * math.pi * WIRE ** 2 * STEEL
M_IMP_PARTS = {"back-plate": math.pi * IMP_R ** 2 * 0.002 * STEEL, "shroud": (math.pi * (IMP_R ** 2 - EYE_R ** 2) + 2 * math.pi * EYE_R * 0.025) * 0.0015 * STEEL,
               "blades": BLADES * 0.1095 * 0.092 * 0.0015 * STEEL, "hub-shaft": 1.1}
M_IMP = sum(M_IMP_PARTS.values())
M_FAN = M_UNIT + M_GUARD + M_IMP
M_CURB_PARTS = {"flange": ((2 * FLANGE_R) ** 2 - (2 * CURB_R) ** 2) * 0.001 * STEEL, "sheets": 4 * 2 * (CURB_R + CURB_IN) * 0.398 * 0.001 * STEEL,
                "wool": 4 * (CURB_R ** 2 - CURB_IN ** 2) * 0.396 * 60.0, "frame": 4 * (CURB_R ** 2 - CURB_IN ** 2) * 0.03 * WOOD}
M_CURB = sum(M_CURB_PARTS.values())
M_SLING, M_SLING_EYE = 0.26, {"left": 0.19, "right": 0.09}
M_TOTAL = M_FAN + M_PALLET + 2 * M_STRAP_HALF + M_CURB + 2 * M_SLING + sum(M_SLING_EYE.values())
AREA = {"cowl": 1.41, "motor": 0.13, "casing": 1.45, "impeller": 0.65, "guard": 0.25, "switch": 0.062, "pallet": 1.82, "strap": 0.075, "curb": 2.6, "sling": 0.25}


def loc(bone, p):
    """📍 A world point (x, y, z) in the rest frame of an unrotated bone."""
    o = ORIGIN[bone]
    return [r6(p[0] - o[0]), r6(p[1] - o[1]), r6(p[2] - o[2])]


def base(sid, bone, material, tone, role="body", **extra):
    """🧱 The common fields of a solid."""
    s = {"id": sid, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(extra)
    return s


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """🧊 A box from world bounds in the rest frame of its bone."""
    c = loc(bone, [(lo[k] + hi[k]) / 2 for k in range(3)])
    s = base(sid, bone, material, tone, role, kind="box", size=[r6(hi[k] - lo[k]) for k in range(3)], transform={"translation": c})
    s.update(extra)
    return s


def turned(sid, bone, profile, material, tone, cx=0.0, cz=0.0, role="body", **extra):
    """🏺 A body of revolution about a vertical axis through (cx, cz): the profile is (height above the bone origin, radius)."""
    o = ORIGIN[bone]
    s = base(sid, bone, material, tone, role, kind="revolve", profile=[[r6(a), r6(b)] for a, b in profile], axis=[0, 1, 0], origin=[r6(cx - o[0]), 0, r6(cz - o[2])])
    s.update(extra)
    return s


def wheel(sid, profile, material, tone, role="body", **extra):
    """🎡 A body of revolution about the impeller shaft: the profile is (height above the shroud ring, radius)."""
    s = base(sid, "impeller", material, tone, role, kind="revolve", profile=[[r6(a), r6(b)] for a, b in profile], axis=[1, 0, 0], origin=[0, 0, 0])
    s.update(extra)
    return s


def circle(r, n=32, cx=0.0, cy=0.0):
    """⭕ A regular polygon standing for a circle."""
    return [[r6(cx + r * math.cos(2 * math.pi * k / n)), r6(cy + r * math.sin(2 * math.pi * k / n))] for k in range(n)]


def offset_inward(points, t):
    """🪞 The cowl profile moved inward by the sheet thickness along its normals."""
    out = []
    for k, (r, y) in enumerate(points):
        a = points[max(k - 1, 0)]
        b = points[min(k + 1, len(points) - 1)]
        tr, ty = b[0] - a[0], b[1] - a[1]
        n = math.hypot(tr, ty)
        nr, ny = ty / n, -tr / n
        if nr * r + ny * (y - 0.2) > 0:
            nr, ny = -nr, -ny
        out.append((max(r + nr * t, 0.0) if k < len(points) - 1 else 0.0, y + ny * t if k else y))
    return out


def cowl_shell(profile=COWL, t=COWL_T):
    """🎩 The hollow spun cowl as a closed profile loop (height, radius)."""
    inner = offset_inward(profile, t)
    loop = [(y, r) for r, y in profile] + [(y, r) for r, y in reversed(inner)]
    return loop + [loop[0]]


def section_path(profile, x0, sub=4):
    """🧵 The line a strap takes over the cowl in the plane x = x0: (height above the fan base, z) from the rim to the crown."""
    pts = []
    for a, b in zip(profile, profile[1:]):
        for k in range(sub):
            s = k / sub
            r, y = a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s
            if r <= x0:
                break
            pts.append((y, math.sqrt(r * r - x0 * x0)))
        if b[0] <= x0:
            s = (a[0] - x0) / (a[0] - b[0])
            pts.append((a[1] + (b[1] - a[1]) * s, 0.0))
            break
    return pts


def strap_path(profile, width):
    """🧶 The line one strap half follows in its bone frame (height above the fan base, z): from the deck edge to the cowl rim and over the cowl to the crown."""
    return [(0.0, PZ)] + over_sling(section_path(profile, STRAP_X - width / 2))


def strap_profile(profile, width, side, t=STRAP_T):
    """🎗 The ribbon of one strap half in its bone frame (v up, w lateral): from the deck edge to the cowl rim and over the cowl to the crown."""
    path = strap_path(profile, width)
    outer = []
    for k, (y, z) in enumerate(path):
        a, b = path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
        ty, tz = b[0] - a[0], b[1] - a[1]
        n = math.hypot(ty, tz)
        ny, nz = tz / n, -ty / n
        if ny * (y - 0.25) + nz * z < 0:
            ny, nz = -ny, -nz
        outer.append((y + ny * t, z + nz * t))
    loop = path + outer[::-1]
    return [[r6(y), r6(side * z - side * PZ)] for y, z in loop]


def over_sling(path):
    """🌉 The strap path with the low step over the lifting strap that lies on the cowl beneath it."""
    a, b = SLING_Z + 0.02, SLING_Z - 0.02
    height = lambda z: next(p[0] + (q[0] - p[0]) * (p[1] - z) / (p[1] - q[1]) for p, q in zip(path, path[1:]) if p[1] >= z >= q[1] and p[1] > q[1])
    return [p for p in path if p[1] > a] + [(height(a) + 0.001, a), (height(SLING_Z + 0.0125) + 0.0065, SLING_Z + 0.0125), (height(SLING_Z - 0.0125) + 0.0065, SLING_Z - 0.0125), (height(b) + 0.001, b)] + [p for p in path if p[1] < b]


def strap_half(scale, profile, name, side, tone=0.22):
    """🎗 One strap half as a thin extrusion across the strap width."""
    w = STRAP_W[scale]
    return base(f"strap-{name}-band", f"strap-{name}", "steel-strap", tone, kind="extrude", plane="yz", profile=strap_profile(profile, w, side), **{"from": r6(-w / 2), "to": r6(w / 2)}, slender=True)


def strap_top(profile, width):
    """⛰ The height above the fan base where the strap crosses the crown."""
    return section_path(profile, STRAP_X - width / 2)[-1][0]


def blade_profile(n=6, sweep=50.0, r0=0.13, r1=IMP_R, t=0.0015):
    """🍃 One backward-curved blade in the plane of the impeller (v, w): a thin arc from the eye to the rim."""
    front, back = [], []
    for k in range(n + 1):
        s = k / n
        r = r0 + (r1 - r0) * s
        a = math.radians(sweep * s)
        front.append([r6(r * math.cos(a)), r6(r * math.sin(a))])
        back.append([r6(r * math.cos(a + t / r)), r6(r * math.sin(a + t / r))])
    return front + back[::-1]


def curb_ring(sid, r0, r1, y0, y1, material, tone, **extra):
    """🏠 One square ring of the roof curb between two half widths and two heights."""
    return base(sid, "curb", material, tone, kind="extrude", plane="zx", profile=[[-r0, -r0], [r0, -r0], [r0, r0], [-r0, r0]], holes=[[[-r1, -r1], [-r1, r1], [r1, r1], [r1, -r1]]], **{"from": r6(y0), "to": r6(y1)}, **extra)


def curb_solids(scale):
    """🏠 The new insulated roof curb beside the pallet, drawn for each scale."""
    G = "galvanised-steel"
    if scale == 50:
        return [curb_ring("curb-flange", FLANGE_R, CURB_R, 0, 0.001, G, 0.78, sheet=True), curb_ring("curb-outer-sheet", CURB_R, 0.291, 0, 0.398, G, 0.82), curb_ring("curb-insulation", 0.291, 0.247, 0, 0.398, "mineral-wool", 0.9),
                curb_ring("curb-inner-sheet", 0.247, CURB_IN, 0, 0.398, G, 0.7), curb_ring("curb-frame", CURB_R, CURB_IN, 0.398, 0.428, "softwood", 0.66)]
    if scale == 100:
        return [curb_ring("curb-flange", FLANGE_R, CURB_IN, 0, 0.015, G, 0.78), curb_ring("curb-wall", CURB_R, CURB_IN, 0.015, 0.37, G, 0.82), curb_ring("curb-frame", CURB_R, CURB_IN, 0.37, 0.40, "softwood", 0.66)]
    if scale == 200:
        return [curb_ring("curb-flange", FLANGE_R, CURB_IN, 0, 0.03, G, 0.78), curb_ring("curb-wall", CURB_R, CURB_IN, 0.03, 0.40, G, 0.82)]
    return [curb_ring("curb-flange", FLANGE_R, 0.205, 0, 0.08, G, 0.78), curb_ring("curb-wall", 0.28, 0.205, 0.08, 0.40, G, 0.82)]


def sling_belt(scale, profile, side):
    """🪢 One textile lifting strap in three pieces: the run through the deck gap under the base plate and a leg up past the cowl rim to the shoulder on either side."""
    w, t, name = SLING_W[scale], SLING_T[scale], "left" if side > 0 else "right"
    pts = [(z, y) for y, z in section_path(profile, SLING_Z - w / 2)]
    k = next(i for i, (x, _) in enumerate(pts) if x < SLING_END)
    (xa, ya), (xb, yb) = pts[k - 1], pts[k]
    inner = [(PLATE + 0.0005, 0.0)] + pts[:k] + [(SLING_END, ya + (yb - ya) * (xa - SLING_END) / (xa - xb))]
    outer = []
    for i, (x, y) in enumerate(inner):
        a, b = inner[max(i - 1, 0)], inner[min(i + 1, len(inner) - 1)]
        n = math.hypot(b[0] - a[0], b[1] - a[1])
        outer.append((x + (b[1] - a[1]) / n * t, y - (b[0] - a[0]) / n * t) if i else (x + t, -t))
    dy = Y0 - ORIGIN[f"sling-{name}"][1]
    leg = inner + outer[::-1]
    end = PLATE + 0.0005 + t
    parts = {"leg-front": leg, "leg-rear": [(-x, y) for x, y in leg[::-1]], "run": [(-end, -t), (end, -t), (end, 0), (-end, 0)]}
    return [base(f"sling-{name}-{part}", f"sling-{name}", "polyester-webbing", 0.45, kind="extrude", plane="xy", profile=[[r6(x), r6(y + dy)] for x, y in loop], **{"from": r6(-w / 2), "to": r6(w / 2)}, slender=True) for part, loop in parts.items()]


def sling_eye(scale, name):
    """🪝 The flat bight of one lifting strap in its own bone frame: two webbing legs from the belt ends to the eye."""
    w, t, length = SLING_W[scale], SLING_T[scale], SLING_L[scale]
    n = math.hypot(SLING_END, length)
    du, dv = w / 2 * n / length, w / 2 * n / SLING_END
    profile = [(-SLING_END - du, 0), (0, length + dv), (SLING_END + du, 0), (SLING_END - du, 0), (0, length - dv), (-SLING_END + du, 0)]
    return base(f"sling-{name}-bight", f"sling-{name}-eye", "polyester-webbing", 0.45, kind="extrude", plane="xy", profile=[[r6(a), r6(b)] for a, b in profile], **{"from": -t / 2, "to": t / 2}, **({"slender": True} if scale < 200 else {"sheet": True}))


def sling_link():
    """⛓ The steel master link in the eye of the left lifting strap, which takes the other eye and the crane hook."""
    r, t = 0.025, 0.005
    return base("sling-link", "sling-left-eye", "galvanised-steel", 0.2, "detail", kind="revolve", profile=[[-t, r - t], [t, r - t], [t, r + t], [-t, r + t], [-t, r - t]], axis=[0, 0, 1], origin=[0, r6(SLING_L[50] + 0.012), 0], slender=True)


def sling_solids(scale, profile):
    """🪢 Both lifting straps of one scale."""
    out = []
    for name, side in (("left", 1), ("right", -1)):
        out += sling_belt(scale, profile, side) + [sling_eye(scale, name)]
    return out + ([sling_link()] if scale == 50 else [])


def aids(scale, profile, body, thermal, structure):
    """🧰 Adds the roof curb and the lifting straps to the three solid lists of one scale."""
    curb, slings = curb_solids(scale), sling_solids(scale, profile)
    body += curb + (slings if scale < 500 else [])
    thermal += [ref(f"th-{s['id']}", s["id"], region="curb", **({"layer": "wool" if s["material"] == "mineral-wool" else "sheet"} if scale == 50 else {})) for s in curb]
    structure += [ref(f"member-{s['id']}", s["id"], member=s["bone"], part="member") for s in curb]
    for s in slings:
        thermal.append(ref(f"th-{s['id']}", s["id"], region="sling") if scale < 500 else dict(s, id=f"th-{s['id']}", region="sling"))
        structure.append(ref(f"member-{s['id']}", s["id"], member=s["bone"], part="member") if scale < 500 else dict(s, id=f"member-{s['id']}", member=s["bone"], part="member"))
    mr = max(0.018, FEATURE[scale] / 2)
    structure.append(mass("mass-curb", "curb", "softwood", (CURB_X + 0.27, 0.2, 0), scale))
    for name in ("left", "right"):
        for bone, at in ((f"sling-{name}", [0, r6(Y0 - ORIGIN[f"sling-{name}"][1]), 0]), (f"sling-{name}-eye", [0, -0.014, 0])):
            structure.append(base(f"mass-{bone}", bone, "polyester-webbing", 0.5, "detail", kind="ellipsoid", radii=[mr] * 3, transform={"translation": at}, member=bone, part="mass"))


def pallet_50():
    """🪵 The 800 x 600 mm pallet board by board."""
    out = []
    for k, z in enumerate(ROW_Z):
        out.append(box(f"bottom-board-{k}", "pallet", (-PX, 0, z - BW / 2), (PX, BOARD, z + BW / 2), "softwood", 0.6, cornerRadius=0.003))
    for i, x in enumerate(ROW_X):
        out.append(box(f"blocks-{i}", "pallet", (x - BW / 2, BOARD, ROW_Z[0] - BW / 2), (x + BW / 2, BOARD + BLOCK_H, ROW_Z[0] + BW / 2), "softwood", 0.52, repeat={"count": 3, "translation": [0, 0, 0.25]}))
        out.append(box(f"stringer-{i}", "pallet", (x - BW / 2, 0.10, -PZ), (x + BW / 2, 0.122, PZ), "softwood", 0.58))
    for k, z in enumerate(DECK_Z):
        out.append(box(f"deck-{k}", "pallet", (-PX, 0.122, z - BW / 2), (PX, Y0, z + BW / 2), "softwood", 0.66, cornerRadius=0.003))
    return out


def strap_under(w, y, t=STRAP_T):
    """🎗 The strap under the deck and up both pallet sides, left on the pallet when the strap is cut."""
    a, b = STRAP_X - w / 2, STRAP_X + w / 2
    return [box("strap-under", "pallet", (a, y - t, -PZ - t), (b, y, PZ + t), "steel-strap", 0.22, sheet=True),
            box("strap-side-left", "pallet", (a, y - t, PZ), (b, Y0, PZ + t), "steel-strap", 0.22, sheet=True),
            box("strap-side-right", "pallet", (a, y - t, -PZ - t), (b, Y0, -PZ), "steel-strap", 0.22, sheet=True)]


def W(y):
    """⬆ A height above the fan base as a world height in the stored pose."""
    return Y0 + y


def ref(sid, of, **extra):
    """🔗 A thermal or structure solid that reuses a body solid."""
    return dict({"id": sid, "of": of}, **extra)


def mass(sid, bone, material, at, scale, member=None):
    """⚖ A centre-of-mass marker."""
    mr = max(0.02, FEATURE[scale] / 2)
    if bone == "impeller":
        tr = [r6(at[1] - W(IY)), r6(-at[0]), r6(at[2])]
    else:
        tr = loc(bone, at)
    return base(sid, bone, material, 0.5, "detail", kind="ellipsoid", radii=[mr, mr, mr], transform={"translation": tr}, member=member or bone, part="mass")


def patches(scale, r=GUARD_R):
    """💨 The two outlet patches of the discharge emitters on the bird guard, to the front and to the rear."""
    pt = max(FEATURE[scale], 0.004)
    return [dict(box(f"th-outlet-{name}", "guard", (s * r - pt / 2, W(0.07), -0.04), (s * r + pt / 2, W(0.19), 0.04), "galvanised-steel", 0.5, role="detail"), region="guard", tags=[f"exhaust-{name}"]) for name, s in (("front", 1), ("rear", -1))]


def common_structure(scale, unit_members, imp_member, guard_members, pallet_members, strap=True):
    """🏗 Members, joints and masses that every scale shares in kind."""
    pad = max(FEATURE[scale], 0.008)
    st = [ref(f"member-{m}", m, member="pallet", part="member") for m in pallet_members]
    st += [ref(f"member-{m}", m, member="unit", part="member") for m in unit_members]
    st += [ref(f"member-{m}", m, member="guard", part="member") for m in guard_members]
    st.append(ref(f"member-{imp_member}", imp_member, member="impeller", part="member"))
    if strap:
        st += [ref(f"member-strap-{n}", f"strap-{n}-band", member=f"strap-{n}", part="member") for n in ("left", "right")]
        for n, s in (("left", 1), ("right", -1)):
            w = STRAP_W[scale]
            st.append(dict(box(f"joint-strap-{n}", f"strap-{n}", (STRAP_X - w / 2, Y0 - pad / 2, s * PZ - pad / 2), (STRAP_X + w / 2, Y0 + pad / 2, s * PZ + pad / 2), "steel-strap", 0.5, role="detail"), member=f"strap-{n}", part="joint"))
    st.append(dict(box("joint-unit-seat", "unit", (-PLATE, Y0 - pad / 2, -PLATE), (PLATE, Y0 + pad / 2, PLATE), "softwood", 0.5, role="detail"), member="unit", part="joint"))
    st.append(dict(wheel("joint-bearing", [(0.150, 0), (0.150, max(0.03, pad / 2)), (0.150 + max(pad, 0.012), max(0.03, pad / 2)), (0.150 + max(pad, 0.012), 0)], "motor-housing", 0.5, role="detail"), member="impeller", part="joint"))
    st.append(dict(turned("joint-guard-foot", "guard", [(SKIRT - pad / 2, GUARD_R - pad), (SKIRT + pad / 2, GUARD_R - pad), (SKIRT + pad / 2, GUARD_R + pad), (SKIRT - pad / 2, GUARD_R + pad), (SKIRT - pad / 2, GUARD_R - pad)], "galvanised-steel", 0.5, role="detail"), member="guard", part="joint"))
    st.append(mass("mass-pallet", "pallet", "softwood", (0, 0.133, 0), scale))
    st.append(mass("mass-unit", "unit", "motor-housing", (0, W(0.27), 0), scale))
    st.append(mass("mass-impeller", "impeller", "galvanised-steel", (0, W(IY + 0.08), 0), scale))
    st.append(mass("mass-guard", "guard", "galvanised-steel", (GUARD_R, W(0.135), 0), scale))
    return st


def motor_solid():
    """⚙ The motor under the cowl as one turned body with its bearing shields."""
    return turned("motor", "unit", [(TOP_Y1, 0), (TOP_Y1, 0.07), (0.275, MOTOR_R), (0.42, MOTOR_R), (MOTOR_TOP, 0.06), (MOTOR_TOP, 0)], "motor-housing", 0.3)


def brackets(t, length=0.082):
    """🔩 The four flat bars that carry the cowl on the top plate, over the posts."""
    q = [0, r6(math.sin(math.pi / 8)), 0, r6(math.cos(math.pi / 8))]
    return base("cowl-brackets", "unit", "galvanised-steel", 0.45, kind="box", size=[length, t, 0.03], transform={"rotation": q, "translation": [r6((0.28 + length / 2) * math.cos(math.pi / 4)), r6(TOP_Y1 + t / 2), r6(-(0.28 + length / 2) * math.sin(math.pi / 4))]},
                repeat={"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [0, 0, 0]})


def base_plate(y0, y1, sid="base-plate", **extra):
    """⬜ The square base plate with its round inlet hole."""
    return base(sid, "unit", "galvanised-steel", 0.74, kind="extrude", plane="zx", profile=[[-PLATE, -PLATE], [PLATE, -PLATE], [PLATE, PLATE], [-PLATE, PLATE]], holes=[circle(HOLE)[::-1]], **{"from": y0, "to": y1}, **extra)


def volume_50():
    """🧊 The 1:50 model: every part of the real fan and its pallet."""
    body, thermal, structure = [], [], []
    body += pallet_50()
    body += strap_under(STRAP_W[50], 0.122)
    for n, s in (("left", 1), ("right", -1)):
        body.append(strap_half(50, COWL, n, s))
    top = W(strap_top(COWL, STRAP_W[50]))
    body.append(box("strap-seal", "strap-left", (STRAP_X - 0.012, top + 0.0005, 0.012), (STRAP_X + 0.012, top + 0.0015, 0.047), "steel-strap", 0.12, role="detail", texture=True, sheet=True))
    w, h = PLATE, PLATE - SHEET
    body.append(base("skirt", "unit", "galvanised-steel", 0.7, kind="extrude", plane="zx", profile=[[-w, -w], [w, -w], [w, w], [-w, w]], holes=[[[-h, -h], [-h, h], [h, h], [h, -h]]], **{"from": 0, "to": r6(SKIRT - SHEET)}))
    body.append(base_plate(r6(SKIRT - SHEET), SKIRT, sheet=True))
    body.append(turned("screws", "unit", [(0.008, 0), (0.008, 0.004), (SKIRT, 0.004), (SKIRT, 0.012), (0.033, 0.012), (0.033, 0.0075), (0.04, 0.0075), (0.04, 0)], "galvanised-steel", 0.3, cx=SCREW, cz=SCREW, role="detail",
                       repeat={"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [0, 0, 0]}))
    noz = [(SKIRT, HOLE), (0.05, 0.135), (0.075, 0.122), (0.09, 0.12), (0.09, 0.118), (0.075, 0.12), (0.05, 0.133), (SKIRT, 0.153), (SKIRT, HOLE)]
    body.append(turned("inlet-nozzle", "unit", noz, "galvanised-steel", 0.68))
    body.append(turned("posts", "unit", [(SKIRT, 0), (SKIRT, POST_R), (TOP_Y0, POST_R), (TOP_Y0, 0)], "galvanised-steel", 0.5, cx=POST_C, cz=POST_C,
                       repeat={"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [0, 0, 0]}))
    body.append(turned("top-plate", "unit", [(TOP_Y0, 0.02), (TOP_Y0, TOP_R), (TOP_Y1, TOP_R), (TOP_Y1, 0.02), (TOP_Y0, 0.02)], "galvanised-steel", 0.6, sheet=True))
    body.append(brackets(0.008))
    body.append(motor_solid())
    body.append(turned("cowl", "unit", cowl_shell(), "aluminium", 0.86))
    body.append(box("switch-bracket", "unit", (PLATE, W(0), -0.045), (SW_X0, W(0.165), 0.045), "galvanised-steel", 0.62, sheet=True))
    body.append(box("switch-box", "unit", (SW_X0, W(SW_Y0), -SW_Z), (SW_X1, W(SW_Y1), SW_Z), "grey-plastic", 0.72, cornerRadius=0.006))
    body.append(base("switch-knob", "unit", "grey-plastic", 0.25, "detail", kind="revolve", profile=[[0, 0], [0, KNOB_R], [0.014, 0.02], [0.014, 0.009], [0.02, 0.009], [0.02, 0]], axis=[1, 0, 0], origin=[SW_X1, 0.105, 0]))
    body.append(base("cable-cut", "unit", "cable-sheath", 0.15, "detail", kind="capsule", p0=[0.333, 0.06, 0.02], p1=[0.333, 0.014, 0.02], r0=0.005, r1=0.005))
    body.append(base("cable-motor", "unit", "cable-sheath", 0.15, "detail", kind="capsule", p0=[0.333, 0.15, -0.02], p1=[0.333, 0.252, -0.02], r0=0.005, r1=0.005))
    body.append(base("cable-motor-bend", "unit", "cable-sheath", 0.15, "detail", kind="capsule", p0=[0.333, 0.252, -0.02], p1=[0.3, 0.2585, -0.02], r0=0.005, r1=0.005))
    hoop = [(HOOP_Y0 - WIRE, GUARD_R - WIRE), (HOOP_Y0 + WIRE, GUARD_R - WIRE), (HOOP_Y0 + WIRE, GUARD_R + WIRE), (HOOP_Y0 - WIRE, GUARD_R + WIRE), (HOOP_Y0 - WIRE, GUARD_R - WIRE)]
    body.append(turned("guard-hoops", "guard", hoop, "galvanised-steel", 0.25, role="detail", slender=True, repeat={"count": HOOPS, "translation": [0, HOOP_STEP, 0]}))
    a0 = math.pi / WIRES
    body.append(base("guard-wires", "guard", "galvanised-steel", 0.25, "detail", kind="capsule", p0=[r6(GUARD_R * math.cos(a0)), SKIRT, r6(GUARD_R * math.sin(a0))], p1=[r6(GUARD_R * math.cos(a0)), TOP_Y0, r6(GUARD_R * math.sin(a0))], r0=WIRE, r1=WIRE, slender=True,
                     repeat={"count": WIRES, "rotationAxis": [0, 1, 0], "rotationRad": r6(2 * math.pi / WIRES), "origin": [0, 0, 0]}))
    body.append(wheel("shroud", [(-0.025, EYE_R), (-0.025, EYE_R + 0.0015), (0, EYE_R + 0.0015), (0, IMP_R), (0.0015, IMP_R), (0.0015, EYE_R), (-0.025, EYE_R)], "galvanised-steel", 0.55))
    body.append(base("blades", "impeller", "galvanised-steel", 0.4, kind="extrude", plane="yz", profile=blade_profile(), **{"from": 0.0015, "to": 0.111},
                     repeat={"count": BLADES, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / BLADES), "origin": [0, 0, 0]}))
    body.append(wheel("back-plate", [(0.111, 0), (0.111, IMP_R), (IMP_H, IMP_R), (IMP_H, 0)], "galvanised-steel", 0.5, sheet=True))
    body.append(wheel("hub", [(0.06, 0), (0.06, 0.028), (0.111, 0.04), (0.111, 0)], "galvanised-steel", 0.35))
    body.append(wheel("shaft", [(IMP_H, 0), (IMP_H, 0.012), (0.16, 0.012), (0.16, 0)], "galvanised-steel", 0.3))
    pallet_ids = [s["id"] for s in pallet_50()]
    regions = {"pallet": pallet_ids, "strap": ["strap-under", "strap-side-left", "strap-side-right", "strap-left-band", "strap-right-band"],
               "casing": ["skirt", "base-plate", "screws", "inlet-nozzle", "posts", "top-plate", "cowl-brackets"], "cowl": ["cowl"],
               "switch": ["switch-bracket", "switch-box", "switch-knob", "cable-cut", "cable-motor", "cable-motor-bend"], "guard": ["guard-hoops", "guard-wires"],
               "impeller": ["shroud", "blades", "back-plate", "hub", "shaft"]}
    for region, ids in regions.items():
        thermal += [ref(f"th-{i}", i, region=region) for i in ids]
    thermal.append(dict(motor_solid(), id="th-motor", region="motor"))
    thermal += patches(50)
    structure += common_structure(50, ["skirt", "base-plate", "posts", "top-plate", "cowl-brackets", "cowl", "motor"], "hub", ["guard-hoops", "guard-wires"], pallet_ids)
    structure.append(ref("member-shaft", "shaft", member="impeller", part="member"))
    structure.append(ref("member-back-plate", "back-plate", member="impeller", part="member"))
    aids(50, COWL, body, thermal, structure)
    return {"status": "authored", "denominator": 50, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[50]}


def impeller_wheel(top=IMP_H):
    """🎡 The impeller as one wheel with its open eye, for the coarser scales."""
    return wheel("impeller-wheel", [(0.06, 0), (0.06, 0.03), (0.095, 0.04), (0.095, EYE_R), (0, EYE_R), (0, IMP_R), (top, IMP_R), (top, 0)], "galvanised-steel", 0.45)


def volume_100():
    """🧊 The 1:100 model: deck as one slab, tray base, impeller as one wheel, typified guard of four hoops and eight wires."""
    body, thermal, structure = [], [], []
    pallet = [box(f"bottom-board-{k}", "pallet", (-PX, 0, z - BW / 2), (PX, BOARD, z + BW / 2), "softwood", 0.6) for k, z in enumerate(ROW_Z)]
    for i, x in enumerate(ROW_X):
        pallet.append(box(f"blocks-{i}", "pallet", (x - BW / 2, BOARD, ROW_Z[0] - BW / 2), (x + BW / 2, 0.10, ROW_Z[0] + BW / 2), "softwood", 0.52, repeat={"count": 3, "translation": [0, 0, 0.25]}))
        pallet.append(box(f"stringer-{i}", "pallet", (x - BW / 2, 0.10, -PZ), (x + BW / 2, 0.122, PZ), "softwood", 0.58))
    pallet.append(box("deck", "pallet", (-PX, 0.122, -PZ), (PX, Y0, PZ), "softwood", 0.66))
    body += pallet
    body += strap_under(STRAP_W[100], 0.122)
    for n, s in (("left", 1), ("right", -1)):
        body.append(strap_half(100, COWL, n, s))
    body.append(base_plate(0, SKIRT, sid="base-tray"))
    body.append(turned("screws", "unit", [(SKIRT, 0), (SKIRT, 0.012), (0.045, 0.012), (0.045, 0)], "galvanised-steel", 0.3, cx=SCREW, cz=SCREW, role="detail",
                       repeat={"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [0, 0, 0]}))
    body.append(turned("posts", "unit", [(SKIRT, 0), (SKIRT, POST_R), (0.248, POST_R), (0.248, 0)], "galvanised-steel", 0.5, cx=POST_C, cz=POST_C,
                       repeat={"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [0, 0, 0]}))
    body.append(turned("top-plate", "unit", [(0.248, 0.02), (0.248, TOP_R), (TOP_Y1, TOP_R), (TOP_Y1, 0.02), (0.248, 0.02)], "galvanised-steel", 0.6))
    body.append(brackets(0.015, 0.076))
    body.append(turned("motor", "unit", [(TOP_Y1, 0), (TOP_Y1, MOTOR_R), (MOTOR_TOP, MOTOR_R), (MOTOR_TOP, 0)], "motor-housing", 0.3))
    body.append(turned("cowl", "unit", cowl_shell(), "aluminium", 0.86))
    body.append(box("switch-bracket", "unit", (PLATE, W(0), -0.045), (SW_X0, W(0.165), 0.045), "galvanised-steel", 0.62, sheet=True))
    body.append(box("switch-box", "unit", (SW_X0, W(SW_Y0), -SW_Z), (SW_X1, W(SW_Y1), SW_Z), "grey-plastic", 0.72))
    body.append(base("switch-knob", "unit", "grey-plastic", 0.25, "detail", kind="revolve", profile=[[0, 0], [0, KNOB_R], [0.02, KNOB_R], [0.02, 0]], axis=[1, 0, 0], origin=[SW_X1, 0.105, 0]))
    w = 0.004
    hoop = [(0.06 - w, GUARD_R - w), (0.06 + w, GUARD_R - w), (0.06 + w, GUARD_R + w), (0.06 - w, GUARD_R + w), (0.06 - w, GUARD_R - w)]
    body.append(turned("guard-hoops", "guard", hoop, "galvanised-steel", 0.25, role="detail", slender=True, envelope=True, repeat={"count": 4, "translation": [0, 0.05, 0]}))
    a0 = math.pi / 8
    body.append(base("guard-wires", "guard", "galvanised-steel", 0.25, "detail", kind="capsule", p0=[r6(GUARD_R * math.cos(a0)), SKIRT, r6(GUARD_R * math.sin(a0))], p1=[r6(GUARD_R * math.cos(a0)), 0.25, r6(GUARD_R * math.sin(a0))], r0=w, r1=w, slender=True, envelope=True,
                     repeat={"count": 8, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 4), "origin": [0, 0, 0]}))
    body.append(impeller_wheel())
    body.append(wheel("shaft", [(IMP_H, 0), (IMP_H, 0.012), (0.16, 0.012), (0.16, 0)], "galvanised-steel", 0.3))
    pallet_ids = [s["id"] for s in pallet]
    regions = {"pallet": pallet_ids, "strap": ["strap-under", "strap-side-left", "strap-side-right", "strap-left-band", "strap-right-band"],
               "casing": ["base-tray", "screws", "posts", "top-plate", "cowl-brackets"], "cowl": ["cowl"],
               "switch": ["switch-bracket", "switch-box", "switch-knob"], "guard": ["guard-hoops", "guard-wires"], "impeller": ["impeller-wheel", "shaft"]}
    for region, ids in regions.items():
        thermal += [ref(f"th-{i}", i, region=region) for i in ids]
    thermal.append(dict(turned("th-motor", "unit", [(TOP_Y1, 0), (TOP_Y1, MOTOR_R), (MOTOR_TOP - 0.01, MOTOR_R), (MOTOR_TOP - 0.01, 0)], "motor-housing", 0.3), region="motor"))
    thermal += patches(100)
    structure += common_structure(100, ["base-tray", "posts", "top-plate", "cowl-brackets", "cowl", "motor"], "impeller-wheel", ["guard-hoops", "guard-wires"], pallet_ids)
    structure.append(ref("member-shaft", "shaft", member="impeller", part="member"))
    aids(100, COWL, body, thermal, structure)
    return {"status": "authored", "denominator": 100, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[100]}


COWL_200 = [(0.375, 0.200), (0.375, 0.240), (0.345, 0.300), (0.240, 0.392), (0.120, 0.455), (0.0, 0.480)]
COWL_500 = [(0.375, 0.215), (0.375, 0.260), (0.300, 0.345), (0.150, 0.445), (0.0, 0.480)]


def fan_core(scale, plate_y0, drum_top):
    """🌡 The hollow inside of the fan as thermal solids of its own, for the scales whose body merges it."""
    t = max(FEATURE[scale] / 10, 0.002)
    out = [dict(turned("th-base-tray", "unit", [(0, HOLE), (0, 0.3357), (0.008, 0.3357), (0.008, HOLE), (0, HOLE)], "galvanised-steel", 0.7, sheet=True), region="casing"),
           dict(turned("th-top-plate", "unit", [(plate_y0, 0.02), (plate_y0, TOP_R), (TOP_Y1, TOP_R), (TOP_Y1, 0.02), (plate_y0, 0.02)], "galvanised-steel", 0.6, sheet=True), region="casing"),
           dict(turned("th-motor", "unit", [(TOP_Y1, 0), (TOP_Y1, MOTOR_R), (MOTOR_TOP, MOTOR_R), (MOTOR_TOP, 0)], "motor-housing", 0.3), region="motor"),
           dict(turned("th-guard", "guard", [(SKIRT, GUARD_R - t), (drum_top, GUARD_R - t), (drum_top, GUARD_R), (SKIRT, GUARD_R), (SKIRT, GUARD_R - t)], "galvanised-steel", 0.3), region="guard")]
    return out


def volume_200():
    """🧊 The 1:200 model: pallet of a slab on three rows of feet, base tray, the bird guard as a drum, hollow cowl, switch as one block."""
    body, thermal, structure = [], [], []
    pallet = [box(f"feet-{i}", "pallet", (x - BW / 2, 0, -PZ), (x + BW / 2, 0.10, PZ), "softwood", 0.55) for i, x in enumerate(ROW_X)]
    pallet.append(box("deck", "pallet", (-PX, 0.10, -PZ), (PX, Y0, PZ), "softwood", 0.66))
    body += pallet
    body += strap_under(STRAP_W[200], 0.10)
    for n, s in (("left", 1), ("right", -1)):
        body.append(strap_half(200, COWL_200, n, s))
    body.append(base_plate(0, SKIRT, sid="base-tray"))
    body.append(turned("guard-drum", "guard", [(SKIRT, 0.26), (SKIRT, GUARD_R), (0.232, GUARD_R), (0.232, 0.26), (SKIRT, 0.26)], "galvanised-steel", 0.42, envelope=True))
    body.append(turned("top-plate", "unit", [(0.232, 0.02), (0.232, TOP_R), (TOP_Y1, TOP_R), (TOP_Y1, 0.02), (0.232, 0.02)], "galvanised-steel", 0.6))
    body.append(turned("cowl-carrier", "unit", [(0.232, TOP_R), (0.232, 0.366), (TOP_Y1, 0.36), (TOP_Y1, TOP_R), (0.232, TOP_R)], "galvanised-steel", 0.5))
    body.append(turned("motor", "unit", [(TOP_Y1, 0), (TOP_Y1, MOTOR_R), (MOTOR_TOP - 0.01, MOTOR_R), (MOTOR_TOP - 0.01, 0)], "motor-housing", 0.3))
    body.append(turned("cowl", "unit", cowl_shell(COWL_200, 0.003), "aluminium", 0.86))
    body.append(box("switch-block", "unit", (GUARD_R, W(0), -0.045), (KNOB_X, W(0.155), 0.045), "grey-plastic", 0.7))
    body.append(impeller_wheel())
    body.append(wheel("shaft", [(IMP_H, 0), (IMP_H, 0.015), (0.16, 0.015), (0.16, 0)], "galvanised-steel", 0.3))
    pallet_ids = [s["id"] for s in pallet]
    regions = {"pallet": pallet_ids, "strap": ["strap-under", "strap-side-left", "strap-side-right", "strap-left-band", "strap-right-band"],
               "casing": ["base-tray", "top-plate", "cowl-carrier"], "cowl": ["cowl"], "switch": ["switch-block"], "guard": ["guard-drum"], "impeller": ["impeller-wheel", "shaft"]}
    for region, ids in regions.items():
        thermal += [ref(f"th-{i}", i, region=region) for i in ids]
    thermal.append(dict(turned("th-motor", "unit", [(TOP_Y1, 0), (TOP_Y1, MOTOR_R), (MOTOR_TOP - 0.01, MOTOR_R), (MOTOR_TOP - 0.01, 0)], "motor-housing", 0.3), region="motor"))
    thermal += patches(200)
    structure += common_structure(200, ["base-tray", "top-plate", "cowl-carrier", "cowl", "motor"], "impeller-wheel", ["guard-drum"], pallet_ids)
    structure.append(ref("member-shaft", "shaft", member="impeller", part="member"))
    aids(200, COWL_200, body, thermal, structure)
    return {"status": "authored", "denominator": 200, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[200]}


def volume_500():
    """🧊 The 1:500 model: pallet block, fan drum, filled cowl, switch nub and the widened strap; the thermal list keeps the fan hollow."""
    body, thermal, structure = [], [], []
    body.append(box("pallet-block", "pallet", (-PX, 0, -PZ), (PX, Y0, PZ), "softwood", 0.62))
    for n, s in (("left", 1), ("right", -1)):
        body.append(strap_half(500, COWL_500, n, s))
    body.append(turned("fan-drum", "unit", [(0, 0), (0, PLATE), (0.23, PLATE), (0.23, 0)], "galvanised-steel", 0.5))
    body.append(turned("cowl", "unit", [(0.215, 0)] + [(y, r) for r, y in COWL_500], "aluminium", 0.86))
    body.append(box("switch-block", "unit", (GUARD_R, W(0), -0.05), (0.39, W(0.155), 0.05), "grey-plastic", 0.7))
    body.append(wheel("impeller-wheel", [(0, 0), (0, IMP_R), (IMP_H, IMP_R), (IMP_H, 0)], "galvanised-steel", 0.45))
    thermal.append(ref("th-pallet-block", "pallet-block", region="pallet"))
    thermal += [ref(f"th-strap-{n}", f"strap-{n}-band", region="strap") for n in ("left", "right")]
    thermal += fan_core(500, 0.2505, 0.24)
    thermal.append(dict(turned("th-cowl", "unit", cowl_shell(COWL_500, 0.003), "aluminium", 0.86), region="cowl"))
    thermal.append(ref("th-switch-block", "switch-block", region="switch"))
    thermal.append(dict(impeller_wheel(), id="th-impeller-wheel", region="impeller"))
    thermal += patches(500)
    structure += common_structure(500, ["fan-drum", "cowl"], "impeller-wheel", [], ["pallet-block"])
    structure.append(dict(turned("member-guard", "guard", [(SKIRT, 0.20), (SKIRT, GUARD_R), (0.215, GUARD_R), (0.215, 0.20), (SKIRT, 0.20)], "galvanised-steel", 0.4), member="guard", part="member"))
    aids(500, COWL_500, body, thermal, structure)
    return {"status": "authored", "denominator": 500, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[500]}


def shape(sid, bone, role, z, tone, material, region, geo, filled=True, **extra):
    """✏ One 2D shape with the common fields."""
    s = {"id": sid, "bone": bone, "role": role, "z": round(z, 4), "filled": filled, "tone": tone, "material": material}
    if isinstance(region, list):
        s["regions"] = region
    else:
        s["region"] = region
    s.update(geo)
    s.update(extra)
    return s


def rect(x, y, w, h, **extra):
    """▭ Rectangle geometry."""
    return dict({"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}, **extra)


def poly(points, closed=True):
    """🔷 Polygon or polyline geometry."""
    return {"kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in points]}


def ell(cx, cy, rx, ry=None):
    """⚪ Ellipse geometry."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rx), "ry": r6(ry if ry is not None else rx)}


def line(sid, bone, pts, region, material, role="detail", tone=0.25, z=9.0, closed=False, **extra):
    """🖋 An open or closed unfilled stroke."""
    return shape(sid, bone, role, z, tone, material, region, poly(pts, closed), filled=False, **extra)


def solid(sid, bone, of, z, tone, material, region, filled=True, role="body", **extra):
    """🧿 A shape that is the projection of body solids, for the parts that turn."""
    return shape(sid, bone, role, z, tone, material, region, {"kind": "body", "of": of}, filled=filled, **extra)


def dome(profile, dy=0.0, dx=0.0):
    """🎩 The cowl outline of an elevation from its profile."""
    return poly([(dx + r, dy + y) for r, y in profile] + [(dx - r, dy + y) for r, y in reversed(profile[:-1])])


def strap_shapes(views, scale, profile, zs=(5.42, 5.42, 5.7)):
    """🎗 The two strap halves: bands that are the projections of their solids in the side elevation and the plan, and in the front, where the band of 0.5 mm stands edge-on, one open line along its path that turns with the bone about the viewing direction."""
    e, f, p = views
    for n, s in (("left", 1), ("right", -1)):
        e.append(solid(f"strap-{n}", f"strap-{n}", [f"strap-{n}-band"], zs[0] + (0.001 if n == "right" else 0), 0.22, "steel-strap", "strap"))
        f.append(line(f"strap-{n}-edge", f"strap-{n}", [(s * z, Y0 + y) for y, z in strap_path(profile, STRAP_W[scale])], "strap", "steel-strap", tone=0.22, z=zs[1]))
        p.append(solid(f"strap-{n}", f"strap-{n}", [f"strap-{n}-band"], zs[2], 0.22, "steel-strap", "strap"))


def ring_shapes(sid, r0, r1, z, tone, material, role="body", **extra):
    """🖼 A square ring of the curb in the plan as four mitred boards."""
    c = [(1, 1), (-1, 1), (-1, -1), (1, -1)]
    return [shape(f"{sid}-{k}", "curb", role, z, tone, material, "curb", poly([(CURB_X + a[0] * r0, a[1] * r0), (CURB_X + b[0] * r0, b[1] * r0), (CURB_X + b[0] * r1, b[1] * r1), (CURB_X + a[0] * r1, a[1] * r1)]), **extra) for k, (a, b) in enumerate(zip(c, c[1:] + c[:1]))]


def sling_shapes(views, scale):
    """🪢 The two lifting straps as projections of their solids, because belts and eyes turn in the poses; the run under the base plate is drawn in the side elevation at every scale, because it stands on edge between the legs once the straps are laid flat on the pallet."""
    for i, (v, face) in enumerate(zip(views, (5.395, 5.39, 5.65))):
        for k, n in enumerate(("left", "right")):
            v.append(solid(f"sling-{n}", f"sling-{n}", [f"sling-{n}-leg-front", f"sling-{n}-leg-rear"], face + 0.0001 * k, 0.45, "polyester-webbing", "sling", filled=i > 0, role="detail"))
            if scale == 50 or i != 1:
                v.append(solid(f"sling-{n}-run", f"sling-{n}", [f"sling-{n}-run"], (5.396, 5.391, 5.15)[i] + 0.0001 * k, 0.45, "polyester-webbing", "sling", filled=scale == 50 and i == 2, role="detail"))
            v.append(solid(f"sling-{n}-eye", f"sling-{n}-eye", [f"sling-{n}-bight"], face + 0.005 + 0.0001 * k, 0.45, "polyester-webbing", "sling", filled=scale == 50 or i == 2, role="detail"))
        if scale == 50:
            v.append(solid("sling-link", "sling-left-eye", ["sling-link"], face + 0.008, 0.2, "galvanised-steel", "sling", filled=False, role="detail"))


def curb_shapes_50(views):
    """🏠 The roof curb at 1:50: folded sheet with corner laps, roof flange with its screw holes, timber frame with butt joints, opening."""
    e, f, p = views
    G, S = "galvanised-steel", "softwood"
    for v, dx, z in ((e, 0.0, 5.293), (f, 0.0, 4.333)):
        v.append(shape("curb-wall", "curb", "body", z, 0.82, G, "curb", rect(dx - CURB_R, 0, 2 * CURB_R, 0.398)))
        v.append(shape("curb-frame", "curb", "body", z, 0.66, S, "curb", rect(dx - CURB_R, 0.398, 2 * CURB_R, 0.03), penMm=0.13))
        v.append(line("curb-flange", "curb", [(dx - FLANGE_R, 0.001), (dx + FLANGE_R, 0.001)], "curb", G, z=z + 0.05))
        v.append(line("curb-sheet-lap", "curb", [(dx + 0.262, 0.004), (dx + 0.262, 0.396)], "curb", G, role="texture", z=z + 0.001))
        for k, x in enumerate((-0.2, 0.0, 0.2)):
            v.append(shape(f"curb-frame-nail-{k}", "curb", "detail", z + 0.001, 0.2, S, "curb", ell(dx + x, 0.413, 0.004), filled=False))
    e.append(line("curb-carry-scuff", "curb", [(-0.16, 0.06), (-0.05, 0.085), (0.03, 0.07)], "curb", G, role="texture", z=5.294))
    f.append(line("curb-carry-scuff", "curb", [(-0.21, 0.30), (-0.15, 0.32), (-0.12, 0.31)], "curb", G, role="texture", z=4.334))
    p += ring_shapes("curb-flange", FLANGE_R, CURB_R, 5.002, 0.78, G, penMm=0.18)
    p += ring_shapes("curb-frame", CURB_R, CURB_IN, 5.428, 0.66, S, penMm=0.18)
    for k, (x, z) in enumerate([(sx * 0.36, z) for sx in (1, -1) for z in (-0.2, 0.2)] + [(x, sz * 0.36) for sz in (1, -1) for x in (-0.2, 0.2)]):
        p.append(shape(f"curb-flange-hole-{k}", "curb", "detail", 5.003, 0.2, G, "curb", ell(CURB_X + x, z, 0.005), filled=False))


def geometry_50():
    """🖨 The 1:50 drawing: every part at its true size, each view with its own line work."""
    e, f, p = [], [], []
    G, A, S, P = "galvanised-steel", "aluminium", "softwood", "grey-plastic"
    e.append(shape("bottom-board", "pallet", "body", 5.3, 0.6, S, "pallet", rect(-PX, 0, 2 * PX, BOARD), penMm=0.13))
    for i, x in enumerate(ROW_X):
        e.append(shape(f"block-{i}", "pallet", "body", 5.3, 0.52, S, "pallet", rect(x - BW / 2, BOARD, BW, BLOCK_H), penMm=0.13))
        e.append(shape(f"stringer-end-{i}", "pallet", "body", 5.3, 0.58, S, "pallet", rect(x - BW / 2, 0.10, BW, BOARD), hatch="end-grain", penMm=0.13))
        e.append(line(f"block-grain-{i}", "pallet", [(x - 0.03, 0.035), (x - 0.01, 0.06), (x - 0.025, 0.09)], "pallet", S, role="texture", z=5.31))
        e.append(shape(f"nail-{i}", "pallet", "detail", 5.32, 0.2, S, "pallet", ell(x, 0.133, 0.004), filled=False))
        p.append(shape(f"stringer-{i}", "pallet", "body", 5.122, 0.58, S, "pallet", rect(x - BW / 2, -PZ, BW, 2 * PZ), penMm=0.13))
    e.append(shape("deck-side", "pallet", "body", 5.3, 0.66, S, "pallet", rect(-PX, 0.122, 2 * PX, BOARD), penMm=0.13))
    e.append(line("deck-wane", "pallet", [(-0.31, 0.126), (-0.12, 0.129), (0.02, 0.127)], "pallet", S, role="texture", z=5.31))
    e.append(line("board-split", "pallet", [(0.24, 0.006), (0.31, 0.011), (0.40, 0.009)], "pallet", S, role="texture", z=5.31))
    e.append(shape("strap-side", "pallet", "detail", 5.33, 0.22, "steel-strap", "strap", rect(STRAP_X - 0.008, 0.1215, 0.016, 0.0225)))
    for k, z in enumerate(ROW_Z):
        f.append(shape(f"bottom-board-end-{k}", "pallet", "body", 5.4, 0.6, S, "pallet", rect(z - BW / 2, 0, BW, BOARD), hatch="end-grain", penMm=0.13))
        f.append(shape(f"block-{k}", "pallet", "body", 5.4, 0.52, S, "pallet", rect(z - BW / 2, BOARD, BW, BLOCK_H), penMm=0.13))
        f.append(line(f"block-chamfer-{k}", "pallet", [(z - BW / 2 + 0.012, BOARD), (z - BW / 2 + 0.012, 0.10)], "pallet", S, role="texture", z=5.41))
    f.append(shape("stringer-side", "pallet", "body", 5.4, 0.58, S, "pallet", rect(-PZ, 0.10, 2 * PZ, BOARD), penMm=0.13))
    f.append(line("stringer-knot", "pallet", [(-0.14, 0.106), (-0.125, 0.115), (-0.11, 0.106), (-0.125, 0.103), (-0.14, 0.106)], "pallet", S, role="texture", z=5.41))
    for k, z in enumerate(DECK_Z):
        f.append(shape(f"deck-end-{k}", "pallet", "body", 5.4, 0.66, S, "pallet", rect(z - BW / 2, 0.122, BW, BOARD), hatch="end-grain", penMm=0.13))
        p.append(shape(f"deck-{k}", "pallet", "body", 5.144, 0.66, S, "pallet", rect(-PX, z - BW / 2, 2 * PX, BW), penMm=0.13))
        for i, x in enumerate(ROW_X):
            p.append(shape(f"deck-nail-{k}-{i}", "pallet", "detail", 5.15, 0.2, S, "pallet", ell(x + (0.02 if k % 2 else -0.02), z, 0.004), filled=False))
    p.append(line("deck-crack", "pallet", [(-0.40, 0.118), (-0.36, 0.126), (-0.335, 0.121)], "pallet", S, role="texture", z=5.15))
    for sgn, n in ((1, "left"), (-1, "right")):
        f.append(line(f"strap-side-{n}", "pallet", [(sgn * (PZ + 0.0003), 0.1215), (sgn * (PZ + 0.0003), Y0)], "strap", "steel-strap", z=5.42, tone=0.22))

    e.append(shape("base-skirt", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, 0, 2 * PLATE, SKIRT)))
    e.append(line("plate-fold", "unit", [(-PLATE, 0.027), (PLATE, 0.027)], "casing", G, z=5.3))
    f.append(shape("base-skirt", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, Y0, 2 * PLATE, SKIRT)))
    f.append(line("plate-fold", "unit", [(-PLATE, W(0.027)), (-0.05, W(0.027))], "casing", G, z=5.299))
    f.append(line("plate-fold-2", "unit", [(0.05, W(0.027)), (PLATE, W(0.027))], "casing", G, z=5.299))
    p.append(shape("base-plate", "unit", "body", 5.174, 0.74, G, "casing", rect(-PLATE, -PLATE, 2 * PLATE, 2 * PLATE)))
    for k, (sx, sz) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        p.append(shape(f"screw-washer-{k}", "unit", "detail", 5.18, 0.5, G, "casing", ell(sx * SCREW, sz * SCREW, 0.012)))
        p.append(shape(f"screw-head-{k}", "unit", "detail", 5.19, 0.3, G, "casing", poly([(sx * SCREW + 0.0085 * math.cos(math.pi * j / 3), sz * SCREW + 0.0085 * math.sin(math.pi * j / 3)) for j in range(6)]), filled=False))
        p.append(line(f"grinder-mark-{k}", "unit", [(sx * (SCREW + 0.014), sz * (SCREW - 0.012)), (sx * (PLATE - 0.002), sz * (SCREW - 0.02))], "casing", G, role="texture", z=5.19))
    for k, s in enumerate((-1, 1)):
        e.append(shape(f"screw-washer-{k}", "unit", "detail", 5.31, 0.5, G, "casing", rect(s * SCREW - 0.012, SKIRT, 0.024, 0.003)))
        e.append(shape(f"screw-head-{k}", "unit", "detail", 5.31, 0.3, G, "casing", rect(s * SCREW - 0.0075, 0.033, 0.015, 0.007)))
        e.append(line(f"grinder-mark-{k}", "unit", [(s * SCREW - 0.01, 0.004), (s * SCREW + 0.006, 0.012)], "casing", G, role="texture", z=5.31))
        f.append(shape(f"screw-washer-{k}", "unit", "detail", 5.31, 0.5, G, "casing", rect(s * SCREW - 0.012, W(SKIRT), 0.024, 0.003)))
        f.append(shape(f"screw-head-{k}", "unit", "detail", 5.31, 0.3, G, "casing", rect(s * SCREW - 0.0075, W(0.033), 0.015, 0.007)))
        e.append(shape(f"post-{k}", "unit", "body", 5.19, 0.5, G, "casing", rect(s * POST_C - POST_R, SKIRT, 2 * POST_R, TOP_Y0 - SKIRT)))
        f.append(shape(f"post-{k}", "unit", "body", 5.19, 0.5, G, "casing", rect(s * POST_C - POST_R, W(SKIRT), 2 * POST_R, TOP_Y0 - SKIRT)))
    noz = [(-HOLE, SKIRT), (-0.135, 0.05), (-0.122, 0.075), (-0.12, 0.09), (0.12, 0.09), (0.122, 0.075), (0.135, 0.05), (HOLE, SKIRT)]
    e.append(shape("inlet-nozzle", "unit", "body", 5.1, 0.68, G, "casing", poly(noz)))
    f.append(shape("inlet-nozzle", "unit", "body", 5.1, 0.68, G, "casing", poly([(a, W(b)) for a, b in noz])))
    e.append(line("nozzle-throat", "unit", [(-0.122, 0.075), (0.122, 0.075)], "casing", G, role="texture", z=5.11))
    wheel_ids = ["shroud", "blades", "back-plate", "hub", "shaft"]
    e.append(solid("impeller", "impeller", wheel_ids, 5.2, 0.42, G, "impeller"))
    f.append(solid("impeller", "impeller", wheel_ids, 5.2, 0.42, G, "impeller"))
    e.append(solid("guard", "guard", ["guard-hoops", "guard-wires"], 5.29, 0.25, G, "guard", filled=False, role="detail", penMm=0.1))
    f.append(solid("guard", "guard", ["guard-hoops", "guard-wires"], 5.29, 0.25, G, "guard", filled=False, role="detail", penMm=0.1))
    e.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL)))
    f.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL, dy=Y0)))
    p.append(shape("cowl", "unit", "body", 5.624, 0.86, A, "cowl", ell(0, 0, 0.375)))
    e.append(line("cowl-bead", "unit", [(-0.375, 0.212), (0.375, 0.212)], "cowl", A, z=5.38))
    e.append(line("cowl-shoulder", "unit", [(-0.368, 0.262), (0.368, 0.262)], "cowl", A, role="texture", z=5.38))
    e.append(line("cowl-cap", "unit", [(-0.17, 0.438), (0.17, 0.438)], "cowl", A, role="texture", z=5.38))
    e.append(line("chalk-patch-a", "unit", [(-0.27, 0.30), (-0.20, 0.325), (-0.13, 0.31), (-0.15, 0.285), (-0.23, 0.275)], "cowl", A, role="texture", tone=0.5, z=5.38, closed=True))
    e.append(line("chalk-patch-b", "unit", [(0.02, 0.37), (0.10, 0.39), (0.16, 0.365), (0.09, 0.35)], "cowl", A, role="texture", tone=0.5, z=5.38, closed=True))
    for k, (x, y0, y1) in enumerate(((-0.31, 0.203, 0.236), (-0.18, 0.203, 0.228), (0.05, 0.203, 0.244), (0.26, 0.203, 0.232))):
        e.append(line(f"grease-run-{k}", "unit", [(x, y1), (x + 0.004, (y0 + y1) / 2), (x, y0)], "cowl", A, role="texture", tone=0.35, z=5.38))
    f.append(line("cowl-bead", "unit", [(-0.375, W(0.212)), (0.375, W(0.212))], "cowl", A, z=5.38))
    f.append(line("cowl-cap", "unit", [(-0.17, W(0.438)), (0.17, W(0.438))], "cowl", A, role="texture", z=5.38))
    f.append(line("strap-scratch", "unit", [(0.325, W(0.305)), (0.315, W(0.335)), (0.33, W(0.31))], "cowl", A, role="texture", tone=0.4, z=5.38))
    f.append(line("chalk-patch-c", "unit", [(-0.12, W(0.33)), (-0.03, W(0.36)), (0.05, W(0.335)), (-0.02, W(0.31))], "cowl", A, role="texture", tone=0.5, z=5.38, closed=True))
    for k, (x, y1) in enumerate(((-0.24, 0.24), (-0.07, 0.228), (0.21, 0.238))):
        f.append(line(f"grease-run-{k}", "unit", [(x, W(y1)), (x - 0.004, W(0.22)), (x, W(0.203))], "cowl", A, role="texture", tone=0.35, z=5.38))
    for k, r in enumerate((0.368, 0.17)):
        p.append(shape(f"cowl-ring-{k}", "unit", "texture", 5.63, 0.4, A, "cowl", ell(0, 0, r), filled=False))
    p.append(shape("cowl-cap-screw", "unit", "detail", 5.63, 0.3, A, "cowl", ell(0, 0, 0.01), filled=False))
    p.append(line("chalk-patch-d", "unit", [(-0.26, -0.10), (-0.17, -0.16), (-0.10, -0.09), (-0.16, -0.02), (-0.24, -0.03)], "cowl", A, role="texture", tone=0.5, z=5.63, closed=True))
    p.append(line("dropping", "unit", [(-0.02, 0.21), (0.01, 0.235), (0.035, 0.215), (0.02, 0.19)], "cowl", A, role="texture", tone=0.5, z=5.63, closed=True))
    for k, a in enumerate((20, 140, 250)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        p.append(line(f"grease-streak-{k}", "unit", [(0.30 * c, 0.30 * s), (0.368 * c, 0.368 * s)], "cowl", A, role="texture", tone=0.35, z=5.63))

    e.append(shape("switch-bracket", "unit", "body", 5.045, 0.62, G, "switch", rect(PLATE, 0, SW_X0 - PLATE, 0.165)))
    e.append(shape("switch-box", "unit", "body", 5.3, 0.72, P, "switch", rect(SW_X0, SW_Y0, SW_X1 - SW_X0, SW_Y1 - SW_Y0, r=0.006)))
    e.append(shape("switch-knob", "unit", "detail", 5.31, 0.25, P, "switch", poly([(SW_X1, 0.105 - KNOB_R), (SW_X1 + 0.014, 0.085), (SW_X1 + 0.014, 0.096), (KNOB_X, 0.096), (KNOB_X, 0.114), (SW_X1 + 0.014, 0.114), (SW_X1 + 0.014, 0.125), (SW_X1, 0.105 + KNOB_R)])))
    e.append(line("switch-lid", "unit", [(0.349, SW_Y0), (0.349, SW_Y1)], "switch", P, z=5.32))
    e.append(solid("cables", "unit", ["cable-cut", "cable-motor", "cable-motor-bend"], 5.29, 0.15, "cable-sheath", "switch", role="detail"))
    e.append(line("cable-cut-end", "unit", [(0.326, 0.011), (0.34, 0.016)], "switch", "cable-sheath", role="texture", z=5.32))
    f.append(shape("switch-bracket", "unit", "body", 5.3005, 0.62, G, "switch", rect(-0.045, Y0, 0.09, 0.165)))
    f.append(solid("cables", "unit", ["cable-cut", "cable-motor", "cable-motor-bend"], 5.34, 0.15, "cable-sheath", "switch", role="detail"))
    f.append(shape("switch-box", "unit", "body", 5.3655, 0.72, P, "switch", rect(-SW_Z, W(SW_Y0), 2 * SW_Z, SW_Y1 - SW_Y0, r=0.006)))
    f.append(shape("switch-knob", "unit", "detail", 5.3855, 0.25, P, "switch", ell(0, W(0.105), KNOB_R)))
    f.append(line("switch-pointer", "unit", [(-0.014, W(0.091)), (0.014, W(0.119))], "switch", P, tone=0.9, z=5.39))
    f.append(line("switch-lid", "unit", [(-0.034, W(0.061)), (0.034, W(0.061)), (0.034, W(0.149)), (-0.034, W(0.149))], "switch", P, role="texture", z=5.37, closed=True))
    f.append(line("cable-cut-end", "unit", [(0.013, W(0.011)), (0.027, W(0.015))], "switch", "cable-sheath", role="texture", z=5.39))
    p.append(shape("switch-bracket", "unit", "body", 5.309, 0.62, G, "switch", rect(PLATE, -0.045, SW_X0 - PLATE, 0.09)))
    p.append(shape("switch-box", "unit", "body", 5.3, 0.72, P, "switch", rect(SW_X0, -SW_Z, SW_X1 - SW_X0, 2 * SW_Z)))
    p.append(shape("switch-knob", "unit", "detail", 5.27, 0.25, P, "switch", rect(SW_X1, -KNOB_R, 0.014, 2 * KNOB_R)))
    p.append(shape("switch-knob-grip", "unit", "detail", 5.27, 0.25, P, "switch", rect(SW_X1 + 0.014, -0.009, 0.006, 0.018)))
    curb_shapes_50((e, f, p))
    sling_shapes((e, f, p), 50)
    strap_shapes((e, f, p), 50, COWL)
    p.append(solid("strap-seal", "strap-left", ["strap-seal"], 5.71, 0.12, "steel-strap", "strap", role="detail"))
    e.append(solid("strap-seal", "strap-left", ["strap-seal"], 5.43, 0.12, "steel-strap", "strap", filled=False, role="detail"))
    return {"elevation": e, "front": f, "plan": p}


def geometry_100():
    """🖨 The 1:100 drawing: deck as one slab, tray base, impeller wheel, four typified hoops, the switch with its knob."""
    e, f, p = [], [], []
    G, A, S, P = "galvanised-steel", "aluminium", "softwood", "grey-plastic"
    e.append(shape("bottom-board", "pallet", "body", 5.3, 0.6, S, "pallet", rect(-PX, 0, 2 * PX, BOARD)))
    for i, x in enumerate(ROW_X):
        e.append(shape(f"block-{i}", "pallet", "body", 5.3, 0.52, S, "pallet", rect(x - BW / 2, BOARD, BW, 0.10)))
        p.append(shape(f"stringer-{i}", "pallet", "body", 5.122, 0.58, S, "pallet", rect(x - BW / 2, -PZ, BW, 2 * PZ)))
    e.append(shape("deck", "pallet", "body", 5.31, 0.66, S, "pallet", rect(-PX, 0.122, 2 * PX, BOARD)))
    for k, z in enumerate(ROW_Z):
        f.append(shape(f"block-{k}", "pallet", "body", 5.4, 0.52, S, "pallet", rect(z - BW / 2, 0, BW, 0.10)))
    f.append(shape("stringer-deck", "pallet", "body", 5.41, 0.62, S, "pallet", rect(-PZ, 0.10, 2 * PZ, 0.044)))
    f.append(line("deck-joint", "pallet", [(-PZ, 0.122), (PZ, 0.122)], "pallet", S, z=5.42))
    p.append(shape("deck", "pallet", "body", 5.144, 0.66, S, "pallet", rect(-PX, -PZ, 2 * PX, 2 * PZ)))
    for k in range(4):
        p.append(line(f"deck-joint-{k}", "pallet", [(-PX, -0.1875 + 0.125 * k), (PX, -0.1875 + 0.125 * k)], "pallet", S, z=5.15))
    e.append(shape("strap-side", "pallet", "detail", 5.33, 0.22, "steel-strap", "strap", rect(STRAP_X - 0.008, 0.1215, 0.016, 0.0225)))
    e.append(shape("base-tray", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, 0, 2 * PLATE, SKIRT)))
    f.append(shape("base-tray", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, Y0, 2 * PLATE, SKIRT)))
    p.append(shape("base-tray", "unit", "body", 5.174, 0.74, G, "casing", rect(-PLATE, -PLATE, 2 * PLATE, 2 * PLATE)))
    for k, (sx, sz) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        p.append(shape(f"screw-{k}", "unit", "detail", 5.18, 0.3, G, "casing", ell(sx * SCREW, sz * SCREW, 0.012)))
    for k, s in enumerate((-1, 1)):
        e.append(shape(f"screw-{k}", "unit", "detail", 5.31, 0.3, G, "casing", rect(s * SCREW - 0.012, SKIRT, 0.024, 0.015)))
        f.append(shape(f"screw-{k}", "unit", "detail", 5.31, 0.3, G, "casing", rect(s * SCREW - 0.012, W(SKIRT), 0.024, 0.015)))
        e.append(shape(f"post-{k}", "unit", "body", 5.19, 0.5, G, "casing", rect(s * POST_C - POST_R, SKIRT, 2 * POST_R, 0.218)))
        f.append(shape(f"post-{k}", "unit", "body", 5.19, 0.5, G, "casing", rect(s * POST_C - POST_R, W(SKIRT), 2 * POST_R, 0.218)))
    e.append(solid("impeller", "impeller", ["impeller-wheel", "shaft"], 5.2, 0.45, G, "impeller"))
    f.append(solid("impeller", "impeller", ["impeller-wheel", "shaft"], 5.2, 0.45, G, "impeller"))
    e.append(line("impeller-ring", "unit", [(-IMP_R, IY + 0.02), (IMP_R, IY + 0.02)], "impeller", G, role="detail", z=5.21, tone=0.8))
    f.append(line("impeller-ring", "unit", [(-IMP_R, W(IY + 0.093)), (IMP_R, W(IY + 0.093))], "impeller", G, role="detail", z=5.21, tone=0.8))
    e.append(solid("guard", "guard", ["guard-hoops", "guard-wires"], 5.29, 0.25, G, "guard", filled=False, role="detail"))
    f.append(solid("guard", "guard", ["guard-hoops", "guard-wires"], 5.29, 0.25, G, "guard", filled=False, role="detail"))
    e.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL)))
    f.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL, dy=Y0)))
    p.append(shape("cowl", "unit", "body", 5.624, 0.86, A, "cowl", ell(0, 0, 0.375)))
    e.append(line("cowl-bead", "unit", [(-0.375, 0.215), (0.375, 0.215)], "cowl", A, z=5.38))
    f.append(line("cowl-shoulder", "unit", [(-0.368, W(0.262)), (0.368, W(0.262))], "cowl", A, z=5.38))
    p.append(shape("cowl-ring", "unit", "detail", 5.63, 0.4, A, "cowl", ell(0, 0, 0.17), filled=False))
    e.append(shape("switch-bracket", "unit", "body", 5.045, 0.62, G, "switch", rect(PLATE, 0, SW_X0 - PLATE, 0.165)))
    e.append(shape("switch-box", "unit", "body", 5.3, 0.72, P, "switch", rect(SW_X0, SW_Y0, SW_X1 - SW_X0, SW_Y1 - SW_Y0)))
    e.append(shape("switch-knob", "unit", "detail", 5.31, 0.25, P, "switch", rect(SW_X1, 0.105 - KNOB_R, 0.02, 2 * KNOB_R)))
    f.append(shape("switch-bracket", "unit", "body", 5.3005, 0.62, G, "switch", rect(-0.045, Y0, 0.09, 0.165)))
    f.append(shape("switch-box", "unit", "body", 5.3655, 0.72, P, "switch", rect(-SW_Z, W(SW_Y0), 2 * SW_Z, SW_Y1 - SW_Y0)))
    f.append(shape("switch-knob", "unit", "detail", 5.3855, 0.25, P, "switch", ell(0, W(0.105), KNOB_R)))
    p.append(shape("switch-bracket", "unit", "body", 5.309, 0.62, G, "switch", rect(PLATE, -0.045, SW_X0 - PLATE, 0.09)))
    p.append(shape("switch-box", "unit", "body", 5.3, 0.72, P, "switch", rect(SW_X0, -SW_Z, SW_X1 - SW_X0, 2 * SW_Z)))
    for v, z in ((e, 5.293), (f, 4.333)):
        v.append(shape("curb-flange", "curb", "body", z + 0.05, 0.78, G, "curb", rect(-FLANGE_R, 0, 2 * FLANGE_R, 0.015), penMm=0.13))
        v.append(shape("curb-wall", "curb", "body", z, 0.82, G, "curb", rect(-CURB_R, 0.015, 2 * CURB_R, 0.355)))
        v.append(shape("curb-frame", "curb", "body", z, 0.66, S, "curb", rect(-CURB_R, 0.37, 2 * CURB_R, 0.03), penMm=0.13))
    p += ring_shapes("curb-flange", FLANGE_R, CURB_R, 5.015, 0.78, G, penMm=0.13)
    p += ring_shapes("curb-frame", CURB_R, CURB_IN, 5.40, 0.66, S, penMm=0.13)
    sling_shapes((e, f, p), 100)
    strap_shapes((e, f, p), 100, COWL)
    return {"elevation": e, "front": f, "plan": p}


def geometry_200():
    """🖨 The 1:200 drawing: slab on three feet rows, base tray, guard drum, cowl, switch block, strap 30 mm wide."""
    e, f, p = [], [], []
    G, A, S, P = "galvanised-steel", "aluminium", "softwood", "grey-plastic"
    for i, x in enumerate(ROW_X):
        e.append(shape(f"feet-{i}", "pallet", "body", 5.3, 0.55, S, "pallet", rect(x - BW / 2, 0, BW, 0.10)))
    e.append(shape("deck", "pallet", "body", 5.31, 0.66, S, "pallet", rect(-PX, 0.10, 2 * PX, 0.044)))
    f.append(shape("feet", "pallet", "body", 5.4, 0.55, S, "pallet", rect(-PZ, 0, 2 * PZ, 0.10)))
    f.append(shape("deck", "pallet", "body", 5.41, 0.66, S, "pallet", rect(-PZ, 0.10, 2 * PZ, 0.044)))
    p.append(shape("deck", "pallet", "body", 5.144, 0.66, S, "pallet", rect(-PX, -PZ, 2 * PX, 2 * PZ)))
    e.append(shape("strap-side", "pallet", "detail", 5.33, 0.22, "steel-strap", "strap", rect(STRAP_X - 0.015, 0.0995, 0.03, 0.0445)))
    e.append(shape("base-tray", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, 0, 2 * PLATE, SKIRT)))
    f.append(shape("base-tray", "unit", "body", 5.2975, 0.7, G, "casing", rect(-PLATE, Y0, 2 * PLATE, SKIRT)))
    p.append(shape("base-tray", "unit", "body", 5.174, 0.74, G, "casing", rect(-PLATE, -PLATE, 2 * PLATE, 2 * PLATE)))
    e.append(shape("guard-drum", "guard", "body", 5.29, 0.42, G, ["guard", "impeller"], rect(-GUARD_R, SKIRT, 2 * GUARD_R, 0.202)))
    f.append(shape("guard-drum", "guard", "body", 5.29, 0.42, G, ["guard", "impeller"], rect(-GUARD_R, W(SKIRT), 2 * GUARD_R, 0.202)))
    e.append(solid("impeller", "impeller", ["impeller-wheel", "shaft"], 5.2, 0.45, G, "impeller"))
    f.append(solid("impeller", "impeller", ["impeller-wheel", "shaft"], 5.2, 0.45, G, "impeller"))
    e.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL_200)))
    f.append(shape("cowl", "unit", "body", 5.375, 0.86, A, "cowl", dome(COWL_200, dy=Y0)))
    p.append(shape("cowl", "unit", "body", 5.624, 0.86, A, "cowl", ell(0, 0, 0.375)))
    e.append(shape("switch-block", "unit", "body", 5.3, 0.7, P, "switch", rect(GUARD_R, 0, KNOB_X - GUARD_R, 0.155)))
    f.append(shape("switch-block", "unit", "body", 5.3855, 0.7, P, "switch", rect(-0.045, Y0, 0.09, 0.155)))
    p.append(shape("switch-block", "unit", "body", 5.3, 0.7, P, "switch", rect(GUARD_R, -0.045, KNOB_X - GUARD_R, 0.09)))
    for v, z in ((e, 5.293), (f, 4.333)):
        v.append(shape("curb-flange", "curb", "body", z + 0.05, 0.78, G, "curb", rect(-FLANGE_R, 0, 2 * FLANGE_R, 0.03)))
        v.append(shape("curb-wall", "curb", "body", z, 0.82, G, "curb", rect(-CURB_R, 0.03, 2 * CURB_R, 0.37)))
    p += ring_shapes("curb-flange", FLANGE_R, CURB_R, 5.03, 0.78, G)
    p += ring_shapes("curb-wall", CURB_R, CURB_IN, 5.40, 0.82, G)
    sling_shapes((e, f, p), 200)
    strap_shapes((e, f, p), 200, COWL_200)
    return {"elevation": e, "front": f, "plan": p}


def geometry_500():
    """🖨 The 1:500 drawing: pallet block, fan drum, filled cowl, switch nub, strap widened to 75 mm."""
    e, f, p = [], [], []
    G, A, S, P = "galvanised-steel", "aluminium", "softwood", "grey-plastic"
    core = ["casing", "guard", "impeller", "motor"]
    e.append(shape("pallet-block", "pallet", "body", 5.3, 0.62, S, "pallet", rect(-PX, 0, 2 * PX, Y0)))
    f.append(shape("pallet-block", "pallet", "body", 5.4, 0.62, S, "pallet", rect(-PZ, 0, 2 * PZ, Y0)))
    p.append(shape("pallet-block", "pallet", "body", 5.144, 0.62, S, "pallet", rect(-PX, -PZ, 2 * PX, 2 * PZ)))
    e.append(shape("fan-drum", "unit", "body", 5.2975, 0.5, G, core, rect(-PLATE, 0, 2 * PLATE, 0.23)))
    f.append(shape("fan-drum", "unit", "body", 5.2975, 0.5, G, core, rect(-PLATE, Y0, 2 * PLATE, 0.23)))
    e.append(solid("impeller", "impeller", ["impeller-wheel"], 5.2, 0.45, G, "impeller"))
    e.append(shape("cowl", "unit", "body", 5.375, 0.86, A, ["cowl", "sling"], dome(COWL_500)))
    f.append(shape("cowl", "unit", "body", 5.375, 0.86, A, ["cowl", "sling"], dome(COWL_500, dy=Y0)))
    p.append(shape("cowl", "unit", "body", 5.624, 0.86, A, ["cowl", "sling", "casing", "guard", "impeller", "motor"], ell(0, 0, 0.375)))
    e.append(shape("switch-block", "unit", "body", 5.3, 0.7, P, "switch", rect(GUARD_R, 0, 0.39 - GUARD_R, 0.155)))
    f.append(shape("switch-block", "unit", "body", 5.39, 0.7, P, "switch", rect(-0.05, Y0, 0.10, 0.155)))
    p.append(shape("switch-block", "unit", "body", 5.3, 0.7, P, "switch", rect(GUARD_R, -0.05, 0.39 - GUARD_R, 0.10)))
    for v, z in ((e, 5.30), (f, 4.34)):
        v.append(shape("curb-flange", "curb", "body", z + 0.05, 0.78, G, "curb", rect(-FLANGE_R, 0, 2 * FLANGE_R, 0.08)))
        v.append(shape("curb-wall", "curb", "body", z, 0.82, G, "curb", rect(-0.28, 0.08, 0.56, 0.32)))
    p += ring_shapes("curb-flange", FLANGE_R, 0.28, 5.08, 0.78, G)
    p += ring_shapes("curb-wall", 0.28, 0.205, 5.40, 0.82, G)
    strap_shapes((e, f, p), 500, COWL_500)
    return {"elevation": e, "front": f, "plan": p}


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [{"id": "end-grain", "title": T("Sawn end grain of the pallet boards", "Gesägtes Hirnholz der Palettenbretter"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}]


def representation(scale, geometry):
    """🖨 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


def material(mid, en, de, e, a, rho, k, c, ref_id, src="literature", E=None, f=None):
    """🧪 One material with its thermal and mechanical data."""
    m = {"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
    if E:
        m.update({"elasticModulusPa": E, "strengthPa": f})
    m.update({"source": src, "reference": ref_id})
    return m


MATERIALS = [
    material("aluminium", "Spun aluminium sheet 1.5 mm, chalky grey after twenty years on a roof", "Gedrücktes Aluminiumblech 1,5 mm, nach zwanzig Jahren auf dem Dach kreidig grau", 0.25, 0.45, 2700, 160, 900, "incropera-2018", E=70000000000, f=80000000),
    material("galvanised-steel", "Hot-dip galvanised sheet steel and wire, dull, with white rust and grease film", "Feuerverzinktes Stahlblech und Draht, matt, mit Weißrost und Fettfilm", 0.3, 0.65, 7850, 50, 460, "incropera-2018", E=210000000000, f=140000000),
    material("motor-housing", "Grey painted die-cast aluminium motor housing", "Grau lackiertes Motorgehäuse aus Aluminiumdruckguss", 0.9, 0.7, 2700, 150, 900, "incropera-2018", E=70000000000, f=120000000),
    material("grey-plastic", "Light grey polycarbonate switch enclosure, yellowed", "Hellgraues Schaltergehäuse aus Polycarbonat, vergilbt", 0.9, 0.6, 1200, 0.2, 1250, "en-iso-10456"),
    material("cable-sheath", "Black rubber cable sheath, brittle", "Schwarzer Gummikabelmantel, versprödet", 0.93, 0.9, 1400, 0.25, 1500, "en-iso-10456"),
    material("softwood", "Grey weathered softwood of the pallet", "Grau verwittertes Nadelholz der Palette", 0.9, 0.65, 450, 0.13, 1600, "en-338", E=11000000000, f=24000000),
    material("steel-strap", "Blued steel strapping 16 x 0.5 mm", "Gebläutes Stahlband 16 x 0,5 mm", 0.8, 0.85, 7850, 50, 460, "en-13246", E=210000000000, f=800000000),
    material("mineral-wool", "Mineral wool of the roof curb, 44 mm", "Mineralwolle des Dachsockels, 44 mm", 0.9, 0.6, 60, 0.035, 1030, "en-iso-10456"),
    material("polyester-webbing", "Polyester webbing of the lifting straps, 24 x 5 mm, dusty", "Polyestergurt der Hebebänder, 24 x 5 mm, staubig", 0.9, 0.6, 1380, 0.2, 1300, "en-1492-1", E=5000000000, f=100000000),
]

CIRCUIT = {"key": "fan", "rows": [{"v": 0.5, "supplyTempC": EXHAUST_C, "returnTempC": 21.6}, {"v": 1, "supplyTempC": EXHAUST_C, "returnTempC": 21.8}]}


def layer(lid, en, de, kind, mat, t, k, rho, c, src="literature", ref_id="en-iso-10456"):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref_id}


def region(rid, kind, model, mat, length, geometry, layers, extra, src="authored-estimate", ref_id="roof-fan-catalogues"):
    """🔥 One thermal region with its area from AREA and its heat capacity from its layers."""
    en, de = TEXT["regions"][rid]
    out = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": mat, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.5,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref_id}
    out.update(extra)
    return out


def thermal_model():
    """🌡 The thermal model: exhaust air as the circuit, the motor as the heat source, pallet, strap and switch passive."""
    steel = lambda t: layer("sheet", f"Galvanised steel {t * 1000:g} mm", f"Verzinkter Stahl {t * 1000:g} mm".replace(".", ","), "metal", "galvanised-steel", t, 50, 7850, 460, ref_id="en-10346")
    return {
        "minimumAirPassageM": 0.025,
        "environment": {"airTempC": OUT_C, "meanRadiantTempC": 2, "relativeHumidity": 0.7, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "fan", "title": T(*TEXT["operating"]), "levels": [{"v": 0, "title": T(*TEXT["level-0"])}, {"v": 0.5, "title": T(*TEXT["level-05"])}, {"v": 1, "title": T(*TEXT["level-1"])}]}],
        "regions": [
            region("cowl", "surface", "hydronic", "aluminium", 0.75, "horizontal-plate-up", [layer("sheet", "Aluminium sheet 1.5 mm", "Aluminiumblech 1,5 mm", "metal", "aluminium", COWL_T, 160, 2700, 900, ref_id="en-485-2")],
                   {"hydronic": dict(CIRCUIT, flowPosition=1, filmM2KW=0.25)}),
            region("motor", "engine", "operating", "motor-housing", 0.16, "cylinder", [layer("housing", "Die-cast housing 5 mm", "Druckgussgehäuse 5 mm", "metal", "motor-housing", 0.005, 150, 2700, 900, ref_id="en-60034-1")],
                   {"operating": {"key": "fan", "heatW": MOTOR_LOSS_W}, "ratedPowerW": MOTOR_W, "ratedPowerBasis": "electrical-input", "hidden": T(*TEXT["motor-hidden"])}, ref_id="en-60034-1"),
            region("casing", "surface", "hydronic", "galvanised-steel", 0.595, "horizontal-plate-up", [steel(SHEET)], {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.05)}),
            region("impeller", "surface", "hydronic", "galvanised-steel", 0.4, "cylinder", [steel(0.0015)], {"hydronic": dict(CIRCUIT, flowPosition=0.3, filmM2KW=0.02)}),
            region("guard", "surface", "hydronic", "galvanised-steel", 0.004, "cylinder", [steel(0.004)], {"hydronic": dict(CIRCUIT, flowPosition=0.9, filmM2KW=0.02)}),
            region("switch", "surface", "passive", "grey-plastic", 0.1, "vertical-plate", [layer("enclosure", "Polycarbonate enclosure 3 mm", "Polycarbonatgehäuse 3 mm", "polymer", "grey-plastic", 0.003, 0.2, 1200, 1250)], {}, src="literature", ref_id="en-60947-3"),
            region("pallet", "surface", "passive", "softwood", 0.8, "horizontal-plate-up", [layer("timber", "Softwood board 22 mm", "Nadelholzbrett 22 mm", "timber", "softwood", 0.022, 0.13, 450, 1600, ref_id="en-338")], {}, src="literature", ref_id="en-338"),
            region("strap", "surface", "passive", "steel-strap", 0.016, "vertical-plate", [layer("band", "Steel band 0.5 mm", "Stahlband 0,5 mm", "metal", "steel-strap", STRAP_T, 50, 7850, 460, ref_id="en-13246")], {}, src="literature", ref_id="en-13246"),
            region("curb", "surface", "passive", "galvanised-steel", 0.4, "vertical-plate", [layer("wool", "Mineral wool 44 mm", "Mineralwolle 44 mm", "insulation", "mineral-wool", 0.044, 0.035, 60, 1030), layer("sheet", "Galvanised steel 1 mm", "Verzinkter Stahl 1 mm", "metal", "galvanised-steel", 0.001, 50, 7850, 460, ref_id="en-10346")], {}),
            region("sling", "surface", "passive", "polyester-webbing", 0.024, "vertical-plate", [layer("webbing", "Polyester webbing 5 mm", "Polyestergurt 5 mm", "polymer", "polyester-webbing", SLING_T[50], 0.2, 1380, 1300, ref_id="en-1492-1")], {}, src="literature", ref_id="en-1492-1"),
        ],
        "emitters": [
            {"id": f"exhaust-{n}", "kind": "fan", "title": T(*TEXT[f"emitter-{n}"]), "anchor": f"discharge-{n}", "directionDeg": d, "diameterM": 0.45, "operatingKey": "fan", "volumeFlowM3S": r6(FLOW_M3S / 2), "temperatureRiseK": EXHAUST_C - OUT_C,
             "source": "authored-estimate", "reference": "roof-fan-catalogues"} for n, d in (("front", 0), ("rear", 180))],
        "assumptions": [T(*a) for a in TEXT["thermal-assumptions"]],
    }


def binding(regions, stored):
    """🌬 The region binding of a pose: nothing in the sun; the pallet on the floor, the base on the deck when stored."""
    out = {}
    for r in regions:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if r == "pallet":
            b = {"exposedFraction": 0.92, "sunlitFraction": 0, "contact": {"fraction": 0.08, "tempC": OUT_C}}
        if r == "casing" and stored:
            b = {"exposedFraction": 0.99, "sunlitFraction": 0, "contact": {"fraction": 0.01, "tempC": OUT_C}}
        out[r] = b
    return out


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    ids = ["component", "reclaimed", "used", "hvac", "ventilation", "extract-air", "fan", "roof-fan", "centrifugal-fan", "impeller", "electric-motor", "roof", "aluminium", "galvanised-steel", "base-plate", "bird-guard", "isolator-switch", "pallet", "softwood", "steel-strap", "lifting-strap", "roof-curb", "strapped", "dismantled", "rotating", "operating", "thermal"]
    return [{"id": t, "title": known[t] if t in known else T(*NEW_TAGS[t])} for t in ids]


def document():
    """📄 The whole asset document."""
    thermal = thermal_model()
    regions = [r["id"] for r in thermal["regions"]]
    post_a = 4 * math.pi * (POST_R ** 2 - 0.006 ** 2)
    post_i = 4 * (math.pi / 4 * (POST_R ** 4 - 0.006 ** 4) + math.pi * (POST_R ** 2 - 0.006 ** 2) * POST_C ** 2)
    bt = TEXT["bones"]
    bones = [
        {"id": "floor", "parent": None, "title": T(*bt["floor"]), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "floor", "title": T(*bt["pallet"]), "x": 0, "y": 0, "angleDeg": 0, "lengthM": PX, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_PALLET), "comX": 0, "comY": 0.085, "distribution": "point", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": r6(5 * BW * BOARD), "secondMomentM4": float(f"{5 * BW * BOARD ** 3 / 12:.4e}"), "extremeFibreM": BOARD / 2, "material": "softwood", "title": T(*bt["pallet-section"])}},
        {"id": "curb", "parent": "floor", "title": T(*bt["curb"]), "x": CURB_X, "y": 0, "angleDeg": 0, "lengthM": CURB_R, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_CURB), "comX": 0, "comY": 0.2, "distribution": "point", "source": "authored-estimate", "reference": "roof-fan-catalogues"},
         "section": {"areaM2": r6(8 * (CURB_R + CURB_IN) * 0.001), "secondMomentM4": float(f"{8 / 3 * 0.001 * (CURB_R ** 3 + CURB_IN ** 3):.4e}"), "extremeFibreM": CURB_R, "material": "galvanised-steel", "title": T(*bt["curb-section"])}},
        {"id": "travel", "parent": "floor", "title": T(*bt["travel"]), "x": 0, "y": Y0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -1.2, "maxM": 0}},
        {"id": "hoist", "parent": "floor", "title": T(*bt["hoist"]), "x": 0, "y": Y0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4.0}},
        {"id": "unit", "parent": "travel", "title": T(*bt["unit"]), "x": 0, "y": 0, "angleDeg": 0, "lengthM": PLATE, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 4.0},
         "mass": {"kg": r6(M_UNIT), "comX": 0.01, "comY": 0.25, "distribution": "point", "source": "authored-estimate", "reference": "roof-fan-catalogues"},
         "section": {"areaM2": r6(post_a), "secondMomentM4": float(f"{post_i:.4e}"), "extremeFibreM": POST_C + POST_R, "material": "galvanised-steel", "title": T(*bt["unit-section"])}},
        {"id": "guard", "parent": "unit", "title": T(*bt["guard"]), "x": 0, "y": 0, "angleDeg": 0, "lengthM": GUARD_R, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_GUARD), "comX": 0, "comY": 0.135, "distribution": "point", "source": "authored-estimate", "reference": "roof-fan-catalogues"},
         "section": {"areaM2": r6(WIRES * math.pi * WIRE ** 2), "secondMomentM4": float(f"{WIRES / 2 * math.pi * WIRE ** 2 * GUARD_R ** 2:.4e}"), "extremeFibreM": GUARD_R, "material": "galvanised-steel", "title": T(*bt["guard-section"])}},
        {"id": "impeller", "parent": "unit", "title": T(*bt["impeller"]), "x": 0, "y": IY, "angleDeg": 90, "lengthM": IMP_H, "joint": {"type": "revolute", "continuousTwist": True},
         "mass": {"kg": r6(M_IMP), "comX": 0.08, "comY": 0, "distribution": "point", "source": "authored-estimate", "reference": "roof-fan-catalogues"},
         "section": {"areaM2": r6(math.pi * 0.012 ** 2), "secondMomentM4": float(f"{math.pi / 4 * 0.012 ** 4:.4e}"), "extremeFibreM": 0.012, "material": "galvanised-steel", "title": T(*bt["impeller-section"])}},
    ]
    for n, s, lim in (("left", 1, {"twistMinDeg": -120, "twistMaxDeg": 0}), ("right", -1, {"twistMinDeg": 0, "twistMaxDeg": 120})):
        bones.append({"id": f"strap-{n}", "parent": "pallet", "title": T(*bt[f"strap-{n}"]), "x": STRAP_X, "y": Y0, "z": s * PZ, "angleDeg": 0, "lengthM": 0.016, "joint": dict({"type": "revolute", "minDeg": 0, "maxDeg": 0}, **lim),
                      "mass": {"kg": M_STRAP_HALF, "comX": 0, "comY": 0.25, "distribution": "point", "source": "literature", "reference": "en-13246"},
                      "section": {"areaM2": 0.000008, "secondMomentM4": float(f"{0.016 * STRAP_T ** 3 / 12:.4e}"), "extremeFibreM": STRAP_T / 2, "material": "steel-strap", "title": T(*bt["strap-section"])}})
    webbing = {"areaM2": r6(0.024 * SLING_T[50]), "secondMomentM4": float(f"{0.024 * SLING_T[50] ** 3 / 12:.4e}"), "extremeFibreM": SLING_T[50] / 2, "material": "polyester-webbing", "title": T(*bt["sling-section"])}
    for n, s in (("left", 1), ("right", -1)):
        lay = {"twistMinDeg": 0, "twistMaxDeg": 90} if s > 0 else {"twistMinDeg": -90, "twistMaxDeg": 0}
        fold = {"twistMinDeg": -65, "twistMaxDeg": 180} if s > 0 else {"twistMinDeg": -180, "twistMaxDeg": 65}
        o = ORIGIN[f"sling-{n}"]
        bones.append({"id": f"sling-{n}", "parent": "hoist", "title": T(*bt[f"sling-{n}"]), "x": 0, "y": r6(o[1] - Y0), "z": o[2], "angleDeg": 0, "lengthM": 0.3, "joint": dict({"type": "revolute", "minDeg": 0, "maxDeg": 0}, **lay),
                      "mass": {"kg": M_SLING, "comX": 0, "comY": 0.12, "distribution": "point", "source": "authored-estimate", "reference": "en-1492-1"}, "section": webbing})
        bones.append({"id": f"sling-{n}-eye", "parent": f"sling-{n}", "title": T(*bt[f"sling-{n}-eye"]), "x": 0, "y": r6(Y0 + SLING_HINGE - o[1]), "z": 0, "angleDeg": 0, "twistDeg": -s * SLING_REST, "lengthM": SLING_END, "joint": dict({"type": "revolute", "minDeg": 0, "maxDeg": 0}, **fold),
                      "mass": {"kg": M_SLING_EYE[n], "comX": 0, "comY": 0.15, "distribution": "point", "source": "authored-estimate", "reference": "en-1492-1"}, "section": webbing})
    at = TEXT["anchors"]
    anchors, ground, slings, curb = [], [], [], []
    k = 0
    for x in (-0.35, 0.35):
        for z in (-0.25, 0.25):
            ground.append(f"pallet-ground-{k}")
            anchors.append({"id": f"pallet-ground-{k}", "bone": "pallet", "x": x, "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.10, "frictionCoefficient": 0.5, "title": T(at["ground"][0].format(k + 1), at["ground"][1].format(k + 1))})
            k += 1
    k = 0
    for x in (-PLATE, PLATE):
        for z in (-SLING_Z, SLING_Z):
            slings.append(f"sling-{k}")
            anchors.append({"id": f"sling-{k}", "bone": "unit", "x": x, "y": 0, "z": z, "kind": "support", "support": "pin", "title": T(at["sling"][0].format(k + 1), at["sling"][1].format(k + 1))})
            k += 1
    k = 0
    for x in (-0.39, 0.39):
        for z in (-0.39, 0.39):
            curb.append(f"curb-{k}")
            anchors.append({"id": f"curb-{k}", "bone": "curb", "x": x, "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.06, "footprintWidthM": 0.06, "frictionCoefficient": 0.5, "title": T(at["curb"][0].format(k + 1), at["curb"][1].format(k + 1))})
            k += 1
    anchors.append({"id": "discharge-front", "bone": "guard", "x": GUARD_R, "y": 0.13, "z": 0, "kind": "emitter", "title": T(*at["discharge-front"])})
    anchors.append({"id": "discharge-rear", "bone": "guard", "x": -GUARD_R, "y": 0.13, "z": 0, "kind": "emitter", "title": T(*at["discharge-rear"])})
    anchors.append({"id": "cowl-centre", "bone": "unit", "x": 0, "y": 0.30, "z": 0, "kind": "load", "title": T(*at["cowl-centre"])})
    anchors.append({"id": "inlet", "bone": "unit", "x": 0, "y": SKIRT, "z": 0, "kind": "load", "title": T(*at["inlet"])})
    off = {"fan": 0}
    none = {"exhaust-front": 0, "exhaust-rear": 0}
    full = {"exhaust-front": 1, "exhaust-rear": 1}
    open_strap = {"strap-left": {"twistDeg": -TWIST}, "strap-right": {"twistDeg": TWIST}}
    raised = {"hoist": {"dy": LIFT_DY}, "unit": {"dy": LIFT_DY}, "sling-left-eye": {"twistDeg": r6(SLING_REST + SLING_LEAN)}, "sling-right-eye": {"twistDeg": r6(-SLING_REST - SLING_LEAN)}}
    on_curb = {"travel": {"dx": CURB_X}, "unit": {"dy": CURB_DY}, "sling-left": {"twistDeg": 90}, "sling-right": {"twistDeg": -90}, "sling-left-eye": {"twistDeg": -60}, "sling-right-eye": {"twistDeg": 60}}
    taut = {b: raised[b] for b in ("sling-left-eye", "sling-right-eye")}
    lt = TEXT["loads"]
    wind = {"id": "wind", "kind": "wind", "title": T(*lt["wind"]), "anchor": "cowl-centre", "fxN": WIND_N, "fyN": 0, "source": "authored-estimate", "reference": "en-1991-1-4"}
    suction = {"id": "suction", "kind": "imposed", "title": T(*lt["suction"]), "anchor": "inlet", "fxN": 0, "fyN": -SUCTION_N, "source": "authored-estimate", "reference": "roof-fan-catalogues"}
    pt = TEXT["poses"]
    poses = [
        {"id": "stored", "title": T(*pt["stored"][0]), "description": T(*pt["stored"][1]), "bones": {}, "ground": "authored", "contacts": ground + curb,
         "thermal": {"operating": off, "regions": binding(regions, True), "emitters": none}, "loads": []},
        {"id": "lifted", "title": T(*pt["lifted"][0]), "description": T(*pt["lifted"][1]), "bones": dict(open_strap, **raised), "ground": "authored", "contacts": ground + curb + slings,
         "thermal": {"operating": off, "regions": binding(regions, False), "emitters": none}, "loads": []},
        {"id": "reinstalled", "title": T(*pt["reinstalled"][0]), "description": T(*pt["reinstalled"][1]), "bones": dict(open_strap, **on_curb, impeller={"twistDeg": 25}), "ground": "authored", "contacts": ground + curb,
         "thermal": {"operating": {"fan": 1}, "regions": binding(regions, False), "emitters": full}, "loads": [wind, suction]},
        {"id": "reinstalled-off", "title": T(*pt["reinstalled-off"][0]), "description": T(*pt["reinstalled-off"][1]), "bones": dict(open_strap, **on_curb), "ground": "authored", "contacts": ground + curb,
         "thermal": {"operating": off, "regions": binding(regions, False), "emitters": none}, "loads": [wind]},
    ]
    ct = TEXT["clips"]
    ramp = [{"t": 0, "v": 0}, {"t": 1, "v": 0}, {"t": 4, "v": 1}, {"t": 10, "v": 1}]
    clips = [
        {"id": "lift", "title": T(*ct["lift"][0]), "description": T(*ct["lift"][1]), "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 3, "pose": "stored", "ease": "out", "bones": open_strap}, {"t": 4.5, "pose": "stored", "ease": "smooth", "bones": dict(open_strap, **taut)}, {"t": 8.5, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in ground + curb] + [{"anchor": a, "fromS": 4.5, "toS": 10} for a in slings],
         "phases": [{"id": "cut-strap", "fromS": 0, "toS": 3, "title": T(*ct["lift-phases"][0])}, {"id": "hook-on", "fromS": 3, "toS": 4.5, "title": T(*ct["lift-phases"][1])}, {"id": "hoist", "fromS": 4.5, "toS": 8.5, "title": T(*ct["lift-phases"][2])}, {"id": "hold", "fromS": 8.5, "toS": 10, "title": T(*ct["lift-phases"][3])}],
         "events": [{"t": 1, "kind": "motion", "title": T(*ct["lift-events"][0]), "target": "strap-left"}, {"t": 4.7, "kind": "contact-off", "title": T(*ct["lift-events"][1]), "target": "unit"}],
         "tracks": []},
        {"id": "impeller-spin", "title": T(*ct["spin"][0]), "description": T(*ct["spin"][1]), "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "linear", "bones": {"impeller": {"twistDeg": 0}}}, {"t": 1, "pose": "reinstalled-off", "ease": "in", "bones": {"impeller": {"twistDeg": 0}}},
                  {"t": 4, "pose": "reinstalled", "ease": "linear", "bones": {"impeller": {"twistDeg": 1080}}}, {"t": 10, "pose": "reinstalled", "ease": "linear", "bones": {"impeller": {"twistDeg": 5400}}}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in ground + curb],
         "phases": [{"id": "still", "fromS": 0, "toS": 1, "title": T(*ct["spin-phases"][0])}, {"id": "run-up", "fromS": 1, "toS": 4, "title": T(*ct["spin-phases"][1])}, {"id": "running", "fromS": 4, "toS": 10, "title": T(*ct["spin-phases"][2])}],
         "events": [{"t": 1, "kind": "operating", "title": T(*ct["spin-events"][0]), "target": "fan"}, {"t": 4, "kind": "operating", "title": T(*ct["spin-events"][1]), "target": "fan"}],
         "tracks": [{"target": "operating:fan", "ease": "linear", "keys": ramp}, {"target": "emitter:exhaust-front", "ease": "linear", "keys": ramp}, {"target": "emitter:exhaust-rear", "ease": "linear", "keys": ramp}]},
    ]
    fmt = dict(fan=M_FAN, total=M_TOTAL, pallet=M_PALLET, unit=M_UNIT, imp=M_IMP, guard=M_GUARD, curb=M_CURB, cowl=M_UNIT_PARTS["cowl"])
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Roof Exhaust Fan", "Gebrauchter Dachventilator"), "summary": T(TEXT["summary"][0].format(**fmt), TEXT["summary"][1].format(**fmt)),
        "tags": tags(), "provenance": {"author": "Semio staffage component authors (used and reclaimed completion, row 57)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": T(*TEXT["notes"])},
        "dimensions": {"heightM": r6(Y0 + HEIGHT), "widthM": r6(PX - CURB_X + FLANGE_R), "depthM": WIDTH_Z, "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "floor", "bones": bones},
        "volumes": {"50": volume_50(), "100": volume_100(), "200": volume_200(), "500": volume_500()},
        "anchors": anchors,
        "representations": {"50": representation(50, geometry_50()), "100": representation(100, geometry_100()), "200": representation(200, geometry_200()), "500": representation(500, geometry_500())},
        "symbols": [], "poses": poses, "clips": clips, "thermal": thermal,
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [T(a[0].format(**fmt), a[1].format(**fmt)) for a in TEXT["structure-assumptions"]], "clinical": False},
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print("[DEBUG] unit " + ", ".join(f"{k} {m:.2f}" for k, m in M_UNIT_PARTS.items()))
    print("[DEBUG] impeller " + ", ".join(f"{k} {m:.2f}" for k, m in M_IMP_PARTS.items()))
    print(f"[DEBUG] unit {M_UNIT:.2f} guard {M_GUARD:.2f} impeller {M_IMP:.2f} fan {M_FAN:.2f} pallet {M_PALLET:.2f} total {M_TOTAL:.2f} kg; cowl area {cowl_area():.3f} m2; strap top {strap_top(COWL, 0.016):.4f}")
