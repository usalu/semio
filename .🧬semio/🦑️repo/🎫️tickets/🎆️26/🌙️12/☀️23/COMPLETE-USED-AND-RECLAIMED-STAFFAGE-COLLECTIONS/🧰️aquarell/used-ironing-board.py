"""👕 Used ironing board, folded and leaning, in aquarell at 1:50, 1:100, 1:200 and 1:500: the washed-out cover as a pale ochre wash with a full ochre touch low on the shadow side and the scorch of the soleplate as a neutral cloud with a sepia core, the galvanised tray and iron rest in pale ultramarine, the white scissor legs as pale neutral brush lines and the one black replacement cap as a dark dot. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, text
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-ironing-board", "ground"
CC, CS, SG, SP, PP, RB = "cotton-cover", "cotton-scorched", "steel-galvanised", "steel-painted", "pp-white", "rubber-black"
FP, EP = (F_, P_), (E_, P_)
INK = {"cover": (CC, "yellow-ochre-pale", .9), "cover2": (CC, "yellow-ochre", .68), "cool": (CC, "shadow-blue", .75), "paper": (CC, "paper", .95), "scorch": (CS, "neutral-tint", .6), "core": (CS, "sepia", .5),
       "zinc": (SG, "ultramarine-pale", .85), "zinc2": (SG, "neutral-tint", .6), "tube": (SP, "neutral-tint-pale", .88), "tube2": (SP, "shadow-blue", .72), "cap": (PP, "paper", .95), "black": (RB, "neutral-tint", .5), "black2": (RB, "sepia", .5),
       "g": (CC, "graphite", .35), "gz": (SG, "graphite", .35)}
NOTES = text("Used ironing board, folded and leaning against the wall, painted wet: the washed-out, yellowed cover is a pale ochre wash with a full ochre touch low on the shadow side, the scorch of the soleplate is a neutral cloud with a sepia core, tray and iron rest are pale ultramarine zinc with a neutral touch, the white tubes of the scissor are pale neutral brush lines and the one black replacement cap among three white ones is a dark dot.",
             "Gebrauchtes Bügelbrett, zusammengeklappt an die Wand gelehnt, nass gemalt: der ausgewaschene, vergilbte Bezug ist eine helle Ockerlavierung mit einem vollen Ockertupfer unten auf der Schattenseite, der Brandfleck der Bügelsohle ist eine neutrale Wolke mit Sepiakern, Wanne und Bügeleisenablage sind helles Ultramarin für Zink mit einem neutralen Tupfer, die weissen Rohre der Schere sind helle neutrale Pinsellinien, und die eine schwarze Ersatzkappe unter drei weissen ist ein dunkler Punkt.")


def plate(p, id, bone, ink, z, v, depth, rows, exp=None, line=True, views=ALL, solid=True, proud=0.0, flip=False, flow=3):
    """🫓 A flat soft body lying in the plane of its bone: rows (along the bone, middle across, half width) at height v with half thickness `depth`; `line=False` is a second wash, `proud` lifts its model body out of the form."""
    material, swatch, tone = p.palette[ink]
    sections = [(u, v, w, depth, half, *([exp] if exp else [])) for u, w, half in rows]
    p.soft(id, bone, sections, swatch, material, tone, z, line=line, views=views, flow=flow if line else 6, proud=(proud, 0), solid=solid, flip_plan=flip)


def under(p, id, bone, z, v, depth, rows, exp=None, views=FP):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        plate(p, name, bone, "paper", z, v, depth, rows, exp, line=False, views=views, solid=False)


def pipe(p, id, bone, ink, z, r, *points, role="body", views=ALL, solid=True, tips=True):
    """🖌️ One brush line through points (along, off, across) of its bone, `r` half as wide."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*q, r, r) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=tips)


def pen(p, id, bone, ink, z, *points, r=.0013, **more):
    """✏️ A pencil stroke that follows its bone in every view and in the model."""
    pipe(p, id, bone, ink, z, r, *points, role="detail", tips=False, **more)


