"""⛰️ Slope cantilever house in manga ink: a white tower dug into a black hillside, its upper storey flying 10 m out over the terrace as a tube with rows of tiny black windows, propped at the tip by the one curved pipe in 50 % tone, the swing hanging below, black pool water with white ripples."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "slope-cantilever-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the slope cantilever house: every wall, pane, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hang-Kragarm-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, slope, openings, the cantilever of 10 m, the pipe of 273 mm, pool, swing and garden walls as measured on the realistic house of the same scale.", "Grundriss, Höhen, Hang, Öffnungen, die Auskragung von 10 m, das Rohr von 273 mm, Becken, Schaukel und Gartenmauern wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("A white tower with a firm contour in a spot-black hillside whose lawn is a white band with tufts: the upper storey flies out as a tube with fourteen tiny black windows in white frames per side, black soffit and black cast shadow on the terrace, the glass front black with diagonal glints behind a loggia, the curved pipe as the only 50 % tone, the swing as two black ropes and a black seat on its bone, black pool water with white zigzag ripples in a white rim.", "Ein weißer Turm mit fester Kontur in flächenschwarzem Hang, dessen Rasen ein weißes Band mit Büscheln ist: das Obergeschoss fliegt als Röhre mit vierzehn winzigen schwarzen Fenstern in weißen Rahmen je Seite hinaus, schwarze Untersicht und schwarzer Schlagschatten auf der Terrasse, die Glasfront schwarz mit diagonalem Glanz hinter einer Loggia, das gebogene Rohr als einziger 50-%-Raster, die Schaukel als zwei schwarze Seile und schwarzer Sitz an ihrem Knochen, schwarzes Beckenwasser mit weißen Zickzackwellen in weißem Rand."), PROPORTION, ("Each wall is one white slab with its openings; the hillside is black earth under a thin white lawn; frames are white boxes behind the panes.", "Jede Wand ist eine weiße Scheibe mit ihren Öffnungen; der Hang ist schwarze Erde unter dünnem weißem Rasen; Rahmen sind weiße Kästen hinter den Scheiben."), ("Interior walls, stairs, doors, kitchen, wall layers, pool steps and gutter, path paving.", "Innenwände, Treppen, Türen, Küche, Wandschichten, Beckenstufen und Rinne, Wegbelag.")),
    "100": (("The same house bolder: all openings kept, frames only on the large panes, one glint per large pane, one ripple, the pipe of 25 sections.", "Dasselbe Haus kräftiger: alle Öffnungen bleiben, Rahmen nur an den großen Scheiben, ein Glanz je großer Scheibe, eine Welle, das Rohr aus 25 Schnitten."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, door handle, small glints, pool rim joint.", "Innenausbau, Türgriff, kleine Glanzlichter, Fuge des Beckenrands.")),
    "200": (("The massing: white tower and tube with the rows of tiny windows as black squares, black glass front, black soffit, one black cast shadow, black pool with one ripple, swing on its bone, pipe in 50 % tone, black hillside under the white lawn band.", "Die Baumasse: weißer Turm und Röhre mit den Reihen winziger Fenster als schwarze Quadrate, schwarze Glasfront, schwarze Untersicht, ein schwarzer Schlagschatten, schwarzes Becken mit einer Welle, Schaukel an ihrem Knochen, Rohr im 50-%-Raster, schwarzer Hang unter dem weißen Rasenband."), PROPORTION, ("Panes fill their openings; the pipe has 11 sections.", "Scheiben füllen ihre Öffnungen; das Rohr hat 11 Schnitte."), ("Frames, tufts, roof shadows, pool rim, door.", "Rahmen, Büschel, Dachschatten, Beckenrand, Tür.")),
    "500": (("The sign: a white upright with a long white arm over a black stepped hillside, black soffit, each row of tiny windows as four enlarged black squares, black glass at the tip and on the terrace front, the pipe as one black curved stroke, the swing as one black stroke, black pool, lawn in 20 % screentone.", "Das Zeichen: ein weißer Stehender mit langem weißem Arm über schwarzem gestuftem Hang, schwarze Untersicht, jede Reihe winziger Fenster als vier vergrößerte schwarze Quadrate, schwarzes Glas an der Spitze und an der Terrassenfront, das Rohr als ein schwarzer gebogener Strich, die Schaukel als ein schwarzer Strich, schwarzes Becken, Rasen im 20-%-Raster."), PROPORTION, ("Walls are solid plates with only the large openings; the pipe has 7 sections; one rope.", "Wände sind massive Scheiben mit nur den großen Öffnungen; das Rohr hat 7 Schnitte; ein Seil."), ("Tiny windows, glints, ripples, railing glass, garden walls, study window.", "Winzige Fenster, Glanzlichter, Wellen, Brüstungsglas, Gartenmauern, Studiofenster.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints and ripples 5 mm proud, 20 % plates on the north and east faces, black plates for soffit and cast shadows, the pipe a 50 % tone loft of 25 sections on its bone, the swing two black capsules and a black board on the swing bone, the sliding panes black boxes on their bones.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter und Wellen 5 mm vorstehend, 20-%-Platten auf Nord- und Ostflächen, schwarze Platten für Untersicht und Schlagschatten, das Rohr ein 50-%-Loft aus 25 Schnitten an seinem Knochen, die Schaukel zwei schwarze Kapseln und ein schwarzes Brett am Schaukelknochen, die Schiebescheiben schwarze Kästen an ihren Knochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs and panes, fewer glints, ripples and tufts, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben und Gläser, weniger Glanzlichter, Wellen und Büschel, Platten 8 mm vorstehend."), PROPORTION, ("The hillside is black prisms under thin white lawn prisms.", "Der Hang besteht aus schwarzen Prismen unter dünnen weißen Rasenprismen."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, pipe loft of 11 sections, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Rohr-Loft aus 11 Schnitten, Platten 15 mm vorstehend."), PROPORTION, ("One shadow plate on the terrace.", "Eine Schattenplatte auf der Terrasse."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: solid white wall plates with black glass, black soffit, black pool and pipe, 20 % lawn on the black hillside, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: massive weiße Wandscheiben mit schwarzem Glas, schwarze Untersicht, schwarzes Becken und Rohr, 20-%-Rasen auf schwarzem Hang, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    tiny_house = [(-7.2, -6.8), (-5.95, -5.55), (-4.7, -4.3), (-3.45, -3.05), (-2.2, -1.8), (-0.95, -0.55)]
    tiny_bridge = [(0.3, 0.7), (1.55, 1.95), (2.8, 3.2), (4.05, 4.45), (5.3, 5.7), (6.55, 6.95), (7.8, 8.2), (9.05, 9.45)]
    band = (4.75, 5.15)
    lawn = L_ if sign else W_

    h.mat("soil")
    h.prism("terrain-uphill", "site", K_, "side", [(-12, -4.5), (-8, -4.5), (-8, 2.65), (-12, 3.65)], (-8, 15), role3="ground")
    h.prism("terrain-west", "site", K_, "side", [(-8, -4.5), (0, -4.5), (0, 0.65), (-8, 2.65)], (-8, -3), role3="ground")
    h.prism("terrain-east", "site", K_, "side", [(-8, -4.5), (0, -4.5), (0, 0.65), (-8, 2.65)], (11, 15), role3="ground")
    h.prism("terrain-downhill", "site", K_, "side", [(6, -4.5), (16, -4.5), (16, -3.35), (6, -0.85)], (-8, 15), role3="ground")
    terrace = [(0, -8), (6, -8), (6, 3.55), (2.25, 3.55), (2.25, 10.75), (6, 10.75), (6, 15), (0, 15)]
    h.prism("terrain-terrace", "site", K_, "top", terrace, (-4.5, -0.1), role3="ground")
    h.box("terrain-under-cellar", "site", K_, (-8, 0), (-4.5, -3.15), (-3, 3), role3="ground", views="")
    h.box("terrain-under-bar", "site", K_, (-8, 0), (-4.5, -0.25), (3, 11), role3="ground", views="")
    h.box("terrain-under-pool", "site", K_, (2.25, 6), (-4.5, -1.67), (3.55, 10.75), role3="ground", views="")
    h.mat("lawn")
    h.prism("lawn-uphill", "site", lawn, "side", [(-12, 3.65), (-8, 2.65), (-8, 2.75), (-12, 3.75)], (-8, 15), role3="ground")
    h.prism("lawn-west", "site", lawn, "side", [(-8, 2.65), (0, 0.65), (0, 0.75), (-8, 2.75)], (-8, -3), role3="ground")
    h.prism("lawn-east", "site", lawn, "side", [(-8, 2.65), (0, 0.65), (0, 0.75), (-8, 2.75)], (11, 15), role3="ground")
    h.prism("lawn-downhill", "site", lawn, "side", [(6, -0.85), (16, -3.35), (16, -3.25), (6, -0.75)], (-8, 15), role3="ground")
    h.mat("paving")
    h.prism("terrace", "site", W_, "top", terrace, (-0.1, 0), role3="ground")
    h.face("cast-shadow", "site", K_, "T", 0.0, [(0, -3), (2.5, -0.5), (6, -0.5), (6, 3.5), (2.25, 3.5), (2.25, 13.2), (0, 11)], role3="ground")
    if rich:
        h.mat("concrete")
        h.box("garden-wall-west", "site", W_, (0, 0.25), (0, 0.9), (-8, -3), role3="ground")
        h.box("garden-wall-east", "site", W_, (0, 0.25), (0, 0.9), (11, 15), role3="ground")
    if rich:
        h.mat("lawn")
        tufts = [(-10.6, -5.5, 3.4, 0.22), (-5.1, -6.6, 2.025, 0.18), (9.2, -4.9, -1.55, 0.2), (-2.3, 13.4, 1.325, 0.18), (13.4, 9.0, -2.6, 0.22), (-11.2, 8.3, 3.55, 0.16), (7.6, 12.8, -1.15, 0.18), (-6.8, -4.2, 2.45, 0.16)]
        for i, (x, z, y, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, y, z), (x - 0.07, y + tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, y, z), (x + 0.16, y + tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("pool-shell", "site", W_, "top", hole((2.25, 6), (3.55, 10.75)), (-1.42, -0.05), [hole((2.5, 5.75), (3.8, 10.5))])
    h.box("pool-floor", "site", W_, (2.25, 6), (-1.67, -1.42), (3.55, 10.75))
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (2.5, 5.75), (-1.42, -0.06), (3.8, 10.5), role="glazing", role3="ground")
    zig = lambda x, z, n, w: [(x + (0.2 if i % 2 else 0), z + 0.6 * i) for i in range(n)] + [(x - w + (0.2 if i % 2 else 0), z + 0.6 * i) for i in reversed(range(n))]
    ripples = [(3.4, 4.6, 6, 0.09), (4.6, 6.2, 7, 0.11), (3.9, 8.0, 4, 0.08)]
    for i, (x, z, n, w) in enumerate(ripples[: 3 if fine else 0 if sign else 1]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.06, zig(x, z, n, w if fine else 0.14 if mid else 0.2), role3="ground")

    h.mat("concrete")
    tower = hole((-8, 0), (-3.15, 6.65))
    bridge = hole((0, 10), (2.95, 6.65))
    tiny_h = [] if sign else [hole(x, band) for x in tiny_house]
    tiny_b = [] if sign else [hole(x, band) for x in tiny_bridge]
    study = [] if sign else [hole((-0.2, 1.4), (4.25, 5.55))]
    south = [hole((-2.2, -0.2), (0.15, 2.55)), hole((0.3, 1.3), (0.15, 2.25))]
    bar = [hole((3.3, 6.1), (0.15, 2.55)), hole((6.9, 10.3), (0.15, 2.55))]
    h.prism("west-wall", "house", W_, "side", tower, (-3, -2.6), tiny_h, region="wall-west")
    h.prism("east-wall", "house", W_, "side", tower, (2.6, 3), tiny_h, region="wall-east")
    h.prism("west-bridge-wall", "cantilever", W_, "side", bridge, (-3, -2.6), tiny_b, region="wall-west")
    h.prism("east-bridge-wall", "cantilever", W_, "side", bridge, (2.6, 3), tiny_b, region="wall-east")
    h.prism("north-wall", "house", W_, "front", hole((-2.6, 2.6), (-3.15, 6.65)), (-8, -7.6), study, region="wall-north")
    h.prism("south-wall", "house", W_, "front", hole((-2.6, 2.6), (-3.15, 2.95)), (-0.4, 0), south, region="wall-south")
    h.box("north-bar-wall", "house", W_, (-8, -7.6), (-0.25, 3.7), (3, 10.6), region="wall-north")
    h.prism("south-bar-wall", "house", W_, "front", hole((3, 10.6), (-0.25, 3.7)), (-0.4, 0), bar, region="wall-south")
    h.box("east-end-wall", "house", W_, (-8, 0), (-0.25, 3.7), (10.6, 11), region="wall-east")
    h.box("bar-roof", "house", W_, (-7.6, -0.4), (2.95, 3.4), (3, 10.6), region="roof")
    h.box("box-roof", "house", W_, (-7.6, 0), (6.05, 6.5), (-2.6, 2.6), region="roof")
    h.box("cantilever-roof", "cantilever", W_, (0, 9.75), (6.05, 6.5), (-2.6, 2.6), region="roof")
    h.box("roof-fascia", "cantilever", W_, (9.75, 10), (6.05, 6.65), (-2.6, 2.6))
    h.box("cantilever-slab", "cantilever", W_, (0, 10), (2.95, 3.35), (-2.6, 2.6))
    h.face("soffit-shadow", "cantilever", K_, "U", 2.95, hole((0, 10), (-3, 3)))
    if not sign:
        h.face("tower-shadow-on-bar-roof", "house", K_, "T", 3.4, [(-7.6, 3.0), (-0.4, 3.0), (-0.4, 5.6), (-5.0, 5.6)])
    if rich:
        h.face("cantilever-shadow-on-wall", "house", K_, "E", 0, [(-3, 2.95), (3, 2.95), (3, 2.62), (-2.6, 2.62), (-3, 2.9)])
        h.face("parapet-shadow-roof", "house", K_, "T", 6.5, [(-7.6, -2.6), (0, -2.6), (0, -2.3), (-7.3, -2.3), (-7.3, 2.3), (-7.6, 2.6)])
        if fine:
            h.face("parapet-shadow-cantilever", "cantilever", K_, "T", 6.5, [(0, -2.6), (9.75, -2.6), (9.45, -2.3), (0, -2.3)])
    h.face("shade-east-wall", "house", L_, "N", 3, hole((-8, 0), (3.7, 6.65)), tiny_h)
    h.face("shade-east-bridge", "cantilever", L_, "N", 3, bridge, tiny_b)
    h.face("shade-east-end", "house", L_, "N", 11, [(-8, 2.75), (0, 0.75), (0, 3.7), (-8, 3.7)])
    h.face("shade-south-wall", "house", L_, "E", 0, hole((-3, 3), (0, 2.95)), south, d2=False)
    h.face("shade-south-bar", "house", L_, "E", 0, hole((3, 11), (0, 3.7)), bar, d2=False)
    h.face("shade-tip", "cantilever", L_, "E", 10, hole((-3, 3), (2.95, 6.65)), [hole((-2.6, 2.6), (3.35, 6.05))], d2=False)

    h.mat("glass")
    h.pane("hall-glazing", "house", "E", (-2.2, -0.2), (0.15, 2.55), (-0.14, -0.1), gap, "aluminium")
    h.pane("bedroom-glazing", "house", "E", (3.3, 6.1), (0.15, 2.55), (-0.14, -0.1), gap, "aluminium")
    h.pane("master-glazing", "house", "E", (6.9, 10.3), (0.15, 2.55), (-0.14, -0.1), gap, "aluminium")
    h.pane("front-glazing-fixed-west", "cantilever", "E", (-2.6, -1.3), (3.35, 6.05), (7.541, 7.589))
    h.pane("front-glazing-fixed-east", "cantilever", "E", (1.3, 2.6), (3.35, 6.05), (7.541, 7.589))
    h.box("glazing-panel-west-glass", "glazing-panel-west", K_, (7.466, 7.514), (3.35, 6.05), (-1.29, -0.01), role="glazing", views="")
    h.box("glazing-panel-east-glass", "glazing-panel-east", K_, (7.466, 7.514), (3.35, 6.05), (0.01, 1.29), role="glazing", views="")
    h.body("glazing-panel-west", "glazing-panel-west", K_, ["glazing-panel-west-glass"], (-1.29, 7.514, 6.05))
    h.body("glazing-panel-east", "glazing-panel-east", K_, ["glazing-panel-east-glass"], (0.01, 7.514, 6.05))
    if not sign:
        h.pane("study-window", "house", "W", (-0.2, 1.4), (4.25, 5.55), (-7.9, -7.86), small, "aluminium")
        for i, x in enumerate(tiny_house):
            h.pane(f"tiny-window-west-{i + 1}", "house", "S", x, band, (-2.9, -2.86), small, "aluminium")
            h.pane(f"tiny-window-east-{i + 1}", "house", "N", x, band, (2.86, 2.9), small, "aluminium")
        for i, x in enumerate(tiny_bridge):
            h.pane(f"tiny-window-west-{i + 7}", "cantilever", "S", x, band, (-2.9, -2.86), small, "aluminium")
            h.pane(f"tiny-window-east-{i + 7}", "cantilever", "N", x, band, (2.86, 2.9), small, "aluminium")
        h.box("loggia-railing", "cantilever", L_, (9.88, 9.9), (3.35, 4.45), (-2.6, 2.6), role="glazing", flags=("sheet",))
    if sign:
        for side, face, at in (("west", "S", -3), ("east", "N", 3)):
            for i, (bone, x) in enumerate((("house", -6.4), ("house", -1.9), ("cantilever", 2.6), ("cantilever", 7.1))):
                h.face(f"tiny-window-{side}-{i + 1}", bone, K_, face, at, hole((x, x + 0.8), (4.55, 5.35)))
    h.mat("oak")
    h.box("entrance-door", "house", W_, (-0.14, -0.06), (0.15, 2.25), (0.3, 1.3), role="detail")
    if fine:
        h.face("entrance-door-handle", "house", K_, "E", -0.06, K([(0.48, 1.1), (0.46, 1.25), (0.48, 1.4)], 0.035).points)
    h.mat("glass")
    if not sign:
        h.glint("front-glint-1", "cantilever", "E", 7.589, 1.6, (3.35, 6.05), 0.24, 0.6)
    if rich:
        h.glint("front-glint-2", "cantilever", "E", 7.589, -2.3, (3.35, 6.05), 0.2, 0.6)
        h.glint("master-glint-1", "house", "E", -0.1 + proud, 7.5, (0.15 + gap, 2.55 - gap), 0.24, 0.7)
        h.glint("bedroom-glint-1", "house", "E", -0.1 + proud, 3.8, (0.15 + gap, 2.55 - gap), 0.22, 0.7)
    if fine:
        h.glint("hall-glint-1", "house", "E", -0.1 + proud, -1.8, (0.15 + gap, 2.55 - gap), 0.2, 0.7)
        h.glint("master-glint-2", "house", "E", -0.09, 7.9, (0.15 + gap, 2.55 - gap), 0.08, 0.7)
        h.glint("bedroom-glint-2", "house", "E", -0.09, 4.2, (0.15 + gap, 2.55 - gap), 0.08, 0.7)
        h.glint("front-glint-3", "cantilever", "E", 7.589, 1.95, (3.35, 6.05), 0.08, 0.6)

    h.mat("red-steel")
    r = 0.1365
    if rich:
        bend = [(11.982, -2.47, -1.255), (11.796, -2.321, -1.13), (11.614, -2.163, -1.01), (11.439, -1.996, -0.893), (11.269, -1.821, -0.78), (11.106, -1.637, -0.671), (10.949, -1.445, -0.566), (10.8, -1.245, -0.466), (10.657, -1.038, -0.371), (10.521, -0.824, -0.281), (10.394, -0.603, -0.196), (10.274, -0.376, -0.116), (10.162, -0.143, -0.041), (10.058, 0.095, 0.028), (9.962, 0.338, 0.092), (9.876, 0.586, 0.15), (9.798, 0.838, 0.202), (9.728, 1.094, 0.248), (9.668, 1.353, 0.288), (9.617, 1.615, 0.322), (9.575, 1.879, 0.35), (9.542, 2.145, 0.372), (9.519, 2.413, 0.387), (9.505, 2.681, 0.397), (9.5, 2.95, 0.4)]
    elif far:
        bend = [(11.982, -2.47, -1.255), (11.544, -2.098, -0.962), (11.138, -1.674, -0.692), (10.77, -1.204, -0.447), (10.444, -0.692, -0.229), (10.162, -0.143, -0.041), (9.927, 0.437, 0.116), (9.741, 1.043, 0.239), (9.608, 1.668, 0.328), (9.527, 2.306, 0.382), (9.5, 2.95, 0.4)]
    else:
        bend = [(11.982, -2.47, -1.255), (11.269, -1.821, -0.78), (10.657, -1.038, -0.371), (10.162, -0.143, -0.041), (9.798, 0.838, 0.202), (9.575, 1.879, 0.35), (9.5, 2.95, 0.4)]
    h.pipe("red-pipe", "pipe", K_ if sign else D_, bend, r)

    h.mat("steel")
    h.member("swing-rope-a", "swing-seat", K_, (0, 0, 0.22), (2.42, 0, 0.22), 0.016)
    if rich:
        h.member("swing-rope-b", "swing-seat", K_, (0, 0, -0.22), (2.42, 0, -0.22), 0.016)
    h.mat("oak")
    h.member("swing-seat", "swing-seat", K_, (2.435, -0.1, 0), (2.435, 0.1, 0), (0.03 if not sign else 0.1, 0.5))

    if not fine:
        h.cut("e", "east-wall", "east-bridge-wall", "north-wall", "south-wall", "box-roof", "cantilever-roof", "roof-fascia", "cantilever-slab", "front-glazing-fixed-east", "front-glazing-fixed-west", "east-end-wall", "south-bar-wall", "north-bar-wall", "bar-roof")
        h.cut("f", "north-wall", "north-bar-wall", "bar-roof", "pool-shell", "terrain-west", "terrain-east", "terrain-terrace", "terrain-downhill")
        h.cut("p", "terrain-terrace", "pool-floor", "cantilever-slab", "glazing-panel-west", "glazing-panel-east", "swing-rope-a", "swing-seat")
        if not sign:
            h.cut("e", "tiny-window-east-*")
            h.cut("f", "study-window")
        if mid:
            h.cut("p", "swing-rope-b")
    if far or sign:
        h.merge("plan", "bar-top", "house", W_, ["bar-roof", "north-bar-wall", "south-bar-wall", "east-end-wall"], [hole((-8, 0), (3, 11))], region="roof", near=3.4)
    if sign:
        h.merge("plan", "tower-top", "house", W_, ["box-roof", "west-wall", "east-wall", "north-wall"], [hole((-8, 0), (-3, 3))], region="roof")
        h.merge("plan", "tube-top", "cantilever", W_, ["cantilever-roof", "roof-fascia", "west-bridge-wall", "east-bridge-wall"], [hole((0, 10), (-3, 3))], region="roof")
        h.merge("front", "tube-mouth", "cantilever", W_, ["west-bridge-wall", "east-bridge-wall", "roof-fascia", "cantilever-slab"], [hole((-3, 3), (2.95, 6.65)), hole((-2.6, 2.6), (3.35, 6.05))])
        h.merge("front", "front-glass", "cantilever", K_, ["front-glazing-fixed-west", "front-glazing-fixed-east"], [hole((-2.6, 2.6), (3.35, 6.05))], role="glazing")
        h.merge("front", "bar-front", "house", W_, ["south-bar-wall", "east-end-wall"], [hole((3, 11), (-0.25, 3.7))] + bar, region="wall-south")
        h.merge("front", "tower-front", "house", W_, ["west-wall", "east-wall", "south-wall", "entrance-door"], [hole((-3, 3), (-3.15, 2.95)), hole((-2.2, -0.2), (0.15, 2.55))], region="wall-south")


draw, model = sheet(build, SLUG)
