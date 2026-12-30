"""🌬 Authoritative generator of the used rectangular duct stack: every hand-chosen number of three galvanised 600 x 300 mm duct sections of 1.5 m, a flat 90 degree bend with guide vanes and a reducer on two trapeze hangers and a Euro pallet, drawn in 2D and modelled in 3D scale by scale, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(os.path.dirname(HERE))
SLUG = "used-rectangular-duct-stack"


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


L = 1.5
HALF = 0.30
DH = 0.30
FL = 0.03
S = 0.00088
FL_T = {50: 0.012, 100: 0.0225, 200: 0.03}
PX0, PX1, PHALF, PH = 0.15, 1.35, 0.40, 0.144
SKID, BLOCK_H, BOARD = 0.022, 0.078, 0.022
BLOCK_X = (0.0, 0.5275, 1.055)
BLOCK_Z = ((-0.40, -0.30), (-0.0725, 0.0725), (0.30, 0.40))
DECK_Z = ((-0.40, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.40))
RAIL_X = {"trapeze-a": 0.40, "trapeze-b": 1.10}
RAIL_W, RAIL_H, RAIL_T, RAIL_LIP = 0.041, 0.021, 0.0025, 0.007
ROD_Z, ROD_R, ROD_LEN = 0.36, 0.005, 0.45
NUT_AF, NUT_H = 0.017, 0.008
Y_RAIL = PH
YB = {1: PH + RAIL_H, 2: PH + RAIL_H + 0.36, 3: PH + RAIL_H + 0.72}
Y_FIT = YB[3] + DH
FIT_TOP = Y_FIT + DH + 2 * FL
RED_X0, RED_LEN, RED_SMALL = 0.06, 0.50, 0.20
CX, CZ, RI, RO, COLLAR = 1.42, -0.25, 0.10, 0.70, 0.05
BEND_X0 = CX - RO - FL
VANES = (0.22, 0.36, 0.52)
KINK = 0.035
CORNER_IN = 0.024
ORIGIN = {"floor": (0.0, 0.0), "pallet": (0.0, 0.0),
          "trapeze-a-carrier": (RAIL_X["trapeze-a"], Y_RAIL), "trapeze-a": (RAIL_X["trapeze-a"], Y_RAIL),
          "trapeze-b-carrier": (RAIL_X["trapeze-b"], Y_RAIL), "trapeze-b": (RAIL_X["trapeze-b"], Y_RAIL),
          "duct-1": (0.0, YB[1]), "duct-2-carrier": (0.0, YB[2]), "duct-2": (0.0, YB[2]), "duct-3": (0.0, YB[3]),
          "reducer": (RED_X0, Y_FIT), "bend": (BEND_X0, Y_FIT)}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

STEEL, WOOD = 7850.0, 520.0
FLANGE_KGM, CORNER_KG = 0.95, 0.11


def frame_kg(w, h):
    """🖼 The mass of one corner-flange frame round a w x h duct end."""
    return 2 * (w + h + 2 * FL) * FLANGE_KGM + 4 * CORNER_KG


M_DUCT_PARTS = {"shell": 2 * (2 * HALF + DH) * L * S * STEEL, "flanges": 2 * frame_kg(2 * HALF, DH)}
M_DUCT = sum(M_DUCT_PARTS.values())
BEND_SHEET_M2 = 2 * (math.pi / 4 * (RO ** 2 - RI ** 2) + 2 * COLLAR * (RO - RI)) + (math.pi / 2 * (RI + RO) + 4 * COLLAR) * DH + math.pi / 2 * sum(VANES) * DH
M_BEND_PARTS = {"sheet": BEND_SHEET_M2 * S * STEEL, "flanges": 2 * frame_kg(2 * HALF, DH)}
M_BEND = sum(M_BEND_PARTS.values())
RED_SLANT = math.hypot(RED_LEN, HALF - RED_SMALL)
RED_SHEET_M2 = 2 * (HALF + RED_SMALL) * RED_LEN + 2 * RED_SLANT * DH
M_RED_PARTS = {"sheet": RED_SHEET_M2 * S * STEEL, "flanges": frame_kg(2 * HALF, DH) + frame_kg(2 * RED_SMALL, DH)}
M_RED = sum(M_RED_PARTS.values())
RAIL_A = (RAIL_W + 2 * (RAIL_H - RAIL_T) + 2 * (RAIL_LIP - RAIL_T)) * RAIL_T
M_TRAP_PARTS = {"rail": RAIL_A * 2 * PHALF * STEEL, "rods": 2 * 0.49 * ROD_LEN, "nuts": 4 * 0.012 + 4 * 0.01}
M_TRAP = sum(M_TRAP_PARTS.values())
PALLET_M3 = (PX1 - PX0) * BOARD * sum(b - a for a, b in DECK_Z) + 3 * 2 * PHALF * 0.145 * BOARD + sum(0.145 * (b - a) * BLOCK_H for a, b in BLOCK_Z) * 3 + (PX1 - PX0) * SKID * sum(b - a for a, b in BLOCK_Z)
M_PALLET = PALLET_M3 * WOOD
M_TOTAL = 3 * M_DUCT + M_BEND + M_RED + 2 * M_TRAP + M_PALLET
SEC_DUCT_A = 2 * (2 * HALF + DH) * S
SEC_DUCT_I = 2 * (2 * HALF * S * (DH / 2) ** 2) + 2 * (S * DH ** 3 / 12)
SEC_RAIL_I = 1.1e-8
SEC_ROD_A = 58e-6

FLOW_M3S = 0.9
SUPPLY_C, ROOM_C = 30.0, 18.0
RUN_Y = 2.80
CONNECT_N = 30.0
AREA = {"duct-run": 11.4, "stack": 11.5, "hangers": 0.36, "pallet": 3.2}


def loc(bone, x, y):
    """📍 World side-elevation coordinates as local coordinates of a bone."""
    ox, oy = ORIGIN[bone]
    return r6(x - ox), r6(y - oy)


def solid(sid, bone, material, tone, role="body", **fields):
    """🧱 The common fields of a solid."""
    s = {"id": sid, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(fields)
    return s


def box(sid, bone, lo, hi, material, tone, role="body", **extra):
    """🧊 A box solid from world bounds (x0, y0, z0) and (x1, y1, z1) in the rest frame of its bone."""
    ox, oy = ORIGIN[bone]
    return solid(sid, bone, material, tone, role, kind="box", size=[r6(hi[0] - lo[0]), r6(hi[1] - lo[1]), r6(hi[2] - lo[2])],
                 transform={"translation": [r6((lo[0] + hi[0]) / 2 - ox), r6((lo[1] + hi[1]) / 2 - oy), r6((lo[2] + hi[2]) / 2)]}, **extra)


def tube(sid, bone, x0, x1, ylo, yhi, z0, z1, wall, material, tone, **extra):
    """📦 A rectangular tube along x: outer section ylo..yhi by z0..z1 with a wall, pushed from x0 to x1 (world)."""
    ox, oy = ORIGIN[bone]
    a, b = r6(ylo - oy), r6(yhi - oy)
    return solid(sid, bone, material, tone, kind="extrude", plane="yz", profile=[[a, z0], [b, z0], [b, z1], [a, z1]],
                 holes=[[[r6(a + wall), r6(z0 + wall)], [r6(a + wall), r6(z1 - wall)], [r6(b - wall), r6(z1 - wall)], [r6(b - wall), r6(z0 + wall)]]],
                 **{"from": r6(x0 - ox), "to": r6(x1 - ox)}, **extra)


def zring(sid, bone, x0, x1, ylo, yhi, z0, z1, wall, material, tone, **extra):
    """🖼 A rectangular ring in a plane across z: outer x0..x1 by ylo..yhi with a wall, pushed from z0 to z1 (world)."""
    ox, oy = ORIGIN[bone]
    a, b, c, d = r6(x0 - ox), r6(x1 - ox), r6(ylo - oy), r6(yhi - oy)
    return solid(sid, bone, material, tone, kind="extrude", plane="xy", profile=[[a, c], [b, c], [b, d], [a, d]],
                 holes=[[[r6(a + wall), r6(c + wall)], [r6(a + wall), r6(d - wall)], [r6(b - wall), r6(d - wall)], [r6(b - wall), r6(c + wall)]]],
                 **{"from": r6(z0), "to": r6(z1)}, **extra)


def vprism(sid, bone, pts, y0, y1, material, tone, role="body", **extra):
    """🏛 A vertical prism: a plan polygon of world (x, z) points pushed from y0 to y1 (world)."""
    ox, oy = ORIGIN[bone]
    return solid(sid, bone, material, tone, role, kind="extrude", plane="zx", profile=[[r6(z), r6(x - ox)] for x, z in pts], **{"from": r6(y0 - oy), "to": r6(y1 - oy)}, **extra)


def arc(r, n, a0=90.0, a1=180.0):
    """🌙 Points of the bend arc of radius r about the centre of curvature, from the front opening to the side opening."""
    return [(CX + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), CZ + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]


def bend_path(r, n, b_z=CZ - COLLAR, a_x=CX + COLLAR):
    """↩ The centre line of a bend wall of radius r with its two straight collars, in plan (x, z)."""
    return [(a_x, CZ + r)] + arc(r, n) + [(CX - r, b_z)]


def bend_outline(n, ri=RI, ro=RO, a_x=CX + COLLAR, b_z=CZ - COLLAR):
    """🥐 The plan outline of the bend cheek: outer wall, side opening, inner wall, front opening."""
    return [(a_x, CZ + ro)] + arc(ro, n) + [(CX - ro, b_z), (CX - ri, b_z)] + arc(ri, max(3, n // 2))[::-1] + [(a_x, CZ + ri)]


def vane_path(r, n, kink=0.0):
    """🍃 The centre line of a guide vane of radius r; a kink bends its leading edge at the front opening outwards."""
    pts = arc(r, n)
    if kink:
        pts[0] = (CX, CZ + r + kink)
    return pts


def band(path, t):
    """〰 A thin band of thickness t along an open path, as a closed polygon."""
    left, right = [], []
    for k, (x, z) in enumerate(path):
        a = path[max(k - 1, 0)]
        b = path[min(k + 1, len(path) - 1)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dz)
        nx, nz = -dz / n * t / 2, dx / n * t / 2
        left.append((x + nx, z + nz))
        right.append((x - nx, z - nz))
    return left + right[::-1]


def circle(cx, cz, r, n=12):
    """⭕ A regular polygon standing for a circle in plan."""
    return [(cx + r * math.cos(2 * math.pi * k / n), cz + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def channel_profile():
    """🔩 The true section of the 41 x 21 x 2.5 mm strut channel, open side down with its two lips, about its bottom centre."""
    w, h, t, lip = RAIL_W / 2, RAIL_H, RAIL_T, RAIL_LIP
    return [[-w, 0], [-w + lip, 0], [-w + lip, t], [-w + t, t], [-w + t, h - t], [w - t, h - t], [w - t, t], [w - lip, t], [w - lip, 0], [w, 0], [w, h], [-w, h]]


BENT = {}
RED_PLAN = [(RED_X0, -HALF), (RED_X0 + RED_LEN, -RED_SMALL), (RED_X0 + RED_LEN, RED_SMALL), (RED_X0, HALF)]
G, Z = "galvanised-steel", "zinc-plated-steel"


def duct_solids(n, t):
    """📦 One straight section: the hollow shell with its true wall and the two flange frames t deep."""
    b, y = f"duct-{n}", YB[n]
    return [tube(f"{b}-shell", b, 0.0, L, y, y + DH, -HALF, HALF, S, G, 0.8),
            tube(f"{b}-flange-rear", b, 0.0, t, y - FL, y + DH + FL, -HALF - FL, HALF + FL, FL, G, 0.72),
            tube(f"{b}-flange-front", b, L - t, L, y - FL, y + DH + FL, -HALF - FL, HALF + FL, FL, G, 0.72)]


def bend_solids(t, n, vanes, kink=0.0, widen=0.0):
    """↪ The bend: two cheeks, inner and outer wall, guide vanes and the two flange frames t deep; widen moves the walls out to the flange outline and drops the frames."""
    prefix = ""
    y0, y1 = Y_FIT + FL - widen, Y_FIT + FL + DH + widen
    ri, ro, bz = RI - widen, RO + widen, CZ - COLLAR - widen
    xa = CX + COLLAR + widen
    outline = bend_outline(n, ri, ro, xa, bz)
    out = [vprism(f"{prefix}bend-cheek-bottom", "bend", outline, y0, y0 + S, G, 0.8, sheet=True),
           vprism(f"{prefix}bend-cheek-top", "bend", outline, y1 - S, y1, G, 0.8, sheet=True),
           vprism(f"{prefix}bend-wall-outer", "bend", band(bend_path(ro - S / 2, n, bz, xa), S), y0, y1, G, 0.78, **BENT),
           vprism(f"{prefix}bend-wall-inner", "bend", band(bend_path(ri + S / 2, max(3, n // 2), bz, xa), S), y0, y1, G, 0.78, **BENT)]
    if widen:
        return out
    for k, r in enumerate(vanes):
        out.append(vprism(f"{prefix}bend-vane-{k}", "bend", band(vane_path(r, n, kink if k == 1 else 0.0), S), y0, y1, G, 0.7, **BENT))
    out.append(tube(f"{prefix}bend-flange-front", "bend", CX + COLLAR - t, CX + COLLAR, Y_FIT, FIT_TOP, CZ + RI - FL, CZ + RO + FL, FL, G, 0.72))
    out.append(zring(f"{prefix}bend-flange-side", "bend", CX - RO - FL, CX - RI + FL, Y_FIT, FIT_TOP, CZ - COLLAR, CZ - COLLAR + t, FL, G, 0.72))
    return out


def reducer_solids(t, widen=0.0):
    """🔻 The reducer: bottom and top plate, the two converging side walls and its two flange frames t deep; widen moves the walls out to the flange outline and drops the frames."""
    prefix = ""
    y0, y1 = Y_FIT + FL - widen, Y_FIT + FL + DH + widen
    x1 = RED_X0 + RED_LEN
    a, b = HALF + widen, RED_SMALL + widen
    plan = [(RED_X0, -a), (x1, -b), (x1, b), (RED_X0, a)]
    out = [vprism(f"{prefix}reducer-bottom", "reducer", plan, y0, y0 + S, G, 0.8, sheet=True),
           vprism(f"{prefix}reducer-top", "reducer", plan, y1 - S, y1, G, 0.8, sheet=True),
           vprism(f"{prefix}reducer-wall-right", "reducer", band([(RED_X0, -a + S / 2), (x1, -b + S / 2)], S), y0, y1, G, 0.78, **BENT),
           vprism(f"{prefix}reducer-wall-left", "reducer", band([(RED_X0, a - S / 2), (x1, b - S / 2)], S), y0, y1, G, 0.78, **BENT)]
    if widen:
        return out
    return out + [
            tube(f"{prefix}reducer-flange-large", "reducer", RED_X0, RED_X0 + t, Y_FIT, FIT_TOP, -HALF - FL, HALF + FL, FL, G, 0.72),
            tube(f"{prefix}reducer-flange-small", "reducer", x1 - t, x1, Y_FIT, FIT_TOP, -RED_SMALL - FL, RED_SMALL + FL, FL, G, 0.72)]


def rod_solids(bone, slender=False):
    """🪛 The two cut threaded rods M10 of one trapeze."""
    extra = {"slender": True} if slender else {}
    x = RAIL_X[bone]
    return [vprism(f"{bone}-rod-{name}", bone, circle(x, side * ROD_Z, ROD_R), Y_RAIL + 0.004, Y_RAIL + RAIL_H + ROD_LEN, Z, 0.5, **extra) for side, name in ((-1, "right"), (1, "left"))]


def refs(prefix, solids, **fields):
    """🔗 References of a thermal or structure list to body solids."""
    return [dict({"id": f"{prefix}-{s['id']}", "of": s["id"]}, **fields) for s in solids]


def mass_marker(scale, bone, x, y, z, material, mr=None):
    """⚖ The marker of a centre of mass."""
    mr = mr or max(0.02, FEATURE[scale] / 2)
    ox, oy = ORIGIN[bone]
    return {"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.5, "radii": [mr, mr, mr],
            "transform": {"translation": [r6(x - ox), r6(y - oy), r6(z)]}, "member": bone, "part": "mass"}


def joints_and_masses(scale, t):
    """🧷 The bearing pads between the stacked parts and the centres of mass."""
    pad = max(FEATURE[scale], 0.008)
    hw = max(RAIL_W, FEATURE[scale]) / 2
    out = []
    for bone, x in RAIL_X.items():
        out.append(dict(box(f"joint-{bone}-deck", bone, (x - hw, Y_RAIL - pad / 2, -PHALF), (x + hw, Y_RAIL + pad / 2, PHALF), "softwood", 0.5, role="detail"), member=bone, part="joint"))
        out.append(dict(box(f"joint-duct-1-{bone}", "duct-1", (x - hw, YB[1] - pad / 2, -HALF), (x + hw, YB[1] + pad / 2, HALF), G, 0.5, role="detail"), member="duct-1", part="joint"))
    for n in (2, 3):
        for name, x0 in (("rear", 0.0), ("front", L - t)):
            out.append(dict(box(f"joint-duct-{n}-{name}", f"duct-{n}", (x0, YB[n] - FL - pad / 2, -HALF - FL), (x0 + t, YB[n] - FL + pad / 2, HALF + FL), G, 0.5, role="detail"), member=f"duct-{n}", part="joint"))
    out.append(dict(box("joint-reducer", "reducer", (RED_X0, Y_FIT - pad / 2, -HALF), (RED_X0 + t, Y_FIT + pad / 2, HALF), G, 0.5, role="detail"), member="reducer", part="joint"))
    out.append(dict(box("joint-bend", "bend", (CX + COLLAR - t, Y_FIT - pad / 2, CZ + RI - FL), (CX + COLLAR, Y_FIT + pad / 2, HALF), G, 0.5, role="detail"), member="bend", part="joint"))
    out.append(mass_marker(scale, "pallet", (PX0 + PX1) / 2, 0.111, 0.0, "softwood"))
    for n in (1, 2, 3):
        out.append(mass_marker(scale, f"duct-{n}", L / 2, DUCT500_Y[n][0] if scale == 500 else YB[n], 0.0, G, FEATURE[scale] / 2))
    out.append(mass_marker(scale, "reducer", RED_X0 + 0.23, Y_FIT + FL + DH / 2, 0.0, G))
    out.append(mass_marker(scale, "bend", CX - 0.33, Y_FIT + FL + DH / 2, CZ + 0.33, G))
    for bone, x in RAIL_X.items():
        out.append(mass_marker(scale, bone, x, Y_RAIL + RAIL_H - max(RAIL_H, FEATURE[scale]) / 2, 0.0, Z, FEATURE[scale] / 2))
    return out


DUCT500_Y = {1: (PH, YB[2] - FL), 2: (YB[2] - FL, YB[3] - FL), 3: (YB[3] - FL, Y_FIT)}
SEALANT = {"duct-1": ((-0.25, 0.02, YB[1] + DH + 0.016), (0.10, 0.27, YB[1] - 0.015)),
           "duct-2": ((-0.31, -0.12, YB[2] - 0.016),),
           "duct-3": ((-0.05, 0.28, YB[3] + DH + 0.015),)}
SEALANT_BEND_FRONT = ((0.02, 0.33, FIT_TOP - 0.014), (-0.10, 0.06, Y_FIT + 0.013))
SEALANT_BEND_SIDE = (0.81, 1.09, FIT_TOP - 0.015)
PATCH = (0.85, 1.15, YB[2] + 0.05, YB[2] + 0.25)


def pallet_boxes(deck, cross, blocks, skids):
    """🪵 Pallet boards as boxes from hand-chosen lists of world bounds."""
    out = []
    for group, items, tone in (("deck", deck, 0.66), ("cross", cross, 0.6), ("block", blocks, 0.58), ("skid", skids, 0.62)):
        out += [box(f"pallet-{group}-{k}", "pallet", lo, hi, "softwood", tone) for k, (lo, hi) in enumerate(items)]
    return out


def volume_50():
    """🧊 The 1:50 model: every board of the pallet, the true channel section, hollow ducts, the bend with its three vanes."""
    body = pallet_boxes(
        [((PX0, PH - BOARD, a), (PX1, PH, b)) for a, b in DECK_Z],
        [((PX0 + x, PH - 2 * BOARD, -PHALF), (PX0 + x + 0.145, PH - BOARD, PHALF)) for x in BLOCK_X],
        [((PX0 + x, SKID, a), (PX0 + x + 0.145, SKID + BLOCK_H, b)) for x in BLOCK_X for a, b in BLOCK_Z],
        [((PX0, 0.0, a), (PX1, SKID, b)) for a, b in BLOCK_Z])
    pallet = list(body)
    hang = []
    for bone, x in RAIL_X.items():
        ox, oy = ORIGIN[bone]
        hang.append(solid(f"{bone}-rail", bone, Z, 0.55, kind="extrude", plane="xy", profile=channel_profile(), **{"from": -PHALF, "to": PHALF}))
        hang += rod_solids(bone)
        for side, name in ((-1, "right"), (1, "left")):
            hang.append(vprism(f"{bone}-nut-{name}", bone, circle(x, side * ROD_Z, NUT_AF / 2 / math.cos(math.pi / 6), 6), Y_RAIL + RAIL_H, Y_RAIL + RAIL_H + NUT_H, Z, 0.45))
    ducts = {n: duct_solids(n, FL_T[50]) for n in (1, 2, 3)}
    red, bend = reducer_solids(FL_T[50]), bend_solids(FL_T[50], 12, VANES, KINK)
    body += hang + ducts[1] + ducts[2] + ducts[3] + red + bend
    body.append(box("duct-2-patch", "duct-2", (PATCH[0], PATCH[2], -HALF - 0.001), (PATCH[1], PATCH[3], -HALF), G, 0.9, role="detail", texture=True, sheet=True))
    for bone, strips in SEALANT.items():
        for k, (za, zb, y) in enumerate(strips):
            body.append(box(f"{bone}-sealant-{k}", bone, (L, y - 0.005, za), (L + 0.002, y + 0.005, zb), "sealant", 0.3, role="detail", texture=True))
    for k, (za, zb, y) in enumerate(SEALANT_BEND_FRONT):
        body.append(box(f"bend-sealant-front-{k}", "bend", (CX + COLLAR, y - 0.005, za), (CX + COLLAR + 0.002, y + 0.005, zb), "sealant", 0.3, role="detail", texture=True))
    xa, xb, y = SEALANT_BEND_SIDE
    body.append(box("bend-sealant-side", "bend", (xa, y - 0.005, CZ - COLLAR - 0.002), (xb, y + 0.005, CZ - COLLAR), "sealant", 0.3, role="detail", texture=True))
    thermal = refs("th", pallet, region="pallet") + refs("th", hang, region="hangers") + refs("th", ducts[1] + red + bend, region="stack") + refs("th", ducts[2] + ducts[3], region="duct-run")
    thermal.append(outlet_patch(50))
    structure = members(pallet, hang, ducts, red, bend) + joints_and_masses(50, FL_T[50])
    return {"status": "authored", "denominator": 50, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[50]}


def members(pallet, hang, ducts, red, bend):
    """🏗 The member references of the structure list."""
    out = refs("member", pallet, member="pallet", part="member")
    out += [dict({"id": f"member-{s['id']}", "of": s["id"]}, member=s["bone"], part="member") for s in hang if "nut" not in s["id"]]
    for n in (1, 2, 3):
        out += refs("member", ducts[n], member=f"duct-{n}", part="member")
    out += refs("member", [s for s in red if "vane" not in s["id"]], member="reducer", part="member")
    out += refs("member", [s for s in bend if "vane" not in s["id"]], member="bend", part="member")
    return out


def outlet_patch(scale):
    """💨 The outlet patch of the supply-air emitter in the open end of the second section."""
    pt = max(FEATURE[scale], 0.004)
    return dict(box("th-outlet-patch", "duct-2", (L - pt, YB[2] + 0.05, -max(0.02, pt / 2)), (L, YB[2] + 0.25, max(0.02, pt / 2)), G, 0.5, role="detail"), region="duct-run", tags=["supply-air"])


def rail_box(bone, half_w, y0, y1):
    """🔩 A channel rail generalised to a box."""
    x = RAIL_X[bone]
    return box(f"{bone}-rail", bone, (x - half_w, y0, -PHALF), (x + half_w, y1, PHALF), Z, 0.55)


def volume_100():
    """🧊 The 1:100 model: the deck as one slab, closed rail boxes, flanges 22.5 mm deep, three plain vanes."""
    pallet = pallet_boxes(
        [((PX0, PH - BOARD, -PHALF), (PX1, PH, PHALF))],
        [((PX0 + x, PH - 2 * BOARD, -PHALF), (PX0 + x + 0.145, PH - BOARD, PHALF)) for x in BLOCK_X],
        [((PX0 + x, SKID, a), (PX0 + x + 0.145, SKID + BLOCK_H, b)) for x in BLOCK_X for a, b in BLOCK_Z],
        [((PX0, 0.0, a), (PX1, SKID, b)) for a, b in BLOCK_Z])
    hang = []
    for bone in RAIL_X:
        hang.append(rail_box(bone, RAIL_W / 2, Y_RAIL, Y_RAIL + RAIL_H))
        hang += rod_solids(bone, slender=True)
    ducts = {n: duct_solids(n, FL_T[100]) for n in (1, 2, 3)}
    red, bend = reducer_solids(FL_T[100]), bend_solids(FL_T[100], 8, VANES)
    body = pallet + hang + ducts[1] + ducts[2] + ducts[3] + red + bend
    thermal = refs("th", pallet, region="pallet") + refs("th", hang, region="hangers") + refs("th", ducts[1] + red + bend, region="stack") + refs("th", ducts[2] + ducts[3], region="duct-run")
    thermal.append(outlet_patch(100))
    structure = members(pallet, hang, ducts, red, bend) + joints_and_masses(100, FL_T[100])
    return {"status": "authored", "denominator": 100, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[100]}


LEG_H = 0.10


def volume_200():
    """🧊 The 1:200 model: pallet as a 44 mm deck on nine legs, rails 45 x 30 mm, flanges 30 mm deep, the bend without vanes."""
    pallet = pallet_boxes(
        [((PX0, LEG_H, -PHALF), (PX1, PH, PHALF))], [],
        [((PX0 + x, 0.0, a), (PX0 + x + 0.145, LEG_H, b)) for x in BLOCK_X for a, b in BLOCK_Z], [])
    hang = []
    for bone in RAIL_X:
        hang.append(rail_box(bone, 0.0225, Y_RAIL + RAIL_H - 0.03, Y_RAIL + RAIL_H))
        hang += rod_solids(bone, slender=True)
    ducts = {n: duct_solids(n, FL_T[200]) for n in (1, 2, 3)}
    red, bend = reducer_solids(FL_T[200]), bend_solids(FL_T[200], 6, ())
    body = pallet + hang + ducts[1] + ducts[2] + ducts[3] + red + bend
    thermal = refs("th", pallet, region="pallet") + refs("th", hang, region="hangers") + refs("th", ducts[1] + red + bend, region="stack") + refs("th", ducts[2] + ducts[3], region="duct-run")
    thermal.append(outlet_patch(200))
    structure = members(pallet, hang, ducts, red, bend) + joints_and_masses(200, FL_T[200])
    return {"status": "authored", "denominator": 200, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[200]}


B500_HALF = HALF + FL
RAIL500 = 0.075
W500 = S
F500 = 0.075


def frame_500(n, end, x0, x1):
    """🖼 One end frame of a 1:500 section block: 75 mm bars round the opening, the upper bar 30 mm deeper so that the openings of all three sections are alike."""
    b, (ya, yb) = f"duct-{n}", DUCT500_Y[n]
    oy = ORIGIN[b][1]
    a, c, lo, hi, z = r6(ya - oy), r6(yb - oy), r6(ya - oy + F500), r6(DH - F500), B500_HALF - F500
    return solid(f"{b}-flange-{end}", b, G, 0.76, kind="extrude", plane="yz", profile=[[a, -B500_HALF], [c, -B500_HALF], [c, B500_HALF], [a, B500_HALF]],
                 holes=[[[lo, -z], [lo, z], [hi, z], [hi, -z]]], **{"from": r6(x0), "to": r6(x1)})


def volume_500():
    """🧊 The 1:500 model: pallet block, three hollow tubes at their flange outline with an end frame of 75 mm bars at both ends, the bend and the reducer as hollow shells at their flange outline, rails 75 x 75 mm."""
    pallet = [box("pallet-block", "pallet", (PX0, 0.0, -PHALF), (PX1, PH, PHALF), "softwood", 0.62)]
    hang = []
    for bone in RAIL_X:
        hang.append(rail_box(bone, RAIL500 / 2, Y_RAIL + RAIL_H - RAIL500, Y_RAIL + RAIL_H))
        hang += rod_solids(bone, slender=True)
    ducts = {n: [tube(f"duct-{n}-shell", f"duct-{n}", 0.0, L, DUCT500_Y[n][0], DUCT500_Y[n][1], -B500_HALF, B500_HALF, W500, G, 0.78),
                 frame_500(n, "rear", 0.0, F500), frame_500(n, "front", L - F500, L)] for n in (1, 2, 3)}
    red, bend = reducer_solids(0.075, widen=FL), bend_solids(0.075, 8, (), widen=FL)
    body = pallet + hang + ducts[1] + ducts[2] + ducts[3] + red + bend
    thermal = refs("th", pallet, region="pallet") + refs("th", hang, region="hangers") + refs("th", ducts[1] + red + bend, region="stack") + refs("th", ducts[2] + ducts[3], region="duct-run")
    thermal.append(outlet_patch(500))
    structure = members(pallet, hang, ducts, red, bend) + joints_and_masses(500, 0.075)
    return {"status": "authored", "denominator": 500, "body": body, "thermal": thermal, "structure": structure, "decisions": DECISIONS_3D[500]}


def shape(sid, bone, role, z, tone, material, region, geo, filled=True, **extra):
    """✏ One 2D shape with the common fields."""
    s = {"id": sid, "bone": bone, "role": role, "z": round(z, 4), "filled": filled, "tone": tone, "material": material, "region": region}
    s.update(geo)
    s.update(extra)
    return s


def rect(x0, y0, x1, y1):
    """▭ Rectangle geometry from two corners."""
    return {"kind": "rect", "x": r6(min(x0, x1)), "y": r6(min(y0, y1)), "w": r6(abs(x1 - x0)), "h": r6(abs(y1 - y0))}


def er(bone, x0, y0, x1, y1):
    """▭ A rectangle of the side elevation from world bounds, in the frame of its bone."""
    ox, oy = ORIGIN[bone]
    return rect(x0 - ox, y0 - oy, x1 - ox, y1 - oy)


def poly(points, closed=True):
    """🔷 Polygon or polyline geometry."""
    return {"kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in points]}


def ring(x0, y0, x1, y1, a0, b0, a1, b1):
    """🖼 A rectangular frame as a path: outer rectangle and the opening as a hole."""
    x0, y0, x1, y1, a0, b0, a1, b1 = (r6(v) for v in (x0, y0, x1, y1, a0, b0, a1, b1))
    return {"kind": "path", "d": f"M {x0} {y0} L {x1} {y0} L {x1} {y1} L {x0} {y1} Z M {a0} {b0} L {a0} {b1} L {a1} {b1} L {a1} {b0} Z"}


def ering(bone, x0, y0, x1, y1, wall):
    """🖼 A frame of the side elevation from world bounds, in the frame of its bone."""
    ox, oy = ORIGIN[bone]
    return ring(x0 - ox, y0 - oy, x1 - ox, y1 - oy, x0 - ox + wall, y0 - oy + wall, x1 - ox - wall, y1 - oy - wall)


def line(sid, bone, pts, region, material, role="detail", tone=0.25, z=9.0, closed=False, **extra):
    """🖋 An open or closed unfilled stroke."""
    return shape(sid, bone, role, z, tone, material, region, poly(pts, closed), filled=False, **extra)


def eline(sid, bone, pts, region, material, **kw):
    """🖋 A stroke of the side elevation from world points."""
    ox, oy = ORIGIN[bone]
    return line(sid, bone, [(x - ox, y - oy) for x, y in pts], region, material, **kw)


def channel_path():
    """🔩 The channel section of the rail end in the side elevation, in the frame of its trapeze."""
    return {"kind": "path", "d": "M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in channel_profile()) + " Z"}


def dz(znear):
    """👁 The paint order of the side elevation: nearer to the viewer on the right is later."""
    return 5 - znear


W, SW = "softwood", "pallet"


def pallet_elevation(e, deck_y, blocks_y, hatch):
    """🪵 The long side of the pallet: skid, three blocks, the ends of the cross boards and the edge of the deck."""
    extra = {"hatch": "end-grain"} if hatch else {}
    if deck_y[0] > blocks_y[1] + 1e-9:
        e.append(shape("pallet-skid", "pallet", "body", dz(-PHALF), 0.62, W, SW, rect(PX0, 0, PX1, SKID)))
        for k, x in enumerate(BLOCK_X):
            e.append(shape(f"pallet-cross-{k}", "pallet", "body", dz(-PHALF), 0.6, W, SW, rect(PX0 + x, blocks_y[1], PX0 + x + 0.145, deck_y[0]), **extra))
    for k, x in enumerate(BLOCK_X):
        e.append(shape(f"pallet-block-{k}", "pallet", "body", dz(-PHALF) - 0.01, 0.58, W, SW, rect(PX0 + x, blocks_y[0], PX0 + x + 0.145, deck_y[0])))
    e.append(shape("pallet-deck", "pallet", "body", dz(-PHALF), 0.66, W, SW, rect(PX0, deck_y[0], PX1, deck_y[1])))


def pallet_front(f, deck_z, deck_y, cross_y, blocks_y, skid, hatch):
    """🪵 The short side of the pallet from ahead: skid ends, blocks, the front cross board and the ends of the deck boards."""
    extra = {"hatch": "end-grain"} if hatch else {}
    zf = 5 + PX1
    for k, (a, b) in enumerate(BLOCK_Z):
        if skid:
            f.append(shape(f"pallet-skid-{k}", "pallet", "body", zf, 0.62, W, SW, rect(a, 0, b, SKID), **extra))
        f.append(shape(f"pallet-block-{k}", "pallet", "body", zf - 0.01, 0.58, W, SW, rect(a, blocks_y[0], b, deck_y[0])))
    if cross_y:
        f.append(shape("pallet-cross", "pallet", "body", zf, 0.6, W, SW, rect(-PHALF, cross_y[0], PHALF, cross_y[1])))
    for k, (a, b) in enumerate(deck_z):
        f.append(shape(f"pallet-deck-{k}", "pallet", "body", zf, 0.66, W, SW, rect(a, deck_y[0], b, deck_y[1]), **extra))


def duct_elevation(e, n, t, region):
    """📦 The right side panel of a straight section between its two flange frames."""
    b = f"duct-{n}"
    e.append(shape(f"{b}-shell", b, "body", dz(-HALF), 0.8, G, region, rect(0, 0, L, DH)))
    e.append(shape(f"{b}-flange-rear", b, "body", dz(-HALF - FL), 0.72, G, region, rect(0, -FL, t, DH + FL)))
    e.append(shape(f"{b}-flange-front", b, "body", dz(-HALF - FL), 0.72, G, region, rect(L - t, -FL, L, DH + FL)))


def duct_front(f, n, region, hollow=True):
    """📦 The front flange frame of a straight section round its open end, seen from ahead."""
    b, y = f"duct-{n}", YB[n]
    geo = ring(-HALF - FL, y - FL, HALF + FL, y + DH + FL, -HALF + S, y + S, HALF - S, y + DH - S) if hollow else rect(-HALF - FL, y - FL, HALF + FL, y + DH + FL)
    f.append(shape(f"{b}-flange-front", b, "body", 5 + L, 0.72, G, region, geo))


def duct_plan(p, n, t, region):
    """📦 The top panel of a straight section and its two flange frames from above."""
    b, y = f"duct-{n}", YB[n]
    p.append(shape(f"{b}-shell", b, "body", 5 + y + DH, 0.8, G, region, rect(0, -HALF, L, HALF)))
    p.append(shape(f"{b}-flange-rear", b, "body", 5 + y + DH + FL, 0.72, G, region, rect(0, -HALF - FL, t, HALF + FL)))
    p.append(shape(f"{b}-flange-front", b, "body", 5 + y + DH + FL, 0.72, G, region, rect(L - t, -HALF - FL, L, HALF + FL)))


def corner_pieces(f, bone, prefix, z0, y0, z1, y1, depth, region):
    """📐 The four pressed corner pieces of a flange frame seen face on, each with its bolt hole: an L with legs of 90 mm lying on the 30 mm frame face, its inner edge 6 mm short of the opening, so no stroke crosses the open airway."""
    for k, (sz, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        cz, cy = (z0 if sz < 0 else z1), (y0 if sy < 0 else y1)
        f.append(line(f"{prefix}-corner-{k}", bone, [(cz - sz * 0.09, cy), (cz - sz * 0.09, cy - sy * CORNER_IN), (cz - sz * CORNER_IN, cy - sy * CORNER_IN), (cz - sz * CORNER_IN, cy - sy * 0.09), (cz, cy - sy * 0.09)], region, G, z=depth))
        f.append(shape(f"{prefix}-hole-{k}", bone, "detail", depth, 0.25, G, region, {"kind": "ellipse", "cx": r6(cz - sz * 0.015), "cy": r6(cy - sy * 0.015), "rx": 0.005, "ry": 0.005}, filled=False))


def trapeze_views(e, f, p, bone, rail_geo, half_w, y0, y1, rod_role, nuts):
    """🔩 One trapeze hanger in the three views: channel rail across the stack and its two cut threaded rods."""
    x = RAIL_X[bone]
    top = Y_RAIL + RAIL_H + ROD_LEN
    e.append(shape(f"{bone}-rail", bone, "body", dz(-PHALF), 0.55, Z, "hangers", rail_geo))
    f.append(shape(f"{bone}-rail", bone, "body", 5 + x + half_w, 0.55, Z, "hangers", rect(-PHALF, y0, PHALF, y1)))
    p.append(shape(f"{bone}-rail", bone, "body", 5 + y1, 0.55, Z, "hangers", rect(x - half_w, -PHALF, x + half_w, PHALF)))
    for side, name in ((-1, "right"), (1, "left")):
        zc = side * ROD_Z
        if nuts:
            f.append(shape(f"{bone}-nut-{name}", bone, "detail", 5 + x + 0.01, 0.45, Z, "hangers", rect(zc - NUT_AF / 2, Y_RAIL + RAIL_H, zc + NUT_AF / 2, Y_RAIL + RAIL_H + NUT_H)))
            p.append(shape(f"{bone}-nut-{name}", bone, "detail", 5 + Y_RAIL + RAIL_H + NUT_H, 0.45, Z, "hangers", poly([(a, b) for a, b in circle(x, zc, NUT_AF / 2 / math.cos(math.pi / 6), 6)])))
        if rod_role == "stroke":
            f.append(line(f"{bone}-rod-{name}", bone, [(zc, y1), (zc, top)], "hangers", Z, role="body", tone=0.3, z=5 + x + 0.005))
            p.append(line(f"{bone}-rod-{name}", bone, [(x - 0.0001, zc), (x + 0.0001, zc)], "hangers", Z, role="body", tone=0.3, z=5 + top))
        else:
            f.append(shape(f"{bone}-rod-{name}", bone, rod_role, 5 + x + 0.005, 0.5, Z, "hangers", rect(zc - ROD_R, Y_RAIL + 0.004, zc + ROD_R, top)))
            p.append(shape(f"{bone}-rod-{name}", bone, rod_role, 5 + top, 0.5, Z, "hangers", {"kind": "ellipse", "cx": r6(x), "cy": r6(zc), "rx": ROD_R, "ry": ROD_R}))
    if nuts:
        e.append(shape(f"{bone}-nut-right", bone, "detail", dz(-ROD_Z - 0.01), 0.45, Z, "hangers", rect(-NUT_AF / 2, RAIL_H, NUT_AF / 2, RAIL_H + NUT_H)))
    if rod_role == "stroke":
        e.append(line(f"{bone}-rod-right", bone, [(0, y1 - Y_RAIL), (0, RAIL_H + ROD_LEN)], "hangers", Z, role="body", tone=0.3, z=dz(-ROD_Z)))
    else:
        e.append(shape(f"{bone}-rod-right", bone, rod_role, dz(-ROD_Z), 0.5, Z, "hangers", rect(-ROD_R, 0.004, ROD_R, RAIL_H + ROD_LEN)))


def reducer_views(e, f, p, t, widen=0.0):
    """🔻 The reducer in the three views: plain side wall, trapezoid top, and the large frame with the two converging walls from ahead."""
    x1 = RED_X0 + RED_LEN
    y0, y1 = Y_FIT + FL - widen, Y_FIT + FL + DH + widen
    a, b = HALF + widen, RED_SMALL + widen
    tone = 0.78 if widen else 0.8
    e.append(shape("reducer-wall-right", "reducer", "body", dz(-a + 0.05), tone, G, "stack", er("reducer", RED_X0, y0, x1, y1)))
    f.append(shape("reducer-mouth-large", "reducer", "body", 5 + RED_X0 + t, tone, G, "stack", ring(-a, y0, a, y1, -a + S, y0 + S, a - S, y1 - S)))
    for side, name in ((-1, "right"), (1, "left")):
        za, zb = sorted((side * a, side * b))
        f.append(shape(f"reducer-wall-{name}", "reducer", "body", 5 + x1 - t, 0.78, G, "stack", rect(za, y0, zb, y1)))
    p.append(shape("reducer-top", "reducer", "body", 5 + y1, tone, G, "stack", poly([(RED_X0, -a), (x1, -b), (x1, b), (RED_X0, a)])))
    if widen:
        return
    e.append(shape("reducer-flange-large", "reducer", "body", dz(-HALF - FL), 0.72, G, "stack", er("reducer", RED_X0, Y_FIT, RED_X0 + t, FIT_TOP)))
    e.append(shape("reducer-flange-small", "reducer", "body", dz(-RED_SMALL - FL), 0.72, G, "stack", er("reducer", x1 - t, Y_FIT, x1, FIT_TOP)))
    f.append(shape("reducer-flange-large", "reducer", "body", 5 + RED_X0 + t + 0.001, 0.72, G, "stack", ring(-HALF - FL, Y_FIT, HALF + FL, FIT_TOP, -HALF + S, y0 + S, HALF - S, y1 - S)))
    f.append(shape("reducer-flange-small", "reducer", "body", 5 + x1, 0.72, G, "stack", ring(-RED_SMALL - FL, Y_FIT, RED_SMALL + FL, FIT_TOP, -RED_SMALL + S, y0 + S, RED_SMALL - S, y1 - S)))
    p.append(shape("reducer-flange-large", "reducer", "body", 5 + FIT_TOP, 0.72, G, "stack", rect(RED_X0, -HALF - FL, RED_X0 + t, HALF + FL)))
    p.append(shape("reducer-flange-small", "reducer", "body", 5 + FIT_TOP, 0.72, G, "stack", rect(x1 - t, -RED_SMALL - FL, x1, RED_SMALL + FL)))


def bend_views(e, f, p, t, n, widen=0.0):
    """↪ The bend in the three views: the side opening from the right, the front opening from ahead, the quarter ring of the cheek from above; widen moves the walls out to the flange outline and drops the frames."""
    y0, y1 = Y_FIT + FL - widen, Y_FIT + FL + DH + widen
    ri, ro = RI - widen, RO + widen
    xa = CX + COLLAR + widen
    zb = CZ - COLLAR - widen
    tone = 0.78 if widen else 0.8
    e.append(shape("bend-neck", "bend", "body", dz(CZ + ri), 0.78, G, "stack", er("bend", CX - ri, y0, xa, y1)))
    e.append(shape("bend-throat", "bend", "body", dz(zb) - 0.02, 0.35, G, "stack", er("bend", CX - ro, y0, CX - ri, y1)))
    f.append(shape("bend-heel", "bend", "body", 5 + CX - ri, 0.78, G, "stack", rect(zb, y0, CZ + ri, y1)))
    f.append(shape("bend-throat", "bend", "body", 5 + xa - 0.02, 0.35, G, "stack", rect(CZ + ri, y0, CZ + ro, y1)))
    p.append(shape("bend-cheek", "bend", "body", 5 + y1, tone, G, "stack", poly(bend_outline(n, ri, ro, xa, zb))))
    if widen:
        return
    e.append(shape("bend-flange-front", "bend", "body", dz(CZ + RI - FL), 0.72, G, "stack", er("bend", xa - t, Y_FIT, xa, FIT_TOP)))
    e.append(shape("bend-flange-side", "bend", "body", dz(zb), 0.72, G, "stack", ering("bend", CX - RO - FL, Y_FIT, CX - RI + FL, FIT_TOP, FL)))
    f.append(shape("bend-flange-side", "bend", "body", 5 + CX - RI + FL, 0.72, G, "stack", rect(zb, Y_FIT, zb + t, FIT_TOP)))
    f.append(shape("bend-flange-front", "bend", "body", 5 + xa, 0.72, G, "stack", ring(CZ + RI - FL, Y_FIT, CZ + RO + FL, FIT_TOP, CZ + RI, y0, CZ + RO, y1)))
    p.append(shape("bend-flange-front", "bend", "body", 5 + FIT_TOP, 0.72, G, "stack", rect(xa - t, CZ + RI - FL, xa, CZ + RO + FL)))
    p.append(shape("bend-flange-side", "bend", "body", 5 + FIT_TOP, 0.72, G, "stack", rect(CX - RO - FL, zb, CX - RI + FL, zb + t)))


def region_of(n):
    """🌡 The thermal region of a straight section."""
    return "stack" if n == 1 else "duct-run"


def geometry_50():
    """🖨 The 1:50 drawing: every board, the channel section, cross-breaking, vanes, patch plate and sealant remnants."""
    e, f, p = [], [], []
    t = FL_T[50]
    pallet_elevation(e, (PH - BOARD, PH), (SKID, SKID + BLOCK_H), True)
    pallet_front(f, DECK_Z, (PH - BOARD, PH), (PH - 2 * BOARD, PH - BOARD), (SKID, SKID + BLOCK_H), True, True)
    for k, (a, b) in enumerate(DECK_Z):
        p.append(shape(f"pallet-deck-{k}", "pallet", "body", 5 + PH, 0.66, W, SW, rect(PX0, a, PX1, b)))
    for k, x in enumerate((0.33, 0.62, 0.95, 1.21)):
        e.append(line(f"pallet-grain-{k}", "pallet", [(x, PH - 0.011), (x + 0.11, PH - 0.008)], SW, W, role="texture", tone=0.4, z=5.5))
    for k, x in enumerate(BLOCK_X):
        e.append(shape(f"pallet-nail-{k}", "pallet", "texture", 5.5, 0.3, W, SW, {"kind": "ellipse", "cx": r6(PX0 + x + 0.0725), "cy": 0.011, "rx": 0.003, "ry": 0.003}, filled=False))
    p.append(line("pallet-grain-left", "pallet", [(0.3, 0.36), (0.8, 0.365), (1.2, 0.358)], SW, W, role="texture", tone=0.4, z=5.2))
    p.append(line("pallet-grain-right", "pallet", [(0.25, -0.37), (0.7, -0.362), (1.25, -0.368)], SW, W, role="texture", tone=0.4, z=5.2))
    for bone in RAIL_X:
        trapeze_views(e, f, p, bone, channel_path(), RAIL_W / 2, Y_RAIL, Y_RAIL + RAIL_H, "detail", True)
    for k, zs in enumerate((-0.2, -0.1, 0.0, 0.1, 0.2)):
        f.append(line(f"rail-slot-{k}", "trapeze-b", [(zs - 0.02, Y_RAIL + 0.0105), (zs + 0.02, Y_RAIL + 0.0105)], "hangers", Z, role="texture", tone=0.3, z=5 + 1.13))
    for n in (1, 2, 3):
        b, y, reg = f"duct-{n}", YB[n], region_of(n)
        duct_elevation(e, n, t, reg)
        duct_front(f, n, reg)
        duct_plan(p, n, t, reg)
        e.append(line(f"{b}-break-a", b, [(t, 0), (L - t, DH)], reg, G, role="texture", tone=0.5, z=5.31))
        e.append(line(f"{b}-break-b", b, [(t, DH), (L - t, 0)], reg, G, role="texture", tone=0.5, z=5.31))
        e.append(line(f"{b}-seam", b, [(t, DH - 0.012), (L - t, DH - 0.012)], reg, G, z=5.31))
        corner_pieces(f, b, b, -HALF - FL, y - FL, HALF + FL, y + DH + FL, 5 + L + 0.01, reg)
        for k, (za, zb, ys) in enumerate(SEALANT[b]):
            f.append(shape(f"{b}-sealant-{k}", b, "detail", 5 + L + 0.02, 0.3, "sealant", reg, rect(za, ys - 0.005, zb, ys + 0.005)))
    e.append(shape("duct-2-patch", "duct-2", "detail", 5.32, 0.9, G, "duct-run", er("duct-2", PATCH[0], PATCH[2], PATCH[1], PATCH[3])))
    e.append(eline("duct-2-patch-edge", "duct-2", [(PATCH[0], PATCH[2]), (PATCH[1], PATCH[2]), (PATCH[1], PATCH[3]), (PATCH[0], PATCH[3])], "duct-run", G, z=5.33, closed=True))
    for k, (x, y) in enumerate(((PATCH[0] + 0.015, PATCH[2] + 0.015), (PATCH[1] - 0.015, PATCH[2] + 0.015), (PATCH[1] - 0.015, PATCH[3] - 0.015), (PATCH[0] + 0.015, PATCH[3] - 0.015), (1.0, PATCH[2] + 0.015), (1.0, PATCH[3] - 0.015))):
        lx, ly = loc("duct-2", x, y)
        e.append(shape(f"duct-2-patch-rivet-{k}", "duct-2", "texture", 5.34, 0.3, G, "duct-run", {"kind": "ellipse", "cx": lx, "cy": ly, "rx": 0.004, "ry": 0.004}, filled=False))
    e.append(line("duct-1-label-ghost", "duct-1", [(0.20, 0.17), (0.34, 0.17), (0.34, 0.26), (0.20, 0.26)], "stack", G, role="texture", tone=0.55, z=5.32, closed=True))
    for k, (x, y, w) in enumerate(((0.10, 0.025, 0.34), (0.62, 0.018, 0.30), (1.08, 0.03, 0.26))):
        e.append(line(f"duct-1-dust-{k}", "duct-1", [(x, y), (x + w, y + 0.006)], "stack", G, role="texture", tone=0.45, z=5.32))
    e.append(line("duct-3-dust", "duct-3", [(0.18, 0.03), (0.55, 0.036)], "duct-run", G, role="texture", tone=0.45, z=5.32))
    for n in (1, 2, 3):
        p.append(line(f"duct-{n}-break-a", f"duct-{n}", [(t, -HALF), (L - t, HALF)], region_of(n), G, role="texture", tone=0.5, z=5 + YB[n] + DH + 0.001))
        p.append(line(f"duct-{n}-break-b", f"duct-{n}", [(t, HALF), (L - t, -HALF)], region_of(n), G, role="texture", tone=0.5, z=5 + YB[n] + DH + 0.001))
    reducer_views(e, f, p, t)
    x1 = RED_X0 + RED_LEN
    e.append(eline("reducer-break-a", "reducer", [(RED_X0 + t, Y_FIT + FL), (x1 - t, Y_FIT + FL + DH)], "stack", G, role="texture", tone=0.5, z=5.31))
    e.append(eline("reducer-break-b", "reducer", [(RED_X0 + t, Y_FIT + FL + DH), (x1 - t, Y_FIT + FL)], "stack", G, role="texture", tone=0.5, z=5.31))
    e.append(eline("reducer-dust", "reducer", [(RED_X0 + 0.08, Y_FIT + FL + 0.02), (x1 - 0.1, Y_FIT + FL + 0.027)], "stack", G, role="texture", tone=0.45, z=5.32))
    p.append(line("reducer-break-a", "reducer", [RED_PLAN[0], RED_PLAN[2]], "stack", G, role="texture", tone=0.5, z=5 + FIT_TOP - 0.02))
    p.append(line("reducer-break-b", "reducer", [RED_PLAN[1], RED_PLAN[3]], "stack", G, role="texture", tone=0.5, z=5 + FIT_TOP - 0.02))
    p.append(line("reducer-fold-large", "reducer", [(RED_X0 + 0.03, -HALF + 0.006), (RED_X0 + 0.03, HALF - 0.006)], "stack", G, z=5 + FIT_TOP - 0.02))
    bend_views(e, f, p, t, 12)
    y0, y1 = Y_FIT + FL, Y_FIT + FL + DH
    for k, r in enumerate(VANES):
        e.append(eline(f"bend-vane-{k}", "bend", [(CX - r, y0), (CX - r, y1)], "stack", G, tone=0.9, z=dz(CZ - COLLAR) - 0.01))
        if k == 1:
            f.append(shape("bend-vane-1-bent", "bend", "detail", 5 + CX + 0.031, 0.6, G, "stack", rect(CZ + r, y0, CZ + r + KINK, y1)))
            f.append(line("bend-vane-1", "bend", [(CZ + r + KINK, y0), (CZ + r + KINK, y1)], "stack", G, tone=0.9, z=5 + CX + 0.032))
        else:
            f.append(line(f"bend-vane-{k}", "bend", [(CZ + r, y0), (CZ + r, y1)], "stack", G, tone=0.9, z=5 + CX + 0.032))
        p.append(line(f"bend-vane-rivets-{k}", "bend", vane_path(r, 12, KINK if k == 1 else 0.0), "stack", G, role="texture", tone=0.5, z=5 + y1 + 0.001))
    corner_pieces(e, "bend", "bend-side", 0.0, 0.0, RO - RI + 2 * FL, DH + 2 * FL, dz(CZ - COLLAR) + 0.01, "stack")
    corner_pieces(f, "bend", "bend-front", CZ + RI - FL, Y_FIT, CZ + RO + FL, FIT_TOP, 5 + CX + COLLAR + 0.01, "stack")
    xa, xb, ys = SEALANT_BEND_SIDE
    e.append(shape("bend-sealant-side", "bend", "detail", dz(CZ - COLLAR) + 0.02, 0.3, "sealant", "stack", er("bend", xa, ys - 0.005, xb, ys + 0.005)))
    for k, (za, zb, ys) in enumerate(SEALANT_BEND_FRONT):
        f.append(shape(f"bend-sealant-front-{k}", "bend", "detail", 5 + CX + COLLAR + 0.02, 0.3, "sealant", "stack", rect(za, ys - 0.005, zb, ys + 0.005)))
    p.append(line("bend-dust", "bend", [(CX - 0.45, CZ + 0.2), (CX - 0.25, CZ + 0.42), (CX - 0.05, CZ + 0.5)], "stack", G, role="texture", tone=0.45, z=5 + y1 + 0.001))
    return {"elevation": e, "front": f, "plan": p}


def geometry_100():
    """🖨 The 1:100 drawing: pallet deck as one slab, closed rail sections, flanges 22.5 mm, one cross-break per panel, three plain vanes."""
    e, f, p = [], [], []
    t = FL_T[100]
    pallet_elevation(e, (PH - BOARD, PH), (SKID, SKID + BLOCK_H), False)
    pallet_front(f, ((-PHALF, PHALF),), (PH - BOARD, PH), (PH - 2 * BOARD, PH - BOARD), (SKID, SKID + BLOCK_H), True, False)
    p.append(shape("pallet-deck", "pallet", "body", 5 + PH, 0.66, W, SW, rect(PX0, -PHALF, PX1, PHALF)))
    for bone in RAIL_X:
        trapeze_views(e, f, p, bone, rect(-RAIL_W / 2, 0, RAIL_W / 2, RAIL_H), RAIL_W / 2, Y_RAIL, Y_RAIL + RAIL_H, "stroke", False)
    for n in (1, 2, 3):
        b, reg = f"duct-{n}", region_of(n)
        duct_elevation(e, n, t, reg)
        duct_front(f, n, reg)
        duct_plan(p, n, t, reg)
        e.append(line(f"{b}-break-a", b, [(t, 0), (L - t, DH)], reg, G, tone=0.5, z=5.31))
        e.append(line(f"{b}-break-b", b, [(t, DH), (L - t, 0)], reg, G, tone=0.5, z=5.31))
    e.append(eline("duct-2-patch-edge", "duct-2", [(PATCH[0], PATCH[2]), (PATCH[1], PATCH[2]), (PATCH[1], PATCH[3]), (PATCH[0], PATCH[3])], "duct-run", G, z=5.33, closed=True))
    reducer_views(e, f, p, t)
    bend_views(e, f, p, t, 8)
    y0, y1 = Y_FIT + FL, Y_FIT + FL + DH
    for k, r in enumerate(VANES):
        e.append(eline(f"bend-vane-{k}", "bend", [(CX - r, y0), (CX - r, y1)], "stack", G, tone=0.9, z=dz(CZ - COLLAR) - 0.01))
        f.append(line(f"bend-vane-{k}", "bend", [(CZ + r, y0), (CZ + r, y1)], "stack", G, tone=0.9, z=5 + CX + 0.032))
    return {"elevation": e, "front": f, "plan": p}


def geometry_200():
    """🖨 The 1:200 drawing: a 44 mm deck on legs, rails 45 x 30 mm, flanges 30 mm, the bend as an open quarter ring."""
    e, f, p = [], [], []
    t = FL_T[200]
    pallet_elevation(e, (LEG_H, PH), (0.0, LEG_H), False)
    pallet_front(f, ((-PHALF, PHALF),), (LEG_H, PH), None, (0.0, LEG_H), False, False)
    p.append(shape("pallet-deck", "pallet", "body", 5 + PH, 0.66, W, SW, rect(PX0, -PHALF, PX1, PHALF)))
    for bone in RAIL_X:
        trapeze_views(e, f, p, bone, rect(-0.0225, RAIL_H - 0.03, 0.0225, RAIL_H), 0.0225, Y_RAIL + RAIL_H - 0.03, Y_RAIL + RAIL_H, "stroke", False)
    for n in (1, 2, 3):
        duct_elevation(e, n, t, region_of(n))
        duct_front(f, n, region_of(n))
        duct_plan(p, n, t, region_of(n))
    reducer_views(e, f, p, t)
    bend_views(e, f, p, t, 6)
    return {"elevation": e, "front": f, "plan": p}


def geometry_500():
    """🖨 The 1:500 drawing: pallet block, three duct blocks at the flange outline with their end frames from ahead, reducer and bend as filled outlines."""
    e, f, p = [], [], []
    e.append(shape("pallet-block", "pallet", "body", dz(-PHALF), 0.62, W, SW, rect(PX0, 0, PX1, PH)))
    f.append(shape("pallet-block", "pallet", "body", 5 + PX1, 0.62, W, SW, rect(-PHALF, 0, PHALF, PH)))
    p.append(shape("pallet-block", "pallet", "body", 5 + PH, 0.62, W, SW, rect(PX0, -PHALF, PX1, PHALF)))
    for bone in RAIL_X:
        trapeze_views(e, f, p, bone, rect(-RAIL500 / 2, RAIL_H - RAIL500, RAIL500 / 2, RAIL_H), RAIL500 / 2, Y_RAIL + RAIL_H - RAIL500, Y_RAIL + RAIL_H, "stroke", False)
    for n in (1, 2, 3):
        b, (ya, yb) = f"duct-{n}", DUCT500_Y[n]
        e.append(shape(f"{b}-shell", b, "body", dz(-B500_HALF), 0.78, G, region_of(n), er(b, 0, ya, L, yb)))
        f.append(shape(f"{b}-flange-front", b, "body", 5 + L, 0.76, G, region_of(n), ring(-B500_HALF, ya, B500_HALF, yb, -B500_HALF + F500, ya + F500, B500_HALF - F500, YB[n] + DH - F500)))
        p.append(shape(f"{b}-shell", b, "body", 5 + yb, 0.78, G, region_of(n), rect(0, -B500_HALF, L, B500_HALF)))
    reducer_views(e, f, p, 0.075, widen=FL)
    bend_views(e, f, p, 0.075, 8, widen=FL)
    return {"elevation": e, "front": f, "plan": p}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


OVERLAY = ("Thermal view: the two upper straight sections are the region of the reinstalled duct run, the lowest section with bend and reducer the stack, hangers and pallet their own regions; forces act at the pallet skids, the fork points and the four rod tops.",
           "Thermische Ansicht: die zwei oberen geraden Stücke sind die Region des wieder eingebauten Kanalzugs, das unterste Stück mit Bogen und Übergang der Stapel, Abhängungen und Palette eigene Regionen; Kräfte greifen an den Palettenkufen, den Gabelpunkten und den vier Stangenenden an.")
DECISIONS_2D = {
    50: D(
        ("Side elevation from the right, 30 x 31 mm on paper: the long side of the pallet with its three blocks, the two channel-rail ends with their rods standing up beside the stack, three side panels of 1.5 m between their flange frames, and on top the plain side of the reducer and the side opening of the bend in its frame. Front, 18 x 31 mm, looking at the front ends: three open flange frames one above the other, the front opening of the bend with its three vanes on top, the rail and both rods over the short side of the pallet. Plan, 30 x 18 mm: the top panel of the third section with the trapezoid of the reducer and the quarter ring of the bend, which overhangs the stack to the left; pallet edge, rail ends and rod tops beside the stack.",
         "Seitenansicht von rechts, auf Papier 30 x 31 mm: die Längsseite der Palette mit ihren drei Klötzen, die zwei Schienenenden mit ihren neben dem Stapel hochstehenden Stangen, drei Seitenbleche von 1,5 m zwischen ihren Flanschrahmen, darauf die glatte Seite des Übergangs und die seitliche Öffnung des Bogens in ihrem Rahmen. Vorderansicht, 18 x 31 mm, auf die vorderen Enden gesehen: drei offene Flanschrahmen übereinander, oben die vordere Öffnung des Bogens mit ihren drei Leitblechen, Schiene und beide Stangen über der Schmalseite der Palette. Grundriss, 30 x 18 mm: das Oberblech des dritten Stücks mit dem Trapez des Übergangs und dem Viertelring des Bogens, der links über den Stapel hinausragt; Palettenrand, Schienenenden und Stangenenden neben dem Stapel."),
        ("Every part at its true size: sections 600 x 300 x 1500 mm, flange profile 30 mm high, bend with inner radius 100 mm and vanes at 220, 360 and 520 mm, reducer 600 to 400 mm in 500 mm, channel 41 x 21 mm with its lips, rods M10 cut 450 mm above the rail, every pallet board. Traces of use: the riveted patch plate of 300 x 200 mm on the second section, the grey sealant remnants on five flange faces, the middle vane bent 35 mm at its leading edge, a label ghost and dust streaks.",
         "Jedes Teil in wahrer Größe: Kanalstücke 600 x 300 x 1500 mm, Flanschprofil 30 mm hoch, Bogen mit Innenradius 100 mm und Leitblechen bei 220, 360 und 520 mm, Übergang 600 auf 400 mm auf 500 mm, Schiene 41 x 21 mm mit ihren Lippen, Gewindestangen M10 450 mm über der Schiene abgetrennt, jedes Palettenbrett. Gebrauchsspuren: das aufgenietete Flickblech von 300 x 200 mm am zweiten Stück, die grauen Dichtmassenreste auf fünf Flanschflächen, das mittlere Leitblech an seiner Vorderkante 35 mm verbogen, ein Etikettenschatten und Staubstreifen."),
        ("The flange profile is drawn 12 mm deep instead of about 10 mm so that it prints up to 1:75; the nut under the rail back lies inside the channel and is left out.",
         "Das Flanschprofil ist 12 mm tief statt etwa 10 mm gezeichnet, damit es bis 1:75 druckt; die Mutter unter dem Schienenrücken liegt in der Schiene und entfällt."),
        ("Lock seams of the fittings, rivets of the flange corners, slots of the far rail and the thread of the rods.",
         "Falze der Formstücke, Niete der Flanschecken, Langlöcher der hinteren Schiene und das Gewinde der Stangen."),
        ("Sheet of 0.88 mm is one body line; rods of 10 mm are filled bars under the detail pen; cross-breaking is two texture diagonals per panel, the vanes are light strokes in the dark openings and rivet rows on the cheek.",
         "Blech von 0,88 mm ist eine Körperlinie; Stangen von 10 mm sind gefüllte Stäbe unter dem Detailstift; die Kreuzkantung ist je Blech zwei Texturdiagonalen, die Leitbleche sind helle Striche in den dunklen Öffnungen und Nietreihen auf der Wange."),
        ("End grain of pallet boards and skids hatched at 45 degrees; sheet steel stays unhatched and reads through tone.",
         "Hirnholz der Palettenbretter und Kufen unter 45 Grad schraffiert; Stahlblech bleibt ohne Schraffur und liest sich über den Ton."),
        ("Body pen 0.35 mm, detail 0.18 mm, texture 0.1 mm; tones: panels 0.8, flange frames 0.72, openings of the bend 0.35, zinc-plated hangers 0.5 to 0.55, timber 0.58 to 0.66, sealant 0.3.",
         "Körperstift 0,35 mm, Detail 0,18 mm, Textur 0,1 mm; Töne: Bleche 0,8, Flanschrahmen 0,72, Öffnungen des Bogens 0,35, verzinkte Abhängung 0,5 bis 0,55, Holz 0,58 bis 0,66, Dichtmasse 0,3."),
        OVERLAY),
    100: D(
        ("Side elevation 15 x 15 mm, front 9 x 15 mm, plan 15 x 9 mm: the same stack with pallet, three sections, reducer and bend; the bend still shows its side opening and its front opening with three vanes.",
         "Seitenansicht 15 x 15 mm, Vorderansicht 9 x 15 mm, Grundriss 15 x 9 mm: derselbe Stapel mit Palette, drei Kanalstücken, Übergang und Bogen; der Bogen zeigt weiter seine seitliche und seine vordere Öffnung mit drei Leitblechen."),
        ("Sections, flange frames, bend, reducer, rails, rods, pallet blocks and skids; one cross-break per side panel and the outline of the patch plate as detail strokes.",
         "Kanalstücke, Flanschrahmen, Bogen, Übergang, Schienen, Stangen, Palettenklötze und Kufen; je Seitenblech eine Kreuzkantung und der Umriss des Flickblechs als Detailstriche."),
        ("The five deck boards are one slab of 22 mm; the channel is a closed section of 41 x 21 mm; the flange frames are 22.5 mm deep so that they stay above the 15 mm feature.",
         "Die fünf Deckbretter sind eine Platte von 22 mm; die Schiene ist ein geschlossener Querschnitt 41 x 21 mm; die Flanschrahmen sind 22,5 mm tief, damit sie über dem Kleinstmaß von 15 mm bleiben."),
        ("Nuts, corner pieces, sealant remnants, the bend of the middle vane, label ghost, dust, grain and nails.",
         "Muttern, Flanschecken, Dichtmassenreste, die Verbiegung des mittleren Leitblechs, Etikettenschatten, Staub, Maserung und Nägel."),
        ("Rods of 10 mm are filled bars of 0.1 mm under the detail pen; the vanes are light detail strokes.",
         "Stangen von 10 mm sind gefüllte Stäbe von 0,1 mm unter dem Detailstift; die Leitbleche sind helle Detailstriche."),
        ("No hatching at this scale.", "Keine Schraffur in diesem Maßstab."),
        ("Body pen 0.25 mm, detail 0.13 mm; tones as at 1:50.", "Körperstift 0,25 mm, Detail 0,13 mm; Töne wie bei 1:50."),
        OVERLAY),
    200: D(
        ("Side elevation 7.5 x 7.7 mm, front 4.4 x 7.7 mm, plan 7.5 x 4.4 mm: pallet on legs, three sections with their frames, reducer, and the bend whose openings stay dark.",
         "Seitenansicht 7,5 x 7,7 mm, Vorderansicht 4,4 x 7,7 mm, Grundriss 7,5 x 4,4 mm: Palette auf Füßen, drei Kanalstücke mit ihren Rahmen, Übergang und der Bogen, dessen Öffnungen dunkel bleiben."),
        ("Sections, flange frames, reducer, bend, rails, rods, pallet deck and nine legs.",
         "Kanalstücke, Flanschrahmen, Übergang, Bogen, Schienen, Stangen, Palettendeck und neun Füße."),
        ("Deck and cross boards are one slab of 44 mm, skid and block one leg of 100 mm; the rails are 45 x 30 mm, widened downwards into the deck; the flange frames are 30 mm deep.",
         "Deck und Querbretter sind eine Platte von 44 mm, Kufe und Klotz ein Fuß von 100 mm; die Schienen sind 45 x 30 mm, nach unten ins Deck verbreitert; die Flanschrahmen sind 30 mm tief."),
        ("Guide vanes, cross-breaking, patch plate, nuts and every surface trace.", "Leitbleche, Kreuzkantung, Flickblech, Muttern und jede Oberflächenspur."),
        ("The rods are body strokes of 0.18 mm, which stand for 36 mm.", "Die Stangen sind Körperstriche von 0,18 mm, die für 36 mm stehen."),
        ("No hatching at this scale.", "Keine Schraffur in diesem Maßstab."),
        ("One body pen of 0.18 mm; tones as at 1:50.", "Ein Körperstift von 0,18 mm; Töne wie bei 1:50."),
        OVERLAY),
    500: D(
        ("Side elevation 3.0 x 3.1 mm, front 1.8 x 3.1 mm, plan 3.0 x 1.8 mm: a pallet block, the stack of three blocks, and on top the reducer and the quarter ring of the bend, which keeps the stack recognisable as ductwork in plan.",
         "Seitenansicht 3,0 x 3,1 mm, Vorderansicht 1,8 x 3,1 mm, Grundriss 3,0 x 1,8 mm: ein Palettenblock, der Stapel aus drei Blöcken, darauf der Übergang und der Viertelring des Bogens, der den Stapel im Grundriss als Luftkanäle erkennbar hält."),
        ("Pallet, three sections, reducer, bend, two rails and four rods.", "Palette, drei Kanalstücke, Übergang, Bogen, zwei Schienen und vier Stangen."),
        ("Every section is widened from 600 x 300 mm to its flange outline of 660 x 360 mm and filled in side elevation and plan, the lowest one down to the pallet; from ahead each section is its end frame, the 30 mm flange widened inwards to bars of 75 mm (upper bar 105 mm) round an opening of 510 x 180 mm, so the stack reads as a ladder of three open ducts that carries the fittings; the bend is widened by 30 mm on both walls and filled, the reducer to 660 and 460 mm; the rails are 75 x 75 mm, sunk into pallet and lowest block.",
         "Jedes Kanalstück ist von 600 x 300 mm auf seinen Flanschumriss von 660 x 360 mm verbreitert und in Seitenansicht und Grundriss gefüllt, das unterste bis auf die Palette; von vorn ist jedes Stück sein Endrahmen, der Flansch von 30 mm nach innen auf Stege von 75 mm (oberer Steg 105 mm) um eine Öffnung von 510 x 180 mm verbreitert, sodass der Stapel als Leiter aus drei offenen Kanälen erscheint, die die Formstücke trägt; der Bogen ist an beiden Wänden um 30 mm verbreitert und gefüllt, der Übergang auf 660 und 460 mm; die Schienen sind 75 x 75 mm, in Palette und untersten Block versenkt."),
        ("Flange frames in side elevation and plan, the openings of bend and reducer, vanes, pallet boards and every trace of use.", "Flanschrahmen in Seitenansicht und Grundriss, die Öffnungen von Bogen und Übergang, Leitbleche, Palettenbretter und jede Gebrauchsspur."),
        ("The rods are body strokes of 0.13 mm, which stand for 65 mm.", "Die Stangen sind Körperstriche von 0,13 mm, die für 65 mm stehen."),
        ("No hatching at this scale.", "Keine Schraffur in diesem Maßstab."),
        ("One body pen of 0.13 mm; sheet blocks 0.76 to 0.78, pallet 0.62.", "Ein Körperstift von 0,13 mm; Blechblöcke 0,76 bis 0,78, Palette 0,62."),
        OVERLAY),
}

DECISIONS_3D = {
    50: [
        T("Body: each straight section is one hollow tube with its true wall of 0.88 mm and two flange rings 12 mm deep; the bend is two cheeks, inner and outer wall and three vanes as declared sheets, the middle vane bent at its leading edge; the reducer is two plates and two converging walls; the rails have the true lipped channel section, the rods are 12-sided bars with a hexagon nut; the pallet has its 20 boards and blocks. Patch plate and sealant remnants are texture sheets.",
          "Körper: jedes gerade Stück ist ein hohles Rohr mit seiner wahren Wand von 0,88 mm und zwei Flanschringen von 12 mm Tiefe; der Bogen besteht aus zwei Wangen, Innen- und Außenwand und drei Leitblechen als deklarierten Blechen, das mittlere an seiner Vorderkante verbogen; der Übergang aus zwei Platten und zwei zusammenlaufenden Wänden; die Schienen haben den wahren Querschnitt mit Lippen, die Stangen sind zwölfeckige Stäbe mit Sechskantmutter; die Palette hat ihre 20 Bretter und Klötze. Flickblech und Dichtmassenreste sind Texturbleche."),
        T("Thermal: every surface refers to its body solid; the air reaches the inside of all ducts through their open ends, so both sides of the sheet count.",
          "Thermisch: jede Oberfläche verweist auf ihren Körper; die Luft erreicht das Innere aller Kanäle durch ihre offenen Enden, daher zählen beide Blechseiten."),
        T("Structure: shells and flange rings are the members of the sections, cheeks and walls those of the fittings, rails and rods those of the hangers, the boards those of the pallet; pads of 8 mm at every bearing, one mass marker per part.",
          "Tragwerk: Mäntel und Flanschringe sind die Stäbe der Kanalstücke, Wangen und Wände die der Formstücke, Schienen und Stangen die der Abhängung, die Bretter die der Palette; Auflagerplatten von 8 mm an jedem Auflager, ein Massenpunkt je Teil."),
    ],
    100: [
        T("Body: hollow tubes with flange rings 22.5 mm deep; bend with cheeks, walls and three plain vanes on eight segments; reducer as at 1:50; rails as closed boxes 41 x 21 mm, rods at their true 10 mm as slender bars; the pallet deck is one slab.",
          "Körper: hohle Rohre mit Flanschringen von 22,5 mm Tiefe; Bogen mit Wangen, Wänden und drei glatten Leitblechen auf acht Segmenten; Übergang wie bei 1:50; Schienen als geschlossene Kästen 41 x 21 mm, Stangen in ihren wahren 10 mm als schlanke Stäbe; das Palettendeck ist eine Platte."),
        T("Thermal: all surfaces refer to the body solids.", "Thermisch: alle Oberflächen verweisen auf die Körper."),
        T("Structure: as at 1:50 with pads of 15 mm.", "Tragwerk: wie bei 1:50 mit Auflagerplatten von 15 mm."),
    ],
    200: [
        T("Body: hollow tubes with flange rings 30 mm deep; the bend without vanes on six segments; rails 45 x 30 mm widened downwards; pallet as a 44 mm deck on nine legs of 100 mm.",
          "Körper: hohle Rohre mit Flanschringen von 30 mm Tiefe; der Bogen ohne Leitbleche auf sechs Segmenten; Schienen 45 x 30 mm nach unten verbreitert; Palette als Deck von 44 mm auf neun Füßen von 100 mm."),
        T("Thermal: all surfaces refer to the body solids; the vanes are left out, their 0.5 m2 stay in the stated area of the stack.", "Thermisch: alle Oberflächen verweisen auf die Körper; die Leitbleche entfallen, ihre 0,5 m2 bleiben in der angegebenen Fläche des Stapels."),
        T("Structure: as at 1:50 with pads of 30 mm.", "Tragwerk: wie bei 1:50 mit Auflagerplatten von 30 mm."),
    ],
    500: [
        T("Body: one pallet block; each section is a hollow tube 1.5 x 0.66 x 0.36 m at the flange outline with its sheet gauge of 0.88 mm and, at both ends, a frame 75 mm deep with bars of 75 mm (upper bar 105 mm) round an opening of 510 x 180 mm, the flange widened inwards so that the open end shows at this scale and the fittings stand on the stack; thicker walls over the whole length would exceed the volume of the finer scales. The bend is a hollow quarter-ring shell widened by 30 mm, the reducer a hollow trapezoid shell, rails 75 x 75 mm sunk into pallet and lowest block, rods at their true section as slender bars.",
          "Körper: ein Palettenblock; jedes Kanalstück ist ein hohles Rohr 1,5 x 0,66 x 0,36 m im Flanschumriss mit seiner Blechdicke von 0,88 mm und an beiden Enden einem 75 mm tiefen Rahmen mit Stegen von 75 mm (oberer Steg 105 mm) um eine Öffnung von 510 x 180 mm, der Flansch nach innen verbreitert, damit das offene Ende in diesem Maßstab erscheint und die Formstücke auf dem Stapel stehen; dickere Wände über die ganze Länge würden das Volumen der feineren Maßstäbe überschreiten. Der Bogen ist eine hohle, um 30 mm verbreiterte Viertelringschale, der Übergang eine hohle Trapezschale, Schienen 75 x 75 mm in Palette und unterstem Block versenkt, Stangen in wahrem Querschnitt als schlanke Stäbe."),
        T("Thermal: all surfaces refer to the body solids; sections, bend and reducer stay hollow at their sheet gauge, because the heat-exchange surface of a duct is its sheet on both sides.",
          "Thermisch: alle Oberflächen verweisen auf die Körper; Kanalstücke, Bogen und Übergang bleiben in Blechdicke hohl, weil die Wärmetauschfläche eines Kanals sein Blech auf beiden Seiten ist."),
        T("Structure: the hollow shells and their end frames are the members; pads of 75 mm.", "Tragwerk: die hohlen Mäntel und ihre Endrahmen sind die Stäbe; Auflagerplatten von 75 mm."),
    ],
}

PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [{"id": "end-grain", "title": T("Sawn end grain of the pallet boards and skids", "Gesägtes Hirnholz der Palettenbretter und Kufen"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}]


def representation(scale, geometry):
    """🖨 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


