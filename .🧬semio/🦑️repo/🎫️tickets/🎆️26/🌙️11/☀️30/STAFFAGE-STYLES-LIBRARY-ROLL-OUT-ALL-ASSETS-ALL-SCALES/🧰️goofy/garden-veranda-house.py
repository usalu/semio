"""🧶 A grass-green bungalow in a cream argyle jumper under fat cherry pie roofs pokes its glass nose over the lawn; one sunflower hose stands beside the nose and bends round the roof terrace as its railing."""
import sys
from house_kit import House, soft

SOUTH_WING, EAST_WING, SOUTH_BAR, NORTH, WEST = ("z", -10.0, -1), ("x", -3.0, 1), ("z", 2.4, -1), ("z", 8.9, 1), ("x", -9.5, -1)


def build(scale):
    k = House("garden-veranda-house", scale)
    k.inner, k.boards = ("ink", "gypsum"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # garden plot; a cream apron parts the green house from the green lawn
    P("soil", "site", "shade", "soil", (-17, 17), (-1.3, -0.3), (-16, 16), e=6, role="ground")
    P("lawn", "site", "grass", "lawn", (-17, 17), (-0.5, 0), (-16, 16), e=6, role="ground")
    P("gravel-wing", "site", "cream", "gravel", (-10.3, 1.5), (-0.12, 0.05), (-11.5, 9.4), e=8, role="ground")
    P("gravel-bar", "site", "cream", "gravel", (0, 10.0), (-0.12, 0.05), (-1.8, 9.4), e=8, role="ground")
    if mid:
        P("path", "site", "cream", "paving", (-5.7, -3.5), (-0.12, 0.05), (11.6, 15.6), role="ground")

    # plinth under wing and bar; it ends where the nose takes off
    k.wedge("plinth", "house", "shade", "concrete", soft([(-9.8, -9.3, -3.2, 0.0, 0.7), (8.7, -9.3, -3.2, 0.0, 0.7)], 0.2), e=8)
    P("plinth-bar", "house", "shade", "concrete", (-4.0, 4.5), (0.0, 0.7), (2.6, 8.7), along="x", e=8, ends=(0, 0))

    # the two green soap bars of the L and the nose
    k.wedge("wing", "house", "grass", "skin", soft([(-10, -9.5, -3, 0.5, 4.5), (8.9, -9.5, -3, 0.5, 4.5)], 0.45), e=9)
    k.prism("bar", "house", "grass", "skin", [(-4.0, 0.5, 4.5, 2.4, 8.9), (4.5, 0.5, 4.5, 2.4, 8.9)], e=9)
    if toy:
        k.prism("nose", "cantilever", "grass", "skin", [(4.5, 0.55, 4.45, 2.6, 8.7), (8.0, 0.55, 4.45, 2.6, 8.7)], e=9)
        P("loggia-floor", "cantilever", "grass", "skin", (7.9, 9.5), (0.5, 1.0), (2.45, 8.85), along="x", ends=(0, 1), e=6)
        P("loggia-head", "cantilever", "grass", "skin", (7.9, 9.5), (3.75, 4.4), (2.45, 8.85), along="x", ends=(0, 1), e=6)
        P("beam-south", "cantilever", "grass", "skin", (4.5, 9.5), (0.5, 4.45), (2.4, 2.85), along="x", ends=(0, 1), e=6)
        P("beam-north", "cantilever", "grass", "skin", (4.5, 9.5), (0.5, 4.45), (8.45, 8.9), along="x", ends=(0, 1), e=6)
    else:
        k.prism("nose", "cantilever", "grass", "skin", soft([(4.5, 0.5, 4.5, 2.4, 8.9), (9.5, 0.5, 4.5, 2.4, 8.9)], 0.45, start=False), e=9)

    # pie roofs: a fat cream rim with the cherry filling in it; the terrace over the nose has a lower rim, a cream floor and the raised north wall with its gate
    top = pick(4.95, 4.95, 5.0, 5.1)
    k.wedge("rim-wing", "house", "cream", "coping", soft([(-10.25, -9.75, -2.75, 4.35, top), (9.15, -9.75, -2.75, 4.35, top)], 0.35), e=8)
    k.prism("rim-bar", "house", "cream", "coping", soft([(-4.0, 4.35, top, 2.15, 9.15), (0.85, 4.35, top, 2.15, 9.15)], 0.35, start=False), e=8)
    k.wedge("roof-wing", "house", "cherry", "roof-finish", soft([(-9.7, -9.2, -3.3, 4.6, top + 0.09), (8.6, -9.2, -3.3, 4.6, top + 0.09)], 0.35), e=8)
    k.prism("roof-bar", "house", "cherry", "roof-finish", soft([(-4.0, 4.6, top + 0.09, 2.7, 8.6), (0.35, 4.6, top + 0.09, 2.7, 8.6)], 0.35, start=False), e=8)
    k.prism("rim-nose", "cantilever", "cream", "coping", soft([(0.7, 4.3, 4.62, 2.15, 9.15), (9.75, 4.3, 4.62, 2.15, 9.15)], 0.3, start=False), e=8)
    if mid:
        P("terrace", "cantilever", "shade", "paving", (1.1, 9.2), (4.4, 4.7), (2.75, 8.5), along="x", e=6)
        P("guard-east", "cantilever", "grass", "skin", (2.4, 9.3), (4.4, 5.35), (8.45, 8.95), e=6)
    if toy:
        P("guard-west", "house", "grass", "skin", (0.7, 1.3), (4.4, 5.35), (8.45, 8.95), e=6)

    # the stair along the north face up to the gate of the terrace
    if rich:
        for j in range(7):
            P("roof-step-%d" % j, "house", "cream", "concrete", (-3.5 + 0.84 * j, 2.38), (0.6 + 0.5 * j, 1.15 + 0.5 * j), (8.98, 9.95), e=6)
        P("roof-stair-foot", "house", "cream", "concrete", (-3.6, 2.38), (0, 1.0), (8.98, 9.95), e=6)
        bar("roof-stair-rail", "house", "ink", "steel", (-3.2, 2.35, 9.05), (0.9, 5.0, 9.05), 0.05)
    else:
        k.prism("roof-stair", "house", "cream", "concrete", soft([(-3.6, 0.0, 1.3, 8.95, 9.95), (1.3, 0.0, 4.2, 8.95, 9.95), (2.4, 0.0, 4.2, 8.95, 9.95)], 0.15), e=6)

    # windows, each at its room: gallery and master bedroom to the veranda, the big slider of the dining room, one bubble per desk and bath in the west
    pane("glass-wing-south", "house", SOUTH_WING, (-6.6, -3.9), (0.98, 3.45))
    pane("glass-kitchen", "house", SOUTH_BAR, (-2.0, 0.78), (1.0, 3.45))
    pane("glass-slider", "slider", SOUTH_BAR, (0.72, 3.5), (1.0, 3.45), proud=pick(0.24, 0.27, 0.32, 0.45), sunk=pick(-0.03, -0.03, -0.03, 0.1))
    pane("glass-wing-east-1", "house", EAST_WING, (-8.6, -7.0), (1.0, 3.45))
    pane("glass-wing-east-4", "house", EAST_WING, (-0.05, 1.95), (1.0, 3.45))
    if mid:
        pane("glass-wing-east-2", "house", EAST_WING, (-5.05, -3.05), (1.0, 3.45))
        pane("glass-wing-east-3", "house", EAST_WING, (-2.1, -1.0), (1.0, 3.45))
        pane("glass-child-2", "house", WEST, (-3.0, -1.6), (1.8, 3.45))
        pane("glass-child-1", "house", WEST, (0.0, 1.4), (1.8, 3.45))
        pane("glass-study-west", "house", WEST, (6.5, 7.9), (1.8, 3.45))
        pane("glass-study-north", "house", NORTH, (-8.2, -6.8), (1.8, 3.45))
        pane("door", "house", NORTH, (-5.4, -4.2), (1.0, 3.45), "cherry", "larch", role="body")
        P("canopy", "house", "cream", "concrete", (-5.8, -3.45), (3.5, 3.85), (8.8, 10.35), e=6)
    if toy:
        pane("glass-master-bath", "house", WEST, (-7.25, -6.35), (2.2, 3.45))
        pane("glass-bath", "house", WEST, (-4.3, -3.4), (2.2, 3.45))
        pane("glass-technical", "house", WEST, (3.75, 4.65), (2.2, 3.45))
        pane("door-light", "house", NORTH, (-4.15, -3.62), (1.0, 3.45))

    # three small windows of the nose, one for each seat: reading light and bench in the south, armchair in the north
    g = pick(0.0, 0.05, 0.14, 0.25)
    pane("window-reading", "cantilever", SOUTH_BAR, (5.93 - g, 6.57 + g), (2.12 - g, 2.66 + g), proud=pick(0.12, 0.14, 0.18, 0.26), e=4)
    pane("window-bench", "cantilever", SOUTH_BAR, (8.18 - g, 8.82 + pick(0, 0.05, 0.1, 0.2)), (1.58 - g, 2.24 + g), proud=pick(0.12, 0.14, 0.18, 0.26), sunk=pick(0.55, 0.55, 0.14, 0.14), e=4)
    if mid:
        pane("window-armchair", "cantilever", NORTH, (6.93 - g, 7.57 + g), (1.58 - g, 2.24 + g), proud=pick(0.12, 0.14, 0.18, 0.26), e=4)

    # loggia: glass front with its sliding middle leaf, the bench, the glass plate in front
    if toy:
        for j, z in enumerate((2.85, 4.72, 6.58)):
            P("front-glass-%d" % j, "loggia-slider" if j == 1 else "cantilever", "sky", "glass", (7.96, 8.16) if j != 1 else (7.84, 8.0), (1.0, 3.75), (z, z + 1.87), along="x", role="glazing", near={"f": 0.1} if j == 1 else None)
        k.void("room-loggia", "cantilever", "f", (8.0, 4.75), (8.0, 6.56), (1.02, 3.73))
        P("loggia-railing", "cantilever", "sky", "rail-glass", (9.2, 9.4), (1.0, 2.1), (2.87, 8.43), along="x", role="glazing", e=6)
    else:
        pane("front-glass", "cantilever", ("x", 9.5, 1), (2.95, 8.35), (1.05, 3.75), e=6)
    if rich:
        P("loggia-bench", "cantilever", "shade", "oak", (8.2, 8.65), (0.98, 1.45), (3.0, 4.6), along="z")

    # rooms: every wall is a shell with real openings round a dark room
    k.hollow("wing", (-9.5, -3), (-10, 8.9), (0.5, 4.5), floor=0.97)
    k.hollow("bar", (-3.2, 4.5), (2.4, 8.9), (0.5, 4.5), seams="ew", floor=0.97, reach={"n": (0, 0.38)})
    if toy:
        k.hollow("nose", (4.5, 8.0), (2.4, 8.9), (0.5, 4.45), seams="w", glazed="e", plates="sn", floor=0.98, soffit=True)
        k.plate("beam-south", (4.5, 2.4), (9.5, 2.4), (0.5, 4.45))
        k.plate("beam-north", (9.5, 8.9), (4.5, 8.9), (0.5, 4.45))
    else:
        k.hollow("nose", (4.5, 9.5), (2.4, 8.9), (0.5, 4.5), seams="w", floor=0.98, soffit=True)

    # the argyle jumper: strings of fat rhombi between the windows, one height round the whole house
    size, rows = (pick(0.48, 0.54, 0.66, 0.66), pick(0.84, 0.86, 1.6, 1.6)), pick((1.72, 3.4), (1.72, 3.44), (2.55,), ())
    lay = [("south-wing", "house", SOUTH_WING, pick((-9.0, -7.75), (-8.75, -7.4), (-8.2,), ())),
           ("east-wing", "house", EAST_WING, pick((-9.35, -6.5, -5.55, -2.58, -0.52), (-9.4, -6.02), (-6.02,), ())),
           ("south-bar", "house", SOUTH_BAR, pick((4.02,), (), (), ())),
           ("nose-south", "cantilever", SOUTH_BAR, pick((5.15, 7.38), (5.05, 7.38), (4.95, 7.375), ())),
           ("north", "house", NORTH, pick((-8.8, -6.2, 3.45), (3.4,), (3.45,), ())),
           ("nose-north", "cantilever", NORTH, pick((5.05, 6.2, 8.4), (5.9, 8.5), (5.6,), ())),
           ("west", "house", WEST, pick((-8.75, -5.35, -0.8, 2.1, 3.12, 5.55, 8.42), (-8.75, -5.3, 2.55, 5.55), (-5.3, 3.9), ()))]
    for wall, bone, face, places in lay:
        for j, at in enumerate(places):
            k.rhombi("rhombi-%s-%d" % (wall, j), bone, "cream", "skin", face, at, rows, size, neck=0.05)
    if far:
        k.rhombi("rhombus-south", "house", "cream", "skin", SOUTH_WING, -8.3, (2.45,), (0.85, 1.6), neck=0.06, proud=0.1)
        k.rhombi("rhombus-nose", "cantilever", "cream", "skin", SOUTH_BAR, 7.38, (2.45,), (0.46, 1.6), neck=0.06, proud=0.1)

    # the one traffic-yellow pipe: plumb out of the front garden, over the corner of the nose, round the terrace to the gate wall; three equal bends
    r = pick(0.15, 0.18, 0.23, 0.34)
    k.line("pipe", "cantilever", "sunflower", "pipe-steel", [(9.3, 0.0, 10.05), (9.3, pick(5.3, 5.3, 5.35, 5.5), 10.05), (9.3, pick(5.3, 5.3, 5.35, 5.5), 2.65), (1.0, pick(5.3, 5.3, 5.35, 5.5), 2.65), (1.0, pick(5.3, 5.3, 5.35, 5.5), 8.62)], 1.6, r, near={"e": -0.7})
    if toy:
        P("pipe-foot", "site", "cream", "concrete", (8.82, 9.78), (0.0, 0.14), (9.57, 10.53), e=4)
        k.prism("rail-glass-south", "cantilever", "sky", "rail-glass", soft([(2.5, 4.6, 5.18, 2.6, 2.74), (7.8, 4.6, 5.18, 2.6, 2.74)], 0.12), role="glazing", e=6)
        P("rail-glass-east", "cantilever", "sky", "rail-glass", (9.2, 9.34), (4.6, 5.18), (4.2, 8.4), along="x", role="glazing", e=6)
        P("rail-glass-west", "cantilever", "sky", "rail-glass", (0.94, 1.08), (4.6, 5.18), (4.2, 8.4), along="x", role="glazing", e=6)

    # larch veranda along both inner faces of the L with its seating step and garden steps
    P("deck-wing", "site", "shade", "larch", (-3.0, 0.0), (0, 1.02), (-10.0, 2.4), e=8)
    P("deck-bar", "site", "shade", "larch", (-0.6, 4.5), (0, 1.02), (-0.6, 2.4), e=8)
    if toy:
        P("seat-step-wing", "site", "shade", "larch", (-3.0, 0.9), (0, 0.52), (-10.9, 2.4), e=8)
        P("seat-step-bar", "site", "shade", "larch", (-0.6, 5.4), (0, 0.52), (-1.5, 2.4), e=8)
    if rich:
        P("step-east-0", "site", "shade", "larch", (4.4, 5.95), (0, 0.34), (0.0, 1.8))
        P("step-east-1", "site", "shade", "larch", (4.4, 5.05), (0.4, 0.82), (0.0, 1.8))
        P("step-south-0", "site", "shade", "larch", (-2.4, -0.6), (0, 0.34), (-11.5, -10.0))
        P("step-south-1", "site", "shade", "larch", (-2.4, -0.6), (0.4, 0.82), (-10.55, -9.9))
        P("veranda-table", "site", "cream", "oak", (1.4, 3.6), (1.55, 1.78), (0.25, 1.25), e=4)
        bar("veranda-table-leg", "site", "ink", "oak", (2.5, 0.95, 0.75), (2.5, 1.6, 0.75), 0.12)
        for j, (x, z) in enumerate(((1.95, -0.1), (3.05, -0.1), (1.95, 1.65), (3.05, 1.65))):
            blob("stool-%d" % j, "site", "cherry", "oak", (x, 1.32, z), (0.27, 0.34, 0.27))
    elif mid:
        P("step-east", "site", "shade", "larch", (4.4, 5.95), (0, 0.6), (0.0, 1.8))
        P("step-south", "site", "shade", "larch", (-2.4, -0.6), (0, 0.6), (-11.5, -10.0))

    # entrance podium in the north and the heat pump in the west
    if mid:
        P("podium", "site", "cream", "concrete", (-5.6, -3.6), (0, 0.98), (8.85, 10.3), e=6)
        P("heat-pump", "site", "sky", "unit-steel", (-10.15, -9.5), (0, 1.05), (3.05, 4.35), e=3)
    if rich:
        for j in range(3):
            P("entrance-step-%d" % j, "site", "cream", "concrete", (-5.6, -3.6), (0.0, 0.28 * j + 0.28), (10.2, 11.85 - 0.5 * j), e=6)
        blob("heat-pump-fan", "site", "ink", "unit-steel", (-10.15, 0.55, 3.7), (0.06, 0.32, 0.32))
        blob("door-knob", "house", "sunflower", "steel", (-4.42, 2.1, k.on(NORTH)[0]), (0.09, 0.09, 0.08))
        for j, (x0, x1) in enumerate(((-1.55, -1.0), (1.55, 2.1))):
            z, rank = k.on(SOUTH_BAR, back=j == 0)
            bar("glint-%d" % j, "house" if j == 0 else "slider", "cream", "glass", (x0, 2.35, z), (x1, 3.05, z), 0.07, role="glazing", near=rank)
    elif mid:
        P("entrance-step", "site", "cream", "concrete", (-5.6, -3.6), (0, 0.5), (10.2, 11.85))

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("A grass-green L-shaped bungalow in a cream argyle jumper of fat rhombi under cherry pie roofs pokes its glass-fronted nose 5 m over the lawn; three small windows in the nose each belong to a seat, a stair climbs the north face to the roof terrace, and one sunflower hose stands plumb beside the nose, bends over its corner and runs level round the terrace as its railing.", "Ein grasgrüner L-förmiger Bungalow im cremefarbenen Rautenpullover unter kirschroten Kuchendächern streckt seine verglaste Nase 5 m über den Rasen; drei kleine Fenster der Nase gehören je zu einem Sitzplatz, eine Treppe steigt an der Nordfassade zur Dachterrasse, und ein sonnenblumengelber Schlauch steht lotrecht neben der Nase, biegt über ihre Ecke und läuft waagrecht als Geländer um die Terrasse."),
        ("Every mass is a soap bar with soft corners; the coping is swollen to a fat pie rim, the pipe to %d mm, the pressed rhombi to %d mm width." % (mm(0.15, 0.18, 0.23, 0.34), mm(0.44, 0.5, 0.62, 0.85)), "Jede Masse ist ein Seifenstück mit weichen Ecken; die Abdeckung ist zum dicken Kuchenrand geschwollen, das Rohr auf %d mm, die eingepressten Rauten auf %d mm Breite." % (mm(0.15, 0.18, 0.23, 0.34), mm(0.44, 0.5, 0.62, 0.85))),
        [("The concrete skins and their EPS core are one green bar per wing; the rhombus ornament is a string of two big rhombi wherever the wall is free of windows; the roof stair is seven fat steps.", "Die Betonschalen und ihr EPS-Kern sind ein grüner Riegel je Flügel; das Rautenornament ist eine Kette aus zwei grossen Rauten, wo die Wand frei von Fenstern ist; die Dachtreppe besteht aus sieben dicken Stufen."),
         ("Fewer and fatter strings of rhombi, the roof stair as one wedge, one step per garden stair.", "Weniger und dickere Rautenketten, die Dachtreppe als ein Keil, eine Stufe je Gartentreppe."),
         ("One tall rhombus per wall field, the nose as one bar with one glass bubble at its tip, the veranda as one deck.", "Eine hohe Raute je Wandfeld, die Nase als ein Riegel mit einer Glasblase an der Spitze, die Veranda als ein Deck."),
         ("Two giant rhombi, two windows in the nose, the L, the stair wedge, the deck and the hose.", "Zwei Riesenrauten, zwei Fenster in der Nase, das L, der Treppenkeil, das Deck und der Schlauch.")],
        [("Frames, sills, linings, interior and most of the small rhombi of the ornament.", "Rahmen, Simse, Laibungen, Innenraum und die meisten kleinen Rauten des Ornaments."),
         ("Table and stools, glints, bench, fan, knob, handrail of the roof stair.", "Tisch und Hocker, Glanzlichter, Bank, Ventilator, Knauf, Handlauf der Dachtreppe."),
         ("The bath windows, the side light of the door, loggia parts, railing glass, seating step.", "Die Badfenster, das Seitenlicht der Tür, Loggiateile, Geländerglas, Sitzstufe."),
         ("Path, heat pump, entrance, garden steps, the windows away from the garden.", "Weg, Wärmepumpe, Eingang, Gartenstufen, die Fenster abseits des Gartens.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
