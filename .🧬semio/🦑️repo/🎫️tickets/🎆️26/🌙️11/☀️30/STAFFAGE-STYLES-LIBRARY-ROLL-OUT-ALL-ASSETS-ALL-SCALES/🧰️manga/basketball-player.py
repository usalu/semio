"""🏀️ Manga basketball player at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: short spot-black spikes over a white headband, a screentone jersey with a white 7, spot-black shorts with a white side stripe, bare white limbs with screentone shadow planes, black high-tops on a white sole and a screentone ball with black seams."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "basketball-player"
SCALES = ["50", "100", "200", "500"]
GROUND = 1.04657
HX, HY = -0.052, 1.818
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the basketball player: every vertex and every section typed in rest-pose metres above the soles or in the frame of its bone; nothing derived from the realistic shapes. Limbs, shorts, jersey, hands and ball are lofts on their own bones, so the dribble, the jump shot and every clip move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Basketballspielers gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose über den Sohlen oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Shorts, Trikot, Hände und Ball sind Lofts auf eigenen Knochen, das Dribbling, der Sprungwurf und jeder Clip bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga point guard: short spot-black spikes standing over a white headband, narrow eyes under heavy slanted brows, a nose that is a point, a 50 % screentone jersey with a spot-black shadow plane and a white 7, spot-black shorts with a white side stripe and a white rim towards the light, bare white arms and legs with a 20 % plane on the side away from the light, white socks with a black ring, black high-tops on a white sole and a 20 % screentone ball with three black seams.",
            "Ein Manga-Aufbauspieler: kurze schwarze Stacheln über einem weißen Stirnband, schmale Augen unter schweren schrägen Brauen, eine Nase als Punkt, ein Trikot in 50-%-Rasterfolie mit schwarzer Schattenfläche und weißer 7, schwarze Shorts mit weißem Seitenstreifen und weißem Saum zum Licht, nackte weiße Arme und Beine mit 20-%-Fläche auf der lichtabgewandten Seite, weiße Socken mit schwarzem Ring, schwarze Basketballschuhe auf weißer Sohle und ein Ball in 20-%-Rasterfolie mit drei schwarzen Nähten.",
        ),
        "proportions": text(
            "Standing height of 1.99 m, joints, limb lengths, shoe length and the 239 mm ball are the measured ones; the head is drawn slightly larger with a pointed chin, the spikes rise 2 cm above the crown.",
            "Standhöhe von 1,99 m, Gelenke, Gliedmaßenlängen, Schuhlänge und der Ball von 239 mm sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn, die Stacheln ragen 2 cm über den Scheitel.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the hand is a palm, a thumb and one finger wedge on the finger bone cut by three black finger lines; the ball is a faceted sphere whose seams are three thin discs; folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die Hand besteht aus Handfläche, Daumen und einem Fingerkeil auf dem Fingerknochen, den drei schwarze Fingerlinien teilen; der Ball ist eine facettierte Kugel, deren Nähte drei dünne Scheiben sind; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Finger joints and nails, laces, the curved side seams of the ball, the mesh of the jersey, knee caps and the lower eyelid.", "Fingergelenke und Nägel, Schnürsenkel, die geschwungenen Seitennähte des Balls, das Netzgewebe des Trikots, Kniescheiben und das Unterlid."),
    },
    "100": {
        "essence": text(
            "The manga player at 19 mm on paper: six big hair spikes over the white headband, the eye a black wedge with one glint, a nose point, 50 % jersey with a plain black shadow band and the white 7, black shorts with the white side stripe, white limbs with one 20 % band each, black shoes on a white sole, the 20 % ball with its black seams.",
            "Der Manga-Spieler mit 19 mm auf dem Papier: sechs große Haarstacheln über dem weißen Stirnband, das Auge ein schwarzer Keil mit einem Glanzpunkt, eine Nasenspitze, Trikot in 50 % mit glattem schwarzem Schattenband und weißer 7, schwarze Shorts mit weißem Seitenstreifen, weiße Gliedmaßen mit je einem 20-%-Band, schwarze Schuhe auf weißer Sohle, der Ball in 20 % mit seinen schwarzen Nähten.",
        ),
        "proportions": text("Height, joints, shoe and ball as measured; head and eye band as at 1:50.", "Höhe, Gelenke, Schuh und Ball wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the hand is a palm with a finger wedge and a thumb; one fold at the near knee.", "Zwei Schnitte je Gliedmaßen-Loft; die Hand ist eine Handfläche mit Fingerkeil und Daumen; eine Falte am nahen Knie."),
        "omitted": text("Mouth, brows, ears, finger lines, sock rings, collar, the stripe on the shoe and the shorts rim.", "Mund, Brauen, Ohren, Fingerlinien, Sockenringe, Kragen, der Streifen am Schuh und der Saum der Shorts."),
    },
    "200": {
        "essence": text(
            "The player at 9 mm: a black hair cap of four spikes over the white band, the eyes one black dash, a 50 % jersey with one black shadow plane, black shorts, thin-lined white limbs and hands, black wedge shoes and the 20 % ball with one black seam.",
            "Der Spieler mit 9 mm: schwarze Haarkappe aus vier Stacheln über dem weißen Band, die Augen ein schwarzer Balken, Trikot in 50 % mit einer schwarzen Schattenfläche, schwarze Shorts, dünn umrissene weiße Gliedmaßen und Hände, schwarze Keilschuhe und der Ball in 20 % mit einer schwarzen Naht.",
        ),
        "proportions": text("Height, joints, shoe and ball as measured; the bare limbs, face and hands take the thin detail pen so they stay open.", "Höhe, Gelenke, Schuh und Ball wie gemessen; die nackten Gliedmaßen, Gesicht und Hände erhalten die dünne Detailfeder, damit sie offen bleiben."),
        "simplified": text("Jersey from hem to collar is one loft; hand and fingers are one wedge on the hand bone; shoe and toe are one wedge each on their bone.", "Das Trikot ist vom Saum bis zum Kragen ein Loft; Hand und Finger sind ein Keil auf dem Handknochen; Schuh und Zehe sind je ein Keil auf ihrem Knochen."),
        "omitted": text("Nose, glints, the number, stripes, socks, soles, wristband, the shadow bands of the limbs and two of the three seams per view.", "Nase, Glanzpunkte, die Nummer, Streifen, Socken, Sohlen, Schweißband, die Schattenbänder der Gliedmaßen und zwei der drei Nähte je Ansicht."),
    },
    "500": {
        "essence": text(
            "The player as a sign of 4 mm: a black three-spike hair cap on a white face wedge, jersey and shorts as one spot-black mass, thin white limbs, black shoes and a white ball crossed by one black seam.",
            "Der Spieler als Zeichen von 4 mm: schwarze Haarkappe mit drei Stacheln auf weißem Gesichtskeil, Trikot und Shorts als eine flächenschwarze Masse, dünne weiße Gliedmaßen, schwarze Schuhe und ein weißer Ball mit einer schwarzen Naht.",
        ),
        "proportions": text("Height, shoulder width, reach of the hands and the ball as measured; limbs keep their true section.", "Höhe, Schulterbreite, Reichweite der Hände und der Ball wie gemessen; die Gliedmaßen behalten ihren wahren Querschnitt."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm; the jersey turns spot black and the ball white, because a screentone would be two dots wide.", "Ein Loft je Gliedmaßenabschnitt, die Hand ist mit dem Unterarm verschmolzen; das Trikot wird flächenschwarz und der Ball weiß, weil eine Rasterfolie zwei Punkte breit wäre."),
        "omitted": text("Every face detail, the headband, hands, neck, number, stripes, soles and all shadow planes.", "Jedes Gesichtsdetail, das Stirnband, Hände, Hals, Nummer, Streifen, Sohlen und alle Schattenflächen."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text("The drawing as a body: pointed face with inset black eyes, a spot-black hair cap with nine cones over a white headband ring, a boxy 50 % jersey with black corner bands and a proud white 7, black shorts with white stripe plates, white limbs with 20 % corner bands, hands of palm, thumb and a finger wedge sliced by three black sheets, black high-tops on white sole slabs and a 20 % sphere with three black seam discs.", "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen, schwarze Haarkappe mit neun Kegeln über einem weißen Stirnbandring, kantiges Trikot in 50 % mit schwarzen Eckbändern und vorstehender weißer 7, schwarze Shorts mit weißen Streifenplatten, weiße Gliedmaßen mit 20-%-Eckbändern, Hände aus Handfläche, Daumen und Fingerkeil mit drei schwarzen Trennscheiben, schwarze Basketballschuhe auf weißen Sohlenplatten und eine Kugel in 20 % mit drei schwarzen Nahtscheiben."),
        "proportions": text("All measures as drawn; shadow bands stand 2 to 6 mm proud, the seam discs 1.5 mm.", "Alle Maße wie gezeichnet; Schattenbänder stehen 2 bis 6 mm vor, die Nahtscheiben 1,5 mm."),
        "simplified": text("One loft per segment overlapping at the joints; hair spikes and folds are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Haarstacheln und Falten sind Kegel."),
        "omitted": text("Finger joints, laces, the curved side seams of the ball and knee caps.", "Fingergelenke, Schnürsenkel, die geschwungenen Seitennähte des Balls und Kniescheiben."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: hair cap with six cones over the headband ring, black wedge eyes with a glint, 50 % jersey with black corner bands and the white 7, black shorts with stripe plates, white limbs with 20 % bands, palm, finger wedge and thumb, black shoes on white soles, the 20 % ball with three seam discs.", "Die Zeichnung 1:100 als Körper: Haarkappe mit sechs Kegeln über dem Stirnbandring, schwarze Keilaugen mit Glanzpunkt, Trikot in 50 % mit schwarzen Eckbändern und weißer 7, schwarze Shorts mit Streifenplatten, weiße Gliedmaßen mit 20-%-Bändern, Handfläche, Fingerkeil und Daumen, schwarze Schuhe auf weißen Sohlen, der Ball in 20 % mit drei Nahtscheiben."),
        "proportions": text("All measures as drawn; bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft, four for the face.", "Zwei Schnitte je Gliedmaßen-Loft, vier für das Gesicht."),
        "omitted": text("Mouth, brows, ears, finger lines, sock rings and collar.", "Mund, Brauen, Ohren, Fingerlinien, Sockenringe und Kragen."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: hair ball with four cones over the headband ring, one black band across the face, one 50 % jersey loft with a black corner band, black shorts, white limbs and wedge hands, black wedge shoes and the 20 % ball with two seam discs.", "Die Zeichnung 1:200 als Körper: Haarkugel mit vier Kegeln über dem Stirnbandring, ein schwarzes Band quer über das Gesicht, ein Trikot-Loft in 50 % mit schwarzem Eckband, schwarze Shorts, weiße Gliedmaßen und Keilhände, schwarze Keilschuhe und der Ball in 20 % mit zwei Nahtscheiben."),
        "proportions": text("All measures as drawn; the jersey band stands 10 mm proud so it survives the ink hull.", "Alle Maße wie gezeichnet; das Trikotband steht 10 mm vor, damit es die Tuschehülle übersteht."),
        "simplified": text("Two sections per loft, three for face and jersey.", "Zwei Schnitte je Loft, drei für Gesicht und Trikot."),
        "omitted": text("Nose, glints, number, stripes, socks, soles and wristband.", "Nase, Glanzpunkte, Nummer, Streifen, Socken, Sohlen und Schweißband."),
    },
    "500": {
        "essence": text("The sign as a body of twenty solids: black hair ball with three cones on a white face loft, black jersey and shorts, white limbs, black shoes and a white sphere with one black seam disc; the ink hull is the shadow.", "Das Zeichen als Körper aus zwanzig Körpern: schwarze Haarkugel mit drei Kegeln auf weißem Gesichts-Loft, Trikot und Shorts schwarz, weiße Gliedmaßen, schwarze Schuhe und eine weiße Kugel mit einer schwarzen Nahtscheibe; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; limbs keep their true section.", "Alle Maße wie gezeichnet; die Gliedmaßen behalten ihren wahren Querschnitt."),
        "simplified": text("Two sections per loft, three for the face.", "Zwei Schnitte je Loft, drei für das Gesicht."),
        "omitted": text("Eyes, headband, neck, hands and every shadow plane.", "Augen, Stirnband, Hals, Hände und jede Schattenfläche."),
    },
}

SEVEN = [(-0.045, 1.57), (0.045, 1.57), (0.045, 1.545), (0.004, 1.42), (-0.026, 1.42), (0.012, 1.542), (-0.045, 1.542)]
BALL = [(-0.119, 0.012), (-0.108, 0.05), (-0.084, 0.084), (-0.046, 0.11), (0, 0.119), (0.046, 0.11), (0.084, 0.084), (0.108, 0.05), (0.119, 0.012)]


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def ball(k, swatch, z, seams, proud=0.0015, thick=0.005, role="body"):
    k.mat("ball-composite")
    k.ball("ball", "ball", swatch, k.W("ball", (0, 0, 0)), (0.119, 0.119, 0.119), role=role)
    k.limb("ball", "ball", swatch, [(u, 0, 0, r, r) for u, r in BALL], e=2, z=z, turn=False, d3=False, role=role)
    r = 0.119 + proud
    if "u" in seams:
        k.limb("seam-u", "ball", "black", [(-thick, 0, 0, r, r), (thick, 0, 0, r, r)], e=2, z=(z[0] + 0.02, None, z[2] + 0.02), turn=False, role="texture")
    if "w" in seams:
        k.limb("seam-w", "ball", "black", [(0, 0, -thick, r, r), (0, 0, thick, r, r)], e=2, z=(None, z[1] + 0.02, z[2] + 0.03), turn=False, role="texture")
    if "v" in seams:
        k.limb("seam-v", "ball", "black", [(0, -thick, 0, r, r), (0, thick, 0, r, r)], e=2, z=(z[0] + 0.03, z[1] + 0.03, None), turn=False, role="texture")


def fig50(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.098 * s
        k.mat("skin")
        thigh = [(0.0, 0.74, z, 0.082, 0.074), (0.004, 0.56, z, 0.064, 0.06)]
        shank = [(0.004, 0.6, z, 0.062, 0.057), (-0.01, 0.41, z, 0.064, 0.055), (0, 0.13, z, 0.04, 0.038)]
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "white", "y", thigh, z=(ze, 1.0, 0.7), region=f"leg-{sfx}")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "white", "y", shank, z=(ze + 0.01, 1.01, 0.69), region=f"leg-{sfx}")
        k.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "tone-light", "y", band(shank), e=8, z=(ze + 0.1, 1.1, None), role="texture")
        k.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "tone-light", "y", band(thigh), e=8, z=(ze + 0.1, 1.1, None), role="texture")
        k.cone(f"knee-line-{sfx}", f"shank-{sfx}", "black", (0.03, 0.6, z - 0.057 * s), (0.064, 0.54, z - 0.04 * s), 0.005, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "black", (0.066, 0.595, z - 0.04), (0.068, 0.565, z + 0.03), 0.005, z=(None, 1.15, None))
        k.cone(f"calf-line-{sfx}", f"shank-{sfx}", "black", (-0.07, 0.46, z - 0.05 * s), (-0.04, 0.3, z - 0.054 * s), 0.005, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.mat("leather-shoe")
        k.loft(f"sock-{sfx}", f"shank-{sfx}", "white", "y", [(0, 0.175, z, 0.048, 0.046), (0, 0.085, z, 0.047, 0.046)], z=(ze + 0.12, 1.12, None))
        k.loft(f"sock-ring-{sfx}", f"shank-{sfx}", "black", "y", [(0, 0.158, z, 0.05, 0.048), (0, 0.144, z, 0.05, 0.048)], z=(ze + 0.13, 1.13, None), role="texture")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.084, 0.056, z, 0.056, 0.042), (0.0, 0.066, z, 0.066, 0.05), (0.08, 0.05, z, 0.05, 0.055), (0.15, 0.04, z, 0.04, 0.057)], e=3, z=(ze + 0.2, 1.2, 0.5), region=f"shoe-{sfx}")
        k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", [(0.142, 0.04, z, 0.04, 0.057), (0.21, 0.032, z, 0.032, 0.05), (0.244, 0.022, z, 0.022, 0.034)], e=3, z=(ze + 0.21, 1.22, 0.51), region=f"shoe-{sfx}")
        k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.087, 0.011, z, 0.011, 0.044), (0.0, 0.011, z, 0.011, 0.052), (0.15, 0.011, z, 0.011, 0.059)], e=6, z=(ze + 0.25, 1.25, 0.49))
        k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.142, 0.011, z, 0.011, 0.059), (0.247, 0.011, z, 0.011, 0.036)], e=6, z=(ze + 0.26, 1.26, 0.495))
        k.cone(f"shoe-stripe-{sfx}", f"foot-{sfx}", "white", (-0.03, 0.085, z - 0.05 * s), (0.11, 0.036, z - 0.057 * s), 0.008, 0.002, z=(ze + 0.3 if near else None, None, None))
        k.mat("nylon-clothing")
        leg = [(0.0, 1.075, z + 0.004 * s, 0.106, 0.1), (0.002, 0.665, z + 0.008 * s, 0.1, 0.102)]
        k.loft(f"shorts-leg-{sfx}", f"thigh-{sfx}", "black", "y", leg, e=4, z=(ze + 0.5, 1.5, 0.9), region="shorts")
        k.loft(f"shorts-stripe-{sfx}", f"thigh-{sfx}", "white", "y", [(0.0, 1.075, z + 0.096 * s, 0.026, 0.012), (0.002, 0.665, z + 0.102 * s, 0.026, 0.012)], e=8, z=(ze + 0.6 if near else None, 1.6, None), role="texture")
        k.loft(f"shorts-rim-{sfx}", f"thigh-{sfx}", "white", "y", [(-0.094, 1.04, z + (0.004 - 0.086) * s if near else z - 0.082, 0.011, 0.011), (-0.088, 0.68, z + (0.008 - 0.088) * s if near else z - 0.08, 0.011, 0.011)], e=8, z=(ze + 0.6 if near else None, None, None), role="texture")
        z = 0.19 * s
        za = 6.0 if near else 0.5
        k.loft(f"shoulder-{sfx}", f"upper-arm-{sfx}", "tone-dark", "y", [(0, 1.642, z, 0.046, 0.042), (0, 1.6, z, 0.064, 0.059), (0, 1.52, z, 0.066, 0.059)], z=(za + 0.05, 4.65, 2.05), region="jersey")
        k.mat("skin")
        upper = [(0, 1.55, z, 0.058, 0.053), (0, 1.42, z, 0.06, 0.053), (0, 1.245, z, 0.046, 0.043)]
        fore = [(0, 1.28, z, 0.05, 0.046), (0, 1.18, z, 0.052, 0.046), (0, 0.975, z, 0.034, 0.032)]
        k.loft(f"upper-arm-{sfx}", f"upper-arm-{sfx}", "white", "y", upper, z=(za, 4.6, 1.4), region=f"arm-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"arm-{sfx}")
        k.loft(f"upper-arm-shade-{sfx}", f"upper-arm-{sfx}", "tone-light", "y", band(upper), e=8, z=(za + 0.02, 4.62, None), role="texture")
        k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-light", "y", band(fore), e=8, z=(za + 0.03, 6.02, None), role="texture")
        k.cone(f"elbow-line-{sfx}", f"forearm-{sfx}", "black", (-0.05, 1.27, z - 0.03 * s), (-0.02, 1.2, z - 0.047 * s), 0.004, z=(za + 0.15 if near else None, None, None), d3=False)
        zh = (za + 0.3, 6.2, 1.3)
        k.loft(f"palm-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.99, z, 0.03, 0.016), (0.002, 0.92, z, 0.046, 0.018), (0.0, 0.856, z, 0.044, 0.016)], e=4, z=zh, region=f"hand-{sfx}")
        k.limb(f"fingers-{sfx}", f"fingers-{sfx}", "white", [(-0.008, 0, -0.003, 0.012, 0.044), (0.045, 0, -0.003, 0.011, 0.042), (0.078, 0, -0.003, 0.007, 0.034)], e=4, z=tuple(v + 0.01 for v in zh), role="detail")
        for n, w in enumerate((-0.024, -0.003, 0.018)):
            k.limb(f"finger-line-{n + 1}-{sfx}", f"fingers-{sfx}", "black", [(0.006, 0, w, 0.0128, 0.0014), (0.07, 0, w, 0.0092, 0.0014)], e=8, z=tuple(v + 0.02 for v in zh), role="texture")
        k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.018, 0.962, z - 0.004 * s), (0.05, 0.866, z - 0.02 * s), 0.015, 0.009, z=tuple(v + 0.03 for v in zh), role="detail")
    k.mat("nylon-clothing")
    k.loft("wristband", "forearm-r", "black", "y", [(0, 1.035, -0.19, 0.041, 0.039), (0, 0.988, -0.19, 0.038, 0.036)], z=(6.2, 6.1, 1.25))
    k.loft("shorts", "pelvis", "black", "y", [(-0.02, 0.925, 0, 0.13, 0.185), (-0.02, 1.19, 0, 0.126, 0.18)], e=4, z=(3.6, 2.0, 1.0), region="shorts")
    k.loft("shorts-rim", "pelvis", "white", "y", [(-0.134, 0.94, -0.16, 0.012, 0.012), (-0.13, 1.1, -0.158, 0.012, 0.012)], e=8, z=(3.7, None, None), role="texture")
    hem = [(-0.008, 1.1, 0, 0.128, 0.182), (-0.006, 1.25, 0, 0.126, 0.18)]
    waist = [(-0.008, 1.16, 0, 0.126, 0.178), (0.014, 1.4, 0, 0.142, 0.18)]
    chest = [(0.014, 1.37, 0, 0.144, 0.19), (0.016, 1.55, 0, 0.146, 0.2), (0.0, 1.66, 0, 0.112, 0.16), (-0.012, 1.705, 0, 0.07, 0.1)]
    k.loft("jersey-hem", "pelvis", "tone-dark", "y", hem, e=4, z=(4.0, 4.0, 1.9), region="jersey")
    k.loft("jersey-waist", "torso", "tone-dark", "y", waist, e=4, z=(4.01, 4.01, 1.95), region="jersey")
    k.loft("jersey-chest", "chest", "tone-dark", "y", chest, e=4, z=(4.02, 4.02, 2.0), region="jersey")
    k.loft("jersey-hem-shade", "pelvis", "black", "y", band(hem), e=8, z=(4.1, 4.1, None), role="texture")
    k.loft("jersey-waist-shade", "torso", "black", "y", band(waist), e=8, z=(4.11, 4.11, None), role="texture")
    k.loft("jersey-chest-shade", "chest", "black", "y", band(chest[:3]), e=8, z=(4.12, 4.12, None), role="texture")
    k.loft("collar", "chest", "black", "y", [(-0.014, 1.69, 0, 0.076, 0.106), (-0.016, 1.708, 0, 0.07, 0.1)], e=4, z=(4.2, 4.2, 2.02), role="detail")
    k.cone("waist-fold", "torso", "black", (-0.11, 1.34, -0.181), (-0.02, 1.25, -0.183), 0.006, z=(4.3, None, None))
    k.cone("hem-fold", "pelvis", "black", (0.11, 1.2, -0.06), (0.118, 1.12, -0.13), 0.006, z=(None, 4.3, None))
    k.fr("seven", "chest", P(SEVEN), "white", role="texture", z=4.4)
    k.ext("seven", "chest", "white", "front", [(y, zz) for zz, y in SEVEN], 0.12, 0.164, role="texture")
    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.03, 1.68, 0, 0.058, 0.056), (-0.046, 1.81, 0, 0.054, 0.052)], e=2.5, z=(3.8, 3.8, None), region="face-skin")
    k.el("chin-shadow", "neck", P(at([(-0.02, -0.07), (0.058, -0.094), (0.04, -0.124), (-0.012, -0.108)], HX, HY)), "black", role="texture", z=4.4)
    k.fr("chin-shadow", "neck", G(at([(-0.05, -0.07), (0, -0.1), (0.05, -0.07), (0.05, -0.118), (0, -0.132, "s"), (-0.034, -0.108)], 0, HY)), "black", role="texture", z=3.85)
    k.ball("chin-shadow", "neck", "black", (HX + 0.026, HY - 0.09, 0), (0.04, 0.018, 0.045), role="texture")
    head50(k)
    ball(k, "tone-light", (7.0, 6.5, 1.1), "uvw")


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    p = lambda pts: at(pts, HX, 0)
    k.el("face", "head", G(e([(0.07, -0.098), (0.0, -0.074), (-0.028, -0.04), (-0.07, 0.03, "s"), (-0.06, 0.1, "s"), (0.0, 0.13, "s"), (0.088, 0.112, "s"), (0.106, 0.068), (0.108, 0.05), (0.13, 0.014), (0.111, 0.004), (0.114, -0.016), (0.105, -0.026), (0.109, -0.042), (0.1, -0.076, "s")])), "white", z=5, region="face-skin")
    k.el("mouth", "head", K(e([(0.08, -0.037), (0.096, -0.04), (0.107, -0.034)]), 0.005, peak=0.7), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.056, 0.048), (0.082, 0.052), (0.108, 0.038)]), 0.012, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.09, HY + 0.028, 0.0105, 0.016), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.087, HY + 0.034, 0.004, 0.005), "white", role="texture", z=5.3)
    k.el("brow", "head", K(e([(0.058, 0.072), (0.09, 0.07), (0.113, 0.054)]), 0.009, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.016, 0.046), (0.002, 0.056, "s"), (0.012, 0.034, "s"), (0.002, 0.004), (-0.014, 0.014)])), "white", role="detail", z=5.7)
    k.el("hair-nape", "head", P(e([(-0.094, 0.082), (-0.1, 0.03), (-0.072, 0.038), (-0.076, -0.018), (-0.046, 0.002), (-0.036, -0.036), (-0.018, 0.02), (-0.022, 0.06), (0.0, 0.066), (0.018, 0.04), (0.03, 0.086)])), "black", z=5.5, region="hair")
    k.el("hair", "head", P(e([(0.098, 0.114), (0.112, 0.152), (0.082, 0.142), (0.072, 0.18), (0.042, 0.158), (0.02, 0.188), (-0.01, 0.162), (-0.04, 0.182), (-0.056, 0.152), (-0.092, 0.16), (-0.088, 0.11)])), "black", z=5.5, region="hair")
    k.el("hair-glint", "head", K(e([(-0.04, 0.136), (0.0, 0.15), (0.05, 0.136)]), 0.01, peak=0.5), "white", role="texture", z=5.6)

    k.fr("face", "head", G(f([(0, -0.1), (0.052, -0.068), (0.08, -0.01, "s"), (0.086, 0.06, "s"), (0.07, 0.12, "s"), (0, 0.14, "s"), (-0.07, 0.12, "s"), (-0.086, 0.06, "s"), (-0.08, -0.01, "s"), (-0.052, -0.068)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(f([(0.0, 0.004), (0.01, -0.018), (-0.002, -0.014)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.022, -0.05), (0, -0.054), (0.024, -0.047)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.082, 0.046), (s * 0.1, 0.052, "s"), (s * 0.104, 0.02, "s"), (s * 0.086, -0.004)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.072, 0.044), (s * 0.044, 0.05), (s * 0.016, 0.034)]), 0.012, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.042, HY + 0.026, 0.0125, 0.017), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.004, HY + 0.032, 0.005, 0.0055), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K(f([(s * 0.078, 0.07), (s * 0.044, 0.07), (s * 0.014, 0.05)]), 0.009, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"sideburn-{sfx}", "head", P(f([(s * 0.086, 0.09), (s * 0.09, 0.02), (s * 0.072, 0.052)])), "black", z=5.5, region="hair")
    k.fr("hair", "head", P(f([(-0.088, 0.114), (-0.098, 0.15), (-0.07, 0.142), (-0.06, 0.178), (-0.036, 0.156), (-0.02, 0.188), (0.0, 0.16), (0.022, 0.19), (0.04, 0.158), (0.062, 0.178), (0.07, 0.144), (0.098, 0.15), (0.088, 0.114)])), "black", z=5.5, region="hair")

    k.pl("face", "head", G(p([(0.04, -0.078), (0.1, -0.05, "s"), (0.112, -0.014), (0.13, 0), (0.112, 0.014), (0.1, 0.05, "s"), (0.04, 0.078)])), "white", z=3, region="face-skin")
    k.pl("hair", "head", P(p([(0.086, 0), (0.05, 0.022), (0.07, 0.056), (0.03, 0.05), (0.02, 0.082), (-0.01, 0.05), (-0.045, 0.07), (-0.05, 0.03), (-0.086, 0.03), (-0.06, 0), (-0.086, -0.03), (-0.05, -0.03), (-0.045, -0.07), (-0.01, -0.05), (0.02, -0.082), (0.03, -0.05), (0.07, -0.056), (0.05, -0.022)])), "black", z=3.5, region="hair")

    k.mat("nylon-clothing")
    k.loft("headband", "head", "white", "y", [(HX + 0.004, HY + 0.086, 0, 0.1, 0.092), (HX + 0.004, HY + 0.118, 0, 0.1, 0.092)], e=2.5, z=(5.4, 5.4, 3.4))
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.064, HY - 0.096, 0, 0.02, 0.015), (HX + 0.046, HY - 0.068, 0, 0.052, 0.052), (HX + 0.012, HY - 0.01, 0, 0.094, 0.08), (HX + 0.004, HY + 0.06, 0, 0.094, 0.086), (HX - 0.002, HY + 0.125, 0, 0.07, 0.068)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.1, HY + 0.018, 0), (HX + 0.13, HY + 0.014, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.096, HY - 0.05, 0), (0.007, 0.003, 0.022), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX - 0.004, HY + 0.028, 0.088 * s), (0.015, 0.027, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.096, HY + 0.027, 0.042 * s), (0.008, 0.017, 0.0125), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.1025, HY + 0.033, 0.042 * s - 0.004), (0.004, 0.0055, 0.005), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.096, HY + 0.045, 0.044 * s), (0.011, 0.006, 0.03), rot=[("y", -22 * s), ("x", 14 * s)], role="texture")
        k.cap(f"brow-{sfx}", "head", "black", (HX + 0.104, HY + 0.052, 0.014 * s), (HX + 0.09, HY + 0.07, 0.076 * s), 0.005, 0.002, role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (HX - 0.004, HY + 0.125, 0), (0.092, 0.04, 0.086))
    k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.035, 0), (0.05, 0.058, 0.08))
    for i, tip in enumerate([(0.112, 0.152, 0.0), (0.072, 0.18, 0.04), (0.072, 0.178, -0.04), (0.02, 0.19, 0.0), (-0.02, 0.188, 0.06), (-0.02, 0.188, -0.06), (-0.04, 0.182, 0.0), (-0.092, 0.16, 0.03), (-0.092, 0.16, -0.03), (0.0, 0.15, 0.098), (0.0, 0.15, -0.098)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX + tip[0] * 0.55, HY + 0.12, tip[2] * 0.6), (HX + tip[0], HY + tip[1], tip[2]), 0.028, 0)


def fig100(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.098 * s
        k.mat("skin")
        thigh = [(0.0, 0.74, z, 0.082, 0.074), (0.004, 0.56, z, 0.064, 0.06)]
        shank = [(0.002, 0.6, z, 0.064, 0.057), (0, 0.13, z, 0.042, 0.04)]
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "white", "y", thigh, z=(ze, 1.0, 0.7), region=f"leg-{sfx}")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "white", "y", shank, z=(ze + 0.01, 1.01, 0.69), region=f"leg-{sfx}")
        k.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "tone-light", "y", shade(shank, 0.56, 0.42), e=8, z=(ze + 0.1, 1.1, None), role="texture")
        k.mat("leather-shoe")
        k.loft(f"sock-{sfx}", f"shank-{sfx}", "white", "y", [(0, 0.175, z, 0.05, 0.048), (0, 0.085, z, 0.049, 0.048)], z=(ze + 0.12, 1.12, None))
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.084, 0.056, z, 0.056, 0.044), (0.0, 0.066, z, 0.066, 0.052), (0.15, 0.04, z, 0.04, 0.057)], e=3, z=(ze + 0.2, 1.2, 0.5), region=f"shoe-{sfx}")
        k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", [(0.142, 0.04, z, 0.04, 0.057), (0.244, 0.024, z, 0.024, 0.036)], e=3, z=(ze + 0.21, 1.22, 0.51), region=f"shoe-{sfx}")
        k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.087, 0.013, z, 0.013, 0.046), (0.15, 0.013, z, 0.013, 0.059)], e=6, z=(ze + 0.25, 1.25, 0.49))
        k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.142, 0.013, z, 0.013, 0.059), (0.247, 0.013, z, 0.013, 0.038)], e=6, z=(ze + 0.26, 1.26, 0.495))
        k.mat("nylon-clothing")
        k.loft(f"shorts-leg-{sfx}", f"thigh-{sfx}", "black", "y", [(0.0, 1.075, z + 0.004 * s, 0.106, 0.1), (0.002, 0.665, z + 0.008 * s, 0.1, 0.102)], e=4, z=(ze + 0.5, 1.5, 0.9), region="shorts")
        k.loft(f"shorts-stripe-{sfx}", f"thigh-{sfx}", "white", "y", [(0.0, 1.075, z + 0.094 * s, 0.03, 0.014), (0.002, 0.665, z + 0.1 * s, 0.03, 0.014)], e=8, z=(ze + 0.6 if near else None, 1.6, None), role="texture")
        z = 0.19 * s
        za = 6.0 if near else 0.5
        k.loft(f"shoulder-{sfx}", f"upper-arm-{sfx}", "tone-dark", "y", [(0, 1.642, z, 0.046, 0.042), (0, 1.6, z, 0.064, 0.059), (0, 1.52, z, 0.066, 0.059)], z=(za + 0.05, 4.65, 2.05), region="jersey")
        k.mat("skin")
        upper = [(0, 1.55, z, 0.06, 0.053), (0, 1.245, z, 0.047, 0.044)]
        fore = [(0, 1.28, z, 0.052, 0.046), (0, 0.975, z, 0.036, 0.034)]
        k.loft(f"upper-arm-{sfx}", f"upper-arm-{sfx}", "white", "y", upper, z=(za, 4.6, 1.4), region=f"arm-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"arm-{sfx}")
        k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-light", "y", shade(fore, 0.56, 0.42), e=8, z=(za + 0.03, 6.02, None), role="texture")
        zh = (za + 0.3, 6.2, 1.3)
        k.loft(f"palm-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.99, z, 0.032, 0.018), (0.002, 0.92, z, 0.047, 0.02), (0.0, 0.856, z, 0.045, 0.018)], e=4, z=zh, region=f"hand-{sfx}")
        k.limb(f"fingers-{sfx}", f"fingers-{sfx}", "white", [(-0.008, 0, -0.003, 0.014, 0.045), (0.078, 0, -0.003, 0.009, 0.036)], e=4, z=tuple(v + 0.01 for v in zh), role="detail")
        k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.018, 0.962, z - 0.004 * s), (0.05, 0.866, z - 0.02 * s), 0.016, 0.01, z=tuple(v + 0.03 for v in zh), role="detail")
    k.cone("knee-fold-r", "shank-r", "black", (0.03, 0.6, -0.156), (0.066, 0.53, -0.14), 0.008, z=(3.15, None, None))
    k.mat("nylon-clothing")
    k.loft("wristband", "forearm-r", "black", "y", [(0, 1.04, -0.19, 0.043, 0.041), (0, 0.988, -0.19, 0.04, 0.038)], z=(6.2, 6.1, 1.25))
    k.loft("shorts", "pelvis", "black", "y", [(-0.02, 0.925, 0, 0.13, 0.185), (-0.02, 1.19, 0, 0.126, 0.18)], e=4, z=(3.6, 2.0, 1.0), region="shorts")
    hem = [(-0.008, 1.1, 0, 0.128, 0.182), (-0.006, 1.25, 0, 0.126, 0.18)]
    waist = [(-0.008, 1.16, 0, 0.126, 0.178), (0.014, 1.4, 0, 0.142, 0.18)]
    chest = [(0.014, 1.37, 0, 0.144, 0.19), (0.016, 1.55, 0, 0.146, 0.2), (0.0, 1.66, 0, 0.112, 0.16), (-0.012, 1.705, 0, 0.07, 0.1)]
    k.loft("jersey-hem", "pelvis", "tone-dark", "y", hem, e=4, z=(4.0, 4.0, 1.9), region="jersey")
    k.loft("jersey-waist", "torso", "tone-dark", "y", waist, e=4, z=(4.01, 4.01, 1.95), region="jersey")
    k.loft("jersey-chest", "chest", "tone-dark", "y", chest, e=4, z=(4.02, 4.02, 2.0), region="jersey")
    k.loft("jersey-waist-shade", "torso", "black", "y", shade(waist, 0.56, 0.42), e=8, z=(4.11, 4.11, None), role="texture")
    k.loft("jersey-chest-shade", "chest", "black", "y", shade(chest[:3], 0.56, 0.42), e=8, z=(4.12, 4.12, None), role="texture")
    k.fr("seven", "chest", P(SEVEN), "white", role="texture", z=4.4)
    k.ext("seven", "chest", "white", "front", [(y, zz) for zz, y in SEVEN], 0.12, 0.166, role="texture")
    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.03, 1.68, 0, 0.058, 0.056), (-0.046, 1.81, 0, 0.054, 0.052)], e=2.5, z=(3.8, 3.8, None), region="face-skin")
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    p = lambda pts: at(pts, HX, 0)
    k.el("face", "head", P(e([(0.07, -0.098), (0.0, -0.074), (-0.028, -0.04), (-0.07, 0.03), (-0.06, 0.1), (0.0, 0.13), (0.09, 0.11), (0.108, 0.05), (0.13, 0.014), (0.11, 0.0), (0.106, -0.05)])), "white", z=5, region="face-skin")
    k.el("eye", "head", P(e([(0.054, 0.06), (0.112, 0.048), (0.1, 0.014), (0.076, 0.016)])), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.086, HY + 0.036, 0.006, 0.006), "white", role="texture", z=5.3)
    k.el("hair-nape", "head", P(e([(-0.094, 0.082), (-0.1, 0.03), (-0.07, 0.04), (-0.07, -0.03), (-0.03, 0.0), (0.0, 0.066), (0.03, 0.086)])), "black", z=5.5, region="hair")
    k.el("hair", "head", P(e([(0.098, 0.114), (0.114, 0.154), (0.07, 0.146), (0.05, 0.186), (0.01, 0.16), (-0.03, 0.188), (-0.05, 0.152), (-0.094, 0.16), (-0.088, 0.11)])), "black", z=5.5, region="hair")
    k.fr("face", "head", P(f([(0, -0.1), (0.052, -0.068), (0.082, -0.01), (0.086, 0.06), (0.07, 0.12), (-0.07, 0.12), (-0.086, 0.06), (-0.082, -0.01), (-0.052, -0.068)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(f([(0.0, 0.006), (0.012, -0.02), (-0.003, -0.014)])), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"eye-{sfx}", "head", P(f([(s * 0.078, 0.06), (s * 0.014, 0.044), (s * 0.026, 0.01), (s * 0.058, 0.012)])), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.006, HY + 0.036, 0.006, 0.006), "white", role="texture", z=5.3)
    k.fr("hair", "head", P(f([(-0.09, 0.03), (-0.088, 0.114), (-0.1, 0.152), (-0.064, 0.146), (-0.04, 0.186), (0.0, 0.158), (0.04, 0.188), (0.064, 0.146), (0.1, 0.152), (0.088, 0.114), (0.09, 0.03), (0.074, 0.084), (-0.074, 0.084)])), "black", z=5.35, region="hair")
    k.pl("face", "head", P(p([(0.04, -0.078), (0.1, -0.05), (0.13, 0), (0.1, 0.05), (0.04, 0.078)])), "white", z=3, region="face-skin")
    k.pl("hair", "head", P(p([(0.088, 0), (0.05, 0.03), (0.06, 0.07), (0.01, 0.06), (-0.03, 0.082), (-0.05, 0.036), (-0.088, 0), (-0.05, -0.036), (-0.03, -0.082), (0.01, -0.06), (0.06, -0.07), (0.05, -0.03)])), "black", z=3.5, region="hair")
    k.mat("nylon-clothing")
    k.loft("headband", "head", "white", "y", [(HX + 0.004, HY + 0.084, 0, 0.1, 0.092), (HX + 0.004, HY + 0.12, 0, 0.1, 0.092)], e=2.5, z=(5.4, 5.4, 3.4))
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.064, HY - 0.096, 0, 0.02, 0.015), (HX + 0.03, HY - 0.04, 0, 0.076, 0.07), (HX + 0.004, HY + 0.06, 0, 0.094, 0.086), (HX - 0.002, HY + 0.125, 0, 0.07, 0.068)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.098, HY + 0.02, 0), (HX + 0.13, HY + 0.014, 0), 0.015, 0, role="detail")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"eye-{sfx}", "head", "black", (HX + 0.094, HY + 0.036, 0.044 * s), (0.009, 0.022, 0.032), rot=[("y", -22 * s), ("x", 12 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.102, HY + 0.037, 0.042 * s - 0.006), (0.005, 0.006, 0.006), role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (HX - 0.004, HY + 0.125, 0), (0.092, 0.04, 0.086))
    k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.035, 0), (0.05, 0.058, 0.08))
    for i, tip in enumerate([(0.114, 0.154, 0.0), (0.05, 0.186, 0.04), (0.05, 0.186, -0.04), (-0.03, 0.188, 0.0), (-0.094, 0.16, 0.0), (0.0, 0.152, 0.1), (0.0, 0.152, -0.1)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX + tip[0] * 0.5, HY + 0.12, tip[2] * 0.55), (HX + tip[0], HY + tip[1], tip[2]), 0.036, 0)
    ball(k, "tone-light", (7.0, 6.5, 1.1), "uvw", proud=0.004, thick=0.008)


def fig200(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.098 * s
        k.mat("skin")
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "white", "y", [(0.0, 0.74, z, 0.082, 0.074), (0.004, 0.56, z, 0.066, 0.062)], z=(ze, 1.0, 0.7), region=f"leg-{sfx}", role="detail")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "white", "y", [(0.002, 0.6, z, 0.064, 0.058), (0, 0.09, z, 0.046, 0.044)], z=(ze + 0.01, 1.01, 0.69), region=f"leg-{sfx}", role="detail")
        k.mat("leather-shoe")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.086, 0.05, z, 0.05, 0.046), (0.0, 0.064, z, 0.064, 0.054), (0.15, 0.036, z, 0.036, 0.058)], e=3, z=(ze + 0.2, 1.2, 0.5))
        k.loft(f"toe-{sfx}", f"toe-{sfx}", "black", "x", [(0.142, 0.036, z, 0.036, 0.058), (0.246, 0.022, z, 0.022, 0.04)], e=3, z=(ze + 0.21, 1.22, 0.51))
        k.mat("nylon-clothing")
        k.loft(f"shorts-leg-{sfx}", f"thigh-{sfx}", "black", "y", [(0.0, 1.075, z + 0.004 * s, 0.106, 0.1), (0.002, 0.665, z + 0.008 * s, 0.1, 0.102)], e=4, z=(ze + 0.5, 1.5, 0.9), region="shorts")
        z = 0.19 * s
        za = 6.0 if near else 0.5
        k.mat("skin")
        k.loft(f"upper-arm-{sfx}", f"upper-arm-{sfx}", "white", "y", [(0, 1.63, z, 0.06, 0.056), (0, 1.245, z, 0.048, 0.045)], z=(za, 4.6, 1.4), region=f"arm-{sfx}", role="detail")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", [(0, 1.28, z, 0.052, 0.047), (0, 0.975, z, 0.038, 0.036)], z=(za + 0.01, 6.0, 1.2), region=f"arm-{sfx}", role="detail")
        k.loft(f"hand-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.99, z, 0.034, 0.024), (0.002, 0.91, z, 0.048, 0.026), (0.0, 0.8, z - 0.03 * s, 0.036, 0.022)], e=4, z=(za + 0.3, 6.2, 1.3), role="detail")
    k.mat("nylon-clothing")
    k.loft("shorts", "pelvis", "black", "y", [(-0.02, 0.925, 0, 0.13, 0.185), (-0.02, 1.19, 0, 0.126, 0.18)], e=4, z=(3.6, 2.0, 1.0), region="shorts")
    jersey = [(-0.008, 1.1, 0, 0.128, 0.182), (0.016, 1.55, 0, 0.146, 0.2), (-0.004, 1.7, 0, 0.09, 0.13)]
    k.loft("jersey", "chest", "tone-dark", "y", jersey, e=4, z=(4.02, 4.02, 2.0))
    k.loft("jersey-shade", "chest", "black", "y", shade(jersey[:2], 0.55, 0.45), e=8, z=(4.12, 4.12, None), role="texture")
    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.03, 1.68, 0, 0.058, 0.056), (-0.046, 1.81, 0, 0.054, 0.052)], e=2.5, z=(3.8, 3.8, None), region="face-skin", role="detail")
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    p = lambda pts: at(pts, HX, 0)
    k.el("face", "head", P(e([(0.07, -0.098), (-0.02, -0.06), (-0.07, 0.03), (-0.06, 0.1), (0.09, 0.11), (0.11, 0.04), (0.13, 0.014), (0.106, -0.04)])), "white", z=5, region="face-skin", role="detail")
    k.el("eye", "head", P(e([(0.05, 0.056), (0.112, 0.056), (0.114, 0.022), (0.06, 0.022)])), "black", role="texture", z=5.2)
    k.el("hair", "head", P(e([(0.1, 0.12), (0.114, 0.16), (0.05, 0.19), (0.0, 0.164), (-0.05, 0.19), (-0.1, 0.16), (-0.1, 0.03), (-0.07, -0.03), (-0.03, 0.06), (0.03, 0.12)])), "black", z=5.5, region="hair")
    k.fr("face", "head", P(f([(0, -0.1), (0.056, -0.066), (0.086, 0.03), (0.072, 0.12), (-0.072, 0.12), (-0.086, 0.03), (-0.056, -0.066)])), "white", z=5, region="face-skin", role="detail")
    k.fr("eye", "head", P(f([(-0.076, 0.056), (0.076, 0.056), (0.072, 0.02), (0.02, 0.02), (0, 0.036), (-0.02, 0.02), (-0.072, 0.02)])), "black", role="texture", z=5.2)
    k.fr("hair", "head", P(f([(-0.092, 0.04), (-0.09, 0.12), (-0.1, 0.156), (-0.05, 0.19), (0.0, 0.162), (0.05, 0.19), (0.1, 0.156), (0.09, 0.12), (0.092, 0.04), (0.074, 0.088), (-0.074, 0.088)])), "black", z=5.35, region="hair")
    k.pl("face", "head", P(p([(0.04, -0.078), (0.104, -0.05), (0.13, 0), (0.104, 0.05), (0.04, 0.078)])), "white", z=3, region="face-skin", role="detail")
    k.pl("hair", "head", P(p([(0.09, 0), (0.05, 0.07), (-0.03, 0.084), (-0.09, 0.03), (-0.09, -0.03), (-0.03, -0.084), (0.05, -0.07)])), "black", z=3.5, region="hair")
    k.mat("nylon-clothing")
    k.loft("headband", "head", "white", "y", [(HX + 0.004, HY + 0.082, 0, 0.102, 0.094), (HX + 0.004, HY + 0.124, 0, 0.102, 0.094)], e=2.5, z=(5.4, 5.4, 3.4), role="detail")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.06, HY - 0.094, 0, 0.024, 0.02), (HX + 0.012, HY + 0.01, 0, 0.098, 0.086), (HX - 0.002, HY + 0.125, 0, 0.07, 0.068)], e=2.3, z=None)
    k.box("eye", "head", "black", (HX + 0.092, HY + 0.04, 0), (0.03, 0.034, 0.15), role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (HX - 0.004, HY + 0.125, 0), (0.094, 0.044, 0.088))
    k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.035, 0), (0.05, 0.058, 0.08))
    for i, tip in enumerate([(0.114, 0.16, 0.0), (0.05, 0.19, 0.0), (-0.05, 0.19, 0.0), (-0.1, 0.16, 0.0)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX + tip[0] * 0.4, HY + 0.12, 0), (HX + tip[0], HY + tip[1], tip[2]), 0.05, 0)
    k.mat("ball-composite")
    ball(k, "tone-light", (7.0, 6.5, 1.1), "vw", proud=0.008, thick=0.014)
    k.limb("seam-u", "ball", "black", [(-0.014, 0, 0, 0.127, 0.127), (0.014, 0, 0, 0.127, 0.127)], e=2, z=(None, None, 1.12), turn=False, role="texture", d3=False)


def fig500(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.098 * s
        k.mat("skin")
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "white", "y", [(0.0, 0.76, z, 0.084, 0.076), (0.004, 0.56, z, 0.07, 0.066)], z=(ze, 1.0, None), role="detail")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "white", "y", [(0.002, 0.6, z, 0.068, 0.064), (0, 0.08, z, 0.054, 0.052)], z=(ze + 0.01, 1.01, None), role="detail")
        k.mat("leather-shoe")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.086, 0.05, z, 0.05, 0.05), (0.15, 0.04, z, 0.04, 0.058)], e=3, z=(ze + 0.2, 1.2, 0.5))
        k.loft(f"toe-{sfx}", f"toe-{sfx}", "black", "x", [(0.14, 0.04, z, 0.04, 0.058), (0.246, 0.03, z, 0.03, 0.044)], e=3, z=(ze + 0.21, 1.22, 0.51))
        k.mat("nylon-clothing")
        k.loft(f"shorts-leg-{sfx}", f"thigh-{sfx}", "black", "y", [(0.0, 1.075, z + 0.004 * s, 0.106, 0.1), (0.002, 0.665, z + 0.008 * s, 0.1, 0.102)], e=4, z=(ze + 0.5, 1.5, 0.9))
        z = 0.19 * s
        za = 6.0 if near else 0.5
        k.mat("skin")
        k.loft(f"upper-arm-{sfx}", f"upper-arm-{sfx}", "white", "y", [(0, 1.63, z, 0.06, 0.058), (0, 1.245, z, 0.052, 0.05)], z=(za, 4.6, 1.4), role="detail")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", [(0, 1.28, z, 0.054, 0.05), (0, 0.9, z, 0.046, 0.04)], z=(za + 0.01, 6.0, 1.2), role="detail")
    k.mat("nylon-clothing")
    k.loft("jersey", "chest", "black", "y", [(-0.016, 0.925, 0, 0.134, 0.185), (0.016, 1.55, 0, 0.146, 0.2), (-0.004, 1.7, 0, 0.09, 0.13)], e=4, z=(4.02, 4.02, 2.0))
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    p = lambda pts: at(pts, HX, 0)
    k.el("face", "head", P(e([(0.07, -0.1), (-0.04, -0.06), (-0.06, 0.09), (0.1, 0.09), (0.13, 0.014)])), "white", z=5, role="detail")
    k.el("hair", "head", P(e([(0.108, 0.07), (0.116, 0.16), (0.03, 0.19), (-0.06, 0.186), (-0.104, 0.15), (-0.1, 0.02), (-0.06, -0.03), (-0.03, 0.07)])), "black", z=5.5)
    k.fr("face", "head", P(f([(0, -0.1), (0.07, -0.05), (0.086, 0.09), (-0.086, 0.09), (-0.07, -0.05)])), "white", z=5, role="detail")
    k.fr("hair", "head", P(f([(-0.1, 0.0), (-0.1, 0.15), (-0.05, 0.186), (0, 0.16), (0.05, 0.186), (0.1, 0.15), (0.1, 0.0), (0.07, 0.07), (-0.07, 0.07)])), "black", z=5.5)
    k.pl("face", "head", P(p([(0.04, -0.08), (0.13, 0), (0.04, 0.08)])), "white", z=3, role="detail")
    k.pl("hair", "head", P(p([(0.092, 0.0), (0.05, 0.09), (-0.06, 0.086), (-0.1, 0.0), (-0.06, -0.086), (0.05, -0.09)])), "black", z=3.5)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.056, HY - 0.094, 0, 0.03, 0.03), (HX + 0.016, HY + 0.0, 0, 0.1, 0.086), (HX + 0.0, HY + 0.1, 0, 0.07, 0.07)], e=2.5, z=None)
    k.mat("hair")
    k.ball("hair", "head", "black", (HX - 0.008, HY + 0.1, 0), (0.096, 0.07, 0.096))
    k.cap("hair-spike-1", "head", "black", (HX + 0.04, HY + 0.12, 0), (HX + 0.114, HY + 0.158, 0), 0.06, 0)
    k.cap("hair-spike-2", "head", "black", (HX + 0.0, HY + 0.12, 0), (HX + 0.0, HY + 0.19, 0), 0.07, 0)
    k.cap("hair-spike-3", "head", "black", (HX - 0.04, HY + 0.1, 0), (HX - 0.07, HY - 0.03, 0), 0.06, 0)
    ball(k, "white", (7.0, 6.5, 1.1), "v", proud=0.02, thick=0.03, role="detail")
    k.limb("seam-u", "ball", "black", [(-0.03, 0, 0, 0.139, 0.139), (0.03, 0, 0, 0.139, 0.139)], e=2, z=(None, None, 1.12), turn=False, role="texture", d3=False)


def figure(k, scale):
    {"50": fig50, "100": fig100, "200": fig200, "500": fig500}[scale](k)


draw = lambda a, scale: figure(Kit(SLUG, grounded(a, GROUND), None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, grounded(m, GROUND)), scale)
