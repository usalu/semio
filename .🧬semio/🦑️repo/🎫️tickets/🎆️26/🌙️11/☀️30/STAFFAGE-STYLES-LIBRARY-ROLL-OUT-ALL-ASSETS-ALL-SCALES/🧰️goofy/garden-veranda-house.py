"""🎨 A cream bungalow under fat cherry roofs pokes its glass nose over the lawn, held by one sunflower hose."""
import sys
from house_kit import House


def build(scale):
    k = House("garden-veranda-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    k.sunk = ("plinth-bar", "plinth-wing")
    rich, toy, far = scale == 50, scale <= 100, scale == 500

    # garden plot
    P("soil", "site", "shade", "soil", (-16, 16), (-2, -0.3), (-14, 14), e=6, role="ground")
    P("lawn", "site", "grass", "lawn", (-16, 16), (-0.5, 0), (-14, 14), e=6, role="ground")
    if scale <= 200:
        P("gravel", "site", "cream", "gravel", (-3, 4.3), (-0.12, 0.05), (-8.3, 2), role="ground")
        P("path", "site", "cream", "paving", (-15.6, -8.6), (-0.12, 0.05), (5, 7), role="ground")

    # plinth, set back under the floating bar
    P("plinth-bar", "house", "shade", "concrete", (-8.4, 3.4), (-0.8, 0.7), (2.2, 7.4))
    if scale <= 200:
        P("plinth-wing", "house", "shade", "concrete", (-8.4, -3.1), (-0.8, 0.7), (-7.4, 2.4))

    # the two cream masses of the L
    P("wing", "house", "cream", "render", (-9, -2.5), (0.55, 4.25), (-8, 1.9))
    P("bar", "house", "cream", "render", (-9, 4), (0.55, 4.25), (1.5, 8), along="x", ends=(1, 0))
    if toy:
        P("nose", "cantilever", "cream", "render", (4, 7.5), (0.55, 4.25), (1.5, 8), along="x", ends=(0, 0))
        P("loggia-floor", "cantilever", "cream", "concrete", (7.3, 9), (0.55, 1.05), (1.5, 8), ends=(1, 1))
        P("beam-south", "cantilever", "cream", "render", (7.3, 9), (0.8, 4.0), (1.5, 1.95))
        P("beam-north", "cantilever", "cream", "render", (7.3, 9), (0.8, 4.0), (7.55, 8))
    else:
        P("nose", "cantilever", "cream", "render", (4, 9), (0.55, 4.25), (1.5, 8), along="x", ends=(0, 1))

    # fat cherry roofs
    P("roof-wing", "house", "cherry", "roof-finish", (-9.3, -2.2), (3.95, pick(4.75, 4.75, 4.8, 4.85)), (-8.3, 1.6))
    P("roof-bar", "house", "cherry", "roof-finish", (-9.3, 4), (3.95, pick(4.75, 4.75, 4.8, 4.85)), (1.2, 8.3), along="x", ends=(1, 0))
    P("roof-nose", "cantilever", "cherry", "roof-finish", (4, 9.3), (3.95, 4.5), (1.2, 8.3), along="x", ends=(0, 1))
    if scale <= 200:
        P("parapet-north", "cantilever", "cream", "render", (4.1, 9.1), (4.3, 5.2), (7.55, 8.05))

    # roof hatch with its sliding lid
    if rich:
        P("hatch-upstand", "house", "ink", "aluminium", (0.15, 3.85), (4.6, 4.9), (6.5, 7.45))
    P("hatch-lid", "hatch-lid", "sky", "glass", (-0.05, 4.05), (pick(4.8, 4.8, 4.7, 4.7), pick(5.1, 5.1, 5.15, 5.2)), (6.3, 7.65), role="glazing")

    # glazing: big bubbles
    P("glass-living", "house", "sky", "glass", (-1.7, 0.95), (1.0, 3.4), (1.38, 1.62), along="z", role="glazing")
    P("glass-slider", "slider", "sky", "glass", (0.85, 3.3), (1.0, 3.4), (pick(1.24, 1.2, 1.15, 1.05), 1.5), along="z", role="glazing")
    P("glass-wing-south", "house", "sky", "glass", (-7.5, -4), (1.0, 3.4), (-8.14, -7.9), along="z", role="glazing")
    if scale <= 200:
        P("glass-wing-east-0", "house", "sky", "glass", (-2.6, -2.36), (1.0, 3.4), (-7.1, -4.9), along="x", role="glazing")
        P("glass-wing-east-1", "house", "sky", "glass", (-2.6, -2.36), (1.0, 3.4), (-3.5, -1.3), along="x", role="glazing")
        P("glass-west-0", "house", "sky", "glass", (-9.14, -8.9), (1.9, 3.4), (-7, -5.4), along="x", role="glazing")
        P("door", "house", "cherry", "larch", (-9.16, -8.9), (1.0, 3.2), (5.45, 6.65), along="x")
    if toy:
        blob("glass-wing-east-2", "house", "sky", "glass", (-2.5, 2.6, 0.4), (0.14, 0.5, 0.5), role="glazing")
        P("glass-west-1", "house", "sky", "glass", (-9.14, -8.9), (2.3, 3.1), (-3.5, -1.5), along="x", role="glazing")
        P("glass-west-2", "house", "sky", "glass", (-9.14, -8.9), (2.3, 3.1), (0.05, 1.15), along="x", role="glazing")
        P("glass-north-0", "house", "sky", "glass", (-8, -6.5), (2.4, 3.1), (7.9, 8.14), along="z", role="glazing")
        blob("glass-north-1", "house", "sky", "glass", (-1.75, 2.75, 8.0), (0.38, 0.38, 0.14), role="glazing")

    # the row of tiny windows of each wall beam, swollen to bubbles
    r = pick(0.36, 0.4, 0.46, 0.6)
    for j, x in enumerate(pick((4.85, 5.85, 6.85, 7.85), (4.85, 5.85, 6.85, 7.85), (4.85, 5.85, 6.85, 7.85), (5.3, 7.4))):
        blob("porthole-south-%d" % j, "cantilever", "sky", "glass", (x, 2.75, 1.5), (r, r, pick(0.14, 0.16, 0.2, 0.3)), role="glazing")
        if scale <= 200:
            blob("porthole-north-%d" % j, "cantilever", "sky", "glass", (x, 2.75, 8.0), (r, r, pick(0.14, 0.16, 0.2, 0.3)), role="glazing")

    # loggia: glass front of the full width and the glass plate railing
    if toy:
        for j, z in enumerate((2.0, 3.85, 5.7)):
            P("front-glass-%d" % j, "cantilever", "sky", "glass", (7.36, 7.64), (1.0, 3.75), (z, z + 1.85), along="x", role="glazing")
        P("loggia-railing", "cantilever", "sky", "rail-glass", (8.72, 8.96), (1.0, 2.15), (1.95, 7.55), along="x", role="glazing")
    else:
        P("front-glass", "cantilever", "sky", "glass", (8.8, pick(0, 0, 9.12, 9.25)), (1.1, 3.6), (2.1, 7.4), along="x", role="glazing")

    # the one traffic-yellow pipe: column of the tip, then railing of the roof balcony
    k.pipe("pipe", "cantilever", "sunflower", "pipe-steel", [(9.15, 0, 0.7), (9.15, 1.2, 1.2), (9.15, 2.6, 1.62), (9.15, 4.3, 1.7), (9.0, 5.0, 1.7), (8.3, 5.2, 1.7), (5.0, 5.2, 1.7), (4.25, 5.2, 1.85), (4.0, 5.2, 2.6), (4.0, 5.2, 5.4), (4.0, 5.0, 6.0), (4.0, pick(4.2, 4.2, 4.2, 4.3), 6.15)], pick(0.15, 0.18, 0.22, 0.32))
    if toy:
        P("rail-glass-south", "cantilever", "sky", "rail-glass", (4.8, 8.6), (4.4, 5.1), (1.62, 1.78), along="z", role="glazing")
    if rich:
        P("rail-glass-east", "cantilever", "sky", "rail-glass", (8.92, 9.08), (4.4, 5.1), (2.1, 7.5), along="x", role="glazing")
    if rich:
        P("rail-glass-west", "cantilever", "sky", "rail-glass", (3.92, 4.08), (4.4, 5.1), (2.4, 5.4), along="x", role="glazing")

    # larch veranda in the inner corner of the L, ending in steps
    P("deck", "site", "shade", "larch", (-2.6, 4.1), (0.5, 1.02), (-8.1, 1.6))
    posts = pick(((3.7, -7.7), (3.7, -3.2), (0.4, -7.7), (-2.2, -1.2), (3.7, 1.2)), (), (), ())
    for j, (x, z) in enumerate(posts):
        bar("deck-post-%d" % j, "site", "ink", "larch", (x, 0.12, z), (x, 0.5, z), 0.12)
    if rich:
        for j in range(3):
            P("step-east-%d" % j, "site", "shade", "larch", (4.0, 5.75 - 0.57 * j), (0.34 * j, 0.34 * j + 0.36), (-1.5, 1.5))
            P("step-south-%d" % j, "site", "shade", "larch", (-2.5, 0.5), (0.34 * j, 0.34 * j + 0.36), (-9.75 + 0.57 * j, -8.0))
    else:
        P("step-east", "site", "shade", "larch", (4.0, 5.75), (0, 0.6), (-1.5, 1.5))
        P("step-south", "site", "shade", "larch", (-2.5, 0.5), (0, 0.6), (-9.75, -8.0))

    # entrance podium and the heat pump
    P("podium", "site", "cream", "concrete", (-10.4, -8.95), (0, 1.02), (5, 7))
    if rich:
        for j in range(3):
            w = 0.5
            P("entrance-step-%d" % j, "site", "cream", "concrete", (-11.9 + w * j, -10.35), (0.34 * j, 0.34 * j + 0.36), (5, 7))
    elif scale <= 200:
        P("entrance-step", "site", "cream", "concrete", (-11.9, -10.35), (0, 0.55), (5, 7))
    if scale <= 200:
        P("heat-pump", "site", "sky", "unit-steel", (-9.75, -9.05), (0, 1.05), (-1.15, 0.05), e=3)
    if rich:
        blob("heat-pump-fan", "site", "ink", "unit-steel", (-9.75, 0.55, -0.55), (0.06, 0.3, 0.3))
        for j, (x0, x1) in enumerate(((-1.2, -0.7), (1.4, 1.9))):
            bar("glint-%d" % j, "house" if j == 0 else "slider", "cream", "glass", (x0, 2.3, 1.36 if j == 0 else 1.22), (x1, 3.0, 1.36 if j == 0 else 1.22), 0.07, role="glazing")

    k.publish(
        ("A cream L-shaped bungalow under fat cherry roofs floats on a dark plinth and pokes its glass-fronted nose 5 m over the lawn; one sunflower hose rises from the grass to carry the tip and runs on as the railing of the roof balcony.", "Ein cremefarbener L-förmiger Bungalow unter dicken kirschroten Dächern schwebt auf dunklem Sockel und streckt seine verglaste Nase 5 m über den Rasen; ein sonnenblumengelber Schlauch steigt aus dem Gras, trägt die Spitze und läuft als Geländer des Dachbalkons weiter."),
        ("Every mass is a soap bar without a corner; the roofs are swollen to 0.8 m, the pipe to %d mm and the tiny windows of the wall beams to bubbles of %d mm." % (pick(300, 360, 440, 640), pick(720, 800, 920, 1200)), "Jede Masse ist ein Seifenstück ohne Ecke; die Dächer sind auf 0,8 m geschwollen, das Rohr auf %d mm und die winzigen Fenster der Wandscheiben zu Blasen von %d mm." % (pick(300, 360, 440, 640), pick(720, 800, 920, 1200))),
        [("Walls, insulation and slabs are one cream bar per wing; the loggia is a floor, two wall beams and three glass bubbles.", "Wände, Dämmung und Platten sind ein cremefarbener Riegel je Flügel; die Loggia ist ein Boden, zwei Wandscheiben und drei Glasblasen."),
         ("Three deck posts, two entrance steps, the roof railing glass on two sides.", "Drei Verandapfosten, zwei Eingangsstufen, das Dachgeländerglas auf zwei Seiten."),
         ("The nose is one bar with one glass bubble at the tip; each stair is one fat step.", "Die Nase ist ein Riegel mit einer Glasblase an der Spitze; jede Treppe ist eine dicke Stufe."),
         ("Two portholes, one glass bubble at the tip, one plinth, plot as lawn on soil.", "Zwei Bullaugen, eine Glasblase an der Spitze, ein Sockel, Grundstück als Rasen auf Erde.")],
        [("Frames, sills, interior walls and furniture.", "Rahmen, Simse, Innenwände und Möbel."),
         ("Glints, the fan of the heat pump, the west and east railing glass, deck posts, hatch upstand; each stair is one step blob.", "Glanzlichter, der Ventilator der Wärmepumpe, das westliche und östliche Geländerglas, Verandapfosten, Lukenaufsatz; jede Treppe ist ein Stufenklumpen."),
         ("The small windows of west and north, loggia parts, the south railing glass.", "Die kleinen Fenster in West und Nord, Loggiateile, das südliche Geländerglas."),
         ("Gravel, path, heat pump, door, parapet, the windows away from the garden.", "Kies, Weg, Wärmepumpe, Tür, Attika, die Fenster abseits des Gartens.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
