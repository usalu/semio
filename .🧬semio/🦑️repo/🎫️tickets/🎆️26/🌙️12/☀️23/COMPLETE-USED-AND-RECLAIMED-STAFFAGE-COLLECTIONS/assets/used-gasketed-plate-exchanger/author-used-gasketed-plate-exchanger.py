"""♨️ Authoritative generator of the staffage asset `used-gasketed-plate-exchanger`.

A used gasketed plate heat exchanger of 250 kW: a painted carbon-steel frame plate 480 x 1000 x 30 mm with four blanked
DN 65 ports, forty stainless herringbone plates hanging from a carrying bar, a pressure plate, six M24 tie bolts that stand
far out behind the short pack, a guide bar and a support column. Stored on two squared bearers, opened for cleaning,
lifted on two slings, reinstalled with a hot primary and a warm secondary side.
Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-gasketed-plate-exchanger"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))

BEAR = 0.10
BEAR_LEN = 0.48
LENGTH, WIDTH, UNIT_H = 0.90, 0.48, 1.00
HW = WIDTH / 2
COL_X1, COL_HW = 0.04, 0.03
BAR_X0, BAR_X1 = 0.04, 0.842
CARRY_V0, CARRY_HW = 0.94, 0.02
GUIDE_V0, GUIDE_V1, GUIDE_HW = 0.03, 0.07, 0.015
FP_X0, FP_X1 = 0.842, 0.872
BLANK_X1, HEAD_X1 = 0.890, 0.900
PORT_R, PORT_W, PORT_V = 0.0925, 0.135, (0.14, 0.86)
BOLT_CIRCLE_R, FLANGE_HEAD_R = 0.0725, 0.013
PLATE_V0, PLATE_V1, PLATE_HW = 0.07, 0.94, 0.20
PITCH, PLATES = 0.003, (13, 13, 14)
PACK_X0 = 0.722
REAR_X1 = PACK_X0 + PLATES[0] * PITCH
MID_X1 = REAR_X1 + PLATES[1] * PITCH
PP_X0, PP_T = 0.697, 0.025
NUT_X0, NUT_R = 0.675, 0.02
TIE_R, TIE_X0, TIE_W, TIE_V = 0.012, 0.09, 0.22, (0.20, 0.50, 0.80)
TIE_HEAD_X1, TIE_HEAD_R = 0.887, 0.02
FOOT_T = 0.012
OPEN_PP, OPEN_MID = -0.55, -0.27
LIFT_DY, SITE_DX = 0.40, 1.20
RHO_STEEL, RHO_SPRUCE = 7850.0, 450.0
PLATE_KG, GASKET_KG = 1.60, 0.20
WATER_L = 34.0
G = 9.81


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def dez(x):
    """🇩🇪 A number with a decimal comma."""
    return str(x).replace(".", ",")


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


BONE_AT = {"bearer-rear": (0.0, 0.0), "bearer-front": (0.80, 0.0), "frame": (0.0, BEAR), "pack-front": (MID_X1, BEAR), "pack-mid": (REAR_X1, BEAR), "pack-rear": (PACK_X0, BEAR), "pressure-plate": (PP_X0, BEAR)}


def box(id_, bone, material, tone, region, x0, x1, v0, v1, w0, w1, part="member", **kw):
    """📦 A box part in exchanger coordinates: x ahead from the column face, v up from the feet, w to the left."""
    return {"id": id_, "shape": "box", "bone": bone, "material": material, "tone": tone, "region": region, "x": (x0, x1), "v": (v0, v1), "w": (w0, w1), "part": part, "extra": kw}


def rod(id_, bone, material, tone, region, x0, x1, cv, cw, radius, part="joint", **kw):
    """🥫 A turned part with its axis along x in exchanger coordinates."""
    return {"id": id_, "shape": "rod", "bone": bone, "material": material, "tone": tone, "region": region, "x": (x0, x1), "v": (cv - radius, cv + radius), "w": (cw - radius, cw + radius), "c": (cv, cw), "radius": radius, "part": part, "extra": kw}


def plate_ring(facets, v0, v1, round_bottom, round_top):
    """🔷 The outline (v, w) of a plate bundle between two heights: 40 mm corners with `facets` flats each, square where it is cut."""
    radius, hw, out = 0.04, PLATE_HW, []
    corners = [((v0, -hw), (-1, 0), (0, 1), round_bottom), ((v0, hw), (0, 1), (1, 0), round_bottom), ((v1, hw), (1, 0), (0, -1), round_top), ((v1, -hw), (0, -1), (-1, 0), round_top)]
    for (pv, pw), (iv, iw), (ov, ow), rounded in corners:
        if not rounded or facets == 0:
            out.append((pv, pw))
            continue
        cv, cw = pv - iv * radius + ov * radius, pw - iw * radius + ow * radius
        for k in range(facets + 1):
            a = math.pi / 2 * k / facets
            out.append((cv + iv * radius * math.sin(a) - ov * radius * math.cos(a), cw + iw * radius * math.sin(a) - ow * radius * math.cos(a)))
    return [(r6(v), r6(w)) for v, w in out]


def plate(id_, bone, x0, x1, facets, v0=PLATE_V0, v1=PLATE_V1, part="member"):
    """🍽️ A bundle of plates: the plate outline pushed along x."""
    return {"id": id_, "shape": "plate", "bone": bone, "material": "stainless-plates", "tone": 0.8, "region": "pack", "x": (x0, x1), "v": (v0, v1), "w": (-PLATE_HW, PLATE_HW), "facets": facets, "ring": plate_ring(facets, v0, v1, v0 == PLATE_V0, v1 == PLATE_V1), "part": part, "extra": {}}


def bearers():
    """🪵 The two squared bearers across the exchanger, the same timber at every scale (100 mm is above every feature)."""
    return [box("bearer-rear-timber", "bearer-rear", "spruce-weathered", 0.55, "bearers", 0.0, 0.10, -BEAR, 0.0, -BEAR_LEN / 2, BEAR_LEN / 2), box("bearer-front-timber", "bearer-front", "spruce-weathered", 0.55, "bearers", 0.80, 0.90, -BEAR, 0.0, -BEAR_LEN / 2, BEAR_LEN / 2)]


PORTS = [("primary-in", PORT_V[1], PORT_W), ("primary-out", PORT_V[0], PORT_W), ("secondary-in", PORT_V[0], -PORT_W), ("secondary-out", PORT_V[1], -PORT_W)]
TIES = [(f"{side}{k}", v, sign * TIE_W) for side, sign in (("l", 1), ("r", -1)) for k, v in enumerate(TIE_V, 1)]


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: every part of the frame down to the bolt heads of the blank flanges and the 12 mm feet."""
    out = bearers()
    out.append(box("column", "frame", "painted-steel", 0.35, "frame-bars", 0.0, COL_X1, FOOT_T, UNIT_H, -COL_HW, COL_HW))
    out.append(box("column-foot", "frame", "painted-steel", 0.3, "frame-bars", 0.0, 0.10, 0.0, FOOT_T, -0.08, 0.08, part="joint"))
    out.append(box("carrying-bar", "frame", "painted-steel", 0.35, "frame-bars", BAR_X0, BAR_X1, CARRY_V0, UNIT_H, -CARRY_HW, CARRY_HW))
    out.append(box("guide-bar", "frame", "painted-steel", 0.35, "frame-bars", BAR_X0, BAR_X1, GUIDE_V0, GUIDE_V1, -GUIDE_HW, GUIDE_HW))
    for name, sign in (("l", 1), ("r", -1)):
        out.append(box(f"frame-foot-{name}", "frame", "painted-steel", 0.3, "frame-bars", 0.792, FP_X0, 0.0, FOOT_T, sign * 0.20 - 0.04, sign * 0.20 + 0.04, part="joint"))
    for name, v, w in TIES:
        out.append(rod(f"tie-bolt-{name}", "frame", "zinc-plated-steel", 0.6, "frame-bars", TIE_X0, FP_X0, v, w, TIE_R, part="member"))
        out.append(rod(f"tie-head-{name}", "frame", "zinc-plated-steel", 0.65, "frame-bars", FP_X1, TIE_HEAD_X1, v, w, TIE_HEAD_R))
        out.append(rod(f"tie-nut-{name}", "pressure-plate", "zinc-plated-steel", 0.65, "frame-bars", NUT_X0, PP_X0, v, w, NUT_R))
    out.append(box("pressure-plate", "pressure-plate", "painted-steel", 0.4, "pressure-plate", PP_X0, PP_X0 + PP_T, PLATE_V0, PLATE_V1, -HW, HW))
    for bone, x0, x1 in (("pack-rear", PACK_X0, REAR_X1), ("pack-mid", REAR_X1, MID_X1), ("pack-front", MID_X1, FP_X0)):
        out.append(plate(bone, bone, x0, x1, 3))
        for name, sign in (("l", 1), ("r", -1)):
            out.append(box(f"{bone}-hanger-{name}", bone, "stainless-plates", 0.75, "hanger", x0, x1, CARRY_V0, 0.975, sign * 0.0325 - 0.0125, sign * 0.0325 + 0.0125, part="joint"))
    out.append(box("frame-plate", "frame", "painted-steel", 0.4, "frame-plate", FP_X0, FP_X1, 0.0, UNIT_H, -HW, HW))
    for name, v, w in PORTS:
        out.append(rod(f"blank-{name}", "frame", "primed-steel", 0.5, f"port-{name}", FP_X1, BLANK_X1, v, w, PORT_R))
        for k in range(4):
            a = math.pi / 4 + k * math.pi / 2
            out.append(rod(f"blank-{name}-bolt-{k + 1}", "frame", "zinc-plated-steel", 0.65, f"port-{name}", BLANK_X1, HEAD_X1, v + BOLT_CIRCLE_R * math.sin(a), w + BOLT_CIRCLE_R * math.cos(a), FLANGE_HEAD_R, part="none"))
    return out


