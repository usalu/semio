"""🥅️ Handcrafts the staffage asset `volleyball-net-system`: two padded steel posts, the FIVB net with bands, cable, rope and antennas, adjustable in height.

Usage: `python3 net.py` writes `🪑️objects/volleyball-net-system/🔣️.json` and `rows/volleyball-net-system.json` (the manifest row).
Frame: x across the net (ahead), y up, z along the net (left +). The net plane is x = 0, the posts stand at z = ±5.5 m, the sidelines are at z = ±4.5 m.
"""
import json
import math
import os

from common import BANDS, EXPORTS, SCALES, R, T, manifest_row, write_asset
from net_texts import TEXT

HERE = os.path.dirname(os.path.abspath(__file__))
G = 9.80665
MEN, WOMEN = 2.43, 2.24
POST_Z, POST_H, POST_R, PAD_R, PAD_TOP = 5.5, 2.55, 0.05715, 0.085, 1.95
NET_HALF, NET_DEEP, TOP_BAND, BOTTOM_BAND, SIDE_BAND = 4.75, 1.0, 0.07, 0.05, 0.05
MESH_TOP, MESH_BOTTOM = -TOP_BAND, -(NET_DEEP - BOTTOM_BAND)
POCKET_Y = -0.52
RINGS = {
    50: [("mesh-field", NET_HALF, MESH_BOTTOM, MESH_TOP, 0.0), ("mesh-ring-outer", 2.5, -0.87, -0.17, 0.3), ("mesh-ring-inner", 1.0, -0.77, -0.27, 0.65), ("mesh-pocket", 0.3, -0.67, -0.37, 1.0)],
    100: [("mesh-field", NET_HALF, MESH_BOTTOM, MESH_TOP, 0.0), ("mesh-ring", 2.0, -0.87, -0.17, 0.4), ("mesh-pocket", 0.6, -0.77, -0.27, 1.0)],
    200: [("mesh-field", NET_HALF, MESH_BOTTOM, MESH_TOP, 0.0), ("mesh-pocket", 1.0, -0.87, -0.17, 0.8)],
    500: [("mesh-field", NET_HALF, MESH_BOTTOM, MESH_TOP, 0.0), ("mesh-pocket", 1.5, -0.77, -0.27, 0.7)],
}
ANTENNA_Z, ANTENNA_R, ANTENNA_L = 4.505, 0.005, 1.8
CABLE_Y, ROPE_Y, LINE_R = -0.012, -0.985, 0.0025
LIMB = [0.5, 0.5, 0.5, 0.5]
BULGE = 0.18
TONE = {"steel": 0.8, "padding": 0.4, "band": 0.96, "mesh": 0.78, "red": 0.45, "white": 0.95, "line": 0.55}


def circle(cx, cy, r, n=32):
    return [[cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)] for i in range(n)]


def base(i, bone, material, tone, role="body", **more):
    return {"id": i, "bone": bone, "material": material, "role": role, "tone": tone, **more}


