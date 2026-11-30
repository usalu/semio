"""🧍 Standing adult in aquarell: soft bodies on the bones (so every pose keeps its shape) in a yellow-ochre hoodie and ultramarine jeans, each with a darker second wash on the shadow side; skin in pale burnt sienna, hair in sepia, sneakers left as paper."""
s = Sheet("👤️humans/standing-adult")
E_, F_, P_ = "elevation", "front", "plan"
EF = (E_, F_)
KNIT, KNIT_DEEP, DENIM, DENIM_DEEP, SKIN, HAIR, SHOE = "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "burnt-sienna-pale", "sepia", "paper"

# soft bodies: sections (u along the bone, v, w, half depth, half width) in the frame of the bone, the same body in all three views
for side, m, z_leg, z_arm in (("l", 1, 1, 0.5), ("r", -1, 2, 6)):
    s.loft(f"sneaker-{side}", f"toe-{side}", [(-0.195, 0.036, 0, 0.03, 0.04), (-0.13, 0.046, 0, 0.044, 0.046), (-0.04, 0.04, 0, 0.038, 0.05), (0.02, 0.03, 0, 0.028, 0.05), (0.05, 0.024, 0, 0.022, 0.044)], SHOE, 0.95, z_leg - 0.1)
    s.loft(f"sneaker-shade-{side}", f"toe-{side}", [(-0.15, 0.022, 0.004, 0.016, 0.034), (-0.03, 0.02, 0.004, 0.015, 0.04), (0.05, 0.016, 0.004, 0.011, 0.034)], "neutral-tint-pale", 0.75, z_leg - 0.05, line=False)
    s.loft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.055, 0.05), (0.12, -0.012, 0, 0.058, 0.052), (0.3, -0.006, 0, 0.044, 0.04), (0.39, 0, 0, 0.04, 0.038)], DENIM, 0.78, z_leg, cap=(0.02, 0.006))
    s.loft(f"thigh-{side}", f"thigh-{side}", [(0.0, -0.005, 0.005 * m, 0.088, 0.08), (0.15, 0.0, 0.004 * m, 0.08, 0.072), (0.3, 0.0, 0.0, 0.064, 0.058), (0.413, -0.004, 0, 0.055, 0.05)], DENIM, 0.78, z_leg + 0.1, cap=(0.02, 0.02))
    s.loft(f"thigh-shade-{side}", f"thigh-{side}", [(0.02, 0.03, 0.02, 0.02, 0.02), (0.1, 0.032, 0.022, 0.044, 0.04), (0.25, 0.028, 0.02, 0.038, 0.034), (0.4, 0.02, 0.015, 0.018, 0.016)], DENIM_DEEP, 0.5, z_leg + 0.2, line=False, views=EF)
    s.loft(f"shank-shade-{side}", f"shank-{side}", [(0.03, 0.018, 0.014, 0.014, 0.013), (0.12, 0.016, 0.014, 0.032, 0.028), (0.26, 0.014, 0.012, 0.024, 0.022), (0.37, 0.012, 0.01, 0.012, 0.011)], DENIM_DEEP, 0.5, z_leg + 0.2, line=False, views=EF)
    s.loft(f"hand-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.03, 0.022), (0.05, 0.008, 0, 0.042, 0.02), (0.11, 0.012, 0, 0.035, 0.018), (0.15, 0.014, 0, 0.022, 0.014)], SKIN, 0.82, z_arm, cap=(0.005, 0.01))
    s.loft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.12, 0.002, 0, 0.044, 0.042), (0.21, 0.003, 0, 0.04, 0.038)], KNIT, 0.85, z_arm + 0.1, cap=(0.015, 0.008))
    s.loft(f"sleeve-{side}", f"arm-{side}", [(0.0, 0.0, 0, 0.055, 0.055), (0.12, 0.0, 0, 0.052, 0.05), (0.3135, 0.0, 0, 0.045, 0.045)], KNIT, 0.85, z_arm + 0.2, cap=(0.03, 0.015))
    s.loft(f"sleeve-shade-{side}", f"arm-{side}", [(0.03, 0.02, 0.015, 0.014, 0.014), (0.12, 0.02, 0.016, 0.03, 0.028), (0.3, 0.018, 0.012, 0.016, 0.016)], KNIT_DEEP, 0.65, z_arm + 0.3, line=False, views=EF)
    s.loft(f"forearm-shade-{side}", f"forearm-{side}", [(0.01, 0.018, 0.012, 0.012, 0.012), (0.09, 0.018, 0.012, 0.025, 0.023), (0.2, 0.016, 0.01, 0.012, 0.012)], KNIT_DEEP, 0.65, z_arm + 0.3, line=False, views=EF)
