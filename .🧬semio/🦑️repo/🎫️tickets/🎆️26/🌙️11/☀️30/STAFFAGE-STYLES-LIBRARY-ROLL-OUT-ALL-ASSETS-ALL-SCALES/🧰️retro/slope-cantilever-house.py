"""⛰️ Slope cantilever house in retro: a sand-ochre box with bold irregular upright ribs shooting 10 m out over a mustard hill, petrol roofs, a few chosen windows, glazed loggia, the swing over the forecourt, the infinity pool, and the one burnt-orange pipe that sweeps from the slope up to the soffit in a quarter of an ellipse."""
import math
import sys

from retro_h_house import House, decisions

SLUG = "slope-cantilever-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the ribbed house on the slope, every terrain cut, wall, rib field, window, the swing and the one pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des gerippten Hauses am Hang, jeder Geländeschnitt, jede Wand, jedes Rippenfeld, Fenster, die Schaukel und das eine Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO = "site", "house"
    skin = dict(sw="cream", mat="skin", role="detail")
    hill = dict(sw="mustard", mat="lawn", role3="ground")
    stone = dict(sw="cream", mat="concrete", role="detail", role3="ground")
    paved = dict(sw="cream", mat="paving", role="detail", role3="ground")
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views
    grade = lambda x: 0.75 - 0.25 * x

    # ── the hill, 25 % falling ahead, cut where the house is dug in; dark soil shows on the four cut faces ──
    h.side("hill-uphill", S, [(-11, -3.85), (-8, -3.85), (-8, 2.75), (-11, 3.4)], -7, 15.6, **hill)
    h.side("hill-west", S, [(-8, -3.85), (0, -3.85), (0, 0.75), (-8, 2.75)], -7, -3, views=seen("elevation", "plan"), **hill)
    h.side("hill-east", S, [(-8, -3.85), (0, -3.85), (0, 0.75), (-8, 2.75)], 12, 15.6, views=seen("plan"), **hill)
    if L >= 1:
        h.box("hill-under", S, (-8, 0), (-3.85, -3.35), (-3, 12), dark, "soil", role3="ground", views=())
    h.box("terrace", S, (0, 6), (-3.85, 0.0), (-5.6, 14.6 if L else 15.6), views=("elevation", "front", "plan") if L else ("elevation", "plan"), **hill)
    h.side("hill-beside-west", S, [(0, -3.85), (6, -3.85), (6, -0.75), (3.6, -0.15), (3.6, 0), (2.4, 0), (2.4, 0.15), (0, 0.75)], -7, -5.6, views=seen("elevation", "plan"), **hill)
    if L >= 1:
        h.side("hill-beside-east", S, [(0, -3.85), (6, -3.85), (6, -0.75), (0, 0.75)], 14.6, 15.6, views=seen("plan"), **hill)
    h.side("hill-downhill", S, [(6, -3.85), (14, -3.85), (14, -2.75), (6, -0.75)], -7, 15.6, **hill)
    turf = {3: 0.35, 2: 0.4, 1: 0.5, 0: 0.7}[L]
    cut = [(-11, -3.85), (14, -3.85), (14, -2.75 - turf), (-11, 3.4 - turf)]
    h.side("cut-west", S, cut, -7.03, -7, dark, "soil", role3="ground", views=("elevation",))
    h.again("cut-west", 2, (0, 0, 22.63))
    h.box("cut-downhill", S, (14, 14.03), (-3.85, -2.75 - turf), (-7, 15.6), dark, "soil", role3="ground", views=("front",))
    h.box("cut-uphill", S, (-11.03, -11), (-3.85, 3.4 - turf), (-7, 15.6), dark, "soil", role3="ground", views=())

    # ── garden walls and paving round the forecourt ──
    if L >= 1:
        h.box("garden-wall-west", S, (0, 0.25), (0.0, 0.9), (-5.6, -3), **stone)
        h.box("garden-wall-east", S, (0, 0.25), (0.0, 0.9), (12, 14.6), views=seen("front", "plan"), **stone)
    if L >= 2:
        h.side("side-wall-west", S, [(0.25, 0), (2.4, 0), (2.4, 0.32), (0.25, 0.9)], -5.6, -5.35, views=seen("elevation", "plan"), **stone)
        h.side("side-wall-east", S, [(0.25, 0), (5.75, 0), (3.0, 0.16), (0.25, 0.9)], 14.35, 14.6, views=seen("plan"), **stone)
    h.plate("paving", S, [(2.4, -7), (2.4, -3), (0, -3), (0, 12), (0.25, 12), (0.25, 13.75), (5.75, 13.75), (5.75, 11.25), (2.5, 11.25), (2.5, 3.75), (5.75, 3.75), (5.75, 3), (3.6, 3), (3.6, -3.8), (5.75, -3.8), (5.75, -5), (3.6, -5), (3.6, -7)], 0.0, 0.03, layer=1, **paved)
    h.box("terrace-wall", S, (5.75, 6.0), (-1.2, 0.0 if L >= 1 else 0.05), (-5.6, 14.6), views=("elevation", "front", "plan") if L else ("elevation", "front"), **stone)
    if L >= 1:
        n = {3: 10, 2: 5, 1: 3}[L]
        steps = [q for k in range(n) for q in ((6 + k * 3.52 / n, -0.15 - k * 1.45 / n), (6 + (k + 1) * 3.52 / n, -0.15 - k * 1.45 / n))]
        h.side("garden-steps", S, steps + [(9.52, -1.6), (10.52, -1.6), (10.52, -2.33), (6, -1.2)], -5.0, -3.8, layer=2, **stone)
        h.plate("lower-path", S, [(9.52, -3.8), (9.52, 4), (9.02, 4), (9.02, 7), (11.02, 7), (11.02, 4), (10.52, 4), (10.52, -3.8)], -2.1, -1.6, layer=2, **paved)
    if L >= 1:
        h.side("steps-rail", S, [(5.8, 0.98), (9.82, -0.95), (9.82, -0.87), (5.8, 1.06)], -5.0, -4.93, sw=dark, mat="steel", layer=3)
    if L == 3:
        for i, (x, y0, y1) in enumerate(((5.88, 0.0, 0.98), (7.76, -1.0, 0.07), (9.74, -1.71, -0.89))):
            h.box(f"steps-rail-post-{i + 1}", S, (x - 0.03, x + 0.03), (y0, y1), (-4.99, -4.94), dark, "steel", layer=3)

    # ── infinity pool on the terrace edge, its trough below the weir ──
    if L >= 1:
        h.plate("pool-coping", S, [(2.5, 3.75), (6, 3.75), (6, 4), (2.75, 4), (2.75, 11), (6, 11), (6, 11.25), (2.5, 11.25)], 0.0, 0.08, views=seen("plan"), **stone)
    h.box("pool-water", "pool-water", (2.75, 6.0), (0.0, 0.05), (4.0, 11.0), "teal", "water", role="glazing", role3="ground", layer=1)
    if L >= 2:
        h.box("pool-weir", "pool-water", (6.0, 6.03), (-0.75, 0.05), (4.0, 11.0), "teal-flat", "water", role="glazing", role3="ground", views=("front",))
        h.box("pool-trough", S, (6.0, 6.5), (-1.25, -0.75), (3.75, 11.25), layer=2, **stone)
        for i, (x, z) in enumerate(((3.3, 5.0), (4.6, 7.4), (3.5, 9.2))[: 3 if L == 3 else 1]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.22, z + 0.6), (x, z + 1.2), (x + 0.09, z + 0.6)], "cream", "pool-water")

    # ── the night box: two bridge walls in one cut from the hill to the tip, end walls, soffit; the living bar across the hill ──
    bridge = [(-8, -3.35), (0, -3.35), (0, 2.89), (10, 2.89), (10, 6.65), (-8, 6.65)]
    h.side("wall-west", HO, bridge, -3.0, -2.6, layer={"plan": 3}, **skin)
    h.side("wall-east", HO, bridge, 2.6, 3.0, views=("front", "plan"), layer={"plan": 3}, **skin)
    h.box("wall-north", HO, (-8, -7.6), (-3.35, 6.65), (-2.6, 2.6), views=("plan",), **skin)
    h.box("wall-entrance", HO, (-0.4, 0), (-0.25, 2.89), (-2.6, 2.6), views=("front",), **skin)
    h.box("soffit", HO, (0, 10), (2.89, 3.35), (-2.6, 2.6), views=("front",), **skin)
    h.box("fascia-tip", HO, (9.69, 10), (6.05, 6.65), (-2.6, 2.6), views=("front", "plan"), layer={"plan": 3}, **skin)
    h.box("wall-bar-north", HO, (-8, -7.6), (-0.25, 3.7), (3.0, 11.6), views=("plan",), **skin)
    h.box("wall-bar-south", HO, (-0.4, 0), (-0.25, 3.7), (3.0, 11.6), views=("front", "plan"), **skin)
    h.box("wall-bar-end", HO, (-8, 0), (-0.25, 3.7), (11.6, 12.0), views=("front", "plan"), **skin)
    h.box("roof-bar", HO, (-7.6, -0.4), (2.95, 3.4), (3.0, 11.6), "teal", "roof-gravel", views=("plan",))
    h.box("roof-box", HO, (-7.6, 9.69), (6.05, 6.5), (-2.6, 2.6), "teal", "roof-gravel", views=("plan",))
    if L >= 2:
        h.box("rooflight", HO, (-6.17, -4.73), (3.4, 3.7), (3.88, 6.52), "cream", "glass", role="detail", views=("plan",))
    if L == 3:
        strip = lambda x0, x1: [(x0, grade(x0) - 0.1), (x1, grade(x1) - 0.1), (x1, grade(x1) + 0.03), (x0, grade(x0) + 0.03)]
        gravel = dict(sw="cream", mat="gravel", role="detail", role3="ground", views=("plan",), layer=1)
        h.side("gravel-west", S, strip(-8.4, 0), -3.4, -3.0, **gravel)
        h.side("gravel-east", S, strip(-8.4, 0), 12.0, 12.4, **gravel)
        h.side("gravel-north", S, strip(-8.4, -8.0), -3.0, 12.0, **gravel)
        h.box("swing-gravel", S, (3.6, 5.75), (0.0, 0.02), (-1.35, 3.0), "cream", "gravel", role="detail", role3="ground", hatch="shade", views=("plan",))
        h.box("pipe-plate", S, (12.5, 13.1), (-2.25, -2.21), (-2.1, -1.5), dark, "steel", layer=3)
        h.plate("coping-box", HO, [(-8, -3), (10, -3), (10, 3), (-8, 3)], 6.65, 6.7, dark, "aluminium", layer=1, holes=[[(-7.88, -2.88), (9.88, -2.88), (9.88, 2.88), (-7.88, 2.88)]])
        h.plate("coping-bar", HO, [(-8, 3), (-8, 12), (0, 12), (0, 3), (-0.12, 3), (-0.12, 11.88), (-7.88, 11.88), (-7.88, 3)], 3.7, 3.75, dark, "aluminium", layer=1)

    # ── the one facade: bold upright ribs in an irregular beat, one comb per wall ──
    beat = {3: ((0.2, 0.16), (0.34, 0.12), (0.16, 0.26), (0.28, 0.14), (0.42, 0.2), (0.18, 0.12), (0.26, 0.3), (0.36, 0.14)),
            2: ((0.26, 0.24), (0.46, 0.18), (0.24, 0.36), (0.4, 0.2), (0.56, 0.28), (0.3, 0.18)),
            1: ((0.38, 0.4), (0.62, 0.28), (0.4, 0.5), (0.56, 0.3)),
            0: ((0.8, 0.7), (1.1, 0.5), (0.7, 0.8))}[L]
    rib = dict(beat=beat, sw="mustard-flat", spine={3: 0.12, 2: 0.16, 1: 0.24, 0: 0.4}[L], t={3: 0.03, 2: 0.03, 1: 0.05, 0: 0.08}[L])
    opened = lambda low, *holes: lambda a0, a1: max([low] + [head for z0, z1, head in holes if a1 > z0 and a0 < z1])
    h.ribs("ribs-west", HO, (-3.0, -1, "z"), (-8, 10), 6.6, lambda a0, a1: 2.89 if a1 > 0 else grade(a1) - 0.1, **rib)
    h.ribs("ribs-east", HO, (3.0, 1, "z"), (-7.95, 10), 6.6, lambda a0, a1: 2.89 if a0 > 0 else 3.75, **rib)
    if L >= 1:
        h.ribs("ribs-north", HO, (-8.0, -1, "x"), (-3, 3), 6.6, 2.7, **rib)
    h.ribs("ribs-bar-south", HO, (0.0, 1, "x"), (3.0, 12.0), 3.65, opened(0.0, (3.25, 6.8, 2.65), (7.2, 11.2, 2.65)), **rib)
    if L >= 2:
        h.ribs("ribs-bar-north", HO, (-8.0, -1, "x"), (3.0, 12.0), 3.65, 2.7, **rib)
        h.ribs("ribs-bar-end", HO, (12.0, 1, "z"), (-8, 0), 3.65, lambda a0, a1: grade(a1) - 0.1, **rib)
        h.ribs("ribs-entrance", HO, (0.0, 1, "x"), (-3.0, 3.0), 2.89, opened(0.0, (-1.2, 1.3, 2.6)), **rib)

    # ── the chosen windows of the bridge walls: bath, two for the corridor, desk, bed, armchair, loggia; children, bath, bed, armchair, loggia ──
    west, east, front, back = (-3.0, -1, "z"), (3.0, 1, "z"), (0.0, 1, "x"), (-8.0, -1, "x")
    grow = {3: 0.03, 2: 0.05, 1: 0.12, 0: 0.2}[L]
    chosen = [("bath", west, -7.2, -6.8, 4.75, 5.15), ("corridor-1", west, -4.75, -4.35, 4.55, 5.15), ("corridor-2", west, -3.25, -2.85, 4.55, 5.15), ("desk", west, 1.35, 1.75, 4.75, 5.15), ("bed-west", west, 4.15, 4.55, 4.75, 5.15), ("armchair-west", west, 6.3, 6.9, 4.15, 4.75), ("loggia-west", west, 8.5, 9.1, 4.15, 4.75),
              ("child-1", east, -5.8, -4.6, 4.25, 5.45), ("child-2", east, -2.8, -1.6, 4.25, 5.45), ("master-bath", east, 2.2, 2.6, 4.75, 5.15), ("bed-east", east, 4.0, 4.6, 4.25, 4.65), ("armchair-east", east, 6.3, 6.9, 4.15, 4.75), ("loggia-east", east, 8.5, 9.1, 4.15, 4.75)]
    for id, face, a0, a1, y0, y1 in chosen:
        if L == 0 and id in ("corridor-2", "bed-west", "child-2", "master-bath", "bed-east", "armchair-east"):
            continue
        g = 0 if a1 - a0 > 1 else grow
        h.pane(f"window-{id}", HO, face, a0 - g, a1 + g, y0 - g, y1 + g, frame=0.06, framed=L == 3)

    # ── the lamp-lit rooms behind the openings: a burnt-orange heart per storey, a cream floor on the ground ──
    h.room("room-lower", HO, [(-6.7, -1.7), (-1.3, -1.7), (-1.3, 10.8), (-6.7, 10.8)], 0.0, 2.9, "burnt-orange-flat", "drywall", floor=([(-7.6, -2.6), (-0.4, -2.6), (-0.4, 11.6), (-7.6, 11.6)], -0.25, 0.12, "cream", "screed") if L >= 2 else None)
    h.room("room-upper", HO, [(-7.3, -2.36), (7.0, -2.36), (7.0, 2.36), (-7.3, 2.36)], 3.35, 6.05, "burnt-orange-flat", "drywall", views=("front",), drawn=[(-6.7, -2.6), (7.0, -2.6), (7.0, 2.6), (-6.7, 2.6)])

    # ── panes of the ground floor ──
    h.pane("glazing-living", HO, front, 7.2, 11.2, 0.15, 2.55, big=True)
    h.pane("glazing-dining", HO, front, 3.25, 6.8, 0.15, 2.55, big=True)
    if L >= 1:
        h.pane("window-entrance", HO, front, -1.2, -0.1, 0.15, 2.55, big=True)
    h.pane("door-entrance", HO, front, 0.2, 1.3, 0.15, 2.55, sw="burnt-orange-flat", mat="oak")
    if L >= 2:
        h.pane("window-shower", HO, back, -1.9, -1.1, 4.75, 5.75)
        h.pane("window-living-east", HO, (12.0, 1, "z"), -3.4, -1.0, 1.55, 2.55, big=True)
        h.box("roof-guard", HO, (-7.96, -7.96 + glass), (3.73, 4.3), (3.0, 11.94), "teal-flat", "safety-glass", role="detail", views=("front",))

    # ── glass front behind the loggia: two fixed panes, two sliding panels, glass railing ──
    t = 0.05 if L >= 1 else 0.08
    if L >= 1:
        h.box("glass-front-west", HO, (7.6 - t, 7.6), (3.35, 6.05), (-2.6, -1.3), "teal-flat", "glass", role="glazing", views=("front",))
        h.box("glass-front-east", HO, (7.6 - t, 7.6), (3.35, 6.05), (1.3, 2.6), "teal-flat", "glass", role="glazing", views=("front",))
    half = 1.3 if L >= 1 else 2.6
    h.box("glass-panel-west", "glazing-panel-west", (7.52 - t, 7.52), (3.35, 6.05), (-half, 0), "teal-flat", "glass", role="glazing", views=("front",))
    h.box("glass-panel-east", "glazing-panel-east", (7.52 - t, 7.52), (3.35, 6.05), (0, half), "teal-flat", "glass", role="glazing", views=("front",))
    if L == 3:
        for i, z in enumerate((-1.3, 0.0, 1.3)):
            h.box(f"glass-fin-{i + 1}", HO, (7.6, 7.65), (3.35, 6.05), (z - 0.03, z + 0.03), dark, "frame", views=("front",))
    h.box("loggia-railing", HO, (9.9 - glass, 9.9), (3.35, 4.45), (-2.6, 2.6), "mustard-flat", "safety-glass", role="detail", views=("front",))

    # ── swing under the soffit on the axis of the box, swinging across the slope ──
    rope = (0.08, 0.05, 0.03, 0.03)[L]
    seat = (0.1, 0.07, 0.05, 0.05)[L]
    if L >= 1:
        h.box("swing-rope-a", "swing-seat", (4.92 - rope / 2, 4.92 + rope / 2), (0.5 + seat, 2.89), (-rope / 2, rope / 2), dark, "rope", views=seen("elevation", "front"))
        h.box("swing-rope-b", "swing-seat", (4.48 - rope / 2, 4.48 + rope / 2), (0.5 + seat, 2.89), (-rope / 2, rope / 2), dark, "rope", views=seen("elevation", "front"))
    else:
        h.box("swing-ropes", "swing-seat", (4.45, 4.95), (0.6, 2.89), (-0.04, 0.04), dark, "rope", views=("front", "elevation"))
    h.box("swing-seat", "swing-seat", (4.42, 4.98), (0.5, 0.5 + seat), (-0.12, 0.12), "burnt-orange-flat", "oak", views=seen("elevation", "front"))

    # ── the one pipe: plumb out of its footing, one quarter of an ellipse, level under the soffit at the tip ──
    n = {3: 20, 2: 14, 1: 10, 0: 6}[L]
    line = [(9.3 + 3.5 * math.cos(math.pi / 2 * k / n), -2.31 + 5.03 * math.sin(math.pi / 2 * k / n), -1.8) for k in range(n + 1)] + [(8.9, 2.72, -1.8)]
    h.tube("pipe", "pipe", line, (0.2, 0.16, 0.15, 0.15)[L], "burnt-orange-flat", "red-steel", layer=4)
    if L >= 1:
        h.box("pipe-footing", S, (12.35, 13.25), (-3.0, -2.25), (-2.25, -1.35), layer=2, **stone)
    if L == 3:
        h.box("pipe-head", HO, (8.75, 9.8), (2.81, 2.89), (-2.0, -1.6), dark, "steel", views=("elevation", "front"))

    # ── glints of the print ──
    if L >= 2:
        h.mark("front", "glint-living", HO, [(8.3, 2.4), (9.1, 2.4), (7.4, 0.6), (7.4, 1.5)], "cream", "glazing-living")
        h.mark("front", "glint-dining", HO, [(4.2, 2.4), (4.9, 2.4), (3.45, 0.8), (3.45, 1.6)], "cream", "glazing-dining")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of house and hill; the ribs are 120 to 300 mm wide, about twice their true width, the pipe is drawn 300 mm thick.", "Wahre Masse von Haus und Hang; die Rippen sind 120 bis 300 mm breit, etwa doppelt so breit wie wahr, das Rohr ist 300 mm stark gezeichnet."),
        2: ("As 1:50; ribs 180 to 360 mm wide.", "Wie 1:50; Rippen 180 bis 360 mm breit."),
        1: ("As 1:100; ribs 280 to 500 mm wide, small windows enlarged to 0.64 to 0.84 m, swing ropes and rail glass 50 mm thick.", "Wie 1:100; Rippen 280 bis 500 mm breit, kleine Fenster auf 0,64 bis 0,84 m vergrössert, Schaukelseile und Geländerglas 50 mm stark."),
        0: ("As 1:200; ribs 500 to 800 mm wide, small windows 0.8 to 1.0 m, the pipe 400 mm thick, thin parts at least 80 mm.", "Wie 1:200; Rippen 500 bis 800 mm breit, kleine Fenster 0,8 bis 1,0 m, das Rohr 400 mm stark, dünne Teile mindestens 80 mm."),
    }[L]
    simplified = {
        3: ("Each ribbed wall is a cream cut with one mustard comb of irregular upright ribs pasted on, so that the two inks read as sand ochre; the bridge walls run in one piece from the hill to the tip; the hill is mustard turf over dark cut faces.", "Jede gerippte Wand ist ein cremefarbener Schnitt mit einem aufgeklebten senfgelben Kamm aus unregelmässigen stehenden Rippen, sodass die zwei Farben als Sandocker wirken; die Wandscheiben laufen in einem Stück vom Hang bis zur Spitze; der Hang ist senfgelbe Grasnarbe über dunklen Schnittflächen."),
        2: ("Against 1:50: fewer and wider ribs, five garden steps instead of ten, one water glint instead of three, the gravel strips, the small window frames, the fins of the loggia glass and the posts of the garden rail are gone.", "Gegenüber 1:50: weniger und breitere Rippen, fünf statt zehn Gartenstufen, ein statt drei Wasserglanzlichter, Kiesstreifen, Rahmen der kleinen Fenster, Pfosten des Loggiaglases und des Gartengeländers entfallen."),
        1: ("Against 1:100: ribs wider again, frames merge into their panes, three garden steps.", "Gegenüber 1:100: nochmals breitere Rippen, Rahmen gehen in den Scheiben auf, drei Gartenstufen."),
        0: ("Against 1:200: the ribs are few broad stripes, seven windows of the bridge walls stand for thirteen, the loggia front is two panels, the swing hangs on one broad band.", "Gegenüber 1:200: die Rippen sind wenige breite Streifen, sieben Fenster der Wandscheiben stehen für dreizehn, die Loggiafront ist zwei Flügel, die Schaukel hängt an einem breiten Band."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a burnt-orange, lamp-lit heart), cellar, layers of the walls, bolts of the pipe foot, floor of the trough.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem gebranntorangen, erleuchteten Kern endet), Keller, Wandschichten, Schrauben des Rohrfusses, Boden der Rinne."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the side walls of the garden, the trough and weir of the pool, the rooflight, the bath and east window of the ends, the roof guard, the ribs of the uphill side of the bar, all glints.", "Wie 1:100, dazu die Seitenmauern des Gartens, Rinne und Überlauf des Beckens, das Oberlicht, das Bad- und das Ostfenster der Stirnseiten, das Dachgeländer, die Rippen der Bergseite des Riegels, alle Glanzlichter."),
        0: ("As 1:200, and the garden walls, the garden steps with the lower path, the pool frame, the sidelight of the entrance, the ribs of the entrance, of the uphill side and of the end of the bar, the footing of the pipe.", "Wie 1:200, dazu die Gartenmauern, die Gartentreppe mit dem unteren Weg, der Beckenrand, das Seitenlicht des Eingangs, die Rippen des Eingangs, der Bergseite und der Stirn des Riegels, das Fundament des Rohrs."),
    }[L]
    d = decisions(
        (f"Retro {en}: a box of sand-ochre concrete with bold irregular upright ribs shooting 10 m out over the falling hill as two bridge walls with a few small windows, each placed for the room behind it, the living bar dug in across the slope, a glazed loggia, the entrance and the swing in the shade under the flight, the infinity pool, and one burnt-orange pipe that rises plumb from the slope and sweeps up to the soffit.", f"Retro-{de}: ein Kasten aus sandockerfarbenem Beton mit kräftigen unregelmässigen stehenden Rippen schiesst 10 m über den fallenden Hang hinaus, als zwei Wandscheiben mit wenigen kleinen Fenstern, jedes für den Raum dahinter gesetzt, der Wohnriegel quer in den Hang gegraben, eine verglaste Loggia, Eingang und Schaukel im Schatten unter dem Flug, das Überlaufbecken und ein gebranntoranges Rohr, das lotrecht aus dem Hang steigt und zur Untersicht hinaufschwingt."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
