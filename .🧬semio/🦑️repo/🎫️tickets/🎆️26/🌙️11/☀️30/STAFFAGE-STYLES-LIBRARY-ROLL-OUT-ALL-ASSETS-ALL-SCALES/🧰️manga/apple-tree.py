"""🌳️ Manga apple tree at 1:100, 1:200 and 1:500, drawn and modelled by hand: scalloped leaf masses with sharp cusps in white, 20 % tone and spot black, a white trunk with a jagged black shadow plane, black apples; at 1:500 one cusped crown on a black trunk wedge."""

SCALES = ["100", "200", "500"]
NOTES = text("Drawn by hand for the manga style on the rig of the apple tree.", "Von Hand für den Manga-Stil auf dem Rig des Apfelbaums gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga apple tree at 64 mm: seven scalloped leaf masses, one per foliage bone, white towards the upper-left light and 20 % tone on the side turned away, a 50 % mass deep in the crown, black jagged undersides, seven black apples, a white trunk with a jagged black shadow plane and white limbs that turn black towards the crown.",
            "Der Manga-Apfelbaum mit 64 mm: sieben bogige Laubmassen, eine je Laubknochen, weiß zum Licht oben links und 20-%-Raster auf der abgewandten Seite, eine 50-%-Masse tief in der Krone, schwarze gezackte Unterseiten, sieben schwarze Äpfel, ein weißer Stamm mit gezackter schwarzer Schattenfläche und weiße Äste, die zur Krone hin schwarz werden.",
        ),
        "proportions": text("Height 6.40 m, crown 6.8 m by 6.2 m, crown base at 2.1 m, stem 0.42 m with its root flare as measured.", "Höhe 6,40 m, Krone 6,8 m mal 6,2 m, Kronenansatz auf 2,1 m, Stamm 0,42 m mit Wurzelanlauf wie gemessen."),
        "simplified": text("Each mass has half the bumps of the 1:50 drawing; one arc stroke per outer mass, two bark strokes; apples are plain black dots.", "Jede Masse hat halb so viele Bögen wie die Zeichnung 1:50; ein Bogenstrich je Außenmasse, zwei Rindenstriche; Äpfel sind schlichte schwarze Punkte."),
        "omitted": text("Leaf strokes, apple glints, the limb undersides, spurs and the third bark stroke.", "Blattstriche, Apfelglanz, die Astunterseiten, Fruchtspieße und der dritte Rindenstrich."),
    },
    "200": {
        "essence": text(
            "The tree at 32 mm: the seven masses as plain scallops, one 20 % plane across the right half of the crown, black undersides, three apples, a white stem with a black right half, a black leader and four black limb strokes.",
            "Der Baum mit 32 mm: die sieben Massen als schlichte Bogenformen, eine 20-%-Fläche über die rechte Kronenhälfte, schwarze Unterseiten, drei Äpfel, ein weißer Stamm mit schwarzer rechter Hälfte, ein schwarzer Leittrieb und vier schwarze Aststriche.",
        ),
        "proportions": text("Height, crown extents, crown base and stem width as measured; limbs at true width.", "Höhe, Kronenmaße, Kronenansatz und Stammbreite wie gemessen; Äste in wahrer Breite."),
        "simplified": text("Stem and root flare are one outline; the tone lies only on the masses right of the leader.", "Stamm und Wurzelanlauf sind eine Kontur; das Raster liegt nur auf den Massen rechts des Leittriebs."),
        "omitted": text("Arc strokes, bark strokes, the jag of the shadow plane, most apples.", "Bogenstriche, Rindenstriche, die Zacken der Schattenfläche, die meisten Äpfel."),
    },
    "500": {
        "essence": text(
            "The tree sign at 13 mm: one closed crown of thirteen cusps, white with a 20 % plane on its right third and a black scalloped underside, on a black trunk wedge.",
            "Das Baumzeichen mit 13 mm: eine geschlossene Krone aus dreizehn Spitzen, weiß mit einer 20-%-Fläche im rechten Drittel und schwarzer bogiger Unterseite, auf einem schwarzen Stammkeil.",
        ),
        "proportions": text("Height 6.35 m, crown 6.8 m by 6.2 m and crown base as measured.", "Höhe 6,35 m, Krone 6,8 m mal 6,2 m und Kronenansatz wie gemessen."),
        "simplified": text("All foliage masses, limbs and fruit are one crown bound to the leader; the stem with its flare is one wedge.", "Alle Laubmassen, Äste und Früchte sind eine Krone am Leittrieb; der Stamm mit Anlauf ist ein Keil."),
        "omitted": text("Limbs, apples, every inner stroke.", "Äste, Äpfel, jeder Binnenstrich."),
    },
}

