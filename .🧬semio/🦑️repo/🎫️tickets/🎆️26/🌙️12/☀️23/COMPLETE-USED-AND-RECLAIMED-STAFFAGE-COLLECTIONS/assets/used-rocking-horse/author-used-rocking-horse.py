"""🐴️ Authoritative chisel of the staffage asset `used-rocking-horse`: a second-hand board-built wooden rocking horse on two bow rockers, with worn paint, a mane replaced by wool yarn and the folded moving blanket it stands on in the depot.

Every number of the real object is stated here once (world metres of the rest pose `stored`: x ahead, y up, z left) and each scale has its own hand-written part list; the 2D drawings of the three views and the three volume lists of a scale are written from the same parts. Run `python3 author-used-rocking-horse.py` to rewrite `🔣️.json` next to this file.

@see ../../brief.md — the author brief of the completion wave
@see ../../../../../🌙️11/☀️22/USED-HOUSEHOLD-OBJECTS-STAFFAGE-COLLECTION/brief.md — the content brief of the collection
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — the asset contract
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")

TB = 0.02
R = 1.30
XC = 0.024
CY = TB + R
ZI, ZO = 0.126, 0.152
ZL = 0.100
ZM = (ZI + ZO) / 2
G = 9.80665
CHILD = 16.3
THETA_USE = -1.0
ROCK = 9.0
PERIOD = 1.8
LIMB = [0.5, 0.5, 0.5, 0.5]
RUMP_BLOCK = 0.10
RHO = {"beech-painted": 710, "beech-bare": 710, "softwood-painted": 500, "vinyl-foam": 130, "wool-yarn": 150, "sisal": 300, "felt-blanket": 155, "zinc-steel": 7850}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def rnd(v):
    """🎯️ A coordinate rounded to a hundredth of a millimetre, never negative zero."""
    return round(float(v), 5) + 0.0


def H(pts):
    """🪜️ Points given as (x, height above the rocker underside) lifted onto the blanket."""
    return [(x, h + TB) for x, h in pts]


def ring(cx, cy, r, n):
    """⭕️ A regular polygon circumscribed about a circle, so that its width is the diameter in every direction."""
    ro = r / math.cos(math.pi / n)
    return [(cx + ro * math.cos(2 * math.pi * (k + 0.5) / n), cy + ro * math.sin(2 * math.pi * (k + 0.5) / n)) for k in range(n)]


def on_arc(r, deg):
    """🌙️ The point of the rocker circle of radius r at the angle deg from straight down (positive ahead)."""
    a = math.radians(deg)
    return (XC + r * math.sin(a), CY - r * math.cos(a))


def band(r_in, half_deg, n, tip_r=0.0, tip_n=0):
    """🛷️ The side profile of a bow rocker: the band between the ground circle R and r_in over half_deg each way, with rounded or square tips."""
    pts = [on_arc(R, -half_deg + 2 * half_deg * k / n) for k in range(n + 1)]
    if tip_n:
        mid = (R + r_in) / 2
        c = on_arc(mid, half_deg)
        pts += [(c[0] + tip_r * math.sin(math.radians(half_deg + 180 * k / tip_n)), c[1] - tip_r * math.cos(math.radians(half_deg + 180 * k / tip_n))) for k in range(1, tip_n)]
    pts += [on_arc(r_in, half_deg - 2 * half_deg * k / n) for k in range(n + 1)]
    if tip_n:
        mid = (R + r_in) / 2
        c = on_arc(mid, -half_deg)
        pts += [(c[0] + tip_r * math.sin(math.radians(-half_deg + 180 + 180 * k / tip_n)), c[1] - tip_r * math.cos(math.radians(-half_deg + 180 + 180 * k / tip_n))) for k in range(1, tip_n)]
    return pts


def bar_on_arc(deg, r_mid, along, across):
    """🪵️ The side profile of a cross bar lying tangent to the rocker circle at deg: `along` the tangent, `across` radially."""
    a = math.radians(deg)
    c = on_arc(r_mid, deg)
    t, n = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
    return [(c[0] + sx * along / 2 * t[0] + sy * across / 2 * n[0], c[1] + sx * along / 2 * t[1] + sy * across / 2 * n[1]) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def oval(rx, ry, n, count=32):
    """🥚️ The outline (v, w) of the superellipse |v/rx|^n + |w/ry|^n = 1."""
    out = []
    for k in range(count):
        t = 2 * math.pi * k / count
        c, s = math.cos(t), math.sin(t)
        out.append((rx * math.copysign(abs(c) ** (2 / n), c), ry * math.copysign(abs(s) ** (2 / n), s)))
    return out


def area_centroid(poly):
    """⚖️ Area and centroid of a simple polygon."""
    a = cx = cy = 0.0
    for i in range(len(poly)):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % len(poly)]
        c = x0 * y1 - x1 * y0
        a += c
        cx += (x0 + x1) * c
        cy += (y0 + y1) * c
    a *= 0.5
    return abs(a), (cx / (6 * a), cy / (6 * a))


def perimeter(poly):
    """➰️ The length of the closed outline of a polygon."""
    return sum(math.dist(poly[i], poly[(i + 1) % len(poly)]) for i in range(len(poly)))


BONES = {}
ORDER = []


def bone(id, parent, at, angle, length, joint, title):
    """🦴️ A rig bone stated by its rest world origin and world angle; the offsets in the parent frame are derived."""
    if parent is None:
        x, y, rel = at[0], at[1], angle
    else:
        p = BONES[parent]
        c, s = math.cos(math.radians(p["a"])), math.sin(math.radians(p["a"]))
        dx, dy = at[0] - p["o"][0], at[1] - p["o"][1]
        x, y, rel = c * dx + s * dy, -s * dx + c * dy, angle - p["a"]
    BONES[id] = {"id": id, "parent": parent, "x": x, "y": y, "angleDeg": rel, "lengthM": length, "joint": joint, "title": title, "o": at, "a": angle}
    ORDER.append(id)


def local(b, p):
    """🧭️ A rest world point (x, y) in the frame (u, v) of bone b."""
    f = BONES[b]
    c, s = math.cos(math.radians(f["a"])), math.sin(math.radians(f["a"]))
    dx, dy = p[0] - f["o"][0], p[1] - f["o"][1]
    return (c * dx + s * dy, -s * dx + c * dy)


def world(b, q):
    """🌍️ A point (u, v) of the frame of bone b in rest world metres."""
    f = BONES[b]
    c, s = math.cos(math.radians(f["a"])), math.sin(math.radians(f["a"]))
    return (f["o"][0] + c * q[0] - s * q[1], f["o"][1] + s * q[0] + c * q[1])


HOOF_F, HIP_F = (0.305, TB + 0.062), (0.146, TB + 0.425)
HOOF_R, HIP_R = (-0.292, TB + 0.062), (-0.146, TB + 0.425)
NECK, POLL = (0.180, TB + 0.440), (0.262, TB + 0.715)
HANDLE = (0.328, TB + 0.615)
FOOTREST = (0.245, TB + 0.215)
DOCK = (-0.266, TB + 0.438)
BODY0 = (-0.275, TB + 0.400)
SADDLE0 = (-0.098, TB + 0.400)
BX0, BX1, BZ = XC - 0.58, XC + 0.58, 0.25


def angle_of(a, b):
    """📐️ The world angle in degrees of the direction from a to b."""
    return math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))


bone("ground", None, (0, 0), 0, 0, {"type": "fixed"}, T("Floor marker below the middle of the horse", "Bodenmarke unter der Mitte des Pferds"))
bone("blanket", "ground", (BX0, 0), 0, BX1 - BX0, {"type": "fixed"}, T("Folded moving blanket under the rockers (stays on the floor when the horse is carried)", "Gefaltete Umzugsdecke unter den Kufen (bleibt beim Tragen am Boden liegen)"))
bone("lift", "ground", (XC, TB), 0, 0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.6}, T("Lift of the horse off the blanket when it is carried", "Anheben des Pferds von der Decke beim Tragen"))
bone("sway", "lift", (XC, TB), 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -0.6, "maxM": 0.6}, T("Travel of the rolling contact of the rockers along the floor (its origin is the contact point)", "Weg des Rollkontakts der Kufen auf dem Boden (sein Ursprung ist der Berührpunkt)"))
bone("horse", "sway", (XC, CY), 0, 0, {"type": "revolute", "minDeg": -22, "maxDeg": 22}, T("Rocking of the whole horse about the centre of the rocker arc, 1.30 m above the contact", "Schaukeln des ganzen Pferds um den Mittelpunkt des Kufenbogens, 1,30 m über dem Berührpunkt"))
for side in ("r", "l"):
    name = T("right", "rechte") if side == "r" else T("left", "linke")
    bone(f"rocker-{side}", "horse", on_arc(R - 0.029, -21.7), 0, 2 * (R - 0.029) * math.sin(math.radians(21.7)), {"type": "fixed"}, T(f"The {name['en']} bow rocker (chord of its arc)", f"Die {name['de']} Bogenkufe (Sehne ihres Bogens)"))
bone("crossbar-f", "horse", on_arc(R - 0.029, 19), 0, 0, {"type": "fixed"}, T("Front cross bar between the rockers", "Vordere Querleiste zwischen den Kufen"))
bone("crossbar-r", "horse", on_arc(R - 0.029, -19), 0, 0, {"type": "fixed"}, T("Rear cross bar between the rockers", "Hintere Querleiste zwischen den Kufen"))
for id, hoof, hip, en, de in (("leg-fr", HOOF_F, HIP_F, "Front right leg board, hoof to shoulder", "Vorderes rechtes Beinbrett, Huf bis Schulter"), ("leg-fl", HOOF_F, HIP_F, "Front left leg board, hoof to shoulder", "Vorderes linkes Beinbrett, Huf bis Schulter"), ("leg-rr", HOOF_R, HIP_R, "Rear right leg board, hoof to hip", "Hinteres rechtes Beinbrett, Huf bis Hüfte"), ("leg-rl", HOOF_R, HIP_R, "Rear left leg board, hoof to hip", "Hinteres linkes Beinbrett, Huf bis Hüfte")):
    bone(id, "horse", hoof, angle_of(hoof, hip), math.dist(hoof, hip), {"type": "fixed"}, T(en, de))
bone("barrel", "horse", BODY0, 0, 0.55, {"type": "fixed"}, T("Barrel of the horse: the rounded box body, rump to chest", "Rumpf des Pferds: der gerundete Kastenkörper, Kruppe bis Brust"))
bone("saddle", "barrel", SADDLE0, 0, 0, {"type": "fixed"}, T("Padded vinyl saddle with its girth round the barrel", "Gepolsterter Kunstledersattel mit seinem Gurt um den Rumpf"))
bone("head", "barrel", NECK, angle_of(NECK, POLL), math.dist(NECK, POLL), {"type": "fixed"}, T("Head and neck board, withers to poll", "Kopf-Hals-Brett, Widerrist bis Genick"))
bone("mane", "head", (0.105, TB + 0.49), 0, 0, {"type": "fixed"}, T("Replaced mane of wool yarn stapled along the crest, with the forelock", "Ersetzte Mähne aus Wollgarn, entlang des Mähnenkamms angetackert, mit dem Stirnschopf"))
bone("handle", "head", HANDLE, 0, 0, {"type": "fixed"}, T("Handle dowel through the head", "Griffstange durch den Kopf"))
bone("footrest", "horse", FOOTREST, 0, 0, {"type": "fixed"}, T("Footrest dowel through the front legs", "Fußstange durch die Vorderbeine"))
bone("tail", "barrel", DOCK, -105, 0.26, {"type": "revolute", "minDeg": -40, "maxDeg": 40}, T("Sisal rope tail hanging from the dock (swings when the horse rocks)", "Schweif aus Sisalseil an der Schweifrübe (schwingt beim Schaukeln)"))


class Prism:
    """🧱️ A board-built part: a side profile in rest world metres swept across z0..z1."""

    def __init__(self, id, bone, profile, z0, z1, material, region, tone, role="body", texture=False, regions=None, pen=None, hatch=None, draw=True):
        self.id, self.bone, self.profile, self.z0, self.z1 = id, bone, profile, z0, z1
        self.material, self.region, self.tone, self.role, self.texture, self.regions, self.pen, self.hatch, self.draw = material, region, tone, role, texture, regions, pen, hatch, draw

    def volume(self):
        """📦️ Volume and world centroid."""
        a, c = area_centroid(self.profile)
        return a * (self.z1 - self.z0), (c[0], c[1])

    def surface(self):
        """🧴️ The full surface: both faces and the edge."""
        return 2 * area_centroid(self.profile)[0] + perimeter(self.profile) * (self.z1 - self.z0)

    def ranges(self):
        """📐️ The world box (x0, x1, y0, y1, z0, z1)."""
        xs, ys = [p[0] for p in self.profile], [p[1] for p in self.profile]
        return min(xs), max(xs), min(ys), max(ys), self.z0, self.z1

    def solid(self):
        """🧊️ The extrusion in the frame of its bone."""
        s = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone, "profile": [[rnd(u), rnd(v)] for u, v in (local(self.bone, p) for p in self.profile)], "plane": "xy", "from": rnd(self.z0), "to": rnd(self.z1)}
        if self.texture:
            s["texture"] = True
        return s

    def shape(self, view, z):
        """✏️ The filled shape: the side profile, in front and plan as the swept solid."""
        s = {"id": self.id, "bone": self.bone, "role": self.role, "z": z, "filled": True, "tone": self.tone}
        if self.regions:
            s["regions"] = self.regions
        else:
            s["region"] = self.region
        s["material"] = self.material
        if self.pen:
            s["penMm"] = self.pen
        if self.hatch and view == "elevation":
            s["hatch"] = self.hatch
        s.update({"kind": "poly", "points": [[rnd(u), rnd(v)] for u, v in (local(self.bone, p) for p in self.profile)], "closed": True})
        if view != "elevation":
            s["solid"] = {"kind": "extruded", "sweep": "w", "z0": rnd(self.z0), "z1": rnd(self.z1)}
        return s


class Slab:
    """🧺️ A flat lying part that never turns: a plan outline (x, z) between two heights."""

    def __init__(self, id, bone, outline, y0, y1, material, region, tone, sheet=False, pen=None, hatch=None):
        self.id, self.bone, self.outline, self.y0, self.y1 = id, bone, outline, y0, y1
        self.material, self.region, self.tone, self.sheet, self.pen, self.hatch = material, region, tone, sheet, pen, hatch
        self.role, self.texture, self.regions, self.draw = "body", False, None, True

    def volume(self):
        """📦️ Volume and world centroid."""
        a, c = area_centroid(self.outline)
        return a * (self.y1 - self.y0), (c[0], (self.y0 + self.y1) / 2)

    def surface(self):
        """🧴️ The full surface: top, bottom and edge."""
        return 2 * area_centroid(self.outline)[0] + perimeter(self.outline) * (self.y1 - self.y0)

    def ranges(self):
        """📐️ The world box (x0, x1, y0, y1, z0, z1)."""
        xs, zs = [p[0] for p in self.outline], [p[1] for p in self.outline]
        return min(xs), max(xs), self.y0, self.y1, min(zs), max(zs)

    def solid(self):
        """🧊️ The extrusion along the bone normal."""
        o = BONES[self.bone]["o"]
        s = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.material, "role": "body", "tone": self.tone, "profile": [[rnd(z), rnd(x - o[0])] for x, z in self.outline], "plane": "zx", "from": rnd(self.y0 - o[1]), "to": rnd(self.y1 - o[1])}
        if self.sheet:
            s["sheet"] = True
        return s

    def shape(self, view, z):
        """✏️ The filled shape of one view in rest world metres."""
        x0, x1, y0, y1, z0, z1 = self.ranges()
        s = {"id": self.id, "bone": self.bone, "role": "body", "z": z, "filled": True, "tone": self.tone, "region": self.region, "material": self.material}
        if self.pen:
            s["penMm"] = self.pen
        if self.hatch and view == "plan":
            s["hatch"] = self.hatch
        if view == "elevation":
            pts = [local(self.bone, p) for p in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
        elif view == "front":
            pts = [(z0, y0), (z1, y0), (z1, y1), (z0, y1)]
        else:
            pts = self.outline
        s.update({"kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in pts], "closed": True})
        return s


class Loft:
    """🫧️ A rounded part: superellipse sections (u, v, half depth, half width) along its bone."""

    def __init__(self, id, bone, sections, exponent, material, region, tone):
        self.id, self.bone, self.sections, self.exponent = id, bone, sections, exponent
        self.material, self.region, self.tone = material, region, tone
        self.role, self.texture, self.regions, self.draw = "body", False, None, True

    def k(self):
        """🔢️ Area of the unit superellipse of this exponent over its bounding square."""
        n = self.exponent
        return math.gamma(1 + 1 / n) ** 2 / math.gamma(1 + 2 / n)

    def cut(self, steps=200):
        """🔪️ The sections interpolated along the bone: (u, v, rx, ry)."""
        out = []
        for (u0, v0, a0, b0), (u1, v1, a1, b1) in zip(self.sections, self.sections[1:]):
            m = max(2, int(steps * (u1 - u0) / (self.sections[-1][0] - self.sections[0][0])))
            for j in range(m):
                t = (j + 0.5) / m
                out.append((u0 + (u1 - u0) * t, v0 + (v1 - v0) * t, a0 + (a1 - a0) * t, b0 + (b1 - b0) * t, (u1 - u0) / m, math.hypot(u1 - u0, max(abs(a1 - a0), abs(b1 - b0))) / m))
        return out

    def volume(self, inset=0.0, upto=None):
        """📦️ Volume and world centroid (inset shrinks every section, for a hollow box; upto ends the count at a station)."""
        vol = mu = mv = 0.0
        for u, v, a, b, du, ds in self.cut():
            if upto is not None and u > upto:
                continue
            dv = 4 * self.k() * max(a - inset, 0) * max(b - inset, 0) * du
            vol += dv
            mu += dv * u
            mv += dv * v
        return vol, world(self.bone, (mu / vol, mv / vol))

    def girth(self, a, b):
        """➰️ The perimeter of one section."""
        return perimeter(oval(a, b, self.exponent, 96))

    def surface(self):
        """🧴️ Mantle and both end caps."""
        s = sum(self.girth(a, b) * ds for u, v, a, b, du, ds in self.cut())
        for u, v, a, b in (self.sections[0], self.sections[-1]):
            s += 4 * self.k() * a * b
        return s

    def ranges(self):
        """📐️ The world box (x0, x1, y0, y1, z0, z1)."""
        pts = []
        for u, v, a, b in self.sections:
            pts += [world(self.bone, (u, v - a)), world(self.bone, (u, v + a))]
        w = max(b for u, v, a, b in self.sections)
        return min(p[0] for p in pts), max(p[0] for p in pts), min(p[1] for p in pts), max(p[1] for p in pts), -w, w

    def rows(self):
        """📚️ The loft sections of the schema."""
        out = []
        for u, v, a, b in self.sections:
            row = {"at": [rnd(u), rnd(v), 0], "rx": rnd(a), "ry": rnd(b)}
            if self.exponent != 2:
                row["exponent"] = self.exponent
            row["rotation"] = LIMB
            out.append(row)
        return out

    def solid(self):
        """🧊️ The loft in the frame of its bone."""
        return {"id": self.id, "kind": "loft", "bone": self.bone, "material": self.material, "role": "body", "tone": self.tone, "sections": self.rows(), "capStart": True, "capEnd": True}

    def shape(self, view, z):
        """✏️ The same loft drawn in every view."""
        return {"id": self.id, "bone": self.bone, "role": "body", "z": z, "filled": True, "tone": self.tone, "region": self.region, "material": self.material, "kind": "loft", "sections": self.rows()}


class Sleeve(Loft):
    """🎗️ A hollow band round the barrel: an outer superellipse with the barrel section as its hole, between two stations."""

    def __init__(self, id, bone, u0, u1, outer, inner, exponent, material, region, tone):
        super().__init__(id, bone, [(u0, 0.0, outer[0], outer[1]), (u1, 0.0, outer[0], outer[1])], exponent, material, region, tone)
        self.u0, self.u1, self.outer, self.inner = u0, u1, outer, inner

    def volume(self, inset=0.0, upto=None):
        """📦️ Volume of the wall and world centroid."""
        return 4 * self.k() * (self.outer[0] * self.outer[1] - self.inner[0] * self.inner[1]) * (self.u1 - self.u0), world(self.bone, ((self.u0 + self.u1) / 2, 0))

    def surface(self):
        """🧴️ Outer face, inner face and the two rims."""
        return (self.girth(*self.outer) + self.girth(*self.inner)) * (self.u1 - self.u0) + 2 * 4 * self.k() * (self.outer[0] * self.outer[1] - self.inner[0] * self.inner[1])

    def solid(self):
        """🧊️ The hollow extrusion along the bone."""
        return {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.material, "role": "body", "tone": self.tone, "profile": [[rnd(v), rnd(w)] for v, w in oval(self.outer[0], self.outer[1], self.exponent)], "holes": [[[rnd(v), rnd(w)] for v, w in oval(self.inner[0], self.inner[1], self.exponent)]], "plane": "yz", "from": rnd(self.u0), "to": rnd(self.u1)}


def poly(id, bone, role, z, pts, closed, pen=None, region=None, tone=0.3, filled=False):
    """🖊️ A hand-placed stroke of one view."""
    s = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "kind": "poly", "points": [[rnd(a), rnd(b)] for a, b in pts], "closed": closed}
    if region:
        s["region"] = region
    if pen:
        s["penMm"] = pen
    return s


def ellipse(id, bone, role, z, c, rx, ry, region=None, tone=0.3, rot=None):
    """🥚️ A hand-placed unfilled ellipse of one view."""
    s = {"id": id, "bone": bone, "role": role, "z": z, "filled": False, "tone": tone, "kind": "ellipse", "cx": rnd(c[0]), "cy": rnd(c[1]), "rx": rnd(rx), "ry": rnd(ry)}
    if rot:
        s["rotationDeg"] = rot
    if region:
        s["region"] = region
    return s


def lb(b, pts):
    """🧭️ Rest world points given as (x, height above the rocker underside) in the frame of bone b."""
    return [local(b, p) for p in H(pts)]


def mirror(parts_r):
    """🪞️ The left twins of right-hand prisms."""
    out = []
    for p in parts_r:
        out.append(Prism(p.id[:-1] + "l", p.bone[:-1] + "l", p.profile, -p.z1, -p.z0, p.material, p.region, p.tone, p.role, p.texture, p.regions, p.pen, None, p.draw))
    return out


def blanket_outline(r, n):
    """🧶️ The plan outline of the folded blanket with rounded corners."""
    pts = []
    for cx, cz, a0 in ((BX1 - r, -BZ + r, 270), (BX1 - r, BZ - r, 0), (BX0 + r, BZ - r, 90), (BX0 + r, -BZ + r, 180)):
        pts += [(cx + r * math.cos(math.radians(a0 + 90 * k / n)), cz + r * math.sin(math.radians(a0 + 90 * k / n))) for k in range(n + 1)]
    return pts


def parts50():
    """🔬️ 1:50, smallest feature 7.5 mm: every board, dowel, pad and fibre bundle of the real horse."""
    rocker = Prism("rocker-r", "rocker-r", band(R - 0.058, 21.7, 20, 0.029, 6), -ZO, -ZI, "beech-painted", "rockers", 0.46)
    leg_f = Prism("leg-fr", "leg-fr", H([(0.100, 0.425), (0.192, 0.425), (0.215, 0.360), (0.262, 0.235), (0.300, 0.130), (0.338, 0.075), (0.334, 0.052), (0.276, 0.046), (0.262, 0.100), (0.222, 0.215), (0.165, 0.335)]), -ZI, -ZL, "softwood-painted", "horse", 0.84)
    leg_r = Prism("leg-rr", "leg-rr", H([(-0.100, 0.425), (-0.150, 0.330), (-0.190, 0.230), (-0.246, 0.110), (-0.262, 0.046), (-0.320, 0.052), (-0.324, 0.075), (-0.270, 0.140), (-0.235, 0.250), (-0.222, 0.350), (-0.192, 0.425)]), -ZI, -ZL, "softwood-painted", "horse", 0.84)
    plate = Prism("mending-plate", "rocker-r", bar_on_arc(-9, R - 0.029, 0.11, 0.03), -ZO - 0.002, -ZO, "zinc-steel", "rockers", 0.3, role="detail", texture=True, draw=False)
    sides = [rocker, leg_f, leg_r]
    head = H([(0.100, 0.468), (0.135, 0.565), (0.185, 0.652), (0.232, 0.703), (0.250, 0.716), (0.252, 0.752), (0.256, 0.757), (0.268, 0.757), (0.282, 0.722), (0.310, 0.705), (0.362, 0.642), (0.405, 0.588), (0.438, 0.552), (0.447, 0.530), (0.440, 0.508), (0.418, 0.498), (0.385, 0.515), (0.350, 0.542), (0.318, 0.548), (0.296, 0.522), (0.284, 0.470), (0.262, 0.395)])
    return [
        Slab("blanket", "blanket", blanket_outline(0.03, 4), 0.0, TB, "felt-blanket", "blanket", 0.4, hatch="felt"),
        *sides, *mirror(sides), plate,
        Prism("crossbar-f", "crossbar-f", bar_on_arc(19, R - 0.029, 0.07, 0.02), -ZI, ZI, "beech-painted", "rockers", 0.5),
        Prism("crossbar-r", "crossbar-r", bar_on_arc(-19, R - 0.029, 0.07, 0.02), -ZI, ZI, "beech-painted", "rockers", 0.5),
        Loft("barrel", "barrel", [(0.0, 0, 0.045, 0.055), (0.035, 0, 0.072, 0.088), (0.075, 0, 0.083, 0.101), (0.175, 0, 0.085, 0.102), (0.375, 0, 0.085, 0.102), (0.475, 0, 0.083, 0.101), (0.515, 0, 0.074, 0.090), (0.55, 0, 0.050, 0.060)], 3, "softwood-painted", "horse", 0.8),
        Sleeve("saddle", "saddle", 0.0, 0.196, (0.092, 0.109), (0.085, 0.102), 3, "vinyl-foam", "saddle", 0.32),
        Prism("head", "head", head, -0.017, 0.017, "softwood-painted", "horse", 0.86),
        Prism("mane", "mane", H([(0.082, 0.478), (0.115, 0.578), (0.168, 0.668), (0.222, 0.722), (0.246, 0.735), (0.262, 0.700), (0.240, 0.690), (0.197, 0.640), (0.150, 0.560), (0.118, 0.470)]), -0.030, 0.030, "wool-yarn", "mane", 0.94, hatch="yarn"),
        Prism("forelock", "mane", H([(0.272, 0.728), (0.300, 0.716), (0.330, 0.678), (0.318, 0.668), (0.296, 0.690), (0.276, 0.700)]), -0.022, 0.022, "wool-yarn", "mane", 0.94),
        Prism("handle", "handle", ring(HANDLE[0], HANDLE[1], 0.012, 16), -0.13, 0.13, "beech-bare", "grips", 0.7),
        Prism("footrest", "footrest", ring(FOOTREST[0], FOOTREST[1], 0.013, 16), -0.18, 0.18, "beech-bare", "grips", 0.7),
        Loft("tail", "tail", [(0.0, 0, 0.012, 0.012), (0.03, 0, 0.020, 0.020), (0.17, 0, 0.027, 0.030), (0.235, 0, 0.022, 0.026), (0.26, 0, 0.010, 0.012)], 2, "sisal", "tail", 0.66),
    ]


def details50():
    """🔍️ 1:50 strokes: bolts, the mending plate, the painted bridle and eye, dapples, cracked vinyl, worn paint, yarn strands and the quilting of the blanket."""
    E, P = [], []
    for k, (x, h) in enumerate([(0.292, 0.066), (0.318, 0.070), (-0.280, 0.064), (-0.306, 0.068)]):
        E.append(ellipse(f"bolt-{k}", "rocker-r", "detail", 96, lb("rocker-r", [(x, h)])[0], 0.007, 0.007, region="rockers"))
    plate = [local("rocker-r", p) for p in bar_on_arc(-9, R - 0.029, 0.11, 0.03)]
    E.append(poly("plate-outline", "rocker-r", "detail", 96, plate, True, region="rockers"))
    for k, d in enumerate((-12.2, -10.6, -7.4, -5.8)):
        E.append(ellipse(f"plate-screw-{k}", "rocker-r", "texture", 97, local("rocker-r", on_arc(R - 0.029, d)), 0.003, 0.003, region="rockers"))
    E.append(poly("rocker-crack", "rocker-r", "texture", 97, [local("rocker-r", on_arc(R - 0.006, -9.6)), local("rocker-r", on_arc(R - 0.026, -9.0)), local("rocker-r", on_arc(R - 0.040, -9.3)), local("rocker-r", on_arc(R - 0.056, -8.7))], False, region="rockers"))
    for k, d in enumerate((-17, -13, -4, 2, 6, 11, 16)):
        E.append(poly(f"rocker-wear-{k}", "rocker-r", "texture", 97, [local("rocker-r", on_arc(R - 0.007, d)), local("rocker-r", on_arc(R - 0.007, d + 1.6))], False, region="rockers"))
    E.append(poly("rocker-tip-scuff", "rocker-r", "texture", 97, [local("rocker-r", on_arc(R - 0.016, 21.2)), local("rocker-r", on_arc(R - 0.030, 22.4)), local("rocker-r", on_arc(R - 0.044, 21.4))], False, region="rockers"))
    E.append(ellipse("eye", "head", "detail", 96, lb("head", [(0.318, 0.664)])[0], 0.009, 0.007, region="horse", rot=-50))
    E.append(ellipse("nostril", "head", "detail", 96, lb("head", [(0.432, 0.532)])[0], 0.005, 0.004, region="horse"))
    E.append(poly("mouth", "head", "detail", 96, lb("head", [(0.443, 0.512), (0.420, 0.516), (0.406, 0.526)]), False, region="horse"))
    E.append(poly("bridle-noseband", "head", "texture", 97, lb("head", [(0.398, 0.596), (0.378, 0.520)]), False, region="horse"))
    E.append(poly("bridle-cheek", "head", "texture", 97, lb("head", [(0.388, 0.558), (0.332, 0.628), (0.290, 0.712)]), False, region="horse"))
    E.append(poly("bridle-brow", "head", "texture", 97, lb("head", [(0.300, 0.696), (0.330, 0.680)]), False, region="horse"))
    E.append(poly("ear-chip", "head", "texture", 97, lb("head", [(0.254, 0.750), (0.262, 0.754), (0.270, 0.750)]), False, region="horse"))
    for k, (x, h, a, b) in enumerate([(-0.19, 0.43, 0.020, 0.016), (-0.215, 0.385, 0.014, 0.012), (-0.155, 0.37, 0.016, 0.013), (0.16, 0.36, 0.015, 0.012), (0.20, 0.41, 0.012, 0.010)]):
        E.append(ellipse(f"dapple-{k}", "barrel", "texture", 60, lb("barrel", [(x, h)])[0], a, b, region="horse"))
    E.append(poly("saddle-seam", "saddle", "detail", 80, lb("saddle", [(-0.088, 0.325), (-0.088, 0.475)]), False, region="saddle"))
    E.append(poly("saddle-seam-2", "saddle", "detail", 80, lb("saddle", [(0.088, 0.325), (0.088, 0.475)]), False, region="saddle"))
    E.append(poly("saddle-crack-0", "saddle", "texture", 81, lb("saddle", [(-0.05, 0.482), (-0.038, 0.462), (-0.046, 0.445)]), False, region="saddle"))
    E.append(poly("saddle-crack-1", "saddle", "texture", 81, lb("saddle", [(0.012, 0.486), (0.022, 0.468), (0.014, 0.452), (0.024, 0.44)]), False, region="saddle"))
    E.append(poly("saddle-crack-2", "saddle", "texture", 81, lb("saddle", [(0.052, 0.48), (0.046, 0.46)]), False, region="saddle"))
    for k, (a, b) in enumerate([((0.100, 0.500), (0.128, 0.492)), ((0.118, 0.548), (0.150, 0.536)), ((0.142, 0.598), (0.172, 0.580)), ((0.170, 0.640), (0.198, 0.620)), ((0.200, 0.680), (0.224, 0.656)), ((0.228, 0.710), (0.248, 0.682))]):
        E.append(poly(f"mane-strand-{k}", "mane", "texture", 99, lb("mane", [a, b]), False, region="mane"))
    for k, (x, h) in enumerate([(0.110, 0.520), (0.160, 0.612), (0.212, 0.676)]):
        E.append(ellipse(f"mane-staple-{k}", "mane", "detail", 99, lb("mane", [(x, h)])[0], 0.004, 0.002, region="mane", rot=60))
    for k, w in enumerate((-0.012, 0.0, 0.012)):
        E.append(poly(f"tail-strand-{k}", "tail", "texture", 70, [(0.04, w * 0.6), (0.16, w * 1.6), (0.245, w)], False, region="tail"))
    E.append(poly("tail-whipping", "tail", "detail", 70, [(0.028, -0.019), (0.028, 0.019)], False, region="tail"))
    for k, (a, b) in enumerate([((0.226, 0.215), (0.244, 0.165)), ((0.268, 0.150), (0.282, 0.108)), ((-0.226, 0.215), (-0.246, 0.165))]):
        E.append(poly(f"leg-scuff-{k}", "leg-fr" if a[0] > 0 else "leg-rr", "texture", 90, lb("leg-fr" if a[0] > 0 else "leg-rr", [a, b]), False, region="horse"))
    E.append(poly("hoof-line-f", "leg-fr", "detail", 90, lb("leg-fr", [(0.283, 0.118), (0.318, 0.106)]), False, region="horse"))
    E.append(poly("hoof-line-r", "leg-rr", "detail", 90, lb("leg-rr", [(-0.254, 0.118), (-0.288, 0.106)]), False, region="horse"))
    for k, x in enumerate((BX0 + 0.19, BX0 + 0.39, BX0 + 0.59, BX0 + 0.79, BX0 + 0.99)):
        P.append(poly(f"quilt-{k}", "blanket", "texture", 2, [(x, -BZ + 0.02), (x + 0.05, -BZ + 0.13), (x - 0.05, -BZ + 0.25), (x + 0.05, BZ - 0.13), (x, BZ - 0.02)], False, region="blanket"))
    P.append(poly("blanket-fold", "blanket", "detail", 2, [(BX0 + 0.012, -BZ + 0.012), (BX1 - 0.012, -BZ + 0.012)], False, region="blanket"))
    P.append(poly("blanket-corner", "blanket", "detail", 3, [(BX1 - 0.13, BZ), (BX1 - 0.02, BZ - 0.10), (BX1, BZ - 0.12)], False, region="blanket"))
    P.append(poly("blanket-binding", "blanket", "texture", 2, [(BX0 + 0.02, BZ - 0.02), (BX1 - 0.14, BZ - 0.02)], False, region="blanket"))
    return E, [], P


def parts100():
    """🔎️ 1:100, smallest feature 15 mm: the same horse with straight-cut tips, plain tapered legs, a generalised head and a plain blanket."""
    rocker = Prism("rocker-r", "rocker-r", band(R - 0.058, 22.4, 10), -ZO, -ZI, "beech-painted", "rockers", 0.46)
    leg_f = Prism("leg-fr", "leg-fr", H([(0.100, 0.425), (0.192, 0.425), (0.262, 0.235), (0.337, 0.075), (0.334, 0.048), (0.276, 0.048), (0.222, 0.215)]), -ZI, -ZL, "softwood-painted", "horse", 0.84)
    leg_r = Prism("leg-rr", "leg-rr", H([(-0.100, 0.425), (-0.190, 0.230), (-0.262, 0.048), (-0.320, 0.048), (-0.324, 0.075), (-0.236, 0.250), (-0.192, 0.425)]), -ZI, -ZL, "softwood-painted", "horse", 0.84)
    sides = [rocker, leg_f, leg_r]
    head = H([(0.100, 0.468), (0.150, 0.600), (0.232, 0.705), (0.250, 0.716), (0.254, 0.757), (0.270, 0.757), (0.284, 0.722), (0.362, 0.642), (0.440, 0.552), (0.447, 0.528), (0.418, 0.498), (0.318, 0.548), (0.296, 0.522), (0.262, 0.395)])
    return [
        Slab("blanket", "blanket", [(BX0, -BZ), (BX1, -BZ), (BX1, BZ), (BX0, BZ)], 0.0, TB, "felt-blanket", "blanket", 0.4),
        *sides, *mirror(sides),
        Prism("crossbar-f", "crossbar-f", bar_on_arc(19, R - 0.029, 0.07, 0.02), -ZI, ZI, "beech-painted", "rockers", 0.5),
        Prism("crossbar-r", "crossbar-r", bar_on_arc(-19, R - 0.029, 0.07, 0.02), -ZI, ZI, "beech-painted", "rockers", 0.5),
        Loft("barrel", "barrel", [(0.0, 0, 0.050, 0.060), (0.05, 0, 0.080, 0.097), (0.15, 0, 0.085, 0.102), (0.40, 0, 0.085, 0.102), (0.50, 0, 0.078, 0.095), (0.55, 0, 0.052, 0.062)], 3, "softwood-painted", "horse", 0.8),
        Sleeve("saddle", "saddle", 0.0, 0.196, (0.093, 0.110), (0.085, 0.102), 3, "vinyl-foam", "saddle", 0.32),
        Prism("head", "head", head, -0.017, 0.017, "softwood-painted", "horse", 0.86),
        Prism("mane", "mane", H([(0.082, 0.478), (0.140, 0.628), (0.246, 0.735), (0.262, 0.700), (0.172, 0.598), (0.118, 0.470)]), -0.030, 0.030, "wool-yarn", "mane", 0.94),
        Prism("forelock", "mane", H([(0.272, 0.728), (0.302, 0.714), (0.330, 0.676), (0.300, 0.688)]), -0.022, 0.022, "wool-yarn", "mane", 0.94),
        Prism("handle", "handle", ring(HANDLE[0], HANDLE[1], 0.012, 10), -0.13, 0.13, "beech-bare", "grips", 0.7),
        Prism("footrest", "footrest", ring(FOOTREST[0], FOOTREST[1], 0.013, 10), -0.18, 0.18, "beech-bare", "grips", 0.7),
        Loft("tail", "tail", [(0.0, 0, 0.014, 0.014), (0.17, 0, 0.027, 0.030), (0.26, 0, 0.012, 0.014)], 2, "sisal", "tail", 0.66),
    ]


def details100():
    """🔍️ 1:100 strokes: the eye, the bridle, two bolts per leg as one mark, the saddle seams and the fold of the blanket."""
    E, P = [], []
    E.append(ellipse("eye", "head", "detail", 96, lb("head", [(0.318, 0.664)])[0], 0.010, 0.008, region="horse"))
    E.append(poly("bridle-cheek", "head", "texture", 97, lb("head", [(0.392, 0.556), (0.332, 0.628), (0.290, 0.712)]), False, region="horse"))
    E.append(poly("mending-plate", "rocker-r", "detail", 96, [local("rocker-r", on_arc(R - 0.029, -11.4)), local("rocker-r", on_arc(R - 0.029, -6.6))], False, region="rockers"))
    E.append(poly("saddle-seam", "saddle", "detail", 80, lb("saddle", [(-0.085, 0.325), (-0.085, 0.475)]), False, region="saddle"))
    E.append(poly("saddle-crack", "saddle", "texture", 81, lb("saddle", [(0.012, 0.486), (0.022, 0.462), (0.014, 0.444)]), False, region="saddle"))
    for k, (a, b) in enumerate([((0.118, 0.548), (0.150, 0.536)), ((0.170, 0.640), (0.198, 0.620))]):
        E.append(poly(f"mane-strand-{k}", "mane", "texture", 99, lb("mane", [a, b]), False, region="mane"))
    P.append(poly("blanket-fold", "blanket", "detail", 2, [(BX0 + 0.015, -BZ + 0.015), (BX1 - 0.015, -BZ + 0.015)], False, region="blanket"))
    return E, [], P


def parts200():
    """🔭️ 1:200, smallest feature 30 mm: boards, bars and dowels at 30 mm, legs as straight boards, the forelock gone into the head."""
    rocker = Prism("rocker-r", "rocker-r", band(R - 0.060, 22.4, 6), -0.154, -0.124, "beech-painted", "rockers", 0.46)
    leg_f = Prism("leg-fr", "leg-fr", H([(0.095, 0.425), (0.195, 0.425), (0.338, 0.048), (0.272, 0.048)]), -0.126, -0.096, "softwood-painted", "horse", 0.84)
    leg_r = Prism("leg-rr", "leg-rr", H([(-0.095, 0.425), (-0.260, 0.050), (-0.326, 0.050), (-0.195, 0.425)]), -0.126, -0.096, "softwood-painted", "horse", 0.84)
    sides = [rocker, leg_f, leg_r]
    head = H([(0.100, 0.468), (0.150, 0.600), (0.240, 0.712), (0.246, 0.757), (0.280, 0.757), (0.290, 0.720), (0.445, 0.555), (0.420, 0.498), (0.310, 0.548), (0.262, 0.395)])
    return [
        Slab("blanket", "blanket", [(BX0, -BZ), (BX1, -BZ), (BX1, BZ), (BX0, BZ)], 0.0, TB, "felt-blanket", "blanket", 0.4, sheet=True, pen=0.2),
        *sides, *mirror(sides),
        Prism("crossbar-f", "crossbar-f", bar_on_arc(19, R - 0.030, 0.07, 0.03), -0.124, 0.124, "beech-painted", "rockers", 0.5),
        Prism("crossbar-r", "crossbar-r", bar_on_arc(-19, R - 0.030, 0.07, 0.03), -0.124, 0.124, "beech-painted", "rockers", 0.5),
        Loft("barrel", "barrel", [(0.0, 0, 0.050, 0.060), (0.08, 0, 0.085, 0.102), (0.47, 0, 0.085, 0.102), (0.55, 0, 0.052, 0.062)], 3, "softwood-painted", "horse", 0.8),
        Loft("saddle", "saddle", [(0.0, 0, 0.095, 0.112), (0.196, 0, 0.095, 0.112)], 3, "vinyl-foam", "saddle", 0.32),
        Prism("head", "head", head, -0.017, 0.017, "softwood-painted", "horse", 0.86),
        Prism("mane", "mane", H([(0.078, 0.478), (0.136, 0.630), (0.240, 0.742), (0.262, 0.705), (0.172, 0.598), (0.118, 0.470)]), -0.030, 0.030, "wool-yarn", "mane", 0.94),
        Prism("handle", "handle", ring(HANDLE[0], HANDLE[1], 0.015, 8), -0.13, 0.13, "beech-bare", "grips", 0.7),
        Prism("footrest", "footrest", ring(FOOTREST[0], FOOTREST[1], 0.015, 8), -0.18, 0.18, "beech-bare", "grips", 0.7),
        Loft("tail", "tail", [(0.0, 0, 0.016, 0.016), (0.17, 0, 0.028, 0.030), (0.26, 0, 0.015, 0.016)], 2, "sisal", "tail", 0.66),
    ]


def details200():
    """🔍️ 1:200 strokes: the eye and the saddle seam."""
    E = [ellipse("eye", "head", "detail", 96, lb("head", [(0.318, 0.664)])[0], 0.012, 0.010, region="horse"), poly("saddle-seam", "saddle", "detail", 80, lb("saddle", [(-0.08, 0.325), (-0.08, 0.475)]), False, region="saddle")]
    return E, [], []


def parts500():
    """🛰️ 1:500, smallest feature 75 mm: the outline of the horse in parts widened to 75 mm, the mane inside the neck."""
    rocker = Prism("rocker-r", "rocker-r", band(R - 0.075, 22.4, 4), -ZO, -0.077, "beech-painted", "rockers", 0.46)
    leg_f = Prism("leg-fr", "leg-fr", H([(0.090, 0.425), (0.200, 0.425), (0.345, 0.050), (0.262, 0.050)]), -ZO, -0.077, "softwood-painted", "horse", 0.84)
    leg_r = Prism("leg-rr", "leg-rr", H([(-0.090, 0.425), (-0.250, 0.055), (-0.333, 0.055), (-0.200, 0.425)]), -ZO, -0.077, "softwood-painted", "horse", 0.84)
    sides = [rocker, leg_f, leg_r]
    head = H([(0.095, 0.468), (0.150, 0.610), (0.232, 0.757), (0.300, 0.757), (0.447, 0.570), (0.420, 0.495), (0.330, 0.545), (0.262, 0.395)])
    return [
        Slab("blanket", "blanket", [(BX0, -BZ), (BX1, -BZ), (BX1, BZ), (BX0, BZ)], 0.0, TB, "felt-blanket", "blanket", 0.4, sheet=True, pen=0.2),
        *sides, *mirror(sides),
        Prism("crossbar-f", "crossbar-f", bar_on_arc(19, R - 0.0375, 0.075, 0.075), -0.077, 0.077, "beech-painted", "rockers", 0.5),
        Prism("crossbar-r", "crossbar-r", bar_on_arc(-19, R - 0.0375, 0.075, 0.075), -0.077, 0.077, "beech-painted", "rockers", 0.5),
        Loft("barrel", "barrel", [(0.0, 0, 0.060, 0.070), (0.275, 0, 0.088, 0.104), (0.55, 0, 0.060, 0.070)], 3, "softwood-painted", "horse", 0.8),
        Loft("saddle", "saddle", [(0.0, 0, 0.097, 0.114), (0.196, 0, 0.097, 0.114)], 3, "vinyl-foam", "saddle", 0.32),
        Prism("head", "head", head, -0.0375, 0.0375, "softwood-painted", "horse", 0.86, regions=["horse", "mane"]),
        Prism("handle", "handle", ring(HANDLE[0], HANDLE[1], 0.0375, 6), -0.13, 0.13, "beech-bare", "grips", 0.7),
        Prism("footrest", "footrest", ring(FOOTREST[0], FOOTREST[1], 0.0375, 6), -0.18, 0.18, "beech-bare", "grips", 0.7),
        Loft("tail", "tail", [(0.0, 0, 0.038, 0.038), (0.13, 0, 0.042, 0.042), (0.26, 0, 0.038, 0.038)], 2, "sisal", "tail", 0.66),
    ]


PARTS = {50: parts50, 100: parts100, 200: parts200, 500: parts500}
DETAILS = {50: details50, 100: details100, 200: details200, 500: lambda: ([], [], [])}
PENS = {50: {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": 0.18, "ground": 0.7}, 100: {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": 0.13, "ground": 0.5}, 200: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.35}, 500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def geometry(scale):
    """🗺️ The three views of one scale: the filled parts in painting order (nearest last) and the hand-placed strokes."""
    parts = [p for p in PARTS[scale]() if p.draw]
    keys = {"elevation": lambda p: -p.ranges()[4], "front": lambda p: p.ranges()[1], "plan": lambda p: p.ranges()[3]}
    g = {}
    for view in ("elevation", "front", "plan"):
        ranked = sorted(parts, key=keys[view])
        g[view] = [p.shape(view, 10 + k) for k, p in enumerate(ranked)]
    E, Fr, P = DETAILS[scale]()
    g["elevation"] += E
    g["front"] += Fr
    g["plan"] += P
    return g


DECISIONS = {
    50: {
        "silhouette": T("The true views of the 1:50 model, 23.2 by 15.5 mm: two bow rockers of 58 by 26 mm beech on the ground circle of 1.30 m radius with rounded tips, four leg boards lapped on the inside of the rockers, the rounded box barrel, the head and neck cut from one 34 mm board with one ear tip chipped off, the handle dowel through the head, the footrest dowel through the front legs, the saddle with its girth, the wool mane and forelock, the rope tail, all on the folded moving blanket; the front shows the legs outside the barrel and the dowels standing out, the plan the rockers, cross bars and dowels over the blanket.", "Die wahren Ansichten des 1:50-Modells, 23,2 mal 15,5 mm: zwei Bogenkufen aus 58 mal 26 mm Buche auf dem Bodenkreis mit 1,30 m Radius und gerundeten Spitzen, vier innen an die Kufen geblattete Beinbretter, der gerundete Kastenrumpf, Kopf und Hals aus einem 34-mm-Brett mit einer abgeplatzten Ohrspitze, die Griffstange durch den Kopf, die Fußstange durch die Vorderbeine, der Sattel mit Gurt, Wollmähne und Stirnschopf, der Seilschweif, alles auf der gefalteten Umzugsdecke; die Vorderansicht zeigt die Beine außen am Rumpf und die vorstehenden Stangen, die Draufsicht Kufen, Querleisten und Stangen über der Decke."),
        "retained": T("Every part of the real horse; traces of use as geometry where they exceed 7.5 mm: the chipped ear tip, the knee and hock shapes worn round, and the steel mending plate over the crack of the right rocker.", "Jedes Teil des echten Pferds; Gebrauchsspuren als Geometrie, wo sie 7,5 mm überschreiten: die abgeplatzte Ohrspitze, die rund gescheuerten Knie- und Sprunggelenkformen und das Flickblech über dem Riss der rechten Kufe."),
        "merged": T("Nothing is merged; the left rocker and the left legs lie exactly behind the right ones in the side elevation and are drawn below them.", "Nichts ist zusammengefasst; die linke Kufe und die linken Beine liegen in der Seitenansicht genau hinter den rechten und sind darunter gezeichnet."),
        "omitted": T("The carriage bolts are detail circles on the right rocker only; the staples of the mane are three detail marks; the hollow of the box barrel is not drawn.", "Die Schlossschrauben sind Detailkreise nur an der rechten Kufe; die Klammern der Mähne sind drei Detailmarken; der Hohlraum des Kastenrumpfs ist nicht gezeichnet."),
        "thinElements": T("The 2 mm mending plate is a detail outline with four screw dots; the 7 mm saddle wall is drawn by its outline.", "Das 2-mm-Flickblech ist ein Detailumriss mit vier Schraubenpunkten; die 7-mm-Sattelwand ist durch ihren Umriss gezeichnet."),
        "hatching": T("Short strand lines mark the yarn of the mane in the side elevation, dots the felt of the blanket in the plan.", "Kurze Strähnenlinien kennzeichnen das Garn der Mähne in der Seitenansicht, Punkte den Filz der Decke in der Draufsicht."),
        "styles": T("Body pen 0.5 mm, detail 0.25 mm for bolts, eye, mouth, hoof lines, seams and the plate, texture 0.13 mm for the painted bridle, the dapples, the cracked vinyl, the paint worn off the rocker undersides, scuffs and strands.", "Körperstift 0,5 mm, Detail 0,25 mm für Schrauben, Auge, Maul, Huflinien, Nähte und das Blech, Textur 0,13 mm für das aufgemalte Zaumzeug, die Apfelung, das rissige Kunstleder, die an den Kufenunterseiten abgeriebene Farbe, Schrammen und Strähnen."),
        "overlays": T("Thermal and structural overlays bind to the regions rockers, horse, grips, saddle, mane, tail and blanket; the loads of the child sit on the seat, footrest and handle anchors.", "Thermische und statische Überlagerungen binden an die Regionen Kufen, Pferd, Griffe, Sattel, Mähne, Schweif und Decke; die Lasten des Kindes sitzen an den Ankern von Sitz, Fußstange und Griff."),
    },
    100: {
        "silhouette": T("The horse at 11.6 by 7.8 mm: rockers with square-cut tips, plain tapered leg boards, the barrel, a head of fourteen corners with the ear, mane and forelock, dowels, saddle, tail and the blanket as a plain rectangle.", "Das Pferd mit 11,6 mal 7,8 mm: Kufen mit gerade geschnittenen Spitzen, schlichte verjüngte Beinbretter, der Rumpf, ein Kopf mit vierzehn Ecken samt Ohr, Mähne und Stirnschopf, Stangen, Sattel, Schweif und die Decke als schlichtes Rechteck."),
        "retained": T("Every part keeps its true section: 26 mm boards, 24 and 26 mm dowels, 20 mm cross bars, the 34 mm head board.", "Jedes Teil behält seinen wahren Querschnitt: 26-mm-Bretter, Stangen mit 24 und 26 mm, 20-mm-Querleisten, das 34-mm-Kopfbrett."),
        "merged": T("Knee and hock shapes into straight leg edges; the rounded rocker tips into square cuts; the chipped ear into a plain ear.", "Knie- und Sprunggelenkformen in gerade Beinkanten; die gerundeten Kufenspitzen in gerade Schnitte; das abgeplatzte Ohr in ein schlichtes Ohr."),
        "omitted": T("Bolts, screws, dapples, wear marks, staples and the quilting of the blanket (all below 15 mm).", "Schrauben, Apfelung, Abriebspuren, Klammern und die Steppung der Decke (alle unter 15 mm)."),
        "thinElements": T("The mending plate is one detail line along the right rocker; the saddle wall of 8 mm is drawn by its outline.", "Das Flickblech ist eine Detaillinie entlang der rechten Kufe; die Sattelwand von 8 mm ist durch ihren Umriss gezeichnet."),
        "hatching": T("No hatch at 1:100.", "Keine Schraffur bei 1:100."),
        "styles": T("Body pen 0.35 mm, detail 0.18 mm, texture 0.13 mm for the bridle, one crack in the saddle and two strands of the mane.", "Körperstift 0,35 mm, Detail 0,18 mm, Textur 0,13 mm für das Zaumzeug, einen Riss im Sattel und zwei Strähnen der Mähne."),
        "overlays": T("As at 1:50.", "Wie bei 1:50."),
    },
    200: {
        "silhouette": T("The horse at 5.8 by 3.9 mm: rockers as six-segment bows, legs as straight boards, the barrel, a head of ten corners with a 34 mm ear, the mane as one band, dowels at 30 mm, saddle, tail and blanket.", "Das Pferd mit 5,8 mal 3,9 mm: Kufen als Bögen aus sechs Abschnitten, Beine als gerade Bretter, der Rumpf, ein Kopf mit zehn Ecken und einem 34-mm-Ohr, die Mähne als ein Band, Stangen mit 30 mm, Sattel, Schweif und Decke."),
        "retained": T("The bow of the rockers, the splay of the legs, the neck and muzzle line, the two dowels that stand out sideways.", "Der Bogen der Kufen, die Spreizung der Beine, die Hals- und Maullinie, die zwei seitlich vorstehenden Stangen."),
        "merged": T("The forelock into the head; the saddle wall and the barrel under it into one solid saddle body.", "Der Stirnschopf in den Kopf; die Sattelwand und der Rumpf darunter zu einem massiven Sattelkörper."),
        "omitted": T("Every texture; bolts, plate and bridle.", "Jede Textur; Schrauben, Blech und Zaumzeug."),
        "thinElements": T("Rockers, legs and cross bars are drawn 30 mm thick, the dowels 30 mm; the 20 mm blanket keeps its thickness and prints through the 0.2 mm pen of its shape.", "Kufen, Beine und Querleisten sind 30 mm dick gezeichnet, die Stangen 30 mm; die 20-mm-Decke behält ihre Dicke und druckt durch den 0,2-mm-Stift ihrer Form."),
        "hatching": T("No hatch at 1:200.", "Keine Schraffur bei 1:200."),
        "styles": T("Body pen 0.25 mm, detail 0.13 mm for the eye and one saddle seam, no texture pen.", "Körperstift 0,25 mm, Detail 0,13 mm für das Auge und eine Sattelnaht, kein Texturstift."),
        "overlays": T("As at 1:50, on the generalised parts.", "Wie bei 1:50, an den verallgemeinerten Teilen."),
    },
    500: {
        "silhouette": T("The horse at 2.3 by 1.6 mm: the bow of the rockers, four splayed legs, the barrel with the saddle, neck and head as one wedge, the handle and footrest bars standing out sideways, the tail and the blanket under it.", "Das Pferd mit 2,3 mal 1,6 mm: der Bogen der Kufen, vier gespreizte Beine, der Rumpf mit dem Sattel, Hals und Kopf als ein Keil, die seitlich vorstehenden Griff- und Fußstangen, der Schweif und darunter die Decke."),
        "retained": T("What makes it a rocking horse at this size: the curved rockers longer than the horse, the head held high ahead and the T of the handle in the plan.", "Was es in dieser Größe zum Schaukelpferd macht: die gebogenen Kufen, länger als das Pferd, der hoch nach vorn getragene Kopf und das T der Griffstange in der Draufsicht."),
        "merged": T("Mane, forelock and ear into the head and neck wedge (the head shape binds the regions horse and mane); knees, hocks and hooves into straight legs.", "Mähne, Stirnschopf und Ohr in den Kopf-Hals-Keil (die Kopfform bindet die Regionen Pferd und Mähne); Knie, Sprunggelenke und Hufe in gerade Beine."),
        "omitted": T("All detail and texture.", "Alle Details und Texturen."),
        "thinElements": T("Widened to 75 mm so that they print: rockers (58 by 26 mm) and legs (26 mm) inwards with their outer faces in place, the head board (34 mm) symmetrically, cross bars (70 by 20 mm), the handle (24 mm) and the footrest (26 mm) about their axes, the tail about its rope; the 20 mm blanket keeps its thickness and prints through the 0.2 mm pen of its shape.", "Auf 75 mm verbreitert, damit sie drucken: Kufen (58 mal 26 mm) und Beine (26 mm) nach innen bei unveränderten Außenflächen, das Kopfbrett (34 mm) symmetrisch, Querleisten (70 mal 20 mm), Griff (24 mm) und Fußstange (26 mm) um ihre Achsen, der Schweif um sein Seil; die 20-mm-Decke behält ihre Dicke und druckt durch den 0,2-mm-Stift ihrer Form."),
        "hatching": T("None.", "Keine."),
        "styles": T("The pale horse is the lightest tone, rockers and saddle darker, the blanket darkest; body pen 0.18 mm, ground 0.25 mm, the blanket 0.2 mm.", "Das helle Pferd ist der hellste Ton, Kufen und Sattel dunkler, die Decke am dunkelsten; Körperstift 0,18 mm, Boden 0,25 mm, die Decke 0,2 mm."),
        "overlays": T("The head shape carries the merged regions horse and mane; all other parts keep their own region.", "Die Kopfform trägt die zusammengefassten Regionen Pferd und Mähne; alle anderen Teile behalten ihre eigene Region."),
    },
}
HATCHES = {50: [{"id": "yarn", "title": T("Yarn strands of the mane", "Garnsträhnen der Mähne"), "pattern": "lines", "angleDeg": -25, "spacingMm": 0.5, "penMm": 0.13}, {"id": "felt", "title": T("Felt of the moving blanket", "Filz der Umzugsdecke"), "pattern": "dots", "angleDeg": 0, "spacingMm": 1.2, "penMm": 0.13}], 100: [], 200: [], 500: []}


def representation(scale):
    """🖼️ The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale], "hatches": HATCHES[scale], "geometry": geometry(scale), "decisions": DECISIONS[scale]}


