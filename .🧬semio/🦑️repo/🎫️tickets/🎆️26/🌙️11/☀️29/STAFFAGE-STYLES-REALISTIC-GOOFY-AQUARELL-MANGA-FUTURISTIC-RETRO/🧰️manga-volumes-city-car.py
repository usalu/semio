"""🚗️ Manga city car in 3D, modelled by hand: a boxy white shell of flat planes over a 20 % screentone lower body, black glass with white diagonal glints, black arches and blade-spoke wheels."""

DECISIONS = {
    "essence": text(
        "The hatchback of the manga drawing as a body: flat-planed white shell, the body below the shoulder crease in 20 % screentone, glass as spot-black plates with white diagonal glints, black wheel arches, sill, grille and intake, wheels with five swept black blades on a white rim.",
        "Der Kompaktwagen der Manga-Zeichnung als Körper: weiße Karosserie aus ebenen Flächen, der Wagenkörper unter der Schulterkante in 20-%-Rasterfolie, Glas als schwarze Platten mit weißen diagonalen Glanzstreifen, schwarze Radhäuser, Schweller, Grill und Lufteinlass, Räder mit fünf geschwungenen schwarzen Klingen auf weißer Felge.",
    ),
    "proportions": text(
        "Length, width, height, wheelbase and wheel radius are the measured ones; the glasshouse is a four-sided frustum with the drawn rake of windscreen and hatch and the drawn tumblehome.",
        "Länge, Breite, Höhe, Radstand und Radradius sind die gemessenen; das Glashaus ist ein vierseitiger Stumpf mit der gezeichneten Neigung von Frontscheibe und Heckklappe und dem gezeichneten Seiteneinzug.",
    ),
    "simplified": text(
        "Body and glasshouse are three boxy lofts; windows, glints, lamps, grille, handles and door seams are flat plates standing a few millimetres proud; the wheel arches are black blocks through the body with the wheels standing 15 mm proud of the flank.",
        "Karosserie und Glashaus sind drei kantige Lofts; Scheiben, Glanzstreifen, Leuchten, Grill, Griffe und Türfugen sind flache Platten, die wenige Millimeter vorstehen; die Radhäuser sind schwarze Blöcke durch den Körper, die Räder stehen 15 mm vor der Flanke.",
    ),
    "omitted": text("Interior, engine, exhaust, wipers, fuel cap, the hollow of the arches and the cast shadow of the drawing.", "Innenraum, Motor, Auspuff, Wischer, Tankdeckel, der Hohlraum der Radhäuser und der Schlagschatten der Zeichnung."),
}

ARCH = [(-0.43, 0.2), (0.43, 0.2), (0.43, 0.42), (0.3, 0.63), (0.12, 0.73), (-0.12, 0.73), (-0.3, 0.63), (-0.43, 0.42)]
BLADE = [(0.03, 0.022), (0.1, 0.075), (0.186, 0.045), (0.19, -0.004), (0.11, 0.008), (0.035, -0.02)]
TILT = 16.8


