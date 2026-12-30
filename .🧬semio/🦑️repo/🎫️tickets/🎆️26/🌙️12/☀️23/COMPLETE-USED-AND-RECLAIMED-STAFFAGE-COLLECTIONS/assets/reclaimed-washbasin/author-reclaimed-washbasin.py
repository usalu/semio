"""🚰 Authoritative generator of the reclaimed washbasin with pedestal: a vitreous-china basin 600 x 480 mm with two pillar taps and its waste, standing on two battens on a half pallet beside its pedestal and its unscrewed bottle trap; every scale drawn and modelled by its own hand-written part list, written to 🔣️.json next to this file."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.dirname(os.path.dirname(HERE))
SLUG = "reclaimed-washbasin"


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣 A bilingual text, English first."""
    return {"en": en, "de": de}


def r6(v):
    """✂ A number rounded to the micrometre."""
    return round(v + 0.0, 6)


XB, YB = 0.30, 0.411
AX = XB + 0.275
LS = 0.155 / 0.235
XP, YP = 0.06, 0.144
XT, YT, ZT = 0.29, 0.321, 0.21
XW, RIM = 1.30, 0.85
ORIGIN = {"floor": (0.0, 0.0, 0.0), "pallet": (0.0, 0.072, 0.0), "basin-travel": (XB, YB, 0.0), "basin": (XB, YB, 0.0),
          "pedestal-travel": (XP, YP, 0.0), "pedestal": (XP, YP, 0.0), "trap-travel": (XT, YT, ZT), "trap": (XT, YT, ZT)}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
COLS = ((0.0, 0.10), (0.35, 0.45), (0.70, 0.80))
ROWS = ((-0.30, -0.20), (-0.05, 0.05), (0.20, 0.30))
DECK = ((-0.30, -0.20), (-0.175, -0.075), (-0.05, 0.05), (0.075, 0.175), (0.20, 0.30))
BATTENS = ((0.46, 0.52), (0.63, 0.69))
CHOCKS = ((0.002, 0.042), (0.213, 0.253))
HOT_Z, COLD_Z, TAP_X = -0.10, 0.10, XB + 0.055

RHO_WOOD = 450.0
V_PALLET = 3 * 0.8 * 0.1 * 0.022 + 9 * 0.1 * 0.1 * 0.078 + 3 * 0.6 * 0.1 * 0.022 + 5 * 0.8 * 0.1 * 0.022
M_PALLET = V_PALLET * RHO_WOOD + 0.3
M_BATTENS = 2 * 0.06 * 0.08 * 0.56 * RHO_WOOD
M_CHOCKS = 2 * 0.04 * 0.04 * 0.28 * RHO_WOOD
M_POOL = M_PALLET + M_BATTENS + M_CHOCKS
M_CHINA, M_TAP, M_WASTE = 17.5, 0.45, 0.35
M_BASIN = M_CHINA + 2 * M_TAP + M_WASTE
M_PEDESTAL = 9.5
M_TRAP = 0.55
M_TOTAL = M_POOL + M_BASIN + M_PEDESTAL + M_TRAP
COM_POOL = ((M_PALLET * 0.4 + M_BATTENS * 0.575 + M_CHOCKS * 0.1275) / M_POOL, (M_PALLET * 0.075 + M_BATTENS * 0.184 + M_CHOCKS * 0.164) / M_POOL)
COM_BASIN = ((M_CHINA * 0.255 + 2 * M_TAP * 0.075 + M_WASTE * 0.275) / M_BASIN, (M_CHINA * -0.075 + 2 * M_TAP * 0.05 + M_WASTE * -0.21) / M_BASIN)
COM_PEDESTAL = (0.085, 0.34)
COM_TRAP = (-0.03, -0.105)


def mirror(half):
    """🪞 A closed ring symmetric about z = 0 from its +z half, listed from the back centre line to the front centre line as (z, x)."""
    left = [(z, x) for z, x in half]
    right = [(-z, x) for z, x in reversed(half) if z != 0]
    return left + right


def oval(cx, rx, rz, n):
    """🥚 An ellipse of n points as a (z, x) ring about (0, cx)."""
    return [(r6(rz * math.sin(2 * math.pi * k / n)), r6(cx + rx * math.cos(2 * math.pi * k / n))) for k in range(n)]


def centroid(ring):
    """⚖ The area centroid of a simple ring of (a, b) points."""
    area = ca = cb = 0.0
    for (a0, b0), (a1, b1) in zip(ring, ring[1:] + ring[:1]):
        cross = a0 * b1 - a1 * b0
        area += cross
        ca += (a0 + a1) * cross
        cb += (b0 + b1) * cross
    return ca / (3 * area), cb / (3 * area)


