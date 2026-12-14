"""🎨 A cream wedge on a street corner sticks its glass nose 8 m over the carport and wears a grass-green football pitch in a sky-blue cage."""
import sys
from math import cos, sin, radians
from house_kit import House, soft


def build(scale):
    k = House("corner-football-house", scale)
    P, bar, blob, pick = k.pillow, k.bar, k.blob, k.pick
    rich, toy, far = scale == 50, scale <= 100, scale == 500
    c = k.soft
    nose = lambda z: 26.415 - 0.2612 * z
    glass = lambda z: 23.14 - 0.2715 * z

    # corner plot: street on two sides, lawn inside the kerb, gravel forecourt, pool terrace
    k.wedge("soil", "site", "shade", "soil", soft([(-17.1, -9, 40.5, -3, -0.4), (19.6, -9, 30.7, -3, -0.4)], c), None, e=6, role="ground")
    k.wedge("street", "site", "ink", "paving", soft([(-17.1, -9, 40.5, -0.65, -0.13), (19.6, -9, 30.7, -0.65, -0.13)], 0.25), None, e=6, role="ground")
    k.wedge("lawn", "site", "grass", "lawn", soft([(-13.4, -9, 35.7, -0.5, 0), (19.6, -9, 26.9, -0.5, 0)], 0.25), None, e=6, role="ground")
    if scale <= 200:
        k.wedge("forecourt", "site", "cream", "gravel", soft([(-7.6, 20.3, 34.0, -0.3, 0.05), (2.0, 17.8, 31.4, -0.3, 0.05)], 0.17), None, role="ground")
        P("pool-terrace", "site", "cream", "paving", (3, 9.6), (-0.3, 0.05), (7.6, 12.6), role="ground")

    # plunge pool in the side garden
    P("pool-shell", "site", "cream", "concrete", (4.2, 8.8), (-1.45, 0.08), (8.7, 11.7))
    k.bury("pool-shell")
    P("pool-water", "pool-water", "sky", "water", (4.5, 8.5), (-0.6, 0.15), (9, 11.4), role="ground")

    # ground floor: its street front follows the plot corner; annex to the garden
    k.wedge("ground-floor", "house", "cream", "render", soft([(-7.6, 3, 20.4, 0, 3.0), (7.6, 3, 16.33, 0, 3.0)], c), None)
    P("annex", "house", "cream", "render", (9.6, 16.33), (0, 3.5), (7.0, 11.6))
    P("annex-roof", "house", "sunflower", "roof-gravel", (9.45, 16.5), (3.3, pick(3.95, 3.95, 4.0, 4.1)), (7.6, 11.75))

    # upper storey: 3 m overhang north, 8 m bridge over carport and entrance, askew glass nose
    full = (2.75, 7.1, -7.6, 7.6)
    k.prism("overhang", "north-overhang", "cream", "render", soft([(0, *full), (3, *full)], c, end=False))
    k.prism("upper-storey", "house", "cream", "render", [(3, *full), (18.36, *full)])
    if toy:
        k.prism("nose", "south-cantilever", "cream", "render", soft([(18.36, *full), (21.2, *full), (25.1, 2.75, 7.1, -7.6, -6.9)], 0.15, start=False))
        for name, y0, y1 in (("loggia-floor", 2.75, 3.45), ("loggia-roof", 6.3, 7.1)):
            k.prism(name, "south-cantilever", "cream", "concrete", soft([(21.2, y0, y1, 7.0, 7.6), (24.43, y0, y1, -4.75, 7.6), (25.1, y0, y1, -7.6, 5.03), (28.35, y0, y1, -7.6, -7.0)], 0.15))
        P("bridge-wall-west", "south-cantilever", "cream", "render", (24.9, 28.35), (3.2, 6.5), (-7.6, -7.15))
        P("bridge-wall-east", "south-cantilever", "cream", "render", (21.0, 24.4), (3.2, 6.5), (7.15, 7.6))
        P("spine-fin", "south-cantilever", "cream", "concrete", (23.1, 26.4), (3.3, 6.4), (-0.2, 0.2))
    else:
        k.prism("nose", "south-cantilever", "cream", "render", soft([(18.36, *full), (24.43, *full), (28.35, 2.75, 7.1, -7.6, -6.8)], 0.3, start=False))

    # the whole roof is a five-a-side pitch
    top = pick(7.65, 7.65, 7.7, 7.8)
    turf = (6.9, top, -6.9, 6.9)
    k.prism("pitch-overhang", "north-overhang", "grass", "roof-turf", soft([(0.7, *turf), (3, *turf)], 0.3, end=False))
    k.prism("pitch", "house", "grass", "roof-turf", [(3, *turf), (18.36, *turf)])
    k.prism("pitch-nose", "south-cantilever", "grass", "roof-turf", soft([(18.36, *turf), (23.9, *turf), (27.3, 6.9, top, -6.9, -6.3)], 0.3, start=False))

    # cage of curved turquoise pipes: ribs of one colour and weight, a rib at each end at every scale, ridge and two purlins
    r = pick(0.12, 0.15, 0.19, 0.28)
    arch = lambda x, y0: [(x, y0, -7.4), (x, 9.17, -6.95), (x, 10.0, -5.61), (x, 10.52, -3.43), (x, 10.69, 0), (x, 10.52, 3.43), (x, 10.0, 5.61), (x, 9.17, 6.95), (x, y0, 7.4)]
    bar("fence-ridge", "house", "sky", "steel-turquoise", (0.2, 10.69, 0), (22.8, 10.69, 0), r)
    bar("fence-purlin-west", "house", "sky", "steel-turquoise", (0.2, 10.0, -5.61), (22.8, 10.0, -5.61), r)
    bar("fence-purlin-east", "house", "sky", "steel-turquoise", (0.2, 10.0, 5.61), (22.8, 10.0, 5.61), r)
    for j, x in enumerate(pick((0.2, 5.85, 11.5, 17.15, 22.8), (0.2, 5.85, 11.5, 17.15, 22.8), (0.2, 11.5, 22.8), (0.2, 22.8))):
        k.pipe("fence-rib-%d" % j, "north-overhang" if x < 3 else "house" if x < 18.36 else "south-cantilever", "sky", "steel-turquoise", arch(x, top - 0.1), r, steps=3)

    # two goals
    g = pick(0.09, 0.11, 0.14, 0.2)
    for name, bone, x, back in (("goal-north", "north-overhang", 1.6, 0.6), ("goal-south", "south-cantilever", 21.6, 22.6)):
        k.pipe(name, bone, "cream", "steel-white", [(x, top - 0.1, -1.5), (x, 8.55, -1.5), (x, 8.85, -1.2), (x, 8.85, 1.2), (x, 8.55, 1.5), (x, top - 0.1, 1.5)], g, steps=3)
        if rich:
            for side, z in (("west", -1.5), ("east", 1.5)):
                bar("%s-stay-%s" % (name, side), bone, "cream", "steel-white", (x, 8.8, z), (back, top, z), 0.07)

    # spiral stair from the loggia to the pitch: turquoise column, guard hoop, fat treads
    if scale <= 200:
        k.pipe("spiral-column", "south-cantilever", "sky", "steel-turquoise", [(26.05, 3.4, -5.6), (26.05, 6.0, -5.6), (26.05, 7.5, -5.6), (26.3, 7.95, -5.7), (26.8, 8.1, -5.88), (27.25, 8.1, -6.03)], pick(0.12, 0.14, 0.18, 0), steps=3)
        ring = [(26.05 + 1.25 * cos(radians(a)), 8.1, -5.6 + 1.25 * sin(radians(a))) for a in (-20, 25, 70, 115, 160, 205, 250)]
        k.pipe("spiral-guard-hoop", "south-cantilever", "sky", "steel-turquoise", ring, pick(0.07, 0.085, 0.12, 0), steps=3)
    if toy:
        for j, a in enumerate(pick((250, 115, 25, 160), (), (), ())):
            x, z = 26.05 + 1.25 * cos(radians(a)), -5.6 + 1.25 * sin(radians(a))
            bar("spiral-guard-post-%d" % j, "south-cantilever", "sky", "steel-turquoise", (x, top - 0.1, z), (x, 8.05, z), 0.06)
        n = pick(10, 4, 0, 0)
        for j in range(n):
            a, y = radians(20 + j * 360 / n * 1.05), 3.75 + j * 3.0 / (n - 1)
            bar("spiral-tread-%d" % j, "south-cantilever", "cream", "steel-turquoise", (26.05, y, -5.6), (26.05 + 1.0 * cos(a), y, -5.6 + 1.0 * sin(a)), pick(0.09, 0.11, 0, 0))

    # glass nose: six panes askew behind the loggia, glass railings on loggia and roof
    if toy:
        for j in range(6 if rich else 2):
            za = -7.2 + 2.4 * j + (0.12 if j > 2 else 0) if rich else (-7.2, 0.24)[j]
            zb = za + (2.28 if rich else 6.96)
            k.prism("front-pane-%d" % j, "south-cantilever", "sky", "glass", [(glass(zb) - 0.02, 3.45, 6.3, zb - 0.9, zb), (glass(za) + 0.02, 3.45, 6.3, za, za + 0.9)], role="glazing", near={"f": 0.6})
        for name, za, zb in (("loggia-railing-west", -7.1, -0.2), ("loggia-railing-east", 0.2, 7.1)):
            k.prism(name, "south-cantilever", "sky", "glass", [(nose(zb) - 0.2, 3.45, 4.55, zb - 0.6, zb), (nose(za) - 0.1, 3.45, 4.55, za, za + 0.6)], role="glazing")
        k.prism("roof-railing", "south-cantilever", "sky", "glass", [(nose(7.1) - 0.3, 7.5, 8.0, 6.5, 7.1), (nose(-7.1) - 0.2, 7.5, 8.0, -7.1, -6.5)], role="glazing")
    else:
        for j in range(pick(0, 0, 3, 2)):
            w = pick(0, 0, 4.6, 6.9)
            za = -7.0 + j * (w + 0.1)
            zb = za + w
            k.prism("front-pane-%d" % j, "south-cantilever", "sky", "glass", [(nose(zb) - 0.15, 3.5, 6.2, zb - 1.6, zb), (nose(za) + pick(0, 0, 0.12, 0.25), 3.5, 6.2, za, za + 1.6)], role="glazing", near={"f": 6})

    # swing under the cantilever
    rope = pick(0.03, 0.035, 0.045, 0.07)
    k.own_bar("swing-rope-west", "swing-seat", "ink", "rope", (0.0, 0.0, -0.22), (2.2, 0.0, -0.22), rope, role="texture")
    k.own_bar("swing-rope-east", "swing-seat", "ink", "rope", (0.0, 0.0, 0.22), (2.2, 0.0, 0.22), rope, role="texture")
    a, w = pick(0.1, 0.11, 0.14, 0.2), pick(0.34, 0.36, 0.4, 0.5)
    k.own_pillow("swing-seat", "swing-seat", "cherry", "timber", [(2.25 - a, 0, 0.36 * w, w * 0.85), (2.25 - 0.5 * a, 0, 0.6 * w, w), (2.25 + 0.5 * a, 0, 0.6 * w, w), (2.25 + a, 0, 0.36 * w, w * 0.85)])

    # glazing of the ground floor
    P("glass-garden-fixed", "house", "sky", "glass", (6.35, 8.9), (0.15, 2.55), (7.48, 7.72), along="z", role="glazing")
    P("sliding-door", "sliding-door", "sky", "glass", (3.9, 6.45), (0.15, 2.55), (7.6, pick(7.86, 7.9, 7.95, 8.05)), along="z", role="glazing")
    k.prism("glass-street", "house", "sky", "glass", [(16.45, 0.15, 2.55, 5.3, 6.2), (17.95, 0.15, 2.55, 1.2, 2.1)], role="glazing")
    if scale <= 200:
        P("door", "house", "cherry", "timber", (18.45, 18.85), (0.15, 2.35), (-1.95, -0.85), along="x")
        for j, (x0, x1, y0, y1) in enumerate(((4.3, 6.7, 1.05, 2.45), (14.35, 16.75, 1.05, 2.45))):
            P("glass-west-%d" % j, "house", "sky", "glass", (x0, x1), (y0, y1), (-7.74, -7.48), along="z", role="glazing")
        P("glass-north", "house", "sky", "glass", (2.86, 3.12), (0.15, 2.55), (1.2, 6.2), along="x", role="glazing")
    if rich:
        P("glass-west-small", "house", "sky", "glass", (8.25, 9.25), (1.65, 2.45), (-7.74, -7.48), along="z", role="glazing")
        P("glass-annex-north", "house", "sky", "glass", (9.46, 9.72), (0.15, 2.35), (9.7, 10.7), along="x", role="glazing")
    if toy:
        P("glass-north-0", "house", "sky", "glass", (2.86, 3.12), (1.05, 2.45), (-6.3, -4.3), along="x", role="glazing")
        P("glass-north-1", "house", "sky", "glass", (2.86, 3.12), (0.15, 2.35), (-2.4, -1.4), along="x", role="glazing")
        P("glass-annex-south", "house", "sky", "glass", (16.2, 16.46), (1.05, 2.45), (8.8, 10), along="x", role="glazing")
        P("glass-annex-east", "house", "sky", "glass", (11.8, 14.8), (1.85, 2.65), (11.48, 11.74), along="z", role="glazing")

    # glazing of the upper storey: three panes north, two aligned rows of tiny windows along both long walls, thinned at the same positions in both rows
    for j, (z0, z1) in enumerate(((-6.6, -3.3), (-2.2, -0.5), (1.2, 6.2)) if scale <= 200 else ((-6.4, -1.0), (1.2, 6.2))):
        P("glass-upper-north-%d" % j, "north-overhang", "sky", "glass", (pick(-0.14, -0.16, -0.2, -0.3), 0.12), (3.4, 6.0), (z0, z1), along="x", role="glazing")
    step = pick(1, 2, 3, 6)
    for row, y in enumerate(pick((4.8, 5.7), (4.8, 5.7), (4.78, 5.72), (4.72, 5.78))):
        for side, z, count in (("west", -7.6, 20), ("east", 7.6, 16)):
            for j in range(0, count, step):
                x = 1.8 + 1.2 * j
                bone = "north-overhang" if x < 3 else "house" if x < 18.36 else "south-cantilever"
                blob("porthole-%s-%d-%d" % (side, row, j // step), bone, "sky", "glass", (x, y, z), (pick(0.3, 0.36, 0.48, 0.62), pick(0.3, 0.34, 0.4, 0.43), pick(0.12, 0.14, 0.2, 0.3)), role="glazing")

    if rich:
        bar("glint-0", "house", "cream", "glass", (6.8, 1.5, 7.74), (7.2, 2.1, 7.74), 0.07, role="glazing")
        bar("glint-1", "sliding-door", "cream", "glass", (4.4, 1.5, 7.88), (4.8, 2.1, 7.88), 0.07, role="glazing")

    k.publish(
        ("A cream wedge of an upper storey follows the 75 degree street corner and sticks its askew glass nose 8 m over carport and entrance; the whole roof is a grass-green football pitch with two goals in a cage of fat sky-blue pipes, a spiral stair climbs from the loggia, a cherry swing hangs under the cantilever and a plunge pool brims in the side garden.", "Ein cremefarbener Keil von Obergeschoss folgt der 75-Grad-Strassenecke und streckt seine schräge Glasnase 8 m über Carport und Eingang; das ganze Dach ist ein grasgrüner Fussballplatz mit zwei Toren in einem Käfig aus dicken himmelblauen Rohren, eine Wendeltreppe steigt aus der Loggia, eine kirschrote Schaukel hängt unter der Auskragung und ein Tauchbecken schwappt im Seitengarten."),
        ("Every mass is a soap bar without a corner; the pitch is swollen to 0.75 m, the cage pipes to %d mm, the goals to %d mm, the tiny windows to bubbles of %d mm, the swing ropes to %d mm." % (pick(240, 300, 380, 560), pick(180, 220, 280, 400), pick(600, 680, 880, 1200), pick(60, 70, 90, 140)), "Jede Masse ist ein Seifenstück ohne Ecke; der Platz ist auf 0,75 m geschwollen, die Käfigrohre auf %d mm, die Tore auf %d mm, die winzigen Fenster zu Blasen von %d mm, die Schaukelseile auf %d mm." % (pick(240, 300, 380, 560), pick(180, 220, 280, 400), pick(600, 680, 880, 1200), pick(60, 70, 90, 140))),
        [("Walls, insulation and slabs are one cream mass per bone; the loggia is a floor, a roof, two bridge walls, the spine fin, six panes and two railing plates; the cage is five ribs, ridge and two purlins; ten treads; two aligned rows of 20 west and 16 east bubbles.", "Wände, Dämmung und Decken sind eine cremefarbene Masse je Knochen; die Loggia ist ein Boden, ein Dach, zwei Brückenwände, die Mittelscheibe, sechs Scheiben und zwei Brüstungsplatten; der Käfig sind fünf Rippen, First und zwei Pfetten; zehn Tritte; zwei fluchtende Reihen von 20 West- und 16 Ostblasen."),
         ("Four treads, goals without stays; the glass front is one pane on each side of the spine fin; every second bubble in both rows.", "Vier Tritte, Tore ohne Streben; die Glasfront ist eine Scheibe je Seite der Mittelwand; jede zweite Blase in beiden Reihen."),
         ("The nose is one wedge with three glass bubbles; spiral stair as column and hoop; three ribs, one at each end; every third bubble in both rows.", "Die Nase ist ein Keil mit drei Glasblasen; Wendeltreppe als Stütze und Reif; drei Rippen, eine an jedem Ende; jede dritte Blase in beiden Reihen."),
         ("Two glass bubbles on the nose, a rib at each end, every sixth bubble in both rows (four west, three east).", "Zwei Glasblasen an der Nase, eine Rippe an jedem Ende, jede sechste Blase in beiden Reihen (vier West, drei Ost).")],
        [("Frames, foundations, interior walls, stair, heat pump inside, light channel.", "Rahmen, Fundamente, Innenwände, Treppe, Wärmepumpe innen, Lichtkanal."),
         ("Glints, goal stays, guard posts of the spiral stair, two small windows.", "Glanzlichter, Torstreben, Geländerpfosten der Wendeltreppe, zwei kleine Fenster."),
         ("Treads of the spiral stair, loggia parts, the small windows of ground floor and annex.", "Tritte der Wendeltreppe, Loggiateile, die kleinen Fenster von Erdgeschoss und Anbau."),
         ("Forecourt, pool terrace, door, spiral stair, the west and north windows of the ground floor.", "Vorplatz, Beckenterrasse, Tür, Wendeltreppe, die West- und Nordfenster des Erdgeschosses.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
