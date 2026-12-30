"""🪟️ Authoritative chisel of the reclaimed centre-pivot roof window: states every hand-chosen number and writes `🔣️.json`.

Every part is a prism on one bone: either a side profile in the bone's (u, v) plane pushed laterally from z0 to z1 (`W`), or a face
outline in the bone's (u, w) plane pushed along the bone normal from v0 to v1 (`V`). The 3D solid, the side elevation and the swept
front and plan shapes of a part are written from the same hand-chosen numbers, one list per scale.

Usage: python3 author-reclaimed-roof-window.py  (prints the reference numbers the report quotes)

@see ../../brief.md — the contract of this ticket
@see ../../../../../🌙️11/☀️22/RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION/brief.md — what a reclaimed component is
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "🔣️.json"
SLUG = "reclaimed-roof-window"
SCALES = (50, 100, 200, 500)
G = 9.81

RHO_PINE = 520.0
RHO_PALLET = 470.0
RHO_GLASS = 2500.0
RHO_ALU = 2700.0
RHO_STEEL = 7850.0

DECK = 0.144
X0 = 0.52
LEAN = 12.0
REST_ANGLE = 90.0 + LEAN
ROOF = 40.0
ROOF_ANGLE = 180.0 - ROOF
WIN_W = 0.78
WIN_H = 1.18
FRAME_W = 0.032
FRAME_D = 0.105
PIVOT = (0.59, -0.066)
LIFT = (0.35, 0.25)
SET = (1.48, 0.856)
OPEN = 45.0
WIND = 0.68 * 1000 * WIN_W

UX, UY = math.cos(math.radians(REST_ANGLE)), math.sin(math.radians(REST_ANGLE))
TAN = math.tan(math.radians(LEAN))
COS = math.cos(math.radians(LEAN))


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def R(value, digits=6):
    """🔢️ A number rounded for the document."""
    out = round(float(value), digits)
    return 0.0 if out == 0 else out


def area_of(pts):
    """📐️ Signed area of a polygon (counter-clockwise positive)."""
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1])) / 2


def centroid_of(pts):
    """🎯️ Centroid of a polygon."""
    a = area_of(pts)
    cx = sum((p[0] + q[0]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(pts, pts[1:] + pts[:1])) / (6 * a)
    cy = sum((p[1] + q[1]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(pts, pts[1:] + pts[:1])) / (6 * a)
    return cx, cy


def ccw(pts):
    """🔄️ The polygon wound counter-clockwise."""
    pts = [tuple(p) for p in pts]
    return pts if area_of(pts) > 0 else pts[::-1]


def rect(a0, a1, b0, b1):
    """⬛️ A rectangle as a counter-clockwise polygon."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def disc(cu, cv, r, n):
    """⭕️ A regular polygon around a centre, a flat on each axis."""
    return [(cu + r * math.cos(2 * math.pi * (k + 0.5) / n), cv + r * math.sin(2 * math.pi * (k + 0.5) / n)) for k in range(n)]


REST = {"yard": (0.0, 0.0, 0.0), "pallet": (0.0, 0.0, 0.0), "rest": (0.0, DECK, 0.0), "hoist": (0.0, 0.0, 0.0), "travel": (0.0, 0.0, 0.0), "frame": (X0, DECK, REST_ANGLE)}
REST["sash"] = (X0 + PIVOT[0] * UX - PIVOT[1] * UY, DECK + PIVOT[0] * UY + PIVOT[1] * UX, REST_ANGLE)


def world(bone, u, v):
    """🌍️ A bone-local point of the rest pose in world metres."""
    ox, oy, deg = REST[bone]
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return ox + u * c - v * s, oy + u * s + v * c


def lean(u, v):
    """📐️ A point given in the frame of the leaning window, in the local metres of the rest bone."""
    x, y = world("frame", u, v)
    return x, y - DECK


class Part:
    """🧩️ One prism on one bone: `sweep` w pushes the (u, v) `profile` laterally from `lo` to `hi`, `sweep` v pushes the (u, w) outline along the normal."""

    def __init__(self, pid, bone, material, region, tone, sweep, profile, lo, hi, role="body", sheet=False, holes=(), lists=("body", "thermal"), draw=True, member=None, part=None, slender=False, layer=None, faces=None, pen=None):
        self.id, self.bone, self.material, self.region, self.tone, self.sweep = pid, bone, material, region, tone, sweep
        self.profile, self.lo, self.hi, self.role, self.sheet, self.holes = ccw(profile), lo, hi, role, sheet, [ccw(h)[::-1] for h in holes]
        self.lists, self.draw, self.member, self.part, self.slender, self.layer, self.faces, self.pen = set(lists), draw, member, part, slender, layer, faces, pen
        if member and not part:
            self.part = "member"
        if self.part:
            self.lists.add("structure")

    def volume(self):
        return (area_of(self.profile) - sum(-area_of(h) for h in self.holes)) * (self.hi - self.lo)

    def centre(self):
        """🎯️ Centre of volume in bone-local (u, v, w)."""
        c = centroid_of(self.profile)
        m = (self.lo + self.hi) / 2
        return (c[0], c[1], m) if self.sweep == "w" else (c[0], m, c[1])

    def corners(self):
        """📦️ World rest corners (x, y, z)."""
        out = []
        for a, b in self.profile:
            for t in (self.lo, self.hi):
                u, v, w = (a, b, t) if self.sweep == "w" else (a, t, b)
                x, y = world(self.bone, u, v)
                out.append((x, y, w))
        return out

    def solid(self):
        """🧊️ The extrude solid in the frame of the bone."""
        ring = lambda pts: [[R(a), R(b)] for a, b in pts]
        if self.sweep == "w":
            out = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone, "profile": ring(self.profile), "plane": "xy", "from": R(self.lo), "to": R(self.hi)}
        else:
            flip = lambda pts: ccw([(w, u) for u, w in pts])
            out = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone, "profile": ring(flip(self.profile)), "plane": "zx", "from": R(self.lo), "to": R(self.hi)}
            if self.holes:
                out["holes"] = [ring(flip(h)[::-1]) for h in self.holes]
        if self.sheet:
            out["sheet"] = True
        if self.slender:
            out["slender"] = True
        return out

    def shape(self, view, order):
        """🖋️ The filled 2D shape of a view: the profile in the elevation, the swept solid in front and plan."""
        base = {"id": self.id, "bone": self.bone, "role": self.role, "z": order, "filled": True, "tone": self.tone, "region": self.region, "material": self.material}
        pts = lambda p: [[R(a), R(b)] for a, b in p]
        if self.pen:
            base["penMm"] = self.pen
        if self.sweep == "w":
            base.update({"kind": "poly", "points": pts(self.profile), "closed": True})
            if view != "elevation":
                base["solid"] = {"kind": "extruded", "sweep": "w", "z0": R(self.lo), "z1": R(self.hi)}
            return base
        if view == "elevation":
            us = [p[0] for p in self.profile]
            base.update({"kind": "poly", "points": pts(rect(min(us), max(us), self.lo, self.hi)), "closed": True})
            return base
        base.update({"kind": "poly", "points": pts(self.profile), "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": R(self.lo), "z1": R(self.hi)}})
        return base


def W(pid, bone, material, region, tone, profile, z0, z1, **kw):
    """↔️ A part with a side profile pushed laterally."""
    return Part(pid, bone, material, region, tone, "w", profile, z0, z1, **kw)


def V(pid, bone, material, region, tone, outline, v0, v1, **kw):
    """↕️ A part with a face outline pushed along the bone normal."""
    return Part(pid, bone, material, region, tone, "v", outline, v0, v1, **kw)


def both(make):
    """🪞️ A part of the left side (+z) and its mirror on the right, by a function of side name and sign."""
    return [make("left", 1), make("right", -1)]


def span(sign, a, b):
    """↔️ The lateral range of a part of one side, given by its inner and outer distance from the centre plane."""
    return (a, b) if sign > 0 else (-b, -a)


PINE, ALU, GLASS, STEEL, BAR, PAL, RST = "pine-lacquered", "aluminium-coated", "glass", "steel-galvanised", "aluminium-anodised", "softwood-weathered", "softwood-weathered"
R_TIM, R_ALU, R_GLS, R_FIT, R_BAR, R_PAL, R_RST = "timber-frame", "aluminium-cladding", "glazing", "fittings", "control-bar", "pallet-timber", "rest-timber"

BOARD_X = ((0.0, 0.1), (0.3275, 0.4725), (0.7, 0.8))
BLOCK_Z = ((-0.6, -0.455), (-0.0725, 0.0725), (0.455, 0.6))
DECK_X = ((0.0, 0.145), (0.18625, 0.28625), (0.3275, 0.4725), (0.51375, 0.61375), (0.655, 0.8))
POST_Z = (0.2275, 0.2725)
BRACE_FOOT = 0.06
BRACE_RUN = 0.2443
BRACE_TOP = 0.87
POST_H = 1.16


def post(depth, height=POST_H):
    """🪵️ The leaning post of the rest in rest-bone metres: a strip `depth` thick behind the window plane, cut level at the deck and at the top."""
    back = depth / COS
    return [(X0, 0.0), (X0 - TAN * height, height), (X0 - TAN * height - back, height), (X0 - back, 0.0)]


def brace(width):
    """📐️ The back brace of the rest: a strip from the deck up into the back of the post, cut level at both ends."""
    half = width / 2 / math.sin(math.atan2(1.0, BRACE_RUN))
    top = BRACE_FOOT + BRACE_RUN * BRACE_TOP
    return [(BRACE_FOOT - half, 0.0), (BRACE_FOOT + half, 0.0), (top + half, BRACE_TOP), (top - half, BRACE_TOP)]


def cross(u0, u1, v0, v1):
    """➖️ A cross board on the back of the posts, given in the frame of the leaning window."""
    return [lean(u0, v0), lean(u1, v0), lean(u1, v1), lean(u0, v1)]


def su(u):
    """🔁️ A window height in the frame bone as the sash bone's u."""
    return u - PIVOT[0]


def sv(v):
    """🔁️ A window depth in the frame bone as the sash bone's v."""
    return v - PIVOT[1]


def glazing_layers(z, u0, u1):
    """🪟️ The three thermal shells of the insulating glass unit, innermost first, with every face but the weather face inside the sealed unit or in the rebate."""
    faces = ["-u", "+u", "-w", "+w", "+v"]
    out = []
    for lid, mat, v0, v1 in (("pane-inner", GLASS, -0.004, 0.0), ("cavity", "glass-unit-cavity", -0.020, -0.004), ("pane-outer", GLASS, -0.024, -0.020)):
        out.append(V(f"th-{lid}", "sash", mat, R_GLS, 0.85, rect(u0, u1, -z, z), v0, v1, lists=("thermal",), draw=False, layer=lid, faces=faces))
    return out


