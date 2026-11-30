"""🚗 City car in aquarell: an alizarin body whose first wash leaves the roof and shoulder pale, a full alizarin second wash below the belt, windows reserved as bare paper with ultramarine reflections."""
s = Sheet("🚜️vehicles/city-car")
E_, F_, P_ = "elevation", "front", "plan"
RED, DEEP, GLASS, SKY, COOL, RUBBER, DARK, LAMP = "alizarin-pale", "alizarin", "ultramarine-pale", "ultramarine", "shadow-blue", "neutral-tint", "sepia", "yellow-ochre-pale"

# side elevation (ahead, up)
s.ground(E_, "ground-wash", "chassis", [(-2.1, 0.01), (-1.0, 0.03), (0.4, 0.02), (1.8, 0.024), (2.4, 0.0), (2.2, -0.05), (0.6, -0.075), (-1.2, -0.07), (-2.15, -0.03)])
for name, cx in (("r", -1.3), ("f", 1.15)):
    s.glaze(E_, f"well-{name}", "chassis", [(cx - 0.35, 0.3), (cx - 0.32, 0.47), (cx - 0.18, 0.61), (cx, 0.655), (cx + 0.18, 0.61), (cx + 0.32, 0.47), (cx + 0.35, 0.3), (cx + 0.15, 0.33), (cx - 0.15, 0.32)], RUBBER, 0.45, 1)
