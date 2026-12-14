"""🏊️ Courtyard pool house in manga ink: a white U of one storey around a stepped court whose black L of water runs out under the flying east leg, ten bulged columns and the balcony rail as the one pipe in 50 % tone, rows of tiny black windows, black glass with glints."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "courtyard-pool-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the courtyard pool house: every wall, pane, shadow plane, glint, ripple, column and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hofbecken-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle, Stütze und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilever of 4 m over the pool, the stepped court, columns and rail of 89 mm pipe, balcony stair and entrance as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragung von 4 m über dem Becken, der gestufte Hof, Stützen und Geländer aus 89-mm-Rohr, Balkontreppe und Eingang wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("A white U-shaped house with a firm contour: black panes in white frames with diagonal glints, rows of tiny black windows, the east leg flying over the pool with spot-black soffit and a loggia of black glass, the court stepping down in white rings to black L-shaped water with white zigzag ripples, black shade under the canopies, ten bulged columns, the balcony rail with its bulged posts, stair rail and prop as the only 50 % tone, white decks with tapered board strokes, white lawn over black soil.", "Ein weißes U-förmiges Haus mit fester Kontur: schwarze Scheiben in weißen Rahmen mit diagonalem Glanz, Reihen winziger schwarzer Fenster, der Ostflügel über dem Becken fliegend mit flächenschwarzer Untersicht und einer Loggia aus schwarzem Glas, der Hof in weißen Ringen abgestuft zum schwarzen L-förmigen Wasser mit weißen Zickzackwellen, schwarzer Schatten unter den Vordächern, zehn gebauchte Stützen, das Balkongeländer mit gebauchten Pfosten, Treppengeländer und Stütze als einziger 50-%-Raster, weiße Decks mit an- und abschwellenden Dielenstrichen, weißer Rasen über schwarzem Erdreich."), PROPORTION, ("Each outer wall is one white slab from the ground to the parapet with its openings; frames are white boxes behind the panes; the balcony stair is one white sawtooth flight.", "Jede Außenwand ist eine weiße Scheibe vom Boden bis zur Attika mit ihren Öffnungen; Rahmen sind weiße Kästen hinter den Scheiben; die Balkontreppe ist ein weißer Sägezahnlauf."), ("Interior walls, cellar fit-out, wall and roof layers, deck substructure, pool steps, loggia deck.", "Innenwände, Kellerausbau, Wand- und Dachschichten, Deckunterbau, Beckenstufen, Loggiadeck.")),
    "100": (("The same house bolder: all openings kept, frames only on the large panes, one glint per large pane, two ripples, two board strokes, straight rail posts, court steps in four rings.", "Dasselbe Haus kräftiger: alle Öffnungen bleiben, Rahmen nur an den großen Scheiben, ein Glanz je großer Scheibe, zwei Wellen, zwei Dielenstriche, gerade Geländerpfosten, Hofstufen in vier Ringen."), PROPORTION, ("Tiny windows are black squares in their openings.", "Winzige Fenster sind schwarze Quadrate in ihren Öffnungen."), ("Interior, mullion detail, door handle, small glints.", "Innenausbau, Pfostendetails, Türgriff, kleine Glanzlichter.")),
    "200": (("The massing: white U with the rows of tiny windows as black squares, black panes, black soffit under the east leg, black canopy shade, black L of water with one ripple, columns and rail in 50 % tone, court steps as two rings, stairs as ramps.", "Die Baumasse: weißes U mit den Reihen winziger Fenster als schwarze Quadrate, schwarze Scheiben, schwarze Untersicht unter dem Ostflügel, schwarzer Vordachschatten, schwarzes Wasser-L mit einer Welle, Stützen und Geländer im 50-%-Raster, Hofstufen als zwei Ringe, Treppen als Rampen."), PROPORTION, ("Panes fill their openings; every second rail post.", "Scheiben füllen ihre Öffnungen; jeder zweite Geländerpfosten."), ("Frames, board strokes, mullions, rail glass detail, heat pump detail.", "Rahmen, Dielenstriche, Pfosten der Verglasung, Details des Geländerglases, Details der Wärmepumpe.")),
    "500": (("The sign: a white U on a black base band with the east leg jutting over a black L of water, black soffit, black loggia glass and large panes, black columns and rail as strokes, lawn in 20 % screentone.", "Das Zeichen: ein weißes U auf schwarzem Sockelband, der Ostflügel über ein schwarzes Wasser-L ragend, schwarze Untersicht, schwarzes Loggiaglas und große Scheiben, schwarze Stützen und Geländer als Striche, Rasen im 20-%-Raster."), PROPORTION, ("Walls carry only the large openings; the lawn joins the black base band in the elevations.", "Wände tragen nur die großen Öffnungen; der Rasen geht in den Ansichten im schwarzen Sockelband auf."), ("Tiny windows, glints, ripples, rail posts and glass, court steps, heat pump, entrance canopy.", "Winzige Fenster, Glanzlichter, Wellen, Geländerpfosten und -glas, Hofstufen, Wärmepumpe, Eingangsvordach.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: one extruded white slab per wall with its openings, black panes proud of white frames, white glints and ripples 5 mm proud, 20 % plates on the north and east faces, black plates for soffit, canopy shade and cast shadows, columns, rail, posts, stair rail and prop as 50 % tone lofts, the sliding panes on their bones.", "Die Zeichnung 1:50 als Körper: je Wand eine extrudierte weiße Scheibe mit ihren Öffnungen, schwarze Scheiben vor weißen Rahmen, weiße Glanzlichter und Wellen 5 mm vorstehend, 20-%-Platten auf Nord- und Ostflächen, schwarze Platten für Untersicht, Vordachschatten und Schlagschatten, Stützen, Geländer, Pfosten, Treppengeländer und Stütze als 50-%-Lofts, die Schiebescheiben an ihren Knochen."), PROPORTION, ("Shading is geometry: plates 5 mm proud of the lit solid.", "Schattierung ist Geometrie: Platten 5 mm vor dem belichteten Körper."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same slabs, panes and lofts, straight posts, fewer glints and strokes, plates 8 mm proud.", "Die Zeichnung 1:100 als Körper: dieselben Scheiben, Gläser und Lofts, gerade Pfosten, weniger Glanzlichter und Striche, Platten 8 mm vorstehend."), PROPORTION, ("The cellar is one white box below ground.", "Der Keller ist ein weißer Kasten unter dem Boden."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: wall slabs with the tiny windows, columns of 7 sections, rail lofts, plates 15 mm proud.", "Die Zeichnung 1:200 als Körper: Wandscheiben mit den winzigen Fenstern, Stützen aus 7 Schnitten, Geländer-Lofts, Platten 15 mm vorstehend."), PROPORTION, ("Stairs are ramps.", "Treppen sind Rampen."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white wall plates with the large black panes, black soffit, black water, black straight columns and rail, 20 % lawn on black soil, plates 30 mm proud.", "Das Zeichen 1:500 als Körper: weiße Wandscheiben mit den großen schwarzen Scheiben, schwarze Untersicht, schwarzes Wasser, schwarze gerade Stützen und Geländer, 20-%-Rasen auf schwarzem Erdreich, Platten 30 mm vorstehend."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    gap = 0.06 if fine else 0.0
    small = gap if fine else 0.0
    proud = 0.01 if gap else 0.0
    frame = "aluminium"
    hole = lambda u, v: [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
    band = (2.4, 2.8)
    tiny_west = [(7.0, 7.4), (8.2, 8.6), (9.4, 9.8), (10.6, 11.0), (11.8, 12.2)]
    tiny_east = tiny_west + [(13.7, 14.1), (14.9, 15.3)]
    tiny_court = [(13.7, 14.1), (14.9, 15.3)]
    tiny_tip = [(15.8, 16.2), (16.5, 16.9), (17.2, 17.6), (17.9, 18.3), (18.6, 19.0)]
    pool = [(9.7, 5.7), (19.3, 5.7), (19.3, 17.5), (16.0, 17.5), (16.0, 9.3), (9.7, 9.3)]
    water = [(10.0, 6.0), (19.0, 6.0), (19.0, 17.2), (16.3, 17.2), (16.3, 9.0), (10.0, 9.0)]

    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-7, 25), (-3.5, -0.15), (-8, 24), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-7, 25), (-3.5, 0), (-8, 24), views="ef", d3=False)
    h.mat("lawn")
    h.prism("terrain-lawn", "site", L_ if sign else W_, "top", hole((-7, 25), (-8, 24)), (-0.15, 0), [pool], role3="ground", views="p" if sign else "efp")
    if not sign:
        h.mat("paving")
        h.box("terrain-path", "site", W_, (-7, 0), (-0.15, 0.01), (-1, 1), role3="ground")
    h.mat("lawn")
    h.face("cast-shadow-east", "site", K_, "T", 0.0, [(0, 19), (1.2, 20.2), (21.7, 20.2), (21.7, 14.7), (19.5, 12.5), (19.5, 19)], role3="ground")
    h.face("cast-shadow-west-leg", "site", K_, "T", 0.0, [(15.5, -3), (17.7, -0.8), (17.7, 4.7), (15.5, 2.5)], role3="ground")
    if rich:
        tufts = [(-5.2, -5.6, 0.2), (21.4, -4.2, 0.18), (-4.1, 9.3, 0.22), (23.2, 6.5, 0.16), (-5.6, 20.6, 0.18), (10.3, 22.4, 0.2), (3.1, -6.4, 0.16), (22.6, 22.1, 0.2)]
        for i, (x, z, tall) in enumerate(tufts[:: 1 if fine else 9]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            if fine:
                h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("pool-walls", "site", W_, "top", pool, (-1.5, 0), [water])
    h.box("pool-floor", "site", W_, (9.7, 19.3), (-1.75, -1.5), (5.7, 17.5), views="")
    h.mat("stone")
    h.prism("pool-coping", "site", W_, "top", pool, (0, 0.05), [water])
    h.mat("water")
    h.prism("pool-water", "pool-water", K_, "top", water, (-1.5, -0.1), role="glazing")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    ripples = [(11.2, 7.2, 8, 0.09), (16.9, 12.4, 4, 0.11), (12.9, 8.3, 6, 0.08)]
    for i, (x, z, n, w) in enumerate(ripples[: 3 if fine else 2 if mid else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.1, zig(x, z, n, w if fine else 0.14 if mid else 0.2))

    h.mat("larch")
    h.box("deck-north", "site", W_, (6.5, 8.5), (0, 0.87), (2.5, 12.5))
    h.box("deck-west", "site", W_, (8.5, 15.5), (0, 0.87), (2.5, 4.5))
    h.box("deck-east", "site", W_, (8.5, 15.5), (0, 0.87), (10.5, 12.5))
    ring = lambda a, b: [(a, a - 4.0), (15.5, a - 4.0), (15.5, b - 4.0), (b, b - 4.0), (b, 19.0 - b), (15.5, 19.0 - b), (15.5, 19.0 - a), (a, 19.0 - a)]
    if rich:
        for i, (a, b, top) in enumerate(((8.5, 8.8, 0.696), (8.8, 9.1, 0.522), (9.1, 9.4, 0.348), (9.4, 9.7, 0.174))):
            h.prism(f"deck-step-{i + 1}", "site", W_, "top", ring(a, b), (0, top))
    elif far:
        h.prism("deck-step-1", "site", W_, "top", ring(8.5, 9.1), (0, 0.6))
        h.prism("deck-step-2", "site", W_, "top", ring(9.1, 9.7), (0, 0.3))
    else:
        h.prism("deck-step-1", "site", W_, "top", ring(8.5, 9.7), (0, 0.4))
    if rich:
        strokes = [((6.7, 3.4), (8.3, 3.42), 0.045), ((9.2, 3.1), (14.8, 3.12), 0.04), ((6.8, 8.9), (8.2, 8.92), 0.04), ((9.6, 11.6), (15.0, 11.62), 0.045), ((10.4, 3.9), (13.6, 3.92), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"deck-board-{i + 1}", "site", K_, "T", 0.87, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)

    h.mat("concrete")
    h.box("cellar", "house", W_, (0, 15.5), (-2.4, 0), (-3, 2.5))
    stair = [(-2.7, 0), (0, 0), (0, 0.9), (-1.5, 0.9)] + ([(-1.5, 0.72), (-1.8, 0.72), (-1.8, 0.54), (-2.1, 0.54), (-2.1, 0.36), (-2.4, 0.36), (-2.4, 0.18), (-2.7, 0.18)] if rich else [])
    h.prism("entrance-steps", "site", W_, "side", stair, (-1, 1))
    if not sign:
        h.box("entrance-canopy", "house", W_, (-1.5, 0), (3.25, 3.37), (-1, 1))
        h.mat("appliance")
        h.box("heat-pump", "site", K_, (-0.8, -0.25), (0, 1.0), (-2.5, -1.3))

    h.mat("insulated-render")
    west = [hole((2.4, 4.8), (2.4, 3.2)), hole((13.0, 14.6), (1.5, 3.2))] + ([] if sign else [hole(x, band) for x in tiny_west])
    east = [hole((1.2, 3.8), (1.8, 3.2))] + ([] if sign else [hole(x, band) for x in tiny_east])
    north = [hole((-0.5, 0.5), (0.9, 3.1)), hole((3.5, 7.5), (1.95, 3.2)), hole((9.0, 15.0), (1.8, 3.2))] + ([] if sign else [hole((1.3, 1.9), (2.4, 3.0))])
    leg_south = [hole((-1.8, 1.4), (0.9, 3.5))]
    leg_west = [hole((6.7, 9.7), (0.9, 3.5)), hole((12.7, 14.7), (0.9, 3.5))] + ([] if sign else [hole((10.5, 11.7), (1.8, 3.2))])
    leg_east = [hole((7.0, 10.0), (0.9, 3.5))] + ([] if sign else [hole((11.0, 12.2), (1.8, 3.2))] + [hole(x, band) for x in tiny_court])
    tip = [] if sign else [hole(x, band) for x in tiny_tip]
    outer = hole((0, 15.5), (0, 4.45))
    wing = hole((15.5, 19.5), (0.34, 4.45))
    h.prism("wall-west", "house", W_, "side", outer, (-3, -2.6), west)
    h.prism("wall-east", "house", W_, "side", outer, (17.6, 18), east)
    h.prism("wall-north", "house", W_, "front", hole((-2.6, 17.6), (0, 4.45)), (0, 0.4), north)
    h.prism("wall-west-leg-south", "house", W_, "front", hole((-2.6, 2.1), (0, 4.45)), (15.1, 15.5), leg_south)
    h.prism("wall-west-leg-court", "house", W_, "side", hole((6.5, 15.5), (0.5, 3.7)), (2.1, 2.5), leg_west)
    h.prism("wall-bar-court", "house", W_, "front", hole((2.5, 12.5), (0.5, 3.7)), (6.1, 6.5), [hole((3.0, 12.0), (0.9, 3.5))])
    h.prism("wall-east-leg-court", "house", W_, "side", hole((6.5, 15.5), (0.5, 3.7)), (12.5, 12.9), leg_east)
    h.prism("wall-cantilever-court", "east-cantilever", W_, "side", wing, (12.5, 12.9), tip)
    h.prism("wall-cantilever-east", "east-cantilever", W_, "side", wing, (17.6, 18), tip)
    h.box("cantilever-tip-beam", "east-cantilever", W_, (19.3, 19.5), (3.7, 4.45), (12.9, 17.6))
    h.box("cantilever-tip-sill", "east-cantilever", W_, (19.3, 19.5), (0.34, 0.9), (12.9, 17.6))
    h.mat("concrete")
    h.box("cantilever-floor", "east-cantilever", W_, (15.5, 19.3), (0.34, 0.9), (12.9, 17.6))
    h.box("cantilever-roof", "east-cantilever", W_, (15.5, 19.3), (3.7, 4.15), (12.9, 17.6))
    h.prism("roof", "house", W_, "top", [(0.4, -2.6), (15.1, -2.6), (15.1, 2.5), (15.5, 2.5), (15.5, 4.5), (8.5, 4.5), (8.5, 10.5), (15.5, 10.5), (15.5, 17.6), (0.4, 17.6)], (3.7, 4.15))
    h.mat("insulated-render")
    h.prism("court-parapet", "house", W_, "top", [(8.2, 4.2), (15.5, 4.2), (15.5, 4.5), (8.5, 4.5), (8.5, 10.5), (15.5, 10.5), (15.5, 10.8), (8.2, 10.8)], (4.15, 4.45))
    h.face("cantilever-soffit-shadow", "east-cantilever", K_, "U", 0.34, hole((15.5, 19.5), (12.5, 18)))
    h.face("canopy-shade", "house", K_, "U", 3.7, [(6.5, 2.5), (15.5, 2.5), (15.5, 4.5), (8.5, 4.5), (8.5, 10.5), (15.5, 10.5), (15.5, 12.5), (6.5, 12.5)])
    h.face("shade-wall-east", "house", L_, "N", 18, outer, east)
    h.face("shade-cantilever-east", "east-cantilever", L_, "N", 18, wing, tip)
    h.face("shade-leg-south", "house", L_, "E", 15.5, hole((-3, 2.5), (0, 4.45)), leg_south, d2=False)
    h.face("shade-tip", "east-cantilever", L_, "E", 19.5, hole((12.5, 18), (0.34, 4.45)), [hole((12.9, 17.6), (0.9, 3.7))], d2=False)
    if not sign:
        h.face("parapet-shadow-roof", "house", K_, "T", 4.15, [(0.4, -2.6), (15.1, -2.6), (14.8, -2.3), (0.7, -2.3), (0.7, 17.3), (0.4, 17.6)])

    h.mat("glass")
    h.pane("glass-west-1", "house", "S", (2.4, 4.8), (2.4, 3.2), (-2.9, -2.86), gap, frame)
    h.pane("glass-west-7", "house", "S", (13.0, 14.6), (1.5, 3.2), (-2.9, -2.86), gap, frame)
    h.pane("glass-east-1", "house", "N", (1.2, 3.8), (1.8, 3.2), (17.86, 17.9), gap, frame)
    h.pane("glass-north-3", "house", "W", (3.5, 7.5), (1.95, 3.2), (0.1, 0.14), gap, frame)
    h.pane("glass-north-4", "house", "W", (9.0, 15.0), (1.8, 3.2), (0.1, 0.14), gap, frame)
    h.pane("glass-west-leg-south", "house", "E", (-1.8, 1.4), (0.9, 3.5), (15.36, 15.4), gap, frame)
    h.pane("glass-west-leg-court-1-fixed", "house", "N", (6.7, 8.25), (0.9, 3.5), (2.36, 2.4), gap, frame)
    h.pane("glass-west-leg-court-1-sliding", "bed-slider", "N", (8.15, 9.7), (0.9, 3.5), (2.29, 2.33), gap, frame)
    h.pane("glass-west-leg-court-3", "house", "N", (12.7, 14.7), (0.9, 3.5), (2.36, 2.4), gap, frame)
    h.pane("glass-bar-court", "house", "E", (3.0, 12.0), (0.9, 3.5), (6.36, 6.4), gap, frame)
    h.pane("glass-east-leg-court-1-fixed", "house", "S", (7.0, 8.55), (0.9, 3.5), (12.6, 12.64), gap, frame)
    h.pane("glass-east-leg-court-1-sliding", "study-slider", "S", (8.45, 10.0), (0.9, 3.5), (12.67, 12.71), gap, frame)
    h.pane("glass-loggia-fixed", "east-cantilever", "E", (12.9, 15.3), (0.9, 3.7), (17.8, 17.848))
    h.box("glass-loggia-sliding", "loggia-slider", K_, (17.848, 17.896), (0.9, 3.7), (15.2, 17.6), role="glazing", views="")
    h.body("glass-loggia-slider", "loggia-slider", K_, ["glass-loggia-sliding"], (-15.2, 17.896, 3.7))
    if sign:
        for i, x in enumerate(tiny_west[::2]):
            h.face(f"tiny-window-west-{i + 1}", "house", K_, "S", -3.0, hole((x[0] - 0.2, x[1] + 0.2), (band[0] - 0.15, band[1] + 0.15)))
        for i, x in enumerate(tiny_east[::2]):
            h.face(f"tiny-window-east-{i + 1}", "house", K_, "N", 18.0, hole((x[0] - 0.2, x[1] + 0.2), (band[0] - 0.15, band[1] + 0.15)))
    if not sign:
        h.pane("glass-north-2", "house", "W", (1.3, 1.9), (2.4, 3.0), (0.1, 0.14), small, frame)
        h.pane("glass-west-leg-court-2", "house", "N", (10.5, 11.7), (1.8, 3.2), (2.36, 2.4), small, frame)
        h.pane("glass-east-leg-court-2", "house", "S", (11.0, 12.2), (1.8, 3.2), (12.6, 12.64), small, frame)
        for i, x in enumerate(tiny_west):
            h.pane(f"tiny-window-west-{i + 1}", "house", "S", x, band, (-2.9, -2.86), small, frame)
        for i, x in enumerate(tiny_east):
            h.pane(f"tiny-window-east-{i + 1}", "house", "N", x, band, (17.86, 17.9), small, frame)
        for i, x in enumerate(tiny_court):
            h.pane(f"tiny-window-east-leg-court-{i + 1}", "house", "S", x, band, (12.6, 12.64), small, frame)
        for i, x in enumerate(tiny_tip):
            h.pane(f"tiny-window-cantilever-court-{i + 1}", "east-cantilever", "S", x, band, (12.6, 12.64), small, frame)
            h.pane(f"tiny-window-cantilever-east-{i + 1}", "east-cantilever", "N", x, band, (17.86, 17.9), small, frame)
        h.mat("safety-glass")
        h.box("rail-glass-loggia", "east-cantilever", L_, (19.428, 19.44), (0.9, 2.0), (12.9, 17.6), role="glazing", flags=("sheet",))
        h.box("rail-glass-east", "house", L_, (12.81, 15.5), (4.45, 5.15), (17.844, 17.856), role="glazing", flags=("sheet",))
        h.box("rail-glass-east-tip", "east-cantilever", L_, (15.5, 19.04), (4.45, 5.15), (17.844, 17.856), role="glazing", flags=("sheet",))
        h.box("rail-glass-tip", "east-cantilever", L_, (19.344, 19.356), (4.45, 5.15), (12.96, 17.54), role="glazing", flags=("sheet",))
        h.box("rail-glass-court-tip", "east-cantilever", L_, (15.5, 19.04), (4.45, 5.15), (12.644, 12.656), role="glazing", flags=("sheet",))
        h.box("rail-glass-court", "house", L_, (11.96, 15.5), (4.45, 5.15), (12.644, 12.656), role="glazing", flags=("sheet",))
        h.box("rail-glass-west", "house", L_, (11.644, 11.656), (4.45, 5.15), (12.96, 17.79), role="glazing", flags=("sheet",))
    if rich:
        h.mat("aluminium")
        for i, z in enumerate((5.25, 7.5, 9.75)):
            h.box(f"mullion-bar-court-{i + 1}", "house", W_, (6.38, 6.46), (0.9 + gap, 3.5 - gap), (z - 0.05, z + 0.05), role="detail")
    h.mat("oak")
    h.box("door-north", "house", W_, (0.06, 0.14), (0.9, 3.1), (-0.5, 0.5), role="detail")
    if fine:
        h.face("door-handle", "house", K_, "W", 0.06, K([(0.32, 1.9), (0.34, 2.05), (0.32, 2.2)], 0.035).points)
    h.mat("glass")
    if not sign:
        h.glint("leg-south-glint-1", "house", "E", 15.4 + proud, -1.3, (0.9 + gap, 3.5 - gap), 0.24, 0.8)
        h.glint("bar-court-glint-1", "house", "E", 6.4 + proud, 3.6, (0.9 + gap, 3.5 - gap), 0.26, 0.8)
    if rich:
        h.glint("west-7-glint-1", "house", "S", -2.9 - proud, 13.3, (1.5 + gap, 3.2 - gap), 0.2, 0.55)
        h.glint("loggia-glint-1", "east-cantilever", "E", 17.848, 13.3, (0.9, 3.7), 0.24, 0.85)
        h.glint("bar-court-glint-2", "house", "E", 6.4 + proud, 8.1, (0.9 + gap, 3.5 - gap), 0.22, 0.8)
        h.glint("north-4-glint-1", "house", "W", 0.1 - proud, 10.2, (1.8 + gap, 3.2 - gap), 0.22, 0.45)
    if fine:
        h.glint("west-1-glint-1", "house", "S", -2.91, 2.9, (2.4 + gap, 3.2 - gap), 0.16, 0.25)
        h.glint("leg-south-glint-2", "house", "E", 15.41, -0.9, (0.9 + gap, 3.5 - gap), 0.08, 0.8)
        h.glint("bar-court-glint-3", "house", "E", 6.41, 4.0, (0.9 + gap, 3.5 - gap), 0.08, 0.8)
        h.glint("east-1-glint-1", "house", "N", 17.91, 1.6, (1.8 + gap, 3.2 - gap), 0.18, 0.45)

    h.mat("concrete")
    flight = [(4.824, 0)]
    if rich:
        for i in range(24):
            flight += [(4.824 + 0.274 * i, 0.178 * (i + 1)), (5.098 + 0.274 * i, 0.178 * (i + 1))]
    else:
        flight += [(11.4, 4.272)]
    h.prism("balcony-stair", "house", W_, "side", flight + [(11.4, 3.95), (5.32, 0)], (18, 19))
    h.box("balcony-stair-landing", "house", W_, (11.4, 12.6), (4.25, 4.45), (18, 19))

    h.mat("magenta-steel")
    ink = K_ if sign else D_
    r = 0.0445
    rise = [(0.85, 0.0), (1.315, 0.2), (1.78, 0.346), (2.245, 0.4), (2.71, 0.346), (3.175, 0.2), (3.64, 0.0)]
    columns = [(8.25, 4.25, 0.7071, 0.7071), (8.25, 6.4, 1, 0), (8.25, 8.6, 1, 0), (8.25, 10.75, 0.7071, -0.7071), (10.55, 4.25, 0, 1), (12.95, 4.25, 0, 1), (15.25, 4.25, 0, 1), (10.55, 10.75, 0, -1), (12.95, 10.75, 0, -1), (15.25, 10.75, 0, -1)]
    for i, (x, z, dx, dz) in enumerate(columns):
        h.pipe(f"column-{i + 1}", "house", ink, [(x, 0.85, z), (x, 3.64, z)] if sign else [(x + dx * b, y, z + dz * b) for y, b in rise], r)
    h.pipe("rail-east", "house", ink, [(12.75, 5.255, 17.85), (15.5, 5.255, 17.85)], r)
    curve = [(19.1, 17.85), (19.165, 17.841), (19.225, 17.816), (19.277, 17.777), (19.317, 17.725), (19.341, 17.665), (19.35, 17.6)] if not sign else [(19.1, 17.85), (19.277, 17.777), (19.35, 17.6)]
    h.pipe("rail-tip", "east-cantilever", ink, [(15.5, 5.255, 17.85)] + [(x, 5.255, z) for x, z in curve] + [(x, 5.255, 30.5 - z) for x, z in curve[::-1]] + [(15.5, 5.255, 12.65)], r)
    h.pipe("rail-court", "house", ink, [(15.5, 5.255, 12.65)] + [(31.0 - x, 5.255, 30.5 - z) for x, z in curve] + [(11.65, 5.255, 17.85)], r)
    posts = [("house", 12.75, 17.85, 0, 1), ("house", 14.4, 17.85, 0, 1), ("east-cantilever", 16.05, 17.85, 0, 1), ("east-cantilever", 17.7, 17.85, 0, 1), ("east-cantilever", 19.1, 17.85, 0, 1), ("east-cantilever", 19.277, 17.777, 0.7071, 0.7071), ("east-cantilever", 19.35, 17.6, 1, 0), ("east-cantilever", 19.35, 16.425, 1, 0), ("east-cantilever", 19.35, 15.25, 1, 0), ("east-cantilever", 19.35, 14.075, 1, 0), ("east-cantilever", 19.35, 12.9, 1, 0), ("east-cantilever", 19.277, 12.723, 0.7071, -0.7071), ("east-cantilever", 19.1, 12.65, 0, -1), ("east-cantilever", 17.7, 12.65, 0, -1), ("east-cantilever", 16.05, 12.65, 0, -1), ("house", 14.4, 12.65, 0, -1), ("house", 12.75, 12.65, 0, -1), ("house", 11.9, 12.65, 0, -1), ("house", 11.723, 12.723, -0.7071, -0.7071), ("house", 11.65, 12.9, -1, 0), ("house", 11.65, 14.55, -1, 0), ("house", 11.65, 16.2, -1, 0), ("house", 11.65, 17.85, -1, 0)]
    for i, (bone, x, z, dx, dz) in enumerate(posts):
        if sign and i % 4 == 0:
            h.pipe(f"rail-post-{i + 1}", bone, ink, [(x, 4.43, z), (x, 5.255, z)], r, role="detail")
    if not sign:
        for i, (bone, x, z, dx, dz) in enumerate(posts):
            if far and i % 2:
                continue
            bulge = [(4.43, 0.0), (4.636, 0.071), (4.843, 0.1), (5.049, 0.071), (5.255, 0.0)] if fine else [(4.43, 0.0), (5.255, 0.0)]
            h.pipe(f"rail-post-{i + 1}", bone, ink, [(x + dx * b, y, z + dz * b) for y, b in bulge], r, role="detail")
        h.pipe("balcony-stair-prop", "house", ink, [(12.3, -0.02, 18.75), (12.125, 0.695, 18.75), (11.997, 1.41, 18.75), (11.95, 2.125, 18.75), (11.997, 2.84, 18.75), (12.125, 3.555, 18.75), (12.3, 4.27, 18.75)], r)
    else:
        h.pipe("balcony-stair-prop", "house", ink, [(12.3, -0.02, 18.75), (12.3, 4.27, 18.75)], r)
    rail = [(4.824, -0.02), (4.824, 0.814), (4.837, 0.898), (4.875, 0.968), (4.938, 1.024), (11.338, 5.182), (11.381, 5.204), (11.426, 5.218), (11.474, 5.222), (12.3, 5.222), (12.439, 5.194), (12.522, 5.111), (12.55, 4.972), (12.55, 4.43)] if rich else [(4.824, -0.02), (4.824, 0.9), (4.94, 1.024), (11.34, 5.182), (11.47, 5.222), (12.3, 5.222), (12.55, 4.972), (12.55, 4.43)]
    h.pipe("balcony-stair-rail", "house", ink, [(x, y, 18.95) for x, y in rail], r)

    if mid:
        h.cut("f", "leg-south-glint-1")
        h.cut("p", *[f"rail-post-{i}" for i in range(2, 24, 2)])
    if far:
        h.cut("f", "bar-court-glint-1")
        h.cut("p", "ripple-1", "balcony-stair-prop", "parapet-shadow-roof")
    if sign:
        h.cut("f", "deck-step-*", "balcony-stair-prop", "balcony-stair-rail", "rail-east", "rail-tip", "rail-post-*")

draw, model = sheet(build, SLUG)
