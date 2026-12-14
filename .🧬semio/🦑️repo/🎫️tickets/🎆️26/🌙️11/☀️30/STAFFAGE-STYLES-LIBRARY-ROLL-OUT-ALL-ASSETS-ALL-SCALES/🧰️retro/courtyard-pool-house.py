"""🏊 Courtyard pool house in retro: a cream U of one storey round a burnt-orange veranda under its canopy on bowed mustard pipes, the L-shaped teal pool reaching under the east arm that flies 4 m over the water, rows of tiny windows in its wall beams and the roof balcony behind a mustard pipe rail."""
import sys

from retro_h_house import House, bez, decisions, soft

SLUG = "courtyard-pool-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the courtyard house, every wall, pane, canopy pipe, rail and the pool set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Hofhauses, jede Wand, Scheibe, jedes Vordachrohr, das Geländer und das Becken je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO, C = "site", "house", "east-cantilever"
    cream = dict(sw="cream", role="detail")
    render = dict(mat="insulated-render", **cream)
    pipe = dict(sw="mustard-flat", mat="magenta-steel")
    r = (0.09, 0.06, 0.05, 0.045)[L]
    U = [(0, -3), (15.5, -3), (15.5, 2.5), (6.5, 2.5), (6.5, 12.5), (15.5, 12.5), (15.5, 18), (0, 18)]

    # ── plot with television-screen corners, path and entrance steps ──
    plot = soft(-7, 25, -8, 24, 2.4, n=(2, 3, 4, 5)[L])
    h.plate("soil", S, plot, -3.5, -0.15, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.15, 0.0, "teal", "lawn", role3="ground")
    h.box("path", S, (-7, -2.7), (0.0, 0.03), (-1, 1), "cream", "paving", role="detail", role3="ground")
    steps = [(-2.7, 0), (-2.7, 0.18), (-2.4, 0.18), (-2.4, 0.36), (-2.1, 0.36), (-2.1, 0.54), (-1.8, 0.54), (-1.8, 0.72), (-1.5, 0.72), (-1.5, 0.9), (0, 0.9), (0, 0)] if L >= 2 else [(-2.7, 0), (-1.5, 0.9), (0, 0.9), (0, 0)]
    h.side("entrance-steps", S, steps, -1, 1, mat="concrete", **cream)

    # ── pool: an L of cream coping with the water pasted in, one leg in the court, one under the east arm ──
    h.plate("pool-coping", S, [(9.7, 5.7), (19.3, 5.7), (19.3, 17.5), (16, 17.5), (16, 9.3), (9.7, 9.3)], 0.0, 0.05, "cream", "stone", role="detail")
    h.plate("pool-water", "pool-water", [(10, 6), (19, 6), (19, 17.2), (16.3, 17.2), (16.3, 9), (10, 9)], 0.05, 0.08, "teal-flat", "water", role="glazing")
    if L >= 2:
        for i, (x, z) in enumerate(((11.2, 7.6), (14.6, 6.9), (17.4, 10.4))[: L]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")

    # ── veranda along the three inner faces, stepping down to the water ──
    inner = {3: 8.5, 2: 8.5, 1: 8.5, 0: 9.7}[L]
    deck = [(6.5, 2.5), (15.5, 2.5), (15.5, inner - 4), (inner, inner - 4), (inner, 19 - inner), (15.5, 19 - inner), (15.5, 12.5), (6.5, 12.5)]
    h.plate("veranda", S, deck, 0.0, 0.87, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    ring = lambda a, b: [(a, a - 4), (15.5, a - 4), (15.5, b - 4), (b, b - 4), (b, 19 - b), (15.5, 19 - b), (15.5, 19 - a), (a, 19 - a)]
    if L >= 2:
        h.plate("veranda-step-upper", S, ring(8.5, 9.1), 0.0, 0.58, "burnt-orange-flat", "larch")
        h.plate("veranda-step-lower", S, ring(9.1, 9.7), 0.0, 0.29, "burnt-orange-flat", "larch")
    elif L == 1:
        h.plate("veranda-step", S, ring(8.5, 9.7), 0.0, 0.44, "burnt-orange-flat", "larch")

    # ── the U: dark plinth and cellar, cream walls up to the parapet ──
    h.box("cellar", HO, (0, 15.5), (-2.4, 0.0), (-3, 2.5), dark, "concrete")
    h.plate("plinth", HO, U, 0.0, 0.5, dark, "concrete")
    if L >= 1:
        h.box("wall-north", HO, (0, 0.4), (0.5, 4.45), (-3, 18), **render)
        h.box("wall-west", HO, (0.4, 15.5), (0.5, 4.45), (-3, -2.6), **render)
        h.box("wall-west-end", HO, (15.1, 15.5), (0.5, 4.45), (-2.6, 2.5), **render)
        h.box("wall-west-court", HO, (6.5, 15.1), (0.5, 4.45), (2.1, 2.5), **render)
        h.box("wall-bar-court", HO, (6.1, 6.5), (0.5, 4.45), (2.1, 12.9), **render)
        h.box("wall-east-court", HO, (6.5, 15.5), (0.5, 4.45), (12.5, 12.9), **render)
        h.box("wall-east", HO, (0.4, 15.5), (0.5, 4.45), (17.6, 18), **render)
        h.plate("roof", HO, [(0.4, -2.6), (15.1, -2.6), (15.1, 2.1), (6.1, 2.1), (6.1, 12.9), (11.5, 12.9), (11.5, 17.6), (0.4, 17.6)], 3.7, 4.2, "burnt-orange", "gravel", views=("plan",))
    else:
        h.plate("walls", HO, U, 0.5, 4.45, **render)
        h.plate("roof", HO, [(0.4, -2.6), (15.1, -2.6), (15.1, 2.1), (6.1, 2.1), (6.1, 12.9), (11.5, 12.9), (11.5, 17.6), (0.4, 17.6)], 4.45, 4.5, "burnt-orange", "gravel", views=("plan",))
    h.box("balcony-deck", HO, (11.5, 15.5), (3.7 if L >= 1 else 4.45, 4.2 if L >= 1 else 4.5), (12.9, 17.6), "burnt-orange-flat", "larch", views=("plan",), **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.box("balcony-kerb", HO, (11.5, 11.62), (4.2, 4.45), (12.9, 17.6), **render)
        h.box("entrance-canopy", HO, (-1.5, 0), (3.25, 3.37), (-1, 1), mat="concrete", **cream)

    # ── the east arm flies 4 m over the pool: floor, two wall beams, roof, loggia frame ──
    h.box("floor-tip", C, (15.5, 19.5), (0.34, 0.9), (12.5, 18), **render)
    h.box("wall-tip-court", C, (15.5, 19.5), (0.9, 4.45), (12.5, 12.9), **render)
    h.box("wall-tip-east", C, (15.5, 19.5), (0.9, 4.45), (17.6, 18), **render)
    h.box("roof-tip", C, (15.5, 19.3), (3.7, 4.15), (12.9, 17.6), mat="concrete", **cream)
    h.box("head-tip", C, (19.3, 19.5), (3.7, 4.45), (12.9, 17.6), **render)
    h.box("balcony-deck-tip", C, (15.5, 19.3), (4.15, 4.2), (12.9, 17.6), "burnt-orange-flat", "larch", views=("plan",), **({"hatch": "rule"} if L == 3 else {}))
    if L == 3:
        for id, bone, x, z in (("north", HO, (0, 0.12), (-3, 18)), ("west", HO, (0.12, 15.5), (-3, -2.88)), ("west-end", HO, (15.38, 15.5), (-2.88, 2.5)), ("west-court", HO, (6.5, 15.38), (2.38, 2.5)), ("bar-court", HO, (6.38, 6.5), (2.5, 12.5)), ("east-court", HO, (6.5, 15.5), (12.5, 12.62)), ("east", HO, (0.12, 15.5), (17.88, 18)), ("tip-court", C, (15.5, 19.5), (12.5, 12.62)), ("tip-east", C, (15.5, 19.5), (17.88, 18)), ("tip", C, (19.38, 19.5), (12.62, 17.88))):
            h.box(f"coping-{id}", bone, x, (4.45, 4.5), z, "brown-black", "aluminium")

    # ── canopy over the veranda, boomerang elbows, on ten bowed pipes ──
    k = (2, 3, 4, 5)[L]
    canopy = [(6.5, 2.5), (15.5, 2.5), (15.5, 4.5)] + bez((9.4, 4.5), (8.5, 4.5), (8.5, 4.5), (8.5, 5.4), n=k) + bez((8.5, 9.6), (8.5, 10.5), (8.5, 10.5), (9.4, 10.5), n=k) + [(15.5, 10.5), (15.5, 12.5), (6.5, 12.5)]
    h.plate("canopy", HO, canopy, 3.6, 3.72, "burnt-orange", "larch")
    bow = lambda x, z, dx, dz: [(x + dx * f, y, z + dz * f, r) for y, f in (((0.85, 0), (1.55, 0.75), (2.245, 1), (2.94, 0.75), (3.64, 0)) if L >= 2 else ((0.85, 0), (2.245, 1), (3.64, 0)))]
    columns = {1: (8.25, 4.25, 0.28, 0.28), 2: (8.25, 6.4, 0.4, 0), 3: (8.25, 8.6, 0.4, 0), 4: (8.25, 10.75, 0.28, -0.28), 5: (10.55, 4.25, 0, 0.4), 6: (12.95, 4.25, 0, 0.4), 7: (15.25, 4.25, 0, 0.4), 8: (10.55, 10.75, 0, -0.4), 9: (12.95, 10.75, 0, -0.4), 10: (15.25, 10.75, 0, -0.4)}
    for i in (range(1, 11) if L >= 1 else (1, 4, 6, 7, 9, 10)):
        h.pipe(f"column-{i:02d}", HO, bow(*columns[i]), layer=1 if L == 0 else 0, **pipe)

    # ── roof balcony: glass in a pipe rail with round corners, stair up the east wall ──
    h.pipe("rail-court", HO, [(15.5, 5.2555, 12.65, r), (11.9, 5.2555, 12.65, r), (11.72, 5.2555, 12.72, r), (11.65, 5.2555, 12.9, r), (11.65, 5.2555, 17.85, r)], **pipe)
    h.pipe("rail-east", HO, [(12.75, 5.2555, 17.85, r), (15.5, 5.2555, 17.85, r)], **pipe)
    h.pipe("rail-tip", C, [(15.5, 5.2555, 17.85, r), (19.1, 5.2555, 17.85, r), (19.28, 5.2555, 17.78, r), (19.35, 5.2555, 17.6, r), (19.35, 5.2555, 12.9, r), (19.28, 5.2555, 12.72, r), (19.1, 5.2555, 12.65, r), (15.5, 5.2555, 12.65, r)], **pipe)
    posts = [(HO, 12.75, 17.85), (HO, 14.4, 17.85), (C, 16.05, 17.85), (C, 17.7, 17.85), (C, 19.1, 17.85), (C, 19.35, 17.6), (C, 19.35, 16.43), (C, 19.35, 15.25), (C, 19.35, 14.07), (C, 19.35, 12.9), (C, 19.1, 12.65), (C, 17.7, 12.65), (C, 16.05, 12.65), (HO, 14.4, 12.65), (HO, 12.75, 12.65), (HO, 11.9, 12.65), (HO, 11.65, 12.9), (HO, 11.65, 14.55), (HO, 11.65, 16.2), (HO, 11.65, 17.85)]
    if L >= 2:
        for i, (bone, x, z) in enumerate(posts if L == 3 else posts[::2]):
            h.post(f"rail-post-{i + 1:02d}", bone, x, z, [(4.45, r), (5.21, r * 0.6)], **pipe)
    glass = dict(sw="teal-flat", mat="safety-glass", role="detail")
    h.box("rail-glass-east", HO, (12.75, 15.5), (4.45, 5.15), (17.85 - thin / 2, 17.85 + thin / 2), **glass)
    h.box("rail-glass-court", HO, (11.9, 15.5), (4.45, 5.15), (12.65 - thin / 2, 12.65 + thin / 2), **glass)
    h.box("rail-glass-north", HO, (11.65 - thin / 2, 11.65 + thin / 2), (4.45, 5.15), (12.9, 17.85), **glass)
    h.box("rail-glass-tip-east", C, (15.5, 19.1), (4.45, 5.15), (17.85 - thin / 2, 17.85 + thin / 2), **glass)
    h.box("rail-glass-tip-court", C, (15.5, 19.1), (4.45, 5.15), (12.65 - thin / 2, 12.65 + thin / 2), **glass)
    h.box("rail-glass-tip", C, (19.35 - thin / 2, 19.35 + thin / 2), (4.45, 5.15), (12.9, 17.6), **glass)
    flight = [(4.824, 0.0), (5.124, 0.0), (11.4, 3.992), (11.4, 4.272)]
    if L >= 2:
        n = 12 if L == 3 else 6
        flight = [(4.824, 0.0), (5.124, 0.0), (11.4, 3.992)]
        for i in range(n, 0, -1):
            x, y = 4.824 + 6.576 * i / n, 4.272 * i / n
            flight += [(x, y), (x - 6.576 / n, y)]
        flight = flight[:-1]
    if L == 0:
        flight = [(4.824, 0.0), (5.124, 0.0), (11.4, 3.992), (11.4, 4.25), (12.6, 4.25), (12.6, 4.45), (11.674, 4.45)]
    h.side("balcony-stair", HO, flight, 18, 19, mat="concrete", **cream)
    if L >= 1:
        h.box("balcony-stair-landing", HO, (11.4, 12.6), (4.25, 4.45), (18, 19), mat="concrete", **cream)
    h.pipe("balcony-stair-rail", HO, [(4.824, 0.0, 18.95, r), (4.824, 0.82, 18.95, r), (4.94, 1.02, 18.95, r), (11.34, 5.18, 18.95, r), (11.47, 5.222, 18.95, r), (12.3, 5.222, 18.95, r), (12.52, 5.11, 18.95, r), (12.55, 4.45, 18.95, r)], **pipe)
    if L >= 1:
        h.pipe("balcony-stair-prop", HO, [(12.3, 0.0, 18.75, r), (12.0, 1.41, 18.75, r), (11.95, 2.125, 18.75, r), (12.0, 2.84, 18.75, r), (12.3, 4.25, 18.75, r)], **pipe)

    # ── panes pasted on the walls ──
    north, west, end, wcourt, bar, ecourt, east = (0.0, -1, "x"), (-3.0, -1, "z"), (15.5, 1, "x"), (2.5, 1, "z"), (6.5, 1, "x"), (12.5, -1, "z"), (18.0, 1, "z")
    h.pane("door-north", HO, north, -0.5, 0.5, 0.9, 3.1, sw="burnt-orange-flat", mat="oak")
    h.pane("glass-north-living", HO, north, 3.5, 7.5, 1.95, 3.2, big=True)
    h.pane("glass-north-kitchen", HO, north, 9.0, 15.0, 1.8, 3.2, big=True)
    h.pane("glass-west-bath", HO, west, 2.4, 4.8, 2.4, 3.2)
    h.pane("glass-west-room", HO, west, 13.0, 14.6, 1.5, 3.2)
    h.pane("glass-west-end", HO, end, -1.8, 1.4, 0.9, 3.5, big=True)
    h.pane("glass-bed-fixed", HO, wcourt, 6.7, 8.25, 0.9, 3.5, big=True)
    h.pane("glass-bed-sliding", "bed-slider", wcourt, 8.15, 9.7, 0.9, 3.5, big=True, out=0.05 if L >= 1 else 0.09)
    h.pane("glass-west-court", HO, wcourt, 12.7, 14.7, 0.9, 3.5, big=True)
    h.pane("glass-study-fixed", HO, ecourt, 7.0, 8.55, 0.9, 3.5, big=True)
    h.pane("glass-study-sliding", "study-slider", ecourt, 8.45, 10.0, 0.9, 3.5, big=True, out=0.05 if L >= 1 else 0.09)
    h.pane("glass-east-room", HO, east, 1.2, 3.8, 1.8, 3.2)
    if L >= 2:
        for i, (a, b) in enumerate(((3.0, 5.2), (5.3, 7.45), (7.55, 9.7), (9.8, 12.0))):
            h.pane(f"glass-bar-court-{i + 1}", HO, bar, a, b, 0.9, 3.5, big=True)
    else:
        h.pane("glass-bar-court", HO, bar, 3.0, 12.0, 0.9, 3.5, big=True, layer=1)
    if L >= 1:
        h.pane("glass-north-small", HO, north, 1.3, 1.9, 2.4, 3.0)
        h.pane("glass-west-court-small", HO, wcourt, 10.5, 11.7, 1.8, 3.2)
        h.pane("glass-east-court-small", HO, ecourt, 11.0, 12.2, 1.8, 3.2)
    tiny = dict(framed=L == 3, frame=0.05)
    if L >= 1:
        for i in range(5):
            h.pane(f"tiny-west-{i + 1}", HO, west, 7.0 + 1.2 * i, 7.4 + 1.2 * i, 2.4, 2.8, **tiny)
            h.pane(f"tiny-east-{i + 1}", HO, east, 7.0 + 1.2 * i, 7.4 + 1.2 * i, 2.4, 2.8, **tiny)
            h.pane(f"tiny-tip-east-{i + 1}", C, east, 15.8 + 0.7 * i, 16.2 + 0.7 * i, 2.4, 2.8, **tiny)
            h.pane(f"tiny-tip-court-{i + 1}", C, ecourt, 15.8 + 0.7 * i, 16.2 + 0.7 * i, 2.4, 2.8, **tiny)
        for i, x in enumerate((13.7, 14.9)):
            h.pane(f"tiny-east-{i + 6}", HO, east, x, x + 0.4, 2.4, 2.8, **tiny)
            h.pane(f"tiny-east-court-{i + 1}", HO, ecourt, x, x + 0.4, 2.4, 2.8, **tiny)
    else:
        for i in range(4):
            h.pane(f"tiny-west-{i + 1}", HO, west, 6.95 + 1.6 * i, 7.45 + 1.6 * i, 2.35, 2.85)
            h.pane(f"tiny-east-{i + 1}", HO, east, 6.95 + 1.6 * i, 7.45 + 1.6 * i, 2.35, 2.85)
            h.pane(f"tiny-tip-east-{i + 1}", C, east, 15.75 + 0.93 * i, 16.25 + 0.93 * i, 2.35, 2.85)
            h.pane(f"tiny-tip-court-{i + 1}", C, ecourt, 15.75 + 0.93 * i, 16.25 + 0.93 * i, 2.35, 2.85)

    # ── loggia at the tip: fixed pane, sliding leaf, glass railing ──
    t = 0.05 if L >= 1 else 0.08
    h.box("glass-loggia-fixed", C, (17.8, 17.8 + t), (0.9, 3.7), (12.9, 15.3), "teal", "glass", role="glazing")
    h.box("glass-loggia-sliding", "loggia-slider", (17.87, 17.87 + t), (0.9, 3.7), (15.2, 17.6), "teal", "glass", role="glazing")
    h.box("rail-glass-loggia", C, (19.43 - thin, 19.43), (0.9, 2.0), (12.9, 17.6), **glass)

    # ── print marks ──
    if L >= 2:
        h.mark("front", "glint-kitchen", HO, [(9.5, 3.05), (10.3, 3.05), (9.15, 2.0), (9.15, 2.5)], "cream", "glass-north-kitchen")
        h.mark("front", "glint-end", HO, [(-1.4, 3.3), (-0.8, 3.3), (-1.65, 1.6), (-1.65, 2.4)], "cream", "glass-west-end")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of house, court, pool and plot within the 10 % envelope; the pipes of canopy, rail and stair keep their true 89 mm.", "Wahre Masse von Haus, Hof, Becken und Grundstück innerhalb der 10-%-Hülle; die Rohre von Vordach, Geländer und Treppe behalten ihre wahren 89 mm."),
        2: ("As 1:50, pipes 100 mm.", "Wie 1:50, Rohre 100 mm."),
        1: ("As 1:100, pipes 120 mm; rail glass 40 mm thick so it prints.", "Wie 1:100, Rohre 120 mm; Geländerglas 40 mm stark, damit es druckt."),
        0: ("As 1:200, pipes 180 mm so they carry as colour; rail glass and panes 80 mm thick; four tiny windows of 0.5 m per row stand for the five of 0.4 m, the two beside the court are gone, the stair landing is one cut with the flight.", "Wie 1:200, Rohre 180 mm, damit sie als Farbe tragen; Geländerglas und Scheiben 80 mm stark; vier winzige Fenster von 0,5 m je Reihe stehen für die fünf von 0,4 m."),
    }[L]
    simplified = {
        3: ("Walls are single cream plates up to the parapet with the panes pasted on in brown-black frames; plinth and cellar are one dark base; the veranda is one burnt-orange deck with two step rings; the pool is a cream L with the water pasted in; the balcony stair has twelve double steps.", "Wände sind einzelne cremefarbene Platten bis zur Attika mit aufgeklebten Scheiben in braunschwarzen Rahmen; Sockel und Keller sind eine dunkle Basis; die Veranda ist ein gebranntes Orange-Deck mit zwei Stufenringen; das Becken ist ein cremefarbenes L mit eingeklebtem Wasser; die Balkontreppe hat zwölf Doppelstufen."),
        2: ("Against 1:50: tiny windows lose their frames, every second rail post, six stair steps, two water glints.", "Gegenüber 1:50: winzige Fenster verlieren ihre Rahmen, jeder zweite Geländerpfosten, sechs Treppenstufen, zwei Wasserglanzlichter."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), the court glazing is one pane, one step ring, stairs are ramps, rail posts, copings and glints are gone.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), die Hofverglasung ist eine Scheibe, ein Stufenring, Treppen sind Rampen, Geländerpfosten, Abdeckungen und Glanzlichter entfallen."),
        0: ("Against 1:200: the U is one cream mass, the veranda reaches the pool without steps, six of the ten canopy pipes and every second tiny window (enlarged) are kept.", "Gegenüber 1:200: das U ist eine cremefarbene Masse, die Veranda reicht ohne Stufen bis zum Becken, sechs der zehn Vordachrohre und jedes zweite winzige Fenster (vergrössert) bleiben."),
    }[L]
    omitted = {
        3: ("Interior walls and fit-out, the cellar stair, the heat pump, the pool steps and floor, the court gravel.", "Innenwände und Ausbau, die Kellertreppe, die Wärmepumpe, Beckentreppe und -boden, der Hofkies."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the entrance canopy and the balcony kerb.", "Wie 1:100, dazu das Eingangsvordach und die Balkonschwelle."),
        0: ("As 1:200, and the small windows and the stair prop.", "Wie 1:200, dazu die kleinen Fenster und die Treppenstütze."),
    }[L]
    d = decisions(
        (f"Retro {en}: a cream single-storey U round a court with an L-shaped teal pool; the east arm flies 4 m over the pool end between two wall beams with rows of tiny windows and ends in a glazed loggia with glass railing; a burnt-orange veranda under a canopy on bowed mustard pipes follows the three court faces and steps down to the water; the roof of the east arm is a balcony behind a mustard pipe rail, reached by the stair along the east wall.", f"Retro-{de}: ein cremefarbenes eingeschossiges U um einen Hof mit L-förmigem petrolfarbenem Becken; der Ostarm fliegt zwischen zwei Wandträgern mit Reihen winziger Fenster 4 m über das Beckenende und endet in einer verglasten Loggia mit Glasbrüstung; eine Veranda in gebranntem Orange unter einem Vordach auf gebogenen senfgelben Rohren folgt den drei Hofseiten und stuft sich zum Wasser ab; das Dach des Ostarms ist ein Balkon hinter einem senfgelben Rohrgeländer, erreichbar über die Treppe an der Ostwand."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