SUMMARY = T(
    f"Dismantled supply-air ductwork as a component exchange offers it: three straight sections of galvanised sheet steel, 600 x 300 mm and 1.5 m long, with cross-broken panels and 30 mm corner-flange frames, stacked on a Euro pallet; on top lie a flat 90 degree bend with three guide vanes and a reducer from 600 to 400 mm. The stack rests on the channel rails of its two trapeze hangers, whose threaded rods were cut 0.45 m above the rail and stand up beside it. Grey sealant remnants stick to the flange faces, the second section carries a riveted patch plate over an old branch opening, the middle guide vane is bent at its leading edge. {M_DUCT:.0f} kg per section, {M_TOTAL:.0f} kg with pallet. Reinstalled, the two upper sections hang again as a 3 m run on their rails and rods and carry {FLOW_M3S * 3600:.0f} m3/h of supply air.",
    f"Ausgebaute Zuluftkanäle, wie eine Bauteilbörse sie anbietet: drei gerade Kanalstücke aus verzinktem Stahlblech, 600 x 300 mm und 1,5 m lang, mit kreuzgekanteten Blechen und 30 mm Eckwinkel-Flanschrahmen, auf einer Europalette gestapelt; obenauf liegen ein flacher 90-Grad-Bogen mit drei Leitblechen und ein Übergang von 600 auf 400 mm. Der Stapel ruht auf den Montageschienen seiner zwei Trapezabhängungen, deren Gewindestangen 0,45 m über der Schiene abgetrennt wurden und neben ihm hochstehen. An den Flanschflächen kleben graue Dichtmassenreste, das zweite Stück trägt ein aufgenietetes Flickblech über einem alten Abzweig, das mittlere Leitblech ist an seiner Vorderkante verbogen. {M_DUCT:.0f} kg je Kanalstück, {M_TOTAL:.0f} kg mit Palette. Wieder eingebaut hängen die zwei oberen Stücke als 3 m langer Kanalzug an ihren Schienen und Stangen und führen {FLOW_M3S * 3600:.0f} m3/h Zuluft.")

PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-24",
    "references": [
        {"id": "en-1505", "citation": "EN 1505:1998 Ventilation for buildings, sheet metal air ducts and fittings with rectangular cross-section, dimensions."},
        {"id": "en-1507", "citation": "EN 1507:2006 Ventilation for buildings, sheet metal air ducts with rectangular section, requirements for strength and leakage."},
        {"id": "en-12236", "citation": "EN 12236:2002 Ventilation for buildings, ductwork hangers and supports, requirements for strength."},
        {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming, technical delivery conditions."},
        {"id": "din-976-1", "citation": "DIN 976-1:2016 Fasteners, stud bolts, part 1: metric thread (threaded rods)."},
        {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, part 1: construction specification for 800 mm x 1200 mm flat wooden pallets."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th edition, Wiley 2018 (emissivities, air-side convection)."},
        {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th edition, 2019 (duct velocities, sheet gauges, guide vanes in bends)."},
        {"id": "duct-catalogues", "citation": "Catalogue-typical data of rectangular sheet-metal ducts with slide-on corner flanges, bends with guide vanes, reducers and strut-channel trapeze hangers; typical values, not one manufacturer."},
        {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for representing areas on cuts and sections."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and principles of representation."},
    ],
    "notes": T(
        "Duct size, sheet gauge, flange profile, bend radii, vane positions, channel section, rod size, masses and the operating point are typical values chosen by the author and tagged as authored estimates or literature; nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Kanalmaß, Blechdicke, Flanschprofil, Bogenradien, Lage der Leitbleche, Schienenquerschnitt, Stangenmaß, Massen und der Betriebspunkt sind vom Verfasser gewählte typische Werte, als Schätzung oder Literatur gekennzeichnet; nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}

MATERIALS = [
    {"id": "galvanised-steel", "title": T("Hot-dip galvanised sheet steel DX51D+Z275, 0.88 mm, dull grey after decades in a ceiling void", "Feuerverzinktes Stahlblech DX51D+Z275, 0,88 mm, nach Jahrzehnten im Deckenhohlraum mattgrau"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "zinc-plated-steel", "title": T("Zinc-plated steel of channel rails, threaded rods and nuts, with white rust", "Galvanisch verzinkter Stahl der Schienen, Gewindestangen und Muttern, mit Weißrost"), "emissivity": 0.3, "solarAbsorptivity": 0.6, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "softwood", "title": T("Weathered softwood of the Euro pallet", "Verwittertes Nadelholz der Europalette"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 520, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
    {"id": "sealant", "title": T("Remnants of grey duct sealant on the flange faces", "Reste grauer Kanaldichtmasse auf den Flanschflächen"), "emissivity": 0.92, "solarAbsorptivity": 0.8, "densityKgM3": 1400, "conductivityWmK": 0.3, "specificHeatJKgK": 1200, "source": "literature", "reference": "incropera-2018"},
]

CIRCUIT = {"key": "airflow", "rows": [{"v": 0.5, "supplyTempC": SUPPLY_C, "returnTempC": 29.7}, {"v": 1, "supplyTempC": SUPPLY_C, "returnTempC": 29.8}]}


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456"):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}


def region(rid, en, de, model, material, length, geometry, layers, extra, src="authored-estimate", ref="duct-catalogues"):
    """🔥 One thermal region with its area from AREA and its layers."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


THERMAL = {
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": ROOM_C, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "airflow", "title": T("Supply air through the reinstalled run", "Zuluft durch den wieder eingebauten Kanalzug"), "levels": [
            {"v": 0, "title": T("Fan off, stored or still", "Ventilator aus, gelagert oder stehend")},
            {"v": 0.5, "title": T("Half flow, 1620 m3/h at 30 degC", "Halber Strom, 1620 m3/h bei 30 °C")},
            {"v": 1, "title": T("Design flow, 3240 m3/h at 30 degC (5 m/s)", "Auslegungsstrom, 3240 m3/h bei 30 °C (5 m/s)")}]},
    ],
    "regions": [
        region("duct-run", "Second and third straight section: the reinstalled run", "Zweites und drittes gerades Stück: der wieder eingebaute Kanalzug", "hydronic", "galvanised-steel", 0.3, "vertical-plate",
               [layer("sheet", "Galvanised sheet steel 0.88 mm", "Verzinktes Stahlblech 0,88 mm", "metal", "galvanised-steel", S, 50, 7850, 460, ref="en-10346")],
               {"hydronic": dict(CIRCUIT, flowPosition=0.5, filmM2KW=0.06), "ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        region("stack", "Lowest straight section, bend and reducer left on the pallet", "Unterstes gerades Stück, Bogen und Übergang, die auf der Palette bleiben", "passive", "galvanised-steel", 0.3, "vertical-plate",
               [layer("sheet", "Galvanised sheet steel 0.88 mm", "Verzinktes Stahlblech 0,88 mm", "metal", "galvanised-steel", S, 50, 7850, 460, ref="en-10346")], {}),
        region("hangers", "Channel rails and threaded rods of the two trapeze hangers", "Montageschienen und Gewindestangen der zwei Trapezabhängungen", "passive", "zinc-plated-steel", 0.04, "vertical-plate",
               [layer("profile", "Zinc-plated channel wall 2.5 mm", "Verzinkte Schienenwand 2,5 mm", "metal", "zinc-plated-steel", RAIL_T, 50, 7850, 460, ref="en-12236")], {}),
        region("pallet", "Softwood Euro pallet", "Europalette aus Nadelholz", "passive", "softwood", 0.1, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", "softwood", 0.02, 0.13, 520, 1600, ref="en-338")], {}, src="literature", ref="en-338"),
    ],
    "emitters": [
        {"id": "supply-air", "kind": "vent", "title": T("Supply air leaving the open end of the run", "Zuluft am offenen Ende des Kanalzugs"), "anchor": "outlet", "directionDeg": 0, "diameterM": 0.4, "operatingKey": "airflow", "volumeFlowM3S": FLOW_M3S, "temperatureRiseK": SUPPLY_C - ROOM_C, "source": "authored-estimate", "reference": "recknagel-2019"},
    ],
    "assumptions": [
        T(f"Stored and lifted, every part is at the hall temperature of {ROOM_C:.0f} degC. Reinstalled, {FLOW_M3S * 3600:.0f} m3/h of supply air at {SUPPLY_C:.0f} degC pass the two sections at 5 m/s; the air is modelled as the circuit of the hydronic model and cools by about 0.2 K over 3 m of uninsulated sheet.",
          f"Gelagert und gehoben hat jedes Teil die Hallentemperatur von {ROOM_C:.0f} °C. Wieder eingebaut strömen {FLOW_M3S * 3600:.0f} m3/h Zuluft von {SUPPLY_C:.0f} °C mit 5 m/s durch die zwei Kanalstücke; die Luft ist als Kreis des hydronischen Modells abgebildet und kühlt über 3 m ungedämmtes Blech um etwa 0,2 K ab."),
        T("A duct is a passive component and draws no power; the fan belongs to the plant.", "Ein Kanal ist ein passives Bauteil und nimmt keine Leistung auf; der Ventilator gehört zur Anlage."),
        T("Dull, dusty zinc has the emissivity of aged galvanised sheet (0.28), not of new spangle (0.1 to 0.2).", "Mattes, staubiges Zink hat den Emissionsgrad gealterten verzinkten Blechs (0,28), nicht den neuer Zinkblume (0,1 bis 0,2)."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T("No support is permanent: each pose names its contacts (the four skid ends when stored, four fork points when lifted, skid ends and the four rod tops when reinstalled).",
      "Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte (die vier Kufenenden gelagert, vier Gabelpunkte gehoben, Kufenenden und die vier Stangenenden wieder eingebaut)."),
    T(f"The solver treats the whole asset as one rigid body; by hand each trapeze of the reinstalled run carries one section of {M_DUCT:.1f} kg and itself, about {(M_DUCT + M_TRAP) * 9.81 / 2:.0f} N per rod M10 (stress area 58 mm2).",
      f"Der Löser behandelt das ganze Asset als einen starren Körper; von Hand trägt jedes Trapez des wieder eingebauten Zugs ein Kanalstück von {M_DUCT:.1f} kg und sich selbst, etwa {(M_DUCT + M_TRAP) * 9.81 / 2:.0f} N je Stange M10 (Spannungsquerschnitt 58 mm2)."),
    T(f"A straight section is a thin-walled box girder 600 x 300 x 0.88 mm (A {SEC_DUCT_A * 1e4:.1f} cm2, I {SEC_DUCT_I * 1e8:.0f} cm4); the fittings are given the same section, the channel 41 x 21 x 2.5 mm an estimated I of 1.1 cm4.",
      f"Ein gerades Stück ist ein dünnwandiger Kastenträger 600 x 300 x 0,88 mm (A {SEC_DUCT_A * 1e4:.1f} cm2, I {SEC_DUCT_I * 1e8:.0f} cm4); die Formstücke erhalten denselben Querschnitt, die Schiene 41 x 21 x 2,5 mm ein geschätztes I von 1,1 cm4."),
], "clinical": False}

NEW_TAGS = {
    "air-duct": T("air duct", "Luftkanal"),
    "rectangular-duct": T("rectangular duct", "Rechteckkanal"),
    "duct-bend": T("duct bend", "Kanalbogen"),
    "guide-vane": T("guide vane", "Leitblech"),
    "duct-reducer": T("duct reducer", "Kanalübergang"),
    "trapeze-hanger": T("trapeze hanger", "Trapezabhängung"),
    "threaded-rod": T("threaded rod", "Gewindestange"),
    "euro-pallet": T("Euro pallet", "Europalette"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "ventilation", "air-handling", "supply-air", "air-duct", "rectangular-duct", "duct-bend", "guide-vane", "duct-reducer", "galvanised-steel", "sheet-steel", "flange", "trapeze-hanger", "threaded-rod", "pallet", "euro-pallet", "stack", "timber", "operating", "thermal"]


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tag list, new ids with their own titles."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(regions):
    """🌬 The region binding of a pose: everything indoors and in the air, the pallet partly on the floor."""
    out = {}
    for r in regions:
        out[r] = {"exposedFraction": 0.89, "sunlitFraction": 0, "contact": {"fraction": 0.11, "tempC": ROOM_C}} if r == "pallet" else {"exposedFraction": 1, "sunlitFraction": 0}
    return out


def prismatic(axis, lo, hi):
    """↕ A prismatic joint."""
    return {"type": "prismatic", "axisDeg": axis, "minM": lo, "maxM": hi}


def bone(bid, parent, en, de, length, joint, mass=None, section=None):
    """🦴 One bone at its world origin, placed relative to its parent."""
    (x, y), (px, py) = ORIGIN[bid], ORIGIN[parent] if parent else (0.0, 0.0)
    out = {"id": bid, "parent": parent, "title": T(en, de), "x": r6(x - px), "y": r6(y - py), "angleDeg": 0, "lengthM": length, "joint": joint}
    if mass:
        kg, cx, cy, src, ref = mass
        out["mass"] = {"kg": r6(kg), "comX": r6(cx - x), "comY": r6(cy - y), "distribution": "uniform", "source": src, "reference": ref}
    if section:
        out["section"] = section
    return out


def document():
    """📄 The whole asset document."""
    regions = [r["id"] for r in THERMAL["regions"]]
    box_sec = {"areaM2": r6(SEC_DUCT_A), "secondMomentM4": float(f"{SEC_DUCT_I:.4e}"), "extremeFibreM": DH / 2, "material": "galvanised-steel", "title": T("Thin-walled box 600 x 300 x 0.88 mm", "Dünnwandiger Kasten 600 x 300 x 0,88 mm")}
    rail_sec = {"areaM2": r6(RAIL_A), "secondMomentM4": SEC_RAIL_I, "extremeFibreM": 0.012, "material": "zinc-plated-steel", "title": T("Strut channel 41 x 21 x 2.5 mm", "Montageschiene 41 x 21 x 2,5 mm")}
    est = ("authored-estimate", "duct-catalogues")
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        bone("pallet", "floor", "Euro pallet 1200 x 800 x 144 mm; carries the whole stack when the forklift lifts it", "Europalette 1200 x 800 x 144 mm; trägt den ganzen Stapel, wenn der Stapler sie hebt", PX1, prismatic(90, 0, 1.5),
             (M_PALLET, (PX0 + PX1) / 2, 0.085, "literature", "en-13698-1"),
             {"areaM2": r6(sum(b - a for a, b in DECK_Z) * BOARD), "secondMomentM4": 1.1e-5, "extremeFibreM": PH / 2, "material": "softwood", "title": T("Five deck boards 22 mm over three skids", "Fünf Deckbretter 22 mm über drei Kufen")}),
        bone("duct-1", "pallet", "Lowest straight section 600 x 300 x 1500 mm; stays on the pallet", "Unterstes gerades Kanalstück 600 x 300 x 1500 mm; bleibt auf der Palette", L, prismatic(90, -0.05, 0), (M_DUCT, L / 2, YB[1] + DH / 2) + est, box_sec),
        bone("duct-2-carrier", "pallet", "Travel of the second section along the run (massless)", "Weg des zweiten Kanalstücks längs des Zugs (masselos)", 0.01, prismatic(0, 0, 1.6)),
        bone("duct-2", "duct-2-carrier", "Second straight section with the riveted patch plate; reinstalled as the far half of the run", "Zweites gerades Kanalstück mit dem aufgenieteten Flickblech; wieder eingebaut die hintere Hälfte des Zugs", L, prismatic(90, 0, 3.0), (M_DUCT, L / 2, YB[2] + DH / 2) + est, box_sec),
        bone("duct-3", "pallet", "Third straight section; reinstalled as the near half of the run", "Drittes gerades Kanalstück; wieder eingebaut die vordere Hälfte des Zugs", L, prismatic(90, 0, 3.0), (M_DUCT, L / 2, YB[3] + DH / 2) + est, box_sec),
        bone("reducer", "pallet", "Reducer 600 x 300 to 400 x 300 mm, 500 mm long, lying on the stack", "Übergang 600 x 300 auf 400 x 300 mm, 500 mm lang, auf dem Stapel liegend", RED_LEN, prismatic(90, -0.8, 0.6), (M_RED, RED_X0 + 0.23, Y_FIT + FL + DH / 2) + est, box_sec),
        bone("bend", "pallet", "Flat 90 degree bend 600 x 300 mm, inner radius 100 mm, three guide vanes, lying on its cheek", "Flacher 90-Grad-Bogen 600 x 300 mm, Innenradius 100 mm, drei Leitbleche, auf seiner Wange liegend", RO + COLLAR + FL, prismatic(90, -0.8, 0.6), (M_BEND, CX - 0.33, Y_FIT + FL + DH / 2) + est, box_sec),
    ]
    for key, en, de in (("a", "rear", "hintere"), ("b", "front", "vordere")):
        b = f"trapeze-{key}"
        bones.append(bone(f"{b}-carrier", "pallet", f"Travel of the {en} trapeze along the run (massless)", f"Weg der {de}n Trapezabhängung längs des Zugs (masselos)", 0.01, prismatic(0, 0, 1.6)))
        bones.append(bone(b, f"{b}-carrier", f"The {en} trapeze hanger: channel rail 41 x 21 x 800 mm with two cut threaded rods M10 x 450 mm", f"Die {de} Trapezabhängung: Montageschiene 41 x 21 x 800 mm mit zwei abgetrennten Gewindestangen M10 x 450 mm", RAIL_W,
                          prismatic(90, 0, 3.0), (M_TRAP, RAIL_X[b], Y_RAIL + 0.06, "authored-estimate", "en-12236"), rail_sec))
    anchors, ground, forks, rods = [], [], [], []
    for k, (x, z) in enumerate(((PX0 + 0.0725, -0.35), (PX0 + 0.0725, 0.35), (PX1 - 0.0725, -0.35), (PX1 - 0.0725, 0.35))):
        ground.append(f"pallet-ground-{k}")
        anchors.append({"id": ground[-1], "bone": "pallet", "x": r6(x), "y": 0, "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.145, "footprintWidthM": 0.1, "frictionCoefficient": 0.5,
                        "title": T(f"Skid end at {x:.2f} m, {'right' if z < 0 else 'left'}", f"Kufenende bei {x:.2f} m, {'rechts' if z < 0 else 'links'}")})
    for k, (x, z) in enumerate(((0.45, -0.19), (0.45, 0.19), (1.05, -0.19), (1.05, 0.19))):
        forks.append(f"fork-{k}")
        anchors.append({"id": forks[-1], "bone": "pallet", "x": x, "y": PH - 2 * BOARD, "z": z, "kind": "support", "support": "pin",
                        "title": T(f"Fork under the cross boards at {x:.2f} m, {'right' if z < 0 else 'left'} blade", f"Gabel unter den Querbrettern bei {x:.2f} m, {'rechte' if z < 0 else 'linke'} Zinke")})
    for key, en, de in (("a", "rear", "hinteren"), ("b", "front", "vorderen")):
        for side, name, den in ((-1, "right", "rechten"), (1, "left", "linken")):
            rods.append(f"rod-{key}-{name}")
            anchors.append({"id": rods[-1], "bone": f"trapeze-{key}", "x": 0, "y": RAIL_H + ROD_LEN, "z": side * ROD_Z, "kind": "support", "support": "pin",
                            "title": T(f"Cut top of the {name} rod of the {en} trapeze, coupled to the ceiling anchor", f"Abgetrenntes Ende der {den} Stange der {de} Abhängung, mit dem Deckenanker gekuppelt")})
    anchors.append({"id": "outlet", "bone": "duct-2", "x": L, "y": DH / 2, "z": 0, "kind": "emitter", "title": T("Centre of the open end of the run", "Mitte des offenen Endes des Kanalzugs")})
    anchors.append({"id": "inlet-flange", "bone": "duct-3", "x": 0, "y": DH / 2, "z": 0, "kind": "load", "title": T("Flange where the duct from the air-handling unit is connected", "Flansch, an dem der Kanal vom Lüftungsgerät anschließt")})
    anchors.append({"id": "outlet-flange", "bone": "duct-2", "x": L, "y": DH / 2, "z": 0, "kind": "load", "title": T("Flange where the duct to the rooms is connected", "Flansch, an dem der Kanal zu den Räumen anschließt")})
    off = {"airflow": 0}
    rail_dy = RUN_Y - RAIL_H - Y_RAIL
    hung = {"duct-1": {"dy": -RAIL_H}, "reducer": {"dy": r6(-0.72 - RAIL_H)}, "bend": {"dy": r6(-0.72 - RAIL_H)},
            "duct-3": {"dy": r6(RUN_Y - YB[3])}, "duct-2-carrier": {"dx": L}, "duct-2": {"dy": r6(RUN_Y - YB[2])},
            "trapeze-a-carrier": {"dx": r6(0.75 - RAIL_X["trapeze-a"])}, "trapeze-a": {"dy": r6(rail_dy)},
            "trapeze-b-carrier": {"dx": r6(2.25 - RAIL_X["trapeze-b"])}, "trapeze-b": {"dy": r6(rail_dy)}}
    service = [
        {"id": "inlet-connection", "kind": "imposed", "title": T(f"Adjoining duct on the inflow flange, {CONNECT_N:.0f} N", f"Anschließender Kanal am Eintrittsflansch, {CONNECT_N:.0f} N"), "anchor": "inlet-flange", "fxN": 0, "fyN": -CONNECT_N, "source": "authored-estimate"},
        {"id": "outlet-connection", "kind": "imposed", "title": T(f"Adjoining duct on the outflow flange, {CONNECT_N:.0f} N", f"Anschließender Kanal am Austrittsflansch, {CONNECT_N:.0f} N"), "anchor": "outlet-flange", "fxN": 0, "fyN": -CONNECT_N, "source": "authored-estimate"},
    ]

    def thermal(on):
        return {"operating": {"airflow": 1 if on else 0}, "regions": binding(regions), "emitters": {"supply-air": 1 if on else 0}}

    poses = [
        {"id": "stored", "title": T("Stacked on the pallet", "Auf der Palette gestapelt"), "description": T(
            "Dismantled and dusty, the three sections lie flange on flange on the rails of their two trapeze hangers on a Euro pallet, the cut rods standing up beside the stack; bend and reducer lie on the top panel.",
            "Ausgebaut und staubig liegen die drei Kanalstücke Flansch auf Flansch auf den Schienen ihrer zwei Trapezabhängungen auf einer Europalette, die abgetrennten Stangen stehen neben dem Stapel hoch; Bogen und Übergang liegen auf dem Oberblech."),
         "bones": {}, "ground": "authored", "contacts": ground, "thermal": thermal(False), "loads": []},
        {"id": "lifted", "title": T("Lifted on the forklift", "Vom Stapler angehoben"), "description": T(
            f"A forklift has entered the pallet from its short side and carries the whole stack of {M_TOTAL:.0f} kg 0.30 m above the floor on four points of its two blades under the cross boards.",
            f"Ein Stapler ist von der Schmalseite in die Palette eingefahren und trägt den ganzen Stapel von {M_TOTAL:.0f} kg 0,30 m über dem Boden auf vier Punkten seiner zwei Zinken unter den Querbrettern."),
         "bones": {"pallet": {"dy": 0.30}}, "ground": "authored", "contacts": forks, "thermal": thermal(False), "loads": []},
        {"id": "reinstalled", "title": T("Two sections reinstalled, air flowing", "Zwei Kanalstücke wieder eingebaut, durchströmt"), "description": T(
            f"The third and the second section hang again flange to flange as a run of 3 m, underside {RUN_Y:.2f} m above the floor, each on its channel rail between two threaded rods coupled to ceiling anchors; {FLOW_M3S * 3600:.0f} m3/h of supply air at {SUPPLY_C:.0f} degC pass. The lowest section, now directly on the deck, keeps bend and reducer on the pallet.",
            f"Das dritte und das zweite Kanalstück hängen wieder Flansch an Flansch als Zug von 3 m, Unterkante {RUN_Y:.2f} m über dem Boden, jedes auf seiner Montageschiene zwischen zwei mit Deckenankern gekuppelten Gewindestangen; {FLOW_M3S * 3600:.0f} m3/h Zuluft von {SUPPLY_C:.0f} °C strömen hindurch. Das unterste Stück, nun direkt auf dem Deck, behält Bogen und Übergang auf der Palette."),
         "bones": hung, "ground": "authored", "contacts": ground + rods, "thermal": thermal(True), "loads": service},
        {"id": "reinstalled-off", "title": T("Two sections reinstalled, fan off", "Zwei Kanalstücke wieder eingebaut, Ventilator aus"), "description": T(
            "The same run with the fan off: sheet and air at room temperature.", "Derselbe Kanalzug bei abgeschaltetem Ventilator: Blech und Luft auf Raumtemperatur."),
         "bones": hung, "ground": "authored", "contacts": ground + rods, "thermal": thermal(False), "loads": service},
    ]
    clips = [
        {"id": "lift", "title": T("Lift the pallet", "Palette anheben"), "description": T(
            "The forks take the weight after two seconds and raise pallet and stack by 0.30 m in six seconds.", "Die Gabel übernimmt nach zwei Sekunden das Gewicht und hebt Palette und Stapel in sechs Sekunden um 0,30 m."),
         "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}, {"t": 10, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 2.2} for a in ground] + [{"anchor": a, "fromS": 2, "toS": 10} for a in forks],
         "phases": [{"id": "fork-in", "fromS": 0, "toS": 2, "title": T("Forks in", "Einfahren")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 8, "toS": 10, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.2, "kind": "contact-off", "title": T("Pallet leaves the floor", "Palette verlässt den Boden"), "target": "pallet"}],
         "tracks": []},
        {"id": "fan-start", "title": T("Fan start after reinstallation", "Ventilatorstart nach dem Wiedereinbau"), "description": T(
            f"The reinstalled run hangs cold; the fan starts after 30 s, reaches the design flow after 90 s, and the sheet follows the {SUPPLY_C:.0f} degC supply air within minutes.",
            f"Der wieder eingebaute Kanalzug hängt kalt; der Ventilator startet nach 30 s, erreicht nach 90 s den Auslegungsstrom, und das Blech folgt der Zuluft von {SUPPLY_C:.0f} °C innerhalb von Minuten."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in ground + rods],
         "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design flow", "Auslegungsstrom")}],
         "events": [{"t": 30, "kind": "operating", "title": T("Fan starts", "Ventilator startet"), "target": "airflow"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "airflow"}],
         "tracks": [{"target": "operating:airflow", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]},
                    {"target": "emitter:supply-air", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]}]},
    ]
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Rectangular Duct Stack", "Gebrauchter Luftkanalstapel"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": r6(FIT_TOP), "widthM": L, "depthM": r6(PHALF + CZ + RO + FL), "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "floor", "bones": bones},
        "volumes": {"50": volume_50(), "100": volume_100(), "200": volume_200(), "500": volume_500()},
        "anchors": anchors,
        "representations": {"50": representation(50, geometry_50()), "100": representation(100, geometry_100()), "200": representation(200, geometry_200()), "500": representation(500, geometry_500())},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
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
    print(f"[DEBUG] duct {M_DUCT:.2f} kg, bend {M_BEND:.2f} kg, reducer {M_RED:.2f} kg, trapeze {M_TRAP:.2f} kg, pallet {M_PALLET:.2f} kg, total {M_TOTAL:.2f} kg")
    print(f"[DEBUG] duct A {SEC_DUCT_A:.6f} m2 I {SEC_DUCT_I:.4e} m4; bend sheet {BEND_SHEET_M2:.3f} m2, reducer sheet {RED_SHEET_M2:.3f} m2")