def path(rings):
    """🧵 An even-odd path of closed rings of (a, b) points."""
    return " ".join("M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in ring) + " Z" for ring in rings)


class Part:
    """🧱 One physical part of one scale: its solid in the rest frame of its bone and its filled shape in each of the three views, all from the same hand-chosen numbers in asset coordinates."""

    def __init__(self, pid, bone, material, tone, region, solid, views, bounds, flags=None, hatch=None):
        self.id, self.bone, self.material, self.tone, self.region = pid, bone, material, tone, region
        self.geo, self.views, self.bounds, self.flags, self.hatch = solid, views, bounds, flags or {}, hatch

    def solid(self):
        """🧊 The volume solid."""
        return dict({"id": self.id, "bone": self.bone, "material": self.material, "role": "body", "tone": self.tone}, **self.geo, **self.flags)

    def shape(self, view):
        """✏ The filled shape of one view, ranked by its nearest point at rest; the trap in the front view and the pedestal in the plan are ranked behind the basin that covers them once reinstalled."""
        (x0, y0, z0), (x1, y1, z1) = self.bounds
        depth = {"elevation": 5 - z0, "front": 5 + x1, "plan": 5 + y1}[view]
        if self.bone == "trap" and view == "front":
            depth = 5.1
        if self.bone == "pedestal" and view == "plan":
            depth = 5.2
        out = {"id": self.id, "bone": self.bone, "role": "body", "z": round(depth, 4), "filled": True, "tone": self.tone, "material": self.material, "region": self.region}
        out.update(self.views[view])
        if self.hatch and view in self.hatch[1]:
            out["hatch"] = self.hatch[0]
        return out


def rect(a, b, w, h):
    """▭ A rectangle shape geometry."""
    return {"kind": "rect", "x": r6(a), "y": r6(b), "w": r6(w), "h": r6(h)}


def poly(points):
    """⬠ A closed polygon shape geometry."""
    return {"kind": "poly", "closed": True, "points": [[r6(a), r6(b)] for a, b in points]}


def ellipse(cx, cy, rx, ry):
    """⬭ An ellipse shape geometry."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rx), "ry": r6(ry)}


def box(pid, bone, material, tone, region, lo, hi, radius=None, flags=None, hatch=None):
    """📦 A box between two asset-coordinate corners."""
    ox, oy, oz = ORIGIN[bone]
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    solid = {"kind": "box", "size": [r6(x1 - x0), r6(y1 - y0), r6(z1 - z0)], "transform": {"translation": [r6((x0 + x1) / 2 - ox), r6((y0 + y1) / 2 - oy), r6((z0 + z1) / 2 - oz)]}}
    if radius:
        solid["cornerRadius"] = radius
    views = {"elevation": rect(x0 - ox, y0 - oy, x1 - x0, y1 - y0), "front": rect(z0, y0, z1 - z0, y1 - y0), "plan": rect(x0, z0, x1 - x0, z1 - z0)}
    return Part(pid, bone, material, tone, region, solid, views, (lo, hi), flags, hatch)


def turned(pid, bone, material, tone, region, cx, cz, y0, outer, inner=(), lateral=1.0, flags=None):
    """🏺 A body turned about a vertical axis through (cx, cz) from the height y0: outer and inner run as (height above y0, radius across the asset), the radius along the asset being that radius times lateral."""
    ox, oy, oz = ORIGIN[bone]
    profile = [[r6(a), r6(r)] for a, r in list(outer) + list(inner)]
    solid = {"kind": "revolve", "profile": profile, "axis": [0, 1, 0], "origin": [r6(cx - ox), r6(y0 - oy), r6(cz - oz)]}
    if lateral != 1.0:
        solid["lateralScale"] = r6(lateral)
    rmax = max(r for _, r in outer)
    top = max(a for a, _ in outer)
    side = [(a, r) for a, r in outer]
    views = {"elevation": poly([(cx - ox + r * lateral, y0 - oy + a) for a, r in side] + [(cx - ox - r * lateral, y0 - oy + a) for a, r in reversed(side) if r > 0]),
             "front": poly([(cz + r, y0 + a) for a, r in side] + [(cz - r, y0 + a) for a, r in reversed(side) if r > 0]),
             "plan": ellipse(cx, cz, rmax * lateral, rmax)}
    return Part(pid, bone, material, tone, region, solid, views, ((cx - rmax * lateral, y0, cz - rmax), (cx + rmax * lateral, y0 + top, cz + rmax)), flags)


def lathe(pid, bone, material, tone, region, x0, cy, cz, outer, flags=None):
    """🔩 A body turned about a horizontal axis along the asset through (cy, cz) from x0: outer runs as (distance ahead of x0, radius)."""
    ox, oy, oz = ORIGIN[bone]
    solid = {"kind": "revolve", "profile": [[r6(a), r6(r)] for a, r in outer], "axis": [1, 0, 0], "origin": [r6(x0 - ox), r6(cy - oy), r6(cz - oz)]}
    rmax = max(r for _, r in outer)
    length = max(a for a, _ in outer)
    views = {"elevation": poly([(x0 - ox + a, cy - oy + r) for a, r in outer] + [(x0 - ox + a, cy - oy - r) for a, r in reversed(outer) if r > 0]),
             "front": ellipse(cz, cy, rmax, rmax),
             "plan": poly([(x0 + a, cz + r) for a, r in outer] + [(x0 + a, cz - r) for a, r in reversed(outer) if r > 0])}
    return Part(pid, bone, material, tone, region, solid, views, ((x0, cy - rmax, cz - rmax), (x0 + length, cy + rmax, cz + rmax)), flags)


def profile_z(pid, bone, material, tone, region, points, z0, z1, flags=None):
    """🪚 A side profile of (x, y) asset points pushed across the asset from z0 to z1."""
    ox, oy, oz = ORIGIN[bone]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    solid = {"kind": "extrude", "plane": "xy", "profile": [[r6(x - ox), r6(y - oy)] for x, y in points], "from": r6(z0 - oz), "to": r6(z1 - oz)}
    views = {"elevation": poly([(x - ox, y - oy) for x, y in points]), "front": rect(z0, min(ys), z1 - z0, max(ys) - min(ys)), "plan": rect(min(xs), z0, max(xs) - min(xs), z1 - z0)}
    return Part(pid, bone, material, tone, region, solid, views, ((min(xs), min(ys), z0), (max(xs), max(ys), z1)), flags)


def slab(pid, bone, material, tone, region, ring, y0, y1, hole=None, taper=None, cavity=None, flags=None):
    """🍰 A plan ring of (z, x) asset points pushed up from y0 to y1, optionally with a hole ring, optionally tapered about the area centroid of the ring; cavity is the count of trailing ring points that line an open recess (the inside of a U), drawn in plan at the smaller end."""
    ox, oy, oz = ORIGIN[bone]
    cz, cx = centroid(ring)
    s0, s1 = taper or (1.0, 1.0)
    solid = {"kind": "extrude", "plane": "zx", "profile": [[r6(z - oz), r6(x - ox)] for z, x in ring], "from": r6(y0 - oy), "to": r6(y1 - oy)}
    if hole:
        solid["holes"] = [[[r6(z - oz), r6(x - ox)] for z, x in hole]]
    if taper:
        solid["taperTo"] = [s0, s1]

    def at(s, points):
        return [(cz + (z - cz) * s, cx + (x - cx) * s) for z, x in points]

    lo, hi = at(s0, ring), at(s1, ring)
    xa, xb = [min(x for _, x in lo), max(x for _, x in lo)], [min(x for _, x in hi), max(x for _, x in hi)]
    za, zb = [min(z for z, _ in lo), max(z for z, _ in lo)], [min(z for z, _ in hi), max(z for z, _ in hi)]
    big, small = (lo, hi) if s0 >= s1 else (hi, lo)
    n = len(ring) - (cavity or 0)
    top = big[:n] + small[n:]
    plan = {"kind": "path", "d": path([[(x, z) for z, x in top]] + ([[(x, z) for z, x in hole]] if hole else []))} if hole else poly([(x, z) for z, x in top])
    views = {"elevation": poly([(xa[0] - ox, y0 - oy), (xa[1] - ox, y0 - oy), (xb[1] - ox, y1 - oy), (xb[0] - ox, y1 - oy)]),
             "front": poly([(za[0], y0), (za[1], y0), (zb[1], y1), (zb[0], y1)]), "plan": plan}
    return Part(pid, bone, material, tone, region, solid, views, ((min(xa[0], xb[0]), y0, min(za[0], zb[0])), (max(xa[1], xb[1]), y1, max(za[1], zb[1]))), flags)


CHINA, CHROME, WOOD = "vitreous-china", "chrome-brass", "softwood"
END_GRAIN = ("end-grain", ("elevation",))


def parts_50():
    """🔬 1:50, smallest feature 7.5 mm: every board and block of the half pallet, the two battens and two chocks, the rim slab with its bowl opening, the tap ledge, the hollow bowl, each tap as body, cross head, nose and tail, the waste, the bottle trap with its outlet and wall flange, and the hollow pedestal as foot, shaft and cradle."""
    P = []
    for j, (c, d) in enumerate(ROWS):
        P.append(box(f"pallet-bottom-board-{j}", "pallet", WOOD, 0.56, "pallet", (0.0, 0.0, c), (0.8, 0.022, d), radius=0.003))
    for i, (a, b) in enumerate(COLS):
        for j, (c, d) in enumerate(ROWS):
            block = box(f"pallet-block-{i}{j}", "pallet", WOOD, 0.5, "pallet", (a, 0.022, c), (b, 0.100, d), radius=0.003)
            block.views["elevation"]["h"] = block.views["front"]["h"] = 0.1
            P.append(block)
        P.append(box(f"pallet-stringer-{i}", "pallet", WOOD, 0.6, "pallet", (a, 0.100, -0.30), (b, 0.122, 0.30), radius=0.003))
    for k, (c, d) in enumerate(DECK):
        P.append(box(f"pallet-deck-board-{k}", "pallet", WOOD, 0.64, "pallet", (0.0, 0.122, c), (0.8, 0.144, d), radius=0.003))
    for k, (a, b) in enumerate(BATTENS):
        P.append(box(f"batten-{k}", "pallet", WOOD, 0.7, "pallet", (a, 0.144, -0.28), (b, 0.224, 0.28), radius=0.003, hatch=END_GRAIN))
    for k, (a, b) in enumerate(CHOCKS):
        P.append(box(f"chock-{k}", "pallet", WOOD, 0.68, "pallet", (a, 0.144, -0.14), (b, 0.184, 0.14), radius=0.002, hatch=END_GRAIN))
    rim = mirror([(0.0, 0.0), (0.285, 0.0), (0.30, 0.015), (0.30, 0.26), (0.296, 0.31), (0.283, 0.355), (0.26, 0.395), (0.225, 0.43), (0.18, 0.456), (0.12, 0.473), (0.06, 0.479), (0.0, 0.48)])
    P.append(slab("basin-rim", "basin", CHINA, 0.93, "rim", [(z, XB + x) for z, x in rim], YB - 0.05, YB, hole=oval(AX, 0.155, 0.235, 32)))
    P.append(box("basin-ledge", "basin", CHINA, 0.95, "rim", (XB, YB, -0.27), (XB + 0.105, YB + 0.015, 0.27), radius=0.005))
    P.append(turned("basin-bowl", "basin", CHINA, 0.84, "bowl", AX, 0.0, YB - 0.19,
                    [(0.0, 0.0), (0.0, 0.075), (0.012, 0.130), (0.04, 0.205), (0.09, 0.262), (0.14, 0.280)],
                    [(0.14, 0.235), (0.095, 0.224), (0.05, 0.188), (0.025, 0.118), (0.012, 0.06), (0.012, 0.0)], lateral=LS))
    for side, z, region in (("hot", HOT_Z, "hot-tap"), ("cold", COLD_Z, "cold-tap")):
        y = YB + 0.015
        P.append(turned(f"{side}-tap-body", "basin", CHROME, 0.55, region, TAP_X, z, y,
                        [(0.0, 0.0), (0.0, 0.024), (0.006, 0.024), (0.008, 0.015), (0.040, 0.015), (0.046, 0.021), (0.062, 0.021), (0.070, 0.012), (0.088, 0.012), (0.088, 0.0)]))
        P.append(box(f"{side}-tap-head-along", "basin", CHROME, 0.5, region, (TAP_X - 0.034, y + 0.088, z - 0.0065), (TAP_X + 0.034, y + 0.100, z + 0.0065), radius=0.003))
        P.append(box(f"{side}-tap-head-across", "basin", CHROME, 0.5, region, (TAP_X - 0.0065, y + 0.088, z - 0.034), (TAP_X + 0.0065, y + 0.100, z + 0.034), radius=0.003))
        P.append(profile_z(f"{side}-tap-nose", "basin", CHROME, 0.58, region,
                           [(TAP_X + a, y + b) for a, b in ((0.010, 0.028), (0.070, 0.020), (0.086, 0.016), (0.090, 0.0), (0.110, 0.0), (0.110, 0.022), (0.098, 0.036), (0.070, 0.042), (0.010, 0.050))], z - 0.010, z + 0.010))
        P.append(turned(f"{side}-tap-tail", "basin", CHROME, 0.45, region, TAP_X, z, YB - 0.105, [(0.0, 0.0), (0.0, 0.0105), (0.043, 0.0105), (0.043, 0.017), (0.055, 0.017), (0.055, 0.0)]))
    P.append(turned("waste", "basin", CHROME, 0.5, "trap", AX, 0.0, YB - 0.26,
                    [(0.0, 0.0), (0.0, 0.021), (0.058, 0.021), (0.058, 0.030), (0.070, 0.030), (0.070, 0.021), (0.082, 0.021), (0.082, 0.032), (0.086, 0.032), (0.086, 0.0)]))
    P.append(turned("trap-bottle", "trap", CHROME, 0.52, "trap", XT, ZT, YT - 0.177,
                    [(0.0, 0.0), (0.0, 0.030), (0.012, 0.030), (0.012, 0.036), (0.122, 0.036), (0.122, 0.016), (0.152, 0.016), (0.152, 0.027), (0.177, 0.027), (0.177, 0.0)]))
    P.append(lathe("trap-outlet", "trap", CHROME, 0.56, "trap", XT - 0.275, YT - 0.105, ZT, [(0.0, 0.0), (0.0, 0.035), (0.008, 0.035), (0.008, 0.016), (0.245, 0.016), (0.245, 0.0)]))
    outer = [(-0.095, 0.0), (-0.095, 0.085), (-0.085, 0.115), (-0.06, 0.134), (-0.03, 0.14), (0.03, 0.14), (0.06, 0.134), (0.085, 0.115), (0.095, 0.085), (0.095, 0.0)]
    inner = [(0.083, 0.0), (0.083, 0.083), (0.075, 0.107), (0.054, 0.123), (0.028, 0.128), (-0.028, 0.128), (-0.054, 0.123), (-0.075, 0.107), (-0.083, 0.083), (-0.083, 0.0)]
    ring = [(z, XP + x) for z, x in outer + inner]
    P.append(slab("pedestal-foot", "pedestal", CHINA, 0.9, "pedestal", ring, YP, YP + 0.05, taper=(1.22, 1.0), cavity=10))
    P.append(slab("pedestal-shaft", "pedestal", CHINA, 0.92, "pedestal", ring, YP + 0.05, YP + 0.50, taper=(1.0, 1.05), cavity=10))
    P.append(slab("pedestal-cradle", "pedestal", CHINA, 0.94, "pedestal", ring, YP + 0.50, YP + 0.67, taper=(1.05, 1.38), cavity=10))
    return P


def parts_100():
    """🔎 1:100, smallest feature 15 mm: bottom boards, blocks and one deck slab, battens and chocks, the rim slab with the ledge merged in, a bowl with a 15 mm wall, each tap as one turned post with a disc head and a square nose, the waste tail, the trap as bottle and outlet tube, the pedestal as two tapered shells with a 16 mm wall."""
    P = []
    for j, (c, d) in enumerate(ROWS):
        P.append(box(f"pallet-bottom-board-{j}", "pallet", WOOD, 0.56, "pallet", (0.0, 0.0, c), (0.8, 0.022, d)))
    for i, (a, b) in enumerate(COLS):
        for j, (c, d) in enumerate(ROWS):
            P.append(box(f"pallet-block-{i}{j}", "pallet", WOOD, 0.5, "pallet", (a, 0.022, c), (b, 0.100, d)))
    P.append(box("pallet-deck", "pallet", WOOD, 0.64, "pallet", (0.0, 0.100, -0.30), (0.8, 0.144, 0.30)))
    for k, (a, b) in enumerate(BATTENS):
        P.append(box(f"batten-{k}", "pallet", WOOD, 0.7, "pallet", (a, 0.144, -0.28), (b, 0.224, 0.28)))
    for k, (a, b) in enumerate(CHOCKS):
        P.append(box(f"chock-{k}", "pallet", WOOD, 0.68, "pallet", (a, 0.144, -0.14), (b, 0.184, 0.14)))
    rim = mirror([(0.0, 0.0), (0.30, 0.0), (0.30, 0.27), (0.285, 0.35), (0.24, 0.42), (0.16, 0.465), (0.06, 0.48), (0.0, 0.48)])
    P.append(slab("basin-rim", "basin", CHINA, 0.93, "rim", [(z, XB + x) for z, x in rim], YB - 0.05, YB, hole=oval(AX, 0.155, 0.235, 20)))
    P.append(turned("basin-bowl", "basin", CHINA, 0.84, "bowl", AX, 0.0, YB - 0.19,
                    [(0.0, 0.0), (0.0, 0.08), (0.02, 0.16), (0.07, 0.25), (0.14, 0.28)], [(0.14, 0.235), (0.07, 0.205), (0.03, 0.12), (0.015, 0.0)], lateral=LS))
    for side, z, region in (("hot", HOT_Z, "hot-tap"), ("cold", COLD_Z, "cold-tap")):
        P.append(turned(f"{side}-tap-body", "basin", CHROME, 0.55, region, TAP_X, z, YB, [(0.0, 0.0), (0.0, 0.018), (0.100, 0.018), (0.100, 0.034), (0.115, 0.034), (0.115, 0.0)]))
        P.append(box(f"{side}-tap-nose", "basin", CHROME, 0.58, region, (TAP_X + 0.012, YB + 0.040, z - 0.010), (TAP_X + 0.110, YB + 0.060, z + 0.010)))
    P.append(turned("waste", "basin", CHROME, 0.5, "trap", AX, 0.0, YB - 0.26, [(0.0, 0.0), (0.0, 0.024), (0.072, 0.024), (0.072, 0.0)]))
    P.append(turned("trap-bottle", "trap", CHROME, 0.52, "trap", XT, ZT, YT - 0.177, [(0.0, 0.0), (0.0, 0.036), (0.122, 0.036), (0.122, 0.02), (0.150, 0.02), (0.150, 0.027), (0.177, 0.027), (0.177, 0.0)]))
    P.append(lathe("trap-outlet", "trap", CHROME, 0.56, "trap", XT - 0.275, YT - 0.105, ZT, [(0.0, 0.0), (0.0, 0.016), (0.245, 0.016), (0.245, 0.0)]))
    outer = [(-0.095, 0.0), (-0.095, 0.09), (-0.07, 0.13), (-0.03, 0.14), (0.03, 0.14), (0.07, 0.13), (0.095, 0.09), (0.095, 0.0)]
    inner = [(0.079, 0.0), (0.079, 0.086), (0.06, 0.116), (0.026, 0.124), (-0.026, 0.124), (-0.06, 0.116), (-0.079, 0.086), (-0.079, 0.0)]
    ring = [(z, XP + x) for z, x in outer + inner]
    P.append(slab("pedestal-base", "pedestal", CHINA, 0.9, "pedestal", ring, YP, YP + 0.30, taper=(1.2, 1.0), cavity=8))
    P.append(slab("pedestal-top", "pedestal", CHINA, 0.93, "pedestal", ring, YP + 0.30, YP + 0.67, taper=(1.0, 1.38), cavity=8))
    return P


def parts_200():
    """🔭 1:200, smallest feature 30 mm: the pallet as a deck slab on nine feet, the two battens as one spacer block, the chocks, the rim slab with its opening, a thick-walled bowl, each tap as one bent post 40 mm wide, the trap as a plain bottle with its tube, the pedestal as two solid tapered blocks."""
    P = []
    for i, (a, b) in enumerate(COLS):
        for j, (c, d) in enumerate(ROWS):
            P.append(box(f"pallet-foot-{i}{j}", "pallet", WOOD, 0.52, "pallet", (a, 0.0, c), (b, 0.100, d)))
    P.append(box("pallet-deck", "pallet", WOOD, 0.64, "pallet", (0.0, 0.100, -0.30), (0.8, 0.144, 0.30)))
    P.append(box("spacer-block", "pallet", WOOD, 0.7, "pallet", (0.46, 0.144, -0.28), (0.69, 0.224, 0.28)))
    for k, (a, b) in enumerate(CHOCKS):
        P.append(box(f"chock-{k}", "pallet", WOOD, 0.68, "pallet", (a, 0.144, -0.14), (b, 0.184, 0.14)))
    rim = mirror([(0.0, 0.0), (0.30, 0.0), (0.30, 0.29), (0.25, 0.41), (0.13, 0.48), (0.0, 0.48)])
    P.append(slab("basin-rim", "basin", CHINA, 0.93, "rim", [(z, XB + x) for z, x in rim], YB - 0.05, YB, hole=oval(AX, 0.155, 0.235, 12)))
    P.append(turned("basin-bowl", "basin", CHINA, 0.84, "bowl", AX, 0.0, YB - 0.19, [(0.0, 0.0), (0.0, 0.09), (0.04, 0.20), (0.14, 0.28)], [(0.14, 0.235), (0.06, 0.16), (0.03, 0.0)], lateral=LS))
    for side, z, region in (("hot", HOT_Z, "hot-tap"), ("cold", COLD_Z, "cold-tap")):
        P.append(profile_z(f"{side}-tap", "basin", CHROME, 0.55, region,
                           [(TAP_X + a, YB + b) for a, b in ((-0.02, 0.0), (0.02, 0.0), (0.02, 0.03), (0.11, 0.03), (0.11, 0.06), (0.02, 0.06), (0.02, 0.115), (-0.02, 0.115))], z - 0.02, z + 0.02))
    P.append(turned("trap-bottle", "trap", CHROME, 0.52, "trap", XT, ZT, YT - 0.177, [(0.0, 0.0), (0.0, 0.036), (0.177, 0.036), (0.177, 0.0)]))
    P.append(lathe("trap-outlet", "trap", CHROME, 0.56, "trap", XT - 0.275, YT - 0.105, ZT, [(0.0, 0.0), (0.0, 0.016), (0.25, 0.016), (0.25, 0.0)]))
    ring = [(z, XP + x) for z, x in mirror([(0.0, 0.0), (0.095, 0.0), (0.095, 0.09), (0.06, 0.135), (0.0, 0.14)])]
    P.append(slab("pedestal-base", "pedestal", CHINA, 0.9, "pedestal", ring, YP, YP + 0.30, taper=(1.2, 1.0)))
    P.append(slab("pedestal-top", "pedestal", CHINA, 0.93, "pedestal", ring, YP + 0.30, YP + 0.67, taper=(1.0, 1.38)))
    return P


def parts_500():
    """🌍 1:500, smallest feature 75 mm: the pallet as one slab, the two battens as one spacer block, the basin as a rim slab widened to 75 mm over a solid bowl, each tap as a 75 mm post, the trap as a 75 mm bottle, the pedestal as one solid tapered block."""
    P = [box("pallet-slab", "pallet", WOOD, 0.6, "pallet", (0.0, 0.0, -0.30), (0.8, 0.144, 0.30)),
         box("spacer-block", "pallet", WOOD, 0.7, "pallet", (0.46, 0.144, -0.28), (0.69, 0.224, 0.28))]
    rim = mirror([(0.0, 0.0), (0.30, 0.0), (0.30, 0.31), (0.21, 0.48), (0.0, 0.48)])
    P.append(slab("basin-rim", "basin", CHINA, 0.93, "rim", [(z, XB + x) for z, x in rim], YB - 0.075, YB, hole=oval(AX, 0.155, 0.235, 8)))
    P.append(turned("basin-bowl", "basin", CHINA, 0.84, "bowl", AX, 0.0, YB - 0.19, [(0.0, 0.0), (0.0, 0.10), (0.115, 0.27), (0.115, 0.0)], lateral=LS))
    for side, z, region in (("hot", HOT_Z, "hot-tap"), ("cold", COLD_Z, "cold-tap")):
        P.append(box(f"{side}-tap", "basin", CHROME, 0.55, region, (TAP_X - 0.0375, YB, z - 0.0375), (TAP_X + 0.0375, YB + 0.115, z + 0.0375)))
    P.append(turned("trap-bottle", "trap", CHROME, 0.52, "trap", XT, ZT, YT - 0.177, [(0.0, 0.0), (0.0, 0.0375), (0.177, 0.0375), (0.177, 0.0)]))
    ring = [(z, XP + x) for z, x in mirror([(0.0, 0.0), (0.10, 0.0), (0.10, 0.10), (0.0, 0.15)])]
    P.append(slab("pedestal", "pedestal", CHINA, 0.92, "pedestal", ring, YP, YP + 0.67, taper=(1.0, 1.3)))
    return P


PARTS = {50: parts_50, 100: parts_100, 200: parts_200, 500: parts_500}


def stroke(sid, bone, points, region, role="detail", tone=0.25, z=9.0, closed=False):
    """🖋 An unfilled stroke of (a, b) points in the frame of its view."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "closed": closed, "points": [[r6(a), r6(b)] for a, b in points], "region": region}


def ring_stroke(sid, bone, cx, cy, rx, ry, region, role="detail", tone=0.25, z=9.0, filled=False, material=None):
    """⭕ An ellipse drawn as a stroke, or filled where it is a small part of its own."""
    out = {"id": sid, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rx), "ry": r6(ry), "region": region}
    if material:
        out["material"] = material
    return out


