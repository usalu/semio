"""📦️ Stacked box house in manga ink: three smooth boxes of ochre yellow concrete tumbled over a valley edge, white in the light and 50 % tone in the shade, black soffits between them, each window a framed black cut where its room wants it, the terrace pool as black water, the one pipe as a black line that drops from the top box and runs round the terrace."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "stacked-box-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"

NOTES = text("Drawn and modelled by hand for the manga style on the rig of the stacked box house: every wall, pane, shadow plane, glint, ripple and pen stroke is typed in rest-pose metres for this house, the two upper boxes in their own frames turned by 15 and 30 degrees; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hauses aus gestapelten Kästen gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Welle und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt, die zwei oberen Kästen in ihren um 15 und 30 Grad gedrehten Systemen; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Slope, levels, the turns of 15 and 30 degrees, openings, the cantilevers of 3, 5 and 4 m, pool and the pipe of 168 mm as measured on the realistic house of the same scale.", "Hang, Höhen, die Drehungen um 15 und 30 Grad, Öffnungen, die Auskragungen von 3, 5 und 4 m, Becken und das Rohr von 168 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("Three smooth boxes without pattern: the ochre yellow skin is white paper in the light and the 50 % tone on the sides turned away, so each turn of the stack shows as one hard edge; black soffits and cast shadows lift box from box; the two valley fronts of the living floor are black bands with white glints, every other window a black cut in a white frame at the place of its room; the pipe hangs from the top box and runs as one black line with two equal bends round the terrace to the wall.", "Drei glatte Kästen ohne Muster: die ockergelbe Schale ist im Licht weißes Papier und auf den abgewandten Seiten der 50-%-Raster, sodass jede Drehung des Stapels eine harte Kante zeigt; schwarze Untersichten und Schlagschatten heben Kasten von Kasten; die zwei Talfronten des Wohngeschosses sind schwarze Bänder mit weißen Glanzlichtern, jedes andere Fenster ein schwarzer Schnitt in weißem Rahmen am Ort seines Raumes; das Rohr hängt am obersten Kasten und läuft als eine schwarze Linie mit zwei gleichen Bögen um die Terrasse bis zur Wand."), PROPORTION, ("Every pane and frame stands in a cut through the wall, 90 mm behind the smooth skin. The veranda is one plate with a few board strokes.", "Jede Scheibe und jeder Rahmen steht in einem Schnitt durch die Wand, 90 mm hinter der glatten Schale. Die Veranda ist eine Platte mit wenigen Dielenstrichen."), ("Interior, linings, sills, joists, bolts, stair brackets.", "Innenausbau, Laibungen, Fensterbänke, Lagerhölzer, Schrauben, Konsolen.")),
    "100": (("The same stack bolder: every window kept, one glint per valley front, one ripple, the pipe as one black line.", "Derselbe Stapel kräftiger: jedes Fenster bleibt, ein Glanz je Talfront, eine Welle, das Rohr als eine schwarze Linie."), PROPORTION, ("Frames merge into the cut; the garden stair is a ramp with its handrail.", "Rahmen gehen im Schnitt auf; die Gartentreppe ist eine Rampe mit Handlauf."), ("Interior, tufts, second glints, half of the board strokes.", "Innenausbau, Büschel, zweite Glanzlichter, die Hälfte der Dielenstriche.")),
    "200": (("Three turned masses in white, 50 % tone and black, the chosen windows as black cuts, the terrace glass under one black line of pipe, the pool a black field.", "Drei gedrehte Massen in Weiß, 50-%-Raster und Schwarz, die gewählten Fenster als schwarze Schnitte, das Terrassenglas unter einer schwarzen Rohrlinie, das Becken ein schwarzes Feld."), PROPORTION, ("One pane per opening.", "Eine Scheibe je Öffnung."), ("Frames, glints, ripples, board strokes, step of the veranda.", "Rahmen, Glanzlichter, Wellen, Dielenstriche, Stufe der Veranda.")),
    "500": (("The sign of the house: three boxes turned on each other over a black hill, two windows per long side, black soffits, the pipe as one black stroke.", "Das Zeichen des Hauses: drei gegeneinander gedrehte Kästen über einem schwarzen Hang, zwei Fenster je Längsseite, schwarze Untersichten, das Rohr als ein schwarzer Strich."), PROPORTION, ("The parapets close to flat lids; two windows stand for each long side.", "Die Attiken schließen sich zu flachen Deckeln; zwei Fenster stehen für jede Längsseite."), ("Parapets, railing glass, veranda step, garden stair rail, cellar windows, door.", "Attiken, Geländerglas, Stufe der Veranda, Geländer der Gartentreppe, Kellerfenster, Tür.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: three boxes of walls with real openings, the shaded sides of the two turned ones 50 % tone plates, behind every opening a dark room, black soffits, panes in white frames, parapets as rings, the pipe one loft along one line.", "Die Zeichnung 1:50 als Körper: drei Kästen aus Wänden mit echten Öffnungen, die Schattenseiten der zwei gedrehten als 50-%-Platten, hinter jeder Öffnung ein dunkler Raum, schwarze Untersichten, Scheiben in weißen Rahmen, Attiken als Ringe, das Rohr ein Loft entlang einer Linie."), PROPORTION, ("Shading is geometry: plates on the sides turned from the light.", "Schattierung ist Geometrie: Platten auf den vom Licht abgewandten Seiten."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same boxes and windows without frames, fewer strokes.", "Die Zeichnung 1:100 als Körper: dieselben Kästen und Fenster ohne Rahmen, weniger Striche."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: the boxes with their windows, one glass band under the pipe.", "Die Zeichnung 1:200 als Körper: die Kästen mit ihren Fenstern, ein Glasband unter dem Rohr."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: three turned solids on a black hill, black soffits, black pipe.", "Das Zeichen 1:500 als Körper: drei gedrehte Körper auf schwarzem Hang, schwarze Untersichten, schwarzes Rohr."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def middle(s, t):
    """📐️ A point of the middle box, turned by 15 degrees: `s` along its valley side, `t` into the hill."""
    return round(-4.085 + 0.9659 * s - 0.2588 * t, 3), round(-2.797 + 0.2588 * s + 0.9659 * t, 3)


def top(s, t):
    """📐️ A point of the top box, turned by 30 degrees."""
    return round(-5.754 + 0.866 * s - 0.5 * t, 3), round(-5.268 + 0.5 * s + 0.866 * t, 3)


def quad(at, s, t):
    return [at(s[0], t[0]), at(s[1], t[0]), at(s[1], t[1]), at(s[0], t[1])]


def ground(h, rich, fine, far, sign):
    lawn = W_
    bank = [(-2, -5.35), (4, -5.35), (4, -0.15), (-2, -3.2)]
    h.mat("soil")
    h.prism("terrain-front", "site", K_, "front", [(-21, -5.35), (-2, -5.35), (-2, -3.15), (-16.333, -3.15), (-21, -4.05)], (-15, 17), role3="ground")
    h.prism("terrain-bank-west", "site", K_, "front", bank, (-15, -10.2), role3="ground")
    h.prism("terrain-bank-east", "site", K_, "front", bank, (7, 17), role3="ground")
    h.box("terrain-under-house", "site", K_, (-10.2, 7), (-5.35, -3.15), (-2, 4), role3="ground", views="")
    h.prism("terrain-back", "site", K_, "front", [(4, -5.35), (14, -5.35), (14, 1.35), (6.5, 0.24), (6.5, -0.1), (4, -0.1)], (-15, 17), role3="ground")
    h.mat("lawn")
    h.prism("terrain-front-lawn", "site", lawn, "front", [(-21, -4.05), (-16.333, -3.15), (-16.333, -3.05), (-21, -3.9)], (-15, 17), role3="ground", bias=0.1)
    h.prism("terrain-bank-west-lawn", "site", lawn, "front", [(-2, -3.2), (4, -0.15), (4, 0), (-2, -3.05)], (-15, -10.2), role3="ground", bias=0.1)
    h.prism("terrain-bank-east-lawn", "site", lawn, "front", [(-2, -3.2), (4, -0.15), (4, 0), (-2, -3.05)], (7, 17), role3="ground", bias=0.1)
    h.prism("terrain-back-lawn", "site", lawn, "front", [(6.5, 0.24), (14, 1.35), (14, 1.5), (6.5, 0.39)], (-15, 17), role3="ground", bias=0.1)
    h.prism("terrace-lawn", "site", lawn, "top", [(-15, -16.333), (17, -16.333), (17, -2), (10.15, -2), (10.15, -4.4), (7.6, -4.4), (7.6, -13.7), (-7.6, -13.7), (-7.6, -2), (-15, -2)], (-3.15, -3.05), role3="ground")
    h.mat("paving")
    h.prism("terrace-paving", "site", L_, "top", [(-7.6, -13.7), (7.6, -13.7), (7.6, -4.4), (10.15, -4.4), (10.15, -2), (-7.6, -2)], (-3.15, -3.05), [hole((-6.75, 3.75), (-12.75, -8.25))], role3="ground")
    h.box("forecourt", "site", W_, (-15, 17), (-0.1, 0), (4, 6.5), role3="ground", bias=1.5, views="efp" if not sign else "ep")
    if fine:
        for i, (x, z, level) in enumerate([(-12.5, -12.0, -3.05), (13.2, -8.0, -3.05), (-13.4, 9.0, 0.76), (15.1, -18.5, -3.44), (-11.6, 11.5, 1.13), (12.4, 10.2, 0.94), (-2.5, 9.5, 0.83), (3.8, 12.2, 1.24)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, level, z), (x - 0.07, level + 0.2, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, level, z), (x + 0.16, level + 0.16, z - 0.05), 0.035)
    h.mat("lawn")
    h.face("cast-shadow", "site", K_, "T", -3.05, [(-7, -2), (7, -2), (8.6, -3.4), (8.6, -5.4), (7.0, -7.0), (-5.0, -7.0), (-7, -5)], role3="ground", t=0.02 if not sign else 0.03)

    h.mat("concrete")
    h.box("retaining-wall", "site", W_, (-10.2, -7), (-3.15, 0), (-2, 4))
    h.box("forecourt-kerb", "site", W_, (-15, 17), (-0.1, 0.39), (6.5, 6.6))
    if fine:
        h.prism("garden-stair", "site", W_, "front", [(-2, -3.05)] + [q for k in range(9) for q in ((-2 + k * 6 / 9, -3.05 + 3.05 * (k + 1) / 9), (-2 + (k + 1) * 6 / 9, -3.05 + 3.05 * (k + 1) / 9))] + [(4, -0.3), (-2, -3.35)], (8.65, 10.15), bias=0.2)
    else:
        h.prism("garden-stair", "site", W_, "front", [(-2, -3.05), (4, 0), (4, 0.15), (-2, -2.9)], (8.65, 10.15), bias=0.2)
    h.prism("pool-shell", "site", W_, "top", hole((-6.75, 3.75), (-12.75, -8.25)), (-4.6, -3.05), [hole((-6.5, 3.5), (-12.5, -8.5))])
    h.box("pool-floor", "site", W_, (-6.75, 3.75), (-4.85, -4.6), (-12.75, -8.25), views="")
    if rich:
        h.mat("steel")
        h.pipe("garden-stair-guard", "site", K_, [(10.08, -1.995, -1.95), (10.08, 0.745, 3.65)], 0.025, role="detail")
        for i, (z, y) in enumerate(((-1.95, (-2.95, -1.995)), (0.84, (-1.55, -0.63)), (3.63, (-0.15, 0.735)))):
            h.box(f"garden-stair-post-{i + 1}", "site", K_, (10.06, 10.1), y, (z - 0.02, z + 0.02), role="detail")
        h.mat("glass")
        h.box("kitchen-guard-south", "site", L_, (-10.1, -7), (0, 1.05), (-1.94, -1.86), role="glazing", flags=("sheet",))
        h.box("kitchen-guard-west", "site", L_, (-10.12, -10.08), (0, 1.05), (-1.9, 4), role="glazing", flags=("sheet",), views="ep")
        h.mat("steel-grey")
        h.box("heat-pump", "site", K_, (11.0, 12.2), (0.0, 1.1), (5.9, 6.4))
    h.mat("water")
    h.box("pool-water", "pool-water", K_, (-6.5, 3.5), (-4.6, -3.1), (-12.5, -8.5), role="glazing")
    zig = lambda x, z, n, w: [(x + 0.6 * i, z + (0.2 if i % 2 else 0)) for i in range(n)] + [(x + 0.6 * i, z - w + (0.2 if i % 2 else 0)) for i in reversed(range(n))]
    for i, (x, z, n, w) in enumerate([(-5.4, -10.9, 7, 0.09), (-1.2, -9.6, 5, 0.08), (-3.8, -11.8, 4, 0.08)][: 3 if fine else 1 if rich else 0]):
        h.face(f"ripple-{i + 1}", "pool-water", W_, "T", -3.1, zig(x, z, n, w if fine else 0.14))
    h.mat("larch")
    h.prism("veranda-deck", "site", W_, "top", [(-7, -2), (-7, -8), (7, -4.25), (7, -2)], (-3.05, -2.75))
    h.face("veranda-shadow", "site", K_, "T", -2.75, [(-7, -2), (7, -2), (7, -4.25), (4.8, -4.84), (-7, -4.84)])
    if rich:
        h.prism("veranda-step", "site", W_, "top", [(-6.439, -8.16), (6.595, -4.669), (6.517, -4.379), (-6.517, -7.871)], (-3.05, -2.9))
        strokes = [((-6.6, -5.4), (-1.2, -5.38), 0.045), ((-6.7, -6.3), (-3.4, -6.28), 0.04), ((-2.4, -5.9), (0.4, -5.88), 0.04)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[:2]):
            h.face(f"veranda-board-{i + 1}", "site", K_, "T", -2.75, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)


def base(h, rich, fine, far, sign):
    """🧱️ Cellar in the slope and the living box over the veranda, both square to the valley."""
    h.mat("skin")
    g, frame = 0.06 if fine else 0.0, "aluminium"
    cellar = [hole((-6.1, -1.9), (-2.75, -0.45))] + ([hole((-0.7, 0.0), (-1.55, -0.45)), hole((1.65, 2.65), (-2.75, -0.45)), hole((4.5, 6.1), (-1.85, -0.45))] if not sign else [])
    h.clad("cellar-wall-south", "house", "S", hole((-7, 7), (-3.15, -0.25)), -2.0, cellar, [], W_, W_)
    h.box("cellar-wall-west", "house", D_, (-7, -6.6), (-3.15, -0.25), (-1.6, 4), views="")
    h.box("cellar-wall-east", "house", D_, (6.6, 7), (-3.15, -0.25), (-1.6, 4), views="")
    south = [hole((-6.5, -1.35), (0.15, 2.65)), hole((-0.95, 6.5), (0.15, 2.65))]
    north = [hole((-5.7, -3.3), (1.2, 2.35)), hole((3.4, 4.5), (0.15, 2.35))] + ([hole((5.8, 6.4), (1.35, 2.35))] if rich else [])
    small = [] if sign else [hole((-4.0, -3.4), (0.95, 1.55))]
    h.clad("ground-wall-south", "house", "S", hole((-7, 7), (-0.22, 3.25)), -5.0, south, [], W_, W_)
    h.clad("ground-wall-north", "house", "N", hole((-7, 7), (-0.22, 3.25)), 4.0, north if not sign else north[:1], [], W_, W_, D_)
    h.clad("ground-wall-east", "house", "E", hole((-4.6, 3.6), (-0.22, 3.25)) if not h.a else hole((-5, 4), (-0.22, 3.25)), 7.0, small, [], D_, D_, D_)
    h.clad("ground-wall-west", "house", "W", hole((-4.6, 3.6), (-0.22, 3.25)), -7.0, small + ([hole((0.7, 1.6), (0.15, 2.35))] if rich else []), [], W_, W_)
    h.box("ground-floor", "house", W_, (-6.6, 6.6), (-0.22, 0.15), (-4.6, 3.6), views="")
    h.mat("partition")
    h.box("cellar-room", "house", K_, (-6.6, 6.6), (-3.15, -0.25), (-0.6, 4), views="")
    if rich:
        h.box("cellar-floor", "house", W_, (-6.6, 6.6), (-3.15, -2.75), (-1.6, -0.6), views="")
    h.prism("ground-room", "house", K_, "top", [(-6.6, -3.25), (6.6, -3.25), (6.6, 2.6), (-6.6, 2.6), (-6.6, 2.0), (-5.5, 2.0), (-5.5, 0.3), (-6.6, 0.3)], (0.15, 2.85), views="")
    h.mat("skin")
    h.box("ground-soffit", "house", K_, (-6.97, 6.97), (-0.25, -0.22), (-4.97, 4), views="")
    h.mat("pavers")
    h.box("ground-terrace", "house", W_, (-6.6, 6.6), (2.85, 3.25), (-4.6, 3.6), views="p")
    h.mat("aluminium")
    h.prism("ground-parapet", "house", W_, "top", [(-2.05, 4), (-7, 4), (-7, -5), (7, -5), (7, 0.17), (6.6, 0.07), (6.6, -4.6), (-6.6, -4.6), (-6.6, 3.6), (-2.2, 3.6)], (3.25, 3.4))
    if not sign:
        h.mat("pavers")
        h.face("terrace-shadow", "house", K_, "T", 3.25, [(-6.6, 3.6), (-4.6, 1.6), (-2.6, -1.6), (-1.2, -2.6), (1.0, -1.9), (6.6, -0.35), (6.6, -1.7), (1.6, -3.0), (-3.6, -4.4), (-4.9, -4.0), (-6.6, 1.0)])
        h.mat("skin")
        h.face("veranda-shadow-on-cellar", "house", K_, "S", -2.0, shade((-7, 7), (-0.85, -0.25), cellar))

    h.mat("triple-glazing")
    if sign:
        h.pane("cellar-glass-1", "house", "S", (-6.1, -1.9), (-2.75, -0.45), (-1.91, -1.83))
    else:
        h.pane("cellar-glass-1", "house", "S", (-6.1, -4.7), (-2.75, -0.45), (-1.88, -1.8), g, frame)
        h.pane("cellar-slider", "slider", "S", (-4.7, -3.3), (-2.75, -0.45), (-1.8, -1.72), g, frame)
        h.pane("cellar-glass-2", "house", "S", (-3.3, -1.9), (-2.75, -0.45), (-1.88, -1.8), g, frame)
        h.pane("cellar-glass-wc", "house", "S", (-0.7, 0.0), (-1.55, -0.45), (-1.88, -1.8), g, frame)
        h.pane("cellar-glass-laundry", "house", "S", (4.5, 6.1), (-1.85, -0.45), (-1.88, -1.8), g, frame)
        h.pane("ground-glass-west", "house", "W", (-4.0, -3.4), (0.95, 1.55), (-6.88, -6.82), g, frame)
        h.pane("ground-glass-east", "house", "E", (-4.0, -3.4), (0.95, 1.55), (6.84, 6.9), g or 0.08, frame)
        h.mat("joinery")
        h.box("cellar-door", "house", W_, (1.65, 2.65), (-2.75, -0.45), (-1.83, -1.77), role="detail")
        h.box("entrance-door", "house", W_, (3.4, 4.5), (0.15, 2.35), (3.8, 3.86), role="detail")
        h.mat("triple-glazing")
    if rich:
        h.pane("ground-glass-kitchen-door", "house", "W", (0.7, 1.6), (0.15, 2.35), (-6.88, -6.82), g, frame)
        h.pane("ground-glass-wc", "house", "N", (5.8, 6.4), (1.35, 2.35), (3.84, 3.9), g or 0.08, frame)
    h.pane("ground-glass-kitchen", "house", "N", (-5.7, -3.3), (1.2, 2.35), (3.84, 3.9), 0 if sign else g or 0.08, frame)
    for i, x in enumerate([(-6.5, -1.35), (-0.95, 6.5)] if not fine else [(-6.5, -3.95), (-3.95, -1.35), (-0.95, 2.77), (2.77, 6.5)]):
        h.pane(f"ground-front-glass-{i + 1}", "house", "S", x, (0.15, 2.65), (-4.88, -4.8), g, frame)
    if rich:
        proud = 0.01 if g else 0.0
        tall = (0.15 + g, 2.65 - g)
        h.glint("ground-front-glint-1", "house", "S", -4.88 - proud, -5.9, tall, 0.26, 0.8)
        h.glint("ground-front-glint-2", "house", "S", -4.88 - proud, 0.2, tall, 0.26, 0.8)
        h.glint("cellar-glint-1", "house", "S", -1.88 - proud, -5.8, (-2.75 + g, -0.85), 0.2, 0.55)
    if fine:
        h.glint("ground-front-glint-3", "house", "S", -4.89, 0.65, tall, 0.08, 0.8)
        h.glint("ground-front-glint-4", "house", "S", -4.89, 3.6, tall, 0.22, 0.8)
        h.glint("ground-front-glint-5", "house", "S", -4.89, -3.3, tall, 0.2, 0.8)


DEEP = {"middle": (17.1, 6.04), "top": (16.6, 6.01)}
MIDDLE_S = [("child-1-desk", 1.05, 1.65, (4.15, 4.75)), ("hall-door", 7.1, 8.1, (3.25, 5.55)), ("shower", 9.25, 9.85, (4.45, 5.35)), ("child-2-pillow", 13.8, 14.4, (4.35, 4.75)), ("loggia-south", 15.85, 16.45, (4.05, 4.65))]
MIDDLE_N = [("child-1-bed", 1.1, 1.7, (4.35, 4.75)), ("bath", 9.2, 9.8, (4.45, 5.35)), ("child-2", 13.9, 14.5, (4.15, 4.75)), ("loggia-north", 15.85, 16.45, (4.05, 4.65))]
MIDDLE_W = [("west-glass", 0.83, 3.63, (3.25, 5.75))]
TOP_S = [("master-armchair", 1.64, 2.24, (7.15, 7.75)), ("bath", 5.1, 5.7, (7.55, 8.15)), ("hall", 10.6, 12.0, (7.25, 8.65))]
TOP_N = [("master-north", 5.4, 6.4, (7.25, 8.45)), ("guest", 14.4, 15.0, (7.45, 7.85))]
TOP_W = TOP_E = [("glass", 0.8, 5.2, (6.35, 8.85))]


def cuts(row):
    return [hole((a, b), y) for _, a, b, y in row]


def core(at, s, t):
    """🕳️ The dark heart of a turned box in plan: the rooms stay empty in front of it, its two ends reach from wall to wall behind the glazed ends."""
    a, b = s
    return [at(*p) for p in ((a, 0.4), (a + 0.1, 0.4), (a + 0.1, 1.2), (b - 0.1, 1.2), (b - 0.1, 0.4), (b, 0.4), (b, t), (b - 0.1, t), (b - 0.1, t - 0.8), (a + 0.1, t - 0.8), (a + 0.1, t), (a, t))]


def window(h, id, at, side, a, b, y, rank, frame):
    """🪟️ A pane in the opening of a turned wall, 90 mm behind its face, in its white frame: `side` S, N, E or W of the box, `a`..`b` along it; drawn as the eye sees it with the nearness `rank` = (elevation, front)."""
    depth, g = DEEP[at.__name__], frame
    h.mat("triple-glazing")
    with h.turned(*at(0, 0), 15 if at is middle else 30):
        h.pane(id, "house", side, (a, b), y, {"S": (0.1, 0.16), "W": (0.1, 0.16), "N": (depth[1] - 0.16, depth[1] - 0.1), "E": (depth[0] - 0.16, depth[0] - 0.1)}[side], g, "aluminium")
    for name, ink, p in ((id + "-frame", W_, 0.0), (id, K_, g)) if g else ((id, K_, 0.0),):
        near = 0.02 if ink == K_ else 0.01
        for view, k, show in (("elevation", 0, side in "SW"), ("front", 1, side in "SE")):
            if show and rank[k] is not None:
                wall = [at(*c) for c in {"S": ((a + p, 0), (b - p, 0)), "W": ((0, a + p), (0, b - p)), "E": ((depth[0], a + p), (depth[0], b - p))}[side]]
                u = sorted(c[k] for c in wall)
                h.flat(view, name, "house", ink, rank[k] + near, [hole(u, (y[0] + p, y[1] - p))], role="glazing" if ink == K_ else "detail")


def boxes(h, rich, fine, far, sign):
    """📦️ The child box turned by 15 degrees and the master box turned by 30, each with its lit and its shaded sides."""
    thin = h.proud
    g = 0.06 if fine else 0.0
    dark = g or (0.08 if not sign else 0.0)
    h.mat("skin")
    over = [(7, 0.173), middle(17.1, 0), middle(17.1, 6.04), (7, 6.426), (-2.055, 4.0), (7, 4.0)]
    h.prism("middle-soffit", "house", W_, "top", over, (2.88, 3.25), views="")
    h.prism("middle-soffit-shadow", "house", K_, "top", over, (2.85, 2.88), views="")
    ms, mn = (MIDDLE_S, MIDDLE_N) if not sign else ([MIDDLE_S[1], MIDDLE_S[4]], [MIDDLE_N[0], MIDDLE_N[2]])
    ts, tn = (TOP_S if not sign else TOP_S[::2]), TOP_N
    lid = 6.45 if not sign else 6.35
    with h.turned(*middle(0, 0), 15):
        h.clad("middle-wall-south", "house", "S", hole((0.002, 17.1), (3.15, 5.95)), 0.0, cuts(ms), [], W_, W_)
        h.clad("middle-wall-north", "house", "N", hole((0.002, 17.1), (3.15, 5.95)), 6.04, cuts(mn), [], W_, W_ if not sign else D_)
        h.clad("middle-wall-west", "house", "W", hole((0.002, 6.038), (3.15, 5.95)), 0.0, cuts(MIDDLE_W), [], W_, W_)
        if not sign:
            h.prism("middle-shade-north", "house", D_, "side", hole((0, 17.1), (2.88, lid)), (6.04, 6.04 + thin), cuts(mn), role="texture")
    h.prism("middle-roof", "house", W_, "top", quad(middle, (0, 17.1), (0, 6.04)), (5.95, 6.35), views="p")
    if not rich:
        with h.turned(*middle(0, 0), 15):
            h.prism("middle-shade-east", "house", D_, "front", hole((0, 6.04), (2.88, lid)), (17.1, 17.1 + thin), [hole((0.4, 5.64), (3.25, 5.95))], role="texture")
    for name, t, y in (("cheek-1", (0, 0.4), (3.25, 5.95)), ("cheek-2", (5.64, 6.04), (3.25, 5.95)), ("sill", (0, 6.04), (2.88, 3.25)), ("beam", (0, 6.04), (5.95, lid))) if rich else ():
        h.prism(f"middle-shade-east-{name}", "house", D_, "top", quad(middle, (17.1, 17.1 + thin), t), y, views="", role="texture")
    h.mat("partition")
    h.prism("middle-room", "house", K_, "top", core(middle, (0.9, 14.75), 5.64), (3.25, 5.95), views="")
    west, south, east, north = middle(0, 6.04), middle(0, 0), middle(17.1, 0), middle(17.1, 6.04)
    if not sign:
        h.mat("aluminium")
        h.prism("middle-parapet-east", "house", W_, "top", [middle(5.04, 0), east, north, middle(12.8, 6.04), middle(12.8, 5.64), middle(16.7, 5.64), middle(16.7, 0.4), middle(5.5, 0.4)], (6.35, 6.5), views="p")
        h.prism("middle-parapet-west", "house", W_, "top", [middle(0, 4.87), west, middle(4.36, 6.04), middle(4.1, 5.64), middle(0.4, 5.64), middle(0.4, 5.1)], (6.35, 6.5), views="p")
        h.mat("pavers")
        h.prism("middle-terrace-shadow", "house", K_, "top", [middle(6.0, 0.6), middle(7.4, 0.4), middle(13.2, 3.7), middle(14.8, 5.64), middle(12.6, 5.64)], (6.35, 6.35 + thin), views="p", role="texture")
    h.mat("skin")
    h.flat("elevation", "middle-west-end", "house", W_, 2.80, [hole((west[0], south[0]), (2.85, lid))], role="body")
    h.flat("elevation", "middle-south-side", "house", W_, 2.81, [hole((south[0], east[0]), (2.85, lid))], role="body")
    h.flat("front", "middle-south-side", "house", W_, 12.40, [hole((south[1], east[1]), (2.85, lid))], role="body")
    a, b = middle(17.1, 0.4)[1], middle(17.1, 5.64)[1]
    h.flat("front", "middle-east-end", "house", D_, 12.41, [hole((east[1], north[1]), (2.85, lid)), hole((a, b), (3.25, 5.95))], role="body")

    h.prism("top-soffit-west", "house", W_, "top", [top(0, 0), (0.786, -1.492), (-4.085, -2.797), (-5.346, 1.908), top(0, 6.01)], (5.98, 6.35), views="")
    h.prism("top-soffit-west-shadow", "house", K_, "top", [top(0.03, 0.03), (0.786, -1.46), (-4.085, -2.797), (-5.346, 1.908), top(0.03, 5.98)], (5.95, 5.98), views="")
    h.prism("top-soffit-east", "house", W_, "top", [(6.708, 6.348), top(16.6, 6.01), (-1.434, 4.166)], (5.98, 6.35), views="")
    h.prism("top-soffit-east-shadow", "house", K_, "top", [(6.708, 6.348), top(16.57, 5.98), (-1.434, 4.15)], (5.95, 5.98), views="")
    roof = 9.45 if not sign else 9.75
    h.prism("top-box", "house", W_, "top", quad(top, (0, 16.6), (0, 6.01)), (9.05, roof), views="p", d3=False)
    h.prism("top-roof", "house", W_, "top", quad(top, (0.3, 16.3), (0.3, 5.71)), (9.05, roof), views="")
    high = 9.7 if not sign else 9.75
    with h.turned(*top(0, 0), 30):
        h.clad("top-wall-south", "house", "S", hole((0.002, 16.598), (6.25, roof)), 0.0, cuts(ts), [], W_, W_)
        h.clad("top-wall-north", "house", "N", hole((0.002, 16.598), (6.25, roof)), 6.01, cuts(tn), [], W_, W_ if not sign else D_)
        h.clad("top-wall-west", "house", "W", hole((0.002, 6.008), (6.25, roof)), 0.0, cuts(TOP_W), [], W_, W_)
        h.clad("top-wall-east", "house", "E", hole((0.002, 6.008), (6.25, roof)), 16.6, cuts(TOP_E), [], W_, W_ if not sign else D_)
        if not sign:
            h.prism("top-shade-north", "house", D_, "side", hole((0, 16.6), (5.98, high)), (6.01, 6.01 + thin), cuts(tn), role="texture")
            h.prism("top-shade-east", "house", D_, "front", hole((0, 6.01), (5.98, high)), (16.6, 16.6 + thin), cuts(TOP_E), role="texture")
    h.mat("partition")
    h.prism("top-room", "house", K_, "top", core(top, (1.2, 15.5), 5.61), (6.35, 9.05), views="")
    if not sign:
        h.mat("aluminium")
        h.prism("top-parapet", "house", W_, "top", quad(top, (0, 16.6), (0, 6.01)), (9.45, 9.75), [quad(top, (0.4, 16.2), (0.4, 5.61))], views="p")
        h.mat("roof-gravel")
        h.prism("top-roof-shadow", "house", K_, "top", [top(0.4, 5.61), top(16.2, 5.61), top(15.7, 5.2), top(0.8, 5.2), top(0.8, 0.7), top(0.4, 0.4)], (9.45, 9.45 + thin), views="p", role="texture")
    h.mat("skin")
    west, south, east, north = top(0, 6.01), top(0, 0), top(16.6, 0), top(16.6, 6.01)
    h.flat("elevation", "top-west-end", "house", W_, 5.26, [hole((west[0], south[0]), (5.95, 9.75))], role="body")
    h.flat("elevation", "top-south-side", "house", W_, 5.27, [hole((south[0], east[0]), (5.95, 9.75))], role="body")
    h.flat("front", "top-south-side", "house", W_, 8.60, [hole((south[1], east[1]), (5.95, 9.75))], role="body")
    h.flat("front", "top-east-end", "house", D_, 8.61, [hole((east[1], north[1]), (5.95, 9.75))], role="body")
    if rich:
        h.flat("elevation", "top-shadow-on-middle", "house", K_, 2.9, [[(-4.085, 5.95), (1.0, 5.95), (0.3, 5.6), (-3.7, 5.6)]])

    S1, S2 = (3.0, 12.6), (5.4, 8.8)
    for name, a, b, y in ms:
        window(h, f"middle-{name}", middle, "S", a, b, y, (S1[0], S1[1] if rich else None), g)
    for name, a, b, y in mn:
        window(h, f"middle-{name}", middle, "N", a, b, y, (None, None), dark)
    window(h, "middle-west-glass", middle, "W", *MIDDLE_W[0][1:], (S1[0], None), g)
    for name, a, b, y in ts:
        window(h, f"top-{name}", top, "S", a, b, y, (S2[0], S2[1] if rich else None), g)
    for name, a, b, y in tn:
        window(h, f"top-{name}", top, "N", a, b, y, (None, None), dark)
    window(h, "top-west-glass", top, "W", *TOP_W[0][1:], (S2[0], None), g)
    window(h, "top-east-glass", top, "E", *TOP_E[0][1:], (None, S2[1]), g)
    h.mat("triple-glazing")
    for i, t in enumerate([(0.4, 5.64)] if not fine else [(0.4, 2.15), (2.15, 4.6), (4.6, 5.64)]):
        ring = quad(middle, (15.55, 15.6), t)
        h.prism(f"middle-loggia-glass-{i + 1}", "house", K_, "top", ring, (3.25, 5.95), role="glazing", views="")
        h.flat("front", f"middle-loggia-glass-{i + 1}", "house", K_, 12.0, [hole((middle(17.1, t[0])[1], middle(17.1, t[1])[1]), (3.25, 5.95))], role="glazing")
    if rich:
        h.flat("elevation", "top-hall-glint", "house", W_, 5.5, [[(3.6, 7.25 + g), (3.8, 7.25 + g), (4.2, 8.65 - g), (4.0, 8.65 - g)]])
        h.flat("elevation", "top-west-glint", "house", W_, 5.5, [[(-8.0, 6.35 + g), (-7.8, 6.35 + g), (-7.1, 8.85 - g), (-7.3, 8.85 - g)]])
        h.flat("front", "top-east-glint", "house", W_, 8.9, [[(4.2, 6.35 + g), (4.45, 6.35 + g), (5.15, 8.85 - g), (4.9, 8.85 - g)]])
        h.flat("front", "middle-loggia-glint", "house", W_, 12.05, [[(3.0, 4.3), (3.25, 4.3), (3.7, 5.95), (3.45, 5.95)]])
        for name, s in (("top-east-glint-body", 1.6), ("top-east-glint-body-2", 2.0))[: 2 if fine else 1]:
            h.prism(name, "house", W_, "top", quad(top, (16.5, 16.525), (s, s + 0.2)), (6.42, 8.78), views="", role="texture")


def pipe(h, rich, fine, far, sign):
    """🧵️ One line of 168 mm: down from the soffit of the top box, one bend, level along the valley, one bend, back to the wall of the middle box."""
    if not sign:
        h.mat("glass")
        band = [(-6.82, 3.8), (-6.82, -4.82)] + [(p[0], p[2]) for p in route([(5.0, 0, -4.82), (6.82, 0, -4.82), (6.82, 0, 0.1)], 1.22, 5)][1:]
        back = [(6.78, 0.1)] + [(p[0], p[2]) for p in route([(6.78, 0, 0.0), (6.78, 0, -4.78), (5.0, 0, -4.78)], 1.18, 5)][1:] + [(-6.78, -4.78), (-6.78, 3.8)]
        h.prism("terrace-glass", "house", L_, "top", band + back, (3.4, 4.32), role="glazing")
        h.prism("middle-loggia-railing", "house", L_, "top", quad(middle, (16.89, 16.92), (0.42, 5.62)), (3.25, 4.3), role="glazing", flags=("sheet",), views="")
        h.flat("front", "middle-loggia-railing", "house", L_, 12.1, [hole((middle(17.1, 0.4)[1], middle(17.1, 5.64)[1]), (3.25, 4.3))], role="glazing")
        h.prism("middle-terrace-glass", "house", L_, "top", [middle(5.6, 0.2), middle(16.9, 0.2), middle(16.9, 5.84), middle(13.0, 5.84), middle(13.0, 5.8), middle(16.86, 5.8), middle(16.86, 0.24), middle(5.6, 0.24)], (6.5, 7.35), role="glazing", views="p")
        h.flat("elevation", "middle-terrace-glass", "house", L_, 2.5, [hole((middle(5.6, 0)[0], middle(16.9, 0)[0]), (6.5, 7.35))], role="glazing")
        h.flat("front", "middle-terrace-glass", "house", L_, 12.3, [hole((middle(5.6, 0.2)[1], middle(16.9, 5.84)[1]), (6.5, 7.35))], role="glazing")
    h.mat("violet-steel")
    n = 8 if fine else 6 if rich else 5 if far else 4
    line = route([(-5.344, 5.95, -4.8), (-5.344, 4.4, -4.8), (6.8, 4.4, -4.8), (6.8, 4.4, 0.12)], 1.2, n)
    last = len(line) - 1
    h.tube("violet-pipe", "house", K_, line, 0.0842, {"elevation": [(0, last - 1)], "front": [(n + 2, last), (0, n + 1, 5.0)], "plan": [(0, last)]})
    if rich:
        h.box("violet-pipe-wall-plate", "house", K_, (6.62, 6.98), (4.22, 4.58), (0.06, 0.12), views="p")


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, far, sign)
    base(h, rich, fine, far, sign)
    boxes(h, rich, fine, far, sign)
    pipe(h, rich, fine, far, sign)
    h.trim("p", "ground-front*", "cellar-*", "ground-glass*", "entrance-door")
    h.trim("f", "ground-front*", "cellar-*", "ground-glass-west*", "ground-glass-kitchen*", "ground-glass-wc*", "entrance-door")
    h.trim("e", "ground-glass-*", "entrance-door")

    h.trim("p", "terrain-front")
    if mid:
        h.trim("p", "veranda-step", "violet-pipe-wall-plate", "kitchen-guard-south", "garden-stair-guard")
    if far:
        h.trim("p", "middle-parapet-west", "terrace-shadow")
    if sign:
        h.trim("p", "terrain-*", "terrace-lawn", "ground-parapet")
        h.flat("plan", "terrain-plot", "site", W_, -20, [hole((-15, 17), (-21, 14))], "body")


draw, model = sheet(build, SLUG)
