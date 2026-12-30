"""🗼 Authoritative generator of the staffage asset `used-cooling-tower`.

A used open induced-draught counterflow cooling tower of about 115 kW: a GRP casing 1.30 x 1.30 m on a galvanised skid
frame, a basin, four louvre faces between hollow corner posts, a film fill, a spray header, a drift eliminator and a
deck with a bolt collar; the fan ring with motor, axial fan and wire guard is unbolted and stands beside the tower.
Stored on two squared bearers, lifted by four lugs, reinstalled with the ring on top, running water and a wet plume.
Every hand-chosen number is stated here; running the script rewrites `🔣️.json` next to it.

@see ../../brief.md
@see ../../../../../🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION/brief.md
"""

import importlib.util
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
SLUG = "used-cooling-tower"
TAGS = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
_SPEC = importlib.util.spec_from_file_location("texts", HERE / f"author-{SLUG}-texts.py")
_TEXTS = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_TEXTS)
DECISIONS, VOLUME_DECISIONS, POSE_TEXT, CLIP_TEXT = _TEXTS.DECISIONS, _TEXTS.VOLUME_DECISIONS, _TEXTS.POSE_TEXT, _TEXTS.CLIP_TEXT
ASSUMPTIONS_THERMAL, ASSUMPTIONS_STRUCTURE, SUMMARY, NOTES, REFERENCES = _TEXTS.ASSUMPTIONS_THERMAL, _TEXTS.ASSUMPTIONS_STRUCTURE, _TEXTS.SUMMARY, _TEXTS.NOTES, _TEXTS.REFERENCES

BEAR, BEAR_LEN = 0.10, 1.40
SIDE, HALF, TCX = 1.30, 0.65, 0.65
GRP = 0.008
SKID_H, SKID_W, SKID_CAP = 0.12, 0.06, 0.008
BASIN_V1 = 0.50
LOUV_V1 = 0.98
POST = 0.125
DECK_V0, DECK_V1 = 2.042, 2.05
COLLAR_V1 = 2.084
COLLAR_R0, COLLAR_R1 = 0.46, 0.53
LUG_V1 = 2.11
FILL_V = (1.03, 1.63)
ELIM_V = (1.84, 1.96)
SPRAY_V = 1.74
RCX = 2.10
RING_H, RING_TOP = 0.304, 0.32
BRIDGE_Y = (0.272, 0.292)
FAN_R, HUB_R, HUB_Y = 0.44, 0.07, (0.045, 0.10)
SITE_DX, LIFT_DY = 1.60, 0.40
RHO_GRP, RHO_STEEL, RHO_SPRUCE = 1500.0, 7850.0, 450.0
G = 9.81
WATER_L = 277.0
AIR_M3S = 3.9


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def r6(x):
    """🎯 Round to micrometres."""
    return round(x, 6)


def T(v):
    """⬆️ A height above the skid underside as a rest height above the yard (the tower stands on the bearers)."""
    return r6(v + BEAR)


BONE_AT = {"bearer-rear": (0.15, 0.0), "bearer-front": (1.05, 0.0), "tower": (0.0, BEAR), "louvres": (0.0, BEAR + BASIN_V1), "fan-ring": (RCX - 0.49, 0.282), "fan": (RCX, HUB_Y[0])}


def part(kind, id_, bone, material, tone, region, part_="member", **geo):
    """🧩 One physical part in rest coordinates of the yard: x ahead, y up, z to the left."""
    p = {"kind": kind, "id": id_, "bone": bone, "material": material, "tone": tone, "region": region, "part": part_, "inside": False, "flags": {}, "role": "body", "only": None, "own": False, "stroke": False, "skip": ()}
    p.update(geo)
    k = kind
    if k in ("box", "tube", "deck"):
        p["bb"] = (*p["x"], *p["y"], *p["z"])
    elif k == "cylx":
        p["bb"] = (*p["x"], p["cy"] - p["r"], p["cy"] + p["r"], p["cz"] - p["r"], p["cz"] + p["r"])
    elif k == "cylz":
        p["bb"] = (p["cx"] - p["r"], p["cx"] + p["r"], p["cy"] - p["r"], p["cy"] + p["r"], *p["z"])
    elif k == "rev":
        rm = max(r for _, r in p["prof"])
        ys = [y for y, _ in p["prof"]]
        p["bb"] = (p["cx"] - rm, p["cx"] + rm, min(ys), max(ys), p["cz"] - rm, p["cz"] + rm)
    elif k == "torus":
        e = p["R"] + p["r"]
        p["bb"] = (p["cx"] - e, p["cx"] + e, p["cy"] - p["r"], p["cy"] + p["r"], -e, e)
    elif k == "studs":
        e = p["R"] + p["r"]
        p["bb"] = (p["cx"] - e, p["cx"] + e, *p["y"], -e, e)
    elif k == "slats":
        top = p["low"] + (p["n"] - 1) * p["pitch"] + p["vert"]
        a0, a1 = p["span"]
        d = p["depth"]
        p["bb"] = {"right": (a0, a1, p["low"], top, -HALF, -HALF + d), "left": (a0, a1, p["low"], top, HALF - d, HALF), "front": (SIDE - d, SIDE, p["low"], top, a0, a1), "rear": (0.0, d, p["low"], top, a0, a1)}[p["side"]]
    elif k == "hub":
        p["bb"] = (RCX - p["r"], RCX + p["r"], *p["y"], -p["r"], p["r"])
    elif k == "blades":
        h = p["chord"] / 2 * math.sin(math.radians(p["pitch"])) + p["t"] / 2
        p["bb"] = (RCX - p["r1"], RCX + p["r1"], p["yc"] - h, p["yc"] + h, -p["r1"], p["r1"])
    return p


def box(id_, bone, material, tone, region, x, y, z, part_="member", **kw):
    """📦 A box between two corners."""
    return part("box", id_, bone, material, tone, region, part_, x=x, y=y, z=z, **kw)


def tube(id_, bone, material, tone, region, x, y, z, wall, part_="member", **kw):
    """🔲 A rectangular hollow section standing upright: the wall all round, open at top and bottom."""
    return part("tube", id_, bone, material, tone, region, part_, x=x, y=y, z=z, wall=wall, **kw)


def cylx(id_, bone, material, tone, region, x, cy, cz, r, part_="joint", **kw):
    """🥫 A turned part with its axis ahead."""
    return part("cylx", id_, bone, material, tone, region, part_, x=x, cy=cy, cz=cz, r=r, **kw)


def cylz(id_, bone, material, tone, region, z, cx, cy, r, part_="joint", **kw):
    """🥫 A turned part with its axis across."""
    return part("cylz", id_, bone, material, tone, region, part_, z=z, cx=cx, cy=cy, r=r, **kw)


def rev(id_, bone, material, tone, region, cx, prof, part_="member", outline=None, **kw):
    """🏺 A turned part about a vertical axis: `prof` is (height, radius), a loop when it closes on itself."""
    return part("rev", id_, bone, material, tone, region, part_, cx=cx, cz=0.0, prof=prof, outline=outline or prof, **kw)


def torus(id_, bone, material, tone, region, cx, cy, big, small, part_="joint", **kw):
    """⭕ A wire hoop lying flat about a vertical axis."""
    return part("torus", id_, bone, material, tone, region, part_, cx=cx, cy=cy, R=big, r=small, **kw)


def slats(id_, side, n, pitch, low, width, thick, angle, span, tone=0.7, **kw):
    """🪟 A row of louvre slats of one face, each a flat board `width` x `thick` tilted by `angle`: outer edge high at the face, inner edge low inside, so splash water runs back."""
    a = math.radians(angle)
    depth, vert = width * math.cos(a) + thick * math.sin(a), width * math.sin(a) + thick * math.cos(a)
    return part("slats", id_, "louvres", "grp-weathered", tone, "louvres", "member", side=side, n=n, pitch=pitch, low=low, width=width, thick=thick, angle=angle, depth=depth, vert=vert, span=span, **kw)


def flag(p, **flags):
    """🚩 The same part with solid flags (`sheet`, `slender`, `envelope`), 2D switches (`inside`) or another line role."""
    for key, value in flags.items():
        if key in ("inside", "role", "members", "only", "own", "stroke", "skip"):
            p[key] = value
        else:
            p["flags"][key] = value
    return p


def bearers():
    """🪵 The two squared bearers across the skids, the same timber at every scale (100 mm is above every feature)."""
    return [box(f"bearer-{n}-timber", f"bearer-{n}", "spruce-weathered", 0.55, "bearers", (x, x + BEAR), (0.0, BEAR), (-BEAR_LEN / 2, BEAR_LEN / 2)) for n, x in (("rear", 0.15), ("front", 1.05))]


RING_LOOP = [(0.0, 0.462), (0.0, 0.53), (0.008, 0.53), (0.008, 0.478), (RING_H, 0.50), (RING_H, 0.492), (0.0, 0.462)]
RING_OUTLINE = [(0.0, 0.53), (0.008, 0.53), (0.008, 0.478), (RING_H, 0.50)]
SIDES = ("right", "left", "front", "rear")


def tower_shell(posts_hollow, collar_stroke=False):
    """🧱 The parts every scale down to 1:200 shares in kind, each call with the numbers of the tower itself: basin, posts, casing, deck and collar."""
    out = [tube("basin", "tower", "grp-weathered", 0.72, "basin", (0.0, SIDE), (T(SKID_H), T(BASIN_V1)), (-HALF, HALF), GRP)]
    out.append(flag(box("basin-floor", "tower", "grp-weathered", 0.72, "basin", (GRP, SIDE - GRP), (T(SKID_H), T(SKID_H + GRP)), (-HALF + GRP, HALF - GRP)), sheet=True, inside=True))
    for n, x0, z0 in (("rr", 0.0, -HALF), ("rl", 0.0, HALF - POST), ("fr", SIDE - POST, -HALF), ("fl", SIDE - POST, HALF - POST)):
        if posts_hollow:
            out.append(tube(f"post-{n}", "tower", "grp-weathered", 0.75, "casing", (x0, x0 + POST), (T(BASIN_V1), T(LOUV_V1)), (z0, z0 + POST), GRP))
        else:
            out.append(box(f"post-{n}", "tower", "grp-weathered", 0.75, "casing", (x0, x0 + POST), (T(BASIN_V1), T(LOUV_V1)), (z0, z0 + POST)))
    out.append(tube("casing", "tower", "grp-weathered", 0.8, "casing", (0.0, SIDE), (T(LOUV_V1), T(DECK_V0)), (-HALF, HALF), GRP))
    out.append(part("deck", "deck", "tower", "grp-weathered", 0.82, "top-deck", "joint", x=(0.0, SIDE), y=(T(DECK_V0), T(DECK_V1)), z=(-HALF, HALF), hole=(TCX, 0.0, COLLAR_R0)))
    out.append(rev("collar", "tower", "grp-weathered", 0.78, "top-deck", TCX, [(T(DECK_V1), COLLAR_R0), (T(COLLAR_V1), COLLAR_R0), (T(COLLAR_V1), COLLAR_R1), (T(DECK_V1), COLLAR_R1), (T(DECK_V1), COLLAR_R0)], "joint", outline=[(T(DECK_V1), COLLAR_R1), (T(COLLAR_V1), COLLAR_R1)]))
    if collar_stroke:
        flag(out[-1], stroke="sides")
    return out