def parts_50():
    """🔬️ 1:50, smallest feature 7.5 mm: every board, timber, cover, fitting and remnant."""
    p = []
    for k, (a, b) in enumerate(BOARD_X):
        p.append(W(f"bottom-board-{k + 1}", "pallet", PAL, R_PAL, 0.66, [(a + 0.01, 0.0), (b - 0.01, 0.0), (b, 0.01), (b, 0.022), (a, 0.022), (a, 0.01)], -0.6, 0.6, member="pallet"))
    for k, (a, b) in enumerate(BOARD_X):
        for j, (z0, z1) in enumerate(BLOCK_Z):
            p.append(W(f"block-{k + 1}-{j + 1}", "pallet", PAL, R_PAL, 0.6, rect(a, b, 0.022, 0.1), z0, z1, member="pallet"))
    for j, (z0, z1) in enumerate(BLOCK_Z):
        p.append(W(f"stringer-{j + 1}", "pallet", PAL, R_PAL, 0.64, rect(0.0, 0.8, 0.1, 0.122), z0, z1, member="pallet"))
    for k, (a, b) in enumerate(DECK_X[:4]):
        p.append(W(f"deck-board-{k + 1}", "pallet", PAL, R_PAL, 0.7, rect(a, b, 0.122, DECK), -0.6, 0.6, member="pallet"))
    p.append(V("deck-board-5", "pallet", PAL, R_PAL, 0.7, [(0.655, -0.6), (0.8, -0.6), (0.8, 0.52), (0.74, 0.6), (0.655, 0.6)], 0.122, DECK, member="pallet"))
    p += both(lambda n, s: W(f"rest-post-{n}", "rest", RST, R_RST, 0.62, post(0.07), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-brace-{n}", "rest", RST, R_RST, 0.58, brace(0.045), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-base-{n}", "rest", RST, R_RST, 0.6, rect(0.02, 0.46, 0.0, 0.045), *span(s, *POST_Z), member="rest"))
    p.append(W("rest-rail-upper", "rest", RST, R_RST, 0.56, cross(0.95, 1.05, 0.07, 0.092), -0.2725, 0.2725, member="rest"))
    p.append(W("rest-rail-lower", "rest", RST, R_RST, 0.56, cross(0.25, 0.35, 0.07, 0.092), -0.2725, 0.2725, member="rest"))
    p.append(W("rest-cleat", "rest", RST, R_RST, 0.6, rect(0.64, 0.685, 0.0, 0.04), -0.45, 0.45))
    p += both(lambda n, s: W(f"frame-jamb-{n}", "frame", PINE, R_TIM, 0.74, rect(0.0, WIN_H, -FRAME_D, 0.0), *span(s, 0.358, 0.39), member="frame"))
    p.append(W("frame-head", "frame", PINE, R_TIM, 0.72, rect(WIN_H - FRAME_W, WIN_H, -FRAME_D, 0.0), -0.358, 0.358, member="frame"))
    p.append(W("frame-sill", "frame", PINE, R_TIM, 0.72, rect(0.0, FRAME_W, -0.086, 0.0), -0.358, 0.358, member="frame"))
    p += both(lambda n, s: W(f"frame-cover-{n}", "frame", ALU, R_ALU, 0.42, rect(0.0, WIN_H, -0.117, -FRAME_D), *span(s, 0.346, 0.39)))
    hood = [(1.07, -0.122), (1.18, -0.13), (1.18, -0.105), (1.148, -0.105), (1.148, -0.108), (1.07, -0.108)]
    dent = [(1.07, -0.116), (1.18, -0.119), (1.18, -0.105), (1.148, -0.105), (1.148, -0.108), (1.07, -0.108)]
    p.append(W("hood", "frame", ALU, R_ALU, 0.4, hood, -0.39, 0.27))
    p.append(W("hood-dented-end", "frame", ALU, R_ALU, 0.36, dent, 0.27, 0.39))
    p.append(W("frame-sill-cover", "frame", ALU, R_ALU, 0.42, rect(0.0, FRAME_W, -0.094, -0.086), -0.358, 0.358))
    p += both(lambda n, s: W(f"pivot-hinge-{n}", "frame", STEEL, R_FIT, 0.3, disc(PIVOT[0], PIVOT[1], 0.03, 12), *span(s, 0.346, 0.362), member="sash", part="joint"))
    for tag, u0 in (("bottom", 0.08), ("top", 1.01)):
        p += both(lambda n, s: V(f"bracket-{tag}-{n}-foot", "frame", STEEL, R_FIT, 0.34, rect(u0, u0 + 0.09, *span(s, 0.39, 0.455)), -0.047, -0.044, sheet=True))
        p += both(lambda n, s: W(f"bracket-{tag}-{n}-leg", "frame", STEEL, R_FIT, 0.34, rect(u0, u0 + 0.09, -0.105, -0.044), *span(s, 0.39, 0.393), sheet=True))
    p.append(V("flashing-right-gutter", "frame", ALU, R_ALU, 0.46, rect(0.25, 0.95, -0.47, -0.39), -0.056, -0.055, sheet=True))
    p.append(W("flashing-right-leg", "frame", ALU, R_ALU, 0.46, rect(0.25, 0.95, -0.105, -0.055), -0.391, -0.39, sheet=True))
    p.append(V("flashing-left-gutter", "frame", ALU, R_ALU, 0.46, [(0.72, 0.39), (0.98, 0.39), (0.98, 0.47), (0.78, 0.47)], -0.056, -0.055, sheet=True))
    p.append(W("flashing-left-leg", "frame", ALU, R_ALU, 0.46, rect(0.72, 0.98, -0.105, -0.055), 0.39, 0.391, sheet=True))
    p += both(lambda n, s: W(f"sash-stile-{n}", "sash", PINE, R_TIM, 0.78, rect(-0.55, 0.55, -0.028, 0.028), *span(s, 0.3, 0.35), member="sash"))
    p.append(W("sash-rail-top", "sash", PINE, R_TIM, 0.76, rect(0.49, 0.55, -0.028, 0.028), -0.3, 0.3, member="sash"))
    p.append(W("sash-rail-bottom", "sash", PINE, R_TIM, 0.76, rect(-0.55, -0.49, -0.028, 0.028), -0.3, 0.3, member="sash"))
    p += both(lambda n, s: W(f"sash-cover-{n}", "sash", ALU, R_ALU, 0.44, rect(-0.55, 0.55, -0.04, -0.028), *span(s, 0.296, 0.346)))
    p.append(W("sash-cover-top", "sash", ALU, R_ALU, 0.44, rect(0.49, 0.55, -0.04, -0.028), -0.296, 0.296))
    p.append(W("sash-cover-bottom", "sash", ALU, R_ALU, 0.44, rect(-0.575, -0.49, -0.04, -0.028), -0.296, 0.296))
    p.append(V("pane-outer", "sash", GLASS, R_GLS, 0.88, rect(-0.505, 0.505, -0.315, 0.315), -0.024, -0.02, role="glazing", lists=("body",)))
    p.append(V("pane-inner", "sash", GLASS, R_GLS, 0.9, rect(-0.505, 0.505, -0.315, 0.315), -0.004, 0.0, role="glazing", lists=("body",)))
    p.append(V("edge-seal", "sash", "edge-seal", R_GLS, 0.25, rect(-0.505, 0.505, -0.315, 0.315), -0.02, -0.004, holes=[rect(-0.493, 0.493, -0.303, 0.303)], lists=("body",), draw=False))
    p += glazing_layers(0.315, -0.505, 0.505)
    p.append(W("control-bar-flap", "sash", BAR, R_BAR, 0.6, rect(0.495, 0.54, 0.028, 0.037), -0.29, 0.29))
    p.append(W("control-bar", "sash", BAR, R_BAR, 0.66, disc(0.512, 0.049, 0.0135, 8), -0.29, 0.29))
    return p


def parts_100():
    """🔍️ 1:100, smallest feature 15 mm: plain boards, 16 mm covers, the glass unit as one pane, brackets and flashing as their flat feet."""
    p = []
    for k, (a, b) in enumerate(BOARD_X):
        p.append(W(f"bottom-board-{k + 1}", "pallet", PAL, R_PAL, 0.66, rect(a, b, 0.0, 0.022), -0.6, 0.6, member="pallet"))
    for k, (a, b) in enumerate(BOARD_X):
        for j, (z0, z1) in enumerate(BLOCK_Z):
            p.append(W(f"block-{k + 1}-{j + 1}", "pallet", PAL, R_PAL, 0.6, rect(a, b, 0.022, 0.1), z0, z1, member="pallet"))
    for j, (z0, z1) in enumerate(BLOCK_Z):
        p.append(W(f"stringer-{j + 1}", "pallet", PAL, R_PAL, 0.64, rect(0.0, 0.8, 0.1, 0.122), z0, z1, member="pallet"))
    for k, (a, b) in enumerate(DECK_X):
        p.append(W(f"deck-board-{k + 1}", "pallet", PAL, R_PAL, 0.7, rect(a, b, 0.122, DECK), -0.6, 0.6, member="pallet"))
    p += both(lambda n, s: W(f"rest-post-{n}", "rest", RST, R_RST, 0.62, post(0.07), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-brace-{n}", "rest", RST, R_RST, 0.58, brace(0.045), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-base-{n}", "rest", RST, R_RST, 0.6, rect(0.02, 0.46, 0.0, 0.045), *span(s, *POST_Z), member="rest"))
    p.append(W("rest-rail-upper", "rest", RST, R_RST, 0.56, cross(0.95, 1.05, 0.07, 0.092), -0.2725, 0.2725, member="rest"))
    p.append(W("rest-rail-lower", "rest", RST, R_RST, 0.56, cross(0.25, 0.35, 0.07, 0.092), -0.2725, 0.2725, member="rest"))
    p.append(W("rest-cleat", "rest", RST, R_RST, 0.6, rect(0.645, 0.69, 0.0, 0.04), -0.45, 0.45))
    p += both(lambda n, s: W(f"frame-jamb-{n}", "frame", PINE, R_TIM, 0.74, rect(0.0, WIN_H, -FRAME_D, 0.0), *span(s, 0.358, 0.39), member="frame"))
    p.append(W("frame-head", "frame", PINE, R_TIM, 0.72, rect(WIN_H - FRAME_W, WIN_H, -FRAME_D, 0.0), -0.358, 0.358, member="frame"))
    p.append(W("frame-sill", "frame", PINE, R_TIM, 0.72, rect(0.0, FRAME_W, -0.094, 0.0), -0.358, 0.358, member="frame"))
    p += both(lambda n, s: W(f"frame-cover-{n}", "frame", ALU, R_ALU, 0.42, rect(0.0, WIN_H, -0.121, -FRAME_D), *span(s, 0.346, 0.39)))
    p.append(W("hood", "frame", ALU, R_ALU, 0.4, [(1.07, -0.126), (1.18, -0.126), (1.18, -0.105), (1.148, -0.105), (1.148, -0.11), (1.07, -0.11)], -0.39, 0.39))
    p += both(lambda n, s: W(f"pivot-hinge-{n}", "frame", STEEL, R_FIT, 0.3, disc(PIVOT[0], PIVOT[1], 0.03, 8), *span(s, 0.346, 0.362), member="sash", part="joint"))
    for tag, u0 in (("bottom", 0.08), ("top", 1.01)):
        p += both(lambda n, s: V(f"bracket-{tag}-{n}", "frame", STEEL, R_FIT, 0.34, rect(u0, u0 + 0.09, *span(s, 0.39, 0.455)), -0.047, -0.044, sheet=True))
        p += both(lambda n, s: W(f"bracket-{tag}-{n}-leg", "frame", STEEL, R_FIT, 0.34, rect(u0, u0 + 0.09, -0.105, -0.044), *span(s, 0.39, 0.393), sheet=True))
    p.append(V("flashing-right", "frame", ALU, R_ALU, 0.46, rect(0.25, 0.95, -0.47, -0.39), -0.056, -0.055, sheet=True))
    p.append(V("flashing-left", "frame", ALU, R_ALU, 0.46, rect(0.72, 0.98, 0.39, 0.47), -0.056, -0.055, sheet=True))
    p += both(lambda n, s: W(f"sash-stile-{n}", "sash", PINE, R_TIM, 0.78, rect(-0.55, 0.55, -0.028, 0.028), *span(s, 0.3, 0.35), member="sash"))
    p.append(W("sash-rail-top", "sash", PINE, R_TIM, 0.76, rect(0.49, 0.55, -0.028, 0.028), -0.3, 0.3, member="sash"))
    p.append(W("sash-rail-bottom", "sash", PINE, R_TIM, 0.76, rect(-0.55, -0.49, -0.028, 0.028), -0.3, 0.3, member="sash"))
    p += both(lambda n, s: W(f"sash-cover-{n}", "sash", ALU, R_ALU, 0.44, rect(-0.55, 0.55, -0.044, -0.028), *span(s, 0.296, 0.346)))
    p.append(W("sash-cover-top", "sash", ALU, R_ALU, 0.44, rect(0.49, 0.55, -0.044, -0.028), -0.296, 0.296))
    p.append(W("sash-cover-bottom", "sash", ALU, R_ALU, 0.44, rect(-0.575, -0.49, -0.044, -0.028), -0.296, 0.296))
    p.append(V("glass-unit", "sash", GLASS, R_GLS, 0.88, rect(-0.5, 0.5, -0.31, 0.31), -0.024, 0.0, role="glazing", lists=("body",)))
    p += glazing_layers(0.31, -0.5, 0.5)
    p.append(W("control-bar", "sash", BAR, R_BAR, 0.64, rect(0.497, 0.537, 0.028, 0.06), -0.29, 0.29))
    return p