def part_mass(p):
    """⚖️ Mass and world centroid of one 1:50 part; the barrel is a glued box of 20 mm boards with a solid rump block of 0.10 m that takes the tail plug and the hind leg bolts, the bolts ride on the rockers."""
    if p.id == "barrel":
        v, c = p.volume()
        vi, ci = p.volume(inset=0.02)
        vb, cb = p.volume(inset=0.02, upto=RUMP_BLOCK)
        m = (v - vi + vb) * RHO[p.material]
        return m, ((v * c[0] - vi * ci[0] + vb * cb[0]) / (v - vi + vb), (v * c[1] - vi * ci[1] + vb * cb[1]) / (v - vi + vb))
    v, c = p.volume()
    m = v * RHO[p.material]
    if p.id in ("rocker-r", "rocker-l"):
        m += 4 * 0.03
    return m, c


def bone_masses():
    """🧮️ Mass and centre of mass of every bone from its 1:50 parts."""
    out = {}
    for p in parts50():
        m, c = part_mass(p)
        e = out.setdefault(p.bone, [0.0, 0.0, 0.0])
        e[0] += m
        e[1] += m * c[0]
        e[2] += m * c[1]
    return {b: (e[0], (e[1] / e[0], e[2] / e[0])) for b, e in out.items()}


