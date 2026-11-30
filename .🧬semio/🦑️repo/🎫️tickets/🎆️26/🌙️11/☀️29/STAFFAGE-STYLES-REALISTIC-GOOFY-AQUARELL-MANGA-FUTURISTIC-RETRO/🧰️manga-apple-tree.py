"""🌳️ Manga apple tree, drawn by hand: scalloped leaf masses in white, screentone and spot black, a white trunk with a jagged black shadow plane, black apples with a white glint."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the apple tree: every bump joint, branch and apple typed in rest-pose metres; nothing derived from the realistic shapes. Each leaf mass hangs on its own foliage bone, so the crown sways as the realistic one does.",
    "Von Hand für den Manga-Stil auf dem Rig des Apfelbaums gezeichnet: jedes Buckelgelenk, jeder Ast und jeder Apfel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Jede Laubmasse hängt an ihrem eigenen Laubknochen, die Krone schwankt also wie die realistische.",
)
DECISIONS = {
    "essence": text(
        "A tree as manga draws it: seven cloud-like leaf masses with a scalloped pen contour (round bumps, sharp cusps), white where the upper-left light falls, 20 % screentone on the turned-away side, 50 % for the masses deep in the crown and pure black under the canopy; white trunk and scaffold limbs with a jagged black shadow plane; apples are black spots with a white glint.",
        "Ein Baum, wie Manga ihn zeichnet: sieben wolkige Laubmassen mit gebuckelter Federkontur (runde Buckel, scharfe Kerben), weiß, wo das Licht von oben links fällt, 20-%-Rasterfolie auf der abgewandten Seite, 50 % für die Massen tief in der Krone und reines Schwarz unter dem Kronendach; weißer Stamm und Gerüstäste mit gezackter schwarzer Schattenfläche; Äpfel sind schwarze Punkte mit weißem Glanzlicht.",
    ),
    "proportions": text(
        "Height, crown spread in both directions, trunk girth and the height of the first fork are the measured ones; the crown is gathered into fewer, larger, rounder masses and the root flare is drawn a little bolder.",
        "Höhe, Kronenausladung in beiden Richtungen, Stammumfang und die Höhe der ersten Gabelung sind die gemessenen; die Krone ist zu weniger, größeren, runderen Massen zusammengefasst und der Wurzelanlauf etwas kräftiger gezeichnet.",
    ),
    "simplified": text(
        "Foliage is seven masses instead of single leaves, with a few leaf-shaped pen ticks and bump arcs; each limb is one tapered quadrilateral that turns black where the crown shades it; bark is a few tapered strokes; about twenty apples stand for the crop.",
        "Das Laub sind sieben Massen statt einzelner Blätter, mit wenigen blattförmigen Federhäkchen und Buckelbögen; jeder Ast ist ein verjüngtes Viereck, das schwarz wird, wo die Krone ihn beschattet; die Borke sind wenige auslaufende Striche; etwa zwanzig Äpfel stehen für den Behang.",
    ),
    "omitted": text("Single leaves, twigs, the second scaffold segments and fruit spurs inside the crown, lenticels and the knot hole.", "Einzelne Blätter, Zweige, die zweiten Gerüstastabschnitte und Fruchtspieße im Kroneninneren, Lentizellen und das Astloch."),
}


def run(joints, start, end):
    n = len(joints)
    out = [joints[start % n]]
    i = start % n
    while i != end % n:
        i = (i + 1) % n
        out.append(joints[i])
    return out


def mass(a, view, name, bone, joints, z, fill="white", tone=None, dark=None, tone_swatch="tone-light"):
    add = {"elevation": a.el, "front": a.fr, "plan": a.pl}[view]
    add(f"mass-{name}", bone, S(joints), fill, z=z)
    if tone is not None:
        start, end, inner = tone
        add(f"mass-{name}-tone", bone, S(run(joints, start, end) + inner), tone_swatch, role="texture", z=z + 0.1)
    if dark is not None:
        start, end, inner = dark
        add(f"mass-{name}-dark", bone, S(run(joints, start, end) + inner), "black", role="texture", z=z + 0.2)


def apple(a, view, name, bone, x, y, z):
    add = {"elevation": a.el, "front": a.fr, "plan": a.pl}[view]
    add(f"apple-{name}", bone, E(x, y, 0.09, 0.09), "black", role="detail", z=z + 0.5)
    add(f"apple-{name}-glint", bone, E(x - 0.03, y + 0.032, 0.028, 0.028), "white", role="texture", z=z + 0.6)


def leaf(a, view, name, bone, x, y, deg, z, size=0.3):
    add = {"elevation": a.el, "front": a.fr, "plan": a.pl}[view]
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    add(f"leaf-{name}", bone, K([(x, y), (x + size * 0.5 * c - size * 0.12 * s, y + size * 0.5 * s + size * 0.12 * c), (x + size * c, y + size * s)], size * 0.3, peak=0.4), "black", role="texture", z=z + 0.4)


def bump(a, view, name, bone, x, y, w, z, deg=0):
    add = {"elevation": a.el, "front": a.fr, "plan": a.pl}[view]
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    pts = [(-w / 2, 0), (-w / 4, w * 0.2), (w / 4, w * 0.2), (w / 2, 0)]
    add(f"bump-{name}", bone, K([(x + px * c - py * s, y + px * s + py * c) for px, py in pts], w * 0.045, peak=0.5), "black", role="texture", z=z + 0.4)


def limb(a, view, name, bone, base, tip, w0, w1, z, dark_from=0.55):
    add = {"elevation": a.el, "front": a.fr, "plan": a.pl}[view]
    dx, dy = tip[0] - base[0], tip[1] - base[1]
    length = math.hypot(dx, dy)
    nx, ny = -dy / length, dx / length
    if ny < 0:
        nx, ny = -nx, -ny
    at = lambda t, o: (base[0] + dx * t + nx * o * (w0 + (w1 - w0) * t) / 2, base[1] + dy * t + ny * o * (w0 + (w1 - w0) * t) / 2)
    add(f"limb-{name}", bone, P([at(0, 1), at(1, 1), at(1, -1), at(0, -1)]), "white", z=z)
    add(f"limb-{name}-under", bone, P([at(0, -0.15), at(dark_from, 0.1), at(dark_from, -1), at(0, -1)]), "black", role="texture", z=z + 0.1)
    add(f"limb-{name}-dark", bone, P([at(dark_from - 0.12, 1), at(1, 1), at(1, -1), at(dark_from, -1), at(dark_from, 0.1)]), "black", role="texture", z=z + 0.1)


def trunk(a, view):
    add = {"elevation": a.el, "front": a.fr}[view]
    add("leader", "ld", P([(-0.17, 1.55), (0.17, 1.55), (0.07, 3.8), (-0.1, 3.8)]), "white", z=3)
    add("leader-dark", "ld", P([(-0.06, 2.35), (0.02, 2.2), (0.05, 1.56), (0.17, 1.55), (0.07, 3.8), (-0.1, 3.8), (-0.135, 2.5)]), "black", role="texture", z=3.1)
    add("root-flare", "root-plate", G([(-0.64, 0), (-0.36, 0.09, "s"), (-0.21, 0.42), (0.21, 0.42), (0.34, 0.09, "s"), (0.61, 0)]), "white", z=4)
    add("root-flare-dark", "root-plate", G([(0.0, 0), (0.61, 0), (0.34, 0.09, "s"), (0.21, 0.42), (0.03, 0.42), (0.09, 0.24), (-0.02, 0.13)]), "black", role="texture", z=4.1)
    add("trunk", "trunk", P([(-0.21, 0.36), (0.21, 0.36), (0.19, 1.64), (-0.19, 1.64)]), "white", z=5)
    add("trunk-dark", "trunk", P([(0.03, 0.36), (0.21, 0.36), (0.19, 1.64), (0.04, 1.64), (0.09, 1.38), (0.0, 1.2), (0.08, 0.98), (0.01, 0.8), (0.07, 0.58)]), "black", role="texture", z=5.1)
    add("bark-a", "trunk", K([(-0.12, 0.5), (-0.1, 0.8), (-0.13, 1.08)], 0.022, peak=0.3), "black", role="texture", z=5.2)
    add("bark-b", "trunk", K([(-0.05, 1.0), (-0.07, 1.25), (-0.04, 1.5)], 0.018, peak=0.6), "black", role="texture", z=5.2)
    add("bark-c", "trunk", K([(-0.15, 1.2), (-0.14, 1.4), (-0.16, 1.56)], 0.014, peak=0.4), "black", role="texture", z=5.2)


def draw(a):
    v = "elevation"
    limb(a, v, "w2", "sc-w2a", (0, 2.1), (-1.04, 4.04), 0.17, 0.1, 1, dark_from=0.3)
    limb(a, v, "e2", "sc-e2a", (0, 2.3), (1.0, 4.37), 0.17, 0.1, 1, dark_from=0.25)
    limb(a, v, "w1", "sc-w1a", (0, 1.55), (-1.38, 2.71), 0.22, 0.13, 2)
    limb(a, v, "e1", "sc-e1a", (0, 1.6), (1.5, 2.77), 0.22, 0.13, 2)
    trunk(a, v)
    mass(a, v, "core-up", "fol-core-up", [(-1.3, 4.3), (-1.2, 4.9), (-0.6, 5.25), (0.2, 5.3), (0.9, 5.1), (1.3, 4.5), (0.9, 3.95), (0.1, 3.8), (-0.7, 3.9)], 10, fill="tone-dark")
    top = [(-1.72, 5.2), (-1.6, 5.7), (-1.05, 6.02), (-0.4, 6.17), (0.35, 6.17), (1.0, 6.05), (1.55, 5.72), (1.8, 5.25), (1.2, 4.95), (0.4, 4.9), (-0.5, 4.92), (-1.2, 4.95)]
    mass(a, v, "top", "fol-top", top, 11, tone=(5, 10, [(-0.1, 5.3), (0.5, 5.42), (0.9, 5.72)]))
    w2 = [(-2.8, 4.3), (-2.75, 4.9), (-2.4, 5.4), (-1.8, 5.72), (-1.1, 5.78), (-0.5, 5.5), (-0.3, 4.9), (-0.6, 4.2), (-1.3, 3.85), (-2.1, 3.8)]
    mass(a, v, "w2", "fol-w2", w2, 12, tone=(5, 9, [(-1.9, 4.3), (-1.3, 4.5), (-0.9, 5.0)]))
    e2 = [(0.25, 4.9), (0.45, 5.5), (1.0, 5.9), (1.7, 5.95), (2.3, 5.6), (2.65, 5.0), (2.7, 4.4), (2.1, 3.95), (1.3, 3.9), (0.6, 4.2)]
    mass(a, v, "e2", "fol-e2", e2, 13, tone=(4, 8, [(1.4, 4.4), (1.9, 4.7), (2.1, 5.2)]))
    low = [(-1.3, 3.2), (-1.2, 3.8), (-0.5, 4.2), (0.4, 4.2), (1.1, 3.9), (1.3, 3.3), (0.8, 2.8), (0, 2.7), (-0.8, 2.8)]
    mass(a, v, "core-low", "fol-core-low", low, 14, fill="tone-light", dark=(5, 0, [(-0.7, 3.25), (0.0, 3.12), (0.7, 3.3)]))
    w1 = [(-3.25, 2.9), (-3.25, 3.5), (-2.95, 4.0), (-2.3, 4.28), (-1.5, 4.3), (-0.8, 4.0), (-0.35, 3.4), (-0.5, 2.8), (-1.1, 2.45), (-1.9, 2.3), (-2.7, 2.4)]
    mass(a, v, "w1", "fol-w1", w1, 15, tone=(5, 0, [(-2.8, 3.02), (-2.1, 2.95), (-1.5, 3.15), (-1.0, 3.6)]), dark=(7, 10, [(-2.0, 2.6), (-1.2, 2.7)]))
    e1 = [(0.35, 3.4), (0.8, 4.0), (1.5, 4.3), (2.3, 4.33), (2.95, 4.0), (3.21, 3.5), (3.21, 2.9), (2.7, 2.4), (1.9, 2.3), (1.1, 2.45), (0.5, 2.8)]
    mass(a, v, "e1", "fol-e1", e1, 16, tone=(4, 10, [(1.0, 3.1), (1.7, 3.0), (2.4, 3.2), (2.8, 3.6)]), dark=(6, 10, [(1.2, 2.75), (2.0, 2.65), (2.8, 2.8)]))
    for name, bone, z, spots in (
        ("top", "fol-top", 11, [(-0.9, 5.55), (0.3, 5.78), (1.25, 5.3)]),
        ("w2", "fol-w2", 12, [(-2.25, 4.85), (-1.2, 5.25), (-1.6, 4.2)]),
        ("e2", "fol-e2", 13, [(1.0, 5.35), (2.25, 4.95), (1.6, 4.3)]),
        ("core-low", "fol-core-low", 14, [(-0.1, 3.75)]),
        ("w1", "fol-w1", 15, [(-2.9, 3.45), (-1.9, 3.8), (-1.0, 3.25), (-2.35, 3.0)]),
        ("e1", "fol-e1", 16, [(1.2, 3.55), (2.2, 3.9), (2.95, 3.3), (1.85, 3.12)]),
    ):
        for i, (x, y) in enumerate(spots):
            apple(a, v, f"{name}-{i + 1}", bone, x, y, z)
    for name, bone, z, x, y, deg in (
        ("top-1", "fol-top", 11, -0.55, 5.9, 20), ("top-2", "fol-top", 11, 0.55, 5.6, -30), ("top-3", "fol-top", 11, -1.3, 5.35, 60),
        ("w2-1", "fol-w2", 12, -1.95, 5.3, 35), ("w2-2", "fol-w2", 12, -2.45, 4.45, 80), ("w2-3", "fol-w2", 12, -0.95, 4.75, -40),
        ("e2-1", "fol-e2", 13, 0.75, 5.0, 70), ("e2-2", "fol-e2", 13, 1.45, 5.6, 10), ("e2-3", "fol-e2", 13, 2.2, 4.4, -50),
        ("w1-1", "fol-w1", 15, -2.6, 3.75, 40), ("w1-2", "fol-w1", 15, -1.45, 3.95, 5), ("w1-3", "fol-w1", 15, -1.75, 3.3, -35), ("w1-4", "fol-w1", 15, -2.95, 3.0, 100),
        ("e1-1", "fol-e1", 16, 0.75, 3.55, 75), ("e1-2", "fol-e1", 16, 1.6, 3.95, 15), ("e1-3", "fol-e1", 16, 2.5, 3.5, -40), ("e1-4", "fol-e1", 16, 1.45, 3.25, -15),
        ("core-low-1", "fol-core-low", 14, -0.7, 3.75, 30), ("core-low-2", "fol-core-low", 14, 0.45, 3.8, -20),
    ):
        leaf(a, v, name, bone, x, y, deg, z)
    for name, bone, z, x, y, w, deg in (
        ("top-1", "fol-top", 11, -0.9, 5.82, 0.5, 25), ("top-2", "fol-top", 11, 0.0, 5.98, 0.55, 0), ("w2-1", "fol-w2", 12, -2.2, 5.1, 0.5, 40), ("w2-2", "fol-w2", 12, -1.5, 5.45, 0.5, 10),
        ("e2-1", "fol-e2", 13, 0.95, 5.6, 0.5, 30), ("e2-2", "fol-e2", 13, 1.5, 5.15, 0.45, 5), ("w1-1", "fol-w1", 15, -2.75, 3.6, 0.5, 50), ("w1-2", "fol-w1", 15, -2.0, 4.02, 0.55, 12), ("w1-3", "fol-w1", 15, -1.2, 3.72, 0.45, -10),
        ("e1-1", "fol-e1", 16, 1.05, 3.85, 0.5, 35), ("e1-2", "fol-e1", 16, 1.85, 4.08, 0.55, 5), ("e1-3", "fol-e1", 16, 2.0, 3.5, 0.45, 0),
    ):
        bump(a, v, name, bone, x, y, w, z, deg)

    v = "front"
    limb(a, v, "w2", "sc-w2a", (0, 2.1), (0.8, 3.3), 0.17, 0.1, 1, dark_from=0.4)
    limb(a, v, "e2", "sc-e2a", (0, 2.3), (-0.75, 3.4), 0.17, 0.1, 1, dark_from=0.35)
    limb(a, v, "w1", "sc-w1a", (0, 1.55), (-0.5, 2.72), 0.2, 0.13, 2)
    limb(a, v, "e1", "sc-e1a", (0, 1.6), (0.55, 2.7), 0.22, 0.14, 2)
    trunk(a, v)
    w1 = [(-2.9, 2.9), (-2.9, 3.5), (-2.4, 4.0), (-1.6, 4.3), (-0.6, 4.35), (0.4, 4.3), (1.4, 4.25), (2.2, 3.9), (2.5, 3.4), (2.4, 2.8), (1.8, 2.45), (1.0, 2.32), (0.1, 2.36), (-0.8, 2.32), (-1.7, 2.36), (-2.4, 2.5)]
    mass(a, v, "w1", "fol-w1", w1, 10, fill="tone-light", dark=(9, 15, [(-1.9, 2.72), (-1.0, 2.62), (0.0, 2.68), (1.0, 2.62), (1.9, 2.75)]))
    mass(a, v, "core-up", "fol-core-up", [(-1.3, 4.3), (-1.2, 4.9), (-0.6, 5.25), (0.2, 5.3), (0.9, 5.1), (1.3, 4.5), (0.9, 3.95), (0.1, 3.8), (-0.7, 3.9)], 11, fill="tone-dark")
    top = [(-1.95, 5.2), (-1.8, 5.7), (-1.2, 6.0), (-0.4, 6.14), (0.4, 6.14), (1.2, 6.0), (1.8, 5.7), (1.95, 5.2), (1.2, 4.95), (0.4, 4.9), (-0.5, 4.92), (-1.2, 4.95)]
    mass(a, v, "top", "fol-top", top, 12, tone=(5, 10, [(-0.1, 5.3), (0.6, 5.42), (1.1, 5.7)]))
    e2 = [(-2.8, 4.4), (-2.75, 5.0), (-2.3, 5.5), (-1.6, 5.78), (-0.9, 5.7), (-0.4, 5.2), (-0.3, 4.5), (-0.8, 4.0), (-1.6, 3.85), (-2.3, 3.95)]
    mass(a, v, "e2", "fol-e2", e2, 13, tone=(4, 8, [(-1.5, 4.35), (-1.0, 4.6), (-0.85, 5.1)]))
    w2 = [(0.3, 4.6), (0.5, 5.2), (1.0, 5.65), (1.7, 5.75), (2.35, 5.4), (2.75, 4.9), (2.75, 4.3), (2.2, 3.9), (1.4, 3.85), (0.7, 4.1)]
    mass(a, v, "w2", "fol-w2", w2, 13, tone=(4, 8, [(1.5, 4.35), (2.0, 4.6), (2.15, 5.05)]))
    low = [(-1.3, 3.2), (-1.2, 3.8), (-0.5, 4.2), (0.4, 4.2), (1.1, 3.9), (1.3, 3.3), (0.8, 2.8), (0, 2.7), (-0.8, 2.8)]
    mass(a, v, "core-low", "fol-core-low", low, 14, fill="tone-light")
    e1 = [(-2.5, 3.0), (-2.3, 3.6), (-1.6, 3.95), (-0.7, 4.05), (0.2, 4.0), (1.1, 4.1), (1.9, 4.2), (2.55, 3.9), (2.9, 3.4), (2.9, 2.85), (2.4, 2.45), (1.6, 2.32), (0.7, 2.4), (-0.2, 2.32), (-1.1, 2.37), (-1.9, 2.5)]
    mass(a, v, "e1", "fol-e1", e1, 15, tone=(7, 0, [(-1.8, 3.05), (-0.9, 2.95), (0.0, 3.05), (0.9, 2.98), (1.7, 3.15), (2.3, 3.5)]), dark=(9, 15, [(-1.2, 2.7), (-0.3, 2.62), (0.6, 2.72), (1.5, 2.62), (2.3, 2.75)]))
    for name, bone, z, spots in (
        ("top", "fol-top", 12, [(-1.1, 5.5), (0.2, 5.75), (1.4, 5.3)]),
        ("e2", "fol-e2", 13, [(-2.2, 4.9), (-1.3, 5.3), (-1.8, 4.25)]),
        ("w2", "fol-w2", 13, [(1.0, 5.1), (2.3, 4.85), (1.3, 4.4)]),
        ("e1", "fol-e1", 15, [(-1.9, 3.45), (-0.8, 3.7), (0.4, 3.55), (1.5, 3.8), (2.5, 3.3), (-0.4, 3.1), (1.2, 3.2)]),
        ("w1", "fol-w1", 10, [(-2.7, 3.6), (2.2, 3.1)]),
    ):
        for i, (x, y) in enumerate(spots):
            apple(a, v, f"{name}-{i + 1}", bone, x, y, z)
    for name, bone, z, x, y, deg in (
        ("top-1", "fol-top", 12, -0.6, 5.85, 20), ("top-2", "fol-top", 12, 0.7, 5.6, -30), ("top-3", "fol-top", 12, -1.5, 5.3, 60),
        ("e2-1", "fol-e2", 13, -1.9, 5.35, 35), ("e2-2", "fol-e2", 13, -2.45, 4.5, 80), ("e2-3", "fol-e2", 13, -0.9, 4.9, -40),
        ("w2-1", "fol-w2", 13, 0.75, 4.75, 70), ("w2-2", "fol-w2", 13, 1.5, 5.4, 10), ("w2-3", "fol-w2", 13, 2.3, 4.35, -50),
        ("e1-1", "fol-e1", 15, -2.05, 3.1, 85), ("e1-2", "fol-e1", 15, -1.3, 3.65, 25), ("e1-3", "fol-e1", 15, -0.2, 3.72, -10), ("e1-4", "fol-e1", 15, 0.9, 3.8, 20), ("e1-5", "fol-e1", 15, 2.0, 3.55, -35), ("e1-6", "fol-e1", 15, 0.4, 3.2, -15),
    ):
        leaf(a, v, name, bone, x, y, deg, z)
    for name, bone, z, x, y, w, deg in (
        ("top-1", "fol-top", 12, -1.0, 5.78, 0.5, 25), ("top-2", "fol-top", 12, 0.0, 5.95, 0.55, 0), ("e2-1", "fol-e2", 13, -2.2, 5.15, 0.5, 40), ("e2-2", "fol-e2", 13, -1.5, 5.48, 0.5, 10),
        ("w2-1", "fol-w2", 13, 0.95, 5.35, 0.5, 30), ("w2-2", "fol-w2", 13, 1.6, 5.0, 0.45, 5), ("e1-1", "fol-e1", 15, -1.7, 3.7, 0.5, 30), ("e1-2", "fol-e1", 15, -0.5, 3.82, 0.55, 5), ("e1-3", "fol-e1", 15, 0.7, 3.78, 0.5, -5), ("e1-4", "fol-e1", 15, 1.8, 3.95, 0.5, 10),
    ):
        bump(a, v, name, bone, x, y, w, z, deg)

    v = "plan"
    shadow = lambda joints: [(x + 0.15, y - 0.15) for x, y in joints]
    w1 = [(-3.25, -0.8), (-3.25, 0.2), (-3.0, 1.1), (-2.5, 1.9), (-1.9, 2.5), (-1.1, 2.72), (-0.3, 2.4), (0.2, 1.6), (0.3, 0.6), (0.2, -0.5), (0.3, -1.5), (-0.1, -2.3), (-0.8, -2.84), (-1.6, -2.84), (-2.4, -2.5), (-2.95, -1.7)]
    mass(a, v, "w1", "fol-w1", w1, 1, tone=(9, 15, [(-2.6, -1.5), (-1.9, -2.05), (-1.1, -2.15), (-0.4, -1.6), (-0.2, -0.8)]))
    e1 = [(-0.3, 0.4), (-0.2, 1.4), (0.2, 2.2), (0.9, 2.75), (1.7, 2.84), (2.5, 2.5), (3.0, 1.8), (3.21, 0.9), (3.21, 0.0), (3.0, -1.0), (2.6, -1.9), (1.9, -2.5), (1.1, -2.65), (0.3, -2.2), (-0.2, -1.4), (-0.3, -0.5)]
    mass(a, v, "e1", "fol-e1", e1, 2, tone=(7, 13, [(0.6, -1.7), (1.3, -1.95), (2.0, -1.6), (2.5, -0.9), (2.75, 0.0)]))
    low = [(-1.75, 0), (-1.4, 1.05), (-0.55, 1.65), (0.55, 1.65), (1.4, 1.05), (1.75, 0), (1.4, -1.05), (0.55, -1.65), (-0.55, -1.65), (-1.4, -1.05)]
    a.pl("mass-core-low-cast", "fol-core-low", S(shadow(low)), "black", role="texture", z=2.9)
    mass(a, v, "core-low", "fol-core-low", low, 3, fill="tone-light")
    w2 = [(-2.75, 1.0), (-2.6, 1.9), (-1.9, 2.5), (-1.0, 2.45), (-0.4, 1.8), (-0.35, 0.9), (-0.9, 0.2), (-1.8, 0.05), (-2.5, 0.4)]
    a.pl("mass-w2-cast", "fol-w2", S(shadow(w2)), "black", role="texture", z=3.9)
    mass(a, v, "w2", "fol-w2", w2, 4, tone=(4, 8, [(-2.0, 0.55), (-1.3, 0.7), (-0.9, 1.3)]))
    e2 = [(0.35, -1.4), (0.45, -0.5), (1.0, 0.1), (1.9, 0.15), (2.55, -0.4), (2.7, -1.3), (2.3, -2.2), (1.5, -2.6), (0.7, -2.2)]
    a.pl("mass-e2-cast", "fol-e2", S(shadow(e2)), "black", role="texture", z=4.9)
    mass(a, v, "e2", "fol-e2", e2, 5, tone=(4, 8, [(1.1, -1.9), (1.7, -1.9), (2.1, -1.3), (2.1, -0.6)]))
    up = [(-1.4, 0.2), (-1.0, 1.2), (0, 1.6), (1.0, 1.2), (1.4, 0.2), (1.0, -0.8), (0, -1.2), (-1.0, -0.8)]
    mass(a, v, "core-up", "fol-core-up", up, 6, fill="tone-light")
    top = [(-1.1, 0), (-0.75, 0.8), (0.1, 1.1), (0.9, 0.65), (1.1, -0.2), (0.6, -0.95), (-0.3, -1.1), (-0.9, -0.7)]
    a.pl("mass-top-cast", "fol-top", S(shadow(top)), "black", role="texture", z=6.9)
    mass(a, v, "top", "fol-top", top, 7, tone=(3, 7, [(-0.5, -0.6), (0.1, -0.55), (0.5, 0.0)]))
    a.pl("trunk", "root-plate", E(0, 0, 0.2, 0.2), "black", z=9)
    a.pl("trunk-core", "root-plate", E(0, 0, 0.09, 0.09), "white", role="detail", z=9.1)
    for name, bone, z, spots in (
        ("top", "fol-top", 7, [(-0.5, 0.45), (0.45, 0.2)]),
        ("w2", "fol-w2", 4, [(-2.1, 1.7), (-1.3, 2.0), (-2.2, 0.9)]),
        ("e2", "fol-e2", 5, [(1.6, -0.3), (2.3, -0.9), (0.9, -1.2)]),
        ("w1", "fol-w1", 1, [(-2.9, 0.3), (-2.4, -1.3), (-1.2, -2.3), (-0.3, 1.9), (-0.1, -1.5)]),
        ("e1", "fol-e1", 2, [(0.6, 2.2), (1.6, 2.4), (2.6, 1.5), (2.9, 0.3), (2.3, 0.9), (1.5, 1.7)]),
    ):
        for i, (x, y) in enumerate(spots):
            apple(a, v, f"{name}-{i + 1}", bone, x, y, z)
    for name, bone, z, x, y, deg in (
        ("top-1", "fol-top", 7, -0.2, 0.75, 20), ("top-2", "fol-top", 7, -0.8, -0.1, 80), ("top-3", "fol-top", 7, 0.3, 0.55, -35),
        ("w2-1", "fol-w2", 4, -1.7, 2.1, 25), ("w2-2", "fol-w2", 4, -2.45, 1.3, 75), ("w2-3", "fol-w2", 4, -0.9, 1.9, -30),
        ("e2-1", "fol-e2", 5, 0.8, -0.6, 60), ("e2-2", "fol-e2", 5, 1.3, -0.15, 10), ("e2-3", "fol-e2", 5, 2.2, -0.35, -40),
        ("w1-1", "fol-w1", 1, -2.9, -0.5, 95), ("w1-2", "fol-w1", 1, -2.7, 1.2, 60), ("w1-3", "fol-w1", 1, -1.4, 2.45, 10), ("w1-4", "fol-w1", 1, -2.0, -0.8, 120), ("w1-5", "fol-w1", 1, -1.6, -1.5, -20),
        ("e1-1", "fol-e1", 2, 0.1, 1.8, 70), ("e1-2", "fol-e1", 2, 1.2, 2.55, 10), ("e1-3", "fol-e1", 2, 2.2, 2.2, -30), ("e1-4", "fol-e1", 2, 2.9, 1.1, -70), ("e1-5", "fol-e1", 2, 1.9, 1.2, 40),
    ):
        leaf(a, v, name, bone, x, y, deg, z)
