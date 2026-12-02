"""🚗️ Manga city car at 1:100, 1:200 and 1:500, drawn and modelled by hand: a faceted white shell over a 20 % screentone lower body, black glass with one white diagonal glint, black arches and star wheels, down to a white wedge on a black base."""

SCALES = ["100", "200", "500"]
NOTES = text("Drawn by hand for the manga style on the rig of the city car.", "Von Hand für den Manga-Stil auf dem Rig des Stadtautos gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga city car at 39 mm: white upper body, 20 % screentone below the shoulder crease, faceted black wheel arches, black glass with one white diagonal glint per pane, black tyres with a white rim and a black five-point star.",
            "Das Manga-Stadtauto mit 39 mm: weißer Oberkörper, 20-%-Rasterfolie unter der Schulterkante, kantige schwarze Radläufe, schwarzes Glas mit einem weißen Diagonalglanz je Scheibe, schwarze Reifen mit weißer Felge und schwarzem Fünfzackstern.",
        ),
        "proportions": text("Length 3.91 m, height 1.50 m, body width 1.72 m and 1.90 m over the mirrors, wheelbase 2.45 m, tyre radius 0.30 m as measured.", "Länge 3,91 m, Höhe 1,50 m, Karosseriebreite 1,72 m und 1,90 m über die Spiegel, Radstand 2,45 m, Reifenradius 0,30 m wie gemessen."),
        "simplified": text("The arches are eight-sided black shapes on the body, the five blade spokes merge into one star, the crease is one tapered stroke, two door seams remain as thin lines.", "Die Radläufe sind achtseitige schwarze Formen auf der Karosserie, die fünf Klingenspeichen verschmelzen zu einem Stern, die Kante ist ein an- und abschwellender Strich, zwei Türfugen bleiben als dünne Linien."),
        "omitted": text("Second glints, lamp pupils, handle, fuel cap, shoulder stroke, tyre glints, spoiler, number plate and bonnet creases.", "Zweite Glanzstriche, Lampenpupillen, Griff, Tankdeckel, Schulterstrich, Reifenglanz, Spoiler, Kennzeichen und Haubenfalten."),
    },
    "200": {
        "essence": text(
            "The car at 20 mm: an all-straight faceted outline, one 20 % band below the crease, one black glass band whose white glint stands where the pillar is, six-sided black arches, black tyre discs with a white hub dot.",
            "Das Auto mit 20 mm: eine ganz gerade, kantige Kontur, ein 20-%-Band unter der Kante, ein schwarzes Glasband, dessen weißer Glanz dort steht, wo die Säule ist, sechsseitige schwarze Radläufe, schwarze Reifenscheiben mit weißem Nabenpunkt.",
        ),
        "proportions": text("Length, height, widths, wheelbase and tyre radius as measured.", "Länge, Höhe, Breiten, Radstand und Reifenradius wie gemessen."),
        "simplified": text("Side panes and pillar are one band; in plan the whole glasshouse is one black shape under the white roof.", "Seitenscheiben und Säule sind ein Band; im Grundriss ist das ganze Glashaus eine schwarze Form unter dem weißen Dach."),
        "omitted": text("Lamps, seams, sill, grille, crease stroke, rims and spokes.", "Leuchten, Fugen, Schweller, Grill, Kantenstrich, Felgen und Speichen."),
    },
    "500": {
        "essence": text(
            "The car sign at 8 mm: a white wedge with a black glass band on a spot-black base band and two black wheel discs; in plan a white body with a black shadow edge, white roof and bonnet around the black glass.",
            "Das Autozeichen mit 8 mm: ein weißer Keil mit schwarzem Glasband auf einem flächenschwarzen Sockelband und zwei schwarzen Radscheiben; im Grundriss eine weiße Karosserie mit schwarzer Schattenkante, weißem Dach und weißer Haube um das schwarze Glas.",
        ),
        "proportions": text("Length, height, widths and wheel positions as measured.", "Länge, Höhe, Breiten und Radpositionen wie gemessen."),
        "simplified": text("The shadow of the whole car is one black band below 0.42 m; there is no screentone, no plane is wide enough for the dots.", "Der Schatten des ganzen Autos ist ein schwarzes Band unter 0,42 m; es gibt kein Raster, keine Fläche ist breit genug für die Punkte."),
        "omitted": text("Arches, glints, hubs, intake and every inner line.", "Radläufe, Glanzstriche, Naben, Lufteinlass und jede Binnenlinie."),
    },
}