MASSES = bone_masses()
HORSE_KG = sum(m for b, (m, c) in MASSES.items() if b != "blanket")
HORSE_COM = (sum(m * c[0] for b, (m, c) in MASSES.items() if b != "blanket") / HORSE_KG, sum(m * c[1] for b, (m, c) in MASSES.items() if b != "blanket") / HORSE_KG)
SEAT = (-0.012, TB + 0.492)
SHARES = [("seat", SEAT, 0.78), ("foot", FOOTREST, 0.16), ("hand", HANDLE, 0.06)]


def balance():
    """🎚️ The angle at which horse and child rest: the common centre of gravity stands over the rolling contact."""
    def lever(deg):
        a = math.radians(deg)
        tot = 0.0
        for m, p in [(HORSE_KG, HORSE_COM)] + [(CHILD * s, q) for _, q, s in SHARES]:
            dx, dy = p[0] - XC, p[1] - CY
            tot += m * (dx * math.cos(a) - dy * math.sin(a))
        return tot
    lo, hi = -10.0, 10.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if lever(lo) * lever(mid) <= 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def rect_section(w, h, material, en, de):
    """🎡️ A rectangular member section: area, second moment about the bending axis and extreme fibre."""
    return {"areaM2": float(f"{w * h:.6g}"), "secondMomentM4": float(f"{w * h ** 3 / 12:.6g}"), "extremeFibreM": rnd(h / 2), "material": material, "title": T(en, de)}


