"""🏸️ Hillside badminton house in manga ink: three storeys of dark basalt concrete stepping out of a black hill towards the black street, 50 % tone in the light and spot black in the shade, lying ribs with joints that run round every corner like speed lines, each front black glass with slanting glints behind a loggia with a toned glass railing, chosen windows in white frames, the badminton court on the roof under seven black arches with their net, a white veranda over its own black shadow, a black steel stair with white treads and a long stepped garden stair on the white lawn."""
import sys, os, math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "house-kit.py")).read())
SLUG = "hillside-badminton-house"
SCALES = ["50", "100", "200", "500"]
AUTHOR = "semio manga atelier (Fable, lane fable-houses-manga)"
CREATED = "2026-12-12"
NOTES = text("Drawn and modelled by hand for the manga style on the rig of the hillside badminton house: every wall, pane, shadow plane, glint, court line, arch, hoop, strand, step and pen stroke is typed in rest-pose metres for this house, each scale for itself; nothing is derived from the realistic shapes.", "Von Hand für den Manga-Stil auf dem Rig des Hang-Badminton-Hauses gezeichnet und modelliert: jede Wand, Scheibe, Schattenfläche, jeder Glanz, jede Feldlinie, jeder Bogen, Reif, Strang, jede Stufe und jeder Federstrich ist für dieses Haus in Metern der Ruhepose getippt, jeder Maßstab für sich; nichts ist aus den realistischen Formen abgeleitet.")
PROPORTION = ("Plan, levels, openings, the cantilevers of 3 m, 3 m and 6 m, the 40 % slope, court, arches of 140 mm pipe, veranda, stairs and retaining walls as measured on the realistic house of the same scale.", "Grundriss, Höhen, Öffnungen, die Auskragungen von 3 m, 3 m und 6 m, das Gefälle von 40 %, Spielfeld, Bögen aus 140-mm-Rohr, Veranda, Treppen und Stützmauern wie am realistischen Haus desselben Maßstabs gemessen.")
DECISIONS = decisions({
    "50": (("The basalt skin is the darkest of the houses: 50 % tone in the drawing, spot black on the shaded sides of the body; its lying ribs of irregular height are parted by joints that keep their level round every corner and stop at every window; the chosen windows are black cuts in white frames; three black glass fronts with white glints step out over black shadow; seven equal black arches run over the court with the net between them; the hill is spot black under a white lawn with contour strokes.", "Die Basaltschale ist die dunkelste der Häuser: 50-%-Raster in der Zeichnung, flächenschwarz auf den Schattenseiten des Körpers; ihre liegenden, unregelmäßig hohen Rippen sind durch Fugen getrennt, die um jede Ecke ihre Höhe halten und an jedem Fenster anhalten; die gewählten Fenster sind schwarze Schnitte in weißen Rahmen; drei schwarze Glasfronten mit weißen Glanzlichtern treten über schwarzem Schatten vor; sieben gleiche schwarze Bögen laufen mit dem Netz dazwischen über das Spielfeld; der Hang ist flächenschwarz unter weißem Rasen mit Höhenstrichen."), PROPORTION, ("Each flank is one closed solid with its openings and one ribbed skin; the ribs are fewer and higher than in the realistic facade; the net is a wide mesh.", "Jede Flanke ist ein geschlossener Körper mit ihren Öffnungen und einer gerippten Schale; die Rippen sind weniger und höher als an der realistischen Fassade; das Netz ist eine weite Masche."), ("Interior, linings, sills, gravel strips, base plates of the arches, purlins.", "Innenausbau, Laibungen, Fensterbänke, Kiesstreifen, Fußplatten der Bögen, Pfetten.")),
    "100": (("The same house bolder: half as many and wider joints, every window kept, two glints per front, seven black arches with six hoops of net.", "Dasselbe Haus kräftiger: halb so viele und breitere Fugen, jedes Fenster bleibt, zwei Glanzlichter je Front, sieben schwarze Bögen mit sechs Netzreifen."), PROPORTION, ("Each front is three panes and a mullion; the flights of the garden stair have five tall steps.", "Jede Front besteht aus drei Scheiben und einem Pfosten; die Läufe der Gartentreppe haben fünf hohe Stufen."), ("Interior, frames, singles lines, half of the treads.", "Innenausbau, Rahmen, Einzellinien, die Hälfte der Tritte.")),
    "200": (("The stepped massing in 50 % tone and black with the chosen windows in white frames, the court under one toned vault of net with seven black arches, the garden stair with its handrail.", "Die gestufte Baumasse in 50-%-Raster und Schwarz mit den gewählten Fenstern in weißen Rahmen, das Spielfeld unter einem gerasterten Netzgewölbe mit sieben schwarzen Bögen, die Gartentreppe mit Handlauf."), PROPORTION, ("The ribs close to a smooth wall; the net is one vault.", "Die Rippen schließen sich zur glatten Wand; das Netz ist ein Gewölbe."), ("Ribs, gate, grille, board strokes, tufts.", "Rippen, Tor, Gitter, Dielenstriche, Büschel.")),
    "500": (("The sign of the house: three toned boxes stepping out of a black hill, their black fronts, the barrel of the court with four black arches, the stair up the slope.", "Das Zeichen des Hauses: drei gerasterte Kästen, die aus einem schwarzen Hang treten, ihre schwarzen Fronten, die Tonne des Spielfelds mit vier schwarzen Bögen, die Treppe am Hang."), PROPORTION, ("The large windows stand for all; every second arch is kept; two steps stand for a flight.", "Die großen Fenster stehen für alle; jeder zweite Bogen bleibt; zwei Stufen stehen für einen Lauf."), ("Small windows, ribs, glints, railings, badminton net, handrails.", "Kleine Fenster, Rippen, Glanzlichter, Geländer, Badmintonnetz, Handläufe.")),
})
VOLUME_DECISIONS = decisions({
    "50": (("The 1:50 drawing as a body: stepped flanks with real openings, the skin 30 mm in front with the joints cut through, black joints on the toned west and street sides, white joints on the black east and hill sides, black panes in white frames with a dark room behind every opening, every arch one loft square to its line.", "Die Zeichnung 1:50 als Körper: gestufte Flanken mit echten Öffnungen, die Schale 30 mm davor mit durchgeschnittenen Fugen, schwarze Fugen auf den gerasterten West- und Straßenseiten, weiße Fugen auf den schwarzen Ost- und Hangseiten, schwarze Scheiben in weißen Rahmen, hinter jeder Öffnung ein dunkler Raum, jeder Bogen ein Loft quer zu seiner Linie."), PROPORTION, ("Shading is geometry: a face turned from the light is black.", "Schattierung ist Geometrie: eine vom Licht abgewandte Fläche ist schwarz."), ("Interior and everything the drawing omits.", "Innenausbau und alles, was die Zeichnung weglässt.")),
    "100": (("The 1:100 drawing as a body: the same flanks with half as many joints, fewer treads and cords.", "Die Zeichnung 1:100 als Körper: dieselben Flanken mit halb so vielen Fugen, weniger Tritten und Schnüren."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "200": (("The 1:200 drawing as a body: smooth flanks with framed windows, the net one vault sheet with two gables.", "Die Zeichnung 1:200 als Körper: glatte Flanken mit gerahmten Fenstern, das Netz ein Gewölbeblatt mit zwei Giebeln."), PROPORTION, ("Shading as at 1:50.", "Schattierung wie bei 1:50."), ("As the drawing.", "Wie die Zeichnung.")),
    "500": (("The 1:500 sign as a body: toned slabs on a black hill, black fronts, the vault with four arches.", "Das Zeichen 1:500 als Körper: gerasterte Scheiben auf schwarzem Hang, schwarze Fronten, das Gewölbe mit vier Bögen."), PROPORTION, ("The ink hull carries the small shadows.", "Die Tuschehülle trägt die kleinen Schatten."), ("As the drawing.", "Wie die Zeichnung.")),
})

EAST = [("ground-loggia", (-1.9, -1.3), (3.9, 4.5)), ("upper-child", (-0.1, 0.7), (6.9, 8.1)), ("upper-bath", (2.61, 3.41), (7.5, 8.1)), ("upper-hall", (4.36, 4.96), (6.9, 8.1)), ("top-loggia", (-10.9, -10.3), (9.9, 10.5)), ("top-living", (-7.4, -6.8), (10.2, 10.8)), ("top-dining", (-0.9, 1.5), (9.8, 11.1)), ("top-hall", (4.36, 4.96), (9.9, 11.1))]
WEST = [("upper-loggia", (-4.9, -4.3), (6.9, 7.5)), ("upper-headboard", (-1.2, -0.8), (7.3, 7.7)), ("upper-parents", (0.1, 0.9), (6.9, 8.1)), ("upper-bath", (5.9, 6.5), (7.5, 8.1)), ("upper-laundry", (7.35, 7.95), (7.5, 8.1)), ("top-loggia", (-10.9, -10.3), (9.9, 10.5)), ("top-living", (-7.4, -6.8), (9.9, 10.5)), ("top-kitchen", (-2.1, 0.9), (10.15, 11.15))]
SIGN = ("upper-child", "upper-hall", "top-loggia", "top-dining", "upper-parents", "upper-laundry", "top-living", "top-kitchen")
JOINTS = (0.42, 0.78, 1.34, 1.62, 2.2, 2.92, 3.3, 3.94, 4.22, 4.86, 5.34, 5.92, 6.24, 6.72, 7.36, 7.66, 8.34, 8.92, 9.26, 9.62, 10.3, 10.62, 11.24, 11.86, 12.18)


def courses(h):
    """〽️ The levels of the joints between the lying ribs, one list for the whole house."""
    if h.on("50"):
        return [(y, 0.05 if i % 3 else 0.08) for i, y in enumerate(JOINTS)]
    return [(y, 0.09) for y in JOINTS[1::2]] if h.on("100") else []


def rect(u, v):
    """▭️ The four corners between two u and two v."""
    return [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]


def slope(z):
    """📐️ The level of the lawn at `z`: 40 % from the street edge."""
    return round(0.4 * (z + 8.5), 3)


def on_slope(h, id, ink, x, z, plan):
    """🖌️ A plane of ink lying on the sloping lawn between two x and two z: a thin plate in the body, a band in the street elevation and in the plan."""
    t = 2 * h.proud
    h.prism(id, "site", ink, "front", [(z[0], slope(z[0])), (z[1], slope(z[1])), (z[1], slope(z[1]) + t), (z[0], slope(z[0]) + t)], x, role="texture", role3="ground", views="")
    h.flat("elevation", id, "site", ink, -z[0], [rect(x, (slope(z[0]), slope(z[1]) + t))])
    h.flat("plan", id, "site", ink, plan, [rect(x, z)])


def site(h):
    """⛰️ A black ground slab under a hill cut in tone, white lawn with black contour strokes and the cast shadow of the house, black street, toned paving, the black forecourt under the boxes, the stepped garden stair with black risers and handrails."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    cut = K_
    h.mat("soil")
    h.box("terrain-base-west", "site", K_, (-11, -4.5), (-0.85, -0.2), (-18.5, 17.1), role3="ground", views="e")
    h.box("terrain-base-east", "site", K_, (4.5, 11), (-0.85, -0.2), (-18.5, 17.1), role3="ground", views="ef")
    h.prism("terrain-base-core", "site", K_, "front", [(-18.5, -0.85), (17.1, -0.85), (17.1, -0.2), (9, -0.2), (9, -0.35), (0.5, -0.35), (0.5, -0.2), (-18.5, -0.2)], (-4.5, 4.5), role3="ground", views="e")
    h.prism("terrain-core", "site", cut, "front", [(9, -0.2), (17.1, -0.2), (17.1, 10.04), (14.1, 8.84), (9, 6.8)], (-4.5, 4.5), role3="ground", views="f")
    for side, x in (("west", (-11, -4.5)), ("east", (4.5, 11))):
        h.mat("soil")
        h.prism(f"terrain-hill-{side}", "site", cut, "front", [(-8.5, -0.2), (17.1, -0.2), (17.1, 10.04)], x, role3="ground", views="f")
        h.mat("lawn")
        h.prism(f"terrain-lawn-{side}", "site", W_, "front", [(-14.5, -0.2), (-8.5, -0.2), (17.1, 10.04), (17.1, 10.24), (-8.5, 0), (-14.5, 0)], x, role3="ground", views="f", bias=4.1)
        h.flat("elevation", f"terrain-lawn-{side}", "site", W_, -17.1, [rect(x, (-0.2, 10.24))], "body")
        h.flat("plan", f"terrain-lawn-{side}", "site", W_, -1.0, [rect(x, (-14.5, 17.1))], "body")
    h.mat("asphalt")
    h.box("terrain-street", "site", K_, (-11, 11), (-0.2, 0), (-18.5, -14.5), role3="ground")
    if fine:
        for i, x in enumerate((-9.2, -4.2, 0.8, 5.8)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.0, rect((x, x + 2.4), (-16.6, -16.4)), role3="ground")
    if mid:
        for i, x in enumerate((-9.2, -4.2, 0.8, 5.8)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.0, rect((x, x + 2.4), (-16.62, -16.38)), role3="ground")
    if far:
        for i, x in enumerate((-7.5, 2.5)):
            h.face(f"street-dash-{i + 1}", "site", W_, "T", 0.0, rect((x, x + 4.0), (-16.7, -16.3)), role3="ground")
    h.mat("lawn")
    h.box("terrain-forecourt", "site", W_, (-4.5, 4.5), (-0.2, 0), (-14.5, 0.5), role3="ground", views="ep")
    h.mat("paving")
    h.face("terrain-paving", "site", L_ if h.m else W_, "T", 0.0, [(-3.95, -14.5), (-0.15, -14.5), (-0.15, -8.5), (1.8, -8.5), (1.8, -14.5), (4.1, -14.5), (4.1, -9.8), (8.2, -9.8), (8.2, -8.5), (4.1, -8.5), (4.1, 0.5), (-4.1, 0.5), (-4.1, -8.5), (-3.95, -8.5)], role3="ground")
    h.face("cast-shadow-cantilever", "site", K_, "T", 0.0, rect((-4.1, 4.1), (-8.5, 0.5)), role3="ground", t=2 * h.proud)
    h.mat("lawn")
    on_slope(h, "cast-shadow-slope", D_, (4.5, 6.3), (-6.7, 10.8), 0.35)
    if fine or mid:
        contours = (("1-a", (-11, -8.6), -3.5), ("1-b", (-7.9, -4.5), -3.5), ("1-c", (8.2, 10.1), -3.5), ("2-a", (-11, -6.4), 1.5), ("2-b", (-5.8, -4.5), 1.5), ("2-c", (8.9, 11), 1.5), ("3-a", (-10.3, -4.5), 6.5), ("3-b", (8.2, 9.4), 6.5), ("3-c", (10.0, 11), 6.5), ("4-a", (-11, -9.2), 11.5), ("4-b", (-8.5, -4.5), 11.5), ("4-c", (8.2, 11), 11.5), ("5-a", (-9.6, -4.5), 15.6), ("5-b", (4.5, 7.3), 15.6), ("5-c", (8.0, 11), 15.6))
    if far:
        contours = (("1-a", (-11, -4.5), -3.5), ("1-c", (8.2, 11), -3.5), ("2-a", (-11, -4.5), 1.5), ("2-c", (8.2, 11), 1.5), ("3-a", (-11, -4.5), 6.5), ("3-c", (8.2, 11), 6.5), ("4-a", (-11, -4.5), 11.5), ("4-c", (8.2, 11), 11.5))
    if sign:
        contours = (("1-a", (-11, -4.5), -1.0), ("1-c", (8.2, 11), -1.0), ("2-a", (-11, -4.5), 6.5), ("2-c", (8.2, 11), 6.5))
    stroke = 0.06 if fine else 0.1 if mid else 0.16 if far else 0.3
    for name, x, z in contours:
        on_slope(h, f"terrain-contour-{name}", K_, x, (z, z + stroke), 0.3)
    if fine or mid:
        h.mat("paving")
        h.box("entrance-step", "site", W_, (1.8, 4.1), (0, 0.1), (-0.5, 0.5), role3="ground")
    flights = ((-8.5, 0.0), (-2.9, 2.26), (2.7, 4.52), (8.3, 6.78))
    steps, nosing, mark, every = (15, 0.05, 0.03, 3) if fine else (5, 0.09, 0.05, 1) if mid else (4, 0.15, 0.09, 1) if far else (2, 0.3, 0.2, 9)
    run, rise = 4.4 / steps, 2.26 / steps
    stair = []
    for z0, y0 in flights:
        for i in range(steps):
            stair += [(round(z0 + run * i, 3), round(y0 + rise * i, 3)), (round(z0 + run * i, 3), round(y0 + rise * (i + 1), 3))]
        stair += [(round(z0 + 4.4, 3), round(y0 + 2.26, 3))]
    h.mat("paving")
    h.prism("garden-stair-path", "site", L_, "front", stair + [(12.7, 8.5), (-8.5, -0.3)], (7.0, 8.2), role3="ground", views="")
    h.flat("front", "garden-stair-path", "site", W_, 8.2, [stair + [(12.7, 8.5), (-8.5, -0.3)]], "body")
    h.flat("plan", "garden-stair-path", "site", L_, 0.5, [rect((7.0, 8.2), (-8.5, 12.7))], "body")
    for f, (z0, y0) in enumerate(flights):
        h.flat("elevation", f"garden-stair-path-{f + 1}", "site", L_, -z0 - 4.45, [rect((7.0, 8.2), (y0, y0 + 2.26))], "body")
        for i in range(0, steps, every):
            z, y = round(z0 + run * i, 3), round(y0 + rise * (i + 1), 3)
            h.flat("plan", f"garden-stair-riser-{f + 1}-{i + 1}", "site", K_, 0.6, [rect((7.0, 8.2), (z, round(z + mark, 3)))])
            h.face(f"garden-stair-riser-{f + 1}-{i + 1}", "site", K_, "S", z, rect((7.0, 8.2), (round(y - nosing, 3), y)), role3="ground")
    h.box("garden-stair-landing", "site", L_, (4.5, 8.2), (8.6, 9.04), (12.7, 14.1), role3="ground")
    h.mat("steel")
    rail = 0.03 if far else 0.02
    for f, (z0, y0) in enumerate(() if sign else flights):
        for side, x in (("west", 7.08), ("east", 8.12))[: 1 if far else 2]:
            seen = "efp" if side == "east" or far else "p"
            for name, points, views in ((f"garden-handrail-{side}-{f + 1}", [(x, y0 + 0.97, z0), (x, y0 + 3.23, z0 + 4.4)], seen), (f"garden-post-{side}-{f + 1}-foot", [(x, y0 + 0.15, z0 + 0.02), (x, y0 + 0.97, z0 + 0.02)], seen.replace("p", "")), (f"garden-post-{side}-{f + 1}-head", [(x, y0 + 2.26, z0 + 4.38), (x, y0 + 3.23, z0 + 4.38)], seen.replace("p", ""))):
                if far and h.m:
                    h.m.put(name, "site", K_, "loft", {"sections": [{"at": list(q), "rx": rail, "ry": rail} for q in points], "capStart": True, "capEnd": True}, **h._solid("body", "ground", ()))
                else:
                    h.pipe(name, "site", K_, points, rail, views=views)
    h.mat("gravel")
    h.prism("veranda-shadow", "site", K_, "front", [(9, 6.8), (14.1, 8.84), (14.1, 9.04), (9, 7.0)], (-4.5, 4.5), role3="ground", views="f")
    h.mat("lawn")
    h.prism("terrain-garden-lawn", "site", W_, "front", [(14.1, 8.84), (17.1, 10.04), (17.1, 10.24), (14.1, 9.04)], (-4.5, 4.5), role3="ground", views="f")
    h.flat("plan", "terrain-garden-lawn", "site", W_, -1.0, [rect((-4.5, 4.5), (14.1, 17.1))], "body")
    tufts = ()
    if fine:
        tufts = ((-9.4, -6.2), (9.6, -2.4), (-8.1, 4.6), (9.9, 9.2), (-10.1, 13.3), (-1.8, 15.9), (2.9, 15.2), (-5.4, 9.1), (0.9, -12.6), (9.7, 3.3), (-6.9, -12.4), (9.3, -12.9))
    if mid:
        tufts = ((-9.4, -6.2), (9.9, 9.2), (-1.8, 15.9), (-8.1, 4.6))
    for i, (x, z) in enumerate(tufts):
        level = round(max(0.0, 0.4 * (z + 8.5)), 3)
        h.spike(f"tuft-{i + 1}-a", "site", K_, (x, level, z), (x - 0.07, level + 0.2, z + 0.05), 0.035)
        if fine:
            h.spike(f"tuft-{i + 1}-b", "site", K_, (x + 0.08, level, z), (x + 0.16, level + 0.16, z - 0.05), 0.035)


def forecourt(h):
    """🚪️ Retaining walls with their glass and the ribbed entrance front with white larch garage door, entrance and sidelight."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    for side, x, glass in (("west", (-4.5, -4.1), (-4.14, -4.1)), ("east", (4.1, 4.5), (4.1, 4.14))):
        h.mat("concrete")
        h.prism(f"retaining-wall-{side}", "house", W_, "front", [(-8.5, -0.2), (0.5, -0.2), (0.5, 2.58), (-2.5, 2.58), (-8.5, 0.2)], x)
        if not sign:
            h.mat("safety-glass")
            h.prism(f"retaining-guard-{side}", "house", L_, "front", [(-8.5, 0.2), (-2.5, 2.58), (-2.5, 3.63), (-8.5, 1.25)], glass, role="glazing", flags=("sheet",))
    if not sign:
        h.mat("concrete")
        h.face("shade-retaining-west", "house", L_, "E", -4.1, [(-8.5, 0.0), (0.5, 0.0), (0.5, 2.58), (-2.5, 2.58), (-8.5, 0.2)], d2=False)
    h.mat("skin")
    gates = [rect((-3.85, -0.25), (0.1, 2.4)), rect((2.15, 4.0), (0.1, 2.4))]
    outline = rect((-4.1, 4.1), (-0.35, 2.58))
    h.clad("cellar-wall-south", "house", "S", outline, 0.5, gates if not sign else gates[:1], grooves([c for c in courses(h) if c[0] < 2.5], -4.0, 4.0, gates, 0.08, True), D_, K_)
    h.mat("drywall")
    h.box("cellar-room", "house", K_, (-4.1, 4.1), (-0.35, 2.58), (1.7, 8.6), views="")
    if fine or mid:
        h.mat("finish")
        h.box("cellar-room-floor", "house", W_, (-4.1, 4.1), (-0.35, 0.1), (0.9, 1.7), views="")
    if sign:
        h.mat("larch")
        h.box("garage-door", "house", W_, (-3.85, -0.25), (0.1, 2.4), (0.55, 0.65), role="detail")
    else:
        h.mat("larch")
        h.box("garage-door", "house", W_, (-3.85, -0.25), (0.1, 2.4), (0.66, 0.74), role="detail", bias=0.2)
        h.box("entrance-door", "house", W_, (2.15, 3.25), (0.1, 2.4), (0.65, 0.75), role="detail", bias=0.2)
        h.mat("glass")
        h.box("entrance-light", "house", K_, (3.25, 4.0), (0.1, 2.4), (0.66, 0.74), role="glazing", bias=0.2)
    if fine:
        h.mat("larch")
        for i, (y, a, b) in enumerate(((0.565, -3.8, -0.3), (1.015, -3.75, -0.5), (1.48, -3.8, -0.3), (1.94, -3.6, -0.35))):
            h.face(f"garage-door-stroke-{i + 1}", "house", K_, "S", 0.66, K([(a, y), ((a + b) / 2, y + 0.01), (b, y)], 0.03).points)
        h.face("entrance-door-handle", "house", K_, "S", 0.65, K([(2.33, 0.95), (2.35, 1.12), (2.33, 1.3)], 0.04).points)
        h.face("entrance-light-glint", "house", W_, "S", 0.66, [(3.42, 0.3), (3.5, 0.3), (3.8, 2.2), (3.72, 2.2)])
    if mid:
        h.mat("larch")
        for i, y in enumerate((1.015, 1.94)):
            h.face(f"garage-door-stroke-{i + 1}", "house", K_, "S", 0.66, K([(-3.8, y), (-2.05, y + 0.015), (-0.3, y)], 0.05).points)


def flanks(h):
    """🧱️ The two stepped flanks of lying ribs with their chosen windows, the west one toned in the light, the east one black in the shade."""
    fine, far, sign = h.on("50"), h.on("200"), h.on("500")
    keep = lambda row: [rect(z, y) for name, z, y in row if not sign or name in SIGN]
    step = [(-11.44, 12.57), (-11.44, 8.58), (-5.44, 8.58), (-5.44, 5.58), (-2.44, 5.58), (-2.44, 2.58), (0.5, 2.58), (0.5, -0.35), (9, -0.35)]
    gate = [(9, 12.57)] if sign else [(9, 12.57), (8.24, 12.57), (8.24, 12.25), (7.14, 12.25), (7.14, 12.57)]
    first = lambda y: -11.3 if y > 8.64 else -5.3 if y > 5.64 else -2.3 if y > 2.64 else 0.6
    last = lambda y: min(8.94, y / 0.4 - 8.9)
    margin = 0.08 if fine else 0.12
    shade, joint = (D_, K_) if sign else (K_, W_)
    east, west = keep(EAST), keep(WEST)
    h.mat("skin")
    shown = [(-11.5, 12.57), (-11.5, 8.58), (-5.5, 8.58), (-5.5, 5.58), (-2.5, 5.58), (-2.5, 2.58)] + step[6:]
    ribs = grooves(courses(h), first, last, east + ([rect((7.0, 8.4), (12.1, 12.7))] if not sign else []), margin, True)
    h.clad("wall-east", "house", "E", (shown if h.a else step) + gate, 4.5, east, ribs, D_, K_, shade, floor3=joint)
    h.clad("wall-west", "house", "W", step + [(9, 12.57)], -4.5, west, grooves(courses(h), first, last, west, margin, True), D_, K_)
    pane = 0.07 if fine else 0.08 if not sign else 0.0
    for side, face, row, level, rim in (("east", "E", EAST, (4.335, 4.39), 4.5), ("west", "W", WEST, (-4.36, -4.3), None)):
        h.mat("glass")
        for name, z, y in row:
            if not sign or name in SIGN:
                h.pane(f"{name}-window-{side}", "house", face, z, y, level, 0.0 if sign else pane, "frame", rim=rim)


def storeys(h):
    """🪟️ Per storey the slab, the black soffit and loggia ceiling, the glass railing and the black front with its glints; the hill side with garden door."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    gap = 0.06 if fine else 0.0
    glints = {"ground": ((-3.8, 0.26), (0.5, 0.1), (2.5, 0.08)), "upper": ((-1.72, 0.3), (2.4, 0.12), (-3.5, 0.08)), "top": ((2.45, 0.26), (-3.75, 0.24), (0.3, 0.1))}
    for name, z0, soffit, floor, front, reach in (("ground", -2.5, 2.58, 3.1, -0.5, 3.0), ("upper", -5.5, 5.58, 6.1, -3.5, 3.0), ("top", -11.5, 8.58, 9.1, -9.5, 6.0)):
        head = floor + 2.6
        h.mat("skin")
        crown = 12.57 if name == "top" else soffit + 3.0
        band = [c for c in courses(h) if floor + 2.75 < c[0] < crown - 0.05 or soffit + 0.12 < c[0] < floor - 0.08]
        mouth = [rect((-4.1, 4.1), (floor, head))]
        outline = rect((-4.5, 4.5), (soffit, crown)) if name == "top" else [(-4.5, soffit), (4.5, soffit), (4.5, crown), (4.1, crown), (4.1, floor), (-4.1, floor), (-4.1, crown), (-4.5, crown)]
        h.clad(f"{name}-front", "house", "S", outline, z0, mouth if name == "top" else [], grooves(band, -4.4, 4.4, mouth, 0.05, True), D_, K_, thick=0.06)
        h.mat("concrete")
        h.box(f"{name}-floor", "house", W_, (-4.1, 4.1), (soffit, floor), (z0 + 0.06, 9.0), views="")
        h.face(f"{name}-soffit-shadow", "house", K_, "U", soffit, rect((-4.5, 4.5), (z0, z0 + reach)))
        h.face(f"{name}-loggia-shade", "house", K_, "U", head, rect((-4.1, 4.1), (z0, front)))
        if not sign:
            h.face(f"{name}-loggia-cheek", "house", L_, "E", -4.1, rect((z0 + 0.06, front), (floor, head)), [rect(z, y) for _, z, y in WEST if z0 < z[0] < front and floor < y[0] < head], d2=False)
            h.mat("safety-glass")
            h.box(f"{name}-loggia-railing", "house", L_, (-4.1, 4.1), (floor, floor + 1.1), (z0 + 0.1, z0 + 0.17), role="glazing", flags=("sheet",))
        h.mat("drywall")
        a, b = round(front + 1.05, 2), 7.8 if name == "top" else 8.6
        h.prism(f"{name}-room", "house", K_, "top", [(-4.1, a), (4.1, a), (4.1, a + 0.1), (3.3, a + 0.1), (3.3, b), (-3.3, b), (-3.3, a + 0.1), (-4.1, a + 0.1)], (floor, soffit + 3.0 if name != "top" else 11.7), views="")
        h.mat("glass")
        near, deep = (front, front + 0.08), (front + 0.08, front + 0.16)
        if fine:
            for i, x in enumerate(((-4.1, -2.05), (-2.05, 0.0), (0.0, 2.05), (2.05, 4.1))):
                h.pane(f"{name}-front-pane-{i + 1}", "slide-top" if name == "top" and i == 1 else "house", "S", x, (floor, head), deep if i in (1, 2) else near, gap, "frame")
        if mid or far:
            h.mat("frame")
            h.box(f"{name}-front-mullion", "house", W_, (-0.08, 0.08), (floor, head), (front, front + 0.16), role="detail")
            h.mat("glass")
            if name == "top":
                h.pane("top-front-pane-1", "house", "S", (-4.1, -2.05), (floor, head), near)
                h.pane("top-front-pane-2", "slide-top", "S", (-2.05, -0.08), (floor, head), deep)
            else:
                h.pane(f"{name}-front-pane-1", "house", "S", (-4.1, -0.08), (floor, head), near)
            h.pane(f"{name}-front-pane-3", "house", "S", (0.08, 4.1), (floor, head), near)
        if sign:
            h.pane(f"{name}-front-pane-1", "house", "S", (-4.1, 4.1), (floor, head), near)
        count = 3 if fine else 2 if mid else 1 if far else 0
        for i, (u, w) in enumerate(glints[name][:count]):
            inner = fine and -2.05 < u < 2.05
            h.glint(f"{name}-front-glint-{i + 1}", "house", "S", front + (0.07 if inner else -0.01 if fine else 0.0), u, (floor + gap, head - gap), w if fine else round(w * 1.4, 2), 0.8)
    h.mat("skin")
    back = rect((-4.1, 4.1), (-0.35, 12.57))
    holes = [rect((-1.3, -0.3), (9.1, 11.2))] + ([] if sign else [rect((-3.12, -2.52), (10.5, 11.1))])
    seen = [c for c in courses(h) if c[0] > 9.2]
    h.clad("hill-wall", "house", "N", back, 9.0, holes, grooves(seen, -4.0, 4.0, holes, 0.1, True), D_, K_, D_ if sign else K_, floor3=K_ if sign else W_)
    h.mat("glass")
    if not sign:
        h.pane("window-wc", "house", "N", (-3.12, -2.52), (10.5, 11.1), (8.835, 8.89), 0.07, "frame", rim=9.0)
    h.pane("garden-door", "house", "N", (-1.3, -0.3), (9.1, 11.2), (8.835, 8.89), 0.0 if sign else gap or 0.08, "frame", rim=9.0)


def roof(h):
    """🏸️ The court in tone with its black lines, parapets, glass guard, lift overrun, heat pump, posts, net and the court door."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    h.mat("concrete")
    h.box("roof-court", "house", W_, (-4.1, 4.1), (11.7, 12.25), (-11.44, 8.6), views="p")
    h.box("parapet-south", "house", W_, (-4.1, 4.1), (12.25, 12.57), (-11.44, -11.1), views="")
    h.mat("coping")
    ring = [(-4.5, -11.5), (4.5, -11.5), (4.5, 7.14), (4.1, 7.14), (4.1, -11.1), (-4.1, -11.1), (-4.1, 8.6), (4.1, 8.6), (4.1, 8.24), (4.5, 8.24), (4.5, 9.0), (-4.5, 9.0)]
    h.prism("coping", "house", W_, "top", ring if not sign else rect((-4.5, 4.5), (-11.5, 9.0)), (12.57, 12.6), [] if not sign else [rect((-4.1, 4.1), (-11.1, 8.6))])
    if not sign:
        h.mat("sports-floor")
        h.face("court-floor", "house", L_, "T", 12.25, rect((-4.1, 4.1), (-11.1, 5.1)), t=0.004)
        h.mat("skin")
        h.box("lift-overrun", "house", D_, (-0.08, 1.9), (12.25, 12.85), (5.26, 7.31))
        h.mat("unit")
        h.box("heat-pump", "house", D_, (-4.0, -2.9), (12.25, 13.15), (8.0, 8.45))
        h.mat("safety-glass")
        h.prism("roof-guard", "house", L_, "top", [(4.13, 7.14), (4.13, -11.13), (-4.13, -11.13), (-4.13, 8.63), (4.13, 8.63), (4.13, 8.59), (-4.09, 8.59), (-4.09, -11.09), (4.09, -11.09), (4.09, 7.14)], (12.6, 13.3), role="glazing")
    if fine or mid:
        h.mat("skin")
        h.face("shade-lift-overrun", "house", K_, "E", 1.9, rect((5.26, 7.31), (12.25, 12.85)), d2=False)
        h.mat("unit")
        h.face("heat-pump-grille", "house", K_, "S", 8.0, rect((-3.85, -3.05), (12.4, 13.0)))
        h.mat("safety-glass")
        h.box("roof-gate", "house", L_, (4.09, 4.13), (12.27, 13.3), (7.16, 8.22), role="glazing", flags=("sheet",))
    h.mat("line-paint")
    line = 0.06 if fine else 0.09 if mid else 0.15 if far else 0.3
    h.face("court-line-outline", "house", K_, "T", 12.254, rect((-3.05, 3.05), (-9.7, 3.7)), [rect((-3.05 + line, 3.05 - line), (-9.7 + line, 3.7 - line))])
    if not sign:
        for name, z in (("south", -4.98), ("north", -1.02)):
            h.face(f"court-line-service-{name}", "house", K_, "T", 12.254, rect((-3.05 + line, 3.05 - line), (z - line / 2, z + line / 2)))
    if sign:
        h.face("court-line-centre", "house", K_, "T", 12.254, rect((-0.15, 0.15), (-9.4, 3.4)))
        h.face("court-line-net", "house", K_, "T", 12.254, rect((-2.75, 2.75), (-3.15, -2.85)), bias=0.002)
    else:
        h.face("court-line-centre-south", "house", K_, "T", 12.254, rect((-line / 2, line / 2), (-9.7 + line, -4.98 - line / 2)))
        h.face("court-line-centre-north", "house", K_, "T", 12.254, rect((-line / 2, line / 2), (-1.02 + line / 2, 3.7 - line)))
    if fine:
        for name, x in (("west", -2.59), ("east", 2.59)):
            for i, z in enumerate(((-9.64, -5.01), (-4.95, -1.05), (-0.99, 3.64))):
                h.face(f"court-line-singles-{name}-{i + 1}", "house", K_, "T", 12.254, rect((x - 0.03, x + 0.03), z))
    if not sign:
        h.mat("steel")
        h.box("badminton-post-west", "house", K_, (-3.085, -3.015), (12.25, 13.8), (-3.035, -2.965), role="detail")
        h.box("badminton-post-east", "house", K_, (3.015, 3.085), (12.25, 13.8), (-3.035, -2.965), role="detail")
        h.mat("emerald-steel")
        h.box("court-door-post-west", "house", K_, (-0.57, -0.5), (12.25, 14.42), (5.07, 5.13), role="detail")
        h.box("court-door-post-east", "house", K_, (0.5, 0.57), (12.25, 14.42), (5.07, 5.13), role="detail")
        h.box("court-door-head", "house", K_, (-0.5, 0.5), (14.35, 14.42), (5.07, 5.13), role="detail")
    if not sign:
        h.mat("net")
        tape, cord, half, cords, levels = ((13.76, 13.8), 0.012, 0.02, (-2.7, -2.4, -2.1, -1.8, -1.5, -1.2, -0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9, 1.2, 1.5, 1.8, 2.1, 2.4, 2.7), (13.28, 13.52)) if fine else ((13.74, 13.8), 0.02, 0.03, (-2.4, -1.8, -1.2, -0.6, 0.0, 0.6, 1.2, 1.8, 2.4), (13.4,)) if mid else ((13.72, 13.8), 0.04, 0.045, (-2.0, -1.0, 0.0, 1.0, 2.0), ())
        h.box("badminton-net-tape", "house", K_, (-3.015, 3.015), tape, (round(-3.0 - half, 3), round(-3.0 + half, 3)), role="detail", views="ep")
        h.box("badminton-net-foot", "house", K_, (-3.015, 3.015), (13.04, round(13.04 + cord, 3)), (round(-3.0 - cord / 2, 3), round(-3.0 + cord / 2, 3)), role="detail", views="e")
        for i, x in enumerate(cords):
            h.box(f"badminton-net-cord-{i + 1}", "house", K_, (round(x - cord / 2, 3), round(x + cord / 2, 3)), (round(13.04 + cord, 3), tape[0]), (round(-3.0 - cord / 2, 3), round(-3.0 + cord / 2, 3)), role="detail", views="e")
        for i, y in enumerate(levels):
            h.box(f"badminton-net-level-{i + 1}", "house", K_, (-3.015, 3.015), (round(y - cord / 2, 3), round(y + cord / 2, 3)), (round(-3.0 - cord / 2, 3), round(-3.0 + cord / 2, 3)), role="detail", views="e")


def crown(r, n):
    """🌈️ One line of the court fence typed (x, y): plumb from the parapet to 13.20 m, then a half circle of radius `r` in `n` steps."""
    turn = [(round(-r * math.cos(math.pi * i / n), 4), round(13.2 + r * math.sin(math.pi * i / n), 4)) for i in range(n + 1)]
    return [(-r, 12.6)] + turn + [(r, 12.6)]


def tunnel(h):
    """🌈️ Seven equal arches of 140 mm in one black stroke each, the net between them as thin hoops, strands and gable grids, one toned vault at the coarse scales."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    n = 20 if fine else 16 if mid else 12 if far else 10
    line = crown(4.3, n)
    last = len(line) - 1
    h.mat("emerald-steel")
    for i, z in enumerate((-11.1, -5.7, -0.3, 5.1) if sign else (-11.1, -8.4, -5.7, -3.0, -0.3, 2.4, 5.1)):
        h.tube(f"court-pipe-{i + 1}", "house", K_, [(x, y, z) for x, y in line], 0.07, {**({"elevation": [(0, last)]} if i == 0 else {}), "plan": [(0, last)]})
        h.flat("front", f"court-pipe-{i + 1}", "house", K_, 4.42, [rect((z - 0.07, z + 0.07), (12.6, 17.57))], "body")
    h.mat("net")
    if fine or mid:
        thread = 0.011 if fine else 0.016
        ring = crown(4.27, n)
        for i, z in enumerate((-10.2, -9.3, -7.5, -6.6, -4.8, -3.9, -2.1, -1.2, 0.6, 1.5, 3.3, 4.2) if fine else (-9.75, -7.05, -4.35, -1.65, 1.05, 3.75)):
            h.tube(f"court-net-hoop-{i + 1}", "house", K_, [(x, y, z) for x, y in ring], thread, {"plan": [(0, last)]}, role="detail")
            h.flat("front", f"court-net-hoop-{i + 1}", "house", K_, 4.27, [rect((z - thread, z + thread), (12.6, 17.47))], "detail")
        for i, a in enumerate((8, 26, 44, 62, 90, 118, 136, 154, 172) if fine else (20, 55, 90, 125, 160)):
            x, y = round(-4.27 * math.cos(math.radians(a)), 3), round(13.2 + 4.27 * math.sin(math.radians(a)), 3)
            h.pipe(f"court-net-strand-{i + 1}", "house", K_, [(x, y, -11.1), (x, y, 5.1)], thread, role="detail", views="fp" if x >= -0.01 else "p")
        height = lambda x: round(13.2 + math.sqrt(4.27 ** 2 - x * x) - 0.02, 3)
        reach = lambda y: 4.27 if y <= 13.2 else round(math.sqrt(4.27 ** 2 - (y - 13.2) ** 2) - 0.02, 3)
        for i, x in enumerate((-3.6, -2.7, -1.8, -0.9, 0.0, 0.9, 1.8, 2.7, 3.6) if fine else (-2.7, -0.9, 0.9, 2.7)):
            h.pipe(f"court-net-south-upright-{i + 1}", "house", K_, [(x, 12.25, -11.1), (x, height(x), -11.1)], thread, role="detail", views="e")
            h.pipe(f"court-net-north-upright-{i + 1}", "house", K_, [(x, 14.42 if x == 0.0 else 12.25, 5.1), (x, height(x), 5.1)], thread, role="detail", views="")
        for i, y in enumerate((13.2, 14.0, 14.8, 15.6, 16.4) if fine else (13.6, 15.2)):
            r = reach(y)
            h.pipe(f"court-net-south-level-{i + 1}", "house", K_, [(-r, y, -11.1), (r, y, -11.1)], thread, role="detail", views="e")
            if fine and y > 14.5:
                h.pipe(f"court-net-north-level-{i + 1}", "house", K_, [(-r, y, 5.1), (r, y, 5.1)], thread, role="detail", views="")
        return
    leaf = 0.01 if far else 0.03
    skin, lining = crown(4.26, n), crown(4.22 if far else 4.16, n)[::-1]
    h.prism("court-net-vault", "house", L_, "side", skin + lining, (-11.1, 5.1), role="texture", views="", flags=("sheet",))
    for name, z in (("south", -11.1), ("north", 5.1)):
        h.prism(f"court-net-gable-{name}", "house", L_, "side", skin, (round(z - leaf, 2), round(z + leaf, 2)), role="texture", views="", flags=("sheet",))
    h.flat("elevation", "court-net-gable-south", "house", L_, 11.1, [skin], "body")
    h.flat("front", "court-net-vault", "house", L_, 4.26, [rect((-11.1, 5.1), (12.6, 17.46))], "body")


def veranda(h):
    """🪵️ The white larch deck on its posts between glass, with tapered board strokes."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    h.mat("larch")
    h.box("veranda-deck", "house", W_, (-4.5, 4.5), (8.84, 9.04), (9.0, 14.1))
    posts = []
    if fine:
        posts = [(-4.38, 10.7, 7.68), (-2.2, 10.7, 7.68), (0.0, 10.7, 7.68), (2.2, 10.7, 7.68), (4.38, 10.7, 7.68), (-4.38, 12.4, 8.36), (-2.2, 12.4, 8.36), (0.0, 12.4, 8.36), (2.2, 12.4, 8.36), (4.38, 12.4, 8.36)]
    if mid:
        posts = [(-4.38, 10.7, 7.68), (0.0, 10.7, 7.68), (4.38, 10.7, 7.68), (-4.38, 12.4, 8.36), (0.0, 12.4, 8.36), (4.38, 12.4, 8.36)]
    if far:
        posts = [(-4.3, 10.7, 7.68), (0.0, 10.7, 7.68), (4.3, 10.7, 7.68)]
    r = 0.1 if far else 0.06
    for i, (x, z, ground) in enumerate(posts):
        h.box(f"veranda-post-{i + 1}", "house", W_, (round(x - r, 2), round(x + r, 2)), (ground, 8.84), (round(z - r, 2), round(z + r, 2)), role="detail")
    if not sign:
        h.mat("safety-glass")
        h.box("veranda-railing-west", "house", L_, (-4.46, -4.39), (9.04, 10.04), (9.0, 12.7), role="glazing", flags=("sheet",))
        h.box("veranda-railing-east", "house", L_, (4.39, 4.46), (9.04, 10.04), (9.0, 12.7), role="glazing", flags=("sheet",))
    h.mat("larch")
    if fine:
        for i, (a, b, w) in enumerate((((-4.2, 9.6), (-1.9, 9.62), 0.03), ((0.6, 10.05), (3.9, 10.07), 0.035), ((-3.1, 11.1), (0.4, 11.12), 0.04), ((1.3, 11.85), (4.1, 11.87), 0.03), ((-4.3, 12.6), (-1.2, 12.62), 0.04), ((-0.6, 13.5), (2.6, 13.52), 0.035))):
            h.face(f"veranda-board-{i + 1}", "house", K_, "T", 9.04, K([a, ((a[0] + b[0]) / 2, a[1] + 0.015), b], w).points)
    if mid:
        for i, (a, b) in enumerate((((0.6, 10.05), (3.9, 10.08)), ((-3.1, 11.4), (0.4, 11.43)), ((-0.6, 13.2), (2.6, 13.23)))):
            h.face(f"veranda-board-{i + 1}", "house", K_, "T", 9.04, K([a, ((a[0] + b[0]) / 2, a[1] + 0.02), b], 0.06).points)


def court_stair(h):
    """🪜️ The steel stair to the court: black stringers, white treads, glass on both sides; at 1:500 six white steps beside one black stringer under a toned parapet."""
    fine, mid, far, sign = h.on("50"), h.on("100"), h.on("200"), h.on("500")
    h.mat("steel")
    stringer = [(13.1, 9.04), (13.1, 9.218), (8.24, 12.25), (7.14, 12.25), (7.14, 12.0), (8.24, 12.0), (12.75, 9.04)]
    if sign:
        h.prism("court-stair", "house", W_, "front", [(13.0, 9.04), (13.0, 9.58), (12.2, 9.58), (12.2, 10.12), (11.4, 10.12), (11.4, 10.65), (10.6, 10.65), (10.6, 11.18), (9.8, 11.18), (9.8, 11.72), (9.0, 11.72), (9.0, 12.25), (7.14, 12.25), (7.14, 12.0), (8.24, 12.0), (12.75, 9.04)], (4.5, 5.4))
        h.prism("court-stair-stringer-free", "house", K_, "front", stringer, (5.4, 5.5))
        h.mat("safety-glass")
        h.prism("court-stair-railing", "house", L_, "front", [(13.0, 9.218), (8.24, 12.25), (7.14, 12.25), (7.14, 13.25), (8.24, 13.25), (13.0, 10.218)], (5.5, 5.6), role="glazing", flags=("sheet",))
        return
    h.prism("court-stair-stringer-wall", "house", K_, "front", stringer, (4.5, 4.57))
    h.prism("court-stair-stringer-free", "house", K_, "front", stringer, (5.53, 5.6))
    h.box("court-stair-landing", "house", W_, (4.57, 5.53), (12.18, 12.25), (7.14, 8.22), role="detail")
    if fine:
        for i in range(17):
            h.box(f"court-stair-tread-{i + 1}", "house", W_, (4.57, 5.53), (round(9.15 + 0.178 * i, 3), round(9.22 + 0.178 * i, 3)), (round(12.7 - 0.28 * i, 2), round(13.0 - 0.28 * i, 2)), role="detail")
    if mid:
        for i in range(9):
            h.box(f"court-stair-tread-{i + 1}", "house", W_, (4.57, 5.53), (round(9.15 + 0.356 * i, 3), round(9.22 + 0.356 * i, 3)), (round(12.7 - 0.56 * i, 2), round(13.0 - 0.56 * i, 2)), role="detail")
    if far:
        for i in range(6):
            h.box(f"court-stair-tread-{i + 1}", "house", W_, (4.57, 5.53), (round(9.15 + 0.534 * i, 3), round(9.25 + 0.534 * i, 3)), (round(12.6 - 0.84 * i, 2), round(13.0 - 0.84 * i, 2)), role="detail")
    h.mat("safety-glass")
    h.prism("court-stair-railing", "house", L_, "front", [(13.0, 9.218), (8.24, 12.25), (7.14, 12.25), (7.14, 13.25), (8.24, 13.25), (13.0, 10.218)], (5.56, 5.6), role="glazing", flags=("sheet",))
    h.prism("court-stair-railing-deck", "house", L_, "front", [(13.0, 9.218), (9.0, 11.766), (9.0, 12.766), (13.0, 10.218)], (4.5, 4.54), role="glazing", flags=("sheet",))
    h.box("court-stair-railing-end", "house", L_, (4.57, 5.53), (12.25, 13.25), (7.14, 7.18), role="glazing", flags=("sheet",))


def build(h):
    """🏠️ The whole house at the scale of `h`, far parts first."""
    site(h)
    forecourt(h)
    flanks(h)
    storeys(h)
    roof(h)
    tunnel(h)
    veranda(h)
    court_stair(h)
    h.trim("e", "garden-door*", "window-wc*")


draw, model = sheet(build, SLUG)
