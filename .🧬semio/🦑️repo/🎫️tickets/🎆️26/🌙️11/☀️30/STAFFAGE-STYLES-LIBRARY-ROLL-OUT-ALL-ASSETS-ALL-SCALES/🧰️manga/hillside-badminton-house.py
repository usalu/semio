"""🏸️ Hillside badminton house in manga ink: three white storeys stepping out of a hill towards the street, each a black glass front behind a deep loggia with a 20 % glass railing and a spot-black soffit, rows of tiny black windows along the flanks, the badminton court on the roof under seven lopsided arches in 50 % tone and a net of black cords, veranda and steel stair at the back, white lawn over black soil."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "hillside-badminton-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the hillside badminton house: every wall, pane, shadow plane, glint, court line, arch, cord and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hang-Badminton-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Feldlinie, jeder Bogen, jede Schnur und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilevers of 3 m, 3 m and 6 m, the slope of the hill, court, arches of 140 mm pipe, veranda, stairs and retaining walls as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragungen von 3 m, 3 m und 6 m, das Gefälle des Hangs, Spielfeld, Bögen aus 140-mm-Rohr, Veranda, Treppen und Stützmauern wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("Three white storeys with a firm contour stepping out of the hill: each front four black panes in white frames with diagonal glints behind a loggia with a 20 % glass railing, spot-black soffits under every step, rows of tiny black windows in white frames along both flanks, white garage and entrance doors with pen strokes, the court white with black lines, seven lopsided arches as the only 50 % tone, the net as thin black cords, the badminton net a 20 % band, white veranda with tapered board strokes, white stair with 20 % glass, white lawn with tufts over black soil, the street black with white dashes.", "Drei weiße Geschosse mit fester Kontur, aus dem Hang gestuft: jede Front vier schwarze Scheiben in weißen Rahmen mit diagonalem Glanz hinter einer Loggia mit Glasgeländer in 20 %, flächenschwarze Untersichten unter jeder Stufe, Reihen winziger schwarzer Fenster in weißen Rahmen an beiden Flanken, weißes Garagentor und weiße Eingangstür mit Federstrichen, das Spielfeld weiß mit schwarzen Linien, sieben schiefe Bögen als einziger 50-%-Raster, das Netz als dünne schwarze Schnüre, das Badmintonnetz ein 20-%-Band, weiße Veranda mit an- und abschwellenden Dielenstrichen, weiße Treppe mit Glas in 20 %, weißer Rasen mit Büscheln über schwarzem Erdreich, die Straße schwarz mit weißen Strichen."), PROPORTION, ("Each flank wall is one white slab from soffit to parapet with its openings; the hill is black soil prisms under thin white lawn; the garden path carries black riser strokes.", "Jede Flankenwand ist eine weiße Scheibe von der Untersicht bis zur Attika mit ihren Öffnungen; der Hang besteht aus schwarzen Erdprismen unter dünnem weißem Rasen; der Gartenweg trägt schwarze Stufenstriche."), ("Interior walls and stairs, wall and roof layers, fit-out, long service lines.", "Innenwände und Innentreppen, Wand- und Dachschichten, Ausbau, hintere Aufschlaglinien.")),
    "100": (("The same house bolder: all windows kept as black squares, one glint per front, wider court lines without the singles lines, half the risers on the path, the net still as cords.", "Dasselbe Haus kräftiger: alle Fenster bleiben als schwarze Quadrate, ein Glanz je Front, breitere Feldlinien ohne Einzellinien, die Hälfte der Stufenstriche am Weg, das Netz weiterhin als Schnüre."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, door strokes, singles lines, small glints, tufts in the views.", "Innenausbau, Türstriche, Einzellinien, kleine Glanzlichter, Büschel in den Ansichten.")),
    "200": (("The massing: three stepping white storeys with black fronts in two panes each, grey railings, black soffits, the tiny windows as black squares, court outline and service lines, arches of nine sections in 50 % tone under a 20 % net, stairs as ramps.", "Die Baumasse: drei gestufte weiße Geschosse mit schwarzen Fronten in je zwei Scheiben, graue Geländer, schwarze Untersichten, die winzigen Fenster als schwarze Quadrate, Feldumriss und Aufschlaglinien, Bögen aus neun Schnitten im 50-%-Raster unter einem 20-%-Netz, Treppen als Rampen."), PROPORTION, ("Panes fill their openings; the net is one toned vault.", "Scheiben füllen ihre Öffnungen; das Netz ist ein gerastertes Gewölbe."), ("Frames, glints, board and door strokes, risers, veranda steps, badminton net.", "Rahmen, Glanzlichter, Dielen- und Türstriche, Stufenstriche, Verandastufen, Badmintonnetz.")),
    "500": (("The sign: three white steps out of a black hill with black fronts and soffits, four black arches under a 20 % net, the court outline, lawn in 20 % screentone, black street.", "Das Zeichen: drei weiße Stufen aus einem schwarzen Hang mit schwarzen Fronten und Untersichten, vier schwarze Bögen unter einem 20-%-Netz, der Feldumriss, Rasen im 20-%-Raster, schwarze Straße."), PROPORTION, ("Each front is one black pane; walls carry no small openings.", "Jede Front ist eine schwarze Scheibe; Wände tragen keine kleinen Öffnungen."), ("Tiny windows, glints, railings' detail, court lines, veranda posts and steps, heat pump, street dashes.", "Winzige Fenster, Glanzlichter, Geländerdetails, Feldlinien, Verandapfosten und -stufen, Wärmepumpe, Straßenstriche.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints 5 mm proud, 20 % plates on the east and north faces, black plates for soffits, court lines, cast shadow and street dashes, seven lofted arches in 50 % tone, the net ten cords of 24 mm along the vault and seven in each gable, the sliding panes on their bones.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter 5 mm vorstehend, 20-%-Platten auf Ost- und Nordflächen, schwarze Platten für Untersichten, Feldlinien, Schlagschatten und Straßenstriche, sieben Loft-Bögen im 50-%-Raster, das Netz zehn Schnüre von 24 mm entlang des Gewölbes und sieben in jedem Giebel, die Schiebescheiben an ihren Knochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs, panes, arches and cords, fewer glints and strokes, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben, Gläser, Bögen und Schnüre, weniger Glanzlichter und Striche, Platten 8 mm vorstehend."), PROPORTION, ("Tiny windows are black plates in their openings.", "Winzige Fenster sind schwarze Platten in ihren Öffnungen."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, arches of nine sections, the net a thin 20 % vault with two gables, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Bögen aus neun Schnitten, das Netz ein dünnes 20-%-Gewölbe mit zwei Giebeln, Platten 15 mm vorstehend."), PROPORTION, ("Stairs are ramps.", "Treppen sind Rampen."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white wall plates, one black pane per front, black soffits, four black arches under the 20 % net vault, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: weiße Wandscheiben, eine schwarze Scheibe je Front, schwarze Untersichten, vier schwarze Bögen unter dem 20-%-Netzgewölbe, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    frame = "frame"
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    lawn = L_ if sign else W_
    lights = lambda centres, half=0.25: [(round(c - half, 2), round(c + half, 2)) for c in centres]
    upper_z = ((-1.75, -0.25, 1.25, 2.75, 7.25, 8.75), (-1.95, -0.45, 1.05, 2.55, 4.05, 7.05, 8.55))
    top_z = ((-7.75, -6.25, -4.75, -3.25, -1.75, -0.25, 1.25, 2.75, 4.25, 5.75, 7.25, 8.75, 10.25), (-7.95, -6.45, -4.95, -3.45, -1.95, -0.45, 2.55, 4.05, 5.55, 8.55, 10.05))

    for side, x in (("west", (-11, -6.5)), ("east", (6.5, 11))):
        h.mat("soil")
        h.prism(f"terrain-hill-{side}", "site", K_, "front", [(-18.5, -2), (18.5, -2), (18.5, 10.6), (-8.5, -0.2), (-18.5, -0.2)], x, role3="ground")
        h.mat("lawn")
        h.prism(f"terrain-lawn-{side}", "site", lawn, "front", [(-14.5, -0.2), (-8.5, -0.2), (18.5, 10.6), (18.5, 10.8), (-8.5, 0), (-14.5, 0)], x, role3="ground", bias=4.1)
    for side, x in (("west", (-6.5, -4.5)), ("east", (4.5, 6.5))):
        h.mat("soil")
        h.prism(f"terrain-flank-{side}", "site", K_, "front", [(0.5, -2), (18.5, -2), (18.5, 10.6), (0.5, 3.4)], x, role3="ground")
        h.mat("lawn")
        h.prism(f"terrain-flank-lawn-{side}", "site", lawn, "front", [(0.5, 3.4), (18.5, 10.6), (18.5, 10.8), (0.5, 3.6)], x, role3="ground", bias=0.2)
    h.mat("soil")
    h.box("terrain-forecourt", "site", K_, (-6.5, 6.5), (-2, -0.2), (-18.5, 0.5), role3="ground")
    h.prism("terrain-core", "site", K_, "front", [(0.5, -2), (18.5, -2), (18.5, 10.6), (12, 8.0), (12, 5.7), (9, 5.7), (9, 2.7), (7.5, 2.7), (7.5, -0.35), (0.5, -0.35)], (-4.5, 4.5), role3="ground")
    h.mat("asphalt")
    h.box("terrain-street", "site", K_, (-11, 11), (-0.2, 0), (-18.5, -14.5), role3="ground")
    if not sign:
        for i, x in enumerate((-9.2, -4.2, 0.8, 5.8) if rich else (-7.5, 2.5)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.0, hole((x, x + (2.4 if rich else 4.0)), (-16.6, -16.4) if rich else (-16.7, -16.3)), role3="ground")
    h.mat("paving")
    h.box("terrain-forecourt-paving", "site", W_, (-6.1, 6.1), (-0.2, 0), (-14.5, 0.5), role3="ground")
    h.face("cast-shadow-cantilever", "site", K_, "T", 0.0, [(-4.5, -11.5), (4.5, -11.5), (6.1, -9.9), (6.1, 0.1), (4.5, 0.1), (4.5, 0.5), (-4.5, 0.5)], role3="ground")
    h.prism("garden-stair-path", "site", W_, "front", [(-8.5, -0.1), (-8.5, 0.1), (13.55, 8.92), (13.55, 8.72)], (7.0, 8.2), role3="ground", bias=4.2)
    if rich:
        for i, z in enumerate((-7.0, -4.2, -1.4, 1.4, 4.2, 7.0, 9.8, 12.6)[:: 1 if fine else 9]):
            level = round(0.1 + 0.4 * (z + 8.5), 3)
            h.box(f"garden-stair-riser-{i + 1}", "site", K_, (7.0, 8.2), (level - 0.02, level + 0.12), (z, z + (0.06 if fine else 0.1)), role="texture", role3="ground", views="p")
    h.mat("gravel")
    h.prism("terrain-veranda-gravel", "site", W_, "front", [(12, 8.0), (14.1, 8.84), (14.1, 9.04), (12, 8.2)], (-4.5, 4.5), role3="ground")
    h.mat("lawn")
    h.prism("terrain-garden-lawn", "site", lawn, "front", [(14.1, 8.84), (18.5, 10.6), (18.5, 10.8), (14.1, 9.04)], (-4.5, 4.5), role3="ground", bias=0.2)
    if rich:
        tufts = [(-9.4, -6.2), (9.6, -2.4), (-8.1, 4.6), (9.9, 9.2), (-10.1, 13.3), (-1.8, 16.4), (2.9, 15.2), (-5.4, 9.1)]
        for i, (x, z) in enumerate(tufts[:: 1 if fine else 9]):
            level = round(0.4 * (z + 8.5), 3)
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, level, z), (x - 0.07, level + 0.2, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, level, z), (x + 0.16, level + 0.16, z - 0.05), 0.035)
        for i, (x, y) in enumerate(((-9.6, 2.3), (-7.7, 6.4), (-8.9, 8.6), (8.3, 3.5), (9.9, 7.2), (7.4, 9.3))[:: 1 if fine else 9]):
            h.flat("elevation", f"terrain-tuft-hill-{i + 1}", "site", K_, 19.0, [[(x, y), (x + 0.07, y), (x - 0.05, y + 0.22)], [(x + 0.1, y), (x + 0.17, y), (x + 0.24, y + 0.18)]])

    h.mat("concrete")
    for side, x in (("west", (-6.5, -6.1)), ("east", (6.1, 6.5))):
        h.prism(f"retaining-wall-{side}", "house", W_, "front", [(-8.5, -0.2), (0.5, -0.2), (0.5, 3.8), (-8.5, 0.2)], x)
    h.box("retaining-wall-front-west", "house", W_, (-6.1, -4.5), (-0.2, 3.8), (0.1, 0.5))
    h.box("retaining-wall-front-east", "house", W_, (4.5, 6.1), (-0.2, 3.8), (0.1, 0.5))
    h.prism("cellar-wall-south", "house", W_, "side", hole((-4.5, 4.5), (-0.35, 2.58)), (0.5, 0.9), [hole((-3.7, -0.3), (0.1, 2.4)), hole((1.3, 2.4), (0.1, 2.3))])
    h.box("cellar", "house", W_, (-4.5, 4.5), (-0.35, 2.58), (0.9, 7.5), views="")
    h.mat("frame")
    h.box("garage-door", "house", W_, (-3.7, -0.3), (0.1, 2.4), (0.66, 0.74), role="detail", bias=0.2)
    h.box("entrance-door", "house", W_, (1.3, 2.4), (0.1, 2.3), (0.65, 0.75), role="detail", bias=0.2)
    if fine:
        for i, y in enumerate((0.68, 1.26, 1.84)):
            h.face(f"garage-door-stroke-{i + 1}", "house", K_, "S", 0.66, K([(-3.5, y), (-2.0, y + 0.012), (-0.5, y)], 0.035).points)
        h.face("entrance-door-handle", "house", K_, "S", 0.65, K([(1.5, 1.0), (1.52, 1.15), (1.5, 1.3)], 0.035).points)

    storeys = (("ground", (-2.5, 9.0), (2.58, 5.7), 3.1, -0.5, ((1.25,), (1.05,)), (4.6, 5.1)), ("upper", (-5.5, 12.0), (5.58, 8.7), 6.1, -3.5, upper_z, (7.6, 8.1)), ("top", (-11.5, 12.0), (8.58, 12.45), 9.1, -9.5, top_z, (10.6, 11.1)))
    for name, z, y, floor, front, windows, band in storeys:
        head = floor + 2.6
        east, west = (lights(side) for side in windows)
        openings, openings_west = ([], []) if sign else ([hole(w, band) for w in east], [hole(w, band) for w in west])
        h.mat("concrete")
        h.prism(f"{name}-wall-east", "house", W_, "front", hole(z, y), (4.1, 4.5), openings)
        h.prism(f"{name}-wall-west", "house", W_, "front", hole(z, y), (-4.5, -4.1), openings_west)
        h.box(f"{name}-floor", "house", W_, (-4.1, 4.1), (y[0], floor), z)
        h.face(f"{name}-soffit-shadow", "house", K_, "U", y[0], hole((-4.5, 4.5), (z[0], z[0] + (6.0 if name == "top" else 3.0))))
        h.face(f"{name}-loggia-shade", "house", K_, "U", head, hole((-4.1, 4.1), (z[0], front)))
        h.face(f"shade-{name}-east", "house", L_, "E", 4.5, hole(z, y), openings, d2=False)
        h.mat("glass")
        if not sign:
            h.box(f"{name}-loggia-railing", "house", L_, (-4.1, 4.1), (floor, floor + 1.1), (z[0] + 0.05, z[0] + 0.12), role="glazing", flags=("sheet",))
        panes = [(-4.1, 4.1)] if sign else [(-4.1, 0.0), (0.0, 4.1)] if far else [(-4.1, -2.05), (-2.05, 0.0), (0.0, 2.05), (2.05, 4.1)]
        for i, x in enumerate(panes):
            slides = name == "top" and (i == 1 if rich else i == 0)
            depth = (front + 0.08, front + 0.16) if slides and rich else (front, front + 0.08)
            h.pane(f"{name}-front-pane-{i + 1}", "slide-top" if slides and rich else "house", "S", x, (floor, head), depth, gap, frame)
        if not sign:
            h.glint(f"{name}-front-glint-1", "house", "S", front - proud, 2.7, (floor + gap, head - gap), 0.26, 0.8)
            for i, w in enumerate(east):
                h.pane(f"{name}-window-east-{i + 1}", "house", "E", w, band, (4.26, 4.34), small, frame)
            for i, w in enumerate(west):
                h.pane(f"{name}-window-west-{i + 1}", "house", "W", w, band, (-4.34, -4.26), small, frame)
        else:
            step = 3 if name == "top" else 2
            for i, w in enumerate(lights(windows[0][::step], 0.4)):
                h.face(f"{name}-window-east-{i + 1}", "house", K_, "E", 4.5, hole(w, (band[0] - 0.15, band[1] + 0.15)))
            for i, w in enumerate(lights(windows[1][::step], 0.4)):
                h.face(f"{name}-window-west-{i + 1}", "house", K_, "W", -4.5, hole(w, (band[0] - 0.15, band[1] + 0.15)))
        if rich:
            h.glint(f"{name}-front-glint-2", "house", "S", front - proud, -3.5, (floor + gap, head - gap), 0.24, 0.8)
        if fine:
            h.glint(f"{name}-front-glint-3", "house", "S", front - proud, 3.1, (floor + gap, head - gap), 0.08, 0.8)
    h.mat("concrete")
    h.box("ground-wall-north", "house", W_, (-4.1, 4.1), (3.1, 5.7), (8.6, 9.0), views="")
    h.box("upper-wall-north", "house", W_, (-4.1, 4.1), (6.1, 8.7), (11.6, 12.0), views="")
    h.prism("top-wall-north", "house", W_, "side", [(-4.1, 9.1), (0.0, 9.1), (0.0, 11.3), (2.0, 11.3), (2.0, 9.1), (4.1, 9.1), (4.1, 11.7), (-4.1, 11.7)], (11.6, 12.0))
    h.face("shade-top-north", "house", L_, "N", 12.0, [(-4.5, 9.1), (0.0, 9.1), (0.0, 11.3), (2.0, 11.3), (2.0, 9.1), (4.5, 9.1), (4.5, 12.45), (-4.5, 12.45)])
    h.mat("glass")
    h.pane("garden-door-fixed", "house", "N", (0.94, 2.0), (9.1, 11.3), (11.8, 11.88), gap, frame)
    h.pane("garden-door-slide", "slide-garden", "N", (0.0, 1.0), (9.1, 11.3), (11.72, 11.8), gap, frame)

    h.mat("sports-floor")
    h.box("roof-court", "house", W_, (-4.1, 4.1), (11.7, 12.15), (-11.5, 12.0))
    h.mat("concrete")
    h.box("parapet-south", "house", W_, (-4.1, 4.1), (12.15, 12.45), (-11.5, -11.2))
    h.box("parapet-north-west", "house", W_, (-4.1, 0.56), (12.15, 12.45), (11.7, 12.0))
    h.box("parapet-north-east", "house", W_, (1.66, 4.1), (12.15, 12.45), (11.7, 12.0))
    h.mat("line-paint")
    line = 0.06 if fine else 0.09 if mid else 0.15 if far else 0.3
    h.face("court-line-outline", "house", K_, "T", 12.15, hole((-3.05, 3.05), (-9.0, 4.4)), [hole((-3.05 + line, 3.05 - line), (-9.0 + line, 4.4 - line))])
    if not sign:
        for name, z in (("south", -4.28), ("north", -0.32)):
            h.face(f"court-line-service-{name}", "house", K_, "T", 12.15, hole((-3.05 + line, 3.05 - line), (z - line / 2, z + line / 2)))
        h.face("court-line-centre-south", "house", K_, "T", 12.15, hole((-line / 2, line / 2), (-9.0 + line, -4.28 - line / 2)))
        h.face("court-line-centre-north", "house", K_, "T", 12.15, hole((-line / 2, line / 2), (-0.32 + line / 2, 4.4 - line)))
    if fine:
        for name, x in (("west", -2.59), ("east", 2.59)):
            for i, z in enumerate(((-9.0 + line, -4.28 - line / 2), (-4.28 + line / 2, -0.32 - line / 2), (-0.32 + line / 2, 4.4 - line))):
                h.face(f"court-line-singles-{name}-{i + 1}", "house", K_, "T", 12.15, hole((x - line / 2, x + line / 2), z))
    if not sign:
        h.mat("steel")
        h.box("badminton-post-west", "house", K_, (-3.085, -3.015), (12.15, 13.7), (-2.335, -2.265), role="detail")
        h.box("badminton-post-east", "house", K_, (3.015, 3.085), (12.15, 13.7), (-2.335, -2.265), role="detail")
    if rich:
        h.mat("net")
        h.box("badminton-net", "house", L_, (-3.015, 3.015), (12.94, 13.7), (-2.31, -2.29), role="texture", flags=("sheet",), views="e")

    h.mat("emerald-steel")
    ink = K_ if sign else D_
    r = 0.07
    vault = [(-4.35, 12.45), (-4.2, 13.9), (-3.7, 15.3), (-2.8, 16.65), (-1.6, 17.7), (-0.2, 18.3), (1.0, 18.45), (2.1, 18.1), (3.0, 17.3), (3.65, 16.1), (4.1, 14.75), (4.3, 13.6), (4.35, 12.45)] if rich else [(-4.35, 12.45), (-3.95, 14.75), (-2.78, 16.7), (-1.05, 18.0), (1.0, 18.45), (2.28, 18.0), (3.37, 16.7), (4.1, 14.75), (4.35, 12.45)]
    arches = [-11.0, -8.1, -5.2, -2.3, 0.6, 3.5, 6.4]
    for i, z in enumerate(arches if not sign else arches[::2]):
        h.pipe(f"court-pipe-{i + 1}", "house", ink, [(x, y, z) for x, y in vault], r, views="ep" if z == -11.0 else "p")
        h.flat("front", f"court-pipe-{i + 1}", "house", ink, 4.35 + r, [hole((z - r, z + r), (12.45, 18.52))], "body")
    h.mat("net")
    if rich:
        for i in range(1, 12):
            if i != 6:
                h.pipe(f"court-net-cord-{i}", "house", K_, [(vault[i][0], vault[i][1], -11.0), (vault[i][0], vault[i][1], 6.4)], 0.012, role="detail", views="fp" if i > 6 else "p")
        for i, (x, top) in enumerate(((-3.0, 16.33), (-2.0, 17.33), (-1.0, 17.94), (0.0, 18.3), (1.0, 18.43), (2.0, 18.11), (3.0, 17.28))):
            h.pipe(f"court-net-gable-south-cord-{i + 1}", "house", K_, [(x, 12.45, -11.0), (x, top, -11.0)], 0.012, role="detail", views="e")
            if fine:
                h.pipe(f"court-net-gable-north-cord-{i + 1}", "house", K_, [(x, 12.15, 6.4), (x, top, 6.4)], 0.012, role="detail", views="")
    else:
        inner = [(round(x * 0.9985, 4), round(y - 0.01, 4)) for x, y in vault[::-1]]
        h.prism("court-net-vault", "house", L_, "side", vault + inner, (-11.0, 6.4), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-south", "house", L_, "side", vault, (-11.01, -10.99), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-north", "house", L_, "side", vault, (6.39, 6.41), role="texture", views="", flags=("sheet",))
        h.flat("elevation", "court-net-gable-south", "house", L_, 11.0, [vault])
        h.flat("front", "court-net-vault", "house", L_, -4.35, [hole((-11.0, 6.4), (12.45, 18.45))])

    h.mat("larch")
    h.box("veranda-deck", "house", W_, (-4.5, 2.0), (8.84, 9.04), (12.0, 14.1))
    if not sign:
        h.box("veranda-post-1", "house", W_, (-4.4, -4.2), (8.2, 8.84), (12.3, 12.5), role="detail")
        h.box("veranda-post-2", "house", W_, (1.7, 1.9), (8.2, 8.84), (12.3, 12.5), role="detail")
    if rich:
        for i, (x, top) in enumerate((((2.0, 2.35), 8.9), ((2.35, 2.7), 8.76), ((2.7, 3.05), 8.62))):
            h.box(f"veranda-step-{i + 1}", "house", W_, x, (8.2, top), (12.1, 13.3))
        strokes = [((-4.2, 13.4), (-1.6, 13.42), 0.04), ((-0.9, 13.75), (1.7, 13.77), 0.04), ((-3.1, 13.9), (-0.4, 13.92), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "house", K_, "T", 9.04, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
    elif far:
        h.box("veranda-step-1", "house", W_, (2.0, 3.05), (8.2, 8.76), (12.1, 13.3))
    h.mat("steel")
    flight = [(-4.2, 9.04)]
    if rich:
        for i in range(17):
            flight += [(round(-4.2 + 0.28 * i, 2), round(9.213 + 0.1727 * i, 3)), (round(-3.92 + 0.28 * i, 2), round(9.213 + 0.1727 * i, 3))]
    else:
        flight += [(-4.2, 9.21), (0.56, 12.0)]
    h.prism("court-stair", "house", W_, "side", flight + [(0.56, 11.62), (-3.78, 9.04)], (12.0, 13.0))
    h.box("court-stair-landing", "house", W_, (0.56, 1.66), (12.0, 12.15), (12.0, 13.0))
    h.mat("glass")
    h.prism("court-stair-railing", "house", L_, "side", [(-4.2, 9.213), (0.56, 12.15), (1.66, 12.15), (1.66, 13.15), (0.56, 13.15), (-4.2, 10.213)], (13.0, 13.07), role="glazing", flags=("sheet",))
    if not sign:
        h.mat("steel")
        h.box("heat-pump", "house", K_, (4.8, 5.9), (0.0, 0.9), (-0.5, 0.1))

    if mid:
        h.cut("p", *[f"court-net-cord-{i}" for i in (2, 4, 7, 9, 11)], "heat-pump", "top-front-pane-*")
    if far:
        h.cut("p", "heat-pump", "street-dash-*", "court-line-service-south", "court-line-service-north")
    if sign:
        h.cut("e", "court-stair-railing", "entrance-door")
        h.cut("p", "court-pipe-*", "retaining-wall-front-west", "retaining-wall-front-east", "court-stair-landing")

draw, model = sheet(build, SLUG)
