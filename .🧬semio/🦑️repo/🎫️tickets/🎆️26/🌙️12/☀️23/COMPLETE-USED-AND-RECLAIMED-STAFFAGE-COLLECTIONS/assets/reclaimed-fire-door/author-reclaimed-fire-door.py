"""🚪 Authors the reclaimed T30 steel fire door (`reclaimed-fire-door`) from hand-chosen numbers and writes `🔣️.json` next to this file.

Every part is stated once in world metres of the rest pose (the stored pose: the door set upright on a pallet in a timber transport frame) and
converted into the frame of its bone, so the 2D drawings and the 3D solids of one scale come from the same numbers. Each scale has its own part list.

@see ../../brief.md — the author brief
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the tools that check the output
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
Y0 = 0.144
XH, XL = 0.100, 1.100
Z0 = -0.05
ZA = Z0 - 0.036
LEAF_Y = (Y0 + 0.007, Y0 + 1.992)
CORE_Y1 = Y0 + 1.979
HINGE_REF = (Y0 + 0.307, Y0 + 1.742)
SPINDLE = (0.290, Y0 + 1.988, ZA - 0.0185)
SHOE = (0.507, Y0 + 2.000, ZA - 0.001)
LINK_M = 0.210
ELBOW = (SHOE[0], SPINDLE[1], SHOE[2] - LINK_M)
ARM_M = math.hypot(ELBOW[0] - SPINDLE[0], ELBOW[2] - SPINDLE[2])
LEVER = (1.020, Y0 + 1.050)
TRAVEL, DROP = -1.9, -Y0


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🌐 A bilingual text, English first."""
    return {"en": en, "de": de}


def r(v):
    """🔢 Rounds a coordinate to a hundredth of a millimetre."""
    return round(v + 0.0, 5)


def mul(a, b):
    """✖️ The product of two 3 x 3 matrices."""
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def apply(m, v):
    """➡️ A 3 x 3 matrix applied to a vector."""
    return [sum(m[i][k] * v[k] for k in range(3)) for i in range(3)]


def rotation(angle=0.0, abduction=0.0, twist=0.0):
    """🧭 The placement Rw(angle) Rv(abduction) Ru(twist) of the staffage rig in (u, v, w) coordinates."""
    a, b, t = math.radians(angle), math.radians(abduction), math.radians(twist)
    rw = [[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]]
    rv = [[math.cos(b), 0, -math.sin(b)], [0, 1, 0], [math.sin(b), 0, math.cos(b)]]
    ru = [[1, 0, 0], [0, math.cos(t), math.sin(t)], [0, -math.sin(t), math.cos(t)]]
    return mul(mul(rw, rv), ru)


ARM_ABD = math.degrees(math.atan2((ELBOW[2] - SPINDLE[2]) / ARM_M, -(ELBOW[0] - SPINDLE[0]) / ARM_M))
LINK_ANG = 0.0