def scissor(p, r, tops=True, role="body", lean=0.002, foot=1.14, reach=0.2):
    """✂️ The two nested leg frames: four tubes, the two top bars and the two feet, each one brush line."""
    for side, w in (("l", 1), ("r", -1)):
        views = ALL if side == "l" else FP
        pipe(p, f"inner-tube-{side}", "leg-inner", "tube", (2, 1, 1), r, (0.0, 0.0, 0.14 * w), (0.38, lean, 0.141 * w), (0.8, -lean, 0.139 * w), (foot, 0.0, 0.14 * w), role=role, views=views)
        pipe(p, f"outer-tube-{side}", "leg-outer", "tube", (2.1, 1.1, 1.1), r, (-0.4, 0.0, 0.165 * w), (0.0, -lean, 0.166 * w), (0.4, lean, 0.164 * w), (0.74, 0.0, 0.165 * w), role=role, views=views)
    if tops:
        pipe(p, "inner-top", "leg-inner", "tube", (2.2, 1.2, 1.2), r, (0.0, 0.0, -0.151), (0.002, 0.0, 0.0), (0.0, 0.0, 0.151), role=role)
        pipe(p, "outer-top", "leg-outer", "tube", (2.2, 1.2, 1.2), r, (-0.4, 0.0, -0.176), (-0.402, 0.0, 0.0), (-0.4, 0.0, 0.176), role=role)
    pipe(p, "inner-foot", "leg-inner", "tube", (3, 1.3, 1.3), r, (foot, 0.0, -reach), (foot + 0.003, 0.0, 0.0), (foot, 0.0, 0.2), role=role)
    pipe(p, "outer-foot", "leg-outer", "tube", (3, 1.3, 1.3), r, (0.74, 0.0, -reach), (0.737, 0.0, 0.0), (0.74, 0.0, reach), role=role)


def caps(p, r, long, black, foot=1.14, role="body", white=True):
    """🧢 The four foot caps: three white, the black replacement on the left end of the rear foot."""
    if white:
        pipe(p, "inner-cap-r", "leg-inner", "cap", (3.2, 1.5, 1.5), r, (foot, 0.0, -0.228), (foot, 0.0, -0.228 + long), role=role, tips=False)
        pipe(p, "outer-cap-r", "leg-outer", "cap", (3.2, 1.5, 1.5), r, (0.74, 0.0, -0.228), (0.74, 0.0, -0.228 + long), role=role, tips=False)
        pipe(p, "outer-cap-l", "leg-outer", "cap", (3.2, 1.5, 1.5), r, (0.74, 0.0, 0.228 - long), (0.74, 0.0, 0.228), role=role, tips=False, views=FP)
    pipe(p, "inner-cap-l", "leg-inner", "black", (3.3, 1.6, 1.6), r, (foot, 0.0, 0.234 - black), (foot, 0.0, 0.234), role="texture", tips=False)


def grounds(s, e, f, pl):
    s.ground(E_, "ground", ROOT, e)
    s.ground(F_, "ground", ROOT, f)
    s.ground(P_, "ground", ROOT, pl)


