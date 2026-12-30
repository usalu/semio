"""🍂 Authoritative generator of `used-leaf-collection-cart`: a hand-pushed municipal leaf collection cart with a welded mesh cage after years of service.

Every number is hand-chosen in world metres (x ahead, y up, z left, ground y = 0) and converted to the bone frames; the script writes `🔣️.json` next to itself.
Run: `python3 author-used-leaf-collection-cart.py`.

@see ../../brief.md
@see ../../reports/used-leaf-collection-cart.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
G = 9.80665


def T(en, de):
    """🌍 Bilingual text."""
    return {"en": en, "de": de}


def r6(v):
    """✂️ Rounds a number for the document."""
    return round(v + 0.0, 6)


AXLE_Y, WHEEL_Z, TYRE_R = 0.20, 0.43, 0.20
HINGE = (0.485, 0.9625)
SLIDE = (-0.60, 0.302)
RAKE = (-0.635, 0.17, -0.40)
BAR = (-0.78, 1.02)
SKID = [(0.40, 0.26), (0.40, 0.25), (0.50, 0.22), (0.53, 0.23), (0.53, 0.245), (0.50, 0.26)]


def tip_angle():
    """📐 The angle at which the nose skids meet the ground when the chassis turns about the axle."""
    lo, hi = 0.0, 60.0
    for _ in range(60):
        mid = (lo + hi) / 2
        t = math.radians(mid)
        low = min(AXLE_Y - x * math.sin(t) + (y - AXLE_Y) * math.cos(t) for x, y in SKID)
        lo, hi = (mid, hi) if low > 0 else (lo, mid)
    return round(lo, 2)


TIP = tip_angle()
SLIDE_OUT = round((AXLE_Y + (SLIDE[1] - AXLE_Y) * math.cos(math.radians(TIP))) / math.sin(math.radians(TIP)) - SLIDE[0], 4)
HALF_OUT = round(SLIDE_OUT * 0.5, 4)
HALF_LIFT = round(TIP - math.degrees(math.asin((AXLE_Y + (SLIDE[1] - AXLE_Y) * math.cos(math.radians(TIP)) - (SLIDE[0] + HALF_OUT) * math.sin(math.radians(TIP))) / 1.055)), 2)
PUSH_TILT = 5.0
TURN_M = round(2 * math.pi * TYRE_R, 4)
WALK_MS = 1.1
TURN_S = round(TURN_M / WALK_MS, 4)

BONES = [
    {"id": "axle", "parent": None, "title": T("Axle, from its centre ahead; it stays level while the chassis tips on it", "Achse, von ihrer Mitte nach vorn; sie bleibt waagrecht, während das Fahrgestell auf ihr kippt"), "x": 0, "y": AXLE_Y, "angleDeg": 0, "lengthM": 0.2, "joint": {"type": "fixed"}},
    {"id": "wheel-r", "parent": "axle", "title": T("Right wheel with the old red rim, from the hub to the tread", "Rechtes Rad mit der alten roten Felge, von der Nabe zur Lauffläche"), "x": 0, "y": 0, "z": -WHEEL_Z, "angleDeg": 0, "lengthM": TYRE_R, "joint": {"type": "revolute"}},
    {"id": "wheel-l", "parent": "axle", "title": T("Left wheel with the replaced galvanised rim, from the hub to the tread", "Linkes Rad mit der ersetzten verzinkten Felge, von der Nabe zur Lauffläche"), "x": 0, "y": 0, "z": WHEEL_Z, "angleDeg": 0, "lengthM": TYRE_R, "joint": {"type": "revolute"}},
    {"id": "chassis", "parent": "axle", "title": T("Tube frame with cage, deck, legs and push bar, from the axle to the nose", "Rohrrahmen mit Gitterkorb, Boden, Stützen und Schiebebügel, von der Achse zur Nase"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.5, "joint": {"type": "revolute", "minDeg": -30, "maxDeg": 8}},
    {"id": "gate", "parent": "chassis", "title": T("Top-hung front gate, from its hinge down to the drop bolt", "Oben angeschlagene Frontklappe, vom Scharnier hinab zum Fallriegel"), "x": HINGE[0], "y": round(HINGE[1] - AXLE_Y, 6), "angleDeg": -90, "lengthM": 0.66, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 135}},
    {"id": "leaves-slide", "parent": "chassis", "title": T("Path of the leaf load along the deck and out through the gate", "Weg der Laubladung über den Boden und durch die Klappe hinaus"), "x": SLIDE[0], "y": round(SLIDE[1] - AXLE_Y, 6), "angleDeg": 0, "lengthM": 0.3, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.5}},
    {"id": "leaves", "parent": "leaves-slide", "title": T("Leaf load, from its rear lower edge ahead", "Laubladung, von ihrer hinteren Unterkante nach vorn"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 1.055, "joint": {"type": "revolute", "minDeg": -5, "maxDeg": 35}},
    {"id": "rake", "parent": "chassis", "title": T("Leaf rake in the rack, from the handle foot up to the tine tips", "Laubbesen im Halter, vom Stielfuß hinauf zu den Zinkenspitzen"), "x": RAKE[0], "y": round(RAKE[1] - AXLE_Y, 6), "z": RAKE[2], "angleDeg": 90, "lengthM": 1.6, "joint": {"type": "fixed"}},
]
FR = {}
for b in BONES:
    if b["parent"] is None:
        FR[b["id"]] = (b["x"], b["y"], b.get("z", 0.0), b["angleDeg"])
    else:
        px, py, pz, pa = FR[b["parent"]]
        c, s = math.cos(math.radians(pa)), math.sin(math.radians(pa))
        FR[b["id"]] = (px + c * b["x"] - s * b["y"], py + s * b["x"] + c * b["y"], pz + b.get("z", 0.0), pa + b["angleDeg"])


def loc(bone, x, y):
    """📐 World (x, y) to the bone-local (u, v) of the rest frame."""
    ox, oy, _, a = FR[bone]
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return (r6(c * (x - ox) + s * (y - oy)), r6(-s * (x - ox) + c * (y - oy)))


def lw(bone, z):
    """↔️ World z to the bone-local w."""
    return r6(z - FR[bone][2])


def rect(x0, y0, x1, y1):
    """⬛ Counter-clockwise rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def circle(cx, cy, r, n=24):
    """⭕ Counter-clockwise circle polygon."""
    return [(r6(cx + r * math.cos(2 * math.pi * k / n)), r6(cy + r * math.sin(2 * math.pi * k / n))) for k in range(n)]


def ccw(poly):
    """🔄 Orients a polygon counter-clockwise."""
    a = sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))
    return list(poly) if a > 0 else list(reversed(poly))


def bar(p0, p1, width):
    """📏 The rectangle of a straight bar between two points of the elevation."""
    dx, dy = p1[0] - p0[0], p1[1] - p0[1]
    n = math.hypot(dx, dy)
    nx, ny = -dy / n * width / 2, dx / n * width / 2
    return [(p0[0] - nx, p0[1] - ny), (p1[0] - nx, p1[1] - ny), (p1[0] + nx, p1[1] + ny), (p0[0] + nx, p0[1] + ny)]


def fan(apex, r0, r1, half_deg, n):
    """🪭 The outline of the tine fan of the rake, opening upwards from its apex."""
    pts = []
    for k in range(n + 1):
        a = math.radians(-half_deg + 2 * half_deg * k / n)
        pts.append((apex[0] + r1 * math.sin(a), apex[1] + r1 * math.cos(a)))
    for k in (1, 0):
        a = math.radians(half_deg * (1 if k else -1))
        pts.append((apex[0] + r0 * math.sin(a), apex[1] + r0 * math.cos(a)))
    return pts


