"""🚪 Authors the reclaimed softwood four-panel door set (`reclaimed-panel-door`) from hand-chosen numbers and writes `🔣️.json` next to this file.

Every part of the door set is stated once in metres of the upright design placement (the set standing on the rack bearers before it is tipped back
against the posts) and converted into the frame of its bone; the rest pose leans the carrier bone by 8 degrees. Each scale has its own part list.

@see ../../brief.md — the author brief
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the tools that check the output
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
LEAN = 8.0
TAN, COS, SIN = math.tan(math.radians(LEAN)), math.cos(math.radians(LEAN)), math.sin(math.radians(LEAN))
Y0 = 0.08
ZP = -0.22
ZW = ZP - 0.158
XA, XB = 0.1575, 1.0425
XLI, XRI = 0.1815, 1.0185
XRA, XRB = 0.1685, 1.0315
YB = Y0 + 0.006
ZF, ZS = ZW - 0.040, ZW - 0.0255
SIA, SIB = XA + 0.110, XB - 0.110
MUN = (0.55, 0.65)
ROWS = ((YB + 0.200, YB + 0.960), (YB + 1.120, YB + 1.900))
COLS = ((SIA, MUN[0]), (MUN[1], SIB))
XPIN, ZA = XA - 0.0075, ZW - 0.0335
HINGES = (YB + 0.25, YB + 1.005, YB + 1.76)
XLV, YLV, ZLV = XB - 0.068, Y0 + 1.050, ZW - 0.020
DROOP = 6.0
TRAVEL, DROP = -1.6, -Y0
PULL_AD = [(0.0, 0.0), (0.0, -0.026), (0.056, -0.026), (0.064, -0.018), (0.080, -0.018), (0.080, 0.0)]
PUSH_AD = [(0.0, 0.0), (0.0, 0.010), (0.008, 0.018), (0.070, 0.018), (0.070, 0.0)]
CUT_FOOT = 0.09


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


BONES = [
    dict(id="rack", parent=None, x=0, y=0, z=0, angleDeg=0, lengthM=1.2, joint={"type": "fixed"}, title=T("Door rack of sawn softwood (root, stays on the ground)", "Türenständer aus sägerauem Nadelholz (Wurzel, bleibt am Boden)")),
    dict(id="travel", parent="rack", x=0, y=0, z=0, angleDeg=0, lengthM=0, joint={"type": "prismatic", "axisDeg": 0, "minM": -2.5, "maxM": 0}, title=T("Carrier of the door set along the yard (massless)", "Träger des Türelements längs des Hofs (masselos)")),
    dict(id="hoist", parent="travel", x=0, y=0, z=0, angleDeg=0, lengthM=0, joint={"type": "prismatic", "axisDeg": 90, "minM": DROP, "maxM": 0.4}, title=T("Lift of the door set off the bearers and down to the floor (massless)", "Anheben des Türelements von den Lagerhölzern und Absetzen auf den Boden (masselos)")),
    dict(id="frame", parent="hoist", x=XA, y=Y0, z=ZP, angleDeg=0, twistDeg=-LEAN, lengthM=0.885, joint={"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": LEAN}, title=T("The frame as one piece along its rear foot edge, about which the set tips back against the rack; the head pieces hang on it", "Die Zarge als Ganzes entlang ihrer hinteren Fußkante, um die das Element an den Ständer zurückkippt; die Kopfstücke hängen an ihm")),
    dict(id="jamb-hinge", parent="frame", x=0.012, y=0, z=-0.088, angleDeg=90, lengthM=1.992, joint={"type": "fixed"}, title=T("Hinge jamb: lining board with both architrave legs", "Bandseite: Futterbrett mit beiden Bekleidungsschenkeln")),
    dict(id="jamb-lock", parent="frame", x=0.873, y=0, z=-0.088, angleDeg=90, lengthM=1.992, joint={"type": "fixed"}, title=T("Lock jamb: lining board with both architrave legs", "Schlossseite: Futterbrett mit beiden Bekleidungsschenkeln")),
    dict(id="leaf", parent="frame", x=XPIN - XA, y=0.006, z=ZA - ZP, angleDeg=90, lengthM=2.01, joint={"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -100, "twistMaxDeg": 0}, title=T("Door leaf, turning about the pin axis of its three hinges", "Türblatt, dreht um die Stiftachse seiner drei Bänder")),
    dict(id="lever", parent="leaf", x=YLV - YB, y=-(XLV - XPIN), z=ZLV - ZA, angleDeg=90 + DROOP, lengthM=0.115, joint={"type": "revolute", "minDeg": 0, "maxDeg": 30}, title=T("Brass lever pair on its spindle, drooping by 6 degrees", "Messingdrückerpaar auf seinem Vierkantstift, um 6 Grad hängend")),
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


REST = frames()
D = frames({"frame": {"twistDeg": LEAN}})


def loc(bone, p):
    """📐 A point of the upright design placement in the (u, v, w) frame of `bone`."""
    o, m = D[bone]
    d = [p[i] - o[i] for i in range(3)]
    return [r(sum(d[i] * m[i][k] for i in range(3))) for k in range(3)]


def rest_z(bone, z):
    """↔️ The lateral rest position that a 2D solid placement wants for a design z on `bone`."""
    return r(REST[bone][0][2] + z - D[bone][0][2])


def leaned(p):
    """📐 A design point of the door set in the world of the rest pose (tipped back about the rear foot edge)."""
    x, y, z = p
    return (x, Y0 + (y - Y0) * COS - (z - ZP) * SIN, ZP + (z - ZP) * COS + (y - Y0) * SIN)


def zback(y):
    """📏 World z of the plane the set leans against (the front faces of the rack posts) at the height `y`."""
    return ZP + (y - Y0) * TAN


MATERIALS = [
    {"id": "painted-softwood", "title": T("Pine with several coats of oil paint, the last one off-white, yellowed, chipped to the older green coat and to the wood", "Kiefer mit mehreren Ölfarbschichten, die letzte gebrochen weiß, vergilbt, bis auf die ältere grüne Schicht und das Holz abgeplatzt"), "emissivity": 0.91, "solarAbsorptivity": 0.45, "densityKgM3": 500, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 10e9, "strengthPa": 18e6, "source": "literature", "reference": "iso-10456"},
    {"id": "tarnished-brass", "title": T("Cast brass of the lever set, tarnished brown, polished bright where the hand takes it", "Messingguss der Drückergarnitur, braun angelaufen, an der Griffstelle blank gegriffen"), "emissivity": 0.22, "solarAbsorptivity": 0.5, "densityKgM3": 8400, "conductivityWmK": 120, "specificHeatJKgK": 380, "elasticModulusPa": 100e9, "strengthPa": 120e6, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "painted-hinge-steel", "title": T("Steel of the lift-off hinges, painted over with the door", "Stahl der Aufsatzbänder, mit der Tür überstrichen"), "emissivity": 0.9, "solarAbsorptivity": 0.45, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "iso-10456"},
    {"id": "lime-plaster", "title": T("Remnants of lime plaster and gypsum on the back of the lining", "Reste von Kalkputz und Gips auf dem Futterrücken"), "emissivity": 0.92, "solarAbsorptivity": 0.4, "densityKgM3": 1600, "conductivityWmK": 0.8, "specificHeatJKgK": 1000, "source": "literature", "reference": "iso-10456"},
    {"id": "sawn-softwood", "title": T("Sawn spruce C24 of the door rack, grey from the yard", "Sägeraue Fichte C24 des Türenständers, vom Hof vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 470, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]
PINE, BRASS, HSTEEL, PLASTER, SAWN = [m["id"] for m in MATERIALS]
TONE = {PINE: 0.86, BRASS: 0.38, HSTEEL: 0.6, PLASTER: 0.62, SAWN: 0.72}


class Model:
    """🧱 The lists of one scale and the constructors that fill them."""

    def __init__(self, scale):
        self.s = scale
        self.f = FEATURE[scale]
        self.body, self.thermal, self.struct = [], [], []
        self.ev, self.fv, self.pv = [], [], []
        self.bb = {}

    def lists(self):
        """📦 The six lists in the order the document wants them."""
        return self.body, self.thermal, self.struct, self.ev, self.fv, self.pv

    def add(self, sol, region=None, part=None, member=None, bb=None):
        """➕ Adds a body solid with its thermal and structural references."""
        self.body.append(sol)
        if bb:
            self.bb[sol["id"]] = bb
        if region:
            self.thermal.append({"id": f"th-{sol['id']}", "of": sol["id"], "region": region})
        if part:
            self.struct.append({"id": f"st-{sol['id']}", "of": sol["id"], "member": member or sol["bone"], "part": part})
        return sol

    def box(self, sid, bone, b, material, region=None, part=None, member=None, role="body", tone=None, views="", pen=None, hatch=None, **extra):
        """📦 A box from a design box (x0, x1, y0, y1, z0, z1); `views` adds flat rectangles (rack parts only)."""
        x0, x1, y0, y1, z0, z1 = b
        p, q = loc(bone, (x0, y0, z0)), loc(bone, (x1, y1, z1))
        sol = {"id": sid, "kind": "box", "bone": bone, "material": material, "role": role, "tone": TONE[material] if tone is None else tone, "size": [r(abs(q[i] - p[i])) for i in range(3)], "transform": {"translation": [r((p[i] + q[i]) / 2) for i in range(3)]}}
        sol.update(extra)
        self.add(sol, region, part, member, b)
        if views:
            self.rect(sid, bone, b, material, region, role=role, tone=sol["tone"], views=views, pen=pen, hatch=hatch)
        return sol

    def rect(self, sid, bone, b, material, region, role="body", tone=None, views="efp", order=0.0, pen=None, hatch=None):
        """▭ The flat rectangles of a world box of the rack in the named views (e elevation, f front, p plan); `hatch` names the views that show end grain."""
        x0, x1, y0, y1, z0, z1 = b
        for view, target, geo, depth in (("e", self.ev, {"kind": "rect", "x": r(x0), "y": r(y0), "w": r(x1 - x0), "h": r(y1 - y0)}, 10 * (0.5 - z0)), ("f", self.fv, {"kind": "rect", "x": r(z0), "y": r(y0), "w": r(z1 - z0), "h": r(y1 - y0)}, 10 * x1), ("p", self.pv, {"kind": "rect", "x": r(x0), "y": r(z0), "w": r(x1 - x0), "h": r(z1 - z0)}, 10 * y1)):
            if view in views:
                extra = {}
                if pen:
                    extra["penMm"] = pen
                if hatch and view in hatch:
                    extra["hatch"] = "end-grain"
                target.append(self.shape(sid, bone, geo, role, depth + order, True, tone, material, region, **extra))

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

    def front(self, sid, bone, zy, x1, material, region, role="body", tone=None, order=0.0, hatch=False):
        """🟦 A front polygon in rest world (z, y)."""
        self.fv.append(self.shape(sid, bone, {"kind": "poly", "points": [[r(z), r(y)] for z, y in zy], "closed": True}, role, 10 * x1 + order, True, tone, material, region, **({"hatch": "end-grain"} if hatch else {})))

    def extrude(self, sid, bone, axis, pts, a0, a1, material, region=None, part=None, member=None, role="body", tone=None, **extra):
        """🧱 An extrusion along a design axis: `pts` are (x, z) for axis y, (y, z) for axis x and (x, y) for axis z."""
        def world(p, a):
            return {"y": (p[0], a, p[1]), "x": (a, p[0], p[1]), "z": (p[0], p[1], a)}[axis]
        m = D[bone][1]
        e = {"x": 0, "y": 1, "z": 2}[axis]
        k = max(range(3), key=lambda j: abs(m[e][j]))
        la, lb = loc(bone, world(pts[0], a0))[k], loc(bone, world(pts[0], a1))[k]
        i, j = {2: (0, 1), 0: (1, 2), 1: (2, 0)}[k]
        prof = [[loc(bone, world(p, a0))[i], loc(bone, world(p, a0))[j]] for p in pts]
        if sum(prof[n][0] * prof[(n + 1) % len(prof)][1] - prof[(n + 1) % len(prof)][0] * prof[n][1] for n in range(len(prof))) < 0:
            prof.reverse()
        sol = {"id": sid, "kind": "extrude", "bone": bone, "material": material, "role": role, "tone": TONE[material] if tone is None else tone, "profile": prof, "plane": {2: "xy", 0: "yz", 1: "zx"}[k], "from": min(la, lb), "to": max(la, lb)}
        sol.update(extra)
        ws = [world(p, a) for p in pts for a in (a0, a1)]
        return self.add(sol, region, part, member, tuple(f(w[n] for w in ws) for n in range(3) for f in (min, max)))

    def cylinder(self, sid, bone, p, axis, length, radius, material, region=None, part=None, member=None, role="body", **extra):
        """🛢 A cylinder from the design point `p` along a design axis vector."""
        o, m = D[bone]
        la = [r(sum(axis[i] * m[i][k] for i in range(3))) for k in range(3)]
        sol = {"id": sid, "kind": "revolve", "bone": bone, "material": material, "role": role, "tone": TONE[material], "profile": [[0, radius], [r(length), radius]], "axis": la, "origin": loc(bone, p)}
        sol.update(extra)
        q = [p[i] + axis[i] * length for i in range(3)]
        return self.add(sol, region, part, member, (min(p[0], q[0]) - radius, max(p[0], q[0]) + radius, min(p[1], q[1]), max(p[1], q[1]), min(p[2], q[2]) - radius, max(p[2], q[2]) + radius))

    def local(self, sol, bb, region=None, part=None, member=None):
        """🧩 A solid stated in the frame of its bone, with the design box that ranks its drawing."""
        return self.add(sol, region, part, member, bb)

    def cast(self, sid, bone, ids, material, region, role="body", tone=None, order=0.0, pen=None, hatch=None):
        """🎞 A body shape: the drawing of the named solids of one bone in all three views, ranked by their design box."""
        boxes = [self.bb[i] for i in ids]
        z0, x1, y1 = min(b[4] for b in boxes), max(b[1] for b in boxes), max(b[3] for b in boxes)
        extra = {}
        if pen:
            extra["penMm"] = pen
        if hatch:
            extra["hatch"] = hatch
        for target, depth in ((self.ev, 10 * (0.5 - z0)), (self.fv, 10 * x1), (self.pv, 10 * y1)):
            target.append(self.shape(sid, bone, {"kind": "body", "of": ids}, role, depth + order, True, tone, material, region, **extra))

    def mark(self, sid, bone, pts, z, tone, pen=None, role="detail", material=None, order=0.02, ellipse=None):
        """🩹 A thin mark on a face of a door part at the design depth `z`: a swept elevation shape that turns with its bone."""
        geo = {"kind": "ellipse", "cx": loc(bone, (ellipse[0], ellipse[1], z))[0], "cy": loc(bone, (ellipse[0], ellipse[1], z))[1], "rx": ellipse[2], "ry": ellipse[2]} if ellipse else {"kind": "poly", "points": [loc(bone, (x, y, z))[:2] for x, y in pts], "closed": True}
        extra = {"solid": {"kind": "extruded", "sweep": "w", "z0": rest_z(bone, z - 0.0002), "z1": rest_z(bone, z)}}
        if pen:
            extra["penMm"] = pen
        self.ev.append(self.shape(sid, bone, geo, role, 10 * (0.5 - z) + order, True, tone, material, None, **extra))

    def support(self):
        """⚓ The support solid under the two bearers and the centre-of-mass markers."""
        self.struct.append({"id": "support-rack-floor", "kind": "box", "bone": "rack", "material": SAWN, "role": "ground", "tone": 0.2, "size": [1.2, r(self.f), 0.9], "transform": {"translation": [0.6, r(self.f / 2), 0]}, "member": "rack", "part": "support", "anchor": "rack-floor"})
        mr = max(self.f, 0.03)
        rail = {50: 0.024, 100: 0.024, 200: 0.03, 500: 0.075}[self.s] / COS / 2
        for bone, p, rr in (("leaf", (0.6, YB + 0.98, ZW - 0.02), mr), ("rack", (0.6, 1.90, zback(1.90) + POST_T + rail), r(rail))):
            self.struct.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": PINE if bone == "leaf" else SAWN, "role": "detail", "tone": 0.3, "radii": [rr, rr, rr], "transform": {"translation": loc(bone, p)}, "member": bone, "part": "mass"})


BEARERS = ((0.085, 0.185), (1.015, 1.115))
POSTS = ((0.105, 0.165), (1.035, 1.095))
POST_T = 0.08 / COS


def slab(y0, y1, t, back=POST_T):
    """🪵 The (y, z) section of a board nailed to the back of the leaning posts between two heights, `t` thick."""
    return [(y0, zback(y0) + back), (y0, zback(y0) + back + t / COS), (y1, zback(y1) + back + t / COS), (y1, zback(y1) + back)]


def leaning(m, sid, pts, x0, x1, tone, grain=False, pen=None):
    """🪚 A rack timber whose (y, z) section is extruded along x, with its three drawings."""
    m.extrude(sid, "rack", "x", pts, x0, x1, SAWN, "rack", "member", tone=tone)
    ys, zs = [p[0] for p in pts], [p[1] for p in pts]
    m.rect(sid, "rack", (x0, x1, min(ys), max(ys), min(zs), max(zs)), SAWN, "rack", tone=tone, views="ep", pen=pen)
    m.front(sid, "rack", [(z, y) for y, z in pts], x1, SAWN, "rack", tone=tone, hatch=grain)


def rack_50(m, grain=True):
    """🪚 The door rack timber by timber: two bearers, the stop batten, two leaning posts, two raking struts and two rails."""
    for k, (x0, x1) in enumerate(BEARERS):
        m.box(f"bearer-{k + 1}", "rack", (x0, x1, 0.0, Y0, -0.45, 0.45), SAWN, "rack", "member", tone=0.66, views="efp", hatch="e" if grain else None)
    m.box("stop-batten", "rack", (0.085, 1.115, Y0, Y0 + 0.04, -0.45, -0.41), SAWN, "rack", "member", tone=0.7, views="efp", hatch="f" if grain else None)
    for k, (x0, x1) in enumerate(POSTS):
        leaning(m, f"post-{k + 1}", [(Y0, ZP), (Y0, ZP + POST_T), (2.05, zback(2.05) + POST_T), (2.05, zback(2.05))], x0, x1, 0.74)
        leaning(m, f"strut-{k + 1}", [(Y0, 0.355), (Y0, 0.445), (1.50, zback(1.50) + POST_T), (1.40, zback(1.40) + POST_T)], x0, x1, 0.68)
    leaning(m, "rack-rail-top", slab(1.85, 1.95, 0.024), 0.0, 1.2, 0.7, grain)
    leaning(m, "rack-rail-low", slab(0.60, 0.70, 0.024), 0.0, 1.2, 0.7, grain)


def lining_50(m):
    """🚪 The lining: two jamb boards and the head board, 24 x 140 mm."""
    m.box("lining-hinge", "jamb-hinge", (XA, XLI, Y0, Y0 + 1.992, ZW, ZW + 0.140), PINE, "frame", "member", tone=0.8)
    m.box("lining-lock", "jamb-lock", (XRI, XB, Y0, Y0 + 1.992, ZW, ZW + 0.140), PINE, "frame", "member", tone=0.8)
    m.box("lining-head", "frame", (XA, XB, Y0 + 1.992, Y0 + 2.016, ZW, ZW + 0.140), PINE, "frame", "member", tone=0.8)
    m.cast("lining-hinge", "jamb-hinge", ["lining-hinge"], PINE, "frame", tone=0.8)
    m.cast("lining-lock", "jamb-lock", ["lining-lock"], PINE, "frame", tone=0.8)
    m.cast("lining-head", "frame", ["lining-head"], PINE, "frame", tone=0.8)


def plaster(m, sid, bone, axis, pts, a0, a1):
    """🧱 A remnant of the wall plaster stuck to the back of the lining."""
    m.extrude(sid, bone, axis, pts, a0, a1, PLASTER, "frame", role="detail")
    m.cast(sid, bone, [sid], PLASTER, "frame", role="detail", order=0.01, hatch="plaster" if m.s == 50 else None)


def chip(m, sid, bone, cx, cy, radii, z, tone, pen=0.2):
    """🩹 A flake of paint come off: an irregular closed patch on a face."""
    n = len(radii)
    m.mark(sid, bone, [(cx + radii[k] * math.cos(2 * math.pi * k / n), cy + radii[k] * 1.3 * math.sin(2 * math.pi * k / n)) for k in range(n)], z, tone, pen)


def parts_50():
    """🔍 1:50, smallest feature 7.5 mm: the joinery member by member, moulded architraves, fielded panels, hinges, lever set and the traces of use."""
    m = Model(50)
    rack_50(m)
    lining_50(m)
    for bone, edge, sign, y0 in (("jamb-hinge", XRA, -1, Y0), ("jamb-lock", XRB, 1, Y0 + CUT_FOOT)):
        side = bone[5:]
        m.extrude(f"architrave-pull-{side}", bone, "y", [(edge + sign * a, ZW + d) for a, d in PULL_AD], y0, Y0 + 2.005, PINE, "frame", "member")
        m.cast(f"architrave-pull-{side}", bone, [f"architrave-pull-{side}"], PINE, "frame")
    for bone, edge, sign in (("jamb-hinge", XLI - 0.008, -1), ("jamb-lock", XRI + 0.008, 1)):
        side = bone[5:]
        m.extrude(f"architrave-push-{side}", bone, "y", [(edge + sign * a, ZW + 0.140 + d) for a, d in PUSH_AD], Y0, Y0 + 2.0, PINE, "frame", "member", tone=0.82)
        m.cast(f"architrave-push-{side}", bone, [f"architrave-push-{side}"], PINE, "frame", tone=0.82)
    m.extrude("architrave-pull-head", "frame", "x", [(Y0 + 2.005 + a, ZW + d) for a, d in PULL_AD], XRA - 0.080, XRB + 0.080, PINE, "frame", "member")
    m.cast("architrave-pull-head", "frame", ["architrave-pull-head"], PINE, "frame")
    m.extrude("architrave-push-head", "frame", "x", [(Y0 + 2.0 + a, ZW + 0.140 + d) for a, d in PUSH_AD], XLI - 0.078, XRI + 0.078, PINE, "frame", "member", tone=0.82)
    m.cast("architrave-push-head", "frame", ["architrave-push-head"], PINE, "frame", tone=0.82)
    for k, (y, h, zs) in enumerate(((Y0 + 0.42, 0.16, (0.020, 0.034, 0.104, 0.118, 0.066)), (Y0 + 1.36, 0.11, (0.030, 0.022, 0.090, 0.112, 0.060)))):
        plaster(m, f"plaster-hinge-{k + 1}", "jamb-hinge", "x", [(y, ZW + zs[0]), (y + h, ZW + zs[1]), (y + h * 0.9, ZW + zs[2]), (y + h * 0.3, ZW + zs[3]), (y - 0.012, ZW + zs[4])], XA - 0.018, XA)
    for k, (y, h, zs) in enumerate(((Y0 + 0.74, 0.13, (0.026, 0.020, 0.096, 0.120, 0.070)), (Y0 + 1.58, 0.19, (0.018, 0.030, 0.110, 0.116, 0.058)))):
        plaster(m, f"plaster-lock-{k + 1}", "jamb-lock", "x", [(y, ZW + zs[0]), (y + h, ZW + zs[1]), (y + h * 0.9, ZW + zs[2]), (y + h * 0.3, ZW + zs[3]), (y - 0.012, ZW + zs[4])], XB, XB + 0.018)
    plaster(m, "plaster-head", "frame", "y", [(0.44, ZW + 0.024), (0.63, ZW + 0.018), (0.66, ZW + 0.090), (0.52, ZW + 0.118), (0.42, ZW + 0.076)], Y0 + 2.016, Y0 + 2.034)
    for k, c in enumerate(HINGES):
        m.cylinder(f"hinge-knuckle-frame-{k + 1}", "jamb-hinge", (XPIN, c - 0.07, ZA), (0, 1, 0), 0.07, 0.0075, HSTEEL, "hardware", "joint", member="leaf", role="detail")
        m.cast(f"hinge-knuckle-frame-{k + 1}", "jamb-hinge", [f"hinge-knuckle-frame-{k + 1}"], HSTEEL, "hardware", role="detail", order=0.03)
    stiles = (("hinge", XA, SIA, XA + 0.013, SIA), ("lock", SIB, XB, SIB, XB - 0.013))
    for side, fx0, fx1, bx0, bx1 in stiles:
        m.box(f"stile-{side}-face", "leaf", (fx0, fx1, YB, YB + 2.010, ZF, ZS), PINE, "leaf", "member")
        m.box(f"stile-{side}-body", "leaf", (bx0, bx1, YB, YB + 1.997, ZS, ZW), PINE, "leaf", "member")
        m.cast(f"stile-{side}", "leaf", [f"stile-{side}-face", f"stile-{side}-body"], PINE, "leaf")
    m.box("rail-top-face", "leaf", (SIA, SIB, YB + 1.900, YB + 2.010, ZF, ZS), PINE, "leaf", "member")
    m.box("rail-top-body", "leaf", (SIA, SIB, YB + 1.900, YB + 1.997, ZS, ZW), PINE, "leaf", "member")
    m.cast("rail-top", "leaf", ["rail-top-face", "rail-top-body"], PINE, "leaf")
    for sid, y0, y1 in (("rail-lock", YB + 0.960, YB + 1.120), ("rail-bottom", YB, YB + 0.200)):
        m.box(sid, "leaf", (SIA, SIB, y0, y1, ZF, ZW), PINE, "leaf", "member")
        m.cast(sid, "leaf", [sid], PINE, "leaf")
    for k, (y0, y1) in enumerate(ROWS):
        sid = ("muntin-lower", "muntin-upper")[k]
        m.box(sid, "leaf", (MUN[0], MUN[1], y0, y1, ZF, ZW), PINE, "leaf", "member")
        m.cast(sid, "leaf", [sid], PINE, "leaf")
        for n, (x0, x1) in enumerate(COLS):
            pid = f"panel-{('lower', 'upper')[k]}-{('hinge', 'lock')[n]}"
            m.box(pid, "leaf", (x0, x1, y0, y1, ZW - 0.026, ZW - 0.014), PINE, "leaf", "member", tone=0.76)
            m.cast(pid, "leaf", [pid], PINE, "leaf", tone=0.76)
            m.box(f"field-{pid[6:]}", "leaf", (x0 + 0.045, x1 - 0.045, y0 + 0.045, y1 - 0.045, ZW - 0.0335, ZW - 0.026), PINE, "leaf", tone=0.83)
            m.cast(f"field-{pid[6:]}", "leaf", [f"field-{pid[6:]}"], PINE, "leaf", tone=0.83, pen=0.25)
    for k, c in enumerate(HINGES):
        m.cylinder(f"hinge-knuckle-leaf-{k + 1}", "leaf", (XPIN, c, ZA), (0, 1, 0), 0.07, 0.0075, HSTEEL, "hardware", "joint", role="detail")
        m.cast(f"hinge-knuckle-leaf-{k + 1}", "leaf", [f"hinge-knuckle-leaf-{k + 1}"], HSTEEL, "hardware", role="detail", order=0.03)
    plate = (XLV - 0.021, XLV + 0.021, YLV - 0.150, YLV + 0.080)
    m.box("plate-pull", "leaf", (*plate, ZF - 0.008, ZF), BRASS, "hardware", "joint", member="lever", tone=0.44)
    m.cast("plate-pull", "leaf", ["plate-pull"], BRASS, "hardware", tone=0.44, order=0.03, pen=0.25)
    m.box("plate-push", "leaf", (*plate, ZW, ZW + 0.008), BRASS, "hardware", "joint", member="lever", tone=0.44)
    m.cast("plate-push", "leaf", ["plate-push"], BRASS, "hardware", tone=0.44, order=0.03, pen=0.25)
    m.box("lock-forend", "leaf", (XB - 0.013, XB - 0.012, YLV - 0.165, YLV + 0.070, ZS + 0.003, ZS + 0.023), HSTEEL, None, role="texture", texture=True)
    for side, w0, w1 in (("pull", ZF - 0.008 - ZLV, -0.068), ("push", 0.008 - ZW + ZW + 0.020, 0.068)):
        m.local({"id": f"lever-neck-{side}", "kind": "capsule", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "p0": [0, 0, r(w0)], "p1": [0, 0, w1], "r0": 0.009, "r1": 0.009}, (XLV - 0.009, XLV + 0.009, YLV - 0.009, YLV + 0.009, ZLV + min(w0, w1) - 0.009, ZLV + max(w0, w1) + 0.009), "hardware", "member")
        m.local({"id": f"lever-grip-{side}", "kind": "capsule", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "p0": [0, 0, w1], "p1": [0.115, 0, w1], "r0": 0.009, "r1": 0.009}, (XLV - 0.124, XLV + 0.009, YLV - 0.02, YLV + 0.009, ZLV + w1 - 0.009, ZLV + w1 + 0.009), "hardware", "member")
        m.cast(f"lever-{side}", "lever", [f"lever-neck-{side}", f"lever-grip-{side}"], BRASS, "hardware", order=0.04)
    m.mark("keyhole", "leaf", None, ZF - 0.008, 0.12, 0.2, ellipse=(XLV, YLV - 0.072, 0.006), order=0.06)
    chip(m, "chip-lock-stile-1", "leaf", XB - 0.035, YLV + 0.16, (0.020, 0.028, 0.016, 0.024, 0.030, 0.018, 0.026), ZF, 0.5)
    chip(m, "chip-lock-stile-2", "leaf", XB - 0.085, YLV - 0.24, (0.016, 0.022, 0.030, 0.018, 0.014, 0.024), ZF, 0.56)
    chip(m, "chip-lock-rail", "leaf", 0.80, YB + 1.03, (0.040, 0.026, 0.034, 0.022, 0.030, 0.044, 0.024), ZF, 0.56)
    chip(m, "chip-hinge-stile", "leaf", XA + 0.05, YB + 0.62, (0.018, 0.026, 0.020, 0.030, 0.016, 0.022), ZF, 0.5)
    chip(m, "chip-top-rail", "leaf", 0.46, YB + 1.95, (0.030, 0.018, 0.022, 0.016, 0.034, 0.020), ZF, 0.56)
    m.mark("kick-scuffs", "leaf", [(SIA + 0.03, YB + 0.012), (SIB - 0.02, YB + 0.012), (SIB - 0.05, YB + 0.060), (0.78, YB + 0.115), (0.66, YB + 0.070), (0.52, YB + 0.130), (0.40, YB + 0.064), (SIA + 0.06, YB + 0.095)], ZF, 0.62, 0.13)
    for k, x in enumerate((0.585, 0.615)):
        m.mark(f"hook-screw-hole-{k + 1}", "leaf", None, ZF, 0.15, 0.2, ellipse=(x, YB + 1.62, 0.004))
    for k, (bone, x, y) in enumerate((("jamb-hinge", XRA - 0.04, Y0 + 0.30), ("jamb-hinge", XRA - 0.04, Y0 + 1.20), ("jamb-lock", XRB + 0.04, Y0 + 0.62), ("jamb-lock", XRB + 0.04, Y0 + 1.48))):
        m.mark(f"nail-hole-{k + 1}", bone, None, ZW - 0.026, 0.15, 0.2, ellipse=(x, y, 0.004))
    m.mark("sawn-end", "jamb-lock", [(XRB, Y0 + CUT_FOOT), (XRB + 0.080, Y0 + CUT_FOOT), (XRB + 0.080, Y0 + CUT_FOOT + 0.012), (XRB, Y0 + CUT_FOOT + 0.012)], ZW - 0.018, 0.5, 0.13)
    m.support()
    return m


def parts_100():
    """🔍 1:100, smallest feature 15 mm: plain architrave boards, the leaf as 40 mm members without its 13 mm lip, panels as true 12 mm sheets, a block per hinge."""
    m = Model(100)
    for k, (x0, x1) in enumerate(BEARERS):
        m.box(f"bearer-{k + 1}", "rack", (x0, x1, 0.0, Y0, -0.45, 0.45), SAWN, "rack", "member", tone=0.66, views="efp", hatch="e")
    m.box("stop-batten", "rack", (0.085, 1.115, Y0, Y0 + 0.04, -0.45, -0.41), SAWN, "rack", "member", tone=0.7, views="efp")
    for k, (x0, x1) in enumerate(POSTS):
        leaning(m, f"post-{k + 1}", [(Y0, ZP), (Y0, ZP + POST_T), (2.05, zback(2.05) + POST_T), (2.05, zback(2.05))], x0, x1, 0.74)
        leaning(m, f"strut-{k + 1}", [(Y0, 0.36), (Y0, 0.445), (1.50, zback(1.50) + POST_T), (1.405, zback(1.405) + POST_T)], x0, x1, 0.68)
    leaning(m, "rack-rail-top", slab(1.85, 1.95, 0.024), 0.0, 1.2, 0.7)
    leaning(m, "rack-rail-low", slab(0.60, 0.70, 0.024), 0.0, 1.2, 0.7)
    lining_50(m)
    for bone, x0, x1, y0 in (("jamb-hinge", XRA - 0.080, XRA, Y0), ("jamb-lock", XRB, XRB + 0.080, Y0 + CUT_FOOT)):
        side = bone[5:]
        m.box(f"architrave-pull-{side}", bone, (x0, x1, y0, Y0 + 2.005, ZW - 0.026, ZW), PINE, "frame", "member")
        m.cast(f"architrave-pull-{side}", bone, [f"architrave-pull-{side}"], PINE, "frame")
    for bone, x0, x1 in (("jamb-hinge", XLI - 0.078, XLI - 0.008), ("jamb-lock", XRI + 0.008, XRI + 0.078)):
        side = bone[5:]
        m.box(f"architrave-push-{side}", bone, (x0, x1, Y0, Y0 + 2.0, ZW + 0.140, ZP), PINE, "frame", "member", tone=0.82)
        m.cast(f"architrave-push-{side}", bone, [f"architrave-push-{side}"], PINE, "frame", tone=0.82)
    m.box("architrave-pull-head", "frame", (XRA - 0.080, XRB + 0.080, Y0 + 2.005, Y0 + 2.085, ZW - 0.026, ZW), PINE, "frame", "member")
    m.cast("architrave-pull-head", "frame", ["architrave-pull-head"], PINE, "frame")
    m.box("architrave-push-head", "frame", (XLI - 0.078, XRI + 0.078, Y0 + 2.0, Y0 + 2.07, ZW + 0.140, ZP), PINE, "frame", "member", tone=0.82)
    m.cast("architrave-push-head", "frame", ["architrave-push-head"], PINE, "frame", tone=0.82)
    plaster(m, "plaster-hinge", "jamb-hinge", "x", [(Y0 + 0.40, ZW + 0.022), (Y0 + 0.60, ZW + 0.03), (Y0 + 0.58, ZW + 0.108), (Y0 + 0.44, ZW + 0.118)], XA - 0.018, XA)
    plaster(m, "plaster-lock", "jamb-lock", "x", [(Y0 + 1.56, ZW + 0.02), (Y0 + 1.78, ZW + 0.03), (Y0 + 1.75, ZW + 0.11), (Y0 + 1.60, ZW + 0.116)], XB, XB + 0.018)
    for k, c in enumerate(HINGES):
        m.box(f"hinge-{k + 1}", "jamb-hinge", (XRA - 0.027, XRA + 0.002, c - 0.07, c + 0.07, ZW - 0.042, ZW - 0.026), HSTEEL, "hardware", "joint", member="leaf", role="detail")
        m.cast(f"hinge-{k + 1}", "jamb-hinge", [f"hinge-{k + 1}"], HSTEEL, "hardware", role="detail", order=0.03)
    bx0, bx1, top = XA + 0.013, XB - 0.013, YB + 1.997
    for side, x0, x1 in (("hinge", bx0, SIA), ("lock", SIB, bx1)):
        m.box(f"stile-{side}", "leaf", (x0, x1, YB, top, ZF, ZW), PINE, "leaf", "member")
        m.cast(f"stile-{side}", "leaf", [f"stile-{side}"], PINE, "leaf")
    for sid, y0, y1 in (("rail-top", YB + 1.900, top), ("rail-lock", YB + 0.960, YB + 1.120), ("rail-bottom", YB, YB + 0.200)):
        m.box(sid, "leaf", (SIA, SIB, y0, y1, ZF, ZW), PINE, "leaf", "member")
        m.cast(sid, "leaf", [sid], PINE, "leaf")
    for k, (y0, y1) in enumerate(ROWS):
        sid = ("muntin-lower", "muntin-upper")[k]
        m.box(sid, "leaf", (MUN[0], MUN[1], y0, y1, ZF, ZW), PINE, "leaf", "member")
        m.cast(sid, "leaf", [sid], PINE, "leaf")
        for n, (x0, x1) in enumerate(COLS):
            pid = f"panel-{('lower', 'upper')[k]}-{('hinge', 'lock')[n]}"
            m.box(pid, "leaf", (x0, x1, y0, y1, ZW - 0.026, ZW - 0.014), PINE, "leaf", "member", tone=0.76, sheet=True)
            m.cast(pid, "leaf", [pid], PINE, "leaf", tone=0.76)
    for side, w0, w1 in (("pull", ZF - ZLV, -0.062), ("push", ZW - ZLV, 0.062)):
        m.local({"id": f"lever-neck-{side}", "kind": "capsule", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "p0": [0, 0, r(w0)], "p1": [0, 0, w1], "r0": 0.009, "r1": 0.009}, (XLV - 0.009, XLV + 0.009, YLV - 0.009, YLV + 0.009, ZLV + min(w0, w1) - 0.009, ZLV + max(w0, w1) + 0.009), "hardware", "member")
        m.local({"id": f"lever-grip-{side}", "kind": "capsule", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "p0": [0, 0, w1], "p1": [0.115, 0, w1], "r0": 0.009, "r1": 0.009}, (XLV - 0.124, XLV + 0.009, YLV - 0.02, YLV + 0.009, ZLV + w1 - 0.009, ZLV + w1 + 0.009), "hardware", "member")
        m.cast(f"lever-{side}", "lever", [f"lever-neck-{side}", f"lever-grip-{side}"], BRASS, "hardware", order=0.04)
    chip(m, "chip-lock-rail", "leaf", 0.80, YB + 1.04, (0.05, 0.034, 0.044, 0.03, 0.04, 0.056), ZF, 0.56)
    m.mark("kick-scuffs", "leaf", [(SIA + 0.03, YB + 0.015), (SIB - 0.02, YB + 0.015), (SIB - 0.06, YB + 0.07), (0.70, YB + 0.13), (0.50, YB + 0.08), (SIA + 0.06, YB + 0.11)], ZF, 0.62, 0.13)
    m.support()
    return m


def parts_200():
    """🔍 1:200, smallest feature 30 mm: each jamb and the head one block of lining and architraves, the leaf one 40 mm slab with drawn panels, 30 mm lever bars."""
    m = Model(200)
    for k, (x0, x1) in enumerate(BEARERS):
        m.box(f"bearer-{k + 1}", "rack", (x0, x1, 0.0, Y0, -0.45, 0.45), SAWN, "rack", "member", tone=0.66, views="efp")
    m.box("stop-batten", "rack", (0.085, 1.115, Y0, Y0 + 0.04, -0.45, -0.41), SAWN, "rack", "member", tone=0.7, views="efp")
    for k, (x0, x1) in enumerate(POSTS):
        leaning(m, f"post-{k + 1}", [(Y0, ZP), (Y0, ZP + POST_T), (2.05, zback(2.05) + POST_T), (2.05, zback(2.05))], x0, x1, 0.74)
        leaning(m, f"strut-{k + 1}", [(Y0, 0.36), (Y0, 0.445), (1.50, zback(1.50) + POST_T), (1.41, zback(1.41) + POST_T)], x0, x1, 0.68)
    leaning(m, "rack-rail-top", slab(1.85, 1.95, 0.03), 0.0, 1.2, 0.7)
    leaning(m, "rack-rail-low", slab(0.60, 0.70, 0.03), 0.0, 1.2, 0.7)
    m.box("jamb-hinge", "jamb-hinge", (XRA - 0.080, XRA, Y0, Y0 + 2.005, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    m.box("jamb-lock", "jamb-lock", (XRB, XRB + 0.080, Y0, Y0 + 2.005, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    m.box("head", "frame", (XRA - 0.080, XRB + 0.080, Y0 + 2.005, Y0 + 2.085, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    for bone in ("jamb-hinge", "jamb-lock"):
        m.cast(bone, bone, [bone], PINE, "frame", tone=0.82)
    m.cast("head", "frame", ["head"], PINE, "frame", tone=0.82)
    m.box("leaf", "leaf", (XA + 0.013, XB - 0.013, YB, YB + 1.997, ZF, ZW), PINE, "leaf", "member")
    m.cast("leaf", "leaf", ["leaf"], PINE, "leaf")
    for k, (y0, y1) in enumerate(ROWS):
        for n, (x0, x1) in enumerate(COLS):
            m.mark(f"panel-{('lower', 'upper')[k]}-{('hinge', 'lock')[n]}", "leaf", [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], ZF, 0.76, 0.13)
    for side, w0, w1 in (("pull", ZF - ZLV - 0.03, ZF - ZLV), ("push", ZW - ZLV, ZW - ZLV + 0.03)):
        m.local({"id": f"lever-{side}", "kind": "box", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "size": [0.125, 0.03, 0.03], "transform": {"translation": [0.0475, 0, r((w0 + w1) / 2)]}}, (XLV - 0.11, XLV + 0.015, YLV - 0.03, YLV + 0.015, ZLV + w0, ZLV + w1), "hardware", "member")
        m.cast(f"lever-{side}", "lever", [f"lever-{side}"], BRASS, "hardware", order=0.04)
    m.support()
    return m


def parts_500():
    """🔍 1:500, smallest feature 75 mm: the rack as bearers, widened posts, struts and one rail, the door set as a portal of 93 mm members with a 75 mm leaf slab."""
    m = Model(500)
    for k, (x0, x1) in enumerate(BEARERS):
        m.box(f"bearer-{k + 1}", "rack", (x0, x1, 0.0, Y0, -0.45, 0.45), SAWN, "rack", "member", tone=0.66, views="efp")
    for k, (x0, x1) in enumerate(((0.0975, 0.1725), (1.0275, 1.1025))):
        leaning(m, f"post-{k + 1}", [(Y0, ZP), (Y0, ZP + POST_T), (2.05, zback(2.05) + POST_T), (2.05, zback(2.05))], x0, x1, 0.74)
        leaning(m, f"strut-{k + 1}", [(Y0, 0.355), (Y0, 0.445), (1.52, zback(1.52) + POST_T), (1.40, zback(1.40) + POST_T)], x0, x1, 0.68)
    leaning(m, "rack-rail-top", slab(1.84, 1.96, 0.075), 0.0, 1.2, 0.7)
    m.box("jamb-hinge", "jamb-hinge", (XRA - 0.080, XLI, Y0, Y0 + 1.992, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    m.box("jamb-lock", "jamb-lock", (XRI, XRB + 0.080, Y0, Y0 + 1.992, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    m.box("head", "frame", (XRA - 0.080, XRB + 0.080, Y0 + 1.992, Y0 + 2.085, ZW - 0.026, ZP), PINE, "frame", "member", tone=0.82)
    for bone in ("jamb-hinge", "jamb-lock"):
        m.cast(bone, bone, [bone], PINE, "frame", tone=0.82)
    m.cast("head", "frame", ["head"], PINE, "frame", tone=0.82)
    m.box("leaf", "leaf", (XLI, XRI, Y0, Y0 + 1.992, ZF, ZF + 0.075), PINE, "leaf", "member")
    m.cast("leaf", "leaf", ["leaf"], PINE, "leaf")
    for side, w0, w1 in (("pull", ZF - ZLV - 0.075, ZF - ZLV), ("push", ZF + 0.075 - ZLV, ZF + 0.15 - ZLV)):
        m.local({"id": f"lever-{side}", "kind": "box", "bone": "lever", "material": BRASS, "role": "body", "tone": TONE[BRASS], "size": [0.12, 0.075, 0.075], "transform": {"translation": [0.03, 0, r((w0 + w1) / 2)]}}, (XLV - 0.09, XLV + 0.03, YLV - 0.05, YLV + 0.04, ZLV + w0, ZLV + w1), "hardware", "member")
        m.cast(f"lever-{side}", "lever", [f"lever-{side}"], BRASS, "hardware", order=0.04)
    m.support()
    return m


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}

RHO, RHO_RACK = 500, 470
PULL_A = 0.056 * 0.026 + 0.008 * 0.022 + 0.016 * 0.018
PUSH_A = 0.070 * 0.018 - 0.008 * 0.008 / 2
LEAF_M3 = 2 * (0.110 * 0.040 * 2.010 - 0.013 * 0.0255 * 2.0) + 0.665 * 0.040 * (0.110 + 0.160 + 0.200) + 0.100 * 0.040 * (0.760 + 0.780) + 2 * 0.3065 * 0.012 * (0.784 + 0.804)
LEAF_KG = round(LEAF_M3 * RHO + 0.9 + 0.6, 1)
JAMB_KG = round((0.024 * 0.140 * 1.992 + PULL_A * 2.005 + PUSH_A * 2.0) * RHO + 0.4, 1)
JAMB_LOCK_KG = round((0.024 * 0.140 * 1.992 + PULL_A * (2.005 - CUT_FOOT) + PUSH_A * 2.0) * RHO + 0.3, 1)
HEAD_KG = round((0.885 * 0.024 * 0.140 + PULL_A * 1.023 + PUSH_A * 0.993) * RHO + 0.1, 1)
RACK_KG = round((2 * 0.1 * 0.08 * 0.9 + 1.03 * 0.04 * 0.04 + 2 * 0.06 * 0.08 * 1.99 + 2 * 0.06 * 0.085 * 1.42 + 2 * 1.2 * 0.024 * 0.1) * RHO_RACK, 1)
MASS = {
    "rack": (RACK_KG, (0.6, 0.62, 0.1), "en-338"),
    "jamb-hinge": (JAMB_KG, (XA - 0.01, Y0 + 1.0, ZW + 0.06), "krauth-meyer-1899"),
    "jamb-lock": (JAMB_LOCK_KG, (XB + 0.01, Y0 + 1.02, ZW + 0.06), "krauth-meyer-1899"),
    "frame": (HEAD_KG, (0.6, Y0 + 2.03, ZW + 0.06), "krauth-meyer-1899"),
    "leaf": (LEAF_KG, (0.6, YB + 0.98, ZW - 0.02), "krauth-meyer-1899"),
    "lever": (0.5, (XLV - 0.04, YLV, ZLV), "din-18255"),
}
TOTAL_KG = round(sum(v[0] for v in MASS.values()), 1)
DOOR_KG = round(TOTAL_KG - RACK_KG, 1)
LINING = (0.024 * 0.140, 0.140 * 0.024 ** 3 / 12, 0.012, PINE, T("Lining board 24 x 140 mm bending about its weak axis, pine", "Futterbrett 24 x 140 mm, Biegung um die schwache Achse, Kiefer"))
SECTIONS = {
    "rack": (0.06 * 0.08, 0.06 * 0.08 ** 3 / 12, 0.04, SAWN, T("Rack post 60 x 80 mm, spruce C24", "Ständerpfosten 60 x 80 mm, Fichte C24")),
    "jamb-hinge": LINING, "jamb-lock": LINING, "frame": LINING,
    "leaf": (2 * 0.110 * 0.040, 2 * (0.040 * 0.110 ** 3 / 12 + 0.110 * 0.040 * 0.3875 ** 2), 0.4425, PINE, T("The two stiles 110 x 40 mm, 775 mm apart, tied by three tenoned rails into one frame in its plane", "Die zwei Längsfriese 110 x 40 mm im Abstand von 775 mm, durch drei gezapfte Querfriese zu einem Rahmen in seiner Ebene verbunden")),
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
        out["section"] = {"areaM2": round(a, 6), "secondMomentM4": float(f"{i:.4g}"), "extremeFibreM": c, "material": mat, "title": title}
    return out


def anchor(aid, bone, p, kind, title, **extra):
    """📍 An anchor at a point of the design placement."""
    u, v, w = loc(bone, p)
    out = {"id": aid, "bone": bone, "x": u, "y": v, "z": w, "kind": kind, "title": title}
    out.update(extra)
    return out


ANCHORS = [
    anchor("rack-floor", "rack", (0.6, 0.0, 0.0), "contact", T("The two bearers of the rack on the yard floor", "Die zwei Lagerhölzer des Ständers auf dem Hallenboden"), support="contact", normalDeg=90, footprintLengthM=1.03, footprintWidthM=0.9, frictionCoefficient=0.5),
    anchor("foot-hinge", "jamb-hinge", (XLI - 0.043, Y0, ZP), "contact", T("Rear foot edge of the hinge jamb on its base", "Hintere Fußkante der Bandseite auf ihrer Unterlage"), support="contact", normalDeg=90, footprintLengthM=0.07, footprintWidthM=0.03, frictionCoefficient=0.4),
    anchor("foot-lock", "jamb-lock", (XRI + 0.043, Y0, ZP), "contact", T("Rear foot edge of the lock jamb on its base", "Hintere Fußkante der Schlossseite auf ihrer Unterlage"), support="contact", normalDeg=90, footprintLengthM=0.07, footprintWidthM=0.03, frictionCoefficient=0.4),
    anchor("grip-hinge", "jamb-hinge", (XRA - 0.080, Y0 + 0.75, ZW + 0.066), "support", T("First carrier's hands on the hinge jamb", "Hände des ersten Trägers an der Bandseite"), support="pin", footprintLengthM=0.1, footprintWidthM=0.07),
    anchor("grip-lock", "jamb-lock", (XRB + 0.080, Y0 + 0.75, ZW + 0.066), "support", T("Second carrier's hands on the lock jamb", "Hände des zweiten Trägers an der Schlossseite"), support="pin", footprintLengthM=0.1, footprintWidthM=0.07),
    anchor("wall-fixing-hinge", "jamb-hinge", (XA, Y0 + 1.76, ZW + 0.07), "support", T("Upper fixing of the hinge jamb in the wall opening", "Obere Befestigung der Bandseite in der Wandöffnung"), support="pin", footprintLengthM=0.03, footprintWidthM=0.03),
    anchor("wall-fixing-lock", "jamb-lock", (XB, Y0 + 1.76, ZW + 0.07), "support", T("Upper fixing of the lock jamb in the wall opening", "Obere Befestigung der Schlossseite in der Wandöffnung"), support="roller", normalDeg=0, footprintLengthM=0.03, footprintWidthM=0.03),
    anchor("hinge-lower", "leaf", (XPIN, HINGES[0], ZA), "attachment", T("Lower hinge, carries the leaf", "Unteres Band, trägt das Türblatt")),
    anchor("hinge-middle", "leaf", (XPIN, HINGES[1], ZA), "attachment", T("Middle hinge, keeps the stile straight", "Mittleres Band, hält den Fries gerade")),
    anchor("hinge-upper", "leaf", (XPIN, HINGES[2], ZA), "attachment", T("Upper hinge, holds the leaf against sagging", "Oberes Band, hält das Türblatt gegen Absacken")),
    anchor("lever-grip", "lever", (XLV - 0.08, YLV, ZF - 0.076), "load", T("Hand on the pull-side lever", "Hand am Drücker der Bandseite")),
    anchor("free-corner", "leaf", (XB - 0.02, YB + 1.99, ZW - 0.02), "load", T("Top corner of the leaf at its lock edge", "Obere Ecke des Türblatts an der Schlosskante")),
]

AREA = {"leaf": 4.2, "frame": 3.0, "hardware": 0.08, "rack": 3.0}


def layer(lid, title, kind, material, t):
    """🧶 One layer: resistance t/λ and its heat capacity."""
    m = next(x for x in MATERIALS if x["id"] == material)
    return {"id": lid, "title": title, "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": round(t / m["conductivityWmK"], 6), "heatCapacityJM2K": round(m["densityKgM3"] * m["specificHeatJKgK"] * t, 1), "source": "literature", "reference": "iso-10456"}


def capacity(layers):
    """🔥 Heat capacity per square metre of a layer stack."""
    return round(sum(x["heatCapacityJM2K"] for x in layers), 1)


LEAF_LAYERS = [layer("leaf-timber", T("Pine stiles and rails, 40 mm, painted both sides", "Friese aus Kiefer, 40 mm, beidseitig gestrichen"), "timber", PINE, 0.040)]
FRAME_LAYERS = [layer("lining-timber", T("Pine lining board, 24 mm", "Futterbrett aus Kiefer, 24 mm"), "timber", PINE, 0.024)]
RACK_LAYERS = [layer("rack-timber", T("Spruce post, 60 mm", "Fichtenpfosten, 60 mm"), "timber", SAWN, 0.06)]
REGIONS = [
    {"id": "leaf", "title": T("Door leaf: stiles, rails and muntins of 40 mm pine around four 12 mm panels, under oil paint", "Türblatt: Längs-, Quer- und Mittelfriese aus 40 mm Kiefer um vier 12-mm-Füllungen, unter Ölfarbe"), "kind": "surface", "model": "passive", "material": PINE, "areaM2": AREA["leaf"], "characteristicLengthM": 2.01, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": LEAF_LAYERS, "heatCapacityJM2K": capacity(LEAF_LAYERS), "ratedPowerW": 0, "ratedPowerBasis": "passive", "source": "authored-estimate", "reference": "iso-10456"},
    {"id": "frame", "title": T("Lining and architraves with plaster remnants on the lining back", "Futter und Bekleidungen mit Putzresten auf dem Futterrücken"), "kind": "surface", "model": "passive", "material": PINE, "areaM2": AREA["frame"], "characteristicLengthM": 0.14, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": FRAME_LAYERS, "heatCapacityJM2K": capacity(FRAME_LAYERS), "source": "authored-estimate", "reference": "iso-10456"},
    {"id": "hardware", "title": T("Brass lever set and the three painted steel hinges", "Messing-Drückergarnitur und die drei überstrichenen Stahlbänder"), "kind": "surface", "model": "passive", "material": BRASS, "areaM2": AREA["hardware"], "characteristicLengthM": 0.12, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 25500.0, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "rack", "title": T("Bearers, posts, struts and rails of the door rack", "Lagerhölzer, Pfosten, Streben und Riegel des Türenständers"), "kind": "surface", "model": "passive", "material": SAWN, "areaM2": AREA["rack"], "characteristicLengthM": 0.08, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": RACK_LAYERS, "heatCapacityJM2K": capacity(RACK_LAYERS), "source": "literature", "reference": "en-338"},
]
REGION_IDS = [g["id"] for g in REGIONS]


def binding(sun=0.1, frame=None):
    """🌡 The thermal binding of a pose: every region, no emitters."""
    regions = {g: {"exposedFraction": 1.0, "sunlitFraction": sun} for g in REGION_IDS}
    regions["rack"] = {"exposedFraction": 0.92, "sunlitFraction": sun / 2, "contact": {"fraction": 0.08, "tempC": 12}}
    if frame:
        regions["frame"] = frame
    return {"regions": regions, "emitters": {}}


WALL = {"exposedFraction": 0.55, "sunlitFraction": 0.0, "contact": {"fraction": 0.45, "tempC": 18}}
SET_DOWN = {"travel": {"dx": TRAVEL}, "hoist": {"dy": DROP}, "frame": {"twistDeg": LEAN}}
OPEN_DEG = 95
TEST_N = 400.0
DKG = str(DOOR_KG).replace(".", ",")
KG = str(TOTAL_KG).replace(".", ",")
THRUST_N = round(DOOR_KG * 9.80665 * (1.02 * SIN + 0.09 * COS) / 1.95)
POSES = [
    {"id": "stored", "title": T("Leaning in the door rack", "Im Türenständer angelehnt"), "description": T("The dismantled door set stands closed on the two bearers of a door rack and leans back by 8 degrees against the two posts: its rear foot edge on the bearers behind the stop batten, the push-side architrave flat on the posts, the lever drooping, plaster of the old wall still on the lining back.", "Das ausgebaute Türelement steht geschlossen auf den zwei Lagerhölzern eines Türenständers und lehnt um 8 Grad zurück an den zwei Pfosten: die hintere Fußkante auf den Lagerhölzern hinter der Anschlagleiste, die Bekleidung der Gegenbandseite flach an den Pfosten, der Drücker hängend, Putz der alten Wand noch auf dem Futterrücken."), "bones": {}, "ground": "authored", "contacts": ["rack-floor", "foot-hinge", "foot-lock"], "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Carried out of the rack by two people", "Von zwei Personen aus dem Ständer getragen"), "description": T(f"Tipped upright on its foot edge, the {DOOR_KG} kg door set is lifted 0.12 m over the stop batten by two people at the jambs and carried 0.5 m sideways along the rack; the rack stays where it is.", f"Auf der Fußkante aufgerichtet, heben zwei Personen das {DKG} kg schwere Türelement an den Seiten 0,12 m über die Anschlagleiste und tragen es 0,5 m seitlich am Ständer entlang; der Ständer bleibt stehen."), "bones": {"frame": {"twistDeg": LEAN}, "hoist": {"dy": 0.12}, "travel": {"dx": -0.5}}, "ground": "authored", "contacts": ["rack-floor", "grip-hinge", "grip-lock"], "thermal": binding(), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled, closed and latched", "Wieder eingebaut, geschlossen und eingefallen"), "description": T("Set upright 1.6 m beside the rack into a wall opening of 0.90 x 2.03 m in a 140 mm wall: the lining fixed to the reveals again, both architraves nailed on, the leaf closed on its three hinges, the latch engaged; the empty rack stands beside it.", "1,6 m neben dem Ständer aufrecht in eine Wandöffnung von 0,90 x 2,03 m einer 140-mm-Wand gesetzt: das Futter wieder an den Leibungen befestigt, beide Bekleidungen aufgenagelt, das Türblatt an seinen drei Bändern geschlossen, die Falle eingerastet; der leere Ständer steht daneben."), "bones": SET_DOWN, "ground": "authored", "contacts": ["rack-floor", "foot-hinge", "foot-lock", "wall-fixing-hinge", "wall-fixing-lock"], "thermal": binding(sun=0.0, frame=WALL), "loads": []},
    {"id": "reinstalled-open", "title": T("Reinstalled, open at 95 degrees under the vertical test load", "Wieder eingebaut, bei 95 Grad offen unter der lotrechten Prüflast"), "description": T(f"The leaf stands open at {OPEN_DEG} degrees towards the pull side; a vertical load of {TEST_N:.0f} N hangs on its free top corner, the load of the lowest class of the vertical load test for door leaves, which the three hinges pass into the hinge jamb as a horizontal couple.", f"Das Türblatt steht bei {OPEN_DEG} Grad zur Bandseite hin offen; an seiner freien oberen Ecke hängt eine lotrechte Last von {TEST_N:.0f} N, die Last der niedrigsten Klasse der Prüfung der vertikalen Belastbarkeit von Türblättern, die die drei Bänder als waagrechtes Kräftepaar in die Bandseite leiten."), "bones": {**SET_DOWN, "leaf": {"twistDeg": -OPEN_DEG}}, "ground": "authored", "contacts": ["rack-floor", "foot-hinge", "foot-lock", "wall-fixing-hinge", "wall-fixing-lock"], "thermal": binding(sun=0.0, frame=WALL),
     "loads": [{"id": "vertical-test-load", "kind": "occupant", "title": T(f"Vertical load on the free corner of the open leaf, {TEST_N:.0f} N", f"Lotrechte Last an der freien Ecke des offenen Türblatts, {TEST_N:.0f} N"), "anchor": "free-corner", "fxN": 0, "fyN": -TEST_N, "source": "literature", "reference": "en-947"}]},
]


def cycle():
    """🔁 The keys of the swing clip: lever down, pulled open to 95 degrees, left standing, pushed shut until the latch falls in."""
    table = [(0.0, 0, 0), (0.4, 0, 30), (0.8, 5, 30), (1.3, 22, 10), (1.8, 45, 0), (2.4, 72, 0), (3.0, 90, 0), (3.4, 95, 0), (4.6, 95, 0), (5.2, 80, 0), (5.8, 56, 0), (6.4, 30, 0), (6.9, 12, 0), (7.3, 3, 14), (7.6, 0, 0), (8.0, 0, 0)]
    keys = []
    for t, theta, press in table:
        bones = {}
        if theta:
            bones["leaf"] = {"twistDeg": -theta}
        if press:
            bones["lever"] = {"angleDeg": press}
        keys.append({"t": t, "pose": "reinstalled", "ease": "linear", "bones": bones})
    return keys


CLIPS = [
    {"id": "lift", "title": T("Tip upright and lift out of the rack", "Aufrichten und aus dem Ständer heben"), "description": T("Two people take the jambs, tip the door set upright on its rear foot edge, lift it 0.12 m over the stop batten and carry it 0.5 m sideways along the rack; the rack stays behind.", "Zwei Personen fassen die Seiten, richten das Türelement auf seiner hinteren Fußkante auf, heben es 0,12 m über die Anschlagleiste und tragen es 0,5 m seitlich am Ständer entlang; der Ständer bleibt zurück."), "durationS": 8.0, "fps": 25, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1.0, "pose": "stored", "ease": "smooth"}, {"t": 3.0, "pose": "stored", "ease": "smooth", "bones": {"frame": {"twistDeg": LEAN}}}, {"t": 4.5, "pose": "lifted", "ease": "smooth", "bones": {"travel": {"dx": 0}}}, {"t": 7.5, "pose": "lifted", "ease": "smooth"}, {"t": 8.0, "pose": "lifted", "ease": "smooth"}],
     "contacts": [{"anchor": "rack-floor", "fromS": 0, "toS": 8.0}, {"anchor": "foot-hinge", "fromS": 0, "toS": 3.0}, {"anchor": "foot-lock", "fromS": 0, "toS": 3.0}, {"anchor": "grip-hinge", "fromS": 3.0, "toS": 8.0}, {"anchor": "grip-lock", "fromS": 3.0, "toS": 8.0}],
     "phases": [{"id": "take-hold", "fromS": 0, "toS": 1.0, "title": T("Taking hold", "Anfassen")}, {"id": "tip-up", "fromS": 1.0, "toS": 3.0, "title": T("Tipping upright", "Aufrichten")}, {"id": "lift", "fromS": 3.0, "toS": 4.5, "title": T("Lifting over the stop batten", "Über die Anschlagleiste heben")}, {"id": "carry", "fromS": 4.5, "toS": 8.0, "title": T("Carrying along the rack", "Am Ständer entlang tragen")}],
     "events": [{"t": 3.0, "kind": "contact-off", "title": T("Foot edge leaves the bearers", "Fußkante verlässt die Lagerhölzer"), "target": "foot-hinge"}, {"t": 3.0, "kind": "contact-on", "title": T("Hands take the load", "Hände übernehmen die Last"), "target": "grip-hinge"}, {"t": 4.5, "kind": "motion", "title": T("Clear of the stop batten", "Frei von der Anschlagleiste")}],
     "tracks": []},
    {"id": "swing-open-and-shut", "title": T("Open, leave standing, push shut", "Öffnen, stehen lassen, zudrücken"), "description": T("Reinstalled: the lever goes down, the leaf is pulled open to 95 degrees and stays where it is left, as an interior door without a closer does; pushed back, it slows on the last degrees until the latch rides over the strike and falls in.", "Wieder eingebaut: der Drücker geht nach unten, das Türblatt wird auf 95 Grad aufgezogen und bleibt stehen, wo man es loslässt, wie es eine Innentür ohne Schließer tut; zurückgedrückt wird es auf den letzten Graden langsamer, bis die Falle über das Schließblech läuft und einfällt."), "durationS": 8.0, "fps": 25, "loop": True, "rootMotion": "none",
     "keys": cycle(),
     "contacts": [{"anchor": a, "fromS": 0, "toS": 8.0} for a in ("rack-floor", "foot-hinge", "foot-lock", "wall-fixing-hinge", "wall-fixing-lock")],
     "phases": [{"id": "opening", "fromS": 0, "toS": 3.4, "title": T("Opening", "Öffnen")}, {"id": "standing", "fromS": 3.4, "toS": 4.6, "title": T("Standing open", "Offen stehend")}, {"id": "closing", "fromS": 4.6, "toS": 7.3, "title": T("Pushing shut", "Zudrücken")}, {"id": "latching", "fromS": 7.3, "toS": 8.0, "title": T("Latching", "Einfallen")}],
     "events": [{"t": 0.4, "kind": "motion", "title": T("Lever down, latch withdrawn", "Drücker unten, Falle zurückgezogen"), "target": "lever"}, {"t": 3.4, "kind": "motion", "title": T("Open at 95 degrees", "Bei 95 Grad offen"), "target": "leaf"}, {"t": 7.3, "kind": "motion", "title": T("Latch rides over the strike", "Falle läuft über das Schließblech"), "target": "lever"}, {"t": 7.6, "kind": "motion", "title": T("Latch falls in", "Falle fällt ein"), "target": "leaf"}],
     "tracks": []},
]

REFERENCES = [
    {"id": "krauth-meyer-1899", "citation": "Krauth, Th., Meyer, F. S. (1899). Das Schreinerbuch, Band I: Die gesamte Bauschreinerei. 4. Aufl., Leipzig: E. A. Seemann (framed and panelled interior doors of softwood: stiles and rails of about 40 mm with tenoned joints, fielded panels in grooves, four-panel division with a lock rail at lever height; lining and architrave (Futter und Bekleidung) with the rebate formed by the architrave of the hinge side; rebated leaves on lift-off hinges)."},
    {"id": "din-18101", "citation": "DIN 18101:1985-01 Türen; Türen für den Wohnungsbau; Türblattgrößen, Bandsitz und Schloßsitz; gegenseitige Abhängigkeit der Maße (for comparison: the rebated leaf of the 875 x 2000 mm opening measures 860 x 1985 mm with a 13 mm rebate overlap and the lever sits 1050 mm above the finished floor; the leaf modelled here is older and 25 mm larger both ways)."},
    {"id": "din-18251", "citation": "DIN 18251 Schlösser; Einsteckschlösser für Türen (mortise locks for rebated doors: backset 55 mm, 72 mm between lever spindle and keyhole, forend 20 mm wide and 235 mm long), used for the position of lever and keyhole."},
    {"id": "din-18255", "citation": "DIN 18255 Baubeschläge; Türdrücker, Türschilder und Türrosetten (lever sets on long plates: lever length about 120 mm, 8 mm spindle), used for the size of the brass lever set."},
    {"id": "en-1935", "citation": "EN 1935:2002 Building hardware - Single-axis hinges - Requirements and test methods (door mass and hinge grades; three hinges per leaf for doors that must keep their stile straight)."},
    {"id": "en-947", "citation": "EN 947:1998 Hinged or pivoted doors - Determination of the resistance to vertical load, with the classes of EN 1192:1999 Doors - Classification of strength requirements (vertical load on the free corner of the leaf open at 90 degrees: 400 N in class 1, 600 N in class 2, 800 N in class 3, 1000 N in class 4)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber - Strength classes (C24: bending strength 24 N/mm2, mean modulus of elasticity 11 000 N/mm2, mean density 420 kg/m3; air-dry softwood of the yard taken as 470 kg/m3, old joinery pine as 500 kg/m3 and class C18)."},
    {"id": "iso-10456", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (softwood 500 kg/m3, 0.13 W/mK, 1600 J/kgK; steel 7800 kg/m3, 50 W/mK, 450 J/kgK; lime and gypsum plaster about 1600 kg/m3, 0.8 W/mK, 1000 J/kgK)."},
    {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads for buildings (softwood 4.2 to 5 kN/m3, brass 83 to 85 kN/m3, steel 78.5 kN/m3)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (emissivity of oil paints of all colours 0.89 to 0.97, of polished brass 0.03 and of dull or oxidised brass 0.2 to 0.6; solar absorptance of white paint 0.2 to 0.3, of yellowed and soiled light paint about 0.45)."},
    {"id": "component-exchange-practice", "citation": "Intake practice of component exchanges (Bauteilbörsen) for interior doors of about 1900 to 1930: a leaf is taken together with its lining and architraves because a pre-standard leaf fits only its own frame; the lining is freed by sawing through its nails, the architrave of the far side is prised off and tacked back on for transport, the set is kept closed and stood leaning in a door rack on bearers. Authored from general knowledge of the trade; no dimensions of a particular exchange were used."},
]


def decisions(s):
    """📝 The bilingual design decisions of the 2D representation of 1:s."""
    return {
        50: dict(
            silhouette=T("Full joinery at 24 x 43 mm: the rack with its two bearers, stop batten, two leaning posts, raking struts and two rails; the door set leaning back by 8 degrees with lining, both architraves, the four-panel leaf, three hinges and the brass lever on its long plate.", "Volle Schreinerarbeit auf 24 x 43 mm: der Ständer mit zwei Lagerhölzern, Anschlagleiste, zwei geneigten Pfosten, Streben und zwei Riegeln; das um 8 Grad zurückgelehnte Türelement mit Futter, beiden Bekleidungen, dem Vierfüllungsblatt, drei Bändern und dem Messingdrücker auf seinem Langschild."),
            retained=T("Every stile, rail and muntin as its own shape with the joints between them, each panel with its raised field, the stepped section of the rebate-side architrave and the chamfer of the far-side one in plan and front view, the 13 mm lip of the leaf over the architrave, hinge knuckles of 15 mm, the sawn-off foot of the lock-side architrave, five plaster remnants.", "Jeder Längs-, Quer- und Mittelfries als eigene Form mit den Fugen dazwischen, jede Füllung mit ihrer Abplattung, der gestufte Querschnitt der Falzbekleidung und die Fase der Zierbekleidung in Grundriss und Vorderansicht, der 13-mm-Überschlag des Türblatts über der Bekleidung, Bandrollen von 15 mm, der abgesägte Fuß der schlossseitigen Bekleidung, fünf Putzreste."),
            merged=T("Lever neck and grip are one shape per side; the two layers of a stile (lip and rebate body) are one shape.", "Drückerhals und Griff sind je Seite eine Form; die zwei Lagen eines Längsfrieses (Überschlag und Falzkörper) sind eine Form."),
            omitted=T("The stuck mouldings around the panels, the tongues of the panels in their grooves, the lock case inside the stile, strike plate, hinge flaps, nails and the fields on the push side of the panels.", "Die angestoßenen Kehlen um die Füllungen, die Federn der Füllungen in ihren Nuten, der Schlosskasten im Fries, Schließblech, Bandlappen, Nägel und die Abplattungen auf der Gegenbandseite der Füllungen."),
            thinElements=T("The 8 mm lever plates and the 12 mm panels are drawn at their true thickness; the 1 mm lock forend in the rebate is texture.", "Die 8 mm starken Langschilder und die 12-mm-Füllungen sind in wahrer Stärke gezeichnet; der 1 mm starke Schlossstulp im Falz ist Textur."),
            hatching=T("End grain of the rack timbers is hatched at 45 degrees where a view looks at a cut end (bearers in the side elevation, rails and stop batten in the front elevation); plaster remnants are stippled.", "Hirnholz der Ständerhölzer ist unter 45 Grad schraffiert, wo eine Ansicht auf ein Schnittende blickt (Lagerhölzer in der Seitenansicht, Riegel und Anschlagleiste in der Vorderansicht); Putzreste sind gepunktet."),
            styles=T("Body pen 0.5 mm, detail pen 0.25 mm for fields, plates and hinges, texture pen 0.13 mm for the traces of use on the pull face: five patches where the paint has flaked to the older coat, the scuffed band along the bottom rail, two empty screw holes of a removed hook on the upper muntin, four nail holes in the architrave legs, the sawn end of the shortened architrave.", "Körperstift 0,5 mm, Detailstift 0,25 mm für Abplattungen, Schilder und Bänder, Texturstift 0,13 mm für die Gebrauchsspuren der Bandseite: fünf Stellen, an denen die Farbe bis auf den älteren Anstrich abgeplatzt ist, das abgestoßene Band entlang des unteren Querfrieses, zwei leere Schraublöcher eines entfernten Hakens am oberen Mittelfries, vier Nagellöcher in den Bekleidungsschenkeln, das Sägeende der gekürzten Bekleidung."),
            overlays=T("Analysis views colour the same shapes by region and member; every part of the door set is drawn as the body of its solids or as a swept mark, so that all three views follow the set when it is tipped upright and the leaf when it swings.", "Die Analyseansichten färben dieselben Formen nach Region und Bauteil; jedes Teil des Türelements ist als Körper seiner Volumen oder als gezogene Marke gezeichnet, damit alle drei Ansichten dem Element beim Aufrichten und dem Türblatt beim Schwenken folgen.")),
        100: dict(
            silhouette=T("Door set in its rack at 12 x 22 mm: every rack timber, lining and architraves as plain boards, the leaf as stiles, rails and muntins around four panels, one block per hinge, the lever.", "Türelement im Ständer auf 12 x 22 mm: jedes Ständerholz, Futter und Bekleidungen als glatte Bretter, das Türblatt als Längs-, Quer- und Mittelfriese um vier Füllungen, ein Block je Band, der Drücker."),
            retained=T("The four-panel division, the recess of the panels, the lean of 8 degrees, the sawn-off architrave foot, one plaster remnant per jamb.", "Die Vierfüllungsteilung, der Rücksprung der Füllungen, die Neigung von 8 Grad, der abgesägte Bekleidungsfuß, je Seite ein Putzrest."),
            merged=T("Lip and rebate body of the leaf into 40 mm members of the rebate size (the 13 mm lip is below 15 mm); both halves of a hinge into one block 29 x 140 x 16 mm; the architrave sections into rectangles.", "Überschlag und Falzkörper des Türblatts zu 40-mm-Friesen im Falzmaß (der 13-mm-Überschlag liegt unter 15 mm); beide Hälften eines Bands zu einem Block 29 x 140 x 16 mm; die Bekleidungsquerschnitte zu Rechtecken."),
            omitted=T("Raised fields, lever plates, keyhole, lock forend, the plaster on the head, screw and nail holes.", "Abplattungen, Langschilder, Schlüsselloch, Schlossstulp, der Putz am Kopfstück, Schraub- und Nagellöcher."),
            thinElements=T("The panels keep their true 12 mm as declared sheets; the 24 mm rails of the rack stay at their true size.", "Die Füllungen behalten als erklärte Platten ihre wahren 12 mm; die 24-mm-Riegel des Ständers bleiben in wahrer Größe."),
            hatching=T("End grain of the bearers hatched in the side elevation only.", "Hirnholz der Lagerhölzer nur in der Seitenansicht schraffiert."),
            styles=T("Body pen 0.35 mm, detail pen 0.18 mm, texture pen 0.13 mm for the largest paint flake on the lock rail and the scuffed band of the bottom rail.", "Körperstift 0,35 mm, Detailstift 0,18 mm, Texturstift 0,13 mm für die größte Abplatzung am mittleren Querfries und das abgestoßene Band des unteren Querfrieses."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
        200: dict(
            silhouette=T("Sign of 6 x 11 mm: the rack timber by timber, each side of the frame and its head as one block, the leaf as one slab with its four panels drawn on the pull face, a bar per lever.", "Zeichen von 6 x 11 mm: der Ständer Holz für Holz, jede Seite der Zarge und ihr Kopfstück als ein Block, das Türblatt als eine Platte mit den vier auf die Bandseite gezeichneten Füllungen, je Drücker ein Stab."),
            retained=T("Overall 1.20 x 0.90 x 2.17 m, the lean, the frame standing proud of the leaf on both sides and above, the four-panel division as drawn fields.", "Gesamtmaß 1,20 x 0,90 x 2,17 m, die Neigung, die Zarge, die beidseits und oben über das Türblatt vorsteht, die Vierfüllungsteilung als gezeichnete Felder."),
            merged=T("Lining and both architraves of a side into one block 80 x 184 mm, the leaf with its panels into one 40 mm slab, lever neck and grip into one 30 mm bar per side.", "Futter und beide Bekleidungen einer Seite zu einem Block 80 x 184 mm, das Türblatt mit seinen Füllungen zu einer 40-mm-Platte, Drückerhals und Griff je Seite zu einem 30-mm-Stab."),
            omitted=T("Hinges, plaster remnants, the sawn-off architrave foot and all surface traces.", "Bänder, Putzreste, der abgesägte Bekleidungsfuß und alle Oberflächenspuren."),
            thinElements=T("The two rails of the rack are widened from 24 mm to 30 mm; the 13 mm of lining that show inside the rebate are left to the leaf.", "Die zwei Riegel des Ständers sind von 24 mm auf 30 mm verstärkt; die 13 mm Futter, die im Falz sichtbar sind, sind dem Türblatt zugeschlagen."),
            hatching=T("No hatches.", "Keine Schraffuren."),
            styles=T("Body pen 0.25 mm, detail pen 0.13 mm for the panel fields.", "Körperstift 0,25 mm, Detailstift 0,13 mm für die Füllungsfelder."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
        500: dict(
            silhouette=T("Sign of 2.4 x 4.3 mm: the leaning portal with its leaf on two bearers, the posts and struts of the rack behind it and the rail across.", "Zeichen von 2,4 x 4,3 mm: das angelehnte Portal mit seinem Blatt auf zwei Lagerhölzern, dahinter die Pfosten und Streben des Ständers und der Riegel quer."),
            retained=T("Overall 1.20 x 0.90 x 2.17 m, the lean of 8 degrees, the A shape of post and strut in the front elevation, the leaf as its own turning part.", "Gesamtmaß 1,20 x 0,90 x 2,17 m, die Neigung von 8 Grad, die A-Form von Pfosten und Strebe in der Vorderansicht, das Türblatt als eigenes drehendes Teil."),
            merged=T("Lining and architraves into a portal of two 93 mm sides and a 93 mm head, the two rails into one, the lever set into one block per side.", "Futter und Bekleidungen zu einem Portal aus zwei 93-mm-Seiten und einem 93-mm-Kopfstück, die zwei Riegel zu einem, die Drückergarnitur zu je einem Block je Seite."),
            omitted=T("Stop batten, hinges, panels, plaster and all traces of use.", "Anschlagleiste, Bänder, Füllungen, Putz und alle Gebrauchsspuren."),
            thinElements=T("Widened to the smallest printable feature of 75 mm: the leaf from 40 mm to 75 mm thickness (towards the push side), posts and struts from 60 mm to 75 mm width, the rail from 24 mm to 75 mm thickness, each lever from 18 mm to a block of 120 x 75 x 75 mm.", "Auf das kleinste druckbare Merkmal von 75 mm verbreitert: das Türblatt von 40 mm auf 75 mm Dicke (zur Gegenbandseite hin), Pfosten und Streben von 60 mm auf 75 mm Breite, der Riegel von 24 mm auf 75 mm Dicke, jeder Drücker von 18 mm auf einen Block 120 x 75 x 75 mm."),
            hatching=T("No hatches.", "Keine Schraffuren."),
            styles=T("Body pen 0.18 mm.", "Körperstift 0,18 mm."),
            overlays=T("As at 1:50.", "Wie in 1:50.")),
    }[s]


VOLUME_DECISIONS = {
    50: [T("Body 1:50 is the door set as dismantled and as stored. The rack: two bearers 100 x 80 x 900 mm, a stop batten 40 x 40 mm across their front ends, two posts 60 x 80 mm leaning back by 8 degrees, two raking struts behind them and two rails 24 x 100 mm on the post backs. The frame: three lining boards 24 x 140 mm, the rebate-side architrave 80 x 26 mm with its stepped section and the far-side architrave 70 x 18 mm with its chamfer, each as two legs and a head piece that runs over them; the lock-side leg of the rebate-side architrave is sawn off 90 mm above the floor; five plaster remnants on the lining back. The leaf 885 x 2010 x 40 mm: two stiles and the top rail as a 14.5 mm lip layer over a 25.5 mm rebate body, lock rail, bottom rail, two muntins, four 12 mm panels with a 7.5 mm raised field each on the pull side, three hinges as a 15 mm knuckle pair, two brass plates and the two levers as neck and grip capsules of 18 mm on a bone that droops by 6 degrees; the lock forend in the rebate is a texture solid.", "Körper 1:50 ist das Türelement, wie es ausgebaut wurde und gelagert ist. Der Ständer: zwei Lagerhölzer 100 x 80 x 900 mm, eine Anschlagleiste 40 x 40 mm quer über ihren vorderen Enden, zwei um 8 Grad zurückgeneigte Pfosten 60 x 80 mm, dahinter zwei Streben und zwei Riegel 24 x 100 mm auf den Pfostenrücken. Die Zarge: drei Futterbretter 24 x 140 mm, die Falzbekleidung 80 x 26 mm mit gestuftem Querschnitt und die Zierbekleidung 70 x 18 mm mit Fase, je als zwei Schenkel und ein darüber durchlaufendes Querstück; der schlossseitige Schenkel der Falzbekleidung ist 90 mm über dem Boden abgesägt; fünf Putzreste auf dem Futterrücken. Das Türblatt 885 x 2010 x 40 mm: zwei Längsfriese und der obere Querfries als 14,5-mm-Überschlaglage über einem 25,5-mm-Falzkörper, mittlerer und unterer Querfries, zwei Mittelfriese, vier 12-mm-Füllungen mit je einer 7,5-mm-Abplattung auf der Bandseite, drei Bänder als 15-mm-Rollenpaar, zwei Messingschilder und die zwei Drücker als Hals- und Griffkapseln von 18 mm auf einem um 6 Grad hängenden Knochen; der Schlossstulp im Falz ist ein Texturkörper."),
         T("Thermal 1:50 references the body solids by region (leaf, frame with its plaster, hardware, rack). Structure 1:50: rack timbers, lining boards, architraves and leaf members are the members on their bones, the hinge knuckles are the joints of the leaf, one support under the bearers, mass markers at the centres of leaf and rack.", "Thermik 1:50 verweist nach Regionen auf die Körper (Türblatt, Zarge mit ihrem Putz, Beschläge, Ständer). Tragwerk 1:50: Ständerhölzer, Futterbretter, Bekleidungen und Friese sind die Bauteile auf ihren Knochen, die Bandrollen sind die Gelenke des Türblatts, ein Auflager unter den Lagerhölzern, Massenmarken in den Schwerpunkten von Türblatt und Ständer.")],
    100: [T("Body 1:100 keeps every rack timber and the three lining boards; the architraves are plain boards 80 x 26 mm and 70 x 18 mm (their steps of 8 mm are below 15 mm); the leaf is two stiles, three rails and two muntins of 40 mm in the rebate size 859 x 1997 mm, without the 13 mm lip, around four panels kept as true 12 mm sheets; each hinge is one block on the architrave, the levers are capsules without plates; one plaster remnant per jamb.", "Körper 1:100 behält jedes Ständerholz und die drei Futterbretter; die Bekleidungen sind glatte Bretter 80 x 26 mm und 70 x 18 mm (ihre Stufen von 8 mm liegen unter 15 mm); das Türblatt besteht aus zwei Längsfriesen, drei Querfriesen und zwei Mittelfriesen von 40 mm im Falzmaß 859 x 1997 mm, ohne den 13-mm-Überschlag, um vier Füllungen, die als wahre 12-mm-Platten erhalten sind; jedes Band ist ein Block auf der Bekleidung, die Drücker sind Kapseln ohne Schilder; je Seite ein Putzrest."),
          T("Thermal 1:100 references the body. Structure 1:100: the same members, the hinge blocks as joints.", "Thermik 1:100 verweist auf den Körper. Tragwerk 1:100: dieselben Bauteile, die Bandblöcke als Gelenke.")],
    200: [T("Body 1:200 is a new abstraction: the rack timber by timber with rails of 30 mm, each side of the frame one block 80 x 184 mm from the rebate edge outwards, the head one block 80 mm high, the leaf one slab 859 x 1997 x 40 mm and one 30 mm bar per lever; hinges, plaster and panels are below 30 mm and left out of the body.", "Körper 1:200 ist eine neue Abstraktion: der Ständer Holz für Holz mit Riegeln von 30 mm, jede Seite der Zarge ein Block 80 x 184 mm von der Falzkante nach außen, das Kopfstück ein 80 mm hoher Block, das Türblatt eine Platte 859 x 1997 x 40 mm und je Drücker ein 30-mm-Stab; Bänder, Putz und Füllungen liegen unter 30 mm und entfallen im Körper."),
          T("Thermal 1:200 references the body; Structure 1:200: rack timbers, frame blocks and the leaf slab are the members.", "Thermik 1:200 verweist auf den Körper; Tragwerk 1:200: Ständerhölzer, Zargenblöcke und die Türblattplatte sind die Bauteile.")],
    500: [T("Body 1:500 is twelve solids: two bearers, two posts and two struts widened to 75 mm, one rail of 75 mm, the frame as a portal of two sides 93 x 184 mm and a head of 93 mm, the leaf as a slab 837 x 1992 x 75 mm and one block of 120 x 75 x 75 mm per lever. The model is minimal: every part that turns or stays behind keeps one solid.", "Körper 1:500 besteht aus zwölf Körpern: zwei Lagerhölzern, zwei Pfosten und zwei Streben, auf 75 mm verbreitert, einem Riegel von 75 mm, der Zarge als Portal aus zwei Seiten 93 x 184 mm und einem Kopfstück von 93 mm, dem Türblatt als Platte 837 x 1992 x 75 mm und je Drücker einem Block 120 x 75 x 75 mm. Das Modell ist minimal: jedes Teil, das dreht oder zurückbleibt, behält einen Körper."),
          T("Thermal 1:500 references the body; Structure 1:500: the body solids of rack, frame and leaf as members.", "Thermik 1:500 verweist auf den Körper; Tragwerk 1:500: die Körper von Ständer, Zarge und Türblatt als Bauteile.")],
}

PENS = {50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.7}, 100: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5}, 200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES = {
    50: [{"id": "end-grain", "title": T("End grain of sawn timber", "Hirnholz von Schnittholz"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.6, "penMm": 0.13}, {"id": "plaster", "title": T("Plaster remnant", "Putzrest"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.13}],
    100: [{"id": "end-grain", "title": T("End grain of sawn timber", "Hirnholz von Schnittholz"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.45, "penMm": 0.13}],
    200: [], 500: [],
}

representations, volumes = {}, {}
for s in (500, 200, 100, 50):
    body, thermal, struct, ev, fv, pv = PARTS[s].lists()
    representations[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": HATCHES[s], "geometry": {"elevation": ev, "front": fv, "plan": pv}, "decisions": decisions(s)}
    volumes[str(s)] = {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": struct, "decisions": VOLUME_DECISIONS[s]}

NEW_TAGS = {"panel-door": T("panel door", "Füllungstür"), "door-frame": T("door frame", "Türzarge"), "architrave": T("architrave", "Bekleidung"), "oil-paint": T("oil paint", "Ölfarbe"), "lever-handle": T("lever handle", "Türdrücker"), "door-rack": T("door rack", "Türenständer"), "mortise-lock": T("mortise lock", "Einsteckschloss")}
TAG_IDS = ["component", "reclaimed", "door", "panel-door", "hinged-door", "door-frame", "architrave", "softwood", "pine", "solid-wood", "oil-paint", "brass", "lever-handle", "mortise-lock", "door-rack", "interior"]
TOP = round(max(leaned((x, Y0 + 2.085, ZW - 0.026))[1] for x in (0.0,)), 2)

asset = {
    "id": "reclaimed-panel-door",
    "category": "components",
    "title": T("Reclaimed Panel Door", "Gebrauchte Kassettentür"),
    "summary": T(f"A dismantled softwood four-panel door of about 1910, kept with its own frame: a rebated pine leaf of 885 x 2010 x 40 mm with stiles, rails, muntins and four fielded panels on three lift-off hinges, a mortise lock with a drooping brass lever on long plates, a lining of 24 x 140 mm boards with both architraves, {DOOR_KG} kg as a set and {TOTAL_KG} kg with its rack; the oil paint flaked in five places and scuffed along the bottom rail, one architrave foot sawn off, plaster of the old wall on the lining back; stored leaning in a door rack, carried out by two people, reinstalled in a wall opening and swinging open.", f"Eine ausgebaute Vierfüllungstür aus Nadelholz von etwa 1910, mit ihrer eigenen Zarge erhalten: ein gefälztes Kiefernblatt von 885 x 2010 x 40 mm mit Längs-, Quer- und Mittelfriesen und vier abgeplatteten Füllungen an drei Aufsatzbändern, ein Einsteckschloss mit hängendem Messingdrücker auf Langschildern, ein Futter aus Brettern 24 x 140 mm mit beiden Bekleidungen, {DKG} kg als Element und {KG} kg mit ihrem Ständer; die Ölfarbe an fünf Stellen abgeplatzt und entlang des unteren Querfrieses abgestoßen, ein Bekleidungsfuß abgesägt, Putz der alten Wand auf dem Futterrücken; in einem Türenständer angelehnt gelagert, von zwei Personen herausgetragen, in eine Wandöffnung wieder eingebaut und aufschwingend."),
    "tags": [{"id": t, "title": TAGS[t] if t in TAGS else NEW_TAGS[t]} for t in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES,
                   "notes": T("Type: a joiner-made, framed and panelled interior door of Central Europe of about 1900 to 1930, hinged on the left seen from the pull side, for a 140 mm wall (half-brick wall with plaster). The leaf size of 885 x 2010 mm is the given size of the piece; every other dimension is an authored estimate in the manner of the period: members 110, 160 and 200 mm wide and 40 mm thick, panels 12 mm, rebate 13 x 25.5 mm, clear opening 837 x 1992 mm, frame outer size 1023 x 2085 mm, hinges 250, 1005 and 1760 mm above the leaf foot, lever 1050 mm above the floor with a 55 mm backset. Masses are hand calculations from member volumes at 500 kg/m3 (authored estimates); section properties are those of the stated sections. Traces of use and dismantling are authored from the intake practice of component exchanges; nothing is measured.", "Typ: eine vom Schreiner gefertigte, gestemmte Innentür Mitteleuropas von etwa 1900 bis 1930, von der Bandseite gesehen links angeschlagen, für eine 140-mm-Wand (halbsteinige Wand mit Putz). Das Blattmaß von 885 x 2010 mm ist das vorgegebene Maß des Stücks; jedes andere Maß ist eine Schätzung nach Art der Zeit: Friese 110, 160 und 200 mm breit und 40 mm stark, Füllungen 12 mm, Falz 13 x 25,5 mm, lichte Öffnung 837 x 1992 mm, Zargenaußenmaß 1023 x 2085 mm, Bänder 250, 1005 und 1760 mm über dem Blattfuß, Drücker 1050 mm über dem Boden bei 55 mm Dornmaß. Massen sind Handrechnungen aus den Friesvolumen bei 500 kg/m3 (Schätzungen); Querschnittswerte sind die der genannten Querschnitte. Gebrauchs- und Ausbauspuren sind nach der Annahmepraxis von Bauteilbörsen gestaltet; nichts ist gemessen.")}),
    "dimensions": {"heightM": TOP, "widthM": 1.2, "depthM": 0.9, "massKg": TOTAL_KG},
    "materials": MATERIALS,
    "rig": {"kind": "mechanical", "root": "rack", "bones": [bone_json(b) for b in BONES]},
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
            T("The leaf is solid pine under an oil paint build-up of about 0.4 mm per side: R = 0.31 m2K/W through a 40 mm member and 0.10 m2K/W through a 12 mm panel edge, so the panels (about half of the leaf area) decide the heat flow through the closed door.", "Das Türblatt ist massive Kiefer unter einem Ölfarbaufbau von etwa 0,4 mm je Seite: R = 0,31 m2K/W durch einen 40-mm-Fries und 0,10 m2K/W durch einen 12-mm-Füllungsrand, die Füllungen (etwa die halbe Blattfläche) bestimmen also den Wärmestrom durch die geschlossene Tür."),
            T("Aged surfaces: the off-white oil paint has yellowed, is soiled and flaked, so its solar absorptance is taken as 0.45 instead of about 0.25 when new, emissivity 0.91 (authored estimate after Incropera); the brass has tarnished to an emissivity of about 0.22 instead of 0.03 when polished; the sawn spruce of the rack has greyed in the yard and absorbs 0.6.", "Gealterte Oberflächen: die gebrochen weiße Ölfarbe ist vergilbt, verschmutzt und abgeplatzt, daher gilt ein solarer Absorptionsgrad von 0,45 statt etwa 0,25 im Neuzustand, Emissionsgrad 0,91 (Schätzung nach Incropera); das Messing ist auf einen Emissionsgrad von etwa 0,22 statt 0,03 im polierten Zustand angelaufen; die sägeraue Fichte des Ständers ist im Hof vergraut und absorbiert 0,6."),
            T("The plaster remnants on the lining back (about 0.07 m2) are counted in the frame region; lever set and hinges are one hardware region with the brass as its material. Reinstalled, the lining back and the architrave backs (45 percent of the frame surface) are in contact with the wall at 18 degC.", "Die Putzreste auf dem Futterrücken (etwa 0,07 m2) zählen zur Region der Zarge; Drückergarnitur und Bänder sind eine Region der Beschläge mit dem Messing als Werkstoff. Eingebaut liegen Futterrücken und Bekleidungsrücken (45 Prozent der Zargenoberfläche) an der Wand von 18 degC an."),
        ],
    },
    "structure": {
        "gravityMS2": 9.80665, "dynamics": "quasi-static",
        "supports": ["rack-floor"],
        "assumptions": [
            T(f"Stored: the door set ({DOOR_KG} kg) stands on its rear foot edge on the two bearers and leans back by 8 degrees against the two posts; with its centre of mass about 1.02 m up and 0.09 m in front of that edge the posts take a horizontal thrust of about {THRUST_N} N at 1.95 m, which the raking struts carry down to the rear ends of the bearers; the stop batten keeps the foot from sliding. Rack and door ({TOTAL_KG} kg) rest on the two bearers. The lean is out of the plane of the planar solver of the archive, so this thrust is a hand calculation.", f"Gelagert: das Türelement ({DKG} kg) steht auf seiner hinteren Fußkante auf den zwei Lagerhölzern und lehnt um 8 Grad zurück an den zwei Pfosten; mit dem Schwerpunkt etwa 1,02 m hoch und 0,09 m vor dieser Kante nehmen die Pfosten in 1,95 m Höhe einen waagrechten Schub von etwa {THRUST_N} N auf, den die Streben zu den hinteren Enden der Lagerhölzer ableiten; die Anschlagleiste hält den Fuß gegen Rutschen. Ständer und Tür ({KG} kg) ruhen auf den zwei Lagerhölzern. Die Neigung liegt außerhalb der Ebene des ebenen Lösers des Archivs, dieser Schub ist daher eine Handrechnung."),
            T("Carried: two people hold the jambs 0.75 m above their feet (pins); the closed and latched leaf braces the three-sided frame, which has no sill. The rack stays on the ground on its own contact.", "Getragen: zwei Personen halten die Seiten 0,75 m über den Füßen (Gelenke); das geschlossene, eingefallene Türblatt steift die dreiseitige Zarge aus, die keine Schwelle hat. Der Ständer bleibt mit eigenem Kontakt am Boden."),
            T(f"Reinstalled: the leaf of {LEAF_KG} kg hangs on three hinges, the outer two 1.51 m apart, with its centre 0.45 m from the pin axis; the lower hinge carries the weight ({LEAF_KG * 9.80665:.0f} N), the outer pair takes the tipping moment as a horizontal couple of {LEAF_KG * 9.80665 * 0.45 / 1.51:.0f} N, tension at the upper and compression at the lower hinge, which the architrave and lining pass into the wall. The jamb members carry the section of the 24 x 140 mm lining board, the leaf the section of its two stiles acting as one frame.", f"Eingebaut: das Türblatt von {str(LEAF_KG).replace('.', ',')} kg hängt an drei Bändern, die äußeren zwei im Abstand von 1,51 m, sein Schwerpunkt liegt 0,45 m neben der Stiftachse; das untere Band trägt das Gewicht ({LEAF_KG * 9.80665:.0f} N), das äußere Paar nimmt das Kippmoment als waagrechtes Kräftepaar von {LEAF_KG * 9.80665 * 0.45 / 1.51:.0f} N auf, Zug am oberen und Druck am unteren Band, die Bekleidung und Futter in die Wand leiten. Die Seitenteile tragen den Querschnitt des Futterbretts 24 x 140 mm, das Türblatt den Querschnitt seiner zwei Längsfriese als ein Rahmen."),
            T(f"Open under the vertical test load: {TEST_N:.0f} N on the free top corner 0.88 m from the pin axis add a couple of {TEST_N * 0.88 / 1.51:.0f} N at the outer hinges and {TEST_N:.0f} N at the lower one. The open leaf lies across the frame plane, and the planar solver of the archive takes the load in the frame plane; the hinge couple out of that plane is this hand calculation.", f"Offen unter der lotrechten Prüflast: {TEST_N:.0f} N an der freien oberen Ecke 0,88 m neben der Stiftachse bringen ein Kräftepaar von {TEST_N * 0.88 / 1.51:.0f} N an den äußeren Bändern und {TEST_N:.0f} N am unteren Band hinzu. Das offene Türblatt steht quer zur Zargenebene, und der ebene Löser des Archivs nimmt die Last in der Zargenebene auf; das Bandkräftepaar aus dieser Ebene heraus ist diese Handrechnung."),
        ],
        "clinical": False,
    },
    "volumes": volumes,
    "presentation": {"defaultPose": "stored", "defaultClip": "swing-open-and-shut", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as fh:
    json.dump(doc, fh, ensure_ascii=False, indent=1)
print(f"[DEBUG] mass {TOTAL_KG} kg (door set {DOOR_KG} kg: leaf {LEAF_KG}, jambs {JAMB_KG} + {JAMB_LOCK_KG}, head {HEAD_KG}; rack {RACK_KG}); top {TOP} m; thrust {THRUST_N} N; solids " + ", ".join(f"1:{s} {len(volumes[str(s)]['body'])}/{len(volumes[str(s)]['thermal'])}/{len(volumes[str(s)]['structure'])}" for s in (50, 100, 200, 500)))