s.wash(E_, "body", "chassis", [
    (-1.8, 0.27), (-1.93, 0.33), (-1.964, 0.5), (-1.955, 0.7), (-1.9, 0.84),
    (-1.74, 1.04), (-1.6, 1.24), (-1.48, 1.41),
    (-1.3, 1.485), (-0.9, 1.5), (-0.3, 1.497), (0.1, 1.49), (0.32, 1.45),
    (0.6, 1.26), (0.9, 1.02),
    (1.3, 0.92), (1.7, 0.84), (1.86, 0.79),
    (1.95, 0.68), (1.965, 0.5), (1.94, 0.33), (1.84, 0.26), (1.58, 0.25),
    (1.515, 0.3), (1.47, 0.48), (1.33, 0.62), (1.15, 0.665), (0.97, 0.62), (0.83, 0.48), (0.785, 0.3),
    (0.68, 0.2), (0.0, 0.19), (-0.82, 0.195),
    (-0.935, 0.3), (-0.98, 0.48), (-1.12, 0.62), (-1.3, 0.665), (-1.48, 0.62), (-1.62, 0.48), (-1.665, 0.3),
], RED, 0.78, 3, holes=[
    [(-1.3, 1.04), (-1.22, 1.24), (-1.16, 1.4), (-0.8, 1.415), (-0.44, 1.405), (-0.43, 1.2), (-0.44, 1.04), (-0.85, 1.03)],
    [(-0.27, 1.04), (-0.28, 1.22), (-0.27, 1.405), (0.0, 1.41), (0.2, 1.395), (0.42, 1.24), (0.66, 1.05), (0.2, 1.035)],
])
s.glaze(E_, "body-shade", "chassis", [
    (-1.9, 0.4), (-1.9, 0.62), (-1.5, 0.74), (-1.0, 0.7), (-0.3, 0.76), (0.4, 0.7), (0.9, 0.75), (1.4, 0.72), (1.86, 0.64), (1.91, 0.45), (1.84, 0.31), (1.6, 0.3),
    (1.54, 0.5), (1.36, 0.67), (1.15, 0.715), (0.94, 0.67), (0.78, 0.5), (0.72, 0.27), (0.0, 0.23), (-0.87, 0.26), (-0.93, 0.5), (-1.09, 0.67), (-1.3, 0.715), (-1.51, 0.67), (-1.67, 0.5), (-1.72, 0.32),
], DEEP, 0.5, 3.05)
s.glaze(E_, "body-cool", "chassis", [(-0.84, 0.22), (-0.4, 0.212), (0.3, 0.21), (0.68, 0.22), (0.7, 0.32), (0.2, 0.35), (-0.5, 0.33), (-0.86, 0.34)], COOL, 0.7, 3.06)
s.wash(E_, "tailgate", "hatch", [(-1.52, 1.45), (-1.47, 1.4), (-1.59, 1.23), (-1.73, 1.03), (-1.89, 0.83), (-1.935, 0.84), (-1.86, 1.0), (-1.7, 1.24), (-1.58, 1.4)], RED, 0.78, 3.2)
s.glaze(E_, "tailgate-glass", "hatch", [(-1.56, 1.37), (-1.53, 1.35), (-1.62, 1.22), (-1.72, 1.08), (-1.76, 1.1), (-1.66, 1.25)], GLASS, 0.75, 3.25)
s.wash(E_, "bonnet", "bonnet", [(0.93, 1.0), (1.3, 0.95), (1.7, 0.87), (1.86, 0.81), (1.85, 0.78), (1.6, 0.835), (1.3, 0.905), (0.94, 0.96)], RED, 0.78, 3.2)
s.glaze(E_, "glass-rear-wash", "chassis", [(-1.28, 1.05), (-1.2, 1.25), (-1.14, 1.39), (-0.95, 1.4), (-0.75, 1.2), (-0.6, 1.05), (-0.9, 1.04)], GLASS, 0.75, 3.4)
s.glaze(E_, "glass-rear-sky", "chassis", [(-0.64, 1.39), (-0.46, 1.39), (-0.45, 1.1), (-0.5, 1.07), (-0.56, 1.2)], GLASS, 0.75, 3.4)
s.glaze(E_, "glass-rear-deep", "chassis", [(-1.26, 1.06), (-1.2, 1.2), (-1.0, 1.17), (-0.85, 1.05), (-1.05, 1.045)], SKY, 0.5, 3.45)
s.glaze(E_, "glass-front-wash", "chassis", [(-0.26, 1.05), (-0.265, 1.3), (-0.2, 1.395), (-0.02, 1.4), (0.14, 1.2), (0.3, 1.05), (0.0, 1.045)], GLASS, 0.75, 3.4)
s.glaze(E_, "glass-front-sky", "chassis", [(0.12, 1.38), (0.22, 1.375), (0.4, 1.23), (0.62, 1.06), (0.42, 1.05), (0.3, 1.2)], GLASS, 0.75, 3.4)
s.glaze(E_, "glass-front-deep", "chassis", [(-0.25, 1.06), (-0.25, 1.2), (-0.1, 1.17), (0.05, 1.05), (-0.1, 1.045)], SKY, 0.5, 3.45)
for name, cx in (("r", -1.3), ("f", 1.15)):
    s.wash(E_, f"tyre-{name}", f"wheel-{name}", ring(cx, 0.3, [0.3, 0.297, 0.302, 0.3, 0.296, 0.3, 0.303, 0.298, 0.3, 0.3, 0.299, 0.302]), RUBBER, 0.45, 3.6)
    s.glaze(E_, f"tyre-core-{name}", f"axle-{name}", [(cx, 0.03), (cx + 0.18, 0.09), (cx + 0.265, 0.28), (cx + 0.21, 0.45), (cx + 0.19, 0.32), (cx + 0.13, 0.17), (cx - 0.03, 0.1), (cx - 0.16, 0.12)], DARK, 0.25, 3.62)
    s.wash(E_, f"hub-{name}", f"wheel-{name}", ring(cx, 0.3, [0.17, 0.166, 0.172, 0.17, 0.165, 0.171, 0.168, 0.172]), "paper", 0.95, 3.7, role="detail")
    s.glaze(E_, f"hub-shade-{name}", f"wheel-{name}", [(cx - 0.02, 0.17), (cx + 0.1, 0.21), (cx + 0.15, 0.31), (cx + 0.1, 0.39), (cx + 0.07, 0.3), (cx + 0.03, 0.23)], "neutral-tint-pale", 0.75, 3.72)
    s.pencil(E_, f"spoke-a-{name}", f"wheel-{name}", [(cx - 0.13, 0.22), (cx, 0.3), (cx + 0.14, 0.25)], 3.8, curve=False)
    s.pencil(E_, f"spoke-b-{name}", f"wheel-{name}", [(cx, 0.3), (cx + 0.01, 0.45)], 3.8)
