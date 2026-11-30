"""🪑️ Manga café chair, drawn by hand: white frame with spot-black shadow planes, screentone seat and slats, pen-stroke grain."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the café chair: every vertex typed in rest-pose metres; nothing derived from the realistic shapes.",
    "Von Hand für den Manga-Stil auf dem Rig des Caféstuhls gezeichnet: jeder Punkt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet.",
)
DECISIONS = {
    "essence": text(
        "A bistro chair as a manga background prop: a crisp white frame, every face turned away from the upper-left light a pure black plane, the seat and the two back slats in 20 % screentone.",
        "Ein Bistrostuhl als Manga-Hintergrundrequisit: klarer weißer Rahmen, jede vom Licht oben links abgewandte Fläche reines Schwarz, Sitz und beide Lehnenbretter in 20-%-Rasterfolie.",
    ),
    "proportions": text(
        "Seat height, depth, width and total height are the measured ones; the legs taper slightly to the foot and the back posts to the top, as a pen would draw them.",
        "Sitzhöhe, Tiefe, Breite und Gesamthöhe sind die gemessenen; die Beine verjüngen sich leicht zum Fuß und die Lehnenpfosten nach oben, wie die Feder sie zieht.",
    ),
    "simplified": text(
        "Each member is one quadrilateral with one shadow plane; wood grain is two or three tapered pen strokes; the apron and the stretcher are spot blacks.",
        "Jedes Bauteil ist ein Viereck mit einer Schattenfläche; die Holzmaserung sind zwei bis drei auslaufende Federstriche; Zarge und Steg sind Schwarzflächen.",
    ),
    "omitted": text("Screws, glides, joints, the curvature of the slats in elevation and the far pair of legs behind the near one.", "Schrauben, Gleiter, Verbindungen, die Wölbung der Bretter in der Ansicht und das hintere Beinpaar hinter dem vorderen."),
}


def draw(a):
    a.el("rear-leg", "leg-rear", P([(-0.013, 0), (0.013, 0), (0.079, 0.447), (0.043, 0.447)]), "white", z=2)
    a.el("rear-leg-shade", "leg-rear", P([(0.004, 0), (0.013, 0), (0.079, 0.447), (0.066, 0.447)]), "black", role="texture", z=3)
    a.el("front-leg", "leg-front", P([(0.444, 0), (0.468, 0), (0.455, 0.45), (0.419, 0.45)]), "white", z=2)
    a.el("front-leg-shade", "leg-front", P([(0.459, 0), (0.468, 0), (0.455, 0.45), (0.442, 0.45)]), "black", role="texture", z=3)
    a.el("stretcher", "stretcher", P([(0.022, 0.142), (0.458, 0.142), (0.458, 0.16), (0.025, 0.16)]), "black", z=1)
    a.el("back-post", "back", P([(0.043, 0.44), (0.079, 0.44), (0.014, 0.882), (-0.013, 0.878)]), "white", z=2)
    a.el("back-post-shade", "back", P([(0.066, 0.44), (0.079, 0.44), (0.014, 0.882), (0.005, 0.8805)]), "black", role="texture", z=3)
    a.el("slat-top", "back", P([(0.04, 0.7), (0.064, 0.703), (0.036, 0.872), (0.014, 0.869)]), "tone-light", z=4)
    a.el("slat-low", "back", P([(0.057, 0.56), (0.083, 0.563), (0.074, 0.628), (0.049, 0.625)]), "tone-light", z=4)
    a.el("apron", "seat", P([(0.062, 0.412), (0.446, 0.424), (0.446, 0.456), (0.062, 0.446)]), "black", z=4)
    a.el("seat", "seat", G([(0.034, 0.447), (0.468, 0.461), (0.475, 0.468, "s"), (0.468, 0.481), (0.034, 0.468)]), "tone-light", z=5)
    a.el("seat-shine", "seat", K([(0.07, 0.4585), (0.25, 0.4645), (0.4, 0.4695)], 0.006, peak=0.3), "white", role="texture", z=6)

    for side, s in (("l", 1), ("r", -1)):
        post = [(s * 0.182, 0.47), (s * 0.214, 0.47), (s * 0.208, 0.882), (s * 0.186, 0.882)]
        a.fr(f"back-post-{side}", "back", P(post), "white", z=1)
        leg = [(s * 0.196, 0), (s * 0.223, 0), (s * 0.213, 0.45), (s * 0.176, 0.45)]
        a.fr(f"front-leg-{side}", "leg-front", P(leg), "white", z=3)
    a.fr("back-post-shade-l", "back", P([(0.205, 0.47), (0.214, 0.47), (0.208, 0.882), (0.2015, 0.882)]), "black", role="texture", z=2)
    a.fr("back-post-shade-r", "back", P([(-0.191, 0.47), (-0.182, 0.47), (-0.186, 0.882), (-0.1925, 0.882)]), "black", role="texture", z=2)
    a.fr("front-leg-shade-l", "leg-front", P([(0.214, 0), (0.223, 0), (0.213, 0.45), (0.2, 0.45)]), "black", role="texture", z=4)
    a.fr("front-leg-shade-r", "leg-front", P([(-0.205, 0), (-0.196, 0), (-0.176, 0.45), (-0.189, 0.45)]), "black", role="texture", z=4)
    a.fr("slat-top", "back", G([(-0.223, 0.702), (0, 0.696, "s"), (0.223, 0.702), (0.223, 0.868), (0, 0.876, "s"), (-0.223, 0.868)]), "tone-light", z=5)
    a.fr("slat-top-shade", "back", G([(-0.223, 0.702), (0, 0.696, "s"), (0.223, 0.702), (0.223, 0.73), (0, 0.716, "s"), (-0.223, 0.714)]), "black", role="texture", z=6)
    a.fr("slat-top-grain-a", "back", K([(-0.17, 0.83), (-0.04, 0.838), (0.1, 0.832)], 0.007), "black", role="texture", z=6)
    a.fr("slat-top-grain-b", "back", K([(-0.06, 0.782), (0.06, 0.788), (0.16, 0.78)], 0.006), "black", role="texture", z=6)
    a.fr("slat-low", "back", G([(-0.223, 0.562), (0, 0.557, "s"), (0.223, 0.562), (0.223, 0.626), (0, 0.631, "s"), (-0.223, 0.626)]), "tone-light", z=5)
    a.fr("slat-low-shade", "back", G([(-0.223, 0.562), (0, 0.557, "s"), (0.223, 0.562), (0.223, 0.578), (0, 0.569, "s"), (-0.223, 0.57)]), "black", role="texture", z=6)
    a.fr("apron", "seat", P([(-0.188, 0.414), (0.188, 0.414), (0.188, 0.452), (-0.188, 0.452)]), "black", z=2)
    a.fr("seat", "seat", G([(-0.223, 0.452), (0.223, 0.452), (0.223, 0.468), (0.21, 0.481), (-0.21, 0.481), (-0.223, 0.468)]), "tone-light", z=7)
    a.fr("seat-shine", "seat", K([(-0.17, 0.4705), (-0.02, 0.4715), (0.12, 0.4705)], 0.006, peak=0.3), "white", role="texture", z=8)

    seat = [(0.036, -0.196), (0.06, -0.21, "s"), (0.44, -0.223), (0.468, -0.216, "s"), (0.475, -0.19), (0.475, 0.19), (0.468, 0.216, "s"), (0.44, 0.223), (0.06, 0.21, "s"), (0.036, 0.196)]
    a.pl("seat", "seat", G(seat), "tone-light", z=1)
    a.pl("seat-shade", "seat", G([(0.2, -0.2148), (0.44, -0.223), (0.468, -0.216, "s"), (0.475, -0.19), (0.475, 0.04), (0.435, -0.12, "s")]), "tone-dark", role="texture", z=2)
    a.pl("seat-grain-a", "seat", K([(0.1, 0.12), (0.24, 0.132), (0.4, 0.118)], 0.008), "black", role="texture", z=3)
    a.pl("seat-grain-b", "seat", K([(0.15, -0.02), (0.27, -0.008), (0.36, -0.022)], 0.007), "black", role="texture", z=3)
    a.pl("seat-grain-c", "seat", K([(0.09, -0.13), (0.2, -0.122), (0.3, -0.134)], 0.006), "black", role="texture", z=3)
    a.pl("slat-top", "back", G([(-0.013, -0.223), (0.012, -0.223), (0.034, 0, "s"), (0.012, 0.223), (-0.013, 0.223), (0.009, 0, "s")]), "black", z=4)
    a.pl("slat-low", "back", G([(0.05, -0.2), (0.058, 0, "s"), (0.05, 0.2), (0.07, 0.2), (0.079, 0, "s"), (0.07, -0.2)]), "white", z=3)
    for side, s in (("l", 1), ("r", -1)):
        a.pl(f"post-{side}", "back", P([(-0.013, s * 0.223), (0.03, s * 0.223), (0.03, s * 0.186), (-0.013, s * 0.186)]), "black", z=5)
