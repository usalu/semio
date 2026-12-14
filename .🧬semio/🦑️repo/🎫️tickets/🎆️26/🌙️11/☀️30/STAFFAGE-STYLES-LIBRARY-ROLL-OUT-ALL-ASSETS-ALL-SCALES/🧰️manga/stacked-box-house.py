"""📦️ Stacked box house in manga ink: three white boxes turned against each other on a slope, the ground box flying 3 m over the valley, the middle box turned by 15° and the top box by 30°, spot-black soffits under every overhang, black glass with glints, rows of tiny black windows, the violet pipe as the only 50 % tone, black pool water with white ripples, white lawn over black soil."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "stacked-box-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the stacked box house: every wall, pane, shadow plane, glint, ripple, pipe section and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Stapelbox-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle, jeder Rohrschnitt und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan with the boxes turned by 15° and 30°, levels, openings, the cantilever of 3 m over the valley and the overhangs of the upper boxes, slope, terrace, pool, veranda and the pipe of 168 mm as measured on the realistic house of the same scale.", "Grundriss mit den um 15° und 30° gedrehten Boxen, Höhen, Öffnungen, die Auskragung von 3 m über dem Tal und die Überstände der oberen Boxen, Hang, Terrasse, Becken, Veranda und das Rohr von 168 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("Three white boxes with a firm contour, each turned against the one below: black panes in white frames with diagonal glints on the straight walls, black pane plates on the turned walls, a row of five tiny black windows on each long wall of the middle box, spot-black soffits under the valley cantilever and under every overhang, a loggia of black glass behind a 20 % glass railing, balcony glass in 20 %, the violet pipe with rail, post and bent column and the two thin rails as the only 50 % tone, black pool water with white zigzag ripples, white veranda with tapered board strokes, white lawn with tufts over black soil.", "Drei weiße Boxen mit fester Kontur, jede gegen die untere gedreht: schwarze Scheiben in weißen Rahmen mit diagonalem Glanz an den geraden Wänden, schwarze Scheibenplatten an den gedrehten Wänden, eine Reihe von fünf winzigen schwarzen Fenstern an jeder Längswand der mittleren Box, flächenschwarze Untersichten unter der Talauskragung und unter jedem Überstand, eine Loggia aus schwarzem Glas hinter einem Glasgeländer in 20 %, Balkonglas in 20 %, das violette Rohr mit Handlauf, Pfosten und gebogener Stütze und die zwei dünnen Handläufe als einziger 50-%-Raster, schwarzes Beckenwasser mit weißen Zickzackwellen, weiße Veranda mit an- und abschwellenden Dielenstrichen, weißer Rasen mit Büscheln über schwarzem Erdreich."), PROPORTION, ("Each turned box is one white prism on its typed corners with the panes as black plates in front; the straight walls are white slabs with their openings.", "Jede gedrehte Box ist ein weißes Prisma auf ihren getippten Ecken mit den Gläsern als schwarze Platten davor; die geraden Wände sind weiße Scheiben mit ihren Öffnungen."), ("Interior walls and stairs, wall and roof layers, foundations, rounded corners of the balcony glass, window frames on the turned walls.", "Innenwände und Innentreppen, Wand- und Dachschichten, Fundamente, gerundete Ecken des Balkonglases, Fensterrahmen an den gedrehten Wänden.")),
    "100": (("The same house bolder: all windows kept, frames only on the large straight panes, one glint per glass front, the large fronts and the turned end walls as one or two panes, one ripple; lawn pieces and soil prisms drawn as one outline each.", "Dasselbe Haus kräftiger: alle Fenster bleiben, Rahmen nur an den großen geraden Scheiben, ein Glanz je Glasfront, die großen Fronten und die gedrehten Stirnwände als eine oder zwei Scheiben, eine Welle; Rasenstücke und Erdprismen je als ein Umriss gezeichnet."), PROPORTION, ("Tiny windows are black squares.", "Winzige Fenster sind schwarze Quadrate."), ("Interior, small glints, board strokes, veranda step, tufts.", "Innenausbau, kleine Glanzlichter, Dielenstriche, Verandastufe, Büschel.")),
    "200": (("The massing: three turned white boxes with black panes, the tiny windows as black squares, black soffits, grey railings, the violet pipe and rails in 50 % tone, black pool; the retaining walls at the sides give way to the cut of the soil.", "Die Baumasse: drei gedrehte weiße Boxen mit schwarzen Scheiben, die winzigen Fenster als schwarze Quadrate, schwarze Untersichten, graue Geländer, das violette Rohr und die Handläufe im 50-%-Raster, schwarzes Becken; die seitlichen Stützmauern weichen dem Anschnitt des Erdreichs."), PROPORTION, ("Panes fill their openings; the large fronts are one or two panes.", "Scheiben füllen ihre Öffnungen; die großen Fronten sind eine oder zwei Scheiben."), ("Frames, all glints but one, ripples, board strokes, veranda step, tufts, side retaining walls, heat pump, the far balcony glass.", "Rahmen, alle Glanzlichter bis auf eines, Wellen, Dielenstriche, Verandastufe, Büschel, seitliche Stützmauern, Wärmepumpe, das hintere Balkonglas.")),
    "500": (("The sign: three white boxes turned against each other on a black base band, black soffits, the large panes as black marks, two enlarged tiny windows on each long wall of the middle box (they carry the house, so they stay above the detail ceiling), the pipe as a black stroke, black pool, lawn in 20 % screentone.", "Das Zeichen: drei gegeneinander gedrehte weiße Boxen auf schwarzem Sockelband, schwarze Untersichten, die großen Scheiben als schwarze Marken, zwei vergrößerte winzige Fenster an jeder Längswand der mittleren Box (sie tragen das Haus und bleiben deshalb über der Detailgrenze), das Rohr als schwarzer Strich, schwarzes Becken, Rasen im 20-%-Raster."), PROPORTION, ("Walls carry the large openings and two of the five tiny windows, enlarged to 0.8 m.", "Wände tragen die großen Öffnungen und zwei der fünf winzigen Fenster, auf 0,8 m vergrößert."), ("Three of the five tiny windows, glints, ripples, thin rails, all railing glass, tone shadows, side retaining walls, heat pump.", "Drei der fünf winzigen Fenster, Glanzlichter, Wellen, dünne Handläufe, alles Geländerglas, Rasterschatten, seitliche Stützmauern, Wärmepumpe.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one white prism per turned box, extruded white slabs for the straight walls, black panes proud of the walls, white glints and ripples 5 mm proud, 20 % plates on the north and east faces, black plates for the soffits, the violet pipe, post, column and rails as 50 % tone lofts, the sliding pane on its bone.", "Die Zeichnung 1:50 als Körper: je gedrehter Box ein weißes Prisma, extrudierte weiße Scheiben für die geraden Wände, schwarze Scheiben vor den Wänden, weiße Glanzlichter und Wellen 5 mm vorstehend, 20-%-Platten auf Nord- und Ostflächen, schwarze Platten für die Untersichten, das violette Rohr, Pfosten, Stütze und Handläufe als 50-%-Lofts, die Schiebescheibe an ihrem Knochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same prisms, slabs, panes and lofts, fewer glints and strokes, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Prismen, Scheiben, Gläser und Lofts, weniger Glanzlichter und Striche, Platten 8 mm vorstehend."), PROPORTION, ("Tiny windows are black plates.", "Winzige Fenster sind schwarze Platten."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: box prisms with the tiny windows, pipe lofts of fewer sections, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Boxprismen mit den winzigen Fenstern, Rohr-Lofts aus weniger Schnitten, Platten 15 mm vorstehend."), PROPORTION, ("The large fronts are single panes.", "Die großen Fronten sind einzelne Scheiben."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: three white prisms with the large black panes, black soffits, the black pipe, black water, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: drei weiße Prismen mit den großen schwarzen Scheiben, schwarze Untersichten, das schwarze Rohr, schwarzes Wasser, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    out = h.proud + 0.03
    frame = "aluminium"
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    lawn = L_ if sign else W_
    coarse = far or sign
    west, east = (-10 if coarse else -10.25), (10 if coarse else 10.25)
    M = lambda s, t: (round(-3.424 + 0.9659 * s - 0.2588 * t, 3), round(-3.175 + 0.2588 * s + 0.9659 * t, 3))
    T = lambda s, t: (round(-6.227 + 0.866 * s - 0.5 * t, 3), round(-5.848 + 0.5 * s + 0.866 * t, 3))
    quad = lambda at, s, t: [at(s[0], t[0]), at(s[1], t[0]), at(s[1], t[1]), at(s[0], t[1])]

    def turned(id, ink, ring, y, role, e=None, f=None, flags=()):
        h.prism(id, "house", ink, "top", ring, y, role=role, views="", flags=flags)
        for view, lift in (("e", e), ("f", f)):
            if lift is not None:
                h.prism(id, "house", ink, "top", ring, y, role=role, views=view, d3=False, bias=lift)

    slope = [(-20, -3.75), (14, 1.35), (14, 1.5), (-20, -3.6)]
    h.mat("soil")
    h.prism("terrain-west", "site", K_, "front", [(-20, -6), (14, -6), (14, 1.35), (-20, -3.75)], (-15, west), role3="ground")
    h.prism("terrain-east", "site", K_, "front", [(-20, -6), (4, -6), (4, -0.15), (-20, -3.75)], (east, 17), role3="ground")
    for side, x in () if coarse else (("west", (-10.25, -10)), ("east", (10, 10.25))):
        h.prism(f"terrain-below-wall-{side}", "site", K_, "front", ([(-20, -6), (4, -6), (4, -0.15)] if side == "east" else [(-20, -6), (14, -6), (14, 1.35)]) + [(-0.75, -0.86), (-0.75, -3.45), (-16.333, -3.45), (-16.333, -3.2), (-20, -3.75)], x, role3="ground")
    h.prism("terrain-front", "site", K_, "front", [(-20, -6), (-1, -6), (-1, -3.15), (-16.333, -3.15), (-20, -3.75)], (-10, 10), role3="ground")
    if not coarse:
        h.box("terrain-under-house", "site", K_, (-10, 10), (-6, -3.15), (-1, -0.75), role3="ground", views="")
    h.box("terrain-under-cellar", "site", K_, (-7, 7), (-6, -3.15), (-0.75, 4), role3="ground", views="")
    h.prism("terrain-side-west", "site", K_, "front", [(-0.75, -6), (4, -6), (4, -0.15), (-0.75, -0.86)], (-10, -7), role3="ground")
    h.prism("terrain-side-east", "site", K_, "front", [(-0.75, -6), (4, -6), (4, -0.15), (-0.75, -0.86)], (7, 10), role3="ground")
    h.prism("terrain-back", "site", K_, "front", [(4, -6), (14, -6), (14, 1.35), (4, -0.15)], (-10, 7), role3="ground")
    h.prism("terrain-back-east", "site", K_, "front", [(4, -6), (14, -6), (14, 1.35), (5.5, 0.075), (5.5, -0.1), (4, -0.1)], (7, 17), role3="ground")
    h.mat("lawn")
    h.prism("terrain-west-lawn", "site", lawn, "front", slope, (-15, west), role3="ground", bias=0.1)
    h.prism("terrain-east-lawn", "site", lawn, "front", [(-20, -3.75), (4, -0.15), (4, 0), (-20, -3.6)], (east, 17), role3="ground", bias=0.1)
    h.prism("terrain-east-lawn-up", "site", lawn, "front", [(5.5, 0.075), (14, 1.35), (14, 1.5), (5.5, 0.225)], (7, 17), role3="ground", bias=2.0)
    h.prism("terrain-front-lawn", "site", lawn, "front", [(-20, -3.75), (-16.333, -3.15), (-16.333, -3.05), (-20, -3.6)], (-10, 10), role3="ground", bias=0.1)
    h.prism("terrain-side-west-lawn", "site", lawn, "front", [(-0.75, -0.86), (4, -0.15), (4, 0), (-0.75, -0.713)], (-10, -7), role3="ground", bias=0.1)
    h.prism("terrain-side-east-lawn", "site", lawn, "front", [(-0.75, -0.86), (4, -0.15), (4, 0), (-0.75, -0.713)], (7, east), role3="ground", bias=0.1)
    if not coarse:
        h.prism("terrain-strip-west-lawn-up", "site", lawn, "front", [(-0.75, -0.86), (14, 1.35), (14, 1.5), (-0.75, -0.713)], (-10.25, -10), role3="ground", bias=21.0)
    for side, x in () if coarse else (("west", (-10.25, -10)), ("east", (10, 10.25))):
        h.prism(f"terrain-strip-{side}-lawn", "site", lawn, "front", [(-20, -3.75), (-16.333, -3.2), (-16.333, -3.05), (-20, -3.6)], x, role3="ground", bias=5.5)
    h.prism("terrain-back-lawn", "site", lawn, "front", [(4, -0.15), (14, 1.35), (14, 1.5), (4, 0)], (-10, 7), role3="ground", bias=0.1)
    h.prism("terrace-lawn", "site", lawn, "top", [(-10, -16.333), (10, -16.333), (10, -1), (7.6, -1), (7.6, -12.7), (-7.6, -12.7), (-7.6, -1), (-10, -1)], (-3.15, -3.05), role3="ground")
    h.mat("paving")
    h.prism("terrace-paving", "site", W_, "top", hole((-7.6, 7.6), (-12.7, -1)), (-3.15, -3.05), [hole((-6.75, 3.75), (-11.75, -7.25))], role3="ground")
    h.box("entrance-path", "site", W_, (-7, 17), (-0.1, 0), (4, 5.5), role3="ground", bias=1.5)
    if fine:
        tufts = [(-12.5, -12.0), (13.2, -8.0), (-13.4, 2.0), (15.1, -1.5), (-11.6, 9.5), (12.4, 10.2), (-2.5, 9.5), (3.8, 12.2)]
        for i, (x, z) in enumerate(tufts[:: 1 if fine else 9]):
            level = round(-3.6 + 0.15 * (z + 20), 3)
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, level, z), (x - 0.07, level + 0.2, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, level, z), (x + 0.16, level + 0.16, z - 0.05), 0.035)

    h.mat("concrete")
    for side, x in (("west", (-10.25, -10)), ("east", (10, 10.25))):
        h.prism(f"retaining-wall-{side}", "site", W_, "front", [(-16.333, -3.45), (-0.75, -3.45), (-0.75, -0.713), (-16.333, -3.05)], x, bias=4.0)
    h.box("retaining-wall-back-west", "site", W_, (-10, -7), (-3.15, -0.713), (-1, -0.75))
    h.box("retaining-wall-back-east", "site", W_, (7, 10), (-3.15, -0.713), (-1, -0.75))
    h.prism("pool-shell", "site", W_, "top", hole((-6.75, 3.75), (-11.75, -7.25)), (-4.6, -3.05), [hole((-6.5, 3.5), (-11.5, -7.5))])
    h.box("pool-floor", "site", W_, (-6.75, 3.75), (-4.85, -4.6), (-11.75, -7.25), views="")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (-6.5, 3.5), (-4.6, -3.2), (-11.5, -7.5), role="glazing")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    ripples = [(-5.4, -9.9, 7, 0.09), (-1.2, -8.6, 5, 0.08), (-3.8, -10.8, 4, 0.08)]
    for i, (x, z, n, w) in enumerate(ripples[: 3 if fine else 1 if mid else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -3.2, zig(x, z, n, w if fine else 0.14 if mid else 0.22))
    h.mat("larch")
    h.prism("veranda-deck", "site", W_, "top", [(-7, -1), (-7, -7), (7, -3.25), (7, -1)], (-3.05, -2.75))
    if fine:
        h.prism("veranda-step", "site", W_, "top", [(-6.439, -7.16), (6.595, -3.669), (6.517, -3.379), (-6.517, -6.871)], (-3.05, -2.9))
        strokes = [((-5.5, -2.2), (-1.5, -2.18), 0.045), ((0.5, -1.8), (5.5, -1.78), 0.04), ((-3.0, -4.2), (1.0, -4.18), 0.04)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "site", K_, "T", -2.75, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
    if rich:
        h.mat("steel-grey")
        h.box("heat-pump", "site", K_, (9.0, 10.2), (0.0, 1.0), (4.9, 5.4))

    h.mat("concrete")
    north = [] if sign else [hole((2.8, 3.9), (0.15, 2.35)), hole((-5.5, -2.5), (1.15, 2.35))] + ([hole((5.2, 6.2), (1.55, 2.35))] if rich else [])
    h.prism("cellar-wall-south", "house", W_, "side", hole((-7, 7), (-3.15, -0.45)), (-1, -0.6), [hole((-6, 2), (-2.75, -0.5))])
    h.box("cellar", "house", W_, (-7, 7), (-3.15, -0.45), (-0.6, 4), views="")
    h.prism("ground-wall-south", "house", W_, "side", hole((-7, 7), (-0.45, 3.25)), (-4, -3.6), [hole((-6.5, 6.5), (0.15, 2.65))])
    h.prism("ground-wall-north", "house", W_, "side", hole((-7, 7), (-0.45, 3.25)), (3.6, 4), north)
    h.prism("ground-wall-east", "house", W_, "front", hole((-3.6, 3.6), (-0.45, 3.25)), (6.6, 7))
    h.prism("ground-wall-west", "house", W_, "front", hole((-3.6, 3.6), (-0.45, 3.25)), (-7, -6.6))
    h.box("ground-floor", "house", W_, (-6.6, 6.6), (-0.45, 0.15), (-3.6, 3.6))
    h.mat("pavers")
    h.box("ground-roof-terrace", "house", W_, (-6.6, 6.6), (2.85, 3.25), (-3.6, 3.6))
    h.mat("concrete")
    h.face("ground-soffit-shadow", "house", K_, "U", -0.45, hole((-7, 7), (-4, -1)))
    if rich:
        h.face("shade-ground-east", "house", L_, "E", 7, hole((-4, 4), (-0.45, 3.25)), d2=False)
    if rich:
        h.face("shade-ground-north", "house", L_, "N", 4, hole((-7, 7), (-0.45, 3.25)), north)

    h.mat("triple-glazing")
    for i, x in enumerate([(-6.0, 2.0)] if sign else [(-6.0, -3.33), (-0.67, 2.0)]):
        h.pane(f"cellar-pane-{i + 1}", "house", "S", x, (-2.75, -0.5), (-0.91, -0.83), gap, frame)
    if not sign:
        h.pane("cellar-pane-slider", "slider", "S", (-3.33, -0.67), (-2.75, -0.5), (-0.83, -0.75), gap, frame)
    fronts = [(-6.5, 6.5)] if coarse else [(-6.5, 0.0), (0.0, 6.5)] if mid else [(-6.5, -3.25), (-3.25, 0.0), (0.0, 3.25), (3.25, 6.5)]
    for i, x in enumerate(fronts):
        h.pane(f"ground-front-pane-{i + 1}", "house", "S", x, (0.15, 2.65), (-3.91, -3.83), gap, frame)
    if not sign:
        if rich:
            h.pane("ground-north-pane-1", "house", "N", (5.2, 6.2), (1.55, 2.35), (3.83, 3.91), small, frame)
            h.pane("ground-north-pane-2", "house", "N", (2.8, 3.9), (0.15, 2.35), (3.83, 3.91), small, frame)
        h.pane("ground-north-pane-3", "house", "N", (-5.5, -2.5), (1.15, 2.35), (3.83, 3.91), small, frame)
        h.glint("ground-front-glint-1", "house", "S", -3.91 - proud, -5.2, (0.15 + gap, 2.65 - gap), 0.26, 0.8)
    if rich:
        h.glint("cellar-glint-1", "house", "S", -0.91 - proud, -5.3, (-2.75 + gap, -0.5 - gap), 0.24, 0.75)
    if fine:
        h.glint("ground-front-glint-2", "house", "S", -3.91 - proud, 1.0, (0.15 + gap, 2.65 - gap), 0.24, 0.8)
        h.glint("cellar-glint-2", "house", "S", -0.91 - proud, 0.1, (-2.75 + gap, -0.5 - gap), 0.2, 0.75)
        h.glint("ground-front-glint-3", "house", "S", -3.92, 1.5, (0.15 + gap, 2.65 - gap), 0.08, 0.8)

    h.mat("concrete")
    overhang = [(7, -0.382), M(16.5, 0), M(16.5, 6.5), (7, 6.348), (-1.761, 4.0), (7, 4.0)]
    h.prism("middle-soffit", "house", W_, "top", overhang, (2.65, 3.25))
    h.prism("middle-box", "house", W_, "top", quad(M, (0, 14.75), (0, 6.5)), (3.25, 5.95))
    h.prism("middle-roof", "house", W_, "top", quad(M, (0, 16.5), (0, 6.5)), (5.95, 6.35))
    h.prism("middle-loggia-cheek-south", "house", W_, "top", quad(M, (14.75, 16.5), (0, 0.4)), (3.25, 5.95))
    h.prism("middle-loggia-cheek-north", "house", W_, "top", quad(M, (14.75, 16.5), (6.1, 6.5)), (3.25, 5.95))
    h.face("middle-soffit-shadow", "house", K_, "U", 2.65, overhang)
    h.face("middle-loggia-shade", "house", K_, "U", 5.95, quad(M, (14.8, 16.5), (0.4, 6.1)))
    if not sign:
        turned("shade-middle-north", L_, quad(M, (0, 16.5), (6.5, 6.5 + h.proud)), (3.25, 6.35), "texture")
    h.mat("triple-glazing")
    for i, t in enumerate([(0.4, 6.1)] if not fine else [(0.4, 2.3), (2.3, 4.2), (4.2, 6.1)]):
        turned(f"middle-loggia-glass-{i + 1}", K_, quad(M, (14.75, 14.75 + out), (t[0] + gap, t[1] - gap)), (3.25 + gap, 5.95 - gap), "glazing", f=1.0)
    turned("middle-west-glass", K_, quad(M, (-out, 0), (0.5, 6.0)), (3.25, 5.75), "glazing", e=1.0)
    big_south = [(1.4, 2.6, 4.15), (8.4, 9.6, 4.15)] + ([] if sign else [(10.5, 11.3, 4.65)])
    for i, (a, b, sill) in enumerate(big_south):
        turned(f"middle-south-glass-{i + 1}", K_, quad(M, (a, b), (-out, 0)), (sill, 5.55), "glazing", e=6.0, f=16.0)
    for i, (a, b) in enumerate([(1.4, 2.6)] if sign else [(1.4, 2.6), (9.0, 10.2)]):
        turned(f"middle-north-glass-{i + 1}", K_, quad(M, (a, b), (6.5, 6.5 + out)), (4.15, 5.55), "glazing")
    if sign:
        for i, a in enumerate((12.3, 14.3)):
            turned(f"middle-tiny-window-south-{i + 1}", K_, quad(M, (a, a + 0.8), (-out, 0)), (4.6, 5.4), "glazing", e=6.0, f=16.0)
            turned(f"middle-tiny-window-north-{i + 1}", K_, quad(M, (a, a + 0.8), (6.5, 6.5 + out)), (4.6, 5.4), "glazing")
    if not sign:
        for i, a in enumerate((12.05, 12.75, 13.45, 14.15, 15.25)):
            turned(f"middle-tiny-window-south-{i + 1}", K_, quad(M, (a, a + 0.5), (-out, 0)), (4.75, 5.25), "glazing", e=6.0, f=16.0)
            turned(f"middle-tiny-window-north-{i + 1}", K_, quad(M, (a, a + 0.5), (6.5, 6.5 + out)), (4.75, 5.25), "glazing")
    if rich:
        h.flat("elevation", "middle-south-glint-1", "house", W_, 12.0, [[(-1.75, 4.15), (-1.55, 4.15), (-1.3, 5.55), (-1.5, 5.55)]])
    if fine:
        h.flat("elevation", "middle-south-glint-2", "house", W_, 12.0, [[(5.0, 4.15), (5.2, 4.15), (5.45, 5.55), (5.25, 5.55)]])
    h.mat("glass")
    if not sign:
        h.prism("middle-loggia-railing", "house", L_, "top", quad(M, (16.29, 16.32), (0.42, 6.08)), (3.25, 4.25), role="glazing", flags=("sheet",))
        h.box("ground-balcony-glass-south", "house", L_, (-6.05, 6.05), (3.25, 4.1), (-3.89, -3.81), role="glazing", flags=("sheet",))
        h.box("ground-balcony-glass-east", "house", L_, (6.81, 6.89), (3.25, 4.1), (-3.05, -0.6), role="glazing", flags=("sheet",))
        h.box("ground-balcony-glass-west", "house", L_, (-6.89, -6.81), (3.25, 4.1), (-3.05, 3.05), role="glazing", flags=("sheet",))
        if rich:
            h.box("ground-balcony-glass-north", "house", L_, (-6.05, -2.2), (3.25, 4.1), (3.81, 3.89), role="glazing", flags=("sheet",))
        h.prism("middle-balcony-glass-south", "house", L_, "top", quad(M, (11.1, 15.5), (0.06, 0.14)), (6.35, 7.2), role="glazing", flags=("sheet",))
        h.prism("middle-balcony-glass-east", "house", L_, "top", quad(M, (16.36, 16.44), (0.5, 6.0)), (6.35, 7.2), role="glazing", flags=("sheet",))
        if rich:
            h.prism("middle-balcony-glass-north", "house", L_, "top", quad(M, (9.9, 15.5), (6.36, 6.44)), (6.35, 7.2), role="glazing", flags=("sheet",))

    h.mat("concrete")
    west = [T(0, 0), (-0.015, -2.261), (-3.424, -3.175), (-4.787, 1.912), T(0, 6)]
    east = [(4.447, 5.663), T(15, 6), (-0.658, 4.296)]
    h.prism("top-soffit-west", "house", W_, "top", west, (5.75, 6.35))
    h.prism("top-soffit-east", "house", W_, "top", east, (5.75, 6.35))
    h.prism("top-box", "house", W_, "top", quad(T, (0, 15), (0, 6)), (6.35, 9.85))
    h.face("top-soffit-shadow-west", "house", K_, "U", 5.75, west)
    h.face("top-soffit-shadow-east", "house", K_, "U", 5.75, east)
    if not sign:
        turned("shade-top-north", L_, quad(T, (0, 15), (6, 6 + h.proud)), (6.35, 9.85), "texture")
    if rich:
        turned("shade-top-east", L_, quad(T, (15, 15 + h.proud), (0, 6)), (6.35, 9.85), "texture")
    h.mat("triple-glazing")
    ends = [(0.5, 5.5)] if not fine else [(0.5, 2.17), (2.17, 3.83), (3.83, 5.5)]
    for i, t in enumerate(ends):
        turned(f"top-east-glass-{i + 1}", K_, quad(T, (15, 15 + out), (t[0] + gap, t[1] - gap)), (6.35 + gap, 8.85), "glazing", f=1.0)
        turned(f"top-west-glass-{i + 1}", K_, quad(T, (-out, 0), (t[0] + gap, t[1] - gap)), (6.35 + gap, 8.85), "glazing", e=1.0)
    for i, (a, b, sill) in enumerate([(1.9, 3.1, 7.25), (12.7, 13.9, 7.25)] + ([] if sign else [(5.8, 6.6, 7.75)])):
        turned(f"top-south-glass-{i + 1}", K_, quad(T, (a, b), (-out, 0)), (sill, 8.65), "glazing", e=8.0, f=16.0)
    for i, (a, b) in enumerate([(1.9, 3.1)] if sign else [(1.9, 3.1), (8.5, 9.7)]):
        turned(f"top-north-glass-{i + 1}", K_, quad(T, (a, b), (6, 6 + out)), (7.25, 8.65), "glazing")
    if rich:
        h.flat("elevation", "top-south-glint-1", "house", W_, 15.0, [[(-4.3, 7.25), (-4.1, 7.25), (-3.85, 8.65), (-4.05, 8.65)]])
    if fine:
        h.flat("elevation", "top-south-glint-2", "house", W_, 15.0, [[(5.05, 7.25), (5.25, 7.25), (5.5, 8.65), (5.3, 8.65)]])

    h.mat("violet-steel")
    ink = K_ if sign else D_
    r = 0.0842
    h.pipe("violet-pipe-rail", "house", ink, [(6.85, 3.17, -0.9), (6.85, 3.7, -1.05), (6.85, 4.07, -1.43), (6.85, 4.2, -1.93), (6.85, 4.2, -3.05), (6.78, 4.2, -3.4), (6.5, 4.2, -3.72), (6.05, 4.2, -3.85), (-6.05, 4.2, -3.85), (-6.5, 4.2, -3.72), (-6.78, 4.2, -3.4), (-6.85, 4.2, -3.05), (-6.85, 4.2, -2.9)], r)
    h.pipe("violet-pipe-column", "house", ink, [(-6.85, 4.2, -2.9), (-6.9, 4.25, -2.5), (-7.05, 4.4, -2.16), (-7.27, 4.69, -1.86), (-7.48, 5.04, -1.66), (-7.63, 5.48, -1.54), (-7.7, 6.0, -1.5)] if rich else [(-6.85, 3.05, -2.9), (-6.85, 4.2, -2.9), (-7.05, 4.4, -2.16), (-7.48, 5.04, -1.66), (-7.7, 6.0, -1.5)] if far else [(-6.85, 3.05, -2.9), (-6.85, 4.2, -2.9), (-7.27, 4.69, -1.86), (-7.7, 6.0, -1.5)], r)
    if rich:
        h.pipe("violet-pipe-post", "house", ink, [(-6.85, 3.05, -2.9), (-6.85, 4.2, -2.9)], r)
    if not sign:
        h.pipe("violet-rail-west", "house", ink, [(-6.85, 3.17, -2.6), (-6.85, 3.7, -2.45), (-6.85, 4.07, -2.07), (-6.85, 4.2, -1.57), (-6.85, 4.2, 3.05), (-6.78, 4.2, 3.4), (-6.5, 4.2, 3.72), (-6.05, 4.2, 3.85), (-2.9, 4.2, 3.85), (-2.37, 4.06, 3.85), (-2.0, 3.68, 3.85), (-1.87, 3.17, 3.85)], 0.0445, role="detail")
        h.pipe("violet-rail-east", "house", ink, [(7.26, 6.27, -0.16), (7.4, 6.8, -0.12), (7.77, 7.17, -0.02), (8.25, 7.3, 0.11), (11.56, 7.3, 0.99), (11.92, 7.3, 1.2), (12.15, 7.3, 1.77), (12.12, 7.3, 1.97), (10.93, 7.3, 6.42), (10.73, 7.3, 6.78), (10.16, 7.3, 7.01), (9.95, 7.3, 6.98), (5.59, 7.3, 5.81), (5.08, 7.16, 5.68), (4.72, 6.78, 5.58), (4.59, 6.27, 5.55)], 0.0445, role="detail")

    if not fine:
        h.merge("elevation", "terrain-section", "site", K_, ["terrain-west", "terrain-east", "terrain-front"] + (["terrain-below-wall-west", "terrain-below-wall-east"] if mid else []), [hole((-15, 17), (-6, -3.75))])
        inner = [(7, 4), (7, -0.75), (10.25, -0.75), (10.25, -16.333), (-10.25, -16.333), (-10.25, -0.75), (-10, -0.75)] if mid else [(7, 4), (7, -0.75), (10, -0.75), (10, -16.333), (-10, -16.333)]
        h.merge("plan", "terrain-lawn-slope", "site", lawn, ["terrain-west-lawn", "terrain-front-lawn", "terrain-east-lawn", "terrain-side-east-lawn"] + (["terrain-strip-west-lawn", "terrain-strip-east-lawn", "terrain-strip-west-lawn-up"] if mid else []), [[(-15, -20), (17, -20), (17, 4)] + inner + [(-10, 14), (-15, 14)]], near=1.6)
        h.merge("plan", "terrain-lawn-uphill", "site", lawn, ["terrain-side-west-lawn", "terrain-back-lawn", "terrain-east-lawn-up"], [[(-10, -0.75), (-7, -0.75), (-7, 4), (7, 4), (7, 5.5), (17, 5.5), (17, 14), (-10, 14)]], near=1.6)
        h.merge("front", "terrain-east-section", "site", K_, ["terrain-east", "terrain-back-east", "terrain-back"], [[(-20, -6), (14, -6), (14, 1.35), (5.5, 0.075), (5.5, -0.1), (4, -0.1), (4, -0.15), (-20, -3.75)]])
    if mid:
        h.merge("elevation", "terrain-lawn-front-band", "site", lawn, ["terrain-strip-west-lawn", "terrain-front-lawn", "terrain-strip-east-lawn"], [hole((-10.25, 10.25), (-3.75, -3.05))])
    if far:
        h.cut("f", "middle-tiny-window-south-*")
        h.cut("p", "ground-balcony-glass-east", "middle-balcony-glass-south")
    if sign:
        h.cut("f", "entrance-path", "retaining-wall-back-east")
    if coarse:
        h.cut("e", "retaining-wall-west", "retaining-wall-east")
        h.merge("plan", "ground-top", "house", W_, ["ground-wall-south", "ground-wall-north", "ground-wall-east", "ground-wall-west", "ground-roof-terrace"], [hole((-7, 7), (-4, 4))])


draw, model = sheet(build, SLUG)
