"""🐈️ Manga cat in 3D, modelled by hand: a white tabby of boxy lofts and tapered cones with spiky fur tufts, spot-black stripe slices, large black eyes with a glint and pyramid ears."""

DECISIONS = {
    "essence": text(
        "The white tabby of the manga drawing as a body: a lean trunk of boxy lofts, limbs as tapered cones, fur as sharp spikes (chest ruff, cheek tufts, forehead tuft), tabby marks as thin spot-black slices standing proud of the coat, a black tail tip and rings, large black eyes with a white glint, pyramid ears with a black inside, a 20 % screentone belly.",
        "Die weiße Tigerkatze der Manga-Zeichnung als Körper: schlanker Rumpf aus kantigen Lofts, Gliedmaßen als verjüngte Kegel, Fell als scharfe Spitzen (Brustkrause, Backenbüschel, Stirnbüschel), Tigerzeichnung als dünne schwarze Scheiben, die aus dem Fell vorstehen, schwarze Schwanzspitze und Ringe, große schwarze Augen mit weißem Glanzpunkt, Pyramidenohren mit schwarzem Inneren, Bauch in 20-%-Rasterfolie.",
    ),
    "proportions": text(
        "Length, shoulder height and width are the measured ones; the head is a wedge a little larger than life with eyes a fifth of its height, as the drawing has it.",
        "Länge, Schulterhöhe und Breite sind die gemessenen; der Kopf ist ein Keil, etwas größer als natürlich, mit Augen von einem Fünftel seiner Höhe, wie in der Zeichnung.",
    ),
    "simplified": text(
        "One solid per bone segment, overlapping at the joints; all four legs are white (the 50 % tone of the far legs in the side drawing is a depth cue of that view, not a coat colour); whiskers are four hair-thin cones.",
        "Ein Körper je Knochensegment, an den Gelenken überlappend; alle vier Beine sind weiß (die 50-%-Folie der abgewandten Beine in der Seitenzeichnung ist ein Tiefenhinweis jener Ansicht, keine Fellfarbe); die Schnurrhaare sind vier haarfeine Kegel.",
    ),
    "omitted": text("Toes, claws, mouth line, the eye flick, the second pair of whiskers and the single hairs of the coat.", "Zehen, Krallen, Maullinie, der Lidstrich, das zweite Schnurrhaarpaar und die einzelnen Haare des Fells."),
}

RUFF = [(0.2, -0.03), (0.2, 0.03), (0.158, 0.036), (0.166, 0.022), (0.136, 0.012), (0.16, 0), (0.136, -0.012), (0.166, -0.022), (0.158, -0.036)]


