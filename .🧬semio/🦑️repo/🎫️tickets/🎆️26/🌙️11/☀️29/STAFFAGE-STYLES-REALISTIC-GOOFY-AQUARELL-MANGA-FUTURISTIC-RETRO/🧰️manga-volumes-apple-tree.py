"""🌳️ Manga apple tree in 3D, modelled by hand: scalloped cloud masses of white and screentone lobes with spot-black undersides, a square-cut white trunk with a jagged black shadow plane, black apples with a glint."""

DECISIONS = {
    "essence": text(
        "The apple tree of the manga drawing as a body: seven foliage masses, each a cluster of round lobes meeting in sharp cusps like the scalloped contour of the drawing, white towards the light and 20 % screentone on the side turned away, a 50 % mass deep in the crown, spot-black discs as the undersides of the lower tier, black apples with a white glint, a square-cut white trunk with a black shadow face and a jagged shadow edge.",
        "Der Apfelbaum der Manga-Zeichnung als Körper: sieben Laubmassen, jede ein Bündel runder Lappen, die sich wie die Bogenkontur der Zeichnung in scharfen Kerben treffen, weiß zum Licht und 20-%-Rasterfolie auf der abgewandten Seite, eine 50-%-Masse tief in der Krone, schwarze Scheiben als Unterseiten der unteren Etage, schwarze Äpfel mit weißem Glanzpunkt, ein kantig geschnittener weißer Stamm mit schwarzer Schattenfläche und gezackter Schattenkante.",
    ),
    "proportions": text(
        "Crown height, spread and depth and the trunk are the measured ones; the masses sit on their foliage bones where the three drawings place them: two wide half rings below, two side masses and a top above.",
        "Kronenhöhe, Ausladung und Tiefe sowie der Stamm sind die gemessenen; die Massen sitzen auf ihren Laubknochen, wo die drei Zeichnungen sie setzen: zwei breite Halbringe unten, zwei Seitenmassen und ein Wipfel oben.",
    ),
    "simplified": text(
        "Every lobe is one ellipsoid; trunk, root flare and leader are eight-sided prisms; the four scaffold limbs are tapered cones, white at the fork and black towards the crown.",
        "Jeder Lappen ist ein Ellipsoid; Stamm, Wurzelanlauf und Leittrieb sind achtseitige Prismen; die vier Gerüstäste sind verjüngte Kegel, weiß an der Gabel und schwarz zur Krone hin.",
    ),
    "omitted": text("Twigs, spurs, single leaves, the leaf strokes and contour bumps of the drawing and the limbs inside the crown.", "Zweige, Fruchtspieße, Einzelblätter, die Blattstriche und Konturbögen der Zeichnung und die Äste im Inneren der Krone."),
}

W, T, D = "white", "tone-light", "tone-dark"
MASSES = {
    "w1": ("fol-w1", [(-2.35, 3.32, -0.3, 0.95, W), (-1.5, 3.47, -0.2, 0.88, W), (-2.0, 3.3, -1.6, 0.9, W), (-1.9, 3.3, 1.3, 0.9, T), (-1.2, 3.25, -2.1, 0.85, W), (-1.1, 3.25, 1.95, 0.85, T), (-0.8, 3.5, -0.7, 0.8, W)]),
    "e1": ("fol-e1", [(2.35, 3.35, 0.3, 0.95, T), (1.5, 3.5, 0.2, 0.88, W), (2.0, 3.3, 1.7, 0.9, T), (1.9, 3.3, -1.3, 0.9, W), (1.2, 3.25, 2.15, 0.85, T), (1.1, 3.25, -1.95, 0.85, W), (0.8, 3.5, 0.7, 0.8, W)]),
    "w2": ("fol-w2", [(-1.6, 4.8, 1.5, 0.95, W), (-2.15, 4.6, 1.2, 0.72, W), (-1.0, 4.7, 1.0, 0.7, W), (-1.5, 4.6, 2.2, 0.7, T), (-1.5, 5.2, 1.35, 0.62, W)]),
    "e2": ("fol-e2", [(1.5, 4.95, -1.5, 0.95, W), (2.1, 4.75, -1.2, 0.68, T), (0.95, 4.85, -1.0, 0.7, W), (1.5, 4.75, -2.2, 0.7, W), (1.5, 5.36, -1.4, 0.62, W)]),
    "top": ("fol-top", [(0, 5.52, 0, 0.82, W), (-0.95, 5.45, 0.2, 0.78, W), (0.95, 5.4, -0.2, 0.8, T), (0.1, 5.4, 1.1, 0.8, T), (-0.1, 5.4, -1.1, 0.8, W)]),
}
UNDERSIDES = [("w1", "fol-w1", [(-2.3, -0.3), (-1.9, -1.55), (-1.8, 1.25), (-1.1, -2.0), (-1.0, 1.85)]), ("e1", "fol-e1", [(2.3, 0.3), (1.9, 1.65), (1.8, -1.25), (1.1, 2.05), (1.0, -1.85)])]
APPLES = [("w1", 0, (-0.6, 0.3, -0.75)), ("w1", 2, (-0.3, 0.2, -0.93)), ("w1", 3, (-0.4, 0.3, 0.87)), ("w1", 6, (0.2, 0.7, -0.68)), ("e1", 0, (0.7, 0.4, -0.6)), ("e1", 3, (0.3, 0.3, -0.9)), ("e1", 4, (0.2, 0.3, 0.93)), ("e1", 1, (-0.3, 0.8, -0.5)),
          ("w2", 0, (-0.3, 0.5, 0.8)), ("w2", 1, (-0.8, 0.3, -0.5)), ("e2", 0, (0.3, 0.4, -0.87)), ("e2", 1, (0.8, 0.2, 0.55)), ("top", 0, (-0.3, 0.6, -0.74)), ("top", 3, (0.3, 0.4, 0.87)), ("top", 1, (-0.7, 0.5, -0.5))]
