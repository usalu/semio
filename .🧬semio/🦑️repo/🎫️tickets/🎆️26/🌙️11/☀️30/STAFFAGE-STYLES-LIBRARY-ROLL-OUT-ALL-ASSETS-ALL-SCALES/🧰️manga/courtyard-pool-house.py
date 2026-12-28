"""🏊️ Courtyard pool house in manga ink: an ivory U of one storey on white paper with bold tall hexagons in 50 % tone pressed into it, a stepped court whose black L of water runs out under the flying east leg, glass as black cuts with glints, a straight stair up to the roof balcony and its one rail as a black line that never breaks."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "courtyard-pool-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the courtyard pool house: every wall, pane, figure, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hofhauses mit Becken gezeichnet und modelliert: jede Wand, Scheibe, Figur, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilever of 4 m, the canopy of 2 m, pool, stair and the rail of 89 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragung von 4 m, das Vordach von 2 m, Becken, Treppe und das Rohrgeländer von 89 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The ivory skin is white paper; tall hexagons are pressed into it as bold 50 % figures with a fine contour, in staggered rows round the house; windows are black cuts in white frames at the place of their room, the court front one black band under the canopy; the pool is a black L with white ripples running under the flying loggia; the rail of the roof balcony is one black line with six equal bends.", "Die elfenbeinfarbene Schale ist weißes Papier; hohe Sechsecke sind als kräftige 50-%-Figuren mit feiner Kontur eingedrückt, in versetzten Reihen rund ums Haus; Fenster sind schwarze Schnitte in weißen Rahmen am Ort ihres Raumes, die Hoffront ein schwarzes Band unter dem Vordach; das Becken ist ein schwarzes L mit weißen Wellen, das unter die schwebende Loggia läuft; das Geländer des Dachbalkons ist eine schwarze Linie mit sechs gleichen Bögen."), PROPORTION, ("Each wall is one closed solid with its openings and one skin with the figures cut through; the hexagons are larger and fewer than in the realistic ornament; decks are one plate per level.", "Jede Wand ist ein geschlossener Körper mit ihren Öffnungen und einer Schale mit durchgeschnittenen Figuren; die Sechsecke sind größer und weniger als im realistischen Ornament; Decks sind eine Platte je Ebene."), ("Interior, cellar rooms, linings, sills, clamps, gravel.", "Innenausbau, Kellerräume, Laibungen, Fensterbänke, Klemmen, Kies.")),
    "100": (("The same house bolder: half as many and larger hexagons, every window kept, one glint per large pane, two ripples, the rail as one black line.", "Dasselbe Haus kräftiger: halb so viele und größere Sechsecke, jedes Fenster bleibt, ein Glanz je großer Scheibe, zwei Wellen, das Geländer als eine schwarze Linie."), PROPORTION, ("Panes fill their openings; the stair has nine steps.", "Scheiben füllen ihre Öffnungen; die Treppe hat neun Stufen."), ("Interior, second glints, tufts, half of the mullions.", "Innenausbau, zweite Glanzlichter, Büschel, die Hälfte der Pfosten.")),
    "200": (("The white U round its court: smooth walls with the chosen windows as black cuts, shaded sides in 20 % tone, the black L of water with one ripple, stepped decks in two levels, the rail as one black line over the glass.", "Das weiße U um seinen Hof: glatte Wände mit den gewählten Fenstern als schwarze Schnitte, Schattenseiten im 20-%-Raster, das schwarze L aus Wasser mit einer Welle, gestufte Decks in zwei Ebenen, das Geländer als eine schwarze Linie über dem Glas."), PROPORTION, ("The ornament closes to a smooth wall; the stair is a ramp.", "Das Ornament schließt sich zur glatten Wand; die Treppe ist eine Rampe."), ("Hexagons, frames, mullions, board strokes, glints.", "Sechsecke, Rahmen, Pfosten, Dielenstriche, Glanzlichter.")),
    "500": (("The sign of the house: a white U with a black court front, one leg flying over a black L of water, the rail as one black stroke of true width.", "Das Zeichen des Hauses: ein weißes U mit schwarzer Hoffront, ein Schenkel schwebt über einem schwarzen L aus Wasser, das Geländer als ein schwarzer Strich in wahrer Breite."), PROPORTION, ("Each opening is one black pane; one step stands for four.", "Jede Öffnung ist eine schwarze Scheibe; eine Stufe steht für vier."), ("Ornament, railing glass, glints, ripples, breakfast steps, canopy of the door.", "Ornament, Geländerglas, Glanzlichter, Wellen, Stufen des Frühstücksplatzes, Vordach der Tür.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed walls with real openings, the skin 30 mm in front with the hexagons cut through to the 50 % tone, 20 % tone on the east and south faces, a dark room behind every opening, black soffits, panes and water, the rail one loft whose bends all have 0.80 m.", "Die Zeichnung 1:50 als Körper: geschlossene Wände mit echten Öffnungen, die Schale 30 mm davor mit bis zum 50-%-Raster durchgeschnittenen Sechsecken, 20-%-Raster auf Ost- und Südflächen, hinter jeder Öffnung ein dunkler Raum, Untersichten, Scheiben und Wasser schwarz, das Geländer ein Loft, dessen Bögen alle 0,80 m haben."), PROPORTION, ("Shading is geometry: the faces turned from the light carry a toned skin.", "Schattierung ist Geometrie: die vom Licht abgewandten Flächen tragen eine gerasterte Schale."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls with half as many hexagons.", "Die Zeichnung 1:100 als Körper: dieselben Wände mit halb so vielen Sechsecken."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth walls with their windows, two steps per deck, the rail one loft.", "Die Zeichnung 1:200 als Körper: glatte Wände mit ihren Fenstern, zwei Stufen je Deck, das Geländer ein Loft."), PROPORTION, ("One slab per wall.", "Eine Scheibe je Wand."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: white slabs with black glass round a black L of water, black rail.", "Das Zeichen 1:500 als Körper: weiße Scheiben mit schwarzem Glas um ein schwarzes L aus Wasser, schwarzes Geländer."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})

TALL = (0.9, 3.3)


def hexagon(w, t):
    """🐝️ One tall hexagon of the ornament, `w` wide and `t` high, standing on its tip."""
    a, b = w / 2, t / 2 - w * 0.3
    return lambda u, v: [(u + x, v + y) for x, y in ((-a, -b), (0, -t / 2), (a, -b), (a, b), (0, t / 2), (-a, b))]


def span(a, b, step):
    return [a + step * i for i in range(int(round((b - a) / step)) + 1)]


def ground(h, rich, fine, far, sign):
    pool = [(11.6, -1.7), (20.2, -1.7), (20.2, 10.75), (16.9, 10.75), (16.9, 1.7), (11.6, 1.7)]
    water = [(11.9, -1.4), (19.9, -1.4), (19.9, 10.45), (17.2, 10.45), (17.2, 1.4), (11.9, 1.4)]
    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-7, 26), (-2.9, -0.15), (-16.75, 16.75), role3="ground", views="p" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-7, 26), (-2.9, 0), (-16.75, 16.75), views="ef", d3=False)
    h.mat("lawn")
    h.prism("terrain-lawn", "site", W_, "top", hole((-7, 26), (-16.75, 16.75)), (-0.15, 0), [pool], role3="ground", views="p" if sign else "efp")
    if not sign:
        h.mat("paving")
        h.box("terrain-path", "site", L_, (-7, 0), (-0.15, 0.01), (-1, 1), role3="ground")
        h.prism("terrain-courtyard", "site", W_, "top", [(9.5, -3.75), (16.5, -3.75), (16.5, -7.75), (21, -7.75), (21, 11.25), (16.5, 11.25), (16.5, 3.75), (9.5, 3.75)], (-0.15, 0.005), [pool], role3="ground")
    h.mat("lawn")
    h.face("cast-shadow-east", "site", K_, "T", 0.005, [(0, 12.25), (1.2, 13.45), (22.7, 13.45), (22.7, 7.95), (20.5, 5.75), (20.5, 12.25)], role3="ground")
    h.face("cast-shadow-west-leg", "site", K_, "T", 0.005, [(16.5, -11.75), (18.7, -9.55), (18.7, -3.55), (16.5, -5.75)], role3="ground")
    if fine:
        for i, (x, z, tall) in enumerate([(-5.2, -14.6, 0.2), (22.4, -13.2, 0.18), (-4.1, 14.9, 0.22), (24.2, -6.5, 0.16), (-5.6, -9.4, 0.18), (10.9, 15.7, 0.2), (3.1, -15.2, 0.16), (23.6, 15.1, 0.2)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)

    h.mat("concrete")
    h.prism("pool-walls", "site", W_, "top", pool, (-1.5, 0), [water], views="")
    h.box("pool-floor", "site", W_, (11.6, 20.2), (-1.75, -1.5), (-1.7, 10.75), views="")
    h.mat("stone")
    h.prism("pool-coping", "site", W_, "top", pool, (0, 0.05), [water])
    h.mat("water")
    h.prism("pool-water", "pool-water", K_, "top", water, (-1.5, -0.1), role="glazing", views="p")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    for i, (x, z, n, w) in enumerate([(12.9, -0.4, 8, 0.09), (17.6, 4.2, 4, 0.11), (14.6, 0.5, 6, 0.08)][: 3 if fine else 2 if rich else 1 if far else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -0.1, zig(x, z, n, w if fine else 0.14 if rich else 0.2))

    h.mat("larch")
    h.prism("deck", "site", W_, "top", [(7.5, -5.75), (16.5, -5.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (7.5, 5.75)], (0, 0.87))
    h.box("deck-breakfast", "site", W_, (3.5, 9.3), (0, 0.87), (11.25, 13.87))
    ring = lambda a, b: [(9.5 + a, -3.75 + a), (16.5, -3.75 + a), (16.5, -3.75 + b), (9.5 + b, -3.75 + b), (9.5 + b, 3.75 - b), (16.5, 3.75 - b), (16.5, 3.75 - a), (9.5 + a, 3.75 - a)]
    steps = ((0.0, 0.28, 0.696), (0.28, 0.56, 0.522), (0.56, 0.84, 0.348), (0.84, 1.12, 0.174)) if rich else ((0.0, 0.56, 0.6), (0.56, 1.12, 0.3)) if far else ((0.0, 1.12, 0.4),)
    for i, (a, b, top) in enumerate(steps):
        h.prism(f"deck-step-{i + 1}", "site", W_ if i % 2 or sign else L_, "top", ring(a, b), (0, top))
    skirt = lambda a, b: [(3.5 - a, 11.25), (3.5 - b, 11.25), (3.5 - b, 13.87 + b), (9.3 + b, 13.87 + b), (9.3 + b, 12.25), (9.3 + a, 12.25), (9.3 + a, 13.87 + a), (3.5 - a, 13.87 + a)]
    for i, (a, b, top) in enumerate(((0.0, 0.56, 0.58), (0.56, 1.12, 0.29)) if rich else ((0.0, 1.12, 0.4),) if far else ()):
        h.prism(f"breakfast-step-{i + 1}", "site", W_ if i else L_, "top", skirt(a, b), (0, top))
    if rich:
        strokes = [((9.0, -5.4), (9.02, 5.2), 0.045), ((10.2, -5.2), (15.8, -5.18), 0.04), ((8.2, 0.9), (8.22, 5.1), 0.04), ((10.6, 4.8), (16.0, 4.82), 0.045), ((11.4, -4.4), (14.6, -4.38), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"deck-board-{i + 1}", "site", K_, "T", 0.87, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
        strokes = [((3.9, 12.5), (8.9, 12.52), 0.045), ((4.6, 13.3), (9.0, 13.28), 0.04)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:1]):
            h.face(f"breakfast-board-{i + 1}", "site", K_, "T", 0.87, K([a, ((a[0] + b[0]) / 2, a[1] + 0.02), b], w if fine else 0.06).points)


def walls(h, rich, fine, sign):
    """🧱️ The U: outer walls, court walls under the canopy, the flying leg, all of one ivory skin."""
    w, t = (0.46, 0.84) if fine else (0.66, 1.14)
    rows = [(0.9, 0), (1.68, 0.35), (2.46, 0), (3.24, 0.35), (3.95, 0)] if fine else [(1.05, 0), (2.1, 0.5), (3.7, 0)]
    pitch = 0.7 if fine else 1.0
    def struck(first, last, outline, openings):
        return field(hexagon(w, t), span(first, last, pitch), rows, outline, openings, 0.07) if rich else []
    west = [hole((1.1, 2.7), (1.8, 3.3)), hole((4.8, 6.4), (1.8, 3.3)), hole((7.55, 8.95), (2.4, 3.3)), hole((9.95, 11.35), (2.4, 3.3))]
    east = [hole((1.0, 3.0), (1.8, 3.3)), hole((4.05, 6.65), TALL), hole((7.3, 9.1), TALL)]
    north = [hole((-0.55, 0.55), TALL), hole((-5.55, -2.75), (1.85, 3.3)), hole((4.35, 9.95), (1.85, 3.3)), hole((-7.15, -6.35), TALL), hole((1.95, 2.75), (2.4, 3.3))]
    leg = [hole((8.0, 11.0), TALL), hole((12.5, 15.5), TALL)]
    tip_court = [hole((18.15, 18.75), (1.7, 2.3)), hole((19.45, 19.85), (2.2, 2.8))]
    tip_east = [hole((18.45, 19.05), (1.7, 2.3))]
    h.mat("concrete")
    h.box("cellar", "house", W_, (0.03, 16.47), (-2.4, 0), (-11.72, -5.78), views="")
    h.mat("skin")
    outer, wing = hole((0, 16.5), (0, 4.45)), hole((16.5, 20.5), (0.34, 4.45))
    boarded = [hole((2.3, 10.5), (0, 0.9)), hole((9.1, 15.6), (0, 4.45))]
    h.clad("wall-west", "house", "S", outer, -11.75, west, struck(0.4, 16.2, outer, west), W_, D_, role="detail")
    h.clad("wall-east", "house", "N", outer, 11.25, east, struck(0.5, 16.2, outer, east + boarded), W_, D_, L_, role="detail")
    face = hole((-11.35, 10.85), (0, 4.45))
    h.clad("wall-north", "house", "W", face, 0.0, north, struck(-10.9, 10.6, face, north + [hole((-1.25, 1.25), (0, 3.7))]), W_, D_, role="detail")
    end, south = hole((-11.35, -6.15), (0, 4.45)), [hole((-10.65, -6.85), TALL)]
    h.clad("wall-west-leg-south", "house", "E", end, 16.5, south, struck(-10.95, -6.2, end, south), W_, D_, L_, role="detail")
    h.box("wall-west-leg-front", "house", W_, (16.09, 16.1), (0, 4.45), (-11.75, -5.75), views="f", d3=False)
    court = hole((7.5, 16.5), (0.5, 3.7))
    h.clad("wall-west-leg-court", "house", "N", court, -5.75, leg, [], W_, K_, L_)
    h.clad("wall-bar-court", "house", "E", hole((-5.75, 5.75), (0.5, 3.7)), 7.5, [hole((-5.4, 5.3), TALL)], [], W_, K_, L_)
    h.clad("wall-east-leg-court", "house", "S", court, 5.75, leg, struck(11.75, 11.75, court, leg) + (struck(16.1, 16.1, court, leg) if fine else []), W_, D_, role="detail")
    h.clad("wall-cantilever-court", "east-cantilever", "S", wing, 5.75, tip_court, struck(16.9, 20.2, wing, tip_court), W_, D_, role="detail")
    h.clad("wall-cantilever-east", "east-cantilever", "N", wing, 11.25, tip_east, struck(16.9, 20.2, wing, tip_east), W_, D_, L_, role="detail")
    h.box("cantilever-tip-beam", "east-cantilever", L_, (20.1, 20.5), (3.7, 4.45), (6.15, 10.85), views="")
    h.box("cantilever-tip-sill", "east-cantilever", L_, (20.1, 20.5), (0.37, 0.9), (6.15, 10.85), views="")
    h.prism("cantilever-frame", "east-cantilever", W_, "front", hole((5.75, 11.25), (0.34, 4.45)), (20.1, 20.5), [hole((6.05, 10.95), (0.9, 3.7))], views="f", d3=False)
    h.mat("concrete")
    h.box("cantilever-floor", "east-cantilever", W_, (16.5, 20.1), (0.37, 0.9), (6.15, 10.85), views="")
    h.box("cantilever-soffit", "east-cantilever", K_, (16.5, 20.47), (0.34, 0.37), (5.78, 11.22), views="")
    h.prism("roof", "house", W_, "top", [(0.4, -11.35), (16.1, -11.35), (16.1, -4.15), (9.1, -4.15), (9.1, 4.15), (11.3, 4.15), (11.3, 10.85), (0.4, 10.85)], (3.7, 4.15), views="p")
    h.mat("skin")
    canopy = [(7.5, -5.75), (16.5, -5.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (7.5, 5.75)]
    h.face("canopy-shade", "house", K_, "U", 3.7, canopy)
    edge = [(9.1, -4.15), (16.1, -4.15), (16.1, -5.75), (16.5, -5.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (16.1, 5.75), (16.1, 4.15), (9.1, 4.15)]
    h.prism("canopy-edge", "house", W_, "top", edge, (3.67, 4.45))
    if rich:
        small = hexagon(0.36 if fine else 0.44, 0.62)
        for i, u in enumerate((-3.0, -1.8, -0.6, 0.6, 1.8, 3.0) if fine else (-2.6, 0.0, 2.6)):
            h.face(f"canopy-figure-{i + 1}", "house", D_, "E", 9.5, small(u, 4.06))
    h.mat("aluminium")
    h.prism("coping", "house", W_, "top", [(0, -11.75), (16.5, -11.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (20.5, 5.75), (20.5, 11.25), (0, 11.25)], (4.45, 4.48), [[(0.4, -11.35), (16.1, -11.35), (16.1, -4.15), (9.1, -4.15), (9.1, 4.15), (11.3, 4.15), (11.3, 10.85), (0.4, 10.85)], hole((11.7, 20.1), (6.15, 10.85))])
    h.mat("larch")
    h.box("balcony-deck", "house", W_, (11.7, 20.1), (4.07, 4.2), (6.15, 10.85), views="p")
    if not sign:
        h.mat("roof-gravel")
        h.face("parapet-shadow-roof", "house", K_, "T", 4.15, [(0.4, 10.85), (11.3, 10.85), (11.0, 10.55), (0.7, 10.55), (0.7, -11.05), (0.4, -11.35)])
        h.face("balcony-shadow", "house", K_, "T", 4.2, [(11.7, 10.85), (20.1, 10.85), (19.8, 10.55), (12.0, 10.55), (12.0, 6.45), (11.7, 6.15)])
    if fine:
        for i, (z, a, b) in enumerate(((7.3, 12.4, 19.6), (8.5, 12.6, 17.2), (9.7, 13.1, 19.7))):
            h.face(f"balcony-board-{i + 1}", "house", K_, "T", 4.2, K([(a, z), ((a + b) / 2, z + 0.01), (b, z)], 0.045).points)


def rooms(h, rich):
    """🕳️ The dark heart of the U: a room stays empty behind every opening; behind the loggia it reaches from wall to wall."""
    h.mat("plaster")
    h.prism("rooms", "house", K_, "top", [(1.2, -10.5), (15.3, -10.5), (15.3, -6.9), (6.2, -6.9), (6.2, 6.9), (16.3, 6.9), (16.3, 6.15), (16.4, 6.15), (16.4, 10.85), (16.3, 10.85), (16.3, 10.0), (1.2, 10.0)], (0.0, 3.7), views="")
    if rich:
        h.mat("screed")
        h.prism("rooms-floor", "house", W_, "top", [(0.4, -11.35), (16.1, -11.35), (16.1, -6.15), (7.1, -6.15), (7.1, 6.15), (16.5, 6.15), (16.5, 10.85), (0.4, 10.85)], (0.0, 0.9), views="")


def openings(h, rich, fine, far, sign):
    h.mat("glass")
    g, frame = 0.06 if fine else 0.0, "frame"
    proud = 0.01 if g else 0.0
    high = (1.8, 3.3)
    for name, x, y in (("child-1", (1.1, 2.7), high), ("child-2", (4.8, 6.4), high), ("bath", (7.55, 8.95), (2.4, 3.3)), ("master-bath", (9.95, 11.35), (2.4, 3.3))):
        h.pane(f"glass-{name}", "house", "S", x, y, (-11.64, -11.6), g, frame)
    h.pane("glass-kitchen-east", "house", "N", (1.0, 3.0), high, (11.1, 11.14), g, frame)
    h.pane("glass-dining-fixed", "house", "N", (4.05, 5.4), TALL, (11.1, 11.14), g, frame)
    h.pane("glass-dining-sliding", "dining-slider", "N", (5.3, 6.65), TALL, (11.03, 11.07), g, frame)
    h.pane("glass-morning-fixed", "house", "N", (7.3, 8.25), TALL, (11.1, 11.14), g, frame)
    h.pane("glass-morning-sliding", "morning-slider", "N", (8.15, 9.1), TALL, (11.03, 11.07), g, frame)
    for name, z, y in (("corridor", (-7.15, -6.35), TALL), ("study", (-5.55, -2.75), (1.85, 3.3)), ("pantry", (1.95, 2.75), (2.4, 3.3)), ("kitchen", (4.35, 9.95), (1.85, 3.3))):
        h.pane(f"glass-{name}", "house", "W", z, y, (0.11, 0.15), g, frame)
    h.pane("glass-master-south", "house", "E", (-10.65, -6.85), TALL, (16.35, 16.39), g, frame)
    h.pane("glass-gallery-fixed", "house", "N", (8.0, 9.55), TALL, (-5.89, -5.85), g, frame)
    h.pane("glass-gallery-sliding", "gallery-slider", "N", (9.45, 11.0), TALL, (-5.96, -5.92), g, frame)
    h.pane("glass-master-fixed", "house", "N", (12.5, 14.05), TALL, (-5.89, -5.85), g, frame)
    h.pane("glass-master-sliding", "master-slider", "N", (13.95, 15.5), TALL, (-5.96, -5.92), g, frame)
    h.pane("glass-bar-court-1", "house", "E", (-5.4, 0.02), TALL, (7.35, 7.39), g, frame)
    h.box("glass-bar-court-3-sliding", "hall-slider", K_, (7.27, 7.31), TALL, (-0.03, 1.25), role="glazing", views="")
    h.pane("glass-bar-court-2", "house", "E", (1.25, 5.3), TALL, (7.35, 7.39), g, frame)
    h.pane("glass-living-fixed", "house", "S", (8.0, 9.55), TALL, (5.85, 5.89), g, frame)
    h.pane("glass-living-sliding", "living-slider", "S", (9.45, 11.0), TALL, (5.92, 5.96), g, frame)
    h.pane("glass-living-2", "house", "S", (12.5, 15.5), TALL, (5.85, 5.89), g, frame)
    h.pane("glass-loggia-fixed", "east-cantilever", "E", (6.05, 8.55), (0.9, 3.7), (17.35, 17.398))
    h.box("glass-loggia-sliding", "loggia-slider", K_, (17.398, 17.446), (0.9, 3.7), (8.45, 10.95), role="glazing", views="")
    h.body("glass-loggia-slider", "loggia-slider", K_, ["glass-loggia-sliding"], (-8.45, 17.446, 3.7))
    h.body("glass-hall-slider", "hall-slider", K_, ["glass-bar-court-3-sliding"], (0.03, 7.31, 3.3))
    h.pane("glass-loggia-seat", "east-cantilever", "S", (18.15, 18.75), (1.7, 2.3), (5.86, 5.9), g, frame)
    h.pane("glass-loggia-stand", "east-cantilever", "S", (19.45, 19.85), (2.2, 2.8), (5.86, 5.9), g * 0.8, frame)
    h.pane("glass-loggia-lounger", "east-cantilever", "N", (18.45, 19.05), (1.7, 2.3), (11.1, 11.14), g, frame)
    h.flat("front", "loggia-depth", "east-cantilever", K_, 17.3, [hole((6.05, 10.95), (0.9, 3.7))], "body")
    if not sign:
        h.mat("safety-glass")
        h.box("rail-glass-loggia", "east-cantilever", L_, (20.428, 20.44), (0.9, 2.0), (6.05, 10.95), role="glazing", flags=("sheet",))
    if rich:
        h.mat("frame")
        for i, z in enumerate((-4.35, -3.3, -2.25, -1.2, 2.26, 3.27, 4.29) if fine else (-3.3, -1.2, 3.27)):
            h.box(f"mullion-bar-court-{i + 1}", "house", W_, (7.38, 7.46), (0.9 + g, 3.3 - g), (z - 0.05, z + 0.05), role="detail", views="f")
    h.mat("oak")
    h.box("door-north", "house", W_, (0.09, 0.15), TALL, (-0.55, 0.55), role="detail")
    if fine:
        h.face("door-handle", "house", K_, "W", 0.09, K([(0.37, 1.9), (0.39, 2.05), (0.37, 2.2)], 0.035).points)
    h.mat("glass")
    tall, low = (0.9 + g, 3.3 - g), (1.8 + g, 3.3 - g)
    if rich:
        h.glint("master-south-glint-1", "house", "E", 16.39 + proud, -10.2, tall, 0.24, 0.8)
        h.glint("bar-court-glint-1", "house", "E", 7.39 + proud, -3.05, tall, 0.22, 0.6)
        h.glint("bar-court-glint-2", "house", "E", 7.39 + proud, 2.4, tall, 0.2, 0.6)
        h.glint("child-2-glint-1", "house", "S", -11.64 - proud, 5.2, low, 0.2, 0.55)
        h.glint("child-1-glint-1", "house", "S", -11.64 - proud, 1.45, low, 0.2, 0.55)
        h.glint("loggia-glint-1", "east-cantilever", "E", 17.398, 6.55, (0.9, 3.7), 0.24, 0.85)
        h.glint("kitchen-glint-1", "house", "W", 0.11 - proud, 5.45, (1.85 + g, 3.3 - g), 0.22, 0.45)
        h.glint("living-glint-1", "house", "S", 5.85 - proud, 13.1, tall, 0.22, 0.7)
        h.glint("gallery-glint-1", "house", "N", -5.85 + proud, 8.3, tall, 0.2, 0.7)
    if fine:
        h.glint("master-south-glint-2", "house", "E", 16.4, -9.75, tall, 0.08, 0.8)
        h.glint("living-glint-2", "house", "S", 5.84, 13.5, tall, 0.08, 0.7)
        h.glint("living-glint-3", "house", "S", 5.84, 8.3, tall, 0.2, 0.7)
        h.glint("kitchen-east-glint-1", "house", "N", 11.15, 1.6, low, 0.18, 0.45)
        h.glint("dining-glint-1", "house", "N", 11.15, 4.35, tall, 0.18, 0.6)


def stair(h, rich, fine, sign):
    h.mat("concrete")
    n = 18 if fine else 9 if rich else 0
    flight = [(9.3, 0.87)] + ([q for i in range(n) for q in ((9.3 + 4.59 * i / n, 0.87 + 3.33 * (i + 1) / n), (9.3 + 4.59 * (i + 1) / n, 0.87 + 3.33 * (i + 1) / n))] if n else [(13.89, 4.2)])
    h.prism("balcony-stair", "house", W_, "side", flight + [(15.54, 4.2), (15.54, 4.0), (13.89, 4.0), (9.6, 0.89), (9.6, 0), (9.3, 0)], (11.25, 12.25))
    h.box("balcony-stair-pier", "house", W_, (15.24, 15.44), (0, 4.0), (11.3, 12.2))
    h.prism("entrance-steps", "site", W_, "side", [(-2.7, 0), (0, 0), (0, 0.9), (-1.5, 0.9)] + ([(-1.5, 0.72), (-1.8, 0.72), (-1.8, 0.54), (-2.1, 0.54), (-2.1, 0.36), (-2.4, 0.36), (-2.4, 0.18), (-2.7, 0.18)] if rich else []), (-1, 1))
    if sign:
        return
    h.mat("skin")
    h.box("entrance-canopy", "house", W_, (-1.6, 0), (3.4, 3.62), (-1.2, 1.2))
    h.mat("appliance")
    h.box("heat-pump", "site", K_, (-1.0, -0.45), (0, 0.85), (1.75, 2.95))
    h.mat("safety-glass")
    h.prism("stair-guard", "house", L_, "side", [(9.3, 0.79), (13.89, 3.92), (15.55, 3.92), (15.55, 5.21), (13.89, 5.21), (9.3, 2.07)], (12.25, 12.262), role="glazing", flags=("sheet",))


def rail(h, rich, fine, far, sign):
    """🧵️ One line of 89 mm: up at the gate, round the balcony, down on the other side, six bends of 0.80 m."""
    if not sign:
        h.mat("safety-glass")
        outer = [(p[0], p[2]) for p in route([(15.14, 0, 11.12), (20.37, 0, 11.12), (20.37, 0, 5.88), (11.43, 0, 5.88), (11.43, 0, 11.12), (13.84, 0, 11.12)], 0.82, 5)]
        inner = [(p[0], p[2]) for p in route([(15.14, 0, 11.08), (20.33, 0, 11.08), (20.33, 0, 5.92), (11.47, 0, 5.92), (11.47, 0, 11.08), (13.84, 0, 11.08)], 0.78, 5)]
        h.prism("balcony-guard", "house", L_, "top", outer + inner[::-1], (4.48, 5.32), role="glazing")
    h.mat("magenta-steel")
    n = 8 if fine else 6 if rich else 5 if far else 4
    line = route([(15.09, 4.5, 11.1), (15.09, 5.36, 11.1), (20.35, 5.36, 11.1), (20.35, 5.36, 5.9), (11.45, 5.36, 5.9), (11.45, 5.36, 11.1), (13.89, 5.36, 11.1), (13.89, 4.5, 11.1)], 0.8, n)
    last, m = len(line) - 1, n + 1
    h.tube("balcony-rail", "house", K_, line, 0.0445, {"elevation": [(2 * m + 1, 4 * m)] + ([(0, m, -11.0), (last - m, last, -11.0)] if sign else []), "front": [(m + 1, 3 * m)], "plan": [(0, last)]})


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    walls(h, rich, fine, sign)
    openings(h, rich, fine, far, sign)
    rooms(h, rich)
    stair(h, rich, fine, sign)
    rail(h, rich, fine, far, sign)
    h.trim("p", "glass-*", "mullion*", "rail-glass-loggia", "door-north")
    h.trim("f", "glass-gallery*", "glass-master-fixed*", "glass-master-sliding*", "glass-living*", "glass-loggia-seat*", "glass-loggia-stand*", "glass-loggia-lounger*", "glass-dining*", "glass-morning*", "glass-kitchen-east*", "stair-guard")
    h.trim("e", "glass-master-south*", "glass-bar-court*", "glass-hall-slider", "rail-glass-loggia", "glass-loggia-slider", "glass-loggia-fixed", "stair-guard")


draw, model = sheet(build, SLUG)
