"""🚗 Goofy city car at 1:100, 1:200 and 1:500: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 city-car.py [100 200 500]
"""
import sys

from board import Figure, text

SLUG = "🚜️vehicles/city-car"
PAINT, GLASS, RUBBER, ALLOY, TRIM = "paint", "glass", "rubber", "alloy", "plastic-trim"
SIDES = (("l", 1), ("r", -1))
AXLES = (("f", 1.15), ("r", -1.3))


def mirrored(points):
    """A plan or front outline typed for one half (first to last point on the axis) closed over the other half."""
    return points + [(x, -y) for x, y in reversed(points[1:-1])]


def toy():
    f = Figure(SLUG, 100)
    f.stack("body", "chassis", "cherry", PAINT, "x", [(-1.945, 0.63, 0.07, 0.14), (-1.9, 0.63, 0.2, 0.42), (-1.75, 0.635, 0.345, 0.73), (-1.3, 0.625, 0.39, 0.89), (0.0, 0.605, 0.385, 0.93), (1.2, 0.595, 0.365, 0.9), (1.7, 0.57, 0.29, 0.75), (1.9, 0.555, 0.16, 0.4), (1.945, 0.555, 0.06, 0.14)], exponent=2.6)
    f.stack("cabin", "chassis", "cherry", PAINT, "y", [(0.86, -0.395, 1.41, 0.8), (1.1, -0.41, 1.31, 0.74), (1.3, -0.47, 1.05, 0.66), (1.42, -0.465, 0.78, 0.56), (1.485, -0.46, 0.43, 0.32), (1.5, -0.46, 0.19, 0.14)], exponent=2.4)
    f.blob("e", "body", "chassis", "cherry", [(1.93, 0.5), (1.92, 0.68), (1.8, 0.85), (1.4, 0.95), (1.0, 1.0), (0.6, 1.32), (0.0, 1.49), (-0.8, 1.49), (-1.35, 1.38), (-1.75, 1.04), (-1.9, 0.8), (-1.93, 0.55), (-1.84, 0.34), (-1.3, 0.25), (0.0, 0.22), (1.3, 0.25), (1.8, 0.33)])
    f.blob("f", "body", "chassis", "cherry", [(0.93, 0.6), (0.88, 0.9), (0.7, 1.1), (0.58, 1.4), (0.0, 1.5), (-0.58, 1.4), (-0.7, 1.1), (-0.88, 0.9), (-0.93, 0.6), (-0.78, 0.27), (0.0, 0.22), (0.78, 0.27)])
    f.blob("p", "body", "chassis", "cherry", mirrored([(1.95, 0.0), (1.8, 0.68), (1.0, 0.92), (-1.0, 0.92), (-1.82, 0.68), (-1.95, 0.0)]))
    f.ball("windscreen", "chassis", "sky", GLASS, (0.633, 0.921, 0), (0.55, 0.4, 0.33), role="glazing", axes=((0, 0, 1), (0.862, -0.507, 0)))
    for s, m in SIDES:
        f.ball("window-front-" + s, "chassis", "sky", GLASS, (0.19, 1.108, m * 0.474), (0.48, 0.31, 0.22), role="glazing", axes=((0.959, -0.158, m * -0.232), (0, m * 0.8266, -0.5623)))
        f.ball("window-rear-" + s, "chassis", "sky", GLASS, (-0.88, 1.134, m * 0.525), (0.6, 0.31, 0.22), role="glazing", axes=((0.986, 0.067, m * 0.156), (0, m * 0.9198, -0.393)))
    f.blob("e", "window-front", "chassis", "sky", [(0.72, 1.06), (0.5, 1.25), (0.2, 1.38), (-0.08, 1.39), (-0.16, 1.2), (-0.1, 1.04), (0.3, 1.0)], role="glazing")
    f.blob("e", "window-rear", "chassis", "sky", [(-0.38, 1.05), (-0.42, 1.3), (-0.6, 1.39), (-0.95, 1.36), (-1.3, 1.2), (-1.38, 1.06), (-0.9, 1.0)], role="glazing")
    f.blob("f", "windscreen", "chassis", "sky", [(0.58, 1.08), (0.5, 1.36), (0.0, 1.42), (-0.5, 1.36), (-0.58, 1.08), (0.0, 1.04)], role="glazing")
    f.blob("p", "glass", "chassis", "sky", mirrored([(0.74, 0.0), (0.55, 0.6), (-0.4, 0.71), (-1.3, 0.55), (-1.47, 0.0)]), k=0.2, role="glazing")
    f.blob("p", "roof", "chassis", "cherry", mirrored([(0.18, 0.0), (0.05, 0.52), (-0.5, 0.58), (-0.98, 0.5), (-1.05, 0.0)]), k=0.2)
    f.pad("bonnet", "bonnet", "cherry", PAINT, [(0.02, -0.005, 0.025, 0.2), (0.12, -0.005, 0.06, 0.5), (0.28, -0.005, 0.085, 0.65), (0.46, -0.005, 0.09, 0.68), (0.64, -0.005, 0.085, 0.65), (0.8, -0.005, 0.06, 0.5), (0.9, -0.005, 0.025, 0.2)])
    f.pad("hatch", "hatch", "cherry", PAINT, [(0.02, 0.08, 0.025, 0.16), (0.1, 0.08, 0.06, 0.4), (0.24, 0.08, 0.085, 0.53), (0.4, 0.08, 0.09, 0.56), (0.56, 0.08, 0.085, 0.53), (0.7, 0.08, 0.06, 0.4), (0.78, 0.08, 0.025, 0.16)])
    f.own_ball("hatch-window", "hatch", "sky", GLASS, [0.3, 0.05, 0], [0.16, 0.085, 0.42], role="glazing")
    for s, m in SIDES:
        f.orb("headlight-" + s, "chassis", "sunflower", GLASS, (1.72, 0.66, m * 0.58), (0.15, 0.16, 0.16), views="f")
        f.ell("p", "headlight-" + s, "chassis", "sunflower", 1.8, m * 0.58, 0.1, 0.16)
        f.ball("pupil-" + s, "chassis", "ink", GLASS, (1.856, 0.645, m * 0.555), (0.024, 0.065, 0.04), role="detail", turn=((0.0, 1.0, 0.0), m * -12))
        f.ell("f", "pupil-" + s, "chassis", "ink", m * 0.55, 0.64, 0.04, 0.065, role="detail")
        f.ball("taillight-" + s, "chassis", "sunflower", GLASS, (-1.83, 0.66, m * 0.46), (0.09, 0.1, 0.13))
        f.orb("mirror-" + s, "chassis", "cherry", PAINT, (0.62, 0.96, m * 0.84), (0.1, 0.1, 0.13), role="detail", views="fp")
    f.ell("e", "headlight", "chassis", "sunflower", 1.8, 0.64, 0.1, 0.13, rot=-12)
    f.ell("e", "taillight", "chassis", "sunflower", -1.88, 0.66, 0.05, 0.1)
    f.ell("e", "mirror", "chassis", "cherry", 0.62, 0.96, 0.1, 0.1, role="detail")
    f.path("grin", "chassis", "ink", TRIM, [(1.885, 0.6, -0.3, 0.014, 0.014), (1.915, 0.545, -0.17, 0.028, 0.036), (1.93, 0.52, 0.0, 0.032, 0.04), (1.915, 0.545, 0.17, 0.028, 0.036), (1.885, 0.6, 0.3, 0.014, 0.014)], role="detail")
    f.blob("f", "grin", "chassis", "ink", [(-0.3, 0.6), (0.0, 0.545), (0.3, 0.6), (0.16, 0.49), (0.0, 0.47), (-0.16, 0.49)], role="detail")
    f.path("bumper-front", "chassis", "cream", TRIM, [(1.45, 0.366, -0.85, 0.05, 0.05), (1.58, 0.373, -0.8, 0.09, 0.09), (1.8, 0.392, -0.5, 0.09, 0.09), (1.86, 0.4, 0.0, 0.09, 0.09), (1.8, 0.392, 0.5, 0.09, 0.09), (1.58, 0.373, 0.8, 0.09, 0.09), (1.45, 0.366, 0.85, 0.05, 0.05)])
    f.path("bumper-rear", "chassis", "cream", TRIM, [(-1.5, 0.366, -0.85, 0.05, 0.05), (-1.63, 0.373, -0.79, 0.09, 0.09), (-1.81, 0.392, -0.48, 0.09, 0.09), (-1.86, 0.4, 0.0, 0.09, 0.09), (-1.81, 0.392, 0.48, 0.09, 0.09), (-1.63, 0.373, 0.79, 0.09, 0.09), (-1.5, 0.366, 0.85, 0.05, 0.05)])
    f.cap("e", "bumper-front", "chassis", "cream", (1.5, 0.37), (1.87, 0.4), 0.09)
    f.cap("e", "bumper-rear", "chassis", "cream", (-1.87, 0.4), (-1.56, 0.37), 0.09)
    f.cap("f", "bumper-front", "chassis", "cream", (-0.76, 0.38), (0.76, 0.38), 0.09)
    tyre = [(-0.13, 0), (-0.13, 0.24), (-0.09, 0.355), (0, 0.3928), (0.09, 0.355), (0.13, 0.24), (0.13, 0)]
    for a, x in AXLES:
        f.ell("e", "tyre-" + a, "axle-" + a, "ink", x, 0.31, 0.39, 0.31)
        f.ell("e", "hub-" + a, "wheel-" + a, "sunflower", x, 0.3, 0.17, 0.17)
        for s, m in SIDES:
            f.lathe("tyre-%s-%s" % (a, s), "axle-" + a, "ink", RUBBER, (x, 0.3 + 0.0091 / 0.795, m * 0.84), (0, 0, m), tyre, scale=[1, 0.795, 1])
            f.ball("hub-%s-%s" % (a, s), "wheel-" + a, "sunflower", ALLOY, (x, 0.3, m * 0.95), (0.17, 0.17, 0.055))
            f.cap("f", "tyre-%s-%s" % (a, s), "axle-" + a, "ink", (m * 0.84, 0.13), (m * 0.84, 0.49), 0.13)
            f.cap("p", "tyre-%s-%s" % (a, s), "axle-" + a, "ink", (x - 0.26, m * 0.84), (x + 0.26, m * 0.84), 0.13)
    tyres = ["tyre-%s-%s" % (a, s) for a in "rf" for s in "lr"]
    f.paint("e", "body", "window-front", "window-rear", "mirror", "bonnet", "hatch", "headlight", "taillight", "bumper-front", "bumper-rear", "tyre-f", "hub-f", "tyre-r", "hub-r")
    f.paint("f", *tyres, "hatch", "body", "mirror-l", "mirror-r", "windscreen", "bonnet", "headlight-l", "pupil-l", "headlight-r", "pupil-r", "grin", "bumper-front")
    f.paint("p", *tyres, "body", "mirror-l", "mirror-r", "headlight-l", "headlight-r", "glass", "roof", "bonnet", "hatch")
    f.write({
        "essence": text("The toy car: a red jelly bean with a bubble cabin on four black doughnuts that still looks at you and grins.", "Das Spielzeugauto: eine rote Geleebohne mit Blasenkabine auf vier schwarzen Krapfen, die einen immer noch ansieht und grinst."),
        "proportions": text("Length 3.9 m, width 1.86 m and height 1.5 m as at 1:50; pupils and grin are a little fatter (0.08 m by 0.13 m, 0.07 m) so they stay ink marks beside the 0.4 mm contour; the mirrors sit as 0.2 m ears on the shoulders.", "Länge 3,9 m, Breite 1,86 m und Höhe 1,5 m wie bei 1:50; Pupillen und Grinsen sind etwas dicker (0,08 m mal 0,13 m, 0,07 m), damit sie neben der 0,4-mm-Kontur Tuschezeichen bleiben; die Spiegel sitzen als 0,2-m-Ohren auf den Schultern."),
        "simplified": text("Body outlines of ten to seventeen points; bonnet and hatch are lens pads on their bones, one loft each for the three views, so they open in every view; the hubcaps have no nuts; the mirror stalks are merged into the mirrors.", "Karosserieumrisse aus zehn bis siebzehn Punkten; Motorhaube und Heckklappe sind Linsenpolster an ihren Knochen, je ein Loft für die drei Ansichten, sie öffnen sich also in jeder Ansicht; die Radkappen haben keine Muttern; die Spiegelstiele sind in den Spiegeln aufgegangen."),
        "omitted": text("Door handles, wheel nuts, hinge knob, mirror stalks, door seams, wipers, number plate, grille, tread and exhaust.", "Türgriffe, Radmuttern, Scharnierknubbel, Spiegelstiele, Türfugen, Wischer, Kennzeichen, Kühlergrill, Profil und Auspuff.")}, {
        "essence": text("A red jelly bean with a bubble cabin on four black doughnuts that looks at you and grins.", "Eine rote Geleebohne mit Blasenkabine auf vier schwarzen Krapfen, die einen ansieht und grinst."),
        "proportions": text("Body 3.89 m by 1.86 m, dome to 1.5 m, tyres 0.78 m by 0.62 m ovals 0.26 m fat, headlights 0.32 m balls, hubcaps 0.34 m buttons.", "Karosserie 3,89 m mal 1,86 m, Kuppel bis 1,5 m, Reifen Ovale von 0,78 m mal 0,62 m und 0,26 m dick, Scheinwerfer 0,32-m-Kugeln, Radkappen 0,34-m-Knöpfe."),
        "simplified": text("Body of nine and dome of six sections; the five glass bubbles and the hatch bubble as at 1:50; bumpers and grin are hoses of seven and five sections; a hubcap is one flat ball.", "Karosserie aus neun und Kuppel aus sechs Schnitten; die fünf Glasblasen und die Klappenblase wie bei 1:50; Stoßstangen und Grinsen sind Schläuche aus sieben und fünf Schnitten; eine Radkappe ist eine flache Kugel."),
        "omitted": text("Door handles, wheel nuts, hinge knob, mirror stalks, wheel arches, seams and the interior.", "Türgriffe, Radmuttern, Scharnierknubbel, Spiegelstiele, Radhäuser, Fugen und der Innenraum.")})