def parts_200():
    """🔭️ 1:200, smallest feature 30 mm: deck plate on three skids, the rest without its rails, frame members with their covers merged, hood, sash, pane and bar."""
    p = [W("pallet-deck", "pallet", PAL, R_PAL, 0.7, rect(0.0, 0.8, 0.1, DECK), -0.6, 0.6, member="pallet")]
    for k, (a, b) in enumerate(BOARD_X):
        p.append(W(f"pallet-skid-{k + 1}", "pallet", PAL, R_PAL, 0.62, rect(a, b, 0.0, 0.1), -0.6, 0.6, member="pallet"))
    p += both(lambda n, s: W(f"rest-post-{n}", "rest", RST, R_RST, 0.62, post(0.07), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-brace-{n}", "rest", RST, R_RST, 0.58, brace(0.045), *span(s, *POST_Z), member="rest"))
    p += both(lambda n, s: W(f"rest-base-{n}", "rest", RST, R_RST, 0.6, rect(0.02, 0.46, 0.0, 0.045), *span(s, *POST_Z), member="rest"))
    p.append(W("rest-cleat", "rest", RST, R_RST, 0.6, rect(0.645, 0.69, 0.0, 0.045), -0.45, 0.45))
    p += both(lambda n, s: W(f"frame-jamb-{n}", "frame", PINE, R_TIM, 0.74, rect(0.0, WIN_H, -0.117, 0.0), *span(s, 0.358, 0.39), member="frame"))
    p.append(W("frame-head", "frame", PINE, R_TIM, 0.72, rect(WIN_H - FRAME_W, WIN_H, -FRAME_D, 0.0), -0.358, 0.358, member="frame"))
    p.append(W("frame-sill", "frame", PINE, R_TIM, 0.72, rect(0.0, FRAME_W, -0.094, 0.0), -0.358, 0.358, member="frame"))
    p.append(W("hood", "frame", ALU, R_ALU, 0.4, rect(1.07, 1.18, -0.135, -FRAME_D), -0.39, 0.39))
    p += both(lambda n, s: W(f"sash-stile-{n}", "sash", PINE, R_TIM, 0.78, rect(-0.55, 0.55, -0.039, 0.028), *span(s, 0.3, 0.35), member="sash"))
    p.append(W("sash-rail-top", "sash", PINE, R_TIM, 0.76, rect(0.49, 0.55, -0.039, 0.028), -0.3, 0.3, member="sash"))
    p.append(W("sash-rail-bottom", "sash", PINE, R_TIM, 0.76, rect(-0.55, -0.49, -0.039, 0.028), -0.3, 0.3, member="sash"))
    p.append(V("glass-unit", "sash", GLASS, R_GLS, 0.88, rect(-0.49, 0.49, -0.3, 0.3), -0.024, 0.0, role="glazing", lists=("body",), sheet=True, pen=0.15))
    p += glazing_layers(0.3, -0.49, 0.49)
    p.append(W("control-bar", "sash", BAR, R_BAR, 0.64, rect(0.497, 0.537, 0.028, 0.06), -0.29, 0.29, pen=0.2))
    p += both(lambda n, s: W(f"pivot-hinge-{n}", "frame", STEEL, R_FIT, 0.3, rect(PIVOT[0] - 0.03, PIVOT[0] + 0.03, PIVOT[1] - 0.03, PIVOT[1] + 0.03), *span(s, 0.335, 0.365), member="sash", part="joint"))
    return p


def parts_500():
    """🛰️ 1:500, smallest feature 75 mm: pallet block, two A-trestles of 75 mm timbers, the frame as four 75 mm members with the hood as its head, the sash as one glazed panel."""
    p = [W("pallet", "pallet", PAL, R_PAL, 0.68, rect(0.0, 0.8, 0.0, DECK), -0.6, 0.6, member="pallet")]
    p += both(lambda n, s: W(f"rest-post-{n}", "rest", RST, R_RST, 0.62, post(0.075), *span(s, 0.2125, 0.2875), member="rest"))
    p += both(lambda n, s: W(f"rest-brace-{n}", "rest", RST, R_RST, 0.58, brace(0.075), *span(s, 0.2125, 0.2875), member="rest"))
    p += both(lambda n, s: W(f"frame-jamb-{n}", "frame", PINE, R_TIM, 0.74, rect(0.0, WIN_H, -0.117, 0.0), *span(s, 0.315, 0.39), member="frame"))
    p.append(W("frame-head", "frame", ALU, R_ALU, 0.42, rect(1.08, WIN_H, -0.13, 0.0), -0.315, 0.315, member="frame"))
    p.append(W("frame-sill", "frame", PINE, R_TIM, 0.72, rect(0.0, 0.1, -0.08, 0.0), -0.315, 0.315, member="frame", pen=0.16))
    p.append(V("sash-panel", "sash", GLASS, R_GLS, 0.86, rect(-0.49, 0.49, -0.315, 0.315), -0.04, 0.036, role="glazing", lists=("body",)))
    p += glazing_layers(0.315, -0.49, 0.49)
    p += both(lambda n, s: W(f"st-sash-stile-{n}", "sash", PINE, R_TIM, 0.78, rect(-0.55, 0.55, -0.028, 0.028), *span(s, 0.3, 0.35), lists=(), draw=False, member="sash", slender=True))
    p += both(lambda n, s: W(f"pivot-hinge-{n}", "frame", STEEL, R_FIT, 0.3, rect(PIVOT[0] - 0.0375, PIVOT[0] + 0.0375, PIVOT[1] - 0.0375, PIVOT[1] + 0.0375), *span(s, 0.3, 0.375), member="sash", part="joint"))
    p.append(W("control-bar", "sash", BAR, R_BAR, 0.64, rect(0.415, 0.49, 0.0, 0.075), -0.2, 0.2, pen=0.2))
    return p


PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}


def timber_mass(bone, density):
    """⚖️ Mass and centre of the 1:50 solids of a bone in one density."""
    parts = [q for q in PARTS[50] if q.bone == bone and "body" in q.lists]
    m = sum(q.volume() * density for q in parts)
    c = [sum(q.volume() * density * q.centre()[i] for q in parts) / m for i in range(3)]
    return m, c


FRAME_ITEMS = [
    ("Frame timber: 2 jambs 32 x 105 x 1180, head 32 x 105 x 716, sill 32 x 86 x 716 mm, pine 520 kg/m3", (2 * 0.032 * 0.105 * 1.18 + 0.032 * 0.105 * 0.716 + 0.032 * 0.086 * 0.716) * RHO_PINE, (0.59, -0.052)),
    ("Frame covers, hood and sill cover: 1 mm coated aluminium, developed 0.34 m2", 0.34 * 0.001 * RHO_ALU, (0.59, -0.112)),
    ("Frame halves of the two pivot hinges, zinc-plated steel", 0.45, (0.59, -0.066)),
    ("Four mounting brackets 90 x (65 + 61) x 3 mm, zinc-plated steel", 4 * 0.09 * 0.126 * 0.003 * RHO_STEEL, (0.59, -0.07)),
    ("Flashing remnants: 0.70 m and 0.26 m of 1 mm aluminium, developed 130 mm", 0.96 * 0.13 * 0.001 * RHO_ALU, (0.59, -0.075)),
    ("Screws, gaskets and the stapled collar remnant", 0.3, (0.59, -0.05)),
]
SASH_ITEMS = [
    ("Sash timber: 2 stiles 50 x 56 x 1100, 2 rails 60 x 56 x 600 mm less the 15 x 24 mm glazing rebate, pine 520 kg/m3", (2 * 0.05 * 0.056 * 1.1 + 2 * 0.06 * 0.056 * 0.6 - 3.28 * 0.015 * 0.024) * RHO_PINE, (0.0, 0.0)),
    ("Insulating glass 4-16-4, 630 x 1010 mm: 8 mm of glass at 2500 kg/m3", 0.63 * 1.01 * 0.008 * RHO_GLASS, (0.0, -0.012)),
    ("Spacer and edge seal, 3.28 m at 0.25 kg/m", 3.28 * 0.25, (0.0, -0.012)),
    ("Sash covers: 1 mm coated aluminium, developed 0.26 m2", 0.26 * 0.001 * RHO_ALU, (0.0, -0.034)),
    ("Control bar with flap and catch, anodised aluminium", 0.4, (0.51, 0.045)),
    ("Sash halves of the two pivot hinges, zinc-plated steel", 0.45, (0.0, 0.0)),
    ("Gaskets and glazing tape", 0.2, (0.0, 0.0)),
]


def table_mass(items):
    """⚖️ Mass and centre of a hand table of (text, kg, (u, v))."""
    m = sum(i[1] for i in items)
    return m, (sum(i[1] * i[2][0] for i in items) / m, sum(i[1] * i[2][1] for i in items) / m, 0.0)


MASS, COM = {}, {}
MASS["pallet"], COM["pallet"] = timber_mass("pallet", RHO_PALLET)
MASS["rest"], COM["rest"] = timber_mass("rest", RHO_PALLET)
MASS["frame"], COM["frame"] = table_mass(FRAME_ITEMS)
MASS["sash"], COM["sash"] = table_mass(SASH_ITEMS)
WINDOW_KG = MASS["frame"] + MASS["sash"]
WIN_COM = tuple((MASS["frame"] * COM["frame"][i] + MASS["sash"] * (COM["sash"][i] + PIVOT[i])) / WINDOW_KG for i in range(2))

SECTIONS = {
    "pallet": (3 * 0.145 * 0.022, 3 * 0.145 * 0.022 ** 3 / 12, 0.011, PAL, T("Three stringer boards 145 x 22 mm", "Drei Querbretter 145 x 22 mm")),
    "rest": (2 * 0.045 * 0.07, 2 * 0.045 * 0.07 ** 3 / 12, 0.035, RST, T("Two leaning posts 45 x 70 mm", "Zwei Lehnpfosten 45 x 70 mm")),
    "frame": (2 * FRAME_W * FRAME_D, 2 * FRAME_W * FRAME_D ** 3 / 12, FRAME_D / 2, PINE, T("Two frame jambs 32 x 105 mm, laminated pine", "Zwei Blendrahmenschenkel 32 x 105 mm, Kiefer lamelliert")),
    "sash": (2 * 0.05 * 0.056, 2 * 0.05 * 0.056 ** 3 / 12, 0.028, PINE, T("Two sash stiles 50 x 56 mm, laminated pine (glass not counted)", "Zwei Flügelschenkel 50 x 56 mm, Kiefer lamelliert (Glas nicht angesetzt)")),
}


def rig():
    """🦴️ Yard datum, pallet with its rest, the hoist and travel carriers of the window, the frame turning on its room-side bottom edge and the sash on its pivot hinges."""
    def bone(bid, parent, title, x, y, deg, length, joint):
        b = {"id": bid, "parent": parent, "title": title, "x": R(x), "y": R(y), "angleDeg": deg, "lengthM": length, "joint": joint}
        if bid in MASS:
            c = COM[bid]
            uniform = bid in ("pallet", "frame")
            ref = {"pallet": "en-13698-1", "rest": "en-338", "frame": "roof-window-typical", "sash": "roof-window-typical"}[bid]
            b["mass"] = {"kg": R(MASS[bid], 3), "comX": R(length / 2 if uniform else c[0], 4), "comY": R(c[1], 4), "distribution": "uniform" if uniform else "point", "source": "authored-estimate", "reference": ref}
            a, i, e, mat, st = SECTIONS[bid]
            b["section"] = {"areaM2": R(a, 6), "secondMomentM4": R(i, 10), "extremeFibreM": R(e, 4), "material": mat, "title": st}
        return b
    return {"kind": "mechanical", "root": "yard", "bones": [
        bone("yard", None, T("Yard floor datum on the centre plane (massless)", "Bezugspunkt Lagerboden in der Mittelebene (masselos)"), 0, 0, 0, 0.0, {"type": "fixed"}),
        bone("pallet", "yard", T("Pallet 800 x 1200 mm (stays in the yard)", "Palette 800 x 1200 mm (bleibt im Lager)"), 0, 0, 0, 0.8, {"type": "fixed"}),
        bone("rest", "pallet", T("Timber rest nailed to the pallet deck", "Lehnbock aus Holz, auf das Palettendeck genagelt"), 0, DECK, 0, 0.46, {"type": "fixed"}),
        bone("hoist", "yard", T("Window, lift travel (massless carrier)", "Fenster, Hubweg (masseloser Träger)"), 0, 0, 0, 0.0, {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}),
        bone("travel", "hoist", T("Window, travel to the roof (massless carrier)", "Fenster, Weg zum Dach (masseloser Träger)"), 0, 0, 0, 0.0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 2.0}),
        bone("frame", "travel", T("Window frame with covers, hood, brackets and flashing remnants, turning on its room-side bottom edge", "Blendrahmen mit Abdeckblechen, Haube, Montagewinkeln und Eindeckrahmenresten, drehend um seine raumseitige Unterkante"), X0, DECK, REST_ANGLE, WIN_H, {"type": "revolute", "minDeg": -LEAN, "maxDeg": ROOF_ANGLE - REST_ANGLE}),
        bone("sash", "frame", T("Sash with insulating glass and control bar, turning on the centre pivot hinges", "Flügel mit Isolierglas und Griffleiste, drehend in den Schwingbeschlägen"), PIVOT[0], PIVOT[1], 0, 0.55, {"type": "revolute", "minDeg": 0, "maxDeg": 160}),
    ]}


