"""🔥️ Authoritative chisel of the staffage asset `reclaimed-cast-iron-stove`: states every hand-chosen number of parts, rig, poses, clips, thermal and structure and writes `🔣️.json` next to this file. Every scale has its own hand-written part list; the 2D shapes of a scale are drawn from the same numbers as its solids, the detail strokes are drawn by hand.

Run: `python3 author-reclaimed-cast-iron-stove.py` (prints the derived masses and centres used in the report).

@see ../../brief.md — the asset contract
@see ../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the proof tools
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
SLUG = "reclaimed-cast-iron-stove"
PT = 0.144
HP = 0.002
SB = PT + HP
TP = SB + 1.10
PLATE_X = (-0.45, 0.55)
PLATE_Z = 0.4
PLATE_SHIFT = 0.15
PLATE_KG = 12.56
PLATE_T = {50: HP, 100: HP, 200: 0.008, 500: 0.075}
WEB = 0.0022
ZS = 0.13
XR = 0.165
RHO_IRON = 7150.0
RHO_STEEL = 7850.0
EX = 0.46
ER = 0.062
DX_REIN = -2.6


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r5(v):
    """🎯️ Rounds a number or nested list to 0.01 mm."""
    if isinstance(v, (list, tuple)):
        return [r5(x) for x in v]
    return round(v, 5) + 0.0


BONES = {}


def bone(id, parent, x, y, z, length, joint, title, mass=None):
    """🦴️ Registers a bone (all rest angles 0, so bone-local axes are world axes) and keeps its world origin."""
    ox, oy, oz = (0.0, 0.0, 0.0) if parent is None else BONES[parent]["world"]
    b = {"id": id, "parent": parent, "title": title, "x": r5(x), "y": r5(y), "angleDeg": 0, "lengthM": length, "joint": joint}
    if z:
        b["z"] = r5(z)
    if mass:
        b["mass"] = mass
    BONES[id] = {"def": b, "world": (ox + x, oy + y, oz + z)}


def W(id):
    """🌐️ World rest origin of a bone."""
    return BONES[id]["world"]


def pris(axis, lo, hi):
    """↕️ A prismatic joint."""
    return {"type": "prismatic", "axisDeg": axis, "minM": lo, "maxM": hi}


def rev_joint(lo, hi):
    """🔄️ A revolute joint."""
    return {"type": "revolute", "minDeg": lo, "maxDeg": hi}


LEG = math.hypot(0.6 - XR, TP - PT)
LEG_DEG = math.degrees(math.atan2(TP - PT, XR - 0.6))
LEG_DX, LEG_DY = (XR - 0.6) / LEG, (TP - PT) / LEG
DROP = PT - WEB * LEG_DY
HANG = 270.0 - LEG_DEG
FLAT = 90.0
FOLD_TOP = LEG_DEG - 180.0
RATCHET_AT = (0.40, 0.52)


def poly_moments(poly):
    """🧮️ Area and first moments of a closed polygon."""
    a = sx = sy = sxy = 0.0
    n = len(poly)
    for i in range(n):
        x0, y0 = poly[i]
        x1, y1 = poly[(i + 1) % n]
        c = x0 * y1 - x1 * y0
        a += c / 2
        sx += (x0 + x1) * c / 6
        sy += (y0 + y1) * c / 6
        sxy += (2 * x0 * y0 + x0 * y1 + x1 * y0 + 2 * x1 * y1) * c / 24
    s = 1 if a >= 0 else -1
    return a * s, sx * s, sy * s, sxy * s


def revolve_mass(outer, inner, rho):
    """⚖️ Mass and axial centre of a turned part from its (y, r) contour (Pappus, exact for polygons); a solid part closes through the axis."""
    ring = list(outer) + (list(reversed(inner)) if inner else [(outer[-1][0], 0.0), (outer[0][0], 0.0)])
    _, _, sy, sxy = poly_moments(ring)
    return 2 * math.pi * sy * rho, sxy / sy


def part(id, bone, kind, mat, tone, region, **k):
    """🧩️ One physical part in world rest coordinates."""
    return dict(id=id, bone=bone, kind=kind, mat=mat, tone=tone, region=region, **k)


def box(id, bone, mat, tone, region, x, y, z, **k):
    """📦️ Axis-aligned box from (x0,x1), (y0,y1), (z0,z1)."""
    return part(id, bone, "box", mat, tone, region, x=x, y=y, z=z, **k)


def rev(id, bone, mat, tone, region, c, prof, inner=None, y0=SB, **k):
    """🏺️ Turned part about a vertical axis through c=(x,z): outer contour (y, r) above `y0`, optionally the inner contour of a cast wall."""
    if k.get("prof2d"):
        k["prof2d"] = [(y + y0, r) for y, r in k["prof2d"]]
    return part(id, bone, "rev", mat, tone, region, c=c, prof=[(y + y0, r) for y, r in prof], inner=[(y + y0, r) for y, r in inner] if inner else None, **k)


def revx(id, bone, mat, tone, region, c, prof, **k):
    """🛢️ Turned part about the forward axis through c=(y,z): contour (x, r)."""
    return part(id, bone, "revx", mat, tone, region, c=c, prof=prof, **k)


def arc(id, bone, mat, tone, region, r0, r1, half, y, n=8, **k):
    """🚪️ A curved door plate: the ring sector between two radii, `half` degrees to either side of the forward axis, over a height range above the stove base."""
    return part(id, bone, "arc", mat, tone, region, r0=r0, r1=r1, half=half, y=(y[0] + SB, y[1] + SB), n=n, **k)


def cap(id, bone, mat, tone, region, p0, p1, ra, rb, **k):
    """💊️ Capsule between two world points."""
    return part(id, bone, "cap", mat, tone, region, p0=p0, p1=p1, ra=ra, rb=rb, **k)


def prism(id, bone, mat, tone, region, pts, z, **k):
    """🔷️ A side profile (x, y) swept laterally over z=(z0,z1); with `slab` (centre, length and thickness, angle) the solid is the same rectangle as a turned box, so that a thin inclined band is a sheet by its thickness."""
    return part(id, bone, "prism", mat, tone, region, pts=pts, z=z, **k)


def polar(r, deg, y):
    """🧭️ A point on the stove at radius r, `deg` from the forward axis towards the left, height y above its base."""
    return (r * math.cos(math.radians(deg)), y + SB, r * math.sin(math.radians(deg)))


def elbow(id, tone, centre, dirs, origin, n=16, **k):
    """↪️ A mitred flue elbow of 124 mm outer diameter: the centre line (x, y) from the socket up and back, with the in-plane direction of every ring (scaled by 1/cos of the mitre half angle)."""
    return part(id, "elbow", "mesh", "sheet-steel-blued", tone, "flue-elbow", centre=centre, dirs=dirs, o=origin, n=n, **k)


ELBOW_CENTRE = (-0.12, 0.10)


def elbow_line(planes):
    """📐️ Centre line and ring directions of an elbow whose mitre planes pass through the bend centre at the given angles."""
    half = math.radians(planes[0])
    rr = 0.12 / math.cos(half)
    centre = [(0.0, 0.0)] + [(ELBOW_CENTRE[0] + rr * math.cos(math.radians(a)), ELBOW_CENTRE[1] + rr * math.sin(math.radians(a))) for a in planes] + [(-0.22, 0.22)]
    dirs = [(1.0, 0.0)] + [(math.cos(math.radians(a)) / math.cos(half), math.sin(math.radians(a)) / math.cos(half)) for a in planes] + [(0.0, 1.0)]
    return centre, dirs


def pallet_50():
    """🪵️ EPAL 1200 x 800 x 144 mm pallet (EN 13698-1), long side ahead: 3 bottom boards, 9 blocks, 3 stringer boards, 5 deck boards, one of them a lighter replacement."""
    P = []
    m, t = "spruce-weathered", 0.72
    for n, z in (("left", (0.3, 0.4)), ("centre", (-0.0725, 0.0725)), ("right", (-0.4, -0.3))):
        P.append(box(f"bottom-board-{n}", "pallet", m, t - 0.06, "pallet", (-0.6, 0.6), (0, 0.022), z))
        for rn, x in (("back", (-0.6, -0.455)), ("middle", (-0.0725, 0.0725)), ("front", (0.455, 0.6))):
            P.append(box(f"block-{rn}-{n}", "pallet", m, t - 0.1, "pallet", x, (0.022, 0.1), z))
    for rn, x in (("back", (-0.6, -0.455)), ("middle", (-0.0725, 0.0725)), ("front", (0.455, 0.6))):
        P.append(box(f"stringer-{rn}", "pallet", m, t - 0.03, "pallet", x, (0.1, 0.122), (-0.4, 0.4)))
    for i, z in enumerate(((0.255, 0.4), (0.11375, 0.21375), (-0.0725, 0.0725), (-0.21375, -0.11375), (-0.4, -0.255))):
        P.append(box(f"deck-board-{i + 1}", "pallet", "spruce-new" if i == 3 else m, 0.84 if i == 3 else t, "pallet", (-0.6, 0.6), (0.122, PT), z))
    return P


def pallet_100():
    """🪵️ The pallet at 1:100: each bottom board with its three blocks is one comb-shaped runner, under three stringers and five deck boards."""
    P = []
    m, t = "spruce-weathered", 0.72
    comb = [(-0.6, 0), (0.6, 0), (0.6, 0.1), (0.455, 0.1), (0.455, 0.022), (0.0725, 0.022), (0.0725, 0.1), (-0.0725, 0.1), (-0.0725, 0.022), (-0.455, 0.022), (-0.455, 0.1), (-0.6, 0.1)]
    for n, z in (("left", (0.3, 0.4)), ("centre", (-0.0725, 0.0725)), ("right", (-0.4, -0.3))):
        P.append(prism(f"runner-{n}", "pallet", m, t - 0.08, "pallet", comb, z))
    for rn, x in (("back", (-0.6, -0.455)), ("middle", (-0.0725, 0.0725)), ("front", (0.455, 0.6))):
        P.append(box(f"stringer-{rn}", "pallet", m, t - 0.03, "pallet", x, (0.1, 0.122), (-0.4, 0.4)))
    for i, z in enumerate(((0.255, 0.4), (0.11375, 0.21375), (-0.0725, 0.0725), (-0.21375, -0.11375), (-0.4, -0.255))):
        P.append(box(f"deck-board-{i + 1}", "pallet", m, t, "pallet", (-0.6, 0.6), (0.122, PT), z))
    return P


def pallet_200():
    """🪵️ The pallet at 1:200: a 44 mm deck on nine 100 mm feet."""
    P = [box("deck", "pallet", "spruce-weathered", 0.72, "pallet", (-0.6, 0.6), (0.1, PT), (-0.4, 0.4))]
    for n, z in (("left", (0.3, 0.4)), ("centre", (-0.0725, 0.0725)), ("right", (-0.4, -0.3))):
        for rn, x in (("back", (-0.6, -0.455)), ("middle", (-0.0725, 0.0725)), ("front", (0.455, 0.6))):
            P.append(box(f"foot-block-{rn}-{n}", "pallet", "spruce-weathered", 0.64, "pallet", x, (0, 0.1), z))
    return P


def pallet_500():
    """🪵️ The pallet at 1:500: one block."""
    return [box("pallet-block", "pallet", "spruce-weathered", 0.72, "pallet", (-0.6, 0.6), (0, PT), (-0.4, 0.4))]


IRON, BLACK = "cast-iron-rusted", "cast-iron-blacked"
FEET = (("front-left", 0.115, 0.115), ("front-right", 0.115, -0.115), ("back-left", -0.115, 0.115), ("back-right", -0.115, -0.115))
ASH_OUT = [(0.115, 0.19), (0.30, 0.19), (0.304, 0.2), (0.326, 0.2), (0.33, 0.19)]
ASH_IN = [(0.115, 0.182), (0.30, 0.182), (0.33, 0.172)]
FIRE_OUT = [(0.33, 0.18), (0.80, 0.18)]
FIRE_IN = [(0.33, 0.172), (0.80, 0.172)]
UP_OUT = [(0.80, 0.18), (0.804, 0.192), (0.826, 0.192), (0.83, 0.18), (1.03, 0.18), (1.05, 0.186), (1.07, 0.197), (1.088, 0.206)]
UP_IN = [(0.80, 0.172), (1.088, 0.172)]
SKIRT_OUT = [(0.08, 0.205), (0.086, 0.215), (0.105, 0.215), (0.115, 0.2)]
SKIRT_IN = [(0.08, 0.182), (0.115, 0.182)]
FOOT = [(0, 0.026), (0.012, 0.028), (0.022, 0.02), (0.055, 0.018), (0.08, 0.03)]
CEMENT_OUT = [(1.10, 0.073), (1.108, 0.07), (1.115, 0.062)]
CEMENT_IN = [(1.10, 0.059), (1.115, 0.059)]


def stove_50():
    """🔥️ The stove at 1:50 as cast: four paw feet, ash-pit floor and skirt, three cast shells of 8 mm with two belt rings and a cornice, the 12 mm top plate with its lid and knob, the 118 mm flue collar with the crust of old furnace cement, the two curved doors with hinges, latches and the draught rosette."""
    P = []
    for n, x, z in FEET:
        P.append(rev(f"foot-{n}", "stove", IRON, 0.26, "ash-pit", (x, z), FOOT))
    P.append(rev("ash-floor", "stove", IRON, 0.28, "ash-pit", (0, 0), [(0.08, 0.182), (0.092, 0.182)]))
    P.append(rev("base-skirt", "stove", IRON, 0.28, "ash-pit", (0, 0), SKIRT_OUT, SKIRT_IN))
    P.append(rev("ash-shell", "stove", IRON, 0.32, "ash-pit", (0, 0), ASH_OUT, ASH_IN))
    P.append(rev("fire-shell", "stove", IRON, 0.38, "fire-chamber", (0, 0), FIRE_OUT, FIRE_IN))
    P.append(rev("upper-shell", "stove", IRON, 0.33, "upper-body", (0, 0), UP_OUT, UP_IN))
    P.append(rev("top-plate", "stove", IRON, 0.3, "upper-body", (0, 0), [(1.088, 0.21), (1.10, 0.21)]))
    P.append(rev("lid", "stove", BLACK, 0.22, "upper-body", (0.07, 0), [(1.10, 0.08), (1.108, 0.08)]))
    P.append(rev("lid-knob", "stove", BLACK, 0.2, "upper-body", (0.07, 0), [(1.108, 0.011), (1.118, 0.009), (1.126, 0.016), (1.136, 0.016), (1.14, 0.009)], role="detail"))
    P.append(rev("flue-collar", "stove", "cast-iron-sooted", 0.2, "flue-collar", (-0.11, 0), [(1.10, 0.059), (1.16, 0.059)], [(1.10, 0.052), (1.16, 0.052)]))
    P.append(rev("cement-crust", "stove", "furnace-cement", 0.7, "flue-collar", (-0.11, 0), CEMENT_OUT, CEMENT_IN, role="detail"))
    P.append(arc("fire-door", "stove", BLACK, 0.24, "doors", 0.18, 0.192, 33, (0.42, 0.68)))
    P.append(cap("fire-door-latch", "stove", "steel-bolt", 0.5, "doors", polar(0.192, -26, 0.55), polar(0.222, -26, 0.55), 0.007, 0.012, role="detail"))
    for i, y in enumerate(((0.455, 0.495), (0.605, 0.645))):
        P.append(cap(f"fire-door-hinge-{i + 1}", "stove", BLACK, 0.2, "doors", polar(0.189, 35, y[0]), polar(0.189, 35, y[1]), 0.0075, 0.0075, role="detail"))
    P.append(arc("ash-door", "stove", BLACK, 0.24, "doors", 0.19, 0.2015, 27, (0.15, 0.28)))
    P.append(cap("ash-door-latch", "stove", BLACK, 0.2, "doors", polar(0.2015, -21, 0.2175), polar(0.228, -21, 0.2175), 0.007, 0.011, role="detail"))
    P.append(cap("ash-door-hinge", "stove", BLACK, 0.2, "doors", polar(0.198, 29, 0.195), polar(0.198, 29, 0.24), 0.0075, 0.0075, role="detail"))
    P.append(revx("air-rosette", "stove", BLACK, 0.3, "doors", (0.2175 + SB, 0), [(0.197, 0.036), (0.2095, 0.036)], role="detail"))
    P.append(revx("air-rosette-boss", "stove", BLACK, 0.2, "doors", (0.2175 + SB, 0), [(0.2095, 0.012), (0.2215, 0.009)], role="detail"))
    return P


def stove_100():
    """🔥️ The stove at 1:100: tapered feet, the ash pit as one turned plinth, fire chamber and upper body as shells, a 15 mm top plate with the lid knob, the collar, the two doors 16 mm proud with their latches."""
    P = []
    for n, x, z in FEET:
        P.append(rev(f"foot-{n}", "stove", IRON, 0.26, "ash-pit", (x, z), [(0, 0.028), (0.02, 0.02), (0.08, 0.03)]))
    P.append(rev("plinth", "stove", IRON, 0.3, "ash-pit", (0, 0), [(0.08, 0.215), (0.11, 0.215), (0.115, 0.19), (0.30, 0.19), (0.30, 0.2), (0.33, 0.2)]))
    P.append(rev("fire-shell", "stove", IRON, 0.38, "fire-chamber", (0, 0), FIRE_OUT, [(0.33, 0.164), (0.80, 0.164)]))
    P.append(rev("upper-shell", "stove", IRON, 0.33, "upper-body", (0, 0), [(0.80, 0.192), (0.83, 0.192), (0.83, 0.18), (1.04, 0.18), (1.085, 0.206)], [(0.80, 0.164), (1.085, 0.164)]))
    P.append(rev("top-plate", "stove", IRON, 0.3, "upper-body", (0, 0), [(1.085, 0.21), (1.10, 0.21)]))
    P.append(rev("lid-knob", "stove", BLACK, 0.2, "upper-body", (0.07, 0), [(1.10, 0.016), (1.135, 0.016)], role="detail"))
    P.append(rev("flue-collar", "stove", "cast-iron-sooted", 0.2, "flue-collar", (-0.11, 0), [(1.10, 0.059), (1.16, 0.059)], [(1.10, 0.05), (1.16, 0.05)]))
    P.append(arc("fire-door", "stove", BLACK, 0.24, "doors", 0.176, 0.196, 33, (0.42, 0.68), n=6))
    P.append(cap("fire-door-latch", "stove", "steel-bolt", 0.5, "doors", polar(0.196, -26, 0.55), polar(0.226, -26, 0.55), 0.008, 0.012, role="detail"))
    P.append(arc("ash-door", "stove", BLACK, 0.24, "doors", 0.186, 0.206, 27, (0.15, 0.28), n=6))
    P.append(cap("ash-door-latch", "stove", BLACK, 0.2, "doors", polar(0.206, -21, 0.2175), polar(0.232, -21, 0.2175), 0.008, 0.008, role="detail"))
    return P


def stove_200():
    """🔥️ The stove at 1:200: four round feet, plinth, fire chamber and upper body with cornice as three turned masses, the collar as a stub and the doors as 30 mm blocks standing their true 12 mm proud: in the side view the body outline takes them in over the whole band 1:150 to 1:350, the front view shows them."""
    P = []
    for n, x, z in FEET:
        P.append(rev(f"foot-{n}", "stove", IRON, 0.26, "ash-pit", (x, z), [(PLATE_T[200] - HP, 0.03), (0.08, 0.03)]))
    P.append(rev("plinth", "stove", IRON, 0.3, "ash-pit", (0, 0), [(0.08, 0.215), (0.115, 0.215), (0.115, 0.19), (0.30, 0.19), (0.30, 0.2), (0.33, 0.2)]))
    P.append(rev("fire-body", "stove", IRON, 0.38, "fire-chamber", (0, 0), FIRE_OUT))
    P.append(rev("upper-body", "stove", IRON, 0.33, "upper-body", (0, 0), [(0.80, 0.195), (0.83, 0.195), (0.83, 0.18), (1.04, 0.18), (1.07, 0.21), (1.10, 0.21)]))
    P.append(rev("flue-collar", "stove", "cast-iron-sooted", 0.2, "flue-collar", (-0.11, 0), [(1.10, 0.059), (1.16, 0.059)]))
    P.append(arc("fire-door", "stove", BLACK, 0.24, "doors", 0.162, 0.192, 30, (0.42, 0.68), n=4))
    P.append(arc("ash-door", "stove", BLACK, 0.24, "doors", 0.172, 0.202, 27, (0.15, 0.27), n=4))
    return P


def stove_500():
    """🔥️ The stove at 1:500: a drum for the ash pit standing on the plate slab that takes the foot zone in, the fire chamber (two solids, drawn as one stepped shape that carries both regions, because the 257 mm of the drum over the slab are no feature of their own at 1:1000), the upper body with an 80 mm cornice block, the collar widened to 75 mm height and the doors as 75 mm blocks."""
    return [
        rev("stove-base", "stove", IRON, 0.3, "ash-pit", (0, 0), [(PLATE_T[500] - HP, 0.215), (0.115, 0.215), (0.115, 0.195), (0.33, 0.195)],
            regions=["ash-pit", "fire-chamber"], prof2d=[(PLATE_T[500] - HP, 0.215), (0.115, 0.215), (0.115, 0.195), (0.33, 0.195), (0.33, 0.18), (0.80, 0.18)]),
        rev("stove-fire", "stove", IRON, 0.38, "fire-chamber", (0, 0), FIRE_OUT, no2d=True),
        rev("stove-top", "stove", IRON, 0.33, "upper-body", (0, 0), [(0.80, 0.18), (1.02, 0.18), (1.02, 0.21), (1.10, 0.21)]),
        rev("flue-collar", "stove", "cast-iron-sooted", 0.2, "flue-collar", (-0.11, 0), [(1.10, 0.06), (1.175, 0.06)]),
        arc("fire-door", "stove", BLACK, 0.24, "doors", 0.12, 0.195, 33, (0.42, 0.68), n=3),
        arc("ash-door", "stove", BLACK, 0.24, "doors", 0.135, 0.21, 27, (0.15, 0.28), n=3),
    ]


def elbow_parts(scale):
    """↪️ The loose 90 degree flue elbow standing on its socket in front of the stove: four mitred pieces at 1:50, three at 1:100, a single mitre at 1:200, two crossing tubes at 1:500."""
    o = (EX, SB)
    if scale == 50:
        c, d = elbow_line((15, 45, 75))
        return [elbow("flue-elbow", 0.38, c, d, o, n=20)]
    if scale == 100:
        c, d = elbow_line((22.5, 67.5))
        return [elbow("flue-elbow", 0.38, c, d, o, n=14)]
    if scale == 200:
        return [elbow("flue-elbow", 0.38, [(0, PLATE_T[200] - HP), (0, 0.22), (-0.22, 0.22)], [(1, 0), (1, 1), (0, 1)], o, n=10)]
    return [rev("elbow-socket", "elbow", "sheet-steel-blued", 0.38, "flue-elbow", (EX, 0), [(PLATE_T[500] - HP, ER), (0.282, ER)]),
            revx("elbow-arm", "elbow", "sheet-steel-blued", 0.38, "flue-elbow", (SB + 0.22, 0), [(EX - 0.22, ER), (EX, ER)])]


def plate_parts(scale):
    """🟫️ The hearth plate of 2 mm sheet steel, 1.0 x 0.8 m: stored it lies on the deck under stove and elbow, reinstalled on the floor under the stove, reaching 0.5 m ahead of the fire door; widened to 8 mm at 1:200 and to a 75 mm slab that takes the foot zone in at 1:500."""
    return [box("hearth-plate", "hearth-plate", "sheet-steel-plate", 0.56, "hearth-plate", PLATE_X, (PT, PT + PLATE_T[scale]), (-PLATE_Z, PLATE_Z), sheet=scale != 500)]


STRAP_IN = {50: (WEB, 0.0), 100: (WEB, 0.0), 200: (0.033, 0.0058), 500: (0.085, 0.083)}


def strap_parts(scale):
    """🎗️ Two 50 mm ratchet straps over the top plate, 130 mm either side of the centre plane: each leg is a short end at the claw hook and the long run to the edge of the top plate, with the two halves over the top, ratchet and claw hooks at 1:50, the ratchet alone at 1:100; at 1:200 the ends are 30 mm blocks that take the hooks in and the runs 8 mm bands; at 1:500 ends and runs are 75 mm bars."""
    P = []
    web = "polyester-webbing"
    tin_end, tin_run = STRAP_IN[scale]
    for s, zc in (("l", ZS), ("r", -ZS)):
        z = (zc - 0.025, zc + 0.025) if scale != 500 else tuple(sorted((zc / ZS * 0.105, zc / ZS * 0.18)))
        for e, sg in (("front", 1), ("back", -1)):
            a, b = (sg * 0.6, PT), (sg * XR, TP)
            d = (a[0] + sg * LEG_DX * DROP, PT + LEG_DY * DROP)
            square = lambda t: (d[0] - sg * LEG_DY * LEG_DY * t, d[1] + LEG_DX * LEG_DY * t)
            if scale in (50, 100):
                t, n = WEB * LEG_DY, (-sg * LEG_DY, LEG_DX)
                P.append(prism(f"strap-{s}-{e}-end", f"strap-{s}-{e}", web, 0.6, "straps", [a, d, (d[0] + n[0] * t, d[1] + n[1] * t), (a[0] + n[0] * t, a[1] + n[1] * t)], z, sheet=True,
                               slab=dict(c=((a[0] + d[0] + n[0] * t) / 2, (a[1] + d[1] + n[1] * t) / 2), size=(DROP, t), deg=math.degrees(math.atan2(LEG_DY, sg * LEG_DX)))))
            else:
                P.append(prism(f"strap-{s}-{e}-end", f"strap-{s}-{e}", web, 0.6, "straps", [a, d, square(tin_end), (a[0] - sg * tin_end, a[1])], z))
            P.append(prism(f"strap-{s}-{e}-leg", f"strap-{s}-{e}-run", web, 0.6, "straps", [(d[0] + sg * WEB, d[1]), (b[0] + sg * WEB, b[1]), (b[0] - sg * tin_run, b[1]), square(tin_run)], z, slender=scale != 500))
            if scale in (50, 100):
                P.append(box(f"strap-{s}-{e}-top", f"strap-{s}-{e}-top", web, 0.6, "straps", tuple(sorted((0.0, sg * XR))), (TP, TP + 0.002), z, sheet=True))
            if scale == 50:
                P.append(box(f"strap-{s}-{e}-hook", "pallet", "steel-zinc", 0.45, "straps", tuple(sorted((sg * 0.6, sg * 0.608))), (0.096, 0.146), z, role="detail"))
        if scale in (50, 100):
            nx, ny = LEG_DY, -LEG_DX
            rt = 0.032 if scale == 50 else 0.036
            q = lambda t, h: (0.6 + WEB + LEG_DX * t + nx * h, PT + LEG_DY * t + ny * h)
            P.append(prism(f"strap-{s}-ratchet", f"strap-{s}-ratchet", "steel-zinc", 0.45, "straps", [q(RATCHET_AT[0], 0), q(RATCHET_AT[0], rt), q(RATCHET_AT[1], rt), q(RATCHET_AT[1], 0)], (zc - 0.03, zc + 0.03), role="detail"))
    return P


def parts(scale):
    """🧰️ Every body part of one scale."""
    return {50: pallet_50, 100: pallet_100, 200: pallet_200, 500: pallet_500}[scale]() + {50: stove_50, 100: stove_100, 200: stove_200, 500: stove_500}[scale]() + plate_parts(scale) + elbow_parts(scale) + strap_parts(scale)


def arc_points(p):
    """🌙️ The ring sector of a door as plan points (x, z)."""
    n, h = p["n"], p["half"]
    angs = [math.radians(-h + 2 * h * i / n) for i in range(n + 1)]
    return [(p["r1"] * math.cos(a), p["r1"] * math.sin(a)) for a in angs] + [(p["r0"] * math.cos(a), p["r0"] * math.sin(a)) for a in reversed(angs)]


def mesh_of(p):
    """🕸️ Vertices (elbow-local) and outward triangles of the mitred tube of an elbow part."""
    n, r = p["n"], ER
    V, Tr = [], []
    for (cx, cy), (ax, ay) in zip(p["centre"], p["dirs"]):
        for j in range(n):
            f = 2 * math.pi * j / n
            V.append([cx + r * math.cos(f) * ax, cy + r * math.cos(f) * ay, r * math.sin(f)])
    k = len(p["centre"])
    for i in range(k - 1):
        for j in range(n):
            a, b, c, d = i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j
            Tr += [[a, b, c], [a, c, d]]
    s, e = len(V), len(V) + 1
    V.append([p["centre"][0][0], p["centre"][0][1], 0.0])
    V.append([p["centre"][-1][0], p["centre"][-1][1], 0.0])
    for j in range(n):
        Tr.append([s, (j + 1) % n, j])
        Tr.append([e, (k - 1) * n + j, (k - 1) * n + (j + 1) % n])
    vol = sum(sum(V[a][i] * (V[b][(i + 1) % 3] * V[c][(i + 2) % 3] - V[b][(i + 2) % 3] * V[c][(i + 1) % 3]) for i in range(3)) for a, b, c in Tr) / 6
    if vol < 0:
        Tr = [[a, c, b] for a, b, c in Tr]
    return V, Tr


def mesh_outline(p):
    """✏️ The side outline of an elbow part, elbow-local (x, y)."""
    out = [(cx + ER * ax, cy + ER * ay) for (cx, cy), (ax, ay) in zip(p["centre"], p["dirs"])]
    inn = [(cx - ER * ax, cy - ER * ay) for (cx, cy), (ax, ay) in zip(p["centre"], p["dirs"])]
    return out + list(reversed(inn))


def solid_of(p):
    """🧊️ The volume solid of a part, in its bone's rest frame."""
    bn = p["bone"]
    o = W(bn)
    s = {"id": p["id"], "bone": bn, "material": p["mat"], "role": p.get("role", "body"), "tone": p["tone"]}
    if p.get("sheet"):
        s["sheet"] = True
    if p.get("slender"):
        s["slender"] = True
    k = p["kind"]
    if k == "box":
        (x0, x1), (y0, y1), (z0, z1) = p["x"], p["y"], p["z"]
        s.update(kind="box", size=r5([x1 - x0, y1 - y0, z1 - z0]), transform={"translation": r5([(x0 + x1) / 2 - o[0], (y0 + y1) / 2 - o[1], (z0 + z1) / 2 - o[2]])})
    elif k == "rev":
        prof = [[y - o[1], r] for y, r in p["prof"]]
        if p["inner"]:
            prof += [[y - o[1], r] for y, r in reversed(p["inner"])] + [prof[0]]
        s.update(kind="revolve", profile=r5(prof), axis=[0, 1, 0], origin=r5([p["c"][0] - o[0], 0.0, p["c"][1] - o[2]]))
    elif k == "revx":
        s.update(kind="revolve", profile=r5([[x - o[0], r] for x, r in p["prof"]]), axis=[1, 0, 0], origin=r5([0.0, p["c"][0] - o[1], p["c"][1] - o[2]]))
    elif k == "arc":
        s.update(kind="extrude", profile=r5([[z - o[2], x - o[0]] for x, z in arc_points(p)]), plane="zx", **{"from": r5(p["y"][0] - o[1]), "to": r5(p["y"][1] - o[1])})
    elif k == "cap":
        s.update(kind="capsule", p0=r5([p["p0"][i] - o[i] for i in range(3)]), p1=r5([p["p1"][i] - o[i] for i in range(3)]), r0=p["ra"], r1=p["rb"])
    elif k == "prism" and p.get("slab"):
        b, h = p["slab"], math.radians(p["slab"]["deg"]) / 2
        s.update(kind="box", size=r5([b["size"][0], b["size"][1], p["z"][1] - p["z"][0]]), transform={"translation": r5([b["c"][0] - o[0], b["c"][1] - o[1], (p["z"][0] + p["z"][1]) / 2 - o[2]]), "rotation": r5([0.0, 0.0, math.sin(h), math.cos(h)])})
    elif k == "prism":
        s.update(kind="extrude", profile=r5([[x - o[0], y - o[1]] for x, y in p["pts"]]), plane="xy", **{"from": r5(p["z"][0] - o[2]), "to": r5(p["z"][1] - o[2])})
    elif k == "mesh":
        V, Tr = mesh_of(p)
        s.update(kind="polyhedron", vertices=r5(V), triangles=Tr)
    return s


