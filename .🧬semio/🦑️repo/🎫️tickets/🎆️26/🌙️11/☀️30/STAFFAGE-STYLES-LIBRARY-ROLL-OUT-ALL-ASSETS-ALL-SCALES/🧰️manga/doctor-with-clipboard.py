"""🩺️ Manga doctor with clipboard, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: side-parted spot-black hair, rectangular glasses over a calm eye, a long white lab coat with a black opening slit, black stethoscope and buttons, screentone chinos, black shoes, a black clipboard with white paper and a pen."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the doctor with clipboard: every section, vertex and spike typed in rest-pose metres; nothing derived from the realistic shapes. Coat, limbs, hands and clipboard are boxy bodies bound to their bones, so reading, writing and talking are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig des Arztes mit Klemmbrett gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Kittel, Gliedmaßen, Hände und Klemmbrett sind kantige Körper an ihren Knochen, Lesen, Schreiben und Sprechen sind Projektionen einer Figur.",
)

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT = (1, 1, 0), (2, 1, 2)


def limbs(s, scale):
    """🦵️ The bodies of one side in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material)`; `s` is +1 for the left and -1 for the right."""
    z, za, zh = 0.09 * s, 0.188 * s, 0.221 * s
    skirt = ("coat-skirt", "thigh", "white", "y", [(-0.002, 0.995, 0.082 * s, 0.146, 0.128), (-0.001, 0.78, 0.084 * s, 0.148, 0.128), (0.0, 0.557, 0.086 * s, 0.15, 0.126)], 4, "lab-coat")
    if scale == "50":
        return [
            ("thigh", "thigh", "tone-dark", "y", [(-0.004, 0.62, 0.094 * s, 0.085, 0.075), (-0.004, 0.5, z, 0.072, 0.062)], 3, "cotton-chino"),
            skirt,
            ("shank", "shank", "tone-dark", "y", [(-0.002, 0.56, z, 0.072, 0.06), (-0.002, 0.33, z, 0.064, 0.056), (-0.002, 0.1, z, 0.055, 0.05)], 3, "cotton-chino"),
            ("shoe", "foot", "black", "x", [(-0.06, 0.045, z, 0.045, 0.046), (0.0, 0.049, z, 0.049, 0.05), (0.09, 0.038, z, 0.038, 0.052), (0.172, 0.03, z, 0.03, 0.052)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.165, 0.03, z, 0.03, 0.052), (0.21, 0.026, z, 0.026, 0.048), (0.236, 0.018, z, 0.018, 0.03)], 4, "leather-shoe"),
            ("sole", "foot", "white", "x", [(0.02, 0.007, z, 0.007, 0.053), (0.172, 0.007, z, 0.007, 0.054)], 6, "leather-shoe"),
            ("sole-toe", "toe", "white", "x", [(0.165, 0.007, z, 0.007, 0.054), (0.226, 0.006, z, 0.006, 0.038)], 6, "leather-shoe"),
            ("sleeve", "arm", "white", "y", [(0.002, 1.49, 0.182 * s, 0.045, 0.05), (0.002, 1.45, za, 0.068, 0.068), (0.002, 1.3, za, 0.066, 0.064), (0.0, 1.09, 0.19 * s, 0.058, 0.054)], 3, "lab-coat"),
            ("sleeve-fore", "forearm", "white", "y", [(0.0, 1.14, 0.192 * s, 0.058, 0.054), (-0.002, 1.0, 0.203 * s, 0.056, 0.052), (-0.003, 0.875, 0.214 * s, 0.05, 0.046)], 3, "lab-coat"),
            ("cuff", "forearm", "white", "y", [(-0.003, 0.9, 0.216 * s, 0.037, 0.033), (-0.003, 0.858, 0.219 * s, 0.034, 0.03)], 3, "cotton-shirt"),
            ("palm", "hand", "white", "y", [(0.0, 0.868, zh, 0.03, 0.018), (0.002, 0.82, zh, 0.044, 0.02), (0.002, 0.762, zh, 0.04, 0.019)], 4, "skin"),
            ("thumb", "hand", "white", "y", [(0.036, 0.845, 0.208 * s, 0.014, 0.012), (0.05, 0.79, 0.192 * s, 0.011, 0.01)], 3, "skin"),
        ]
    if scale == "100":
        return [
            ("thigh", "thigh", "tone-dark", "y", [(-0.004, 0.62, 0.094 * s, 0.085, 0.075), (-0.004, 0.5, z, 0.072, 0.062)], 3, "cotton-chino"),
            skirt,
            ("shank", "shank", "tone-dark", "y", [(-0.002, 0.56, z, 0.072, 0.06), (-0.002, 0.1, z, 0.056, 0.051)], 3, "cotton-chino"),
            ("shoe", "foot", "black", "x", [(-0.06, 0.047, z, 0.047, 0.047), (0.03, 0.048, z, 0.048, 0.051), (0.172, 0.032, z, 0.032, 0.052)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.165, 0.032, z, 0.032, 0.052), (0.236, 0.02, z, 0.02, 0.032)], 4, "leather-shoe"),
            ("sleeve", "arm", "white", "y", [(0.002, 1.49, 0.182 * s, 0.045, 0.05), (0.002, 1.45, za, 0.068, 0.068), (0.0, 1.09, 0.19 * s, 0.058, 0.054)], 3, "lab-coat"),
            ("sleeve-fore", "forearm", "white", "y", [(0.0, 1.14, 0.192 * s, 0.058, 0.054), (-0.003, 0.875, 0.214 * s, 0.05, 0.046)], 3, "lab-coat"),
            ("palm", "hand", "white", "y", [(0.0, 0.89, zh, 0.032, 0.022), (0.002, 0.82, zh, 0.044, 0.022), (0.002, 0.762, zh, 0.04, 0.021)], 4, "skin"),
        ]
    if scale == "200":
        return [
            skirt[:4] + ([skirt[4][0], skirt[4][2]],) + skirt[5:],
            ("shank", "shank", "tone-dark", "y", [(-0.003, 0.6, z, 0.074, 0.063), (-0.002, 0.1, z, 0.058, 0.053)], 3, "cotton-chino"),
            ("shoe", "foot", "black", "x", [(-0.06, 0.05, z, 0.05, 0.05), (0.172, 0.036, z, 0.036, 0.052)], 4, "leather-shoe"),
            ("shoe-toe", "toe", "black", "x", [(0.165, 0.036, z, 0.036, 0.052), (0.236, 0.024, z, 0.024, 0.036)], 4, "leather-shoe"),
            ("sleeve", "arm", "white", "y", [(0.002, 1.48, 0.184 * s, 0.055, 0.06), (0.0, 1.09, 0.19 * s, 0.058, 0.056)], 3, "lab-coat"),
            ("sleeve-fore", "forearm", "white", "y", [(0.0, 1.14, 0.192 * s, 0.058, 0.055), (-0.003, 0.875, 0.214 * s, 0.05, 0.046)], 3, "lab-coat"),
            ("hand", "hand", "white", "y", [(0.0, 0.89, zh, 0.036, 0.026), (0.002, 0.76, 0.218 * s, 0.04, 0.026)], 4, "skin"),
        ]
    return [
        skirt[:4] + ([skirt[4][0], skirt[4][2]],) + skirt[5:],
        ("shank", "shank", "black", "y", [(-0.003, 0.6, z, 0.074, 0.066), (-0.002, 0.1, z, 0.06, 0.056)], 3, "cotton-chino"),
        ("shoe", "foot", "black", "x", [(-0.06, 0.05, z, 0.05, 0.052), (0.172, 0.042, z, 0.042, 0.054)], 4, "leather-shoe"),
        ("shoe-toe", "toe", "black", "x", [(0.16, 0.042, z, 0.042, 0.054), (0.236, 0.036, z, 0.036, 0.044)], 4, "leather-shoe"),
        ("sleeve", "arm", "white", "y", [(0.002, 1.48, 0.186 * s, 0.058, 0.064), (0.0, 1.09, 0.19 * s, 0.058, 0.058)], 3, "lab-coat"),
        ("sleeve-fore", "forearm", "white", "y", [(0.0, 1.14, 0.192 * s, 0.058, 0.058), (0.0, 0.77, 0.217 * s, 0.046, 0.044)], 3, "lab-coat"),
    ]


def trunk(scale):
    """🥼️ The bodies of the trunk, same columns as `limbs`."""
    waist = [(-0.002, 0.975, 0, 0.137, 0.19), (-0.002, 1.12, 0, 0.134, 0.186), (-0.003, 1.26, 0, 0.14, 0.2)]
    chest = [(-0.004, 1.22, 0, 0.14, 0.198), (-0.004, 1.38, 0, 0.146, 0.213), (-0.004, 1.48, 0, 0.138, 0.21), (-0.004, 1.552, 0, 0.095, 0.13)]
    slit = ("coat-slit", "pelvis", "black", "y", [(0.0, 0.99, 0, 0.147, 0.012), (0.0, 0.557, 0, 0.149, 0.022)], 6, "cotton-chino")
    collar = ("collar", "neck", "white", "y", [(-0.002, 1.5, 0, 0.095, 0.11), (0.0, 1.595, 0, 0.07, 0.078)], 3, "lab-coat")
    neck = ("neck", "neck", "white", "y", [(0.0, 1.5, 0, 0.06, 0.058), (0.012, 1.65, 0, 0.055, 0.052)], 2.5, "skin")
    if scale == "50":
        return [slit, ("coat-waist", "lumbar", "white", "y", waist, 4, "lab-coat"), ("coat", "torso", "white", "y", chest, 4, "lab-coat"), neck, collar]
    if scale == "100":
        return [slit, ("coat-waist", "lumbar", "white", "y", [waist[0], waist[2]], 4, "lab-coat"), ("coat", "torso", "white", "y", [chest[0], chest[2], chest[3]], 4, "lab-coat"), neck, collar]
    if scale == "200":
        return [slit, ("coat-waist", "lumbar", "white", "y", [waist[0], waist[2]], 4, "lab-coat"), ("coat", "torso", "white", "y", [chest[0], chest[2], (-0.002, 1.59, 0, 0.085, 0.11)], 4, "lab-coat"), neck]
    return [("coat-waist", "lumbar", "white", "y", [waist[0], waist[2]], 4, "lab-coat"), ("coat", "torso", "white", "y", [chest[0], chest[2], (0.0, 1.64, 0, 0.07, 0.08)], 4, "lab-coat")]


BOARD = [(0.0, 0.879, -0.046, 0.004, 0.125), (0.0, 0.559, -0.046, 0.004, 0.125)]
PAPER = [(0.005, 0.868, -0.046, 0.002, 0.115), (0.005, 0.63, -0.046, 0.002, 0.115)]
CLIP = [(0.007, 0.62, -0.046, 0.005, 0.05), (0.007, 0.562, -0.046, 0.005, 0.05)]
FIST = [(0.004, 0.765, -0.228, 0.038, 0.013), (0.004, 0.763, -0.172, 0.034, 0.012)]
MITTEN = [(0.004, 0.768, 0.221, 0.038, 0.012), (0.004, 0.7, 0.199, 0.034, 0.011), (0.004, 0.666, 0.188, 0.022, 0.008)]
MITTEN_AXES = ((1, 0, 0), (0, -0.309, 0.951))
PEN = ((0.005, 0.778, 0.216), (0.005, 0.778, 0.056))

CROWN = (0.006, 1.74, 0)
SPIKES = {
    "50": [((0.124, 1.742, 0.03), 0.02), ((0.13, 1.778, -0.02), 0.026), ((0.108, 1.818, 0.02), 0.03), ((0.085, 1.808, 0.085), 0.03), ((0.05, 1.83, -0.03), 0.034), ((0.03, 1.83, 0.03), 0.034), ((-0.02, 1.822, -0.03), 0.034), ((-0.02, 1.82, 0.045), 0.034),
           ((-0.085, 1.795, 0.0), 0.034), ((-0.108, 1.73, 0.03), 0.032), ((-0.108, 1.73, -0.03), 0.032), ((-0.096, 1.668, 0.0), 0.03), ((-0.05, 1.63, 0.03), 0.024), ((-0.05, 1.63, -0.03), 0.024), ((0.0, 1.765, 0.1), 0.03), ((0.0, 1.765, -0.098), 0.03),
           ((-0.045, 1.806, -0.08), 0.03), ((0.012, 1.7, 0.08), 0.016), ((0.012, 1.7, -0.08), 0.016)],
    "100": [((0.128, 1.762, 0.0), 0.03), ((0.1, 1.82, 0.04), 0.04), ((0.04, 1.832, -0.04), 0.044), ((-0.03, 1.824, 0.03), 0.044), ((-0.09, 1.792, -0.02), 0.042), ((-0.108, 1.72, 0.0), 0.042), ((-0.07, 1.64, 0.0), 0.034), ((0.0, 1.765, 0.1), 0.036), ((0.0, 1.765, -0.098), 0.036)],
    "200": [((0.12, 1.79, 0.0), 0.046), ((0.03, 1.834, 0.06), 0.05), ((0.0, 1.83, -0.07), 0.05), ((-0.108, 1.74, 0.0), 0.05), ((-0.08, 1.65, 0.0), 0.04)],
    "500": [((0.1, 1.83, 0.0), 0.06), ((-0.02, 1.84, 0.0), 0.066), ((-0.11, 1.72, 0.0), 0.06)],
}

DECISIONS = {
    "50": {
        "essence": text(
            "A manga doctor reading his clipboard: side-parted spot-black hair with a white zigzag highlight, rectangular glasses over a calm eye, a nose that is a point, a long white lab coat whose side away from the upper-left light is 20 % screentone and whose opening is one black slit, black stethoscope, buttons and lapel strokes, chinos in 50 % screentone with a black shadow plane, black shoes on a white sole, a spot-black clipboard with white paper and a black pen.",
            "Ein Manga-Arzt liest sein Klemmbrett: seitlich gescheiteltes schwarzes Haar mit weißem Zickzack-Glanz, rechteckige Brille über einem ruhigen Auge, die Nase ein Punkt, ein langer weißer Kittel, dessen lichtabgewandte Seite in 20-%-Rasterfolie liegt und dessen Öffnung ein schwarzer Schlitz ist, schwarzes Stethoskop, Knöpfe und Reversstriche, Chinos in 50-%-Rasterfolie mit schwarzer Schattenfläche, schwarze Schuhe auf weißer Sohle, ein schwarzes Klemmbrett mit weißem Papier und schwarzem Stift.",
        ),
        "proportions": text(
            "Stature, shoulder width, joints and limb lengths are the measured ones and the clipboard has its true 25 by 32 cm; the hair mass is about 12 % larger than the skull, the eye sits at 45 % of the face height and is smaller than a youth's.",
            "Körpergröße, Schulterbreite, Gelenke und Gliedmaßenlängen sind die gemessenen, das Klemmbrett hat seine wahren 25 mal 32 cm; die Haarmasse ist etwa 12 % größer als der Schädel, das Auge sitzt auf 45 % der Gesichtshöhe und ist kleiner als das eines Jugendlichen.",
        ),
        "simplified": text(
            "Coat, sleeves, legs, shoes and hands are boxy tapered bodies, the same in all three views; the left hand is a palm with a mitten and a thumb, the right a palm with a fist slab under the board and a thumb on it; the stethoscope is two tapered strokes and a chest piece, the lapels two strokes, the pockets two lines.",
            "Kittel, Ärmel, Beine, Schuhe und Hände sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die linke Hand ist Handfläche mit Fäustling und Daumen, die rechte Handfläche mit Faustscheibe unter dem Brett und Daumen darauf; das Stethoskop besteht aus zwei auslaufenden Strichen und einem Bruststück, das Revers aus zwei Strichen, die Taschen aus zwei Linien.",
        ),
        "omitted": text("Single fingers, the shirt collar, seams, laces, the earpieces of the stethoscope, the writing on the paper, the lower eyelid and nostrils.", "Einzelne Finger, der Hemdkragen, Nähte, Schnürsenkel, die Ohrbügel des Stethoskops, die Schrift auf dem Papier, das Unterlid und die Nasenlöcher."),
    },
    "100": {
        "essence": text(
            "The doctor in fewer, bolder shapes: nine hair spikes, the glasses one black bar over a black eye wedge with a glint, white coat with one 20 % shadow plane and the black slit, one black stethoscope stroke, 50 % chinos, black shoes, black clipboard with white paper.",
            "Der Arzt in weniger, kräftigeren Formen: neun Haarstacheln, die Brille ein schwarzer Balken über einem schwarzen Augenkeil mit Glanzpunkt, weißer Kittel mit einer 20-%-Schattenfläche und dem schwarzen Schlitz, ein schwarzer Stethoskopstrich, Chinos in 50 %, schwarze Schuhe, schwarzes Klemmbrett mit weißem Papier.",
        ),
        "proportions": text("Measured stature, widths, joints and clipboard; hair mass 12 % larger than the skull, eye band at 45 % of the face height.", "Gemessene Größe, Breiten, Gelenke und Klemmbrett; Haarmasse 12 % größer als der Schädel, Augenband auf 45 % der Gesichtshöhe."),
        "simplified": text("Two or three sections per body; the hands are a palm with a mitten or fist; the shoe and its sole are one black wedge.", "Zwei oder drei Schnitte je Körper; die Hände sind Handfläche mit Fäustling oder Faust; Schuh und Sohle sind ein schwarzer Keil."),
        "omitted": text("Thumbs, cuffs, buttons, pockets, lapels, the pen, the clip, mouth, brows and ears.", "Daumen, Manschetten, Knöpfe, Taschen, Revers, der Stift, die Klemme, Mund, Brauen und Ohren."),
    },
    "200": {
        "essence": text(
            "A small bold figure: five hair spikes, the glasses and eyes one black dash across the white face, white coat with one 20 % shadow plane and the black slit, 50 % shanks, black shoes, the clipboard a black plate.",
            "Eine kleine, kräftige Figur: fünf Haarstacheln, Brille und Augen ein schwarzer Strich quer über das weiße Gesicht, weißer Kittel mit einer 20-%-Schattenfläche und dem schwarzen Schlitz, Unterschenkel in 50 %, schwarze Schuhe, das Klemmbrett eine schwarze Platte.",
        ),
        "proportions": text("Measured stature, widths, joints and clipboard.", "Gemessene Größe, Breiten, Gelenke und Klemmbrett."),
        "simplified": text("One body per part, the hand one wedge, the board at its true thickness.", "Ein Körper je Teil, die Hand ein Keil, das Brett in wahrer Dicke."),
        "omitted": text("Nose, mouth, ears, collar, stethoscope, paper, pen, soles and every fold.", "Nase, Mund, Ohren, Kragen, Stethoskop, Papier, Stift, Sohlen und jede Falte."),
    },
    "500": {
        "essence": text(
            "The doctor as a sign: a black hair cap of three spikes on a white face wedge, one long white coat, black shanks and feet, the clipboard a black stroke in front of the chest.",
            "Der Arzt als Zeichen: schwarze Haarkappe aus drei Stacheln auf weißem Gesichtskeil, ein langer weißer Kittel, schwarze Unterschenkel und Füße, das Klemmbrett ein schwarzer Strich vor der Brust.",
        ),
        "proportions": text("Measured stature and widths; the board at its true thickness, never thickened.", "Gemessene Größe und Breiten; das Brett in wahrer Dicke, nie verdickt."),
        "simplified": text("Head, coat in four bodies, and per side sleeve, forearm with hand, shank and foot.", "Kopf, Kittel in vier Körpern und je Seite Ärmel, Unterarm mit Hand, Unterschenkel und Fuß."),
        "omitted": text("Face, neck, hands, every screentone and every stroke.", "Gesicht, Hals, Hände, jede Rasterfolie und jeder Strich."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The figure of the drawing as a body: a boxy white coat in waist, chest and two skirts around a black slit, 20 % shadow planes standing proud on the faces turned ahead and left, a pointed face with inset black eyes behind a black glasses rim, a hair mass of nineteen cones, stethoscope and pen as tapered capsules, black buttons, chinos with black shadow planes, black shoes on white soles, a thin black board with a white sheet and a clip.",
            "Die Figur der Zeichnung als Körper: kantiger weißer Kittel aus Taille, Brust und zwei Schößen um einen schwarzen Schlitz, 20-%-Schattenflächen, die auf den nach vorn und links gewandten Seiten vorstehen, spitzes Gesicht mit eingesetzten schwarzen Augen hinter schwarzem Brillenrand, Haarmasse aus neunzehn Kegeln, Stethoskop und Stift als auslaufende Kapseln, schwarze Knöpfe, Chinos mit schwarzen Schattenflächen, schwarze Schuhe auf weißen Sohlen, dünnes schwarzes Brett mit weißem Blatt und Klemme.",
        ),
        "proportions": text("The measured joints, lengths and widths; hair and eyes as in the drawing.", "Die gemessenen Gelenke, Längen und Breiten; Haar und Augen wie in der Zeichnung."),
        "simplified": text("One loft per segment overlapping at the joints; hands as palm slab, mitten or fist slab and thumb.", "Ein Loft je Abschnitt, an den Gelenken überlappend; Hände als Handflächenscheibe, Fäustling oder Faustscheibe und Daumen."),
        "omitted": text("Single fingers, pockets, lapels, laces, seams and the inner mouth.", "Einzelne Finger, Taschen, Revers, Schnürsenkel, Nähte und das Mundinnere."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy coat with one 20 % shadow plane, nine hair cones, inset eyes under one glasses bar, one stethoscope capsule, 50 % shanks with a black shadow plane, black shoes, board with sheet.", "Die 1:100-Zeichnung als Körper: kantiger Kittel mit einer 20-%-Schattenfläche, neun Haarkegel, eingesetzte Augen unter einem Brillenbalken, eine Stethoskopkapsel, Unterschenkel in 50 % mit schwarzer Schattenfläche, schwarze Schuhe, Brett mit Blatt."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two or three sections per loft; no part below 15 mm except the board at its true thickness.", "Zwei oder drei Schnitte je Loft; kein Teil unter 15 mm außer dem Brett in wahrer Dicke."),
        "omitted": text("Thumbs, cuffs, buttons, pen, clip, mouth, brows and ears.", "Daumen, Manschetten, Knöpfe, Stift, Klemme, Mund, Brauen und Ohren."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one boxy loft per part, five hair cones, one black eye band, one 20 % shadow plane on the coat, black slit, 50 % shanks, black shoes, black board.", "Die 1:200-Figur als Körper: ein kantiger Loft je Teil, fünf Haarkegel, ein schwarzes Augenband, eine 20-%-Schattenfläche am Kittel, schwarzer Schlitz, Unterschenkel in 50 %, schwarze Schuhe, schwarzes Brett."),
        "proportions": text("The measured joints, lengths and widths.", "Die gemessenen Gelenke, Längen und Breiten."),
        "simplified": text("Two sections per loft, the hand one wedge.", "Zwei Schnitte je Loft, die Hand ein Keil."),
        "omitted": text("Nose, ears, collar, stethoscope, paper and soles.", "Nase, Ohren, Kragen, Stethoskop, Papier und Sohlen."),
    },
    "500": {
        "essence": text("The sign as a body: white head wedge under a black cap of three cones, white coat, black shanks and feet, black board.", "Das Zeichen als Körper: weißer Kopfkeil unter schwarzer Kappe aus drei Kegeln, weißer Kittel, schwarze Unterschenkel und Füße, schwarzes Brett."),
        "proportions": text("The measured stature, widths and joints.", "Die gemessene Größe, Breiten und Gelenke."),
        "simplified": text("Sixteen bodies of two or three sections.", "Sechzehn Körper aus zwei oder drei Schnitten."),
        "omitted": text("Face, hands and every shadow plane.", "Gesicht, Hände und jede Schattenfläche."),
    },
}

COAT = {"coat-waist", "coat", "coat-skirt"}
SHADED = {"50": ("coat-waist", "coat", "coat-skirt", "shank", "sleeve", "sleeve-fore"), "100": ("coat-waist", "coat", "coat-skirt", "shank", "sleeve", "sleeve-fore"), "200": ("coat-waist", "coat", "coat-skirt"), "500": ()}
INK = {"shank": "black"}


def draw(a, scale):
    k = Kit(a.slug)
    wide = scale == "200"
    for id, bone, swatch, along, sections, e, _ in trunk(scale):
        k.flat(a, ALL, id, bone, swatch, along, sections, e, region="coat" if id in COAT else None, dz={"coat-slit": 0.02, "collar": 0.004}.get(id, 0))
        if id in SHADED[scale]:
            k.flat(a, ("elevation",), id + "-shade", bone, "tone-light", along, strip(sections, AHEAD, 0.5 if wide else 0.26), e, region="coat", dz=0.001)
            k.flat(a, ("front",), id + "-shade", bone, "tone-light", along, strip(sections, LEFT, 0.4 if wide else 0.2), e, region="coat", dz=0.001)
            if id == "coat":
                k.flat(a, ("plan",), id + "-shade", bone, "tone-light", along, strip(sections[:-1], AHEAD, 0.3), e, region="coat", dz=0.001)
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, _ in limbs(s, scale):
            far = swatch
            if s > 0 and scale in ("50", "100"):
                far = {"sleeve": "tone-light", "sleeve-fore": "tone-light", "shank": "black", "thigh": "black"}.get(id, swatch)
            region = "coat" if id == "coat-skirt" else f"{id}-{sfx}"
            lift = {"sole": 0.003, "sole-toe": 0.003, "cuff": -0.02}.get(id, 0)
            k.flat(a, ("elevation",), f"{id}-{sfx}", f"{bone}-{sfx}", far, along, sections, e, region=region, dz=lift)
            k.flat(a, ("front", "plan"), f"{id}-{sfx}", f"{bone}-{sfx}", swatch, along, sections, e, region=region, dz=lift)
            if id in SHADED[scale]:
                ink = INK.get(id, "tone-light")
                if s < 0:
                    k.flat(a, ("elevation",), f"{id}-shade-{sfx}", f"{bone}-{sfx}", ink, along, strip(sections, AHEAD, 0.5 if wide else 0.28), e, region=region, dz=0.001)
                if id != "coat-skirt" or s > 0:
                    k.flat(a, ("front",), f"{id}-shade-{sfx}", f"{bone}-{sfx}", ink, along, strip(sections, LEFT, 0.5 if wide else 0.28), e, region=region, dz=0.001)
    k.flat(a, ALL, "clipboard", "clipboard", "black", "y", BOARD, 16)
    if scale in ("50", "100"):
        k.flat(a, ("elevation",), "clipboard-paper", "clipboard", "white", "y", PAPER, 16, dz=0.001)
        k.flat(a, ("plan",), "clipboard-paper", "clipboard", "white", "y", PAPER, 16, dz=0.004, on=BOARD)
        k.flat(a, ALL, "fingers-l", "middle-proximal-l", "white", MITTEN_AXES, MITTEN if scale == "50" else [MITTEN[0], MITTEN[2]], 4)
        k.flat(a, ALL, "fingers-r", "middle-proximal-r", "white", "z", FIST, 4)
    if scale == "50":
        k.flat(a, ("elevation",), "clipboard-clip", "clipboard", "black", "y", CLIP, 8, dz=0.002)
        k.flat(a, ("plan",), "clipboard-clip", "clipboard", "black", "y", CLIP, 8, dz=0.008, on=BOARD)
        k.flat(a, ALL, "pen", "hand-l", "black", "z", [(PEN[0][0], PEN[0][1], PEN[0][2], 0.005, 0.005), (0.005, 0.778, 0.09, 0.005, 0.005), (PEN[1][0], PEN[1][1], PEN[1][2], 0.0012, 0.0012)], 2, role="detail", dz=0.01)
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a, k)
    if scale == "50":
        a.el("stethoscope", "torso", K([(-0.03, 1.585), (0.1, 1.51), (0.146, 1.37)], 0.016, peak=0.6, tail=0.008), "black", role="texture", z=3.3)
        for id, bone, swatch, along, sections, e, role in strokes():
            k.flat(a, ALL, id, bone, swatch, along, sections, e, role="texture", dz=0.001)
        for sfx, s in SIDES:
            k.flat(a, ("elevation",), f"shoe-glint-{sfx}", f"foot-{sfx}", "white", "x", ribbon([(0.03, 0.072, 0.09 * s - 0.049), (0.09, 0.056, 0.09 * s - 0.052), (0.15, 0.044, 0.09 * s - 0.053)], 0.005, 0.003), 2, role="texture", dz=0.001)
    if scale == "100":
        a.el("stethoscope", "torso", K([(-0.03, 1.585), (0.1, 1.51), (0.146, 1.38)], 0.024, peak=0.6, tail=0.014), "black", role="texture", z=3.3)
        k.flat(a, ALL, "stethoscope-l", "torso", "black", "y", ribbon(STETHOSCOPE_L, 0.005, 0.012), 2, role="texture", dz=0.001)


STETHOSCOPE_L = [(0.085, 1.57, 0.095), (0.139, 1.45, 0.1), (0.147, 1.36, 0.07)]
STETHOSCOPE_R = [(0.085, 1.57, -0.095), (0.139, 1.47, -0.1), (0.146, 1.4, -0.085)]


def strokes():
    """🖋️ The pen strokes and dots of the 1:50 coat as thin bodies on its surface: `(id, bone, swatch, along, sections, exponent, role)`."""
    out = [
        ("lapel-l", "torso", "black", "y", ribbon([(0.098, 1.545, 0.075), (0.138, 1.45, 0.05), (0.146, 1.37, 0.012)], 0.004, 0.006), 2, "texture"),
        ("lapel-r", "torso", "black", "y", ribbon([(0.098, 1.545, -0.075), (0.138, 1.45, -0.05), (0.146, 1.37, -0.012)], 0.004, 0.006), 2, "texture"),
        ("stethoscope-l", "torso", "black", "y", ribbon(STETHOSCOPE_L, 0.005, 0.007), 2, "detail"),
        ("stethoscope-r", "torso", "black", "y", ribbon(STETHOSCOPE_R, 0.005, 0.007), 2, "detail"),
        ("chest-piece", "torso", "black", "x", [(0.142, 1.336, 0.068, 0.024, 0.024), (0.154, 1.336, 0.068, 0.022, 0.022)], 2, "detail"),
        ("waist-fold", "lumbar", "black", "x", ribbon([(-0.13, 1.19, -0.203), (-0.08, 1.14, -0.202), (-0.02, 1.125, -0.201)], 0.006, 0.004), 2, "texture"),
    ]
    for i, y in enumerate((1.3, 1.19, 1.06)):
        out.append((f"button-{i + 1}", "torso" if i == 0 else "lumbar", "black", "x", [(0.134, y, 0.016, 0.011, 0.011), (0.149 if i == 0 else 0.144, y, 0.016, 0.011, 0.011)], 2, "detail"))
    for sfx, s in SIDES:
        out.append((f"pocket-{sfx}", "lumbar", "black", "z", ribbon([(0.138, 1.05, 0.066 * s), (0.139, 1.05, 0.12 * s), (0.138, 1.05, 0.17 * s)], 0.003, 0.004), 2, "texture"))
        out.append((f"knee-fold-{sfx}", f"shank-{sfx}", "black", "z", ribbon([(0.068, 0.535, 0.09 * s - 0.045), (0.073, 0.522, 0.09 * s), (0.068, 0.53, 0.09 * s + 0.045)], 0.004, 0.005), 2, "texture"))
    return out


def head50(a, k):
    ze, zf, zp = 3.076, 3.3, 4.81
    a.el("chin-shadow", "neck", P([(0.02, 1.592), (0.094, 1.568), (0.078, 1.546), (0.03, 1.562)]), "black", role="texture", z=ze - 0.001)
    a.el("face", "head", G([(0.092, 1.566), (0.02, 1.59), (-0.04, 1.63, "s"), (-0.09, 1.7, "s"), (-0.04, 1.79, "s"), (0.03, 1.8, "s"), (0.1, 1.755, "s"), (0.114, 1.715), (0.115, 1.7), (0.139, 1.66), (0.118, 1.65), (0.122, 1.63), (0.114, 1.622), (0.118, 1.61), (0.112, 1.585, "s")]), "white", z=ze)
    a.el("mouth", "head", K([(0.092, 1.622), (0.105, 1.62), (0.115, 1.624)], 0.005, peak=0.7), "black", role="texture", z=ze + 0.001)
    a.el("lash", "head", K([(0.07, 1.699), (0.092, 1.707), (0.11, 1.698)], 0.009, peak=0.45), "black", role="texture", z=ze + 0.001)
    a.el("iris", "head", E(0.095, 1.688, 0.009, 0.014), "black", role="texture", z=ze + 0.001)
    a.el("eye-glint", "head", E(0.092, 1.694, 0.0035, 0.004), "white", role="texture", z=ze + 0.002)
    a.el("brow", "head", K([(0.072, 1.722), (0.095, 1.728), (0.113, 1.72)], 0.006, peak=0.4), "black", role="texture", z=ze + 0.001)
    a.el("glasses", "head", P([(0.08, 1.708), (0.12, 1.708), (0.12, 1.668), (0.084, 1.668)]), "white", role="detail", z=ze + 0.003, filled=False)
    a.el("glasses-arm", "head", P([(0.08, 1.702), (-0.01, 1.696)], closed=False), "black", role="detail", z=ze + 0.003)
    a.el("hair", "head", P([(0.104, 1.748), (0.124, 1.742), (0.11, 1.768), (0.13, 1.778), (0.1, 1.792), (0.108, 1.818), (0.066, 1.806), (0.05, 1.83), (0.02, 1.808), (-0.02, 1.822), (-0.04, 1.798), (-0.085, 1.795), (-0.078, 1.76), (-0.108, 1.73), (-0.082, 1.71), (-0.096, 1.668), (-0.06, 1.672), (-0.05, 1.63), (-0.03, 1.68), (-0.02, 1.725), (0.0, 1.735), (0.012, 1.7), (0.03, 1.742), (0.05, 1.728), (0.066, 1.75), (0.085, 1.736)]), "black", z=ze + 0.004)
    a.el("hair-glint", "head", P([(-0.03, 1.776), (-0.01, 1.792), (0.01, 1.778), (0.03, 1.794), (0.05, 1.78), (0.07, 1.79), (0.052, 1.77), (0.03, 1.784), (0.01, 1.768), (-0.01, 1.782)]), "white", role="texture", z=ze + 0.005)
    a.el("ear", "head", G([(-0.012, 1.71), (0.004, 1.72, "s"), (0.014, 1.7, "s"), (0.004, 1.668), (-0.01, 1.68)]), "white", role="detail", z=ze + 0.007)

    a.fr("chin-shadow", "neck", G([(-0.042, 1.6), (0, 1.568), (0.042, 1.6), (0.042, 1.56), (0, 1.546, "s"), (-0.028, 1.568)]), "black", role="texture", z=zf - 0.001)
    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.07, 1.708), (s * 0.087, 1.716, "s"), (s * 0.09, 1.69, "s"), (s * 0.072, 1.664)]), "white", role="detail", z=zf - 0.0005)
    a.fr("face", "head", G([(0, 1.566), (0.044, 1.592), (0.07, 1.645, "s"), (0.075, 1.71, "s"), (0.058, 1.78, "s"), (0, 1.8, "s"), (-0.058, 1.78, "s"), (-0.075, 1.71, "s"), (-0.07, 1.645, "s"), (-0.044, 1.592)]), "white", z=zf)
    for sfx, s in SIDES:
        a.fr(f"lash-{sfx}", "head", K([(s * 0.056, 1.697), (s * 0.035, 1.707), (s * 0.014, 1.698)], 0.009, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr(f"iris-{sfx}", "head", E(s * 0.035, 1.688, 0.011, 0.015), "black", role="texture", z=zf + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.035 - 0.004, 1.694, 0.004, 0.0045), "white", role="texture", z=zf + 0.002)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.06, 1.722), (s * 0.038, 1.729), (s * 0.014, 1.723)], 0.006, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr(f"glasses-{sfx}", "head", P([(s * 0.01, 1.709), (s * 0.064, 1.709), (s * 0.062, 1.668), (s * 0.012, 1.668)]), "white", role="detail", z=zf + 0.003, filled=False)
    a.fr("glasses-bridge", "head", P([(-0.01, 1.694), (0.01, 1.694)], closed=False), "black", role="detail", z=zf + 0.003)
    a.fr("nose", "head", P([(0.0, 1.662), (0.009, 1.646), (-0.001, 1.649)]), "black", role="texture", z=zf + 0.001)
    a.fr("mouth", "head", K([(-0.02, 1.618), (0, 1.614), (0.02, 1.619)], 0.005, peak=0.5), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.078, 1.672), (-0.072, 1.74), (-0.098, 1.765), (-0.074, 1.782), (-0.08, 1.812), (-0.045, 1.806), (-0.03, 1.832), (0.0, 1.812), (0.03, 1.83), (0.05, 1.804), (0.085, 1.808), (0.076, 1.775), (0.1, 1.755), (0.074, 1.74), (0.078, 1.672), (0.064, 1.72), (0.05, 1.745), (0.03, 1.735), (0.012, 1.757), (-0.01, 1.728), (-0.03, 1.75), (-0.05, 1.722), (-0.062, 1.74)]), "black", z=zf + 0.004)
    a.fr("hair-glint", "head", P([(-0.04, 1.784), (-0.02, 1.8), (0.0, 1.784), (0.02, 1.8), (0.04, 1.784), (0.04, 1.772), (0.02, 1.788), (0.0, 1.772), (-0.02, 1.788), (-0.04, 1.772)]), "white", role="texture", z=zf + 0.005)

    a.pl("face", "head", G([(0.07, -0.07), (0.105, -0.045, "s"), (0.116, -0.012), (0.139, 0), (0.116, 0.012), (0.105, 0.045, "s"), (0.07, 0.07)]), "white", z=zp)
    a.pl("hair", "head", P([(0.076, 0.0), (0.094, -0.022), (0.068, -0.036), (0.086, -0.06), (0.052, -0.062), (0.05, -0.09), (0.02, -0.078), (0.0, -0.1), (-0.03, -0.08), (-0.066, -0.088), (-0.07, -0.056), (-0.104, -0.04), (-0.088, -0.02), (-0.11, 0.0), (-0.088, 0.02), (-0.104, 0.04), (-0.07, 0.056), (-0.066, 0.088), (-0.03, 0.08), (0.0, 0.1), (0.02, 0.078), (0.05, 0.09), (0.052, 0.062), (0.086, 0.06), (0.068, 0.036), (0.094, 0.022)]), "black", z=zp + 0.004)
    a.pl("hair-glint", "head", P([(-0.01, 0.056), (0.004, 0.038), (-0.012, 0.018), (0.004, 0.0), (-0.012, -0.018), (0.004, -0.038), (-0.01, -0.056), (-0.024, -0.056), (-0.01, -0.038), (-0.026, -0.018), (-0.01, 0.0), (-0.026, 0.018), (-0.01, 0.038), (-0.024, 0.056)]), "white", role="texture", z=zp + 0.005)


def head100(a, k):
    ze, zf, zp = 3.076, 3.3, 4.81
    a.el("face", "head", G([(0.092, 1.566), (0.02, 1.59), (-0.04, 1.63, "s"), (-0.09, 1.7, "s"), (-0.04, 1.79, "s"), (0.03, 1.8, "s"), (0.1, 1.755, "s"), (0.115, 1.705), (0.139, 1.66), (0.118, 1.646), (0.112, 1.585, "s")]), "white", z=ze)
    a.el("eye", "head", P([(0.072, 1.7), (0.112, 1.696), (0.106, 1.672), (0.088, 1.672)]), "black", role="texture", z=ze + 0.001)
    a.el("eye-glint", "head", E(0.092, 1.69, 0.005, 0.005), "white", role="texture", z=ze + 0.002)
    a.el("glasses", "head", P([(-0.01, 1.706), (0.122, 1.712), (0.122, 1.7), (-0.01, 1.694)]), "black", role="texture", z=ze + 0.003)
    a.el("hair", "head", P([(0.104, 1.748), (0.128, 1.762), (0.1, 1.784), (0.1, 1.82), (0.062, 1.804), (0.04, 1.832), (0.0, 1.806), (-0.03, 1.824), (-0.05, 1.798), (-0.09, 1.792), (-0.078, 1.755), (-0.108, 1.72), (-0.078, 1.69), (-0.07, 1.64), (-0.03, 1.68), (-0.02, 1.728), (0.012, 1.708), (0.04, 1.742), (0.07, 1.728)]), "black", z=ze + 0.004)
    a.el("hair-glint", "head", P([(-0.02, 1.776), (0.004, 1.794), (0.03, 1.776), (0.056, 1.792), (0.03, 1.764), (0.004, 1.78)]), "white", role="texture", z=ze + 0.005)
    a.fr("face", "head", G([(0, 1.566), (0.044, 1.592), (0.07, 1.645, "s"), (0.075, 1.71, "s"), (0.058, 1.78, "s"), (0, 1.8, "s"), (-0.058, 1.78, "s"), (-0.075, 1.71, "s"), (-0.07, 1.645, "s"), (-0.044, 1.592)]), "white", z=zf)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", P([(s * 0.058, 1.7), (s * 0.012, 1.698), (s * 0.02, 1.672), (s * 0.048, 1.67)]), "black", role="texture", z=zf + 0.001)
        a.fr(f"eye-glint-{sfx}", "head", E(s * 0.035 - 0.005, 1.69, 0.005, 0.005), "white", role="texture", z=zf + 0.002)
    a.fr("glasses", "head", P([(-0.074, 1.714), (0.074, 1.714), (0.074, 1.702), (-0.074, 1.702)]), "black", role="texture", z=zf + 0.003)
    a.fr("nose", "head", P([(0.0, 1.664), (0.011, 1.644), (-0.002, 1.648)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.078, 1.672), (-0.072, 1.74), (-0.1, 1.765), (-0.078, 1.812), (-0.03, 1.806), (0.0, 1.834), (0.04, 1.806), (0.085, 1.81), (0.076, 1.775), (0.1, 1.755), (0.074, 1.74), (0.078, 1.672), (0.056, 1.745), (0.02, 1.728), (-0.01, 1.755), (-0.05, 1.724)]), "black", z=zf + 0.004)
    a.fr("hair-glint", "head", P([(-0.03, 1.784), (-0.006, 1.802), (0.02, 1.784), (0.044, 1.8), (0.02, 1.77), (-0.006, 1.788)]), "white", role="texture", z=zf + 0.005)
    a.pl("face", "head", G([(0.07, -0.07), (0.105, -0.045, "s"), (0.116, -0.012), (0.139, 0), (0.116, 0.012), (0.105, 0.045, "s"), (0.07, 0.07)]), "white", z=zp)
    a.pl("hair", "head", P([(0.076, 0.0), (0.094, -0.03), (0.06, -0.05), (0.05, -0.09), (0.0, -0.1), (-0.04, -0.08), (-0.07, -0.056), (-0.104, -0.04), (-0.11, 0.0), (-0.104, 0.04), (-0.07, 0.056), (-0.04, 0.08), (0.0, 0.1), (0.05, 0.09), (0.06, 0.05), (0.094, 0.03)]), "black", z=zp + 0.004)


def head200(a, k):
    ze, zf, zp = 3.076, 3.3, 4.81
    a.el("face", "head", P([(0.092, 1.566), (0.02, 1.59), (-0.07, 1.64), (-0.09, 1.72), (-0.03, 1.795), (0.07, 1.79), (0.114, 1.73), (0.137, 1.66), (0.112, 1.59)]), "white", z=ze)
    a.el("eye", "head", P([(0.05, 1.706), (0.122, 1.706), (0.126, 1.678), (0.052, 1.676)]), "black", role="texture", z=ze + 0.001)
    a.el("hair", "head", P([(0.106, 1.74), (0.12, 1.79), (0.07, 1.8), (0.03, 1.834), (-0.02, 1.806), (-0.085, 1.795), (-0.108, 1.74), (-0.08, 1.71), (-0.08, 1.65), (-0.03, 1.68), (-0.02, 1.73), (0.04, 1.722)]), "black", z=ze + 0.004)
    a.fr("face", "head", P([(0, 1.566), (0.048, 1.596), (0.075, 1.68), (0.07, 1.76), (0.0, 1.8), (-0.07, 1.76), (-0.075, 1.68), (-0.048, 1.596)]), "white", z=zf)
    a.fr("eye", "head", P([(-0.072, 1.708), (0.072, 1.708), (0.068, 1.678), (-0.068, 1.678)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.08, 1.68), (-0.1, 1.765), (-0.06, 1.834), (-0.02, 1.806), (0.03, 1.834), (0.1, 1.77), (0.08, 1.68), (0.066, 1.74), (0.0, 1.724), (-0.066, 1.74)]), "black", z=zf + 0.004)
    a.pl("face", "head", P([(0.07, -0.07), (0.112, -0.04), (0.137, 0), (0.112, 0.04), (0.07, 0.07)]), "white", z=zp)
    a.pl("hair", "head", P([(0.08, 0.0), (0.07, -0.08), (0.0, -0.1), (-0.07, -0.07), (-0.11, 0.0), (-0.07, 0.07), (0.0, 0.1), (0.07, 0.08)]), "black", z=zp + 0.004)


def head500(a, k):
    ze, zf, zp = 3.076, 3.3, 4.81
    a.el("face", "head", P([(0.09, 1.58), (-0.02, 1.61), (-0.07, 1.72), (0.03, 1.79), (0.11, 1.73), (0.137, 1.665)]), "white", z=ze)
    a.el("hair", "head", P([(0.11, 1.73), (0.1, 1.83), (0.04, 1.795), (-0.02, 1.84), (-0.11, 1.72), (-0.06, 1.63), (-0.02, 1.715)]), "black", z=ze + 0.004)
    a.fr("face", "head", P([(0, 1.58), (0.068, 1.63), (0.074, 1.74), (-0.074, 1.74), (-0.068, 1.63)]), "white", z=zf)
    a.fr("hair", "head", P([(-0.086, 1.68), (-0.096, 1.78), (-0.05, 1.84), (0.0, 1.8), (0.05, 1.84), (0.096, 1.78), (0.086, 1.68), (0.06, 1.736), (-0.06, 1.736)]), "black", z=zf + 0.004)
    a.pl("face", "head", P([(0.07, -0.066), (0.137, 0), (0.07, 0.066)]), "white", z=zp)
    a.pl("hair", "head", P([(0.08, 0.0), (0.07, -0.086), (-0.03, -0.096), (-0.11, 0.0), (-0.03, 0.096), (0.07, 0.086)]), "black", z=zp + 0.004)


PROUD = {"50": 0.13, "100": 0.15, "200": 0.2}


def model(m, scale):
    k = Kit(m.slug)
    for id, bone, swatch, along, sections, e, material in trunk(scale):
        k.solid(m, id, bone, swatch, along, sections, e, material=material, role="detail" if id == "coat-slit" else "body")
        if id in SHADED[scale]:
            k.solid(m, id + "-shade", bone, "tone-light", along, corner(sections[:3], PROUD[scale], 0.88), 12, material=material, role="texture")
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, material in limbs(s, scale):
            k.solid(m, f"{id}-{sfx}", f"{bone}-{sfx}", swatch, along, sections, e, material=material, role="detail" if id.startswith("sole") else "body")
            if id in SHADED[scale] and (id != "coat-skirt" or s > 0):
                k.solid(m, f"{id}-shade-{sfx}", f"{bone}-{sfx}", INK.get(id, "tone-light"), along, corner(sections[1:] if id == "sleeve" else sections, PROUD[scale] + (0 if id == "coat-skirt" else 0.04), 0.86 if id == "coat-skirt" else 0.8), 8, material=material, role="texture")
    k.solid(m, "clipboard", "clipboard", "black", "y", BOARD, 16, material="hardboard")
    if scale in ("50", "100"):
        k.solid(m, "clipboard-paper", "clipboard", "white", "y", PAPER, 16, material="paper", role="detail")
        k.solid(m, "fingers-l", "middle-proximal-l", "white", MITTEN_AXES, MITTEN if scale == "50" else [MITTEN[0], MITTEN[2]], 4, material="skin")
        k.solid(m, "fingers-r", "middle-proximal-r", "white", "z", FIST, 4, material="skin")
    if scale == "50":
        k.solid(m, "clipboard-clip", "clipboard", "black", "y", CLIP, 8, material="stainless-steel", role="detail")
        m.cap("pen", "hand-l", "black", PEN[0], PEN[1], 0.005, 0, material="pen-plastic", role="detail")
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.05, 1.58, 0, 0.045, 0.04), (0.03, 1.68, 0, 0.09, 0.074), (0.02, 1.78, 0, 0.07, 0.06)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.086, 1.568, 0, 0.02, 0.016), (0.06, 1.6, 0, 0.056, 0.05), (0.03, 1.66, 0, 0.086, 0.074), (0.022, 1.72, 0, 0.09, 0.076), (0.012, 1.78, 0, 0.066, 0.058), (0.01, 1.8, 0, 0.03, 0.03)], exponent=2.3)
    if scale in ("50", "100"):
        m.cap("nose", "head", "white", (0.11, 1.668, 0), (0.139, 1.66, 0), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", (0.106, 1.688, 0.035 * s), (0.007, 0.015, 0.011) if scale == "50" else (0.009, 0.016, 0.02), rot=[("y", -22 * s)], role="detail")
            m.ball(f"eye-glint-{sfx}", "head", "white", (0.112, 1.694, 0.035 * s - 0.004), (0.0035, 0.0045, 0.004) if scale == "50" else (0.005, 0.006, 0.006), role="texture")
            if scale == "50":
                m.cap(f"brow-{sfx}", "head", "black", (0.114, 1.727, 0.014 * s), (0.1, 1.722, 0.06 * s), 0.004, 0.001, role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (0.002, 1.692, 0.078 * s), (0.014, 0.024, 0.01), role="detail")
                m.cap(f"glasses-arm-{sfx}", "head", "black", (0.116, 1.704, 0.066 * s), (0.0, 1.698, 0.08 * s), 0.003, 0.003, role="texture")
        m.cap("glasses", "head", "black", (0.12, 1.708, -0.064), (0.12, 1.708, 0.064), 0.003 if scale == "50" else 0.006, 0.003 if scale == "50" else 0.006, role="texture")
        if scale == "50":
            m.ball("mouth", "head", "black", (0.106, 1.618, 0), (0.007, 0.003, 0.019), role="texture")
            m.ball("chin-shadow", "neck", "black", (0.05, 1.572, 0), (0.036, 0.016, 0.036), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.074, 1.678, 0, 0.05, 0.068), (0.074, 1.708, 0, 0.05, 0.07)], exponent=3, role="texture")
    m.material = "hair"
    if scale == "500":
        m.ball("hair", "head", "black", (0.0, 1.745, 0), (0.1, 0.07, 0.088))
    else:
        m.ball("hair", "head", "black", (0.006, 1.752, 0), (0.1, 0.062, 0.084))
        m.ball("hair-nape", "head", "black", (-0.03, 1.69, 0), (0.062, 0.06, 0.078))
    for i, (tip, r) in enumerate(SPIKES[scale]):
        base = tuple(CROWN[j] + (tip[j] - CROWN[j]) * 0.45 for j in range(3))
        m.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    if scale == "50":
        material = {"stethoscope-l": "pvc-tubing", "stethoscope-r": "pvc-tubing", "chest-piece": "stainless-steel", "knee-fold-l": "cotton-chino", "knee-fold-r": "cotton-chino"}
        for id, bone, swatch, along, sections, e, role in strokes():
            k.solid(m, id, bone, swatch, along, sections, e, material=material.get(id, "lab-coat"), role=role)
        m.material = "pvc-tubing"
        for sfx, s in SIDES:
            m.cap(f"stethoscope-neck-{sfx}", "torso", "black", (-0.03, 1.585, 0.09 * s), (0.086, 1.568, 0.095 * s), 0.006, 0.006, role="detail")
    if scale == "100":
        k.solid(m, "stethoscope-l", "torso", "black", "y", ribbon(STETHOSCOPE_L, 0.005, 0.012), 2, material="pvc-tubing", role="detail")