def model(m):
    m.material = "paint"
    m.loft("lower-body", "chassis", "tone-light", "y", [(0, 0.2, 0, 1.88, 0.83), (0, 0.3, 0, 1.964, 0.86), (0, 0.62, 0, 1.964, 0.86)], exponent=8)
    m.loft("crease", "chassis", "black", "y", [(0, 0.6, 0, 1.9665, 0.8625), (0, 0.614, 0, 1.9665, 0.8625)], exponent=8, role="texture", flags=["texture"])
    m.loft("upper-body", "chassis", "white", "y", [(0, 0.6, 0, 1.964, 0.86), (-0.01, 0.72, 0, 1.945, 0.86), (-0.042, 0.79, 0, 1.902, 0.85), (-0.19, 0.86, 0, 1.69, 0.84), (-0.425, 0.975, 0, 1.375, 0.78)], exponent=8)
    m.loft("glasshouse", "chassis", "white", "y", [(-0.43, 0.97, 0, 1.375, 0.78), (-0.535, 1.43, 0, 0.935, 0.645), (-0.56, 1.475, 0, 0.87, 0.61), (-0.6, 1.5, 0, 0.72, 0.5)], exponent=16)
    m.material = "plastic-trim"
    m.box("sill", "chassis", "black", (-0.075, 0.2375, 0), (1.67, 0.075, 1.726))
    for name, cx in (("f", 1.15), ("r", -1.3)):
        m.ext(f"arch-{name}", "chassis", "black", "side", [(cx + x, y) for x, y in ARCH], -0.864, 0.864)
    m.box("grille", "chassis", "black", (1.9, 0.667, 0), (0.11, 0.065, 0.74), role="detail")
    m.box("intake", "chassis", "black", (1.918, 0.335, 0), (0.096, 0.13, 1.0), role="detail")
    m.box("plate", "chassis", "white", (1.925, 0.495, 0), (0.086, 0.11, 0.52), role="detail")
    m.box("seam-front", "chassis", "black", (0.8, 0.5, 0), (0.008, 0.44, 1.728), role="texture", flags=["texture"])
    m.box("seam-rear", "chassis", "black", (-0.36, 0.5, 0), (0.008, 0.44, 1.728), role="texture", flags=["texture"])
    for side, s in (("l", 1), ("r", -1)):
        m.material = "plastic-trim"
        tail = m.ext("tail-lamp-l", "chassis", "black", "top", [(0.45, -1.8), (0.7, -1.7), (0.84, -1.7), (0.8, -1.87), (0.66, -1.95), (0.45, -1.962)], 0.65, 0.83, role="detail") if s > 0 else m.mirror(tail, "tail-lamp-r", "chassis")
        head = m.ext("head-lamp-l", "chassis", "white", "top", [(0.4, 1.8), (0.4, 1.945), (0.62, 1.93), (0.78, 1.84), (0.82, 1.7), (0.7, 1.7)], 0.665, 0.765, role="detail") if s > 0 else m.mirror(head, "head-lamp-r", "chassis")
        pupil = m.ball("head-lamp-pupil-l", "chassis", "black", (1.885, 0.714, 0.7), (0.035, 0.035, 0.035), role="texture") if s > 0 else m.mirror(pupil, "head-lamp-pupil-r", "chassis")
        mirror = m.ext("mirror-l", "chassis", "black", "side", [(0.62, 1.0), (0.66, 1.07), (0.76, 1.085), (0.81, 1.01), (0.7, 0.965)], 0.8, 0.95) if s > 0 else m.mirror(mirror, "mirror-r", "chassis")
        handle = m.box("handle-l", "chassis", "black", (-0.2, 0.9, 0.822), (0.2, 0.03, 0.03), role="texture") if s > 0 else m.mirror(handle, "handle-r", "chassis")
        m.material = "glass"
        pane = lambda id, points, a, b, swatch, role: m.ext(id, "chassis", swatch, "side", [(x, y - 0.975) for x, y in points], a, b, centre=(0, 0.975, 0.78), rot=[("x", -TILT)], role=role)
        rear = pane("glass-rear-l", [(-1.62, 1.0), (-1.38, 1.4), (-0.42, 1.42), (-0.42, 1.0)], -0.03, 0.006, "black", "glazing") if s > 0 else m.mirror(rear, "glass-rear-r", "chassis")
        front = pane("glass-front-l", [(-0.3, 1.0), (-0.3, 1.42), (0.3, 1.42), (0.78, 1.0)], -0.03, 0.006, "black", "glazing") if s > 0 else m.mirror(front, "glass-front-r", "chassis")
        g1 = pane("glint-rear-a-l", [(-1.1, 1.0), (-0.96, 1.0), (-0.77, 1.4), (-0.91, 1.4)], 0, 0.009, "white", "texture") if s > 0 else m.mirror(g1, "glint-rear-a-r", "chassis")
        g2 = pane("glint-rear-b-l", [(-0.87, 1.0), (-0.82, 1.0), (-0.63, 1.4), (-0.68, 1.4)], 0, 0.009, "white", "texture") if s > 0 else m.mirror(g2, "glint-rear-b-r", "chassis")
        g3 = pane("glint-front-a-l", [(-0.14, 1.0), (0.0, 1.0), (0.195, 1.41), (0.055, 1.41)], 0, 0.009, "white", "texture") if s > 0 else m.mirror(g3, "glint-front-a-r", "chassis")
        g4 = pane("glint-front-b-l", [(0.1, 1.0), (0.15, 1.0), (0.31, 1.335), (0.26, 1.335)], 0, 0.009, "white", "texture") if s > 0 else m.mirror(g4, "glint-front-b-r", "chassis")
    m.ext("windscreen", "chassis", "black", "front", [(0.04, -0.72), (0.04, 0.72), (0.66, 0.6), (0.66, -0.6)], -0.03, 0.006, centre=(0.95, 0.975, 0), rot=[("z", 49.8)], role="glazing")
    m.ext("windscreen-glint-a", "chassis", "white", "front", [(0.04, -0.42), (0.04, -0.24), (0.66, -0.05), (0.66, -0.23)], 0, 0.009, centre=(0.95, 0.975, 0), rot=[("z", 49.8)], role="texture")
    m.ext("windscreen-glint-b", "chassis", "white", "front", [(0.04, -0.15), (0.04, -0.09), (0.66, 0.1), (0.66, 0.04)], 0, 0.009, centre=(0.95, 0.975, 0), rot=[("z", 49.8)], role="texture")
    m.material = "paint"
    m.ext("hatch", "hatch", "white", "front", [(0, -0.8), (0, 0.8), (0.7, 0.62), (0.7, -0.62)], -0.03, 0.02, centre=(-1.88, 0.86, 0), rot=[("z", -35.7)])
    m.ext("spoiler", "hatch", "black", "side", [(-1.6, 1.468), (-1.46, 1.452), (-1.5, 1.42)], -0.6, 0.6, material="plastic-trim")
    m.ext("hatch-glass", "hatch", "black", "front", [(0.3, -0.7), (0.3, 0.7), (0.66, 0.6), (0.66, -0.6)], -0.037, -0.02, centre=(-1.88, 0.86, 0), rot=[("z", -35.7)], role="glazing", material="glass")
    m.ext("hatch-glint", "hatch", "white", "front", [(0.3, 0.2), (0.3, 0.32), (0.66, 0.5), (0.66, 0.38)], -0.04, -0.03, centre=(-1.88, 0.86, 0), rot=[("z", -35.7)], role="texture", material="glass")
    m.ext("bonnet", "bonnet", "white", "top", [(-0.76, 0), (-0.76, 0.62), (-0.56, 0.88), (0, 0.93), (0.56, 0.88), (0.76, 0.62), (0.76, 0)], -0.01, 0.02, centre=(0.95, 0.975, 0), rot=[("z", -11.5)])
    for side, s in (("l", 1), ("r", -1)):
        m.ext(f"bonnet-crease-{side}", "bonnet", "black", "top", [(s * 0.33 + 0.007 * u, 0.5 + 0.4 * v) for u, v in ((0, -1), (1, -0.2), (0, 1), (-1, 0.1))], 0.018, 0.023, centre=(0.95, 0.975, 0), rot=[("z", -11.5)], role="texture", flags=["texture"])
    for name, cx in (("f", 1.15), ("r", -1.3)):
        bone = f"wheel-{name}"
        for side, s in (("l", 1), ("r", -1)):
            tyre = m.rev(f"tyre-{name}-l", bone, "black", (cx, 0.3, 0), (0, 0, 1), [(0.66, 0), (0.66, 0.28), (0.68, 0.3), (0.855, 0.3), (0.875, 0.28), (0.875, 0)], material="rubber") if s > 0 else m.mirror(tyre, f"tyre-{name}-r", bone)
            rim = m.rev(f"rim-{name}-l", bone, "white", (cx, 0.3, 0), (0, 0, 1), [(0.87, 0), (0.87, 0.195), (0.879, 0.195), (0.879, 0)], role="detail", material="alloy") if s > 0 else m.mirror(rim, f"rim-{name}-r", bone)
            hub = m.rev(f"hub-{name}-l", bone, "black", (cx, 0.3, 0), (0, 0, 1), [(0.875, 0), (0.875, 0.05), (0.886, 0.04), (0.886, 0)], role="detail", material="alloy") if s > 0 else m.mirror(hub, f"hub-{name}-r", bone)
            a, b = (0.877, 0.883) if s > 0 else (-0.883, -0.877)
            m.ext(f"spokes-{name}-{side}", bone, "black", "side", [(cx + x, 0.3 + y * s) for x, y in (BLADE if s > 0 else BLADE[::-1])], a, b, role="texture", material="alloy", repeat=(5, (0, 0, 1), 2 * math.pi / 5))
