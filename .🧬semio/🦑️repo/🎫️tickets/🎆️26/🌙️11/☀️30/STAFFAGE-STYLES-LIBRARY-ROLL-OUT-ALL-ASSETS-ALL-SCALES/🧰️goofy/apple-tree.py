"""🍎 Goofy apple tree at 1:100, 1:200 and 1:500: every lobe, apple and trunk profile placed by hand (rest-pose metres: ahead, up, left).

A lobe is one ball in space (bone, centre, radii) read in the three views; an apple sits on the skin of its lobe (direction from the lobe centre) and a view draws the apples on its side that no later lobe covers, as at 1:50; an apple on the far side whose ball sticks out of the outline is painted behind the lobes, so the outline is that of the body.

Usage: python3 apple-tree.py [100 200 500]
"""
import math
import sys

from board import AXES, Figure, Y, lumpy, text

SLUG = "🌳️vegetation/apple-tree"
BARK, LEAF, FRUIT = "apple-bark", "apple-leaf-sun", "apple-fruit"
FACING = {"e": (2, -1), "f": (0, 1), "p": (1, 1)}


def on_skin(lobe, direction, depth):
    _, centre, radii = lobe[:3]
    length = math.sqrt(sum(x * x for x in direction))
    return tuple(centre[i] + radii[i] * direction[i] / length * depth for i in range(3))


def crown(f, lobes, order, apples, apple_r, lumps=(), lump_depth=0.62):
    """Lobes as balls (lumpy outlines where a lobe states bumps), lumps as balls of the body only, apples as balls on the skins; returns per view the apple ids painted over the lobes and those painted behind them."""
    for id, lobe in lobes.items():
        bone, centre, radii = lobe[:3]
        f.ball(id, bone, "grass", LEAF, centre, radii)
        for view in "efp":
            i, j = AXES[view]
            if len(lobe) > 3:
                f.blob(view, id, bone, "grass", lumpy(centre[i], centre[j], radii[i], radii[j], lobe[3], lobe[4] + 37 * "efp".index(view), dent=0.06), k=0.2)
            else:
                f.ell(view, id, bone, "grass", centre[i], centre[j], radii[i], radii[j])
    for n, (lobe, direction, radius) in enumerate(lumps):
        f.ball("lump-%d" % (n + 1), lobes[lobe][0], "grass", LEAF, on_skin(lobes[lobe], direction, lump_depth), (radius * 1.15, radius * 1.06, radius * 1.15))
    shown = {"e": [], "f": [], "p": []}
    behind = {"e": [], "f": [], "p": []}
    for n, (lobe, direction) in enumerate(apples):
        id = "apple-%d" % (n + 1)
        bone = lobes[lobe][0]
        at = on_skin(lobes[lobe], direction, 0.97)
        f.ball(id, bone, "cherry", FRUIT, at, (apple_r, apple_r, apple_r), role="detail")
        length = math.sqrt(sum(c * c for c in direction))
        for view in "efp":
            i, j = AXES[view]
            axis, sign = FACING[view]
            later = order[view][order[view].index(lobe) + 1:]
            covered = any(((at[i] - lobes[k][1][i]) / (lobes[k][2][i] + apple_r)) ** 2 + ((at[j] - lobes[k][1][j]) / (lobes[k][2][j] + apple_r)) ** 2 < 1 for k in later)
            front = sign * direction[axis] / length > 0.15
            buried = any(((at[i] - lobe_[1][i]) / (lobe_[2][i] - apple_r)) ** 2 + ((at[j] - lobe_[1][j]) / (lobe_[2][j] - apple_r)) ** 2 < 1 for lobe_ in lobes.values())
            if front and not covered:
                f.ell(view, id, bone, "cherry", at[i], at[j], apple_r, apple_r, role="detail")
                shown[view].append(id)
            elif not buried:
                f.ell(view, id, bone, "cherry", at[i], at[j], apple_r, apple_r, role="detail")
                behind[view].append(id)
    return shown, behind


