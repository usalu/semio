"""🚸 Authoring script of `used-picket-playground-fence` (run it to regenerate `🔣️.json`): the hand-chosen numbers of a municipal timber picket fence around a playground, two prefabricated 2.50 m fields and a self-closing gate between four posts on H-anchors in concrete point footings, and the helpers that turn each part into its three 2D views and its body, thermal and structure solids per scale.

World rest metres: x ahead (the fence runs along x), y up, z left (the playground lies at +z, the pickets face the path at -z); origin on the ground in the middle of the gate opening.

@see ../../brief.md — the brief of this ticket
@see ../../../../../🌙️11/☀️22/USED-PARK-OBJECTS-STAFFAGE-COLLECTION/brief.md — the brief of the wave
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — "Front and plan views", "Solid placements", "Volume"
"""
import json
import math
import pathlib

SLUG = "used-picket-playground-fence"
XP = (-3.135, -0.545, 0.545, 3.135)
HP = 0.045
POST_Y = (0.05, 1.026, 1.05)
FOOT = {"h": 0.15, "d": 0.80}
ANCHOR = {"x": 0.03, "t": 0.006, "y0": -0.36, "y1": 0.24, "web": 0.044}
FIELDS = {"a": (-3.09, -0.59), "b": (0.59, 3.09)}
LEAF = (-0.485, 0.485)
RAILS = ((0.265, 0.335), (0.765, 0.835))
Z_RAIL = (-0.015, 0.025)
Z_PICKET = (-0.035, -0.015)
PICKET = {"w": 0.08, "y0": 0.05, "y1": 1.0, "pitch": 0.139, "margin": 0.0285, "r": 0.04}
HINGE = {"x": -0.489, "z": -0.047, "r": 0.012, "y": (0.30, 0.80)}
OPEN_DEG = -90.0
USE_DEG = -90.0
LIFT = 0.08
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
BANDS = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
PENS = {
    50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.7},
    100: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5},
    200: {"body": 0.25, "detail": None, "texture": None, "glazing": None, "ground": 0.35},
    500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
}
GREY, FRESH, ZINC, CONC = "pine-weathered", "pine-fresh", "zinc-weathered", "concrete-weathered"
DENSITY = {GREY: 520, FRESH: 520, ZINC: 7850, CONC: 2300}
TONE = {"picket": 0.56, "fresh": 0.86, "rail": 0.42, "post": 0.5, "steel": 0.36, "concrete": 0.66}

BONES = {"base": {"parent": None, "o": (0.0, 0.0), "t": 0.0, "z": 0.0, "len": 0.0}}
for _i, _x in enumerate(XP, 1):
    BONES[f"footing-{_i}"] = {"parent": "base", "o": (_x, 0.0), "t": -90.0, "z": 0.0, "len": FOOT["d"]}
    BONES[f"post-{_i}"] = {"parent": f"footing-{_i}", "o": (_x, 0.0), "t": 90.0, "z": 0.0, "len": POST_Y[2]}
for _f, _p in (("a", "post-1"), ("b", "post-3")):
    BONES[f"field-{_f}"] = {"parent": _p, "o": (FIELDS[_f][0], 0.0), "t": 0.0, "z": 0.0, "len": 2.5}
    BONES[f"pickets-{_f}"] = {"parent": f"field-{_f}", "o": (FIELDS[_f][0], 0.0), "t": 0.0, "z": 0.0, "len": 0.0}
BONES["gate-lift"] = {"parent": "post-2", "o": (HINGE["x"], 0.0), "t": 90.0, "z": HINGE["z"], "len": 0.0}
BONES["gate"] = {"parent": "gate-lift", "o": (HINGE["x"], 0.0), "t": 90.0, "z": HINGE["z"], "len": 1.0}
BONES["gate-pickets"] = {"parent": "gate", "o": (HINGE["x"], 0.0), "t": 90.0, "z": HINGE["z"], "len": 0.0}
MOVING = {"gate", "gate-pickets"}