def s50(p):
    s = p.s
    scissor(p, 0.011)
    caps(p, 0.013, 0.032, 0.04)
    pipe(p, "foot-shade", "leg-inner", "tube2", (3.1, 1.4, 1.4), 0.006, (1.146, 0.004, 0.03), (1.147, 0.004, 0.11), (1.146, 0.004, 0.19), role="texture", tips=True)
    pipe(p, "black-core", "leg-inner", "black2", (3.4, 1.7, 1.7), 0.0075, (1.146, 0.004, 0.214), (1.146, 0.004, 0.232), role="texture", tips=False)
    for side, w in (("l", 0.152), ("r", -0.152)):
        p.dot(f"rivet-{side}", "leg-inner", (0.4, 0.0, w), 0.0075, "neutral-tint", SG, .6, (2.4, 1.25, 1.25), views=ALL if side == "l" else FP)
    pipe(p, "rail", "board", "zinc2", (1.5, 0.8, 0.8), 0.009, (0.82, -0.012, 0.0), (1.0, -0.013, 0.001), (1.19, -0.012, 0.0), role="texture")
    pen(p, "lever", "board", "gz", (1.6, 0.9, 0.9), (0.775, -0.004, -0.18), (0.777, -0.004, -0.09), (0.775, -0.004, -0.004), r=.002)
    pipe(p, "lever-grip", "board", "black", (1.7, 2, 2), 0.0075, (0.775, -0.007, -0.186), (0.845, -0.007, -0.187), role="texture", tips=False)
    tray = [(0.006, 0.0, 0.008), (0.035, 0.001, 0.045), (0.075, 0.0, 0.074), (0.14, -0.001, 0.106), (0.24, 0.001, 0.138), (0.36, 0.0, 0.164), (0.52, 0.001, 0.184), (0.68, 0.0, 0.189), (0.95, -0.001, 0.188), (1.165, 0.0, 0.189), (1.196, 0.0, 0.162)]
    plate(p, "tray", "board", "zinc", (4, 3, 3), 0.005, 0.007, tray, 4)
    plate(p, "tray-shade", "board", "zinc2", 0, -0.004, 0.003, [(0.62, -0.12, 0.012), (0.78, -0.105, 0.05), (0.96, -0.09, 0.07), (1.1, -0.1, 0.06), (1.17, -0.12, 0.03)], line=False, views=())
    rest = [(1.19, 0.0, 0.094), (1.26, 0.001, 0.1), (1.36, -0.001, 0.101), (1.44, 0.0, 0.1), (1.468, 0.0, 0.082)]
    plate(p, "rest", "board", "zinc", (4.2, 3.4, 3.4), 0.014, 0.006, rest, 6)
    plate(p, "rest-shade", "board", "zinc2", (0, 3.5, 3.5), 0.019, 0.002, [(1.26, 0.074, 0.006), (1.31, 0.064, 0.022), (1.37, 0.05, 0.038), (1.42, 0.04, 0.05), (1.452, 0.036, 0.04)], line=False, views=FP, proud=0.003, flip=True)
    for side, w in (("l", 0.07), ("r", -0.07)):
        pen(p, f"rest-rod-{side}", "board", "gz", (4.3, 3.6, 3.6), (1.15, 0.022, w), (1.3, 0.023, w + 0.001), (1.44, 0.022, w), r=.0025, views=ALL if side == "l" else FP)
    cover = [(-0.002, 0.0, 0.01), (0.028, 0.001, 0.05), (0.066, 0.0, 0.082), (0.13, -0.002, 0.108), (0.22, 0.001, 0.137), (0.34, 0.0, 0.164), (0.5, 0.002, 0.187), (0.66, 0.0, 0.195), (0.9, -0.002, 0.193), (1.1, 0.001, 0.195), (1.172, 0.0, 0.194), (1.203, 0.0, 0.166)]
    under(p, "cover-paper", "board", (0, 4.9, 4.9), 0.021, 0.011, cover, 3)
    plate(p, "cover", "board", "cover", (5, 5, 5), 0.021, 0.011, cover, 3)
    plate(p, "cover-touch", "board", "cover2", (0, 5.2, 5.2), 0.03, 0.003, [(0.56, 0.168, 0.005), (0.7, 0.158, 0.02), (0.88, 0.146, 0.033), (1.03, 0.128, 0.05), (1.14, 0.108, 0.068), (1.185, 0.1, 0.05)], line=False, views=FP, proud=0.004, flip=True)
    plate(p, "cover-cool", "board", "cool", (0, 5.3, 5.3), 0.031, 0.002, [(1.12, 0.03, 0.02), (1.15, 0.05, 0.09), (1.172, 0.04, 0.12), (1.19, 0.02, 0.1)], line=False, views=FP, proud=0.005, flip=True)
    plate(p, "nose-yellow", "board", "cover2", (0, 5.2, 5.2), 0.03, 0.002, [(0.05, 0.02, 0.012), (0.1, 0.03, 0.04), (0.18, 0.045, 0.05), (0.26, 0.07, 0.03), (0.3, 0.085, 0.01)], line=False, views=FP, proud=0.003, flip=True)
    plate(p, "scorch", "board", "scorch", (0, 5.4, 5.4), 0.031, 0.002, [(0.418, 0.014, 0.008), (0.448, 0.022, 0.032), (0.495, 0.036, 0.047), (0.555, 0.046, 0.057), (0.6, 0.048, 0.057), (0.626, 0.04, 0.03)], line=False, views=FP, proud=0.004)
    plate(p, "scorch-core", "board", "core", (0, 5.5, 5.5), 0.032, 0.002, [(0.5, 0.036, 0.012), (0.55, 0.046, 0.03), (0.59, 0.05, 0.034), (0.61, 0.046, 0.016)], line=False, views=FP, proud=0.006)
    pen(p, "seam-far", "board", "g", (0, 5.8, 5.8), (0.3, 0.03, -0.13), (0.5, 0.031, -0.163), (0.72, 0.03, -0.172))
    pen(p, "seam-low", "board", "g", (0, 5.8, 5.8), (1.16, 0.03, -0.15), (1.172, 0.031, -0.02), (1.16, 0.03, 0.1))
    grounds(s, [(-0.2, 0.0), (-0.05, 0.005), (0.1, 0.0), (0.16, -0.014), (0.0, -0.03), (-0.17, -0.02)],
            [(-0.3, 0.0), (0.0, 0.006), (0.31, 0.0), (0.37, -0.014), (0.05, -0.03), (-0.27, -0.02)],
            [(0.06, 0.2), (0.065, 0.0), (0.06, -0.25), (-0.05, -0.26), (-0.2, -0.255), (-0.1, -0.29), (0.07, -0.3), (0.12, -0.27), (0.125, -0.05), (0.11, 0.15)])