def extents(p):
    """📏️ World bounding box of a part as ((x0,x1),(y0,y1),(z0,z1))."""
    k = p["kind"]
    if k == "box":
        return p["x"], p["y"], p["z"]
    if k == "rev":
        rr = max(r for _, r in p["prof"])
        ys = [y for y, _ in p["prof"]]
        return (p["c"][0] - rr, p["c"][0] + rr), (min(ys), max(ys)), (p["c"][1] - rr, p["c"][1] + rr)
    if k == "revx":
        rr = max(r for _, r in p["prof"])
        xs = [x for x, _ in p["prof"]]
        return (min(xs), max(xs)), (p["c"][0] - rr, p["c"][0] + rr), (p["c"][1] - rr, p["c"][1] + rr)
    if k == "arc":
        pp = arc_points(p)
        return (min(x for x, _ in pp), max(x for x, _ in pp)), p["y"], (min(z for _, z in pp), max(z for _, z in pp))
    if k == "cap":
        r = max(p["ra"], p["rb"])
        return tuple((min(p["p0"][i], p["p1"][i]) - r, max(p["p0"][i], p["p1"][i]) + r) for i in range(3))
    if k == "prism":
        return (min(x for x, _ in p["pts"]), max(x for x, _ in p["pts"])), (min(y for _, y in p["pts"]), max(y for _, y in p["pts"])), p["z"]
    if k == "mesh":
        pp = mesh_outline(p)
        ox, oy = p["o"]
        return (ox + min(x for x, _ in pp), ox + max(x for x, _ in pp)), (oy + min(y for _, y in pp), oy + max(y for _, y in pp)), (-ER, ER)


