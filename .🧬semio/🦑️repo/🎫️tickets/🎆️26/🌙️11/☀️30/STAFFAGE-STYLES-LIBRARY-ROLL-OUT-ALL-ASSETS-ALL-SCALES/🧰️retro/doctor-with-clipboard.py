"""🩺 Retro doctor with clipboard: every number set by hand, one function per scale (world rest metres: x ahead, y up, z left).

Run: python3 doctor-with-clipboard.py [50 100 200 500]
"""
import sys
import retro_c_kit as kit
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-final-study"

from retro_c_kit import Fig, arc, bez, decisions, taper, turn

SLUG, FOLDER = "doctor-with-clipboard", "👤️humans/doctor-with-clipboard"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century hospital poster figure: a cream coat cut as an inverted wedge over an A-line skirt, tapered teal legs on pointed shoes, pebble head with a side-parted quiff, a mustard tie, a brown-black stethoscope and a burnt-orange clipboard.", "de": "Als Krankenhausplakatfigur der Jahrhundertmitte gezeichnet: ein cremefarbener Kittel als umgekehrter Keil über einem A-Linien-Schoss, konische petrolfarbene Beine auf spitzen Schuhen, Kieselkopf mit seitlich gescheitelter Tolle, senfgelbe Krawatte, braunschwarzes Stethoskop und gebranntoranges Klemmbrett."}


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.089
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.078, 0.058, head=False), "teal", "cotton-chino", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.362, 0.058, 0.037), "teal", "cotton-chino", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.35, 0), (0.35, 0.028), (0.425, 0.028), (0.425, 0)], "mustard", "cotton-sock", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.062, 0.045, 0.045, 0.026, 3), (-0.045, 0.052, 0.052, 0.038, 4), (0.0, 0.052, 0.052, 0.046, 4), (0.05, 0.046, 0.046, 0.046, 4), (0.11, 0.032, 0.032, 0.045, 4), (0.172, 0.02, 0.02, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.168, 0.02, 0.02, 0.043, 4), (0.21, 0.011, 0.011, 0.022, 3), (0.235, 0.004, 0.004, 0.005, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.058, 0.044), "cream", "lab-coat", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.044, 0.034), "cream", "lab-coat", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.02), (0.0, 0.025), (0.06, 0.036), (0.125, 0.03), (0.168, 0.0)], "mustard-flat", "skin", (0.49 if s > 0 else 6.4, 7.3, 6.3), role="detail", flat=0.5)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.031, 1.7, 0.009, 0.012, n=10), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.105, 1.7, s * 0.031), (0.006, 0.012, 0.009), "brown-black", "hair")
        f.flat(F, f"lapel-{side}", "torso", [(s * 0.086, 1.532), (s * 0.004, 1.292), (s * 0.052, 1.44), (s * 0.108, 1.468)], "cream", 4.3)
        f.flat(F, f"pocket-{side}", "pelvis", [(s * 0.05, 0.93), (s * 0.135, 0.925)], "brown-black", 3.2, closed=False, pen=0.13)
    f.stack("coat-skirt", "pelvis", [(0.556, -0.005, 0.138, 0.192, 4), (0.8, -0.005, 0.126, 0.184, 4), (1.0, -0.005, 0.108, 0.174, 4), (1.09, -0.005, 0.092, 0.138, 4)], "cream", "lab-coat", 3, role="detail")
    f.stack("coat", "torso", [(1.06, -0.005, 0.088, 0.124, 3.5), (1.25, -0.012, 0.112, 0.165, 3.5), (1.42, -0.016, 0.135, 0.205, 3.5), (1.47, -0.018, 0.128, 0.208, 3.5), (1.515, -0.02, 0.1, 0.19, 3.5), (1.545, -0.02, 0.05, 0.08, 3)], "cream", "lab-coat", 4, role="detail")
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.045), (0.13, 0.042), (0.13, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("collar", "neck", [(-0.005, 0.045), (-0.005, 0.088), (0.03, 0.072), (0.052, 0.05), (0.052, 0.045)], "cream", "lab-coat", (4.4, 4.05, 4.6), role="detail")
    f.flat(F, "shirt", "torso", [(-0.078, 1.535), (0.0, 1.3), (0.078, 1.535)], "teal", 4.1, role="body")
    f.plate("shirt", "torso", "yz", [(1.535, -0.078), (1.3, 0.0), (1.535, 0.078)], 0.07, 0.122, "teal", "cotton-shirt")
    tie = [(1.5, 0.0), (1.455, 0.028), (1.34, 0.012), (1.31, 0.0), (1.34, -0.012), (1.455, -0.028)]
    f.flat(F, "tie", "torso", [(z, y) for y, z in tie], "mustard", 4.2, role="body")
    f.plate("tie", "torso", "yz", tie, 0.09, 0.128, "mustard", "cotton-shirt")
    f.flat(P, "tie", "torso", [(0.1, -0.028), (0.128, 0.0), (0.1, 0.028)], "mustard", 4.1, role="body")
    f.path("stethoscope", "torso", [(-0.03, 1.538, 0.072, 0.011), (0.062, 1.5, 0.078, 0.011), (0.118, 1.42, 0.062, 0.011), (0.128, 1.345, 0.03, 0.011), (0.13, 1.318, 0.0, 0.011), (0.128, 1.345, -0.03, 0.011), (0.118, 1.42, -0.062, 0.011), (0.062, 1.5, -0.078, 0.011), (-0.03, 1.538, -0.072, 0.011)], "brown-black", "pvc-tubing", (4.6, 4.5, 4.7), slender=True)
    f.orb("chest-piece", "torso", (0.136, 1.285, 0.0), (0.014, 0.03, 0.03), "mustard-flat", "stainless-steel", (4.7, 4.6, 4.8), steps=5)
    for i, y in enumerate((1.2, 1.02, 0.84)):
        bone = "torso" if y > 1.1 else "pelvis"
        f.flat(F, f"button-{i + 1}", bone, arc(0.03, y, 0.013, 0.013, n=10), "brown-black", 4.35)
        f.ball(f"button-{i + 1}", bone, (0.1 + 0.012 * i, y, 0.03), (0.006, 0.013, 0.013), "brown-black", "lab-coat")
    f.orb("head", "head", (0.02, 1.68, 0.0), (0.097, 0.112, 0.078), "cream", "skin", (5, 6, 7), role="detail", steps=9)
    f.slab("nose", "head", [(0.112, 1.705), (0.142, 1.66), (0.108, 1.652)], -0.013, 0.013, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.flat(F, "nose", "head", [(0.0, 1.698), (0.013, 1.655), (-0.009, 1.655)], "cream", 6.15)
    f.orb("hair", "head", (-0.012, 1.715, 0.0), (0.092, 0.088, 0.084), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail")
    f.orb("quiff", "head", (0.05, 1.772, 0.012), (0.056, 0.028, 0.06), "brown-black", "hair", (5.12, 6.05, 7.12), role="detail", rotation=turn("z", 15), steps=5)
    f.flat(F, "fringe", "head", bez((0.079, 1.7), (0.092, 1.775), (0.05, 1.8), (0.0, 1.798), 8) + bez((0.0, 1.798), (-0.05, 1.8), (-0.09, 1.77), (-0.079, 1.69), 8) + bez((-0.079, 1.69), (-0.062, 1.73), (-0.03, 1.752), (0.01, 1.752), 6) + bez((0.01, 1.752), (0.04, 1.75), (0.066, 1.735), (0.079, 1.7), 6), "brown-black", 6.1)
    f.flat(E, "eye", "head", arc(0.094, 1.7, 0.009, 0.012, n=10), "brown-black", 5.2)
    f.flat(E, "mouth", "head", [(0.088, 1.622), (0.113, 1.628)], "brown-black", 5.2, closed=False, pen=0.13)
    f.flat(F, "mouth", "head", bez((-0.024, 1.626), (-0.01, 1.614), (0.01, 1.614), (0.024, 1.626), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
    f.rod("mouth", "head", (0.106, 1.622, -0.02), (0.106, 1.622, 0.02), 0.005, 0.005, "brown-black", "skin")
    f.flat(P, "parting", "head", bez((-0.07, -0.03), (-0.02, -0.042), (0.04, -0.036), (0.085, -0.02), 6, last=True), "cream", 7.2, closed=False, pen=0.13)
    f.board("clipboard", "clipboard", [(-0.085, 0.06), (-0.095, 0.07), (-0.095, 0.29), (-0.085, 0.3), (0.225, 0.3), (0.235, 0.29), (0.235, 0.07), (0.225, 0.06)], -0.006, 0.006, "burnt-orange", "hardboard", (5.5, 7, 6))
    f.board("paper", "clipboard", [(-0.05, 0.075), (-0.05, 0.285), (0.22, 0.285), (0.22, 0.075)], 0.006, 0.011, "cream", "paper", (5.6, 7.1, 6.1), role="detail")
    f.board("clip", "clipboard", [(-0.09, 0.13), (-0.09, 0.23), (-0.045, 0.215), (-0.045, 0.145)], 0.006, 0.022, "brown-black", "stainless-steel", (5.7, 7.2, 6.2))
    f.path("pen", "hand-l", [(0.012, 0.842, 0.236, 0.006), (0.05, 0.71, 0.214, 0.006)], "mustard-flat", "pen-plastic", (0.48, 7.5, 6.5), slender=True)
    f.write(
        decisions(
            ("Mid-century hospital figure: a cream coat as an inverted wedge over an A-line skirt, limbs turned like table legs, a pebble head with a quiff, a clipboard held like a tray.", "Krankenhausfigur der Jahrhundertmitte: cremefarbener Kittel als umgekehrter Keil über einem A-Linien-Schoss, Glieder wie gedrechselte Tischbeine, Kieselkopf mit Tolle, das Klemmbrett wie ein Tablett gehalten."),
            ("Stature 1.80 m, joints, limb lengths and the A4 board (0.25 by 0.33 m) as measured; shoulders 0.42 m, waist 0.25 m, hem 0.38 m at the knee; limbs taper by a third from joint to joint.", "Körperhöhe 1,80 m, Gelenke, Gliederlängen und das A4-Brett (0,25 auf 0,33 m) wie gemessen; Schultern 0,42 m, Taille 0,25 m, Saum 0,38 m am Knie; die Glieder verjüngen sich von Gelenk zu Gelenk um ein Drittel."),
            ("Coat, limbs, head, hair, shoes, board and stethoscope are one body each that reads the same in all three views and every pose; the hand is one mitten; the face is an eye, a nose wedge and a mouth stroke; lapels, shirt and tie are cut-outs of the front view.", "Kittel, Glieder, Kopf, Haar, Schuhe, Brett und Stethoskop sind je ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird; die Hand ist ein Fäustling; das Gesicht besteht aus Auge, Nasenkeil und Mundstrich; Revers, Hemd und Krawatte sind Ausschnitte der Vorderansicht."),
            ("Fingers, ears, coat vent and side seam, pocket flaps, shirt cuffs, earpieces of the stethoscope and the writing on the paper.", "Finger, Ohren, Rückenschlitz und Seitennaht, Taschenklappen, Hemdmanschetten, Ohrbügel des Stethoskops und die Schrift auf dem Papier."),
        ),
        decisions(
            ("The poster figure in the round: a boxy cream coat wedge on an A-line skirt, every limb a turned taper, pointed shoes, a pebble head under a brown-black cap with a quiff, the board a burnt-orange plate with a cream sheet and a dark clip.", "Die Plakatfigur als Körper: kantiger cremefarbener Kittelkeil auf einem A-Linien-Schoss, jedes Glied ein gedrechselter Kegel, spitze Schuhe, Kieselkopf unter braunschwarzer Kappe mit Tolle, das Brett eine gebranntorange Platte mit cremefarbenem Blatt und dunkler Klemme."),
            ("Stature 1.80 m, joints and limb lengths of the rig; shoulders 0.42 m, waist 0.25 m, hem 0.38 m; the turned bodies and lofts are those of the drawing, number for number.", "Körperhöhe 1,80 m, Gelenke und Gliederlängen des Rigs; Schultern 0,42 m, Taille 0,25 m, Saum 0,38 m; die gedrechselten Körper und Lofts sind Zahl für Zahl die der Zeichnung."),
            ("Coat and skirt are boxy lofts; shirt and tie are plates lying in the coat opening; the stethoscope is one bent round bar with a bead; buttons, eyes and mouth are beads and a rod; the collar is a turned cone ring.", "Kittel und Schoss sind kantige Lofts; Hemd und Krawatte sind Platten in der Kittelöffnung; das Stethoskop ist ein gebogener Rundstab mit Perle; Knöpfe, Augen und Mund sind Perlen und ein Stab; der Kragen ist ein gedrechselter Kegelring."),
            ("Fingers, ears, lapels, pocket strokes, the fringe and the parting stroke of the drawing.", "Finger, Ohren, Revers, Taschenstriche, die Stirnsträhne und der Scheitelstrich der Zeichnung."),
        ),
        NOTES,
    )


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.089
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.078, 0.058, n=3, head=False), "teal-flat", "cotton-chino", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.36, 0.058, 0.038, n=3), "teal-flat", "cotton-chino", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.345, 0), (0.345, 0.03), (0.425, 0.03), (0.425, 0)], "mustard-flat", "cotton-sock", 1.05 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.062, 0.048, 0.048, 0.034, 3), (0.0, 0.052, 0.052, 0.046, 4), (0.08, 0.04, 0.04, 0.046, 4), (0.172, 0.022, 0.022, 0.043, 4)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.168, 0.022, 0.022, 0.043, 4), (0.235, 0.008, 0.008, 0.012, 2)], "brown-black", "leather-shoe", (1.21 + d, 2.6, 1.01), zc=zc)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.058, 0.045, n=3), "cream", "lab-coat", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.045, 0.036, n=3), "cream", "lab-coat", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-0.025, 0), (-0.025, 0.024), (0.06, 0.038), (0.125, 0.032), (0.168, 0.0)], "mustard-flat", "skin", (0.49 if s > 0 else 6.4, 7.3, 6.3), role="detail", flat=0.55)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.032, 1.7, 0.011, 0.013, n=8), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.103, 1.7, s * 0.032), (0.008, 0.016, 0.014), "brown-black", "hair")
    f.stack("coat-skirt", "pelvis", [(0.556, -0.005, 0.138, 0.192, 4), (0.8, -0.005, 0.126, 0.184, 4), (1.09, -0.005, 0.092, 0.14, 4)], "cream", "lab-coat", 3, role="detail")
    f.stack("coat", "torso", [(1.06, -0.005, 0.088, 0.124, 3.5), (1.42, -0.016, 0.135, 0.205, 3.5), (1.5, -0.02, 0.11, 0.2, 3.5), (1.545, -0.02, 0.05, 0.08, 3)], "cream", "lab-coat", 4, role="detail")
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.046), (0.13, 0.043), (0.13, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("collar", "neck", [(-0.005, 0.046), (-0.005, 0.09), (0.052, 0.05), (0.052, 0.046)], "cream", "lab-coat", (4.4, 4.05, 4.6), role="detail")
    f.flat(F, "shirt", "torso", [(-0.08, 1.535), (0.0, 1.3), (0.08, 1.535)], "teal-flat", 4.1, role="body")
    f.plate("shirt", "torso", "yz", [(1.535, -0.08), (1.3, 0.0), (1.535, 0.08)], 0.07, 0.122, "teal-flat", "cotton-shirt")
    tie = [(1.5, 0.0), (1.455, 0.032), (1.32, 0.0), (1.455, -0.032)]
    f.flat(F, "tie", "torso", [(z, y) for y, z in tie], "mustard-flat", 4.2, role="body")
    f.plate("tie", "torso", "yz", tie, 0.09, 0.128, "mustard-flat", "cotton-shirt")
    f.path("stethoscope", "torso", [(-0.03, 1.538, 0.074, 0.015), (0.064, 1.5, 0.08, 0.015), (0.122, 1.42, 0.06, 0.015), (0.132, 1.33, 0.0, 0.015), (0.122, 1.42, -0.06, 0.015), (0.064, 1.5, -0.08, 0.015), (-0.03, 1.538, -0.074, 0.015)], "brown-black", "pvc-tubing", (4.6, 4.5, 4.7), slender=True)
    f.orb("head", "head", (0.02, 1.68, 0.0), (0.097, 0.112, 0.078), "cream", "skin", (5, 6, 7), role="detail", steps=7)
    f.slab("nose", "head", [(0.11, 1.708), (0.144, 1.66), (0.106, 1.65)], -0.015, 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.orb("hair", "head", (-0.004, 1.722, 0.0), (0.1, 0.082, 0.084), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=7)
    f.flat(F, "fringe", "head", bez((0.079, 1.7), (0.092, 1.775), (0.05, 1.802), (0.0, 1.802), 5) + bez((0.0, 1.802), (-0.05, 1.802), (-0.09, 1.77), (-0.079, 1.69), 5) + bez((-0.079, 1.69), (-0.05, 1.75), (0.03, 1.765), (0.079, 1.7), 6), "brown-black", 6.1)
    f.flat(E, "eye", "head", arc(0.094, 1.7, 0.011, 0.013, n=8), "brown-black", 5.2)
    f.board("clipboard", "clipboard", [(-0.095, 0.06), (-0.095, 0.3), (0.235, 0.3), (0.235, 0.06)], -0.01, 0.01, "burnt-orange", "hardboard", (5.5, 7, 6))
    f.board("paper", "clipboard", [(-0.05, 0.078), (-0.05, 0.282), (0.218, 0.282), (0.218, 0.078)], 0.01, 0.016, "cream", "paper", (5.6, 7.1, 6.1), role="detail")
    f.write(
        decisions(
            ("The poster figure at half size: cream coat wedge over the A-line skirt, turned limbs, pebble head with a hair cap, the burnt-orange board with its sheet.", "Die Plakatfigur in halber Grösse: cremefarbener Kittelkeil über dem A-Linien-Schoss, gedrechselte Glieder, Kieselkopf mit Haarkappe, das gebranntorange Brett mit seinem Blatt."),
            ("Stature 1.80 m, joints and limb lengths as measured; shoulders 0.42 m, waist 0.25 m, hem 0.38 m; the stethoscope tube is drawn 30 mm thick and the eyes 30 mm so they print.", "Körperhöhe 1,80 m, Gelenke und Gliederlängen wie gemessen; Schultern 0,42 m, Taille 0,25 m, Saum 0,38 m; der Stethoskopschlauch ist 30 mm dick und die Augen 30 mm gross gezeichnet, damit sie drucken."),
            ("Against 1:50 the quiff is merged into the hair cap, the clip into the board, the chest piece into the tube; legs, sock, shirt and tie are printed solid without halftone.", "Gegenüber 1:50 ist die Tolle in die Haarkappe, die Klemme in das Brett und das Bruststück in den Schlauch eingerechnet; Beine, Socke, Hemd und Krawatte sind im Vollton ohne Raster gedruckt."),
            ("Mouth, lapels, buttons, pocket strokes, the pen and the parting stroke.", "Mund, Revers, Knöpfe, Taschenstriche, der Stift und der Scheitelstrich."),
        ),
        decisions(
            ("The half-size figure in the round: coat wedge and skirt as boxy lofts, turned limbs, pointed shoes, pebble head under one hair cap, board plate with sheet.", "Die Figur halber Grösse als Körper: Kittelkeil und Schoss als kantige Lofts, gedrechselte Glieder, spitze Schuhe, Kieselkopf unter einer Haarkappe, Brettplatte mit Blatt."),
            ("The bodies of the 1:100 drawing, number for number; the tube is a 30 mm round bar.", "Die Körper der Zeichnung 1:100, Zahl für Zahl; der Schlauch ist ein Rundstab von 30 mm."),
            ("Fewer sections per loft and three points per ball end; shirt and tie are plates in the coat opening; eyes are beads.", "Weniger Schnitte je Loft und drei Punkte je Kugelende; Hemd und Krawatte sind Platten in der Kittelöffnung; die Augen sind Perlen."),
            ("Mouth, buttons, chest piece, clip, pen, quiff and the fringe of the drawing.", "Mund, Knöpfe, Bruststück, Klemme, Stift, Tolle und die Stirnsträhne der Zeichnung."),
        ),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.078, 0.06, n=2, head=False), "teal-flat", "cotton-chino", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.425, 0.06, 0.04, n=2), "teal-flat", "cotton-chino", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.062, 0.05, 0.05, 0.04, 3), (0.05, 0.048, 0.048, 0.048, 4), (0.235, 0.018, 0.018, 0.03, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), zc=s * 0.089)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.058, 0.046, n=2), "cream", "lab-coat", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.046, 0.038, n=2), "cream", "lab-coat", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-.016,0),(-.016,.028),(.030,.039),(.113,.033),(.151,.015),(.156,0)], "mustard-flat", "skin", (0.53 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat=.74)
    f.stack("coat-skirt", "pelvis", [(0.556, -0.005, 0.138, 0.192, 4), (1.09, -0.005, 0.094, 0.142, 4)], "cream", "lab-coat", 3, role="detail")
    f.stack("coat", "torso", [(1.06, -0.005, 0.088, 0.124, 3.5), (1.44, -0.016, 0.135, 0.206, 3.5), (1.54, -0.02, 0.07, 0.13, 3.5)], "cream", "lab-coat", 4, role="detail")
    f.turned("neck", "neck", [(-0.01, 0), (-0.01, 0.05), (0.13, 0.046), (0.13, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.flat(F, "shirt", "torso", [(-0.085, 1.535), (0.0, 1.3), (0.085, 1.535)], "teal-flat", 4.1, role="body")
    f.plate("shirt", "torso", "yz", [(1.535, -0.085), (1.3, 0.0), (1.535, 0.085)], 0.07, 0.124, "teal-flat", "cotton-shirt")
    f.orb("head", "head", (0.02, 1.68, 0.0), (0.097, 0.112, 0.078), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.004, 1.722, 0.0), (0.1, 0.082, 0.084), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.flat(F, "fringe", "head", bez((0.08, 1.7), (0.09, 1.8), (-0.09, 1.8), (-0.08, 1.69), 5) + bez((-0.08, 1.69), (-0.04, 1.76), (0.04, 1.765), (0.08, 1.7), 4), "brown-black", 6.1)
    f.board("clipboard", "clipboard", [(-0.095, 0.06), (-0.095, 0.3), (0.235, 0.3), (0.235, 0.06)], -0.018, 0.018, "burnt-orange-flat", "hardboard", (5.5, 7, 6))
    f.write(
        decisions(
            ("Stencil figure 9 mm tall: coat wedge and skirt, tapered legs and arms, head with a hair cap, the board as the one burnt-orange accent.", "Schablonenfigur von 9 mm Höhe: Kittelkeil und Schoss, konische Beine und Arme, Kopf mit Haarkappe, das Brett als einziger gebranntoranger Akzent."),
            ("Stature, joints and limb lengths as measured; the board is drawn 36 mm thick so it prints edge-on.", "Körperhöhe, Gelenke und Gliederlängen wie gemessen; das Brett ist 36 mm dick gezeichnet, damit es auch von der Kante druckt."),
            ("Rounded ochre hands meet the cream cuffs. Socks and shoe tips merge with shanks and shoes, the collar and stethoscope with the coat, and paper with the board.", "Runde ockerfarbene Hände schließen an die cremefarbenen Ärmel an. Socken und Schuhspitzen gehen in Unterschenkel und Schuhe über, Kragen und Stethoskop in den Kittel und das Papier in das Brett."),
            ("Eyes, nose, tie, stethoscope tube and paper.", "Augen, Nase, Krawatte, Stethoskopschlauch und Papier."),
        ),
        decisions(
            ("The stencil figure in the round: two boxy coat lofts, one taper per limb bone, wedge shoes, head and hair ellipsoids, one board plate.", "Die Schablonenfigur als Körper: zwei kantige Kittel-Lofts, ein Kegel je Gliedknochen, Keilschuhe, Kopf- und Haarellipsoid, eine Brettplatte."),
            ("The bodies of the 1:200 drawing, number for number; board 36 mm thick.", "Die Körper der Zeichnung 1:200, Zahl für Zahl; Brett 36 mm dick."),
            ("Two or three sections per loft. Rounded palms on the hand bones extend past the cream cuffs.", "Zwei bis drei Schnitte je Loft. Runde Handflächen an den Handknochen ragen aus den cremefarbenen Ärmeln."),
            ("Face, tie, sock, collar, stethoscope, paper and the fringe of the drawing.", "Gesicht, Krawatte, Socke, Kragen, Stethoskop, Papier und die Stirnsträhne der Zeichnung."),
        ),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.435, 0.08, 0.062, n=2, head=False), "teal-flat", "cotton-chino", 1 + d)
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.425, 0.062, 0.044, n=2), "teal-flat", "cotton-chino", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(-0.062, 0.05, 0.05, 0.045, 3), (0.235, 0.03, 0.03, 0.04, 3)], "brown-black", "leather-shoe", (1.2 + d, 2.5, 1), zc=s * 0.089)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.33, 0.058, 0.048, n=2), "cream", "lab-coat", (0.5 if s > 0 else 6, 5, 5), role="detail")
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.26, 0.048, 0.042, n=2), "cream", "lab-coat", (0.51 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"hand-{side}", f"hand-{side}", [(-.016,0),(-.016,.028),(.030,.042),(.113,.033),(.151,.015),(.156,0)], "mustard-flat", "skin", (0.53 if s > 0 else 6.2, 5.2, 5.2), role="detail", flat=.74)
    f.stack("coat", "torso", [(0.556, -0.005, 0.138, 0.192, 4), (1.08, -0.005, 0.092, 0.13, 4), (1.44, -0.016, 0.135, 0.206, 3.5), (1.54, -0.02, 0.07, 0.13, 3.5)], "cream", "lab-coat", 4, role="detail")
    f.orb("head", "head", (0.02, 1.672, 0.0), (0.097, 0.12, 0.08), "cream", "skin", (5, 6, 7), role="detail", steps=5)
    f.orb("hair", "head", (-0.004, 1.722, 0.0), (0.1, 0.082, 0.086), "brown-black", "hair", (5.1, 5.9, 7.1), role="detail", steps=5)
    f.board("clipboard", "clipboard", [(-0.095, 0.06), (-0.095, 0.3), (0.235, 0.3), (0.235, 0.06)], -0.04, 0.04, "burnt-orange-flat", "hardboard", (5.5, 7, 6))
    f.write(
        decisions(
            ("Pictogram 3.6 mm tall: one cream coat wedge to the knee, teal legs, dark shoes and hair, the board reaching ahead of the chest.", "Piktogramm von 3,6 mm Höhe: ein cremefarbener Kittelkeil bis zum Knie, petrolfarbene Beine, dunkle Schuhe und Haare, das Brett vor der Brust."),
            ("Stature and joints as measured; limbs at least 80 mm thick and the board 80 mm thick so they print.", "Körperhöhe und Gelenke wie gemessen; Glieder mindestens 80 mm dick und das Brett 80 mm dick, damit sie drucken."),
            ("Against 1:200 skirt and wedge are one coat on the torso, the neck is merged into head and coat, the shirt into the coat; all inks solid.", "Gegenüber 1:200 sind Schoss und Keil ein Kittel am Oberkörper, der Hals ist in Kopf und Kittel, das Hemd in den Kittel eingerechnet; alle Farben im Vollton."),
            ("Shirt, neck and fringe.", "Hemd, Hals und Stirnsträhne."),
        ),
        decisions(
            ("The pictogram in the round: one coat loft, one taper per limb bone, wedge shoes, head and hair ellipsoids, a board plate.", "Das Piktogramm als Körper: ein Kittel-Loft, ein Kegel je Gliedknochen, Keilschuhe, Kopf- und Haarellipsoid, eine Brettplatte."),
            ("The bodies of the 1:500 drawing, number for number; limbs at least 80 mm, board 80 mm thick.", "Die Körper der Zeichnung 1:500, Zahl für Zahl; Glieder mindestens 80 mm, Brett 80 mm dick."),
            ("The coat is one loft of four sections from hem to shoulder.", "Der Kittel ist ein Loft aus vier Schnitten vom Saum bis zur Schulter."),
            ("Shirt, neck and every detail of the finer scales.", "Hemd, Hals und jedes Detail der feineren Massstäbe."),
        ),
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