def build_scale(scale):
    """🧊️ Body solids with their region, their structural label and the drawing of one scale."""
    fine = scale in (50, 100)
    body, region, label, extra = [], {}, {}, []
    facets = {50: 32, 100: 16, 200: 14, 500: 12}[scale]

    def add(solid, reg, struct=None):
        body.append(solid)
        region[solid["id"]] = reg
        if struct:
            label[solid["id"]] = struct

    for side, z in (("left", POST_Z), ("right", -POST_Z)):
        bone = f"post-{side}"
        if fine:
            add({**base(bone, bone, "steel-coated", TONE["steel"]), "kind": "loft", "sections": [{"at": [0, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}, {"at": [POST_H, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}], "capStart": True, "capEnd": True}, None, ("member", bone))
            add({**base(f"padding-{side}", bone, "padding-foam", TONE["padding"]), "kind": "extrude", "profile": circle(0, 0, PAD_R, facets), "holes": [circle(0, 0, POST_R, facets - 4)], "plane": "yz", "from": 0.02, "to": PAD_TOP}, None)
            extra.append({**base(f"th-{bone}", bone, "steel-coated", TONE["steel"]), "kind": "loft", "sections": [{"at": [PAD_TOP, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}, {"at": [POST_H, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}], "capStart": True, "capEnd": True, "region": "post-steel"})
            extra.append({**base(f"th-padding-{side}", bone, "padding-foam", TONE["padding"]), "kind": "extrude", "profile": circle(0, 0, PAD_R, facets), "plane": "yz", "from": 0.02, "to": PAD_TOP, "region": "post-padding"})
            add({**base(f"collar-{side}", "net-height", "steel-coated", 0.6), "kind": "extrude", "profile": circle(z, 0, 0.076, facets), "holes": [circle(z, 0, POST_R + 0.0005, facets - 4)], "plane": "zx", "from": -0.045, "to": 0.015}, "post-steel", ("joint", "net-height"))
        else:
            add({**base(bone, bone, "steel-coated", TONE["steel"]), "kind": "loft", "sections": [{"at": [PAD_TOP, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}, {"at": [POST_H, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}], "capStart": True, "capEnd": True}, "post-steel")
            add({**base(f"padding-{side}", bone, "padding-foam", TONE["padding"]), "kind": "extrude", "profile": circle(0, 0, PAD_R, facets), "plane": "yz", "from": 0, "to": PAD_TOP}, "post-padding")
    add({**base("cable", "net-height", "steel-cable", TONE["line"], slender=True), "kind": "capsule", "p0": [0, CABLE_Y, -(POST_Z - POST_R)], "p1": [0, CABLE_Y, POST_Z - POST_R], "r0": LINE_R, "r1": LINE_R}, "post-steel", ("member", "net-height"))
    rope_reach = POST_Z - PAD_R
    add({**base("rope", "net-height", "canvas-polyester", TONE["band"], slender=True), "kind": "capsule", "p0": [0, ROPE_Y, -rope_reach], "p1": [0, ROPE_Y, rope_reach], "r0": LINE_R, "r1": LINE_R}, "net-bands", ("member", "net-height"))
    rings = RINGS[scale]
    for n, (name, half, low, high, weight) in enumerate(rings):
        solid = {**base(name, "net-height", "mesh-cord", TONE["mesh"], role="glazing", sheet=True), "kind": "extrude", "profile": [[low, -half], [high, -half], [high, half], [low, half]], "plane": "yz", "from": -0.0015, "to": 0.0015}
        if n + 1 < len(rings):
            _, inner, inner_low, inner_high, _ = rings[n + 1]
            solid["holes"] = [[[inner_low, -inner], [inner_high, -inner], [inner_high, inner], [inner_low, inner]]]
        if weight > 0:
            solid["weights"] = [{"bone": "net-height", "weight": round(1 - weight, 3)}, {"bone": "pocket", "weight": weight}] if weight < 1 else [{"bone": "pocket", "weight": 1}]
        add(solid, "net-mesh")
    band = lambda i, size, at: {**base(i, "net-height", "canvas-polyester", TONE["band"], sheet=True), "kind": "box", "size": size, "transform": {"translation": at}}
    thick = 0.002
    add(band("band-bottom", [thick, BOTTOM_BAND, 2 * NET_HALF], [0, -NET_DEEP + BOTTOM_BAND / 2, 0]), "net-bands", ("member", "net-height"))
    add(band("band-top", [thick, TOP_BAND, 2 * NET_HALF], [0, -TOP_BAND / 2, 0]), "net-bands", ("member", "net-height"))
    for side, sign in (("left", 1), ("right", -1)):
        add(band(f"band-side-{side}", [thick, NET_DEEP, SIDE_BAND], [0, -NET_DEEP / 2, sign * (4.5 - SIDE_BAND / 2)]), "net-bands", ("member", "net-height"))
        if fine:
            add({**base(f"dowel-{side}", "net-height", "grp-white", TONE["white"], slender=True), "kind": "capsule", "p0": [0, -0.99, sign * NET_HALF], "p1": [0, -0.01, sign * NET_HALF], "r0": 0.01, "r1": 0.01}, "net-bands", ("member", "net-height"))
    stripes = {}
    for side in ("left", "right"):
        bone = f"antenna-{side}"
        if scale == 50:
            for k in range(18):
                colour = "red" if k % 2 == 0 else "white"
                solid = {**base(f"{bone}-stripe-{k + 1}", bone, f"grp-{colour}", TONE[colour]), "kind": "extrude", "profile": circle(0, 0, ANTENNA_R, 12), "plane": "yz", "from": round(0.1 * k, 3), "to": round(0.1 * (k + 1), 3)}
                add(solid, "antennas")
                stripes.setdefault((side, colour), []).append(solid["id"])
        else:
            add({**base(bone, bone, "grp-red", 0.6, slender=True), "kind": "extrude", "profile": circle(0, 0, ANTENNA_R, 8), "plane": "yz", "from": 0, "to": ANTENNA_L}, "antennas", ("member", bone))

    thermal = extra + [{"id": f"th-{s['id']}", "of": s["id"], "region": region[s["id"]]} for s in body if region[s["id"]]]
    structure = [{"id": f"st-{i}", "of": i, "member": member, "part": part} for i, (part, member) in label.items()]
    mark = {50: 0.02, 100: 0.032, 200: 0.064, 500: 0.16}[scale]
    own = lambda i, bone, at, part, member, **geometry: {**base(i, bone, "steel-coated", 0.3, role="detail"), **geometry, "transform": {"translation": at}, "member": member, "part": part}
    for side in ("left", "right"):
        bone = f"post-{side}"
        if not fine:
            structure.append({**base(f"m-{bone}", bone, "steel-coated", 0.3, role="detail"), "kind": "loft", "sections": [{"at": [0, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}, {"at": [POST_H, 0, 0], "rx": POST_R, "ry": POST_R, "exponent": 2, "rotation": LIMB}], "capStart": True, "capEnd": True, "member": bone, "part": "member"})
        if scale == 50:
            structure.append({**base(f"m-antenna-{side}", f"antenna-{side}", "grp-red", 0.3, role="detail", slender=True), "kind": "capsule", "p0": [0.004, 0, 0], "p1": [ANTENNA_L - 0.004, 0, 0], "r0": 0.004, "r1": 0.004, "member": f"antenna-{side}", "part": "member"})
        if scale != 500:
            structure.append(own(f"j-socket-{side}", bone, [{50: 0.03, 100: 0.04, 200: 0.05, 500: 0.08}[scale], 0, 0], "joint", bone, kind="box", size=[{50: 0.06, 100: 0.08, 200: 0.1, 500: 0.16}[scale], 0.1, 0.1]))
        structure.append(own(f"mass-{bone}", bone, [1.2557, 0, 0], "mass", bone, kind="ellipsoid", radii=[mark, mark, mark]))
        if scale == 50:
            structure.append(own(f"mass-antenna-{side}", f"antenna-{side}", [0.9, 0, 0], "mass", f"antenna-{side}", kind="ellipsoid", radii=[mark / 4, mark / 4, mark / 4]))
    structure.append(own("mass-net", "net-height", [0, -0.45, 0], "mass", "net-height", kind="ellipsoid", radii=[0.003, mark / 2, mark]))

    def shape(i, bone, of, reg, material, tone, role="body", **more):
        return {"id": i, "bone": bone, "role": role, "filled": True, "tone": tone, "region": reg, "material": material, "kind": "body", "of": of, **more}

    def stroke(i, bone, points, reg, material, pen):
        return {"id": i, "bone": bone, "role": "detail" if scale == 50 else "body", "filled": False, "tone": 0.2, "region": reg, "material": material, "kind": "poly", "points": points, "closed": False, "penMm": pen}

    band_pen = {50: {}, 100: {"penMm": 0.2}, 200: {"penMm": 0.2}, 500: {"penMm": 0.2}}[scale]
    part = {
        "mesh": [shape(name, "net-height", [name], "net-mesh", "mesh-cord", 0.88, role="glazing") for name, *_ in rings],
        "mesh-edge": [shape(name, "net-height", [name], "net-mesh", "mesh-cord", 0.88, role="glazing", penMm=0.2) for name, *_ in rings],
        "bands": [shape("band-bottom", "net-height", ["band-bottom"], "net-bands", "canvas-polyester", TONE["band"], **band_pen), shape("band-top", "net-height", ["band-top"], "net-bands", "canvas-polyester", TONE["band"], **band_pen)],
    }
    grid = []
    step = {50: 1, 100: 1, 200: 2, 500: 0}[scale]
    if step:
        top, bottom = MEN + MESH_TOP, MEN + MESH_BOTTOM
        for k in range(-47, 48, step):
            grid.append(f"M {round(0.1 * k, 2)} {round(bottom, 3)} L {round(0.1 * k, 2)} {round(top, 3)}")
        for k in range(step, 9, step):
            grid.append(f"M {-NET_HALF} {round(top - 0.1 * k, 3)} L {NET_HALF} {round(top - 0.1 * k, 3)}")
    grid_shape = [{"id": "mesh-grid", "bone": "net-height", "role": "texture", "filled": False, "tone": 0.15, "region": "net-mesh", "material": "mesh-cord", "kind": "path", "d": " ".join(grid)}] if step else []
    line_pen = {50: 0.13, 100: 0.13, 200: 0.13, 500: 0.13}[scale]
    cable_y, rope_y = MEN + CABLE_Y, MEN + ROPE_Y

    def side_parts(side, sign, view):
        bone = f"post-{side}"
        post = [shape(bone, bone, [bone], "post-steel", "steel-coated", TONE["steel"]), shape(f"padding-{side}", bone, [f"padding-{side}"], "post-padding", "padding-foam", TONE["padding"])]
        collar = [shape(f"collar-{side}", "net-height", [f"collar-{side}"], "post-steel", "steel-coated", 0.6)] if fine else []
        band_side = [shape(f"band-side-{side}", "net-height", [f"band-side-{side}"], "net-bands", "canvas-polyester", TONE["band"], **band_pen)]
        dowel = [shape(f"dowel-{side}", "net-height", [f"dowel-{side}"], "net-bands", "grp-white", TONE["white"])] if fine else []
        if scale == 50:
            antenna = [shape(f"antenna-{side}-{colour}", f"antenna-{side}", stripes[(side, colour)], "antennas", f"grp-{colour}", TONE[colour]) for colour in ("white", "red")]
        elif view == "elevation":
            antenna = [stroke(f"antenna-{side}", f"antenna-{side}", [[0, 0], [ANTENNA_L, 0]], "antennas", "grp-red", line_pen)]
        elif view == "front":
            antenna = [stroke(f"antenna-{side}", f"antenna-{side}", [[sign * ANTENNA_Z, MEN - NET_DEEP], [sign * ANTENNA_Z, MEN - NET_DEEP + ANTENNA_L]], "antennas", "grp-red", line_pen)]
        else:
            antenna = []
        lines = []
        if view == "front":
            lines = [stroke("cable", "net-height", [[-(POST_Z - POST_R), cable_y], [POST_Z - POST_R, cable_y]], "post-steel", "steel-cable", line_pen), stroke("rope", "net-height", [[-rope_reach, rope_y], [rope_reach, rope_y]], "net-bands", "canvas-polyester", line_pen)] if side == "left" else []
        elif view == "plan":
            lines = [stroke("cable", "net-height", [[0, -(POST_Z - POST_R)], [0, POST_Z - POST_R]], "post-steel", "steel-cable", line_pen)] if side == "left" else []
        return post, collar, band_side, dowel, antenna, lines

    views = {}
    for view in ("elevation", "front", "plan"):
        lp, lc, lb, ld, la, ll = side_parts("left", 1, view)
        rp, rc, rb, rd, ra, rl = side_parts("right", -1, view)
        if view == "elevation":
            order = lp + lc + la + ld + lb + part["mesh-edge"] + part["bands"] + rb + rd + ra + rp + rc
        elif view == "front":
            order = part["mesh"] + grid_shape + ll + rl + part["bands"] + lb + rb + ld + rd + lp + rp + lc + rc + la + ra
        else:
            order = [lp[1], rp[1]] + [part["bands"][0]] + part["mesh-edge"] + lb + rb + ld + rd + [part["bands"][1]] + ll + rl + lc + rc + [lp[0], rp[0]] + la + ra
        views[view] = [{**s, "z": round(1 + 0.1 * n, 1)} for n, s in enumerate(order)]
        views[view] = [{k: s[k] for k in ("id", "bone", "role", "z", "filled", "tone", "region", "material", "kind") if k in s} | {k: v for k, v in s.items() if k not in ("id", "bone", "role", "z", "filled", "tone", "region", "material", "kind")} for s in views[view]]
    return body, thermal, structure, views


def build():
    volumes, representations = {}, {}
    pens = {50: {"body": 0.25, "detail": 0.13, "texture": 0.13, "glazing": 0.13, "ground": 0.35}, 100: {"body": 0.18, "detail": None, "texture": 0.1, "glazing": 0.1, "ground": 0.25}, 200: {"body": 0.13, "detail": None, "texture": 0.1, "glazing": 0.1, "ground": 0.18}, 500: {"body": 0.1, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.13}}
    for scale in SCALES:
        body, thermal, structure, views = build_scale(scale)
        volumes[str(scale)] = {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": TEXT["volumeDecisions"][scale]}
        low, high = BANDS[scale]
        hatches = []
        representations[str(scale)] = {"status": "authored", "denominator": scale, "validRange": {"minDenominator": low, "maxDenominator": high}, "pens": pens[scale], "hatches": hatches, "geometry": views, "decisions": TEXT["decisions"][scale]}

    region_ids = ["post-steel", "post-padding", "net-bands", "net-mesh", "antennas"]
    binding = lambda: {"regions": {i: {"exposedFraction": 1, "sunlitFraction": 0} for i in region_ids}, "emitters": {}}
    contacts = ["socket-left", "socket-right"]
    cable, rope = 2500, 500

    def tension(height, cable_n=cable, rope_n=rope):
        loads = []
        for side, sign in (("left", 1), ("right", -1)):
            loads.append({"id": f"cable-pull-{side}", "kind": "equipment", "title": TEXT["cablePull"][side], "bone": f"post-{side}", "x": round(height + CABLE_Y, 3), "y": 0, "fxN": 0, "fyN": 0, "fzN": -sign * cable_n, "source": "authored-estimate", "reference": "en-1271-2014"})
            loads.append({"id": f"rope-pull-{side}", "kind": "equipment", "title": TEXT["ropePull"][side], "bone": f"post-{side}", "x": round(height + ROPE_Y, 3), "y": 0, "fxN": 0, "fyN": 0, "fzN": -sign * rope_n, "source": "authored-estimate", "reference": "en-1271-2014"})
        return loads

    def bulge(depth):
        return {"pocket": {"dx": depth}}

    ball_force = round(0.27 * (20 + 2) / 0.08, 1)
    wind_force = 62.0
    poses = [
        {"id": "men-2-43", "title": T("Men's height 2.43 m", "Männerhöhe 2,43 m"), "description": TEXT["men"], "bones": {}, "ground": "authored", "contacts": contacts, "thermal": binding(), "loads": tension(MEN)},
        {"id": "women-2-24", "title": T("Women's height 2.24 m", "Frauenhöhe 2,24 m"), "description": TEXT["women"], "bones": {"net-height": {"dy": round(WOMEN - MEN, 3)}}, "ground": "authored", "contacts": contacts, "thermal": binding(), "loads": tension(WOMEN)},
        {"id": "ball-in-net", "title": T("Ball in the net", "Ball im Netz"), "description": TEXT["ballInNet"], "bones": bulge(BULGE), "ground": "authored", "contacts": contacts, "thermal": binding(), "loads": tension(MEN, cable + 300, rope + 150) + [{"id": "ball-push", "kind": "live", "title": TEXT["ballPush"], "anchor": "mesh-centre", "fxN": ball_force, "fyN": 0, "source": "authored-estimate", "reference": "fivb-volleyball-rules-2025"}]},
        {"id": "wind-bellied", "title": T("Bellied by a draught", "Vom Luftzug gebläht"), "description": TEXT["wind"], "bones": {**bulge(0.05), "antenna-left": {"angleDeg": -1.0}, "antenna-right": {"angleDeg": -1.0}}, "ground": "authored", "contacts": contacts, "thermal": binding(), "loads": tension(MEN) + [{"id": "wind-push", "kind": "wind", "title": TEXT["windPush"], "anchor": "mesh-centre", "fxN": wind_force, "fyN": 0, "source": "authored-estimate", "reference": "en-1991-1-4-2010"}]},
        {"id": "net-recoil", "key": True, "title": T("Recoil past the plane", "Rückschwung über die Ebene"), "description": TEXT["recoil"], "bones": bulge(-0.05), "ground": "authored", "contacts": contacts, "thermal": binding(), "loads": tension(MEN)},
    ]
    span = lambda end: [{"anchor": a, "fromS": 0, "toS": end} for a in contacts]
    clips = [
        {
            "id": "ball-into-net",
            "title": T("Ball into the net", "Ball ins Netz"),
            "description": TEXT["clipBall"],
            "durationS": 1.2,
            "fps": 60,
            "loop": False,
            "rootMotion": "none",
            "keys": [
                {"t": 0, "pose": "men-2-43", "ease": "linear"},
                {"t": 0.05, "pose": "men-2-43", "ease": "out"},
                {"t": 0.13, "pose": "ball-in-net", "ease": "smooth"},
                {"t": 0.3, "pose": "net-recoil", "ease": "smooth"},
                {"t": 0.46, "pose": "men-2-43", "ease": "smooth", "bones": bulge(0.022)},
                {"t": 0.62, "pose": "men-2-43", "ease": "smooth", "bones": bulge(-0.009)},
                {"t": 0.8, "pose": "men-2-43", "ease": "smooth"},
                {"t": 1.2, "pose": "men-2-43", "ease": "linear"},
            ],
            "contacts": span(1.2),
            "phases": [
                {"id": "taut", "fromS": 0, "toS": 0.05, "title": T("Taut net", "Gespanntes Netz")},
                {"id": "pocket", "fromS": 0.05, "toS": 0.13, "title": T("The mesh pockets the ball", "Die Maschen fangen den Ball")},
                {"id": "recoil", "fromS": 0.13, "toS": 0.8, "title": T("Recoil and ringing out", "Rückschwung und Ausschwingen")},
                {"id": "still", "fromS": 0.8, "toS": 1.2, "title": T("Still again", "Wieder ruhig")},
            ],
            "events": [{"t": 0.05, "kind": "load-on", "title": T("Ball meets the mesh", "Ball trifft die Maschen"), "target": "ball-push"}, {"t": 0.13, "kind": "load-off", "title": T("Ball drops out of the pocket", "Ball fällt aus der Tasche"), "target": "ball-push"}, {"t": 0.3, "kind": "motion", "title": T("Mesh swings past the net plane", "Maschen schwingen über die Netzebene")}],
            "tracks": [{"target": "load:ball-push", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 0.05, "v": 0}, {"t": 0.09, "v": 1.571}, {"t": 0.13, "v": 0}, {"t": 1.2, "v": 0}]}],
        },
        {
            "id": "wind-ripple",
            "title": T("Ripple in a draught", "Kräuseln im Luftzug"),
            "description": TEXT["clipWind"],
            "durationS": 2.4,
            "fps": 30,
            "loop": True,
            "rootMotion": "none",
            "keys": [
                {"t": 0, "pose": "wind-bellied", "ease": "smooth"},
                {"t": 0.6, "pose": "wind-bellied", "ease": "smooth", "bones": {**bulge(0.075), "antenna-left": {"angleDeg": -1.6}, "antenna-right": {"angleDeg": -0.7}}},
                {"t": 1.2, "pose": "wind-bellied", "ease": "smooth", "bones": {**bulge(0.04), "antenna-left": {"angleDeg": -0.8}, "antenna-right": {"angleDeg": -1.5}}},
                {"t": 1.8, "pose": "wind-bellied", "ease": "smooth", "bones": {**bulge(0.02), "antenna-left": {"angleDeg": -0.4}, "antenna-right": {"angleDeg": -0.6}}},
            ],
            "contacts": span(2.4),
            "phases": [{"id": "gust", "fromS": 0, "toS": 1.2, "title": T("Gust fills the mesh", "Bö füllt die Maschen")}, {"id": "lull", "fromS": 1.2, "toS": 2.4, "title": T("Lull, the mesh falls back", "Flaute, die Maschen fallen zurück")}],
            "events": [{"t": 0.6, "kind": "motion", "title": T("Deepest belly", "Tiefster Bauch")}],
            "tracks": [{"target": "load:wind-push", "ease": "smooth", "keys": [{"t": 0, "v": 1}, {"t": 0.6, "v": 1.5}, {"t": 1.2, "v": 0.8}, {"t": 1.8, "v": 0.4}, {"t": 2.4, "v": 1}]}],
        },
        {
            "id": "lower-to-women",
            "title": T("Lowering from 2.43 m to 2.24 m", "Absenken von 2,43 m auf 2,24 m"),
            "description": TEXT["clipLower"],
            "durationS": 8,
            "fps": 30,
            "loop": False,
            "rootMotion": "none",
            "keys": [{"t": 0, "pose": "men-2-43", "ease": "linear"}, {"t": 1.5, "pose": "men-2-43", "ease": "smooth"}, {"t": 6.5, "pose": "women-2-24", "ease": "linear"}, {"t": 8, "pose": "women-2-24", "ease": "linear"}],
            "contacts": span(8),
            "phases": [{"id": "release", "fromS": 0, "toS": 1.5, "title": T("Collars released", "Klemmen gelöst")}, {"id": "slide", "fromS": 1.5, "toS": 6.5, "title": T("Collars slide down the posts", "Klemmen gleiten an den Pfosten hinab")}, {"id": "clamp", "fromS": 6.5, "toS": 8, "title": T("Clamped and measured", "Geklemmt und gemessen")}],
            "events": [{"t": 6.5, "kind": "motion", "title": T("Net top at 2.24 m", "Netzoberkante auf 2,24 m")}],
            "tracks": [],
        },
    ]

    title = lambda en, de: T(en, de)
    post_mass = {"kg": 37.0, "comX": 1.2557, "comY": 0, "distribution": "point", "source": "literature", "reference": "en-10219-2-2019"}
    post_section = {"areaM2": 0.0017169, "secondMomentM4": 2.569e-06, "extremeFibreM": POST_R, "material": "steel-coated", "title": T("Circular hollow section 114.3 x 5.0 mm, S235 (EN 10219-2)", "Rundrohr 114,3 x 5,0 mm, S235 (EN 10219-2)")}
    antenna_mass = {"kg": 0.27, "comX": 0.9, "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "fivb-volleyball-rules-2025"}
    antenna_section = {"areaM2": 7.854e-05, "secondMomentM4": 4.909e-10, "extremeFibreM": ANTENNA_R, "material": "grp-red", "title": T("Solid fibreglass rod 10 mm", "Glasfaser-Vollstab 10 mm")}
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor with the two floor sockets", "Hallenboden mit den zwei Bodenhülsen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.05, "joint": {"type": "fixed"}},
        {"id": "post-left", "parent": "floor", "title": T("Left post with its padding (z = +5.5 m)", "Linker Pfosten mit Polster (z = +5,5 m)"), "x": 0, "y": 0, "z": POST_Z, "angleDeg": 90, "lengthM": POST_H, "joint": {"type": "revolute", "minDeg": -2, "maxDeg": 2}, "mass": post_mass, "section": post_section},
        {"id": "post-right", "parent": "floor", "title": T("Right post with its padding (z = -5.5 m)", "Rechter Pfosten mit Polster (z = -5,5 m)"), "x": 0, "y": 0, "z": -POST_Z, "angleDeg": 90, "lengthM": POST_H, "joint": {"type": "revolute", "minDeg": -2, "maxDeg": 2}, "mass": post_mass, "section": post_section},
        {"id": "net-height", "parent": "floor", "title": T("Net height: origin at the middle of the net top, 2.43 m at rest", "Netzhöhe: Ursprung in der Mitte der Netzoberkante, in Ruhe 2,43 m"), "x": 0, "y": MEN, "angleDeg": 0, "lengthM": 0.003, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.43, "maxM": 0.02}, "mass": {"kg": 4.75, "comX": 0, "comY": -0.45, "distribution": "point", "source": "authored-estimate", "reference": "en-1271-2014"}},
        {"id": "pocket", "parent": "net-height", "title": T("Pocket of the mesh: the middle of the mesh pushed across the net plane", "Tasche der Maschen: die Maschenmitte quer zur Netzebene gedrückt"), "x": 0, "y": POCKET_Y, "angleDeg": 0, "lengthM": 0.003, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.1, "maxM": 0.3}},
        {"id": "antenna-left", "parent": "net-height", "title": T("Left antenna on the outer edge of the left side band", "Linke Antenne an der Außenkante des linken Seitenbands"), "x": 0, "y": -NET_DEEP, "z": ANTENNA_Z, "angleDeg": 90, "lengthM": ANTENNA_L, "joint": {"type": "revolute", "minDeg": -15, "maxDeg": 15}, "mass": antenna_mass, "section": antenna_section},
        {"id": "antenna-right", "parent": "net-height", "title": T("Right antenna on the outer edge of the right side band", "Rechte Antenne an der Außenkante des rechten Seitenbands"), "x": 0, "y": -NET_DEEP, "z": -ANTENNA_Z, "angleDeg": 90, "lengthM": ANTENNA_L, "joint": {"type": "revolute", "minDeg": -15, "maxDeg": 15}, "mass": antenna_mass, "section": antenna_section},
    ]
    at = lambda i, bone, x, y, z, kind, en, de, **more: {"id": i, "bone": bone, "x": x, "y": y, **({"z": z} if z else {}), "kind": kind, "title": T(en, de), **more}
    anchors = [
        at("socket-left", "post-left", 0, 0, 0, "support", "Left post clamped in its floor socket", "Linker Pfosten in seiner Bodenhülse eingespannt", support="fixed", footprintLengthM=0.114, footprintWidthM=0.114),
        at("socket-right", "post-right", 0, 0, 0, "support", "Right post clamped in its floor socket", "Rechter Pfosten in seiner Bodenhülse eingespannt", support="fixed", footprintLengthM=0.114, footprintWidthM=0.114),
        at("net-top-centre", "net-height", 0, 0, 0, "attachment", "Middle of the net top (the measured net height)", "Mitte der Netzoberkante (die gemessene Netzhöhe)"),
        at("net-bottom-centre", "net-height", 0, -NET_DEEP, 0, "attachment", "Middle of the bottom band", "Mitte des unteren Bands"),
        at("top-band-left-end", "net-height", 0, 0, NET_HALF, "attachment", "Left end of the top band", "Linkes Ende des oberen Bands"),
        at("top-band-right-end", "net-height", 0, 0, -NET_HALF, "attachment", "Right end of the top band", "Rechtes Ende des oberen Bands"),
        at("sideline-left-top", "net-height", 0, 0, 4.5, "attachment", "Net top above the left sideline (outer edge of the side band)", "Netzoberkante über der linken Seitenlinie (Außenkante des Seitenbands)"),
        at("sideline-right-top", "net-height", 0, 0, -4.5, "attachment", "Net top above the right sideline (outer edge of the side band)", "Netzoberkante über der rechten Seitenlinie (Außenkante des Seitenbands)"),
        at("antenna-left-top", "antenna-left", ANTENNA_L, 0, 0, "attachment", "Top of the left antenna, 0.80 m above the net", "Spitze der linken Antenne, 0,80 m über dem Netz"),
        at("antenna-right-top", "antenna-right", ANTENNA_L, 0, 0, "attachment", "Top of the right antenna, 0.80 m above the net", "Spitze der rechten Antenne, 0,80 m über dem Netz"),
        at("post-left-top", "post-left", POST_H, 0, 0, "attachment", "Top of the left post", "Kopf des linken Pfostens"),
        at("post-right-top", "post-right", POST_H, 0, 0, "attachment", "Top of the right post", "Kopf des rechten Pfostens"),
        at("mesh-centre", "pocket", 0, 0, 0, "load", "Middle of the mesh, where the ball pockets", "Mitte der Maschen, wo der Ball einschlägt"),
    ]
    layer = lambda i, en, de, kind, material, thick, k, rho, c, source="literature", ref="incropera-2018": {"id": i, "title": T(en, de), "kind": kind, "material": material, "thicknessM": thick, "resistanceM2KW": round(thick / k, 6), "heatCapacityJM2K": round(thick * rho * c), "source": source, "reference": ref}
    reg = lambda i, en, de, material, area, length, geometry, layers, **more: {"id": i, "title": T(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.5, "layers": [layers], "heatCapacityJM2K": layers["heatCapacityJM2K"], "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": "en-1271-2014", **more}
    regions = [
        reg("post-steel", "Bare coated steel of the posts above the padding, the two collars and the steel cable", "Blanker beschichteter Stahl der Pfosten über dem Polster, die zwei Klemmen und das Stahlseil", "steel-coated", AREAS["post-steel"], 0.1143, "cylinder", layer("tube-wall", "Tube wall 5 mm under the powder coat", "Rohrwand 5 mm unter der Pulverbeschichtung", "metal", "steel-coated", 0.005, 50, 7850, 460)),
        reg("post-padding", "Post padding, blue PVC over foam", "Pfostenpolster, blaues PVC über Schaum", "padding-foam", AREAS["post-padding"], 0.17, "cylinder", layer("foam", "Polyethylene foam 28 mm in its PVC cover", "Polyethylenschaum 28 mm in seiner PVC-Hülle", "insulation", "padding-foam", 0.028, 0.04, 45, 2100, "authored-estimate")),
        reg("net-bands", "White bands, bottom rope and end dowels of the net", "Weiße Bänder, unteres Seil und Endstäbe des Netzes", "canvas-polyester", AREAS["net-bands"], 0.07, "vertical-plate", layer("canvas", "Two-fold polyester canvas 2 mm", "Doppelt gelegtes Polyestergewebe 2 mm", "polymer", "canvas-polyester", 0.002, 0.15, 700, 1300, "authored-estimate")),
        reg("net-mesh", "Black mesh cords (cord surface)", "Schwarze Maschenschnüre (Schnuroberfläche)", "mesh-cord", AREAS["net-mesh"], 0.003, "cylinder", layer("cord", "Knotless polypropylene cord 3 mm", "Knotenlose Polypropylenschnur 3 mm", "polymer", "mesh-cord", 0.003, 0.2, 910, 1900, "authored-estimate"), areaBasis="exchange"),
        reg("antennas", "Fibreglass antennas, red and white", "Glasfaser-Antennen, rot und weiß", "grp-red", AREAS["antennas"], 0.01, "cylinder", layer("rod", "Fibreglass rod 10 mm", "Glasfaserstab 10 mm", "polymer", "grp-red", 0.005, 0.35, 1900, 1000, "authored-estimate")),
    ]
    materials = [
        {"id": "steel-coated", "title": T("Galvanised S235 steel, powder-coated light grey", "Verzinkter Stahl S235, hellgrau pulverbeschichtet"), "emissivity": 0.9, "solarAbsorptivity": 0.4, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "literature", "reference": "en-10219-2-2019"},
        {"id": "steel-cable", "title": T("Galvanised steel wire rope 5 mm", "Verzinktes Stahldrahtseil 5 mm"), "emissivity": 0.3, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 100000000000, "strengthPa": 1770000000, "source": "literature", "reference": "incropera-2018"},
        {"id": "padding-foam", "title": T("Polyethylene foam padding in a blue PVC cover", "Polyethylenschaum-Polster in blauer PVC-Hülle"), "emissivity": 0.92, "solarAbsorptivity": 0.75, "densityKgM3": 45, "conductivityWmK": 0.04, "specificHeatJKgK": 2100, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "canvas-polyester", "title": T("White polyester canvas and rope", "Weißes Polyestergewebe und -seil"), "emissivity": 0.9, "solarAbsorptivity": 0.3, "densityKgM3": 700, "conductivityWmK": 0.15, "specificHeatJKgK": 1300, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "mesh-cord", "title": T("Black knotless polypropylene mesh cord 3 mm", "Schwarze knotenlose Polypropylen-Maschenschnur 3 mm"), "emissivity": 0.93, "solarAbsorptivity": 0.92, "densityKgM3": 910, "conductivityWmK": 0.2, "specificHeatJKgK": 1900, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "grp-red", "title": T("Fibreglass, red stripes", "Glasfaser, rote Streifen"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 1900, "conductivityWmK": 0.35, "specificHeatJKgK": 1000, "elasticModulusPa": 40000000000, "strengthPa": 600000000, "source": "authored-estimate", "reference": "incropera-2018"},
        {"id": "grp-white", "title": T("Fibreglass, white stripes and end dowels", "Glasfaser, weiße Streifen und Endstäbe"), "emissivity": 0.9, "solarAbsorptivity": 0.25, "densityKgM3": 1900, "conductivityWmK": 0.35, "specificHeatJKgK": 1000, "elasticModulusPa": 40000000000, "strengthPa": 600000000, "source": "authored-estimate", "reference": "incropera-2018"},
    ]
    asset = {
        "id": "volleyball-net-system",
        "category": "objects",
        "title": T("Volleyball Net System", "Volleyball-Netzanlage"),
        "summary": TEXT["summary"],
        "tags": TEXT["tags"],
        "provenance": {"author": "Semio staffage content (volleyball teaching site, Fable 5.2)", "method": "handcrafted", "created": "2026-11-30", "references": TEXT["references"], "notes": TEXT["notes"]},
        "dimensions": {"heightM": round(MEN + 0.8, 3), "widthM": 2 * PAD_R, "depthM": round(2 * (POST_Z + PAD_R), 3), "massKg": 79.29},
        "materials": materials,
        "rig": {"kind": "structural", "root": "floor", "bones": bones},
        "anchors": anchors,
        "representations": representations,
        "symbols": [],
        "poses": poses,
        "clips": clips,
        "thermal": {"environment": {"airTempC": 22, "meanRadiantTempC": 22, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325}, "referenceEnvironment": "office-neutral", "passengers": [], "operating": [], "regions": regions, "emitters": [], "assumptions": TEXT["thermalAssumptions"]},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": TEXT["structureAssumptions"], "clinical": False},
        "volumes": volumes,
        "presentation": {"defaultPose": "men-2-43", "defaultClip": "ball-into-net", "defaultScale": 100},
        "exports": EXPORTS,
        "completion": "authored",
    }
    path = write_asset(asset)
    os.makedirs(f"{HERE}/rows", exist_ok=True)
    with open(f"{HERE}/rows/{asset['id']}.json", "w", encoding="utf-8") as out:
        json.dump(R(manifest_row(asset, 0, ["thermal", "structural"], TEXT["distinction"])), out, ensure_ascii=False)
    print(path, {s: len(volumes[str(s)]["body"]) for s in SCALES})


AREAS = {"post-steel": 0.66, "post-padding": 2.1, "net-bands": 2.6, "net-mesh": 1.572, "antennas": 0.113, "lines": 0.022}

if __name__ == "__main__":
    build()