def parts_50():
    """🔩 1:50, smallest feature 7.5 mm: every part down to the 8 mm laminate, the 8 mm guard wire, the collar studs, the lugs and the 8 mm end plates welded into the skid ends."""
    out = bearers()
    for n, z0 in (("r", -HALF), ("l", HALF - SKID_W)):
        out.append(tube(f"skid-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (0.0, SIDE), (T(0), T(SKID_H)), (z0, z0 + SKID_W), 0.005, axis="x"))
        for end, x0 in (("rear", 0.0), ("front", SIDE - SKID_CAP)):
            out.append(flag(box(f"skid-{n}-cap-{end}", "tower", "galvanised-steel", 0.45, "steel-frame", (x0, x0 + SKID_CAP), (T(0.005), T(SKID_H - 0.005)), (z0 + 0.005, z0 + SKID_W - 0.005), "joint"), inside=True))
    for n, x0 in (("rear", 0.0), ("front", SIDE - SKID_W)):
        out.append(box(f"cross-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (x0, x0 + SKID_W), (T(0), T(SKID_H)), (-HALF + SKID_W, HALF - SKID_W), "joint"))
    out += tower_shell(True)
    for side in SIDES:
        span = (POST, SIDE - POST) if side in ("right", "left") else (-HALF + POST, HALF - POST)
        out.append(slats(f"louvres-{side}", side, 4, 0.118, T(BASIN_V1), 0.17, GRP, 45.0, span))
    out.append(box("hatch", "tower", "grp-weathered", 0.85, "casing", (0.40, 0.90), (T(1.27), T(1.67)), (-HALF - 0.012, -HALF), "joint"))
    for n, z0 in (("r", -0.32), ("l", 0.28)):
        out.append(flag(box(f"fill-support-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (GRP, SIDE - GRP), (T(0.99), T(FILL_V[0])), (z0, z0 + 0.04), "joint"), inside=True))
        out.append(flag(box(f"eliminator-support-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (GRP, SIDE - GRP), (T(ELIM_V[0] - 0.02), T(ELIM_V[0])), (z0, z0 + 0.03), "joint"), inside=True))
    out.append(flag(box("fill", "tower", "pvc-fill-scaled", 0.4, "fill", (GRP, SIDE - GRP), (T(FILL_V[0]), T(FILL_V[1])), (-HALF + GRP, HALF - GRP)), inside=True))
    out.append(flag(cylx("spray-header", "tower", "pvc-grey", 0.6, "spray-pipe", (GRP, SIDE), T(SPRAY_V), 0.0, 0.03, "member"), inside=True))
    for k, x in enumerate((0.20, 0.50, 0.80, 1.10), 1):
        out.append(flag(cylz(f"spray-lateral-{k}", "tower", "pvc-grey", 0.6, "spray-pipe", (-0.60, 0.60), x, T(SPRAY_V), 0.016), inside=True))
    out.append(cylx("spray-stub", "tower", "pvc-grey", 0.6, "spray-pipe", (SIDE, 1.38), T(SPRAY_V), 0.0, 0.03))
    out.append(cylx("spray-cap", "tower", "pvc-grey", 0.5, "spray-pipe", (1.38, 1.395), T(SPRAY_V), 0.0, 0.05))
    out.append(flag(box("eliminator", "tower", "pvc-grey", 0.45, "eliminator", (GRP, SIDE - GRP), (T(ELIM_V[0]), T(ELIM_V[1])), (-HALF + GRP, HALF - GRP)), inside=True))
    out.append(flag(part("studs", "collar-studs", "tower", "galvanised-steel", 0.4, "top-deck", "joint", cx=TCX, y=(T(COLLAR_V1), T(COLLAR_V1 + 0.025)), R=0.50, r=0.005, n=8), role="detail"))
    for n, x0, z0 in (("rr", 0.02, -0.605), ("rl", 0.02, 0.595), ("fr", 1.20, -0.605), ("fl", 1.20, 0.595)):
        out.append(box(f"lug-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (x0, x0 + 0.08), (T(DECK_V1), T(LUG_V1)), (z0, z0 + 0.01), "joint"))
    out.append(cylx("outlet-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.40), T(0.22), 0.30, 0.045))
    out.append(cylx("outlet-blank", "tower", "galvanised-steel", 0.45, "connections", (1.40, 1.416), T(0.22), 0.30, 0.10))
    out.append(cylx("overflow-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.36), T(0.44), -0.35, 0.03))
    out.append(cylx("make-up-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.35), T(0.44), 0.48, 0.016))
    out.append(rev("ring-shell", "fan-ring", "grp-weathered", 0.78, "fan-ring", RCX, RING_LOOP, outline=RING_OUTLINE))
    for n, z0 in (("r", -0.09), ("l", 0.05)):
        out.append(flag(box(f"bridge-{n}", "fan-ring", "galvanised-steel", 0.4, "fan-motor", (RCX - 0.489, RCX + 0.489), BRIDGE_Y, (z0, z0 + 0.04)), inside="plan"))
    out.append(flag(rev("motor", "fan-ring", "painted-steel", 0.35, "fan-motor", RCX, [(HUB_Y[1], 0.09), (BRIDGE_Y[0], 0.09)], "joint"), inside="plan"))
    out.append(flag(box("terminal-box", "fan-ring", "painted-steel", 0.3, "fan-motor", (RCX - 0.04, RCX + 0.04), (0.16, 0.23), (0.085, 0.14), "joint"), inside="plan"))
    out.append(flag(part("hub", "fan-hub", "fan", "aluminium", 0.5, "fan", "member", y=HUB_Y, r=HUB_R), inside="plan"))
    out.append(flag(part("blades", "fan-blades", "fan", "aluminium", 0.6, "fan", "member", yc=0.065, r0=HUB_R, r1=FAN_R, chord=0.14, t=0.012, pitch=15.0), inside="plan"))
    for k, big in enumerate((0.13, 0.25, 0.37, 0.496), 1):
        out.append(flag(torus(f"guard-ring-{k}", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, 0.308, big, 0.004), role="detail"))
    out.append(flag(box("guard-rod-x", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.50, RCX + 0.50), (0.312, RING_TOP), (-0.004, 0.004), "joint"), stroke=True, role="detail"))
    out.append(flag(box("guard-rod-z", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.004, RCX + 0.004), (0.312, RING_TOP), (-0.50, 0.50), "joint"), stroke=True, role="detail"))
    out.append(flag(rev("plume-outlet", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, [(0.292, 0.09), (0.30, 0.09)], "joint"), sheet=True, only="thermal", own=["plume"]))
    return out


def parts_100():
    """🔩 1:100, smallest feature 15 mm: skids as solid bars, lugs and hatch thickened to 15 mm, blades 15 mm, three guard hoops, no studs."""
    out = bearers()
    for n, z0 in (("r", -HALF), ("l", HALF - SKID_W)):
        out.append(box(f"skid-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (0.0, SIDE), (T(0), T(SKID_H)), (z0, z0 + SKID_W)))
    for n, x0 in (("rear", 0.0), ("front", SIDE - SKID_W)):
        out.append(box(f"cross-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (x0, x0 + SKID_W), (T(0), T(SKID_H)), (-HALF + SKID_W, HALF - SKID_W), "joint"))
    out += tower_shell(True)
    for side in SIDES:
        span = (POST, SIDE - POST) if side in ("right", "left") else (-HALF + POST, HALF - POST)
        out.append(flag(slats(f"louvres-{side}", side, 4, 0.118, T(0.50), 0.17, GRP, 45.0, span), sheet=True))
    out.append(box("hatch", "tower", "grp-weathered", 0.85, "casing", (0.40, 0.90), (T(1.27), T(1.67)), (-HALF - 0.015, -HALF), "joint"))
    for n, z0 in (("r", -0.32), ("l", 0.28)):
        out.append(flag(box(f"fill-support-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (GRP, SIDE - GRP), (T(0.99), T(1.03)), (z0, z0 + 0.04), "joint"), inside=True))
        out.append(flag(box(f"eliminator-support-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (GRP, SIDE - GRP), (T(1.82), T(1.84)), (z0, z0 + 0.03), "joint"), inside=True))
    out.append(flag(box("fill", "tower", "pvc-fill-scaled", 0.4, "fill", (GRP, SIDE - GRP), (T(1.03), T(1.63)), (-HALF + GRP, HALF - GRP)), inside=True))
    out.append(flag(cylx("spray-header", "tower", "pvc-grey", 0.6, "spray-pipe", (GRP, SIDE), T(1.74), 0.0, 0.03, "member"), inside=True))
    for k, x in enumerate((0.20, 0.50, 0.80, 1.10), 1):
        out.append(flag(cylz(f"spray-lateral-{k}", "tower", "pvc-grey", 0.6, "spray-pipe", (-0.60, 0.60), x, T(1.74), 0.016), inside=True))
    out.append(cylx("spray-stub", "tower", "pvc-grey", 0.6, "spray-pipe", (SIDE, 1.38), T(1.74), 0.0, 0.03))
    out.append(cylx("spray-cap", "tower", "pvc-grey", 0.5, "spray-pipe", (1.38, 1.395), T(1.74), 0.0, 0.05))
    out.append(flag(box("eliminator", "tower", "pvc-grey", 0.45, "eliminator", (GRP, SIDE - GRP), (T(1.84), T(1.96)), (-HALF + GRP, HALF - GRP)), inside=True))
    for n, x0, z0 in (("rr", 0.02, -0.6075), ("rl", 0.02, 0.5925), ("fr", 1.20, -0.6075), ("fl", 1.20, 0.5925)):
        out.append(box(f"lug-{n}", "tower", "galvanised-steel", 0.4, "steel-frame", (x0, x0 + 0.08), (T(2.05), T(2.11)), (z0, z0 + 0.015), "joint"))
    out.append(cylx("outlet-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.40), T(0.22), 0.30, 0.045))
    out.append(cylx("outlet-blank", "tower", "galvanised-steel", 0.45, "connections", (1.40, 1.416), T(0.22), 0.30, 0.10))
    out.append(cylx("overflow-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.36), T(0.44), -0.35, 0.03))
    out.append(cylx("make-up-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.35), T(0.44), 0.48, 0.016))
    out.append(rev("ring-shell", "fan-ring", "grp-weathered", 0.78, "fan-ring", RCX, RING_LOOP, outline=RING_OUTLINE))
    for n, z0 in (("r", -0.09), ("l", 0.05)):
        out.append(flag(box(f"bridge-{n}", "fan-ring", "galvanised-steel", 0.4, "fan-motor", (RCX - 0.489, RCX + 0.489), (0.272, 0.292), (z0, z0 + 0.04)), inside="plan"))
    out.append(flag(rev("motor", "fan-ring", "painted-steel", 0.35, "fan-motor", RCX, [(0.10, 0.09), (0.272, 0.09)], "joint"), inside="plan"))
    out.append(flag(box("terminal-box", "fan-ring", "painted-steel", 0.3, "fan-motor", (RCX - 0.04, RCX + 0.04), (0.16, 0.23), (0.085, 0.14), "joint"), inside="plan"))
    out.append(flag(part("hub", "fan-hub", "fan", "aluminium", 0.5, "fan", "member", y=HUB_Y, r=HUB_R), inside="plan"))
    out.append(flag(part("blades", "fan-blades", "fan", "aluminium", 0.6, "fan", "member", yc=0.0675, r0=HUB_R, r1=FAN_R, chord=0.14, t=0.015, pitch=15.0), inside="plan"))
    for k, big in enumerate((0.25, 0.37, 0.496), 1):
        out.append(flag(torus(f"guard-ring-{k}", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, 0.308, big, 0.004), role="detail", slender=True))
    out.append(flag(box("guard-rod-x", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.50, RCX + 0.50), (0.312, 0.32), (-0.004, 0.004), "joint"), stroke=True, role="detail", slender=True))
    out.append(flag(box("guard-rod-z", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.004, RCX + 0.004), (0.312, 0.32), (-0.50, 0.50), "joint"), stroke=True, role="detail", slender=True))
    out.append(flag(rev("plume-outlet", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, [(0.292, 0.09), (0.30, 0.09)], "joint"), sheet=True, only="thermal", own=["plume"]))
    return out


def parts_200():
    """🔩 1:200, smallest feature 30 mm: two thick louvre slats per face, solid posts, one motor bridge, flat blades of 30 mm and 130 mm chord (10 mm less than the pitched ones, so the root corners of neighbours on the 70 mm hub stay 5 mm apart and each blade is a closed body), two guard hoops; hatch, lugs, laterals and supports are gone."""
    out = bearers()
    for n, z0 in (("r", -HALF), ("l", HALF - SKID_W)):
        out.append(box(f"skid-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (0.0, SIDE), (T(0), T(0.12)), (z0, z0 + SKID_W)))
    for n, x0 in (("rear", 0.0), ("front", SIDE - SKID_W)):
        out.append(box(f"cross-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (x0, x0 + SKID_W), (T(0), T(0.12)), (-HALF + SKID_W, HALF - SKID_W), "joint"))
    out += tower_shell(False, True)
    for side in SIDES:
        span = (POST, SIDE - POST) if side in ("right", "left") else (-HALF + POST, HALF - POST)
        out.append(flag(slats(f"louvres-{side}", side, 3, 0.1567, T(0.50), 0.175, 0.03, 60.0, span), envelope=True))
    out.append(flag(box("fill", "tower", "pvc-fill-scaled", 0.4, "fill", (GRP, SIDE - GRP), (T(1.03), T(1.63)), (-HALF + GRP, HALF - GRP)), inside=True))
    out.append(flag(cylx("spray-header", "tower", "pvc-grey", 0.6, "spray-pipe", (GRP, SIDE), T(1.74), 0.0, 0.03, "member"), inside=True))
    for k, x in enumerate((0.20, 0.50, 0.80, 1.10), 1):
        out.append(flag(cylz(f"spray-lateral-{k}", "tower", "pvc-grey", 0.6, "spray-pipe", (-0.60, 0.60), x, T(1.74), 0.016), inside=True))
    out.append(cylx("spray-stub", "tower", "pvc-grey", 0.6, "spray-pipe", (SIDE, 1.365), T(1.74), 0.0, 0.03))
    out.append(cylx("spray-cap", "tower", "pvc-grey", 0.5, "spray-pipe", (1.365, 1.395), T(1.74), 0.0, 0.05))
    out.append(flag(box("eliminator", "tower", "pvc-grey", 0.45, "eliminator", (GRP, SIDE - GRP), (T(1.84), T(1.96)), (-HALF + GRP, HALF - GRP)), inside=True))
    out.append(cylx("outlet-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.386), T(0.22), 0.30, 0.045))
    out.append(cylx("outlet-blank", "tower", "galvanised-steel", 0.45, "connections", (1.386, 1.416), T(0.22), 0.30, 0.10))
    out.append(cylx("overflow-stub", "tower", "pvc-grey", 0.6, "connections", (SIDE, 1.36), T(0.44), -0.35, 0.03))
    out.append(rev("ring-shell", "fan-ring", "grp-weathered", 0.78, "fan-ring", RCX, RING_LOOP, outline=RING_OUTLINE))
    out.append(flag(box("bridge", "fan-ring", "galvanised-steel", 0.4, "fan-motor", (RCX - 0.489, RCX + 0.489), (0.272, 0.302), (-0.07, 0.07)), inside="plan"))
    out.append(flag(rev("motor", "fan-ring", "painted-steel", 0.35, "fan-motor", RCX, [(0.10, 0.09), (0.272, 0.09)], "joint"), inside="plan"))
    out.append(flag(part("hub", "fan-hub", "fan", "aluminium", 0.5, "fan", "member", y=HUB_Y, r=HUB_R), inside="plan"))
    out.append(flag(part("blades", "fan-blades", "fan", "aluminium", 0.6, "fan", "member", yc=0.065, r0=HUB_R, r1=FAN_R, chord=0.13, t=0.03, pitch=0.0), inside="plan"))
    for k, big in enumerate((0.25, 0.37, 0.496), 1):
        out.append(flag(torus(f"guard-ring-{k}", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, 0.308, big, 0.004), role="detail", slender=True))
    out.append(flag(box("guard-rod-x", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.50, RCX + 0.50), (0.312, 0.32), (-0.004, 0.004), "joint"), stroke=True, role="detail", slender=True))
    out.append(flag(box("guard-rod-z", "fan-ring", "galvanised-steel", 0.3, "guard", (RCX - 0.004, RCX + 0.004), (0.312, 0.32), (-0.50, 0.50), "joint"), stroke=True, role="detail", slender=True))
    out.append(flag(rev("plume-outlet", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, [(0.292, 0.09), (0.30, 0.09)], "joint"), sheet=True, only="thermal", own=["plume"]))
    return out


def parts_500():
    """🔩 1:500, smallest feature 75 mm: basin, louvre band and a hollow casing with walls of 75 mm, a deck with a round well inside a collar of 80 x 75 mm, the eliminator as its floor, an outlet block, and the fan ring as an open ring of 80 mm with the outer hoop of its guard as the rim and one motor bridge."""
    out = bearers()
    for n, z0 in (("r", -HALF), ("l", HALF - 0.10)):
        out.append(flag(box(f"skid-{n}", "tower", "galvanised-steel", 0.45, "steel-frame", (0.0, SIDE), (T(0), T(0.12)), (z0, z0 + 0.10)), stroke="sides"))
    out.append(box("basin", "tower", "grp-weathered", 0.72, "basin", (0.0, SIDE), (T(0.12), T(0.50)), (-HALF, HALF)))
    out.append(flag(box("louvre-band", "louvres", "grp-weathered", 0.6, "louvres", (0.0, SIDE), (T(0.50), T(0.98)), (-HALF, HALF)), envelope=True))
    out.append(tube("casing", "tower", "grp-weathered", 0.8, "casing", (0.0, SIDE), (T(0.98), T(1.934)), (-HALF, HALF), 0.075, skip=("elevation", "front")))
    out.append(part("deck", "deck", "tower", "grp-weathered", 0.82, "top-deck", "joint", x=(0.0, SIDE), y=(T(1.934), T(2.009)), z=(-HALF, HALF), hole=(TCX, 0.0, 0.45), skip=("elevation", "front")))
    out.append(rev("collar", "tower", "grp-weathered", 0.7, "top-deck", TCX, [(T(2.009), 0.45), (T(2.084), 0.45), (T(2.084), 0.53), (T(2.009), 0.53), (T(2.009), 0.45)], "joint", skip=("elevation", "front")))
    out.append(flag(box("fill", "tower", "pvc-fill-scaled", 0.4, "fill", (0.075, SIDE - 0.075), (T(1.03), T(1.63)), (-HALF + 0.075, HALF - 0.075)), only="thermal"))
    out.append(flag(box("eliminator", "tower", "pvc-grey", 0.4, "eliminator", (0.075, SIDE - 0.075), (T(1.84), T(1.934)), (-HALF + 0.075, HALF - 0.075)), inside=True))
    out.append(cylx("spray-stub", "tower", "pvc-grey", 0.6, "spray-pipe", (SIDE, 1.395), T(1.74), 0.0, 0.0375))
    out.append(box("outlet-block", "tower", "galvanised-steel", 0.45, "connections", (SIDE, 1.416), (T(0.12), T(0.32)), (0.20, 0.40), "joint"))
    out.append(flag(rev("ring-shell", "fan-ring", "grp-weathered", 0.7, "fan-ring", RCX, [(0.0, 0.45), (0.0, 0.53), (0.245, 0.53), (0.245, 0.45), (0.0, 0.45)], outline=[(0.0, 0.53), (0.245, 0.53)])))
    out.append(rev("guard-rim", "fan-ring", "galvanised-steel", 0.5, "guard", RCX, [(0.245, 0.45), (0.245, 0.53), (0.32, 0.53), (0.32, 0.45), (0.245, 0.45)], "joint", outline=[(0.245, 0.53), (0.32, 0.53)]))
    out.append(flag(box("bridge", "fan-ring", "galvanised-steel", 0.4, "fan-motor", (RCX - 0.45, RCX + 0.45), (0.20, 0.28), (-0.09, 0.09)), inside="plan"))
    out.append(flag(rev("motor", "fan-ring", "painted-steel", 0.35, "fan-motor", RCX, [(0.10, 0.09), (0.20, 0.09)]), inside=True, members=["fan"]))
    out.append(flag(part("hub", "fan-disc", "fan", "aluminium", 0.6, "fan", "member", y=(0.02, 0.095), r=0.41), only="thermal"))
    out.append(flag(rev("plume-outlet", "fan-ring", "galvanised-steel", 0.3, "guard", RCX, [(0.292, 0.09), (0.30, 0.09)], "joint"), sheet=True, only="thermal", own=["plume"]))
    return out


HIDDEN = ("fill", "eliminator", "fan-motor", "fan")
PARTS = {50: parts_50(), 100: parts_100(), 200: parts_200(), 500: parts_500()}


def circle_ring(cx, cz, radius, n=32):
    """⭕ A polygon of a circle in the (z, x) plane."""
    return [[r6(cz + radius * math.sin(2 * math.pi * k / n)), r6(cx + radius * math.cos(2 * math.pi * k / n))] for k in range(n)]


def body_solid(p):
    """🧊 The body solid of one part in the rest frame of its bone."""
    bx, by = BONE_AT[p["bone"]]
    s = {"id": p["id"], "bone": p["bone"], "material": p["material"], "role": p["role"], "tone": p["tone"]}
    k = p["kind"]
    if k == "box":
        s.update(kind="box", size=[r6(p["x"][1] - p["x"][0]), r6(p["y"][1] - p["y"][0]), r6(p["z"][1] - p["z"][0])], transform={"translation": [r6((p["x"][0] + p["x"][1]) / 2 - bx), r6((p["y"][0] + p["y"][1]) / 2 - by), r6((p["z"][0] + p["z"][1]) / 2)]})
    elif k == "tube" and p.get("axis") == "x":
        w = p["wall"]
        y0, y1, z0, z1 = p["y"][0] - by, p["y"][1] - by, p["z"][0], p["z"][1]
        s.update(kind="extrude", profile=[[r6(y0), r6(z0)], [r6(y1), r6(z0)], [r6(y1), r6(z1)], [r6(y0), r6(z1)]], holes=[[[r6(y0 + w), r6(z0 + w)], [r6(y1 - w), r6(z0 + w)], [r6(y1 - w), r6(z1 - w)], [r6(y0 + w), r6(z1 - w)]]], plane="yz", **{"from": r6(p["x"][0] - bx), "to": r6(p["x"][1] - bx)})
    elif k in ("tube", "deck"):
        x0, x1, z0, z1 = p["x"][0] - bx, p["x"][1] - bx, p["z"][0], p["z"][1]
        if k == "tube":
            w = p["wall"]
            hole = [[r6(z0 + w), r6(x0 + w)], [r6(z1 - w), r6(x0 + w)], [r6(z1 - w), r6(x1 - w)], [r6(z0 + w), r6(x1 - w)]]
        else:
            hole = circle_ring(p["hole"][0] - bx, p["hole"][1], p["hole"][2])
        s.update(kind="extrude", profile=[[r6(z0), r6(x0)], [r6(z1), r6(x0)], [r6(z1), r6(x1)], [r6(z0), r6(x1)]], holes=[hole], plane="zx", **{"from": r6(p["y"][0] - by), "to": r6(p["y"][1] - by)})
    elif k == "cylx":
        s.update(kind="revolve", profile=[[r6(p["x"][0] - bx), p["r"]], [r6(p["x"][1] - bx), p["r"]]], axis=[1, 0, 0], origin=[0, r6(p["cy"] - by), r6(p["cz"])])
    elif k == "cylz":
        s.update(kind="revolve", profile=[[r6(p["z"][0]), p["r"]], [r6(p["z"][1]), p["r"]]], axis=[0, 0, 1], origin=[r6(p["cx"] - bx), r6(p["cy"] - by), 0])
    elif k == "rev":
        s.update(kind="revolve", profile=[[r6(y - by), r6(r)] for y, r in p["prof"]], axis=[0, 1, 0], origin=[r6(p["cx"] - bx), 0, 0])
    elif k == "torus":
        s.update(kind="revolve", profile=[[r6(p["cy"] - by + p["r"] * math.sin(2 * math.pi * i / 8)), r6(p["R"] + p["r"] * math.cos(2 * math.pi * i / 8))] for i in range(8)] + [[r6(p["cy"] - by), r6(p["R"] + p["r"])]], axis=[0, 1, 0], origin=[r6(p["cx"] - bx), 0, 0])
    elif k == "studs":
        a = math.pi / p["n"]
        s.update(kind="revolve", profile=[[r6(p["y"][0] - by), p["r"]], [r6(p["y"][1] - by), p["r"]]], axis=[0, 1, 0], origin=[r6(p["cx"] - bx + p["R"] * math.cos(a)), 0, r6(p["R"] * math.sin(a))], repeat={"count": p["n"], "rotationAxis": [0, 1, 0], "rotationRad": r6(2 * math.pi / p["n"]), "origin": [r6(p["cx"] - bx), 0, 0]})
    elif k == "slats":
        a0, a1 = p["span"]
        half, d, yc = math.radians(p["angle"]) / 2, p["depth"], p["low"] + p["vert"] / 2 - by
        if p["side"] in ("right", "left"):
            sg = 1 if p["side"] == "right" else -1
            s.update(kind="box", size=[r6(a1 - a0), p["thick"], p["width"]], transform={"translation": [r6((a0 + a1) / 2 - bx), r6(yc), r6(-sg * (HALF - d / 2))], "rotation": [r6(sg * math.sin(half)), 0, 0, r6(math.cos(half))]})
        else:
            sg = 1 if p["side"] == "front" else -1
            s.update(kind="box", size=[p["width"], p["thick"], r6(a1 - a0)], transform={"translation": [r6((SIDE - d / 2 if sg == 1 else d / 2) - bx), r6(yc), r6((a0 + a1) / 2)], "rotation": [0, 0, r6(sg * math.sin(half)), r6(math.cos(half))]})
        s["repeat"] = {"count": p["n"], "translation": [0, p["pitch"], 0]}
    elif k == "hub":
        s.update(kind="revolve", profile=[[r6(p["y"][0] - by), p["r"]], [r6(p["y"][1] - by), p["r"]]], axis=[1, 0, 0], origin=[0, 0, 0])
    elif k == "blades":
        half = math.radians(p["pitch"]) / 2
        s.update(kind="box", size=[p["t"], r6(p["r1"] - p["r0"]), p["chord"]], transform={"translation": [r6(p["yc"] - by), r6((p["r0"] + p["r1"]) / 2), 0], "rotation": [0, r6(math.sin(half)), 0, r6(math.cos(half))]}, repeat={"count": 4, "rotationAxis": [1, 0, 0], "rotationRad": r6(math.pi / 2)})
    for key, value in p["flags"].items():
        s[key] = value
    return s


def thermal_solids(scale):
    """🌡️ The thermal list of one scale: a visible part lends its body solid to its region; a part of a hidden region, a part that exists only thermally and the part that carries an emitter are solids of their own."""
    out = []
    for p in PARTS[scale]:
        if p["region"] in HIDDEN or p["only"] == "thermal" or p["own"]:
            s = dict(body_solid(p), id=f"th-{p['id']}", region=p["region"])
            if p["own"]:
                s["tags"] = p["own"]
            out.append(s)
        else:
            out.append({"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]})
    return out


def structure_solids(scale):
    """🏗️ The structure list of one scale: every part is a member or a joint of its bone."""
    out = []
    for p in PARTS[scale]:
        if p["only"] == "thermal":
            continue
        s = {"id": f"st-{p['id']}", "of": p["id"], "member": p["bone"], "part": p["part"]}
        if p.get("members"):
            s["members"] = p["members"]
        out.append(s)
    return out


def shape(id_, bone, role, z, filled, tone, geom, region=None, material=None, pen=None, hatch=None):
    """✏️ One 2D shape."""
    s = {"id": id_, "bone": bone, "role": role, "z": r6(z), "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if material:
        s["material"] = material
    if hatch:
        s["hatch"] = hatch
    s.update(geom)
    if pen is not None:
        s["penMm"] = pen
    return s


def rect(x, y, w, h):
    """▭ A rect geometry."""
    return {"kind": "rect", "x": r6(x), "y": r6(y), "w": r6(w), "h": r6(h)}


def circ(cx, cy, rad):
    """⚪ An ellipse geometry of equal radii."""
    return {"kind": "ellipse", "cx": r6(cx), "cy": r6(cy), "rx": r6(rad), "ry": r6(rad)}


def poly(points, closed=False):
    """〰️ A polyline geometry."""
    return {"kind": "poly", "points": [[r6(a), r6(b)] for a, b in points], "closed": closed}


def annulus(cx, cy, r_out, r_in, n=48):
    """🍩 A ring as one even-odd path of two polygons."""
    def loop(radius):
        pts = [(cx + radius * math.cos(2 * math.pi * k / n), cy + radius * math.sin(2 * math.pi * k / n)) for k in range(n)]
        return "M " + " L ".join(f"{r6(a)} {r6(b)}" for a, b in pts) + " Z"
    return {"kind": "path", "d": loop(r_out) + " " + loop(r_in)}


def loc(bone, pts):
    """📌 Rest points (x, y) of the yard as side-elevation points in the frame of a bone."""
    bx, by = BONE_AT[bone]
    return [(x - bx, y - by) for x, y in pts]


def erect(bone, x0, y0, x1, y1):
    """▭ A rest rectangle of the side elevation in the frame of a bone."""
    bx, by = BONE_AT[bone]
    return rect(x0 - bx, y0 - by, x1 - x0, y1 - y0)


def body(p, z, geom, suffix="", tone=None):
    """🖌️ The filled body shape of a part."""
    return shape(p["id"] + suffix, p["bone"], p["role"], z, True, p["tone"] if tone is None else tone, geom, p["region"], p["material"])


def stroked(p, view):
    """🖊️ A part thinner than the print minimum as a stroke along its centre line, or nothing where it is seen end on."""
    x0, x1, y0, y1, z0, z1 = p["bb"]
    yc = (y0 + y1) / 2
    if view == "elevation":
        pts, z = loc(p["bone"], [(x0, yc), (x1, yc)]), 2 - z0
    elif view == "front":
        pts, z = [(z0, yc), (z1, yc)], 1 + x1
    else:
        pts, z = ([(x0, (z0 + z1) / 2), (x1, (z0 + z1) / 2)] if x1 - x0 > z1 - z0 else [((x0 + x1) / 2, z0), ((x0 + x1) / 2, z1)]), 1 + y1
    if math.dist(pts[0], pts[1]) < 0.05:
        return []
    return [shape(p["id"], p["bone"], p["role"], z, False, p["tone"], poly(pts), p["region"], p["material"])]


def drawn_elevation(p):
    """📐 A part in the side elevation, in the frame of its bone: nearer parts (smaller z) lie on top."""
    if p["inside"] or p["only"] or "elevation" in p["skip"]:
        return []
    if p["stroke"]:
        return stroked(p, "elevation")
    x0, x1, y0, y1, z0, _ = p["bb"]
    z, k, b = 2 - z0, p["kind"], p["bone"]
    if k in ("box", "tube", "deck", "cylx", "torus"):
        return [body(p, z, erect(b, x0, y0, x1, y1))]
    if k == "cylz":
        bx, by = BONE_AT[b]
        return [body(p, z, circ(p["cx"] - bx, p["cy"] - by, p["r"]))]
    if k == "rev":
        o = p["outline"]
        return [body(p, z, poly(loc(b, [(p["cx"] - r, y) for y, r in o] + [(p["cx"] + r, y) for y, r in reversed(o)]), True))]
    if k == "studs":
        out = []
        for i in range(p["n"]):
            a = math.pi / p["n"] + 2 * math.pi * i / p["n"]
            cx, cz = p["cx"] + p["R"] * math.cos(a), p["R"] * math.sin(a)
            out.append(body(p, 2 - cz, erect(b, cx - p["r"], y0, cx + p["r"], y1), f"-{i + 1}"))
        return out
    if k == "slats" and p["side"] == "right":
        return [body(p, z, erect(b, x0, p["low"] + i * p["pitch"], x1, p["low"] + i * p["pitch"] + p["vert"]), f"-{i + 1}") for i in range(p["n"])]
    return []


def drawn_front(p):
    """🎯 A part in the front elevation in rest coordinates (lateral, height): what lies further ahead lies on top."""
    if p["inside"] or p["only"] or "front" in p["skip"]:
        return []
    if p["stroke"]:
        return stroked(p, "front")
    x0, x1, y0, y1, z0, z1 = p["bb"]
    z, k = 1 + x1, p["kind"]
    if k in ("box", "tube", "deck", "cylz", "torus"):
        return [body(p, z, rect(z0, y0, z1 - z0, y1 - y0))]
    if k == "cylx":
        return [body(p, z, circ(p["cz"], p["cy"], p["r"]))]
    if k == "rev":
        o = p["outline"]
        return [body(p, z, poly([(-r, y) for y, r in o] + [(r, y) for y, r in reversed(o)], True))]
    if k == "studs":
        out = []
        for i in range(p["n"]):
            a = math.pi / p["n"] + 2 * math.pi * i / p["n"]
            cx, cz = p["cx"] + p["R"] * math.cos(a), p["R"] * math.sin(a)
            out.append(body(p, 1 + cx, rect(cz - p["r"], y0, 2 * p["r"], y1 - y0), f"-{i + 1}"))
        return out
    if k == "slats" and p["side"] == "front":
        return [body(p, z, rect(z0, p["low"] + i * p["pitch"], z1 - z0, p["vert"]), f"-{i + 1}") for i in range(p["n"])]
    return []


def drawn_plan(p):
    """🗺️ A part in the plan in rest coordinates (ahead, lateral): what lies higher lies on top."""
    if p["inside"] is True or p["only"]:
        return []
    if p["stroke"] is True:
        return stroked(p, "plan")
    x0, x1, y0, y1, z0, z1 = p["bb"]
    z, k = 1 + y1, p["kind"]
    if k in ("box", "tube", "deck", "cylx", "cylz"):
        return [body(p, z, rect(x0, z0, x1 - x0, z1 - z0))]
    if k == "rev":
        loop = p["prof"][0] == p["prof"][-1]
        rs = [r for _, r in p["prof"]]
        return [body(p, z, annulus(p["cx"], 0.0, max(rs), min(rs)) if loop else circ(p["cx"], 0.0, max(rs)))]
    if k == "torus":
        return [body(p, z, annulus(p["cx"], 0.0, p["R"] + p["r"], p["R"] - p["r"]))]
    if k == "studs":
        return [body(p, z, circ(p["cx"] + p["R"] * math.cos(math.pi / p["n"] + 2 * math.pi * i / p["n"]), p["R"] * math.sin(math.pi / p["n"] + 2 * math.pi * i / p["n"]), p["r"]), f"-{i + 1}") for i in range(p["n"])]
    if k == "hub":
        return [body(p, z, circ(RCX, 0.0, p["r"]))]
    if k == "blades":
        hc = p["chord"] / 2 * math.cos(math.radians(p["pitch"])) + p["t"] / 2 * math.sin(math.radians(p["pitch"]))
        out = []
        for i in range(4):
            a = math.pi / 2 * i
            pts = [(-p["r1"], -hc), (-p["r0"], -hc), (-p["r0"], hc), (-p["r1"], hc)]
            out.append(body(p, z, poly([(RCX + u * math.cos(a) - w * math.sin(a), u * math.sin(a) + w * math.cos(a)) for u, w in pts], True), f"-{i + 1}"))
        return out
    return []


def line(id_, bone, role, z, tone, pts, region, closed=False, pen=None):
    """🖊️ An open or closed stroke."""
    return shape(id_, bone, role, z, False, tone, poly(pts, closed), region, pen=pen)


def drips(prefix, bone, z, tone, starts, region, wobble=0.006):
    """💧 Lime or dirt runs: short strokes that wander downwards from their starts (x, top, length)."""
    out = []
    for k, (x, top, length) in enumerate(starts, 1):
        pts = [(x, top), (x + wobble, top - length * 0.35), (x - wobble * 0.5, top - length * 0.7), (x + wobble * 0.6, top - length)]
        out.append(line(f"{prefix}-{k}", bone, "texture", z, tone, pts, region))
    return out


RBX, RBY = BONE_AT["fan-ring"]
HATCHES = {
    "lime": {"id": "lime", "title": t("Limescale crust", "Kalkkruste"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.1},
    "blades": {"id": "blades", "title": t("Blades of the drift eliminator", "Lamellen des Tropfenabscheiders"), "pattern": "lines", "angleDeg": 90, "spacingMm": 0.9, "penMm": 0.1},
}


def lime_patch(id_, bone, z, pts, region):
    """🧂 A closed patch of limescale: a light stippled crust."""
    return shape(id_, bone, "texture", z, True, 0.92, poly(pts, True), region, hatch="lime")


def elevation_50():
    """📐 1:50 side elevation from the right: the louvre face with its lime crust, the hatch, panel joints, type plate, capped stubs and the fan ring set down ahead of the tower."""
    out = [s for p in PARTS[50] for s in drawn_elevation(p)]
    e, f = 2.66, 2.68
    out.append(line("panel-joint-vertical", "tower", "detail", e, 0.3, [(0.65, 0.98), (0.65, 2.042)], "casing"))
    out.append(line("panel-joint-horizontal", "tower", "detail", e, 0.3, [(0.0, 1.21), (1.30, 1.21)], "casing"))
    out.append(line("hatch-edge", "tower", "detail", f, 0.3, [(0.40, 1.27), (0.90, 1.27), (0.90, 1.67), (0.40, 1.67)], "casing", True))
    out.append(line("hatch-frame", "tower", "detail", f, 0.3, [(0.43, 1.30), (0.87, 1.30), (0.87, 1.64), (0.43, 1.64)], "casing", True))
    for n, x in (("rear", 0.445), ("front", 0.825)):
        out.append(shape(f"hatch-latch-{n}", "tower", "detail", f, True, 0.35, rect(x, 1.44, 0.03, 0.06), "casing"))
        out.append(line(f"hatch-latch-{n}-grip", "tower", "detail", f + 0.01, 0.3, [(x + 0.015, 1.44), (x + 0.015, 1.50)], "casing"))
    out.append(shape("type-plate", "tower", "detail", e, True, 0.6, rect(1.00, 1.80, 0.18, 0.10), "casing"))
    out.append(line("type-plate-rivets", "tower", "texture", f, 0.3, [(1.012, 1.812), (1.168, 1.812), (1.168, 1.888), (1.012, 1.888)], "casing", True))
    out += drips("chalk-streak", "tower", e, 0.55, [(0.14, 2.04, 0.22), (0.33, 2.04, 0.15), (1.02, 2.04, 0.12), (1.19, 2.04, 0.26)], "casing")
    out.append(lime_patch("lime-basin-waterline", "tower", e, [(0.0, 0.36), (0.22, 0.375), (0.48, 0.352), (0.80, 0.372), (1.08, 0.356), (1.30, 0.37), (1.30, 0.50), (0.0, 0.50)], "basin"))
    out += drips("lime-run-basin", "tower", f, 0.95, [(0.19, 0.36, 0.12), (0.52, 0.352, 0.17), (0.71, 0.366, 0.09), (0.98, 0.36, 0.14), (1.16, 0.362, 0.07)], "basin")
    for k, v in enumerate((0.50, 0.618, 0.736, 0.854), 1):
        out.append(lime_patch(f"lime-louvre-{k}", "louvres", f, [(0.125, v - 0.50), (1.175, v - 0.50), (1.175, v - 0.50 + 0.03), (0.90, v - 0.50 + 0.042), (0.62, v - 0.50 + 0.028), (0.36, v - 0.50 + 0.046), (0.125, v - 0.50 + 0.034)], "louvres"))
        out.append(line(f"louvre-edge-{k}", "louvres", "detail", f + 0.01, 0.3, [(0.125, v - 0.50 + 0.1146), (1.175, v - 0.50 + 0.1146)], "louvres"))
    out.append(line("skid-seam", "tower", "texture", e, 0.3, [(0.0, 0.06), (1.30, 0.06)], "steel-frame"))
    out.append(line("outlet-cut", "tower", "detail", f, 0.25, [(1.40, 0.12), (1.40, 0.32)], "connections"))
    for n, x in (("rear", 0.2), ("front", 1.1)):
        out.append(line(f"bearer-{n}-grain", f"bearer-{n}", "texture", 2.75, 0.3, [(0.02, 0.0), (0.04, 0.035), (0.036, 0.07), (0.022, 0.10)], "bearers"))
    for k, y in enumerate((0.10, 0.20), 1):
        half = 0.478 + 0.022 * (y - 0.008) / 0.296
        out.append(line(f"ring-rib-{k}", "fan-ring", "detail", 2.55, 0.35, loc("fan-ring", [(RCX - half, y), (RCX + half, y)]), "fan-ring"))
    out += drips("ring-dirt-run", "fan-ring", 2.55, 0.5, [(0.20, 0.29 - RBY, 0.16), (0.47, 0.29 - RBY, 0.10), (0.78, 0.29 - RBY, 0.19)], "fan-ring")
    out.append(line("ring-bolt-holes", "fan-ring", "texture", 2.55, 0.25, loc("fan-ring", [(RCX - 0.52, 0.004), (RCX + 0.52, 0.004)]), "fan-ring"))
    return out


def front_50():
    """🎯 1:50 front elevation from ahead: the connection face with outlet blank, overflow, make-up and capped spray stub, lime below the overflow, the ring standing in front."""
    out = [s for p in PARTS[50] for s in drawn_front(p)]
    e, f = 2.31, 2.32
    out.append(line("panel-joint-vertical", "tower", "detail", e, 0.3, [(0.0, T(0.98)), (0.0, T(2.042))], "casing"))
    out.append(line("panel-joint-horizontal", "tower", "detail", e, 0.3, [(-0.65, T(1.21)), (0.65, T(1.21))], "casing"))
    out.append(lime_patch("lime-basin-waterline", "tower", e, [(-0.65, T(0.37)), (-0.40, T(0.356)), (-0.12, T(0.374)), (0.20, T(0.358)), (0.47, T(0.372)), (0.65, T(0.36)), (0.65, T(0.50)), (-0.65, T(0.50))], "basin"))
    out += drips("lime-run-overflow", "tower", 2.5, 0.95, [(-0.36, T(0.41), 0.16), (-0.34, T(0.41), 0.22), (-0.325, T(0.41), 0.11)], "basin", 0.004)
    out += drips("lime-run-basin", "tower", f, 0.95, [(-0.52, T(0.36), 0.10), (0.05, T(0.37), 0.14), (0.56, T(0.366), 0.08)], "basin")
    for k, v in enumerate((0.50, 0.618, 0.736, 0.854), 1):
        out.append(lime_patch(f"lime-louvre-{k}", "louvres", f, [(-0.525, T(v)), (0.525, T(v)), (0.525, T(v + 0.034)), (0.21, T(v + 0.046)), (-0.08, T(v + 0.03)), (-0.33, T(v + 0.044)), (-0.525, T(v + 0.03))], "louvres"))
        out.append(line(f"louvre-edge-{k}", "louvres", "detail", f + 0.01, 0.3, [(-0.525, T(v + 0.1146)), (0.525, T(v + 0.1146))], "louvres"))
    out.append(line("outlet-bolt-circle", "tower", "texture", 2.45, 0.25, [(0.30 + 0.075 * math.cos(2 * math.pi * k / 12), T(0.22) + 0.075 * math.sin(2 * math.pi * k / 12)) for k in range(12)], "connections", True))
    out.append(line("outlet-pipe-bore", "tower", "texture", 2.45, 0.3, [(0.30 + 0.045 * math.cos(2 * math.pi * k / 12), T(0.22) + 0.045 * math.sin(2 * math.pi * k / 12)) for k in range(12)], "connections", True))
    out.append(line("overflow-bore", "tower", "detail", 2.45, 0.2, [(-0.35 + 0.024 * math.cos(2 * math.pi * k / 10), T(0.44) + 0.024 * math.sin(2 * math.pi * k / 10)) for k in range(10)], "connections", True))
    out += drips("chalk-streak", "tower", e, 0.55, [(-0.5, T(2.04), 0.2), (-0.22, T(2.04), 0.12), (0.31, T(2.04), 0.25), (0.54, T(2.04), 0.14)], "casing")
    for n, z0 in (("r", -HALF), ("l", HALF - SKID_W)):
        out.append(line(f"skid-{n}-cap-weld", "tower", "detail", 2.45, 0.3, [(z0 + 0.005, T(0.005)), (z0 + SKID_W - 0.005, T(0.005)), (z0 + SKID_W - 0.005, T(SKID_H - 0.005)), (z0 + 0.005, T(SKID_H - 0.005))], "steel-frame", True))
    out.append(line("bearer-front-rings", "bearer-front", "texture", 2.2, 0.3, [(-0.6, 0.04), (-0.2, 0.048), (0.25, 0.036), (0.62, 0.045)], "bearers"))
    for k, y in enumerate((0.10, 0.20), 1):
        half = 0.478 + 0.022 * (y - 0.008) / 0.296
        out.append(line(f"ring-rib-{k}", "fan-ring", "detail", 3.7, 0.35, [(-half, y), (half, y)], "fan-ring"))
    out += drips("ring-dirt-run", "fan-ring", 3.7, 0.5, [(-0.31, 0.29, 0.13), (0.04, 0.29, 0.2), (0.27, 0.29, 0.1)], "fan-ring")
    out.append(shape("ring-cable-gland", "fan-ring", "detail", 3.7, True, 0.3, rect(0.18, 0.225, 0.04, 0.03), "fan-ring"))
    return out


def chords(prefix, bone, z, tone, cx, radius, offsets, region, role="texture"):
    """🪮 Parallel strokes across a disc, each trimmed to its chord."""
    out = []
    for k, dx in enumerate(offsets, 1):
        h = math.sqrt(max(radius * radius - dx * dx, 0.0))
        out.append(line(f"{prefix}-{k}", bone, role, z, tone, [(cx + dx, -h), (cx + dx, h)], region))
    return out


def lug_tops(prefix, z):
    """🪝 The upper edges of the four lifting lugs in the plan."""
    return [line(f"{prefix}-{n}", "tower", "detail", 1 + T(2.12), 0.3, [(x, side * z), (x + 0.08, side * z)], "steel-frame") for n, x, side in (("rr", 0.02, -1), ("rl", 0.02, 1), ("fr", 1.20, -1), ("fl", 1.20, 1))]


def plan_50():
    """🗺️ 1:50 plan: the deck with its bolt collar open onto the drift eliminator, lugs at the corners, and beside it the fan ring with guard, motor bridge and four blades."""
    out = [s for p in PARTS[50] for s in drawn_plan(p)]
    out.append(shape("eliminator-seen", "tower", "body", 1 + T(2.0505), True, 0.4, circ(TCX, 0.0, COLLAR_R0 + 0.02), "eliminator", "pvc-grey"))
    out += chords("eliminator-blade", "tower", 1 + T(2.0506), 0.2, TCX, COLLAR_R0, [-0.40, -0.32, -0.24, -0.16, -0.08, 0.0, 0.08, 0.16, 0.24, 0.32, 0.40], "eliminator")
    out.append(shape("eliminator-lime", "tower", "texture", 1 + T(2.0507), True, 0.9, poly([(0.49, -0.27), (0.53, -0.32), (0.60, -0.335), (0.65, -0.37), (0.72, -0.36), (0.76, -0.32), (0.83, -0.30), (0.85, -0.24), (0.88, -0.20), (0.84, -0.155), (0.77, -0.16), (0.72, -0.12), (0.65, -0.135), (0.61, -0.18), (0.54, -0.185), (0.50, -0.22)], True), "eliminator", hatch="lime"))
    z = 1 + T(2.051)
    out.append(line("deck-joint-rear", "tower", "detail", z, 0.3, [(0.0, 0.0), (0.12, 0.0)], "top-deck"))
    out.append(line("deck-joint-front", "tower", "detail", z, 0.3, [(1.18, 0.0), (1.30, 0.0)], "top-deck"))
    out.append(line("deck-joint-right", "tower", "detail", z, 0.3, [(0.65, -0.65), (0.65, -0.53)], "top-deck"))
    out.append(line("deck-joint-left", "tower", "detail", z, 0.3, [(0.65, 0.53), (0.65, 0.65)], "top-deck"))
    out.append(shape("deck-moss-corner", "tower", "texture", z, True, 0.55, poly([(0.03, 0.44), (0.07, 0.41), (0.11, 0.43), (0.13, 0.47), (0.18, 0.48), (0.21, 0.52), (0.27, 0.525), (0.30, 0.56), (0.28, 0.60), (0.22, 0.605), (0.17, 0.635), (0.10, 0.63), (0.05, 0.60), (0.035, 0.55), (0.05, 0.50)], True), "top-deck", hatch="lime"))
    out += lug_tops("lug-top", 0.60)
    for k in range(8):
        a = math.pi / 8 + 2 * math.pi * k / 8
        out.append(line(f"stud-end-{k + 1}", "tower", "detail", 1 + T(2.12), 0.3, [(TCX + r * math.cos(a), r * math.sin(a)) for r in (0.49, 0.51)], "top-deck"))
    out.append(line("ring-rim-inner", "fan-ring", "detail", 1.31, 0.3, [(RCX + 0.492 * math.cos(2 * math.pi * k / 48), 0.492 * math.sin(2 * math.pi * k / 48)) for k in range(48)], "fan-ring", True))
    out.append(line("ring-flange-edge", "fan-ring", "texture", 1.31, 0.35, [(RCX + 0.50 * math.cos(2 * math.pi * k / 48), 0.50 * math.sin(2 * math.pi * k / 48)) for k in range(48)], "fan-ring", True))
    out.append(line("motor-fins", "fan-ring", "texture", 1.275, 0.2, [(RCX + 0.06 * math.cos(2 * math.pi * k / 16), 0.06 * math.sin(2 * math.pi * k / 16)) for k in range(16)], "fan-motor", True))
    for n, x in (("rear", 0.2), ("front", 1.1)):
        out.append(line(f"bearer-{n}-check", f"bearer-{n}", "texture", 1.11, 0.3, [(x - 0.02, 0.66), (x + 0.01, 0.685), (x - 0.01, 0.70)], "bearers"))
    for n, radius in (("inner", COLLAR_R0), ("outer", COLLAR_R1)):
        out.append(line(f"collar-edge-{n}", "tower", "detail", 1 + T(2.09), 0.3, [(TCX + radius * math.cos(2 * math.pi * k / 48), radius * math.sin(2 * math.pi * k / 48)) for k in range(48)], "top-deck", True))
    return out


def elevation_100():
    """📐 1:100 side elevation: louvre bands with a lime edge, hatch, one panel joint and the ring ribs."""
    out = [s for p in PARTS[100] for s in drawn_elevation(p)]
    out.append(line("panel-joint-lower", "tower", "detail", 2.67, 0.3, [(0.65, 0.98), (0.65, 1.27)], "casing"))
    out.append(line("panel-joint-upper", "tower", "detail", 2.67, 0.3, [(0.65, 1.67), (0.65, 2.042)], "casing"))
    out.append(line("hatch-frame", "tower", "detail", 2.68, 0.3, [(0.43, 1.30), (0.87, 1.30), (0.87, 1.64), (0.43, 1.64)], "casing", True))
    out.append(lime_patch("lime-basin-waterline", "tower", 2.66, [(0.0, 0.37), (0.45, 0.355), (0.9, 0.372), (1.30, 0.36), (1.30, 0.50), (0.0, 0.50)], "basin"))
    for k, v in enumerate((0.50, 0.618, 0.736, 0.854), 1):
        out.append(line(f"louvre-lime-{k}", "louvres", "texture", 2.68, 0.95, [(0.14, v - 0.50 + 0.025), (1.16, v - 0.50 + 0.025)], "louvres"))
    out.append(line("ring-rib", "fan-ring", "detail", 2.55, 0.35, loc("fan-ring", [(RCX - 0.489, 0.15), (RCX + 0.489, 0.15)]), "fan-ring"))
    return out


def front_100():
    """🎯 1:100 front elevation: the connection face with its four round ends, the lime run below the overflow and the ring in front."""
    out = [s for p in PARTS[100] for s in drawn_front(p)]
    out.append(line("panel-joint-vertical", "tower", "detail", 2.31, 0.3, [(0.0, T(0.98)), (0.0, T(2.042))], "casing"))
    out.append(lime_patch("lime-basin-waterline", "tower", 2.31, [(-0.65, T(0.362)), (-0.2, T(0.374)), (0.3, T(0.356)), (0.65, T(0.368)), (0.65, T(0.50)), (-0.65, T(0.50))], "basin"))
    out.append(line("lime-run-overflow", "tower", "texture", 2.5, 0.95, [(-0.35, T(0.41)), (-0.343, T(0.33)), (-0.352, T(0.24))], "basin"))
    for k, v in enumerate((0.50, 0.618, 0.736, 0.854), 1):
        out.append(line(f"louvre-lime-{k}", "louvres", "texture", 2.32, 0.95, [(-0.51, T(v + 0.025)), (0.51, T(v + 0.025))], "louvres"))
    out.append(line("ring-rib", "fan-ring", "detail", 3.7, 0.35, [(-0.489, 0.15), (0.489, 0.15)], "fan-ring"))
    return out


def plan_100():
    """🗺️ 1:100 plan: deck, collar, the eliminator with six blade strokes, the ring with three hoops and the fan."""
    out = [s for p in PARTS[100] for s in drawn_plan(p)]
    out.append(shape("eliminator-seen", "tower", "body", 1 + T(2.0505), True, 0.4, circ(TCX, 0.0, COLLAR_R0 + 0.02), "eliminator", "pvc-grey"))
    out += chords("eliminator-blade", "tower", 1 + T(2.0506), 0.2, TCX, COLLAR_R0, [-0.375, -0.225, -0.075, 0.075, 0.225, 0.375], "eliminator")
    out += lug_tops("lug-top", 0.60)
    out.append(line("ring-rim-inner", "fan-ring", "detail", 1.31, 0.3, [(RCX + 0.492 * math.cos(2 * math.pi * k / 36), 0.492 * math.sin(2 * math.pi * k / 36)) for k in range(36)], "fan-ring", True))
    for n, radius in (("inner", COLLAR_R0), ("outer", COLLAR_R1)):
        out.append(line(f"collar-edge-{n}", "tower", "detail", 1 + T(2.09), 0.3, [(TCX + radius * math.cos(2 * math.pi * k / 48), radius * math.sin(2 * math.pi * k / 48)) for k in range(48)], "top-deck", True))
    return out


def elevation_200():
    """📐 1:200 side elevation: basin, three louvre slats, casing with the hatch as a line, stubs and the ring."""
    out = [s for p in PARTS[200] for s in drawn_elevation(p)]
    out.append(line("hatch-frame", "tower", "detail", 2.68, 0.3, [(0.40, 1.27), (0.90, 1.27), (0.90, 1.67), (0.40, 1.67)], "casing", True))
    for k, v in enumerate((0.1567, 0.3134), 1):
        out.append(line(f"louvre-edge-{k}", "louvres", "detail", 2.68, 0.3, [(0.125, v), (1.175, v)], "louvres"))
    out.append(line("basin-lime-line", "tower", "detail", 2.66, 0.95, [(0.03, 0.40), (1.27, 0.40)], "basin"))
    return out


def front_200():
    """🎯 1:200 front elevation: the connection face with outlet blank, overflow and spray cap, the ring in front."""
    out = [s for p in PARTS[200] for s in drawn_front(p)]
    for k, v in enumerate((0.6567, 0.8134), 1):
        out.append(line(f"louvre-edge-{k}", "louvres", "detail", 2.32, 0.3, [(-0.525, T(v)), (0.525, T(v))], "louvres"))
    out.append(line("basin-lime-line", "tower", "detail", 2.31, 0.95, [(-0.62, T(0.40)), (0.62, T(0.40))], "basin"))
    return out


def plan_200():
    """🗺️ 1:200 plan: deck with the open collar, the ring with two hoops, bridge and fan."""
    out = [s for p in PARTS[200] for s in drawn_plan(p)]
    out.append(shape("eliminator-seen", "tower", "body", 1 + T(2.0505), True, 0.4, circ(TCX, 0.0, COLLAR_R0 + 0.02), "eliminator", "pvc-grey"))
    for n, radius in (("inner", COLLAR_R0), ("outer", COLLAR_R1)):
        out.append(line(f"collar-edge-{n}", "tower", "detail", 1 + T(2.09), 0.3, [(TCX + radius * math.cos(2 * math.pi * k / 48), radius * math.sin(2 * math.pi * k / 48)) for k in range(48)], "top-deck", True))
    return out


def elevation_500():
    """📐 1:500 side elevation: basin, louvre band and casing as three stacked masses on skids and bearers, the outlet block, the collar on the deck, the ring as a low band."""
    out = [s for p in PARTS[500] for s in drawn_elevation(p)]
    out.append(shape("casing", "tower", "body", 2.65, True, 0.8, rect(0.0, 0.98, SIDE, 1.029), "casing", "grp-weathered"))
    out.append(shape("collar", "tower", "body", 2.7, True, 0.7, rect(TCX - 0.53, 2.009, 1.06, 0.075), "top-deck", "grp-weathered"))
    return out


def front_500():
    """🎯 1:500 front elevation: the same stack seen from ahead with the ring in front."""
    out = [s for p in PARTS[500] for s in drawn_front(p)]
    out.append(shape("casing", "tower", "body", 2.3, True, 0.8, rect(-HALF, T(0.98), SIDE, 1.029), "casing", "grp-weathered"))
    out.append(shape("collar", "tower", "body", 3.64, True, 0.7, rect(-0.53, T(2.009), 1.06, 0.075), "top-deck", "grp-weathered"))
    return out


def plan_500():
    """🗺️ 1:500 plan: the square deck with its round opening down to the dark eliminator, and beside it the open ring with its motor bridge."""
    out = [s for p in PARTS[500] for s in drawn_plan(p)]
    out.append(shape("eliminator-seen", "tower", "body", 1 + T(2.0095), True, 0.35, circ(TCX, 0.0, 0.47), "eliminator", "pvc-grey"))
    for n, radius in (("inner", 0.45), ("outer", 0.53)):
        out.append(line(f"collar-edge-{n}", "tower", "body", 1 + T(2.0845), 0.3, [(TCX + radius * math.cos(2 * math.pi * k / 48), radius * math.sin(2 * math.pi * k / 48)) for k in range(48)], "top-deck", True))
    return out


VIEWS = {50: (elevation_50, front_50, plan_50), 100: (elevation_100, front_100, plan_100), 200: (elevation_200, front_200, plan_200), 500: (elevation_500, front_500, plan_500)}
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
SCALE_HATCHES = {50: [HATCHES["lime"]], 100: [HATCHES["lime"]], 200: [], 500: []}

MASS_TOWER = {
    "casing walls 8 mm": 4 * 1.292 * 1.062 * GRP * RHO_GRP,
    "basin walls and floor": (4 * 1.292 * 0.372 + SIDE * SIDE) * GRP * RHO_GRP,
    "deck": (SIDE * SIDE - math.pi * COLLAR_R0**2) * GRP * RHO_GRP,
    "collar": math.pi * (COLLAR_R1**2 - COLLAR_R0**2) * 0.034 * RHO_GRP,
    "posts": 4 * 4 * 0.117 * GRP * 0.48 * RHO_GRP,
    "hatch": 0.5 * 0.4 * 0.012 * RHO_GRP,
    "skids and cross members RHS 120x60x5": (2 * 1.30 + 2 * 1.18) * 12.9,
    "fill and eliminator supports": 2 * 1.284 * 4.35 + 2 * 1.284 * 1.5,
    "lugs, studs, blank flange": 2.3 + 0.4 + 3.9,
    "film fill with scale": 1.284 * 1.284 * 0.6 * 28 + 8.0,
    "drift eliminator": 1.284 * 1.284 * 0.12 * 35,
    "spray header, laterals, stubs": 5.4,
}
TOWER_KG = round(sum(MASS_TOWER.values()), 1)
LOUVRE_KG = round(16 * 1.05 * 0.17 * GRP * RHO_GRP, 1)
RING_KG = round(15.1 + 2.5 + 12.3 + 16.0 + 0.6 + 3.1 + 1.0, 1)
FAN_KG = 5.7
BEARER_KG = round(BEAR * BEAR * BEAR_LEN * RHO_SPRUCE, 1)
MASS = round(TOWER_KG + LOUVRE_KG + RING_KG + FAN_KG + 2 * BEARER_KG, 1)
WATER_N = round(WATER_L * 0.996 * G, 0)
WIND_N = 1950.0

MATERIALS = [
    {"id": "grp-weathered", "title": t("Glass-fibre reinforced polyester laminate of 8 mm, gelcoat chalked and faded", "Glasfaserverstärktes Polyesterlaminat von 8 mm, Gelcoat gekreidet und ausgeblichen"), "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": RHO_GRP, "conductivityWmK": 0.3, "specificHeatJKgK": 1200, "elasticModulusPa": 8e9, "strengthPa": 100e6, "source": "literature", "reference": "en-13121-3"},
    {"id": "pvc-fill-scaled", "title": t("Corrugated PVC film fill, crusted with limescale", "Gewellte PVC-Folienfüllkörper, mit Kalk verkrustet"), "emissivity": 0.92, "solarAbsorptivity": 0.55, "densityKgM3": 1400, "conductivityWmK": 0.16, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "pvc-grey", "title": t("Rigid grey PVC of pipes, stubs and eliminator blades", "Graues Hart-PVC der Rohre, Stutzen und Abscheiderlamellen"), "emissivity": 0.91, "solarAbsorptivity": 0.7, "densityKgM3": 1400, "conductivityWmK": 0.16, "specificHeatJKgK": 1000, "elasticModulusPa": 3e9, "strengthPa": 45e6, "source": "literature", "reference": "en-iso-10456"},
    {"id": "galvanised-steel", "title": t("Hot-dip galvanised steel S235, dull with white rust", "Feuerverzinkter Stahl S235, matt mit Weißrost"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "painted-steel", "title": t("Motor casing, grey paint, chalked", "Motorgehäuse, grauer Lack, gekreidet"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": RHO_STEEL, "conductivityWmK": 50, "specificHeatJKgK": 450, "source": "literature", "reference": "ashrae-2021"},
    {"id": "aluminium", "title": t("Cast aluminium hub and blades, oxidised", "Nabe und Schaufeln aus Aluminiumguss, oxidiert"), "emissivity": 0.2, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 160, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 140e6, "source": "literature", "reference": "ashrae-2021"},
    {"id": "spruce-weathered", "title": t("Squared spruce C24, weathered grey", "Kantholz Fichte C24, vergraut"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_SPRUCE, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]

SKID_SECTION = {"areaM2": 0.00328, "secondMomentM4": 5.98e-06, "extremeFibreM": 0.06, "material": "galvanised-steel", "title": t("Two skids, hollow section 120 x 60 x 5 mm upright", "Zwei Kufen, Hohlprofil 120 x 60 x 5 mm hochkant")}
BEARER_SECTION = {"areaM2": 0.01, "secondMomentM4": 8.333e-06, "extremeFibreM": 0.05, "material": "spruce-weathered", "title": t("Squared timber C24 100 x 100 mm", "Kantholz C24 100 x 100 mm")}
BRIDGE_SECTION = {"areaM2": 0.0016, "secondMomentM4": 5.33e-08, "extremeFibreM": 0.01, "material": "galvanised-steel", "title": t("Motor bridge, two flat bars 40 x 20 mm", "Motorbrücke, zwei Flachstähle 40 x 20 mm")}


def mass(kg, cx, cy, reference="cooling-tower-datasheets"):
    """⚖️ A point mass of a bone."""
    return {"kg": kg, "comX": r6(cx), "comY": r6(cy), "distribution": "point", "source": "authored-estimate", "reference": reference}


BONES = [
    {"id": "yard", "parent": None, "title": t("Yard ground", "Lagerplatz"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
    {"id": "bearer-rear", "parent": "yard", "title": t("Rear bearer across the skids", "Hinteres Kantholz quer unter den Kufen"), "x": 0.15, "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "bearer-front", "parent": "yard", "title": t("Front bearer across the skids", "Vorderes Kantholz quer unter den Kufen"), "x": 1.05, "y": 0, "angleDeg": 0, "lengthM": BEAR, "joint": {"type": "fixed"}, "mass": mass(BEARER_KG, 0.05, 0.05, "en-338"), "section": BEARER_SECTION},
    {"id": "travel", "parent": "yard", "title": t("Way from the yard to the roof plinth (massless)", "Weg vom Lagerplatz auf den Dachsockel (masselos)"), "x": 0, "y": BEAR, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3}},
    {"id": "carrier", "parent": "travel", "title": t("Lift carrier (massless, the crane hook over the four lugs)", "Hubträger (masselos, der Kranhaken über den vier Ösen)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.2, "maxM": 1.0}},
    {"id": "tower", "parent": "carrier", "title": t("Tower: skid frame, basin, corner posts, casing with fill, spray header and eliminator, deck with bolt collar", "Turm: Kufenrahmen, Wanne, Eckpfosten, Gehäuse mit Füllkörper, Sprührohr und Tropfenabscheider, Deck mit Schraubkragen"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": SIDE, "joint": {"type": "fixed"}, "mass": mass(TOWER_KG, TCX, 0.95), "section": SKID_SECTION},
    {"id": "louvres", "parent": "tower", "title": t("Louvre slats of the four air inlet faces", "Lamellen der vier Lufteintrittsseiten"), "x": 0, "y": BASIN_V1, "angleDeg": 0, "lengthM": SIDE, "joint": {"type": "fixed"}, "mass": mass(LOUVRE_KG, TCX, 0.24)},
    {"id": "ring-travel", "parent": "yard", "title": t("Way of the fan ring towards the tower (massless)", "Weg des Lüfterrings zum Turm (masselos)"), "x": RBX, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -3, "maxM": 3}},
    {"id": "ring-lift", "parent": "ring-travel", "title": t("Lift of the fan ring onto the collar (massless)", "Hub des Lüfterrings auf den Kragen (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3}},
    {"id": "fan-ring", "parent": "ring-lift", "title": t("Fan ring: GRP stack with flange, motor bridge, motor and wire guard", "Lüfterring: GFK-Diffusor mit Flansch, Motorbrücke, Motor und Drahtschutzgitter"), "x": 0, "y": RBY, "angleDeg": 0, "lengthM": 0.98, "joint": {"type": "fixed"}, "mass": mass(RING_KG, 0.49, -0.06), "section": BRIDGE_SECTION},
    {"id": "fan", "parent": "fan-ring", "title": t("Axial fan of 880 mm on the motor shaft, pointing up", "Axiallüfter von 880 mm auf der Motorwelle, nach oben zeigend"), "x": 0.49, "y": r6(HUB_Y[0] - RBY), "angleDeg": 90, "lengthM": r6(HUB_Y[1] - HUB_Y[0]), "joint": {"type": "revolute", "continuousTwist": True}, "mass": mass(FAN_KG, 0.02, 0)},
]


def anchor(id_, bone, x, y, z, kind, en, de, **kw):
    """📍 One anchor."""
    a = {"id": id_, "bone": bone, "x": r6(x), "y": r6(y), "z": r6(z), "kind": kind, "title": t(en, de)}
    a.update(kw)
    return a


SUP = {"support": "contact", "normalDeg": 90, "frictionCoefficient": 0.5}
ANCHORS = []
for bid, en, de in (("bearer-rear", "rear bearer", "hinteren Kantholz"), ("bearer-front", "front bearer", "vorderen Kantholz")):
    for side, z in (("l", 0.62), ("r", -0.62)):
        ANCHORS.append(anchor(f"{bid}-ground-{side}", bid, 0.05, 0, z, "support", f"Ground under the {en}, {'left' if side == 'l' else 'right'}", f"Boden unter dem {de}, {'links' if side == 'l' else 'rechts'}", footprintLengthM=0.1, footprintWidthM=0.16, **SUP))
for n, x, en, de in (("rear", 0.0, "Rear", "Hinterer"), ("front", 1.0, "Front", "Vorderer")):
    ANCHORS.append(anchor(f"ring-ground-{n}", "fan-ring", x - 0.01, -RBY, 0, "support", f"{en} edge of the ring flange on the ground", f"{de} Rand des Ringflanschs auf dem Boden", footprintLengthM=0.07, footprintWidthM=0.4, **SUP))
for n, x, z, en, de in (("rr", 0.06, -0.60, "rear right", "hinten rechts"), ("rl", 0.06, 0.60, "rear left", "hinten links"), ("fr", 1.24, -0.60, "front right", "vorn rechts"), ("fl", 1.24, 0.60, "front left", "vorn links")):
    ANCHORS.append(anchor(f"lug-{n}", "tower", x, LUG_V1 - 0.03, z, "support", f"Shackle in the lifting lug {en}", f"Schäkel in der Hebeöse {de}", footprintLengthM=0.03, footprintWidthM=0.01, **SUP))
    ANCHORS.append(anchor(f"foot-{n}", "tower", 0.10 if x < 0.5 else 1.20, 0, 0.62 if z > 0 else -0.62, "support", f"Skid on the plinth {en}", f"Kufe auf dem Sockel {de}", footprintLengthM=0.2, footprintWidthM=0.06, **SUP))
ANCHORS.append(anchor("water-centre", "tower", TCX, 0.21, 0, "load", "Centre of the water in basin and fill", "Schwerpunkt des Wassers in Wanne und Füllkörper"))
ANCHORS.append(anchor("wind-centre", "tower", TCX, 1.20, 0, "load", "Centre of the wind face", "Schwerpunkt der Windangriffsfläche"))
ANCHORS.append(anchor("fan-outlet", "fan-ring", 0.49, RING_TOP - RBY, 0, "emitter", "Fan discharge above the guard", "Lüfteraustritt über dem Schutzgitter"))

ROWS = [{"v": 0.5, "supplyTempC": 31, "returnTempC": 28}, {"v": 1, "supplyTempC": 35, "returnTempC": 30}]


def layer(id_, en, de, kind, material, thickness, conductivity, capacity, reference):
    """🧅 One thermal layer."""
    return {"id": id_, "title": t(en, de), "kind": kind, "material": material, "thicknessM": thickness, "resistanceM2KW": r6(thickness / conductivity), "heatCapacityJM2K": capacity, "source": "literature", "reference": reference}


def hydronic(id_, en, de, material, area, length, geometry, sky, layers, capacity, position, film, reference, **kw):
    """🚰 One region behind which the circulating water or its saturated air stands."""
    r = {"id": id_, "title": t(en, de), "kind": "surface", "model": "hydronic", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": capacity, "hydronic": {"key": "cooling", "rows": ROWS, "flowPosition": position, "filmM2KW": film}, "source": "authored-estimate", "reference": reference}
    r.update(kw)
    return r


def passive(id_, en, de, material, area, length, geometry, sky, capacity, reference, **kw):
    """🪨 One inert region."""
    r = {"id": id_, "title": t(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": capacity, "source": "authored-estimate", "reference": reference}
    r.update(kw)
    return r


AREA = json.loads((HERE / "areas.json").read_text(encoding="utf-8")) if (HERE / "areas.json").exists() else {}


def area(region, estimate):
    """📏 The outer area of a region: the hand estimate until the measured value of the 1:50 solids is entered in `areas.json`."""
    return AREA.get(region, estimate)


GRP_LAYER = layer("laminate", "GRP laminate 8 mm", "GFK-Laminat 8 mm", "polymer", "grp-weathered", GRP, 0.3, 14400, "en-13121-3")
HIDDEN_IN = t("Inside the closed casing; the side elevation shows the casing in front of it.", "Im geschlossenen Gehäuse; die Seitenansicht zeigt das Gehäuse davor.")
HIDDEN_RING = t("Inside the fan ring; the side elevation shows the ring shell in front of it, the plan shows the part.", "Im Lüfterring; die Seitenansicht zeigt den Ringmantel davor, die Draufsicht zeigt das Teil.")
REGIONS = [
    hydronic("casing", "Casing walls, corner posts and hatch", "Gehäusewände, Eckpfosten und Revisionsdeckel", "grp-weathered", area("casing", 12.0), 1.06, "vertical-plate", 0.4, [GRP_LAYER], 14400, 0.4, 0.02, "cooling-tower-datasheets"),
    hydronic("top-deck", "Deck with bolt collar and studs", "Deck mit Schraubkragen und Stehbolzen", "grp-weathered", area("top-deck", 2.4), 1.3, "horizontal-plate-up", 0.9, [GRP_LAYER], 14400, 0.0, 0.1, "cooling-tower-datasheets"),
    hydronic("louvres", "Louvre slats of the air inlet, splashed and crusted with lime", "Lamellen des Lufteintritts, bespritzt und mit Kalk verkrustet", "grp-weathered", area("louvres", 6.2), 0.18, "vertical-plate", 0.3, [GRP_LAYER], 14400, 1.0, 0.01, "vdi-2047-2"),
    hydronic("basin", "Cold water basin", "Kaltwasserwanne", "grp-weathered", area("basin", 7.0), 0.38, "vertical-plate", 0.3, [GRP_LAYER], 14400, 1.0, 0.002, "cooling-tower-datasheets"),
    hydronic("connections", "Outlet with blank flange, overflow and make-up stub", "Ablauf mit Blindflansch, Überlauf und Nachspeisestutzen", "pvc-grey", area("connections", 0.12), 0.09, "cylinder", 0.4, [], 9000, 1.0, 0.002, "en-1092-1"),
    hydronic("spray-pipe", "Spray header with laterals and the capped inlet stub", "Sprührohr mit Verteilrohren und dem verschlossenen Zulaufstutzen", "pvc-grey", area("spray-pipe", 0.05), 0.06, "cylinder", 0.3, [], 6000, 0.0, 0.002, "cooling-tower-datasheets"),
    hydronic("fill", "Film fill: the envelope of the block, not its inner film area", "Folienfüllkörper: die Hülle des Blocks, nicht seine innere Folienfläche", "pvc-fill-scaled", area("fill", 1.65), 0.6, "horizontal-plate-down", 0.0, [], 4000, 0.5, 0.0005, "vdi-heat-atlas", hidden=HIDDEN_IN),
    hydronic("eliminator", "Drift eliminator under the fan opening", "Tropfenabscheider unter der Lüfteröffnung", "pvc-grey", area("eliminator", 1.65), 0.92, "horizontal-plate-up", 0.5, [], 3000, 0.0, 0.05, "vdi-2047-2", hidden=t("Inside the casing below the deck; the plan shows it through the open collar.", "Im Gehäuse unter dem Deck; die Draufsicht zeigt ihn durch den offenen Kragen.")),
    passive("steel-frame", "Skid frame, lifting lugs and inner support bars", "Kufenrahmen, Hebeösen und innere Auflager", "galvanised-steel", area("steel-frame", 2.6), 0.12, "cylinder", 0.3, 20000, "en-10219-2"),
    hydronic("fan-ring", "Fan ring shell, warmed by the saturated discharge air", "Mantel des Lüfterrings, von der gesättigten Abluft erwärmt", "grp-weathered", area("fan-ring", 2.0), 0.3, "cylinder", 0.6, [GRP_LAYER], 14400, 0.0, 0.12, "cooling-tower-datasheets"),
    {**passive("fan-motor", "Fan motor 1.1 kW with terminal box on its bridge", "Lüftermotor 1,1 kW mit Klemmenkasten auf seiner Brücke", "painted-steel", area("fan-motor", 0.4), 0.18, "cylinder", 0.5, 30000, "iec-60034-30-1", hidden=HIDDEN_RING), "kind": "engine", "model": "operating", "operating": {"key": "fan", "heatW": 290}, "ratedPowerW": 1390, "ratedPowerBasis": "electrical-input"},
    passive("fan", "Hub and four blades of the axial fan", "Nabe und vier Schaufeln des Axiallüfters", "aluminium", area("fan", 0.5), 0.14, "horizontal-plate-up", 0.5, 12000, "cooling-tower-datasheets", hidden=HIDDEN_RING),
    passive("guard", "Wire guard over the fan", "Drahtschutzgitter über dem Lüfter", "galvanised-steel", area("guard", 0.25), 0.008, "cylinder", 0.9, 14000, "en-iso-13857"),
    passive("bearers", "Squared timber bearers", "Kanthölzer", "spruce-weathered", area("bearers", 1.2), 0.1, "horizontal-plate-up", 0.3, 24000, "en-iso-10456"),
]
REGION_IDS = [r["id"] for r in REGIONS]
WET = {"louvres": 0.6, "basin": 0.5, "fill": 1.0, "eliminator": 0.8}


def bind(cooling, fan, sun, on_bearers, wet):
    """🌬️ The thermal binding of one pose."""
    regions = {rid: {"exposedFraction": 1, "sunlitFraction": sun} for rid in REGION_IDS}
    for rid in ("fill", "eliminator", "spray-pipe", "fan-motor", "fan"):
        regions[rid] = {"exposedFraction": 1, "sunlitFraction": 0}
    regions["top-deck"] = {"exposedFraction": 1, "sunlitFraction": min(1.0, sun * 2)}
    regions["bearers"] = {"exposedFraction": 0.6 if on_bearers else 0.75, "sunlitFraction": sun, "contact": {"fraction": 0.25, "tempC": 10}}
    if wet:
        for rid, share in WET.items():
            regions[rid]["wettedness"] = share
    return {"operating": {"cooling": cooling, "fan": fan}, "regions": regions, "emitters": {"plume": fan}}


BEARER_CONTACTS = [a["id"] for a in ANCHORS if a["id"].startswith("bearer")]
RING_CONTACTS = ["ring-ground-rear", "ring-ground-front"]
LUGS = [a["id"] for a in ANCHORS if a["id"].startswith("lug")]
FEET = [a["id"] for a in ANCHORS if a["id"].startswith("foot")]
ON_SITE = {"travel": {"dx": SITE_DX}, "carrier": {"dy": -BEAR}, "ring-travel": {"dx": r6(SITE_DX + TCX - RCX)}, "ring-lift": {"dy": COLLAR_V1}}
WATER = {"id": "water", "kind": "carried", "title": t(f"Water in basin, fill and pipes, {WATER_L:.0f} l, {WATER_N / 1000:.2f} kN", f"Wasser in Wanne, Füllkörper und Rohren, {WATER_L:.0f} l, {WATER_N / 1000:.2f} kN".replace(".", ",")), "anchor": "water-centre", "fxN": 0, "fyN": -WATER_N, "source": "authored-estimate", "reference": "cooling-tower-datasheets"}
WIND = {"id": "wind", "kind": "wind", "title": t("Wind on the casing face, 0.5 kN/m2 with force coefficient 1.3 on 3.0 m2", "Wind auf die Gehäusefläche, 0,5 kN/m2 mit Kraftbeiwert 1,3 auf 3,0 m2"), "anchor": "wind-centre", "fxN": -WIND_N, "fyN": 0, "source": "literature", "reference": "en-1991-1-4"}


def pose(id_, bones, contacts, thermal, loads):
    """🧍 One named pose."""
    title, description = POSE_TEXT[id_]
    return {"id": id_, "title": title, "description": description, "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": loads}


POSES = [
    pose("stored", {}, BEARER_CONTACTS + RING_CONTACTS, bind(0, 0, 0.3, True, False), []),
    pose("lifted", {"carrier": {"dy": LIFT_DY}}, LUGS + RING_CONTACTS, bind(0, 0, 0.3, True, False), []),
    pose("reinstalled", ON_SITE, FEET, bind(1, 1, 0.3, False, True), [WATER, WIND]),
    pose("reinstalled-off", ON_SITE, FEET, bind(0, 0, 0.3, False, False), [WATER]),
]


def clip(id_, duration, loop, keys, contacts, phases, events, tracks):
    """🎞️ One clip with its texts."""
    title, description, phase_titles, event_titles = CLIP_TEXT[id_]
    return {"id": id_, "title": title, "description": description, "durationS": duration, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": contacts,
            "phases": [{"id": pid, "fromS": a, "toS": b, "title": phase_titles[pid]} for pid, a, b in phases], "events": [{"t": at, "kind": kind, "title": event_titles[k], **({"target": target} if target else {})} for k, (at, kind, target) in enumerate(events)], "tracks": tracks}


def spin(t0, t1, turns0, turns1, pose_id, n=4):
    """🌀 Keys of the fan turning at a steady rate between two instants."""
    return [{"t": r6(t0 + (t1 - t0) * k / n), "pose": pose_id, "ease": "linear", "bones": {"fan": {"twistDeg": r6(360 * (turns0 + (turns1 - turns0) * k / n))}}} for k in range(n + 1)]


CLIPS = [
    clip("lift", 6, False, [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
         [{"anchor": a, "fromS": 0, "toS": 1} for a in BEARER_CONTACTS] + [{"anchor": a, "fromS": 1, "toS": 6} for a in LUGS] + [{"anchor": a, "fromS": 0, "toS": 6} for a in RING_CONTACTS],
         [("take-up", 0, 1), ("raise", 1, 5), ("hold", 5, 6)], [(1, "contact-off", None)], []),
    clip("start-up", 20, False, [{"t": 0, "pose": "reinstalled-off", "ease": "linear", "bones": {"fan": {"twistDeg": 0}}}, {"t": 4, "pose": "reinstalled-off", "ease": "linear", "bones": {"fan": {"twistDeg": 0}}}, {"t": 8, "pose": "reinstalled", "ease": "linear", "bones": {"fan": {"twistDeg": 360}}}] + spin(12, 20, 3, 11, "reinstalled", 2),
         [{"anchor": a, "fromS": 0, "toS": 20} for a in FEET],
         [("pump-on", 0, 4), ("fan-runs-up", 4, 12), ("duty", 12, 20)], [(0, "operating", "cooling"), (4, "operating", "fan"), (12, "thermal", None)],
         [{"target": "operating:cooling", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 0.5}, {"t": 12, "v": 1}, {"t": 20, "v": 1}]}, {"target": "operating:fan", "ease": "linear", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 0}, {"t": 12, "v": 1}, {"t": 20, "v": 1}]}]),
    clip("run", 4, True, spin(0, 4, 0, 4, "reinstalled"), [{"anchor": a, "fromS": 0, "toS": 4} for a in FEET], [("duty", 0, 4)], [(0, "operating", "fan")], []),
]

THERMAL = {
    "environment": {"airTempC": 12, "meanRadiantTempC": 11, "skyTempC": 2, "groundTempC": 10, "relativeHumidity": 0.8, "windMS": 1.0, "windDirectionDeg": 0, "solarWM2": 150, "diffuseFraction": 0.8, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "cooling", "title": t("Water circulation and heat rejection", "Wasserumlauf und Rückkühlung"), "levels": [{"v": 0, "title": t("Drained or pump off", "Entleert oder Pumpe aus")}, {"v": 0.5, "title": t("Part load, 31/28 degC", "Teillast, 31/28 °C")}, {"v": 1, "title": t("115 kW, 20 m3/h from 35 to 30 degC", "115 kW, 20 m3/h von 35 auf 30 °C")}]},
        {"id": "fan", "title": t("Fan speed", "Lüfterdrehzahl"), "levels": [{"v": 0, "title": t("Stopped", "Stillstand")}, {"v": 0.5, "title": t("Half speed", "Halbe Drehzahl")}, {"v": 1, "title": t("Rated, 1.1 kW shaft power, 3.9 m3/s", "Nenndrehzahl, 1,1 kW Wellenleistung, 3,9 m3/s")}]},
    ],
    "regions": REGIONS,
    "emitters": [{"id": "plume", "kind": "fan", "title": t("Saturated discharge air, the wet plume", "Gesättigte Abluft, der Schwaden"), "anchor": "fan-outlet", "directionDeg": 90, "diameterM": 0.9, "operatingKey": "fan", "volumeFlowM3S": AIR_M3S, "temperatureRiseK": 8, "vapourKgPerKg": 0.0147, "source": "authored-estimate", "reference": "vdi-heat-atlas"}],
    "assumptions": ASSUMPTIONS_THERMAL,
}

STRUCTURE = {"gravityMS2": G, "dynamics": "quasi-static", "supports": [], "assumptions": ASSUMPTIONS_STRUCTURE, "clinical": False}

TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "ventilation", "plumbing", "cooling-tower", "evaporative-cooling", "grp", "galvanised-steel", "axial-fan", "louvre", "limescale", "plume", "wet-surface", "dismantled", "stored-on-bearers"]
NEW_TAGS = {"cooling-tower": t("Cooling tower", "Kühlturm"), "grp": t("Glass-reinforced plastic", "Glasfaserverstärkter Kunststoff")}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance["notes"]
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def representation(scale):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[scale]
    elevation, front, plan = VIEWS[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": SCALE_HATCHES[scale], "geometry": {"elevation": elevation(), "front": front(), "plan": plan()}, "decisions": DECISIONS[scale]}


def volume(scale):
    """🧊 The authored volume of one scale."""
    return {"status": "authored", "denominator": scale, "body": [body_solid(p) for p in PARTS[scale] if p["only"] != "thermal"], "thermal": thermal_solids(scale), "structure": structure_solids(scale), "decisions": VOLUME_DECISIONS[scale]}


ASSET = {
    "id": SLUG,
    "category": "components",
    "title": t("Used Open Cooling Tower", "Gebrauchter offener Kühlturm"),
    "summary": SUMMARY(MASS),
    "tags": [{"id": i, "title": TAGS.get(i) or NEW_TAGS[i]} for i in TAG_IDS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-24", "references": REFERENCES, "notes": NOTES}),
    "dimensions": {"heightM": r6(BEAR + LUG_V1), "widthM": r6(RCX + 0.53), "depthM": BEAR_LEN, "massKg": MASS},
    "materials": MATERIALS,
    "rig": {"kind": "mechanical", "root": "yard", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {str(s): representation(s) for s in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(s): volume(s) for s in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

DOC = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}

if __name__ == "__main__":
    (HERE / "🔣️.json").write_text(json.dumps(DOC, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"[DEBUG] wrote {SLUG}: mass {MASS} kg (tower {TOWER_KG}, louvres {LOUVRE_KG}, ring {RING_KG}, fan {FAN_KG}, bearers 2 x {BEARER_KG})")
    print(f"[DEBUG] solids {[(s, len(PARTS[s])) for s in PARTS]}")
