"""🏘️ Twin cantilever house in retro: two crossing bars of grey-petrol concrete as solid petrol cut-outs with cream, lit-up panes, the upper bar flying 7 m over the boomerang veranda and 4 m over the entrance, a teal pool in a mustard lawn, a glass stair house on the roof, the swing under the garden cantilever and the one burnt-orange pipe round the roof balcony."""
import sys

from retro_h_house import House, arc, bent, bez, decisions, soft

SLUG = "twin-cantilever-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the two crossing petrol bars, every wall, chosen window, post, the swing and the one pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte der zwei gekreuzten petrolfarbenen Riegel, jede Wand, jedes gewählte Fenster, jeder Pfosten, die Schaukel und das eine Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    h.glass_sw = "cream"
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO = "site", "house"
    skin = dict(sw="teal-flat", mat="skin", role="detail")
    cream = dict(sw="cream", role="detail")
    ground = dict(sw="cream", role="detail", role3="ground")

    # ── plot: street edge straight, garden corners cut round ──
    n = (2, 3, 4, 5)[L]
    plot = [(-6, -17.5), (22, -17.5)] + arc(19.6, 15.1, 2.4, 2.4, 0, 90, n=n) + arc(-3.6, 15.1, 2.4, 2.4, 90, 180, n=n)
    h.plate("soil", S, plot, -2.25, -0.35, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.35, 0.0, "mustard", "lawn", role3="ground")
    h.box("street", S, (-6, 22), (0.0, 0.03), (-17.5, -16.5 if L else -15.8), "brown-black", "asphalt", role3="ground")
    if L >= 1:
        h.box("sidewalk", S, (-6, 22), (0.0, 0.05), (-16.5, -15.0), mat="paving", **ground)
    h.plate("path", S, [(6.65, -15), (8.35, -15), (8.35, -12.5), (11, -12.5), (11, -15), (14, -15), (14, -8.9), (11, -8.9), (11, -8.5), (4, -8.5), (4, -5.5), (1.2, -5.5), (1.2, -10.1), (4, -10.1), (4, -12.5), (6.65, -12.5)], 0.0, 0.04, mat="paving", **ground)
    if L >= 2:
        h.cross("entrance-step", S, [(-9.75, 0.0), (-9.75, 0.15), (-9.4, 0.15), (-9.4, 0.28), (-8.5, 0.28), (-8.5, 0.0)], 6.25, 8.75, mat="paving", **ground)

    # ── pool: one cream frame round the water ──
    k = (1, 2, 3, 4)[L]
    if L >= 1:
        h.plate("pool-coping", S, soft(1.7, 14.3, 10.3, 14.5, 0.6, n=k), 0.0, 0.14, mat="stone", **ground)
    h.plate("pool-water", "pool-water", soft(2.0, 14.0, 10.6, 14.2, 0.35, n=k), 0.14, 0.17, "teal", "water", role="glazing", role3="ground")
    if L >= 2:
        for i, (x, z) in enumerate(((4.0, 12.9), (7.4, 11.6), (10.6, 13.1))[: 3 if L == 3 else 1]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")
    if L >= 1:
        h.box("pool-bench", S, (1.7, 3.9), (0.14, 0.59), (7.9, 8.4), "brown-black" if L >= 2 else "burnt-orange-flat", "larch")

    # ── veranda: a T with rounded armpits, one step down to the deck along the pool ──
    k = (2, 3, 5, 6)[L]
    deck = [(0, 2.5), (16, 2.5), (16, 5.7)] + bez((12.3, 5.7), (11, 5.7), (11, 5.7), (11, 7.0), n=k) + [(11, 7.0), (11, 7.9), (4, 7.9)] + bez((4, 7.0), (4, 5.7), (4, 5.7), (2.7, 5.7), n=k) + [(2.7, 5.7), (0, 5.7)]
    h.plate("veranda", S, deck, 0.0, 0.28, "burnt-orange", "larch", layer=1, **({"hatch": "rule"} if L == 3 else {}))
    if L == 3:
        h.box("veranda-step-east", S, (0, 2.7), (0.0, 0.14), (5.7, 6.05), "burnt-orange-flat", "larch")
        h.box("veranda-step-west", S, (12.3, 16), (0.0, 0.14), (5.7, 6.05), "burnt-orange-flat", "larch")
    h.box("pool-deck", S, (1.7, 14.3), (0.0, 0.14), (7.9, 10.3), "burnt-orange-flat", "larch")

    # ── ground bar and entrance block under the upper bar ──
    h.side("wall-garden", HO, [(0, 0), (16, 0), (16, 3.72), (11, 3.72), (11, 2.9), (4, 2.9), (4, 3.72), (0, 3.72)], 2.1, 2.5, **skin)
    h.box("wall-street-east", HO, (0, 4), (0.0, 3.72), (-5.5, -5.1), **skin)
    h.box("wall-street-west", HO, (11, 16), (0.0, 3.72), (-5.5, -5.1), **skin)
    h.box("wall-east", HO, (0, 0.4), (0.0, 3.72), (-5.1, 2.1), **skin)
    h.box("wall-west", HO, (15.6, 16), (0.0, 3.72), (-5.1, 2.1), **skin)
    h.box("wall-entrance", HO, (4, 11), (0.0, 2.95), (-8.5, -8.1), **skin)
    h.box("terrace-east", HO, (0.4, 4), (3.0, 3.45), (-5.1, 2.1), mat="pavers", views=("plan",), **cream)
    h.box("terrace-west", HO, (11, 15.6), (3.0, 3.45), (-5.1, 2.1), mat="pavers", views=("plan",), **cream)

    # ── upper bar: two bridge walls down to the ground, street end, open garden end, dark soffits as the shadow under the flight ──
    leg = [(-12.1, 6.82), (9.5, 6.82), (9.5, 2.95), (2.1, 2.95), (2.1, 0.0), (-8.1, 0.0), (-8.1, 2.95), (-12.1, 2.95)]
    h.cross("bridge-wall-east", HO, leg, 4, 4.4, **skin)
    h.cross("bridge-wall-west", HO, leg, 10.6, 11, **skin)
    h.box("wall-upper-street", HO, (4, 11), (2.95, 6.82), (-12.5, -12.1), **skin)
    h.box("fascia-garden", HO, (4.4, 10.6), (6.1, 6.82), (9.1, 9.5), **skin)
    h.box("floor-upper", HO, (4.4, 10.6), (2.95, 3.4), (-12.1, 9.5), views=("plan",) if L else (), **skin)
    if L >= 1:
        h.box("soffit-street", HO, (4, 11), (2.85, 2.95), (-12.5, -8.5), dark, "skin")
        h.box("soffit-garden", HO, (4, 11), (2.85, 2.95), (2.5, 9.5), dark, "skin")
    h.box("roof-upper", HO, (4.4, 10.6), (6.1, 6.55), (-12.1, -6.0), "cream", "roofing", role="detail", views=("plan",))
    h.box("roof-balcony", HO, (4.4, 10.6), (6.1, 6.55), (-6.0, 9.1), "mustard-flat", "larch", views=("plan",))
    if L == 3:
        ring = lambda x0, x1, z0, z1: ([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], [[(x0 + 0.12, z0 + 0.12), (x1 - 0.12, z0 + 0.12), (x1 - 0.12, z1 - 0.12), (x0 + 0.12, z1 - 0.12)]])
        out, hole = ring(4, 11, -12.5, 9.5)
        h.plate("coping-upper", HO, out, 6.82, 6.87, "brown-black", "aluminium", holes=hole, layer=1)
        h.plate("coping-east", HO, [(0, -5.5), (4, -5.5), (4, -5.38), (0.12, -5.38), (0.12, 2.38), (4, 2.38), (4, 2.5), (0, 2.5)], 3.72, 3.77, "brown-black", "aluminium", layer=1)
        h.plate("coping-west", HO, [(16, -5.5), (16, 2.5), (11, 2.5), (11, 2.38), (15.88, 2.38), (15.88, -5.38), (11, -5.38), (11, -5.5)], 3.72, 3.77, "brown-black", "aluminium", layer=1)
        h.box("stair-house-curb", HO, (8.45, 10.65), (6.55, 6.7), (-6.05, -0.45), "brown-black", "concrete")
    if L >= 2:
        h.plate("guard-east", HO, [(4, -5.3), (0.2, -5.3), (0.2, 2.3), (4, 2.3), (4, 2.3 - glass), (0.2 + glass, 2.3 - glass), (0.2 + glass, -5.3 + glass), (4, -5.3 + glass)], 3.77, 4.5, "cream", "safety-glass", role="detail")
        h.plate("guard-west", HO, [(11, -5.3), (15.8, -5.3), (15.8, 2.3), (11, 2.3), (11, 2.3 - glass), (15.8 - glass, 2.3 - glass), (15.8 - glass, -5.3 + glass), (11, -5.3 + glass)], 3.77, 4.5, "cream", "safety-glass", role="detail")
    h.box("stair-house", HO, (8.5, 10.6), (6.7 if L == 3 else 6.55, 8.9), (-6.0, -0.5), "cream", "glass", role="detail")
    h.box("stair-house-roof", HO, (8.4, 10.7), (8.9, 9.1), (-6.1, -0.4), dark, "aluminium")
    if L == 3:
        for i, z in enumerate((-4.17, -2.33)):
            h.box(f"stair-house-mullion-{i + 1}", HO, (10.6, 10.63), (6.7, 8.9), (z - 0.03, z + 0.03), "brown-black", "frame", views=("front",))

    # ── the lamp-lit rooms behind the openings: one mustard heart per storey, a cream floor round it ──
    lower = [(0.4, -5.1), (4.4, -5.1), (4.4, -8.1), (10.6, -8.1), (10.6, -5.1), (15.6, -5.1), (15.6, 2.1), (0.4, 2.1)]
    h.room("room-lower", HO, [(1.4, -4.1), (5.2, -4.1), (5.2, -7.1), (9.8, -7.1), (9.8, -4.1), (14.6, -4.1), (14.6, 1.1), (1.4, 1.1)], 0.0, 2.9, "mustard-flat", "plasterboard", floor=(lower, 0.0, 0.3, "cream", "screed") if L >= 2 else None)
    h.room("room-upper", HO, [(5.3, -11.75), (9.7, -11.75), (9.7, 7.3), (5.3, 7.3)], 3.4, 6.1, "mustard-flat", "plasterboard", floor=([(4.4, -12.1), (10.6, -12.1), (10.6, 7.7), (4.4, 7.7)], 3.4, 3.43, "cream", "screed") if L == 3 else None)

    # ── the chosen windows of the bridge walls ──
    east, west = (4.0, -1, "x"), (11.0, 1, "x")
    grow = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]
    chosen = [("pillow", east, -10.9, -10.3, 4.3, 4.9), ("bath", east, -5.8, -4.8, 4.55, 5.65), ("terrace-east", east, -3.1, -1.5, 3.4, 5.9), ("armchair", east, 6.6, 7.2, 4.3, 4.9),
              ("desk", west, -11.6, -11.0, 4.3, 4.9), ("stair-high", west, -6.3, -5.7, 5.0, 5.6), ("terrace-west", west, -1.7, -0.1, 3.4, 5.9), ("bed", west, 4.9, 5.5, 4.5, 4.9), ("loggia", west, 8.3, 8.9, 4.3, 4.9)]
    if L >= 1:
        chosen += [("stair-low", west, -3.9, -3.3, 4.3, 4.9), ("master-bath", east, 0.2, 1.2, 4.55, 5.65)]
    if L >= 2:
        chosen += [("hallway", east, -7.4, -7.0, 4.3, 4.9)]
    for id, face, a0, a1, y0, y1 in chosen:
        big = id.startswith("terrace")
        g = 0 if a1 - a0 > 0.9 else grow
        h.pane(f"window-{id}", HO, face, a0 - g, a1 + g, y0 - g, y1 + g, big=big, frame=0.07 if big else 0.05)

    # ── panes of the ground floor and the street end ──
    street_end, street, entrance, garden, east_end, west_end = (-12.5, -1, "z"), (-5.5, -1, "z"), (-8.5, -1, "z"), (2.5, 1, "z"), (0.0, -1, "x"), (16.0, 1, "x")
    h.pane("window-child-1", HO, street_end, 5.0, 6.8, 4.3, 5.9, big=True)
    h.pane("window-child-2", HO, street_end, 8.2, 10.0, 4.3, 5.9, big=True)
    h.pane("window-living-west", HO, west_end, -3.1, 1.3, 0.3, 2.7, big=True)
    h.pane("door-front", HO, entrance, 7.0, 8.0, 0.3, 2.7, sw="burnt-orange-flat", mat="frame")
    h.pane("glazing-dining", HO, garden, 4.4, 7.5, 0.3, 2.7, big=True)
    h.pane("glazing-sliding", "sliding-door", garden, 7.44, 10.6, 0.3, 2.7, big=True, slides=True)
    if L >= 1:
        h.pane("glazing-kitchen", HO, garden, 1.0, 4.0, 0.3, 2.7, big=True)
    h.pane("glazing-living", HO, garden, 11.0, 15.0, 0.3, 2.7, big=True)
    if L >= 1:
        h.pane("window-hall", HO, entrance, 8.2, 10.0, 0.3, 2.7, big=True)
        h.pane("window-clerestory", HO, street, 11.9, 14.7, 1.9, 2.7, big=True)
        h.pane("window-kitchen", HO, east_end, -2.3, 0.9, 1.2, 2.7, big=True)
    if L >= 2:
        h.pane("door-service", HO, street, 1.5, 2.5, 0.3, 2.7, sw="burnt-orange-flat", mat="frame")
        h.pane("window-shower", HO, entrance, 5.0, 5.8, 1.9, 2.7)

    # ── loggia behind its glass railing ──
    t = 0.05 if L >= 1 else 0.08
    if L >= 2:
        h.box("loggia-deck", HO, (4.4, 10.6), (3.4, 3.43), (7.8, 9.4), "burnt-orange-flat", "larch", views=())
    inside = ("plan",) if L else ()
    h.box("loggia-glass-east", HO, (4.4, 6.48), (3.4, 6.1), (7.8 - t, 7.8), "cream", "glass", role="glazing", views=inside)
    if L == 0:
        h.again("loggia-glass-east", 2, (4.12, 0, 0))
    if L >= 1:
        h.box("loggia-glass-west", HO, (8.52, 10.6), (3.4, 6.1), (7.8 - t, 7.8), "cream", "glass", role="glazing", views=inside)
    h.box("loggia-door", "loggia-door", (6.42, 8.58), (3.4, 6.1), (7.74 - t, 7.74), "cream", "glass", role="glazing", views=inside)
    if L >= 2:
        for i, x in enumerate((6.45, 8.55)):
            h.box(f"loggia-fin-{i + 1}", HO, (x - 0.03, x + 0.03), (3.4, 6.1), (7.8, 7.84), "brown-black", "frame", views=())
    h.box("loggia-railing", HO, (4.4, 10.6), (3.4, 4.5), (9.42 - glass, 9.42), "mustard-flat", "safety-glass", views=inside)

    # ── balcony glass and the one pipe on its posts ──
    n = {3: 10, 2: 7, 1: 5, 0: 3}[L]
    if L >= 1:
        turn = lambda x, u: bez((x, 8.57), (x, 8.97), (x + u * 0.33, 9.3), (x + u * 0.73, 9.3), n=(6, 5, 3)[3 - L], last=True)
        outer = [(4.2, -6.0)] + turn(4.2, 1) + turn(10.8, -1)[::-1] + [(10.8, -0.6)]
        inner = [(4.2 + glass, -6.0)] + [(x + glass, z - glass) for x, z in turn(4.2, 1)] + [(x - glass, z - glass) for x, z in turn(10.8, -1)[::-1]] + [(10.8 - glass, -0.6)]
        h.plate("balcony-glass", HO, outer + inner[::-1], 6.87, 7.45, "cream", "safety-glass", role="detail")
    if L >= 2:
        h.box("terrace-glass-end", HO, (4.4, 8.5), (6.55, 7.65), (-6.0, -6.0 + glass), "cream", "safety-glass", role="detail")
    line = bent([(4.2, 6.85, -6.73), (4.2, 7.58, -6.73), (4.2, 7.58, 9.3), (10.8, 7.58, 9.3), (10.8, 7.58, -1.33), (10.8, 6.85, -1.33)], 0.729, n)
    h.tube("pipe", HO, line, (0.12, 0.1, 0.085, 0.085)[L], "burnt-orange-flat", "steel-pure-orange", layer=3)
    east_posts, tip_posts, west_posts = {3: ((-6.0, -3.09, -0.17, 2.74, 5.66, 8.57), (4.93, 7.5, 10.07), (-0.6, 2.46, 5.51, 8.57)), 2: ((1.3, 8.57), (7.5,), (-0.6,))}.get(L, ((), (), ()))
    for i, (x, z) in enumerate([(4.2, z) for z in east_posts] + [(x, 9.3) for x in tip_posts] + [(10.8, z) for z in west_posts]):
        h.post(f"pipe-post-{i + 1:02d}", HO, x, z, [(6.85, 0.045), (7.54, 0.025)], "burnt-orange-flat", "steel-pure-orange", layer=2)

    # ── swing under the garden cantilever (frame of its bone: along the ropes, across the swing, lateral) ──
    rope = (0.08, 0.04, 0.03, 0.03)[L]
    seat = (0.1, 0.06, 0.05, 0.05)[L]
    if L >= 1:
        h.box("swing-rope-near", "swing-seat", (0.0, 2.1 - seat), (-rope / 2, rope / 2), (-0.22 - rope / 2, -0.22 + rope / 2), dark, "rope", local=True)
    h.box("swing-rope-far", "swing-seat", (0.0, 2.1 - seat), (-rope / 2, rope / 2), (0.22 - rope / 2, 0.22 + rope / 2) if L else (-0.12, 0.12), dark, "rope", local=True)
    h.box("swing-seat", "swing-seat", (2.1 - seat, 2.1), (-0.11, 0.11), (-0.28, 0.28), "burnt-orange-flat", "larch", local=True)

    if L >= 1:
        h.box("heat-pump", HO, (-1.05, -0.5), (0.0, 1.0), (-4.8, -3.6), dark, "unit")

    # ── lamp-light glints of the print ──
    if L >= 2:
        h.mark("elevation", "glint-child-1", HO, [(5.9, 5.75), (6.5, 5.75), (5.15, 4.45), (5.15, 5.1)], "mustard-flat", "window-child-1")
        h.mark("elevation", "glint-child-2", HO, [(9.1, 5.75), (9.7, 5.75), (8.35, 4.45), (8.35, 5.1)], "mustard-flat", "window-child-2")
        h.mark("front", "glint-living-west", HO, [(-2.0, 2.55), (-1.2, 2.55), (-2.95, 0.9), (-2.95, 1.8)], "mustard-flat", "window-living-west")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house; the garden corners of the plot are cut round with 2.4 m, the armpits of the veranda T are rounded into boomerangs, the pipe is drawn 170 mm thick on thirteen tapered posts.", "Wahre Masse des Hauses; die Gartenecken des Grundstücks sind mit 2,4 m rund geschnitten, die Achseln des Veranda-T zu Bumerangs gerundet, das Rohr ist 170 mm stark auf dreizehn konischen Pfosten gezeichnet."),
        2: ("As 1:50; the pipe on four tapered posts, rail glass 30 mm thick.", "Wie 1:50; das Rohr auf vier konischen Pfosten, Geländerglas 30 mm stark."),
        1: ("As 1:100; rail glass 50 mm, swing ropes 40 mm and the pipe 200 mm thick, the small windows 0.7 m wide.", "Wie 1:100; Geländerglas 50 mm, Schaukelseile 40 mm und Rohr 200 mm stark, die kleinen Fenster 0,7 m breit."),
        0: ("As 1:200; panes, rail glass and swing ropes 80 mm, the pipe 240 mm thick, the small windows 0.9 m wide.", "Wie 1:200; Scheiben, Geländerglas und Schaukelseile 80 mm, das Rohr 240 mm stark, die kleinen Fenster 0,9 m breit."),
    }[L]
    simplified = {
        3: ("The smooth pigmented concrete is one flat petrol ink without any drawing; every wall is one cut with its parapet, the bridge walls with their legs down to the ground; the panes are cream, lit from inside, in brown-black frames; the soffits print dark as the shadow under the flight.", "Der glatte pigmentierte Beton ist eine flache Petrolfarbe ohne jede Zeichnung; jede Wand ist ein Schnitt samt Brüstung, die Wandscheiben mit ihren Beinen bis zum Boden; die Scheiben sind cremefarben, von innen erleuchtet, in braunschwarzen Rahmen; die Untersichten drucken dunkel als Schatten unter dem Flug."),
        2: ("Against 1:50: the small windows lose their frames, four posts instead of thirteen, one water glint instead of three, the side steps of the veranda, the board ruling and the curb and mullions of the stair house are gone.", "Gegenüber 1:50: die kleinen Fenster verlieren ihre Rahmen, vier statt dreizehn Pfosten, ein statt drei Wasserglanzlichter, die Seitenstufen der Veranda, Dielenraster sowie Sockel und Pfosten des Treppenhauses entfallen."),
        1: ("Against 1:100: frames merge into their panes, the balcony is one ring of glass under the pipe.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, der Balkon ist ein Glasring unter dem Rohr."),
        0: ("Against 1:200: street and sidewalk are one strip, the swing hangs on one broad rope, nine enlarged windows of the bridge walls stand for twelve.", "Gegenüber 1:200: Strasse und Gehweg sind ein Streifen, die Schaukel hängt an einem breiten Seil, neun vergrösserte Fenster der Wandscheiben stehen für zwölf."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty lamp-lit room with a cream floor and a mustard heart), layers of the walls, the stair inside its glass house, joists of the veranda, the service step.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer, erleuchteter Raum mit cremefarbenem Boden und senfgelbem Kern), Wandschichten, die Treppe in ihrem Glashaus, Balken der Veranda, die Stufe der Nebentür."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the service door, the shower window, the window of the hallway, the guards of the two ground terraces, the end glass of the balcony, the pipe posts, the entrance step, all glints.", "Wie 1:100, dazu die Nebentür, das Duschfenster, das Flurfenster, die Brüstungen der beiden unteren Terrassen, das Endglas des Balkons, die Rohrpfosten, die Eingangsstufe, alle Glanzlichter."),
        0: ("As 1:200, and the clerestory, the kitchen window, the sidelight of the hall, the master bath and lower stair window, the kitchen glazing, the balcony glass, the shadow under the flight, the pool frame, the pool bench, the heat pump.", "Wie 1:200, dazu das Oberlicht, das Küchenfenster, das Seitenlicht der Halle, das Bad- und das untere Treppenfenster, die Küchenverglasung, das Balkonglas, der Schatten unter dem Flug, der Beckenrand, die Poolbank, die Wärmepumpe."),
    }[L]
    d = decisions(
        (f"Retro {en}: two crossing bars of smooth grey-petrol concrete, the upper one flying 7 m over the veranda and 4 m over the entrance as bridge walls with a few small windows, each placed for its room, a glazed loggia with glass railing, a glass stair house on the roof, the swing under the garden cantilever, the pool, and one burnt-orange pipe as the railing of the roof balcony.", f"Retro-{de}: zwei gekreuzte Riegel aus glattem graupetrolfarbenem Beton, der obere fliegt 7 m über die Veranda und 4 m über den Eingang als Wandscheiben mit wenigen kleinen Fenstern, jedes für seinen Raum gesetzt, verglaste Loggia mit Glasbrüstung, ein gläsernes Treppenhaus auf dem Dach, die Schaukel unter der Gartenauskragung, das Becken und ein gebranntoranges Rohr als Geländer des Dachbalkons."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
