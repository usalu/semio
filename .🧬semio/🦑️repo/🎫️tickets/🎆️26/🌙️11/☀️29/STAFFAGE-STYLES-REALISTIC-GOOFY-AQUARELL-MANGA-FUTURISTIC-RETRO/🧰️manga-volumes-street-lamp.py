"""💡️ Manga street lamp in 3D, modelled by hand: a clean white mast with one long spot-black shadow sector, black fittings and a two-plane luminaire."""

DECISIONS = {
    "essence": text(
        "The street lamp of the manga drawing as a body: a white tapered mast carrying one long black shadow sector on the side away from the light, a black faceted base flare, collar, cap, brace and arm, and a luminaire of a white upper shell over a black underside with a white lens.",
        "Die Straßenleuchte der Manga-Zeichnung als Körper: ein weißer, verjüngter Mast mit einem langen schwarzen Schattensektor auf der lichtabgewandten Seite, schwarzer facettierter Mastfuß, Schelle, Kappe, Strebe und Ausleger sowie ein Leuchtenkopf aus weißer Oberschale über schwarzer Unterseite mit weißer Linse.",
    ),
    "proportions": text(
        "Mast height, outreach, head length and the foundation slab are the measured ones; the mast tapers from 85 mm to 46 mm radius as the pen sweep of the drawing.",
        "Masthöhe, Ausladung, Kopflänge und Fundamentplatte sind die gemessenen; der Mast verjüngt sich wie der Federzug der Zeichnung von 85 mm auf 46 mm Radius.",
    ),
    "simplified": text(
        "The shadow plane is a quarter sector standing 2 mm proud of the mast, the base flare an eight-sided frustum, the arm a square bar, the brace a flat blade, the luminaire two boxy lofts; the cooling fins are four black blades.",
        "Die Schattenfläche ist ein Viertelsektor, der 2 mm vor dem Mast steht, der Mastfuß ein achtseitiger Stumpf, der Ausleger ein Vierkant, die Strebe eine flache Klinge, der Leuchtenkopf zwei kantige Lofts; die Kühlrippen sind vier schwarze Klingen.",
    ),
    "omitted": text("Anchor bolts, cable entry, weld seams, bracket bolts and the pen hatching of the slab.", "Ankerbolzen, Kabeleinführung, Schweißnähte, Schellenschrauben und die Federschraffur der Platte."),
}

OCTAGON = [(0.125 * math.cos(math.radians(22.5 + 45 * i)), 0.125 * math.sin(math.radians(22.5 + 45 * i))) for i in range(8)]


def model(m):
    m.material = "concrete"
    m.box("slab", "foundation", "white", (0, 0.06, 0), (0.5, 0.12, 0.5))
    m.box("slab-shade-front", "foundation", "black", (0.2495, 0.06, 0), (0.003, 0.12, 0.5), role="texture", flags=["texture"])
    m.box("slab-shade-side", "foundation", "black", (0, 0.06, 0.2495), (0.5, 0.12, 0.003), role="texture", flags=["texture"])
    m.material = "galv-steel"
    m.ext("flare", "pole", "black", "top", OCTAGON, 0.12, 0.34, taper=(1, 0.7))
    m.rev("mast", "pole", "white", (0, 0.3, 0), (0, 1, 0), [(0, 0), (0, 0.085), (5.65, 0.046), (5.65, 0)])
    m.rev("mast-shade", "pole", "black", (0, 0.3, 0), (0, 1, 0), [(0, 0), (0, 0.087), (5.65, 0.048), (5.65, 0)], sweep=math.radians(90), rot=[("y", -90)], role="texture", flags=["texture"])
    m.rev("collar", "pole", "black", (0, 5.2, 0), (0, 1, 0), [(0, 0), (0, 0.066), (0.11, 0.064), (0.11, 0)])
    m.rev("cap", "pole", "black", (0, 5.93, 0), (0, 1, 0), [(0, 0), (0, 0.052), (0.04, 0.046), (0.062, 0.025), (0.07, 0)])
    m.box("door", "pole", "white", (-0.036, 1.17, 0.0795), (0.054, 0.5, 0.006), role="detail")
    m.ball("door-lock", "pole", "black", (-0.036, 1.17, 0.083), (0.009, 0.009, 0.003), role="detail")
    m.box("arm", "arm", "black", (0.39, 5.8, 0), (0.72, 0.06, 0.052))
    m.ext("brace", "arm", "black", "side", [(0.052, 5.235), (0.078, 5.215), (0.655, 5.768), (0.6, 5.768)], -0.016, 0.016)
    m.material = "aluminium-anodised"
    m.loft("head-shell", "head", "white", "x", [(0.7, 5.812, 0, 0.03, 0.07), (0.76, 5.822, 0, 0.042, 0.125), (0.95, 5.83, 0, 0.048, 0.15), (1.17, 5.822, 0, 0.034, 0.12), (1.225, 5.808, 0, 0.012, 0.035)], exponent=3)
    m.loft("head-underside", "head", "black", "x", [(0.705, 5.79, 0, 0.022, 0.068), (0.765, 5.782, 0, 0.04, 0.123), (0.95, 5.78, 0, 0.042, 0.148), (1.165, 5.785, 0, 0.033, 0.118), (1.22, 5.8, 0, 0.011, 0.033)], exponent=3)
    for i, x in enumerate((0.86, 0.94, 1.02, 1.1)):
        m.box(f"head-fin-{i + 1}", "head", "black", (x, 5.868, 0.02), (0.012, 0.02, 0.16), role="texture", flags=["texture"])
    m.material = "polycarbonate"
    m.ball("head-lens", "head", "white", (0.98, 5.745, 0), (0.17, 0.012, 0.085), role="glazing")