VOLUME_DECISIONS = {
    "100": {
        "essence": text("The 1:100 drawing as a body: three boxy lofts (20 % lower body, white upper body, white glasshouse), a black crease band, black sill, arches, intake and lamps, black glass plates with one white glint each, bonnet and hatch on their bones, wheels with white rim and black star.", "Die Zeichnung 1:100 als Körper: drei kantige Lofts (20-%-Unterkörper, weißer Oberkörper, weißes Glashaus), schwarzes Kantenband, schwarzer Schweller, Radläufe, Lufteinlass und Leuchten, schwarze Glasplatten mit je einem weißen Glanz, Haube und Heckklappe an ihren Knochen, Räder mit weißer Felge und schwarzem Stern."),
        "proportions": text("All measures as drawn; glass and arches stand 6 to 10 mm proud, glints 4 mm on the glass.", "Alle Maße wie gezeichnet; Glas und Radläufe stehen 6 bis 10 mm vor, Glanzstriche 4 mm auf dem Glas."),
        "simplified": text("The upper body has four sections, the glasshouse three; the star is one extruded outline turning with the wheel.", "Der Oberkörper hat vier Schnitte, das Glashaus drei; der Stern ist eine extrudierte Kontur, die sich mit dem Rad dreht."),
        "omitted": text("Seams, handles, grille, plate, pupils, second glints, spoiler and bonnet creases.", "Fugen, Griffe, Grill, Kennzeichen, Pupillen, zweite Glanzstriche, Spoiler und Haubenfalten."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: three lofts, six-sided black arches, one black glass plate per side with a white glint, windscreen with glint, hatch with its glass, bonnet, mirrors, black tyres with white hub discs.", "Die Zeichnung 1:200 als Körper: drei Lofts, sechsseitige schwarze Radläufe, je Seite eine schwarze Glasplatte mit weißem Glanz, Frontscheibe mit Glanz, Heckklappe mit Glas, Haube, Spiegel, schwarze Reifen mit weißen Nabenscheiben."),
        "proportions": text("All measures as drawn; glass and arches 12 mm proud, glints 8 mm on the glass.", "Alle Maße wie gezeichnet; Glas und Radläufe 12 mm vorstehend, Glanzstriche 8 mm auf dem Glas."),
        "simplified": text("Three sections per loft; hubs are flat discs.", "Drei Schnitte je Loft; Naben sind flache Scheiben."),
        "omitted": text("Crease band, sill, lamps, rims and spokes.", "Kantenband, Schweller, Leuchten, Felgen und Speichen."),
    },
    "500": {
        "essence": text("The car sign as a body: a white hull, a black base band, a black glasshouse frustum under a white roof cap, bonnet and hatch on their bones, black mirrors and four black tyres.", "Das Autozeichen als Körper: ein weißer Rumpf, ein schwarzes Sockelband, ein schwarzer Glashausstumpf unter einer weißen Dachkappe, Haube und Heckklappe an ihren Knochen, schwarze Spiegel und vier schwarze Reifen."),
        "proportions": text("All measures as drawn; the base band stands 20 mm proud.", "Alle Maße wie gezeichnet; das Sockelband steht 20 mm vor."),
        "simplified": text("Twelve solids; the glasshouse is glass all round, the pillars are left to the ink hull.", "Zwölf Körper; das Glashaus ist rundum Glas, die Säulen bleiben der Tuschehülle überlassen."),
        "omitted": text("Arches, glints, hubs, intake and lamps.", "Radläufe, Glanzstriche, Naben, Lufteinlass und Leuchten."),
    },
}

WHEELS = (("f", 1.15), ("r", -1.3))
HATCH = [(-1.53, 1.452), (-1.47, 1.43), (-1.875, 0.86), (-1.935, 0.82)]
BONNET = [(0.95, 0.975), (0.985, 1.0), (1.845, 0.83), (1.85, 0.79)]
BAND = [(-1.62, 1.0), (-1.38, 1.4), (0.3, 1.42), (0.78, 1.0)]
ARCH8 = [(-0.41, 0.2), (0.41, 0.2), (0.41, 0.42), (0.28, 0.62), (0.12, 0.7), (-0.12, 0.7), (-0.28, 0.62), (-0.41, 0.42)]
ARCH6 = [(-0.41, 0.2), (0.41, 0.2), (0.41, 0.42), (0.25, 0.64), (-0.25, 0.64), (-0.41, 0.42)]
STAR = [(0.0, 0.185), (-0.044, 0.061), (-0.176, 0.057), (-0.071, -0.023), (-0.109, -0.15), (0.0, -0.075), (0.109, -0.15), (0.071, -0.023), (0.176, 0.057), (0.044, 0.061)]
TILT = 16.8


def draw(a, scale):
    side = lambda points, s: [(x, s * y) for x, y in points][:: s]
    flip = lambda points, s: [(s * x, y) for x, y in points][:: s]
    if scale == "100":
        a.el("cast-shadow", "chassis", K([(-1.78, 0.015), (0, 0.017), (1.82, 0.015)], 0.03, peak=0.5), "black", role="ground", z=0)
        a.el("body", "chassis", G([(-1.87, 0.22), (-1.93, 0.25), (-1.955, 0.32), (-1.955, 0.6), (-1.935, 0.82), (-1.875, 0.86), (-1.47, 1.43), (-1.3, 1.492, "s"), (-0.5, 1.5, "s"), (0.15, 1.49, "s"), (0.38, 1.455), (0.95, 0.975), (1.85, 0.79), (1.93, 0.72, "s"), (1.955, 0.56), (1.955, 0.32), (1.93, 0.25), (1.88, 0.22)]), "white", z=3)
        a.el("lower-body", "chassis", G([(-1.87, 0.22), (-1.93, 0.25), (-1.955, 0.32), (-1.955, 0.6), (-0.6, 0.64, "s"), (1.0, 0.63, "s"), (1.955, 0.56), (1.955, 0.32), (1.93, 0.25), (1.88, 0.22)]), "tone-light", role="texture", z=4)
        a.el("crease", "chassis", K([(-1.95, 0.6), (-0.6, 0.64), (1.0, 0.63), (1.95, 0.56)], 0.024, peak=0.5), "black", role="texture", z=4.5)
        a.el("sill", "chassis", P([(0.74, 0.2), (0.74, 0.275), (-0.89, 0.275), (-0.89, 0.2)]), "black", role="detail", z=5)
        a.el("intake", "chassis", P([(1.72, 0.29), (1.955, 0.32), (1.955, 0.45), (1.76, 0.42)]), "black", role="detail", z=5)
        a.el("tail-lamp", "chassis", P([(-1.935, 0.82), (-1.875, 0.86), (-1.83, 0.79), (-1.85, 0.67), (-1.95, 0.65)]), "black", role="detail", z=5)
        a.el("head-lamp", "chassis", G([(1.6, 0.805), (1.85, 0.765), (1.925, 0.705, "s"), (1.895, 0.655), (1.66, 0.69)]), "white", role="detail", z=5)
        a.el("glass-rear", "chassis", P([(-1.62, 1.0), (-1.38, 1.4), (-0.42, 1.42), (-0.42, 1.0)]), "black", role="detail", z=5)
        a.el("glass-front", "chassis", P([(-0.3, 1.0), (-0.3, 1.42), (0.3, 1.42), (0.78, 1.0)]), "black", role="detail", z=5)
        a.el("glint-rear", "chassis", P([(-1.08, 1.0), (-0.9, 1.0), (-0.71, 1.4), (-0.89, 1.4)]), "white", role="texture", z=6)
        a.el("glint-front", "chassis", P([(-0.12, 1.0), (0.06, 1.0), (0.25, 1.41), (0.07, 1.41)]), "white", role="texture", z=6)
        a.el("seam-front", "chassis", G([(0.8, 0.985), (0.84, 0.62, "s"), (0.79, 0.28)], closed=False), "black", role="detail", z=6)
        a.el("seam-rear", "chassis", P([(-0.36, 1.0), (-0.36, 0.28)], closed=False), "black", role="detail", z=6)
        a.el("mirror", "chassis", G([(0.62, 1.0), (0.66, 1.07, "s"), (0.76, 1.085, "s"), (0.81, 1.01), (0.7, 0.965, "s")]), "black", z=9)
        a.el("hatch", "hatch", P(HATCH), "white", z=7)
        a.el("hatch-glass", "hatch", P([(-1.525, 1.425), (-1.486, 1.408), (-1.725, 1.075), (-1.763, 1.075)]), "black", role="texture", z=8)
        a.el("bonnet", "bonnet", P(BONNET), "white", z=7)
        for wheel, cx in WHEELS:
            a.el(f"arch-{wheel}", "chassis", P([(cx + x, y) for x, y in ARCH8]), "black", z=6)
            a.el(f"tyre-{wheel}", f"wheel-{wheel}", E(cx, 0.3, 0.3, 0.3), "black", z=10)
            a.el(f"rim-{wheel}", f"wheel-{wheel}", E(cx, 0.3, 0.195, 0.195), "white", role="detail", z=11)
            a.el(f"star-{wheel}", f"wheel-{wheel}", P([(cx + x, 0.3 + y) for x, y in STAR]), "black", role="texture", z=12)
        a.fr("cast-shadow", "chassis", K([(-0.84, 0.015), (0, 0.017), (0.9, 0.015)], 0.03, peak=0.5), "black", role="ground", z=0)
        for name, s in (("l", 1), ("r", -1)):
            a.fr(f"tyre-{name}", "wheel-f", P(flip([(0.63, 0), (0.86, 0), (0.86, 0.5), (0.63, 0.5)], s)), "black", z=1)
            a.fr(f"head-lamp-{name}", "chassis", P(flip([(0.48, 0.745), (0.82, 0.775), (0.845, 0.71), (0.78, 0.65), (0.53, 0.66)], s)), "white", role="detail", z=5)
            a.fr(f"mirror-{name}", "chassis", P(flip([(0.8, 1.0), (0.84, 1.09), (0.95, 1.09), (0.95, 1.03), (0.9, 0.985)], s)), "black", z=8)
        a.fr("body", "chassis", G([(-0.86, 0.3), (-0.84, 0.22, "s"), (-0.6, 0.2), (0.6, 0.2), (0.84, 0.22, "s"), (0.86, 0.3), (0.86, 0.72), (0.83, 0.9, "s"), (0.78, 0.98), (-0.78, 0.98), (-0.83, 0.9, "s"), (-0.86, 0.72)]), "white", z=2)
        a.fr("lower-body", "chassis", G([(-0.86, 0.3), (-0.84, 0.22, "s"), (-0.6, 0.2), (0.6, 0.2), (0.84, 0.22, "s"), (0.86, 0.3), (0.86, 0.57), (0, 0.6, "s"), (-0.86, 0.57)]), "tone-light", role="texture", z=3)
        a.fr("intake", "chassis", P([(-0.52, 0.27), (0.52, 0.27), (0.45, 0.42), (-0.45, 0.42)]), "black", role="detail", z=4)
        a.fr("grille", "chassis", P([(-0.38, 0.635), (0.38, 0.635), (0.35, 0.7), (-0.35, 0.7)]), "black", role="detail", z=4)
        a.fr("bonnet", "bonnet", G([(-0.8, 0.79), (0, 0.815, "s"), (0.8, 0.79), (0.78, 0.98), (-0.78, 0.98)]), "white", z=5)
        a.fr("glasshouse", "chassis", G([(-0.78, 0.98), (0.78, 0.98), (0.64, 1.44), (0.57, 1.49, "s"), (0, 1.5, "s"), (-0.57, 1.49, "s"), (-0.64, 1.44)]), "white", z=6)
        a.fr("windscreen", "chassis", P([(-0.7, 1.0), (0.7, 1.0), (0.58, 1.42), (-0.58, 1.42)]), "black", role="detail", z=7)
        a.fr("glint", "chassis", P([(-0.42, 1.0), (-0.2, 1.0), (-0.01, 1.42), (-0.23, 1.42)]), "white", role="texture", z=8)
        a.pl("body", "chassis", G([(-1.955, -0.7), (-1.92, -0.82, "s"), (-1.75, -0.86), (1.6, -0.86), (1.87, -0.78, "s"), (1.955, -0.5, "s"), (1.955, 0.5, "s"), (1.87, 0.78, "s"), (1.6, 0.86), (-1.75, 0.86), (-1.92, 0.82, "s"), (-1.955, 0.7)]), "tone-light", z=1)
        a.pl("body-shade", "chassis", G([(-1.75, -0.86), (1.6, -0.86), (1.87, -0.78, "s"), (1.955, -0.5, "s"), (1.955, -0.3), (1.91, -0.56, "s"), (1.6, -0.805), (-1.75, -0.805)]), "black", role="texture", z=2)
        for name, s in (("l", 1), ("r", -1)):
            a.pl(f"glass-{name}", "chassis", P(side([(-1.56, 0.7), (-1.4, 0.58), (0.36, 0.6), (0.86, 0.72)], s)), "black", role="detail", z=2)
            a.pl(f"mirror-{name}", "chassis", P(side([(0.66, 0.84), (0.8, 0.84), (0.83, 0.95), (0.7, 0.95)], s)), "black", z=2)
        a.pl("windscreen", "chassis", G([(0.36, -0.6), (0.95, -0.76), (1.0, 0, "s"), (0.95, 0.76), (0.36, 0.6), (0.42, 0, "s")]), "black", role="detail", z=3)
        a.pl("glint", "chassis", P([(0.44, 0.32), (0.95, 0.54), (0.97, 0.34), (0.445, 0.12)]), "white", role="texture", z=4)
        a.pl("bonnet", "bonnet", G([(0.95, -0.76), (1.6, -0.78, "s"), (1.85, -0.6, "s"), (1.89, 0, "s"), (1.85, 0.6, "s"), (1.6, 0.78, "s"), (0.95, 0.76), (1.0, 0, "s")]), "white", z=5)
        a.pl("roof", "chassis", G([(-1.47, -0.58), (0.36, -0.6), (0.42, 0, "s"), (0.36, 0.6), (-1.47, 0.58), (-1.5, 0, "s")]), "white", z=5)
        a.pl("hatch-glass", "hatch", G([(-1.47, -0.58), (-1.5, 0, "s"), (-1.47, 0.58), (-1.76, 0.7), (-1.8, 0, "s"), (-1.76, -0.7)]), "black", z=3)
        a.pl("hatch", "hatch", G([(-1.76, -0.7), (-1.8, 0, "s"), (-1.76, 0.7), (-1.89, 0.76), (-1.935, 0, "s"), (-1.89, -0.76)]), "white", z=3)
        return
    lean = scale == "500"
    hull = [(-1.89, 0.2), (-1.95, 0.3), (-1.95, 0.6), (-1.93, 0.82), (-1.87, 0.86), (-1.47, 1.43), (-1.3, 1.5), (0.15, 1.5), (0.38, 1.455), (0.95, 0.975), (1.85, 0.79), (1.93, 0.72), (1.95, 0.56), (1.95, 0.3), (1.9, 0.2)]
    a.el("body", "chassis", P(hull), "white", z=3)
    if lean:
        a.el("base", "chassis", P([(-1.89, 0.2), (-1.95, 0.3), (-1.95, 0.42), (1.95, 0.42), (1.95, 0.3), (1.9, 0.2)]), "black", role="texture", z=4)
    else:
        a.el("lower-body", "chassis", P([(-1.89, 0.2), (-1.95, 0.3), (-1.95, 0.6), (1.95, 0.56), (1.95, 0.3), (1.9, 0.2)]), "tone-light", role="texture", z=4)
    a.el("glass", "chassis", P(BAND), "black", role="detail", z=5)
    a.el("mirror", "chassis", P([(0.62, 1.0), (0.66, 1.08), (0.78, 1.08), (0.81, 1.0), (0.7, 0.96)]), "black", z=9)
    a.el("hatch", "hatch", P([(-1.53, 1.452), (-1.47, 1.43), (-1.87, 0.86), (-1.93, 0.82)]), "white", z=7)
    a.el("bonnet", "bonnet", P(BONNET), "white", z=7)
    for wheel, cx in WHEELS:
        a.el(f"tyre-{wheel}", f"wheel-{wheel}", E(cx, 0.3, 0.3, 0.3), "black", z=10)
    front = [(-0.86, 0.3), (-0.82, 0.2), (0.82, 0.2), (0.86, 0.3), (0.86, 0.72), (0.78, 0.98), (-0.78, 0.98), (-0.86, 0.72)]
    cabin = [(-0.78, 0.98), (0.78, 0.98), (0.64, 1.44), (0.56, 1.5), (-0.56, 1.5), (-0.64, 1.44)]
    for name, s in (("l", 1), ("r", -1)):
        a.fr(f"tyre-{name}", "wheel-f", P(flip([(0.63, 0), (0.86, 0), (0.86, 0.5), (0.63, 0.5)], s)), "black", z=1)
        a.fr(f"mirror-{name}", "chassis", P(flip([(0.8, 1.0), (0.84, 1.09), (0.95, 1.09), (0.95, 1.02), (0.9, 0.985)], s)), "black", z=8)
        a.pl(f"mirror-{name}", "chassis", P(side([(0.66, 0.84), (0.8, 0.84), (0.83, 0.95), (0.7, 0.95)], s)), "black", z=2)
    a.fr("body", "chassis", P(front), "white", z=2)
    a.fr("bonnet", "bonnet", P([(-0.8, 0.79), (0.8, 0.79), (0.78, 0.98), (-0.78, 0.98)]), "white", z=5)
    a.fr("glasshouse", "chassis", P(cabin), "white", z=6)
    a.fr("windscreen", "chassis", P([(-0.7, 1.0), (0.7, 1.0), (0.58, 1.42), (-0.58, 1.42)]), "black", role="detail", z=7)
    a.pl("body", "chassis", P([(-1.95, -0.7), (-1.9, -0.84), (-1.75, -0.86), (1.6, -0.86), (1.86, -0.78), (1.95, -0.5), (1.95, 0.5), (1.86, 0.78), (1.6, 0.86), (-1.75, 0.86), (-1.9, 0.84), (-1.95, 0.7)]), "white" if lean else "tone-light", z=1)
    a.pl("body-shade", "chassis", P([(-1.75, -0.86), (1.6, -0.86), (1.86, -0.78), (1.95, -0.5), (1.95, -0.2), (1.88, -0.55), (1.6, -0.76), (-1.75, -0.76)]), "black", role="texture", z=2)
    a.pl("glass", "chassis", P([(-1.78, -0.72), (0.86, -0.74), (1.0, -0.4), (1.0, 0.4), (0.86, 0.74), (-1.78, 0.72)]), "black", role="detail", z=3)
    a.pl("roof", "chassis", P([(-1.47, -0.58), (0.36, -0.6), (0.42, 0), (0.36, 0.6), (-1.47, 0.58), (-1.5, 0)]), "white", z=5)
    a.pl("bonnet", "bonnet", P([(0.98, -0.76), (1.6, -0.78), (1.84, -0.6), (1.89, 0), (1.84, 0.6), (1.6, 0.78), (0.98, 0.76), (1.02, 0)]), "white", z=5)
    a.pl("hatch", "hatch", P([(-1.78, -0.72), (-1.82, 0), (-1.78, 0.72), (-1.9, 0.76), (-1.94, 0), (-1.9, -0.76)]), "white", z=4)
    if lean:
        a.fr("base", "chassis", P([(-0.86, 0.3), (-0.82, 0.2), (0.82, 0.2), (0.86, 0.3), (0.86, 0.42), (-0.86, 0.42)]), "black", role="texture", z=3)
        return
    a.el("glint", "chassis", P([(-0.5, 1.0), (-0.26, 1.0), (-0.06, 1.41), (-0.3, 1.41)]), "white", role="texture", z=6)
    for wheel, cx in WHEELS:
        a.el(f"arch-{wheel}", "chassis", P([(cx + x, y) for x, y in ARCH6]), "black", z=6)
        a.el(f"hub-{wheel}", f"wheel-{wheel}", E(cx, 0.3, 0.09, 0.09), "white", role="detail", z=11)
    a.fr("lower-body", "chassis", P([(-0.86, 0.3), (-0.82, 0.2), (0.82, 0.2), (0.86, 0.3), (0.86, 0.58), (-0.86, 0.58)]), "tone-light", role="texture", z=3)
    a.fr("intake", "chassis", P([(-0.5, 0.27), (0.5, 0.27), (0.44, 0.42), (-0.44, 0.42)]), "black", role="detail", z=4)
    a.fr("glint", "chassis", P([(-0.4, 1.0), (-0.16, 1.0), (0.03, 1.42), (-0.21, 1.42)]), "white", role="texture", z=8)
    a.pl("glint", "chassis", P([(0.46, 0.3), (0.93, 0.5), (0.95, 0.3), (0.47, 0.1)]), "white", role="texture", z=6)


def model(m, scale):
    proud = {"100": 0.006, "200": 0.012, "500": 0.02}[scale]
    half = 1.955 if scale == "100" else 1.95
    top = 1.5 if scale == "100" else 1.498
    m.material = "paint"
    if scale == "500":
        m.loft("body", "chassis", "white", "y", [(0, 0.2, 0, 1.87, 0.82), (0, 0.3, 0, half, 0.86), (0, 0.72, 0, half, 0.86), (-0.04, 0.8, 0, 1.89, 0.85), (-0.425, 0.975, 0, 1.375, 0.78)], exponent=8)
        m.loft("base", "chassis", "black", "y", [(0, 0.2, 0, 1.87, 0.84), (0, 0.3, 0, half, 0.88), (0, 0.42, 0, half, 0.88)], exponent=8, role="texture", flags=["texture"])
        m.loft("glasshouse", "chassis", "black", "y", [(-0.43, 0.975, 0, 1.375, 0.78), (-0.535, 1.43, 0, 0.935, 0.645)], exponent=16, role="glazing", material="glass")
        m.loft("roof", "chassis", "white", "y", [(-0.535, 1.43, 0, 0.935, 0.645), (-0.6, 1.5, 0, 0.72, 0.5)], exponent=16)
    else:
        m.loft("lower-body", "chassis", "tone-light", "y", [(0, 0.2, 0, 1.87, 0.83), (0, 0.3, 0, half, 0.86), (0, 0.62, 0, half, 0.86)], exponent=8)
        if scale == "100":
            m.loft("crease", "chassis", "black", "y", [(0, 0.6, 0, half + 0.005, 0.865), (0, 0.625, 0, half + 0.005, 0.865)], exponent=8, role="texture", flags=["texture"])
            m.loft("upper-body", "chassis", "white", "y", [(0, 0.6, 0, half, 0.86), (-0.01, 0.72, 0, 1.936, 0.86), (-0.042, 0.79, 0, 1.893, 0.85), (-0.425, 0.975, 0, 1.375, 0.78)], exponent=8)
        else:
            m.loft("upper-body", "chassis", "white", "y", [(0, 0.6, 0, half, 0.86), (-0.03, 0.79, 0, 1.89, 0.85), (-0.425, 0.975, 0, 1.375, 0.78)], exponent=8)
        m.loft("glasshouse", "chassis", "white", "y", [(-0.43, 0.97, 0, 1.375, 0.78), (-0.535, 1.43, 0, 0.935, 0.645), (-0.6, top, 0, 0.72, 0.5)], exponent=16)
        m.material = "plastic-trim"
        arch = ARCH8 if scale == "100" else ARCH6
        for name, cx in WHEELS:
            m.ext(f"arch-{name}", "chassis", "black", "side", [(cx + x, y) for x, y in arch], -0.86 - proud, 0.86 + proud)
        m.box("intake", "chassis", "black", (half - 0.045, 0.355, 0), (0.096, 0.15, 1.0), role="detail")
        if scale == "100":
            m.box("sill", "chassis", "black", (-0.075, 0.2375, 0), (1.63, 0.075, 1.73))
    for side, s in (("l", 1), ("r", -1)):
        m.material = "plastic-trim"
        mirror = m.ext("mirror-l", "chassis", "black", "side", [(0.62, 1.0), (0.66, 1.08), (0.78, 1.08), (0.81, 1.0), (0.7, 0.96)], 0.8, 0.95) if s > 0 else m.mirror(mirror, "mirror-r", "chassis")
        if scale == "500":
            continue
        if scale == "100":
            tail = m.ext("tail-lamp-l", "chassis", "black", "top", [(0.45, -1.8), (0.7, -1.7), (0.84, -1.7), (0.8, -1.86), (0.66, -1.94), (0.45, -1.953)], 0.65, 0.83, role="detail") if s > 0 else m.mirror(tail, "tail-lamp-r", "chassis")
            head = m.ext("head-lamp-l", "chassis", "white", "top", [(0.4, 1.8), (0.4, 1.936), (0.62, 1.92), (0.78, 1.83), (0.82, 1.7), (0.7, 1.7)], 0.665, 0.765, role="detail") if s > 0 else m.mirror(head, "head-lamp-r", "chassis")
        m.material = "glass"
        pane = lambda id, points, a, b, swatch, role: m.ext(id, "chassis", swatch, "side", [(x, y - 0.975) for x, y in points], a, b, centre=(0, 0.975, 0.78), rot=[("x", -TILT)], role=role)
        if scale == "100":
            rear = pane("glass-rear-l", [(-1.62, 1.0), (-1.38, 1.4), (-0.42, 1.42), (-0.42, 1.0)], -0.03, proud, "black", "glazing") if s > 0 else m.mirror(rear, "glass-rear-r", "chassis")
            front = pane("glass-front-l", [(-0.3, 1.0), (-0.3, 1.42), (0.3, 1.42), (0.78, 1.0)], -0.03, proud, "black", "glazing") if s > 0 else m.mirror(front, "glass-front-r", "chassis")
            g1 = pane("glint-rear-l", [(-1.08, 1.0), (-0.9, 1.0), (-0.71, 1.4), (-0.89, 1.4)], 0, proud + 0.004, "white", "texture") if s > 0 else m.mirror(g1, "glint-rear-r", "chassis")
            g2 = pane("glint-front-l", [(-0.12, 1.0), (0.06, 1.0), (0.25, 1.41), (0.07, 1.41)], 0, proud + 0.004, "white", "texture") if s > 0 else m.mirror(g2, "glint-front-r", "chassis")
        else:
            band = pane("glass-l", BAND, -0.03, proud, "black", "glazing") if s > 0 else m.mirror(band, "glass-r", "chassis")
            g1 = pane("glint-l", [(-0.5, 1.0), (-0.26, 1.0), (-0.06, 1.41), (-0.3, 1.41)], 0, proud + 0.008, "white", "texture") if s > 0 else m.mirror(g1, "glint-r", "chassis")
    m.material = "paint"
    m.ext("hatch", "hatch", "white", "front", [(0, -0.8), (0, 0.8), (0.7, 0.62), (0.7, -0.62)], -0.03, 0.02, centre=(-1.875, 0.86, 0), rot=[("z", -35.7)])
    m.ext("bonnet", "bonnet", "white", "top", [(-0.76, 0), (-0.76, 0.62), (-0.56, 0.86), (0, 0.91), (0.56, 0.86), (0.76, 0.62), (0.76, 0)], -0.01, 0.02, centre=(0.95, 0.975, 0), rot=[("z", -11.5)])
    if scale != "500":
        glint = proud + (0.004 if scale == "100" else 0.008)
        m.ext("hatch-glass", "hatch", "black", "front", [(0.3, -0.7), (0.3, 0.7), (0.66, 0.6), (0.66, -0.6)], -0.03 - proud, -0.02, centre=(-1.875, 0.86, 0), rot=[("z", -35.7)], role="glazing", material="glass")
        m.ext("windscreen", "chassis", "black", "front", [(0.04, -0.72), (0.04, 0.72), (0.66, 0.6), (0.66, -0.6)], -0.03, proud, centre=(0.95, 0.975, 0), rot=[("z", 49.8)], role="glazing", material="glass")
        m.ext("windscreen-glint", "chassis", "white", "front", [(0.04, -0.42), (0.04, -0.2), (0.66, -0.01), (0.66, -0.23)], 0, glint, centre=(0.95, 0.975, 0), rot=[("z", 49.8)], role="texture", material="glass")
    for name, cx in WHEELS:
        bone = f"wheel-{name}"
        for side, s in (("l", 1), ("r", -1)):
            tyre = m.rev(f"tyre-{name}-l", bone, "black", (cx, 0.3, 0), (0, 0, 1), [(0.66, 0), (0.66, 0.28), (0.68, 0.3), (0.855, 0.3), (0.875, 0.28), (0.875, 0)], material="rubber") if s > 0 else m.mirror(tyre, f"tyre-{name}-r", bone)
            if scale == "100":
                rim = m.rev(f"rim-{name}-l", bone, "white", (cx, 0.3, 0), (0, 0, 1), [(0.87, 0), (0.87, 0.195), (0.881, 0.195), (0.881, 0)], role="detail", material="alloy") if s > 0 else m.mirror(rim, f"rim-{name}-r", bone)
                a, b = (0.879, 0.889) if s > 0 else (-0.889, -0.879)
                m.ext(f"star-{name}-{side}", bone, "black", "side", [(cx + x, 0.3 + y) for x, y in STAR], a, b, role="texture", material="alloy")
            elif scale == "200":
                hub = m.rev(f"hub-{name}-l", bone, "white", (cx, 0.3, 0), (0, 0, 1), [(0.87, 0), (0.87, 0.09), (0.889, 0.09), (0.889, 0)], role="detail", material="alloy") if s > 0 else m.mirror(hub, f"hub-{name}-r", bone)
