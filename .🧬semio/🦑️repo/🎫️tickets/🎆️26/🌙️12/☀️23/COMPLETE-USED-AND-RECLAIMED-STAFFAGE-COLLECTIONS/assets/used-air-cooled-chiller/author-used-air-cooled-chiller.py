"""❄️ Author script of the used air-cooled scroll chiller: states every hand-chosen number and writes `🔣️.json` next to it.

World frame of the staffage (x ahead = the service end, y up, z left), stored pose = rest pose. Every bone but the two fan shafts
and nothing else rests with angle 0, so a bone-local point is the world point minus the bone origin; the fan shafts point up
(u = world y, v = world -x, w = world z).

@see ../../brief.md
@see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))

BONES = {"yard": (0.0, 0.0, 0.0), "bearers": (-0.67, 0.0, 0.0), "unit": (-1.0, 0.14, 0.0), "isolators": (-1.0, 0.02, 0.0), "panel-carrier": (-0.31, 0.0, 0.0), "service-panel": (-0.31, 0.0, 0.0)}
FANS = {"fan-front": 0.5, "fan-rear": -0.5}
FAN_Y = 1.72
TRAVEL = (1.31, 0.90)
TRAVEL_DEG = math.degrees(math.atan2(TRAVEL[1], TRAVEL[0]))
TRAVEL_M = math.hypot(*TRAVEL)
CARRY = {"dx": TRAVEL_M * math.cos(math.radians(TRAVEL_DEG)), "dy": TRAVEL_M * math.sin(math.radians(TRAVEL_DEG))}
COMP_Z = (-0.30, -0.02)
COIL_R = [(0.80, -0.21), (1.54, -0.49), (1.54, -0.385), (0.80, -0.105)]
COIL_L = [(v, -w) for v, w in reversed(COIL_R)]
TRAPEZOID = [(0.80, -0.21), (1.54, -0.49), (1.54, 0.49), (0.80, 0.21)]
SHELL = [[0.20, 0], [0.20, 0.12], [0.66, 0.12], [0.72, 0.09], [0.74, 0.0]]


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """🎯️ Rounds a number to micrometres for the document."""
    return round(v + 0.0, 6)


def loc(bone, x, y, z):
    """📍️ The bone-local point of a world point at rest (bones resting with angle 0)."""
    o = BONES[bone]
    return [r6(x - o[0]), r6(y - o[1]), r6(z - o[2])]


def base(sid, bone, mat, role, tone, **extra):
    """🧱️ The common members of a solid."""
    d = {"id": sid, "bone": bone, "material": mat, "role": role, "tone": tone}
    d.update(extra)
    return d


def box(sid, bone, mat, role, tone, x0, x1, y0, y1, z0, z1, **extra):
    """📦️ A box given by its world bounds at rest."""
    d = base(sid, bone, mat, role, tone, **extra)
    d.update({"kind": "box", "size": [r6(x1 - x0), r6(y1 - y0), r6(z1 - z0)], "transform": {"translation": loc(bone, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)}})
    return d


def cyl(sid, bone, mat, role, tone, axis, a0, a1, r, p, q, **extra):
    """🛢️ A solid cylinder along world `axis` from `a0` to `a1` of radius `r`; (p, q) are the two other world coordinates in x, y, z order."""
    d = base(sid, bone, mat, role, tone, **extra)
    k = "xyz".index(axis)
    world = [p, q]
    world.insert(k, 0.0)
    o = loc(bone, *world)
    o[k] = 0.0
    b = BONES[bone][k]
    vec = [0, 0, 0]
    vec[k] = 1
    d.update({"kind": "revolve", "profile": [[r6(a0 - b), 0], [r6(a0 - b), r], [r6(a1 - b), r], [r6(a1 - b), 0]], "axis": vec, "origin": o})
    return d


def turned(sid, bone, mat, role, tone, profile, x, z, **extra):
    """🏺️ A body of revolution about the vertical through world (x, z); `profile` is [bone-local height, radius]."""
    d = base(sid, bone, mat, role, tone, **extra)
    o = loc(bone, x, 0, z)
    o[1] = 0.0
    d.update({"kind": "revolve", "profile": [[r6(a), r6(b)] for a, b in profile], "axis": [0, 1, 0], "origin": o})
    return d


def ring(sid, bone, mat, role, tone, y0, y1, r0, r1, x, **extra):
    """⭕️ A ring about the vertical through world (x, 0) between world heights `y0` and `y1` as a closed-loop revolve."""
    b = BONES[bone][1]
    return turned(sid, bone, mat, role, tone, [[y0 - b, r0], [y0 - b, r1], [y1 - b, r1], [y1 - b, r0], [y0 - b, r0]], x, 0.0, **extra)


def ext(sid, bone, mat, role, tone, plane, profile, frm, to, holes=None, **extra):
    """🧊️ An extrude in bone-local profile coordinates."""
    d = base(sid, bone, mat, role, tone, **extra)
    d.update({"kind": "extrude", "plane": plane, "profile": [[r6(a), r6(b)] for a, b in profile], "from": r6(frm), "to": r6(to)})
    if holes:
        d["holes"] = [[[r6(a), r6(b)] for a, b in h] for h in holes]
    return d


def circle_pts(ca, cb, r, n=32):
    """🔵️ A polygon of `n` points on a circle."""
    return [(ca + r * math.cos(2 * math.pi * k / n), cb + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def ref(sid, of, **extra):
    """🔗️ A reference to a body solid."""
    d = {"id": sid, "of": of}
    d.update(extra)
    return d


def shp(sid, bone, role, filled, tone, geom, region=None, regions=None, material=None, hatch=None, pen=None, solid=None):
    """✏️ A 2D shape; its paint order `z` is set by its place in the view list."""
    d = {"id": sid, "bone": bone, "role": role, "z": 0, "filled": filled, "tone": tone}
    if region:
        d["region"] = region
    if regions:
        d["regions"] = regions
    if material:
        d["material"] = material
    if hatch:
        d["hatch"] = hatch
    if pen:
        d["penMm"] = pen
    d.update(geom)
    if solid:
        d["solid"] = solid
    return d


def erect(bone, x0, x1, y0, y1):
    """📐️ An elevation rectangle from world bounds."""
    o = BONES[bone]
    return {"kind": "rect", "x": r6(x0 - o[0]), "y": r6(y0 - o[1]), "w": r6(x1 - x0), "h": r6(y1 - y0)}


def wrect(a0, a1, b0, b1):
    """📐️ A front (z, y) or plan (x, z) rectangle in world rest coordinates."""
    return {"kind": "rect", "x": r6(a0), "y": r6(b0), "w": r6(a1 - a0), "h": r6(b1 - b0)}


def wpoly(pts):
    """🔷️ A front or plan polygon in world rest coordinates."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in pts], "closed": True}


def ell(cx, cy, r):
    """⭕️ A circle in world rest coordinates."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(r), "ry": r6(r)}


def ring_d(cx, cy, r):
    """〰️ The path of one circle ring."""
    return f"M {r6(cx + r)} {r6(cy)} A {r6(r)} {r6(r)} 0 1 0 {r6(cx - r)} {r6(cy)} A {r6(r)} {r6(r)} 0 1 0 {r6(cx + r)} {r6(cy)} Z"


def rect_d(a0, a1, b0, b1):
    """〰️ The path of one rectangle ring."""
    return f"M {r6(a0)} {r6(b0)} L {r6(a1)} {r6(b0)} L {r6(a1)} {r6(b1)} L {r6(a0)} {r6(b1)} Z"


def path(d):
    """〰️ A path geometry."""
    return {"kind": "path", "d": d}


def number(lst):
    """🔢️ Sets the paint order of a view list: later is nearer."""
    for k, s in enumerate(lst):
        s["z"] = k + 1
    return lst


def E(sid, bone, role, tone, x0, x1, y0, y1, region, mat, **kw):
    """🖼️ A filled elevation rectangle from world bounds."""
    return shp(sid, bone, role, True, tone, erect(bone, x0, x1, y0, y1), region=region, material=mat, **kw)


def W(sid, bone, role, tone, a0, a1, b0, b1, region, mat, **kw):
    """🖼️ A filled front or plan rectangle in world rest coordinates."""
    return shp(sid, bone, role, True, tone, wrect(a0, a1, b0, b1), region=region, material=mat, **kw)


def panel_solid_shape(tone=0.7, t=0.025):
    """🚪️ The removed service panel as a solid shape for front and plan: its side profile swept across the unit."""
    return shp("service-panel", "service-panel", "body", True, tone, {"kind": "rect", "x": 0, "y": 0, "w": 0.62, "h": t}, region="service-panel", material="powder-coat-faded", solid={"kind": "extruded", "sweep": "w", "z0": -0.46, "z1": 0.46})


def thermal_refs(body, regions):
    """🌡️ The thermal references of a body list by the region of each solid's id prefix."""
    out = []
    for s in body:
        key = next(k for k in sorted(regions, key=len, reverse=True) if s["id"].startswith(k))
        out.append(ref(f"th-{s['id']}", s["id"], region=regions[key]))
    return out


def emitters(t):
    """💨️ The outlet patches of the two fan jets, `t` thick, flush with the top of the cowls."""
    out = []
    for name, x in (("front", 0.5), ("rear", -0.5)):
        out.append(turned(f"outlet-warm-air-jet-{name}", "unit", "coated-wire", "detail", 0.2, [[1.70 - t, 0], [1.70 - t, 0.35], [1.70, 0.35], [1.70, 0]], x, 0.0, tags=[f"warm-air-jet-{name}"], region="fans"))
    return out


def posts(s, y0=0.28, y1=0.94):
    """🏛️ The four corner posts of the casing frame, `s` square."""
    out = []
    for nm, (x0, x1), (z0, z1) in (("rear-right", (-1.0, -1.0 + s), (-0.50, -0.50 + s)), ("rear-left", (-1.0, -1.0 + s), (0.50 - s, 0.50)), ("front-right", (1.0 - s, 1.0), (-0.50, -0.50 + s)), ("front-left", (1.0 - s, 1.0), (0.50 - s, 0.50))):
        out.append(box(f"post-{nm}", "unit", "galvanised-steel", "body", 0.4, x0, x1, y0, y1, z0, z1, member="unit", part="member"))
    return out


def ties(s):
    """🪜️ The two cross ties of the casing frame under the V ends, `s` high and deep."""
    return [box(f"tie-{nm}", "unit", "galvanised-steel", "body", 0.4, x0, x1, 0.94 - s, 0.94, -0.50, 0.50, member="unit", part="member") for nm, x0, x1 in (("rear", -0.98, -0.98 + max(s, 0.06)), ("front", 0.98 - max(s, 0.06), 0.98))]


def masses(r):
    """⚖️ The mass markers: one in each bearer, one in each pair of isolators, one at the centre of mass of the unit and a flat one in the panel."""
    out = []
    for sid, bone, (x, y), radii in (("mass-bearer-rear", "bearers", (0.07, 0.07), [r, r, r]), ("mass-bearer-front", "bearers", (1.27, 0.07), [r, r, r]), ("mass-unit", "unit", (1.05, 0.62), [r, r, r]), ("mass-isolators-rear", "isolators", (0.15, 0.065), [r, r, r]), ("mass-isolators-front", "isolators", (1.85, 0.065), [r, r, r]), ("mass-service-panel", "service-panel", (0.31, 0.0125), [r, 0.0375 if r > 0.06 else 0.0125, r])):
        d = base(sid, bone, "galvanised-steel", "body", 0.2, member=bone, part="mass")
        d.update({"kind": "ellipsoid", "radii": radii, "transform": {"translation": [x, y, 0]}})
        out.append(d)
    return out


def bearers_body():
    """🪵️ The two squared-timber bearers."""
    return [box("bearer-rear", "bearers", "bearer-softwood", "body", 0.5, -0.67, -0.53, 0, 0.14, -0.60, 0.60), box("bearer-front", "bearers", "bearer-softwood", "body", 0.5, 0.53, 0.67, 0, 0.14, -0.60, 0.60)]


def rails(holes):
    """🛤️ The two base rails, with the lifting holes where the scale shows them."""
    out = []
    for side, z0, z1 in (("r", -0.50, -0.44), ("l", 0.44, 0.50)):
        hs = [circle_pts(0.25, 0.07, 0.025, 24), circle_pts(1.75, 0.07, 0.025, 24)] if holes else None
        out.append(ext(f"rail-{side}", "unit", "galvanised-steel", "body", 0.38, "xy", [(0, 0), (2.0, 0), (2.0, 0.14), (0, 0.14)], z0, z1, holes=hs))
    return out


def cross_rails():
    """🛤️ The two end cross rails of the base frame."""
    return [box("cross-rail-rear", "unit", "galvanised-steel", "body", 0.38, -1.0, -0.94, 0.14, 0.28, -0.44, 0.44), box("cross-rail-front", "unit", "galvanised-steel", "body", 0.38, 0.94, 1.0, 0.14, 0.28, -0.44, 0.44)]


def coils():
    """🌬️ The two inclined condenser coils of the V."""
    return [ext("coil-r", "unit", "aluminium-fins", "detail", 0.3, "yz", COIL_R, 0.08, 1.92), ext("coil-l", "unit", "aluminium-fins", "detail", 0.3, "yz", COIL_L, 0.08, 1.92)]


def end_panels(t):
    """🔺️ The two trapezoid end panels of the V, `t` thick."""
    return [ext("end-panel-rear", "unit", "powder-coat-faded", "body", 0.62, "yz", TRAPEZOID, 0.02, 0.02 + t), ext("end-panel-front", "unit", "powder-coat-faded", "body", 0.62, "yz", TRAPEZOID, 1.98 - t, 1.98)]


def fan_deck(holes):
    """🕳️ The fan deck, with the two fan openings where the scale shows them."""
    hs = [[(w, u) for u, w in circle_pts(0.5, 0, 0.37, 48)], [(w, u) for u, w in circle_pts(1.5, 0, 0.37, 48)]] if holes else None
    return ext("fan-deck", "unit", "powder-coat-faded", "body", 0.58, "zx", [(-0.50, 0), (0.50, 0), (0.50, 2.0), (-0.50, 2.0)], 1.54, 1.58, holes=hs)


def stubs(x0, r):
    """🚰️ The two chilled-water stubs at the rear end from `x0` to the casing."""
    return [cyl("water-stub-supply", "unit", "steel-pipe", "detail", 0.42, "x", x0, -1.0, r, 0.45, 0.30), cyl("water-stub-return", "unit", "steel-pipe", "detail", 0.42, "x", x0, -1.0, r, 0.75, 0.30)]


def panel_body(t=0.025, **extra):
    """🚪️ The removed end panel lying flat on the yard floor under the unit."""
    d = base("service-panel", "service-panel", "powder-coat-faded", "body", 0.7, **extra)
    d.update({"kind": "box", "size": [0.62, t, 0.92], "transform": {"translation": [0.31, t / 2, 0]}})
    return d