def rect(x0, x1, y0, y1):
    """▭ Rect geometry."""
    return {"kind": "rect", "x": r5(x0), "y": r5(y0), "w": r5(x1 - x0), "h": r5(y1 - y0)}


def ell(cx, cy, r):
    """⚪️ Circle geometry."""
    return {"kind": "ellipse", "cx": r5(cx), "cy": r5(cy), "rx": r5(r), "ry": r5(r)}


def poly(pts, closed=True):
    """〰️ Poly geometry."""
    return {"kind": "poly", "points": r5([list(q) for q in pts]), "closed": closed}


def capsule(a, b, c, d, ra, rb):
    """💊️ Capsule geometry, a circle where it points at the viewer."""
    if math.hypot(c - a, d - b) < 1e-6:
        return ell(a, b, max(ra, rb))
    return {"kind": "capsule", "x0": r5(a), "y0": r5(b), "x1": r5(c), "y1": r5(d), "r0": ra, "r1": rb}


def arc_cap(cx, cy, r, a0, a1, n=8):
    """🌈️ Points of a circular arc."""
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def views_of(p):
    """🖼️ The three 2D geometries (elevation in bone-local u,v; front in world z,y; plan in world x,z) of a part."""
    o = W(p["bone"])
    (x0, x1), (y0, y1), (z0, z1) = extents(p)
    k = p["kind"]
    E, F, Pl = rect(x0 - o[0], x1 - o[0], y0 - o[1], y1 - o[1]), rect(z0, z1, y0, y1), rect(x0, x1, z0, z1)
    if k == "rev":
        cx, cz = p["c"]
        left = [(-r, y) for y, r in p.get("prof2d") or p["prof"]]
        ring = left + [(-a, b) for a, b in reversed(left)]
        E = poly([(cx + a - o[0], b - o[1]) for a, b in ring])
        F = poly([(cz + a, b) for a, b in ring])
        Pl = ell(cx, cz, max(r for _, r in p["prof"]))
    elif k == "revx":
        cy, cz = p["c"]
        up = [(x, r) for x, r in p["prof"]]
        ring = up + [(a, -b) for a, b in reversed(up)]
        E = poly([(a - o[0], cy + b - o[1]) for a, b in ring])
        F = ell(cz, cy, max(r for _, r in p["prof"]))
        Pl = poly([(a, cz + b) for a, b in ring])
    elif k == "arc":
        Pl = poly(arc_points(p))
    elif k == "cap":
        a, b = p["p0"], p["p1"]
        E = capsule(a[0] - o[0], a[1] - o[1], b[0] - o[0], b[1] - o[1], p["ra"], p["rb"])
        F = capsule(a[2], a[1], b[2], b[1], p["ra"], p["rb"])
        Pl = capsule(a[0], a[2], b[0], b[2], p["ra"], p["rb"])
    elif k == "prism":
        E = poly([(x - o[0], y - o[1]) for x, y in p["pts"]])
    elif k == "mesh":
        ox, oy = p["o"]
        n = {20: 10, 14: 8, 10: 6}[p["n"]]
        E = poly([(x + ox - o[0], y + oy - o[1]) for x, y in mesh_outline(p)])
        F = poly([(-ER, oy), (ER, oy)] + arc_cap(0, oy + 0.22, ER, 0, 180, n))
        Pl = poly([(ox - 0.22, -ER)] + arc_cap(ox, 0, ER, -90, 90, n) + [(ox - 0.22, ER)])
    return E, F, Pl


