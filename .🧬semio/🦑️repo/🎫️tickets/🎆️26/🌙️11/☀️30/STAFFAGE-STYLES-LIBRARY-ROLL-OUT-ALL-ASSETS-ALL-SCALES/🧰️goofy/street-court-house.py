"""🎨 A cocoa top storey shoved towards the street rides on a cream block and wears a cherry ball court caged by seven sky-blue hoops."""
import sys
from house_kit import House


def build(scale):
    k = House("street-court-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500

    # narrow street plot: soil, sunken garden lawn, paved plateau, lawn strips, street
    P("soil", "site", "shade", "soil", (-22, 18), (-2, -0.4), (-8.5, 8.5), e=6, role="ground")
    P("garden", "site", "grass", "lawn", (-22, -12.7), (-0.9, -0.3), (-8.5, 8.5), e=6, role="ground")
    P("paving", "site", "cream", "paving", (-13, 14.2), (-0.6, 0), (-8.5, 8.5), e=6, role="ground")
    P("street", "site", "ink", "asphalt", (14, 18), (-0.65, -0.06), (-8.5, 8.5), e=6, role="ground")
    if toy:
        P("lawn-west", "site", "grass", "lawn", (-12.8, 9.8), (-0.3, 0.05), (4.7, 8.4), role="ground")
        P("lawn-east", "site", "grass", "lawn", (-12.8, 9.8), (-0.3, 0.05), (-8.4, -6.3), role="ground")

    # two light storeys, the terrace on their garden end, the larch veranda
    P("lower-block", "house", "cream", "cladding", (-10, 10), (0, 6.1), (-4.5, 4.5))
    P("terrace", "house", "cherry", "court-surface", (-9.85, -5.8), (5.9, 6.5), (-4.35, 4.35))
    P("veranda", "house", "shade", "larch", (-13, -9.9), (0, pick(0.24, 0.27, 0.32, 0.45)), (-4.5, 4.5))
    if toy:
        P("terrace-rail-south", "house", "sky", "glass", (-9.9, -9.7), (6.45, 7.45), (-4.3, 4.3), along="x", role="glazing")
    if rich:
        P("terrace-rail-east", "house", "sky", "glass", (-9.7, -6.1), (6.45, 7.45), (-4.4, -4.2), along="z", role="glazing")
        P("terrace-rail-west", "house", "sky", "glass", (-9.7, -6.1), (6.45, 7.45), (4.2, 4.4), along="z", role="glazing")

    # dark top storey, shifted 4 m towards the street
    P("top-storey", "house", "shade", "concrete", (-6, 10), (6.0, 9.6), (-4.5, 4.5), along="x", ends=(1, 0))
    if toy:
        P("nose", "cantilever", "shade", "concrete", (10, 12), (5.75, 9.6), (-4.5, 4.5), along="x", ends=(0, 0))
        P("loggia-floor", "cantilever", "shade", "concrete", (11.8, 14), (5.75, 6.4), (-4.5, 4.5))
        P("bridge-wall-east", "cantilever", "shade", "concrete", (11.8, 14), (6.1, 9.5), (-4.5, -4.05))
        P("bridge-wall-west", "cantilever", "shade", "concrete", (11.8, 14), (6.1, 9.5), (4.05, 4.5))
    else:
        P("nose", "cantilever", "shade", "concrete", (10, 14), (5.75, 9.6), (-4.5, 4.5), along="x", ends=(0, 1))

    # the roof is a basketball half-court
    top = pick(9.95, 9.95, 10.0, 10.1)
    P("court", "house", "cherry", "court-surface", (-6.15, 10), (9.3, top), (-4.65, 4.65), along="x", ends=(1, 0))
    P("court-nose", "cantilever", "cherry", "court-surface", (10, 14.15), (9.3, top), (-4.65, 4.65), along="x", ends=(0, 1))

    # seven curved cobalt pipes arch 4 m over the court and carry the net
    r = pick(0.12, 0.15, 0.19, 0.28)
    for j, x in enumerate(pick((-0.75, 1.667, 4.083, 6.5, 8.917, 11.333, 13.75), (-0.75, 1.667, 4.083, 6.5, 8.917, 11.333, 13.75), (-0.75, 2.875, 6.5, 10.125, 13.75), (-0.75, 4.083, 8.917, 13.75))):
        k.pipe("hoop-%d" % j, "court-fence", "sky", "pipe-steel", [(x, top - 0.1, -4.3), (x, 10.9, -4.02), (x, 12.4, -2.85), (x, 13.2, -1.45), (x, 13.44, 0), (x, 13.2, 1.45), (x, 12.4, 2.85), (x, 10.9, 4.02), (x, top - 0.1, 4.3)], r, steps=3)
    cords = pick(((0, 13.44), (-2.85, 12.4), (2.85, 12.4), (-4.02, 10.9), (4.02, 10.9)), ((0, 13.44), (-2.85, 12.4), (2.85, 12.4)), ((0, 13.44), (-2.85, 12.4), (2.85, 12.4)), ((0, 13.44),))
    for j, (z, y) in enumerate(cords):
        bar("net-cord-%d" % j, "court-fence", "ink", "net", (-0.75, y, z), (13.75, y, z), pick(0.045, 0.05, 0.07, 0.11), role="detail")

    # stair hatch and heat pump on the court
    if toy:
        P("stair-hatch", "house", "sky", "glass", (-4.6, -1.0), (9.8, pick(10.25, 10.25, 10.35, 0)), (1.9, 4.2), role="glazing")
    if rich:
        P("heat-pump", "house", "sky", "casing", (-3.4, -2.1), (9.85, 10.65), (-3.75, -2.95), e=3)
        blob("heat-pump-fan", "house", "ink", "casing", (-2.75, 10.25, -3.75), (0.3, 0.3, 0.06))

    # garden front (south) and the top storey's terrace window
    P("glass-garden", "house", "sky", "glass", (-10.14, -9.88), (0.15, 2.6), (-3.7, 3.7), along="x", role="glazing")
    if scale <= 200:
        P("glass-top-south", "house", "sky", "glass", (-6.14, -5.88), (6.5, 8.75), (-3.6, 1.5), along="x", role="glazing")
    if rich:
        P("glass-south-0", "house", "sky", "glass", (-10.14, -9.88), (4.15, 5.65), (-3.4, -1.0), along="x", role="glazing")
        P("glass-south-1", "house", "sky", "glass", (-10.14, -9.88), (4.15, 5.65), (1.0, 3.4), along="x", role="glazing")
    elif scale <= 200:
        P("glass-south", "house", "sky", "glass", (-10.14, -9.88), (4.15, 5.65), (-3.4, 3.4), along="x", role="glazing")

    # east face (the elevation): sliding door, fixed pane and the window rows
    P("glass-fixed", "house", "sky", "glass", (-7.5, -5.55), (0.15, 2.45), (-4.64, -4.4), along="z", role="glazing")
    P("glass-slider", "sliding-door", "sky", "glass", (-5.65, -3.7), (0.15, 2.45), (pick(-4.78, -4.8, -4.85, -4.95), -4.52), along="z", role="glazing")
    east = (((1.2, 3.6, 1.05, 2.35), (-8.6, -6.2, 4.15, 5.65), (-0.4, 2.0, 4.15, 5.65), (3.8, 5.2, 4.15, 5.65), (7.0, 8.6, 4.15, 5.65)),) + (((1.2, 3.6, 1.05, 2.35), (-8.6, -6.2, 4.15, 5.65), (-0.4, 2.0, 4.15, 5.65), (5.4, 8.6, 4.15, 5.65)),) * 2 + (((-8.6, -6.2, 4.0, 5.7), (0.6, 8.6, 4.0, 5.7)),)
    for j, (x0, x1, y0, y1) in enumerate(east[k.i]):
        P("glass-east-%d" % j, "house", "sky", "glass", (x0, x1), (y0, y1), (pick(-4.64, -4.66, -4.7, -4.8), -4.4), along="z", role="glazing")
    west = (((-8.8, -6.6, 0.65, 2.45), (-3.75, -2.65, 1.2, 5.2), (1.0, 2.6, 1.05, 2.35), (6.8, 8.6, 1.05, 2.35), (-8.8, -6.8, 4.15, 5.65), (1.0, 3.4, 4.15, 5.65), (-3.75, -2.65, 7.15, 8.65)), ((-8.8, -6.6, 0.65, 2.45), (-3.75, -2.65, 1.2, 5.2), (1.0, 2.6, 1.05, 2.35), (6.8, 8.6, 1.05, 2.35), (1.0, 3.4, 4.15, 5.65)), ((-8.8, -6.6, 0.65, 2.45), (-3.75, -2.65, 1.2, 5.2), (6.8, 8.6, 1.05, 2.35), (1.0, 3.4, 4.15, 5.65)), ((-3.9, -2.5, 1.2, 5.2),))
    for j, (x0, x1, y0, y1) in enumerate(west[k.i]):
        P("glass-west-%d" % j, "house", "sky", "glass", (x0, x1), (y0, y1), (4.4, pick(4.64, 4.66, 4.7, 4.8)), along="z", role="glazing")

    # street face (north): door and one window under the cantilever
    if scale <= 200:
        P("door", "house", "cherry", "door", (9.9, 10.16), (0.15, 2.4), (1.5, 2.6), along="x")
    if rich:
        P("glass-north", "house", "sky", "glass", (9.88, 10.14), (4.15, 5.35), (-3.5, -0.5), along="x", role="glazing")

    # bridge walls: rows of tiny windows swollen to bubbles; glazed front, loggia, glass railing
    rb = pick(0.3, 0.34, 0.42, 0.6)
    for j, x in enumerate(pick((10.5, 11.3, 12.4, 13.2), (10.6, 11.7, 12.9), (10.6, 11.7, 12.9), (10.9, 12.6))):
        blob("porthole-east-%d" % j, "cantilever", "sky", "glass", (x, 7.35, -4.5), (rb, rb, pick(0.12, 0.14, 0.2, 0.3)), role="glazing")
        blob("porthole-west-%d" % j, "cantilever", "sky", "glass", (x, 7.35, 4.5), (rb, rb, pick(0.12, 0.14, 0.2, 0.3)), role="glazing")
    if toy:
        for j, z in enumerate((-4.05, -2.05, 0.0, 2.05) if rich else ()):
            P("loggia-glass-%d" % j, "cantilever", "sky", "glass", (11.85, 12.1), (6.4, 9.2), (z, z + 2.0), along="x", role="glazing")
        if not rich:
            P("loggia-glass", "cantilever", "sky", "glass", (11.85, 12.1), (6.4, 9.2), (-4.05, 4.05), along="x", role="glazing")
        P("loggia-railing", "cantilever", "sky", "glass", (13.72, 13.94), (6.4, 7.45), (-4.05, 4.05), along="x", role="glazing")
    else:
        P("loggia-glass", "cantilever", "sky", "glass", (13.8, pick(0, 0, 14.12, 14.25)), (6.5, 9.0), (-3.9, 3.9), along="x", role="glazing")

    if rich:
        bar("glint-0", "house", "cream", "glass", (-7.1, 1.5, -4.66), (-6.7, 2.1, -4.66), 0.07, role="glazing")
        bar("glint-1", "sliding-door", "cream", "glass", (-5.2, 1.5, -4.8), (-4.8, 2.1, -4.8), 0.07, role="glazing")

    k.publish(
        ("A cocoa top storey, shoved 4 m towards the street, rides on two cream storeys and sticks out over the forecourt as bridge walls with bubble windows and a glass nose; its roof is a cherry ball court caged by seven sky-blue hoops and their net, with a terrace behind and a larch veranda at the garden.", "Ein kakaobraunes Dachgeschoss, 4 m zur Strasse geschoben, reitet auf zwei cremefarbenen Geschossen und ragt als Brückenwände mit Blasenfenstern und Glasnase über den Vorplatz; sein Dach ist ein kirschroter Ballplatz im Käfig aus sieben himmelblauen Bögen und ihrem Netz, dahinter eine Terrasse und am Garten eine Lärchenveranda."),
        ("Every mass is a soap bar without a corner; the court slab is swollen to 0.65 m, the hoops to %d mm, the net to %d cords of %d mm, the tiny windows to bubbles of %d mm." % (pick(240, 300, 380, 560), pick(5, 3, 3, 1), pick(90, 100, 140, 220), pick(600, 680, 840, 1200)), "Jede Masse ist ein Seifenstück ohne Ecke; die Platzplatte ist auf 0,65 m geschwollen, die Bögen auf %d mm, das Netz auf %d Schnüre von %d mm, die winzigen Fenster zu Blasen von %d mm." % (pick(240, 300, 380, 560), pick(5, 3, 3, 1), pick(90, 100, 140, 220), pick(600, 680, 840, 1200))),
        [("Walls, insulation and slabs are one bar per storey; the loggia is a floor, two bridge walls, four panes and the railing plate; the net is five cords.", "Wände, Dämmung und Decken sind ein Riegel je Geschoss; die Loggia ist ein Boden, zwei Brückenwände, vier Scheiben und die Brüstungsplatte; das Netz sind fünf Schnüre."),
         ("The net is three cords; three bubbles per bridge wall; the loggia front is one pane; four east and five west windows, one garden window band upstairs.", "Das Netz sind drei Schnüre; drei Blasen je Brückenwand; die Loggiafront ist eine Scheibe; vier Ost- und fünf Westfenster, ein Gartenfensterband oben."),
         ("The nose is one bar with one glass bubble at the tip; five hoops; four west windows.", "Die Nase ist ein Riegel mit einer Glasblase an der Spitze; fünf Bögen; vier Westfenster."),
         ("Four hoops and one ridge cord; two bubbles per bridge wall; two east windows and one west window.", "Vier Bögen und eine Firstschnur; zwei Blasen je Brückenwand; zwei Ostfenster und ein Westfenster.")],
        [("Frames, raft, stairs, partitions, doors inside and furniture.", "Rahmen, Bodenplatte, Treppen, Trennwände, Innentüren und Möbel."),
         ("Glints, the heat pump, side railings of the terrace, the street window.", "Glanzlichter, die Wärmepumpe, seitliche Terrassengeländer, das Strassenfenster."),
         ("Lawn strips, terrace railing, stair hatch, loggia floor and railing.", "Rasenstreifen, Terrassengeländer, Treppenluke, Loggiaboden und Brüstung."),
         ("Door, the upper garden windows, the terrace window of the top storey.", "Tür, die oberen Gartenfenster, das Terrassenfenster des Dachgeschosses.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