def toy():
    f = Figure(SLUG, 100)
    f.lathe("trunk-foot", "root-plate", "shade", BARK, (0, 0, 0), Y, [(0, 0), (0, 0.56), (0.05, 0.655), (0.2, 0.56), (0.4, 0.43), (0.6, 0.32), (0.66, 0)])
    f.lathe("trunk", "trunk", "shade", BARK, (0, 0, 0), Y, [(0.3, 0), (0.33, 0.32), (0.45, 0.415), (1.2, 0.36), (1.65, 0.365), (1.84, 0)])
    f.lathe("trunk-neck", "ld", "shade", BARK, (0, 0, 0), Y, [(1.45, 0), (1.5, 0.3), (1.7, 0.372), (2.6, 0.42), (2.75, 0.34), (2.82, 0)])
    stump = [(-0.65, 0.05), (-0.42, 0.45), (-0.36, 1.3), (-0.42, 2.6), (0.42, 2.6), (0.36, 1.3), (0.42, 0.45), (0.65, 0.05), (0.0, 0.0)]
    f.ball("knot-side", "trunk", "ink", BARK, (0.04, 1.1, -0.345), (0.08, 0.13, 0.045), role="detail")
    f.ball("knot-front", "trunk", "ink", BARK, (0.345, 1.1, 0.04), (0.045, 0.13, 0.08), role="detail")
    for view in "ef":
        f.blob(view, "trunk", "trunk", "shade", stump, k=0.12)
        f.ell(view, "knot", "trunk", "ink", 0.04, 1.1, 0.08, 0.13, role="detail")
    f.ell("p", "trunk", "trunk", "shade", 0.0, 0.0, 0.42, 0.42)
    lobes = {
        "lobe-far": ("fol-core-low", (0.1, 3.35, 1.85), (1.3, 1.2, 1.2), 6, 10),
        "lobe-w2": ("fol-w2", (-1.35, 4.6, 1.23), (1.35, 1.2, 1.3), 6, 25),
        "lobe-e1": ("fol-e1", (2.0, 3.05, 0.33), (1.39, 1.15, 1.5), 6, 0),
        "lobe-core-low": ("fol-core-low", (0.0, 3.5, 0.0), (1.6, 1.3, 1.6), 7, 15),
        "lobe-core-up": ("fol-core-up", (0.0, 4.5, 0.0), (1.4, 1.1, 1.4), 6, 40),
        "lobe-top": ("fol-top", (-0.05, 5.25, 0.0), (1.3, 1.14, 1.3), 6, 90),
        "lobe-w1": ("fol-w1", (-2.05, 3.0, -0.33), (1.38, 1.15, 1.5), 6, 180),
        "lobe-e2": ("fol-e2", (1.3, 4.75, -1.14), (1.35, 1.2, 1.3), 6, 60),
        "lobe-near": ("fol-core-low", (-0.1, 3.2, -1.85), (1.25, 1.15, 1.2), 6, 270),
    }
    order = {
        "e": ["lobe-far", "lobe-w2", "lobe-e1", "lobe-core-low", "lobe-core-up", "lobe-top", "lobe-w1", "lobe-e2", "lobe-near"],
        "f": ["lobe-w1", "lobe-w2", "lobe-top", "lobe-core-low", "lobe-core-up", "lobe-near", "lobe-far", "lobe-e2", "lobe-e1"],
        "p": ["lobe-w1", "lobe-e1", "lobe-near", "lobe-far", "lobe-core-low", "lobe-core-up", "lobe-w2", "lobe-e2", "lobe-top"],
    }
    apples = [
        ("lobe-w1", (-0.5, 0.2, -0.5)), ("lobe-w1", (0.2, -0.45, -0.6)), ("lobe-w1", (-0.6, 0.45, 0.25)),
        ("lobe-e1", (0.45, 0.3, -0.5)), ("lobe-e1", (0.65, -0.35, 0.2)), ("lobe-e1", (0.4, 0.45, 0.5)),
        ("lobe-near", (0.3, -0.35, -0.6)), ("lobe-near", (-0.3, 0.4, -0.6)),
        ("lobe-far", (0.55, -0.3, 0.35)), ("lobe-far", (-0.35, 0.5, 0.5)),
        ("lobe-e2", (0.0, 0.4, -0.6)), ("lobe-e2", (0.55, 0.45, 0.2)),
        ("lobe-w2", (-0.3, 0.35, -0.6)), ("lobe-w2", (0.55, 0.2, 0.45)),
        ("lobe-top", (-0.3, 0.5, -0.5)), ("lobe-top", (0.55, 0.35, 0.3)),
    ]
    lumps = [("lobe-top", (0.55, 0.45, -0.5), 0.62), ("lobe-core-up", (-0.35, 0.15, 0.93), 0.66), ("lobe-w1", (-0.55, 0.75, -0.2), 0.6), ("lobe-e1", (0.5, 0.78, 0.1), 0.6), ("lobe-w2", (-0.2, 0.3, 0.9), 0.58), ("lobe-e2", (0.25, 0.3, -0.9), 0.58)]
    shown, behind = crown(f, lobes, order, apples, 0.21, lumps)
    f.paint("e", "trunk", "knot", *behind["e"], *order["e"], *shown["e"])
    f.paint("f", "trunk", "knot", *behind["f"], *order["f"], *shown["f"])
    f.paint("p", "trunk", *behind["p"], *order["p"], *shown["p"])
    f.write({
        "essence": text("The toy tree: a green cloud of nine lobes with red apples on a fat stump with a knot hole.", "Der Spielzeugbaum: eine grüne Wolke aus neun Ballen mit roten Äpfeln auf einem dicken Stumpf mit Astloch."),
        "proportions": text("Crown envelope 6.8 m by 6.2 m with its top at 6.4 m and the 0.72 to 0.84 m stump as at 1:50; sixteen of the twenty-four apples remain, 0.42 m across; the knot hole is 0.16 m by 0.26 m.", "Kronenhülle 6,8 m mal 6,2 m mit der Spitze auf 6,4 m und der Stumpf von 0,72 bis 0,84 m wie bei 1:50; sechzehn der vierundzwanzig Äpfel bleiben, 0,42 m groß; das Astloch misst 0,16 m mal 0,26 m."),
        "simplified": text("The lobes have six or seven shallow bumps (6 % instead of 10 %); the stump outline has nine points; each view draws the apples on its side.", "Die Ballen haben sechs oder sieben flache Buckel (6 % statt 10 %); der Stumpfumriss hat neun Punkte; jede Ansicht zeichnet die Äpfel auf ihrer Seite."),
        "omitted": text("Eight apples, scaffold branches, single leaves and the bark texture.", "Acht Äpfel, Leitäste, einzelne Blätter und die Rindenstruktur.")}, {
        "essence": text("A green cloud of fat balls with red apples on a stump, round from every side.", "Eine grüne Wolke aus dicken Kugeln mit roten Äpfeln auf einem Stumpf, von jeder Seite rund."),
        "proportions": text("Nine lobes of 2.3 to 3.2 m, six lumps of about 1.3 m, sixteen 0.42 m apples half sunk into the lobes, a stump of three turned pieces.", "Neun Ballen von 2,3 bis 3,2 m, sechs Buckel von rund 1,3 m, sechzehn 0,42-m-Äpfel halb in den Ballen, ein Stumpf aus drei Drehkörpern."),
        "simplified": text("Six lumps instead of twelve; the turned stump pieces have six or seven profile points; one knot hole to the side and one to the front.", "Sechs Buckel statt zwölf; die gedrehten Stumpfteile haben sechs oder sieben Profilpunkte; ein Astloch zur Seite und eines nach vorn."),
        "omitted": text("Eight apples, six lumps, scaffold branches and single leaves.", "Acht Äpfel, sechs Buckel, Leitäste und einzelne Blätter.")})