P_HEAD = (1.164, 0.0)
GRIP_UP = (0.8, -0.05)
GRIP_LOW = (0.35, -0.05)
BRK_LOW = (0.125, -0.0455)
BRK_TOP = (1.055, -0.0455)


def anchors():
    """🪝️ Pallet boards on the yard floor, the carriers' hands on the jambs and the two bracket pairs on the roof battens."""
    out = []
    for k, (a, b) in enumerate(BOARD_X):
        out.append({"id": f"skid-{k + 1}", "bone": "pallet", "x": R((a + b) / 2), "y": 0, "z": 0, "kind": "contact", "title": T(f"Bottom board {k + 1} on the yard floor", f"Bodenbrett {k + 1} auf dem Lagerboden"), "support": "contact", "footprintLengthM": R(b - a), "footprintWidthM": 1.2, "frictionCoefficient": 0.5})
    out.append({"id": "grip-upper", "bone": "frame", "x": GRIP_UP[0], "y": GRIP_UP[1], "z": 0, "kind": "contact", "title": T("Upper hands of the two carriers on the jambs (carrying grip, pin)", "Obere Hände der zwei Träger an den Rahmenschenkeln (Tragegriff, Festlager)"), "support": "pin"})
    out.append({"id": "grip-lower", "bone": "frame", "x": GRIP_LOW[0], "y": GRIP_LOW[1], "z": 0, "kind": "contact", "title": T("Lower hands of the two carriers on the jambs (steadying grip, horizontal roller)", "Untere Hände der zwei Träger an den Rahmenschenkeln (Führungsgriff, waagerechte Rolle)"), "support": "roller", "normalDeg": 0})
    out.append({"id": "bracket-bottom", "bone": "frame", "x": BRK_LOW[0], "y": BRK_LOW[1], "z": 0, "kind": "contact", "title": T("Bottom pair of mounting brackets screwed to the installation batten (pin)", "Unteres Montagewinkelpaar, auf die Montagelatte geschraubt (Festlager)"), "support": "pin"})
    out.append({"id": "bracket-top", "bone": "frame", "x": BRK_TOP[0], "y": BRK_TOP[1], "z": 0, "kind": "contact", "title": T("Top pair of mounting brackets on the upper batten (roller across the roof plane)", "Oberes Montagewinkelpaar auf der oberen Latte (Rolle quer zur Dachebene)"), "support": "roller", "normalDeg": 90 - ROOF})
    return out


def kn(f, de=False):
    """🔤️ A force in kN with three decimals in the reader's number format."""
    text = f"{f / 1000:.3f}"
    return text.replace(".", ",") if de else text


def point(lid, title, bone, loc, fx, fy, kind="carried", ref="action-reaction"):
    """🧲️ A point load at a bone-local point, in world newtons."""
    return {"id": lid, "kind": kind, "title": title, "bone": bone, "x": R(loc[0]), "y": R(loc[1]), "z": 0, "fxN": R(fx, 3), "fyN": R(fy, 3), "source": "authored-estimate", "reference": ref}


def leaning():
    """⚖️ Hand statics of the leaning window: the rest pushes square to the window plane at the head, the deck carries the rest of the weight and the cleat the thrust."""
    w = WINDOW_KG * G
    arm = -(WIN_COM[0] * UX - WIN_COM[1] * UY)
    n2 = w * arm / P_HEAD[0]
    nx, ny = n2 * UY, -n2 * UX
    return w, n2, nx, ny


def yard_carries():
    """🌍️ The yard floor carrying the pallet with its rest when the window is away, as the ground reaction under their common centre of mass."""
    f = (MASS["pallet"] + MASS["rest"]) * G
    xc = (MASS["pallet"] * COM["pallet"][0] + MASS["rest"] * COM["rest"][0]) / (MASS["pallet"] + MASS["rest"])
    return point("yard-under-pallet", T(f"Yard floor carries the pallet with its rest, {kn(f)} kN", f"Lagerboden trägt die Palette mit ihrem Lehnbock, {kn(f, True)} kN"), "pallet", (xc, 0.0), 0, f)


def stored_loads():
    """📦️ The contact pairs of the leaning window: foot on the deck, head against the rest."""
    w, n2, nx, ny = leaning()
    foot = world("frame", 0.0, 0.0)
    head = world("frame", *P_HEAD)
    return [
        point("foot-on-deck-up", T(f"Deck and cleat hold the window foot: {kn(w - ny)} kN up, {kn(nx)} kN against the thrust", f"Deck und Anschlagleiste halten den Fensterfuß: {kn(w - ny, True)} kN nach oben, {kn(nx, True)} kN gegen den Schub"), "frame", (0.0, 0.0), -nx, w - ny),
        point("foot-on-deck-down", T(f"Window foot presses on the deck board, {kn(w - ny)} kN", f"Fensterfuß drückt auf das Deckbrett, {kn(w - ny, True)} kN"), "pallet", foot, nx, -(w - ny)),
        point("head-on-rest-up", T(f"Rest posts push the frame head square to the window plane, {kn(n2)} kN", f"Lehnpfosten stützen das Rahmenoberteil rechtwinklig zur Fensterebene, {kn(n2, True)} kN"), "frame", P_HEAD, nx, ny),
        point("head-on-rest-down", T(f"Frame head leans on the rest posts, {kn(n2)} kN", f"Rahmenoberteil lehnt an den Lehnpfosten, {kn(n2, True)} kN"), "rest", (head[0], head[1] - DECK), -nx, -ny),
    ]


WIND_V = (math.cos(math.radians(ROOF_ANGLE + 90)), math.sin(math.radians(ROOF_ANGLE + 90)))


def wind_load():
    """🌬️ Wind pressure square to the roof plane, as a line load along the frame."""
    return {"id": "wind-pressure", "kind": "wind", "title": T(f"Wind pressure 0.68 kN/m2 on the 0.78 m wide window: {WIND:.0f} N/m square to the roof plane", f"Winddruck 0,68 kN/m2 auf das 0,78 m breite Fenster: {WIND:.0f} N/m rechtwinklig zur Dachebene"), "fxN": 0, "fyN": 0, "distributed": {"bone": "frame", "fromM": 0, "toM": WIN_H, "wxNPerM": R(WIND * WIND_V[0], 2), "wyNPerM": R(WIND * WIND_V[1], 2)}, "source": "literature", "reference": "en-1991-1-4"}


REGIONS = [R_GLS, R_TIM, R_ALU, R_FIT, R_BAR, R_PAL, R_RST]


def poses():
    """🧍️ Stored, lifted, reinstalled and reinstalled with the sash pivoted open, each with exhaustive thermal bindings."""
    yard = {R_GLS: {"exposedFraction": 1, "sunlitFraction": 0.75}, R_TIM: {"exposedFraction": 0.9, "sunlitFraction": 0.15}, R_ALU: {"exposedFraction": 0.95, "sunlitFraction": 0.7}, R_FIT: {"exposedFraction": 0.8, "sunlitFraction": 0.3}, R_BAR: {"exposedFraction": 1, "sunlitFraction": 0.05}, R_PAL: {"exposedFraction": 0.85, "sunlitFraction": 0.3}, R_RST: {"exposedFraction": 0.9, "sunlitFraction": 0.25}}
    carried = dict(yard)
    carried.update({R_TIM: {"exposedFraction": 0.95, "sunlitFraction": 0.3}, R_PAL: {"exposedFraction": 0.9, "sunlitFraction": 0.45}, R_RST: {"exposedFraction": 1, "sunlitFraction": 0.5}})
    built = dict(carried)
    built.update({R_GLS: {"exposedFraction": 1, "sunlitFraction": 0.9}, R_TIM: {"exposedFraction": 0.45, "sunlitFraction": 0.1, "contact": {"fraction": 0.55, "tempC": 20}}, R_ALU: {"exposedFraction": 0.85, "sunlitFraction": 0.9, "contact": {"fraction": 0.15, "tempC": 14}}, R_FIT: {"exposedFraction": 0.2, "sunlitFraction": 0, "contact": {"fraction": 0.8, "tempC": 16}}, R_BAR: {"exposedFraction": 1, "sunlitFraction": 0.2}})
    opened = dict(built)
    opened.update({R_GLS: {"exposedFraction": 1, "sunlitFraction": 0.7}, R_TIM: {"exposedFraction": 0.6, "sunlitFraction": 0.25, "contact": {"fraction": 0.4, "tempC": 20}}})
    b_lift = {"hoist": {"dy": LIFT[1]}, "travel": {"dx": LIFT[0]}, "frame": {"angleDeg": -LEAN}}
    b_set = {"hoist": {"dy": SET[1]}, "travel": {"dx": SET[0]}, "frame": {"angleDeg": ROOF_ANGLE - REST_ANGLE}}
    out = [
        {"id": "stored", "title": T("Stored on the pallet against the rest", "Auf der Palette am Lehnbock gelagert"), "description": T("The window stands on its bottom edge on the pallet deck and leans 12 degrees back with its room side against the two posts of the timber rest, the weather side with glass, covers and hood facing out; a cleat nailed to the deck stops the foot.", "Das Fenster steht auf seiner Unterkante auf dem Palettendeck und lehnt 12 Grad nach hinten mit der Raumseite an den zwei Pfosten des Lehnbocks, die Wetterseite mit Glas, Abdeckblechen und Haube nach außen; eine aufs Deck genagelte Leiste hält den Fuß."), "bones": {}, "ground": "authored", "contacts": ["skid-1", "skid-2", "skid-3"], "thermal": {"regions": yard, "emitters": {}}, "loads": stored_loads()},
        {"id": "lifted", "title": T("Carried by two people", "Von zwei Personen getragen"), "description": T("Tipped upright off the rest and carried 0.25 m above the deck by two people, each with one hand high and one low on a jamb; pallet, rest and cleat stay in the yard.", "Vom Lehnbock aufgerichtet und von zwei Personen 0,25 m über dem Deck getragen, jede mit einer Hand oben und einer unten am Rahmenschenkel; Palette, Lehnbock und Leiste bleiben im Lager."), "bones": b_lift, "ground": "authored", "contacts": ["grip-upper", "grip-lower"], "thermal": {"regions": carried, "emitters": {}}, "loads": [yard_carries()]},
        {"id": "reinstalled", "title": T("Reinstalled in a 40 degree roof, closed", "In ein 40-Grad-Dach wieder eingebaut, geschlossen"), "description": T("The frame lies in the plane of a 40 degree roof, its bottom edge 1.0 m above the attic floor, screwed with its four brackets to the installation battens; the sash is closed and the wind presses on glass and covers.", "Der Blendrahmen liegt in der Ebene eines 40 Grad geneigten Dachs, seine Unterkante 1,0 m über dem Dachgeschossboden, mit seinen vier Winkeln auf die Montagelatten geschraubt; der Flügel ist geschlossen, der Wind drückt auf Glas und Abdeckbleche."), "bones": b_set, "ground": "authored", "contacts": ["bracket-bottom", "bracket-top"], "thermal": {"regions": built, "emitters": {}}, "loads": [wind_load(), yard_carries()]},
        {"id": "reinstalled-open", "title": T("Reinstalled, sash pivoted open", "Wieder eingebaut, Flügel aufgeschwungen"), "description": T("The sash is swung 45 degrees about its centre pivot hinges: the top comes into the room with the control bar, the bottom goes out over the roof; the friction hinges hold it.", "Der Flügel ist 45 Grad um seine Schwingbeschläge gedreht: die Oberkante kommt mit der Griffleiste in den Raum, die Unterkante geht über das Dach hinaus; die Bremsbeschläge halten ihn."), "bones": {**b_set, "sash": {"angleDeg": OPEN}}, "ground": "authored", "contacts": ["bracket-bottom", "bracket-top"], "thermal": {"regions": opened, "emitters": {}}, "loads": [yard_carries()]},
    ]
    for q in out:
        assert set(q["thermal"]["regions"]) == set(REGIONS)
    return out