def pictogram():
    f = Figure(SLUG, 200)
    f.stack("body", "chassis", "cherry", PAINT, "x", [(-1.945, 0.63, 0.08, 0.18), (-1.86, 0.63, 0.27, 0.58), (-1.5, 0.63, 0.385, 0.86), (0.0, 0.605, 0.385, 0.93), (1.4, 0.59, 0.35, 0.88), (1.86, 0.56, 0.2, 0.52), (1.945, 0.555, 0.07, 0.18)], exponent=2.6)
    f.stack("cabin", "chassis", "cherry", PAINT, "y", [(0.86, -0.395, 1.41, 0.8), (1.15, -0.42, 1.25, 0.72), (1.36, -0.47, 0.93, 0.62), (1.47, -0.46, 0.5, 0.37), (1.5, -0.46, 0.2, 0.15)], exponent=2.4)
    f.blob("e", "body", "chassis", "cherry", [(1.93, 0.5), (1.92, 0.68), (1.78, 0.86), (1.0, 1.0), (0.5, 1.36), (-0.4, 1.5), (-1.3, 1.4), (-1.76, 1.02), (-1.91, 0.76), (-1.92, 0.5), (-1.8, 0.31), (0.0, 0.22), (1.8, 0.31)])
    f.blob("f", "body", "chassis", "cherry", [(0.93, 0.6), (0.86, 0.94), (0.6, 1.38), (0.0, 1.5), (-0.6, 1.38), (-0.86, 0.94), (-0.93, 0.6), (-0.76, 0.26), (0.0, 0.22), (0.76, 0.26)])
    f.blob("p", "body", "chassis", "cherry", mirrored([(1.95, 0.0), (1.82, 0.62), (1.2, 0.91), (-1.2, 0.91), (-1.84, 0.62), (-1.95, 0.0)]))
    f.ball("windscreen", "chassis", "sky", GLASS, (0.633, 0.921, 0), (0.55, 0.4, 0.33), role="glazing", axes=((0, 0, 1), (0.862, -0.507, 0)))
    for s, m in SIDES:
        f.ball("window-" + s, "chassis", "sky", GLASS, (-0.36, 1.12, m * 0.5), (1.02, 0.3, 0.26), role="glazing", axes=((1, 0, 0), (0, m * 0.88, -0.475)))
    f.blob("e", "window", "chassis", "sky", [(0.66, 1.07), (0.3, 1.31), (-0.3, 1.4), (-0.9, 1.37), (-1.3, 1.2), (-1.36, 1.06), (-0.3, 1.0)], role="glazing")
    f.blob("f", "windscreen", "chassis", "sky", [(0.58, 1.08), (0.5, 1.36), (0.0, 1.42), (-0.5, 1.36), (-0.58, 1.08), (0.0, 1.04)], role="glazing")
    f.blob("p", "glass", "chassis", "sky", mirrored([(0.74, 0.0), (0.5, 0.62), (-0.4, 0.71), (-1.3, 0.55), (-1.47, 0.0)]), k=0.2, role="glazing")
    f.ell("p", "roof", "chassis", "cherry", -0.44, 0.0, 0.6, 0.5)
    f.pad("bonnet", "bonnet", "cherry", PAINT, [(0.02, -0.005, 0.03, 0.22), (0.18, -0.005, 0.075, 0.58), (0.46, -0.005, 0.095, 0.68), (0.74, -0.005, 0.075, 0.58), (0.9, -0.005, 0.03, 0.22)])
    f.pad("hatch", "hatch", "cherry", PAINT, [(0.02, 0.08, 0.03, 0.18), (0.16, 0.08, 0.075, 0.47), (0.4, 0.08, 0.095, 0.56), (0.64, 0.08, 0.075, 0.47), (0.78, 0.08, 0.03, 0.18)])
    for s, m in SIDES:
        f.orb("headlight-" + s, "chassis", "sunflower", GLASS, (1.72, 0.66, m * 0.58), (0.16, 0.17, 0.17), views="f")
        f.ell("p", "headlight-" + s, "chassis", "sunflower", 1.8, m * 0.58, 0.1, 0.17)
        f.ball("pupil-" + s, "chassis", "ink", GLASS, (1.865, 0.645, m * 0.555), (0.026, 0.075, 0.05), role="detail", turn=((0.0, 1.0, 0.0), m * -12))
        f.ell("f", "pupil-" + s, "chassis", "ink", m * 0.55, 0.64, 0.05, 0.075, role="detail")
    f.ell("e", "headlight", "chassis", "sunflower", 1.8, 0.65, 0.1, 0.14, rot=-12)
    f.path("bumper-front", "chassis", "cream", TRIM, [(1.48, 0.37, -0.84, 0.055, 0.055), (1.72, 0.385, -0.64, 0.095, 0.095), (1.855, 0.4, 0.0, 0.095, 0.095), (1.72, 0.385, 0.64, 0.095, 0.095), (1.48, 0.37, 0.84, 0.055, 0.055)])
    f.path("bumper-rear", "chassis", "cream", TRIM, [(-1.52, 0.37, -0.84, 0.055, 0.055), (-1.74, 0.385, -0.62, 0.095, 0.095), (-1.855, 0.4, 0.0, 0.095, 0.095), (-1.74, 0.385, 0.62, 0.095, 0.095), (-1.52, 0.37, 0.84, 0.055, 0.055)])
    f.cap("e", "bumper-front", "chassis", "cream", (1.52, 0.372), (1.86, 0.4), 0.095)
    f.cap("e", "bumper-rear", "chassis", "cream", (-1.86, 0.4), (-1.56, 0.372), 0.095)
    f.cap("f", "bumper-front", "chassis", "cream", (-0.75, 0.385), (0.75, 0.385), 0.095)
    for a, x in AXLES:
        f.ell("e", "tyre-" + a, "axle-" + a, "ink", x, 0.31, 0.39, 0.31)
        f.ell("e", "hub-" + a, "wheel-" + a, "sunflower", x, 0.3, 0.18, 0.18)
        for s, m in SIDES:
            f.orb("tyre-%s-%s" % (a, s), "axle-" + a, "ink", RUBBER, (x, 0.31, m * 0.84), (0.39, 0.31, 0.14), views="fp")
            f.ball("hub-%s-%s" % (a, s), "wheel-" + a, "sunflower", ALLOY, (x, 0.3, m * 0.94), (0.18, 0.18, 0.05))
    tyres = ["tyre-%s-%s" % (a, s) for a in "rf" for s in "lr"]
    f.paint("e", "body", "window", "bonnet", "hatch", "headlight", "bumper-front", "bumper-rear", "tyre-f", "hub-f", "tyre-r", "hub-r")
    f.paint("f", *tyres, "hatch", "body", "windscreen", "bonnet", "headlight-l", "pupil-l", "headlight-r", "pupil-r", "bumper-front")
    f.paint("p", *tyres, "body", "headlight-l", "headlight-r", "glass", "roof", "bonnet", "hatch")
    f.write({
        "essence": text("The car pictogram: red bean, one blue bubble, two eyes, four black doughnuts.", "Das Auto-Piktogramm: rote Bohne, eine blaue Blase, zwei Augen, vier schwarze Krapfen."),
        "proportions": text("Length, width and height stay; the headlights are 0.34 m and the pupils 0.1 m by 0.15 m (swollen by a third) so the car still looks at you at 20 mm length; the bumpers are 0.19 m sausages.", "Länge, Breite und Höhe bleiben; die Scheinwerfer messen 0,34 m und die Pupillen 0,1 m mal 0,15 m (um ein Drittel geschwollen), damit das Auto bei 20 mm Länge noch schaut; die Stoßstangen sind 0,19-m-Würste."),
        "simplified": text("The two side windows of a side are one bubble; body outlines of ten to thirteen points; the roof in plan is an ellipse; tyres are ellipses in every view.", "Die beiden Seitenfenster einer Seite sind eine Blase; Karosserieumrisse aus zehn bis dreizehn Punkten; das Dach im Grundriss ist eine Ellipse; die Reifen sind in jeder Ansicht Ellipsen."),
        "omitted": text("Grin, mirrors, taillights, handles, wheel nuts, hatch window and everything below 0.06 m.", "Grinsen, Spiegel, Rücklichter, Griffe, Radmuttern, Klappenfenster und alles unter 0,06 m.")}, {
        "essence": text("A bean, a dome, three glass bubbles, two eyes and four doughnuts.", "Eine Bohne, eine Kuppel, drei Glasblasen, zwei Augen und vier Krapfen."),
        "proportions": text("Body of seven and dome of five sections; tyres are 0.78 m by 0.62 m ellipsoids 0.28 m fat; headlights 0.34 m.", "Karosserie aus sieben und Kuppel aus fünf Schnitten; die Reifen sind Ellipsoide von 0,78 m mal 0,62 m und 0,28 m dick; Scheinwerfer 0,34 m."),
        "simplified": text("One side bubble per side instead of two; tyres are ellipsoids instead of turned doughnuts; bumpers are hoses of five sections.", "Eine Seitenblase je Seite statt zwei; die Reifen sind Ellipsoide statt gedrehter Krapfen; die Stoßstangen sind Schläuche aus fünf Schnitten."),
        "omitted": text("Grin, mirrors, taillights, handles, wheel nuts and the hatch window.", "Grinsen, Spiegel, Rücklichter, Griffe, Radmuttern und das Klappenfenster.")})