def round_section(d, material, en, de):
    """⚪️ A round member section."""
    return {"areaM2": float(f"{math.pi * d * d / 4:.6g}"), "secondMomentM4": float(f"{math.pi * d ** 4 / 64:.6g}"), "extremeFibreM": rnd(d / 2), "material": material, "title": T(en, de)}


SECTIONS = {
    "rocker-r": rect_section(0.026, 0.058, "beech-painted", "Rocker 26 x 58 mm beech", "Kufe 26 x 58 mm Buche"),
    "rocker-l": rect_section(0.026, 0.058, "beech-painted", "Rocker 26 x 58 mm beech", "Kufe 26 x 58 mm Buche"),
    "crossbar-f": rect_section(0.07, 0.02, "beech-painted", "Cross bar 70 x 20 mm beech", "Querleiste 70 x 20 mm Buche"),
    "crossbar-r": rect_section(0.07, 0.02, "beech-painted", "Cross bar 70 x 20 mm beech", "Querleiste 70 x 20 mm Buche"),
    "leg-fr": rect_section(0.026, 0.06, "softwood-painted", "Leg board 26 x 60 mm pine", "Beinbrett 26 x 60 mm Kiefer"),
    "leg-fl": rect_section(0.026, 0.06, "softwood-painted", "Leg board 26 x 60 mm pine", "Beinbrett 26 x 60 mm Kiefer"),
    "leg-rr": rect_section(0.026, 0.06, "softwood-painted", "Leg board 26 x 60 mm pine", "Beinbrett 26 x 60 mm Kiefer"),
    "leg-rl": rect_section(0.026, 0.06, "softwood-painted", "Leg board 26 x 60 mm pine", "Beinbrett 26 x 60 mm Kiefer"),
    "barrel": {"areaM2": 0.0118, "secondMomentM4": 4.2e-05, "extremeFibreM": 0.085, "material": "softwood-painted", "title": T("Box barrel 204 x 170 mm of 20 mm pine boards", "Kastenrumpf 204 x 170 mm aus 20-mm-Kiefernbrettern")},
    "head": rect_section(0.034, 0.12, "softwood-painted", "Neck board 34 x 120 mm pine", "Halsbrett 34 x 120 mm Kiefer"),
    "handle": round_section(0.024, "beech-bare", "Handle dowel 24 mm beech", "Griffstange 24 mm Buche"),
    "footrest": round_section(0.026, "beech-bare", "Footrest dowel 26 mm beech", "Fußstange 26 mm Buche"),
}
MASS_REF = {"blanket": "moving-blanket", "saddle": "vinyl-saddle", "mane": "yarn-and-sisal", "tail": "yarn-and-sisal"}


