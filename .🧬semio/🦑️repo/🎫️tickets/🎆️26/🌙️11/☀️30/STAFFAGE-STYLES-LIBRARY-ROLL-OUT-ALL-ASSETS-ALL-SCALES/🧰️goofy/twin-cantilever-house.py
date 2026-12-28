"""🐳 Two sky-blue whale bars cross each other, smooth as rubber: the upper one sticks out over the street and over the veranda, lit cream windows sit where somebody sleeps, bathes or reads, and one cherry hose rails the roof deck in a single line."""
import sys
from house_kit import House, soft

EAST, WEST, STREET, GARDEN = ("x", 4.0, -1), ("x", 11.0, 1), ("z", -12.5, -1), ("z", 2.5, 1)
ENTRANCE, YARD = ("z", -8.5, -1), ("z", -5.5, -1)


def build(scale):
    k = House("twin-cantilever-house", scale)
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # plot: soil, lawn, pavement and street
    P("soil", "site", "shade", "soil", (-6, 22), (-2.25, -0.3), (-17.5, 17.5), e=26, role="ground")
    P("lawn", "site", "grass", "lawn", (-6, 22), (-0.5, 0), (-15.2, 17.5), e=10, role="ground")
    P("street", "site", "ink", "asphalt", (-6, 22), (-0.6, -0.1), (-17.45, -16.4), e=6, role="ground")
    if mid:
        P("sidewalk", "site", "cream", "paving", (-6, 22), (-0.5, 0.03), (-16.6, -14.9), e=6, role="ground")
        P("forecourt", "site", "cream", "paving", (4.0, 11.0), (-0.1, 0.06), (-12.5, -8.4), role="ground")
        P("entrance-podium", "site", "cream", "paving", (6.0, 10.2), (-0.1, 0.3), (-9.8, -8.4), role="ground")
    if toy:
        P("path", "site", "cream", "paving", (6.4, 8.1), (-0.1, 0.06), (-15.1, -12.3), role="ground")
        P("drive", "site", "cream", "paving", (11.0, 14.0), (-0.1, 0.06), (-15.1, -8.9), role="ground")
    if rich:
        P("service-yard", "site", "cream", "paving", (1.2, 4.0), (-0.1, 0.06), (-10.1, -5.5), role="ground")

    # lap pool beyond the veranda
    P("pool-coping", "site", "cream", "stone", (1.7, 14.3), (-0.3, 0.17), (10.3, 14.5), e=8, role="ground")
    P("pool-water", "pool-water", "sky", "water", (2.05, 13.95), (-0.4, 0.2), (10.65, 14.15), e=8, role="ground")

    # larch veranda: strip along the bar, tongue under the swing, low deck along the pool
    h = pick(0.32, 0.34, 0.4, 0.5)
    P("deck-strip", "site", "shade", "larch", (0, 16), (0, h), (2.4, 5.7), e=8)
    if mid:
        P("deck-tongue", "site", "shade", "larch", (4, 11), (0, h), (5.3, 7.9), e=8)
        P("pool-deck", "site", "shade", "larch", (1.7, 14.3), (0, pick(0.16, 0.17, 0.2, 0.24)), (7.9, 10.3), e=8)
    if rich:
        P("step-east", "site", "shade", "larch", (0.1, 3.9), (0, 0.18), (5.5, 6.1))
        P("step-west", "site", "shade", "larch", (11.1, 15.9), (0, 0.18), (5.5, 6.1))
        P("pool-bench", "site", "cherry", "larch", (1.7, 3.9), (0.12, 0.62), (7.9, 8.45), e=4)

    # the ground bar with the entrance box, one smooth sky skin
    k.prism("ground-bar", "house", "sky", "skin", soft([(0.0, 0.0, 3.55, -5.5, 2.5), (16.0, 0.0, 3.55, -5.5, 2.5)], 0.5), e=9)
    P("entrance-box", "house", "sky", "skin", (4, 11), (0, 3.2), (-8.5, -5.2), e=9)

    # the upper bar: 4 m over the entrance, 7 m over the veranda; at the garden end two bridge walls, floor and head frame the loggia
    lo, hi = 2.85, 6.7
    k.wedge("upper-bar", "house", "sky", "skin", [(-8.5, 4, 11, lo, hi), (2.5, 4, 11, lo, hi)], e=9)
    k.wedge("street-nose", "street-cantilever", "sky", "skin", soft([(-12.5, 4, 11, lo, hi), (-8.5, 4, 11, lo, hi)], 0.5, end=False), e=9)
    if toy:
        k.wedge("garden-nose", "garden-cantilever", "sky", "skin", [(2.5, 4.2, 10.8, lo + 0.05, hi - 0.05), (7.7, 4.2, 10.8, lo + 0.05, hi - 0.05)], e=9)
        P("bridge-wall-east", "garden-cantilever", "sky", "skin", (4, 4.45), (lo, hi), (2.5, 9.5), along="z", ends=(0, 1), e=6)
        P("bridge-wall-west", "garden-cantilever", "sky", "skin", (10.55, 11), (lo, hi), (2.5, 9.5), along="z", ends=(0, 1), e=6)
        P("loggia-floor", "garden-cantilever", "sky", "skin", (4.05, 10.95), (lo, 3.4), (7.6, 9.5), along="z", ends=(0, 1), e=6)
        P("loggia-head", "garden-cantilever", "sky", "skin", (4.05, 10.95), (6.1, hi), (7.6, 9.5), along="z", ends=(0, 1), e=6)
    else:
        k.wedge("garden-nose", "garden-cantilever", "sky", "skin", soft([(2.5, 4, 11, lo, hi), (9.5, 4, 11, lo, hi)], 0.5, start=False), e=9)

    # fat cream copings; sunflower gravel fills the low roofs and the street end, larch planks the roof deck
    rim = pick(7.0, 7.0, 7.05, 7.12)
    k.prism("rim-east", "house", "cream", "aluminium", soft([(-0.2, 3.4, 3.88, -5.7, 2.7), (4.1, 3.4, 3.88, -5.7, 2.7)], 0.3, end=False), e=8)
    k.prism("rim-west", "house", "cream", "aluminium", soft([(10.9, 3.4, 3.88, -5.7, 2.7), (16.2, 3.4, 3.88, -5.7, 2.7)], 0.3, start=False), e=8)
    k.prism("roof-east", "house", "sunflower", "pavers", soft([(0.35, 3.5, 3.97, -5.15, 2.15), (4.05, 3.5, 3.97, -5.15, 2.15)], 0.3, end=False), e=8)
    k.prism("roof-west", "house", "sunflower", "pavers", soft([(10.95, 3.5, 3.97, -5.15, 2.15), (15.65, 3.5, 3.97, -5.15, 2.15)], 0.3, start=False), e=8)
    k.wedge("rim-upper", "house", "cream", "aluminium", [(-8.5, 3.8, 11.2, 6.55, rim), (2.5, 3.8, 11.2, 6.55, rim)], e=8)
    k.wedge("rim-street", "street-cantilever", "cream", "aluminium", soft([(-12.7, 3.8, 11.2, 6.55, rim), (-8.5, 3.8, 11.2, 6.55, rim)], 0.3, end=False), e=8)
    k.wedge("rim-garden", "garden-cantilever", "cream", "aluminium", soft([(2.5, 3.8, 11.2, 6.55, rim), (9.7, 3.8, 11.2, 6.55, rim)], 0.3, start=False), e=8)
    k.wedge("roof-street", "house", "sunflower", "roofing", soft([(-12.15, 4.35, 10.65, 6.7, rim + 0.08), (-6.1, 4.35, 10.65, 6.7, rim + 0.08)], 0.3), e=8)
    k.wedge("roof-deck", "house", "shade", "larch", soft([(-5.95, 4.35, 10.65, 6.7, rim + 0.08), (9.15, 4.35, 10.65, 6.7, rim + 0.08)], 0.3), e=8)

    # ground floor: sliding glass between the wall lines, one long bubble per room
    lit = "cream"
    pane("glass-dining", "house", GARDEN, (4.45, 7.52), (0.32, 2.72), lit)
    pane("glass-slider", "sliding-door", GARDEN, (7.48, 10.55), (0.32, 2.72), lit, proud=pick(0.24, 0.27, 0.32, 0.42), sunk=pick(-0.03, -0.03, -0.03, 0.1))
    if mid:
        pane("glass-kitchen", "house", GARDEN, (1.0, 4.0), (0.32, 2.72), lit)
        pane("glass-living", "house", GARDEN, (11.0, 15.0), (0.32, 2.72), lit)
        pane("glass-living-west", "house", ("x", 16.0, 1), (-3.1, 1.3), (0.3, 2.72), lit)
        pane("glass-kitchen-east", "house", ("x", 0.0, -1), (-2.3, 0.9), (1.2, 2.72), lit)
        pane("glass-clerestory", "house", YARD, (11.9, 14.7), (1.88, 2.72), lit)
        pane("door", "house", ENTRANCE, (6.95, 8.05), (0.3, 2.72), "cherry", "frame", role="body")
        pane("glass-hall", "house", ENTRANCE, (8.2, 10.0), (0.3, 2.72), lit)
    if toy:
        pane("service-door", "house", YARD, (1.45, 2.55), (0.3, 2.72), "cherry", "frame", role="body")
        pane("glass-bath", "house", ENTRANCE, (4.95, 5.85), (1.85, 2.72), lit)

    # street end of the upper bar: one window per child, over the desk
    g = pick(0.0, 0.05, 0.15, 0.3)
    pane("window-child-1", "street-cantilever", STREET, (5.0, 6.85 + g / 2), (4.25, 5.95), lit, proud=pick(0.12, 0.14, 0.18, 0.3))
    pane("window-child-2", "street-cantilever", STREET, (8.15 - g / 2, 10.0), (4.25, 5.95), lit, proud=pick(0.12, 0.14, 0.18, 0.3))

    # bridge walls: few windows, each for one place of the room behind it; they grow with the scale, never in number
    east = [("bed", "street-cantilever", -10.95, -10.25, 4.25, 4.95, 500), ("hallway", "house", -7.42, -6.98, 4.25, 4.95, 100), ("bath", "house", -5.85, -4.75, 4.5, 5.7, 200),
            ("terrace-door", "house", -3.12, -1.48, 3.6, 5.95, 200), ("master-bath", "house", 0.15, 1.25, 4.5, 5.7, 200), ("armchair", "garden-cantilever", 6.55, 7.25, 4.25, 4.95, 500)]
    west = [("desk", "street-cantilever", -11.65, -10.95, 4.25, 4.95, 500), ("stair-high", "house", -6.35, -5.65, 4.95, 5.65, 200), ("stair-low", "house", -3.95, -3.25, 4.25, 4.95, 100),
            ("terrace-door", "house", -1.72, -0.08, 3.6, 5.95, 200), ("bedside", "garden-cantilever", 4.85, 5.55, 4.42, 4.98, 500), ("loggia", "garden-cantilever", 8.25, 8.95, 4.25, 4.95, 200)]
    for side, face, row in (("east", EAST, east), ("west", WEST, west)):
        for name, bone, a, b, y0, y1, last in row:
            if scale <= last:
                d = 0.0 if name == "terrace-door" else g
                pane("window-%s-%s" % (name, side), bone, face, (a - d, b + d), (y0 - d, y1 + d), lit, proud=pick(0.12, 0.14, 0.18, 0.3), sunk=0.6 if toy and name == "loggia" else 0.14, e=4)

    # loggia at the garden end: glass front with its sliding leaf, seat, glass plate
    if toy:
        P("loggia-glass-east", "garden-cantilever", lit, "glass", (4.45, 6.5), (3.4, 6.1), (7.66, 7.86), along="z", role="glazing")
        P("loggia-glass-west", "garden-cantilever", lit, "glass", (8.5, 10.55), (3.4, 6.1), (7.66, 7.86), along="z", role="glazing")
        P("loggia-door", "loggia-door", lit, "glass", (6.42, 8.58), (3.4, 6.1), (7.82, 8.0), along="z", role="glazing")
        P("loggia-railing", "garden-cantilever", "sky", "safety-glass", (4.47, 10.53), (3.4, 4.5), (9.22, 9.42), along="z", role="glazing", e=6)
    else:
        END = ("z", 9.5, 1)
        pane("loggia-glass-east", "garden-cantilever", END, (4.6, 6.5), (3.45, 6.0), lit)
        pane("loggia-glass-west", "garden-cantilever", END, (8.5, 10.4), (3.45, 6.0), lit)
        pane("loggia-door", "loggia-door", END, (6.42, 8.58), (3.45, 6.0), lit)
    if rich:
        P("loggia-seat", "garden-cantilever", "cherry", "furniture", (9.6, 10.4), (3.38, 3.95), (8.2, 9.0), e=4)

    # the one pure orange pipe: up from its foot in the east, round the tip of the deck, down to its foot in the west, four equal bends
    r, y, c = pick(0.14, 0.17, 0.22, 0.31), pick(7.85, 7.9, 8.05, 8.35), pick(0.75, 0.8, 0.9, 1.05)
    k.line("pipe", "house", "cherry", "steel-pure-orange", [(4.2, rim - 0.12, -6.73), (4.2, y, -6.73), (4.2, y, 9.3), (10.8, y, 9.3), (10.8, y, -1.33), (10.8, rim - 0.12, -1.33)], c, r)
    if rich:
        for j, z in enumerate((-3.0, 0.4, 3.8, 7.2)):
            bar("pipe-post-east-%d" % j, "house", "cherry", "steel-pure-orange", (4.2, 6.95, z), (4.2, 7.8, z), 0.1)
        for j, z in enumerate((1.4, 4.3, 7.2)):
            bar("pipe-post-west-%d" % j, "house", "cherry", "steel-pure-orange", (10.8, 6.95, z), (10.8, 7.8, z), 0.1)
        for j, x in enumerate((6.3, 8.7)):
            bar("pipe-post-tip-%d" % j, "house", "cherry", "steel-pure-orange", (x, 6.95, 9.3), (x, 7.8, 9.3), 0.1)
    if toy:
        k.wedge("deck-glass-east", "house", "sky", "safety-glass", soft([(-5.9, 4.13, 4.27, 6.98, 7.72), (8.3, 4.13, 4.27, 6.98, 7.72)], 0.12), e=6, role="glazing")
        k.wedge("deck-glass-west", "house", "sky", "safety-glass", soft([(-0.5, 10.73, 10.87, 6.98, 7.72), (8.3, 10.73, 10.87, 6.98, 7.72)], 0.12), e=6, role="glazing")
        k.prism("deck-glass-tip", "house", "sky", "safety-glass", soft([(5.1, 6.98, 7.72, 9.23, 9.37), (9.9, 6.98, 7.72, 9.23, 9.37)], 0.12), e=6, role="glazing")
    if rich:
        P("terrace-guard-east", "house", "sky", "safety-glass", (0.05, 0.22), (3.8, 4.5), (-5.2, 2.2), along="x", role="glazing", e=6)
        P("terrace-guard-west", "house", "sky", "safety-glass", (15.78, 15.95), (3.8, 4.5), (-5.2, 2.2), along="x", role="glazing", e=6)

    # rooms: every wall is a shell with real openings round a dark room
    k.hollow("ground-bar", (0, 16), (-5.5, 2.5), (0, 3.55), floor=0.3)
    if mid:
        k.hollow("entrance-box", (4, 11), (-8.5, -5.2), (0, 3.2), seams="n", floor=0.3)
    k.hollow("upper-bar", (4, 11), (-8.5, 2.5), (lo, hi), seams="sn", floor=3.5)
    k.hollow("street-nose", (4, 11), (-12.5, -8.5), (lo, hi), seams="n", soffit=True)
    if toy:
        k.hollow("garden-nose", (4, 11), (2.5, 7.7), (lo, hi), seams="s", glazed="n", plates="ew", floor=3.4, soffit=True)
        k.plate("bridge-wall-east", (4, 9.5), (4, 2.5), (lo, hi))
        k.plate("bridge-wall-west", (11, 2.5), (11, 9.5), (lo, hi))
    else:
        k.hollow("garden-nose", (4, 11), (2.5, 9.5), (lo, hi), seams="s", floor=3.4, soffit=True)

    # glazed stair house: a lit cream bubble with a sunflower cap
    k.wedge("stair-house", "house", lit, "glass", soft([(-6.0, 8.5, 10.6, 6.8, 8.95), (-0.5, 8.5, 10.6, 6.8, 8.95)], 0.3), e=6, role="glazing")
    if mid:
        P("stair-house-roof", "house", "sunflower", "aluminium", (8.3, 10.8), (8.8, 9.12), (-6.2, -0.3), along="z", e=6)
    if rich:
        P("stair-house-door", "house", "sky", "glass", (9.5, 10.45), (7.05, 8.72), (-0.6, -0.42), along="z", role="glazing")

    # the swing under the long cantilever
    rope, a, w = pick(0.035, 0.04, 0.05, 0.07), pick(0.1, 0.11, 0.14, 0.2), pick(0.36, 0.38, 0.42, 0.52)
    k.own_bar("swing-rope-near", "swing-seat", "ink", "rope", (0.0, 0.0, -0.23), (2.07, 0.0, -0.23), rope)
    k.own_bar("swing-rope-far", "swing-seat", "ink", "rope", (0.0, 0.0, 0.23), (2.07, 0.0, 0.23), rope)
    k.own_pillow("swing-seat", "swing-seat", "cherry", "larch", [(2.1 - a, 0, 0.36 * w, w * 0.85), (2.1 - 0.5 * a, 0, 0.6 * w, w), (2.1 + 0.5 * a, 0, 0.6 * w, w), (2.1 + a, 0, 0.36 * w, w * 0.85)])

    # heat pump at the east gable
    if rich:
        P("heat-pump", "site", "cream", "unit", (-1.1, -0.45), (0, 1.05), (-4.85, -3.55), e=3)
        blob("heat-pump-fan", "site", "ink", "unit", (-1.1, 0.55, -4.2), (0.06, 0.32, 0.32))
        at, rank = k.on(ENTRANCE)
        blob("door-knob", "house", "sunflower", "steel", (7.8, 1.4, at), (0.09, 0.09, 0.08), near=rank)
        for j, (x0, x1, back) in enumerate(((5.0, 5.55, True), (8.1, 8.65, False), (11.7, 12.25, False))):
            z = k.on(GARDEN, back)[0]
            bar("glint-%d" % j, "sliding-door" if j == 1 else "house", "sky", "glass", (x0, 1.6, z), (x1, 2.3, z), 0.07, role="glazing")

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("Two smooth sky-blue whale bars cross on a garden plot: the upper one floats 4 m over the entrance and 7 m over the larch veranda with its swing, ends in a loggia behind a glass plate, and has a handful of lit cream windows, each placed for a bed, a bath, a desk or an armchair; one cherry hose rises from the roof deck, runs round its tip and goes down again as the railing.", "Zwei glatte himmelblaue Walriegel kreuzen sich auf einem Gartengrundstück: der obere schwebt 4 m über dem Eingang und 7 m über der Lärchenveranda mit ihrer Schaukel, endet in einer Loggia hinter einer Glasplatte und hat eine Handvoll erleuchtete cremefarbene Fenster, jedes für ein Bett, ein Bad, einen Schreibtisch oder einen Sessel gesetzt; ein kirschroter Schlauch steigt aus dem Dachdeck, läuft um dessen Spitze und geht als Geländer wieder hinunter."),
        ("Every mass is a soap bar with soft corners and one smooth skin; the copings are swollen to fat cream rims, the pipe to %d mm; the single windows of the bridge walls grow with the scale." % mm(0.14, 0.17, 0.22, 0.31), "Jede Masse ist ein Seifenstück mit weichen Ecken und einer glatten Haut; die Abdeckungen sind zu dicken cremefarbenen Rändern geschwollen, das Rohr auf %d mm; die einzelnen Fenster der Wandscheiben wachsen mit dem Massstab." % mm(0.14, 0.17, 0.22, 0.31)),
        [("The concrete skins and their EPS core are one bar per wing; the loggia is a floor, a head, two bridge walls and three glass bubbles; nine of the thirteen pipe posts are drawn.", "Die Betonschalen und ihr EPS-Kern sind ein Riegel je Flügel; die Loggia ist ein Boden, ein Sturz, zwei Wandscheiben und drei Glasblasen; neun der dreizehn Rohrpfosten sind gezeichnet."),
         ("The pipe runs without posts over its glass plates, one step per deck.", "Das Rohr läuft ohne Pfosten über seinen Glasplatten, eine Stufe je Deck."),
         ("The garden nose is one bar with three glass bubbles at its tip, the pipe is the whole railing.", "Die Gartennase ist ein Riegel mit drei Glasblasen an der Spitze, das Rohr ist das ganze Geländer."),
         ("The cross of two bars, two swollen windows per cantilever side, the glass tip, pool, swing and hose.", "Das Kreuz aus zwei Riegeln, zwei geschwollene Fenster je Kragarmseite, die Glasspitze, Becken, Schaukel und Schlauch.")],
        [("Frames, linings, interior, furniture except one seat.", "Rahmen, Laibungen, Innenraum, Möbel bis auf einen Sitz."),
         ("Posts, glints, bench, seat, deck steps, heat pump, stair house door.", "Pfosten, Glanzlichter, Bank, Sitz, Deckstufen, Wärmepumpe, Tür des Treppenhauses."),
         ("Drive, yard, service door, bath window of the entrance, railing glass, two narrow windows of the bridge walls.", "Einfahrt, Hof, Nebentür, Badfenster beim Eingang, Geländerglas, zwei schmale Fenster der Wandscheiben."),
         ("Pavement, paths, entrance, the windows of kitchen and living room, the bath and stair windows.", "Gehweg, Wege, Eingang, die Fenster von Küche und Wohnraum, die Bad- und Treppenfenster.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
