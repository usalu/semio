"""🌬️ Authoritative generator of the staffage asset `used-dry-cooler`.

A used flat-bed dry cooler of 60 kW, 2.6 x 1.1 x 1.1 m: a horizontal copper-aluminium coil in a coated sheet casing on four
legs, two EC axial fans of 630 mm in bellmouth collars under guard grilles, two copper headers with blanked DN 50 flanges
at the front end. Stored on two squared bearers, lifted on four slings, reinstalled on a flat roof with warm air rising.
Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-dry-cooler"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

BEAR = 0.10
LENGTH, WIDTH, UNIT_H = 2.60, 1.10, 1.10
HW = WIDTH / 2
CAS_X0, CAS_X1 = 0.06, 2.44
COIL_V0, COIL_V1, TOP_V = 0.50, 0.72, 1.00
SHEET = 0.002
FAN_X = (0.655, 1.845)
FAN_V = 0.95
HOLE_R, COLLAR_R0, COLLAR_R1 = 0.34, 0.325, 0.34
COLLAR_V0, COLLAR_V1 = 0.94, 1.085
HUB_R, HUB_H = 0.09, 0.10
TIP_R = 0.315
PITCH = math.radians(25)
BLADES = 5
POD_R, MOTOR_R = 0.08, 0.07
STRUT_V, STRUT_R = 1.09, 0.005
HOOP_V, HOOP_R = 1.097, 0.002
HOOPS = (0.13, 0.19, 0.25, 0.31)
LEG_X = ((0.10, 0.18), (2.32, 2.40))
LEG_W0 = 0.49
FOOT_T = 0.008
HEAD_X, HEAD_R, HEAD_HW = 2.48, 0.027, 0.45
HEAD_V = {"inlet": 0.665, "outlet": 0.555}
STUB_W = {"inlet": 0.30, "outlet": -0.30}
STUB_R, STUB_X1 = 0.03, 2.556
FLANGE_R, FLANGE_X1 = 0.0825, 2.59
BOLT_R, BOLT_CIRCLE = 0.012, 0.0625
TUBE_R, TUBES, TUBE_STEP = 0.008, 9, 0.10
LUG_X, LUG_W = (0.30, 2.20), 0.515
BEARER_X = (0.09, 2.31)
EYE_V, HOOK_X, HOOK_V = 1.04, 1.34, 2.34
SLING_R = {50: 0.01, 100: 0.01, 200: 0.015, 500: 0.01}
SLING_ENDS = (("rear", 0, 0.0, 1, 0.385), ("front", 1, 180.0, -1, 0.533))
SLING_SIDES = (("l", 1), ("r", -1))
SLING_LEG_KG, SHACKLE_KG, LINK_KG = 0.6, 0.3, 0.8
LINK_R, LINK_WIRE = 0.05, 0.008
LIFT_DY, SITE_DX = 0.60, 3.20
RHO_STEEL, RHO_SPRUCE = 7850.0, 450.0
FLUID_L, FLUID_RHO = 22.0, 1045.0
G = 9.81
FLOW_M3S, AIR_RISE_K = 2.5, 10.4
FAN_W = 700


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def dez(x):
    """🇩🇪 A number with a decimal comma."""
    return str(x).replace(".", ",")


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


BONE_AT = {"bearer-rear": (BEARER_X[0], 0.0), "bearer-front": (BEARER_X[1], 0.0), "unit": (0.0, BEAR), "fan-1": (FAN_X[0], BEAR + FAN_V), "fan-2": (FAN_X[1], BEAR + FAN_V)}


def turn(angle, abduction, twist):
    """🧭 The rotation matrix of a bone: by `angle` about w, then `abduction` about its own v (u towards w), then `twist` about its own u."""
    (ca, sa), (cb, sb), (ct, st) = ((math.cos(math.radians(a)), math.sin(math.radians(a))) for a in (angle, abduction, twist))
    return product(product([[ca, -sa, 0], [sa, ca, 0], [0, 0, 1]], [[cb, 0, -sb], [0, 1, 0], [sb, 0, cb]]), [[1, 0, 0], [0, ct, st], [0, -st, ct]])


def product(a, b):
    """✖️ The product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def transposed(a):
    """🔁 The inverse of a rotation."""
    return [list(row) for row in zip(*a)]


def angles_of(m):
    """📐 The bone angles (angle, abduction, twist) of a rotation matrix, the inverse of `turn`."""
    return math.degrees(math.atan2(m[1][0], m[0][0])), math.degrees(math.asin(max(-1.0, min(1.0, m[2][0])))), math.degrees(math.atan2(-m[2][1], m[2][2]))


def aimed(base, tip):
    """🎯 The offset angles that turn a bone of rest rotation `base` along the vector `tip` of its parent, without twist."""
    x, y, z = (sum(base[k][i] * tip[k] for k in range(3)) for i in range(3))
    return math.degrees(math.atan2(y, x)), math.degrees(math.atan2(z, math.hypot(x, y)))


def sling_geometry():
    """🪢 The four sling legs: length to the master link above the centre of mass, rest placement on the deck, and their turns into the taut and the laid down state."""
    out = {}
    for end, index, angle, ahead, tip_w in SLING_ENDS:
        for side, sign in SLING_SIDES:
            taut = (HOOK_X - LUG_X[index], HOOK_V - EYE_V, -sign * LUG_W)
            length = math.sqrt(sum(c * c for c in taut))
            drop, across = TOP_V + SLING_R[50] - EYE_V, sign * (tip_w - LUG_W)
            flat = turn(angle, 0, 0)
            rest_angle, rest_abduction = aimed(flat, (ahead * math.sqrt(length ** 2 - drop ** 2 - across ** 2), drop, across))
            placed = (round(angle + rest_angle, 4), round(rest_abduction, 4))
            base = turn(*placed, 0)
            out[f"{end}-{side}"] = {"x": LUG_X[index], "w": sign * LUG_W, "length": length, "rest": placed, "base": base, "taut": aimed(base, taut), "down": aimed(base, (ahead * math.sqrt(length ** 2 - across ** 2), 0, across))}
    return out


SLING_LEGS = sling_geometry()
LINK_CARRIER = "rear-l"