def s100(p):
    s = p.s
    scissor(p, 0.015, lean=0.003, foot=1.138)
    caps(p, 0.017, 0.036, 0.046, foot=1.138, role="texture")
    pipe(p, "rail", "board", "zinc2", (1.5, 0.8, 0.8), 0.014, (0.84, -0.016, 0.0), (1.18, -0.016, 0.001), role="texture")
    tray = [(0.01, 0.0, 0.01), (0.05, 0.002, 0.055), (0.14, -0.002, 0.105), (0.3, 0.002, 0.152), (0.52, 0.0, 0.185), (0.8, -0.002, 0.188), (1.16, 0.0, 0.189), (1.195, 0.0, 0.16)]
    plate(p, "tray", "board", "zinc", (4, 3, 3), 0.004, 0.008, tray, 4)
    plate(p, "tray-shade", "board", "zinc2", 0, -0.007, 0.005, [(0.7, -0.1, 0.02), (0.9, -0.09, 0.07), (1.12, -0.1, 0.05)], line=False, views=())
    rest = [(1.19, 0.0, 0.095), (1.3, 0.002, 0.102), (1.43, -0.001, 0.1), (1.468, 0.0, 0.08)]
    plate(p, "rest", "board", "zinc", (4.2, 3.4, 3.4), 0.014, 0.008, rest, 5)
    plate(p, "rest-shade", "board", "zinc2", (0, 3.5, 3.5), 0.02, 0.003, [(1.34, 0.06, 0.01), (1.4, 0.04, 0.045), (1.45, 0.03, 0.05)], line=False, views=FP, proud=0.006, flip=True)
    cover = [(-0.003, 0.0, 0.012), (0.04, 0.002, 0.06), (0.13, -0.003, 0.108), (0.3, 0.002, 0.156), (0.52, 0.003, 0.19), (0.8, -0.003, 0.194), (1.17, 0.0, 0.195), (1.204, 0.0, 0.164)]
    under(p, "cover-paper", "board", (0, 4.9, 4.9), 0.023, 0.013, cover, 3)
    plate(p, "cover", "board", "cover", (5, 5, 5), 0.023, 0.013, cover, 3)
    plate(p, "cover-touch", "board", "cover2", (0, 5.2, 5.2), 0.034, 0.004, [(0.86, 0.15, 0.01), (0.98, 0.118, 0.052), (1.09, 0.08, 0.096), (1.16, 0.06, 0.112), (1.188, 0.05, 0.09)], line=False, views=FP, proud=0.008, flip=True)
    plate(p, "scorch", "board", "scorch", (0, 5.4, 5.4), 0.035, 0.003, [(0.416, 0.014, 0.01), (0.46, 0.026, 0.04), (0.54, 0.044, 0.058), (0.6, 0.048, 0.058), (0.63, 0.04, 0.03)], line=False, views=FP, proud=0.008)
    plate(p, "scorch-core", "board", "core", (0, 5.5, 5.5), 0.036, 0.003, [(0.53, 0.042, 0.015), (0.575, 0.05, 0.032), (0.61, 0.046, 0.016)], line=False, views=FP, proud=0.012)
    pen(p, "seam", "board", "g", (0, 5.8, 5.8), (0.32, 0.035, -0.13), (0.52, 0.036, -0.162), (0.74, 0.035, -0.17), r=.002)
    pen(p, "rest-rod", "board", "gz", (4.3, 3.6, 3.6), (1.16, 0.024, 0.066), (1.3, 0.025, 0.068), (1.44, 0.024, 0.066), r=.003)
    grounds(s, [(-0.22, 0.0), (-0.05, 0.009), (0.12, 0.0), (0.2, -0.024), (0.0, -0.05), (-0.18, -0.035)],
            [(-0.32, 0.0), (0.0, 0.01), (0.33, 0.0), (0.41, -0.024), (0.05, -0.05), (-0.28, -0.035)],
            [(0.07, 0.18), (0.075, -0.26), (-0.15, -0.27), (-0.05, -0.33), (0.1, -0.33), (0.15, -0.1), (0.13, 0.12)])