BONES = [
    dict(id="pallet", parent=None, x=0, y=0, z=0, angleDeg=0, lengthM=1.2, joint={"type": "fixed"}, title=T("Exchange pallet 1200 x 800 mm (root, stays on the ground)", "Tauschpalette 1200 x 800 mm (Wurzel, bleibt am Boden)")),
    dict(id="rack", parent="pallet", x=0.02, y=2.21, z=0.023, angleDeg=0, lengthM=1.16, joint={"type": "fixed"}, title=T("Timber transport frame screwed to the pallet (bone along its top rail)", "Hölzernes Transportgestell, auf die Palette geschraubt (Knochen entlang des oberen Riegels)")),
    dict(id="travel", parent="pallet", x=0, y=0, z=0, angleDeg=0, lengthM=0, joint={"type": "prismatic", "axisDeg": 0, "minM": -2.5, "maxM": 0}, title=T("Carrier of the door set along the yard (massless)", "Träger des Türelements längs des Hofs (masselos)")),
    dict(id="hoist", parent="travel", x=0, y=0, z=0, angleDeg=0, lengthM=0, joint={"type": "prismatic", "axisDeg": 90, "minM": DROP, "maxM": 0.4}, title=T("Lift of the door set off the pallet and down to the floor (massless)", "Anheben des Türelements von der Palette und Absetzen auf den Boden (masselos)")),
    dict(id="frame", parent="hoist", x=XH, y=Y0, z=Z0, angleDeg=0, lengthM=0, joint={"type": "fixed"}, title=T("Corner frame carrier at the foot of the hinge jamb (massless)", "Träger der Eckzarge am Fuß des Bandholms (masselos)")),
    dict(id="jamb-hinge", parent="frame", x=0, y=0, z=0, angleDeg=90, lengthM=1.983, joint={"type": "fixed"}, title=T("Hinge jamb of the corner frame", "Bandholm der Eckzarge")),
    dict(id="jamb-lock", parent="frame", x=XL - XH, y=0, z=0, angleDeg=90, lengthM=1.983, joint={"type": "fixed"}, title=T("Lock jamb of the corner frame", "Schlossholm der Eckzarge")),
    dict(id="head", parent="frame", x=0, y=2.0, z=0, angleDeg=0, lengthM=1.0, joint={"type": "fixed"}, title=T("Head of the corner frame", "Kopfstück der Eckzarge")),
    dict(id="leaf", parent="frame", x=0, y=0.007, z=ZA - Z0, angleDeg=90, lengthM=1.985, joint={"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -100, "twistMaxDeg": 0}, title=T("Door leaf, turning about the pin axis of its two hinges", "Türblatt, dreht um die Stiftachse seiner zwei Bänder")),
    dict(id="lever", parent="leaf", x=LEVER[1] - LEAF_Y[0], y=-(LEVER[0] - XH), z=0, angleDeg=90, lengthM=0.1, joint={"type": "revolute", "minDeg": 0, "maxDeg": 35}, title=T("Lever pair on its spindle", "Drückerpaar auf seinem Vierkantstift")),
    dict(id="closer-arm", parent="leaf", x=SPINDLE[1] - LEAF_Y[0], y=-(SPINDLE[0] - XH), z=SPINDLE[2] - ZA, angleDeg=90, abductionDeg=round(ARM_ABD, 4), twistDeg=90, lengthM=round(ARM_M, 5), joint={"type": "revolute", "minDeg": -150, "maxDeg": 150}, title=T("Main arm of the overhead closer on its spindle", "Hauptarm des Obentürschließers auf seiner Achse")),
    dict(id="closer-link", parent="closer-arm", x=round(ARM_M, 5), y=0, z=-0.012, angleDeg=0, lengthM=LINK_M, joint={"type": "revolute", "minDeg": -170, "maxDeg": 170}, title=T("Link arm of the closer from the elbow to the shoe on the frame head", "Gelenkarm des Schließers vom Ellbogen zum Lagerbock am Zargenkopf")),
]
INDEX = {b["id"]: b for b in BONES}


def frames(offsets=None):
    """🦴 World origin and axes (columns u, v, w) of every bone for the given pose offsets."""
    offsets = offsets or {}
    out = {}
    for b in BONES:
        o = offsets.get(b["id"], {})
        rest = rotation(b["angleDeg"], b.get("abductionDeg", 0), b.get("twistDeg", 0))
        off = rotation(o.get("angleDeg", 0), 0, o.get("twistDeg", 0))
        place = [b["x"] + o.get("dx", 0), b["y"] + o.get("dy", 0), b["z"]]
        if b["parent"] is None:
            out[b["id"]] = (place, mul(rest, off))
        else:
            po, pm = out[b["parent"]]
            d = apply(pm, place)
            out[b["id"]] = ([po[i] + d[i] for i in range(3)], mul(mul(pm, rest), off))
    return out


def link_rest():
    """🔗 The rest angle of the link in the frame of the main arm, so that it ends at the shoe."""
    o, m = frames()["closer-arm"]
    d = [SHOE[0] - ELBOW[0], 0, SHOE[2] - ELBOW[2]]
    return math.degrees(math.atan2(sum(d[i] * m[i][1] for i in range(3)), sum(d[i] * m[i][0] for i in range(3))))


INDEX["closer-link"]["angleDeg"] = round(link_rest(), 4)
REST = frames()


def loc(bone, p):
    """📐 A world point of the rest pose in the (u, v, w) frame of `bone`."""
    o, m = REST[bone]
    d = [p[i] - o[i] for i in range(3)]
    return [r(sum(d[i] * m[i][k] for i in range(3))) for k in range(3)]


def swing(theta):
    """🚪 The pose offsets of the leaf opened by `theta` degrees with the closer arms solved to stay on spindle and shoe."""
    base = {"travel": {"dx": TRAVEL}, "hoist": {"dy": DROP}}
    if theta == 0:
        return base
    f = frames({**base, "leaf": {"twistDeg": -theta}})
    s, sm = f["closer-arm"]
    shoe = [SHOE[0] + TRAVEL, SHOE[1] + DROP, SHOE[2]]
    dx, dz = shoe[0] - s[0], shoe[2] - s[2]
    dist = math.hypot(dx, dz)
    a = (ARM_M ** 2 - LINK_M ** 2 + dist ** 2) / (2 * dist)
    h = math.sqrt(max(ARM_M ** 2 - a ** 2, 0))
    px, pz = s[0] + a * dx / dist, s[2] + a * dz / dist
    cands = [(px + h * dz / dist, pz - h * dx / dist), (px - h * dz / dist, pz + h * dx / dist)]
    ex, ez = min(cands, key=lambda c: c[1])
    d1 = [ex - s[0], 0, ez - s[2]]
    a1 = math.degrees(math.atan2(sum(d1[i] * sm[i][1] for i in range(3)), sum(d1[i] * sm[i][0] for i in range(3))))
    f = frames({**base, "leaf": {"twistDeg": -theta}, "closer-arm": {"angleDeg": a1}})
    lo, lm = f["closer-link"]
    d2 = [shoe[0] - lo[0], 0, shoe[2] - lo[2]]
    a2 = math.degrees(math.atan2(sum(d2[i] * lm[i][1] for i in range(3)), sum(d2[i] * lm[i][0] for i in range(3))))
    return {**base, "leaf": {"twistDeg": -theta}, "closer-arm": {"angleDeg": round(a1, 3)}, "closer-link": {"angleDeg": round(a2, 3)}}


def link_gap(offsets):
    """📏 Distance of the link tip from the shoe pivot for the given offsets (the proof of the solved linkage)."""
    lo, lm = frames(offsets)["closer-link"]
    tip = [lo[i] + LINK_M * lm[i][0] for i in range(3)]
    return math.hypot(tip[0] - (SHOE[0] + offsets.get("travel", {}).get("dx", 0)), tip[2] - SHOE[2])


JAMB_AD = [(-0.034, 0.0), (-0.034, -0.015), (0.017, -0.015), (0.017, 0.025), (0.042, 0.025), (0.042, 0.053), (0.0, 0.053), (0.0, 0.0)]
DECK = [(-0.4, -0.255), (-0.21375, -0.11375), (-0.0725, 0.0725), (0.11375, 0.21375), (0.255, 0.4)]
RUNS = [(-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4)]
CROSS = [(0.0, 0.145), (0.5275, 0.6725), (1.055, 1.2)]
POSTS = [(0.020, 0.080), (1.120, 1.180)]
BRACES = [(0.080, 0.120), (1.080, 1.120)]
BRACE_YZ = [(Y0, 0.300), (Y0, 0.382), (1.5, 0.085), (1.5, 0.003)]
CLEATS = [(0.020, 0.100), (1.100, 1.180)]
FRONT = Z0 - 0.015
BACK = Z0 + 0.053
FACE = Z0 - 0.032
CORE_BACK = Z0 + 0.022
TOP = Y0 + 2.034
CLOSER = (0.175, 0.405, Y0 + 1.912, Y0 + 1.972, FACE - 0.045, FACE)
PLATE_PULL = (0.9975, 1.0425, Y0 + 0.93, Y0 + 1.10, FACE - 0.008, FACE)
PLATE_PUSH = (0.9975, 1.0425, Y0 + 0.93, Y0 + 1.10, CORE_BACK, CORE_BACK + 0.008)
GRIP_PULL = FACE - 0.058
GRIP_PUSH = CORE_BACK + 0.058

MATERIALS = [
    {"id": "coated-sheet-steel", "title": T("Sheet steel, primed and site-painted grey-white, coating scratched and chalked", "Stahlblech, grundiert und bauseits grauweiß gestrichen, Beschichtung verkratzt und gekreidet"), "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "iso-10456"},
    {"id": "mineral-wool-board", "title": T("Mineral wool board of the leaf core, about 150 kg/m3", "Mineralwollplatte der Türblatteinlage, etwa 150 kg/m3"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 150, "conductivityWmK": 0.04, "specificHeatJKgK": 1030, "source": "literature", "reference": "iso-10456"},
    {"id": "closer-aluminium", "title": T("Cast aluminium closer body, silver lacquer, dulled", "Schließerkörper aus Aluminiumguss, silbern lackiert, matt geworden"), "emissivity": 0.55, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 160, "specificHeatJKgK": 880, "elasticModulusPa": 70e9, "strengthPa": 140e6, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "zinc-plated-steel", "title": T("Zinc-plated steel (closer arms, hinges, shoe), dull", "Verzinkter Stahl (Schließerarme, Bänder, Lagerbock), stumpf"), "emissivity": 0.28, "solarAbsorptivity": 0.55, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "incropera-2018"},
    {"id": "black-polyamide", "title": T("Black polyamide over a steel core (fire-door lever set), worn glossy at the grip", "Schwarzes Polyamid über Stahlkern (Feuerschutz-Drückergarnitur), am Griff blank gegriffen"), "emissivity": 0.92, "solarAbsorptivity": 0.92, "densityKgM3": 2400, "conductivityWmK": 0.25, "specificHeatJKgK": 1600, "elasticModulusPa": 3e9, "strengthPa": 80e6, "source": "authored-estimate", "reference": "iso-10456"},
    {"id": "old-mortar", "title": T("Remnants of the cement mortar backfill", "Reste der Zementmörtel-Hinterfüllung"), "emissivity": 0.93, "solarAbsorptivity": 0.65, "densityKgM3": 1800, "conductivityWmK": 1.0, "specificHeatJKgK": 1000, "source": "literature", "reference": "iso-10456"},
    {"id": "pallet-softwood", "title": T("Softwood of the exchange pallet, weathered grey", "Nadelholz der Tauschpalette, grau verwittert"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 490, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
    {"id": "sawn-softwood", "title": T("Sawn softwood C24 of the transport frame", "Sägeraues Nadelholz C24 des Transportgestells"), "emissivity": 0.9, "solarAbsorptivity": 0.55, "densityKgM3": 470, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]
STEEL, WOOL, ALU, ZINC, PA, MORTAR, PALLET, SAWN = [m["id"] for m in MATERIALS]
TONE = {STEEL: 0.8, ALU: 0.55, ZINC: 0.42, PA: 0.12, MORTAR: 0.6, PALLET: 0.58, SAWN: 0.74, WOOL: 0.7}
REGION_OF = {PALLET: "pallet", SAWN: "transport-frame", ALU: "hardware", ZINC: "hardware", PA: "hardware", MORTAR: "frame"}


class Model:
    """🧱 The lists of one scale and the constructors that fill them from world numbers."""

    def __init__(self, scale):
        self.s = scale
        self.f = FEATURE[scale]
        self.body, self.thermal, self.struct = [], [], []
        self.ev, self.fv, self.pv = [], [], []

    def lists(self):
        """📦 The six lists in the order the document wants them."""
        return self.body, self.thermal, self.struct, self.ev, self.fv, self.pv

    def add(self, sol, region=None, part=None, member=None):
        """➕ Adds a body solid with its thermal and structural references."""
        self.body.append(sol)
        if region:
            self.thermal.append({"id": f"th-{sol['id']}", "of": sol["id"], "region": region})
        if part:
            self.struct.append({"id": f"st-{sol['id']}", "of": sol["id"], "member": member or sol["bone"], "part": part})
        return sol

    def box(self, sid, bone, b, material, region=None, part=None, member=None, role="body", tone=None, views="efp", sweep=False, draw=None, paint=None, pen=None, **extra):
        """📦 A box from a world box (x0, x1, y0, y1, z0, z1) of the rest pose, with its 2D rectangles."""
        x0, x1, y0, y1, z0, z1 = b
        p, q = loc(bone, (x0, y0, z0)), loc(bone, (x1, y1, z1))
        sol = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": TONE[material] if tone is None else tone, "size": [r(abs(q[i] - p[i])) for i in range(3)], "transform": {"translation": [r((p[i] + q[i]) / 2) for i in range(3)]}}
        sol.update(extra)
        self.add(sol, region, part, member)
        if views:
            self.rect(sid, bone, draw or b, material, region or paint, role=role, tone=sol["tone"], views=views, sweep=sweep, pen=pen)
        return sol

    def rect(self, sid, bone, b, material, region, role="body", tone=None, views="efp", sweep=False, filled=True, order=0.0, pen=None):
        """▭ The 2D rectangles of a world box in the named views (e elevation, f front, p plan)."""
        x0, x1, y0, y1, z0, z1 = b
        self.poly(sid, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], b, material, region, role, tone, "".join(v for v in views if v == "e" or sweep), sweep, filled, order, pen=pen)
        if sweep:
            return
        if "f" in views:
            self.fv.append(self.shape(sid, bone, {"kind": "rect", "x": r(z0), "y": r(y0), "w": r(z1 - z0), "h": r(y1 - y0)}, role, 10 * x1 + order, filled, tone, material, region, **({"penMm": pen} if pen else {})))
        if "p" in views:
            self.pv.append(self.shape(sid, bone, {"kind": "rect", "x": r(x0), "y": r(z0), "w": r(x1 - x0), "h": r(z1 - z0)}, role, 10 * y1 + order, filled, tone, material, region, **({"penMm": pen} if pen else {})))

    def poly(self, sid, bone, pts, b, material, region, role="body", tone=None, views="e", sweep=False, filled=True, order=0.0, closed=True, pen=None):
        """🔷 An elevation polygon of world (x, y) points; with `sweep` it is an extruded solid placement and stands in every named view."""
        x0, x1, y0, y1, z0, z1 = b
        geo = {"kind": "poly", "points": [loc(bone, (x, y, REST[bone][0][2]))[:2] for x, y in pts], "closed": closed}
        for view, target, depth in (("e", self.ev, 10 * (0.5 - z0)), ("f", self.fv, 10 * x1), ("p", self.pv, 10 * y1)):
            if view in views:
                extra = {"solid": {"kind": "extruded", "sweep": "w", "z0": r(z0), "z1": r(z1)}} if sweep else {}
                if pen:
                    extra["penMm"] = pen
                target.append(self.shape(sid, bone, dict(geo), role, depth + order, filled, tone, material, region, **extra))

    def shape(self, sid, bone, geo, role, z, filled, tone, material, region, **extra):
        """✏️ One 2D shape."""
        s = {"id": sid, "bone": bone, "role": role, "z": round(z, 3), "filled": filled, "tone": TONE[material] if tone is None else tone}
        if region:
            s["region"] = region
        if material:
            s["material"] = material
        s.update(geo)
        s.update(extra)
        return s

    def front(self, sid, bone, zy, x1, material, region, role="body", tone=None, order=0.0):
        """🟦 A front polygon in rest world (z, y)."""
        self.fv.append(self.shape(sid, bone, {"kind": "poly", "points": [[r(z), r(y)] for z, y in zy], "closed": True}, role, 10 * x1 + order, True, tone, material, region))

    def plan(self, sid, bone, xz, y1, material, region, role="body", tone=None, order=0.0):
        """🟩 A plan polygon in rest world (x, z)."""
        self.pv.append(self.shape(sid, bone, {"kind": "poly", "points": [[r(x), r(z)] for x, z in xz], "closed": True}, role, 10 * y1 + order, True, tone, material, region))

    def extrude(self, sid, bone, axis, pts, a0, a1, material, region=None, part=None, member=None, role="body", tone=None, **extra):
        """🧱 An extrusion along a world axis: `pts` are (x, z) for axis y, (y, z) for axis x and (x, y) for axis z."""
        def world(p, a):
            return {"y": (p[0], a, p[1]), "x": (a, p[0], p[1]), "z": (p[0], p[1], a)}[axis]
        m = REST[bone][1]
        e = {"x": 0, "y": 1, "z": 2}[axis]
        k = max(range(3), key=lambda j: abs(m[e][j]))
        la, lb = loc(bone, world(pts[0], a0))[k], loc(bone, world(pts[0], a1))[k]
        i, j = {2: (0, 1), 0: (1, 2), 1: (2, 0)}[k]
        prof = [[loc(bone, world(p, a0))[i], loc(bone, world(p, a0))[j]] for p in pts]
        if sum(prof[n][0] * prof[(n + 1) % len(prof)][1] - prof[(n + 1) % len(prof)][0] * prof[n][1] for n in range(len(prof))) < 0:
            prof.reverse()
        sol = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": TONE[material] if tone is None else tone, "profile": prof, "plane": {2: "xy", 0: "yz", 1: "zx"}[k], "from": min(la, lb), "to": max(la, lb)}
        sol.update(extra)
        return self.add(sol, region, part, member)

    def cylinder(self, sid, bone, p, axis, length, radius, material, region=None, part=None, member=None, role="body", **extra):
        """🛢 A cylinder from the world point `p` along a world axis vector."""
        o, m = REST[bone]
        la = [r(sum(axis[i] * m[i][k] for i in range(3))) for k in range(3)]
        sol = {"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": TONE[material], "profile": [[0, radius], [r(length), radius]], "axis": la, "origin": loc(bone, p)}
        sol.update(extra)
        return self.add(sol, region, part, member)

    def capsule(self, sid, bone, p0, p1, radius, material, region=None, part=None, member=None, **extra):
        """💊 A capsule between two world points."""
        sol = {"id": sid, "kind": "capsule", "bone": bone, "material": material, "role": "body", "tone": TONE[material], "p0": loc(bone, p0), "p1": loc(bone, p1), "r0": radius, "r1": radius}
        sol.update(extra)
        return self.add(sol, region, part, member)

    def bar(self, sid, bone, length, width, thick, drop, material, region=None, part=None, start=0.0, **extra):
        """➖ A flat bar along its own bone (the closer arms), `drop` metres below the bone axis."""
        sol = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": "body", "tone": TONE[material], "size": [r(length), r(width), r(thick)], "transform": {"translation": [r(start + length / 2), 0, r(drop)]}}
        sol.update(extra)
        return self.add(sol, region, part)

    def cast(self, sid, bone, ids, material, region, order=0.0):
        """🎞 A body shape: the drawing of the named solids of one bone in all three views."""
        for target, depth in ((self.ev, 6.5), (self.fv, 2.0), (self.pv, 21.5)):
            target.append(self.shape(sid, bone, {"kind": "body", "of": ids}, "body", depth + order, True, None, material, region))

    def support(self, size_y):
        """⚓ The support solid under the pallet runners and the centre-of-mass markers."""
        self.struct.append({"id": "support-pallet-floor", "kind": "box", "bone": "pallet", "material": PALLET, "role": "ground", "tone": 0.2, "size": [1.2, r(size_y), 0.8], "transform": {"translation": [0.6, r(size_y / 2), 0]}, "member": "pallet", "part": "support", "anchor": "pallet-floor"})
        mr = max(self.f, 0.03)
        for bone, p in (("leaf", (0.6, Y0 + 1.0, Z0 - 0.005)), ("pallet", (0.6, 0.085, 0.0))):
            self.struct.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": STEEL if bone == "leaf" else PALLET, "role": "detail", "tone": 0.3, "radii": [mr, mr, mr], "transform": {"translation": loc(bone, p)}, "member": bone, "part": "mass"})


def pallet_boards(m, deck, plan_pen, end_pen, cross_pen=None):
    """🪵 The exchange pallet board by board: five deck boards, three cross boards, nine blocks, three runners; the front view shows the five board ends with `end_pen` (outer boards, inner boards) over the cross board end drawn with `cross_pen`."""
    for k, (z0, z1) in enumerate(deck):
        m.box(f"deck-{k + 1}", "pallet", (0, 1.2, 0.122, Y0, z0, z1), PALLET, "pallet", "member", views="e" if k in (0, 4) else "")
        m.rect(f"deck-{k + 1}", "pallet", (0, 1.2, 0.122, Y0, z0, z1), PALLET, "pallet", views="p", pen=plan_pen)
        m.rect(f"deck-{k + 1}", "pallet", (0, 1.2, 0.122, Y0, z0, z1), PALLET, "pallet", views="f", pen=end_pen[0 if k in (0, 4) else 1])
    for k, (x0, x1) in enumerate(CROSS):
        m.box(f"cross-{k + 1}", "pallet", (x0, x1, 0.100, 0.122, -0.4, 0.4), PALLET, "pallet", "member", tone=0.5, views="ep")
        m.rect(f"cross-{k + 1}", "pallet", (x0, x1, 0.100, 0.122, -0.4, 0.4), PALLET, "pallet", tone=0.5, views="f", pen=cross_pen)
    for k, (z0, z1) in enumerate(RUNS):
        sol = m.box(f"blocks-{k + 1}", "pallet", (0.0, 0.145, 0.022, 0.100, z0, z1), PALLET, "pallet", "member", tone=0.52, views="", repeat={"count": 3, "translation": [0.5275, 0, 0]})
        for n, (x0, x1) in enumerate(CROSS):
            m.rect(f"blocks-{k + 1}-{n + 1}", "pallet", (x0, x1, 0.022, 0.100, z0, z1), PALLET, "pallet", tone=0.52, views="e" if n < 2 else "ef")
        m.box(f"runner-{k + 1}", "pallet", (0, 1.2, 0.0, 0.022, z0, z1), PALLET, "pallet", "member", views="ef")


def rack_timbers(m, rails=True, cleats=True, cleat_pen=None):
    """🪚 The transport frame: two posts behind the jambs, rails between them, raking braces and toe cleats."""
    for k, (x0, x1) in enumerate(POSTS):
        m.box(f"post-{k + 1}", "rack", (x0, x1, Y0, 2.25, 0.003, 0.083), SAWN, "transport-frame", "member")
    m.box("rail-top", "rack", (0.080, 1.120, 2.17, 2.25, 0.003, 0.043), SAWN, "transport-frame", "member", tone=0.7)
    if rails:
        m.box("rail-mid", "rack", (0.080, 1.120, 1.00, 1.08, 0.003, 0.043), SAWN, "transport-frame", "member", tone=0.7)
    for k, (x0, x1) in enumerate(BRACES):
        m.extrude(f"brace-{k + 1}", "rack", "x", BRACE_YZ, x0, x1, SAWN, "transport-frame", "member", tone=0.68)
        m.rect(f"brace-{k + 1}", "rack", (x0, x1, Y0, 1.5, 0.003, 0.382), SAWN, "transport-frame", tone=0.68, views="ep")
        m.front(f"brace-{k + 1}", "rack", [(z, y) for y, z in BRACE_YZ], x1, SAWN, "transport-frame", tone=0.68)
    if cleats:
        for k, (x0, x1) in enumerate(CLEATS):
            m.box(f"cleat-{k + 1}", "rack", (x0, x1, Y0, Y0 + 0.045, FRONT - 0.060, FRONT), SAWN, "transport-frame", "member", tone=0.66, pen=cleat_pen)


def frame_profiles(m):
    """🚪 The corner frame with its true stepped section: two jambs, the head and the two face corners."""
    head = [(Y0 + 2.0 - b, Z0 + d) for b, d in JAMB_AD]
    for bone, x, sign in (("jamb-hinge", XH, 1), ("jamb-lock", XL, -1)):
        pts = [(x + sign * a, Z0 + d) for a, d in JAMB_AD]
        m.extrude(bone, bone, "y", pts, Y0, Y0 + 1.983, STEEL, "frame", "member", tone=0.72)
        xs = sorted((x - sign * 0.034, x + sign * 0.042))
        m.rect(bone, bone, (xs[0], xs[1], Y0, Y0 + 1.983, FRONT, BACK), STEEL, "frame", tone=0.72, views="ef")
        m.plan(bone, bone, pts, Y0 + 1.983, STEEL, "frame", tone=0.72)
        cs = sorted((x - sign * 0.034, x))
        m.box(f"corner-{bone[5:]}", "head", (cs[0], cs[1], Y0 + 1.983, TOP, FRONT, Z0), STEEL, "frame", "member", tone=0.72)
    m.extrude("head", "head", "x", head, XH, XL, STEEL, "frame", "member", tone=0.72)
    m.rect("head", "head", (XH, XL, Y0 + 1.958, TOP, FRONT, BACK), STEEL, "frame", tone=0.72, views="ep")
    m.front("head", "head", [(z, y) for y, z in head], XL, STEEL, "frame", tone=0.72)


def lump(m, sid, bone, axis, pts, a0, a1, view):
    """🧱 A remnant of the mortar backfill stuck in the back of the frame profile, drawn in the views of `view` (f front, p plan) that show it once the door set stands free of pallet and transport frame."""
    m.extrude(sid, bone, axis, pts, a0, a1, MORTAR, "frame", role="detail")
    if "f" in view:
        m.front(sid, bone, [(z, y) for y, z in pts], a1, MORTAR, "frame", role="detail", order=0.01)
    if "p" in view:
        ys = [p[0] for p in pts]
        zs = [p[1] for p in pts]
        m.rect(sid, bone, (a0, a1, min(ys), max(ys), min(zs), max(zs)), MORTAR, "frame", role="detail", views="p", order=0.01)


def leaf_slabs(m, layered):
    """🚪 The rebated leaf: the 17 mm overlap in front of the frame face and the 37 mm body in the rebate."""
    lip = (XH + 0.0075, XL - 0.0075, LEAF_Y[0], LEAF_Y[1], FACE, FRONT)
    core = (XH + 0.0205, XL - 0.0205, LEAF_Y[0], CORE_Y1, FRONT, CORE_BACK)
    for sid, b in (("leaf-lip", lip), ("leaf-core", core)):
        m.box(sid, "leaf", b, STEEL, None, "member", sweep=True, paint="leaf")
        ref = {"id": f"th-{sid}", "of": sid, "region": "leaf"}
        if layered:
            ref["layer"] = "skin-pull"
        m.thermal.append(ref)
    if layered:
        wool = (core[0], core[1], core[2] + 0.001, core[3] - 0.001, FACE + 0.001, CORE_BACK - 0.001)
        p, q = loc("leaf", (wool[0], wool[2], wool[4])), loc("leaf", (wool[1], wool[3], wool[5]))
        m.thermal.append({"id": "th-leaf-wool", "kind": "box", "bone": "leaf", "material": WOOL, "role": "body", "tone": TONE[WOOL], "size": [r(abs(q[i] - p[i])) for i in range(3)], "transform": {"translation": [r((p[i] + q[i]) / 2) for i in range(3)]}, "region": "leaf", "layer": "core"})
        skin = (core[0], core[1], core[2], core[3], CORE_BACK - 0.001, CORE_BACK)
        p, q = loc("leaf", (skin[0], skin[2], skin[4])), loc("leaf", (skin[1], skin[3], skin[5]))
        m.thermal.append({"id": "th-leaf-skin-push", "kind": "box", "bone": "leaf", "material": STEEL, "role": "body", "tone": TONE[STEEL], "size": [r(abs(q[i] - p[i])) for i in range(3)], "transform": {"translation": [r((p[i] + q[i]) / 2) for i in range(3)]}, "region": "leaf", "layer": "skin-push"})


def sliver(m, sid, pa, pb, width=0.003, tone=0.45):
    """〰️ A scratch on the pull face as a thin closed quad that turns with the leaf."""
    (xa, ya), (xb, yb) = pa, pb
    n = math.hypot(xb - xa, yb - ya)
    nx, ny = -(yb - ya) / n * width / 2, (xb - xa) / n * width / 2
    m.poly(sid, "leaf", [(xa + nx, ya + ny), (xb + nx, yb + ny), (xb - nx, yb - ny), (xa - nx, ya - ny)], (0, 0, 0, 0, FACE - 0.0002, FACE), None, None, role="detail", tone=tone, views="e", sweep=True, order=0.02, pen=0.2)


def lever_views(m, side, z_root, z_grip):
    """🖐 The drawing of one lever as the L it is: the neck standing out of the leaf and the grip parallel to it, so that the plan keeps the gap between grip and leaf."""
    zs = sorted((z_root, z_grip))
    m.rect(f"lever-neck-{side}", "lever", (LEVER[0] - 0.0095, LEVER[0] + 0.0095, LEVER[1] - 0.0095, LEVER[1] + 0.0095, zs[0], zs[1]), PA, "hardware", sweep=True, order=0.04)
    m.rect(f"lever-grip-{side}", "lever", (LEVER[0] - 0.1295, LEVER[0] + 0.0095, LEVER[1] - 0.0095, LEVER[1] + 0.0095, z_grip - 0.0095, z_grip + 0.0095), PA, "hardware", sweep=True, order=0.04)


def parts_50():
    """🔍 1:50, smallest feature 7.5 mm: every board, the true frame section, hinges, closer linkage, lever set and the traces of use."""
    m = Model(50)
    pallet_boards(m, DECK, 0.3, (0.39, 0.39))
    rack_timbers(m)
    frame_profiles(m)
    for k, y in enumerate((Y0 + 0.35, Y0 + 0.86, Y0 + 1.41, Y0 + 1.80)):
        h = (0.11, 0.07, 0.13, 0.06)[k]
        lump(m, f"mortar-hinge-{k + 1}", "jamb-hinge", "x", [(y, Z0 + 0.002), (y + h, Z0 + 0.002), (y + h * 0.8, Z0 + 0.034), (y + h * 0.35, Z0 + 0.048), (y + 0.01, Z0 + 0.03)], XH - 0.018, XH, "p")
    for k, y in enumerate((Y0 + 0.22, Y0 + 1.12, Y0 + 1.63)):
        h = (0.09, 0.14, 0.08)[k]
        lump(m, f"mortar-lock-{k + 1}", "jamb-lock", "x", [(y, Z0 + 0.002), (y + h, Z0 + 0.002), (y + h * 0.7, Z0 + 0.04), (y + h * 0.3, Z0 + 0.05), (y + 0.012, Z0 + 0.026)], XL, XL + 0.02, "fp")
    for k, (x0, x1) in enumerate(((0.26, 0.37), (0.74, 0.82))):
        lump(m, f"mortar-head-{k + 1}", "head", "x", [(Y0 + 2.0, Z0 + 0.002), (Y0 + 2.022, Z0 + 0.004), (Y0 + 2.018, Z0 + 0.04), (Y0 + 2.0, Z0 + 0.05)], x0, x1, "fp")
    for k, y in enumerate(HINGE_REF):
        m.cylinder(f"hinge-knuckle-frame-{k + 1}", "jamb-hinge", (XH, y - 0.05, ZA), (0, 1, 0), 0.05, 0.009, ZINC, "hardware", "joint", member="leaf")
        m.box(f"hinge-lug-{k + 1}", "jamb-hinge", (XH - 0.009, XH + 0.005, y - 0.05, y, FRONT - 0.015, FRONT), ZINC, "hardware", "joint", member="leaf", views="")
        m.rect(f"hinge-frame-{k + 1}", "jamb-hinge", (XH - 0.009, XH + 0.009, y - 0.05, y, ZA - 0.009, FRONT), ZINC, "hardware", role="detail", tone=0.42, order=0.03)
        m.cylinder(f"hinge-knuckle-leaf-{k + 1}", "leaf", (XH, y, ZA), (0, 1, 0), 0.05, 0.009, ZINC, "hardware", "joint")
        m.box(f"hinge-flap-{k + 1}", "leaf", (XH + 0.005, XH + 0.040, y, y + 0.05, FACE - 0.008, FACE), ZINC, "hardware", "joint", views="")
        m.rect(f"hinge-leaf-{k + 1}", "leaf", (XH - 0.009, XH + 0.009, y, y + 0.05, ZA - 0.009, ZA + 0.009), ZINC, "hardware", role="detail", tone=0.42, sweep=True, order=0.03)
        m.rect(f"hinge-flap-{k + 1}", "leaf", (XH + 0.005, XH + 0.040, y, y + 0.05, FACE - 0.008, FACE), ZINC, "hardware", role="detail", tone=0.42, sweep=True, order=0.03)
    leaf_slabs(m, True)
    m.box("closer-body", "leaf", CLOSER, ALU, "hardware", "joint", member="closer-arm", sweep=True)
    m.cylinder("closer-spindle", "leaf", (SPINDLE[0], CLOSER[3], SPINDLE[2]), (0, 1, 0), 0.02, 0.011, ZINC, "hardware", "joint", member="closer-arm")
    m.rect("closer-spindle", "leaf", (SPINDLE[0] - 0.011, SPINDLE[0] + 0.011, CLOSER[3], CLOSER[3] + 0.02, SPINDLE[2] - 0.011, SPINDLE[2] + 0.011), ZINC, "hardware", role="detail", sweep=True, order=0.03)
    m.box("closer-shoe", "head", (SHOE[0] - 0.025, SHOE[0] + 0.025, Y0 + 1.994, Y0 + 2.026, FRONT - 0.030, FRONT), ZINC, "hardware", "joint", member="closer-link", role="detail")
    m.bar("closer-arm", "closer-arm", ARM_M + 0.024, 0.025, 0.008, 0.0, ZINC, "hardware", "member", start=-0.012)
    m.add({"id": "closer-elbow", "kind": "revolve", "bone": "closer-arm", "material": ZINC, "role": "body", "tone": TONE[ZINC], "profile": [[0, 0.006], [0.02, 0.006]], "axis": [0, 0, -1], "origin": [r(ARM_M), 0, 0.004]}, "hardware", "joint", "closer-link")
    m.cast("closer-arm", "closer-arm", ["closer-arm", "closer-elbow"], ZINC, "hardware")
    m.bar("closer-link", "closer-link", LINK_M + 0.02, 0.020, 0.008, 0.0, ZINC, "hardware", "member", start=-0.01)
    m.cast("closer-link", "closer-link", ["closer-link"], ZINC, "hardware", order=0.1)
    m.box("plate-pull", "leaf", PLATE_PULL, PA, "hardware", sweep=True)
    m.box("plate-push", "leaf", PLATE_PUSH, PA, "hardware", sweep=True)
    for side, z_plate, z_grip in (("pull", PLATE_PULL[4], GRIP_PULL), ("push", PLATE_PUSH[5], GRIP_PUSH)):
        m.capsule(f"lever-neck-{side}", "lever", (LEVER[0], LEVER[1], z_plate), (LEVER[0], LEVER[1], z_grip), 0.0095, PA, "hardware")
        m.capsule(f"lever-grip-{side}", "lever", (LEVER[0], LEVER[1], z_grip), (LEVER[0] - 0.12, LEVER[1], z_grip), 0.0095, PA, "hardware")
        lever_views(m, side, z_plate, z_grip)
    m.box("test-plate", "leaf", (XH + 0.0195, XH + 0.0205, Y0 + 1.45, Y0 + 1.555, Z0 - 0.009, Z0 + 0.017), ZINC, None, role="texture", texture=True, sweep=True, views="efp")
    m.box("sign-remnant", "leaf", (0.50, 0.70, Y0 + 1.55, Y0 + 1.62, FACE - 0.0005, FACE), STEEL, None, role="texture", tone=0.93, texture=True, views="")
    m.poly("sign-remnant", "leaf", [(0.50, Y0 + 1.55), (0.70, Y0 + 1.55), (0.70, Y0 + 1.62), (0.63, Y0 + 1.62), (0.60, Y0 + 1.60), (0.56, Y0 + 1.615), (0.50, Y0 + 1.59)], (0, 0, 0, 0, FACE - 0.0005, FACE), None, None, role="detail", tone=0.93, sweep=True, order=0.02, pen=0.2)
    for k, (pa, pb) in enumerate((((0.30, Y0 + 0.22), (0.52, Y0 + 0.31)), ((0.44, Y0 + 0.12), (0.83, Y0 + 0.16)), ((0.70, Y0 + 0.36), (0.92, Y0 + 0.52)), ((0.86, Y0 + 0.98), (0.98, Y0 + 0.90)), ((0.22, Y0 + 1.20), (0.31, Y0 + 1.02)))):
        sliver(m, f"scratch-{k + 1}", pa, pb)
    m.poly("rust-edge", "leaf", [(0.16, LEAF_Y[0]), (1.05, LEAF_Y[0]), (1.05, LEAF_Y[0] + 0.012), (0.82, LEAF_Y[0] + 0.03), (0.61, LEAF_Y[0] + 0.014), (0.40, LEAF_Y[0] + 0.036), (0.16, LEAF_Y[0] + 0.01)], (0, 0, 0, 0, FACE - 0.0002, FACE), None, None, role="detail", tone=0.4, sweep=True, order=0.02, pen=0.2)
    for k, (x, y) in enumerate(((0.93, Y0 + 1.80), (0.985, Y0 + 1.80), (0.93, Y0 + 1.855), (0.985, Y0 + 1.855))):
        u, v, _ = loc("leaf", (x, y, ZA))
        m.ev.append(m.shape(f"old-fixing-hole-{k + 1}", "leaf", {"kind": "ellipse", "cx": u, "cy": v, "rx": 0.004, "ry": 0.004}, "detail", 10 * (0.5 - FACE) + 0.02, True, 0.2, None, None, penMm=0.2, solid={"kind": "extruded", "sweep": "w", "z0": r(FACE - 0.0002), "z1": r(FACE)}))
    u, v, _ = loc("leaf", (LEVER[0], LEVER[1] - 0.072, ZA))
    m.ev.append(m.shape("key-cylinder", "leaf", {"kind": "ellipse", "cx": u, "cy": v, "rx": 0.0085, "ry": 0.0085}, "detail", 10 * (0.5 - PLATE_PULL[4]) + 0.05, True, 0.5, ZINC, "hardware", solid={"kind": "extruded", "sweep": "w", "z0": r(PLATE_PULL[4] - 0.0002), "z1": r(PLATE_PULL[4])}))
    m.support(0.0075)
    return m


def parts_100():
    """🔍 1:100, smallest feature 15 mm: boards and frame section stay, each hinge is one block, the closer arms are 15 mm bars, plates and traces go."""
    m = Model(100)
    pallet_boards(m, [(-0.4, -0.2565), (-0.2135, -0.1135), (-0.0705, 0.0705), (0.1135, 0.2135), (0.2565, 0.4)], 0.13, (0.25, 0.13), 0.13)
    rack_timbers(m, cleat_pen=0.18)
    frame_profiles(m)
    lump(m, "mortar-hinge", "jamb-hinge", "x", [(Y0 + 1.32, Z0 + 0.002), (Y0 + 1.52, Z0 + 0.002), (Y0 + 1.47, Z0 + 0.04), (Y0 + 1.36, Z0 + 0.048)], XH - 0.02, XH, "p")
    lump(m, "mortar-lock", "jamb-lock", "x", [(Y0 + 1.08, Z0 + 0.002), (Y0 + 1.28, Z0 + 0.002), (Y0 + 1.22, Z0 + 0.042), (Y0 + 1.11, Z0 + 0.05)], XL, XL + 0.02, "fp")
    for k, y in enumerate(HINGE_REF):
        m.box(f"hinge-{k + 1}", "jamb-hinge", (XH - 0.009, XH + 0.011, y - 0.05, y + 0.05, ZA - 0.011, FRONT), ZINC, "hardware", "joint", member="leaf", role="detail")
    leaf_slabs(m, False)
    m.box("closer-body", "leaf", CLOSER, ALU, "hardware", "joint", member="closer-arm", sweep=True)
    m.box("closer-shoe", "head", (SHOE[0] - 0.025, SHOE[0] + 0.025, Y0 + 1.987, Y0 + 2.026, FRONT - 0.030, FRONT), ZINC, "hardware", "joint", member="closer-link", role="detail")
    m.bar("closer-arm", "closer-arm", ARM_M + 0.024, 0.025, 0.016, 0.008, ZINC, "hardware", "member", start=-0.012)
    m.cast("closer-arm", "closer-arm", ["closer-arm"], ZINC, "hardware")
    m.bar("closer-link", "closer-link", LINK_M + 0.02, 0.020, 0.015, 0.0045, ZINC, "hardware", "member", start=-0.01)
    m.cast("closer-link", "closer-link", ["closer-link"], ZINC, "hardware", order=0.1)
    for side, z_face, z_grip in (("pull", FACE, GRIP_PULL), ("push", CORE_BACK, GRIP_PUSH)):
        m.capsule(f"lever-neck-{side}", "lever", (LEVER[0], LEVER[1], z_face), (LEVER[0], LEVER[1], z_grip), 0.0095, PA, "hardware")
        m.capsule(f"lever-grip-{side}", "lever", (LEVER[0], LEVER[1], z_grip), (LEVER[0] - 0.12, LEVER[1], z_grip), 0.0095, PA, "hardware")
        lever_views(m, side, z_face, z_grip)
    sliver(m, "scratch-1", (0.44, Y0 + 0.12), (0.83, Y0 + 0.16), 0.006)
    sliver(m, "scratch-2", (0.30, Y0 + 0.22), (0.52, Y0 + 0.31), 0.006)
    m.support(0.015)
    return m


def parts_200():
    """🔍 1:200, smallest feature 30 mm: the pallet is a deck on nine blocks, the frame a plain portal, the leaf one slab with closer, arms and lever as 30 mm bars."""
    m = Model(200)
    m.box("deck", "pallet", (0, 1.2, 0.100, Y0, -0.4, 0.4), PALLET, "pallet", "member")
    for k, (z0, z1) in enumerate(RUNS):
        m.box(f"blocks-{k + 1}", "pallet", (0.0, 0.145, 0.0, 0.100, z0, z1), PALLET, "pallet", "member", tone=0.52, views="", repeat={"count": 3, "translation": [0.5275, 0, 0]})
        for n, (x0, x1) in enumerate(CROSS):
            m.rect(f"blocks-{k + 1}-{n + 1}", "pallet", (x0, x1, 0.0, 0.100, z0, z1), PALLET, "pallet", tone=0.52, views="e" if n < 2 else "ef")
    rack_timbers(m, cleats=False)
    for bone, x0, x1 in (("jamb-hinge", XH - 0.034, XH + 0.042), ("jamb-lock", XL - 0.042, XL + 0.034)):
        m.box(bone, bone, (x0, x1, Y0, Y0 + 1.958, FRONT, BACK), STEEL, "frame", "member", tone=0.72)
    m.box("head", "head", (XH - 0.034, XL + 0.034, Y0 + 1.958, TOP, FRONT, BACK), STEEL, "frame", "member", tone=0.72)
    m.box("leaf", "leaf", (XH + 0.0075, XL - 0.0075, LEAF_Y[0], LEAF_Y[1], FACE, CORE_BACK), STEEL, "leaf", "member", sweep=True)
    m.box("closer-body", "leaf", CLOSER, ALU, "hardware", "joint", member="closer-arm", sweep=True)
    m.bar("closer-arm", "closer-arm", ARM_M + 0.03, 0.03, 0.03, 0.001, ZINC, "hardware", "member", start=-0.015)
    m.cast("closer-arm", "closer-arm", ["closer-arm"], ZINC, "hardware")
    m.bar("closer-link", "closer-link", LINK_M + 0.04, 0.03, 0.03, -0.017, ZINC, "hardware", "member", start=-0.015)
    m.cast("closer-link", "closer-link", ["closer-link"], ZINC, "hardware", order=0.1)
    for side, b in (("pull", (LEVER[0] - 0.125, LEVER[0] + 0.01, LEVER[1] - 0.015, LEVER[1] + 0.015, FACE - 0.07, FACE)), ("push", (LEVER[0] - 0.125, LEVER[0] + 0.01, LEVER[1] - 0.015, LEVER[1] + 0.015, CORE_BACK, CORE_BACK + 0.07))):
        m.box(f"lever-{side}", "lever", b, PA, "hardware", sweep=True)
    m.support(0.03)
    return m


def parts_500():
    """🔍 1:500, smallest feature 75 mm: a pallet block, the transport frame widened to 75 mm timbers and the door set as a 76 mm portal with a 75 mm leaf slab."""
    m = Model(500)
    m.box("pallet", "pallet", (0, 1.2, 0, Y0, -0.4, 0.4), PALLET, "pallet", "member")
    for k, (x0, x1) in enumerate(((0.005, 0.080), (1.120, 1.195))):
        m.box(f"post-{k + 1}", "rack", (x0, x1, Y0, 2.25, 0.003, 0.083), SAWN, "transport-frame", "member")
    m.box("rail-top", "rack", (0.080, 1.120, 2.17, 2.25, 0.003, 0.078), SAWN, "transport-frame", "member", tone=0.7)
    for k, (x0, x1) in enumerate(((0.080, 0.155), (1.045, 1.120))):
        m.extrude(f"brace-{k + 1}", "rack", "x", BRACE_YZ, x0, x1, SAWN, "transport-frame", "member", tone=0.68)
        m.rect(f"brace-{k + 1}", "rack", (x0, x1, Y0, 1.5, 0.003, 0.382), SAWN, "transport-frame", tone=0.68, views="ep")
        m.front(f"brace-{k + 1}", "rack", [(z, y) for y, z in BRACE_YZ], x1, SAWN, "transport-frame", tone=0.68)
    front = BACK - 0.075
    for bone, x0, x1 in (("jamb-hinge", XH - 0.043, XH + 0.042), ("jamb-lock", XL - 0.042, XL + 0.043)):
        m.box(bone, bone, (x0, x1, Y0, Y0 + 1.958, front, BACK), STEEL, "frame", "member", tone=0.72)
    m.box("head", "head", (XH - 0.043, XL + 0.043, Y0 + 1.958, TOP, front, BACK), STEEL, "frame", "member", tone=0.72)
    m.box("leaf", "leaf", (XH + 0.042, XL - 0.042, Y0, Y0 + 1.958, front, BACK), STEEL, "leaf", "member", sweep=True)
    m.box("closer", "leaf", (CLOSER[0], SHOE[0] + 0.025, Y0 + 1.90, Y0 + 1.99, front - 0.19, front), ALU, "hardware", "joint", member="closer-arm", sweep=True)
    for bone, length, width, start in (("closer-arm", ARM_M + 0.024, 0.025, -0.012), ("closer-link", LINK_M + 0.035, 0.020, -0.01)):
        m.struct.append({"id": f"st-{bone}", "kind": "box", "bone": bone, "material": ZINC, "role": "body", "tone": TONE[ZINC], "size": [r(length), width, 0.008], "transform": {"translation": [r(start + length / 2), 0, 0]}, "slender": True, "member": bone, "part": "member"})
    m.support(0.075)
    return m


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}

MASS = {
    "pallet": (22.1, (0.6, 0.085, 0.0), "en-13698-1"),
    "rack": (17.0, (0.6, 1.25, 0.07), "en-338"),
    "jamb-hinge": (7.0, (XH + 0.004, Y0 + 0.99, Z0 + 0.015), "din-18111-1"),
    "jamb-lock": (6.7, (XL - 0.004, Y0 + 0.99, Z0 + 0.015), "din-18111-1"),
    "head": (3.7, (0.6, Y0 + 2.0, Z0 + 0.015), "din-18111-1"),
    "leaf": (53.9, (0.595, Y0 + 1.03, Z0 - 0.006), "din-18082-1"),
    "lever": (0.7, (LEVER[0] - 0.04, LEVER[1], Z0 - 0.005), "din-18273"),
    "closer-arm": (0.35, ((SPINDLE[0] + ELBOW[0]) / 2, SPINDLE[1], (SPINDLE[2] + ELBOW[2]) / 2), "en-1154"),
    "closer-link": (0.25, ((SHOE[0] + ELBOW[0]) / 2, SHOE[1], (SHOE[2] + ELBOW[2]) / 2), "en-1154"),
}
TOTAL_KG = round(sum(v[0] for v in MASS.values()), 1)
DOOR_KG = round(TOTAL_KG - MASS["pallet"][0] - MASS["rack"][0], 1)
SECTIONS = {
    "pallet": (0.0216, 2.2e-5, 0.09, PALLET, T("Deck and runner boards of the pallet acting together (nailed, 30 percent composite)", "Deck- und Kufenbretter der Palette im Verbund (genagelt, 30 Prozent Verbundwirkung)")),
    "rack": (0.0032, 1.707e-6, 0.04, SAWN, T("Top rail 40 x 80 mm, softwood C24", "Oberer Riegel 40 x 80 mm, Nadelholz C24")),
    "jamb-hinge": (3.9e-4, 2.6e-7, 0.046, STEEL, T("Corner frame profile, 2 mm sheet, developed width 195 mm", "Eckzargenprofil, 2 mm Blech, Abwicklung 195 mm")),
    "jamb-lock": (3.9e-4, 2.6e-7, 0.046, STEEL, T("Corner frame profile, 2 mm sheet, developed width 195 mm", "Eckzargenprofil, 2 mm Blech, Abwicklung 195 mm")),
    "head": (3.9e-4, 2.6e-7, 0.046, STEEL, T("Corner frame profile, 2 mm sheet, developed width 195 mm", "Eckzargenprofil, 2 mm Blech, Abwicklung 195 mm")),
    "leaf": (1.97e-3, 1.59e-4, 0.4925, STEEL, T("Two 1 mm skins 985 mm wide acting as a plate in its plane", "Zwei 1-mm-Deckbleche von 985 mm Breite als Scheibe in ihrer Ebene")),
    "closer-arm": (2.0e-4, 1.04e-8, 0.0125, ZINC, T("Flat steel 25 x 8 mm", "Flachstahl 25 x 8 mm")),
    "closer-link": (1.6e-4, 5.3e-9, 0.01, ZINC, T("Flat steel 20 x 8 mm", "Flachstahl 20 x 8 mm")),
}


def bone_json(b):
    """🦴 One bone with its mass and member section."""
    out = {"id": b["id"], "parent": b["parent"], "title": b["title"], "x": r(b["x"]), "y": r(b["y"])}
    if b["z"]:
        out["z"] = r(b["z"])
    out["angleDeg"] = b["angleDeg"]
    for key in ("abductionDeg", "twistDeg"):
        if key in b:
            out[key] = b[key]
    out.update({"lengthM": b["lengthM"], "joint": b["joint"]})
    if b["id"] in MASS:
        kg, p, ref = MASS[b["id"]]
        u, v, _ = loc(b["id"], p)
        out["mass"] = {"kg": kg, "comX": round(u, 4), "comY": round(v, 4), "distribution": "point", "source": "authored-estimate", "reference": ref}
    if b["id"] in SECTIONS:
        a, i, c, mat, title = SECTIONS[b["id"]]
        out["section"] = {"areaM2": a, "secondMomentM4": i, "extremeFibreM": c, "material": mat, "title": title}
    return out


def anchor(aid, bone, p, kind, title, **extra):
    """📍 An anchor at a world point of the rest pose."""
    u, v, w = loc(bone, p)
    out = {"id": aid, "bone": bone, "x": u, "y": v, "z": w, "kind": kind, "title": title}
    out.update(extra)
    return out


ANCHORS = [
    anchor("pallet-floor", "pallet", (0.6, 0.0, 0.0), "contact", T("Pallet runners on the yard floor", "Palettenkufen auf dem Hallenboden"), support="contact", normalDeg=90, footprintLengthM=1.2, footprintWidthM=0.8, frictionCoefficient=0.5),
    anchor("foot-hinge", "jamb-hinge", (XH + 0.004, Y0, Z0 + 0.019), "contact", T("Foot of the hinge jamb on its base", "Fuß des Bandholms auf seiner Unterlage"), support="contact", normalDeg=90, footprintLengthM=0.076, footprintWidthM=0.068, frictionCoefficient=0.4),
    anchor("foot-lock", "jamb-lock", (XL - 0.004, Y0, Z0 + 0.019), "contact", T("Foot of the lock jamb on its base", "Fuß des Schlossholms auf seiner Unterlage"), support="contact", normalDeg=90, footprintLengthM=0.076, footprintWidthM=0.068, frictionCoefficient=0.4),
    anchor("grip-hinge", "jamb-hinge", (XH - 0.034, Y0 + 0.75, Z0 + 0.019), "support", T("First fitter's hands on the hinge jamb", "Hände des ersten Monteurs am Bandholm"), support="pin", footprintLengthM=0.1, footprintWidthM=0.07),
    anchor("grip-lock", "jamb-lock", (XL + 0.034, Y0 + 0.75, Z0 + 0.019), "support", T("Second fitter's hands on the lock jamb", "Hände des zweiten Monteurs am Schlossholm"), support="pin", footprintLengthM=0.1, footprintWidthM=0.07),
    anchor("wall-anchor-hinge", "jamb-hinge", (XH - 0.017, Y0 + 1.80, Z0 + 0.026), "support", T("Upper wall anchor of the hinge jamb in the mortar backfill", "Oberer Maueranker des Bandholms in der Mörtelhinterfüllung"), support="pin", footprintLengthM=0.03, footprintWidthM=0.03),
    anchor("wall-anchor-lock", "jamb-lock", (XL + 0.017, Y0 + 1.80, Z0 + 0.026), "support", T("Upper wall anchor of the lock jamb in the mortar backfill", "Oberer Maueranker des Schlossholms in der Mörtelhinterfüllung"), support="roller", normalDeg=0, footprintLengthM=0.03, footprintWidthM=0.03),
    anchor("hinge-lower", "leaf", (XH, HINGE_REF[0], ZA), "attachment", T("Lower hinge, carries the leaf", "Unteres Band, trägt das Türblatt")),
    anchor("hinge-upper", "leaf", (XH, HINGE_REF[1], ZA), "attachment", T("Upper hinge, holds the leaf against tipping", "Oberes Band, hält das Türblatt gegen Kippen")),
    anchor("lever-grip", "lever", (LEVER[0] - 0.08, LEVER[1], GRIP_PULL), "load", T("Hand on the pull-side lever", "Hand am Drücker der Bandseite")),
    anchor("closer-shoe", "head", SHOE, "attachment", T("Shoe of the closer link on the frame head", "Lagerbock des Schließergestänges am Zargenkopf")),
]

AREA = {"leaf": 4.17, "frame": 1.5, "hardware": 0.177, "pallet": 3.14, "transport-frame": 2.2}


def layer(lid, title, kind, material, t):
    """🧶 One layer: resistance t/λ and its heat capacity."""
    m = next(x for x in MATERIALS if x["id"] == material)
    return {"id": lid, "title": title, "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": round(t / m["conductivityWmK"], 6), "heatCapacityJM2K": round(m["densityKgM3"] * m["specificHeatJKgK"] * t, 1), "source": "literature", "reference": "iso-10456"}


REGIONS = [
    {"id": "leaf", "title": T("Door leaf: two sheet-steel skins around the mineral wool core", "Türblatt: zwei Stahlblech-Deckbleche um die Mineralwolleinlage"), "kind": "surface", "model": "passive", "material": STEEL, "areaM2": AREA["leaf"], "characteristicLengthM": 1.985, "geometry": "vertical-plate", "skyViewFactor": 0.4,
     "layers": [layer("skin-push", T("Push-side skin, sheet steel 1 mm", "Deckblech der Gegenbandseite, Stahlblech 1 mm"), "metal", STEEL, 0.001), layer("core", T("Mineral wool board 52 mm", "Mineralwollplatte 52 mm"), "insulation", WOOL, 0.052), layer("skin-pull", T("Pull-side skin, sheet steel 1 mm", "Deckblech der Bandseite, Stahlblech 1 mm"), "metal", STEEL, 0.001)],
     "heatCapacityJM2K": 3611.0, "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": "din-18082-1"},
    {"id": "frame", "title": T("Corner frame of 2 mm sheet steel with mortar remnants in its back", "Eckzarge aus 2 mm Stahlblech mit Mörtelresten im Rücken"), "kind": "surface", "model": "passive", "material": STEEL, "areaM2": AREA["frame"], "characteristicLengthM": 0.076, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [layer("frame-sheet", T("Sheet steel 2 mm", "Stahlblech 2 mm"), "metal", STEEL, 0.002)], "heatCapacityJM2K": 7222.0, "source": "authored-estimate", "reference": "din-18111-1"},
    {"id": "hardware", "title": T("Overhead closer with arms and shoe, hinges and lever set", "Obentürschließer mit Gestänge und Lagerbock, Bänder und Drückergarnitur"), "kind": "surface", "model": "passive", "material": ALU, "areaM2": AREA["hardware"], "characteristicLengthM": 0.06, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 19000.0, "source": "authored-estimate", "reference": "en-1154"},
    {"id": "pallet", "title": T("Boards and blocks of the exchange pallet", "Bretter und Klötze der Tauschpalette"), "kind": "surface", "model": "passive", "material": PALLET, "areaM2": AREA["pallet"], "characteristicLengthM": 0.8, "geometry": "horizontal-plate-up", "skyViewFactor": 0.3, "layers": [layer("pallet-board", T("Softwood board 22 mm", "Nadelholzbrett 22 mm"), "timber", PALLET, 0.022)], "heatCapacityJM2K": 17248.0, "source": "literature", "reference": "en-13698-1"},
    {"id": "transport-frame", "title": T("Posts, rails, braces and cleats of the transport frame", "Pfosten, Riegel, Streben und Knaggen des Transportgestells"), "kind": "surface", "model": "passive", "material": SAWN, "areaM2": AREA["transport-frame"], "characteristicLengthM": 0.08, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [layer("frame-timber", T("Softwood 60 mm", "Nadelholz 60 mm"), "timber", SAWN, 0.06)], "heatCapacityJM2K": 45120.0, "source": "literature", "reference": "en-338"},
]
REGION_IDS = [g["id"] for g in REGIONS]


def binding(sun=0.1, frame=None, pallet=None):
    """🌡 The thermal binding of a pose: every region, no emitters."""
    regions = {g: {"exposedFraction": 1.0, "sunlitFraction": sun} for g in REGION_IDS}
    regions["pallet"] = pallet or {"exposedFraction": 0.9, "sunlitFraction": sun / 2, "contact": {"fraction": 0.1, "tempC": 12}}
    if frame:
        regions["frame"] = frame
    return {"regions": regions, "emitters": {}}


WALL = {"exposedFraction": 0.5, "sunlitFraction": 0.0, "contact": {"fraction": 0.5, "tempC": 18}}
REINSTALLED = swing(0)
OPEN = swing(90)
HOLD_N = 17.0
POSES = [
    {"id": "stored", "title": T("Stored on a pallet in its transport frame", "Auf der Palette im Transportgestell gelagert"), "description": T("The dismantled door set stands upright and closed on an exchange pallet: the jamb feet on the deck behind two toe cleats, the frame back screwed to the rails of a timber transport frame through its old anchor holes, the closer arm folded, mortar of the old backfill still in the profile.", "Das ausgebaute Türelement steht aufrecht und geschlossen auf einer Tauschpalette: die Holmfüße auf dem Deck hinter zwei Knaggen, der Zargenrücken durch die alten Ankerlöcher an die Riegel eines hölzernen Transportgestells geschraubt, das Schließergestänge eingeklappt, Mörtel der alten Hinterfüllung noch im Profil."), "bones": {}, "ground": "authored", "contacts": ["pallet-floor", "foot-hinge", "foot-lock"], "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Carried out of the transport frame by two fitters", "Von zwei Monteuren aus dem Transportgestell getragen"), "description": T(f"Unscrewed from the rails, the {DOOR_KG} kg door set is lifted 0.15 m over the toe cleats by two fitters at the jambs and carried 0.45 m hinge edge first along the pallet; pallet and transport frame stay where they are.", f"Von den Riegeln gelöst, heben zwei Monteure das {str(DOOR_KG).replace('.', ',')} kg schwere Türelement an den Holmen 0,15 m über die Knaggen und tragen es 0,45 m mit der Bandkante voran längs der Palette; Palette und Transportgestell bleiben stehen."), "bones": {"hoist": {"dy": 0.15}, "travel": {"dx": -0.45}}, "ground": "authored", "contacts": ["pallet-floor", "grip-hinge", "grip-lock"], "thermal": binding(), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled, closed and latched", "Wieder eingebaut, geschlossen und eingefallen"), "description": T("Set 1.9 m beside the pallet into a wall opening of 1.0 x 2.0 m: the corner frame anchored and backfilled again, the leaf closed on its two hinges, the latch engaged; the empty pallet and transport frame stand beside it.", "1,9 m neben der Palette in eine Wandöffnung von 1,0 x 2,0 m gesetzt: die Eckzarge wieder verankert und hinterfüllt, das Türblatt an seinen zwei Bändern geschlossen, die Falle eingerastet; die leere Palette mit dem Transportgestell steht daneben."), "bones": REINSTALLED, "ground": "authored", "contacts": ["pallet-floor", "foot-hinge", "foot-lock", "wall-anchor-hinge", "wall-anchor-lock"], "thermal": binding(sun=0.0, frame=WALL), "loads": []},
    {"id": "reinstalled-open", "title": T("Reinstalled, held open at 90 degrees", "Wieder eingebaut, bei 90 Grad offen gehalten"), "description": T(f"A hand on the pull-side lever holds the leaf open at 90 degrees against the closing moment of the overhead closer (about 16 Nm at this angle, {HOLD_N:.0f} N at the lever); main arm and link have unfolded between the spindle on the leaf and the shoe on the frame head.", f"Eine Hand am Drücker der Bandseite hält das Türblatt bei 90 Grad gegen das Schließmoment des Obentürschließers offen (etwa 16 Nm in dieser Stellung, {HOLD_N:.0f} N am Drücker); Hauptarm und Gelenkarm haben sich zwischen der Achse am Türblatt und dem Lagerbock am Zargenkopf gestreckt."), "bones": OPEN, "ground": "authored", "contacts": ["pallet-floor", "foot-hinge", "foot-lock", "wall-anchor-hinge", "wall-anchor-lock"], "thermal": binding(sun=0.0, frame=WALL),
     "loads": [{"id": "hand-on-lever", "kind": "occupant", "title": T(f"Hand holding the leaf against the closer, {HOLD_N:.0f} N", f"Hand hält das Türblatt gegen den Schließer, {HOLD_N:.0f} N"), "anchor": "lever-grip", "fxN": -HOLD_N, "fyN": 0, "source": "literature", "reference": "en-1154"}]},
]


def cycle():
    """🔁 The keys of the swing clip: lever down, open to 90 degrees, held, closed by the closer in a fast sweep and a slow latching phase."""
    table = [(0.0, 0, 0), (0.4, 0, 30), (0.8, 4, 30), (1.2, 15, 12), (1.6, 30, 0), (2.0, 48, 0), (2.4, 66, 0), (2.8, 81, 0), (3.2, 90, 0), (4.0, 90, 0), (4.5, 78, 0), (5.0, 62, 0), (5.5, 45, 0), (6.0, 29, 0), (6.5, 16, 0), (7.0, 8, 0), (7.6, 3, 0), (8.2, 0, 0), (9.0, 0, 0)]
    keys = []
    for t, theta, press in table:
        bones = swing(theta)
        if press:
            bones = {**bones, "lever": {"angleDeg": press}}
        keys.append({"t": t, "pose": "reinstalled", "ease": "linear", "bones": {k: v for k, v in bones.items() if k not in ("travel", "hoist")}})
    return keys


CLIPS = [
    {"id": "lift", "title": T("Lift out of the transport frame", "Aus dem Transportgestell heben"), "description": T("Two fitters take the jambs, lift the door set 0.15 m over the toe cleats and carry it 0.45 m hinge edge first along the pallet; pallet and transport frame stay behind.", "Zwei Monteure fassen die Holme, heben das Türelement 0,15 m über die Knaggen und tragen es 0,45 m mit der Bandkante voran längs der Palette; Palette und Transportgestell bleiben zurück."), "durationS": 7.0, "fps": 25, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.0, "pose": "stored", "ease": "smooth"}, {"t": 3.0, "pose": "lifted", "ease": "smooth", "bones": {"travel": {"dx": 0}}}, {"t": 6.0, "pose": "lifted", "ease": "smooth"}, {"t": 7.0, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": "pallet-floor", "fromS": 0, "toS": 7.0}, {"anchor": "foot-hinge", "fromS": 0, "toS": 1.0}, {"anchor": "foot-lock", "fromS": 0, "toS": 1.0}, {"anchor": "grip-hinge", "fromS": 1.0, "toS": 7.0}, {"anchor": "grip-lock", "fromS": 1.0, "toS": 7.0}],
     "phases": [{"id": "take-hold", "fromS": 0, "toS": 1.0, "title": T("Taking hold", "Anfassen")}, {"id": "lift", "fromS": 1.0, "toS": 3.0, "title": T("Lifting over the cleats", "Über die Knaggen heben")}, {"id": "carry", "fromS": 3.0, "toS": 7.0, "title": T("Carrying along the pallet", "Längs der Palette tragen")}],
     "events": [{"t": 1.0, "kind": "contact-off", "title": T("Jamb feet leave the deck", "Holmfüße verlassen das Deck"), "target": "foot-hinge"}, {"t": 1.0, "kind": "contact-on", "title": T("Hands take the load", "Hände übernehmen die Last"), "target": "grip-hinge"}, {"t": 3.0, "kind": "motion", "title": T("Clear of the cleats", "Frei von den Knaggen")}],
     "tracks": []},
    {"id": "swing-and-self-close", "title": T("Open, release, self-close", "Öffnen, loslassen, selbst schließen"), "description": T("Reinstalled: the lever goes down, the leaf swings to 90 degrees and is held for a moment; released, the overhead closer brings it back in a damped sweep and slows it over the last degrees until the latch falls in.", "Wieder eingebaut: der Drücker geht nach unten, das Türblatt schwingt auf 90 Grad und wird kurz gehalten; losgelassen führt der Obentürschließer es gedämpft zurück und bremst es auf den letzten Graden, bis die Falle einfällt."), "durationS": 9.0, "fps": 25, "loop": True, "rootMotion": "none",
     "keys": cycle(),
     "contacts": [{"anchor": a, "fromS": 0, "toS": 9.0} for a in ("pallet-floor", "foot-hinge", "foot-lock", "wall-anchor-hinge", "wall-anchor-lock")],
     "phases": [{"id": "opening", "fromS": 0, "toS": 3.2, "title": T("Opening", "Öffnen")}, {"id": "held", "fromS": 3.2, "toS": 4.0, "title": T("Held open", "Offen gehalten")}, {"id": "closing", "fromS": 4.0, "toS": 7.0, "title": T("Closing sweep", "Schließlauf")}, {"id": "latching", "fromS": 7.0, "toS": 9.0, "title": T("Latching", "Endschlag")}],
     "events": [{"t": 0.4, "kind": "motion", "title": T("Lever down, latch withdrawn", "Drücker unten, Falle zurückgezogen"), "target": "lever"}, {"t": 3.2, "kind": "motion", "title": T("Open at 90 degrees", "Bei 90 Grad offen"), "target": "leaf"}, {"t": 4.0, "kind": "motion", "title": T("Released: the closer takes over", "Losgelassen: der Schließer übernimmt"), "target": "closer-arm"}, {"t": 8.2, "kind": "motion", "title": T("Latch falls in", "Falle fällt ein"), "target": "leaf"}],
     "tracks": []},
]

REFERENCES = [
    {"id": "din-18082-1", "citation": "DIN 18082-1:1991-12 Feuerschutzabschlüsse; Stahltüren T 30-1; Bauart A (single-leaf steel fire doors for structural openings from 750 x 1750 mm to 1000 x 2000 mm: rebated leaf 54 mm thick of sheet steel at least 1 mm with a mineral fibre board infill, corner or wrap-around frame of 2 mm sheet, two hinges of which one may be a spring hinge, or a door closer, mortise lock and lever set)."},
    {"id": "din-4102-5", "citation": "DIN 4102-5:1977-09 Brandverhalten von Baustoffen und Bauteilen; Feuerschutzabschlüsse, Abschlüsse in Fahrschachtwänden und gegen Feuer widerstandsfähige Verglasungen (fire resistance class T 30: 30 minutes, self-closing, permanent marking plate on the leaf)."},
    {"id": "din-18093", "citation": "DIN 18093:1987-06 Feuerschutzabschlüsse; Einbau von Feuerschutztüren in massive Wände aus Mauerwerk oder Beton; Lage und Form der Verankerungsmittel sowie der Hinterfüllung (wall anchors of the frame and full mortar backfill of the frame profile)."},
    {"id": "din-18101", "citation": "DIN 18101:1985-01 Türen; Türen für den Wohnungsbau; Türblattgrößen, Bandsitz und Schloßsitz; gegenseitige Abhängigkeit der Maße (structural opening 1000 x 2000 mm: frame rebate 966 x 1983 mm, rebated leaf 985 x 1985 mm, upper hinge reference line 241 mm below the frame rebate, 1435 mm between the hinge reference lines, lever 1050 mm above the finished floor)."},
    {"id": "din-18111-1", "citation": "DIN 18111-1:1985-01 Türzargen; Stahlzargen; Standardzargen für gefälzte Türen (profile geometry of steel frames: face, rebate, stop and reveal leg; sheet thickness 1.5 to 2 mm), used for the section type of the corner frame."},
    {"id": "din-18273", "citation": "DIN 18273:1997-12 Baubeschläge; Türdrückergarnituren für Feuerschutztüren und Rauchschutztüren; Begriffe, Maße, Anforderungen und Prüfungen (lever sets with a steel core, 9 mm spindle, levers returned towards the leaf)."},
    {"id": "en-1154", "citation": "EN 1154:1996 + A1:2002 Building hardware - Controlled door closing devices - Requirements and test methods (closer size 4 for leaves up to 1100 mm and 80 kg: closing moment 26 to under 37 Nm between 0 and 4 degrees, at least 9 Nm at any other angle, opening moment at most 62 Nm; closing time from 90 degrees adjustable to 3 s or less up to 20 s or more)."},
    {"id": "en-1634-1", "citation": "EN 1634-1:2014+A1:2018 Fire resistance and smoke control tests for door and shutter assemblies, openable windows and elements of building hardware - Part 1: Fire resistance test for door and shutter assemblies and openable windows (context of the classification of a reused door: the approval is bound to the tested assembly of leaf, frame, closer and lever set)."},
    {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification - Part 1: Construction specification for 800 mm x 1200 mm flat wooden pallets (five deck boards 145/100 x 22 mm, three cross boards 145 x 22 mm, nine blocks 78 mm high, three bottom boards; height 144 mm, mass 20 to 25 kg)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber - Strength classes (C24: bending strength 24 N/mm2, mean modulus of elasticity 11 000 N/mm2, mean density 420 kg/m3; air-dry softwood of the yard taken as 470 to 490 kg/m3)."},
    {"id": "iso-10456", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (steel 7800 kg/m3, 50 W/mK, 450 J/kgK; mineral wool 0.040 W/mK, 1030 J/kgK; softwood 500 kg/m3, 0.13 W/mK, 1600 J/kgK; cement mortar 1800 kg/m3, 1.0 W/mK, 1000 J/kgK; polyamide 0.25 W/mK, 1600 J/kgK)."},
    {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads for buildings (steel 78.5 kN/m3, softwood 4.2 to 5 kN/m3, cement mortar 19 to 23 kN/m3)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity of paints about 0.9, of zinc-plated and weathered galvanised steel 0.23 to 0.28, of aluminium paint 0.4 to 0.6; solar absorptance of white paint 0.2 to 0.3, of grey and soiled paint 0.5 and more)."},
    {"id": "component-exchange-practice", "citation": "Catalogue-typical single-leaf T30-1 steel fire doors of German manufacture 1985-2000 (structural opening 1000 x 2000 mm, clear passage about 916 x 1958 mm, frame outer size about 1068 x 2034 mm, leaf about 25 kg/m2, overhead closer with scissor arm) and the intake practice of component exchanges (Bauteilbörsen): door sets are dismantled with their frame, kept closed and upright on a pallet in a timber frame, the approval plate left on the leaf; no brand data used."},
]


def decisions(s):
    """📝 The bilingual design decisions of the 2D representation of 1:s."""
    return {
        50: dict(
            silhouette=T("Full construction at 24 x 45 mm: the pallet board by board, the two posts of the transport frame beside the jambs with the top rail above the frame head, the toe cleats, the corner frame with its 51 mm face, the rebated leaf with a 7 mm floor gap, two hinges, the closer body with its folded scissor arm on the shoe, the lever on its short plate.", "Volle Konstruktion auf 24 x 45 mm: die Palette Brett für Brett, die zwei Pfosten des Transportgestells neben den Holmen mit dem oberen Riegel über dem Zargenkopf, die Knaggen, die Eckzarge mit ihrem 51-mm-Spiegel, das gefälzte Türblatt mit 7 mm Bodenluft, zwei Bänder, der Schließerkörper mit eingeklapptem Scherengestänge am Lagerbock, der Drücker auf seinem Kurzschild."),
            retained=T("The true stepped frame section in plan and front view (face, 40 mm rebate, 25 mm stop, reveal leg), the 17 mm overlap and 37 mm rebate body of the leaf, hinge knuckles of 18 mm, the 25 x 8 mm main arm and 20 x 8 mm link, both levers, the raking braces and rails of the transport frame, mortar remnants in the frame back.", "Der wahre gestufte Zargenquerschnitt in Grundriss und Vorderansicht (Spiegel, 40 mm Falz, 25 mm Anschlag, Leibungsschenkel), der 17-mm-Überschlag und der 37-mm-Falzkörper des Türblatts, Bandrollen von 18 mm, der Hauptarm 25 x 8 mm und der Gelenkarm 20 x 8 mm, beide Drücker, die Streben und Riegel des Transportgestells, Mörtelreste im Zargenrücken."),
            merged=T("Each jamb is one shape; knuckle and lug of a hinge half are one detail shape; lever neck and grip are one shape per side.", "Jeder Holm ist eine Form; Rolle und Lappen einer Bandhälfte sind eine Detailform; Drückerhals und Griff sind je Seite eine Form."),
            omitted=T("Seal, strike plate, latch and bolt in the rebate, screws, the regulating valves of the closer and the 2 mm sheet folds of the frame (the profile is drawn as its outer section).", "Dichtung, Schließblech, Falle und Riegel im Falz, Schrauben, die Regulierventile des Schließers und die 2-mm-Blechkantungen der Zarge (das Profil ist als äußerer Querschnitt gezeichnet)."),
            thinElements=T("The 8 mm lever plates, hinge flaps and closer arms are drawn at their true thickness as filled strips; the 1 mm approval plate in the hinge-side rebate and the sign remnant are texture.", "Die 8 mm starken Drückerschilder, Bandlappen und Schließerarme sind in wahrer Stärke als gefüllte Streifen gezeichnet; das 1-mm-Kennzeichnungsschild im bandseitigen Falz und der Schildrest sind Textur."),
            hatching=T("No hatches: steel, timber and mortar read by tone.", "Keine Schraffuren: Stahl, Holz und Mörtel lesen sich über den Ton."),
            styles=T("Body pen 0.5 mm, detail pen 0.25 mm for hinges and key cylinder, texture pen 0.13 mm for the traces of use: five scratches through the coating, the rust band along the bottom edge, the torn-off remnant of a blank notice plate, four empty fixing holes of a removed hold-open plate near the lock edge.", "Körperstift 0,5 mm, Detailstift 0,25 mm für Bänder und Schließzylinder, Texturstift 0,13 mm für die Gebrauchsspuren: fünf Kratzer durch die Beschichtung, das Rostband entlang der Unterkante, der abgerissene Rest eines unbeschrifteten Hinweisschilds, vier leere Befestigungslöcher einer entfernten Haftplatte nahe der Schlosskante."),
            overlays=T("Analysis views colour the same shapes by region and member; leaf, lever and closer arms are drawn as swept solids and body shapes so that every view follows them when the door swings.", "Die Analyseansichten färben dieselben Formen nach Region und Bauteil; Türblatt, Drücker und Schließerarme sind als gezogene Körper und Körperformen gezeichnet, damit ihnen jede Ansicht beim Schwenken folgt.")),
        100: dict(
            silhouette=T("Door set on its pallet at 12 x 22.5 mm: pallet boards and blocks, posts, top rail and cleats, the frame section, the rebated leaf, one block per hinge, closer body, the scissor arm as two 15 mm bars, the levers.", "Türelement auf seiner Palette auf 12 x 22,5 mm: Palettenbretter und Klötze, Pfosten, oberer Riegel und Knaggen, der Zargenquerschnitt, das gefälzte Türblatt, ein Block je Band, Schließerkörper, das Scherengestänge als zwei 15-mm-Stäbe, die Drücker."),
            retained=T("Frame section with rebate and stop, the leaf overlap, the floor gap, braces and rails of the transport frame, one mortar remnant per jamb.", "Zargenquerschnitt mit Falz und Anschlag, der Türblattüberschlag, die Bodenluft, Streben und Riegel des Transportgestells, je Holm ein Mörtelrest."),
            merged=T("Both halves of a hinge into one 20 x 100 mm block; spindle, elbow pin and arm into one 15 mm bar each (thickened from 8 mm).", "Beide Hälften eines Bands zu einem Block 20 x 100 mm; Achse, Ellbogenbolzen und Arm zu je einem 15-mm-Stab (von 8 mm verstärkt)."),
            omitted=T("Lever plates, key cylinder, approval plate, sign remnant, rust band, fixing holes and the mortar on the head.", "Drückerschilder, Schließzylinder, Kennzeichnungsschild, Schildrest, Rostband, Befestigungslöcher und der Mörtel am Kopfstück."),
            thinElements=T("The 22 mm pallet boards and the 17 mm leaf overlap stay at their true size; the gaps of the deck are drawn 43 mm instead of 41 mm wide with a 0.13 mm pen so that they stay open down to 1:150.", "Die 22-mm-Palettenbretter und der 17-mm-Überschlag bleiben in wahrer Größe; die Fugen des Decks sind 43 statt 41 mm breit mit einem 0,13-mm-Stift gezeichnet, damit sie bis 1:150 offen bleiben."),
            hatching=T("No hatches.", "Keine Schraffuren."),
            styles=T("Body pen 0.35 mm, detail pen 0.18 mm, texture pen 0.13 mm for two long scratches near the bottom edge.", "Körperstift 0,35 mm, Detailstift 0,18 mm, Texturstift 0,13 mm für zwei lange Kratzer nahe der Unterkante."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
        200: dict(
            silhouette=T("Sign of 6 x 11 mm: a pallet deck on nine blocks, the transport frame, a plain frame portal of 76 x 68 mm members, the leaf as one 54 mm slab, the closer box, arms and levers as 30 mm bars.", "Zeichen von 6 x 11 mm: ein Palettendeck auf neun Klötzen, das Transportgestell, ein schlichtes Zargenportal aus Gliedern 76 x 68 mm, das Türblatt als eine 54-mm-Platte, der Schließerkasten, Arme und Drücker als 30-mm-Stäbe."),
            retained=T("Overall 1.20 x 0.80 x 2.25 m, the fork openings of the pallet, posts, rails, braces and cleats, the 7 mm floor gap as the lower edge of the leaf.", "Gesamtmaß 1,20 x 0,80 x 2,25 m, die Gabelöffnungen der Palette, Pfosten, Riegel, Streben und Knaggen, die 7 mm Bodenluft als Unterkante des Türblatts."),
            merged=T("Deck and cross boards into one 44 mm deck, blocks and runners into nine 100 mm blocks, the frame section into rectangles, overlap and rebate body of the leaf into one slab, lever neck and grip into one 30 mm bar per side.", "Deck- und Querbretter zu einem 44-mm-Deck, Klötze und Kufen zu neun 100-mm-Klötzen, der Zargenquerschnitt zu Rechtecken, Überschlag und Falzkörper des Türblatts zu einer Platte, Drückerhals und Griff je Seite zu einem 30-mm-Stab."),
            omitted=T("Hinges, shoe, mortar remnants and all traces of use.", "Bänder, Lagerbock, Mörtelreste und alle Gebrauchsspuren."),
            thinElements=T("The closer arms are widened from 25 x 8 mm and 20 x 8 mm to 30 x 30 mm so that the folded scissor stays readable in plan.", "Die Schließerarme sind von 25 x 8 mm und 20 x 8 mm auf 30 x 30 mm verbreitert, damit die eingeklappte Schere im Grundriss lesbar bleibt."),
            hatching=T("No hatches.", "Keine Schraffuren."),
            styles=T("Body pen 0.25 mm.", "Körperstift 0,25 mm."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
        500: dict(
            silhouette=T("Sign of 2.4 x 4.5 mm: the pallet as one block, the door set as a portal with its leaf, the posts and the top rail of the transport frame showing beside and above it, the raking braces behind.", "Zeichen von 2,4 x 4,5 mm: die Palette als ein Block, das Türelement als Portal mit seinem Blatt, die Pfosten und der obere Riegel des Transportgestells daneben und darüber sichtbar, die Streben dahinter."),
            retained=T("Overall 1.20 x 0.80 x 2.25 m, the upright slab on the pallet, the leaf as its own turning part, the closer as a field of the leaf.", "Gesamtmaß 1,20 x 0,80 x 2,25 m, die aufrechte Platte auf der Palette, das Türblatt als eigenes drehendes Teil, der Schließer als Feld des Türblatts."),
            merged=T("The whole pallet into one block of 144 mm; frame section and leaf rebate into rectangles.", "Die ganze Palette zu einem Block von 144 mm; Zargenquerschnitt und Türblattfalz zu Rechtecken."),
            omitted=T("Mid rail, cleats, hinges, levers, closer arms (kept as true bars in the structure model only), mortar and all traces of use.", "Mittlerer Riegel, Knaggen, Bänder, Drücker, Schließerarme (nur im Tragwerksmodell als wahre Stäbe erhalten), Mörtel und alle Gebrauchsspuren."),
            thinElements=T("Widened to the smallest printable feature of 75 mm: the leaf from 54 mm and the frame from 68 mm to 75 mm thickness (towards the pull side), the jamb faces from 76 mm to 85 mm width (outwards, so that each jamb prints beside the leaf), the posts from 60 mm to 75 mm width, the top rail from 40 mm to 75 mm depth and the braces from 40 mm to 75 mm width.", "Auf das kleinste druckbare Merkmal von 75 mm verbreitert: das Türblatt von 54 mm und die Zarge von 68 mm auf 75 mm Dicke (zur Bandseite hin), die Holmspiegel von 76 mm auf 85 mm Breite (nach außen, damit jeder Holm neben dem Türblatt druckt), die Pfosten von 60 mm auf 75 mm Breite, der obere Riegel von 40 mm auf 75 mm Tiefe und die Streben von 40 mm auf 75 mm Breite."),
            hatching=T("No hatches.", "Keine Schraffuren."),
            styles=T("Body pen 0.18 mm.", "Körperstift 0,18 mm."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
    }[s]


VOLUME_DECISIONS = {
    50: [T("Body 1:50 is the door set as dismantled and as stored: the exchange pallet of 5 deck boards, 3 cross boards, 9 blocks and 3 runners; the transport frame of two 60 x 80 mm posts, two 40 x 80 mm rails, two raking braces and two toe cleats; the corner frame as the outer section of its 2 mm profile (51 mm face 15 mm proud, 40 mm rebate, 25 mm stop, reveal leg) extruded for both jambs and the head with the two face corners; nine remnants of the mortar backfill in the profile back; two hinges of an 18 mm knuckle pair with lug and flap; the rebated leaf as a 17 mm overlap and a 37 mm rebate body; the closer body 230 x 60 x 45 mm with its spindle, the 25 x 8 mm main arm, elbow pin, 20 x 8 mm link and the shoe on the head; two lever plates and the two levers as neck and grip capsules of 19 mm; the approval plate in the hinge-side rebate and the remnant of a notice plate as texture solids.", "Körper 1:50 ist das Türelement, wie es ausgebaut wurde und gelagert ist: die Tauschpalette aus 5 Deckbrettern, 3 Querbrettern, 9 Klötzen und 3 Kufen; das Transportgestell aus zwei Pfosten 60 x 80 mm, zwei Riegeln 40 x 80 mm, zwei Streben und zwei Knaggen; die Eckzarge als äußerer Querschnitt ihres 2-mm-Profils (51-mm-Spiegel 15 mm vorstehend, 40 mm Falz, 25 mm Anschlag, Leibungsschenkel), gezogen für beide Holme und das Kopfstück mit den zwei Spiegelecken; neun Reste der Mörtelhinterfüllung im Profilrücken; zwei Bänder aus einem 18-mm-Rollenpaar mit Lappen; das gefälzte Türblatt als 17-mm-Überschlag und 37-mm-Falzkörper; der Schließerkörper 230 x 60 x 45 mm mit Achse, Hauptarm 25 x 8 mm, Ellbogenbolzen, Gelenkarm 20 x 8 mm und dem Lagerbock am Kopfstück; zwei Drückerschilder und die zwei Drücker als Hals- und Griffkapseln von 19 mm; das Kennzeichnungsschild im bandseitigen Falz und der Rest eines Hinweisschilds als Texturkörper."),
         T("Thermal 1:50 references the body solids by region; the leaf is layered: the two body solids are the pull-side skin, a 52 mm mineral wool board lies inside and a 1 mm push-side skin on its back. Structure 1:50: boards, timbers, frame profiles and leaf slabs are the members on their bones, hinge halves, closer body, spindle, elbow pin and shoe are the joints, one support under the pallet runners, mass markers at the centres of leaf and pallet.", "Thermik 1:50 verweist nach Regionen auf die Körper; das Türblatt ist geschichtet: die zwei Körper sind das Deckblech der Bandseite, innen liegt eine 52-mm-Mineralwollplatte und auf ihrer Rückseite ein 1-mm-Deckblech der Gegenbandseite. Tragwerk 1:50: Bretter, Hölzer, Zargenprofile und Türblattplatten sind die Bauteile auf ihren Knochen, Bandhälften, Schließerkörper, Achse, Ellbogenbolzen und Lagerbock sind die Gelenke, ein Auflager unter den Palettenkufen, Massenmarken in den Schwerpunkten von Türblatt und Palette.")],
    100: [T("Body 1:100 keeps the pallet boards (22 mm) and the frame section (its smallest step is 15 mm); each hinge is one 20 x 100 x 32 mm block on the jamb, the closer arms are 15 mm thick bars that lie on the closer body, the shoe reaches down to the link, one mortar remnant per jamb; lever plates, spindle, elbow pin, approval plate and sign remnant are below 15 mm and left out.", "Körper 1:100 behält die Palettenbretter (22 mm) und den Zargenquerschnitt (seine kleinste Stufe misst 15 mm); jedes Band ist ein Block 20 x 100 x 32 mm am Holm, die Schließerarme sind 15 mm starke Stäbe, die auf dem Schließerkörper liegen, der Lagerbock reicht bis zum Gelenkarm hinunter, je Holm ein Mörtelrest; Drückerschilder, Achse, Ellbogenbolzen, Kennzeichnungsschild und Schildrest liegen unter 15 mm und entfallen."),
          T("Thermal 1:100 references the body; the leaf layers are merged into its two solids. Structure 1:100: the same members, the hinge blocks and the closer body as joints.", "Thermik 1:100 verweist auf den Körper; die Schichten des Türblatts sind in seinen zwei Körpern zusammengefasst. Tragwerk 1:100: dieselben Bauteile, die Bandblöcke und der Schließerkörper als Gelenke.")],
    200: [T("Body 1:200 is a new abstraction: the pallet as a 44 mm deck on nine 100 mm blocks, the transport frame timber by timber (all at least 40 mm), the frame as a portal of three boxes 76 x 68 mm, the leaf as one 54 mm slab overlapping the jambs, the closer body, the two arms as 30 x 30 mm bars and one 30 mm bar per lever; hinges, shoe and mortar are below 30 mm and left out.", "Körper 1:200 ist eine neue Abstraktion: die Palette als 44-mm-Deck auf neun 100-mm-Klötzen, das Transportgestell Holz für Holz (alle mindestens 40 mm), die Zarge als Portal aus drei Quadern 76 x 68 mm, das Türblatt als eine 54-mm-Platte, die die Holme überdeckt, der Schließerkörper, die zwei Arme als Stäbe 30 x 30 mm und je Drücker ein 30-mm-Stab; Bänder, Lagerbock und Mörtel liegen unter 30 mm und entfallen."),
          T("Thermal 1:200 references the body. Structure 1:200: deck, blocks, timbers, portal boxes and the leaf slab are the members, the closer body is the joint of the arms, the link reaches the head.", "Thermik 1:200 verweist auf den Körper. Tragwerk 1:200: Deck, Klötze, Hölzer, Portalquader und die Türblattplatte sind die Bauteile, der Schließerkörper ist das Gelenk der Arme, der Gelenkarm reicht bis zum Kopfstück.")],
    500: [T("Body 1:500 is nine solids: the pallet block, two posts, the top rail and two braces of the transport frame, each widened to 75 mm, and the door set as two jamb boxes, a head box and the leaf slab, all 75 mm thick (widened from 68 mm and 54 mm towards the pull side), the jambs 85 mm wide instead of 76 mm (outwards). Lever, closer and arms are below 75 mm and not part of the body.", "Körper 1:500 besteht aus neun Körpern: dem Palettenblock, zwei Pfosten, dem oberen Riegel und zwei Streben des Transportgestells, je auf 75 mm verbreitert, und dem Türelement als zwei Holmquadern, einem Kopfquader und der Türblattplatte, alle 75 mm dick (von 68 mm und 54 mm zur Bandseite hin verbreitert), die Holme 85 mm statt 76 mm breit (nach außen). Drücker, Schließer und Arme liegen unter 75 mm und gehören nicht zum Körper."),
          T("Thermal 1:500 references the body and adds the closer as a 75 mm block for the hardware region. Structure 1:500: the nine body solids as members, the closer block as the joint that ties the two closer arms, kept as slender bars of their true 25 x 8 mm and 20 x 8 mm sections, to leaf and head.", "Thermik 1:500 verweist auf den Körper und ergänzt den Schließer als 75-mm-Block für die Region der Beschläge. Tragwerk 1:500: die neun Körper als Bauteile, der Schließerblock als Gelenk, das die zwei Schließerarme, als schlanke Stäbe mit ihren wahren Querschnitten 25 x 8 mm und 20 x 8 mm erhalten, an Türblatt und Kopfstück bindet.")],
}

PENS = {50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.7}, 100: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5}, 200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

representations, volumes = {}, {}
for s in (500, 200, 100, 50):
    body, thermal, struct, ev, fv, pv = PARTS[s].lists()
    representations[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": [], "geometry": {"elevation": ev, "front": fv, "plan": pv}, "decisions": decisions(s)}
    volumes[str(s)] = {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": struct, "decisions": VOLUME_DECISIONS[s]}

NEW_TAGS = {"fire-door": T("fire door", "Feuerschutztür"), "door-closer": T("door closer", "Türschließer"), "transport-frame": T("transport frame", "Transportgestell"), "t30": T("T30", "T30")}
TAG_IDS = ["component", "reclaimed", "door", "fire-door", "t30", "hinged-door", "steel", "sheet-steel", "mineral-wool", "door-closer", "pallet", "transport-frame", "interior"]
KG = str(TOTAL_KG).replace(".", ",")
DKG = str(DOOR_KG).replace(".", ",")

asset = {
    "id": "reclaimed-fire-door",
    "category": "components",
    "title": T("Reclaimed Steel Fire Door", "Gebrauchte Stahl-Feuerschutztür"),
    "summary": T(f"A dismantled single-leaf T30 steel fire door for a structural opening of 1.0 x 2.0 m, {DOOR_KG} kg as a set and {TOTAL_KG} kg with its pallet: a corner frame of 2 mm sheet with mortar of the old backfill in its back, a rebated 54 mm leaf of two 1 mm skins around a mineral wool core on two hinges, an overhead closer with scissor arm, a fire-door lever set and the approval plate in the rebate, the grey-white coating scratched and rusty along the bottom edge; stored upright on an exchange pallet in a timber transport frame, carried out by two fitters, reinstalled, swinging and closing by itself.", f"Eine ausgebaute einflügelige T30-Stahl-Feuerschutztür für eine Wandöffnung von 1,0 x 2,0 m, {DKG} kg als Element und {KG} kg mit ihrer Palette: eine Eckzarge aus 2 mm Blech mit Mörtel der alten Hinterfüllung im Rücken, ein gefälztes 54-mm-Türblatt aus zwei 1-mm-Deckblechen um eine Mineralwolleinlage an zwei Bändern, ein Obentürschließer mit Scherengestänge, eine Feuerschutz-Drückergarnitur und das Kennzeichnungsschild im Falz, die grauweiße Beschichtung verkratzt und an der Unterkante rostig; aufrecht auf einer Tauschpalette in einem hölzernen Transportgestell gelagert, von zwei Monteuren herausgetragen, wieder eingebaut, schwingend und selbst schließend."),
    "tags": [{"id": t, "title": TAGS[t] if t in TAGS else NEW_TAGS[t]} for t in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES,
                   "notes": T("Type: German single-leaf steel fire door T30-1 of about 1985-2000 for a structural opening of 1000 x 2000 mm, hinged on the left seen from the pull side: frame rebate 966 x 1983 mm, clear passage 916 x 1958 mm, frame outer size 1068 x 2034 mm, rebated leaf 985 x 1985 x 54 mm, hinge reference lines 307 and 1742 mm above the floor, lever at 1050 mm. Masses are hand calculations from sheet areas, developed profile widths and densities (authored estimates); section properties are those of the stated sections. Traces of use and dismantling are authored from the intake of component exchanges; nothing is measured. A reused fire door keeps its classification only as the approved assembly and after inspection; the model states the object, not an approval.", "Typ: deutsche einflügelige Stahl-Feuerschutztür T30-1 von etwa 1985-2000 für eine Wandöffnung von 1000 x 2000 mm, von der Bandseite gesehen links angeschlagen: Zargenfalzmaß 966 x 1983 mm, lichter Durchgang 916 x 1958 mm, Zargenaußenmaß 1068 x 2034 mm, gefälztes Türblatt 985 x 1985 x 54 mm, Bandbezugslinien 307 und 1742 mm über dem Boden, Drücker auf 1050 mm. Massen sind Handrechnungen aus Blechflächen, Profilabwicklungen und Dichten (Schätzungen); Querschnittswerte sind die der angegebenen Querschnitte. Gebrauchs- und Ausbauspuren sind nach der Annahme von Bauteilbörsen geschätzt; nichts ist gemessen. Eine wiederverwendete Feuerschutztür behält ihre Klassifizierung nur als zugelassenes Element und nach Prüfung; das Modell beschreibt den Gegenstand, keine Zulassung.")}),
    "dimensions": {"heightM": 2.25, "widthM": 1.2, "depthM": 0.8, "massKg": TOTAL_KG},
    "materials": MATERIALS,
    "rig": {"kind": "mechanical", "root": "pallet", "bones": [bone_json(b) for b in BONES]},
    "anchors": ANCHORS,
    "representations": representations,
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": {
        "environment": {"airTempC": 12, "meanRadiantTempC": 11, "relativeHumidity": 0.6, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 100, "diffuseFraction": 0.5, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": REGIONS, "emitters": [],
        "assumptions": [
            T("Reference case: the unheated hall of a component exchange at 12 degC with daylight through roof lights (100 W/m2, half diffuse); the door set is passive and draws no power (0 W).", "Referenzfall: die unbeheizte Halle einer Bauteilbörse bei 12 degC mit Tageslicht durch Oberlichter (100 W/m2, zur Hälfte diffus); das Türelement ist passiv und nimmt keine Leistung auf (0 W)."),
            T("The leaf is a sandwich of two 1 mm steel skins and 52 mm mineral wool (0.040 W/mK): R = 1.3 m2K/W through the field, far less at the folded steel edges, so the centre-of-panel value overstates the whole leaf; heat capacity of one skin 3.6 kJ/m2K.", "Das Türblatt ist ein Sandwich aus zwei 1-mm-Stahldeckblechen und 52 mm Mineralwolle (0,040 W/mK): R = 1,3 m2K/W im Feld, deutlich weniger an den gekanteten Stahlrändern, der Feldwert überschätzt also das ganze Blatt; Wärmekapazität eines Deckblechs 3,6 kJ/m2K."),
            T("Aged surfaces: the grey-white site paint has chalked, is scratched to the primer and soiled, so its solar absorptance is taken as 0.5 instead of about 0.3 when new, emissivity 0.9 (authored estimate after Incropera); the dulled zinc plating of arms and hinges 0.28 instead of 0.23; weathered grey pallet wood absorbs 0.7, the sawn softwood of the transport frame 0.55.", "Gealterte Oberflächen: der grauweiße Bauanstrich ist gekreidet, bis auf die Grundierung verkratzt und verschmutzt, daher gilt ein solarer Absorptionsgrad von 0,5 statt etwa 0,3 im Neuzustand, Emissionsgrad 0,9 (Schätzung nach Incropera); die stumpfe Verzinkung von Armen und Bändern 0,28 statt 0,23; grau verwittertes Palettenholz absorbiert 0,7, das sägeraue Nadelholz des Transportgestells 0,55."),
            T("The mortar remnants in the frame back (about 0.06 m2) are counted in the frame region; closer, arms, shoe, hinges and lever set are one hardware region with the closer body as its material. Reinstalled, half of the frame surface is in contact with the backfilled wall at 18 degC.", "Die Mörtelreste im Zargenrücken (etwa 0,06 m2) zählen zur Region der Zarge; Schließer, Gestänge, Lagerbock, Bänder und Drückergarnitur sind eine Region der Beschläge mit dem Schließerkörper als Werkstoff. Eingebaut liegt die halbe Zargenoberfläche an der hinterfüllten Wand von 18 degC an."),
        ],
    },
    "structure": {
        "gravityMS2": 9.80665, "dynamics": "quasi-static",
        "supports": ["pallet-floor"],
        "assumptions": [
            T(f"Stored: the door set ({DOOR_KG} kg) stands with both jamb feet on the pallet deck and is held upright by the rails of the transport frame; pallet, transport frame and door ({TOTAL_KG} kg) rest on the three runners of the pallet. Each pose names its own supports as contacts.", f"Gelagert: das Türelement ({DKG} kg) steht mit beiden Holmfüßen auf dem Palettendeck und wird von den Riegeln des Transportgestells aufrecht gehalten; Palette, Transportgestell und Tür ({KG} kg) ruhen auf den drei Kufen der Palette. Jede Pose nennt ihre eigenen Auflager als Kontakte."),
            T("Carried: two fitters hold the jambs 0.75 m above their feet (pins); the closed leaf braces the three-sided frame, which has no bottom member. Pallet and transport frame stay on the ground on their own contact.", "Getragen: zwei Monteure halten die Holme 0,75 m über den Füßen (Gelenke); das geschlossene Türblatt steift die dreiseitige Zarge aus, die kein unteres Glied hat. Palette und Transportgestell bleiben mit eigenem Kontakt am Boden."),
            T("Reinstalled: the leaf of 53.9 kg hangs on two hinges 1.435 m apart with its centre 0.495 m from the pin axis; the lower hinge carries the weight (529 N), the pair takes the tipping moment as a horizontal couple of 529 x 0.495 / 1.435 = 182 N, tension at the upper and compression at the lower hinge, which the jamb passes into the wall through its anchors and the backfill. The frame members carry their true 2 mm profile (developed width 195 mm, A = 3.9 cm2).", "Eingebaut: das Türblatt von 53,9 kg hängt an zwei Bändern im Abstand von 1,435 m, sein Schwerpunkt liegt 0,495 m neben der Stiftachse; das untere Band trägt das Gewicht (529 N), das Paar nimmt das Kippmoment als waagrechtes Kräftepaar von 529 x 0,495 / 1,435 = 182 N auf, Zug am oberen und Druck am unteren Band, die der Holm über Anker und Hinterfüllung in die Wand leitet. Die Zargenglieder tragen ihr wahres 2-mm-Profil (Abwicklung 195 mm, A = 3,9 cm2)."),
            T(f"Held open at 90 degrees: the closer of size 4 after EN 1154 closes with about 16 Nm at this angle (at least 9 Nm required, 26 to 37 Nm in the last 4 degrees); a hand at the lever 0.92 m from the pin axis holds it with {HOLD_N:.0f} N. The open leaf then lies across the frame plane, and the planar solver of the archive takes the hand force in the frame plane; the hinge couple out of that plane is the hand calculation above.", f"Bei 90 Grad offen gehalten: der Schließer der Größe 4 nach EN 1154 schließt in dieser Stellung mit etwa 16 Nm (mindestens 9 Nm gefordert, 26 bis 37 Nm auf den letzten 4 Grad); eine Hand am Drücker 0,92 m neben der Stiftachse hält mit {HOLD_N:.0f} N dagegen. Das offene Türblatt steht dann quer zur Zargenebene, und der ebene Löser des Archivs nimmt die Handkraft in der Zargenebene auf; das Bandkräftepaar aus dieser Ebene heraus ist die Handrechnung oben."),
        ],
        "clinical": False,
    },
    "volumes": volumes,
    "presentation": {"defaultPose": "stored", "defaultClip": "swing-and-self-close", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as fh:
    json.dump(doc, fh, ensure_ascii=False, indent=1)
gaps = [link_gap({**k["bones"], "travel": {"dx": TRAVEL}, "hoist": {"dy": DROP}}) for k in CLIPS[1]["keys"]]
print(f"[DEBUG] mass {TOTAL_KG} kg (door set {DOOR_KG} kg); arm {ARM_M:.4f} m, abduction {ARM_ABD:.3f}, link rest {INDEX['closer-link']['angleDeg']}; worst link gap at keys {max(gaps) * 1000:.2f} mm; solids " + ", ".join(f"1:{s} {len(volumes[str(s)]['body'])}/{len(volumes[str(s)]['thermal'])}/{len(volumes[str(s)]['structure'])}" for s in (50, 100, 200, 500)))
