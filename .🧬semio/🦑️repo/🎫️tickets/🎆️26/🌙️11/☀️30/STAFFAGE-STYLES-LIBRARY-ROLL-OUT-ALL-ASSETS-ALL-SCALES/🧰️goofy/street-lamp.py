"""💡 Goofy street lamp at 1:100, 1:200 and 1:500: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 street-lamp.py [100 200 500]
"""
import sys

from board import Figure, Y, text

SLUG = "🪑️objects/street-lamp"
STEEL, CONCRETE, ALU, POLY = "galv-steel", "concrete", "aluminium-anodised", "polycarbonate"


def toy():
    f = Figure(SLUG, 100)
    f.lathe("base", "foundation", "cherry", CONCRETE, (0, 0, 0), Y, [(0, 0), (0, 0.21), (0.03, 0.243), (0.12, 0.243), (0.26, 0.215), (0.4, 0.16), (0.47, 0.09), (0.5, 0)])
    for view in "ef":
        f.blob(view, "base", "foundation", "cherry", [(-0.243, 0.04), (-0.225, 0.24), (-0.14, 0.43), (0.0, 0.5), (0.14, 0.43), (0.225, 0.24), (0.243, 0.04), (0.1, 0.0), (-0.1, 0.0)], k=0.14)
    f.ell("p", "base", "foundation", "cherry", 0.0, 0.0, 0.243, 0.243)
    f.pill("pole", "pole", "sky", STEEL, (0, 0.42, 0), (0, 5.3, 0), 0.13, 0.08)
    f.orb("collar", "pole", "sunflower", STEEL, (0, 0.66, 0), (0.175, 0.07, 0.175), role="detail", views="ef")
    r = 0.078
    f.rope("neck", "arm", "sky", STEEL, [(0, 5.16, 0, r, r), (0, 5.52, 0, r, r), (0.04, 5.72, 0, r, r), (0.16, 5.86, 0, r, r), (0.36, 5.915, 0, r, r), (0.9, 5.915, 0, r, r), (0.965, 5.915, 0, r * 0.55, r * 0.55)])
    f.lathe("bell", "head", "cherry", ALU, (0.9, 5.8, 0), Y, [(0.13, 0), (0.115, 0.09), (0.05, 0.18), (-0.1, 0.24), (-0.26, 0.285), (-0.35, 0.285), (-0.39, 0.24), (-0.392, 0)])
    bell = lambda x: [(x, 5.93), (x + 0.15, 5.88), (x + 0.23, 5.72), (x + 0.285, 5.52), (x + 0.25, 5.415), (x, 5.405), (x - 0.25, 5.415), (x - 0.285, 5.52), (x - 0.23, 5.72), (x - 0.15, 5.88)]
    f.blob("e", "bell", "head", "cherry", bell(0.9))
    f.blob("f", "bell", "head", "cherry", bell(0.0))
    f.ell("p", "bell", "head", "cherry", 0.9, 0.0, 0.285, 0.285)
    f.orb("bulb", "head", "sunflower", POLY, (0.9, 5.36, 0), (0.19, 0.17, 0.19), views="ef")
    f.paint("e", "pole", "base", "collar", "bulb", "bell", "neck")
    f.paint("f", "pole", "base", "collar", "neck", "bulb", "bell")
    f.paint("p", "base", "pole", "bell", "neck")
    f.write({
        "essence": text("The toy lamp: a drinking straw with a bell and a glowing ball, every part of the 1:50 figure kept with calmer outlines.", "Die Spielzeuglampe: ein Trinkhalm mit Glocke und leuchtender Kugel, jedes Teil der 1:50-Figur mit ruhigeren Umrissen erhalten."),
        "proportions": text("Height 6 m, foot 0.5 m, pole 0.26 to 0.16 m, bell 0.57 m and bulb 0.38 m as at 1:50; the collar bead is 0.14 m high instead of 0.12 m so its yellow survives the 0.4 mm contour.", "Höhe 6 m, Fuß 0,5 m, Mast 0,26 bis 0,16 m, Glocke 0,57 m und Birne 0,38 m wie bei 1:50; die Manschettenperle ist 0,14 m statt 0,12 m hoch, damit ihr Gelb die 0,4-mm-Kontur übersteht."),
        "simplified": text("Foot and bell are outlines of nine and ten points; the bend of the neck is one hose of seven sections, the same in the three views.", "Fuß und Glocke sind Umrisse aus neun und zehn Punkten; die Biegung des Halses ist ein Schlauch aus sieben Schnitten, derselbe in den drei Ansichten."),
        "omitted": text("Anchor bolts, door, clamp, cooling fins, glass cover and the concrete stipple.", "Ankerbolzen, Masttür, Klemme, Kühlrippen, Glasabdeckung und die Betonpunktierung.")}, {
        "essence": text("A straw with a bell on its end and a glowing ball in the bell, turned and round from every side.", "Ein Halm mit einer Glocke am Ende und einer leuchtenden Kugel darin, gedreht und von jeder Seite rund."),
        "proportions": text("Turned gumdrop foot 0.49 m across and 0.5 m high, tapered pole capsule 0.26 to 0.16 m, bell 0.57 m across with a 0.38 m bulb hanging out of it.", "Gedrehter Gummibonbon-Fuß 0,49 m breit und 0,5 m hoch, konische Mastkapsel 0,26 bis 0,16 m, Glocke 0,57 m breit mit heraushängender 0,38-m-Birne."),
        "simplified": text("Foot and bell are turned from eight profile points each, the neck is a hose of seven sections on the arm bone, the collar one bead.", "Fuß und Glocke sind aus je acht Profilpunkten gedreht, der Hals ist ein Schlauch aus sieben Schnitten am Auslegerknochen, die Manschette eine Perle."),
        "omitted": text("Anchor bolts, door, clamp, cooling fins and the glass cover.", "Ankerbolzen, Masttür, Klemme, Kühlrippen und die Glasabdeckung.")})