def s200(p):
    s = p.s
    scissor(p, 0.018, tops=False, role="texture", lean=0.004, foot=1.134, reach=0.222)
    caps(p, 0.019, 0.04, 0.06, foot=1.134, white=False)
    tray = [(0.015, 0.0, 0.012), (0.1, 0.003, 0.085), (0.3, -0.003, 0.15), (0.6, 0.003, 0.186), (1.15, 0.0, 0.188), (1.195, 0.0, 0.155)]
    plate(p, "tray", "board", "zinc", (4, 3, 3), 0.002, 0.008, tray, 4, line=False)
    rest = [(1.19, 0.0, 0.096), (1.32, 0.003, 0.104), (1.466, 0.0, 0.086)]
    plate(p, "rest", "board", "zinc", (4.2, 3.4, 3.4), 0.012, 0.01, rest, 4)
    plate(p, "rest-shade", "board", "zinc2", (0, 3.5, 3.5), 0.02, 0.004, [(1.3, 0.05, 0.012), (1.38, 0.035, 0.05), (1.45, 0.03, 0.04)], line=False, views=FP, proud=0.012, flip=True)
    cover = [(-0.004, 0.0, 0.014), (0.07, 0.003, 0.085), (0.26, -0.004, 0.148), (0.56, 0.004, 0.192), (1.16, 0.0, 0.195), (1.204, 0.0, 0.16)]
    under(p, "cover-paper", "board", (0, 4.9, 4.9), 0.024, 0.014, cover, 3)
    plate(p, "cover", "board", "cover", (5, 5, 5), 0.024, 0.014, cover, 3)
    plate(p, "cover-touch", "board", "cover2", (0, 5.2, 5.2), 0.036, 0.006, [(0.72, 0.15, 0.012), (0.86, 0.14, 0.036), (1.0, 0.13, 0.044), (1.12, 0.125, 0.05), (1.18, 0.12, 0.03)], line=False, views=FP, proud=0.016, flip=True)
    plate(p, "scorch", "board", "scorch", (0, 5.4, 5.4), 0.038, 0.005, [(0.41, 0.016, 0.014), (0.5, 0.036, 0.055), (0.6, 0.048, 0.062), (0.635, 0.04, 0.03)], line=False, views=FP, proud=0.016)
    grounds(s, [(-0.25, 0.0), (-0.05, 0.016), (0.14, 0.0), (0.26, -0.05), (0.0, -0.1), (-0.2, -0.07)],
            [(-0.34, 0.0), (0.0, 0.018), (0.35, 0.0), (0.47, -0.05), (0.06, -0.1), (-0.3, -0.07)],
            [(0.09, 0.15), (0.1, -0.27), (-0.12, -0.28), (0.0, -0.39), (0.16, -0.38), (0.21, -0.1), (0.17, 0.1)])