def details_50():
    """🕸 1:50 strokes: the roll of the rim, the craze lines of the old glaze, the lime streak from the hot tap to the waste, the sealant left on the wall edge, soap recesses, overflow, chain and plug, the mouldings and flutes of the pedestal, the seam of the trap and the grain of the timber."""
    e, f, p = [], [], []
    bx, by = XB, YB
    e.append(stroke("rim-roll", "basin", [(0.004, -0.014), (0.476, -0.014)], "rim", z=5.31))
    for k, pts in enumerate(([(0.10, -0.016), (0.115, -0.03), (0.108, -0.047)], [(0.25, -0.02), (0.27, -0.035), (0.262, -0.048)], [(0.38, -0.017), (0.39, -0.034)])):
        e.append(stroke(f"rim-craze-{k}", "basin", pts, "rim", role="texture", tone=0.6, z=5.31))
    for k, pts in enumerate(([(0.20, -0.07), (0.215, -0.10), (0.205, -0.13)], [(0.32, -0.075), (0.33, -0.105)])):
        e.append(stroke(f"bowl-craze-{k}", "basin", pts, "bowl", role="texture", tone=0.6, z=5.29))
    e.append(stroke("bowl-lime-streak", "basin", [(0.262, -0.15), (0.268, -0.186)], "bowl", role="texture", tone=0.55, z=5.29))
    e.append(stroke("pedestal-foot-moulding", "pedestal", [(0.002, 0.05), (0.138, 0.05)], "pedestal", z=5.14))
    e.append(stroke("pedestal-cradle-moulding", "pedestal", [(-0.002, 0.50), (0.142, 0.50)], "pedestal", z=5.14))
    e.append(stroke("pedestal-flute-0", "pedestal", [(0.048, 0.07), (0.05, 0.48)], "pedestal", role="texture", tone=0.6, z=5.14))
    e.append(stroke("pedestal-flute-1", "pedestal", [(0.096, 0.07), (0.099, 0.48)], "pedestal", role="texture", tone=0.6, z=5.14))
    for k, pts in enumerate(([(0.02, 0.20), (0.035, 0.24), (0.028, 0.27)], [(0.112, 0.33), (0.124, 0.36)], [(0.06, 0.56), (0.075, 0.60), (0.07, 0.63)])):
        e.append(stroke(f"pedestal-craze-{k}", "pedestal", pts, "pedestal", role="texture", tone=0.6, z=5.14))
    e.append(stroke("pedestal-chip", "pedestal", [(0.128, 0.004), (0.146, 0.004), (0.139, 0.017)], "pedestal", role="texture", tone=0.45, z=5.14, closed=True))
    e.append(stroke("trap-cap-seam", "trap", [(-0.034, -0.165), (0.034, -0.165)], "trap", z=4.84))
    e.append(stroke("trap-nut-knurl", "trap", [(-0.025, -0.0125), (0.025, -0.0125)], "trap", role="texture", z=4.84))
    for i, (a, b) in enumerate(COLS):
        e.append(stroke(f"block-grain-{i}", "pallet", [(a + 0.015, 0.05 - 0.072), (b - 0.015, 0.062 - 0.072)], "pallet", role="texture", z=5.31))
    e.append(stroke("deck-grain", "pallet", [(0.02, 0.133 - 0.072), (0.78, 0.134 - 0.072)], "pallet", role="texture", z=5.31))
    e.append(stroke("bottom-grain", "pallet", [(0.02, 0.011 - 0.072), (0.78, 0.012 - 0.072)], "pallet", role="texture", z=5.31))
    f.append(stroke("rim-roll", "basin", [(-0.296, by - 0.014), (0.296, by - 0.014)], "rim", z=5.79))
    for k, pts in enumerate(([(-0.18, -0.015), (-0.165, -0.032), (-0.172, -0.046)], [(0.07, -0.02), (0.085, -0.04)], [(0.21, -0.018), (0.20, -0.035), (0.207, -0.048)])):
        f.append(stroke(f"rim-craze-{k}", "basin", [(a, by + b) for a, b in pts], "rim", role="texture", tone=0.6, z=5.79))
    for k, pts in enumerate(([(-0.09, -0.08), (-0.075, -0.11), (-0.085, -0.14)], [(0.13, -0.07), (0.142, -0.10)])):
        f.append(stroke(f"bowl-craze-{k}", "basin", [(a, by + b) for a, b in pts], "bowl", role="texture", tone=0.6, z=5.77))
    f.append(stroke("pedestal-cradle-moulding", "pedestal", [(-0.098, YP + 0.50), (0.098, YP + 0.50)], "pedestal", z=5.23))
    for k, z in enumerate((-0.045, 0.045)):
        f.append(stroke(f"pedestal-flute-{k}", "pedestal", [(z, YP + 0.30), (z * 1.04, YP + 0.48)], "pedestal", role="texture", tone=0.6, z=5.23))
    for j, (c, d) in enumerate(ROWS):
        f.append(stroke(f"block-grain-{j}", "pallet", [(c + 0.015, 0.05), (d - 0.015, 0.062)], "pallet", role="texture", z=5.81))
    p.append(ring_stroke("bowl-contour-upper", "basin", AX, 0.0, 0.224 * LS, 0.224, "bowl", z=5.42))
    p.append(ring_stroke("bowl-contour-lower", "basin", AX, 0.0, 0.118 * LS, 0.118, "bowl", role="texture", tone=0.6, z=5.42))
    p.append(ring_stroke("waste-flange", "basin", AX, 0.0, 0.032, 0.032, "trap", tone=0.5, z=5.43, filled=True, material=CHROME))
    p.append(stroke("waste-grid-along", "basin", [(AX - 0.02, 0.0), (AX + 0.02, 0.0)], "trap", role="texture", z=5.44))
    p.append(stroke("waste-grid-across", "basin", [(AX, -0.02), (AX, 0.02)], "trap", role="texture", z=5.44))
    p.append(stroke("overflow-slot", "basin", [(AX - 0.138, -0.028), (AX - 0.138, 0.028)], "bowl", z=5.43))
    p.append(stroke("plug-chain", "basin", [(bx + 0.085, 0.0), (bx + 0.13, 0.016), (AX - 0.06, 0.046), (AX + 0.022, 0.06)], "bowl", role="texture", z=5.44))
    p.append(ring_stroke("plug", "basin", AX + 0.04, 0.062, 0.019, 0.019, "bowl", z=5.44))
    for k, s in enumerate((-1, 1)):
        p.append(stroke(f"soap-recess-{k}", "basin", [(bx + 0.03, s * 0.155), (bx + 0.085, s * 0.155), (bx + 0.085, s * 0.245), (bx + 0.03, s * 0.245)], "rim", z=5.43, closed=True))
    for k, pts in enumerate(([(bx + 0.44, -0.10), (bx + 0.455, -0.08), (bx + 0.45, -0.06)], [(bx + 0.30, 0.25), (bx + 0.32, 0.262), (bx + 0.335, 0.255)], [(bx + 0.20, -0.255), (bx + 0.215, -0.27), (bx + 0.24, -0.266)], [(bx + 0.40, 0.17), (bx + 0.415, 0.19)])):
        p.append(stroke(f"rim-craze-{k}", "basin", pts, "rim", role="texture", tone=0.6, z=5.42))
    for k, pts in enumerate(([(AX + 0.05, -0.12), (AX + 0.07, -0.10), (AX + 0.065, -0.07)], [(AX - 0.08, 0.10), (AX - 0.06, 0.125)])):
        p.append(stroke(f"bowl-craze-{k}", "basin", pts, "bowl", role="texture", tone=0.6, z=5.42))
    p.append(stroke("bowl-lime-streak", "basin", [(TAP_X + 0.112, HOT_Z), (AX - 0.07, -0.07), (AX - 0.025, -0.022)], "bowl", role="texture", tone=0.55, z=5.42))
    p.append(stroke("wall-sealant", "basin", [(bx + 0.004, -0.26), (bx + 0.007, -0.12), (bx + 0.003, 0.02), (bx + 0.007, 0.18), (bx + 0.004, 0.265)], "rim", role="texture", tone=0.5, z=5.43))
    for k, z in enumerate((-0.25, 0.125)):
        p.append(stroke(f"deck-grain-{k}", "pallet", [(0.02, z), (0.28, z + 0.002)], "pallet", role="texture", z=5.145))
    return e, f, p


