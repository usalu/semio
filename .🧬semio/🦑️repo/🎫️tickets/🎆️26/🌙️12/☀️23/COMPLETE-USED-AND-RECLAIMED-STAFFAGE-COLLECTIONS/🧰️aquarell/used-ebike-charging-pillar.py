"""🔌 Used e-bike charging pillar in aquarell at 1:50, 1:100, 1:200 and 1:500: brushed stainless steel left as bare paper inside a swaying pencil line with one shadow-blue reflection and a pale neutral touch on the shadow side, the one replaced galvanised door in pale ultramarine with its padlock, a hazed blue display, the marker tag as one ultramarine brush line and the concrete foundation as a granulated wash under the ground stroke. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, text, ring, soft, blob, stroke, slab, lathe, cut, turn
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-ebike-charging-pillar", "footing"
SS, GV, PC, PM, CO = "stainless", "steel-galv", "polycarbonate", "polymer", "concrete"
NT, NP, BS, BP, YP, UP, UM, SB = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre-pale", "ultramarine-pale", "ultramarine", "shadow-blue"
DOORS = (("service-door", 0.31), ("locker-door-1", 0.23), ("locker-door-2", 0.23), ("locker-door-3", 0.23), ("locker-door-4", 0.23))
BASE = (0.025, 0.345, 0.585, 0.825, 1.065)
NOTES = text("Used stainless e-bike charging pillar on its foundation block, painted wet: the brushed steel is bare paper inside a swaying pencil contour with one shadow-blue reflection and a pale neutral touch where the casing turns from the light, the replaced galvanised locker door is pale ultramarine with a neutral touch and its padlock, the hazed display a blue pane with a paper streak, the marker tag one ultramarine brush line, dirt runs under the cap pale sienna, the concrete block a granulated neutral wash below the ground stroke.", "Gebrauchte E-Bike-Ladesäule aus Edelstahl auf ihrem Fundamentblock, nass gemalt: der gebürstete Stahl ist blankes Papier in einer schwankenden Bleistiftkontur mit einer Spiegelung in Schattenblau und einem hellen neutralen Tupfer, wo sich das Gehäuse vom Licht abwendet, die ersetzte verzinkte Fachtür ist helles Ultramarin mit neutralem Tupfer und Vorhängeschloss, die trübe Anzeige eine blaue Scheibe mit Papierstreifen, das Filzstift-Tag ein Pinselstrich in Ultramarin, Schmutzläufer unter dem Dach helles Siena, der Betonblock eine granulierte neutrale Lavierung unter dem Bodenstrich.")


def rise(p, id, bone, material, swatch, rings, role="body", tone=.6):
    """🏺 A soft body rising along its upright bone through hand-placed world rings (x, y, z, half x, half z[, exponent])."""
    return soft(id, bone, material, swatch, [(*p.local(bone, q[:3]), *q[3:]) for q in rings], role=role, tone=tone)


def door(p, i, half, sway, touch, z=4):
    """🚪 One door leaf on its hinge bone, the same body in drawing and model: a paper underlay, the leaf, and its second touch low on the hinge side, 3 mm proud."""
    bone, high = DOORS[i]
    steel = i == 3
    material, swatch = (GV, UP) if steel else (SS, "paper")
    p.soft(bone + "-under", bone, [(0.006, 0, -0.172, half, 0.163, 12), (high - 0.006, 0, -0.172, half, 0.163, 12)], "paper", material, .95, z - 0.05, line=False, flow=0, cap=(0.002, 0.002), solid=False)
    p.soft(bone, bone, [(0.004, 0, -0.172 + sway[0], half, 0.166, 12), (high / 2, 0.001, -0.172 + sway[1], half, 0.165, 12), (high - 0.004, 0, -0.172 + sway[2], half, 0.166, 12)], swatch, material, .85 if steel else .95, z, flow=0, cap=(0.002, 0.002))
    if touch:
        wide, reach = touch
        p.soft(bone + "-shade", bone, [(0.02, 0, -0.012 - wide, 0.004, wide, 4), (high * reach * 0.5, 0, -0.012 - wide * 0.8, 0.004, wide * 0.8, 4), (high * reach, 0, -0.012 - wide * 0.4, 0.004, wide * 0.4, 4)], NT if steel else NP, material, .6 if steel else .75, z + 0.1, line=False, flow=1, proud=(-half - 0.001, 0))


def block(p, s, scale_ground, grain=True):
    """🪨 The foundation block below the ground stroke in the two elevations and in plan, and its body with the second touch as a skirt on the two faces of the shadow side."""
    for V, half in ((E_, 0.25), (F_, 0.3)):
        s.ground(V, "ground", ROOT, [(-half - 0.22, 0.0), (0.0, scale_ground * 0.3), (half + 0.26, 0.0), (half + 0.3, -scale_ground * 0.5), (0.05, -scale_ground), (-half - 0.18, -scale_ground * 0.6)])
        s.wash(V, "footing", "footing", [(-half, 0.0, K), (-half - 0.004, -0.3), (-half + 0.002, -0.6, K), (0.02, -0.604), (half, -0.6, K), (half + 0.004, -0.28), (half, 0.0, K)], NP, .85, 0.5, curve=False, hatch="granulation" if grain else None, role="body" if grain else "texture")
        s.glaze(V, "footing-shade", "footing", [(half * 0.35, -0.56, K), (half - 0.03, -0.565, K), (half - 0.028, -0.2, K), (half - 0.07, -0.4), (half * 0.62, -0.5)], NT, .65, 0.6)
    s.ground(P_, "ground", ROOT, [(0.1, -0.36), (0.3, -0.33), (0.31, 0.1), (0.4, -0.1), (0.38, -0.42), (0.2, -0.47)])
    s.wash(P_, "footing", "footing", [(-0.25, -0.3, K), (0.0, -0.303), (0.25, -0.3, K), (0.253, 0.0), (0.25, 0.3, K), (0.0, 0.302), (-0.25, 0.3, K), (-0.252, 0.0)], NP, .85, 0.5, curve=False, hatch="granulation" if grain else None, role="body" if grain else "texture")
    s.glaze(P_, "footing-shade", "footing", [(0.17, -0.28, K), (0.235, -0.28, K), (0.235, 0.1), (0.2, -0.1), (0.0, -0.24), (-0.1, -0.285, K)], NT, .65, 0.6)
    p.add(rise(p, "footing", "footing", CO, NP, [(0.0, -0.6, 0, 0.248, 0.298, 10), (0.002, -0.3, -0.002, 0.25, 0.3, 10), (0.0, 0.0, 0, 0.249, 0.299, 10)], tone=.7),
          cut("footing-shade", "footing", CO, NT, [(0.04, -0.09), (0.04, -0.22), (0.4, -0.222), (0.2, -0.18), (0.1, -0.15)], "xy", -0.31, -0.3, role="texture", tone=.5))


def s50(p):
    s = p.s
    block(p, s, 0.03)
    s.wash(E_, "base-plate", "pillar", [(-0.132, 0.0, K), (-0.132, 0.016, K), (0.132, 0.016, K), (0.132, 0.0, K)], NT, .6, 1, role="texture", curve=False)
    s.wash(E_, "casing", "pillar", [(-0.13, 0.014, K), (-0.132, 0.4), (-0.129, 0.8), (-0.131, 1.2), (-0.13, 1.52, K), (0.0, 1.522), (0.13, 1.52, K), (0.131, 1.1), (0.129, 0.7), (0.131, 0.3), (0.13, 0.014, K), (0.0, 0.012)], "paper", .95, 2)
    s.glaze(E_, "reflection", "pillar", [(-0.085, 0.05), (-0.05, 0.05), (-0.046, 0.5), (-0.052, 1.0), (-0.048, 1.47), (-0.08, 1.47), (-0.086, 0.9), (-0.08, 0.4)], SB, .75, 2.1)
    s.glaze(E_, "casing-shade", "pillar", [(0.05, 0.04), (0.118, 0.04, K), (0.119, 0.5), (0.117, 1.0), (0.118, 1.46, K), (0.07, 1.46), (0.062, 1.1), (0.078, 0.7), (0.06, 0.35)], NP, .7, 2.1)
    s.glaze(E_, "casing-core", "pillar", [(0.09, 0.06), (0.116, 0.06, K), (0.116, 0.7), (0.1, 0.4)], NT, .6, 2.2)
    for j, (x, top, low) in enumerate(((-0.1, 1.5, 1.2), (-0.01, 1.51, 1.32), (0.04, 1.5, 1.1))):
        s.glaze(E_, f"dirt-run-{j}", "pillar", [(x - 0.01, top), (x + 0.012, top), (x + 0.008, (top + low) / 2), (x + 0.002, low), (x - 0.006, (top + low) / 2)], BP, .85, 2.3)
    for j, y in enumerate((0.98, 1.03)):
        s.glaze(E_, f"handlebar-scuff-{j}", "pillar", [(-0.07 + j * 0.03, y), (0.03 + j * 0.02, y + 0.012), (0.035 + j * 0.02, y + 0.024), (-0.068 + j * 0.03, y + 0.014)], UM, .6, 2.4)
    s.pencil(E_, "pedal-scratch-0", "pillar", [(-0.09, 0.262), (-0.03, 0.275), (0.03, 0.268)], 2.5)
    s.pencil(E_, "pedal-scratch-1", "pillar", [(-0.06, 0.29), (0.0, 0.298), (0.05, 0.288)], 2.5)
    s.glaze(E_, "sticker-residue", "pillar", [(-0.1, 0.62, K), (-0.102, 0.7, K), (-0.04, 0.702, K), (-0.038, 0.62, K)], YP, .85, 2.4)
    s.pencil(E_, "sticker-edge", "pillar", [(-0.1, 0.7), (-0.07, 0.704), (-0.04, 0.7)], 2.5)
    s.wash(E_, "cap", "pillar", [(-0.145, 1.52, K), (-0.146, 1.546, K), (0.0, 1.562), (0.166, 1.576, K), (0.165, 1.52, K), (0.0, 1.518)], "paper", .95, 5, curve=False)
    s.glaze(E_, "cap-shade", "pillar", [(0.03, 1.526), (0.158, 1.526, K), (0.158, 1.566), (0.08, 1.55)], NP, .7, 5.1)
    s.wash(E_, "bezel", "pillar", [(0.129, 1.345, K), (0.129, 1.485, K), (0.143, 1.484, K), (0.144, 1.346, K)], UP, .85, 3, role="texture", curve=False)
    s.wash(F_, "base-plate", "pillar", [(-0.215, 0.0, K), (-0.215, 0.016, K), (0.215, 0.016, K), (0.215, 0.0, K)], NT, .6, 1, role="texture", curve=False)
    s.wash(F_, "casing", "pillar", [(-0.18, 0.014, K), (-0.182, 0.5), (-0.179, 1.0), (-0.18, 1.52, K), (0.0, 1.522), (0.18, 1.52, K), (0.181, 1.0), (0.179, 0.5), (0.18, 0.014, K), (0.0, 0.012)], "paper", .95, 2)
    for i, y in enumerate(BASE):
        high = DOORS[i][1]
        s.wash(F_, f"opening-{i}", "pillar", [(-0.15, y + 0.015, K), (-0.151, y + high - 0.015, K), (0.15, y + high - 0.014, K), (0.151, y + 0.016, K)], NP, .8, 2.5, role="texture", curve=False)
        if i: s.glaze(F_, f"socket-{i}", "pillar", ring(0.0, y + high / 2, [0.04, 0.036, 0.041, 0.037, 0.04, 0.036]), NT, .6, 2.6)
    s.glaze(F_, "display-run", "pillar", [(0.12, 1.5), (0.14, 1.5), (0.136, 1.4), (0.13, 1.32), (0.124, 1.4)], BP, .85, 2.7)
    s.wash(F_, "bezel", "pillar", [(-0.11, 1.345, K), (-0.111, 1.485, K), (0.0, 1.487), (0.11, 1.485, K), (0.111, 1.345, K), (0.0, 1.343)], NP, .85, 3, curve=False)
    s.glaze(F_, "pane-paper", "pillar", [(-0.09, 1.365, K), (-0.09, 1.465, K), (0.05, 1.465, K), (0.05, 1.365, K)], "paper", .95, 3.05)
    s.glaze(F_, "pane", "pillar", [(-0.09, 1.365, K), (-0.091, 1.465, K), (0.05, 1.466, K), (0.051, 1.365, K)], UP, .8, 3.1)
    s.glaze(F_, "pane-streak", "pillar", [(-0.075, 1.375), (-0.05, 1.375), (-0.02, 1.455), (-0.045, 1.455)], "paper", .95, 3.2)
    s.glaze(F_, "pane-haze", "pillar", [(0.0, 1.37), (0.045, 1.37, K), (0.045, 1.42), (0.02, 1.4)], YP, .85, 3.2)
    for j, y in enumerate((1.39, 1.415, 1.44)):
        s.pencil(F_, f"display-row-{j}", "pillar", [(-0.03, y), (0.0, y + 0.002), (0.035 - j * 0.01, y)], 3.3)
    s.wash(F_, "cap", "pillar", [(-0.195, 1.52, K), (-0.196, 1.575, K), (0.0, 1.577), (0.196, 1.575, K), (0.195, 1.52, K), (0.0, 1.518)], "paper", .95, 5, curve=False)
    s.glaze(F_, "cap-shade", "pillar", [(0.02, 1.526), (0.188, 1.526, K), (0.188, 1.566), (0.1, 1.55)], NP, .7, 5.1)
    s.wash(P_, "cap", "pillar", [(-0.145, -0.195, K), (0.0, -0.197), (0.165, -0.195, K), (0.167, 0.0), (0.165, 0.195, K), (0.0, 0.196), (-0.145, 0.195, K), (-0.147, 0.0)], "paper", .95, 5, curve=False)
    s.glaze(P_, "cap-paper", "pillar", [(-0.145, -0.195, K), (0.165, -0.195, K), (0.165, 0.195, K), (-0.145, 0.195, K)], "paper", .95, 4.9)
    s.glaze(P_, "cap-shade", "pillar", [(0.1, -0.18, K), (0.155, -0.18, K), (0.155, 0.08), (0.13, -0.05), (0.02, -0.15), (-0.06, -0.182, K)], NP, .7, 5.1)
    s.glaze(P_, "cap-reflection", "pillar", [(-0.11, 0.02), (-0.08, 0.02), (-0.075, 0.16), (-0.108, 0.16)], SB, .75, 5.1)
    for i, sway in enumerate(((0.001, -0.001, 0.0), (0.0, 0.001, -0.001), (-0.001, 0.0, 0.001), (0.001, 0.0, -0.001), (0.0, -0.001, 0.001))):
        door(p, i, 0.009, sway, ((0.08, 0.7), (0.06, 0.6), (0.05, 0.5), (0.09, 0.75), (0.055, 0.6))[i])
        bone, high = DOORS[i]
        if i == 3:
            p.soft("hasp", bone, [(0.09, -0.015, -0.3075, 0.006, 0.018, 6), (0.14, -0.015, -0.3075, 0.006, 0.018, 6)], NT, GV, .6, 4.3, line=False, flow=0, cap=(0.004, 0.004))
            p.dot("padlock", bone, (0.08, -0.02, -0.3075), 0.019, BS, GV, .65, 4.4)
        else:
            p.dot(f"lock-{i}", bone, (high / 2, -0.012, -0.31), 0.014, NT, SS, .6, 4.3)
    p.tube("marker-tag", "service-door", [(0.2, -0.011, -0.27, 0.007, 0.007), (0.245, -0.011, -0.21, 0.008, 0.008), (0.17, -0.011, -0.17, 0.007, 0.007), (0.235, -0.011, -0.11, 0.008, 0.008), (0.19, -0.011, -0.06, 0.006, 0.006)], UM, SS, .6, 4.5, line=False)
    p.soft("tyre-scuff", "service-door", [(0.03, -0.01, -0.21, 0.003, 0.05, 3), (0.06, -0.01, -0.23, 0.003, 0.07, 3), (0.09, -0.01, -0.2, 0.003, 0.03, 3)], NT, SS, .6, 4.5, line=False, flow=1)
    p.add(slab("base-plate", "pillar", SS, NT, (0.014, 0.26, 0.43), (0.007, 0, 0), role="texture", tone=.5, round=0.003),
          rise(p, "casing", "pillar", SS, "paper", [(0.0, 0.012, 0, 0.129, 0.18, 12), (-0.001, 0.76, 0.001, 0.13, 0.18, 12), (0.0, 1.52, 0, 0.129, 0.18, 12)], tone=.9),
          cut("casing-shade", "pillar", SS, NP, [(0.04, -0.05), (0.04, -0.118), (0.5, -0.119), (1.0, -0.117), (1.46, -0.118), (1.46, -0.07), (1.1, -0.062), (0.7, -0.078), (0.35, -0.06)], "xy", -0.185, -0.179, role="texture", tone=.6),
          cut("casing-core", "pillar", SS, NT, [(0.06, -0.09), (0.06, -0.116), (0.7, -0.116), (0.4, -0.1)], "xy", -0.189, -0.185, role="texture", tone=.5),
          cut("reflection", "pillar", SS, SB, [(0.05, 0.085), (0.05, 0.05), (0.5, 0.046), (1.0, 0.052), (1.47, 0.048), (1.47, 0.08), (0.9, 0.086), (0.4, 0.08)], "xy", -0.183, -0.179, role="texture", tone=.7),
          cut("cap", "pillar", SS, "paper", [(1.52, -0.165), (1.576, -0.166), (1.562, 0.0), (1.546, 0.146), (1.52, 0.145)], "xy", -0.195, 0.195, tone=.9),
          slab("cap-shade", "pillar", SS, NP, (0.046, 0.005, 0.36), (1.548, -0.168, -0.01), role="texture", tone=.6, round=0.002),
          slab("bezel", "pillar", SS, NP, (0.14, 0.012, 0.22), (1.415, -0.136, 0), tone=.7, round=0.004),
          slab("pane", "pillar", PC, UP, (0.1, 0.004, 0.14), (1.415, -0.144, -0.02), role="texture", tone=.65),
          slab("pane-streak", "pillar", PC, "paper", (0.08, 0.003, 0.022), (1.415, -0.147, -0.055), role="texture", tone=.9, q=turn("v", 18)))
    for i, y in enumerate(BASE):
        high = DOORS[i][1]
        p.add(slab(f"opening-{i}", "pillar", SS, NP, (high - 0.03, 0.004, 0.3), (y + high / 2, -0.1285, 0), role="texture", tone=.6))
        if i: p.add(blob(f"socket-{i}", "pillar", PM, NT, (y + high / 2, -0.12, 0), (0.04, 0.012, 0.04), role="texture", tone=.45))


def s100(p):
    s = p.s
    block(p, s, 0.05)
    s.wash(E_, "casing", "pillar", [(-0.13, 0.0, K), (-0.133, 0.5), (-0.129, 1.0), (-0.13, 1.52, K), (0.13, 1.52, K), (0.132, 0.9), (0.129, 0.4), (0.13, 0.0, K)], "paper", .95, 2)
    s.glaze(E_, "reflection", "pillar", [(-0.09, 0.06), (-0.045, 0.06), (-0.04, 0.8), (-0.046, 1.46), (-0.085, 1.46), (-0.092, 0.7)], SB, .75, 2.1)
    s.glaze(E_, "casing-shade", "pillar", [(0.04, 0.04), (0.114, 0.04, K), (0.115, 0.8), (0.114, 1.45, K), (0.07, 1.45), (0.08, 0.8), (0.055, 0.4)], NP, .7, 2.1)
    s.glaze(E_, "dirt-run", "pillar", [(-0.03, 1.5), (0.0, 1.5), (-0.005, 1.36), (-0.014, 1.24), (-0.024, 1.36)], BP, .85, 2.3)
    s.glaze(E_, "handlebar-scuff", "pillar", [(-0.07, 0.98), (0.04, 0.995), (0.045, 1.03), (-0.068, 1.012)], UM, .6, 2.4)
    s.wash(E_, "cap", "pillar", [(-0.145, 1.515, K), (-0.146, 1.546, K), (0.166, 1.576, K), (0.165, 1.515, K)], "paper", .95, 5, curve=False)
    s.glaze(E_, "cap-shade", "pillar", [(0.04, 1.524), (0.155, 1.524, K), (0.155, 1.565), (0.09, 1.55)], NP, .7, 5.1)
    s.wash(F_, "casing", "pillar", [(-0.18, 0.0, K), (-0.183, 0.7), (-0.18, 1.52, K), (0.18, 1.52, K), (0.183, 0.8), (0.18, 0.0, K)], "paper", .95, 2)
    for i, y in enumerate(BASE):
        high = DOORS[i][1]
        s.wash(F_, f"opening-{i}", "pillar", [(-0.15, y + 0.016, K), (-0.151, y + high - 0.016, K), (0.15, y + high - 0.015, K), (0.151, y + 0.017, K)], NP, .8, 2.5, role="texture", curve=False)
    s.wash(F_, "bezel", "pillar", [(-0.11, 1.343, K), (-0.112, 1.487, K), (0.11, 1.486, K), (0.112, 1.344, K)], NP, .85, 3, curve=False)
    s.glaze(F_, "pane-paper", "pillar", [(-0.09, 1.365, K), (-0.09, 1.465, K), (0.05, 1.465, K), (0.05, 1.365, K)], "paper", .95, 3.05)
    s.glaze(F_, "pane", "pillar", [(-0.09, 1.365, K), (-0.091, 1.465, K), (0.05, 1.466, K), (0.051, 1.365, K)], UP, .8, 3.1)
    s.glaze(F_, "pane-streak", "pillar", [(-0.08, 1.372), (-0.03, 1.372), (0.0, 1.458), (-0.05, 1.458)], "paper", .95, 3.2)
    s.wash(F_, "cap", "pillar", [(-0.195, 1.515, K), (-0.197, 1.576, K), (0.197, 1.575, K), (0.195, 1.515, K)], "paper", .95, 5, curve=False)
    s.glaze(F_, "cap-shade", "pillar", [(0.03, 1.524), (0.185, 1.524, K), (0.185, 1.566), (0.11, 1.55)], NP, .7, 5.1)
    s.wash(P_, "cap", "pillar", [(-0.145, -0.195, K), (0.165, -0.196, K), (0.167, 0.0), (0.165, 0.195, K), (-0.145, 0.196, K), (-0.147, 0.0)], "paper", .95, 5, curve=False)
    s.glaze(P_, "cap-paper", "pillar", [(-0.145, -0.195, K), (0.165, -0.195, K), (0.165, 0.195, K), (-0.145, 0.195, K)], "paper", .95, 4.9)
    s.glaze(P_, "cap-shade", "pillar", [(0.09, -0.175, K), (0.15, -0.175, K), (0.15, 0.06), (0.12, -0.06), (0.0, -0.14), (-0.05, -0.177, K)], NP, .7, 5.1)
    for i, sway in enumerate(((0.002, -0.001, 0.0), (0.0, 0.002, -0.001), (-0.002, 0.0, 0.001), (0.001, 0.0, -0.002), (0.0, -0.002, 0.001))):
        door(p, i, 0.015, sway, ((0.09, 0.7), None, (0.06, 0.55), (0.1, 0.75), None)[i])
    p.tube("marker-tag", "service-door", [(0.2, -0.017, -0.27, 0.012, 0.012), (0.24, -0.017, -0.2, 0.014, 0.014), (0.17, -0.017, -0.14, 0.013, 0.013), (0.22, -0.017, -0.07, 0.011, 0.011)], UM, SS, .6, 4.5, line=False)
    p.add(rise(p, "casing", "pillar", SS, "paper", [(0.0, 0.0, 0, 0.129, 0.18, 12), (-0.002, 0.76, 0.002, 0.131, 0.181, 12), (0.0, 1.52, 0, 0.129, 0.18, 12)], tone=.9),
          cut("casing-shade", "pillar", SS, NP, [(0.04, -0.04), (0.04, -0.114), (0.8, -0.115), (1.45, -0.114), (1.45, -0.07), (0.8, -0.08), (0.4, -0.055)], "xy", -0.19, -0.179, role="texture", tone=.6),
          cut("reflection", "pillar", SS, SB, [(0.06, 0.09), (0.06, 0.045), (0.8, 0.04), (1.46, 0.046), (1.46, 0.085), (0.7, 0.092)], "xy", -0.186, -0.179, role="texture", tone=.7),
          cut("cap", "pillar", SS, "paper", [(1.515, -0.165), (1.576, -0.166), (1.546, 0.146), (1.515, 0.145)], "xy", -0.195, 0.195, tone=.9),
          slab("cap-shade", "pillar", SS, NP, (0.05, 0.008, 0.36), (1.546, -0.169, -0.01), role="texture", tone=.6, round=0.003),
          slab("bezel", "pillar", SS, NP, (0.14, 0.015, 0.22), (1.415, -0.1375, 0), tone=.7, round=0.005),
          slab("pane", "pillar", PC, UP, (0.1, 0.006, 0.14), (1.415, -0.146, -0.02), role="texture", tone=.65))
    for i, y in enumerate(BASE):
        high = DOORS[i][1]
        p.add(slab(f"opening-{i}", "pillar", SS, NP, (high - 0.03, 0.004, 0.3), (y + high / 2, -0.1285, 0), role="texture", tone=.6))


def s200(p):
    s = p.s
    block(p, s, 0.1, grain=False)
    s.wash(E_, "casing", "pillar", [(-0.13, 0.0, K), (-0.134, 0.76), (-0.13, 1.52, K), (0.13, 1.52, K), (0.134, 0.8), (0.13, 0.0, K)], "paper", .95, 2)
    s.glaze(E_, "casing-shade", "pillar", [(0.035, 0.07), (0.1, 0.07, K), (0.1, 0.8), (0.098, 1.42, K), (0.06, 1.42), (0.07, 0.7)], NP, .7, 2.1)
    s.wash(E_, "cap", "pillar", [(-0.165, 1.52, K), (-0.165, 1.56, K), (0.145, 1.56, K), (0.145, 1.52, K)], NP, .85, 5, role="texture", curve=False)
    s.wash(E_, "display", "pillar", [(0.13, 1.305, K), (0.13, 1.52, K), (0.16, 1.52, K), (0.16, 1.305, K)], UP, .8, 3, role="texture", curve=False)
    s.wash(F_, "casing", "pillar", [(-0.18, 0.0, K), (-0.184, 0.76), (-0.18, 1.52, K), (0.18, 1.52, K), (0.184, 0.8), (0.18, 0.0, K)], "paper", .95, 2)
    s.wash(F_, "display", "pillar", [(-0.168, 1.305, K), (-0.168, 1.52, K), (0.164, 1.52, K), (0.164, 1.305, K)], UP, .8, 3, role="texture", curve=False)
    s.wash(F_, "cap", "pillar", [(-0.195, 1.52, K), (-0.196, 1.56, K), (0.196, 1.56, K), (0.195, 1.52, K)], NP, .85, 5, role="texture", curve=False)
    s.wash(P_, "cap", "pillar", [(-0.165, -0.195, K), (0.145, -0.196, K), (0.147, 0.0), (0.145, 0.195, K), (-0.165, 0.196, K), (-0.167, 0.0)], "paper", .95, 5, curve=False)
    s.glaze(P_, "cap-paper", "pillar", [(-0.165, -0.195, K), (0.145, -0.195, K), (0.145, 0.195, K), (-0.165, 0.195, K)], "paper", .95, 4.9)
    s.glaze(P_, "cap-shade", "pillar", [(0.06, -0.165, K), (0.125, -0.165, K), (0.125, 0.04), (0.08, -0.08), (-0.04, -0.166, K)], NP, .7, 5.1)
    for i, sway in enumerate(((0.002, -0.002, 0.0), (0.0, 0.002, -0.002), (-0.002, 0.0, 0.002), (0.002, 0.0, -0.002), (0.0, -0.002, 0.002))):
        door(p, i, 0.015, sway, (0.1, 0.8) if i == 3 else None)
        p.s.views[P_] = [shape for shape in p.s.views[P_] if not shape["id"].endswith("-under")]
    p.add(rise(p, "casing", "pillar", SS, "paper", [(0.0, 0.0, 0, 0.129, 0.18, 10), (-0.003, 0.76, 0.003, 0.133, 0.183, 10), (0.0, 1.52, 0, 0.129, 0.18, 10)], tone=.9),
          cut("casing-shade", "pillar", SS, NP, [(0.07, -0.035), (0.07, -0.1), (0.8, -0.1), (1.42, -0.098), (1.42, -0.06), (0.7, -0.07)], "xy", -0.2, -0.18, role="texture", tone=.6),
          slab("cap", "pillar", SS, NP, (0.04, 0.31, 0.39), (1.54, 0.01, 0), tone=.7, round=0.008),
          slab("display", "pillar", PC, UP, (0.215, 0.03, 0.332), (1.4125, -0.145, -0.002), role="texture", tone=.65, round=0.006))


def s500(p):
    s = p.s
    block(p, s, 0.2, grain=False)
    s.wash(E_, "casing", "pillar", [(-0.16, 0.0, K), (-0.165, 0.8), (-0.16, 1.56, K), (0.13, 1.56, K), (0.136, 0.8), (0.13, 0.0, K)], "paper", .95, 2)
    s.glaze(E_, "casing-drop", "pillar", [(-0.02, 0.1, K), (0.1, 0.1, K), (0.1, 0.9), (0.03, 0.55)], SB, .7, 2.1)
    s.wash(F_, "casing", "pillar", [(-0.18, 0.0, K), (-0.186, 0.8), (-0.18, 1.56, K), (0.18, 1.56, K), (0.186, 0.8), (0.18, 0.0, K)], "paper", .95, 2)
    s.glaze(F_, "casing-drop", "pillar", [(0.0, 0.1, K), (0.15, 0.1, K), (0.15, 0.9), (0.06, 0.55)], SB, .7, 2.1)
    s.wash(P_, "casing", "pillar", [(-0.16, -0.18, K), (0.13, -0.181, K), (0.133, 0.0), (0.13, 0.18, K), (-0.16, 0.181, K), (-0.163, 0.0)], "paper", .95, 5, curve=False)
    s.glaze(P_, "casing-paper", "pillar", [(-0.16, -0.18, K), (0.13, -0.18, K), (0.13, 0.18, K), (-0.16, 0.18, K)], "paper", .95, 4.9)
    s.glaze(P_, "casing-drop", "pillar", [(-0.02, -0.165, K), (0.115, -0.165, K), (0.115, 0.0), (0.05, -0.09)], SB, .7, 5.1)
    p.add(rise(p, "casing", "pillar", SS, "paper", [(-0.015, 0.0, 0, 0.145, 0.18, 8), (-0.016, 0.8, 0.002, 0.15, 0.185, 8), (-0.015, 1.5, 0, 0.145, 0.18, 8)], tone=.9),
          slab("head", "pillar", SS, NP, (0.07, 0.29, 0.36), (1.525, 0.015, 0), tone=.7, round=0.015),
          cut("casing-drop", "pillar", SS, SB, [(0.1, 0.02), (0.1, -0.1), (0.9, -0.1), (0.55, -0.03)], "xy", -0.23, -0.18, role="texture", tone=.6))


SHEETS = [
    (50, s50,
     [("The pillar as it stands: the side of the casing as bare paper with one shadow-blue reflection and a pale neutral shade toward the doors, the front as five door leaves over their openings with the galvanised door in pale ultramarine, lock plates as dots, padlock in sienna, the marker tag as one ultramarine line, the display as a blue pane with three pencil rows, the monopitch cap, the foundation granulated below the ground stroke.", "Die Säule, wie sie steht: die Gehäuseseite als blankes Papier mit einer Spiegelung in Schattenblau und einem hellen neutralen Schatten zu den Türen hin, die Front als fünf Türblätter über ihren Öffnungen mit der verzinkten Tür in hellem Ultramarin, Schlossplatten als Punkte, Vorhängeschloss in Siena, das Filzstift-Tag als eine Linie in Ultramarin, die Anzeige als blaue Scheibe mit drei Bleistiftzeilen, das Pultdach, das Fundament granuliert unter dem Bodenstrich."),
      ("True sizes; base plate painted 16 mm high, lock plates 28 mm round.", "Wahre Masse; Fussplatte 16 mm hoch gemalt, Schlossplatten 28 mm rund."),
      ("Hinge barrels and the frame stiles go into the pencil contour; the doors are bodies on their hinge bones and swing in every view.", "Bandrollen und Rahmenstege gehen in der Bleistiftkontur auf; die Türen sind Körper an ihren Bandknochen und schwenken in jeder Ansicht."),
      ("Anchor rods and nuts, floors, wiring, key wear rings.", "Ankerstangen und Muttern, Böden, Verdrahtung, Schlüsselspuren.")],
     [("A soft paper casing with the shade as a 6 mm plate cut from the glaze of the side elevation on the face away from the light, a cool reflection plate, five door leaves with 3 mm proud touches, the galvanised door, hasp and padlock, tag, openings with sockets behind the doors, bezel, pane, wedge cap and the foundation with a dark skirt.", "Ein weiches Papiergehäuse mit dem Schatten als 6 mm starke Platte nach der Lasur der Seitenansicht auf der lichtabgewandten Fläche, eine kühle Spiegelplatte, fünf Türblätter mit 3 mm vorstehenden Tupfern, die verzinkte Tür, Überfalle und Vorhängeschloss, Tag, Öffnungen mit Steckdosen hinter den Türen, Rahmen, Scheibe, Keildach und das Fundament mit dunklem Saum."),
      ("Door leaves 18 mm, base plate 14 mm, touches 8 mm thick.", "Türblätter 18 mm, Fussplatte 14 mm, Tupfer 8 mm dick."),
      ("The casing is closed; the lockers are pale neutral panels with a dark socket.", "Das Gehäuse ist geschlossen; die Fächer sind hellneutrale Felder mit dunkler Steckdose."),
      ("Scuffs, scratches, dirt runs, sticker residue, display rows (paint and pencil on the paper), ground wash.", "Schrammen, Kratzer, Schmutzläufer, Kleberest, Anzeigezeilen (Farbe und Bleistift auf dem Papier), Bodenlavierung.")]),
    (100, s100,
     [("Casing, five doors, bezel with pane and cap; the galvanised door stays pale ultramarine, three doors carry a touch, the tag is one broad ultramarine line, one dirt run and one scuff on the side.", "Gehäuse, fünf Türen, Rahmen mit Scheibe und Dach; die verzinkte Tür bleibt helles Ultramarin, drei Türen tragen einen Tupfer, das Tag ist eine breite Linie in Ultramarin, ein Schmutzläufer und eine Schramme an der Seite."),
      ("Door leaves painted 30 mm thick instead of 18 mm, tag line 25 mm.", "Türblätter 30 mm dick gemalt statt 18 mm, Tag-Linie 25 mm."),
      ("Base plate merges into the casing; the pane keeps one paper streak.", "Die Fussplatte geht im Gehäuse auf; die Scheibe behält einen Papierstreifen."),
      ("Locks, hasp, padlock, hinges, sockets, display rows, pedal scratches, sticker.", "Schlösser, Überfalle, Vorhängeschloss, Bänder, Steckdosen, Anzeigezeilen, Pedalkratzer, Kleber.")],
     [("Casing with an 11 mm shade plate and a reflection plate, five 30 mm door leaves, three touches, tag, openings, bezel, pane, cap with a shaded fascia, foundation.", "Gehäuse mit 11 mm starker Schattenplatte und Spiegelplatte, fünf Türblätter von 30 mm, drei Tupfer, Tag, Öffnungen, Rahmen, Scheibe, Dach mit beschatteter Stirn, Fundament."),
      ("Door leaves 30 mm, bezel 15 mm.", "Türblätter 30 mm, Rahmen 15 mm."),
      ("Openings are flat pale panels without sockets.", "Die Öffnungen sind flache helle Felder ohne Steckdosen."),
      ("Base plate, locks, hasp, ground wash.", "Fussplatte, Schlösser, Überfalle, Bodenlavierung.")]),
    (200, s200,
     [("One paper wash for the casing with one pale neutral touch, the doors as five line-drawn leaves with the galvanised one in pale ultramarine as the one trace, the display head as a blue panel, a flat neutral cap, the foundation without a line.", "Eine Papierlavierung für das Gehäuse mit einem hellen neutralen Tupfer, die Türen als fünf Blätter mit der verzinkten in hellem Ultramarin als einziger Spur, der Anzeigekopf als blaues Feld, ein flaches neutrales Dach, das Fundament ohne Linie."),
      ("Door leaves 30 mm, cap 40 mm flat, display panel 30 mm.", "Türblätter 30 mm, Dach 40 mm flach, Anzeigefeld 30 mm."),
      ("No openings; the display head is one panel.", "Keine Öffnungen; der Anzeigekopf ist ein Feld."),
      ("Reflection, tag, scuffs, dirt runs, pencil details.", "Spiegelung, Tag, Schrammen, Schmutzläufer, Bleistiftdetails.")],
     [("Casing, a 20 mm shade plate on the face away from the light, five door leaves, the touch on the galvanised door, display panel, flat cap, foundation with skirt.", "Gehäuse, eine 20 mm starke Schattenplatte auf der lichtabgewandten Fläche, fünf Türblätter, der Tupfer auf der verzinkten Tür, Anzeigefeld, flaches Dach, Fundament mit Saum."),
      ("Door leaves 30 mm, cap 40 mm.", "Türblätter 30 mm, Dach 40 mm."),
      ("The casing is one closed soft body.", "Das Gehäuse ist ein geschlossener weicher Körper."),
      ("Openings, bezel, ground wash.", "Öffnungen, Rahmen, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the pillar: one paper upright in pencil with a shadow-blue drop low on the right, the foundation as a pale blot under the blue dash.", "Das Zeichen der Säule: ein Papierständer in Bleistift mit einem Tropfen in Schattenblau unten rechts, das Fundament als heller Fleck unter dem blauen Strich."),
      ("Casing 290 mm deep with the doors taken in, 1.56 m high.", "Gehäuse 290 mm tief mit eingerechneten Türen, 1,56 m hoch."),
      ("Head and casing are one shape.", "Kopf und Gehäuse sind eine Form."),
      ("Doors, display, every trace of use.", "Türen, Anzeige, jede Gebrauchsspur.")],
     [("A soft casing, a neutral head, a 50 mm proud shadow-blue plate on the face away from the light, the foundation with skirt.", "Ein weiches Gehäuse, ein neutraler Kopf, eine 50 mm vorstehende Platte in Schattenblau auf der lichtabgewandten Fläche, das Fundament mit Saum."),
      ("Casing 290 by 360 mm, head 70 mm.", "Gehäuse 290 auf 360 mm, Kopf 70 mm."),
      ("The door bones carry nothing, as in the realistic model.", "Die Türknochen tragen nichts, wie im realistischen Modell."),
      ("Doors, display, ground wash.", "Türen, Anzeige, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, {})
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