MAT = [
    {"id": "steel-galvanised", "title": T("Hot-dip galvanised S235 steel tube, weathered dull grey", "Feuerverzinktes Stahlrohr S235, stumpfgrau verwittert"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "literature", "reference": "incropera-2018"},
    {"id": "mesh-galvanised", "title": T("Welded wire mesh 50 x 50 x 4 mm, galvanised, rust at the weld spots", "Punktgeschweißtes Gitter 50 x 50 x 4 mm, verzinkt, Rost an den Schweißpunkten"), "emissivity": 0.45, "solarAbsorptivity": 0.72, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "literature", "reference": "incropera-2018"},
    {"id": "plywood-film-faced", "title": T("Film-faced birch plywood 12 mm, film worn through to the veneer", "Siebdruckplatte Birke 12 mm, Film bis aufs Furnier abgewetzt"), "emissivity": 0.9, "solarAbsorptivity": 0.8, "densityKgM3": 700, "conductivityWmK": 0.17, "specificHeatJKgK": 1600, "elasticModulusPa": 9.0e9, "strengthPa": 3.0e7, "source": "literature", "reference": "iso-10456-2007"},
    {"id": "rubber", "title": T("Rubber of the pneumatic tyres, feet and grip sleeves, chalked and cracked", "Gummi der Luftreifen, Füße und Griffhülsen, ausgekreidet und rissig"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": 1200, "conductivityWmK": 0.17, "specificHeatJKgK": 1400, "elasticModulusPa": 5.0e6, "source": "literature", "reference": "iso-10456-2007"},
    {"id": "steel-red-paint", "title": T("Pressed steel rim, oxide red paint faded and chipped", "Stahlblechfelge, oxidroter Lack verblasst und abgeplatzt"), "emissivity": 0.9, "solarAbsorptivity": 0.62, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "literature", "reference": "berdahl-2008"},
    {"id": "leaf-litter", "title": T("Moist matted autumn leaves", "Feuchtes verfilztes Herbstlaub"), "emissivity": 0.95, "solarAbsorptivity": 0.75, "densityKgM3": 275, "conductivityWmK": 0.1, "specificHeatJKgK": 2000, "source": "authored-estimate", "reference": "epa-2016"},
    {"id": "ash-wood", "title": T("Ash handle, greyed and split at the foot", "Eschenstiel, vergraut und am Fuß gespalten"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": 690, "conductivityWmK": 0.18, "specificHeatJKgK": 1600, "elasticModulusPa": 1.3e10, "strengthPa": 4.0e7, "source": "literature", "reference": "en-338-2016"},
    {"id": "spring-steel", "title": T("Flat spring-steel tines, surface rust", "Flache Federstahlzinken, Flugrost"), "emissivity": 0.75, "solarAbsorptivity": 0.8, "densityKgM3": 7850, "conductivityWmK": 45, "specificHeatJKgK": 460, "elasticModulusPa": 2.06e11, "strengthPa": 1.1e9, "source": "literature", "reference": "incropera-2018"},
]
REGIONS = {
    "frame": ("Galvanised tube frame, push bar, axle, gate frame and rack, dull and scratched", "Verzinkter Rohrrahmen, Schiebebügel, Achse, Klappenrahmen und Halter, stumpf und verkratzt", "surface", "steel-galvanised", "cylinder", 0.5, 0.002, "metal", 0.03, 0.62),
    "mesh": ("Welded mesh of the cage and gate, bent in on the right side", "Schweißgitter von Korb und Klappe, rechts eingedrückt", "surface", "mesh-galvanised", "vertical-plate", 0.5, 0.001, "metal", 0.004, 0.8),
    "deck": ("Film-faced plywood deck, worn", "Siebdruckboden, abgewetzt", "surface", "plywood-film-faced", "horizontal-plate-up", 0.3, 0.012, "timber", 0.6, 0.38),
    "rubber": ("Tyres, leg feet and grip sleeves", "Reifen, Stützenfüße und Griffhülsen", "tyre", "rubber", "cylinder", 0.4, 0.008, "polymer", 0.4, 0.16),
    "rim-red": ("Old red rim of the right wheel", "Alte rote Felge des rechten Rads", "surface", "steel-red-paint", "vertical-plate", 0.4, 0.002, "metal", 0.22, 0.42),
    "leaves": ("Leaf load in the cage", "Laubladung im Korb", "surface", "leaf-litter", "horizontal-plate-up", 0.7, 0.05, "insulation", 0.6, 0.52),
    "rake-handle": ("Ash handle of the leaf rake", "Eschenstiel des Laubbesens", "surface", "ash-wood", "cylinder", 0.7, 0.014, "timber", 0.028, 0.74),
    "rake-head": ("Tine fan and ferrule of the leaf rake", "Zinkenfächer und Tülle des Laubbesens", "surface", "spring-steel", "vertical-plate", 0.8, 0.002, "metal", 0.3, 0.34),
}
AREA = {"frame": 2.2, "mesh": 4.6, "deck": 1.4, "rubber": 0.7, "rim-red": 0.15, "leaves": 2.59, "rake-handle": 0.11, "rake-head": 0.14}
AREA_FILE = os.path.join(HERE, "author-areas.json")
if os.path.exists(AREA_FILE):
    AREA.update(json.load(open(AREA_FILE)))


class Scale:
    """🗂️ One authored scale: body solids, the 2D shapes of the three views, thermal references, structure solids and the masses of its parts."""

    def __init__(self, denominator):
        self.d = denominator
        self.body, self.thermal, self.structure = [], [], []
        self.views = {"elevation": [], "front": [], "plan": []}
        self.mass = {}
        self.n = 0

    def put(self, view, shape, depth):
        self.n += 1
        shape["z"] = round(2 + depth + self.n * 1e-4, 4)
        self.views[view].append(shape)

    def part(self, sid, bone, solid, region, role, tone, shapes, box, member=False, joint=False, sheet=False, slender=False, kg=0.0, thermal=True, hatch=None, material=None):
        mat = material or REGIONS[region][3]
        s = {"id": sid, "bone": bone, "material": mat, "role": role, "tone": tone if tone is not None else REGIONS[region][9]}
        s.update(solid)
        if sheet:
            s["sheet"] = True
        if slender:
            s["slender"] = True
        self.body.append(s)
        if thermal:
            self.thermal.append({"id": "th-" + sid, "of": sid, "region": region})
        if member:
            self.structure.append({"id": "m-" + sid, "of": sid, "member": bone, "part": "member"})
            if sid == "leaf-load":
                self.structure[-1]["members"] = ["leaves-slide"]
        if joint:
            self.structure.append({"id": "j-" + sid, "of": sid, "member": bone, "part": "joint"})
        (x0, x1), (y0, y1), (z0, z1) = box
        depth = {"elevation": -(z0 + z1) / 2 * 0.5, "front": x1 * 0.3, "plan": y1 * 0.3}
        for view, shp in shapes.items():
            base = {"id": sid, "bone": bone, "role": role, "filled": True, "tone": s["tone"], "region": region, "material": mat}
            if hatch:
                base["hatch"] = hatch
            base.update(shp)
            self.put(view, base, depth[view] + (0.002 if role == "detail" else 0))
        if kg:
            cu, cv = loc(bone, (x0 + x1) / 2, (y0 + y1) / 2)
            m, su, sv = self.mass.get(bone, (0.0, 0.0, 0.0))
            self.mass[bone] = (m + kg, su + kg * cu, sv + kg * cv)

    def prism(self, sid, bone, poly, z0, z1, region, role="body", tone=None, views="efp", **kw):
        prof = [list(p) for p in ccw([loc(bone, x, y) for x, y in poly])]
        solid = {"kind": "extrude", "plane": "xy", "profile": prof, "from": lw(bone, z0), "to": lw(bone, z1)}
        hint = {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
        shapes = {}
        for key, view in (("e", "elevation"), ("f", "front"), ("p", "plan")):
            if key in views:
                shapes[view] = {"kind": "poly", "points": prof, "closed": True}
                if key != "e":
                    shapes[view]["solid"] = hint
        xs, ys = [p[0] for p in poly], [p[1] for p in poly]
        self.part(sid, bone, solid, region, role, tone, shapes, ((min(xs), max(xs)), (min(ys), max(ys)), (z0, z1)), **kw)

    def box(self, sid, bone, x0, x1, y0, y1, z0, z1, region, **kw):
        self.prism(sid, bone, rect(x0, y0, x1, y1), z0, z1, region, **kw)

    def cylw(self, sid, bone, cx, cy, r, z0, z1, region, role="body", tone=None, views="efp", **kw):
        u, v = loc(bone, cx, cy)
        solid = {"kind": "extrude", "plane": "xy", "profile": [list(p) for p in circle(u, v, r)], "from": lw(bone, z0), "to": lw(bone, z1)}
        hint = {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
        shapes = {}
        for key, view in (("e", "elevation"), ("f", "front"), ("p", "plan")):
            if key in views:
                shapes[view] = {"kind": "ellipse", "cx": u, "cy": v, "rx": r6(r), "ry": r6(r)}
                if key != "e":
                    shapes[view]["solid"] = hint
        self.part(sid, bone, solid, region, role, tone, shapes, ((cx - r, cx + r), (cy - r, cy + r), (z0, z1)), **kw)

    def cylu(self, sid, bone, u0, u1, r, region, role="body", tone=None, **kw):
        ox, oy, oz, _ = FR[bone]
        solid = {"kind": "extrude", "plane": "yz", "profile": [list(p) for p in circle(0, 0, r, 16)], "from": r6(u0), "to": r6(u1)}
        ring = [list(p) for p in circle(0, 0, r, 16)]
        hint = {"kind": "extruded", "sweep": "u", "z0": r6(u0), "z1": r6(u1)}
        shapes = {"elevation": {"kind": "poly", "points": [list(p) for p in rect(u0, -r, u1, r)], "closed": True}, "front": {"kind": "poly", "points": ring, "closed": True, "solid": hint}, "plan": {"kind": "poly", "points": ring, "closed": True, "solid": hint}}
        self.part(sid, bone, solid, region, role, tone, shapes, ((ox - r, ox + r), (oy + u0, oy + u1), (oz - r, oz + r)), **kw)

    def vprism(self, sid, bone, poly_xz, y0, y1, region, role="body", tone=None, views="efp", **kw):
        ox, oy, oz, _ = FR[bone]
        wu = ccw([(r6(z - oz), r6(x - ox)) for x, z in poly_xz])
        solid = {"kind": "extrude", "plane": "zx", "profile": [list(p) for p in wu], "from": r6(y0 - oy), "to": r6(y1 - oy)}
        uw = [[p[1], p[0]] for p in wu]
        hint = {"kind": "extruded", "sweep": "v", "z0": r6(y0 - oy), "z1": r6(y1 - oy)}
        xs, zs = [p[0] for p in poly_xz], [p[1] for p in poly_xz]
        shapes = {}
        if "e" in views:
            shapes["elevation"] = {"kind": "poly", "points": [list(loc(bone, x, y)) for x, y in rect(min(xs), y0, max(xs), y1)], "closed": True}
        for key, view in (("f", "front"), ("p", "plan")):
            if key in views:
                shapes[view] = {"kind": "poly", "points": uw, "closed": True, "solid": hint}
        self.part(sid, bone, solid, region, role, tone, shapes, ((min(xs), max(xs)), (y0, y1), (min(zs), max(zs))), **kw)

    def dome(self, sid, bone, cx, y0, prof, region, role="body", tone=None, z=None, **kw):
        ox, oy, oz, _ = FR[bone]
        z = oz if z is None else z
        u, v = loc(bone, cx, y0)
        solid = {"kind": "revolve", "profile": [[0, 0]] + [[r6(h), r6(r)] for h, r in prof], "axis": [0, 1, 0], "origin": [u, v, lw(bone, z)]}
        ring = [[r6(u + r), r6(v + h)] for h, r in prof if r > 0] + [[r6(u - r), r6(v + h)] for h, r in reversed(prof)]
        hint = {"kind": "revolved", "axisBone": bone, "axis": "v", "axisX": r6(cx - ox)}
        if z != oz:
            hint["axisZ"] = r6(z - oz)
        R, H = max(r for _, r in prof), max(h for h, _ in prof)
        shapes = {"elevation": {"kind": "poly", "points": ring, "closed": True}, "front": {"kind": "poly", "points": ring, "closed": True, "solid": hint}, "plan": {"kind": "poly", "points": ring, "closed": True, "solid": hint}}
        self.part(sid, bone, solid, region, role, tone, shapes, ((cx - R, cx + R), (y0, y0 + H), (z - R, z + R)), **kw)

    def turned(self, sid, bone, prof, z0, z1, region, role="body", tone=None, views="efp", **kw):
        solid = {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in prof], "axis": [0, 0, 1], "origin": [0, 0, 0]}
        ox, oy, _, _ = FR[bone]
        R = max(r for _, r in prof)
        hint = {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}
        shapes = {}
        for key, view in (("e", "elevation"), ("f", "front"), ("p", "plan")):
            if key in views:
                shapes[view] = {"kind": "ellipse", "cx": 0, "cy": 0, "rx": r6(R), "ry": r6(R)}
                if key != "e":
                    shapes[view]["solid"] = hint
        self.part(sid, bone, solid, region, role, tone, shapes, ((ox - R, ox + R), (oy - R, oy + R), (z0, z1)), **kw)

    def wires(self, sid, bone, a, b, step, count, radius=0.002):
        pa, pb = list(loc(bone, a[0], a[1])) + [lw(bone, a[2])], list(loc(bone, b[0], b[1])) + [lw(bone, b[2])]
        su, sv = loc(bone, FR[bone][0] + step[0], FR[bone][1] + step[1])
        s = {"id": sid, "bone": bone, "material": "mesh-galvanised", "role": "texture", "tone": 0.45, "kind": "capsule", "p0": pa, "p1": pb, "r0": radius, "r1": radius, "slender": True}
        if count > 1:
            s["repeat"] = {"count": count, "translation": [su, sv, r6(step[2])]}
        self.body.append(s)

    def stroke(self, sid, bone, pts, region, role="texture", tone=0.3, closed=False, view="elevation", depth=0.6):
        if role == "texture" and self.d >= 200:
            role = "detail"
        self.put(view, {"id": sid, "bone": bone, "role": role, "filled": False, "tone": tone, "region": region, "kind": "poly", "points": [list(loc(bone, x, y)) for x, y in pts], "closed": closed}, depth)

    def ring(self, sid, bone, cx, cy, r, region, role="texture", tone=0.3, depth=0.6):
        if role == "texture" and self.d >= 200:
            role = "detail"
        u, v = loc(bone, cx, cy)
        self.put("elevation", {"id": sid, "bone": bone, "role": role, "filled": False, "tone": tone, "region": region, "kind": "ellipse", "cx": u, "cy": v, "rx": r6(r), "ry": r6(r)}, depth)

    def face(self, sid, bone, view, pts, at, region, role="texture", tone=0.3, closed=True):
        if role == "texture" and self.d >= 200:
            role = "detail"
        ox, oy, oz, a = FR[bone]
        if not closed and len(pts) == 2:
            (a0, b0), (a1, b1) = pts
            n = math.hypot(a1 - a0, b1 - b0)
            da, db = -(b1 - b0) / n * 0.002, (a1 - a0) / n * 0.002
            pts, closed = [(a0 - da, b0 - db), (a1 - da, b1 - db), (a1 + da, b1 + db), (a0 + da, b0 + db)], True
        if view == "front" and a == 0:
            prof, hint = [[r6(y - oy), r6(z - oz)] for z, y in pts], {"kind": "extruded", "sweep": "u", "z0": r6(at - ox - 0.0005), "z1": r6(at - ox + 0.0005)}
        elif view == "front":
            prof, hint = [[r6(oy - y), r6(z - oz)] for z, y in pts], {"kind": "extruded", "sweep": "v", "z0": r6(at - ox - 0.0005), "z1": r6(at - ox + 0.0005)}
        else:
            prof, hint = [[r6(x - ox), r6(z - oz)] for x, z in pts], {"kind": "extruded", "sweep": "v", "z0": r6(at - oy - 0.0005), "z1": r6(at - oy + 0.0005)}
        self.put(view, {"id": sid, "bone": bone, "role": role, "filled": False, "tone": tone, "region": region, "kind": "poly", "points": prof, "closed": closed, "solid": hint}, 0.6)


def tilted(S, a, b, y0, y1):
    """📐 Turns the last solid into a true 1 mm panel standing between two plan points (x, z), so a bent mesh field stays a sheet."""
    ox, oy, oz, _ = FR["chassis"]
    length, phi = math.hypot(b[0] - a[0], b[1] - a[1]), -math.atan2(b[1] - a[1], b[0] - a[0])
    solid = S.body[-1]
    for key in ("plane", "profile", "from", "to"):
        del solid[key]
    solid.update({"kind": "box", "size": [r6(length), r6(y1 - y0), 0.001], "transform": {"rotation": [0, r6(math.sin(phi / 2)), 0, r6(math.cos(phi / 2))], "translation": [r6((a[0] + b[0]) / 2 - ox), r6((y0 + y1) / 2 - oy), r6((a[1] + b[1]) / 2 - oz)]}})


SIDES = (("r", -1), ("l", 1))


def span(sign, a, b):
    """↔️ The lateral interval of a part on one side of the cart."""
    return (sign * a, sign * b) if sign > 0 else (sign * b, sign * a)


TYRE_50 = [(-0.05, 0.11), (-0.05, 0.172), (-0.042, 0.19), (-0.022, 0.2), (0.022, 0.2), (0.042, 0.19), (0.05, 0.172), (0.05, 0.11), (-0.05, 0.11)]
RIM_50 = [(-0.04, 0), (-0.04, 0.03), (-0.012, 0.04), (-0.012, 0.09), (-0.033, 0.1), (-0.033, 0.113), (0.033, 0.113), (0.033, 0.1), (0.012, 0.09), (0.012, 0.04), (0.04, 0.03), (0.04, 0)]
TYRE_100 = [(-0.05, 0.11), (-0.05, 0.18), (-0.03, 0.2), (0.03, 0.2), (0.05, 0.18), (0.05, 0.11), (-0.05, 0.11)]
RIM_100 = [(-0.04, 0), (-0.04, 0.035), (-0.015, 0.035), (-0.015, 0.095), (-0.033, 0.113), (0.033, 0.113), (0.015, 0.095), (0.015, 0.035), (0.04, 0.035), (0.04, 0)]
TYRE_200 = [(-0.05, 0.11), (-0.05, 0.2), (0.05, 0.2), (0.05, 0.11), (-0.05, 0.11)]
RIM_200 = [(-0.035, 0), (-0.035, 0.113), (0.035, 0.113), (0.035, 0)]
RIM_500 = [(-0.05, 0), (-0.05, 0.113), (0.05, 0.113), (0.05, 0)]
SLUMP_50 = [(0, 1), (0.22, 0.95), (0.5, 0.82), (0.76, 0.58), (0.93, 0.28), (0.985, 0.11), (1, 0)]
SLUMP_100 = [(0, 1), (0.3, 0.9), (0.7, 0.64), (0.94, 0.26), (1, 0)]
SLUMP_200 = [(0, 1), (0.5, 0.8), (0.9, 0.36), (1, 0)]
SLUMP_500 = [(0, 1), (0.55, 0.76), (0.92, 0.32), (1, 0)]
MOUNDS_50 = [("leaf-load", -0.30, 0.01, 0.30, 0.34, 10.0), ("leaf-mound-rear", -0.07, -0.02, 0.28, 0.38, 8.0), ("leaf-mound-front", 0.17, 0.02, 0.285, 0.30, 7.0), ("leaf-lump-a", -0.42, 0.14, 0.17, 0.22, 2.5), ("leaf-lump-b", 0.30, -0.13, 0.155, 0.20, 1.5), ("leaf-lump-c", -0.44, -0.13, 0.16, 0.20, 1.5), ("leaf-lump-d", 0.05, 0.17, 0.14, 0.19, 1.5), ("leaf-lump-e", 0.33, 0.17, 0.125, 0.17, 1.0), ("leaf-lump-f", -0.17, -0.17, 0.12, 0.18, 1.0)]
MOUNDS_100 = [("leaf-load", -0.30, 0.01, 0.30, 0.34, 0), ("leaf-mound-rear", -0.06, -0.02, 0.28, 0.38, 0), ("leaf-mound-front", 0.17, 0.02, 0.285, 0.30, 0), ("leaf-lump-a", -0.43, 0.13, 0.17, 0.22, 0), ("leaf-lump-b", 0.30, -0.13, 0.155, 0.20, 0), ("leaf-lump-d", 0.06, 0.16, 0.15, 0.19, 0)]
MOUNDS_200 = [("leaf-load", -0.29, 0.01, 0.31, 0.35, 0), ("leaf-mound", -0.03, -0.01, 0.28, 0.38, 0), ("leaf-mound-front", 0.165, 0.01, 0.29, 0.30, 0)]
MOUNDS_500 = [("leaf-load", -0.27, 0.0, 0.32, 0.37, 0), ("leaf-mound", 0.14, 0.0, 0.31, 0.32, 0)]


def heap(S, mounds, slump, hatch):
    """🍂 The leaf load as overlapping mounds with slumped flanks on the deck: it has no wall of the cage in it, so it is a heap in the cage and on the ground."""
    for k, (sid, cx, z, radius, height, kg) in enumerate(mounds):
        S.dome(sid, "leaves", cx, SLIDE[1], [(height * h, radius * r) for h, r in slump], "leaves", tone=None if k < 3 else 0.56, z=z, hatch=hatch if k < 3 else None, member=k == 0, kg=kg)
RIM_OF = {"r": ("rim-red", None), "l": ("frame", 0.7)}
FAN_APEX = (RAKE[0], RAKE[1] + 1.27)


def build_50():
    """🔬 1:50 (smallest feature 7.5 mm): the cart as built, every tube, panel, hinge eye and mesh wire."""
    S = Scale(50)
    S.cylw("axle-rod", "axle", 0, AXLE_Y, 0.0125, -0.49, 0.49, "frame", tone=0.5, member=True, kg=3.78)
    for side, s in SIDES:
        z0, z1 = span(s, 0.32, 0.35)
        S.box(f"post-rear-{side}", "chassis", -0.65, -0.62, 0.02, 1.0, z0, z1, "frame", member=True, kg=1.68 * 0.98)
        S.box(f"post-front-{side}", "chassis", 0.47, 0.50, 0.26, 1.0, z0, z1, "frame", member=True, kg=1.68 * 0.74)
        S.box(f"rail-bottom-{side}", "chassis", -0.62, 0.47, 0.26, 0.29, z0, z1, "frame", member=True, kg=1.68 * 1.09)
        S.box(f"rail-top-{side}", "chassis", -0.62, 0.47, 0.97, 1.0, z0, z1, "frame", member=True, kg=1.68 * 1.09)
        S.box(f"foot-{side}", "chassis", -0.655, -0.615, 0.0, 0.02, *span(s, 0.315, 0.355), "rubber", kg=0.05)
        S.prism(f"skid-{side}", "chassis", SKID, z0, z1, "frame", tone=0.5, kg=0.35)
        S.box(f"axle-bracket-{side}", "chassis", -0.03, 0.03, 0.18, 0.26, *span(s, 0.331, 0.339), "frame", role="detail", tone=0.5, joint=True, kg=0.4)
        S.prism(f"handle-arm-{side}", "chassis", bar((-0.635, 0.985), BAR, 0.027), *span(s, 0.3215, 0.3485), "frame", member=True, kg=1.40 * 0.15)
        S.cylw(f"hinge-eye-{side}", "gate", HINGE[0], HINGE[1], 0.0075, *span(s, 0.18, 0.22), "frame", role="detail", tone=0.45, joint=True, kg=0.1)
        S.box(f"gate-stile-{side}", "gate", 0.475, 0.495, 0.325, 0.935, *span(s, 0.29, 0.31), "frame", tone=0.58, member=True, kg=1.05 * 0.61)
        wb = "wheel-" + side
        zc = s * WHEEL_Z
        S.turned(f"tyre-{side}", wb, TYRE_50, zc - 0.05, zc + 0.05, "rubber", member=True, kg=1.7)
        region, tone = RIM_OF[side]
        S.turned(f"rim-{side}", wb, RIM_50, zc - 0.04, zc + 0.04, region, role="detail", tone=tone, views="e", joint=True, kg=1.5)
        S.box(f"valve-{side}", wb, 0.08, 0.088, AXLE_Y - 0.004, AXLE_Y + 0.004, *span(s, WHEEL_Z + 0.012, WHEEL_Z + 0.034), "rubber", role="detail", tone=0.1, views="e")
    for name, x0 in (("rear", -0.65), ("mid-a", -0.27), ("mid-b", 0.10), ("front", 0.47)):
        S.box(f"cross-bottom-{name}", "chassis", x0, x0 + 0.03, 0.26, 0.29, -0.32, 0.32, "frame", member=True, kg=1.68 * 0.64)
    for name, x0 in (("rear", -0.65), ("front", 0.47)):
        S.box(f"cross-top-{name}", "chassis", x0, x0 + 0.03, 0.97, 1.0, -0.32, 0.32, "frame", member=True, kg=1.68 * 0.64)
    S.cylw("handle-bar", "chassis", BAR[0], BAR[1], 0.0135, -0.36, 0.36, "frame", member=True, kg=1.40 * 0.72)
    S.cylw("grip-r", "chassis", BAR[0], BAR[1], 0.017, -0.30, -0.05, "rubber", tone=0.2, kg=0.06)
    S.cylw("grip-l", "chassis", BAR[0], BAR[1], 0.017, 0.07, 0.30, "rubber", tone=0.2, kg=0.06)
    S.box("deck", "chassis", -0.62, 0.47, 0.29, 0.302, -0.32, 0.32, "deck", sheet=True, member=True, kg=1.09 * 0.64 * 0.012 * 700)
    kgm2 = 3.95
    S.box("mesh-side-l", "chassis", -0.622, 0.472, 0.288, 0.972, 0.3345, 0.3355, "mesh", role="glazing", sheet=True, views="e", kg=kgm2 * 1.09 * 0.68)
    S.box("mesh-side-r-rear", "chassis", -0.622, -0.28, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True, views="e", kg=kgm2 * 0.34 * 0.68)
    S.box("mesh-side-r-front", "chassis", 0.02, 0.472, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True, views="e", kg=kgm2 * 0.45 * 0.68)
    S.vprism("mesh-dent-rear", "chassis", [(-0.28, -0.3355), (-0.14, -0.2955), (-0.14, -0.2945), (-0.28, -0.3345)], 0.288, 0.962, "mesh", role="glazing", sheet=True, kg=kgm2 * 0.146 * 0.674)
    tilted(S, (-0.28, -0.335), (-0.14, -0.295), 0.288, 0.962)
    S.vprism("mesh-dent-front", "chassis", [(-0.14, -0.2955), (0.02, -0.3355), (0.02, -0.3345), (-0.14, -0.2945)], 0.288, 0.962, "mesh", role="glazing", sheet=True, kg=kgm2 * 0.165 * 0.674)
    tilted(S, (-0.14, -0.295), (0.02, -0.335), 0.288, 0.962)
    S.box("mesh-rear", "chassis", -0.6355, -0.6345, 0.288, 0.972, -0.322, 0.322, "mesh", role="glazing", sheet=True, views="fp", kg=kgm2 * 0.64 * 0.68)
    S.box("gate-top", "gate", 0.475, 0.495, 0.935, 0.955, -0.31, 0.31, "frame", tone=0.58, member=True, kg=1.05 * 0.62)
    S.box("gate-bottom", "gate", 0.475, 0.495, 0.305, 0.325, -0.31, 0.31, "frame", tone=0.58, member=True, kg=1.05 * 0.62)
    S.box("gate-mesh", "gate", 0.4845, 0.4855, 0.32, 0.94, -0.295, 0.295, "mesh", role="glazing", sheet=True, views="fp", kg=kgm2 * 0.59 * 0.62)
    S.box("gate-bolt", "gate", 0.495, 0.507, 0.30, 0.37, -0.012, 0.012, "frame", role="detail", tone=0.4, kg=0.12)
    S.wires("wire-side-l-v", "chassis", (-0.57, 0.29, 0.335), (-0.57, 0.97, 0.335), (0.05, 0, 0), 21)
    S.wires("wire-side-l-h", "chassis", (-0.62, 0.34, 0.335), (0.47, 0.34, 0.335), (0, 0.05, 0), 13)
    S.wires("wire-side-r-rear-v", "chassis", (-0.57, 0.29, -0.335), (-0.57, 0.97, -0.335), (0.05, 0, 0), 6)
    S.wires("wire-side-r-front-v", "chassis", (0.03, 0.29, -0.335), (0.03, 0.97, -0.335), (0.05, 0, 0), 9)
    S.wires("wire-side-r-rear-h", "chassis", (-0.62, 0.34, -0.335), (-0.28, 0.34, -0.335), (0, 0.05, 0), 13)
    S.wires("wire-side-r-front-h", "chassis", (0.02, 0.34, -0.335), (0.47, 0.34, -0.335), (0, 0.05, 0), 13)
    S.wires("wire-dent-a-h", "chassis", (-0.28, 0.34, -0.335), (-0.14, 0.34, -0.295), (0, 0.05, 0), 13)
    S.wires("wire-dent-b-h", "chassis", (-0.14, 0.34, -0.295), (0.02, 0.34, -0.335), (0, 0.05, 0), 13)
    for k, (x, z) in enumerate(((-0.2275, -0.32), (-0.175, -0.305), (-0.1, -0.305), (-0.02, -0.325))):
        S.wires(f"wire-dent-v-{k}", "chassis", (x, 0.29, z), (x, 0.96, z), (0, 0, 0), 1)
    S.wires("wire-rear-v", "chassis", (-0.635, 0.29, -0.275), (-0.635, 0.97, -0.275), (0, 0, 0.05), 12)
    S.wires("wire-rear-h", "chassis", (-0.635, 0.34, -0.32), (-0.635, 0.34, 0.32), (0, 0.05, 0), 13)
    S.wires("wire-gate-v", "gate", (0.485, 0.325, -0.25), (0.485, 0.935, -0.25), (0, 0, 0.05), 11)
    S.wires("wire-gate-h", "gate", (0.485, 0.36, -0.29), (0.485, 0.36, 0.29), (0, 0.05, 0), 12)
    S.wires("patch-grid-v", "gate", (0.489, 0.42, 0.12), (0.489, 0.52, 0.12), (0, 0, 0.025), 5)
    S.wires("patch-grid-h", "gate", (0.489, 0.42, 0.12), (0.489, 0.42, 0.22), (0, 0.025, 0), 5)
    S.wires("patch-twist-a", "gate", (0.4925, 0.42, 0.12), (0.4925, 0.52, 0.22), (0, 0, 0), 1, radius=0.0015)
    S.wires("patch-twist-b", "gate", (0.4925, 0.52, 0.12), (0.4925, 0.42, 0.22), (0, 0, 0), 1, radius=0.0015)
    heap(S, MOUNDS_50, SLUMP_50, "leaves")
    cup = [(-0.657, -0.422), (-0.613, -0.422), (-0.613, -0.378), (-0.657, -0.378)]
    ox, oy, oz, _ = FR["chassis"]
    hole = [[r6(RAKE[2] + 0.0155 * math.cos(2 * math.pi * k / 16)), r6(RAKE[0] + 0.0155 * math.sin(2 * math.pi * k / 16))] for k in range(16)]
    S.vprism("rack-cup", "chassis", cup, 0.17, 0.235, "frame", tone=0.5, joint=True, kg=0.2)
    S.body[-1]["holes"] = [hole]
    S.box("rack-cup-floor", "chassis", -0.657, -0.613, 0.162, 0.17, -0.422, -0.378, "frame", role="detail", tone=0.5, kg=0.05)
    S.box("rack-lug", "chassis", -0.65, -0.62, 0.18, 0.22, -0.378, -0.35, "frame", role="detail", tone=0.5, joint=True, kg=0.08)
    S.box("rack-clip-back", "chassis", -0.658, -0.612, 0.90, 0.915, -0.386, -0.35, "frame", role="detail", tone=0.5, kg=0.05)
    S.box("rack-clip-rear", "chassis", -0.658, -0.650, 0.90, 0.915, -0.416, -0.386, "frame", role="detail", tone=0.5, kg=0.01)
    S.box("rack-clip-front", "chassis", -0.620, -0.612, 0.90, 0.915, -0.416, -0.386, "frame", role="detail", tone=0.5, kg=0.01)
    S.cylu("rake-handle", "rake", 0.0, 1.22, 0.014, "rake-handle", member=True, kg=0.52)
    S.cylu("rake-ferrule", "rake", 1.20, 1.30, 0.017, "rake-head", role="detail", tone=0.3, kg=0.08)
    S.prism("rake-fan", "rake", fan(FAN_APEX, 0.03, 0.33, 36, 8), RAKE[2] - 0.001, RAKE[2] + 0.001, "rake-head", sheet=True, kg=0.25)
    return S


def build_100():
    """🔎 1:100 (smallest feature 15 mm): its own model, mesh as panels, brackets and rack as blocks."""
    S = Scale(100)
    S.cylw("axle-rod", "axle", 0, AXLE_Y, 0.0125, -0.49, 0.49, "frame", tone=0.5, member=True)
    for side, s in SIDES:
        z0, z1 = span(s, 0.32, 0.35)
        S.box(f"post-rear-{side}", "chassis", -0.65, -0.62, 0.02, 1.0, z0, z1, "frame", member=True)
        S.box(f"post-front-{side}", "chassis", 0.47, 0.50, 0.26, 1.0, z0, z1, "frame", member=True)
        S.box(f"rail-bottom-{side}", "chassis", -0.62, 0.47, 0.26, 0.29, z0, z1, "frame", member=True)
        S.box(f"rail-top-{side}", "chassis", -0.62, 0.47, 0.97, 1.0, z0, z1, "frame", member=True)
        S.box(f"foot-{side}", "chassis", -0.655, -0.615, 0.0, 0.02, *span(s, 0.315, 0.355), "rubber")
        S.prism(f"skid-{side}", "chassis", [(0.40, 0.26), (0.40, 0.245), (0.50, 0.22), (0.53, 0.235), (0.50, 0.26)], z0, z1, "frame", tone=0.5)
        S.box(f"axle-bracket-{side}", "chassis", -0.03, 0.03, 0.18, 0.26, z0, z1, "frame", tone=0.5, joint=True)
        S.prism(f"handle-arm-{side}", "chassis", bar((-0.635, 0.985), BAR, 0.027), *span(s, 0.3215, 0.3485), "frame", member=True)
        S.cylw(f"hinge-eye-{side}", "gate", HINGE[0], HINGE[1], 0.0075, *span(s, 0.17, 0.23), "frame", role="detail", tone=0.45, joint=True)
        S.box(f"gate-stile-{side}", "gate", 0.475, 0.495, 0.325, 0.935, *span(s, 0.29, 0.31), "frame", tone=0.58, member=True)
        wb = "wheel-" + side
        zc = s * WHEEL_Z
        S.turned(f"tyre-{side}", wb, TYRE_100, zc - 0.05, zc + 0.05, "rubber", member=True)
        region, tone = RIM_OF[side]
        S.turned(f"rim-{side}", wb, RIM_100, zc - 0.04, zc + 0.04, region, role="detail", tone=tone, views="e", joint=True)
    for name, x0 in (("rear", -0.65), ("mid-a", -0.27), ("mid-b", 0.10), ("front", 0.47)):
        S.box(f"cross-bottom-{name}", "chassis", x0, x0 + 0.03, 0.26, 0.29, -0.32, 0.32, "frame", member=True)
    for name, x0 in (("rear", -0.65), ("front", 0.47)):
        S.box(f"cross-top-{name}", "chassis", x0, x0 + 0.03, 0.97, 1.0, -0.32, 0.32, "frame", member=True)
    S.cylw("handle-bar", "chassis", BAR[0], BAR[1], 0.0135, -0.36, 0.36, "frame", member=True)
    S.cylw("grip", "chassis", BAR[0], BAR[1], 0.017, -0.30, 0.30, "rubber", tone=0.2)
    S.box("deck", "chassis", -0.62, 0.47, 0.29, 0.302, -0.32, 0.32, "deck", sheet=True, member=True)
    S.box("mesh-side-l", "chassis", -0.622, 0.472, 0.288, 0.972, 0.3345, 0.3355, "mesh", role="glazing", sheet=True, views="e")
    S.box("mesh-side-r-rear", "chassis", -0.622, -0.28, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True, views="e")
    S.box("mesh-side-r-front", "chassis", 0.02, 0.472, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True, views="e")
    S.vprism("mesh-dent-rear", "chassis", [(-0.28, -0.3355), (-0.14, -0.2955), (-0.14, -0.2945), (-0.28, -0.3345)], 0.288, 0.962, "mesh", role="glazing", sheet=True)
    tilted(S, (-0.28, -0.335), (-0.14, -0.295), 0.288, 0.962)
    S.vprism("mesh-dent-front", "chassis", [(-0.14, -0.2955), (0.02, -0.3355), (0.02, -0.3345), (-0.14, -0.2945)], 0.288, 0.962, "mesh", role="glazing", sheet=True)
    tilted(S, (-0.14, -0.295), (0.02, -0.335), 0.288, 0.962)
    S.box("mesh-rear", "chassis", -0.6355, -0.6345, 0.288, 0.972, -0.322, 0.322, "mesh", role="glazing", sheet=True, views="fp")
    S.box("gate-top", "gate", 0.475, 0.495, 0.935, 0.955, -0.31, 0.31, "frame", tone=0.58, member=True)
    S.box("gate-bottom", "gate", 0.475, 0.495, 0.305, 0.325, -0.31, 0.31, "frame", tone=0.58, member=True)
    S.box("gate-mesh", "gate", 0.4845, 0.4855, 0.32, 0.94, -0.295, 0.295, "mesh", role="glazing", sheet=True, views="fp")
    heap(S, MOUNDS_100, SLUMP_100, "leaves")
    S.wires("wire-side-l-v", "chassis", (-0.57, 0.29, 0.335), (-0.57, 0.97, 0.335), (0.1, 0, 0), 11)
    S.wires("wire-side-l-h", "chassis", (-0.62, 0.34, 0.335), (0.47, 0.34, 0.335), (0, 0.1, 0), 7)
    S.wires("wire-side-r-rear-v", "chassis", (-0.57, 0.29, -0.335), (-0.57, 0.97, -0.335), (0.1, 0, 0), 3)
    S.wires("wire-side-r-front-v", "chassis", (0.03, 0.29, -0.335), (0.03, 0.97, -0.335), (0.1, 0, 0), 5)
    S.wires("wire-side-r-rear-h", "chassis", (-0.62, 0.34, -0.335), (-0.28, 0.34, -0.335), (0, 0.1, 0), 7)
    S.wires("wire-side-r-front-h", "chassis", (0.02, 0.34, -0.335), (0.47, 0.34, -0.335), (0, 0.1, 0), 7)
    S.wires("wire-dent-a-h", "chassis", (-0.28, 0.34, -0.335), (-0.14, 0.34, -0.295), (0, 0.1, 0), 7)
    S.wires("wire-dent-b-h", "chassis", (-0.14, 0.34, -0.295), (0.02, 0.34, -0.335), (0, 0.1, 0), 7)
    S.wires("wire-dent-v-a", "chassis", (-0.2275, 0.29, -0.32), (-0.2275, 0.96, -0.32), (0, 0, 0), 1)
    S.wires("wire-dent-v-b", "chassis", (-0.1, 0.29, -0.305), (-0.1, 0.96, -0.305), (0, 0, 0), 1)
    S.wires("wire-rear-v", "chassis", (-0.635, 0.29, -0.25), (-0.635, 0.97, -0.25), (0, 0, 0.1), 6)
    S.wires("wire-rear-h", "chassis", (-0.635, 0.34, -0.32), (-0.635, 0.34, 0.32), (0, 0.1, 0), 7)
    S.wires("wire-gate-v", "gate", (0.485, 0.325, -0.25), (0.485, 0.935, -0.25), (0, 0, 0.1), 6)
    S.wires("wire-gate-h", "gate", (0.485, 0.36, -0.29), (0.485, 0.36, 0.29), (0, 0.1, 0), 6)
    S.wires("patch-edge-v", "gate", (0.489, 0.42, 0.12), (0.489, 0.52, 0.12), (0, 0, 0.1), 2)
    S.wires("patch-edge-h", "gate", (0.489, 0.42, 0.12), (0.489, 0.42, 0.22), (0, 0.1, 0), 2)
    S.box("rack-cup", "chassis", -0.657, -0.613, 0.162, 0.235, -0.422, -0.35, "frame", tone=0.5, joint=True)
    S.box("rack-clip", "chassis", -0.658, -0.612, 0.895, 0.915, -0.416, -0.35, "frame", role="detail", tone=0.5)
    S.cylu("rake-handle", "rake", 0.0, 1.22, 0.014, "rake-handle", member=True)
    S.cylu("rake-ferrule", "rake", 1.20, 1.30, 0.017, "rake-head", role="detail", tone=0.3)
    S.prism("rake-fan", "rake", fan(FAN_APEX, 0.03, 0.33, 36, 6), RAKE[2] - 0.001, RAKE[2] + 0.001, "rake-head", sheet=True)
    return S


def build_200():
    """🔭 1:200 (smallest feature 30 mm): tube frame, panels, deck slab, block wheels, one mound."""
    S = Scale(200)
    S.cylw("axle-rod", "axle", 0, AXLE_Y, 0.0125, -0.49, 0.49, "frame", tone=0.5, member=True, slender=True)
    for side, s in SIDES:
        z0, z1 = span(s, 0.32, 0.35)
        S.box(f"post-rear-{side}", "chassis", -0.65, -0.62, 0.0, 1.0, z0, z1, "frame", member=True)
        S.box(f"post-front-{side}", "chassis", 0.47, 0.50, 0.22, 1.0, z0, z1, "frame", member=True)
        S.box(f"rail-bottom-{side}", "chassis", -0.62, 0.47, 0.26, 0.29, z0, z1, "frame", member=True)
        S.box(f"rail-top-{side}", "chassis", -0.62, 0.47, 0.97, 1.0, z0, z1, "frame", member=True)
        S.prism(f"skid-{side}", "chassis", [(0.50, 0.22), (0.53, 0.235), (0.53, 0.26), (0.50, 0.26)], z0, z1, "frame", tone=0.5)
        S.box(f"axle-bracket-{side}", "chassis", -0.03, 0.03, 0.18, 0.26, z0, z1, "frame", tone=0.5, joint=True)
        S.prism(f"handle-arm-{side}", "chassis", bar((-0.635, 0.985), BAR, 0.03), z0, z1, "frame", member=True)
        S.box(f"gate-stile-{side}", "gate", 0.47, 0.50, 0.335, 0.94, *span(s, 0.28, 0.31), "frame", tone=0.58, member=True)
        wb = "wheel-" + side
        zc = s * WHEEL_Z
        S.turned(f"tyre-{side}", wb, TYRE_200, zc - 0.05, zc + 0.05, "rubber", member=True)
        region, tone = RIM_OF[side]
        S.turned(f"rim-{side}", wb, RIM_200, zc - 0.035, zc + 0.035, region, role="detail", tone=tone, views="e", joint=True)
    for name, x0 in (("rear", -0.65), ("front", 0.47)):
        S.box(f"cross-top-{name}", "chassis", x0, x0 + 0.03, 0.97, 1.0, -0.32, 0.32, "frame", member=True)
    S.cylw("handle-bar", "chassis", BAR[0], BAR[1], 0.0135, -0.36, 0.36, "frame", member=True, slender=True)
    S.box("deck", "chassis", -0.65, 0.50, 0.26, 0.302, -0.32, 0.32, "deck", member=True)
    S.box("mesh-side-l", "chassis", -0.622, 0.472, 0.288, 0.972, 0.3345, 0.3355, "mesh", role="glazing", sheet=True)
    S.box("mesh-side-r", "chassis", -0.622, 0.472, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True)
    S.box("mesh-rear", "chassis", -0.6355, -0.6345, 0.288, 0.972, -0.322, 0.322, "mesh", role="glazing", sheet=True, views="fp")
    S.box("gate-top", "gate", 0.47, 0.50, 0.94, 0.97, -0.31, 0.31, "frame", tone=0.58, member=True, joint=True)
    S.box("gate-bottom", "gate", 0.47, 0.50, 0.305, 0.335, -0.31, 0.31, "frame", tone=0.58, member=True)
    S.box("gate-mesh", "gate", 0.4845, 0.4855, 0.33, 0.945, -0.285, 0.285, "mesh", role="glazing", sheet=True, views="fp")
    heap(S, MOUNDS_200, SLUMP_200, "leaves")
    S.wires("wire-side-l-v-rear", "chassis", (-0.40, 0.29, 0.335), (-0.40, 0.97, 0.335), (0.26, 0, 0), 2)
    S.wires("wire-side-l-v-front", "chassis", (0.07, 0.29, 0.335), (0.07, 0.97, 0.335), (0.2, 0, 0), 2)
    S.wires("wire-side-l-h", "chassis", (-0.62, 0.46, 0.335), (0.47, 0.46, 0.335), (0, 0.17, 0), 3)
    S.wires("wire-side-r-v-rear", "chassis", (-0.40, 0.29, -0.335), (-0.40, 0.97, -0.335), (0.26, 0, 0), 2)
    S.wires("wire-side-r-v-front", "chassis", (0.07, 0.29, -0.335), (0.07, 0.97, -0.335), (0.2, 0, 0), 2)
    S.wires("wire-side-r-h", "chassis", (-0.62, 0.46, -0.335), (0.47, 0.46, -0.335), (0, 0.17, 0), 3)
    S.wires("wire-rear-v", "chassis", (-0.635, 0.29, -0.107), (-0.635, 0.97, -0.107), (0, 0, 0.214), 2)
    S.wires("wire-rear-h", "chassis", (-0.635, 0.46, -0.32), (-0.635, 0.46, 0.32), (0, 0.17, 0), 3)
    S.wires("wire-gate-v", "gate", (0.485, 0.335, -0.095), (0.485, 0.94, -0.095), (0, 0, 0.19), 2)
    S.wires("wire-gate-h", "gate", (0.485, 0.48, -0.28), (0.485, 0.48, 0.28), (0, 0.155, 0), 3)
    S.box("rack-cup", "chassis", -0.657, -0.613, 0.16, 0.235, -0.422, -0.35, "frame", tone=0.5, joint=True)
    S.cylu("rake-handle", "rake", 0.0, 1.31, 0.014, "rake-handle", member=True, slender=True)
    S.prism("rake-fan", "rake", fan(FAN_APEX, 0.03, 0.33, 36, 4), RAKE[2] - 0.001, RAKE[2] + 0.001, "rake-head", tone=0.5, sheet=True)
    return S


def build_500():
    """🛰️ 1:500 (smallest feature 75 mm): cage outline of true tubes, one leaf mass, disc wheels, the rake as a line with its fan."""
    S = Scale(500)
    S.cylw("axle-rod", "axle", 0, AXLE_Y, 0.0125, -0.49, 0.49, "frame", tone=0.5, member=True, slender=True)
    for side, s in SIDES:
        z0, z1 = span(s, 0.32, 0.35)
        S.box(f"post-rear-{side}", "chassis", -0.65, -0.62, 0.0, 1.0, z0, z1, "frame", member=True, slender=True)
        S.box(f"post-front-{side}", "chassis", 0.47, 0.50, 0.26, 1.0, z0, z1, "frame", member=True, slender=True)
        S.box(f"rail-bottom-{side}", "chassis", -0.62, 0.47, 0.26, 0.29, z0, z1, "frame", member=True, slender=True)
        S.box(f"rail-top-{side}", "chassis", -0.62, 0.47, 0.97, 1.0, z0, z1, "frame", member=True, slender=True)
        S.box(f"axle-block-{side}", "chassis", -0.0375, 0.0375, 0.185, 0.26, *span(s, 0.29, 0.365), "frame", tone=0.5, joint=True)
        S.prism(f"skid-{side}", "chassis", [(0.455, 0.22), (0.50, 0.22), (0.53, 0.23), (0.53, 0.295), (0.455, 0.295)], *span(s, 0.29, 0.365), "frame", tone=0.5)
        S.box(f"gate-stile-{side}", "gate", 0.475, 0.495, 0.325, 0.945, *span(s, 0.29, 0.31), "frame", tone=0.58, member=True, slender=True)
        wb = "wheel-" + side
        zc = s * WHEEL_Z
        S.turned(f"tyre-{side}", wb, TYRE_200, zc - 0.05, zc + 0.05, "rubber", member=True)
        region, tone = RIM_OF[side]
        S.turned(f"rim-{side}", wb, RIM_500, zc - 0.05, zc + 0.05, region, tone=tone, views="e", joint=True)
    for name, x0 in (("rear", -0.65), ("front", 0.47)):
        S.box(f"cross-top-{name}", "chassis", x0, x0 + 0.03, 0.97, 1.0, -0.32, 0.32, "frame", member=True, slender=True)
    for side, s in SIDES:
        S.prism(f"handle-arm-{side}", "chassis", bar((-0.635, 0.985), BAR, 0.075), *span(s, 0.29, 0.365), "frame", member=True)
    S.box("handle-bar", "chassis", BAR[0] - 0.0375, BAR[0] + 0.0375, BAR[1] - 0.0375, BAR[1] + 0.0375, -0.365, 0.365, "frame", member=True)
    S.box("deck", "chassis", -0.62, 0.47, 0.29, 0.302, -0.32, 0.32, "deck", sheet=True, member=True)
    S.box("mesh-side-l", "chassis", -0.622, 0.472, 0.288, 0.972, 0.3345, 0.3355, "mesh", role="glazing", sheet=True)
    S.box("mesh-side-r", "chassis", -0.622, 0.472, 0.288, 0.972, -0.3355, -0.3345, "mesh", role="glazing", sheet=True)
    S.box("mesh-rear", "chassis", -0.6355, -0.6345, 0.288, 0.972, -0.322, 0.322, "mesh", role="glazing", sheet=True, views="fp")
    S.box("gate-top", "gate", 0.475, 0.495, 0.945, 0.965, -0.31, 0.31, "frame", tone=0.58, member=True, joint=True, slender=True)
    S.box("gate-bottom", "gate", 0.475, 0.495, 0.305, 0.325, -0.31, 0.31, "frame", tone=0.58, member=True, slender=True)
    S.box("gate-mesh", "gate", 0.4845, 0.4855, 0.32, 0.95, -0.295, 0.295, "mesh", role="glazing", sheet=True, views="fp")
    heap(S, MOUNDS_500, SLUMP_500, None)
    S.wires("wire-side-l-v", "chassis", (-0.257, 0.29, 0.335), (-0.257, 0.97, 0.335), (0.363, 0, 0), 2)
    S.wires("wire-side-l-h", "chassis", (-0.62, 0.516, 0.335), (0.47, 0.516, 0.335), (0, 0.228, 0), 2)
    S.wires("wire-side-r-v", "chassis", (-0.257, 0.29, -0.335), (-0.257, 0.97, -0.335), (0.363, 0, 0), 2)
    S.wires("wire-side-r-h", "chassis", (-0.62, 0.516, -0.335), (0.47, 0.516, -0.335), (0, 0.228, 0), 2)
    S.wires("wire-rear-v", "chassis", (-0.635, 0.29, 0.0), (-0.635, 0.97, 0.0), (0, 0, 0), 1)
    S.wires("wire-rear-h", "chassis", (-0.635, 0.516, -0.32), (-0.635, 0.516, 0.32), (0, 0.228, 0), 2)
    S.wires("wire-gate-v", "gate", (0.485, 0.325, 0.0), (0.485, 0.945, 0.0), (0, 0, 0), 1)
    S.wires("wire-gate-h", "gate", (0.485, 0.53, -0.29), (0.485, 0.53, 0.29), (0, 0.21, 0), 2)
    S.box("rack-cup", "chassis", -0.6725, -0.5975, 0.16, 0.235, -0.4375, -0.35, "frame", tone=0.5, joint=True)
    S.cylu("rake-handle", "rake", 0.0, 1.31, 0.014, "rake-handle", member=True, slender=True)
    S.prism("rake-fan", "rake", fan(FAN_APEX, 0.03, 0.33, 36, 2), RAKE[2] - 0.001, RAKE[2] + 0.001, "rake-head", sheet=True)
    return S


def tines(S, n):
    """🪮 The tines of the fan and its cross brace as strokes on the rake."""
    for k in range(n):
        a = math.radians(-33 + 66 * k / (n - 1))
        S.stroke(f"tine-{k}", "rake", [(FAN_APEX[0] + 0.03 * math.sin(a), FAN_APEX[1] + 0.03 * math.cos(a)), (FAN_APEX[0] + 0.325 * math.sin(a), FAN_APEX[1] + 0.325 * math.cos(a))], "rake-head", tone=0.2, depth=0.26)
    S.stroke("tine-brace", "rake", [(FAN_APEX[0] + 0.16 * math.sin(math.radians(a)), FAN_APEX[1] + 0.16 * math.cos(math.radians(a))) for a in (-34, -17, 0, 17, 34)], "rake-head", role="detail", tone=0.2, depth=0.26)


def traces_50(S):
    """🩹 Traces of use at 1:50 as detail and texture strokes: rust, the crease of the bent mesh, torn welds, worn tyres, leaves caught in the mesh."""
    tines(S, 11)
    grid(S, 0.05, 0.012, (-0.2275, -0.175, -0.1, -0.02))
    S.stroke("dent-crease", "chassis", [(-0.14, 0.292), (-0.143, 0.55), (-0.138, 0.80), (-0.14, 0.96)], "mesh", role="detail", tone=0.25, depth=0.2)
    S.stroke("dent-edge-rear", "chassis", [(-0.28, 0.292), (-0.28, 0.968)], "mesh", tone=0.3, depth=0.2)
    S.stroke("dent-edge-front", "chassis", [(0.02, 0.292), (0.02, 0.968)], "mesh", tone=0.3, depth=0.2)
    S.stroke("dent-torn-weld", "chassis", [(-0.27, 0.962), (-0.21, 0.955), (-0.14, 0.95), (-0.06, 0.956), (0.01, 0.962)], "mesh", role="detail", tone=0.2, depth=0.2)
    for k, (x, y, h) in enumerate(((-0.635, 0.26, 0.07), (0.485, 0.97, 0.06), (0.485, 0.26, 0.03), (-0.6, 0.97, 0.05), (0.3, 0.97, 0.04))):
        S.stroke(f"rust-{k}", "chassis", [(x, y), (x + 0.003, y - h * 0.6), (x + 0.001, y - h)], "frame", tone=0.35, depth=0.25)
    S.stroke("leg-scuff", "chassis", [(-0.648, 0.03), (-0.622, 0.05), (-0.648, 0.07), (-0.622, 0.09)], "frame", tone=0.35, depth=0.25)
    S.stroke("skid-wear", "chassis", [(0.43, 0.243), (0.50, 0.223), (0.528, 0.232)], "frame", role="detail", tone=0.3, depth=0.25)
    S.stroke("deck-edge", "chassis", [(-0.6, 0.296), (0.45, 0.296)], "deck", tone=0.25, depth=0.19)
    S.ring("tread-r", "wheel-r", 0, AXLE_Y, 0.185, "rubber", tone=0.4, depth=0.3)
    S.ring("rim-bead-r", "wheel-r", 0, AXLE_Y, 0.095, "rim-red", role="detail", tone=0.25, depth=0.3)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        S.ring(f"rim-hole-r-{k}", "wheel-r", 0.065 * math.cos(a), AXLE_Y + 0.065 * math.sin(a), 0.012, "rim-red", role="detail", tone=0.2, depth=0.3)
    S.ring("hub-r", "wheel-r", 0, AXLE_Y, 0.03, "rim-red", role="detail", tone=0.2, depth=0.3)
    S.stroke("rim-chip-r", "wheel-r", [(-0.06, AXLE_Y - 0.075), (-0.03, AXLE_Y - 0.088), (0.0, AXLE_Y - 0.082)], "rim-red", tone=0.6, depth=0.3)
    S.stroke("mud-r", "wheel-r", [(-0.12, AXLE_Y - 0.13), (-0.07, AXLE_Y - 0.155), (-0.01, AXLE_Y - 0.165), (0.05, AXLE_Y - 0.16)], "rubber", tone=0.5, depth=0.3)
    S.stroke("handle-split", "rake", [(RAKE[0] - 0.004, RAKE[1] + 0.24), (RAKE[0] + 0.002, RAKE[1] + 0.40), (RAKE[0] - 0.002, RAKE[1] + 0.52)], "rake-handle", tone=0.4, depth=0.26)
    S.stroke("handle-grain", "rake", [(RAKE[0] + 0.005, RAKE[1] + 0.7), (RAKE[0] + 0.004, RAKE[1] + 1.1)], "rake-handle", tone=0.5, depth=0.26)
    for k, (x, y) in enumerate(((-0.07, 0.64), (-0.30, 0.58), (-0.12, 0.57), (0.15, 0.54), (-0.42, 0.46), (-0.21, 0.48), (0.0, 0.50), (0.2, 0.46), (0.33, 0.42), (-0.50, 0.36), (-0.28, 0.37), (-0.05, 0.38), (0.18, 0.36), (0.38, 0.35))):
        S.stroke(f"leaf-{k}", "leaves", [(x - 0.022, y), (x - 0.005, y + 0.012), (x + 0.02, y + 0.004), (x + 0.004, y - 0.01)], "leaves", tone=0.3 if k % 2 else 0.4, closed=True, depth=0.01)
    for k, (x, y) in enumerate(((-0.4, 0.31), (0.25, 0.312), (0.43, 0.33))):
        S.stroke(f"leaf-caught-{k}", "chassis", [(x - 0.018, y), (x, y + 0.012), (x + 0.02, y + 0.003)], "mesh", tone=0.3, depth=0.2)
    S.face("patch-wire", "gate", "front", [(0.12, 0.42), (0.22, 0.42), (0.22, 0.52), (0.12, 0.52)], 0.487, "mesh", role="detail", tone=0.25)
    for k, c in enumerate((0.025, 0.05, 0.075)):
        S.face(f"patch-wire-v-{k}", "gate", "front", [(0.12 + c, 0.42), (0.12 + c, 0.52)], 0.487, "mesh", tone=0.35, closed=False)
        S.face(f"patch-wire-h-{k}", "gate", "front", [(0.12, 0.42 + c), (0.22, 0.42 + c)], 0.487, "mesh", tone=0.35, closed=False)
    S.face("patch-tie-a", "gate", "front", [(0.12, 0.42), (0.22, 0.52)], 0.487, "mesh", tone=0.25, closed=False)
    S.face("patch-tie-b", "gate", "front", [(0.12, 0.52), (0.22, 0.42)], 0.487, "mesh", tone=0.25, closed=False)
    S.face("rust-post-front", "chassis", "front", [(0.335, 0.97), (0.338, 0.88)], 0.5005, "frame", tone=0.35, closed=False)
    S.face("rust-post-front-b", "chassis", "front", [(-0.33, 0.32), (-0.333, 0.27)], 0.5005, "frame", tone=0.35, closed=False)
    for k, (x, z) in enumerate(((-0.42, 0.12), (-0.2, -0.16), (0.05, 0.2), (0.3, -0.08), (-0.5, -0.2), (-0.33, 0.24), (-0.05, -0.02), (0.16, -0.22), (0.38, 0.17), (-0.24, 0.05), (0.24, 0.06), (-0.52, 0.0))):
        S.face(f"leaf-top-{k}", "leaves", "plan", [(x - 0.022, z), (x - 0.004, z + 0.013), (x + 0.02, z + 0.003), (x + 0.003, z - 0.011)], 0.69, "leaves", tone=0.3)


def traces_100(S):
    """🩹 Traces of use at 1:100: the crease, the largest rust runs, rim and tread, a handful of leaves."""
    tines(S, 7)
    grid(S, 0.1, 0.012, (-0.2275, -0.1))
    S.stroke("dent-crease", "chassis", [(-0.14, 0.292), (-0.14, 0.96)], "mesh", role="detail", tone=0.25, depth=0.2)
    S.stroke("dent-torn-weld", "chassis", [(-0.27, 0.962), (-0.14, 0.95), (0.01, 0.962)], "mesh", role="detail", tone=0.2, depth=0.2)
    for k, (x, y, h) in enumerate(((-0.635, 0.26, 0.08), (0.485, 0.97, 0.07))):
        S.stroke(f"rust-{k}", "chassis", [(x, y), (x + 0.002, y - h)], "frame", tone=0.35, depth=0.25)
    S.ring("tread-r", "wheel-r", 0, AXLE_Y, 0.18, "rubber", tone=0.4, depth=0.3)
    S.ring("hub-r", "wheel-r", 0, AXLE_Y, 0.035, "rim-red", role="detail", tone=0.2, depth=0.3)
    S.stroke("rim-chip-r", "wheel-r", [(-0.06, AXLE_Y - 0.075), (0.0, AXLE_Y - 0.085)], "rim-red", tone=0.6, depth=0.3)
    for k, (x, y) in enumerate(((-0.32, 0.56), (-0.07, 0.61), (0.16, 0.53), (-0.42, 0.42), (0.0, 0.44), (0.32, 0.40))):
        S.stroke(f"leaf-{k}", "leaves", [(x - 0.03, y), (x, y + 0.018), (x + 0.03, y)], "leaves", tone=0.35, depth=0.01)
    S.face("patch-wire", "gate", "front", [(0.12, 0.42), (0.22, 0.42), (0.22, 0.52), (0.12, 0.52)], 0.487, "mesh", role="detail", tone=0.25)
    for k, (x, z) in enumerate(((-0.4, 0.1), (-0.12, -0.14), (0.12, 0.16), (0.33, -0.06))):
        S.face(f"leaf-top-{k}", "leaves", "plan", [(x - 0.03, z), (x, z + 0.02), (x + 0.03, z), (x, z - 0.02)], 0.69, "leaves", tone=0.3)


def traces_200(S):
    """🩹 Traces of use at 1:200: the hub and two tines of the fan; the mesh is left to the light tone of its panels."""
    for k, a in enumerate((-12, 12)):
        t = math.radians(a)
        S.stroke(f"tine-{k}", "rake", [(FAN_APEX[0] + 0.05 * math.sin(t), FAN_APEX[1] + 0.05 * math.cos(t)), (FAN_APEX[0] + 0.31 * math.sin(t), FAN_APEX[1] + 0.31 * math.cos(t))], "rake-head", tone=0.25, depth=0.26)
    S.ring("hub-r", "wheel-r", 0, AXLE_Y, 0.04, "rim-red", role="detail", tone=0.2, depth=0.3)


def grid(S, pitch, sag, bent):
    """🕸️ The welded mesh drawn wire by wire: the right side with its bent field in the elevation, the gate in the front view."""
    n = 0
    xs = [x / 1000 for x in range(-570, 480, round(pitch * 1000))]
    for x in xs:
        if -0.28 < x < 0.02:
            continue
        S.stroke(f"mesh-wire-v-{n}", "chassis", [(x, 0.29), (x, 0.97)], "mesh", tone=0.45, depth=0.19)
        n += 1
    if sag:
        for k, x in enumerate(bent):
            S.stroke(f"mesh-wire-bent-{k}", "chassis", [(x, 0.29), (x + 0.004, 0.62), (x - 0.003, 0.955)], "mesh", tone=0.4, depth=0.19)
    for k, y in enumerate(y / 1000 for y in range(340, 970, round(pitch * 1000))):
        drop = sag * (y - 0.29) / 0.68
        S.stroke(f"mesh-wire-h-{k}", "chassis", [(-0.62, y), (-0.28, y), (-0.14, y - drop), (0.02, y), (0.47, y)] if sag else [(-0.62, y), (0.47, y)], "mesh", tone=0.45, depth=0.19)
    for k, z in enumerate(z / 1000 for z in range(-250, 260, round(pitch * 1000))):
        S.face(f"gate-wire-v-{k}", "gate", "front", [(z, 0.325), (z, 0.935)], 0.487, "mesh", tone=0.45, closed=False)
    for k, y in enumerate(y / 1000 for y in range(360, 930, round(pitch * 1000))):
        S.face(f"gate-wire-h-{k}", "gate", "front", [(-0.29, y), (0.29, y)], 0.487, "mesh", tone=0.45, closed=False)


BUILD = {50: build_50, 100: build_100, 200: build_200, 500: build_500}
TRACES = {50: traces_50, 100: traces_100, 200: traces_200}
SCALES = {d: BUILD[d]() for d in (50, 100, 200, 500)}
for d, fn in TRACES.items():
    fn(SCALES[d])

FINE = SCALES[50]
MASS = {b: (round(m, 3), r6(su / m), r6(sv / m)) for b, (m, su, sv) in FINE.mass.items()}
TOTAL_KG = round(sum(m for m, _, _ in MASS.values()), 1)
EMPTY_KG = round(TOTAL_KG - MASS["leaves"][0], 1)
MASS_REF = {"axle": "en-10060-2003", "wheel-r": "wheel-catalogue", "wheel-l": "wheel-catalogue", "chassis": "en-10219-2-2019", "gate": "en-10219-2-2019", "leaves": "epa-2016", "rake": "en-338-2016"}
SECTION = {
    "axle": {"areaM2": 4.909e-4, "secondMomentM4": 1.917e-8, "extremeFibreM": 0.0125, "material": "steel-galvanised", "title": T("Round bar 25 mm (EN 10060)", "Rundstahl 25 mm (EN 10060)")},
    "chassis": {"areaM2": 2.14e-4, "secondMomentM4": 2.72e-8, "extremeFibreM": 0.015, "material": "steel-galvanised", "title": T("SHS 30 x 30 x 2 (EN 10219-2)", "Quadratrohr 30 x 30 x 2 (EN 10219-2)")},
    "gate": {"areaM2": 1.34e-4, "secondMomentM4": 6.92e-9, "extremeFibreM": 0.01, "material": "steel-galvanised", "title": T("SHS 20 x 20 x 2 (EN 10219-2)", "Quadratrohr 20 x 20 x 2 (EN 10219-2)")},
    "rake": {"areaM2": 6.158e-4, "secondMomentM4": 3.017e-8, "extremeFibreM": 0.014, "material": "ash-wood", "title": T("Round ash handle 28 mm", "Runder Eschenstiel 28 mm")},
}
for b in BONES:
    if b["id"] in MASS:
        kg, cu, cv = MASS[b["id"]]
        b["mass"] = {"kg": kg, "comX": cu, "comY": cv, "distribution": "point", "source": "authored-estimate" if b["id"] in ("leaves", "wheel-r", "wheel-l") else "literature", "reference": MASS_REF[b["id"]]}
    if b["id"] in SECTION:
        b["section"] = SECTION[b["id"]]

ANCHORS = [
    {"id": "wheel-right", "bone": "axle", "x": 0, "y": -AXLE_Y, "z": -WHEEL_Z, "kind": "contact", "title": T("Right tyre on the path", "Rechter Reifen auf dem Weg"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.06, "footprintWidthM": 0.08, "frictionCoefficient": 0.6},
    {"id": "wheel-left", "bone": "axle", "x": 0, "y": -AXLE_Y, "z": WHEEL_Z, "kind": "contact", "title": T("Left tyre on the path", "Linker Reifen auf dem Weg"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.06, "footprintWidthM": 0.08, "frictionCoefficient": 0.6},
    {"id": "leg-right", "bone": "chassis", "x": -0.635, "y": -AXLE_Y, "z": -0.335, "kind": "contact", "title": T("Right leg foot", "Rechter Stützenfuß"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.04, "footprintWidthM": 0.04, "frictionCoefficient": 0.7},
    {"id": "leg-left", "bone": "chassis", "x": -0.635, "y": -AXLE_Y, "z": 0.335, "kind": "contact", "title": T("Left leg foot", "Linker Stützenfuß"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.04, "footprintWidthM": 0.04, "frictionCoefficient": 0.7},
    {"id": "skid-right", "bone": "chassis", "x": 0.52, "y": 0.025, "z": -0.335, "kind": "contact", "title": T("Right nose skid", "Rechte Kippkufe"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.03, "frictionCoefficient": 0.5},
    {"id": "skid-left", "bone": "chassis", "x": 0.52, "y": 0.025, "z": 0.335, "kind": "contact", "title": T("Left nose skid", "Linke Kippkufe"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.03, "footprintWidthM": 0.03, "frictionCoefficient": 0.5},
    {"id": "push-bar-hands", "bone": "chassis", "x": BAR[0], "y": round(BAR[1] - AXLE_Y, 6), "z": 0, "kind": "support", "title": T("Hands of the worker on the push bar", "Hände des Arbeiters am Schiebebügel"), "support": "pin", "footprintLengthM": 0.03, "footprintWidthM": 0.2},
    {"id": "heap-ground", "bone": "leaves", "x": 0.53, "y": 0, "z": 0, "kind": "contact", "title": T("Leaf load lying on the ground", "Laubladung auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.05, "footprintWidthM": 0.62, "frictionCoefficient": 0.5},
    {"id": "deck-centre", "bone": "chassis", "x": -0.075, "y": round(0.302 - AXLE_Y, 6), "z": 0, "kind": "load", "title": T("Centre of the deck", "Mitte des Bodens"), },
]
WHEELS, LEGS, SKIDS = ["wheel-right", "wheel-left"], ["leg-right", "leg-left"], ["skid-right", "skid-left"]


def extras(S):
    """🏗️ Supports at the tyre and leg contacts and the mass markers of the structure list."""
    f = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}[S.d]
    for a in ANCHORS[:2]:
        size = {"axle": [0.06, f, 0.08], "leaves": [0.3, f, 0.3]}.get(a["bone"], [0.2, f, 0.03] if a["id"] == "push-bar-hands" else [0.04, f, 0.04])
        if S.d == 500:
            size = [max(v, 0.075) for v in size]
        if a["id"] == "push-bar-hands":
            size = [size[2], size[1], size[0]]
        if a["id"] in LEGS and S.d <= 100:
            size[1] = 0.02
        h = size[1]
        S.structure.append({"id": "s-" + a["id"], "kind": "box", "bone": a["bone"], "material": "rubber", "role": "ground", "tone": 0.3, "size": [r6(v) for v in size], "transform": {"translation": [a["x"], r6(a["y"] + h / 2), a["z"]]}, "member": a["bone"], "part": "support", "anchor": a["id"]})
    rm = max(f, 0.012)
    for bone, (kg, cu, cv) in MASS.items():
        S.structure.append({"id": "mass-" + bone, "kind": "ellipsoid", "bone": bone, "material": "steel-galvanised", "role": "detail", "tone": 0.15, "radii": [r6(rm), r6(rm), r6(rm)], "transform": {"translation": [cu, cv, 0]}, "member": bone, "part": "mass"})


for S in SCALES.values():
    extras(S)

SUN = {
    "in-service": {"frame": 0.4, "mesh": 0.45, "deck": 0.0, "rubber": 0.35, "rim-red": 0.5, "leaves": 0.6, "rake-handle": 0.5, "rake-head": 0.5},
    "maintenance": {"frame": 0.45, "mesh": 0.5, "deck": 0.55, "rubber": 0.35, "rim-red": 0.5, "leaves": 0.75, "rake-handle": 0.5, "rake-head": 0.5},
    "in-use": {"frame": 0.4, "mesh": 0.45, "deck": 0.0, "rubber": 0.35, "rim-red": 0.5, "leaves": 0.6, "rake-handle": 0.5, "rake-head": 0.5},
}
EXPOSED = {"in-service": {"deck": 0.55, "leaves": 0.75}, "maintenance": {"leaves": 0.75}, "in-use": {"deck": 0.55, "leaves": 0.75}}


def binding(pose):
    """🌞 Thermal binding of a pose: exposed and sunlit share of every region, the leaves moist."""
    out = {}
    for rid, sun in SUN[pose].items():
        out[rid] = {"exposedFraction": EXPOSED[pose].get(rid, 1), "sunlitFraction": sun}
        if rid == "leaves":
            out[rid]["wettedness"] = 0.3
    return {"regions": out, "emitters": {}}


def pose(pid, en, de, den, dde, bones, contacts, base, loads=(), key=False, root=None):
    """🧍 One pose of the cart."""
    p = {"id": pid, "title": T(en, de), "description": T(den, dde)}
    if key:
        p["key"] = True
    p["bones"] = bones
    if root:
        p["root"] = root
    p.update({"ground": "auto", "contacts": contacts, "thermal": binding(base), "loads": list(loads)})
    return p


OPEN = 130
PUSH = {"chassis": {"angleDeg": -PUSH_TILT}}
POSES = [
    pose("in-service", "In service", "Im Einsatz", "The cart stands loaded on its two tyres and two rear legs beside the path, the gate bolted, the rake upright in its rack.", "Der Wagen steht beladen auf seinen zwei Reifen und zwei hinteren Stützen am Weg, die Klappe verriegelt, der Laubbesen aufrecht im Halter.", {}, WHEELS + LEGS, "in-service"),
    pose("maintenance", "Emptied at the depot", "Am Bauhof entleert", f"At the compost bay the gate is hooked up at {OPEN} degrees, the chassis is tipped {TIP} degrees forward about the axle onto its nose skids and the matted leaf load has slid out onto the ground ahead.", f"An der Kompostbox ist die Klappe bei {OPEN} Grad eingehängt, das Fahrgestell um {str(TIP).replace('.', ',')} Grad um die Achse nach vorn auf die Kippkufen gekippt und die verfilzte Laubladung nach vorn auf den Boden gerutscht.", {"chassis": {"angleDeg": -TIP}, "gate": {"angleDeg": OPEN}, "leaves-slide": {"dx": SLIDE_OUT}, "leaves": {"angleDeg": TIP}}, WHEELS + SKIDS + ["heap-ground"], "maintenance"),
    pose("in-use", "Pushed along the path", "Über den Weg geschoben", f"A worker lifts the push bar until the legs clear the ground by 56 mm ({PUSH_TILT:g} degrees) and pushes the loaded cart on its two tyres; the hands carry about 65 N upwards and push with about 45 N.", f"Ein Arbeiter hebt den Schiebebügel, bis die Stützen 56 mm frei sind ({PUSH_TILT:g} Grad), und schiebt den beladenen Wagen auf seinen zwei Reifen; die Hände tragen etwa 65 N nach oben und schieben mit etwa 45 N.", dict(PUSH), WHEELS + ["push-bar-hands"], "in-use", loads=[{"id": "rolling-resistance", "kind": "imposed", "title": T("Rolling resistance of the tyres on water-bound gravel (42 N)", "Rollwiderstand der Reifen auf wassergebundener Decke (42 N)"), "anchor": "wheel-right", "fxN": -21.0, "fyN": 0.0, "source": "authored-estimate"}, {"id": "rolling-resistance-left", "kind": "imposed", "title": T("Rolling resistance of the left tyre (21 N)", "Rollwiderstand des linken Reifens (21 N)"), "anchor": "wheel-left", "fxN": -21.0, "fyN": 0.0, "source": "authored-estimate"}]),
    pose("gate-open", "Gate hooked up", "Klappe eingehängt", "The gate is unbolted and hooked up; the cart still stands on its legs.", "Die Klappe ist entriegelt und eingehängt; der Wagen steht noch auf seinen Stützen.", {"gate": {"angleDeg": OPEN}}, WHEELS + LEGS, "in-service", key=True),
    pose("tipped", "Tipped onto the skids", "Auf die Kufen gekippt", "The chassis is tipped onto its nose skids, the load still lies on the deck.", "Das Fahrgestell ist auf die Kippkufen gekippt, die Ladung liegt noch auf dem Boden.", {"chassis": {"angleDeg": -TIP}, "gate": {"angleDeg": OPEN}}, WHEELS + SKIDS, "maintenance", key=True),
    pose("sliding", "Load half out", "Ladung halb draußen", "The matted load slides down the tipped deck, hangs half out of the cage and its front edge already rests on the ground.", "Die verfilzte Ladung rutscht den gekippten Boden hinab, hängt halb aus dem Korb und liegt mit der Vorderkante schon am Boden auf.", {"chassis": {"angleDeg": -TIP}, "gate": {"angleDeg": OPEN}, "leaves-slide": {"dx": HALF_OUT}, "leaves": {"angleDeg": HALF_LIFT}}, WHEELS + SKIDS, "maintenance", key=True),
    pose("push-start", "Pushing, cycle start", "Schieben, Zyklusbeginn", "Start of one wheel turn.", "Beginn einer Radumdrehung.", {**PUSH, "wheel-r": {"angleDeg": 0}, "wheel-l": {"angleDeg": 0}}, WHEELS + ["push-bar-hands"], "in-use", key=True, root={"x": 0, "y": 0, "angleDeg": 0}),
    pose("push-mid", "Pushing, half turn", "Schieben, halbe Umdrehung", "Half a wheel turn ahead.", "Eine halbe Radumdrehung weiter.", {**PUSH, "wheel-r": {"angleDeg": -180}, "wheel-l": {"angleDeg": -180}}, WHEELS + ["push-bar-hands"], "in-use", key=True, root={"x": round(TURN_M / 2, 4), "y": 0, "angleDeg": 0}),
    pose("push-end", "Pushing, cycle end", "Schieben, Zyklusende", "One wheel turn ahead.", "Eine Radumdrehung weiter.", {**PUSH, "wheel-r": {"angleDeg": -360}, "wheel-l": {"angleDeg": -360}}, WHEELS + ["push-bar-hands"], "in-use", key=True, root={"x": TURN_M, "y": 0, "angleDeg": 0}),
]


def spans(ids, a, b):
    """🦶 Contact spans of anchors."""
    return [{"anchor": i, "fromS": a, "toS": b} for i in ids]


CLIPS = [
    {"id": "maintenance", "title": T("Emptying at the depot", "Entleeren am Bauhof"), "description": T("The worker unbolts the gate and hooks it up, tips the chassis forward about the axle until the nose skids rest on the ground, and the matted leaf load slides down the deck and out onto the compost bay.", "Der Arbeiter entriegelt die Klappe und hängt sie ein, kippt das Fahrgestell um die Achse nach vorn, bis die Kippkufen aufliegen, und die verfilzte Laubladung rutscht über den Boden hinaus in die Kompostbox."), "durationS": 10, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 2, "pose": "gate-open", "ease": "smooth"}, {"t": 4.5, "pose": "tipped", "ease": "in"}, {"t": 6.2, "pose": "sliding", "ease": "out"}, {"t": 8, "pose": "maintenance", "ease": "linear"}, {"t": 10, "pose": "maintenance", "ease": "smooth"}],
     "contacts": spans(WHEELS, 0, 10) + spans(LEGS, 0, 2) + spans(SKIDS, 4.5, 10) + spans(["push-bar-hands"], 2, 4.5) + spans(["heap-ground"], 8, 10),
     "phases": [{"id": "open-gate", "fromS": 0, "toS": 2, "title": T("Hooking the gate up", "Klappe einhängen")}, {"id": "tip", "fromS": 2, "toS": 4.5, "title": T("Tipping onto the skids", "Auf die Kufen kippen")}, {"id": "slide", "fromS": 4.5, "toS": 8, "title": T("Load slides out", "Ladung rutscht hinaus")}, {"id": "rest", "fromS": 8, "toS": 10, "title": T("Emptied", "Entleert")}],
     "events": [{"t": 2, "kind": "contact-off", "title": T("Legs leave the ground", "Stützen heben ab"), "target": "leg-right"}, {"t": 4.5, "kind": "contact-on", "title": T("Skids touch down", "Kufen setzen auf"), "target": "skid-right"}, {"t": 8, "kind": "contact-on", "title": T("Load lies on the ground", "Ladung liegt am Boden"), "target": "heap-ground"}], "tracks": []},
    {"id": "pushing", "title": T("Pushed at walking pace", "Im Schritttempo geschoben"), "description": T(f"One wheel turn ({TURN_M:.3f} m) per cycle at {WALK_MS} m/s: both tyres roll with theta = -x / r, the chassis is held {PUSH_TILT:g} degrees nose-down so the legs clear the ground, and the root advances one circumference every loop.", f"Eine Radumdrehung ({TURN_M:.3f} m) je Zyklus mit {str(WALK_MS).replace('.', ',')} m/s: beide Reifen rollen mit theta = -x / r, das Fahrgestell wird {PUSH_TILT:g} Grad nach vorn geneigt gehalten, damit die Stützen frei sind, und die Wurzel rückt je Schleife um einen Umfang vor.".replace(f"{TURN_M:.3f} m) je", f"{TURN_M:.3f}".replace(".", ",") + " m) je")), "durationS": TURN_S, "fps": 30, "loop": True, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "push-start", "ease": "linear"}, {"t": round(TURN_S / 2, 4), "pose": "push-mid", "ease": "linear"}, {"t": TURN_S, "pose": "push-end", "ease": "linear"}],
     "contacts": spans(WHEELS + ["push-bar-hands"], 0, TURN_S), "phases": [{"id": "rolling", "fromS": 0, "toS": TURN_S, "title": T("Rolling at steady pace", "Rollen in gleichmäßigem Tempo")}], "events": [{"t": 0, "kind": "motion", "title": T("Cycle start", "Zyklusbeginn")}], "tracks": []},
]


def thermal_model():
    """🌡️ Passive regions on a sunny October afternoon, every one with its weathered material."""
    regions = []
    for rid, (en, de, kind, mat, geom, svf, thick, lkind, char, _) in REGIONS.items():
        m = next(x for x in MAT if x["id"] == mat)
        hc = round(m["densityKgM3"] * m["specificHeatJKgK"] * thick)
        mm = f"{thick * 1000:g}"
        regions.append({"id": rid, "title": T(en, de), "kind": kind, "model": "passive", "material": mat, "areaM2": AREA[rid], "characteristicLengthM": char, "geometry": geom, "skyViewFactor": svf,
                        "layers": [{"id": rid + "-layer", "title": T(f"{m['title']['en']}, {mm} mm", f"{m['title']['de']}, {mm.replace('.', ',')} mm"), "kind": lkind, "material": mat, "thicknessM": thick, "resistanceM2KW": r6(thick / m["conductivityWmK"]), "heatCapacityJM2K": hc, "source": m["source"], "reference": m["reference"]}],
                        "heatCapacityJM2K": hc, "source": m["source"], "reference": m["reference"]})
    return {"environment": {"airTempC": 13, "meanRadiantTempC": 15, "relativeHumidity": 0.7, "windMS": 2.5, "windDirectionDeg": 200, "solarWM2": 520, "diffuseFraction": 0.3, "pressurePa": 101325},
            "operating": [], "emitters": [], "regions": regions, "passengers": [],
            "assumptions": [
                T("Passive surfaces on a sunny October afternoon in the park: absorbed low sun, long-wave exchange with sky and ground, convection and heat capacity; the cart has no electrical element, so its rated power is 0 W.", "Passive Oberflächen an einem sonnigen Oktobernachmittag im Park: absorbierte tiefe Sonne, langwelliger Austausch mit Himmel und Boden, Konvektion und Wärmekapazität; der Wagen hat kein elektrisches Element, seine Nennleistung ist 0 W."),
                T("Weathered surfaces differ from new ones: dull weathered zinc emits 0.28 and absorbs about 0.65 of the sun where new bright zinc emits about 0.1 and absorbs 0.4; the rust-spotted mesh 0.45 and 0.72; the faded red rim absorbs 0.62 where fresh oxide red absorbs about 0.75; the chalked tyres 0.9 (Incropera 2018, Berdahl et al. 2008).", "Verwitterte Oberflächen unterscheiden sich von neuen: stumpf verwittertes Zink emittiert 0,28 und absorbiert etwa 0,65 der Sonne, neues blankes Zink emittiert etwa 0,1 und absorbiert 0,4; das rostfleckige Gitter 0,45 und 0,72; die verblasste rote Felge absorbiert 0,62, frisches Oxidrot etwa 0,75; die ausgekreideten Reifen 0,9 (Incropera 2018, Berdahl et al. 2008)."),
                T("The mesh is modelled as a 1 mm equivalent skin in the plane of the wires; its area is that of the panel faces, of which the wires cover about a quarter. The leaf load is moist (wettedness 0.3) and stays near air temperature by evaporation while the dark tyres and the worn deck are the warm parts.", "Das Gitter ist als 1 mm dicke Ersatzhaut in der Drahtebene modelliert; seine Fläche ist die der Feldflächen, von denen die Drähte etwa ein Viertel bedecken. Die Laubladung ist feucht (Benetzung 0,3) und bleibt durch Verdunstung nahe der Lufttemperatur, während die dunklen Reifen und der abgewetzte Boden die warmen Teile sind."),
                T("Sunlit shares are scenario data: the deck lies under the load in service (exposed 0.55 from below, no sun) and is open to the sun once the cart is emptied.", "Die besonnten Anteile sind Szenariodaten: der Boden liegt im Einsatz unter der Ladung (von unten zu 0,55 frei, keine Sonne) und ist nach dem Entleeren der Sonne ausgesetzt."),
            ]}


STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": WHEELS, "clinical": False, "assumptions": [
    T(f"In service the cart is a rigid frame of SHS 30 x 30 x 2 (EN 10219-2, S235) on two pneumatic tyres 4.00-8 and two rear legs; the axle is a 25 mm round bar in two bearing plates under the bottom rails. Empty mass {EMPTY_KG} kg from section times length of the 1:50 parts, leaf load {MASS['leaves'][0]:g} kg (0.123 m3 of moist matted leaves at 275 kg/m3, heaped as overlapping mounds).", f"Im Einsatz ist der Wagen ein starrer Rahmen aus Quadratrohr 30 x 30 x 2 (EN 10219-2, S235) auf zwei Luftreifen 4.00-8 und zwei hinteren Stützen; die Achse ist ein Rundstahl 25 mm in zwei Lagerblechen unter den Bodenholmen. Leermasse {str(EMPTY_KG).replace('.', ',')} kg aus Querschnitt mal Länge der 1:50-Teile, Laubladung {MASS['leaves'][0]:g} kg (0,123 m3 feuchtes verfilztes Laub mit 275 kg/m3, als überlappende Haufen geschüttet)."),
    T("Pushed, the tyres are the only ground contacts and the worker's hands on the push bar are a pin support 1.02 m above the ground (push height within the 0.9 to 1.1 m range of DIN EN 1005-3 and DIN 33411); rolling resistance 0.05 of the weight on water-bound gravel.", "Geschoben sind die Reifen die einzigen Bodenkontakte, die Hände des Arbeiters am Schiebebügel ein gelenkiges Lager 1,02 m über dem Boden (Schiebehöhe im Bereich 0,9 bis 1,1 m nach DIN EN 1005-3 und DIN 33411); Rollwiderstand 0,05 des Gewichts auf wassergebundener Decke."),
    T(f"Emptied, the chassis has turned {TIP} degrees about the axle and rests on the tyres and the two nose skids; the leaf load lies on the ground on its own contact, so the rigid-body idealisation of its bone still hanging on the deck joint overstates the nose reaction. Wind on the mesh cage (solidity about 0.15, DIN EN 1991-1-4) is not a governing case and is not applied.", f"Entleert hat sich das Fahrgestell um {str(TIP).replace('.', ',')} Grad um die Achse gedreht und ruht auf den Reifen und den zwei Kippkufen; die Laubladung liegt auf eigenem Kontakt am Boden, die Starrkörper-Idealisierung ihres Knochens am Bodengelenk überschätzt daher die Kufenreaktion. Wind auf den Gitterkorb (Völligkeit etwa 0,15, DIN EN 1991-1-4) ist nicht maßgebend und wird nicht angesetzt."),
]}

PENS = {50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": 0.13, "ground": 0.7}, 100: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.2, "ground": 0.35}, 500: {"body": 0.25, "detail": None, "texture": None, "glazing": 0.2, "ground": 0.35}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCH = {50: [{"id": "leaves", "title": T("Loose leaf litter, stippled", "Loses Laub, getüpfelt"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.13}],
         100: [{"id": "leaves", "title": T("Loose leaf litter, stippled", "Loses Laub, getüpfelt"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.1}],
         200: [{"id": "leaves", "title": T("Loose leaf litter, dotted", "Loses Laub, gepunktet"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.6, "penMm": 0.13}],
         500: []}

TAG_TITLES = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
NEW_TAGS = {"hand-cart": T("hand cart", "Handwagen"), "leaf-collection": T("leaf collection", "Laubsammlung"), "leaf-rake": T("leaf rake", "Laubbesen"), "pneumatic-tyres": T("pneumatic tyres", "Luftreifen"), "municipal-depot": T("municipal depot", "Bauhof")}
TAGS = [{"id": t, "title": NEW_TAGS.get(t) or TAG_TITLES[t]} for t in ("used", "park", "public-space", "maintenance", "garden", "autumn", "hand-cart", "leaf-collection", "leaf-rake", "welded-mesh", "galvanised-steel", "plywood", "pneumatic-tyres", "wheels", "municipal-depot", "tool")]
SUMMARY = T("A hand-pushed leaf collection cart of a German municipal parks department after many autumns: a galvanised tube frame on two pneumatic tyres and two rear legs carries a welded mesh cage 1.15 x 0.70 x 0.70 m with a top-hung front gate, half full of moist leaves; the mesh of the right side is bent in and torn off the top rail, one rim is the old faded red and the other a galvanised replacement, the film of the plywood deck is worn through and a greyed leaf rake stands in the rack at the rear corner.",
            "Ein handgeschobener Laubsammelwagen eines kommunalen Grünflächenamts nach vielen Herbsten: ein verzinkter Rohrrahmen auf zwei Luftreifen und zwei hinteren Stützen trägt einen Gitterkorb von 1,15 x 0,70 x 0,70 m mit oben angeschlagener Frontklappe, halb voll mit feuchtem Laub; das Gitter der rechten Seite ist eingedrückt und vom Oberholm abgerissen, eine Felge ist die alte verblasste rote, die andere ein verzinkter Ersatz, der Film des Siebdruckbodens ist durchgewetzt und ein vergrauter Laubbesen steht im Halter an der hinteren Ecke.")
NOTES = T(f"Catalogue-typical municipal mesh hand cart (authored estimate, no brand): cage 1.15 x 0.70 x 0.70 m (about 0.5 m3) of SHS 30 x 30 x 2 with welded mesh 50 x 50 x 4 mm, 12 mm film-faced plywood deck 0.30 m above the ground, two pneumatic wheels 4.00-8 (400 x 100 mm) on a 25 mm axle at 0.86 m track, push bar 1.02 m high, leaf rake 1.60 m with a 0.39 m wide fan. Masses from section times length: empty {EMPTY_KG} kg, with {MASS['leaves'][0]:g} kg of leaves {TOTAL_KG} kg. Geometry and dimensions are literature and authored estimates; nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
          f"Katalogtypischer kommunaler Gitter-Handwagen (Schätzung, keine Marke): Korb 1,15 x 0,70 x 0,70 m (etwa 0,5 m3) aus Quadratrohr 30 x 30 x 2 mit Schweißgitter 50 x 50 x 4 mm, 12 mm Siebdruckboden 0,30 m über dem Boden, zwei Lufträder 4.00-8 (400 x 100 mm) auf einer 25-mm-Achse bei 0,86 m Spur, Schiebebügel 1,02 m hoch, Laubbesen 1,60 m mit 0,39 m breitem Fächer. Massen aus Querschnitt mal Länge: leer {str(EMPTY_KG).replace('.', ',')} kg, mit {MASS['leaves'][0]:g} kg Laub {str(TOTAL_KG).replace('.', ',')} kg. Geometrie und Abmessungen sind Literatur- und Schätzwerte; nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")
DIMENSIONS = {"heightM": 1.77, "widthM": 1.359, "depthM": 0.98, "massKg": TOTAL_KG}
REFERENCES = [
    {"id": "cart-catalogue", "citation": "Catalogue-typical German municipal and gardening hand carts with mesh cage (Gitterwagen, Laubwagen, Gerätewagen): tube frame 30 x 30 mm, welded mesh 50 x 50 x 4 mm, platform 1.0 to 1.2 m x 0.6 to 0.7 m, cage height 0.6 to 0.8 m, two pneumatic wheels 400 x 100 mm, load 250 to 400 kg, own mass 35 to 60 kg; equipment catalogues of German municipal suppliers, 1995-2020 (product type, no maker)."},
    {"id": "wheel-catalogue", "citation": "Catalogue-typical pneumatic wheelbarrow and hand-cart wheel 4.00-8 on a pressed steel rim with roller bearing for a 25 mm axle: diameter 400 mm, width 100 mm, hub length 75 to 80 mm, load 200 to 250 kg, mass about 3.2 kg (tyre and tube 1.7 kg, rim and bearing 1.5 kg); tyre size after the ETRTO Standards Manual, section industrial and implement tyres."},
    {"id": "rake-catalogue", "citation": "Catalogue-typical leaf rake (Laubbesen, Fächerbesen): 22 flat spring-steel tines in a fan 0.35 to 0.50 m wide, ash handle 28 mm x 1.3 to 1.5 m, mass 0.7 to 1.0 kg; gardening tool catalogues (product type, no maker)."},
    {"id": "en-10219-2-2019", "citation": "DIN EN 10219-2:2019-07 Cold formed welded steel structural hollow sections - Part 2: Tolerances, dimensions and sectional properties (SHS 30 x 30 x 2: 1.68 kg/m, A 2.14 cm2, I 2.72 cm4; SHS 20 x 20 x 2: 1.05 kg/m, A 1.34 cm2, I 0.69 cm4; CHS 26.9 x 2.3: 1.40 kg/m)."},
    {"id": "en-10060-2003", "citation": "DIN EN 10060:2004-02 Hot rolled round steel bars for general purposes - Dimensions and tolerances on shape and dimensions (round 25 mm: 3.85 kg/m)."},
    {"id": "en-10223-4-2012", "citation": "DIN EN 10223-4:2013-02 Steel wire and wire products for fencing and netting - Part 4: Steel wire welded mesh fencing (mesh 50 x 50 mm of 4 mm wire: 0.0986 kg/m of wire, about 3.95 kg/m2)."},
    {"id": "en-636-2015", "citation": "DIN EN 636:2015-05 Plywood - Specifications (exterior birch plywood, phenolic film faced, density about 700 kg/m3)."},
    {"id": "en-338-2016", "citation": "DIN EN 338:2016-07 Structural timber - Strength classes (D40, the class of European ash: mean density 660 to 690 kg/m3, E0,mean 13 kN/mm2, fm,k 40 N/mm2)."},
    {"id": "en-1005-3-2009", "citation": "DIN EN 1005-3:2009-01 Safety of machinery - Human physical performance - Part 3: Recommended force limits for machinery operation (pushing with two hands; handle heights between about 0.9 and 1.1 m)."},
    {"id": "din-33411-5-1999", "citation": "DIN 33411-5:1999-11 Human physical strength - Part 5: Maximal isometric action forces, values (push and pull forces at handle heights around 1.0 m)."},
    {"id": "en-1991-1-4-2010", "citation": "DIN EN 1991-1-4:2010-12 Eurocode 1: Actions on structures - Part 1-4: General actions - Wind actions (force coefficients of lattice surfaces by solidity ratio)."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood 700 kg/m3: 0.17 W/mK, 1600 J/kgK; rubber 1200 kg/m3: 0.17 W/mK, 1400 J/kgK; steel 50 W/mK, 450 J/kgK; hardwood 700 kg/m3: 0.18 W/mK)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity of galvanised sheet: bright about 0.1 to 0.23, oxidised grey 0.28; oxidised and rusted steel 0.6 to 0.8; rubber 0.93)."},
    {"id": "berdahl-2008", "citation": "Berdahl, P., Akbari, H., Levinson, R., Miller, W. A. (2008). Weathering of roofing materials - An overview. Construction and Building Materials 22(4), 423-433 (solar reflectance of coatings and metals changes with weathering and soiling)."},
    {"id": "epa-2016", "citation": "U.S. Environmental Protection Agency, Office of Resource Conservation and Recovery (2016). Volume-to-Weight Conversion Factors (yard trimmings, leaves, uncompacted: 250 to 500 lb per cubic yard, about 150 to 300 kg/m3)."},
]
REP_DECISIONS = {
    50: dict(
        silhouette=T("Side elevation 27 x 35 mm, front 20 x 35 mm, plan 27 x 20 mm: the tube frame with rear legs, nose skids and push bar, the mesh cage as translucent panels hatched at the true 50 mm pitch, the leaf load as a heap of overlapping mounds behind them, the gate on its hinge eyes, both wheels with tyre and dished rim on the axle, and the leaf rake standing in cup and clip with its fan above the cage. Every front and plan shape is a placed solid, so the tipped chassis, the open gate and the slid-out load read right in all views.", "Seitenansicht 27 x 35 mm, Vorderansicht 20 x 35 mm, Draufsicht 27 x 20 mm: der Rohrrahmen mit hinteren Stützen, Kippkufen und Schiebebügel, der Gitterkorb als durchscheinende Felder, in wahrer 50-mm-Teilung schraffiert, die Laubladung als Haufen überlappender Hügel dahinter, die Klappe an ihren Scharnierösen, beide Räder mit Reifen und Schüsselfelge auf der Achse und der Laubbesen in Köcher und Klemme mit seinem Fächer über dem Korb. Jede Form der Vorderansicht und der Draufsicht ist ein platzierter Körper, so dass das gekippte Fahrgestell, die offene Klappe und die herausgerutschte Ladung in allen Ansichten richtig erscheinen."),
        retained=T("Posts, rails, cross members, bearing plates, rubber feet, skids, handle arms, bar and the two torn grip sleeves, hinge eyes, drop bolt, valve, rack cup with lug and spring clip, ferrule and fan; traces as strokes: the crease and the torn welds of the bent mesh, rust runs below the welds, scuffed legs, worn skids, tread, rim holes and chipped paint, mud, the split handle, single leaves on the load and caught in the mesh, the wire patch on the gate.", "Pfosten, Holme, Querträger, Lagerbleche, Gummifüße, Kufen, Bügelarme, Bügel und die zwei gerissenen Griffhülsen, Scharnierösen, Fallriegel, Ventil, Köcher mit Lasche und Federklemme, Tülle und Fächer; Spuren als Striche: Knick und abgerissene Schweißpunkte des eingedrückten Gitters, Rostläufer unter den Schweißnähten, verschrammte Stützen, abgenutzte Kufen, Profil, Felgenlöcher und abgeplatzter Lack, Schmutz, der gespaltene Stiel, einzelne Blätter auf der Ladung und im Gitter, der Drahtflicken an der Klappe."),
        merged=T("The left and right halves of the frame coincide in the side elevation; the 22 tines are one fan sheet with eleven tine strokes.", "Linke und rechte Rahmenhälfte decken sich in der Seitenansicht; die 22 Zinken sind ein Fächerblatt mit elf Zinkenstrichen."),
        omitted=T("Weld seams, split pins of the axle, bearing balls, the gate stay chain (3 mm) and the curl of the tine tips.", "Schweißnähte, Splinte der Achse, Lagerkugeln, die Haltekette der Klappe (3 mm) und die Krümmung der Zinkenspitzen."),
        thinElements=T("Mesh panels (1 mm skin), deck 12 mm (0.24 mm) and fan 2 mm are filled shapes carried by their pens; the 4 mm wires are drawn one by one as 0.13 mm texture strokes; traces are 0.13 mm texture and 0.25 mm detail strokes.", "Gitterfelder (1 mm Haut), Boden 12 mm (0,24 mm) und Fächer 2 mm sind gefüllte Formen, getragen von ihren Stiften; die 4-mm-Drähte sind einzeln als 0,13-mm-Texturstriche gezeichnet; Spuren sind 0,13-mm-Textur- und 0,25-mm-Detailstriche."),
        hatching=T("Stipple at 0.9 mm on the leaf load; the welded mesh is no hatch but drawn wire by wire at its true 50 mm pitch, the wires of the bent field out of line and sagging, the gate wires in the front view.", "Tüpfelung mit 0,9 mm auf der Laubladung; das Schweißgitter ist keine Schraffur, sondern Draht für Draht in wahrer 50-mm-Teilung gezeichnet, die Drähte des eingedrückten Felds aus der Flucht und durchhängend, die Klappendrähte in der Vorderansicht."),
        styles=T("Tones from black to white: tyres 0.16, grips 0.2, rake fan 0.34, deck 0.38, red rim 0.42, leaves 0.52 to 0.56, gate frame 0.58, frame 0.62, replaced rim 0.7, handle 0.74, mesh 0.8.", "Töne von Schwarz bis Weiß: Reifen 0,16, Griffe 0,2, Besenfächer 0,34, Boden 0,38, rote Felge 0,42, Laub 0,52 bis 0,56, Klappenrahmen 0,58, Rahmen 0,62, ersetzte Felge 0,7, Stiel 0,74, Gitter 0,8."),
        overlays=T("Thermal colours per region; structural members on frame, axle, wheels, gate, load and rake.", "Thermische Farben je Bereich; Tragglieder an Rahmen, Achse, Rädern, Klappe, Ladung und Besen.")),
    100: dict(
        silhouette=T("Side elevation 13.6 x 17.7 mm, front 9.8 x 17.7 mm: frame, legs, skids as wedges, push bar with one grip sleeve, mesh panels hatched at every second wire, the load as six simplified mounds, wheels with chamfered tyre, the rake with ferrule and a six-segment fan.", "Seitenansicht 13,6 x 17,7 mm, Vorderansicht 9,8 x 17,7 mm: Rahmen, Stützen, Kufen als Keile, Schiebebügel mit einer Griffhülse, Gitterfelder mit jedem zweiten Draht schraffiert, die Ladung als sechs vereinfachte Haufen, Räder mit gefastem Reifen, der Besen mit Tülle und sechsteiligem Fächer."),
        retained=T("All tubes, the bent-in mesh field, feet, hinge eyes, rack cup and clip; traces: the crease and torn welds, two rust runs, tread, hub, a paint chip, six leaves, the wire patch.", "Alle Rohre, das eingedrückte Gitterfeld, Füße, Scharnierösen, Köcher und Klemme; Spuren: Knick und abgerissene Schweißpunkte, zwei Rostläufer, Profil, Nabe, ein Lackschaden, sechs Blätter, der Drahtflicken."),
        merged=T("Bearing plates are 30 mm blocks under the rails; cup, floor and lug are one block; the clip is one block around the handle; the two grip sleeves are one.", "Lagerbleche sind 30-mm-Blöcke unter den Holmen; Köcher, Boden und Lasche sind ein Block; die Klemme ist ein Block um den Stiel; die zwei Griffhülsen sind eine."),
        omitted=T("Drop bolt, valve, rim holes, mud, the handle split, leaves caught in the mesh.", "Fallriegel, Ventil, Felgenlöcher, Schmutz, der Stielspalt, Blätter im Gitter."),
        thinElements=T("Mesh skin, deck (0.12 mm) and fan are filled shapes carried by their pens; traces are 0.1 mm texture and 0.18 mm detail strokes.", "Gitterhaut, Boden (0,12 mm) und Fächer sind gefüllte Formen, getragen von ihren Stiften; Spuren sind 0,1-mm-Textur- und 0,18-mm-Detailstriche."),
        hatching=T("Stipple at 0.8 mm on the leaf load; every second wire of the mesh (100 mm) is drawn as a stroke.", "Tüpfelung mit 0,8 mm auf der Laubladung; jeder zweite Draht des Gitters (100 mm) ist als Strich gezeichnet."),
        styles=T("Tones as at 1:50.", "Töne wie bei 1:50."),
        overlays=T("As at 1:50.", "Wie bei 1:50.")),
    200: dict(
        silhouette=T("Side elevation 6.8 x 8.9 mm, front 4.9 x 8.9 mm: the cage frame of 30 mm tubes, a 42 mm deck slab, mesh panels, the gate as a 30 mm frame, the load as three mounds, block tyres with rim discs, the rake as handle and fan.", "Seitenansicht 6,8 x 8,9 mm, Vorderansicht 4,9 x 8,9 mm: der Korbrahmen aus 30-mm-Rohren, eine 42-mm-Bodenplatte, Gitterfelder, die Klappe als 30-mm-Rahmen, die Ladung als drei Haufen, Blockreifen mit Felgenscheiben, der Besen als Stiel und Fächer."),
        retained=T("Posts, rails, top cross members, skid noses, bearing blocks, handle arms and bar, the rack cup; traces: the hub, two tine strokes.", "Pfosten, Holme, obere Querträger, Kufennasen, Lagerblöcke, Bügelarme und Bügel, der Köcher; Spuren: die Nabe, zwei Zinkenstriche."),
        merged=T("Deck and bottom cross members are one slab; feet go into the legs; the gate frame is drawn 30 mm and reaches the top rail where the hinge eyes were; the bent mesh field is flat again; the nine mounds of the load are three; the fan is drawn lighter (tone 0.5) with two tines so it stays open.", "Boden und untere Querträger sind eine Platte; die Füße gehen in den Stützen auf; der Klappenrahmen ist 30 mm gezeichnet und reicht bis zum Oberholm, wo die Scharnierösen waren; das eingedrückte Gitterfeld ist wieder eben; die neun Haufen der Ladung sind drei; der Fächer ist heller (Ton 0,5) mit zwei Zinken gezeichnet, damit er offen bleibt."),
        omitted=T("Grip sleeve, hinge eyes, clip, ferrule, rust runs, leaves; in the drawings also the mesh wires and the crease of the bent field (0.2 mm deep here).", "Griffhülse, Scharnierösen, Klemme, Tülle, Rostläufer, Blätter; in den Zeichnungen auch die Gitterdrähte und der Knick des eingedrückten Felds (hier 0,2 mm tief)."),
        thinElements=T("Mesh skin and fan are filled shapes carried by their pens; axle, push bar and rake handle keep their true 25 to 28 mm as slender parts; detail strokes 0.13 mm, no texture pen.", "Gitterhaut und Fächer sind gefüllte Formen, getragen von ihren Stiften; Achse, Schiebebügel und Besenstiel behalten als schlanke Teile ihre wahren 25 bis 28 mm; Detailstriche 0,13 mm, kein Texturstift."),
        hatching=T("Dots at 0.6 mm on the leaf load; no mesh wire is drawn: a 0.13 mm stroke is as heavy as a frame tube here and a grid of them turns the cage into a barred crate, so the mesh reads by the light translucent tone of its panels with the load behind and the frame tubes lead.", "Punkte mit 0,6 mm auf der Laubladung; kein Gitterdraht ist gezeichnet: ein 0,13-mm-Strich ist hier so schwer wie ein Rahmenrohr und ein Raster daraus macht den Korb zur Lattenkiste, also liest sich das Gitter über den hellen durchscheinenden Ton seiner Felder mit der Ladung dahinter und die Rahmenrohre führen."),
        styles=T("Tones as at 1:50.", "Töne wie bei 1:50."),
        overlays=T("As at 1:50.", "Wie bei 1:50.")),
    500: dict(
        silhouette=T("Side elevation 2.7 x 3.5 mm, front 2.0 x 3.5 mm, plan 2.7 x 2.0 mm: the cage as a light panel in its tube outline, the leaf load as one dark heap of two mounds, two disc wheels, the rake as a line with its fan above the cage.", "Seitenansicht 2,7 x 3,5 mm, Vorderansicht 2,0 x 3,5 mm, Draufsicht 2,7 x 2,0 mm: der Korb als helles Feld in seinem Rohrumriss, die Laubladung als ein dunkler Haufen aus zwei Hügeln, zwei Scheibenräder, der Besen als Linie mit seinem Fächer über dem Korb."),
        retained=T("Cage outline, gate frame, leaf mass, wheels with rims, axle, push bar, rake handle and fan, rack block.", "Korbumriss, Klappenrahmen, Laubmasse, Räder mit Felgen, Achse, Schiebebügel, Besenstiel und Fächer, Halterblock."),
        merged=T("The push handle is a 75 mm bar on two 75 mm arms, open between the arms; the nose skids are 75 mm blocks under the front corners with the bevelled nose of the true skid, so they rest on the ground when tipped; bearing plates are 75 mm blocks; the rack is one 75 mm block; rims are discs as wide as the tyres; the mounds of the load are two.", "Der Schiebegriff ist ein 75-mm-Stab auf zwei 75-mm-Armen, zwischen den Armen offen; die Kippkufen sind 75-mm-Blöcke unter den vorderen Ecken mit der abgeschrägten Nase der wahren Kufe, sodass sie gekippt am Boden aufliegen; Lagerbleche sind 75-mm-Blöcke; der Halter ist ein 75-mm-Block; Felgen sind Scheiben in Reifenbreite; die Haufen der Ladung sind zwei."),
        omitted=T("Bottom cross members, feet, grips, hinge eyes, the bent mesh field and all traces of use, which are below 0.15 mm here.", "Untere Querträger, Füße, Griffe, Scharnierösen, das eingedrückte Gitterfeld und alle Gebrauchsspuren, die hier unter 0,15 mm liegen."),
        thinElements=T("Frame tubes (30 mm, 0.06 mm), axle and rake handle are slender parts at their true section, carried by the 0.25 mm body pen; mesh skin, deck and fan are sheets carried by the 0.2 mm glazing and 0.25 mm body pens. Widened to 75 mm: the push bar and its arms, skid, bearing and rack blocks and the rims.", "Rahmenrohre (30 mm, 0,06 mm), Achse und Besenstiel sind schlanke Teile im wahren Querschnitt, getragen vom 0,25-mm-Körperstift; Gitterhaut, Boden und Fächer sind Bleche, getragen vom 0,2-mm-Glas- und 0,25-mm-Körperstift. Auf 75 mm verbreitert: der Schiebebügel und seine Arme, Kufen-, Lager- und Halterblöcke und die Felgen."),
        hatching=T("No hatch: the mesh reads by its light translucent tone.", "Keine Schraffur: das Gitter liest sich über seinen hellen durchscheinenden Ton."),
        styles=T("Tones as at 1:50.", "Töne wie bei 1:50."),
        overlays=T("As at 1:50.", "Wie bei 1:50.")),
}
VOL_DECISIONS = {
    50: T("1:50 after a municipal mesh hand cart: posts, rails and cross members are SHS 30 x 30 boxes butt-welded between the continuous posts, the rear posts running down as legs onto 40 mm rubber feet; a 25 mm axle in two 8 mm bearing plates; wheels as a revolved tyre ring 4.00-8 with rounded shoulders around a dished rim with hub, the right rim red, the left galvanised, each with its valve; a 12 mm deck sheet; the cage of 1 mm mesh skins with every 4 mm wire at 50 mm as slender capsules, the right side split around a V-shaped field bent in by 40 mm; the gate of SHS 20 x 20 with its mesh, two 15 mm hinge eyes and a drop bolt; nose skids of flat steel; push bar 27 mm on two arms with two torn grip sleeves; the wire patch low on the gate as a square of finer 25 mm mesh laid on the gate wires with two crossed tie wires; the leaf load as nine overlapping low round mounds with slumped flanks (three large ones along the deck, six lumps at their feet), a heap in the cage and on the ground alike; the rack as a bored cup on a lug and a three-part spring clip; the rake as a 28 mm handle, a 34 mm ferrule and a 2 mm fan sheet.", "1:50 nach einem kommunalen Gitter-Handwagen: Pfosten, Holme und Querträger sind Quadratrohr-30-x-30-Quader, stumpf zwischen die durchlaufenden Pfosten geschweißt, die hinteren Pfosten laufen als Stützen auf 40-mm-Gummifüße hinab; eine 25-mm-Achse in zwei 8-mm-Lagerblechen; Räder als gedrehter Reifenring 4.00-8 mit runden Schultern um eine Schüsselfelge mit Nabe, die rechte Felge rot, die linke verzinkt, je mit Ventil; ein 12-mm-Bodenblatt; der Korb aus 1-mm-Gitterhäuten mit jedem 4-mm-Draht im Abstand 50 mm als schlanke Kapseln, die rechte Seite um ein 40 mm eingedrücktes V-förmiges Feld geteilt; die Klappe aus Quadratrohr 20 x 20 mit Gitter, zwei 15-mm-Scharnierösen und Fallriegel; Kippkufen aus Flachstahl; Schiebebügel 27 mm an zwei Armen mit zwei gerissenen Griffhülsen; der Drahtflicken unten an der Klappe als Quadrat aus feinerem 25-mm-Gitter auf den Klappendrähten mit zwei gekreuzten Bindedrähten; die Laubladung als neun überlappende flache runde Haufen mit abgesackten Flanken (drei große entlang des Bodens, sechs Klumpen an ihren Füßen), im Korb wie am Boden ein Haufen; der Halter als gebohrter Köcher an einer Lasche und dreiteilige Federklemme; der Besen als 28-mm-Stiel, 34-mm-Tülle und 2-mm-Fächerblatt."),
    100: T("1:100 is its own model: every second mesh wire (100 mm pitch) lies as a slender capsule on the skins, the patch is its four edge wires, bearing plates are 30 mm blocks, the cup with floor and lug is one solid block and the clip one block around the handle, one grip sleeve, hinge eyes lengthened to 60 mm, skids five-point wedges, tyres chamfered, rims with a plain web, drop bolt and valves left out, the load six mounds with a five-point flank, the fan with six segments.", "1:100 ist ein eigenes Modell: jeder zweite Gitterdraht (Teilung 100 mm) liegt als schlanke Kapsel auf den Häuten, der Flicken sind seine vier Randdrähte, Lagerbleche sind 30-mm-Blöcke, Köcher mit Boden und Lasche ein voller Block und die Klemme ein Block um den Stiel, eine Griffhülse, Scharnierösen auf 60 mm verlängert, Kufen als fünfeckige Keile, Reifen gefast, Felgen mit ebenem Steg, Fallriegel und Ventile entfallen, die Ladung sechs Haufen mit fünfpunktiger Flanke, der Fächer mit sechs Segmenten."),
    200: T("1:200: the legs reach the ground without feet, deck and bottom cross members are one 42 mm slab, the front posts run down into the skid noses, the bent mesh field is flat, the gate frame is 30 mm and bears on the top rail, handle arms are 30 mm bars, axle, push bar and rake handle are slender at their true section, tyres are square rings around rim discs, the mesh typified to four upright and three level wires per side and two by three on rear and gate, the load three mounds, the rack one block, the fan four segments.", "1:200: die Stützen reichen ohne Füße zum Boden, Boden und untere Querträger sind eine 42-mm-Platte, die vorderen Pfosten laufen in die Kufennasen hinab, das eingedrückte Gitterfeld ist eben, der Klappenrahmen ist 30 mm und liegt am Oberholm an, Bügelarme sind 30-mm-Stäbe, Achse, Schiebebügel und Besenstiel sind schlank im wahren Querschnitt, Reifen sind eckige Ringe um Felgenscheiben, das Gitter typisiert auf vier stehende und drei liegende Drähte je Seite und zwei mal drei an Rückwand und Klappe, die Ladung drei Haufen, der Halter ein Block, der Fächer vier Segmente."),
    500: T("1:500: the cage is its outline of true 30 mm tubes declared slender around the mesh skins and the deck sheet, the gate four slender 20 mm tubes with its skin, the mesh typified to two upright and two level wires per side and one by two on rear and gate so the skins read as mesh, the push handle an open loop of a 75 mm bar across on two 75 mm arms from the rear post tops, the nose skids 75 mm blocks with the bevelled nose of the true skid, the axle slender in two 75 mm bearing blocks, the wheels square tyre rings around rim discs of tyre width, the leaf load two overlapping mounds, the rack a 75 mm block and the rake a slender handle with a two-segment fan sheet. Widened to the 75 mm feature: push bar and its arms, skid blocks, bearing blocks, rack block and rim width.", "1:500: der Korb ist sein Umriss aus wahren, als schlank erklärten 30-mm-Rohren um die Gitterhäute und das Bodenblatt, die Klappe vier schlanke 20-mm-Rohre mit ihrer Haut, das Gitter typisiert auf zwei stehende und zwei liegende Drähte je Seite und einen mal zwei an Rückwand und Klappe, damit die Häute als Gitter lesbar sind, der Schiebegriff ein offener Bügel aus einem 75-mm-Querstab auf zwei 75-mm-Armen von den hinteren Pfostenköpfen, die Kippkufen 75-mm-Blöcke mit der abgeschrägten Nase der wahren Kufe, die Achse schlank in zwei 75-mm-Lagerblöcken, die Räder eckige Reifenringe um Felgenscheiben in Reifenbreite, die Laubladung zwei überlappende Haufen, der Halter ein 75-mm-Block und der Besen ein schlanker Stiel mit zweiteiligem Fächerblatt. Auf das 75-mm-Merkmal verbreitert: Schiebebügel und seine Arme, Kufenblöcke, Lagerblöcke, Halterblock und Felgenbreite."),
}

representations, volumes = {}, {}
for d in (500, 200, 100, 50):
    S = SCALES[d]
    representations[str(d)] = {"status": "authored", "denominator": d, "validRange": {"minDenominator": RANGES[d][0], "maxDenominator": RANGES[d][1]}, "pens": PENS[d], "hatches": HATCH[d], "geometry": S.views, "decisions": REP_DECISIONS[d]}
    volumes[str(d)] = {"status": "authored", "denominator": d, "body": S.body, "thermal": S.thermal, "structure": S.structure, "decisions": [VOL_DECISIONS[d]]}

asset = {
    "id": "used-leaf-collection-cart",
    "category": "objects",
    "title": T("Used Leaf Collection Cart", "Gebrauchter Laubsammelwagen"),
    "summary": SUMMARY,
    "tags": TAGS,
    "provenance": {"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": NOTES},
    "dimensions": DIMENSIONS,
    "materials": MAT,
    "rig": {"kind": "mechanical", "root": "axle", "bones": BONES},
    "anchors": ANCHORS,
    "representations": representations,
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": thermal_model(),
    "structure": STRUCTURE,
    "volumes": volumes,
    "presentation": {"defaultPose": "in-service", "defaultClip": "pushing", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}
with open(OUT, "w", encoding="utf-8") as fh:
    json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, fh, ensure_ascii=False, indent=1)
print("[DEBUG] wrote", OUT, "tip", TIP, "slide", SLIDE_OUT, "mass", TOTAL_KG, "empty", EMPTY_KG, MASS, {d: (len(s.body), len(s.thermal), len(s.structure), {v: len(g) for v, g in s.views.items()}) for d, s in SCALES.items()})
