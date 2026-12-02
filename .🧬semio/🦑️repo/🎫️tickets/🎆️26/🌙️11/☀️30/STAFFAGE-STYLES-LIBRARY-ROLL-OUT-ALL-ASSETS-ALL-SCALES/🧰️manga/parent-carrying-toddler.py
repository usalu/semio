"""🧑‍🍼️ Manga parent carrying a toddler at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: a spot-black wool coat with white rim lights, a screentone beanie with a white cuff over black nape spikes and side locks, a white striped scarf, white gloves, screentone jeans and black boots; on the near arm a toddler in a white padded suit with a black hat, a spiky white pompom, black mittens and boots and very large eyes."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "parent-carrying-toddler"
SCALES = ["50", "100", "200", "500"]
HX, HY = -0.01, 1.579
TY, TZ = 0.872, -0.163
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the parent carrying a toddler: every vertex and every section typed in rest-pose metres; nothing derived from the realistic shapes. The toddler rests lying ahead of the parent, so it is typed along the rest x axis with its face towards the ground; all of its parts are lofts and cones, which the engine projects in every view, so carrying, walking and hoisting move both figures as one drawing.",
    "Von Hand für den Manga-Stil auf dem Rig des Elternteils mit Kleinkind gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Das Kleinkind ruht liegend vor dem Elternteil und ist darum entlang der x-Achse der Ruhepose getippt, das Gesicht zum Boden; alle seine Teile sind Lofts und Kegel, die die Engine in jeder Ansicht projiziert, sodass Tragen, Gehen und Hochnehmen beide Figuren als eine Zeichnung bewegen.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga parent in winter clothes with a toddler on the near arm: a 20 % screentone beanie with a white ribbed cuff and a 50 % shadow plane, black nape spikes and side locks, large eyes, a white scarf with black stripes and a fringed end, a spot-black coat whose edges towards the upper-left light carry a white rim, white lapel strokes and buttons, white gloves with black finger lines, 50 % jeans with black shadow planes and black boots on white soles. The toddler wears a white padded suit with black quilting lines and a 20 % shadow plane, a black hat with a white cuff and a spiky white pompom, black mittens and boots, and looks out of two very large black eyes with glints.",
            "Ein Manga-Elternteil in Winterkleidung mit Kleinkind auf dem nahen Arm: Mütze in 20-%-Rasterfolie mit weißem geripptem Bund und 50-%-Schattenfläche, schwarze Nackenstacheln und Seitensträhnen, große Augen, weißer Schal mit schwarzen Streifen und Fransenende, flächenschwarzer Mantel, dessen dem Licht oben links zugewandte Kanten einen weißen Saum tragen, weiße Reversstriche und Knöpfe, weiße Handschuhe mit schwarzen Fingerlinien, Jeans in 50 % mit schwarzen Schattenflächen und schwarze Stiefel auf weißen Sohlen. Das Kleinkind trägt einen weißen Schneeanzug mit schwarzen Steppnähten und 20-%-Schattenfläche, eine schwarze Mütze mit weißem Bund und stacheligem weißem Bommel, schwarze Fäustlinge und Stiefel und schaut aus zwei sehr großen schwarzen Augen mit Glanzpunkten.",
        ),
        "proportions": text(
            "Standing height, joints, limb lengths, coat length and the toddler of 0.93 m are the measured ones; the parent's head is drawn with a pointed chin and an eye band at 45 % of the face, the toddler's eyes fill a third of its face.",
            "Standhöhe, Gelenke, Gliedmaßenlängen, Mantellänge und das 0,93 m große Kleinkind sind die gemessenen; der Kopf des Elternteils hat ein spitzes Kinn und das Augenband bei 45 % des Gesichts, die Augen des Kleinkinds füllen ein Drittel seines Gesichts.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the gloved fingers are two wedges on the finger bones with a thumb of two cones; the coat is chest, waist, hip and two skirt halves; the toddler's face features are small lofts and cones on its head so they turn with it in every view.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die Handschuhfinger sind zwei Keile auf den Fingerknochen mit einem Daumen aus zwei Kegeln; der Mantel besteht aus Brust, Taille, Hüfte und zwei Schoßhälften; die Gesichtszüge des Kleinkinds sind kleine Lofts und Kegel auf seinem Kopf und drehen sich in jeder Ansicht mit.",
        ),
        "omitted": text("Single fingers, cheeks, lips, the knit pattern, coat seams, pocket flaps and laces.", "Einzelne Finger, Wangen, Lippen, das Strickmuster, Mantelnähte, Taschenklappen und Schnürsenkel."),
    },
    "100": {
        "essence": text(
            "The pair at 17 mm on paper: screentone beanie with white cuff and shadow plane, black nape spikes, the eye a black wedge, a nose point, white scarf with one stripe, the spot-black coat with white rims on chest, skirt and upper arms, white mitten gloves, 50 % jeans with black planes, black boots on white soles; the toddler white with one 20 % plane, black hat, pompom of three spikes, black mittens and boots and two black eye wedges.",
            "Das Paar mit 17 mm auf dem Papier: Rasterfolien-Mütze mit weißem Bund und Schattenfläche, schwarze Nackenstacheln, das Auge ein schwarzer Keil, eine Nasenspitze, weißer Schal mit einem Streifen, der flächenschwarze Mantel mit weißen Säumen an Brust, Schoß und Oberarmen, weiße Fausthandschuhe, Jeans in 50 % mit schwarzen Flächen, schwarze Stiefel auf weißen Sohlen; das Kleinkind weiß mit einer 20-%-Fläche, schwarzer Mütze, Bommel aus drei Stacheln, schwarzen Fäustlingen und Stiefeln und zwei schwarzen Augenkeilen.",
        ),
        "proportions": text("Height, joints, coat and toddler as measured; heads and eye bands as at 1:50.", "Höhe, Gelenke, Mantel und Kleinkind wie gemessen; Köpfe und Augenbänder wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the glove is palm, one finger wedge per finger bone and a thumb cone; the toddler's mitten loses its thumb.", "Zwei Schnitte je Gliedmaßen-Loft; der Handschuh ist Handfläche, ein Fingerkeil je Fingerknochen und ein Daumenkegel; der Fäustling des Kleinkinds verliert den Daumen."),
        "omitted": text("Mouths, brows, ears, glints, cuff ribs, lapels, buttons, pockets, finger lines, quilting lines, zip, knee folds and the scarf fringe.", "Münder, Brauen, Ohren, Glanzpunkte, Bundrippen, Revers, Knöpfe, Taschen, Fingerlinien, Steppnähte, Reißverschluss, Kniefalten und die Schalfransen."),
    },
    "200": {
        "essence": text(
            "The pair at 9 mm: a thin-lined white beanie with a black shadow plane over black nape spikes, the eyes one black dash, a white scarf, the coat one spot-black mass, white glove wedges, the jeans as the one 50 % screentone plane, black boots; the toddler a white suit with black hat, white pompom, black mittens and boots and one black eye dash.",
            "Das Paar mit 9 mm: dünn umrissene weiße Mütze mit schwarzer Schattenfläche über schwarzen Nackenstacheln, die Augen ein schwarzer Balken, weißer Schal, der Mantel eine flächenschwarze Masse, weiße Handschuhkeile, die Jeans als die eine 50-%-Rasterfläche, schwarze Stiefel; das Kleinkind ein weißer Anzug mit schwarzer Mütze, weißem Bommel, schwarzen Fäustlingen und Stiefeln und einem schwarzen Augenbalken.",
        ),
        "proportions": text("Height, joints, coat length and the toddler's size as measured.", "Höhe, Gelenke, Mantellänge und Größe des Kleinkinds wie gemessen."),
        "simplified": text("One two-section loft per bone; glove and fingers are one wedge on the hand; boot and shaft are one wedge each; the small white parts take the detail pen so their contour does not close them.", "Ein Loft mit zwei Schnitten je Knochen; Handschuh und Finger sind ein Keil auf der Hand; Stiefel und Schaft je ein Keil; die kleinen weißen Teile nehmen den Detailstift, damit ihre Kontur sie nicht schließt."),
        "omitted": text("Noses, scarf stripes and end, cuffs of both hats, soles, collar, all rims and all shadow planes but the beanie's.", "Nasen, Schalstreifen und Schalende, Bünde beider Mützen, Sohlen, Kragen, alle Säume und alle Schattenflächen außer der der Mütze."),
    },
    "500": {
        "essence": text(
            "The pair as a sign of 3.5 mm: a white beanie on a white face wedge with three black nape spikes, a white scarf ring, a spot-black coat with black arms, legs and boots, and in front of it the toddler as a white body with white limbs, a black hat with a white pompom dot and black boots.",
            "Das Paar als Zeichen von 3,5 mm: weiße Mütze auf weißem Gesichtskeil mit drei schwarzen Nackenstacheln, ein weißer Schalring, flächenschwarzer Mantel mit schwarzen Armen, Beinen und Stiefeln und davor das Kleinkind als weißer Körper mit weißen Gliedmaßen, schwarzer Mütze mit weißem Bommelpunkt und schwarzen Stiefeln.",
        ),
        "proportions": text("Height, shoulder width, coat length and the toddler's length as measured.", "Höhe, Schulterbreite, Mantellänge und Länge des Kleinkinds wie gemessen."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm; the jeans turn spot black because their screentone would be three dots wide; the toddler's limbs are thin-lined white lofts.", "Ein Loft je Gliedmaßenabschnitt, die Hand im Unterarm aufgegangen; die Jeans werden flächenschwarz, weil ihre Rasterfolie nur drei Punkte breit wäre; die Gliedmaßen des Kleinkinds sind dünn umrissene weiße Lofts."),
        "omitted": text("Every face detail, necks, gloves, mittens, hip piece and every shadow plane.", "Jedes Gesichtsdetail, Hälse, Handschuhe, Fäustlinge, Hüftstück und jede Schattenfläche."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: a pointed face with inset black eyes under a stepped beanie dome with a proud white cuff and a 50 % corner band, black nape and lock cones, a ringed scarf with a hanging end, a boxy black coat with white rim corners, lapel cones and button studs, gloves of wedges and cones, boxy jeans with black corner bands and boots on white sole slabs; the toddler of white boxy lofts with black quilting rings, a black hat dome, a pompom of a ball with six cones and inset eye wedges with glints.",
            "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen unter gestufter Mützenkuppel mit vorstehendem weißem Bund und 50-%-Eckband, schwarze Nacken- und Strähnenkegel, Schal aus Ringen mit hängendem Ende, kantiger schwarzer Mantel mit weißen Saumecken, Reverskegeln und Knopfstiften, Handschuhe aus Keilen und Kegeln, kantige Jeans mit schwarzen Eckbändern und Stiefel auf weißen Sohlenplatten; das Kleinkind aus weißen kantigen Lofts mit schwarzen Steppringen, schwarzer Mützenkuppel, Bommel aus Kugel mit sechs Kegeln und eingesetzten Augenkeilen mit Glanzpunkten.",
        ),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor."),
        "simplified": text("One loft per segment overlapping at the joints; spikes, folds, lapels and thumbs are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Stacheln, Falten, Revers und Daumen sind Kegel."),
        "omitted": text("Single fingers, cheeks, lips, knit pattern, seams and laces.", "Einzelne Finger, Wangen, Lippen, Strickmuster, Nähte und Schnürsenkel."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: face with black eye ellipsoids and a nose cone, beanie with cuff and corner band, three nape cones, scarf with one stripe ring and end, black coat with rim corners, mitten gloves, jeans with corner bands, boots on sole slabs; the toddler of white lofts with one 20 % corner, black hat, pompom ball with three cones and two eye wedges.", "Die 1:100-Zeichnung als Körper: Gesicht mit schwarzen Augenellipsoiden und Nasenkegel, Mütze mit Bund und Eckband, drei Nackenkegel, Schal mit einem Streifenring und Ende, schwarzer Mantel mit Saumecken, Fausthandschuhe, Jeans mit Eckbändern, Stiefel auf Sohlenplatten; das Kleinkind aus weißen Lofts mit einer 20-%-Ecke, schwarzer Mütze, Bommelkugel mit drei Kegeln und zwei Augenkeilen."),
        "proportions": text("As drawn; bands stand 3 to 8 mm proud.", "Wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per loft; nothing under 15 mm.", "Zwei Schnitte je Loft; nichts unter 15 mm."),
        "omitted": text("Everything the 1:100 drawing omits.", "Alles, was die 1:100-Zeichnung weglässt."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: white beanie dome with a black corner band, an eye band across a face wedge, two nape cones, scarf ring, black coat lofts, white glove wedges, 50 % jeans, black boots; the toddler of white lofts with a black hat dome, a pompom ball, black mittens and boots and one eye bar.", "Die 1:200-Zeichnung als Körper: weiße Mützenkuppel mit schwarzem Eckband, Augenband über einem Gesichtskeil, zwei Nackenkegel, Schalring, schwarze Mantel-Lofts, weiße Handschuhkeile, Jeans in 50 %, schwarze Stiefel; das Kleinkind aus weißen Lofts mit schwarzer Mützenkuppel, Bommelkugel, schwarzen Fäustlingen und Stiefeln und einem Augenbalken."),
        "proportions": text("As drawn; the beanie band stands 8 mm proud.", "Wie gezeichnet; das Mützenband steht 8 mm vor."),
        "simplified": text("One two-section loft per bone; nothing under 30 mm but the eye bands.", "Ein Loft mit zwei Schnitten je Knochen; nichts unter 30 mm außer den Augenbändern."),
        "omitted": text("Everything the 1:200 drawing omits.", "Alles, was die 1:200-Zeichnung weglässt."),
    },
    "500": {
        "essence": text("The sign as a body: white beanie and face wedge with three black cones, scarf ring, black coat, arms, legs and boots; the toddler of white lofts with a black hat, a white pompom ball and black boots. The ink hull carries the shadow.", "Das Zeichen als Körper: weiße Mütze und Gesichtskeil mit drei schwarzen Kegeln, Schalring, schwarzer Mantel, Arme, Beine und Stiefel; das Kleinkind aus weißen Lofts mit schwarzer Mütze, weißer Bommelkugel und schwarzen Stiefeln. Die Tuschehülle trägt den Schatten."),
        "proportions": text("As drawn.", "Wie gezeichnet."),
        "simplified": text("Two sections per loft, hands merged into the forearms.", "Zwei Schnitte je Loft, Hände in den Unterarmen aufgegangen."),
        "omitted": text("Everything the 1:500 drawing omits.", "Alles, was die 1:500-Zeichnung weglässt."),
    },
}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.84, 0.14)


def tband(sections, a=0.6, k=0.38):
    return [(s[0], s[1] - a * s[3], s[2] + a * s[4], s[3] * k, s[4] * k) for s in sections]


def parent(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    small = "body" if mid else "detail"
    denim = "black" if sign else "tone-dark"
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.091 * s
        k.mat("denim")
        thigh = two([(0.0, 0.95, z, 0.098, 0.088), (0.002, 0.72, z, 0.084, 0.078), (0.0, 0.47, z, 0.066, 0.062)])
        shank = two([(0.0, 0.55, z, 0.07, 0.062), (-0.004, 0.36, z, 0.066, 0.058), (-0.002, 0.13, z, 0.05, 0.046)])
        if sign:
            k.loft(f"jeans-thigh-{sfx}", f"thigh-{sfx}", denim, "y", thigh, z=(ze, 1.0, 0.7))
            k.loft(f"jeans-shank-{sfx}", f"shank-{sfx}", denim, "y", shank, z=(ze + 0.01, 1.01, 0.69))
        else:
            k.loft(f"jeans-thigh-{sfx}", f"thigh-{sfx}", denim if near else "black", "y", thigh, z=(ze, None, None), region="jeans", d3=False)
            k.loft(f"jeans-shank-{sfx}", f"shank-{sfx}", denim if near else "black", "y", shank, z=(ze + 0.01, None, None), region="jeans", d3=False)
            k.loft(f"jeans-thigh-{sfx}", f"thigh-{sfx}", denim, "y", thigh, z=(None, 1.0, 0.7), region="jeans")
            k.loft(f"jeans-shank-{sfx}", f"shank-{sfx}", denim, "y", shank, z=(None, 1.01, 0.69), region="jeans")
        if mid:
            k.loft(f"jeans-thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", band(thigh), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
            k.loft(f"jeans-shank-shade-{sfx}", f"shank-{sfx}", "black", "y", band(shank), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
        if fine:
            k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "black", (-0.062, 0.535, z - 0.05 * s), (0.016, 0.5, z - 0.056 * s), 0.006, z=(ze + 0.15 if near else None, None, None), d3=False)
            k.cone(f"hem-fold-{sfx}", f"shank-{sfx}", "black", (-0.046, 0.24, z - 0.044 * s), (0.02, 0.215, z - 0.05 * s), 0.005, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.mat("leather")
        if mid:
            k.loft(f"boot-shaft-{sfx}", f"shank-{sfx}", "black", "y", [(0.0, 0.19, z, 0.053, 0.047), (0.0, 0.08, z, 0.052, 0.046)], z=(ze + 0.19, 1.19, None), region="boots")
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", two([(-0.076, 0.07, z, 0.052, 0.046), (0.0, 0.085, z, 0.066, 0.05), (0.132, 0.05, z, 0.034, 0.051)]), z=(ze + 0.2, 1.2, 0.5), region="boots")
            k.loft(f"boot-toe-{sfx}", f"toe-{sfx}", "black", "x", two([(0.12, 0.046, z, 0.03, 0.051), (0.19, 0.04, z, 0.024, 0.046), (0.214, 0.032, z, 0.016, 0.034)]), z=(ze + 0.21, 1.22, 0.51), region="boots")
            k.loft(f"boot-sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.079, 0.011, z, 0.011, 0.053), (0.134, 0.011, z, 0.011, 0.053)], e=6, z=(ze + 0.25, 1.25, 0.49))
            k.loft(f"boot-toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.12, 0.011, z, 0.011, 0.053), (0.216, 0.011, z, 0.011, 0.04)], e=6, z=(ze + 0.26, 1.26, 0.495))
        else:
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", [(-0.079, 0.068, z, 0.068, 0.05), (0.134, 0.045, z, 0.045, 0.053)], z=(ze + 0.2, 1.2, 0.5))
            k.loft(f"boot-toe-{sfx}", f"toe-{sfx}", "black", "x", [(0.12, 0.04, z, 0.04, 0.053), (0.216, 0.026, z, 0.026, 0.04)], z=(ze + 0.21, 1.22, 0.51))
        if fine:
            k.cone(f"boot-glint-{sfx}", f"toe-{sfx}", "white", (0.14, 0.066, z - 0.04 * s), (0.196, 0.05, z - 0.04 * s), 0.006, 0.002, z=(ze + 0.3 if near else None, None, None))
        k.mat("wool")
        zu, z = 0.173 * s, 0.183 * s
        za = (6.0 if near else 0.5, 3.0, 1.4)
        zf = (6.01, 3.1, 1.2) if near else (0.51, 7.6, 2.6)
        upper = [(-0.01, 1.44, zu, 0.05, 0.05), (-0.01, 1.39, zu, 0.068, 0.064), (-0.01, 1.25, zu, 0.064, 0.062), (-0.01, 1.05, zu, 0.052, 0.05)] if fine else [(-0.01, 1.435, zu, 0.066, 0.064), (-0.01, 1.05, zu, 0.052, 0.05)]
        fore = two([(-0.01, 1.115, z, 0.053, 0.051), (-0.01, 1.0, z, 0.052, 0.05), (-0.01, 0.85, z, 0.042, 0.04)]) if not sign else [(-0.01, 1.115, z, 0.053, 0.051), (-0.012, 0.69, z, 0.04, 0.03)]
        k.loft(f"sleeve-upper-{sfx}", f"upper-arm-{sfx}", "black", "y", upper, z=za, region="coat-sleeves")
        k.loft(f"sleeve-fore-{sfx}", f"forearm-{sfx}", "black", "y", fore, z=zf, region="coat-sleeves")
        if mid:
            k.loft(f"sleeve-upper-rim-{sfx}", f"upper-arm-{sfx}", "white", "y", rim(upper[1:] if fine else upper), e=8, z=(za[0] + 0.1 if near else None, za[1] + 0.05, None), role="texture")
        if fine:
            k.loft(f"sleeve-fore-rim-{sfx}", f"forearm-{sfx}", "white", "y", rim(fore), e=8, z=(zf[0] + 0.1 if near else None, zf[1] + 0.05, None), role="texture")
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "white", (-0.05, 1.11, z - 0.05 * s), (0.03, 1.075, z - 0.051 * s), 0.005, z=(zf[0] + 0.15 if near else None, None, None))
        k.mat("leather-glove")
        zh = tuple(v + 0.2 for v in zf)
        if mid:
            k.loft(f"glove-{sfx}", f"hand-{sfx}", "white", "y", two([(-0.012, 0.862, z, 0.04, 0.03), (-0.013, 0.8, z, 0.045, 0.022), (-0.013, 0.745, z, 0.042, 0.019)]), e=4, z=zh, region="gloves")
            k.loft(f"glove-fingers-{sfx}", f"fingers-{sfx}", "white", "y", [(-0.014, 0.752, z, 0.04, 0.018), (-0.014, 0.69, z, 0.038, 0.016)], e=4, z=tuple(v + 0.01 for v in zh), region="gloves")
            k.loft(f"glove-fingertips-{sfx}", f"fingertips-{sfx}", "white", "y", [(-0.014, 0.7, z, 0.038, 0.015), (-0.014, 0.642, z, 0.03, 0.012)], e=4, z=tuple(v + 0.02 for v in zh), region="gloves")
            k.cone(f"glove-thumb-{sfx}", f"thumb-{sfx}", "white", (0.012, 0.815, z), (0.052, 0.763, z), 0.014, 0.012, z=tuple(v + 0.03 for v in zh), role="detail")
        elif not sign:
            k.loft(f"glove-{sfx}", f"hand-{sfx}", "white", "y", [(-0.012, 0.862, z, 0.04, 0.03), (-0.014, 0.65, z, 0.034, 0.018)], e=4, z=zh, role="detail")
        if fine:
            k.cone(f"glove-thumbtip-{sfx}", f"thumbtip-{sfx}", "white", (0.05, 0.766, z), (0.07, 0.732, z), 0.012, 0.008, z=tuple(v + 0.04 for v in zh), role="detail")
            for i, x in enumerate((-0.034, -0.014, 0.006)):
                k.cone(f"glove-line-{i + 1}-{sfx}", f"fingers-{sfx}", "black", (x, 0.752, z - 0.017 * s), (x, 0.694, z - 0.015 * s), 0.004, 0.003, z=(zh[0] + 0.05 if near else None, None, None))
            k.loft(f"glove-hem-{sfx}", f"hand-{sfx}", "black", "y", [(-0.012, 0.858, z, 0.042, 0.032), (-0.012, 0.846, z, 0.043, 0.031)], e=4, z=(zh[0] + 0.06, zh[1] + 0.06, None), role="texture")
    k.mat("wool")
    hip = [(-0.006, 0.84, 0, 0.146, 0.196), (-0.004, 1.03, 0, 0.142, 0.19)]
    waist = [(-0.002, 0.975, 0, 0.136, 0.176), (0.002, 1.2, 0, 0.134, 0.174)]
    chest = two([(0.004, 1.14, 0, 0.136, 0.176), (0.01, 1.33, 0, 0.142, 0.19), (0.004, 1.44, 0, 0.13, 0.186), (-0.004, 1.48, 0, 0.1, 0.15)]) if mid else [(0.004, 1.14, 0, 0.138, 0.178), (0.01, 1.36, 0, 0.142, 0.19), (-0.004, 1.48, 0, 0.1, 0.15)]
    for sfx, s in (("l", 1), ("r", -1)):
        skirt = [(-0.008, 0.9 if not sign else 1.0, 0.09 * s, 0.146, 0.11), (-0.012, 0.61, 0.093 * s, 0.154, 0.121)]
        k.loft(f"coat-skirt-{sfx}", "pelvis", "black", "y", skirt, e=5, z=(3.5 if s > 0 else 3.9, 2.0, 1.0), region="coat-torso")
        if mid and s < 0:
            k.loft("coat-skirt-rim", "pelvis", "white", "y", rim(skirt), e=8, z=(4.0, 2.05, None), role="texture")
        if fine:
            k.cone(f"coat-pocket-{sfx}", "pelvis", "white", (0.143, 0.874, 0.075 * s), (0.144, 0.866, 0.158 * s), 0.004, 0.002, z=(None, 2.4, None))
    if not sign:
        k.loft("coat-hip", "pelvis", "black", "y", hip, e=4, z=(3.6, 2.1, 1.1), region="coat-torso")
    k.loft("coat-waist", "lumbar", "black", "y", waist, e=4, z=(3.7, 2.2, 1.2), region="coat-torso")
    k.loft("coat-chest", "thorax", "black", "y", chest, e=4, z=(3.8, 2.3, 1.9), region="coat-torso")
    if mid:
        k.loft("coat-chest-rim", "thorax", "white", "y", rim(chest[:3] if fine else [chest[0], (0.01, 1.4, 0, 0.14, 0.188)]), e=8, z=(3.85, 2.35, None), role="texture")
        k.loft("coat-waist-rim", "lumbar", "white", "y", rim(waist), e=8, z=(3.86, 2.36, None), role="texture")
    if fine:
        for sfx, s in (("l", 1), ("r", -1)):
            k.cone(f"coat-lapel-{sfx}", "thorax", "white", (0.136, 1.45, 0.06 * s), (0.155, 1.3, 0.006 * s), 0.006, 0.002, z=(None, 2.5, None))
            for i, y in enumerate((1.27, 1.19)):
                k.loft(f"coat-button-{i + 1}-{sfx}", "thorax", "white", "x", [(0.13, y, 0.05 * s, 0.011, 0.011), (0.153, y, 0.05 * s, 0.011, 0.011)], e=2, z=(None, 2.5, None), role="detail")
        k.cone("coat-front", "thorax", "white", (0.154, 1.3, 0.004), (0.146, 1.15, 0.004), 0.004, 0.002, z=(None, 2.5, None))
    k.mat("knit-hat")
    scarf = [(-0.011, 1.446, 0, 0.1, 0.095), (-0.011, 1.5, 0, 0.101, 0.095), (-0.011, 1.553, 0, 0.094, 0.088)]
    k.loft("scarf", "thorax", "white", "y", scarf if mid else [scarf[0], scarf[2]], z=(4.2, 2.6, 2.0), region="scarf", role=small)
    if mid:
        end = [(0.118, 1.47, 0.052, 0.022, 0.04), (0.143, 1.262, 0.052, 0.016, 0.042)]
        k.loft("scarf-end", "thorax", "white", "y", end, e=5, z=(4.3, 2.7, 1.96), role="detail")
        k.loft("scarf-shade", "thorax", "tone-light", "y", band(scarf[:2]), e=8, z=(4.25, 2.65, None), role="texture")
        k.loft("scarf-stripe-1", "thorax", "black", "y", [(-0.011, 1.492, 0, 0.1025, 0.0965), (-0.011, 1.506, 0, 0.1025, 0.0965)], z=(4.26, 2.66, None), role="texture")
    if fine:
        k.loft("scarf-stripe-2", "thorax", "black", "y", [(-0.011, 1.456, 0, 0.1015, 0.0965), (-0.011, 1.468, 0, 0.1015, 0.0965)], z=(4.27, 2.67, None), role="texture")
        k.loft("scarf-end-stripe", "thorax", "black", "y", [(0.14, 1.318, 0.052, 0.019, 0.044), (0.141, 1.302, 0.052, 0.019, 0.044)], e=5, z=(4.35, 2.75, None), role="texture")
        for i, dz in enumerate((-0.03, 0.0, 0.03)):
            k.cone(f"scarf-fringe-{i + 1}", "thorax", "white", (0.143, 1.268, 0.052 + dz), (0.146, 1.226, 0.052 + dz * 1.3), 0.011, 0, z=(4.28, 2.68, None), role="detail")
    k.mat("skin")
    if not sign:
        k.loft("neck", "neck", "white", "y", [(-0.035, 1.47, 0, 0.05, 0.048), (-0.012, 1.6, 0, 0.046, 0.044)], e=2.5, z=(3.75, 2.4, None), region="face", role=small)


def beanie(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    role = "body" if mid else "detail"
    k.mat("knit-hat")
    dome = [(-0.008, HY + 0.03, 0, 0.105, 0.085), (-0.008, HY + 0.09, 0, 0.102, 0.083), (-0.01, HY + 0.14, 0, 0.07, 0.058), (-0.012, HY + 0.165, 0, 0.03, 0.026)]
    k.loft("beanie", "head", "tone-light" if mid else "white", "y", dome if mid else [(-0.008, HY + 0.02, 0, 0.108, 0.088), dome[1], (-0.012, HY + 0.165, 0, 0.044, 0.038)], e=2.5, z=(5.5, 5.5, 3.5), region="beanie", role=role)
    if not sign:
        k.loft("beanie-shade", "head", "tone-dark" if mid else "black", "y", [(0.054, HY + 0.085, 0.048, 0.042, 0.036), (0.05, HY + 0.11, 0.044, 0.04, 0.034), (0.03, HY + 0.145, 0.026, 0.03, 0.026)] if mid else [(0.056, HY + 0.024, 0.046, 0.046, 0.04), (0.03, HY + 0.15, 0.024, 0.03, 0.026)], e=8, z=(5.6, 5.6, None), role="texture")
        k.pl("beanie-shade", "head", P([(0.097, 0.0), (0.08, -0.058), (0.03, -0.083), (-0.03, -0.085), (0.016, -0.06), (0.056, -0.026)]), "tone-dark" if mid else "black", role="texture", z=3.6)
    if mid:
        k.loft("beanie-cuff", "head", "white", "y", [(-0.008, HY + 0.018, 0, 0.111, 0.092), (-0.008, HY + 0.086, 0, 0.111, 0.092)], e=3, z=(5.52, 5.52, 3.45), region="beanie")
    if fine:
        for i, x in enumerate((-0.07, -0.03, 0.01, 0.05, 0.085)):
            k.el(f"beanie-rib-{i + 1}", "head", K([(x - 0.004, HY + 0.022), (x, HY + 0.05), (x - 0.002, HY + 0.082)], 0.006, peak=0.5), "black", role="texture", z=5.7)
        for i, x in enumerate((-0.066, -0.034, 0.0, 0.034, 0.066)):
            k.fr(f"beanie-rib-{i + 1}", "head", K([(x * 1.04, HY + 0.022), (x, HY + 0.05), (x * 1.02, HY + 0.082)], 0.006, peak=0.5), "black", role="texture", z=5.7)
        k.cone("beanie-tip", "head", "tone-light", (-0.012, HY + 0.158, 0), (-0.03, HY + 0.186, 0), 0.016, 0, z=(5.45, 5.45, 3.55), role="detail")


def hair(k, scale):
    count = {"50": 7, "100": 3, "200": 2, "500": 3}[scale]
    k.mat("hair")
    if scale in ("50", "100"):
        k.ball("hair-nape", "head", "black", (HX - 0.05, HY - 0.004, 0), (0.046, 0.05, 0.07))
    tips = [((-0.12, -0.062, 0.0), 0.03), ((-0.098, -0.088, 0.04), 0.026), ((-0.098, -0.088, -0.04), 0.026), ((-0.074, -0.074, 0.066), 0.022), ((-0.074, -0.074, -0.066), 0.022), ((0.022, -0.074, 0.074), 0.016), ((0.022, -0.074, -0.074), 0.016)]
    for i, (tip, r) in enumerate(tips[:count]):
        lock = i >= 5
        base = (HX + 0.012, HY + 0.02, tip[2]) if lock else (HX - 0.05, HY + 0.012, tip[2] * 0.7)
        k.cone(f"hair-spike-{i + 1}", "head", "black", base, (HX + tip[0], HY + tip[1], tip[2]), r if scale != "500" else r * 1.2, 0, z=(5.3, None if not lock else 5.3, 3.3), role="body")


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.058, -0.093), (0.0, -0.075), (-0.03, -0.04), (-0.06, 0.0), (-0.06, 0.04), (0.095, 0.04), (0.1, 0.01), (0.122, -0.022), (0.102, -0.03), (0.105, -0.045), (0.098, -0.054), (0.1, -0.068), (0.09, -0.086, "s")])), "white", z=5, region="face")
    k.el("mouth", "head", K(e([(0.076, -0.058), (0.09, -0.06), (0.1, -0.055)]), 0.005, peak=0.7), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.048, 0.002), (0.078, 0.006), (0.102, -0.008)]), 0.011, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.084, HY - 0.014, 0.01, 0.015), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.081, HY - 0.009, 0.004, 0.0045), "white", role="texture", z=5.3)
    k.el("brow", "head", K(e([(0.06, 0.016), (0.086, 0.014), (0.1, 0.006)]), 0.005, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.012, 0.012), (0.004, 0.02, "s"), (0.012, -0.004, "s"), (0.002, -0.034), (-0.012, -0.024)])), "white", role="detail", z=5.25)
    k.fr("face", "head", G(f([(0, -0.095), (0.045, -0.068), (0.07, -0.02, "s"), (0.074, 0.03, "s"), (0.07, 0.045), (-0.07, 0.045), (-0.074, 0.03, "s"), (-0.07, -0.02, "s"), (-0.045, -0.068)])), "white", z=5, region="face")
    k.fr("nose", "head", P(f([(0.0, -0.026), (0.01, -0.046), (-0.002, -0.042)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.02, -0.066), (0, -0.07), (0.02, -0.065)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.066, 0.0), (s * 0.04, 0.006), (s * 0.014, -0.006)]), 0.011, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.038, HY - 0.014, 0.012, 0.016), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.038 - 0.004, HY - 0.009, 0.0045, 0.005), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K(f([(s * 0.068, 0.016), (s * 0.04, 0.017), (s * 0.016, 0.008)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.05, HY - 0.09, 0, 0.022, 0.018), (HX + 0.03, HY - 0.06, 0, 0.056, 0.05), (HX + 0.004, HY - 0.01, 0, 0.092, 0.074), (HX, HY + 0.06, 0, 0.094, 0.076), (HX, HY + 0.13, 0, 0.07, 0.06)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.094, HY - 0.02, 0), (HX + 0.122, HY - 0.024, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.082, HY - 0.062, 0), (0.007, 0.003, 0.02), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX - 0.004, HY - 0.008, 0.076 * s), (0.014, 0.028, 0.009), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.087, HY - 0.014, 0.038 * s), (0.008, 0.016, 0.012), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.0935, HY - 0.009, 0.038 * s - 0.004), (0.004, 0.005, 0.0045), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.087, HY + 0.003, 0.04 * s), (0.011, 0.006, 0.028), rot=[("y", -22 * s), ("x", 12 * s)], role="texture")


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid = scale == "100"
    role = "body" if mid else "detail"
    k.mat("skin")
    if scale == "500":
        k.el("face", "head", P(e([(0.058, -0.093), (-0.03, -0.07), (-0.06, 0.03), (0.095, 0.03), (0.118, -0.02)])), "white", z=5, role="detail")
        k.fr("face", "head", P(f([(0, -0.095), (0.06, -0.05), (0.074, 0.03), (-0.074, 0.03), (-0.06, -0.05)])), "white", z=5, role="detail")
        k.loft("face", "head", "white", "y", [(HX + 0.05, HY - 0.09, 0, 0.03, 0.026), (HX + 0.006, HY - 0.01, 0, 0.094, 0.074), (HX, HY + 0.05, 0, 0.09, 0.074)], e=2.5, z=None)
        return
    k.el("face", "head", P(e([(0.058, -0.093), (0.0, -0.075), (-0.03, -0.04), (-0.06, 0.0), (-0.06, 0.04), (0.095, 0.04), (0.1, 0.008), (0.122, -0.022), (0.102, -0.034), (0.098, -0.07)])), "white", z=5, region="face", role=role)
    k.fr("face", "head", P(f([(0, -0.095), (0.047, -0.066), (0.072, -0.02), (0.074, 0.045), (-0.074, 0.045), (-0.072, -0.02), (-0.047, -0.066)])), "white", z=5, region="face", role=role)
    if mid:
        k.el("eye", "head", P(e([(0.046, 0.01), (0.104, -0.002), (0.094, -0.034), (0.07, -0.032)])), "black", role="texture", z=5.2)
        k.fr("nose", "head", P(f([(0.0, -0.028), (0.012, -0.052), (-0.003, -0.046)])), "black", role="texture", z=5.2)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(f([(s * 0.068, 0.01), (s * 0.012, -0.004), (s * 0.024, -0.036), (s * 0.052, -0.034)])), "black", role="texture", z=5.2)
    else:
        k.el("eye", "head", P(e([(0.044, 0.006), (0.104, 0.006), (0.106, -0.028), (0.054, -0.028)])), "black", role="texture", z=5.2)
        k.fr("eye", "head", P(f([(-0.066, 0.006), (0.066, 0.006), (0.062, -0.03), (0.02, -0.03), (0, -0.014), (-0.02, -0.03), (-0.062, -0.03)])), "black", role="texture", z=5.2)
    k.loft("face", "head", "white", "y", [(HX + 0.05, HY - 0.09, 0, 0.022, 0.018), (HX + 0.004, HY - 0.01, 0, 0.092, 0.074), (HX, HY + 0.08, 0, 0.09, 0.074)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (HX + 0.092, HY - 0.018, 0), (HX + 0.122, HY - 0.024, 0), 0.015, 0, role="detail")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (HX + 0.085, HY - 0.012, 0.04 * s), (0.009, 0.022, 0.028), rot=[("y", -22 * s), ("x", 12 * s)], role="detail")
    else:
        k.box("eye", "head", "black", (HX + 0.084, HY - 0.012, 0), (0.03, 0.034, 0.13), role="texture")


def toddler(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    small = "body" if mid else "detail"
    k.mat("padded-suit")
    for sfx, s, ze, zp in (("l", 1, 6.6, 2.3), ("r", -1, 7.8, 2.32)):
        z = TZ + 0.05 * s
        thigh = two([(0.135, 0.878, z, 0.056, 0.05), (0.03, 0.878, z, 0.06, 0.056), (-0.12, 0.878, z, 0.05, 0.05)])
        shank = [(-0.05, 0.88, z, 0.05, 0.047), (-0.2, 0.88, z, 0.044, 0.042)]
        k.loft(f"toddler-thigh-{sfx}", f"toddler-thigh-{sfx}", "white", "x", thigh, z=(ze, 8.0, zp), region="toddler-suit", role=small)
        k.loft(f"toddler-shank-{sfx}", f"toddler-shank-{sfx}", "white", "x", shank, z=(ze + 0.01, 8.1, zp - 0.1), region="toddler-suit", role=small)
        if mid:
            k.loft(f"toddler-thigh-shade-{sfx}", f"toddler-thigh-{sfx}", "tone-light", "x", tband(thigh), e=8, z=(ze + 0.05 if s < 0 else None, 8.05, None), role="texture")
        if fine:
            k.loft(f"toddler-thigh-quilt-{sfx}", f"toddler-thigh-{sfx}", "black", "x", [(0.012, 0.878, z, 0.0605, 0.0565), (0.004, 0.878, z, 0.0605, 0.0565)], z=(ze + 0.06 if s < 0 else None, 8.06, None), role="texture")
        k.mat("rubber")
        if not sign:
            k.loft(f"toddler-boot-shaft-{sfx}", f"toddler-shank-{sfx}", "black", "x", [(-0.158, 0.881, z, 0.047, 0.044), (-0.262, 0.881, z, 0.047, 0.044)], z=(ze + 0.02, 8.2, zp - 0.09), region="toddler-boots")
        if mid:
            k.loft(f"toddler-boot-{sfx}", f"toddler-foot-{sfx}", "black", "y", [(-0.252, 0.925, z, 0.033, 0.036), (-0.252, 0.86, z, 0.033, 0.037), (-0.262, 0.77, z, 0.022, 0.034)], z=(ze + 0.03, 8.21, zp - 0.08), region="toddler-boots")
            k.loft(f"toddler-boot-sole-{sfx}", f"toddler-foot-{sfx}", "white", "y", [(-0.2895, 0.925, z, 0.0075, 0.037), (-0.2895, 0.768, z, 0.0075, 0.035)], e=6, z=(ze + 0.04, 8.22, zp - 0.07), role="detail")
        else:
            k.loft(f"toddler-boot-{sfx}", f"toddler-foot-{sfx}", "black", "y", [(-0.257, 0.925, z, 0.04, 0.037), (-0.268, 0.768, z, 0.029, 0.035)], z=(ze + 0.03, 8.21, zp - 0.08))
        k.mat("padded-suit")
        z = TZ + 0.09 * s
        za = (6.5 if s > 0 else 8.0, 7.4, 2.7)
        sleeve = two([(0.37, 0.875, z, 0.04, 0.04), (0.3, 0.875, z, 0.042, 0.04), (0.19, 0.875, z, 0.038, 0.038)])
        k.loft(f"toddler-sleeve-{sfx}", f"toddler-arm-{sfx}", "white", "x", sleeve, z=za, region="toddler-suit", role=small)
        k.loft(f"toddler-forearm-{sfx}", f"toddler-forearm-{sfx}", "white", "x", [(0.235, 0.875, z, 0.036, 0.036), (0.105, 0.875, z, 0.034, 0.034)] if not sign else [(0.235, 0.875, z, 0.036, 0.036), (0.026, 0.873, z, 0.03, 0.026)], z=tuple(v + 0.01 for v in za), region="toddler-suit", role=small)
        if mid:
            k.loft(f"toddler-sleeve-shade-{sfx}", f"toddler-arm-{sfx}", "tone-light", "x", tband(sleeve), e=8, z=(za[0] + 0.05 if s < 0 else None, za[1] + 0.05, None), role="texture")
        if fine:
            k.loft(f"toddler-sleeve-quilt-{sfx}", f"toddler-arm-{sfx}", "black", "x", [(0.286, 0.875, z, 0.0425, 0.0405), (0.278, 0.875, z, 0.0425, 0.0405)], z=(za[0] + 0.06 if s < 0 else None, za[1] + 0.06, None), role="texture")
        k.mat("knit-hat")
        if not sign:
            k.loft(f"toddler-mitten-{sfx}", f"toddler-hand-{sfx}", "black", "x", two([(0.112, 0.873, z, 0.034, 0.027), (0.07, 0.873, z, 0.036, 0.028), (0.024, 0.873, z, 0.02, 0.018)]), z=tuple(v + 0.1 for v in za), region="toddler-mittens")
        if fine:
            k.cone(f"toddler-mitten-thumb-{sfx}", f"toddler-hand-{sfx}", "black", (0.09, 0.85, z), (0.062, 0.829, z), 0.012, 0.008, z=tuple(v + 0.11 for v in za), role="detail")
            k.loft(f"toddler-mitten-cuff-{sfx}", f"toddler-hand-{sfx}", "white", "x", [(0.114, 0.873, z, 0.036, 0.03), (0.1, 0.873, z, 0.037, 0.03)], z=(za[0] + 0.12, za[1] + 0.12, None), role="texture")
        k.mat("padded-suit")
    suit = [(0.04, 0.868, TZ, 0.085, 0.098), (0.13, 0.864, TZ, 0.1, 0.106), (0.28, 0.866, TZ, 0.097, 0.104), (0.375, 0.874, TZ, 0.07, 0.08)] if mid else [(0.04, 0.866, TZ, 0.094, 0.104), (0.28, 0.866, TZ, 0.098, 0.105), (0.378, 0.874, TZ, 0.07, 0.08)]
    k.loft("toddler-suit", "toddler-torso", "white", "x", suit, z=(7.0, 7.0, 2.5), region="toddler-suit")
    if mid:
        k.loft("toddler-suit-shade", "toddler-torso", "tone-light", "x", tband(suit[1:3]), e=8, z=(None, 7.05, None), role="texture")
        k.loft("toddler-collar", "toddler-torso", "white", "x", [(0.35, 0.874, TZ, 0.06, 0.06), (0.41, 0.876, TZ, 0.056, 0.056)], z=(7.05, 7.1, 2.55), role="detail")
    if fine:
        for i, x in enumerate((0.14, 0.25)):
            ry, rz = (0.1005, 0.1065) if i == 0 else (0.0985, 0.1052)
            k.loft(f"toddler-quilt-{i + 1}", "toddler-torso", "black", "x", [(x, 0.8645 if i == 0 else 0.8655, TZ, ry, rz), (x + 0.008, 0.8645 if i == 0 else 0.8655, TZ, ry, rz)], z=(7.06, 7.06, None), role="texture")
        k.cone("toddler-zip", "toddler-torso", "black", (0.34, 0.782, TZ), (0.12, 0.761, TZ), 0.004, 0.003, z=(None, 7.07, None))
    k.mat("skin")
    if not sign:
        k.loft("toddler-neck", "toddler-neck", "white", "x", [(0.355, 0.876, TZ, 0.042, 0.042), (0.445, 0.876, TZ, 0.042, 0.042)], e=2.5, z=(7.02, 7.02, None), role=small)
    face = [(0.374, 0.862, TZ, 0.03, 0.03), (0.4, 0.872, TZ, 0.07, 0.058), (0.45, 0.877, TZ, 0.084, 0.066), (0.52, 0.877, TZ, 0.082, 0.064)]
    k.loft("toddler-head", "toddler-head", "white", "x", face if mid else [face[0], face[2], face[3]], e=2.5, z=(7.3, 7.3, 3.2), region="toddler-face", role=small)
    if mid:
        for sfx, s in (("l", 1), ("r", -1)):
            k.loft(f"toddler-eye-{sfx}", "toddler-head", "black", "y", [(0.431, 0.832, TZ + 0.032 * s, 0.004, 0.004), (0.431, 0.7965, TZ + 0.032 * s, 0.02, 0.0155)], e=2, z=(7.35 if s < 0 else None, 7.35, None), role="texture")
            if fine:
                k.loft(f"toddler-eye-glint-{sfx}", "toddler-head", "white", "y", [(0.439, 0.799, TZ + 0.032 * s - 0.005, 0.006, 0.005), (0.439, 0.7945, TZ + 0.032 * s - 0.005, 0.006, 0.005)], e=2, z=(7.36 if s < 0 else None, 7.36, None), role="texture")
        k.cone("toddler-nose", "toddler-head", "black", (0.409, 0.799, TZ), (0.403, 0.791, TZ), 0.004, 0.002, z=(7.35, 7.35, None))
    elif not sign:
        k.loft("toddler-eye", "toddler-head", "black", "z", [(0.43, 0.806, TZ - 0.052, 0.016, 0.014), (0.43, 0.806, TZ + 0.052, 0.016, 0.014)], e=4, z=(7.35, 7.35, None), role="texture")
    if fine:
        k.loft("toddler-mouth", "toddler-head", "black", "y", [(0.389, 0.83, TZ, 0.003, 0.011), (0.389, 0.8085, TZ, 0.003, 0.011)], e=2, z=(None, 7.35, None), role="texture")
        for i, dz in enumerate((-0.012, 0.0, 0.012)):
            k.cone(f"toddler-fringe-{i + 1}", "toddler-head", "black", (0.464, 0.802, TZ + dz), (0.44 + abs(dz), 0.789, TZ + dz * 0.6), 0.008, 0, z=(7.4, 7.4, None), role="body")
    k.mat("hair")
    if mid:
        for i, dz in enumerate((-0.03, 0.03)):
            k.cone(f"toddler-hair-{i + 1}", "toddler-head", "black", (0.474, 0.944, TZ + dz), (0.43, 0.966, TZ + dz * 1.2), 0.016, 0, z=(7.32, None, None), role="body")
    k.mat("knit-hat")
    hat = [(0.466, 0.8715, TZ, 0.0925, 0.0745), (0.53, 0.872, TZ, 0.088, 0.07), (0.57, 0.872, TZ, 0.06, 0.05), (0.59, 0.872, TZ, 0.025, 0.022)]
    k.loft("toddler-hat", "toddler-head", "black", "x", hat if mid else [(0.458, 0.8725, TZ, 0.0965, 0.08), hat[1], (0.59, 0.872, TZ, 0.036, 0.03)], e=2.5, z=(7.5, 7.5, 3.4), region="toddler-hat")
    if mid:
        k.loft("toddler-hat-cuff", "toddler-head", "white", "x", [(0.458, 0.8725, TZ, 0.0965, 0.08), (0.513, 0.8725, TZ, 0.0965, 0.08)], z=(7.52, 7.52, 3.38), region="toddler-hat")
        k.loft("toddler-hat-rim", "toddler-head", "white", "x", [(0.53, 0.872 + 0.6 * 0.088, TZ - 0.6 * 0.07, 0.022, 0.018), (0.57, 0.872 + 0.6 * 0.06, TZ - 0.6 * 0.05, 0.016, 0.013)], e=8, z=(7.55, None, None), role="texture")
    k.loft("toddler-pompom", "toddler-head", "white", "x", [(0.582, 0.872, TZ, 0.014, 0.014), (0.608, 0.872, TZ, 0.028, 0.028), (0.634, 0.872, TZ, 0.014, 0.014)], e=2, z=(7.6, 7.6, 3.5), role="detail")
    if mid:
        tips = [(0.646, 0.872, TZ), (0.625, 0.836, TZ), (0.625, 0.908, TZ), (0.618, 0.872, TZ + 0.036), (0.618, 0.872, TZ - 0.036), (0.59, 0.84, TZ + 0.02)]
        for i, tip in enumerate(tips[: 6 if fine else 3]):
            k.cone(f"toddler-pompom-spike-{i + 1}", "toddler-head", "white", (0.608, 0.872, TZ), tip, 0.014, 0, z=(7.58, 7.58, 3.48), role="detail")


def figure(k, scale):
    parent(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    hair(k, scale)
    beanie(k, scale)
    toddler(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
