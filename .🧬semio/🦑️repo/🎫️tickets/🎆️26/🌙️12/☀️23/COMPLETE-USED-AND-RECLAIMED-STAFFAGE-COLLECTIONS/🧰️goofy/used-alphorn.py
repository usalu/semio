"""📯 Goofy used alphorn: every number placed by hand (tubes in the frame of their bone: along towards the bell, radius; bearers, bend, foot and curl in rest-pose metres: ahead, up, left).

Usage: python3 used-alphorn.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-alphorn.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import LIMB, quaternion
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-alphorn"
SPRUCE, RATTAN, BRASS, MAPLE, TAPE, PAINT, RAW = "spruce-oiled", "rattan-binding", "brass-tarnished", "maple-turned", "linen-tape", "paint-worn", "softwood-raw"


LAID = (0.0165, 0.0375)


def rise(bone, a, r):
    """🌱 How far a fattened section of the hand tube or the mouthpiece sits above its axis, so that it fattens upwards only: the laid-down horn rests on its mouth ferrule with the axis `LAID[0]` over the grass at the ferrule and `LAID[1]` higher per metre towards the bell, and no section may reach under that."""
    return max(0.0, r - LAID[0] - LAID[1] * a) if bone in ("hand", "mouthpiece") else 0.0


def turned(k, id, bone, sw, mat, rows, aside=0.0):
    """🏺 A turned part about the axis of its bone, or `aside` of it to the left: rows of (along, radius)."""
    k.own(id, bone, sw, mat, [(a, rise(bone, a, r), r, r) for a, r in rows], w=aside)


def funnel(k, id, bone, sw, mat, outer, inner, drawn=None):
    """🌺 A hollow turned part about the axis of its bone: outer and inner skin as rows of (along, radius); the drawing is the outer skin, or the disc `drawn` where the eye looks into it."""
    up = max(rise(bone, a, r) for a, r in outer)
    k.solid(id, "revolve", bone, sw, mat, "body", {"profile": [[a, r] for a, r in outer + inner[::-1] + outer[:1]], "axis": [1, 0, 0], "origin": [0, 0, 0], **({"transform": {"translation": [0.0, n(up), 0.0]}} if up else {})})
    rows = drawn or outer
    sections = [{"at": [n(a), n(up), 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for a, r in rows]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (rows[-1][0] if drawn else (rows[0][0] + rows[-1][0]) / 2, up, 0.0)), None, solid=False)


def lip(k, along, radius, fat, steps):
    """🍩 The fat rim of the bell: a closed ring about the axis of the cup."""
    sections = []
    for i in range(steps + 1):
        a = 2 * math.pi * i / steps
        out = (0.0, math.cos(a), math.sin(a))
        sections.append({"at": [n(along), n(radius * out[1]), n(radius * out[2])], "rx": n(fat), "ry": n(fat), "rotation": quaternion([out, (1.0, 0.0, 0.0), (0.0, out[2], -out[1])])})
    k._both("bell-lip", "bell-cup", "cream", SPRUCE, "body", sections, k.world("bell-cup", (along + 0.01, 0.0, 0.0)), None)


def crook(k, id, sw, mat, points):
    """🪝 A hose of the bend lying in the plan: rows of (ahead, left, radius) at the height of the tube."""
    sections = []
    for i, (x, z, r) in enumerate(points):
        (x0, z0, _), (x1, z1, _) = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        long = math.hypot(x1 - x0, z1 - z0)
        sections.append({"at": k.point("bell", (x, 0.1, z)), "rx": n(r), "ry": n(r), "rotation": k.rotation("bell", (0.0, 1.0, 0.0), ((z0 - z1) / long, 0.0, (x1 - x0) / long))})
    middle = points[len(points) // 2]
    k._both(id, "bell", sw, mat, "body", sections, (middle[0], 0.1, middle[1]), None)


def character(k):
    k.pen = 0.06
    for tag, x in (("a", -0.36), ("b", 0.06)):
        k.box("bearer-" + tag, "bearer-" + tag, "sunflower", RAW, x, 0.026, 0.19, 0.025, 0.026, 0.200)
    k.box("cheek-a-near", "bearer-a", "sunflower", RAW, -0.36, 0.062, 0.012, 0.025, 0.028, 0.022)
    k.box("cheek-a-middle", "bearer-a", "sunflower", RAW, -0.36, 0.062, 0.180, 0.025, 0.028, 0.050)
    k.box("cheek-a-far", "bearer-a", "sunflower", RAW, -0.36, 0.062, 0.378, 0.025, 0.028, 0.012)
    k.box("cheek-b-near", "bearer-b", "sunflower", RAW, 0.06, 0.062, 0.008, 0.025, 0.028, 0.018)
    k.box("cheek-b-middle", "bearer-b", "sunflower", RAW, 0.06, 0.062, 0.182, 0.025, 0.028, 0.042)
    k.box("cheek-b-far", "bearer-b", "sunflower", RAW, 0.06, 0.062, 0.379, 0.025, 0.028, 0.011)
    k.bar("pencil-a", "bearer-a", "ink", RAW, (-0.372, 0.089, 0.165), (-0.348, 0.089, 0.195), 0.004)
    k.bar("pencil-b", "bearer-b", "ink", RAW, (0.048, 0.089, 0.200), (0.072, 0.089, 0.172), 0.004)
    turned(k, "hand-wood", "hand", "cream", SPRUCE, [(0.020, 0.0150), (0.400, 0.0180), (0.440, 0.0180), (0.470, 0.0160), (0.500, 0.0180), (0.540, 0.0185), (1.140, 0.0210)])
    for tag, a, b, r in (("1", 0.030, 0.165, 0.0215), ("2", 0.155, 0.295, 0.0225), ("3", 0.285, 0.420, 0.0235), ("4", 0.520, 0.675, 0.0240), ("5", 0.665, 0.825, 0.0250), ("6", 0.815, 0.970, 0.0260), ("7", 0.960, 1.115, 0.0265)):
        turned(k, "hand-rattan-" + tag, "hand", "shade", RATTAN, [(a, r * 0.80), (a + 0.012, r * 0.96), ((a + b) / 2, r * 1.04), (b - 0.012, r * 0.96), (b, r * 0.80)])
    turned(k, "hand-ferrule-mouth", "hand", "sunflower", BRASS, [(-0.002, 0.0190), (0.004, 0.0230), (0.034, 0.0235), (0.040, 0.0200)])
    turned(k, "hand-tenon", "hand", "sunflower", BRASS, [(1.170, 0.0180), (1.222, 0.0180), (1.230, 0.0150)])
    turned(k, "hand-ferrule-end", "hand", "sunflower", BRASS, [(1.105, 0.0240), (1.112, 0.0280), (1.174, 0.0285), (1.180, 0.0250)])
    k.bend("rattan-curl", "hand", "shade", RATTAN, [(-0.206, 0.116, 0.338, 0.008), (-0.194, 0.124, 0.336, 0.009), (-0.188, 0.137, 0.334, 0.009), (-0.191, 0.151, 0.332, 0.009), (-0.202, 0.161, 0.330, 0.009), (-0.216, 0.164, 0.328, 0.008), (-0.229, 0.159, 0.326, 0.008), (-0.236, 0.147, 0.324, 0.007)], sagittal=False)
    funnel(k, "mouthpiece", "mouthpiece", "cherry", MAPLE, [(-0.055, 0.0210), (-0.050, 0.0245), (-0.036, 0.0245), (-0.026, 0.0165), (-0.014, 0.0115), (0.006, 0.0115)], [(-0.055, 0.0170), (-0.042, 0.0150), (-0.032, 0.0040), (0.006, 0.0040)])
    turned(k, "middle-wood", "middle", "cream", SPRUCE, [(0.050, 0.0250), (1.160, 0.0330)])
    for tag, a, b, r in (("1", 0.050, 0.195, 0.0310), ("2", 0.185, 0.335, 0.0325), ("3", 0.325, 0.475, 0.0335), ("4", 0.465, 0.610, 0.0345), ("5", 0.660, 0.825, 0.0360), ("6", 0.815, 0.985, 0.0370), ("7", 0.975, 1.145, 0.0380)):
        turned(k, "middle-rattan-" + tag, "middle", "shade", RATTAN, [(a, r * 0.84), (a + 0.013, r * 0.97), ((a + b) / 2, r * 1.04), (b - 0.013, r * 0.97), (b, r * 0.84)])
    turned(k, "middle-tape", "middle", "sky", TAPE, [(0.590, 0.0350), (0.596, 0.0400), (0.630, 0.0385), (0.674, 0.0410), (0.682, 0.0360)])
    funnel(k, "middle-ferrule-socket", "middle", "sunflower", BRASS, [(0.000, 0.0310), (0.005, 0.0350), (0.054, 0.0355), (0.060, 0.0320)], [(0.000, 0.0210), (0.060, 0.0210)])
    turned(k, "middle-tenon", "middle", "sunflower", BRASS, [(1.190, 0.0280), (1.242, 0.0280), (1.250, 0.0240)])
    turned(k, "middle-ferrule-end", "middle", "sunflower", BRASS, [(1.130, 0.0360), (1.137, 0.0410), (1.194, 0.0415), (1.200, 0.0370)])
    turned(k, "bell-wood", "bell", "cream", SPRUCE, [(0.070, 0.0350), (0.640, 0.0440)])
    for tag, a, b, r in (("1", 0.060, 0.205, 0.0405), ("2", 0.195, 0.345, 0.0430), ("3", 0.335, 0.490, 0.0455), ("4", 0.480, 0.640, 0.0480)):
        turned(k, "bell-rattan-" + tag, "bell", "shade", RATTAN, [(a, r * 0.86), (a + 0.014, r * 0.97), ((a + b) / 2, r * 1.03), (b - 0.014, r * 0.97), (b, r * 0.86)])
    funnel(k, "bell-ferrule-socket", "bell", "sunflower", BRASS, [(0.000, 0.0400), (0.006, 0.0450), (0.066, 0.0460), (0.073, 0.0410)], [(0.000, 0.0310), (0.073, 0.0310)])
    k.bead("ferrule-tarnish", "bell", "shade", BRASS, (-0.412, 0.127, 0.053), (0.017, 0.016, 0.016))
    crook(k, "bend-rattan-1", "shade", RATTAN, [(0.180, 0.0800, 0.0430), (0.196, 0.0800, 0.0485), (0.238, 0.0754, 0.0505), (0.279, 0.0650, 0.0490), (0.294, 0.0600, 0.0440)])
    crook(k, "bend-rattan-2", "shade", RATTAN, [(0.283, 0.0640, 0.0440), (0.297, 0.0585, 0.0495), (0.336, 0.0398, 0.0515), (0.370, 0.0165, 0.0495), (0.383, 0.0065, 0.0440)])
    crook(k, "bend-rattan-3", "shade", RATTAN, [(0.373, 0.0145, 0.0440), (0.385, 0.0045, 0.0495), (0.416, -0.0272, 0.0510), (0.438, -0.0570, 0.0490), (0.446, -0.0700, 0.0450)])
    k.egg("foot", "foot", "cherry", MAPLE, "z", [(0.118, 0.160, 0.050, 0.025), (0.146, 0.158, 0.050, 0.028), (0.164, 0.153, 0.046, 0.028), (0.184, 0.137, 0.029, 0.026), (0.201, 0.122, 0.012, 0.020), (0.207, 0.118, 0.006, 0.012)], exponent=5, cz=0.1)
    funnel(k, "bell-neck", "bell-cup", "cream", SPRUCE, [(0.000, 0.0450), (0.040, 0.0430), (0.085, 0.0455), (0.135, 0.0545)], [(0.000, 0.0350), (0.040, 0.0340), (0.085, 0.0365), (0.135, 0.0455)])
    turned(k, "bell-ring", "bell-cup", "cherry", MAPLE, [(-0.014, 0.0480), (-0.006, 0.0590), (0.010, 0.0595), (0.019, 0.0480)])
    funnel(k, "paint-throat", "bell-cup", "grass", PAINT, [(0.062, 0.0470), (0.068, 0.0490), (0.096, 0.0520), (0.102, 0.0515)], [(0.062, 0.0420), (0.102, 0.0455)])
    funnel(k, "paint-flare", "bell-cup", "grass", PAINT, [(0.130, 0.0565), (0.136, 0.0595), (0.166, 0.0680), (0.173, 0.0690)], [(0.130, 0.0500), (0.173, 0.0620)])
    funnel(k, "bell-flare", "bell-cup", "cream", SPRUCE, [(0.166, 0.0630), (0.190, 0.0720), (0.214, 0.0830), (0.236, 0.0930)], [(0.166, 0.0540), (0.190, 0.0630), (0.214, 0.0740), (0.236, 0.0840)])
    funnel(k, "bell-mouth", "bell-cup", "shade", SPRUCE, [(0.060, 0.0344), (0.085, 0.0364), (0.130, 0.0439), (0.175, 0.0569), (0.212, 0.0729), (0.236, 0.0839)], [(0.060, 0.0324), (0.085, 0.0344), (0.130, 0.0414), (0.175, 0.0544), (0.212, 0.0704), (0.236, 0.0819)], drawn=[(0.234, 0.0830), (0.240, 0.0830)])
    k.solid("bell-throat", "revolve", "bell-cup", "ink", SPRUCE, "body", {"profile": [[0.084, 0.0], [0.100, 0.0], [0.100, 0.0365], [0.084, 0.0340]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    k._both("bell-throat", "bell-cup", "ink", SPRUCE, "body", [{"at": [a, 0.0, 0.0], "rx": 0.034, "ry": 0.034, "rotation": LIMB} for a in (0.238, 0.242)], k.world("bell-cup", (0.243, 0.0, 0.0)), None, solid=False)
    lip(k, 0.240, 0.088, 0.012, 24)
    return (
        text("The character: three cocoa sausage strings lie side by side on two yellow battens, each binding turn a fat link, with yellow brass cuffs, a sky tape bandage and a cherry knob to blow into; the fattest string bends round a corner and yawns with a cream trumpet, green bands round its neck and a cocoa gullet.", "Die Figur: drei kakaobraune Wurstketten liegen nebeneinander auf zwei gelben Hölzern, jede Wicklung ein dickes Glied, mit gelben Messingmanschetten, einem himmelblauen Tapeverband und einem kirschroten Knauf zum Hineinblasen; die dickste Kette biegt um die Ecke und gähnt mit einem cremeweißen Trichter, grünen Bändern um den Hals und kakaobraunem Schlund."),
        text("Hand tube 43 to 55 mm instead of 36 to 47 mm, middle tube 62 to 79 mm instead of 51 to 67 mm, brass cuffs 10 mm proud, mouthpiece knob 49 mm instead of 32 mm, turned ring 119 mm instead of 104 mm, waist of the bell drawn in to 86 mm so that the flare opens wider, rim a 24 mm roll, foot 56 mm wide instead of 36 mm; bell rim 200 mm, all lengths and the outer box are the true ones. Pen 0.06 (0.15 mm contour).", "Handrohr 43 bis 55 mm statt 36 bis 47 mm, Mittelrohr 62 bis 79 mm statt 51 bis 67 mm, Messingmanschetten 10 mm vorstehend, Mundstückknauf 49 mm statt 32 mm, gedrehter Ring 119 mm statt 104 mm, Bechertaille auf 86 mm eingezogen, damit sich der Trichter weiter öffnet, Rand als 24-mm-Wulst, Fuß 56 mm breit statt 36 mm; Becherrand 200 mm, alle Längen und die Hüllmaße sind die wahren. Stift 0,06 (0,15 mm Kontur)."),
        text("The rattan is 21 sausage links instead of hundreds of turns. Bell, sockets and mouthpiece cup are hollow. Traces of use: the bare cream grip worn thin between two links with a loose curl of rattan springing up, the crumpled sky tape, the green flower band rubbed through to the wood in its middle, a cocoa tarnish spot on the brass, the rounded heel of the foot, a pencil stroke on each batten. Each batten is a base with three cheeks; hand and middle tube share one notch.", "Das Rattan besteht aus 21 Wurstgliedern statt Hunderten Windungen. Becher, Muffen und Mundstückkessel sind hohl. Gebrauchsspuren: der blanke cremeweiße, dünn gegriffene Griff zwischen zwei Gliedern mit einer hochspringenden losen Rattanlocke, das knittrige himmelblaue Tape, das in der Mitte bis aufs Holz durchgeriebene grüne Blumenband, ein kakaobrauner Anlauffleck auf dem Messing, die runde Ferse des Fußes, ein Bleistiftstrich auf jedem Holz. Jedes Lagerholz ist ein Sockel mit drei Backen; Hand- und Mittelrohr teilen sich eine Kerbe."),
        text("Third notch of the battens, glue seams, single rattan turns, saw marks, the bores beyond the sockets.", "Dritte Kerbe der Hölzer, Leimfugen, einzelne Rattanwindungen, Sägespuren, die Bohrungen hinter den Muffen."),
    )


def toy(k):
    k.pen = 0.045
    k.box("bearer-a", "bearer-a", "sunflower", RAW, -0.36, 0.025, 0.19, 0.029, 0.025, 0.200)
    k.box("bearer-b", "bearer-b", "sunflower", RAW, 0.06, 0.025, 0.19, 0.029, 0.025, 0.200)
    k.box("cheek-a-near", "bearer-a", "sunflower", RAW, -0.36, 0.061, 0.011, 0.029, 0.029, 0.021)
    k.box("cheek-a-middle", "bearer-a", "sunflower", RAW, -0.36, 0.061, 0.178, 0.029, 0.029, 0.046)
    k.box("cheek-b-near", "bearer-b", "sunflower", RAW, 0.06, 0.061, 0.007, 0.029, 0.029, 0.017)
    k.box("cheek-b-middle", "bearer-b", "sunflower", RAW, 0.06, 0.061, 0.180, 0.029, 0.029, 0.040)
    turned(k, "hand-wood", "hand", "cream", SPRUCE, [(0.020, 0.0190), (0.420, 0.0200), (0.465, 0.0185), (0.520, 0.0205), (1.125, 0.0230)])
    for tag, a, b, r in (("1", 0.000, 0.215, 0.0235), ("2", 0.205, 0.410, 0.0250), ("3", 0.530, 0.830, 0.0260), ("4", 0.820, 1.110, 0.0280)):
        turned(k, "hand-rattan-" + tag, "hand", "shade", RATTAN, [(a, r * 0.80), (a + 0.018, r * 0.97), ((a + b) / 2, r * 1.03), (b - 0.018, r * 0.97), (b, r * 0.80)])
    turned(k, "hand-tenon", "hand", "sunflower", BRASS, [(1.170, 0.0205), (1.222, 0.0205), (1.230, 0.0170)])
    turned(k, "hand-ferrule-end", "hand", "sunflower", BRASS, [(1.085, 0.0250), (1.095, 0.0295), (1.174, 0.0300), (1.181, 0.0260)])
    turned(k, "mouthpiece", "mouthpiece", "cherry", MAPLE, [(-0.055, 0.0250), (-0.047, 0.0310), (-0.030, 0.0310), (-0.016, 0.0190), (0.012, 0.0180)])
    turned(k, "middle-wood", "middle", "cream", SPRUCE, [(0.060, 0.0270), (1.145, 0.0340)])
    for tag, a, b, r in (("1", 0.060, 0.330, 0.0335), ("2", 0.320, 0.600, 0.0355), ("3", 0.670, 0.910, 0.0370), ("4", 0.900, 1.140, 0.0380)):
        turned(k, "middle-rattan-" + tag, "middle", "shade", RATTAN, [(a, r * 0.84), (a + 0.020, r * 0.97), ((a + b) / 2, r * 1.03), (b - 0.020, r * 0.97), (b, r * 0.84)])
    turned(k, "middle-tape", "middle", "sky", TAPE, [(0.575, 0.0360), (0.583, 0.0410), (0.630, 0.0395), (0.685, 0.0415), (0.694, 0.0370)])
    funnel(k, "middle-ferrule-socket", "middle", "sunflower", BRASS, [(0.000, 0.0330), (0.007, 0.0375), (0.066, 0.0380), (0.074, 0.0340)], [(0.000, 0.0225), (0.074, 0.0225)])
    turned(k, "middle-tenon", "middle", "sunflower", BRASS, [(1.190, 0.0295), (1.242, 0.0295), (1.250, 0.0250)])
    turned(k, "middle-ferrule-end", "middle", "sunflower", BRASS, [(1.110, 0.0360), (1.119, 0.0405), (1.194, 0.0405), (1.201, 0.0360)])
    turned(k, "bell-wood", "bell", "cream", SPRUCE, [(0.080, 0.0370), (0.640, 0.0450)])
    for tag, a, b, r in (("1", 0.070, 0.270, 0.0425), ("2", 0.260, 0.460, 0.0455), ("3", 0.450, 0.645, 0.0485)):
        turned(k, "bell-rattan-" + tag, "bell", "shade", RATTAN, [(a, r * 0.86), (a + 0.018, r * 0.97), ((a + b) / 2, r * 1.03), (b - 0.018, r * 0.97), (b, r * 0.86)])
    funnel(k, "bell-ferrule-socket", "bell", "sunflower", BRASS, [(0.000, 0.0420), (0.008, 0.0475), (0.074, 0.0485), (0.083, 0.0430)], [(0.000, 0.0325), (0.083, 0.0325)])
    crook(k, "bend-rattan-1", "shade", RATTAN, [(0.180, 0.0800, 0.0440), (0.198, 0.0795, 0.0500), (0.250, 0.0730, 0.0520), (0.303, 0.0560, 0.0505), (0.322, 0.0470, 0.0450)])
    crook(k, "bend-rattan-2", "shade", RATTAN, [(0.311, 0.0525, 0.0450), (0.328, 0.0440, 0.0505), (0.379, 0.0098, 0.0525), (0.425, -0.0390, 0.0510), (0.446, -0.0700, 0.0460)])
    k.egg("foot", "foot", "cherry", MAPLE, "z", [(0.118, 0.160, 0.050, 0.028), (0.150, 0.157, 0.050, 0.032), (0.176, 0.145, 0.037, 0.031), (0.198, 0.124, 0.014, 0.024), (0.207, 0.118, 0.006, 0.014)], exponent=5, cz=0.1)
    funnel(k, "bell-neck", "bell-cup", "cream", SPRUCE, [(0.000, 0.0460), (0.050, 0.0440), (0.110, 0.0500), (0.136, 0.0565)], [(0.000, 0.0340), (0.050, 0.0330), (0.110, 0.0390), (0.136, 0.0455)])
    turned(k, "bell-ring", "bell-cup", "cherry", MAPLE, [(-0.018, 0.0490), (-0.008, 0.0620), (0.012, 0.0625), (0.023, 0.0480)])
    funnel(k, "paint-throat", "bell-cup", "grass", PAINT, [(0.058, 0.0480), (0.064, 0.0500), (0.096, 0.0530), (0.102, 0.0525)], [(0.058, 0.0425), (0.102, 0.0470)])
    funnel(k, "paint-flare", "bell-cup", "grass", PAINT, [(0.130, 0.0585), (0.137, 0.0620), (0.172, 0.0710), (0.179, 0.0725)], [(0.130, 0.0510), (0.179, 0.0650)])
    funnel(k, "bell-flare", "bell-cup", "cream", SPRUCE, [(0.172, 0.0655), (0.198, 0.0765), (0.234, 0.0920)], [(0.172, 0.0545), (0.198, 0.0655), (0.234, 0.0810)])
    funnel(k, "bell-mouth", "bell-cup", "shade", SPRUCE, [(0.050, 0.0329), (0.110, 0.0389), (0.170, 0.0539), (0.210, 0.0709), (0.234, 0.0809)], [(0.050, 0.0300), (0.110, 0.0360), (0.170, 0.0510), (0.210, 0.0680), (0.234, 0.0785)], drawn=[(0.232, 0.0800), (0.238, 0.0800)])
    k.solid("bell-throat", "revolve", "bell-cup", "ink", SPRUCE, "body", {"profile": [[0.084, 0.0], [0.104, 0.0], [0.104, 0.0370], [0.084, 0.0350]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    k._both("bell-throat", "bell-cup", "ink", SPRUCE, "body", [{"at": [a, 0.0, 0.0], "rx": 0.032, "ry": 0.032, "rotation": LIMB} for a in (0.236, 0.240)], k.world("bell-cup", (0.241, 0.0, 0.0)), None, solid=False)
    lip(k, 0.237, 0.086, 0.014, 20)
    return (
        text("The toy: three strings of long cocoa sausages on two yellow battens, held together by yellow cuffs, one bandaged in sky blue, one with a cherry knob; the fattest turns the corner and opens a cream trumpet with green neck bands.", "Das Spielzeug: drei Ketten langer kakaobrauner Würste auf zwei gelben Hölzern, mit gelben Manschetten, eine himmelblau verbunden, eine mit kirschrotem Knauf; die dickste geht um die Ecke und öffnet einen cremeweißen Trichter mit grünen Halsbändern."),
        text("Hand tube 48 to 58 mm, middle tube 69 to 78 mm, bell tube 88 to 100 mm, knob 62 mm, ring 125 mm, rim roll 28 mm, foot 64 mm wide, battens 58 mm instead of 50 mm; bell rim 200 mm, lengths and outer box true. Pen 0.045 (0.11 mm contour).", "Handrohr 48 bis 58 mm, Mittelrohr 69 bis 78 mm, Becherrohr 88 bis 100 mm, Knauf 62 mm, Ring 125 mm, Randwulst 28 mm, Fuß 64 mm breit, Hölzer 58 mm statt 50 mm; Becherrand 200 mm, Längen und Hüllmaße wahr. Stift 0,045 (0,11 mm Kontur)."),
        text("Thirteen sausage links instead of 21, two cheeks per batten, mouthpiece solid. Bell and sockets stay hollow. Traces kept: bare grip, tape, rubbed flower band, rounded heel.", "Dreizehn Wurstglieder statt 21, zwei Backen je Holz, Mundstück voll. Becher und Muffen bleiben hohl. Erhaltene Spuren: blanker Griff, Tape, durchgeriebenes Blumenband, runde Ferse."),
        text("Mouth ferrule, loose rattan curl, tarnish spot, pencil strokes, far cheeks of the battens.", "Mundzwinge, lose Rattanlocke, Anlauffleck, Bleistiftstriche, hintere Backen der Hölzer."),
    )


def pictogram(k):
    k.pen = 0.04
    k.box("bearer-a", "bearer-a", "sunflower", RAW, -0.36, 0.040, 0.19, 0.036, 0.040, 0.200)
    k.box("bearer-b", "bearer-b", "sunflower", RAW, 0.06, 0.040, 0.19, 0.036, 0.040, 0.200)
    turned(k, "hand-wood", "hand", "cream", SPRUCE, [(0.360, 0.0250), (0.460, 0.0245), (0.580, 0.0255)])
    turned(k, "hand-rattan-1", "hand", "shade", RATTAN, [(-0.010, 0.0230), (0.015, 0.0280), (0.200, 0.0300), (0.375, 0.0290), (0.400, 0.0230)])
    turned(k, "hand-rattan-2", "hand", "shade", RATTAN, [(0.540, 0.0230), (0.565, 0.0290), (0.820, 0.0310), (1.080, 0.0310), (1.120, 0.0280)])
    turned(k, "hand-tenon", "hand", "sunflower", BRASS, [(1.170, 0.0245), (1.218, 0.0245), (1.230, 0.0210)])
    turned(k, "hand-ferrule-end", "hand", "sunflower", BRASS, [(1.075, 0.0280), (1.088, 0.0325), (1.172, 0.0325), (1.183, 0.0285)])
    turned(k, "mouthpiece", "mouthpiece", "cherry", MAPLE, [(-0.055, 0.0290), (-0.043, 0.0370), (-0.012, 0.0370), (0.006, 0.0280), (0.022, 0.0240)])
    turned(k, "middle-rattan-1", "middle", "shade", RATTAN, [(0.060, 0.0320), (0.085, 0.0360), (0.320, 0.0375), (0.560, 0.0375), (0.600, 0.0340)])
    turned(k, "middle-rattan-2", "middle", "shade", RATTAN, [(0.660, 0.0340), (0.690, 0.0375), (0.900, 0.0385), (1.090, 0.0380), (1.130, 0.0340)])
    turned(k, "middle-tape", "middle", "sky", TAPE, [(0.560, 0.0370), (0.572, 0.0415), (0.632, 0.0405), (0.694, 0.0415), (0.706, 0.0370)])
    funnel(k, "middle-ferrule-socket", "middle", "sunflower", BRASS, [(0.000, 0.0360), (0.010, 0.0415), (0.086, 0.0415), (0.098, 0.0370)], [(0.000, 0.0265), (0.098, 0.0265)])
    turned(k, "middle-tenon", "middle", "sunflower", BRASS, [(1.190, 0.0315), (1.238, 0.0315), (1.250, 0.0270)])
    turned(k, "middle-ferrule-end", "middle", "sunflower", BRASS, [(1.085, 0.0350), (1.098, 0.0390), (1.192, 0.0390), (1.203, 0.0350)])
    turned(k, "bell-rattan", "bell", "shade", RATTAN, [(0.080, 0.0430), (0.110, 0.0470), (0.330, 0.0500), (0.640, 0.0520)])
    funnel(k, "bell-ferrule-socket", "bell", "sunflower", BRASS, [(0.000, 0.0450), (0.012, 0.0510), (0.092, 0.0520), (0.106, 0.0460)], [(0.000, 0.0340), (0.106, 0.0340)])
    crook(k, "bend-rattan", "shade", RATTAN, [(0.176, 0.0800, 0.0520), (0.238, 0.0754, 0.0530), (0.312, 0.0520, 0.0535), (0.379, 0.0098, 0.0530), (0.425, -0.0390, 0.0520), (0.446, -0.0700, 0.0500)])
    k.egg("foot", "foot", "cherry", MAPLE, "z", [(0.115, 0.158, 0.054, 0.036), (0.155, 0.155, 0.054, 0.040), (0.183, 0.138, 0.032, 0.037), (0.205, 0.120, 0.010, 0.022)], exponent=5, cz=0.1)
    funnel(k, "bell-cup", "bell-cup", "cream", SPRUCE, [(0.000, 0.0490), (0.070, 0.0480), (0.140, 0.0580), (0.200, 0.0800), (0.232, 0.0910)], [(0.000, 0.0340), (0.070, 0.0340), (0.140, 0.0440), (0.200, 0.0660), (0.232, 0.0780)])
    turned(k, "bell-ring", "bell-cup", "cherry", MAPLE, [(-0.030, 0.0560), (-0.014, 0.0790), (0.022, 0.0790), (0.038, 0.0540)])
    funnel(k, "paint-flare", "bell-cup", "grass", PAINT, [(0.088, 0.0545), (0.096, 0.0580), (0.160, 0.0710), (0.169, 0.0730)], [(0.088, 0.0470), (0.169, 0.0640)])
    funnel(k, "bell-mouth", "bell-cup", "shade", SPRUCE, [(0.070, 0.0339), (0.140, 0.0439), (0.200, 0.0659), (0.232, 0.0779)], [(0.070, 0.0010), (0.090, 0.0010), (0.140, 0.0400), (0.200, 0.0620), (0.232, 0.0745)], drawn=[(0.230, 0.0790), (0.236, 0.0790)])
    lip(k, 0.234, 0.083, 0.017, 16)
    return (
        text("The pictogram: three fat cocoa hoses with yellow cuffs on two yellow bars, a sky bandage, a cherry knob, and a cream trumpet yawning round the corner.", "Das Piktogramm: drei dicke kakaobraune Schläuche mit gelben Manschetten auf zwei gelben Balken, ein himmelblauer Verband, ein kirschroter Knauf und ein cremeweißer Trichter, der um die Ecke gähnt."),
        text("Hand tube 56 to 62 mm instead of 36 to 47 mm, middle tube 72 to 77 mm instead of 51 to 67 mm, tape 146 mm long instead of 70 mm, knob 74 mm, ring 158 mm, foot 80 mm wide, battens 72 mm instead of 50 mm; bell rim 200 mm and outer box true. Pen 0.04, the thinnest contour that prints.", "Handrohr 56 bis 62 mm statt 36 bis 47 mm, Mittelrohr 72 bis 77 mm statt 51 bis 67 mm, Tape 146 mm lang statt 70 mm, Knauf 74 mm, Ring 158 mm, Fuß 80 mm breit, Hölzer 72 mm statt 50 mm; Becherrand 200 mm und Hüllmaße wahr. Stift 0,04, die dünnste druckbare Kontur."),
        text("One hose per bound length instead of links, one green band instead of two, plain battens the tubes sink into, the gullet one cocoa funnel. Bell and sockets stay hollow. Traces kept: bare grip, tape.", "Ein Schlauch je gewickeltes Stück statt Gliedern, ein grünes Band statt zwei, glatte Hölzer, in die die Rohre einsinken, der Schlund ein kakaobrauner Trichter. Becher und Muffen bleiben hohl. Erhaltene Spuren: blanker Griff, Tape."),
        text("Sausage links, ink throat, cheeks of the battens, rubbed strip in the flower band.", "Wurstglieder, Tuscheschlund, Backen der Hölzer, durchgeriebener Streifen im Blumenband."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-a", "bearer-a", "sunflower", RAW, -0.36, 0.040, 0.19, 0.050, 0.040, 0.200)
    k.box("bearer-b", "bearer-b", "sunflower", RAW, 0.06, 0.040, 0.19, 0.050, 0.040, 0.200)
    turned(k, "hand-tube-rear", "hand", "shade", RATTAN, [(-0.010, 0.0320), (0.020, 0.0380), (0.390, 0.0380)], 0.012)
    turned(k, "hand-tube-front", "hand", "shade", RATTAN, [(0.540, 0.0380), (1.200, 0.0380), (1.230, 0.0320)], 0.012)
    turned(k, "hand-grip", "hand", "cream", SPRUCE, [(0.370, 0.0360), (0.385, 0.0400), (0.545, 0.0400), (0.560, 0.0360)], 0.010)
    k.own_bead("mouthpiece", "mouthpiece", "cherry", MAPLE, (0.000, 0.0315, 0.002), (0.055, 0.048, 0.048))
    turned(k, "middle-tube-rear", "middle", "shade", RATTAN, [(0.130, 0.0380), (0.550, 0.0385)], -0.014)
    turned(k, "middle-tube-front", "middle", "shade", RATTAN, [(0.715, 0.0385), (1.215, 0.0390), (1.250, 0.0330)], -0.014)
    turned(k, "middle-tape", "middle", "sky", TAPE, [(0.530, 0.0380), (0.545, 0.0420), (0.720, 0.0420), (0.735, 0.0380)], -0.014)
    turned(k, "middle-cuff", "middle", "sunflower", BRASS, [(-0.010, 0.0380), (0.008, 0.0430), (0.140, 0.0430), (0.158, 0.0380)], -0.014)
    crook(k, "bell-tube", "shade", RATTAN, [(-0.295, 0.0800, 0.0475), (0.186, 0.0800, 0.0540), (0.286, 0.0628, 0.0550), (0.379, 0.0098, 0.0550), (0.446, -0.0700, 0.0530)])
    turned(k, "bell-cuff", "bell", "sunflower", BRASS, [(-0.010, 0.0480), (0.010, 0.0550), (0.150, 0.0550), (0.170, 0.0480)])
    k.own_bead("foot", "foot", "cherry", MAPLE, (0.045, 0.0, 0.058), (0.055, 0.045, 0.047))
    funnel(k, "bell-cup", "bell-cup", "cream", SPRUCE, [(0.000, 0.0540), (0.080, 0.0580), (0.160, 0.0780), (0.225, 0.0970), (0.248, 0.1000)], [(0.000, 0.0360), (0.080, 0.0400), (0.160, 0.0600), (0.225, 0.0800), (0.248, 0.0860)])
    funnel(k, "bell-mouth", "bell-cup", "shade", SPRUCE, [(0.080, 0.0399), (0.160, 0.0599), (0.225, 0.0799), (0.246, 0.0859)], [(0.080, 0.0010), (0.100, 0.0010), (0.160, 0.0540), (0.225, 0.0750), (0.246, 0.0820)], drawn=[(0.246, 0.0740), (0.250, 0.0740)])
    return (
        text("The confetti: three cocoa strokes on two yellow dabs, two yellow cuffs, a cherry dot at the blowing end, a sky dab of tape and the cream trumpet round the corner.", "Das Konfetti: drei kakaobraune Striche auf zwei gelben Tupfern, zwei gelbe Manschetten, ein kirschroter Punkt am Blasende, ein himmelblauer Tupfer Tape und der cremeweiße Trichter um die Ecke."),
        text("Hand and middle tube 76 to 78 mm thick, cuffs 86 and 110 mm across and 170 mm long, tape 205 mm long, knob 96 mm, foot 94 mm, battens 100 mm wide instead of 50 mm; hand tube 12 mm outwards and middle tube 14 mm inwards of their axes, so that a gap keeps both colours; bell rim 200 mm and outer box true. Pen 0.04, the thinnest contour that prints.", "Hand- und Mittelrohr 76 bis 78 mm dick, Manschetten 86 und 110 mm dick und 170 mm lang, Tape 205 mm lang, Knauf 96 mm, Fuß 94 mm, Hölzer 100 mm breit statt 50 mm; Handrohr 12 mm nach außen und Mittelrohr 14 mm nach innen neben ihren Achsen, damit eine Lücke beide Farben erhält; Becherrand 200 mm und Hüllmaße wahr. Stift 0,04, die dünnste druckbare Kontur."),
        text("One hose either side of grip and tape, the bell tube with its bend one bent hose; the foot a ball, so that the played horn still stands on it. The bell stays a hollow funnel. Traces kept: bare grip, tape.", "Je ein Schlauch beiderseits von Griff und Tape, das Becherrohr mit seinem Bogen ein gebogener Schlauch; der Fuß eine Kugel, damit das gespielte Horn noch darauf steht. Der Becher bleibt ein hohler Trichter. Erhaltene Spuren: blanker Griff, Tape."),
        text("End ferrules and tenons, turned ring, rim roll, flower band, open sockets.", "Endzwingen und Zapfen, gedrehter Ring, Randwulst, Blumenband, offene Muffen."),
    )


def ranked(k):
    """🥁 From ahead the bearers stand behind, then hand, middle and bell tube as they stand when joined, each tube from its narrow end to the bell, the bare wood under its binding."""
    tube = {"hand": 1.0, "mouthpiece": 1.0, "middle": 2.0, "bell": 3.0, "foot": 3.0, "bell-cup": 4.0}
    for solid in k.solids:
        id, rank = solid["id"], tube.get(solid["bone"])
        if rank is not None:
            k.near[id].update(f=rank - 0.7 * id.endswith("-wood") - 0.9 * k.centre[id][0])


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    ranked(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