VOLUME_DECISIONS = {
    "100": {
        "essence": text("The 1:100 drawing as a body: fourteen big lobes on the foliage bones, white towards the light and 20 % away from it, a 50 % mass deep in the crown, a 20 % lower core, five black underside discs, seven black apples, an eight-sided white trunk with a black shadow face, root flare, leader and four limbs that turn black towards the crown.", "Die Zeichnung 1:100 als Körper: vierzehn große Ballen an den Laubknochen, weiß zum Licht und 20 % davon weg, eine 50-%-Masse tief in der Krone, ein unterer 20-%-Kern, fünf schwarze Unterseitenscheiben, sieben schwarze Äpfel, ein achtseitiger weißer Stamm mit schwarzer Schattenfläche, Wurzelanlauf, Leittrieb und vier Äste, die zur Krone hin schwarz werden."),
        "proportions": text("All measures as drawn; the trunk shadow face stands 6 mm proud.", "Alle Maße wie gezeichnet; die Schattenfläche des Stamms steht 6 mm vor."),
        "simplified": text("Two or three lobes per mass instead of five to seven.", "Zwei oder drei Ballen je Masse statt fünf bis sieben."),
        "omitted": text("Apple glints, the jag plates of the trunk and the leader shade.", "Apfelglanz, die Zackenplatten des Stamms und der Leittriebschatten."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: eight lobes, two cores, two black underside discs, three apples, a white trunk with a black shadow face on its flare, a black leader and four black limbs.", "Die Zeichnung 1:200 als Körper: acht Ballen, zwei Kerne, zwei schwarze Unterseitenscheiben, drei Äpfel, ein weißer Stamm mit schwarzer Schattenfläche auf seinem Anlauf, ein schwarzer Leittrieb und vier schwarze Äste."),
        "proportions": text("All measures as drawn; the shadow face stands 12 mm proud; limbs at true section.", "Alle Maße wie gezeichnet; die Schattenfläche steht 12 mm vor; Äste in wahrem Querschnitt."),
        "simplified": text("One or two lobes per mass; trunk and limbs are six-sided.", "Ein oder zwei Ballen je Masse; Stamm und Äste sind sechsseitig."),
        "omitted": text("Most apples and the 20 % side of the small masses.", "Die meisten Äpfel und die 20-%-Seite der kleinen Massen."),
    },
    "500": {
        "essence": text("The tree sign as a body: five lobes on the leader (white towards the light, 20 % away from it), one black underside disc and a black trunk frustum on its flare.", "Das Baumzeichen als Körper: fünf Ballen am Leittrieb (weiß zum Licht, 20 % davon weg), eine schwarze Unterseitenscheibe und ein schwarzer Stammstumpf auf seinem Anlauf."),
        "proportions": text("All measures as drawn.", "Alle Maße wie gezeichnet."),
        "simplified": text("Eight solids.", "Acht Körper."),
        "omitted": text("Limbs, apples and cores.", "Äste, Äpfel und Kerne."),
    },
}

TOP = [(-1.72, 5.2), (-1.4, 5.8), (-0.6, 6.06), (0.5, 6.06), (1.45, 5.8), (1.8, 5.25), (0.6, 4.9), (-0.6, 4.92)]
W2 = [(-2.8, 4.3), (-2.6, 5.2), (-1.8, 5.74), (-0.9, 5.7), (-0.3, 4.9), (-0.7, 4.1), (-1.7, 3.8)]
E2 = [(0.25, 4.9), (0.7, 5.75), (1.7, 5.95), (2.5, 5.3), (2.7, 4.4), (1.8, 3.9), (0.7, 4.1)]
CORE = [(-1.3, 4.3), (-0.9, 5.1), (0.2, 5.3), (1.3, 4.5), (0.5, 3.85), (-0.7, 3.9)]
LOW = [(-1.3, 3.2), (-0.9, 4.1), (0.6, 4.15), (1.3, 3.3), (0.5, 2.75), (-0.6, 2.75)]
W1 = [(-3.24, 2.9), (-3.24, 3.5), (-2.6, 4.2), (-1.5, 4.3), (-0.45, 3.5), (-0.8, 2.6), (-1.9, 2.3), (-2.8, 2.45)]
E1 = [(0.4, 3.5), (1.4, 4.3), (2.5, 4.25), (3.2, 3.5), (3.2, 2.9), (2.75, 2.45), (1.9, 2.3), (0.8, 2.6)]
W1F = [(-2.9, 2.9), (-2.9, 3.5), (-2.2, 4.15), (-1.0, 4.25), (1.0, 4.25), (2.2, 4.1), (2.75, 3.5), (2.75, 2.9), (2.0, 2.4), (0.6, 2.3), (-0.8, 2.3), (-2.1, 2.4)]
E1F = [(-2.75, 2.9), (-2.75, 3.5), (-2.0, 4.2), (-0.7, 4.3), (0.8, 4.3), (2.2, 4.2), (2.9, 3.5), (2.9, 2.9), (2.2, 2.4), (0.8, 2.3), (-0.7, 2.3), (-2.0, 2.4)]
W2F = [(0.3, 4.5), (0.6, 5.3), (1.4, 5.75), (2.3, 5.4), (2.7, 4.6), (2.1, 3.95), (1.0, 3.9)]
E2F = [(-2.75, 4.6), (-2.4, 5.5), (-1.5, 5.95), (-0.6, 5.6), (-0.2, 4.8), (-0.8, 4.05), (-2.0, 4.0)]
TOPF = [(-1.6, 5.2), (-1.2, 5.85), (-0.55, 6.06), (0.55, 6.06), (1.3, 5.8), (1.65, 5.2), (0.6, 4.9), (-0.6, 4.9)]
W1P = [(-3.24, -0.5), (-3.24, 0.1), (-2.9, 1.3), (-2.0, 2.3), (-1.0, 2.6), (-0.2, 2.0), (-0.2, -2.0), (-1.0, -2.75), (-2.1, -2.5), (-2.9, -1.6)]
E1P = [(0.2, 2.2), (1.0, 2.8), (2.1, 2.55), (2.9, 1.6), (3.2, 0.5), (3.2, -0.1), (2.9, -1.3), (2.0, -2.3), (1.0, -2.6), (0.2, -2.0)]
W2P = [(-2.6, 1.4), (-2.2, 2.3), (-1.3, 2.6), (-0.5, 2.0), (-0.5, 1.0), (-1.3, 0.5), (-2.2, 0.7)]
E2P = [(0.5, -1.3), (0.8, -0.5), (1.7, -0.3), (2.5, -0.9), (2.5, -1.9), (1.7, -2.5), (0.8, -2.2)]
TOPP = [(-1.5, 0), (-1.1, 1.0), (0, 1.4), (1.1, 1.0), (1.5, 0), (1.1, -1.0), (0, -1.4), (-1.1, -1.0)]
CROWN = [(-3.24, 2.9), (-3.24, 3.5), (-2.6, 5.0), (-1.5, 5.8), (-0.5, 6.0), (0.6, 6.0), (1.7, 5.75), (2.65, 4.9), (3.2, 3.5), (3.2, 2.9), (1.6, 2.4), (0, 2.75), (-1.7, 2.4)]
CROWNF = [(-2.9, 2.9), (-2.9, 3.5), (-2.4, 5.0), (-1.4, 5.8), (-0.5, 6.0), (0.6, 6.0), (1.6, 5.75), (2.4, 4.9), (2.9, 3.5), (2.9, 2.9), (1.5, 2.4), (0, 2.75), (-1.5, 2.4)]
CROWNP = [(-3.24, -0.3), (-3.24, 0.3), (-2.7, 1.8), (-1.3, 2.7), (0.3, 2.75), (1.8, 2.6), (2.9, 1.6), (3.2, 0.3), (3.2, -0.3), (2.7, -1.8), (1.3, -2.7), (-0.3, -2.75), (-1.8, -2.6), (-2.9, -1.6)]
OCTAGON = [(-0.2, -0.12), (-0.12, -0.2), (0.12, -0.2), (0.2, -0.12), (0.2, 0.12), (0.12, 0.2), (-0.12, 0.2), (-0.2, 0.12)]
HEXAGON = [(-0.21, 0), (-0.105, -0.18), (0.105, -0.18), (0.21, 0), (0.105, 0.18), (-0.105, 0.18)]
LIMBS = [("w1", "sc-w1a", (0, 1.55, 0), (-1.379, 2.707, -0.218), 0.11, 0.065), ("e1", "sc-e1a", (0, 1.6, 0), (1.497, 2.77, 0.237), 0.11, 0.065), ("w2", "sc-w2a", (-0.004, 2.1, 0), (-1.037, 4.042, 0.778), 0.085, 0.05), ("e2", "sc-e2a", (-0.006, 2.3, 0), (1.002, 4.367, -0.76), 0.085, 0.05)]


def run(joints, start, end):
    out, i = [joints[start % len(joints)]], start % len(joints)
    while i != end % len(joints):
        i = (i + 1) % len(joints)
        out.append(joints[i])
    return out


def draw(a, scale):
    def mass(view, name, joints, z, fill="white", tone=None, dark=None):
        bone = "ld" if scale == "500" else f"fol-{name}"
        a.add(view, f"mass-{name}", bone, S(joints), fill, z=z)
        if tone is not None:
            a.add(view, f"mass-{name}-tone", bone, S(run(joints, tone[0], tone[1]) + tone[2]), "tone-light", role="texture", z=z + 0.1)
        if dark is not None:
            a.add(view, f"mass-{name}-dark", bone, S(run(joints, dark[0], dark[1]) + dark[2]), "black", role="texture", z=z + 0.2)

    def limb(view, name, bone, base, tip, w0, w1, z):
        dx, dy = tip[0] - base[0], tip[1] - base[1]
        n = math.hypot(dx, dy)
        nx, ny = -dy / n, dx / n
        at = lambda t, o: (base[0] + dx * t + nx * o * (w0 + (w1 - w0) * t) / 2, base[1] + dy * t + ny * o * (w0 + (w1 - w0) * t) / 2)
        if scale == "100":
            a.add(view, f"limb-{name}", bone, P([at(0, 1), at(1, 1), at(1, -1), at(0, -1)]), "white", z=z)
            a.add(view, f"limb-{name}-dark", bone, P([at(0.3, 1), at(1, 1), at(1, -1), at(0.45, -1), at(0.4, 0)]), "black", role="texture", z=z + 0.1)
        else:
            a.add(view, f"limb-{name}", bone, P([at(0, 1), at(1, 1), at(1, -1), at(0, -1)]), "black", z=z)

    def apples(view, spots, z=20):
        for i, (bone, x, y) in enumerate(spots):
            a.add(view, f"apple-{i + 1}", bone, E(x, y, 0.09, 0.09), "black", role="detail", z=z)

    def arcs(view, strokes, z=21):
        for i, (bone, x, y, w, deg) in enumerate(strokes):
            c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
            a.add(view, f"arc-{i + 1}", bone, K([(x + px * c - py * s, y + px * s + py * c) for px, py in ((-w / 2, 0), (-w / 4, w * 0.2), (w / 4, w * 0.2), (w / 2, 0))], w * 0.05, peak=0.5), "black", role="texture", z=z)

    if scale == "500":
        for view, crown in (("elevation", CROWN), ("front", CROWNF)):
            a.add(view, "trunk", "trunk", P([(-0.5, 0), (0.5, 0), (0.17, 1.6), (0.1, 3.0), (-0.1, 3.0), (-0.17, 1.6)]), "black", z=3)
            mass(view, "crown", crown, 10, tone=(6, 10, [(1.3, 3.2), (1.8, 4.4), (1.4, 5.2)]), dark=(9, 0, [(-1.7, 3.0), (0, 3.25), (1.7, 3.0)]))
        mass("plan", "crown", CROWNP, 10, tone=(6, 12, [(-0.5, -1.6), (1.2, -1.2), (1.9, 0.4)]))
        return
    fine = scale == "100"
    for view in ("elevation", "front"):
        if fine:
            a.add(view, "leader", "ld", P([(-0.17, 1.55), (0.17, 1.55), (0.07, 3.8), (-0.1, 3.8)]), "white", z=3)
            a.add(view, "leader-dark", "ld", P([(-0.06, 2.35), (0.02, 2.2), (0.05, 1.56), (0.17, 1.55), (0.07, 3.8), (-0.1, 3.8), (-0.135, 2.5)]), "black", role="texture", z=3.1)
            a.add(view, "root-flare", "root-plate", G([(-0.64, 0), (-0.36, 0.09, "s"), (-0.21, 0.42), (0.21, 0.42), (0.34, 0.09, "s"), (0.61, 0)]), "white", z=4)
            a.add(view, "root-flare-dark", "root-plate", P([(0.0, 0), (0.61, 0), (0.34, 0.1), (0.21, 0.42), (0.03, 0.42), (0.09, 0.24)]), "black", role="texture", z=4.1)
            a.add(view, "trunk", "trunk", P([(-0.21, 0.36), (0.21, 0.36), (0.19, 1.64), (-0.19, 1.64)]), "white", z=5)
            a.add(view, "trunk-dark", "trunk", P([(0.03, 0.36), (0.21, 0.36), (0.19, 1.64), (0.04, 1.64), (0.1, 1.3), (0.0, 1.0), (0.08, 0.66)]), "black", role="texture", z=5.1)
            a.add(view, "bark-a", "trunk", K([(-0.12, 0.5), (-0.1, 0.8), (-0.13, 1.08)], 0.03, peak=0.3), "black", role="texture", z=5.2)
            a.add(view, "bark-b", "trunk", K([(-0.06, 1.0), (-0.08, 1.25), (-0.05, 1.5)], 0.025, peak=0.6), "black", role="texture", z=5.2)
        else:
            a.add(view, "leader", "ld", P([(-0.17, 1.55), (0.17, 1.55), (0.07, 3.8), (-0.1, 3.8)]), "black", z=3)
            a.add(view, "trunk", "trunk", P([(-0.62, 0), (0.6, 0), (0.21, 0.42), (0.19, 1.64), (-0.19, 1.64), (-0.21, 0.42)]), "white", z=5)
            a.add(view, "trunk-dark", "trunk", P([(0.0, 0), (0.6, 0), (0.21, 0.42), (0.19, 1.64), (0.02, 1.64)]), "black", role="texture", z=5.1)
    v = "elevation"
    limb(v, "w2", "sc-w2a", (0, 2.1), (-1.04, 4.04), 0.17, 0.1, 1)
    limb(v, "e2", "sc-e2a", (0, 2.3), (1.0, 4.37), 0.17, 0.1, 1)
    limb(v, "w1", "sc-w1a", (0, 1.55), (-1.38, 2.71), 0.22, 0.13, 2)
    limb(v, "e1", "sc-e1a", (0, 1.6), (1.5, 2.77), 0.22, 0.13, 2)
    mass(v, "core-up", CORE, 10, fill="tone-dark")
    mass(v, "top", TOP, 11, tone=(3, 6, [(0.2, 5.3), (0.8, 5.6)]))
    mass(v, "w2", W2, 12, tone=(3, 5, [(-1.5, 4.4), (-1.0, 5.0)]) if fine else None)
    mass(v, "e2", E2, 13, tone=(3, 5, [(1.5, 4.5), (2.0, 5.1)]))
    mass(v, "core-low", LOW, 14, fill="tone-light", dark=(3, 0, [(-0.5, 3.2), (0.5, 3.25)]))
    mass(v, "w1", W1, 15, tone=(4, 0, [(-2.6, 3.0), (-1.8, 3.0), (-1.0, 3.5)]) if fine else None, dark=(5, 7, [(-1.9, 2.7)]))
    mass(v, "e1", E1, 16, tone=(3, 7, [(1.2, 3.2), (2.0, 3.0), (2.7, 3.4)]), dark=(5, 7, [(1.9, 2.7)]))
    v = "front"
    limb(v, "w1", "sc-w1a", (0, 1.55), (-0.22, 2.71), 0.2, 0.13, 2)
    limb(v, "e1", "sc-e1a", (0, 1.6), (0.24, 2.77), 0.2, 0.13, 2)
    mass(v, "w1", W1F, 10)
    mass(v, "w2", W2F, 11, tone=(3, 5, [(1.7, 4.5), (2.0, 5.0)]))
    mass(v, "core-up", CORE, 12, fill="tone-dark")
    mass(v, "top", TOPF, 13, tone=(3, 6, [(0.2, 5.3), (0.8, 5.6)]))
    mass(v, "e2", E2F, 14, tone=(3, 5, [(-1.2, 4.5), (-0.9, 5.1)]) if fine else None)
    mass(v, "e1", E1F, 15, tone=(5, 8, [(1.6, 3.1), (1.9, 3.7)]), dark=(8, 11, [(-1.4, 2.75), (0, 2.65), (1.5, 2.75)]))
    v = "plan"
    mass(v, "w1", W1P, 10, tone=(6, 9, [(-2.4, -1.3), (-1.2, -1.8)]) if fine else None)
    mass(v, "e1", E1P, 11, tone=(3, 9, [(0.9, -1.6), (2.0, -1.2), (2.5, 0.2)]))
    mass(v, "w2", W2P, 12, tone=(4, 6, [(-1.8, 1.1), (-1.1, 1.3)]) if fine else None)
    mass(v, "e2", E2P, 13, tone=(3, 6, [(1.2, -1.8), (1.9, -1.3)]))
    mass(v, "top", TOPP, 14, tone=(3, 6, [(0.3, -0.6), (0.7, 0.2)]))
    if fine:
        apples("elevation", [("fol-top", -0.9, 5.55), ("fol-w2", -2.2, 4.85), ("fol-e2", 1.0, 5.35), ("fol-w1", -1.9, 3.8), ("fol-w1", -2.9, 3.4), ("fol-e1", 2.2, 3.9), ("fol-e1", 1.2, 3.5)])
        arcs("elevation", [("fol-top", -0.3, 5.9, 0.7, 5), ("fol-w2", -1.9, 5.25, 0.7, 30), ("fol-e2", 1.2, 5.5, 0.65, 20), ("fol-w1", -2.2, 3.95, 0.7, 15), ("fol-e1", 1.5, 3.95, 0.7, 10)])
        apples("front", [("fol-top", -0.8, 5.5), ("fol-w2", 1.2, 5.1), ("fol-e2", -1.9, 5.2), ("fol-e2", -1.2, 4.5), ("fol-e1", -1.8, 3.6), ("fol-e1", 0.3, 3.8)])
        arcs("front", [("fol-top", -0.3, 5.9, 0.7, 5), ("fol-w2", 1.1, 5.4, 0.65, 25), ("fol-e2", -1.9, 5.55, 0.65, 25), ("fol-e1", -1.0, 3.95, 0.75, 8)])
        apples("plan", [("fol-top", -0.5, 0.5), ("fol-w2", -1.6, 1.9), ("fol-e2", 1.2, -1.0), ("fol-w1", -2.4, 0.2), ("fol-e1", 1.6, 1.6)])
        arcs("plan", [("fol-w1", -2.3, 1.2, 0.7, 40), ("fol-e1", 1.6, 2.2, 0.7, -10), ("fol-top", -0.5, 0.9, 0.6, 25)])
    else:
        apples("elevation", [("fol-w2", -2.0, 4.9), ("fol-w1", -2.3, 3.6), ("fol-top", -0.7, 5.6)])
        apples("front", [("fol-e2", -1.8, 5.1), ("fol-e1", -1.5, 3.6), ("fol-top", -0.7, 5.6)])
        apples("plan", [("fol-w1", -2.3, 0.4), ("fol-w2", -1.6, 1.8), ("fol-top", -0.5, 0.5)])


def model(m, scale):
    W, T, D = "white", "tone-light", "tone-dark"
    m.material = "apple-bark"
    if scale == "500":
        m.ext("root-flare", "root-plate", "black", "top", [(2.4 * z, 2.4 * x) for z, x in HEXAGON], 0, 0.42, taper=(1, 0.42))
        m.ext("trunk", "trunk", "black", "top", HEXAGON, 0.36, 3.0, taper=(1, 0.55))
        m.material = "apple-leaf-shade"
        m.ball("under", "ld", "black", (0, 2.7, 0), (2.6, 0.4, 2.4))
        m.material = "apple-leaf-sun"
        for name, x, y, z, r, ry, swatch in (("w", -1.7, 3.6, 0, 1.7, 1.3, W), ("e", 1.7, 3.6, 0, 1.68, 1.3, T), ("n", 0, 3.6, 1.6, 1.45, 1.3, T), ("s", 0, 3.6, -1.6, 1.45, 1.3, W), ("top", 0, 5.0, 0, 1.5, 1.35, W)):
            m.ball(f"lobe-{name}", "ld", swatch, (x, y, z), (r, ry, r))
        return
    fine = scale == "100"
    ring = OCTAGON if fine else HEXAGON
    proud = 0.006 if fine else 0.012
    m.ext("root-flare", "root-plate", "white", "top", [(3 * z, 3 * x) for z, x in ring], 0, 0.42, taper=(1, 0.36))
    m.ext("trunk", "trunk", "white", "top", ring, 0.36, 1.64)
    shade = [(-0.2 - proud, 0.12), (-0.12, 0.2 + proud), (0.12, 0.2 + proud), (0.2 + proud, 0.12), (0.19, 0.11), (0.115, 0.19), (-0.115, 0.19), (-0.19, 0.11)] if fine else [(-0.105, 0.18), (0.105, 0.18), (0.21, 0), (0.21 + proud, 0), (0.105 + proud, 0.18 + proud), (-0.105, 0.18 + proud)]
    m.ext("trunk-shade", "trunk", "black", "top", shade, 0.36, 1.64, role="texture", flags=["texture"])
    m.ext("leader", "ld", "white" if fine else "black", "top", [(0.85 * z, 0.85 * x) for z, x in ring], 1.6, 3.8, taper=(1, 0.5))
    m.material = "apple-bark-young"
    for name, bone, base, tip, r0, r1 in LIMBS:
        at = lambda t: tuple(base[i] + (tip[i] - base[i]) * t for i in range(3))
        if fine:
            m.cap(f"limb-{name}", bone, "white", base, at(0.6), r0, r0 + (r1 - r0) * 0.6)
            m.cap(f"limb-{name}-dark", bone, "black", at(0.4), tip, r0 + (r1 - r0) * 0.4 + 0.006, r1 + 0.006)
        else:
            m.cap(f"limb-{name}", bone, "black", base, tip, r0, r1)
    m.material = "apple-leaf-shade"
    m.ball("core-up", "fol-core-up", D, (0, 4.6, 0), (1.3, 0.75, 1.3))
    m.ball("core-low", "fol-core-low", T, (0, 3.5, 0), (1.3, 0.75, 1.3))
    if fine:
        m.ball("core-low-under", "fol-core-low", "black", (0, 3.0, 0), (1.1, 0.35, 1.1))
        unders = [("w1", -2.2, -0.3, 0.85), ("w1", -1.3, -1.7, 0.85), ("e1", 2.2, 0.3, 0.85), ("e1", 1.3, 1.8, 0.85)]
        lobes = {
            "w1": [(-2.3, 3.3, -0.3, 1.05, W), (-1.3, 3.3, -2.0, 1.05, W), (-1.2, 3.3, 1.7, 1.05, T)],
            "e1": [(2.3, 3.35, 0.3, 1.05, T), (1.3, 3.3, 2.0, 1.05, T), (1.2, 3.3, -1.7, 1.05, W)],
            "w2": [(-1.6, 4.8, 1.5, 1.0, W), (-2.0, 4.55, 1.1, 0.75, W), (-1.2, 4.7, 2.0, 0.75, T)],
            "e2": [(1.5, 4.95, -1.5, 1.0, W), (2.0, 4.7, -1.1, 0.72, T), (1.2, 4.8, -2.0, 0.75, W)],
            "top": [(-0.5, 5.56, 0.2, 0.9, W), (0.6, 5.45, 0, 0.92, T)],
        }
        fruit = [("top", 0, (-0.3, 0.6, -0.74)), ("w2", 0, (-0.3, 0.5, 0.8)), ("e2", 0, (0.3, 0.4, -0.87)), ("w1", 0, (-0.6, 0.3, -0.75)), ("w1", 2, (-0.4, 0.3, 0.87)), ("e1", 0, (0.7, 0.4, -0.6)), ("e1", 2, (0.3, 0.3, -0.9))]
    else:
        unders = [("w1", -1.8, -0.2, 1.3), ("e1", 1.8, 0.2, 1.3)]
        lobes = {
            "w1": [(-1.95, 3.35, -1.5, 1.42, W), (-1.75, 3.35, 1.4, 1.4, W)],
            "e1": [(1.95, 3.35, 1.6, 1.4, T), (1.75, 3.35, -1.4, 1.4, T)],
            "w2": [(-1.6, 4.75, 1.5, 1.15, W)],
            "e2": [(1.5, 4.9, -1.5, 1.15, T)],
            "top": [(-0.5, 5.56, 0.2, 0.9, W), (0.6, 5.45, 0, 0.92, T)],
        }
        fruit = [("top", 0, (-0.3, 0.6, -0.74)), ("w2", 0, (-0.3, 0.5, 0.8)), ("w1", 0, (-0.6, 0.3, -0.75))]
    for i, (name, x, z, r) in enumerate(unders):
        m.ball(f"under-{name}-{i + 1}", f"fol-{name}", "black", (x, 2.62, z), (r, 0.3, r))
    m.material = "apple-leaf-sun"
    for name, balls in lobes.items():
        for i, (x, y, z, r, swatch) in enumerate(balls):
            m.ball(f"lobe-{name}-{i + 1}", f"fol-{name}", swatch, (x, y, z), (r, r * (0.92 if fine or name == "top" else 0.75), r))
    m.material = "apple-fruit"
    for i, (name, lobe, d) in enumerate(fruit):
        x, y, z, r, _ = lobes[name][lobe]
        n = math.sqrt(sum(v * v for v in d))
        m.ball(f"apple-{i + 1}", f"fol-{name}", "black", (x + d[0] / n * r, y + d[1] / n * r * (0.92 if fine or name == "top" else 0.75), z + d[2] / n * r), (0.09, 0.09, 0.09), role="detail")
