"""⚽️ Corner football house in manga ink: a long bar of pale terracotta concrete in 20 % tone with bold white roundels pressed into it, flying 8 m to a slanting black glass front over the corner of two black streets and 5 m to the garden, chosen windows as black cuts, the football pitch on the roof under seven black arches of one curve and their net, a small black pool, the swing in the shadow of the bar."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "corner-football-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the corner football house: every wall, roundel, pane, arch, net cord, pitch line, shadow plane, glint and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Eckhauses mit Fußballdach gezeichnet und modelliert: jede Wand, Rundfigur, Scheibe, jeder Bogen, jede Netzschnur, Spielfeldlinie, Schattenfläche, jeder Glanz und Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan with its front slanting by 15 degrees, levels, openings, the cantilevers of 8 m and 5 m, pitch, pool, swing and the arches of 114 mm as measured on the realistic house of the same scale.", "Grundriss mit seiner um 15 Grad schrägen Front, Höhen, Öffnungen, die Auskragungen von 8 m und 5 m, Spielfeld, Becken, Schaukel und die Bögen von 114 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The terracotta skin is the 20 % tone, the pressed-in roundels stand as bold white discs with a fine contour in staggered rows; every window is a black cut in a white frame, one for each bed, desk, tub or bench; the slanting front and the garden loggia are black glass with white glints; black soffits and cast shadows let the bar fly to both sides; seven equal black arches of one flat curve span the pitch with the net between them.", "Die Terrakottaschale ist der 20-%-Raster, die eingedrückten Rundfiguren stehen als kräftige weiße Scheiben mit feiner Kontur in versetzten Reihen; jedes Fenster ist ein schwarzer Schnitt in weißem Rahmen, eines für jedes Bett, jeden Tisch, jede Wanne oder Bank; die schräge Front und die Gartenloggia sind schwarzes Glas mit weißen Glanzlichtern; schwarze Untersichten und Schlagschatten lassen den Riegel nach beiden Seiten fliegen; sieben gleiche schwarze Bögen einer flachen Kurve überspannen das Spielfeld mit dem Netz dazwischen."), PROPORTION, ("Each long wall is one closed solid with its openings and one skin with the roundels pressed through; the roundels are larger and fewer than in the realistic ornament; the net is a wide mesh.", "Jede Längswand ist ein geschlossener Körper mit ihren Öffnungen und einer Schale mit durchgedrückten Rundfiguren; die Rundfiguren sind größer und weniger als im realistischen Ornament; das Netz ist eine weite Masche."), ("Interior, linings, sills, base plates, stays of the goals, gravel strips.", "Innenausbau, Laibungen, Fensterbänke, Fußplatten, Streben der Tore, Kiesstreifen.")),
    "100": (("The same house bolder: half as many and larger roundels, every window kept, one glint per large glass, all seven arches, half of the net cords.", "Dasselbe Haus kräftiger: halb so viele und größere Rundfiguren, jedes Fenster bleibt, ein Glanz je großem Glas, alle sieben Bögen, die Hälfte der Netzschnüre."), PROPORTION, ("Panes fill their openings; the pitch stair has four tall steps.", "Scheiben füllen ihre Öffnungen; die Spielfeldtreppe hat vier hohe Stufen."), ("Interior, frames, tufts, second glints.", "Innenausbau, Rahmen, Büschel, zweite Glanzlichter.")),
    "200": (("The long bar in 20 % tone with its chosen windows as black cuts, black soffits, the pitch under one toned vault of net with seven black arches.", "Der lange Riegel im 20-%-Raster mit seinen gewählten Fenstern als schwarze Schnitte, schwarze Untersichten, das Spielfeld unter einem gerasterten Netzgewölbe mit sieben schwarzen Bögen."), PROPORTION, ("The ornament closes to the smooth tone; the net is one vault; the pitch stair is a ramp.", "Das Ornament schließt sich zum glatten Ton; das Netz ist ein Gewölbe; die Spielfeldtreppe ist eine Rampe."), ("Roundels, frames, glints, penalty areas, loungers.", "Rundfiguren, Rahmen, Glanzlichter, Strafräume, Liegen.")),
    "500": (("The sign of the house: a toned bar flying over the street corner, its slanting black front, the flat barrel of the pitch with four black arches.", "Das Zeichen des Hauses: ein gerasterter Riegel, der über die Straßenecke fliegt, seine schräge schwarze Front, die flache Tonne des Spielfelds mit vier schwarzen Bögen."), PROPORTION, ("Three windows stand for each long side; every second arch is kept.", "Drei Fenster stehen für jede Längsseite; jeder zweite Bogen bleibt."), ("Small windows, glints, goals, loungers, pitch circle, railings of the stair.", "Kleine Fenster, Glanzlichter, Tore, Liegen, Mittelkreis, Geländer der Treppe.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed long walls with real openings, the skin 30 mm in front with white roundels pressed through, 20 % tone on the street side, 50 % tone on the garden and entrance sides, the panes of the slanting front in cuts through its wall, behind every opening a dark room, every arch one loft of the same curve.", "Die Zeichnung 1:50 als Körper: geschlossene Längswände mit echten Öffnungen, die Schale 30 mm davor mit durchgedrückten weißen Rundfiguren, 20-%-Raster auf der Straßenseite, 50-%-Raster auf Garten- und Eingangsseite, die Scheiben der schrägen Front in Schnitten durch ihre Wand, hinter jeder Öffnung ein dunkler Raum, jeder Bogen ein Loft derselben Kurve."), PROPORTION, ("Shading is geometry: the faces turned from the light carry a darker skin.", "Schattierung ist Geometrie: die vom Licht abgewandten Flächen tragen eine dunklere Schale."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls with half as many roundels, all arches, half of the cords.", "Die Zeichnung 1:100 als Körper: dieselben Wände mit halb so vielen Rundfiguren, alle Bögen, die Hälfte der Schnüre."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth walls with their windows, the net one vault sheet with two gables, seven arches.", "Die Zeichnung 1:200 als Körper: glatte Wände mit ihren Fenstern, das Netz ein Gewölbeblatt mit zwei Giebeln, sieben Bögen."), PROPORTION, ("One slab per wall.", "Eine Scheibe je Wand."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: toned slabs with black glass, the vault with four arches.", "Das Zeichen 1:500 als Körper: gerasterte Scheiben mit schwarzem Glas, das Gewölbe mit vier Bögen."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})

NORTH = [("child-1", (3.1, 3.7), (4.34, 4.94)), ("bath", (8.3, 9.7), (4.34, 5.6)), ("laundry", (12.7, 13.3), (4.34, 4.94)), ("wc-upper", (13.9, 14.5), (5.0, 5.6)), ("play", (17.1, 18.5), (4.34, 5.6)), ("terrace", (22.7, 23.3), (5.0, 5.6)), ("shower", (9.5, 10.9), (1.7, 2.3)), ("wc", (13.9, 14.5), (1.7, 2.3)), ("office", (17.1, 18.5), (1.1, 2.3))]
SOUTH = [("loggia-east", (0.6, 1.2), (4.34, 4.94)), ("child-3", (3.0, 3.6), (4.34, 4.94)), ("corridor", (7.0, 7.6), (4.34, 4.94)), ("dining-void", (9.8, 12.0), (3.68, 5.6)), ("master-bath", (14.5, 15.3), (4.34, 5.6)), ("master", (19.0, 19.6), (4.34, 4.94)), ("loggia-master", (22.2, 22.8), (4.34, 4.94)), ("kitchen", (6.6, 8.0), (0.15, 2.55)), ("dining", (9.0, 12.8), (0.15, 2.55)), ("living", (13.8, 15.2), (0.15, 2.55))]
SIGN = ("bath", "play", "office", "child-1", "dining-void", "master", "dining", "living", "child-3")


def skew(a, z):
    """📐️ The x of a line of the slanting front at `z`, typed by its x at z = 0."""
    return round(a - 0.26795 * z, 4)


ENTRANCE = [("door", (-1.74, -0.68)), ("office", (-6.52, -5.17)), ("hall", (-3.82, -2.47)), ("living", (1.98, 4.87))]


def slant(a, b, z):
    return [(skew(b, z[0]), z[0]), (skew(b, z[1]), z[1]), (skew(a, z[1]), z[1]), (skew(a, z[0]), z[0])]


def along(a, b):
    """📏️ Two z of the plan on the axis of the slanting front."""
    return round(a / 0.96593, 4), round(b / 0.96593, 4)


def rooms(h, rich):
    """🕳️ The dark hearts of both storeys: a room stays empty behind every opening; at the great glasses they reach from wall to wall."""
    h.mat("partition")
    h.prism("ground-room", "house", K_, "top", [(6.1, -6.4), (skew(16.9, -6.4), -6.4), (skew(16.9, -7.2), -7.2), (skew(17.0, -7.2), -7.2), (skew(17.0, 6.4), 6.4), (6.1, 6.4)], (0.15, 2.75), views="")
    h.prism("upper-room", "house", K_, "top", [(2.85, -7.2), (2.95, -7.2), (2.95, -6.4), (18.65, -6.4), (18.65, -7.2), (18.75, -7.2), (18.75, 0.0), (22.2, 0.0), (skew(22.2, 7.2), 7.2), (skew(22.1, 7.2), 7.2), (skew(22.1, 6.4), 6.4), (2.95, 6.4), (2.95, 7.2), (2.85, 7.2)], (3.4, 6.2), views="")
    for name, x, z in (("child-1", (2.0, 2.85), (-2.5, -2.35)), ("child-3", (2.0, 2.85), (2.35, 2.5)), ("play", (18.75, 19.64), (-1.75, -1.6))) if rich else ():
        h.box(f"partition-{name}", "house", W_, x, (3.4, 6.2), z, views="")
    if rich:
        h.mat("screed")
        h.box("ground-room-floor", "house", W_, (5.4, 15.6), (0.0, 0.15), (6.3, 7.2), views="")


def skewed(h, id, ink, a, b, z, y, role, near):
    """🪟️ A plate parallel to the slanting front; `near` ranks it in the street drawing."""
    h.prism(id, "house", ink, "top", slant(a, b, z), y, role=role, views="")
    h.flat("front", id, "house", ink, near, [hole(z, y)], role)


def roundel(r, n=14):
    """⚪️ One roundel of the ornament."""
    return lambda u, v: [(round(u + r * math.cos(2 * math.pi * (i + 0.5) / n), 4), round(v + r * math.sin(2 * math.pi * (i + 0.5) / n), 4)) for i in range(n)]


def span(a, b, step):
    return [a + step * i for i in range(int(round((b - a) / step)) + 1)]


def ground(h, rich, fine, far, sign):
    h.mat("soil")
    h.prism("terrain-soil", "site", K_, "top", [(-6, -15.6), (40.167, -15.6), (31.0, 18.6), (-6, 18.6)], (-2.15, -0.3), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-6, 40.167), (-2.15, 0), (-15.6, 18.6), views="ef", d3=False)
    h.mat("concrete")
    h.prism("foundation", "house", K_, "top", [(5.05, -7.55), (20.33, -7.55), (16.3, 7.55), (5.05, 7.55)], (-1.0, 0.0), views="")
    h.mat("asphalt")
    h.prism("terrain-street", "site", K_, "top", [(-6, -15.6), (40.167, -15.6), (31.0, 18.6), (27.38, 18.6), (35.606, -12.1), (-6, -12.1)], (-0.3, -0.03), role3="ground")
    if not sign:
        for i, x in enumerate((-4.0, 3.0, 10.0, 17.0, 24.0, 31.0) if rich else (-2.0, 12.0, 26.0)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", -0.03, hole((x, x + (2.4 if rich else 4.0)), (-13.95, -13.75) if rich else (-14.05, -13.65)), role3="ground")
    if rich:
        for i, z in enumerate((-8.0, -1.0, 6.0, 13.0)):
            h.face(f"street-dash-corner-{i + 1}", "site", W_, "T", -0.03, slant(34.08, 34.28, (z, z + 2.4)), role3="ground")
    h.mat("lawn")
    h.prism("terrain-lawn", "site", W_, "top", [(-6, -12.1), (35.606, -12.1), (27.38, 18.6), (-6, 18.6)], (-0.3, 0), [hole((8.6, 13.0), (9.9, 12.7))], role3="ground", views="p" if sign else "efp")
    h.mat("paving")
    h.prism("terrain-forecourt", "site", L_, "top", [(20.4, -7.6), (34.245, -7.6), (32.18, 0.1), (18.337, 0.1)], (-0.3, 0.01), role3="ground", views="p")
    h.prism("terrain-terrace", "site", W_, "top", [(0.1, 7.6), (16.327, 7.6), (16.327, 13.6), (0.1, 13.6)], (-0.3, 0.13), [hole((8.6, 13.0), (9.9, 12.7))], role3="ground")
    h.mat("lawn")
    h.face("cast-shadow-cantilever", "site", K_, "T", 0.01, [(20.4, -7.6), (28.4, -7.6), (29.6, -6.4), (25.527, 8.8), (16.4, 8.8), (16.4, 7.6)], role3="ground")
    h.face("cast-shadow-overhang", "site", K_, "T", 0.0, hole((0.0, 5.0), (-7.6, 7.6)), role3="ground")
    h.face("cast-shadow-terrace", "site", K_, "T", 0.13, [(0.1, 7.6), (16.3, 7.6), (16.3, 8.8), (1.3, 8.8)], role3="ground")
    if not sign:
        h.mat("epdm")
        h.face("swing-pad", "site", D_, "T", 0.01, hole((20.4, 25.6), (2.4, 6.0)), role3="ground", t=0.03)
    if fine:
        h.mat("lawn")
        for i, (x, z, tall) in enumerate([(-4.4, -10.8, 0.2), (12.2, -10.4, 0.18), (-4.3, 3.4, 0.22), (22.6, 15.2, 0.16), (-2.2, 16.8, 0.18), (13.4, 16.1, 0.2), (27.3, -10.6, 0.16), (-5.1, 10.9, 0.2)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)
    h.mat("concrete")
    h.prism("pool-shell", "site", W_, "top", hole((8.6, 13.0), (9.9, 12.7)), (-1.45, 0.14), [hole((8.8, 12.8), (10.1, 12.5))])
    h.box("pool-floor", "site", W_, (8.6, 13.0), (-1.65, -1.45), (9.9, 12.7), views="")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (8.8, 12.8), (-1.45, 0.03), (10.1, 12.5), role="glazing")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    for i, (x, z, n, w) in enumerate([(9.3, 10.9, 5, 0.08), (10.2, 11.8, 4, 0.09)][: 2 if rich else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", 0.03, zig(x, z, n, w if fine else 0.13 if rich else 0.2))
    if rich:
        h.mat("timber")
        for i, z in enumerate((10.3, 11.5)):
            h.prism(f"lounger-{i + 1}", "site", W_, "side", [(5.8, 0.23), (7.8, 0.23), (7.8, 0.4), (6.5, 0.4), (5.8, 0.75), (5.8, 0.62)], (z, z + 0.7))


def walls(h, rich, fine, far, sign):
    """🧱️ The bar: two bridge walls of one skin over the ground floor, slabs with the slanting edge, black soffits."""
    keep = lambda row: [hole(x, y) for name, x, y in row if not sign or name in SIGN]
    north, south = keep(NORTH), keep(SOUTH)
    r, pitch, margin = (0.31, 1.0, 0.07) if fine else (0.46, 1.5, 0.08)
    rows = [(0.62, 0), (1.27, 0.5), (1.92, 0), (2.57, 0.5), (3.22, 0), (3.87, 0.5), (4.52, 0), (5.17, 0.5), (5.82, 0), (6.47, 0.5), (7.12, 0), (7.5, 0.5)] if fine else [(0.75, 0), (1.7, 0.75), (3.35, 0), (4.3, 0.75), (5.25, 0), (6.2, 0.75), (7.15, 0)]
    struck = lambda first, last, outline, openings: field(roundel(r), span(first, last, pitch), rows, outline, openings, margin) if rich else []
    h.mat("skin")
    long_north = [(0, 2.75), (5, 2.75), (5, -0.3), (20.32, -0.3), (20.32, 2.75), (28.35, 2.75), (28.35, 7.85), (0, 7.85)]
    long_south = [(0, 2.75), (5, 2.75), (5, -0.3), (16.38, -0.3), (16.38, 2.75), (24.38, 2.75), (24.38, 7.85), (0, 7.85)]
    h.clad("wall-north", "house", "S", long_north, -7.6, north, struck(0.5, 28.0, long_north, north), L_, W_, role="detail")
    h.clad("wall-south", "house", "N", long_south, 7.6, south, struck(0.5, 24.0, long_south, south + [hole((0, 17), (-0.3, 0.2))]), L_, W_, D_, role="detail")
    east = [hole((4.9, 6.3), (0.15, 2.55)), hole((1.3, 3.5), (1.1, 2.55)), hole((-2.45, -1.55), (0.15, 2.55)), hole((-5.5, -4.1), (1.1, 2.55))]
    base = hole((-7.2, 7.2), (-0.3, 2.9))
    h.clad("wall-gf-east", "house", "W", base, 5.0, east if not sign else east[:2], struck(-6.75, 6.75, base, east) if fine else [], L_, W_, role="detail")
    with h.turned(18.3635, 0, 15):
        h.clad("wall-gf-west", "house", "E", hole(along(-7.2, 7.2), (-0.3, 2.9)), 0.0, [hole(along(*z), (0.15, 2.55)) for _, z in ENTRANCE], [], D_, D_)
    h.box("wall-gf-west-front", "house", L_, (18.0, 18.1), (-0.3, 2.95), (-7.6, 7.6), views="f", d3=False)
    h.box("parapet-east", "house", L_, (0, 0.4), (6.2, 7.85), (-7.2, 7.2), views="")
    h.prism("us-floor", "house", L_, "top", [(0.03, -7.2), (28.293, -7.2), (24.434, 7.2), (0.03, 7.2)], (2.78, 3.4), views="")
    shade = slant(26.3635, 26.3935, (-7.2, 7.2))
    for name, y in (("sill", (2.78, 3.4)), ("crown", (6.2, 6.75))):
        h.prism(f"front-{name}-shade", "house", D_, "top", shade, y, views="", role="texture")
    h.box("front-sill", "house", L_, (24.0, 24.1), (2.75, 3.4), (-7.6, 7.6), views="f", d3=False, bias=4.2)
    h.box("front-crown", "house", L_, (24.0, 24.1), (6.2, 6.75), (-7.6, 7.6), views="f", d3=False, bias=4.2)
    h.box("front-north-end", "house", L_, (24.0, 24.1), (2.75, 7.85), (-7.6, -7.2), views="f", d3=False, bias=4.3)
    h.box("front-south-end", "house", L_, (24.0, 24.1), (2.75, 7.85), (7.2, 7.6), views="f", d3=False, bias=4.3)
    well = hole((22.77, 26.6), (-7.15, -6.14))
    h.mat("roof-turf")
    h.prism("roof-pitch", "house", W_, "top", [(0.4, -7.2), (28.293, -7.2), (24.434, 7.2), (0.4, 7.2)], (6.2, 6.75), [] if sign else [well], views="p")
    h.mat("skin")
    h.box("loggia-fin", "house", L_, (19.65, 26.2), (3.4, 6.2), (-0.12, 0.12), views="")
    if h.a:
        h.box("loggia-fin", "house", L_, (19.65, 26.36), (3.4, 6.2), (-0.12, 0.12), views="f", d3=False, bias=0.5)
    h.face("cantilever-soffit", "house", K_, "U", 2.78, [(20.36, -7.55), (28.33, -7.55), (24.4, 7.55), (16.45, 7.55)], t=0.03)
    h.face("overhang-soffit", "house", K_, "U", 2.78, hole((0.04, 5.0), (-7.55, 7.55)), t=0.03)
    if not sign:
        h.face("loggia-ceiling-shade", "house", K_, "U", 6.2, [(19.65, -6.1), (27.9, -6.1), (26.3, 0.0), (24.434, 7.1), (21.234, 7.1), (23.13, 0.12), (19.65, 0.12)])
        h.face("east-loggia-ceiling-shade", "house", K_, "U", 6.2, hole((0.4, 2.0), (-7.2, 7.2)))
        h.flat("front", "cantilever-shadow-on-entrance", "house", K_, 18.6, [[(-7.6, 2.75), (7.6, 2.75), (7.6, 2.58), (-7.0, 2.58), (-7.6, 2.72)]])
    h.mat("aluminium")
    h.prism("coping", "house", W_, "top", [(-0.01, -7.61), (28.4, -7.61), (28.29, -7.19), (0.41, -7.19), (0.41, 7.19), (24.44, 7.19), (24.33, 7.61), (-0.01, 7.61)], (7.85, 7.87))
    if rich and h.m:
        h.mat("skin")
        for i, (z, y) in enumerate(((-4.5, 1.27), (-4.5, 0.62), (-4.5, 1.92), (-2.1, 1.27), (0.0, 0.62), (0.0, 1.92), (0.9, 1.27), (5.6, 0.62), (5.6, 1.92), (6.5, 1.27)) if fine else ((-4.5, 1.7), (0.6, 0.75), (0.6, 1.95), (6.1, 1.3))):
            h.m.rev(f"roundel-entrance-{i + 1}", "house", W_, (skew(18.3635, z) - 0.02, y, z), (0.96593, 0, 0.25882), [(0, 0), (0, r), (0.03, r), (0.03, 0)], **h._solid("detail", None, ()))
    if rich:
        h.mat("skin")
        ring = roundel(r)
        h.flat("front", "roundels-entrance", "house", W_, 18.45, [ring(z, y) for z, y in (((-4.5, 1.27), (-4.5, 0.62), (-4.5, 1.92), (-2.1, 1.27), (0.0, 0.62), (0.0, 1.92), (0.9, 1.27), (5.6, 0.62), (5.6, 1.92), (6.5, 1.27)) if fine else ((-4.5, 1.7), (0.6, 0.75), (0.6, 1.95), (6.1, 1.3)))], "detail")


def openings(h, rich, fine, far, sign):
    h.mat("glass")
    g, frame = 0.06 if fine else 0.0, "frame"
    proud = 0.01 if g else 0.0
    for name, x, y in NORTH:
        if not sign or name in SIGN:
            h.pane(f"north-{name}", "house", "S", x, y, (-7.48, -7.42), g, frame)
    for name, x, y in SOUTH:
        if name == "dining":
            if sign:
                h.pane("south-dining", "house", "N", x, y, (7.42, 7.48))
            else:
                h.pane("south-dining-1", "house", "N", (9.0, 10.9), y, (7.42, 7.48), g, frame)
                h.pane("south-dining-sliding", "sliding-door", "N", (10.9, 11.85), y, (7.35, 7.41), g, frame)
                h.pane("south-dining-2", "house", "N", (11.85, 12.8), y, (7.42, 7.48), g, frame)
        elif not sign or name in SIGN:
            h.pane(f"south-{name}", "house", "N", x, y, (7.42, 7.48), g, frame)
    east = [("kitchen", (4.9, 6.3), (0.15, 2.55)), ("kitchen-window", (1.3, 3.5), (1.1, 2.55)), ("guest", (-5.5, -4.1), (1.1, 2.55))]
    for name, z, y in east if not sign else east[:2]:
        h.pane(f"east-{name}", "house", "W", z, y, (5.1, 5.16), g, frame)
    h.mat("door")
    if not sign:
        h.box("east-door", "house", W_, (5.1, 5.16), (0.15, 2.55), (-2.45, -1.55), role="detail")
    h.flat("front", "entrance-door", "house", W_, 18.5, [hole((-1.74, -0.68), (0.15, 2.55))], "detail")
    with h.turned(18.3635, 0, 15):
        h.box("entrance-door", "house", W_, (-0.16, -0.1), (0.15, 2.55), along(-1.74, -0.68), role="detail")
    h.mat("glass")
    for name, z in ENTRANCE[1:]:
        with h.turned(18.3635, 0, 15):
            h.pane(f"entrance-{name}", "house", "E", along(*z), (0.15, 2.55), (-0.16, -0.1), g, frame)
        if g:
            h.flat("front", f"entrance-{name}-frame", "house", W_, 18.5, [hole(z, (0.15, 2.55))], "detail")
        h.flat("front", f"entrance-{name}", "house", K_, 18.52, [hole((z[0] + g, z[1] - g), (0.15 + g, 2.55 - g))], "glazing")
    for i, z in enumerate(((-7.2, -2.5), (-2.35, 2.35), (2.5, 7.2)) if not sign else ((-7.2, 7.2),)):
        h.pane(f"children-glass-{i + 1}", "house", "W", z, (3.4, 6.2), (2.0, 2.05), g, frame)
    h.pane("play-glass", "house", "E", (-7.2, -1.75), (3.4, 6.2), (19.59, 19.64), g, frame)
    if not sign:
        h.pane("gallery-glass", "house", "E", (-1.6, -0.12), (3.4, 6.2), (19.59, 19.64), g, frame)
    for i, z in enumerate(((0.12, 3.6), (3.6, 7.2)) if rich else ((0.12, 7.2),)):
        if g:
            h.mat("frame")
            skewed(h, f"master-glass-{i + 1}-frame", W_, 23.08, 23.11, z, (3.4, 6.2), "detail", 23.2)
            h.mat("glass")
        skewed(h, f"master-glass-{i + 1}", K_, 23.1, 23.14, (z[0] + g, z[1] - g), (3.4 + g, 6.2 - g), "glazing", 23.3)
    h.mat("safety-glass")
    for name, z in (("terrace", (-7.2, -0.12)), ("loggia", (0.12, 7.2))):
        h.prism(f"rail-glass-{name}", "house", L_, "top", slant(26.27, 26.3, z), (3.4, 4.5), role="glazing", flags=("sheet",), views="")
        h.flat("front", f"rail-glass-{name}", "house", L_, 28.0, [hole(z, (3.4, 4.5))], "glazing")
    if not sign:
        h.prism("rail-glass-roof", "house", L_, "top", slant(26.27, 26.3, (-7.2, 7.2)), (6.75, 7.85), role="glazing", flags=("sheet",))
        h.box("rail-glass-east", "house", L_, (0.07, 0.09), (3.4, 4.5), (-7.2, 7.2), role="glazing", flags=("sheet",), views="")
    if sign:
        return
    h.mat("glass")
    tall, high = (0.15 + g, 2.55 - g), (3.4 + g, 6.2 - g)
    h.glint("south-dining-glint-1", "house", "N", 7.48 + proud, 9.4, tall, 0.22, 0.7)
    h.glint("children-glint-1", "house", "W", 2.0 - proud, 3.4, high, 0.26, 0.8)
    h.flat("front", "front-glint-1", "house", W_, 27.9, [[(1.0, 4.5), (1.3, 4.5), (1.8, 6.2 - g), (1.5, 6.2 - g)]])
    h.flat("front", "front-glint-2", "house", W_, 27.9, [[(-6.2, 4.5), (-5.9, 4.5), (-5.4, 6.2 - g), (-5.7, 6.2 - g)]])
    if rich:
        h.glint("north-bath-glint", "house", "S", -7.48 - proud, 8.6, (4.34 + g, 5.6 - g), 0.18, 0.45)
        h.glint("north-play-glint", "house", "S", -7.48 - proud, 17.4, (4.34 + g, 5.6 - g), 0.18, 0.45)
        h.glint("south-void-glint", "house", "N", 7.48 + proud, 10.2, (3.68 + g, 5.6 - g), 0.22, 0.6)
        h.glint("children-glint-2", "house", "W", 2.0 - proud, -6.0, high, 0.24, 0.8)
        h.glint("children-glint-3", "house", "W", 2.0 - proud, -1.6, high, 0.24, 0.8)
        h.glint("play-glint-1", "house", "E", 19.64 + proud, -6.2, high, 0.24, 0.8)
        h.prism("master-glint-1", "house", W_, "top", slant(23.13, 23.16, (1.2, 1.45)), high, views="", role="texture")
        h.flat("front", "entrance-living-glint", "house", W_, 18.6, [[(2.4, tall[0]), (2.65, tall[0]), (3.35, tall[1]), (3.1, tall[1])]])
        with h.turned(18.3635, 0, 15):
            h.box("entrance-living-glint", "house", W_, (-0.1, -0.07), tall, along(2.6, 2.85), role="texture")
    if fine:
        h.glint("children-glint-4", "house", "W", 1.99, 3.82, high, 0.08, 0.8)
        h.flat("front", "front-glint-3", "house", W_, 27.9, [[(4.6, 4.5), (4.8, 4.5), (5.3, 6.2 - g), (5.1, 6.2 - g)]])


def pitch(h, rich, fine, far, sign):
    line = 0.12 if fine else 0.16 if rich else 0.24 if far else 0.5
    h.mat("line-paint")
    h.face("pitch-outline", "house", K_, "T", 6.75, hole((1.3, 21.3), (-6.0, 6.0)), [hole((1.3 + line, 21.3 - line), (-6.0 + line, 6.0 - line))])
    if sign:
        h.face("pitch-halfway", "house", K_, "T", 6.75, hole((11.3 - line / 2, 11.3 + line / 2), (-6.0 + line, 6.0 - line)))
    else:
        ring = lambda r: [(round(11.3 + r * math.sin(math.radians(15 * i)), 3), round(r * math.cos(math.radians(15 * i)), 3)) for i in range(24)]
        h.face("pitch-circle", "house", K_, "T", 6.75, ring(1.8), [ring(1.8 - line)])
        h.face("pitch-halfway-north", "house", K_, "T", 6.75, hole((11.3 - line / 2, 11.3 + line / 2), (-6.0 + line, -1.8)))
        h.face("pitch-halfway-centre", "house", K_, "T", 6.75, hole((11.3 - line / 2, 11.3 + line / 2), (-1.8 + line, 1.8 - line)))
        h.face("pitch-halfway-south", "house", K_, "T", 6.75, hole((11.3 - line / 2, 11.3 + line / 2), (1.8, 6.0 - line)))
        h.mat("roof-turf")
        h.face("parapet-shadow", "house", K_, "T", 6.75, [(0.4, 7.2), (24.434, 7.2), (24.5, 6.95), (0.65, 6.95), (0.65, -6.9), (0.4, -7.2)])
    if rich:
        h.mat("line-paint")
        a, b = 1.3 + line, 21.3 - line
        h.face("pitch-area-east", "house", K_, "T", 6.75, [(a, -3.2), (3.9, -3.2), (3.9, 3.2), (a, 3.2), (a, 3.2 - line), (3.9 - line, 3.2 - line), (3.9 - line, -3.2 + line), (a, -3.2 + line)])
        h.face("pitch-area-west", "house", K_, "T", 6.75, [(b, -3.2), (b, -3.2 + line), (18.7 + line, -3.2 + line), (18.7 + line, 3.2 - line), (b, 3.2 - line), (b, 3.2), (18.7, 3.2), (18.7, -3.2)])
        h.mat("steel-white")
        for name, x in (("east", 1.3), ("west", 21.3)):
            frame = route([(x, 6.75, -1.5), (x, 8.71, -1.5), (x, 8.71, 1.5), (x, 6.75, 1.5)], 0.08, 2)
            h.tube(f"goal-{name}", "house", K_, frame, 0.04, {"front": [(0, len(frame) - 1)], "plan": [(0, len(frame) - 1)]}, role="detail")
            h.flat("elevation", f"goal-{name}", "house", K_, 1.54, [hole((x - 0.04, x + 0.04), (6.75, 8.75))], "detail")
    if sign:
        return
    h.mat("concrete")
    n = 14 if fine else 4 if rich else 0
    steps = [(21.75, 3.4)] + ([q for i in range(n) for q in ((21.75 + 4.6 * i / n, 3.4 + 3.17 * (i + 1) / n), (21.75 + 4.6 * (i + 1) / n, 3.4 + 3.17 * (i + 1) / n))] if n else [(26.35, 6.57)]) + [(26.6, 6.57), (26.6, 6.3), (22.3, 3.4)]
    h.prism("pitch-stair", "house", W_, "side", steps, (-7.18, -6.2), views="fp")
    h.mat("steel-turquoise")
    guard = route([(22.77, 7.75, -7.2), (22.77, 7.75, -6.14), (26.61, 7.75, -6.14), (26.61, 6.75, -6.14)], 0.3, 4 if rich else 3)
    h.tube("pitch-stair-guard", "house", K_, guard, 0.0302, {"front": [(6 if rich else 5, len(guard) - 1)], "plan": [(0, len(guard) - 1)]}, role="detail")


def cage(h, rich, fine, far, sign):
    """🌈️ Seven arches of one flat curve over the pitch, ridge and purlins, the net between."""
    half = [(-7.4, 7.85), (-7.353, 8.171), (-7.19, 8.522), (-6.85, 8.925), (-6.588, 9.145), (-6.248, 9.373), (-5.84, 9.596), (-5.354, 9.812), (-4.797, 10.015), (-4.198, 10.191), (-3.555, 10.343), (-2.875, 10.47), (-2.176, 10.567), (-1.455, 10.637), (-0.731, 10.679)]
    if not rich:
        half = [(-7.4, 7.85), (-7.339, 8.215), (-7.125, 8.617), (-6.661, 9.089), (-5.84, 9.596), (-4.654, 10.06), (-3.224, 10.409), (-1.637, 10.622)]
    curve = half + [(0.0, 10.693)] + [(-z, y) for z, y in half[::-1]]
    last = len(curve) - 1
    r = 0.0572
    h.mat("steel-turquoise")
    for i, x in enumerate((0.2, 3.9, 7.6, 11.3, 15.0, 18.7, 22.4) if not sign else (0.2, 7.6, 15.0, 22.4)):
        h.tube(f"fence-pipe-{i + 1}", "house", K_, [(x, y, z) for z, y in curve], r, {**({"front": [(0, last)]} if x == 22.4 else {}), "plan": [(0, last)]})
        h.flat("elevation", f"fence-pipe-{i + 1}", "house", K_, 7.4 + r, [hole((x - r, x + r), (7.85, 10.75))], "body")
    if not sign:
        h.pipe("fence-ridge", "house", K_, [(0.2, 10.693, 0.0), (22.4, 10.693, 0.0)], r)
        h.pipe("fence-purlin-north", "house", K_, [(0.2, 10.195, -4.18), (22.4, 10.195, -4.18)], r)
        h.pipe("fence-purlin-south", "house", K_, [(0.2, 10.195, 4.18), (22.4, 10.195, 4.18)], r, views="p")
    h.mat("net")
    if rich:
        thread = 0.012 if fine else 0.018
        for i, k in enumerate((2, 4, 6, 8, 11, 13) if fine else (3, 6, 11)):
            z, y = half[k]
            h.pipe(f"fence-net-cord-north-{i + 1}", "house", K_, [(0.2, y, z), (22.4, y, z)], thread, role="detail", views="ep")
            h.pipe(f"fence-net-cord-south-{i + 1}", "house", K_, [(0.2, y, -z), (22.4, y, -z)], thread, role="detail", views="p")
        for i in range(6 if fine else 0):
            x = 2.05 + 3.7 * i
            h.tube(f"fence-net-hoop-{i + 1}", "house", K_, [(x, y, z) for z, y in curve], thread, {"plan": [(0, last)]}, role="detail")
            h.flat("elevation", f"fence-net-hoop-{i + 1}", "house", K_, 7.4, [hole((x - thread, x + thread), (7.85, 10.7))], "detail")
        for i, (z, top) in enumerate(((-6.0, 9.5), (-4.5, 10.08), (-3.0, 10.43), (-1.5, 10.61), (0.0, 10.67), (1.5, 10.61), (3.0, 10.43), (4.5, 10.08), (6.0, 9.5))[:: 1 if fine else 2]):
            h.pipe(f"fence-net-gable-west-cord-{i + 1}", "house", K_, [(22.4, 6.75, z), (22.4, top, z)], thread, role="detail", views="f")
            h.pipe(f"fence-net-gable-east-cord-{i + 1}", "house", K_, [(0.2, 6.75, z), (0.2, top, z)], thread, role="detail", views="")
        for i, (y, reach) in enumerate(((8.6, 7.1), (9.5, 6.0)) if fine else ()):
            h.pipe(f"fence-net-gable-level-{i + 1}", "house", K_, [(22.4, y, -reach), (22.4, y, reach)], thread, role="detail", views="f")
        return
    inner = [(round(z * 0.996, 4), round(y - 0.03, 4)) for z, y in curve[::-1]]
    h.prism("fence-net-vault", "house", L_, "front", curve + inner, (0.2, 22.4), role="texture", views="", flags=("sheet",))
    for name, x in (("east", 0.2), ("west", 22.4)):
        h.prism(f"fence-net-gable-{name}", "house", L_, "front", curve, (x - 0.01, x + 0.01), role="texture", views="", flags=("sheet",))
    h.flat("elevation", "fence-net-vault", "house", L_, -7.4, [hole((0.2, 22.4), (7.85, 10.693))])
    h.flat("front", "fence-net-gable-west", "house", L_, 22.3, [curve])


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    walls(h, rich, fine, far, sign)
    openings(h, rich, fine, far, sign)
    rooms(h, rich)
    pitch(h, rich, fine, far, sign)
    cage(h, rich, fine, far, sign)
    h.mat("rope")
    h.member("swing-rope-north", "swing-seat", K_, (0.03, 0, -0.22), (2.25, 0, -0.22), 0.016)
    if not sign:
        h.member("swing-rope-south", "swing-seat", K_, (0.03, 0, 0.22), (2.25, 0, 0.22), 0.016)
    h.mat("timber")
    h.member("swing-seat-board", "swing-seat", K_, (2.265, -0.1, 0), (2.265, 0.1, 0), (0.04 if not sign else 0.1, 0.54))
    h.trim("p", "north-*", "south-*", "east-*", "children-*", "play-*", "gallery-*")
    h.trim("e", "south-*", "east-*", "children-*", "play-*", "gallery-*", "rail-glass-roof")
    h.trim("f", "north-*", "south-*", "east-*", "children-*")


draw, model = sheet(build, SLUG)