REFERENCES = [
    ("fence-catalogue", "Catalogue-typical data of German suppliers of timber garden and playground fencing, 1990-2024, for picket fence fields (Lattenzaun, Staketenzaun): prefabricated fields 2.50 m long and 0.80 to 1.20 m high of planed pickets about 20 x 80 mm with rounded heads on two rails about 40 x 70 mm, posts 90 x 90 mm of pressure-impregnated pine on hot-dip galvanised H-shaped post anchors 600 x 91 x 60 mm set in concrete point footings, single gates about 1.00 m wide on two strap hinges with a self-closing spring and a drop latch; a product type, no brand."),
    ("din-18034-1", "DIN 18034-1:2020-10 Spielplaetze und Freiraeume zum Spielen, Teil 1: Anforderungen fuer Planung, Bau und Betrieb (playgrounds are to be enclosed towards roads, railways, water and similar hazards by an effective enclosure of at least 1 m height)."),
    ("din-en-1176-1", "DIN EN 1176-1:2017-12 Spielplatzgeraete und Spielplatzboeden, Teil 1: Allgemeine sicherheitstechnische Anforderungen und Pruefverfahren (entrapment of head, neck and fingers: completely bound openings are tested with the probes, a clear gap below 89 mm does not admit the small head probe; no sharp edges, projecting parts rounded; user loads of children)."),
    ("din-18040-3", "DIN 18040-3:2014-12 Barrierefreies Bauen, Planungsgrundlagen, Teil 3: Oeffentlicher Verkehrs- und Freiraum (clear passage width of gates and doors in public open space at least 0.90 m)."),
    ("en-1991-1-1", "DIN EN 1991-1-1:2010-12 Eurocode 1: Einwirkungen auf Tragwerke, Teil 1-1, with DIN EN 1991-1-1/NA (horizontal line loads on parapets and barriers, Table 6.12: 0.5 kN/m at the top edge for areas without crowding)."),
    ("en-338", "EN 338:2016 Structural timber, strength classes (C24: characteristic bending strength 24 MPa, mean modulus of elasticity 11 GPa, mean density 420 kg/m3 dry)."),
    ("din-68800", "DIN 68800-1:2019-06 and DIN 68800-2:2022-02 Holzschutz (use class 3.2 for weathered timber clear of the ground: pressure impregnation of pine sapwood, posts kept clear of the ground on steel post anchors, picket feet 50 mm above the ground)."),
    ("iso-1461", "DIN EN ISO 1461:2009-10 Durch Feuerverzinken auf Stahl aufgebrachte Zinkueberzuege (hot-dip galvanised coatings of post anchors and gate fittings)."),
    ("din-en-206", "DIN EN 206:2021-06 Beton (C20/25 normal-weight concrete, density about 2300 kg/m3 unreinforced) and the frost-free founding depth of 0.80 m usual in Germany."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values (softwood 0.13 W/mK and 1600 J/kgK; concrete 1.65 W/mK and 1000 J/kgK; steel 50 W/mK and 450 J/kgK)."),
    ("feist-hon-1984", "Feist, W. C. and Hon, D. N.-S. (1984): Chemistry of weathering and protection, in: The Chemistry of Solid Wood, Advances in Chemistry 207, American Chemical Society (photodegradation of lignin, silver-grey surface of weathered softwood)."),
    ("duffie-beckman-2013", "Duffie, J. A. and Beckman, W. A. (2013): Solar Engineering of Thermal Processes, 4th ed., Wiley (solar absorptance and emittance of building surfaces: weathered galvanised steel, concrete, wood)."),
    ("playground-inspection-practice", "Practice of playground inspectors after DIN EN 1176-7:2020-06 (installation, inspection, maintenance and operation) for gates of fenced playgrounds: opening outwards away from the play area, self-closing slowly enough for a child to pass, gaps at the hinge and latch side of at least 12 mm against finger crushing; guidance, not a normative figure."),
]


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def r5(value):
    """🔢 Rounds a coordinate to 0.01 mm and removes negative zero."""
    out = round(value, 5)
    return 0.0 if out == 0 else out


def local(bone, x, y):
    """📐 World rest point (x, y) to the bone-local (u, v) of `bone`."""
    ox, oy = BONES[bone]["o"]
    t = math.radians(BONES[bone]["t"])
    dx, dy = x - ox, y - oy
    return (r5(dx * math.cos(t) + dy * math.sin(t)), r5(-dx * math.sin(t) + dy * math.cos(t)))


def tx(en, de):
    """🌐 A bilingual text, English first."""
    return {"en": en, "de": de}


def rect_pts(x0, x1, y0, y1):
    """⬛ The four corners of an axis-aligned world rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def bbox(pts):
    """📦 The bounding box (x0, x1, y0, y1) of points."""
    return (min(p[0] for p in pts), max(p[0] for p in pts), min(p[1] for p in pts), max(p[1] for p in pts))


def area_centroid(pts):
    """⚖️ Shoelace area, centroid and perimeter of a simple polygon."""
    a = cx = cy = per = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        c = x0 * y1 - x1 * y0
        a += c
        cx += (x0 + x1) * c
        cy += (y0 + y1) * c
        per += math.hypot(x1 - x0, y1 - y0)
    a /= 2
    return abs(a), (cx / (6 * a), cy / (6 * a)), per


def g_rect(x0, y0, x1, y1):
    """⬜ Rectangle shape geometry from two corners."""
    return {"kind": "rect", "x": r5(min(x0, x1)), "y": r5(min(y0, y1)), "w": r5(abs(x1 - x0)), "h": r5(abs(y1 - y0))}


def g_poly(points, closed=True):
    """🔺 Polygon or polyline shape geometry."""
    return {"kind": "poly", "points": [[r5(x), r5(y)] for x, y in points], "closed": closed}


def g_ellipse(cx, cy, rx, ry):
    """🥚 Ellipse shape geometry."""
    return {"kind": "ellipse", "cx": r5(cx), "cy": r5(cy), "rx": r5(rx), "ry": r5(ry)}


def shape(sid, bone, role, order, filled, tone, geom, region, material, hatch=None, solid=None, pen=None):
    """✏️ One authored 2D shape."""
    out = {"id": sid, "bone": bone, "role": role, "z": round(order, 4), "filled": filled, "tone": tone}
    out.update(geom)
    out["region"] = region
    out["material"] = material
    if hatch:
        out["hatch"] = hatch
    if pen:
        out["penMm"] = pen
    if solid:
        out["solid"] = solid
    return out


class Part:
    """🧩 One physical part: a prism along the lateral axis (world profile `pts` swept from z0 to z1) or an upright cylinder (`cyl` = x, z, radius, y0, y1), drawn `n` times at the world step `step` along the fence."""

    def __init__(self, pid, bone, region, material, tone, pts=None, z0=0.0, z1=0.0, cyl=None, n=1, step=0.0, role="body", hatch=None, envelope=False, load=None, pen=None):
        self.id, self.bone, self.region, self.material, self.tone = pid, bone, region, material, tone
        self.pts, self.z0, self.z1, self.cyl, self.n, self.step = pts, z0, z1, cyl, n, step
        self.role, self.hatch, self.envelope, self.load, self.pen = role, hatch, envelope, load, pen

    def measure(self):
        """⚖️ Volume (m3), outer surface (m2) and world rest centre (x, y) of all copies of the part."""
        if self.cyl:
            x, _, r, y0, y1 = self.cyl
            return math.pi * r * r * (y1 - y0), 2 * math.pi * r * (y1 - y0) + 2 * math.pi * r * r, (x, (y0 + y1) / 2)
        a, (cx, cy), per = area_centroid(self.pts)
        d = self.z1 - self.z0
        return a * d * self.n, (2 * a + per * d) * self.n, (cx + self.step * (self.n - 1) / 2, cy)


def emit(k, p):
    """🖨️ The 2D shapes of part p in the three views and its body solid at scale k, with the thermal reference and, for a load-bearing part, the structure reference."""
    b = p.bone
    bz = BONES[b]["z"]
    moving = b in MOVING
    flags = {"envelope": True} if p.envelope else {}
    base = {"id": p.id, "bone": b, "material": p.material, "role": p.role, "tone": p.tone}
    if p.cyl:
        x, z, r, y0, y1 = p.cyl
        (u0, v), (u1, _) = sorted((local(b, x, y0), local(b, x, y1)))
        k.body.append({**base, "kind": "revolve", "profile": [[u0, 0], [u0, r5(r)], [u1, r5(r)], [u1, 0]], "axis": [1, 0, 0], "origin": [0, v, r5(z - bz)]})
        k.elev.append(shape(p.id, b, p.role, 10 - (z - r), True, p.tone, g_rect(u0, v - r, u1, v + r), p.region, p.material))
        k.front.append(shape(p.id, b, p.role, 10 + x + r, True, p.tone, g_rect(z - r, y0, z + r, y1), p.region, p.material))
        k.plan.append(shape(p.id, b, p.role, 10 + y1, True, p.tone, g_ellipse(x, z, r, r), p.region, p.material))
    else:
        lp = [local(b, x, y) for x, y in p.pts]
        du, dv = local(b, BONES[b]["o"][0] + p.step, BONES[b]["o"][1])
        boxy = len(p.pts) == 4 and len({round(q[0], 6) for q in p.pts}) == 2 and len({round(q[1], 6) for q in p.pts}) == 2
        u0, u1, v0, v1 = bbox(lp)
        if boxy:
            solid = {**base, "kind": "box", "size": [r5(u1 - u0), r5(v1 - v0), r5(p.z1 - p.z0)], "transform": {"translation": [r5((u0 + u1) / 2), r5((v0 + v1) / 2), r5((p.z0 + p.z1) / 2 - bz)]}, **flags}
        else:
            solid = {**base, "kind": "extrude", "profile": [[u, v] for u, v in lp], "plane": "xy", "from": r5(p.z0 - bz), "to": r5(p.z1 - bz), **flags}
        if p.n > 1:
            solid["repeat"] = {"count": p.n, "translation": [du, dv, 0]}
        k.body.append(solid)
        x0, x1, y0, y1 = bbox(p.pts)
        for i in range(p.n):
            sid = p.id if p.n == 1 else f"{p.id}-{i + 1:02d}"
            sx = p.step * i
            el = g_rect(u0 + du * i, v0 + dv * i, u1 + du * i, v1 + dv * i) if boxy else g_poly([(u + du * i, v + dv * i) for u, v in lp])
            oe, of_, op = 10 - p.z0, 10 + x1 + sx, 10 + y1
            if moving:
                sol = {"kind": "extruded", "sweep": "w", "z0": r5(p.z0), "z1": r5(p.z1)}
                k.elev.append(shape(sid, b, p.role, oe, True, p.tone, el, p.region, p.material, solid=sol, pen=p.pen))
                k.front.append(shape(sid, b, p.role, of_, True, p.tone, el, p.region, p.material, solid=sol, pen=p.pen))
                k.plan.append(shape(sid, b, p.role, op, True, p.tone, el, p.region, p.material, solid=sol, pen=p.pen))
            else:
                k.elev.append(shape(sid, b, p.role, oe, True, p.tone, el, p.region, p.material, hatch=p.hatch, pen=p.pen))
                k.front.append(shape(sid, b, p.role, of_, True, p.tone, g_rect(p.z0, y0, p.z1, y1), p.region, p.material, pen=p.pen))
                k.plan.append(shape(sid, b, p.role, op, True, p.tone, g_rect(x0 + sx, p.z0, x1 + sx, p.z1), p.region, p.material, pen=p.pen))
    k.thermal.append({"id": "th-" + p.id, "of": p.id, "region": p.region})
    if p.load:
        k.structure.append({"id": "st-" + p.id, "of": p.id, "member": p.load[0], "part": p.load[1]})


def head(s, x0, y0=PICKET["y0"], y1=PICKET["y1"], w=PICKET["w"]):
    """🪵 World profile of one picket from x0: a half-round head of eight chords at 1:50, a chamfered head at 1:100, a square end coarser."""
    if s == 50:
        r = w / 2
        arc = [(x0 + r + r * math.cos(math.radians(a)), y1 - r + r * math.sin(math.radians(a))) for a in (0, 22.5, 45, 67.5, 90, 112.5, 135, 157.5, 180)]
        return [(x0, y0), (x0 + w, y0)] + arc
    if s == 100:
        return [(x0, y0), (x0 + w, y0), (x0 + w, y1 - 0.025), (x0 + w - 0.025, y1), (x0 + 0.025, y1), (x0, y1 - 0.025)]
    return rect_pts(x0, x0 + w, y0, y1)


def turned(pts, pivot, deg):
    """🔄 Points turned counter-clockwise by deg about the pivot."""
    a = math.radians(deg)
    return [(pivot[0] + (x - pivot[0]) * math.cos(a) - (y - pivot[1]) * math.sin(a), pivot[1] + (x - pivot[0]) * math.sin(a) + (y - pivot[1]) * math.cos(a)) for x, y in pts]


def rows(s, out):
    """🪜 The picket rows of scale 1:s: the true rows of 18, 18 and 7 pickets at 1:50 and 1:100 with the replaced, the chipped and (at 1:50) the leaning picket, typified pales coarser; the rows are drawn with a finer pen so that their gaps print over the whole band."""
    w, zp = PICKET["w"], Z_PICKET
    pen = {50: 0.25, 100: 0.18, 200: 0.13, 500: None}[s]

    def runs_of(special, count):
        runs, start = [], 0
        for i in sorted(special) + [count]:
            if i > start:
                runs.append((start, i - start))
            start = i + 1
        return runs

    if s <= 100:
        for f, special in (("a", {10: "fresh"}), ("b", {6: "chipped", 13: "leaning"} if s == 50 else {6: "chipped"})):
            x0 = FIELDS[f][0] + PICKET["margin"]
            for j, (first, n) in enumerate(runs_of(special, 18), 1):
                out.append(Part(f"picket-{f}{j}", f"pickets-{f}", "pickets-grey", GREY, TONE["picket"], head(s, x0 + first * PICKET["pitch"]), *zp, n=n, step=PICKET["pitch"], pen=pen))
            for i, what in special.items():
                xi = x0 + i * PICKET["pitch"]
                if what == "fresh":
                    out.append(Part("picket-fresh", f"pickets-{f}", "picket-fresh", FRESH, TONE["fresh"], head(s, xi), *zp, pen=pen))
                elif what == "chipped":
                    top = [(xi + w, 0.94), (xi + 0.05, 0.925), (xi + 0.03, 0.965), (xi, 0.95)] if s == 50 else [(xi + w, 0.94), (xi, 0.955)]
                    out.append(Part("picket-chipped", f"pickets-{f}", "pickets-grey", GREY, TONE["picket"], [(xi, 0.05), (xi + w, 0.05)] + top, *zp, pen=pen))
                else:
                    out.append(Part("picket-leaning", f"pickets-{f}", "pickets-grey", GREY, TONE["picket"], turned(head(s, xi), (xi + w / 2, 0.30), -1.6), *zp, pen=pen))
        out.append(Part("gate-picket", "gate-pickets", "pickets-grey", GREY, TONE["picket"], head(s, LEAF[0] + 0.028), *zp, n=7, step=PICKET["pitch"], pen=pen))
        return
    if s == 200:
        pw, pitch, zt = 0.10, 0.21, (-0.04, -0.01)
        for f, special in (("a", {7: "fresh"}), ("b", {4: "chipped"})):
            x0 = FIELDS[f][0] + 0.045
            for j, (first, n) in enumerate(runs_of(special, 12), 1):
                out.append(Part(f"pale-{f}{j}", f"pickets-{f}", "pickets-grey", GREY, TONE["picket"], rect_pts(x0 + first * pitch, x0 + first * pitch + pw, 0.05, 1.0), *zt, n=n, step=pitch, envelope=True, pen=pen))
            for i, what in special.items():
                xi = x0 + i * pitch
                if what == "fresh":
                    out.append(Part("pale-fresh", f"pickets-{f}", "picket-fresh", FRESH, TONE["fresh"], rect_pts(xi, xi + pw, 0.05, 1.0), *zt, envelope=True, pen=pen))
                else:
                    out.append(Part("pale-chipped", f"pickets-{f}", "pickets-grey", GREY, TONE["picket"], rect_pts(xi, xi + pw, 0.05, 0.95), *zt, envelope=True, pen=pen))
        out.append(Part("gate-pale", "gate-pickets", "pickets-grey", GREY, TONE["picket"], rect_pts(LEAF[0] + 0.015, LEAF[0] + 0.015 + pw, 0.05, 1.0), *zt, n=5, step=pitch, envelope=True, pen=pen))
        return
    pw, pitch, zt = 0.20, 0.5725, (-0.0375, 0.0375)
    for f in ("a", "b"):
        x0 = FIELDS[f][0] + 0.005
        if f == "a":
            out.append(Part("pale-a1", "pickets-a", "pickets-grey", GREY, TONE["picket"], rect_pts(x0, x0 + pw, 0.05, 1.0), *zt, n=2, step=pitch, envelope=True))
            out.append(Part("pale-fresh", "pickets-a", "picket-fresh", FRESH, TONE["fresh"], rect_pts(x0 + 2 * pitch, x0 + 2 * pitch + pw, 0.05, 1.0), *zt, envelope=True))
            out.append(Part("pale-a2", "pickets-a", "pickets-grey", GREY, TONE["picket"], rect_pts(x0 + 3 * pitch, x0 + 3 * pitch + pw, 0.05, 1.0), *zt, n=2, step=pitch, envelope=True))
        else:
            out.append(Part("pale-b1", "pickets-b", "pickets-grey", GREY, TONE["picket"], rect_pts(x0, x0 + pw, 0.05, 1.0), *zt, n=5, step=pitch, envelope=True))
    out.append(Part("gate-pale", "gate-pickets", "pickets-grey", GREY, TONE["picket"], rect_pts(LEAF[0], LEAF[0] + pw, 0.05, 1.0), *zt, n=2, step=LEAF[1] - LEAF[0] - pw, envelope=True))


def parts(s):
    """🧱 The hand-chosen parts of scale 1:s; each scale is its own model for its smallest feature."""
    out = []
    conc_hatch = "concrete-stipple" if s <= 100 else None
    grain = "timber-grain" if s == 50 else None
    hp = HP if s < 500 else 0.05
    for i, x in enumerate(XP, 1):
        fb, pb = f"footing-{i}", f"post-{i}"
        out.append(Part(fb, fb, "footing-concrete", CONC, TONE["concrete"], rect_pts(x - FOOT["h"], x + FOOT["h"], -FOOT["d"], 0.0), -FOOT["h"], FOOT["h"], hatch=conc_hatch, load=(fb, "member")))
        ax, ay0, ay1 = ANCHOR["x"], ANCHOR["y0"], ANCHOR["y1"]
        if s == 50:
            for side, za, zb in (("n", -HP - ANCHOR["t"], -HP), ("f", HP, HP + ANCHOR["t"])):
                out.append(Part(f"anchor-{i}{side}", fb, "steel-zinc", ZINC, TONE["steel"], rect_pts(x - ax, x + ax, ay0, ay1), za, zb, load=(fb, "member")))
            out.append(Part(f"anchor-{i}w", fb, "steel-zinc", ZINC, TONE["steel"], rect_pts(x - ax, x + ax, ANCHOR["web"], POST_Y[0]), -HP, HP, load=(fb, "member")))
        elif s == 100:
            for side, za, zb in (("n", -HP - 0.015, -HP), ("f", HP, HP + 0.015)):
                out.append(Part(f"anchor-{i}{side}", fb, "steel-zinc", ZINC, TONE["steel"], rect_pts(x - ax, x + ax, ay0, ay1), za, zb, load=(fb, "member")))
        elif s == 200:
            out.append(Part(f"shoe-{i}", fb, "steel-zinc", ZINC, TONE["steel"], rect_pts(x - 0.075, x + 0.075, 0.0, ay1), -0.075, 0.075, load=(fb, "member")))
        else:
            out.append(Part(f"shoe-{i}", fb, "steel-zinc", ZINC, TONE["steel"], rect_pts(x - 0.05, x + 0.05, 0.0, 0.075), -0.05, 0.05, load=(fb, "member")))
        if s <= 100:
            post = [(x - HP, POST_Y[0]), (x + HP, POST_Y[0]), (x + HP, POST_Y[1]), (x, POST_Y[2]), (x - HP, POST_Y[1])]
        elif s == 200:
            post = rect_pts(x - HP, x + HP, POST_Y[0], POST_Y[2])
        else:
            post = rect_pts(x - hp, x + hp, 0.075, POST_Y[2])
        out.append(Part(pb, pb, "frame-grey", GREY, TONE["post"], post, -hp, hp, hatch=grain, load=(pb, "member")))
    zr = {50: Z_RAIL, 100: Z_RAIL, 200: (-0.01, 0.03), 500: (-0.0375, 0.0375)}[s]
    rails = RAILS if s < 500 else ((0.2625, 0.3375), (0.7625, 0.8375))
    for f, (xa, xb) in FIELDS.items():
        if s == 500:
            xa, xb = xa + 0.005, xb - 0.005
        for name, (ya, yb) in zip(("lower", "upper"), rails):
            out.append(Part(f"rail-{f}-{name}", f"field-{f}", "frame-grey", GREY, TONE["rail"], rect_pts(xa, xb, ya, yb), *zr, load=(f"field-{f}", "member")))
    for name, (ya, yb) in zip(("lower", "upper"), rails):
        out.append(Part(f"gate-rail-{name}", "gate", "frame-grey", GREY, TONE["rail"], rect_pts(LEAF[0], LEAF[1], ya, yb), *zr, load=("gate", "member")))
    if s <= 200:
        out.append(Part("gate-brace", "gate", "frame-grey", GREY, TONE["rail"], [(LEAF[0], RAILS[0][1]), (LEAF[0] + 0.145, RAILS[0][1]), (LEAF[1], RAILS[1][0]), (LEAF[1] - 0.145, RAILS[1][0])], *zr, load=("gate", "member")))
    rows(s, out)
    hx, hz, hr = HINGE["x"], HINGE["z"], HINGE["r"]
    for name, yh in zip(("lower", "upper"), HINGE["y"]):
        if s == 50:
            out.append(Part(f"pintle-plate-{name}", "post-2", "steel-zinc", ZINC, TONE["steel"], rect_pts(-0.56, -0.50, yh - 0.06, yh + 0.06), -HP - 0.006, -HP, load=("gate", "joint")))
            out.append(Part(f"hinge-barrel-{name}", "post-2", "steel-zinc", ZINC, TONE["steel"], cyl=(hx, hz, hr, yh - 0.06, yh + 0.06), load=("gate", "joint")))
            out.append(Part(f"strap-{name}", "gate", "steel-zinc", ZINC, TONE["steel"], rect_pts(LEAF[0], -0.20, yh - 0.02, yh + 0.02), -0.041, -0.035, load=("gate", "joint")))
        elif s == 100:
            out.append(Part(f"hinge-{name}", "post-2", "steel-zinc", ZINC, TONE["steel"], rect_pts(-0.53, -0.4775, yh - 0.06, yh + 0.06), -0.069, -HP, load=("gate", "joint")))
            out.append(Part(f"strap-{name}", "gate", "steel-zinc", ZINC, TONE["steel"], rect_pts(-0.4775, -0.20, yh - 0.02, yh + 0.02), -0.05, -0.035, load=("gate", "joint")))
        elif s == 200:
            out.append(Part(f"hinge-{name}", "post-2", "steel-zinc", ZINC, TONE["steel"], rect_pts(-0.53, -0.47, yh - 0.06, yh + 0.06), -0.075, -HP, load=("gate", "joint")))
            out.append(Part(f"strap-{name}", "gate", "steel-zinc", ZINC, TONE["steel"], rect_pts(-0.47, -0.25, yh - 0.03, yh + 0.03), -0.07, -0.04, load=("gate", "joint")))
    if s <= 200:
        zl = {50: (-0.055, -0.035), 100: (-0.055, -0.035), 200: (-0.07, -0.04)}[s]
        yl = (0.76, 0.82) if s < 200 else (0.75, 0.83)
        out.append(Part("latch", "gate", "steel-zinc", ZINC, TONE["steel"], rect_pts(0.385, 0.488 if s < 200 else LEAF[1], *yl), *zl))
    if s <= 100:
        zk = (-HP - 0.008, -HP) if s == 50 else (-HP - 0.015, -HP)
        out.append(Part("latch-keeper", "post-3", "steel-zinc", ZINC, TONE["steel"], rect_pts(0.488, 0.56, 0.765, 0.815), *zk))
    return out


class Scale:
    """🗂️ The lists of one scale while it is built."""

    def __init__(self, s):
        self.s = s
        self.body, self.thermal, self.structure, self.elev, self.front, self.plan = [], [], [], [], [], []


def masses():
    """⚖️ Mass (kg) and world rest centre of every bone from volume x density of the 1:50 parts, and the outer area (m2) of every thermal region."""
    acc, area = {}, {}
    for p in parts(50):
        vol, surf, (cx, cy) = p.measure()
        m = vol * DENSITY[p.material]
        a = acc.setdefault(p.bone, [0.0, 0.0, 0.0])
        a[0] += m
        a[1] += m * cx
        a[2] += m * cy
        area[p.region] = area.get(p.region, 0.0) + surf
    return {b: (a[0], a[1] / a[0], a[2] / a[0]) for b, a in acc.items()}, area


def path_local(bone, lines):
    """〰️ SVG path of world polylines in the bone-local frame of `bone`."""
    return " ".join("M " + " L ".join(f"{u} {v}" for u, v in (local(bone, x, y) for x, y in line)) for line in lines)


def circles_local(bone, centres, r):
    """⭕ SVG path of circles of radius r at world centres in the bone-local frame of `bone`."""
    out = []
    for x, y in centres:
        u, v = local(bone, x, y)
        out.append(f"M {r5(u + r)} {v} A {r} {r} 0 1 1 {r5(u - r)} {v} A {r} {r} 0 1 1 {r5(u + r)} {v}")
    return " ".join(out)


def stroke(sid, bone, role, tone, d, region, material):
    """🖊️ An open stroke shape above the parts."""
    return shape(sid, bone, role, 12, False, tone, {"kind": "path", "d": d}, region, material)


def traces(k):
    """🍂 The traces of use and weather as strokes at 1:50 and 1:100: drying checks, screw heads, algae at the picket feet, anchor bolts, rust runs, sticker residue and the kicked gate."""
    s = k.s
    if s > 100:
        return
    for i, x in enumerate(XP, 1):
        pb, fb = f"post-{i}", f"footing-{i}"
        checks = [[(x - 0.016, 0.22), (x - 0.013, 0.50), (x - 0.017, 0.86)]] + ([[(x + 0.021, 0.42), (x + 0.018, 0.70), (x + 0.020, 0.97)]] if s == 50 else [])
        k.elev.append(stroke(f"post-checks-{i}", pb, "detail", 0.25, path_local(pb, checks), "frame-grey", GREY))
        k.plan.append(shape(f"post-ridge-{i}", pb, "detail", 12, False, 0.25, g_poly([(x, -HP), (x, HP)], False), "frame-grey", GREY))
        if s == 50:
            k.elev.append(stroke(f"anchor-bolts-{i}", fb, "detail", 0.2, circles_local(fb, [(x, 0.10), (x, 0.19)], 0.009), "steel-zinc", ZINC))
    k.front.append(shape("post-checks-front", "post-4", "detail", 12, False, 0.25, {"kind": "path", "d": "M -0.014 0.25 L -0.011 0.55 L -0.015 0.9" + (" M 0.02 0.45 L 0.017 0.98" if s == 50 else "")}, "frame-grey", GREY))
    if s == 100:
        return
    for f in ("a", "b"):
        b = f"pickets-{f}"
        x0 = FIELDS[f][0] + PICKET["margin"]
        algae = []
        for i in range(18):
            xi = x0 + i * PICKET["pitch"]
            algae += [[(xi + 0.008, 0.085), (xi + 0.072, 0.085)], [(xi + 0.02, 0.12 + 0.012 * (i % 3)), (xi + 0.06, 0.12 + 0.012 * (i % 3))]]
        k.elev.append(stroke(f"algae-{f}", b, "texture", 0.3, path_local(b, algae), "pickets-grey", GREY))
        grain = []
        for i in ((1, 4, 8, 15) if f == "a" else (2, 9, 11, 16)):
            xi = x0 + i * PICKET["pitch"]
            grain.append([(xi + 0.03 + 0.004 * (i % 2), 0.46), (xi + 0.034, 0.66), (xi + 0.03, 0.9 - 0.02 * (i % 3))])
        k.elev.append(stroke(f"picket-checks-{f}", b, "detail", 0.3, path_local(b, grain), "pickets-grey", GREY))
    k.elev.append(stroke("sticker-residue", "post-3", "texture", 0.3, path_local("post-3", [[(0.513, 0.52), (0.572, 0.52), (0.572, 0.60), (0.513, 0.60), (0.513, 0.52)], [(0.52, 0.535), (0.56, 0.585)], [(0.53, 0.53), (0.566, 0.574)]]), "frame-grey", GREY))
    k.elev.append(stroke("rust-runs-latch", "post-3", "texture", 0.3, path_local("post-3", [[(0.515, 0.765), (0.516, 0.69)], [(0.535, 0.765), (0.534, 0.71)], [(0.552, 0.765), (0.553, 0.73)]]), "frame-grey", GREY))
    k.elev.append(stroke("rust-runs-hinges", "post-2", "texture", 0.3, path_local("post-2", [[(-0.55, 0.74), (-0.551, 0.66)], [(-0.52, 0.74), (-0.519, 0.69)], [(-0.545, 0.24), (-0.546, 0.26)]]), "frame-grey", GREY))
    face = {"kind": "extruded", "sweep": "w", "z0": r5(Z_PICKET[0] - 0.0002), "z1": r5(Z_PICKET[0])}
    for j, (xc, yc, w, h) in enumerate(((-0.278, 0.13, 0.05, 0.02), (0.0, 0.136, 0.052, 0.022), (0.278, 0.124, 0.048, 0.02)), 1):
        scuff = [(xc - w / 2, yc - h / 2), (xc + w / 2, yc), (xc + w / 2 - 0.004, yc + h / 2), (xc - w / 2 + 0.006, yc + h / 3)]
        k.elev.append(shape(f"kick-scuff-{j}", "gate-pickets", "detail", 12, True, 0.8, g_poly([local("gate-pickets", x, y) for x, y in scuff]), "pickets-grey", GREY, solid=face))


def structure_extras(k, total):
    """🏗️ The hinge bolts that tie the straps through the pickets to the gate rails, the mass markers and the support blocks of scale k."""
    s, f = k.s, FEATURE[k.s]
    joint = {"material": ZINC, "role": "detail", "tone": 0.2, "member": "gate", "part": "joint"}
    for name, yh in zip(("lower", "upper"), HINGE["y"]):
        if s <= 100:
            r, z0 = (0.005, -0.041) if s == 50 else (0.0075, -0.05)
            for j, x in enumerate((-0.417, -0.278), 1):
                u, v = local("gate", x, yh)
                k.structure.append({"id": f"st-hinge-bolt-{name}-{j}", "kind": "revolve", "bone": "gate", "profile": [[r5(z0 - HINGE["z"]), 0], [r5(z0 - HINGE["z"]), r], [r5(Z_RAIL[1] - HINGE["z"]), r], [r5(Z_RAIL[1] - HINGE["z"]), 0]], "axis": [0, 0, 1], "origin": [u, v, 0], **joint})
        elif s == 200:
            u, v = local("gate", -0.36, yh)
            k.structure.append({"id": f"st-hinge-bolt-{name}", "kind": "box", "bone": "gate", "size": [0.03, 0.03, 0.1], "transform": {"translation": [u, v, r5(-0.02 - HINGE["z"])]}, **joint})
    if s == 500:
        u, v = local("post-2", -0.49, 0.55)
        k.structure.append({"id": "st-hinge", "kind": "box", "bone": "post-2", "size": [0.6, 0.075, 0.075], "transform": {"translation": [u, v, 0]}, **joint})
    mr = {50: 0.02, 100: 0.025, 200: 0.03, 500: 0.04}[s]
    if s == 200:
        u, v = local("gate", 0.4425, 0.79)
        k.structure.append({"id": "st-latch", "kind": "box", "bone": "gate", "size": [0.08, 0.115, 0.07], "transform": {"translation": [u, v, r5(-0.035 - HINGE["z"])]}, **joint})
    seat = {}
    for p in parts(s):
        if p.bone not in seat or p.id.endswith("rail-upper"):
            (x0, x1, y0, y1), wide = bbox(p.pts), p.bone.startswith("footing") or p.bone.startswith("post")
            seat[p.bone] = ((x0 + x1) / 2, None if wide or "pick" in p.bone else (y0 + y1) / 2, (p.z0 + p.z1) / 2)
    for bone, (m, cx, cy) in total.items():
        sx, sy, sz = seat[bone]
        u, v = local(bone, sx if "pick" in bone else cx, sy if sy is not None else cy)
        k.structure.append({"id": "mass-" + bone, "kind": "ellipsoid", "bone": bone, "material": CONC if bone.startswith("footing") else GREY, "role": "detail", "tone": 0.15, "radii": [mr, mr, mr], "transform": {"translation": [u, v, r5(sz - BONES[bone]["z"])]}, "member": bone, "part": "mass"})
    for i in range(1, 5):
        k.structure.append({"id": f"support-footing-{i}", "kind": "box", "bone": f"footing-{i}", "material": CONC, "role": "detail", "tone": 0.1, "size": [f, 2 * FOOT["h"], 2 * FOOT["h"]], "transform": {"translation": [r5(FOOT["d"] - f / 2), 0, 0]}, "member": f"footing-{i}", "part": "support", "anchor": f"footing-base-{i}"})


def build(s):
    """🏗️ All lists of scale 1:s."""
    k = Scale(s)
    for p in parts(s):
        emit(k, p)
    return k


def materials():
    """🧱 The four materials with their thermal and structural values."""
    return [
        {"id": GREY, "title": tx("Pressure-impregnated pine, weathered silver-grey and checked", "Kesseldruckimprägnierte Kiefer, silbergrau verwittert und rissig"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 520, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000.0, "strengthPa": 24000000.0, "source": "authored-estimate", "reference": "feist-hon-1984"},
        {"id": FRESH, "title": tx("Pressure-impregnated pine, fresh and still greenish (replaced picket)", "Kesseldruckimprägnierte Kiefer, frisch und noch grünlich (ersetzte Latte)"), "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": 520, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000.0, "strengthPa": 24000000.0, "source": "authored-estimate", "reference": "din-68800"},
        {"id": ZINC, "title": tx("Hot-dip galvanised steel, weathered dull grey with rust at the edges", "Feuerverzinkter Stahl, stumpfgrau bewittert mit Rost an den Kanten"), "emissivity": 0.28, "solarAbsorptivity": 0.78, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000.0, "strengthPa": 235000000.0, "source": "literature", "reference": "duffie-beckman-2013"},
        {"id": CONC, "title": tx("Concrete C20/25, weathered, with moss at the edge of the lawn", "Beton C20/25, bewittert, mit Moos am Rasenrand"), "emissivity": 0.92, "solarAbsorptivity": 0.65, "densityKgM3": 2300, "conductivityWmK": 1.65, "specificHeatJKgK": 1000, "elasticModulusPa": 30000000000.0, "strengthPa": 20000000.0, "source": "literature", "reference": "iso-10456-2007"},
    ]


def rig(total):
    """🦴 The rig: footings that stay in the ground, posts, the two fields with their picket rows, the gate on its lift and twist joints."""
    titles = {
        "base": tx("Ground reference in the middle of the gate opening", "Bodenbezug in der Mitte der Toröffnung"),
        "field-a": tx("Fence field A between post 1 and the hinge post: two rails 40 x 70 mm, 2.50 m", "Zaunfeld A zwischen Pfosten 1 und Bandpfosten: zwei Riegel 40 x 70 mm, 2,50 m"),
        "field-b": tx("Fence field B between the latch post and post 4: two rails 40 x 70 mm, 2.50 m", "Zaunfeld B zwischen Schlosspfosten und Pfosten 4: zwei Riegel 40 x 70 mm, 2,50 m"),
        "pickets-a": tx("Picket row of field A: 17 weathered pickets and the replaced one", "Lattenreihe von Feld A: 17 verwitterte Latten und die ersetzte"),
        "pickets-b": tx("Picket row of field B: 18 weathered pickets, one chipped, one leaning", "Lattenreihe von Feld B: 18 verwitterte Latten, eine abgesplittert, eine schief"),
        "gate-lift": tx("Lift of the gate leaf off its two hinge pins (maintenance)", "Ausheben des Torflügels aus seinen zwei Kloben (Wartung)"),
        "gate": tx("Gate leaf on the hinge axis: two rails, brace, straps and latch; twists outwards and closes by its spring hinges", "Torflügel an der Bandachse: zwei Riegel, Strebe, Bänder und Falle; schwenkt nach außen und schließt durch seine Federbänder"),
        "gate-pickets": tx("Picket row of the gate: seven pickets, kicked at the foot", "Lattenreihe des Tors: sieben Latten, am Fuß getreten"),
    }
    names = {1: ("end post 1", "Endpfosten 1"), 2: ("hinge post 2", "Bandpfosten 2"), 3: ("latch post 3", "Schlosspfosten 3"), 4: ("end post 4", "Endpfosten 4")}
    for i, (en, de) in names.items():
        titles[f"footing-{i}"] = tx(f"Concrete point footing of {en} with its H-anchor, from the head at ground level down to the base", f"Betonpunktfundament von {de} mit seinem H-Anker, vom Kopf in Geländehöhe hinab zur Sohle")
        titles[f"post-{i}"] = tx(f"Weathered pine {en}, 90 x 90 mm, from the ground line up to its gabled head", f"Verwitterter Kiefern-{de}, 90 x 90 mm, von der Geländelinie bis zum Dachspitzkopf")
    sections = {
        "footing": {"areaM2": 0.09, "secondMomentM4": 0.000675, "extremeFibreM": 0.15, "material": CONC, "title": tx("Concrete C20/25, 300 x 300 mm", "Beton C20/25, 300 x 300 mm")},
        "post": {"areaM2": 0.0081, "secondMomentM4": 5.4675e-06, "extremeFibreM": 0.045, "material": GREY, "title": tx("Pine C24, 90 x 90 mm", "Kiefer C24, 90 x 90 mm")},
        "field": {"areaM2": 0.0056, "secondMomentM4": 2.2867e-06, "extremeFibreM": 0.035, "material": GREY, "title": tx("Two pine rails C24, 40 x 70 mm each", "Zwei Kiefernriegel C24, je 40 x 70 mm")},
    }
    joints = {"gate-lift": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.15}, "gate": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -100, "twistMaxDeg": 0}}
    out = []
    for b, d in BONES.items():
        parent = d["parent"]
        x, y = local(parent, *d["o"]) if parent else d["o"]
        bone = {"id": b, "parent": parent, "x": x, "y": y, "angleDeg": r5(d["t"] - (BONES[parent]["t"] if parent else 0.0)), "lengthM": d["len"], "title": titles[b], "joint": joints.get(b, {"type": "fixed"})}
        dz = d["z"] - (BONES[parent]["z"] if parent else 0.0)
        if dz:
            bone["z"] = r5(dz)
        if b in total:
            m, cx, cy = total[b]
            u, v = local(b, cx, cy)
            bone["mass"] = {"kg": round(m, 3), "comX": u, "comY": v, "distribution": "point", "source": "authored-estimate", "reference": "din-en-206" if b.startswith("footing") else "en-338"}
        key = "footing" if b.startswith("footing") else "post" if b.startswith("post") else "field" if b.startswith("field") or b == "gate" else None
        if key:
            bone["section"] = sections[key]
        out.append(bone)
    return {"kind": "mechanical", "root": "base", "bones": out}


def anchors():
    """📍 Supports at the footing bases and at the two grips of the lifted gate, and the points where children and parents load the fence."""
    out = []
    for i in range(1, 5):
        out.append({"id": f"footing-base-{i}", "bone": f"footing-{i}", "x": FOOT["d"], "y": 0, "kind": "support", "title": tx(f"Base of footing {i} held by the soil (fixed)", f"Sohle von Fundament {i} im Boden gehalten (eingespannt)"), "support": "fixed", "footprintLengthM": 0.3, "footprintWidthM": 0.3})

    def at(aid, bone, x, y, z, en, de, grip=False):
        u, v = local(bone, x, y)
        out.append({"id": aid, "bone": bone, "x": u, "y": v, "z": r5(z - BONES[bone]["z"]), "kind": "support" if grip else "load", "title": tx(en, de), **({"support": "pin", "footprintLengthM": 0.1, "footprintWidthM": 0.04} if grip else {})})

    at("lean-top-a", "field-a", -1.84, 0.835, 0.005, "Top of the upper rail of field A where a child leans over the fence", "Oberkante des oberen Riegels von Feld A, über den sich ein Kind lehnt")
    at("step-rail-b", "field-b", 1.84, 0.335, 0.005, "Top of the lower rail of field B where a child stands to look over", "Oberkante des unteren Riegels von Feld B, auf dem ein Kind steht, um hinüberzusehen")
    at("rail-top-b", "field-b", 1.84, 0.835, 0.005, "Top of the upper rail of field B at mid span", "Oberkante des oberen Riegels von Feld B in Feldmitte")
    at("gate-push", "gate", 0.44, 0.80, -0.035, "Latch end of the gate where a hand pushes it open", "Schlossseite des Tors, an der eine Hand es aufdrückt")
    at("gate-grip-hinge", "gate", -0.40, 0.835, 0.005, "Upper rail near the hinges where the first worker holds the lifted gate", "Oberer Riegel bei den Bändern, an dem der erste Arbeiter das ausgehobene Tor hält", True)
    at("gate-grip-latch", "gate", 0.40, 0.835, 0.005, "Upper rail near the latch where the second worker holds the lifted gate", "Oberer Riegel bei der Falle, an dem der zweite Arbeiter das ausgehobene Tor hält", True)
    return out


def regions(area):
    """🌡️ The five thermal regions with the outer areas of the 1:50 parts."""

    def reg(rid, en, de, mat, geom, lc, svf, lid, len_, lde, kind, thick, cond, rho_c, src, ref):
        return {"id": rid, "title": tx(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": round(area[rid], 3), "characteristicLengthM": lc, "geometry": geom, "skyViewFactor": svf,
                "layers": [{"id": lid, "title": tx(len_, lde), "kind": kind, "material": mat, "thicknessM": thick, "resistanceM2KW": round(thick / cond, 4), "heatCapacityJM2K": round(rho_c * thick), "source": "literature", "reference": "iso-10456-2007"}],
                "heatCapacityJM2K": round(rho_c * thick), "source": src, "reference": ref}

    return [
        reg("pickets-grey", "Weathered pickets of both fields and the gate, silver-grey, checked, green with algae at the feet", "Verwitterte Latten beider Felder und des Tors, silbergrau, rissig, an den Füßen grün veralgt", GREY, "vertical-plate", 0.95, 0.5, "picket-half", "Pine to the middle of the picket 10 mm", "Kiefer bis zur Lattenmitte 10 mm", "timber", 0.01, 0.13, 520 * 1600, "authored-estimate", "feist-hon-1984"),
        reg("picket-fresh", "The one replaced picket in fresh pressure-impregnated pine", "Die eine ersetzte Latte aus frischer kesseldruckimprägnierter Kiefer", FRESH, "vertical-plate", 0.95, 0.5, "fresh-half", "Pine to the middle of the picket 10 mm", "Kiefer bis zur Lattenmitte 10 mm", "timber", 0.01, 0.13, 520 * 1600, "authored-estimate", "din-68800"),
        reg("frame-grey", "Posts, rails and gate brace, weathered pine in the shade of the pickets", "Pfosten, Riegel und Torstrebe, verwitterte Kiefer im Schatten der Latten", GREY, "vertical-plate", 1.0, 0.45, "rail-half", "Pine to the middle of the rail 20 mm", "Kiefer bis zur Riegelmitte 20 mm", "timber", 0.02, 0.13, 520 * 1600, "authored-estimate", "feist-hon-1984"),
        reg("steel-zinc", "H-anchors, spring hinges, straps and latch, hot-dip galvanised and weathered", "H-Anker, Federbänder, Ladenbänder und Falle, feuerverzinkt und bewittert", ZINC, "vertical-plate", 0.3, 0.5, "plate-half", "Steel to the middle of the plate 3 mm", "Stahl bis zur Blechmitte 3 mm", "metal", 0.003, 50, 7850 * 450, "literature", "duffie-beckman-2013"),
        reg("footing-concrete", "Four concrete point footings, heads flush with the worn lawn", "Vier Betonpunktfundamente, Köpfe bündig mit dem abgetretenen Rasen", CONC, "horizontal-plate-up", 0.3, 0.9, "footing-core", "Concrete to the footing axis 150 mm", "Beton bis zur Fundamentachse 150 mm", "masonry", 0.15, 1.65, 2300 * 1000, "literature", "iso-10456-2007"),
    ]


def binding(sun, gate_sun=None):
    """☀️ The thermal binding of a pose: sunlit shares of the timber, the steel and the buried footings."""
    return {"regions": {
        "pickets-grey": {"exposedFraction": 1, "sunlitFraction": sun},
        "picket-fresh": {"exposedFraction": 1, "sunlitFraction": sun},
        "frame-grey": {"exposedFraction": 1, "sunlitFraction": round(sun * 0.45, 2)},
        "steel-zinc": {"exposedFraction": 0.55, "sunlitFraction": round(sun * 0.5, 2), "contact": {"fraction": 0.45, "tempC": 16}},
        "footing-concrete": {"exposedFraction": 0.08, "sunlitFraction": 0.04, "contact": {"fraction": 0.92, "tempC": 14}},
    }, "emitters": {}}


FOOTINGS = [f"footing-base-{i}" for i in range(1, 5)]


def poses():
    """🧍 The four poses: in service, the gate lifted off for maintenance, in use and the design rail load."""
    return [
        {"id": "in-service", "title": tx("In service", "Im Einsatz"), "description": tx("A calm summer afternoon at the playground: the gate latched, the pickets grey in the sun, the one replaced picket pale among them, the posts on their H-anchors in the concrete footings.", "Ein ruhiger Sommernachmittag am Spielplatz: das Tor eingefallen, die Latten grau in der Sonne, die eine ersetzte Latte hell dazwischen, die Pfosten auf ihren H-Ankern in den Betonfundamenten."),
         "bones": {}, "ground": "authored", "contacts": FOOTINGS, "thermal": binding(0.5), "loads": []},
        {"id": "maintenance", "title": tx("Gate lifted off its hinges", "Tor aus den Bändern gehoben"), "description": tx("Two depot workers have swung the gate open, lifted it 80 mm off its two hinge pins and hold it by the upper rail to grease the spring hinges and re-screw a loose picket; fields, posts and footings stay.", "Zwei Bauhofmitarbeiter haben das Tor aufgeschwenkt, 80 mm aus seinen zwei Kloben gehoben und halten es am oberen Riegel, um die Federbänder zu fetten und eine lose Latte nachzuschrauben; Felder, Pfosten und Fundamente bleiben stehen."),
         "bones": {"gate-lift": {"dx": LIFT}, "gate": {"twistDeg": OPEN_DEG}}, "ground": "authored", "contacts": FOOTINGS + ["gate-grip-hinge", "gate-grip-latch"], "thermal": binding(0.45), "loads": []},
        {"id": "in-use", "title": tx("In use", "In Benutzung"), "description": tx("A parent holds the gate open at 90 degrees against its springs while one child leans over field A and another stands on the lower rail of field B to look out.", "Ein Elternteil hält das Tor gegen seine Federn 90 Grad offen, während sich ein Kind über Feld A lehnt und ein anderes auf dem unteren Riegel von Feld B steht und hinausschaut."),
         "bones": {"gate": {"twistDeg": USE_DEG}}, "ground": "authored", "contacts": FOOTINGS, "thermal": binding(0.4), "loads": [
             {"id": "hand-on-gate", "kind": "occupant", "title": tx("A hand holding the gate open against the spring hinges (about 6 Nm, 15 N at the latch end)", "Eine Hand hält das Tor gegen die Federbänder offen (etwa 6 Nm, 15 N an der Schlossseite)"), "anchor": "gate-push", "fxN": -15, "fyN": 0, "source": "authored-estimate", "reference": "fence-catalogue"},
             {"id": "leaning-child", "kind": "occupant", "title": tx("A child of 25 kg leaning over the top of field A (0.15 kN outwards, 0.10 kN down)", "Ein Kind von 25 kg lehnt sich über Feld A (0,15 kN nach außen, 0,10 kN nach unten)"), "anchor": "lean-top-a", "fxN": 0, "fyN": -100, "fzN": -150, "source": "authored-estimate", "reference": "din-en-1176-1"},
             {"id": "standing-child", "kind": "occupant", "title": tx("A child of 25 kg standing on the lower rail of field B (0.25 kN)", "Ein Kind von 25 kg steht auf dem unteren Riegel von Feld B (0,25 kN)"), "anchor": "step-rail-b", "fxN": 0, "fyN": -245, "source": "authored-estimate", "reference": "din-en-1176-1"}]},
        {"id": "design-rail-load", "title": tx("Design rail load", "Bemessungs-Holmlast"), "description": tx("Closed, with the horizontal line load of a barrier, 0.5 kN/m, on the upper rails of both fields, pushing outwards from the playground and carried by the posts into the footings.", "Geschlossen, mit der horizontalen Holmlast einer Absturzsicherung, 0,5 kN/m, auf den oberen Riegeln beider Felder, vom Spielplatz nach außen drückend und von den Pfosten in die Fundamente getragen."),
         "bones": {}, "ground": "authored", "contacts": FOOTINGS, "thermal": binding(0.5), "loads": [
             {"id": "rail-load-a", "kind": "imposed", "title": tx("Barrier line load on field A (0.5 kN/m x 2.5 m)", "Holmlast auf Feld A (0,5 kN/m x 2,5 m)"), "anchor": "lean-top-a", "fxN": 0, "fyN": 0, "fzN": -1250, "source": "literature", "reference": "en-1991-1-1"},
             {"id": "rail-load-b", "kind": "imposed", "title": tx("Barrier line load on field B (0.5 kN/m x 2.5 m)", "Holmlast auf Feld B (0,5 kN/m x 2,5 m)"), "anchor": "rail-top-b", "fxN": 0, "fyN": 0, "fzN": -1250, "source": "literature", "reference": "en-1991-1-1"}]},
    ]


def clips():
    """🎞️ The two clips: lifting the gate off for maintenance and the gate pushed open and closing by its springs."""
    span = [{"anchor": a, "fromS": 0, "toS": 10} for a in FOOTINGS]
    closing = [(3.6, -88), (4.4, -74), (5.2, -56), (6.0, -41), (6.8, -28), (7.6, -17), (8.4, -8), (9.0, -3)]
    return [
        {"id": "maintenance", "title": tx("Lifting the gate off", "Tor ausheben"), "description": tx("The workers unlatch the gate, swing it out by 90 degrees, lift it 80 mm off its hinge pins and hold it while the hinges are greased.", "Die Arbeiter entriegeln das Tor, schwenken es um 90 Grad aus, heben es 80 mm aus den Kloben und halten es, während die Bänder gefettet werden."), "durationS": 10, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 0.5, "pose": "in-service", "ease": "smooth"}, {"t": 3.0, "pose": "in-service", "ease": "smooth", "bones": {"gate": {"twistDeg": OPEN_DEG}}}, {"t": 4.0, "pose": "in-service", "ease": "smooth", "bones": {"gate": {"twistDeg": OPEN_DEG}}}, {"t": 5.5, "pose": "maintenance", "ease": "smooth"}, {"t": 10, "pose": "maintenance", "ease": "linear"}],
         "contacts": span + [{"anchor": "gate-grip-hinge", "fromS": 4.0, "toS": 10}, {"anchor": "gate-grip-latch", "fromS": 4.0, "toS": 10}],
         "phases": [{"id": "unlatch", "fromS": 0, "toS": 0.5, "title": tx("Unlatching", "Entriegeln")}, {"id": "swing", "fromS": 0.5, "toS": 3.0, "title": tx("Swinging out", "Ausschwenken")}, {"id": "lift", "fromS": 3.0, "toS": 5.5, "title": tx("Lifting off the pins", "Aus den Kloben heben")}, {"id": "hold", "fromS": 5.5, "toS": 10, "title": tx("Holding for greasing", "Halten zum Fetten")}],
         "events": [{"t": 0.5, "kind": "motion", "title": tx("Latch lifted", "Falle gehoben"), "target": "gate"}, {"t": 4.0, "kind": "contact-on", "title": tx("Both workers take hold", "Beide Arbeiter fassen an"), "target": "gate-grip-hinge"}, {"t": 5.5, "kind": "motion", "title": tx("Gate clear of the pins", "Tor frei von den Kloben"), "target": "gate-lift"}],
         "tracks": []},
        {"id": "gate-swing", "title": tx("Gate pushed open and closing by itself", "Tor aufgedrückt und selbst schließend"), "description": tx("A parent pushes the gate out by 90 degrees, a child runs through, and the spring hinges pull the leaf back in about six seconds until the latch drops.", "Ein Elternteil drückt das Tor um 90 Grad auf, ein Kind läuft durch, und die Federbänder ziehen den Flügel in etwa sechs Sekunden zurück, bis die Falle einfällt."), "durationS": 10, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 0.4, "pose": "in-service", "ease": "smooth"}, {"t": 1.8, "pose": "in-service", "ease": "smooth", "bones": {"gate": {"twistDeg": USE_DEG}}}, {"t": 3.2, "pose": "in-service", "ease": "linear", "bones": {"gate": {"twistDeg": USE_DEG}}}]
         + [{"t": t, "pose": "in-service", "ease": "linear", "bones": {"gate": {"twistDeg": d}}} for t, d in closing]
         + [{"t": 9.4, "pose": "in-service", "ease": "linear"}, {"t": 10, "pose": "in-service", "ease": "linear"}],
         "contacts": span,
         "phases": [{"id": "push", "fromS": 0, "toS": 1.8, "title": tx("Pushing open", "Aufdrücken")}, {"id": "pass", "fromS": 1.8, "toS": 3.2, "title": tx("Passing through", "Durchgehen")}, {"id": "self-close", "fromS": 3.2, "toS": 9.4, "title": tx("Closing by the spring hinges", "Schließen durch die Federbänder")}, {"id": "latched", "fromS": 9.4, "toS": 10, "title": tx("Latched", "Eingefallen")}],
         "events": [{"t": 0.4, "kind": "motion", "title": tx("Latch lifted", "Falle gehoben"), "target": "gate"}, {"t": 3.2, "kind": "motion", "title": tx("Hand lets go", "Hand lässt los"), "target": "gate"}, {"t": 9.4, "kind": "motion", "title": tx("Latch drops", "Falle fällt ein"), "target": "gate"}],
         "tracks": []},
    ]


def rep_decisions(s):
    """📝 The eight drawing decisions of scale 1:s."""
    d = {
        50: (
            ("Side elevation 131 x 37 mm on paper is the reading face, seen from the path: four posts with gabled heads on H-anchors, two fields of 18 round-headed pickets each before two rails, the gate of seven pickets with its brace, two strap hinges and latch; the front elevation is the fence end-on, 6 mm wide; the plan shows posts, rails, the picket row and the footings. Every gate part carries an extruded solid, so the leaf swings right in all three views.", "Die Seitenansicht 131 x 37 mm ist die Leseseite, vom Weg gesehen: vier Pfosten mit Dachspitzkopf auf H-Ankern, zwei Felder mit je 18 Rundkopflatten vor zwei Riegeln, das Tor aus sieben Latten mit Strebe, zwei Ladenbändern und Falle; die Vorderansicht ist der Zaun von der Stirn, 6 mm breit; die Draufsicht zeigt Pfosten, Riegel, Lattenreihe und Fundamente. Jedes Torteil trägt einen extrudierten Körper, der Flügel schwenkt so in allen drei Ansichten richtig."),
            ("Every part: footings, the two plates and the web of each H-anchor, posts, four field rails, 43 pickets one by one with the replaced, the chipped and the leaning one, gate rails and brace, pintle plates, hinge barrels, straps, latch and keeper.", "Jedes Teil: Fundamente, die zwei Laschen und der Steg jedes H-Ankers, Pfosten, vier Feldriegel, 43 Latten einzeln mit der ersetzten, der abgesplitterten und der schiefen, Torriegel und Strebe, Klobenplatten, Bandrollen, Ladenbänder, Falle und Schließblech."),
            ("The field connectors are in the rail ends; the spring is inside the hinge barrel.", "Die Feldverbinder stecken in den Riegelenden; die Feder liegt in der Bandrolle."),
            ("Screw shafts, the bolts of the straps (heads only), the latch lever and the edge rounding of the pickets.", "Schraubenschäfte, die Bolzen der Bänder (nur Köpfe), der Fallenhebel und die Kantenrundung der Latten."),
            ("The 6 mm anchor plates, pintle plates and straps are filled outlines of their true thickness; screw heads, algae at the picket feet, rust runs and sticker residue are 0.13 mm texture strokes; drying checks, anchor bolts and post ridges are 0.25 mm detail lines; the kick scuffs on the gate are pale filled detail.", "Die 6-mm-Ankerlaschen, Klobenplatten und Bänder sind gefüllte Konturen ihrer wahren Dicke; Schraubenköpfe, Algen an den Lattenfüßen, Rostläufer und Aufkleberreste sind 0,13-mm-Texturstriche; Schwindrisse, Ankerbolzen und Pfostenfirste sind 0,25-mm-Detaillinien; die Trittspuren am Tor sind helles gefülltes Detail."),
            ("Concrete stipple on the footings; vertical grain lines at 1.2 mm on the posts.", "Betonpunktierung auf den Fundamenten; senkrechte Maserungslinien im Abstand 1,2 mm auf den Pfosten."),
        ),
        100: (
            ("Side elevation 66 x 19 mm: posts with gabled heads, anchors as two 15 mm plates, the true rows of 18, 18 and 7 pickets with chamfered heads, rails, brace, one block per hinge with its strap, latch and keeper.", "Seitenansicht 66 x 19 mm: Pfosten mit Dachspitzkopf, Anker als zwei 15-mm-Laschen, die wahren Reihen von 18, 18 und 7 Latten mit gefasten Köpfen, Riegel, Strebe, je Band ein Block mit Ladenband, Falle und Schließblech."),
            ("Footings, anchors, posts, rails, every picket, brace, hinges, straps, latch and keeper.", "Fundamente, Anker, Pfosten, Riegel, jede Latte, Strebe, Bänder, Ladenbänder, Falle und Schließblech."),
            ("Pintle plate and barrel into one hinge block; the anchor web into the plates, thickened from 6 to 15 mm; the round picket head into a chamfer of 25 mm.", "Klobenplatte und Bandrolle in einen Bandblock; der Ankersteg in die Laschen, von 6 auf 15 mm verdickt; der runde Lattenkopf in eine 25-mm-Fase."),
            ("Screw heads, algae, rust runs, sticker residue, kick scuffs and the second check of each post.", "Schraubenköpfe, Algen, Rostläufer, Aufkleberreste, Trittspuren und der zweite Riss jedes Pfostens."),
            ("Straps, latch and keeper are filled at 15 to 20 mm; one drying check per post and the post ridges are 0.18 mm detail lines.", "Ladenbänder, Falle und Schließblech sind mit 15 bis 20 mm gefüllt; ein Schwindriss je Pfosten und die Pfostenfirste sind 0,18-mm-Detaillinien."),
            ("Concrete stipple on the footings.", "Betonpunktierung auf den Fundamenten."),
        ),
        200: (
            ("Side elevation 33 x 9 mm: square-headed posts in steel shoes, the rows typified to twelve pales of 100 mm at 100 mm gaps per field and five on the gate, rails, brace, two hinge blocks with straps and the latch.", "Seitenansicht 33 x 9 mm: Pfosten mit geradem Kopf in Stahlschuhen, die Reihen typisiert zu zwölf Latten von 100 mm mit 100 mm Lücke je Feld und fünf am Tor, Riegel, Strebe, zwei Bandblöcke mit Bändern und die Falle."),
            ("Footings, shoes, posts, rails, typified pales with the replaced and the chipped one, brace, hinges, straps and latch.", "Fundamente, Schuhe, Pfosten, Riegel, typisierte Latten mit der ersetzten und der abgesplitterten, Strebe, Bänder, Ladenbänder und Falle."),
            ("18 pickets of 80 mm into 12 pales of 100 mm, 30 mm thick; the H-anchor into a shoe 150 mm square around the post foot; the keeper into the latch; the gabled post head into a square end.", "18 Latten von 80 mm zu 12 Latten von 100 mm, 30 mm dick; der H-Anker zu einem Schuh 150 mm im Quadrat um den Pfostenfuß; das Schließblech in die Falle; der Dachspitzkopf zu einem geraden Ende."),
            ("Every stroke; the lean of the one picket.", "Jeder Strich; die Schiefstellung der einen Latte."),
            ("Nothing is thinner than 30 mm; the pales and their gaps print 0.5 mm wide.", "Nichts ist dünner als 30 mm; Latten und Lücken drucken 0,5 mm breit."),
            ("None.", "Keine."),
        ),
        500: (
            ("Side elevation 13 x 3.7 mm: the fence as a comb of eight pales of 150 mm per field and three on the gate on two rails, between posts widened to 100 mm on steel blocks, over the footings.", "Seitenansicht 13 x 3,7 mm: der Zaun als Kamm aus acht Latten von 150 mm je Feld und drei am Tor auf zwei Riegeln, zwischen auf 100 mm verbreiterten Pfosten auf Stahlblöcken, über den Fundamenten."),
            ("Footings, steel blocks, posts, rails, typified pales with the replaced one, the gate leaf.", "Fundamente, Stahlblöcke, Pfosten, Riegel, typisierte Latten mit der ersetzten, der Torflügel."),
            ("Widened for print: posts from 90 to 100 mm, rails from 40 x 70 to 75 x 75 mm, pickets from 80 x 20 to pales 150 x 75 mm in the plane of the rails; the H-anchor into a 75 mm block under the post.", "Für den Druck verbreitert: Pfosten von 90 auf 100 mm, Riegel von 40 x 70 auf 75 x 75 mm, Latten von 80 x 20 zu Latten 150 x 75 mm in der Riegelebene; der H-Anker zu einem 75-mm-Block unter dem Pfosten."),
            ("Brace, hinges, straps, latch, the chipped picket and every stroke below the 75 mm feature.", "Strebe, Bänder, Ladenbänder, Falle, die abgesplitterte Latte und jeder Strich unter dem 75-mm-Merkmal."),
            ("Nothing is thinner than 75 mm (0.15 mm on paper); pales and gaps print 0.3 mm wide.", "Nichts ist dünner als 75 mm (0,15 mm auf dem Papier); Latten und Lücken drucken 0,3 mm breit."),
            ("None.", "Keine."),
        ),
    }[s]
    styles = tx(f"Weathered pickets {TONE['picket']}, replaced picket {TONE['fresh']}, rails and brace {TONE['rail']}, posts {TONE['post']}, steel {TONE['steel']}, concrete {TONE['concrete']}; body pen {PENS[s]['body']} mm.", f"Verwitterte Latten {TONE['picket']}, ersetzte Latte {TONE['fresh']}, Riegel und Strebe {TONE['rail']}, Pfosten {TONE['post']}, Stahl {TONE['steel']}, Beton {TONE['concrete']}; Körperstift {PENS[s]['body']} mm.".replace("0.", "0,"))
    overlays = tx("pickets-grey: weathered pickets; picket-fresh: the replaced picket; frame-grey: posts, rails, brace; steel-zinc: anchors, hinges, straps, latch; footing-concrete.", "pickets-grey: verwitterte Latten; picket-fresh: die ersetzte Latte; frame-grey: Pfosten, Riegel, Strebe; steel-zinc: Anker, Bänder, Ladenbänder, Falle; footing-concrete.")
    keys = ("silhouette", "retained", "merged", "omitted", "thinElements", "hatching")
    out = {key: tx(*pair) for key, pair in zip(keys, d)}
    out["styles"] = styles
    out["overlays"] = overlays
    return out


def vol_decisions(s):
    """🧊 The decisions of the 3D model of scale 1:s."""
    return {
        50: [tx("Body 1:50 for 7.5 mm: four C20/25 footings 0.30 x 0.30 x 0.80 m, H-anchors of two 6 mm plates 60 x 600 mm and a web, drawn at their true gauge, posts 90 x 90 mm with a gabled head, four rails 40 x 70 x 2500 mm, 43 pickets 20 x 80 x 950 mm with half-round heads as repeated extrusions, the replaced picket in fresh pine, one chipped and one leaning 1.6 degrees, the gate of two rails, a brace and seven pickets on two spring hinges (24 mm barrels on pintle plates, 6 mm straps), a latch and its keeper.", "Körper 1:50 für 7,5 mm: vier Fundamente C20/25 0,30 x 0,30 x 0,80 m, H-Anker aus zwei 6-mm-Laschen 60 x 600 mm und einem Steg in wahrer Blechdicke, Pfosten 90 x 90 mm mit Dachspitzkopf, vier Riegel 40 x 70 x 2500 mm, 43 Latten 20 x 80 x 950 mm mit Halbrundkopf als wiederholte Extrusionen, die ersetzte Latte in frischer Kiefer, eine abgesplittert und eine 1,6 Grad schief, das Tor aus zwei Riegeln, Strebe und sieben Latten an zwei Federbändern (24-mm-Rollen auf Klobenplatten, 6-mm-Ladenbänder), Falle und Schließblech."),
             tx("Thermal: every body solid is the surface of its region. Structure: footings, anchors, posts, rails and brace are the members; the hinges with their bolts through pickets and rails are the joints of the gate; pickets are cladding and absent; one fixed support under each footing.", "Thermik: jeder Körper ist die Oberfläche seiner Region. Tragwerk: Fundamente, Anker, Pfosten, Riegel und Strebe sind die Stäbe; die Bänder mit ihren Bolzen durch Latten und Riegel sind die Gelenke des Tors; die Latten sind Bekleidung und fehlen; je ein festes Auflager unter jedem Fundament.")],
        100: [tx("Body 1:100 for 15 mm, drawn anew: the anchor plates thickened from 6 to 15 mm and the web merged into them, the picket heads chamfered by 25 mm instead of rounded, each hinge one block 52 x 120 x 24 mm with a 15 mm strap, latch and keeper as blocks; posts, rails and the true rows of 18, 18 and 7 pickets stay because 20 mm pickets at 59 mm gaps are above the feature.", "Körper 1:100 für 15 mm, neu gezeichnet: die Ankerlaschen von 6 auf 15 mm verdickt und der Steg darin aufgegangen, die Lattenköpfe 25 mm gefast statt gerundet, jedes Band ein Block 52 x 120 x 24 mm mit 15-mm-Ladenband, Falle und Schließblech als Blöcke; Pfosten, Riegel und die wahren Reihen von 18, 18 und 7 Latten bleiben, weil 20-mm-Latten mit 59 mm Lücke über dem Merkmal liegen."),
              tx("Thermal and structure follow the body; the hinge bolts are 15 mm.", "Thermik und Tragwerk folgen dem Körper; die Bandbolzen haben 15 mm.")],
        200: [tx("Body 1:200 for 30 mm: the picket rows are typified (envelope) to twelve pales 100 x 30 mm at 100 mm gaps per field and five on the gate, with the replaced and the chipped pale kept in place; the H-anchor is a shoe 150 mm square and 240 mm high around the post foot; posts end square at 1.05 m; hinges are two blocks with 30 mm straps, the latch one block.", "Körper 1:200 für 30 mm: die Lattenreihen sind typisiert (Hüllkörper) zu zwölf Latten 100 x 30 mm mit 100 mm Lücke je Feld und fünf am Tor, die ersetzte und die abgesplitterte Latte an ihrem Platz; der H-Anker ist ein Schuh 150 mm im Quadrat und 240 mm hoch um den Pfostenfuß; die Pfosten enden gerade bei 1,05 m; die Bänder sind zwei Blöcke mit 30-mm-Ladenbändern, die Falle ein Block."),
              tx("Thermal and structure follow the body; one 30 mm bolt block per hinge ties strap and rail.", "Thermik und Tragwerk folgen dem Körper; je Band verbindet ein 30-mm-Bolzenblock Ladenband und Riegel.")],
        500: [tx("Body 1:500 for 75 mm, widened for print: posts 100 x 100 mm on 75 mm steel blocks, rails 75 x 75 mm, the rows typified (envelope) to eight pales 150 x 75 mm at 150 mm gaps per field and three on the gate, standing in the plane of the rails so that the fence is one comb 75 mm deep; brace, hinges and latch are below the feature and left out. The model is minimal for this scale.", "Körper 1:500 für 75 mm, für den Druck verbreitert: Pfosten 100 x 100 mm auf 75-mm-Stahlblöcken, Riegel 75 x 75 mm, die Reihen typisiert (Hüllkörper) zu acht Latten 150 x 75 mm mit 150 mm Lücke je Feld und drei am Tor, in der Ebene der Riegel stehend, sodass der Zaun ein 75 mm tiefer Kamm ist; Strebe, Bänder und Falle liegen unter dem Merkmal und fehlen. Das Modell ist für diesen Maßstab minimal."),
              tx("Thermal and structure follow the body; one joint bar at the hinge side ties the gate rails to the hinge post.", "Thermik und Tragwerk folgen dem Körper; ein Gelenkstab an der Bandseite verbindet die Torriegel mit dem Bandpfosten.")],
    }[s]


def hatches(s):
    """▤ The hatches of scale 1:s."""
    out = []
    if s <= 100:
        out.append({"id": "concrete-stipple", "title": tx("Concrete stipple", "Betonpunktierung"), "pattern": "dots", "angleDeg": 0, "spacingMm": 0.8 if s == 50 else 0.6, "penMm": 0.13})
    if s == 50:
        out.append({"id": "timber-grain", "title": tx("Timber grain", "Holzmaserung"), "pattern": "lines", "angleDeg": 90, "spacingMm": 1.2, "penMm": 0.1})
    return out


TAGS = [("used", None), ("park", None), ("public-space", None), ("boundary", ("boundary", "Einfriedung")), ("play", None), ("playground", None), ("fence", ("fence", "Zaun")), ("picket-fence", ("picket fence", "Lattenzaun")), ("gate", ("gate", "Tor")), ("self-closing", ("self-closing", "selbstschließend")), ("timber", None), ("pine", None), ("softwood", None), ("weathered", None), ("galvanised-steel", None), ("concrete-footing", None), ("street-furniture", None)]


def tags():
    """🏷️ The tags with the titles of the ticket's tag table, new ids with their own handwritten titles."""
    table = json.loads((pathlib.Path(__file__).parent.parent.parent / "tags.json").read_text())
    return [{"id": tid, "title": table[tid] if tid in table else tx(*new)} for tid, new in TAGS]


def document():
    """📄 The whole asset document."""
    total, area = masses()
    reps, vols = {}, {}
    for s in (50, 100, 200, 500):
        k = build(s)
        traces(k)
        structure_extras(k, total)
        reps[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": BANDS[s][0], "maxDenominator": BANDS[s][1]}, "pens": PENS[s], "hatches": hatches(s), "geometry": {"elevation": k.elev, "front": k.front, "plan": k.plan}, "decisions": rep_decisions(s)}
        vols[str(s)] = {"status": "authored", "denominator": s, "body": k.body, "thermal": k.thermal, "structure": k.structure, "decisions": vol_decisions(s)}
    mass_total = round(sum(round(t[0], 3) for t in total.values()), 2)
    fm, pm, am, gm = total["footing-1"][0], total["post-1"][0], total["field-a"][0] + total["pickets-a"][0], total["gate"][0] + total["gate-pickets"][0]
    asset = {
        "id": SLUG,
        "category": "components",
        "title": tx("Used Playground Fence with Gate", "Gebrauchter Spielplatzzaun mit Tor"),
        "summary": tx("A timber picket fence around a municipal playground after many summers: two prefabricated fields 2.50 m long and 1.00 m high of round-headed pine pickets on two rails between 90 mm posts, and a gate 1.00 m wide that swings outwards and closes by its spring hinges. The pickets are silver-grey, checked and green with algae at the feet, one is replaced in fresh wood, one is chipped at the head, one hangs askew, the gate is scuffed by feet, and rust runs from the galvanised fittings; the posts stand on H-anchors in concrete point footings.", "Ein Lattenzaun aus Holz um einen kommunalen Spielplatz nach vielen Sommern: zwei vorgefertigte Felder von 2,50 m Länge und 1,00 m Höhe aus Kiefernlatten mit Rundkopf auf zwei Riegeln zwischen 90-mm-Pfosten und ein 1,00 m breites Tor, das nach außen aufschwingt und durch seine Federbänder schließt. Die Latten sind silbergrau, rissig und an den Füßen grün veralgt, eine ist in frischem Holz ersetzt, eine am Kopf abgesplittert, eine hängt schief, das Tor ist von Füßen abgestoßen, und von den verzinkten Beschlägen laufen Rostfahnen; die Pfosten stehen auf H-Ankern in Betonpunktfundamenten."),
        "tags": tags(),
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in REFERENCES], "notes": tx(
            f"Catalogue-typical playground picket fence: fields 2.50 x 1.00 m of 18 pickets 20 x 80 x 950 mm at 59 mm gaps (below the 89 mm head probe of DIN EN 1176-1) on two rails 40 x 70 mm, posts 90 x 90 mm at 2.59 m centres with heads at 1.05 m, gate opening 1.00 m clear (DIN 18040-3: at least 0.90 m) with a leaf of 0.97 m and 15 mm gaps, H-anchors 600 x 91 x 60 x 6 mm, C20/25 footings 0.30 x 0.30 x 0.80 m. Masses from volume x density of the 1:50 parts: footing with anchor {fm:.1f} kg, post {pm:.2f} kg, field {am:.1f} kg, gate {gm:.1f} kg. Nothing is measured.",
            f"Katalogtypischer Spielplatz-Lattenzaun: Felder 2,50 x 1,00 m aus 18 Latten 20 x 80 x 950 mm mit 59 mm Lücke (unter dem 89-mm-Kopfprüfkörper der DIN EN 1176-1) auf zwei Riegeln 40 x 70 mm, Pfosten 90 x 90 mm im Achsabstand 2,59 m mit Köpfen bei 1,05 m, Toröffnung 1,00 m im Lichten (DIN 18040-3: mindestens 0,90 m) mit einem Flügel von 0,97 m und 15 mm Fugen, H-Anker 600 x 91 x 60 x 6 mm, Fundamente C20/25 0,30 x 0,30 x 0,80 m. Massen aus Volumen x Dichte der 1:50-Teile: Fundament mit Anker {fm:.1f} kg, Pfosten {pm:.2f} kg, Feld {am:.1f} kg, Tor {gm:.1f} kg. Nichts ist gemessen.")}),
        "dimensions": {"heightM": round(POST_Y[2] + FOOT["d"], 4), "widthM": round(XP[3] - XP[0] + 2 * FOOT["h"], 4), "depthM": round(2 * FOOT["h"], 4), "massKg": mass_total},
        "materials": materials(),
        "rig": rig(total),
        "volumes": vols,
        "anchors": anchors(),
        "representations": reps,
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {
            "environment": {"airTempC": 27, "meanRadiantTempC": 31, "skyTempC": 14, "groundTempC": 33, "relativeHumidity": 0.45, "windMS": 1.2, "windDirectionDeg": 180, "solarWM2": 850, "diffuseFraction": 0.15, "pressurePa": 101325},
            "passengers": [], "operating": [], "emitters": [],
            "regions": regions(area),
            "assumptions": [
                tx("Passive weathered surfaces on a summer afternoon at a playground: absorbed sun, long-wave exchange with sky and ground, convection and the small heat capacity of 20 mm pickets, which follow the sun within minutes; the fence draws no power (0 W) and carries no rating.", "Passive verwitterte Flächen an einem Sommernachmittag am Spielplatz: absorbierte Sonne, Langwellenaustausch mit Himmel und Boden, Konvektion und die kleine Wärmekapazität von 20-mm-Latten, die der Sonne binnen Minuten folgen; der Zaun nimmt keine Leistung auf (0 W) und trägt keine Nennleistung."),
                tx("Weathering changes the optics: silver-grey pine absorbs about 0.70 of the sun, the fresh replaced picket about 0.50; weathered zinc 0.78 at an emissivity of 0.28 (new about 0.65 and 0.1), so a strap in the sun is the hottest part a child touches. Sources Duffie & Beckman and Feist & Hon; the timber values are estimates.", "Die Bewitterung verändert die Optik: silbergraue Kiefer absorbiert etwa 0,70 der Sonne, die frisch ersetzte Latte etwa 0,50; bewittertes Zink 0,78 bei einem Emissionsgrad von 0,28 (neu etwa 0,65 und 0,1), ein Band in der Sonne ist damit das heißeste Teil, das ein Kind berührt. Quellen Duffie & Beckman und Feist & Hon; die Holzwerte sind Schätzungen."),
                tx("The pickets face the path and take the sun; rails and posts stand largely in their shade; 45 % of the steel is cast into the footings and 92 % of the concrete is in the ground. Fractions are scenario data.", "Die Latten stehen zum Weg und nehmen die Sonne; Riegel und Pfosten stehen weitgehend in ihrem Schatten; 45 % des Stahls sind in die Fundamente einbetoniert und 92 % des Betons liegen im Boden. Die Anteile sind Szenariodaten."),
            ],
        },
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": FOOTINGS, "assumptions": [
            tx("Each post stands in a galvanised H-anchor cast 0.36 m into a C20/25 point footing 0.80 m deep; the soil holds the footings, idealised as one fixed support at each footing base; the bedding along the depth is not resolved.", "Jeder Pfosten steht in einem verzinkten H-Anker, der 0,36 m in ein 0,80 m tiefes Punktfundament C20/25 einbetoniert ist; das Erdreich hält die Fundamente, idealisiert als je ein festes Auflager an der Fundamentsohle; die Bettung über die Tiefe ist nicht aufgelöst."),
            tx("A field hangs between two posts; the rig is a tree, so field A is carried by post 1 and field B by the latch post, the gate by the hinge post; the pickets are cladding without a structural role. In maintenance the two workers' hands are pin supports at the upper rail of the lifted gate.", "Ein Feld hängt zwischen zwei Pfosten; das Rig ist ein Baum, daher trägt Pfosten 1 das Feld A, der Schlosspfosten das Feld B und der Bandpfosten das Tor; die Latten sind Bekleidung ohne tragende Rolle. In der Wartung sind die Hände der zwei Arbeiter gelenkige Auflager am oberen Riegel des ausgehobenen Tors."),
            tx("Loads: children of 25 kg leaning and standing are authored estimates in the spirit of DIN EN 1176-1; the design pose applies the barrier line load of 0.5 kN/m of DIN EN 1991-1-1 at the upper rail, 1.25 kN per field; timber C24 after EN 338.", "Lasten: lehnende und stehende Kinder von 25 kg sind Schätzungen im Sinne der DIN EN 1176-1; die Bemessungspose setzt die Holmlast von 0,5 kN/m der DIN EN 1991-1-1 am oberen Riegel an, 1,25 kN je Feld; Holz C24 nach EN 338."),
        ], "clinical": False},
        "presentation": {"defaultPose": "in-service", "defaultClip": "gate-swing", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    out = pathlib.Path(__file__).parent / "🔣️.json"
    doc = document()
    out.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    total, area = masses()
    for bone, (m, cx, cy) in total.items():
        print(f"[DEBUG] {bone}: {m:.3f} kg at ({cx:.3f}, {cy:.3f})")
    print("[DEBUG] areas", {r: round(a, 3) for r, a in area.items()}, "mass", doc["asset"]["dimensions"])
    for s in ("50", "100", "200", "500"):
        v = doc["asset"]["volumes"][s]
        g = doc["asset"]["representations"][s]["geometry"]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])} shapes {len(g['elevation'])}/{len(g['front'])}/{len(g['plan'])}")
