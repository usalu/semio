"""🪑️ Manga café chair at 1:100, 1:200 and 1:500, drawn and modelled by hand: the tube frame turns into black pen strokes, the timber keeps the screentone, and at 1:500 the chair is a black sign with a white back."""

SCALES = ["100", "200", "500"]
NOTES = text("Drawn by hand for the manga style on the rig of the café chair.", "Von Hand für den Manga-Stil auf dem Rig des Caféstuhls gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga café chair at 9 mm: the steel tubes are solid black pen strokes (a white tube of 0.3 mm would close up under its contour), the timber is 20 % screentone, each slat carries a black lower band, the apron is spot black.",
            "Der Manga-Caféstuhl mit 9 mm: die Stahlrohre sind schwarze Federstriche (ein weißes Rohr von 0,3 mm liefe unter seiner Kontur zu), das Holz ist 20-%-Rasterfolie, jede Rückenleiste trägt ein schwarzes unteres Band, die Zarge ist Flächenschwarz.",
        ),
        "proportions": text("Height 0.878 m, depth 0.487 m, width 0.44 m, seat at 0.47 m with its rake and the reclined back as measured.", "Höhe 0,878 m, Tiefe 0,487 m, Breite 0,44 m, Sitz auf 0,47 m mit seiner Neigung und die geneigte Lehne wie gemessen."),
        "simplified": text("Legs and posts are four-point strokes at true width, the front legs stand straight in the front view; one grain stroke on the upper slat and one on the seat stand for the timber.", "Beine und Pfosten sind Vierpunkt-Striche in wahrer Breite, die Vorderbeine stehen in der Vorderansicht gerade; je ein Maserungsstrich auf der oberen Leiste und auf dem Sitz stehen für das Holz."),
        "omitted": text("The white light side of the tubes, the seat shine, the lower slat in plan, glides, caps and screws.", "Die weiße Lichtseite der Rohre, der Sitzglanz, die untere Leiste im Grundriss, Gleiter, Kappen und Schrauben."),
    },
    "200": {
        "essence": text(
            "The chair at 4 mm: black strokes for legs and posts, one black band for seat board and apron, the upper slat as the white plane with a black lower band, and in plan the seat as the one 20 % tone plane with a black shadow edge.",
            "Der Stuhl mit 4 mm: schwarze Striche für Beine und Pfosten, ein schwarzes Band für Sitzbrett und Zarge, die obere Leiste als weiße Fläche mit schwarzem unterem Band, im Grundriss der Sitz als die eine 20-%-Tonfläche mit schwarzer Schattenkante.",
        ),
        "proportions": text("Height, depth, width, seat height and the lean of rear legs and back as measured.", "Höhe, Tiefe, Breite, Sitzhöhe und die Neigung von Hinterbeinen und Lehne wie gemessen."),
        "simplified": text("Seat board and apron are one band; the upper slat is flat; posts and slat are one black shape in plan.", "Sitzbrett und Zarge sind ein Band; die obere Leiste ist eben; Pfosten und Leiste sind im Grundriss eine schwarze Form."),
        "omitted": text("Stretchers (18 mm), the lower slat, grain, shine, glides and caps.", "Stege (18 mm), die untere Leiste, Maserung, Glanz, Gleiter und Kappen."),
    },
    "500": {
        "essence": text(
            "The chair sign at 1.8 mm: a black seat slab on black leg strokes with the back as the single white slab in the front view; in plan a white seat with a black shadow edge behind a black back.",
            "Das Stuhlzeichen mit 1,8 mm: eine schwarze Sitzplatte auf schwarzen Beinstrichen mit der Lehne als einziger weißer Platte in der Vorderansicht; im Grundriss ein weißer Sitz mit schwarzer Schattenkante vor einer schwarzen Lehne.",
        ),
        "proportions": text("Overall height, depth and width, the seat height and the lean of the back as measured; the strokes keep their true width.", "Gesamthöhe, Tiefe und Breite, die Sitzhöhe und die Neigung der Lehne wie gemessen; die Striche behalten ihre wahre Breite."),
        "simplified": text("Board and apron are one slab, slat and posts one back shape; no tone, the planes are too small for dots.", "Brett und Zarge sind eine Platte, Leiste und Pfosten eine Lehnenform; kein Raster, die Flächen sind zu klein für Punkte."),
        "omitted": text("Stretchers, lower slat, every inner line.", "Stege, untere Leiste, jede Binnenlinie."),
    },
}