s.pencil(E_, "belt-line", "chassis", [(-1.85, 0.93), (-1.0, 0.965), (0.0, 0.97), (0.86, 0.96)], 4)
s.pencil(E_, "door-line-rear", "chassis", [(-0.3, 0.99), (-0.31, 0.6), (-0.3, 0.24)], 4)
s.pencil(E_, "door-line-front", "chassis", [(0.72, 0.98), (0.75, 0.6), (0.74, 0.26)], 4)
s.pencil(E_, "handle-rear", "chassis", [(-0.62, 0.9), (-0.48, 0.902)], 4)
s.pencil(E_, "handle-front", "chassis", [(0.4, 0.9), (0.54, 0.898)], 4)
s.wash(E_, "headlight", "chassis", [(1.62, 0.76), (1.78, 0.752), (1.9, 0.7), (1.86, 0.66), (1.7, 0.662)], LAMP, 0.9, 4, role="detail")
s.wash(E_, "tail-light", "chassis", [(-1.95, 0.62), (-1.905, 0.6), (-1.895, 0.76), (-1.94, 0.78)], DEEP, 0.5, 4, role="detail")
s.wash(E_, "mirror", "chassis", [(0.78, 1.04), (0.86, 1.1), (0.93, 1.07), (0.92, 1.0), (0.83, 0.98)], DEEP, 0.5, 4.1, role="detail")

