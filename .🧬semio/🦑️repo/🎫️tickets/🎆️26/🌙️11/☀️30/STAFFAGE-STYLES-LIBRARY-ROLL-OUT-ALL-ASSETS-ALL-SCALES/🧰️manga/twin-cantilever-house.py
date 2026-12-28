"""🏘️ Twin cantilever house in manga ink: two crossing bars of smooth grey petrol concrete as 50 % tone on the light and spot black in the shadow, each window a white-framed cut at its own place, the upper bar flying 7 m over the veranda and 4 m over the entrance, black pool water with white ripples, the swing as three black strokes, the pipe as one line round the roof terrace."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "twin-cantilever-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the twin cantilever house: every wall, pane, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hauses mit zwei Auskragungen gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilevers of 7 m and 4 m, pool, veranda, swing and the pipe of 140 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragungen von 7 m und 4 m, Becken, Veranda, Schaukel und das Rohr von 140 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The smooth grey petrol skin is the 50 % tone without any pattern, its shadow sides spot black; every window is a black cut in a white frame, placed and sized for its room; the upper bar flies over black shadow; glass carries white diagonal glints, the pool is black water with white ripples; the pipe is one black line with four equal bends round the roof terrace.", "Die glatte graupetrolfarbene Schale ist der 50-%-Raster ohne jedes Muster, ihre Schattenseiten sind flächenschwarz; jedes Fenster ist ein schwarzer Schnitt in weißem Rahmen, nach seinem Raum gesetzt und bemessen; der obere Riegel fliegt über schwarzem Schatten; Glas trägt weiße Glanzdiagonalen, das Becken ist schwarzes Wasser mit weißen Wellen; das Rohr ist eine schwarze Linie mit vier gleichen Bögen um die Dachterrasse."), PROPORTION, ("Each wall is one closed solid with its openings; boards, joists and fascias of the veranda are one plate per level.", "Jede Wand ist ein geschlossener Körper mit ihren Öffnungen; Dielen, Lagerhölzer und Blenden der Veranda sind eine Platte je Ebene."), ("Interior, furniture, linings, bolts, pool steps.", "Innenausbau, Möbel, Laibungen, Schrauben, Beckentreppe.")),
    "100": (("The same house bolder: every wall and window kept in a wider white frame, one glint per large pane, two ripples, five posts under the pipe.", "Dasselbe Haus kräftiger: jede Wand und jedes Fenster bleibt in breiterem weißen Rahmen, ein Glanz je großer Scheibe, zwei Wellen, fünf Pfosten unter dem Rohr."), PROPORTION, ("Every second post and board stroke is left out.", "Jeder zweite Pfosten und Dielenstrich entfällt."), ("Interior, path joints, small glints.", "Innenausbau, Wegfugen, kleine Glanzlichter.")),
    "200": (("The two crossing masses in 50 % tone and black, the chosen windows as framed cuts, one glint on the street and one on the west glass, one ripple, the pipe as one black line without posts.", "Die zwei gekreuzten Massen in 50-%-Raster und Schwarz, die gewählten Fenster als gerahmte Schnitte, ein Glanz auf dem Straßen- und einer auf dem Westglas, eine Welle, das Rohr als eine schwarze Linie ohne Pfosten."), PROPORTION, ("Veranda and pool deck are one plate each; the glass under the pipe is three sheets.", "Veranda und Beckendeck sind je eine Platte; das Glas unter dem Rohr sind drei Scheiben."), ("Posts, board strokes, drive, bath window, guards of the ground-floor roofs.", "Pfosten, Dielenstriche, Zufahrt, Badfenster, Geländer der Erdgeschossdächer.")),
    "500": (("The sign of the house: a flying bar across a lying bar in 50 % tone, black glass and window squares, black soffits, black pool, the pipe as one black stroke.", "Das Zeichen des Hauses: ein fliegender Riegel quer über einem liegenden im 50-%-Raster, schwarzes Glas und schwarze Fensterquadrate, schwarze Untersichten, schwarzes Becken, das Rohr als ein schwarzer Strich."), PROPORTION, ("Four windows stand for each long side of the upper bar; lawn and soil join in one black band in the elevations.", "Vier Fenster stehen für jede Längsseite des oberen Riegels; Rasen und Erdreich werden in den Ansichten ein schwarzes Band."), ("Frames, glints, ripples, railing glass, steps, service door.", "Rahmen, Glanzlichter, Wellen, Geländerglas, Stufen, Nebentür.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed walls with real openings in 50 % tone, black on the garden and west faces, white window frames with black panes and a dark room behind every opening, black soffits and cast shadows, the pipe one loft whose sections stand square to the line.", "Die Zeichnung 1:50 als Körper: geschlossene Wände mit echten Öffnungen im 50-%-Raster, schwarz auf Garten- und Westflächen, weiße Fensterrahmen mit schwarzen Scheiben und hinter jeder Öffnung ein dunkler Raum, schwarze Untersichten und Schlagschatten, das Rohr ein Loft, dessen Schnitte quer zur Linie stehen."), PROPORTION, ("Shading is geometry: a wall turned from the light is black.", "Schattierung ist Geometrie: eine vom Licht abgewandte Wand ist schwarz."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls and windows, fewer glints, strokes and posts.", "Die Zeichnung 1:100 als Körper: dieselben Wände und Fenster, weniger Glanzlichter, Striche und Pfosten."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: walls with framed windows, one plate per deck, the pipe one loft over three sheets of glass.", "Die Zeichnung 1:200 als Körper: Wände mit gerahmten Fenstern, eine Platte je Deck, das Rohr ein Loft über drei Glasscheiben."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: two crossing masses with black glass and window squares cut into the walls, black soffits, black pool, black pipe.", "Das Zeichen 1:500 als Körper: zwei gekreuzte Massen mit schwarzem Glas und in die Wände geschnittenen Fensterquadraten, schwarze Untersichten, schwarzes Becken, schwarzes Rohr."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def ground(h, rich, fine, far, sign):
    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-6, 22), (-2.25, -0.1), (-17.5, 17.5), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-6, 22), (-2.25, 0), (-17.5, 17.5), views="ef", d3=False)
    h.mat("lawn")
    h.prism("terrain-lawn", "site", W_, "top", [(-6, -15), (22, -15), (22, 17.5), (-6, 17.5)], (-0.1, 0), [hole((1.7, 14.3), (10.3, 14.5))], role3="ground", views="p" if sign else "efp")
    h.mat("paving")
    h.box("terrain-sidewalk", "site", L_, (-6, 22), (-0.1, 0), (-16.5, -15), role3="ground", views="p" if sign else "efp")
    if not sign:
        h.box("terrain-forecourt", "site", L_, (4.0, 11.0), (-0.1, 0.01), (-12.5, -8.5), role3="ground")
        h.box("terrain-path", "site", L_, (6.65, 8.35), (-0.1, 0.01), (-15, -12.5), role3="ground")
        if rich:
            h.box("entrance-step", "site", W_, (6.25, 8.75), (-0.1, 0.15), (-9.75, -9.4), role3="ground")
    if rich:
        h.box("terrain-drive", "site", L_, (11.0, 14.0), (-0.1, 0.01), (-15, -8.9), role3="ground")
        h.box("terrain-service-yard", "site", L_, (1.2, 4.0), (-0.1, 0.01), (-10.1, -5.5), role3="ground")
    h.box("entrance-podium", "site", W_, (6.25, 8.75), (-0.1, 0.28), (-9.4 if rich else -9.75, -8.5), role3="ground")
    if fine:
        for i, z in enumerate((-14.4, -13.7, -13.0)):
            h.face(f"path-joint-{i + 1}", "site", K_, "T", 0.01, K([(6.7, z), (7.5, z + 0.02), (8.3, z)], 0.03).points, role3="ground")

    h.mat("lawn")
    if sign:
        h.face("cast-shadow", "site", K_, "T", 0.0, [(16, 2.5), (17.5, 1.0), (17.5, -7.0), (13.7, -7.0), (13.7, -15.0), (6.7, -15.0), (4, -12.5), (11, -12.5), (11, -5.5), (16, -5.5)], role3="ground")
    else:
        h.face("cast-shadow-bar", "site", K_, "T", 0.0, [(16, 2.5), (17.5, 1.0), (17.5, -7.0), (1.5, -7.0), (0, -5.5), (16, -5.5)], role3="ground", t=0.01)
        h.face("cast-shadow-upper", "site", K_, "T", 0.01, [(11, -5.5), (13.7, -5.5), (13.7, -15.0), (6.7, -15.0), (4.2, -12.5), (11, -12.5)], role3="ground", t=0.012)
        h.face("cast-shadow-garden", "site", K_, "T", 0.28, [(11, 9.5), (13.7, 6.8), (13.7, 2.5), (11, 2.5)], role3="ground", t=0.012)
    if fine:
        for i, (x, z, tall) in enumerate([(-4.6, -9.0, 0.2), (-2.9, 4.5, 0.16), (-1.1, -6.6, 0.22), (18.3, -4.2, 0.18), (19.3, 7.5, 0.22), (20.6, -11.4, 0.16), (17.3, 15.2, 0.2), (-3.4, 12.2, 0.18)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("stone")
    h.prism("pool-coping", "site", W_, "top", [(1.7, 10.3), (14.3, 10.3), (14.3, 14.5), (1.7, 14.5)], (-0.1, 0.14), [hole((2, 14), (10.6, 14.2))], role3="ground")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (2, 14), (-1.5, 0.0), (10.6, 14.2), role="glazing", role3="ground")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    ripples = [(3.0, 11.3, 7, 0.09), (7.6, 12.3, 9, 0.11), (4.4, 13.4, 6, 0.08)]
    for i, (x, z, n, w) in enumerate(ripples[: 3 if fine else 2 if rich else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", 0.0, zig(x, z, n, w if fine else 0.14 if rich else 0.2), role3="ground")

    h.mat("larch")
    h.box("pool-bench", "site", W_, (1.7, 3.9), (0.14, 0.59), (7.9, 8.4))
    h.prism("veranda", "site", W_, "top", [(0, 2.5), (16, 2.5), (16, 5.7), (11, 5.7), (11, 7.9), (4, 7.9), (4, 5.7), (0, 5.7)], (0, 0.28))
    if not sign:
        h.box("veranda-step-east", "site", W_, (0, 4), (0, 0.14), (5.7, 6.05))
        h.box("veranda-step-west", "site", W_, (11, 16), (0, 0.14), (5.7, 6.05))
        h.box("pool-deck", "site", W_, (1.7, 14.3), (0, 0.14), (7.9, 10.3))
    if rich:
        strokes = [((0.3, 3.1), (3.8, 3.12), 0.045), ((11.4, 3.6), (15.7, 3.58), 0.04), ((0.9, 4.3), (3.9, 4.32), 0.04), ((14.0, 4.9), (15.8, 4.88), 0.045), ((0.2, 5.3), (2.9, 5.31), 0.035), ((13.9, 2.9), (15.6, 2.92), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "site", K_, "T", 0.28, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)


EAST = [("child-1-bed", (-10.9, -10.3), (4.3, 4.9)), ("hallway", (-7.4, -7.0), (4.3, 4.9)), ("bathroom", (-5.8, -4.8), (4.55, 5.65)), ("terrace-door-east", (-3.1, -1.5), (3.4, 5.9)), ("master-bath", (0.2, 1.2), (4.55, 5.65)), ("armchair", (6.6, 7.2), (4.3, 4.9))]
WEST = [("child-2-desk", (-11.6, -11.0), (4.3, 4.9)), ("stair-high", (-6.3, -5.7), (5.0, 5.6)), ("stair-low", (-3.9, -3.3), (4.3, 4.9)), ("terrace-door-west", (-1.7, -0.1), (3.4, 5.9)), ("bed", (4.9, 5.5), (4.5, 4.9)), ("loggia", (8.3, 8.9), (4.3, 4.9))]


def signs(row):
    """🔲️ The four windows that stand for a long wall at 1:500, the small ones 50 mm larger all round."""
    kept = row[0], row[2] if row is EAST else row[1], row[3], row[5]
    return [(name, z, y) if y[1] - y[0] > 1 else (name, (round(z[0] - 0.05, 3), round(z[1] + 0.05, 3)), (round(y[0] - 0.05, 3), round(y[1] + 0.05, 3))) for name, z, y in kept]


def rooms(h, fine):
    """🕳️ The dark hearts of both tubes and the entrance: a room stays empty behind every opening; at the great glasses they reach from wall to wall."""
    h.mat("plasterboard")
    h.prism("room-bar", "house", K_, "top", [(1.2, -4.3), (4.4, -4.3), (4.4, -7.3), (10.6, -7.3), (10.6, -4.3), (14.8, -4.3), (14.8, 1.1), (15.1, 1.1), (15.1, 1.2), (0.4, 1.2), (0.4, 1.1), (1.2, 1.1)], (0.0, 2.85), views="")
    h.prism("room-upper", "house", K_, "top", [(4.4, -11.72), (10.6, -11.72), (10.6, -11.66), (9.8, -11.66), (9.8, 7.22), (10.6, 7.22), (10.6, 7.32), (4.4, 7.32), (4.4, 7.22), (5.2, 7.22), (5.2, -11.66), (4.4, -11.66)], (3.4, 6.1), views="")
    if fine:
        h.mat("screed")
        h.box("room-bar-floor", "house", W_, (0.4, 15.6), (0.0, 0.3), (-5.1, 2.1), views="")


def walls(h, rich, fine, far, sign):
    """🧱️ Two crossing tubes of one smooth skin; street and east lie in the light, garden and west in the ink."""
    dark = D_ if sign else K_
    h.mat("concrete")
    h.box("foundation", "house", K_, (0.03, 15.97), (-0.35, 0.0), (-5.47, 2.47), views="")
    h.mat("skin")
    bar = [(0, -0.05), (16, -0.05), (16, 3.72), (11, 3.72), (11, 3.0), (4, 3.0), (4, 3.72), (0, 3.72)]
    street = [hole((1.5, 2.5), (0.3, 2.7)), hole((11.9, 14.7), (1.9, 2.7))]
    garden = [hole((1.0, 4.0), (0.3, 2.7)), hole((4.4, 10.6), (0.3, 2.7)), hole((11.0, 15.0), (0.3, 2.7))]
    h.clad("bar-wall-street", "house", "S", bar, -5.5, street if not sign else street[1:], [], D_, D_)
    h.clad("bar-wall-garden", "house", "N", bar, 2.5, garden, [], D_, D_, dark)
    side = [(-5.1, -0.05), (2.1, -0.05), (2.1, 3.72), (-5.1, 3.72)]
    h.clad("bar-wall-east", "house", "W", side, 0.0, [hole((-2.3, 0.9), (1.2, 2.7))], [], D_, D_)
    west_glass = [hole((-3.1, 1.3), (0.3, 2.7))]
    h.clad("bar-wall-west", "house", "E", side if not h.a else [(-5.5, -0.05), (2.5, -0.05), (2.5, 3.72), (-5.5, 3.72)], 16.0, west_glass, [], D_, D_, dark)
    entrance = [hole((7.0, 8.0), (0.3, 2.7)), hole((8.2, 10.0), (0.3, 2.7))] + ([hole((5.0, 5.8), (1.9, 2.7))] if rich else [])
    h.clad("entrance-wall-street", "house", "S", [(4, -0.05), (11, -0.05), (11, 2.9), (4, 2.9)], -8.5, entrance, [], D_, D_)
    h.box("entrance-wall-east", "house", D_, (4, 4.4), (-0.05, 2.9), (-8.1, -5.5), views="")
    h.box("entrance-wall-west", "house", dark, (10.6, 11), (-0.05, 2.9), (-8.1, -5.5), views="")
    h.box("entrance-side", "house", D_, (10.6, 11), (-0.05, 2.9), (-8.5, -5.5), views="f", d3=False)
    long = [(-12.1, 2.85), (9.5, 2.85), (9.5, 6.82), (-12.1, 6.82)]
    keep = lambda row: [hole(z, y) for _, z, y in row] if not sign else [hole(z, y) for _, z, y in signs(row)]
    h.clad("upper-wall-east", "house", "W", long, 4.0, keep(EAST), [], D_, D_)
    h.clad("upper-wall-west", "house", "E", long if not h.a else [(-12.5, 2.85), (9.5, 2.85), (9.5, 6.82), (-12.5, 6.82)], 11.0, keep(WEST), [], D_, D_, dark)
    h.clad("upper-wall-street", "house", "S", [(4, 2.85), (11, 2.85), (11, 6.82), (4, 6.82)], -12.5, [hole((5.0, 6.8), (4.3, 5.9)), hole((8.2, 10.0), (4.3, 5.9))], [], D_, D_)
    h.box("upper-beam-garden", "house", dark, (4.4, 10.6), (6.1, 6.82), (9.1, 9.5), views="")
    h.box("upper-edge-garden", "house", dark, (4.4, 10.6), (2.88, 3.4), (9.1, 9.5), views="")
    h.box("soffit-garden", "house", K_, (4.4, 10.6), (2.85, 3.0), (2.5, 9.5), views="")
    h.box("soffit-street", "house", K_, (4.4, 10.6), (2.85, 3.0), (-12.1, -8.5), views="")
    h.mat("concrete")
    h.box("upper-floor", "house", W_, (4.4, 10.6), (3.0, 3.4), (-12.1, 9.1), views="")
    if not sign:
        h.mat("skin")
        h.face("cantilever-shadow-on-entrance", "house", K_, "S", -8.5, [(4.0, 2.85), (4.0, 2.8), (5.0, 2.35)] + shade((4.0, 11.0), (2.35, 2.85), entrance)[2:])
    h.mat("aluminium")
    ring = lambda x, z: [(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])]
    h.prism("coping-upper", "house", W_, "top", ring((4, 11), (-12.5, 9.5)), (6.82, 6.85), [hole((4.4, 10.6), (-12.1, 9.1))])
    h.prism("coping-ground-east", "house", W_, "top", [(0, -5.5), (4, -5.5), (4, -5.1), (0.4, -5.1), (0.4, 2.1), (4, 2.1), (4, 2.5), (0, 2.5)], (3.72, 3.75))
    h.prism("coping-ground-west", "house", W_, "top", [(16, -5.5), (11, -5.5), (11, -5.1), (15.6, -5.1), (15.6, 2.1), (11, 2.1), (11, 2.5), (16, 2.5)], (3.72, 3.75))


def roofs(h, rich, fine, sign):
    h.mat("roofing")
    h.box("roof-upper", "house", W_, (4.4, 10.6), (6.1, 6.55), (-12.1, 9.1), views="p")
    h.box("roof-ground-east", "house", W_, (0.4, 4.0), (3.0, 3.45), (-5.1, 2.1), views="p")
    h.box("roof-ground-west", "house", W_, (11, 15.6), (3.0, 3.45), (-5.1, 2.1), views="p")
    if not sign:
        h.face("parapet-shadow-upper", "house", K_, "T", 6.55, [(4.4, 9.1), (10.6, 9.1), (10.3, 8.8), (4.7, 8.8), (4.7, -11.8), (4.4, -12.1)])
        h.face("upper-shadow-on-roof", "house", K_, "T", 3.45, [(11, 2.1), (12.4, 2.1), (12.4, -4.6), (11.9, -5.1), (11, -5.1)])
        h.face("parapet-shadow-east", "house", K_, "T", 3.45, [(0.4, 2.1), (4.0, 2.1), (4.0, 1.8), (0.7, 1.8), (0.7, -4.8), (0.4, -5.1)])
    if fine:
        h.mat("larch")
        for i, (x, a, b) in enumerate(((5.3, -5.4, 8.5), (6.4, -5.6, 3.1), (7.5, -5.3, 8.6), (9.0, 0.2, 8.4), (10.0, 0.4, 6.0))):
            h.face(f"terrace-board-{i + 1}", "house", K_, "T", 6.55, K([(x, a), (x + 0.01, (a + b) / 2), (x, b)], 0.045).points)
    if rich:
        h.mat("concrete")
        h.box("stair-house-curb", "house", W_, (8.5, 10.6), (6.55, 6.7), (-6.0, -0.5))
    h.mat("glass")
    h.box("stair-house", "house", K_, (8.5, 10.6), (6.7 if rich else 6.55, 8.9), (-6.0, -0.5), role="glazing")
    h.mat("aluminium")
    h.box("stair-house-roof", "house", W_, (8.4, 10.7), (8.9, 9.1), (-6.1, -0.4))
    h.mat("glass")
    if rich:
        h.glint("stair-house-glint", "house", "E", 10.6, -4.6, (6.8, 8.65), 0.22, 0.8)
        h.glint("stair-house-glint-east", "house", "W", 8.5, -3.1, (6.8, 8.65), 0.22, 0.8)


def openings(h, rich, fine, far, sign):
    """🪟️ Every cut where its room wants it, in a white frame; the doors to the garden stay on their bones."""
    h.mat("glass")
    g, frame = 0.07 if fine else 0.08 if rich else 0.1 if far else 0.0, "frame"
    s = g * 0.8
    h.pane("kitchen-glazing", "house", "N", (1.0, 4.0), (0.3, 2.7), (2.34, 2.395), g, frame, rim=2.5)
    h.pane("dining-fixed", "house", "N", (4.4, 7.5), (0.3, 2.7), (2.34, 2.395), g, frame, rim=2.5)
    h.pane("dining-panel", "sliding-door", "N", (7.44, 10.6), (0.3, 2.7), (2.27, 2.325), g, frame, rim=2.36)
    h.pane("living-glazing", "house", "N", (11.0, 15.0), (0.3, 2.7), (2.34, 2.395), g, frame, rim=2.5)
    h.pane("living-west", "house", "E", (-3.1, 1.3), (0.3, 2.7), (15.84, 15.895), g, frame, rim=16.0)
    h.pane("child-1", "house", "S", (5.0, 6.8), (4.3, 5.9), (-12.4, -12.36), g, frame)
    h.pane("child-2", "house", "S", (8.2, 10.0), (4.3, 5.9), (-12.4, -12.36), g, frame)
    h.pane("loggia-glass-east", "house", "N", (4.4, 6.48), (3.4, 6.1), (7.75, 7.8))
    h.pane("loggia-door", "loggia-door", "N", (6.42, 8.58), (3.4, 6.1), (7.68, 7.73))
    h.pane("loggia-glass-west", "house", "N", (8.52, 10.6), (3.4, 6.1), (7.75, 7.8))
    h.pane("living-clerestory", "house", "S", (11.9, 14.7), (1.9, 2.7), (-5.4, -5.36), s, frame)
    h.pane("kitchen-window", "house", "W", (-2.3, 0.9), (1.2, 2.7), (0.1, 0.14), g, frame)
    h.pane("hall-sidelight", "house", "S", (8.2, 10.0), (0.3, 2.7), (-8.4, -8.36), g, frame)
    for name, z, y in EAST if not sign else signs(EAST):
        h.pane(name + "-window", "house", "W", z, y, (4.1, 4.14), s, frame)
    for name, z, y in WEST if not sign else signs(WEST):
        h.pane(name + "-window", "house", "E", z, y, (10.84, 10.895), g, frame, rim=11.0)
    if rich:
        h.pane("bath-window", "house", "S", (5.0, 5.8), (1.9, 2.7), (-8.4, -8.36), s, frame)
    h.mat("frame")
    h.box("front-door", "house", W_, (7.0, 8.0), (0.3, 2.7), (-8.41, -8.35), role="detail")
    if not sign:
        h.box("service-door", "house", W_, (1.5, 2.5), (0.3, 2.7), (-5.41, -5.35), role="detail")
    if fine:
        h.face("front-door-handle", "house", K_, "S", -8.41, K([(7.82, 1.15), (7.84, 1.3), (7.82, 1.45)], 0.035).points)
    if sign:
        return
    h.mat("glass")
    street, tall = (4.3 + g, 5.9 - g), (0.3 + g, 2.7 - g)
    h.glint("child-1-glint-1", "house", "S", -12.41, 5.25, street, 0.2, 0.7)
    h.glint("living-west-glint-1", "house", "E", 15.905, -2.8, tall, 0.24, 0.75)
    if rich:
        h.glint("child-2-glint-1", "house", "S", -12.41, 8.45, street, 0.2, 0.7)
        h.glint("loggia-glint-1", "house", "N", 7.8, 9.0, (3.4, 6.1), 0.24, 0.85)
        h.glint("living-glint-1", "house", "N", 2.405, 12.2, tall, 0.24, 0.75)
        h.glint("kitchen-glint-1", "house", "N", 2.405, 1.7, tall, 0.22, 0.75)
        h.glint("kitchen-window-glint", "house", "W", 0.09, -1.6, (1.2 + g, 2.7 - g), 0.2, 0.55)
    if fine:
        h.glint("child-1-glint-2", "house", "S", -12.41, 5.6, street, 0.08, 0.7)
        h.glint("child-2-glint-2", "house", "S", -12.41, 8.8, street, 0.08, 0.7)
        h.glint("living-west-glint-2", "house", "E", 15.905, -2.4, tall, 0.08, 0.75)
        h.glint("loggia-glint-2", "house", "N", 7.8, 5.0, (3.4, 6.1), 0.2, 0.85)
        h.glint("dining-glint-1", "house", "N", 2.405, 5.4, tall, 0.22, 0.75)


def pipe(h, rich, fine, far, sign):
    """🧵️ One line, four equal bends of 0.73 m: up from its plate, along the east edge, round the tip, back along the west edge and down."""
    if not sign:
        h.mat("safety-glass")
        h.box("loggia-railing", "house", L_, (4.4, 10.6), (3.4, 4.5), (9.4, 9.42), role="glazing", flags=("sheet",))
        guard = [(p[0], p[2]) for p in route([(4.18, 0, -6.0), (4.18, 0, 9.32), (10.82, 0, 9.32), (10.82, 0, -0.6)], 0.75, 5)]
        inner = [(p[0], p[2]) for p in route([(4.22, 0, -6.0), (4.22, 0, 9.28), (10.78, 0, 9.28), (10.78, 0, -0.6)], 0.71, 5)]
        h.prism("balcony-glass", "house", L_, "top", guard + inner[::-1], (6.85, 7.51), role="glazing")
        if rich:
            h.box("terrace-glass-end", "house", L_, (4.4, 8.5), (6.55, 7.65), (-6.01, -5.99), role="glazing", flags=("sheet",))
    if rich:
        h.prism("east-terrace-guard", "house", L_, "top", [(4.0, -5.32), (0.18, -5.32), (0.18, 2.32), (4.0, 2.32), (4.0, 2.28), (0.22, 2.28), (0.22, -5.28), (4.0, -5.28)], (3.75, 4.5), role="glazing")
        h.prism("west-terrace-guard", "house", L_, "top", [(11.0, -5.32), (15.82, -5.32), (15.82, 2.32), (11.0, 2.32), (11.0, 2.28), (15.78, 2.28), (15.78, -5.28), (11.0, -5.28)], (3.75, 4.5), role="glazing")
    h.mat("steel-pure-orange")
    n = 8 if fine else 6 if rich else 5 if far else 4
    top = 7.5802
    line = route([(4.2, 6.85, -6.7302), (4.2, top, -6.7302), (4.2, top, 9.3), (10.8, top, 9.3), (10.8, top, -1.3302), (10.8, 6.85, -1.3302)], 0.7301, n)
    line = [p for i, p in enumerate(line) if i == 0 or math.dist(p, line[i - 1]) > 0.02]
    last = len(line) - 1
    tip = last // 2
    east, west = 2 * n + 2, last - 2 * n - 2
    h.tube("orange-pipe", "house", K_, line, 0.0698, {"elevation": [(n, last - n, 6.0)], "front": [(tip + 1, last)], "plan": [(0, last)]})
    if rich:
        posts = [(4.2, z) for z in (-6.0, -3.09, -0.17, 2.74, 5.66, 8.57)] + [(4.93, 9.3), (7.5, 9.3), (10.07, 9.3)] + [(10.8, z) for z in (-0.6, 2.46, 5.51, 8.57)]
        for i, (x, z) in enumerate(posts if fine else posts[2:6:2] + [posts[7]] + posts[10:12]):
            h.pipe(f"pipe-post-{i + 1:02d}", "house", K_, [(x, 6.86, z), (x, 7.52, z)], 0.021 if fine else 0.03, role="detail")
        h.box("pipe-base-east", "house", K_, (4.08, 4.32), (6.85, 6.87), (-6.85, -6.61))
        h.box("pipe-base-west", "house", K_, (10.68, 10.92), (6.85, 6.87), (-1.45, -1.21))


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    walls(h, rich, fine, far, sign)
    roofs(h, rich, fine, sign)
    openings(h, rich, fine, far, sign)
    rooms(h, fine)
    if sign:
        h.trim("efp", *[f"{name}-window*" for name, _, _ in EAST])
    pipe(h, rich, fine, far, sign)
    h.mat("unit")
    h.box("heat-pump", "house", K_, (-1.05, -0.5), (0.0, 1.0), (-4.8, -3.6))
    h.mat("rope")
    reach = 2.08 if not sign else 2.05
    h.member("swing-rope-near", "swing-seat", K_, (0, 0, -0.21), (reach, 0, -0.21), 0.016)
    h.member("swing-rope-far", "swing-seat", K_, (0, 0, 0.21), (reach, 0, 0.21), 0.016)
    h.mat("larch")
    h.member("swing-seat-board", "swing-seat", K_, (reach, -0.09, 0), (reach, 0.09, 0), (0.04 if not sign else 0.1, 0.5))
    h.trim("ep", *[f"{name}-window*" for name, _, _ in WEST], "living-west*")
    h.trim("fp", "dining-panel*", "living-glazing*", "kitchen-glazing*", "dining-fixed*")
    h.trim("f", "loggia-door", "terrain-forecourt", "terrain-path", "terrain-drive")
    h.trim("f", *(["terrace-glass-end", "pipe-post-03", "veranda-step-west"] if mid else []))
    h.trim("e", "dining-panel*", "loggia-door", "terrain-path", *(["terrain-forecourt"] if not fine else []))


draw, model = sheet(build, SLUG)
