"""🏊 Courtyard pool house in retro: an ivory U round a stepped burnt-orange veranda and an L of teal water, tall honeycomb rings printed on every wall, petrol roof, the east arm flying 4 m over the pool on two bridge walls, and the one burnt-orange pipe that runs round the roof terrace and comes down on both sides of its gate."""
import sys

from retro_h_house import House, bent, decisions, hexagon, lattice, soft

SLUG = "courtyard-pool-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the ivory courtyard house, every wall, chosen window, honeycomb field, the stepped veranda, the pool and the one pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des elfenbeinfarbenen Hofhauses, jede Wand, jedes gewählte Fenster, jedes Wabenfeld, die gestufte Veranda, das Becken und das eine Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO, C = "site", "house", "east-cantilever"
    skin = dict(sw="cream", mat="skin", role="detail")
    ground = dict(sw="cream", role="detail", role3="ground")
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views

    # ── plot with television-screen corners, path, court paving, pool ──
    plot = soft(-7, 26, -16.75, 16.75, 2.4, n=(2, 3, 4, 5)[L])
    h.plate("soil", S, plot, -2.9, -0.35, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.35, 0.0, "mustard", "lawn", role3="ground")
    if L >= 1:
        h.box("path", S, (-7, 0), (0.0, 0.03), (-1, 1), mat="paving", views=seen("plan"), **ground)
    if L >= 1:
        h.plate("gravel", S, [(-0.4, -12.15), (16.9, -12.15), (16.9, -7.75), (-0.4, -7.75)], 0.0, 0.02, mat="gravel", views=seen("plan"), **ground)
        h.box("breakfast-paving", S, (2.1, 10.7), (0.0, 0.03), (11.25, 15.27), mat="paving", views=seen("plan"), **ground)
    h.plate("court-paving", S, [(7.5, -7.75), (21, -7.75), (21, 11.75), (7.5, 11.75)], 0.0, 0.03, mat="paving", views=seen("plan"), **ground)
    water = [(11.9, -1.4), (19.9, -1.4), (19.9, 10.45), (17.2, 10.45), (17.2, 1.4), (11.9, 1.4)]
    if L >= 2:
        h.plate("pool-coping", S, [(11.6, -1.7), (20.2, -1.7), (20.2, 10.75), (16.9, 10.75), (16.9, 1.7), (11.6, 1.7)], 0.03, 0.08, dark if L == 3 else "cream", "stone", role="detail", role3="ground")
    h.plate("pool-water", "pool-water", water, 0.03, 0.1, "teal", "water", role="glazing", role3="ground", layer=1)
    if L >= 2:
        for i, (x, z) in enumerate(((13.6, -0.3), (16.0, 0.6), (17.9, 5.0))[: 3 if L == 3 else 1]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")

    if L == 3:
        for i in range(3):
            h.mark("plan", f"pool-step-{i + 1}", "pool-water", [(12.18 + 0.3 * i, -1.4), (12.24 + 0.3 * i, -1.4), (12.24 + 0.3 * i, 1.4), (12.18 + 0.3 * i, 1.4)], "cream", "pool-water")
            h.mark("plan", f"path-joint-{i + 1}", S, [(-6.0 + 1.05 * i, -1), (-5.94 + 1.05 * i, -1), (-5.94 + 1.05 * i, 1), (-6.0 + 1.05 * i, 1)], "mustard-flat", "path")

    # ── stepped veranda along the three inner faces, breakfast deck on the east side ──
    ring = lambda b: [(7.5, -5.75), (16.5, -5.75), (16.5, -5.75 + b), (7.5 + b, -5.75 + b), (7.5 + b, 5.75 - b), (16.5, 5.75 - b), (16.5, 5.75), (7.5, 5.75)]
    h.plate("veranda", S, ring(2.0 if L else 3.12), 0.68 if L >= 2 else 0.0, 0.87, "burnt-orange", "larch", layer=5, **({"hatch": "rule"} if L == 3 else {}))
    steps = {3: ((2.28, 0.7), (2.56, 0.52), (2.84, 0.35), (3.12, 0.17)), 2: ((2.56, 0.6), (3.12, 0.3)), 1: ((3.12, 0.44),), 0: ()}[L]
    for i, (b, top) in enumerate(steps):
        h.plate(f"veranda-step-{i + 1}", S, ring(b), 0.0, top, dark if L >= 2 and i % 2 == 0 else "burnt-orange-flat", "larch", layer={"plan": 4 - i, "front": 6 + i, "elevation": 0})
    h.box("breakfast-deck", S, (3.5, 9.3), (0.0, 0.87), (11.25, 13.87), "burnt-orange-flat", "larch", views=seen("front", "plan") if L else ("plan",), layer=5)
    for i, (b, top) in enumerate(steps):
        k = b - 2.0
        h.plate(f"breakfast-step-{i + 1}", S, [(3.5 - k, 11.25), (9.3, 11.25), (9.3, 12.3), (9.3 + k, 12.3), (9.3 + k, 13.87 + k), (3.5 - k, 13.87 + k)], 0.0, top, dark if L >= 2 and i % 2 == 0 else "burnt-orange-flat", "larch", views=seen("front", "plan"), layer=4 - i)

    # ── the U: dark plinth, every wall one cut with its parapet ──
    if L >= 1:
        h.plate("plinth", HO, [(0.03, -11.72), (16.47, -11.72), (16.47, -5.78), (7.47, -5.78), (7.47, 5.78), (16.47, 5.78), (16.47, 11.22), (0.03, 11.22)], 0.0, 0.4, dark, "skin", views=("elevation", "front"), layer={"elevation": 9})
    h.plate("cellar", HO, [(0.03, -11.72), (16.47, -11.72), (16.47, -5.78), (7.47, -5.78), (7.47, -0.78), (0.03, -0.78)], -2.4, 0.0, dark, "concrete", views=())
    low = 0.4 if L >= 1 else 0.0
    h.box("wall-north", HO, (0, 0.4), (low, 4.45), (-11.35, 10.85), views=("plan",), **skin)
    h.box("wall-west", HO, (0, 16.5), (low, 4.45), (-11.75, -11.35), views=seen("elevation", "plan"), **skin)
    h.cross("wall-west-arm", HO, [(-11.35, low), (-5.75, low), (-5.75, 3.64), (-3.75, 3.64), (-3.75, 4.45), (-11.35, 4.45)], 16.1, 16.5, views=("front", "plan"), layer={"plan": 6}, **skin)
    h.box("wall-west-court", HO, (7.5, 16.1), (low, 3.64), (-6.15, -5.75), views=(), **skin)
    h.box("wall-bar-court", HO, (7.1, 7.5), (low, 3.64), (-6.15, 6.15), views=("front",), **skin)
    h.side("wall-east-court", HO, [(7.5, low), (16.5, low), (16.5, 0.34), (20.5, 0.34), (20.5, 4.45), (11.3, 4.45), (11.3, 3.64), (7.5, 3.64)], 5.75, 6.15, layer={"plan": 6}, **skin)
    h.side("wall-east", HO, [(0, low), (16.5, low), (16.5, 0.34), (20.5, 0.34), (20.5, 4.45), (14.99, 4.45), (14.99, 4.15), (13.99, 4.15), (13.99, 4.45), (0, 4.45)], 10.85, 11.25, views=("front", "plan"), **skin)
    h.box("cantilever-floor", HO, (16.1, 20.5), (0.34, 0.9), (6.15, 10.85), views=("front",), **skin)
    h.box("tip-lintel", HO, (20.1, 20.5), (3.7, 4.45), (6.15, 10.85), views=("front", "plan"), **skin)
    h.plate("canopy-edge", HO, [(9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (16.1, 5.75), (16.1, 4.15), (9.1, 4.15), (9.1, -4.15), (16.1, -4.15), (16.1, -3.75)], 3.64, 4.45, views=("front", "plan"), **skin)
    if L >= 1:
        h.plate("canopy-soffit", HO, [(7.5, -5.75), (16.1, -5.75), (16.1, -4.15), (9.1, -4.15), (9.1, 4.15), (16.1, 4.15), (16.1, 5.75), (7.5, 5.75)], 3.64, 3.7, views=(), **skin)
    h.plate("roof", HO, [(0.4, -11.35), (16.1, -11.35), (16.1, -4.15), (9.1, -4.15), (9.1, 4.15), (16.1, 4.15), (16.1, 5.75), (11.3, 5.75), (11.3, 10.85), (0.4, 10.85)], 3.7, 4.15, "teal", "roof-gravel", views=("plan",), layer=7)
    h.box("terrace", HO, (11.7 if L else 11.3, 20.1), (3.7, 4.2), (6.15, 10.85), "mustard-flat", "larch", views=("plan",))
    if L >= 1:
        h.box("terrace-kerb", HO, (11.3, 11.7), (3.7, 4.45), (6.15, 10.85), "cream", "concrete", role="detail", views=("plan",))
    if L == 3:
        rim = [(0, -11.75), (16.5, -11.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (20.5, 5.75), (20.5, 11.25), (14.99, 11.25), (14.99, 11.13), (20.38, 11.13), (20.38, 5.87), (16.38, 5.87), (16.38, 3.87), (9.38, 3.87), (9.38, -3.87), (16.38, -3.87), (16.38, -11.63), (0.12, -11.63), (0.12, 11.13), (13.99, 11.13), (13.99, 11.25), (0, 11.25)]
        h.plate("coping", HO, rim, 4.45, 4.5, dark, "aluminium", layer=7)

    # ── the honeycomb: tall rings in staggered rows, whole figures only ──
    if L >= 1:
        w, tall, flank, line, pitch, rows = {3: (0.5, 0.86, 0.43, 0.07, 0.59, (1.12, 1.82, 2.52, 3.22, 3.92)), 2: (0.64, 1.05, 0.52, 0.09, 0.76, (1.38, 2.22, 3.06, 3.9)), 1: (0.86, 1.36, 0.68, 0.14, 1.04, (1.45, 2.6, 3.75))}[L]
        cell, inner = hexagon(w, tall, flank), hexagon(w - 2 * line, tall - 2.6 * line, flank - 0.3 * line)
        north, west, arm, court, tip, east = (0.0, -1, "x"), (-11.75, -1, "z"), (16.5, 1, "x"), (5.75, -1, "z"), (7.5, 1, "x"), (11.25, 1, "z")
        fields = [
            ("north", north, -9.25, (-11.7, 11.2), [(-7.15, -6.35, 0.9, 3.3), (-5.55, -2.75, 1.85, 3.3), (-1.2, 1.2, 0, 3.7), (1.95, 2.75, 2.4, 3.3), (4.35, 9.95, 1.85, 3.3)]),
            ("west", west, 13.9, (0.05, 16.45), [(1.1, 2.7, 1.8, 3.3), (4.8, 6.4, 1.8, 3.3), (7.55, 8.95, 2.4, 3.3), (9.95, 11.35, 2.4, 3.3)]),
            ("arm", arm, -8.55, (-11.35, -5.8), [(-10.65, -6.85, 0.9, 3.3)]),
            ("court", court, 18.5, (16.55, 20.45), [(18.15, 18.75, 1.7, 2.3), (19.45, 19.85, 2.2, 2.8)]),
            ("east", east, 14.5 if L == 3 else 16.7, (0.05, 20.45), [(1.0, 3.0, 1.8, 3.3), (2.4, 10.5, 0, 0.9), (4.05, 6.65, 0.9, 3.3), (7.3, 9.1, 0.9, 3.3), (9.3, 15.55, 0, 4.45), (18.45, 19.05, 1.7, 2.3)]),
        ]
        for id, face, axis, span, keep in fields:
            centres = lattice(cell, axis, pitch, rows, span, keep, gap=0.04)
            if centres:
                h.ornament(f"honeycomb-{id}", HO, face, cell, centres, dark, t=0.02 if L >= 2 else 0.04, hollow=inner)

    # ── the lamp-lit room behind the openings: one mustard heart in the U of the storey, a cream floor round it ──
    inner = [(0.4, -11.35), (16.1, -11.35), (16.1, -6.15), (7.1, -6.15), (7.1, 6.15), (16.1, 6.15), (16.1, 10.85), (0.4, 10.85)]
    h.room("room", HO, [(1.3, -10.4), (15.3, -10.4), (15.3, -7.1), (6.2, -7.1), (6.2, 7.1), (15.6, 7.1), (15.6, 6.5), (16.7, 6.5), (16.7, 10.45), (15.6, 10.45), (15.6, 9.9), (1.3, 9.9)], 0.9, 3.7, "mustard-flat", "plaster", floor=(inner, 0.0, 0.87, "cream", "screed") if L == 3 else None, views=("front",), drawn=[(0.4, -11.35), (16.7, -11.35), (16.7, 10.85), (0.4, 10.85)])

    # ── the chosen windows ──
    north, west, arm, west_court, bar, east_court, east = (0.0, -1, "x"), (-11.75, -1, "z"), (16.5, 1, "x"), (-5.75, 1, "z"), (7.5, 1, "x"), (5.75, -1, "z"), (11.25, 1, "z")
    h.pane("window-master", HO, arm, -10.65, -6.85, 0.9, 3.3, big=True)
    for id, a0, a1, y0 in (("child-1", 1.1, 2.7, 1.8), ("child-2", 4.8, 6.4, 1.8), ("bath", 7.55, 8.95, 2.4), ("master-bath", 9.95, 11.35, 2.4)):
        h.pane(f"window-{id}", HO, west, a0, a1, y0, 3.3, framed=L == 3)
    grow = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]
    h.pane("window-loggia-1", HO, east_court, 18.15 - grow, 18.75 + grow, 1.7 - grow, 2.3 + grow, framed=L == 3)
    if L >= 1:
        h.pane("window-loggia-2", HO, east_court, 19.45 - grow, 19.85 + grow, 2.2, 2.8, framed=L == 3)
        h.pane("window-loggia-3", HO, east, 18.45 - grow, 19.05 + grow, 1.7 - grow, 2.3 + grow, framed=L == 3)
        h.pane("window-corridor", HO, north, -7.15, -6.35, 0.9, 3.3, framed=L == 3)
        h.pane("window-dressing", HO, east, 1.0, 3.0, 1.8, 3.3, framed=L == 3)
    h.pane("window-study", HO, north, -5.55, -2.75, 1.85, 3.3, big=True)
    h.pane("window-kitchen", HO, north, 4.35, 9.95, 1.85, 3.3, big=True)
    if L >= 2:
        h.pane("window-pantry", HO, north, 1.95, 2.75, 2.4, 3.3, framed=L == 3)
    h.pane("door-entrance", HO, north, -0.55, 0.55, 0.9, 3.3, sw="burnt-orange-flat", mat="oak")
    h.pane("glass-gallery", HO, west_court, 8.0, 9.5, 0.9, 3.3, big=True, framed=L == 3)
    h.pane("glass-gallery-slider", "gallery-slider", west_court, 9.45, 11.0, 0.9, 3.3, big=True, framed=L == 3, slides=True)
    h.pane("glass-master", HO, west_court, 12.5, 14.0, 0.9, 3.3, big=True, framed=L == 3)
    h.pane("glass-master-slider", "master-slider", west_court, 13.95, 15.5, 0.9, 3.3, big=True, framed=L == 3, slides=True)
    h.pane("glass-link", HO, bar, -5.4, -1.2 if L else 0.0, 0.9, 3.3, big=True)
    h.pane("glass-hall-slider", "hall-slider", bar, -0.05, 1.25, 0.9, 3.3, big=True, slides=True)
    if L >= 1:
        h.pane("glass-hall", HO, bar, -1.2, 0.0, 0.9, 3.3, big=True)
    h.pane("glass-dining", HO, bar, 1.25, 5.3, 0.9, 3.3, big=True)
    h.pane("glass-living", HO, east_court, 8.0, 9.5, 0.9, 3.3, big=True, hidden=True)
    h.pane("glass-living-slider", "living-slider", east_court, 9.45, 11.0, 0.9, 3.3, big=True, slides=True, hidden=True)
    h.pane("glass-lounge", HO, east_court, 12.5, 15.5, 0.9, 3.3, big=True, hidden=True)
    if L >= 1:
        h.pane("glass-breakfast", HO, east, 4.05, 5.35, 0.9, 3.3, big=True)
        h.pane("glass-morning", HO, east, 7.3, 8.2, 0.9, 3.3, big=True)
    h.pane("glass-breakfast-slider", "dining-slider", east, 5.3 if L else 4.05, 6.65, 0.9, 3.3, big=True, slides=True)
    h.pane("glass-morning-slider", "morning-slider", east, 8.15 if L else 7.3, 9.1, 0.9, 3.3, big=True, slides=True)

    # ── loggia at the tip over the water ──
    t = 0.05 if L >= 1 else 0.08
    h.box("loggia-glass", C, (17.4 - t, 17.4), (0.9, 3.7), (6.15, 8.5), "teal-flat", "glass", role="glazing", views=("front",))
    h.box("loggia-glass-slider", "loggia-slider", (17.45, 17.45 + t), (0.9, 3.7), (8.45, 10.85), "teal-flat", "glass", role="glazing", views=("front",))
    if L == 3:
        h.box("loggia-fin", C, (17.45, 17.55), (0.9, 3.7), (8.4, 8.5), dark, "frame", views=("front",))
    if L == 3:
        h.box("loggia-deck", C, (17.55, 20.4), (0.9, 0.93), (6.15, 10.85), "burnt-orange-flat", "larch", views=())
    h.box("loggia-railing", C, (20.44 - glass, 20.44), (0.9, 2.0), (6.15, 10.85), "mustard-flat", "safety-glass", role="detail", views=("front",))

    # ── roof terrace: glass guard and the one pipe with its gate ──
    n = {3: 7, 2: 5, 1: 4, 0: 2}[L]
    around = [(15.09, 4.5, 11.1), (15.09, 5.36, 11.1), (20.35, 5.36, 11.1), (20.35, 5.36, 5.9), (11.45, 5.36, 5.9), (11.45, 5.36, 11.1), (13.89, 5.36, 11.1), (13.89, 4.5, 11.1)]
    h.tube("pipe", HO, bent(around, 0.8, n), (0.11, 0.09, 0.075, 0.07)[L], "burnt-orange-flat", "magenta-steel", layer={"plan": 8, "front": 8, "elevation": 0})
    if L >= 1:
        loop = [(x, z) for x, _, z in bent([(15.9, 0, 11.1), (20.35, 0, 11.1), (20.35, 0, 5.9), (11.45, 0, 5.9), (11.45, 0, 11.1), (13.1, 0, 11.1)], 0.8, n)]
        core = [(x, z) for x, _, z in bent([(15.9, 0, 11.1 - glass), (20.35 - glass, 0, 11.1 - glass), (20.35 - glass, 0, 5.9 + glass), (11.45 + glass, 0, 5.9 + glass), (11.45 + glass, 0, 11.1 - glass), (13.1, 0, 11.1 - glass)], 0.8 - glass, n)]
        h.plate("terrace-guard", HO, loop + core[::-1], 4.5, 5.28, "cream", "safety-glass", role="detail", layer={"plan": 7})

    # ── outer stair up to the terrace ──
    n = {3: 18, 2: 9, 1: 6, 0: 0}[L]
    flight = [q for k in range(n) for q in ((9.3 + k * 4.59 / n, 0.87 + (k + 1) * 3.33 / n), (9.3 + (k + 1) * 4.59 / n, 0.87 + (k + 1) * 3.33 / n))] if n else [(9.5, 1.05), (13.89, 4.2)]
    h.side("stair", HO, [(9.3, 0.0), (9.3, 0.87)] + flight + [(15.54, 4.2), (15.54, 0.0), (15.14, 0.0), (15.14, 3.9), (13.9, 3.9), (9.7, 0.87), (9.7, 0.0)], 11.25, 12.25, "cream", "concrete", role="detail", views=("front", "plan") if L else ("plan",))
    if L >= 1:
        h.side("stair-guard", HO, [(9.3, 0.9), (9.6, 0.87), (13.9, 3.95), (15.54, 3.95), (15.54, 5.25), (13.7, 5.25), (9.3, 2.1)], 12.25, 12.25 + glass, "teal-flat", "safety-glass", role="detail", views=("front", "plan"))

    # ── entrance steps and canopy on the north side, heat pump ──
    n = {3: 5, 2: 3, 1: 2, 0: 0}[L]
    rise = [q for k in range(n) for q in ((-2.7 + k * 1.5 / n, (k + 1) * 0.9 / n), (-2.7 + (k + 1) * 1.5 / n, (k + 1) * 0.9 / n))] if n else [(-1.2, 0.9)]
    h.side("entrance-steps", S, [(-2.7, 0.0)] + rise + [(0, 0.9), (0, 0)], -1, 1, "cream", "concrete", role="detail", views=seen("elevation", "plan"))
    if L >= 1:
        h.box("entrance-canopy", HO, (-1.6, 0), (3.4, 3.62), (-1.2, 1.2), views=seen("elevation", "plan"), **skin)
        h.box("heat-pump", S, (-1, -0.45), (0.0, 0.85), (1.75, 2.95), dark, "appliance", views=seen("plan") if L >= 2 else ())

    # ── glints of the print ──
    if L >= 2:
        h.mark("front", "glint-master", HO, [(-9.6, 3.15), (-8.8, 3.15), (-10.5, 1.3), (-10.5, 2.2)], "cream", "window-master")
        h.mark("front", "glint-dining", HO, [(2.3, 3.15), (3.1, 3.15), (1.4, 1.3), (1.4, 2.2)], "cream", "glass-dining")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house; the plot has television-screen corners of 2.4 m, the honeycomb rings are 0.5 x 0.86 m, about one third larger than true, the pipe is drawn 140 mm thick.", "Wahre Masse des Hauses; das Grundstück hat Fernsehschirm-Ecken von 2,4 m, die Wabenringe sind 0,5 x 0,86 m gross, etwa ein Drittel grösser als wahr, das Rohr ist 140 mm stark gezeichnet."),
        2: ("As 1:50; rings 0.64 x 1.05 m, the pipe 150 mm.", "Wie 1:50; Ringe 0,64 x 1,05 m, das Rohr 150 mm."),
        1: ("As 1:100; rings 0.86 x 1.36 m, rail glass 50 mm and the pipe 180 mm thick, loggia windows 0.7 m wide.", "Wie 1:100; Ringe 0,86 x 1,36 m, Geländerglas 50 mm und Rohr 180 mm stark, Loggiafenster 0,7 m breit."),
        0: ("As 1:200; panes and rail glass 80 mm, the pipe 220 mm thick, the loggia window 0.9 m wide.", "Wie 1:200; Scheiben und Geländerglas 80 mm, das Rohr 220 mm stark, das Loggiafenster 0,9 m breit."),
    }[L]
    simplified = {
        3: ("The tall hexagons pressed into the ivory skin are brown-black rings pasted on in five staggered rows, whole figures only; every wall is one cream cut with its parapet on a dark plinth; the canopy is the edge of the roof itself; the veranda steps alternate between shadow and larch.", "Die in die elfenbeinfarbene Schale gedrückten hohen Sechsecke sind aufgeklebte braunschwarze Ringe in fünf versetzten Reihen, nur ganze Figuren; jede Wand ist ein cremefarbener Schnitt samt Brüstung auf dunklem Sockel; das Vordach ist der Rand des Daches selbst; die Verandastufen wechseln zwischen Schatten und Lärche."),
        2: ("Against 1:50: four rows of larger rings instead of five, two veranda steps instead of four, nine stair steps, the pool rim is cream, one water glint instead of three.", "Gegenüber 1:50: vier Reihen grösserer Ringe statt fünf, zwei statt vier Verandastufen, neun Treppenstufen, der Beckenrand ist cremefarben, ein statt drei Wasserglanzlichter."),
        1: ("Against 1:100: three rows of rings, frames merge into their panes, one step to the veranda, six stair steps.", "Gegenüber 1:100: drei Reihen Ringe, Rahmen gehen in den Scheiben auf, eine Stufe zur Veranda, sechs Treppenstufen."),
        0: ("Against 1:200: smooth ivory walls down to the ground, stairs as ramps, one loggia window stands for three.", "Gegenüber 1:200: glatte elfenbeinfarbene Wände bis zum Boden, Treppen als Rampen, ein Loggiafenster steht für drei."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a mustard, lamp-lit heart), cellar, layers of the walls, joists and bearers of the veranda, handrail of the stair, base plates of the pipe.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem senfgelben, erleuchteten Kern endet), Keller, Wandschichten, Balken und Träger der Veranda, Handlauf der Treppe, Fussplatten des Rohrs."),
        2: ("As 1:50, the copings, the loggia deck, the frames of the small windows and of the two shaded courtyard doors.", "Wie 1:50, dazu die Abdeckungen, der Loggiabelag, die Rahmen der kleinen Fenster und der zwei verschatteten Hoftüren."),
        1: ("As 1:100, and the pantry window, the pool rim, all glints and hatches.", "Wie 1:100, dazu das Speisekammerfenster, der Beckenrand, alle Glanzlichter und Raster."),
        0: ("As 1:200, and the honeycomb, the plinth, the path, the step of the veranda, the terrace glass and the glass of the stair, the entrance canopy, the breakfast steps, the heat pump, the corridor and dressing windows.", "Wie 1:200, dazu die Waben, der Sockel, der Weg, die Stufe der Veranda, das Glas der Terrasse und der Treppe, das Eingangsvordach, die Frühstücksstufen, die Wärmepumpe, das Flur- und das Nordostfenster."),
    }[L]
    d = decisions(
        (f"Retro {en}: an ivory U{' printed all over with tall honeycomb rings' if L else ''} round a court, a stepped larch veranda under the roof edge on its three inner faces, an L of teal water, the east arm flying 4 m over the pool as two bridge walls with three small windows beside its loggia, an outer stair to the roof terrace, and one burnt-orange pipe that runs round the terrace and comes down on both sides of its gate in the same arc.", f"Retro-{de}: ein elfenbeinfarbenes U{', ganz mit hohen Wabenringen bedruckt,' if L else ''} um einen Hof, eine gestufte Lärchenveranda unter dem Dachrand an seinen drei Innenseiten, ein L aus petrolfarbenem Wasser, der Ostarm fliegt 4 m über das Becken als zwei Wandscheiben mit drei kleinen Fenstern neben seiner Loggia, eine Aussentreppe zur Dachterrasse und ein gebranntoranges Rohr, das um die Terrasse läuft und beidseits ihres Tors im gleichen Bogen herunterkommt."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