def sling_offsets(state):
    """🏗️ The bone offsets of the four slings and their master link in one state: `taut` under the hook with the link upright, `down` flat on the yard."""
    out = {f"sling-{name}": {"angleDeg": r6(leg[state][0]), "abductionDeg": r6(leg[state][1])} for name, leg in SLING_LEGS.items()}
    if state == "taut":
        leg = SLING_LEGS[LINK_CARRIER]
        angle, abduction, twist = angles_of(product(transposed(product(product(leg["base"], turn(*leg["taut"], 0)), turn(0, 0, 90))), turn(90, 0, 0)))
        out["sling-link"] = {"angleDeg": r6(angle), "abductionDeg": r6(abduction), "twistDeg": r6(twist)}
    return out


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def circ(cx, cy, rad):
    """⚪ An ellipse geometry of equal radii."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rad), "ry": r6(rad)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def ring_d(cx, cy, rad):
    """⭕ One full circle as a path fragment."""
    return f"M {r6(cx + rad)} {r6(cy)} A {r6(rad)} {r6(rad)} 0 1 0 {r6(cx - rad)} {r6(cy)} A {r6(rad)} {r6(rad)} 0 1 0 {r6(cx + rad)} {r6(cy)} Z"


def annulus(cx, cy, outer, inner):
    """🍩 A ring between two circles (even-odd)."""
    return {"kind": "path", "d": f"{ring_d(cx, cy, outer)} {ring_d(cx, cy, inner)}"}


def holed_rect(x0, x1, w0, w1, holes):
    """🕳️ A rectangle with round holes (even-odd)."""
    d = f"M {r6(x0)} {r6(w0)} L {r6(x1)} {r6(w0)} L {r6(x1)} {r6(w1)} L {r6(x0)} {r6(w1)} Z"
    return {"kind": "path", "d": " ".join([d] + [ring_d(cx, cw, rad) for cx, cw, rad in holes])}


def ngon(cx, cy, rad, count, start=0.0):
    """🔶 A regular polygon inscribed in a circle."""
    return [[r6(cx + rad * math.cos(start + 2 * math.pi * k / count)), r6(cy + rad * math.sin(start + 2 * math.pi * k / count))] for k in range(count)]


def part(id_, bone, material, tone, region, kind, solid, depth, e=None, f=None, p=None, role="member", **flags):
    """🧩 One part: its solid in the frame of its bone, its drawn outline per view and its depth keys (nearest w, front x, top y)."""
    return {"id": id_, "bone": bone, "material": material, "tone": tone, "region": region, "kind": kind, "solid": solid, "depth": depth, "e": e, "f": f, "p": p, "part": role, "flags": flags}


def box(id_, material, tone, region, x, v, w, role="member", views="efp", bone="unit", **flags):
    """📦 A box in cooler coordinates: x ahead from the rear end, v up from the feet, w to the left."""
    bx, by = BONE_AT[bone]
    lx, ly = x[0] - bx, v[0] + BEAR - by
    solid = {"size": [r6(x[1] - x[0]), r6(v[1] - v[0]), r6(w[1] - w[0])], "transform": {"translation": [r6((x[0] + x[1]) / 2 - bx), r6((v[0] + v[1]) / 2 + BEAR - by), r6((w[0] + w[1]) / 2)]}}
    return part(id_, bone, material, tone, region, "box", solid, (w[0], x[1], v[1]), rect(lx, ly, x[1] - x[0], v[1] - v[0]) if "e" in views else None, rect(w[0], v[0] + BEAR, w[1] - w[0], v[1] - v[0]) if "f" in views else None, rect(x[0], w[0], x[1] - x[0], w[1] - w[0]) if "p" in views else None, role, **flags)


def rod_x(id_, material, tone, region, x0, x1, cv, cw, radius, role="joint", views="efp"):
    """🥫 A turned part with its axis ahead."""
    solid = {"profile": [[r6(x0), r6(radius)], [r6(x1), r6(radius)]], "axis": [1, 0, 0], "origin": [0, r6(cv), r6(cw)]}
    return part(id_, "unit", material, tone, region, "revolve", solid, (cw - radius, x1, cv + radius), rect(x0, cv - radius, x1 - x0, 2 * radius) if "e" in views else None, circ(cw, cv + BEAR, radius) if "f" in views else None, rect(x0, cw - radius, x1 - x0, 2 * radius) if "p" in views else None, role)


def rod_w(id_, material, tone, region, w0, w1, cx, cv, radius, role="member", views="efp"):
    """🧪 A turned part with its axis across the cooler."""
    solid = {"profile": [[r6(w0), r6(radius)], [r6(w1), r6(radius)]], "axis": [0, 0, 1], "origin": [r6(cx), r6(cv), 0]}
    return part(id_, "unit", material, tone, region, "revolve", solid, (w0, cx + radius, cv + radius), circ(cx, cv, radius) if "e" in views else None, rect(w0, cv + BEAR - radius, w1 - w0, 2 * radius) if "f" in views else None, rect(cx - radius, w0, 2 * radius, w1 - w0) if "p" in views else None, role)


def rod_v(id_, material, tone, region, v0, v1, cx, radius, inner=None, profile=None, role="joint", views="efp", **flags):
    """🛢️ A turned part with its axis upright on the centre line: a drum, or a ring when `inner` is given."""
    prof = profile or ([[v0, inner], [v1, inner], [v1, radius], [v0, radius], [v0, inner]] if inner else [[v0, 0], [v0, radius], [v1, radius], [v1, 0]])
    solid = {"profile": [[r6(a), r6(b)] for a, b in prof], "axis": [0, 1, 0], "origin": [r6(cx), 0, 0]}
    return part(id_, "unit", material, tone, region, "revolve", solid, (-radius, cx + radius, v1), rect(cx - radius, v0, 2 * radius, v1 - v0) if "e" in views else None, rect(-radius, v0 + BEAR, 2 * radius, v1 - v0) if "f" in views else None, (annulus(cx, 0, radius, inner) if inner else circ(cx, 0, radius)) if "p" in views else None, role, **flags)


def fan_drum(id_, k, material, tone, u0, u1, radius, role="member"):
    """🌀 A turned part of a fan wheel in the frame of its bone (u up along the shaft), drawn in the plan only."""
    solid = {"profile": [[r6(u0), 0], [r6(u0), r6(radius)], [r6(u1), r6(radius)], [r6(u1), 0]], "axis": [1, 0, 0], "origin": [0, 0, 0]}
    return part(id_, f"fan-{k}", material, tone, f"fan-{k}", "revolve", solid, (-radius, FAN_X[k - 1] + radius, FAN_V + u1), None, None, circ(FAN_X[k - 1], 0, radius), role)


FAN_VIEWS = {1: "ep", 2: "efp"}
BLADE_50 = [(-0.035, 0.08), (0.045, 0.08), (0.10, 0.20), (0.105, 0.27), (0.07, 0.312), (-0.02, 0.315), (-0.075, 0.29), (-0.07, 0.20)]
BLADE_100 = [(-0.04, 0.08), (0.04, 0.08), (0.10, 0.30), (-0.08, 0.30)]


def blade_plan(k, index, outline, pitch):
    """🍃 The plan outline of one blade: the pitched sheet turned to its place round the shaft, in rest coordinates (ahead, lateral)."""
    a = 2 * math.pi * index / BLADES
    return poly([(FAN_X[k - 1] - (v * math.cos(pitch) * math.cos(a) - w * math.sin(a)), v * math.cos(pitch) * math.sin(a) + w * math.cos(a)) for v, w in outline], True)


def blades(k, outline, pitch):
    """🍃 The five sheet blades of one fan wheel: one sheet pitched about its radial axis and repeated round the shaft."""
    solid = {"profile": [[v, w] for v, w in outline], "plane": "yz", "from": -0.002, "to": 0.002, "transform": {"rotation": [0, 0, r6(math.sin(pitch / 2)), r6(math.cos(pitch / 2))], "translation": [0.05, 0, 0]}, "repeat": {"count": BLADES, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / BLADES), "origin": [0, 0, 0]}}
    if pitch == 0:
        solid["transform"] = {"translation": [0.05, 0, 0]}
    out = part(f"fan-{k}-blades", f"fan-{k}", "aluminium-impeller", 0.3, f"fan-{k}", "extrude", solid, (-TIP_R, FAN_X[k - 1] + TIP_R, FAN_V + 0.085), role="member", sheet=True)
    out["plan_many"] = [blade_plan(k, index, outline, pitch) for index in range(BLADES)]
    return out


def bearers():
    """🪵 The two squared bearers across the cooler under the feet, the same timber at every scale (100 mm is above every feature)."""
    return [box(f"bearer-{name}-timber", "spruce-weathered", 0.55, "bearers", (x0, x0 + 0.10), (-BEAR, 0.0), (-HW, HW), bone=f"bearer-{name}") for name, x0 in zip(("rear", "front"), BEARER_X)]


def legs(v0, x_half=0.04, w0=LEG_W0):
    """🦵 Four legs of folded galvanised sheet under the corners of the casing."""
    out = []
    for end, (x0, x1) in zip(("rear", "front"), LEG_X):
        cx = (x0 + x1) / 2
        for side, sign in (("l", 1), ("r", -1)):
            out.append(box(f"leg-{end}-{side}", "galvanised-steel", 0.6, "legs", (cx - x_half, cx + x_half), (v0, COIL_V0), (min(sign * w0, sign * HW), max(sign * w0, sign * HW)), views="ef"))
    return out


def casing_sheets(plates_edge_on=True):
    """🗄️ The casing as it is built: two end plates, two side panels over the coil, the partition between the fan chambers and the deck with the two fan openings. The side elevation draws the end plates edge-on, or, where 2 mm no longer print beside the legs, the fin pack up to their outer faces."""
    out = [box("coil", "aluminium-fins", 0.45, "coil", (CAS_X0 + SHEET, CAS_X1 - SHEET), (COIL_V0, COIL_V1), (-HW + SHEET, HW - SHEET), views="ep")]
    out.append(box("end-plate-rear", "coated-sheet", 0.78, "casing", (CAS_X0, CAS_X0 + SHEET), (COIL_V0, TOP_V), (-HW, HW), views="e" if plates_edge_on else "", sheet=True))
    out.append(box("end-plate-front", "coated-sheet", 0.78, "casing", (CAS_X1 - SHEET, CAS_X1), (COIL_V0, TOP_V), (-HW, HW), views="ef" if plates_edge_on else "f", sheet=True))
    if not plates_edge_on:
        out[0]["e"] = rect(CAS_X0, COIL_V0, CAS_X1 - CAS_X0, COIL_V1 - COIL_V0)
    out.append(box("side-panel-l", "coated-sheet", 0.8, "casing", (CAS_X0, CAS_X1), (COIL_V1, TOP_V), (HW - SHEET, HW), views="", sheet=True))
    out.append(box("side-panel-r", "coated-sheet", 0.8, "casing", (CAS_X0, CAS_X1), (COIL_V1, TOP_V), (-HW, -HW + SHEET), views="e", sheet=True))
    out.append(box("partition", "coated-sheet", 0.7, "casing", (1.249, 1.251), (COIL_V1, TOP_V - SHEET), (-HW + SHEET, HW - SHEET), views="", sheet=True))
    deck = {"profile": [[-HW, CAS_X0], [HW, CAS_X0], [HW, CAS_X1], [-HW, CAS_X1]], "holes": [ngon(0, x, HOLE_R, 48) for x in FAN_X], "plane": "zx", "from": TOP_V - SHEET, "to": TOP_V}
    out.append(part("deck", "unit", "coated-sheet", 0.85, "casing", "extrude", deck, (-HW, CAS_X1, TOP_V), p=holed_rect(CAS_X0, CAS_X1, -HW, HW, [(x, 0, HOLE_R) for x in FAN_X]), sheet=True))
    return out


def lug(id_, x, sign, thickness, hole):
    """🪝 A lifting lug standing on the deck at a side edge: a plate with an eye, or a block where the eye is below the feature."""
    w0, w1 = sorted((sign * LUG_W - thickness / 2, sign * LUG_W + thickness / 2))
    outline = [[x - 0.035, TOP_V], [x + 0.035, TOP_V], [x + 0.035, 1.05], [x + 0.02, 1.07], [x - 0.02, 1.07], [x - 0.035, 1.05]]
    solid = {"profile": [[r6(a), r6(b)] for a, b in outline], "plane": "xy", "from": r6(w0), "to": r6(w1)}
    e = poly(outline, True)
    if hole:
        solid["holes"] = [ngon(x, 1.04, 0.012, 12)]
        e = {"kind": "path", "d": "M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in outline) + " Z " + ring_d(x, 1.04, 0.012)}
    return part(id_, "unit", "galvanised-steel", 0.55, "legs", "extrude", solid, (w0, x + 0.035, 1.07), e, rect(w0, TOP_V + BEAR, w1 - w0, 0.07), rect(x - 0.035, w0, 0.07, w1 - w0), "joint")


def slings(scale):
    """🪢 The four round sling legs of one scale on their bones; at 1:50 each hangs in a bow shackle through the lug and the rear left one carries the master link."""
    out, radius = [], SLING_R[scale]
    for name, leg in SLING_LEGS.items():
        bone, length = f"sling-{name}", leg["length"]
        start, rise = 0.054 if scale == 50 else 0.0, (1 if name.startswith("rear") else -1) * (radius - SLING_R[50])
        out.append(part(f"{bone}-leg", bone, "polyester-sling", 0.35, "slings", "capsule", {"p0": [start, r6(rise), 0], "p1": [r6(length), r6(rise), 0], "r0": radius, "r1": radius}, (0, 0, 0), role="member", slender=True))
        if scale == 50:
            bow = [(-0.005, 0.018), (0.04, 0.018), (0.047, 0.01), (0.047, -0.01), (0.04, -0.018), (-0.005, -0.018), (-0.005, -0.026), (0.044, -0.026), (0.056, -0.013), (0.056, 0.013), (0.044, 0.026), (-0.005, 0.026)]
            out.append(part(f"{bone}-shackle", bone, "galvanised-steel", 0.5, "slings", "extrude", {"profile": [[b, a] for a, b in bow], "plane": "zx", "from": -0.004, "to": 0.004}, (0, 0, 0), role="joint"))
            out.append(part(f"{bone}-pin", bone, "galvanised-steel", 0.5, "slings", "revolve", {"profile": [[-0.03, 0], [-0.03, 0.008], [0.03, 0.008], [0.03, 0]], "axis": [0, 0, 1], "origin": [0, 0, 0]}, (0, 0, 0), role="joint"))
    wire = LINK_WIRE
    ring = [[-wire, LINK_R - wire], [wire, LINK_R - wire], [wire, LINK_R + wire], [-wire, LINK_R + wire], [-wire, LINK_R - wire]]
    out.append(part("sling-link-ring", "sling-link", "galvanised-steel", 0.5, "slings", "revolve", {"profile": [[r6(a), r6(b)] for a, b in ring], "axis": [0, 0, 1], "origin": [LINK_R, 0, 0]}, (0, 0, 0), role="member", slender=True))
    return out


def struts(k, x):
    """✖️ The four struts of a guard grille from the collar to the motor, round rods of 10 mm."""
    c = math.cos(math.pi / 4)
    solid = {"p0": [r6(x + 0.075 * c), STRUT_V, r6(0.075 * c)], "p1": [r6(x + 0.335 * c), STRUT_V, r6(0.335 * c)], "r0": STRUT_R, "r1": STRUT_R, "repeat": {"count": 4, "rotationAxis": [0, 1, 0], "rotationRad": r6(math.pi / 2), "origin": [r6(x), 0, 0]}}
    return part(f"guard-{k}-struts", "unit", "coated-wire", 0.25, "guards", "capsule", solid, (-0.34, x + 0.34, STRUT_V + STRUT_R), role="joint", slender=True)


def hoop(k, x, index, radius):
    """➰ One wire hoop of a guard grille, 4 mm wire lying on the struts."""
    return rod_v(f"guard-{k}-hoop-{index}", "coated-wire", 0.25, "guards", HOOP_V - HOOP_R, HOOP_V + HOOP_R, x, radius + HOOP_R, inner=radius - HOOP_R, role="none", views="", slender=True)


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: the casing as sheets, the coil, both fans with five pitched blades, guard grilles of struts and hoops, headers with their tube ends, blanked flanges with bolt heads, legs with foot plates, lugs with eyes, the terminal box with its cut cable."""
    out = bearers() + legs(FOOT_T)
    for end, (x0, x1) in zip(("rear", "front"), LEG_X):
        for side, sign in (("l", 1), ("r", -1)):
            out.append(box(f"foot-{end}-{side}", "galvanised-steel", 0.55, "legs", (x0 - 0.02, x1 + 0.02), (0.0, FOOT_T), (min(sign * 0.45, sign * HW), max(sign * 0.45, sign * HW)), role="joint", views="ef"))
        out.append(box(f"cross-strut-{end}", "galvanised-steel", 0.6, "legs", (x0 + 0.02, x1 - 0.02), (0.20, 0.24), (-LEG_W0, LEG_W0), views="ef"))
    out += casing_sheets()
    out.append(box("bend-cover", "coated-sheet", 0.75, "casing", (0.0, CAS_X0), (COIL_V0, COIL_V1), (-0.50, 0.50), role="joint"))
    for k, x in enumerate(FAN_X, 1):
        out.append(rod_v(f"collar-{k}", "coated-sheet", 0.7, "guards", COLLAR_V0, COLLAR_V1, x, COLLAR_R1, inner=COLLAR_R0))
        out.append(fan_drum(f"fan-{k}-hub", k, "motor-housing", 0.2, 0.0, HUB_H, HUB_R))
        out.append(blades(k, BLADE_50, PITCH))
        out.append(rod_v(f"motor-{k}", "motor-housing", 0.25, f"fan-{k}", 1.05, 1.10, x, POD_R, profile=[[1.05, 0], [1.05, MOTOR_R], [1.08, MOTOR_R], [1.08, POD_R], [1.10, POD_R], [1.10, 0]], views=FAN_VIEWS[k]))
        out.append(struts(k, x))
        out += [hoop(k, x, index, radius) for index, radius in enumerate(HOOPS, 1)]
    for name in ("inlet", "outlet"):
        v, w = HEAD_V[name], STUB_W[name]
        tubes = {"p0": [2.438, v, -0.40], "p1": [2.46, v, -0.40], "r0": TUBE_R, "r1": TUBE_R, "repeat": {"count": TUBES, "translation": [0, 0, TUBE_STEP]}}
        tube_part = part(f"tubes-{name}", "unit", "copper-oxidised", 0.4, f"header-{name}", "capsule", tubes, (-0.408, 2.46, v + TUBE_R), rect(CAS_X1, v - TUBE_R, 0.02, 2 * TUBE_R), role="joint")
        tube_part["plan_many"] = [rect(CAS_X1, -0.40 + index * TUBE_STEP - TUBE_R, 0.02, 2 * TUBE_R) for index in range(TUBES)]
        out.append(tube_part)
        out.append(rod_w(f"header-{name}", "copper-oxidised", 0.4, f"header-{name}", -HEAD_HW, HEAD_HW, HEAD_X, v, HEAD_R))
        out.append(rod_x(f"stub-{name}", "copper-oxidised", 0.4, f"header-{name}", HEAD_X, STUB_X1, v, w, STUB_R))
        out.append(rod_x(f"flange-{name}", "primed-steel", 0.5, f"header-{name}", STUB_X1, FLANGE_X1, v, w, FLANGE_R))
        for index in range(4):
            a = math.pi / 4 + index * math.pi / 2
            out.append(rod_x(f"flange-{name}-bolt-{index + 1}", "zinc-plated-steel", 0.65, f"header-{name}", FLANGE_X1, LENGTH, v + BOLT_CIRCLE * math.sin(a), w + BOLT_CIRCLE * math.cos(a), BOLT_R, role="none"))
    out.append(box("terminal-box", "polycarbonate", 0.65, "terminal-box", (CAS_X1, 2.54), (0.78, 0.98), (-0.10, 0.10), role="joint"))
    cable = {"p0": [2.49, 0.786, 0.05], "p1": [2.50, 0.72, 0.062], "r0": 0.006, "r1": 0.006}
    out.append(part("cable-tail", "unit", "pvc-cable", 0.15, "terminal-box", "capsule", cable, (0.044, 2.506, 0.786), poly([(2.484, 0.78), (2.496, 0.78), (2.506, 0.718), (2.494, 0.716)], True), poly([(0.044, 0.88), (0.056, 0.88), (0.068, 0.818), (0.056, 0.816)], True), role="none"))
    for end, x in zip(("rear", "front"), LUG_X):
        for side, sign in (("l", 1), ("r", -1)):
            out.append(lug(f"lug-{end}-{side}", x, sign, 0.01, True))
    out.append(box("exchange-tag", "tag-card", 0.95, "header-inlet", (2.507, 2.508), (0.535, 0.60), (0.39, 0.455), role="none", views="f", sheet=True))
    return out + slings(50)


def parts_100():
    """🔩 1:100, smallest feature 15 mm: legs run to the bearers without foot plates, flange and blank with their bolts are one disc, the headers lie against the end plate, the motor is one drum, two hoops per guard, flat blades, lugs as blocks of 15 mm."""
    out = bearers() + legs(0.0)
    for end, (x0, x1) in zip(("rear", "front"), LEG_X):
        out.append(box(f"cross-strut-{end}", "galvanised-steel", 0.6, "legs", (x0 + 0.02, x1 - 0.02), (0.20, 0.24), (-LEG_W0, LEG_W0), views="ef"))
    out += casing_sheets(False)
    out.append(box("bend-cover", "coated-sheet", 0.75, "casing", (0.0, 0.06), (0.50, 0.72), (-0.50, 0.50), role="joint"))
    for k, x in enumerate(FAN_X, 1):
        out.append(rod_v(f"collar-{k}", "coated-sheet", 0.7, "guards", 0.94, 1.085, x, 0.34, inner=0.325))
        out.append(fan_drum(f"fan-{k}-hub", k, "motor-housing", 0.2, 0.0, 0.10, 0.09))
        out.append(blades(k, BLADE_100, 0))
        out.append(rod_v(f"motor-{k}", "motor-housing", 0.25, f"fan-{k}", 1.05, 1.10, x, 0.08, views=FAN_VIEWS[k]))
        out.append(struts(k, x))
        out += [hoop(k, x, index, radius) for index, radius in ((1, 0.16), (2, 0.28))]
    for name, v in (("inlet", 0.668), ("outlet", 0.552)):
        w = STUB_W[name]
        out.append(rod_w(f"header-{name}", "copper-oxidised", 0.4, f"header-{name}", -0.45, 0.45, 2.467, v, 0.027))
        out.append(rod_x(f"stub-{name}", "copper-oxidised", 0.4, f"header-{name}", 2.467, 2.56, v, w, 0.03))
        out.append(rod_x(f"flange-{name}", "primed-steel", 0.5, f"header-{name}", 2.56, 2.60, v, w, 0.0825))
    out.append(box("terminal-box", "polycarbonate", 0.65, "terminal-box", (2.44, 2.54), (0.78, 0.98), (-0.10, 0.10), role="joint"))
    for end, x in zip(("rear", "front"), LUG_X):
        for side, sign in (("l", 1), ("r", -1)):
            out.append(lug(f"lug-{end}-{side}", x, sign, 0.015, False))
    return out + slings(100)


