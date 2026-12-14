"""🏡️ Garden veranda house in manga ink: the white L on a spot-black plinth, the bar floating 5 m over the screentone lawn, black glass with white glints, the one pipe in 50 % tone."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the garden veranda house: every wall, pane, shadow plane, glint and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Gartenhauses mit Veranda gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz und Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, cantilever of 5 m and the pipe of 168 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, 5 m Auskragung und das Rohr von 168 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("White rendered L with a firm contour on a spot-black recessed plinth, so the bar floats; black glass with white diagonal glints, the eight tiny bridge-wall windows as black squares in white frames, hard black cast shadows (wing on the bar wall, walls on veranda, roof and lawn), the larch veranda white with tapered board strokes over black beams and posts, the pipe as the only 50 % tone, lawn as white paper with spiky tufts over spot-black soil.", "Weiß verputztes L mit fester Kontur auf zurückgesetztem, flächenschwarzem Sockel, sodass der Riegel schwebt; schwarzes Glas mit weißen Glanzdiagonalen, die acht winzigen Fenster der Wandscheiben als schwarze Quadrate in weißen Rahmen, harte schwarze Schlagschatten (Trakt auf Riegelwand, Wände auf Veranda, Dach und Rasen), die Lärchenveranda weiß mit an- und abschwellenden Dielenstrichen über schwarzen Trägern und Pfosten, das Rohr als einziger 50-%-Raster, Rasen als weißes Papier mit stacheligen Büscheln über flächenschwarzem Erdreich."), PROPORTION, ("Wall build-ups are one white slab per wall with its openings; frames are the white gap between opening and pane; deck boards and joists are one plate.", "Wandaufbauten sind je Wand eine weiße Scheibe mit ihren Öffnungen; Rahmen sind der weiße Spalt zwischen Öffnung und Scheibe; Dielen und Lagerhölzer sind eine Platte."), ("Interior partitions, the inner stair, membranes, fixings, the pipe footing.", "Innenwände, die innere Treppe, Abdichtungen, Befestigungen, das Rohrfundament.")),
    "100": (("The same house bolder: every wall, opening and pane kept, one glint per large pane, two board strokes per veranda arm, four tufts, plain-edged black shadows, pipe in 50 % tone.", "Dasselbe Haus kräftiger: jede Wand, Öffnung und Scheibe bleibt, ein Glanz je großer Scheibe, zwei Dielenstriche je Verandaarm, vier Büschel, schwarze Schatten mit glatter Kante, Rohr im 50-%-Raster."), PROPORTION, ("Frames narrow to a hairline gap; paving joints and door planks merge into their plates.", "Rahmen werden zum haarfeinen Spalt; Plattenfugen und Türbretter gehen in ihren Flächen auf."), ("Interior, foot plate details, small glints.", "Innenausbau, Details der Fußplatte, kleine Glanzlichter.")),
    "200": (("The massing in three inks plus the pipe: white walls with the tiny windows as black squares, black glass bands with one glint on the living-room glass, black plinth, one black cast shadow per mass, stairs as ramps, veranda as one white plate on black posts.", "Die Baumasse in drei Tuschen plus Rohr: weiße Wände mit den winzigen Fenstern als schwarze Quadrate, schwarze Glasbänder mit einem Glanz auf dem Wohnraumglas, schwarzer Sockel, ein schwarzer Schlagschatten je Masse, Treppen als Rampen, Veranda als weiße Platte auf schwarzen Pfosten."), PROPORTION, ("Panes fill their openings; steps are ramps; the veranda is one plate.", "Scheiben füllen ihre Öffnungen; Treppen sind Rampen; die Veranda ist eine Platte."), ("Frames, board strokes, tufts, mullions, door, foot plate.", "Rahmen, Dielenstriche, Büschel, Sprossen, Tür, Fußplatte.")),
    "500": (("The sign of the house: a white L with black glass bands on a black base band, the floating bar with its black loggia mouth, the pipe as one black stroke of true width, one black cast shadow on the 20 % lawn.", "Das Zeichen des Hauses: ein weißes L mit schwarzen Glasbändern auf schwarzem Sockelband, der schwebende Riegel mit schwarzem Loggiamaul, das Rohr als ein schwarzer Strich in wahrer Breite, ein schwarzer Schlagschatten auf dem 20-%-Rasen."), PROPORTION, ("Walls are solid plates with only the large openings; the lawn strip joins the black soil band in the elevations.", "Wände sind massive Scheiben mit nur den großen Öffnungen; der Rasenstreifen geht in den Ansichten im schwarzen Erdband auf."), ("Tiny windows, glints, veranda posts, hatch glass, heat pump, railing glass at the tip.", "Winzige Fenster, Glanzlichter, Verandapfosten, Lukenglas, Wärmepumpe, Brüstungsglas an der Spitze.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes set back in them, white glints 5 mm proud, 20 % shadow plates on every north and east wall face, black plates for soffit and cast shadows, the pipe a 50 % tone loft of 18 sections.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben darin zurückgesetzt, weiße Glanzlichter 5 mm vorstehend, 20-%-Schattenplatten auf jeder Nord- und Ostwandfläche, schwarze Platten für Untersicht und Schlagschatten, das Rohr ein 50-%-Loft aus 18 Schnitten."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs and panes, fewer glints and strokes, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben und Gläser, weniger Glanzlichter und Striche, Platten 8 mm vorstehend."), PROPORTION, ("Stairs keep their five steps as one extruded sawtooth.", "Treppen behalten fünf Stufen als ein extrudierter Sägezahn."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, ramps, one plate veranda, pipe loft of 14 sections, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Rampen, Veranda als eine Platte, Rohr-Loft aus 14 Schnitten, Platten 15 mm vorstehend."), PROPORTION, ("One shadow plate per main mass.", "Eine Schattenplatte je Hauptmasse."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: solid white wall plates with black glass bands, black plinth and soffit, black pipe, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: massive weiße Wandscheiben mit schwarzen Glasbändern, schwarzer Sockel und Untersicht, schwarzes Rohr, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.07 if fine else 0.0

    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-16, 16), (-2, -0.15), (-14, 14), role3="ground", views="" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-16, 16), (-2, 0), (-14, 14), views="ef", d3=False)
    h.mat("lawn")
    h.box("terrain-lawn", "site", L_ if sign else W_, (-16, 16), (-0.15, 0), (-14, 14), role3="ground", views="p" if sign else "efp")
    if rich:
        h.mat("gravel")
        h.prism("terrain-gravel", "site", W_, "top", [(-3, -8), (0.5, -8), (0.5, -1.5), (4, -1.5), (4, 2), (-3, 2)], (-0.15, 0.01), role3="ground")
    if not sign:
        h.mat("paving")
        h.box("terrain-paving", "site", W_, (-16, -8.5), (-0.15, 0.01), (5, 7), role3="ground")
    if fine:
        for i, x in enumerate((-14.2, -12.6, -11.2)):
            h.face(f"paving-joint-{i + 1}", "site", K_, "T", 0.01, K([(x, 5.06), (x + 0.03, 6.0), (x, 6.94)], 0.035).points, role3="ground")

    h.mat("lawn")
    shadow = [(9.0, 8.0), (10.4, 6.6), (10.4, 0.1), (5.6, 0.1), (5.6, -2.9), (2.1, -2.9), (2.1, -9.4), (-7.6, -9.4), (-9.0, -8.0), (-2.5, -8.0), (-2.5, 1.5), (9.0, 1.5)] if not sign else [(9.0, 8.0), (10.4, 6.6), (10.4, 0.1), (-1.1, 0.1), (-1.1, -9.4), (-7.6, -9.4), (-9.0, -8.0), (-2.5, -8.0), (-2.5, 1.5), (9.0, 1.5)]
    h.face("cast-shadow", "site", K_, "T", 0.0, shadow, role3="ground", t=0.012 if rich else 0.03)
    if rich:
        tufts = [(-14.6, -3.0, 0.2), (-12.9, 2.5, 0.16), (-11.1, -9.6, 0.22), (6.3, -4.2, 0.18), (11.3, -7.5, 0.22), (12.6, 3.4, 0.16), (14.3, -1.2, 0.2), (13.4, 10.2, 0.18)]
        for i, (x, z, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("plinth", "house", K_, "top", [(-8.5, -7.5), (-3.0, -7.5), (-3.0, 2.0), (3.5, 2.0), (3.5, 7.5), (-8.5, 7.5)], (-0.8, 0.55))
    if not sign:
        h.prism("floor-slab", "house", W_, "top", [(-8.6, -7.6), (-2.9, -7.6), (-2.9, 1.9), (4.0, 1.9), (4.0, 7.6), (-8.6, 7.6)], (0.55, 1.0))
    h.box("cantilever-floor-slab", "cantilever", W_, (4.0, 8.6), (0.55, 1.0), (1.9, 7.6))
    h.face("soffit-shadow", "cantilever", K_, "U", 0.55, [(4.0, 1.5), (9.0, 1.5), (9.0, 8.0), (4.0, 8.0)])

    h.mat("render")
    tiny = [(4.6, 5.1), (5.6, 6.1), (6.6, 7.1), (7.6, 8.1)]
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    h.prism("n-wall-house", "house", W_, "side", [(-9.0, 0.55), (4.0, 0.55), (4.0, 4.65), (-9.0, 4.65)], (7.6, 8.0), [] if sign else [hole((-8.0, -6.5), (2.5, 3.0)), hole((-2.0, -1.5), (2.5, 3.0))], region="wall-north")
    h.prism("n-wall-tip", "cantilever", W_, "side", [(4.0, 0.55), (9.0, 0.55), (9.0, 5.234), (4.0, 5.234)], (7.6, 8.0), [] if sign else [hole(x, (2.5, 3.0)) for x in tiny], region="wall-north")
    h.prism("s-wall-house", "house", W_, "side", [(-2.9, 0.55), (4.0, 0.55), (4.0, 4.65), (-2.9, 4.65)], (1.5, 1.9), [hole((-1.7, 3.3), (1.0, 3.4))], region="wall-south")
    h.prism("s-wall-tip", "cantilever", W_, "side", [(4.0, 0.55), (9.0, 0.55), (9.0, 4.3), (4.0, 4.3)], (1.5, 1.9), [] if sign else [hole(x, (2.5, 3.0)) for x in tiny], region="wall-south")
    h.prism("w-wall", "house", W_, "front", [(-7.6, 0.55), (7.6, 0.55), (7.6, 4.65), (-7.6, 4.65)], (-9.0, -8.6), [] if sign else [hole((-7.0, -5.4), (1.9, 3.4)), hole((-3.5, -1.5), (2.4, 3.0)), hole((0.1, 1.1), (2.4, 3.0)), hole((5.5, 6.6), (1.0, 3.2))], region="wall-west")
    h.prism("s-wing-wall", "house", W_, "side", [(-9.0, 0.55), (-2.5, 0.55), (-2.5, 4.65), (-9.0, 4.65)], (-8.0, -7.6), [hole((-7.5, -4.0), (1.0, 3.4))], region="wall-south")
    h.prism("e-wing-wall", "house", W_, "front", [(-7.6, 0.55), (1.5, 0.55), (1.5, 4.65), (-7.6, 4.65)], (-2.9, -2.5), [hole((-7.1, -4.9), (1.0, 3.4)), hole((-3.5, -1.3), (1.0, 3.4))] + ([] if sign else [hole((0.0, 0.8), (2.2, 3.0))]), region="wall-east")
    h.box("tip-upstand", "cantilever", W_, (8.6, 9.0), (0.55, 1.0), (1.9, 7.6), region="wall-east")
    h.box("tip-beam", "cantilever", W_, (8.6, 9.0), (3.7, 4.3), (1.9, 7.6), region="wall-east")

    h.face("shade-n-house", "house", L_, "N", 8.0, [(-9.0, 0.55), (4.0, 0.55), (4.0, 4.65), (-9.0, 4.65)], [] if sign else [hole((-8.0, -6.5), (2.5, 3.0)), hole((-2.0, -1.5), (2.5, 3.0))])
    h.face("shade-n-tip", "cantilever", L_, "N", 8.0, [(4.0, 0.55), (9.0, 0.55), (9.0, 5.234), (4.0, 5.234)], [] if sign else [hole(x, (2.5, 3.0)) for x in tiny])
    h.face("shade-e-wing", "house", L_, "E", -2.5, [(-8.0, 0.55), (1.5, 0.55), (1.5, 4.65), (-8.0, 4.65)], [hole((-7.1, -4.9), (1.0, 3.4)), hole((-3.5, -1.3), (1.0, 3.4))] + ([] if sign else [hole((0.0, 0.8), (2.2, 3.0))]), d2=False)
    h.face("shade-e-tip", "cantilever", L_, "E", 9.0, [(1.5, 0.55), (8.0, 0.55), (8.0, 5.234), (7.6, 5.234), (7.6, 4.3), (1.5, 4.3)], [hole((1.9, 7.6), (1.0, 3.7))], d2=False)
    if not sign:
        h.face("wing-shadow-on-bar", "house", K_, "S", 1.5, [(-2.5, 1.0), (-1.72, 1.0), (-1.72, 3.42), (-1.25, 3.42), (-0.9, 4.65), (-2.5, 4.65)])

    h.mat("glass")
    frame, small = "aluminium", gap if fine else 0.0
    if sign:
        for i, x in enumerate(tiny):
            h.face(f"n-glass-{i + 3}", "cantilever", K_, "N", 8.0, hole((x[0] - 0.1, x[1] + 0.1), (2.4, 3.1)))
            h.face(f"s-glass-{i + 1}", "cantilever", K_, "S", 1.5, hole((x[0] - 0.1, x[1] + 0.1), (2.4, 3.1)))
    if not sign:
        h.pane("n-glass-1", "house", "N", (-8.0, -6.5), (2.5, 3.0), (7.8, 7.85), small, frame)
        h.pane("n-glass-2", "house", "N", (-2.0, -1.5), (2.5, 3.0), (7.8, 7.85), small, frame)
        for i, x in enumerate(tiny):
            h.pane(f"n-glass-{i + 3}", "cantilever", "N", x, (2.5, 3.0), (7.8, 7.85), small, frame)
            h.pane(f"s-glass-{i + 1}", "cantilever", "S", x, (2.5, 3.0), (1.62, 1.67), small, frame)
    h.pane("s-glass-fixed", "house", "S", (-1.7, 0.85), (1.0, 3.4), (1.57, 1.62), gap, frame)
    h.pane("s-glass-slide", "slider", "S", (0.78 if rich else 0.85, 3.3), (1.0, 3.4), (1.64, 1.69), gap, frame)
    h.pane("s-wing-glass", "house", "S", (-7.5, -4.0), (1.0, 3.4), (-7.87, -7.82), gap, frame)
    h.pane("e-wing-glass-1", "house", "E", (-7.1, -4.9), (1.0, 3.4), (-2.68, -2.63), gap, frame)
    h.pane("e-wing-glass-2", "house", "E", (-3.5, -1.3), (1.0, 3.4), (-2.68, -2.63), gap, frame)
    if not sign:
        h.pane("e-wing-glass-3", "house", "E", (0.0, 0.8), (2.2, 3.0), (-2.68, -2.63), small, frame)
        h.pane("w-glass-1", "house", "W", (-7.0, -5.4), (1.9, 3.4), (-8.87, -8.82), small, frame)
        h.pane("w-glass-2", "house", "W", (-3.5, -1.5), (2.4, 3.0), (-8.87, -8.82), small, frame)
        h.pane("w-glass-3", "house", "W", (0.1, 1.1), (2.4, 3.0), (-8.87, -8.82), small, frame)
        h.mat("larch")
        h.box("w-door", "house", W_, (-8.9, -8.82), (1.0, 3.2), (5.5, 6.6))
        h.mat("glass")
    h.box("front-glass", "cantilever", K_, (7.48, 7.52), (1.0, 3.7), (1.9, 7.6), role="glazing")
    if not sign:
        h.glint("s-glint-1", "house", "S", 1.56 if rich else 1.57, -1.25, (1.0 + gap, 3.4 - gap), 0.22, 0.75)
        h.glint("s-wing-glint-1", "house", "S", -7.88 if rich else -7.87, -6.9, (1.0 + gap, 3.4 - gap), 0.24, 0.8)
    if rich:
        h.glint("s-glint-2", "house", "S", 1.56, -0.85, (1.0 + gap, 3.4 - gap), 0.08, 0.75)
        h.glint("s-glint-3", "slider", "S", 1.63, 1.45, (1.0 + gap, 3.4 - gap), 0.2, 0.75)
        h.glint("s-wing-glint-2", "house", "S", -7.88, -6.5, (1.0 + gap, 3.4 - gap), 0.09, 0.8)
        h.glint("e-wing-glint-1", "house", "E", -2.62, -6.6, (1.0 + gap, 3.4 - gap), 0.2, 0.7)
        h.glint("e-wing-glint-2", "house", "E", -2.62, -3.0, (1.0 + gap, 3.4 - gap), 0.2, 0.7)
        h.glint("front-glint-1", "cantilever", "E", 7.52, 2.5, (2.2, 3.7), 0.24, 0.5)
        h.glint("front-glint-2", "cantilever", "E", 7.52, 4.5, (2.2, 3.7), 0.24, 0.5)
        h.face("front-mullion-1", "cantilever", W_, "E", 7.52, [(3.785, 1.0), (3.815, 1.0), (3.815, 3.7), (3.785, 3.7)])
        h.face("front-mullion-2", "cantilever", W_, "E", 7.52, [(5.685, 1.0), (5.715, 1.0), (5.715, 3.7), (5.685, 3.7)])
    if fine:
        h.glint("front-glint-3", "cantilever", "E", 7.52, 2.95, (2.2, 3.7), 0.08, 0.5)
        h.glint("front-glint-4", "cantilever", "E", 7.52, 6.3, (2.2, 3.7), 0.2, 0.5)

    h.mat("rail-glass")
    if not sign:
        h.box("loggia-railing", "cantilever", L_, (8.79, 8.81), (1.0, 2.1), (1.9, 7.6), role="glazing", flags=("sheet",))
    south = 1.7 if rich else 1.584
    if not sign:
      h.box("rail-glass-south", "cantilever", L_, (4.7, 8.5), (4.3, 5.07), (south - 0.01, south + 0.01), role="glazing", flags=("sheet",))
      h.box("rail-glass-west", "cantilever", L_, (3.99, 4.01), (4.15, 5.07), (1.92, 5.55), role="glazing", flags=("sheet",))
      h.box("rail-glass-east", "cantilever", L_, (8.79, 8.81), (4.3, 5.2), (1.92, 7.6), role="glazing", flags=("sheet",))

    h.mat("roof-finish")
    h.prism("roof", "house", W_, "top", [(-8.6, -7.6), (-2.9, -7.6), (-2.9, 1.9), (4.0, 1.9), (4.0, 7.6), (-8.6, 7.6)], (3.7, 4.15), region="roof")
    h.box("cantilever-roof", "cantilever", W_, (4.0, 8.6), (3.7, 4.15), (1.9, 7.6), region="roof")
    if not sign:
        h.face("parapet-shadow", "house", K_, "T", 4.15, [(-8.6, 7.6), (4.0, 7.6), (4.0, 7.2), (-0.05, 7.2), (-0.05, 6.35), (-0.45, 6.35), (-0.45, 7.2), (-8.2, 7.2), (-8.2, -7.2), (-8.6, -7.6)])
        h.face("parapet-shadow-tip", "cantilever", K_, "T", 4.15, [(4.0, 7.6), (8.6, 7.6), (8.2, 7.2), (4.0, 7.2)])
    if rich:
        h.mat("aluminium")
        h.box("hatch-upstand", "house", W_, (-0.05, 4.05), (4.15, 4.45), (6.35, 7.6))
    h.mat("glass")
    h.box("hatch-lid", "hatch-lid", K_, (-0.05, 4.05), (4.45 if rich else 4.15, 4.55), (6.35, 7.6), role="glazing")
    if rich:
        h.glint("hatch-glint", "hatch-lid", "T", 4.55, 0.5, (6.35, 7.6), 0.3, 0.9)

    h.mat("larch")
    deck = [(-2.5, 1.5), (4.0, 1.5), (4.0, -1.5), (0.5, -1.5), (0.5, -8.0), (-2.5, -8.0)]
    if rich:
        h.prism("deck", "site", W_, "top", deck, (0.79, 1.0))
        h.box("deck-beam-bar", "site", K_, (-2.5, 4.0), (0.59, 0.79), (-1.2, -1.1))
        h.box("deck-beam-wing", "site", K_, (0.1, 0.2), (0.59, 0.79), (-8.0, -1.5))
        for i, x in enumerate((-2.34, -0.21, 1.92, 3.87)):
            h.box(f"deck-post-bar-{i + 1}", "site", K_, (x - 0.06, x + 0.06), (0, 0.59), (-1.21, -1.09))
        for i, z in enumerate((-7.89, -5.78, -3.67)):
            h.box(f"deck-post-wing-{i + 1}", "site", K_, (0.09, 0.21), (0, 0.59), (z - 0.06, z + 0.06))
        strokes = [((-2.2, 1.05), (3.8, 1.02), 0.045), ((-0.6, 0.45), (3.9, 0.47), 0.04), ((-2.3, -0.15), (2.6, -0.17), 0.045), ((0.9, -0.75), (3.85, -0.74), 0.035), ((-2.35, -1.05), (3.3, -1.03), 0.04)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[::2][:2]):
            h.face(f"deck-board-bar-{i + 1}", "site", K_, "T", 1.0, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
        strokes = [((-1.9, -1.8), (-1.88, -7.8), 0.045), ((-1.3, -3.2), (-1.31, -7.9), 0.04), ((-0.7, -1.7), (-0.68, -6.4), 0.045), ((-0.1, -2.6), (-0.11, -7.85), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[::2]):
            h.face(f"deck-board-wing-{i + 1}", "site", K_, "T", 1.0, K([a, ((a[0] + b[0]) / 2 + 0.01, (a[1] + b[1]) / 2), b], w if fine else 0.06).points)
    else:
        h.prism("deck", "site", W_, "top", deck, (0.55, 1.0))
        if far:
            for i, x in enumerate((-2.3, 0.8, 3.9)):
                h.box(f"deck-post-bar-{i + 1}", "site", K_, (x - 0.1, x + 0.1), (0, 0.55), (-1.25, -1.05))
            for i, z in enumerate((-7.85, -5.65, -3.45)):
                h.box(f"deck-post-wing-{i + 1}", "site", K_, (0.05, 0.25), (0, 0.55), (z - 0.1, z + 0.1))
    h.face("deck-shadow", "site", K_, "T", 1.0, [(-2.5, 1.5), (4.0, 1.5), (3.0, 0.5), (-1.5, 0.5), (-1.5, -7.0), (-2.5, -8.0)])
    if rich:
        h.prism("steps-east", "site", W_, "side", [(4.0, 0.0), (5.5, 0.0), (5.5, 0.2), (5.2, 0.2), (5.2, 0.4), (4.9, 0.4), (4.9, 0.6), (4.6, 0.6), (4.6, 0.8), (4.3, 0.8), (4.3, 1.0), (4.0, 1.0)], (-1.5, 1.5), views="ep")
        h.prism("steps-south", "site", W_, "front", [(-8.0, 0.0), (-8.0, 1.0), (-8.3, 1.0), (-8.3, 0.8), (-8.6, 0.8), (-8.6, 0.6), (-8.9, 0.6), (-8.9, 0.4), (-9.2, 0.4), (-9.2, 0.2), (-9.5, 0.2), (-9.5, 0.0)], (-2.5, 0.5), views="fp")
        for i in range(5):
            h.box(f"steps-east-riser-{i + 1}", "site", W_, (4.0, 4.3 + 0.3 * i), (0, 1.0 - 0.2 * i), (-1.5, 1.5), views="f", d3=False)
            h.box(f"steps-south-riser-{i + 1}", "site", W_, (-2.5, 0.5), (0, 1.0 - 0.2 * i), (-8.3 - 0.3 * i, -8.0), views="e", d3=False)
            h.face(f"steps-east-shade-{i + 1}", "site", L_, "E", 4.3 + 0.3 * i, [(-1.5, 0.8 - 0.2 * i), (1.5, 0.8 - 0.2 * i), (1.5, 1.0 - 0.2 * i), (-1.5, 1.0 - 0.2 * i)], d2=False)
            if i and fine:
                h.face(f"steps-east-nosing-{i}", "site", K_, "T", 1.0 - 0.2 * i, [(4.0 + 0.3 * i, -1.5), (4.05 + 0.3 * i, -1.5), (4.05 + 0.3 * i, 1.5), (4.0 + 0.3 * i, 1.5)])
                h.face(f"steps-south-nosing-{i}", "site", K_, "T", 1.0 - 0.2 * i, [(-2.5, -8.0 - 0.3 * i), (0.5, -8.0 - 0.3 * i), (0.5, -8.05 - 0.3 * i), (-2.5, -8.05 - 0.3 * i)])
    else:
        h.prism("steps-east", "site", W_, "side", [(4.0, 0.0), (5.727, 0.0), (4.0, 1.0)], (-1.5, 1.5))
        h.prism("steps-south", "site", W_, "front", [(-8.0, 0.0), (-8.0, 1.0), (-9.727, 0.0)], (-2.5, 0.5))

    h.mat("concrete")
    h.box("entrance-podium", "site", W_, (-10.4, -9.0), (0, 1.0), (5, 7))
    if rich:
        h.prism("entrance-steps", "site", W_, "side", [(-10.4, 0.0), (-10.4, 1.0), (-10.7, 1.0), (-10.7, 0.8), (-11.0, 0.8), (-11.0, 0.6), (-11.3, 0.6), (-11.3, 0.4), (-11.6, 0.4), (-11.6, 0.2), (-11.9, 0.2), (-11.9, 0.0)], (5, 7))
        for i in range(1, 5 if fine else 1):
            h.face(f"entrance-nosing-{i}", "site", K_, "T", 1.0 - 0.2 * i, [(-10.4 - 0.3 * i, 5), (-10.4 - 0.3 * i, 7), (-10.45 - 0.3 * i, 7), (-10.45 - 0.3 * i, 5)])
    else:
        h.prism("entrance-steps", "site", W_, "side", [(-10.4, 0.0), (-10.4, 1.0), (-11.9, 0.0)], (5, 7))
    if not sign:
        h.mat("unit-steel")
        h.box("heat-pump", "site", K_, (-9.55, -9.1), (0, 1.05), (-1.1, 0.0))
    if fine:
        h.face("heat-pump-grille", "site", W_, "S", -1.1, K([(-9.48, 0.3), (-9.32, 0.62), (-9.17, 0.86)], 0.07).points)
        h.mat("larch")
        for i, z in enumerate((5.78, 6.05, 6.32)):
            h.face(f"door-plank-{i + 1}", "house", K_, "W", -8.9, K([(z, 1.08), (z + 0.01, 2.2), (z, 3.12)], 0.03).points)

    h.mat("pipe-steel")
    if rich:
        h.pipe("yellow-pipe", "cantilever", D_, [(9.15, 0.0, 0.7), (9.15, 0.68, 1.13), (9.15, 1.42, 1.443), (9.15, 2.2, 1.635), (9.15, 3.0, 1.7), (9.15, 4.55, 1.7), (9.07, 4.85, 1.7), (8.85, 5.07, 1.7), (8.55, 5.15, 1.7), (4.6, 5.15, 1.7), (4.3, 5.15, 1.78), (4.08, 5.15, 2.0), (4.0, 5.15, 2.3), (4.0, 5.15, 5.55), (4.0, 5.07, 5.85), (4.0, 4.85, 6.07), (4.0, 4.55, 6.15), (4.0, 4.15, 6.15)], 0.08415)
        h.mat("steel")
        h.box("pipe-foot-plate", "site", K_, (8.97, 9.33), (0, 0.02), (0.52, 0.88))
    else:
        h.pipe("yellow-pipe", "cantilever", K_ if sign else D_, [(9.15, 0.0, 0.584), (9.15, 0.92, 1.131), (9.15, 1.936, 1.47), (9.15, 3.0, 1.584), (9.15, 4.55, 1.584), (8.974, 4.974, 1.584), (8.55, 5.15, 1.584), (4.6, 5.15, 1.584), (4.176, 5.15, 1.76), (4.0, 5.15, 2.184), (4.0, 5.15, 5.55), (4.0, 4.974, 5.974), (4.0, 4.55, 6.15), (4.0, 4.15, 6.15)], 0.08415)


draw, model = sheet(build)