def s500(p):
    s = p.s
    for bone, w, rows, z in (("leg-inner", 0.15, [(0.0, 0.0, 0.14), (0.5, 0.004, 0.152), (1.12, 0.0, 0.15)], (2, 1, 1)), ("leg-outer", 0.175, [(-0.4, 0.0, 0.165), (0.2, -0.004, 0.178), (0.72, 0.0, 0.175)], (2.1, 1.1, 1.1))):
        plate(p, bone.replace("leg-", "") + "-frame", bone, "tube", z, 0.0, 0.016, rows, 6, line=False)
    pipe(p, "inner-foot", "leg-inner", "tube", (3, 1.3, 1.3), 0.02, (1.132, 0.0, -0.21), (1.135, 0.0, 0.0), (1.132, 0.0, 0.14), role="texture")
    pipe(p, "outer-foot", "leg-outer", "tube", (3, 1.3, 1.3), 0.02, (0.732, 0.0, -0.21), (0.729, 0.0, 0.0), (0.732, 0.0, 0.21), role="texture")
    pipe(p, "inner-cap-l", "leg-inner", "black", (3.3, 1.6, 1.6), 0.02, (1.132, 0.0, 0.13), (1.132, 0.0, 0.23), role="texture", tips=False)
    rest = [(1.18, 0.0, 0.098), (1.33, 0.004, 0.108), (1.466, 0.0, 0.09)]
    plate(p, "rest", "board", "zinc", (4.2, 3.4, 3.4), 0.012, 0.012, rest, 4, line=False)
    cover = [(-0.004, 0.0, 0.016), (0.1, 0.005, 0.1), (0.4, -0.006, 0.175), (0.8, 0.005, 0.196), (1.204, 0.0, 0.19)]
    under(p, "cover-paper", "board", (0, 4.9, 4.9), 0.016, 0.02, cover, 3)
    plate(p, "cover", "board", "cover", (5, 5, 5), 0.016, 0.02, cover, 3)
    plate(p, "cover-drop", "board", "cover2", (0, 5.2, 5.2), 0.034, 0.008, [(0.84, 0.12, 0.02), (0.98, 0.09, 0.07), (1.1, 0.07, 0.085), (1.17, 0.07, 0.05)], line=False, views=FP, proud=0.03, flip=True)
    plate(p, "scorch", "board", "scorch", (0, 5.4, 5.4), 0.034, 0.008, [(0.42, 0.02, 0.03), (0.52, 0.04, 0.075), (0.62, 0.045, 0.04)], line=False, views=FP, proud=0.03)
    grounds(s, [(-0.3, 0.0), (-0.05, 0.03), (0.18, 0.0), (0.36, -0.1), (0.0, -0.2), (-0.22, -0.13)],
            [(-0.38, 0.0), (0.0, 0.04), (0.39, 0.0), (0.56, -0.1), (0.08, -0.2), (-0.32, -0.13)],
            [(0.12, 0.1), (0.14, -0.3), (-0.08, -0.31), (0.06, -0.5), (0.3, -0.46), (0.33, -0.1)])