def parts_200():
    """🔩 1:200, smallest feature 30 mm: the casing over the coil is one block with two fan wells, each wheel a hub with a swept disc, the guard a collar of 30 mm with a cross of two bars and the motor drum, the two headers one manifold block with two flange stubs."""
    out = bearers() + legs(0.0)
    for end, (x0, x1) in zip(("rear", "front"), LEG_X):
        out.append(box(f"cross-strut-{end}", "galvanised-steel", 0.6, "legs", (x0 + 0.02, x1 - 0.02), (0.20, 0.24), (-0.49, 0.49), views="ef"))
    out.append(box("coil", "aluminium-fins", 0.45, "coil", (0.06, 2.44), (0.50, 0.72), (-0.55, 0.55), views="ep"))
    walls = {"profile": [[-0.55, 0.06], [0.55, 0.06], [0.55, 2.44], [-0.55, 2.44]], "holes": [[[-0.52, 0.09], [0.52, 0.09], [0.52, 1.235], [-0.52, 1.235]], [[-0.52, 1.265], [0.52, 1.265], [0.52, 2.41], [-0.52, 2.41]]], "plane": "zx", "from": 0.72, "to": 0.97}
    out.append(part("casing-walls", "unit", "coated-sheet", 0.8, "casing", "extrude", walls, (-0.55, 2.44, 1.0), rect(0.06, 0.72, 2.38, 0.28), rect(-0.55, 0.60, 1.10, 0.50)))
    deck = {"profile": [[-0.55, 0.06], [0.55, 0.06], [0.55, 2.44], [-0.55, 2.44]], "holes": [ngon(0, x, 0.325, 32) for x in FAN_X], "plane": "zx", "from": 0.97, "to": 1.0}
    out.append(part("deck", "unit", "coated-sheet", 0.85, "casing", "extrude", deck, (-0.55, 2.44, 1.0), p=holed_rect(0.06, 2.44, -0.55, 0.55, [(x, 0, 0.325) for x in FAN_X])))
    out.append(box("bend-cover", "coated-sheet", 0.75, "casing", (0.0, 0.06), (0.50, 0.72), (-0.50, 0.50), role="joint"))
    for k, x in enumerate(FAN_X, 1):
        out.append(rod_v(f"collar-{k}", "coated-sheet", 0.7, "guards", 1.0, 1.085, x, 0.355, inner=0.325))
        out.append(fan_drum(f"fan-{k}-hub", k, "motor-housing", 0.2, 0.0, 0.10, 0.09))
        out.append(fan_drum(f"fan-{k}-disc", k, "aluminium-impeller", 0.35, 0.035, 0.065, 0.315))
        out.append(box(f"guard-{k}-bar-along", "coated-wire", 0.25, "guards", (x - 0.34, x + 0.34), (1.055, 1.085), (-0.015, 0.015), role="joint", views="p"))
        out.append(box(f"guard-{k}-bar-across", "coated-wire", 0.25, "guards", (x - 0.015, x + 0.015), (1.055, 1.085), (-0.34, 0.34), role="joint", views="p"))
        motor = rod_v(f"motor-{k}", "motor-housing", 0.25, f"fan-{k}", 1.05, 1.10, x, 0.08, views="p")
        motor["e"] = rect(x - 0.08, 1.087, 0.16, 0.013)
        motor["f"] = rect(-0.08, 1.087 + BEAR, 0.16, 0.013) if k == 2 else None
        out.append(motor)
    out.append(box("manifold", "copper-oxidised", 0.4, "header-inlet", (2.44, 2.52), (0.52, 0.70), (-0.45, 0.45)))
    for name in ("inlet", "outlet"):
        out.append(rod_x(f"flange-{name}", "primed-steel", 0.5, f"header-{name}", 2.52, 2.60, HEAD_V[name], STUB_W[name], 0.0825))
    out.append(box("terminal-box", "polycarbonate", 0.65, "terminal-box", (2.44, 2.54), (0.78, 0.98), (-0.10, 0.10), role="joint"))
    for end, x in zip(("rear", "front"), LUG_X):
        for side, sign in SLING_SIDES:
            out.append(lug(f"lug-{end}-{side}", x, sign, 0.03, False))
    return out + slings(200)


def parts_500():
    """🔩 1:500, smallest feature 75 mm: one casing block on four legs of 80 mm, two fan drums of 100 mm on the deck, one manifold block at the front end, two bearers."""
    out = bearers()
    for end, x0 in (("rear", 0.10), ("front", 2.32)):
        for side, w0, w1 in (("l", 0.47, 0.55), ("r", -0.55, -0.47)):
            out.append(box(f"leg-{end}-{side}", "galvanised-steel", 0.6, "legs", (x0, x0 + 0.08), (0.0, 0.50), (w0, w1), views="ef"))
    out.append(box("coil", "aluminium-fins", 0.45, "coil", (0.0, 2.44), (0.50, 0.72), (-0.55, 0.55), views="e"))
    walls = {"profile": [[-0.55, 0.0], [0.55, 0.0], [0.55, 2.44], [-0.55, 2.44]], "holes": [[[-0.475, 0.075], [0.475, 0.075], [0.475, 2.365], [-0.475, 2.365]]], "plane": "zx", "from": 0.72, "to": 0.925}
    out.append(part("casing-walls", "unit", "coated-sheet", 0.8, "casing", "extrude", walls, (-0.55, 2.44, 1.0), rect(0.0, 0.72, 2.44, 0.28), rect(-0.55, 0.50 + BEAR, 1.10, 0.50)))
    deck = {"profile": [[-0.55, 0.0], [0.55, 0.0], [0.55, 2.44], [-0.55, 2.44]], "holes": [ngon(0, x, 0.25, 24) for x in FAN_X], "plane": "zx", "from": 0.925, "to": 1.0}
    out.append(part("deck", "unit", "coated-sheet", 0.85, "casing", "extrude", deck, (-0.55, 2.44, 1.0), p=rect(0.0, -0.55, 2.44, 1.10)))
    for k, x in enumerate(FAN_X, 1):
        split = [rod_v(f"th-fan-drum-{k}-guard", "coated-wire", 0.3, "guards", 1.0, 1.10, x, 0.34, inner=0.25), rod_v(f"th-fan-drum-{k}-wheel", "motor-housing", 0.25, f"fan-{k}", 1.0, 1.10, x, 0.15), rod_v(f"outlet-fan-{k}-jet", "motor-housing", 0.25, f"fan-{k}", 1.025, 1.10, x, 0.15)]
        split[2]["tags"] = [f"fan-{k}-jet"]
        cells = {"p": [("wheel", circ(x, 0, 0.15), f"fan-{k}", 0.25, "motor-housing")], "e": [("wheel", rect(x - 0.15, 1.002, 0.30, 0.098), f"fan-{k}", 0.25, "motor-housing")]}
        if k == 2:
            cells["f"] = [("wheel", rect(-0.15, 1.002 + BEAR, 0.30, 0.098), f"fan-{k}", 0.25, "motor-housing")]
        out.append(rod_v(f"fan-drum-{k}", "coated-wire", 0.3, "guards", 1.0, 1.10, x, 0.34, role="member", views=FAN_VIEWS[k], thermal=split, cells=cells, member=f"fan-{k}"))
    halves = [box("th-manifold-inlet", "copper-oxidised", 0.4, "header-inlet", (2.44, 2.60), (0.61, 0.70), (-0.45, 0.45)), box("th-manifold-outlet", "copper-oxidised", 0.4, "header-outlet", (2.44, 2.60), (0.52, 0.61), (-0.45, 0.45))]
    cells = {"e": [("outlet", rect(2.44, 0.52, 0.16, 0.09), "header-outlet", 0.4, "copper-oxidised")], "f": [("outlet", rect(-0.45, 0.52 + BEAR, 0.90, 0.09), "header-outlet", 0.4, "copper-oxidised")]}
    out.append(box("manifold", "copper-oxidised", 0.4, "header-inlet", (2.44, 2.60), (0.52, 0.70), (-0.45, 0.45), role="joint", thermal=halves, cells=cells))
    out.append(box("terminal-box", "polycarbonate", 0.65, "terminal-box", (2.44, 2.60), (0.70, 0.98), (-0.10, 0.10), role="joint"))
    return out + slings(500)


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}
FLAG_KEYS = ("sheet", "slender")
OUTLET_T = {50: 0.008, 100: 0.015, 200: 0.03}


def body_solid(p):
    """🧊 The body solid of one part."""
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"], "kind": p["kind"]}
    s.update(p["solid"])
    for key in FLAG_KEYS:
        if p["flags"].get(key):
            s[key] = True
    return s


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: every region reuses its body solids; the one casing block of 1:500 gives its lower 220 mm to the coil."""
    out = []
    for p in PARTS[scale]:
        if p["flags"].get("thermal"):
            out += [dict(body_solid(q), region=q["region"], **({"tags": q["tags"]} if q.get("tags") else {})) for q in p["flags"]["thermal"]]
            continue
        out.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]})
    for k, x in enumerate(FAN_X, 1):
        if scale == 500:
            continue
        q = rod_v(f"outlet-fan-{k}-jet", "coated-wire", 0.25, f"fan-{k}", UNIT_H - OUTLET_T[scale], UNIT_H, x, 0.30)
        out.append(dict(body_solid(q), region=q["region"], tags=[f"fan-{k}-jet"]))
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: every load-bearing part as member or joint of its bone."""
    out = []
    for p in PARTS[scale]:
        if p["part"] == "none":
            continue
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["flags"].get("member", p["bone"]), "part": p["part"]}
        if p["flags"].get("members"):
            s["members"] = p["flags"]["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None, hatch=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    if hatch:
        s["hatch"] = hatch
    s.update(geom)
    if pen is not None:
        s["penMm"] = pen
    return s


def drawn(scale, view):
    """📐 The outlines of the parts of one scale in one view: in the side elevation the nearer part lies on top, in the front what lies further ahead, in the plan what lies higher."""
    out = []
    for p in PARTS[scale]:
        z = {"e": 2 - p["depth"][0], "f": 1 + p["depth"][1], "p": 1 + p["depth"][2]}[view]
        region = "coil" if p["id"] == "coil" else p["region"]
        geoms = p.get("plan_many") if view == "p" and p.get("plan_many") else ([p[view]] if p[view] else [])
        for index, geom in enumerate(geoms):
            out.append(shape(p["id"] if len(geoms) == 1 else f"{p['id']}-{index + 1}", p["bone"], "body", z + index * 1e-4, True, p["tone"], geom, region, p["material"]))
        for index, (name, geom, other, tone, material) in enumerate(p["flags"].get("cells", {}).get(view, []), 1):
            out.append(shape(f"{p['id']}-{name}", p["bone"], "body", z + 0.01 * index, True, tone, geom, other, material))
    return out


def stroke(id_, bone, role, z, tone, points, region, pen=None, closed=False):
    """🖊️ An open hand stroke."""
    return shape(id_, bone, role, z, False, tone, poly(points, closed), region, pen=pen)


def hatch_coil(shapes, tag="fins"):
    """▤ The coil shape of a view carries the fin hatch."""
    for s in shapes:
        if s["id"] == "coil":
            s["hatch"] = tag
    return shapes


def sling_shapes(scale, view):
    """🪢 Slings, shackles and master link as projections of their solids, because they turn in the poses: in the side elevation the right pair hangs before the collars and the left pair behind, in the front the front pair stands before the rear one, in the plan all lie on top."""
    out = []
    for name in SLING_LEGS:
        z = {"e": 3.3 if name.endswith("-r") else 1.46, "f": 3.25 if name.startswith("front") else 1.5, "p": 2.3}[view]
        members = ["leg", "shackle", "pin"] if scale == 50 else ["leg"]
        for index, member in enumerate(members):
            out.append(shape(f"sling-{name}-{member}", f"sling-{name}", "body" if member == "leg" else "detail", z + 0.001 * index, scale < 500, 0.35 if member == "leg" else 0.5, {"kind": "body", "of": [f"sling-{name}-{member}"]}, "slings", "polyester-sling" if member == "leg" else "galvanised-steel"))
    if scale < 500:
        out.append(shape("sling-link-ring", "sling-link", "detail", {"e": 1.47, "f": 3.26, "p": 2.31}[view], scale < 200, 0.5, {"kind": "body", "of": ["sling-link-ring"]}, "slings", "galvanised-steel"))
    return out


def guard_edge(view, z):
    """🕸️ The guard grilles seen edge-on: one stroke over each collar at the height of the struts."""
    if view == "e":
        return [stroke(f"guard-{k}-edge", "unit", "detail", z, 0.25, [(x - 0.335, STRUT_V), (x + 0.335, STRUT_V)], "guards") for k, x in enumerate(FAN_X, 1)]
    return [stroke("guard-2-edge", "unit", "detail", z, 0.25, [(-0.335, STRUT_V + BEAR), (0.335, STRUT_V + BEAR)], "guards")]


def guard_plan(k, x, hoops, pen_strut, pen_hoop):
    """🕸️ A guard grille in the plan: four struts and its hoops as wire strokes over the wheel."""
    c = math.cos(math.pi / 4)
    out = []
    for index, (sx, sw) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1)), 1):
        out.append(stroke(f"guard-{k}-strut-{index}", "unit", "detail", 2.19, 0.25, [(x + sx * 0.075 * c, sw * 0.075 * c), (x + sx * 0.335 * c, sw * 0.335 * c)], "guards", pen_strut))
    for index, radius in hoops:
        out.append(shape(f"guard-{k}-hoop-{index}", "unit", "detail", 2.195, False, 0.25, circ(x, 0, radius), "guards", pen=pen_hoop))
    return out