def rig():
    """🌳️ The rig with the masses of the 1:50 parts and the member sections."""
    bones = []
    for id in ORDER:
        b = BONES[id]
        out = {"id": id, "parent": b["parent"], "title": b["title"], "x": rnd(b["x"]), "y": rnd(b["y"]), "angleDeg": round(b["angleDeg"], 4), "lengthM": rnd(b["lengthM"]), "joint": b["joint"]}
        if id in MASSES:
            m, c = MASSES[id]
            u, v = local(id, c)
            out["mass"] = {"kg": rnd(m), "comX": rnd(u), "comY": rnd(v), "distribution": "point", "source": "authored-estimate", "reference": MASS_REF.get(id, "iso-10456-2007")}
        if id in SECTIONS:
            out["section"] = SECTIONS[id]
        bones.append(out)
    return {"kind": "mechanical", "root": "ground", "bones": bones}


def anchor(id, bone, p, kind, en, de, z=0.0, **extra):
    """📍️ An anchor at a rest world point on a bone."""
    u, v = local(bone, p)
    a = {"id": id, "bone": bone, "x": rnd(u), "y": rnd(v), "z": rnd(z), "kind": kind, "title": T(en, de)}
    a.update(extra)
    return a


ROLL = ["roll-r", "roll-l"]
GRIPS = ["grip-handle", "grip-rump"]


def anchors():
    """🪝️ The rolling contacts of the two rockers, the two carrying grips and the load points of the child."""
    out = []
    for id, z, en, de in (("roll-r", -ZM, "Rolling contact of the right rocker on the blanket", "Rollkontakt der rechten Kufe auf der Decke"), ("roll-l", ZM, "Rolling contact of the left rocker on the blanket", "Rollkontakt der linken Kufe auf der Decke")):
        out.append(anchor(id, "sway", (XC, TB), "contact", en, de, z=z, support="contact", normalDeg=90, footprintLengthM=0.12, footprintWidthM=0.026, frictionCoefficient=0.6))
    out.append(anchor("grip-handle", "handle", HANDLE, "support", "Carrying hand round the right end of the handle dowel", "Tragende Hand um das rechte Ende der Griffstange", z=-0.08, support="pin"))
    out.append(anchor("grip-rump", "barrel", (-0.215, TB + 0.318), "support", "Carrying hand under the rump of the barrel", "Tragende Hand unter der Kruppe des Rumpfs", support="pin"))
    out.append(anchor("seat-top", "saddle", SEAT, "load", "Sitting point of the child on the saddle", "Sitzpunkt des Kindes auf dem Sattel"))
    out.append(anchor("foot-r", "footrest", FOOTREST, "load", "Right foot of the child on the footrest dowel", "Rechter Fuß des Kindes auf der Fußstange", z=-0.155))
    out.append(anchor("foot-l", "footrest", FOOTREST, "load", "Left foot of the child on the footrest dowel", "Linker Fuß des Kindes auf der Fußstange", z=0.155))
    out.append(anchor("hand-r", "handle", HANDLE, "load", "Right hand of the child on the handle", "Rechte Hand des Kindes am Griff", z=-0.09))
    out.append(anchor("hand-l", "handle", HANDLE, "load", "Left hand of the child on the handle", "Linke Hand des Kindes am Griff", z=0.09))
    return out


REGIONS = ["rockers", "horse", "grips", "saddle", "mane", "tail", "blanket"]


def binding(rider=False, carried=False):
    """🌡️ The thermal binding of a pose: every region with its exposure and conductive contact."""
    r = {k: {"exposedFraction": 1, "sunlitFraction": 0} for k in REGIONS}
    r["saddle"] = {"exposedFraction": 0.5, "sunlitFraction": 0, "contact": {"fraction": 0.5, "tempC": 21}}
    r["blanket"] = {"exposedFraction": 0.5, "sunlitFraction": 0, "contact": {"fraction": 0.5, "tempC": 20}}
    if rider:
        r["saddle"] = {"exposedFraction": 0.28, "sunlitFraction": 0, "contact": {"fraction": 0.72, "tempC": 26}}
        r["grips"] = {"exposedFraction": 0.7, "sunlitFraction": 0, "contact": {"fraction": 0.3, "tempC": 31}}
        r["horse"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 29}}
    if carried:
        r["grips"] = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 32}}
        r["horse"] = {"exposedFraction": 0.98, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": 32}}
    return {"regions": r, "emitters": {}}


def load(id, en, de, anchor_id, share):
    """🧒️ One share of the weight of the child."""
    return {"id": id, "kind": "occupant", "title": T(en, de), "anchor": anchor_id, "fxN": 0, "fyN": rnd(-share * CHILD * G), "source": "authored-estimate", "reference": "who-growth-2006"}


LOADS = [
    load("child-seat", "Child of 16.3 kg on the saddle (78 %)", "Kind von 16,3 kg auf dem Sattel (78 %)", "seat-top", 0.78),
    load("child-foot-r", "Right foot on the footrest (8 %)", "Rechter Fuß auf der Fußstange (8 %)", "foot-r", 0.08),
    load("child-foot-l", "Left foot on the footrest (8 %)", "Linker Fuß auf der Fußstange (8 %)", "foot-l", 0.08),
    load("child-hand-r", "Right hand on the handle (3 %)", "Rechte Hand am Griff (3 %)", "hand-r", 0.03),
    load("child-hand-l", "Left hand on the handle (3 %)", "Linke Hand am Griff (3 %)", "hand-l", 0.03),
]


def rolled(deg, tail=0.0):
    """🎠️ The bone offsets of the horse rolled by deg on its rockers without slipping (positive lifts the nose)."""
    out = {"horse": {"angleDeg": round(deg, 4)}, "sway": {"dx": rnd(-R * math.radians(deg))}}
    if tail:
        out["tail"] = {"angleDeg": round(tail, 4)}
    return out


CARRY = {"lift": {"dy": 0.28}, "horse": {"angleDeg": 7}, "sway": {"dx": rnd(-(CY - TB - 0.42) * math.sin(math.radians(7)))}, "tail": {"angleDeg": -7}}
LIFTING = {"lift": {"dy": 0.05}, "horse": {"angleDeg": 2.5}, "sway": {"dx": rnd(-(CY - TB - 0.42) * math.sin(math.radians(2.5)))}, "tail": {"angleDeg": -2.5}}


def pose(id, en_t, de_t, en_d, de_d, bones, contacts, thermal, loads, key=False):
    """🧍️ A pose with authored ground (the blanket never leaves the floor)."""
    p = {"id": id, "title": T(en_t, de_t), "description": T(en_d, de_d)}
    if key:
        p["key"] = True
    p.update({"bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads})
    return p


def poses():
    """🎭️ Stored, carried, in use, the two ends of the rocking swing and the lifting key."""
    return [
        pose("stored", "Stored at the reuse depot", "Gelagert im Gebrauchtwarenlager", "Standing at rest on a moving blanket folded to 1.16 by 0.50 m so that the rockers neither scratch the floor nor roll away, as it came from the flat clearance.", "In Ruhe auf einer auf 1,16 mal 0,50 m gefalteten Umzugsdecke, damit die Kufen weder den Boden zerkratzen noch wegrollen, so wie es aus der Haushaltsauflösung kam.", {}, ROLL, binding(), []),
        pose("carried", "Carried by one person", "Von einer Person getragen", "Lifted 0.28 m off the blanket that stays on the floor, one hand round the handle dowel and the other under the rump, nose up by 7 degrees, the tail hanging plumb.", "0,28 m von der Decke gehoben, die am Boden bleibt, eine Hand um die Griffstange, die andere unter der Kruppe, die Nase 7 Grad angehoben, der Schweif hängt lotrecht.", CARRY, GRIPS, binding(carried=True), []),
        pose("in-use", "In use with a child", "In Gebrauch mit einem Kind", f"Back in a children's room on its blanket: a child of 16.3 kg sits in the saddle with the feet on the footrest and the hands on the handle; horse and child rest {abs(THETA_USE):.2f} degrees nose down, where their common centre of gravity stands over the contact of the rockers.", f"Wieder in einem Kinderzimmer auf seiner Decke: ein Kind von 16,3 kg sitzt im Sattel, die Füße auf der Fußstange und die Hände am Griff; Pferd und Kind ruhen {abs(THETA_USE):.2f} Grad nach vorn geneigt, wo ihr gemeinsamer Schwerpunkt über dem Berührpunkt der Kufen steht.".replace(".", ",", 1) if False else f"Wieder in einem Kinderzimmer auf seiner Decke: ein Kind von 16,3 kg sitzt im Sattel, die Füße auf der Fußstange und die Hände am Griff; Pferd und Kind ruhen {str(abs(THETA_USE)).replace('.', ',')} Grad nach vorn geneigt, wo ihr gemeinsamer Schwerpunkt über dem Berührpunkt der Kufen steht.", rolled(THETA_USE), ROLL, binding(rider=True), LOADS),
        pose("rocked-back", "Rocked back", "Nach hinten geschaukelt", "The back end of the swing: the horse has rolled 9 degrees nose up on its rockers, the contact has travelled 0.20 m back along the blanket and the tail swings forward under the rump.", "Das hintere Ende des Schwungs: das Pferd ist auf seinen Kufen 9 Grad mit der Nase nach oben gerollt, der Berührpunkt ist 0,20 m auf der Decke nach hinten gewandert und der Schweif schwingt unter die Kruppe.", rolled(THETA_USE + ROCK, 12), ROLL, binding(rider=True), LOADS),
        pose("rocked-forward", "Rocked forward", "Nach vorn geschaukelt", "The front end of the swing: 9 degrees nose down, the contact 0.20 m ahead, the tail flying out behind.", "Das vordere Ende des Schwungs: 9 Grad mit der Nase nach unten, der Berührpunkt 0,20 m voraus, der Schweif fliegt nach hinten aus.", rolled(THETA_USE - ROCK, -12), ROLL, binding(rider=True), LOADS),
        pose("lifting-key", "Lifting off the blanket (key)", "Abheben von der Decke (Schlüssel)", "Both hands grip; the rockers have just left the blanket.", "Beide Hände greifen; die Kufen haben die Decke gerade verlassen.", LIFTING, GRIPS, binding(carried=True), [], key=True),
    ]


def rocking_keys():
    """🎼️ One period of the swing as eight keys of a sine, the tail a sixth of a period behind."""
    keys = []
    for k in range(9):
        ph = 2 * math.pi * k / 8
        keys.append({"t": round(PERIOD * k / 8, 4), "pose": "in-use", "ease": "smooth", "bones": rolled(THETA_USE + ROCK * math.sin(ph), 12 * math.sin(ph - math.pi / 3))})
    return keys


def clips():
    """🎞️ Carrying the horse off its blanket, a child mounting, and the rocking swing."""
    q = PERIOD / 4
    return [
        {"id": "carry", "title": T("Carry away", "Wegtragen"), "description": T("One person grips the handle dowel and reaches under the rump, lifts the horse off its blanket and holds it 0.28 m above the floor with the nose up; the blanket stays behind.", "Eine Person greift die Griffstange und fasst unter die Kruppe, hebt das Pferd von seiner Decke und hält es 0,28 m über dem Boden mit der Nase nach oben; die Decke bleibt liegen."), "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 1.4, "pose": "lifting-key", "ease": "smooth"}, {"t": 2.6, "pose": "carried", "ease": "smooth"}, {"t": 4, "pose": "carried", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 1.2} for a in ROLL] + [{"anchor": a, "fromS": 0.6, "toS": 4} for a in GRIPS],
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.8, "title": T("Grip", "Greifen")}, {"id": "lift", "fromS": 0.8, "toS": 2.6, "title": T("Lift and tilt", "Heben und Neigen")}, {"id": "hold", "fromS": 2.6, "toS": 4, "title": T("Carry", "Tragen")}],
         "events": [{"t": 0.6, "kind": "contact-on", "title": T("Hands take the weight", "Hände übernehmen das Gewicht"), "target": "grip-handle"}, {"t": 1.2, "kind": "contact-off", "title": T("Rockers leave the blanket", "Kufen verlassen die Decke"), "target": "roll-r"}],
         "tracks": []},
        {"id": "mount", "title": T("Mount", "Aufsteigen"), "description": T("A child climbs into the saddle: the horse dips nose down as the feet find the footrest, then settles at its new rest angle with the child's weight on saddle, footrest and handle.", "Ein Kind steigt in den Sattel: das Pferd nickt nach vorn, während die Füße die Fußstange finden, und kommt dann mit dem Gewicht des Kindes auf Sattel, Fußstange und Griff in seiner neuen Ruhelage an."), "durationS": 4, "fps": 30, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 1.6, "pose": "in-use", "ease": "smooth", "bones": rolled(THETA_USE - 3.0, -4)}, {"t": 2.4, "pose": "in-use", "ease": "smooth", "bones": rolled(THETA_USE + 1.2, 2)}, {"t": 3.2, "pose": "in-use", "ease": "smooth"}, {"t": 4, "pose": "in-use", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 4} for a in ROLL],
         "phases": [{"id": "climb", "fromS": 0, "toS": 1.6, "title": T("Climb on", "Aufsteigen")}, {"id": "settle", "fromS": 1.6, "toS": 4, "title": T("Settle", "Einpendeln")}],
         "events": [{"t": 0.8, "kind": "load-on", "title": T("Child sits down", "Kind setzt sich"), "target": "child-seat"}, {"t": 1.2, "kind": "thermal", "title": T("Saddle starts taking body heat", "Sattel nimmt Körperwärme auf")}],
         "tracks": [{"target": "load:child-seat", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 0.8, "v": 0}, {"t": 1.5, "v": 1}, {"t": 4, "v": 1}]}] + [{"target": f"load:{i}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 0.5, "v": 0}, {"t": 1.2, "v": 1}, {"t": 4, "v": 1}]} for i in ("child-hand-r", "child-hand-l")] + [{"target": f"load:{i}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 1.2, "v": 0}, {"t": 1.8, "v": 1}, {"t": 4, "v": 1}]} for i in ("child-foot-r", "child-foot-l")]},
        {"id": "rocking", "title": T("Rocking", "Schaukeln"), "description": T("The child rocks the horse 9 degrees each way about its rest angle with a period of 1.8 s; the rockers roll on the blanket without slipping, so the contact travels 0.20 m ahead and back, and the rope tail swings a sixth of a period behind.", "Das Kind schaukelt das Pferd mit einer Periode von 1,8 s um 9 Grad nach jeder Seite um seine Ruhelage; die Kufen rollen ohne zu gleiten auf der Decke ab, der Berührpunkt wandert also 0,20 m vor und zurück, und der Seilschweif schwingt eine Sechstelperiode nach."), "durationS": PERIOD, "fps": 30, "loop": True, "rootMotion": "none",
         "keys": rocking_keys(),
         "contacts": [{"anchor": a, "fromS": 0, "toS": PERIOD} for a in ROLL],
         "phases": [{"id": "back", "fromS": 0, "toS": rnd(2 * q), "title": T("Nose up and back", "Nase hoch und zurück")}, {"id": "forward", "fromS": rnd(2 * q), "toS": PERIOD, "title": T("Nose down and back", "Nase tief und zurück")}],
         "events": [{"t": rnd(q), "kind": "motion", "title": T("Back end of the swing", "Hinterer Umkehrpunkt")}, {"t": rnd(3 * q), "kind": "motion", "title": T("Front end of the swing", "Vorderer Umkehrpunkt")}],
         "tracks": []},
    ]