def shapes_of(plist, details):
    """✏️ The geometry of one representation: every part in three views in depth order, then the hand-drawn detail strokes."""
    G = {"elevation": [], "front": [], "plan": []}
    nearest = {"elevation": lambda e: -e[2][0], "front": lambda e: e[0][1], "plan": lambda e: e[1][1]}
    rank = {v: {q["id"]: i for i, q in enumerate(sorted(plist, key=lambda q: (nearest[v](extents(q)), q["id"])))} for v in nearest}
    for p in plist:
        if p.get("no2d"):
            continue
        vs = views_of(p)
        hinged = p["bone"].startswith("strap-")
        if hinged:
            (x0, x1), (y0, y1), (z0, z1) = extents(p)
            o = W(p["bone"])
            side = poly([(x - o[0], y - o[1]) for x, y in p["pts"]]) if p["kind"] == "prism" else poly([(x0 - o[0], y0 - o[1]), (x1 - o[0], y0 - o[1]), (x1 - o[0], y1 - o[1]), (x0 - o[0], y1 - o[1])])
            vs = (vs[0], side, side)
        for v, g in zip(("elevation", "front", "plan"), vs):
            sh = {"id": p["id"], "bone": p["bone"], "role": p.get("role", "body"), "z": round(1.0 + 0.01 * rank[v][p["id"]], 3), "filled": True, "tone": p["tone"], "region": p["region"], "material": p["mat"]}
            if p.get("regions"):
                del sh["region"]
                sh["regions"] = p["regions"]
            if hinged and v != "elevation":
                sh["solid"] = {"kind": "extruded", "sweep": "w", "z0": r5(z0), "z1": r5(z1)}
            sh.update(g)
            G[v].append(sh)
    zc = 1.0 + 0.01 * len(plist)
    for v, lst in details.items():
        for n, d in enumerate(lst):
            on = d.get("on")
            zd = 1.0 + 0.01 * rank[v][on] + 0.001 + 0.0001 * n if on in rank[v] else zc
            sh = {"id": d["id"], "bone": d["bone"], "role": d["role"], "z": round(zd, 4), "filled": d.get("filled", False), "tone": d.get("tone", 0.3), "region": d["region"]}
            sh.update(d["g"])
            G[v].append(sh)
            zc += 0.01
    return G