# front elevation (left, up)
s.ground(F_, "ground-wash", "chassis", [(-1.0, 0.012), (0.0, 0.03), (1.05, 0.016), (1.3, -0.02), (0.8, -0.07), (-0.6, -0.075), (-1.05, -0.03)])
s.wash(F_, "tyre-r", "axle-f", [(-0.81, 0.03), (-0.812, 0.2), (-0.805, 0.35), (-0.74, 0.37), (-0.668, 0.35), (-0.66, 0.2), (-0.662, 0.03), (-0.74, 0.0)], RUBBER, 0.45, 1)
s.wash(F_, "tyre-l", "axle-f", [(0.655, 0.02), (0.66, 0.2), (0.666, 0.35), (0.74, 0.37), (0.806, 0.35), (0.812, 0.2), (0.806, 0.03), (0.735, 0.0)], RUBBER, 0.45, 1)
REAR_GLASS = [(-0.56, 1.06), (-0.5, 1.38), (0.0, 1.41), (0.5, 1.38), (0.56, 1.06), (0.0, 1.04)]
s.wash(F_, "tailgate", "hatch", [(-0.6, 0.84), (-0.63, 1.2), (-0.52, 1.43), (0.0, 1.45), (0.52, 1.43), (0.63, 1.2), (0.6, 0.84), (0.0, 0.82)], RED, 0.78, 1.9, holes=[REAR_GLASS])
s.glaze(F_, "rear-glass", "hatch", [(-0.56, 1.06), (-0.5, 1.38), (0.0, 1.41), (0.5, 1.38), (0.56, 1.06), (0.0, 1.04)], GLASS, 0.75, 2)
s.wash(F_, "body", "chassis", [
    (-0.8, 0.25), (-0.84, 0.45), (-0.845, 0.8), (-0.82, 0.98), (-0.74, 1.05), (-0.66, 1.3), (-0.6, 1.46), (-0.4, 1.497), (0.0, 1.502), (0.4, 1.498), (0.6, 1.46),
    (0.66, 1.3), (0.74, 1.05), (0.82, 0.98), (0.845, 0.8), (0.84, 0.45), (0.8, 0.25), (0.4, 0.2), (0.0, 0.19), (-0.4, 0.2),
], RED, 0.78, 3, holes=[[(-0.7, 1.05), (-0.65, 1.25), (-0.57, 1.42), (0.0, 1.44), (0.57, 1.42), (0.65, 1.25), (0.7, 1.05), (0.0, 1.03)]])
s.glaze(F_, "body-shade", "chassis", [(-0.79, 0.3), (-0.81, 0.5), (-0.6, 0.6), (-0.2, 0.57), (0.2, 0.6), (0.5, 0.58), (0.7, 0.66), (0.74, 0.9), (0.8, 0.94), (0.82, 0.8), (0.815, 0.5), (0.78, 0.3), (0.4, 0.235), (0.0, 0.225), (-0.4, 0.235)], DEEP, 0.5, 3.05)
s.glaze(F_, "body-cool", "chassis", [(-0.6, 0.23), (0.0, 0.215), (0.7, 0.24), (0.72, 0.32), (0.2, 0.35), (-0.5, 0.33)], COOL, 0.7, 3.06)
s.wash(F_, "bonnet", "bonnet", [(-0.66, 0.86), (-0.6, 0.95), (-0.3, 0.985), (0.0, 0.992), (0.3, 0.985), (0.6, 0.95), (0.66, 0.86), (0.3, 0.835), (0.0, 0.83), (-0.3, 0.836)], "paper", 0.95, 3.3)
s.glaze(F_, "glass-wash", "chassis", [(-0.67, 1.07), (-0.62, 1.26), (-0.55, 1.4), (-0.2, 1.42), (0.05, 1.25), (0.25, 1.06), (-0.2, 1.05)], GLASS, 0.75, 3.4)
s.glaze(F_, "glass-sky", "chassis", [(0.2, 1.42), (0.54, 1.4), (0.62, 1.25), (0.67, 1.07), (0.45, 1.06), (0.3, 1.22)], GLASS, 0.75, 3.4)
s.glaze(F_, "glass-deep", "chassis", [(-0.65, 1.08), (-0.6, 1.22), (-0.3, 1.18), (-0.1, 1.06), (-0.4, 1.055)], SKY, 0.5, 3.45)
s.wash(F_, "headlight-r", "chassis", [(-0.8, 0.69), (-0.77, 0.76), (-0.6, 0.78), (-0.44, 0.72), (-0.6, 0.665)], LAMP, 0.9, 4, role="detail")
s.wash(F_, "headlight-l", "chassis", [(0.45, 0.72), (0.62, 0.78), (0.78, 0.762), (0.8, 0.68), (0.6, 0.66)], LAMP, 0.9, 4, role="detail")
s.wash(F_, "grille", "chassis", [(-0.3, 0.63), (0.0, 0.622), (0.3, 0.632), (0.29, 0.7), (0.0, 0.708), (-0.29, 0.7)], RUBBER, 0.45, 4, role="detail")
s.glaze(F_, "intake", "chassis", [(-0.5, 0.3), (0.0, 0.29), (0.5, 0.302), (0.48, 0.4), (0.0, 0.41), (-0.48, 0.398)], RUBBER, 0.45, 4)
s.wash(F_, "plate", "chassis", [(-0.2, 0.452), (0.2, 0.45), (0.202, 0.55), (-0.198, 0.553)], "paper", 0.95, 4.1, role="detail", curve=False)
s.wash(F_, "mirror-r", "chassis", [(-0.83, 1.02), (-0.86, 0.98), (-0.94, 1.0), (-0.95, 1.06), (-0.9, 1.09)], DEEP, 0.5, 4.1, role="detail")
s.wash(F_, "mirror-l", "chassis", [(0.83, 1.02), (0.9, 1.09), (0.95, 1.06), (0.94, 1.0), (0.86, 0.98)], DEEP, 0.5, 4.1, role="detail")