def ref(id, citation):
    """📚️ A provenance reference."""
    return {"id": id, "citation": citation}


REFERENCES = [
    ref("en-71-1", "EN 71-1:2014+A1:2018 Safety of toys - Part 1: Mechanical and physical properties (clause 4.15 toys intended to bear the mass of a child, clause 4.15.3 rocking horses and similar toys: stability, static strength with 50 kg for toys for children over 36 months, seat height limit 600 mm for the fall requirement)."),
    ref("en-338", "EN 338:2016 Structural timber - Strength classes (softwood C24: bending strength 24 MPa, mean modulus 11 GPa, mean density 420 kg/m3; hardwood D40: 40 MPa, 13 GPa, 700 kg/m3)."),
    ref("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (timber 500 kg/m3: 0.13 W/mK, 1600 J/kgK; timber 700 kg/m3: 0.18 W/mK, 1600 J/kgK; PVC flexible 1200 kg/m3: 0.14 W/mK, 1000 J/kgK; polyurethane foam 70 kg/m3: 0.05 W/mK, 1500 J/kgK; wool felt and carpet underlay 120-200 kg/m3: 0.05-0.06 W/mK, 1300 J/kgK)."),
    ref("wood-handbook-2021", "Forest Products Laboratory (2021). Wood Handbook - Wood as an Engineering Material, FPL-GTR-282, USDA (European beech 710 kg/m3 and Scots pine 510 kg/m3 at 12 % moisture content; emissivity of painted and finished wood about 0.9)."),
    ref("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (Table A.11: paints 0.89-0.97 whatever the colour, wood 0.82-0.92, cloth 0.75-0.90; solar absorptance of red paint about 0.6-0.7, of white paint 0.2-0.3)."),
    ref("who-growth-2006", "WHO Multicentre Growth Reference Study Group (2006). WHO Child Growth Standards: weight-for-age, median 16.3 kg at 4 years (boys), height 1.03 m."),
    ref("din-33402-2", "DIN 33402-2:2020-12 Ergonomie - Körpermaße des Menschen - Teil 2: Werte (children's lower leg length with foot at 4 years about 0.27 m, the basis of the saddle to footrest drop)."),
    ref("rocking-horse-type", "Catalogue-typical data of board-built wooden rocking horses of the 1960s to 1980s for children of 3 to 6 years (no brand): length over the rockers 0.95-1.10 m, width over the rockers 0.28-0.33 m and 0.34-0.38 m over the footrest, height at the ears 0.70-0.80 m, seat height 0.45-0.50 m, rocker radius 1.2-1.5 m, mass 7-10 kg; pine boards and box body, beech rockers and dowels, carriage bolts M6, vinyl saddle, mane and tail of horsehair, plush or sisal."),
    ref("moving-blanket", "Catalogue-typical data of moving blankets (Packdecken) of recycled textile fibre felt: 1.5 x 2.0 m, 4-5 mm thick, 550-650 g/m2, about 1.8 kg; folded twice each way to 1.16 x 0.50 m it is about 20 mm thick."),
    ref("vinyl-saddle", "Catalogue-typical data of upholstery vinyl (PVC-coated fabric 0.6-0.8 kg/m2) over 5 mm polyurethane foam; as a 7 mm pad about 0.9 kg/m2."),
    ref("yarn-and-sisal", "Catalogue-typical data: hand-knitting wool yarn in a stapled fringe, bulk density about 150 kg/m3; three-strand sisal rope 20 mm, about 0.25 kg/m solid and about 300 kg/m3 unlaid and frayed."),
    ref("semio-used-household", "Semio staffage content, used and reclaimed completion 2026-12-23: dimensions, masses and traces of use are authored from typical second-hand products of the type; parameters tagged authored-estimate are not taken from a datasheet."),
]