def pictogram():
    f = Figure(SLUG, 200)
    f.lathe("base", "foundation", "cherry", CONCRETE, (0, 0, 0), Y, [(0, 0), (0, 0.22), (0.06, 0.245), (0.3, 0.2), (0.45, 0.1), (0.5, 0)])
    for view in "ef":
        f.blob(view, "base", "foundation", "cherry", [(-0.245, 0.05), (-0.2, 0.3), (0.0, 0.5), (0.2, 0.3), (0.245, 0.05), (0.1, 0.0), (-0.1, 0.0)], k=0.15)
    f.ell("p", "base", "foundation", "cherry", 0.0, 0.0, 0.245, 0.245)
    f.pill("pole", "pole", "sky", STEEL, (0, 0.4, 0), (0, 5.3, 0), 0.135, 0.09)
    r = 0.09
    f.rope("neck", "arm", "sky", STEEL, [(0, 5.16, 0, r, r), (0, 5.55, 0, r, r), (0.07, 5.78, 0, r, r), (0.3, 5.905, 0, r, r), (0.9, 5.905, 0, r, r), (0.96, 5.905, 0, r * 0.55, r * 0.55)])
    f.lathe("bell", "head", "cherry", ALU, (0.9, 5.79, 0), Y, [(0.125, 0), (0.1, 0.12), (-0.05, 0.22), (-0.28, 0.29), (-0.37, 0.27), (-0.39, 0)])
    bell = lambda x: [(x, 5.915), (x + 0.2, 5.78), (x + 0.29, 5.5), (x + 0.2, 5.4), (x - 0.2, 5.4), (x - 0.29, 5.5), (x - 0.2, 5.78)]
    f.blob("e", "bell", "head", "cherry", bell(0.9))
    f.blob("f", "bell", "head", "cherry", bell(0.0))
    f.ell("p", "bell", "head", "cherry", 0.9, 0.0, 0.29, 0.29)
    f.orb("bulb", "head", "sunflower", POLY, (0.9, 5.34, 0), (0.2, 0.18, 0.2), views="ef")
    f.paint("e", "pole", "base", "bulb", "bell", "neck")
    f.paint("f", "pole", "base", "neck", "bulb", "bell")
    f.paint("p", "base", "pole", "bell", "neck")
    f.write({
        "essence": text("The lamp pictogram: red foot, blue straw, red bell, yellow ball.", "Das Lampen-Piktogramm: roter Fuß, blauer Halm, rote Glocke, gelbe Kugel."),
        "proportions": text("Height 6 m and the 0.5 m foot stay; pole 0.27 to 0.18 m and neck 0.18 m (0.9 mm on paper, three times the 0.3 mm contour), bulb swollen to 0.4 m.", "Höhe 6 m und der 0,5-m-Fuß bleiben; Mast 0,27 bis 0,18 m und Hals 0,18 m (0,9 mm auf dem Papier, das Dreifache der 0,3-mm-Kontur), Birne auf 0,4 m geschwollen."),
        "simplified": text("The collar bead is merged into the pole; foot and bell are outlines of seven points; the neck is a hose of six sections.", "Die Manschettenperle ist im Mast aufgegangen; Fuß und Glocke sind Umrisse aus sieben Punkten; der Hals ist ein Schlauch aus sechs Schnitten."),
        "omitted": text("Collar, anchor bolts, door, clamp, fins and the glass cover.", "Manschette, Ankerbolzen, Masttür, Klemme, Rippen und die Glasabdeckung.")}, {
        "essence": text("Five round parts: turned foot, pole capsule, bent hose, turned bell, ball.", "Fünf runde Teile: gedrehter Fuß, Mastkapsel, gebogener Schlauch, gedrehte Glocke, Kugel."),
        "proportions": text("Pole 0.27 to 0.18 m, neck hose 0.18 m, bell 0.58 m, bulb 0.4 m by 0.36 m.", "Mast 0,27 bis 0,18 m, Halsschlauch 0,18 m, Glocke 0,58 m, Birne 0,4 m mal 0,36 m."),
        "simplified": text("Foot and bell are turned from six profile points, the neck has six sections, the collar is merged into the pole.", "Fuß und Glocke sind aus sechs Profilpunkten gedreht, der Hals hat sechs Schnitte, die Manschette ist im Mast aufgegangen."),
        "omitted": text("Collar, anchor bolts, door, clamp, fins and the glass cover.", "Manschette, Ankerbolzen, Masttür, Klemme, Rippen und die Glasabdeckung.")})


