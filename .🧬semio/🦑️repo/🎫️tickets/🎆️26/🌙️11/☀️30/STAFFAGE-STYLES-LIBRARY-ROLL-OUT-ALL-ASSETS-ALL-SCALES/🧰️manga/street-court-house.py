"""🏀️ Street court house in manga ink: light grey concrete as 20 % tone with thick white larch timbers cast into it at irregular distances through all storeys, the top storey flying 4 m over the forecourt to a black street, windows as black cuts, the ball court on the roof in one tunnel of black arches and net."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "street-court-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the street court house: every wall, timber, pane, arch, net cord, shadow plane, glint and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Stadthauses mit Dachspielfeld gezeichnet und modelliert: jede Wand, jedes Holz, jede Scheibe, jeder Bogen, jede Netzschnur, Schattenfläche, jeder Glanz und Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilever of 4 m, the court of 14 by 8 m and the arches of 114 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragung von 4 m, das Spielfeld von 14 mal 8 m und die Bögen von 114 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The light grey skin is the 20 % tone; thick larch timbers stand in it as white upright bars at irregular distances, one row through all storeys, stopping at every window; windows are black cuts in white frames, each on the axis of its room; the bridge storey flies over a black shadow; seven equal arches run over the court as black strokes with net cords between them; street and soil are spot black.", "Die hellgraue Schale ist der 20-%-Raster; dicke Lärchenhölzer stehen darin als weiße aufrechte Balken in unregelmäßigen Abständen, eine Reihe durch alle Geschosse, die an jedem Fenster anhält; Fenster sind schwarze Schnitte in weißen Rahmen, jedes auf der Achse seines Raumes; das Brückengeschoss fliegt über schwarzem Schatten; sieben gleiche Bögen laufen als schwarze Striche mit Netzschnüren dazwischen über das Spielfeld; Straße und Erdreich sind flächenschwarz."), PROPORTION, ("Each wall is one closed solid with its openings, a larch plate and one skin through which the timbers show; the timbers are fewer and wider than in the realistic facade; the net is a wide mesh.", "Jede Wand ist ein geschlossener Körper mit ihren Öffnungen, einer Lärchenplatte und einer Schale, durch die die Hölzer sichtbar sind; die Hölzer sind weniger und breiter als an der realistischen Fassade; das Netz ist eine weite Masche."), ("Interior, linings, sills, base plates, bolts, handrails of the court stair, most court lines.", "Innenausbau, Laibungen, Fensterbänke, Fußplatten, Schrauben, Handläufe der Hoftreppe, die meisten Spielfeldlinien.")),
    "100": (("The same house bolder: half as many and wider timbers, every window kept, two glints on the dining glass and the loggia, all seven arches, half of the net cords.", "Dasselbe Haus kräftiger: halb so viele und breitere Hölzer, jedes Fenster bleibt, Glanzlichter auf Essplatzglas und Loggia, alle sieben Bögen, die Hälfte der Netzschnüre."), PROPORTION, ("Panes fill their openings.", "Scheiben füllen ihre Öffnungen."), ("Interior, frames, tufts, board strokes of the arm, small glints.", "Innenausbau, Rahmen, Büschel, Dielenstriche des Arms, kleine Glanzlichter.")),
    "200": (("The massing in 20 % tone with its chosen windows as black cuts, the flying storey over black shadow, the court under a toned vault of net with seven black arches.", "Die Baumasse im 20-%-Raster mit ihren gewählten Fenstern als schwarze Schnitte, das fliegende Geschoss über schwarzem Schatten, das Spielfeld unter einem gerasterten Netzgewölbe mit sieben schwarzen Bögen."), PROPORTION, ("Timbers close to the smooth tone of the wall; the net is one vault.", "Die Hölzer schließen sich zum glatten Ton der Wand; das Netz ist ein Gewölbe."), ("Timbers, frames, board strokes, purlins, hoop.", "Hölzer, Rahmen, Dielenstriche, Pfetten, Korb.")),
    "500": (("The sign of the house: a toned block, its top storey flying to the black street, the barrel of the court with four black arches.", "Das Zeichen des Hauses: ein gerasterter Block, sein oberstes Geschoss fliegt zur schwarzen Straße, die Tonne des Spielfelds mit vier schwarzen Bögen."), PROPORTION, ("The large windows stand for all; every second arch is kept.", "Die großen Fenster stehen für alle; jeder zweite Bogen bleibt."), ("Small windows, timbers, glints, court lines, railings, court stair.", "Kleine Fenster, Hölzer, Glanzlichter, Spielfeldlinien, Geländer, Hoftreppe.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed walls with real openings, white larch cast into the skin and seen through it, the skin 20 % tone on east and south, 50 % tone on west and street, a dark room behind every opening, black soffit, panes, arches and cords.", "Die Zeichnung 1:50 als Körper: geschlossene Wände mit echten Öffnungen, weiße Lärche in die Schale eingegossen und durch sie sichtbar, die Schale im 20-%-Raster auf Ost und Süd, im 50-%-Raster auf West und Straße, hinter jeder Öffnung ein dunkler Raum, Untersicht, Scheiben, Bögen und Schnüre schwarz."), PROPORTION, ("Shading is geometry: the faces turned from the light carry a darker skin.", "Schattierung ist Geometrie: die vom Licht abgewandten Flächen tragen eine dunklere Schale."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls with half as many timbers, all arches, half of the cords.", "Die Zeichnung 1:100 als Körper: dieselben Wände mit halb so vielen Hölzern, alle Bögen, die Hälfte der Schnüre."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth walls with their windows, the net one vault sheet with two gables, seven arches.", "Die Zeichnung 1:200 als Körper: glatte Wände mit ihren Fenstern, das Netz ein Gewölbeblatt mit zwei Giebeln, sieben Bögen."), PROPORTION, ("One slab per wall.", "Eine Scheibe je Wand."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: toned slabs with the large black windows, the vault with four arches.", "Das Zeichen 1:500 als Körper: gerasterte Scheiben mit den großen schwarzen Fenstern, das Gewölbe mit vier Bögen."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})

EAST = [("dining", (-8.3, -5.9), (0.15, 2.45)), ("kitchen", (-3.5, -1.1), (1.25, 2.45)), ("garage", (6.45, 8.85), (1.55, 2.45)), ("bedroom-1", (-8.3, -5.9), (4.15, 5.55)), ("bath", (-3.5, -1.1), (4.65, 5.55)), ("laundry", (0.85, 1.65), (4.65, 5.55)), ("shower", (3.9, 4.7), (4.65, 5.55)), ("family", (6.45, 8.85), (4.15, 5.55)), ("study", (-3.3, -1.3), (7.25, 8.6)), ("bridge-shower", (0.85, 1.65), (7.7, 8.6)), ("bridge-bath", (3.45, 5.15), (7.45, 8.6)), ("main-bedroom", (8.25, 8.85), (7.25, 7.85)), ("loggia", (12.4, 13.0), (7.1, 7.7))]
WEST = [("living-1", (-8.3, -5.9), (0.15, 2.45)), ("living-2", (-3.5, -1.1), (0.15, 2.45)), ("stair-1", (0.85, 1.65), (2.6, 4.4)), ("wc", (5.0, 5.8), (1.55, 2.45)), ("entrance", (6.7, 9.1), (1.05, 2.45)), ("bedroom-2", (-8.3, -5.9), (4.15, 5.55)), ("bedroom-3", (-3.5, -1.1), (4.15, 5.55)), ("bedroom-4", (5.0, 5.8), (4.65, 5.55)), ("bedroom-4-wide", (6.7, 9.1), (4.15, 5.55)), ("guest", (-3.3, -1.3), (7.25, 8.6)), ("stair-2", (0.85, 1.65), (5.7, 7.5)), ("dressing", (5.0, 5.8), (7.7, 8.6)), ("main-bedroom", (7.6, 8.2), (7.45, 8.05)), ("loggia", (12.4, 13.0), (7.1, 7.7))]
LARGE = ("dining", "kitchen", "bedroom-1", "family", "study", "bridge-bath", "living-1", "living-2", "bedroom-3", "bedroom-4-wide", "guest", "stair-1")


def ground(h, rich, fine, far, sign):
    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-22, 18), (-1.15, -0.25), (-8.5, 8.5), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-band", "site", K_, (-22, 18), (-1.15, 0), (-8.5, 8.5), views="ef", d3=False)
    h.mat("concrete")
    h.box("strip-foundations", "house", K_, (-9.97, 9.97), (-0.85, 0), (-4.47, 4.47), views="")
    h.mat("lawn")
    h.box("terrain-lawn", "site", W_, (-22, 14), (-0.25, 0), (-8.5, 8.5), role3="ground", views="p" if sign else "efp")
    h.mat("paving")
    h.box("terrain-path", "site", L_, (-5.2, 14), (-0.25, 0.01), (-6.3, -4.5), role3="ground", views="p")
    h.box("terrain-forecourt", "site", L_, (10, 14), (-0.25, 0.1), (-4.5, 4.9), role3="ground", views="p" if sign else "efp")
    h.mat("asphalt")
    h.box("terrain-street", "site", K_, (14, 18), (-0.25, 0.01), (-8.5, 8.5), role3="ground", views="p")
    if rich:
        for i, z in enumerate((-7.6, -3.4, 0.8, 5.0)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.01, hole((15.9, 16.1), (z, z + 1.6)), role3="ground")
    h.mat("lawn")
    h.face("cast-shadow", "site", K_, "T", 0.0, [(-10, 4.5), (10, 4.5), (10, 6.7), (-7.8, 6.7)], role3="ground", t=0.012 if rich else 0.03)
    h.mat("paving")
    h.face("cast-shadow-forecourt", "site", K_, "T", 0.1, [(10, 4.5), (10, -4.5), (12.6, -1.9), (13.6, -1.9), (13.6, 4.9), (10, 4.9)], role3="ground", t=0.012 if rich else 0.03)
    if fine:
        h.mat("lawn")
        for i, (x, z, tall) in enumerate([(-20.4, -5.2, 0.2), (-11.6, -7.6, 0.18), (-17.3, 3.1, 0.22), (2.4, -7.2, 0.16), (-15.2, -1.4, 0.18), (-4.8, 7.6, 0.2), (-19.1, 6.6, 0.16), (7.3, -7.8, 0.2)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)
    h.mat("larch")
    h.prism("veranda", "site", W_, "top", [(-13, -6.3), (-5.2, -6.3), (-5.2, -4.5), (-10, -4.5), (-10, 4.5), (-13, 4.5)], (0, 0.15))
    if rich:
        strokes = [((-12.5, -5.6), (-12.48, 2.1), 0.045), ((-11.9, -2.6), (-11.92, 4.2), 0.04), ((-11.2, -4.9), (-11.18, 0.6), 0.04), ((-10.5, -1.2), (-10.52, 4.1), 0.045)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "site", K_, "T", 0.15, K([a, ((a[0] + b[0]) / 2 + 0.01, (a[1] + b[1]) / 2), b], w if fine else 0.06).points)


def walls(h, rich, fine, far, sign):
    """🪵️ Larch cast into light concrete: every timber typed by its axis and width, one row through all storeys."""
    side = [(-10, -0.25), (10, -0.25), (10, 5.75), (14, 5.75), (14, 9.77), (-6, 9.77), (-6, 6.52), (-10, 6.52)]
    low, high = (lambda x: 5.95 if x > 10 else 0.3), (lambda x: 9.72 if x > -6 else 6.47)
    keep = lambda row: [hole(x, y) for name, x, y in row if not sign or name in LARGE]
    east_row = [(-9.65, 0.2), (-9.0, 0.3), (-7.6, 0.24), (-6.6, 0.32), (-5.4, 0.3), (-4.1, 0.34), (-2.75, 0.24), (-1.75, 0.32), (-0.55, 0.36), (0.35, 0.24), (1.25, 0.32), (2.15, 0.22), (3.2, 0.36), (4.3, 0.26), (5.55, 0.32), (6.05, 0.2), (7.1, 0.34), (8.1, 0.24), (9.3, 0.36), (10.35, 0.26), (11.5, 0.34), (12.15, 0.2), (12.85, 0.26), (13.45, 0.22)]
    west_row = [(-9.65, 0.2), (-8.95, 0.34), (-7.75, 0.3), (-6.45, 0.24), (-5.5, 0.32), (-4.7, 0.22), (-3.85, 0.34), (-2.6, 0.24), (-1.7, 0.32), (-0.35, 0.26), (0.5, 0.34), (2.0, 0.24), (2.95, 0.36), (3.75, 0.2), (4.6, 0.3), (5.4, 0.24), (6.3, 0.34), (7.2, 0.24), (8.4, 0.34), (9.45, 0.24), (10.4, 0.34), (11.2, 0.22), (12.05, 0.3), (13.4, 0.3)]
    wide = lambda row: [(c, w + 0.14) for c, w in row[::2]]
    pick = lambda row: row if fine else wide(row) if rich else []
    m = 0.1 if fine else 0.14
    dark, larch = D_, W_
    def wall(id, bone, face, outline, level, holes, row, lo, hi, shade=None, thick=0.4, views=""):
        h.mat("skin")
        h.clad(id, bone, face, outline, level, holes, grooves(pick(row), lo, hi, holes, m), L_, larch, shade, thick, views=views, inlay="larch", role="detail")
    wall("wall-east", "house", "S", side, -4.5, keep(EAST), east_row, low, high)
    wall("wall-west", "house", "N", side, 4.5, keep(WEST), west_row, low, high, dark)
    south = [hole((-3.7, -0.7), (0.15, 2.45)), hole((0.7, 3.7), (0.15, 2.45)), hole((-3.7, -0.7), (4.15, 5.55)), hole((0.7, 3.7), (4.15, 5.55))]
    wall("wall-south", "house", "W", hole((-4.1, 4.1), (-0.25, 6.52)), -10.0, south, [(-3.85, 0.2), (-2.9, 0.3), (-1.6, 0.34), (-0.25, 0.26), (0.35, 0.34), (1.3, 0.24), (2.5, 0.34), (3.4, 0.22)], 0.3, 6.47)
    north = [hole((-3.9, -1.3), (0.15, 2.45)), hole((1.3, 2.4), (0.15, 2.45)), hole((2.5, 3.9), (0.15, 2.45)), hole((-3.9, -1.3), (4.15, 5.55)), hole((1.3, 3.9), (4.15, 5.55))]
    wall("wall-north", "house", "E", hole((-4.1, 4.1), (-0.25, 5.75)) if not h.a else hole((-4.5, 4.5), (-0.25, 5.75)), 10.0, north, [(-3.2, 0.26), (-2.1, 0.34), (-0.85, 0.26), (-0.15, 0.36), (0.75, 0.26), (1.8, 0.32), (2.9, 0.26)], 0.3, 5.7, dark)
    doors = [hole((-0.45, 0.45), (6.4, 8.45)), hole((1.75, 2.65), (6.4, 8.45))]
    wall("wall-top-south", "house", "W", hole((-4.1, 4.1), (6.35, 9.77)), -6.0, doors if not sign else doors[:1], [(-3.85, 0.2), (-2.9, 0.3), (-1.6, 0.34), (0.95, 0.3), (3.4, 0.32)], 6.6, 9.72)
    h.mat("skin")
    front = [hole((-4.1, 4.1), (6.35, 9.05))]
    h.box("bridge-front-sill", "cantilever", dark, (13.6, 14.0), (5.78, 6.35), (-4.1, 4.1), views="")
    h.box("bridge-front-crown", "cantilever", dark, (13.6, 14.0), (9.05, 9.77), (-4.1, 4.1), views="")
    h.prism("bridge-frame", "cantilever", L_, "front", hole((-4.5, 4.5), (5.75, 9.77)), (13.6, 14.0), front, views="f", d3=False)
    h.box("cantilever-soffit", "cantilever", K_, (10, 13.97), (5.75, 5.78), (-4.47, 4.47), views="")
    h.mat("concrete")
    h.box("cantilever-floor", "cantilever", W_, (10, 13.6), (5.78, 6.35), (-4.1, 4.1), views="")
    h.box("terrace-deck", "house", W_, (-9.6, -6), (5.95, 6.4), (-4.1, 4.1), views="p")
    h.mat("court-surface")
    h.box("roof-court", "house", W_, (-5.6, 13.6), (9.05, 9.5), (-4.1, 4.1), views="p")
    h.mat("coping")
    h.prism("coping-roof", "house", W_, "top", hole((-6.02, 14.02), (-4.52, 4.52)), (9.77, 9.8), [hole((-5.6, 13.6), (-4.1, 4.1))])
    h.prism("coping-terrace", "house", W_, "top", [(-6, -4.52), (-10.02, -4.52), (-10.02, 4.52), (-6, 4.52), (-6, 4.1), (-9.6, 4.1), (-9.6, -4.1), (-6, -4.1)], (6.52, 6.55))
    if not sign:
        h.mat("skin")
        h.face("cantilever-shadow-on-wall", "house", K_, "E", 10, [(-4.5, 5.75), (-4.5, 5.7), (-4.0, 5.3)] + shade((-4.5, 4.5), (5.3, 5.75), north[3:])[2:], bias=0.01)
        h.mat("court-surface")
        h.face("parapet-shadow-roof", "house", K_, "T", 9.5, [(-5.6, 4.1), (13.6, 4.1), (13.3, 3.85), (-5.35, 3.85), (-5.35, -3.85), (-5.6, -4.1)])
        h.mat("concrete")
        h.face("parapet-shadow-terrace", "house", K_, "T", 6.4, [(-9.6, 4.1), (-6, 4.1), (-6, 3.8), (-9.3, 3.8), (-9.3, -3.8), (-9.6, -4.1)])


def rooms(h, rich):
    """🕳️ The dark hearts of the two lower storeys and of the bridge: a room stays empty behind every opening."""
    h.mat("plasterboard")
    h.prism("rooms-lower", "house", K_, "top", [(-8.8, -3.75), (-8.7, -3.75), (-8.7, -3.3), (8.7, -3.3), (8.7, -3.75), (8.8, -3.75), (8.8, 3.75), (8.7, 3.75), (8.7, 3.3), (-8.7, 3.3), (-8.7, 3.75), (-8.8, 3.75)], (0.0, 5.95), views="")
    h.prism("rooms-bridge", "house", K_, "top", [(-4.9, -3.3), (10.8, -3.3), (10.8, -4.1), (10.9, -4.1), (10.9, 4.1), (10.8, 4.1), (10.8, 3.3), (-4.9, 3.3)], (5.95, 9.05), views="")
    if rich:
        h.mat("screed")
        h.box("rooms-floor", "house", W_, (-9.6, 9.6), (0.0, 0.15), (-4.1, 4.1), views="")


def openings(h, rich, fine, far, sign):
    g, frame = 0.06 if fine else 0.0, "frame"
    proud = 0.01 if g else 0.0
    h.mat("glass")
    dark = g or (0.08 if rich else 0.0)
    for name, x, y in EAST:
        if name == "dining" and not sign:
            h.pane("dining-fixed", "house", "S", (-8.3, -7.05), y, (-4.4, -4.36), g, frame)
            h.pane("sliding-door-glass", "sliding-door", "S", (-7.15, -5.9), y, (-4.33, -4.29), g, frame)
        elif not sign or name in LARGE:
            h.pane(f"east-{name}", "house", "S", x, y, (-4.4, -4.36), g, frame)
    for name, x, y in WEST:
        if not sign or name in LARGE:
            h.pane(f"west-{name}", "house", "N", x, y, (4.35, 4.39), g, frame)
    for name, z, y in (("dining-south", (-3.7, -0.7), (0.15, 2.45)), ("living-south", (0.7, 3.7), (0.15, 2.45)), ("bedroom-1-south", (-3.7, -0.7), (4.15, 5.55)), ("bedroom-2-south", (0.7, 3.7), (4.15, 5.55))):
        h.pane(f"garden-{name}", "house", "W", z, y, (-9.9, -9.86), g, frame)
    h.pane("terrace-door", "house", "W", (-0.45, 0.45), (6.4, 8.45), (-5.9, -5.86), g, frame)
    if not sign:
        h.pane("terrace-door-guest", "house", "W", (1.75, 2.65), (6.4, 8.45), (-5.9, -5.86), g, frame)
    h.pane("street-sidelight", "house", "E", (2.5, 3.9), (0.15, 2.45), (9.86, 9.9), g, frame)
    h.pane("street-family", "house", "E", (-3.9, -1.3), (4.15, 5.55), (9.86, 9.9), g, frame)
    h.pane("street-bedroom-4", "house", "E", (1.3, 3.9), (4.15, 5.55), (9.86, 9.9), g, frame)
    h.pane("loggia-glass", "cantilever", "E", (-4.1, 4.1), (6.35, 9.05), (11.94, 11.99))
    h.flat("front", "loggia-depth", "cantilever", K_, 11.9, [hole((-4.1, 4.1), (6.35, 9.05))], "body")
    h.mat("door")
    h.box("front-door", "house", W_, (9.82, 9.9), (0.15, 2.45), (1.3, 2.4), role="detail")
    h.mat("frame")
    h.box("garage-gate", "house", K_, (9.82, 9.9), (0.15, 2.45), (-3.9, -1.3), role="detail")
    if fine:
        for i, y in enumerate((0.72, 1.29, 1.86)):
            h.face(f"garage-gate-joint-{i + 1}", "house", W_, "E", 9.9, hole((-3.84, -1.36), (y, y + 0.03)))
        h.mat("door")
        h.face("front-door-handle", "house", K_, "E", 9.9, K([(1.45, 1.1), (1.43, 1.25), (1.45, 1.4)], 0.035).points)
    if sign:
        return
    h.mat("glass")
    tall, mid = (0.15 + g, 2.45 - g), (4.15 + g, 5.55 - g)
    h.glint("dining-glint-1", "house", "S", -4.4 - proud, -7.95, tall, 0.22, 0.6)
    h.glint("loggia-glint-1", "cantilever", "E", 11.99, -2.9, (6.35, 9.05), 0.3, 0.9)
    if rich:
        h.glint("family-glint-1", "house", "S", -4.4 - proud, 7.0, mid, 0.2, 0.5)
        h.glint("bedroom-1-glint-1", "house", "S", -4.4 - proud, -7.9, mid, 0.2, 0.5)
        h.glint("sliding-door-glint-1", "sliding-door", "S", -4.33 - proud, -6.9, tall, 0.2, 0.6)
        h.glint("loggia-glint-2", "cantilever", "E", 11.99, 1.2, (6.35, 9.05), 0.24, 0.9)
        h.glint("street-family-glint-1", "house", "E", 9.9 + proud, -3.4, mid, 0.2, 0.4)
        h.glint("garden-glint-1", "house", "W", -9.9 - proud, -3.2, tall, 0.22, 0.7)
        h.glint("garden-glint-2", "house", "W", -9.9 - proud, 1.3, tall, 0.22, 0.7)
    if fine:
        h.glint("dining-glint-2", "house", "S", -4.41, -7.62, tall, 0.08, 0.5)
        h.glint("study-glint-1", "house", "S", -4.41, -2.8, (7.25 + g, 8.6 - g), 0.18, 0.45)
        h.glint("kitchen-glint-1", "house", "S", -4.41, -2.9, (1.25 + g, 2.45 - g), 0.18, 0.45)
        h.glint("loggia-glint-3", "cantilever", "E", 11.99, -2.45, (6.35, 9.05), 0.1, 0.9)
        h.glint("garden-glint-3", "house", "W", -9.91, 1.9, mid, 0.2, 0.45)


def terrace(h, rich, fine, sign):
    if sign:
        return
    h.mat("rail-glass")
    h.box("loggia-railing", "cantilever", L_, (13.69, 13.71), (6.35, 7.4), (-4.1, 4.1), role="glazing", flags=("sheet",))
    h.prism("terrace-railing", "house", L_, "top", [(-6, -4.32), (-9.82, -4.32), (-9.82, 4.32), (-6, 4.32), (-6, 4.28), (-9.78, 4.28), (-9.78, -4.28), (-6, -4.28)], (6.55, 7.45), role="glazing")
    if rich:
        h.prism("roof-railing", "house", L_, "top", [(-0.8, -4.32), (-5.82, -4.32), (-5.82, -0.5), (-5.78, -0.5), (-5.78, -4.28), (-0.8, -4.28)], (9.8, 10.55), role="glazing")
        h.prism("roof-railing-west", "house", L_, "top", [(-0.8, 4.32), (-5.82, 4.32), (-5.82, 0.5), (-5.78, 0.5), (-5.78, 4.28), (-0.8, 4.28)], (9.8, 10.55), role="glazing")
    h.mat("steel")
    lower, upper = [(-0.5, 6.4), (-0.5, 6.6), (-2.74, 7.98), (-4.1, 7.98), (-4.1, 7.8), (-2.74, 7.8)], [(-2.74, 7.8), (-2.74, 7.98), (-0.5, 9.5), (0.5, 9.5), (0.5, 9.3), (-0.5, 9.3)]
    h.prism("court-stair-lower", "house", K_, "front", lower, (-8.2, -7.2))
    h.prism("court-stair-upper", "house", K_, "front", upper, (-7.1, -6.02))
    h.box("court-stair-landing", "house", K_, (-7.2, -6.02), (7.8, 7.98), (-4.1, -2.74))
    if fine:
        for i in range(6):
            z, y = -0.68 - 0.37 * i, 6.64 + 0.229 * i
            h.box(f"court-stair-tread-{i + 1}", "house", W_, (-8.18, -7.22), (y, y + 0.05), (z - 0.3, z), role="detail")
            z, y = -2.6 + 0.37 * i, 8.1 + 0.25 * i
            h.box(f"court-stair-tread-{i + 7}", "house", W_, (-7.08, -6.04), (y, y + 0.05), (z, z + 0.3), role="detail")
    h.mat("casing")
    h.box("heat-pump-unit", "house", K_, (-4.6, -3.5), (9.5, 10.45), (2.9, 3.4))


def court(h, rich, fine, far, sign):
    """🌈️ The court: seven equal arches of 114 mm over the parapets, net between them."""
    h.mat("line-paint")
    if not sign:
        h.face("court-boundary", "court-fence", K_, "T", 9.5, hole((-0.42, 13.42), (-3.97, 3.97)), [hole((-0.32, 13.32), (-3.87, 3.87))])
    if rich:
        ring = lambda x, r, a, b, s: [(x + r * math.cos(math.radians(k)), r * math.sin(math.radians(k))) for k in range(a, b + 1, s)]
        h.face("court-key", "court-fence", K_, "T", 9.5, [(13.3, -2.47), (7.58, -2.47), (7.58, 2.47), (13.3, 2.47), (13.3, 2.37), (7.68, 2.37), (7.68, -2.37), (13.3, -2.37)], bias=0.002)
        h.face("court-free-throw", "court-fence", K_, "T", 9.5, ring(7.58, 1.82, 90, 270, 15) + ring(7.58, 1.72, 90, 270, 15)[::-1], bias=0.004)
        if fine:
            h.face("court-no-charge", "court-fence", K_, "T", 9.5, ring(11.83, 1.27, 90, 270, 15) + ring(11.83, 1.17, 90, 270, 15)[::-1], bias=0.006)
        h.mat("steel")
        h.prism("court-hoop-post", "cantilever", K_, "side", [(13.57, 9.5), (13.57, 12.55), (12.24, 12.55), (12.24, 12.43), (13.45, 12.43), (13.45, 9.5)], (-0.06, 0.06), role="detail")
        h.box("court-hoop-ring", "cantilever", K_, (11.59, 12.2), (12.53, 12.56), (-0.235, 0.235), role="detail")
        h.mat("rail-glass")
        h.box("court-hoop-backboard", "cantilever", W_, (12.2, 12.24), (12.25, 13.15), (-0.6, 0.6), role="detail")
    n = 20 if fine else 16 if rich else 12
    arc = [(-4.3 * math.cos(math.pi * i / n), 9.8 + 3.643 * math.sin(math.pi * i / n)) for i in range(n + 1)]
    r = 0.0571
    h.mat("net")
    if rich:
        lines = [18, 36, 54, 72, 108, 126, 144, 162] if fine else [30, 60, 120, 150]
        for i, a in enumerate(lines):
            z, y = -4.3 * math.cos(math.radians(a)), 9.8 + 3.643 * math.sin(math.radians(a))
            h.pipe(f"court-net-cord-{i + 1}", "court-fence", K_, [(-0.75, y, z), (13.75, y, z)], 0.012 if fine else 0.018, role="detail", views="ep" if a < 90 else "p")
        hoops = [-0.75 + 2.4167 * k + 1.2083 for k in range(6)]
        for i, x in enumerate(hoops if fine else []):
            h.tube(f"court-net-hoop-{i + 1}", "court-fence", K_, [(x, y, z) for z, y in arc], 0.012, {"plan": [(0, n)]}, role="detail")
            h.flat("elevation", f"court-net-hoop-{i + 1}", "court-fence", K_, 4.3, [hole((x - 0.012, x + 0.012), (9.8, 13.443))], "detail")
        for i, z in enumerate((-3.44, -2.58, -1.72, -0.86, 0.86, 1.72, 2.58, 3.44) if fine else (-2.4, 2.4)):
            top = 9.8 + 3.643 * math.sqrt(1 - (z / 4.3) ** 2) - 0.03
            h.pipe(f"court-net-gable-street-{i + 1}", "court-fence", K_, [(13.75, 9.8, z), (13.75, top, z)], 0.012 if fine else 0.018, role="detail", views="f")
            h.pipe(f"court-net-gable-garden-{i + 1}", "court-fence", K_, [(-0.75, 9.8, z), (-0.75, top, z)], 0.012 if fine else 0.018, role="detail", views="")
        for i, y in enumerate((10.8, 11.8, 12.7) if fine else ()):
            z = 4.3 * math.sqrt(1 - ((y - 9.8) / 3.643) ** 2) - 0.03
            h.pipe(f"court-net-gable-level-{i + 1}", "court-fence", K_, [(13.75, y, -z), (13.75, y, z)], 0.012, role="detail", views="f")
    else:
        inner = [(z * 0.99, 9.8 + (y - 9.8) * 0.99) for z, y in arc][::-1]
        h.prism("court-net-vault", "court-fence", L_, "front", arc + inner, (-0.75, 13.75), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-garden", "court-fence", L_, "front", arc, (-0.76, -0.74), role="texture", views="", flags=("sheet",))
        h.prism("court-net-gable-street", "court-fence", L_, "front", arc, (13.74, 13.76), role="texture", views="", flags=("sheet",))
        h.flat("elevation", "court-net-vault", "court-fence", L_, -4.3, [hole((-0.75, 13.75), (9.8, 13.443))])
        h.flat("front", "court-net-gable-garden", "court-fence", L_, -0.75, [arc])
    h.mat("pipe-steel")
    for i in range(7):
        if sign and i % 2:
            continue
        x = -0.75 + 2.4167 * i
        h.tube(f"court-pipe-{i + 1}", "court-fence", K_, [(x, y, z) for z, y in arc], r, {**({"front": [(0, n)]} if i == 6 else {}), "plan": [(0, n)]})
        h.flat("elevation", f"court-pipe-{i + 1}", "court-fence", K_, 4.3 + r, [hole((x - r, x + r), (9.8, 13.5))], "body")
    if rich:
        for name, y, z, views in (("ridge", 13.443, 0.0, "ep"), ("east", 12.41, -3.0, "ep"), ("west", 12.41, 3.0, "p")):
            h.pipe(f"court-purlin-{name}", "court-fence", K_, [(-0.75, y, z), (13.75, y, z)], 0.031, views=views)


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    walls(h, rich, fine, far, sign)
    openings(h, rich, fine, far, sign)
    rooms(h, rich)
    terrace(h, rich, fine, sign)
    court(h, rich, fine, far, sign)
    h.trim("p", "east-*", "west-*", "garden-*", "street-family*", "street-bed*", "street-side*", "terrace-door*", "dining-*", "sliding-door*", "loggia-*", "front-door*", "garage-gate*", "court-stair-tread*")
    h.trim("f", "east-*", "west-*", "dining-*", "sliding-door*", "garden-*", "terrace-door*", "court-stair*", "terrace-railing", "roof-railing*", "heat-pump-unit", "coping-terrace")
    h.trim("e", "west-*", "garden-*", "terrace-door*", "street-family*", "street-bed*", "street-side*", "loggia-*", "front-door", "garage-gate")


draw, model = sheet(build, SLUG)