def clips():
    """🎞️ The lift off the rest, the opening cycle in the roof and a wind gust on the closed window."""
    skids = lambda a, b: [{"anchor": f"skid-{k}", "fromS": a, "toS": b} for k in (1, 2, 3)]
    roof = lambda b: [{"anchor": "bracket-bottom", "fromS": 0, "toS": b}, {"anchor": "bracket-top", "fromS": 0, "toS": b}]
    lift = {"id": "lift", "title": T("Lift off the rest", "Vom Lehnbock heben"), "description": T("Two people tip the window upright off the rest, take it at the jambs and carry it 0.25 m up and 0.35 m forward over the cleat.", "Zwei Personen richten das Fenster vom Lehnbock auf, fassen es an den Rahmenschenkeln und tragen es 0,25 m hoch und 0,35 m nach vorn über die Leiste."), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth", "bones": {"frame": {"angleDeg": -LEAN}}}, {"t": 3, "pose": "stored", "ease": "smooth", "bones": {"frame": {"angleDeg": -LEAN}}}, {"t": 6, "pose": "lifted", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}],
            "contacts": skids(0, 6) + [{"anchor": "grip-upper", "fromS": 3, "toS": 8}, {"anchor": "grip-lower", "fromS": 3, "toS": 8}],
            "phases": [{"id": "tip-upright", "fromS": 0, "toS": 2, "title": T("Tipped upright off the rest", "Vom Lehnbock aufgerichtet")}, {"id": "grip", "fromS": 2, "toS": 3, "title": T("Hands on the jambs", "Hände an den Rahmenschenkeln")}, {"id": "lift", "fromS": 3, "toS": 6, "title": T("Lifted over the cleat", "Über die Leiste gehoben")}, {"id": "hold", "fromS": 6, "toS": 8, "title": T("Hold", "Halten")}],
            "events": [{"t": 3, "kind": "contact-on", "title": T("Carriers take the weight", "Träger übernehmen das Gewicht"), "target": "grip-upper"}, {"t": 6, "kind": "contact-off", "title": T("Pallet and rest stay behind", "Palette und Lehnbock bleiben zurück"), "target": "skid-2"}], "tracks": []}
    swing = {"id": "open-close", "title": T("Pivot open and close", "Aufschwingen und schließen"), "description": T("In the roof the sash swings 45 degrees open on its friction hinges, stays open for airing and is pulled shut by the control bar; no wind during the cycle.", "Im Dach schwingt der Flügel in seinen Bremsbeschlägen 45 Grad auf, bleibt zum Lüften offen und wird an der Griffleiste wieder zugezogen; kein Wind während des Ablaufs."), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
             "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 3, "pose": "reinstalled-open", "ease": "smooth"}, {"t": 5, "pose": "reinstalled-open", "ease": "smooth"}, {"t": 8, "pose": "reinstalled", "ease": "smooth"}],
             "contacts": roof(8),
             "phases": [{"id": "open", "fromS": 0, "toS": 3, "title": T("Swinging open", "Aufschwingen")}, {"id": "airing", "fromS": 3, "toS": 5, "title": T("Open for airing", "Zum Lüften offen")}, {"id": "close", "fromS": 5, "toS": 8, "title": T("Closing", "Schließen")}],
             "events": [{"t": 3, "kind": "motion", "title": T("Friction hinges hold at 45 degrees", "Bremsbeschläge halten bei 45 Grad")}, {"t": 8, "kind": "motion", "title": T("Catch engaged", "Verschluss eingerastet")}],
             "tracks": [{"target": "load:wind-pressure", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 8, "v": 0}]}]}
    gust = {"id": "wind-gust", "title": T("Wind gust on the closed window", "Windböe auf das geschlossene Fenster"), "description": T("A gust raises the wind pressure on the closed window from a third to the full 0.68 kN/m2 and lets it fall again; the brackets carry it into the battens.", "Eine Böe hebt den Winddruck auf das geschlossene Fenster von einem Drittel auf die vollen 0,68 kN/m2 und lässt ihn wieder abfallen; die Winkel leiten ihn in die Latten."), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "reinstalled", "ease": "linear"}, {"t": 6, "pose": "reinstalled", "ease": "linear"}],
            "contacts": roof(6),
            "phases": [{"id": "rise", "fromS": 0, "toS": 2.5, "title": T("Gust rising", "Böe nimmt zu")}, {"id": "peak", "fromS": 2.5, "toS": 3.5, "title": T("Peak pressure", "Spitzendruck")}, {"id": "fall", "fromS": 3.5, "toS": 6, "title": T("Gust falling", "Böe klingt ab")}],
            "events": [{"t": 2.5, "kind": "load-on", "title": T("Peak of the gust", "Spitze der Böe"), "target": "wind-pressure"}],
            "tracks": [{"target": "load:wind-pressure", "ease": "smooth", "keys": [{"t": 0, "v": 0.33}, {"t": 2.5, "v": 1}, {"t": 3.5, "v": 1}, {"t": 6, "v": 0.33}]}]}
    return [lift, swing, gust]


def depth_key(part, view):
    """🔢️ How near a part is to the viewer of a view (larger is nearer): the elevation looks from the right (-z), the front from ahead (+x), the plan from above."""
    c = part.corners()
    if view == "elevation":
        return -min(q[2] for q in c)
    if view == "front":
        return max(q[0] for q in c)
    return max(q[1] for q in c)


def stroke(sid, bone, role, region, pts, tone=0.25):
    """➖️ An open detail, texture or glazing stroke."""
    return {"id": sid, "bone": bone, "role": role, "z": 900, "filled": False, "tone": tone, "region": region, "kind": "poly", "points": [[R(x), R(y)] for x, y in pts], "closed": False}


def face(bone, u, v, z):
    """🪞️ A point on a window face as a rest-pose front-view point (lateral, height)."""
    return z, world(bone, u, v)[1]


def details(scale):
    """🔍️ Strokes on top of the filled parts: arrises, staples, the worn grip, scratches, reflections and nail rows, per view."""
    el, fr, pl = [], [], []
    if scale == 50:
        el.append(stroke("jamb-arris", "frame", "detail", R_TIM, [(0.0, -0.012), (WIN_H, -0.012)], 0.35))
        for k, u in enumerate((0.3, 0.42, 0.56, 0.71, 0.88)):
            el.append(stroke(f"collar-staple-{k + 1}", "frame", "texture", R_TIM, [(u, -0.036), (u + 0.02, -0.036)], 0.2))
        el.append(stroke("collar-shred", "frame", "texture", R_TIM, [(0.96, -0.03), (1.0, -0.018), (1.03, -0.03), (1.06, -0.012)], 0.3))
        el.append(stroke("flashing-cut", "frame", "detail", R_ALU, [(0.25, -0.105), (0.262, -0.08), (0.25, -0.055)], 0.2))
        for k, x in enumerate((0.05, 0.4, 0.75)):
            el.append(stroke(f"block-grain-{k + 1}", "pallet", "texture", R_PAL, [(x - 0.03, 0.04), (x + 0.03, 0.04)], 0.4))
            el.append(stroke(f"block-grain-{k + 4}", "pallet", "texture", R_PAL, [(x - 0.02, 0.07), (x + 0.035, 0.07)], 0.4))
        el.append(stroke("post-nail-row", "rest", "texture", R_RST, [lean(0.97, 0.035), lean(1.03, 0.035)], 0.25))
        fr.append(stroke("glass-reflection-1", "sash", "glazing", R_GLS, [face("sash", 0.16, -0.024, -0.2), face("sash", 0.4, -0.024, -0.04)], 0.6))
        fr.append(stroke("glass-reflection-2", "sash", "glazing", R_GLS, [face("sash", 0.08, -0.024, -0.14), face("sash", 0.24, -0.024, -0.035)], 0.6))
        fr.append(stroke("dirt-run-1", "sash", "texture", R_GLS, [face("sash", -0.3, -0.024, 0.12), face("sash", -0.47, -0.024, 0.125)], 0.45))
        fr.append(stroke("dirt-run-2", "sash", "texture", R_GLS, [face("sash", -0.36, -0.024, 0.19), face("sash", -0.48, -0.024, 0.186)], 0.45))
        fr.append(stroke("cover-scratch", "frame", "texture", R_ALU, [face("frame", 0.52, -0.117, -0.385), face("frame", 0.6, -0.117, -0.352), face("frame", 0.66, -0.117, -0.36)], 0.2))
        fr.append(stroke("hood-dent-crease", "frame", "detail", R_ALU, [face("frame", 1.075, -0.12, 0.27), face("frame", 1.175, -0.124, 0.3)], 0.2))
        for k, z in enumerate((-0.5275, 0.0, 0.5275)):
            pl.append(stroke(f"deck-nails-{k + 1}", "pallet", "texture", R_PAL, [(0.04, z), (0.1, z)], 0.3))
            pl.append(stroke(f"deck-nails-{k + 4}", "pallet", "texture", R_PAL, [(0.7, z), (0.76, z)], 0.3))
        pl.append(stroke("deck-break", "pallet", "detail", R_PAL, [(0.8, 0.52), (0.77, 0.545), (0.775, 0.57), (0.74, 0.6)], 0.2))
    if scale == 100:
        el.append(stroke("jamb-arris", "frame", "detail", R_TIM, [(0.0, -0.015), (WIN_H, -0.015)], 0.35))
        fr.append(stroke("glass-reflection", "sash", "glazing", R_GLS, [face("sash", 0.12, -0.024, -0.19), face("sash", 0.38, -0.024, -0.03)], 0.6))
        fr.append(stroke("hood-dent-crease", "frame", "detail", R_ALU, [face("frame", 1.08, -0.126, 0.27), face("frame", 1.17, -0.126, 0.3)], 0.25))
    if scale == 200:
        fr.append(stroke("glass-reflection", "sash", "glazing", R_GLS, [face("sash", 0.1, -0.024, -0.18), face("sash", 0.36, -0.024, -0.02)], 0.6))
    return el, fr, pl


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