# plan (ahead, left)
s.ground(P_, "ground-wash", "chassis", [(-1.8, -0.9), (-0.5, -1.02), (1.0, -1.0), (1.9, -0.86), (2.16, -0.4), (2.14, 0.3), (2.0, 0.5), (1.98, -0.3), (1.8, -0.72), (0.8, -0.87), (-0.8, -0.88)])
s.wash(P_, "body", "chassis", [
    (-1.96, 0.0), (-1.94, 0.5), (-1.85, 0.76), (-1.6, 0.835), (-0.5, 0.845), (0.6, 0.84), (1.5, 0.8), (1.85, 0.68), (1.955, 0.35),
    (1.965, 0.0), (1.955, -0.35), (1.85, -0.68), (1.5, -0.8), (0.6, -0.84), (-0.5, -0.845), (-1.6, -0.835), (-1.85, -0.76), (-1.94, -0.5),
], RED, 0.78, 3, holes=[
    [(0.36, 0.58), (0.6, 0.66), (0.9, 0.71), (0.95, 0.4), (0.97, 0.0), (0.95, -0.4), (0.9, -0.71), (0.6, -0.66), (0.36, -0.58), (0.4, 0.0)],
    [(-1.86, 0.55), (-1.52, 0.6), (-1.5, 0.0), (-1.52, -0.6), (-1.86, -0.55), (-1.9, 0.0)],
])
s.glaze(P_, "body-shade", "chassis", [(-1.82, -0.72), (-1.0, -0.8), (0.5, -0.8), (1.48, -0.76), (1.8, -0.64), (1.91, -0.3), (1.92, 0.2), (1.84, 0.4), (1.8, -0.2), (1.62, -0.56), (1.2, -0.7), (0.3, -0.71), (-0.9, -0.7)], DEEP, 0.5, 3.05)
s.wash(P_, "roof", "chassis", [(-1.45, 0.6), (-0.6, 0.61), (0.3, 0.59), (0.34, 0.0), (0.3, -0.59), (-0.6, -0.61), (-1.45, -0.6), (-1.48, 0.0)], RED, 0.78, 3.2)
s.glaze(P_, "roof-light", "chassis", [(-1.3, 0.5), (-0.4, 0.53), (0.2, 0.5), (0.22, 0.3), (-0.4, 0.36), (-1.25, 0.34)], "paper", 0.95, 3.25)
s.glaze(P_, "side-glass-l", "chassis", [(-1.25, 0.65), (-0.4, 0.655), (0.3, 0.63), (0.5, 0.7), (0.2, 0.775), (-0.6, 0.785), (-1.3, 0.78)], GLASS, 0.75, 3.3)
s.glaze(P_, "side-glass-r", "chassis", [(-1.25, -0.65), (-1.3, -0.775), (-0.6, -0.78), (0.2, -0.772), (0.5, -0.7), (0.3, -0.635), (-0.4, -0.65)], GLASS, 0.75, 3.3)
s.wash(P_, "bonnet", "bonnet", [(0.97, 0.68), (1.5, 0.66), (1.84, 0.5), (1.85, 0.0), (1.84, -0.5), (1.5, -0.66), (0.97, -0.68), (0.99, 0.0)], RED, 0.78, 3.2)
s.glaze(P_, "bonnet-light", "bonnet", [(1.05, 0.6), (1.5, 0.58), (1.75, 0.42), (1.7, 0.2), (1.45, 0.4), (1.08, 0.44)], "paper", 0.95, 3.25)
s.glaze(P_, "windscreen-wash", "chassis", [(0.4, 0.54), (0.6, 0.62), (0.88, 0.67), (0.92, 0.4), (0.93, 0.1), (0.7, 0.0), (0.42, 0.1)], GLASS, 0.75, 3.4)
s.glaze(P_, "windscreen-sky", "chassis", [(0.43, -0.2), (0.7, -0.25), (0.93, -0.2), (0.92, -0.45), (0.88, -0.67), (0.6, -0.62), (0.4, -0.54)], GLASS, 0.75, 3.4)
s.glaze(P_, "windscreen-deep", "chassis", [(0.6, -0.6), (0.86, -0.64), (0.9, -0.4), (0.7, -0.42)], SKY, 0.5, 3.45)
s.wash(P_, "tailgate", "hatch", [(-1.93, 0.6), (-1.47, 0.63), (-1.46, 0.0), (-1.47, -0.63), (-1.93, -0.6), (-1.94, 0.0)], RED, 0.78, 3.3, holes=[[(-1.86, 0.55), (-1.52, 0.6), (-1.5, 0.0), (-1.52, -0.6), (-1.86, -0.55), (-1.9, 0.0)]])
s.glaze(P_, "rear-glass", "hatch", [(-1.84, 0.52), (-1.54, 0.57), (-1.52, 0.0), (-1.54, -0.57), (-1.84, -0.52), (-1.88, 0.0)], GLASS, 0.75, 3.4)
s.glaze(P_, "rear-glass-deep", "hatch", [(-1.82, -0.5), (-1.56, -0.54), (-1.55, -0.2), (-1.7, -0.25), (-1.84, -0.2)], SKY, 0.5, 3.45)
s.wash(P_, "mirror-l", "chassis", [(0.78, 0.84), (0.82, 0.93), (0.9, 0.95), (0.93, 0.88), (0.88, 0.83)], DEEP, 0.5, 4.1, role="detail")
s.wash(P_, "mirror-r", "chassis", [(0.78, -0.84), (0.88, -0.83), (0.93, -0.88), (0.9, -0.95), (0.82, -0.93)], DEEP, 0.5, 4.1, role="detail")
s.pencil(P_, "door-line-l", "chassis", [(-0.3, 0.84), (-0.31, 0.79)], 4)
s.pencil(P_, "door-line-r", "chassis", [(-0.3, -0.84), (-0.31, -0.79)], 4)