def details_100():
    """🖊 1:100 strokes: the roll of the rim, the moulding under the cradle of the pedestal, the upper contour of the bowl and the waste."""
    e = [stroke("rim-roll", "basin", [(0.004, -0.016), (0.476, -0.016)], "rim", z=5.31),
         stroke("pedestal-foot-moulding", "pedestal", [(0.0, 0.06), (0.14, 0.06)], "pedestal", z=5.14)]
    f = [stroke("rim-roll", "basin", [(-0.296, YB - 0.016), (0.296, YB - 0.016)], "rim", z=5.79)]
    p = [ring_stroke("bowl-contour-upper", "basin", AX, 0.0, 0.2 * LS, 0.2, "bowl", z=5.42),
         ring_stroke("waste-flange", "basin", AX, 0.0, 0.032, 0.032, "trap", z=5.43)]
    return e, f, p


DETAILS = {50: details_50, 100: details_100, 200: lambda: ([], [], []), 500: lambda: ([], [], [])}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(scale):
    """🖨 The authored representation of one scale: the three views of its own part list, its own strokes, pens, hatches and decisions."""
    geo = {"elevation": [], "front": [], "plan": []}
    for part in PARTS[scale]():
        for view in geo:
            geo[view].append(part.shape(view))
    for view, extra in zip(("elevation", "front", "plan"), DETAILS[scale]()):
        geo[view] += extra
    hatches = [{"id": "end-grain", "title": T("Sawn end grain of the softwood battens and chocks", "Gesägtes Hirnholz der Nadelholz-Kanthölzer und Keile"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1}] if scale == 50 else []
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": hatches, "geometry": geo, "decisions": DECISIONS_2D[scale]}


STEAM = {50: (0.178, 0.05), 100: (0.175, 0.05), 200: (0.16, 0.06), 500: (0.075, 0.08)}
MEMBER_PREFIXES = ("pallet-", "batten-", "chock-", "spacer-", "basin-rim", "basin-bowl", "pedestal", "trap-")


def thermal_list(scale, parts):
    """🌡 The thermal list of one scale: every part by reference under its region, and the patch of the bowl floor the warm moist air leaves from."""
    out = [{"id": f"th-{part.id}", "of": part.id, "region": part.region} for part in parts]
    depth, radius = STEAM[scale]
    out.append({"id": "th-steam-patch", "kind": "revolve", "bone": "basin", "material": CHINA, "role": "detail", "tone": 0.84, "profile": [[0, 0], [0, radius], [0.002, radius], [0.002, 0]],
                "axis": [0, 1, 0], "origin": [r6(AX - XB), r6(-depth), 0], "lateralScale": r6(LS), "sheet": True, "region": "bowl", "tags": ["steam"]})
    return out


def structure_list(scale, parts):
    """🏗 The structural idealisation of one scale: timber, china shells and trap as the members of their bones, the bearings of the bowl on the battens and of the pedestal foot on the deck as joints, and the centres of mass."""
    out = [{"id": f"member-{part.id}", "of": part.id, "member": part.bone, "part": "member"} for part in parts if part.id.startswith(MEMBER_PREFIXES)]
    pad = max(FEATURE[scale], 0.008)
    bearings = ((0.46, 0.69),) if scale >= 200 else BATTENS
    for k, (a, b) in enumerate(bearings):
        out.append({"id": f"joint-bowl-batten-{k}", "kind": "box", "bone": "basin", "material": WOOD, "role": "detail", "tone": 0.5, "size": [r6(b - a), pad, 0.2],
                    "transform": {"translation": [r6((a + b) / 2 - XB), r6(0.224 - YB), 0]}, "member": "basin", "part": "joint"})
    out.append({"id": "joint-pedestal-foot", "kind": "box", "bone": "pedestal", "material": CHINA, "role": "detail", "tone": 0.5, "size": [0.12, pad, 0.16],
                "transform": {"translation": [0.075, 0, 0]}, "member": "pedestal", "part": "joint"})
    mr = max(0.03, FEATURE[scale] / 2)
    for bone, material, (cx, cy) in (("pallet", WOOD, (COM_POOL[0], COM_POOL[1] - ORIGIN["pallet"][1])), ("basin", CHINA, COM_BASIN), ("pedestal", CHINA, COM_PEDESTAL), ("trap", CHROME, COM_TRAP)):
        out.append({"id": f"mass-{bone}", "kind": "ellipsoid", "bone": bone, "material": material, "role": "detail", "tone": 0.5, "radii": [mr, mr, mr],
                    "transform": {"translation": [r6(cx), r6(cy), 0]}, "member": bone, "part": "mass"})
    return out


def volume(scale):
    """🧊 The authored volume of one scale: body from its own part list, thermal and structure lists, and the decisions."""
    parts = PARTS[scale]()
    return {"status": "authored", "denominator": scale, "body": [p.solid() for p in parts], "thermal": thermal_list(scale, parts), "structure": structure_list(scale, parts), "decisions": DECISIONS_3D[scale]}


AREA = {"pallet": 2.085, "rim": 0.44, "bowl": 0.43, "hot-tap": 0.033, "cold-tap": 0.033, "trap": 0.085, "pedestal": 0.60}
SUMMARY = T(
    f"A dismantled pedestal washbasin of white vitreous china as a component exchange offers it: the basin 600 mm wide and 480 mm deep with a 50 mm rolled rim, a tap ledge with two soap recesses and an oval bowl 470 x 310 mm, its two chromium-plated pillar taps G 1/2 at 200 mm centres and its G 1 1/4 waste with plug and chain still fitted, the 670 mm pedestal and the unscrewed bottle trap beside it. The glaze is crazed, a lime streak runs from the hot tap to the waste, old sealant sticks to the wall edge and the pedestal foot is chipped. The basin stands rim up on two 60 x 80 mm battens on a half pallet 800 x 600 mm, the pedestal upright between two chocks; {M_TOTAL:.0f} kg in all. Poses: stored, the basin lifted off by two people, and reinstalled on its pedestal with the rim at 850 mm, cold or with hot water running.",
    f"Ein ausgebautes Säulenwaschbecken aus weißer Sanitärkeramik, wie eine Bauteilbörse es anbietet: das Becken 600 mm breit und 480 mm tief mit 50 mm Wulstrand, Armaturenbank mit zwei Seifenmulden und ovaler Mulde 470 x 310 mm, die zwei verchromten Standventile G 1/2 im Abstand von 200 mm und das Ablaufventil G 1 1/4 mit Stopfen und Kette noch montiert, die 670 mm hohe Säule und der abgeschraubte Flaschensiphon daneben. Die Glasur ist haarrissig, eine Kalkspur läuft vom Warmwasserhahn zum Ablauf, am Wandrand klebt alter Dichtstoff, und der Säulenfuß ist abgeplatzt. Das Becken steht mit dem Rand nach oben auf zwei Kanthölzern 60 x 80 mm auf einer Halbpalette 800 x 600 mm, die Säule aufrecht zwischen zwei Keilen; zusammen {M_TOTAL:.0f} kg. Posen: gelagert, das Becken von zwei Personen abgehoben, und wieder eingebaut auf seiner Säule mit dem Rand auf 850 mm, kalt oder mit laufendem Warmwasser.")
PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion, author 14)", "method": "handcrafted", "created": "2026-12-23",
    "references": [
        {"id": "en-31", "citation": "DIN EN 31:2011+A1:2014 Wash basins, connecting dimensions: pedestal wash basins with two tap holes at 200 mm centres, tap hole diameter 35 mm, waste outlet for G 1 1/4 fittings, two fixing holes at 280 mm centres."},
        {"id": "en-14688", "citation": "DIN EN 14688:2015+A1:2018 Sanitary appliances, wash basins, functional requirements and test methods: load resistance of wall-hung wash basins 1.5 kN for one hour, overflow, cleanability, durability of the glaze."},
        {"id": "vdi-6000-1", "citation": "VDI 6000 Blatt 1:2008 Provision and installation of sanitary facilities, private housing: upper edge of a wash basin 850 mm above the finished floor, 200 mm clear to the side."},
        {"id": "en-200", "citation": "DIN EN 200:2008 Sanitary tapware, single taps and combination taps for water supply systems of type 1 and type 2: pillar taps with G 1/2 B shank, flow rate class of 0.1 l/s (6 l/min) at 0.3 MPa for a basin."},
        {"id": "en-274-1", "citation": "DIN EN 274-1:2002 Waste fittings for sanitary appliances, requirements: basin waste G 1 1/4 with 32 mm outlet, trap with 50 mm water seal."},
        {"id": "basin-catalogues", "citation": "Catalogue data of vitreous-china pedestal washbasins 600 x 480 mm of the 1960s to 1980s (Ideal Standard, Villeroy and Boch, Keramag, Twyfords): basin 15 to 19 kg, pedestal 8 to 11 kg and 650 to 700 mm high, body about 10 to 12 mm thick; brass pillar taps G 1/2 0.4 to 0.5 kg each, brass bottle trap G 1 1/4 about 0.5 kg; the basin of this asset is a typical member of the family, not one model (authored-estimate)."},
        {"id": "bs-3402", "citation": "BS 3402:1969 Specification for quality of vitreous china sanitary appliances: water absorption at most 0.5 %, crazing test in the autoclave; crazing of old glaze is a fine network of hairline cracks that leaves the body sound."},
        {"id": "kingery-1976", "citation": "Kingery, Bowen, Uhlmann: Introduction to Ceramics, 2nd ed., Wiley 1976 (vitrified porcelain and sanitary ware: density 2300 to 2400 kg/m3, thermal conductivity 1.2 to 1.7 W/mK, specific heat about 840 J/kgK, Young's modulus about 70 GPa, modulus of rupture 40 to 70 MPa)."},
        {"id": "en-13698-1", "citation": "DIN EN 13698-1:2004 Pallet production specification, 800 mm x 1200 mm flat wooden pallets: 144 mm high, boards 22 mm, blocks 78 mm; the half pallet 800 x 600 mm of this asset follows its board and block sizes at half the plan size (authored-estimate)."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C24 softwood, mean density 420 kg/m3 (450 kg/m3 used for shipping-dry pallet timber), E0,mean 11 GPa, fm,k 24 MPa."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (softwood 0.13 W/mK, 1600 J/kgK; ceramic and porcelain 1.3 W/mK, 840 J/kgK, 2300 kg/m3)."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018 (emissivities: glazed porcelain 0.92, polished chromium 0.1, dull and scaled plating up to 0.3, planed wood 0.9; free convection above a warm horizontal surface)."},
        {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for representing areas on cuts and sections (hatching)."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and basic principles of presentation."},
    ],
    "notes": T(
        "Dimensions and masses are typical catalogue values of vitreous-china pedestal washbasins 600 x 480 mm (authored estimates, nothing is measured); connecting dimensions follow EN 31, the rim height VDI 6000, the taps EN 200 and the waste EN 274-1. The crazed, slightly yellowed glaze keeps the emissivity of glazed porcelain and absorbs more sunlight than new white glaze (0.4 instead of about 0.3); the dulled, lime-spotted chromium emits more than polished plating (0.25 instead of 0.1).",
        "Maße und Massen sind typische Katalogwerte von Säulenwaschbecken aus Sanitärkeramik 600 x 480 mm (Schätzwerte, nichts ist gemessen); die Anschlussmaße folgen EN 31, die Randhöhe VDI 6000, die Armaturen EN 200 und der Ablauf EN 274-1. Die haarrissige, leicht vergilbte Glasur behält den Emissionsgrad glasierten Porzellans und absorbiert mehr Sonnenstrahlung als neue weiße Glasur (0,4 statt etwa 0,3); das stumpfe, kalkfleckige Chrom strahlt stärker als polierte Verchromung (0,25 statt 0,1)."),
}
MATERIALS = [
    {"id": CHINA, "title": T("Vitreous china with white glaze, crazed and slightly yellowed", "Sanitärkeramik mit weißer Glasur, haarrissig und leicht vergilbt"), "emissivity": 0.92, "solarAbsorptivity": 0.4, "densityKgM3": 2300, "conductivityWmK": 1.3, "specificHeatJKgK": 840, "elasticModulusPa": 70000000000, "strengthPa": 40000000, "source": "literature", "reference": "kingery-1976"},
    {"id": CHROME, "title": T("Chromium-plated brass, dulled and spotted with limescale", "Verchromtes Messing, stumpf und kalkfleckig"), "emissivity": 0.25, "solarAbsorptivity": 0.45, "densityKgM3": 8500, "conductivityWmK": 110, "specificHeatJKgK": 380, "elasticModulusPa": 100000000000, "strengthPa": 250000000, "source": "literature", "reference": "incropera-2018"},
    {"id": WOOD, "title": T("Shipping-dry softwood of the half pallet, battens and chocks, greyed", "Versandtrockenes Nadelholz der Halbpalette, Kanthölzer und Keile, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
]
CIRCUIT = {"key": "hot-water", "rows": [{"v": 0.5, "supplyTempC": 38, "returnTempC": 35}, {"v": 1, "supplyTempC": 55, "returnTempC": 45}]}
PASSIVE = {"ratedPowerW": 0, "ratedPowerBasis": "passive"}


def layer(lid, en, de, kind, material, t, k, rho, c, ref):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": "literature", "reference": ref}


def region(rid, en, de, model, material, length, geometry, layers, extra, src="authored-estimate", ref="basin-catalogues"):
    """♨ One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": model, "material": material, "areaM2": AREA[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.3,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


CHINA_LAYER = layer("body", "Vitreous-china body 12 mm", "Keramikscherben 12 mm", "shell", CHINA, 0.012, 1.3, 2300, 840, "kingery-1976")
BRASS_LAYER = layer("wall", "Brass wall 3 mm", "Messingwand 3 mm", "metal", CHROME, 0.003, 110, 8500, 380, "incropera-2018")
THERMAL = {
    "environment": {"airTempC": 18, "meanRadiantTempC": 17, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "hot-water", "title": T("Hot water running from the hot tap into the bowl", "Warmwasser läuft aus dem Warmwasserhahn in die Mulde"), "levels": [
            {"v": 0, "title": T("Off: dry on the pallet, or taps closed", "Aus: trocken auf der Palette oder Hähne geschlossen")},
            {"v": 0.5, "title": T("Hand-warm, 38 degC", "Handwarm, 38 °C")},
            {"v": 1, "title": T("Hot, 55 degC at the tap, 6 l/min", "Heiß, 55 °C am Hahn, 6 l/min")}]},
    ],
    "regions": [
        region("rim", "Rim, tap ledge and apron of the basin", "Rand, Armaturenbank und Schürze des Beckens", "passive", CHINA, 0.48, "horizontal-plate-up", [CHINA_LAYER], PASSIVE),
        region("bowl", "Bowl of the basin, inside and underside", "Mulde des Beckens, innen und Unterseite", "hydronic", CHINA, 0.31, "horizontal-plate-up", [CHINA_LAYER], dict(PASSIVE, hydronic=dict(CIRCUIT, flowPosition=0.6, filmM2KW=0.02))),
        region("hot-tap", "Hot pillar tap with its shank", "Warmwasser-Standventil mit Schaft", "hydronic", CHROME, 0.03, "cylinder", [BRASS_LAYER], dict(PASSIVE, hydronic=dict(CIRCUIT, flowPosition=0.0, filmM2KW=0.002)), ref="en-200"),
        region("cold-tap", "Cold pillar tap with its shank", "Kaltwasser-Standventil mit Schaft", "passive", CHROME, 0.03, "cylinder", [BRASS_LAYER], PASSIVE, ref="en-200"),
        region("trap", "Waste fitting and bottle trap", "Ablaufventil und Flaschensiphon", "hydronic", CHROME, 0.07, "cylinder", [layer("wall", "Brass wall 1 mm", "Messingwand 1 mm", "metal", CHROME, 0.001, 110, 8500, 380, "incropera-2018")],
               dict(PASSIVE, hydronic=dict(CIRCUIT, flowPosition=1.0, filmM2KW=0.003)), ref="en-274-1"),
        region("pedestal", "Pedestal, outside and open inside", "Säule, außen und offene Innenseite", "passive", CHINA, 0.67, "vertical-plate", [CHINA_LAYER], PASSIVE),
        region("pallet", "Half pallet, two battens and two chocks", "Halbpalette, zwei Kanthölzer und zwei Keile", "passive", WOOD, 0.1, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", WOOD, 0.02, 0.13, 450, 1600, "en-338")], PASSIVE, src="literature", ref="en-13698-1"),
    ],
    "emitters": [
        {"id": "steam", "kind": "plume", "title": T("Warm moist air rising from the bowl under the running hot water", "Warme feuchte Luft, die unter dem laufenden Warmwasser aus der Mulde steigt"), "anchor": "bowl-centre", "directionDeg": 90, "diameterM": 0.3, "region": "bowl",
         "source": "authored-estimate", "reference": "incropera-2018"},
    ],
    "assumptions": [
        T("On the pallet and when lifted everything is dry, cold and at the 18 degC of the tempered hall of the exchange. Reinstalled with the hot tap open, water of 55 degC (hand-warm: 38 degC) flows through the hot tap, runs over about half of the bowl, where it has cooled a little, and leaves through waste and trap at 45 degC; the cold tap, the rim, the pedestal and everything left on the pallet stay passive.",
          "Auf der Palette und beim Heben ist alles trocken, kalt und hat die 18 °C der temperierten Halle der Börse. Eingebaut mit offenem Warmwasserhahn fließt Wasser von 55 °C (handwarm: 38 °C) durch den Hahn, läuft über etwa die halbe Mulde, wo es etwas abgekühlt ist, und verlässt Ablauf und Siphon mit 45 °C; Kaltwasserhahn, Rand, Säule und alles auf der Palette bleiben passiv."),
        T("A washbasin is fed from the water heater and draws no power of its own: every region is passive with 0 W. The heat of the water (6 l/min from 10 to 55 degC are about 19 kW) belongs to the heater, not to this asset.",
          "Ein Waschbecken wird vom Warmwasserbereiter versorgt und hat keine eigene Leistung: jede Region ist passiv mit 0 W. Die Wärme des Wassers (6 l/min von 10 auf 55 °C sind etwa 19 kW) gehört zum Bereiter, nicht zu diesem Asset."),
        T("The crazed, slightly yellowed glaze keeps the emissivity 0.92 of glazed porcelain and absorbs 0.4 of the solar radiation instead of about 0.3 when new; the dulled chromium emits 0.25 instead of 0.1. The bowl region is the 12 mm body with the water film on about half of its inside (film resistance 0.02 m2K/W referred to the whole bowl), so its underside warms with a delay of a few minutes.",
          "Die haarrissige, leicht vergilbte Glasur behält den Emissionsgrad 0,92 glasierten Porzellans und absorbiert 0,4 der Sonnenstrahlung statt etwa 0,3 im Neuzustand; das stumpfe Chrom strahlt mit 0,25 statt 0,1. Die Muldenregion ist der 12 mm starke Scherben mit dem Wasserfilm auf etwa der halben Innenseite (Filmwiderstand 0,02 m2K/W, bezogen auf die ganze Mulde), so dass ihre Unterseite mit einigen Minuten Verzögerung warm wird."),
    ],
}
STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T(f"No support is permanent: each pose names its contacts. Stored, the {M_TOTAL:.0f} kg unit stands with the bottom boards of the half pallet on the hall floor (contacts, friction 0.5), the bowl of the basin rests on two 60 x 80 mm battens and the pedestal stands on the deck between two chocks; lifted, two people carry the {M_BASIN:.1f} kg basin with one hand each under the rim (pins) while the pallet keeps standing; reinstalled, two hanger bolts M10 at 280 mm centres hold the basin to the wall (pins) and the pedestal carries it on the floor (contact).",
      f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert steht die {M_TOTAL:.0f} kg schwere Einheit mit den Bodenbrettern der Halbpalette auf dem Hallenboden (Kontakte, Reibung 0,5), die Mulde des Beckens ruht auf zwei Kanthölzern 60 x 80 mm, und die Säule steht zwischen zwei Keilen auf dem Deck; gehoben tragen zwei Personen das {M_BASIN:.1f} kg schwere Becken mit je einer Hand unter dem Rand (Gelenke), während die Palette stehen bleibt; eingebaut halten zwei Stockschrauben M10 im Abstand von 280 mm das Becken an der Wand (Gelenke), und die Säule trägt es auf dem Boden (Kontakt)."),
    T("The solver treats the whole asset as one rigid body; with the pallet contacts and the grips, bolts or pedestal foot together the reactions are shared, so they are a share of the asset weight, not of the basin weight alone. The basin is a 12 mm vitreous-china shell (modulus of rupture 40 MPa), the pedestal an open U shell of the same body.",
      "Der Löser behandelt das ganze Asset als einen starren Körper; mit den Palettenkontakten und den Griffen, Schrauben oder dem Säulenfuß zusammen teilen sich die Reaktionen, sie sind also ein Anteil des Assetgewichts, nicht nur des Beckengewichts. Das Becken ist eine 12 mm starke Schale aus Sanitärkeramik (Biegefestigkeit 40 MPa), die Säule eine offene U-Schale aus demselben Scherben."),
    T("Reinstalled, the basin carries a person leaning on the front rim with 300 N (the test load of EN 14688 for a wall-hung basin is 1.5 kN), 2 l of water in bowl and trap (20 N) and the two supply hoses (5 N each). The masses of pallet, battens and chocks follow from their sections and 450 kg/m3, those of basin, pedestal, taps and trap from the catalogues, checked by shell area x 12 mm x 2300 kg/m3.",
      "Eingebaut trägt das Becken eine Person, die sich mit 300 N auf den vorderen Rand stützt (die Prüflast der EN 14688 für ein wandhängendes Becken beträgt 1,5 kN), 2 l Wasser in Mulde und Siphon (20 N) und die zwei Anschlussschläuche (je 5 N). Die Massen von Palette, Kanthölzern und Keilen folgen aus ihren Querschnitten und 450 kg/m3, die von Becken, Säule, Armaturen und Siphon aus den Katalogen, geprüft über Schalenfläche x 12 mm x 2300 kg/m3."),
], "clinical": False}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


REGIONS_NOTE = ("Every shape names its thermal region.", "Jede Form nennt ihre Wärmeregion.")
DECISIONS_2D = {
    50: D(
        ("Side elevation from the right, 16 mm long and 16.3 mm high on paper: the half pallet with its blocks and boards, the sawn ends of the two battens under the bowl, the basin with rolled rim, tap ledge, belly and waste tail, the hot tap with cross head and nose, the tapering pedestal with flared foot and cradle between its chocks, and behind it the bottle trap with its outlet tube. Front, 12 x 16.3 mm: rim and belly over the battens, both taps, the cradle of the pedestal above them and the trap at the left edge. Plan, 16 x 12 mm: the D-shaped rim around the oval bowl with waste, plug and chain, the ledge with taps and soap recesses, the U of the open pedestal, the trap and the deck boards.",
         "Seitenansicht von rechts, auf Papier 16 mm lang und 16,3 mm hoch: die Halbpalette mit Klötzen und Brettern, die gesägten Enden der zwei Kanthölzer unter der Mulde, das Becken mit Wulstrand, Armaturenbank, Bauch und Ablaufstutzen, der Warmwasserhahn mit Kreuzgriff und Auslauf, die sich verjüngende Säule mit ausgestelltem Fuß und Auflager zwischen ihren Keilen und dahinter der Flaschensiphon mit Abgangsrohr. Vorderansicht, 12 x 16,3 mm: Rand und Bauch über den Kanthölzern, beide Hähne, darüber das Auflager der Säule und der Siphon am linken Rand. Grundriss, 16 x 12 mm: der D-förmige Rand um die ovale Mulde mit Ablauf, Stopfen und Kette, die Bank mit Hähnen und Seifenmulden, das U der offenen Säule, der Siphon und die Deckbretter."),
        ("Every part at its true size: the 50 mm rim, the 15 mm ledge, the bowl with its 12 mm wall, the taps with 48 mm flange, 30 mm pillar, 68 mm cross head and 20 mm nose, the 21 mm shanks with back nuts, the 42 mm waste tail, the 72 mm bottle of the trap with its 32 mm tube and 70 mm wall flange, the pedestal shell and every board and block of the pallet.",
         "Jedes Teil in wahrer Größe: der 50 mm Rand, die 15 mm Bank, die Mulde mit 12 mm Wand, die Hähne mit 48 mm Rosette, 30 mm Säule, 68 mm Kreuzgriff und 20 mm Auslauf, die 21 mm Schäfte mit Gegenmuttern, der 42 mm Ablaufstutzen, die 72 mm Flasche des Siphons mit 32 mm Rohr und 70 mm Wandrosette, die Säulenschale und jedes Brett und jeder Klotz der Palette."),
        ("The cold tap stands exactly behind the hot one in the side elevation; in the plan each tapered part of the pedestal shows its widest outline around its narrowest opening.",
         "Der Kaltwasserhahn steht in der Seitenansicht genau hinter dem Warmwasserhahn; im Grundriss zeigt jeder verjüngte Teil der Säule seinen weitesten Umriss um seine engste Öffnung."),
        ("The tap holes and fixing holes hidden by taps and wall, the nails of the pallet and the maker's mark under the glaze.", "Die von Hähnen und Wand verdeckten Hahn- und Befestigungslöcher, die Nägel der Palette und die Herstellermarke unter der Glasur."),
        ("Craze lines, lime streak, sealant, chain and grain are open strokes of 0.1 mm; the chain is drawn as one line.", "Haarrisse, Kalkspur, Dichtstoff, Kette und Maserung sind offene Striche von 0,1 mm; die Kette ist als eine Linie gezeichnet."),
        ("The sawn ends of the battens and chocks carry a 45 degree end-grain hatch in the side elevation.", "Die gesägten Enden der Kanthölzer und Keile tragen in der Seitenansicht eine Hirnholzschraffur unter 45 Grad."),
        ("Body pen 0.35 mm, detail 0.18 mm, texture 0.1 mm; tones: china 0.84 to 0.95, chromium 0.45 to 0.58, timber 0.5 to 0.7.", "Körperstift 0,35 mm, Details 0,18 mm, Textur 0,1 mm; Töne: Keramik 0,84 bis 0,95, Chrom 0,45 bis 0,58, Holz 0,5 bis 0,7."),
        REGIONS_NOTE),
    100: D(
        ("Side elevation 8 x 8.1 mm, front 6 x 8.1 mm, plan 8 x 6 mm: pallet with bottom boards, blocks and deck slab, battens and chocks, the basin as rim slab over the bowl, the taps as posts with disc head and nose, the trap with its tube and the pedestal in two tapering parts.",
         "Seitenansicht 8 x 8,1 mm, Vorderansicht 6 x 8,1 mm, Grundriss 8 x 6 mm: Palette mit Bodenbrettern, Klötzen und Deckplatte, Kanthölzer und Keile, das Becken als Randplatte über der Mulde, die Hähne als Pfosten mit Scheibengriff und Auslauf, der Siphon mit Rohr und die Säule in zwei sich verjüngenden Teilen."),
        ("The 50 mm rim, the bowl opening, the 36 mm tap posts with 68 mm heads and 20 mm noses, the 48 mm waste tail, the 72 mm bottle and its 32 mm tube, the 22 mm bottom boards.",
         "Der 50 mm Rand, die Muldenöffnung, die 36 mm Hahnpfosten mit 68 mm Griffen und 20 mm Ausläufen, der 48 mm Ablaufstutzen, die 72 mm Flasche mit 32 mm Rohr, die 22 mm Bodenbretter."),
        ("The 15 mm tap ledge is merged into the rim and the taps stand on the rim; flange, pillar and bonnet of a tap are one post, the cross head one disc; deck boards and stringers are one 44 mm deck slab; foot and shaft of the pedestal are one tapering part, its wall is drawn 16 mm.",
         "Die 15 mm Armaturenbank ist mit dem Rand verschmolzen, und die Hähne stehen auf dem Rand; Rosette, Säule und Oberteil eines Hahns sind ein Pfosten, der Kreuzgriff eine Scheibe; Deckbretter und Querbretter sind eine Deckplatte von 44 mm; Fuß und Schaft der Säule sind ein sich verjüngender Teil, ihre Wand ist 16 mm stark gezeichnet."),
        ("Tap shanks, the wall flange of the trap, craze lines, streak, sealant, soap recesses, chain and grain.", "Hahnschäfte, die Wandrosette des Siphons, Haarrisse, Kalkspur, Dichtstoff, Seifenmulden, Kette und Maserung."),
        ("The 22 mm bottom boards are 0.22 mm and the 20 mm noses 0.2 mm on paper.", "Die 22 mm Bodenbretter messen 0,22 mm und die 20 mm Ausläufe 0,2 mm auf Papier."),
        ("None.", "Keine."),
        ("Body pen 0.25 mm, detail 0.13 mm; the tones of 1:50.", "Körperstift 0,25 mm, Details 0,13 mm; die Töne von 1:50."),
        REGIONS_NOTE),
    200: D(
        ("Side elevation 4 x 4.1 mm, front 3 x 4.1 mm, plan 4 x 3 mm: the pallet as a deck slab on nine feet, one spacer block and the chocks, the rim slab with its opening over the bowl, two bent tap posts, the bottle of the trap with its tube and the solid pedestal in two tapering blocks.",
         "Seitenansicht 4 x 4,1 mm, Vorderansicht 3 x 4,1 mm, Grundriss 4 x 3 mm: die Palette als Deckplatte auf neun Füßen, ein Unterlagsblock und die Keile, die Randplatte mit Öffnung über der Mulde, zwei abgewinkelte Hahnpfosten, die Flasche des Siphons mit Rohr und die volle Säule in zwei sich verjüngenden Blöcken."),
        ("The 50 mm rim, the bowl, the 80 mm spacer block, the 40 mm chocks, the 72 mm bottle and its 32 mm tube.", "Der 50 mm Rand, die Mulde, der 80 mm Unterlagsblock, die 40 mm Keile, die 72 mm Flasche mit 32 mm Rohr."),
        ("The two battens, 110 mm apart (0.31 mm at 1:350 less the waste tail between them), are one spacer block; each tap is one bent post 40 mm wide with its nose; the pedestal is drawn solid, its open back closed; each block with its bottom board is one 100 mm foot, deck boards and stringers one deck slab; the bowl wall is drawn 30 mm thick.",
         "Die zwei Kanthölzer mit 110 mm Abstand (0,31 mm bei 1:350, abzüglich des Ablaufstutzens dazwischen) sind ein Unterlagsblock; jeder Hahn ist ein abgewinkelter Pfosten von 40 mm Breite mit Auslauf; die Säule ist voll gezeichnet, ihr offener Rücken geschlossen; jeder Klotz mit seinem Bodenbrett ist ein Fuß von 100 mm, Deckbretter und Querbretter eine Deckplatte; die Muldenwand ist 30 mm stark gezeichnet."),
        ("The tap ledge, cross heads, shanks, the waste tail hidden in the spacer block, the wall flange and every stroke.", "Armaturenbank, Kreuzgriffe, Schäfte, der im Unterlagsblock verborgene Ablaufstutzen, Wandrosette und alle Striche."),
        ("No part below 30 mm (0.15 mm on paper) remains.", "Kein Teil unter 30 mm (0,15 mm auf Papier) bleibt."),
        ("None.", "Keine."),
        ("One body pen of 0.18 mm; the tones of 1:50.", "Ein Körperstift von 0,18 mm; die Töne von 1:50."),
        REGIONS_NOTE),
    500: D(
        ("Side elevation 1.6 x 1.6 mm, front 1.2 x 1.6 mm, plan 1.6 x 1.2 mm: the pallet slab, one spacer block, the basin as a rim slab over its bowl with two tap posts, the trap bottle and the pedestal block; the outline of the stored unit with the pedestal standing above the basin stays readable.",
         "Seitenansicht 1,6 x 1,6 mm, Vorderansicht 1,2 x 1,6 mm, Grundriss 1,6 x 1,2 mm: die Palettenplatte, ein Unterlagsblock, das Becken als Randplatte über seiner Mulde mit zwei Hahnpfosten, die Siphonflasche und der Säulenblock; der Umriss der gelagerten Einheit mit der über dem Becken stehenden Säule bleibt lesbar."),
        ("Pallet, basin, bowl, pedestal, taps and trap as seven masses.", "Palette, Becken, Mulde, Säule, Hähne und Siphon als sieben Massen."),
        ("Widened to the 75 mm feature (0.15 mm on paper): the rim from 50 to 75 mm thick, each tap from a 48 mm flange to a 75 mm post, the trap bottle from 72 to 75 mm; the two battens are one spacer block, the pallet one slab, the pedestal one solid block tapering from 200 to 260 mm.",
         "Auf das Merkmal von 75 mm (0,15 mm auf Papier) verbreitert: der Rand von 50 auf 75 mm Stärke, jeder Hahn von der 48 mm Rosette auf einen Pfosten von 75 mm, die Siphonflasche von 72 auf 75 mm; die zwei Kanthölzer sind ein Unterlagsblock, die Palette eine Platte, die Säule ein voller Block, der sich von 200 auf 260 mm weitet."),
        ("Chocks, waste tail, trap tube, tap noses and every stroke.", "Keile, Ablaufstutzen, Siphonrohr, Hahnausläufe und alle Striche."),
        ("No part below 75 mm remains; the 80 mm spacer block is 0.16 mm on paper.", "Kein Teil unter 75 mm bleibt; der 80 mm Unterlagsblock misst 0,16 mm auf Papier."),
        ("None.", "Keine."),
        ("One body pen of 0.2 mm; china 0.84 to 0.93, chromium 0.52 to 0.55, timber 0.6 to 0.7.", "Ein Körperstift von 0,2 mm; Keramik 0,84 bis 0,93, Chrom 0,52 bis 0,55, Holz 0,6 bis 0,7."),
        REGIONS_NOTE),
}
LISTS_NOTE = T("Thermal: every body solid by reference under its region, and a 2 mm patch on the bowl floor where the warm moist air leaves. Structure: timber, rim, bowl, pedestal and trap as the members of their bones, bearing pads of the bowl on the battens and of the pedestal foot on the deck as joints, mass markers at the centres of pallet, basin, pedestal and trap; the taps carry nothing and are absent.",
               "Wärme: jeder Körper als Verweis unter seiner Region und ein 2 mm Feld auf dem Muldenboden, aus dem die warme feuchte Luft steigt. Tragwerk: Holz, Rand, Mulde, Säule und Siphon als Bauteile ihrer Knochen, Auflagerpolster der Mulde auf den Kanthölzern und des Säulenfußes auf dem Deck als Gelenke, Massenmarken in den Schwerpunkten von Palette, Becken, Säule und Siphon; die Hähne tragen nichts und fehlen.")
DECISIONS_3D = {
    50: [T("Body for the 7.5 mm feature: the rim as a D-shaped slab with the oval bowl opening, the ledge as a rounded box, the bowl as an elliptic hollow body of revolution with a 12 mm wall, each tap as a turned body, two crossing bars, an extruded nose and a turned shank with back nut, the waste and the bottle trap turned, the trap outlet turned about its own axis with the wall flange, the pedestal as three tapered U-shaped shells (foot, shaft, cradle) with a 12 mm wall and an open back, every board and block of the half pallet, the battens and the chocks as boxes with eased edges.",
           "Körper für das Merkmal von 7,5 mm: der Rand als D-förmige Platte mit ovaler Muldenöffnung, die Bank als gerundeter Quader, die Mulde als elliptischer hohler Drehkörper mit 12 mm Wand, jeder Hahn als Drehkörper, zwei gekreuzte Stäbe, ein extrudierter Auslauf und ein gedrehter Schaft mit Gegenmutter, Ablauf und Flaschensiphon gedreht, der Siphonabgang um seine eigene Achse gedreht mit Wandrosette, die Säule als drei verjüngte U-Schalen (Fuß, Schaft, Auflager) mit 12 mm Wand und offenem Rücken, jedes Brett und jeder Klotz der Halbpalette, die Kanthölzer und Keile als Quader mit gebrochenen Kanten."), LISTS_NOTE],
    100: [T("Body for the 15 mm feature: the ledge merged into the rim slab, the bowl with a 15 mm wall and a simpler profile, each tap one turned post with a disc head and a box nose, the shanks left out, the waste one 48 mm tail, the trap a bottle with neck and nut and a plain tube, the pedestal two tapered U shells with a 16 mm wall, the pallet with bottom boards, blocks and one deck slab.",
            "Körper für das Merkmal von 15 mm: die Bank mit der Randplatte verschmolzen, die Mulde mit 15 mm Wand und einfacherem Profil, jeder Hahn ein gedrehter Pfosten mit Scheibengriff und Quaderauslauf, die Schäfte weggelassen, der Ablauf ein 48 mm Stutzen, der Siphon eine Flasche mit Hals und Mutter und ein glattes Rohr, die Säule zwei verjüngte U-Schalen mit 16 mm Wand, die Palette mit Bodenbrettern, Klötzen und einer Deckplatte."), LISTS_NOTE],
    200: [T("Body for the 30 mm feature: rim slab with opening, a bowl with a 30 mm wall, each tap one bent post extruded 40 mm wide, the two battens one spacer block that takes the waste tail in, the trap a plain bottle with its tube, the pedestal two solid tapered blocks (the cavity of 166 mm is closed because its 12 mm wall cannot be shown), the pallet a deck slab on nine feet.",
            "Körper für das Merkmal von 30 mm: Randplatte mit Öffnung, eine Mulde mit 30 mm Wand, jeder Hahn ein abgewinkelter, 40 mm breit extrudierter Pfosten, die zwei Kanthölzer ein Unterlagsblock, der den Ablaufstutzen aufnimmt, der Siphon eine glatte Flasche mit Rohr, die Säule zwei volle verjüngte Blöcke (der Hohlraum von 166 mm ist geschlossen, weil seine 12 mm Wand nicht darstellbar ist), die Palette eine Deckplatte auf neun Füßen."), LISTS_NOTE],
    500: [T("Body for the 75 mm feature, already minimal: pallet slab, one spacer block for the two battens, the rim slab widened from 50 to 75 mm with the bowl opening over a solid bowl, each tap a post widened from 48 to 75 mm, the trap bottle widened from 72 to 75 mm without its tube, the pedestal one solid tapered block; chocks and waste tail are left out.",
            "Körper für das Merkmal von 75 mm, bereits minimal: Palettenplatte, ein Unterlagsblock für die zwei Kanthölzer, die von 50 auf 75 mm verbreiterte Randplatte mit Muldenöffnung über einer vollen Mulde, jeder Hahn ein von 48 auf 75 mm verbreiterter Pfosten, die von 72 auf 75 mm verbreiterte Siphonflasche ohne Rohr, die Säule ein voller verjüngter Block; Keile und Ablaufstutzen entfallen."), LISTS_NOTE],
}
NEW_TAGS = {"pillar-tap": T("pillar tap", "Standventil"), "bottle-trap": T("bottle trap", "Flaschensiphon"), "half-pallet": T("half pallet", "Halbpalette"), "crazed-glaze": T("crazed glaze", "haarrissige Glasur")}
TAG_IDS = ["component", "reclaimed", "used", "sanitary", "bathroom", "washbasin", "pedestal", "vitreous-china", "ceramic", "tap", "pillar-tap", "bottle-trap", "chrome", "brass", "crazed-glaze", "pallet", "half-pallet", "timber", "dismantled", "hot-water", "operating", "thermal"]


def tags():
    """🏷 The tag objects: the titles of known ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(KIT, "tags.json"), encoding="utf8"))
    return [{"id": tid, "title": NEW_TAGS[tid] if tid in NEW_TAGS else known[tid]} for tid in TAG_IDS]


