"""🏡️ Garden veranda house in manga ink: the L in reed green as 20 % tone with bold rhombi pressed into it, the bar floating 5 m over white lawn, windows as black cuts, the larch veranda with its seating step, the one pipe as a black line that rises beside the tip, bends over the corner and runs round the roof terrace."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the garden veranda house: every wall, pane, figure, shadow plane, glint and pen stroke is typed in rest-pose metres for this house; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Gartenhauses mit Veranda gezeichnet und modelliert: jede Wand, Scheibe, Figur, Schattenfläche, jeder Glanz und Federstrich ist für dieses Haus in Metern der Ruhepose getippt; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, cantilever of 5 m and the pipe of 168 mm as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, 5 m Auskragung und das Rohr von 168 mm wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The reed green skin is the 20 % tone, its pressed-in rhombi stand as few bold 50 % figures; every window is a black cut with a white frame at the place its room gives it, large glass carries white diagonal glints; black base, black soffit and hard cast shadows let the bar float 5 m over white lawn; the larch veranda is white with tapered board strokes, a seating step and steps at both ends; the pipe is one black line from its foot in the lawn over the corner and round the terrace.", "Die schilfgrüne Schale ist der 20-%-Raster, ihre eingedrückten Rauten stehen als wenige kräftige 50-%-Figuren; jedes Fenster ist ein schwarzer Schnitt mit weißem Rahmen an der Stelle, die ihm sein Raum gibt, großes Glas trägt weiße Glanzdiagonalen; schwarzer Sockel, schwarze Untersicht und harte Schlagschatten lassen den Riegel 5 m über weißem Rasen schweben; die Lärchenveranda ist weiß mit an- und abschwellenden Dielenstrichen, Sitzstufe und Stufen an beiden Enden; das Rohr ist eine einzige schwarze Linie vom Fuß im Rasen über die Ecke und rund um die Terrasse."), PROPORTION, ("Each wall is one closed solid with its openings and one skin with the figures pressed through; the rhombi are larger and fewer than in the realistic ornament; boards and joists are one plate.", "Jede Wand ist ein geschlossener Körper mit ihren Öffnungen und einer Schale, durch die die Figuren gedrückt sind; die Rauten sind größer und weniger als im realistischen Ornament; Dielen und Lagerhölzer sind eine Platte."), ("Interior, furniture, sills, fixings, the pipe footing.", "Innenausbau, Möbel, Fensterbänke, Befestigungen, das Rohrfundament.")),
    "100": (("The same house bolder: every wall and opening kept, rhombi half as many and larger, one glint per large pane, two board strokes per veranda arm, the roof stair with nine steps, the pipe as one black line.", "Dasselbe Haus kräftiger: jede Wand und Öffnung bleibt, halb so viele und größere Rauten, ein Glanz je großer Scheibe, zwei Dielenstriche je Verandaarm, die Dachtreppe mit neun Stufen, das Rohr als eine schwarze Linie."), PROPORTION, ("Frames merge into the opening; paving joints and door planks merge into their plates.", "Rahmen gehen in der Öffnung auf; Plattenfugen und Türbretter gehen in ihren Flächen auf."), ("Interior, handrail of the roof stair, small glints.", "Innenausbau, Handlauf der Dachtreppe, kleine Glanzlichter.")),
    "200": (("The massing: smooth walls in 20 % tone, the chosen windows as black cuts, one glint on the living-room glass, black base, one cast shadow, stairs as ramps, the veranda with its seating step, the pipe as one black line.", "Die Baumasse: glatte Wände im 20-%-Raster, die gewählten Fenster als schwarze Schnitte, ein Glanz auf dem Wohnraumglas, schwarzer Sockel, ein Schlagschatten, Treppen als Rampen, die Veranda mit ihrer Sitzstufe, das Rohr als eine schwarze Linie."), PROPORTION, ("The ornament closes to the smooth tone of the skin; panes fill their openings.", "Das Ornament schließt sich zum glatten Ton der Schale; Scheiben füllen ihre Öffnungen."), ("Rhombi, frames, board strokes, tufts, foot plate.", "Rauten, Rahmen, Dielenstriche, Büschel, Fußplatte.")),
    "500": (("The sign of the house: an L in 20 % tone with black glass on a black base, the floating bar with its black loggia mouth, the pipe as one black stroke of true width, one black cast shadow.", "Das Zeichen des Hauses: ein L im 20-%-Raster mit schwarzem Glas auf schwarzem Sockel, der schwebende Riegel mit schwarzem Loggiamaul, das Rohr als ein schwarzer Strich in wahrer Breite, ein schwarzer Schlagschatten."), PROPORTION, ("Every opening is one black pane; the lawn strip joins the black soil band in the elevations.", "Jede Öffnung ist eine schwarze Scheibe; der Rasenstreifen geht in den Ansichten im schwarzen Erdband auf."), ("Rhombi, frames, glints, steps, heat pump, railing glass.", "Rauten, Rahmen, Glanzlichter, Stufen, Wärmepumpe, Brüstungsglas.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: closed walls with real openings, the skin 30 mm in front with the rhombi cut through to the deeper ink, 50 % tone on the north and east faces, black panes with white glints and a dark room behind every opening, the pipe one loft with equal bends of 1.60 m.", "Die Zeichnung 1:50 als Körper: geschlossene Wände mit echten Öffnungen, die Schale 30 mm davor mit bis zur tieferen Tusche durchgeschnittenen Rauten, 50-%-Raster auf Nord- und Ostflächen, schwarze Scheiben mit weißen Glanzlichtern und hinter jeder Öffnung ein dunkler Raum, das Rohr ein Loft mit gleichen Bögen von 1,60 m."), PROPORTION, ("Shading is geometry: the faces turned from the light carry a darker skin.", "Schattierung ist Geometrie: die vom Licht abgewandten Flächen tragen eine dunklere Schale."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same walls, half as many rhombi, fewer glints and strokes.", "Die Zeichnung 1:100 als Körper: dieselben Wände, halb so viele Rauten, weniger Glanzlichter und Striche."), PROPORTION, ("Steps are one extruded sawtooth per flight.", "Stufen sind je Lauf ein extrudierter Sägezahn."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth walls with their windows, ramps, the veranda in two levels, the pipe one loft.", "Die Zeichnung 1:200 als Körper: glatte Wände mit ihren Fenstern, Rampen, die Veranda in zwei Ebenen, das Rohr ein Loft."), PROPORTION, ("One slab per wall.", "Eine Scheibe je Wand."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: wall slabs with black glass, black base and soffit, black pipe, white lawn on black soil.", "Das Zeichen 1:500 als Körper: Wandscheiben mit schwarzem Glas, schwarzer Sockel und Untersicht, schwarzes Rohr, weißer Rasen auf schwarzem Erdreich."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})


def saw(n, a0, a1, y0, y1):
    """🪜️ The sawtooth of `n` steps from (a0, y0) up to (a1, y1), rise first."""
    return [q for k in range(n) for q in ((a0 + k * (a1 - a0) / n, y0 + (k + 1) * (y1 - y0) / n), (a0 + (k + 1) * (a1 - a0) / n, y0 + (k + 1) * (y1 - y0) / n))]


def rhombus(w, t):
    """🔷️ One upright rhombus of the ornament, `w` wide and `t` tall."""
    return lambda u, v: [(u - w / 2, v), (u, v - t / 2), (u + w / 2, v), (u, v + t / 2)]


def span(a, b, step):
    return [a + step * k for k in range(int(round((b - a) / step)) + 1)]


def ground(h, rich, fine, sign):
    h.mat("soil")
    h.box("terrain-soil", "site", K_, (-17, 17), (-1.3, -0.15), (-16, 16), role3="ground", views="" if sign else "efp")
    if sign:
        h.box("terrain-soil-band", "site", K_, (-17, 17), (-1.3, 0), (-16, 16), views="ef", d3=False)
    h.mat("lawn")
    h.box("terrain-lawn", "site", W_, (-17, 17), (-0.15, 0), (-16, 16), role3="ground", views="p" if sign else "efp")
    if not sign:
        h.mat("paving")
        h.box("terrain-paving", "site", L_, (-5.6, -3.6), (-0.15, 0.01), (11.8, 16), role3="ground")
    if fine:
        for i, z in enumerate((12.8, 13.9, 15.0)):
            h.face(f"paving-joint-{i + 1}", "site", K_, "T", 0.01, K([(-5.54, z), (-4.6, z + 0.03), (-3.66, z)], 0.035).points, role3="ground")
    h.mat("lawn")
    tier = [(6.4, 1.0), (6.4, -2.1), (1.5, -2.1), (1.5, -11.5), (-2.4, -11.5)] if not sign else [(5.5, 1.0), (5.5, -1.6), (1.0, -1.6), (1.0, -11.4)]
    h.face("cast-shadow", "site", K_, "T", 0.0, [(9.5, 8.9), (10.9, 7.5), (10.9, 1.0)] + tier + [(-8.1, -11.4), (-9.5, -10.0), (-3.0, -10.0), (-3.0, 2.4), (9.5, 2.4)], role3="ground", t=0.012 if rich else 0.03)
    if fine:
        for i, (x, z, tall) in enumerate([(-15.2, -3.0, 0.2), (-13.2, 2.5, 0.16), (-12.1, -11.6, 0.22), (7.3, -5.2, 0.18), (11.8, -8.5, 0.22), (13.2, 3.4, 0.16), (15.0, -1.2, 0.2), (13.4, 12.2, 0.18)]):
            h.spike(f"tuft-{i + 1}-a", "site", K_, (x, 0, z), (x - 0.07, tall, z + 0.05), 0.035)
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, 0, z), (x + 0.16, tall * 0.8, z - 0.05), 0.035)


def walls(h, rich, fine, far, sign):
    """🧱️ Six facades of one skin: south and west lit, north and east in shadow."""
    h.mat("concrete")
    h.prism("plinth", "house", K_, "top", [(-9.47, -9.97), (-3.03, -9.97), (-3.03, 2.43), (4.5, 2.43), (4.5, 8.87), (-9.47, 8.87)], (-0.8, 0.52))
    h.mat("skin")
    h.prism("floor-slab", "house", L_, "top", [(-9.1, -9.6), (-3.4, -9.6), (-3.4, 2.8), (4.5, 2.8), (4.5, 8.5), (-9.1, 8.5)], (0.52, 1.0), views="")
    h.box("cantilever-floor-slab", "cantilever", L_, (4.5, 9.1), (0.52, 1.0), (2.8, 8.5), views="")
    h.box("soffit", "cantilever", K_, (4.5, 9.47), (0.49, 0.52), (2.43, 8.87), views="")

    south_wing = [(-9.5, 0.52), (-3.0, 0.52), (-3.0, 4.65), (-9.5, 4.65)]
    south_bar = [(-3.0, 0.52), (4.5, 0.52), (4.5, 4.3), (0.83, 4.3), (0.83, 4.65), (-3.0, 4.65)]
    south_tip = [(4.5, 0.49), (9.5, 0.49), (9.5, 4.3), (4.5, 4.3)]
    north_house = [(-9.5, 0.52), (4.5, 0.52), (4.5, 5.3), (2.34, 5.3), (2.34, 4.13), (1.34, 4.13), (1.34, 5.3), (0.77, 5.3), (0.77, 4.65), (-9.5, 4.65)]
    north_tip = [(4.5, 0.49), (9.5, 0.49), (9.5, 4.3), (9.21, 4.3), (9.21, 5.3), (4.5, 5.3)]
    west = [(-9.6, 0.52), (8.5, 0.52), (8.5, 4.65), (-9.6, 4.65)]
    east = [(-9.6, 0.52), (2.4, 0.52), (2.4, 4.65), (-9.6, 4.65)]
    glass_s = [hole((-2.0, 3.5), (1.0, 3.4))]
    glass_tip = [hole((5.95, 6.55), (2.2, 2.6)), hole((8.2, 8.8), (1.6, 2.2))]
    glass_wing = [hole((-6.55, -3.95), (1.0, 3.4))]
    glass_n = [hole((-8.2, -6.8), (1.8, 3.4)), hole((-5.3, -3.7), (1.0, 3.4))]
    glass_nt = [hole((6.95, 7.55), (1.6, 2.2))]
    glass_e = [hole((-8.6, -7.0), (1.0, 3.4)), hole((-5.05, -3.05), (1.0, 3.4)), hole((-2.05, -1.05), (1.0, 3.4)), hole((-0.05, 1.95), (1.0, 3.4))]
    glass_w = [hole((-7.2, -6.4), (2.2, 3.4)), hole((-4.2, -3.4), (2.2, 3.4)), hole((-3.0, -1.6), (1.8, 3.4)), hole((0.0, 1.4), (1.8, 3.4)), hole((3.8, 4.6), (2.2, 3.4)), hole((6.5, 7.9), (1.8, 3.4))]
    figures = lambda *none: []
    if fine:
        rows = [(1.0, 0), (1.52, 0.35), (2.04, 0), (2.56, 0.35), (3.08, 0), (3.6, 0.35), (4.12, 0), (4.7, 0.35)]
        figures = lambda first, last, outline, openings: field(rhombus(0.44, 0.72), span(first, last, 0.7), rows, outline, openings, 0.06)
    if h.on("100"):
        rows = [(1.2, 0), (1.95, 0.5), (2.7, 0), (3.45, 0.5), (4.1, 0), (4.72, 0.5)]
        figures = lambda first, last, outline, openings: field(rhombus(0.62, 1.0), span(first, last, 1.0), rows, outline, openings, 0.05)
    lit, dim = L_, D_
    h.clad("s-wing-wall", "house", "S", south_wing, -10.0, glass_wing, figures(-9.1, -3.0, south_wing, glass_wing), lit, D_)
    h.clad("s-wall-house", "house", "S", south_bar, 2.4, glass_s, figures(-1.55, 4.4, south_bar, glass_s + [hole((-3.0, 4.5), (0.0, 1.0))]), lit, D_)
    h.clad("s-wall-tip", "cantilever", "S", south_tip, 2.4, glass_tip, figures(4.85, 9.1, south_tip, glass_tip + [hole((4.5, 6.1), (0.0, 0.83))]), lit, D_)
    h.clad("n-wall-house", "house", "N", north_house, 8.9, glass_n, figures(-9.1, 4.4, north_house, glass_n), lit, K_, dim)
    h.clad("n-wall-tip", "cantilever", "N", north_tip, 8.9, glass_nt, figures(4.85, 9.2, north_tip, glass_nt), lit, K_, dim)
    h.clad("w-wall", "house", "W", west, -9.5, glass_w, figures(-9.2, 8.2, west, glass_w), lit, D_)
    if h.a:
        east[0], east[3] = (-10.0, 0.52), (-10.0, 4.65)
        h.clad("e-wing-wall", "house", "E", east, -3.0, glass_e, figures(-9.2, 2.2, east, glass_e + [hole((-10.0, 2.4), (0.0, 1.0))]), lit, D_)
    else:
        h.clad("e-wing-wall", "house", "E", east, -3.0, glass_e, figures(-9.2, 2.2, east, glass_e + [hole((-10.0, 2.4), (0.0, 1.0))]), dim, K_)
    h.box("tip-upstand", "cantilever", D_, (9.1, 9.5), (0.49, 1.0), (2.8, 8.5), views="")
    h.box("tip-beam", "cantilever", D_, (9.1, 9.5), (3.7, 4.3), (2.8, 8.5), views="")
    h.prism("e-tip-frame", "cantilever", L_, "front", [(2.4, 0.49), (8.9, 0.49), (8.9, 5.3), (8.5, 5.3), (8.5, 4.3), (2.4, 4.3)], (9.1, 9.5), [hole((2.8, 8.5), (1.0, 3.7))], views="f", d3=False)
    if rich:
        h.face("wing-shadow-on-bar", "house", K_, "S", 2.4, [(-3.0, 0.98), (-2.5, 0.98), (-2.5, 3.5), (-2.05, 4.65), (-3.0, 4.65)])


def openings(h, rich, fine, far, sign):
    """🪟️ Black cuts, each where its room wants it."""
    h.mat("glass")
    g, frame = 0.07 if fine else 0.0, "frame"
    h.pane("s-glass-fixed", "house", "S", (-2.0, 0.77), (1.0, 3.4), (2.5, 2.55), g, frame)
    h.pane("s-glass-slide", "slider", "S", (0.7 if rich else 0.77, 3.5), (1.0, 3.4), (2.57, 2.62), g, frame)
    h.pane("s-wing-glass", "house", "S", (-6.55, -3.95), (1.0, 3.4), (-9.89, -9.84), g, frame)
    h.pane("s-reading-light", "cantilever", "S", (5.95, 6.55), (2.2, 2.6), (2.51, 2.56), g * 0.7, frame)
    h.pane("s-garden-view", "cantilever", "S", (8.2, 8.8), (1.6, 2.2), (2.51, 2.56), g * 0.7, frame)
    h.pane("n-armchair-view", "cantilever", "N", (6.95, 7.55), (1.6, 2.2), (8.72, 8.77), g * 0.7, frame)
    for i, (z, sill) in enumerate((((-8.6, -7.0), 1.0), ((-5.05, -3.05), 1.0), ((-2.05, -1.05), 1.0), ((-0.05, 1.95), 1.0))):
        h.pane(f"e-wing-glass-{i + 1}", "house", "E", z, (sill, 3.4), (-3.18, -3.13), g, frame)
    for i, (z, sill) in enumerate((((-7.2, -6.4), 2.2), ((-4.2, -3.4), 2.2), ((-3.0, -1.6), 1.8), ((0.0, 1.4), 1.8), ((3.8, 4.6), 2.2), ((6.5, 7.9), 1.8))):
        h.pane(f"w-glass-{i + 1}", "house", "W", z, (sill, 3.4), (-9.37, -9.32), g, frame)
    h.pane("n-study-glass", "house", "N", (-8.2, -6.8), (1.8, 3.4), (8.72, 8.77), g, frame)
    h.pane("n-door-light", "house", "N", (-4.2, -3.7), (1.0, 3.4), (8.72, 8.77), g, frame)
    h.mat("larch")
    h.box("n-door", "house", W_, (-5.3, -4.2), (1.0, 3.4), (8.72, 8.78))
    if fine:
        for i, x in enumerate((-5.0, -4.75, -4.5)):
            h.face(f"door-plank-{i + 1}", "house", K_, "N", 8.78, K([(x, 1.08), (x + 0.01, 2.2), (x, 3.32)], 0.03).points)
    h.mat("glass")
    for i, z in enumerate((2.8, 4.7, 6.6)):
        h.box(f"front-glass-{i + 1}", "loggia-slider" if i == 1 else "cantilever", K_, (7.88, 7.93) if i == 1 else (7.97, 8.03), (1.0, 3.7), (z, z + 1.9), role="glazing")
    h.flat("front", "loggia-depth", "cantilever", K_, 7.8, [hole((2.8, 8.5), (1.0, 3.7))], "body")
    if sign:
        return
    glass = (1.0 + g, 3.4 - g)
    level = lambda front: front - (0.01 if g else 0.0)
    h.glint("s-glint-1", "house", "S", level(2.5), -1.55, glass, 0.24, 0.75)
    if far:
        return
    h.glint("s-wing-glint-1", "house", "S", level(-9.89), -6.2, glass, 0.24, 0.8)
    h.glint("s-glint-3", "slider", "S", level(2.57), 1.45, glass, 0.2, 0.75)
    h.glint("e-wing-glint-1", "house", "E", -3.13 + (0.01 if g else 0), -8.35, glass, 0.2, 0.7)
    h.glint("e-wing-glint-2", "house", "E", -3.13 + (0.01 if g else 0), -4.8, glass, 0.2, 0.7)
    h.glint("front-glint-1", "cantilever", "E", 8.03, 3.4, (2.2, 3.7), 0.24, 0.5)
    h.glint("front-glint-2", "cantilever", "E", 8.03, 7.2, (2.2, 3.7), 0.24, 0.5)
    if fine:
        h.glint("s-glint-2", "house", "S", level(2.5), -1.15, glass, 0.08, 0.75)
        h.glint("s-wing-glint-2", "house", "S", level(-9.89), -5.8, glass, 0.09, 0.8)
        h.glint("e-wing-glint-3", "house", "E", -3.12, 0.3, glass, 0.18, 0.7)
        h.glint("front-glint-3", "cantilever", "E", 8.03, 3.85, (2.2, 3.7), 0.08, 0.5)


def rooms(h):
    """🕳️ The dark hearts of wing, bar and tip: a room stays empty behind every opening; at the great glasses they reach from wall to wall."""
    h.mat("gypsum")
    h.prism("room-house", "house", K_, "top", [(-9.1, -8.85), (-3.4, -8.85), (-3.4, -8.72), (-4.2, -8.72), (-4.2, 3.7), (4.5, 3.7), (4.5, 7.7), (-8.24, 7.7), (-8.24, 8.5), (-8.34, 8.5), (-8.34, -8.72), (-9.1, -8.72)], (1.0, 3.7), views="")
    h.prism("room-tip", "cantilever", K_, "top", [(4.5, 3.7), (6.65, 3.7), (6.65, 2.8), (6.75, 2.8), (6.75, 7.6), (7.5, 7.6), (7.5, 7.7), (6.75, 7.7), (6.75, 8.5), (6.65, 8.5), (6.65, 7.7), (4.5, 7.7)], (1.0, 3.7), views="")


def roof(h, rich, fine, sign):
    h.mat("roof-finish")
    h.prism("roof", "house", W_, "top", [(-9.1, -9.6), (-3.4, -9.6), (-3.4, 2.8), (4.5, 2.8), (4.5, 8.5), (-9.1, 8.5)], (3.7, 4.15), region="roof", views="p")
    h.box("cantilever-roof", "cantilever", W_, (4.5, 9.1), (3.7, 4.15), (2.8, 8.5), region="roof", views="p")
    h.mat("coping")
    h.prism("coping-parapet", "house", W_, "top", [(0.83, 2.38), (-2.98, 2.38), (-2.98, -10.02), (-9.52, -10.02), (-9.52, 8.92), (0.77, 8.92), (0.77, 8.48), (-9.08, 8.48), (-9.08, -9.58), (-3.42, -9.58), (-3.42, 2.82), (0.83, 2.82)], (4.65, 4.68))
    h.prism("coping-terrace", "cantilever", W_, "top", [(0.83, 2.38), (9.52, 2.38), (9.52, 8.92), (9.08, 8.92), (9.08, 2.82), (0.83, 2.82)], (4.3, 4.32))
    h.box("coping-guard", "cantilever", W_, (2.34, 9.22), (5.3, 5.32), (8.48, 8.92))
    if sign:
        return
    h.mat("skin")
    h.box("terrace-kerb", "house", L_, (0.8, 1.2), (4.15, 4.3), (2.8, 8.5))
    h.face("parapet-shadow", "house", K_, "T", 4.15, [(-9.1, 8.5), (0.8, 8.5), (0.8, 8.1), (-8.7, 8.1), (-8.7, -9.2), (-9.1, -9.6)])
    h.face("terrace-shadow", "house", K_, "T", 4.15, [(1.2, 8.5), (4.5, 8.5), (4.5, 7.6), (1.6, 7.6), (1.6, 3.2), (1.2, 2.8)])
    h.face("terrace-shadow-tip", "cantilever", K_, "T", 4.15, [(4.5, 8.5), (9.1, 8.5), (8.2, 7.6), (4.5, 7.6)])


def stairs(h, rich, fine, sign):
    """🪜️ The massive stair on the north face behind its glass, the entrance with podium and canopy."""
    h.mat("concrete")
    steps = 18 if fine else 9 if rich else 0
    flight = saw(steps, -3.6, 1.16, 0.98, 4.15) if steps else [(1.16, 4.15)]
    h.prism("terrace-stair", "house", W_, "side", [(-3.6, 0.0), (-3.6, 0.98)] + flight + [(2.36, 4.15), (2.36, 3.95), (1.57, 3.95), (-3.15, 0.98), (-3.15, 0.0)], (8.9, 9.9))
    h.box("entrance-podium", "site", W_, (-5.6, -3.6), (0, 0.98), (8.9, 10.3))
    h.box("entrance-canopy", "house", W_, (-5.7, -3.5), (3.46, 3.6), (8.9, 10.3))
    h.prism("entrance-steps", "site", W_, "front", [(10.3, 0.0), (11.8, 0.0)] + (saw(5, 11.8, 10.3, 0.0, 0.98) if rich else [(10.3, 0.98)]), (-5.6, -3.6))
    if fine:
        for i in range(1, 5):
            h.face(f"entrance-nosing-{i}", "site", K_, "T", 0.98 - 0.196 * i, hole((-5.6, -3.6), (10.3 + 0.3 * i, 10.35 + 0.3 * i)))
    if rich:
        h.face("canopy-shadow", "house", K_, "N", 8.9, shade((-5.7, -3.5), (3.22, 3.46), [hole((-5.3, -3.7), (1.0, 3.4))]))
    if sign:
        return
    h.mat("rail-glass")
    h.prism("terrace-stair-guard", "house", L_, "side", [(-3.6, 0.98), (-3.3, 0.98), (1.55, 4.03), (2.38, 4.03), (2.38, 5.15), (1.16, 5.15), (-3.6, 2.16)], (9.9, 9.92), role="glazing", flags=("sheet",))
    h.box("terrace-stair-end", "house", L_, (2.36, 2.38), (4.03, 5.15), (8.9, 9.9), role="glazing", flags=("sheet",))
    h.mat("steel")
    if fine:
        h.prism("terrace-stair-handrail", "house", K_, "side", [(-3.6, 2.06), (1.16, 5.05), (1.16, 5.1), (-3.6, 2.11)], (8.9, 8.95))
    h.mat("unit-steel")
    h.box("heat-pump", "site", K_, (-10.05, -9.6), (0, 1.05), (3.15, 4.25))
    if fine:
        h.face("heat-pump-grille", "site", W_, "W", -10.05, K([(3.3, 0.3), (3.65, 0.62), (4.1, 0.86)], 0.07).points)


def veranda(h, rich, fine, far, sign):
    """🪵️ The larch deck in the corner of the L, one step lower the seat all round, steps at both ends."""
    h.mat("larch")
    deck = [(-3.0, 2.4), (4.5, 2.4), (4.5, -0.6), (0.0, -0.6), (0.0, -10.0), (-3.0, -10.0)]
    tier = [(-3.0, -10.0), (0.0, -10.0), (0.0, -0.6), (4.5, -0.6), (4.5, 2.4), (5.4, 2.4), (5.4, -1.5), (0.9, -1.5), (0.9, -10.9), (-3.0, -10.9)]
    h.prism("deck", "site", W_, "top", deck, (0.0, 0.98))
    h.prism("veranda-tier", "site", W_, "top", tier, (0.0, 0.49))
    h.face("deck-shadow", "site", K_, "T", 0.98, [(-3.0, 2.4), (4.5, 2.4), (3.5, 1.5), (-2.2, 1.5), (-2.2, -9.2), (-3.0, -10.0)])
    if rich:
        h.face("tier-face-east", "site", D_, "E", 5.4, hole((-1.5, 2.4), (0.0, 0.45)), d2=False)
        h.face("tier-face-wing", "site", D_, "E", 0.9, hole((-10.9, -1.5), (0.0, 0.45)), d2=False)
        h.face("deck-face-east", "site", D_, "E", 4.5, hole((-0.6, 2.4), (0.49, 0.94)), d2=False)
        h.face("deck-face-wing", "site", D_, "E", 0.0, hole((-10.0, -0.6), (0.49, 0.94)), d2=False)
        h.face("tier-shadow", "site", K_, "T", 0.49, [(0.0, -0.6), (4.5, -0.6), (4.5, 2.4), (4.86, 2.04), (4.86, -0.96), (0.36, -0.96), (0.36, -10.36), (-2.64, -10.36), (-3.0, -10.0), (0.0, -10.0)])
        strokes = [((-2.0, 1.2), (4.3, 1.18), 0.045), ((-1.1, 0.75), (4.4, 0.77), 0.04), ((-2.1, 0.3), (3.1, 0.28), 0.045), ((0.4, -0.15), (4.35, -0.14), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[::2]):
            h.face(f"deck-board-bar-{i + 1}", "site", K_, "T", 0.98, K([a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 0.01), b], w if fine else 0.06).points)
        strokes = [((-1.9, -0.9), (-1.88, -9.8), 0.045), ((-1.45, -3.0), (-1.46, -9.9), 0.04), ((-1.0, -0.8), (-0.98, -7.9), 0.045), ((-0.5, -2.1), (-0.51, -9.85), 0.035)]
        for i, (a, b, w) in enumerate(strokes if fine else strokes[::2]):
            h.face(f"deck-board-wing-{i + 1}", "site", K_, "T", 0.98, K([a, ((a[0] + b[0]) / 2 + 0.01, (a[1] + b[1]) / 2), b], w if fine else 0.06).points)
    if sign:
        return
    for name, x, y in (("upper", 4.5, 0.49), ("lower", 5.4, 0.0)):
        h.prism(f"steps-east-{name}", "site", W_, "side", [(x, y), (x + 0.6, y)] + (saw(2, x + 0.6, x, y, y + 0.327) if rich else [(x, y + 0.327)]), (0.0, 1.8))
    for name, z, y in (("upper", -10.0, 0.49), ("lower", -10.9, 0.0)):
        h.prism(f"steps-south-{name}", "site", W_, "front", [(z, y), (z - 0.6, y)] + (saw(2, z - 0.6, z, y, y + 0.327) if rich else [(z, y + 0.327)]), (-2.4, -0.6))


def pipe(h, rich, fine, sign):
    """🧵️ One line, three equal bends of 1.60 m: up from the lawn, over the corner, round the terrace to the wall."""
    n = 10 if fine else 8 if rich else 6 if not sign else 4
    h.mat("rail-glass")
    if not sign:
        glass = [(p[0], p[2]) for p in route([(9.31, 0, 8.5), (9.31, 0, 2.59), (0.99, 0, 2.59), (0.99, 0, 8.48)], 1.61, 6)]
        inner = [(p[0], p[2]) for p in route([(9.27, 0, 8.5), (9.27, 0, 2.63), (1.03, 0, 2.63), (1.03, 0, 8.48)], 1.57, 6)]
        h.prism("rail-glass", "cantilever", L_, "top", glass + inner[::-1], (4.32, 5.07), role="glazing")
        h.box("loggia-railing", "cantilever", L_, (9.29, 9.31), (1.0, 2.1), (2.8, 8.5), role="glazing", flags=("sheet",))
    h.mat("pipe-steel")
    line = route([(9.3, 0.0 if not rich else 0.02, 10.1), (9.3, 5.15, 10.1), (9.3, 5.15, 2.6), (1.0, 5.15, 2.6), (1.0, 5.15, 8.48)], 1.6, n)
    east, south = n + 1, 2 * (n + 1)
    h.tube("yellow-pipe", "cantilever", K_, line, 0.0842, {"elevation": [(east + 1, 3 * n + 3)], "front": [(0, south)], "plan": [(n + 1, -1)]})
    if rich:
        h.mat("steel")
        h.box("pipe-foot-plate", "site", K_, (9.1, 9.5), (0, 0.02), (9.9, 10.3))
        h.box("pipe-saddle", "cantilever", K_, (9.27, 9.33), (4.3, 5.07), (8.5, 8.9), views="f")


def build(h):
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    rich = fine or mid
    ground(h, rich, fine, sign)
    walls(h, rich, fine, far, sign)
    openings(h, rich, fine, far, sign)
    rooms(h)
    roof(h, rich, fine, sign)
    stairs(h, rich, fine, sign)
    veranda(h, rich, fine, far, sign)
    pipe(h, rich, fine, sign)


draw, model = sheet(build)
