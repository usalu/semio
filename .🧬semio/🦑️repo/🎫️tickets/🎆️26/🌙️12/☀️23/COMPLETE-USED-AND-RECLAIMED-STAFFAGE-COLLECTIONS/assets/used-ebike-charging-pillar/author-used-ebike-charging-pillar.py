#!/usr/bin/env python3
"""🔌️ Authors the staffage asset `used-ebike-charging-pillar`: a stainless steel e-bike charging pillar with four lockers, each with a socket outlet, dowelled to its concrete foundation.

Every number is hand-chosen here once; the 2D shapes and the 3D solids of every scale are drawn from the same part numbers, each scale by its own function.
Run: python3 author-used-ebike-charging-pillar.py  (writes 🔣️.json next to this file).

See ../../brief.md and the staffage README (🎓️teaching/🏛️architecture/🧍️staffage/README.md).
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-ebike-charging-pillar"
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


FOUND = (-0.25, 0.25, -0.60, 0.0, -0.30, 0.30)
CX, CZ, GAUGE = 0.130, 0.180, 0.002
U_PLATE, U_TOP = 0.010, 1.520
PLATE_Z = 0.215
NUT_X, NUT_Z, NUT_AF, NUT_TOP = 0.085, 0.197, 0.018, 0.0235
ROD_R, ROD_EMBED, ROD_TOP = 0.006, 0.110, 0.0275
DOOR_X0, DOOR_X1, DOOR_Z0, DOOR_Z1 = 0.130, 0.148, -0.168, 0.164
HINGE_X, HINGE_Z, HINGE_R = 0.139, 0.170, 0.006
PITCH = 0.240
SERVICE = (0.025, 0.335)
LOCKERS = [(0.345 + PITCH * k, 0.575 + PITCH * k) for k in range(4)]
SERVICE_OPEN = (0.040, 0.320)
LOCKER_OPEN = [(0.360 + PITCH * k, 0.560 + PITCH * k) for k in range(4)]
OPEN_Z = 0.150
SHELF_U = 0.340
SOCKET = (-0.128, -0.083, 0.420, 0.500, -0.040, 0.040)
BOARD = (-0.128, -0.038, 0.070, 0.290, -0.110, 0.110)
BEZEL = (0.130, 0.142, 1.345, 1.485, -0.110, 0.110)
PANE = (0.142, 0.145, 1.365, 1.465, -0.090, 0.050)
ROOF_X0, ROOF_X1, ROOF_Z, ROOF_FRONT, ROOF_BACK = -0.145, 0.165, 0.195, 1.575, 1.545
LOCK, LOCK_Z = 0.013, -0.146
DOORS = ["service-door"] + [f"locker-door-{k + 1}" for k in range(4)]
DOOR_Y = dict(zip(DOORS, [SERVICE] + LOCKERS))
REPLACED = "locker-door-3"
FR = {"footing": (0.0, -0.60, 0.0), "pillar": (0.0, 0.0, 0.0)}
for _d in DOORS:
    FR[_d] = (HINGE_X, DOOR_Y[_d][0], HINGE_Z)
FEATURE = {"50": 0.0075, "100": 0.015, "200": 0.03, "500": 0.075}

MATERIALS = [
    {"id": "stainless", "title": T("Stainless steel sheet 1.4301, brushed, scratched and soiled", "Edelstahlblech 1.4301, geschliffen, zerkratzt und verschmutzt"), "emissivity": 0.35, "solarAbsorptivity": 0.5, "densityKgM3": 7900, "conductivityWmK": 15, "specificHeatJKgK": 500, "elasticModulusPa": 200e9, "strengthPa": 230e6, "source": "literature", "reference": "en-10088-2"},
    {"id": "steel-galv", "title": T("Galvanised steel sheet DX51D+Z275 with dull zinc patina (replacement door)", "Verzinktes Stahlblech DX51D+Z275 mit stumpfer Zinkpatina (Ersatztür)"), "emissivity": 0.45, "solarAbsorptivity": 0.68, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 270e6, "source": "authored-estimate", "reference": "en-10346"},
    {"id": "polycarbonate", "title": T("Polycarbonate display pane, hazed and yellowed by UV", "Displayscheibe aus Polycarbonat, durch UV eingetrübt und vergilbt"), "emissivity": 0.9, "solarAbsorptivity": 0.55, "densityKgM3": 1200, "conductivityWmK": 0.2, "specificHeatJKgK": 1200, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": "polymer", "title": T("Grey thermoplastic of socket outlets and the distribution enclosure", "Grauer Thermoplast der Steckdosen und des Verteilergehäuses"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 1150, "conductivityWmK": 0.2, "specificHeatJKgK": 1300, "source": "literature", "reference": "iso-10456-2007"},
    {"id": "concrete", "title": T("Cast-in-place concrete C25/30 (foundation block)", "Ortbeton C25/30 (Fundamentblock)"), "emissivity": 0.92, "solarAbsorptivity": 0.65, "densityKgM3": 2400, "conductivityWmK": 1.65, "specificHeatJKgK": 1000, "elasticModulusPa": 31e9, "strengthPa": 25e6, "source": "literature", "reference": "iso-10456-2007"},
]
RHO_SS, RHO_GALV = 7900, 7850


def loc(bone, x, y):
    """📐️ A world point (x ahead, y up) of the rest pose in the (u, v) plane of an upright bone."""
    ox, oy, _ = FR[bone]
    return (r6(y - oy), r6(-(x - ox)))


def wz(bone, z):
    """↔️ The lateral coordinate w of a world z in the frame of a bone."""
    return r6(z - FR[bone][2])


def wbox(sid, bone, b, material, tone, role="body", **extra):
    """📦️ A box solid from a world box (x0, x1, y0, y1, z0, z1) of the rest pose."""
    x0, x1, y0, y1, z0, z1 = b
    u, v = loc(bone, (x0 + x1) / 2, (y0 + y1) / 2)
    s = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": tone, "size": [r6(y1 - y0), r6(x1 - x0), r6(z1 - z0)], "transform": {"translation": [u, v, wz(bone, (z0 + z1) / 2)]}}
    s.update(extra)
    return s


def shape(sid, bone, geom, role, z, tone, filled=True, region=None, material=None, **extra):
    """✏️ One 2D shape."""
    s = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    if isinstance(region, list):
        s["regions"] = region
    elif region:
        s["region"] = region
    if material:
        s["material"] = material
    s.update(geom)
    s.update(extra)
    return s


def erect(bone, x0, x1, y0, y1):
    """🟥️ A side-elevation rectangle of a world rectangle in the (u, v) plane of its bone."""
    ox, oy, _ = FR[bone]
    return {"kind": "rect", "x": r6(y0 - oy), "y": r6(-(x1 - ox)), "w": r6(y1 - y0), "h": r6(x1 - x0)}


def epoly(bone, points, closed=True):
    """🔷️ A side-elevation polygon of world points (x, y)."""
    return {"kind": "poly", "points": [list(loc(bone, *p)) for p in points], "closed": closed}


def frect(z0, z1, y0, y1):
    """🟦️ A front rectangle in rest world (z, y)."""
    return {"kind": "rect", "x": r6(z0), "y": r6(y0), "w": r6(z1 - z0), "h": r6(y1 - y0)}


def fpoly(points, closed=False):
    """🔹️ A front polyline in rest world (z, y)."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def prect(x0, x1, z0, z1):
    """🟩️ A plan rectangle in rest world (x, z)."""
    return {"kind": "rect", "x": r6(x0), "y": r6(z0), "w": r6(x1 - x0), "h": r6(z1 - z0)}


def sweep(z0, z1):
    """🌀️ The extruded placement of a part that turns with its door."""
    return {"solid": {"kind": "extruded", "sweep": "w", "z0": r6(z0), "z1": r6(z1)}}


def hexagon(v0, w0, across_flats):
    """⬡️ A hexagon in the (v, w) plane with two flats across v."""
    rad = across_flats / 2 / math.cos(math.pi / 6)
    return [[r6(v0 + rad * math.cos(math.pi / 2 + k * math.pi / 3)), r6(w0 + rad * math.sin(math.pi / 2 + k * math.pi / 3))] for k in range(6)]


HALF_TURN = {"count": 2, "rotationAxis": [1, 0, 0], "rotationRad": r6(math.pi), "origin": [0, 0, 0]}
NUT_HALF_W = NUT_AF / 2 / math.cos(math.pi / 6)


class Scale:
    """🗂️ Collects the solids and the shapes of one scale."""

    def __init__(self, key):
        self.key = key
        self.body, self.thermal, self.struct = [], [], []
        self.e, self.f, self.p = [], [], []

    def th(self, sid, region, **extra):
        """🌡️ Binds a body solid to a thermal region."""
        self.thermal.append({"id": "th-" + sid, "of": sid, "region": region, **extra})

    def box(self, sid, bone, b, material, tone, region, role="body", views="efp", z=3.0, hatch=None, shape_region=None, thermal=True, **extra):
        """📦️ A fixed box with its thermal binding and its rectangles in the named views."""
        x0, x1, y0, y1, z0, z1 = b
        self.body.append(wbox(sid, bone, b, material, tone, role, **extra))
        if thermal:
            self.th(sid, region)
        more = {"hatch": hatch} if hatch else {}
        sr = shape_region or region
        if "e" in views:
            self.e.append(shape(sid, bone, erect(bone, x0, x1, y0, y1), role, z, tone, region=sr, material=material, **more))
        if "f" in views:
            self.f.append(shape(sid, bone, frect(z0, z1, y0, y1), role, z, tone, region=sr, material=material, **more))
        if "p" in views:
            self.p.append(shape(sid, bone, prect(x0, x1, z0, z1), role, z, tone, region=sr, material=material, **more))

    def door(self, sid, bone, b, material, tone, region, role="body", z=6.0, solid=True, views="efp", **extra):
        """🚪️ A box on a door with its swept shape in the named views."""
        x0, x1, y0, y1, z0, z1 = b
        if solid:
            self.body.append(wbox(sid, bone, b, material, tone, role, **extra))
            self.th(sid, region)
        s = shape(sid, bone, erect(bone, x0, x1, y0, y1), role, z, tone, region=region, material=material, **sweep(z0, z1))
        for name, target in (("e", self.e), ("f", self.f), ("p", self.p)):
            if name in views:
                target.append(dict(s))


def door_material(door):
    """🔩️ Material, tone and region of a door leaf."""
    if door == REPLACED:
        return "steel-galv", 0.5, "door-galvanised"
    if door == "service-door":
        return "stainless", 0.72, "casing-steel"
    return "stainless", 0.75, "locker-doors"


def shell_profile():
    """🧱️ The U of back and side walls in (v, w), open to the front frame."""
    a, b, g = CX, CZ, GAUGE
    return [[-a + g, -b], [a, -b], [a, b], [-a + g, b], [-a + g, b - g], [a - g, b - g], [a - g, -b + g], [-a + g, -b + g]]


def frame_holes():
    """🕳️ The five door openings of the front frame in (w, u)."""
    return [[[-OPEN_Z, r6(u0)], [OPEN_Z, r6(u0)], [OPEN_Z, r6(u1)], [-OPEN_Z, r6(u1)]] for u0, u1 in [SERVICE_OPEN] + LOCKER_OPEN]


def tube(sid, x0, x1, u0, u1, tone):
    """🧱️ The casing as a closed hollow tube of the true 2 mm wall in (v, w)."""
    return {"id": sid, "kind": "extrude", "bone": "pillar", "material": "stainless", "role": "body", "tone": tone, "profile": [[-x1, -CZ], [-x0, -CZ], [-x0, CZ], [-x1, CZ]], "holes": [[[-x1 + GAUGE, -CZ + GAUGE], [-x0 - GAUGE, -CZ + GAUGE], [-x0 - GAUGE, CZ - GAUGE], [-x1 + GAUGE, CZ - GAUGE]]], "plane": "yz", "from": r6(u0), "to": r6(u1)}


