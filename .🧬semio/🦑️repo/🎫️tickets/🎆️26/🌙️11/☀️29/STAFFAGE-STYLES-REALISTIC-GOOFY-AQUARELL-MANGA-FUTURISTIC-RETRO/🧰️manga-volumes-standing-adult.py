"""🧍️ Manga adult in 3D, modelled by hand: spiky spot-black hair of cones with a white highlight ring, large black eyes set into a pointed face, a boxy white hoodie with screentone shadow planes, screentone jeans with spot-black shadow planes, black sneakers, folds as tapered spikes."""

DECISIONS = {
    "essence": text(
        "The figure of the manga drawing as a body: a pointed face with large black eyes under heavy lashes and a nose that is one sharp point, a spot-black hair mass of twenty cones with a white highlight ring, a boxy white hoodie whose side away from the light carries a 20 % screentone plane, 50 % screentone jeans with a spot-black shadow plane down every leg, black cuffs and hem band, black sneakers with a white sole and toe cap, every fold one tapered spike.",
        "Die Figur der Manga-Zeichnung als Körper: spitzes Gesicht mit großen schwarzen Augen unter schweren Wimpern und einer Nase aus einem scharfen Punkt, schwarze Haarmasse aus zwanzig Kegeln mit weißem Glanzring, kantiger weißer Kapuzenpulli, dessen lichtabgewandte Seite eine 20-%-Rasterfläche trägt, Jeans in 50-%-Rasterfolie mit schwarzer Schattenfläche an jedem Bein, schwarze Bündchen und Saumband, schwarze Turnschuhe mit weißer Sohle und Kappe, jede Falte ein auslaufender Dorn.",
    ),
    "proportions": text(
        "Standing height, shoulder width and limb lengths are the measured ones on the measured joints; the head is slightly enlarged and the eyes are about a fifth of the face height, the hair adds its spikes above the crown as in the drawing.",
        "Körperhöhe, Schulterbreite und Gliedmaßenlängen sind die gemessenen auf den gemessenen Gelenken; der Kopf ist leicht vergrößert, die Augen etwa ein Fünftel der Gesichtshöhe, das Haar setzt wie in der Zeichnung seine Spitzen über den Scheitel.",
    ),
    "simplified": text(
        "One boxy loft per segment, overlapping at the joints; shadow planes are slightly smaller lofts shifted to the side away from the light so they stand out as one crisp crescent plane; hands are a palm, a mitten of three fingers, an index finger and a thumb, each a flat slab on its own bone.",
        "Ein kantiger Loft je Segment, an den Gelenken überlappend; Schattenflächen sind etwas kleinere, zur lichtabgewandten Seite verschobene Lofts, die als eine klare Sichelfläche vorstehen; die Hände sind Handfläche, Fäustling aus drei Fingern, Zeigefinger und Daumen, je eine flache Scheibe auf eigenem Knochen.",
    ),
    "omitted": text("Finger joints, laces, seams, the zigzag of the hair highlight, the shoulder seams and the inner mouth.", "Fingergelenke, Schnürsenkel, Nähte, das Zickzack des Haarglanzes, die Schulternähte und das Mundinnere."),
}

CROWN = (-0.02, 1.662, 0)
SPIKES = [
    ((0.05, 1.742, 0.03), 0.036), ((0.015, 1.746, -0.05), 0.036), ((-0.035, 1.746, 0.04), 0.038), ((-0.092, 1.734, -0.03), 0.038), ((-0.055, 1.736, 0.098), 0.034), ((-0.045, 1.734, -0.1), 0.034),
    ((0.05, 1.732, 0.088), 0.032), ((0.055, 1.73, -0.086), 0.032), ((-0.01, 1.68, 0.132), 0.036), ((-0.01, 1.676, -0.132), 0.036), ((-0.03, 1.6, 0.118), 0.032), ((-0.03, 1.598, -0.118), 0.032),
    ((-0.142, 1.682, 0.03), 0.038), ((-0.138, 1.6, -0.03), 0.036), ((-0.108, 1.548, 0.04), 0.03), ((-0.13, 1.642, -0.074), 0.034), ((-0.126, 1.63, 0.082), 0.034), ((0.118, 1.702, 0.0), 0.03),
]
FRINGE = [((0.104, 1.618, 0.064), 0.026), ((0.106, 1.612, 0.014), 0.026), ((0.104, 1.62, -0.03), 0.026), ((0.1, 1.616, -0.068), 0.024), ((0.022, 1.566, 0.088), 0.022), ((0.022, 1.566, -0.088), 0.022)]
PALM = [(-0.034, 0.843), (0.036, 0.843), (0.042, 0.79), (0.038, 0.738), (-0.034, 0.738), (-0.04, 0.79)]
FINGERS = [(-0.034, 0.75), (0.016, 0.75), (0.018, 0.664), (0.0, 0.656), (-0.016, 0.668), (-0.03, 0.692)]
INDEX = [(0.014, 0.752), (0.038, 0.752), (0.037, 0.676), (0.027, 0.667), (0.017, 0.676)]
THUMB = [(0.026, 0.83), (0.054, 0.802), (0.058, 0.768), (0.046, 0.748), (0.034, 0.776)]
SHOE = [(-0.062, 0.0), (0.2, 0.0), (0.213, 0.02), (0.19, 0.052), (0.09, 0.088), (0.052, 0.118), (-0.046, 0.118), (-0.066, 0.06)]
SOLE = [(-0.064, 0.0), (0.206, 0.0), (0.211, 0.022), (-0.066, 0.022)]


