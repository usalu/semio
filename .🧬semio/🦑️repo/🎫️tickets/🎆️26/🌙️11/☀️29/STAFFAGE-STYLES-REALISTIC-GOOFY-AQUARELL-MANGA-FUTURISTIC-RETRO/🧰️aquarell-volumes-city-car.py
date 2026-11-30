"""🚗 The aquarell city car in 3D, modelled by hand: a soft pale-alizarin loaf on a shoulder, the full alizarin second wash below the belt as flank, nose and tail bodies standing proud, a cool blue glaze under the sill, windows as pale ultramarine pads with a deep reflection, freehand tyres.

Usage: python3 🧰️aquarell-volumes-city-car.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

PAINT, GLASS, RUBBER, ALLOY, TRIM = "paint", "glass", "rubber", "alloy", "plastic-trim"
SCREEN = turn("w", -39.3)
body = [
    soft("underbody", "chassis", TRIM, "neutral-tint", [(-1.9, 0.5, 0, 0.5, 0.2, 4), (-1.75, 0.52, 0, 0.66, 0.31, 5), (0, 0.53, 0, 0.66, 0.33, 5), (1.6, 0.5, 0, 0.66, 0.29, 5), (1.9, 0.46, 0, 0.5, 0.18, 4)], rot=CROSS, role="texture", tone=0.3),
    soft("shoulder", "chassis", PAINT, "alizarin-pale", [(-1.965, 0.8, 0, 0.5, 0.1, 4), (-1.93, 0.8, 0, 0.75, 0.17, 5), (-1.75, 0.8, 0, 0.84, 0.185, 6), (-0.6, 0.802, 0, 0.855, 0.187, 6), (0.3, 0.798, 0, 0.855, 0.185, 6), (0.8, 0.795, 0, 0.85, 0.18, 6), (1.3, 0.75, 0, 0.84, 0.14, 6), (1.7, 0.72, 0, 0.8, 0.115, 5), (1.9, 0.68, 0, 0.68, 0.09, 4), (1.965, 0.66, 0, 0.45, 0.05, 4)], rot=CROSS, tone=0.6),
    soft("flank", "chassis", PAINT, "alizarin", [(-0.96, 0.44, 0, 0.8, 0.2, 4), (-0.9, 0.44, 0, 0.858, 0.24, 6), (-0.1, 0.438, 0, 0.864, 0.246, 6), (0.72, 0.44, 0, 0.858, 0.24, 6), (0.79, 0.44, 0, 0.8, 0.2, 4)], rot=CROSS, role="texture", tone=0.45),
    soft("nose", "chassis", PAINT, "alizarin", [(1.5, 0.42, 0, 0.78, 0.16, 4), (1.56, 0.42, 0, 0.845, 0.21, 5), (1.75, 0.425, 0, 0.822, 0.218, 5), (1.9, 0.42, 0, 0.7, 0.2, 4), (1.968, 0.42, 0, 0.47, 0.14, 3)], rot=CROSS, role="texture", tone=0.45),
    soft("tail", "chassis", PAINT, "alizarin", [(-1.66, 0.44, 0, 0.78, 0.18, 4), (-1.72, 0.44, 0, 0.845, 0.23, 5), (-1.88, 0.445, 0, 0.8, 0.24, 5), (-1.968, 0.46, 0, 0.55, 0.2, 3)], rot=CROSS, role="texture", tone=0.45),
    soft("sill-cool", "chassis", PAINT, "shadow-blue", [(-0.9, 0.275, 0, 0.84, 0.07, 4), (-0.1, 0.27, 0, 0.869, 0.085, 5), (0.74, 0.275, 0, 0.84, 0.07, 4)], rot=CROSS, role="texture", tone=0.4),
    soft("cabin", "chassis", PAINT, "alizarin-pale", [(0.98, 0.99, 0, 0.72, 0.05, 4.5), (0.75, 1.09, 0, 0.76, 0.15, 4.5), (0.45, 1.2, 0, 0.765, 0.27, 4.5), (0.2, 1.222, 0, 0.766, 0.275, 4.5), (-0.6, 1.225, 0, 0.765, 0.275, 4.5), (-1.3, 1.215, 0, 0.76, 0.265, 4.5), (-1.45, 1.19, 0, 0.755, 0.268, 4.5), (-1.55, 1.15, 0, 0.75, 0.21, 4.5), (-1.75, 1.0, 0, 0.72, 0.07, 4.5), (-1.82, 0.97, 0, 0.68, 0.03, 4.5)], rot=CROSS, tone=0.65),
    blob("boot", "chassis", TRIM, "neutral-tint", (-1.715, 1.14, 0), (0.3, 0.03, 0.6), q=turn("w", 54.4), role="texture", tone=0.3),
    blob("roof-light", "chassis", PAINT, "paper", (-0.56, 1.49, 0.41), (0.85, 0.02, 0.13), role="texture", tone=0.95),
    blob("windscreen", "chassis", GLASS, "ultramarine-pale", (0.705, 1.25, 0), (0.33, 0.035, 0.68), q=SCREEN, role="glazing", tone=0.85),
    blob("windscreen-deep", "chassis", GLASS, "ultramarine", (0.8, 1.17, -0.5), (0.17, 0.04, 0.16), q=SCREEN, role="glazing", tone=0.5),
    soft("bonnet", "bonnet", PAINT, "alizarin-pale", [(-0.06, 0, 0, 0.02, 0.7, 4), (0.05, 0.004, 0, 0.034, 0.76, 4), (0.5, 0.008, 0, 0.036, 0.78, 4), (0.85, 0, 0, 0.034, 0.74, 4), (0.95, -0.01, 0, 0.018, 0.6, 4)], tone=0.65),
    blob("bonnet-light", "bonnet", PAINT, "paper", (0.44, 0.036, 0.41), (0.38, 0.016, 0.2), role="texture", tone=0.95),
    soft("tailgate", "hatch", PAINT, "alizarin-pale", [(-0.02, 0, 0, 0.02, 0.6, 4), (0.05, 0, 0, 0.045, 0.68, 4), (0.4, 0.005, 0, 0.05, 0.7, 4), (0.7, 0, 0, 0.045, 0.69, 4), (0.77, 0, 0, 0.02, 0.62, 4)], tone=0.6),
    blob("rear-glass", "hatch", GLASS, "ultramarine-pale", (0.28, -0.035, 0), (0.21, 0.035, 0.63), role="glazing", tone=0.85),
    blob("rear-glass-deep", "hatch", GLASS, "ultramarine", (0.3, -0.04, -0.37), (0.15, 0.036, 0.2), role="glazing", tone=0.5),
    blob("grille", "chassis", TRIM, "neutral-tint", (1.938, 0.665, 0), (0.03, 0.045, 0.35), role="detail", tone=0.3),
    blob("intake", "chassis", TRIM, "neutral-tint", (1.94, 0.35, 0), (0.035, 0.07, 0.56), role="texture", tone=0.3),
    slab("plate", "chassis", TRIM, "paper", (0.02, 0.1, 0.4), (1.955, 0.5, 0), round=0.008, role="detail", tone=0.95),
]
for side, s in (("l", 1), ("r", -1)):
    body += [
        soft(f"glass-front-{side}", "chassis", GLASS, "ultramarine-pale", [(0.66, 1.1, 0.735 * s, 0.02, 0.07, 3), (0.5, 1.17, 0.74 * s, 0.036, 0.15, 3), (0.2, 1.215, 0.742 * s, 0.04, 0.2, 3), (-0.2, 1.22, 0.742 * s, 0.04, 0.205, 3), (-0.27, 1.22, 0.74 * s, 0.02, 0.19, 3)], rot=CROSS, role="glazing", tone=0.85),
        soft(f"glass-rear-{side}", "chassis", GLASS, "ultramarine-pale", [(-0.36, 1.22, 0.74 * s, 0.02, 0.19, 3), (-0.45, 1.22, 0.742 * s, 0.04, 0.205, 3), (-1.0, 1.215, 0.74 * s, 0.04, 0.195, 3), (-1.25, 1.2, 0.735 * s, 0.036, 0.16, 3), (-1.36, 1.18, 0.73 * s, 0.02, 0.1, 3)], rot=CROSS, role="glazing", tone=0.85),
        blob(f"glass-front-deep-{side}", "chassis", GLASS, "ultramarine", (-0.1, 1.13, 0.752 * s), (0.17, 0.1, 0.04), role="glazing", tone=0.5),
        blob(f"glass-rear-deep-{side}", "chassis", GLASS, "ultramarine", (-1.05, 1.13, 0.75 * s), (0.2, 0.1, 0.04), role="glazing", tone=0.5),
        blob(f"headlight-{side}", "chassis", GLASS, "yellow-ochre-pale", (1.78, 0.715, 0.62 * s), (0.16, 0.065, 0.2), role="detail", tone=0.9),
        blob(f"tail-light-{side}", "chassis", GLASS, "alizarin", (-1.9, 0.69, 0.66 * s), (0.07, 0.11, 0.1), role="detail", tone=0.4),
        blob(f"mirror-{side}", "chassis", PAINT, "alizarin", (0.85, 1.035, 0.885 * s), (0.08, 0.065, 0.065), role="detail", tone=0.45),
        stroke(f"mirror-stalk-{side}", "chassis", PAINT, "alizarin", (0.84, 1.0, 0.76 * s), (0.85, 1.03, 0.87 * s), 0.03, 0.03, role="detail", tone=0.45),
        stroke(f"door-line-front-{side}", "chassis", TRIM, "graphite", (0.735, 0.26, 0.862 * s), (0.74, 0.66, 0.864 * s), 0.008, 0.008, role="detail", tone=0.3, texture=True),
        stroke(f"door-line-rear-{side}", "chassis", TRIM, "graphite", (-0.31, 0.24, 0.864 * s), (-0.303, 0.66, 0.866 * s), 0.008, 0.008, role="detail", tone=0.3, texture=True),
        stroke(f"handle-front-{side}", "chassis", TRIM, "graphite", (0.4, 0.9, 0.848 * s), (0.54, 0.9, 0.848 * s), 0.012, 0.012, role="detail", tone=0.3),
        stroke(f"handle-rear-{side}", "chassis", TRIM, "graphite", (-0.62, 0.9, 0.848 * s), (-0.48, 0.9, 0.848 * s), 0.012, 0.012, role="detail", tone=0.3),
    ]
    for end in ("f", "r"):
        body += [
            lathe(f"tyre-{end}{side}", f"wheel-{end}", RUBBER, "neutral-tint", [(0.63, 0), (0.64, 0.2), (0.655, 0.27), (0.69, 0.297), (0.73, 0.3), (0.775, 0.296), (0.81, 0.27), (0.823, 0.2), (0.823, 0)], [0, 0, s], [0, 0, 0], tone=0.25),
            blob(f"tyre-core-{end}{side}", f"axle-{end}", RUBBER, "sepia", (0.045, -0.03, 0.735 * s), (0.262, 0.268, 0.098), role="texture", tone=0.15),
            lathe(f"hub-{end}{side}", f"wheel-{end}", ALLOY, "paper", [(0.8, 0), (0.8, 0.17), (0.83, 0.165), (0.84, 0.1), (0.843, 0)], [0, 0, s], [0, 0, 0], role="detail", tone=0.9),
            blob(f"hub-shade-{end}{side}", f"wheel-{end}", ALLOY, "neutral-tint-pale", (0.05, -0.03, 0.836 * s), (0.09, 0.11, 0.012), role="texture", tone=0.7),
            stroke(f"spoke-{end}{side}", f"wheel-{end}", ALLOY, "graphite", (0, 0, 0.84 * s), (0.14, 0, 0.838 * s), 0.012, 0.012, role="detail", tone=0.3, repeat={"count": 3, "rotationAxis": [0, 0, 1], "rotationRad": 2.0944}),
        ]
write("🚜️vehicles/city-car", body, {
    "essence": {"en": "A soft loaf of a cabin on a rounded shoulder in the pale alizarin first wash; the full alizarin second wash below the belt is flank, nose and tail bodies that stand proud of it, with a cool blue glaze under the sill. Windows are pale ultramarine pads with one deep ultramarine reflection each, roof and bonnet carry a patch of bare paper as the light, the tyres are freehand rings with a pooled sepia core on the shadow side.", "de": "Ein weicher Laib von Kabine auf einer runden Schulter in der hellen Alizarin-Erstlavierung; die volle zweite Alizarin-Lavierung unter der Gürtellinie sind Flanken-, Bug- und Heckkörper, die davor stehen, mit einer kühlen blauen Lasur unter dem Schweller. Die Fenster sind helle Ultramarin-Polster mit je einer tiefen Ultramarin-Spiegelung, Dach und Haube tragen einen Fleck blankes Papier als Licht, die Reifen sind freihändige Ringe mit einem zusammengelaufenen Sepia-Kern auf der Schattenseite."},
    "proportions": {"en": "3.93 m long, 1.50 m high, 1.90 m over the mirrors, wheelbase 2.45 m, wheels 0.60 m, belt at 0.97 m, as in the aquarell drawing.", "de": "3,93 m lang, 1,50 m hoch, 1,90 m über die Spiegel, Radstand 2,45 m, Räder 0,60 m, Gürtellinie auf 0,97 m, wie in der Aquarellzeichnung."},
    "simplified": {"en": "Wings, pillars, roof and side walls are one loaf and one shoulder; the wheel arches are the gaps between flank, nose and tail, the dark underbody showing in them is the wheel-well wash; bumpers are part of nose and tail; door lines and handles are graphite strokes; each wheel is a tyre ring, a paper hub and three spokes that turn with it; a dark pad under the tailgate is the boot opening when the hatch is up.", "de": "Kotflügel, Säulen, Dach und Seitenwände sind ein Laib und eine Schulter; die Radhäuser sind die Lücken zwischen Flanke, Bug und Heck, der dunkle Unterboden darin ist die Radhaus-Lavierung; Stossfänger gehören zu Bug und Heck; Türfugen und Griffe sind Graphitstriche; jedes Rad ist ein Reifenring, eine Papiernabe und drei Speichen, die mitdrehen; ein dunkles Polster unter der Heckklappe ist die Kofferraumöffnung bei offener Klappe."},
    "omitted": {"en": "Interior, engine bay, wipers, fog lamps, reflectors, exhaust, brake discs, arch lips; the ground stroke of the drawing (paint on the paper).", "de": "Innenraum, Motorraum, Wischer, Nebelleuchten, Rückstrahler, Auspuff, Bremsscheiben, Radlaufkanten; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."},
})
