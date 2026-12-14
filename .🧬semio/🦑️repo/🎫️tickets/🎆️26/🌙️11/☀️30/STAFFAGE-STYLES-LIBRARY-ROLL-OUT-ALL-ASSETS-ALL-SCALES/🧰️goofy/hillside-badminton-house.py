"""🎨 Three cream boxes on a cocoa cellar lean further and further over the valley from a steep green hill; on top a cherry badminton court under seven lopsided grass-green hoops."""
import sys
from house_kit import House, soft


def build(scale):
    k = House("hillside-badminton-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500
    c = k.soft

    # the 40 % hill left and right of the forecourt cut, the core behind the house, the street
    for name, x0, x1 in (("hill-west", -11, -6.3), ("hill-east", 6.3, 11)):
        k.wedge(name + "-soil", "site", "shade", "soil", soft([(-18.5, x0, x1, -2, -0.6), (-8.5, x0, x1, -2, -0.4), (18.5, x0, x1, -2, 10.4)], c), None, e=6, role="ground")
        k.wedge(name + "-lawn", "site", "grass", "lawn", soft([(-14.3, x0, x1, -0.5, 0), (-8.5, x0, x1, -0.5, 0), (18.5, x0, x1, 10.2, 10.8)], 0.2), None, e=6, role="ground")
    k.wedge("core-soil", "site", "shade", "soil", soft([(0.5, -6.3, 6.3, -2, 3.2), (18.5, -6.3, 6.3, -2, 10.4)], c), None, e=6, role="ground")
    k.wedge("core-lawn", "site", "grass", "lawn", soft([(0.5, -6.3, 6.3, 3.0, 3.6), (18.5, -6.3, 6.3, 10.2, 10.8)], 0.2), None, e=6, role="ground")
    k.back = {"e": ("core-soil", "core-lawn")}
    P("forecourt-soil", "site", "shade", "soil", (-6.5, 6.5), (-2, -0.15), (-18.5, 0.6), e=6, role="ground")
    P("forecourt", "site", "cream", "paving", (-6.1, 6.1), (-0.3, 0.04), (-14.4, 0.5), role="ground")
    P("street", "site", "ink", "asphalt", (-11, 11), (-0.45, 0.0), (-18.5, -14.5), e=6, role="ground")
    if scale <= 200:
        k.wedge("garden-stair-path", "site", "cream", "paving", soft([(-8.5, 7.0, 8.2, -0.15, 0.3), (13.55, 7.0, 8.2, 8.7, 9.15)], 0.15), None, role="ground")

    # retaining walls of the forecourt cut
    for side, x0, x1, f0, f1 in (("west", -6.55, -6.05, -6.1, -4.4), ("east", 6.05, 6.55, 4.4, 6.1)):
        k.wedge("retaining-wall-" + side, "house", "cream", "concrete", soft([(-8.5, x0, x1, -0.2, 0.5), (0.5, x0, x1, -0.2, 3.95)], 0.15))
        if scale <= 200:
            P("retaining-wall-front-" + side, "house", "cream", "concrete", (f0, f1), (-0.2, 3.95), (0.05, 0.55))

    # street-level cellar with garage and entrance
    P("cellar", "house", "shade", "concrete", (-4.5, 4.5), (-0.35, 2.85), (0.5, 7.5))
    P("garage-door", "house", "sunflower", "frame", (-3.7, -0.3), (0.0, 2.4), (0.36, 0.62), along="z")
    if scale <= 200:
        P("entrance-door", "house", "cherry", "frame", (1.3, 2.4), (0.0, 2.3), (0.36, 0.62), along="z")

    # three boxes, each reaching further over the valley; loggia fronts
    floors = (("ground", "ground-cantilever", 2.7, 5.75, 0.5, -2.5, -0.4, 9.0), ("upper", "upper-cantilever", 5.7, 8.75, -2.5, -5.5, -3.4, 12.0), ("top", "top-cantilever", 8.7, 11.75, -5.5, -11.5, -9.4, 12.0))
    for name, bone, y0, y1, joint, tip, glass, back in floors:
        k.wedge(name + "-box", "house", "cream", "cladding", soft([(joint, -4.5, 4.5, y0, y1), (back, -4.5, 4.5, y0, y1)], c, start=False))
        if toy:
            k.wedge(name + "-nose", bone, "cream", "cladding", [(glass, -4.5, 4.5, y0, y1), (joint, -4.5, 4.5, y0, y1)])
            k.wedge(name + "-loggia-floor", bone, "cream", "concrete", soft([(tip, -4.5, 4.5, y0, y0 + 0.45), (glass + 0.1, -4.5, 4.5, y0, y0 + 0.45)], 0.15, end=False))
            P(name + "-bridge-wall-west", bone, "cream", "cladding", (-4.5, -4.05), (y0 + 0.25, y1), (tip, glass + 0.1))
            P(name + "-bridge-wall-east", bone, "cream", "cladding", (4.05, 4.5), (y0 + 0.25, y1), (tip, glass + 0.1))
            wide = not rich and name != "top"
            for j in range(2 if wide else 4):
                slide = name == "top" and j == 1
                P("%s-front-pane-%d" % (name, j + 1), "slide-top" if slide else bone, "sky", "glass", (-4.04 + 4.08 * j, -0.04 + 4.08 * j) if wide else (-4.04 + 2.04 * j, -2.08 + 2.04 * j), (y0 + 0.5, y1 - 0.2), (glass - (0.26 if slide else 0.14), glass + (-0.02 if slide else 0.1)), along="z", role="glazing")
            P(name + "-loggia-railing", bone, "sky", "glass", (-4.05, 4.05), (y0 + 0.45, y0 + 1.55), (tip, tip + 0.22), along="z", role="glazing")
        else:
            k.wedge(name + "-nose", bone, "cream", "cladding", soft([(tip, -4.5, 4.5, y0, y1), (joint, -4.5, 4.5, y0, y1)], c, end=False))
            d = pick(0, 0, 0.14, 0.26)
            if name == "top":
                P("top-front-pane-1", bone, "sky", "glass", (-4.0, -2.2), (y0 + 0.55, y1 - 0.3), (tip - d, tip + 0.15), along="z", role="glazing")
                P("top-front-pane-2", "slide-top", "sky", "glass", (-2.11, 0.0), (y0 + 0.55, y1 - 0.3), (tip - d - 0.12, tip + 0.1), along="z", role="glazing")
                P("top-front-pane-3", bone, "sky", "glass", (0.1, 4.0), (y0 + 0.55, y1 - 0.3), (tip - d, tip + 0.15), along="z", role="glazing")
            else:
                P(name + "-front-glass", bone, "sky", "glass", (-4.0, 4.0), (y0 + 0.55, y1 - 0.3), (tip - d, tip + 0.15), along="z", role="glazing")

    # rows of tiny windows in the bridge walls, swollen to bubbles
    rb, t = pick(0.3, 0.34, 0.45, 0.62), pick(0.12, 0.14, 0.2, 0.3)
    rows = (("ground", "ground-cantilever", 4.85, 99, pick(((-2.45,), (-2.25,)), ((-2.45,), (-2.25,)), ((-2.45,), (-2.25,)), ((), ()))),
            ("upper", "upper-cantilever", 7.85, -2.5, pick(((-5.45, -3.95, -2.45, -0.95, 0.55, 3.55, 5.05), (-5.25, -3.75, -2.25, -0.75, 3.75, 5.25)), ((-5.45, -2.45, 0.55, 3.55, 5.05), (-5.25, -2.25, -0.75, 3.75, 5.25)), ((-5.45, -2.45, 0.55, 5.05), (-5.25, -0.75, 5.25)), ((-5.45, 5.05), (-5.25, 5.25)))),
            ("top", "top-cantilever", 10.85, -5.5, pick(((-11.45, -9.95, -8.45, -6.95, -5.45, -3.95, -0.95, 0.55, 2.05, 5.05, 6.55), tuple(-11.25 + 1.5 * j for j in range(13))), ((-11.45, -8.45, -5.45, -0.95, 2.05, 6.55), tuple(-11.25 + 3.0 * j for j in range(7))), ((-11.45, -6.95, -0.95, 6.55), (-11.25, -6.75, -2.25, 2.25, 6.75)), ((-11.45, -5.45, 0.55, 6.55), (-11.25, -5.25, 0.75, 6.75)))))
    for name, lever, y, joint, sides in rows:
        for side, x, zs in (("west", -4.5, sides[0]), ("east", 4.5, sides[1])):
            for j, z in enumerate(zs):
                z = max(z, {"ground": -2.5, "upper": -5.5, "top": -11.5}[name] + rb + 0.6 * k.soft)
                blob("%s-porthole-%s-%d" % (name, side, j), lever if z < joint else "house", "sky", "glass", (x, y, z), (t, rb, rb), role="glazing")
    # the roof is a badminton court under seven lopsided emerald arches with a ball net
    top = pick(12.4, 12.4, 12.45, 12.55)
    k.wedge("court", "house", "cherry", "sports-floor", soft([(-5.5, -4.7, 4.7, 11.6, top), (12.2, -4.7, 4.7, 11.6, top)], 0.3, start=False))
    k.wedge("court-nose", "top-cantilever", "cherry", "sports-floor", soft([(-11.7, -4.7, 4.7, 11.6, top), (-5.5, -4.7, 4.7, 11.6, top)], 0.3, end=False))
    r = pick(0.13, 0.16, 0.2, 0.3)
    for j, z in enumerate((-11.0, -8.1, -5.2, -2.3, 0.6, 3.5, 6.4) if scale <= 200 else (-11.0, -5.2, 0.6, 6.4)):
        k.pipe("court-arch-%d" % (j + 1), "top-cantilever" if z < -5.5 else "house", "grass", "emerald-steel", [(4.35, top - 0.1, z), (4.21, 14.19, z), (3.79, 15.78, z), (3.13, 17.09, z), (2.28, 17.99, z), (1.33, 18.42, z), (-0.04, 18.33, z), (-1.52, 17.74, z), (-2.78, 16.69, z), (-3.72, 15.28, z), (-4.25, 13.62, z), (-4.35, top - 0.1, z)], r, steps=2)
    cords = pick(((1.33, 18.42), (3.79, 15.78), (-2.78, 16.69), (4.21, 14.19), (-4.25, 13.62)), ((1.33, 18.42), (3.79, 15.78), (-2.78, 16.69)), ((1.33, 18.42), (3.79, 15.78), (-2.78, 16.69)), ((1.33, 18.42),))
    for j, (x, y) in enumerate(cords):
        bar("net-cord-%d" % j, "house", "ink", "net", (x, y, -11.0), (x, y, 6.4), pick(0.045, 0.05, 0.07, 0.11), role="texture")
    if scale <= 200:
        g = pick(0.07, 0.085, 0.12, 0)
        bar("badminton-post-west", "house", "ink", "steel", (-3.05, top - 0.05, -2.3), (-3.05, 13.7, -2.3), g)
        bar("badminton-post-east", "house", "ink", "steel", (3.05, top - 0.05, -2.3), (3.05, 13.7, -2.3), g)
        P("badminton-net", "house", "cream", "net", (-3.0, 3.0), (12.95, 13.72), (-2.3 - pick(0.07, 0.08, 0.12, 0), -2.3 + pick(0.07, 0.08, 0.12, 0)), along="z", role="texture")

    # uphill garden exit of the top storey: larch veranda, sliding door, steel stair to the court
    P("veranda", "house", "shade", "larch", (-4.5, 2.0), (pick(8.8, 8.78, 8.72, 8.6), 9.12), (12.0, 14.1))
    k.hill("court-stair", "house", "sunflower", "steel", [(-4.25, 9.0, 9.4), (-3.9, 9.05, 9.6), (0.56, 11.8, top), (1.66, 11.95, top)], (12.05, 13.0), e=4, role="body")
    P("garden-door-slide", "slide-garden", "sky", "glass", (0.0, 1.0), (9.15, 11.3), (pick(11.86, 11.88, 11.92, 12.0), 12.12), along="z", role="glazing")
    if scale <= 200:
        P("garden-door-fixed", "house", "sky", "glass", (1.0, 2.0), (9.15, 11.3), (11.98, 12.22), along="z", role="glazing")
    if rich:
        for j in range(3):
            P("veranda-step-%d" % (j + 1), "house", "shade", "larch", (2.0 + 0.35 * j, 2.45 + 0.35 * j), (8.3, 9.02 - 0.15 * j), (12.1, 13.3))
        for j, x in enumerate((-4.38, -2.24, -0.1, 1.88)):
            bar("veranda-post-%d" % (j + 1), "house", "ink", "larch", (x, 8.3, 14.0), (x, 8.8, 14.0), 0.1)

    # heat pump in the forecourt
    if rich:
        P("heat-pump", "house", "sky", "steel", (4.75, 5.95), (0, 0.95), (-0.6, 0.2), e=3)
    if rich:
        blob("heat-pump-fan", "house", "ink", "steel", (5.35, 0.5, -0.6), (0.3, 0.3, 0.06))

    k.publish(
        ("Three cream boxes on a cocoa cellar step into a steep green hill and lean 3, 6 and 12 m over the forecourt as bridge walls with rows of bubble windows and glass loggia fronts; the roof is a cherry badminton court under seven lopsided grass-green hoops with a net, reached by a stair from the larch veranda at the uphill garden exit.", "Drei cremefarbene Kisten auf einem kakaobraunen Keller stufen sich in einen steilen grünen Hang und lehnen sich 3, 6 und 12 m über den Vorplatz, als Brückenwände mit Reihen von Blasenfenstern und verglasten Loggiafronten; das Dach ist ein kirschroter Badmintonplatz unter sieben schiefen grasgrünen Bögen mit Netz, erreichbar über eine Treppe von der Lärchenveranda am hangseitigen Gartenausgang."),
        ("Every mass is a soap bar without a corner; the court slab is swollen to 0.8 m, the arches to %d mm, the net to %d cords of %d mm, the tiny windows to bubbles of %d mm; the hill is a green skin on a cocoa body." % (pick(260, 320, 400, 600), pick(5, 3, 3, 1), pick(90, 100, 140, 220), pick(600, 680, 900, 1240)), "Jede Masse ist ein Seifenstück ohne Ecke; die Platzplatte ist auf 0,8 m geschwollen, die Bögen auf %d mm, das Netz auf %d Schnüre von %d mm, die winzigen Fenster zu Blasen von %d mm; der Hang ist eine grüne Haut auf kakaobraunem Körper." % (pick(260, 320, 400, 600), pick(5, 3, 3, 1), pick(90, 100, 140, 220), pick(600, 680, 900, 1240))),
        [("Walls, insulation and slabs are one cream box per storey and bone; every loggia is a floor, two bridge walls, four panes and a railing plate; every tiny window of the file is a bubble at its place: one per ground wall, 7 west and 6 east upstairs, 11 west and 13 east on top, with their gaps; the net is five cords.", "Wände, Dämmung und Decken sind eine cremefarbene Kiste je Geschoss und Knochen; jede Loggia ist ein Boden, zwei Brückenwände, vier Scheiben und eine Brüstungsplatte; jedes winzige Fenster der Datei ist eine Blase an seinem Ort: eine je Erdgeschosswand, 7 West und 6 Ost im Obergeschoss, 11 West und 13 Ost zuoberst, mit ihren Lücken; das Netz sind fünf Schnüre."),
         ("5 and 5 bubbles upstairs, 6 west and 7 east on top; the net is three cords; the two lower loggia fronts are two panes each.", "5 und 5 Blasen im Obergeschoss, 6 West und 7 Ost zuoberst; das Netz sind drei Schnüre; die zwei unteren Loggiafronten sind je zwei Scheiben."),
         ("Each nose is one box with a glass bubble at the tip (the top one with its sliding pane); 4 west and 3 east bubbles upstairs, 4 and 5 on top.", "Jede Nase ist eine Kiste mit einer Glasblase an der Spitze (die oberste mit ihrem Schiebeflügel); 4 West- und 3 Ostblasen im Obergeschoss, 4 und 5 zuoberst."),
         ("Four arches and one ridge cord; 2 and 4 bubbles per side, none on the ground floor.", "Vier Bögen und eine Firstschnur; 2 und 4 Blasen je Seite, keine im Erdgeschoss.")],
        [("Frames, partitions, stairs inside, kitchen, court lines, joists.", "Rahmen, Trennwände, Innentreppen, Küche, Spielfeldlinien, Balken."),
         ("The heat pump, veranda steps and posts.", "Die Wärmepumpe, Verandastufen und -pfosten."),
         ("Loggia floors, bridge-wall pieces and railings.", "Loggiaböden, Brückenwandstücke und Brüstungen."),
         ("Garden stair path, front retaining walls, entrance door, badminton net, the fixed garden door.", "Gartentreppenweg, vordere Stützmauern, Eingangstür, Badmintonnetz, die feste Gartentür.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