def parts_100():
    """🔩 1:100, smallest feature 15 mm: blank and bolt heads are one 28 mm disc, each tie bolt is one rod from its head to its end, the feet are gone."""
    out = bearers()
    out.append(box("column", "frame", "painted-steel", 0.35, "frame-bars", 0.0, 0.04, 0.0, 1.0, -0.03, 0.03))
    out.append(box("carrying-bar", "frame", "painted-steel", 0.35, "frame-bars", 0.04, 0.842, 0.94, 1.0, -0.02, 0.02))
    out.append(box("guide-bar", "frame", "painted-steel", 0.35, "frame-bars", 0.04, 0.842, 0.03, 0.07, -0.015, 0.015))
    for name, v, w in TIES:
        out.append(rod(f"tie-bolt-{name}", "frame", "zinc-plated-steel", 0.6, "frame-bars", 0.09, 0.842, v, w, 0.012, part="member"))
        out.append(rod(f"tie-head-{name}", "frame", "zinc-plated-steel", 0.65, "frame-bars", 0.872, 0.887, v, w, 0.02))
        out.append(rod(f"tie-nut-{name}", "pressure-plate", "zinc-plated-steel", 0.65, "frame-bars", 0.675, 0.697, v, w, 0.02))
    out.append(box("pressure-plate", "pressure-plate", "painted-steel", 0.4, "pressure-plate", 0.697, 0.722, 0.07, 0.94, -0.24, 0.24))
    out.append(plate("pack-rear", "pack-rear", 0.722, 0.761, 1))
    out.append(plate("pack-mid", "pack-mid", 0.761, 0.800, 1))
    out.append(plate("pack-front", "pack-front", 0.800, 0.842, 1))
    out.append(box("frame-plate", "frame", "painted-steel", 0.4, "frame-plate", 0.842, 0.872, 0.0, 1.0, -0.24, 0.24))
    for name, v, w in PORTS:
        out.append(rod(f"blank-{name}", "frame", "primed-steel", 0.5, f"port-{name}", 0.872, 0.900, v, w, 0.0925))
    return out


def parts_200():
    """🔩 1:200, smallest feature 30 mm: pressure plate and blanks thickened to 30 mm, tie bolts as true slender rods without heads and nuts."""
    out = bearers()
    out.append(box("column", "frame", "painted-steel", 0.35, "frame-bars", 0.0, 0.04, 0.0, 1.0, -0.03, 0.03))
    out.append(box("carrying-bar", "frame", "painted-steel", 0.35, "frame-bars", 0.04, 0.842, 0.94, 1.0, -0.02, 0.02))
    out.append(box("guide-bar", "frame", "painted-steel", 0.35, "frame-bars", 0.04, 0.842, 0.03, 0.07, -0.015, 0.015))
    for name, v, w in TIES:
        out.append(rod(f"tie-bolt-{name}", "frame", "zinc-plated-steel", 0.6, "frame-bars", 0.09, 0.842, v, w, 0.012, part="member", slender=True))
    out.append(box("pressure-plate", "pressure-plate", "painted-steel", 0.4, "pressure-plate", 0.692, 0.722, 0.07, 0.94, -0.24, 0.24))
    out.append(box("pack-rear", "pack-rear", "stainless-plates", 0.8, "pack", 0.722, 0.762, 0.07, 0.94, -0.20, 0.20))
    out.append(box("pack-mid", "pack-mid", "stainless-plates", 0.8, "pack", 0.762, 0.802, 0.07, 0.94, -0.20, 0.20))
    out.append(box("pack-front", "pack-front", "stainless-plates", 0.8, "pack", 0.802, 0.842, 0.07, 0.94, -0.20, 0.20))
    out.append(box("frame-plate", "frame", "painted-steel", 0.4, "frame-plate", 0.842, 0.872, 0.0, 1.0, -0.24, 0.24))
    for name, v, w in PORTS:
        out.append(rod(f"blank-{name}", "frame", "primed-steel", 0.5, f"port-{name}", 0.870, 0.900, v, w, 0.075))
    return out


def parts_500():
    """🔩 1:500, smallest feature 75 mm: three slabs of 75 mm (pressure plate, pack, frame plate), four port stubs, a 75 mm bar and a 75 mm column."""
    out = bearers()
    out.append(box("column", "frame", "painted-steel", 0.35, "frame-bars", 0.0, 0.075, 0.0, 1.0, -0.0375, 0.0375))
    out.append(box("carrying-bar", "frame", "painted-steel", 0.35, "frame-bars", 0.075, 0.797, 0.925, 1.0, -0.0375, 0.0375))
    out.append(box("pressure-plate", "pressure-plate", "painted-steel", 0.4, "pressure-plate", 0.647, 0.722, 0.07, 0.925, -0.24, 0.24))
    out.append(box("pack-rear", "pack-rear", "stainless-plates", 0.8, "pack", 0.722, 0.797, 0.07, 0.925, -0.20, 0.20))
    out.append(box("frame-plate", "frame", "painted-steel", 0.4, "frame-plate", 0.797, 0.872, 0.0, 1.0, -0.24, 0.24, members=["pack-front", "pack-mid"]))
    for name, v, w in PORTS:
        out.append(box(f"blank-{name}", "frame", "primed-steel", 0.5, f"port-{name}", 0.825, 0.900, v - 0.0625, v + 0.0625, min(0.0, math.copysign(0.2, w)), max(0.0, math.copysign(0.2, w)), part="joint"))
    return out


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}


def body_solid(p):
    """🧊 The body solid of one part in the rest frame of its bone."""
    bx, by = BONE_AT[p["bone"]]
    oy = by - BEAR
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": "body", "tone": p["tone"]}
    if p["shape"] == "box":
        s.update(kind="box", size=[r6(p["x"][1] - p["x"][0]), r6(p["v"][1] - p["v"][0]), r6(p["w"][1] - p["w"][0])], transform={"translation": [r6((p["x"][0] + p["x"][1]) / 2 - bx), r6((p["v"][0] + p["v"][1]) / 2 - oy), r6((p["w"][0] + p["w"][1]) / 2)]})
    elif p["shape"] == "plate":
        s.update(kind="extrude", profile=[[r6(v - oy), w] for v, w in p["ring"]], plane="yz", **{"from": r6(p["x"][0] - bx), "to": r6(p["x"][1] - bx)})
    else:
        s.update(kind="revolve", profile=[[r6(p["x"][0] - bx), r6(p["radius"])], [r6(p["x"][1] - bx), r6(p["radius"])]], axis=[1, 0, 0], origin=[0, r6(p["c"][0] - oy), r6(p["c"][1])])
    if p["extra"].get("slender"):
        s["slender"] = True
    return s