def pictogram():
    f = Figure(SLUG, 200)
    f.lathe("trunk", "trunk", "shade", BARK, (0, 0, 0), Y, [(0, 0), (0, 0.58), (0.06, 0.66), (0.3, 0.5), (0.6, 0.41), (1.3, 0.38), (1.75, 0.38), (1.84, 0)])
    f.lathe("trunk-neck", "ld", "shade", BARK, (0, 0, 0), Y, [(1.45, 0), (1.5, 0.32), (1.75, 0.385), (2.6, 0.43), (2.76, 0.34), (2.82, 0)])
    for view in "ef":
        f.blob(view, "trunk", "trunk", "shade", [(-0.66, 0.06), (-0.42, 0.5), (-0.38, 1.4), (-0.43, 2.6), (0.43, 2.6), (0.38, 1.4), (0.42, 0.5), (0.66, 0.06), (0.0, 0.0)], k=0.12)
    f.ell("p", "trunk", "trunk", "shade", 0.0, 0.0, 0.43, 0.43)
    lobes = {
        "lobe-w2": ("fol-w2", (-1.35, 4.55, 1.3), (1.4, 1.25, 1.5)),
        "lobe-e1": ("fol-e1", (2.0, 3.05, 0.4), (1.39, 1.2, 1.6)),
        "lobe-core-low": ("fol-core-low", (0.0, 3.5, 0.0), (1.9, 1.4, 2.3)),
        "lobe-core-up": ("fol-core-up", (0.0, 4.6, 0.0), (1.5, 1.15, 1.6)),
        "lobe-top": ("fol-top", (-0.05, 5.3, 0.0), (1.25, 1.1, 1.25)),
        "lobe-w1": ("fol-w1", (-2.05, 3.0, -0.4), (1.38, 1.2, 1.6)),
        "lobe-e2": ("fol-e2", (1.3, 4.7, -1.25), (1.4, 1.25, 1.5)),
    }
    order = {
        "e": ["lobe-w2", "lobe-e1", "lobe-core-low", "lobe-core-up", "lobe-top", "lobe-w1", "lobe-e2"],
        "f": ["lobe-w1", "lobe-w2", "lobe-top", "lobe-core-low", "lobe-core-up", "lobe-e2", "lobe-e1"],
        "p": ["lobe-w1", "lobe-e1", "lobe-core-low", "lobe-core-up", "lobe-w2", "lobe-e2", "lobe-top"],
    }
    apples = [("lobe-w1", (-0.5, 0.3, -0.55)), ("lobe-e1", (0.5, 0.3, -0.5)), ("lobe-e1", (0.55, 0.45, 0.45)), ("lobe-core-low", (0.1, -0.2, -0.9)), ("lobe-e2", (0.3, 0.45, -0.5)), ("lobe-w2", (-0.35, 0.5, 0.5)), ("lobe-w2", (0.6, 0.3, 0.4)), ("lobe-top", (0.3, 0.6, -0.45))]
    shown, behind = crown(f, lobes, order, apples, 0.27)
    f.paint("e", "trunk", *behind["e"], *order["e"], *shown["e"])
    f.paint("f", "trunk", *behind["f"], *order["f"], *shown["f"])
    f.paint("p", "trunk", *behind["p"], *order["p"], *shown["p"])
    f.write({
        "essence": text("The tree pictogram: seven green balls with eight red dots on a brown stump.", "Das Baum-Piktogramm: sieben grüne Kugeln mit acht roten Punkten auf einem braunen Stumpf."),
        "proportions": text("Crown 6.8 m long with its top at 6.4 m; 5.6 m wide instead of 6.2 m because the two extra side lobes are merged into a wider core lobe (4.6 m); the eight apples are swollen to 0.54 m (a third more than at 1:50).", "Krone 6,8 m lang mit der Spitze auf 6,4 m; 5,6 m breit statt 6,2 m, weil die beiden zusätzlichen Seitenballen in einem breiteren Kernballen (4,6 m) aufgegangen sind; die acht Äpfel sind auf 0,54 m geschwollen (ein Drittel mehr als bei 1:50)."),
        "simplified": text("One smooth ellipse per foliage bone, no lumps; the stump outline has nine points and no knot hole.", "Eine glatte Ellipse je Laubknochen, keine Buckel; der Stumpfumriss hat neun Punkte und kein Astloch."),
        "omitted": text("Two side lobes, all lumps, sixteen apples, the knot hole.", "Zwei Seitenballen, alle Buckel, sechzehn Äpfel, das Astloch.")}, {
        "essence": text("Seven ellipsoids, eight apple balls, a stump of two turned pieces.", "Sieben Ellipsoide, acht Apfelkugeln, ein Stumpf aus zwei Drehkörpern."),
        "proportions": text("Lobes of 2.5 to 4.6 m, apples 0.54 m, stump 0.76 to 0.86 m thick with a 1.3 m foot.", "Ballen von 2,5 bis 4,6 m, Äpfel 0,54 m, Stumpf 0,76 bis 0,86 m dick mit 1,3-m-Fuß."),
        "simplified": text("Root plate and trunk are one turned piece on the trunk bone, the leader a second one; one ellipsoid per foliage bone.", "Wurzelteller und Stamm sind ein Drehkörper am Stammknochen, der Leittrieb ein zweiter; ein Ellipsoid je Laubknochen."),
        "omitted": text("Two side lobes, all lumps, sixteen apples and both knot holes.", "Zwei Seitenballen, alle Buckel, sechzehn Äpfel und beide Astlöcher.")})


