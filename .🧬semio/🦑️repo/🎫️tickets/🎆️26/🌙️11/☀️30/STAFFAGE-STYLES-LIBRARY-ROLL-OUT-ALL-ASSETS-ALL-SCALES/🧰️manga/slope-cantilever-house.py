"""⛰️ Slope cantilever house in manga ink: white concrete of upright irregular ribs with black joints like speed lines, a living bar and a tower dug into a black hillside, the bedroom storey flying 10 m out over the terrace with seven chosen windows, propped at the tip by the one arched pipe in spot black, the swing hanging below, black pool water with white ripples."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "slope-cantilever-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the slope cantilever house: every wall, pane, joint between ribs, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hanghauses mit Auskragung gezeichnet und modelliert: jede Wand, Scheibe, Fuge zwischen Rippen, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Slope, levels, openings, the cantilever of 10 m, pool, swing and the pipe of 273 mm as measured on the realistic house of the same scale.", "Hang, Höhen, Öffnungen, die Auskragung von 10 m, Becken, Schaukel und das Rohr von 273 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The sand ochre skin is white paper; its upright ribs of irregular width stand between black joints, few and fast like speed lines, stopping at every window; the seven west and six east windows are black cuts in white frames, each where its bed, desk or bench wants it; the hill is spot black under a white lawn, the storey flies over a black shadow and the pipe carries its tip as one black arch from the footing to the head plate.", "Die sandockerfarbene Schale ist weißes Papier; ihre stehenden, unregelmäßig breiten Rippen stehen zwischen schwarzen Fugen, wenige und schnelle wie Geschwindigkeitslinien, die an jedem Fenster anhalten; die sieben West- und sechs Ostfenster sind schwarze Schnitte in weißen Rahmen, jedes dort, wo Bett, Tisch oder Bank es braucht; der Hang ist flächenschwarz unter weißem Rasen, das Geschoss fliegt über schwarzem Schatten und das Rohr trägt seine Spitze als ein schwarzer Bogen vom Fundament bis zur Kopfplatte."), PROPORTION, ("Each wall is one closed solid with its openings and one ribbed skin; the ribs are wider and fewer than in the realistic facade.", "Jede Wand ist ein geschlossener Körper mit ihren Öffnungen und einer gerippten Schale; die Rippen sind breiter und weniger als an der realistischen Fassade."), ("Interior, linings, sills, bolts, pool steps.", "Innenausbau, Laibungen, Fensterbänke, Schrauben, Beckentreppe.")),
    "100": (("The same house bolder: half as many and wider joints between the ribs, every window kept, one glint per large pane, one ripple, the pipe as one black arch.", "Dasselbe Haus kräftiger: halb so viele und breitere Fugen zwischen den Rippen, jedes Fenster bleibt, ein Glanz je großer Scheibe, eine Welle, das Rohr als ein schwarzer Bogen."), PROPORTION, ("The panes fill their openings; the garden stair keeps its five steps.", "Die Scheiben füllen ihre Öffnungen; die Gartentreppe behält fünf Stufen."), ("Interior, second glints, tufts.", "Innenausbau, zweite Glanzlichter, Büschel.")),
    "200": (("The massing on the hill: smooth white walls with the chosen windows as black cuts, shaded sides in 20 % tone, black soil and soffit, one glint on the front, the pipe as one black arch.", "Die Baumasse am Hang: glatte weiße Wände mit den gewählten Fenstern als schwarze Schnitte, Schattenseiten im 20-%-Raster, schwarzes Erdreich und schwarze Untersicht, ein Glanz auf der Front, das Rohr als ein schwarzer Bogen."), PROPORTION, ("The ribs close to a smooth wall.", "Die Rippen schließen sich zur glatten Wand."), ("Ribs, frames, middle post of the handrail, lower seat, pool trough.", "Rippen, Rahmen, mittlerer Pfosten des Handlaufs, unterer Sitzplatz, Überlaufrinne.")),
    "500": (("The sign of the house: a white tube flying out of a black hill above a black glass front, held by one black arch.", "Das Zeichen des Hauses: eine weiße Röhre, die über schwarzer Glasfront aus einem schwarzen Hang fliegt, gehalten von einem schwarzen Bogen."), PROPORTION, ("Four windows stand for each long side.", "Vier Fenster stehen für jede Längsseite."), ("Ribs, glints, ripples, railing, garden walls, rooflight.", "Rippen, Glanzlichter, Wellen, Geländer, Gartenmauern, Oberlicht.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed walls with real openings, the skin 30 mm in front with the joints cut through to black, 20 % tone on the east and south faces, a dark room behind every opening, black hill, soffit and panes, the pipe one loft along a quarter of an ellipse.", "Die Zeichnung 1:50 als Körper: geschlossene Wände mit echten Öffnungen, die Schale 30 mm davor mit bis ins Schwarz durchgeschnittenen Fugen, 20-%-Raster auf Ost- und Südflächen, hinter jeder Öffnung ein dunkler Raum, Hang, Untersicht und Scheiben schwarz, das Rohr ein Loft entlang einer Viertelellipse."), PROPORTION, ("Shading is geometry: the faces turned from the light carry a toned skin.", "Schattierung ist Geometrie: die vom Licht abgewandten Flächen tragen eine gerasterte Schale."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls with half as many joints.", "Die Zeichnung 1:100 als Körper: dieselben Wände mit halb so vielen Fugen."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth walls with their windows, the pipe one loft.", "Die Zeichnung 1:200 als Körper: glatte Wände mit ihren Fenstern, das Rohr ein Loft."), PROPORTION, ("One slab per wall.", "Eine Scheibe je Wand."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white slabs with black glass and window squares cut into them on a black hill, black pipe.", "Das Zeichen 1:500 als Körper: weiße Scheiben mit schwarzem Glas und eingeschnittenen Fensterquadraten auf schwarzem Hang, schwarzes Rohr."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})

WEST = [((-7.2, -6.8), (4.75, 5.15)), ((-4.75, -4.35), (4.55, 5.15)), ((-3.25, -2.85), (4.55, 5.15)), ((1.35, 1.75), (4.75, 5.15)), ((4.15, 4.55), (4.75, 5.15)), ((6.3, 6.9), (4.15, 4.75)), ((8.5, 9.1), (4.15, 4.75))]
EAST = [((-5.8, -4.6), (4.25, 5.45)), ((-2.8, -1.6), (4.25, 5.45)), ((2.2, 2.6), (4.75, 5.15)), ((4.0, 4.6), (4.25, 4.65)), ((6.3, 6.9), (4.15, 4.75)), ((8.5, 9.1), (4.15, 4.75))]


def signs(row):
    """🔲️ The four windows that stand for a long wall at 1:500, 50 mm larger all round."""
    return [((round(x[0] - 0.05, 3), round(x[1] + 0.05, 3)), (round(y[0] - 0.05, 3), round(y[1] + 0.05, 3))) for x, y in (row[0], row[1], row[4], row[-1])]


def rooms(h, rich):
    """🕳️ The dark hearts of tower, bar and tube: a room stays empty behind every opening; behind the great front the heart reaches from wall to wall."""
    h.mat("drywall")
    h.box("room-ground", "house", K_, (-7.6, -1.1), (-0.25, 2.95), (-2.6, 11.25), views="")
    h.prism("room-tube", "house", K_, "top", [(-7.3, -1.9), (6.93, -1.9), (6.93, -2.6), (7.03, -2.6), (7.03, 2.6), (6.93, 2.6), (6.93, 1.9), (-7.3, 1.9)], (3.35, 6.05), views="")
    if rich:
        h.mat("screed")
        h.box("room-ground-floor", "house", W_, (-7.6, -0.4), (-0.25, 0.15), (-2.6, 11.6), views="")


def ground(h, rich, fine, far, sign):
    lawn = W_
    h.mat("soil")
    for name, x, z in (("uphill", (-11, -8), (-7, 15.6)), ("west", (-8, 0), (-7, -3)), ("east", (-8, 0), (12, 15.6)), ("downhill", (6, 14), (-7, 15.6))):
        top = lambda v: 0.65 - v * 0.25
        h.prism(f"terrain-{name}", "site", K_, "side", [(x[0], -3.85), (x[1], -3.85), (x[1], top(x[1])), (x[0], top(x[0]))], z, role3="ground", views="ef")
        h.mat("lawn")
        h.prism(f"lawn-{name}", "site", lawn, "side", [(x[0], top(x[0])), (x[1], top(x[1])), (x[1], top(x[1]) + 0.1), (x[0], top(x[0]) + 0.1)], z, role3="ground", views="ef")
        h.box(f"meadow-{name}", "site", lawn, x, (-6, -5), z, views="p", d3=False)
        h.mat("soil")
    terrace = [(0, -5.6), (6, -5.6), (6, 3.75), (2.5, 3.75), (2.5, 11.25), (6, 11.25), (6, 14.6), (0, 14.6)]
    h.prism("terrain-terrace", "site", K_, "top", terrace, (-3.85, -0.1), role3="ground")
    for name, z in (("west", (-7, -5.6)), ("east", (14.6, 15.6))):
        h.prism(f"terrain-flank-{name}", "site", K_, "side", [(0, -3.85), (6, -3.85), (6, -0.85), (0, 0.65)], z, role3="ground", views="ef")
        h.mat("lawn")
        h.prism(f"lawn-flank-{name}", "site", lawn, "side", [(0, 0.65), (6, -0.85), (6, -0.75), (0, 0.75)], z, role3="ground", views="ef")
        h.box(f"meadow-flank-{name}", "site", lawn, (0, 6), (-6, -5), z, views="p", d3=False)
        h.mat("soil")
    h.box("terrain-under-cellar", "site", K_, (-8, 0), (-3.85, -3.35), (-3, 3), role3="ground", views="")
    h.box("terrain-under-bar", "site", K_, (-8, 0), (-3.85, -0.25), (3, 12), role3="ground", views="")
    h.box("terrain-under-pool", "site", K_, (2.5, 6), (-3.85, -1.67), (3.75, 11.25), role3="ground", views="")
    h.mat("paving")
    h.prism("terrace", "site", W_, "top", terrace, (-0.1, 0), role3="ground")
    if rich:
        h.box("terrace-path", "site", L_, (2.4, 3.6), (-0.2, 0.16), (-7, -5.6), role3="ground")
    h.face("cast-shadow", "site", K_, "T", 0.0, [(0, -3), (2.5, -0.5), (6, -0.5), (6, 3.7), (2.5, 3.7), (2.5, 14.2), (0, 12)], role3="ground")
    if not sign:
        h.mat("concrete")
        h.prism("garden-wall-west", "site", W_, "top", [(0, -3), (0, -5.6), (2.4, -5.6), (2.4, -5.35), (0.25, -5.35), (0.25, -3)], (0, 0.9), role3="ground")
        h.prism("garden-wall-east", "site", W_, "top", [(0, 12), (0.25, 12), (0.25, 14.35), (5.75, 14.35), (5.75, 14.6), (0, 14.6)], (0, 0.9), role3="ground")
    if fine:
        h.mat("lawn")
        for i, (x, z, y, tall) in enumerate([(-10.6, -5.5, 3.4, 0.22), (-5.1, -6.6, 2.025, 0.18), (9.2, 9.0, -1.55, 0.2), (-2.3, 13.4, 1.325, 0.18), (13.4, 9.0, -2.6, 0.22), (-10.4, 8.3, 3.35, 0.16), (7.6, 12.8, -1.15, 0.18), (-6.8, -4.2, 2.45, 0.16)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, y, z), (x - 0.07, y + tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, y, z), (x + 0.16, y + tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("pool-shell", "site", W_, "top", hole((2.5, 6), (3.75, 11.25)), (-1.42, 0.0), [hole((2.75, 5.75), (4.0, 11.0))])
    h.box("pool-floor", "site", W_, (2.5, 6), (-1.67, -1.42), (3.75, 11.25), d3=not sign, views="")
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (2.75, 5.75), (-1.42, -0.04), (4.0, 11.0), role="glazing", role3="ground")
    zig = lambda x, z, n, w: [(x + (0.2 if i % 2 else 0), z + 0.6 * i) for i in range(n)] + [(x - w + (0.2 if i % 2 else 0), z + 0.6 * i) for i in reversed(range(n))]
    for i, (x, z, n, w) in enumerate([(3.5, 4.8, 6, 0.09), (4.7, 6.4, 7, 0.11), (4.0, 8.2, 4, 0.08)][: 3 if fine else 0 if sign else 1]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.04, zig(x, z, n, w if fine else 0.14 if rich else 0.2), role3="ground")
    if rich:
        h.mat("concrete")
        h.box("pool-trough", "site", W_, (6, 6.5), (-1.25, -0.75), (3.75, 11.25), role3="ground")
        h.mat("water")
        h.face("pool-trough-water", "site", K_, "T", -0.75, hole((6.08, 6.36), (3.9, 11.1)), role3="ground")
        h.mat("concrete")
        h.box("pipe-footing", "site", W_, (12.35, 13.25), (-3.34, -2.31), (-2.25, -1.35))
        h.mat("paving")
        h.prism("lower-path", "site", L_, "top", [(9.52, -3.8), (10.52, -3.8), (10.52, 4.0), (11.02, 4.0), (11.02, 7.0), (9.02, 7.0), (9.02, 4.0), (9.52, 4.0)], (-2.05, -1.6), role3="ground")
    if not sign:
        h.mat("concrete")
        n = 9 if fine else 5 if rich else 4
        steps = [(6, -0.155)] + [q for k in range(n) for q in ((6 + 3.51 * (k + 1) / n, -0.155 - 1.548 * k / n), (6 + 3.51 * (k + 1) / n, -0.155 - 1.548 * (k + 1) / n))] + [(10.52, -1.703), (10.52, -2.33), (6, -1.2)]
        h.prism("garden-steps", "site", W_, "side", steps, (-5.0, -3.8), role3="ground")
        h.mat("steel")
        h.prism("garden-steps-rail", "site", K_, "side", [(5.8, 0.977), (9.82, -0.96), (9.82, -0.9), (5.8, 1.037)], (-4.96, -4.92))
        for i, (x, y) in enumerate(((5.86, (0, 0.96)), (7.74, (-0.93, 0.05)), (9.72, (-1.705, -0.91)))[:: 1 if rich else 2]):
            h.box(f"garden-steps-post-{i + 1}", "site", K_, (x, x + 0.04), y, (-4.96, -4.92))


def walls(h, rich, fine, far, sign):
    """🧱️ One ribbed skin round tower, tube and bar: joints typed one by one, never at one distance."""
    pick = lambda row: [hole(*o) for o in (row if not sign else signs(row))]
    joints = [-7.62, -6.55, -6.1, -5.38, -5.08, -4.05, -3.62, -2.42, -2.1, -1.52, -0.68, -0.3, 0.42, 0.95, 2.05, 2.36, 3.02, 3.72, 4.98, 5.3, 5.92, 7.18, 7.52, 7.95, 9.36]
    row = []
    if fine:
        row = [(c, 0.05 if i % 3 else 0.09) for i, c in enumerate(joints)]
    elif rich:
        row = [(c, 0.11 if i % 2 else 0.08) for i, c in enumerate(joints[::2])]
    top, m = 6.6, 0.09 if fine else 0.12
    west, east = pick(WEST), pick(EAST)
    h.mat("skin")
    long = [(-8, -3.35), (0, -3.35), (0, 2.95), (10, 2.95), (10, 6.65), (-8, 6.65)]
    ground = lambda x: max(0.9 - x * 0.25, 0.9) if x < 0 else 3.02
    h.clad("west-wall", "house", "S", long, -3.0, west, grooves(row, ground, top, west, m), W_, K_)
    h.clad("east-wall", "house", "N", long, 3.0, east, grooves(row, lambda x: 3.8 if x < 0.1 else 3.02, top, east, m), W_, K_, L_)
    bath = [] if sign else [hole((-1.9, -1.1), (4.75, 5.75))]
    across = [(-2.3, 0.05), (-1.5, 0.09), (-0.72, 0.05), (0.1, 0.05), (0.55, 0.09), (1.5, 0.05), (1.9, 0.05), (2.35, 0.09)] if fine else [(-2.2, 0.1), (-0.6, 0.1), (0.6, 0.1), (1.9, 0.1)] if rich else []
    h.clad("north-wall", "house", "W", hole((-2.6, 2.6), (-3.35, 6.65)), -8.0, bath, grooves(across, 2.95, top, bath, m), W_, K_)
    tower = [hole((-1.2, -0.1), (0.15, 2.55)), hole((0.2, 1.3), (0.15, 2.55))]
    h.clad("south-wall", "house", "E", hole((-2.6, 2.6), (-3.35, 2.95)), 0.0, tower, grooves([(-2.3, 0.05), (-1.75, 0.09), (1.72, 0.05), (2.3, 0.09)] if fine else [(-1.9, 0.1), (2.0, 0.1)] if rich else [], 0.08, 2.88, tower, m), W_, K_, L_)
    bar = [hole((3.25, 6.8), (0.15, 2.55)), hole((7.2, 11.2), (0.15, 2.55))]
    h.clad("north-bar-wall", "house", "W", hole((3, 11.6), (-0.25, 3.7)), -8.0, [], grooves([(3.8, 0.05), (4.3, 0.09), (5.6, 0.05), (6.9, 0.09), (7.3, 0.05), (8.8, 0.05), (9.9, 0.09), (10.9, 0.05)] if fine else [(4.3, 0.1), (6.9, 0.1), (9.6, 0.1)] if rich else [], 2.95, 3.64, [], m), W_, K_)
    h.clad("south-bar-wall", "house", "E", hole((3, 11.6 if rich or h.m else 12), (-0.25, 3.7)), 0.0, bar, grooves([(3.6, 0.05), (4.05, 0.09), (4.9, 0.05), (5.7, 0.05), (6.1, 0.09), (7.0, 0.05), (7.6, 0.09), (8.7, 0.05), (9.0, 0.05), (9.9, 0.09), (10.7, 0.05), (11.4, 0.05)] if fine else [(4.05, 0.1), (5.6, 0.1), (7.0, 0.1), (8.6, 0.1), (9.9, 0.1), (11.4, 0.1)] if rich else [], 2.63, 3.64, [], m), W_, K_, L_)
    h.box("tower-front", "house", W_, (-0.45, -0.41), (0.0, 2.95), (-3, 3), views="f", d3=False)
    if rich or h.m:
        h.box("bar-end-front", "house", W_, (-0.4, 0), (-0.25, 3.7), (11.6, 12), views="f", d3=False)
    end = [] if sign else [hole((-3.4, -1.0), (1.55, 2.55))]
    h.clad("east-end-wall", "house", "N", hole((-8, 0), (-0.25, 3.7)), 12.0, end, grooves([(-7.4, 0.05), (-6.6, 0.09), (-6.2, 0.05), (-5.0, 0.05), (-4.3, 0.09), (-3.75, 0.05), (-0.7, 0.05), (-0.35, 0.09)] if fine else [(-6.6, 0.1), (-5.0, 0.1), (-3.9, 0.1), (-0.5, 0.1)] if rich else [], lambda x: 0.85 - x * 0.25, 3.64, end, m), W_, K_, L_)

    h.box("cantilever-slab", "cantilever", W_, (0, 9.6), (2.98, 3.35), (-2.6, 2.6), views="")
    h.box("soffit", "house", K_, (0.0, 9.97), (2.89, 2.98), (-2.97, 2.97), views="")
    h.box("tip-sill", "house", L_, (9.6, 10), (2.95, 3.35), (-2.6, 2.6), views="")
    h.box("tip-beam", "house", L_, (9.6, 10), (6.05, 6.65), (-2.6, 2.6), views="")
    h.prism("tip-frame", "house", W_, "front", hole((-3, 3), (2.95, 6.65)), (9.6, 10), [hole((-2.6, 2.6), (3.35, 6.05))], views="f", d3=False)
    if rich:
        h.face("tip-shade", "house", L_, "E", 10.0, hole((-3, -2.6), (2.95, 6.65)), d2=False)
        h.face("tip-shade-east", "house", L_, "E", 10.0, hole((2.6, 3), (2.95, 6.65)), d2=False)
        h.face("cantilever-shadow-on-wall", "house", K_, "E", 0, [(-3, 2.95), (3, 2.95), (3, 2.62), (-2.6, 2.62), (-3, 2.9)])

    h.mat("roof-gravel")
    h.box("bar-roof", "house", W_, (-7.6, -0.4), (2.95, 3.4), (3, 11.6), views="p")
    h.box("box-roof", "house", W_, (-7.6, 9.6), (6.05, 6.5), (-2.6, 2.6), views="p")
    h.mat("aluminium")
    h.prism("box-coping", "house", W_, "top", hole((-8.02, 10.02), (-3.02, 3.02)), (6.65, 6.68), [hole((-7.6, 9.6), (-2.6, 2.6))])
    h.prism("bar-coping", "house", W_, "top", [(-8.02, 3.0), (-7.6, 3.0), (-7.6, 11.6), (-0.4, 11.6), (-0.4, 3.0), (0.02, 3.0), (0.02, 12.02), (-8.02, 12.02)], (3.7, 3.73))
    if not sign:
        h.face("tower-shadow-on-bar-roof", "house", K_, "T", 3.4, [(-7.6, 3.0), (-0.4, 3.0), (-0.4, 3.75), (-6.85, 3.75)])
        h.face("parapet-shadow-roof", "house", K_, "T", 6.5, [(-7.6, 2.6), (9.6, 2.6), (9.3, 2.3), (-7.3, 2.3), (-7.3, -2.3), (-7.6, -2.6)])
        h.mat("glass")
        h.box("rooflight", "house", K_, (-6.17, -4.73), (3.4, 3.7), (3.88, 6.52), role="glazing", views="p")


def openings(h, rich, fine, far, sign):
    h.mat("glass")
    g, frame = 0.06 if fine else 0.0, "aluminium"
    proud = 0.01 if g else 0.0
    h.pane("hall-glazing", "house", "E", (-1.2, -0.1), (0.15, 2.55), (-0.16, -0.12), g, frame)
    h.pane("dining-glazing", "house", "E", (3.25, 6.8), (0.15, 2.55), (-0.16, -0.12), g, frame)
    h.pane("living-glazing", "house", "E", (7.2, 11.2), (0.15, 2.55), (-0.16, -0.12), g, frame)
    h.pane("front-glazing-fixed-west", "cantilever", "E", (-2.6, -1.3), (3.35, 6.05), (7.551, 7.599))
    h.pane("front-glazing-fixed-east", "cantilever", "E", (1.3, 2.6), (3.35, 6.05), (7.551, 7.599))
    h.box("glazing-panel-west-glass", "glazing-panel-west", K_, (7.476, 7.524), (3.35, 6.05), (-1.29, -0.01), role="glazing", views="")
    h.box("glazing-panel-east-glass", "glazing-panel-east", K_, (7.476, 7.524), (3.35, 6.05), (0.01, 1.29), role="glazing", views="")
    h.body("glazing-panel-west", "glazing-panel-west", K_, ["glazing-panel-west-glass"], (-1.29, 7.524, 6.05))
    h.body("glazing-panel-east", "glazing-panel-east", K_, ["glazing-panel-east-glass"], (0.01, 7.524, 6.05))
    h.flat("front", "loggia-depth", "house", K_, 7.4, [hole((-2.6, 2.6), (3.35, 6.05))], "body")
    for i, (x, y) in enumerate(WEST if not sign else signs(WEST)):
        h.pane(f"beam-window-west-{i + 1}", "house", "S", x, y, (-2.88, -2.84), g, frame)
    for i, (x, y) in enumerate(EAST if not sign else signs(EAST)):
        h.pane(f"beam-window-east-{i + 1}", "house", "N", x, y, (2.84, 2.88), g, frame)
    if not sign:
        h.pane("bath-window", "house", "W", (-1.9, -1.1), (4.75, 5.75), (-7.88, -7.84), g, frame)
        h.pane("living-east-window", "house", "N", (-3.4, -1.0), (1.55, 2.55), (11.84, 11.88), g, frame)
        h.mat("safety-glass")
        h.box("loggia-railing", "cantilever", L_, (9.88, 9.9), (3.35, 4.45), (-2.6, 2.6), role="glazing", flags=("sheet",))
    h.mat("oak")
    h.box("entrance-door", "house", W_, (-0.16, -0.08), (0.15, 2.55), (0.2, 1.3), role="detail")
    if fine:
        h.face("entrance-door-handle", "house", K_, "E", -0.08, K([(0.38, 1.1), (0.36, 1.25), (0.38, 1.4)], 0.035).points)
    h.mat("glass")
    tall = (0.15 + g, 2.55 - g)
    if not sign:
        h.glint("front-glint-1", "cantilever", "E", 7.599, 1.6, (3.35, 6.05), 0.24, 0.6)
    if rich:
        h.glint("front-glint-2", "cantilever", "E", 7.599, -2.3, (3.35, 6.05), 0.2, 0.6)
        h.glint("living-glint-1", "house", "E", -0.12 + proud, 7.8, tall, 0.24, 0.7)
        h.glint("dining-glint-1", "house", "E", -0.12 + proud, 3.8, tall, 0.22, 0.7)
        h.box("dining-mullion", "house", W_, (-0.13, -0.09), tall, (4.99, 5.07), role="detail", views="f")
        h.box("living-mullion", "house", W_, (-0.13, -0.09), tall, (9.16, 9.24), role="detail", views="f")
    if fine:
        h.glint("hall-glint-1", "house", "E", -0.11, -0.95, tall, 0.16, 0.6)
        h.glint("living-glint-2", "house", "E", -0.11, 8.2, tall, 0.08, 0.7)
        h.glint("living-glint-3", "house", "E", -0.11, 9.7, tall, 0.2, 0.7)
        h.glint("dining-glint-2", "house", "E", -0.11, 5.5, tall, 0.12, 0.7)
        h.glint("front-glint-3", "cantilever", "E", 7.599, 1.95, (3.35, 6.05), 0.08, 0.6)
        h.mat("safety-glass")
        h.box("roof-guard-north", "house", L_, (-7.96, -7.94), (3.73, 4.3), (3.0, 11.94), role="glazing", views="", flags=("sheet",))
        h.box("roof-guard-east", "house", L_, (-7.96, -6.0), (3.73, 4.3), (11.94, 11.96), role="glazing", views="", flags=("sheet",))


def pipe(h, rich, fine, far):
    """🧵️ The one arch: plumb out of its footing, a quarter of an ellipse, level under the soffit."""
    n = 20 if fine else 16 if rich else 10 if far else 8
    line = [(9.3 + 3.5 * math.cos(math.pi / 2 * i / n), -2.308 + 5.031 * math.sin(math.pi / 2 * i / n), -1.8) for i in range(n + 1)] + [(8.9, 2.723, -1.8)]
    h.mat("red-steel")
    h.tube("red-pipe", "pipe", K_, line, 0.1365, {"elevation": [(0, n + 1)], "front": [(0, n + 1)], "plan": [(0, n + 1)]})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    walls(h, rich, fine, far, sign)
    openings(h, rich, fine, far, sign)
    rooms(h, rich)
    pipe(h, rich, fine, far)
    h.mat("rope")
    h.member("swing-rope-a", "swing-seat", K_, (0, 0, 0.22), (2.42, 0, 0.22), 0.016)
    if rich:
        h.member("swing-rope-b", "swing-seat", K_, (0, 0, -0.22), (2.42, 0, -0.22), 0.016)
    h.mat("oak")
    h.member("swing-seat", "swing-seat", K_, (2.435, -0.1, 0), (2.435, 0.1, 0), (0.03 if not sign else 0.1, 0.5))
    h.trim("e", "beam-window-east*", "hall-glazing*", "dining-glazing*", "living-glazing*", "entrance-door", "front-glazing*", "living-east*", "loggia-railing")
    h.trim("f", "beam-window*", "bath-window*", "living-east*")
    h.trim("p", "beam-window*", "bath-window*", "living-east*", "hall-glazing*", "dining-glazing*", "living-glazing*", "front-glazing*", "entrance-door", "loggia-railing")

    h.trim("e", "glazing-panel*")
    if not fine:
        h.trim("f", "pool-water", "terrace", "terrain-uphill", "terrain-west", "terrain-east", "bar-coping")
    if sign:
        h.trim("f", "glazing-panel*", "front-glazing*", "swing-rope-a", "pool-shell")
        h.trim("e", "swing-rope-a", "pool-water")
        h.flat("front", "front-glass", "cantilever", K_, 7.6, [hole((-2.6, 2.6), (3.35, 6.05))], role="glazing")


draw, model = sheet(build, SLUG)
