"""🏀️ Street court house in manga ink: a white tower slab of three storeys whose top storey flies 4 m over the street as a loggia of black glass, rows of tiny black windows in the bridge walls, and on the roof the ball court under seven arches of the one toned pipe with its net in 20 % screentone."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "street-court-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the street court house: every wall, pane, shadow plane, glint, arch and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Strassenplatz-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, Bogen und Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, storey heights, openings, the cantilever of 4 m, the roof court with its seven arches of 114 mm pipe, veranda and terrain as measured on the realistic house of the same scale.", "Grundriss, Geschosshöhen, Öffnungen, die Auskragung von 4 m, der Dachplatz mit seinen sieben Bögen aus 114-mm-Rohr, Veranda und Gelände wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("A white slab house with a firm contour: black panes in white frames with diagonal glints, eleven tiny black windows in each bridge wall of the top storey, the cantilever with spot-black soffit and a loggia of black glass over the black street, the roof court read by its black markings, the hoop and seven arches of the pipe in 50 % tone, the net as fine black cords, the veranda white with tapered board strokes, white lawns with tufts over black soil.", "Ein weißes Scheibenhaus mit fester Kontur: schwarze Scheiben in weißen Rahmen mit diagonalem Glanz, je Brückenwand des obersten Geschosses elf winzige schwarze Fenster, die Auskragung mit flächenschwarzer Untersicht und einer Loggia aus schwarzem Glas über der schwarzen Strasse, der Dachplatz lesbar an schwarzen Markierungen, Korb und sieben Bögen des Rohrs im 50-%-Raster, das Netz als feine schwarze Schnüre, die Veranda weiß mit an- und abschwellenden Dielenstrichen, weiße Rasenflächen mit Büscheln über schwarzem Erdreich."), PROPORTION, ("Each outer wall is one white slab from raft to parapet with its openings; the net is ten cords along the vault and nine in each gable so the court shows through; frames are white boxes behind the panes.", "Jede Außenwand ist eine weiße Scheibe von der Bodenplatte bis zur Attika mit ihren Öffnungen; das Netz besteht aus zehn Schnüren längs des Gewölbes und neun je Giebel, damit der Platz durchscheint; Rahmen sind weiße Kästen hinter den Scheiben."), ("Interior walls, stairs, furniture, wall layers, base plates of the arches, net mesh lines.", "Innenwände, Treppen, Möbel, Wandschichten, Fußplatten der Bögen, Maschenlinien des Netzes.")),
    "100": (("The same house bolder: all openings kept, frames only on the large panes, one glint per large pane, court outline, centre line and circle, the hoop as one black bracket, two board strokes, four tufts.", "Dasselbe Haus kräftiger: alle Öffnungen bleiben, Rahmen nur an den großen Scheiben, ein Glanz je großer Scheibe, das Netz als 20-%-Raster hinter dem Platz, Platzumriss, Mittellinie und Kreis, der Korb als ein schwarzer Winkel, zwei Dielenstriche, vier Büschel."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, purlins, door handle, small glints, hatch glint.", "Innenausbau, Pfetten, Türgriff, kleine Glanzlichter, Lukenglanz.")),
    "200": (("The massing: white slab with the rows of tiny windows as black squares, black panes, black soffit under the cantilever, black loggia glass, seven arches in 50 % tone before the 20 % net, court outline and centre line, one black cast shadow.", "Die Baumasse: weiße Scheibe mit den Reihen winziger Fenster als schwarze Quadrate, schwarze Scheiben, schwarze Untersicht unter der Auskragung, schwarzes Loggiaglas, sieben Bögen im 50-%-Raster vor dem 20-%-Netz, Platzumriss und Mittellinie, ein schwarzer Schlagschatten."), PROPORTION, ("Panes fill their openings; the veranda steps are one step.", "Scheiben füllen ihre Öffnungen; die Verandastufen sind eine Stufe."), ("Frames, hoop, board strokes, tufts, roof shadows, heat pump detail.", "Rahmen, Korb, Dielenstriche, Büschel, Dachschatten, Details der Wärmepumpe.")),
    "500": (("The sign: a white upright slab on a black base band with the top storey jutting over the street, black soffit, black loggia glass, the large panes as black marks, four black arches before the 20 % net on the roof.", "Das Zeichen: eine weiße stehende Scheibe auf schwarzem Sockelband, das oberste Geschoss über die Strasse ragend, schwarze Untersicht, schwarzes Loggiaglas, die großen Scheiben als schwarze Marken, vier schwarze Bögen vor dem 20-%-Netz auf dem Dach."), PROPORTION, ("Walls carry only the large openings; lawns and paving join the black base band in the elevations.", "Wände tragen nur die großen Öffnungen; Rasen und Belag gehen in den Ansichten im schwarzen Sockelband auf."), ("Tiny windows, glints, court markings, railing glass, hatch, heat pump, veranda steps, three of the seven arches.", "Winzige Fenster, Glanzlichter, Platzmarkierungen, Brüstungsglas, Luke, Wärmepumpe, Verandastufen, drei der sieben Bögen.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints 5 mm proud, black plates for soffit, court markings and cast shadows, seven lofted arches and three purlins in 50 % tone, the net ten black cords of 24 mm along the vault and nine in each gable.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter 5 mm vorstehend, schwarze Platten für Untersicht, Platzmarkierungen und Schlagschatten, sieben Loft-Bögen und drei Pfetten im 50-%-Raster, das Netz zehn schwarze Schnüre von 24 mm längs des Gewölbes und neun je Giebel."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs, panes and arches, fewer glints and strokes, the net a thin 20 % vault with two gables, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben, Gläser und Bögen, weniger Glanzlichter und Striche, das Netz ein dünnes 20-%-Gewölbe mit zwei Giebeln, Platten 8 mm vorstehend."), PROPORTION, ("The hoop is one black bracket with a white board.", "Der Korb ist ein schwarzer Winkel mit weißem Brett."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, arches of 13 sections, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Bögen aus 13 Schnitten, Platten 15 mm vorstehend."), PROPORTION, ("One shadow plate on the ground.", "Eine Schattenplatte am Boden."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white wall plates with the large black panes, black soffit, four black arches under the 20 % net vault, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: weiße Wandscheiben mit den großen schwarzen Scheiben, schwarze Untersicht, vier schwarze Bögen unter dem 20-%-Netzgewölbe, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    tiny_e = [(-3.9, -3.5), (-1.7, -1.3), (0.5, 0.9), (2.7, 3.1), (4.9, 5.3), (7.1, 7.5), (9.3, 9.7)]
    tiny_w = tiny_e[2:]
    tiny_c = [(10.3, 10.7), (11.1, 11.5), (12.2, 12.6), (13.0, 13.4)]
    band = (7.15, 7.55)

    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-22, 18), (-2, -0.55), (-8.5, 8.5), role3="ground", views="p" if sign else "efp")
    h.mat("gravel")
    h.box("terrain-fill", "site", K_, (-13, 18), (-0.55, -0.25), (-8.5, 8.5), role3="ground", views="" if sign else "ef")
    if sign:
        h.box("terrain-band-garden", "site", K_, (-22, -13), (-2, -0.3), (-8.5, 8.5), views="ef", d3=False)
        h.box("terrain-band-house", "site", K_, (-13, 18), (-2, 0), (-8.5, 8.5), views="ef", d3=False)
    h.mat("lawn")
    lawn = L_ if sign else W_
    h.box("terrain-garden", "site", lawn, (-22, -13), (-0.55, -0.3), (-8.5, 8.5), role3="ground", views="p" if sign else "efp")
    h.box("terrain-lawn-west", "site", lawn, (-13, 10), (-0.25, 0), (4.5, 8.5), role3="ground", views="p" if sign else "efp")
    h.box("terrain-lawn-east", "site", lawn, (-13, 10), (-0.25, 0), (-8.5, -6.3), role3="ground", views="p" if sign else "efp")
    h.mat("paving")
    h.prism("terrain-paving", "site", W_, "top", [(-13, 4.5), (-10, 4.5), (-10, -4.5), (10, -4.5), (10, 8.5), (14, 8.5), (14, -8.5), (10, -8.5), (10, -6.3), (-13, -6.3)], (-0.25, 0), role3="ground", views="p" if sign else "efp")
    h.mat("asphalt")
    h.box("terrain-street", "site", K_, (14, 18), (-0.25, 0), (-8.5, 8.5), role3="ground", views="p" if sign else "efp")
    if rich:
        for i, z in enumerate((-7.6, -3.4, 0.8, 5.0)[: 4 if fine else 2]):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.0, [(15.9, z), (16.1, z), (16.1, z + 1.6), (15.9, z + 1.6)], role3="ground")
    h.mat("lawn")
    h.face("cast-shadow", "site", K_, "T", 0.0, [(-10, 4.5), (10, 4.5), (10, -4.5), (12.2, -2.3), (12.2, 6.7), (-7.8, 6.7)], role3="ground")
    if rich:
        tufts = [(-20.4, -5.2, -0.3, 0.2), (-11.6, -7.6, 0, 0.18), (-17.3, 3.1, -0.3, 0.22), (2.4, -7.2, 0, 0.16), (-15.2, -1.4, -0.3, 0.18), (-4.8, 7.6, 0, 0.2), (-19.1, 6.6, -0.3, 0.16), (7.3, -7.8, 0, 0.2)]
        for i, (x, z, y, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, y, z), (x - 0.07, y + tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, y, z), (x + 0.16, y + tall * 0.8, z - 0.05), 0.035)

    h.mat("larch")
    h.box("veranda-deck", "house", W_, (-13, -10), (0, 0.15), (-4.5, 4.5))
    if rich:
        h.box("veranda-step-upper", "house", W_, (-13.3, -13), (-0.3, 0), (-4.5, 4.5))
        h.box("veranda-step-lower", "house", W_, (-13.6, -13.3), (-0.3, -0.15), (-4.5, 4.5))
        strokes = [((-12.8, -3.6), (-10.2, -3.58), 0.045), ((-12.4, 1.2), (-10.1, 1.22), 0.04), ((-12.9, -1.1), (-10.9, -1.08), 0.04), ((-12.1, 3.5), (-10.2, 3.52), 0.045)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "house", K_, "T", 0.15, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
    elif far:
        h.box("veranda-steps", "house", W_, (-13.6, -13), (-0.3, 0), (-4.5, 4.5))

    h.mat("cladding")
    side = [(-10, -0.55), (10, -0.55), (10, 9.8), (-6, 9.8), (-6, 6.55), (-10, 6.55)]
    east = [hole((-7.5, -3.7), (0.15, 2.45)), hole((1.2, 3.6), (1.05, 2.35)), hole((-8.6, -6.2), (4.15, 5.65)), hole((-0.4, 2.0), (4.15, 5.65)), hole((3.8, 5.2), (4.15, 5.65)), hole((7.0, 8.6), (4.15, 5.65))] + ([] if sign else [hole((-3.6, -2.4), (4.75, 5.65))] + [hole(x, band) for x in tiny_e])
    west = [hole((-8.8, -6.6), (0.65, 2.45)), hole((-3.75, -2.65), (1.2, 5.2)), hole((1.0, 2.6), (1.05, 2.35)), hole((6.8, 8.6), (1.05, 2.35)), hole((-8.8, -6.8), (4.15, 5.65)), hole((1.0, 3.4), (4.15, 5.65)), hole((-3.75, -2.65), (7.15, 8.65))] + ([] if sign else [hole((7.2, 8.4), (4.75, 5.65))] + [hole(x, band) for x in tiny_w])
    south = [hole((-3.7, 3.7), (0.15, 2.6)), hole((-3.4, -1.0), (4.15, 5.65)), hole((1.0, 3.4), (4.15, 5.65))]
    north = [hole((1.5, 2.6), (0.15, 2.4)), hole((-3.5, -0.5), (4.15, 5.35))] + ([] if sign else [hole((-3.6, -0.6), (1.95, 2.5)), hole((1.6, 3.2), (4.75, 5.35))])
    bridge = [] if sign else [hole(x, band) for x in tiny_c]
    h.prism("wall-east", "house", W_, "side", side, (-4.5, -4.1), east, region="wall-east")
    h.prism("wall-west", "house", W_, "side", side, (4.1, 4.5), west, region="wall-west")
    h.prism("wall-south", "house", W_, "front", [(-4.1, -0.55), (4.1, -0.55), (4.1, 6.55), (-4.1, 6.55)], (-10, -9.6), south, region="wall-south")
    h.prism("wall-north", "house", W_, "front", [(-4.1, -0.55), (4.1, -0.55), (4.1, 5.95), (-4.1, 5.95)], (9.6, 10), north, region="wall-north")
    h.prism("top-wall-south", "house", W_, "front", [(-4.1, 6.35), (4.1, 6.35), (4.1, 9.8), (-4.1, 9.8)], (-6, -5.6), [hole((-3.6, 1.5), (6.4, 8.75))], region="wall-south")
    bridge_wall = [(10, 5.75), (14, 5.75), (14, 9.8), (10, 9.8)]
    h.prism("cantilever-wall-east", "cantilever", K_ if sign else D_, "side", bridge_wall, (-4.5, -4.1), bridge, region="wall-east")
    h.prism("cantilever-wall-west", "cantilever", K_ if sign else D_, "side", bridge_wall, (4.1, 4.5), bridge, region="wall-west")
    h.box("cantilever-fascia-bottom", "cantilever", K_ if sign else D_, (13.6, 14), (5.75, 6.35), (-4.1, 4.1), region="wall-north")
    h.box("cantilever-fascia-top", "cantilever", K_ if sign else D_, (13.6, 14), (9.05, 9.8), (-4.1, 4.1), region="wall-north")
    h.mat("concrete")
    h.box("cantilever-floor", "cantilever", W_, (10, 13.6), (5.75, 6.35), (-4.1, 4.1))
    h.box("terrace-deck", "house", W_, (-9.6, -6), (5.95, 6.4), (-4.1, 4.1), region="roof")
    h.mat("court-surface")
    h.box("roof-court", "house", W_, (-5.6, 10), (9.05, 9.5), (-4.1, 4.1), region="roof")
    h.box("cantilever-roof-court", "cantilever", W_, (10, 13.6), (9.05, 9.5), (-4.1, 4.1), region="roof")
    h.mat("mineral-wool")
    h.face("cantilever-soffit-shadow", "cantilever", K_, "U", 5.75, [(10, -4.5), (14, -4.5), (14, 4.5), (10, 4.5)])
    h.mat("cladding")
    if not sign:
        h.face("cantilever-shadow-on-wall", "house", K_, "E", 10, [(-4.5, 5.75), (4.5, 5.75), (4.5, 5.42), (-4.1, 5.42), (-4.5, 5.7)])
    h.face("shade-wall-west", "house", L_, "N", 4.5, [(-10, 0), (10, 0), (10, 9.8), (-6, 9.8), (-6, 6.55), (-10, 6.55)], west)
    h.face("shade-cantilever-west", "cantilever", L_, "N", 4.5, bridge_wall, bridge)
    h.face("shade-wall-north", "house", L_, "E", 10, [(-4.5, 0), (4.5, 0), (4.5, 5.75), (-4.5, 5.75)], north, d2=False)
    h.face("shade-cantilever-front", "cantilever", L_, "E", 14, [(-4.5, 5.75), (4.5, 5.75), (4.5, 9.8), (-4.5, 9.8)], [hole((-4.1, 4.1), (6.35, 9.05))], d2=False)
    if not sign:
        h.mat("court-surface")
        h.face("parapet-shadow-roof", "house", K_, "T", 9.5, [(-5.6, -4.1), (10, -4.1), (10, -3.8), (-5.3, -3.8), (-5.3, 3.8), (-5.6, 4.1)])
        h.face("parapet-shadow-cantilever", "cantilever", K_, "T", 9.5, [(10, -4.1), (13.6, -4.1), (13.3, -3.8), (10, -3.8)])
    if rich:
        h.face("parapet-shadow-terrace", "house", K_, "T", 6.4, [(-9.6, -4.1), (-6, -4.1), (-6, -3.8), (-9.3, -3.8), (-9.3, 3.8), (-9.6, 4.1)])

    h.mat("glass")
    h.pane("living-fixed", "house", "S", (-7.5, -5.55), (0.15, 2.45), (-4.4, -4.36), gap, "aluminium")
    h.pane("sliding-door-glass", "sliding-door", "S", (-5.65, -3.7), (0.15, 2.45), (-4.33, -4.29), gap, "aluminium")
    h.pane("east-kitchen", "house", "S", (1.2, 3.6), (1.05, 2.35), (-4.4, -4.36), gap, "aluminium")
    h.pane("east-bed-1", "house", "S", (-8.6, -6.2), (4.15, 5.65), (-4.4, -4.36), gap, "aluminium")
    h.pane("east-bed-2", "house", "S", (-0.4, 2.0), (4.15, 5.65), (-4.4, -4.36), gap, "aluminium")
    h.pane("east-bath", "house", "S", (3.8, 5.2), (4.15, 5.65), (-4.4, -4.36), small, "aluminium")
    h.pane("east-guest", "house", "S", (7.0, 8.6), (4.15, 5.65), (-4.4, -4.36), small, "aluminium")
    h.pane("west-living", "house", "N", (-8.8, -6.6), (0.65, 2.45), (4.36, 4.4), gap, "aluminium")
    h.pane("west-stair-slit", "house", "N", (-3.75, -2.65), (1.2, 5.2), (4.36, 4.4), gap, "aluminium")
    h.pane("west-kitchen", "house", "N", (1.0, 2.6), (1.05, 2.35), (4.36, 4.4), small, "aluminium")
    h.pane("west-hall", "house", "N", (6.8, 8.6), (1.05, 2.35), (4.36, 4.4), small, "aluminium")
    h.pane("west-bed-1", "house", "N", (-8.8, -6.8), (4.15, 5.65), (4.36, 4.4), small, "aluminium")
    h.pane("west-bed-2", "house", "N", (1.0, 3.4), (4.15, 5.65), (4.36, 4.4), gap, "aluminium")
    h.pane("west-top-stair", "house", "N", (-3.75, -2.65), (7.15, 8.65), (4.36, 4.4), small, "aluminium")
    h.pane("garden-front", "house", "W", (-3.7, 3.7), (0.15, 2.6), (-9.9, -9.86), gap, "aluminium")
    h.pane("garden-bed-1", "house", "W", (-3.4, -1.0), (4.15, 5.65), (-9.9, -9.86), gap, "aluminium")
    h.pane("garden-bed-2", "house", "W", (1.0, 3.4), (4.15, 5.65), (-9.9, -9.86), gap, "aluminium")
    h.pane("terrace-door", "house", "W", (-3.6, 1.5), (6.4, 8.75), (-5.9, -5.86), gap, "aluminium")
    h.pane("street-first", "house", "E", (-3.5, -0.5), (4.15, 5.35), (9.86, 9.9), gap, "aluminium")
    h.pane("loggia-glass", "cantilever", "E", (-4.1, 4.1), (6.35, 9.05), (11.94, 11.99))
    if sign:
        large = lambda x: hole((x[0] - 0.2, x[1] + 0.2), (band[0] - 0.15, band[1] + 0.15))
        for i, x in enumerate(tiny_e[:5:2]):
            h.face(f"tiny-east-{i + 1}", "house", K_, "S", -4.5, large(x))
        for i, x in enumerate(tiny_w[:3:2]):
            h.face(f"tiny-west-{i + 1}", "house", K_, "N", 4.5, large(x))
        for i, x in enumerate(tiny_c[1::2]):
            h.face(f"tiny-cantilever-east-{i + 1}", "cantilever", W_, "S", -4.5, large(x))
            h.face(f"tiny-cantilever-west-{i + 1}", "cantilever", W_, "N", 4.5, large(x))
    if not sign:
        h.pane("east-wc", "house", "S", (-3.6, -2.4), (4.75, 5.65), (-4.4, -4.36), small, "aluminium")
        h.pane("west-bath", "house", "N", (7.2, 8.4), (4.75, 5.65), (4.36, 4.4), small, "aluminium")
        h.pane("street-clerestory", "house", "E", (-3.6, -0.6), (1.95, 2.5), (9.86, 9.9), small, "aluminium")
        h.pane("street-first-small", "house", "E", (1.6, 3.2), (4.75, 5.35), (9.86, 9.9), small, "aluminium")
        for i, x in enumerate(tiny_e):
            h.pane(f"tiny-east-{i + 1}", "house", "S", x, band, (-4.4, -4.36), small, "aluminium")
        for i, x in enumerate(tiny_w):
            h.pane(f"tiny-west-{i + 1}", "house", "N", x, band, (4.36, 4.4), small, "aluminium")
        for i, x in enumerate(tiny_c):
            h.pane(f"tiny-cantilever-east-{i + 1}", "cantilever", "S", x, band, (-4.4, -4.36), 0.06, "aluminium")
            h.pane(f"tiny-cantilever-west-{i + 1}", "cantilever", "N", x, band, (4.36, 4.4), 0.06, "aluminium")
    h.mat("door")
    h.box("front-door", "house", W_, (9.86, 9.94), (0.15, 2.4), (1.5, 2.6), role="detail")
    if fine:
        h.face("front-door-handle", "house", K_, "E", 9.94, K([(1.68, 1.1), (1.66, 1.25), (1.68, 1.4)], 0.035).points)
    h.mat("glass")
    if not sign:
        h.glint("living-fixed-glint-1", "house", "S", -4.4 - proud, -7.1, (0.15 + gap, 2.45 - gap), 0.22, 0.7)
        h.glint("loggia-glint-1", "cantilever", "E", 11.99, -2.9, (6.35, 9.05), 0.3, 0.9)
    if rich:
        h.glint("east-bed-2-glint-1", "house", "S", -4.4 - proud, 0.0, (4.15 + gap, 5.65 - gap), 0.2, 0.5)
        h.glint("east-bed-1-glint-1", "house", "S", -4.4 - proud, -8.2, (4.15 + gap, 5.65 - gap), 0.2, 0.5)
        h.glint("sliding-door-glint-1", "sliding-door", "S", -4.33 - proud, -5.2, (0.15 + gap, 2.45 - gap), 0.2, 0.7)
        h.glint("loggia-glint-2", "cantilever", "E", 11.99, 1.2, (6.35, 9.05), 0.24, 0.9)
        h.glint("street-first-glint-1", "house", "E", 9.9 + proud, -3.0, (4.15 + gap, 5.35 - gap), 0.2, 0.4)
    if fine:
        h.glint("living-fixed-glint-2", "house", "S", -4.41, -6.75, (0.15 + gap, 2.45 - gap), 0.08, 0.7)
        h.glint("east-kitchen-glint-1", "house", "S", -4.41, 1.6, (1.05 + gap, 2.35 - gap), 0.18, 0.45)
        h.glint("loggia-glint-3", "cantilever", "E", 11.99, -2.45, (6.35, 9.05), 0.1, 0.9)
        h.glint("loggia-glint-4", "cantilever", "E", 11.99, 1.6, (6.35, 9.05), 0.08, 0.9)

    if not sign:
        h.mat("glass")
        h.box("loggia-railing", "cantilever", L_, (13.8, 13.82), (6.35, 7.4), (-4.1, 4.1), role="glazing", flags=("sheet",))
        h.box("terrace-railing-south", "house", L_, (-9.81, -9.79), (6.55, 7.45), (-4.31, 4.31), role="glazing", flags=("sheet",))
        h.box("terrace-railing-east", "house", L_, (-9.79, -6), (6.55, 7.45), (-4.31, -4.29), role="glazing", flags=("sheet",))
        h.box("terrace-railing-west", "house", L_, (-9.79, -6), (6.55, 7.45), (4.29, 4.31), role="glazing", flags=("sheet",))
        h.mat("concrete")
        h.box("stair-hatch-upstand", "house", W_, (-4.62, -1.04), (9.5, 9.8), (1.88, 4.1))
        h.mat("glass")
        h.box("stair-hatch-glass", "house", K_, (-4.62, -1.04), (9.8, 9.85), (1.88, 4.2), role="glazing")
        h.mat("casing")
        h.box("heat-pump-unit", "house", K_, (-3.3, -2.2), (9.5, 10.45), (-3.6, -3.1))
    if fine:
        h.glint("stair-hatch-glint", "house", "T", 9.85, -4.3, (1.88, 4.2), 0.3, 0.6)
        h.face("heat-pump-grille", "house", W_, "S", -3.6, [(-3.15, 9.72), (-2.35, 9.72), (-2.35, 9.8), (-3.15, 9.8)])

    h.mat("court-surface")
    if not sign:
        h.face("court-outline", "court-fence", K_, "T", 9.5, hole((-0.1, 13.1), (-3.5, 3.5)), [hole((0.0, 13.0), (-3.4, 3.4))])
        h.face("court-centre-line", "court-fence", K_, "T", 9.5, hole((6.45, 6.55), (-3.4, 3.4)), bias=0.002)
    if rich:
        ring = lambda r: [(6.5 + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in range(0, 360, 20)]
        h.face("court-centre-circle", "court-fence", K_, "T", 9.5, ring(1.25), [ring(1.15)], bias=0.004)
        h.face("court-key", "court-fence", K_, "T", 9.5, [(0.0, -1.25), (2.6, -1.25), (2.6, 1.25), (0.0, 1.25), (0.0, 1.15), (2.5, 1.15), (2.5, -1.15), (0.0, -1.15)], bias=0.006)
    h.mat("pipe-steel")
    if rich:
        h.prism("court-hoop-post", "house", K_, "side", [(-0.5, 9.5), (-0.38, 9.5), (-0.38, 12.43), (0.3, 12.43), (0.3, 12.55), (-0.5, 12.55)], (-0.06, 0.06), role="detail")
        h.box("court-hoop-ring", "house", K_, (0.34, 0.95), (12.53, 12.56), (-0.235, 0.235), role="detail")
        h.mat("glass")
        h.box("court-hoop-backboard", "house", W_, (0.3, 0.34), (12.25, 13.15), (-0.6, 0.6), role="detail")

    h.mat("net")
    rise = [0.0, 0.9787, 1.8647, 2.6097, 3.173, 3.5238, 3.6428, 3.5238, 3.173, 2.6097, 1.8647, 0.9787, 0.0]
    span = [-4.3, -4.0162, -3.513, -2.8178, -1.9687, -1.012, 0.0, 1.012, 1.9687, 2.8178, 3.513, 4.0162, 4.3]
    vault = [(z, 9.8 + y) for z, y in zip(span, rise)]
    inner = [(z * 0.995, 9.8 + y * 0.995) for z, y in zip(span, rise)][::-1]
    if fine:
        for i in (1, 2, 3, 4, 5, 7, 8, 9, 10, 11):
            h.pipe(f"court-net-cord-{i}", "court-fence", K_, [(-0.75, vault[i][1], vault[i][0]), (13.75, vault[i][1], vault[i][0])], 0.012, role="detail", views="ep" if i < 6 else "p")
        for i, z in enumerate((-3.44, -2.58, -1.72, -0.86, 0.0, 0.86, 1.72, 2.58, 3.44)):
            top = 9.8 + 3.6428 * math.sqrt(1 - (z / 4.3) ** 2) - 0.03
            h.pipe(f"court-net-gable-south-cord-{i + 1}", "court-fence", K_, [(-0.75, 9.8, z), (-0.75, top, z)], 0.012, role="detail", views="")
            h.pipe(f"court-net-gable-north-cord-{i + 1}", "court-fence", K_, [(13.75, 9.8, z), (13.75, top, z)], 0.012, role="detail", views="f")
    else:
        h.prism("court-net-vault", "court-fence", L_, "front", vault + inner, (-0.75, 13.75), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-south", "court-fence", L_, "front", vault, (-0.76, -0.74), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-north", "court-fence", L_, "front", vault, (13.74, 13.76), role="texture", views="", flags=("sheet",))
        h.flat("elevation", "court-net-vault", "court-fence", L_, -4.3, [hole((-0.75, 13.75), (9.8, 13.4428))])
        h.flat("front", "court-net-gable-south", "court-fence", L_, -0.75, [vault])
    h.mat("pipe-steel")
    ink = K_ if sign else D_
    r = 0.0571
    arches = [-0.75, 1.667, 4.083, 6.5, 8.917, 11.333, 13.75]
    for i, x in enumerate(arches):
        if sign and i % 2:
            continue
        h.pipe(f"court-pipe-{i + 1}", "court-fence", ink, [(x, y, z) for z, y in vault], r, views="fp" if i == 6 else "p")
        h.flat("elevation", f"court-pipe-{i + 1}", "court-fence", ink, 4.3 + r, [hole((x - r, x + r), (9.8, 13.4999))], "body")
    if rich:
        h.pipe("court-purlin-ridge", "court-fence", ink, [(-0.75, 13.4428, 0.0), (13.75, 13.4428, 0.0)], 0.031)
        h.pipe("court-purlin-east", "court-fence", ink, [(-0.75, 12.2464, -3.0), (13.75, 12.2464, -3.0)], 0.031)
        h.pipe("court-purlin-west", "court-fence", ink, [(-0.75, 12.2464, 3.0), (13.75, 12.2464, 3.0)], 0.031)


draw, model = sheet(build, SLUG)