VOLUME_DECISIONS = {
    "100": {
        "essence": text("The 1:100 drawing as a body: black square tubes, black apron and stretchers, a bevelled 20 % seat with a 50 % corner shade, two three-facet 20 % slats with a black lower band.", "Die Zeichnung 1:100 als Körper: schwarze Vierkantrohre, schwarze Zarge und Stege, ein gefaster 20-%-Sitz mit 50-%-Eckschatten, zwei dreiflächige 20-%-Leisten mit schwarzem unterem Band."),
        "proportions": text("All measures as drawn; shadow skins stand 4 mm proud.", "Alle Maße wie gezeichnet; die Schattenhäute stehen 4 mm vor."),
        "simplified": text("Every tube is a prism of its drawn side outline; the front legs stand straight.", "Jedes Rohr ist ein Prisma seiner gezeichneten Seitenkontur; die Vorderbeine stehen gerade."),
        "omitted": text("The grain plates, glides and caps.", "Die Maserungsplättchen, Gleiter und Kappen."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: six black tube strokes, a black apron under a 20 % seat board with a black shadow edge, one white slat with a black lower band.", "Die Zeichnung 1:200 als Körper: sechs schwarze Rohrstriche, eine schwarze Zarge unter einem 20-%-Sitzbrett mit schwarzer Schattenkante, eine weiße Leiste mit schwarzem unterem Band."),
        "proportions": text("All measures as drawn; tubes at true section; shadow skins 6 mm proud.", "Alle Maße wie gezeichnet; Rohre in wahrem Querschnitt; Schattenhäute 6 mm vorstehend."),
        "simplified": text("The slat is a flat board; the seat is a plain prism.", "Die Leiste ist ein ebenes Brett; der Sitz ein einfaches Prisma."),
        "omitted": text("Stretchers and the lower slat.", "Stege und die untere Leiste."),
    },
    "500": {
        "essence": text("The chair sign as a body: a white seat slab and a white back slab on six black true-size tube strokes; the ink hull draws them black from the side.", "Das Stuhlzeichen als Körper: eine weiße Sitzplatte und eine weiße Lehnenplatte auf sechs schwarzen Rohrstrichen in wahrer Größe; die Tuschehülle zeichnet sie von der Seite schwarz."),
        "proportions": text("All measures as drawn; the seat slab is 69 mm thick (board and apron).", "Alle Maße wie gezeichnet; die Sitzplatte ist 69 mm stark (Brett und Zarge)."),
        "simplified": text("Eight solids; slabs are plain prisms.", "Acht Körper; die Platten sind einfache Prismen."),
        "omitted": text("Stretchers, lower slat and every shadow skin.", "Stege, untere Leiste und jede Schattenhaut."),
    },
}

REAR = [(-0.012, 0), (0.012, 0), (0.078, 0.447), (0.046, 0.447)]
POST = [(0.046, 0.44), (0.078, 0.44), (0.014, 0.878), (-0.012, 0.875)]
FRONT = [(0.446, 0), (0.468, 0), (0.455, 0.45), (0.425, 0.45)]
APRON = [(0.062, 0.412), (0.446, 0.424), (0.446, 0.456), (0.062, 0.446)]
BOARD = [(0.034, 0.447), (0.468, 0.461), (0.475, 0.468), (0.468, 0.481), (0.034, 0.468)]
BAND = [(0.034, 0.412), (0.446, 0.424), (0.468, 0.461), (0.475, 0.468), (0.468, 0.481), (0.034, 0.468)]


def draw(a, scale):
    a.el("rear-leg", "leg-rear", P(REAR), "black", z=2)
    a.el("front-leg", "leg-front", P(FRONT), "black", z=2)
    for side, s in (("l", 1), ("r", -1)):
        a.fr(f"back-post-{side}", "back", P([(s * 0.184, 0.47), (s * 0.212, 0.47), (s * 0.208, 0.878), (s * 0.188, 0.878)][:: s]), "black", z=1)
        a.fr(f"front-leg-{side}", "leg-front", P([(s * 0.196, 0), (s * 0.22, 0), (s * 0.22, 0.45), (s * 0.196, 0.45)][:: s]), "black", z=3)
    if scale == "100":
        a.el("stretcher", "stretcher", P([(0.022, 0.142), (0.458, 0.142), (0.458, 0.16), (0.025, 0.16)]), "black", z=1)
        a.el("back-post", "back", P(POST), "black", z=2)
        a.el("slat-top", "back", P([(0.04, 0.7), (0.068, 0.703), (0.04, 0.868), (0.014, 0.865)]), "tone-light", z=4)
        a.el("slat-low", "back", P([(0.057, 0.56), (0.085, 0.563), (0.076, 0.628), (0.049, 0.625)]), "tone-light", z=4)
        a.el("apron", "seat", P(APRON), "black", z=4)
        a.el("seat", "seat", P(BOARD), "tone-light", z=5)
        a.fr("slat-top", "back", G([(-0.22, 0.702), (0, 0.696, "s"), (0.22, 0.702), (0.22, 0.868), (0, 0.876, "s"), (-0.22, 0.868)]), "tone-light", z=5)
        a.fr("slat-top-shade", "back", G([(-0.22, 0.702), (0, 0.696, "s"), (0.22, 0.702), (0.22, 0.736), (0, 0.722, "s"), (-0.22, 0.72)]), "black", role="texture", z=6)
        a.fr("slat-top-grain", "back", K([(-0.16, 0.81), (-0.02, 0.82), (0.14, 0.808)], 0.02), "black", role="texture", z=6)
        a.fr("slat-low", "back", G([(-0.22, 0.562), (0, 0.557, "s"), (0.22, 0.562), (0.22, 0.626), (0, 0.631, "s"), (-0.22, 0.626)]), "tone-light", z=5)
        a.fr("slat-low-shade", "back", G([(-0.22, 0.562), (0, 0.557, "s"), (0.22, 0.562), (0.22, 0.584), (0, 0.577, "s"), (-0.22, 0.578)]), "black", role="texture", z=6)
        a.fr("apron", "seat", P([(-0.188, 0.414), (0.188, 0.414), (0.188, 0.452), (-0.188, 0.452)]), "black", z=2)
        a.fr("seat", "seat", P([(-0.22, 0.452), (0.22, 0.452), (0.22, 0.468), (0.208, 0.481), (-0.208, 0.481), (-0.22, 0.468)]), "tone-light", z=7)
        a.pl("seat", "seat", G([(0.036, -0.196), (0.06, -0.21, "s"), (0.44, -0.22), (0.468, -0.214, "s"), (0.475, -0.19), (0.475, 0.19), (0.468, 0.214, "s"), (0.44, 0.22), (0.06, 0.21, "s"), (0.036, 0.196)]), "tone-light", z=1)
        a.pl("seat-shade", "seat", G([(0.2, -0.2135), (0.44, -0.22), (0.468, -0.214, "s"), (0.475, -0.19), (0.475, 0.04), (0.435, -0.12, "s")]), "tone-dark", role="texture", z=2)
        a.pl("seat-grain", "seat", K([(0.1, 0.1), (0.24, 0.114), (0.4, 0.098)], 0.02), "black", role="texture", z=3)
        a.pl("slat-top", "back", G([(0.014, -0.22), (0.068, -0.22), (0.048, 0, "s"), (0.068, 0.22), (0.014, 0.22), (-0.006, 0, "s")]), "black", z=4)
        for side, s in (("l", 1), ("r", -1)):
            a.pl(f"post-{side}", "back", P([(-0.012, s * 0.212), (0.078, s * 0.212), (0.078, s * 0.184), (-0.012, s * 0.184)][:: s]), "black", z=5)
    elif scale == "200":
        a.el("back-post", "back", P(POST), "black", z=2)
        a.el("slat-top", "back", P([(0.04, 0.7), (0.068, 0.703), (0.04, 0.868), (0.014, 0.865)]), "black", z=4)
        a.el("seat", "seat", P(BAND), "black", z=5)
        a.fr("slat-top", "back", P([(-0.22, 0.7), (0.22, 0.7), (0.22, 0.87), (-0.22, 0.87)]), "white", z=5)
        a.fr("slat-top-shade", "back", P([(-0.22, 0.7), (0.22, 0.7), (0.22, 0.765), (-0.22, 0.745)]), "black", role="texture", z=6)
        a.fr("seat", "seat", P([(-0.188, 0.414), (0.188, 0.414), (0.188, 0.452), (0.22, 0.452), (0.22, 0.468), (0.208, 0.481), (-0.208, 0.481), (-0.22, 0.468), (-0.22, 0.452), (-0.188, 0.452)]), "black", z=7)
        a.pl("seat", "seat", P([(0.036, -0.2), (0.06, -0.22), (0.455, -0.22), (0.475, -0.2), (0.475, 0.2), (0.455, 0.22), (0.06, 0.22), (0.036, 0.2)]), "tone-light", z=1)
        a.pl("seat-shade", "seat", P([(0.036, -0.2), (0.06, -0.22), (0.455, -0.22), (0.475, -0.2), (0.475, 0.2), (0.42, 0.15), (0.42, -0.165), (0.08, -0.165)]), "black", role="texture", z=2)
        a.pl("back", "back", P([(-0.012, -0.22), (0.078, -0.22), (0.068, -0.184), (0.068, 0.184), (0.078, 0.22), (-0.012, 0.22)]), "black", z=4)
    else:
        a.el("back", "back", P([(0.046, 0.44), (0.078, 0.44), (0.068, 0.703), (0.04, 0.868), (0.014, 0.878), (-0.012, 0.875)]), "black", z=2)
        a.el("seat", "seat", P(BAND), "black", z=5)
        a.fr("back", "back", P([(-0.22, 0.7), (0.22, 0.7), (0.22, 0.87), (-0.22, 0.87)]), "white", z=5)
        a.fr("seat", "seat", P([(-0.22, 0.412), (0.22, 0.412), (0.22, 0.481), (-0.22, 0.481)]), "black", z=7)
        a.pl("seat", "seat", P([(0.034, -0.22), (0.475, -0.22), (0.475, 0.22), (0.034, 0.22)]), "white", z=1)
        a.pl("seat-shade", "seat", P([(0.034, -0.22), (0.475, -0.22), (0.475, 0.22), (0.39, 0.135), (0.39, -0.135), (0.12, -0.135)]), "black", role="texture", z=2)
        a.pl("back", "back", P([(-0.012, -0.22), (0.078, -0.22), (0.078, 0.22), (-0.012, 0.22)]), "black", z=4)


def model(m, scale):
    m.material = "steel-tube"
    for side, s in (("l", 1), ("r", -1)):
        a, b = (0.184, 0.212) if s > 0 else (-0.212, -0.184)
        m.ext(f"rear-leg-{side}", "leg-rear", "black", "side", REAR, a, b)
        m.ext(f"back-post-{side}", "back", "black", "side", POST, a, b)
        a, b = (0.196, 0.22) if s > 0 else (-0.22, -0.196)
        m.ext(f"front-leg-{side}", "leg-front", "black", "side", FRONT, a, b)
        if scale == "100":
            m.box(f"stretcher-{side}", "stretcher", "black", (0.24, 0.151, s * 0.2), (0.43, 0.018, 0.016))
    m.material = "beech-timber"
    if scale == "500":
        m.ext("seat", "seat", "white", "side", BAND, -0.22, 0.22)
        m.box("back", "back", "white", (0.041, 0.785, 0), (0.03, 0.17, 0.44), rot=[("z", 9)])
        return
    m.ext("apron", "seat", "black", "side", APRON, -0.188, 0.188)
    m.ext("seat", "seat", "tone-light", "side", BOARD, -0.22, 0.22)
    if scale == "100":
        slat = [(-0.22, 0), (-0.09, -0.02), (0.09, -0.02), (0.22, 0), (0.22, 0.026), (0.09, 0.006), (-0.09, 0.006), (-0.22, 0.026)]
        skin = [(-0.22, 0.026), (-0.09, 0.006), (0.09, 0.006), (0.22, 0.026), (0.22, 0.03), (0.09, 0.01), (-0.09, 0.01), (-0.22, 0.03)]
        m.ext("seat-shade", "seat", "tone-dark", "top", [(-0.22, 0.2), (-0.22, 0.468), (0.04, 0.468), (-0.12, 0.43)], 0.4664, 0.4704, rot=[("z", 1.72)], role="texture", flags=["texture"])
        m.ext("slat-top", "back", "tone-light", "top", slat, -0.083, 0.083, centre=(0.027, 0.785, 0), rot=[("z", 9)])
        m.ext("slat-top-shade", "back", "black", "top", skin, -0.083, -0.055, centre=(0.027, 0.785, 0), rot=[("z", 9)], role="texture", flags=["texture"])
        m.ext("slat-low", "back", "tone-light", "top", slat, -0.033, 0.033, centre=(0.053, 0.594, 0), rot=[("z", 7)])
        m.ext("slat-low-shade", "back", "black", "top", skin, -0.033, -0.012, centre=(0.053, 0.594, 0), rot=[("z", 7)], role="texture", flags=["texture"])
    else:
        m.ext("seat-shade-front", "seat", "black", "top", [(-0.22, 0.42), (0.22, 0.42), (0.22, 0.47), (-0.22, 0.47)], 0.4664, 0.4724, rot=[("z", 1.72)], role="texture", flags=["texture"])
        m.ext("seat-shade-side", "seat", "black", "top", [(-0.22, 0.08), (-0.165, 0.08), (-0.165, 0.42), (-0.22, 0.42)], 0.4664, 0.4724, rot=[("z", 1.72)], role="texture", flags=["texture"])
        m.box("slat-top", "back", "white", (0.041, 0.785, 0), (0.026, 0.166, 0.44), rot=[("z", 9)])
        m.box("slat-top-shade", "back", "black", (0.062, 0.73, 0), (0.008, 0.055, 0.44), rot=[("z", 9)], role="texture", flags=["texture"])
