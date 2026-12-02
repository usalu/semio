"""🚗 City car in aquarell at 1:100, 1:200 and 1:500: a pale alizarin loaf, full alizarin below the belt, windows as reserved paper with an ultramarine reflection, tyres as freehand rings, painted with an ever bigger brush. Every number is placed by hand."""
from board import *
from city_car_hatch import front_hatch

PATH = "🚜️vehicles/city-car"
RED, DEEP, GLASS, SKY, COOL, RUBBER, DARK, LAMP = "alizarin-pale", "alizarin", "ultramarine-pale", "ultramarine", "shadow-blue", "neutral-tint", "sepia", "yellow-ochre-pale"
PAINT, PANE, TYRE, ALLOY, TRIM = "paint", "glass", "rubber", "alloy", "plastic-trim"
WHEELS = (("r", -1.3), ("f", 1.15))
SCREEN = turn("w", -39.3)
MIRROR_L = [(0.83, 1.02), (0.9, 1.09), (0.95, 1.06), (0.94, 1.0), (0.86, 0.98)]
MIRROR_R = [(-0.83, 1.02), (-0.86, 0.98), (-0.94, 1.0), (-0.95, 1.06), (-0.9, 1.09)]


def car_100():
    s = Sheet(PATH, 100)
    s.ground(E_, "ground-wash", "chassis", [(-2.1, 0.01), (-0.5, 0.03), (1.8, 0.024), (2.4, 0.0), (2.2, -0.05), (0.0, -0.08), (-2.15, -0.03)])
    for name, cx in WHEELS:
        s.glaze(E_, f"well-{name}", "chassis", [(cx - 0.35, 0.3), (cx - 0.3, 0.5), (cx, 0.655), (cx + 0.3, 0.5), (cx + 0.35, 0.3), (cx, 0.33)], RUBBER, 0.45, 1)
    s.wash(E_, "body", "chassis", [
        (-1.82, 0.26), (-1.94, 0.36), (-1.955, 0.62), (-1.9, 0.84), (-1.68, 1.14), (-1.48, 1.41), (-1.25, 1.49), (-0.5, 1.5), (0.12, 1.488), (0.34, 1.44), (0.62, 1.24), (0.92, 1.01), (1.4, 0.9), (1.84, 0.79),
        (1.945, 0.64), (1.94, 0.34), (1.84, 0.26), (1.56, 0.25, K), (1.47, 0.5), (1.15, 0.665), (0.83, 0.5), (0.74, 0.22, K), (0.0, 0.19), (-0.88, 0.21, K), (-0.98, 0.5), (-1.3, 0.665), (-1.62, 0.5), (-1.7, 0.27, K),
    ], RED, 0.78, 3, holes=[
        [(-1.3, 1.04, K), (-1.2, 1.27), (-1.14, 1.4, K), (-0.44, 1.405, K), (-0.44, 1.04, K)],
        [(-0.27, 1.04, K), (-0.27, 1.405, K), (0.18, 1.395), (0.42, 1.24), (0.66, 1.05, K)],
    ])
    s.glaze(E_, "body-shade", "chassis", [
        (-1.9, 0.4), (-1.88, 0.64), (-1.0, 0.72), (0.0, 0.75), (1.0, 0.74), (1.86, 0.64), (1.9, 0.42), (1.82, 0.31), (1.6, 0.3, K), (1.5, 0.53), (1.15, 0.715), (0.8, 0.53), (0.7, 0.26, K), (0.0, 0.23), (-0.85, 0.25, K), (-0.95, 0.53), (-1.3, 0.715), (-1.65, 0.53), (-1.74, 0.32, K),
    ], DEEP, 0.5, 3.05)
    s.glaze(E_, "body-cool", "chassis", [(-0.84, 0.22), (0.0, 0.21), (0.68, 0.22), (0.7, 0.32), (0.0, 0.35), (-0.86, 0.34)], COOL, 0.7, 3.06)
    s.wash(E_, "tailgate", "hatch", [(-1.52, 1.45), (-1.46, 1.4), (-1.66, 1.13), (-1.89, 0.83), (-1.94, 0.85), (-1.7, 1.24)], RED, 0.78, 3.2)
    s.wash(E_, "bonnet", "bonnet", [(0.93, 1.0), (1.4, 0.93), (1.86, 0.81), (1.85, 0.77), (1.4, 0.88), (0.94, 0.955)], RED, 0.78, 3.2)
    s.glaze(E_, "glass-rear", "chassis", [(-1.28, 1.05, K), (-1.18, 1.3), (-1.12, 1.39, K), (-0.9, 1.395), (-0.6, 1.05, K)], GLASS, 0.75, 3.4)
    s.glaze(E_, "glass-rear-deep", "chassis", [(-1.26, 1.06, K), (-1.2, 1.2), (-1.0, 1.17), (-0.85, 1.05)], SKY, 0.5, 3.45)
    s.glaze(E_, "glass-front", "chassis", [(-0.26, 1.05, K), (-0.26, 1.395, K), (-0.02, 1.4), (0.3, 1.05, K)], GLASS, 0.75, 3.4)
    s.glaze(E_, "glass-front-deep", "chassis", [(-0.25, 1.06, K), (-0.25, 1.2), (-0.1, 1.17), (0.05, 1.05)], SKY, 0.5, 3.45)
    for name, cx in WHEELS:
        s.wash(E_, f"tyre-{name}", f"wheel-{name}", ring(cx, 0.3, [0.3, 0.297, 0.302, 0.3, 0.296, 0.3, 0.303, 0.298]), RUBBER, 0.45, 3.6)
        s.wash(E_, f"hub-{name}", f"wheel-{name}", ring(cx, 0.3, [0.17, 0.166, 0.172, 0.168, 0.171, 0.166]), "paper", 0.95, 3.7, role="detail")
    s.pencil(E_, "belt-line", "chassis", [(-1.85, 0.93), (-0.5, 0.97), (0.86, 0.96)], 4)
    s.pencil(E_, "door-line-rear", "chassis", [(-0.3, 0.99), (-0.31, 0.6), (-0.3, 0.24)], 4)
    s.pencil(E_, "door-line-front", "chassis", [(0.72, 0.98), (0.75, 0.6), (0.74, 0.26)], 4)
    s.wash(E_, "headlight", "chassis", [(1.62, 0.76), (1.8, 0.75), (1.9, 0.69), (1.7, 0.66)], LAMP, 0.9, 4, role="detail")
    s.wash(E_, "tail-light", "chassis", [(-1.95, 0.62), (-1.9, 0.6), (-1.89, 0.77), (-1.94, 0.78)], DEEP, 0.5, 4, role="detail")
    s.wash(E_, "mirror", "chassis", [(0.78, 1.04), (0.86, 1.1), (0.93, 1.05), (0.84, 0.98)], DEEP, 0.5, 4.1, role="detail")

    s.ground(F_, "ground-wash", "chassis", [(-1.0, 0.012), (0.0, 0.03), (1.05, 0.016), (1.3, -0.02), (0.2, -0.08), (-1.05, -0.03)])
    s.wash(F_, "tyre-r", "axle-f", [(-0.81, 0.02), (-0.81, 0.34), (-0.74, 0.37), (-0.665, 0.34), (-0.662, 0.02), (-0.74, 0.0)], RUBBER, 0.45, 1)
    s.wash(F_, "tyre-l", "axle-f", [(0.66, 0.02), (0.665, 0.34), (0.74, 0.37), (0.81, 0.34), (0.808, 0.02), (0.735, 0.0)], RUBBER, 0.45, 1)
    s._add(F_, front_hatch(100))
    s.wash(F_, "body", "chassis", [(-0.8, 0.25), (-0.845, 0.6), (-0.82, 0.98), (-0.74, 1.05), (-0.6, 1.46), (0.0, 1.502), (0.6, 1.46), (0.74, 1.05), (0.82, 0.98), (0.845, 0.6), (0.8, 0.25), (0.0, 0.19)], RED, 0.78, 3,
           holes=[[(-0.7, 1.05), (-0.57, 1.42), (0.0, 1.44), (0.57, 1.42), (0.7, 1.05), (0.0, 1.03)]])
    s.glaze(F_, "body-shade", "chassis", [(-0.79, 0.3), (-0.81, 0.5), (-0.3, 0.58), (0.4, 0.6), (0.72, 0.68), (0.76, 0.92), (0.82, 0.8), (0.81, 0.4), (0.76, 0.28), (0.0, 0.225)], DEEP, 0.5, 3.05)
    s.glaze(F_, "body-cool", "chassis", [(-0.6, 0.23), (0.0, 0.215), (0.7, 0.24), (0.72, 0.32), (0.0, 0.35)], COOL, 0.7, 3.06)
    s.wash(F_, "bonnet", "bonnet", [(-0.66, 0.86), (-0.6, 0.95), (0.0, 0.992), (0.6, 0.95), (0.66, 0.86), (0.0, 0.83)], "paper", 0.95, 3.3)
    s.glaze(F_, "glass-wash", "chassis", [(-0.67, 1.07, K), (-0.55, 1.4), (-0.2, 1.42), (0.25, 1.06, K)], GLASS, 0.75, 3.4)
    s.glaze(F_, "glass-deep", "chassis", [(-0.65, 1.08, K), (-0.6, 1.22), (-0.3, 1.18), (-0.1, 1.06)], SKY, 0.5, 3.45)
    s.wash(F_, "headlight-r", "chassis", [(-0.8, 0.69), (-0.77, 0.76), (-0.6, 0.78), (-0.44, 0.72), (-0.6, 0.665)], LAMP, 0.9, 4, role="detail")
    s.wash(F_, "headlight-l", "chassis", [(0.45, 0.72), (0.62, 0.78), (0.78, 0.762), (0.8, 0.68), (0.6, 0.66)], LAMP, 0.9, 4, role="detail")
    s.wash(F_, "grille", "chassis", [(-0.3, 0.63), (0.3, 0.632), (0.29, 0.7), (-0.29, 0.7)], RUBBER, 0.45, 4, role="detail")
    s.wash(F_, "plate", "chassis", [(-0.2, 0.45), (0.2, 0.45), (0.2, 0.55), (-0.2, 0.553)], "paper", 0.95, 4.1, role="detail", curve=False)
    s.wash(F_, "mirror-r", "chassis", MIRROR_R, DEEP, 0.5, 4.1, role="detail")
    s.wash(F_, "mirror-l", "chassis", MIRROR_L, DEEP, 0.5, 4.1, role="detail")

    s.ground(P_, "ground-wash", "chassis", [(-1.8, -0.9), (0.0, -1.03), (1.9, -0.86), (2.16, -0.3), (2.1, 0.4), (1.98, -0.3), (1.7, -0.75), (0.0, -0.88)])
    REAR = [(-1.86, 0.55), (-1.52, 0.6), (-1.5, 0.0), (-1.52, -0.6), (-1.86, -0.55), (-1.9, 0.0)]
    s.wash(P_, "body", "chassis", [(-1.955, 0.0), (-1.93, 0.5), (-1.82, 0.78), (-1.4, 0.84), (0.5, 0.845), (1.5, 0.8), (1.85, 0.66), (1.945, 0.3), (1.945, -0.3), (1.85, -0.66), (1.5, -0.8), (0.5, -0.845), (-1.4, -0.84), (-1.82, -0.78), (-1.93, -0.5)], RED, 0.78, 3,
           holes=[[(0.36, 0.58), (0.9, 0.71), (0.97, 0.0), (0.9, -0.71), (0.36, -0.58), (0.4, 0.0)], REAR])
    s.glaze(P_, "body-shade", "chassis", [(-1.82, -0.72), (0.0, -0.8), (1.48, -0.76), (1.8, -0.64), (1.91, -0.2), (1.9, 0.3), (1.8, -0.2), (1.6, -0.57), (0.3, -0.71), (-0.9, -0.7)], DEEP, 0.5, 3.05)
    s.wash(P_, "roof", "chassis", [(-1.45, 0.6), (0.3, 0.59), (0.34, 0.0), (0.3, -0.59), (-1.45, -0.6), (-1.48, 0.0)], RED, 0.78, 3.2)
    s.glaze(P_, "roof-light", "chassis", [(-1.3, 0.5), (0.2, 0.5), (0.22, 0.3), (-1.25, 0.34)], "paper", 0.95, 3.25)
    s.glaze(P_, "side-glass-l", "chassis", [(-1.25, 0.65), (0.3, 0.63), (0.5, 0.7), (0.2, 0.775), (-1.3, 0.78)], GLASS, 0.75, 3.3)
    s.glaze(P_, "side-glass-r", "chassis", [(-1.25, -0.65), (-1.3, -0.78), (0.2, -0.775), (0.5, -0.7), (0.3, -0.63)], GLASS, 0.75, 3.3)
    s.wash(P_, "bonnet", "bonnet", [(0.97, 0.68), (1.5, 0.66), (1.84, 0.5), (1.85, 0.0), (1.84, -0.5), (1.5, -0.66), (0.97, -0.68), (0.99, 0.0)], RED, 0.78, 3.2)
    s.glaze(P_, "bonnet-light", "bonnet", [(1.05, 0.6), (1.5, 0.58), (1.75, 0.42), (1.7, 0.2), (1.08, 0.44)], "paper", 0.95, 3.25)
    s.glaze(P_, "windscreen-wash", "chassis", [(0.4, 0.54), (0.88, 0.67), (0.93, 0.1), (0.42, 0.1)], GLASS, 0.75, 3.4)
    s.glaze(P_, "windscreen-deep", "chassis", [(0.6, -0.6), (0.86, -0.64), (0.9, -0.4), (0.7, -0.42)], SKY, 0.5, 3.45)
    s.wash(P_, "tailgate", "hatch", [(-1.93, 0.6), (-1.47, 0.63), (-1.46, 0.0), (-1.47, -0.63), (-1.93, -0.6), (-1.94, 0.0)], RED, 0.78, 3.3, holes=[REAR])
    s.glaze(P_, "rear-glass", "hatch", [(-1.84, 0.52), (-1.54, 0.57), (-1.52, 0.0), (-1.54, -0.57), (-1.84, -0.52), (-1.88, 0.0)], GLASS, 0.75, 3.4)
    s.wash(P_, "mirror-l", "chassis", [(0.78, 0.84), (0.82, 0.93), (0.9, 0.95), (0.93, 0.88), (0.88, 0.83)], DEEP, 0.5, 4.1, role="detail")
    s.wash(P_, "mirror-r", "chassis", [(0.78, -0.84), (0.88, -0.83), (0.93, -0.88), (0.9, -0.95), (0.82, -0.93)], DEEP, 0.5, 4.1, role="detail")

    body = [
        soft("underbody", "chassis", TRIM, RUBBER, [(-1.9, 0.5, 0, 0.5, 0.2, 4), (-1.75, 0.52, 0, 0.66, 0.31, 5), (0, 0.53, 0, 0.66, 0.33, 5), (1.6, 0.5, 0, 0.66, 0.29, 5), (1.9, 0.46, 0, 0.5, 0.18, 4)], rot=CROSS, role="texture", tone=0.3),
        soft("shoulder", "chassis", PAINT, RED, [(-1.95, 0.8, 0, 0.6, 0.12, 4), (-1.9, 0.8, 0, 0.78, 0.18, 5), (-1.7, 0.8, 0, 0.845, 0.185, 6), (0.3, 0.8, 0, 0.855, 0.185, 6), (0.9, 0.79, 0, 0.85, 0.17, 6), (1.4, 0.74, 0, 0.84, 0.14, 6), (1.8, 0.69, 0, 0.8, 0.11, 5), (1.94, 0.64, 0, 0.6, 0.08, 4)], rot=CROSS, tone=0.65),
        soft("flank", "chassis", PAINT, DEEP, [(-0.94, 0.44, 0, 0.8, 0.2, 4), (-0.88, 0.44, 0, 0.86, 0.24, 6), (-0.1, 0.44, 0, 0.866, 0.246, 6), (0.7, 0.44, 0, 0.86, 0.24, 6), (0.77, 0.44, 0, 0.8, 0.2, 4)], rot=CROSS, role="texture", tone=0.45),
        soft("nose", "chassis", PAINT, DEEP, [(1.5, 0.42, 0, 0.78, 0.16, 4), (1.56, 0.42, 0, 0.848, 0.21, 5), (1.78, 0.425, 0, 0.82, 0.215, 5), (1.9, 0.42, 0, 0.7, 0.2, 4), (1.95, 0.42, 0, 0.47, 0.14, 3)], rot=CROSS, role="texture", tone=0.45),
        soft("tail", "chassis", PAINT, DEEP, [(-1.955, 0.46, 0, 0.55, 0.2, 3), (-1.88, 0.445, 0, 0.8, 0.24, 5), (-1.72, 0.44, 0, 0.848, 0.23, 5), (-1.66, 0.44, 0, 0.78, 0.18, 4)], rot=CROSS, role="texture", tone=0.45),
        soft("sill-cool", "chassis", PAINT, COOL, [(-0.9, 0.275, 0, 0.84, 0.07, 4), (-0.1, 0.27, 0, 0.872, 0.085, 5), (0.74, 0.275, 0, 0.84, 0.07, 4)], rot=CROSS, role="texture", tone=0.4),
        soft("cabin", "chassis", PAINT, RED, [(0.98, 0.99, 0, 0.72, 0.05, 4.5), (0.75, 1.09, 0, 0.76, 0.15, 4.5), (0.45, 1.2, 0, 0.765, 0.27, 4.5), (0.2, 1.222, 0, 0.766, 0.275, 4.5), (-0.6, 1.225, 0, 0.765, 0.275, 4.5), (-1.3, 1.215, 0, 0.76, 0.265, 4.5), (-1.6, 1.1, 0, 0.74, 0.2, 4.5), (-1.72, 1.0, 0, 0.72, 0.1, 4.5)], rot=CROSS, tone=0.65),
        blob("roof-light", "chassis", PAINT, "paper", (-0.56, 1.49, 0.41), (0.85, 0.02, 0.13), role="texture", tone=0.95),
        blob("windscreen", "chassis", PANE, GLASS, (0.705, 1.25, 0), (0.33, 0.035, 0.68), q=SCREEN, role="glazing", tone=0.85),
        blob("windscreen-deep", "chassis", PANE, SKY, (0.8, 1.17, -0.5), (0.17, 0.04, 0.16), q=SCREEN, role="glazing", tone=0.5),
        soft("bonnet", "bonnet", PAINT, RED, [(-0.06, 0, 0, 0.02, 0.7, 4), (0.05, 0.004, 0, 0.034, 0.76, 4), (0.5, 0.008, 0, 0.036, 0.78, 4), (0.85, 0, 0, 0.034, 0.74, 4), (0.95, -0.01, 0, 0.018, 0.6, 4)], tone=0.65),
        blob("bonnet-light", "bonnet", PAINT, "paper", (0.44, 0.036, 0.41), (0.38, 0.016, 0.2), role="texture", tone=0.95),
        soft("tailgate", "hatch", PAINT, RED, [(-0.02, 0, 0, 0.02, 0.6, 4), (0.05, 0, 0, 0.045, 0.68, 4), (0.4, 0.005, 0, 0.05, 0.7, 4), (0.7, 0, 0, 0.045, 0.69, 4), (0.77, 0, 0, 0.02, 0.62, 4)], tone=0.6),
        blob("rear-glass", "hatch", PANE, GLASS, (0.28, -0.035, 0), (0.21, 0.035, 0.63), role="glazing", tone=0.85),
    ]
    for side, k in (("l", 1), ("r", -1)):
        body += [
            soft(f"glass-{side}", "chassis", PANE, GLASS, [(0.66, 1.1, 0.735 * k, 0.02, 0.07, 3), (0.4, 1.19, 0.742 * k, 0.04, 0.17, 3), (-0.3, 1.22, 0.744 * k, 0.04, 0.205, 3), (-1.0, 1.215, 0.74 * k, 0.04, 0.195, 3), (-1.36, 1.18, 0.73 * k, 0.02, 0.1, 3)], rot=CROSS, role="glazing", tone=0.85),
            blob(f"glass-deep-{side}", "chassis", PANE, SKY, (-0.9, 1.13, 0.754 * k), (0.3, 0.1, 0.04), role="glazing", tone=0.5),
            blob(f"headlight-{side}", "chassis", PANE, LAMP, (1.78, 0.715, 0.62 * k), (0.16, 0.065, 0.2), role="detail", tone=0.9),
            blob(f"tail-light-{side}", "chassis", PANE, DEEP, (-1.89, 0.69, 0.66 * k), (0.065, 0.11, 0.1), role="detail", tone=0.4),
            blob(f"mirror-{side}", "chassis", PAINT, DEEP, (0.85, 1.035, 0.875 * k), (0.08, 0.065, 0.075), role="detail", tone=0.45),
        ]
        for end in ("f", "r"):
            body += [
                lathe(f"tyre-{end}{side}", f"wheel-{end}", TYRE, RUBBER, [(0.63, 0), (0.645, 0.25), (0.69, 0.297), (0.73, 0.3), (0.78, 0.295), (0.82, 0.25), (0.823, 0)], [0, 0, k], [0, 0, 0], tone=0.25),
                lathe(f"hub-{end}{side}", f"wheel-{end}", ALLOY, "paper", [(0.8, 0), (0.8, 0.17), (0.835, 0.16), (0.843, 0)], [0, 0, k], [0, 0, 0], role="detail", tone=0.9),
            ]
    s.body(body)
    s.decisions = {
        "essence": text("The car at half the size: a pale alizarin loaf with the full alizarin second wash below the belt and one cool glaze under the sill, windows reserved as paper with one pale and one deep ultramarine reflection each, tyres as freehand neutral-tint rings round a paper hub, three pencil lines for belt and doors. The ultramarine stroke on the ground stays.", "Das Auto in halber Größe: ein Laib in hellem Alizarin mit der vollen zweiten Alizarin-Lavierung unter der Gürtellinie und einer kühlen Lasur unter dem Schweller, Fenster als freigelassenes Papier mit je einer hellen und einer tiefen Ultramarin-Spiegelung, Reifen als freihändige Ringe in Neutraltinte um eine Papiernabe, drei Bleistiftlinien für Gürtel und Türen. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("3.90 m long, 1.69 m wide over the body (1.90 m over the mirrors), 1.50 m high, wheels 0.60 m at 2.45 m wheelbase. The body contour carries 28 placed points instead of 40; wheel arches are three-point arcs with lifted-brush corners.", "3,90 m lang, 1,69 m breit über die Karosserie (1,90 m über die Spiegel), 1,50 m hoch, Räder 0,60 m bei 2,45 m Radstand. Der Karosserieumriss trägt 28 gesetzte Punkte statt 40; die Radläufe sind Bögen aus drei Punkten mit abgesetzten Ecken."),
        "simplified": text("One glass wash and one deep reflection per window instead of three; the tyre cores, hub shades and spokes are gone, the hub is a paper disc; the tailgate has no glass of its own in the side and front view; grille and plate stay, intake and handles go.", "Eine Glaslavierung und eine tiefe Spiegelung je Fenster statt drei; Reifenkerne, Nabenschatten und Speichen entfallen, die Nabe ist eine Papierscheibe; die Heckklappe hat in Seiten- und Vorderansicht kein eigenes Glas; Kühlergrill und Kennzeichen bleiben, Lufteinlass und Griffe entfallen."),
        "omitted": text("Door handles, spokes, intake, tailgate frame round its glass in front, exhaust, wipers, seams other than the two door lines.", "Türgriffe, Speichen, Lufteinlass, Heckklappenrahmen um sein Glas in der Vorderansicht, Auspuff, Wischer, Fugen ausser den zwei Türlinien."),
    }
    s.volume_decisions = {
        "essence": text("Thirty-two soft bodies: a pale loaf cabin on a shoulder, flank, nose and tail in full alizarin standing a centimetre proud below the belt (the gaps are the wheel arches over the dark underbody), the cool sill glaze, glass pads with one deep reflection per side, paper lights on roof and bonnet, bonnet and tailgate on their hinges, lathe-turned tyres with paper hubs.", "Zweiunddreissig weiche Körper: eine helle Laibkabine auf einer Schulter, Flanke, Bug und Heck in vollem Alizarin, die unter der Gürtellinie einen Zentimeter vorstehen (die Lücken sind die Radläufe über dem dunklen Unterboden), die kühle Schwellerlasur, Glaspolster mit einer tiefen Spiegelung je Seite, Papierlichter auf Dach und Haube, Haube und Heckklappe an ihren Scharnieren, gedrehte Reifen mit Papiernaben."),
        "proportions": text("As the 1:100 drawing; second washes proud by 8 to 12 mm.", "Wie die Zeichnung 1:100; zweite Lavierungen stehen 8 bis 12 mm vor."),
        "simplified": text("The two side windows of each side are one pad; mirrors are single blobs without stalk; tyres are plain profiles.", "Die zwei Seitenfenster jeder Seite sind ein Polster; Spiegel sind einzelne Tupfer ohne Fuss; Reifen sind schlichte Profile."),
        "omitted": text("Door lines, handles, spokes, tyre cores, hub shades, grille, intake, plate, boot pad; the ground stroke (paint on the paper).", "Türlinien, Griffe, Speichen, Reifenkerne, Nabenschatten, Grill, Lufteinlass, Kennzeichen, Kofferraumpolster; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def car_200():
    s = Sheet(PATH, 200)
    s.ground(E_, "ground-wash", "chassis", [(-2.1, 0.01), (0.0, 0.035), (2.3, 0.01), (2.3, -0.06), (0.0, -0.1), (-2.15, -0.04)])
    s.wash(E_, "body", "chassis", [
        (-1.82, 0.26), (-1.95, 0.5), (-1.9, 0.84), (-1.48, 1.42), (-1.2, 1.495), (0.12, 1.49), (0.36, 1.42), (0.92, 1.0), (1.84, 0.79), (1.95, 0.55), (1.84, 0.26),
        (1.56, 0.25, K), (1.47, 0.52), (1.15, 0.665), (0.83, 0.52), (0.74, 0.22, K), (-0.88, 0.21, K), (-0.98, 0.52), (-1.3, 0.665), (-1.62, 0.52), (-1.7, 0.27, K),
    ], RED, 0.78, 3, holes=[[(-1.3, 1.04, K), (-1.14, 1.4, K), (0.18, 1.395), (0.66, 1.05, K)]])
    s.glaze(E_, "body-shade", "chassis", [(-1.9, 0.42), (-1.86, 0.66), (0.0, 0.75), (1.86, 0.64), (1.9, 0.42), (1.6, 0.3, K), (1.5, 0.54), (1.15, 0.72), (0.8, 0.54), (0.7, 0.26, K), (-0.85, 0.25, K), (-0.95, 0.54), (-1.3, 0.72), (-1.65, 0.54), (-1.74, 0.32, K)], DEEP, 0.5, 3.05)
    s.wash(E_, "tailgate", "hatch", [(-1.52, 1.46), (-1.45, 1.4), (-1.88, 0.82), (-1.95, 0.86)], RED, 0.78, 3.2)
    s.wash(E_, "bonnet", "bonnet", [(0.93, 1.01), (1.86, 0.82), (1.85, 0.76), (0.94, 0.95)], RED, 0.78, 3.2)
    s.glaze(E_, "glass", "chassis", [(-1.27, 1.06, K), (-1.14, 1.38, K), (-0.5, 1.39), (0.1, 1.06, K)], GLASS, 0.75, 3.4)
    for name, cx in WHEELS:
        s.wash(E_, f"tyre-{name}", f"wheel-{name}", ring(cx, 0.3, [0.3, 0.296, 0.303, 0.3, 0.297, 0.302]), RUBBER, 0.45, 3.6)
        s.wash(E_, f"hub-{name}", f"wheel-{name}", ring(cx, 0.3, [0.13, 0.126, 0.133, 0.13, 0.127, 0.132]), "paper", 0.95, 3.7, role="detail")
    s.pencil(E_, "door-line", "chassis", [(-0.3, 1.0), (-0.31, 0.6), (-0.3, 0.24)], 4)
    s.wash(E_, "headlight", "chassis", [(1.6, 0.77), (1.9, 0.72), (1.86, 0.64), (1.66, 0.65)], LAMP, 0.9, 4, role="detail")
    s.wash(E_, "tail-light", "chassis", [(-1.95, 0.6), (-1.88, 0.58), (-1.87, 0.78), (-1.94, 0.8)], DEEP, 0.5, 4, role="detail")
    s.wash(E_, "mirror", "chassis", [(0.78, 1.04), (0.86, 1.11), (0.94, 1.05), (0.84, 0.97)], DEEP, 0.5, 4.1, role="detail")

    s.ground(F_, "ground-wash", "chassis", [(-1.0, 0.012), (0.0, 0.035), (1.2, 0.0), (0.2, -0.1), (-1.05, -0.04)])
    s.wash(F_, "tyre-r", "axle-f", [(-0.81, 0.0, K), (-0.81, 0.36), (-0.66, 0.36), (-0.66, 0.0, K)], RUBBER, 0.45, 1)
    s.wash(F_, "tyre-l", "axle-f", [(0.66, 0.0, K), (0.66, 0.36), (0.81, 0.36), (0.81, 0.0, K)], RUBBER, 0.45, 1)
    s._add(F_, front_hatch(200))
    s.wash(F_, "body", "chassis", [(-0.8, 0.25), (-0.845, 0.6), (-0.8, 1.0), (-0.6, 1.46), (0.0, 1.5), (0.6, 1.46), (0.8, 1.0), (0.845, 0.6), (0.8, 0.25), (0.0, 0.2)], RED, 0.78, 3, holes=[[(-0.7, 1.05, K), (-0.57, 1.42), (0.57, 1.42), (0.7, 1.05, K)]])
    s.glaze(F_, "body-shade", "chassis", [(-0.78, 0.3), (-0.8, 0.5), (0.3, 0.6), (0.74, 0.7), (0.8, 0.9), (0.81, 0.4), (0.76, 0.28), (0.0, 0.23)], DEEP, 0.5, 3.05)
    s.wash(F_, "bonnet", "bonnet", [(-0.64, 0.86), (-0.56, 0.95), (0.0, 0.985), (0.56, 0.95), (0.64, 0.86), (0.0, 0.835)], "paper", 0.95, 3.3)
    s.glaze(F_, "glass", "chassis", [(-0.67, 1.07, K), (-0.55, 1.4, K), (-0.1, 1.41), (0.25, 1.07, K)], GLASS, 0.75, 3.4)
    s.wash(F_, "headlight-r", "chassis", [(-0.8, 0.68), (-0.6, 0.79), (-0.44, 0.72), (-0.6, 0.65)], LAMP, 0.9, 4, role="detail")
    s.wash(F_, "headlight-l", "chassis", [(0.44, 0.72), (0.6, 0.79), (0.8, 0.68), (0.6, 0.65)], LAMP, 0.9, 4, role="detail")
    s.wash(F_, "mirror-r", "chassis", MIRROR_R, DEEP, 0.5, 4.1, role="detail")
    s.wash(F_, "mirror-l", "chassis", MIRROR_L, DEEP, 0.5, 4.1, role="detail")

    s.ground(P_, "ground-wash", "chassis", [(-1.8, -0.9), (0.0, -1.05), (1.9, -0.88), (2.2, -0.2), (2.05, 0.4), (1.9, -0.5), (0.0, -0.88)])
    REAR = [(-1.86, 0.55, K), (-1.52, 0.6, K), (-1.52, -0.6, K), (-1.86, -0.55, K)]
    s.wash(P_, "body", "chassis", [(-1.95, 0.0), (-1.9, 0.6), (-1.6, 0.84), (0.5, 0.845), (1.6, 0.78), (1.94, 0.3), (1.94, -0.3), (1.6, -0.78), (0.5, -0.845), (-1.6, -0.84), (-1.9, -0.6)], RED, 0.78, 3,
           holes=[[(0.36, 0.58), (0.9, 0.71), (0.97, 0.0), (0.9, -0.71), (0.36, -0.58)], REAR])
    s.glaze(P_, "body-shade", "chassis", [(-1.8, -0.74), (-0.8, -0.79), (0.6, -0.8), (1.55, -0.74), (1.86, -0.3), (1.86, 0.25), (1.6, -0.55), (0.6, -0.69), (-0.8, -0.7)], DEEP, 0.5, 3.05)
    s.wash(P_, "roof", "chassis", [(-1.45, 0.6, K), (-0.6, 0.61), (0.3, 0.59, K), (0.34, 0.0), (0.3, -0.59, K), (-0.6, -0.61), (-1.45, -0.6, K), (-1.48, 0.0)], RED, 0.78, 3.2)
    s.glaze(P_, "roof-light", "chassis", [(-1.3, 0.5), (0.2, 0.5), (0.22, 0.28), (-1.25, 0.32)], "paper", 0.95, 3.25)
    s.wash(P_, "bonnet", "bonnet", [(0.97, 0.68, K), (1.5, 0.66), (1.84, 0.5), (1.85, 0.0), (1.84, -0.5), (1.5, -0.66), (0.97, -0.68, K)], RED, 0.78, 3.2)
    s.glaze(P_, "windscreen", "chassis", [(0.4, 0.54), (0.88, 0.67), (0.93, 0.0), (0.42, 0.0)], GLASS, 0.75, 3.4)
    s.wash(P_, "tailgate", "hatch", [(-1.93, 0.6, K), (-1.47, 0.63, K), (-1.47, -0.63, K), (-1.93, -0.6, K), (-1.945, 0.0)], RED, 0.78, 3.3, holes=[REAR])
    s.wash(P_, "mirror-l", "chassis", [(0.78, 0.84), (0.82, 0.94), (0.92, 0.95), (0.9, 0.83)], DEEP, 0.5, 4.1, role="detail", curve=False)
    s.wash(P_, "mirror-r", "chassis", [(0.78, -0.84), (0.9, -0.83), (0.92, -0.95), (0.82, -0.94)], DEEP, 0.5, 4.1, role="detail", curve=False)

    body = [
        soft("underbody", "chassis", TRIM, RUBBER, [(-1.88, 0.5, 0, 0.55, 0.22, 4), (0, 0.53, 0, 0.66, 0.33, 5), (1.88, 0.47, 0, 0.55, 0.2, 4)], rot=CROSS, role="texture", tone=0.3),
        soft("shoulder", "chassis", PAINT, RED, [(-1.95, 0.8, 0, 0.62, 0.13, 4), (-1.75, 0.8, 0, 0.845, 0.185, 6), (0.6, 0.8, 0, 0.855, 0.185, 6), (1.5, 0.73, 0, 0.84, 0.13, 6), (1.94, 0.65, 0, 0.62, 0.08, 4)], rot=CROSS, tone=0.65),
        soft("flank", "chassis", PAINT, DEEP, [(-0.94, 0.44, 0, 0.82, 0.2, 4), (-0.1, 0.44, 0, 0.875, 0.25, 6), (0.77, 0.44, 0, 0.82, 0.2, 4)], rot=CROSS, role="texture", tone=0.45),
        soft("nose", "chassis", PAINT, DEEP, [(1.5, 0.42, 0, 0.8, 0.17, 4), (1.75, 0.425, 0, 0.86, 0.22, 5), (1.95, 0.42, 0, 0.5, 0.15, 3)], rot=CROSS, role="texture", tone=0.45),
        soft("tail", "chassis", PAINT, DEEP, [(-1.955, 0.46, 0, 0.55, 0.2, 3), (-1.8, 0.445, 0, 0.86, 0.24, 5), (-1.66, 0.44, 0, 0.8, 0.18, 4)], rot=CROSS, role="texture", tone=0.45),
        soft("cabin", "chassis", PAINT, RED, [(0.98, 0.99, 0, 0.72, 0.05, 4.5), (0.45, 1.2, 0, 0.765, 0.27, 4.5), (-0.6, 1.225, 0, 0.765, 0.275, 4.5), (-1.45, 1.19, 0, 0.755, 0.265, 4.5), (-1.72, 1.0, 0, 0.72, 0.1, 4.5)], rot=CROSS, tone=0.65),
        blob("windscreen", "chassis", PANE, GLASS, (0.705, 1.25, 0), (0.33, 0.04, 0.68), q=SCREEN, role="glazing", tone=0.85),
        soft("bonnet", "bonnet", PAINT, RED, [(-0.06, 0, 0, 0.025, 0.7, 4), (0.45, 0.008, 0, 0.04, 0.78, 4), (0.95, -0.01, 0, 0.02, 0.6, 4)], tone=0.65),
        soft("tailgate", "hatch", PAINT, RED, [(-0.02, 0, 0, 0.025, 0.6, 4), (0.4, 0.005, 0, 0.05, 0.7, 4), (0.77, 0, 0, 0.025, 0.62, 4)], tone=0.6),
        blob("rear-glass", "hatch", PANE, GLASS, (0.28, -0.035, 0), (0.21, 0.04, 0.63), role="glazing", tone=0.85),
    ]
    for side, k in (("l", 1), ("r", -1)):
        body += [
            soft(f"glass-{side}", "chassis", PANE, GLASS, [(0.66, 1.1, 0.74 * k, 0.02, 0.07, 3), (-0.3, 1.22, 0.748 * k, 0.045, 0.2, 3), (-1.36, 1.18, 0.735 * k, 0.02, 0.1, 3)], rot=CROSS, role="glazing", tone=0.85),
            blob(f"mirror-{side}", "chassis", PAINT, DEEP, (0.85, 1.035, 0.87 * k), (0.09, 0.07, 0.08), role="detail", tone=0.45),
        ]
        for end in ("f", "r"):
            body += [
                lathe(f"tyre-{end}{side}", f"wheel-{end}", TYRE, RUBBER, [(0.63, 0), (0.66, 0.28), (0.73, 0.3), (0.8, 0.28), (0.823, 0)], [0, 0, k], [0, 0, 0], tone=0.25),
                blob(f"hub-{end}{side}", f"wheel-{end}", ALLOY, "paper", (0, 0, 0.826 * k), (0.13, 0.13, 0.02), role="detail", tone=0.9),
            ]
    s.body(body)
    s.decisions = {
        "essence": text("A quarter of the size: one pale alizarin loaf with a single band of full alizarin below the belt, one band of glass reserved as paper with one pale ultramarine reflection, tyres as dark touches with a paper dot, one door line, and the headlight, tail light and mirror as three small touches. The ground stroke stays.", "Ein Viertel der Größe: ein Laib in hellem Alizarin mit einem einzigen Band vollen Alizarins unter der Gürtellinie, ein Glasband als freigelassenes Papier mit einer hellen Ultramarin-Spiegelung, Reifen als dunkle Tupfer mit einem Papierpunkt, eine Türlinie und Scheinwerfer, Rücklicht und Spiegel als drei kleine Tupfer. Der Bodenstrich bleibt."),
        "proportions": text("3.90 m long, 1.69 m wide (1.90 m over the mirrors), 1.50 m high; the body contour carries 21 placed points, bonnet and tailgate are painted 60 mm thick.", "3,90 m lang, 1,69 m breit (1,90 m über die Spiegel), 1,50 m hoch; der Karosserieumriss trägt 21 gesetzte Punkte, Haube und Heckklappe sind 60 mm dick gemalt."),
        "simplified": text("Both side windows are one reserved band without a pillar; wheel wells merge into the tyres; one second wash per view; the bonnet is the paper light of the front view.", "Beide Seitenfenster sind ein freigelassenes Band ohne Säule; die Radkästen gehen in den Reifen auf; eine zweite Lavierung je Ansicht; die Haube ist das Papierlicht der Vorderansicht."),
        "omitted": text("Cool glaze, deep reflections, belt line, front door line, grille, plate, side glass in plan, bonnet light, rear glass wash.", "Kühle Lasur, tiefe Spiegelungen, Gürtellinie, vordere Türlinie, Grill, Kennzeichen, Seitenglas im Grundriss, Haubenlicht, Heckscheibenlavierung."),
    }
    s.volume_decisions = {
        "essence": text("Twenty-two soft bodies: cabin loaf on a shoulder, flank, nose and tail in full alizarin two centimetres proud over the dark underbody, one glass pad per side, windscreen and rear glass, bonnet and tailgate on their hinges, four tyres with paper hub dots, two mirror blobs.", "Zweiundzwanzig weiche Körper: Kabinenlaib auf einer Schulter, Flanke, Bug und Heck in vollem Alizarin, zwei Zentimeter vor dem dunklen Unterboden, ein Glaspolster je Seite, Front- und Heckscheibe, Haube und Heckklappe an ihren Scharnieren, vier Reifen mit Papiernabenpunkten, zwei Spiegeltupfer."),
        "proportions": text("As the 1:200 drawing; second washes proud by 15 to 20 mm.", "Wie die Zeichnung 1:200; zweite Lavierungen stehen 15 bis 20 mm vor."),
        "simplified": text("Every loft has three to five placed sections; hubs are flat ellipsoids.", "Jedes Loft hat drei bis fünf gesetzte Schnitte; Naben sind flache Ellipsoide."),
        "omitted": text("Lights, sill glaze, paper lights, deep reflections, door line; the ground stroke (paint on the paper).", "Leuchten, Schwellerlasur, Papierlichter, tiefe Spiegelungen, Türlinie; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def car_500():
    s = Sheet(PATH, 500)
    s.ground(E_, "ground-wash", "chassis", [(-2.1, 0.02), (0.0, 0.05), (2.4, 0.0), (0.5, -0.14), (-2.1, -0.06)])
    s.wash(E_, "body", "chassis", [(-1.9, 0.24), (-1.95, 0.6), (-1.5, 1.4), (-1.1, 1.485), (0.2, 1.465), (0.92, 1.0), (1.9, 0.78), (1.95, 0.4), (1.8, 0.24)], RED, 0.78, 3)
    s.glaze(E_, "glass", "chassis", [(-1.25, 1.05, K), (-1.12, 1.4, K), (0.16, 1.39), (0.64, 1.05, K)], GLASS, 0.75, 3.4)
    s.glaze(E_, "drop", "chassis", [(-0.6, 0.28), (0.6, 0.3), (1.85, 0.3, K), (1.9, 0.6), (1.0, 0.72), (0.0, 0.6)], DEEP, 0.5, 3.05)
    s.wash(E_, "tailgate", "hatch", [(-1.5, 1.4), (-1.4, 1.36), (-1.82, 0.8), (-1.92, 0.84)], RED, 0.78, 3.2, curve=False)
    s.wash(E_, "bonnet", "bonnet", [(0.96, 0.975), (1.86, 0.785), (1.84, 0.71), (0.97, 0.895)], RED, 0.78, 3.2, curve=False)
    for name, cx in WHEELS:
        s.wash(E_, f"tyre-{name}", f"wheel-{name}", ring(cx, 0.3, [0.3, 0.295, 0.303, 0.3, 0.296, 0.302]), RUBBER, 0.45, 3.6)

    s.ground(F_, "ground-wash", "chassis", [(-1.0, 0.02), (0.0, 0.05), (1.2, 0.0), (0.2, -0.14), (-1.0, -0.06)])
    s.wash(F_, "tyre-r", "axle-f", [(-0.81, 0.0, K), (-0.81, 0.36), (-0.64, 0.36), (-0.64, 0.0, K)], RUBBER, 0.45, 1)
    s.wash(F_, "tyre-l", "axle-f", [(0.64, 0.0, K), (0.64, 0.36), (0.81, 0.36), (0.81, 0.0, K)], RUBBER, 0.45, 1)
    s._add(F_, front_hatch(500))
    s.wash(F_, "body", "chassis", [(-0.8, 0.24, K), (-0.85, 0.7), (-0.62, 1.43), (0.0, 1.49), (0.62, 1.43), (0.85, 0.7), (0.8, 0.24, K)], RED, 0.78, 3)
    s.glaze(F_, "glass", "chassis", [(-0.68, 1.06, K), (-0.56, 1.41), (0.56, 1.41), (0.68, 1.06, K)], GLASS, 0.75, 3.4)
    s.glaze(F_, "drop", "chassis", [(0.0, 0.28), (0.78, 0.3, K), (0.82, 0.8), (0.5, 0.62)], DEEP, 0.5, 3.05)

    s.ground(P_, "ground-wash", "chassis", [(-1.7, -0.9), (0.5, -1.08), (2.2, -0.6), (2.1, 0.3), (1.9, -0.6), (0.3, -0.9)])
    s.wash(P_, "body", "chassis", [(-1.95, 0.0), (-1.9, 0.6), (-1.6, 0.84), (0.0, 0.85), (1.5, 0.8), (1.94, 0.3), (1.94, -0.3), (1.5, -0.8), (0.0, -0.85), (-1.6, -0.84), (-1.9, -0.6)], RED, 0.78, 3)
    s.glaze(P_, "drop", "chassis", [(-1.5, -0.74, K), (0.0, -0.75), (1.4, -0.71, K), (1.82, -0.3), (1.8, 0.25), (1.3, -0.35), (0.0, -0.5)], DEEP, 0.5, 3.05)
    s.wash(P_, "bonnet", "bonnet", [(1.0, 0.66, K), (1.6, 0.62), (1.84, 0.4), (1.84, -0.4), (1.6, -0.62), (1.0, -0.66, K)], RED, 0.78, 3.2)
    s.wash(P_, "tailgate", "hatch", [(-1.9, 0.6, K), (-1.47, 0.63, K), (-1.47, -0.63, K), (-1.9, -0.6, K)], RED, 0.78, 3.3)
    s.glaze(P_, "glass", "chassis", [(0.38, 0.6, K), (0.92, 0.7, K), (0.97, 0.0), (0.92, -0.7, K), (0.38, -0.6, K), (0.42, 0.0)], GLASS, 0.75, 3.4)

    body = [
        soft("body", "chassis", PAINT, RED, [(-1.95, 0.62, 0, 0.6, 0.3, 4), (-1.75, 0.62, 0, 0.84, 0.38, 6), (0.6, 0.62, 0, 0.85, 0.38, 6), (1.5, 0.58, 0, 0.84, 0.33, 6), (1.945, 0.54, 0, 0.6, 0.25, 4)], rot=CROSS, tone=0.65),
        soft("cabin", "chassis", PAINT, RED, [(0.98, 0.99, 0, 0.72, 0.05, 4.5), (0.4, 1.21, 0, 0.765, 0.28, 4.5), (-1.3, 1.215, 0, 0.76, 0.28, 4.5), (-1.72, 1.0, 0, 0.72, 0.1, 4.5)], rot=CROSS, tone=0.65),
        soft("glass", "chassis", PANE, GLASS, [(0.8, 1.1, 0, 0.78, 0.06, 4.5), (0.4, 1.22, 0, 0.79, 0.17, 4.5), (-1.2, 1.22, 0, 0.785, 0.17, 4.5), (-1.6, 1.12, 0, 0.76, 0.08, 4.5)], rot=CROSS, role="glazing", tone=0.85),
        soft("drop", "chassis", PAINT, DEEP, [(-0.9, 0.42, 0, 0.82, 0.16, 4), (-0.1, 0.42, 0, 0.88, 0.2, 6), (0.75, 0.42, 0, 0.82, 0.16, 4)], rot=CROSS, role="texture", tone=0.45),
        soft("bonnet", "bonnet", PAINT, RED, [(-0.06, 0, 0, 0.03, 0.7, 4), (0.45, 0.008, 0, 0.045, 0.78, 4), (0.95, -0.01, 0, 0.025, 0.6, 4)], tone=0.65),
        soft("tailgate", "hatch", PAINT, RED, [(-0.02, 0, 0, 0.03, 0.6, 4), (0.4, 0.005, 0, 0.055, 0.7, 4), (0.77, 0, 0, 0.03, 0.62, 4)], tone=0.6),
    ]
    for side, k in (("l", 1), ("r", -1)):
        for end in ("f", "r"):
            body.append(lathe(f"tyre-{end}{side}", f"wheel-{end}", TYRE, RUBBER, [(0.64, 0), (0.68, 0.28), (0.76, 0.3), (0.84, 0.28), (0.865, 0)], [0, 0, k], [0, 0, 0], tone=0.25))
    s.body(body)
    s.decisions = {
        "essence": text("The car as a blot, 8 mm long on the paper: one pale alizarin wash, a touch of pale ultramarine for the glass, two neutral-tint tyre touches and one drop of full alizarin low on the nose side. Bonnet and tailgate are only their pencil contour on the hinges. The ultramarine dash on the ground stays.", "Das Auto als Fleck, 8 mm lang auf dem Papier: eine helle Alizarin-Lavierung, ein Tupfer helles Ultramarin für das Glas, zwei Reifentupfer in Neutraltinte und ein Tropfen volles Alizarin tief auf der Bugseite. Haube und Heckklappe sind nur ihr Bleistiftumriss an den Scharnieren. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("3.90 m long, 1.70 m wide, 1.50 m high, wheels 0.60 m; the body contour carries 9 placed points and no wheel arch.", "3,90 m lang, 1,70 m breit, 1,50 m hoch, Räder 0,60 m; der Karosserieumriss trägt 9 gesetzte Punkte und keinen Radlauf."),
        "simplified": text("The glass is a wash over the greenhouse, not reserved paper; all second washes are one drop; the tyres are plain rings without hub.", "Das Glas ist eine Lavierung über dem Aufbau, kein freigelassenes Papier; alle zweiten Lavierungen sind ein Tropfen; die Reifen sind schlichte Ringe ohne Nabe."),
        "omitted": text("Mirrors, lights, hubs, wheel arches, roof, every pencil line, paper lights.", "Spiegel, Leuchten, Naben, Radläufe, Dach, jede Bleistiftlinie, Papierlichter."),
    }
    s.volume_decisions = {
        "essence": text("Ten soft bodies: a pale body loaf, the cabin loaf, a band of pale ultramarine glass round it, the drop of full alizarin proud between the axles, bonnet and tailgate on their hinges and four tyres that stand 15 mm out of the body.", "Zehn weiche Körper: ein heller Karosserielaib, der Kabinenlaib, ein Band aus hellem Ultramaringlas darum, der Tropfen volles Alizarin, der zwischen den Achsen vorsteht, Haube und Heckklappe an ihren Scharnieren und vier Reifen, die 15 mm aus der Karosserie stehen."),
        "proportions": text("As the 1:500 drawing; the drop stands 30 mm proud.", "Wie die Zeichnung 1:500; der Tropfen steht 30 mm vor."),
        "simplified": text("Shoulder and lower body are one loaf; the glass is one band round the cabin; no wheel arches.", "Schulter und Unterkörper sind ein Laib; das Glas ist ein Band um die Kabine; keine Radläufe."),
        "omitted": text("Underbody, mirrors, lights, hubs; the ground dash (paint on the paper).", "Unterboden, Spiegel, Leuchten, Naben; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


car_100()
car_200()
car_500()
