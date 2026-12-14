"""⚽️ Corner football house in manga ink: a long white tube with two rows of tiny black windows lying on a short ground floor, flying 8 m towards the slanted street corner with a black loggia front behind glass railings, the football pitch on its roof with black lines under seven arches in 50 % tone and a net of black cords, spiral stair, swing, pool and a black street with white dashes."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "corner-football-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the corner football house: every wall, pane, shadow plane, glint, pitch line, arch, cord and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Eck-Fußball-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Spielfeldlinie, jeder Bogen, jede Schnur und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan with the front slanted by 15° to the street corner, levels, openings, the cantilever of 8 m and the overhang of 3 m, pitch, arches of 114 mm pipe, spiral stair, pool, annex and swing as measured on the realistic house of the same scale.", "Grundriss mit der um 15° zur Straßenecke geschrägten Front, Höhen, Öffnungen, die Auskragung von 8 m und der Überstand von 3 m, Spielfeld, Bögen aus 114-mm-Rohr, Wendeltreppe, Becken, Anbau und Schaukel wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("A long white tube with a firm contour on a short ground floor: two rows of tiny black windows in white frames along both long walls, the slanted loggia front of black glass with white mullions and diagonal glints behind 20 % glass railings, spot-black soffits under cantilever and overhang, the pitch white with black lines, seven arches, ridge, purlins, spiral column and hoop as the only 50 % tone, the net as thin black cords, white goals, black pool water with white zigzag ripples, the swing on its bone, white ground over black soil, the street black with white dashes.", "Eine lange weiße Röhre mit fester Kontur auf kurzem Erdgeschoss: zwei Reihen winziger schwarzer Fenster in weißen Rahmen an beiden Längswänden, die schräge Loggiafront aus schwarzem Glas mit weißen Pfosten und diagonalem Glanz hinter Glasgeländern in 20 %, flächenschwarze Untersichten unter Auskragung und Überstand, das Spielfeld weiß mit schwarzen Linien, sieben Bögen, First, Pfetten, Wendeltreppensäule und Reif als einziger 50-%-Raster, das Netz als dünne schwarze Schnüre, weiße Tore, schwarzes Beckenwasser mit weißen Zickzackwellen, die Schaukel an ihrem Knochen, weißer Boden über schwarzem Erdreich, die Straße schwarz mit weißen Strichen."), PROPORTION, ("Each straight wall is one white slab with its openings; the slanted walls are white slabs with the panes as black plates in front; the stair treads are white wedges.", "Jede gerade Wand ist eine weiße Scheibe mit ihren Öffnungen; die schrägen Wände sind weiße Scheiben mit den Gläsern als schwarze Platten davor; die Treppenstufen sind weiße Keile."), ("Interior walls and stair, wall and roof layers, foundations, heat pump, light channel, swing hangers.", "Innenwände und Innentreppe, Wand- und Dachschichten, Fundamente, Wärmepumpe, Lichtkanal, Schaukelhaken.")),
    "100": (("The same house bolder: all windows kept as black squares, frames only on the large panes, one glint per large pane, wider pitch lines, five stair treads, two ripples, the net still as cords.", "Dasselbe Haus kräftiger: alle Fenster bleiben als schwarze Quadrate, Rahmen nur an den großen Scheiben, ein Glanz je großer Scheibe, breitere Spielfeldlinien, fünf Treppenstufen, zwei Wellen, das Netz weiterhin als Schnüre."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, frames of the small panes, penalty areas' detail, small glints.", "Innenausbau, Rahmen der kleinen Scheiben, Details der Strafräume, kleine Glanzlichter.")),
    "200": (("The massing: white tube with the two rows of tiny windows as black squares, black loggia front in two panes, black soffits, pitch with outline, halfway line and circle, arches of nine sections with ridge and purlins in 50 % tone, the net a 20 % screentone, goals, spiral column and hoop, one ripple.", "Die Baumasse: weiße Röhre mit den zwei Reihen winziger Fenster als schwarze Quadrate, schwarze Loggiafront in zwei Scheiben, schwarze Untersichten, Spielfeld mit Umriss, Mittellinie und Kreis, Bögen aus neun Schnitten mit First und Pfetten im 50-%-Raster, das Netz ein 20-%-Raster, Tore, Wendeltreppensäule und Reif, eine Welle."), PROPORTION, ("Panes fill their openings; the net is one toned vault.", "Scheiben füllen ihre Öffnungen; das Netz ist ein gerastertes Gewölbe."), ("Frames, glints, stair treads, penalty areas, street dashes on the slanted street.", "Rahmen, Glanzlichter, Treppenstufen, Strafräume, Striche der schrägen Straße.")),
    "500": (("The sign: a long white bar on a black base band flying over the slanted corner, the two aligned rows of tiny windows as every third window, enlarged and at the same positions in both rows, black loggia front, black soffits, the pitch with outline and halfway line, four black arches under a 20 % net, black pool, lawn in 20 % screentone, black street.", "Das Zeichen: ein langer weißer Balken auf schwarzem Sockelband, über die schräge Ecke fliegend, die zwei fluchtenden Reihen winziger Fenster als jedes dritte Fenster, vergrößert und in beiden Reihen an denselben Stellen, schwarze Loggiafront, schwarze Untersichten, das Spielfeld mit Umriss und Mittellinie, vier schwarze Bögen unter einem 20-%-Netz, schwarzes Becken, Rasen im 20-%-Raster, schwarze Straße."), PROPORTION, ("Walls carry only the large openings; the lawn joins the black base band in the elevations.", "Wände tragen nur die großen Öffnungen; der Rasen geht in den Ansichten im schwarzen Sockelband auf."), ("Tiny windows, glints, ripples, goals, spiral stair, purlins, street dashes.", "Winzige Fenster, Glanzlichter, Wellen, Tore, Wendeltreppe, Pfetten, Straßenstriche.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints and ripples 5 mm proud, 20 % plates on the north-east faces, black plates for soffits, pitch lines, cast shadows and street dashes, arches, ridge, purlins, spiral column and hoop as 50 % tone lofts, the net ten cords of 24 mm along the vault and nine in the street gable, the swing and the sliding pane on their bones.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter und Wellen 5 mm vorstehend, 20-%-Platten auf den Nordostflächen, schwarze Platten für Untersichten, Spielfeldlinien, Schlagschatten und Straßenstriche, Bögen, First, Pfetten, Wendeltreppensäule und Reif als 50-%-Lofts, das Netz zehn Schnüre von 24 mm entlang des Gewölbes und neun im Straßengiebel, Schaukel und Schiebescheibe an ihren Knochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs, panes, arches and cords, five treads, fewer glints, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben, Gläser, Bögen und Schnüre, fünf Stufen, weniger Glanzlichter, Platten 8 mm vorstehend."), PROPORTION, ("Tiny windows are black plates in their openings.", "Winzige Fenster sind schwarze Platten in ihren Öffnungen."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, arches of nine sections, the net a thin 20 % vault with two gables, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Bögen aus neun Schnitten, das Netz ein dünnes 20-%-Gewölbe mit zwei Giebeln, Platten 15 mm vorstehend."), PROPORTION, ("One shadow plate under the cantilever.", "Eine Schattenplatte unter der Auskragung."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white wall plates with the large black panes, black soffits, four black arches under the 20 % net vault, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: weiße Wandscheiben mit den großen schwarzen Scheiben, schwarze Untersichten, vier schwarze Bögen unter dem 20-%-Netzgewölbe, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    frame = "aluminium"
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    skew = lambda a, z: round(a - 0.26795 * z, 4)
    slant = lambda a, b, z: [(skew(b, z[0]), z[0]), (skew(b, z[1]), z[1]), (skew(a, z[1]), z[1]), (skew(a, z[0]), z[0])]
    def skewed(id, ink, a, b, z, y, role, lift):
        h.prism(id, "house", ink, "top", slant(a, b, z), y, role=role, views="p")
        h.prism(id, "house", ink, "top", slant(a, b, z), y, role=role, views="f", d3=False, bias=lift)

    rows = [(4.4, 4.8), (5.3, 5.7)]
    west_x = [(round(1.6 + 1.2 * i, 1), round(2.0 + 1.2 * i, 1)) for i in range(20)]
    east_x = west_x[:16]

    h.mat("soil")
    h.prism("terrain-soil", "site", K_, "top", [(-9, -17.1), (40.569, -17.1), (30.735, 19.6), (-9, 19.6)], (-3, -0.3), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-9, 40.569), (-3, 0), (-17.1, 19.6), views="ef", d3=False)
    h.mat("paving")
    h.prism("terrain-street", "site", K_, "top", [(-9, -17.1), (40.569, -17.1), (30.735, 19.6), (27.112, 19.6), (36.008, -13.6), (-9, -13.6)], (-0.3, -0.12), role3="ground")
    if not sign:
        for i, x in enumerate((-6.5, 0.5, 7.5, 14.5, 21.5, 28.5) if rich else (-4.0, 10.0, 24.0)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", -0.12, hole((x, x + (2.4 if rich else 4.0)), (-15.45, -15.25) if rich else (-15.55, -15.15)), role3="ground")
    if rich:
        for i, z in enumerate((-8.0, -1.0, 6.0, 13.0)):
            h.face(f"street-dash-corner-{i + 1}", "site", W_, "T", -0.12, slant(34.08, 34.28, (z, z + 2.4)), role3="ground")
    h.mat("lawn")
    h.prism("terrain-lawn", "site", L_ if sign else W_, "top", [(-9, -13.6), (36.008, -13.6), (34.245, -7.6), (20.4, -7.6), (17.828, 2.0), (31.672, 2.0), (27.112, 19.6), (-9, 19.6)], (-0.3, 0), [hole((4.3, 8.7), (8.8, 11.6))], role3="ground", views="p" if sign else "efp")
    h.mat("gravel")
    h.prism("terrain-forecourt", "site", W_, "top", [(20.4, -7.6), (34.245, -7.6), (31.672, 2.0), (17.828, 2.0)], (-0.3, 0), role3="ground", views="p" if sign else "efp")
    h.face("cast-shadow-cantilever", "site", K_, "T", 0.0, [(20.4, -7.6), (28.4, -7.6), (29.6, -6.4), (25.527, 8.8), (16.327, 8.8), (16.327, 7.6)], role3="ground")
    h.mat("lawn")
    h.face("cast-shadow-annex", "site", K_, "T", 0.0, [(9.6, 11.6), (10.8, 12.8), (17.527, 12.8), (17.527, 8.8), (16.327, 8.8), (16.327, 11.6)], role3="ground")
    if rich:
        tufts = [(-6.4, -10.8, 0.2), (12.2, -11.4, 0.18), (-5.3, 3.4, 0.22), (22.6, 15.2, 0.16), (-2.2, 16.8, 0.18), (13.4, 16.1, 0.2), (27.3, -10.6, 0.16), (-7.1, 10.9, 0.2)]
        for i, (x, z, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("pool-shell", "site", W_, "top", hole((4.3, 8.7), (8.8, 11.6)), (-1.45, 0), [hole((4.5, 8.5), (9.0, 11.4))])
    h.box("pool-floor", "site", W_, (4.3, 8.7), (-1.65, -1.45), (8.8, 11.6), views="")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (4.5, 8.5), (-1.45, -0.1), (9.0, 11.4), role="glazing")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    ripples = [(5.0, 9.8, 5, 0.08), (5.9, 10.7, 4, 0.09)]
    for i, (x, z, n, w) in enumerate(ripples[: 2 if rich else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.1, zig(x, z, n, w if fine else 0.13 if mid else 0.2))

    h.mat("render")
    gf_west = [hole((4.3, 6.7), (1.05, 2.45)), hole((14.35, 16.75), (1.05, 2.45))] + ([] if sign else [hole((8.35, 9.15), (1.75, 2.35))])
    gf_north = [hole((1.2, 6.2), (0.15, 2.55))] + ([] if sign else [hole((-6.3, -4.3), (1.05, 2.45)), hole((-2.4, -1.4), (0.15, 2.35))])
    annex_north = [] if sign else [hole((8.4, 9.4), (1.05, 2.45)), hole((9.7, 10.7), (0.15, 2.35))]
    annex_south = [] if sign else [hole((8.8, 10.0), (1.05, 2.45))]
    annex_east = [] if sign else [hole((11.8, 14.8), (1.95, 2.55))]
    us_west = [] if sign else [hole(x, y) for y in rows for x in west_x]
    us_east = [] if sign else [hole(x, y) for y in rows for x in east_x]
    us_north = [hole((-6.6, -3.3), (3.4, 6.0)), hole((1.2, 6.2), (3.4, 6.0))] + ([] if sign else [hole((-2.2, -0.5), (3.4, 6.0))])
    h.prism("wall-gf-west", "house", W_, "side", hole((3, 20.29), (-0.3, 2.95)), (-7.6, -7.2), gf_west)
    h.prism("wall-gf-north", "house", W_, "front", hole((-7.2, 7.2), (-0.3, 2.95)), (3, 3.4), gf_north)
    h.prism("wall-gf-east", "house", W_, "side", hole((3, 9.6), (-0.3, 2.95)), (7.2, 7.6), [hole((3.9, 8.9), (0.15, 2.55))])
    h.prism("wall-gf-south", "house", W_, "top", slant(17.9495, 18.3635, (-7.6, 7.6)), (-0.3, 2.95), views="fp")
    h.prism("wall-annex-south", "house", W_, "front", hole((7.6, 11.6), (-0.3, 3.7)), (15.927, 16.327), annex_south)
    h.prism("wall-annex-east", "house", W_, "side", hole((9.6, 15.927), (-0.3, 3.7)), (11.2, 11.6), annex_east)
    h.prism("wall-annex-north", "house", W_, "front", hole((7.6, 11.6), (-0.3, 3.7)), (9.6, 10.0), annex_north)
    h.mat("roof-gravel")
    h.box("annex-roof", "house", W_, (10.0, 15.927), (2.95, 3.4), (7.6, 11.2))
    h.mat("render")
    h.prism("wall-us-west", "house", W_, "side", hole((0, 28.293), (2.75, 7.85)), (-7.6, -7.2), us_west)
    h.prism("wall-us-east", "house", W_, "side", hole((0, 24.327), (2.75, 7.85)), (7.2, 7.6), us_east)
    h.prism("wall-us-north", "house", W_, "front", hole((-7.2, 7.2), (2.75, 7.85)), (0, 0.4), us_north)
    h.mat("concrete")
    h.prism("us-floor", "house", W_, "top", [(0.4, -7.2), (28.293, -7.2), (24.434, 7.2), (0.4, 7.2)], (2.75, 3.4))
    well = [(round(26.05 + 1.19 * math.cos(math.radians(30 * i)), 3), round(-5.6 + 1.19 * math.sin(math.radians(30 * i)), 3)) for i in range(12)]
    h.mat("roof-turf")
    h.prism("roof-pitch", "house", W_, "top", [(0.4, -7.2), (28.293, -7.2), (24.434, 7.2), (0.4, 7.2)], (6.2, 6.75), [] if sign else [well])
    h.box("loggia-fin", "house", W_, (23.16, 26.36), (3.4, 6.2), (-0.12, 0.12))
    h.face("cantilever-soffit-shadow", "house", K_, "U", 2.75, [(20.293, -7.2), (28.293, -7.2), (24.434, 7.2), (16.434, 7.2)])
    h.face("overhang-soffit-shadow", "house", K_, "U", 2.75, hole((0.4, 3.0), (-7.2, 7.2)))
    h.face("loggia-ceiling-shade", "house", K_, "U", 6.2, slant(23.1635, 26.3635, (-7.2, 7.2)), [] if sign else [well])
    h.face("shade-us-east", "house", L_, "N", 7.6, hole((0, 24.327), (2.75, 7.85)), us_east)
    h.face("shade-annex-east", "house", L_, "N", 11.6, hole((9.6, 15.927), (-0.3, 3.7)), annex_east)
    h.face("shade-annex-south", "house", L_, "E", 16.327, hole((7.6, 11.6), (-0.3, 3.7)), annex_south, d2=False)

    line = 0.12 if fine else 0.16 if mid else 0.24 if far else 0.5
    h.face("pitch-outline", "house", K_, "T", 6.75, hole((1.0, 22.2), (-6.4, 6.4)), [hole((1.0 + line, 22.2 - line), (-6.4 + line, 6.4 - line))])
    if sign:
        h.face("pitch-halfway", "house", K_, "T", 6.75, hole((11.6 - line / 2, 11.6 + line / 2), (-6.4 + line, 6.4 - line)))
    else:
        ring = lambda r: [(round(11.6 + r * math.sin(math.radians(22.5 * i)), 3), round(r * math.cos(math.radians(22.5 * i)), 3)) for i in range(16)]
        h.face("pitch-circle", "house", K_, "T", 6.75, ring(1.8), [ring(1.8 - line)])
        h.face("pitch-halfway-west", "house", K_, "T", 6.75, hole((11.6 - line / 2, 11.6 + line / 2), (-6.4 + line, -1.8)))
        h.face("pitch-halfway-centre", "house", K_, "T", 6.75, hole((11.6 - line / 2, 11.6 + line / 2), (-1.8 + line, 1.8 - line)))
        h.face("pitch-halfway-east", "house", K_, "T", 6.75, hole((11.6 - line / 2, 11.6 + line / 2), (1.8, 6.4 - line)))
    if rich:
        a, b = 1.0 + line, 22.2 - line
        h.face("pitch-area-north", "house", K_, "T", 6.75, [(a, -3.2), (3.6, -3.2), (3.6, 3.2), (a, 3.2), (a, 3.2 - line), (3.6 - line, 3.2 - line), (3.6 - line, -3.2 + line), (a, -3.2 + line)])
        h.face("pitch-area-south", "house", K_, "T", 6.75, [(b, -3.2), (b, -3.2 + line), (19.6 + line, -3.2 + line), (19.6 + line, 3.2 - line), (b, 3.2 - line), (b, 3.2), (19.6, 3.2), (19.6, -3.2)])

    h.mat("glass")
    h.pane("glass-gf-west-1", "house", "S", (4.3, 6.7), (1.05, 2.45), (-7.5, -7.46), gap, frame)
    h.pane("glass-gf-west-3", "house", "S", (14.35, 16.75), (1.05, 2.45), (-7.5, -7.46), gap, frame)
    h.pane("glass-gf-north-3", "house", "W", (1.2, 6.2), (0.15, 2.55), (3.1, 3.14), gap, frame)
    h.pane("glass-gf-east-fixed", "house", "N", (6.35, 8.9), (0.15, 2.55), (7.38, 7.44), gap, frame)
    h.pane("glass-gf-east-sliding", "sliding-door", "N", (3.9, 6.45), (0.15, 2.55), (7.44, 7.5), gap, frame)
    h.pane("glass-us-north-1", "house", "W", (-6.6, -3.3), (3.4, 6.0), (0.1, 0.14), gap, frame)
    h.pane("glass-us-north-3", "house", "W", (1.2, 6.2), (3.4, 6.0), (0.1, 0.14), gap, frame)
    skewed("glass-gf-south-2", K_, 18.3685, 18.3985, (1.2, 6.2), (0.15, 2.55), "glazing", 3.0)
    if rich:
        h.mat("aluminium")
        skewed("frame-us-front", W_, 23.0835, 23.1135, (-7.2, 7.2), (3.4, 6.2), "detail", -2.0)
        h.mat("glass")
        for i, z in enumerate(((-7.2, -4.84), (-4.84, -2.48), (-2.48, -0.12), (0.12, 2.48), (2.48, 4.84), (4.84, 7.2))):
            skewed(f"glass-us-front-{i + 1}", K_, 23.1135, 23.1635, (z[0] + gap, z[1] - gap), (3.4 + gap, 6.2 - gap), "glazing", 1.5)
    else:
        skewed("glass-us-front-1", K_, 23.1135, 23.1635, (-7.2, -0.12), (3.4, 6.2), "glazing", 1.5)
        skewed("glass-us-front-2", K_, 23.1135, 23.1635, (0.12, 7.2), (3.4, 6.2), "glazing", 1.5)
    if not sign:
        h.pane("glass-gf-west-2", "house", "S", (8.35, 9.15), (1.75, 2.35), (-7.5, -7.46), small, frame)
        h.pane("glass-gf-north-1", "house", "W", (-6.3, -4.3), (1.05, 2.45), (3.1, 3.14), small, frame)
        h.pane("glass-us-north-2", "house", "W", (-2.2, -0.5), (3.4, 6.0), (0.1, 0.14), small, frame)
        h.pane("glass-annex-south", "house", "E", (8.8, 10.0), (1.05, 2.45), (16.19, 16.23), small, frame)
        h.pane("glass-annex-east", "house", "N", (11.8, 14.8), (1.95, 2.55), (11.46, 11.5), small, frame)
        h.pane("glass-annex-north", "house", "W", (8.4, 9.4), (1.05, 2.45), (9.7, 9.74), small, frame)
        skewed("glass-gf-south-1", K_, 18.3685, 18.3985, (-0.7, -0.3), (0.15, 2.35), "glazing", 3.0)
        for r, y in enumerate(rows):
            for i, x in enumerate(west_x):
                h.pane(f"tiny-window-west-{r + 1}-{i + 1}", "house", "S", x, y, (-7.5, -7.46), small, frame)
            for i, x in enumerate(east_x):
                h.pane(f"tiny-window-east-{r + 1}-{i + 1}", "house", "N", x, y, (7.46, 7.5), small, frame)
    h.mat("glass")
    h.prism("rail-glass-roof", "house", L_, "top", slant(26.27, 26.3, (-7.2, 7.2)), (6.75, 7.85), role="glazing", flags=("sheet",))
    h.prism("rail-glass-loggia-west", "house", L_, "top", slant(26.27, 26.3, (-7.2, -0.12)), (3.4, 4.5), role="glazing", flags=("sheet",))
    h.prism("rail-glass-loggia-east", "house", L_, "top", slant(26.27, 26.3, (0.12, 7.2)), (3.4, 4.5), role="glazing", flags=("sheet",))
    h.mat("timber")
    skewed("door-gf-south", W_, 18.3685, 18.3985, (-1.95, -0.85), (0.15, 2.35), "detail", 3.0)
    h.box("door-gf-north", "house", W_, (3.06, 3.14), (0.15, 2.35), (-2.4, -1.4), role="detail")
    if not sign:
        h.box("door-annex-north", "house", W_, (9.66, 9.74), (0.15, 2.35), (9.7, 10.7), role="detail")
    h.mat("glass")
    if not sign:
        h.glint("gf-west-3-glint-1", "house", "S", -7.5 - proud, 14.9, (1.05 + gap, 2.45 - gap), 0.2, 0.45)
        h.glint("us-north-3-glint-1", "house", "W", 0.1 - proud, 2.2, (3.4 + gap, 6.0 - gap), 0.26, 0.8)
        h.flat("front", "us-front-glint-1", "house", W_, 27.9, [[(-5.9, 4.5), (-5.5, 4.5), (-4.95, 6.2 - gap), (-5.35, 6.2 - gap)]])
        h.flat("front", "us-front-glint-2", "house", W_, 27.9, [[(2.9, 4.5), (3.3, 4.5), (3.85, 6.2 - gap), (3.45, 6.2 - gap)]])
    if rich:
        h.glint("gf-west-1-glint-1", "house", "S", -7.5 - proud, 4.8, (1.05 + gap, 2.45 - gap), 0.2, 0.45)
        h.glint("us-north-1-glint-1", "house", "W", 0.1 - proud, -6.0, (3.4 + gap, 6.0 - gap), 0.24, 0.8)
        h.glint("gf-north-3-glint-1", "house", "W", 3.1 - proud, 2.0, (0.15 + gap, 2.55 - gap), 0.24, 0.75)
        h.glint("gf-east-glint-1", "house", "N", 7.44 + proud, 7.0, (0.15 + gap, 2.55 - gap), 0.22, 0.75)
    if fine:
        h.glint("us-north-3-glint-2", "house", "W", 0.09, 2.62, (3.4 + gap, 6.0 - gap), 0.08, 0.8)
        h.flat("front", "us-front-glint-3", "house", W_, 27.9, [[(-5.3, 4.5), (-5.18, 4.5), (-4.63, 6.2 - gap), (-4.75, 6.2 - gap)]])
        h.flat("front", "us-front-glint-4", "house", W_, 27.9, [[(3.5, 4.5), (3.62, 4.5), (4.17, 6.2 - gap), (4.05, 6.2 - gap)]])

    h.mat("steel-turquoise")
    ink = K_ if sign else D_
    r = 0.057
    half = [(-7.4, 7.85), (-7.25, 8.6), (-6.75, 9.3), (-5.9, 9.87), (-4.7, 10.3), (-3.2, 10.55), (-1.6, 10.66)] if rich else [(-7.4, 7.85), (-7.0, 9.0), (-5.9, 9.87), (-3.0, 10.57)]
    vault = half + [(0.0, 10.693)] + [(-z, y) for z, y in half[::-1]]
    ribs = [0.2, 3.967, 7.733, 11.5, 15.267, 19.033, 22.8]
    for i, x in enumerate(ribs if not sign else ribs[::2]):
        h.pipe(f"fence-pipe-{i + 1}", "house", ink, [(x, y, z) for z, y in vault], r, views="fp" if x == 22.8 else "p")
        h.flat("elevation", f"fence-pipe-{i + 1}", "house", ink, 7.4 + r, [hole((x - r, x + r), (7.85, 10.75))], "body")
    h.pipe("fence-ridge", "house", ink, [(0.2, 10.693, 0.0), (22.8, 10.693, 0.0)], r)
    if not sign:
        h.pipe("fence-purlin-west", "house", ink, [(0.2, 9.87, -5.9), (22.8, 9.87, -5.9)], r)
        h.pipe("fence-purlin-east", "house", ink, [(0.2, 9.87, 5.9), (22.8, 9.87, 5.9)], r, views="p")
        h.pipe("spiral-column", "house", ink, [(26.05, 3.4, -5.6), (26.05, 7.2, -5.6), (26.12, 7.44, -5.625), (26.33, 7.62, -5.7), (26.7, 7.75, -5.84), (27.225, 7.8, -6.027)], 0.084)
        loop = [(round(26.05 + 1.245 * math.cos(math.radians(a)), 3), round(-5.6 + 1.245 * math.sin(math.radians(a)), 3)) for a in range(-20, 311, 30 if rich else 55)]
        h.pipe("spiral-guard-hoop", "house", ink, [(x, 7.8, z) for x, z in loop], 0.03, role="detail")
    if rich:
        for i, (x, z) in enumerate(loop[1::3]):
            h.pipe(f"spiral-guard-post-{i + 1}", "house", ink, [(x, 6.75, z), (x, 7.8, z)], 0.03, role="detail")
        h.mat("timber")
        for i in range(0, 9, 1 if fine else 2):
            a0, a1, top = math.radians(40 * i + 20), math.radians(40 * i + 52), round(3.735 + 0.335 * i, 3)
            wedge = [(26.05, -5.6), (round(26.05 + 1.1 * math.cos(a0), 3), round(-5.6 + 1.1 * math.sin(a0), 3)), (round(26.05 + 1.1 * math.cos(a1), 3), round(-5.6 + 1.1 * math.sin(a1), 3))]
            h.prism(f"spiral-tread-{i + 1}", "house", W_, "top", wedge, (top - 0.06, top), role="detail")

    h.mat("net")
    if rich:
        for i in (1, 2, 4, 5, 6, 8, 9, 10, 12, 13):
            h.pipe(f"fence-net-cord-{i}", "house", K_, [(0.2, vault[i][1], vault[i][0]), (22.8, vault[i][1], vault[i][0])], 0.012, role="detail", views="ep" if i < 7 else "p")
        for i, (z, top) in enumerate(((-6.0, 9.79), (-4.5, 10.32), (-3.0, 10.55), (-1.5, 10.65), (0.0, 10.68), (1.5, 10.65), (3.0, 10.55), (4.5, 10.32), (6.0, 9.79))):
            h.pipe(f"fence-net-gable-south-cord-{i + 1}", "house", K_, [(22.8, 6.75, z), (22.8, top, z)], 0.012, role="detail", views="f")
            if fine:
                h.pipe(f"fence-net-gable-north-cord-{i + 1}", "house", K_, [(0.2, 6.75, z), (0.2, top, z)], 0.012, role="detail", views="")
    else:
        inner = [(round(z * 0.9985, 4), round(y - 0.01, 4)) for z, y in vault[::-1]]
        h.prism("fence-net-vault", "house", L_, "front", vault + inner, (0.2, 22.8), role="texture", views="", flags=("sheet",))
        h.prism("fence-net-gable-north", "house", L_, "front", vault, (0.19, 0.21), role="texture", views="", flags=("sheet",))
        h.prism("fence-net-gable-south", "house", L_, "front", vault, (22.79, 22.81), role="texture", views="", flags=("sheet",))
        h.flat("elevation", "fence-net-vault", "house", L_, -7.4, [hole((0.2, 22.8), (7.85, 10.693))])
        h.flat("front", "fence-net-gable-north", "house", L_, 0.2, [vault])
    if not sign:
        h.mat("steel-white")
        for name, x in (("north", 1.6), ("south", 21.6)):
            h.pipe(f"goal-{name}-post-west", "house", W_, [(x, 6.75, -1.5), (x, 8.75, -1.5)], 0.04, role="detail")
            h.pipe(f"goal-{name}-post-east", "house", W_, [(x, 6.75, 1.5), (x, 8.75, 1.5)], 0.04, role="detail", views="fp")
            h.pipe(f"goal-{name}-crossbar", "house", W_, [(x, 8.71, -1.54), (x, 8.71, 1.54)], 0.04, role="detail")

    h.mat("rope")
    h.member("swing-rope-west", "swing-seat", K_, (0.03, 0, -0.22), (2.25, 0, -0.22), 0.016)
    if not sign:
        h.member("swing-rope-east", "swing-seat", K_, (0.03, 0, 0.22), (2.25, 0, 0.22), 0.016)
    h.mat("timber")
    h.member("swing-seat-board", "swing-seat", K_, (2.265, -0.1, 0), (2.265, 0.1, 0), (0.04 if not sign else 0.1, 0.54))

    if sign:
        for r, y in enumerate(rows):
            for i, x in enumerate(west_x[::3]):
                h.face(f"tiny-window-west-{r + 1}-{i + 1}", "house", K_, "S", -7.6, [(x[0] - 0.2, y[0] - 0.1), (x[1] + 0.2, y[0] - 0.1), (x[1] + 0.2, y[1] + 0.1), (x[0] - 0.2, y[1] + 0.1)])
            for i, x in enumerate(east_x[::3]):
                h.face(f"tiny-window-east-{r + 1}-{i + 1}", "house", K_, "N", 7.6, [(x[0] - 0.2, y[0] - 0.1), (x[1] + 0.2, y[0] - 0.1), (x[1] + 0.2, y[1] + 0.1), (x[0] - 0.2, y[1] + 0.1)])
    if mid:
        h.cut("p", "spiral-tread-*")

draw, model = sheet(build, SLUG)