s.notes = text(
    "Drawn by hand for the aquarell style on the rig of the city car; the realistic drawing was only read for wheelbase, wheel size, roof and belt heights and the pivots of bonnet and tailgate.",
    "Von Hand für den Aquarell-Stil auf dem Rig des Stadtautos gezeichnet; die realistische Zeichnung wurde nur für Radstand, Radgrösse, Dach- und Gürtelhöhe und die Drehpunkte von Haube und Heckklappe gelesen.",
)
s.decisions = {
    "essence": text(
        "One soft alizarin silhouette: the first wash stays pale on roof and shoulder, a full alizarin second wash sinks below the belt and a cool ultramarine glaze under the sill. The windows are bare paper with two ultramarine reflections each, the tyres neutral tint with a sepia core, the hubs bare paper.",
        "Eine weiche Alizarin-Silhouette: die erste Lavierung bleibt auf Dach und Schulter hell, eine volle Alizarin-Lavierung sinkt unter die Gürtellinie und eine kühle Ultramarin-Lasur unter den Schweller. Die Fenster sind blankes Papier mit je zwei Ultramarin-Spiegelungen, die Reifen Neutraltinte mit Sepia-Kern, die Naben blankes Papier.",
    ),
    "proportions": text(
        "Length 3.93 m, height 1.50 m, width 1.90 m over the mirrors, wheelbase 2.45 m and 0.60 m wheels are kept; the outline is softened and wobbles by 10 to 20 mm.",
        "Länge 3,93 m, Höhe 1,50 m, Breite 1,90 m über die Spiegel, Radstand 2,45 m und 0,60-m-Räder bleiben; der Umriss ist weich und schwankt um 10 bis 20 mm.",
    ),
    "simplified": text(
        "Hull, sills and bumpers are one shape with the arches bitten out; the tailgate is one band on its hinge in the side view and a frame round its glass in front and plan, the bonnet one strip on its hinge; glass is reserved paper, not drawn panes; a wheel is a tyre, a hub and two graphite spokes that turn with it; doors are two graphite lines and a belt line.",
        "Rumpf, Schweller und Stossfänger sind eine Form mit ausgebissenen Radhäusern; die Heckklappe ist in der Seitenansicht ein Band an ihrem Scharnier und in Vorderansicht und Grundriss ein Rahmen um ihr Glas, die Haube ein Streifen an ihrem Scharnier; Glas ist ausgespartes Papier, keine gezeichnete Scheibe; ein Rad ist Reifen, Nabe und zwei Graphit-Speichen, die mitdrehen; Türen sind zwei Graphitlinien und eine Gürtellinie.",
    ),
    "omitted": text(
        "Wipers, fuel flap, tread, brake discs, exhaust, the wheels in plan (hidden under the body), number-plate text, panel gaps of bumpers.",
        "Wischer, Tankklappe, Profil, Bremsscheiben, Auspuff, die Räder im Grundriss (unter der Karosserie verborgen), Kennzeichentext, Stossfängerfugen.",
    ),
}
s.write()