def materials():
    """🧱️ The materials with their thermal and structural properties, aged where the surface has aged."""
    return [
        {"id": "beech-painted", "title": T("Beech with red enamel paint, worn to the wood on the undersides", "Buche mit rotem Lack, an den Unterseiten bis aufs Holz abgerieben"), "emissivity": 0.9, "solarAbsorptivity": 0.62, "densityKgM3": 710, "conductivityWmK": 0.18, "specificHeatJKgK": 1600, "elasticModulusPa": 13e9, "strengthPa": 40e6, "source": "literature", "reference": "en-338"},
        {"id": "beech-bare", "title": T("Bare beech dowel, polished dark by hands and shoes", "Rohe Buchenstange, von Händen und Schuhen dunkel poliert"), "emissivity": 0.88, "solarAbsorptivity": 0.6, "densityKgM3": 710, "conductivityWmK": 0.18, "specificHeatJKgK": 1600, "elasticModulusPa": 13e9, "strengthPa": 40e6, "source": "literature", "reference": "en-338"},
        {"id": "softwood-painted", "title": T("Pine with dapple-grey paint, yellowed, chipped and scuffed", "Kiefer mit apfelschimmelgrauem Anstrich, vergilbt, abgeplatzt und verschrammt"), "emissivity": 0.9, "solarAbsorptivity": 0.42, "densityKgM3": 500, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
        {"id": "vinyl-foam", "title": T("Red upholstery vinyl over foam, cracked along the seat", "Rotes Polsterkunstleder über Schaumstoff, entlang des Sitzes rissig"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": 130, "conductivityWmK": 0.06, "specificHeatJKgK": 1400, "source": "authored-estimate", "reference": "vinyl-saddle"},
        {"id": "wool-yarn", "title": T("Cream wool yarn of the replaced mane", "Cremefarbenes Wollgarn der ersetzten Mähne"), "emissivity": 0.88, "solarAbsorptivity": 0.35, "densityKgM3": 150, "conductivityWmK": 0.045, "specificHeatJKgK": 1360, "source": "authored-estimate", "reference": "yarn-and-sisal"},
        {"id": "sisal", "title": T("Sisal rope, unlaid and frayed", "Sisalseil, aufgedreht und ausgefranst"), "emissivity": 0.88, "solarAbsorptivity": 0.5, "densityKgM3": 300, "conductivityWmK": 0.06, "specificHeatJKgK": 1350, "source": "authored-estimate", "reference": "yarn-and-sisal"},
        {"id": "felt-blanket", "title": T("Moving blanket of grey recycled fibre felt, folded", "Umzugsdecke aus grauem Reißfaserfilz, gefaltet"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 155, "conductivityWmK": 0.055, "specificHeatJKgK": 1300, "elasticModulusPa": 1e6, "strengthPa": 0.2e6, "source": "authored-estimate", "reference": "moving-blanket"},
        {"id": "zinc-steel", "title": T("Zinc-plated steel mending plate and bolts, dulled", "Verzinktes Flickblech und Schrauben aus Stahl, matt geworden"), "emissivity": 0.28, "solarAbsorptivity": 0.6, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "source": "literature", "reference": "incropera-2018"},
    ]


def layer(id, en, de, kind, material, t, k, rho, c, source="literature", reference="iso-10456-2007"):
    """🧶️ One thermal layer with resistance and areal heat capacity from its thickness."""
    return {"id": id, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": rnd(t / k), "heatCapacityJM2K": rnd(t * rho * c), "source": source, "reference": reference}


AREA = {}


def hand_areas():
    """🧮️ Outer areas by hand from the 1:50 parts: the surfaces of the parts of a region less the faces two of them share."""
    ps = {p.id: p for p in parts50()}
    s = lambda *ids: sum(ps[i].surface() for i in ids)
    AREA["rockers"] = round(s("rocker-r", "rocker-l", "crossbar-f", "crossbar-r") - 2 * 2 * 2 * 0.07 * 0.02, 3)
    leg_in_barrel = 0.092 * 0.058
    head_in_barrel = 0.0085
    AREA["horse"] = round(s("barrel", "leg-fr", "leg-fl", "leg-rr", "leg-rl", "head") - 4 * 2 * leg_in_barrel - 2 * head_in_barrel - 0.034 * 0.19, 3)
    AREA["grips"] = round(s("handle", "footrest"), 3)
    AREA["saddle"] = round(s("saddle"), 3)
    AREA["mane"] = round(s("mane", "forelock"), 3)
    AREA["tail"] = round(s("tail"), 3)
    AREA["blanket"] = round(s("blanket"), 3)


hand_areas()


def regions():
    """🔥️ The seven thermal regions with their outer areas from the 1:50 model."""
    def reg(id, en, de, mat, L, geom, svf, lay, extra=None):
        r = {"id": id, "title": T(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": AREA[id], "characteristicLengthM": L, "geometry": geom, "skyViewFactor": svf, "layers": [lay], "heatCapacityJM2K": lay["heatCapacityJM2K"], "source": "authored-estimate", "reference": lay["reference"]}
        r.update(extra or {})
        return r
    return [
        reg("rockers", "Bow rockers and cross bars (red paint on beech, worn)", "Bogenkufen und Querleisten (roter Lack auf Buche, abgerieben)", "beech-painted", 0.058, "vertical-plate", 0.3, layer("rocker-beech", "Beech 26 mm (half thickness for each face)", "Buche 26 mm (halbe Dicke je Seite)", "timber", "beech-painted", 0.013, 0.18, 710, 1600), {"ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        reg("horse", "Barrel, legs, head and neck (dapple-grey paint on pine, scuffed)", "Rumpf, Beine, Kopf und Hals (apfelschimmelgrauer Anstrich auf Kiefer, verschrammt)", "softwood-painted", 0.17, "cylinder", 0.45, layer("horse-pine", "Pine boards 20-34 mm (13 mm effective for each face)", "Kiefernbretter 20-34 mm (13 mm wirksam je Seite)", "timber", "softwood-painted", 0.013, 0.13, 500, 1600)),
        reg("grips", "Handle and footrest dowels (bare beech, hand-polished)", "Griff- und Fußstange (rohe Buche, handpoliert)", "beech-bare", 0.025, "cylinder", 0.5, layer("grip-beech", "Beech dowel 24-26 mm (a quarter of the diameter as the equivalent slab)", "Buchenstange 24-26 mm (ein Viertel des Durchmessers als gleichwertige Platte)", "timber", "beech-bare", 0.006, 0.18, 710, 1600)),
        reg("saddle", "Vinyl saddle with girth, cracked (both faces of the 7 mm pad)", "Kunstledersattel mit Gurt, rissig (beide Seiten des 7-mm-Polsters)", "vinyl-foam", 0.2, "cylinder", 0.6, layer("saddle-pad", "Vinyl on foam 7 mm", "Kunstleder auf Schaumstoff 7 mm", "polymer", "vinyl-foam", 0.007, 0.06, 130, 1400, source="authored-estimate", reference="vinyl-saddle"), {"areaBasis": "total"}),
        reg("mane", "Replaced mane and forelock of wool yarn", "Ersetzte Mähne und Stirnschopf aus Wollgarn", "wool-yarn", 0.04, "vertical-plate", 0.6, layer("mane-yarn", "Yarn fringe 30 mm (half thickness for each face)", "Garnfranse 30 mm (halbe Dicke je Seite)", "hair", "wool-yarn", 0.015, 0.045, 150, 1360, source="authored-estimate", reference="yarn-and-sisal")),
        reg("tail", "Sisal rope tail, frayed", "Schweif aus Sisalseil, ausgefranst", "sisal", 0.05, "cylinder", 0.4, layer("tail-sisal", "Sisal bundle 50 mm (a quarter of the diameter as the equivalent slab)", "Sisalbündel 50 mm (ein Viertel des Durchmessers als gleichwertige Platte)", "hair", "sisal", 0.0125, 0.06, 300, 1350, source="authored-estimate", reference="yarn-and-sisal")),
        reg("blanket", "Folded moving blanket", "Gefaltete Umzugsdecke", "felt-blanket", 0.5, "horizontal-plate-up", 0.3, layer("blanket-felt", "Fibre felt, four layers, 20 mm", "Reißfaserfilz, vier Lagen, 20 mm", "insulation", "felt-blanket", 0.02, 0.055, 155, 1300, source="authored-estimate", reference="moving-blanket")),
    ]


JOINTS = {50: 0.02, 100: 0.024, 200: 0.036, 500: 0.075}
MARKS = {50: 0.012, 100: 0.016, 200: 0.022, 500: 0.0375}


def jbox(id, b, p, z, size, member):
    """🔩️ A joint block at a rest world point."""
    u, v = local(b, p)
    return {"id": id, "kind": "box", "bone": b, "material": "zinc-steel", "role": "detail", "tone": 0.3, "size": [rnd(size[0]), rnd(size[1]), rnd(size[2])], "transform": {"translation": [rnd(u), rnd(v), rnd(z)]}, "member": member, "part": "joint"}


def volume_lists(scale):
    """🧊️ Body, thermal and structure lists of one scale from its parts."""
    parts = PARTS[scale]()
    body = [p.solid() for p in parts]
    thermal = [{"id": f"th-{p.id}", "of": p.id, "region": p.region} for p in parts if not p.texture]
    if scale == 500:
        mane = Prism("th-mane", "head", H([(0.095, 0.468), (0.150, 0.610), (0.232, 0.757), (0.300, 0.757), (0.250, 0.640), (0.180, 0.470)]), -0.0375, 0.0375, "wool-yarn", "mane", 0.94).solid()
        mane["region"] = "mane"
        thermal.append(mane)
    members = ["blanket", "rocker-r", "rocker-l", "crossbar-f", "crossbar-r", "leg-fr", "leg-fl", "leg-rr", "leg-rl", "barrel", "head", "handle", "footrest", "tail"]
    structure = [{"id": f"m-{i}", "of": i, "member": i, "part": "member"} for i in members]
    j = JOINTS[scale]
    zi = {50: ZI, 100: ZI, 200: 0.125, 500: 0.1145}[scale]
    zl = {50: ZL, 100: ZL, 200: 0.100, 500: 0.1145}[scale]
    for side, sgn in (("r", -1), ("l", 1)):
        structure.append(jbox(f"j-hoof-f{side}", f"leg-f{side}", HOOF_F, sgn * zi, (j, j, j), f"leg-f{side}"))
        structure.append(jbox(f"j-hoof-r{side}", f"leg-r{side}", HOOF_R, sgn * zi, (j, j, j), f"leg-r{side}"))
        structure.append(jbox(f"j-hip-f{side}", f"leg-f{side}", (0.148, TB + 0.395), sgn * zl, (j, j, j), f"leg-f{side}"))
        structure.append(jbox(f"j-hip-r{side}", f"leg-r{side}", (-0.148, TB + 0.395), sgn * zl, (j, j, j), f"leg-r{side}"))
        structure.append(jbox(f"j-crossbar-f{side}", "crossbar-f", on_arc(R - 0.029 if scale < 500 else R - 0.0375, 19), sgn * zi, (j, j, j), "crossbar-f"))
        structure.append(jbox(f"j-crossbar-r{side}", "crossbar-r", on_arc(R - 0.029 if scale < 500 else R - 0.0375, -19), sgn * zi, (j, j, j), "crossbar-r"))
        structure.append(jbox(f"j-footrest-{side}", "footrest", FOOTREST, sgn * (ZL + 0.013), (j, j, j), "footrest"))
    structure.append(jbox("j-neck", "head", (0.19, TB + 0.465), 0, (j, j, j), "head"))
    structure.append(jbox("j-handle", "handle", HANDLE, 0, (j, j, j), "handle"))
    structure.append(jbox("j-dock", "tail", (DOCK[0] + 0.004, DOCK[1] - 0.012), 0, (j, j, j), "tail"))
    r = MARKS[scale]
    for b, (m, c) in MASSES.items():
        u, v = local(b, on_arc(R - (0.029 if scale < 500 else 0.0375), 0) if b.startswith("rocker") else c)
        for side, sgn in ((("", 0),) if b[-2:] not in ("-r", "-l", "fr", "fl", "rr", "rl") or b in ("crossbar-r", "crossbar-f") else ((b[-1], -1 if b[-1] == "r" else 1),)):
            zc = sgn * ((ZI + ZO) / 2 if b.startswith("rocker") else (ZI + ZL) / 2)
            structure.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "zinc-steel", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [rnd(u), rnd(v), rnd(zc)]}, "member": b if b in members else ("barrel" if b == "saddle" else "head"), "part": "mass"})
    return body, thermal, structure


VOLUME_DECISIONS = {
    50: [
        T("Body for the 7.5 mm feature: two bow rockers as prisms of their true side profile (58 mm band on the 1.30 m ground circle, 26 mm thick, rounded tips), two 70 by 20 mm cross bars between them, four 26 mm leg boards with knee and hock shapes lapped on the inner faces of the rockers and on the flanks of the barrel, the barrel as a loft of eight superellipse sections (the rounded glued box), the saddle as a hollow 7 mm sleeve round it, the head and neck as a 34 mm board of 22 corners with the chipped ear, the yarn mane and forelock wider than the board, both beech dowels as 16-sided prisms, the tail as a loft of five round sections and the blanket with rounded corners; the 2 mm mending plate is texture.", "Körper für das Merkmal von 7,5 mm: zwei Bogenkufen als Prismen ihres wahren Seitenprofils (58-mm-Band auf dem Bodenkreis von 1,30 m, 26 mm dick, gerundete Spitzen), zwei Querleisten 70 mal 20 mm dazwischen, vier 26-mm-Beinbretter mit Knie- und Sprunggelenkform, innen an die Kufen und an die Flanken des Rumpfs geblattet, der Rumpf als Loft aus acht Superellipsen-Schnitten (der gerundete verleimte Kasten), der Sattel als hohle 7-mm-Hülse darum, Kopf und Hals als 34-mm-Brett mit 22 Ecken und dem abgeplatzten Ohr, Garnmähne und Stirnschopf breiter als das Brett, beide Buchenstangen als 16-seitige Prismen, der Schweif als Loft aus fünf runden Schnitten und die Decke mit gerundeten Ecken; das 2-mm-Flickblech ist Textur."),
        T("Thermal: every body solid except the mending plate names its region (rockers, horse, grips, saddle, mane, tail, blanket); the areas are the outer areas of these solids.", "Thermik: jeder Körper außer dem Flickblech nennt seine Region (Kufen, Pferd, Griffe, Sattel, Mähne, Schweif, Decke); die Flächen sind die Außenflächen dieser Körper."),
        T("Structure: blanket, rockers, cross bars, legs, barrel, neck board, dowels and tail are members by reference to their true bodies; joints at the bolted hoof laps, the hips, the cross bar ends, the neck, the handle, the footrest and the dock; masses at the centres of the bones; the supports are the rolling contacts of the rockers or the two carrying hands of the pose.", "Tragwerk: Decke, Kufen, Querleisten, Beine, Rumpf, Halsbrett, Stangen und Schweif sind Glieder durch Verweis auf ihre wahren Körper; Knoten an den verschraubten Hufblättern, den Hüften, den Enden der Querleisten, dem Hals, dem Griff, der Fußstange und der Schweifrübe; Massen in den Knochenschwerpunkten; Auflager sind die Rollkontakte der Kufen oder die zwei tragenden Hände der Pose."),
    ],
    100: [
        T("Body, a new model for the 15 mm feature: rockers as ten-segment bows with square-cut tips, legs as seven-corner boards without knee and hock, the barrel as a loft of six sections, the saddle as an 8 mm sleeve, the head as a board of fourteen corners with a plain ear, mane and forelock as six- and four-corner prisms, dowels as ten-sided prisms, the tail as three sections and the blanket as a plain slab; the mending plate is left out.", "Körper, ein neues Modell für das Merkmal von 15 mm: Kufen als Bögen aus zehn Abschnitten mit gerade geschnittenen Spitzen, Beine als siebeneckige Bretter ohne Knie und Sprunggelenk, der Rumpf als Loft aus sechs Schnitten, der Sattel als 8-mm-Hülse, der Kopf als Brett mit vierzehn Ecken und schlichtem Ohr, Mähne und Stirnschopf als sechs- und viereckige Prismen, Stangen als zehnseitige Prismen, der Schweif aus drei Schnitten und die Decke als schlichte Platte; das Flickblech entfällt."),
        T("Thermal and structure follow the body by reference; joints are 24 mm blocks, masses 32 mm markers.", "Thermik und Tragwerk folgen dem Körper durch Verweis; Knoten sind 24-mm-Blöcke, Massen 32-mm-Marken."),
    ],
    200: [
        T("Body, a new model for the 30 mm feature: rockers 60 by 30 mm as six-segment bows, legs as straight 30 mm boards, cross bars 70 by 30 mm, the barrel as four sections, the saddle as one solid band (its wall and the barrel under it), the head as a 34 mm board of ten corners with a 34 mm ear, the mane as one band, dowels 30 mm as eight-sided prisms, the tail 32 mm at its root and the blanket as a declared 20 mm sheet; the forelock is merged into the head.", "Körper, ein neues Modell für das Merkmal von 30 mm: Kufen 60 mal 30 mm als Bögen aus sechs Abschnitten, Beine als gerade 30-mm-Bretter, Querleisten 70 mal 30 mm, der Rumpf aus vier Schnitten, der Sattel als ein massives Band (seine Wand und der Rumpf darunter), der Kopf als 34-mm-Brett mit zehn Ecken und 34-mm-Ohr, die Mähne als ein Band, Stangen 30 mm als achtseitige Prismen, der Schweif an der Wurzel 32 mm und die Decke als erklärtes 20-mm-Blatt; der Stirnschopf geht im Kopf auf."),
        T("Thermal and structure follow the generalised body; joints are 36 mm blocks, masses 44 mm markers.", "Thermik und Tragwerk folgen dem verallgemeinerten Körper; Knoten sind 36-mm-Blöcke, Massen 44-mm-Marken."),
    ],
    500: [
        T("Body for the 75 mm feature, each part widened only as far as the feature asks: rockers 75 by 75 mm as four-segment bows with their outer faces in place, legs as straight 75 mm bars in the planes of the rockers, cross bars 75 mm square, the barrel as three sections, the saddle band, head and neck as one 75 mm wedge of eight corners that takes in ear, mane and forelock, handle and footrest as 75 mm hexagonal bars of their true lengths, the tail as a 76 mm bundle and the blanket as a declared 20 mm sheet.", "Körper für das Merkmal von 75 mm, jedes Teil nur so weit verbreitert, wie das Merkmal verlangt: Kufen 75 mal 75 mm als Bögen aus vier Abschnitten bei unveränderten Außenflächen, Beine als gerade 75-mm-Stäbe in den Ebenen der Kufen, Querleisten 75 mm im Quadrat, der Rumpf aus drei Schnitten, das Sattelband, Kopf und Hals als ein 75-mm-Keil mit acht Ecken, der Ohr, Mähne und Stirnschopf aufnimmt, Griff und Fußstange als sechseckige 75-mm-Stäbe in wahrer Länge, der Schweif als 76-mm-Bündel und die Decke als erklärtes 20-mm-Blatt."),
        T("Thermal: one surface per body solid by reference; the mane, which the body merges into the neck, keeps a thermal solid of its own along the crest inside the neck wedge.", "Thermik: eine Fläche je Körper durch Verweis; die Mähne, die der Körper in den Hals einbezieht, behält einen eigenen thermischen Körper entlang des Mähnenkamms im Halskeil."),
        T("Structure: the members by reference, joints as 75 mm blocks and masses as 75 mm markers.", "Tragwerk: die Glieder durch Verweis, Knoten als 75-mm-Blöcke und Massen als 75-mm-Marken."),
    ],
}


def volumes():
    """🗃️ The volumes of the four scales."""
    out = {}
    for scale in (50, 100, 200, 500):
        body, thermal, structure = volume_lists(scale)
        out[str(scale)] = {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[scale]}
    return out


def symbol():
    """🔣️ A true-extent symbol of the horse on its blanket in all three views."""
    pen = {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}
    f = lambda id, z, pts, tone: poly(id, "ground", "body", z, pts, True, filled=True, tone=tone)
    side = H([(XC - 0.497, 0.099), (XC - 0.26, 0.026), (XC, 0.0), (XC + 0.26, 0.026), (XC + 0.497, 0.099), (XC + 0.48, 0.15), (0.34, 0.09), (0.20, 0.40), (0.275, 0.40), (0.30, 0.53), (0.447, 0.53), (0.30, 0.757), (0.25, 0.757), (0.10, 0.49), (-0.275, 0.49), (-0.275, 0.40), (-0.20, 0.40), (-0.34, 0.09), (XC - 0.48, 0.15)])
    g = {
        "elevation": [f("sym-blanket", 1, [(BX0, 0), (BX1, 0), (BX1, TB), (BX0, TB)], 0.4), f("sym-horse", 2, side, 0.8)],
        "front": [f("sym-blanket", 1, [(-BZ, 0), (BZ, 0), (BZ, TB), (-BZ, TB)], 0.4), f("sym-rocker-r", 2, [(-ZO, TB), (-ZL, TB), (-ZL, TB + 0.425), (-ZO, TB + 0.425)], 0.6), f("sym-rocker-l", 3, [(ZL, TB), (ZO, TB), (ZO, TB + 0.425), (ZL, TB + 0.425)], 0.6), f("sym-barrel", 4, [(-0.102, TB + 0.315), (0.102, TB + 0.315), (0.102, TB + 0.49), (0.017, TB + 0.49), (0.017, TB + 0.757), (-0.017, TB + 0.757), (-0.017, TB + 0.49), (-0.102, TB + 0.49)], 0.8), f("sym-handle", 5, [(-0.13, TB + 0.60), (0.13, TB + 0.60), (0.13, TB + 0.63), (-0.13, TB + 0.63)], 0.7)],
        "plan": [f("sym-blanket", 1, [(BX0, -BZ), (BX1, -BZ), (BX1, BZ), (BX0, BZ)], 0.4), f("sym-rocker-r", 2, [(XC - 0.497, -ZO), (XC + 0.497, -ZO), (XC + 0.497, -ZI), (XC - 0.497, -ZI)], 0.6), f("sym-rocker-l", 3, [(XC - 0.497, ZI), (XC + 0.497, ZI), (XC + 0.497, ZO), (XC - 0.497, ZO)], 0.6), f("sym-barrel", 4, [(-0.275, -0.102), (0.275, -0.102), (0.275, -0.017), (0.447, -0.017), (0.447, 0.017), (0.275, 0.017), (0.275, 0.102), (-0.275, 0.102)], 0.8), f("sym-handle", 5, [(0.313, -0.13), (0.343, -0.13), (0.343, 0.13), (0.313, 0.13)], 0.7)],
    }
    return [{"id": "used-rocking-horse-symbol", "title": T("Rocking horse on its blanket, true extent", "Schaukelpferd auf seiner Decke, wahre Ausdehnung"), "description": T("The rocking horse as a pictogram in three views: the bow of the rockers with legs, barrel and raised head on the 1.16 m blanket, the two rocker planes with barrel, head board and handle in front, rockers, barrel and the T of the handle over the blanket in plan.", "Das Schaukelpferd als Piktogramm in drei Ansichten: der Bogen der Kufen mit Beinen, Rumpf und erhobenem Kopf auf der 1,16-m-Decke, die zwei Kufenebenen mit Rumpf, Kopfbrett und Griff von vorn, Kufen, Rumpf und das T der Griffstange über der Decke in der Draufsicht."), "semantics": "true-extent", "units": "model-m", "denominators": [500, 200], "pens": pen, "hatches": [], "geometry": g, "dimensionalNote": T("Model metres at real size in the frame of the asset (x ahead, lateral positive to the left, y up), stored pose: horse 0.99 m long over the rockers, 0.30 m wide over the rockers and 0.36 m over the footrest, 0.76 m high, on the 20 mm blanket of 1.16 by 0.50 m.", "Modellmeter in wahrer Größe im Koordinatensystem des Objekts (x nach vorn, seitlich positiv nach links, y nach oben), Lagerpose: Pferd 0,99 m lang über die Kufen, 0,30 m breit über die Kufen und 0,36 m über die Fußstange, 0,76 m hoch, auf der 20-mm-Decke von 1,16 mal 0,50 m.")}]


def thermal():
    """🌡️ The thermal model: a children's room with still air, seven passive regions, no emitters."""
    return {
        "environment": {"airTempC": 21, "meanRadiantTempC": 21, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 300, "diffuseFraction": 0.2, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions(), "emitters": [],
        "assumptions": [
            T("Painted wood: emissivity 0.9 whatever the colour (Incropera Table A.11). The dapple-grey paint of the horse has yellowed and is scuffed to the wood on legs and muzzle, which raises its solar absorptance from about 0.3 of new off-white enamel to 0.42 (authored-estimate); the red rockers are worn to bare beech along their undersides and tips and are taken at 0.62 instead of 0.68; the bare dowels are darkened by hands and shoes (0.6).", "Gestrichenes Holz: Emissionsgrad 0,9 unabhängig von der Farbe (Incropera Tabelle A.11). Der apfelschimmelgraue Anstrich des Pferds ist vergilbt und an Beinen und Maul bis aufs Holz verschrammt, was die solare Absorption von etwa 0,3 eines neuen cremeweißen Lacks auf 0,42 hebt (Schätzwert); die roten Kufen sind an Unterseiten und Spitzen bis auf die rohe Buche abgerieben und mit 0,62 statt 0,68 angesetzt; die rohen Stangen sind von Händen und Schuhen nachgedunkelt (0,6)."),
            T("The saddle area is the total surface of the 7 mm pad, both faces; at rest its inner face lies on the barrel (contact fraction 0.5 at room temperature), in use the child covers a further 0.22 of it at 26 degC clothing temperature. The replaced mane is a dense fringe of wool yarn and is treated as a surface, not as a hair coat.", "Die Sattelfläche ist die gesamte Oberfläche des 7-mm-Polsters, beide Seiten; in Ruhe liegt die Innenseite am Rumpf an (Kontaktanteil 0,5 bei Raumtemperatur), im Gebrauch bedeckt das Kind weitere 0,22 davon mit 26 degC Bekleidungstemperatur. Die ersetzte Mähne ist eine dichte Franse aus Wollgarn und wird als Oberfläche behandelt, nicht als Haarkleid."),
            T("In use the child's hands and shoes cover 30 % of the dowels at 31 degC and the calves 10 % of the horse at 29 degC (authored-estimate, clothing surface temperatures of ISO 7730 order); the blanket lies with half its outer area on a floor at 20 degC; a toy draws no power (passive, 0 W).", "Im Gebrauch bedecken Hände und Schuhe des Kindes 30 % der Stangen mit 31 degC und die Waden 10 % des Pferds mit 29 degC (Schätzwert, Bekleidungsoberflächen in der Größenordnung von ISO 7730); die Decke liegt mit der Hälfte ihrer Außenfläche auf einem Boden von 20 degC; ein Spielzeug nimmt keine Leistung auf (passiv, 0 W)."),
            T("Reference case: a children's room at 21 degC with still air and a window sun patch of 300 W/m2 that does not reach the horse by default.", "Referenzfall: ein Kinderzimmer mit 21 degC, ruhiger Luft und einem Fenster-Sonnenfleck von 300 W/m2, der das Pferd standardmäßig nicht erreicht."),
        ],
    }


def structure():
    """🏗️ The structural model: supports come from the pose, the rolling contacts of the rockers or the two carrying hands."""
    return {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("Supports follow the pose. On the blanket each rocker touches the floor in one rolling contact; the two contact anchors ride on the bone `sway`, whose origin is the contact point, so they travel with the rolling horse (0.20 m each way at 9 degrees: arc length = 1.30 m times the angle). At rest the centre of gravity stands over the contact: the rocker arc is centred 24 mm ahead of the middle of the barrel because head, handle and footrest pull the centre of gravity forward. Carried, the weight hangs on two pins, one hand round the handle and one under the rump.", "Die Auflager folgen der Pose. Auf der Decke berührt jede Kufe den Boden in einem Rollkontakt; die zwei Kontaktanker sitzen auf dem Knochen `sway`, dessen Ursprung der Berührpunkt ist, und wandern so mit dem rollenden Pferd (0,20 m nach jeder Seite bei 9 Grad: Bogenlänge = 1,30 m mal Winkel). In Ruhe steht der Schwerpunkt über dem Berührpunkt: der Kufenbogen ist 24 mm vor der Rumpfmitte zentriert, weil Kopf, Griff und Fußstange den Schwerpunkt nach vorn ziehen. Getragen hängt das Gewicht an zwei Gelenken, einer Hand um den Griff und einer unter der Kruppe."),
        T("The model is quasi-static: at the ends of the swing the weight of horse and child stands 0.11 m beside the contact and the unbalanced moment is what swings them back (restoring moment about 235 N times 0.11 m = 26 N m at 9 degrees); the inertia of the swing is not solved. The solver treats the asset as one rigid body, so in the carried pose the 1.8 kg blanket that stays on the floor is counted on the hands as well.", "Das Modell ist quasistatisch: an den Enden des Schwungs steht das Gewicht von Pferd und Kind 0,11 m neben dem Berührpunkt, und das unausgeglichene Moment schwingt sie zurück (Rückstellmoment etwa 235 N mal 0,11 m = 26 N m bei 9 Grad); die Trägheit des Schwungs wird nicht gelöst. Der Löser behandelt das Objekt als einen starren Körper, daher wird in der Tragepose auch die am Boden bleibende Decke von 1,8 kg an den Händen gezählt."),
        T("Members: rockers 26 x 58 mm and dowels of beech (D40 after EN 338), legs 26 x 60 mm, neck board 34 mm and the box barrel of 20 mm boards of pine (C24); a child of 16.3 kg (WHO median at 4 years) puts 78 % on the saddle, 16 % on the footrest and 6 % on the handle. EN 71-1 clause 4.15 tests such a toy with 50 kg on the seat; that test load is three times the service load and is not modelled here.", "Glieder: Kufen 26 x 58 mm und Stangen aus Buche (D40 nach EN 338), Beine 26 x 60 mm, Halsbrett 34 mm und der Kastenrumpf aus 20-mm-Brettern aus Kiefer (C24); ein Kind von 16,3 kg (WHO-Median mit 4 Jahren) gibt 78 % auf den Sattel, 16 % auf die Fußstange und 6 % auf den Griff. EN 71-1 Abschnitt 4.15 prüft ein solches Spielzeug mit 50 kg auf dem Sitz; diese Prüflast ist das Dreifache der Gebrauchslast und hier nicht modelliert."),
    ]}


def dims():
    """📏️ The real envelope of the rest pose from the 1:50 parts and the total mass."""
    xs, ys, zs = [], [], []
    for p in parts50():
        x0, x1, y0, y1, z0, z1 = p.ranges()
        xs += [x0, x1]
        ys += [y0, y1]
        zs += [z0, z1]
    return {"heightM": rnd(max(ys) - min(ys)), "widthM": rnd(max(xs) - min(xs)), "depthM": rnd(max(zs) - min(zs)), "massKg": rnd(sum(m for m, _ in MASSES.values()))}


def tag(id, en=None, de=None):
    """🏷️ A tag with its titles: an existing id takes them from the tag table of the ticket, a new id states them."""
    known = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
    if id in known:
        return {"id": id, "title": known[id]}
    return {"id": id, "title": T(en, de)}


def asset():
    """🏺️ The whole asset document."""
    d = dims()
    a = {
        "id": "used-rocking-horse",
        "category": "objects",
        "title": T("Used Rocking Horse", "Gebrauchtes Schaukelpferd"),
        "summary": T("A second-hand wooden rocking horse of the board-built type: two red bow rockers of beech, four leg boards, a rounded box barrel and a head cut from one board with a handle dowel through it, a footrest dowel, a cracked vinyl saddle, a mane replaced by wool yarn and a rope tail, with paint worn off the rocker undersides, a chipped ear and a steel plate over a cracked rocker; stored on a folded moving blanket, carried by one person, and rocking with a child.", "Ein gebrauchtes Holzschaukelpferd in Brettbauweise: zwei rote Bogenkufen aus Buche, vier Beinbretter, ein gerundeter Kastenrumpf und ein aus einem Brett geschnittener Kopf mit durchgesteckter Griffstange, eine Fußstange, ein rissiger Kunstledersattel, eine durch Wollgarn ersetzte Mähne und ein Seilschweif, mit an den Kufenunterseiten abgeriebener Farbe, einem abgeplatzten Ohr und einem Flickblech über einer gerissenen Kufe; gelagert auf einer gefalteten Umzugsdecke, von einer Person getragen und schaukelnd mit einem Kind."),
        "tags": [tag("used"), tag("household"), tag("second-hand"), tag("children"), tag("rocking-horse", "rocking horse", "Schaukelpferd"), tag("toy", "toy", "Spielzeug"), tag("rocking"), tag("timber"), tag("beech"), tag("pine"), tag("painted", "painted", "gestrichen"), tag("repaired", "repaired", "repariert"), tag("moving-blanket")],
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T(
            f"Board-built wooden rocking horse of the common type of the 1960s to 1980s for children of 3 to 6 years (no brand): 0.99 m long over the rockers, 0.30 m wide over the rockers and 0.36 m over the footrest, 0.76 m high at the ear, saddle 0.49 m and footrest 0.215 m above the floor it stands on, rocker radius 1.30 m. Masses from the volumes of the 1:50 parts and the densities of the materials: {d['massKg']:.2f} kg in all, of which the horse {HORSE_KG:.2f} kg and the blanket {MASSES['blanket'][0]:.2f} kg. Traces of use: red paint worn to the wood along the rocker undersides and tips, a crack in the right rocker bridged by a screwed steel plate, dapple-grey paint yellowed and scuffed on legs and muzzle, one ear tip chipped off, the vinyl saddle cracked, the lost horsehair mane replaced by stapled wool yarn.",
            f"Holzschaukelpferd in Brettbauweise des verbreiteten Typs der 1960er bis 1980er Jahre für Kinder von 3 bis 6 Jahren (keine Marke): 0,99 m lang über die Kufen, 0,30 m breit über die Kufen und 0,36 m über die Fußstange, 0,76 m hoch am Ohr, Sattel 0,49 m und Fußstange 0,215 m über dem Boden, auf dem es steht, Kufenradius 1,30 m. Massen aus den Volumen der 1:50-Teile und den Dichten der Werkstoffe: insgesamt {d['massKg']:.2f} kg, davon das Pferd {HORSE_KG:.2f} kg und die Decke {MASSES['blanket'][0]:.2f} kg. Gebrauchsspuren: roter Lack an Kufenunterseiten und -spitzen bis aufs Holz abgerieben, ein Riss in der rechten Kufe mit einem aufgeschraubten Flickblech überbrückt, apfelschimmelgrauer Anstrich vergilbt und an Beinen und Maul verschrammt, eine Ohrspitze abgeplatzt, der Kunstledersattel rissig, die verlorene Rosshaarmähne durch angetackertes Wollgarn ersetzt.".replace(".", ",") if False else f"Holzschaukelpferd in Brettbauweise des verbreiteten Typs der 1960er bis 1980er Jahre für Kinder von 3 bis 6 Jahren (keine Marke): 0,99 m lang über die Kufen, 0,30 m breit über die Kufen und 0,36 m über die Fußstange, 0,76 m hoch am Ohr, Sattel 0,49 m und Fußstange 0,215 m über dem Boden, auf dem es steht, Kufenradius 1,30 m. Massen aus den Volumen der 1:50-Teile und den Dichten der Werkstoffe: insgesamt {d['massKg']:.2f} kg, davon das Pferd {HORSE_KG:.2f} kg und die Decke {MASSES['blanket'][0]:.2f} kg. Gebrauchsspuren: roter Lack an Kufenunterseiten und -spitzen bis aufs Holz abgerieben, ein Riss in der rechten Kufe mit einem aufgeschraubten Flickblech überbrückt, apfelschimmelgrauer Anstrich vergilbt und an Beinen und Maul verschrammt, eine Ohrspitze abgeplatzt, der Kunstledersattel rissig, die verlorene Rosshaarmähne durch angetackertes Wollgarn ersetzt.")}),
        "dimensions": d,
        "materials": materials(),
        "rig": rig(),
        "anchors": anchors(),
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": symbol(),
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal(),
        "structure": structure(),
        "volumes": volumes(),
        "presentation": {"defaultPose": "stored", "defaultClip": "rocking", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": a}


if __name__ == "__main__":
    doc = asset()
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print("[DEBUG] dims", doc["asset"]["dimensions"])
    print("[DEBUG] masses", {b: round(m, 3) for b, (m, _) in MASSES.items()})
    print("[DEBUG] horse kg", round(HORSE_KG, 3), "com", [round(v, 4) for v in HORSE_COM], "XC", XC, "balance with child deg", round(balance(), 3), "THETA_USE", THETA_USE)
    rest = sum(m * c[0] for b, (m, c) in MASSES.items() if b not in ("blanket", "rocker-r", "rocker-l", "crossbar-f", "crossbar-r"))
    carriage = sum(m for b, (m, c) in MASSES.items() if b in ("rocker-r", "rocker-l", "crossbar-f", "crossbar-r"))
    print("[DEBUG] XC for balance at rest", round(rest / (HORSE_KG - carriage), 4))
    print("[DEBUG] areas", AREA)
    for s in (50, 100, 200, 500):
        v = doc["asset"]["volumes"][str(s)]
        print("[DEBUG] solids", s, len(v["body"]), len(v["thermal"]), len(v["structure"]))