def confetti():
    f = Figure(SLUG, 500)
    f.lathe("base", "foundation", "cherry", CONCRETE, (0, 0, 0), Y, [(0, 0), (0, 0.23), (0.1, 0.25), (0.35, 0.17), (0.5, 0)])
    for view in "ef":
        f.blob(view, "base", "foundation", "cherry", [(-0.25, 0.08), (-0.2, 0.33), (0.0, 0.49), (0.2, 0.33), (0.25, 0.08), (0.12, 0.0), (-0.12, 0.0)], k=0.17)
    f.ell("p", "base", "foundation", "cherry", 0.0, 0.0, 0.25, 0.25)
    f.pill("pole", "pole", "sky", STEEL, (0, 0.4, 0), (0, 5.3, 0), 0.14, 0.1)
    r = 0.1
    f.rope("neck", "arm", "sky", STEEL, [(0, 5.16, 0, r, r), (0, 5.6, 0, r, r), (0.12, 5.83, 0, r, r), (0.4, 5.895, 0, r, r), (0.9, 5.895, 0, r, r), (0.95, 5.895, 0, r * 0.6, r * 0.6)])
    f.pill("bell", "head", "cherry", ALU, (0.9, 5.62, 0), (0.9, 5.79, 0), 0.27, 0.14)
    f.orb("bulb", "head", "sunflower", POLY, (0.9, 5.28, 0), (0.23, 0.23, 0.23), views="ef")
    f.paint("e", "pole", "base", "bulb", "bell", "neck")
    f.paint("f", "pole", "base", "neck", "bulb", "bell")
    f.paint("p", "base", "pole", "bell", "neck")
    f.write({
        "essence": text("Four dots of colour on a blue line: foot, straw, bell and a fat yellow ball.", "Vier Farbtupfer an einer blauen Linie: Fuß, Halm, Glocke und eine dicke gelbe Kugel."),
        "proportions": text("Height 6 m stays; pole 0.28 to 0.2 m and neck 0.2 m (twice the 0.2 mm contour on paper), bell a 0.54 m acorn, bulb swollen from 0.38 to 0.46 m so the lamp still glows at 12 mm height.", "Höhe 6 m bleibt; Mast 0,28 bis 0,2 m und Hals 0,2 m (auf dem Papier das Doppelte der 0,2-mm-Kontur), Glocke eine 0,54-m-Eichel, Birne von 0,38 auf 0,46 m geschwollen, damit die Lampe bei 12 mm Höhe noch leuchtet."),
        "simplified": text("The bell is one tapered capsule, the bulb a ball, the foot an outline of seven points; the neck is a hose of six sections.", "Die Glocke ist eine konische Kapsel, die Birne eine Kugel, der Fuß ein Umriss aus sieben Punkten; der Hals ist ein Schlauch aus sechs Schnitten."),
        "omitted": text("Collar, the flare of the bell rim and every detail below 0.2 m.", "Manschette, die Krempe der Glocke und jedes Detail unter 0,2 m.")}, {
        "essence": text("A turned foot, a pole capsule, a bent hose, an acorn bell and a ball.", "Ein gedrehter Fuß, eine Mastkapsel, ein gebogener Schlauch, eine Eichelglocke und eine Kugel."),
        "proportions": text("Pole 0.28 to 0.2 m, hose 0.2 m, bell capsule 0.54 to 0.28 m, bulb a 0.46 m ball.", "Mast 0,28 bis 0,2 m, Schlauch 0,2 m, Glockenkapsel 0,54 bis 0,28 m, Birne eine 0,46-m-Kugel."),
        "simplified": text("The bell is a tapered capsule instead of a turned body; the foot is turned from five profile points.", "Die Glocke ist eine konische Kapsel statt eines Drehkörpers; der Fuß ist aus fünf Profilpunkten gedreht."),
        "omitted": text("Collar, bell rim and every detail below 0.2 m.", "Manschette, Glockenkrempe und jedes Detail unter 0,2 m.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
