"""🎨 A cream box under a sunflower roof shoots 10 m out of a green hill, propped by one cherry hose, with a swing and an infinity pool."""
import sys
from house_kit import House


def build(scale):
    k = House("slope-cantilever-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500

    # the hill: 25 % slope falling ahead, cut by the entrance terrace
    k.hill("soil", "site", "shade", "soil", [(-12, -4.5, 3.2), (-8, -4.5, 2.3), (-0.3, -4.5, 0.4), (0.3, -4.5, -0.4), (5.8, -4.5, -0.4), (6.4, -4.5, -1.3), (16, -4.5, -3.7)], (-8, 15))
    k.hill("hill-lawn", "site", "grass", "lawn", [(-12, 3.0, 3.75), (-8, 2.0, 2.75), (-0.3, 0.0, 0.8), (0.3, -0.6, 0.0)], (-8, 15))
    k.hill("lawn", "site", "grass", "lawn", [(0.3, -0.6, 0.0), (5.8, -0.6, 0.0), (6.4, -1.4, -0.75), (16, -4.0, -3.25)], (-8, 15))
    k.back = {"f": ("soil", "hill-lawn")}
    k.sunk = ("pool-water", "pool-shell")
    P("terrace", "site", "cream", "paving", (0.1, 6.0), (-0.2, 0.12), (-3, 11.3), e=12, ends=(0, 0), role="ground")
    if toy:
        P("path", "site", "cream", "paving", (0.6, 2.1), (-0.2, 0.12), (-7.9, -2.8), ends=(0, 0), role="ground")
    if rich:
        P("garden-wall-west", "site", "cream", "concrete", (-0.05, 0.4), (0, 0.95), (-8, -3), role="ground")
        P("garden-wall-east", "site", "cream", "concrete", (-0.05, 0.4), (0, 0.95), (11, 15), role="ground")

    # infinity pool at the terrace edge
    if scale <= 200:
        P("pool-shell", "site", "cream", "concrete", (2.2, 6.1), (-1.67, 0.04), (3.5, 10.8))
    P("pool-water", "pool-water", "sky", "water", (2.5, 5.9), (-1.3, 0.16), (3.8, 10.5), ends=(1, 0), role="ground")
    if rich:
        P("pool-gutter", "site", "cream", "concrete", (5.9, 6.75), (-1.3, -0.6), (3.55, 10.75))

    # bedroom bar across the hill and the dug-in base of the box
    P("bar", "house", "cream", "concrete", (-8, 0), (-0.25, 3.5), (2.9, 11))
    P("bar-roof", "house", "sunflower", "gravel", (-8.2, 0.2), (3.1, pick(3.8, 3.8, 3.85, 3.95)), (3.05, 11.2))
    P("base", "house", "cream", "concrete", (-8, 0), (-3.15, 3.1), (-3, 3))

    # the upper box: 8 m back span, 10 m in the air
    P("box", "house", "cream", "concrete", (-8, 0), (2.95, 6.2), (-3, 3), along="x", ends=(1, 0))
    if toy:
        P("nose", "cantilever", "cream", "concrete", (0, 7.5), (2.95, 6.2), (-3, 3), along="x", ends=(0, 0))
        P("loggia-floor", "cantilever", "cream", "concrete", (7.3, 10), (2.95, 3.4), (-3, 3))
        P("bridge-wall-west", "cantilever", "cream", "concrete", (7.3, 10), (3.2, 6.2), (-3, -2.55))
        P("bridge-wall-east", "cantilever", "cream", "concrete", (7.3, 10), (3.2, 6.2), (2.55, 3))
    else:
        P("nose", "cantilever", "cream", "concrete", (0, 10), (2.95, 6.2), (-3, 3), along="x", ends=(0, 1))
    top = pick(6.75, 6.75, 6.8, 6.9)
    P("box-roof", "house", "sunflower", "gravel", (-8.2, 0), (6.0, top), (-3.2, 3.2), along="x", ends=(1, 0))
    P("nose-roof", "cantilever", "sunflower", "gravel", (0, 10.2), (6.0, top), (-3.2, 3.2), along="x", ends=(0, 1))

    # rows of tiny windows in the bridge walls, swollen to bubbles
    xs = [-7 + 16.25 * j / (count - 1) for count in (pick(14, 9, 7, 4),) for j in range(count)]
    r = pick(0.3, 0.34, 0.45, 0.62)
    for j, x in enumerate(xs):
        bone = "house" if x < 0 else "cantilever"
        for side, z in (("west", -3.0), ("east", 3.0)):
            blob("porthole-%s-%d" % (side, j), bone, "sky", "glass", (x, 4.95, z), (r, r, pick(0.12, 0.14, 0.2, 0.3)), role="glazing")

    # fully glazed front behind the loggia: two fixed panes, two sliding panels, frameless glass railing
    t, h = pick(0.12, 0.13, 0.16, 0.22), 1.35
    sx = 0.0 if toy else -pick(0, 0, 2.5, 2.6)
    if toy:
        P("front-glass-west", "cantilever", "sky", "glass", (7.45, 7.7), (3.4, 6.05), (-2.55, -1.3), along="x", role="glazing")
        P("front-glass-east", "cantilever", "sky", "glass", (7.45, 7.7), (3.4, 6.05), (1.3, 2.55), along="x", role="glazing")
        P("loggia-railing", "cantilever", "sky", "glass", (9.78, 10.0), (3.4, 4.5), (-2.55, 2.55), along="x", role="glazing")
    elif not far:
        P("front-glass-west", "cantilever", "sky", "glass", (9.85, 10.15), (3.5, 5.9), (-2.5, -1.35), along="x", role="glazing")
        P("front-glass-east", "cantilever", "sky", "glass", (9.85, 10.15), (3.5, 5.9), (1.35, 2.5), along="x", role="glazing")
    wide = 2.46 if far else 1.26
    k.own_pillow("glazing-panel-east", "glazing-panel-east", "sky", "glass", [(0.04, h, h - 0.15, t * 0.6, ), (0.2, h, h, t), (wide - 0.16, h, h, t), (wide, h, h - 0.15, t * 0.6)], e=4, role="glazing", shift=sx)
    k.own_pillow("glazing-panel-west", "glazing-panel-west", "sky", "glass", [(-wide, h, h - 0.15, t * 0.6), (0.16 - wide, h, h, t), (-0.2, h, h, t), (-0.04, h, h - 0.15, t * 0.6)], e=4, role="glazing", shift=sx)

    # terrace front of the base and of the bar
    if not far:
        P("glass-master", "house", "sky", "glass", (-0.12, 0.14), (0.15, 2.55), (6.9, 10.3), along="x", role="glazing")
    if not far:
        P("glass-bedroom", "house", "sky", "glass", (-0.12, 0.14), (0.15, 2.55), (3.3, 6.1), along="x", role="glazing")
    if toy:
        P("glass-hall", "house", "sky", "glass", (-0.12, 0.14), (0.15, 2.55), (-2.2, -0.2), along="x", role="glazing")
        P("door", "house", "cherry", "oak", (-0.1, 0.16), (0.15, 2.25), (0.3, 1.3), along="x")
    if rich:
        P("glass-study", "house", "sky", "glass", (-8.14, -7.88), (4.25, 5.55), (-0.2, 1.4), along="x", role="glazing")

    # the swing under the soffit over the entrance terrace
    rope = pick(0.03, 0.035, 0.045, 0.07)
    k.own_bar("swing-rope-a", "swing-seat", "ink", "steel", (0.0, 0.0, 0.0 if far else 0.22), (2.38, 0.0, 0.0 if far else 0.22), rope)
    if not far:
        k.own_bar("swing-rope-b", "swing-seat", "ink", "steel", (0.0, 0.0, -0.22), (2.38, 0.0, -0.22), rope)
    a, w = pick(0.1, 0.11, 0.14, 0.2), pick(0.34, 0.36, 0.4, 0.5)
    k.own_pillow("swing-seat", "swing-seat", "sunflower", "oak", [(2.42 - a, 0, 0.36 * w, w * 0.85), (2.42 - 0.5 * a, 0, 0.6 * w, w), (2.42 + 0.5 * a, 0, 0.6 * w, w), (2.42 + a, 0, 0.36 * w, w * 0.85)])

    # the signal-red pipe: an arc from the slope to the tip
    k.own_pipe("pipe", "pipe", "cherry", "red-steel", [(-0.38, -0.2, -0.22), (0.49, 0.21, 0.25), (1.45, 0.47, 0.66), (2.47, 0.58, 0.99), (3.51, 0.54, 1.24), (4.56, 0.34, 1.38), (5.5, 0.03, 1.43)], pick(0.2, 0.23, 0.27, 0.36), near={"f": 8})

    if rich:
        bar("glint-0", "house", "cream", "glass", (0.16, 1.5, 7.4), (0.16, 2.1, 7.8), 0.07, role="glazing")
        bar("glint-1", "house", "cream", "glass", (0.16, 1.5, 3.8), (0.16, 2.1, 4.2), 0.07, role="glazing")

    k.publish(
        ("A cream box under a fat sunflower roof lies on a bedroom bar dug into a green hill and shoots 10 m out over the slope as bridge walls with a row of bubble windows and a glass nose behind a loggia; one cherry hose arcs up from the slope to stand under the tip, a swing hangs over the entrance terrace and a pool brims over at its edge.", "Eine cremefarbene Kiste unter dickem sonnenblumengelbem Dach liegt auf einem in den grünen Hang gegrabenen Schlafriegel und schiesst 10 m über den Hang hinaus, als Brückenwände mit einer Reihe von Blasenfenstern und einer Glasnase hinter einer Loggia; ein kirschroter Schlauch steigt im Bogen vom Hang unter die Spitze, eine Schaukel hängt über der Eingangsterrasse und ein Becken läuft an deren Kante über."),
        ("Every mass is a soap bar without a corner; the roofs are swollen to 0.75 m, the pipe to %d mm, the tiny windows to bubbles of %d mm, the swing ropes to %d mm; the hill is one green skin on a cocoa body." % (pick(400, 460, 540, 720), pick(600, 680, 900, 1240), pick(60, 70, 90, 140)), "Jede Masse ist ein Seifenstück ohne Ecke; die Dächer sind auf 0,75 m geschwollen, das Rohr auf %d mm, die winzigen Fenster zu Blasen von %d mm, die Schaukelseile auf %d mm; der Hang ist eine grüne Haut auf kakaobraunem Körper." % (pick(400, 460, 540, 720), pick(600, 680, 900, 1240), pick(60, 70, 90, 140))),
        [("Walls, insulation and slabs are one cream bar per volume; fourteen bubbles per bridge wall; the loggia is a floor, two walls, two fixed panes, two sliding panels and the railing plate.", "Wände, Dämmung und Decken sind ein cremefarbener Riegel je Volumen; vierzehn Blasen je Brückenwand; die Loggia ist ein Boden, zwei Wände, zwei feste Scheiben, zwei Schiebeflügel und die Brüstungsplatte."),
         ("Nine bubbles per bridge wall.", "Neun Blasen je Brückenwand."),
         ("Seven bubbles per bridge wall; the nose is one bar with the four panes at the tip.", "Sieben Blasen je Brückenwand; die Nase ist ein Riegel mit den vier Scheiben an der Spitze."),
         ("Four bubbles per bridge wall; the two sliding panels are the whole glass front; the pool is its water in the paved terrace; the swing hangs on one rope.", "Vier Blasen je Brückenwand; die zwei Schiebeflügel sind die ganze Glasfront; das Becken ist sein Wasser in der gepflasterten Terrasse; die Schaukel hängt an einem Seil.")],
        [("Frames, cellar, stairs, partitions, kitchen and doors inside.", "Rahmen, Keller, Treppen, Trennwände, Küche und Innentüren."),
         ("Glints, the study window, garden walls, pool gutter.", "Glanzlichter, das Studierzimmerfenster, Gartenmauern, Überlaufrinne."),
         ("Path, hall glazing and door, loggia floor and railing.", "Weg, Hallenverglasung und Tür, Loggiaboden und Brüstung."),
         ("Pool shell, the fixed front panes, the bedroom glazing.", "Beckenschale, die festen Frontscheiben, die Schlafzimmerverglasung.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