s.loft("seat", "pelvis", [(-0.09, 0.01, 0, 0.095, 0.15), (0.0, 0.012, 0, 0.108, 0.168), (0.08, 0.012, 0, 0.1, 0.16)], DENIM, 0.78, 3, cap=(0.03, 0.02))
s.loft("seat-shade", "pelvis", [(-0.09, -0.03, 0.05, 0.02, 0.04), (-0.02, -0.034, 0.055, 0.052, 0.09), (0.07, -0.03, 0.055, 0.03, 0.06)], DENIM_DEEP, 0.5, 3.1, line=False, views=EF)
s.loft("hoodie", "torso", [(-0.2, 0.0, 0, 0.105, 0.16), (-0.1, -0.004, 0, 0.108, 0.158), (0.0, -0.004, 0, 0.112, 0.16), (0.1, 0.0, 0, 0.118, 0.172), (0.2, 0.004, 0, 0.118, 0.188), (0.26, 0.008, 0, 0.105, 0.185), (0.3, 0.012, 0, 0.078, 0.15)], KNIT, 0.85, 4, cap=(0.02, 0.03))
s.loft("hoodie-shade", "torso", [(-0.18, -0.04, 0.05, 0.03, 0.05), (-0.08, -0.045, 0.055, 0.06, 0.095), (0.08, -0.045, 0.055, 0.064, 0.1), (0.2, -0.04, 0.06, 0.05, 0.09), (0.26, -0.03, 0.05, 0.025, 0.05)], KNIT_DEEP, 0.65, 4.1, line=False, views=EF)
s.loft("hoodie-shade", "torso", [(-0.18, -0.04, -0.05, 0.03, 0.05), (-0.08, -0.045, -0.055, 0.06, 0.095), (0.08, -0.045, -0.055, 0.064, 0.1), (0.2, -0.04, -0.06, 0.05, 0.09), (0.26, -0.03, -0.05, 0.025, 0.05)], KNIT_DEEP, 0.65, 4.1, line=False, views=(P_,))
s.loft("hood", "torso", [(0.25, 0.075, 0, 0.045, 0.11), (0.31, 0.065, 0, 0.04, 0.09)], KNIT_DEEP, 0.65, 4.2, cap=(0.03, 0.02))
s.loft("neck", "neck", [(0, 0, 0, 0.05, 0.05), (0.065, 0, 0, 0.045, 0.045)], SKIN, 0.82, 4.4, cap=(0.01, 0.008))
s.loft("head", "head", [(-0.05, -0.012, 0, 0.052, 0.046), (-0.025, -0.008, 0, 0.078, 0.063), (0.0, -0.005, 0, 0.09, 0.071), (0.04, -0.002, 0, 0.097, 0.077), (0.08, 0.002, 0, 0.097, 0.078), (0.115, 0.005, 0, 0.088, 0.073), (0.14, 0.008, 0, 0.062, 0.054)], SKIN, 0.82, 5, cap=(0.02, 0.012))
s.loft("hair", "head", [(0.02, 0.045, 0, 0.05, 0.074), (0.06, 0.036, 0, 0.064, 0.08), (0.1, 0.028, 0, 0.07, 0.078), (0.135, 0.02, 0, 0.055, 0.056)], HAIR, 0.3, 5.5, views=(E_, P_), cap=(0.02, 0.026))
s.loft("hair", "head", [(0.105, 0.012, 0, 0.08, 0.079), (0.135, 0.01, 0, 0.06, 0.056)], HAIR, 0.3, 5.5, views=(F_,), cap=(0.012, 0.026))

# side elevation (ahead, up)
s.ground(E_, "ground-wash", "toe-r", [(-0.16, 0.004), (0.0, 0.01), (0.2, 0.006), (0.34, -0.004), (0.2, -0.018), (0.0, -0.02), (-0.15, -0.01)])
s.wash(E_, "nose", "head", [(0.1, 1.61), (0.118, 1.602), (0.134, 1.588), (0.122, 1.578), (0.104, 1.574)], SKIN, 0.82, 5.1)
s.glaze(E_, "eye", "head", ring(0.088, 1.622, [0.007, 0.0064, 0.007, 0.0066, 0.007, 0.0065]), HAIR, 0.3, 5.2)
s.pencil(E_, "mouth", "head", [(0.085, 1.546), (0.096, 1.544), (0.106, 1.547)], 5.2)
s.pencil(E_, "pocket", "torso", [(0.04, 1.12), (0.07, 1.07), (0.082, 1.02)], 4.3)
s.pencil(E_, "side-seam", "thigh-r", [(-0.005, 0.86), (-0.012, 0.7), (-0.008, 0.52)], 2.3)
s.pencil(E_, "knee-fold", "shank-r", [(-0.03, 0.47), (0.0, 0.462), (0.03, 0.468)], 2.3)