def det(id, bone, role, region, g, filled=False, tone=0.3, on=None):
    """🖊️ A hand-drawn stroke; `on` names the part it lies on, so whatever stands in front of that part covers the stroke too."""
    return dict(id=id, bone=bone, role=role, region=region, g=g, filled=filled, tone=tone, on=on)


def line(pts):
    """➖️ An open stroke."""
    return poly(pts, False)


def details(scale):
    """🖋️ The hand-drawn strokes of each scale and view: belt and cornice edges, door panels, lid rings, collar bore, elbow seams, rust blooms and runs, the bright rubbed edges of doors and lid, the bead and scorch of the hearth plate, board grain."""
    E, F, Pl = [], [], []
    S = lambda i, role, region, g, **k: det(i, "stove", role, region, g, **k)
    if scale == 50:
        for i, (y, r, reg) in enumerate(((0.115, 0.19, "ash-pit"), (0.304, 0.2, "ash-pit"), (0.326, 0.2, "ash-pit"), (0.804, 0.192, "upper-body"), (0.826, 0.192, "upper-body"), (1.03, 0.18, "upper-body"), (1.088, 0.206, "upper-body"))):
            host = "ash-shell" if reg == "ash-pit" else "upper-shell"
            E.append(S(f"ring-edge-{i + 1}", "detail", reg, line([(-r, y), (r, y)]), on=host))
            F.append(S(f"ring-edge-{i + 1}", "detail", reg, line([(-r, y + SB), (r, y + SB)]), on=host))
        F.append(S("fire-door-panel", "detail", "doors", rect(-0.08, 0.08, SB + 0.445, SB + 0.655)))
        F.append(S("fire-door-spy", "detail", "doors", ell(0, SB + 0.61, 0.016), tone=0.15))
        for i, y in enumerate((0.475, 0.625)):
            F.append(S(f"fire-door-strap-{i + 1}", "detail", "doors", line([(0.105, SB + y), (0.03, SB + y)])))
        F.append(S("ash-door-panel", "detail", "doors", rect(-0.075, 0.075, SB + 0.165, SB + 0.265), on="ash-door"))
        for i, a in enumerate((20, 80, 140, 200, 260, 320)):
            c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
            F.append(S(f"rosette-port-{i + 1}", "detail", "doors", line([(0.014 * c, SB + 0.2175 + 0.014 * s_), (0.031 * c, SB + 0.2175 + 0.031 * s_)]), tone=0.1, on="air-rosette-boss"))
        for i, pts in enumerate(([(-0.13, 0.70), (-0.09, 0.74), (-0.03, 0.73), (-0.02, 0.69), (-0.07, 0.66), (-0.12, 0.67)], [(0.03, 0.94), (0.08, 0.97), (0.12, 0.95), (0.10, 0.91), (0.05, 0.90)], [(-0.10, 0.20), (-0.06, 0.23), (-0.01, 0.21), (-0.04, 0.17), (-0.09, 0.17)])):
            E.append(S(f"rust-bloom-{i + 1}", "texture", ("fire-chamber", "upper-body", "ash-pit")[i], poly(pts)))
        for i, (x, y0, y1) in enumerate(((-0.06, 0.80, 0.71), (0.05, 0.80, 0.74), (0.11, 0.30, 0.22), (-0.12, 1.03, 0.95))):
            E.append(S(f"rust-run-{i + 1}", "texture", "fire-chamber" if 0.33 < y1 < 0.8 else ("upper-body" if y1 > 0.8 else "ash-pit"), line([(x, y0), (x + 0.004, (y0 + y1) / 2), (x - 0.002, y1)])))
        for i, pts in enumerate(([(-0.085, SB + 0.72), (-0.05, SB + 0.765), (-0.02, SB + 0.74), (-0.045, SB + 0.705)], [(0.085, SB + 0.36), (0.12, SB + 0.395), (0.172, SB + 0.385), (0.165, SB + 0.35), (0.11, SB + 0.34)], [(0.0, SB + 0.93), (0.03, SB + 0.975), (0.075, SB + 0.96), (0.06, SB + 0.915)])):
            F.append(S(f"rust-bloom-{i + 1}", "texture", ("fire-chamber", "fire-chamber", "upper-body")[i], poly(pts), on=("fire-shell", "fire-shell", "upper-shell")[i]))
        bright = dict(filled=True, tone=0.82)
        F.append(S("fire-door-worn-latch-edge", "texture", "doors", poly([(-0.104, SB + 0.47), (-0.093, SB + 0.485), (-0.091, SB + 0.615), (-0.104, SB + 0.63)]), on="fire-door", **bright))
        F.append(S("fire-door-worn-sill", "texture", "doors", poly([(-0.07, SB + 0.421), (0.05, SB + 0.421), (0.04, SB + 0.432), (-0.06, SB + 0.432)]), on="fire-door", **bright))
        F.append(S("ash-door-worn-latch-edge", "texture", "doors", poly([(-0.0905, SB + 0.19), (-0.08, SB + 0.2), (-0.08, SB + 0.245), (-0.0905, SB + 0.255)]), on="ash-door", **bright))
        F.append(S("ash-door-worn-head", "texture", "doors", poly([(-0.06, SB + 0.279), (0.06, SB + 0.279), (0.05, SB + 0.268), (-0.05, SB + 0.268)]), on="ash-door", **bright))
        E.append(S("fire-door-worn-edge", "texture", "doors", poly([(0.181, 0.47), (0.192, 0.47), (0.192, 0.63), (0.181, 0.63)]), **bright))
        E.append(S("ash-door-worn-edge", "texture", "doors", poly([(0.191, 0.25), (0.2015, 0.25), (0.2015, 0.28), (0.191, 0.28)]), **bright))
        E.append(S("lid-worn-rim", "texture", "upper-body", poly([(0.105, 1.10), (0.15, 1.10), (0.15, 1.108), (0.112, 1.108)]), on="lid", **bright))
        Pl.append(S("lid-worn-rim", "texture", "upper-body", poly(arc_cap(0.07, 0, 0.079, -55, 45, 10) + list(reversed(arc_cap(0.07, 0, 0.066, -55, 45, 10)))), on="lid", **bright))
        H = lambda i, role, g, **k: det(i, "hearth-plate", role, "hearth-plate", g, on="hearth-plate", **k)
        Pl.append(H("plate-bead", "detail", rect(PLATE_X[0] + 0.015, PLATE_X[1] - 0.015, -PLATE_Z + 0.015, PLATE_Z - 0.015)))
        Pl.append(H("plate-scorch", "texture", poly([(0.12, -0.09), (0.2, -0.13), (0.31, -0.1), (0.34, 0.02), (0.29, 0.12), (0.18, 0.11), (0.13, 0.03)])))
        for i, z in enumerate((0.33, -0.02, -0.36)):
            Pl.append(det(f"deck-grain-{i + 1}", "pallet", "texture", "pallet", line([(-0.58, z), (-0.2, z + 0.006), (0.1, z - 0.004), (0.58, z + 0.003)]), on="deck-board-5"))
        for i, x in enumerate((-0.5275, 0.0, 0.5275)):
            Pl.append(det(f"nail-row-{i + 1}", "pallet", "texture", "pallet", line([(x, -0.38), (x, 0.38)]), on="deck-board-5"))
        for i, x in enumerate((0.03, 0.63, 1.05)):
            E.append(det(f"board-check-{i + 1}", "pallet", "texture", "pallet", line([(x, 0.128), (x + 0.07, 0.133), (x + 0.12, 0.13)])))
    elif scale == 100:
        for i, (y, r, reg) in enumerate(((0.115, 0.19, "ash-pit"), (0.30, 0.2, "ash-pit"), (0.83, 0.192, "upper-body"), (1.085, 0.206, "upper-body"))):
            host = "plinth" if reg == "ash-pit" else "upper-shell"
            E.append(S(f"ring-edge-{i + 1}", "detail", reg, line([(-r, y), (r, y)]), on=host))
            F.append(S(f"ring-edge-{i + 1}", "detail", reg, line([(-r, y + SB), (r, y + SB)]), on=host))
        F.append(S("fire-door-panel", "detail", "doors", rect(-0.075, 0.075, SB + 0.45, SB + 0.65)))
        F.append(S("air-rosette", "detail", "doors", ell(0, SB + 0.2175, 0.034), on="ash-door"))
        Pl.append(S("lid", "detail", "upper-body", ell(0.07, 0, 0.08)))
        Pl.append(S("collar-bore", "detail", "flue-collar", ell(-0.11, 0, 0.05), filled=True, tone=0.08))
        c, d = elbow_line((22.5, 67.5))
        for i in (1, 2):
            E.append(det(f"elbow-seam-{i}", "elbow", "detail", "flue-elbow", line([(c[i][0] + ER * d[i][0], c[i][1] + ER * d[i][1]), (c[i][0] - ER * d[i][0], c[i][1] - ER * d[i][1])])))
        F.append(det("elbow-end", "elbow", "detail", "flue-elbow", ell(0, SB + 0.22, 0.056), filled=True, tone=0.08))
    elif scale == 200:
        E.append(S("belt-edge", "detail", "upper-body", line([(-0.18, 0.83), (0.18, 0.83)]), on="upper-body"))
        F.append(S("belt-edge", "detail", "upper-body", line([(-0.18, 0.83 + SB), (0.18, 0.83 + SB)]), on="upper-body"))
        Pl.append(S("lid", "detail", "upper-body", ell(0.07, 0, 0.08)))
    return {"elevation": E, "front": F, "plan": Pl}


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
REGIONS = ["fire-chamber", "upper-body", "ash-pit", "doors", "flue-collar", "flue-elbow", "hearth-plate", "pallet", "straps"]


