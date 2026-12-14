"""🎨 Two cream bars cross under cherry roofs: the upper one sticks out both ways, with bubble rows, a glass nose, a sunflower hose railing and a swing."""
import sys
from house_kit import House


def build(scale):
    k = House("twin-cantilever-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500

    # plot: soil, lawn, pavement and street
    P("soil", "site", "shade", "soil", (-6, 22), (-3, -0.3), (-17.5, 17.5), e=6, role="ground")
    P("lawn", "site", "grass", "lawn", (-6, 22), (-0.5, 0), (-15.2, 17.5), e=6, role="ground")
    if scale <= 200:
        P("sidewalk", "site", "cream", "paving", (-6, 22), (-0.5, 0.03), (-16.6, -14.9), e=6, role="ground")
    P("street", "site", "ink", "asphalt", (-6, 22), (-0.6, -0.1), (-17.5, -16.4), e=6, role="ground")
    if scale <= 200:
        P("path", "site", "cream", "paving", (5.2, 6.6), (-0.1, 0.06), (-15.1, -9.9), role="ground")
        P("entrance-podium", "site", "cream", "paving", (4.9, 6.9), (-0.1, 0.3), (-10.05, -8.4), role="ground")

    # lap pool beyond the veranda
    P("pool-coping", "site", "cream", "stone", (1.55, 14.45), (-0.3, 0.07), (10.15, 14.65), role="ground")
    P("pool-water", "pool-water", "sky", "water", (2.0, 14.0), (-0.4, 0.13), (10.6, 14.2), role="ground")
    if rich:
        P("pool-box", "site", "shade", "larch", (14.8, 15.6), (0, 0.62), (10.8, 11.6))

    # larch veranda: strip along the bar, tongue to the pool
    P("deck-strip", "site", "shade", "larch", (0, 16), (0, pick(0.34, 0.36, 0.4, 0.5)), (2.4, 5.7))
    if scale <= 200:
        P("deck-tongue", "site", "shade", "larch", (4, 11), (0, pick(0.34, 0.36, 0.4, 0.5)), (5.3, 9.8))
    if rich:
        P("step-east", "site", "shade", "larch", (0.1, 3.9), (0, 0.18), (5.5, 6.1))
        P("step-west", "site", "shade", "larch", (11.1, 15.9), (0, 0.18), (5.5, 6.1))
        P("step-pool", "site", "shade", "larch", (4.1, 10.9), (0, 0.18), (9.6, 10.25))

    # ground bar and entrance box
    P("ground-bar", "house", "cream", "concrete", (0, 16), (0, 3.3), (-5.5, 2.5))
    P("entrance-box", "house", "cream", "concrete", (4, 11), (0, 3.2), (-8.5, -5.2))
    P("roof-east", "house", "cherry", "roofing", (-0.25, 4.1), (3.1, 3.9), (-5.75, 2.75))
    P("roof-west", "house", "cherry", "roofing", (10.9, 16.25), (3.1, 3.9), (-5.75, 2.75))

    # upper bar: 4 m over the entrance, 7 m over the veranda
    P("upper-bar", "house", "cream", "concrete", (4, 11), (3.0, 6.3), (-8.5, 2.5), along="z", ends=(0, 0))
    P("street-nose", "street-cantilever", "cream", "concrete", (4, 11), (3.0, 6.3), (-12.5, -8.5), along="z", ends=(1, 0))
    if toy:
        P("garden-nose", "garden-cantilever", "cream", "concrete", (4, 11), (3.0, 6.3), (2.5, 7.9), along="z", ends=(0, 0))
        P("loggia-floor", "garden-cantilever", "cream", "concrete", (4, 11), (3.0, 3.45), (7.7, 9.5))
        P("loggia-wall-east", "garden-cantilever", "cream", "concrete", (4, 4.45), (3.2, 6.3), (7.7, 9.5))
        P("loggia-wall-west", "garden-cantilever", "cream", "concrete", (10.55, 11), (3.2, 6.3), (7.7, 9.5))
    else:
        P("garden-nose", "garden-cantilever", "cream", "concrete", (4, 11), (3.0, 6.3), (2.5, 9.5), along="z", ends=(0, 1))
    top = pick(6.9, 6.9, 6.95, 7.0)
    P("roof-upper", "house", "cherry", "roofing", (3.75, 11.25), (6.1, top), (-8.5, 2.5), along="z", ends=(0, 0))
    P("roof-street", "street-cantilever", "cherry", "roofing", (3.75, 11.25), (6.1, top), (-12.75, -8.5), along="z", ends=(1, 0))
    P("roof-garden", "garden-cantilever", "cherry", "roofing", (3.75, 11.25), (6.1, top), (2.5, 9.75), along="z", ends=(0, 1))

    # glazing of the ground floor
    if scale <= 200:
        P("glass-dining", "house", "sky", "glass", (5.06, 7.5), (0.36, 2.64), (2.36, 2.6), along="z", role="glazing")
    P("glass-slider", "sliding-door", "sky", "glass", (7.5, 9.94), (0.36, 2.64), (2.5, pick(2.76, 2.8, 2.85, 2.95)), along="z", role="glazing")
    if scale <= 200:
        P("glass-office", "house", "sky", "glass", (0.96, 3.44), (0.36, 2.64), (2.36, 2.62), along="z", role="glazing")
        P("glass-living", "house", "sky", "glass", (11.66, 15.14), (0.36, 2.64), (2.36, 2.62), along="z", role="glazing")
        P("glass-living-west", "house", "sky", "glass", (15.88, 16.13), (0.36, 2.64), (-3.44, 0.44), along="x", role="glazing")
        P("door", "house", "cherry", "frame", (5.4, 6.4), (0.3, 2.4), (-8.64, -8.38), along="z")
        P("glass-clerestory", "house", "sky", "glass", (11.86, 14.94), (1.85, 2.65), (-5.63, -5.38), along="z", role="glazing")
    if toy:
        P("glass-office-east", "house", "sky", "glass", (-0.13, 0.12), (1.26, 2.54), (-0.84, 1.24), along="x", role="glazing")
        P("glass-bath", "house", "sky", "glass", (1.26, 2.74), (1.85, 2.65), (-5.63, -5.38), along="z", role="glazing")
        P("glass-technical", "house", "sky", "glass", (8.46, 9.54), (1.85, 2.65), (-8.63, -8.38), along="z", role="glazing")

    # street end of the upper bar: two bedroom windows
    if scale <= 200:
        P("glass-bedroom-0", "street-cantilever", "sky", "glass", (4.66, 7.24), (3.46, 5.84), (-12.64, -12.38), along="z", role="glazing")
        P("glass-bedroom-1", "street-cantilever", "sky", "glass", (7.76, 10.34), (3.46, 5.84), (-12.64, -12.38), along="z", role="glazing")
    else:
        P("glass-bedroom", "street-cantilever", "sky", "glass", (4.9, 10.1), (3.6, 5.7), (-12.75, -12.4), along="z", role="glazing")

    # rows of tiny windows in the bridge walls, swollen to bubbles
    zs = pick((-11.3, -9.7, -8.1, -6.5, -4.9, -3.3, -1.7, -0.1, 1.5, 3.1, 4.7, 6.3), (-11.3, -7.78, -4.26, -0.74, 2.78, 6.3), (-10.5, -3.3, 3.9, 6.3), (-11.0, -5.2, 0.6, 6.4))
    r = pick(0.3, 0.34, 0.45, 0.62)
    for j, z in enumerate(zs):
        bone = "street-cantilever" if z < -8.5 else "garden-cantilever" if z > 2.5 else "house"
        for side, x in (("east", 4.0), ("west", 11.0)):
            blob("porthole-%s-%d" % (side, j), bone, "sky", "glass", (x, 4.9, z), (pick(0.12, 0.14, 0.2, 0.3), r, r), role="glazing")

    # loggia at the garden end: frameless glass front, sliding door, glass plate railing
    if toy:
        P("loggia-glass-east", "garden-cantilever", "sky", "glass", (4.45, 6.48), (3.4, 6.1), (7.83, 8.07), along="z", role="glazing")
        P("loggia-glass-west", "garden-cantilever", "sky", "glass", (8.52, 10.55), (3.4, 6.1), (7.83, 8.07), along="z", role="glazing")
        P("loggia-door", "loggia-door", "sky", "glass", (6.42, 8.58), (3.4, 6.1), (7.62, 7.86), along="z", role="glazing")
        P("loggia-railing", "garden-cantilever", "sky", "safety-glass", (4.45, 10.55), (3.4, 4.5), (9.3, 9.52), along="z", role="glazing")
    else:
        P("loggia-glass", "garden-cantilever", "sky", "glass", (4.6, 6.4), (3.5, 5.9), (9.3, pick(0, 0, 9.62, 9.75)), along="z", role="glazing")
        P("loggia-glass-1", "garden-cantilever", "sky", "glass", (8.6, 10.4), (3.5, 5.9), (9.3, pick(0, 0, 9.62, 9.75)), along="z", role="glazing")
        P("loggia-door", "loggia-door", "sky", "glass", (6.42, 8.58), (3.5, 5.9), (9.4, pick(0, 0, 9.72, 9.9)), along="z", role="glazing")

    # roof balcony over the garden nose: the curved orange pipe railing
    k.pipe("pipe", "garden-cantilever", "sunflower", "steel-pure-orange", [(4.2, top - 0.1, 2.8), (4.2, 7.3, 2.95), (4.2, 7.58, 3.5), (4.2, 7.58, 8.4), (4.45, 7.58, 9.05), (5.1, 7.58, 9.3), (9.9, 7.58, 9.3), (10.55, 7.58, 9.05), (10.8, 7.58, 8.4), (10.8, 7.58, 3.5), (10.8, 7.3, 2.95), (10.8, top - 0.1, 2.8)], pick(0.14, 0.17, 0.21, 0.3))
    if toy:
        for j, z in enumerate(pick((5.1, 6.7), (5.9,), (), ())):
            bar("pipe-post-east-%d" % j, "garden-cantilever", "sunflower", "steel-pure-orange", (4.2, 6.9, z), (4.2, 7.5, z), 0.08)
            bar("pipe-post-west-%d" % j, "garden-cantilever", "sunflower", "steel-pure-orange", (10.8, 6.9, z), (10.8, 7.5, z), 0.08)
        P("balcony-glass-tip", "garden-cantilever", "sky", "safety-glass", (4.6, 10.4), (6.85, 7.45), (9.2, 9.38), along="z", role="glazing")
    if scale <= 200:
        P("terrace-glass-east", "house", "sky", "safety-glass", (4.1, 4.3), (6.8, 7.6), (-5.5, 2.5), along="x", role="glazing")
        P("terrace-glass-west", "house", "sky", "safety-glass", (10.7, 10.9), (6.8, 7.6), (-5.5, 2.5), along="x", role="glazing")
        P("terrace-glass-end", "house", "sky", "safety-glass", (4.4, 10.6), (6.8, 7.6), (-5.6, -5.4), along="z", role="glazing")
    if toy:
        P("hatch-lid", "house", "sky", "safety-glass", (4.5, 5.6), (6.8, 7.12), (-3.2, 0.96), role="glazing")

    # the swing under the 7 m cantilever
    rope = pick(0.03, 0.035, 0.045, 0.07)
    k.own_bar("swing-rope-near", "swing-seat", "ink", "rope", (0.0, 0.0, -0.21), (2.3, 0.0, -0.21), rope)
    k.own_bar("swing-rope-far", "swing-seat", "ink", "rope", (0.0, 0.0, 0.21), (2.3, 0.0, 0.21), rope)
    a, w = pick(0.1, 0.11, 0.14, 0.2), pick(0.34, 0.36, 0.4, 0.5)
    k.own_pillow("swing-seat", "swing-seat", "cherry", "larch", [(2.33 - a, 0, 0.6 * w * 0.6, w * 0.85), (2.33 - 0.5 * a, 0, 0.6 * w, w), (2.33 + 0.5 * a, 0, 0.6 * w, w), (2.33 + a, 0, 0.6 * w * 0.6, w * 0.85)])

    # heat pump by the entrance
    if scale <= 200:
        P("heat-pump", "house", "sky", "unit", (3.0, 3.65), (0, 1.05), (-7.55, -6.35), e=3)
    if rich:
        blob("heat-pump-fan", "house", "ink", "unit", (3.0, 0.55, -6.95), (0.06, 0.3, 0.3))
        bar("glint-0", "house", "cream", "glass", (5.5, 1.7, 2.62), (5.95, 2.3, 2.62), 0.07, role="glazing")
        bar("glint-1", "sliding-door", "cream", "glass", (8.0, 1.7, 2.78), (8.45, 2.3, 2.78), 0.07, role="glazing")

    k.publish(
        ("Two cream bars cross under fat cherry roofs: the upper one sticks out 7 m over the veranda and 4 m over the entrance as bridge walls with rows of bubble windows; a glass nose with a loggia looks at the lap pool, a sunflower hose bends round the roof balcony and a cherry swing hangs under the long cantilever.", "Zwei cremefarbene Riegel kreuzen sich unter dicken kirschroten Dächern: der obere ragt 7 m über die Veranda und 4 m über den Eingang, als Brückenwände mit Reihen von Blasenfenstern; eine Glasnase mit Loggia schaut auf das Schwimmbecken, ein sonnenblumengelber Schlauch biegt sich um den Dachbalkon und eine kirschrote Schaukel hängt unter der langen Auskragung."),
        ("Every mass is a soap bar without a corner; roofs swollen to 0.8 m, the pipe to %d mm, the tiny windows to bubbles of %d mm, the swing ropes to %d mm, the water bulges out of the pool." % (pick(280, 340, 420, 600), pick(600, 680, 900, 1240), pick(60, 70, 90, 140)), "Jede Masse ist ein Seifenstück ohne Ecke; Dächer auf 0,8 m geschwollen, das Rohr auf %d mm, die winzigen Fenster zu Blasen von %d mm, die Schaukelseile auf %d mm, das Wasser wölbt sich aus dem Becken." % (pick(280, 340, 420, 600), pick(600, 680, 900, 1240), pick(60, 70, 90, 140))),
        [("Walls, insulation and slabs are one cream bar per volume; twelve bubbles per bridge wall; the loggia is a floor, two walls, two panes, the sliding door and the railing plate.", "Wände, Dämmung und Platten sind ein cremefarbener Riegel je Volumen; zwölf Blasen je Brückenwand; die Loggia ist ein Boden, zwei Wände, zwei Scheiben, die Schiebetür und die Brüstungsplatte."),
         ("Six bubbles per bridge wall, one railing post per side; veranda without steps.", "Sechs Blasen je Brückenwand, ein Geländerpfosten je Seite; Veranda ohne Stufen."),
         ("Four bubbles per bridge wall; the garden nose is one bar with three glass bubbles at the tip; veranda without steps.", "Vier Blasen je Brückenwand; die Gartennase ist ein Riegel mit drei Glasblasen an der Spitze; Veranda ohne Stufen."),
         ("Four bubbles per bridge wall, one bedroom bubble, the veranda is one deck, plot as lawn and street on soil.", "Vier Blasen je Brückenwand, eine Schlafzimmerblase, die Veranda ist ein Deck, Grundstück als Rasen und Strasse auf Erde.")],
        [("Frames, soffits, column, stairs, interior and furniture.", "Rahmen, Untersichten, Stütze, Treppen, Innenausbau und Möbel."),
         ("Glints, the fan of the heat pump, veranda steps, pool box.", "Glanzlichter, der Ventilator der Wärmepumpe, Verandastufen, Beckentechnik."),
         ("Hatch, railing posts, balcony glass, the small windows of the ground floor.", "Luke, Geländerpfosten, Balkonglas, die kleinen Fenster des Erdgeschosses."),
         ("Path, podium, door, heat pump, terrace glass, the ground-floor windows except the sliding door and its fixed pane.", "Weg, Podest, Tür, Wärmepumpe, Terrassenglas, die Erdgeschossfenster ausser der Schiebetür und ihrer festen Scheibe.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
