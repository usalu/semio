"""🏘️ Twin cantilever house in manga ink: two crossing white bars, the upper one a tube with rows of tiny black windows that flies 7 m over the veranda and 4 m over the entrance, black glass with glints, black pool water with white ripples, the swing as three black strokes, the one pipe in 50 % tone."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "twin-cantilever-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the twin cantilever house: every wall, pane, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hauses mit zwei Auskragungen gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilevers of 7 m and 4 m, pool, veranda, swing and the pipe of 140 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragungen von 7 m und 4 m, Becken, Veranda, Schaukel und das Rohr von 140 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("Two crossing white bars with a firm contour: the upper tube carries twelve tiny black windows in white frames on each long wall and ends towards the street in two black bedroom panes with glints; spot-black soffits and cast shadows under both cantilevers, black pool water with white zigzag ripples in a white coping, the veranda white with tapered board strokes, the swing as two black ropes and a black seat on its bone, the roof pipe as the only 50 % tone, lawn as white paper with tufts over black soil and street.", "Zwei sich kreuzende weiße Riegel mit fester Kontur: die obere Röhre trägt je Längswand zwölf winzige schwarze Fenster in weißen Rahmen und endet zur Straße in zwei schwarzen Schlafzimmerscheiben mit Glanz; flächenschwarze Untersichten und Schlagschatten unter beiden Auskragungen, schwarzes Beckenwasser mit weißen Zickzackwellen in weißer Einfassung, die Veranda weiß mit an- und abschwellenden Dielenstrichen, die Schaukel als zwei schwarze Seile und schwarzer Sitz an ihrem Knochen, das Dachrohr als einziger 50-%-Raster, Rasen als weißes Papier mit Büscheln über schwarzem Erdreich und Straße."), PROPORTION, ("Each wall is one white slab from floor to parapet with its openings; frames are white boxes behind the panes; the veranda is one plate.", "Jede Wand ist eine weiße Scheibe vom Boden bis zur Attika mit ihren Öffnungen; Rahmen sind weiße Kästen hinter den Scheiben; die Veranda ist eine Platte."), ("Interior walls, stairs, furniture, sanitary ware, sills, pool shell below the water.", "Innenwände, Treppen, Möbel, Sanitär, Fensterbänke, Beckenschale unter dem Wasser.")),
    "100": (("The same house bolder: all openings kept, frames only on the large panes, one glint per large pane, two ripples, two board strokes, pipe posts as black strokes, four tufts.", "Dasselbe Haus kräftiger: alle Öffnungen bleiben, Rahmen nur an den großen Scheiben, ein Glanz je großer Scheibe, zwei Wellen, zwei Dielenstriche, Rohrpfosten als schwarze Striche, vier Büschel."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, sills, door handle, small glints.", "Innenausbau, Fensterbänke, Türgriff, kleine Glanzlichter.")),
    "200": (("The massing: white bars with the rows of tiny windows as black squares, black glass bands, black soffits, one black cast shadow per bar, black pool with one ripple, swing kept on its bone, pipe in 50 % tone.", "Die Baumasse: weiße Riegel mit den Reihen winziger Fenster als schwarze Quadrate, schwarze Glasbänder, schwarze Untersichten, ein schwarzer Schlagschatten je Riegel, schwarzes Becken mit einer Welle, Schaukel an ihrem Knochen, Rohr im 50-%-Raster."), PROPORTION, ("Panes fill their openings; veranda steps merge into the plate edge.", "Scheiben füllen ihre Öffnungen; Verandastufen gehen in der Plattenkante auf."), ("Frames, board strokes, tufts, pipe posts, roof hatch curb, heat pump.", "Rahmen, Dielenstriche, Büschel, Rohrpfosten, Lukenkranz, Wärmepumpe.")),
    "500": (("The sign: a white cross of two bars on a black base band, black glass bands at the street end and on the garden front, black soffits, black pool, the pipe as one black stroke, one black cast shadow on the 20 % lawn.", "Das Zeichen: ein weißes Kreuz aus zwei Riegeln auf schwarzem Sockelband, schwarze Glasbänder am Straßenende und an der Gartenfront, schwarze Untersichten, schwarzes Becken, das Rohr als ein schwarzer Strich, ein schwarzer Schlagschatten auf dem 20-%-Rasen."), PROPORTION, ("Walls are solid plates with only the large openings; the lawn strip joins the black soil band in the elevations.", "Wände sind massive Scheiben mit nur den großen Öffnungen; der Rasenstreifen geht in den Ansichten im schwarzen Erdband auf."), ("Tiny windows, glints, ripples, railing glass, hatch.", "Winzige Fenster, Glanzlichter, Wellen, Brüstungsglas, Luke.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints and ripples 5 mm proud, 20 % plates on the north and east faces, black plates for soffits and cast shadows, the pipe a 50 % tone loft, the swing two black capsules and a black board on the swing bone.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter und Wellen 5 mm vorstehend, 20-%-Platten auf Nord- und Ostflächen, schwarze Platten für Untersichten und Schlagschatten, das Rohr ein 50-%-Loft, die Schaukel zwei schwarze Kapseln und ein schwarzes Brett am Schaukelknochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs and panes, fewer glints, ripples and strokes, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben und Gläser, weniger Glanzlichter, Wellen und Striche, Platten 8 mm vorstehend."), PROPORTION, ("Pipe posts are black capsules of true section.", "Rohrpfosten sind schwarze Kapseln in wahrem Querschnitt."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, pipe loft of 18 sections, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Rohr-Loft aus 18 Schnitten, Platten 15 mm vorstehend."), PROPORTION, ("One shadow plate per main mass.", "Eine Schattenplatte je Hauptmasse."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: solid white wall plates with black glass bands, black soffits, black pool and pipe, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: massive weiße Wandscheiben mit schwarzen Glasbändern, schwarze Untersichten, schwarzes Becken und Rohr, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    frame = "frame"
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    tiny = [(-11.5, -11.1), (-9.9, -9.5), (-8.3, -7.9), (-6.7, -6.3), (-5.1, -4.7), (-3.5, -3.1), (-1.9, -1.5), (-0.3, 0.1), (1.3, 1.7), (2.9, 3.3), (4.5, 4.9), (6.1, 6.5)]

    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-6, 22), (-3, -0.1), (-17.5, 17.5), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-6, 22), (-3, 0), (-17.5, 17.5), views="ef", d3=False)
    h.mat("lawn")
    h.prism("terrain-lawn", "site", L_ if sign else W_, "top", [(-6, -15), (22, -15), (22, 17.5), (-6, 17.5)], (-0.1, 0), [hole((1.65, 14.35), (10.25, 14.55))], role3="ground", views="p" if sign else "efp")
    h.mat("paving")
    h.box("terrain-sidewalk", "site", W_, (-6, 22), (-0.1, 0), (-16.5, -15), role3="ground", views="p" if sign else "efp")
    if not sign:
        h.box("terrain-path", "site", W_, (5.2, 6.6), (-0.1, 0.01), (-15, -10.05), role3="ground")
        h.box("entrance-step", "site", W_, (5.0, 6.8), (-0.1, 0.14), (-10.05, -9.7), role3="ground")
    h.box("entrance-podium", "site", W_, (5.0, 6.8), (-0.1, 0.28), (-9.7 if not sign else -10.05, -8.5), role3="ground")
    if fine:
        for i, z in enumerate((-13.8, -12.5, -11.3)):
            h.face(f"path-joint-{i + 1}", "site", K_, "T", 0.01, K([(5.25, z), (5.9, z + 0.02), (6.55, z)], 0.03).points, role3="ground")

    h.mat("lawn")
    if sign:
        h.face("cast-shadow", "site", K_, "T", 0.0, [(16, 2.5), (17.5, 1.0), (17.5, -7.0), (13.7, -7.0), (13.7, -15.0), (6.7, -15.0), (4, -12.5), (11, -12.5), (11, -5.5), (16, -5.5)], role3="ground")
    else:
        h.face("cast-shadow-bar", "site", K_, "T", 0.0, [(16, 2.5), (17.5, 1.0), (17.5, -7.0), (1.5, -7.0), (0, -5.5), (16, -5.5)], role3="ground", t=0.01)
        h.face("cast-shadow-upper", "site", K_, "T", 0.01, [(11, -5.5), (13.7, -5.5), (13.7, -15.0), (6.7, -15.0), (4.2, -12.5), (11, -12.5)], role3="ground", t=0.012)
        h.face("cast-shadow-garden", "site", K_, "T", 0.28, [(11, 9.5), (13.7, 6.8), (13.7, 2.5), (11, 2.5)], role3="ground", t=0.012)
    if rich:
        tufts = [(-4.6, -9.0, 0.2), (-2.9, 4.5, 0.16), (-1.1, -3.6, 0.22), (18.3, -4.2, 0.18), (19.3, 7.5, 0.22), (20.6, -11.4, 0.16), (17.3, 15.2, 0.2), (-3.4, 12.2, 0.18)]
        for i, (x, z, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("stone")
    h.prism("pool-coping", "site", W_, "top", [(1.65, 10.25), (14.35, 10.25), (14.35, 14.55), (1.65, 14.55)], (-0.1, 0.04), [hole((2, 14), (10.6, 14.2))], role3="ground")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (2, 14), (-1.5, -0.08), (10.6, 14.2), role="glazing", role3="ground")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    ripples = [(3.0, 11.3, 7, 0.09), (7.6, 12.3, 9, 0.11), (4.4, 13.4, 6, 0.08)]
    for i, (x, z, n, w) in enumerate(ripples[: 3 if fine else 2 if mid else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.08, zig(x, z, n, w if fine else 0.14 if mid else 0.2), role3="ground")
    h.mat("larch")
    h.box("pool-technology-box", "site", W_, (14.8, 15.6), (0, 0.6), (10.8, 11.6))

    h.mat("larch")
    h.prism("veranda", "site", W_, "top", [(0, 2.5), (16, 2.5), (16, 5.7), (11, 5.7), (11, 9.8), (4, 9.8), (4, 5.7), (0, 5.7)], (0, 0.28))
    if not sign:
        h.box("veranda-step-east", "site", W_, (0, 4), (0, 0.14), (5.7, 6.05))
        h.box("veranda-step-west", "site", W_, (11, 16), (0, 0.14), (5.7, 6.05))
        h.box("veranda-step-pool", "site", W_, (4, 11), (0, 0.14), (9.8, 10.25))
    if rich:
        strokes = [((0.3, 3.1), (3.8, 3.12), 0.045), ((11.4, 3.6), (15.7, 3.58), 0.04), ((0.9, 4.3), (3.9, 4.32), 0.04), ((12.2, 4.9), (15.8, 4.88), 0.045), ((0.2, 5.3), (2.9, 5.31), 0.035), ((11.2, 2.9), (14.1, 2.92), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "site", K_, "T", 0.28, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)

    h.mat("render")
    bar = [(0, -0.05), (16, -0.05), (16, 3.75), (11, 3.75), (11, 3.0), (4, 3.0), (4, 3.75), (0, 3.75)]
    h.prism("bar-wall-street", "house", W_, "side", bar, (-5.5, -5.1), [] if sign else [hole((1.2, 2.8), (1.9, 2.6)), hole((11.8, 15.0), (1.9, 2.6))], region="wall-south")
    garden = [hole((0.9, 3.5), (0.3, 2.7)), hole((5.0, 10.0), (0.3, 2.7)), hole((11.6, 15.2), (0.3, 2.7))]
    h.prism("bar-wall-garden", "house", W_, "side", bar, (2.1, 2.5), garden, region="wall-north")
    h.prism("bar-wall-east", "house", W_, "front", [(-5.1, -0.05), (2.1, -0.05), (2.1, 3.75), (-5.1, 3.75)], (0, 0.4), [] if sign else [hole((-0.9, 1.3), (1.2, 2.6))], region="wall-east")
    h.prism("bar-wall-west", "house", W_, "front", [(-5.1, -0.05), (2.1, -0.05), (2.1, 3.75), (-5.1, 3.75)], (15.6, 16), [hole((-3.5, 0.5), (0.3, 2.7))], region="wall-west")
    h.prism("entrance-wall-street", "house", W_, "side", [(4, -0.05), (11, -0.05), (11, 3.0), (4, 3.0)], (-8.5, -8.1), [hole((5.4, 6.4), (0.3, 2.4))] + ([] if sign else [hole((8.4, 9.6), (1.9, 2.6))]), region="wall-south")
    h.box("entrance-wall-east", "house", W_, (4, 4.4), (-0.05, 3.0), (-8.1, -5.5), region="wall-east")
    h.box("entrance-wall-west", "house", W_, (10.6, 11), (-0.05, 3.0), (-8.1, -5.5), region="wall-west")
    long = [(-12.5, 3.0), (9.5, 3.0), (9.5, 6.85), (-12.5, 6.85)]
    h.prism("upper-wall-east", "house", W_, "front", long, (4, 4.4), [] if sign else [hole(z, (4.7, 5.1)) for z in tiny], region="wall-east")
    h.prism("upper-wall-west", "house", W_, "front", long, (10.6, 11), [] if sign else [hole(z, (4.7, 5.1)) for z in tiny], region="wall-west")
    h.prism("upper-wall-street", "house", W_, "side", [(4.4, 3.0), (10.6, 3.0), (10.6, 6.85), (4.4, 6.85)], (-12.5, -12.1), [hole((4.6, 7.3), (3.4, 5.9)), hole((7.7, 10.4), (3.4, 5.9))], region="wall-south")
    h.box("upper-beam-garden", "house", W_, (4.4, 10.6), (6.1, 6.85), (9.1, 9.5), region="wall-north")
    h.mat("concrete")
    h.box("upper-floor", "house", W_, (4.4, 10.6), (3.0, 3.4), (-12.1, 9.5))
    h.mat("mineral-wool")
    h.box("soffit-garden", "house", W_, (4, 11), (2.85, 3.0), (2.5, 9.5))
    h.box("soffit-street", "house", W_, (4, 11), (2.85, 3.0), (-12.5, -8.5))
    h.face("soffit-shadow-garden", "house", K_, "U", 2.85, [(4, 2.5), (11, 2.5), (11, 9.5), (4, 9.5)])
    h.face("soffit-shadow-street", "house", K_, "U", 2.85, [(4, -12.5), (11, -12.5), (11, -8.5), (4, -8.5)])
    h.mat("render")
    if not sign:
        h.face("cantilever-shadow-on-entrance", "house", K_, "S", -8.5, [(4.0, 3.0), (11.0, 3.0), (11.0, 2.45), (5.0, 2.45), (4.0, 2.95)])
    h.face("shade-n-bar", "house", L_, "N", 2.5, bar, garden)
    h.face("shade-n-beam", "house", L_, "N", 9.5, [(4, 6.1), (11, 6.1), (11, 6.85), (4, 6.85)])
    h.face("shade-e-bar", "house", L_, "E", 16, [(-5.5, -0.05), (2.5, -0.05), (2.5, 3.75), (-5.5, 3.75)], [hole((-3.5, 0.5), (0.3, 2.7))], d2=False)
    h.face("shade-e-upper", "house", L_, "E", 11, long, [] if sign else [hole(z, (4.7, 5.1)) for z in tiny], d2=False)
    if not sign:
        h.face("shade-e-entrance", "house", L_, "E", 11, [(-8.5, -0.05), (-5.5, -0.05), (-5.5, 2.85), (-8.5, 2.85)], d2=False)

    h.mat("roofing")
    h.box("roof-upper", "house", W_, (4.4, 10.6), (6.1, 6.55), (-12.1, 9.1), region="roof")
    h.box("roof-ground-east", "house", W_, (0.4, 4.0), (3.0, 3.45), (-5.1, 2.1), region="roof")
    h.box("roof-ground-west", "house", W_, (11, 15.6), (3.0, 3.45), (-5.1, 2.1), region="roof")
    if not sign:
        h.face("parapet-shadow-upper", "house", K_, "T", 6.55, [(4.4, 9.1), (10.6, 9.1), (10.3, 8.8), (4.7, 8.8), (4.7, -11.8), (4.4, -12.1)])
        h.face("upper-shadow-on-roof", "house", K_, "T", 3.45, [(11, 2.1), (12.4, 2.1), (12.4, -4.6), (11.9, -5.1), (11, -5.1)])
        h.face("parapet-shadow-east", "house", K_, "T", 3.45, [(0.4, 2.1), (4.0, 2.1), (4.0, 1.8), (0.7, 1.8), (0.7, -4.8), (0.4, -5.1)])
    if rich:
        h.mat("concrete")
        h.box("hatch-curb", "house", W_, (4.4, 5.55), (6.55, 6.85), (-3.15, 0.91))
    if not sign:
        h.mat("safety-glass")
        h.box("hatch-lid", "house", K_, (4.3, 5.6), (6.85 if rich else 6.55, 6.9), (-3.2, 0.96), role="glazing")
    if rich:
        h.glint("hatch-glint", "house", "T", 6.9, 4.5, (-3.2, 0.96), 0.25, 0.5)

    h.mat("glass")
    h.pane("office-glazing", "house", "N", (0.9, 3.5), (0.3, 2.7), (2.36, 2.4), gap, frame)
    h.pane("dining-fixed", "house", "N", (5.0, 7.5), (0.3, 2.7), (2.38, 2.42), gap, frame)
    h.pane("dining-panel", "sliding-door", "N", (7.44, 10.0), (0.3, 2.7), (2.31, 2.35), gap, frame)
    h.pane("living-glazing", "house", "N", (11.6, 15.2), (0.3, 2.7), (2.36, 2.4), gap, frame)
    h.pane("living-west", "house", "E", (-3.5, 0.5), (0.3, 2.7), (15.86, 15.9), gap, frame)
    h.pane("bedroom-2", "house", "S", (4.6, 7.3), (3.4, 5.9), (-12.4, -12.36), gap, frame)
    h.pane("bedroom-3", "house", "S", (7.7, 10.4), (3.4, 5.9), (-12.4, -12.36), gap, frame)
    h.pane("loggia-glass-east", "house", "N", (4.4, 6.48), (3.4, 6.1), (7.95, 8.0))
    h.pane("loggia-door", "loggia-door", "N", (6.42, 8.58), (3.4, 6.1), (7.89, 7.94))
    h.pane("loggia-glass-west", "house", "N", (8.52, 10.6), (3.4, 6.1), (7.95, 8.0))
    if sign:
        for i, z in enumerate(tiny[::3]):
            h.face(f"tiny-e-{i + 1:02d}", "house", K_, "W", 4.0, hole((z[0] - 0.2, z[1] + 0.2), (4.55, 5.25)))
            h.face(f"tiny-w-{i + 1:02d}", "house", K_, "E", 11.0, hole((z[0] - 0.2, z[1] + 0.2), (4.55, 5.25)))
    if not sign:
        h.pane("bath-window", "house", "S", (1.2, 2.8), (1.9, 2.6), (-5.4, -5.36), small, frame)
        h.pane("living-clerestory", "house", "S", (11.8, 15.0), (1.9, 2.6), (-5.4, -5.36), small, frame)
        h.pane("office-window", "house", "W", (-0.9, 1.3), (1.2, 2.6), (0.1, 0.14), small, frame)
        h.pane("technical-window", "house", "S", (8.4, 9.6), (1.9, 2.6), (-8.4, -8.36), small, frame)
        for i, z in enumerate(tiny):
            h.pane(f"tiny-e-{i + 1:02d}", "house", "W", z, (4.7, 5.1), (4.1, 4.14), small, frame)
            h.pane(f"tiny-w-{i + 1:02d}", "house", "E", z, (4.7, 5.1), (10.86, 10.9), small, frame)
    h.mat("frame")
    h.box("front-door", "house", W_, (5.4, 6.4), (0.3, 2.4), (-8.41, -8.35), role="detail")
    if fine:
        h.face("front-door-handle", "house", K_, "S", -8.41, K([(6.22, 1.15), (6.24, 1.3), (6.22, 1.45)], 0.035).points)
    if not sign:
        h.glint("bedroom-2-glint-1", "house", "S", -12.41 if rich else -12.4, 5.0, (3.4 + gap, 5.9 - gap), 0.22, 0.8)
        h.glint("living-west-glint-1", "house", "E", 15.91 if rich else 15.9, -2.9, (0.3 + gap, 2.7 - gap), 0.24, 0.75)
    if rich:
        h.glint("bedroom-3-glint-1", "house", "S", -12.41, 8.1, (3.4 + gap, 5.9 - gap), 0.22, 0.8)
        h.glint("loggia-glint-1", "house", "N", 8.0, 9.0, (3.4, 6.1), 0.24, 0.85)
        h.glint("living-glint-1", "house", "N", 2.41, 12.2, (0.3 + gap, 2.7 - gap), 0.24, 0.75)
        h.glint("office-glint-1", "house", "N", 2.41, 1.3, (0.3 + gap, 2.7 - gap), 0.22, 0.75)
    if fine:
        h.glint("bedroom-2-glint-2", "house", "S", -12.41, 5.4, (3.4 + gap, 5.9 - gap), 0.08, 0.8)
        h.glint("bedroom-3-glint-2", "house", "S", -12.41, 8.5, (3.4 + gap, 5.9 - gap), 0.08, 0.8)
        h.glint("living-west-glint-2", "house", "E", 15.91, -2.5, (0.3 + gap, 2.7 - gap), 0.08, 0.75)
        h.glint("loggia-glint-2", "house", "N", 8.0, 5.0, (3.4, 6.1), 0.2, 0.85)
        h.glint("dining-glint-1", "house", "N", 2.43, 5.6, (0.3 + gap, 2.7 - gap), 0.22, 0.75)

    if not sign:
        h.mat("safety-glass")
        h.box("loggia-railing", "house", L_, (4.4, 10.6), (3.4, 4.4), (9.4, 9.42), role="glazing", flags=("sheet",))
        h.box("balcony-glass-east", "house", L_, (4.19, 4.21), (6.85, 7.51), (3.7, 9.1), role="glazing", flags=("sheet",))
        h.box("balcony-glass-west", "house", L_, (10.79, 10.81), (6.85, 7.51), (3.7, 9.1), role="glazing", flags=("sheet",))
        h.box("balcony-glass-tip", "house", L_, (4.4, 10.6), (6.85, 7.51), (9.29, 9.31), role="glazing", flags=("sheet",))
        h.box("terrace-glass-east", "house", L_, (4.19, 4.21), (6.85, 7.65), (-5.5, 2.7), role="glazing", flags=("sheet",))
        h.box("terrace-glass-west", "house", L_, (10.79, 10.81), (6.85, 7.65), (-5.5, 2.7), role="glazing", flags=("sheet",))
        h.box("terrace-glass-end", "house", L_, (4.4, 10.6), (6.55, 7.65), (-5.51, -5.49), role="glazing", flags=("sheet",))
        h.mat("unit")
    if rich:
        h.box("heat-pump", "house", K_, (3.1, 3.55), (0.1, 1.0), (-7.5, -6.4))

    h.mat("steel-pure-orange")
    r, top = 0.0698, 7.5802
    if rich:
        h.pipe("orange-pipe", "house", D_, [(4.2, 6.8, 2.8), (4.2, 6.85, 2.8), (4.2, 7.08, 2.84), (4.2, 7.28, 2.94), (4.2, 7.44, 3.1), (4.2, 7.54, 3.3), (4.2, top, 3.53), (4.2, top, 8.4), (4.24, top, 8.68), (4.37, top, 8.93), (4.57, top, 9.13), (4.82, top, 9.26), (5.1, top, 9.3), (9.9, top, 9.3), (10.18, top, 9.26), (10.43, top, 9.13), (10.63, top, 8.93), (10.76, top, 8.68), (10.8, top, 8.4), (10.8, top, 3.53), (10.8, 7.54, 3.3), (10.8, 7.44, 3.1), (10.8, 7.28, 2.94), (10.8, 7.08, 2.84), (10.8, 6.85, 2.8), (10.8, 6.8, 2.8)], r)
        posts = [(4.2, 3.53), (4.2, 5.1), (4.2, 6.7), (4.2, 8.4), (10.8, 3.53), (10.8, 5.1), (10.8, 6.7), (10.8, 8.4), (5.1, 9.3), (7.5, 9.3), (9.9, 9.3)]
        for i, (x, z) in enumerate(posts):
            h.pipe(f"pipe-post-{i + 1:02d}", "house", D_ if fine else K_, [(x, 6.87, z), (x, 7.55, z)], 0.03, role="detail")
    else:
        h.pipe("orange-pipe", "house", K_ if sign else D_, [(4.2, 6.8, 2.8), (4.2, 6.85, 2.8), (4.2, 7.2151, 2.8978), (4.2, 7.4823, 3.1651), (4.2, top, 3.5302), (4.2, top, 8.4), (4.3206, top, 8.85), (4.65, top, 9.1794), (5.1, top, 9.3), (9.9, top, 9.3), (10.35, top, 9.1794), (10.6794, top, 8.85), (10.8, top, 8.4), (10.8, top, 3.5302), (10.8, 7.4823, 3.1651), (10.8, 7.2151, 2.8978), (10.8, 6.85, 2.8), (10.8, 6.8, 2.8)], r)

    h.mat("rope")
    reach = 2.33 if not sign else 2.3
    h.member("swing-rope-near", "swing-seat", K_, (0, 0, -0.21), (reach, 0, -0.21), 0.016)
    h.member("swing-rope-far", "swing-seat", K_, (0, 0, 0.21), (reach, 0, 0.21), 0.016)
    h.mat("larch")
    h.member("swing-seat-board", "swing-seat", K_, (reach, -0.09, 0), (reach, 0.09, 0), (0.04 if not sign else 0.1, 0.5))

    if far:
        h.cut("f", "entrance-step")


draw, model = sheet(build, SLUG)