def representation(scale, plist):
    """🗺️ One authored representation."""
    from author_texts import DECISIONS
    lo, hi = RANGE[scale]
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": [],
            "geometry": shapes_of(plist, details(scale)), "decisions": {k: T(*v) for k, v in DECISIONS[scale].items()}}


def thermal_list(scale, plist):
    """🌡️ The thermal model made spatial: every body solid is the surface of its region; at 1:50 the fireclay lining stands as a second shell inside the fire chamber; the flue gas leaves at the end of the elbow, the plume rises from the top plate."""
    out = []
    for p in plist:
        t = {"id": f"th-{p['id']}", "of": p["id"], "region": p["region"]}
        if scale == 50 and p["region"] == "fire-chamber":
            t["layer"] = "shell"
        out.append(t)
    if scale == 50:
        s = solid_of(rev("th-lining", "stove", "fireclay", 0.8, "fire-chamber", (0, 0), [(0.34, 0.172), (0.74, 0.172)], [(0.34, 0.147), (0.74, 0.147)]))
        s.update(region="fire-chamber", layer="lining")
        out.append(s)
    gl = {50: 0.01, 100: 0.02, 200: 0.03, 500: 0.075}[scale]
    ph = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}[scale]
    g = solid_of(revx("th-flue-gas", "elbow", "sheet-steel-blued", 0.2, "flue-elbow", (SB + 0.22, 0), [(EX - 0.22, 0.05), (EX - 0.22 + gl, 0.05)], role="detail"))
    g.update(region="flue-elbow", tags=["flue-gas"])
    out.append(g)
    pl = solid_of(rev("th-stove-plume", "stove", IRON, 0.3, "upper-body", (0, 0), [(1.0995 - ph, 0.15), (1.0995, 0.15)], role="detail"))
    pl.update(region="upper-body", tags=["stove-plume"])
    out.append(pl)
    return out




def structure_list(scale, plist, com):
    """🏗️ The load path made spatial: pallet runners as supports at their contact anchors, blocks and feet as joints, boards, shells, elbow and straps as members, markers at the centres of mass."""
    out = []
    for p in plist:
        i = p["id"]
        e = {"id": f"st-{i}", "of": i, "member": p["bone"]}
        if i.startswith(("block-", "foot-", "strap-l-ratchet", "strap-r-ratchet")) or i.endswith("-hook"):
            e["part"] = "joint"
        elif p.get("role") == "detail" or p["region"] == "doors":
            continue
        else:
            e["part"] = "member"
        out.append(e)
    rm = {50: 0.012, 100: 0.02, 200: 0.03, 500: 0.05}[scale]
    for b, (x, y) in com.items():
        o = W(b)
        ry = rm
        if b == "hearth-plate":
            ry = PLATE_T[scale] / 2
            y = PT + ry
        out.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "steel-zinc", "role": "detail", "tone": 0.5, "radii": [rm, ry, rm], "transform": {"translation": r5([x - o[0], y - o[1], 0])}, "member": b, "part": "mass"})
    return out


def volume(scale, plist, com):
    """🧊️ One authored volume."""
    from author_texts import VOLUME_DECISIONS
    return {"status": "authored", "denominator": scale, "body": [solid_of(p) for p in plist], "thermal": thermal_list(scale, plist), "structure": structure_list(scale, plist, com), "decisions": [T(*d) for d in VOLUME_DECISIONS[scale]]}


def masses():
    """⚖️ Mass and centre of the stove from its 1:50 castings (section x density) plus the fittings inside the closed body, of the elbow from its sheet, of the pallet from EN 13698-1."""
    items = []
    for n, x, z in FEET:
        m, y = revolve_mass(FOOT, None, RHO_IRON)
        items.append((f"foot-{n}", m, x, y))
    for name, o, i, x in (("ash-floor", [(0.08, 0.182), (0.092, 0.182)], None, 0), ("base-skirt", SKIRT_OUT, SKIRT_IN, 0), ("ash-shell", ASH_OUT, ASH_IN, 0), ("fire-shell", FIRE_OUT, FIRE_IN, 0), ("upper-shell", UP_OUT, UP_IN, 0),
                          ("top-plate", [(1.088, 0.21), (1.10, 0.21)], None, 0), ("lid", [(1.10, 0.08), (1.108, 0.08)], None, 0.07), ("flue-collar", [(1.10, 0.059), (1.16, 0.059)], [(1.10, 0.052), (1.16, 0.052)], -0.11)):
        m, y = revolve_mass(o, i, RHO_IRON)
        items.append((name, m, x, y))
    for name, r0, r1, half, (y0, y1) in (("fire-door", 0.18, 0.192, 33, (0.42, 0.68)), ("ash-door", 0.19, 0.2015, 27, (0.15, 0.28))):
        th = math.radians(2 * half)
        m = th * (r1 * r1 - r0 * r0) / 2 * (y1 - y0) * RHO_IRON
        items.append((name, m, (r0 + r1) / 2 * math.sin(th / 2) / (th / 2), (y0 + y1) / 2))
    items.append(("latches-hinges-rosette-knob", 0.9, 0.17, 0.42))
    items.append(("fireclay-lining", math.pi * (0.172 ** 2 - 0.147 ** 2) * 0.40 * 2000, 0, 0.54))
    items.append(("grate-and-bars", 6.0, 0, 0.335))
    items.append(("baffle", 3.0, 0, 0.9))
    items.append(("ash-pan", 1.5, 0.02, 0.15))
    m = sum(i[1] for i in items)
    x = sum(i[1] * i[2] for i in items) / m
    y = sum(i[1] * i[3] for i in items) / m
    c, _ = elbow_line((15, 45, 75))
    L = sum(math.hypot(c[i + 1][0] - c[i][0], c[i + 1][1] - c[i][1]) for i in range(len(c) - 1))
    me = L * math.pi * 0.122 * 0.002 * RHO_STEEL
    return {"items": items, "stove": (m, x, y), "elbow": (me, -0.075, 0.155), "elbowLength": L}


