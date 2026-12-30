"""🪈 Goofy used bassoon: every number placed by hand (rest-pose metres: ahead along the case towards the bocal corner, up, left towards the hinge; the lid in the frame of its bone: from the hinge at 0 to the free edge at 0.34, towards its top panel, along the hinge).

Usage: python3 used-bassoon.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-bassoon.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import cross, unit
from c_kit import n
from objects_board import Board, text

SLUG = "🪑️objects/used-bassoon"
MAPLE, WORN, NICKEL, RING, SHELL, SCUFF, PLUSH, LEATHER, STEEL, TAPE, PAPER = "maple-varnished", "maple-worn", "nickel-silver-tarnished", "plastic-ring-yellowed", "leathercloth-plywood", "leathercloth-scuffed", "plush-lining", "leather-worn", "nickel-steel", "cloth-tape", "paper-label"
UP = (0.0, 1.0, 0.0)
LONG, WING, BOOT, BELL, STRAP = 0.130, 0.072, 0.005, -0.075, -0.139


def pipe(k, id, bone, sw, mat, z, rows, exponent=2):
    """🪵 A joint lying along the case: rows of (ahead, centre up, radius up, radius left)."""
    k.egg(id, bone, sw, mat, "x", rows, exponent=exponent, cz=z)


def curl(k, id, bone, sw, mat, points):
    """🪝 A hose bent in the flat of the case: points of (ahead, up, left, radius), every section square to the path."""
    sections = []
    for i, p in enumerate(points):
        a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        sections.append({"at": k.point(bone, p[:3]), "rx": n(p[3]), "ry": n(p[3]), "rotation": k.rotation(bone, UP, cross(unit((c[0] - a[0], 0.0, c[2] - a[2])), UP))})
    k._both(id, bone, sw, mat, "body", sections, tuple(sum(p[i] for p in points) / len(points) for i in range(3)), None)


def mouth(k, y, z, outer, inner, floor, r):
    """🌸 The ring of the bell as an open cup: outer and inner skin as rows of (ahead, radius), and the ink floor of its mouth."""
    k.lathe("bell-ring", "bell", "cream", RING, (0.0, y, z), (1.0, 0.0, 0.0), outer + inner[::-1] + outer[:1])
    q = k.rotation("bell", UP, (0.0, 0.0, 1.0))
    k._both("bell-ring", "bell", "cream", RING, "body", [{"at": k.point("bell", (x, y, z)), "rx": n(s), "ry": n(s), "rotation": q} for x, s in outer], (0.0, y, z), None, solid=False)
    k.bead("bell-mouth", "bell", "ink", MAPLE, (floor, y, z), (0.0015, r, r))


def flap(k, id, sw, mat, a0, a1, b, c, rb, rc):
    """🧼 A soap bar of the lid from the hinge towards the free edge between two places, by centre and half sizes across."""
    step = min(0.02, (a1 - a0) * 0.3)
    k.own(id, "lid", sw, mat, [(a0, b, rb * 0.95, rc * 0.985), (a0 + step, b, rb, rc), (a1 - step, b, rb, rc), (a1, b, rb * 0.95, rc * 0.985)], w=c, exponent=7)


def tray(k, wall, pad):
    """🧳 The open case: a floor, a plush bed and four walls of the given half thickness."""
    k.egg("case-floor", "case", "shade", SHELL, "y", [(0.0, 0.0, 0.3450, 0.1660), (0.004, 0.0, 0.3495, 0.1695), (0.014, 0.0, 0.3495, 0.1695)], exponent=16)
    k.egg("lining-bed", "case", "sky", PLUSH, "y", [(0.012, 0.0, pad[0], pad[1]), (0.018, 0.0, pad[0], pad[1])], exponent=16)
    k.box("wall-back", "case", "shade", SHELL, 0.0, 0.045, 0.170 - wall, 0.350, 0.045, wall)
    k.box("wall-left-end", "case", "shade", SHELL, -0.350 + wall, 0.045, 0.0, wall, 0.045, 0.170 - wall)
    k.box("wall-right-end", "case", "shade", SHELL, 0.350 - wall, 0.045, 0.0, wall, 0.045, 0.170 - wall)
    k.box("wall-front", "case", "shade", SHELL, 0.0, 0.045, -0.170 + wall, 0.350, 0.045, wall)


def character(k):
    k.pen = 0.055
    tray(k, 0.007, (0.338, 0.158))
    k.bar("ridge-long", "case", "sky", PLUSH, (-0.328, 0.030, 0.102), (0.328, 0.030, 0.102), 0.009)
    k.bar("ridge-wing", "case", "sky", PLUSH, (-0.328, 0.030, 0.044), (0.328, 0.030, 0.044), 0.009)
    k.bar("ridge-boot", "case", "sky", PLUSH, (-0.328, 0.030, -0.036), (0.136, 0.030, -0.036), 0.009)
    k.bar("ridge-bell", "case", "sky", PLUSH, (-0.328, 0.030, -0.112), (0.016, 0.030, -0.112), 0.009)
    k.bar("ridge-boot-end", "case", "sky", PLUSH, (0.142, 0.030, -0.030), (0.142, 0.030, 0.038), 0.009)
    k.bar("ridge-bell-end", "case", "sky", PLUSH, (0.018, 0.030, -0.106), (0.018, 0.030, -0.042), 0.009)
    for tag, x in (("1", -0.200), ("2", 0.200)):
        k.box("latch-" + tag, "case", "cream", STEEL, x, 0.070, -0.1735, 0.021, 0.019, 0.0045)
        k.bar("hinge-" + tag, "hinge", "cream", STEEL, (x - 0.030, 0.090, 0.172), (x + 0.030, 0.090, 0.172), 0.0075)
        k.own_bead("hasp-" + tag, "lid", "cream", STEEL, (0.3400, 0.013, x), (0.0055, 0.011, 0.019))
    k.bead("scuff-front-1", "case", "cream", SCUFF, (-0.322, 0.020, -0.1700), (0.025, 0.017, 0.003))
    k.bead("scuff-front-2", "case", "cream", SCUFF, (0.320, 0.022, -0.1700), (0.027, 0.019, 0.003))
    k.bead("scuff-back-1", "case", "cream", SCUFF, (-0.321, 0.021, 0.1700), (0.026, 0.018, 0.003))
    k.bead("scuff-back-2", "case", "cream", SCUFF, (0.323, 0.019, 0.1700), (0.024, 0.016, 0.003))
    k.bead("scuff-end-1", "case", "cream", SCUFF, (-0.3500, 0.020, -0.132), (0.003, 0.017, 0.031))
    k.bead("scuff-end-2", "case", "cream", SCUFF, (0.3500, 0.022, -0.128), (0.003, 0.018, 0.034))
    k.egg("depot-sticker", "case", "grass", PAPER, "x", [(0.086, 0.043, 0.020, 0.0025), (0.091, 0.0435, 0.0225, 0.0025), (0.156, 0.0475, 0.0225, 0.0025), (0.161, 0.048, 0.020, 0.0025)], exponent=5, cz=-0.1705)
    k.egg("sticker-ghost", "case", "cream", SCUFF, "x", [(-0.150, 0.049, 0.016, 0.0025), (-0.145, 0.049, 0.0185, 0.0025), (-0.099, 0.046, 0.0185, 0.0025), (-0.094, 0.046, 0.016, 0.0025)], exponent=5, cz=-0.1705)
    curl(k, "handle", "handle", "ink", LEATHER, [(-0.062, 0.066, -0.168, 0.008), (-0.066, 0.063, -0.178, 0.009), (-0.060, 0.058, -0.186, 0.010), (-0.045, 0.054, -0.1895, 0.011), (-0.020, 0.052, -0.190, 0.012), (0.020, 0.051, -0.190, 0.012), (0.045, 0.053, -0.1895, 0.011), (0.060, 0.058, -0.186, 0.010), (0.066, 0.063, -0.178, 0.009), (0.062, 0.066, -0.168, 0.008)])
    k.egg("handle-tape", "handle", "sunflower", TAPE, "x", [(-0.036, 0.053, 0.0125, 0.0120), (-0.031, 0.053, 0.0165, 0.0135), (-0.014, 0.0515, 0.0150, 0.0130), (0.006, 0.051, 0.0170, 0.0135), (0.013, 0.051, 0.0125, 0.0120)], cz=-0.190)
    k.own("lid-top", "lid", "shade", SHELL, [(0.0, 0.0440, 0.0055, 0.345), (0.020, 0.0455, 0.0065, 0.350), (0.170, 0.0480, 0.0090, 0.350), (0.320, 0.0455, 0.0065, 0.350), (0.340, 0.0440, 0.0055, 0.345)], exponent=7)
    flap(k, "lid-lining", "sky", PLUSH, 0.012, 0.328, 0.0360, 0.0, 0.0050, 0.338)
    flap(k, "lid-rim-hinge", "shade", SHELL, 0.0, 0.014, 0.0210, 0.0, 0.0210, 0.350)
    flap(k, "lid-rim-left-end", "shade", SHELL, 0.004, 0.336, 0.0210, -0.343, 0.0210, 0.007)
    flap(k, "lid-rim-right-end", "shade", SHELL, 0.004, 0.336, 0.0210, 0.343, 0.0210, 0.007)
    flap(k, "lid-rim-front", "shade", SHELL, 0.326, 0.340, 0.0210, 0.0, 0.0210, 0.350)
    k.own_bead("lid-scuff-1", "lid", "cream", SCUFF, (0.3395, 0.026, -0.321), (0.0030, 0.019, 0.025))
    k.own_bead("lid-scuff-2", "lid", "cream", SCUFF, (0.3395, 0.024, 0.323), (0.0030, 0.017, 0.023))
    k.box("strap", "strap", "shade", LEATHER, -0.176, 0.0215, STRAP, 0.124, 0.0035, 0.0190)
    k.box("strap-end", "strap-end", "shade", LEATHER, -0.172, 0.0285, STRAP, 0.120, 0.0035, 0.0190)
    k.egg("strap-shine", "strap-end", "cream", SCUFF, "x", [(-0.198, 0.0320, 0.0015, 0.006), (-0.190, 0.0320, 0.0020, 0.012), (-0.130, 0.0320, 0.0020, 0.0125), (-0.092, 0.0320, 0.0020, 0.010), (-0.084, 0.0320, 0.0015, 0.005)], cz=STRAP)
    curl(k, "strap-hook", "strap-end", "cream", STEEL, [(-0.288, 0.0285, -0.139, 0.0050), (-0.308, 0.0285, -0.139, 0.0050), (-0.321, 0.0285, -0.135, 0.0050), (-0.325, 0.0285, -0.125, 0.0050), (-0.317, 0.0285, -0.117, 0.0045)])
    pipe(k, "long-body", "long", "cherry", MAPLE, LONG, [(-0.335, 0.0395, 0.0155, 0.0155), (-0.303, 0.0395, 0.0155, 0.0155), (-0.299, 0.0395, 0.0225, 0.0225), (-0.270, 0.0395, 0.0210, 0.0210), (0.120, 0.0395, 0.0225, 0.0225), (0.225, 0.0395, 0.0250, 0.0255), (0.251, 0.0395, 0.0260, 0.0265), (0.255, 0.0395, 0.0170, 0.0170), (0.285, 0.0395, 0.0165, 0.0165)])
    k.egg("long-worn-palm", "long", "sunflower", WORN, "x", [(-0.158, 0.0195, 0.0020, 0.006), (-0.145, 0.0195, 0.0025, 0.012), (-0.070, 0.0190, 0.0025, 0.013), (-0.044, 0.0190, 0.0020, 0.006)], cz=LONG)
    k.bar("long-rod-1", "long", "cream", NICKEL, (-0.222, 0.0585, 0.1165), (0.192, 0.0620, 0.1165), 0.0045)
    k.bead("long-key-b", "long", "cream", NICKEL, (-0.232, 0.0620, 0.1240), (0.0130, 0.0060, 0.0130))
    k.bead("long-key-c", "long", "cream", NICKEL, (-0.200, 0.0620, 0.1390), (0.0140, 0.0060, 0.0140))
    k.bead("long-cup-c", "long", "cream", NICKEL, (0.098, 0.0650, LONG), (0.0175, 0.0065, 0.0175))
    k.bead("long-cup-b", "long", "cream", NICKEL, (0.202, 0.0670, LONG), (0.0190, 0.0065, 0.0190))
    k.bar("low-d-lever", "long-key", "cream", NICKEL, (-0.138, 0.0665, 0.134), (0.002, 0.0665, 0.134), 0.0045)
    k.bead("low-d-key", "long-key", "cream", NICKEL, (-0.050, 0.0665, LONG), (0.0165, 0.0065, 0.0165))
    k.bead("low-d-touch", "long-key", "cream", NICKEL, (-0.146, 0.0680, 0.134), (0.0170, 0.0060, 0.0120))
    pipe(k, "wing-body", "wing", "cherry", MAPLE, WING, [(-0.335, 0.044, 0.0135, 0.0135), (-0.303, 0.044, 0.0135, 0.0135), (-0.299, 0.044, 0.0210, 0.0215), (-0.270, 0.044, 0.0195, 0.0195), (-0.140, 0.043, 0.0190, 0.0195), (-0.085, 0.0385, 0.0240, 0.0265), (-0.020, 0.0380, 0.0245, 0.0275), (0.040, 0.0385, 0.0240, 0.0265), (0.100, 0.043, 0.0180, 0.0185), (0.158, 0.044, 0.0165, 0.0165)])
    pipe(k, "wing-ring", "wing", "cream", NICKEL, WING, [(0.152, 0.044, 0.0180, 0.0180), (0.156, 0.044, 0.0205, 0.0205), (0.176, 0.044, 0.0205, 0.0205), (0.180, 0.044, 0.0180, 0.0180)])
    k.egg("wing-worn-thumb", "wing", "sunflower", WORN, "x", [(-0.266, 0.0615, 0.0030, 0.006), (-0.254, 0.0615, 0.0035, 0.014), (-0.160, 0.0605, 0.0035, 0.015), (-0.134, 0.0605, 0.0035, 0.012), (-0.124, 0.0605, 0.0030, 0.005)], cz=WING)
    k.bead("wing-key-a", "wing", "cream", NICKEL, (-0.218, 0.0665, 0.0660), (0.0110, 0.0050, 0.0110))
    k.bead("wing-key-c", "wing", "cream", NICKEL, (-0.187, 0.0665, 0.0780), (0.0110, 0.0050, 0.0110))
    k.bead("wing-key-d", "wing", "cream", NICKEL, (-0.156, 0.0665, 0.0670), (0.0110, 0.0050, 0.0110))
    k.bar("wing-rod-whisper", "wing", "cream", NICKEL, (-0.118, 0.0640, 0.0800), (0.150, 0.0640, 0.0760), 0.0045)
    k.bead("wing-key-whisper", "wing", "cream", NICKEL, (0.163, 0.0660, 0.0750), (0.0110, 0.0050, 0.0100))
    for tag, x, z in (("1", -0.060, 0.069), ("2", -0.018, 0.072), ("3", 0.024, 0.075)):
        k.bead("wing-hole-" + tag, "wing", "ink", WORN, (x, 0.0140, z), (0.0060, 0.0025, 0.0060))
    k.bar("boot-eye", "boot", "cream", NICKEL, (-0.328, 0.0445, -0.004), (-0.328, 0.0445, 0.014), 0.0050)
    pipe(k, "boot-body", "boot", "cherry", MAPLE, BOOT, [(-0.284, 0.0445, 0.0240, 0.0330), (-0.240, 0.0445, 0.0255, 0.0345), (-0.100, 0.0445, 0.0260, 0.0350), (0.060, 0.0445, 0.0245, 0.0335), (0.108, 0.0445, 0.0240, 0.0330)])
    pipe(k, "boot-cap", "boot", "cream", NICKEL, BOOT, [(-0.321, 0.0445, 0.0190, 0.0270), (-0.314, 0.0445, 0.0270, 0.0360), (-0.286, 0.0445, 0.0275, 0.0370), (-0.279, 0.0445, 0.0255, 0.0345)])
    pipe(k, "boot-band", "boot", "cream", NICKEL, BOOT, [(0.101, 0.0445, 0.0255, 0.0345), (0.105, 0.0445, 0.0275, 0.0370), (0.121, 0.0445, 0.0275, 0.0370), (0.125, 0.0445, 0.0255, 0.0345)])
    k.bead("boot-socket-wing", "boot", "ink", MAPLE, (0.1255, 0.0445, 0.0205), (0.0015, 0.0125, 0.0115))
    k.bead("boot-socket-long", "boot", "ink", MAPLE, (0.1255, 0.0445, -0.0105), (0.0015, 0.0140, 0.0130))
    k.egg("boot-worn-fingers", "boot", "sunflower", WORN, "x", [(-0.176, 0.0190, 0.0025, 0.008), (-0.160, 0.0190, 0.0035, 0.018), (-0.070, 0.0190, 0.0035, 0.020), (-0.040, 0.0190, 0.0025, 0.008)], cz=0.006)
    k.bead("boot-worn-thumb", "boot", "sunflower", WORN, (-0.166, 0.0665, 0.0000), (0.0310, 0.0055, 0.0210))
    k.bar("boot-rod-thumb", "boot", "cream", NICKEL, (-0.250, 0.0655, 0.0270), (0.012, 0.0655, 0.0270), 0.0045)
    k.bead("boot-key-b-flat", "boot", "cream", NICKEL, (-0.116, 0.0730, -0.0030), (0.0165, 0.0060, 0.0165))
    k.bead("boot-key-f-sharp", "boot", "cream", NICKEL, (-0.072, 0.0730, 0.0100), (0.0155, 0.0060, 0.0155))
    k.bead("boot-key-f", "boot", "cream", NICKEL, (-0.236, 0.0170, 0.0100), (0.0160, 0.0055, 0.0160))
    k.bead("boot-key-a-flat", "boot", "cream", NICKEL, (-0.194, 0.0170, -0.0060), (0.0140, 0.0055, 0.0140))
    k.bead("boot-key-g", "boot", "cream", NICKEL, (-0.018, 0.0170, 0.0120), (0.0150, 0.0055, 0.0150))
    k.bar("pancake-lever", "boot-key", "cream", NICKEL, (-0.214, 0.0755, -0.0060), (-0.186, 0.0755, -0.0060), 0.0055)
    k.bead("pancake-key", "boot-key", "cream", NICKEL, (-0.224, 0.0760, 0.0030), (0.0200, 0.0065, 0.0200))
    pipe(k, "bell-body", "bell", "cherry", MAPLE, BELL, [(-0.335, 0.049, 0.0230, 0.0230), (-0.330, 0.049, 0.0265, 0.0265), (-0.300, 0.049, 0.0260, 0.0260), (-0.245, 0.049, 0.0225, 0.0225), (-0.150, 0.049, 0.0235, 0.0235), (-0.060, 0.049, 0.0285, 0.0285), (-0.020, 0.049, 0.0295, 0.0295)])
    mouth(k, 0.049, BELL, [(-0.0220, 0.0305), (-0.0180, 0.0345), (0.0000, 0.0345), (0.0050, 0.0310)], [(-0.0220, 0.0200), (0.0050, 0.0225)], -0.0190, 0.0205)
    k.bar("bell-rod", "bell", "cream", NICKEL, (-0.328, 0.0755, BELL), (-0.236, 0.0755, BELL), 0.0050)
    k.bead("bell-key-b-flat", "bell", "cream", NICKEL, (-0.228, 0.0755, BELL), (0.0195, 0.0065, 0.0185))
    curl(k, "bocal", "bocal", "cream", NICKEL, [(0.170, 0.0280, -0.150, 0.0115), (0.205, 0.0280, -0.150, 0.0105), (0.240, 0.0280, -0.148, 0.0100), (0.270, 0.0280, -0.142, 0.0095), (0.294, 0.0280, -0.130, 0.0092), (0.313, 0.0280, -0.111, 0.0090), (0.323, 0.0280, -0.086, 0.0088), (0.325, 0.0280, -0.058, 0.0085), (0.317, 0.0280, -0.032, 0.0080), (0.300, 0.0280, -0.010, 0.0078), (0.277, 0.0280, 0.009, 0.0075), (0.252, 0.0280, 0.023, 0.0070), (0.230, 0.0280, 0.032, 0.0065)])
    return (
        text("The character: a big cocoa box with its lid thrown back and sky-blue plush inside; in it four fat cherry-red sausages of very different length, sprinkled with cream buttons, and a cream question mark that curls alone in the corner.", "Die Figur: eine große kakaobraune Kiste mit zurückgeworfenem Deckel und himmelblauem Plüsch; darin vier dicke kirschrote Würste von sehr verschiedener Länge, mit cremeweißen Knöpfen bestreut, und ein cremeweißes Fragezeichen, das sich allein in der Ecke kringelt."),
        text("Boot 70 x 52 mm with a 74 mm cap, wing with a 55 mm belly behind a 36 mm neck, long joint swelling from 42 to 53 mm, bell ring 69 mm, keys 22 to 40 mm instead of 13 to 28 mm, bocal 23 to 13 mm instead of 11 to 6 mm, handle 24 mm with a 34 mm tape bulge, case walls 14 mm instead of 8 mm, lid domed by 7 mm. The length of every joint is the real one, so the bassoon joins to 1.34 m. Pen 0.055 (0.14 mm contour).", "Stiefel 70 x 52 mm mit 74 mm breiter Kappe, Flügel mit 55 mm dickem Bauch hinter 36 mm schlankem Hals, Bassröhre von 42 auf 53 mm anschwellend, Schallstückring 69 mm, Klappen 22 bis 40 mm statt 13 bis 28 mm, S-Bogen 23 bis 13 mm statt 11 bis 6 mm, Griff 24 mm mit einer Bandwulst von 34 mm, Kofferwände 14 mm statt 8 mm, Deckel um 7 mm gewölbt. Die Länge jedes Teils ist die wirkliche, das Fagott fügt sich also zu 1,34 m. Stift 0,055 (0,14 mm Kontur)."),
        text("The case is hollow, four walls round a plush bed with fat ridges between the joints; the bell ring is an open cup with an ink floor. Keywork is cream buttons and one hose per joint. Traces of use: sunflower bare maple under the fingers and thumbs, cream scuffs on every corner of case and lid, yellow tape on the ink handle, a crooked green depot sticker beside the pale ghost of an older one, the strap polished pale where it was sat on.", "Der Koffer ist hohl, vier Wände um ein Plüschbett mit dicken Wülsten zwischen den Teilen; der Schallstückring ist ein offener Becher mit tuscheschwarzem Grund. Die Mechanik besteht aus cremeweißen Knöpfen und einem Schlauch je Teil. Gebrauchsspuren: sonnengelbes blankes Holz unter Fingern und Daumen, cremeweiße Schürfstellen an allen Ecken von Koffer und Deckel, gelbes Band am tuscheschwarzen Griff, ein schiefer grüner Lageraufkleber neben dem hellen Schatten eines älteren, der Gurt blank gesessen."),
        text("Rod posts and saddles, the second rod of boot and long joint, bores of boot, wing and long joint.", "Achsböckchen und Sättel, die zweite Achse an Stiefel und Bassröhre, Bohrungen von Stiefel, Flügel und Bassröhre."),
    )


def toy(k):
    k.pen = 0.045
    tray(k, 0.009, (0.334, 0.154))
    k.bar("ridge-long", "case", "sky", PLUSH, (-0.322, 0.030, 0.102), (0.322, 0.030, 0.102), 0.011)
    k.bar("ridge-boot", "case", "sky", PLUSH, (-0.322, 0.030, -0.036), (0.146, 0.030, -0.036), 0.011)
    k.bar("ridge-bell-end", "case", "sky", PLUSH, (0.030, 0.030, -0.140), (0.030, 0.030, -0.046), 0.011)
    for tag, x in (("1", -0.200), ("2", 0.200)):
        k.box("latch-" + tag, "case", "cream", STEEL, x, 0.066, -0.1730, 0.027, 0.022, 0.0055)
    k.bead("scuff-front-1", "case", "cream", SCUFF, (-0.314, 0.024, -0.1700), (0.033, 0.021, 0.0035))
    k.bead("scuff-front-2", "case", "cream", SCUFF, (0.313, 0.025, -0.1700), (0.034, 0.022, 0.0035))
    k.bead("scuff-end-2", "case", "cream", SCUFF, (0.3500, 0.025, -0.122), (0.0035, 0.021, 0.042))
    k.egg("depot-sticker", "case", "grass", PAPER, "x", [(0.082, 0.041, 0.023, 0.003), (0.088, 0.0415, 0.0265, 0.003), (0.151, 0.0455, 0.0265, 0.003), (0.157, 0.046, 0.023, 0.003)], exponent=5, cz=-0.1705)
    k.egg("sticker-ghost", "case", "cream", SCUFF, "x", [(-0.158, 0.047, 0.018, 0.003), (-0.152, 0.047, 0.0215, 0.003), (-0.100, 0.044, 0.0215, 0.003), (-0.094, 0.044, 0.018, 0.003)], exponent=5, cz=-0.1705)
    curl(k, "handle", "handle", "ink", LEATHER, [(-0.074, 0.062, -0.166, 0.010), (-0.064, 0.058, -0.180, 0.011), (-0.034, 0.051, -0.188, 0.0135), (0.034, 0.050, -0.188, 0.0135), (0.064, 0.058, -0.180, 0.011), (0.074, 0.062, -0.166, 0.010)])
    k.egg("handle-tape", "handle", "sunflower", TAPE, "x", [(-0.040, 0.052, 0.0150, 0.0130), (-0.034, 0.052, 0.0215, 0.0155), (0.014, 0.050, 0.0215, 0.0155), (0.021, 0.050, 0.0150, 0.0130)], cz=-0.188)
    k.own("lid-top", "lid", "shade", SHELL, [(0.0, 0.0430, 0.0065, 0.345), (0.022, 0.0450, 0.0080, 0.350), (0.170, 0.0475, 0.0105, 0.350), (0.318, 0.0450, 0.0080, 0.350), (0.340, 0.0430, 0.0065, 0.345)], exponent=7)
    flap(k, "lid-lining", "sky", PLUSH, 0.014, 0.326, 0.0345, 0.0, 0.0050, 0.334)
    flap(k, "lid-rim-hinge", "shade", SHELL, 0.0, 0.018, 0.0205, 0.0, 0.0205, 0.350)
    flap(k, "lid-rim-left-end", "shade", SHELL, 0.004, 0.336, 0.0205, -0.341, 0.0205, 0.009)
    flap(k, "lid-rim-right-end", "shade", SHELL, 0.004, 0.336, 0.0205, 0.341, 0.0205, 0.009)
    flap(k, "lid-rim-front", "shade", SHELL, 0.322, 0.340, 0.0205, 0.0, 0.0205, 0.350)
    k.own_bead("lid-scuff-1", "lid", "cream", SCUFF, (0.3390, 0.026, -0.312), (0.0035, 0.021, 0.034))
    k.own_bead("lid-scuff-2", "lid", "cream", SCUFF, (0.3390, 0.026, 0.313), (0.0035, 0.021, 0.033))
    k.box("strap", "strap", "shade", LEATHER, -0.180, 0.0225, -0.132, 0.126, 0.0045, 0.0195)
    k.box("strap-end", "strap-end", "shade", LEATHER, -0.176, 0.0315, -0.132, 0.122, 0.0045, 0.0195)
    k.bead("strap-shine", "strap-end", "cream", SCUFF, (-0.150, 0.0360, -0.132), (0.060, 0.0025, 0.0140))
    pipe(k, "long-body", "long", "cherry", MAPLE, 0.127, [(-0.330, 0.0395, 0.0175, 0.0175), (-0.303, 0.0395, 0.0175, 0.0175), (-0.297, 0.0395, 0.0235, 0.0235), (0.110, 0.0395, 0.0235, 0.0235), (0.230, 0.0395, 0.0260, 0.0265), (0.250, 0.0395, 0.0260, 0.0265), (0.256, 0.0395, 0.0185, 0.0185), (0.283, 0.0395, 0.0175, 0.0175)])
    k.bead("long-worn-palm", "long", "sunflower", WORN, (-0.100, 0.0190, 0.127), (0.060, 0.0040, 0.0160))
    k.bead("long-key-c", "long", "cream", NICKEL, (-0.226, 0.0640, 0.127), (0.0190, 0.0070, 0.0170))
    k.bead("long-cup-c", "long", "cream", NICKEL, (0.074, 0.0650, 0.127), (0.0200, 0.0070, 0.0190))
    k.bead("long-cup-b", "long", "cream", NICKEL, (0.194, 0.0670, 0.127), (0.0215, 0.0070, 0.0210))
    k.bar("low-d-lever", "long-key", "cream", NICKEL, (-0.140, 0.0665, 0.127), (-0.050, 0.0665, 0.127), 0.0090, 0.0100)
    k.bead("low-d-key", "long-key", "cream", NICKEL, (-0.044, 0.0675, 0.127), (0.0200, 0.0070, 0.0190))
    pipe(k, "wing-body", "wing", "cherry", MAPLE, 0.071, [(-0.330, 0.044, 0.0155, 0.0155), (-0.303, 0.044, 0.0155, 0.0155), (-0.297, 0.044, 0.0220, 0.0225), (-0.150, 0.043, 0.0205, 0.0205), (-0.085, 0.0390, 0.0250, 0.0275), (0.040, 0.0390, 0.0250, 0.0275), (0.104, 0.043, 0.0195, 0.0195), (0.152, 0.044, 0.0185, 0.0185)])
    pipe(k, "wing-ring", "wing", "cream", NICKEL, 0.071, [(0.142, 0.044, 0.0200, 0.0200), (0.147, 0.044, 0.0235, 0.0235), (0.175, 0.044, 0.0235, 0.0235), (0.180, 0.044, 0.0200, 0.0200)])
    k.bead("wing-worn-thumb", "wing", "sunflower", WORN, (-0.204, 0.0605, 0.071), (0.0760, 0.0060, 0.0165))
    k.bead("wing-key-a", "wing", "cream", NICKEL, (-0.226, 0.0680, 0.071), (0.0150, 0.0060, 0.0140))
    k.bead("wing-key-d", "wing", "cream", NICKEL, (-0.178, 0.0680, 0.071), (0.0150, 0.0060, 0.0140))
    k.bead("wing-hole-2", "wing", "ink", WORN, (-0.022, 0.0145, 0.071), (0.0110, 0.0035, 0.0110))
    pipe(k, "boot-body", "boot", "cherry", MAPLE, 0.004, [(-0.280, 0.0445, 0.0250, 0.0345), (-0.120, 0.0445, 0.0265, 0.0360), (0.050, 0.0445, 0.0255, 0.0345), (0.104, 0.0445, 0.0250, 0.0340)])
    pipe(k, "boot-cap", "boot", "cream", NICKEL, 0.004, [(-0.321, 0.0445, 0.0190, 0.0270), (-0.313, 0.0445, 0.0275, 0.0370), (-0.279, 0.0445, 0.0280, 0.0380), (-0.271, 0.0445, 0.0260, 0.0355)])
    pipe(k, "boot-band", "boot", "cream", NICKEL, 0.004, [(0.091, 0.0445, 0.0260, 0.0350), (0.096, 0.0445, 0.0280, 0.0375), (0.120, 0.0445, 0.0280, 0.0375), (0.125, 0.0445, 0.0260, 0.0350)])
    k.bead("boot-worn-fingers", "boot", "sunflower", WORN, (-0.106, 0.0190, 0.004), (0.0700, 0.0045, 0.0240))
    k.bead("boot-worn-thumb", "boot", "sunflower", WORN, (-0.138, 0.0675, 0.004), (0.0420, 0.0060, 0.0240))
    k.bead("boot-key-f-sharp", "boot", "cream", NICKEL, (-0.060, 0.0730, 0.004), (0.0220, 0.0070, 0.0210))
    k.bead("boot-key-g", "boot", "cream", NICKEL, (-0.010, 0.0165, 0.004), (0.0200, 0.0065, 0.0200))
    k.bead("pancake-key", "boot-key", "cream", NICKEL, (-0.216, 0.0750, 0.004), (0.0250, 0.0075, 0.0240))
    pipe(k, "bell-body", "bell", "cherry", MAPLE, -0.074, [(-0.335, 0.049, 0.0250, 0.0250), (-0.328, 0.049, 0.0280, 0.0280), (-0.290, 0.049, 0.0260, 0.0260), (-0.200, 0.049, 0.0245, 0.0245), (-0.060, 0.049, 0.0295, 0.0295), (-0.024, 0.049, 0.0305, 0.0300)])
    mouth(k, 0.049, -0.074, [(-0.0280, 0.0310), (-0.0230, 0.0355), (0.0000, 0.0355), (0.0050, 0.0320)], [(-0.0280, 0.0195), (0.0050, 0.0215)], -0.0245, 0.0200)
    k.bead("bell-key-b-flat", "bell", "cream", NICKEL, (-0.226, 0.0750, -0.074), (0.0230, 0.0075, 0.0205))
    curl(k, "bocal", "bocal", "cream", NICKEL, [(0.170, 0.0320, -0.146, 0.0140), (0.225, 0.0320, -0.146, 0.0135), (0.268, 0.0320, -0.139, 0.0130), (0.298, 0.0320, -0.118, 0.0125), (0.314, 0.0320, -0.086, 0.0120), (0.314, 0.0320, -0.050, 0.0115), (0.298, 0.0320, -0.016, 0.0110), (0.268, 0.0320, 0.012, 0.0105), (0.232, 0.0320, 0.031, 0.0100)])
    return (
        text("The toy: the open cocoa box with blue plush, in it the four red sausages with fewer and fatter cream buttons and the cream question mark in the corner.", "Das Spielzeug: die offene kakaobraune Kiste mit blauem Plüsch, darin die vier roten Würste mit weniger und dickeren cremeweißen Knöpfen und das cremeweiße Fragezeichen in der Ecke."),
        text("Boot 72 x 53 mm with a 76 mm cap, wing belly 55 mm, long joint 47 to 53 mm, bell ring 71 mm, buttons 28 to 50 mm, bocal 28 to 20 mm, handle 27 mm with a 43 mm tape bulge, case walls 18 mm. Pen 0.045 (0.11 mm contour).", "Stiefel 72 x 53 mm mit 76 mm breiter Kappe, Flügelbauch 55 mm, Bassröhre 47 bis 53 mm, Schallstückring 71 mm, Knöpfe 28 bis 50 mm, S-Bogen 28 bis 20 mm, Griff 27 mm mit einer Bandwulst von 43 mm, Kofferwände 18 mm. Stift 0,045 (0,11 mm Kontur)."),
        text("Two thumb plates stand for three, one finger hole for three, two keys on the boot top for three, no rods; the case keeps its four walls and three ridges, the bell its open cup. Traces of use: bare yellow patches, corner scuffs, handle tape, sticker and ghost, the pale patch on the strap.", "Zwei Daumenplatten stehen für drei, ein Griffloch für drei, zwei Klappen oben am Stiefel für drei, keine Achsen; der Koffer behält seine vier Wände und drei Wülste, das Schallstück seinen offenen Becher. Gebrauchsspuren: blanke gelbe Stellen, Schürfstellen an den Ecken, Griffband, Aufkleber und Schatten, die helle Stelle am Gurt."),
        text("Rods, hinges and hasps, whisper key, small cups, socket mouths, boot eye, strap hook, scuffs at the back and the far end.", "Achsen, Scharniere und Haspen, Flüsterklappe, kleine Deckel, Zapfenlöcher, Stiefelöse, Gurthaken, Schürfstellen hinten und am fernen Ende."),
    )


def pictogram(k):
    k.pen = 0.04
    tray(k, 0.012, (0.328, 0.148))
    k.box("latch-1", "case", "cream", STEEL, -0.212, 0.052, -0.1720, 0.036, 0.029, 0.007)
    k.egg("depot-sticker", "case", "grass", PAPER, "x", [(0.120, 0.044, 0.026, 0.004), (0.130, 0.044, 0.031, 0.004), (0.214, 0.047, 0.031, 0.004), (0.224, 0.047, 0.026, 0.004)], exponent=5, cz=-0.1710)
    k.bar("handle", "handle", "ink", LEATHER, (-0.052, 0.050, -0.184), (0.052, 0.050, -0.184), 0.0170)
    k.bead("handle-tape", "handle", "sunflower", TAPE, (-0.004, 0.049, -0.184), (0.0380, 0.0290, 0.0190))
    k.own("lid-top", "lid", "shade", SHELL, [(0.0, 0.0400, 0.0090, 0.345), (0.026, 0.0430, 0.0110, 0.350), (0.170, 0.0450, 0.0130, 0.350), (0.314, 0.0430, 0.0110, 0.350), (0.340, 0.0400, 0.0090, 0.345)], exponent=7)
    flap(k, "lid-lining", "sky", PLUSH, 0.018, 0.322, 0.0300, 0.0, 0.0050, 0.330)
    flap(k, "lid-rim-hinge", "shade", SHELL, 0.0, 0.024, 0.0200, 0.0, 0.0200, 0.350)
    flap(k, "lid-rim-left-end", "shade", SHELL, 0.004, 0.336, 0.0200, -0.338, 0.0200, 0.012)
    flap(k, "lid-rim-right-end", "shade", SHELL, 0.004, 0.336, 0.0200, 0.338, 0.0200, 0.012)
    flap(k, "lid-rim-front", "shade", SHELL, 0.316, 0.340, 0.0200, 0.0, 0.0200, 0.350)
    k.own_bead("lid-scuff-2", "lid", "cream", SCUFF, (0.3380, 0.026, 0.282), (0.0045, 0.0240, 0.056))
    k.box("strap", "strap", "shade", LEATHER, -0.180, 0.0240, -0.128, 0.130, 0.0060, 0.0180)
    k.box("strap-end", "strap-end", "shade", LEATHER, -0.176, 0.0360, -0.128, 0.126, 0.0060, 0.0180)
    pipe(k, "long-body", "long", "cherry", MAPLE, 0.119, [(-0.312, 0.0420, 0.0200, 0.0210), (-0.300, 0.0420, 0.0260, 0.0265), (0.100, 0.0420, 0.0260, 0.0265), (0.262, 0.0420, 0.0275, 0.0280), (0.278, 0.0420, 0.0210, 0.0220)])
    k.bead("long-cup-b", "long", "cream", NICKEL, (0.150, 0.0690, 0.119), (0.0340, 0.0090, 0.0255))
    k.bead("low-d-key", "long-key", "cream", NICKEL, (-0.076, 0.0690, 0.119), (0.0420, 0.0090, 0.0255))
    pipe(k, "wing-body", "wing", "cherry", MAPLE, 0.063, [(-0.312, 0.0440, 0.0190, 0.0190), (-0.298, 0.0440, 0.0250, 0.0250), (-0.110, 0.0430, 0.0250, 0.0260), (-0.030, 0.0410, 0.0275, 0.0300), (0.060, 0.0430, 0.0245, 0.0260), (0.140, 0.0440, 0.0230, 0.0230)])
    k.bead("wing-ring", "wing", "cream", NICKEL, (0.156, 0.0440, 0.063), (0.0290, 0.0280, 0.0280))
    k.bead("wing-worn-thumb", "wing", "sunflower", WORN, (-0.200, 0.0660, 0.063), (0.0640, 0.0080, 0.0240))
    pipe(k, "boot-body", "boot", "cherry", MAPLE, 0.002, [(-0.290, 0.0445, 0.0260, 0.0340), (-0.120, 0.0445, 0.0280, 0.0370), (0.090, 0.0445, 0.0265, 0.0350), (0.122, 0.0445, 0.0240, 0.0310)])
    pipe(k, "boot-cap", "boot", "cream", NICKEL, 0.002, [(-0.323, 0.0445, 0.0200, 0.0280), (-0.312, 0.0445, 0.0285, 0.0375), (-0.266, 0.0445, 0.0295, 0.0390), (-0.256, 0.0445, 0.0270, 0.0360)])
    k.bead("boot-worn-thumb", "boot", "sunflower", WORN, (-0.086, 0.0690, 0.002), (0.0520, 0.0080, 0.0290))
    k.bead("pancake-key", "boot-key", "cream", NICKEL, (-0.194, 0.0760, 0.002), (0.0360, 0.0095, 0.0300))
    pipe(k, "bell-body", "bell", "cherry", MAPLE, -0.072, [(-0.330, 0.0490, 0.0250, 0.0250), (-0.314, 0.0490, 0.0305, 0.0305), (-0.180, 0.0490, 0.0290, 0.0290), (-0.049, 0.0490, 0.0320, 0.0320)])
    mouth(k, 0.0490, -0.072, [(-0.0480, 0.0330), (-0.0400, 0.0380), (-0.0020, 0.0380), (0.0050, 0.0340)], [(-0.0480, 0.0180), (0.0050, 0.0210)], -0.0465, 0.0190)
    k.bead("bell-key-b-flat", "bell", "cream", NICKEL, (-0.204, 0.0780, -0.072), (0.0380, 0.0090, 0.0270))
    curl(k, "bocal", "bocal", "cream", NICKEL, [(0.168, 0.0360, -0.126, 0.0190), (0.226, 0.0360, -0.124, 0.0185), (0.272, 0.0360, -0.106, 0.0180), (0.297, 0.0360, -0.070, 0.0180), (0.296, 0.0360, -0.028, 0.0175), (0.268, 0.0360, 0.008, 0.0170), (0.234, 0.0360, 0.027, 0.0165)])
    return (
        text("The pictogram: open cocoa box, blue plush, four red sausages with one cream button each and the cream hook in the corner.", "Das Piktogramm: offene kakaobraune Kiste, blauer Plüsch, vier rote Würste mit je einem cremeweißen Knopf und der cremeweiße Haken in der Ecke."),
        text("Joints 50 to 74 mm thick, wing belly 60 mm, bell ring 76 mm, buttons 68 to 84 mm long, bocal 38 to 33 mm, handle 34 mm with a 58 mm tape knob, case walls 24 mm. Pen 0.04 (0.1 mm contour, the thinnest that prints).", "Teile 50 bis 74 mm dick, Flügelbauch 60 mm, Schallstückring 76 mm, Knöpfe 68 bis 84 mm lang, S-Bogen 38 bis 33 mm, Griff 34 mm mit einem 58 mm dicken Bandknauf, Kofferwände 24 mm. Stift 0,04 (0,1 mm Kontur, die dünnste, die druckt)."),
        text("One button stands for the keywork of each joint, one latch for two, one lid scuff for the corners; the case stays hollow and the bell ring keeps a dark mouth. Traces of use: two yellow bare patches, the tape knob, the green sticker, the scuff.", "Ein Knopf steht für die Mechanik jedes Teils, ein Schloss für zwei, eine Schürfstelle am Deckel für die Ecken; der Koffer bleibt hohl und der Schallstückring behält einen dunklen Mund. Gebrauchsspuren: zwei gelbe blanke Stellen, der Bandknauf, der grüne Aufkleber, die Schürfstelle."),
        text("Ridges of the bed, tenons, boot band, finger side of the joints, second latch, sticker ghost, pale patch on the strap.", "Wülste des Betts, Zapfen, Stiefelband, Fingerseite der Teile, zweites Schloss, Aufkleberschatten, helle Stelle am Gurt."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("case-floor", "case", "shade", SHELL, 0.0, 0.043, 0.0, 0.350, 0.043, 0.170)
    k.box("lining-bed", "case", "sky", PLUSH, 0.0, 0.086, 0.0, 0.330, 0.004, 0.150)
    k.bar("handle", "handle", "ink", LEATHER, (-0.060, 0.045, -0.177), (0.060, 0.045, -0.177), 0.0240)
    k.bead("handle-tape", "handle", "sunflower", TAPE, (0.0, 0.045, -0.178), (0.0800, 0.0420, 0.0280))
    k.own("lid-top", "lid", "shade", SHELL, [(0.0, 0.0260, 0.0230, 0.343), (0.030, 0.0270, 0.0270, 0.350), (0.310, 0.0270, 0.0270, 0.350), (0.340, 0.0260, 0.0230, 0.343)], exponent=7)
    flap(k, "lid-lining", "sky", PLUSH, 0.042, 0.298, 0.0005, 0.0, 0.0045, 0.304)
    pipe(k, "bell-body", "bell", "cherry", MAPLE, -0.102, [(-0.330, 0.0640, 0.0320, 0.0540), (-0.306, 0.0640, 0.0400, 0.0640), (-0.060, 0.0640, 0.0400, 0.0640)], exponent=4)
    pipe(k, "bell-ring", "bell", "cream", RING, -0.102, [(-0.100, 0.0640, 0.0400, 0.0600), (-0.084, 0.0640, 0.0430, 0.0640), (-0.012, 0.0640, 0.0430, 0.0640), (0.005, 0.0640, 0.0390, 0.0600)], exponent=4)
    pipe(k, "boot-body", "boot", "cherry", MAPLE, -0.022, [(-0.320, 0.0690, 0.0320, 0.0520), (-0.294, 0.0690, 0.0400, 0.0610), (0.098, 0.0690, 0.0400, 0.0610), (0.125, 0.0690, 0.0320, 0.0520)], exponent=4)
    k.bead("pancake-key", "boot-key", "cream", NICKEL, (-0.214, 0.1090, -0.0415), (0.0740, 0.0100, 0.0400))
    k.bead("boot-worn-thumb", "boot", "sunflower", WORN, (-0.062, 0.1085, -0.0415), (0.0800, 0.0100, 0.0400))
    pipe(k, "long-body", "long", "cherry", MAPLE, 0.103, [(-0.310, 0.0690, 0.0320, 0.0540), (-0.286, 0.0690, 0.0400, 0.0630), (0.240, 0.0690, 0.0400, 0.0630), (0.268, 0.0690, 0.0320, 0.0540)], exponent=4)
    k.bead("low-d-key", "long-key", "cream", NICKEL, (-0.020, 0.1090, 0.1245), (0.0760, 0.0100, 0.0400))
    pipe(k, "wing-body", "wing", "cherry", MAPLE, 0.045, [(-0.304, 0.0765, 0.0300, 0.0370), (-0.284, 0.0765, 0.0380, 0.0450), (0.150, 0.0765, 0.0380, 0.0450), (0.178, 0.0765, 0.0300, 0.0370)], exponent=4)
    curl(k, "bocal", "bocal", "cream", NICKEL, [(0.075, 0.0780, -0.112, 0.0400), (0.170, 0.0780, -0.112, 0.0400), (0.235, 0.0780, -0.096, 0.0380), (0.264, 0.0780, -0.052, 0.0350), (0.252, 0.0780, -0.006, 0.0320)])
    return (
        text("The confetti: a cocoa box with a blue lid field, red bars of different length in it, a cream hook and two bright dots.", "Das Konfetti: eine kakaobraune Kiste mit blauem Deckelfeld, darin rote Balken von verschiedener Länge, ein cremeweißer Haken und zwei helle Punkte."),
        text("The joints lie like shingles across the whole case, so that only one contour runs between two neighbours and each keeps a red stripe 83 mm from edge to edge: the wing, 90 mm wide, lies on top, boot and long joint (122 and 126 mm) push a flank under it, the bell (128 mm) one under the boot. All four rows moved by the same 27 mm towards the handle, so that the assembled bassoon stays straight; axes raised by 20 to 33 mm, bocal 64 to 80 mm, buttons 148 to 160 mm long, tape knob 84 mm. Pen 0.04 (0.1 mm contour, 50 mm in reality).", "Die Teile liegen wie Schindeln über den ganzen Koffer, sodass zwischen zwei Nachbarn nur eine Kontur läuft und jedes einen roten Streifen von 83 mm von Kante zu Kante behält: der Flügel, 90 mm breit, liegt obenauf, Stiefel und Bassröhre (122 und 126 mm) schieben eine Flanke darunter, das Schallstück (128 mm) eine unter den Stiefel. Alle vier Reihen um dieselben 27 mm zum Griff hin verschoben, damit das zusammengesetzte Fagott gerade bleibt; Achsen um 20 bis 33 mm angehoben, S-Bogen 64 bis 80 mm, Knöpfe 148 bis 160 mm lang, Bandknauf 84 mm. Stift 0,04 (0,1 mm Kontur, in Wirklichkeit 50 mm)."),
        text("Case and lid are closed slabs with a plush field; every joint that moves alone keeps its own bar, boot and long joint one button. Traces of use: the tape knob on the handle and one bare patch on the boot.", "Koffer und Deckel sind geschlossene Platten mit einem Plüschfeld; jedes Teil, das sich allein bewegt, behält seinen eigenen Balken, Stiefel und Bassröhre je einen Knopf. Gebrauchsspuren: der Bandknauf am Griff und eine blanke Stelle am Stiefel."),
        text("Hollow of case and bell, wing belly, rings and boot cap, latches, stickers, scuffs, strap.", "Hohlraum von Koffer und Schallstück, Flügelbauch, Ringe und Stiefelkappe, Schlösser, Aufkleber, Schürfstellen, Gurt."),
    )


def order(k):
    """🥞 Paint order by hand: the free edge of the lid over its lining in the elevation, the bed under the bars half sunk in it, the parts of the bell from body to mouth."""
    bone = {solid["id"]: solid["bone"] for solid in k.solids}
    place = lambda id, **views: k.near[id].update({view: at - {"e": -k.centre[id][2], "f": k.centre[id][0], "p": k.centre[id][1]}[view] for view, at in views.items()}) if id in bone else None
    for i, id in enumerate(("lid-top", "lid-lining", "lid-rim-left-end", "lid-rim-right-end", "lid-rim-hinge", "lid-rim-front", "lid-scuff-1", "lid-scuff-2", "hasp-1", "hasp-2")):
        place(id, e=-0.250 + 0.002 * i)
    place("handle-tape", p=0.068)
    place("bell-mouth", p=0.090)
    if k.scale == "500":
        place("case-floor", e=0.150, f=0.340)
        place("lining-bed", p=0.050)
        place("lid-lining", p=0.300)


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    order(k)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