def elevation_50():
    """📐 1:50 side elevation from the right: fin pack under the casing panel, legs on the bearers, collars and motors above the deck, headers and flanges at the front end; panel beads, type plate, label ghost, chalk number, hail-combed fin patches, dust runs and rust at the feet."""
    out = hatch_coil(drawn(50, "e")) + guard_edge("e", 3.2)
    out.append(stroke("coil-rail-lower", "unit", "detail", 3.1, 0.3, [(0.062, 0.52), (2.438, 0.52)], "coil"))
    out.append(stroke("coil-rail-upper", "unit", "detail", 3.1, 0.3, [(0.062, 0.70), (2.438, 0.70)], "coil"))
    out.append(stroke("panel-bead-lower", "unit", "detail", 3.1, 0.45, [(0.06, 0.75), (2.44, 0.75)], "casing"))
    out.append(stroke("panel-bead-upper", "unit", "detail", 3.1, 0.45, [(0.06, 0.97), (2.44, 0.97)], "casing"))
    out.append(stroke("panel-joint", "unit", "detail", 3.1, 0.45, [(1.25, 0.72), (1.25, 1.0)], "casing"))
    out.append(shape("type-plate", "unit", "detail", 3.15, True, 0.9, rect(2.08, 0.80, 0.16, 0.10), "casing"))
    out.append(stroke("type-plate-lines", "unit", "texture", 3.16, 0.4, [(2.095, 0.875), (2.225, 0.875), (2.225, 0.85), (2.095, 0.85), (2.095, 0.825), (2.19, 0.825)], "casing"))
    out.append(stroke("label-ghost", "unit", "texture", 3.15, 0.65, [(0.30, 0.80), (0.62, 0.80), (0.62, 0.93), (0.30, 0.93)], "casing", closed=True))
    out.append(stroke("chalk-number", "unit", "texture", 3.15, 0.98, [(1.42, 0.80), (1.45, 0.92), (1.49, 0.80), (1.53, 0.92), (1.57, 0.80), (1.60, 0.86), (1.66, 0.86)], "casing"))
    for index, (x0, v0) in enumerate(((0.42, 0.56), (0.93, 0.62), (1.52, 0.55), (1.98, 0.60), (2.21, 0.57)), 1):
        out.append(stroke(f"hail-patch-{index}", "unit", "texture", 3.15, 0.75, [(x0, v0), (x0 + 0.03, v0 + 0.014), (x0 + 0.055, v0 - 0.006), (x0 + 0.085, v0 + 0.012), (x0 + 0.11, v0 - 0.004), (x0 + 0.13, v0 + 0.008)], "coil"))
    for k, x in enumerate(FAN_X, 1):
        out.append(stroke(f"dust-run-{k}a", "unit", "texture", 3.15, 0.5, [(x - 0.16, 1.0), (x - 0.155, 0.93), (x - 0.162, 0.87), (x - 0.156, 0.82)], "casing"))
        out.append(stroke(f"dust-run-{k}b", "unit", "texture", 3.15, 0.5, [(x + 0.21, 1.0), (x + 0.216, 0.95), (x + 0.209, 0.9)], "casing"))
    for end, (x0, x1) in zip(("rear", "front"), LEG_X):
        out.append(stroke(f"rust-foot-{end}", "unit", "texture", 3.15, 0.25, [(x0 + 0.012, 0.01), (x0 + 0.02, 0.06), (x0 + 0.014, 0.11), (x0 + 0.024, 0.16)], "legs"))
        out.append(stroke(f"leg-fold-{end}", "unit", "detail", 3.1, 0.4, [(x0 + 0.055, 0.008), (x0 + 0.055, 0.50)], "legs"))
    out.append(stroke("bearer-rear-grain", "bearer-rear", "texture", 3.15, 0.3, [(0.02, 0.0), (0.04, 0.03), (0.043, 0.065), (0.025, 0.1)], "bearers"))
    out.append(stroke("bearer-front-grain", "bearer-front", "texture", 3.15, 0.3, [(0.08, 0.0), (0.062, 0.035), (0.066, 0.07), (0.085, 0.1)], "bearers"))
    return out + sling_shapes(50, "e")


def front_50():
    """🎯 1:50 front elevation: the end plate with both headers, the two blanked flanges with their bolt heads, the terminal box with isolator and cut cable, legs with the cross strut on the front bearer, the rear collar over the deck; plate fold, glycol runs, exchange tag, rust."""
    out = drawn(50, "f") + guard_edge("f", 3.2)
    out.append(stroke("plate-fold", "unit", "detail", 3.445, 0.45, [(-0.55, 0.82), (0.55, 0.82)], "casing"))
    out.append(stroke("plate-rivets", "unit", "texture", 3.445, 0.4, [(-0.52, 1.07), (0.52, 1.07)], "casing"))
    out.append(shape("box-cover", "unit", "detail", 3.55, False, 0.35, rect(-0.085, 0.895, 0.17, 0.17), "terminal-box"))
    out.append(shape("isolator-knob", "unit", "detail", 3.56, True, 0.2, circ(0.0, 0.98, 0.028), "terminal-box"))
    out.append(stroke("isolator-handle", "unit", "texture", 3.57, 0.9, [(-0.018, 0.966), (0.018, 0.994)], "terminal-box"))
    for name in ("inlet", "outlet"):
        w, y = STUB_W[name], HEAD_V[name] + BEAR
        out.append(stroke(f"glycol-run-{name}", "unit", "texture", 3.61, 0.3, [(w - 0.03, y - 0.076), (w - 0.024, y - 0.11), (w - 0.032, y - 0.14)], f"header-{name}"))
        out.append(shape(f"flange-face-{name}", "unit", "detail", 3.61, False, 0.3, circ(w, y, 0.045), f"header-{name}"))
    out.append(stroke("exchange-tag-string", "unit", "texture", 3.52, 0.2, [(0.416, 0.792), (0.418, 0.738), (0.4225, 0.688), (0.427, 0.738), (0.429, 0.792)], "header-inlet"))
    out.append(stroke("exchange-tag-lines", "unit", "texture", 3.52, 0.3, [(0.40, 0.668), (0.445, 0.668), (0.445, 0.654), (0.40, 0.654)], "header-inlet"))
    for side, sign in (("l", 1), ("r", -1)):
        out.append(stroke(f"rust-foot-{side}", "unit", "texture", 3.445, 0.25, [(sign * 0.51, 0.11), (sign * 0.516, 0.16), (sign * 0.508, 0.21), (sign * 0.515, 0.25)], "legs"))
    out.append(stroke("bearer-front-rings", "bearer-front", "texture", 3.42, 0.3, [(-0.5, 0.04), (-0.2, 0.047), (0.1, 0.038), (0.48, 0.045)], "bearers"))
    return out + sling_shapes(50, "f")


def plan_50():
    """🗺️ 1:50 plan: the deck with both fan openings, in each the fin pack, five sickle blades, the hub, the guard of four struts and four hoops and the motor; headers with their nine tube ends and the flanges ahead; deck seam, edge folds, dust arcs."""
    out = hatch_coil(drawn(50, "p"))
    out.append(stroke("deck-seam", "unit", "detail", 2.05, 0.5, [(1.25, -0.55), (1.25, 0.55)], "casing"))
    out.append(stroke("deck-fold-l", "unit", "detail", 2.05, 0.5, [(0.06, 0.52), (2.44, 0.52)], "casing"))
    out.append(stroke("deck-fold-r", "unit", "detail", 2.05, 0.5, [(0.06, -0.52), (2.44, -0.52)], "casing"))
    for k, x in enumerate(FAN_X, 1):
        out += guard_plan(k, x, list(enumerate(HOOPS, 1)), 0.18, 0.1)
        out.append(stroke(f"dust-arc-{k}", "unit", "texture", 2.05, 0.55, [(x + 0.37 * math.cos(a), 0.37 * math.sin(a)) for a in (0.5, 0.75, 1.0, 1.25, 1.5)], "casing"))
        out.append(stroke(f"dust-arc-{k}b", "unit", "texture", 2.05, 0.55, [(x + 0.39 * math.cos(a), 0.39 * math.sin(a)) for a in (3.5, 3.75, 4.0, 4.3)], "casing"))
    out.append(stroke("box-lid", "unit", "detail", 2.1, 0.35, [(2.45, -0.09), (2.53, -0.09), (2.53, 0.09), (2.45, 0.09)], "terminal-box"))
    return out + sling_shapes(50, "p")


def elevation_100():
    """📐 1:100 side elevation: fin pack, panel, legs, collars with their guard strokes, headers and flange discs; one bead, the type plate, two hail patches."""
    out = hatch_coil(drawn(100, "e")) + guard_edge("e", 3.2)
    out.append(stroke("panel-bead-lower", "unit", "detail", 3.1, 0.45, [(0.06, 0.75), (2.44, 0.75)], "casing"))
    out.append(stroke("panel-joint", "unit", "detail", 3.1, 0.45, [(1.25, 0.72), (1.25, 1.0)], "casing"))
    out.append(shape("type-plate", "unit", "detail", 3.15, True, 0.9, rect(2.08, 0.80, 0.16, 0.10), "casing"))
    out.append(stroke("hail-patch-1", "unit", "texture", 3.15, 0.75, [(0.90, 0.60), (0.96, 0.63), (1.02, 0.59), (1.08, 0.62)], "coil"))
    out.append(stroke("hail-patch-2", "unit", "texture", 3.15, 0.75, [(1.90, 0.57), (1.96, 0.60), (2.02, 0.56), (2.08, 0.59)], "coil"))
    return out + sling_shapes(100, "e")


def front_100():
    """🎯 1:100 front elevation: end plate, headers, flange discs, terminal box with its isolator, legs and cross strut; the plate fold."""
    out = drawn(100, "f") + guard_edge("f", 3.2)
    out.append(stroke("plate-fold", "unit", "detail", 3.445, 0.45, [(-0.55, 0.82), (0.55, 0.82)], "casing"))
    out.append(shape("isolator-knob", "unit", "detail", 3.56, True, 0.2, circ(0.0, 0.98, 0.03), "terminal-box"))
    return out + sling_shapes(100, "f")


def plan_100():
    """🗺️ 1:100 plan: deck, fin pack in the openings, five flat blades, hub, guard of four struts and two hoops, motor; the deck seam."""
    out = hatch_coil(drawn(100, "p"))
    out.append(stroke("deck-seam", "unit", "detail", 2.05, 0.5, [(1.25, -0.55), (1.25, 0.55)], "casing"))
    for k, x in enumerate(FAN_X, 1):
        out += guard_plan(k, x, [(1, 0.16), (2, 0.28)], 0.13, 0.1)
    return out + sling_shapes(100, "p")


def elevation_200():
    """📐 1:200 side elevation: coil strip, casing block, legs, collars, motors, manifold and flange stub; the joint of the two fan chambers."""
    out = drawn(200, "e")
    out.append(stroke("panel-joint", "unit", "detail", 3.1, 0.45, [(1.25, 0.72), (1.25, 1.0)], "casing"))
    return out + sling_shapes(200, "e")


def front_200():
    """🎯 1:200 front elevation: end face, manifold, two flange discs, terminal box, legs with the cross strut."""
    out = drawn(200, "f")
    out.append(stroke("plate-fold", "unit", "detail", 3.445, 0.45, [(-0.55, 0.82), (0.55, 0.82)], "casing"))
    return out + sling_shapes(200, "f")


def plan_200():
    """🗺️ 1:200 plan: deck with two wells, in each the swept disc of the wheel under the guard cross and the motor."""
    out = drawn(200, "p")
    out.append(stroke("deck-seam", "unit", "detail", 2.05, 0.5, [(1.25, -0.55), (1.25, 0.55)], "casing"))
    return out + sling_shapes(200, "p")


def elevation_500():
    """📐 1:500 side elevation: the casing block on its legs, two fan drums, the manifold block, two bearers."""
    return drawn(500, "e") + sling_shapes(500, "e")


def front_500():
    """🎯 1:500 front elevation: casing, a fan drum above it, the manifold, two legs on the bearer."""
    return drawn(500, "f") + sling_shapes(500, "f")


def plan_500():
    """🗺️ 1:500 plan: the casing with two fan discs and the manifold ahead."""
    return drawn(500, "p") + sling_shapes(500, "p")


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {50: [{"id": "fins", "title": t("Aluminium fins", "Aluminiumlamellen"), "pattern": "lines", "angleDeg": 90, "spacingMm": 0.8, "penMm": 0.1}], 100: [{"id": "fins", "title": t("Aluminium fins", "Aluminiumlamellen"), "pattern": "lines", "angleDeg": 90, "spacingMm": 0.8, "penMm": 0.1}], 200: [], 500: []}