HALVES = (("upper", 0.505, 0.94), ("lower", 0.07, 0.505))


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: the pack is cut into its hot upper and cooler lower half, every other region reuses its body solid."""
    out = []
    for p in PARTS[scale]:
        if p["region"] != "pack":
            out.append({"id": f"th-{p['id']}", "of": p["id"], "region": "pack-upper" if p["region"] == "hanger" else p["region"]})
            continue
        top = p["v"][1]
        for name, v0, v1 in HALVES:
            v1 = min(v1, top)
            q = dict(p, id=f"th-{p['id']}-{name}", v=(v0, v1), extra={})
            if p["shape"] == "plate":
                q["ring"] = plate_ring(p["facets"], v0, v1, v0 == PLATE_V0, v1 == PLATE_V1)
            out.append(dict(body_solid(q), region=f"pack-{name}"))
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: every load-bearing part as member or joint of its bone."""
    out = []
    for p in PARTS[scale]:
        if p["part"] == "none":
            continue
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["bone"], "part": p["part"]}
        if p["extra"].get("members"):
            s["members"] = p["extra"]["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    s.update(geom)
    if pen is not None:
        s["penMm"] = pen
    return s


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def circ(cx, cy, rad):
    """⚪ An ellipse geometry of equal radii."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rad), "ry": r6(rad)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def region_of(p):
    """🎨 The thermal region a drawn part is painted with (the pack is drawn whole, in its upper half)."""
    return "pack-upper" if p["region"] in ("pack", "hanger") else p["region"]


def drawn_elevation(p):
    """📐 A part in the side elevation, in the frame of its bone: nearer parts (smaller w) lie on top."""
    bx, by = BONE_AT[p["bone"]]
    return shape(p["id"], p["bone"], "body", 2 - p["w"][0], True, p["tone"], rect(p["x"][0] - bx, p["v"][0] + BEAR - by, p["x"][1] - p["x"][0], p["v"][1] - p["v"][0]), region_of(p), p["material"])


def drawn_front(p):
    """🎯 A part in the front elevation in rest coordinates (lateral, height): what lies further ahead lies on top."""
    geom = circ(p["c"][1], p["c"][0] + BEAR, p["radius"]) if p["shape"] == "rod" else poly([(w, v + BEAR) for v, w in p["ring"]], True) if p["shape"] == "plate" else rect(p["w"][0], p["v"][0] + BEAR, p["w"][1] - p["w"][0], p["v"][1] - p["v"][0])
    return shape(p["id"], p["bone"], "body", 1 + p["x"][1], True, p["tone"], geom, region_of(p), p["material"])


def drawn_plan(p):
    """🗺️ A part in the plan in rest coordinates (ahead, lateral): what lies higher lies on top."""
    return shape(p["id"], p["bone"], "body", 1 + p["v"][1], True, p["tone"], rect(p["x"][0], p["w"][0], p["x"][1] - p["x"][0], p["w"][1] - p["w"][0]), region_of(p), p["material"])


def pack_split(scale, view):
    """🌗 The lower half of every drawn pack block as its own cell of the cooler region."""
    out = []
    for p in PARTS[scale]:
        if p["region"] != "pack" or view == "plan":
            continue
        q = dict(p, id=f"{p['id']}-lower", v=(0.07, 0.505))
        if p["shape"] == "plate":
            q["ring"] = plate_ring(p["facets"], 0.07, 0.505, True, False)
        s = drawn_elevation(q) if view == "elevation" else drawn_front(q)
        s["region"] = "pack-lower"
        s["z"] = r6(s["z"] + 0.001)
        out.append(s)
    return out


def edges(bone, x0, x1, count, z, v0=PLATE_V0, v1=PLATE_V1):
    """🧵 Plate edges of a bundle in the side elevation: thin vertical strokes in the frame of the bundle bone."""
    bx, _ = BONE_AT[bone]
    return [shape(f"{bone}-edge-{k}", bone, "texture", z, False, 0.35, poly([(x0 - bx + (x1 - x0) * k / (count + 1), v0), (x0 - bx + (x1 - x0) * k / (count + 1), v1)]), "pack-upper") for k in range(1, count + 1)]


def elevation_50():
    """📐 1:50 side elevation: all parts, the plate edges of the three bundles, the hanger lugs, chipped paint and a scale run."""
    out = [drawn_elevation(p) for p in PARTS[50]] + pack_split(50, "elevation")
    out += edges("pack-rear", PACK_X0, REAR_X1, 4, 3.3) + edges("pack-mid", REAR_X1, MID_X1, 4, 3.3) + edges("pack-front", MID_X1, FP_X0, 5, 3.3)
    out.append(shape("bar-paint-chip-1", "frame", "texture", 3.4, False, 0.75, poly([(0.21, 0.985), (0.26, 0.978), (0.33, 0.984), (0.36, 0.975)]), "frame-bars"))
    out.append(shape("bar-paint-chip-2", "frame", "texture", 3.4, False, 0.75, poly([(0.48, 0.95), (0.53, 0.957), (0.6, 0.951)]), "frame-bars"))
    out.append(shape("roller-track", "frame", "detail", 3.4, False, 0.25, poly([(0.05, 0.94), (0.69, 0.94)]), "frame-bars"))
    out.append(shape("column-rust", "frame", "texture", 3.4, False, 0.2, poly([(0.012, 0.03), (0.018, 0.11), (0.011, 0.2), (0.02, 0.27)]), "frame-bars"))
    out.append(shape("plate-scale-run", "frame", "texture", 3.4, False, 0.85, poly([(0.85, 0.1), (0.856, 0.07), (0.852, 0.035), (0.86, 0.0)]), "frame-plate"))
    out.append(shape("bearer-front-grain", "bearer-front", "texture", 3.4, False, 0.3, poly([(0.015, 0.0), (0.035, 0.03), (0.038, 0.065), (0.02, 0.1)]), "bearers"))
    out.append(shape("bearer-rear-grain", "bearer-rear", "texture", 3.4, False, 0.3, poly([(0.08, 0.0), (0.062, 0.035), (0.066, 0.07), (0.085, 0.1)]), "bearers"))
    return out


def front_50():
    """🎯 1:50 front elevation: frame plate with the four blanks, their bolt heads, the type plate, lime runs below the ports, a chalk number."""
    out = [drawn_front(p) for p in PARTS[50]] + pack_split(50, "front")
    out.append(shape("type-plate", "frame", "detail", 1.875, True, 0.75, rect(-0.06, 0.56, 0.12, 0.08), "frame-plate"))
    out.append(shape("type-plate-rivets", "frame", "texture", 1.876, False, 0.3, poly([(-0.052, 0.632), (0.052, 0.632), (0.052, 0.568), (-0.052, 0.568), (-0.052, 0.632)]), "frame-plate"))
    for name, v, w in PORTS:
        if v < 0.5:
            out.append(shape(f"lime-run-{name}", "frame", "texture", 1.875, False, 0.9, poly([(w - 0.02, 0.146), (w - 0.012, 0.13), (w - 0.018, 0.115), (w - 0.008, 0.1)]), "frame-plate"))
        else:
            out.append(shape(f"rust-run-{name}", "frame", "texture", 1.875, False, 0.2, poly([(w + 0.01, 0.866), (w + 0.016, 0.82), (w + 0.008, 0.77), (w + 0.014, 0.72)]), "frame-plate"))
    out.append(shape("chalk-number", "frame", "texture", 1.875, False, 0.95, poly([(-0.05, 0.42), (-0.02, 0.5), (0.0, 0.42), (0.03, 0.5), (0.05, 0.42)]), "frame-plate"))
    out.append(shape("paint-chip-edge", "frame", "texture", 1.875, False, 0.8, poly([(0.215, 0.11), (0.225, 0.15), (0.212, 0.2), (0.23, 0.24)]), "frame-plate"))
    out.append(shape("bearer-front-rings", "bearer-front", "texture", 1.905, False, 0.3, poly([(-0.2, 0.04), (-0.05, 0.046), (0.1, 0.038), (0.22, 0.044)]), "bearers"))
    return out


def plan_50():
    """🗺️ 1:50 plan: bar over the pack, the tie bolts standing out behind, plate edges of the bundles left and right of the bar."""
    out = [drawn_plan(p) for p in PARTS[50]]
    for bone, x0, x1, count in (("pack-rear", PACK_X0, REAR_X1, 4), ("pack-mid", REAR_X1, MID_X1, 4), ("pack-front", MID_X1, FP_X0, 5)):
        for k in range(1, count + 1):
            x = x0 + (x1 - x0) * k / (count + 1)
            out.append(shape(f"{bone}-edge-l{k}", bone, "texture", 1.95, False, 0.35, poly([(x, 0.03), (x, 0.2)]), "pack-upper"))
            out.append(shape(f"{bone}-edge-r{k}", bone, "texture", 1.95, False, 0.35, poly([(x, -0.2), (x, -0.03)]), "pack-upper"))
    out.append(shape("bar-top-chips", "frame", "texture", 2.05, False, 0.75, poly([(0.3, 0.004), (0.36, -0.006), (0.43, 0.005)]), "frame-bars"))
    return out


def elevation_100():
    """📐 1:100 side elevation: all parts, two plate-edge strokes per bundle, the roller track under the bar."""
    out = [drawn_elevation(p) for p in PARTS[100]] + pack_split(100, "elevation")
    out += edges("pack-rear", 0.722, 0.761, 2, 3.3) + edges("pack-mid", 0.761, 0.800, 2, 3.3) + edges("pack-front", 0.800, 0.842, 2, 3.3)
    out.append(shape("roller-track", "frame", "detail", 3.4, False, 0.25, poly([(0.05, 0.94), (0.69, 0.94)]), "frame-bars"))
    return out


def front_100():
    """🎯 1:100 front elevation: frame plate, blanks, bolt heads, the type plate and the two lime runs."""
    out = [drawn_front(p) for p in PARTS[100]] + pack_split(100, "front")
    out.append(shape("type-plate", "frame", "detail", 1.875, True, 0.75, rect(-0.06, 0.56, 0.12, 0.08), "frame-plate"))
    out.append(shape("lime-run-primary-out", "frame", "texture", 1.875, False, 0.9, poly([(0.115, 0.146), (0.12, 0.1)]), "frame-plate"))
    out.append(shape("lime-run-secondary-in", "frame", "texture", 1.875, False, 0.9, poly([(-0.155, 0.146), (-0.15, 0.1)]), "frame-plate"))
    return out


def plan_100():
    """🗺️ 1:100 plan: the parts alone."""
    return [drawn_plan(p) for p in PARTS[100]]


def elevation_200():
    """📐 1:200 side elevation: plates, bundles, bars, column and the tie bolts as strokes of their true 24 mm."""
    return [drawn_elevation(p) for p in PARTS[200]] + pack_split(200, "elevation")


def front_200():
    """🎯 1:200 front elevation: frame plate with the four blanks on the front bearer."""
    return [drawn_front(p) for p in PARTS[200]] + pack_split(200, "front")


def plan_200():
    """🗺️ 1:200 plan."""
    return [drawn_plan(p) for p in PARTS[200]]


def elevation_500():
    """📐 1:500 side elevation: three slabs, the bar, the column and two bearers."""
    return [drawn_elevation(p) for p in PARTS[500]] + pack_split(500, "elevation")


def front_500():
    """🎯 1:500 front elevation: the frame plate with four port discs on the bearer."""
    return [drawn_front(p) for p in PARTS[500]] + pack_split(500, "front")


def plan_500():
    """🗺️ 1:500 plan."""
    return [drawn_plan(p) for p in PARTS[500]]


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

DECISIONS = {
    50: {
        "silhouette": t("Side elevation from the right, 18 x 22 mm on paper: the frame plate with its blanks at the front, the short pack of forty plates in three bundles, the pressure plate, the carrying bar running back to the column and the tie bolts standing 600 mm out behind the pressure plate; both bearers end on. Front view: the 480 x 1000 mm frame plate with four blanked DN 65 ports and six tie-bolt heads. Plan: bar, pack, plates and the two rows of tie bolts.", "Seitenansicht von rechts, 18 x 22 mm auf Papier: die Gestellplatte mit ihren Blindflanschen vorn, das kurze Paket aus vierzig Platten in drei Bündeln, die Druckplatte, die Tragstange bis zur Stütze und die Spannschrauben, die 600 mm hinter der Druckplatte überstehen; beide Kanthölzer stirnseitig. Vorderansicht: die Gestellplatte 480 x 1000 mm mit vier blindgeflanschten Anschlüssen DN 65 und sechs Spannschraubenköpfen. Draufsicht: Stange, Paket, Platten und die beiden Reihen Spannschrauben."),
        "retained": t("The four bolt heads of every blank flange, the heads and nuts of the tie bolts, the 12 mm feet, plate edges of the bundles, the roller track under the carrying bar, the type plate, lime runs below the lower ports, rust runs below the upper ports, a chalk number of the exchange, chipped paint on bar and plate edge.", "Die vier Schraubenköpfe jedes Blindflanschs, Köpfe und Muttern der Spannschrauben, die Füße 12 mm, Plattenkanten der Bündel, die Rollenbahn unter der Tragstange, das Typenschild, Kalkläufer unter den unteren Anschlüssen, Rostläufer unter den oberen, eine Kreidenummer der Börse, abgeplatzter Lack an Stange und Plattenkante."),
        "merged": t("The forty plates of 3 mm pitch are three bundles of 13, 13 and 14 plates, the bundles the pack falls into when it is opened; a few edge strokes stand for the plates.", "Die vierzig Platten mit 3 mm Teilung sind drei Bündel aus 13, 13 und 14 Platten, in die das Paket beim Öffnen zerfällt; einige Kantenstriche stehen für die Platten."),
        "omitted": t("Single plates and gaskets (3 mm pitch), the herringbone pressing (hidden between the plates), threads, the roller of the pressure plate.", "Einzelne Platten und Dichtungen (3 mm Teilung), die Fischgrätprägung (zwischen den Platten verdeckt), Gewinde, die Laufrolle der Druckplatte."),
        "thinElements": t("None below the 7.5 mm feature: bolt heads 10 mm, feet 12 mm, blanks 18 mm, tie bolts 24 mm.", "Keine unter der kleinsten Einzelheit von 7,5 mm: Schraubenköpfe 10 mm, Füße 12 mm, Blindflansche 18 mm, Spannschrauben 24 mm."),
        "hatching": t("No hatch: a view; tone separates blue painted steel, bright stainless plates, zinc-plated bolts, primed blanks and grey timber.", "Keine Schraffur: eine Ansicht; der Ton trennt blau lackierten Stahl, blanke Edelstahlplatten, verzinkte Schrauben, grundierte Blindflansche und graues Holz."),
        "styles": t("Outline 0.35 mm, type plate and roller track 0.18 mm, plate edges and traces of use 0.1 mm.", "Kontur 0,35 mm, Typenschild und Rollenbahn 0,18 mm, Plattenkanten und Gebrauchsspuren 0,1 mm."),
        "overlays": t("Frame plate, pressure plate, each port, the bars with the tie bolts and the bearers are cells of their regions; each bundle is drawn as an upper and a lower cell of the two pack regions.", "Gestellplatte, Druckplatte, jeder Anschluss, die Stangen mit den Spannschrauben und die Kanthölzer sind Zellen ihrer Regionen; jedes Bündel ist als obere und untere Zelle der beiden Paketregionen gezeichnet."),
    },
    100: {
        "silhouette": t("The same exchanger at 9 x 11 mm: plates, three bundles, bars, column and tie bolts with heads and nuts; the blanks are 28 mm discs.", "Derselbe Übertrager mit 9 x 11 mm: Platten, drei Bündel, Stangen, Stütze und Spannschrauben mit Köpfen und Muttern; die Blindflansche sind Scheiben von 28 mm."),
        "retained": t("Two edge strokes per bundle, the roller track, the type plate and the two lime runs.", "Zwei Kantenstriche je Bündel, die Rollenbahn, das Typenschild und die beiden Kalkläufer."),
        "merged": t("Blank flange and its bolt heads are one disc 28 mm thick.", "Blindflansch und seine Schraubenköpfe sind eine Scheibe von 28 mm Dicke."),
        "omitted": t("The 12 mm feet and the column foot (below the 15 mm feature), chalk, rust runs and paint chips.", "Die Füße 12 mm und der Stützenfuß (unter der kleinsten Einzelheit von 15 mm), Kreide, Rostläufer und Lackabplatzer."),
        "thinElements": t("None below 15 mm: tie-bolt heads 15 mm, nuts 22 mm, tie bolts 24 mm.", "Keine unter 15 mm: Spannschraubenköpfe 15 mm, Muttern 22 mm, Spannschrauben 24 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.25 mm, type plate and roller track 0.13 mm, edges and lime 0.1 mm.", "Kontur 0,25 mm, Typenschild und Rollenbahn 0,13 mm, Kanten und Kalk 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    200: {
        "silhouette": t("4.5 x 5.5 mm: frame plate, three bundles, pressure plate, bars, column and the six tie bolts as strokes of their true 24 mm; blanks as 30 mm discs.", "4,5 x 5,5 mm: Gestellplatte, drei Bündel, Druckplatte, Stangen, Stütze und die sechs Spannschrauben als Striche ihrer wahren 24 mm; Blindflansche als Scheiben von 30 mm."),
        "retained": t("The tie bolts standing out behind the pack, the mark of this exchanger.", "Die hinter dem Paket überstehenden Spannschrauben, das Merkmal dieses Übertragers."),
        "merged": t("The pressure plate is thickened from 25 to 30 mm towards the rear, the blanks from 28 to 30 mm into the frame plate; the three bundles are 40 mm each; the blank discs are drawn 150 mm instead of 185 mm across so that the pair of a row stays apart in print up to 1:350.", "Die Druckplatte ist nach hinten von 25 auf 30 mm verdickt, die Blindflansche von 28 auf 30 mm in die Gestellplatte hinein; die drei Bündel haben je 40 mm; die Blindflanschscheiben sind mit 150 statt 185 mm Durchmesser gezeichnet, damit das Paar einer Reihe im Druck bis 1:350 getrennt bleibt."),
        "omitted": t("Heads and nuts of the tie bolts, feet, every trace of use.", "Köpfe und Muttern der Spannschrauben, Füße, alle Gebrauchsspuren."),
        "thinElements": t("The tie bolts (24 mm, below the 30 mm feature) keep their true section as slender rods 752 mm long.", "Die Spannschrauben (24 mm, unter der kleinsten Einzelheit von 30 mm) behalten als schlanke Stäbe von 752 mm Länge ihren wahren Querschnitt."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm.", "Kontur 0,18 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    500: {
        "silhouette": t("1.8 x 2.2 mm: pressure plate, pack and frame plate as three slabs of 75 mm, the carrying bar as a 75 mm beam to a 75 mm column, two port bars on the front, two bearers.", "1,8 x 2,2 mm: Druckplatte, Paket und Gestellplatte als drei Scheiben von 75 mm, die Tragstange als Balken von 75 mm zu einer Stütze von 75 mm, zwei Anschlussbalken an der Front, zwei Kanthölzer."),
        "retained": t("The outline of a plate exchanger: a tall slab at the front, the bar above an empty frame, the column at the rear.", "Der Umriss eines Plattenübertragers: eine hohe Scheibe vorn, die Stange über einem leeren Gestell, die Stütze hinten."),
        "merged": t("The three bundles are one slab on the rear bundle; the guide bar is left out.", "Die drei Bündel sind eine Scheibe am hinteren Bündel; die Führungsstange entfällt."),
        "omitted": t("Tie bolts, guide bar, heads, nuts, feet and every trace of use.", "Spannschrauben, Führungsstange, Köpfe, Muttern, Füße und alle Gebrauchsspuren."),
        "thinElements": t("Widened to the 75 mm feature: frame plate from 30 mm (towards the pack), pack from 120 mm narrowed to 75 mm, pressure plate from 25 mm (towards the rear), bar from 60 x 40 mm, column from 40 x 60 mm, blanks from 28 mm to stubs of 75 mm that stand 28 mm out of the frame plate and are drawn as two abutting blocks 200 x 125 mm per row, because two discs 85 mm apart would run together in print between 1:500 and 1:1000.", "Auf die kleinste Einzelheit von 75 mm verbreitert: Gestellplatte von 30 mm (zum Paket hin), Paket von 120 mm auf 75 mm verschmälert, Druckplatte von 25 mm (nach hinten), Stange von 60 x 40 mm, Stütze von 40 x 60 mm, Blindflansche von 28 mm zu Stutzen von 75 mm, die 28 mm aus der Gestellplatte ragen und je Reihe als zwei aneinanderstoßende Blöcke 200 x 125 mm gezeichnet sind, weil zwei Scheiben mit 85 mm Abstand im Druck zwischen 1:500 und 1:1000 zusammenlaufen würden."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.13 mm.", "Kontur 0,13 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
}

VOLUME_DECISIONS = {
    50: [
        t("Body: frame plate 480 x 1000 x 30 mm, pressure plate 480 x 870 x 25 mm, forty plates 400 x 870 mm at 3 mm pitch as three bundles of 39, 39 and 42 mm on their own bones, carrying bar 60 x 40 mm and guide bar 40 x 30 mm from the frame plate to the column 40 x 60 mm, six M24 tie bolts 752 mm long with heads and nuts, four blank flanges DN 65 PN 16 (185 x 18 mm) with four bolt heads each, two feet and a column foot of 12 mm plate, two bearers 100 x 100 x 480 mm.", "Körper: Gestellplatte 480 x 1000 x 30 mm, Druckplatte 480 x 870 x 25 mm, vierzig Platten 400 x 870 mm mit 3 mm Teilung als drei Bündel von 39, 39 und 42 mm an eigenen Knochen, Tragstange 60 x 40 mm und Führungsstange 40 x 30 mm von der Gestellplatte zur Stütze 40 x 60 mm, sechs Spannschrauben M24 von 752 mm Länge mit Köpfen und Muttern, vier Blindflansche DN 65 PN 16 (185 x 18 mm) mit je vier Schraubenköpfen, zwei Füße und ein Stützenfuß aus 12-mm-Blech, zwei Kanthölzer 100 x 100 x 480 mm."),
        t("Thermal: every bundle is cut at mid height into the hot upper and the cooler lower pack region; all other regions reuse their body solids.", "Thermisch: jedes Bündel ist auf halber Höhe in die heiße obere und die kühlere untere Paketregion geteilt; alle anderen Regionen verwenden ihre Körper."),
        t("Structure: plates, bars, column, tie bolts, bundles and bearers are members of their bones; feet, heads, nuts and blanks are joints.", "Tragwerk: Platten, Stangen, Stütze, Spannschrauben, Bündel und Kanthölzer sind Stäbe ihrer Knochen; Füße, Köpfe, Muttern und Blindflansche sind Knoten."),
    ],
    100: [
        t("Body: its own list for the 15 mm feature: each blank with its bolt heads is one disc 28 mm thick, the column runs to the bearer because the 12 mm feet are left out; heads (15 mm) and nuts (22 mm) of the tie bolts stay.", "Körper: eigene Liste für die kleinste Einzelheit von 15 mm: jeder Blindflansch mit seinen Schraubenköpfen ist eine Scheibe von 28 mm, die Stütze läuft bis zum Kantholz, weil die Füße 12 mm entfallen; Köpfe (15 mm) und Muttern (22 mm) der Spannschrauben bleiben."),
        t("Thermal: as 1:50 with the merged blanks.", "Thermisch: wie 1:50 mit den zusammengefassten Blindflanschen."),
        t("Structure: as 1:50 without feet.", "Tragwerk: wie 1:50 ohne Füße."),
    ],
    200: [
        t("Body: its own list for the 30 mm feature: pressure plate 30 mm, blanks 30 mm thick and 150 mm across, three bundles of 40 mm, the tie bolts true slender rods of 24 mm without heads and nuts.", "Körper: eigene Liste für die kleinste Einzelheit von 30 mm: Druckplatte 30 mm, Blindflansche 30 mm dick und 150 mm im Durchmesser, drei Bündel von 40 mm, die Spannschrauben wahre schlanke Stäbe von 24 mm ohne Köpfe und Muttern."),
        t("Thermal: pack halves per bundle; the other regions reuse their body solids.", "Thermisch: Pakethälften je Bündel; die anderen Regionen verwenden ihre Körper."),
        t("Structure: the tie bolts stay slender members of the frame.", "Tragwerk: die Spannschrauben bleiben schlanke Stäbe des Gestells."),
    ],
    500: [
        t("Body: its own list for the 75 mm feature: three slabs of 75 mm (pressure plate widened to the rear, pack narrowed from 120 mm, frame plate widened towards the pack), four port blocks 75 x 125 x 200 mm standing 28 mm proud, two abutting per row, carrying bar and column 75 x 75 mm, two bearers; overall size unchanged.", "Körper: eigene Liste für die kleinste Einzelheit von 75 mm: drei Scheiben von 75 mm (Druckplatte nach hinten verbreitert, Paket von 120 mm verschmälert, Gestellplatte zum Paket hin verbreitert), vier Anschlussblöcke 75 x 125 x 200 mm, die 28 mm vorstehen, je Reihe zwei aneinanderstoßend, Tragstange und Stütze 75 x 75 mm, zwei Kanthölzer; Gesamtgröße unverändert."),
        t("Thermal: the pack slab is cut into its two regions; the other regions reuse their body solids.", "Thermisch: die Paketscheibe ist in ihre zwei Regionen geteilt; die anderen Regionen verwenden ihre Körper."),
        t("Structure: the widened frame plate is also the member of the front and middle bundle, which the scale cannot show apart from it.", "Tragwerk: die verbreiterte Gestellplatte ist zugleich der Stab des vorderen und mittleren Bündels, die der Maßstab nicht von ihr trennen kann."),
    ],
}


def vol(x, v, w):
    """📦 Volume of a box from three intervals."""
    return (x[1] - x[0]) * (v[1] - v[0]) * (w[1] - w[0])


def mass_of(p):
    """⚖️ Steel mass of a 1:50 part."""
    if p["shape"] != "rod":
        return vol(p["x"], p["v"], p["w"]) * RHO_STEEL
    return math.pi * p["radius"] ** 2 * (p["x"][1] - p["x"][0]) * RHO_STEEL


def bone_mass(bone):
    """⚖️ Mass and centre (x, v) of the steel parts of a bone at 1:50."""
    ps = [p for p in PARTS[50] if p["bone"] == bone]
    m = sum(mass_of(p) for p in ps)
    cx = sum(mass_of(p) * (p["x"][0] + p["x"][1]) / 2 for p in ps) / m
    cv = sum(mass_of(p) * (p["v"][0] + p["v"][1]) / 2 for p in ps) / m
    return round(m, 2), cx, cv


FRAME_KG, FRAME_CX, FRAME_CV = bone_mass("frame")
PP_KG, PP_CX, PP_CV = bone_mass("pressure-plate")
PACK_KG = {b: round(n * (PLATE_KG + GASKET_KG), 2) for b, n in zip(("pack-rear", "pack-mid", "pack-front"), PLATES)}
BEARER_KG = round(BEAR * BEAR * BEAR_LEN * RHO_SPRUCE, 2)
UNIT_KG = round(FRAME_KG + PP_KG + sum(PACK_KG.values()), 2)
MASS = round(UNIT_KG + 2 * BEARER_KG, 2)
WATER_N = round(WATER_L * 0.983 * G, 1)

MATERIALS = [
    {"id": "painted-steel", "title": t("Carbon steel S355J2 with blue alkyd enamel, chalked and chipped", "Baustahl S355J2 mit blauem Alkydharzlack, gekreidet und abgeplatzt"), "emissivity": 0.92, "solarAbsorptivity": 0.78, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 355e6, "source": "literature", "reference": "en-10025-2"},
    {"id": "stainless-plates", "title": t("Stainless plates EN 1.4401 of 0.5 mm with clip-on NBR gaskets, edges dull with a lime film", "Edelstahlplatten EN 1.4401 von 0,5 mm mit geklipsten NBR-Dichtungen, Kanten matt mit Kalkfilm"), "emissivity": 0.55, "solarAbsorptivity": 0.5, "densityKgM3": 7900, "conductivityWmK": 15, "specificHeatJKgK": 500, "elasticModulusPa": 200e9, "strengthPa": 220e6, "source": "literature", "reference": "en-10088-2"},
    {"id": "nbr-gasket", "title": t("Nitrile rubber gasket, hardened by heat", "Dichtung aus Nitrilkautschuk, durch Wärme verhärtet"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": 1300, "conductivityWmK": 0.25, "specificHeatJKgK": 1700, "source": "literature", "reference": "vdi-heat-atlas"},
    {"id": "zinc-plated-steel", "title": t("Zinc-plated bolts and nuts, grade 8.8, dull with white rust", "Galvanisch verzinkte Schrauben und Muttern, Güte 8.8, matt mit Weißrost"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 640e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "primed-steel", "title": t("Blank flange P265GH with red-brown primer, rust at the rim", "Blindflansch P265GH mit rotbrauner Grundierung, Rost am Rand"), "emissivity": 0.9, "solarAbsorptivity": 0.72, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 265e6, "source": "literature", "reference": "en-1092-1"},
    {"id": "spruce-weathered", "title": t("Squared spruce C24, weathered grey", "Kantholz Fichte C24, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_SPRUCE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]

REFERENCES = [
    {"id": "phe-datasheets", "citation": "Manufacturer data sheets and installation manuals of gasketed plate heat exchangers with DN 65 connections (class of the Alfa Laval M6 and TL6, SWEP GC-26, Kelvion NT 50 M, Danfoss/Sondex S21): frame width 320 to 480 mm, height 920 to 1265 mm, frame length for 100 plates 600 to 1000 mm, plate thickness 0.5 mm, compressed pitch 2.9 to 3.3 mm per plate, vertical port distance 640 to 890 mm, tie bolts M24, design pressure 10 or 16 bar, 250 kW at 40 plates in district heating duty; values here are typical of the class, not of one product (authored-estimate)."},
    {"id": "en-1148", "citation": "EN 1148:1998+A1:2005 Heat exchangers, water-to-water heat exchangers for district heating, test procedures for establishing the performance data (primary and secondary temperatures, heat duty)."},
    {"id": "en-13445-3", "citation": "EN 13445-3:2021 Unfired pressure vessels, part 3: design (flat end plates and bolted frames under internal pressure; the frame and pressure plates of a plate heat exchanger are designed as bolted flat ends)."},
    {"id": "en-1092-1", "citation": "EN 1092-1:2018 Flanges and their joints, circular flanges for pipes, PN designated, steel flanges (DN 65 PN 16: outside diameter 185 mm, bolt circle 145 mm, bolts M16; blank flange type 05 about 18 mm thick, 3.8 kg; four of the eight bolt positions are drawn, the count permitted for DN 65 by the note of the table)."},
    {"id": "en-10025-2", "citation": "EN 10025-2:2019 Hot rolled products of structural steels, non-alloy structural steels (S355J2: yield strength 355 MPa up to 16 mm, 345 MPa up to 40 mm)."},
    {"id": "en-10088-2", "citation": "EN 10088-2:2014 Stainless steels, sheet, plate and strip for general purposes (1.4401 / AISI 316: 0.2 % proof strength 220 MPa, density 7.9 to 8.0 kg/dm3, conductivity 15 W/mK)."},
    {"id": "iso-898-1", "citation": "ISO 898-1:2013 Mechanical properties of fasteners made of carbon steel and alloy steel, bolts, screws and studs (property class 8.8: yield 640 MPa; M24 stress area 353 mm2)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C24: f_m,k 24 MPa, E0,mean 11 GPa; 450 kg/m3 taken for weathered timber at about 18 % moisture)."},
    {"id": "en-1492-1", "citation": "EN 1492-1:2000+A1:2008 Textile slings, flat woven webbing slings made of man-made fibres (two slings round the carrying bar at the frame plate and behind the pressure plate, as the installation manuals show)."},
    {"id": "vdi-heat-atlas", "citation": "VDI Heat Atlas, 2nd English ed. (2010), chapter N6 Pressure drop and heat transfer in plate heat exchangers (chevron plates: film coefficients of 5000 to 10000 W/m2K in water duty) and chapter D6 (properties of elastomers: NBR conductivity about 0.25 W/mK)."},
    {"id": "vdi-2035", "citation": "VDI 2035 part 1 (2021) Prevention of damage in water heating installations, scale formation (the lime film on the plate edges and the lime runs below the ports)."},
    {"id": "iapws-if97", "citation": "IAPWS-IF97 (2007) Industrial formulation for the thermodynamic properties of water and steam (density of water at 60 degC 983 kg/m3)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (design conductivity and heat capacity of steel, stainless steel and softwood)."},
    {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, Table 5 emissivities and solar absorptances: enamel paints 0.9 and 0.7 to 0.8 when dark; red oxide primer 0.9; oxidised zinc coating about 0.28; dull stainless steel with deposits 0.5 to 0.6 instead of 0.2 to 0.3 when bright."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types, contents and basic principles of presentation (scales, line groups)."},
]

CARRY_SECTION = {"areaM2": 0.0024, "secondMomentM4": 7.2e-07, "extremeFibreM": 0.03, "material": "painted-steel", "title": t("Carrying bar, flat steel 60 x 40 mm upright", "Tragstange, Flachstahl 60 x 40 mm hochkant")}
BEARER_SECTION = {"areaM2": 0.01, "secondMomentM4": 8.333e-06, "extremeFibreM": 0.05, "material": "spruce-weathered", "title": t("Squared timber C24 100 x 100 mm", "Kantholz C24 100 x 100 mm")}


def mass(kg, cx, cy, reference="phe-datasheets"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "bearer-rear", "parent": "yard", "title": t("Bearer under the column", "Kantholz unter der Stütze"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "bearer-front", "parent": "yard", "title": t("Bearer under the frame plate", "Kantholz unter der Gestellplatte"), "x": 0.80, "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "travel", "parent": "yard", "title": t("Way from the yard to the plant room (massless)", "Weg vom Lagerplatz in die Heizzentrale (masselos)"), "x": 0, "y": BEAR, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 2}},
    {"id": "carrier", "parent": "travel", "title": t("Lift carrier (massless, the crane hook raising the slings)", "Hubträger (masselos, der Kranhaken, der die Schlingen hebt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.8}},
    {"id": "frame", "parent": "carrier", "title": t("Frame: frame plate with the blanked ports, carrying bar, guide bar, column and tie bolts (axis from the column to the front)", "Gestell: Gestellplatte mit den blindgeflanschten Anschlüssen, Tragstange, Führungsstange, Stütze und Spannschrauben (Achse von der Stütze zur Front)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": LENGTH, "joint": {"type": "fixed"}, "mass": mass(FRAME_KG, FRAME_CX, FRAME_CV), "section": CARRY_SECTION},
    {"id": "pack-front", "parent": "frame", "title": t("Front bundle of 14 plates, stays at the frame plate", "Vorderes Bündel aus 14 Platten, bleibt an der Gestellplatte"), "x": MID_X1, "y": 0, "angleDeg": 0, "lengthM": r6(FP_X0 - MID_X1), "joint": {"type": "fixed"}, "mass": mass(PACK_KG["pack-front"], 0.021, 0.505)},
    {"id": "pack-mid", "parent": "frame", "title": t("Middle bundle of 13 plates, slides on the carrying bar", "Mittleres Bündel aus 13 Platten, gleitet auf der Tragstange"), "x": REAR_X1, "y": 0, "angleDeg": 0, "lengthM": r6(MID_X1 - REAR_X1), "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.6, "maxM": 0}, "mass": mass(PACK_KG["pack-mid"], 0.0195, 0.505)},
    {"id": "pressure-plate", "parent": "frame", "title": t("Pressure plate with the six nuts, rolls back on the carrying bar", "Druckplatte mit den sechs Muttern, rollt auf der Tragstange zurück"), "x": PP_X0, "y": 0, "angleDeg": 0, "lengthM": PP_T, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -0.6, "maxM": 0}, "mass": mass(PP_KG, PP_CX - PP_X0, PP_CV)},
    {"id": "pack-rear", "parent": "pressure-plate", "title": t("Rear bundle of 13 plates, leans on the pressure plate", "Hinteres Bündel aus 13 Platten, lehnt an der Druckplatte"), "x": PP_T, "y": 0, "angleDeg": 0, "lengthM": r6(REAR_X1 - PACK_X0), "joint": {"type": "fixed"}, "mass": mass(PACK_KG["pack-rear"], 0.0195, 0.505)},
]


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5}
ANCHORS = []
for bid, en, de in (("bearer-rear", "rear bearer", "hinteren Kantholz"), ("bearer-front", "front bearer", "vorderen Kantholz")):
    for side, z in (("l", 0.19), ("r", -0.19)):
        ANCHORS.append(anchor(f"{bid}-ground-{side}", bid, 0.05, 0, z, "support", f"Ground under the {en}, {'left' if side == 'l' else 'right'}", f"Boden unter dem {de}, {'links' if side == 'l' else 'rechts'}", footprintLengthM=0.1, footprintWidthM=0.1, **SUP))
ANCHORS.append(anchor("sling-front", "frame", 0.82, UNIT_H, 0, "support", "Sling round the carrying bar behind the frame plate", "Schlinge um die Tragstange hinter der Gestellplatte", footprintLengthM=0.05, footprintWidthM=0.04, **SUP))
ANCHORS.append(anchor("sling-rear", "frame", 0.45, UNIT_H, 0, "support", "Sling round the carrying bar behind the pressure plate", "Schlinge um die Tragstange hinter der Druckplatte", footprintLengthM=0.05, footprintWidthM=0.04, **SUP))
ANCHORS.append(anchor("foot-left", "frame", 0.83, 0, 0.20, "support", "Left foot of the frame plate on the plinth", "Linker Fuß der Gestellplatte auf dem Sockel", footprintLengthM=0.08, footprintWidthM=0.08, **SUP))
ANCHORS.append(anchor("foot-right", "frame", 0.83, 0, -0.20, "support", "Right foot of the frame plate on the plinth", "Rechter Fuß der Gestellplatte auf dem Sockel", footprintLengthM=0.08, footprintWidthM=0.08, **SUP))
ANCHORS.append(anchor("foot-column", "frame", 0.05, 0, 0, "support", "Foot of the support column on the plinth", "Fuß der Stütze auf dem Sockel", footprintLengthM=0.1, footprintWidthM=0.16, **SUP))
ANCHORS.append(anchor("water-centre", "frame", 0.782, 0.505, 0, "load", "Centre of the water filling of the pack", "Schwerpunkt der Wasserfüllung des Pakets"))

ROWS_PRIMARY = [{"v": 0.5, "supplyTempC": 65, "returnTempC": 45}, {"v": 1, "supplyTempC": 75, "returnTempC": 50}]
ROWS_SECONDARY = [{"v": 0.5, "supplyTempC": 55, "returnTempC": 40}, {"v": 1, "supplyTempC": 60, "returnTempC": 40}]
ROWS_MEAN = [{"v": 0.5, "supplyTempC": 60, "returnTempC": 42.5}, {"v": 1, "supplyTempC": 67.5, "returnTempC": 45}]


def layer(id_, en, de, kind, material, thickness, conductivity, capacity, reference):
    """🧅 One thermal layer."""
    return {"id": id_, "title": t(en, de), "kind": kind, "material": material, "thicknessM": thickness, "resistanceM2KW": r6(thickness / conductivity), "heatCapacityJM2K": capacity, "source": "literature", "reference": reference}


def hydronic(id_, en, de, material, area, length, geometry, layers, capacity, rows, position, film, reference, **kw):
    """🚰 One water-fed region of the exchanger."""
    r = {"id": id_, "title": t(en, de), "kind": "surface", "model": "hydronic", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.4, "layers": layers, "heatCapacityJM2K": capacity, "hydronic": {"key": "exchange", "rows": rows, "flowPosition": position, "filmM2KW": film}, "source": "authored-estimate", "reference": reference}
    r.update(kw)
    return r


AREA = {"frame-plate": 1.049, "pressure-plate": 0.903, "pack-upper": 0.5, "pack-lower": 0.5, "port": 0.067, "frame-bars": 0.95, "bearers": 0.424}
FRAME_LAYER = layer("frame-steel", "Frame plate 30 mm, painted", "Gestellplatte 30 mm, lackiert", "metal", "painted-steel", 0.03, 50, 105975, "en-iso-10456")
PP_LAYER = layer("pressure-steel", "Pressure plate 25 mm, painted", "Druckplatte 25 mm, lackiert", "metal", "painted-steel", 0.025, 50, 88313, "en-iso-10456")
GASKET_LAYER = layer("gasket-edge", "Gasket rim 6 mm between the plate edges", "Dichtungsrand 6 mm zwischen den Plattenkanten", "polymer", "nbr-gasket", 0.006, 0.25, 13260, "vdi-heat-atlas")
BLANK_LAYER = layer("blank-steel", "Blank flange 18 mm, primed", "Blindflansch 18 mm, grundiert", "metal", "primed-steel", 0.018, 50, 63585, "en-1092-1")

REGIONS = [
    hydronic("frame-plate", "Frame plate (end channel of the pack behind it)", "Gestellplatte (Endkanal des Pakets dahinter)", "painted-steel", AREA["frame-plate"], 1.0, "vertical-plate", [FRAME_LAYER], 105975, ROWS_MEAN, 0.5, 0.02, "phe-datasheets", ratedPowerW=0, ratedPowerBasis="passive"),
    hydronic("pressure-plate", "Pressure plate (end channel of the pack before it)", "Druckplatte (Endkanal des Pakets davor)", "painted-steel", AREA["pressure-plate"], 0.87, "vertical-plate", [PP_LAYER], 88313, ROWS_MEAN, 0.5, 0.02, "phe-datasheets"),
    hydronic("pack-upper", "Upper half of the plate pack (hot ends of both sides)", "Obere Hälfte des Plattenpakets (heiße Enden beider Seiten)", "stainless-plates", AREA["pack-upper"], 0.435, "vertical-plate", [GASKET_LAYER], 13260, ROWS_MEAN, 0.25, 0.0002, "vdi-heat-atlas"),
    hydronic("pack-lower", "Lower half of the plate pack (cold ends of both sides)", "Untere Hälfte des Plattenpakets (kalte Enden beider Seiten)", "stainless-plates", AREA["pack-lower"], 0.435, "vertical-plate", [GASKET_LAYER], 13260, ROWS_MEAN, 0.75, 0.0002, "vdi-heat-atlas"),
    hydronic("port-primary-in", "Primary inlet, top left (blanked in storage)", "Primäreintritt, oben links (im Lager blindgeflanscht)", "primed-steel", AREA["port"], 0.185, "vertical-plate", [BLANK_LAYER], 63585, ROWS_PRIMARY, 0, 0.001, "en-1148"),
    hydronic("port-primary-out", "Primary outlet, bottom left", "Primäraustritt, unten links", "primed-steel", AREA["port"], 0.185, "vertical-plate", [BLANK_LAYER], 63585, ROWS_PRIMARY, 1, 0.001, "en-1148"),
    hydronic("port-secondary-in", "Secondary inlet, bottom right", "Sekundäreintritt, unten rechts", "primed-steel", AREA["port"], 0.185, "vertical-plate", [BLANK_LAYER], 63585, ROWS_SECONDARY, 1, 0.001, "en-1148"),
    hydronic("port-secondary-out", "Secondary outlet, top right", "Sekundäraustritt, oben rechts", "primed-steel", AREA["port"], 0.185, "vertical-plate", [BLANK_LAYER], 63585, ROWS_SECONDARY, 0, 0.001, "en-1148"),
    {"id": "frame-bars", "title": t("Carrying bar, guide bar, column, feet and tie bolts", "Tragstange, Führungsstange, Stütze, Füße und Spannschrauben"), "kind": "surface", "model": "passive", "material": "painted-steel", "areaM2": AREA["frame-bars"], "characteristicLengthM": 0.06, "geometry": "cylinder", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 40000, "source": "authored-estimate", "reference": "phe-datasheets"},
    {"id": "bearers", "title": t("Squared timber bearers", "Kanthölzer"), "kind": "surface", "model": "passive", "material": "spruce-weathered", "areaM2": AREA["bearers"], "characteristicLengthM": 0.1, "geometry": "horizontal-plate-up", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": 24000, "source": "authored-estimate", "reference": "en-iso-10456"},
]
REGION_IDS = [r["id"] for r in REGIONS]


def bind(level, sun, bearer_contact=True):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": sun} for rid in REGION_IDS}
    regions["frame-plate"] = {"exposedFraction": 0.6, "sunlitFraction": sun}
    regions["pressure-plate"] = {"exposedFraction": 0.6, "sunlitFraction": sun}
    regions["pack-upper"] = {"exposedFraction": 0.3, "sunlitFraction": sun}
    regions["pack-lower"] = {"exposedFraction": 0.3, "sunlitFraction": sun}
    regions["bearers"] = {"exposedFraction": 0.7, "sunlitFraction": sun, "contact": {"fraction": 0.25, "tempC": 10}} if bearer_contact else {"exposedFraction": 0.75, "sunlitFraction": sun, "contact": {"fraction": 0.25, "tempC": 10}}
    return {"operating": {"exchange": level}, "regions": regions, "emitters": {}}


BEARER_CONTACTS = [a["id"] for a in ANCHORS if a["id"].startswith("bearer")]
SLINGS = ["sling-front", "sling-rear"]
FEET = ["foot-left", "foot-right", "foot-column"]
ON_SITE = {"travel": {"dx": SITE_DX}, "carrier": {"dy": -BEAR}}
WATER = [{"id": "water", "kind": "carried", "title": t(f"Water filling of both sides, {WATER_L:.0f} l, {WATER_N / 1000:.2f} kN", f"Wasserfüllung beider Seiten, {WATER_L:.0f} l, {dez(f'{WATER_N / 1000:.2f}')} kN"), "anchor": "water-centre", "fxN": 0, "fyN": -WATER_N, "source": "literature", "reference": "iapws-if97"}]


def pose(id_, en, de, den, dde, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    return {"id": id_, "title": t(en, de), "description": t(den, dde), "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", "Stored on two bearers", "Auf zwei Kanthölzern gelagert", "Drained, flushed and blanked, the exchanger stands on two squared bearers in the hall of the component exchange, the pack still clamped to its 120 mm.", "Entleert, gespült und blindgeflanscht steht der Übertrager auf zwei Kanthölzern in der Halle der Bauteilbörse, das Paket noch auf seine 120 mm gespannt.", {}, BEARER_CONTACTS, bind(0, 0.1), []),
    pose("opened", "Plate pack opened for cleaning", "Plattenpaket zum Reinigen geöffnet", "The six nuts are run back, the pressure plate is rolled 550 mm towards the column with the rear bundle leaning on it, and the middle bundle is pushed half way, so that the plates can be brushed and the gaskets checked one by one.", "Die sechs Muttern sind zurückgedreht, die Druckplatte ist mit dem anlehnenden hinteren Bündel 550 mm zur Stütze gerollt und das mittlere Bündel auf halben Weg geschoben, sodass die Platten gebürstet und die Dichtungen einzeln geprüft werden können.", {"pressure-plate": {"dx": OPEN_PP}, "pack-mid": {"dx": OPEN_MID}}, BEARER_CONTACTS, bind(0, 0.1), []),
    pose("lifted", "Lifted on two slings", "An zwei Schlingen angehoben", "Two webbing slings round the carrying bar, one behind the frame plate and one behind the pressure plate, take the exchanger 400 mm off the bearers; the bearers stay on the ground.", "Zwei Hebebänder um die Tragstange, eines hinter der Gestellplatte und eines hinter der Druckplatte, heben den Übertrager 400 mm von den Kanthölzern; die Kanthölzer bleiben am Boden.", {"carrier": {"dy": LIFT_DY}}, SLINGS, bind(0, 0.1), []),
    pose("reinstalled", "Reinstalled, 250 kW in duty", "Wieder eingebaut, 250 kW in Betrieb", "Back in a plant room the exchanger stands on its three feet and transfers 250 kW: the primary side enters at the top left with 75 degC and leaves at the bottom left with 50 degC, the secondary side enters at the bottom right with 40 degC and leaves at the top right with 60 degC; the blanks stand for the pipe flanges.", "Wieder in einer Heizzentrale steht der Übertrager auf seinen drei Füßen und überträgt 250 kW: die Primärseite tritt oben links mit 75 °C ein und unten links mit 50 °C aus, die Sekundärseite tritt unten rechts mit 40 °C ein und oben rechts mit 60 °C aus; die Blindflansche stehen für die Rohrflansche.", ON_SITE, FEET, bind(1, 0, False), WATER),
    pose("reinstalled-cold", "Reinstalled, filled and cold", "Wieder eingebaut, gefüllt und kalt", "The same place after the pressure test and before the first heat: both sides filled and vented at room temperature.", "Derselbe Ort nach der Druckprobe und vor der ersten Wärme: beide Seiten gefüllt und entlüftet bei Raumtemperatur.", ON_SITE, FEET, bind(0, 0, False), WATER),
]

CLIPS = [
    {"id": "lift", "title": t("Lift off the bearers", "Von den Kanthölzern abheben"), "description": t("The crane takes up the two slings and raises the exchanger 400 mm in four seconds; the bearers stay on the ground.", "Der Kran strafft die beiden Schlingen und hebt den Übertrager in vier Sekunden um 400 mm; die Kanthölzer bleiben am Boden."), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 1} for a in BEARER_CONTACTS] + [{"anchor": a, "fromS": 1, "toS": 6} for a in SLINGS],
     "phases": [{"id": "take-up", "fromS": 0, "toS": 1, "title": t("Slings taken up", "Schlingen gestrafft")}, {"id": "raise", "fromS": 1, "toS": 5, "title": t("Raise", "Anheben")}, {"id": "hold", "fromS": 5, "toS": 6, "title": t("Hold", "Halten")}],
     "events": [{"t": 1, "kind": "contact-off", "title": t("Exchanger leaves the bearers", "Übertrager verlässt die Kanthölzer")}], "tracks": []},
    {"id": "open-pack", "title": t("Open the plate pack", "Plattenpaket öffnen"), "description": t("With the nuts run back the pressure plate rolls 550 mm towards the column and takes the rear bundle along; the middle bundle follows half way.", "Mit zurückgedrehten Muttern rollt die Druckplatte 550 mm zur Stütze und nimmt das hintere Bündel mit; das mittlere Bündel folgt auf halbem Weg."), "durationS": 8, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 7, "pose": "opened", "ease": "smooth"}, {"t": 8, "pose": "opened", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in BEARER_CONTACTS],
     "phases": [{"id": "loosen", "fromS": 0, "toS": 1, "title": t("Nuts run back", "Muttern zurückgedreht")}, {"id": "roll", "fromS": 1, "toS": 7, "title": t("Pressure plate rolls back", "Druckplatte rollt zurück")}, {"id": "open", "fromS": 7, "toS": 8, "title": t("Pack open", "Paket offen")}],
     "events": [{"t": 1, "kind": "motion", "title": t("Pressure plate starts to roll", "Druckplatte beginnt zu rollen")}], "tracks": []},
    {"id": "warm-up", "title": t("Warm-up after reinstallation", "Aufheizen nach dem Wiedereinbau"), "description": t("Time lapse of about ten minutes in 30 s: the primary valve opens, the top of the pack and the primary inlet heat first, then the outlets follow until the duty of 250 kW is reached.", "Zeitraffer von etwa zehn Minuten in 30 s: das Primärventil öffnet, der Kopf des Pakets und der Primäreintritt werden zuerst warm, dann folgen die Austritte, bis die Leistung von 250 kW erreicht ist."), "durationS": 30, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "reinstalled-cold", "ease": "linear"}, {"t": 30, "pose": "reinstalled", "ease": "linear"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 30} for a in FEET],
     "phases": [{"id": "valve-opens", "fromS": 0, "toS": 10, "title": t("Primary valve opens", "Primärventil öffnet")}, {"id": "part-load", "fromS": 10, "toS": 24, "title": t("Part load", "Teillast")}, {"id": "duty", "fromS": 24, "toS": 30, "title": t("Full duty", "Volle Leistung")}],
     "events": [{"t": 0, "kind": "operating", "title": t("Primary valve opens", "Primärventil öffnet"), "target": "exchange"}, {"t": 24, "kind": "operating", "title": t("Duty of 250 kW reached", "Leistung von 250 kW erreicht"), "target": "exchange"}],
     "tracks": [{"target": "operating:exchange", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 10, "v": 0.5}, {"t": 24, "v": 1}, {"t": 30, "v": 1}]}]},
]

THERMAL = {
    "environment": {"airTempC": 12, "meanRadiantTempC": 11, "skyTempC": 2, "groundTempC": 10, "relativeHumidity": 0.7, "windMS": 0.5, "windDirectionDeg": 0, "solarWM2": 150, "diffuseFraction": 0.8, "pressurePa": 101325},
    "passengers": [],
    "operating": [{"id": "exchange", "title": t("Heat exchange", "Wärmeübertragung"), "levels": [{"v": 0, "title": t("Drained or cold", "Entleert oder kalt")}, {"v": 0.5, "title": t("Part load, primary 65/45 degC, secondary 40/55 degC", "Teillast, primär 65/45 °C, sekundär 40/55 °C")}, {"v": 1, "title": t("250 kW, primary 75/50 degC, secondary 40/60 degC", "250 kW, primär 75/50 °C, sekundär 40/60 °C")}]}],
    "regions": REGIONS,
    "emitters": [],
    "assumptions": [
        t("The exchanger draws no power: both sides are pumped from elsewhere (0 W passive, stated on the frame plate). The 250 kW are the heat it transfers between the two water circuits, not heat released to the room.", "Der Übertrager nimmt keine Leistung auf: beide Seiten werden von anderswo gepumpt (0 W passiv, an der Gestellplatte angegeben). Die 250 kW sind die zwischen den beiden Wasserkreisen übertragene Wärme, nicht an den Raum abgegebene Wärme."),
        t("Duty: 250 kW in counterflow, primary 75 to 50 degC (2.39 kg/s), secondary 40 to 60 degC (2.99 kg/s), logarithmic mean temperature difference 12.3 K; with 38 active plates of 0.29 m2 (11 m2) this needs an overall coefficient of 1850 W/m2K, well within a fouled chevron plate in water duty.", "Leistung: 250 kW im Gegenstrom, primär 75 auf 50 °C (2,39 kg/s), sekundär 40 auf 60 °C (2,99 kg/s), mittlere logarithmische Temperaturdifferenz 12,3 K; mit 38 aktiven Platten von 0,29 m2 (11 m2) verlangt das einen Durchgangskoeffizienten von 1850 W/m2K, gut erreichbar für eine verschmutzte Fischgrätplatte im Wasserbetrieb."),
        t("Each port region carries its own water temperature; the pack edge is two regions on the mean of both sides (67.5 degC at the top, 45 degC at the bottom) behind the 6 mm gasket rim; frame and pressure plate see the stagnant end channel at the mean through their 30 and 25 mm of steel and a film of 0.02 m2K/W.", "Jede Anschlussregion führt ihre eigene Wassertemperatur; der Paketrand besteht aus zwei Regionen auf dem Mittel beider Seiten (67,5 °C oben, 45 °C unten) hinter dem 6 mm breiten Dichtungsrand; Gestell- und Druckplatte sehen den stehenden Endkanal beim Mittelwert durch ihre 30 und 25 mm Stahl und einen Film von 0,02 m2K/W."),
        t("Aged surfaces: blue enamel chalked (emissivity 0.92, solar absorptance 0.78), plate edges dull with a lime film (0.55 instead of 0.2 to 0.3 when bright), zinc-plated bolts with white rust (0.28), primed blanks (0.9), grey spruce (0.9).", "Gealterte Oberflächen: blauer Lack gekreidet (Emissionsgrad 0,92, solare Absorption 0,78), Plattenkanten matt mit Kalkfilm (0,55 statt 0,2 bis 0,3 blank), verzinkte Schrauben mit Weißrost (0,28), grundierte Blindflansche (0,9), graue Fichte (0,9)."),
        t("Reference case: an unheated hall or plant room at 12 degC; stored, opened and lifted the exchanger is drained and at ambient temperature.", "Referenzfall: eine unbeheizte Halle oder Heizzentrale bei 12 °C; gelagert, geöffnet und angehoben ist der Übertrager entleert und auf Umgebungstemperatur."),
    ],
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": [
    t("Supports per pose: stored and opened, four ground contacts under the two bearers; lifted, two slings round the carrying bar at 450 and 820 mm from the column face, either side of the centre of mass; reinstalled, the two feet of the frame plate and the column foot on the plinth.", "Lager je Pose: gelagert und geöffnet vier Bodenkontakte unter den zwei Kanthölzern; angehoben zwei Schlingen um die Tragstange bei 450 und 820 mm von der Stützenfläche, beiderseits des Schwerpunkts; wieder eingebaut die zwei Füße der Gestellplatte und der Stützenfuß auf dem Sockel."),
    t(f"Masses from volumes and densities: frame with plate, bars, column, tie bolts and blanks {FRAME_KG} kg, pressure plate with nuts {PP_KG} kg, forty plates of 1.6 kg with gaskets of 0.2 kg in bundles of {PACK_KG['pack-rear']}, {PACK_KG['pack-mid']} and {PACK_KG['pack-front']} kg (exchanger {UNIT_KG} kg), two bearers of {BEARER_KG} kg; total {MASS} kg.", f"Massen aus Volumen und Dichten: Gestell mit Platte, Stangen, Stütze, Spannschrauben und Blindflanschen {dez(FRAME_KG)} kg, Druckplatte mit Muttern {dez(PP_KG)} kg, vierzig Platten von 1,6 kg mit Dichtungen von 0,2 kg in Bündeln von {dez(PACK_KG['pack-rear'])}, {dez(PACK_KG['pack-mid'])} und {dez(PACK_KG['pack-front'])} kg (Übertrager {dez(UNIT_KG)} kg), zwei Kanthölzer von {dez(BEARER_KG)} kg; gesamt {dez(MASS)} kg."),
    t("The carrying bar 60 x 40 mm is the member of the frame bone: the plates and the pressure plate hang from it between the frame plate and the column. At 16 bar the six M24 tie bolts of grade 8.8 carry the plate thrust of 16 bar x 0.29 m2 = 464 kN, 77 kN or 219 MPa each; this internal clamping force is in equilibrium inside the frame and is not drawn as a load.", "Die Tragstange 60 x 40 mm ist der Stab des Gestellknochens: an ihr hängen die Platten und die Druckplatte zwischen Gestellplatte und Stütze. Bei 16 bar tragen die sechs Spannschrauben M24 der Güte 8.8 den Plattenschub von 16 bar x 0,29 m2 = 464 kN, je 77 kN oder 219 MPa; diese innere Spannkraft steht im Gestell im Gleichgewicht und ist nicht als Last gezeichnet."),
    t(f"Reinstalled, both sides hold {WATER_L:.0f} l of water ({WATER_N / 1000:.2f} kN) at the centre of the pack.", f"Wieder eingebaut fassen beide Seiten {WATER_L:.0f} l Wasser ({dez(f'{WATER_N / 1000:.2f}')} kN) im Schwerpunkt des Pakets."),
], "clinical": False}

TAG_IDS = ["component", "reclaimed", "used", "hvac", "heating", "plumbing", "steel", "stainless-steel", "heat-exchanger", "plate-heat-exchanger", "district-heating", "flange", "stored-on-bearers"]


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale]], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": VOLUME_DECISIONS[scale]}


ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Gasketed Plate Heat Exchanger", "Gebrauchter geschraubter Plattenwärmeübertrager"),
    "summary": t(f"A used gasketed plate heat exchanger of 250 kW, 0.48 m wide, 1.00 m tall and 0.90 m long, {UNIT_KG:.0f} kg: a blue painted frame plate with four blanked DN 65 ports, forty stainless herringbone plates on a carrying bar, a pressure plate and six M24 tie bolts that stand far out behind the short pack. It stands drained on two squared bearers, is opened for cleaning by rolling the pressure plate back, hangs on two slings and works again with a 75/50 degC primary and a 40/60 degC secondary side.", f"Ein gebrauchter geschraubter Plattenwärmeübertrager mit 250 kW, 0,48 m breit, 1,00 m hoch und 0,90 m lang, {UNIT_KG:.0f} kg: eine blau lackierte Gestellplatte mit vier blindgeflanschten Anschlüssen DN 65, vierzig Fischgrätplatten aus Edelstahl an einer Tragstange, eine Druckplatte und sechs Spannschrauben M24, die weit hinter dem kurzen Paket überstehen. Er steht entleert auf zwei Kanthölzern, wird zum Reinigen durch Zurückrollen der Druckplatte geöffnet, hängt an zwei Schlingen und arbeitet wieder mit einer Primärseite 75/50 °C und einer Sekundärseite 40/60 °C."),
    "tags": [{"id": i, "title": TAGS[i]} for i in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": t(
        f"Typical single-pass gasketed plate heat exchanger with DN 65 connections in a frame for about 180 plates, fitted with forty: frame plate 480 x 1000 x 30 mm, pressure plate 480 x 870 x 25 mm, plates 400 x 870 x 0.5 mm at 3 mm pitch (pack 120 mm), port centres 270 x 720 mm, six tie bolts M24 x 800 mm. Exchanger {UNIT_KG} kg, with bearers {MASS} kg. All values are typical of the class (authored-estimate); nothing is measured, no product is reproduced.",
        f"Typischer einwegiger geschraubter Plattenwärmeübertrager mit Anschlüssen DN 65 in einem Gestell für etwa 180 Platten, bestückt mit vierzig: Gestellplatte 480 x 1000 x 30 mm, Druckplatte 480 x 870 x 25 mm, Platten 400 x 870 x 0,5 mm mit 3 mm Teilung (Paket 120 mm), Anschlussachsen 270 x 720 mm, sechs Spannschrauben M24 x 800 mm. Übertrager {dez(UNIT_KG)} kg, mit Kanthölzern {dez(MASS)} kg. Alle Werte sind typisch für die Klasse (authored-estimate); nichts ist gemessen, kein Produkt ist nachgebildet.")}),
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
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg, unit {UNIT_KG} (frame {FRAME_KG} at {FRAME_CX:.3f}/{FRAME_CV:.3f}, pressure plate {PP_KG}, packs {PACK_KG}), bearer {BEARER_KG}")
    print(f"[DEBUG] solids {[(s, len(PARTS[s])) for s in PARTS]}")