OCTAGON = [(-0.2, -0.12), (-0.12, -0.2), (0.12, -0.2), (0.2, -0.12), (0.2, 0.12), (0.12, 0.2), (-0.12, 0.2), (-0.2, 0.12)]
JAG = [(0.03, 0.36), (0.13, 0.36), (0.13, 1.64), (0.04, 1.64), (0.09, 1.38), (0.0, 1.2), (0.08, 0.98), (0.01, 0.8), (0.07, 0.58)]
LIMBS = [("w1", "sc-w1a", (0, 1.55, 0), (-1.379, 2.707, -0.218), 0.11, 0.065), ("e1", "sc-e1a", (0, 1.6, 0), (1.497, 2.77, 0.237), 0.11, 0.065), ("w2", "sc-w2a", (-0.004, 2.1, 0), (-1.037, 4.042, 0.778), 0.085, 0.05), ("e2", "sc-e2a", (-0.006, 2.3, 0), (1.002, 4.367, -0.76), 0.085, 0.05)]


def model(m):
    m.material = "apple-bark"
    m.ext("root-flare", "root-plate", "white", "top", [(3 * z, 3 * x) for z, x in OCTAGON], 0, 0.42, taper=(1, 0.36))
    m.ext("trunk", "trunk", "white", "top", OCTAGON, 0.36, 1.64)
    m.ext("trunk-shade", "trunk", "black", "top", [(-0.204, 0.118), (-0.122, 0.204), (0.122, 0.204), (0.204, 0.118), (0.19, 0.11), (0.115, 0.19), (-0.115, 0.19), (-0.19, 0.11)], 0.36, 1.64, role="texture", flags=["texture"])
    m.ext("trunk-jag-l", "trunk", "black", "side", JAG, 0.19, 0.204, role="texture", flags=["texture"])
    m.ext("trunk-jag-r", "trunk", "black", "side", JAG, -0.204, -0.19, role="texture", flags=["texture"])
    m.ext("leader", "ld", "white", "top", [(0.85 * z, 0.85 * x) for z, x in OCTAGON], 1.6, 3.8, taper=(1, 0.5))
    m.ext("leader-shade", "ld", "black", "top", [(0.72 * z, 0.72 * x) for z, x in OCTAGON], 2.35, 3.8, taper=(1, 0.6), role="texture")
    m.material = "apple-bark-young"
    for name, bone, base, tip, r0, r1 in LIMBS:
        at = lambda t: tuple(base[i] + (tip[i] - base[i]) * t for i in range(3))
        m.cap(f"limb-{name}", bone, "white", base, at(0.6), r0, r0 + (r1 - r0) * 0.6)
        m.cap(f"limb-{name}-dark", bone, "black", at(0.45), tip, r0 + (r1 - r0) * 0.45 + 0.004, r1 + 0.004)
    m.material = "apple-leaf-shade"
    m.ball("core-up", "fol-core-up", D, (0, 4.6, 0), (1.3, 0.75, 1.3))
    m.ball("core-low", "fol-core-low", T, (0, 3.5, 0), (1.3, 0.75, 1.3))
    m.ball("core-low-under", "fol-core-low", "black", (0, 3.0, 0), (1.1, 0.35, 1.1))
    for name, bone, spots in UNDERSIDES:
        for i, (x, z) in enumerate(spots):
            m.ball(f"under-{name}-{i + 1}", bone, "black", (x, 2.62, z), (0.74, 0.3, 0.74))
    m.material = "apple-leaf-sun"
    for name, (bone, lobes) in MASSES.items():
        for i, (x, y, z, r, swatch) in enumerate(lobes):
            m.ball(f"lobe-{name}-{i + 1}", bone, swatch, (x, y, z), (r, r * 0.92, r))
    m.material = "apple-fruit"
    for i, (name, lobe, d) in enumerate(APPLES):
        bone, lobes = MASSES[name]
        x, y, z, r, _ = lobes[lobe]
        n = math.sqrt(sum(v * v for v in d))
        c = (x + d[0] / n * r, y + d[1] / n * r * 0.92, z + d[2] / n * r)
        m.ball(f"apple-{i + 1}", bone, "black", c, (0.09, 0.09, 0.09), role="detail")
        m.ball(f"apple-{i + 1}-glint", bone, "white", (c[0] + d[0] / n * 0.06 - 0.02, c[1] + d[1] / n * 0.06 + 0.035, c[2] + d[2] / n * 0.06), (0.03, 0.03, 0.03), role="texture")