def confetti():
    f = Figure(SLUG, 500)
    f.stack("body", "chassis", "cherry", PAINT, "x", [(-1.945, 0.62, 0.1, 0.25), (-1.7, 0.63, 0.36, 0.78), (0.0, 0.605, 0.385, 0.93), (1.6, 0.58, 0.33, 0.82), (1.945, 0.56, 0.1, 0.25)], exponent=2.6)
    f.blob("e", "body", "chassis", "cherry", [(1.95, 0.56), (1.6, 0.91), (0.0, 0.99), (-1.7, 0.99), (-1.95, 0.62), (-1.7, 0.27), (0.0, 0.22), (1.6, 0.25)])
    f.blob("f", "body", "chassis", "cherry", [(0.93, 0.6), (0.8, 0.9), (0.0, 0.99), (-0.8, 0.9), (-0.93, 0.6), (-0.8, 0.3), (0.0, 0.22), (0.8, 0.3)])
    f.blob("p", "body", "chassis", "cherry", mirrored([(1.95, 0.0), (1.9, 0.3), (1.6, 0.82), (0.0, 0.93), (-1.7, 0.78), (-1.92, 0.3), (-1.95, 0.0)]), k=0.14)
    f.orb("glass", "chassis", "sky", GLASS, (-0.42, 0.95, 0), (1.36, 0.55, 0.78), role="glazing")
    f.orb("roof", "chassis", "cherry", PAINT, (-0.42, 1.36, 0), (0.95, 0.145, 0.55))
    f.pad("bonnet", "bonnet", "cherry", PAINT, [(0.03, -0.01, 0.04, 0.24), (0.2, -0.01, 0.085, 0.58), (0.46, -0.01, 0.1, 0.66), (0.72, -0.01, 0.085, 0.58), (0.89, -0.01, 0.04, 0.24)])
    f.pad("hatch", "hatch", "cherry", PAINT, [(0.03, 0.08, 0.04, 0.2), (0.17, 0.08, 0.085, 0.46), (0.4, 0.08, 0.1, 0.54), (0.63, 0.08, 0.085, 0.46), (0.77, 0.08, 0.04, 0.2)])
    for s, m in SIDES:
        f.orb("headlight-" + s, "chassis", "sunflower", GLASS, (1.72, 0.66, m * 0.5), (0.17, 0.17, 0.17), views="fp")
    f.ell("e", "headlight", "chassis", "sunflower", 1.72, 0.66, 0.17, 0.17)
    for a, x in AXLES:
        f.ell("e", "tyre-" + a, "axle-" + a, "ink", x, 0.31, 0.39, 0.31)
        f.ell("e", "hub-" + a, "wheel-" + a, "sunflower", x, 0.3, 0.18, 0.18)
        for s, m in SIDES:
            f.orb("tyre-%s-%s" % (a, s), "axle-" + a, "ink", RUBBER, (x, 0.31, m * 0.83), (0.39, 0.31, 0.15), views="fp")
            f.ball("hub-%s-%s" % (a, s), "wheel-" + a, "sunflower", ALLOY, (x, 0.3, m * 0.94), (0.18, 0.18, 0.05))
    tyres = ["tyre-%s-%s" % (a, s) for a in "rf" for s in "lr"]
    f.paint("e", "glass", "roof", "body", "bonnet", "hatch", "headlight", "tyre-f", "hub-f", "tyre-r", "hub-r")
    f.paint("f", *tyres, "hatch", "glass", "roof", "body", "bonnet", "headlight-l", "headlight-r")
    f.paint("p", *tyres, "body", "headlight-l", "headlight-r", "bonnet", "hatch", "glass", "roof")
    f.write({
        "essence": text("A red bean under a blue bubble on black dots, with two yellow eyes: the car as confetti.", "Eine rote Bohne unter einer blauen Blase auf schwarzen Punkten, mit zwei gelben Augen: das Auto als Konfetti."),
        "proportions": text("Length 3.9 m, width 1.86 m, height 1.5 m stay (7.8 mm by 3 mm on paper); the cabin is one glass bubble under a red roof lens, a 0.3 m blue band all round, the headlights are 0.34 m eyes without pupils, the hub dots 0.36 m.", "Länge 3,9 m, Breite 1,86 m, Höhe 1,5 m bleiben (7,8 mm mal 3 mm auf dem Papier); die Kabine ist eine Glasblase unter einer roten Dachlinse, ein 0,3 m hohes blaues Band ringsum, die Scheinwerfer sind 0,34-m-Augen ohne Pupillen, die Nabenpunkte 0,36 m."),
        "simplified": text("Body outlines of eight to twelve points; glass bubble, roof, lids, eyes, tyres and hubs are ellipses; windscreen, side windows and pillars are one bubble.", "Karosserieumrisse aus acht bis zwölf Punkten; Glasblase, Dach, Deckel, Augen, Reifen und Naben sind Ellipsen; Frontscheibe, Seitenfenster und Säulen sind eine Blase."),
        "omitted": text("Pupils, grin, bumpers, mirrors, taillights, the red pillars and everything below 0.2 m.", "Pupillen, Grinsen, Stoßstangen, Spiegel, Rücklichter, die roten Säulen und alles unter 0,2 m.")}, {
        "essence": text("A bean of five sections under a glass bubble with a red lid, two ball eyes and four ellipsoid tyres.", "Eine Bohne aus fünf Schnitten unter einer Glasblase mit rotem Deckel, zwei Kugelaugen und vier Ellipsoidreifen."),
        "proportions": text("The cabin is a 2.72 m by 1.56 m glass ellipsoid up to 1.5 m, the roof a 1.9 m by 1.1 m red lens that swells out of its top.", "Die Kabine ist ein Glasellipsoid von 2,72 m mal 1,56 m bis 1,5 m, das Dach eine rote Linse von 1,9 m mal 1,1 m, die oben daraus hervorquillt."),
        "simplified": text("One glass ellipsoid for cabin and windows (no red dome under it); bonnet and hatch are pads on their bones; no bumpers.", "Ein Glasellipsoid für Kabine und Fenster (keine rote Kuppel darunter); Motorhaube und Heckklappe sind Polster an ihren Knochen; keine Stoßstangen."),
        "omitted": text("Pupils, grin, bumpers, mirrors and taillights.", "Pupillen, Grinsen, Stoßstangen, Spiegel und Rücklichter.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