def roof_points():
    """🏠️ The monopitch cap in world (x, y): 55 mm fascia at the front, 25 mm at the back."""
    return [(ROOF_X1, U_TOP), (ROOF_X1, ROOF_FRONT), (ROOF_X0, ROOF_BACK), (ROOF_X0, U_TOP)]


def ribbon(points, width):
    """🎗️ A closed ribbon of the given width around a polyline."""
    left, right = [], []
    for k, (a, b) in enumerate(points):
        (pa, pb), (na, nb) = points[max(k - 1, 0)], points[min(k + 1, len(points) - 1)]
        length = math.hypot(na - pa, nb - pb)
        da, db = -(nb - pb) / length * width / 2, (na - pa) / length * width / 2
        left.append((a + da, b + db))
        right.append((a - da, b - db))
    return left + right[::-1]


def on_door(target, sid, door, points, role="texture", z=6.7, tone=0.35, region=None):
    """🪧️ A filled mark on the outer face of a door from world (z, y) points, swept 0.1 mm into the face so that it turns with the door."""
    _, oy, oz = FR[door]
    face = -(DOOR_X1 - HINGE_X)
    target.append(shape(sid, door, {"kind": "poly", "points": [[r6(y - oy), r6(zz - oz)] for zz, y in points], "closed": True}, role, z, tone, region=region, solid={"kind": "extruded", "sweep": "v", "z0": r6(face - 0.0001), "z1": r6(face)}))


def stroke(target, sid, bone, geom, role="texture", z=7.0, tone=0.35, **extra):
    """〰️ An open stroke of wear or detail."""
    target.append(shape(sid, bone, geom, role, z, tone, filled=False, **extra))


def common_casing(s, plate_extra):
    """🏛️ Foundation, base plate, U shell, front frame with its openings, shelves, sockets, distribution board and cap as the scales 1:50 and 1:100 share them by construction."""
    s.box("foundation", "footing", FOUND, "concrete", 0.72, "foundation", z=1.0, hatch="concrete-stipple")
    s.box("base-plate", "pillar", (-CX, CX, 0.0, U_PLATE, -PLATE_Z, PLATE_Z), "stainless", 0.6, "casing-steel", z=2.0, **plate_extra)
    s.body.append({"id": "shell", "kind": "extrude", "bone": "pillar", "material": "stainless", "role": "body", "tone": 0.7, "profile": shell_profile(), "plane": "yz", "from": U_PLATE, "to": U_TOP})
    s.th("shell", "casing-steel")
    s.body.append({"id": "front-frame", "kind": "extrude", "bone": "pillar", "material": "stainless", "role": "body", "tone": 0.7, "profile": [[-CZ, U_PLATE], [CZ, U_PLATE], [CZ, U_TOP], [-CZ, U_TOP]], "holes": frame_holes(), "plane": "zx", "from": -CX, "to": -CX + GAUGE, "sheet": True})
    s.th("front-frame", "casing-steel")
    s.e.append(shape("casing", "pillar", erect("pillar", -CX, CX, U_PLATE, U_TOP), "body", 3.0, 0.7, region="casing-steel", material="stainless"))
    s.f.append(shape("casing", "pillar", frect(-CZ, CZ, U_PLATE, U_TOP), "body", 3.0, 0.7, region="casing-steel", material="stainless"))
    shelf = wbox("shelf", "pillar", (-CX + GAUGE, CX - GAUGE, SHELF_U - 0.001, SHELF_U + 0.001, -CZ + GAUGE, CZ - GAUGE), "stainless", 0.6, sheet=True, repeat={"count": 5, "translation": [PITCH, 0, 0]})
    socket = wbox("socket", "pillar", SOCKET, "polymer", 0.8, role="detail", repeat={"count": 4, "translation": [PITCH, 0, 0]})
    board = wbox("distribution-board", "pillar", BOARD, "polymer", 0.8, role="detail")
    for solid, region in ((shelf, "locker-interior"), (socket, "electrics"), (board, "electrics")):
        s.body.append(solid)
        s.thermal.append({**solid, "id": "th-" + solid["id"], "region": region})
    for k, (u0, u1) in enumerate([SERVICE_OPEN] + LOCKER_OPEN):
        s.f.append(shape(f"opening-{k}", "pillar", frect(-OPEN_Z, OPEN_Z, u0, u1), "detail", 3.5, 0.25, region="locker-interior", material="stainless"))
    s.f.append(shape("distribution-board", "pillar", frect(BOARD[4], BOARD[5], BOARD[2], BOARD[3]), "detail", 3.7, 0.8, region="electrics", material="polymer"))
    for k in range(4):
        s.f.append(shape(f"socket-{k + 1}", "pillar", frect(SOCKET[4], SOCKET[5], SOCKET[2] + PITCH * k, SOCKET[3] + PITCH * k), "detail", 3.7, 0.8, region="electrics", material="polymer"))
    s.body.append({"id": "roof", "kind": "extrude", "bone": "pillar", "material": "stainless", "role": "body", "tone": 0.62, "profile": [list(loc("pillar", *p)) for p in roof_points()], "plane": "xy", "from": -ROOF_Z, "to": ROOF_Z})
    s.th("roof", "casing-steel")
    s.e.append(shape("roof", "pillar", epoly("pillar", roof_points()), "body", 5.0, 0.62, region="casing-steel", material="stainless"))
    s.f.append(shape("roof", "pillar", frect(-ROOF_Z, ROOF_Z, U_TOP, ROOF_FRONT), "body", 8.0, 0.62, region="casing-steel", material="stainless"))
    s.p.append(shape("roof", "pillar", prect(ROOF_X0, ROOF_X1, -ROOF_Z, ROOF_Z), "body", 8.0, 0.62, region="casing-steel", material="stainless"))


def plume_patch(s, bone, b):
    """♨️ The outlet patch of the warm plume at the head of the top locker door."""
    s.thermal.append(wbox("th-locker-plume", bone, b, "stainless", 0.9, role="detail", region="locker-doors", tags=["locker-plume"], texture=True))


def masses_markers(s, bones, radius):
    """⚫️ Mass markers at the centres of the named bones."""
    for bone in bones:
        kg, cu, cv, cz = MASS[bone]
        s.struct.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": door_material(bone)[0] if bone in DOORS else "stainless", "role": "detail", "tone": 0.5, "radii": [radius] * 3, "transform": {"translation": [r6(cu), r6(cv), r6(cz)]}, "member": bone, "part": "mass"})


