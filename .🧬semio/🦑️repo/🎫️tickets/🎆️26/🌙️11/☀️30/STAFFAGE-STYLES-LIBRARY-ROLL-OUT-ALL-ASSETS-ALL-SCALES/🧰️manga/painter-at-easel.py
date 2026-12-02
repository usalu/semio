"""🎨️ Manga painter at the easel at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: a stooped old man with white hair spikes under a screentone flat cap, opaque round glasses, a white moustache, a screentone tweed jacket with a darker shadow plane and black elbow patches, black trousers with white rim lights, a white palette with ink dabs, a black brush and an A-frame easel that carries a white canvas with a spot-black back."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "painter-at-easel"
SCALES = ["50", "100", "200", "500"]
HX, HY = 0.132, 1.48
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the painter at the easel: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Limbs, jacket, cap, palette, brush, canvas and every easel member on its own bone are lofts, so painting, mixing and stepping back move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Malers an der Staffelei gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Jacke, Mütze, Palette, Pinsel, Leinwand und jedes Staffeleiglied auf eigenem Knochen sind Lofts, Malen, Mischen und Zurücktreten bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga old master: white hair spikes under a 50 % screentone flat cap with a black peak, round glasses whose lenses are opaque white with a diagonal glint stroke, bushy white brows and a spiky white moustache, a 20 % screentone tweed jacket with a 50 % shadow plane and black elbow patches, a black waistcoat wedge under a white collar, black trousers with a white rim towards the upper-left light, black shoes on white soles; a white palette with ink dabs, a black brush and a thin-lined white easel whose canvas shows a spot-black back.",
            "Ein alter Manga-Meister: weiße Haarstacheln unter einer Schiebermütze in 50-%-Rasterfolie mit schwarzem Schirm, runde Brille mit undurchsichtig weißen Gläsern und schrägem Glanzstrich, buschige weiße Brauen und stacheliger weißer Schnurrbart, Tweedjacke in 20-%-Rasterfolie mit 50-%-Schattenfläche und schwarzen Ellbogenflicken, schwarzer Westenkeil unter weißem Kragen, schwarze Hose mit weißem Saum zum Licht oben links, schwarze Schuhe auf weißen Sohlen; weiße Palette mit Tuscheklecksen, schwarzer Pinsel und dünn umrissene weiße Staffelei, deren Leinwand eine flächenschwarze Rückseite zeigt.",
        ),
        "proportions": text(
            "Stooped stance, joints, limb lengths, the 1.87 m easel with its 22 mm legs, the 0.5 by 0.6 m canvas, the 0.4 m palette and the 0.3 m brush are the measured ones; the head is drawn slightly larger with a pointed chin.",
            "Gebeugte Haltung, Gelenke, Gliedmaßenlängen, die 1,87 m hohe Staffelei mit ihren 22-mm-Beinen, die Leinwand von 0,5 auf 0,6 m, die 0,4-m-Palette und der 0,3-m-Pinsel sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the hand is a mitten with a finger wedge on the finger bones and a thumb; the palette is a faceted plate; folds, lapels and pocket flaps are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die Hand ist ein Fäustling mit Fingerkeil auf den Fingerknochen und Daumen; die Palette ist eine facettierte Platte; Falten, Revers und Taschenklappen sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, the tweed weave, laces, the thumb hole of the palette, the brush ferrule and the wing nuts of the easel.", "Einzelne Finger, das Tweedmuster, Schnürsenkel, das Daumenloch der Palette, die Pinselzwinge und die Flügelmuttern der Staffelei."),
    },
    "100": {
        "essence": text(
            "The manga painter at 19 mm on paper: 50 % flat cap with black peak over three white hair spikes, the glasses two black discs, a white moustache, 20 % jacket with one 50 % shadow plane, black waistcoat wedge, black trousers with a white rim on the near leg, white palette, black brush, and the easel as black strokes at true width around a white canvas with a black back.",
            "Der Manga-Maler mit 19 mm auf dem Papier: Schiebermütze in 50 % mit schwarzem Schirm über drei weißen Haarstacheln, die Brille zwei schwarze Scheiben, weißer Schnurrbart, Jacke in 20 % mit einer 50-%-Schattenfläche, schwarzer Westenkeil, schwarze Hose mit weißem Saum am nahen Bein, weiße Palette, schwarzer Pinsel und die Staffelei als schwarze Striche in wahrer Breite um eine weiße Leinwand mit schwarzer Rückseite.",
        ),
        "proportions": text("Stance, joints, easel, canvas, palette and brush as measured; head as at 1:50.", "Haltung, Gelenke, Staffelei, Leinwand, Palette und Pinsel wie gemessen; Kopf wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the hand is a mitten with one finger wedge and a thumb; the easel members are solid black because a white lath with a contour would close up.", "Zwei Schnitte je Gliedmaßen-Loft; die Hand ist ein Fäustling mit einem Fingerkeil und Daumen; die Staffeleiglieder sind flächenschwarz, weil eine weiße Latte mit Kontur zulaufen würde."),
        "omitted": text("Brows, mouth, ears, lens glints, lapels, buttons, pocket flaps, elbow patches, the cap button, the stretcher bar and the palette dabs but two.", "Brauen, Mund, Ohren, Glanzstriche der Gläser, Revers, Knöpfe, Taschenklappen, Ellbogenflicken, Mützenknopf, Keilrahmenleiste und die Palettenkleckse bis auf zwei."),
    },
    "200": {
        "essence": text(
            "The painter at 9 mm: a black flat cap over a white hair tuft, the glasses one black dash, the jacket as the one 20 % screentone plane of the figure, black trousers and shoes, a thin-lined white palette, the brush and the easel as black strokes, the canvas white with a black back.",
            "Der Maler mit 9 mm: schwarze Schiebermütze über weißem Haarbüschel, die Brille ein schwarzer Balken, die Jacke als die eine 20-%-Rasterfläche der Figur, schwarze Hose und Schuhe, dünn umrissene weiße Palette, Pinsel und Staffelei als schwarze Striche, die Leinwand weiß mit schwarzer Rückseite.",
        ),
        "proportions": text("Stance, joints, easel, canvas and palette as measured; the easel legs keep their 22 mm and are never thickened.", "Haltung, Gelenke, Staffelei, Leinwand und Palette wie gemessen; die Staffeleibeine behalten ihre 22 mm und werden nie verdickt."),
        "simplified": text("One loft per limb segment; hand and fingers are one wedge; shoe and toe are one wedge each; cap and peak are one black wedge.", "Ein Loft je Gliedmaßenabschnitt; Hand und Finger sind ein Keil; Schuh und Zehe je ein Keil; Mütze und Schirm sind ein schwarzer Keil."),
        "omitted": text("Nose, moustache, collar, waistcoat, cuffs, socks, soles, thumbs, all shadow bands and rims and the palette dabs.", "Nase, Schnurrbart, Kragen, Weste, Manschetten, Socken, Sohlen, Daumen, alle Schattenbänder und Säume und die Palettenkleckse."),
    },
    "500": {
        "essence": text(
            "The painter as a sign of 3.7 mm: a black cap wedge on a white face wedge with a white hair tuft, a white jacket, spot-black legs and shoes, a white palette plate, and the easel as hairline black strokes carrying a white canvas with a black back.",
            "Der Maler als Zeichen von 3,7 mm: schwarzer Mützenkeil auf weißem Gesichtskeil mit weißem Haarbüschel, weiße Jacke, flächenschwarze Beine und Schuhe, weiße Palettenplatte und die Staffelei als haarfeine schwarze Striche mit weißer Leinwand und schwarzer Rückseite.",
        ),
        "proportions": text("Height, stoop, easel footprint, canvas and palette as measured; every easel member keeps its true section.", "Höhe, Beugung, Standfläche der Staffelei, Leinwand und Palette wie gemessen; jedes Staffeleiglied behält seinen wahren Querschnitt."),
        "simplified": text("One loft per limb segment with the shoe as one wedge; the jacket loses its screentone because it would be three dots wide.", "Ein Loft je Gliedmaßenabschnitt mit dem Schuh als einem Keil; die Jacke verliert ihre Rasterfolie, weil sie drei Punkte breit wäre."),
        "omitted": text("Every face detail, glasses, neck, easel brace and tray and all shadow planes but the canvas back.", "Jedes Gesichtsdetail, Brille, Hals, Staffeleistrebe und -ablage und alle Schattenflächen bis auf die Leinwandrückseite."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: a pointed face with proud white lenses on black rims, white brow and moustache cones, a white hair mass with seven spikes under a wedge-shaped 50 % cap with a black corner band and peak, a boxy 20 % jacket with proud 50 % corner bands and black elbow patches, black trousers with white rim bands, a faceted white palette with three ink dabs, a round black brush, and an easel of square white laths with a white canvas slab, a proud black back plate and an ink mountain on its face.",
            "Die Zeichnung als Körper: spitzes Gesicht mit vorstehenden weißen Gläsern auf schwarzen Fassungen, weiße Brauen- und Schnurrbartkegel, weiße Haarmasse mit sieben Stacheln unter keilförmiger 50-%-Mütze mit schwarzem Eckband und Schirm, kantige 20-%-Jacke mit vorstehenden 50-%-Eckbändern und schwarzen Ellbogenflicken, schwarze Hose mit weißen Saumbändern, facettierte weiße Palette mit drei Tuscheklecksen, runder schwarzer Pinsel und eine Staffelei aus kantigen weißen Latten mit weißer Leinwandplatte, vorstehender schwarzer Rückplatte und einem Tuscheberg auf der Bildseite.",
        ),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud, the canvas back 2 mm.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor, die Leinwandrückseite 2 mm."),
        "simplified": text("One loft per segment overlapping at the joints; spikes, thumbs, lapels and folds are cones; the painting is three thin plates.", "Ein Loft je Segment, an den Gelenken überlappend; Stacheln, Daumen, Revers und Falten sind Kegel; das Gemälde besteht aus drei dünnen Platten."),
        "omitted": text("Single fingers, laces, the thumb hole, the ferrule and the wing nuts.", "Einzelne Finger, Schnürsenkel, Daumenloch, Zwinge und Flügelmuttern."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: black lens discs, a white moustache, a white hair mass with three spikes under the 50 % cap wedge with black peak, the 20 % jacket with one proud 50 % corner band per mass, black trousers with a white rim, mitten hands with thumbs, and the easel as black laths at true section around the white canvas with its black back plate.", "Die 1:100-Zeichnung als Körper: schwarze Glasscheiben, weißer Schnurrbart, weiße Haarmasse mit drei Stacheln unter dem 50-%-Mützenkeil mit schwarzem Schirm, die 20-%-Jacke mit einem vorstehenden 50-%-Eckband je Masse, schwarze Hose mit weißem Saum, Fäustlingshände mit Daumen und die Staffelei als schwarze Latten in wahrem Querschnitt um die weiße Leinwand mit schwarzer Rückplatte."),
        "proportions": text("All measures as drawn; bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft; the painting is one ink peak.", "Zwei Schnitte je Gliedmaßen-Loft; das Gemälde ist ein Tuschegipfel."),
        "omitted": text("Brows, ears, lapels, buttons, pocket flaps, elbow patches and the stretcher bar.", "Brauen, Ohren, Revers, Knöpfe, Taschenklappen, Ellbogenflicken und Keilrahmenleiste."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: one black glasses band across a white face under a black cap wedge with a white hair mass of two spikes, the 20 % jacket, black legs and shoes, wedge hands, a white palette plate and black easel laths at true section with the white canvas and its black back plate.", "Die 1:200-Zeichnung als Körper: ein schwarzes Brillenband quer über weißem Gesicht unter schwarzem Mützenkeil mit weißer Haarmasse aus zwei Stacheln, die 20-%-Jacke, schwarze Beine und Schuhe, Keilhände, weiße Palettenplatte und schwarze Staffeleilatten in wahrem Querschnitt mit weißer Leinwand und schwarzer Rückplatte."),
        "proportions": text("All measures as drawn; the canvas back stands 8 mm proud.", "Alle Maße wie gezeichnet; die Leinwandrückseite steht 8 mm vor."),
        "simplified": text("One loft per segment; no shadow bands, the jacket carries the one tone.", "Ein Loft je Segment; keine Schattenbänder, die Jacke trägt den einen Ton."),
        "omitted": text("Nose, moustache, collar, waistcoat, cuffs, socks, soles, thumbs and the painting.", "Nase, Schnurrbart, Kragen, Weste, Manschetten, Socken, Sohlen, Daumen und das Gemälde."),
    },
    "500": {
        "essence": text("The sign as a body: black cap wedge, white face wedge, white hair mass, white jacket and arms, black legs with wedge shoes, white hand wedges and palette plate, black easel laths at true section and the white canvas with a black back plate.", "Das Zeichen als Körper: schwarzer Mützenkeil, weißer Gesichtskeil, weiße Haarmasse, weiße Jacke und Arme, schwarze Beine mit Keilschuhen, weiße Handkeile und Palettenplatte, schwarze Staffeleilatten in wahrem Querschnitt und die weiße Leinwand mit schwarzer Rückplatte."),
        "proportions": text("All measures as drawn; the canvas back stands 15 mm proud so it survives the ink hull.", "Alle Maße wie gezeichnet; die Leinwandrückseite steht 15 mm vor, damit sie die Tuschehülle übersteht."),
        "simplified": text("Two sections per loft; the ink hull is the shadow of the figure.", "Zwei Schnitte je Loft; die Tuschehülle ist der Schatten der Figur."),
        "omitted": text("Every face detail, glasses, neck, brace, tray and the painting.", "Jedes Gesichtsdetail, Brille, Hals, Strebe, Ablage und das Gemälde."),
    },
}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.82, 0.16)


def easel(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    wood, role = ("white", "detail") if fine else ("black", "detail")
    k.mat("oiled-beech")
    k.limb("easel-leg-back", "easel-leg-back", wood, [(0.0098, 0.0186, 0, 0.011, 0.0175), (1.86606, 0.0186, 0, 0.011, 0.0175)], e=10, z=(0.25, 0.2, 0.4), role=role, region="easel")
    k.limb("easel-leg-l", "easel-leg-l", wood, [(0, 0, 0, 0.011, 0.0175), (1.868, 0, 0, 0.011, 0.0175)], e=10, z=(0.2, 0.3, 0.3), role=role, region="easel")
    k.limb("easel-stay", "easel", wood, [(0.13, 0.85, 0, 0.0125, 0.011), (0.645, 0.85, 0, 0.0125, 0.011)], e=10, z=(0.3, None, 0.45), role=role, region="easel")
    if not sign:
        k.limb("easel-brace", "easel-brace", wood, [(0, 0, 0, 0.015, 0.011), (0.52, 0, 0, 0.015, 0.011)], e=10, z=(0.32, 0.35, 0.2), role=role, region="easel")
    k.limb("easel-mast", "easel-mast", wood, [(0, 0, 0, 0.0125, 0.0225), (1.459, 0, 0, 0.0125, 0.0225)], e=10, z=(0.35, 0.5, 0.9), role=role, region="easel")
    if fine:
        k.limb("easel-mast-shade", "easel-mast", "black", [(0.02, -0.009, 0.012, 0.0045, 0.012), (1.44, -0.009, 0.012, 0.0045, 0.012)], e=10, z=(0.36, 0.51, None), role="texture")
    k.mat("primed-canvas")
    proud = {"50": 0.002, "100": 0.004, "200": 0.008, "500": 0.015}[scale]
    k.limb("canvas", "canvas", "white", [(0, -0.011, 0, 0.011, 0.25), (0.6, -0.011, 0, 0.011, 0.25)], e=10, z=(0.45, 0.4, 0.8), role="body" if mid else "detail", region="canvas")
    k.limb("canvas-back", "canvas", "black", [(0.004, -0.017 - proud / 2, 0, 0.005 + proud / 2, 0.248), (0.596, -0.017 - proud / 2, 0, 0.005 + proud / 2, 0.248)], e=10, z=(0.46, 0.41, 0.81), role="texture")
    if fine:
        k.limb("stretcher", "canvas", "white", [(0.282, -0.0255, 0, 0.002, 0.236), (0.318, -0.0255, 0, 0.002, 0.236)], e=10, z=(None, 0.42, None), role="texture")
        k.limb("painting-sky", "canvas", "tone-light", [(0.05, 0.002, 0, 0.002, 0.212), (0.55, 0.002, 0, 0.002, 0.212)], e=10, z=None, role="texture")
        k.limb("painting-peak-low", "canvas", "black", [(0.05, 0.005, 0.1, 0.002, 0.1), (0.27, 0.005, 0.12, 0.002, 0.003)], e=10, z=None, role="texture")
        k.limb("painting-sun", "canvas", "black", [(0.42, 0.005, 0.11, 0.002, 0.004), (0.452, 0.005, 0.11, 0.002, 0.032), (0.484, 0.005, 0.11, 0.002, 0.004)], e=2, z=None, role="texture")
    if mid:
        k.limb("painting-peak", "canvas", "black", [(0.05, 0.005, -0.07, 0.002, 0.13), (0.4, 0.005, -0.05, 0.002, 0.003)], e=10, z=None, role="texture")
    k.mat("oiled-beech")
    if not sign:
        k.limb("easel-tray", "easel-tray", wood, [(0, 0, 0, 0.015, 0.035), (0.58, 0, 0, 0.015, 0.035)], e=10, z=(0.5, 0.6, 0.6), role=role, region="easel")
    k.limb("easel-leg-r", "easel-leg-r", wood, [(0, 0, 0, 0.011, 0.0175), (1.868, 0, 0, 0.011, 0.0175)], e=10, z=(7.5, 0.3, 0.3), role=role, region="easel")


def tools(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    k.mat("palette-plywood")
    plate = [(-0.04, 0, 0, 0.004, 0.03), (0.02, 0, -0.003, 0.004, 0.118), (0.13, 0, -0.003, 0.004, 0.143), (0.25, 0, -0.003, 0.004, 0.128), (0.325, 0, -0.002, 0.004, 0.078), (0.36, 0, 0, 0.004, 0.024)]
    k.limb("palette", "palette", "white", plate if mid else [plate[0], plate[2], plate[3], plate[5]], e=10, z=(0.58, 6.5, 1.5), role="body" if mid else "detail", region="palette")
    if mid:
        k.limb("dab-black", "palette", "black", [(0.178, 0.007, 0.085, 0.004, 0.004), (0.2, 0.007, 0.085, 0.005, 0.022), (0.222, 0.007, 0.085, 0.004, 0.004)], e=2, z=(0.59, 6.51, 1.51), role="texture")
        k.limb("dab-tone", "palette", "tone-dark", [(0.262, 0.007, 0.01, 0.004, 0.004), (0.286, 0.007, 0.01, 0.005, 0.024), (0.31, 0.007, 0.01, 0.004, 0.004)], e=2, z=(0.59, 6.51, 1.51), role="texture")
    if fine:
        k.limb("dab-small", "palette", "black", [(0.205, 0.006, -0.085, 0.003, 0.003), (0.22, 0.006, -0.085, 0.004, 0.015), (0.235, 0.006, -0.085, 0.003, 0.003)], e=2, z=(0.59, 6.51, 1.51), role="texture")
        k.limb("palette-edge", "palette", "black", [(0.03, -0.0055, -0.003, 0.0025, 0.11), (0.13, -0.0055, -0.003, 0.0025, 0.134), (0.25, -0.0055, -0.003, 0.0025, 0.12), (0.35, -0.0055, 0, 0.0025, 0.03)], e=10, z=None, role="texture")
    k.mat("lacquered-brush")
    k.limb("brush", "brush", "black", [(0, 0, 0, 0.004, 0.004), (0.12, 0, 0, 0.006, 0.006), (0.262, 0, 0, 0.0045, 0.0045)] if mid else [(0, 0, 0, 0.005, 0.005), (0.302, 0, 0, 0.005, 0.005)], e=2, z=(6.25, 7.3, 1.6), turn=False, role="texture" if mid else "detail", region="brush")
    if mid:
        k.limb("brush-tuft", "brush", "black", [(0.258, 0, 0, 0.005, 0.005), (0.282, 0, 0, 0.009, 0.009), (0.302, 0, 0, 0.0015, 0.0015)], e=2, z=(6.26, 7.31, 1.61), turn=False, role="texture")


def body(k, scale):
    fine, mid, sign = scale == "50", scale in ("50", "100"), scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    coat = "white" if sign else "tone-light"
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.09 * s
        k.mat("wool-trouser")
        thigh = two([(-0.012, 0.9, z, 0.1, 0.088), (-0.008, 0.7, z, 0.086, 0.078), (0.0, 0.47, z, 0.07, 0.066)])
        shank = two([(0.0, 0.53, z, 0.072, 0.064), (0.0, 0.3, z, 0.064, 0.056), (0.0, 0.15 if mid else 0.09, z, 0.054, 0.048)])
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", thigh, z=(ze, 1.0, 0.7), region="trousers")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", shank, z=(ze + 0.01, 1.01, 0.69), region="trousers")
        if mid:
            k.loft(f"thigh-rim-{sfx}", f"thigh-{sfx}", "white", "y", rim(thigh), e=8, z=(ze + 0.1 if near or fine else None, 1.1, None), role="texture")
            k.loft(f"shank-rim-{sfx}", f"shank-{sfx}", "white", "y", rim(shank), e=8, z=(ze + 0.11 if near or fine else None, 1.11, None), role="texture")
            k.mat("wool-sock")
            k.loft(f"sock-{sfx}", f"shank-{sfx}", "white", "y", [(0.0, 0.17, z, 0.046, 0.04), (0.0, 0.085, z, 0.044, 0.04)], z=(ze + 0.15, 1.15, None), role="detail")
        if fine:
            k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "white", (-0.06, 0.5, z - 0.062 * s), (0.03, 0.46, z - 0.064 * s), 0.006, z=(ze + 0.16 if near else None, None, None))
            k.cone(f"hem-fold-{sfx}", f"shank-{sfx}", "white", (0.045, 0.27, z - 0.052 * s), (0.01, 0.17, z - 0.05 * s), 0.005, z=(ze + 0.16 if near else None, None, None), d3=False)
        k.mat("leather-shoe")
        if mid:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", two([(-0.068, 0.062, z, 0.05, 0.046), (0.04, 0.06, z, 0.048, 0.05), (0.165, 0.04, z, 0.028, 0.05)]), e=3, z=(ze + 0.2, 1.2, 0.5), region=f"shoe-{sfx}")
            k.loft(f"toe-{sfx}", f"toe-{sfx}", "black", "x", two([(0.15, 0.04, z, 0.028, 0.05), (0.2, 0.034, z, 0.022, 0.046), (0.22, 0.026, z, 0.014, 0.034)]), e=3, z=(ze + 0.21, 1.22, 0.51), region=f"shoe-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.07, 0.009, z, 0.009, 0.05), (0.165, 0.009, z, 0.009, 0.052)], e=6, z=(ze + 0.25, 1.25, 0.49))
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.15, 0.007, z, 0.007, 0.052), (0.221, 0.007, z, 0.007, 0.036)], e=6, z=(ze + 0.26, 1.26, 0.495))
        elif not sign:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.07, 0.056, z, 0.056, 0.048), (0.165, 0.035, z, 0.035, 0.052)], e=3, z=(ze + 0.2, 1.2, 0.5))
            k.loft(f"toe-{sfx}", f"toe-{sfx}", "black", "x", [(0.15, 0.035, z, 0.035, 0.052), (0.221, 0.02, z, 0.02, 0.036)], e=3, z=(ze + 0.21, 1.22, 0.51))
        else:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "black", "x", [(-0.07, 0.056, z, 0.056, 0.05), (0.225, 0.028, z, 0.028, 0.042)], e=3, z=(ze + 0.2, 1.2, 0.5))
        z = 0.176 * s
        za = 6.0 if near else 0.6
        k.mat("tweed")
        upper = [(0.09, 1.405, z, 0.046, 0.046), (0.092, 1.345, z, 0.066, 0.059), (0.092, 1.2, z, 0.062, 0.057), (0.09, 1.02, z, 0.052, 0.05)] if fine else [(0.092, 1.39, z, 0.064, 0.058), (0.09, 1.02, z, 0.052, 0.05)]
        fore = two([(0.09, 1.09, z, 0.053, 0.05), (0.088, 0.98, z, 0.05, 0.046), (0.087, 0.835, z, 0.04, 0.036)])
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", coat, "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", coat, "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        if mid:
            k.loft(f"upper-arm-shade-{sfx}", f"arm-{sfx}", "tone-dark", "y", band(upper[1:] if fine else upper), e=8, z=(za + 0.1 if near else None, 4.7, None), role="texture")
            k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-dark", "y", band(fore), e=8, z=(za + 0.11 if near else None, 6.1, None), role="texture")
            k.mat("cotton-flannel")
            k.loft(f"cuff-{sfx}", f"forearm-{sfx}", "white", "y", [(0.088, 0.85, z, 0.039, 0.035), (0.088, 0.812, z, 0.037, 0.033)], z=(za + 0.2, 6.15, 1.25), role="detail")
        if fine:
            k.mat("tweed")
            k.loft(f"elbow-patch-{sfx}", f"forearm-{sfx}", "black", "y", [(0.054, 1.1, z, 0.02, 0.04), (0.052, 0.99, z, 0.018, 0.034)], e=5, z=(za + 0.15 if near else None, None, None), role="detail")
        k.mat("skin")
        zh = (za + 0.3, 7.2, 1.3)
        if mid:
            k.limb(f"palm-{sfx}", f"hand-{sfx}", "white", two([(-0.014, 0, 0, 0.03, 0.02), (0.04, 0.002, 0, 0.043, 0.019), (0.09, 0.002, 0, 0.04, 0.015)]), e=4, z=zh, region="hand-skin")
            if fine:
                k.limb(f"fingers-{sfx}", f"middle-proximal-{sfx}", "white", [(-0.004, -0.007, 0, 0.038, 0.012), (0.044, -0.007, 0, 0.035, 0.011)], e=4, z=tuple(v + 0.01 for v in zh), region="hand-skin")
                k.limb(f"fingertips-{sfx}", f"middle-middle-{sfx}", "white", [(0, -0.007, 0, 0.035, 0.011), (0.042, -0.007, 0, 0.027, 0.008)], e=4, z=tuple(v + 0.02 for v in zh), region="hand-skin")
            else:
                k.limb(f"fingers-{sfx}", f"middle-proximal-{sfx}", "white", [(-0.004, -0.007, 0, 0.038, 0.013), (0.074, -0.007, 0, 0.028, 0.009)], e=4, z=tuple(v + 0.01 for v in zh), region="hand-skin")
            k.cone(f"thumb-{sfx}", f"thumb-proximal-{sfx}", "white", (-0.036, 0, 0), (0.05, 0, 0), 0.013, 0.008, z=tuple(v + 0.03 for v in zh), role="detail", local=True)
        else:
            k.limb(f"hand-{sfx}", f"hand-{sfx}", "white", [(-0.014, 0, 0, 0.032, 0.022), (0.15, 0, 0, 0.03, 0.014)], e=4, z=zh, role=skin)
    k.mat("wool-trouser")
    if not sign:
        k.loft("seat", "pelvis", "black", "y", [(0.028, 0.76, 0, 0.134, 0.168), (0.028, 1.05, 0, 0.134, 0.166)], e=4, z=(3.6, 0.9, None), region="trousers")
    k.mat("tweed")
    skirt = [(0.036, 0.79, 0, 0.16, 0.187), (0.04, 0.96, 0, 0.16, 0.189), (0.045, 1.13, 0, 0.154, 0.189)]
    chest = [(0.048, 1.07, 0, 0.15, 0.19), (0.052, 1.25, 0, 0.152, 0.203), (0.07, 1.38, 0, 0.125, 0.19), (0.08, 1.438, 0, 0.085, 0.12)]
    if not fine:
        skirt, chest = [skirt[0], skirt[2]], [chest[0], chest[1], chest[3]] if not sign else [chest[0], chest[1], (0.075, 1.438, 0, 0.1, 0.15)]
    k.loft("jacket-skirt", "torso", coat, "y", skirt, e=4, z=(4.0, 4.0, 1.9), region="jacket")
    k.loft("jacket", "chest", coat, "y", chest, e=4, z=(4.01, 4.01, 1.95), region="jacket")
    if mid:
        k.loft("jacket-skirt-shade", "torso", "tone-dark", "y", band(skirt), e=8, z=(4.05, 4.05, None), role="texture")
        k.loft("jacket-shade", "chest", "tone-dark", "y", band(chest[:3] if fine else chest[:2]), e=8, z=(4.06, 4.06, None), role="texture")
        k.mat("wool-knit")
        k.loft("waistcoat", "chest", "black", "y", [(0.197, 1.15, 0, 0.012, 0.01), (0.2, 1.3, 0, 0.012, 0.042)], e=6, z=(None, 4.2, None), role="detail")
        k.mat("cotton-flannel")
        k.loft("shirt-front", "chest", "white", "y", [(0.2, 1.3, 0, 0.012, 0.042), (0.178, 1.4, 0, 0.012, 0.056)], e=6, z=(None, 4.21, None), role="detail")
        k.loft("shirt-collar", "neck", "white", "y", [(0.078, 1.4, 0, 0.066, 0.062), (0.094, 1.452, 0, 0.06, 0.056)], e=3, z=(4.3, 4.3, None), role="detail")
    if fine:
        k.mat("tweed")
        for sfx, s in (("l", 1), ("r", -1)):
            k.cone(f"lapel-{sfx}", "chest", "black", (0.208, 1.16, 0.008 * s), (0.17, 1.41, 0.075 * s), 0.008, 0.003, z=(None, 4.25, None))
            k.cone(f"pocket-flap-{sfx}", "torso", "black", (0.196, 0.985, 0.05 * s), (0.196, 0.99, 0.172 * s), 0.006, 0.003, z=(None, 4.25, None))
            k.cone(f"side-flap-{sfx}", "torso", "black", (0.19, 0.985, 0.19 * s), (0.08, 0.992, 0.192 * s), 0.006, 0.002, z=(4.25 if s < 0 else None, None, None))
        k.ball("jacket-button-high", "chest", "black", (0.205, 1.125, 0.012), (0.006, 0.011, 0.011), role="texture")
        k.ball("jacket-button-low", "torso", "black", (0.2, 1.03, 0.012), (0.006, 0.011, 0.011), role="texture")
        k.fr("jacket-button-high", "chest", E(0.012, 1.125, 0.011, 0.011), "black", role="texture", z=4.26)
        k.fr("jacket-button-low", "torso", E(0.012, 1.03, 0.011, 0.011), "black", role="texture", z=4.26)
        k.fr("jacket-front", "torso", K([(0.0, 1.15), (0.004, 0.97), (0.0, 0.8)], 0.007, peak=0.3), "black", role="texture", z=4.24)
    k.mat("skin")
    if not sign:
        k.loft("neck", "neck", "white", "y", [(0.072, 1.4, 0, 0.054, 0.05), (0.112, 1.5, 0, 0.05, 0.046)], e=2.5, z=(3.8, 3.8, None), region="face-skin", role=skin)


def cap(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    k.mat("cap-tweed")
    crown = [(HX - 0.092, HY + 0.1, 0, 0.03, 0.05), (HX - 0.04, HY + 0.106, 0, 0.05, 0.1), (HX + 0.05, HY + 0.097, 0, 0.048, 0.108), (HX + 0.146, HY + 0.074, 0, 0.022, 0.08)]
    if mid:
        k.loft("cap", "head", "tone-dark", "x", crown if fine else [crown[0], crown[1], crown[3]], e=2.5, z=(5.5, 5.5, 3.5), region="cap")
        k.loft("cap-shade", "head", "black", "x", [(HX + 0.0, HY + 0.07, 0.04, 0.02, 0.066), (HX + 0.14, HY + 0.062, 0.03, 0.012, 0.05)], e=8, z=(5.6, 5.6, None), role="texture")
        k.loft("cap-peak", "head", "black", "x", [(HX + 0.1, HY + 0.054, 0, 0.007, 0.086), (HX + 0.168, HY + 0.044, 0, 0.005, 0.05)], e=4, z=(5.55, 5.55, 3.4))
        k.pl("cap-shade", "head", P(at([(0.146, 0.0), (0.14, -0.07), (0.05, -0.106), (-0.04, -0.098), (0.02, -0.07), (0.09, -0.03)], HX, 0)), "black", role="texture", z=3.6)
    else:
        k.loft("cap", "head", "black", "x", [crown[0], crown[1], crown[3], (HX + 0.168, HY + 0.05, 0, 0.008, 0.05)], e=2.5, z=(5.5, 5.5, 3.5), role="detail")
    if fine:
        k.ball("cap-button", "head", "black", (HX + 0.0, HY + 0.156, 0), (0.014, 0.007, 0.014))
        k.el("cap-button", "head", E(HX + 0.0, HY + 0.156, 0.014, 0.007), "black", z=5.7)
        k.fr("cap-button", "head", E(0.0, HY + 0.156, 0.014, 0.007), "black", z=5.7)
        k.pl("cap-button", "head", E(HX + 0.0, 0.0, 0.014, 0.014), "black", z=3.7)
        k.el("cap-seam", "head", K(at([(0.0, 0.15), (0.07, 0.132), (0.14, 0.094)], HX, HY), 0.006, peak=0.3), "black", role="texture", z=5.65)
        k.cone("cap-seam-l", "head", "black", (HX + 0.0, HY + 0.152, 0), (HX + 0.1, HY + 0.11, 0.07), 0.005, 0.002, z=(None, None, 3.65))
        k.cone("cap-seam-r", "head", "black", (HX + 0.0, HY + 0.152, 0), (HX + 0.1, HY + 0.11, -0.07), 0.005, 0.002, z=(None, None, 3.65))


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.086, -0.098), (0.0, -0.062), (-0.05, -0.03), (-0.088, 0.03, "s"), (-0.08, 0.07), (0.11, 0.07), (0.115, 0.04), (0.118, 0.016), (0.134, -0.014), (0.114, -0.024), (0.116, -0.04), (0.108, -0.05), (0.112, -0.066), (0.106, -0.088, "s")])), "white", z=5, region="face-skin")
    k.el("mouth", "head", K(e([(0.084, -0.064), (0.1, -0.066), (0.111, -0.06)]), 0.005, peak=0.7), "black", role="texture", z=5.2)
    k.el("cheek-line", "head", K(e([(0.07, -0.02), (0.064, -0.045), (0.074, -0.066)]), 0.004, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.016, 0.026), (0.004, 0.036, "s"), (0.014, 0.01, "s"), (0.004, -0.028), (-0.012, -0.018)])), "white", role="detail", z=5.35)
    k.el("hair", "head", P(e([(-0.086, 0.066), (-0.108, 0.03), (-0.086, 0.028), (-0.104, -0.022), (-0.072, -0.012), (-0.078, -0.058), (-0.042, -0.032), (-0.03, 0.002), (-0.03, 0.04), (-0.006, 0.02), (0.006, 0.066)])), "white", z=5.3, region="hair")
    k.el("hair-stroke", "head", K(e([(-0.07, 0.05), (-0.064, 0.012), (-0.074, -0.02)]), 0.005, peak=0.4), "black", role="texture", z=5.32)
    k.el("glasses-temple", "head", K(e([(0.104, 0.014), (0.05, 0.02), (0.002, 0.016)]), 0.006, peak=0.3), "black", role="texture", z=5.36)
    k.el("glasses-rim", "head", E(HX + 0.107, HY + 0.004, 0.014, 0.026), "black", role="texture", z=5.4)
    k.el("glasses-lens", "head", E(HX + 0.107, HY + 0.004, 0.009, 0.02), "white", role="texture", z=5.41)
    k.el("brow", "head", P(e([(0.082, 0.04), (0.104, 0.05), (0.13, 0.036), (0.112, 0.034), (0.1, 0.036)])), "white", role="detail", z=5.45)
    k.el("moustache", "head", P(e([(0.098, -0.028), (0.136, -0.034), (0.12, -0.042), (0.13, -0.06), (0.104, -0.05), (0.086, -0.058), (0.09, -0.04)])), "white", role="detail", z=5.45)
    k.fr("face", "head", G(f([(0, -0.098), (0.05, -0.074), (0.078, -0.03, "s"), (0.082, 0.03, "s"), (0.08, 0.07), (-0.08, 0.07), (-0.082, 0.03, "s"), (-0.078, -0.03, "s"), (-0.05, -0.074)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(f([(0.0, -0.006), (0.012, -0.03), (-0.003, -0.026)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.02, -0.068), (0, -0.071), (0.02, -0.066)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    k.fr("glasses-bridge", "head", K(f([(-0.018, 0.012), (0, 0.018), (0.018, 0.012)]), 0.007, peak=0.5), "black", role="texture", z=5.38)
    k.fr("moustache", "head", P(f([(0, -0.03), (0.03, -0.034), (0.07, -0.062), (0.036, -0.05), (0.018, -0.056), (0, -0.046), (-0.018, -0.056), (-0.036, -0.05), (-0.07, -0.062), (-0.03, -0.034)])), "white", role="detail", z=5.45)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.08, 0.026), (s * 0.098, 0.032, "s"), (s * 0.102, -0.002, "s"), (s * 0.084, -0.03)])), "white", role="detail", z=4.95)
        k.fr(f"hair-{sfx}", "head", P(f([(s * 0.078, 0.066), (s * 0.112, 0.036), (s * 0.094, 0.03), (s * 0.108, -0.012), (s * 0.084, -0.004), (s * 0.072, 0.03)])), "white", z=4.9, region="hair")
        k.fr(f"glasses-rim-{sfx}", "head", E(s * 0.043, HY + 0.004, 0.03, 0.03), "black", role="texture", z=5.4)
        k.fr(f"glasses-lens-{sfx}", "head", E(s * 0.043, HY + 0.004, 0.023, 0.023), "white", role="texture", z=5.41)
        k.fr(f"glasses-glint-{sfx}", "head", K(f([(s * 0.043 - 0.014, -0.008), (s * 0.043, 0.006), (s * 0.043 + 0.012, 0.018)]), 0.005, peak=0.5), "black", role="texture", z=5.42)
        k.fr(f"brow-{sfx}", "head", P(f([(s * 0.012, 0.036), (s * 0.046, 0.054), (s * 0.09, 0.04), (s * 0.06, 0.036), (s * 0.03, 0.03)])), "white", role="detail", z=5.45)
    k.pl("hair", "head", P(at([(-0.07, 0.078), (-0.112, 0.05), (-0.094, 0.034), (-0.126, 0.004), (-0.096, -0.026), (-0.114, -0.05), (-0.07, -0.078), (-0.04, 0.0)], HX, 0)), "white", z=3.3, region="hair")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.086, HY - 0.094, 0, 0.022, 0.02), (HX + 0.06, HY - 0.066, 0, 0.054, 0.054), (HX + 0.022, HY - 0.02, 0, 0.093, 0.08), (HX + 0.014, HY + 0.04, 0, 0.094, 0.082), (HX + 0.014, HY + 0.074, 0, 0.086, 0.078)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.104, HY - 0.002, 0), (HX + 0.134, HY - 0.014, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.098, HY - 0.068, 0), (0.007, 0.003, 0.02), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX + 0.0, HY + 0.004, 0.084 * s), (0.015, 0.03, 0.01), role="detail")
        k.cap(f"brow-{sfx}", "head", "white", (HX + 0.113, HY + 0.036, 0.014 * s), (HX + 0.096, HY + 0.046, 0.086 * s), 0.009, 0.003, role="detail")
        k.cap(f"moustache-{sfx}", "head", "white", (HX + 0.118, HY - 0.038, 0.006 * s), (HX + 0.098, HY - 0.06, 0.068 * s), 0.011, 0.002, role="detail")
    k.mat("spectacle-frame")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"glasses-rim-{sfx}", "head", "black", (HX + 0.114, HY + 0.004, 0.043 * s), (0.005, 0.03, 0.03), rot=[("y", -14 * s)], role="detail")
        k.ball(f"glasses-lens-{sfx}", "head", "white", (HX + 0.1175, HY + 0.004, 0.043 * s), (0.004, 0.023, 0.023), rot=[("y", -14 * s)], role="texture")
        k.cap(f"glasses-glint-{sfx}", "head", "black", (HX + 0.121, HY - 0.006, 0.043 * s - 0.012), (HX + 0.121, HY + 0.018, 0.043 * s + 0.012), 0.003, 0.001, role="texture")
        k.cap(f"glasses-temple-{sfx}", "head", "black", (HX + 0.11, HY + 0.014, 0.074 * s), (HX + 0.004, HY + 0.018, 0.087 * s), 0.004, 0.003, role="texture")
    k.cap("glasses-bridge", "head", "black", (HX + 0.117, HY + 0.014, -0.016), (HX + 0.117, HY + 0.014, 0.016), 0.004, 0.004, role="texture")
    k.mat("hair")
    k.ball("hair", "head", "white", (HX - 0.046, HY + 0.012, 0), (0.05, 0.058, 0.086))
    for i, tip in enumerate([(-0.108, 0.03, 0.035), (-0.104, -0.022, -0.03), (-0.078, -0.058, 0.05), (-0.078, -0.058, -0.05), (-0.126, 0.006, 0.0), (-0.07, 0.03, 0.112), (-0.07, 0.03, -0.112)]):
        k.cap(f"hair-spike-{i + 1}", "head", "white", (HX - 0.046, HY + 0.012, tip[2] * 0.7), (HX + tip[0], HY + tip[1], tip[2]), 0.022, 0)


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid = scale == "100"
    role = "body" if mid else "detail"
    k.mat("skin")
    if scale == "500":
        k.el("face", "head", P(e([(0.086, -0.098), (-0.03, -0.06), (-0.05, 0.06), (0.11, 0.06), (0.134, -0.014)])), "white", z=5, role="detail")
        k.fr("face", "head", P(f([(0, -0.098), (0.07, -0.05), (0.082, 0.06), (-0.082, 0.06), (-0.07, -0.05)])), "white", z=5, role="detail")
        k.el("hair", "head", P(e([(-0.05, 0.066), (-0.122, 0.02), (-0.07, -0.05), (-0.03, 0.0)])), "white", z=5.3, role="detail")
        k.pl("hair", "head", P(at([(-0.07, 0.08), (-0.126, 0.0), (-0.07, -0.08)], HX, 0)), "white", z=3.3, role="detail")
        k.loft("face", "head", "white", "y", [(HX + 0.07, HY - 0.094, 0, 0.03, 0.03), (HX + 0.022, HY - 0.02, 0, 0.098, 0.082), (HX + 0.014, HY + 0.06, 0, 0.09, 0.08)], e=2.5, z=None)
        k.mat("hair")
        k.cap("hair", "head", "white", (HX - 0.03, HY + 0.02, 0), (HX - 0.122, HY - 0.0, 0), 0.05, 0)
        return
    k.el("face", "head", P(e([(0.086, -0.098), (0.0, -0.062), (-0.05, -0.03), (-0.088, 0.03), (-0.08, 0.07), (0.11, 0.07), (0.118, 0.016), (0.134, -0.014), (0.114, -0.026), (0.108, -0.07)])), "white", z=5, region="face-skin", role=role)
    k.fr("face", "head", P(f([(0, -0.098), (0.052, -0.072), (0.08, -0.03), (0.082, 0.07), (-0.082, 0.07), (-0.08, -0.03), (-0.052, -0.072)])), "white", z=5, region="face-skin", role=role)
    if mid:
        k.el("hair", "head", P(e([(-0.086, 0.066), (-0.112, 0.024), (-0.084, 0.02), (-0.1, -0.04), (-0.06, -0.022), (-0.03, 0.01), (-0.006, 0.066)])), "white", z=5.3, region="hair")
        k.el("glasses", "head", P(e([(0.0, 0.02), (0.09, 0.024), (0.098, 0.034), (0.122, 0.026), (0.12, -0.016), (0.096, -0.022), (0.09, 0.008), (0.0, 0.01)])), "black", role="texture", z=5.4)
        k.el("moustache", "head", P(e([(0.098, -0.028), (0.138, -0.036), (0.126, -0.064), (0.088, -0.056)])), "white", role="detail", z=5.45)
        k.fr("nose", "head", P(f([(0.0, -0.008), (0.012, -0.03), (-0.003, -0.026)])), "black", role="texture", z=5.2)
        k.fr("moustache", "head", P(f([(0, -0.032), (0.068, -0.064), (0.02, -0.056), (0, -0.046), (-0.02, -0.056), (-0.068, -0.064)])), "white", role="detail", z=5.45)
        k.fr("glasses", "head", P(f([(-0.076, 0.03), (-0.016, 0.03), (0, 0.02), (0.016, 0.03), (0.076, 0.03), (0.07, -0.022), (0.02, -0.022), (0, 0.006), (-0.02, -0.022), (-0.07, -0.022)])), "black", role="texture", z=5.4)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"hair-{sfx}", "head", P(f([(s * 0.078, 0.066), (s * 0.114, 0.03), (s * 0.09, 0.02), (s * 0.104, -0.016), (s * 0.076, 0.0)])), "white", z=4.9, region="hair")
        k.pl("hair", "head", P(at([(-0.07, 0.078), (-0.116, 0.044), (-0.096, 0.024), (-0.126, 0.0), (-0.096, -0.024), (-0.116, -0.044), (-0.07, -0.078), (-0.04, 0.0)], HX, 0)), "white", z=3.3, region="hair")
    else:
        k.el("hair", "head", P(e([(-0.07, 0.066), (-0.116, 0.02), (-0.08, 0.012), (-0.09, -0.046), (-0.04, -0.01), (-0.01, 0.066)])), "white", z=5.3, role="detail")
        k.el("glasses", "head", P(e([(0.04, 0.03), (0.12, 0.03), (0.122, -0.012), (0.05, -0.012)])), "black", role="texture", z=5.4)
        k.fr("glasses", "head", P(f([(-0.076, 0.03), (0.076, 0.03), (0.072, -0.014), (0.02, -0.014), (0, 0.006), (-0.02, -0.014), (-0.072, -0.014)])), "black", role="texture", z=5.4)
        k.pl("hair", "head", P(at([(-0.07, 0.078), (-0.124, 0.03), (-0.1, 0.0), (-0.124, -0.03), (-0.07, -0.078)], HX, 0)), "white", z=3.3, role="detail")
    k.loft("face", "head", "white", "y", [(HX + 0.086, HY - 0.094, 0, 0.022, 0.02), (HX + 0.022, HY - 0.02, 0, 0.093, 0.08), (HX + 0.014, HY + 0.074, 0, 0.086, 0.078)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (HX + 0.102, HY - 0.002, 0), (HX + 0.134, HY - 0.014, 0), 0.014, 0, role="detail")
        k.ball("moustache", "head", "white", (HX + 0.11, HY - 0.046, 0), (0.016, 0.014, 0.066), role="detail")
        k.mat("spectacle-frame")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"glasses-{sfx}", "head", "black", (HX + 0.112, HY + 0.004, 0.044 * s), (0.008, 0.027, 0.03), rot=[("y", -14 * s)], role="detail")
        k.mat("hair")
        k.ball("hair", "head", "white", (HX - 0.046, HY + 0.012, 0), (0.05, 0.058, 0.086))
        for i, tip in enumerate([(-0.112, 0.024, 0.0), (-0.1, -0.04, 0.04), (-0.1, -0.04, -0.04)]):
            k.cap(f"hair-spike-{i + 1}", "head", "white", (HX - 0.046, HY + 0.012, tip[2] * 0.7), (HX + tip[0], HY + tip[1], tip[2]), 0.03, 0)
    else:
        k.mat("spectacle-frame")
        k.box("glasses", "head", "black", (HX + 0.098, HY + 0.009, 0), (0.044, 0.042, 0.15), role="texture")
        k.mat("hair")
        k.ball("hair", "head", "white", (HX - 0.046, HY + 0.012, 0), (0.05, 0.058, 0.086), role="detail")
        for i, tip in enumerate([(-0.116, 0.02, 0.0), (-0.09, -0.046, 0.0)]):
            k.cap(f"hair-spike-{i + 1}", "head", "white", (HX - 0.046, HY + 0.012, 0), (HX + tip[0], HY + tip[1], tip[2]), 0.034, 0, role="detail")


def figure(k, scale):
    easel(k, scale)
    body(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    cap(k, scale)
    tools(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