def confetti():
    f = Figure(SLUG, 500)
    f.lathe("trunk", "trunk", "shade", BARK, (0, 0, 0), Y, [(0, 0), (0, 0.6), (0.1, 0.66), (0.5, 0.46), (1.5, 0.42), (2.6, 0.45), (2.8, 0)])
    for view in "ef":
        f.blob(view, "trunk", "trunk", "shade", [(-0.66, 0.08), (-0.44, 0.6), (-0.43, 2.6), (0.43, 2.6), (0.44, 0.6), (0.66, 0.08), (0.0, 0.0)], k=0.12)
    f.ell("p", "trunk", "trunk", "shade", 0.0, 0.0, 0.45, 0.45)
    lobes = {
        "lobe-e": ("fol-e1", (1.85, 3.25, 0.0), (1.54, 1.4, 2.6)),
        "lobe-mid": ("fol-core-up", (0.0, 4.2, 0.0), (2.3, 1.6, 3.05)),
        "lobe-top": ("fol-top", (0.0, 5.25, 0.0), (1.6, 1.15, 2.0)),
        "lobe-w": ("fol-w1", (-1.9, 3.2, 0.0), (1.53, 1.35, 2.6)),
    }
    order = {"e": ["lobe-e", "lobe-w", "lobe-mid", "lobe-top"], "f": ["lobe-w", "lobe-top", "lobe-mid", "lobe-e"], "p": ["lobe-w", "lobe-e", "lobe-mid", "lobe-top"]}
    apples = [("lobe-e", (0.6, 0.0, -0.55)), ("lobe-w", (-0.45, 0.1, -0.7)), ("lobe-top", (0.25, 0.55, -0.55)), ("lobe-mid", (0.15, 0.3, 0.9)), ("lobe-e", (0.75, 0.35, 0.4)), ("lobe-top", (-0.35, 0.65, 0.35))]
    shown, behind = crown(f, lobes, order, apples, 0.4)
    f.paint("e", "trunk", *behind["e"], *order["e"], *shown["e"])
    f.paint("f", "trunk", *behind["f"], *order["f"], *shown["f"])
    f.paint("p", "trunk", *behind["p"], *order["p"], *shown["p"])
    f.write({
        "essence": text("A green cloud with a few fat red dots on a brown stub: the apple tree as confetti.", "Eine grüne Wolke mit ein paar dicken roten Punkten auf einem braunen Stummel: der Apfelbaum als Konfetti."),
        "proportions": text("Crown 6.8 m by 6.1 m with its top at 6.4 m (13.6 mm by 12.8 mm on paper); the six apples are 0.8 m across, twice the 1:50 apple and ten times the real one, 1.6 mm on paper; the stump is 0.86 m thick.", "Krone 6,8 m mal 6,1 m mit der Spitze auf 6,4 m (13,6 mm mal 12,8 mm auf dem Papier); die sechs Äpfel messen 0,8 m, das Doppelte des 1:50-Apfels und das Zehnfache des echten, 1,6 mm auf dem Papier; der Stumpf ist 0,86 m dick."),
        "simplified": text("Four ellipses for the crown (west, east, middle, top), the stump an outline of seven points.", "Vier Ellipsen für die Krone (West, Ost, Mitte, Spitze), der Stumpf ein Umriss aus sieben Punkten."),
        "omitted": text("Five lobes, all lumps, eighteen apples, the knot hole.", "Fünf Ballen, alle Buckel, achtzehn Äpfel, das Astloch.")}, {
        "essence": text("Four fat ellipsoids, six apple balls and one turned stump.", "Vier dicke Ellipsoide, sechs Apfelkugeln und ein gedrehter Stumpf."),
        "proportions": text("Lobes of 3.1 to 4.6 m long and 4 to 6.1 m wide, apples 0.8 m balls, stump 0.84 to 0.9 m thick with a 1.3 m foot.", "Ballen von 3,1 bis 4,6 m Länge und 4 bis 6,1 m Breite, Äpfel 0,8-m-Kugeln, Stumpf 0,84 bis 0,9 m dick mit 1,3-m-Fuß."),
        "simplified": text("The stump is one turned piece on the trunk bone; the crown lobes ride on the west, east, upper core and top foliage bones and sway with them.", "Der Stumpf ist ein Drehkörper am Stammknochen; die Kronenballen sitzen an den Laubknochen West, Ost, oberer Kern und Spitze und schwanken mit ihnen."),
        "omitted": text("Five lobes, all lumps, eighteen apples and the knot holes.", "Fünf Ballen, alle Buckel, achtzehn Äpfel und die Astlöcher.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
