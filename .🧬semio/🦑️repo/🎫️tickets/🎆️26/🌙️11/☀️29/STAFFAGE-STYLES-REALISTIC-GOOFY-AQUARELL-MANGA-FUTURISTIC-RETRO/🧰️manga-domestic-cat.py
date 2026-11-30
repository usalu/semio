"""🐈️ Manga domestic cat, drawn by hand: a white tabby with tapered black stripes, spiky cheek and chest fur, a large almond eye, black ear insides and tail tip, the far legs in screentone."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the domestic cat: every vertex typed in rest-pose metres; nothing derived from the realistic shapes. Every limb, tail and spine segment is its own shape on its own bone, so walking, stalking, sitting and stretching move the drawing.",
    "Von Hand für den Manga-Stil auf dem Rig der Hauskatze gezeichnet: jeder Punkt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Jeder Abschnitt von Gliedmaßen, Schwanz und Wirbelsäule ist eine eigene Form an ihrem eigenen Knochen, Gehen, Schleichen, Sitzen und Strecken bewegen also die Zeichnung.",
)
DECISIONS = {
    "essence": text(
        "A manga cat: a clean white silhouette with spiky fur tufts at cheek and chest, tabby stripes as tapered pen wedges, one large black almond eye with a white glint, black nose, ear insides and tail tip, whiskers as hair-thin tapered strokes; the far legs sit in 50 % screentone and the belly in 20 %.",
        "Eine Manga-Katze: eine klare weiße Silhouette mit stacheligen Fellbüscheln an Wange und Brust, Tigerstreifen als auslaufende Federkeile, ein großes schwarzes Mandelauge mit weißem Glanzpunkt, Nase, Ohrinneres und Schwanzspitze schwarz, Schnurrhaare als haarfeine auslaufende Striche; die fernen Beine liegen in 50-%-Rasterfolie, der Bauch in 20 %.",
    ),
    "proportions": text(
        "Body length, shoulder height, tail length and all joint positions are the measured ones; the eye and the ears are drawn larger, the cheeks carry fur tufts, the paws are slightly rounder; because the animal is only 15 mm long on paper its contour pen is halved (0.1 mm).",
        "Körperlänge, Schulterhöhe, Schwanzlänge und alle Gelenkpositionen sind die gemessenen; Auge und Ohren sind größer gezeichnet, die Wangen tragen Fellbüschel, die Pfoten sind etwas runder; weil das Tier auf dem Papier nur 15 mm lang ist, ist seine Konturfeder halbiert (0,1 mm).",
    ),
    "simplified": text(
        "Each limb segment is one plane; the coat pattern is a dozen stripes; the face is eye, nose, mouth stroke and two whiskers a side.",
        "Jeder Gliedmaßenabschnitt ist eine Fläche; die Fellzeichnung besteht aus einem Dutzend Streifen; das Gesicht sind Auge, Nase, Mundstrich und zwei Schnurrhaare je Seite.",
    ),
    "omitted": text("Toes and claws, pads, the tongue, single hairs and the eyelids.", "Zehen und Krallen, Ballen, die Zunge, einzelne Haare und die Augenlider."),
}

PENS = {"body": 0.1, "detail": 0.05}


def side(points, s):
    return points if s > 0 else mx(points)


def flank(points, s):
    return points if s > 0 else my(points)


def draw(a):
    # side elevation, facing right; the near legs (suffix n) are nearest
    for sfx, z, coat in (("f", 1.0, "tone-dark"), ("n", 5.0, "white")):
        a.el(f"thigh-h{sfx}", f"thigh-h{sfx}", G([(-0.04, 0.2), (-0.03, 0.25, "s"), (0.02, 0.262, "s"), (0.066, 0.23, "s"), (0.084, 0.172), (0.066, 0.132), (0.02, 0.142), (-0.022, 0.166)]), coat, z=z, region="coat-hindlimbs")
        a.el(f"shank-h{sfx}", f"shank-h{sfx}", G([(0.03, 0.17), (0.068, 0.136), (0.022, 0.094, "s"), (-0.02, 0.068), (-0.05, 0.098), (-0.008, 0.136, "s")]), coat, z=z + 0.01, region="coat-hindlimbs")
        a.el(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", P([(-0.053, 0.1), (-0.02, 0.092), (-0.008, 0.014), (-0.037, 0.01)]), coat, z=z + 0.02, region="coat-hindlimbs")
        a.el(f"paw-h{sfx}", f"paw-h{sfx}", G([(-0.039, 0.0), (0.008, 0.0), (0.016, 0.01, "s"), (0.004, 0.027, "s"), (-0.037, 0.03)]), coat, z=z + 0.03, region="coat-hindlimbs")
        a.el(f"scapula-f{sfx}", f"scapula-f{sfx}", G([(0.232, 0.25), (0.262, 0.261, "s"), (0.3, 0.236), (0.306, 0.19), (0.27, 0.174), (0.24, 0.2)]), coat, z=z, region="coat-forelimbs")
        a.el(f"humerus-f{sfx}", f"humerus-f{sfx}", P([(0.274, 0.214), (0.302, 0.18), (0.229, 0.118), (0.199, 0.15)]), coat, z=z + 0.01, region="coat-forelimbs")
        a.el(f"forearm-f{sfx}", f"forearm-f{sfx}", P([(0.198, 0.148), (0.235, 0.14), (0.237, 0.048), (0.21, 0.048)]), coat, z=z + 0.02, region="coat-forelimbs")
        a.el(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", P([(0.209, 0.06), (0.238, 0.058), (0.244, 0.012), (0.217, 0.01)]), coat, z=z + 0.03, region="coat-forelimbs")
        a.el(f"paw-f{sfx}", f"paw-f{sfx}", G([(0.215, 0.0), (0.258, 0.0), (0.266, 0.01, "s"), (0.254, 0.027, "s"), (0.216, 0.029)]), coat, z=z + 0.04, region="coat-forelimbs")
        if sfx == "n":
            a.el("thigh-stripe-a", "thigh-hn", K([(-0.012, 0.257), (0.0, 0.228), (0.004, 0.2)], 0.012, peak=0.15), "black", role="texture", z=5.3)
            a.el("thigh-stripe-b", "thigh-hn", K([(0.02, 0.262), (0.03, 0.234), (0.032, 0.208)], 0.012, peak=0.15), "black", role="texture", z=5.3)
            a.el("thigh-fold", "thigh-hn", K([(0.07, 0.218), (0.076, 0.185), (0.066, 0.15)], 0.006, peak=0.4), "black", role="texture", z=5.3)
            a.el("paw-toe-h", "paw-hn", P([(-0.004, 0.004), (-0.006, 0.016)], closed=False), "black", role="detail", z=5.3)
            a.el("paw-toe-f", "paw-fn", P([(0.246, 0.004), (0.244, 0.016)], closed=False), "black", role="detail", z=5.3)
            a.el("shoulder-stripe", "scapula-fn", K([(0.262, 0.26), (0.27, 0.234), (0.268, 0.21)], 0.011, peak=0.15), "black", role="texture", z=5.3)
    tail = [
        [(-0.02, 0.268), (-0.1, 0.27), (-0.1, 0.238), (-0.02, 0.232)],
        [(-0.092, 0.27), (-0.164, 0.285), (-0.157, 0.254), (-0.094, 0.238)],
        [(-0.154, 0.283), (-0.224, 0.306), (-0.215, 0.277), (-0.151, 0.255)],
        [(-0.213, 0.303), (-0.277, 0.329), (-0.269, 0.302), (-0.207, 0.279)],
    ]
    for i, quad in enumerate(tail):
        a.el(f"tail-{i + 1}", f"tail-{i + 1}", P(quad), "white", z=2.8 + i * 0.01, region="coat-tail")
    a.el("tail-tip", "tail-5", G([(-0.266, 0.326), (-0.316, 0.338, "s"), (-0.33, 0.328, "s"), (-0.318, 0.316, "s"), (-0.262, 0.303)]), "black", z=2.9)
    a.el("tail-ring-a", "tail-2", K([(-0.118, 0.276), (-0.114, 0.26), (-0.117, 0.245)], 0.013, peak=0.2), "black", role="texture", z=2.95)
    a.el("tail-ring-b", "tail-3", K([(-0.178, 0.291), (-0.172, 0.276), (-0.174, 0.262)], 0.012, peak=0.2), "black", role="texture", z=2.95)
    a.el("tail-ring-c", "tail-4", K([(-0.234, 0.312), (-0.227, 0.298), (-0.228, 0.286)], 0.011, peak=0.2), "black", role="texture", z=2.95)
    a.el("rump", "pelvis", G([(-0.046, 0.2), (-0.04, 0.254, "s"), (0.0, 0.268), (0.07, 0.268), (0.07, 0.142), (0.0, 0.152, "s")]), "white", z=3.0, region="coat-trunk")
    a.el("loin", "lumbar", G([(0.03, 0.268), (0.2, 0.266), (0.214, 0.2, "s"), (0.2, 0.123), (0.03, 0.142), (0.014, 0.2, "s")]), "white", z=3.01, region="coat-trunk")
    a.el("ribs", "thorax-a", G([(0.16, 0.267), (0.27, 0.263), (0.284, 0.19, "s"), (0.27, 0.118), (0.16, 0.124), (0.146, 0.19, "s")]), "white", z=3.02, region="coat-trunk")
    a.el("chest", "thorax-b", P([(0.23, 0.264), (0.3, 0.26), (0.32, 0.226), (0.303, 0.206), (0.318, 0.19), (0.298, 0.172), (0.31, 0.156), (0.288, 0.14), (0.23, 0.119)]), "white", z=3.03, region="coat-trunk")
    a.el("neck", "neck", P([(0.258, 0.264), (0.33, 0.308), (0.368, 0.246), (0.318, 0.18), (0.28, 0.2)]), "white", z=3.04, region="coat-trunk")
    a.el("belly-shade-loin", "lumbar", P([(0.03, 0.142), (0.2, 0.123), (0.2, 0.152), (0.03, 0.166)]), "tone-light", role="texture", z=3.5)
    a.el("belly-shade-ribs", "thorax-a", P([(0.16, 0.124), (0.27, 0.118), (0.27, 0.15), (0.16, 0.154)]), "tone-light", role="texture", z=3.5)
    for i, (bone, x) in enumerate((("lumbar", 0.085), ("lumbar", 0.125), ("lumbar", 0.165), ("thorax-a", 0.205), ("thorax-a", 0.24))):
        a.el(f"back-stripe-{i + 1}", bone, K([(x, 0.267), (x + 0.01, 0.238), (x + 0.006, 0.208)], 0.014, peak=0.15), "black", role="texture", z=3.6)
    a.el("throat-shade", "neck", P([(0.318, 0.18), (0.368, 0.246), (0.35, 0.247), (0.305, 0.196)]), "tone-light", role="texture", z=3.6)
    a.el("ear-far", "ear-f", P([(0.35, 0.304), (0.366, 0.352), (0.386, 0.306)]), "tone-dark", z=2)
    a.el("jaw", "jaw", G([(0.36, 0.252), (0.416, 0.253), (0.412, 0.238, "s"), (0.38, 0.231)]), "white", z=3.9, region="coat-head")
    a.el("head", "head", G([(0.325, 0.276), (0.345, 0.312, "s"), (0.385, 0.31, "s"), (0.415, 0.285), (0.429, 0.268), (0.424, 0.255), (0.4, 0.244), (0.386, 0.227), (0.371, 0.246), (0.353, 0.225), (0.345, 0.25), (0.326, 0.24)]), "white", z=4, region="coat-head")
    a.el("nose", "head", P([(0.419, 0.278), (0.429, 0.268), (0.42, 0.263)]), "black", role="texture", z=4.2)
    a.el("eye", "head", G([(0.376, 0.281), (0.391, 0.297, "s"), (0.409, 0.287), (0.394, 0.273, "s")]), "black", role="texture", z=4.2)
    a.el("eye-glint", "head", E(0.3885, 0.2885, 0.0042, 0.0042), "white", role="texture", z=4.3)
    a.el("eye-flick", "head", K([(0.378, 0.283), (0.368, 0.289), (0.36, 0.297)], 0.004, peak=0.2), "black", role="texture", z=4.2)
    a.el("mouth", "head", K([(0.424, 0.2565), (0.41, 0.251), (0.398, 0.2545)], 0.003, peak=0.5), "black", role="texture", z=4.2)
    a.el("whisker-a", "head", K([(0.412, 0.2605), (0.39, 0.251), (0.366, 0.237)], 0.003, peak=0.15), "black", role="texture", z=4.3)
    a.el("whisker-b", "head", K([(0.412, 0.2635), (0.388, 0.2625), (0.36, 0.258)], 0.003, peak=0.15), "black", role="texture", z=4.3)
    a.el("brow-stripe-a", "head", K([(0.352, 0.311), (0.358, 0.3), (0.356, 0.29)], 0.006, peak=0.2), "black", role="texture", z=4.2)
    a.el("brow-stripe-b", "head", K([(0.367, 0.313), (0.372, 0.303), (0.37, 0.295)], 0.005, peak=0.2), "black", role="texture", z=4.2)
    a.el("ear-near", "ear-n", P([(0.335, 0.3), (0.352, 0.354), (0.373, 0.307)]), "white", z=4.5, region="ears")
    a.el("ear-near-inside", "ear-n", P([(0.348, 0.308), (0.354, 0.334), (0.363, 0.311)]), "black", role="texture", z=4.6)

    # one body for the front elevation and the plan: lofts for trunk and limbs, revolved tail segments, so sitting, bowing and walking hold in both views
    spin = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
    tail_radii = [(0.017, 0.0145, 0.064), (0.0145, 0.0125, 0.064), (0.013, 0.0115, 0.063), (0.012, 0.0105, 0.059)]
    trunk = [
        ("rump", "pelvis", [(-0.05, -0.02, 0.012, 0.016), (-0.03, -0.035, 0.045, 0.04), (0.02, -0.055, 0.062, 0.048), (0.06, -0.065, 0.066, 0.05)]),
        ("loin", "lumbar", [(0, -0.052, 0.066, 0.052), (0.06, -0.055, 0.072, 0.063), (0.133, -0.058, 0.072, 0.06)]),
        ("ribs", "thorax-a", [(0, -0.055, 0.072, 0.062), (0.068, -0.052, 0.072, 0.058)]),
        ("chest", "thorax-b", [(0, -0.05, 0.072, 0.056), (0.04, -0.04, 0.066, 0.05), (0.066, -0.03, 0.05, 0.036), (0.075, -0.028, 0.02, 0.02)]),
        ("neck", "neck", [(0, 0, 0.045, 0.036), (0.04, 0, 0.04, 0.034), (0.072, 0, 0.036, 0.034)]),
    ]
    hind = [("thigh", [(-0.02, 0, 0.04, 0.02), (0.03, 0, 0.05, 0.024), (0.098, 0, 0.03, 0.018)]), ("shank", [(0, 0, 0.026, 0.016), (0.104, 0, 0.016, 0.012)]), ("metatarsus", [(0, 0, 0.016, 0.013), (0.07, 0, 0.014, 0.013)]), ("paw", [(-0.012, 0, 0.012, 0.016), (0.02, 0, 0.012, 0.017), (0.034, 0, 0.007, 0.012)])]
    fore = [("scapula", [(0, 0, 0.03, 0.016), (0.066, 0, 0.03, 0.018)]), ("humerus", [(0, 0, 0.026, 0.016), (0.09, 0, 0.02, 0.015)]), ("forearm", [(0, 0, 0.02, 0.015), (0.084, 0, 0.014, 0.013)]), ("metacarpus", [(0, 0, 0.014, 0.014), (0.04, 0, 0.013, 0.014)]), ("paw", [(-0.012, 0, 0.012, 0.017), (0.02, 0, 0.012, 0.018), (0.032, 0, 0.007, 0.012)])]
    for view, tail_z, hind_z, fore_z, trunk_z in (("front", 0.5, 1.0, 3.5, 3.0), ("plan", 2.0, 1.0, 1.0, 3.0)):
        for i, (r0, r1, length) in enumerate(tail_radii):
            a.add(view, f"tail-{i + 1}", f"tail-{i + 1}", R([(-0.006, 0), (-0.006, r0), (length + 0.004, r1), (length + 0.004, 0)]), "white", z=tail_z + i * 0.01, region="coat-tail", solid=spin(f"tail-{i + 1}"))
        a.add(view, "tail-tip", "tail-5", R([(-0.006, 0), (-0.006, 0.0105), (0.036, 0.0095), (0.046, 0.006), (0.05, 0)]), "black", z=tail_z + 0.1, solid=spin("tail-5"))
        for i, (name, bone, sections) in enumerate(trunk):
            a.add(view, name, bone, L(sections), "white", z=trunk_z + i * 0.01, region="coat-trunk")
        for sfx in ("f", "n"):
            for i, (name, sections) in enumerate(hind):
                a.add(view, f"{name}-h{sfx}", f"{name}-h{sfx}", L(sections), "tone-dark" if view == "front" else "white", z=hind_z + i * 0.01, region="coat-hindlimbs")
            for i, (name, sections) in enumerate(fore):
                a.add(view, f"{name}-f{sfx}", f"{name}-f{sfx}", L(sections), "white", z=fore_z + i * 0.01, region="coat-forelimbs")

    # front elevation
    for sfx, s in (("f", 1), ("n", -1)):
        a.fr(f"paw-toe-a-{sfx}", f"paw-f{sfx}", P([(s * 0.029, 0.003), (s * 0.03, 0.015)], closed=False), "black", role="detail", z=3.6)
        a.fr(f"paw-toe-b-{sfx}", f"paw-f{sfx}", P([(s * 0.041, 0.003), (s * 0.04, 0.015)], closed=False), "black", role="detail", z=3.6)
        ear = "ear-f" if s > 0 else "ear-n"
        a.fr(f"ear-{sfx}", ear, P(side([(0.008, 0.304), (0.04, 0.354), (0.046, 0.294)], s)), "white", z=4.4, region="ears")
        a.fr(f"ear-inside-{sfx}", ear, P(side([(0.021, 0.308), (0.037, 0.333), (0.039, 0.304)], s)), "black", role="texture", z=4.5)
        a.fr(f"eye-{sfx}", "head", G(side([(0.007, 0.274), (0.02, 0.289, "s"), (0.034, 0.281), (0.021, 0.265, "s")], s)), "black", role="texture", z=4.6)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.02 - 0.003, 0.281, 0.0042, 0.0042), "white", role="texture", z=4.7)
        a.fr(f"whisker-a-{sfx}", "head", K([(s * 0.016, 0.25), (s * 0.04, 0.252), (s * 0.062, 0.259)], 0.003, peak=0.15), "black", role="texture", z=4.7)
        a.fr(f"whisker-b-{sfx}", "head", K([(s * 0.016, 0.246), (s * 0.04, 0.24), (s * 0.06, 0.231)], 0.003, peak=0.15), "black", role="texture", z=4.7)
        a.fr(f"brow-stripe-{sfx}", "head", K([(s * 0.013, 0.313), (s * 0.011, 0.304), (s * 0.012, 0.296)], 0.005, peak=0.2), "black", role="texture", z=4.6)
    a.fr("chest-ruff", "thorax-b", P([(-0.03, 0.2), (0.03, 0.2), (0.036, 0.158), (0.022, 0.166), (0.012, 0.136), (0, 0.16), (-0.012, 0.136), (-0.022, 0.166), (-0.036, 0.158)]), "white", role="detail", z=3.45)
    a.fr("jaw", "jaw", G([(-0.02, 0.242), (0.02, 0.242), (0.012, 0.23, "s"), (-0.012, 0.23, "s")]), "white", z=3.9, region="coat-head")
    a.fr("head", "head", G([(0, 0.316, "s"), (0.03, 0.308, "s"), (0.042, 0.285), (0.057, 0.263), (0.04, 0.259), (0.049, 0.24), (0.03, 0.239), (0.015, 0.23, "s"), (0, 0.228, "s"), (-0.015, 0.23, "s"), (-0.03, 0.239), (-0.049, 0.24), (-0.04, 0.259), (-0.057, 0.263), (-0.042, 0.285), (-0.03, 0.308, "s")]), "white", z=4, region="coat-head")
    a.fr("forehead-tuft", "head", P([(-0.016, 0.31), (-0.009, 0.335), (-0.004, 0.322), (0.001, 0.341), (0.006, 0.322), (0.012, 0.334), (0.017, 0.31)]), "white", z=4.45)
    a.fr("brow-stripe-m", "head", K([(0, 0.315), (0.001, 0.305), (0, 0.296)], 0.006, peak=0.2), "black", role="texture", z=4.6)
    a.fr("nose", "head", P([(-0.0055, 0.257), (0.0055, 0.257), (0, 0.25)]), "black", role="texture", z=4.6)
    a.fr("mouth", "head", G([(-0.011, 0.244), (-0.005, 0.2405, "s"), (0, 0.25), (0.005, 0.2405, "s"), (0.011, 0.244)], closed=False), "black", role="detail", z=4.6)

    # plan, seen from above
    for i, (bone, x) in enumerate((("tail-2", -0.116), ("tail-3", -0.176), ("tail-4", -0.232))):
        a.pl(f"tail-ring-{i + 1}", bone, P([(x - 0.006, 0.0135), (x + 0.006, 0.0135), (x + 0.004, -0.0135), (x - 0.004, -0.0135)]), "black", role="texture", z=2.2)
    for sfx, s in (("f", 1), ("n", -1)):
        ear = "ear-f" if s > 0 else "ear-n"
        a.pl(f"ear-{sfx}", ear, P(flank([(0.337, 0.012), (0.351, 0.046), (0.367, 0.016)], s)), "white", z=4.4, region="ears")
        a.pl(f"ear-inside-{sfx}", ear, P(flank([(0.346, 0.02), (0.352, 0.035), (0.359, 0.022)], s)), "black", role="texture", z=4.5)
        a.pl(f"whisker-a-{sfx}", "head", K([(0.408, s * 0.012), (0.404, s * 0.04), (0.39, s * 0.062)], 0.003, peak=0.15), "black", role="texture", z=4.6)
        a.pl(f"whisker-b-{sfx}", "head", K([(0.412, s * 0.01), (0.42, s * 0.035), (0.418, s * 0.058)], 0.003, peak=0.15), "black", role="texture", z=4.6)
        a.pl(f"brow-stripe-{sfx}", "head", K([(0.392, s * 0.012), (0.378, s * 0.014), (0.366, s * 0.012)], 0.006, peak=0.2), "black", role="texture", z=4.6)
        for i, (bone, x) in enumerate((("lumbar", 0.07), ("lumbar", 0.11), ("lumbar", 0.15), ("thorax-a", 0.19), ("thorax-a", 0.23), ("thorax-b", 0.268))):
            a.pl(f"back-stripe-{i + 1}-{sfx}", bone, K([(x, s * 0.003), (x - 0.007, s * 0.028), (x - 0.016, s * 0.05)], 0.013, peak=0.15), "black", role="texture", z=3.6)
    a.pl("flank-shade", "lumbar", G([(0.0, -0.052), (0.1, -0.063, "s"), (0.22, -0.06), (0.22, -0.04), (0.1, -0.043, "s"), (0.0, -0.034)]), "tone-light", role="texture", z=3.5)
    a.pl("spine", "lumbar", K([(0.0, 0), (0.12, 0.001), (0.25, 0)], 0.004, peak=0.5), "black", role="texture", z=3.6)
    a.pl("head", "head", G([(0.326, 0.028), (0.345, 0.041, "s"), (0.36, 0.057), (0.37, 0.04), (0.386, 0.048), (0.396, 0.03), (0.42, 0.016, "s"), (0.429, 0, "s"), (0.42, -0.016, "s"), (0.396, -0.03), (0.386, -0.048), (0.37, -0.04), (0.36, -0.057), (0.345, -0.041, "s"), (0.326, -0.028)]), "white", z=4, region="coat-head")
    a.pl("brow-stripe-m", "head", K([(0.396, 0), (0.38, 0.001), (0.364, 0)], 0.007, peak=0.2), "black", role="texture", z=4.6)
    a.pl("nose", "head", P([(0.42, 0.006), (0.429, 0), (0.42, -0.006)]), "black", role="texture", z=4.6)