def scale50():
    """🔍️ 1:50 (feature 7.5 mm): every assembly of the real pillar."""
    s = Scale("50")
    common_casing(s, {})
    for tag, vs in (("a", -1), ("b", 1)):
        s.body.append({"id": f"anchor-rod-{tag}", "kind": "revolve", "bone": "footing", "material": "stainless", "role": "detail", "tone": 0.4, "profile": [[0.6 - ROD_EMBED, 0.0], [0.6 - ROD_EMBED, ROD_R], [0.6 + ROD_TOP, ROD_R], [0.6 + ROD_TOP, 0.0]], "axis": [1, 0, 0], "origin": [0, -NUT_X, vs * NUT_Z], "repeat": HALF_TURN})
        s.body.append({"id": f"anchor-nut-{tag}", "kind": "extrude", "bone": "pillar", "material": "stainless", "role": "detail", "tone": 0.4, "profile": hexagon(-NUT_X, vs * NUT_Z, NUT_AF), "plane": "yz", "from": U_PLATE, "to": NUT_TOP, "repeat": HALF_TURN})
        s.th(f"anchor-nut-{tag}", "casing-steel")
    for k, sx in enumerate((-1, 1)):
        s.e.append(shape(f"anchor-nut-{k}", "pillar", erect("pillar", sx * NUT_X - NUT_AF / 2, sx * NUT_X + NUT_AF / 2, U_PLATE, NUT_TOP), "detail", 4.0, 0.4, region="casing-steel", material="stainless"))
        s.f.append(shape(f"anchor-nut-{k}", "pillar", frect(sx * NUT_Z - NUT_HALF_W, sx * NUT_Z + NUT_HALF_W, U_PLATE, NUT_TOP), "detail", 4.0, 0.4, region="casing-steel", material="stainless"))
    for k, (sx, sz) in enumerate(((1, 1), (1, -1), (-1, 1), (-1, -1))):
        s.p.append(shape(f"anchor-nut-{k}", "pillar", {"kind": "poly", "points": [[r6(-v), w] for v, w in hexagon(-sx * NUT_X, sz * NUT_Z, NUT_AF)], "closed": True}, "detail", 4.0, 0.4, region="casing-steel", material="stainless"))
        s.p.append(shape(f"rod-end-{k}", "pillar", {"kind": "ellipse", "cx": r6(sx * NUT_X), "cy": r6(sz * NUT_Z), "rx": ROD_R, "ry": ROD_R}, "detail", 4.1, 0.55, region="casing-steel", material="stainless", penMm=0.1))
    s.box("display-bezel", "pillar", BEZEL, "stainless", 0.55, "casing-steel", views="ef", z=5.5)
    s.box("display-pane", "pillar", PANE, "polycarbonate", 0.88, "display", role="glazing", views="ef", z=5.8, sheet=True)
    for door in DOORS:
        y0, y1 = DOOR_Y[door]
        mat, tone, region = door_material(door)
        s.door(door, door, (DOOR_X0, DOOR_X1, y0, y1, DOOR_Z0, DOOR_Z1), mat, tone, region)
        s.body.append({"id": f"{door}-hinge", "kind": "revolve", "bone": door, "material": mat, "role": "detail", "tone": 0.45, "profile": [[0.010, 0.0], [0.010, HINGE_R], [r6(y1 - y0 - 0.010), HINGE_R], [r6(y1 - y0 - 0.010), 0.0]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
        s.th(f"{door}-hinge", region)
        barrel = shape(f"{door}-hinge", door, {"kind": "poly", "points": [[0.010, 0.0], [0.010, HINGE_R], [r6(y1 - y0 - 0.010), HINGE_R], [r6(y1 - y0 - 0.010), 0.0]], "closed": True}, "detail", 6.2, 0.45, region=region, material=mat, solid={"kind": "revolved", "axisBone": door, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True})
        for target in (s.e, s.f, s.p):
            target.append(dict(barrel))
        yc = (y0 + y1) / 2
        if door == REPLACED:
            s.door(f"{door}-hasp", door, (DOOR_X1, DOOR_X1 + 0.012, yc - 0.025, yc + 0.025, -0.155, -0.120), "steel-galv", 0.3, region, role="detail", z=6.5)
        else:
            s.door(f"{door}-lock", door, (DOOR_X1, DOOR_X1 + 0.008, yc - LOCK, yc + LOCK, LOCK_Z - LOCK, LOCK_Z + LOCK), "stainless", 0.35, region, role="detail", z=6.5)
    plume_patch(s, "locker-door-4", (DOOR_X1, DOOR_X1 + 0.002, LOCKERS[3][1] - 0.020, LOCKERS[3][1], -0.150, 0.150))
    wear50(s)
    s.struct += [
        {"id": "member-footing", "of": "foundation", "member": "footing", "part": "member"},
        {"id": "joint-anchors-a", "of": "anchor-rod-a", "member": "pillar", "part": "joint"},
        {"id": "joint-anchors-b", "of": "anchor-rod-b", "member": "pillar", "part": "joint"},
        {"id": "joint-nuts-a", "of": "anchor-nut-a", "member": "pillar", "part": "joint"},
        {"id": "joint-nuts-b", "of": "anchor-nut-b", "member": "pillar", "part": "joint"},
        {"id": "joint-base-plate", "of": "base-plate", "member": "pillar", "part": "joint"},
        {"id": "member-pillar", "of": "shell", "member": "pillar", "part": "member"},
        {"id": "member-front-frame", "of": "front-frame", "member": "pillar", "part": "member"},
    ]
    for door in DOORS:
        s.struct.append({"id": f"member-{door}", "of": door, "member": door, "part": "member"})
        s.struct.append({"id": f"joint-{door}-hinge", "of": f"{door}-hinge", "member": door, "part": "joint"})
    masses_markers(s, ["pillar"] + DOORS, 0.012)
    return s


def wear50(s):
    """🩹️ The traces of use of 1:50 as strokes: scratches, handlebar scuffs, pedal marks, sticker residue, a tag, dirt runs, moss, the faded display."""
    side = [
        ("handlebar-scuff-1", [(-0.10, 1.020), (-0.02, 1.027), (0.06, 1.022)]),
        ("handlebar-scuff-2", [(-0.04, 0.990), (0.04, 0.984), (0.10, 0.988)]),
        ("pedal-scratch-1", [(-0.08, 0.270), (-0.03, 0.262), (0.00, 0.266)]),
        ("pedal-scratch-2", [(0.03, 0.300), (0.07, 0.276)]),
        ("scratch-1", [(-0.06, 0.620), (-0.01, 0.662)]),
        ("scratch-2", [(0.02, 0.760), (0.09, 0.742)]),
        ("dirt-run-1", [(-0.110, 1.518), (-0.112, 1.440)]),
        ("dirt-run-2", [(0.050, 1.518), (0.048, 1.470)]),
        ("moss-foot", [(-0.128, 0.045), (-0.110, 0.070), (-0.090, 0.050), (-0.070, 0.066), (-0.050, 0.040)]),
    ]
    for sid, points in side:
        stroke(s.e, sid, "pillar", epoly("pillar", points, closed=False), region="casing-steel")
    s.e.append(shape("sticker-residue", "pillar", epoly("pillar", [(-0.090, 1.150), (-0.012, 1.156), (-0.016, 1.248), (-0.060, 1.240), (-0.094, 1.252)]), "texture", 7.0, 0.5, filled=False, region="casing-steel"))
    stroke(s.e, "roof-fold", "pillar", epoly("pillar", [(ROOF_X1, U_TOP + 0.020), (ROOF_X0, U_TOP + 0.020)], closed=False), role="detail", z=5.2, tone=0.4, region="casing-steel")
    for k, door in enumerate(DOORS[1:]):
        y0, y1 = DOOR_Y[door]
        yc = (y0 + y1) / 2
        region = door_material(door)[2]
        on_door(s.f, f"{door}-number-plate", door, [(0.090, y1 - 0.050), (0.140, y1 - 0.050), (0.140, y1 - 0.020), (0.090, y1 - 0.020)], role="detail", z=6.6, tone=0.9, region=region)
        if door != REPLACED:
            on_door(s.f, f"{door}-key-wear", door, [(-0.166, yc - 0.030), (-0.140, yc - 0.042), (-0.112, yc - 0.026), (-0.106, yc + 0.012), (-0.122, yc + 0.040), (-0.150, yc + 0.034), (-0.166, yc + 0.014)], z=6.4, tone=0.88, region=region)
    on_door(s.f, "pry-mark", "locker-door-2", [(-0.168, 0.690), (-0.148, 0.694), (-0.144, 0.722), (-0.168, 0.728)], tone=0.4, region="locker-doors")
    on_door(s.f, "sticker-residue", "locker-door-1", [(0.020, 0.380), (0.086, 0.384), (0.082, 0.440), (0.050, 0.432), (0.016, 0.446)], tone=0.88, region="locker-doors")
    on_door(s.f, "marker-tag", "service-door", ribbon([(-0.100, 0.120), (-0.070, 0.220), (-0.040, 0.130), (-0.010, 0.230), (0.030, 0.140), (0.070, 0.200)], 0.016), tone=0.2, region="casing-steel")
    on_door(s.f, "kick-dent", "service-door", ribbon([(-0.060, 0.060), (-0.020, 0.082), (0.030, 0.078), (0.060, 0.056)], 0.016), region="casing-steel")
    on_door(s.f, "tyre-scuff", "service-door", ribbon([(-0.150, 0.270), (-0.050, 0.262), (0.060, 0.272), (0.150, 0.266)], 0.016), tone=0.25, region="casing-steel")
    s.f.append(shape("reader-field", "pillar", frect(0.062, 0.098, 1.385, 1.445), "detail", 5.9, 0.4, filled=False, region="casing-steel"))
    for k, y in enumerate((1.392, 1.415, 1.438)):
        stroke(s.f, f"display-row-{k}", "pillar", fpoly([(-0.078, y), (-0.078 + (0.10, 0.06, 0.085)[k], y)]), role="detail", z=5.9, tone=0.7, region="display")
    stroke(s.f, "display-haze", "pillar", fpoly([(-0.088, 1.462), (-0.050, 1.440), (-0.020, 1.452), (0.010, 1.428), (0.048, 1.440)]), z=5.9, tone=0.6, region="display")
    stroke(s.f, "dirt-run-front", "pillar", fpoly([(0.172, 1.518), (0.171, 1.400)]), z=5.0, region="casing-steel")
    stroke(s.p, "roof-ridge-dirt", "pillar", {"kind": "poly", "points": [[-0.135, -0.180], [-0.132, -0.050], [-0.136, 0.060], [-0.133, 0.180]], "closed": False}, z=8.5, region="casing-steel")
    for k, (x, z) in enumerate(((0.05, -0.09), (-0.03, 0.11), (0.10, 0.04))):
        s.p.append(shape(f"bird-dropping-{k}", "pillar", {"kind": "ellipse", "cx": x, "cy": z, "rx": 0.012, "ry": 0.009}, "texture", 8.5, 0.9, filled=False, region="casing-steel"))
    stroke(s.p, "lichen", "pillar", {"kind": "poly", "points": [[-0.10, -0.15], [-0.07, -0.13], [-0.09, -0.10], [-0.06, -0.09]], "closed": False}, z=8.5, tone=0.5, region="casing-steel")


def scale100():
    """🔍️ 1:100 (feature 15 mm): the same construction without hinges, locks, bezel and anchor rods; nuts as 20 mm blocks."""
    s = Scale("100")
    common_casing(s, {"sheet": True})
    s.box("display-bezel", "pillar", (BEZEL[0], 0.145, BEZEL[2], BEZEL[3], BEZEL[4], BEZEL[5]), "stainless", 0.55, "casing-steel", views="ef", z=5.5, shape_region=["casing-steel", "display"])
    s.box("display-pane", "pillar", (0.145, 0.148, PANE[2], PANE[3], PANE[4], PANE[5]), "polycarbonate", 0.88, "display", role="glazing", views="f", z=5.8, sheet=True)
    for door in DOORS:
        y0, y1 = DOOR_Y[door]
        mat, tone, region = door_material(door)
        s.door(door, door, (DOOR_X0, DOOR_X1, y0, y1, DOOR_Z0, DOOR_Z1), mat, tone, region)
    plume_patch(s, "locker-door-4", (DOOR_X1, DOOR_X1 + 0.002, LOCKERS[3][1] - 0.030, LOCKERS[3][1], -0.150, 0.150))
    stroke(s.e, "handlebar-scuff", "pillar", epoly("pillar", [(-0.10, 1.020), (0.06, 1.024)], closed=False), region="casing-steel")
    stroke(s.e, "pedal-scratch", "pillar", epoly("pillar", [(-0.08, 0.270), (0.00, 0.264)], closed=False), region="casing-steel")
    stroke(s.e, "dirt-run", "pillar", epoly("pillar", [(-0.110, 1.518), (-0.112, 1.440)], closed=False), region="casing-steel")
    on_door(s.f, "marker-tag", "service-door", ribbon([(-0.100, 0.120), (-0.060, 0.220), (-0.020, 0.130), (0.030, 0.220), (0.070, 0.150)], 0.010), tone=0.2, region="casing-steel")
    on_door(s.f, "tyre-scuff", "service-door", ribbon([(-0.150, 0.270), (0.150, 0.266)], 0.012), tone=0.25, region="casing-steel")
    stroke(s.f, "display-row", "pillar", fpoly([(-0.078, 1.415), (0.030, 1.415)]), role="detail", z=5.9, tone=0.6, region="display")
    s.struct += [
        wbox("member-footing", "footing", FOUND, "concrete", 0.72, member="footing", part="member"),
        {"id": "joint-base-plate", "of": "base-plate", "member": "pillar", "part": "joint"},
        {**tube("member-pillar", -CX, CX, U_PLATE, U_TOP, 0.7), "member": "pillar", "part": "member"},
    ]
    for door in DOORS:
        s.struct.append({"id": f"member-{door}", "of": door, "member": door, "part": "member"})
    masses_markers(s, ["pillar"] + DOORS, 0.016)
    return s


def scale200():
    """🔍️ 1:200 (feature 30 mm): foundation, the casing as one closed tube, a flat cap, five door leaves of 30 mm and the display head as a panel."""
    s = Scale("200")
    front = DOOR_X0 + 0.030
    s.box("foundation", "footing", FOUND, "concrete", 0.72, "foundation", z=1.0)
    s.body.append(tube("casing", -CX, CX, 0.0, U_TOP, 0.7))
    s.th("casing", "casing-steel")
    s.e.append(shape("casing", "pillar", erect("pillar", -CX, CX, 0.0, U_TOP), "body", 3.0, 0.7, region="casing-steel", material="stainless"))
    s.f.append(shape("casing", "pillar", frect(-CZ, CZ, 0.0, U_TOP), "body", 3.0, 0.7, region="casing-steel", material="stainless"))
    s.box("roof", "pillar", (ROOF_X0, ROOF_X1, U_TOP, 1.560, -ROOF_Z, ROOF_Z), "stainless", 0.62, "casing-steel", z=8.0)
    s.box("display", "pillar", (DOOR_X0, front, 1.305, U_TOP, DOOR_Z0, DOOR_Z1), "polycarbonate", 0.85, "display", views="ef", z=5.5, shape_region=["display", "casing-steel"])
    for door in DOORS:
        y0, y1 = DOOR_Y[door]
        mat, tone, region = door_material(door)
        s.door(door, door, (DOOR_X0, front, y0, y1, DOOR_Z0, DOOR_Z1), mat, tone, region)
    s.thermal.append(wbox("th-locker-interior", "pillar", (-0.100, 0.100, 0.400, 1.240, -0.140, 0.140), "stainless", 0.6, region="locker-interior"))
    s.thermal.append(wbox("th-electrics", "pillar", (-0.128, -0.038, 0.070, 0.290, -0.110, 0.110), "polymer", 0.8, region="electrics"))
    plume_patch(s, "locker-door-4", (front, front + 0.002, LOCKERS[3][1] - 0.060, LOCKERS[3][1], -0.150, 0.150))
    s.struct += [
        {"id": "member-footing", "of": "foundation", "member": "footing", "part": "member"},
        {"id": "member-pillar", "of": "casing", "member": "pillar", "part": "member"},
        {"id": "joint-roof", "of": "roof", "member": "pillar", "part": "joint"},
    ]
    for door in DOORS:
        s.struct.append({"id": f"member-{door}", "of": door, "member": door, "part": "member"})
    masses_markers(s, ["pillar"], 0.03)
    return s


def scale500():
    """🔍️ 1:500 (feature 75 mm): the foundation and the pillar as one tube taking the doors in, closed by a 75 mm head."""
    s = Scale("500")
    front = 0.160
    merged = ["casing-steel", "locker-doors", "door-galvanised", "display"]
    s.box("foundation", "footing", FOUND, "concrete", 0.72, "foundation", z=1.0)
    s.body.append(tube("casing", -CX, front, 0.0, 1.485, 0.7))
    s.th("casing", "casing-steel")
    s.box("head", "pillar", (-CX, front, 1.485, 1.560, -CZ, CZ), "stainless", 0.62, "casing-steel", views="", z=3.0)
    s.e.append(shape("pillar", "pillar", erect("pillar", -CX, front, 0.0, 1.560), "body", 3.0, 0.7, region=merged, material="stainless"))
    s.f.append(shape("pillar", "pillar", frect(-CZ, CZ, 0.0, 1.560), "body", 3.0, 0.7, region=merged, material="stainless"))
    s.p.append(shape("pillar", "pillar", prect(-CX, front, -CZ, CZ), "body", 3.0, 0.7, region=merged, material="stainless"))
    for sid, region, mat, y0, y1, z0, z1 in (
        ("th-doors-lower", "locker-doors", "stainless", LOCKERS[0][0], LOCKERS[1][1], DOOR_Z0, DOOR_Z1),
        ("th-door-replaced", "door-galvanised", "steel-galv", LOCKERS[2][0], LOCKERS[2][1], DOOR_Z0, DOOR_Z1),
        ("th-door-upper", "locker-doors", "stainless", LOCKERS[3][0], LOCKERS[3][1], DOOR_Z0, DOOR_Z1),
        ("th-display", "display", "polycarbonate", 1.345, 1.475, -0.110, 0.110),
    ):
        s.thermal.append(wbox(sid, "pillar", (front, front + GAUGE, y0, y1, z0, z1), mat, 0.75, region=region, sheet=True))
    s.thermal.append(wbox("th-locker-interior", "pillar", (-0.090, 0.110, 0.420, 1.260, -0.140, 0.140), "stainless", 0.6, region="locker-interior"))
    s.thermal.append(wbox("th-electrics", "pillar", (-0.120, -0.020, 0.080, 0.290, -0.110, 0.110), "polymer", 0.8, region="electrics"))
    plume_patch(s, "pillar", (front + GAUGE, front + 2 * GAUGE, LOCKERS[3][1] - 0.150, LOCKERS[3][1], -0.150, 0.150))
    s.struct += [
        {"id": "member-footing", "of": "foundation", "member": "footing", "part": "member"},
        {"id": "member-pillar", "of": "casing", "member": "pillar", "members": DOORS, "part": "member"},
        {"id": "joint-head", "of": "head", "member": "pillar", "part": "joint"},
    ]
    masses_markers(s, ["pillar"], 0.0375)
    return s


def sheet_kg(area, rho=RHO_SS):
    """⚖️ Mass of 2 mm sheet of a developed area."""
    return area * GAUGE * rho


def mass_table():
    """⚖️ Part masses from developed sheet area x gauge x density and catalogue-typical components: (kg, height of centre, x of centre, z of centre) per part and bone."""
    h = U_TOP - U_PLATE
    mid = (U_TOP + U_PLATE) / 2
    openings = 2 * OPEN_Z * ((SERVICE_OPEN[1] - SERVICE_OPEN[0]) + sum(b - a for a, b in LOCKER_OPEN))
    roof_area = math.hypot(ROOF_X1 - ROOF_X0, ROOF_FRONT - ROOF_BACK) * 2 * ROOF_Z + 2 * ROOF_Z * ((ROOF_FRONT - U_TOP) + (ROOF_BACK - U_TOP)) + (ROOF_X1 - ROOF_X0) * ((ROOF_FRONT - U_TOP) + (ROOF_BACK - U_TOP))
    pillar = [
        ("shell", sheet_kg((2 * (2 * CX - GAUGE) + 2 * CZ) * h), mid, 0.0),
        ("front-frame", sheet_kg(2 * CZ * h - openings), mid, CX),
        ("shelves", 5 * sheet_kg((2 * CX - 2 * GAUGE) * (2 * CZ - 2 * GAUGE)), SHELF_U + 2 * PITCH, 0.0),
        ("roof", sheet_kg(roof_area), 1.545, 0.01),
        ("base-plate", 2 * CX * 2 * PLATE_Z * U_PLATE * RHO_SS, U_PLATE / 2, 0.0),
        ("nuts", 4 * 0.02, 0.017, 0.0),
        ("display-unit", 1.2, 1.415, 0.10),
        ("sockets", 4 * 0.25, 0.46 + 1.5 * PITCH, -0.105),
        ("distribution-board", 2.5, 0.18, -0.083),
        ("wiring", 1.8, 0.70, -0.10),
    ]
    out = {"parts": {"pillar": pillar}}
    kg = sum(p[1] for p in pillar)
    out["pillar"] = (round(kg, 3), round(sum(p[1] * p[2] for p in pillar) / kg, 4), round(-sum(p[1] * p[3] for p in pillar) / kg, 4), 0.0)
    for door in DOORS:
        y0, y1 = DOOR_Y[door]
        hh, ww = y1 - y0, DOOR_Z1 - DOOR_Z0
        tray = (hh * ww + 2 * (hh + ww) * 0.016)
        m = sheet_kg(tray, RHO_GALV if door == REPLACED else RHO_SS) + (0.25 if door == REPLACED else 0.12)
        out[door] = (round(m, 3), round(hh / 2, 4), 0.0, round((DOOR_Z0 + DOOR_Z1) / 2 - HINGE_Z, 4))
    return out


MASS = mass_table()
AREAS = {"casing-steel": 2.2, "locker-doors": 0.3, "door-galvanised": 0.1, "display": 0.015, "foundation": 1.92, "locker-interior": 0.92, "electrics": 0.285}

REF = {
    "en-61439-7": "EN IEC 61439-7:2020 Low-voltage switchgear and controlgear assemblies - Part 7: Assemblies for specific applications such as marinas, camping sites, market squares, electric vehicle charging stations (outdoor assemblies operated by ordinary persons: at least IP 44, mechanical impact IK 10 for publicly accessible assemblies).",
    "din-vde-0100-410": "DIN VDE 0100-410:2018 (IEC 60364-4-41) Protection against electric shock: additional protection by a residual current device of at most 30 mA for socket outlets up to 32 A used by ordinary persons and outdoors; one 16 A final circuit at 230 V carries 3.68 kW.",
    "din-49440": "DIN 49440-1:2006 and DIN VDE 0620-1 Two-pole socket outlets with earthing contact, 16 A 250 V AC (Schuko); surface-mounted splash-proof type with hinged lid, about 80 x 80 x 45 mm.",
    "en-60529": "EN 60529:1991+A2:2013 Degrees of protection provided by enclosures (IP code); IP 44: protected against solid objects of 1 mm and against splashing water.",
    "en-62262": "EN 62262:2002 Degrees of protection provided by enclosures for electrical equipment against external mechanical impacts (IK code; IK 10 = 20 J).",
    "en-10088-2": "EN 10088-2:2014 Stainless steels - Technical delivery conditions for sheet/plate and strip of corrosion resisting steels for general purposes (1.4301 / X5CrNi18-10, cold rolled: Rp0.2 at least 230 MPa, density 7900 kg/m3, modulus of elasticity 200 GPa, thermal conductivity 15 W/mK, specific heat 500 J/kgK).",
    "en-10346": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275: zinc coat 275 g/m2, tensile strength 270 to 500 MPa).",
    "iso-4032": "ISO 4032:2012 Hexagon regular nuts, style 1 (M12: width across flats 18 mm, height 10.8 mm); ISO 7089 plain washers (M12: 24 x 2.5 mm).",
    "en-1992-4": "EN 1992-4:2018 Eurocode 2 - Design of fastenings for use in concrete (bonded anchors M12 with 110 mm embedment in C25/30; edge distances and group effects of a four-anchor base plate).",
    "en-1991-1-4": "EN 1991-1-4:2005 + NA Germany: wind actions (peak velocity pressure about 0.5 kN/m2 up to 2 m in a sheltered park, terrain category III to IV; force coefficient of a sharp-edged rectangular prism about 2.0).",
    "en-1991-1-1": "EN 1991-1-1:2002 Densities, self-weight, imposed loads (concentrated loads of persons and objects on street furniture, used here as the basis of the leaning bicycle and of the locker contents).",
    "din-18040-3": "DIN 18040-3:2014 Construction of accessible buildings - Design principles - Part 3: Public circulation areas and open spaces (operating elements reachable between 0.85 and 1.05 m; the second and third locker lie in that band).",
    "en-15194": "EN 15194:2017 Cycles - Electrically power assisted cycles - EPAC bicycles (36 V and 48 V systems; battery chargers of 2 to 4 A, about 90 to 190 W of mains input).",
    "iso-10456-2007": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (concrete 2400 kg/m3, 1.65 W/mK, 1000 J/kgK; stainless steel 7900 kg/m3, 17 W/mK; polycarbonate 1200 kg/m3, 0.20 W/mK).",
    "incropera-2018": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity of cleaned and of lightly oxidised stainless steel 0.17 to 0.35, of weathered galvanised sheet 0.28 to 0.5, of plastics about 0.9; solar absorptance of dull stainless steel about 0.5).",
    "charging-pillar-catalogue-typical": "Catalogue-typical data of German municipal e-bike charging pillars with lockers of the 2010s (no brand): brushed stainless steel 1.4301 of 2 mm, four lockers stacked above a service compartment, each about 0.30 x 0.20 x 0.25 m with one socket outlet 230 V and a cylinder lock, a display head under a monopitch cap, column 1.5 to 1.7 m high, 0.30 to 0.40 m wide and 0.25 to 0.35 m deep, 55 to 90 kg, supply 230 V 16 A behind a 30 mA residual current device, dowelled to a concrete foundation with four M12 anchors, IP 44.",
}


def build():
    """🏗️ Assembles the asset document."""
    scales = {"50": scale50(), "100": scale100(), "200": scale200(), "500": scale500()}
    b, h = 2 * CZ, 2 * CX
    a_tube = b * h - (b - 2 * GAUGE) * (h - 2 * GAUGE)
    i_tube = (b * h ** 3 - (b - 2 * GAUGE) * (h - 2 * GAUGE) ** 3) / 12
    fb, fh = FOUND[5] - FOUND[4], FOUND[1] - FOUND[0]

    def door_bone(door, title):
        y0, y1 = DOOR_Y[door]
        kg, cu, cv, _ = MASS[door]
        return {"id": door, "parent": "pillar", "title": title, "x": r6(y0), "y": -HINGE_X, "z": HINGE_Z, "angleDeg": 0, "lengthM": r6(y1 - y0), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": 120}, "mass": {"kg": kg, "comX": cu, "comY": cv, "distribution": "point", "source": "authored-estimate", "reference": "charging-pillar-catalogue-typical"}}

    rig = {"kind": "mechanical", "root": "footing", "bones": [
        {"id": "footing", "parent": None, "title": T("Concrete foundation block (stays in the ground)", "Betonfundament (bleibt im Boden)"), "x": 0, "y": FOUND[2], "angleDeg": 90, "lengthM": 0.60, "joint": {"type": "fixed"}, "section": {"areaM2": r6(fb * fh), "secondMomentM4": r6(fb * fh ** 3 / 12), "extremeFibreM": r6(fh / 2), "material": "concrete", "title": T("Concrete block 500 x 600 mm", "Betonblock 500 x 600 mm")}},
        {"id": "pillar", "parent": "footing", "title": T("Stainless steel casing with base plate, shelves, cap, display head and the electrical fit-out", "Edelstahlgehäuse mit Fußplatte, Fachböden, Haube, Displaykopf und elektrischer Ausstattung"), "x": 0.60, "y": 0, "angleDeg": 0, "lengthM": ROOF_FRONT, "joint": {"type": "fixed"}, "mass": {"kg": MASS["pillar"][0], "comX": MASS["pillar"][1], "comY": MASS["pillar"][2], "distribution": "point", "source": "authored-estimate", "reference": "charging-pillar-catalogue-typical"}, "section": {"areaM2": r6(a_tube), "secondMomentM4": round(i_tube, 9), "extremeFibreM": CX, "material": "stainless", "title": T("Folded sheet tube 260 x 360 x 2 mm", "Gekantetes Blechrohr 260 x 360 x 2 mm")}},
        door_bone("service-door", T("Service door of the supply compartment, hinged on the left", "Wartungstür des Anschlussraums, links angeschlagen")),
        door_bone("locker-door-1", T("Door of locker 1 (lowest)", "Tür von Fach 1 (unten)")),
        door_bone("locker-door-2", T("Door of locker 2", "Tür von Fach 2")),
        door_bone("locker-door-3", T("Door of locker 3, a galvanised replacement with hasp and padlock", "Tür von Fach 3, verzinkter Ersatz mit Überfalle und Vorhängeschloss")),
        door_bone("locker-door-4", T("Door of locker 4 (top)", "Tür von Fach 4 (oben)")),
    ]}
    total = round(sum(MASS[bn][0] for bn in ["pillar"] + DOORS), 2)
    anchors = [
        {"id": "foundation-soil", "bone": "footing", "x": 0.60, "y": 0, "kind": "support", "title": T("Foundation block held by the soil, equivalent fixity at ground level", "Fundamentblock im Boden gehalten, gleichwertige Einspannung in Geländehöhe"), "support": "fixed", "footprintLengthM": 0.5, "footprintWidthM": 0.6},
    ] + [
        {"id": f"locker-floor-{k + 1}", "bone": "pillar", "x": r6(SHELF_U + 0.001 + PITCH * k), "y": 0, "kind": "load", "title": T(f"Floor of locker {k + 1}: battery and charger", f"Boden von Fach {k + 1}: Akku und Ladegerät")} for k in range(4)
    ] + [
        {"id": "bike-lean", "bone": "pillar", "x": 0.95, "y": 0, "z": -CZ, "kind": "load", "title": T("Handlebar of a pedelec leaning against the right side", "Lenker eines an die rechte Seite gelehnten Pedelecs")},
        {"id": "service-hand", "bone": "service-door", "x": 0.155, "y": 0, "z": -0.33, "kind": "load", "title": T("Hand of the electrician on the open service door", "Hand des Elektrikers an der offenen Wartungstür")},
        {"id": "locker-plume", "bone": "locker-door-4", "x": r6(LOCKERS[3][1] - LOCKERS[3][0]), "y": r6(-(DOOR_X1 - HINGE_X)), "z": -0.17, "kind": "emitter", "title": T("Warm air leaving the door faces at the head of the top locker", "Warme Luft, die an den Türflächen aufsteigt, am Kopf des obersten Fachs")},
    ]
    region_ids = list(AREAS)
    sun = {"casing-steel": 0.35, "locker-doors": 0.45, "door-galvanised": 0.45, "display": 0.45, "foundation": 0.04, "locker-interior": 0.0, "electrics": 0.0}

    def regions(sunlit, open_door=None):
        out = {}
        for rid in region_ids:
            bind = {"exposedFraction": 1.0, "sunlitFraction": sun[rid] if sunlit else 0.0}
            if rid in ("locker-interior", "electrics"):
                bind["exposedFraction"] = 0.0
            if rid == "locker-interior" and open_door == "locker":
                bind["exposedFraction"] = 0.2
            if rid == "electrics" and open_door == "service":
                bind["exposedFraction"] = 0.6
            if rid == "foundation":
                bind["contact"] = {"fraction": 0.84, "tempC": 16}
            out[rid] = bind
        return out

    def pose(pid, title, description, sunlit, supply, charging, bones=None, loads=None, open_door=None):
        return {"id": pid, "title": title, "description": description, "bones": bones or {}, "ground": "authored", "contacts": ["foundation-soil"], "thermal": {"regions": regions(sunlit, open_door), "emitters": {"locker-plume": charging}, "operating": {"supply": supply, "charging": charging}}, "loads": loads or []}

    def locker_load(k):
        return {"id": f"locker-{k}-contents", "kind": "imposed", "title": T(f"Battery and charger in locker {k}", f"Akku und Ladegerät in Fach {k}"), "anchor": f"locker-floor-{k}", "fxN": 0, "fyN": -40, "source": "authored-estimate", "reference": "en-15194"}

    lean = {"id": "leaning-pedelec", "kind": "live", "title": T("Pedelec leaning against the side", "An die Seite gelehntes Pedelec"), "anchor": "bike-lean", "fxN": 0, "fyN": 0, "fzN": 60, "source": "authored-estimate", "reference": "en-1991-1-1"}
    poses = [
        pose("in-service", T("In service, summer afternoon", "Im Betrieb, Sommernachmittag"), T("Standing beside the bicycle stands of a city park on its foundation block, supply on, all doors closed and no charger plugged in: only the controller and the faded display draw power while the low sun heats the brushed steel.", "Steht neben den Fahrradbügeln eines Stadtparks auf dem Fundamentblock, Versorgung ein, alle Türen geschlossen und kein Ladegerät eingesteckt: nur Steuerung und das verblasste Display nehmen Leistung auf, während die tiefe Sonne den geschliffenen Stahl erwärmt."), True, 1, 0),
        pose("maintenance", T("Maintenance, service door open", "Wartung, Wartungstür offen"), T("The electrician of the municipal depot has switched the supply off at the feeder, unlocked the service door and swung it open by 105 degrees to test the residual current device and the four circuit breakers; one hand rests on the door.", "Der Elektriker des Bauhofs hat die Versorgung am Abgang abgeschaltet, die Wartungstür aufgeschlossen und um 105 Grad geöffnet, um den Fehlerstromschutzschalter und die vier Leitungsschutzschalter zu prüfen; eine Hand liegt auf der Tür."), True, 0, 0, bones={"service-door": {"twistDeg": 105}}, loads=[{"id": "resting-hand", "kind": "occupant", "title": T("Hand resting on the open door", "Aufgelegte Hand auf der offenen Tür"), "anchor": "service-hand", "fxN": 0, "fyN": -50, "source": "authored-estimate", "reference": "en-1991-1-1"}], open_door="service"),
        pose("in-use", T("In use, locker 2 open", "In Benutzung, Fach 2 offen"), T("A cyclist has opened locker 2 by 110 degrees, put the 3.2 kg battery with its charger on the floor of the locker and plugs the charger into the socket outlet; the pedelec leans against the right side of the pillar.", "Eine Radfahrerin hat Fach 2 um 110 Grad geöffnet, den Akku von 3,2 kg mit dem Ladegerät auf den Fachboden gelegt und steckt das Ladegerät in die Steckdose; das Pedelec lehnt an der rechten Seite der Säule."), True, 1, 0, bones={"locker-door-2": {"twistDeg": 110}}, loads=[locker_load(2), lean], open_door="locker"),
        pose("charging", T("Charging, four lockers occupied", "Laden, vier Fächer belegt"), T("All four doors are locked and four chargers run at about 110 W each: their losses of about 60 W warm the door faces from inside and a weak plume rises along the front while the cyclists sit in the beer garden.", "Alle vier Türen sind abgeschlossen und vier Ladegeräte laufen mit je etwa 110 W: ihre Verluste von etwa 60 W erwärmen die Türflächen von innen, an der Front steigt eine schwache Wärmefahne auf, während die Radfahrenden im Biergarten sitzen."), True, 1, 1, loads=[locker_load(k) for k in (1, 2, 3, 4)]),
        pose("night-standby", T("Night, standby", "Nacht, Bereitschaft"), T("After dark with empty lockers: the display glows weakly and the steel radiates the heat of the day to the sky.", "Nach Einbruch der Dunkelheit mit leeren Fächern: das Display leuchtet schwach und der Stahl strahlt die Wärme des Tages an den Himmel ab."), False, 1, 0),
    ]
    clips = [
        {"id": "maintenance", "title": T("Opening the service door for the yearly test", "Öffnen der Wartungstür für die Jahresprüfung"), "description": T("The supply is switched off, then the electrician unlocks the service door and swings it open by 105 degrees.", "Die Versorgung wird abgeschaltet, dann schließt der Elektriker die Wartungstür auf und öffnet sie um 105 Grad."), "durationS": 6, "fps": 12, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 2, "pose": "in-service", "ease": "smooth"}, {"t": 6, "pose": "maintenance", "ease": "smooth"}],
         "contacts": [{"anchor": "foundation-soil", "fromS": 0, "toS": 6}],
         "phases": [{"id": "isolate", "fromS": 0, "toS": 2, "title": T("Supply switched off, lock opened", "Versorgung abgeschaltet, Schloss geöffnet")}, {"id": "open", "fromS": 2, "toS": 6, "title": T("Service door swings open", "Wartungstür schwenkt auf")}],
         "events": [{"t": 1, "kind": "shutdown", "title": T("Supply off", "Versorgung aus"), "target": "supply"}, {"t": 2, "kind": "motion", "title": T("Service door opens", "Wartungstür öffnet"), "target": "service-door"}],
         "tracks": [{"target": "operating:supply", "ease": "step", "keys": [{"t": 0, "v": 1}, {"t": 1, "v": 0}]}]},
        {"id": "charging", "title": T("Plugging in and charging", "Einstecken und Laden"), "description": T("Locker 2 is opened, battery and charger are put in and plugged in, the door is closed and locked; over the next minutes the charger losses warm the doors and a weak plume forms.", "Fach 2 wird geöffnet, Akku und Ladegerät werden eingelegt und eingesteckt, die Tür wird geschlossen und abgeschlossen; in den folgenden Minuten erwärmen die Ladeverluste die Türen und es bildet sich eine schwache Wärmefahne."), "durationS": 240, "fps": 2, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 4, "pose": "in-use", "ease": "smooth"}, {"t": 16, "pose": "in-use", "ease": "smooth"}, {"t": 20, "pose": "charging", "ease": "smooth"}, {"t": 240, "pose": "charging", "ease": "smooth"}],
         "contacts": [{"anchor": "foundation-soil", "fromS": 0, "toS": 240}],
         "phases": [{"id": "open", "fromS": 0, "toS": 4, "title": T("Locker opened", "Fach geöffnet")}, {"id": "plug-in", "fromS": 4, "toS": 16, "title": T("Battery put in and plugged in", "Akku eingelegt und eingesteckt")}, {"id": "close", "fromS": 16, "toS": 20, "title": T("Door closed and locked", "Tür geschlossen und abgeschlossen")}, {"id": "charge", "fromS": 20, "toS": 240, "title": T("Charging, doors warming up", "Laden, Türen erwärmen sich")}],
         "events": [{"t": 0, "kind": "motion", "title": T("Locker door opens", "Fachtür öffnet"), "target": "locker-door-2"}, {"t": 8, "kind": "load-on", "title": T("Battery and charger on the locker floor", "Akku und Ladegerät auf dem Fachboden"), "target": "locker-floor-2"}, {"t": 20, "kind": "operating", "title": T("Chargers draw power", "Ladegeräte nehmen Leistung auf"), "target": "charging"}, {"t": 60, "kind": "thermal", "title": T("Door faces start to warm up", "Türflächen beginnen sich zu erwärmen")}],
         "tracks": [{"target": "operating:charging", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 20, "v": 0}, {"t": 24, "v": 1}]}, {"target": "emitter:locker-plume", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 120, "v": 1}]}]},
    ]

    def region(rid, title, kind, model, material, length, geom, sky, layer, extra=None):
        lid, ltitle, lkind, lmat, t = layer
        m = next(x for x in MATERIALS if x["id"] == lmat)
        cap = round(m["densityKgM3"] * m["specificHeatJKgK"] * t, 1)
        out = {"id": rid, "title": title, "kind": kind, "model": model, "material": material, "areaM2": AREAS[rid], "characteristicLengthM": length, "geometry": geom, "skyViewFactor": sky,
               "layers": [{"id": lid, "title": ltitle, "kind": lkind, "material": lmat, "thicknessM": t, "resistanceM2KW": r6(t / m["conductivityWmK"]), "heatCapacityJM2K": cap, "source": "literature", "reference": "iso-10456-2007"}],
               "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "incropera-2018"}
        if extra:
            out.update(extra)
        return out

    thermal = {
        "environment": {"airTempC": 24, "meanRadiantTempC": 27, "skyTempC": 10, "groundTempC": 30, "relativeHumidity": 0.5, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 650, "diffuseFraction": 0.25, "pressurePa": 101325},
        "passengers": [],
        "operating": [
            {"id": "supply", "title": T("Supply and controller", "Versorgung und Steuerung"), "levels": [{"v": 0, "title": T("Isolated", "Freigeschaltet")}, {"v": 1, "title": T("On (controller and display, 4 W)", "Ein (Steuerung und Display, 4 W)")}]},
            {"id": "charging", "title": T("Chargers in the lockers", "Ladegeräte in den Fächern"), "levels": [{"v": 0, "title": T("No charger running", "Kein Ladegerät in Betrieb")}, {"v": 0.25, "title": T("One charger (about 110 W input, 15 W of heat)", "Ein Ladegerät (etwa 110 W Aufnahme, 15 W Wärme)")}, {"v": 1, "title": T("Four chargers (about 440 W input, 60 W of heat)", "Vier Ladegeräte (etwa 440 W Aufnahme, 60 W Wärme)")}]},
        ],
        "regions": [
            region("casing-steel", T("Casing, cap, base plate and service door of brushed stainless steel (scratched, soiled)", "Gehäuse, Haube, Fußplatte und Wartungstür aus geschliffenem Edelstahl (zerkratzt, verschmutzt)"), "surface", "passive", "stainless", 1.5, "vertical-plate", 0.5, ("casing-sheet", T("Stainless steel sheet 2 mm", "Edelstahlblech 2 mm"), "metal", "stainless", GAUGE)),
            region("locker-doors", T("Three stainless locker doors with the chargers behind them", "Drei Edelstahl-Fachtüren mit den Ladegeräten dahinter"), "surface", "operating", "stainless", 0.23, "vertical-plate", 0.5, ("door-sheet", T("Stainless steel door tray 2 mm", "Edelstahl-Türwanne 2 mm"), "metal", "stainless", GAUGE), {"operating": {"key": "charging", "heatW": 45}, "ratedPowerW": 3680, "ratedPowerBasis": "electrical-input"}),
            region("door-galvanised", T("Galvanised replacement door of locker 3", "Verzinkte Ersatztür von Fach 3"), "surface", "operating", "steel-galv", 0.23, "vertical-plate", 0.5, ("galvanised-sheet", T("Galvanised steel door tray 2 mm", "Verzinkte Stahl-Türwanne 2 mm"), "metal", "steel-galv", GAUGE), {"operating": {"key": "charging", "heatW": 15}}),
            region("display", T("Display pane, hazed, with the faded liquid-crystal module behind it", "Displayscheibe, eingetrübt, mit dem verblassten Flüssigkristallmodul dahinter"), "glazing", "operating", "polycarbonate", 0.1, "vertical-plate", 0.5, ("pane", T("Polycarbonate 3 mm", "Polycarbonat 3 mm"), "polymer", "polycarbonate", 0.003), {"operating": {"key": "supply", "heatW": 4}}),
            region("foundation", T("Concrete foundation block", "Betonfundamentblock"), "surface", "passive", "concrete", 0.5, "horizontal-plate-up", 0.4, ("concrete", T("Thermally active concrete 100 mm", "Thermisch aktiver Beton 100 mm"), "masonry", "concrete", 0.1)),
            region("locker-interior", T("Locker floors inside the casing", "Fachböden im Gehäuse"), "surface", "passive", "stainless", 0.26, "horizontal-plate-up", 0.0, ("shelf-sheet", T("Stainless steel shelf 2 mm", "Edelstahl-Fachboden 2 mm"), "metal", "stainless", GAUGE), {"hidden": T("Inside the closed casing behind the doors: only an open door shows it.", "Im geschlossenen Gehäuse hinter den Türen: nur eine offene Tür zeigt es.")}),
            region("electrics", T("Socket outlets and distribution enclosure inside the casing", "Steckdosen und Verteilergehäuse im Gehäuse"), "surface", "passive", "polymer", 0.1, "vertical-plate", 0.0, ("enclosure", T("Thermoplastic enclosure 3 mm", "Thermoplastgehäuse 3 mm"), "polymer", "polymer", 0.003), {"hidden": T("Inside the closed casing behind the doors: only an open door shows it.", "Im geschlossenen Gehäuse hinter den Türen: nur eine offene Tür zeigt es.")}),
        ],
        "emitters": [{"id": "locker-plume", "kind": "plume", "title": T("Weak warm plume rising along the locker doors", "Schwache Wärmefahne entlang der Fachtüren"), "anchor": "locker-plume", "directionDeg": 90, "diameterM": 0.3, "region": "locker-doors", "source": "authored-estimate"}],
        "assumptions": [
            T("Reference case: a clear summer afternoon in a German city park, 24 degC air, 650 W/m2 of sun at a low angle on the front and one side; the night pose switches the sun off in the same air. No temperature is authored; surfaces follow their heat balance.", "Referenzfall: ein klarer Sommernachmittag in einem deutschen Stadtpark, Luft 24 degC, 650 W/m2 Sonne unter flachem Winkel auf Front und eine Seite; die Nachtpose schaltet die Sonne bei gleicher Luft ab. Es wird keine Temperatur festgelegt; die Oberflächen folgen ihrer Wärmebilanz."),
            T("Weathering: brushed stainless steel leaves the works with an emissivity of about 0.2 to 0.3 and a solar absorptance of about 0.4; ten years of scratches, hand grease, road dust and sticker residue raise both (0.35 and 0.5, authored estimates after Incropera 2018). The galvanised replacement door has a dull patina (0.45 and 0.68) and the polycarbonate pane has hazed, so the dark module behind it absorbs less directly and the pane itself more (0.55).", "Verwitterung: geschliffener Edelstahl verlässt das Werk mit einem Emissionsgrad von etwa 0,2 bis 0,3 und einem solaren Absorptionsgrad von etwa 0,4; zehn Jahre Kratzer, Handfett, Straßenstaub und Aufkleberreste heben beide an (0,35 und 0,5, Schätzwerte nach Incropera 2018). Die verzinkte Ersatztür hat eine stumpfe Patina (0,45 und 0,68) und die Polycarbonatscheibe ist eingetrübt, sodass das dunkle Modul dahinter weniger direkt und die Scheibe selbst mehr absorbiert (0,55)."),
            T("Power: the nameplate of the pillar is its supply, one 230 V 16 A circuit behind a 30 mA residual current device, 3.68 kW of electrical input shared by the four socket outlets (DIN VDE 0100-410); it is stated once on the locker doors. The heat released is far smaller: controller and display 4 W, and with four pedelec chargers of about 110 W input at 86 percent efficiency about 60 W of losses, split by door area between the three stainless doors (45 W) and the galvanised door (15 W). The chargers and batteries belong to the cyclists and are loads, not parts of the asset.", "Leistung: das Typenschild der Säule nennt ihre Versorgung, einen Stromkreis 230 V 16 A hinter einem Fehlerstromschutzschalter 30 mA, 3,68 kW elektrische Aufnahme für die vier Steckdosen zusammen (DIN VDE 0100-410); sie steht einmal an den Fachtüren. Die abgegebene Wärme ist weit kleiner: Steuerung und Display 4 W, und mit vier Pedelec-Ladegeräten von je etwa 110 W Aufnahme bei 86 Prozent Wirkungsgrad etwa 60 W Verluste, nach Türfläche auf die drei Edelstahltüren (45 W) und die verzinkte Tür (15 W) verteilt. Ladegeräte und Akkus gehören den Radfahrenden und sind Lasten, keine Teile des Objekts."),
            T("Ground: the foundation block exchanges with the soil at 16 degC through 84 percent of its surface; only its top around the base plate sees the sky. Shelves, socket outlets and the distribution enclosure are hidden inside the closed casing and take part only when a door is open.", "Boden: der Fundamentblock tauscht über 84 Prozent seiner Oberfläche mit dem Erdreich bei 16 degC; nur seine Oberseite um die Fußplatte sieht den Himmel. Fachböden, Steckdosen und Verteilergehäuse liegen verdeckt im geschlossenen Gehäuse und nehmen nur bei offener Tür teil."),
        ],
    }
    structure = {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [], "assumptions": [
        T("In service the foundation block of 0.50 x 0.60 x 0.60 m (about 430 kg of concrete C25/30, not part of the asset mass) is held by the soil; its fixity is idealised at ground level (support foundation-soil). The casing is a folded sheet tube 260 x 360 x 2 mm welded to a 10 mm base plate that four bonded M12 anchors with 110 mm embedment clamp to the block (EN 1992-4).", "Im Betrieb wird der Fundamentblock von 0,50 x 0,60 x 0,60 m (etwa 430 kg Beton C25/30, nicht Teil der Objektmasse) vom Boden gehalten; seine Einspannung ist in Geländehöhe idealisiert (Auflager foundation-soil). Das Gehäuse ist ein gekantetes Blechrohr 260 x 360 x 2 mm, verschweißt mit einer Fußplatte von 10 mm, die vier Verbundanker M12 mit 110 mm Verankerungstiefe auf den Block spannen (EN 1992-4)."),
        T("Doors are folded trays of 2 mm sheet on a continuous hinge at their left edge; open, a door is a cantilever from its hinge line and its weight (1.6 to 2.2 kg) and a resting hand of 50 N go through the hinge into the front frame.", "Die Türen sind gekantete Wannen aus 2-mm-Blech an einem durchgehenden Scharnier an ihrer linken Kante; offen ist eine Tür ein Kragarm an ihrer Scharnierlinie, ihr Gewicht (1,6 bis 2,2 kg) und eine aufgelegte Hand von 50 N gehen über das Scharnier in den Frontrahmen."),
        T("Loads: 40 N per occupied locker (a 3.2 kg battery and a 0.8 kg charger, EN 15194) and 60 N sideways from a leaning pedelec at 0.95 m are authored estimates on the basis of EN 1991-1-1. The governing action is wind, about 0.5 kN/m2 x 2.0 x 0.56 m2 = 0.56 kN on the broad face at 0.78 m (EN 1991-1-4), a base moment of 0.44 kNm that the anchor pairs 0.17 m apart take with about 1.3 kN each; it is far below the anchor resistance and is not posed. The enclosure is rated IK 10 (20 J, EN 62262).", "Lasten: 40 N je belegtem Fach (Akku 3,2 kg und Ladegerät 0,8 kg, EN 15194) und 60 N seitlich aus einem angelehnten Pedelec in 0,95 m Höhe sind Schätzungen auf Grundlage von EN 1991-1-1. Maßgebend ist Wind, etwa 0,5 kN/m2 x 2,0 x 0,56 m2 = 0,56 kN auf die Breitseite in 0,78 m Höhe (EN 1991-1-4), ein Fußmoment von 0,44 kNm, das die Ankerpaare im Abstand von 0,17 m mit je etwa 1,3 kN aufnehmen; es liegt weit unter dem Ankerwiderstand und wird nicht als Pose geführt. Das Gehäuse ist für IK 10 ausgelegt (20 J, EN 62262)."),
    ], "clinical": False}
    pens = {"50": {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": 0.18, "ground": 0.5}, "100": {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.13, "ground": 0.35}, "200": {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, "500": {"body": 0.14, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
    hatches = {"50": [{"id": "concrete-stipple", "title": T("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.13}], "100": [{"id": "concrete-stipple", "title": T("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.6, "penMm": 0.1}], "200": [], "500": []}
    ranges = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}
    reps, vols = {}, {}
    for key, s in scales.items():
        if key in ("200", "500"):
            for view in (s.e, s.f, s.p):
                for sh in view:
                    sh.pop("hatch", None)
        reps[key] = {"status": "authored", "denominator": int(key), "validRange": {"minDenominator": ranges[key][0], "maxDenominator": ranges[key][1]}, "pens": pens[key], "hatches": hatches[key], "geometry": {"elevation": s.e, "front": s.f, "plan": s.p}, "decisions": REP_DECISIONS[key]}
        vols[key] = {"status": "authored", "denominator": int(key), "body": s.body, "thermal": s.thermal, "structure": s.struct, "decisions": VOL_DECISIONS[key]}
    new_tags = {"e-bike": T("e-bike", "E-Bike"), "charging-station": T("charging station", "Ladestation"), "locker": T("locker", "Schließfach"), "socket-outlet": T("socket outlet", "Steckdose"), "scratched": T("scratched", "zerkratzt")}
    tag_ids = ["used", "park", "public-space", "cycling", "street-furniture", "electrical", "e-bike", "charging-station", "locker", "socket-outlet", "stainless-steel", "sheet-metal", "door", "display", "concrete-footing", "scratched"]
    asset = {
        "id": SLUG, "category": "objects",
        "title": T("Used E-Bike Charging Pillar", "Gebrauchte E-Bike-Ladesäule"),
        "summary": T("A municipal e-bike charging pillar of the 2010s, 1.58 m high, 0.36 m wide and 0.26 m deep: a casing of 2 mm brushed stainless steel with a service compartment, four stacked lockers with one 230 V socket outlet each, a display head and a monopitch cap, dowelled with four M12 anchors to a concrete foundation of 0.50 x 0.60 x 0.60 m. Ten years have left handlebar scuffs and pedal scratches on the sides, key scratches around the locks, sticker residue, a marker tag, a hazed display that has faded to a few rows and a galvanised replacement door with hasp and padlock on locker 3. Standing in the sun, opened for the yearly electrical test, loaded by a cyclist and charging four batteries.", "Eine kommunale E-Bike-Ladesäule der 2010er-Jahre, 1,58 m hoch, 0,36 m breit und 0,26 m tief: ein Gehäuse aus 2 mm geschliffenem Edelstahl mit Anschlussraum, vier übereinanderliegenden Schließfächern mit je einer Steckdose 230 V, einem Displaykopf und einer Pultdachhaube, mit vier Ankern M12 auf ein Betonfundament von 0,50 x 0,60 x 0,60 m gedübelt. Zehn Jahre haben Lenkerschrammen und Pedalkratzer an den Seiten hinterlassen, Schlüsselkratzer um die Schlösser, Aufkleberreste, ein Filzstift-Tag, ein eingetrübtes, auf wenige Zeilen verblasstes Display und an Fach 3 eine verzinkte Ersatztür mit Überfalle und Vorhängeschloss. In der Sonne stehend, zur jährlichen Elektroprüfung geöffnet, von einer Radfahrerin beladen und beim Laden von vier Akkus."),
        "tags": [{"id": t, "title": TAG_TITLES[t] if t in TAG_TITLES else new_tags[t]} for t in tag_ids],
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion, row 24)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": k, "citation": v} for k, v in REF.items()],
                       "notes": T("Heights: 1.575 m above ground to the front edge of the cap, the foundation block 0.60 m below ground, so the drawn height is 2.175 m. dimensions.massKg is the pillar with its doors and fit-out (what the depot bolts down); the foundation block is ground. Sheet masses are developed area x 2 mm x density, the base plate is volume x density, the electrical fit-out is catalogue-typical. Dimensions are typical of the type and tagged literature where a standard fixes them (sheet, nuts, socket outlets, supply), authored-estimate where they are judged (loads, weathering, charger losses); nothing is measured.", "Höhen: 1,575 m über dem Boden bis zur Vorderkante der Haube, der Fundamentblock 0,60 m unter dem Boden, die gezeichnete Höhe ist daher 2,175 m. dimensions.massKg umfasst die Säule mit Türen und Ausstattung (was der Bauhof aufdübelt); der Fundamentblock gehört zum Boden. Blechmassen sind abgewickelte Fläche x 2 mm x Dichte, die Fußplatte ist Volumen x Dichte, die elektrische Ausstattung ist katalogtypisch. Maße sind typenüblich und als literature markiert, wo eine Norm sie festlegt (Blech, Muttern, Steckdosen, Versorgung), als authored-estimate, wo sie geschätzt sind (Lasten, Verwitterung, Ladeverluste); nichts ist gemessen.")}),
        "dimensions": {"heightM": r6(ROOF_FRONT - FOUND[2]), "widthM": r6(FOUND[1] - FOUND[0]), "depthM": r6(FOUND[5] - FOUND[4]), "massKg": total},
        "materials": MATERIALS, "rig": rig, "anchors": anchors, "representations": reps, "symbols": [], "poses": poses, "clips": clips,
        "thermal": thermal, "structure": structure, "volumes": vols,
        "presentation": {"defaultPose": "in-service", "defaultClip": "maintenance", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


REP_DECISIONS = {
    "50": {
        "silhouette": T("Side elevation 31 x 6 mm above a 12 mm foundation: the concrete block below the ground line, the 10 mm base plate with two of the four anchor nuts, the 260 mm casing, the five door trays standing 18 mm proud of the front with their hinge barrels and lock plates, the display bezel with its pane and the monopitch cap with a 55 mm fascia at the front and 25 mm at the back. Front: the 360 mm face with the service door, four locker doors and the display head under the cap. Plan: foundation, base plate with four hexagon nuts and rod ends, the cap covering casing and doors.", "Seitenansicht 31 x 6 mm über einem Fundament von 12 mm: der Betonblock unter der Geländelinie, die Fußplatte von 10 mm mit zwei der vier Ankermuttern, das Gehäuse von 260 mm, die fünf Türwannen, die 18 mm vor der Front stehen, mit Scharnierrollen und Schlossplatten, die Displayblende mit Scheibe und die Pultdachhaube mit 55 mm Blende vorn und 25 mm hinten. Vorderansicht: die Fläche von 360 mm mit Wartungstür, vier Fachtüren und Displaykopf unter der Haube. Grundriss: Fundament, Fußplatte mit vier Sechskantmuttern und Stangenenden, die Haube über Gehäuse und Türen."),
        "retained": T("Every assembly: foundation, base plate, anchor nuts, casing, the door openings with the distribution enclosure and the four socket outlets behind the doors (shown when a door opens), five doors with hinges, four lock plates and the hasp with padlock of the replacement door, bezel, pane, cap.", "Jede Baugruppe: Fundament, Fußplatte, Ankermuttern, Gehäuse, die Türöffnungen mit Verteilergehäuse und den vier Steckdosen hinter den Türen (sichtbar, wenn eine Tür öffnet), fünf Türen mit Scharnieren, vier Schlossplatten und die Überfalle mit Vorhängeschloss der Ersatztür, Blende, Scheibe, Haube."),
        "merged": T("Washer and nut are one hexagon; U shell and front frame are one casing outline; hasp and padlock are one block.", "Scheibe und Mutter sind ein Sechskant; U-Schale und Frontrahmen sind ein Gehäuseumriss; Überfalle und Vorhängeschloss sind ein Block."),
        "omitted": T("The anchor rods in the concrete, the shelves behind the frame rails, door gaskets, the cable entry under the base plate and the wiring.", "Die Ankerstangen im Beton, die Fachböden hinter den Rahmenriegeln, Türdichtungen, die Kabeleinführung unter der Fußplatte und die Verdrahtung."),
        "thinElements": T("The pane is 3 mm (0.06 mm on paper) in front of its bezel; scratches, scuffs, dirt runs, moss and the faded display rows are 0.13 and 0.18 mm strokes; the marks on the doors (number plates, bright key wear around the locks, sticker residue, the marker tag, the tyre scuff, the kick dent and the pry mark) are filled patches of at least 16 mm that turn with their door; the 2 mm sheet itself shows only as the edge of the outlines.", "Die Scheibe ist 3 mm (0,06 mm auf dem Papier) vor ihrer Blende; Kratzer, Schrammen, Schmutzläufer, Moos und die verblassten Displayzeilen sind Striche von 0,13 und 0,18 mm; die Marken auf den Türen (Nummernschilder, blanker Schlüsselabrieb um die Schlösser, Aufkleberreste, das Filzstift-Tag, die Reifenschramme, die Trittdelle und die Hebelspur) sind gefüllte Flächen von mindestens 16 mm, die mit ihrer Tür drehen; das 2-mm-Blech selbst zeigt sich nur als Kante der Umrisse."),
        "hatching": T("Concrete dots in the foundation; the steel stays plain tone.", "Betonpunkte im Fundament; der Stahl bleibt ohne Schraffur."),
        "styles": T("Foundation 0.72, casing 0.7, stainless doors 0.75, the galvanised replacement door clearly darker at 0.5, lock plates 0.35, cap 0.62, the faded pane light at 0.88, openings dark at 0.25; body 0.35, detail 0.18, texture 0.13.", "Fundament 0,72, Gehäuse 0,7, Edelstahltüren 0,75, die verzinkte Ersatztür deutlich dunkler mit 0,5, Schlossplatten 0,35, Haube 0,62, die verblasste Scheibe hell mit 0,88, Öffnungen dunkel mit 0,25; Körper 0,35, Detail 0,18, Textur 0,13."),
        "overlays": T("Foundation = foundation; casing, cap, base plate, nuts, bezel and service door = casing-steel; three stainless locker doors = locker-doors (operating, charger losses); replacement door = door-galvanised; pane = display; openings = locker-interior and socket outlets and enclosure = electrics (hidden regions, drawn behind the doors).", "Fundament = foundation; Gehäuse, Haube, Fußplatte, Muttern, Blende und Wartungstür = casing-steel; drei Edelstahl-Fachtüren = locker-doors (Betrieb, Ladeverluste); Ersatztür = door-galvanised; Scheibe = display; Öffnungen = locker-interior sowie Steckdosen und Verteiler = electrics (verdeckte Regionen, hinter den Türen gezeichnet)."),
    },
    "100": {
        "silhouette": T("15.8 x 3 mm above the 6 mm foundation: foundation, base plate, casing, five door trays, the display bezel as a 15 mm panel with its pane and the cap. Front: the face with five doors and the display; plan: foundation, base plate, cap.", "15,8 x 3 mm über dem Fundament von 6 mm: Fundament, Fußplatte, Gehäuse, fünf Türwannen, die Displayblende als Platte von 15 mm mit ihrer Scheibe und die Haube. Vorderansicht: die Fläche mit fünf Türen und dem Display; Grundriss: Fundament, Fußplatte, Haube."),
        "retained": T("Foundation, base plate, casing with its openings, socket outlets and distribution enclosure behind the doors, five doors, display, cap; one handlebar scuff, one pedal scratch, a dirt run, the marker tag and the tyre scuff as strokes.", "Fundament, Fußplatte, Gehäuse mit Öffnungen, Steckdosen und Verteilergehäuse hinter den Türen, fünf Türen, Display, Haube; eine Lenkerschramme, ein Pedalkratzer, ein Schmutzläufer, das Filzstift-Tag und die Reifenschramme als Striche."),
        "merged": T("The bezel is thickened from 12 to 15 mm; U shell and front frame are one casing outline.", "Die Blende ist von 12 auf 15 mm verstärkt; U-Schale und Frontrahmen sind ein Gehäuseumriss."),
        "omitted": T("Anchor nuts (13 mm high), hinge barrels (12 mm), lock plates and the padlock (8 to 12 mm proud), number plates, key wear, sticker residue and moss.", "Ankermuttern (13 mm hoch), Scharnierrollen (12 mm), Schlossplatten und Vorhängeschloss (8 bis 12 mm vorstehend), Nummernschilder, Schlüsselabrieb, Aufkleberreste und Moos."),
        "thinElements": T("The base plate stays at its true 10 mm and the door trays at 18 mm; the 3 mm pane is drawn in the front view only, in the side elevation it is 0.03 mm and is left to the bezel; strokes are 0.1 mm.", "Die Fußplatte bleibt bei ihren wahren 10 mm und die Türwannen bei 18 mm; die Scheibe von 3 mm ist nur in der Vorderansicht gezeichnet, in der Seitenansicht wären es 0,03 mm, dort steht die Blende für sie; Striche sind 0,1 mm."),
        "hatching": T("Concrete dots in the foundation.", "Betonpunkte im Fundament."),
        "styles": T("Tones as 1:50; body 0.25, detail 0.13, texture 0.1.", "Tonwerte wie 1:50; Körper 0,25, Detail 0,13, Textur 0,1."),
        "overlays": T("As 1:50; the bezel carries casing-steel and display merged, because the pane is too thin for the side elevation.", "Wie 1:50; die Blende trägt casing-steel und display zusammengefasst, weil die Scheibe für die Seitenansicht zu dünn ist."),
    },
    "200": {
        "silhouette": T("7.8 x 1.5 mm above the 3 mm foundation: foundation, the casing as one outline from the ground, five door leaves drawn 30 mm thick, the display head as a sixth panel of the same thickness above them and a flat 40 mm cap.", "7,8 x 1,5 mm über dem Fundament von 3 mm: Fundament, das Gehäuse als ein Umriss ab Gelände, fünf Türblätter mit 30 mm gezeichnet, der Displaykopf als sechste Platte gleicher Stärke darüber und eine flache Haube von 40 mm."),
        "retained": T("Foundation, casing, the five doors with the darker replacement door, display head, cap.", "Fundament, Gehäuse, die fünf Türen mit der dunkleren Ersatztür, Displaykopf, Haube."),
        "merged": T("Base plate into the casing; bezel, pane and the head of the front into one display panel; the pitch of the cap into a flat slab.", "Fußplatte in das Gehäuse; Blende, Scheibe und Kopf der Front in eine Displayplatte; das Gefälle der Haube in eine flache Platte."),
        "omitted": T("Anchors, hinges, locks, the door openings and what is behind them, every trace of use (all below 30 mm).", "Anker, Scharniere, Schlösser, die Türöffnungen und was dahinter liegt, alle Gebrauchsspuren (alle unter 30 mm)."),
        "thinElements": T("Door leaves are widened from 18 to 30 mm so that they print at 0.15 mm; nothing thinner is drawn.", "Die Türblätter sind von 18 auf 30 mm verbreitert, damit sie mit 0,15 mm drucken; nichts Dünneres ist gezeichnet."),
        "hatching": T("None: a hatch does not print at this size.", "Keine: eine Schraffur druckt in dieser Größe nicht."),
        "styles": T("Tones as 1:50; body 0.18.", "Tonwerte wie 1:50; Körper 0,18."),
        "overlays": T("As 1:50 without the hidden regions, which are not drawn.", "Wie 1:50 ohne die verdeckten Regionen, die nicht gezeichnet sind."),
    },
    "500": {
        "silhouette": T("3.1 x 0.6 mm above the 1.2 mm foundation: two clean filled blocks per view, the foundation below the ground line and the pillar as one upright block of 0.29 x 0.36 x 1.56 m.", "3,1 x 0,6 mm über dem Fundament von 1,2 mm: zwei klare gefüllte Blöcke je Ansicht, das Fundament unter der Geländelinie und die Säule als ein stehender Block von 0,29 x 0,36 x 1,56 m."),
        "retained": T("Foundation and pillar; the proportion of a slender box that is wider than deep.", "Fundament und Säule; die Proportion eines schlanken Kastens, der breiter als tief ist."),
        "merged": T("Casing, doors, display head and cap are one block: the depth is widened from 0.26 to 0.29 m by taking the door trays and the display in, the 15 to 35 mm overhang of the cap is dropped and the top is the flat 1.56 m.", "Gehäuse, Türen, Displaykopf und Haube sind ein Block: die Tiefe ist von 0,26 auf 0,29 m verbreitert, weil Türwannen und Display aufgenommen sind, der Überstand der Haube von 15 bis 35 mm entfällt und die Oberkante liegt flach bei 1,56 m."),
        "omitted": T("Doors as separate leaves (a leaf is 0.04 mm thick on paper), base plate, anchors and every trace of use; an open door is not drawn at this scale.", "Türen als eigene Blätter (ein Blatt ist auf dem Papier 0,04 mm dick), Fußplatte, Anker und alle Gebrauchsspuren; eine offene Tür wird in diesem Maßstab nicht gezeichnet."),
        "thinElements": T("None: the narrowest drawn part is the 0.29 m block, 0.29 mm at 1:1000.", "Keine: das schmalste gezeichnete Teil ist der Block von 0,29 m, 0,29 mm bei 1:1000."),
        "hatching": T("None.", "Keine."),
        "styles": T("Foundation 0.72, pillar 0.7; body 0.14.", "Fundament 0,72, Säule 0,7; Körper 0,14."),
        "overlays": T("The pillar block carries casing-steel, locker-doors, door-galvanised and display merged.", "Der Säulenblock trägt casing-steel, locker-doors, door-galvanised und display zusammengefasst."),
    },
}

VOL_DECISIONS = {
    "50": [
        T("Body at 1:50 (feature 7.5 mm): the foundation block; four M12 anchor rods with hexagon nuts on the 10 mm base plate; the casing as it is built, a U shell of back and sides and a front frame with five door openings, both of the true 2 mm sheet (declared sheet, hollow extrusion); five 2 mm locker floors; the four socket outlets and the distribution enclosure inside; the monopitch cap; the display bezel and its 3 mm pane; five doors as 18 mm trays, each with a 12 mm hinge barrel and a 26 mm lock plate, the galvanised replacement door of locker 3 with a hasp and padlock block instead. Trays and cap are folded hollow sheet in reality and are modelled closed; their masses are taken from the developed sheet.", "Körper 1:50 (Merkmal 7,5 mm): der Fundamentblock; vier Ankerstangen M12 mit Sechskantmuttern auf der Fußplatte von 10 mm; das Gehäuse, wie es gebaut ist, eine U-Schale aus Rückwand und Seiten und ein Frontrahmen mit fünf Türöffnungen, beide aus dem wahren 2-mm-Blech (erklärte Platte, hohle Extrusion); fünf Fachböden von 2 mm; die vier Steckdosen und das Verteilergehäuse innen; die Pultdachhaube; die Displayblende und ihre Scheibe von 3 mm; fünf Türen als Wannen von 18 mm, jede mit Scharnierrolle von 12 mm und Schlossplatte von 26 mm, die verzinkte Ersatztür von Fach 3 stattdessen mit einem Block aus Überfalle und Vorhängeschloss. Wannen und Haube sind in Wirklichkeit gekantetes hohles Blech und sind geschlossen modelliert; ihre Massen stammen aus der Blechabwicklung."),
        T("Thermal at 1:50: every body solid on its region; base plate, shell, frame, cap and the closed doors seal the casing, so only outer faces count and the floors, socket outlets and enclosure are hidden regions with their full surface. The plume outlet is a thin patch at the head of the top door, tagged with its emitter.", "Thermik 1:50: jeder Körper auf seiner Region; Fußplatte, Schale, Rahmen, Haube und die geschlossenen Türen dichten das Gehäuse, es zählen daher nur Außenflächen, und Böden, Steckdosen und Verteiler sind verdeckte Regionen mit ihrer vollen Oberfläche. Der Fahnenaustritt ist ein dünnes Feld am Kopf der obersten Tür, mit seinem Emitter markiert."),
        T("Structure at 1:50: the foundation block as member footing; rods, nuts and base plate as the joints into it; shell and front frame as the members of the pillar; every door leaf as its own member on its hinge barrel as joint; mass markers at the centres of the pillar and of the five doors.", "Tragwerk 1:50: der Fundamentblock als Stab footing; Stangen, Muttern und Fußplatte als Knoten in ihn; Schale und Frontrahmen als Stäbe der Säule; jedes Türblatt als eigener Stab an seiner Scharnierrolle als Knoten; Massenmarken in den Schwerpunkten von Säule und fünf Türen."),
    ],
    "100": [
        T("Body at 1:100 (feature 15 mm): foundation, the base plate as a declared 10 mm sheet, the U shell and the front frame with its openings at the true 2 mm, floors, socket outlets and enclosure, the cap, the display bezel at 15 mm with its 3 mm pane and five door trays; anchor nuts, hinges and locks are below the feature and left out.", "Körper 1:100 (Merkmal 15 mm): Fundament, die Fußplatte als erklärte Platte von 10 mm, die U-Schale und der Frontrahmen mit Öffnungen im wahren 2-mm-Blech, Böden, Steckdosen und Verteiler, die Haube, die Displayblende mit 15 mm und ihrer Scheibe von 3 mm und fünf Türwannen; Ankermuttern, Scharniere und Schlösser liegen unter dem Merkmal und entfallen."),
        T("Thermal at 1:100: the body solids on their regions and the plume patch.", "Thermik 1:100: die Körper auf ihren Regionen und das Fahnenfeld."),
        T("Structure at 1:100: the foundation as its own block, the base plate as joint, the casing idealised as one closed tube 260 x 360 x 2 mm, the door leaves as members, six masses.", "Tragwerk 1:100: das Fundament als eigener Block, die Fußplatte als Knoten, das Gehäuse idealisiert als ein geschlossenes Rohr 260 x 360 x 2 mm, die Türblätter als Stäbe, sechs Massen."),
    ],
    "200": [
        T("Body at 1:200 (feature 30 mm): foundation, the casing as one closed hollow tube of the true 2 mm wall from the ground without door openings, a flat 40 mm cap, five door leaves widened to 30 mm and the display head as a 30 mm panel. Base plate, anchors, hinges and locks are merged or left out.", "Körper 1:200 (Merkmal 30 mm): Fundament, das Gehäuse als ein geschlossenes hohles Rohr mit der wahren Wand von 2 mm ab Gelände ohne Türöffnungen, eine flache Haube von 40 mm, fünf auf 30 mm verbreiterte Türblätter und der Displaykopf als Platte von 30 mm. Fußplatte, Anker, Scharniere und Schlösser sind verschmolzen oder entfallen."),
        T("Thermal at 1:200: the body solids on their regions; the locker floors are one block and the distribution enclosure one box inside the hollow casing so that the hidden regions keep their solids; only the total area is compared.", "Thermik 1:200: die Körper auf ihren Regionen; die Fachböden sind ein Block und der Verteiler ein Kasten im hohlen Gehäuse, damit die verdeckten Regionen ihre Körper behalten; verglichen wird nur die Gesamtfläche."),
        T("Structure at 1:200: foundation, the casing tube as the member of the pillar, the cap as its joint, the door leaves as members, one mass.", "Tragwerk 1:200: Fundament, das Gehäuserohr als Stab der Säule, die Haube als sein Knoten, die Türblätter als Stäbe, eine Masse."),
    ],
    "500": [
        T("Body at 1:500 (feature 75 mm): the foundation block and the pillar as one hollow tube of 0.29 x 0.36 m, widened by the door trays it takes in, closed by a 75 mm head that stands for display head and cap. The model is already minimal: three solids.", "Körper 1:500 (Merkmal 75 mm): der Fundamentblock und die Säule als ein hohles Rohr von 0,29 x 0,36 m, verbreitert um die aufgenommenen Türwannen, geschlossen von einem Kopf von 75 mm, der für Displaykopf und Haube steht. Das Modell ist bereits minimal: drei Körper."),
        T("Thermal at 1:500: tube and head on casing-steel; the locker doors, the replacement door and the display are 2 mm sheets on the front face so that each region keeps its solid; floors and enclosure are boxes inside the tube.", "Thermik 1:500: Rohr und Kopf auf casing-steel; die Fachtüren, die Ersatztür und das Display sind Bleche von 2 mm auf der Frontfläche, damit jede Region ihren Körper behält; Böden und Verteiler sind Kästen im Rohr."),
        T("Structure at 1:500: foundation, the tube as the one member of the pillar that also stands for the five door bones lying on its front face, the head as joint, one mass.", "Tragwerk 1:500: Fundament, das Rohr als der eine Stab der Säule, der auch für die fünf Türknochen auf seiner Frontfläche steht, der Kopf als Knoten, eine Masse."),
    ],
}


if __name__ == "__main__":
    doc = build()
    (HERE / "🔣️.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print("[DEBUG] masses", {k: v for k, v in MASS.items() if k != "parts"}, "total", doc["asset"]["dimensions"]["massKg"])
    print("[DEBUG] parts", [(p[0], round(p[1], 2)) for p in MASS["parts"]["pillar"]])
    for key, v in doc["asset"]["volumes"].items():
        print("[DEBUG] 1:" + key, len(v["body"]), len(v["thermal"]), len(v["structure"]), {n: len(g) for n, g in doc["asset"]["representations"][key]["geometry"].items()})