# front elevation (left, up)
s.ground(F_, "ground-wash", "toe-l", [(-0.2, 0.004), (0.0, 0.01), (0.2, 0.006), (0.3, -0.004), (0.15, -0.018), (-0.1, -0.02), (-0.2, -0.01)])
s.glaze(F_, "fringe", "head", [(-0.076, 1.6), (-0.074, 1.66), (-0.04, 1.672), (0.0, 1.66), (0.04, 1.674), (0.074, 1.66), (0.076, 1.6), (0.064, 1.63), (0.03, 1.652), (0.0, 1.644), (-0.03, 1.654), (-0.064, 1.63)], HAIR, 0.3, 5.6)
s.glaze(F_, "eye-r", "head", ring(-0.03, 1.622, [0.007, 0.0064, 0.007, 0.0066, 0.007, 0.0065]), HAIR, 0.3, 5.2)
s.glaze(F_, "eye-l", "head", ring(0.03, 1.622, [0.007, 0.0066, 0.007, 0.0064, 0.007, 0.0065]), HAIR, 0.3, 5.2)
s.pencil(F_, "nose", "head", [(0.002, 1.606), (-0.008, 1.58), (0.006, 1.576)], 5.2)
s.pencil(F_, "mouth", "head", [(-0.02, 1.546), (0.0, 1.541), (0.02, 1.546)], 5.2)
s.pencil(F_, "pocket", "torso", [(-0.1, 1.02), (-0.082, 1.12), (0.0, 1.126), (0.08, 1.12), (0.1, 1.02)], 4.3)
s.pencil(F_, "drawstring-r", "torso", [(-0.022, 1.41), (-0.028, 1.35), (-0.024, 1.3)], 4.3)
s.pencil(F_, "drawstring-l", "torso", [(0.02, 1.41), (0.03, 1.36), (0.027, 1.31)], 4.3)
s.pencil(F_, "knee-fold-r", "shank-r", [(-0.12, 0.47), (-0.085, 0.462), (-0.05, 0.47)], 2.3)
s.pencil(F_, "knee-fold-l", "shank-l", [(0.05, 0.47), (0.085, 0.462), (0.12, 0.47)], 2.3)

# plan (ahead, left)
s.ground(P_, "ground-wash", "toe-r", [(-0.1, -0.2), (0.1, -0.25), (0.26, -0.2), (0.3, -0.05), (0.24, 0.02), (0.2, -0.1), (0.05, -0.17)])
s.wash(P_, "nose", "head", [(0.1, 0.012), (0.14, 0.0), (0.1, -0.012)], SKIN, 0.82, 5.6, curve=False)
s.pencil(P_, "parting", "head", [(-0.06, 0.004), (0.0, 0.008), (0.06, 0.004)], 5.7)

s.notes = text(
    "Drawn by hand for the aquarell style on the rig of the standing adult; the realistic drawing was only read for the body height, the widths of shoulders and hips and the joint positions.",
    "Von Hand für den Aquarell-Stil auf dem Rig der stehenden Person gezeichnet; die realistische Zeichnung wurde nur für Körperhöhe, Schulter- und Hüftbreite und die Gelenklagen gelesen.",
)
s.decisions = {
    "essence": text(
        "A loosely washed figure: a yellow-ochre hoodie and ultramarine jeans, each a pale first wash inside the pencil with a darker second wash on the shadow side (ahead and to the figure's left), pale burnt-sienna skin, a sepia cap of hair and sneakers left as bare paper. The face is two sepia dots, a nose and a short mouth line.",
        "Eine locker lavierte Figur: ockerfarbener Kapuzenpullover und ultramarine Jeans, je eine helle erste Lavierung innerhalb des Bleistifts mit einer dunkleren zweiten auf der Schattenseite (vorn und links der Figur), Haut in heller gebrannter Siena, eine Sepia-Haarkappe und Turnschuhe als blankes Papier. Das Gesicht besteht aus zwei Sepia-Punkten, einer Nase und einer kurzen Mundlinie.",
    ),
    "proportions": text(
        "Height 1.72 m, shoulders 0.40 m, 0.50 m across the hanging arms and 0.31 m deep; realistic head ratio of about 1:7.5. Joints sit on the bones, so pointing, crossing the arms and warming the hands keep the anatomy.",
        "Höhe 1,72 m, Schultern 0,40 m, 0,50 m über die hängenden Arme und 0,31 m tief; realistisches Kopfverhältnis von etwa 1:7,5. Die Gelenke liegen auf den Knochen, so dass Zeigen, Armeverschränken und Händewärmen die Anatomie behalten.",
    ),
    "simplified": text(
        "Every limb segment is one soft body, the same in the three views; the hand is a mitten without fingers; the hood is one darker body on the upper back; the sneaker is one body with a grey sole shadow; pocket, drawstrings, side seam and knee folds are single graphite strokes.",
        "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Hand ist ein Fäustling ohne Finger; die Kapuze ist ein dunklerer Körper am oberen Rücken; der Turnschuh ist ein Körper mit grauem Sohlenschatten; Tasche, Kordeln, Seitennaht und Kniefalten sind einzelne Graphitstriche.",
    ),
    "omitted": text(
        "Fingers and thumbs, ears, brows, hair strands, collar and hem ribs, cuffs, laces, sole and toe cap lines, socks.",
        "Finger und Daumen, Ohren, Brauen, Haarsträhnen, Kragen- und Saumbündchen, Ärmelbündchen, Schnürsenkel, Sohlen- und Kappenlinien, Socken.",
    ),
}
s.write()
