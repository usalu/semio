"""💼️ Manga office worker carrying a laptop at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: side-parted spiky spot-black hair, calm large eyes, a white scarf with two black stripes, a knee-length overcoat in 50 % screentone with spot-black shadow planes, black pressed trousers with a white rim and a white sock, black shoes on white soles and a closed white laptop standing on the level near forearm."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "office-worker-carrying-laptop"
SCALES = ["50", "100", "200", "500"]
HX, HY = 0.014, 1.715
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the office worker: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Coat, skirt halves, limbs, hands and the laptop on its own bone are lofts, so standing and walking move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Büroangestellten gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Mantel, Schoßhälften, Gliedmaßen, Hände und der Laptop auf eigenem Knochen sind Lofts, Stehen und Gehen bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga salaryman on his way to the office: side-parted spot-black hair of sharp spikes with a fringe over the brow, calm large eyes under straight brows, a white scarf with two black stripes, a knee-length overcoat in 50 % screentone with spot-black shadow planes on the sides away from the upper-left light, black pressed trousers with a white rim and crease, a white sock, black shoes on white soles, and a closed white laptop with a 20 % plane and a black logo standing on the level near forearm, the hand curled round its front edge.",
            "Ein Manga-Angestellter auf dem Weg ins Büro: seitlich gescheiteltes flächenschwarzes Haar aus scharfen Stacheln mit Pony über der Braue, ruhige große Augen unter geraden Brauen, weißer Schal mit zwei schwarzen Streifen, knielanger Mantel in 50-%-Rasterfolie mit schwarzen Schattenflächen auf den dem Licht oben links abgewandten Seiten, schwarze Bügelfaltenhose mit weißem Saum und Falte, weiße Socke, schwarze Schuhe auf weißen Sohlen und ein zugeklappter weißer Laptop mit 20-%-Fläche und schwarzem Logo auf dem waagerechten nahen Unterarm, die Hand um seine Vorderkante gelegt.",
        ),
        "proportions": text(
            "Standing height of 1.85 m, joints, limb lengths, coat length and the laptop of 357 by 245 by 22 mm are the measured ones; the eye band lies at 45 % of the face height, the hair mass is 12 % larger than the skull and the chin is pointed.",
            "Standhöhe von 1,85 m, Gelenke, Gliedmaßenlängen, Mantellänge und der Laptop von 357 mal 245 mal 22 mm sind die gemessenen; das Augenband liegt auf 45 % der Gesichtshöhe, die Haarmasse ist 12 % größer als der Schädel und das Kinn spitz.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the coat is a chest, a waist, two skirt halves on the thighs and a centre panel; each hand is a palm, one curled finger wedge and a thumb; lapels, front edge, pockets and folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; der Mantel besteht aus Brust, Taille, zwei Schoßhälften auf den Oberschenkeln und einer Mittelbahn; jede Hand ist ein Handteller, ein gekrümmter Fingerkeil und ein Daumen; Revers, Vorderkante, Taschen und Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, the wool hatching of the realistic coat, shoulder and side seams, the back vent, laces and the shirt under the scarf.", "Einzelne Finger, die Wollschraffur des realistischen Mantels, Schulter- und Seitennähte, der Rückenschlitz, Schnürsenkel und das Hemd unter dem Schal."),
    },
    "100": {
        "essence": text(
            "The salaryman at 18 mm on paper: eight big hair spikes with one white highlight zigzag, the eye a black wedge with one glint, a nose point, a white scarf with one stripe, the 50 % coat with plain spot-black shadow planes, black trousers with a white rim on the shank, a white sock, black shoes on white soles and the white laptop with its 20 % plane; edge-on the laptop is a black stroke at its true 22 mm.",
            "Der Angestellte mit 18 mm auf dem Papier: acht große Haarstacheln mit einem weißen Glanz-Zickzack, das Auge ein schwarzer Keil mit einem Glanzpunkt, eine Nasenspitze, weißer Schal mit einem Streifen, der 50-%-Mantel mit glatten schwarzen Schattenflächen, schwarze Hose mit weißem Saum am Unterschenkel, weiße Socke, schwarze Schuhe auf weißen Sohlen und der weiße Laptop mit seiner 20-%-Fläche; von der Kante gesehen ist der Laptop ein schwarzer Strich in seinen wahren 22 mm.",
        ),
        "proportions": text("Height, joints, coat and laptop as measured; head and eye band as at 1:50.", "Höhe, Gelenke, Mantel und Laptop wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the hand is a mitten with a separate thumb; the lapels are one V of two strokes; one fold on the near skirt.", "Zwei Schnitte je Gliedmaßen-Loft; die Hand ist ein Fäustling mit eigenem Daumen; die Revers sind ein V aus zwei Strichen; eine Falte am nahen Schoß."),
        "omitted": text("Mouth, brows, ears, buttons, pockets, the trouser crease, the second scarf stripe, the laptop seam and logo.", "Mund, Brauen, Ohren, Knöpfe, Taschen, die Bügelfalte, der zweite Schalstreifen, Laptopfuge und Logo."),
    },
    "200": {
        "essence": text(
            "The salaryman at 9 mm: five hair spikes, the eyes one black dash, a white scarf, the coat as the one 50 % screentone plane of the figure with one spot-black shadow plane down its front, black trousers and shoes, thin-lined white hands and the white laptop on the forearm.",
            "Der Angestellte mit 9 mm: fünf Haarstacheln, die Augen ein schwarzer Balken, weißer Schal, der Mantel als die eine 50-%-Rasterfläche der Figur mit einer schwarzen Schattenfläche an der Vorderseite, schwarze Hose und Schuhe, dünn umrissene weiße Hände und der weiße Laptop auf dem Unterarm.",
        ),
        "proportions": text("Height, joints, coat length and the laptop as measured; the laptop keeps its 22 mm and is never thickened.", "Höhe, Gelenke, Mantellänge und Laptop wie gemessen; der Laptop behält seine 22 mm und wird nie verdickt."),
        "simplified": text("Chest and waist are one loft; hand and fingers are one wedge; shoe and toe are one wedge each; edge-on the laptop is a black stroke.", "Brust und Taille sind ein Loft; Hand und Finger sind ein Keil; Schuh und Spitze sind je ein Keil; von der Kante gesehen ist der Laptop ein schwarzer Strich."),
        "omitted": text("Nose, glints, hair highlight, scarf stripe, cuffs, socks, soles, lapels, folds, the laptop's tone plane and all rims.", "Nase, Glanzpunkte, Haarglanz, Schalstreifen, Manschetten, Socken, Sohlen, Revers, Falten, die Rasterfläche des Laptops und alle Säume."),
    },
    "500": {
        "essence": text(
            "The salaryman as a sign of 3.7 mm: a black hair cap of three spikes on a white face wedge, a white scarf band, the coat, trousers and shoes as one spot-black figure, and the laptop as a small white plate at the near elbow.",
            "Der Angestellte als Zeichen von 3,7 mm: schwarze Haarkappe aus drei Stacheln auf weißem Gesichtskeil, weißes Schalband, Mantel, Hose und Schuhe als eine flächenschwarze Figur und der Laptop als kleine weiße Platte am nahen Ellbogen.",
        ),
        "proportions": text("Height, shoulder width, coat length and the laptop's face as measured.", "Höhe, Schulterbreite, Mantellänge und die Fläche des Laptops wie gemessen."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm and the toe into the shoe; the coat loses its screentone because the plane would be three dots wide.", "Ein Loft je Gliedmaßenabschnitt, die Hand geht im Unterarm, die Spitze im Schuh auf; der Mantel verliert seine Rasterfolie, weil die Fläche drei Punkte breit wäre."),
        "omitted": text("Every face detail, neck, hands, cuffs, socks, soles and all shadow planes.", "Jedes Gesichtsdetail, Hals, Hände, Manschetten, Socken, Sohlen und alle Schattenflächen."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: a pointed face with inset black eyes under a black hair cap with seventeen spikes, a white scarf roll with two proud black stripes, a boxy 50 % coat of chest, waist, skirt halves and centre panel with proud spot-black corner bands, black trousers with a white rim band, white socks, black shoes on white soles, palm, finger wedge and thumb per hand and the laptop as a white slab with a black seam sheet and logo.",
            "Die Zeichnung als Körper: spitzes Gesicht mit eingelassenen schwarzen Augen unter schwarzer Haarkappe mit siebzehn Stacheln, weiße Schalrolle mit zwei vorstehenden schwarzen Streifen, kantiger 50-%-Mantel aus Brust, Taille, Schoßhälften und Mittelbahn mit vorstehenden schwarzen Eckbändern, schwarze Hose mit weißem Saumband, weiße Socken, schwarze Schuhe auf weißen Sohlen, Handteller, Fingerkeil und Daumen je Hand und der Laptop als weiße Platte mit schwarzer Fugenscheibe und Logo.",
        ),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor."),
        "simplified": text("One loft per segment overlapping at the joints; spikes, folds, lapels and the crease are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Stacheln, Falten, Revers und Bügelfalte sind Kegel."),
        "omitted": text("Single fingers, seams, the back vent, laces and the laptop's 20 % plane.", "Einzelne Finger, Nähte, Rückenschlitz, Schnürsenkel und die 20-%-Fläche des Laptops."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: face with nose cone and black eye ellipsoids, hair cap with nine spikes, scarf roll with one stripe, the coat with corner bands, trousers with a rim on the shank, socks, shoes on soles, mitten hands with thumbs and the laptop slab.", "Die 1:100-Zeichnung als Körper: Gesicht mit Nasenkegel und schwarzen Augenellipsoiden, Haarkappe mit neun Stacheln, Schalrolle mit einem Streifen, der Mantel mit Eckbändern, Hose mit Saum am Unterschenkel, Socken, Schuhe auf Sohlen, Fäustlingshände mit Daumen und die Laptopplatte."),
        "proportions": text("All measures as drawn; bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft; no part under 15 mm except the laptop at its true 22 mm.", "Zwei Schnitte je Gliedmaßen-Loft; kein Teil unter 15 mm außer dem Laptop in seinen wahren 22 mm."),
        "omitted": text("Mouth, brows, ears, buttons, pockets, crease, seam and logo.", "Mund, Brauen, Ohren, Knöpfe, Taschen, Bügelfalte, Fuge und Logo."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: face loft with one black eye band, hair cap with five spikes, scarf roll, the 50 % coat of chest and skirt halves with one black corner band each, black legs and shoes, white hand wedges and the laptop slab.", "Die 1:200-Zeichnung als Körper: Gesichts-Loft mit einem schwarzen Augenband, Haarkappe mit fünf Stacheln, Schalrolle, der 50-%-Mantel aus Brust und Schoßhälften mit je einem schwarzen Eckband, schwarze Beine und Schuhe, weiße Handkeile und die Laptopplatte."),
        "proportions": text("All measures as drawn; the bands stand 6 to 10 mm proud; the laptop keeps its 22 mm.", "Alle Maße wie gezeichnet; die Bänder stehen 6 bis 10 mm vor; der Laptop behält seine 22 mm."),
        "simplified": text("Two sections per loft; hand, shoe and toe are one wedge each.", "Zwei Schnitte je Loft; Hand, Schuh und Spitze sind je ein Keil."),
        "omitted": text("Nose, glints, stripe, cuffs, socks, soles, lapels, folds and rims.", "Nase, Glanzpunkte, Streifen, Manschetten, Socken, Sohlen, Revers, Falten und Säume."),
    },
    "500": {
        "essence": text("The sign as a body: white face loft under a black hair cap with three spikes, a white scarf roll, black coat, legs and shoes and the white laptop slab; the ink hull is the shadow.", "Das Zeichen als Körper: weißer Gesichts-Loft unter schwarzer Haarkappe mit drei Stacheln, weiße Schalrolle, schwarzer Mantel, Beine und Schuhe und die weiße Laptopplatte; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; the laptop keeps its 22 mm.", "Alle Maße wie gezeichnet; der Laptop behält seine 22 mm."),
        "simplified": text("Two sections per loft; hands merged into the forearms, toes into the shoes.", "Zwei Schnitte je Loft; Hände gehen in den Unterarmen, Spitzen in den Schuhen auf."),
        "omitted": text("Face details, neck, hands, cuffs, socks, soles and every shadow plane.", "Gesichtsdetails, Hals, Hände, Manschetten, Socken, Sohlen und jede Schattenfläche."),
    },
}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.84, 0.14)


def laptop(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    slab = [(-0.075, 0.1545, 0.04, 0.1225, 0.011), (0.282, 0.1545, 0.04, 0.1225, 0.011)]
    k.mat("laptop-aluminium")
    if fine:
        k.limb("laptop", "laptop", "white", slab, e=12, z=(5.8, 5.9, 1.3))
        k.limb("laptop-seam", "laptop", "black", [(-0.071, 0.1545, 0.04, 0.1245, 0.0016), (0.278, 0.1545, 0.04, 0.1245, 0.0016)], e=12, z=(None, 5.92, 1.32), role="texture")
        k.el("laptop-logo", "laptop", E(0.155, 1.045, 0.017, 0.017), "black", role="texture", z=5.86)
        k.ball("laptop-logo", "laptop", "black", k.W("laptop", (0.102, 0.155, 0.0285)), (0.017, 0.017, 0.003), role="texture")
    else:
        k.limb("laptop", "laptop", "white", slab, e=12, z=(5.8, None, None), role="body" if mid else "detail")
        k.limb("laptop", "laptop", "black", slab, e=12, z=(None, 5.9, 1.3), role="detail", d3=False)
    if mid:
        k.el("laptop-shade", "laptop", P([(0.037, 0.87), (0.268, 0.87), (0.037, 1.2)]), "tone-light", role="texture", z=5.83)


def legs(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        z = 0.092 * s
        k.mat("wool-trouser")
        thigh = two([(0.0, 0.985, z, 0.1, 0.088), (0.002, 0.75, z, 0.086, 0.08), (0.0, 0.52, z, 0.07, 0.066)])
        shank = two([(0.0, 0.56, z, 0.07, 0.064), (-0.004, 0.34, z, 0.064, 0.058), (0.0, 0.15 if mid else 0.09, z, 0.056, 0.052)])
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", thigh, z=(ze, 1.0, 0.7), region=f"trouser-{sfx}")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", shank, z=(ze + 0.01, 1.01, 0.69), region=f"trouser-{sfx}")
        if mid:
            k.loft(f"shank-rim-{sfx}", f"shank-{sfx}", "white", "y", rim(shank), e=8, z=(ze + 0.1, 1.1, None), role="texture")
        if fine:
            k.cone(f"crease-{sfx}", f"shank-{sfx}", "white", (0.066, 0.53, z), (0.054, 0.2, z), 0.005, z=(None, 1.12, None))
            k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "white", (-0.02, 0.5, z - 0.063 * s), (0.05, 0.47, z - 0.06 * s), 0.005, z=(ze + 0.12 if s < 0 else None, None, None))
        if mid:
            k.mat("cotton-sock")
            k.loft(f"sock-{sfx}", f"shank-{sfx}", "white", "y", [(-0.002, 0.17, z, 0.042, 0.038), (0.0, 0.085, z, 0.044, 0.04)], z=(ze + 0.005, 1.005, None), role="detail")
        k.mat("leather-shoe")
        if mid:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", two([(-0.062, 0.052, z, 0.046, 0.042), (0.02, 0.058, z, 0.05, 0.05), (0.16, 0.04, z, 0.034, 0.054)]), e=3, z=(ze + 0.2, 1.2, 0.5), region=f"shoe-{sfx}")
            k.loft(f"shoe-toe-{sfx}", f"toe-{sfx}", "black", "x", two([(0.15, 0.04, z, 0.034, 0.054), (0.21, 0.034, z, 0.028, 0.046), (0.24, 0.024, z, 0.018, 0.026)]), e=3, z=(ze + 0.21, 1.22, 0.51), region=f"shoe-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.065, 0.009, z, 0.009, 0.044), (0.16, 0.009, z, 0.009, 0.056)], e=6, z=(ze + 0.25, 1.25, 0.49), role="detail")
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.15, 0.009, z, 0.009, 0.056), (0.241, 0.009, z, 0.009, 0.03)], e=6, z=(ze + 0.26, 1.26, 0.495), role="detail")
        elif not sign:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.065, 0.05, z, 0.05, 0.044), (0.16, 0.037, z, 0.037, 0.056)], e=3, z=(ze + 0.2, 1.2, 0.5))
            k.loft(f"shoe-toe-{sfx}", f"toe-{sfx}", "black", "x", [(0.15, 0.037, z, 0.037, 0.056), (0.241, 0.022, z, 0.022, 0.03)], e=3, z=(ze + 0.21, 1.22, 0.51))
        else:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.065, 0.05, z, 0.05, 0.046), (0.1, 0.044, z, 0.044, 0.056), (0.241, 0.024, z, 0.024, 0.034)], e=3, z=(ze + 0.2, 1.2, 0.5))
        if fine:
            k.cone(f"toe-glint-{sfx}", f"toe-{sfx}", "white", (0.165, 0.064, z - 0.03 * s), (0.215, 0.046, z - 0.034 * s), 0.006, 0.002, z=(ze + 0.3 if s < 0 else None, None, None))


def coat(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    ink = "black" if sign else "tone-dark"
    k.mat("wool-coat")
    for sfx, s, ze in (("l", 1, 3.9), ("r", -1, 4.0)):
        skirt = two([(-0.002, 1.04, 0.1 * s, 0.15, 0.098), (-0.002, 0.8, 0.104 * s, 0.152, 0.108), (-0.002, 0.575, 0.108 * s, 0.152, 0.112)])
        k.loft(f"coat-skirt-{sfx}", f"thigh-{sfx}", ink, "y", skirt, e=4, z=(ze, 3.9, 1.8), region="coat")
        if not sign:
            if s > 0:
                k.loft(f"coat-skirt-shade-{sfx}", f"thigh-{sfx}", "black", "y", band(skirt, 0.62 if mid else 0.66), e=8, z=(None, 3.96, None), role="texture")
            else:
                k.loft(f"coat-skirt-shade-{sfx}", f"thigh-{sfx}", "black", "y", shade(skirt, 0.62, 0.38, -0.5), e=8, z=(ze + 0.06, None, None), role="texture", d3=False)
        if fine:
            k.cone(f"skirt-fold-{sfx}", f"thigh-{sfx}", "black", (0.01, 0.93, 0.214 * s), (0.05, 0.6, 0.222 * s), 0.007, z=(ze + 0.08 if s < 0 else None, None, None))
            k.cone(f"pocket-{sfx}", f"thigh-{sfx}", "black", (0.152, 1.03, 0.07 * s), (0.152, 1.0, 0.17 * s), 0.005, 0.003, z=(None, 3.98, None))
        elif mid and s < 0:
            k.cone("skirt-fold-r", "thigh-r", "black", (0.01, 0.93, -0.214), (0.05, 0.62, -0.222), 0.009, z=(ze + 0.08, None, None))
    if not sign:
        k.loft("coat-centre", "pelvis", ink, "y", [(-0.002, 1.03, 0, 0.148, 0.04), (-0.002, 0.58, 0, 0.15, 0.04)], e=4, z=(3.95, 3.905, None), region="coat")
    if mid:
        waist = two([(-0.004, 1.0, 0, 0.15, 0.2), (-0.004, 1.1, 0, 0.144, 0.186), (-0.004, 1.24, 0, 0.146, 0.19)])
        chest = two([(-0.004, 1.2, 0, 0.146, 0.19), (-0.004, 1.33, 0, 0.15, 0.196), (-0.004, 1.47, 0, 0.142, 0.208), (-0.006, 1.545, 0, 0.1, 0.15)]) if fine else [(-0.004, 1.2, 0, 0.146, 0.19), (-0.004, 1.46, 0, 0.146, 0.208), (-0.006, 1.545, 0, 0.1, 0.15)]
        k.loft("coat-waist", "lumbar", ink, "y", waist, e=4, z=(4.01, 3.91, 1.9), region="coat")
        k.loft("coat", "torso", ink, "y", chest, e=4, z=(4.02, 3.92, 1.95), region="coat")
        k.loft("coat-waist-shade", "lumbar", "black", "y", band(waist), e=8, z=(4.07, 4.07, None), role="texture")
        k.loft("coat-shade", "torso", "black", "y", band(chest[:-1]), e=8, z=(4.08, 4.08, None), role="texture")
    else:
        chest = [(-0.004, 1.0, 0, 0.15, 0.2), (-0.004, 1.46, 0, 0.146, 0.208), (-0.006, 1.545, 0, 0.1, 0.15)]
        k.loft("coat", "torso", ink, "y", chest, e=4, z=(4.02, 3.92, 1.95), region="coat")
        if not sign:
            k.loft("coat-shade", "torso", "black", "y", band(chest[:-1], 0.66), e=8, z=(4.08, 4.08, None), role="texture")
    if fine:
        k.cone("coat-front-edge", "pelvis", "black", (0.148, 1.36, -0.006), (0.152, 0.6, -0.006), 0.004, 0.003, z=(None, 4.1, None))
        for i, (y, bone) in enumerate(((1.35, "torso"), (1.215, "lumbar"), (1.08, "lumbar"))):
            k.fr(f"coat-button-{i + 1}", bone, E(0.022, y, 0.012, 0.012), "black", role="texture", z=4.12)
            k.ball(f"coat-button-{i + 1}", bone, "black", (0.146, y, 0.022), (0.006, 0.012, 0.012), role="texture")
    if mid:
        for sfx, s in (("l", 1), ("r", -1)):
            k.cone(f"lapel-{sfx}", "torso", "black", (0.116, 1.545, 0.105 * s), (0.146, 1.385, 0.004 * s), 0.008, 0.003, z=(None, 4.2, None))
        k.mat("wool-scarf")
        k.fr("scarf-front", "torso", P([(-0.07, 1.575), (0.07, 1.575), (0.008, 1.415), (-0.008, 1.415)]), "white", role="detail", z=4.15)
        k.loft("scarf-front", "torso", "white", "y", [(0.128, 1.42, 0, 0.018, 0.012), (0.1, 1.56, 0, 0.03, 0.068)], e=3, z=None, role="detail")
    k.mat("wool-coat")
    if mid:
        k.loft("collar", "neck", ink, "y", [(-0.012, 1.5, 0, 0.096, 0.118), (-0.008, 1.6, 0, 0.09, 0.104)], e=3, z=(4.03, 3.93, 2.1), region="coat")
    k.mat("wool-scarf")
    scarf = [(-0.002, 1.565, 0, 0.094, 0.094), (0.002, 1.612, 0, 0.1, 0.098), (0.004, 1.662, 0, 0.088, 0.09)] if mid else [(-0.002, 1.545, 0, 0.096, 0.1), (0.004, 1.662, 0, 0.09, 0.09)]
    k.loft("scarf", "neck", "white", "y", scarf, e=2.5, z=(4.3, 4.3, 2.2), role="body" if mid else "detail")
    if mid:
        k.loft("scarf-shade", "neck", "tone-light", "y", shade(scarf, 0.58, 0.4), e=6, z=(4.34, 4.34, None), role="texture")
        k.loft("scarf-stripe-1", "neck", "black", "y", [(0.001, 1.59, 0, 0.1, 0.099), (0.002, 1.606, 0, 0.102, 0.1)], e=2.5, z=(4.36, 4.36, None), role="texture")
    if fine:
        k.loft("scarf-stripe-2", "neck", "black", "y", [(0.003, 1.626, 0, 0.099, 0.098), (0.003, 1.64, 0, 0.096, 0.096)], e=2.5, z=(4.37, 4.37, None), role="texture")


def arms(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    ink = "black" if sign else "tone-dark"
    for sfx, s in (("l", 1), ("r", -1)):
        near = s < 0
        za = 6.0 if near else 0.5
        k.mat("wool-coat")
        upper = two([(-0.008, 1.505, 0.2 * s, 0.05, 0.05), (-0.01, 1.43, 0.196 * s, 0.07, 0.068), (-0.01, 1.3, 0.196 * s, 0.068, 0.066), (-0.008, 1.12, 0.2 * s, 0.056, 0.054)]) if fine else [(-0.01, 1.49, 0.196 * s, 0.066, 0.068), (-0.008, 1.12, 0.2 * s, 0.056, 0.054)]
        fore = two([(-0.006, 1.17, 0.202 * s, 0.058, 0.058), (-0.004, 1.05, 0.212 * s, 0.056, 0.058), (0.0, 0.92, 0.224 * s, 0.046, 0.046)]) if not sign else [(-0.006, 1.17, 0.202 * s, 0.058, 0.058), (0.004, 0.762, 0.226 * s, 0.044, 0.036)]
        k.loft(f"sleeve-{sfx}", f"arm-{sfx}", ink, "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", ink, "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        if mid:
            k.loft(f"sleeve-shade-{sfx}", f"arm-{sfx}", "black", "y", band(upper[1:] if fine else upper), e=8, z=(za + 0.1 if near else None, 4.7, None), role="texture")
            k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "black", "y", band(fore), e=8, z=(za + 0.11 if near else None, 6.1, None), role="texture")
            k.mat("cotton-shirt")
            k.loft(f"shirt-cuff-{sfx}", f"forearm-{sfx}", "white", "y", [(0.0, 0.93, 0.224 * s, 0.04, 0.038), (0.0, 0.878, 0.227 * s, 0.038, 0.034)], z=(za + 0.2, 6.15, 1.25), role="detail")
        if fine:
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "black", (-0.05, 1.15, 0.262 * s), (0.03, 1.115, 0.264 * s), 0.006, z=(za + 0.15 if near else None, None, None))
        k.mat("skin")
        zh = (za + 0.3, 7.2, 1.26)
        y1 = 0.756 if near else 0.718
        if fine:
            k.loft(f"palm-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.888, 0.227 * s, 0.03, 0.02), (0.004, 0.84, 0.227 * s, 0.044, 0.022), (0.004, 0.795, 0.226 * s, 0.04, 0.02)], e=4, z=zh, region=f"hand-{sfx}")
            fingers = [(0.006, 0.802, -0.221, 0.04, 0.017), (0.008, 0.772, -0.204, 0.038, 0.016), (0.008, y1, -0.176, 0.034, 0.013)] if near else [(0.006, 0.8, 0.223, 0.038, 0.017), (0.006, 0.755, 0.211, 0.034, 0.015), (0.004, y1, 0.191, 0.026, 0.012)]
            k.loft(f"fingers-{sfx}", f"hand-{sfx}", "white", "y", fingers, e=4, z=tuple(v + 0.01 for v in zh), region=f"hand-{sfx}")
            k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.03, 0.862, 0.232 * s), (0.056, 0.796, 0.238 * s), 0.015, 0.01, z=tuple(v + 0.03 for v in zh), role="detail")
            if near:
                for i, x in enumerate((-0.012, 0.008, 0.028)):
                    k.cone(f"finger-line-{i + 1}", "hand-r", "black", (x, 0.806, -0.24), (x + 0.002, 0.764, -0.222), 0.003, 0.002, z=(zh[0] + 0.05, None, None))
        elif mid:
            k.loft(f"hand-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.888, 0.227 * s, 0.032, 0.022), (0.005, 0.82, 0.226 * s, 0.044, 0.024), (0.006, y1, 0.2 * s, 0.034, 0.018)], e=4, z=zh)
            k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.03, 0.862, 0.232 * s), (0.056, 0.796, 0.238 * s), 0.017, 0.012, z=tuple(v + 0.03 for v in zh), role="detail")
        elif not sign:
            k.loft(f"hand-{sfx}", f"hand-{sfx}", "white", "y", [(0.0, 0.93, 0.226 * s, 0.04, 0.034), (0.006, y1, 0.215 * s, 0.04, 0.026)], e=4, z=zh, role=skin)
    if not sign:
        k.loft("neck", "neck", "white", "y", [(-0.014, 1.55, 0, 0.05, 0.048), (0.004, 1.67, 0, 0.048, 0.046)], e=2.5, z=(3.8, 3.8, None), role=skin)


def cones(k, tips, r):
    k.mat("hair")
    for i, tip in enumerate(tips):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX - 0.006 + tip[0] * 0.5, HY + 0.06 + (tip[1] - 0.06) * 0.45, tip[2] * 0.5), (HX + tip[0], HY + tip[1], tip[2]), r, 0)


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.082, -0.109), (0.03, -0.098), (0.0, -0.075), (-0.03, -0.04), (-0.06, 0.0), (-0.06, 0.09), (0.09, 0.1), (0.104, 0.06), (0.108, 0.02), (0.131, -0.03), (0.112, -0.04), (0.114, -0.056), (0.106, -0.064), (0.11, -0.078), (0.103, -0.1, "s")])), "white", z=5, region="face-skin")
    k.el("mouth", "head", K(e([(0.084, -0.064), (0.098, -0.067), (0.107, -0.063)]), 0.005, peak=0.7), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.06, 0.014), (0.086, 0.021), (0.108, 0.006)]), 0.012, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.091, HY - 0.005, 0.01, 0.016), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.088, HY + 0.001, 0.004, 0.005), "white", role="texture", z=5.3)
    k.el("brow", "head", K(e([(0.064, 0.04), (0.092, 0.044), (0.11, 0.036)]), 0.007, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.014, 0.022), (0.004, 0.03, "s"), (0.012, 0.006, "s"), (0.002, -0.028), (-0.012, -0.016)])), "white", role="detail", z=5.25)
    k.el("jaw-shade", "head", P(e([(0.0, -0.075), (0.03, -0.098), (0.082, -0.109), (0.05, -0.085), (0.01, -0.05)])), "tone-light", role="texture", z=5.1)
    k.el("hair", "head", P(e([(0.106, 0.03), (0.092, 0.066), (0.106, 0.092), (0.074, 0.104), (0.075, 0.133), (0.036, 0.12), (0.02, 0.136), (-0.03, 0.122), (-0.05, 0.134), (-0.074, 0.1), (-0.105, 0.098), (-0.096, 0.052), (-0.111, 0.02), (-0.09, -0.02), (-0.1, -0.06), (-0.07, -0.034), (-0.06, -0.07), (-0.04, -0.03), (-0.022, -0.008), (-0.012, -0.045), (0.004, 0.0), (0.01, 0.034), (0.04, 0.046), (0.05, 0.02), (0.068, 0.054), (0.084, 0.03), (0.092, 0.056)])), "black", z=5.3, region="hair")
    k.el("hair-glint", "head", P(e([(-0.07, 0.07), (-0.04, 0.094), (-0.022, 0.076), (0.008, 0.1), (0.03, 0.082), (0.052, 0.096), (0.03, 0.09), (0.008, 0.108), (-0.022, 0.086), (-0.04, 0.104)])), "white", role="texture", z=5.35)
    k.fr("face", "head", G(f([(0, -0.109), (0.05, -0.08), (0.074, -0.03, "s"), (0.078, 0.03, "s"), (0.074, 0.1), (-0.074, 0.1), (-0.078, 0.03, "s"), (-0.074, -0.03, "s"), (-0.05, -0.08)])), "white", z=5, region="face-skin")
    k.fr("jaw-shade", "head", P(f([(0, -0.109), (0.05, -0.08), (0.074, -0.03), (0.076, 0.0), (0.056, -0.05), (0.03, -0.08)])), "tone-light", role="texture", z=5.1)
    k.fr("nose", "head", P(f([(0.0, -0.014), (0.011, -0.036), (-0.002, -0.032)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.022, -0.064), (0, -0.068), (0.022, -0.063)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.076, 0.024), (s * 0.094, 0.03, "s"), (s * 0.098, -0.004, "s"), (s * 0.08, -0.03)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.068, 0.012), (s * 0.04, 0.021), (s * 0.014, 0.008)]), 0.012, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.04, HY - 0.005, 0.012, 0.017), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.04 - 0.004, HY + 0.001, 0.0045, 0.005), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K(f([(s * 0.07, 0.04), (s * 0.04, 0.045), (s * 0.014, 0.038)]), 0.007, peak=0.5), "black", role="texture", z=5.2)
    k.fr("hair", "head", P(f([(-0.076, -0.03), (-0.066, 0.02), (-0.06, 0.055), (-0.045, 0.035), (-0.032, 0.068), (-0.015, 0.03), (0.0, 0.07), (0.018, 0.04), (0.03, 0.078), (0.05, 0.05), (0.058, 0.08), (0.068, 0.03), (0.07, 0.0), (0.078, -0.03), (0.086, 0.03), (0.09, 0.085), (0.1, 0.1), (0.078, 0.118), (0.06, 0.136), (0.035, 0.124), (0.02, 0.136), (-0.01, 0.122), (-0.03, 0.135), (-0.055, 0.116), (-0.075, 0.124), (-0.082, 0.095), (-0.098, 0.085), (-0.088, 0.04)])), "black", z=5.3, region="hair")
    k.fr("hair-glint", "head", P(f([(-0.06, 0.09), (-0.04, 0.108), (-0.022, 0.092), (0.0, 0.11), (0.02, 0.096), (0.0, 0.102), (-0.022, 0.084), (-0.04, 0.098)])), "white", role="texture", z=5.35)
    k.pl("face", "head", P([(HX + 0.06, -0.07), (HX + 0.105, -0.04), (HX + 0.131, 0.0), (HX + 0.105, 0.04), (HX + 0.06, 0.07)]), "white", z=3.4)
    k.pl("hair", "head", P(at([(0.112, -0.02), (0.085, -0.035), (0.1, -0.06), (0.06, -0.066), (0.05, -0.09), (0.01, -0.08), (-0.02, -0.098), (-0.05, -0.076), (-0.085, -0.08), (-0.09, -0.04), (-0.111, -0.02), (-0.095, 0.01), (-0.108, 0.045), (-0.075, 0.07), (-0.06, 0.098), (-0.02, 0.082), (0.01, 0.1), (0.04, 0.075), (0.075, 0.078), (0.08, 0.045), (0.105, 0.03), (0.09, 0.01)], HX, 0)), "black", z=3.5, region="hair")
    k.pl("hair-part", "head", K(at([(0.085, 0.03), (0.01, 0.042), (-0.06, 0.03)], HX, 0), 0.01, peak=0.3), "white", role="texture", z=3.6)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.078, HY - 0.105, 0, 0.02, 0.016), (HX + 0.056, HY - 0.078, 0, 0.05, 0.05), (HX + 0.018, HY - 0.03, 0, 0.09, 0.076), (HX + 0.012, HY + 0.03, 0, 0.094, 0.078), (HX + 0.008, HY + 0.1, 0, 0.082, 0.072)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.1, HY - 0.02, 0), (HX + 0.131, HY - 0.03, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.098, HY - 0.066, 0), (0.007, 0.003, 0.022), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX + 0.0, HY, 0.08 * s), (0.015, 0.03, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.098, HY - 0.004, 0.04 * s), (0.008, 0.017, 0.012), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.1045, HY + 0.002, 0.04 * s - 0.004), (0.004, 0.005, 0.0045), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.098, HY + 0.014, 0.042 * s), (0.011, 0.006, 0.03), rot=[("y", -22 * s), ("x", 10 * s)], role="texture")
        k.cap(f"brow-{sfx}", "head", "black", (HX + 0.109, HY + 0.04, 0.014 * s), (HX + 0.094, HY + 0.044, 0.07 * s), 0.004, 0.003, role="texture")
    k.mat("hair")
    k.loft("hair", "head", "black", "y", [(HX - 0.02, HY + 0.034, 0, 0.086, 0.084), (HX - 0.01, HY + 0.085, 0, 0.094, 0.086), (HX - 0.004, HY + 0.116, 0, 0.066, 0.06), (HX - 0.004, HY + 0.126, 0, 0.03, 0.028)], e=2.3, z=None)
    k.ball("hair-fringe", "head", "black", (HX + 0.058, HY + 0.088, 0), (0.05, 0.03, 0.078))
    k.ball("hair-nape", "head", "black", (HX - 0.056, HY - 0.006, 0), (0.044, 0.05, 0.076))
    cones(k, [(0.106, 0.03, -0.045), (0.11, 0.03, -0.015), (0.106, 0.04, 0.018), (0.098, 0.05, 0.05), (0.075, 0.133, 0.06), (0.02, 0.136, 0.02), (-0.05, 0.134, -0.03), (-0.02, 0.124, -0.075), (0.0, 0.1, 0.1), (0.0, 0.085, -0.098), (-0.105, 0.098, 0.02), (-0.111, 0.02, -0.02), (-0.108, 0.03, 0.045), (-0.1, -0.06, 0.03), (-0.074, -0.07, -0.03), (-0.004, -0.04, 0.078), (-0.004, -0.04, -0.078)], 0.024)


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid, sign = scale == "100", scale == "500"
    role = "body" if mid else "detail"
    if mid:
        k.el("face", "head", P(e([(0.082, -0.109), (0.0, -0.08), (-0.04, -0.03), (-0.06, 0.09), (0.09, 0.1), (0.106, 0.04), (0.131, -0.03), (0.11, -0.042), (0.106, -0.085)])), "white", z=5)
        k.el("eye", "head", P(e([(0.058, 0.022), (0.11, 0.012), (0.1, -0.02), (0.078, -0.018)])), "black", role="texture", z=5.2)
        k.el("eye-glint", "head", E(HX + 0.088, HY + 0.004, 0.006, 0.006), "white", role="texture", z=5.3)
        k.el("hair", "head", P(e([(0.108, 0.04), (0.078, 0.066), (0.085, 0.132), (0.02, 0.118), (-0.03, 0.136), (-0.07, 0.1), (-0.111, 0.07), (-0.094, 0.0), (-0.1, -0.06), (-0.05, -0.02), (-0.012, -0.045), (0.01, 0.03), (0.06, 0.05)])), "black", z=5.3, region="hair")
        k.el("hair-glint", "head", P(e([(-0.06, 0.07), (-0.03, 0.098), (-0.006, 0.076), (0.03, 0.098), (0.008, 0.094), (-0.006, 0.096), (-0.03, 0.112)])), "white", role="texture", z=5.35)
        k.fr("face", "head", P(f([(0, -0.109), (0.052, -0.078), (0.076, -0.02), (0.076, 0.1), (-0.076, 0.1), (-0.076, -0.02), (-0.052, -0.078)])), "white", z=5)
        k.fr("nose", "head", P(f([(0.0, -0.014), (0.013, -0.04), (-0.003, -0.034)])), "black", role="texture", z=5.2)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(f([(s * 0.07, 0.024), (s * 0.014, 0.012), (s * 0.024, -0.02), (s * 0.054, -0.018)])), "black", role="texture", z=5.2)
            k.fr(f"eye-glint-{sfx}", "head", E(s * 0.04 - 0.006, HY + 0.004, 0.006, 0.006), "white", role="texture", z=5.3)
        k.fr("hair", "head", P(f([(-0.078, -0.03), (-0.064, 0.05), (-0.03, 0.03), (0.0, 0.066), (0.03, 0.035), (0.064, 0.05), (0.078, -0.03), (0.088, 0.06), (0.1, 0.1), (0.07, 0.12), (0.05, 0.136), (0.01, 0.122), (-0.03, 0.136), (-0.07, 0.118), (-0.098, 0.09), (-0.086, 0.04)])), "black", z=5.3, region="hair")
        k.pl("face", "head", P([(HX + 0.06, -0.07), (HX + 0.131, 0.0), (HX + 0.06, 0.07)]), "white", z=3.4)
        k.pl("hair", "head", P(at([(0.112, -0.015), (0.07, -0.05), (0.06, -0.09), (0.0, -0.078), (-0.05, -0.095), (-0.08, -0.05), (-0.111, -0.02), (-0.09, 0.02), (-0.1, 0.07), (-0.04, 0.08), (0.0, 0.1), (0.04, 0.076), (0.085, 0.07), (0.085, 0.03)], HX, 0)), "black", z=3.5, region="hair")
    elif not sign:
        k.el("face", "head", P(e([(0.085, -0.109), (-0.02, -0.08), (-0.06, 0.08), (0.1, 0.09), (0.12, -0.02)])), "white", z=5, role=role)
        k.el("eye", "head", P(e([(0.05, 0.022), (0.112, 0.022), (0.115, -0.014), (0.06, -0.014)])), "black", role="texture", z=5.2)
        k.el("hair", "head", P(e([(0.108, 0.04), (0.07, 0.07), (0.06, 0.136), (-0.03, 0.112), (-0.111, 0.09), (-0.09, 0.0), (-0.1, -0.06), (-0.03, -0.02), (0.02, 0.04)])), "black", z=5.3)
        k.fr("face", "head", P(f([(0, -0.109), (0.07, -0.05), (0.076, 0.09), (-0.076, 0.09), (-0.07, -0.05)])), "white", z=5, role=role)
        k.fr("eye", "head", P(f([(-0.07, 0.022), (0.07, 0.022), (0.066, -0.014), (0.02, -0.014), (0, 0.004), (-0.02, -0.014), (-0.066, -0.014)])), "black", role="texture", z=5.2)
        k.fr("hair", "head", P(f([(-0.08, -0.03), (-0.06, 0.055), (0.0, 0.03), (0.06, 0.055), (0.08, -0.03), (0.1, 0.09), (0.04, 0.136), (-0.02, 0.116), (-0.098, 0.1)])), "black", z=5.3)
        k.pl("face", "head", P([(HX + 0.06, -0.07), (HX + 0.12, 0.0), (HX + 0.06, 0.07)]), "white", z=3.4, role=role)
        k.pl("hair", "head", P(at([(0.112, 0.0), (0.06, -0.085), (-0.03, -0.075), (-0.111, -0.04), (-0.08, 0.03), (-0.06, 0.095), (0.02, 0.08), (0.085, 0.075)], HX, 0)), "black", z=3.5)
    else:
        k.el("face", "head", P(e([(0.082, -0.109), (-0.03, -0.07), (-0.05, 0.06), (0.1, 0.06), (0.124, -0.02)])), "white", z=5, role=role)
        k.el("hair", "head", P(e([(0.11, 0.05), (0.05, 0.136), (-0.04, 0.105), (-0.111, 0.09), (-0.09, -0.03), (-0.05, 0.02), (0.03, 0.046)])), "black", z=5.3)
        k.fr("face", "head", P(f([(0, -0.109), (0.07, -0.05), (0.076, 0.06), (-0.076, 0.06), (-0.07, -0.05)])), "white", z=5, role=role)
        k.fr("hair", "head", P(f([(-0.085, 0.01), (0.0, 0.046), (0.085, 0.01), (0.1, 0.1), (0.03, 0.136), (-0.03, 0.11), (-0.098, 0.1)])), "black", z=5.3)
        k.pl("face", "head", P([(HX + 0.06, -0.07), (HX + 0.124, 0.0), (HX + 0.06, 0.07)]), "white", z=3.4, role=role)
        k.pl("hair", "head", P(at([(0.112, 0.0), (0.03, -0.085), (-0.111, -0.05), (-0.07, 0.02), (-0.09, 0.09), (0.04, 0.08)], HX, 0)), "black", z=3.5)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.078, HY - 0.105, 0, 0.02, 0.016), (HX + 0.018, HY - 0.03, 0, 0.09, 0.076), (HX + 0.008, HY + (0.1 if not sign else 0.07), 0, 0.082, 0.072)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (HX + 0.098, HY - 0.018, 0), (HX + 0.131, HY - 0.03, 0), 0.015, 0, role="detail")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (HX + 0.096, HY + 0.004, 0.042 * s), (0.009, 0.022, 0.03), rot=[("y", -22 * s), ("x", 10 * s)], role="detail")
            k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.104, HY + 0.006, 0.04 * s - 0.006), (0.005, 0.006, 0.006), role="texture")
    elif not sign:
        k.box("eye", "head", "black", (HX + 0.094, HY + 0.004, 0), (0.03, 0.036, 0.14), role="texture")
    k.mat("hair")
    k.loft("hair", "head", "black", "y", [(HX - 0.02, HY + 0.034, 0, 0.086, 0.084), (HX - 0.01, HY + 0.085, 0, 0.094, 0.086), (HX - 0.004, HY + 0.124, 0, 0.05, 0.046)], e=2.3, z=None)
    if not sign:
        k.ball("hair-fringe", "head", "black", (HX + 0.058, HY + 0.088, 0), (0.05, 0.03, 0.078))
        k.ball("hair-nape", "head", "black", (HX - 0.056, HY - 0.006, 0), (0.044, 0.05, 0.076))
    if mid:
        cones(k, [(0.108, 0.04, -0.03), (0.106, 0.035, 0.03), (0.085, 0.132, 0.05), (-0.03, 0.136, -0.03), (0.0, 0.1, 0.1), (0.0, 0.09, -0.098), (-0.111, 0.07, 0.0), (-0.1, -0.06, 0.0), (-0.004, -0.04, -0.078)], 0.032)
    elif not sign:
        cones(k, [(0.108, 0.04, 0.0), (0.06, 0.136, 0.04), (0.0, 0.09, -0.098), (-0.111, 0.09, 0.0), (-0.1, -0.06, 0.0)], 0.04)
    else:
        cones(k, [(0.11, 0.05, 0.0), (0.05, 0.136, 0.03), (-0.111, 0.09, -0.02)], 0.046)


def figure(k, scale):
    legs(k, scale)
    coat(k, scale)
    arms(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    laptop(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