SHEETS = [
    (50, s50,
     [("The folded pack form by form: the cover as one pale ochre wash with the nose up, a full ochre wedge along the shadow edge, a cool pool at the square end, yellowing under the nose, the scorch of the soleplate with its sepia core, the zinc tray behind it, the iron rest with two rods, four white tubes with top bars and feet as brush lines, three white caps and the black one, rivets, rail, lever with its black grip and two pencil strokes for the seam.", "Das zusammengeklappte Paket Form für Form: der Bezug als eine helle Ockerlavierung mit der Spitze nach oben, ein voller Ockerkeil entlang der Schattenkante, eine kühle Pfütze am geraden Ende, Vergilbung unter der Spitze, der Brandfleck der Bügelsohle mit seinem Sepiakern, die Zinkwanne dahinter, die Ablage mit zwei Stäben, vier weisse Rohre mit Kopfstangen und Füssen als Pinsellinien, drei weisse Kappen und die schwarze, Nieten, Rastschiene, Hebel mit schwarzem Griff und zwei Bleistiftstriche für den Saum."),
      ("True sizes: tubes 22 mm, caps 26 mm, cover 22 mm thick.", "Wahre Masse: Rohre 22 mm, Kappen 26 mm, Bezug 22 mm dick."),
      ("Tray and mesh are one plate; the rail is one dark stroke without its notches; the right tubes are left out of the side view, which the left ones cover.", "Wanne und Streckmetall sind eine Platte; die Rastschiene ist ein dunkler Strich ohne Kerben; die rechten Rohre fehlen in der Seitenansicht, die die linken verdecken."),
      ("Cover clips, drawstring, the holes of the expanded metal.", "Bezugsklammern, Kordelzug, die Maschen des Streckmetalls.")],
     [("Every form a soft body on its bone, so the scissor opens in all views: cover pillow with the ochre wedge, the cool pool and the scorch as thin lenses 4 to 6 mm proud, zinc tray with a neutral lens on its underside, rest, tubes, feet, caps, rivets, rail, lever and grip.", "Jede Form ein weicher Körper an ihrem Knochen, damit die Schere in allen Ansichten aufgeht: Bezugskissen mit dem Ockerkeil, der kühlen Pfütze und dem Brandfleck als dünne Linsen, 4 bis 6 mm vorstehend, Zinkwanne mit einer neutralen Linse an der Unterseite, Ablage, Rohre, Füsse, Kappen, Nieten, Rastschiene, Hebel und Griff."),
      ("Tubes 22 mm, cover 22 mm, touches 4 to 6 mm proud.", "Rohre 22 mm, Bezug 22 mm, Tupfer 4 bis 6 mm vorstehend."),
      ("The tray is a solid plate without its rolled rim.", "Die Wanne ist eine volle Platte ohne Bördelrand."),
      ("Ground wash.", "Bodenlavierung.")]),
    (100, s100,
     [("Small forms merged: cover with one ochre pool at the lower shadow corner, scorch with core, tray, rest with one rod stroke, the scissor as six brush lines with two feet, caps without a line, the black cap, one seam stroke.", "Kleine Formen vereint: Bezug mit einer Ockerpfütze an der unteren Schattenecke, Brandfleck mit Kern, Wanne, Ablage mit einem Stabstrich, die Schere als sechs Pinsellinien mit zwei Füssen, Kappen ohne Linie, die schwarze Kappe, ein Saumstrich."),
      ("Tubes painted 30 mm wide (0.3 mm on paper) instead of 22 mm, caps 34 mm.", "Rohre 30 mm breit gemalt (0,3 mm auf dem Papier) statt 22 mm, Kappen 34 mm."),
      ("Lever and grip merge into the rail stroke.", "Hebel und Griff gehen im Strich der Rastschiene auf."),
      ("Rivets, yellowing under the nose, cool pool, crease.", "Nieten, Vergilbung unter der Spitze, kühle Pfütze, Falte.")],
     [("Cover pillow with a pool lens 8 mm proud, scorch and core as lenses, tray with underside lens, rest, six tubes, two feet, four caps.", "Bezugskissen mit einer 8 mm vorstehenden Pfützenlinse, Brandfleck und Kern als Linsen, Wanne mit Linse an der Unterseite, Ablage, sechs Rohre, zwei Füsse, vier Kappen."),
      ("Tubes 30 mm, cover 26 mm.", "Rohre 30 mm, Bezug 26 mm."),
      ("The rail is one capsule.", "Die Rastschiene ist eine Kapsel."),
      ("Ground wash.", "Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: the cover with a loose ochre band along the shadow edge and the scorch as one neutral touch, tray and legs without a line, the rest, two feet and the black cap as a dot.", "Eine Lavierung je Masse: der Bezug mit einem lockeren Ockerband entlang der Schattenkante und dem Brandfleck als einem neutralen Tupfer, Wanne und Beine ohne Linie, die Ablage, zwei Füsse und die schwarze Kappe als Punkt."),
      ("Tubes painted 36 mm, black cap 60 mm long, cover 28 mm thick.", "Rohre 36 mm gemalt, schwarze Kappe 60 mm lang, Bezug 28 mm dick."),
      ("Top bars merge into the tubes, white caps into the feet.", "Kopfstangen gehen in den Rohren auf, weisse Kappen in den Füssen."),
      ("Rail, lever, rods, scorch core, pencil.", "Rastschiene, Hebel, Stäbe, Kern des Brandflecks, Bleistift.")],
     [("Cover pillow with an ochre band 16 mm proud and the scorch lens, tray, rest with a neutral lens, four tubes, two feet, the black cap.", "Bezugskissen mit einem 16 mm vorstehenden Ockerband und der Brandflecklinse, Wanne, Ablage mit neutraler Linse, vier Rohre, zwei Füsse, die schwarze Kappe."),
      ("Tubes 36 mm, cover 28 mm.", "Rohre 36 mm, Bezug 28 mm."),
      ("The feet stand 6 mm higher so the fatter tubes do not sink into the ground.", "Die Füsse stehen 6 mm höher, damit die dickeren Rohre nicht im Boden versinken."),
      ("Ground wash.", "Bodenlavierung.")]),
    (500, s500,
     [("The sign of the board: the tapered cover as the one shape in pencil with an ochre drop low on the shadow side and the scorch as a neutral dot, the rest, the two feet and the dark cap as line-less touches.", "Das Zeichen des Bretts: der spitz zulaufende Bezug als einzige Form in Bleistift mit einem Ockertropfen unten auf der Schattenseite und dem Brandfleck als neutralem Punkt, Ablage, beide Füsse und die dunkle Kappe als Tupfer ohne Linie."),
      ("Pack 40 mm thick, feet 40 mm, scorch 220 by 150 mm.", "Paket 40 mm dick, Füsse 40 mm, Brandfleck 220 auf 150 mm."),
      ("Tray and cover are one body; each leg frame is one plate behind it.", "Wanne und Bezug sind ein Körper; jeder Beinrahmen ist eine Platte dahinter."),
      ("Tubes as lines, white caps, rail, pencil details.", "Rohre als Linien, weisse Kappen, Rastschiene, Bleistiftdetails.")],
     [("Cover pillow with the drop and the scorch as lenses 30 mm proud, the rest, two frame plates on their bones, two feet and the dark cap.", "Bezugskissen mit Tropfen und Brandfleck als 30 mm vorstehende Linsen, die Ablage, zwei Rahmenplatten an ihren Knochen, zwei Füsse und die dunkle Kappe."),
      ("Pack 40 mm, frame plates 32 mm.", "Paket 40 mm, Rahmenplatten 32 mm."),
      ("The dark cap covers the left third of the rear foot.", "Die dunkle Kappe deckt das linke Drittel des hinteren Fusses."),
      ("Ground wash.", "Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