DECISIONS = {
    50: {
        "silhouette": T("Side elevation, 16 x 26.5 mm on paper: the pallet seen on its 800 mm side with bottom boards, blocks, stringer and five deck boards, the window as a 117 mm strip leaning 12 degrees with the hood on top, behind it the leaning post, the brace and the base batten of the rest, in front of its foot the cleat. Front: the weather face with frame covers, sash covers, the glass, the hood with its dented left end, the four bracket feet and the two flashing remnants. Plan: deck boards with the broken corner, the rest and the window from above.", "Seitenansicht, 16 x 26,5 mm auf Papier: die Palette von ihrer 800-mm-Seite mit Bodenbrettern, Klötzen, Querbrett und fünf Deckbrettern, das Fenster als 117 mm starker, 12 Grad geneigter Streifen mit der Haube obenauf, dahinter Lehnpfosten, Strebe und Fußlatte des Lehnbocks, vor seinem Fuß die Anschlagleiste. Vorderansicht: die Wetterseite mit Rahmenabdeckungen, Flügelabdeckungen, dem Glas, der Haube mit ihrem eingedrückten linken Ende, den vier Winkelfüßen und den zwei Eindeckrahmenresten. Grundriss: Deckbretter mit der abgebrochenen Ecke, Lehnbock und Fenster von oben."),
        "retained": T("Frame 780 x 1180 mm of 32 x 105 mm pine, sash 700 x 1100 mm of 50 x 56 mm stiles and 60 mm rails, insulating glass 4-16-4 of 630 x 1010 mm with both panes and the spacer, 12 mm aluminium covers on frame and sash, the hood, the 8 mm sill cover, pivot hinges of 60 mm, control bar with its flap on the top rail, four 3 mm mounting brackets, two cut flashing remnants of 1 mm sheet; every board and block of the 800 x 1200 mm pallet; posts 45 x 70, braces and bases 45 x 45, two 22 x 100 mm rails and the cleat of the rest.", "Blendrahmen 780 x 1180 mm aus Kiefer 32 x 105 mm, Flügel 700 x 1100 mm mit Schenkeln 50 x 56 mm und 60 mm breiten Querhölzern, Isolierglas 4-16-4 von 630 x 1010 mm mit beiden Scheiben und dem Abstandhalter, 12 mm starke Aluminiumabdeckungen auf Rahmen und Flügel, die Haube, die 8 mm starke Sohlabdeckung, Schwingbeschläge von 60 mm, Griffleiste mit Lüftungsklappe am oberen Querholz, vier 3 mm starke Montagewinkel, zwei abgeschnittene Eindeckrahmenreste aus 1-mm-Blech; jedes Brett und jeder Klotz der Palette 800 x 1200 mm; Pfosten 45 x 70, Streben und Fußlatten 45 x 45, zwei Riegel 22 x 100 mm und die Anschlagleiste des Lehnbocks."),
        "merged": T("The bent cover sections are their closed 12 mm envelopes; hinge plates and friction barrel are one disc; the control bar is a flap and an octagonal bar.", "Die gekanteten Abdeckprofile sind ihre geschlossenen 12-mm-Hüllen; Beschlagplatten und Bremstrommel sind eine Scheibe; die Griffleiste ist eine Klappe und ein achteckiger Stab."),
        "omitted": T("Gaskets, glazing tape, screws, the catch plate, the drainage gutters inside the covers and the ventilation filter; the underlay collar survives only as staples and a shred drawn as texture.", "Dichtungen, Vorlegeband, Schrauben, das Schließblech, die Wasserrinnen in den Abdeckungen und der Lüftungsfilter; die Anschlussschürze der Unterspannbahn bleibt nur als Klammern und ein Fetzen in Texturstrichen."),
        "thinElements": T("Brackets (3 mm) and flashing remnants (1 mm) are filled shapes at their true gauge under the 0.35 mm outline; both glass panes are 4 mm.", "Winkel (3 mm) und Eindeckrahmenreste (1 mm) sind gefüllte Formen in wahrer Blechstärke unter der 0,35-mm-Kontur; beide Glasscheiben sind 4 mm stark."),
        "hatching": T("No hatch; tones separate grey aluminium, yellowed pine, glass, zinc-plated steel and weathered softwood.", "Keine Schraffur; Tonwerte trennen graues Aluminium, vergilbte Kiefer, Glas, verzinkten Stahl und vergrautes Nadelholz."),
        "styles": T("Outline 0.35 mm, detail 0.18 mm, texture 0.1 mm, glazing 0.13 mm.", "Kontur 0,35 mm, Detail 0,18 mm, Textur 0,1 mm, Verglasung 0,13 mm."),
        "overlays": T("Every part is a swept solid in front and plan, so the leaning, upright, roof and opened states are true projections; reflections, dirt runs, the scratch and the dent crease are strokes on the rest pose.", "Jedes Teil ist in Vorderansicht und Grundriss ein geschobener Körper, so sind die lehnende, aufrechte, eingebaute und geöffnete Lage echte Projektionen; Spiegelungen, Schmutzläufer, der Kratzer und die Knickkante der Delle sind Striche auf der Ruhelage."),
    },
    100: {
        "silhouette": T("8 x 13 mm on paper: pallet with its boards and blocks, the leaning window with a box hood, the A of the rest behind it. Front: frame and sash covers around the glass, hood, bracket feet and the two flashing strips.", "8 x 13 mm auf Papier: Palette mit Brettern und Klötzen, das lehnende Fenster mit kastenförmiger Haube, dahinter das A des Lehnbocks. Vorderansicht: Rahmen- und Flügelabdeckungen um das Glas, Haube, Winkelfüße und die zwei Eindeckrahmenstreifen."),
        "retained": T("Frame and sash timbers at their sections, covers on both, the glass unit, hinges, control bar, bracket feet, both flashing remnants; all boards of the pallet; the whole rest.", "Rahmen- und Flügelhölzer in ihren Querschnitten, Abdeckungen auf beiden, die Glaseinheit, Beschläge, Griffleiste, Winkelfüße, beide Eindeckrahmenreste; alle Bretter der Palette; der ganze Lehnbock."),
        "merged": T("The two panes and the spacer are one 24 mm glass unit; the sill cover is part of the frame sill; the control bar is one 32 x 40 mm bar; covers are drawn 16 mm instead of 12 mm.", "Die zwei Scheiben und der Abstandhalter sind eine 24 mm starke Glaseinheit; die Sohlabdeckung ist Teil des Rahmenunterteils; die Griffleiste ist ein Stab 32 x 40 mm; die Abdeckungen sind 16 statt 12 mm stark gezeichnet."),
        "omitted": T("Flashing legs lying on the jamb sides, the dent as a form, board chamfers, the broken deck corner, staples and dirt.", "Die an den Rahmenseiten anliegenden Schenkel der Eindeckrahmenreste, die Delle als Form, Brettfasen, die abgebrochene Deckecke, Klammern und Schmutz."),
        "thinElements": T("Bracket feet (3 mm) and flashing strips (1 mm) keep their gauge as filled shapes under the 0.25 mm outline.", "Winkelfüße (3 mm) und Eindeckrahmenstreifen (1 mm) behalten ihre Blechstärke als gefüllte Formen unter der 0,25-mm-Kontur."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.25 mm, detail 0.13 mm, glazing 0.1 mm.", "Kontur 0,25 mm, Detail 0,13 mm, Verglasung 0,1 mm."),
        "overlays": T("Swept solids in front and plan; one reflection stroke and the dent crease.", "Geschobene Körper in Vorderansicht und Grundriss; ein Spiegelungsstrich und die Knickkante der Delle."),
    },
    200: {
        "silhouette": T("4 x 6.6 mm on paper: deck plate on three skids, the leaning window with its hood, post, brace and base of the rest, the cleat. Front: frame, sash and glass.", "4 x 6,6 mm auf Papier: Deckplatte auf drei Kufen, das lehnende Fenster mit Haube, Pfosten, Strebe und Fußlatte des Lehnbocks, die Anschlagleiste. Vorderansicht: Rahmen, Flügel und Glas."),
        "retained": T("Frame members 32 mm wide and 117 mm deep, the hood as a 30 mm box, sash members, the glass unit, the control bar; the rest as two trestles.", "Rahmenhölzer 32 mm breit und 117 mm tief, die Haube als 30-mm-Kasten, Flügelhölzer, die Glaseinheit, die Griffleiste; der Lehnbock als zwei Böcke."),
        "merged": T("Covers are merged into the frame and sash members; stringers and deck boards are one 44 mm deck, bottom boards and blocks three 100 mm skids along the 1200 mm side.", "Die Abdeckungen gehen in Rahmen- und Flügelhölzern auf; Querbretter und Deckbretter sind ein 44 mm starkes Deck, Bodenbretter und Klötze drei 100 mm hohe Kufen entlang der 1200-mm-Seite."),
        "omitted": T("Brackets, flashing remnants and hinges (3 mm, 1 mm and 16 mm), the two rails of the rest, all strokes but one reflection.", "Winkel, Eindeckrahmenreste und Beschläge (3 mm, 1 mm und 16 mm), die zwei Riegel des Lehnbocks, alle Striche außer einer Spiegelung."),
        "thinElements": T("The glass unit keeps its 24 mm as a declared sheet under a 0.15 mm line; the 32 mm control bar is outlined with 0.2 mm so that it prints where the sash hides most of it.", "Die Glaseinheit behält ihre 24 mm als ausgewiesene Platte unter einer 0,15-mm-Linie; die 32 mm starke Griffleiste ist mit 0,2 mm umrissen, damit sie druckt, wo der Flügel sie größtenteils verdeckt."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.18 mm, glazing 0.1 mm.", "Kontur 0,18 mm, Verglasung 0,1 mm."),
        "overlays": T("Swept solids in front and plan.", "Geschobene Körper in Vorderansicht und Grundriss."),
    },
    500: {
        "silhouette": T("1.6 x 2.65 mm on paper: one pallet block, the window as a leaning slab of four frame members around a glazed panel, two A-trestles behind it.", "1,6 x 2,65 mm auf Papier: ein Palettenblock, das Fenster als lehnende Platte aus vier Rahmenhölzern um ein verglastes Feld, dahinter zwei A-Böcke."),
        "retained": T("Overall sizes 780 x 1180 x 117 mm, the 12 degree lean, the pallet 800 x 1200 x 144 mm, the A of post and brace.", "Gesamtmaße 780 x 1180 x 117 mm, die Neigung von 12 Grad, die Palette 800 x 1200 x 144 mm, das A aus Pfosten und Strebe."),
        "merged": T("Sash, covers and glass are one 76 mm glazed panel; the head carries the hood and is drawn as aluminium; the pallet is one block.", "Flügel, Abdeckungen und Glas sind ein 76 mm starkes verglastes Feld; das Oberteil trägt die Haube und ist als Aluminium gezeichnet; die Palette ist ein Block."),
        "omitted": T("Base battens, rails and cleat of the rest, brackets, flashing, every stroke.", "Fußlatten, Riegel und Anschlagleiste des Lehnbocks, Winkel, Eindeckrahmen, jeder Strich."),
        "thinElements": T("Widened to the 75 mm feature: frame jambs from 32 mm, head and sill to 100 mm, posts from 45 x 70 mm, braces from 45 mm, hinges and control bar as 75 mm blocks (the bar outlined with 0.2 mm, the sill with 0.16 mm, since the sash hides most of both).", "Auf die kleinste Einzelheit von 75 mm verbreitert: Rahmenschenkel von 32 mm, Ober- und Unterteil auf 100 mm, Pfosten von 45 x 70 mm, Streben von 45 mm, Beschläge und Griffleiste als 75-mm-Blöcke (die Leiste mit 0,2 mm, das Unterteil mit 0,16 mm umrissen, da der Flügel beide größtenteils verdeckt)."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.13 mm.", "Kontur 0,13 mm."),
        "overlays": T("Swept solids in front and plan.", "Geschobene Körper in Vorderansicht und Grundriss."),
    },
}

VOLUME_DECISIONS = {
    50: [T("Body at 1:50 (7.5 mm): 65 prisms. Pallet of three chamfered bottom boards, nine blocks, three stringers and five deck boards, one with a broken corner; the rest of two posts, two braces, two bases, two rails and a cleat; frame of four pine members with 12 mm aluminium covers, a hood with a pressed-in left end and an 8 mm sill cover; two hinge discs; four brackets of two 3 mm sheets each; two flashing remnants of two 1 mm sheets each, the left one cut on the slant; sash of four members with four covers, two 4 mm panes around the hollow spacer ring, flap and octagonal control bar.", "Körper bei 1:50 (7,5 mm): 65 Prismen. Palette aus drei gefasten Bodenbrettern, neun Klötzen, drei Querbrettern und fünf Deckbrettern, eines mit abgebrochener Ecke; Lehnbock aus zwei Pfosten, zwei Streben, zwei Fußlatten, zwei Riegeln und einer Leiste; Blendrahmen aus vier Kiefernhölzern mit 12 mm starken Aluminiumabdeckungen, einer Haube mit eingedrücktem linkem Ende und einer 8 mm starken Sohlabdeckung; zwei Beschlagscheiben; vier Winkel aus je zwei 3-mm-Blechen; zwei Eindeckrahmenreste aus je zwei 1-mm-Blechen, der linke schräg abgeschnitten; Flügel aus vier Hölzern mit vier Abdeckungen, zwei 4-mm-Scheiben um den hohlen Abstandhalterring, Klappe und achteckige Griffleiste."),
         T("Thermal: every exposed part by reference in its region; the insulating glass as three shells (inner pane, 16 mm cavity, outer pane) of which only the weather face of the outer pane counts as area. Structure: frame, sash, pallet and rest members by reference, the two hinge discs as joints of the sash.", "Thermik: jedes freiliegende Teil als Verweis in seiner Region; das Isolierglas als drei Schalen (innere Scheibe, 16 mm Zwischenraum, äußere Scheibe), von denen nur die Wetterseite der äußeren Scheibe als Fläche zählt. Tragwerk: Rahmen-, Flügel-, Paletten- und Lehnbockhölzer als Verweise, die zwei Beschlagscheiben als Gelenke des Flügels.")],
    100: [T("Body at 1:100 (15 mm): 58 prisms. Plain pallet boards, covers at 16 mm, a box hood, the glass unit as one 24 mm pane, octagonal hinge discs, the control bar as one bar, brackets as two 3 mm sheets, flashing as its flat 1 mm gutter strips.", "Körper bei 1:100 (15 mm): 58 Prismen. Glatte Palettenbretter, Abdeckungen mit 16 mm, eine Kastenhaube, die Glaseinheit als eine 24-mm-Scheibe, achteckige Beschlagscheiben, die Griffleiste als ein Stab, Winkel als zwei 3-mm-Bleche, Eindeckrahmen als flache 1-mm-Rinnenstreifen."),
          T("Thermal by reference, the glass as its three shells; structure as at 1:50.", "Thermik als Verweise, das Glas als seine drei Schalen; Tragwerk wie bei 1:50.")],
    200: [T("Body at 1:200 (30 mm): 24 prisms. A 44 mm deck on three skids; the rest without its 22 mm rails; frame jambs with their covers merged to 117 mm, head, sill, a 30 mm hood; four sash members, the 24 mm glass unit as a declared sheet, the control bar.", "Körper bei 1:200 (30 mm): 24 Prismen. Ein 44 mm starkes Deck auf drei Kufen; der Lehnbock ohne seine 22-mm-Riegel; Rahmenschenkel mit eingerechneten Abdeckungen von 117 mm, Oberteil, Unterteil, eine 30-mm-Haube; vier Flügelhölzer, die 24 mm starke Glaseinheit als ausgewiesene Platte, die Griffleiste."),
          T("Thermal by reference, the glass as its three shells; the fittings are two 30 mm hinge blocks in the jamb gap, which are also the joints of the structure.", "Thermik als Verweise, das Glas als seine drei Schalen, die Beschläge als zwei 30-mm-Blöcke im Rahmenspalt, die zugleich die Gelenke des Tragwerks sind.")],
    500: [T("Body at 1:500 (75 mm): 13 prisms, already minimal. One pallet block; posts and braces of the rest at 75 mm; frame jambs widened from 32 to 75 mm, sill and head 100 mm, the head with the hood as aluminium; the sash as one 76 mm glazed panel that still pivots, with 75 mm hinge blocks and a 75 mm control bar.", "Körper bei 1:500 (75 mm): 13 Prismen, bereits minimal. Ein Palettenblock; Pfosten und Streben des Lehnbocks mit 75 mm; Rahmenschenkel von 32 auf 75 mm verbreitert, Unter- und Oberteil 100 mm, das Oberteil mit der Haube als Aluminium; der Flügel als ein 76 mm starkes verglastes Feld, das weiterhin schwingt, mit 75-mm-Beschlagblöcken und einer 75-mm-Griffleiste."),
          T("Thermal by reference, the glass as its three shells; structure: pallet block, trestle timbers and frame members by reference, the sash as its two stiles at their true 50 x 56 mm section (slender), the hinge blocks as joints.", "Thermik als Verweise, das Glas als seine drei Schalen; Tragwerk: Palettenblock, Bockhölzer und Rahmenhölzer als Verweise, der Flügel als seine zwei Schenkel im wahren Querschnitt 50 x 56 mm (schlank), die Beschlagblöcke als Gelenke.")],
}


def representation(scale):
    """🗺️ One authored representation: pens, the part shapes ranked by depth per view, the strokes and the decisions of the scale."""
    drawn = [q for q in PARTS[scale] if q.draw and "body" in q.lists]
    geometry = {}
    extra = dict(zip(("elevation", "front", "plan"), details(scale)))
    for view in ("elevation", "front", "plan"):
        ranked = sorted(drawn, key=lambda q: depth_key(q, view))
        geometry[view] = [q.shape(view, k + 1) for k, q in enumerate(ranked)] + extra[view]
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [], "geometry": geometry, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊️ The handcrafted model of a scale: body prisms, thermal references and shells, structure members and joints."""
    body, thermal, structure = [], [], []
    for q in PARTS[scale]:
        in_body = "body" in q.lists
        if in_body:
            body.append(q.solid())
        if "thermal" in q.lists:
            if in_body:
                thermal.append({"id": f"th-{q.id}", "of": q.id, "region": q.region})
            else:
                s = {**q.solid(), "id": q.id if q.id.startswith("th-") else f"th-{q.id}", "region": q.region}
                if q.faces:
                    s["sectionFaces"] = q.faces
                if q.layer:
                    s["layer"] = q.layer
                thermal.append(s)
        if "structure" in q.lists:
            label = {"member": q.member, "part": q.part}
            structure.append({"id": f"st-{q.id}", "of": q.id, **label} if in_body else {**q.solid(), "id": q.id if q.id.startswith("st-") else f"st-{q.id}", **label})
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[scale]}


AREAS = {R_GLS: 0.636, R_TIM: 1.713, R_ALU: 1.131, R_FIT: 0.112, R_BAR: 0.095, R_PAL: 3.099, R_RST: 1.414}


def thermal():
    """🌡️ Seven passive regions with the surface data of used materials; the insulating glass is the one layered region."""
    def reg(rid, title, kind, mat, geom, lc, svf, hc, ref, layers=()):
        return {"id": rid, "title": title, "kind": kind, "model": "passive", "material": mat, "areaM2": AREAS[rid], "characteristicLengthM": lc, "geometry": geom, "skyViewFactor": svf, "layers": list(layers), "heatCapacityJM2K": hc, "source": "authored-estimate", "reference": ref}
    pane = lambda lid, en, de: {"id": lid, "title": T(en, de), "kind": "glass", "material": GLASS, "resistanceM2KW": 0.004, "source": "literature", "thicknessM": 0.004, "heatCapacityJM2K": 7500, "reference": "en-iso-10456"}
    layers = [pane("pane-inner", "Room-side float glass pane 4 mm with the low-e coating", "Raumseitige Floatglasscheibe 4 mm mit der Low-E-Beschichtung"),
              {"id": "cavity", "title": T("16 mm argon cavity, equivalent resistance 0.731 m2K/W (U_g 1.1 W/m2K when new)", "16-mm-Argonzwischenraum, äquivalenter Widerstand 0,731 m²K/W (U_g 1,1 W/m²K im Neuzustand)"), "kind": "air-gap", "material": "glass-unit-cavity", "resistanceM2KW": 0.731, "source": "authored-estimate", "thicknessM": 0.016, "heatCapacityJM2K": 0, "reference": "en-673"},
              pane("pane-outer", "Weather-side toughened glass pane 4 mm", "Wetterseitige Einscheibensicherheitsglasscheibe 4 mm")]
    regions = [
        reg(R_GLS, T("Insulating glass 4-16-4, weather face with dirt runs", "Isolierglas 4-16-4, Wetterseite mit Schmutzläufern"), "glazing", GLASS, "vertical-plate", 1.01, 0.45, 15000, "en-673", layers),
        reg(R_TIM, T("Frame and sash timber, yellowed clear lacquer with water stains", "Rahmen- und Flügelholz, vergilbter Klarlack mit Wasserflecken"), "surface", PINE, "vertical-plate", 0.105, 0.2, 24000, "en-iso-10456"),
        reg(R_ALU, T("Covers, hood and flashing remnants, chalked grey coated aluminium", "Abdeckbleche, Haube und Eindeckrahmenreste, ausgekreidetes grau beschichtetes Aluminium"), "surface", ALU, "vertical-plate", 0.05, 0.45, 2400, "en-1396"),
        reg(R_FIT, T("Pivot hinges and mounting brackets, zinc-plated steel gone dull", "Schwingbeschläge und Montagewinkel, stumpf gewordener verzinkter Stahl"), "surface", STEEL, "vertical-plate", 0.06, 0.2, 10600, "en-iso-10456"),
        reg(R_BAR, T("Control bar, anodised aluminium worn bright at the grip", "Griffleiste, eloxiertes Aluminium, am Griff blank gegriffen"), "surface", BAR, "cylinder", 0.027, 0.1, 9700, "ashrae-2021"),
        reg(R_PAL, T("Pallet boards and blocks, weathered softwood", "Palettenbretter und Klötze, vergrautes Nadelholz"), "surface", PAL, "horizontal-plate-up", 0.8, 0.4, 8300, "en-iso-13786"),
        reg(R_RST, T("Timber rest, weathered softwood", "Lehnbock, vergrautes Nadelholz"), "surface", RST, "vertical-plate", 0.07, 0.3, 17000, "en-iso-13786"),
    ]
    return {"environment": {"airTempC": 18, "meanRadiantTempC": 18, "skyTempC": 6, "groundTempC": 16, "relativeHumidity": 0.6, "windMS": 1.5, "windDirectionDeg": 0, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325}, "referenceEnvironment": "spring-mild-sun", "passengers": [], "operating": [], "regions": regions, "emitters": [],
            "assumptions": [
                T("The window is passive in every pose: a roof window is no device, so its total power is 0 W. In the yard both faces see outdoor air; reinstalled, the room side is bound as contact with the 20 degC room (55 per cent of the timber surface, 40 per cent with the sash open), the brackets lie in the roof construction at 16 degC.", "Das Fenster ist in jeder Pose passiv: ein Dachfenster ist kein Gerät, seine Gesamtleistung ist daher 0 W. Im Lager sehen beide Seiten Außenluft; eingebaut ist die Raumseite als Kontakt mit dem 20 °C warmen Raum gebunden (55 Prozent der Holzoberfläche, 40 Prozent bei offenem Flügel), die Winkel liegen in der Dachkonstruktion bei 16 °C."),
                T("The glazing area is the weather face of the 630 x 1010 mm unit; its three layers carry 0.004 + 0.731 + 0.004 m2K/W, the cavity value being that of a new argon filling with low-e coating (U_g 1.1 W/m2K, EN 673). A unit of this age has lost part of its argon; that is not modelled.", "Die Verglasungsfläche ist die Wetterseite der Einheit 630 x 1010 mm; ihre drei Schichten tragen 0,004 + 0,731 + 0,004 m²K/W, der Wert des Zwischenraums ist der einer neuen Argonfüllung mit Low-E-Beschichtung (U_g 1,1 W/m²K, EN 673). Eine Einheit dieses Alters hat einen Teil ihres Argons verloren; das ist nicht modelliert."),
                T("Used surfaces differ from new ones: the chalked dark grey polyester coating absorbs 0.75 of the sun against about 0.85 when new, the yellowed lacquered pine 0.6 against 0.45 for fresh pine, zinc plating gone dull emits 0.3 against 0.1 bright, the worn anodised bar 0.7; weathered grey softwood absorbs 0.65 (ASHRAE, typical values).", "Gebrauchte Oberflächen unterscheiden sich von neuen: die ausgekreidete dunkelgraue Polyesterbeschichtung absorbiert 0,75 der Sonne gegenüber etwa 0,85 im Neuzustand, die vergilbte lackierte Kiefer 0,6 gegenüber 0,45 für frische Kiefer, stumpf gewordene Verzinkung emittiert 0,3 gegenüber 0,1 blank, die abgegriffene eloxierte Leiste 0,7; vergrautes Nadelholz absorbiert 0,65 (ASHRAE, typische Werte)."),
                T("Heat capacities per area: 1 mm aluminium 2.4 kJ/m2K, 3 mm steel 10.6 kJ/m2K, pine and softwood to an effective depth of half the member (EN ISO 13786), the glass unit 2 x 4 mm of glass.", "Flächenbezogene Wärmekapazitäten: 1 mm Aluminium 2,4 kJ/m²K, 3 mm Stahl 10,6 kJ/m²K, Kiefer und Nadelholz bis in die wirksame Tiefe der halben Bauteildicke (EN ISO 13786), die Glaseinheit 2 x 4 mm Glas."),
            ]}


def materials():
    """🧱️ Yellowed pine, chalked coated aluminium, glass with its cavity and edge seal, dull zinc-plated steel, worn anodised aluminium and weathered softwood."""
    return [
        {"id": PINE, "title": T("Laminated pine, yellowed clear lacquer", "Kiefer lamelliert, vergilbter Klarlack"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_PINE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 1.1e10, "strengthPa": 2.4e7, "source": "literature", "reference": "en-338"},
        {"id": ALU, "title": T("Aluminium sheet 1 mm, grey polyester coating, chalked", "Aluminiumblech 1 mm, graue Polyesterbeschichtung, ausgekreidet"), "emissivity": 0.88, "solarAbsorptivity": 0.75, "densityKgM3": RHO_ALU, "conductivityWmK": 160, "specificHeatJKgK": 880, "elasticModulusPa": 7.0e10, "strengthPa": 1.2e8, "source": "authored-estimate", "reference": "en-1396"},
        {"id": GLASS, "title": T("Soda-lime glass 4 mm of the insulating unit", "Kalk-Natron-Glas 4 mm der Isolierglaseinheit"), "emissivity": 0.837, "solarAbsorptivity": 0.1, "densityKgM3": RHO_GLASS, "conductivityWmK": 1.0, "specificHeatJKgK": 750, "elasticModulusPa": 7.0e10, "strengthPa": 4.5e7, "source": "literature", "reference": "en-572-1"},
        {"id": "glass-unit-cavity", "title": T("16 mm argon cavity with low-e coating (equivalent)", "16-mm-Argonzwischenraum mit Low-E-Beschichtung (äquivalent)"), "emissivity": 0.84, "solarAbsorptivity": 0.1, "conductivityWmK": 0.022, "source": "authored-estimate", "reference": "en-673"},
        {"id": "edge-seal", "title": T("Aluminium spacer with butyl and polysulfide edge seal", "Aluminium-Abstandhalter mit Butyl- und Polysulfid-Randverbund"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": 1300, "conductivityWmK": 0.4, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "en-1279-1"},
        {"id": STEEL, "title": T("Steel, zinc-plated, gone dull", "Stahl, verzinkt, stumpf geworden"), "emissivity": 0.3, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "literature", "reference": "en-iso-10456"},
        {"id": BAR, "title": T("Anodised aluminium, worn bright at the grip", "Eloxiertes Aluminium, am Griff blank gegriffen"), "emissivity": 0.7, "solarAbsorptivity": 0.4, "densityKgM3": RHO_ALU, "conductivityWmK": 160, "specificHeatJKgK": 880, "source": "authored-estimate", "reference": "ashrae-2021"},
        {"id": PAL, "title": T("Softwood, weathered grey (pine, spruce)", "Nadelholz, vergraut (Kiefer, Fichte)"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_PALLET, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 1.1e10, "strengthPa": 2.4e7, "source": "literature", "reference": "en-338"},
    ]


REFERENCES = [
    ("roof-window-typical", "Manufacturer-typical data of centre-pivot timber roof windows of the 1990s and 2000s in the common size 78 x 118 cm (frame outside 780 x 1180 mm, installation pitch 15 to 90 degrees, laminated lacquered pine, aluminium covers, insulating glass 4-16-4, mass about 28 to 36 kg, control bar on the top sash rail, friction pivot hinges at mid height, four mounting brackets); every section and mass here is an authored estimate within those data."),
    ("en-14351-1", "EN 14351-1:2006+A2:2016 Windows and doors, product standard, performance characteristics: roof windows, resistance to wind load, classification by EN 12210."),
    ("en-1279-1", "EN 1279-1:2018 Glass in building, insulating glass units: generalities, system description, edge seal of spacer, primary and secondary sealant."),
    ("en-673", "EN 673:2011 Glass in building, determination of thermal transmittance (U value), calculation method: corrected emissivity of uncoated soda-lime glass 0.837; 4-16-4 with low-e coating and 90 per cent argon U_g 1.1 W/m2K."),
    ("en-572-1", "EN 572-1:2012+A1:2016 Glass in building, basic soda-lime silicate glass products: density 2500 kg/m3, Young's modulus 70 GPa, characteristic bending strength 45 MPa."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, hygrothermal properties: soda-lime glass 1.0 W/mK and 750 J/kgK, softwood 0.13 W/mK and 1600 J/kgK, steel 50 W/mK and 450 J/kgK, aluminium alloys 160 W/mK and 880 J/kgK."),
    ("en-iso-13786", "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth; half of it, capped by the half thickness, is the effective storage depth."),
    ("en-338", "EN 338:2016 Structural timber, strength classes: C24 E0,mean 11 GPa, fm,k 24 MPa, mean density 420 kg/m3; 520 kg/m3 used for laminated pine window scantlings at 12 per cent moisture, 470 kg/m3 for weathered pallet softwood at about 18 per cent."),
    ("en-1396", "EN 1396:2015 Aluminium and aluminium alloys, coil coated sheet and strip for general applications: polyester coatings on 0.7 to 1.2 mm sheet (the covers and flashings of roof windows)."),
    ("en-13698-1", "EN 13698-1:2003 Pallet production specification, construction specification for 800 x 1200 mm flat wooden pallets: bottom boards 100, 145, 100 x 22 mm, nine blocks 78 mm high, three stringer boards 145 x 22 mm, five top boards 145, 100, 145, 100, 145 x 22 mm, overall height 144 mm."),
    ("en-1991-1-4", "EN 1991-1-4:2005+A1:2010 Actions on structures, wind actions: duopitch roof of 40 degrees, zone H, c_pe about +0.55 with c_pi -0.3; with a peak velocity pressure of 0.80 kN/m2 the net pressure is 0.68 kN/m2 (authored choice of site)."),
    ("ashrae-2021", "ASHRAE Handbook Fundamentals (2021), chapter 33: emissivity and solar absorptance of building materials, typical values for glass, paints, anodised and galvanised metal and weathered timber."),
    ("action-reaction", "Newton's third law as used here: where the window rests on the pallet or leans on the rest the contact force is written as an equal and opposite pair of loads, and the pallet left behind receives its ground reaction; the archive's rigid-body solver then cuts every member along its own supports."),
]

TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("used", "used", "gebraucht"), ("window", "window", "Fenster"), ("roof-window", "roof window", "Dachfenster"), ("centre-pivot", "centre pivot", "Schwingflügel"), ("roof", "roof", "Dach"), ("timber", "timber", "Holz"), ("pine", "pine", "Kiefer"), ("aluminium", "aluminium", "Aluminium"), ("glass", "glass", "Glas"), ("insulating-glass", "insulating glass", "Isolierglas"), ("glazing", "glazing", "Verglasung"), ("flashing", "flashing", "Eindeckrahmen"), ("opening", "opening", "Öffnung"), ("pallet", "pallet", "Palette"), ("steel", "steel", "Stahl")]


def dimensions():
    """📏️ The envelope of the stored pose and the total mass."""
    c = [q for part in PARTS[50] if "body" in part.lists for q in part.corners()]
    ext = lambda i: max(q[i] for q in c) - min(q[i] for q in c)
    return {"heightM": R(ext(1), 3), "widthM": R(ext(0), 3), "depthM": R(ext(2), 3), "massKg": R(sum(R(m, 3) for m in MASS.values()), 2)}


def summary():
    """📝️ Title, summary, tags and provenance."""
    kg = f"{WINDOW_KG:.0f}"
    return {
        "title": T("Reclaimed Roof Window", "Gebrauchtes Dachfenster"),
        "summary": T(f"A centre-pivot roof window 78 x 118 cm of lacquered pine with grey aluminium covers and insulating glass 4-16-4, taken out of a roof: the four mounting brackets are still screwed to the jambs, two cut remnants of the flashing hang on its sides, the hood is dented at one end and the control bar is worn bright. Its {kg} kg stand on a pallet and lean against a nailed timber rest, are carried off by two people and are set again into a 40 degree roof, closed under wind and pivoted open.", f"Ein Schwingfenster 78 x 118 cm aus lackierter Kiefer mit grauen Aluminiumabdeckungen und Isolierglas 4-16-4, aus einem Dach ausgebaut: die vier Montagewinkel sind noch an den Rahmenschenkeln verschraubt, zwei abgeschnittene Reste des Eindeckrahmens hängen an seinen Seiten, die Haube ist an einem Ende eingedrückt und die Griffleiste blank gegriffen. Seine {kg} kg stehen auf einer Palette und lehnen an einem genagelten Lehnbock, werden von zwei Personen weggetragen und wieder in ein 40 Grad geneigtes Dach gesetzt, geschlossen unter Wind und aufgeschwungen."),
        "tags": [{"id": i, "title": T(en, de)} for i, en, de in TAGS],
        "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in REFERENCES],
                       "notes": T("Frame outside 780 x 1180 mm, 117 mm deep with covers; window mass from a hand table of sections and densities, pallet and rest from their modelled volumes at 470 kg/m3. Every parameter is literature or authored estimate, nothing is measured; no product or maker is depicted.", "Blendrahmen außen 780 x 1180 mm, mit Abdeckungen 117 mm tief; Fenstermasse aus einer Handtabelle von Querschnitten und Dichten, Palette und Lehnbock aus ihren modellierten Volumina mit 470 kg/m3. Jeder Parameter ist Literatur oder Schätzung, nichts ist gemessen; kein Produkt und kein Hersteller ist abgebildet.")}),
    }


def structure():
    """🏗️ Quasi-static, no permanent supports: each pose names its contacts."""
    w, n2, nx, ny = leaning()
    return {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
        T("Supports are the contacts of each pose: the three bottom boards of the pallet on the yard floor when stored, the hands of two carriers on the jambs when lifted (upper hands a pin, lower hands a horizontal roller), the two bracket pairs on the installation battens when reinstalled (bottom pair a pin, top pair a roller across the roof plane). The two sides of the window coincide in the sagittal plane, so each pair is one anchor.", "Auflager sind die Kontakte jeder Pose: die drei Bodenbretter der Palette auf dem Lagerboden bei der Lagerung, die Hände zweier Träger an den Rahmenschenkeln beim Tragen (obere Hände ein Festlager, untere Hände eine waagerechte Rolle), die zwei Winkelpaare auf den Montagelatten nach dem Einbau (unteres Paar ein Festlager, oberes Paar eine Rolle quer zur Dachebene). Die zwei Seiten des Fensters fallen in der Sagittalebene zusammen, jedes Paar ist daher ein Anker."),
        T(f"Stored, the window of {WINDOW_KG:.1f} kg leans 12 degrees: by moments about its foot the rest posts push {n2:.1f} N square to the window plane at the frame head, the deck carries {w - ny:.1f} N and the cleat {nx:.1f} N of thrust; these contact forces are action-reaction pairs on frame, pallet and rest.", f"Gelagert lehnt das Fenster von {WINDOW_KG:.1f} kg um 12 Grad: aus dem Momentengleichgewicht um seinen Fuß drücken die Lehnpfosten mit {n2:.1f} N rechtwinklig zur Fensterebene gegen das Rahmenoberteil, das Deck trägt {w - ny:.1f} N und die Leiste {nx:.1f} N Schub; diese Kontaktkräfte sind Paare aus Last und Gegenlast an Rahmen, Palette und Lehnbock."),
        T("The frame is a beam of its two 32 x 105 mm jambs between the bracket pairs 0.93 m apart; the sash hangs in the frame on the pivot hinges, whose friction carries the moment of the open sash. The wind of 0.68 kN/m2 acts square to the roof plane as 530 N/m along the frame; glass stiffness is not counted.", "Der Blendrahmen ist ein Balken aus seinen zwei Schenkeln 32 x 105 mm zwischen den 0,93 m entfernten Winkelpaaren; der Flügel hängt in den Schwingbeschlägen im Rahmen, deren Reibung das Moment des offenen Flügels trägt. Der Wind von 0,68 kN/m2 wirkt rechtwinklig zur Dachebene als 530 N/m entlang des Rahmens; die Steifigkeit des Glases ist nicht angesetzt."),
        T("Pallet and rest stand apart from the load path once the window is away and receive their ground reaction under their common centre of mass. In the lift clip the loads of stored and lifted blend between 3 and 6 s; that is an interpolation, not a staged analysis.", "Palette und Lehnbock stehen außerhalb des Lastpfads, sobald das Fenster weg ist, und erhalten ihre Bodenreaktion unter ihrem gemeinsamen Schwerpunkt. Im Hebeclip gehen die Lasten von gelagert und getragen zwischen 3 und 6 s ineinander über; das ist eine Interpolation, keine gestufte Berechnung."),
    ]}


def document():
    """📄️ The whole asset document."""
    asset = {"id": SLUG, "category": "components", **summary(), "dimensions": dimensions(), "materials": materials(), "rig": rig(), "anchors": anchors(),
             "representations": {str(k): representation(k) for k in SCALES}, "symbols": [], "poses": poses(), "clips": clips(), "thermal": thermal(), "structure": structure(),
             "volumes": {str(k): volume(k) for k in SCALES}, "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
             "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"], "completion": "authored"}
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


def report():
    """📋️ The reference numbers the report quotes."""
    print("[DEBUG] masses kg:", {b: round(m, 3) for b, m in MASS.items()}, "window", round(WINDOW_KG, 3), "total", dimensions()["massKg"])
    print("[DEBUG] com:", {b: tuple(round(v, 4) for v in c) for b, c in COM.items()}, "window com (frame u, v):", tuple(round(v, 4) for v in WIN_COM))
    for name, items in (("frame", FRAME_ITEMS), ("sash", SASH_ITEMS)):
        for text, kg, at in items:
            print(f"[DEBUG] {name}: {kg:.3f} kg at {at} — {text}")
    print("[DEBUG] leaning (W, N2, Nx, Ny) N:", tuple(round(v, 2) for v in leaning()))
    print("[DEBUG] sections:", {k: (round(v[0], 6), float(f"{v[1]:.4g}"), v[2]) for k, v in SECTIONS.items()})
    print("[DEBUG] dimensions:", dimensions())
    for s in SCALES:
        v = volume(s)
        print(f"[DEBUG] 1:{s} solids body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])}")


OUT.write_text(json.dumps(document(), ensure_ascii=False, indent=1) + "\n")
report()