DECISIONS = {
    50: {
        "silhouette": t("Side elevation from the right, 52 x 24 mm on paper: the long casing on four legs over two bearers, the fin pack open below the side panel, two collars with flat guard grilles and motor caps above the deck, headers and two flanges at the front end. Front view: the end plate 1.1 m wide with both headers, the two blanked DN 50 flanges and the terminal box. Plan: the deck with two fan openings of 680 mm, in each the wheel of five sickle blades under its guard.", "Seitenansicht von rechts, 52 x 24 mm auf Papier: das lange Gehäuse auf vier Füßen über zwei Kanthölzern, das Lamellenpaket offen unter dem Seitenblech, zwei Einströmdüsen mit flachen Schutzgittern und Motorkappen über dem Deckblech, Sammler und zwei Flansche am vorderen Ende. Vorderansicht: das 1,1 m breite Endblech mit beiden Sammlern, den zwei blindgeflanschten Anschlüssen DN 50 und dem Klemmenkasten. Draufsicht: das Deckblech mit zwei Ventilatoröffnungen von 680 mm, darin je das Laufrad mit fünf Sichelschaufeln unter seinem Gitter."),
        "retained": t("Foot plates, cross struts, the nine tube ends of each header, four bolt heads per blank flange, lifting lugs with their eyes, four struts and four hoops per guard, the isolator, the cut cable tail, panel beads, type plate, label ghost, chalk number of the exchange, hail-combed fin patches, dust runs below the deck edge, rust at the feet, the tag on the inlet header, the four round slings with bow shackles and master link.", "Fußplatten, Querstreben, die neun Rohrenden jedes Sammlers, vier Schraubenköpfe je Blindflansch, Kranösen mit Auge, vier Streben und vier Ringe je Schutzgitter, der Reparaturschalter, das abgeschnittene Kabelende, Blechsicken, Typenschild, Etikettenschatten, Kreidenummer der Börse, vom Hagel umgelegte Lamellenstellen, Staubläufer unter der Deckkante, Rost an den Füßen, der Anhänger am Eintrittssammler, die vier Rundschlingen mit Bügelschäkeln und Aufhängeglied."),
        "merged": t("The fin pack of four tube rows with its frame is one block of 220 mm; fins of 2.1 mm pitch are a hatch.", "Das Lamellenpaket aus vier Rohrreihen mit seinem Rahmen ist ein Block von 220 mm; die Lamellen mit 2,1 mm Teilung sind eine Schraffur."),
        "omitted": t("Single fins and tubes, return bends under their cover, rivets, cable glands, vent and drain plugs, the fan cables in the casing.", "Einzelne Lamellen und Rohre, Umlenkbögen unter ihrer Haube, Niete, Kabelverschraubungen, Entlüftungs- und Entleerungsstopfen, die Ventilatorkabel im Gehäuse."),
        "thinElements": t("Casing sheets of 2 mm and blades of 4 mm keep their thickness as declared sheets; guard struts of 10 mm and hoops of 4 mm wire are slender rods drawn as strokes; the tag is a card of 1 mm; nothing else is below 7.5 mm (foot plates 8 mm, lugs 10 mm, bolt heads 10 mm).", "Gehäusebleche von 2 mm und Schaufeln von 4 mm behalten als erklärte Bleche ihre Dicke; Gitterstreben von 10 mm und Ringe aus 4-mm-Draht sind schlanke Stäbe und als Striche gezeichnet; der Anhänger ist ein Karton von 1 mm; sonst liegt nichts unter 7,5 mm (Fußplatten 8 mm, Ösen 10 mm, Schraubenköpfe 10 mm)."),
        "hatching": t("Fin hatch (vertical lines 0.8 mm apart) on the fin pack in the side elevation and inside the fan openings of the plan; no section hatch, all three are views.", "Lamellenschraffur (senkrechte Linien im Abstand von 0,8 mm) auf dem Lamellenpaket in der Seitenansicht und in den Ventilatoröffnungen der Draufsicht; keine Schnittschraffur, alle drei sind Ansichten."),
        "styles": t("Outline 0.35 mm, beads, folds, guard struts and the box cover 0.18 mm, hoops, fins and traces of use 0.1 mm.", "Kontur 0,35 mm, Sicken, Kantungen, Gitterstreben und Kastendeckel 0,18 mm, Ringe, Lamellen und Gebrauchsspuren 0,1 mm."),
        "overlays": t("Coil, casing, guards, each fan with its motor, each header with its flange, terminal box, legs and bearers are cells of their thermal regions.", "Register, Gehäuse, Schutzgitter, jeder Ventilator mit seinem Motor, jeder Sammler mit seinem Flansch, Klemmenkasten, Füße und Kanthölzer sind Zellen ihrer thermischen Regionen."),
    },
    100: {
        "silhouette": t("The same cooler at 26 x 12 mm: casing, fin pack, legs, collars, motors, headers and flange discs; in the plan five flat blades per wheel under four struts and two hoops.", "Derselbe Rückkühler mit 26 x 12 mm: Gehäuse, Lamellenpaket, Füße, Düsen, Motoren, Sammler und Flanschscheiben; in der Draufsicht fünf flache Schaufeln je Laufrad unter vier Streben und zwei Ringen."),
        "retained": t("Cross struts, lifting lugs, the terminal box with its isolator, one panel bead, the type plate, two hail patches, the deck seam, the four slings with their master link.", "Querstreben, Kranösen, der Klemmenkasten mit Reparaturschalter, eine Sicke, das Typenschild, zwei Hagelstellen, die Decknaht, die vier Schlingen mit ihrem Aufhängeglied."),
        "merged": t("Flange, blank and bolt heads are one disc of 40 mm; motor and electronics cap are one drum; the headers lie against the end plate without their tube ends and 6 mm further apart (552 and 668 mm) so that their gap prints up to 1:150; the lugs are blocks of 15 mm without eyes, the slings start in them without shackles; the side elevation draws the fin pack up to the outer faces of the two end plates, whose 2 mm do not print beside the legs.", "Flansch, Blindflansch und Schraubenköpfe sind eine Scheibe von 40 mm; Motor und Elektronikkappe sind eine Trommel; die Sammler liegen ohne Rohrenden am Endblech an und 6 mm weiter auseinander (552 und 668 mm), damit ihre Fuge bis 1:150 druckt; die Ösen sind Klötze von 15 mm ohne Auge, die Schlingen beginnen darin ohne Schäkel; die Seitenansicht zeichnet das Lamellenpaket bis zu den Außenflächen der zwei Endbleche, deren 2 mm neben den Füßen nicht drucken."),
        "omitted": t("Foot plates (8 mm), tube ends, bolt heads, cable tail, the blade pitch, two of the four hoops, chalk, label ghost, dust and rust.", "Fußplatten (8 mm), Rohrenden, Schraubenköpfe, Kabelende, die Schaufelschränkung, zwei der vier Ringe, Kreide, Etikettenschatten, Staub und Rost."),
        "thinElements": t("Sheets of 2 mm, blades of 4 mm, struts and hoops keep their true section as declared sheets and slender rods; the collar wall is 15 mm.", "Bleche von 2 mm, Schaufeln von 4 mm, Streben und Ringe behalten als erklärte Bleche und schlanke Stäbe ihren wahren Querschnitt; die Düsenwand misst 15 mm."),
        "hatching": t("Fin hatch on the fin pack as at 1:50.", "Lamellenschraffur auf dem Lamellenpaket wie 1:50."),
        "styles": t("Outline 0.25 mm, bead, seam and struts 0.13 mm, hoops, fins and hail patches 0.1 mm.", "Kontur 0,25 mm, Sicke, Naht und Streben 0,13 mm, Ringe, Lamellen und Hagelstellen 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    200: {
        "silhouette": t("13 x 6 mm: the coil strip under the casing with two fan wells, four legs with cross struts, two collars with motors, the manifold with two flange stubs and the terminal box.", "13 x 6 mm: der Registerstreifen unter dem Gehäuse mit zwei Ventilatorschächten, vier Füße mit Querstreben, zwei Düsen mit Motoren, der Verteiler mit zwei Flanschstutzen und der Klemmenkasten."),
        "retained": t("The two round wells with wheel, guard cross and motor, the mark of a table cooler from above; the joint between the two fan chambers.", "Die zwei runden Schächte mit Laufrad, Gitterkreuz und Motor, das Merkmal eines Tischkühlers von oben; die Fuge zwischen den beiden Ventilatorkammern."),
        "merged": t("The casing sheets are a ring of walls 30 mm thick with the partition and a deck of 30 mm with two wells; each wheel is a hub with a swept disc of 30 mm; each guard is a collar of 30 mm wall with a cross of two bars 30 mm wide; both headers with their tube ends are one manifold block 80 x 180 mm; each flange with its stub is a disc 80 mm thick.", "Die Gehäusebleche sind ein Ring aus 30 mm dicken Wänden mit der Trennwand und ein Deck von 30 mm mit zwei Schächten; jedes Laufrad ist eine Nabe mit einer überstrichenen Scheibe von 30 mm; jedes Gitter ist eine Düse mit 30 mm Wand und ein Kreuz aus zwei 30 mm breiten Stäben; beide Sammler mit ihren Rohrenden sind ein Verteilerblock 80 x 180 mm; jeder Flansch mit seinem Stutzen ist eine Scheibe von 80 mm Dicke."),
        "omitted": t("Shackles, single blades, hoops, the isolator and every trace of use.", "Schäkel, einzelne Schaufeln, Ringe, der Reparaturschalter und alle Gebrauchsspuren."),
        "thinElements": t("None below 30 mm: collar wall and guard bars widened to 30 mm, cross struts 40 mm, bend cover 60 mm.", "Keine unter 30 mm: Düsenwand und Gitterstäbe auf 30 mm verbreitert, Querstreben 40 mm, Bogenhaube 60 mm."),
        "hatching": t("No hatch; the coil reads through its darker tone.", "Keine Schraffur; das Register liest sich durch seinen dunkleren Ton."),
        "styles": t("Outline 0.18 mm, joint and fold 0.1 mm.", "Kontur 0,18 mm, Fuge und Kantung 0,1 mm."),
        "overlays": t("As at 1:50; the manifold block is drawn in the inlet region.", "Wie 1:50; der Verteilerblock ist in der Eintrittsregion gezeichnet."),
    },
    500: {
        "silhouette": t("5.2 x 2.4 mm: the coil strip and the casing on four legs, two fan drums on top, the manifold block with the terminal box at the front end, two bearers.", "5,2 x 2,4 mm: Registerstreifen und Gehäuse auf vier Füßen, zwei Ventilatortrommeln obenauf, der Verteilerblock mit dem Klemmenkasten am vorderen Ende, zwei Kanthölzer."),
        "retained": t("The outline of a table cooler: a flat box standing clear of the ground with two round fans on its deck.", "Der Umriss eines Tischkühlers: ein flacher Kasten frei über dem Boden mit zwei runden Ventilatoren auf dem Deck."),
        "merged": t("Coil and bend cover are one strip 2.44 m long under the casing ring; collar, wheel, guard and motor of each fan are one drum 680 mm across and 100 mm high; headers, stubs and flanges are one block 160 x 180 x 900 mm.", "Register und Bogenhaube sind ein Streifen von 2,44 m Länge unter dem Gehäusering; Düse, Laufrad, Gitter und Motor jedes Ventilators sind eine Trommel von 680 mm Durchmesser und 100 mm Höhe; Sammler, Stutzen und Flansche sind ein Block 160 x 180 x 900 mm."),
        "omitted": t("Cross struts, lifting lugs, shackles, blades and every trace of use.", "Querstreben, Kranösen, Schäkel, Schaufeln und alle Gebrauchsspuren."),
        "thinElements": t("Widened to the 75 mm feature: the legs from 60 to 80 mm across the cooler (inwards, the overall width is unchanged); the fan drums stand for the 15 mm collars; the terminal box is drawn 160 instead of 100 mm deep and 280 instead of 200 mm high so that it stands flush on the manifold block and no gap of 80 mm closes in print.", "Auf die kleinste Einzelheit von 75 mm verbreitert: die Füße quer zum Kühler von 60 auf 80 mm (nach innen, die Gesamtbreite bleibt); die Ventilatortrommeln stehen für die Düsen von 15 mm; der Klemmenkasten ist 160 statt 100 mm tief und 280 statt 200 mm hoch gezeichnet, damit er bündig auf dem Verteilerblock steht und keine Fuge von 80 mm im Druck zuläuft."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.13 mm.", "Kontur 0,13 mm."),
        "overlays": t("The coil strip, the casing above it, the guard ring of each drum with the wheel column in its middle, the upper inlet and lower outlet half of the manifold, terminal box, legs and bearers are cells of their regions.", "Der Registerstreifen, das Gehäuse darüber, der Gitterring jeder Trommel mit der Laufradsäule in seiner Mitte, die obere Eintritts- und untere Austrittshälfte des Verteilers, Klemmenkasten, Füße und Kanthölzer sind Zellen ihrer Regionen."),
    },
}

VOLUME_DECISIONS = {
    50: [
        t("Body: the casing is hollow as built, two end plates, two side panels, the partition and the deck with two openings of 680 mm, all sheets of 2 mm, over the fin pack 2.376 x 1.096 x 0.22 m; per fan a collar 650/680 x 145 mm, a hub 180 x 100 mm with five sickle blades of 4 mm pitched 25 degrees on its own bone, a motor with electronics cap hanging from four struts of 10 mm under four hoops of 4 mm wire; two headers 54 x 900 mm with nine tube ends of 16 mm each, stubs of 60 mm, flange pairs DN 50 PN 16 (165 x 34 mm) with four bolt heads; four legs 80 x 60 x 492 mm on foot plates 120 x 100 x 8 mm, two cross struts 40 x 40 mm, four lugs of 10 mm plate with eyes, the terminal box 100 x 200 x 200 mm with a cut cable tail, the bend cover, two bearers 100 x 100 x 1100 mm, four round slings of 20 mm (rear 1.74 m, front 1.64 m) with bow shackles and a master link of 16 mm, each on its own bone.", "Körper: das Gehäuse ist hohl wie gebaut, zwei Endbleche, zwei Seitenbleche, die Trennwand und das Deckblech mit zwei Öffnungen von 680 mm, alles Bleche von 2 mm, über dem Lamellenpaket 2,376 x 1,096 x 0,22 m; je Ventilator eine Düse 650/680 x 145 mm, eine Nabe 180 x 100 mm mit fünf um 25 Grad geschränkten Sichelschaufeln von 4 mm am eigenen Knochen, ein Motor mit Elektronikkappe an vier Streben von 10 mm unter vier Ringen aus 4-mm-Draht; zwei Sammler 54 x 900 mm mit je neun Rohrenden von 16 mm, Stutzen von 60 mm, Flanschpaare DN 50 PN 16 (165 x 34 mm) mit vier Schraubenköpfen; vier Füße 80 x 60 x 492 mm auf Fußplatten 120 x 100 x 8 mm, zwei Querstreben 40 x 40 mm, vier Ösen aus 10-mm-Blech mit Auge, der Klemmenkasten 100 x 200 x 200 mm mit abgeschnittenem Kabelende, die Bogenhaube, zwei Kanthölzer 100 x 100 x 1100 mm, vier Rundschlingen von 20 mm (hinten 1,74 m, vorn 1,64 m) mit Bügelschäkeln und einem Aufhängeglied von 16 mm, jede am eigenen Knochen."),
        t("Thermal: every region reuses its body solids; the fan chambers are open to the air through the fan openings, so their inner faces count.", "Thermisch: jede Region verwendet ihre Körper; die Ventilatorkammern stehen über die Ventilatoröffnungen mit der Luft in Verbindung, ihre Innenflächen zählen daher mit."),
        t("Structure: coil, sheets, legs, cross struts, headers, hubs and blades are members of their bones; foot plates, collars, motors, struts, flanges, tube ends, lugs, terminal box and bend cover are joints.", "Tragwerk: Register, Bleche, Füße, Querstreben, Sammler, Naben und Schaufeln sind Stäbe ihrer Knochen; Fußplatten, Düsen, Motoren, Streben, Flansche, Rohrenden, Ösen, Klemmenkasten und Bogenhaube sind Knoten."),
    ],
    100: [
        t("Body: its own list for the 15 mm feature: legs to the bearers without foot plates, headers moved 13 mm against the end plate, flange pairs as discs of 40 mm, motors as drums 160 x 50 mm, five flat blades per wheel, two hoops per guard, lugs as blocks of 15 mm, slings of 20 mm without shackles; the casing stays hollow with its sheets of 2 mm.", "Körper: eigene Liste für die kleinste Einzelheit von 15 mm: Füße bis auf die Kanthölzer ohne Fußplatten, Sammler um 13 mm an das Endblech gerückt, Flanschpaare als Scheiben von 40 mm, Motoren als Trommeln 160 x 50 mm, fünf flache Schaufeln je Laufrad, zwei Ringe je Gitter, Ösen als Klötze von 15 mm, Schlingen von 20 mm ohne Schäkel; das Gehäuse bleibt hohl mit seinen Blechen von 2 mm."),
        t("Thermal: as 1:50 with the merged parts.", "Thermisch: wie 1:50 mit den zusammengefassten Teilen."),
        t("Structure: as 1:50 without foot plates and tube ends.", "Tragwerk: wie 1:50 ohne Fußplatten und Rohrenden."),
    ],
    200: [
        t("Body: its own list for the 30 mm feature: the casing over the coil stays hollow, walls and partition 30 mm thick under a deck of 30 mm with two wells of 650 mm, each wheel a hub with a swept disc of 30 mm on its bone, each guard a collar with 30 mm wall, a cross of two bars 30 x 30 mm and the motor drum, the headers one manifold block 80 x 180 x 900 mm with two flange discs 165 x 80 mm, the lugs blocks of 30 mm and the slings widened to 30 mm; the front elevation draws the end plate in front of the coil end over its full 0.50 m.", "Körper: eigene Liste für die kleinste Einzelheit von 30 mm: das Gehäuse über dem Register bleibt hohl, Wände und Trennwand 30 mm dick unter einem Deck von 30 mm mit zwei Schächten von 650 mm, jedes Laufrad eine Nabe mit überstrichener Scheibe von 30 mm an seinem Knochen, jedes Gitter eine Düse mit 30 mm Wand, ein Kreuz aus zwei Stäben 30 x 30 mm und die Motortrommel, die Sammler ein Verteilerblock 80 x 180 x 900 mm mit zwei Flanschscheiben 165 x 80 mm, die Ösen Klötze von 30 mm und die Schlingen auf 30 mm verbreitert; die Vorderansicht zeichnet das Endblech vor dem Registerende in voller Höhe von 0,50 m."),
        t("Thermal: the manifold block lies in the inlet region; the other regions reuse their body solids.", "Thermisch: der Verteilerblock liegt in der Eintrittsregion; die anderen Regionen verwenden ihre Körper."),
        t("Structure: coil, casing walls and deck are the members of the unit, hubs and discs of the fans.", "Tragwerk: Register, Gehäusewände und Deck sind die Stäbe des Geräts, Naben und Scheiben die der Ventilatoren."),
    ],
    500: [
        t("Body: its own list for the 75 mm feature: the coil block 2.44 x 0.22 x 1.10 m, over it the hollow casing as a ring of walls 75 mm thick and a deck of 75 mm with two wells of 500 mm under the drums, four legs 80 x 80 x 500 mm, two fan drums 680 x 100 mm, one manifold block 160 x 180 x 900 mm with the terminal box 160 x 280 x 200 mm on it, two bearers, the slings as slender rods of their true 20 mm; overall size unchanged.", "Körper: eigene Liste für die kleinste Einzelheit von 75 mm: der Registerblock 2,44 x 0,22 x 1,10 m, darüber das hohle Gehäuse als Ring aus 75 mm dicken Wänden und einem Deck von 75 mm mit zwei Schächten von 500 mm unter den Trommeln, vier Füße 80 x 80 x 500 mm, zwei Ventilatortrommeln 680 x 100 mm, ein Verteilerblock 160 x 180 x 900 mm mit dem Klemmenkasten 160 x 280 x 200 mm darauf, zwei Kanthölzer, die Schlingen als schlanke Stäbe mit ihren wahren 20 mm; Gesamtgröße unverändert."),
        t("Thermal: each drum is a guard ring round a wheel column of 300 mm, so that the air reaches the fan chamber through the ring as it does in reality; the manifold is cut into its inlet and outlet half.", "Thermisch: jede Trommel ist ein Gitterring um eine Laufradsäule von 300 mm, sodass die Luft wie in Wirklichkeit durch den Ring in die Ventilatorkammer gelangt; der Verteiler ist in Eintritts- und Austrittshälfte geteilt."),
        t("Structure: each drum is the member of its fan bone, which the scale cannot show apart from the guard.", "Tragwerk: jede Trommel ist der Stab ihres Ventilatorknochens, den der Maßstab nicht vom Gitter trennen kann."),
    ],
}

CU_TUBE_KG_M = math.pi * 0.0155 * 0.0004 * 8960
COIL_TUBES_KG = round(4 * 27 * 2.376 * CU_TUBE_KG_M, 1)
COIL_FINS_KG = round(2.376 / 0.0021 * 1.096 * 0.139 * 0.9 * 0.00012 * 2700, 1)
COIL_FRAME_KG = 15.0
SHEET_M2 = 2 * 2.38 * 0.28 + 2 * 1.10 * 0.50 + (2.38 * 1.10 - 2 * math.pi * HOLE_R ** 2) + 1.096 * 0.278 + 2 * math.pi * 0.3325 * 0.145 * 2 + (2 * 0.06 * 0.22 + 1.0 * 0.22 + 2 * 0.06 * 1.0)
CASING_KG = round(SHEET_M2 * SHEET * RHO_STEEL, 1)
LEGS_KG = round(4 * (0.28 * 0.003 * 0.492 + 0.12 * 0.10 * 0.008) * RHO_STEEL + 2 * 0.16 * 0.002 * 0.98 * RHO_STEEL + 4 * 0.07 * 0.07 * 0.01 * RHO_STEEL, 1)
MOTOR_KG, IMPELLER_KG, GUARD_KG = 14.0, 9.0, 3.0
HEADER_KG = round(2 * (math.pi * 0.0525 * 0.0015 * 8960 * 0.9 + 2.5 + 3.1 + 0.6), 1)
BOX_KG = 2.5
UNIT_PARTS = [(COIL_TUBES_KG + COIL_FINS_KG + COIL_FRAME_KG, 1.25, 0.61), (CASING_KG, 1.25, 0.88), (LEGS_KG, 1.25, 0.30), (2 * MOTOR_KG, 1.25, 1.07), (2 * GUARD_KG, 1.25, 1.09), (HEADER_KG, 2.52, 0.61), (BOX_KG, 2.49, 0.88)]
UNIT_ONLY_KG = round(sum(m for m, _, _ in UNIT_PARTS), 2)
UNIT_CX = sum(m * x for m, x, _ in UNIT_PARTS) / UNIT_ONLY_KG
UNIT_CV = sum(m * v for m, _, v in UNIT_PARTS) / UNIT_ONLY_KG
UNIT_KG = round(UNIT_ONLY_KG + 2 * IMPELLER_KG, 2)
BEARER_KG = round(BEAR * BEAR * WIDTH * RHO_SPRUCE, 2)
SLINGS_KG = round(4 * (SLING_LEG_KG + SHACKLE_KG) + LINK_KG, 2)
MASS = round(UNIT_KG + 2 * BEARER_KG + SLINGS_KG, 2)
FLUID_N = round(FLUID_L / 1000 * FLUID_RHO * G, 1)
TOTAL_W = 2 * FAN_W

MATERIALS = [
    {"id": "coated-sheet", "title": t("Galvanised steel sheet DX51D+Z275 of 2 mm with light grey polyester powder coat, chalked", "Verzinktes Stahlblech DX51D+Z275 von 2 mm mit lichtgrauer Polyester-Pulverbeschichtung, gekreidet"), "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 280e6, "source": "literature", "reference": "en-10346"},
    {"id": "galvanised-steel", "title": t("Hot-dip galvanised steel, zinc dull with white rust", "Feuerverzinkter Stahl, Zink matt mit Weißrost"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "aluminium-fins", "title": t("Aluminium fins of 0.12 mm at 2.1 mm pitch on copper tubes, dusty and oxidised", "Aluminiumlamellen von 0,12 mm mit 2,1 mm Teilung auf Kupferrohren, verstaubt und oxidiert"), "emissivity": 0.3, "solarAbsorptivity": 0.45, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 100e6, "source": "literature", "reference": "vdi-heat-atlas"},
    {"id": "copper-oxidised", "title": t("Copper tube Cu-DHP, brown oxidised", "Kupferrohr Cu-DHP, braun oxidiert"), "emissivity": 0.6, "solarAbsorptivity": 0.65, "densityKgM3": 8960, "conductivityWmK": 380, "specificHeatJKgK": 385, "elasticModulusPa": 120e9, "strengthPa": 200e6, "source": "literature", "reference": "en-12735-1"},
    {"id": "primed-steel", "title": t("Flange and blank flange P250GH with red-brown primer, rust at the rim", "Flansch und Blindflansch P250GH mit rotbrauner Grundierung, Rost am Rand"), "emissivity": 0.9, "solarAbsorptivity": 0.72, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 250e6, "source": "literature", "reference": "en-1092-1"},
    {"id": "zinc-plated-steel", "title": t("Zinc-plated bolts, grade 8.8", "Galvanisch verzinkte Schrauben, Güte 8.8"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 640e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "coated-wire", "title": t("Steel wire guard, black plastic coated, the coat cracked at the welds", "Schutzgitter aus Stahldraht, schwarz kunststoffbeschichtet, an den Schweißpunkten gerissen"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "motor-housing", "title": t("Die-cast aluminium rotor and electronics housing, black coated", "Rotor und Elektronikgehäuse aus Aluminiumdruckguss, schwarz beschichtet"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": 2700, "conductivityWmK": 120, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 140e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "aluminium-impeller", "title": t("Sickle blades of aluminium sheet, dull with a dust film", "Sichelschaufeln aus Aluminiumblech, matt mit Staubfilm"), "emissivity": 0.25, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 100e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "polycarbonate", "title": t("Terminal box of grey polycarbonate, yellowed", "Klemmenkasten aus grauem Polycarbonat, vergilbt"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 1200, "conductivityWmK": 0.2, "specificHeatJKgK": 1200, "source": "literature", "reference": "en-iso-10456"},
    {"id": "pvc-cable", "title": t("Black PVC sheathed cable, cut", "Schwarze PVC-Mantelleitung, abgeschnitten"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": 1400, "conductivityWmK": 0.17, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "polyester-sling", "title": t("Polyester round sling in a woven sleeve, dusty", "Polyester-Rundschlinge im gewebten Schlauch, verstaubt"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 1380, "conductivityWmK": 0.2, "specificHeatJKgK": 1300, "elasticModulusPa": 5e9, "strengthPa": 400e6, "source": "literature", "reference": "en-1492-2"},
    {"id": "tag-card", "title": t("Tag of coated card", "Anhänger aus beschichtetem Karton"), "emissivity": 0.9, "solarAbsorptivity": 0.3, "densityKgM3": 800, "conductivityWmK": 0.15, "specificHeatJKgK": 1300, "source": "literature", "reference": "ashrae-2021"},
    {"id": "spruce-weathered", "title": t("Squared spruce C24, weathered grey", "Kantholz Fichte C24, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_SPRUCE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]

REFERENCES = [
    {"id": "class-data-note", "citation": "Typical data of flat-bed dry coolers with two axial fans of 630 mm for 50 to 70 kW (water-glycol 40/35 degC, air 25 degC): casing about 2.4 to 2.8 m long and 1.1 to 1.2 m wide, coil of four rows of copper tube 5/8 inch with aluminium fins at 2.1 mm pitch, leg height 0.5 m, connections DN 50, EC fans of about 0.7 kW and 9000 m3/h each, about 250 to 330 kg; values are estimates typical of the class, not of one product (authored-estimate). One web search for a data sheet of this size was made on 24 December 2026 and returned none, so no data sheet was consulted."},
    {"id": "en-1048", "citation": "EN 1048:2014 Heat exchangers, air cooled liquid coolers (dry coolers), test procedures for establishing the performance (capacity at stated liquid and air temperatures, air volume flow, fan power)."},
    {"id": "en-1092-1", "citation": "EN 1092-1:2018 Flanges and their joints, circular flanges for pipes, PN designated, steel flanges (DN 50 PN 16: outside diameter 165 mm, bolt circle 125 mm, four bolts M16; blank flange type 05 about 18 mm thick)."},
    {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275: zinc coating 275 g/m2)."},
    {"id": "en-12735-1", "citation": "EN 12735-1:2020 Copper and copper alloys, seamless round tubes for air conditioning and refrigeration, tubes for piping systems (Cu-DHP, density 8.94 to 8.96 kg/dm3)."},
    {"id": "eu-327-2011", "citation": "Commission Regulation (EU) No 327/2011 implementing Directive 2009/125/EC with regard to ecodesign requirements for fans driven by motors with an electric input power between 125 W and 500 kW (the nameplate of a fan states its electric input)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C24: f_m,k 24 MPa, E0,mean 11 GPa; 450 kg/m3 taken for weathered timber)."},
    {"id": "en-1492-2", "citation": "EN 1492-2:2000+A1:2008 Textile slings, safety, roundslings made of man-made fibres for general purpose use (four round slings of 1 t with shackles in the lifting lugs)."},
    {"id": "vdi-heat-atlas", "citation": "VDI Heat Atlas, 2nd English ed. (2010), chapter M1 Heat transfer to finned tubes and chapter D6 properties of solids (aluminium fins, overall coefficient of finned coils in forced air about 25 to 45 W/m2K on the finned surface)."},
    {"id": "vdi-2047-2", "citation": "VDI 2047 part 2 (2019) Open recooler systems, securing hygienically sound operation of evaporative cooling systems (named for the distinction: a dry cooler has no wetted surface and falls outside it)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (design conductivity and heat capacity of steel, plastics and softwood)."},
    {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, emissivities and solar absorptances: light grey paint 0.9 and about 0.5 when chalked, oxidised zinc coating about 0.28, dull oxidised aluminium 0.2 to 0.3, black coatings 0.9; chapter 31 physical properties of secondary coolants (ethylene glycol 35 %: density 1045 kg/m3, specific heat 3.6 kJ/kgK at 40 degC)."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types, contents and basic principles of presentation (scales, line groups)."},
]

SIDE_SECTION = {"areaM2": 0.002, "secondMomentM4": 4.1667e-05, "extremeFibreM": 0.25, "material": "coated-sheet", "title": t("Two casing sides, folded sheet 2 x 500 mm each", "Zwei Gehäuseseiten, gekantetes Blech je 2 x 500 mm")}
BEARER_SECTION = {"areaM2": 0.01, "secondMomentM4": 8.333e-06, "extremeFibreM": 0.05, "material": "spruce-weathered", "title": t("Squared timber C24 100 x 100 mm", "Kantholz C24 100 x 100 mm")}
SHAFT_SECTION = {"areaM2": 0.000491, "secondMomentM4": 1.917e-08, "extremeFibreM": 0.0125, "material": "motor-housing", "title": t("Motor shaft 25 mm", "Motorwelle 25 mm")}


def mass(kg, cx, cy, reference="class-data-note"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "bearer-rear", "parent": "yard", "title": t("Bearer under the rear legs", "Kantholz unter den hinteren Füßen"), "x": BEARER_X[0], "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "bearer-front", "parent": "yard", "title": t("Bearer under the front legs", "Kantholz unter den vorderen Füßen"), "x": BEARER_X[1], "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "travel", "parent": "yard", "title": t("Way from the yard to the roof (massless)", "Weg vom Lagerplatz auf das Dach (masselos)"), "x": 0, "y": BEAR, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 4}},
    {"id": "carrier", "parent": "travel", "title": t("Lift carrier (massless, the way of the cooler on the crane)", "Hubträger (masselos, der Weg des Kühlers am Kran)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 1.2}},
    {"id": "unit", "parent": "carrier", "title": t("Cooler: coil, casing, legs, collars with guards and motors, headers with flanges, terminal box (axis from the bend end to the header end)", "Kühler: Register, Gehäuse, Füße, Düsen mit Gittern und Motoren, Sammler mit Flanschen, Klemmenkasten (Achse vom Bogenende zum Sammlerende)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": LENGTH, "joint": {"type": "fixed"}, "mass": mass(UNIT_ONLY_KG, UNIT_CX, UNIT_CV), "section": SIDE_SECTION},
    {"id": "fan-1", "parent": "unit", "title": t("Rear fan wheel: rotor hub with five sickle blades (axis up along the shaft)", "Hinteres Laufrad: Rotornabe mit fünf Sichelschaufeln (Achse entlang der Welle nach oben)"), "x": FAN_X[0], "y": FAN_V, "angleDeg": 90, "lengthM": HUB_H, "joint": {"type": "revolute", "continuousTwist": True}, "mass": mass(IMPELLER_KG, 0.05, 0), "section": SHAFT_SECTION},
    {"id": "fan-2", "parent": "unit", "title": t("Front fan wheel: rotor hub with five sickle blades (axis up along the shaft)", "Vorderes Laufrad: Rotornabe mit fünf Sichelschaufeln (Achse entlang der Welle nach oben)"), "x": FAN_X[1], "y": FAN_V, "angleDeg": 90, "lengthM": HUB_H, "joint": {"type": "revolute", "continuousTwist": True}, "mass": mass(IMPELLER_KG, 0.05, 0), "section": SHAFT_SECTION},
]


SLING_SECTION = {"areaM2": 0.000314, "secondMomentM4": 7.854e-09, "extremeFibreM": 0.01, "material": "polyester-sling", "title": t("Round sling, 20 mm across", "Rundschlinge, 20 mm dick")}
LINK_SECTION = {"areaM2": 0.000256, "secondMomentM4": 5.461e-09, "extremeFibreM": 0.008, "material": "galvanised-steel", "title": t("Master link, 16 mm steel", "Aufhängeglied, 16 mm Stahl")}
BONES.append({"id": "sling-hoist", "parent": "yard", "title": t("Way of the slings (massless): on the deck, up with the crane hook, down on the yard", "Weg der Schlingen (masselos): auf dem Deck, mit dem Kranhaken nach oben, am Boden des Lagerplatzes"), "x": 0, "y": BEAR + EYE_V, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -1.2, "maxM": 1.2}})
for _end, _en, _de in (("rear", "Rear", "Hintere"), ("front", "Front", "Vordere")):
    for _side, _sen, _sde in (("l", "left", "linke"), ("r", "right", "rechte")):
        _leg = SLING_LEGS[f"{_end}-{_side}"]
        BONES.append({"id": f"sling-{_end}-{_side}", "parent": "sling-hoist", "title": t(f"{_en} {_sen} round sling with its shackle (axis from the lug to the master link)", f"{_de} {_sde} Rundschlinge mit ihrem Schäkel (Achse von der Öse zum Aufhängeglied)"), "x": _leg["x"], "y": 0, "z": _leg["w"], "angleDeg": _leg["rest"][0], "abductionDeg": _leg["rest"][1], "lengthM": r6(_leg["length"]), "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 90}, "mass": mass(SLING_LEG_KG + SHACKLE_KG, _leg["length"] / 3, 0, "en-1492-2"), "section": SLING_SECTION})
BONES.append({"id": "sling-link", "parent": f"sling-{LINK_CARRIER}", "title": t("Master link that gathers the four slings under the crane hook", "Aufhängeglied, das die vier Schlingen unter dem Kranhaken fasst"), "x": r6(SLING_LEGS[LINK_CARRIER]["length"]), "y": 0, "angleDeg": 0, "twistDeg": 90, "lengthM": 2 * LINK_R, "joint": {"type": "revolute", "minDeg": -180, "maxDeg": 180, "twistMinDeg": -180, "twistMaxDeg": 180}, "mass": mass(LINK_KG, LINK_R, 0, "en-1492-2"), "section": LINK_SECTION})


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5}
SIDES = (("l", 1, "left", "links"), ("r", -1, "right", "rechts"))
ENDS = (("rear", "rear", "hinten"), ("front", "front", "vorn"))
ANCHORS = []
for end, en, de in ENDS:
    for side, sign, sen, sde in SIDES:
        ANCHORS.append(anchor(f"bearer-{end}-ground-{side}", f"bearer-{end}", 0.05, 0, sign * 0.45, "support", f"Ground under the {en} bearer, {sen}", f"Boden unter dem Kantholz {de}, {sde}", footprintLengthM=0.1, footprintWidthM=0.2, **SUP))
for (end, en, de), x in zip(ENDS, LUG_X):
    for side, sign, sen, sde in SIDES:
        ANCHORS.append(anchor(f"sling-{end}-{side}", "unit", x, 1.04, sign * LUG_W, "support", f"Shackle in the {en} {sen} lifting lug", f"Schäkel in der Kranöse {de} {sde}", footprintLengthM=0.03, footprintWidthM=0.01, **SUP))
for (end, en, de), (x0, x1) in zip(ENDS, LEG_X):
    for side, sign, sen, sde in SIDES:
        ANCHORS.append(anchor(f"foot-{end}-{side}", "unit", (x0 + x1) / 2, 0, sign * 0.50, "support", f"Foot plate {en} {sen} on the roof bearer", f"Fußplatte {de} {sde} auf dem Dachlager", footprintLengthM=0.12, footprintWidthM=0.1, **SUP))
for k, x in enumerate(FAN_X, 1):
    ANCHORS.append(anchor(f"fan-{k}-outlet", "unit", x, UNIT_H, 0, "emitter", f"Centre of the guard grille of fan {k}", f"Mitte des Schutzgitters von Ventilator {k}"))
ANCHORS.append(anchor("fluid-centre", "unit", 1.25, 0.61, 0, "load", "Centre of the water-glycol filling of the coil", "Schwerpunkt der Wasser-Glykol-Füllung des Registers"))

ROWS = [{"v": 0.5, "supplyTempC": 35, "returnTempC": 32}, {"v": 1, "supplyTempC": 40, "returnTempC": 35}]


def hydronic(id_, en, de, material, area, length, geometry, capacity, position, film, reference, **kw):
    """🚰 One region fed by the cooling circuit."""
    r = {"id": id_, "title": t(en, de), "kind": "surface", "model": "hydronic", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": capacity, "hydronic": {"key": "cooling-circuit", "rows": ROWS, "flowPosition": position, "filmM2KW": film}, "source": "authored-estimate", "reference": reference}
    r.update(kw)
    return r


def passive(id_, en, de, material, area, length, geometry, sky, capacity, reference):
    """🧱 One passive region."""
    return {"id": id_, "title": t(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": capacity, "source": "authored-estimate", "reference": reference}


def fan_region(k, en, de, area):
    """⚙️ One fan with its EC motor: the nameplate and the motor loss."""
    return {"id": f"fan-{k}", "title": t(en, de), "kind": "engine", "model": "operating", "material": "motor-housing", "areaM2": area, "characteristicLengthM": 0.16, "geometry": "cylinder", "skyViewFactor": 0.6, "layers": [], "heatCapacityJM2K": 9000, "source": "authored-estimate", "reference": "eu-327-2011", "operating": {"key": "fan-speed", "heatW": 90}, "ratedPowerW": FAN_W, "ratedPowerBasis": "electrical-input"}


AREA = {"coil": 6.2, "casing": 9.5, "guards": 1.55, "fan": 0.55, "header": 0.235, "terminal-box": 0.16, "legs": 1.0, "bearers": 0.9, "slings": 0.46}
REGIONS = [
    hydronic("coil", "Fin pack of the coil (mean of flow and return)", "Lamellenpaket des Registers (Mittel aus Vor- und Rücklauf)", "aluminium-fins", AREA["coil"], 1.1, "horizontal-plate-down", 2500, 0.5, 0.01, "en-1048", ratedPowerW=0, ratedPowerBasis="passive"),
    passive("casing", "Casing sheets: sides, end plates, deck, partition, bend cover", "Gehäusebleche: Seiten, Endbleche, Deck, Trennwand, Bogenhaube", "coated-sheet", AREA["casing"], 1.1, "horizontal-plate-up", 0.8, 7065, "ashrae-2021"),
    passive("guards", "Collars and guard grilles", "Düsen und Schutzgitter", "coated-wire", AREA["guards"], 0.68, "cylinder", 0.9, 7065, "ashrae-2021"),
    fan_region(1, "Rear fan: EC motor, hub and blades", "Hinterer Ventilator: EC-Motor, Nabe und Schaufeln", AREA["fan"]),
    fan_region(2, "Front fan: EC motor, hub and blades", "Vorderer Ventilator: EC-Motor, Nabe und Schaufeln", AREA["fan"]),
    hydronic("header-inlet", "Inlet header with stub and flange (40 degC)", "Eintrittssammler mit Stutzen und Flansch (40 °C)", "copper-oxidised", AREA["header"], 0.054, "cylinder", 5200, 0, 0.002, "en-1048"),
    hydronic("header-outlet", "Outlet header with stub and flange (35 degC)", "Austrittssammler mit Stutzen und Flansch (35 °C)", "copper-oxidised", AREA["header"], 0.054, "cylinder", 5200, 1, 0.002, "en-1048"),
    passive("terminal-box", "Terminal box with isolator", "Klemmenkasten mit Reparaturschalter", "polycarbonate", AREA["terminal-box"], 0.2, "vertical-plate", 0.4, 4300, "en-iso-10456"),
    passive("legs", "Legs, foot plates, cross struts and lifting lugs", "Füße, Fußplatten, Querstreben und Kranösen", "galvanised-steel", AREA["legs"], 0.5, "vertical-plate", 0.3, 10600, "ashrae-2021"),
    passive("bearers", "Squared timber bearers", "Kanthölzer", "spruce-weathered", AREA["bearers"], 0.1, "horizontal-plate-up", 0.3, 24000, "en-iso-10456"),
    passive("slings", "Round slings with shackles and master link", "Rundschlingen mit Schäkeln und Aufhängeglied", "polyester-sling", AREA["slings"], 0.02, "cylinder", 0.6, 9000, "en-1492-2"),
]
REGION_IDS = [r["id"] for r in REGIONS]


def bind(fan, circuit, sun):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": sun} for rid in REGION_IDS}
    regions["coil"] = {"exposedFraction": 1, "sunlitFraction": 0}
    regions["legs"] = {"exposedFraction": 1, "sunlitFraction": sun / 2}
    regions["bearers"] = {"exposedFraction": 0.75, "sunlitFraction": sun / 3, "contact": {"fraction": 0.25, "tempC": 18}}
    return {"operating": {"fan-speed": fan, "cooling-circuit": circuit}, "regions": regions, "emitters": {"fan-1-jet": fan, "fan-2-jet": fan}}


BEARER_CONTACTS = [a["id"] for a in ANCHORS if a["id"].startswith("bearer")]
SLINGS = [a["id"] for a in ANCHORS if a["id"].startswith("sling")]
TAUT = sling_offsets("taut")
HALF_TAUT = {bone: {channel: r6(value / 2) for channel, value in offsets.items()} for bone, offsets in TAUT.items()}
LAID = {"sling-hoist": {"dy": r6(SLING_R[50] - BEAR - EYE_V)}, **sling_offsets("down")}
FEET = [a["id"] for a in ANCHORS if a["id"].startswith("foot")]
ON_ROOF = {"travel": {"dx": SITE_DX}, "carrier": {"dy": -BEAR}, **LAID}
FLUID = [{"id": "fluid", "kind": "carried", "title": t(f"Water-glycol filling, {FLUID_L:.0f} l, {FLUID_N / 1000:.2f} kN", f"Wasser-Glykol-Füllung, {FLUID_L:.0f} l, {dez(f'{FLUID_N / 1000:.2f}')} kN"), "anchor": "fluid-centre", "fxN": 0, "fyN": -FLUID_N, "source": "literature", "reference": "ashrae-2021"}]


def pose(id_, en, de, den, dde, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    return {"id": id_, "title": t(en, de), "description": t(den, dde), "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", "Stored on two bearers", "Auf zwei Kanthölzern gelagert", "Drained, flushed and blanked, the cooler stands with its four foot plates on two squared bearers in the yard of the component exchange; the fan cable is cut at the terminal box; the four round slings lie shackled to the lugs along both edges of the deck, ready for the crane.", "Entleert, gespült und blindgeflanscht steht der Kühler mit seinen vier Fußplatten auf zwei Kanthölzern im Hof der Bauteilbörse; das Ventilatorkabel ist am Klemmenkasten abgeschnitten; die vier Rundschlingen liegen, an die Ösen geschäkelt, entlang beider Deckkanten für den Kran bereit.", {}, BEARER_CONTACTS, bind(0, 0, 0.6), []),
    pose("lifted", "Lifted on four slings", "An vier Schlingen angehoben", "Four round slings shackled into the lifting lugs on the deck meet in one master link 1.3 m above the lugs, over the centre of mass, and take the cooler 600 mm off the bearers; the bearers stay on the ground. The crane and its hook are not part of the asset.", "Vier in die Kranösen auf dem Deck geschäkelte Rundschlingen treffen sich 1,3 m über den Ösen in einem Aufhängeglied über dem Schwerpunkt und heben den Kühler 600 mm von den Kanthölzern; die Kanthölzer bleiben am Boden. Der Kran und sein Haken gehören nicht zum Objekt.", {"carrier": {"dy": LIFT_DY}, "sling-hoist": {"dy": LIFT_DY}, **TAUT}, SLINGS, bind(0, 0, 0.6), []),
    pose("reinstalled", "Reinstalled on a flat roof, 60 kW", "Auf einem Flachdach wieder eingebaut, 60 kW", "Back on a flat roof the cooler stands on its four feet and rejects 60 kW: water-glycol enters at 40 degC and leaves at 35 degC, both fans draw 2.5 m3/s each through the coil from below and blow it out upwards about 10 K warmer; the blanks stand for the pipe flanges. The slings are back on the yard between the bearers.", "Wieder auf einem Flachdach steht der Kühler auf seinen vier Füßen und führt 60 kW ab: Wasser-Glykol tritt mit 40 °C ein und mit 35 °C aus, beide Ventilatoren saugen je 2,5 m3/s von unten durch das Register und blasen sie etwa 10 K wärmer nach oben aus; die Blindflansche stehen für die Rohrflansche. Die Schlingen liegen wieder auf dem Lagerplatz zwischen den Kanthölzern.", ON_ROOF, FEET, bind(1, 1, 0.8), FLUID),
    pose("reinstalled-idle", "Reinstalled, circuit warm, fans stopped", "Wieder eingebaut, Kreis warm, Ventilatoren aus", "The same place before the fans start: the circuit already runs at 40/35 degC, the wheels stand still and the coil gives off only what free convection carries away.", "Derselbe Ort vor dem Anlauf der Ventilatoren: der Kreis läuft bereits mit 40/35 °C, die Laufräder stehen und das Register gibt nur ab, was die freie Konvektion wegträgt.", ON_ROOF, FEET, bind(0, 1, 0.8), FLUID),
]


def spin(t0, t1, both):
    """🌀 Fan twist keys of a clip instant: the front wheel runs 36 degrees ahead of the rear one."""
    return {"fan-1": {"twistDeg": t0}, "fan-2": {"twistDeg": t1 if both else t0}}


CLIPS = [
    {"id": "lift", "title": t("Lift off the bearers", "Von den Kanthölzern abheben"), "description": t("The crane swings the four slings up from the deck by their master link until they are taut and raises the cooler 600 mm in five seconds; the bearers stay on the ground.", "Der Kran zieht die vier Schlingen am Aufhängeglied vom Deck hoch, bis sie straff sind, und hebt den Kühler in fünf Sekunden um 600 mm; die Kanthölzer bleiben am Boden."), "durationS": 8, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "in"}, {"t": 1, "pose": "stored", "ease": "out", "bones": HALF_TAUT}, {"t": 2, "pose": "stored", "ease": "in", "bones": TAUT}, {"t": 4.5, "pose": "lifted", "ease": "out", "bones": {"carrier": {"dy": LIFT_DY / 2}, "sling-hoist": {"dy": LIFT_DY / 2}}}, {"t": 7, "pose": "lifted", "ease": "linear"}, {"t": 8, "pose": "lifted", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 2} for a in BEARER_CONTACTS] + [{"anchor": a, "fromS": 2, "toS": 8} for a in SLINGS],
     "phases": [{"id": "take-up", "fromS": 0, "toS": 2, "title": t("Slings taken up", "Schlingen gestrafft")}, {"id": "raise", "fromS": 2, "toS": 7, "title": t("Raise", "Anheben")}, {"id": "hold", "fromS": 7, "toS": 8, "title": t("Hold", "Halten")}],
     "events": [{"t": 2, "kind": "contact-off", "title": t("Cooler leaves the bearers", "Kühler verlässt die Kanthölzer")}], "tracks": []},
    {"id": "fan-start", "title": t("Fans start on the roof", "Ventilatoren laufen auf dem Dach an"), "description": t("With the circuit at 40/35 degC the two EC fans ramp up in eight seconds and the warm jets rise over the guards. The wheels are drawn at one twentieth of their 950 revolutions per minute so that the blades stay readable.", "Bei einem Kreis mit 40/35 °C laufen die beiden EC-Ventilatoren in acht Sekunden hoch und die warmen Strahlen steigen über den Gittern auf. Die Laufräder sind mit einem Zwanzigstel ihrer 950 Umdrehungen pro Minute gezeichnet, damit die Schaufeln lesbar bleiben."), "durationS": 14, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-idle", "ease": "linear", "bones": {"fan-1": {"twistDeg": 0}, "fan-2": {"twistDeg": 36}}}, {"t": 2, "pose": "reinstalled-idle", "ease": "in", "bones": {"fan-1": {"twistDeg": 0}, "fan-2": {"twistDeg": 36}}}, {"t": 10, "pose": "reinstalled", "ease": "linear", "bones": {"fan-1": {"twistDeg": 1140}, "fan-2": {"twistDeg": 1176}}}, {"t": 14, "pose": "reinstalled", "ease": "linear", "bones": {"fan-1": {"twistDeg": 2280}, "fan-2": {"twistDeg": 2316}}}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 14} for a in FEET],
     "phases": [{"id": "standstill", "fromS": 0, "toS": 2, "title": t("Standstill, circuit warm", "Stillstand, Kreis warm")}, {"id": "ramp", "fromS": 2, "toS": 10, "title": t("Ramp up", "Hochlauf")}, {"id": "duty", "fromS": 10, "toS": 14, "title": t("Full air flow", "Voller Luftstrom")}],
     "events": [{"t": 2, "kind": "operating", "title": t("Fans enabled", "Ventilatoren freigegeben"), "target": "fan-speed"}, {"t": 10, "kind": "operating", "title": t("Full speed, 60 kW rejected", "Volle Drehzahl, 60 kW abgeführt"), "target": "fan-speed"}],
     "tracks": [{"target": "operating:fan-speed", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 2, "v": 0}, {"t": 6, "v": 0.5}, {"t": 10, "v": 1}, {"t": 14, "v": 1}]}]},
]

EMITTERS = [{"id": f"fan-{k}-jet", "kind": "fan", "title": t(f"Warm air leaving the guard of fan {k} upwards", f"Warmluft aus dem Gitter von Ventilator {k} nach oben"), "anchor": f"fan-{k}-outlet", "directionDeg": 90, "diameterM": 0.65, "operatingKey": "fan-speed", "volumeFlowM3S": FLOW_M3S, "temperatureRiseK": AIR_RISE_K, "source": "authored-estimate", "reference": "en-1048"} for k in (1, 2)]

THERMAL = {
    "environment": {"airTempC": 25, "meanRadiantTempC": 27, "skyTempC": 8, "groundTempC": 30, "relativeHumidity": 0.5, "windMS": 1.0, "windDirectionDeg": 0, "solarWM2": 600, "diffuseFraction": 0.3, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "fan-speed", "title": t("Fan speed", "Ventilatordrehzahl"), "levels": [{"v": 0, "title": t("Stopped", "Stillstand")}, {"v": 0.5, "title": t("Half speed", "Halbe Drehzahl")}, {"v": 1, "title": t("950 rpm, 2.5 m3/s per fan", "950 1/min, 2,5 m3/s je Ventilator")}]},
        {"id": "cooling-circuit", "title": t("Cooling circuit", "Kühlkreis"), "levels": [{"v": 0, "title": t("Drained", "Entleert")}, {"v": 0.5, "title": t("Part load, 35/32 degC", "Teillast, 35/32 °C")}, {"v": 1, "title": t("60 kW, 40/35 degC", "60 kW, 40/35 °C")}]},
    ],
    "regions": REGIONS,
    "emitters": EMITTERS,
    "assumptions": [
        t(f"Power: the two EC fans state {FAN_W} W electrical input each ({TOTAL_W} W in all); the coil is fed from elsewhere and is passive with 0 W. The 60 kW are heat rejected from the circuit to the air, not power drawn.", f"Leistung: die zwei EC-Ventilatoren nennen je {FAN_W} W elektrische Aufnahme (zusammen {TOTAL_W} W); das Register wird von anderswo gespeist und ist passiv mit 0 W. Die 60 kW sind vom Kreis an die Luft abgegebene Wärme, keine aufgenommene Leistung."),
        t("Duty: 60 kW with 35 % ethylene glycol from 40 to 35 degC (3.3 kg/s) against 5.0 m3/s of air at 25 degC, which leaves 10.4 K warmer; logarithmic mean temperature difference 7.0 K, face velocity 1.9 m/s on 2.6 m2 of coil.", "Leistung: 60 kW mit 35 % Ethylenglykol von 40 auf 35 °C (3,3 kg/s) gegen 5,0 m3/s Luft von 25 °C, die 10,4 K wärmer austritt; mittlere logarithmische Temperaturdifferenz 7,0 K, Anströmgeschwindigkeit 1,9 m/s auf 2,6 m2 Register."),
        t("The air is drawn through the coil from below and leaves upwards through the two guards as two fan jets of 650 mm; with the fans stopped only the warm coil and headers remain as sources.", "Die Luft wird von unten durch das Register gesaugt und tritt nach oben durch die zwei Gitter als zwei Ventilatorstrahlen von 650 mm aus; bei stehenden Ventilatoren bleiben nur das warme Register und die Sammler als Quellen."),
        t("Aged surfaces: powder coat chalked (emissivity 0.9, solar absorptance 0.5), fins dusty and oxidised (0.3 instead of about 0.1 when bright), zinc with white rust (0.28), copper brown (0.6), grey spruce (0.9). The fan chambers are open through the fan openings, so the casing area counts both faces of its sheets.", "Gealterte Oberflächen: Pulverlack gekreidet (Emissionsgrad 0,9, solare Absorption 0,5), Lamellen verstaubt und oxidiert (0,3 statt etwa 0,1 blank), Zink mit Weißrost (0,28), Kupfer braun (0,6), graue Fichte (0,9). Die Ventilatorkammern sind über die Ventilatoröffnungen offen, die Gehäusefläche zählt daher beide Seiten ihrer Bleche."),
        t("Reference case: a summer day in the open at 25 degC with 600 W/m2 of sun; stored and lifted the cooler is drained and at ambient temperature.", "Referenzfall: ein Sommertag im Freien bei 25 °C mit 600 W/m2 Sonne; gelagert und angehoben ist der Kühler entleert und auf Umgebungstemperatur."),
    ],
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": [
    t("Supports per pose: stored, four ground contacts under the two bearers; lifted, four shackles in the lifting lugs 1.9 m apart, the master link above the centre of mass and the front slings therefore 0.1 m shorter; the slings themselves hang on the crane hook; reinstalled, the four foot plates on the roof bearers.", "Lager je Pose: gelagert vier Bodenkontakte unter den zwei Kanthölzern; angehoben vier Schäkel in den Kranösen im Abstand von 1,9 m, das Aufhängeglied über dem Schwerpunkt und die vorderen Schlingen daher 0,1 m kürzer; die Schlingen selbst hängen am Kranhaken; wieder eingebaut die vier Fußplatten auf den Dachlagern."),
    t(f"Masses: coil {COIL_TUBES_KG} kg of copper tube (108 tubes 15.9 x 0.4 mm), {COIL_FINS_KG} kg of fins and {COIL_FRAME_KG:.0f} kg of frame; casing sheets and collars {CASING_KG} kg from {SHEET_M2:.2f} m2 of 2 mm sheet; legs, struts and lugs {LEGS_KG} kg; two motors of {MOTOR_KG:.0f} kg, two guards of {GUARD_KG:.0f} kg, headers with flanges {HEADER_KG} kg, terminal box {BOX_KG} kg (cooler without wheels {UNIT_ONLY_KG} kg); two wheels of {IMPELLER_KG:.0f} kg on their bones (cooler {UNIT_KG} kg); two bearers of {BEARER_KG} kg; four round slings with shackles and master link {SLINGS_KG} kg; total {MASS} kg.", f"Massen: Register {dez(COIL_TUBES_KG)} kg Kupferrohr (108 Rohre 15,9 x 0,4 mm), {dez(COIL_FINS_KG)} kg Lamellen und {COIL_FRAME_KG:.0f} kg Rahmen; Gehäusebleche und Düsen {dez(CASING_KG)} kg aus {dez(f'{SHEET_M2:.2f}')} m2 Blech von 2 mm; Füße, Streben und Ösen {dez(LEGS_KG)} kg; zwei Motoren von {MOTOR_KG:.0f} kg, zwei Gitter von {GUARD_KG:.0f} kg, Sammler mit Flanschen {dez(HEADER_KG)} kg, Klemmenkasten {dez(BOX_KG)} kg (Kühler ohne Laufräder {dez(UNIT_ONLY_KG)} kg); zwei Laufräder von {IMPELLER_KG:.0f} kg an ihren Knochen (Kühler {dez(UNIT_KG)} kg); zwei Kanthölzer von {dez(BEARER_KG)} kg; vier Rundschlingen mit Schäkeln und Aufhängeglied {dez(SLINGS_KG)} kg; gesamt {dez(MASS)} kg."),
    t("The two folded casing sides of 2 x 500 mm are the member of the unit bone and span 2.22 m between the leg pairs; each wheel hangs on its 25 mm motor shaft.", "Die zwei gekanteten Gehäuseseiten von 2 x 500 mm sind der Stab des Geräteknochens und spannen 2,22 m zwischen den Fußpaaren; jedes Laufrad hängt an seiner Motorwelle von 25 mm."),
    t(f"Reinstalled, the coil holds {FLUID_L:.0f} l of water-glycol ({FLUID_N / 1000:.2f} kN) at its centre. Wind and snow on the roof are not drawn as loads.", f"Wieder eingebaut fasst das Register {FLUID_L:.0f} l Wasser-Glykol ({dez(f'{FLUID_N / 1000:.2f}')} kN) in seinem Schwerpunkt. Wind und Schnee auf dem Dach sind nicht als Lasten gezeichnet."),
], "clinical": False}

NEW_TAGS = {"dry-cooler": t("Dry cooler", "Rückkühler")}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "ventilation", "dry-cooler", "heat-exchanger", "coil", "fins", "copper", "aluminium", "galvanised-steel", "sheet-metal", "axial-fan", "grille", "flange", "flat-roof", "air-jet", "stored-on-bearers"]


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": HATCHES[scale], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": VOLUME_DECISIONS[scale]}


ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Flat-Bed Dry Cooler", "Gebrauchter Tisch-Rückkühler"),
    "summary": t(f"A used flat-bed dry cooler for 60 kW, 2.6 m long, 1.1 m wide and 1.1 m tall, {UNIT_KG:.0f} kg: a horizontal copper-aluminium coil in a chalked grey sheet casing on four legs, two EC axial fans of 630 mm under guard grilles on the deck, two copper headers with blanked DN 50 flanges at one end. Hail has combed fins flat in patches, the fan cable is cut. It stands drained on two squared bearers, hangs on four slings and works again on a flat roof, where water-glycol cools from 40 to 35 degC and warm air rises from both fans.", f"Ein gebrauchter Tisch-Rückkühler für 60 kW, 2,6 m lang, 1,1 m breit und 1,1 m hoch, {UNIT_KG:.0f} kg: ein liegendes Kupfer-Aluminium-Register in einem gekreideten grauen Blechgehäuse auf vier Füßen, zwei EC-Axialventilatoren von 630 mm unter Schutzgittern auf dem Deck, zwei Kupfersammler mit blindgeflanschten Anschlüssen DN 50 an einem Ende. Hagel hat Lamellen stellenweise umgelegt, das Ventilatorkabel ist abgeschnitten. Er steht entleert auf zwei Kanthölzern, hängt an vier Schlingen und arbeitet wieder auf einem Flachdach, wo Wasser-Glykol von 40 auf 35 °C abkühlt und über beiden Ventilatoren Warmluft aufsteigt."),
    "tags": [{"id": i, "title": NEW_TAGS.get(i) or TAGS[i]} for i in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": t(
        f"Typical flat-bed dry cooler with two EC axial fans of 630 mm: casing 2.38 x 1.10 x 0.50 m on legs of 0.50 m, coil of four rows with 2.6 m2 of face, collars 145 mm high, connections DN 50 PN 16 at the header end, overall 2.60 x 1.10 x 1.10 m. Cooler {UNIT_KG} kg, with bearers and slings {MASS} kg. Coolers of this build are fitted for a vertical or a horizontal coil; this one served its first life with the coil upright, where hail combed fins of the intake face flat, and is offered with legs for table mounting, so the patches now lie on the underside and at the lower edge of the fin pack. All values are typical of the class (authored-estimate); nothing is measured, no product is reproduced.",
        f"Typischer Tisch-Rückkühler mit zwei EC-Axialventilatoren von 630 mm: Gehäuse 2,38 x 1,10 x 0,50 m auf Füßen von 0,50 m, Register aus vier Rohrreihen mit 2,6 m2 Anströmfläche, Düsen 145 mm hoch, Anschlüsse DN 50 PN 16 am Sammlerende, gesamt 2,60 x 1,10 x 1,10 m. Kühler {dez(UNIT_KG)} kg, mit Kanthölzern und Schlingen {dez(MASS)} kg. Kühler dieser Bauart werden für stehendes oder liegendes Register ausgerüstet; dieser arbeitete in seinem ersten Leben mit stehendem Register, wo Hagel Lamellen der Ansaugseite umlegte, und wird mit Füßen für die Tischaufstellung angeboten, sodass die Stellen nun an der Unterseite und an der Unterkante des Lamellenpakets liegen. Alle Werte sind typisch für die Klasse (authored-estimate); nichts ist gemessen, kein Produkt ist nachgebildet.")}),
    "dimensions": {"heightM": r6(UNIT_H + BEAR), "widthM": LENGTH, "depthM": WIDTH, "massKg": MASS},
    "materials": MATERIALS,
    "rig": {"kind": "mechanical", "root": "yard", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

DOC = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}

if __name__ == "__main__":
    (HERE / "🔣️.json").write_text(json.dumps(DOC, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg, cooler {UNIT_KG} (without wheels {UNIT_ONLY_KG} at {UNIT_CX:.3f}/{UNIT_CV:.3f}), casing {CASING_KG} from {SHEET_M2:.2f} m2, coil {COIL_TUBES_KG}+{COIL_FINS_KG}, legs {LEGS_KG}, headers {HEADER_KG}, bearer {BEARER_KG}")
    print(f"[DEBUG] solids {[(s, len(PARTS[s])) for s in PARTS]}")