def shade(sections, a, k):
    """🌗️ The shadow plane of a boxy loft: a boxier, smaller loft shifted to the corner away from the light (ahead and left), so only that corner stands proud."""
    return [(x + a * rx, y, z + a * rz, rx * k, rz * k) for x, y, z, rx, rz in sections]


def model(m):
    for sfx, s in (("l", 1), ("r", -1)):
        z = 0.085 * s
        m.material = "denim"
        thigh = [(0, 0.96, z, 0.09, 0.075), (0.005, 0.75, z, 0.078, 0.07), (0.003, 0.49, z, 0.06, 0.058)]
        shank = [(0.003, 0.52, z, 0.061, 0.057), (0, 0.3, z, 0.055, 0.05), (0, 0.07, z, 0.05, 0.043)]
        m.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark", "y", thigh, exponent=3)
        m.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark", "y", shank, exponent=3)
        m.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", shade(thigh, 0.15, 0.8), exponent=8, role="texture")
        m.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "black", "y", shade(shank, 0.15, 0.8), exponent=8, role="texture")
        m.cap(f"knee-fold-{sfx}", f"shank-{sfx}", "black", (0.04, 0.503, z - 0.05), (0.068, 0.49, z + 0.02), 0.006, 0, role="texture")
        m.cap(f"hem-fold-{sfx}", f"shank-{sfx}", "black", (0.02, 0.122, z - 0.042), (0.053, 0.104, z + 0.012), 0.005, 0, role="texture")
        m.material = "canvas-sneaker"
        a, b = (0.04, 0.134) if s > 0 else (-0.134, -0.04)
        m.ext(f"shoe-{sfx}", f"foot-{sfx}", "black", "side", SHOE, a, b)
        m.ext(f"sole-{sfx}", f"foot-{sfx}", "white", "side", SOLE, a - 0.003, b + 0.003, role="detail")
        m.ball(f"toe-cap-{sfx}", f"foot-{sfx}", "white", (0.168, 0.04, 0.087 * s), (0.042, 0.024, 0.0455), role="detail")
        z = 0.153 * s
        m.material = "fleece-sweatshirt"
        upper = [(0, 1.43, z, 0.044, 0.04), (0, 1.398, z, 0.062, 0.055), (0, 1.318, z, 0.064, 0.055), (0, 1.063, z, 0.052, 0.047)]
        fore = [(0, 1.104, z, 0.052, 0.046), (0, 1.054, z, 0.054, 0.047), (0, 0.848, z, 0.043, 0.04)]
        m.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "white", "y", upper, exponent=3)
        m.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", fore, exponent=3)
        m.loft(f"upper-arm-shade-{sfx}", f"arm-{sfx}", "tone-light", "y", shade(upper[1:], 0.15, 0.8), exponent=8, role="texture")
        m.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-light", "y", shade(fore, 0.15, 0.8), exponent=8, role="texture")
        m.loft(f"cuff-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 0.878, z, 0.047, 0.043), (0, 0.832, z, 0.045, 0.042)], exponent=3)
        m.cap(f"elbow-fold-{sfx}", f"forearm-{sfx}", "black", (-0.02, 1.108, z - 0.047 * s), (0.03, 1.085, z - 0.049 * s), 0.006, 0, role="texture")
        m.cap(f"shoulder-fold-{sfx}", f"arm-{sfx}", "black", (-0.045, 1.39, z + 0.052 * s), (0.02, 1.34, z + 0.056 * s), 0.006, 0, role="texture")
        m.material = "skin"
        a, b = (0.137, 0.169) if s > 0 else (-0.169, -0.137)
        m.ext(f"palm-{sfx}", f"hand-{sfx}", "white", "side", PALM, a, b)
        m.ext(f"fingers-{sfx}", f"middle-proximal-{sfx}", "white", "side", FINGERS, a + 0.002, b - 0.002)
        m.ext(f"index-{sfx}", f"index-proximal-{sfx}", "white", "side", INDEX, a + 0.002, b - 0.002)
        m.ext(f"thumb-{sfx}", f"thumb-metacarpal-{sfx}", "white", "side", THUMB, a, b - 0.004)
        m.ball(f"ear-{sfx}", "head", "white", (-0.003, 1.59, 0.088 * s), (0.014, 0.024, 0.01), role="detail")
        m.ball(f"iris-{sfx}", "head", "black", (0.094, 1.577, 0.04 * s), (0.008, 0.021, 0.0145), rot=[("y", -22 * s)], role="detail")
        m.ball(f"eye-glint-{sfx}", "head", "white", (0.1005, 1.586, 0.04 * s - 0.005), (0.004, 0.0065, 0.0055), role="texture")
        m.ball(f"lash-{sfx}", "head", "black", (0.094, 1.599, 0.04 * s), (0.011, 0.006, 0.028), rot=[("y", -22 * s)], role="texture")
        m.cap(f"brow-{sfx}", "head", "black", (0.1, 1.624, 0.016 * s), (0.086, 1.618, 0.068 * s), 0.004, 0.001, role="texture")
        m.cap(f"drawstring-{sfx}", "torso", "black", (0.101, 1.412, 0.024 * s), (0.121, 1.3, 0.026 * s), 0.004, 0.003, material="fleece-sweatshirt", role="texture")
    m.material = "denim"
    m.loft("hips", "pelvis", "tone-dark", "y", [(-0.003, 0.86, 0, 0.097, 0.14), (-0.003, 0.97, 0, 0.1, 0.142)], exponent=4)
    m.material = "fleece-sweatshirt"
    belly = [(-0.005, 0.99, 0, 0.111, 0.14), (-0.007, 1.19, 0, 0.111, 0.142)]
    chest = [(-0.007, 1.16, 0, 0.111, 0.142), (-0.008, 1.3, 0, 0.124, 0.15), (-0.011, 1.41, 0, 0.109, 0.152), (-0.008, 1.458, 0, 0.06, 0.08)]
    m.loft("hem", "pelvis", "white", "y", [(-0.005, 0.925, 0, 0.111, 0.142), (-0.005, 1.02, 0, 0.111, 0.14)], exponent=4)
    m.loft("hem-band", "pelvis", "black", "y", [(-0.005, 0.925, 0, 0.113, 0.144), (-0.005, 0.958, 0, 0.113, 0.144)], exponent=4)
    m.loft("belly", "lumbar", "white", "y", belly, exponent=4)
    m.loft("chest", "torso", "white", "y", chest, exponent=4)
    m.loft("belly-shade", "lumbar", "tone-light", "y", shade(belly, 0.13, 0.85), exponent=12, role="texture")
    m.loft("chest-shade", "torso", "tone-light", "y", shade(chest[:3], 0.13, 0.85), exponent=12, role="texture")
    m.ext("pocket", "lumbar", "white", "front", [(0.975, -0.085), (0.975, 0.085), (1.1, 0.06), (1.1, -0.06)], 0.09, 0.113, role="detail")
    m.cap("waist-fold-a", "lumbar", "black", (0.105, 1.15, 0.07), (0.108, 1.09, -0.01), 0.006, 0, role="texture")
    m.cap("waist-fold-b", "lumbar", "black", (0.02, 1.13, -0.141), (-0.06, 1.07, -0.14), 0.006, 0, role="texture")
    m.ball("hood", "torso", "white", (-0.09, 1.455, 0), (0.065, 0.06, 0.1), rot=[("z", 25)])
    m.ball("hood-inside", "torso", "black", (-0.068, 1.492, 0), (0.042, 0.022, 0.07), rot=[("z", 25)], role="texture")
    m.material = "skin"
    m.loft("neck", "neck", "white", "y", [(-0.01, 1.44, 0, 0.046, 0.04), (0.012, 1.53, 0, 0.044, 0.038)])
    m.ball("chin-shadow", "neck", "black", (0.03, 1.487, 0), (0.035, 0.016, 0.036), role="texture")
    m.loft("face", "head", "white", "y", [(0.07, 1.482, 0, 0.02, 0.015), (0.05, 1.508, 0, 0.052, 0.052), (0.012, 1.565, 0, 0.095, 0.08), (0.003, 1.63, 0, 0.092, 0.086), (-0.005, 1.69, 0, 0.06, 0.06), (-0.01, 1.705, 0, 0.02, 0.02)], exponent=2.3)
    m.cap("nose", "head", "white", (0.1, 1.566, 0), (0.128, 1.562, 0), 0.012, 0, role="detail")
    m.ball("mouth", "head", "black", (0.096, 1.511, 0), (0.007, 0.003, 0.02), role="texture")
    m.material = "hair"
    m.ball("hair", "head", "black", (-0.02, 1.655, 0), (0.1, 0.075, 0.097))
    m.ball("hair-glint", "head", "white", (-0.03, 1.655, 0), (0.012, 0.0775, 0.085), role="texture")
    for i, (tip, r) in enumerate(SPIKES):
        base = tuple(CROWN[k] + (tip[k] - CROWN[k]) * 0.45 for k in range(3))
        m.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    for i, (tip, r) in enumerate(FRINGE):
        base = (0.07 if i < 4 else -0.01, 1.675 if i < 4 else 1.64, tip[2] * 0.85)
        m.cap(f"hair-fringe-{i + 1}", "head", "black", base, tip, r, 0)
