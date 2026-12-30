"""🌀️ Authoritative generator of the reclaimed wrought-iron balcony railing: states every hand-chosen number and writes 🔣️.json next to it."""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text."""
    return {"en": en, "de": de}


def r5(x):
    """✂️ Rounds to 0.01 mm."""
    return round(float(x) + 0.0, 5)


TH = math.radians(12.0)
S, C = math.sin(TH), math.cos(TH)
L = 2.40
H = 1.00
BEAR_TOP = 0.10
LEG_A = 0.22
APEX = BEAR_TOP + LEG_A / math.tan(TH)
ZC = -LEG_A - 0.005 / C
ZP = ZC - 0.02
FRAME_X = (0.40, 2.00)
IRON = 7700.0
STILE = (0.03, 0.05)
FIELD = (0.05, 2.35)
BOT = (0.0, 0.010)
FRZ = (0.849, 0.857)
TOP = (0.972, 0.980)
RING_R, RING_BAR, RING_N = 0.0575, 0.010, 20
RING_V = (FRZ[1] + TOP[0]) / 2
BAL = 0.014
BAYS = 10
CLEAR = (FIELD[1] - FIELD[0] - 9 * BAL) / BAYS
PITCH = CLEAR + BAL
BAL_U = [FIELD[0] + CLEAR + BAL / 2 + k * PITCH for k in range(9)]
BAY_C = [FIELD[0] + CLEAR / 2 + k * PITCH for k in range(BAYS)]
SCR_T, SCR_D = 0.008, 0.016
SCR_P = 0.032
SCR_E = (CLEAR / 2 + SCR_P / 2) / 2
SCR_R0 = SCR_E - SCR_T / 2
SCR_TE = 0.30
VC = (BOT[1] + FRZ[0]) / 2
HR50 = [(0.980, -0.022), (0.984, -0.025), (0.989, -0.025), (0.9925, -0.021), (0.9965, -0.015), (0.999, -0.008), (1.0, 0.0), (0.999, 0.008), (0.9965, 0.015), (0.9925, 0.021), (0.989, 0.025), (0.984, 0.025), (0.980, 0.022)]
HR100 = [(0.972, -0.020), (0.980, -0.025), (0.990, -0.025), (1.0, -0.012), (1.0, 0.012), (0.990, 0.025), (0.980, 0.025), (0.972, 0.020)]
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
FILL_MIN = {50: 0.0, 100: 0.0, 200: 0.03, 500: 0.075}
BAND_START = {50: 20, 100: 75, 200: 150, 500: 350}
PENS = {50: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35},
        100: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25},
        200: {"body": 0.13, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.18},
        500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
BONE_Z = {"rest": 0.0, "bearer-a": 0.0, "bearer-b": 0.0, "panel": ZP, "frieze": ZP, "infill": ZP}
REGION = {"wrought-iron-painted": "ironwork-paint", "wrought-iron-cut": "ironwork-paint", "handrail-iron": "handrail-worn", "softwood-rest": "rest-timber", "softwood-bearer": "bearer-timber"}


def area2(poly):
    """📏️ Signed shoelace area of a ring."""
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2


def perimeter(poly):
    """📐️ Length of a closed ring."""
    return sum(math.dist(poly[i], poly[(i + 1) % len(poly)]) for i in range(len(poly)))


def ccw(poly):
    """🔄️ The ring in counter-clockwise order."""
    return list(poly) if area2(poly) > 0 else list(poly)[::-1]


def scroll_line(turns, step_deg):
    """🐚️ Centre line of the right-hand C-scroll about the bay centre: (s, t) with s towards the baluster, t up from the middle of the field; a straight back between two volutes that wind `turns` turns inwards."""
    n = max(2, round(turns * 360 / step_deg))
    upper = []
    for i in range(n + 1):
        a = 2 * math.pi * turns * i / n
        r = SCR_R0 - SCR_P * a / (2 * math.pi)
        upper.append((SCR_E + r * math.cos(math.pi - a), SCR_TE + r * math.sin(math.pi - a)))
    lower = [(s, -t) for s, t in upper][::-1]
    return lower + upper


def strip(line, half):
    """🎗️ The closed outline of a bar of half thickness `half` along a centre line."""
    left, right = [], []
    for i, p in enumerate(line):
        a, b = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        d = math.dist(a, b)
        nx, ny = -(b[1] - a[1]) / d, (b[0] - a[0]) / d
        left.append((p[0] + nx * half, p[1] + ny * half))
        right.append((p[0] - nx * half, p[1] - ny * half))
    return left + right[::-1]


def line_length(line):
    """🧵️ Length of an open polyline."""
    return sum(math.dist(line[i], line[i + 1]) for i in range(len(line) - 1))


def circle(c, r, n):
    """⭕️ A regular n-gon inscribed in the circle."""
    return [(c[0] + r * math.cos(2 * math.pi * i / n), c[1] + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


class Part:
    """🧱️ One solid of one scale together with the way it is drawn: a prism (profile swept along u, v or w), a box, an ellipsoid or a ring."""

    def __init__(self, sid, bone, material, tone, geom, role="body", views="EFP", pen=None, z=3.0, thin=None, repeat=None, **flags):
        self.id, self.bone, self.material, self.tone, self.geom, self.role = sid, bone, material, tone, geom, role
        self.views, self.pen, self.z, self.thin, self.repeat, self.flags = views, pen, z, thin, repeat, flags

    def count(self):
        return self.repeat[0] if self.repeat else 1

    def prism(self):
        """🔺️ The part as (sweep, profile, a0, a1); a box states the profile of its chosen sweep."""
        g = self.geom
        if g["t"] == "prism":
            return g["sweep"], g["profile"], g["a0"], g["a1"]
        (u0, v0, w0), (u1, v1, w1) = g["lo"], g["hi"]
        if g["sweep"] == "u":
            return "u", [(v0, w0), (v1, w0), (v1, w1), (v0, w1)], u0, u1
        if g["sweep"] == "w":
            return "w", [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], w0, w1
        return "v", [(u0, w0), (u1, w0), (u1, w1), (u0, w1)], v0, v1

    def extents(self):
        """📦️ Extents (du, dv, dw) of one copy."""
        g = self.geom
        if g["t"] == "box":
            return tuple(g["hi"][i] - g["lo"][i] for i in range(3))
        if g["t"] == "ell":
            return tuple(2 * x for x in g["r"])
        if g["t"] == "ring":
            return (2 * g["R"], 2 * g["R"], g["w1"] - g["w0"])
        sweep, prof, a0, a1 = self.prism()
        p, q = max(x for x, _ in prof) - min(x for x, _ in prof), max(y for _, y in prof) - min(y for _, y in prof)
        return {"u": (a1 - a0, p, q), "w": (p, q, a1 - a0), "v": (p, a1 - a0, q)}[sweep]

    def measures(self):
        """⚖️ Volume, outer area and centroid (u, v) of all copies."""
        g, n = self.geom, self.count()
        step = self.repeat[1] if self.repeat else (0, 0, 0)
        if g["t"] == "ell":
            a, b, c = g["r"]
            vol, area, cen = 2 / 3 * math.pi * a * b * c, 2 * math.pi * ((a * b) ** 1.6 / 3 + (a * c) ** 1.6 / 3 + (b * c) ** 1.6 / 3) ** (1 / 1.6), g["c"][:2]
        elif g["t"] == "ring":
            ar = math.pi * (g["R"] ** 2 - g["r"] ** 2)
            d = g["w1"] - g["w0"]
            vol, area, cen = ar * d, 2 * ar + 2 * math.pi * (g["R"] + g["r"]) * d, g["c"]
        else:
            sweep, prof, a0, a1 = self.prism()
            ar, per = abs(area2(prof)), perimeter(prof)
            vol, area = ar * (a1 - a0), 2 * ar + per * (a1 - a0)
            cx, cy = sum(p[0] for p in prof) / len(prof), sum(p[1] for p in prof) / len(prof)
            cen = {"u": ((a0 + a1) / 2, cx), "w": (cx, cy), "v": (cx, (a0 + a1) / 2)}[sweep]
        cen = (cen[0] + step[0] * (n - 1) / 2, cen[1] + step[1] * (n - 1) / 2)
        return vol * n, area * n, cen

    def solid(self):
        """🧊️ The volume solid."""
        g = self.geom
        out = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        if g["t"] == "box":
            lo, hi = g["lo"], g["hi"]
            out.update({"kind": "box", "size": [r5(hi[i] - lo[i]) for i in range(3)], "transform": {"translation": [r5((hi[i] + lo[i]) / 2) for i in range(3)]}})
        elif g["t"] == "ell":
            out.update({"kind": "ellipsoid", "radii": [r5(x) for x in g["r"]], "transform": {"translation": [r5(x) for x in g["c"]]}})
        elif g["t"] == "ring":
            out.update({"kind": "extrude", "profile": [[r5(x), r5(y)] for x, y in circle(g["c"], g["R"], g["n"])], "holes": [[[r5(x), r5(y)] for x, y in circle(g["c"], g["r"], g["n"])]], "plane": "xy", "from": r5(g["w0"]), "to": r5(g["w1"])})
        else:
            sweep, prof, a0, a1 = self.prism()
            prof = ccw(prof) if sweep != "v" else ccw([(w, u) for u, w in prof])
            out.update({"kind": "extrude", "profile": [[r5(x), r5(y)] for x, y in prof], "plane": {"u": "yz", "w": "xy", "v": "zx"}[sweep], "from": r5(a0), "to": r5(a1)})
        if self.repeat:
            out["repeat"] = {"count": self.repeat[0], "translation": [r5(x) for x in self.repeat[1]]}
        out.update(self.flags)
        return out

    def thin_in(self, view):
        """📏️ The smallest drawn width of the part in a view."""
        if self.thin and view in self.thin:
            return self.thin[view]
        du, dv, dw = self.extents()
        return {"E": min(du, dv), "F": min(dw, dv), "P": min(du, max(dw, dv * S))}[view]

    def shapes(self, view, scale):
        """✏️ The drawn shapes of the part in one view: every copy as its own shape, prisms as solid placements."""
        if view not in self.views:
            return []
        g, out = self.geom, []
        region = REGION[self.material]
        if self.flags.get("slender") and g["t"] == "ring" or self.id.startswith("scroll-") and self.flags.get("slender"):
            return [{"id": self.id, "bone": self.bone, "role": self.role, "z": self.z, "filled": True, "tone": self.tone, "region": region, "material": self.material, "penMm": 0.2 if view == "P" else self.pen, "kind": "body", "of": [self.id]}] if view in self.views else []
        for k in range(self.count()):
            du, dv, dw = [x * k for x in (self.repeat[1] if self.repeat else (0, 0, 0))]
            sid = self.id if self.count() == 1 else f"{self.id}-{k + 1:02d}"
            base = {"id": sid, "bone": self.bone, "role": self.role, "z": self.z, "filled": True, "tone": self.tone, "region": region, "material": self.material}
            if g["t"] == "ell":
                if view != "E":
                    continue
                base.update({"kind": "ellipse", "cx": r5(g["c"][0] + du), "cy": r5(g["c"][1] + dv), "rx": r5(g["r"][0]), "ry": r5(g["r"][1])})
            elif g["t"] == "ring":
                if view != "E":
                    continue
                c = (g["c"][0] + du, g["c"][1] + dv)
                rings = [circle(c, g["R"], g["n"]), circle(c, g["r"], g["n"])[::-1]]
                base.update({"kind": "path", "d": " ".join("M " + " L ".join(f"{r5(x)} {r5(y)}" for x, y in ring) + " Z" for ring in rings)})
            else:
                sweep, prof, a0, a1 = self.prism()
                off = {"u": (dv, dw, du), "w": (du, dv, dw), "v": (du, dw, dv)}[sweep]
                base.update({"kind": "poly", "points": [[r5(x + off[0]), r5(y + off[1])] for x, y in prof], "closed": True})
                lateral = BONE_Z[self.bone] if sweep == "w" else 0.0
                base["solid"] = {"kind": "extruded", "sweep": sweep, "z0": r5(a0 + off[2] + lateral), "z1": r5(a1 + off[2] + lateral)}
                thin = self.thin_in(view)
                if thin < FILL_MIN[scale]:
                    base["filled"] = False
                    base["penMm"] = max(PENS[scale]["body"], math.ceil(thin * 1000 / BAND_START[scale] * 100 + 1) / 100)
            if self.pen is not None and base["filled"]:
                base["penMm"] = self.pen
            out.append(base)
        return out


def box(sid, bone, material, tone, lo, hi, sweep, **kw):
    """📦️ A box part between two corners (u, v, w), drawn as a prism along `sweep`."""
    return Part(sid, bone, material, tone, {"t": "box", "lo": lo, "hi": hi, "sweep": sweep}, **kw)


def prism(sid, bone, material, tone, sweep, profile, a0, a1, **kw):
    """🔺️ A prism part."""
    return Part(sid, bone, material, tone, {"t": "prism", "sweep": sweep, "profile": profile, "a0": a0, "a1": a1}, **kw)


def slope(s0, s1, t):
    """🪜️ A board on the outer face of the back legs: (y, z) corners from slope distance s0 to s1, thickness t outwards."""
    q = lambda s, n: (BEAR_TOP + s * C + n * S, LEG_A - s * S + n * C)
    return [q(s0, 0), q(s1, 0), q(s1, t), q(s0, t)]


def rest_parts(scale):
    """🪵️ The timber A-rest and the two bearers."""
    wood, parts = "softwood-rest", []
    inner = LEG_A - 0.06 / C
    crotch = BEAR_TOP + inner / math.tan(TH)
    rep = (2, (FRAME_X[1] - FRAME_X[0], 0, 0))
    x0, x1 = FRAME_X[0] - 0.04, FRAME_X[0] + 0.04
    if scale == 500:
        parts.append(prism("trestle", "rest", wood, 0.6, "u", [(BEAR_TOP, -LEG_A), (APEX, 0.0), (BEAR_TOP, LEG_A)], x0, x1, repeat=rep, z=1.0))
        parts.append(prism("back-rail", "rest", wood, 0.66, "u", slope(0.0, 0.10, 0.075), x0, FRAME_X[1] + 0.04, z=1.2))
    else:
        parts.append(prism("leg-near", "rest", wood, 0.6, "u", [(BEAR_TOP, -LEG_A), (APEX, 0.0), (crotch, 0.0), (BEAR_TOP, -inner)], x0, x1, repeat=rep, z=1.0))
        parts.append(prism("leg-far", "rest", wood, 0.58, "u", [(BEAR_TOP, LEG_A), (BEAR_TOP, inner), (crotch, 0.0), (APEX, 0.0)], x0, x1, repeat=rep, z=1.0))
        t = 0.024 if scale in (50, 100) else 0.03
        parts.append(prism("back-rail-upper", "rest", wood, 0.66, "u", slope(0.80, 0.90, t), 0.30, 2.10, z=1.2))
        parts.append(prism("back-rail-lower", "rest", wood, 0.66, "u", slope(0.0, 0.10, t), 0.30, 2.10, z=1.2))
        if scale in (50, 100):
            zt = lambda y: LEG_A - (y - BEAR_TOP) * math.tan(TH)
            tie = [(0.45, -zt(0.45)), (0.55, -zt(0.55)), (0.55, zt(0.55)), (0.45, zt(0.45))]
            parts.append(prism("tie-a", "rest", wood, 0.68, "u", tie, x0 - 0.024, x0, z=1.1))
            parts.append(prism("tie-b", "rest", wood, 0.68, "u", tie, FRAME_X[1] + 0.04, FRAME_X[1] + 0.064, z=1.1))
    for n in ("a", "b"):
        parts.append(box(f"bearer-{n}", f"bearer-{n}", "softwood-bearer", 0.52, (-0.05, 0.0, -0.45), (0.05, BEAR_TOP, 0.45), "u", z=2.0))
    return parts


def scroll_parts(scale):
    """🐚️ The twenty C-scrolls of flat iron 16 x 8 mm, two back to back in every bay."""
    turns, step = {50: (1.25, 15), 100: (0.75, 22.5), 200: (0.5, 30)}[scale]
    line = scroll_line(turns, step)
    parts = []
    for side, sg in (("r", 1), ("l", -1)) if scale == 200 else ():
        for k in range(BAYS):
            prof = ccw([(BAY_C[k] + sg * s, VC + t) for s, t in strip(line, SCR_T / 2)])
            parts.append(prism(f"scroll-{side}-{k + 1:02d}", "infill", "wrought-iron-painted", 0.3, "w", prof, -SCR_D / 2, SCR_D / 2, views="EP", pen=0.13, z=4.0, slender=True))
    for side, sg in (("r", 1), ("l", -1)) if scale != 200 else ():
        prof = ccw([(BAY_C[0] + sg * s, VC + t) for s, t in strip(line, SCR_T / 2)])
        parts.append(prism(f"scroll-{side}", "infill", "wrought-iron-painted", 0.3, "w", prof, -SCR_D / 2, SCR_D / 2, views="EP", pen={50: 0.13, 100: 0.18, 200: 0.13}[scale], z=4.0,
                           thin={"E": 0.1, "P": 0.1}, repeat=(BAYS, (PITCH, 0, 0))))
    return parts, line_length(line)


def panel_parts(scale):
    """⚒️ The railing panel: handrail, rails, stiles, ring frieze, balusters, scrolls, collars, rivets and the cut lug stubs."""
    iron, cut, hand = "wrought-iron-painted", "wrought-iron-cut", "handrail-iron"
    parts = []
    if scale == 500:
        parts.append(box("top-band", "frieze", hand, 0.36, (STILE[0], FRZ[0], -0.05), (L - STILE[0], H, 0.025), "u", z=5.0, envelope=True))
        parts.append(box("bottom-rail", "panel", iron, 0.3, (0.0, BOT[0], -0.02), (L, BOT[1], 0.02), "u", z=5.0, slender=True))
        parts.append(box("stile", "infill", iron, 0.28, (STILE[0], BOT[1], -0.01), (STILE[1], FRZ[0], 0.01), "w", z=4.5, repeat=(2, (L - STILE[0] - STILE[1], 0, 0)), slender=True, envelope=True))
        pitch = (FIELD[1] - FIELD[0]) / 7
        parts.append(box("baluster", "infill", iron, 0.3, (FIELD[0] + pitch - BAL / 2, BOT[1], -BAL / 2), (FIELD[0] + pitch + BAL / 2, FRZ[0], BAL / 2), "w", views="EP", z=4.0, repeat=(6, (pitch, 0, 0)), slender=True, envelope=True))
        return parts
    if scale == 50:
        parts.append(prism("handrail", "frieze", hand, 0.4, "u", HR50, STILE[0], L - STILE[0], z=5.0))
        parts.append(box("top-rail", "frieze", iron, 0.3, (0.012, TOP[0], -0.02), (L - 0.012, TOP[1], 0.02), "u", z=4.8, slender=True))
        parts.append(box("bottom-rail", "panel", iron, 0.3, (0.012, BOT[0], -0.02), (L - 0.012, BOT[1], 0.02), "u", z=4.8, slender=True))
        lug_t = [(0.0, TOP[0]), (0.012, TOP[0]), (0.012, TOP[1]), (0.004, TOP[1])]
        lug_b = [(0.0, BOT[0]), (0.012, BOT[0]), (0.012, BOT[1]), (0.005, BOT[1])]
        for name, prof in (("top", lug_t), ("bottom", lug_b)):
            parts.append(prism(f"lug-{name}-l", "panel", cut, 0.2, "w", prof, -0.02, 0.02, z=4.9))
            parts.append(prism(f"lug-{name}-r", "panel", cut, 0.2, "w", ccw([(L - u, v) for u, v in prof]), -0.02, 0.02, z=4.9))
        parts.append(Part("lead-remnant-l", "panel", cut, 0.24, {"t": "ell", "c": (0.016, 0.009, 0.0), "r": (0.008, 0.008, 0.024)}, role="detail", z=5.2))
        parts.append(Part("lead-remnant-r", "panel", cut, 0.24, {"t": "ell", "c": (L - 0.016, 0.009, 0.0), "r": (0.008, 0.008, 0.024)}, role="detail", z=5.2))
    else:
        if scale == 100:
            parts.append(prism("handrail", "frieze", hand, 0.4, "u", HR100, STILE[0], L - STILE[0], z=5.0, slender=True))
        else:
            parts.append(box("handrail", "frieze", hand, 0.4, (STILE[0], 0.970, -0.025), (L - STILE[0], H, 0.025), "u", z=5.0, slender=True))
        parts.append(box("bottom-rail", "panel", iron, 0.3, (0.0, BOT[0], -0.02), (L, BOT[1], 0.02), "u", z=4.8, slender=True))
        f = FEATURE[scale]
        parts.append(box("lug-top", "panel", cut, 0.2, (0.0, TOP[1] - f, -0.02), (STILE[0], TOP[1], 0.02), "w", views="EP" if scale == 200 else "EFP", z=4.9, repeat=(2, (L - STILE[0], 0, 0))))
        parts.append(box("lug-bottom", "panel", cut, 0.2, (0.0, BOT[0], -0.02), (STILE[0], BOT[0] + f, 0.02), "w", views="EP" if scale == 200 else "EFP", z=4.9, repeat=(2, (L - STILE[0], 0, 0))))
    parts.append(box("frieze-rail", "frieze", iron, 0.3, (FIELD[0], FRZ[0], -0.02), (FIELD[1], FRZ[1], 0.02), "u", views="EF" if scale == 200 else "EFP", z=4.8, slender=True))
    top = TOP[0] if scale != 200 else 0.970
    parts.append(box("stile", "infill", iron, 0.28, (STILE[0], BOT[1], -0.01), (STILE[1], top, 0.01), "w", z=4.5, repeat=(2, (L - STILE[0] - STILE[1], 0, 0)), slender=True))
    parts.append(box("baluster", "infill", iron, 0.3, (BAL_U[0] - BAL / 2, BOT[1], -BAL / 2), (BAL_U[0] + BAL / 2, FRZ[0], BAL / 2), "w", views="EP", pen={50: 0.18, 100: 0.18, 200: 0.13}[scale], z=4.0, repeat=(9, (PITCH, 0, 0)), slender=True))
    n = {50: 32, 100: 16, 200: 12}[scale]
    for k in range(RING_N):
        ring = {"t": "ring", "c": (FIELD[0] + RING_R * (2 * k + 1), RING_V), "R": RING_R, "r": RING_R - RING_BAR, "n": n, "w0": -0.005, "w1": 0.005}
        parts.append(Part(f"ring-{k + 1:02d}", "frieze", iron, 0.3, ring, views="E", pen={50: 0.13, 100: 0.18, 200: 0.13}[scale], z=4.2, **({"slender": True} if scale == 200 else {})))
    scrolls, _ = scroll_parts(scale)
    parts += scrolls
    if scale in (50, 100):
        parts.append(box("collar-centre", "infill", iron, 0.22, (BAY_C[0] - 0.013, VC - 0.01, -0.013), (BAY_C[0] + 0.013, VC + 0.01, 0.013), "w", z=4.4, repeat=(BAYS, (PITCH, 0, 0))))
        for name, v in (("upper", VC + SCR_TE), ("lower", VC - SCR_TE)):
            parts.append(box(f"collar-{name}", "infill", iron, 0.22, (BAL_U[0] - 0.02, v - 0.01, -0.013), (BAL_U[0] + 0.02, v + 0.01, 0.013), "w", z=4.4, repeat=(9, (PITCH, 0, 0))))
    if scale == 50:
        ri = RING_R - RING_BAR
        for name, c, r in (("top", (FIELD[0] + RING_R, RING_V + ri, 0.0), (0.008, 0.005, 0.008)), ("bottom", (FIELD[0] + RING_R, RING_V - ri, 0.0), (0.008, 0.005, 0.008)),
                           ("left", (FIELD[0] + RING_R - ri, RING_V, 0.0), (0.005, 0.008, 0.008)), ("right", (FIELD[0] + RING_R + ri, RING_V, 0.0), (0.005, 0.008, 0.008))):
            parts.append(Part(f"ring-rivet-{name}", "frieze", iron, 0.2, {"t": "ell", "c": c, "r": r}, role="detail", views="E", z=4.6, repeat=(RING_N, (2 * RING_R, 0, 0))))
        for name, u in (("l", FIELD[0] + SCR_T), ("r", FIELD[1] - SCR_T)):
            parts.append(Part(f"stile-rivet-{name}", "infill", iron, 0.2, {"t": "ell", "c": (u, VC - SCR_TE, 0.0), "r": (0.005, 0.008, 0.008)}, role="detail", views="E", z=4.6, repeat=(2, (0, 2 * SCR_TE, 0))))
    return parts


def body(scale):
    """🧩️ Every part of one scale."""
    return rest_parts(scale) + panel_parts(scale)


def stroke(sid, bone, role, z, tone, pts, region, pen=None):
    """➖️ An open stroke."""
    s = {"id": sid, "bone": bone, "role": role, "z": z, "filled": False, "tone": tone, "region": region, "kind": "poly", "points": [[r5(a), r5(b)] for a, b in pts], "closed": False}
    if pen is not None:
        s["penMm"] = pen
    return s


def drawings(scale, parts):
    """🖋️ The three views of one scale from the same numbers as the solids, with the hand-drawn strokes of the scale."""
    views = {v: [s for p in parts for s in p.shapes(v, scale)] for v in "EFP"}
    if scale != 500:
        band = box("frieze-band", "frieze", "wrought-iron-painted", 0.3, (FIELD[0], FRZ[0] if scale == 200 else FRZ[1], -0.005), (FIELD[1], TOP[0], 0.005), "w", z=4.2, thin={"P": 0.034})
        views["P"] += band.shapes("P", scale)
    if scale == 500:
        for s in views["E"] + views["F"] + views["P"]:
            if s["id"] == "top-band":
                del s["region"]
                s["regions"] = ["handrail-worn", "ironwork-paint"]
    wood = lambda v, sid, bone, pts, region="rest-timber": views[v].append(stroke(sid, bone, "detail" if scale != 50 else "texture", 2.6, 0.4, pts, region))
    if scale in (50, 100, 200):
        q = lambda y, d: (-LEG_A + (y - BEAR_TOP) * math.tan(TH) + d / C, y)
        views["F"].append(stroke("leg-near-grain", "rest", "detail", 1.6, 0.4, [q(0.14, 0.03), q(0.80, 0.03)], "rest-timber"))
        views["F"].append(stroke("leg-far-grain", "rest", "detail", 1.6, 0.4, [(-q(0.14, 0.03)[0], 0.14), (-q(0.80, 0.03)[0], 0.80)], "rest-timber"))
        for n, bx in zip(("a", "b"), FRAME_X):
            wood("P", f"bearer-{n}-grain", f"bearer-{n}", [(bx, 0.26), (bx, 0.43)], "bearer-timber")
    if scale in (50, 100):
        views["F"].append(stroke("apex-mitre", "rest", "detail", 1.6, 0.3, [(0.0, BEAR_TOP + (LEG_A - 0.06 / C) / math.tan(TH)), (0.0, APEX)], "rest-timber"))
        for n, bx in zip(("a", "b"), FRAME_X):
            wood("F", f"bearer-{n}-grain-1", f"bearer-{n}", [(-0.41, 0.035), (-0.05, 0.04), (0.38, 0.033)], "bearer-timber")
            wood("F", f"bearer-{n}-grain-2", f"bearer-{n}", [(-0.36, 0.07), (0.10, 0.066), (0.42, 0.071)], "bearer-timber")
            wood("P", f"bearer-{n}-grain-2", f"bearer-{n}", [(bx + 0.02, -0.43), (bx + 0.022, -0.27)], "bearer-timber")
        wood("P", "back-rail-upper-grain", "rest", [(0.34, 0.06), (1.10, 0.063), (2.06, 0.058)])
        wood("P", "back-rail-lower-grain", "rest", [(0.34, 0.185), (1.30, 0.188), (2.06, 0.184)])
        wear = prism("handrail-wear", "frieze", "handrail-iron", 0.7, "u", [(0.9995, -0.007), (1.0, -0.007), (1.0, 0.007), (0.9995, 0.007)], 0.55, 1.85, role="detail", views="P", z=5.6, thin={"P": 0.0})
        for s in wear.shapes("P", scale):
            s.update({"filled": False, "penMm": 0.13})
            views["P"].append(s)
        views["E"].append(stroke("handrail-wear", "frieze", "detail", 5.6, 0.7, [(0.55, 0.9965), (1.85, 0.9965)], "handrail-worn"))
        views["E"].append(stroke("handrail-moulding", "frieze", "detail", 5.5, 0.2, [(STILE[0], 0.989), (L - STILE[0], 0.989)], "handrail-worn"))
    if scale == 50:
        for i, x in enumerate(FRAME_X):
            views["E"].append(stroke(f"leg-grain-{i + 1}-a", "rest", "texture", 1.5, 0.4, [(x - 0.015, 0.14), (x - 0.012, 0.52), (x - 0.016, 1.08)], "rest-timber"))
            views["E"].append(stroke(f"leg-grain-{i + 1}-b", "rest", "texture", 1.5, 0.4, [(x + 0.012, 0.12), (x + 0.016, 0.60), (x + 0.013, 1.10)], "rest-timber"))
        for n in ("a", "b"):
            views["E"].append(stroke(f"bearer-{n}-ring-1", f"bearer-{n}", "texture", 2.5, 0.36, [(-0.03, 0.02), (-0.012, 0.05), (0.012, 0.05), (0.03, 0.02)], "bearer-timber"))
            views["E"].append(stroke(f"bearer-{n}-ring-2", f"bearer-{n}", "texture", 2.5, 0.36, [(-0.018, 0.015), (-0.006, 0.032), (0.006, 0.032), (0.018, 0.015)], "bearer-timber"))
        for k, u in enumerate(BAL_U):
            views["E"].append(stroke(f"rust-run-{k + 1}", "infill", "texture", 5.6, 0.5, [(u - 0.003, VC + SCR_TE - 0.012), (u - 0.004, VC + SCR_TE - 0.05)] if k % 2 else [(u + 0.003, VC - SCR_TE - 0.012), (u + 0.002, VC - SCR_TE - 0.04)], "ironwork-paint"))
        for i, (u, v) in enumerate(((0.034, 0.21), (0.046, 0.47), (0.036, 0.73), (2.354, 0.30), (2.366, 0.58), (2.356, 0.86))):
            views["E"].append(stroke(f"paint-flake-{i + 1}", "infill", "texture", 5.6, 0.55, [(u - 0.003, v), (u + 0.003, v + 0.012), (u - 0.002, v + 0.026)], "ironwork-paint"))
    return views["E"], views["F"], views["P"]


def thermal_list(scale, parts):
    """🌡️ The thermal model made spatial: every body solid in its region."""
    out = [{"id": f"th-{p.id}", "of": p.id, "region": REGION[p.material] if p.id != "top-band" else "ironwork-paint"} for p in parts if not (scale == 500 and p.id == "baluster")]
    if scale == 500:
        out.append({"id": "th-handrail", "kind": "box", "bone": "frieze", "material": "handrail-iron", "role": "body", "tone": 0.4, "size": [r5(L - 2 * STILE[0]), 0.02, 0.05], "transform": {"translation": [L / 2, 0.99, 0.0]}, "slender": True, "region": "handrail-worn"})
        out.append({"id": "th-baluster", "kind": "box", "bone": "infill", "material": "wrought-iron-painted", "role": "body", "tone": 0.3, "size": [BAL, r5(FRZ[0] - BOT[1]), BAL], "transform": {"translation": [r5(BAL_U[0]), r5(VC), 0.0]}, "repeat": {"count": 9, "translation": [r5(PITCH), 0, 0]}, "slender": True, "region": "ironwork-paint"})
        for name, v0, v1, u0 in (("top-rail", TOP[0], TOP[1], STILE[0]), ("frieze-rail", FRZ[0], FRZ[1], FIELD[0])):
            out.append({"id": f"th-{name}", "kind": "box", "bone": "frieze", "material": "wrought-iron-painted", "role": "body", "tone": 0.3, "size": [r5(L - 2 * u0), r5(v1 - v0), 0.04], "transform": {"translation": [L / 2, r5((v0 + v1) / 2), 0.0]}, "slender": True, "region": "ironwork-paint"})
    return out


def structure_list(scale, parts):
    """🏗️ The load path: the bars of the panel, the tilt edge as its joint, the rest and the bearers."""
    out = []
    for p in parts:
        if p.bone in ("rest", "bearer-a", "bearer-b"):
            out.append({"id": f"st-{p.id}", "of": p.id, "member": p.bone, "part": "member"})
        elif p.id in ("handrail", "top-rail", "frieze-rail", "bottom-rail", "stile", "baluster") and "envelope" not in p.flags:
            out.append({"id": f"st-{p.id}", "of": p.id, "member": "top-chord" if p.id == "handrail" else "panel", "part": "member"})
        elif p.id in ("collar-upper", "collar-lower"):
            out.append({"id": f"st-{p.id}", "of": p.id, "member": "panel", "part": "joint"})
    iron = {"bone": "panel", "material": "wrought-iron-painted", "role": "body", "tone": 0.3, "member": "panel"}
    edge = {50: 0.012, 100: 0.03, 200: 0.05, 500: 0.075}[scale]
    if scale == 500:
        out.append({"id": "st-handrail", "kind": "box", **{**iron, "member": "top-chord"}, "size": [r5(L - 2 * STILE[0]), 0.028, 0.05], "transform": {"translation": [L / 2, 0.986, 0.0]}, "slender": True, "part": "member"})
        out.append({"id": "st-frieze-rail", "kind": "box", **iron, "size": [r5(FIELD[1] - FIELD[0]), 0.008, 0.04], "transform": {"translation": [L / 2, 0.853, 0.0]}, "slender": True, "part": "member"})
        out.append({"id": "st-stile", "kind": "box", **iron, "size": [0.02, r5(TOP[0] - BOT[1]), 0.02], "transform": {"translation": [0.04, r5((TOP[0] + BOT[1]) / 2), 0.0]}, "repeat": {"count": 2, "translation": [r5(L - 0.08), 0, 0]}, "slender": True, "part": "member"})
    out.append({"id": "st-tilt-edge", "kind": "capsule", **iron, "p0": [edge, 0.005, 0.015], "p1": [L - edge, 0.005, 0.015], "r0": 0.005, "r1": 0.005, "slender": True, "part": "joint"})
    return out


def masses():
    """⚖️ Mass, centre and thermal areas of the ironwork from the 1:50 solids."""
    kg, mu, mv, areas = 0.0, 0.0, 0.0, {}
    rows = []
    for p in body(50):
        vol, area, cen = p.measures()
        areas[REGION[p.material]] = areas.get(REGION[p.material], 0.0) + area
        if p.bone in ("panel", "frieze", "infill"):
            m = vol * IRON
            kg, mu, mv = kg + m, mu + m * cen[0], mv + m * cen[1]
            rows.append((p.id, p.count(), round(m, 3)))
    return kg, (mu / kg, mv / kg), areas, rows


def section():
    """📏️ The girder section of the panel in its own plane: handrail with top rail, frieze rail and bottom rail as chords."""
    chords = [(abs(area2(HR50)), 0.990), (0.04 * 0.008, 0.976), (0.04 * 0.008, 0.853), (0.04 * 0.010, 0.005)]
    a = sum(c[0] for c in chords)
    yc = sum(c[0] * c[1] for c in chords) / a
    i = sum(c[0] * (c[1] - yc) ** 2 for c in chords)
    return a, i, max(H - yc, yc), yc


REFERENCES = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, actions on structures, general actions, section 6.4 and Table 6.12: horizontal line load on parapets and partition walls acting as barriers, category A (residential) 0.2 to 1.0 kN/m, recommended 0.5 kN/m, applied at the height of the handrail but not above 1.20 m; DIN EN 1991-1-1/NA:2010 Table 6.12DE: 0.5 kN/m for categories A, B1, H."),
    ("mbo-38", "Musterbauordnung (MBO), version of November 2002, last amended 2022, section 38 Umwehrungen: guards of accessible areas are at least 0.90 m high up to a fall height of 12 m, 1.10 m above that."),
    ("din-18065", "DIN 18065:2020-08 Gebäudetreppen, Begriffe, Messregeln, Hauptmaße: guard height at least 90 cm up to 12 m fall height; openings of guards in buildings where small children are expected at most 12 cm in one direction."),
    ("bussell-sci-p138", "Bussell, M.: Appraisal of Existing Iron and Steel Structures. SCI Publication P138, The Steel Construction Institute, Ascot 1997: wrought iron, density about 7700 kg/m3, modulus of elasticity 155 to 220 GPa (typically about 195 GPa), yield strength about 180 to 260 MPa, permissible working stress of the period about 75 to 100 MPa."),
    ("incropera", "Bergman, T. L., Lavine, A. S., Incropera, F. P., DeWitt, D. P.: Fundamentals of Heat and Mass Transfer, 7th ed., Wiley, Hoboken 2011, Table A.1: iron and plain carbon steels at 300 K, 7850 to 7870 kg/m3, 434 to 447 J/kgK, 60 to 80 W/mK; wrought iron with its slag inclusions is taken at 58 W/mK and 460 J/kgK (authored estimate)."),
    ("ashrae-fundamentals", "ASHRAE Handbook Fundamentals (2021), chapter 4, radiation properties of surfaces: black oil paint emissivity about 0.92 to 0.96, solar absorptance about 0.9; oxidised and rusted iron 0.6 to 0.85; weathered wood about 0.9 and 0.6 to 0.7 (typical rounded values)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values: softwood timber 450 to 500 kg/m3, 0.13 W/mK, 1600 J/kgK."),
    ("en-iso-13786", "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth; about half of the 24 h depth is taken as the effective storage depth of an exposed timber face."),
    ("en-338", "EN 338:2016 Structural timber, strength classes: C24, mean density 420 kg/m3, E0,mean 11 GPa, bending strength 24 MPa; air-dry yard timber taken at 450 kg/m3."),
    ("merchant-bar-1900", "Merchant-bar lists of German rolling mills of about 1890 to 1910 (flat iron, square iron and handrail iron, 'Handleisteneisen'), as reproduced in trade handbooks of the period such as Krauth, T., Meyer, F. S.: Das Schlosserbuch, 2nd ed., E. A. Seemann, Leipzig 1897: flat iron 40 x 8 and 40 x 10 mm, square iron 14 and 20 mm, scroll iron 16 x 8 mm, handrail iron about 50 x 20 mm; the sizes of this panel are chosen from these typical series (authored estimate)."),
    ("baua-lmm", "Bundesanstalt für Arbeitsschutz und Arbeitsmedizin: Leitmerkmalmethode zur Beurteilung und Gestaltung von Belastungen beim manuellen Heben, Halten und Tragen von Lasten (LMM-HHT), Dortmund 2019: loads of 30 to 40 kg per person are in the highest load-weight class for men and are carried only occasionally and over short distances."),
    ("din-iso-128", "ISO 128-2:2020 Technical product documentation, general principles of representation, basic conventions for lines: line widths 0.13, 0.18, 0.25, 0.35 mm."),
]


def document(kg, com, areas, rows):
    """🏺️ The whole asset document."""
    r = lambda x: round(x, 4)
    mass = round(kg, 2)
    hand_kg = round(abs(area2(HR50)) * (L - 2 * STILE[0]) * IRON, 2)
    sec_a, sec_i, sec_c, sec_y = section()
    lat_i = 0.85 * 0.02 * 0.05 ** 3 / 12 + 0.008 * 0.04 ** 3 / 12
    lat_a = abs(area2(HR50)) + 0.04 * 0.008
    span = L - 2 * STILE[0]
    moment = 500 * span ** 2 / 8
    sigma = moment * 0.025 / lat_i / 1e6
    sag = 5 * 500 * span ** 4 / (384 * 195e9 * lat_i) * 1000
    AREA = {"ironwork-paint": 5.35, "handrail-worn": 0.32, "rest-timber": 1.72, "bearer-timber": 0.76}
    AREA.update({k: v for k, v in MEASURED_AREAS.items()})

    materials = [
        {"id": "wrought-iron-painted", "title": T("Puddled wrought iron of about 1895, several layers of weathered black oil paint, rust at the joints", "Schweißeisen um 1895, mehrere Schichten verwitterter schwarzer Ölfarbe, Rost an den Verbindungen"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": 7700, "conductivityWmK": 58, "specificHeatJKgK": 460, "elasticModulusPa": 195000000000, "strengthPa": 200000000, "source": "literature", "reference": "bussell-sci-p138"},
        {"id": "handrail-iron", "title": T("Wrought-iron handrail, paint worn through to bright metal by hands along the crown", "Schmiedeeiserner Handlauf, Farbe auf dem Scheitel von Händen bis aufs blanke Metall abgegriffen"), "emissivity": 0.75, "solarAbsorptivity": 0.8, "densityKgM3": 7700, "conductivityWmK": 58, "specificHeatJKgK": 460, "elasticModulusPa": 195000000000, "strengthPa": 200000000, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
        {"id": "wrought-iron-cut", "title": T("Cut-off wall lugs: bare rusted cut faces with remains of the lead they were set in", "Abgetrennte Maueranker: blanke, angerostete Schnittflächen mit Resten des Bleivergusses"), "emissivity": 0.8, "solarAbsorptivity": 0.8, "densityKgM3": 7700, "conductivityWmK": 58, "specificHeatJKgK": 460, "elasticModulusPa": 195000000000, "strengthPa": 200000000, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
        {"id": "softwood-rest", "title": T("Weathered spruce of the A-rest, squared timber 60 x 80 mm and boards 24 x 100 mm", "Verwitterte Fichte des Anlehnbocks, Kantholz 60 x 80 mm und Bretter 24 x 100 mm"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
        {"id": "softwood-bearer", "title": T("Weathered squared spruce timber 100 x 100 mm of the bearers", "Verwittertes Fichtenkantholz 100 x 100 mm der Unterleghölzer"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
    ]

    fixed = {"type": "fixed"}
    bones = [
        {"id": "rest", "parent": None, "title": T("Timber A-rest of the component exchange (yard equipment, stays on the ground, not counted in the component mass)", "Hölzerner Anlehnbock der Bauteilbörse (Hofausrüstung, bleibt am Boden, nicht in der Bauteilmasse gezählt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "joint": fixed},
        {"id": "bearer-a", "parent": "rest", "title": T("Left bearer, squared timber 100 x 100 x 900 mm (stays on the ground)", "Linkes Unterlegholz, Kantholz 100 x 100 x 900 mm (bleibt am Boden)"), "x": FRAME_X[0], "y": 0, "angleDeg": 0, "lengthM": 0.1, "joint": fixed},
        {"id": "bearer-b", "parent": "rest", "title": T("Right bearer, squared timber 100 x 100 x 900 mm (stays on the ground)", "Rechtes Unterlegholz, Kantholz 100 x 100 x 900 mm (bleibt am Boden)"), "x": FRAME_X[1], "y": 0, "angleDeg": 0, "lengthM": 0.1, "joint": fixed},
        {"id": "travel", "parent": "rest", "title": T("Carrying path along the yard (massless, moves the panel to its new place)", "Tragweg über den Hof (masselos, bringt das Feld an seinen neuen Platz)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3.2}},
        {"id": "hoist", "parent": "travel", "title": T("Lifting height of the carriers (massless)", "Hubhöhe der Träger (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.6}},
        {"id": "pivot", "parent": "hoist", "title": T("Tilt edge: the lower edge of the bottom rail on the side of the rest", "Kippkante: die Unterkante des Untergurts auf der Seite des Bocks"), "x": 0, "y": BEAR_TOP, "z": r5(ZC), "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -12, "twistMaxDeg": 0}},
        {"id": "panel", "parent": "pivot", "title": T("Railing panel 2.40 x 1.00 m (bone in its middle plane along the bottom rail)", "Geländerfeld 2,40 x 1,00 m (Knochen in seiner Mittelebene entlang des Untergurts)"), "x": 0, "y": 0, "z": -0.02, "angleDeg": 0, "lengthM": L, "joint": fixed,
         "mass": {"kg": mass, "comX": r(com[0]), "comY": r(com[1]), "distribution": "uniform", "source": "authored-estimate", "reference": "bussell-sci-p138"},
         "section": {"areaM2": round(sec_a, 6), "secondMomentM4": round(sec_i, 7), "extremeFibreM": r(sec_c), "material": "wrought-iron-painted", "title": T("Chords of the panel in its own plane: handrail 50 x 20 with top rail 40 x 8, frieze rail 40 x 8 and bottom rail 40 x 10 mm", "Gurte des Feldes in seiner Ebene: Handlauf 50 x 20 mit Obergurt 40 x 8, Friesgurt 40 x 8 und Untergurt 40 x 10 mm")}},
        {"id": "frieze", "parent": "panel", "title": T("Top band: handrail, top rail, frieze rail and the frieze of twenty rings", "Kopfband: Handlauf, Obergurt, Friesgurt und der Fries aus zwanzig Ringen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": fixed},
        {"id": "infill", "parent": "panel", "title": T("Infill: end stiles, nine balusters, twenty C-scrolls and their collars", "Füllung: Endstäbe, neun Stäbe, zwanzig C-Schnörkel und ihre Bunde"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": fixed},
        {"id": "top-chord", "parent": "panel", "title": T("Axis of the handrail, the chord that carries the horizontal rail load between the posts", "Achse des Handlaufs, des Gurts, der die waagerechte Holmlast zwischen den Pfosten trägt"), "x": 0, "y": 0.986, "angleDeg": 0, "lengthM": L, "joint": fixed,
         "section": {"areaM2": round(lat_a, 6), "secondMomentM4": float(f"{lat_i:.4g}"), "extremeFibreM": 0.025, "material": "handrail-iron", "title": T("Handrail iron 50 x 20 riveted on the top rail 40 x 8 mm, bending sideways", "Handleisteneisen 50 x 20, auf den Obergurt 40 x 8 mm genietet, Biegung zur Seite")}},
    ]
    rig = {"kind": "structural", "root": "rest", "bones": bones}

    anchors = []
    for n, x in zip(("a", "b"), FRAME_X):
        side = ("left", "linken") if n == "a" else ("right", "rechten")
        anchors.append({"id": f"foot-{n}", "bone": "panel", "x": x, "y": 0, "z": 0.02, "kind": "contact", "title": T(f"Bottom rail on the {side[0]} bearer", f"Untergurt auf dem {side[1]} Unterlegholz"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.1, "footprintWidthM": 0.04, "frictionCoefficient": 0.5})
        anchors.append({"id": f"lean-{n}", "bone": "panel", "x": x, "y": 0.9865, "z": 0.025, "kind": "contact", "title": T(f"Handrail leaning on the {side[0]} leg of the rest", f"Handlauf am {side[1]} Schenkel des Bocks angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": -78, "footprintLengthM": 0.08, "footprintWidthM": 0.005, "frictionCoefficient": 0.4})
    anchors += [
        {"id": "grip-left", "bone": "panel", "x": 0.04, "y": 0.80, "z": 0, "kind": "support", "title": T("Hands of the left carrier on the end stile", "Hände des linken Trägers am Endstab"), "support": "pin"},
        {"id": "grip-right", "bone": "panel", "x": L - 0.04, "y": 0.80, "z": 0, "kind": "support", "title": T("Hands of the right carrier on the end stile", "Hände des rechten Trägers am Endstab"), "support": "pin"},
    ]
    for name, x, y, en, de in (("top-left", 0.03, 0.90, "Upper bolt to the left post", "Obere Schraube am linken Pfosten"), ("bottom-left", 0.03, 0.10, "Lower bolt to the left post", "Untere Schraube am linken Pfosten"),
                               ("top-right", L - 0.03, 0.90, "Upper bolt to the right post", "Obere Schraube am rechten Pfosten"), ("bottom-right", L - 0.03, 0.10, "Lower bolt to the right post", "Untere Schraube am rechten Pfosten")):
        anchors.append({"id": f"post-fix-{name}", "bone": "panel", "x": x, "y": y, "z": 0, "kind": "support", "title": T(en, de), "support": "pin"})
    stored_c = ["foot-a", "foot-b", "lean-a", "lean-b"]
    fixes = [a["id"] for a in anchors if a["id"].startswith("post-fix")]

    def bind(iron, hand, rest, bearer):
        return {"regions": {"ironwork-paint": {"exposedFraction": 1, "sunlitFraction": iron}, "handrail-worn": {"exposedFraction": 1, "sunlitFraction": hand},
                            "rest-timber": {"exposedFraction": 1, "sunlitFraction": rest}, "bearer-timber": {"exposedFraction": 0.75, "sunlitFraction": bearer, "contact": {"fraction": 0.25, "tempC": 12}}}, "emitters": {}}

    line_load = {"id": "handrail-line", "kind": "imposed", "title": T("Horizontal rail load 0.5 kN/m on the handrail, outwards", "Waagerechte Holmlast 0,5 kN/m am Handlauf, nach außen"), "bone": "top-chord", "x": L / 2, "y": 0, "fxN": 0, "fyN": 0,
                 "distributed": {"bone": "top-chord", "fromM": STILE[0], "toM": L - STILE[0], "wxNPerM": 0, "wyNPerM": 0, "wzNPerM": -500}, "source": "literature", "reference": "en-1991-1-1"}
    placed = {"travel": {"dx": 3.0}}
    poses = [
        {"id": "stored", "title": T("Stored leaning on the A-rest", "Am Anlehnbock gelagert"), "description": T("The panel stands with its bottom rail on two squared-timber bearers and leans 12 degrees out of plumb with its handrail against the two near legs of a timber A-rest, the show side to the aisle.", "Das Feld steht mit dem Untergurt auf zwei Kanthölzern und lehnt 12 Grad aus dem Lot mit dem Handlauf an den beiden vorderen Schenkeln eines hölzernen Anlehnbocks, die Schauseite zum Gang."), "bones": {"pivot": {"twistDeg": -12}}, "ground": "authored", "contacts": stored_c, "thermal": bind(0.35, 0.5, 0.3, 0.2), "loads": []},
        {"id": "upright", "key": True, "title": T("Pulled upright", "Aufgerichtet"), "description": T("Two carriers have taken the end stiles and pulled the panel plumb off the rest; it still stands on the bearers.", "Zwei Träger haben die Endstäbe gefasst und das Feld vom Bock ins Lot gezogen; es steht noch auf den Unterleghölzern."), "bones": {}, "ground": "authored", "contacts": ["foot-a", "foot-b", "grip-left", "grip-right"], "thermal": bind(0.4, 0.5, 0.35, 0.2), "loads": []},
        {"id": "lifted", "title": T("Carried by two", "Zu zweit getragen"), "description": T("Two carriers hold the panel plumb by its end stiles 0.30 m clear of the bearers; rest and bearers stay behind.", "Zwei Träger halten das Feld an den Endstäben lotrecht 0,30 m über den Unterleghölzern; Bock und Unterleghölzer bleiben zurück."), "bones": {"hoist": {"dy": 0.3}}, "ground": "authored", "contacts": ["grip-left", "grip-right"], "thermal": bind(0.4, 0.5, 0.35, 0.25), "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled between two posts", "Zwischen zwei Pfosten wieder eingebaut"), "description": T("Back in its role as a balcony guard: plumb between two new steel posts, bolted to them through its end stiles at top and bottom, the bottom rail 0.10 m above the slab, the handrail 1.10 m above it.", "Zurück in seiner Rolle als Balkonbrüstung: lotrecht zwischen zwei neuen Stahlpfosten, durch die Endstäbe oben und unten mit ihnen verschraubt, der Untergurt 0,10 m über der Platte, der Handlauf 1,10 m darüber."), "bones": dict(placed), "ground": "authored", "contacts": fixes, "thermal": bind(0.5, 0.7, 0.35, 0.25), "loads": []},
        {"id": "reinstalled-rail-load", "title": T("Reinstalled under the rail load", "Wieder eingebaut unter Holmlast"), "description": T("As reinstalled, with the horizontal rail load of 0.5 kN/m of a residential balcony pushing the handrail outwards along its whole length.", "Wie wieder eingebaut, mit der waagerechten Holmlast von 0,5 kN/m eines Wohnungsbalkons, die den Handlauf auf ganzer Länge nach außen drückt."), "bones": dict(placed), "ground": "authored", "contacts": fixes, "thermal": bind(0.5, 0.7, 0.35, 0.25), "loads": [line_load]},
    ]
    clips = [
        {"id": "lift", "title": T("Lifting off the rest", "Vom Bock heben"), "description": T("Two carriers pull the panel upright about the lower edge of its bottom rail and lift it 0.30 m off the bearers; rest and bearers stay where they are.", "Zwei Träger richten das Feld um die Unterkante des Untergurts auf und heben es 0,30 m von den Unterleghölzern; Bock und Unterleghölzer bleiben stehen."),
         "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2.5, "pose": "upright", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": "foot-a", "fromS": 0, "toS": 2.6}, {"anchor": "foot-b", "fromS": 0, "toS": 2.6}, {"anchor": "lean-a", "fromS": 0, "toS": 0.4}, {"anchor": "lean-b", "fromS": 0, "toS": 0.4}, {"anchor": "grip-left", "fromS": 0.4, "toS": 6}, {"anchor": "grip-right", "fromS": 0.4, "toS": 6}],
         "phases": [{"id": "upright", "fromS": 0, "toS": 2.5, "title": T("Pull upright", "Aufrichten")}, {"id": "raise", "fromS": 2.5, "toS": 5, "title": T("Lift", "Anheben")}, {"id": "hold", "fromS": 5, "toS": 6, "title": T("Hold", "Halten")}],
         "events": [{"t": 0.4, "kind": "contact-off", "title": T("Handrail leaves the rest", "Handlauf verlässt den Bock"), "target": "lean-a"}, {"t": 2.6, "kind": "contact-off", "title": T("Bottom rail leaves the bearers", "Untergurt verlässt die Unterleghölzer"), "target": "foot-a"}], "tracks": []},
        {"id": "lean-on-rail", "title": T("Leaning on the handrail", "Anlehnen an den Handlauf"), "description": T("On the reinstalled guard the horizontal rail load grows to its characteristic value of 0.5 kN/m, holds and is released again.", "An der wieder eingebauten Brüstung wächst die waagerechte Holmlast auf ihren charakteristischen Wert von 0,5 kN/m, hält an und wird wieder weggenommen."),
         "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-rail-load", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-rail-load", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in fixes],
         "phases": [{"id": "push", "fromS": 0, "toS": 2.5, "title": T("Load builds up", "Last baut sich auf")}, {"id": "hold", "fromS": 2.5, "toS": 4, "title": T("Full rail load", "Volle Holmlast")}, {"id": "release", "fromS": 4, "toS": 6, "title": T("Release", "Entlasten")}],
         "events": [{"t": 2.5, "kind": "load-on", "title": T("Rail load at its characteristic value", "Holmlast auf charakteristischem Wert")}, {"t": 6, "kind": "load-off", "title": T("Rail load released", "Holmlast weggenommen")}],
         "tracks": [{"target": "load:handrail-line", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 2.5, "v": 1}, {"t": 4, "v": 1}, {"t": 6, "v": 0}]}]},
    ]

    regions = [
        {"id": "ironwork-paint", "title": T("Painted ironwork: rails, stiles, balusters, ring frieze, scrolls, collars and lug stubs", "Gestrichenes Eisenwerk: Gurte, Endstäbe, Stäbe, Ringfries, Schnörkel, Bunde und Ankerstummel"), "kind": "surface", "model": "passive", "material": "wrought-iron-painted", "areaM2": AREA["ironwork-paint"], "characteristicLengthM": 0.016, "geometry": "cylinder", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": round((mass - hand_kg) * 460 / AREA["ironwork-paint"]), "source": "authored-estimate", "reference": "incropera"},
        {"id": "handrail-worn", "title": T("Handrail with its worn crown", "Handlauf mit abgegriffenem Scheitel"), "kind": "surface", "model": "passive", "material": "handrail-iron", "areaM2": AREA["handrail-worn"], "characteristicLengthM": 0.05, "geometry": "horizontal-plate-up", "skyViewFactor": 0.8, "layers": [], "heatCapacityJM2K": round(hand_kg * 460 / AREA["handrail-worn"]), "source": "authored-estimate", "reference": "incropera"},
        {"id": "rest-timber", "title": T("Timber of the A-rest", "Holz des Anlehnbocks"), "kind": "surface", "model": "passive", "material": "softwood-rest", "areaM2": AREA["rest-timber"], "characteristicLengthM": 0.08, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": 21600, "source": "authored-estimate", "reference": "en-iso-13786"},
        {"id": "bearer-timber", "title": T("Squared-timber bearers", "Kanthölzer der Unterlage"), "kind": "surface", "model": "passive", "material": "softwood-bearer", "areaM2": AREA["bearer-timber"], "characteristicLengthM": 0.1, "geometry": "horizontal-plate-up", "skyViewFactor": 0.6, "layers": [], "heatCapacityJM2K": 26000, "source": "authored-estimate", "reference": "en-iso-13786"},
    ]
    thermal = {"environment": {"airTempC": 18, "meanRadiantTempC": 18, "skyTempC": 4, "groundTempC": 16, "relativeHumidity": 0.6, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 650, "diffuseFraction": 0.2, "pressurePa": 101325},
               "operating": [], "regions": regions, "emitters": [], "passengers": [], "assumptions": [
        T("All surfaces are passive. The ironwork carries several layers of old black oil paint (emissivity 0.92, solar absorptance 0.9); the crown of the handrail is worn to bright metal by hands and reads cooler in the sun (0.75 / 0.8); the cut faces of the wall lugs are bare and rusted and are counted with the painted ironwork because they cover about 30 cm2.", "Alle Flächen sind passiv. Das Eisenwerk trägt mehrere Schichten alter schwarzer Ölfarbe (Emissionsgrad 0,92, solare Absorption 0,9); der Scheitel des Handlaufs ist von Händen blank gegriffen und bleibt in der Sonne kühler (0,75 / 0,8); die Schnittflächen der Maueranker sind blank und angerostet und werden mit etwa 30 cm2 zum gestrichenen Eisenwerk gezählt."),
        T("The areal heat capacity of the iron is its mass times 460 J/kgK over its outer area: bars of 8 to 20 mm follow the air and the sun within minutes.", "Die flächenbezogene Wärmekapazität des Eisens ist seine Masse mal 460 J/kgK geteilt durch seine Oberfläche: Stäbe von 8 bis 20 mm folgen Luft und Sonne binnen Minuten."),
        T("The timber stores heat in about 30 to 36 mm of its faces (half the 24 h penetration depth, EN ISO 13786); a quarter of the bearer surface lies on the yard at 12 degrees C.", "Das Holz speichert Wärme in etwa 30 bis 36 mm seiner Oberflächen (halbe 24-h-Eindringtiefe, EN ISO 13786); ein Viertel der Oberfläche der Unterleghölzer liegt auf dem 12 Grad C warmen Platz."),
        T("Reference case: a clear spring afternoon in the yard of the component exchange, 18 degrees C, 650 W/m2 sun, 2 m/s wind; reinstalled on a south-west balcony the sunlit shares are higher.", "Bezugsfall: ein klarer Frühlingsnachmittag auf dem Hof der Bauteilbörse, 18 Grad C, 650 W/m2 Sonne, 2 m/s Wind; wieder eingebaut an einem Südwestbalkon sind die besonnten Anteile höher."),
    ]}
    structure = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("Each pose names its own supports as contacts: stored, the bottom rail on the two bearers (friction 0.5) and the handrail against the two near legs of the rest (unilateral, normal 12 degrees above the horizontal); carried, the two grips on the end stiles as pins; reinstalled, four bolts through the end stiles into the posts as pins.", "Jede Pose nennt ihre eigenen Auflager als Kontakte: gelagert der Untergurt auf den beiden Unterleghölzern (Reibung 0,5) und der Handlauf an den beiden vorderen Schenkeln des Bocks (einseitig, Normale 12 Grad über der Waagerechten); getragen die beiden Griffe an den Endstäben als Gelenke; wieder eingebaut vier Schrauben durch die Endstäbe in die Pfosten als Gelenke."),
        T("The rest and the bearers are yard equipment, not part of the reclaimed component: the archive solves one rigid body per pose, so they carry no segment mass and every pose shows the load path of the panel alone. Their own masses (rest about 13 kg, bearers about 4 kg each) stay on the ground.", "Bock und Unterleghölzer sind Hofausrüstung, nicht Teil des gebrauchten Bauteils: das Archiv löst je Pose einen starren Körper, daher tragen sie keine Segmentmasse, und jede Pose zeigt den Lastpfad des Feldes allein. Ihre eigenen Massen (Bock etwa 13 kg, Unterleghölzer je etwa 4 kg) bleiben am Boden."),
        T(f"Mass {mass} kg from the bar sections times 7700 kg/m3 (wrought iron), centre {com[1]:.3f} m above the bottom edge. Carried by two, each carrier holds about {mass * 9.81 / 2 / 1000:.2f} kN ({mass / 2:.0f} kg): the highest load class of the BAuA key-indicator method, only for the few metres to the trolley.", f"Masse {mass} kg aus den Stabquerschnitten mal 7700 kg/m3 (Schweißeisen), Schwerpunkt {com[1]:.3f} m über der Unterkante. Zu zweit getragen hält jeder Träger etwa {mass * 9.81 / 2 / 1000:.2f} kN ({mass / 2:.0f} kg): die höchste Lastklasse der Leitmerkmalmethode der BAuA, nur für die wenigen Meter bis zum Wagen.".replace(".", ",").replace(",)", ".)") if False else f"Masse {mass} kg aus den Stabquerschnitten mal 7700 kg/m3 (Schweißeisen), Schwerpunkt {com[1]:.3f} m über der Unterkante. Zu zweit getragen hält jeder Träger etwa {mass * 9.81 / 2 / 1000:.2f} kN ({mass / 2:.0f} kg): die höchste Lastklasse der Leitmerkmalmethode der BAuA, nur für die wenigen Meter bis zum Wagen."),
        T(f"Reinstalled, the handrail with its top rail spans {span:.2f} m between the posts and carries the rail load of 0.5 kN/m sideways as a simple beam: M = {moment:.0f} Nm, section modulus {lat_i / 0.025 * 1e6:.2f} cm3 (I = {lat_i * 1e8:.1f} cm4), bending stress {sigma:.0f} MPa against about 100 MPa permissible for wrought iron, deflection {sag:.1f} mm (span/{span * 1000 / sag:.0f}) with E = 195 GPa. The archive draws forces and moments in the plane of the panel, where the chords act as a girder {sec_i * 1e8:.0f} cm4 stiff.", f"Wieder eingebaut spannt der Handlauf mit seinem Obergurt {span:.2f} m zwischen den Pfosten und trägt die Holmlast von 0,5 kN/m seitlich als Einfeldträger: M = {moment:.0f} Nm, Widerstandsmoment {lat_i / 0.025 * 1e6:.2f} cm3 (I = {lat_i * 1e8:.1f} cm4), Biegespannung {sigma:.0f} MPa bei etwa 100 MPa zulässig für Schweißeisen, Durchbiegung {sag:.1f} mm (l/{span * 1000 / sag:.0f}) mit E = 195 GPa. Das Archiv zeichnet Kräfte und Momente in der Ebene des Feldes, in der die Gurte als Träger mit {sec_i * 1e8:.0f} cm4 wirken."),
        T("Reuse check: height 1.00 m with the handrail 1.10 m above the slab meets the 0.90 m of the building codes; the openings beside the scrolls are up to 0.2 m wide, so where small children are expected the panel needs a mesh or glass lining behind it (DIN 18065: 12 cm). The riveted joints and collars are tight; the lugs are cut flush and replaced by bolts through the end stiles.", "Prüfung zur Wiederverwendung: Die Höhe 1,00 m mit dem Handlauf 1,10 m über der Platte erfüllt die 0,90 m der Bauordnungen; die Öffnungen neben den Schnörkeln sind bis 0,2 m breit, wo kleine Kinder zu erwarten sind, braucht das Feld also ein Netz oder eine Glasscheibe dahinter (DIN 18065: 12 cm). Die Nietverbindungen und Bunde sind fest; die Anker sind bündig abgetrennt und werden durch Schrauben durch die Endstäbe ersetzt."),
    ]}

    reps, vols = {}, {}
    bands = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    for s in (50, 100, 200, 500):
        parts = body(s)
        E, F, P = drawings(s, parts)
        reps[str(s)] = {"status": "authored", "denominator": s, "validRange": {"minDenominator": bands[s][0], "maxDenominator": bands[s][1]}, "pens": PENS[s], "hatches": [], "geometry": {"elevation": E, "front": F, "plan": P}, "decisions": REP_DECISIONS[s]}
        vols[str(s)] = {"status": "authored", "denominator": s, "body": [p.solid() for p in parts], "thermal": thermal_list(s, parts), "structure": structure_list(s, parts), "decisions": VOL_DECISIONS[s]}

    tag = lambda i, en, de: {"id": i, "title": T(en, de)}
    asset = {
        "id": "reclaimed-balcony-railing", "category": "components",
        "title": T("Reclaimed Wrought-Iron Balcony Railing", "Gebrauchtes schmiedeeisernes Balkongeländer"),
        "summary": T(f"A riveted wrought-iron balcony railing panel of about 1895, 2.40 m long and 1.00 m high, {mass:.0f} kg: moulded handrail iron on a top rail, a frieze of twenty rings, nine square balusters with twenty C-scrolls bound by collars, and four wall lugs cut off at dismantling with remains of their lead setting. It leans on a timber A-rest on two bearers, is carried by two, and is reinstalled between posts under a rail load of 0.5 kN/m.", f"Ein genietetes schmiedeeisernes Balkongeländerfeld um 1895, 2,40 m lang und 1,00 m hoch, {mass:.0f} kg: Handleisteneisen auf einem Obergurt, ein Fries aus zwanzig Ringen, neun Vierkantstäbe mit zwanzig C-Schnörkeln in Bunden und vier beim Ausbau abgetrennte Maueranker mit Resten ihres Bleivergusses. Es lehnt an einem hölzernen Anlehnbock auf zwei Unterleghölzern, wird zu zweit getragen und zwischen Pfosten unter einer Holmlast von 0,5 kN/m wieder eingebaut."),
        "tags": [tag("component", "component", "Bauteil"), tag("reclaimed", "reclaimed", "wiederverwendet"), tag("wrought-iron", "wrought iron", "Schmiedeeisen"), tag("railing", "railing", "Geländer"), tag("balcony", "balcony", "Balkon"), tag("handrail", "handrail", "Handlauf"), tag("riveted", "riveted", "genietet"), tag("ornamental", "ornamental", "Zier-"), tag("historic", "historic", "historisch")],
        "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in REFERENCES],
                       "notes": T("No panel was measured: the layout is a typical Gruenderzeit balcony guard drawn from the merchant-bar sizes of the period; every dimension is an authored estimate inside those series, every material value literature or estimate as tagged.", "Kein Feld wurde aufgemessen: Der Aufbau ist eine typische Balkonbrüstung der Gründerzeit aus den Stabeisenmaßen der Zeit; jede Abmessung ist eine Setzung innerhalb dieser Reihen, jeder Stoffwert Literatur oder Schätzung wie gekennzeichnet.")}),
        "dimensions": {"heightM": r(APEX), "widthM": L, "depthM": 0.9, "massKg": mass},
        "materials": materials, "rig": rig, "anchors": anchors, "representations": reps, "symbols": [], "poses": poses, "clips": clips, "thermal": thermal, "structure": structure, "volumes": vols,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


MEASURED_AREAS = {"ironwork-paint": 2.49}
NONE = T("None.", "Keine.")
STYLES = T("Realistic line drawing: black iron dark, the worn handrail lighter, timber light; the five styles redraw these parts on the same bones.", "Realistische Strichzeichnung: schwarzes Eisen dunkel, der abgegriffene Handlauf heller, Holz hell; die fünf Stile zeichnen dieselben Teile auf denselben Knochen neu.")
OVERLAYS = T("Thermal, force and moment overlays colour the same shapes by their region and member; the rail load is drawn on the handrail axis.", "Thermische, Kraft- und Momentenüberlagerungen färben dieselben Formen nach Region und Stab; die Holmlast wird an der Handlaufachse gezeichnet.")
NO_HATCH = T("No hatch: nothing is drawn cut.", "Keine Schraffur: nichts wird geschnitten gezeichnet.")
REP_DECISIONS = {
    50: {"silhouette": T("Side elevation: the panel 48 x 20 mm on paper, leaning 12 degrees so that its height is foreshortened by 2 percent, in front of the two A-frames and the two back rails of the rest, on the end grain of the bearers. Front elevation: the end stile with the three rail ends and the moulded handrail section leaning on the A of the near frame. Plan: the leaning panel as a 0.2 m deep band of foreshortened scrolls and balusters between bottom rail and handrail, over legs, ties, back rails and bearers.", "Seitenansicht: das Feld 48 x 20 mm auf dem Papier, 12 Grad geneigt und in der Höhe um 2 Prozent verkürzt, vor den beiden A-Rahmen und den beiden Rückenlatten des Bocks, auf dem Hirnholz der Unterleghölzer. Vorderansicht: der Endstab mit den drei Gurtenden und dem profilierten Handlaufquerschnitt, an das A des vorderen Rahmens gelehnt. Draufsicht: das geneigte Feld als 0,2 m tiefes Band verkürzter Schnörkel und Stäbe zwischen Untergurt und Handlauf, über Schenkeln, Zangen, Rückenlatten und Unterleghölzern."),
         "retained": T("Every bar at its true section: handrail iron with its moulding line, top, frieze and bottom rail, stiles, nine balusters, twenty rings with their rivet heads, twenty C-scrolls with volutes of one and a quarter turns, thirty-eight collars, the four obliquely cut lug stubs and two lead remnants; grain of the legs and growth rings of the bearers, flaking paint on the stiles.", "Jeder Stab in wahrem Querschnitt: Handleisteneisen mit Profillinie, Ober-, Fries- und Untergurt, Endstäbe, neun Stäbe, zwanzig Ringe mit ihren Nietköpfen, zwanzig C-Schnörkel mit Voluten von eineinviertel Windungen, achtunddreißig Bunde, die vier schräg abgetrennten Ankerstummel und zwei Bleireste; Maserung der Schenkel und Jahresringe der Unterleghölzer, abblätternde Farbe an den Endstäben."),
         "merged": T("In the plan the ring frieze is one band, because the slits between the tilted rings are below the printable gap.", "In der Draufsicht ist der Ringfries ein Band, weil die Schlitze zwischen den geneigten Ringen unter der druckbaren Lücke liegen."),
         "omitted": T("Rivet heads of the baluster tenons under the handrail and under the bottom rail (hidden), nails of the rest.", "Nietköpfe der Stabzapfen unter dem Handlauf und unter dem Untergurt (verdeckt), Nägel des Bocks."),
         "thinElements": T("Scrolls (8 mm), rings (10 mm) and balusters (14 mm) are filled shapes with pens of 0.13 and 0.18 mm so that they stay printable at 1:75; the turns of the volutes are 24 mm apart.", "Schnörkel (8 mm), Ringe (10 mm) und Stäbe (14 mm) sind gefüllte Formen mit Federn von 0,13 und 0,18 mm, damit sie bei 1:75 druckbar bleiben; die Windungen der Voluten liegen 24 mm auseinander."),
         "hatching": NO_HATCH, "styles": STYLES, "overlays": OVERLAYS},
    100: {"silhouette": T("The panel 24 x 10 mm on paper with handrail and top rail drawn as one section, in front of the rest and on the bearers; front and plan as at 1:50 with the simpler handrail section.", "Das Feld 24 x 10 mm auf dem Papier, Handlauf und Obergurt als ein Querschnitt gezeichnet, vor dem Bock und auf den Unterleghölzern; Vorderansicht und Draufsicht wie 1:50 mit dem einfacheren Handlaufquerschnitt."),
          "retained": T("Rails, stiles, nine balusters, twenty rings, twenty C-scrolls, the collars, the lug stubs as 15 mm blocks.", "Gurte, Endstäbe, neun Stäbe, zwanzig Ringe, zwanzig C-Schnörkel, die Bunde, die Ankerstummel als 15-mm-Klötze."),
          "merged": T("Handrail iron and top rail are one eight-cornered section; the volutes are generalised to hooks of three quarters of a turn; rings are sixteen-sided.", "Handleisteneisen und Obergurt sind ein achteckiger Querschnitt; die Voluten sind zu Haken von drei Viertel Windungen verallgemeinert; die Ringe sind sechzehneckig."),
          "omitted": T("Rivet heads, lead remnants, the oblique cut of the lugs, timber grain and paint flakes: all below 0.15 mm on paper.", "Nietköpfe, Bleireste, der schräge Schnitt der Anker, Holzmaserung und Farbabplatzungen: alle unter 0,15 mm auf dem Papier."),
          "thinElements": T("All bars are filled with the 0.18 mm body pen so that an 8 mm bar still prints at 1:150.", "Alle Stäbe sind mit der 0,18-mm-Körperfeder gefüllt, damit ein 8-mm-Stab bei 1:150 noch druckt."),
          "hatching": NO_HATCH, "styles": STYLES, "overlays": OVERLAYS},
    200: {"silhouette": T("The panel 12 x 5 mm on paper: handrail band, frieze of rings, balusters and plain C-shapes in front of the legs and back rails of the rest.", "Das Feld 12 x 5 mm auf dem Papier: Handlaufband, Ringfries, Stäbe und einfache C-Formen vor Schenkeln und Rückenlatten des Bocks."),
          "retained": T("Handrail as a 30 mm band, rails, stiles, nine balusters, twenty rings, twenty scrolls as plain C-shapes, lug stubs as 30 mm blocks, legs, back rails and bearers.", "Handlauf als 30-mm-Band, Gurte, Endstäbe, neun Stäbe, zwanzig Ringe, zwanzig Schnörkel als einfache C-Formen, Ankerstummel als 30-mm-Klötze, Schenkel, Rückenlatten und Unterleghölzer."),
          "merged": T("Handrail and top rail are one 50 x 30 mm bar; the volutes are half turns that end at the balusters; rings are twelve-sided; the back rails are 30 mm thick.", "Handlauf und Obergurt sind ein Stab 50 x 30 mm; die Voluten sind halbe Windungen, die an den Stäben enden; die Ringe sind zwölfeckig; die Rückenlatten sind 30 mm dick."),
          "omitted": T("Collars, rivets, lead remnants, the tie boards of the rest.", "Bunde, Niete, Bleireste, die Zangenbretter des Bocks."),
          "thinElements": T("Straight bars thinner than 30 mm (rails, stiles, balusters) are drawn as closed outlines whose pen covers the bar, so they print down to 1:350; scrolls and rings are drawn from their solids and stay filled, in the plan with a 0.2 mm pen that closes the slits between them.", "Gerade Stäbe unter 30 mm (Gurte, Endstäbe, Stäbe) sind als geschlossene Umrisse gezeichnet, deren Feder den Stab deckt, so drucken sie bis 1:350; Schnörkel und Ringe werden aus ihren Körpern gezeichnet und bleiben gefüllt, in der Draufsicht mit einer 0,2-mm-Feder, die die Schlitze zwischen ihnen schließt."),
          "hatching": NO_HATCH, "styles": STYLES, "overlays": OVERLAYS},
    500: {"silhouette": T("The panel 4.8 x 2 mm on paper as a frame: a 0.3 mm top band for handrail and ring frieze, the bottom rail, two stiles and six typified balusters, in front of the two filled A-frames, one back rail and the bearers.", "Das Feld 4,8 x 2 mm auf dem Papier als Rahmen: ein 0,3-mm-Kopfband für Handlauf und Ringfries, der Untergurt, zwei Endstäbe und sechs typisierte Stäbe, vor den beiden gefüllten A-Rahmen, einer Rückenlatte und den Unterleghölzern."),
          "retained": T("The proportions 2.40 x 1.00 m, the lean of 12 degrees, the top band, the open field of bars.", "Die Proportionen 2,40 x 1,00 m, die Neigung von 12 Grad, das Kopfband, das offene Stabfeld."),
          "merged": T("Handrail, top rail, frieze rail and rings are one band 151 mm high, widened from 50 to 75 mm towards the show side; nine balusters and twenty scrolls are typified as six balusters; each A-frame is one filled triangle; the foot rail of the rest is 75 mm thick.", "Handlauf, Obergurt, Friesgurt und Ringe sind ein 151 mm hohes Band, zur Schauseite von 50 auf 75 mm verbreitert; neun Stäbe und zwanzig Schnörkel sind als sechs Stäbe typisiert; jeder A-Rahmen ist ein gefülltes Dreieck; die Fußlatte des Bocks ist 75 mm dick."),
          "omitted": T("Scrolls, rings, collars, lugs, rivets, the upper back rail and the tie boards.", "Schnörkel, Ringe, Bunde, Anker, Niete, die obere Rückenlatte und die Zangenbretter."),
          "thinElements": T("Bottom rail, stiles and balusters are closed outlines with the 0.13 mm pen (130 mm at 1:1000), 329 mm apart so that the gaps print.", "Untergurt, Endstäbe und Stäbe sind geschlossene Umrisse mit der 0,13-mm-Feder (130 mm bei 1:1000), 329 mm auseinander, damit die Lücken drucken."),
          "hatching": NO_HATCH, "styles": STYLES, "overlays": OVERLAYS},
}
VOL_DECISIONS = {
    50: [T("Body: every bar as an extrusion of its true section: the moulded handrail iron 50 x 20 mm, flat rails 40 x 8 and 40 x 10 mm, stiles 20 mm, balusters 14 mm, twenty rings of 10 mm square iron 115 mm across, twenty C-scrolls of 16 x 8 mm flat iron with volutes of one and a quarter turns, collars as blocks around baluster and scroll backs, half-buried rivet heads in the rings and at the stiles, four obliquely cut lug stubs with two lead remnants. The rest: legs 60 x 80 mm mitred at the apex, tie boards, a back rail and a foot rail, two bearers 100 x 100 x 900 mm.", "Körper: jeder Stab als Extrusion seines wahren Querschnitts: das profilierte Handleisteneisen 50 x 20 mm, Flachgurte 40 x 8 und 40 x 10 mm, Endstäbe 20 mm, Stäbe 14 mm, zwanzig Ringe aus 10-mm-Vierkant mit 115 mm Durchmesser, zwanzig C-Schnörkel aus Flacheisen 16 x 8 mm mit Voluten von eineinviertel Windungen, Bunde als Klötze um Stab und Schnörkelrücken, halb versenkte Nietköpfe in den Ringen und an den Endstäben, vier schräg abgetrennte Ankerstummel mit zwei Bleiresten. Der Bock: Schenkel 60 x 80 mm mit Gehrung am First, Zangenbretter, eine Rückenlatte und eine Fußlatte, zwei Unterleghölzer 100 x 100 x 900 mm."),
         T("Thermal: every body solid in its region. Structure: handrail, rails, stiles and balusters are the members of the panel, the collars its joints, the tilt edge a rod along the bottom rail; rest and bearers are their own members.", "Thermik: jeder Körper in seiner Region. Tragwerk: Handlauf, Gurte, Endstäbe und Stäbe sind die Stäbe des Feldes, die Bunde seine Knoten, die Kippkante ein Stab entlang des Untergurts; Bock und Unterleghölzer sind eigene Stäbe.")],
    100: [T("Body: handrail iron and top rail are one eight-cornered section 50 x 28 mm; the rails run through to the ends and the lug stubs are 15 mm blocks; scrolls have hooks of three quarters of a turn, rings are sixteen-sided; rivets and lead remnants are below the 15 mm feature and left out. The bars keep their true sections as slender rods.", "Körper: Handleisteneisen und Obergurt sind ein achteckiger Querschnitt 50 x 28 mm; die Gurte laufen bis zu den Enden durch, die Ankerstummel sind 15-mm-Klötze; die Schnörkel haben Haken von drei Viertel Windungen, die Ringe sind sechzehneckig; Niete und Bleireste liegen unter 15 mm und entfallen. Die Stäbe behalten als schlanke Stäbe ihre wahren Querschnitte."),
          T("Thermal and structure as at 1:50 on these solids.", "Thermik und Tragwerk wie 1:50 auf diesen Körpern.")],
    200: [T("Body: handrail and top rail are one bar 50 x 30 mm, the stiles reach up to it; scrolls are plain C-shapes with half-turn ends, rings twelve-sided; collars and tie boards are below the 30 mm feature and left out; lug stubs are 30 mm blocks and the back rails 30 mm thick.", "Körper: Handlauf und Obergurt sind ein Stab 50 x 30 mm, die Endstäbe reichen bis an ihn; die Schnörkel sind einfache C-Formen mit halben Windungen, die Ringe zwölfeckig; Bunde und Zangenbretter liegen unter 30 mm und entfallen; die Ankerstummel sind 30-mm-Klötze, die Rückenlatten 30 mm dick."),
          T("Thermal on these solids; structure: handrail, rails, stiles and balusters as members, the tilt edge as joint.", "Thermik auf diesen Körpern; Tragwerk: Handlauf, Gurte, Endstäbe und Stäbe als Stäbe, die Kippkante als Knoten.")],
    500: [T("Body: handrail, top rail, frieze rail and the ring frieze are typified as one band 2.34 x 0.151 m, widened from 50 to 75 mm towards the show side (`envelope: true`); stiles and six typified balusters stand for the nine balusters and twenty scrolls (`envelope: true`, true sections as slender rods); the bottom rail keeps its section. Each A-frame of the rest is one filled triangular plate 80 mm thick, the foot rail, 75 mm thick, joins them; lugs, collars and the upper back rail are left out.", "Körper: Handlauf, Obergurt, Friesgurt und Ringfries sind als ein Band 2,34 x 0,151 m typisiert, zur Schauseite von 50 auf 75 mm verbreitert (`envelope: true`); Endstäbe und sechs typisierte Stäbe stehen für die neun Stäbe und zwanzig Schnörkel (`envelope: true`, wahre Querschnitte als schlanke Stäbe); der Untergurt behält seinen Querschnitt. Jeder A-Rahmen des Bocks ist eine gefüllte Dreiecksplatte von 80 mm Dicke, die 75 mm dicke Fußlatte verbindet sie; Anker, Bunde und die obere Rückenlatte entfallen."),
          T("Thermal: the band stands for the painted frieze (coverage), the handrail is its own rod inside it. Structure: handrail with top rail, frieze rail, stiles and bottom rail are members at their true sections inside the band.", "Thermik: das Band steht für den gestrichenen Fries (Abdeckung), der Handlauf ist ein eigener Stab darin. Tragwerk: Handlauf mit Obergurt, Friesgurt, Endstäbe und Untergurt sind Stäbe in wahren Querschnitten innerhalb des Bandes.")],
}


def main():
    """🚀️ Writes the asset document."""
    kg, com, areas, rows = masses()
    doc = document(kg, com, areas, rows)
    with open(OUT, "w") as fh:
        json.dump(doc, fh, ensure_ascii=False, separators=(",", ":"))
    print(f"[DEBUG] wrote {os.path.getsize(OUT)} bytes; mass {kg:.2f} kg, centre {com[0]:.4f} {com[1]:.4f}; areas {json.dumps({k: round(v, 3) for k, v in areas.items()})}")
    print("[DEBUG] masses " + json.dumps(rows))


if __name__ == "__main__":
    main()