def blade_polys(cx):
    """🌀️ The plan outlines of the five pitched blades of the fan at world x `cx`: radial 70..350 mm, chord 150 mm at 25 degrees."""
    half = 0.075 * math.cos(math.radians(25)) + 0.002 * math.sin(math.radians(25))
    out = []
    for k in range(5):
        t = 2 * math.pi * k / 5
        pts = []
        for v, w in [(0.07, -half), (0.35, -half), (0.35, half), (0.07, half)]:
            pts.append((cx - (v * math.cos(t) - w * math.sin(t)), v * math.sin(t) + w * math.cos(t)))
        out.append(pts)
    return out


def fan_solids(bone, thick):
    """🌀️ Hub and the five pitched sheet blades of one fan in the frame of its shaft."""
    hub = base(f"{bone}-hub", bone, "painted-steel", "detail", 0.15)
    hub.update({"kind": "revolve", "profile": [[-0.03, 0], [-0.03, 0.07], [0.02, 0.07], [0.02, 0]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    q = [0, r6(math.sin(math.radians(12.5))), 0, r6(math.cos(math.radians(12.5)))]
    blades = base(f"{bone}-blades", bone, "painted-steel", "detail", 0.2, sheet=True)
    blades.update({"kind": "box", "size": [thick, 0.28, 0.15], "transform": {"rotation": q, "translation": [-0.005, 0.21, 0]}, "repeat": {"count": 5, "rotationAxis": [1, 0, 0], "rotationRad": r6(2 * math.pi / 5), "origin": [0, 0, 0]}})
    return [hub, blades]


def arms(count, name, x):
    """🕸️ The radial guard wires of one fan that carry the motor: `count` wires of 4 mm from the motor to the cowl."""
    d = base(f"fanguard-spokes-{name}", "unit", "coated-wire", "detail", 0.2, slender=True)
    d.update({"kind": "capsule", "p0": loc("unit", x + 0.05, 1.834, 0), "p1": loc("unit", x + 0.37, 1.834, 0), "r0": 0.002, "r1": 0.002, "repeat": {"count": count, "rotationAxis": [0, 1, 0], "rotationRad": r6(2 * math.pi / count), "origin": loc("unit", x, 1.834, 0)}})
    return d


def spokes_d(cx, count):
    """〰️ The plan strokes of the radial guard wires of one fan."""
    return " ".join(f"M {r6(cx + 0.05 * math.cos(k * 2 * math.pi / count))} {r6(0.05 * math.sin(k * 2 * math.pi / count))} L {r6(cx + 0.37 * math.cos(k * 2 * math.pi / count))} {r6(0.37 * math.sin(k * 2 * math.pi / count))}" for k in range(count))


REGIONS_BY_PREFIX = {"bearer": "bearers", "iso": "isolators", "rail": "base-frame", "cross-rail": "base-frame", "rear-casing": "casing", "bay": "casing", "lower": "casing", "end-panel": "casing", "fan-deck": "casing", "top": "casing", "cowl": "casing", "type-plate": "casing", "cable-stub": "casing", "hx-bracket": "casing", "guard-wires": "casing", "coil": "coil", "dented-fins": "coil", "compressor": "compressors", "comp-feet": "compressors", "terminal-box": "compressors", "suction-header": "compressors", "evaporator": "evaporator", "fanguard": "fans", "motor": "fans", "fan-front": "fans", "fan-rear": "fans", "fan-drum": "fans", "water-stub": "water-connections", "stub-cap": "water-connections", "service-panel": "service-panel"}


def scale50():
    """🔍️ The 1:50 model: bearers, the four spring isolators part by part, base rails with lifting holes, the casing panel by panel with the open service bay, both scroll compressors with feet, terminal boxes and suction header, the insulated plate evaporator, the V of two coils with guard wires, end panels, fan deck, cowls, guards, motors, hubs and blades, capped stubs, cut cable, type plate and dented fins."""
    body = bearers_body()
    for side, z in (("r", -0.47), ("l", 0.47)):
        parts = [
            box(f"iso-plate-{side}", "isolators", "galvanised-steel", "detail", 0.35, -0.93, -0.77, 0.02, 0.03, z - 0.05, z + 0.05),
            cyl(f"iso-spring-{side}", "isolators", "painted-steel", "detail", 0.2, "y", 0.03, 0.115, 0.035, -0.85, z),
            box(f"iso-cap-{side}", "isolators", "galvanised-steel", "detail", 0.35, -0.91, -0.79, 0.115, 0.125, z - 0.05, z + 0.05),
            cyl(f"iso-stud-{side}", "isolators", "galvanised-steel", "detail", 0.3, "y", 0.125, 0.14, 0.012, -0.85, z),
        ]
        for p in parts:
            p["repeat"] = {"count": 2, "translation": [1.7, 0, 0]}
        body += parts
    body += rails(True) + cross_rails()
    body += [
        box("rear-casing", "unit", "powder-coat-faded", "body", 0.62, -1.0, 0.40, 0.28, 0.94, -0.50, 0.50),
        box("bay-floor", "unit", "galvanised-steel", "body", 0.4, 0.40, 1.0, 0.28, 0.30, -0.50, 0.50),
        box("bay-roof", "unit", "powder-coat-faded", "body", 0.6, 0.40, 1.0, 0.92, 0.94, -0.50, 0.50),
        box("bay-wall-r", "unit", "powder-coat-faded", "body", 0.62, 0.40, 1.0, 0.30, 0.92, -0.50, -0.48),
        box("bay-wall-l", "unit", "powder-coat-faded", "body", 0.62, 0.40, 1.0, 0.30, 0.92, 0.48, 0.50),
        box("bay-post-r", "unit", "powder-coat-faded", "body", 0.6, 0.96, 1.0, 0.30, 0.92, -0.48, -0.44),
        box("bay-post-l", "unit", "powder-coat-faded", "body", 0.6, 0.96, 1.0, 0.30, 0.92, 0.44, 0.48),
    ]
    for k, z in enumerate(COMP_Z):
        body += [
            box(f"comp-feet-{k + 1}", "unit", "painted-steel", "detail", 0.2, 0.60, 0.84, 0.30, 0.34, z - 0.12, z + 0.12),
            turned(f"compressor-{k + 1}", "unit", "painted-steel", "body", 0.14, SHELL, 0.72, z),
            box(f"terminal-box-{k + 1}", "unit", "painted-steel", "detail", 0.25, 0.83, 0.90, 0.55, 0.65, z - 0.05, z + 0.05),
        ]
    body += [
        cyl("suction-header", "unit", "copper-oxidised", "detail", 0.45, "z", COMP_Z[0], COMP_Z[1], 0.017, 0.855, 0.76),
        box("hx-bracket", "unit", "galvanised-steel", "detail", 0.4, 0.62, 0.81, 0.30, 0.34, 0.14, 0.42),
        box("evaporator", "unit", "elastomer-foam", "body", 0.1, 0.62, 0.81, 0.34, 0.90, 0.14, 0.42),
    ]
    body += coils() + end_panels(0.06)
    n = (-0.354, -0.935)
    for side, sgn in (("r", 1), ("l", -1)):
        w = base(f"guard-wires-{side}", "unit", "coated-wire", "detail", 0.2, slender=True)
        y, z = 0.94 + 0.74 / 8 + 0.002 * n[0], (-0.21 - 0.28 / 8 + 0.002 * n[1]) * sgn
        w.update({"kind": "capsule", "p0": loc("unit", -0.92, y, z), "p1": loc("unit", 0.92, y, z), "r0": 0.002, "r1": 0.002, "repeat": {"count": 7, "translation": [0, r6(0.74 / 8), r6(-0.28 / 8 * sgn)]}})
        body.append(w)
    p = lambda t: (0.80 + 0.74 * t, -0.21 - 0.28 * t)
    body.append(ext("dented-fins", "unit", "aluminium-fins", "texture", 0.15, "yz", [p(0.35), p(0.60), (p(0.60)[0] + 0.002 * n[0], p(0.60)[1] + 0.002 * n[1]), (p(0.35)[0] + 0.002 * n[0], p(0.35)[1] + 0.002 * n[1])], 1.25, 1.55, texture=True))
    body.append(fan_deck(True))
    for name, x in (("front", 0.5), ("rear", -0.5)):
        body.append(ring(f"cowl-{name}", "unit", "powder-coat-faded", "body", 0.55, 1.72, 1.84, 0.37, 0.40, x))
        for k, r in enumerate((0.12, 0.20, 0.28)):
            body.append(ring(f"fanguard-hoop-{name}-{k + 1}", "unit", "coated-wire", "detail", 0.2, 1.832, 1.836, r - 0.002, r + 0.002, x, slender=True))
        body.append(arms(8, name, x))
        body.append(cyl(f"motor-{name}", "unit", "painted-steel", "detail", 0.1, "y", 1.74, 1.832, 0.09, x, 0.0))
    body += stubs(-1.08, 0.030)
    body += [
        cyl("stub-cap-supply", "unit", "pe-cap", "detail", 0.25, "x", -1.10, -1.08, 0.036, 0.45, 0.30),
        cyl("stub-cap-return", "unit", "pe-cap", "detail", 0.25, "x", -1.10, -1.08, 0.036, 0.75, 0.30),
        cyl("cable-stub", "unit", "rubber-cable", "detail", 0.12, "x", -1.10, -1.0, 0.016, 0.60, -0.30),
        box("type-plate", "unit", "aluminium-fins", "texture", 0.8, -0.30, -0.14, 0.70, 0.80, -0.502, -0.50, texture=True),
    ]
    body += fan_solids("fan-front", 0.004) + fan_solids("fan-rear", 0.004)
    body.append(panel_body())
    th = thermal_refs(body, REGIONS_BY_PREFIX) + emitters(0.008)
    st = [ref(f"m-{s['id']}", s["id"], member="bearers", part="member") for s in body if s["bone"] == "bearers"]
    st += [ref(f"m-iso-spring-{s}", f"iso-spring-{s}", member="isolators", part="member") for s in "rl"] + [ref(f"j-iso-stud-{s}", f"iso-stud-{s}", member="isolators", part="joint") for s in "rl"]
    st += [ref(f"m-{i}", i, member="unit", part="member") for i in ("rail-r", "rail-l", "cross-rail-rear", "cross-rail-front", "end-panel-rear", "end-panel-front", "fan-deck")]
    st += posts(0.04) + ties(0.04) + [ref("m-service-panel", "service-panel", member="service-panel", part="member")] + masses(0.03)
    return body, th, st


def scale100():
    """🔍️ The 1:100 model: isolators as spring on plate, plain compressor shells standing on the bay floor, evaporator with its bracket, guard reduced to four carrying wires, no hoops, coil wires, plate or fin patch."""
    body = bearers_body()
    for side, z in (("r", -0.46), ("l", 0.46)):
        parts = [box(f"iso-plate-{side}", "isolators", "galvanised-steel", "detail", 0.35, -0.93, -0.77, 0.02, 0.035, z - 0.04, z + 0.04), cyl(f"iso-spring-{side}", "isolators", "painted-steel", "detail", 0.2, "y", 0.035, 0.14, 0.04, -0.85, z)]
        for p in parts:
            p["repeat"] = {"count": 2, "translation": [1.7, 0, 0]}
        body += parts
    body += rails(True) + cross_rails()
    body += [
        box("rear-casing", "unit", "powder-coat-faded", "body", 0.62, -1.0, 0.40, 0.28, 0.94, -0.50, 0.50),
        box("bay-floor", "unit", "galvanised-steel", "body", 0.4, 0.40, 1.0, 0.28, 0.30, -0.50, 0.50),
        box("bay-roof", "unit", "powder-coat-faded", "body", 0.6, 0.40, 1.0, 0.92, 0.94, -0.50, 0.50),
        ext("bay-wall-r", "unit", "powder-coat-faded", "body", 0.62, "zx", [(-0.50, 1.40), (-0.48, 1.40), (-0.48, 1.96), (-0.44, 1.96), (-0.44, 2.0), (-0.50, 2.0)], 0.16, 0.78),
        ext("bay-wall-l", "unit", "powder-coat-faded", "body", 0.62, "zx", [(0.50, 1.40), (0.50, 2.0), (0.44, 2.0), (0.44, 1.96), (0.48, 1.96), (0.48, 1.40)], 0.16, 0.78),
    ]
    for k, z in enumerate(COMP_Z):
        body += [cyl(f"compressor-{k + 1}", "unit", "painted-steel", "body", 0.14, "y", 0.30, 0.87, 0.12, 0.72, z), box(f"terminal-box-{k + 1}", "unit", "painted-steel", "detail", 0.25, 0.83, 0.90, 0.55, 0.65, z - 0.05, z + 0.05)]
    body.append(box("evaporator", "unit", "elastomer-foam", "body", 0.1, 0.62, 0.81, 0.30, 0.90, 0.14, 0.42))
    body += coils() + end_panels(0.06) + [fan_deck(True)]
    for name, x in (("front", 0.5), ("rear", -0.5)):
        body.append(ring(f"cowl-{name}", "unit", "powder-coat-faded", "body", 0.55, 1.72, 1.84, 0.37, 0.40, x))
        body.append(arms(4, name, x))
        body.append(cyl(f"motor-{name}", "unit", "painted-steel", "detail", 0.1, "y", 1.74, 1.832, 0.09, x, 0.0))
    body += stubs(-1.10, 0.033)
    body.append(cyl("cable-stub", "unit", "rubber-cable", "detail", 0.12, "x", -1.10, -1.0, 0.016, 0.60, -0.30))
    body += fan_solids("fan-front", 0.004) + fan_solids("fan-rear", 0.004)
    body.append(panel_body())
    th = thermal_refs(body, REGIONS_BY_PREFIX) + emitters(0.015)
    st = [ref(f"m-{s['id']}", s["id"], member="bearers", part="member") for s in body if s["bone"] == "bearers"]
    st += [ref(f"m-iso-spring-{s}", f"iso-spring-{s}", member="isolators", part="member") for s in "rl"]
    st += [ref(f"m-{i}", i, member="unit", part="member") for i in ("rail-r", "rail-l", "cross-rail-rear", "cross-rail-front", "end-panel-rear", "end-panel-front", "fan-deck")]
    st += posts(0.05) + ties(0.05) + [ref("m-service-panel", "service-panel", member="service-panel", part="member")] + masses(0.04)
    return body, th, st


BAY_RING = [(0.14, -0.50), (0.80, -0.50), (0.80, 0.50), (0.14, 0.50)]
BAY_HOLE = [(0.16, -0.44), (0.78, -0.44), (0.78, 0.44), (0.16, 0.44)]


def scale200():
    """🔍️ The 1:200 model: isolators as blocks, plain rails, the service bay as one open shell with two shells and the evaporator inside, closed deck, cowl and fan as one drum, the stubs with their caps as two plain pipes."""
    body = bearers_body()
    for side, z in (("r", -0.45), ("l", 0.45)):
        b = box(f"iso-block-{side}", "isolators", "painted-steel", "detail", 0.25, -0.90, -0.80, 0.02, 0.14, z - 0.05, z + 0.05)
        b["repeat"] = {"count": 2, "translation": [1.7, 0, 0]}
        body.append(b)
    body += rails(False) + cross_rails()
    body += [
        box("rear-casing", "unit", "powder-coat-faded", "body", 0.62, -1.0, 0.40, 0.28, 0.94, -0.50, 0.50),
        ext("bay-shell", "unit", "powder-coat-faded", "body", 0.62, "yz", BAY_RING, 1.40, 2.0, holes=[BAY_HOLE]),
    ]
    for k, z in enumerate(COMP_Z):
        body.append(cyl(f"compressor-{k + 1}", "unit", "painted-steel", "body", 0.14, "y", 0.30, 0.87, 0.12, 0.72, z))
    body.append(box("evaporator", "unit", "elastomer-foam", "body", 0.1, 0.62, 0.81, 0.30, 0.90, 0.14, 0.42))
    body += coils() + end_panels(0.06) + [fan_deck(False)]
    for name, x in (("front", 0.5), ("rear", -0.5)):
        body.append(cyl(f"fan-drum-{name}", "unit", "powder-coat-faded", "body", 0.5, "y", 1.72, 1.84, 0.40, x, 0.0))
    body += stubs(-1.10, 0.033)
    body.append(panel_body(sheet=True))
    th = thermal_refs(body, REGIONS_BY_PREFIX) + emitters(0.03)
    st = [ref(f"m-{s['id']}", s["id"], member="bearers", part="member") for s in body if s["bone"] == "bearers"]
    st += [ref(f"m-iso-block-{s}", f"iso-block-{s}", member="isolators", part="member") for s in "rl"]
    st += [ref(f"m-{i}", i, member="unit", part="member") for i in ("rail-r", "rail-l", "cross-rail-rear", "cross-rail-front", "end-panel-rear", "end-panel-front", "fan-deck")]
    st += posts(0.06) + ties(0.06) + [ref("m-service-panel", "service-panel", member="service-panel", part="member")] + masses(0.05)
    return body, th, st


TOP_500 = [(0.80, -0.21), (1.54, -0.49), (1.54, -0.50), (1.58, -0.50), (1.58, 0.50), (1.54, 0.50), (1.54, 0.49), (0.80, 0.21)]
BAY_RING_500 = [(0.0, -0.50), (0.80, -0.50), (0.80, 0.50), (0.0, 0.50)]


def scale500():
    """🔍️ The 1:500 model: bearers, four isolator blocks, the base frame and the closed casing as one block, the open bay as one shell with two shells and the evaporator, the V with its deck as one prism, two fan drums and one widened stub block."""
    body = bearers_body()
    for side, z in (("r", -0.45), ("l", 0.45)):
        b = box(f"iso-block-{side}", "isolators", "painted-steel", "detail", 0.25, -0.90, -0.80, 0.02, 0.14, z - 0.05, z + 0.05)
        b["repeat"] = {"count": 2, "translation": [1.7, 0, 0]}
        body.append(b)
    body += [
        box("lower-block", "unit", "powder-coat-faded", "body", 0.62, -1.0, 0.40, 0.14, 0.94, -0.50, 0.50),
        ext("bay-shell", "unit", "powder-coat-faded", "body", 0.62, "yz", BAY_RING_500, 1.40, 2.0, holes=[BAY_HOLE]),
    ]
    for k, z in enumerate(COMP_Z):
        body.append(cyl(f"compressor-{k + 1}", "unit", "painted-steel", "body", 0.14, "y", 0.30, 0.87, 0.12, 0.72, z))
    body.append(box("evaporator", "unit", "elastomer-foam", "body", 0.1, 0.62, 0.81, 0.30, 0.90, 0.14, 0.42))
    body.append(ext("top-prism", "unit", "powder-coat-faded", "body", 0.5, "yz", TOP_500, 0.0, 2.0))
    for name, x in (("front", 0.5), ("rear", -0.5)):
        body.append(cyl(f"fan-drum-{name}", "unit", "powder-coat-faded", "body", 0.5, "y", 1.72, 1.84, 0.40, x, 0.0))
    body.append(box("water-stub-block", "unit", "steel-pipe", "body", 0.42, -1.10, -1.0, 0.40, 0.80, 0.25, 0.35))
    body.append(panel_body(sheet=True))
    keep = ("bearer", "iso", "compressor", "evaporator", "fan-drum", "water-stub", "service-panel")
    th = thermal_refs([s for s in body if s["id"].startswith(keep)], REGIONS_BY_PREFIX)
    th += [
        box("th-base-frame", "unit", "galvanised-steel", "body", 0.38, -1.0, 1.0, 0.14, 0.28, -0.50, 0.50, region="base-frame"),
        box("th-rear-casing", "unit", "powder-coat-faded", "body", 0.62, -1.0, 0.40, 0.28, 0.94, -0.50, 0.50, region="casing"),
        ext("th-bay-shell", "unit", "powder-coat-faded", "body", 0.62, "yz", [(0.14, -0.50), (0.80, -0.50), (0.80, 0.50), (0.14, 0.50)], 1.40, 2.0, holes=[[(0.215, -0.425), (0.725, -0.425), (0.725, 0.425), (0.215, 0.425)]], region="casing"),
        ext("th-coil-r", "unit", "aluminium-fins", "detail", 0.3, "yz", COIL_R, 0.075, 1.925, region="coil"),
        ext("th-coil-l", "unit", "aluminium-fins", "detail", 0.3, "yz", COIL_L, 0.075, 1.925, region="coil"),
        ext("th-end-panel-rear", "unit", "powder-coat-faded", "body", 0.62, "yz", TRAPEZOID, 0.0, 0.075, region="casing"),
        ext("th-end-panel-front", "unit", "powder-coat-faded", "body", 0.62, "yz", TRAPEZOID, 1.925, 2.0, region="casing"),
        box("th-fan-deck", "unit", "powder-coat-faded", "body", 0.58, -1.0, 1.0, 1.645, 1.72, -0.50, 0.50, region="casing"),
    ]
    th += emitters(0.075)
    st = [ref(f"m-{s['id']}", s["id"], member="bearers", part="member") for s in body if s["bone"] == "bearers"]
    st += [ref(f"m-iso-block-{s}", f"iso-block-{s}", member="isolators", part="member") for s in "rl"]
    st += [box(f"m-rail-{s}", "unit", "galvanised-steel", "body", 0.38, -1.0, 1.0, 0.14, 0.28, z0, z1, member="unit", part="member") for s, z0, z1 in (("r", -0.50, -0.42), ("l", 0.42, 0.50))]
    st += posts(0.08) + ties(0.08)
    st += [ext(f"m-end-frame-{nm}", "unit", "galvanised-steel", "body", 0.4, "yz", TRAPEZOID, a, b, member="unit", part="member") for nm, a, b in (("rear", 0.02, 0.10), ("front", 1.90, 1.98))]
    st.append(box("m-fan-deck", "unit", "galvanised-steel", "body", 0.4, -1.0, 1.0, 1.645, 1.72, -0.50, 0.50, member="unit", part="member"))
    st += [ref("m-service-panel", "service-panel", member="service-panel", part="member")] + masses(0.08)
    return body, th, st


PC, GS, AF, CW, PS = "powder-coat-faded", "galvanised-steel", "aluminium-fins", "coated-wire", "painted-steel"
RAIL_D = rect_d(0, 2.0, 0, 0.14) + " " + ring_d(0.25, 0.07, 0.025) + " " + ring_d(1.75, 0.07, 0.025)
TRAP_W = [(-0.21, 0.94), (0.21, 0.94), (0.49, 1.68), (-0.49, 1.68)]
BAY_FRAME_D = rect_d(-0.50, 0.50, 0.28, 0.94) + " " + rect_d(-0.44, 0.44, 0.30, 0.92)
DECK_D = rect_d(-1.0, 1.0, -0.50, 0.50) + " " + ring_d(-0.5, 0, 0.37) + " " + ring_d(0.5, 0, 0.37)
SHELL_W = lambda c: [(c - 0.12, 0.34), (c + 0.12, 0.34), (c + 0.12, 0.80), (c + 0.09, 0.86), (c, 0.88), (c - 0.09, 0.86), (c - 0.12, 0.80)]


def bearers_views(el, fr, pl):
    """🪵️ The bearers in the three views, the same squared timbers at every scale."""
    el += [E("bearer-rear", "bearers", "body", 0.5, -0.67, -0.53, 0, 0.14, "bearers", "bearer-softwood"), E("bearer-front", "bearers", "body", 0.5, 0.53, 0.67, 0, 0.14, "bearers", "bearer-softwood")]
    fr.append(W("bearer-front", "bearers", "body", 0.5, -0.60, 0.60, 0, 0.14, "bearers", "bearer-softwood"))
    pl += [W("bearer-rear", "bearers", "body", 0.5, -0.67, -0.53, -0.60, 0.60, "bearers", "bearer-softwood"), W("bearer-front", "bearers", "body", 0.5, 0.53, 0.67, -0.60, 0.60, "bearers", "bearer-softwood")]


def fan_plan(pl, hoops, spokes):
    """🌀️ The two fans seen from above through their guards."""
    for name, x in (("front", 0.5), ("rear", -0.5)):
        pl.append(shp(f"plenum-{name}", "unit", "detail", True, 0.12, ell(x, 0, 0.37), region="coil", material=AF))
        for k, pts in enumerate(blade_polys(x)):
            pl.append(shp(f"fan-{name}-blade-{k + 1}", f"fan-{name}", "detail", True, 0.2, wpoly(pts), region="fans", material=PS))
        pl.append(shp(f"fan-{name}-hub", f"fan-{name}", "detail", True, 0.15, ell(x, 0, 0.07), region="fans", material=PS))
    pl.append(shp("fan-deck", "unit", "body", True, 0.58, path(DECK_D), region="casing", material=PC))
    for name, x in (("front", 0.5), ("rear", -0.5)):
        pl.append(shp(f"cowl-{name}", "unit", "body", True, 0.55, path(ring_d(x, 0, 0.40) + " " + ring_d(x, 0, 0.37)), region="casing", material=PC))
        pl.append(shp(f"motor-{name}", "unit", "detail", True, 0.1, ell(x, 0, 0.09), region="fans", material=PS))
        for k, r in enumerate(hoops):
            pl.append(shp(f"fanguard-hoop-{name}-{k + 1}", "unit", "detail", False, 0.2, ell(x, 0, r), region="fans", material=CW, pen=0.13))
        pl.append(shp(f"fanguard-spokes-{name}", "unit", "detail", False, 0.2, path(spokes_d(x, spokes)), region="fans", material=CW, pen=0.13))


def front_order(fr):
    """🥞️ The paint order of a front view: the unit first, then the panel, the front bearer and the isolators, so that the bearer hides the panel lying behind it and the panel, once back on the service end, closes the bay."""
    rank = lambda sh: 1 if sh["id"] == "service-panel" else 2 if sh["id"] == "bearer-front" else 3 if sh["id"].startswith("iso-") else 0
    return sorted(fr, key=rank)


def behind_elev(el, motors):
    """🙈️ The parts behind the casing side and inside the cowls, drawn under them in the side view: compressor, evaporator and, where the scale has them, the fan motors."""
    el += [
        E("evaporator", "unit", "body", 0.1, 0.62, 0.81, 0.34, 0.90, "evaporator", "elastomer-foam"),
        E("compressor-1", "unit", "body", 0.14, 0.60, 0.84, 0.34, 0.88, "compressors", PS),
    ]
    if motors:
        el += [E("motor-rear", "unit", "detail", 0.1, -0.59, -0.41, 1.74, 1.832, "fans", PS), E("motor-front", "unit", "detail", 0.1, 0.41, 0.59, 1.74, 1.832, "fans", PS)]


def views50():
    """✏️ The 1:50 drawings: true views of the 1:50 model."""
    el, fr, pl = [], [], []
    pl.append(panel_solid_shape())
    fr.append(panel_solid_shape())
    bearers_views(el, fr, pl)
    el.append(E("service-panel", "service-panel", "body", 0.7, -0.31, 0.31, 0, 0.025, "service-panel", PC))
    for x, nm in ((-0.85, "rear"), (0.85, "front")):
        el += [
            E(f"iso-plate-{nm}", "isolators", "detail", 0.35, x - 0.08, x + 0.08, 0.02, 0.03, "isolators", GS),
            E(f"iso-spring-{nm}", "isolators", "detail", 0.2, x - 0.035, x + 0.035, 0.03, 0.115, "isolators", PS, hatch="coils"),
            E(f"iso-cap-{nm}", "isolators", "detail", 0.35, x - 0.06, x + 0.06, 0.115, 0.125, "isolators", GS),
            E(f"iso-stud-{nm}", "isolators", "detail", 0.3, x - 0.012, x + 0.012, 0.125, 0.14, "isolators", GS),
        ]
    for z, nm in ((-0.47, "r"), (0.47, "l")):
        fr += [
            W(f"iso-plate-{nm}", "isolators", "detail", 0.35, z - 0.05, z + 0.05, 0.02, 0.03, "isolators", GS),
            W(f"iso-spring-{nm}", "isolators", "detail", 0.2, z - 0.035, z + 0.035, 0.03, 0.115, "isolators", PS, hatch="coils"),
            W(f"iso-cap-{nm}", "isolators", "detail", 0.35, z - 0.05, z + 0.05, 0.115, 0.125, "isolators", GS),
            W(f"iso-stud-{nm}", "isolators", "detail", 0.3, z - 0.012, z + 0.012, 0.125, 0.14, "isolators", GS),
        ]
        for x, e in ((-0.85, "rear"), (0.85, "front")):
            pl.append(W(f"iso-plate-{nm}-{e}", "isolators", "detail", 0.35, x - 0.08, x + 0.08, z - 0.05, z + 0.05, "isolators", GS))
    behind_elev(el, True)
    el += [
        E("cable-stub", "unit", "detail", 0.12, -1.10, -1.0, 0.584, 0.616, "casing", "rubber-cable"),
        E("water-stub-supply", "unit", "detail", 0.42, -1.08, -1.0, 0.42, 0.48, "water-connections", "steel-pipe"),
        E("water-stub-return", "unit", "detail", 0.42, -1.08, -1.0, 0.72, 0.78, "water-connections", "steel-pipe"),
        E("stub-cap-supply", "unit", "detail", 0.25, -1.10, -1.08, 0.414, 0.486, "water-connections", "pe-cap"),
        E("stub-cap-return", "unit", "detail", 0.25, -1.10, -1.08, 0.714, 0.786, "water-connections", "pe-cap"),
        shp("rail-r", "unit", "body", True, 0.38, path(RAIL_D), region="base-frame", material=GS),
        E("rear-casing", "unit", "body", 0.62, -1.0, 0.40, 0.28, 0.94, "casing", PC),
        E("bay-wall-r", "unit", "body", 0.62, 0.40, 1.0, 0.28, 0.94, "casing", PC),
        shp("door-seams", "unit", "texture", False, 0.4, path("M 0.3 0.18 L 0.3 0.76 L 0.9 0.76 L 0.9 0.18 Z M 1.4 0.14 L 1.4 0.8"), region="casing"),
        shp("main-switch", "unit", "texture", False, 0.3, {"kind": "ellipse", "cx": 0.82, "cy": 0.5, "rx": 0.03, "ry": 0.03}, region="casing"),
        E("type-plate", "unit", "texture", 0.8, -0.30, -0.14, 0.70, 0.80, "casing", AF),
        E("end-panel-rear", "unit", "body", 0.62, -0.98, -0.92, 0.94, 1.68, "casing", PC),
        E("end-panel-front", "unit", "body", 0.62, 0.92, 0.98, 0.94, 1.68, "casing", PC),
        E("coil-r", "unit", "detail", 0.3, -0.92, 0.92, 0.94, 1.68, "coil", AF, hatch="fins"),
        E("dented-fins", "unit", "texture", 0.15, 0.25, 0.55, 1.199, 1.384, "coil", AF),
        shp("guard-wires-r", "unit", "texture", False, 0.2, path(" ".join(f"M 0.08 {r6(0.80 + 0.0925 * k - 0.0007)} L 1.92 {r6(0.80 + 0.0925 * k - 0.0007)}" for k in range(1, 8))), region="casing", material=CW, pen=0.13),
        E("fan-deck", "unit", "body", 0.58, -1.0, 1.0, 1.68, 1.72, "casing", PC),
        E("cowl-rear", "unit", "body", 0.55, -0.90, -0.10, 1.72, 1.84, "casing", PC),
        E("cowl-front", "unit", "body", 0.55, 0.10, 0.90, 1.72, 1.84, "casing", PC),
    ]
    fr += [
        W("rail-r", "unit", "body", 0.38, -0.50, -0.44, 0.14, 0.28, "base-frame", GS),
        W("rail-l", "unit", "body", 0.38, 0.44, 0.50, 0.14, 0.28, "base-frame", GS),
        W("cross-rail-front", "unit", "body", 0.38, -0.44, 0.44, 0.14, 0.28, "base-frame", GS),
        W("bay-bulkhead", "unit", "detail", 0.25, -0.44, 0.44, 0.30, 0.92, "casing", PC),
        W("hx-bracket", "unit", "detail", 0.4, 0.14, 0.42, 0.30, 0.34, "casing", GS),
        W("evaporator", "unit", "body", 0.1, 0.14, 0.42, 0.34, 0.90, "evaporator", "elastomer-foam"),
    ]
    for k, z in enumerate(COMP_Z):
        fr.append(W(f"comp-feet-{k + 1}", "unit", "detail", 0.2, z - 0.12, z + 0.12, 0.30, 0.34, "compressors", PS))
        fr.append(shp(f"compressor-{k + 1}", "unit", "body", True, 0.14, wpoly(SHELL_W(z)), region="compressors", material=PS))
    fr.append(W("suction-header", "unit", "detail", 0.45, COMP_Z[0], COMP_Z[1], 0.743, 0.777, "compressors", "copper-oxidised"))
    for k, z in enumerate(COMP_Z):
        fr.append(W(f"terminal-box-{k + 1}", "unit", "detail", 0.25, z - 0.05, z + 0.05, 0.55, 0.65, "compressors", PS))
    fr += [
        shp("bay-frame", "unit", "body", True, 0.62, path(BAY_FRAME_D), region="casing", material=PC),
        shp("end-panel-front", "unit", "body", True, 0.62, wpoly(TRAP_W), region="casing", material=PC),
        shp("coil-edges", "unit", "texture", False, 0.3, path("M -0.105 0.94 L -0.385 1.68 M 0.105 0.94 L 0.385 1.68"), region="coil"),
        W("fan-deck", "unit", "body", 0.58, -0.50, 0.50, 1.68, 1.72, "casing", PC),
        W("cowl-front", "unit", "body", 0.55, -0.40, 0.40, 1.72, 1.84, "casing", PC),
    ]
    pl += [
        W("cable-stub", "unit", "detail", 0.12, -1.10, -1.0, -0.316, -0.284, "casing", "rubber-cable"),
        W("water-stub-return", "unit", "detail", 0.42, -1.08, -1.0, 0.27, 0.33, "water-connections", "steel-pipe"),
        W("stub-cap-return", "unit", "detail", 0.25, -1.10, -1.08, 0.264, 0.336, "water-connections", "pe-cap"),
    ]
    fan_plan(pl, (0.12, 0.20, 0.28), 8)
    return number(el), number(front_order(fr)), number(pl)


def views100():
    """✏️ The 1:100 drawings: isolators as spring on plate, plain shells, guard as four wires, stubs with merged caps."""
    el, fr, pl = [], [], []
    pl.append(panel_solid_shape())
    fr.append(panel_solid_shape())
    bearers_views(el, fr, pl)
    el.append(E("service-panel", "service-panel", "body", 0.7, -0.31, 0.31, 0, 0.025, "service-panel", PC))
    for x, nm in ((-0.85, "rear"), (0.85, "front")):
        el += [E(f"iso-plate-{nm}", "isolators", "detail", 0.35, x - 0.08, x + 0.08, 0.02, 0.035, "isolators", GS), E(f"iso-spring-{nm}", "isolators", "detail", 0.2, x - 0.04, x + 0.04, 0.035, 0.14, "isolators", PS)]
    for z, nm in ((-0.46, "r"), (0.46, "l")):
        fr += [W(f"iso-plate-{nm}", "isolators", "detail", 0.35, z - 0.04, z + 0.04, 0.02, 0.035, "isolators", GS), W(f"iso-spring-{nm}", "isolators", "detail", 0.2, z - 0.04, z + 0.04, 0.035, 0.14, "isolators", PS)]
        for x, e in ((-0.85, "rear"), (0.85, "front")):
            pl.append(W(f"iso-plate-{nm}-{e}", "isolators", "detail", 0.35, x - 0.08, x + 0.08, z - 0.04, z + 0.04, "isolators", GS))
    behind_elev(el, True)
    el += [
        E("cable-stub", "unit", "detail", 0.12, -1.10, -1.0, 0.584, 0.616, "casing", "rubber-cable"),
        E("water-stub-supply", "unit", "detail", 0.42, -1.10, -1.0, 0.417, 0.483, "water-connections", "steel-pipe"),
        E("water-stub-return", "unit", "detail", 0.42, -1.10, -1.0, 0.717, 0.783, "water-connections", "steel-pipe"),
        shp("rail-r", "unit", "body", True, 0.38, path(RAIL_D), region="base-frame", material=GS),
        E("rear-casing", "unit", "body", 0.62, -1.0, 0.40, 0.28, 0.94, "casing", PC),
        E("bay-wall-r", "unit", "body", 0.62, 0.40, 1.0, 0.28, 0.94, "casing", PC),
        E("end-panel-rear", "unit", "body", 0.62, -0.98, -0.92, 0.94, 1.68, "casing", PC),
        E("end-panel-front", "unit", "body", 0.62, 0.92, 0.98, 0.94, 1.68, "casing", PC),
        E("coil-r", "unit", "detail", 0.3, -0.92, 0.92, 0.94, 1.68, "coil", AF, hatch="fins"),
        E("fan-deck", "unit", "body", 0.58, -1.0, 1.0, 1.68, 1.72, "casing", PC),
        E("cowl-rear", "unit", "body", 0.55, -0.90, -0.10, 1.72, 1.84, "casing", PC),
        E("cowl-front", "unit", "body", 0.55, 0.10, 0.90, 1.72, 1.84, "casing", PC),
    ]
    fr += [
        W("rail-r", "unit", "body", 0.38, -0.50, -0.44, 0.14, 0.28, "base-frame", GS),
        W("rail-l", "unit", "body", 0.38, 0.44, 0.50, 0.14, 0.28, "base-frame", GS),
        W("cross-rail-front", "unit", "body", 0.38, -0.44, 0.44, 0.14, 0.28, "base-frame", GS),
        W("bay-bulkhead", "unit", "detail", 0.25, -0.44, 0.44, 0.30, 0.92, "casing", PC),
        W("evaporator", "unit", "body", 0.1, 0.14, 0.42, 0.30, 0.90, "evaporator", "elastomer-foam"),
    ]
    for k, z in enumerate(COMP_Z):
        fr.append(W(f"compressor-{k + 1}", "unit", "body", 0.14, z - 0.12, z + 0.12, 0.30, 0.87, "compressors", PS))
        fr.append(W(f"terminal-box-{k + 1}", "unit", "detail", 0.3, z - 0.05, z + 0.05, 0.55, 0.65, "compressors", PS))
    fr += [
        shp("bay-frame", "unit", "body", True, 0.62, path(BAY_FRAME_D), region="casing", material=PC),
        shp("end-panel-front", "unit", "body", True, 0.62, wpoly(TRAP_W), region="casing", material=PC),
        W("fan-deck", "unit", "body", 0.58, -0.50, 0.50, 1.68, 1.72, "casing", PC),
        W("cowl-front", "unit", "body", 0.55, -0.40, 0.40, 1.72, 1.84, "casing", PC),
    ]
    pl += [
        W("cable-stub", "unit", "detail", 0.12, -1.10, -1.0, -0.316, -0.284, "casing", "rubber-cable"),
        W("water-stub-return", "unit", "detail", 0.42, -1.10, -1.0, 0.267, 0.333, "water-connections", "steel-pipe"),
    ]
    fan_plan(pl, (), 4)
    return number(el), number(front_order(fr)), number(pl)


LOWER_200 = ["casing"]


def views200():
    """✏️ The 1:200 drawings: isolator blocks, plain rails, casing, open bay with two shells and the evaporator, V, deck and two fan drums."""
    el, fr, pl = [], [], []
    pl.append(panel_solid_shape())
    fr.append(panel_solid_shape())
    bearers_views(el, fr, pl)
    el.append(E("service-panel", "service-panel", "body", 0.7, -0.31, 0.31, 0, 0.025, "service-panel", PC))
    for x, nm in ((-0.85, "rear"), (0.85, "front")):
        el.append(E(f"iso-block-{nm}", "isolators", "detail", 0.25, x - 0.05, x + 0.05, 0.02, 0.14, "isolators", PS))
    for z, nm in ((-0.45, "r"), (0.45, "l")):
        fr.append(W(f"iso-block-{nm}", "isolators", "detail", 0.25, z - 0.05, z + 0.05, 0.02, 0.14, "isolators", PS))
        for x, e in ((-0.85, "rear"), (0.85, "front")):
            pl.append(W(f"iso-block-{nm}-{e}", "isolators", "detail", 0.25, x - 0.05, x + 0.05, z - 0.05, z + 0.05, "isolators", PS))
    behind_elev(el, False)
    el += [
        E("water-stub-supply", "unit", "detail", 0.42, -1.10, -1.0, 0.417, 0.483, "water-connections", "steel-pipe"),
        E("water-stub-return", "unit", "detail", 0.42, -1.10, -1.0, 0.717, 0.783, "water-connections", "steel-pipe"),
        E("rail-r", "unit", "body", 0.38, -1.0, 1.0, 0.14, 0.28, "base-frame", GS),
        E("lower-casing", "unit", "body", 0.62, -1.0, 1.0, 0.28, 0.94, "casing", PC),
        E("end-panel-rear", "unit", "body", 0.62, -0.98, -0.92, 0.94, 1.68, "casing", PC),
        E("end-panel-front", "unit", "body", 0.62, 0.92, 0.98, 0.94, 1.68, "casing", PC),
        E("coil-r", "unit", "detail", 0.3, -0.92, 0.92, 0.94, 1.68, "coil", AF),
        E("fan-deck", "unit", "body", 0.58, -1.0, 1.0, 1.68, 1.72, "casing", PC),
        E("fan-drum-rear", "unit", "body", 0.5, -0.90, -0.10, 1.72, 1.84, "fans", PC),
        E("fan-drum-front", "unit", "body", 0.5, 0.10, 0.90, 1.72, 1.84, "fans", PC),
    ]
    fr += [
        W("rail-r", "unit", "body", 0.38, -0.50, -0.44, 0.14, 0.28, "base-frame", GS),
        W("rail-l", "unit", "body", 0.38, 0.44, 0.50, 0.14, 0.28, "base-frame", GS),
        W("cross-rail-front", "unit", "body", 0.38, -0.44, 0.44, 0.14, 0.28, "base-frame", GS),
        W("bay-bulkhead", "unit", "detail", 0.25, -0.44, 0.44, 0.30, 0.92, "casing", PC),
        W("evaporator", "unit", "body", 0.1, 0.14, 0.42, 0.30, 0.90, "evaporator", "elastomer-foam"),
    ]
    for k, z in enumerate(COMP_Z):
        fr.append(W(f"compressor-{k + 1}", "unit", "body", 0.14, z - 0.12, z + 0.12, 0.30, 0.87, "compressors", PS))
    fr += [
        shp("bay-shell", "unit", "body", True, 0.62, path(BAY_FRAME_D), region="casing", material=PC),
        shp("end-panel-front", "unit", "body", True, 0.62, wpoly(TRAP_W), region="casing", material=PC),
        W("fan-deck", "unit", "body", 0.58, -0.50, 0.50, 1.68, 1.72, "casing", PC),
        W("fan-drum-front", "unit", "body", 0.5, -0.40, 0.40, 1.72, 1.84, "fans", PC),
    ]
    pl += [
        W("water-stub-return", "unit", "detail", 0.42, -1.10, -1.0, 0.267, 0.333, "water-connections", "steel-pipe"),
        W("fan-deck", "unit", "body", 0.58, -1.0, 1.0, -0.50, 0.50, "casing", PC),
    ]
    for name, x in (("front", 0.5), ("rear", -0.5)):
        pl.append(shp(f"fan-drum-{name}", "unit", "body", True, 0.5, ell(x, 0, 0.40), region="fans", material=PC))
        pl.append(shp(f"fan-opening-{name}", "unit", "detail", False, 0.2, ell(x, 0, 0.30), region="fans", material=CW))
    return number(el), number(front_order(fr)), number(pl)


LOWER_500 = ["casing", "base-frame"]
TOP_500_REGIONS = ["casing", "coil"]


def views500():
    """✏️ The 1:500 drawings: the lower block with the open bay as two dark fields, the V prism with its deck, two fan drums, isolator blocks, the panel widened to 80 mm and the bearers nearest."""
    el, fr, pl = [], [], []
    pl.append(panel_solid_shape(t=0.08))
    fr.append(panel_solid_shape(t=0.08))
    el.append(E("service-panel", "service-panel", "body", 0.7, -0.31, 0.31, 0, 0.08, "service-panel", PC))
    for x, nm in ((-0.85, "rear"), (0.85, "front")):
        el.append(E(f"iso-block-{nm}", "isolators", "detail", 0.25, x - 0.05, x + 0.05, 0.02, 0.14, "isolators", PS))
    behind_elev(el, False)
    el += [
        shp("lower-block", "unit", "body", True, 0.62, erect("unit", -1.0, 1.0, 0.14, 0.94), regions=LOWER_500, material=PC),
        shp("top-prism", "unit", "body", True, 0.5, erect("unit", -1.0, 1.0, 0.94, 1.72), regions=TOP_500_REGIONS, material=PC),
        E("fan-drum-rear", "unit", "body", 0.5, -0.90, -0.10, 1.72, 1.84, "fans", PC),
        E("fan-drum-front", "unit", "body", 0.5, 0.10, 0.90, 1.72, 1.84, "fans", PC),
        E("bearer-rear", "bearers", "body", 0.5, -0.67, -0.53, 0, 0.14, "bearers", "bearer-softwood"),
        E("bearer-front", "bearers", "body", 0.5, 0.53, 0.67, 0, 0.14, "bearers", "bearer-softwood"),
        E("water-stub-block", "unit", "body", 0.42, -1.10, -1.0, 0.40, 0.80, "water-connections", "steel-pipe"),
    ]
    fr += [
        W("compressors", "unit", "body", 0.14, -0.44, 0.12, 0.30, 0.92, "compressors", PS),
        W("evaporator", "unit", "body", 0.08, 0.12, 0.44, 0.30, 0.92, "evaporator", "elastomer-foam"),
        shp("bay-shell", "unit", "body", True, 0.62, path(rect_d(-0.50, 0.50, 0.14, 0.94) + " " + rect_d(-0.44, 0.44, 0.30, 0.92)), regions=LOWER_500, material=PC),
        shp("top-prism", "unit", "body", True, 0.5, wpoly([(-0.21, 0.94), (0.21, 0.94), (0.49, 1.68), (0.50, 1.68), (0.50, 1.72), (-0.50, 1.72), (-0.50, 1.68), (-0.49, 1.68)]), regions=TOP_500_REGIONS, material=PC),
        W("fan-drum-front", "unit", "body", 0.5, -0.40, 0.40, 1.72, 1.84, "fans", PC),
        W("bearer-front", "bearers", "body", 0.5, -0.60, 0.60, 0, 0.14, "bearers", "bearer-softwood"),
    ]
    pl += [
        W("bearer-rear", "bearers", "body", 0.5, -0.67, -0.53, -0.60, 0.60, "bearers", "bearer-softwood"),
        W("bearer-front", "bearers", "body", 0.5, 0.53, 0.67, -0.60, 0.60, "bearers", "bearer-softwood"),
        shp("top-prism", "unit", "body", True, 0.5, wrect(-1.0, 1.0, -0.50, 0.50), regions=TOP_500_REGIONS, material=PC),
        W("water-stub-block", "unit", "body", 0.42, -1.10, -1.0, 0.25, 0.35, "water-connections", "steel-pipe"),
    ]
    for name, x in (("front", 0.5), ("rear", -0.5)):
        pl.append(shp(f"fan-drum-{name}", "unit", "body", True, 0.42, ell(x, 0, 0.40), region="fans", material=PC))
    return number(el), number(front_order(fr)), number(pl)


SUMMARY = T(
    "A used packaged air-cooled scroll chiller of about 50 kW cooling capacity as an HVAC reuse dealer offers it: 2.0 m long, 1.0 m wide and 1.7 m high on its two base rails, with a faded powder-coated casing, two condenser coils set as a V behind wire guards under a deck with two 0.74 m axial fans. The end service panel is taken off and lies under the unit, so the open bay shows the two scroll compressors and the insulated plate evaporator. The refrigerant is recovered, the two chilled-water stubs DN 50 are capped, the supply cable is cut at the casing, and a patch of fins on the right coil is dented. The four spring isolators are still bolted under the rails; the unit stands on two squared-timber bearers. Lifted by a crane through the four lifting holes of the rails, and reinstalled on its spring isolators it cools water from 12 to 7 C and throws about 67 kW of heat upwards with 5.2 m3/s of air.",
    "Ein gebrauchter luftgekühlter Scroll-Kaltwassersatz mit etwa 50 kW Kälteleistung, wie ihn ein Händler für gebrauchte Haustechnik anbietet: 2,0 m lang, 1,0 m breit und 1,7 m hoch auf seinen zwei Grundrahmenholmen, mit verblasstem pulverbeschichtetem Gehäuse, zwei als V gestellten Verflüssigerregistern hinter Drahtschutzgittern unter einem Deck mit zwei Axialventilatoren von 0,74 m. Die stirnseitige Wartungsklappe ist abgenommen und liegt unter dem Gerät, das offene Fach zeigt die zwei Scrollverdichter und den gedämmten Plattenverdampfer. Das Kältemittel ist abgesaugt, die zwei Kaltwasserstutzen DN 50 sind verschlossen, das Zuleitungskabel ist am Gehäuse abgeschnitten, und ein Feld Lamellen am rechten Register ist eingedrückt. Die vier Federisolatoren sind noch unter den Holmen verschraubt; das Gerät steht auf zwei Kanthölzern. Mit dem Kran an den vier Anschlaglöchern der Holme gehoben und auf seinen Federisolatoren wieder aufgestellt, kühlt es Wasser von 12 auf 7 C und wirft etwa 67 kW Wärme mit 5,2 m3/s Luft nach oben ab.",
)

TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "refrigeration", "air-conditioning", "chiller", "scroll-compressor", "condenser", "evaporator", "plate-heat-exchanger", "axial-fan", "fins", "sheet-steel", "galvanised-steel", "powder-coated", "spring-isolator", "outdoor", "crane"]
NEW_TAGS = {"chiller": T("chiller", "Kaltwassersatz"), "spring-isolator": T("spring isolator", "Federisolator")}

CITED = T("Standards and literature are cited from general knowledge; the documents were not opened for this model.", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")
PROVENANCE = {
    "author": "Semio staffage realistic author of row 66, used and reclaimed completion",
    "method": "handcrafted",
    "created": "2026-12-24",
    "references": [
        {"id": "class-data-note", "citation": "Class data of packaged air-cooled scroll chillers of about 50 kW (data sheet families of European makers of the 2000s to 2010s, quoted as orders of magnitude from general knowledge, not retrieved for this asset): 1.9 to 2.3 m long, 1.0 to 1.1 m wide, 1.6 to 1.9 m high, 450 to 600 kg, two hermetic scroll compressors, brazed plate evaporator, two axial fans of 630 to 800 mm with 2.2 to 2.8 m3/s each, EER 2.7 to 3.0 at 35 C air and 12/7 C water, water connections DN 50. Every number derived from it is tagged authored-estimate."},
        {"id": "en-14511", "citation": "EN 14511-2:2018 Air conditioners, liquid chilling packages and heat pumps for space heating and cooling, Part 2: Test conditions (air-cooled chillers: 35 C dry bulb at the condenser, water 12 C entering and 7 C leaving)."},
        {"id": "en-378-4", "citation": "EN 378-4:2016+A1:2019 Refrigerating systems and heat pumps, Safety and environmental requirements, Part 4: Operation, maintenance, repair and recovery (recovery of the refrigerant before dismantling)."},
        {"id": "en-10255", "citation": "EN 10255:2004+A1:2007 Non-alloy steel tubes suitable for welding and threading (DN 50, R 2: outside diameter 60.3 mm, medium series wall 3.6 mm)."},
        {"id": "recknagel-2019", "citation": "Recknagel, H., Sprenger, E., Albers, K.-J. (eds.) (2019). Taschenbuch für Heizung + Klimatechnik, 79th ed., ITM InnoTech Medien. Sections on liquid chilling packages, air-cooled condensers and vibration isolation of machines on steel springs."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (softwood 500 kg/m3, 0.13 W/mK, 1600 J/kgK)."},
        {"id": "incropera-2011", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2011). Fundamentals of Heat and Mass Transfer, 7th ed., Wiley. Appendix A (properties of steel, aluminium, copper, polymers and foams) and Table A.11 (emissivities of paints, galvanised and oxidised metals)."},
        {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 4 Heat Transfer (emissivity and solar absorptance of painted, weathered and galvanised metal surfaces)."},
    ],
    "notes": T(
        "Class data of a 50 kW air-cooled scroll chiller as it comes back from a dismantled roof plant: refrigerant recovered, water drained, the two stubs capped with plastic caps, the supply cable cut 100 mm off the casing, the end service panel unscrewed and laid under the unit, the paint faded by the sun and a patch of fins dented on the right coil. Nothing is measured. Balance at the rating point: 50 kW cooling plus 17 kW compressor input = 67 kW rejected to 5.2 m3/s of air warmed by 10.7 K (1.2 kg/m3, 1005 J/kgK); chilled water 2.39 l/s from 12 to 7 C. The nameplate power of the asset is the electrical input: 17 kW of the two compressors and 1.2 kW of the two fan motors. " + CITED["en"],
        "Klassendaten eines luftgekühlten Scroll-Kaltwassersatzes von 50 kW, wie er aus einer rückgebauten Dachzentrale zurückkommt: Kältemittel abgesaugt, Wasser abgelassen, die zwei Stutzen mit Kunststoffkappen verschlossen, das Zuleitungskabel 100 mm vor dem Gehäuse abgeschnitten, die stirnseitige Wartungsklappe abgeschraubt und unter das Gerät gelegt, der Lack von der Sonne verblasst und ein Feld Lamellen am rechten Register eingedrückt. Nichts ist gemessen. Bilanz im Nennpunkt: 50 kW Kälteleistung plus 17 kW Verdichteraufnahme = 67 kW Abwärme an 5,2 m3/s Luft, die sich um 10,7 K erwärmt (1,2 kg/m3, 1005 J/kgK); Kaltwasser 2,39 l/s von 12 auf 7 C. Die Nennleistung des Assets ist die elektrische Aufnahme: 17 kW der zwei Verdichter und 1,2 kW der zwei Ventilatormotoren. " + CITED["de"],
    ),
}


def mat(mid, en, de, e, a, rho, k, c, src, refid, **extra):
    """🎨️ A monochrome material with its thermal data."""
    d = {"id": mid, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c, "source": src, "reference": refid}
    d.update(extra)
    return d


MATERIALS = [
    mat("bearer-softwood", "Weathered squared softwood (spruce)", "Verwittertes Kantholz (Fichte)", 0.9, 0.65, 500, 0.13, 1600, "literature", "en-iso-10456", elasticModulusPa=10000000000),
    mat("galvanised-steel", "Hot-dip galvanised steel, dulled", "Feuerverzinkter Stahl, matt geworden", 0.28, 0.65, 7850, 50, 460, "literature", "ashrae-2021", elasticModulusPa=210000000000, strengthPa=235000000),
    mat("powder-coat-faded", "Sun-faded light grey powder coat on sheet steel", "Von der Sonne verblasste hellgraue Pulverbeschichtung auf Stahlblech", 0.9, 0.45, 7850, 50, 460, "authored-estimate", "ashrae-2021", elasticModulusPa=210000000000, strengthPa=180000000),
    mat("aluminium-fins", "Dusty aluminium fins on copper tubes", "Verstaubte Aluminiumlamellen auf Kupferrohren", 0.3, 0.5, 2700, 200, 900, "authored-estimate", "incropera-2011"),
    mat("coated-wire", "Black plastic-coated steel wire", "Schwarz kunststoffbeschichteter Stahldraht", 0.92, 0.9, 7850, 50, 460, "literature", "incropera-2011"),
    mat("painted-steel", "Black painted compressor and motor steel", "Schwarz lackierter Verdichter- und Motorstahl", 0.92, 0.9, 7850, 50, 460, "literature", "incropera-2011"),
    mat("copper-oxidised", "Oxidised copper tube", "Oxidiertes Kupferrohr", 0.6, 0.7, 8930, 380, 385, "literature", "incropera-2011"),
    mat("elastomer-foam", "Black closed-cell elastomer foam insulation", "Schwarze geschlossenzellige Elastomerschaum-Dämmung", 0.93, 0.92, 60, 0.036, 1500, "literature", "incropera-2011"),
    mat("steel-pipe", "Steel tube with flaking primer", "Stahlrohr mit abblätternder Grundierung", 0.8, 0.75, 7850, 50, 460, "literature", "incropera-2011"),
    mat("pe-cap", "Polyethylene protective cap", "Polyethylen-Schutzkappe", 0.92, 0.6, 950, 0.4, 1900, "literature", "incropera-2011"),
    mat("rubber-cable", "Black rubber cable sheath", "Schwarzer Gummi-Kabelmantel", 0.93, 0.92, 1300, 0.25, 1500, "literature", "incropera-2011"),
]

RIG = {
    "kind": "mechanical",
    "root": "yard",
    "bones": [
        {"id": "yard", "parent": None, "title": T("Yard floor under the unit (massless reference)", "Lagerboden unter dem Gerät (masseloser Bezug)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "bearers", "parent": "yard", "title": T("Two squared-timber bearers 140 x 140 x 1200 mm, stay on the floor and are pulled away for the reinstallation", "Zwei Kanthölzer 140 x 140 x 1200 mm, bleiben am Boden und werden für die Wiederaufstellung weggezogen"), "x": -0.67, "y": 0, "angleDeg": 0, "lengthM": 1.34, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -1.9, "maxM": 0}, "mass": {"kg": 23.5, "comX": 0.67, "comY": 0.07, "distribution": "point", "source": "literature", "reference": "en-iso-10456"}},
        {"id": "unit", "parent": "yard", "title": T("Chiller: base rails, casing, compressors, evaporator, coils, fan deck with motors and guards (lifted and set down vertically)", "Kaltwassersatz: Grundrahmen, Gehäuse, Verdichter, Verdampfer, Register, Ventilatordeck mit Motoren und Gittern (senkrecht gehoben und abgesetzt)"), "x": -1.0, "y": 0.14, "angleDeg": 0, "lengthM": 2.0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.02, "maxM": 1.0}, "mass": {"kg": 465, "comX": 1.05, "comY": 0.62, "distribution": "point", "source": "authored-estimate", "reference": "class-data-note"}, "section": {"areaM2": 0.003072, "secondMomentM4": 0.0000075, "extremeFibreM": 0.07, "material": "galvanised-steel", "title": T("Two box rails 140 x 60 x 4 mm of folded sheet steel", "Zwei Kastenholme 140 x 60 x 4 mm aus gekantetem Stahlblech")}},
        {"id": "isolators", "parent": "unit", "title": T("Four open steel-spring isolators, bolted under the rails", "Vier offene Stahlfederisolatoren, unter den Holmen verschraubt"), "x": 0, "y": -0.12, "angleDeg": 0, "lengthM": 2.0, "joint": {"type": "fixed"}, "mass": {"kg": 8, "comX": 1.0, "comY": 0.06, "distribution": "point", "source": "authored-estimate", "reference": "recknagel-2019"}},
        {"id": "fan-front", "parent": "unit", "title": T("Front axial impeller 740 mm on its motor shaft (its 4 kg counted in the unit)", "Vorderes Axiallaufrad 740 mm auf seiner Motorwelle (seine 4 kg im Gerät enthalten)"), "x": 1.5, "y": 1.58, "angleDeg": 90, "lengthM": 0.05, "joint": {"type": "revolute", "continuousTwist": True}},
        {"id": "fan-rear", "parent": "unit", "title": T("Rear axial impeller 740 mm on its motor shaft (its 4 kg counted in the unit)", "Hinteres Axiallaufrad 740 mm auf seiner Motorwelle (seine 4 kg im Gerät enthalten)"), "x": 0.5, "y": 1.58, "angleDeg": 90, "lengthM": 0.05, "joint": {"type": "revolute", "continuousTwist": True}},
        {"id": "panel-carrier", "parent": "yard", "title": T("Way of the service panel from the floor to the service end (massless)", "Weg der Wartungsklappe vom Boden zur Wartungsseite (masselos)"), "x": -0.31, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": TRAVEL_DEG, "minM": 0, "maxM": round(TRAVEL_M + 0.001, 3)}},
        {"id": "service-panel", "parent": "panel-carrier", "title": T("Removed end service panel 920 x 620 x 25 mm, folded sheet steel", "Abgenommene stirnseitige Wartungsklappe 920 x 620 x 25 mm, gekantetes Stahlblech"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.62, "joint": {"type": "revolute", "minDeg": -90, "maxDeg": 0}, "mass": {"kg": 5.6, "comX": 0.31, "comY": 0.0125, "distribution": "point", "source": "authored-estimate", "reference": "class-data-note"}},
    ],
}


def anchor(aid, bone, x, y, kind, en, de, z=None, **extra):
    """⚓️ An anchor on a bone."""
    d = {"id": aid, "bone": bone, "x": x, "y": y, "kind": kind, "title": T(en, de)}
    if z is not None:
        d["z"] = z
    d.update(extra)
    return d


SIDES = (("r", -0.47, "right", "rechts"), ("l", 0.47, "left", "links"))
ENDS = (("rear", 0.25, 0.15, "rear", "hinten"), ("front", 1.75, 1.85, "front", "vorne"))
ANCHORS = [
    anchor("bearer-contact-rear", "bearers", 0.07, 0, "contact", "Rear bearer on the yard floor", "Hinteres Kantholz auf dem Lagerboden", support="contact", normalDeg=90, footprintLengthM=0.14, footprintWidthM=1.2, frictionCoefficient=0.5),
    anchor("bearer-contact-front", "bearers", 1.27, 0, "contact", "Front bearer on the yard floor", "Vorderes Kantholz auf dem Lagerboden", support="contact", normalDeg=90, footprintLengthM=0.14, footprintWidthM=1.2, frictionCoefficient=0.5),
]
ANCHORS += [anchor(f"sling-{e}-{s}", "unit", sx, 0.07, "support", f"Shackle in the {een} lifting hole of the {sen} rail", f"Schäkel im Anschlagloch {ede} am Holm {sde}", z=z, support="pin") for e, sx, ix, een, ede in ENDS for s, z, sen, sde in SIDES]
ANCHORS += [anchor(f"isolator-{e}-{s}", "isolators", ix, 0, "support", f"Base plate of the {een} {sen} spring isolator", f"Grundplatte des Federisolators {ede} {sde}", z=z, support="pin") for e, sx, ix, een, ede in ENDS for s, z, sen, sde in SIDES]
ANCHORS += [
    anchor("fan-outlet-front", "unit", 1.5, 1.70, "emitter", "Outlet of the front fan cowl", "Ausblas der vorderen Ventilatordüse"),
    anchor("fan-outlet-rear", "unit", 0.5, 1.70, "emitter", "Outlet of the rear fan cowl", "Ausblas der hinteren Ventilatordüse"),
    anchor("evaporator-centre", "unit", 1.715, 0.48, "load", "Centre of the plate evaporator (water and refrigerant filling)", "Mitte des Plattenverdampfers (Wasser- und Kältemittelfüllung)", z=0.28),
    anchor("fan-deck-centre", "unit", 1.0, 1.56, "load", "Centre of the fan deck (reaction of the two air jets)", "Mitte des Ventilatordecks (Rückstoß der zwei Luftstrahlen)"),
]

BEARER_CONTACTS = ["bearer-contact-rear", "bearer-contact-front"]
SLINGS = [f"sling-{e}-{s}" for e in ("rear", "front") for s in "rl"]
ISOLATORS = [f"isolator-{e}-{s}" for e in ("rear", "front") for s in "rl"]
REGION_IDS = ["bearers", "isolators", "base-frame", "casing", "coil", "compressors", "evaporator", "fans", "water-connections", "service-panel"]
SUN = {"bearers": 0.2, "isolators": 0, "base-frame": 0.2, "casing": 0.5, "coil": 0.3, "compressors": 0, "evaporator": 0, "fans": 0.5, "water-connections": 0.2, "service-panel": 0}


def bind(closed):
    """☀️ The region bindings of a pose in the open air: the bearers on the ground, the panel on the ground or, when `closed`, back on the service end in the sun."""
    out = {r: {"exposedFraction": 1, "sunlitFraction": SUN[r]} for r in REGION_IDS}
    out["bearers"]["contact"] = {"fraction": 0.24, "tempC": 28}
    if closed:
        out["service-panel"]["sunlitFraction"] = 0.5
        out["isolators"]["contact"] = {"fraction": 0.1, "tempC": 28}
    else:
        out["service-panel"]["contact"] = {"fraction": 0.5, "tempC": 28}
    return out


def state(compressors, fan, water, closed):
    """🌡️ The thermal binding of a pose: compressor stage, fan speed and chilled water, the two jets following the fans."""
    return {"operating": {"compressors": compressors, "fan-speed": fan, "chilled-water": water}, "regions": bind(closed), "emitters": {"warm-air-jet-front": fan, "warm-air-jet-rear": fan}}


SET_DOWN = {"bearers": {"dx": -1.9}, "unit": {"dy": -0.02}, "panel-carrier": CARRY, "service-panel": {"angleDeg": -90}}
SERVICE_LOADS = [
    {"id": "filling", "kind": "equipment", "title": T("Water 6 l and refrigerant charge 9 kg", "Wasser 6 l und Kältemittelfüllung 9 kg"), "anchor": "evaporator-centre", "fxN": 0, "fyN": -147, "source": "authored-estimate", "reference": "class-data-note"},
    {"id": "fan-thrust", "kind": "equipment", "title": T("Reaction of the two air jets 38 N", "Rückstoß der zwei Luftstrahlen 38 N"), "anchor": "fan-deck-centre", "fxN": 0, "fyN": -38, "source": "authored-estimate", "reference": "recknagel-2019"},
]
POSES = [
    {"id": "stored", "title": T("Stored on two bearers", "Auf zwei Kanthölzern gelagert"), "description": T("Recovered, drained and capped, the chiller stands with its rails on two squared timbers in the dealer's yard; the isolators hang 20 mm clear of the floor, the unscrewed service panel lies flat under the unit and the bay with the compressors and the evaporator is open.", "Abgesaugt, entleert und verschlossen steht der Kaltwassersatz mit seinen Holmen auf zwei Kanthölzern im Hof des Händlers; die Isolatoren hängen 20 mm über dem Boden, die abgeschraubte Wartungsklappe liegt flach unter dem Gerät, und das Fach mit den Verdichtern und dem Verdampfer ist offen."), "bones": {}, "ground": "authored", "contacts": BEARER_CONTACTS, "thermal": state(0, 0, 0, False), "loads": []},
    {"id": "lifted", "title": T("Lifted by the crane", "Am Kran gehoben"), "description": T("Four shackles in the lifting holes of the rails and a four-leg sling over a spreader carry the 473 kg of chiller and isolators 0.50 m above the bearers; bearers and service panel stay on the floor.", "Vier Schäkel in den Anschlaglöchern der Holme und ein vierstrangiges Gehänge an einer Traverse tragen die 473 kg von Kaltwassersatz und Isolatoren 0,50 m über den Kanthölzern; Kanthölzer und Wartungsklappe bleiben am Boden."), "bones": {"unit": {"dy": 0.5}}, "ground": "authored", "contacts": BEARER_CONTACTS + SLINGS, "thermal": state(0, 0, 0, False), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled on its spring isolators, both compressors running", "Auf den Federisolatoren wieder aufgestellt, beide Verdichter in Betrieb"), "description": T("The bearers are pulled away, the chiller stands on its four spring isolators, the service panel is screwed back on the end, and both compressors and both fans run at 32 C outdoor air: water is cooled from 12 to 7 C and the two fans throw 5.2 m3/s of air upwards, 10.7 K warmer than it entered the coils.", "Die Kanthölzer sind weggezogen, der Kaltwassersatz steht auf seinen vier Federisolatoren, die Wartungsklappe ist wieder an der Stirnseite verschraubt, und beide Verdichter und beide Ventilatoren laufen bei 32 C Außenluft: Wasser wird von 12 auf 7 C gekühlt, und die zwei Ventilatoren werfen 5,2 m3/s Luft nach oben, 10,7 K wärmer, als sie in die Register eintrat."), "bones": SET_DOWN, "ground": "authored", "contacts": ISOLATORS + BEARER_CONTACTS, "thermal": state(1, 1, 1, True), "loads": SERVICE_LOADS},
    {"id": "reinstalled-off", "title": T("Reinstalled, switched off", "Wieder aufgestellt, abgeschaltet"), "description": T("Without a cooling demand the compressors and fans stand still: the filled chiller stands on its isolators and follows the summer air and the sun.", "Ohne Kälteanforderung stehen Verdichter und Ventilatoren: der gefüllte Kaltwassersatz steht auf seinen Isolatoren und folgt der Sommerluft und der Sonne."), "bones": SET_DOWN, "ground": "authored", "contacts": ISOLATORS + BEARER_CONTACTS, "thermal": state(0, 0, 0, True), "loads": SERVICE_LOADS[:1]},
]


def run_key(t, turns):
    """🎞️ A key of the running clip: both impellers after `turns` revolutions."""
    return {"t": t, "pose": "reinstalled", "ease": "linear", "bones": {**SET_DOWN, "fan-front": {"twistDeg": 360 * turns}, "fan-rear": {"twistDeg": 360 * turns}}}


def track(target, values, ease="smooth"):
    """📈️ A track over the running clip from (t, v) pairs."""
    return {"target": target, "ease": ease, "keys": [{"t": t, "v": v} for t, v in values]}


STAGE = [(0, 1), (4, 1), (5, 0.5), (10, 0.5), (11, 1), (12, 1)]
FANS_RUN = [(0, 1), (4, 1), (5, 0.6), (10, 0.6), (11, 1), (12, 1)]
CLIPS = [
    {"id": "lift", "title": T("Crane lift from the bearers", "Kranhub von den Kanthölzern"), "description": T("The four-leg sling is taken up for two seconds, then the crane lifts chiller and isolators 0.50 m in six seconds; bearers and service panel stay on the floor.", "Das vierstrangige Gehänge wird zwei Sekunden lang gestrafft, dann hebt der Kran Kaltwassersatz und Isolatoren in sechs Sekunden um 0,50 m; Kanthölzer und Wartungsklappe bleiben am Boden."), "durationS": 8, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in BEARER_CONTACTS] + [{"anchor": a, "fromS": 2, "toS": 8} for a in SLINGS],
     "phases": [{"id": "sling-up", "fromS": 0, "toS": 2, "title": T("Sling taken up", "Gehänge gestrafft")}, {"id": "hoist", "fromS": 2, "toS": 8, "title": T("Hoist", "Heben")}],
     "events": [{"t": 2, "kind": "contact-on", "title": T("Sling carries the load", "Gehänge trägt die Last")}, {"t": 2, "kind": "motion", "title": T("Rails leave the bearers", "Holme verlassen die Kanthölzer")}],
     "tracks": []},
    {"id": "staging", "title": T("Running and staging down", "Betrieb und Abstufen"), "description": T("A 12 s loop of the reinstalled chiller: the impellers turn (slowed to one revolution per second so that they can be read), after four seconds the second compressor is staged off for part load and the fans slow down, at eleven seconds it starts again.", "Eine Schleife von 12 s des wieder aufgestellten Kaltwassersatzes: die Laufräder drehen (zum Ablesen auf eine Umdrehung je Sekunde verlangsamt), nach vier Sekunden wird der zweite Verdichter für Teillast abgeschaltet und die Ventilatoren werden langsamer, bei elf Sekunden startet er wieder."), "durationS": 12, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": [run_key(0, 0), run_key(12, 12)],
     "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in ISOLATORS + BEARER_CONTACTS],
     "phases": [{"id": "full-load", "fromS": 0, "toS": 4, "title": T("Both compressors", "Beide Verdichter")}, {"id": "part-load", "fromS": 4, "toS": 11, "title": T("One compressor", "Ein Verdichter")}, {"id": "restart", "fromS": 11, "toS": 12, "title": T("Second compressor starts", "Zweiter Verdichter startet")}],
     "events": [{"t": 4, "kind": "operating", "title": T("Second compressor staged off", "Zweiter Verdichter abgeschaltet")}, {"t": 11, "kind": "operating", "title": T("Second compressor starts", "Zweiter Verdichter startet")}],
     "tracks": [track("operating:compressors", STAGE), track("operating:fan-speed", FANS_RUN), track("operating:chilled-water", STAGE), track("emitter:warm-air-jet-front", FANS_RUN), track("emitter:warm-air-jet-rear", FANS_RUN)]},
]


def region(rid, en, de, kind, model, material, area, geom, cap, length, sky, src="authored-estimate", refid="class-data-note", **extra):
    """🔥️ A thermal region without layers in the open air."""
    d = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geom, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": cap, "source": src, "reference": refid}
    d.update(extra)
    return d


ROWS = [{"v": 0.5, "supplyTempC": 10.75, "returnTempC": 10.75}, {"v": 1, "supplyTempC": 9.5, "returnTempC": 9.5}]
IN_BAY = T("Inside the service bay behind the casing side; seen from the service end and from nowhere else.", "Im Wartungsfach hinter der Gehäuseseite; nur von der Wartungsseite aus zu sehen.")
IN_COWL = T("Motors, impellers and guards sit inside the cowls; from the side only the cowls show.", "Motoren, Laufräder und Gitter sitzen in den Düsen; von der Seite zeigen sich nur die Düsen.")
AREAS = {"bearers": 1.42, "isolators": 0.3, "base-frame": 2.3, "casing": 16.3, "coil": 5.8, "compressors": 1.1, "evaporator": 0.63, "fans": 1.3, "water-connections": 0.055, "service-panel": 1.2}
THERMAL = {
    "environment": {"airTempC": 32, "meanRadiantTempC": 34, "skyTempC": 15, "groundTempC": 36, "relativeHumidity": 0.4, "windMS": 1.5, "windDirectionDeg": 180, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "compressors", "title": T("Compressor stages", "Verdichterstufen"), "levels": [{"v": 0, "title": T("Off", "Aus")}, {"v": 0.5, "title": T("One scroll compressor", "Ein Scrollverdichter")}, {"v": 1, "title": T("Both scroll compressors, 50 kW cooling", "Beide Scrollverdichter, 50 kW Kälteleistung")}]},
        {"id": "fan-speed", "title": T("Fan speed", "Ventilatordrehzahl"), "levels": [{"v": 0, "title": T("Stopped", "Stillstand")}, {"v": 0.6, "title": T("Part load", "Teillast")}, {"v": 1, "title": T("Full speed, 2 x 2.6 m3/s", "Volle Drehzahl, 2 x 2,6 m3/s")}]},
        {"id": "chilled-water", "title": T("Chilled water", "Kaltwasser"), "levels": [{"v": 0, "title": T("No flow", "Kein Durchfluss")}, {"v": 0.5, "title": T("Leaving 7 C, entering 9.5 C", "Austritt 7 C, Eintritt 9,5 C")}, {"v": 1, "title": T("Leaving 7 C, entering 12 C", "Austritt 7 C, Eintritt 12 C")}]},
    ],
    "regions": [
        region("bearers", "Two squared-timber bearers", "Zwei Kanthölzer", "surface", "passive", "bearer-softwood", AREAS["bearers"], "horizontal-plate-up", 26500, 0.14, 0.1, src="literature", refid="en-iso-10456"),
        region("isolators", "Four steel-spring isolators", "Vier Stahlfederisolatoren", "surface", "passive", "painted-steel", AREAS["isolators"], "cylinder", 9000, 0.07, 0, refid="recknagel-2019"),
        region("base-frame", "Galvanised base rails and cross rails", "Verzinkte Grundrahmenholme und Querholme", "surface", "passive", "galvanised-steel", AREAS["base-frame"], "vertical-plate", 14400, 0.14, 0.2),
        region("casing", "Faded powder-coated casing, end panels, fan deck and cowls", "Verblasstes pulverbeschichtetes Gehäuse, Stirnbleche, Ventilatordeck und Düsen", "surface", "passive", "powder-coat-faded", AREAS["casing"], "vertical-plate", 4300, 0.66, 0.5, refid="ashrae-2021"),
        region("coil", "Two condenser coils of the V", "Zwei Verflüssigerregister des V", "surface", "operating", "aluminium-fins", AREAS["coil"], "vertical-plate", 2000, 0.79, 0.3, refid="en-14511", operating={"key": "compressors", "heatW": 800}, areaBasis="exchange"),
        region("compressors", "Two hermetic scroll compressors with terminal boxes and suction header", "Zwei hermetische Scrollverdichter mit Klemmenkästen und Saugsammler", "engine", "operating", "painted-steel", AREAS["compressors"], "cylinder", 30000, 0.24, 0, operating={"key": "compressors", "heatW": 500}, ratedPowerW=17000, ratedPowerBasis="electrical-input"),
        region("evaporator", "Insulated brazed plate evaporator", "Gedämmter gelöteter Plattenverdampfer", "heater", "hydronic", "elastomer-foam", AREAS["evaporator"], "vertical-plate", 1700, 0.56, 0, refid="en-14511", hydronic={"key": "chilled-water", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.53}, ratedPowerW=0, ratedPowerBasis="passive"),
        region("fans", "Two fan motors, impellers and guards", "Zwei Ventilatormotoren, Laufräder und Schutzgitter", "engine", "operating", "painted-steel", AREAS["fans"], "horizontal-plate-up", 5000, 0.74, 1, operating={"key": "fan-speed", "heatW": 120}, ratedPowerW=1200, ratedPowerBasis="electrical-input"),
        region("water-connections", "Chilled-water stubs DN 50 with caps", "Kaltwasserstutzen DN 50 mit Kappen", "heater", "hydronic", "steel-pipe", AREAS["water-connections"], "cylinder", 13000, 0.06, 0.2, src="literature", refid="en-10255", hydronic={"key": "chilled-water", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.002}),
        region("service-panel", "End service panel", "Stirnseitige Wartungsklappe", "surface", "passive", "powder-coat-faded", AREAS["service-panel"], "vertical-plate", 4300, 0.62, 0.3, refid="ashrae-2021"),
    ],
    "emitters": [
        {"id": f"warm-air-jet-{e}", "kind": "fan", "title": T(f"Condenser air thrown up by the {e} fan", f"Vom {de} Ventilator nach oben geworfene Verflüssigerluft"), "anchor": f"fan-outlet-{e}", "directionDeg": 90, "diameterM": 0.7, "operatingKey": "fan-speed", "volumeFlowM3S": 2.6, "temperatureRiseK": 10.7, "source": "authored-estimate", "reference": "en-14511"}
        for e, de in (("front", "vorderen"), ("rear", "hinteren"))
    ],
    "assumptions": [
        T("Reference case: a summer afternoon in the open at 32 C air, 800 W/m2 of sun and a light wind; the dealer's yard and the roof of the reinstallation are the same case.", "Referenzfall: ein Sommernachmittag im Freien mit 32 C Luft, 800 W/m2 Sonne und leichtem Wind; der Hof des Händlers und das Dach der Wiederaufstellung sind derselbe Fall."),
        T("Stored and lifted, the chiller is empty and off: every surface follows air and sun. Reinstalled, the 50 kW taken from the water and the 17 kW of the compressors leave with the air of the two fans: 2 x 2.6 m3/s warmed by 10.7 K; the coils shed about 0.8 kW directly, the compressor shells about 0.5 kW into the bay.", "Gelagert und gehoben ist der Kaltwassersatz leer und aus: jede Fläche folgt Luft und Sonne. Wieder aufgestellt verlassen die dem Wasser entzogenen 50 kW und die 17 kW der Verdichter das Gerät mit der Luft der zwei Ventilatoren: 2 x 2,6 m3/s um 10,7 K erwärmt; die Register geben etwa 0,8 kW direkt ab, die Verdichtermäntel etwa 0,5 kW in das Fach."),
        T("Nameplate: electrical input, 17 kW of the two compressors and 1.2 kW of the two fan motors; the evaporator and the stubs carry the chilled water of the building circuit (7 C leaving, 12 C entering) behind 19 mm of elastomer foam and are passive with 0 W; the circuit rows state the mean water temperature of 9.5 C at full and 10.75 C at half load, because a circuit row cannot return warmer than it supplies.", "Typenschild: elektrische Aufnahme, 17 kW der zwei Verdichter und 1,2 kW der zwei Ventilatormotoren; Verdampfer und Stutzen führen das Kaltwasser des Gebäudekreises (Austritt 7 C, Eintritt 12 C) hinter 19 mm Elastomerschaum und sind passiv mit 0 W; die Kreiszeilen nennen die mittlere Wassertemperatur von 9,5 C bei Volllast und 10,75 C bei Halblast, weil eine Kreiszeile nicht wärmer zurückkehren kann, als sie vorläuft."),
        T("Used surfaces: the powder coat is chalked and faded by the sun (solar absorptance 0.45 instead of about 0.35 when new, emissivity 0.9), the zinc of the rails has dulled to an emissivity of 0.28, the fins are dusty at 0.3.", "Gebrauchte Flächen: die Pulverbeschichtung ist von der Sonne ausgekreidet und verblasst (solarer Absorptionsgrad 0,45 statt etwa 0,35 im Neuzustand, Emissionsgrad 0,9), das Zink der Holme ist matt mit Emissionsgrad 0,28, die Lamellen sind verstaubt mit 0,3."),
    ],
}

STRUCTURE = {
    "gravityMS2": 9.81,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        T("Each pose names its supports: the two bearers as floor contacts when stored, the four shackles in the lifting holes of the rails when lifted, the four base plates of the spring isolators when reinstalled; the solver treats the asset as one rigid body, so the bearers left on the floor share the supports of the lifted or reinstalled chiller by stiffness, not as a separate body.", "Jede Pose nennt ihre Auflager: die zwei Kanthölzer als Bodenkontakte im Lager, die vier Schäkel in den Anschlaglöchern der Holme beim Heben, die vier Grundplatten der Federisolatoren nach der Wiederaufstellung; der Löser behandelt das Asset als einen starren Körper, die am Boden gebliebenen Kanthölzer teilen daher die Auflager des gehobenen oder aufgestellten Kaltwassersatzes nach Steifigkeit, nicht als eigener Körper."),
        T("Masses: two bearers 23.5 kg (0.047 m3 of softwood at 500 kg/m3); chiller 465 kg empty (base frame 69 kg, casing, end panels and fan deck 86 kg, two coils 90 kg, two compressors 76 kg, evaporator 28 kg, two fans with motors 28 kg, piping, receiver, switchgear and cabling 88 kg); four isolators 8 kg; service panel 5.6 kg. Total 502.1 kg.", "Massen: zwei Kanthölzer 23,5 kg (0,047 m3 Nadelholz zu 500 kg/m3); Kaltwassersatz 465 kg leer (Grundrahmen 69 kg, Gehäuse, Stirnbleche und Ventilatordeck 86 kg, zwei Register 90 kg, zwei Verdichter 76 kg, Verdampfer 28 kg, zwei Ventilatoren mit Motoren 28 kg, Rohre, Sammler, Schaltgeräte und Kabel 88 kg); vier Isolatoren 8 kg; Wartungsklappe 5,6 kg. Summe 502,1 kg."),
        T("The two box rails 140 x 60 x 4 mm of folded sheet steel (a maker's section, 12.1 kg/m, estimated) carry the unit as beams between the bearers 1.2 m apart, between the lifting holes 1.5 m apart and between the isolators 1.7 m apart; the heavy compressor bay puts the centre of mass 50 mm ahead of the middle, so the front isolators and shackles carry about 53 % of the weight. The springs are sized for 25 mm static deflection (about 3 Hz); the filling and the 38 N reaction of the jets are service loads.", "Die zwei Kastenholme 140 x 60 x 4 mm aus gekantetem Stahlblech (ein Herstellerprofil, 12,1 kg/m, geschätzt) tragen das Gerät als Balken zwischen den Kanthölzern im Abstand von 1,2 m, zwischen den Anschlaglöchern im Abstand von 1,5 m und zwischen den Isolatoren im Abstand von 1,7 m; das schwere Verdichterfach legt den Schwerpunkt 50 mm vor die Mitte, die vorderen Isolatoren und Schäkel tragen daher etwa 53 % des Gewichts. Die Federn sind auf 25 mm statische Einfederung ausgelegt (etwa 3 Hz); die Füllung und die 38 N Rückstoß der Strahlen sind Betriebslasten."),
    ],
    "clinical": False,
}

VALID = {50: {"minDenominator": 20, "maxDenominator": 75}, 100: {"minDenominator": 75, "maxDenominator": 150}, 200: {"minDenominator": 150, "maxDenominator": 350}, 500: {"minDenominator": 350, "maxDenominator": 1000}}
PENS = {50: {"body": 0.35, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.18}}
FINS_TITLE = T("Coil fins", "Registerlamellen")
COILS_TITLE = T("Spring coils", "Federwindungen")
DENT_TITLE = T("Dented fins", "Eingedrückte Lamellen")
HATCHES = {50: [{"id": "fins", "title": FINS_TITLE, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.8, "penMm": 0.1}, {"id": "coils", "title": COILS_TITLE, "pattern": "lines", "angleDeg": 8, "spacingMm": 0.45, "penMm": 0.1}, {"id": "dent", "title": DENT_TITLE, "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.1}], 100: [{"id": "fins", "title": FINS_TITLE, "pattern": "lines", "angleDeg": 90, "spacingMm": 0.6, "penMm": 0.1}], 200: [], 500: []}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝️ The eight decisions of a representation, each a pair (en, de)."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


STYLES_NOTE = ("Realistic only; the five styles are drawn afterwards on this rig.", "Nur realistisch; die fünf Stile werden danach auf diesem Rig gezeichnet.")
OVERLAY_NOTE = ("The two warm air jets leave the fan cowls straight up; forces act at the bearers, the four lifting holes, the four isolator plates, the evaporator and the fan deck.", "Die zwei Warmluftstrahlen verlassen die Ventilatordüsen senkrecht nach oben; Kräfte greifen an den Kanthölzern, den vier Anschlaglöchern, den vier Isolatorplatten, dem Verdampfer und dem Ventilatordeck an.")
NONE_NOTE = ("None at this scale.", "Keine in diesem Maßstab.")
REP_DECISIONS = {
    50: D(
        ("The true views of the 1:50 model: two bearers, the rails with their lifting holes and the isolators under them, the lower casing with the open service bay at the front end, the V of the two coils between its end panels, the fan deck with two cowls, and the removed panel flat on the floor between the bearers.", "Die wahren Ansichten des 1:50-Modells: zwei Kanthölzer, die Holme mit ihren Anschlaglöchern und den Isolatoren darunter, das untere Gehäuse mit dem offenen Wartungsfach an der Stirnseite, das V der zwei Register zwischen seinen Stirnblechen, das Ventilatordeck mit zwei Düsen und die abgenommene Klappe flach am Boden zwischen den Kanthölzern."),
        ("Side: rail with lifting holes, casing with door seams, main switch and type plate, the right coil with fin hatch, seven guard wires and the dented patch, both capped stubs and the cut cable at the rear, isolators with spring coils. Front: the open bay with both compressors on their feet, terminal boxes, suction header and the insulated evaporator on its bracket, above it the trapezoid end panel with the edges of the coils, deck and cowl. Plan: deck with both fan openings, cowls, five blades and hub of each fan under the guard hoops and eight carrying wires, motors, stubs, cable and the bearer ends.", "Seite: Holm mit Anschlaglöchern, Gehäuse mit Türfugen, Hauptschalter und Typenschild, das rechte Register mit Lamellenschraffur, sieben Gitterdrähten und dem eingedrückten Feld, beide verschlossenen Stutzen und das abgeschnittene Kabel hinten, Isolatoren mit Federwindungen. Front: das offene Fach mit beiden Verdichtern auf ihren Füßen, Klemmenkästen, Saugsammler und dem gedämmten Verdampfer auf seiner Konsole, darüber das trapezförmige Stirnblech mit den Kanten der Register, Deck und Düse. Draufsicht: Deck mit beiden Ventilatoröffnungen, Düsen, fünf Flügel und Nabe jedes Ventilators unter den Gitterringen und acht Tragdrähten, Motoren, Stutzen, Kabel und die Enden der Kanthölzer."),
        ("The two rails, the two coils and the isolator pairs coincide in the side view; the left stub lies behind the right one in the side view and both lie over each other in the plan; the cross rails lie behind the rails; one compressor, the evaporator and the fan motors lie behind the casing side and inside the cowls and are drawn under them.", "Die zwei Holme, die zwei Register und die Isolatorpaare fallen in der Seitenansicht zusammen; der linke Stutzen liegt in der Seitenansicht hinter dem rechten, in der Draufsicht liegen beide übereinander; die Querholme liegen hinter den Holmen; ein Verdichter, der Verdampfer und die Ventilatormotoren liegen hinter der Gehäuseseite und in den Düsen und sind darunter gezeichnet."),
        ("Screws, sheet folds, refrigerant piping except the suction header, receiver, switchgear behind the casing doors, the sling and the shackles.", "Schrauben, Blechkanten, Kältemittelleitungen außer dem Saugsammler, Sammler, Schaltgeräte hinter den Gehäusetüren, das Gehänge und die Schäkel."),
        ("Guard wires and hoops 4 mm as 0.13 mm strokes; door seams and coil edges as texture lines; the 25 mm panel (0.5 mm) and the 10 mm isolator plates (0.2 mm) stay filled.", "Gitterdrähte und Ringe 4 mm als 0,13-mm-Striche; Türfugen und Registerkanten als Texturlinien; die 25-mm-Klappe (0,5 mm) und die 10-mm-Isolatorplatten (0,2 mm) bleiben gefüllt."),
        ("Vertical fin lines on the coil, stipple on the dented patch, flat lines for the spring coils.", "Senkrechte Lamellenlinien auf dem Register, Punktierung auf dem eingedrückten Feld, flache Linien für die Federwindungen."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    100: D(
        ("Drawn for 1:100: bearers, rails with lifting holes, isolators as a spring on a 15 mm plate, lower casing with the open bay, the V between its end panels, deck, two cowls and the panel on the floor.", "Für 1:100 gezeichnet: Kanthölzer, Holme mit Anschlaglöchern, Isolatoren als Feder auf 15-mm-Platte, unteres Gehäuse mit offenem Fach, das V zwischen seinen Stirnblechen, Deck, zwei Düsen und die Klappe am Boden."),
        ("Side: rail, casing with the bay seam, coil with fin hatch, stubs and cable. Front: the bay with two plain compressor shells, their terminal boxes and the evaporator, end panel, deck and cowl. Plan: deck with both openings, cowls, blades, hubs, motors and four carrying wires.", "Seite: Holm, Gehäuse mit der Fuge des Fachs, Register mit Lamellenschraffur, Stutzen und Kabel. Front: das Fach mit zwei glatten Verdichtermänteln, ihren Klemmenkästen und dem Verdampfer, Stirnblech, Deck und Düse. Draufsicht: Deck mit beiden Öffnungen, Düsen, Flügel, Naben, Motoren und vier Tragdrähte."),
        ("The caps are one with their stubs; spring, cap plate and stud of an isolator are one spring; compressor feet and evaporator bracket are part of their bodies.", "Die Kappen sind eins mit ihren Stutzen; Feder, Deckplatte und Bolzen eines Isolators sind eine Feder; Verdichterfüße und Verdampferkonsole gehören zu ihren Körpern."),
        ("Type plate, main switch, door seams, dented fins, coil guard wires, the guard hoops, four of the eight carrying wires and the suction header.", "Typenschild, Hauptschalter, Türfugen, eingedrückte Lamellen, Gitterdrähte der Register, die Gitterringe, vier der acht Tragdrähte und der Saugsammler."),
        ("The four carrying wires as 0.13 mm strokes; the panel of 25 mm (0.25 mm) stays filled.", "Die vier Tragdrähte als 0,13-mm-Striche; die Klappe von 25 mm (0,25 mm) bleibt gefüllt."),
        ("Vertical fin lines on the coil.", "Senkrechte Lamellenlinien auf dem Register."),
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    200: D(
        ("Drawn for 1:200: bearers, plain rails, four isolator blocks, the lower casing with the bay as one open shell, the V between its end panels, a closed deck and two fan drums.", "Für 1:200 gezeichnet: Kanthölzer, glatte Holme, vier Isolatorblöcke, das untere Gehäuse mit dem Fach als einer offenen Schale, das V zwischen seinen Stirnblechen, ein geschlossenes Deck und zwei Ventilatortrommeln."),
        ("Side: rail, casing, coil, deck, drums and two stubs. Front: the open shell with two compressor shells and the evaporator, end panel, deck and drum. Plan: deck, two drums with the ring of the opening, stub.", "Seite: Holm, Gehäuse, Register, Deck, Trommeln und zwei Stutzen. Front: die offene Schale mit zwei Verdichtermänteln und dem Verdampfer, Stirnblech, Deck und Trommel. Draufsicht: Deck, zwei Trommeln mit dem Ring der Öffnung, Stutzen."),
        ("Cowl, guard, motor and impeller are one drum; bay floor, roof, walls and posts are one shell; an isolator is one block; cap and stub are one pipe.", "Düse, Gitter, Motor und Laufrad sind eine Trommel; Boden, Dach, Wände und Pfosten des Fachs sind eine Schale; ein Isolator ist ein Block; Kappe und Stutzen sind ein Rohr."),
        ("Lifting holes, terminal boxes, cable, fin hatch and every trace of use below 30 mm.", "Anschlaglöcher, Klemmenkästen, Kabel, Lamellenschraffur und jede Gebrauchsspur unter 30 mm."),
        ("Nothing is drawn as a stroke but the ring of the fan opening; the panel of 25 mm is a declared sheet.", "Nichts ist als Strich gezeichnet außer dem Ring der Ventilatoröffnung; die Klappe von 25 mm ist ein erklärtes Blech."),
        NONE_NOTE,
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
    500: D(
        ("Drawn for 1:500 as a few clean masses that keep the characteristic outline: two bearers, the lower block with the open bay at the front end, the V prism under its deck, two fan drums and the stub block; nothing is widened but the two stubs, merged into one block 100 mm wide and 400 mm high (0.2 x 0.8 mm on paper), and the drawn thickness of the panel.", "Für 1:500 als wenige klare Massen gezeichnet, die den kennzeichnenden Umriss halten: zwei Kanthölzer, der untere Block mit dem offenen Fach an der Stirnseite, das V-Prisma unter seinem Deck, zwei Ventilatortrommeln und der Stutzenblock; nichts ist verbreitert außer den zwei Stutzen, die zu einem Block von 100 mm Breite und 400 mm Höhe verschmolzen sind (0,2 x 0,8 mm auf dem Papier), und der gezeichneten Dicke der Klappe."),
        ("Side: bearers, isolator blocks, lower block, prism, drums, stub block. Front: the shell of the bay with the compressors and the evaporator as two dark fields that fill the opening, the V prism, drum, and the front bearer nearest. Plan: prism top, two drums, stub block, bearer ends.", "Seite: Kanthölzer, Isolatorblöcke, unterer Block, Prisma, Trommeln, Stutzenblock. Front: die Schale des Fachs mit den Verdichtern und dem Verdampfer als zwei dunklen Feldern, die die Öffnung füllen, das V-Prisma, Trommel und das vordere Kantholz zuvorderst. Draufsicht: Prismenoberseite, zwei Trommeln, Stutzenblock, Enden der Kanthölzer."),
        ("Base frame and casing are one block; coils, end panels and deck are one prism; the two stubs are one block.", "Grundrahmen und Gehäuse sind ein Block; Register, Stirnbleche und Deck sind ein Prisma; die zwei Stutzen sind ein Block."),
        ("Everything below 75 mm: lifting holes, cable, boxes, wires and every trace of use but the missing panel and the open bay.", "Alles unter 75 mm: Anschlaglöcher, Kabel, Kästen, Drähte und jede Gebrauchsspur außer der fehlenden Klappe und dem offenen Fach."),
        ("Nothing is a stroke; the panel of 25 mm is drawn 80 mm thick (0.16 mm) so that it prints, its body stays a declared sheet of 25 mm; the isolator blocks are drawn in the side view only.", "Nichts ist ein Strich; die Klappe von 25 mm ist 80 mm dick gezeichnet (0,16 mm), damit sie druckt, ihr Körper bleibt ein erklärtes Blech von 25 mm; die Isolatorblöcke sind nur in der Seitenansicht gezeichnet."),
        NONE_NOTE,
        STYLES_NOTE,
        OVERLAY_NOTE,
    ),
}

VOLUME_DECISIONS = {
    50: [
        T("Body: two bearers 140 x 140 x 1200 mm; four isolators as base plate, spring, cap plate and stud; two box rails 140 x 60 mm with their 50 mm lifting holes (closed by end plates, so modelled solid) and two cross rails; the closed part of the lower casing as one block (its inside is closed off by a bulkhead), the service bay hollow with floor, roof, two walls and two posts; in it two turned compressor shells on feet with terminal boxes and the suction header, and the insulated plate evaporator on its bracket; the V of two coils 105 mm thick with seven guard wires each (slender), two trapezoid end panels, the fan deck with two 740 mm openings, two cowl rings, guard hoops and eight carrying wires (slender), motors, hubs and five pitched blades per fan (declared sheets) on the fan bones; two stubs DN 50 with caps, the cut cable, and the removed panel on the floor.", "Körper: zwei Kanthölzer 140 x 140 x 1200 mm; vier Isolatoren als Grundplatte, Feder, Deckplatte und Bolzen; zwei Kastenholme 140 x 60 mm mit ihren 50-mm-Anschlaglöchern (mit Endblechen verschlossen, daher massiv modelliert) und zwei Querholme; der geschlossene Teil des unteren Gehäuses als ein Block (sein Inneres ist durch ein Schott abgeschlossen), das Wartungsfach hohl mit Boden, Dach, zwei Wänden und zwei Pfosten; darin zwei gedrehte Verdichtermäntel auf Füßen mit Klemmenkästen und Saugsammler und der gedämmte Plattenverdampfer auf seiner Konsole; das V aus zwei 105 mm dicken Registern mit je sieben Gitterdrähten (schlank), zwei trapezförmige Stirnbleche, das Ventilatordeck mit zwei Öffnungen von 740 mm, zwei Düsenringe, Gitterringe und acht Tragdrähte (schlank), Motoren, Naben und fünf angestellte Flügel je Ventilator (erklärte Bleche) auf den Ventilatorknochen; zwei Stutzen DN 50 mit Kappen, das abgeschnittene Kabel und die abgenommene Klappe am Boden."),
        T("Traces of use: the missing panel and the open bay, capped stubs and the cut cable as geometry; the dented fin patch 300 x 185 mm on the right coil and the type plate as texture sheets.", "Gebrauchsspuren: die fehlende Klappe und das offene Fach, verschlossene Stutzen und das abgeschnittene Kabel als Geometrie; das eingedrückte Lamellenfeld 300 x 185 mm am rechten Register und das Typenschild als Texturbleche."),
        T("Thermal: every body solid by reference in its region, plus the two 8 mm outlet patches of the warm air jets in the cowls. Structure: bearers, springs, rails, cross rails, end panels and deck by reference, four corner posts and two cross ties of the casing frame as the members of the unit, the isolator studs as joints, six mass markers (one per bearer, one per isolator pair, unit, panel).", "Thermisch: jeder Körper per Verweis in seiner Region, dazu die zwei 8 mm dicken Auslassflächen der Warmluftstrahlen in den Düsen. Tragwerk: Kanthölzer, Federn, Holme, Querholme, Stirnbleche und Deck per Verweis, vier Eckpfosten und zwei Querriegel des Gehäuserahmens als Stäbe des Geräts, die Isolatorbolzen als Gelenke, sechs Massenmarken (je Kantholz, je Isolatorpaar, Gerät, Klappe)."),
    ],
    100: [
        T("Body for 15 mm: an isolator is a spring of 80 mm on a 15 mm plate; the bay walls carry their posts as one L profile; the compressors are plain cylinders standing on the bay floor with their terminal boxes, the evaporator reaches down to the floor; the guards keep four carrying wires per fan (slender), the caps are one with the stubs of 66 mm; the blades stay declared sheets.", "Körper für 15 mm: ein Isolator ist eine Feder von 80 mm auf einer 15-mm-Platte; die Wände des Fachs tragen ihre Pfosten als ein L-Profil; die Verdichter sind glatte Zylinder auf dem Boden des Fachs mit ihren Klemmenkästen, der Verdampfer reicht bis zum Boden; die Gitter behalten vier Tragdrähte je Ventilator (schlank), die Kappen sind eins mit den Stutzen von 66 mm; die Flügel bleiben erklärte Bleche."),
        T("Left out: type plate, dented patch, coil guard wires, guard hoops, suction header, feet and bracket. Thermal by reference with 15 mm outlet patches; structure as at 1:50 without separate stud joints.", "Weggelassen: Typenschild, eingedrücktes Feld, Gitterdrähte der Register, Gitterringe, Saugsammler, Füße und Konsole. Thermisch per Verweis mit 15 mm dicken Auslassflächen; Tragwerk wie bei 1:50 ohne eigene Bolzengelenke."),
    ],
    200: [
        T("Body for 30 mm: isolators are blocks of 100 mm, the rails are plain, the bay is one open shell with 60 mm walls holding two compressor cylinders and the evaporator, the deck is closed and each fan with cowl, guard and motor is one drum of 0.80 m; the stubs are two plain pipes, the panel a declared sheet.", "Körper für 30 mm: Isolatoren sind Blöcke von 100 mm, die Holme sind glatt, das Fach ist eine offene Schale mit 60-mm-Wänden mit zwei Verdichterzylindern und dem Verdampfer, das Deck ist geschlossen, und jeder Ventilator mit Düse, Gitter und Motor ist eine Trommel von 0,80 m; die Stutzen sind zwei glatte Rohre, die Klappe ein erklärtes Blech."),
        T("Thermal by reference with 30 mm outlet patches on the drums; structure: bearers, isolator blocks, rails, end panels and deck by reference with 60 mm posts and ties.", "Thermisch per Verweis mit 30 mm dicken Auslassflächen auf den Trommeln; Tragwerk: Kanthölzer, Isolatorblöcke, Holme, Stirnbleche und Deck per Verweis mit 60-mm-Pfosten und Riegeln."),
    ],
    500: [
        T("Body for 75 mm: two bearers, four isolator blocks, base frame and closed casing as one lower block, the bay as one open shell down to the underside of the rails with two cylinders and the evaporator, coils, end panels and deck as one V prism, two fan drums; the two stubs of 60 mm are merged and widened into one block 100 x 100 x 400 mm so that they print; the panel is a declared sheet. The model is minimal.", "Körper für 75 mm: zwei Kanthölzer, vier Isolatorblöcke, Grundrahmen und geschlossenes Gehäuse als ein unterer Block, das Fach als eine offene Schale bis zur Unterkante der Holme mit zwei Zylindern und dem Verdampfer, Register, Stirnbleche und Deck als ein V-Prisma, zwei Ventilatortrommeln; die zwei Stutzen von 60 mm sind zu einem Block 100 x 100 x 400 mm verschmolzen und verbreitert, damit sie drucken; die Klappe ist ein erklärtes Blech. Das Modell ist minimal."),
        T("Thermal: own solids of 75 mm for base frame, casing, bay shell, both coils, end panels and deck so that every region keeps a solid; structure: rails, posts, ties, end frames and deck of 75 to 80 mm.", "Thermisch: eigene Körper von 75 mm für Grundrahmen, Gehäuse, Schale des Fachs, beide Register, Stirnbleche und Deck, damit jede Region einen Körper behält; Tragwerk: Holme, Pfosten, Riegel, Stirnrahmen und Deck von 75 bis 80 mm."),
    ],
}


def build():
    """🏗️ Assembles the asset document and writes it."""
    vols, reps = {}, {}
    builders = {50: (scale50, views50), 100: (scale100, views100), 200: (scale200, views200), 500: (scale500, views500)}
    for den, (vb, rb) in builders.items():
        body, th, st = vb()
        el, fr, pl = rb()
        vols[str(den)] = {"status": "authored", "denominator": den, "body": body, "thermal": th, "structure": st, "decisions": VOLUME_DECISIONS[den]}
        reps[str(den)] = {"status": "authored", "denominator": den, "validRange": VALID[den], "pens": PENS[den], "hatches": HATCHES[den], "geometry": {"elevation": el, "front": fr, "plan": pl}, "decisions": REP_DECISIONS[den]}
    asset = {
        "id": "used-air-cooled-chiller",
        "category": "components",
        "title": T("Used Air-Cooled Scroll Chiller", "Gebrauchter luftgekühlter Scroll-Kaltwassersatz"),
        "summary": SUMMARY,
        "tags": [{"id": i, "title": TAGS.get(i) or NEW_TAGS[i]} for i in TAG_IDS],
        "provenance": PROVENANCE,
        "dimensions": {"heightM": 1.84, "widthM": 2.1, "depthM": 1.2, "massKg": 502.1},
        "materials": MATERIALS,
        "rig": RIG,
        "volumes": vols,
        "anchors": ANCHORS,
        "representations": reps,
        "symbols": [],
        "poses": POSES,
        "clips": CLIPS,
        "thermal": THERMAL,
        "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print("[DEBUG] wrote", OUT, {k: (len(v["body"]), len(v["thermal"]), len(v["structure"])) for k, v in vols.items()})


if __name__ == "__main__":
    build()