def anchors():
    """📍️ Runner contacts, fork contacts, the four feet, the flue outlet, the plume origin and the two service loads."""
    A = []
    for n, z, w in (("left", 0.35, 0.1), ("centre", 0.0, 0.145), ("right", -0.35, 0.1)):
        de = {"left": "Linkes", "centre": "Mittleres", "right": "Rechtes"}[n]
        A.append({"id": f"runner-{n}", "bone": "pallet", "x": 0.6, "y": 0, "z": z, "kind": "contact", "title": T(f"{n.capitalize()} bottom board of the pallet on the yard floor", f"{de} Bodenbrett der Palette auf dem Lagerboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.2, "footprintWidthM": w, "frictionCoefficient": 0.5})
    for n, z in (("left", 0.19), ("right", -0.19)):
        A.append({"id": f"fork-{n}", "bone": "pallet", "x": 0.6, "y": 0.1, "z": z, "kind": "contact", "title": T(f"{n.capitalize()} fork arm under the three stringer boards", ("Linker" if n == "left" else "Rechter") + " Gabelzinken unter den drei Querbrettern"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.0, "footprintWidthM": 0.1, "frictionCoefficient": 0.4})
    for n, x, z in FEET:
        de = {"front-left": "vorne links", "front-right": "vorne rechts", "back-left": "hinten links", "back-right": "hinten rechts"}[n]
        A.append({"id": f"foot-{n}", "bone": "stove", "x": x, "y": 0, "z": z, "kind": "contact", "title": T(f"Cast foot {n.replace('-', ' ')} on the hearth plate", f"Gussfuß {de} auf der Ofenplatte"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.05, "footprintWidthM": 0.05, "frictionCoefficient": 0.4})
    A.append({"id": "plate-floor", "bone": "hearth-plate", "x": 0.05, "y": 0, "z": 0, "kind": "contact", "title": T("Hearth plate on the floor of the room", "Ofenblech auf dem Boden des Raums"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.0, "footprintWidthM": 0.8, "frictionCoefficient": 0.4})
    A.append({"id": "flue-outlet", "bone": "elbow", "x": -0.22, "y": 0.22, "kind": "emitter", "title": T("End of the flue elbow at the chimney inlet", "Ende des Rauchrohrbogens am Schornsteinanschluss")})
    A.append({"id": "top-centre", "bone": "stove", "x": 0, "y": 1.10, "kind": "emitter", "title": T("Centre of the top plate", "Mitte der Deckplatte")})
    A.append({"id": "grate-centre", "bone": "stove", "x": 0, "y": 0.40, "kind": "load", "title": T("Fuel bed on the grate", "Glutbett auf dem Rost")})
    A.append({"id": "lid-centre", "bone": "stove", "x": 0.07, "y": 1.108, "kind": "load", "title": T("Kettle on the lid", "Kessel auf dem Deckel")})
    return A


RUNNERS = ["runner-left", "runner-centre", "runner-right"]
FOOT_IDS = [f"foot-{n}" for n, _, _ in FEET]


def bind(level, yard, sun=0.0):
    """🌬️ A thermal binding of every region and emitter: on the pallet in the unheated hall, or on the hearth plate in a room."""
    reg = {r: {"exposedFraction": 1, "sunlitFraction": sun} for r in REGIONS}
    reg["hearth-plate"] = {"exposedFraction": 0.5, "sunlitFraction": sun, "contact": {"fraction": 0.5, "tempC": 14 if yard else 18}}
    reg["pallet"] = {"exposedFraction": 0.9, "sunlitFraction": sun, "contact": {"fraction": 0.1, "tempC": 14}}
    reg["ash-pit"] = {"exposedFraction": 0.99, "sunlitFraction": sun, "contact": {"fraction": 0.01, "tempC": 14 if yard else 18}}
    return {"operating": {"fire": level}, "regions": reg, "emitters": {"flue-gas": level, "stove-plume": level}}


def offsets(state):
    """🎚️ Bone offsets: lifted the pallet rises with everything on it; reinstalled the strap ends hang down the pallet ends and the runs lie on the floor with the ratchets turned up, the stove stands 2.6 m behind the pallet on its hearth plate, which is drawn 0.15 m forward under the fire door, and the elbow sits on the collar."""
    B = {}
    if state == "lifted":
        B["pallet"] = {"dy": 0.25}
    if state == "reinstalled":
        for s in "lr":
            B[f"strap-{s}-front"] = {"angleDeg": round(HANG, 3)}
            B[f"strap-{s}-front-run"] = {"angleDeg": FLAT}
            B[f"strap-{s}-front-top"] = {"angleDeg": round(FOLD_TOP, 3)}
            B[f"strap-{s}-ratchet"] = {"angleDeg": 180.0}
            B[f"strap-{s}-back"] = {"angleDeg": round(-HANG, 3)}
            B[f"strap-{s}-back-run"] = {"angleDeg": -FLAT}
            B[f"strap-{s}-back-top"] = {"angleDeg": round(-FOLD_TOP, 3)}
        B["stove-shift"] = {"dx": DX_REIN}
        B["stove"] = {"dy": -PT}
        B["hearth-plate"] = {"dx": PLATE_SHIFT}
        B["elbow-shift"] = {"dx": -0.11 - EX}
        B["elbow"] = {"dy": 1.11}
    return B


def loads(firing):
    """🧲️ Service loads of the reinstalled stove."""
    L = [{"id": "fuel-charge", "kind": "carried", "title": T("Charge of 3 kg of split beech logs on the grate, 29 N", "Auflage von 3 kg Buchenscheiten auf dem Rost, 29 N"), "anchor": "grate-centre", "fxN": 0, "fyN": -29.4, "source": "authored-estimate", "reference": "en-13240"}]
    if firing:
        L.append({"id": "kettle", "kind": "carried", "title": T("Kettle with 3 l of water on the lid, 39 N", "Kessel mit 3 l Wasser auf dem Deckel, 39 N"), "anchor": "lid-centre", "fxN": 0, "fyN": -39.2, "source": "illustrative"})
    return L


def poses():
    """🧍️ Stored (default), lifted on the fork, reinstalled firing, reinstalled cold."""
    from author_texts import POSE_TEXT
    P = []
    for pid, state, contacts, th, ld in (("stored", "stored", RUNNERS, bind(0, True), []), ("lifted", "lifted", ["fork-left", "fork-right"], bind(0, True), []),
                                         ("reinstalled", "reinstalled", RUNNERS + ["plate-floor"] + FOOT_IDS, bind(1, False), loads(True)), ("reinstalled-cold", "reinstalled", RUNNERS + ["plate-floor"] + FOOT_IDS, bind(0, False), loads(False))):
        t = POSE_TEXT[pid]
        P.append({"id": pid, "title": T(*t[0]), "description": T(*t[1]), "bones": offsets(state), "ground": "authored", "contacts": contacts, "thermal": th, "loads": ld})
    return P


def clips():
    """🎞️ The lift on the fork and the heat-up of the reinstalled stove."""
    from author_texts import CLIP_TEXT
    lift = {"id": "lift", "title": T(*CLIP_TEXT["lift"][0]), "description": T(*CLIP_TEXT["lift"][1]), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 5, "pose": "lifted", "ease": "smooth"}, {"t": 6, "pose": "lifted", "ease": "smooth"}],
            "contacts": [{"anchor": a, "fromS": 0, "toS": 1.05} for a in RUNNERS] + [{"anchor": a, "fromS": 1, "toS": 6} for a in ("fork-left", "fork-right")],
            "phases": [{"id": "enter", "fromS": 0, "toS": 1, "title": T("Fork enters", "Gabel fährt ein")}, {"id": "hoist", "fromS": 1, "toS": 5, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 5, "toS": 6, "title": T("Held for travel", "Fahrstellung")}],
            "events": [{"t": 1, "kind": "contact-on", "title": T("Fork arms take the stringer boards", "Gabelzinken fassen die Querbretter"), "target": "fork-left"}, {"t": 1.05, "kind": "contact-off", "title": T("Bottom boards leave the floor", "Bodenbretter verlassen den Boden"), "target": "runner-centre"}], "tracks": []}
    fire = [{"t": 0, "v": 0}, {"t": 120, "v": 0.35}, {"t": 900, "v": 1}, {"t": 1800, "v": 1}]
    heat = {"id": "heat-up", "title": T(*CLIP_TEXT["heat-up"][0]), "description": T(*CLIP_TEXT["heat-up"][1]), "durationS": 1800, "fps": 1, "loop": False, "rootMotion": "none",
            "keys": [{"t": 0, "pose": "reinstalled-cold", "ease": "step"}, {"t": 120, "pose": "reinstalled", "ease": "step"}, {"t": 1800, "pose": "reinstalled", "ease": "step"}],
            "contacts": [{"anchor": a, "fromS": 0, "toS": 1800} for a in RUNNERS + ["plate-floor"] + FOOT_IDS],
            "phases": [{"id": "kindling", "fromS": 0, "toS": 120, "title": T("Kindling", "Anfeuern")}, {"id": "burn-up", "fromS": 120, "toS": 900, "title": T("Burning up", "Hochbrennen")}, {"id": "nominal", "fromS": 900, "toS": 1800, "title": T("Nominal output", "Nennleistung")}],
            "events": [{"t": 0, "kind": "ignition", "title": T("Kindling lit", "Anzündholz brennt"), "target": "fire"}, {"t": 120, "kind": "load-on", "title": T("Kettle set on the lid", "Kessel auf den Deckel gestellt"), "target": "kettle"}, {"t": 900, "kind": "operating", "title": T("Nominal 6 kW reached", "Nennleistung 6 kW erreicht"), "target": "fire"}],
            "tracks": [{"target": "operating:fire", "ease": "linear", "keys": fire}, {"target": "emitter:flue-gas", "ease": "linear", "keys": fire},
                       {"target": "emitter:stove-plume", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 120, "v": 0.1}, {"t": 1500, "v": 1}, {"t": 1800, "v": 1}]}]}
    return [lift, heat]


def rig(M):
    """🦴️ The rig: yard, pallet (rises on the fork), the stove on a two-axis slide, the hearth plate on a slide under the stove, the elbow on a two-axis slide of the stove, and per strap two ends hinged at the deck ends, their runs, the halves over the top and the ratchet."""
    ms, xs, ys = M["stove"]
    me, xe, ye = M["elbow"]
    bone("yard", None, 0, 0, 0, 0.05, {"type": "fixed"}, T("Yard reference point of the component exchange (fixed root)", "Bezugspunkt im Lager der Bauteilbörse (feste Wurzel)"))
    bone("pallet", "yard", -0.6, 0, 0, 1.2, pris(90, 0, 0.3), T("EPAL pallet with the two ratchet straps (rises on the fork)", "EPAL-Palette mit den zwei Ratschengurten (hebt sich auf der Gabel)"),
         {"kg": 27.2, "comX": 0.6, "comY": 0.085, "distribution": "uniform", "source": "literature", "reference": "en-13698-1"})
    bone("stove-shift", "pallet", 0.6, SB, 0, 0.05, pris(0, -2.7, 0), T("Stove slide along the floor (massless)", "Ofenschieber längs des Bodens (masselos)"))
    bone("stove", "stove-shift", 0, 0, 0, 0.2, pris(90, -PT, 0.02), T("Cast-iron stove from the feet to the flue collar", "Gusseisenofen von den Füßen bis zum Rauchrohrstutzen"),
         {"kg": round(ms, 3), "comX": round(xs, 4), "comY": round(ys, 4), "distribution": "point", "source": "authored-estimate", "reference": "en-1561"})
    bone("hearth-plate", "stove", 0, -HP, 0, 1.0, pris(0, 0, 0.2), T("Hearth plate of sheet steel under the stove (slides forward under the fire door)", "Ofenblech unter dem Ofen (rückt unter die Feuertür vor)"),
         {"kg": PLATE_KG, "comX": 0.05, "comY": HP / 2, "distribution": "point", "source": "authored-estimate", "reference": "mfeuv-2007"})
    bone("elbow-shift", "stove", EX, 0, 0, 0.05, pris(0, -0.6, 0), T("Elbow slide towards the collar (massless)", "Bogenschieber zum Stutzen (masselos)"))
    bone("elbow", "elbow-shift", 0, 0, 0, 0.1, pris(90, 0, 1.2), T("Sheet-steel flue elbow, loose", "Rauchrohrbogen aus Stahlblech, lose"),
         {"kg": round(me, 3), "comX": xe, "comY": ye, "distribution": "point", "source": "literature", "reference": "en-1856-2"})
    for s, zc in (("l", ZS), ("r", -ZS)):
        side = T("left", "links") if s == "l" else T("right", "rechts")
        for e, sg in (("front", 1), ("back", -1)):
            lim = lambda lo, hi: rev_joint(lo, hi) if sg > 0 else rev_joint(-hi, -lo)
            end = T("front", "vorderes") if sg > 0 else T("back", "hinteres")
            half = T("front", "vordere") if sg > 0 else T("back", "hintere")
            bone(f"strap-{s}-{e}", "pallet", 0.6 + sg * 0.6, PT, zc, 0.05, lim(0, 160), T(f"Strap {side['en']}, {end['en']} end hooked on the deck end", f"Gurt {side['de']}, {end['de']} Ende am Deckende eingehakt"))
            bone(f"strap-{s}-{e}-run", f"strap-{s}-{e}", sg * LEG_DX * DROP, LEG_DY * DROP, 0, 0.05, lim(0, 90), T(f"Strap {side['en']}, {end['en']} run up to the top plate", f"Gurt {side['de']}, {end['de']} Trum bis zur Deckplatte"))
            bone(f"strap-{s}-{e}-top", f"strap-{s}-{e}-run", sg * LEG_DX * (LEG - DROP), LEG_DY * (LEG - DROP), 0, 0.05, lim(-70, 0), T(f"Strap {side['en']}, {half['en']} half over the top plate", f"Gurt {side['de']}, {half['de']} Hälfte über der Deckplatte"))
            if sg > 0:
                mid = (RATCHET_AT[0] + RATCHET_AT[1]) / 2 - DROP
                bone(f"strap-{s}-ratchet", f"strap-{s}-front-run", WEB + LEG_DX * mid, LEG_DY * mid, 0, 0.05, rev_joint(0, 180), T(f"Ratchet of the strap {side['en']} (turns over when the strap lies opened)", f"Ratsche des Gurts {side['de']} (dreht sich um, wenn der Gurt geöffnet liegt)"))
    return {"kind": "mechanical", "root": "yard", "bones": [b["def"] for b in BONES.values()]}


def main():
    """🏁️ Write the document."""
    from author_texts import ASSET_TEXT, materials, references, thermal_model, structure_model, TAGS
    M = masses()
    rg = rig(M)
    ms, xs, ys = M["stove"]
    me = M["elbow"][0]
    total = ms + me + 27.2 + PLATE_KG
    areas = {"fire-chamber": 0.53, "upper-body": 0.47, "ash-pit": 0.52, "doors": 0.112, "flue-collar": 0.045, "flue-elbow": 0.19, "hearth-plate": 1.6, "pallet": 3.14, "straps": 0.56}
    com = {"pallet": (0.0, 0.085), "stove": (xs, SB + ys), "hearth-plate": (0.05, PT + HP / 2), "elbow": (EX + M["elbow"][1], SB + M["elbow"][2])}
    P = {sc: parts(sc) for sc in (50, 100, 200, 500)}
    fmt = lambda t: T(*[x.format(ms=ms, me=me, total=total, ys=ys) for x in t])
    asset = {
        "id": SLUG, "category": "components", "title": T(*ASSET_TEXT["title"]), "summary": fmt(ASSET_TEXT["summary"]),
        "tags": [{"id": i, "title": T(*t)} for i, t in TAGS],
        "provenance": {"author": "Semio staffage component authors (used and reclaimed completion, author 16)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in references()], "notes": fmt(ASSET_TEXT["notes"])},
        "dimensions": {"heightM": round(SB + 1.16, 4), "widthM": 1.216, "depthM": 0.8, "massKg": round(total, 3)},
        "materials": materials(), "rig": rg, "anchors": anchors(),
        "representations": {str(sc): representation(sc, P[sc]) for sc in (50, 100, 200, 500)},
        "symbols": [], "poses": poses(), "clips": clips(),
        "thermal": thermal_model(areas), "structure": structure_model(ms, me, total),
        "volumes": {str(sc): volume(sc, P[sc], com) for sc in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    print(json.dumps({"items": [(n, round(m, 3), x, round(y, 4)) for n, m, x, y in M["items"]], "stove": M["stove"], "elbow": M["elbow"], "elbowLength": M["elbowLength"], "total": total, "LEG": LEG, "HANG": HANG, "DROP": DROP, "FOLD_TOP": FOLD_TOP,
                      "solids": {sc: len(P[sc]) for sc in P}}, indent=1))


if __name__ == "__main__":
    main()