def model(m):
    m.material = "short-fur"
    m.loft("rump", "pelvis", "white", "x", [(-0.046, 0.232, 0, 0.02, 0.016), (-0.02, 0.215, 0, 0.045, 0.04), (0.03, 0.207, 0, 0.06, 0.048), (0.07, 0.205, 0, 0.063, 0.05)], exponent=3)
    m.loft("loin", "lumbar", "white", "x", [(0.03, 0.205, 0, 0.063, 0.05), (0.1, 0.197, 0, 0.07, 0.062), (0.2, 0.195, 0, 0.072, 0.06)], exponent=3)
    m.loft("ribs", "thorax-a", "white", "x", [(0.16, 0.195, 0, 0.072, 0.061), (0.27, 0.19, 0, 0.073, 0.058)], exponent=3)
    m.loft("chest", "thorax-b", "white", "x", [(0.23, 0.19, 0, 0.073, 0.057), (0.29, 0.195, 0, 0.066, 0.05), (0.312, 0.2, 0, 0.04, 0.034)], exponent=3)
    m.ext("chest-ruff", "thorax-b", "white", "front", RUFF, 0.296, 0.322, role="detail")
    m.cap("neck", "neck", "white", (0.285, 0.225, 0), (0.345, 0.27, 0), 0.042, 0.034)
    m.ball("belly-shade", "lumbar", "tone-light", (0.15, 0.142, 0), (0.11, 0.022, 0.05), role="texture")
    for i, (bone, x) in enumerate((("lumbar", 0.085), ("lumbar", 0.125), ("lumbar", 0.165), ("thorax-a", 0.205), ("thorax-a", 0.24), ("thorax-b", 0.27))):
        m.ball(f"back-stripe-{i + 1}", bone, "black", (x, 0.214, 0), (0.006, 0.0565, 0.0645), rot=[("z", -8)], role="texture", flags=["texture"])
    tail = [((-0.02, 0.25), (-0.1, 0.254), 0.018, 0.016), ((-0.096, 0.254), (-0.16, 0.269), 0.016, 0.0145), ((-0.157, 0.269), (-0.219, 0.291), 0.0145, 0.013), ((-0.213, 0.291), (-0.272, 0.315), 0.013, 0.012)]
    for i, (a, b, r0, r1) in enumerate(tail):
        m.cap(f"tail-{i + 1}", f"tail-{i + 1}", "white", (a[0], a[1], 0), (b[0], b[1], 0), r0, r1)
        if i > 0:
            mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
            d = ((b[0] - a[0]) * 0.07, (b[1] - a[1]) * 0.07)
            m.cap(f"tail-ring-{i}", f"tail-{i + 1}", "black", (mid[0] - d[0], mid[1] - d[1], 0), (mid[0] + d[0], mid[1] + d[1], 0), (r0 + r1) / 2 + 0.0015, (r0 + r1) / 2 + 0.0012, role="texture", flags=["texture"])
    m.cap("tail-tip", "tail-5", "black", (-0.268, 0.315, 0), (-0.318, 0.327, 0), 0.0125, 0.009)
    for sfx, s in (("f", 1), ("n", -1)):
        z = lambda v: s * v
        m.ball(f"thigh-h{sfx}", f"thigh-h{sfx}", "white", (0.022, 0.2, z(0.036)), (0.058, 0.068, 0.024), rot=[("z", -20)])
        m.ball(f"thigh-stripe-a-{sfx}", f"thigh-h{sfx}", "black", (0.003, 0.214, z(0.036)), (0.005, 0.05, 0.0262), rot=[("z", -20)], role="texture", flags=["texture"])
        m.ball(f"thigh-stripe-b-{sfx}", f"thigh-h{sfx}", "black", (0.03, 0.212, z(0.036)), (0.005, 0.05, 0.0262), rot=[("z", -20)], role="texture", flags=["texture"])
        m.cap(f"shank-h{sfx}", f"shank-h{sfx}", "white", (0.047, 0.15, z(0.04)), (-0.035, 0.085, z(0.034)), 0.022, 0.015)
        m.cap(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", "white", (-0.036, 0.09, z(0.034)), (-0.023, 0.02, z(0.034)), 0.016, 0.013)
        m.ball(f"paw-h{sfx}", f"paw-h{sfx}", "white", (-0.012, 0.014, z(0.034)), (0.027, 0.014, 0.016))
        m.ball(f"scapula-f{sfx}", f"scapula-f{sfx}", "white", (0.27, 0.215, z(0.038)), (0.034, 0.046, 0.02), rot=[("z", 35)])
        m.cap(f"humerus-f{sfx}", f"humerus-f{sfx}", "white", (0.287, 0.198, z(0.04)), (0.216, 0.137, z(0.04)), 0.022, 0.019)
        m.cap(f"forearm-f{sfx}", f"forearm-f{sfx}", "white", (0.217, 0.14, z(0.04)), (0.223, 0.055, z(0.034)), 0.019, 0.014)
        m.cap(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", "white", (0.223, 0.058, z(0.034)), (0.23, 0.02, z(0.034)), 0.014, 0.013)
        m.ball(f"paw-f{sfx}", f"paw-f{sfx}", "white", (0.24, 0.014, z(0.034)), (0.026, 0.014, 0.017))
        ear = f"ear-{sfx}"
        base = [(0.008, 0.362), (0.046, 0.372), (0.03, 0.335)]
        inside = [(0.018, 0.368), (0.041, 0.377), (0.031, 0.352)]
        flip = (lambda ring: ring) if s > 0 else (lambda ring: [(-p[0], p[1]) for p in ring][::-1])
        m.ext(f"ear-{sfx}", ear, "white", "top", flip(base), 0.296, 0.354, taper=(1, 0.02))
        m.ext(f"ear-inside-{sfx}", ear, "black", "top", flip(inside), 0.302, 0.338, taper=(1, 0.02), role="texture")
        m.cap(f"cheek-tuft-a-{sfx}", "head", "white", (0.365, 0.262, z(0.03)), (0.36, 0.26, z(0.057)), 0.012, 0, role="detail")
        m.cap(f"cheek-tuft-b-{sfx}", "head", "white", (0.375, 0.248, z(0.028)), (0.372, 0.238, z(0.05)), 0.011, 0, role="detail")
        m.ball(f"eye-{sfx}", "head", "black", (0.392, 0.283, z(0.0295)), (0.015, 0.016, 0.0065), rot=[("y", -s * 20)], role="detail", material="cornea")
        m.ball(f"eye-glint-{sfx}", "head", "white", (0.397, 0.2885, z(0.0335)), (0.004, 0.004, 0.003), role="texture", material="cornea")
        m.cap(f"whisker-{sfx}", "head", "black", (0.412, 0.258, z(0.012)), (0.39, 0.25, z(0.064)), 0.0012, 0.0004, role="texture", flags=["slender"])
        m.ball(f"brow-stripe-{sfx}", "head", "black", (0.372, 0.276, z(0.014)), (0.014, 0.0375, 0.004), role="texture", flags=["texture"])
        m.cap(f"forehead-tuft-{sfx}", "head", "white", (0.352, 0.3, z(0.009)), (0.35, 0.334, z(0.012)), 0.008, 0, role="detail")
    m.loft("head", "head", "white", "x", [(0.326, 0.262, 0, 0.03, 0.03), (0.35, 0.268, 0, 0.044, 0.043), (0.385, 0.27, 0, 0.04, 0.04), (0.412, 0.264, 0, 0.022, 0.022), (0.428, 0.262, 0, 0.008, 0.008)], exponent=2.6)
    m.cap("forehead-tuft-m", "head", "white", (0.352, 0.3, 0), (0.35, 0.341, 0), 0.009, 0, role="detail")
    m.ball("brow-stripe-m", "head", "black", (0.372, 0.276, 0), (0.016, 0.04, 0.005), role="texture", flags=["texture"])
    m.ball("jaw", "jaw", "white", (0.39, 0.243, 0), (0.028, 0.011, 0.02))
    m.ball("nose", "head", "black", (0.426, 0.266, 0), (0.005, 0.005, 0.006), role="detail", material="bare-skin")