def binding(pose):
    """🌬 The region binding of a pose: everything indoors, nothing sunlit; timber on the floor, the bowl on its battens or wetted by the running water, rim and pedestal against wall and floor when reinstalled."""
    out = {}
    for r in [x["id"] for x in THERMAL["regions"]]:
        b = {"exposedFraction": 1, "sunlitFraction": 0}
        if r == "pallet":
            b = {"exposedFraction": 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.1, "tempC": 18}}
        if r == "bowl" and pose == "stored":
            b = {"exposedFraction": 0.97, "sunlitFraction": 0, "contact": {"fraction": 0.03, "tempC": 18}}
        if r == "bowl" and pose == "reinstalled":
            b = {"exposedFraction": 1, "sunlitFraction": 0, "wettedness": 0.5}
        if r == "rim" and pose.startswith("reinstalled"):
            b = {"exposedFraction": 0.93, "sunlitFraction": 0, "contact": {"fraction": 0.07, "tempC": 20}}
        if r == "pedestal":
            b = {"exposedFraction": 0.98, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": 20 if pose.startswith("reinstalled") else 18}}
        out[r] = b
    return out


def document():
    """📄 The whole asset document."""
    po, bo, pe, tr = ORIGIN["pallet"], ORIGIN["basin"], ORIGIN["pedestal"], ORIGIN["trap"]
    rig = {"kind": "mechanical", "root": "floor", "bones": [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.03, "joint": {"type": "fixed"}},
        {"id": "pallet", "parent": "floor", "title": T("Half pallet 800 x 600 x 144 mm with two battens 60 x 80 mm and two chocks 40 x 40 mm (stay behind)", "Halbpalette 800 x 600 x 144 mm mit zwei Kanthölzern 60 x 80 mm und zwei Keilen 40 x 40 mm (bleiben stehen)"),
         "x": po[0], "y": po[1], "angleDeg": 0, "lengthM": 0.8, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_POOL), "comX": r6(COM_POOL[0]), "comY": r6(COM_POOL[1] - po[1]), "distribution": "uniform", "source": "literature", "reference": "en-13698-1"}},
        {"id": "basin-travel", "parent": "floor", "title": T("Travel of the basin along the floor (massless)", "Weg des Beckens über den Boden (masselos)"),
         "x": bo[0], "y": bo[1], "angleDeg": 0, "lengthM": 0.03, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.6}},
        {"id": "basin", "parent": "basin-travel", "title": T("Basin with rim, ledge and bowl, both pillar taps and the waste; origin on the wall edge at rim height", "Becken mit Rand, Bank und Mulde, beiden Standventilen und dem Ablaufventil; Ursprung an der Wandkante auf Randhöhe"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.48, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.05, "maxM": 0.9},
         "mass": {"kg": r6(M_BASIN), "comX": r6(COM_BASIN[0]), "comY": r6(COM_BASIN[1]), "distribution": "uniform", "source": "authored-estimate", "reference": "basin-catalogues"},
         "section": {"areaM2": 0.0132, "secondMomentM4": 0.000045, "extremeFibreM": 0.11, "material": CHINA, "title": T("Vitreous-china shell 12 mm across the bowl, 600 mm wide and 190 mm high", "Keramikschale 12 mm quer durch die Mulde, 600 mm breit und 190 mm hoch")}},
        {"id": "pedestal-travel", "parent": "floor", "title": T("Travel of the pedestal along the floor (massless)", "Weg der Säule über den Boden (masselos)"),
         "x": pe[0], "y": pe[1], "angleDeg": 0, "lengthM": 0.03, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.8}},
        {"id": "pedestal", "parent": "pedestal-travel", "title": T("Pedestal 670 mm high, a U-shaped shell open to the wall; origin at the back of its foot", "Säule 670 mm hoch, eine zur Wand offene U-Schale; Ursprung an der Rückseite ihres Fußes"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.14, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 0.2},
         "mass": {"kg": M_PEDESTAL, "comX": COM_PEDESTAL[0], "comY": COM_PEDESTAL[1], "distribution": "point", "source": "authored-estimate", "reference": "basin-catalogues"},
         "section": {"areaM2": 0.0049, "secondMomentM4": 0.0000135, "extremeFibreM": 0.085, "material": CHINA, "title": T("U shell 12 mm, 190 mm wide and 140 mm deep", "U-Schale 12 mm, 190 mm breit und 140 mm tief")}},
        {"id": "trap-travel", "parent": "floor", "title": T("Travel of the bottle trap along the floor (massless)", "Weg des Flaschensiphons über den Boden (masselos)"),
         "x": tr[0], "y": tr[1], "z": tr[2], "angleDeg": 0, "lengthM": 0.03, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.8}},
        {"id": "trap", "parent": "trap-travel", "title": T("Bottle trap G 1 1/4 with outlet tube and wall flange; origin on top of its union nut", "Flaschensiphon G 1 1/4 mit Abgangsrohr und Wandrosette; Ursprung auf seiner Überwurfmutter"),
         "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.177, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.05, "maxM": 0.6, "swayMinM": -0.25, "swayMaxM": 0},
         "mass": {"kg": M_TRAP, "comX": COM_TRAP[0], "comY": COM_TRAP[1], "distribution": "point", "source": "authored-estimate", "reference": "basin-catalogues"}},
    ]}
    anchors = []
    for k, (x, z) in enumerate(((0.05, -0.25), (0.05, 0.25), (0.75, -0.25), (0.75, 0.25))):
        anchors.append({"id": f"pallet-ground-{k}", "bone": "pallet", "x": x, "y": r6(-po[1]), "z": z, "kind": "contact", "support": "contact", "footprintLengthM": 0.1, "footprintWidthM": 0.1, "frictionCoefficient": 0.5,
                        "title": T(f"Pallet bottom board {'right' if z < 0 else 'left'} {'rear' if x < 0.4 else 'front'} on the hall floor", f"Palettenbodenbrett {'rechts' if z < 0 else 'links'} {'hinten' if x < 0.4 else 'vorn'} auf dem Hallenboden")})
    for side, z in (("right", -0.30), ("left", 0.30)):
        anchors.append({"id": f"grip-{side}", "bone": "basin", "x": 0.25, "y": -0.05, "z": z, "kind": "support", "support": "pin",
                        "title": T(f"Hand under the {side} side of the rim", f"Hand unter der {'rechten' if side == 'right' else 'linken'} Seite des Randes")})
        anchors.append({"id": f"wall-bolt-{side}", "bone": "basin", "x": 0, "y": -0.03, "z": r6(z * 0.14 / 0.30), "kind": "support", "support": "pin",
                        "title": T(f"{side.capitalize()} hanger bolt M10 in the wall", f"{'Rechte' if side == 'right' else 'Linke'} Stockschraube M10 in der Wand")})
    anchors.append({"id": "pedestal-foot", "bone": "pedestal", "x": 0.075, "y": 0, "z": 0, "kind": "contact", "support": "contact", "footprintLengthM": 0.17, "footprintWidthM": 0.23, "frictionCoefficient": 0.4,
                    "title": T("Foot of the pedestal on the bathroom floor", "Fuß der Säule auf dem Badezimmerboden")})
    anchors.append({"id": "bowl-centre", "bone": "basin", "x": 0.275, "y": -0.178, "z": 0, "kind": "emitter", "title": T("Floor of the bowl around the waste", "Boden der Mulde um den Ablauf")})
    anchors.append({"id": "front-rim", "bone": "basin", "x": 0.46, "y": 0, "z": 0, "kind": "load", "title": T("Middle of the front rim", "Mitte des vorderen Randes")})
    for side, z in (("hot", HOT_Z), ("cold", COLD_Z)):
        anchors.append({"id": f"{side}-supply", "bone": "basin", "x": 0.055, "y": -0.105, "z": z, "kind": "load",
                        "title": T(f"{side.capitalize()} supply connection G 1/2 under the ledge", f"{'Warm' if side == 'hot' else 'Kalt'}wasseranschluss G 1/2 unter der Bank")})
    ground = [f"pallet-ground-{k}" for k in range(4)]
    grips = ["grip-right", "grip-left"]
    fixed = ["wall-bolt-right", "wall-bolt-left", "pedestal-foot"]
    loads = [
        {"id": "leaning-person", "kind": "occupant", "title": T("A person leaning on the front rim, 300 N", "Eine Person stützt sich auf den vorderen Rand, 300 N"), "anchor": "front-rim", "fxN": 0, "fyN": -300, "source": "authored-estimate", "reference": "en-14688"},
        {"id": "water", "kind": "carried", "title": T("Water in bowl and trap, 2 l", "Wasser in Mulde und Siphon, 2 l"), "bone": "basin", "x": 0.275, "y": -0.2, "fxN": 0, "fyN": -19.6, "source": "authored-estimate", "reference": "en-274-1"},
        {"id": "hot-hose", "kind": "imposed", "title": T("Hot supply hose, 5 N", "Warmwasser-Anschlussschlauch, 5 N"), "anchor": "hot-supply", "fxN": 0, "fyN": -5, "source": "authored-estimate"},
        {"id": "cold-hose", "kind": "imposed", "title": T("Cold supply hose, 5 N", "Kaltwasser-Anschlussschlauch, 5 N"), "anchor": "cold-supply", "fxN": 0, "fyN": -5, "source": "authored-estimate"},
    ]
    REIN = {"basin-travel": {"dx": r6(XW - XB)}, "basin": {"dy": r6(RIM - YB)}, "pedestal-travel": {"dx": r6(XW + 0.207 - XP)}, "pedestal": {"dy": r6(-YP)},
            "trap-travel": {"dx": r6(XW + 0.275 - XT)}, "trap": {"dy": r6(RIM - 0.25 - YT), "dz": r6(-ZT)}}

    def state(pose, level):
        return {"operating": {"hot-water": level}, "regions": binding(pose), "emitters": {"steam": 1 if level else 0}}

    poses = [
        {"id": "stored", "title": T("Stored on the half pallet", "Auf der Halbpalette gelagert"), "description": T(
            "The basin stands rim up with its bowl on two battens, taps and waste still fitted; the pedestal stands upright between two chocks behind it and the unscrewed bottle trap stands on the deck beside the pedestal.",
            "Das Becken steht mit dem Rand nach oben mit seiner Mulde auf zwei Kanthölzern, Hähne und Ablauf noch montiert; die Säule steht dahinter aufrecht zwischen zwei Keilen, und der abgeschraubte Flaschensiphon steht neben der Säule auf dem Deck."),
         "bones": {}, "ground": "authored", "contacts": ground, "thermal": state("stored", 0), "loads": []},
        {"id": "lifted", "title": T("Basin lifted off by two people", "Becken von zwei Personen abgehoben"), "description": T(
            f"Two people take the {M_BASIN:.1f} kg basin with one hand each under the rim and lift it 0.40 m off the battens; pedestal, trap, battens and pallet stay where they are.",
            f"Zwei Personen fassen das {M_BASIN:.1f} kg schwere Becken mit je einer Hand unter dem Rand und heben es 0,40 m von den Kanthölzern; Säule, Siphon, Kanthölzer und Palette bleiben stehen."),
         "bones": {"basin": {"dy": 0.40}}, "ground": "authored", "contacts": ground + grips, "thermal": state("lifted", 0), "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled, hot water running", "Wieder eingebaut, Warmwasser läuft"), "description": T(
            "The basin hangs on two hanger bolts with its rim 850 mm above the floor, 0.5 m beside the pallet, and rests on the pedestal that hides the screwed-on trap; the hot tap is open, water of 55 degC runs through the bowl and warm moist air rises from it while a person leans on the front rim.",
            "Das Becken hängt an zwei Stockschrauben mit dem Rand 850 mm über dem Boden, 0,5 m neben der Palette, und ruht auf der Säule, die den angeschraubten Siphon verdeckt; der Warmwasserhahn ist offen, Wasser von 55 °C läuft durch die Mulde, und warme feuchte Luft steigt auf, während sich eine Person auf den vorderen Rand stützt."),
         "bones": REIN, "ground": "authored", "contacts": ground + fixed, "thermal": state("reinstalled", 1), "loads": loads},
        {"id": "reinstalled-cold", "title": T("Reinstalled, taps closed", "Wieder eingebaut, Hähne geschlossen"), "description": T(
            "The same basin on its bolts and pedestal with both taps closed: dry and at room temperature, the trap holding its water seal.",
            "Dasselbe Becken an seinen Schrauben und auf seiner Säule mit geschlossenen Hähnen: trocken und auf Raumtemperatur, der Siphon mit seinem Sperrwasser."),
         "bones": REIN, "ground": "authored", "contacts": ground + fixed, "thermal": state("reinstalled-cold", 0), "loads": loads[1:]},
    ]
    clips = [
        {"id": "lift", "title": T("Lift the basin off the battens", "Das Becken von den Kanthölzern heben"), "description": T(
            "Two people reach under the rim after two seconds and lift the basin 0.40 m off its battens in four seconds.",
            "Zwei Personen greifen nach zwei Sekunden unter den Rand und heben das Becken in vier Sekunden 0,40 m von seinen Kanthölzern."),
         "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 2, "pose": "stored", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}, {"t": 8, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 8} for a in ground] + [{"anchor": a, "fromS": 2, "toS": 8} for a in grips],
         "phases": [{"id": "grip", "fromS": 0, "toS": 2, "title": T("Taking hold", "Anfassen")}, {"id": "lift", "fromS": 2, "toS": 6, "title": T("Lifting", "Heben")}, {"id": "hold", "fromS": 6, "toS": 8, "title": T("Holding", "Halten")}],
         "events": [{"t": 2.1, "kind": "contact-off", "title": T("Bowl leaves the battens", "Mulde verlässt die Kanthölzer"), "target": "basin"}],
         "tracks": []},
        {"id": "run-hot-water", "title": T("Running hot water after reinstallation", "Warmwasser laufen lassen nach dem Wiedereinbau"), "description": T(
            "The reinstalled basin starts cold; after five seconds the hot tap is opened, the water reaches 55 degC within twenty seconds and tap, bowl, waste and trap warm up while warm moist air begins to rise from the bowl.",
            "Das wieder eingebaute Becken startet kalt; nach fünf Sekunden wird der Warmwasserhahn geöffnet, das Wasser erreicht in zwanzig Sekunden 55 °C, und Hahn, Mulde, Ablauf und Siphon erwärmen sich, während warme feuchte Luft aus der Mulde zu steigen beginnt."),
         "durationS": 120, "fps": 5, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-cold", "ease": "step"}, {"t": 5, "pose": "reinstalled", "ease": "step"}, {"t": 120, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 120} for a in ground + fixed],
         "phases": [{"id": "cold", "fromS": 0, "toS": 5, "title": T("Cold", "Kalt")}, {"id": "warm-up", "fromS": 5, "toS": 25, "title": T("Water warming up", "Wasser wird warm")}, {"id": "hot", "fromS": 25, "toS": 120, "title": T("Hot water running", "Warmwasser läuft")}],
         "events": [{"t": 5, "kind": "operating", "title": T("Hot tap opened", "Warmwasserhahn geöffnet"), "target": "hot-water"}, {"t": 25, "kind": "thermal", "title": T("Water reaches 55 degC", "Wasser erreicht 55 °C"), "target": "hot-water"}],
         "tracks": [{"target": "operating:hot-water", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0}, {"t": 25, "v": 1}, {"t": 120, "v": 1}]},
                    {"target": "emitter:steam", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 5, "v": 0}, {"t": 40, "v": 1}, {"t": 120, "v": 1}]}]},
    ]
    asset = {
        "id": SLUG, "category": "components", "title": T("Reclaimed Washbasin with Pedestal", "Gebrauchtes Waschbecken mit Säule"), "summary": SUMMARY,
        "tags": tags(), "provenance": with_source_statement(PROVENANCE),
        "dimensions": {"heightM": 0.814, "widthM": 0.8, "depthM": 0.6, "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": rig,
        "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
        "anchors": anchors,
        "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}


if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf8") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    counts = {s: {k: len(doc["asset"]["volumes"][str(s)][k]) for k in ("body", "thermal", "structure")} for s in (50, 100, 200, 500)}
    print(f"[DEBUG] pallet {M_PALLET:.2f} battens {M_BATTENS:.2f} chocks {M_CHOCKS:.2f} pool {M_POOL:.2f}; basin {M_BASIN:.2f}; pedestal {M_PEDESTAL:.2f}; trap {M_TRAP:.2f}; total {M_TOTAL:.2f} kg; com pool {COM_POOL}; com basin {COM_BASIN}; solids {counts}")
