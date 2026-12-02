"""🛵️ Manga mobility scooter user at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: an old man with a white moustache under a spot-black knit cap with a white cuff, a white hooded fleece with a screentone shadow plane, black fingerless gloves, screentone jeans and white sneakers, seated on a scooter of white shells over a black base with a black seat, a black tiller, a screentone wire basket and black tyres around white rims."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "mobility-scooter-user"
SCALES = ["50", "100", "200", "500"]
HX, HY = -0.07, 1.336
STAR = [(0, 0.07), (-0.0165, 0.0227), (-0.0666, 0.0216), (-0.0266, -0.0087), (-0.0411, -0.0566), (0, -0.028), (0.0411, -0.0566), (0.0266, -0.0087), (0.0666, 0.0216), (0.0165, 0.0227)]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the mobility scooter user: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Rider, seat, shells, tiller, basket and the two wheel pairs are lofts on their own bones, so driving, parking, greeting and reaching into the basket move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Elektromobil-Fahrers gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Fahrer, Sitz, Schalen, Lenksäule, Korb und die beiden Radpaare sind Lofts auf eigenen Knochen, Fahren, Parken, Grüßen und der Griff in den Korb bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga grandfather on his scooter: a spot-black knit cap with a white ribbed cuff and one white glint, white tufts of hair at the nape and the temples, narrow eyes under heavy brows, a bushy white moustache, a white hooded fleece with black drawstrings and a 20 % screentone plane on the side away from the upper-left light, black fingerless gloves with white fingertips, 50 % screentone jeans with a spot-black plane, white sneakers on black soles; the scooter in white shells with black under-edges, a black battery, seat and backrest with white glints, black tubes, a 20 % screentone wire basket and black tyres around white rims with a five-point star.",
            "Ein Manga-Großvater auf seinem Elektromobil: flächenschwarze Strickmütze mit weißem Rippbund und einem weißen Glanzstrich, weiße Haarbüschel im Nacken und an den Schläfen, schmale Augen unter schweren Brauen, buschiger weißer Schnurrbart, weiße Kapuzen-Fleecejacke mit schwarzen Kordeln und einer 20-%-Rasterfläche auf der dem Licht von oben links abgewandten Seite, schwarze fingerlose Handschuhe mit weißen Fingerkuppen, Jeans in 50-%-Rasterfolie mit flächenschwarzer Schattenfläche, weiße Turnschuhe auf schwarzen Sohlen; das Elektromobil in weißen Schalen mit schwarzen Unterkanten, Batterie, Sitz und Lehne schwarz mit weißen Glanzstrichen, schwarze Rohre, Drahtkorb in 20-%-Rasterfolie und schwarze Reifen um weiße Felgen mit fünfzackigem Stern.",
        ),
        "proportions": text(
            "Seat height, joints, limb lengths, wheelbase of 0.92 m, wheel diameter of 250 mm, track, tiller rake and basket are the measured ones; the head is drawn slightly larger with a pointed chin and the eye band at 45 % of the face height.",
            "Sitzhöhe, Gelenke, Gliedmaßenlängen, Radstand von 0,92 m, Raddurchmesser von 250 mm, Spur, Neigung der Lenksäule und Korb sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn und dem Augenband auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the gloved hand is a fist with a thumb and one block of fingertips; shells, seat and basket are boxy lofts with a shadow band; tubes are black strokes at true width; folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die behandschuhte Hand ist eine Faust mit Daumen und einem Block Fingerkuppen; Schalen, Sitz und Korb sind kantige Lofts mit Schattenband; Rohre sind schwarze Striche in wahrer Breite; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, laces, the wire mesh, console buttons, tread, cables and the realistic gradients.", "Einzelne Finger, Schnürsenkel, das Drahtgeflecht, Konsolentasten, Profil, Kabel und die realistischen Verläufe."),
    },
    "100": {
        "essence": text(
            "The manga scooter rider at 15 mm on paper: black cap with white cuff, three white hair spikes, the eye a black wedge, a nose point and the white moustache wedge, white fleece with one 20 % band and a white hood, black glove mittens with a thumb, 50 % jeans with a black band, white sneakers on black soles; white shells with black under-edges, black seat, backrest, tubes and battery, the 20 % basket with a black rim, black tyres with a white rim and a black hub.",
            "Der Manga-Elektromobilfahrer mit 15 mm auf dem Papier: schwarze Mütze mit weißem Bund, drei weiße Haarstacheln, das Auge ein schwarzer Keil, eine Nasenspitze und der weiße Schnurrbartkeil, weiße Fleecejacke mit einem 20-%-Band und weißer Kapuze, schwarze Fäustlinge mit Daumen, 50-%-Jeans mit schwarzem Band, weiße Turnschuhe auf schwarzen Sohlen; weiße Schalen mit schwarzen Unterkanten, Sitz, Lehne, Rohre und Batterie schwarz, der 20-%-Korb mit schwarzem Rand, schwarze Reifen mit weißer Felge und schwarzer Nabe.",
        ),
        "proportions": text("Seat height, joints, wheelbase, wheels, tiller and basket as measured; head and eye band as at 1:50.", "Sitzhöhe, Gelenke, Radstand, Räder, Lenksäule und Korb wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the hand is a mitten with a thumb; one fold at the near elbow; the wheel is tyre, rim and hub.", "Zwei Schnitte je Gliedmaßen-Loft; die Hand ist ein Fäustling mit Daumen; eine Falte am nahen Ellbogen; das Rad besteht aus Reifen, Felge und Nabe."),
        "omitted": text("Mouth, brows, ears, glints, drawstrings, pocket, fingertips, heel rest, headlight glint, grips and the wheel star.", "Mund, Brauen, Ohren, Glanzstriche, Kordeln, Tasche, Fingerkuppen, Fersenstütze, Scheinwerferglanz, Griffe und der Radstern."),
    },
    "200": {
        "essence": text(
            "The rider at 7 mm: a black cap over a thin-lined white face with the eyes as one black dash and a white moustache wedge, a white fleece, black glove wedges, 50 % jeans as a local colour, white wedge shoes; the scooter as white shells over a black base, black seat and backrest, tiller, handlebar and armrests as black strokes at true width, the basket as the one 20 % screentone plane, black wheel discs with a white hub dot.",
            "Der Fahrer mit 7 mm: schwarze Mütze über dünn umrissenem weißem Gesicht mit den Augen als einem schwarzen Balken und weißem Schnurrbartkeil, weiße Fleecejacke, schwarze Handschuhkeile, 50-%-Jeans als Lokalfarbe, weiße Keilschuhe; das Elektromobil als weiße Schalen über schwarzem Unterbau, Sitz und Lehne schwarz, Lenksäule, Lenker und Armlehnen als schwarze Striche in wahrer Breite, der Korb als die eine 20-%-Rasterfläche, schwarze Radscheiben mit weißem Nabenpunkt.",
        ),
        "proportions": text("Seat height, joints, wheelbase, wheel diameter, track and basket as measured; tubes keep their true section and are never thickened.", "Sitzhöhe, Gelenke, Radstand, Raddurchmesser, Spur und Korb wie gemessen; Rohre behalten ihren wahren Querschnitt und werden nie verdickt."),
        "simplified": text("Hood and jacket are one loft each; hand and cuff are one wedge; shoe and toe are one wedge; the cap is one dome.", "Kapuze und Jacke sind je ein Loft; Hand und Bündchen sind ein Keil; Schuh und Spitze sind ein Keil; die Mütze ist eine Kuppel."),
        "omitted": text("Nose, hair tufts, cap cuff, collar, soles, shadow bands of rider and shells, tiller cover, seat post, headlight and all glints.", "Nase, Haarbüschel, Mützenbund, Kragen, Sohlen, Schattenbänder von Fahrer und Schalen, Säulenverkleidung, Sitzrohr, Scheinwerfer und alle Glanzstriche."),
    },
    "500": {
        "essence": text(
            "The rider as a sign of 3 mm: a black cap on a white face wedge, a white jacket between spot-black arms, spot-black legs, hands and shoes, on a scooter of one white shell plane over a black base with a black seat and backrest, a black tiller stroke, a white basket and four black wheels.",
            "Der Fahrer als Zeichen von 3 mm: schwarze Mütze auf weißem Gesichtskeil, weiße Jacke zwischen flächenschwarzen Armen, flächenschwarze Beine, Hände und Schuhe, auf einem Elektromobil aus einer weißen Schalenfläche über schwarzem Unterbau mit schwarzem Sitz und schwarzer Lehne, einem schwarzen Lenksäulenstrich, weißem Korb und vier schwarzen Rädern.",
        ),
        "proportions": text("Seat height, wheelbase, wheel diameter, track, backrest and basket as measured; the tiller keeps its true section.", "Sitzhöhe, Radstand, Raddurchmesser, Spur, Lehne und Korb wie gemessen; die Lenksäule behält ihren wahren Querschnitt."),
        "simplified": text("One loft per limb segment with the hand as the end of the forearm; the sleeves are spot black because a white sleeve of 0.2 mm would close up under its contour; jeans and basket lose their screentone because it would be three dots wide; handlebar and console are one black bar.", "Ein Loft je Gliedmaßenabschnitt mit der Hand als Ende des Unterarms; die Ärmel sind flächenschwarz, weil ein weißer Ärmel von 0,2 mm unter seiner Kontur zuliefe; Jeans und Korb verlieren ihre Rasterfolie, weil sie drei Punkte breit wäre; Lenker und Konsole sind ein schwarzer Balken."),
        "omitted": text("Every face detail, neck, hood, armrests, drive motor, heel rest, hubs and all shadow planes.", "Jedes Gesichtsdetail, Hals, Kapuze, Armlehnen, Antriebsmotor, Fersenstütze, Naben und alle Schattenflächen."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text("The drawing as a body: a pointed face with inset black eyes, a white moustache and white hair cones under a black cap dome on a white cuff ring, a boxy white fleece with a proud 20 % corner band, hood pouch and drawstring cones, black glove fists with white fingertip blocks, 50 % jeans with proud black bands, white sneakers on black sole slabs, and the scooter of white shell boxes with black under-edge slabs, black seat, backrest and tubes, a 20 % basket and black tyres with white rims and black star plates.", "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen, weißem Schnurrbart und weißen Haarkegeln unter schwarzer Mützenkuppel auf weißem Bundring, kantige weiße Fleecejacke mit vorstehendem 20-%-Eckband, Kapuzenbeutel und Kordelkegeln, schwarze Handschuhfäuste mit weißen Fingerkuppenblöcken, 50-%-Jeans mit vorstehenden schwarzen Bändern, weiße Turnschuhe auf schwarzen Sohlenplatten und das Elektromobil aus weißen Schalenquadern mit schwarzen Unterkantenplatten, Sitz, Lehne und Rohre schwarz, 20-%-Korb und schwarze Reifen mit weißen Felgen und schwarzen Sternplatten."),
        "proportions": text("All measures as drawn; shadow bands stand 2 to 6 mm proud, the wheel stars 4 mm.", "Alle Maße wie gezeichnet; Schattenbänder stehen 2 bis 6 mm vor, die Radsterne 4 mm."),
        "simplified": text("One loft per segment overlapping at the joints; tubes are capsules and round lofts; spikes, folds and glints are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Rohre sind Kapseln und runde Lofts; Stacheln, Falten und Glanzstriche sind Kegel."),
        "omitted": text("Single fingers, laces, wire mesh, console buttons and tread.", "Einzelne Finger, Schnürsenkel, Drahtgeflecht, Konsolentasten und Profil."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: cap dome on a cuff ring, three white hair cones, wedge eyes, a moustache block, white fleece with a proud 20 % band and a hood pouch, black mittens, 50 % jeans with black bands, white sneakers on black soles, white shells with black under-edges, black seat, backrest and tubes, the 20 % basket with a black rim, tyres with white rims and black hubs.", "Die Zeichnung 1:100 als Körper: Mützenkuppel auf Bundring, drei weiße Haarkegel, Keilaugen, Schnurrbartblock, weiße Fleecejacke mit vorstehendem 20-%-Band und Kapuzenbeutel, schwarze Fäustlinge, 50-%-Jeans mit schwarzen Bändern, weiße Turnschuhe auf schwarzen Sohlen, weiße Schalen mit schwarzen Unterkanten, Sitz, Lehne und Rohre schwarz, der 20-%-Korb mit schwarzem Rand, Reifen mit weißen Felgen und schwarzen Naben."),
        "proportions": text("All measures as drawn; shadow bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Schattenbänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft; nothing below 15 mm except the tubes at their true section.", "Zwei Schnitte je Gliedmaßen-Loft; nichts unter 15 mm außer den Rohren in wahrem Querschnitt."),
        "omitted": text("Mouth, brows, ears, drawstrings, pocket, fingertips, heel rest, grips and the wheel star.", "Mund, Brauen, Ohren, Kordeln, Tasche, Fingerkuppen, Fersenstütze, Griffe und der Radstern."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: a black cap dome on a white face with one black eye band and a moustache block, a white fleece, black glove wedges, 50 % jeans, white wedge shoes, white shells over a black base, black seat and backrest, tubes at true section, a 20 % basket box and black wheel discs with a white hub.", "Die Zeichnung 1:200 als Körper: schwarze Mützenkuppel auf weißem Gesicht mit einem schwarzen Augenband und Schnurrbartblock, weiße Fleecejacke, schwarze Handschuhkeile, 50-%-Jeans, weiße Keilschuhe, weiße Schalen über schwarzem Unterbau, Sitz und Lehne schwarz, Rohre in wahrem Querschnitt, ein 20-%-Korbquader und schwarze Radscheiben mit weißer Nabe."),
        "proportions": text("All measures as drawn; nothing below 30 mm except the tubes.", "Alle Maße wie gezeichnet; nichts unter 30 mm außer den Rohren."),
        "simplified": text("Two sections per loft; the wheels are plain round discs; no proud shadow plates.", "Zwei Schnitte je Loft; die Räder sind schlichte runde Scheiben; keine vorstehenden Schattenplatten."),
        "omitted": text("Nose, hair, cap cuff, collar, soles, tiller cover, seat post, headlight and all bands.", "Nase, Haare, Mützenbund, Kragen, Sohlen, Säulenverkleidung, Sitzrohr, Scheinwerfer und alle Bänder."),
    },
    "500": {
        "essence": text("The sign as a body: black cap dome, white face wedge, white jacket, black arms, legs, hands and shoes, white shell boxes over a black base, black seat and backrest, a black tiller, one black handlebar bar, a white basket box and four black wheel discs; the ink hull is the shadow.", "Das Zeichen als Körper: schwarze Mützenkuppel, weißer Gesichtskeil, weiße Jacke, schwarze Arme, Beine, Hände und Schuhe, weiße Schalenquader über schwarzem Unterbau, Sitz und Lehne schwarz, eine schwarze Lenksäule, ein schwarzer Lenkerbalken, ein weißer Korbquader und vier schwarze Radscheiben; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; nothing below 75 mm except the tiller at its true section.", "Alle Maße wie gezeichnet; nichts unter 75 mm außer der Lenksäule in wahrem Querschnitt."),
        "simplified": text("Two sections per loft; hand and forearm end are one solid; handlebar and console are one bar.", "Zwei Schnitte je Loft; Hand und Unterarmende sind ein Körper; Lenker und Konsole sind ein Balken."),
        "omitted": text("Every face detail, neck, hood, armrests, drive motor, hubs and all shadow plates.", "Jedes Gesichtsdetail, Hals, Kapuze, Armlehnen, Antriebsmotor, Naben und alle Schattenplatten."),
    },
}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def under(sections, a=0.62, k=0.36):
    return [(s[0], s[1] - a * s[3], s[2] + a * s[4], s[3] * k, s[4] * k) for s in sections]


def lband(sections, a=0.62, k=0.36):
    return [(s[0], s[1] - a * s[3], s[2] + a * s[4], s[3] * k, s[4] * k) for s in sections]


def wheels(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    for name, x, zf in (("rear", 0.0, 0.42), ("front", 0.92, 6.8)):
        bone = f"{name}-wheel"
        for sfx, s in (("l", 1), ("r", -1)):
            near = s < 0
            za, zb = (0.195, 0.275) if s > 0 else (-0.275, -0.195)
            k.mat("pu-tyre")
            k.loft(f"{name}-tyre-{sfx}", bone, "black", "z", [(x, 0.125, za, 0.125, 0.125), (x, 0.125, zb, 0.125, 0.125)], e=2, z=(6.8 if near else 0.2, zf, 0.2))
            if scale == "500":
                continue
            k.mat("aluminium-rim")
            face = 0.283 * s
            if mid:
                k.loft(f"{name}-rim-{sfx}", bone, "white", "z", [(x, 0.125, min(0.24 * s, face), 0.08, 0.08), (x, 0.125, max(0.24 * s, face), 0.08, 0.08)], e=2, z=(6.85 if near else None, None, None), role="detail")
                if fine:
                    k.el(f"{name}-star-{sfx}", bone, P([(x + px, 0.125 + py) for px, py in STAR]), "black", role="texture", z=6.9) if near else None
                    k.ext(f"{name}-star-{sfx}", bone, "black", "side", [(x + px, 0.125 + py) for px, py in STAR], min(0.27 * s, 0.287 * s), max(0.27 * s, 0.287 * s), role="texture")
                    k.loft(f"{name}-cap-{sfx}", bone, "white", "z", [(x, 0.125, min(0.27 * s, 0.291 * s), 0.014, 0.014), (x, 0.125, max(0.27 * s, 0.291 * s), 0.014, 0.014)], e=2, z=(6.95 if near else None, None, None), role="texture")
                else:
                    k.loft(f"{name}-hub-{sfx}", bone, "black", "z", [(x, 0.125, min(0.26 * s, 0.289 * s), 0.036, 0.036), (x, 0.125, max(0.26 * s, 0.289 * s), 0.036, 0.036)], e=2, z=(6.9 if near else None, None, None), role="texture")
            else:
                k.loft(f"{name}-hub-{sfx}", bone, "white", "z", [(x, 0.125, min(0.25 * s, 0.283 * s), 0.045, 0.045), (x, 0.125, max(0.25 * s, 0.283 * s), 0.045, 0.045)], e=2, z=(6.9 if near else None, None, None), role="texture")


def scooter(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    sign = scale == "500"
    c = "chassis"
    k.mat("battery-case")
    k.loft("battery-box", c, "black", "y", [(0.07, 0.1, 0, 0.19, 0.17), (0.07, 0.27, 0, 0.19, 0.17)], e=12, z=(1.6, 0.45, 0.3))
    if not sign:
        k.mat("motor-alloy")
        k.loft("drive-motor", c, "black", "z", [(0, 0.125, -0.27, 0.065, 0.065), (0, 0.125, 0.27, 0.065, 0.065)], e=2, z=(1.5, 0.44, 0.28))
    k.mat("abs-shell")
    k.loft("deck", c, "black" if sign else "white", "y", [(0.53, 0.08 if sign else 0.105, 0, 0.33, 0.16), (0.53, 0.155, 0, 0.33, 0.16)], e=12, z=(2.0, 3.3, 0.5))
    shroud = [(0.04, 0.27, 0, 0.25, 0.3), (0.045, 0.36, 0, 0.235, 0.3)]
    nose = [(0.94, 0.1, 0, 0.13, 0.17), (0.94, 0.3, 0, 0.14, 0.17), (0.925, 0.38, 0, 0.115, 0.16)]
    fender = [(0.92, 0.3, 0, 0.15, 0.285), (0.915, 0.375 if sign else 0.36, 0, 0.135, 0.28)]
    k.loft("rear-shroud", c, "white", "y", shroud, e=12, z=(2.1, 1.4, 0.6))
    k.loft("front-nose", c, "white", "y", nose if mid else [nose[0], nose[2]], e=8, z=(2.6, 7.0, 0.7))
    k.loft("front-fender", c, "white", "y", fender, e=10, z=(2.7, 7.1, 0.8))
    if mid:
        k.loft("deck-edge", c, "black", "y", [(0.53, 0.103, 0, 0.332, 0.162), (0.53, 0.122, 0, 0.332, 0.162)], e=12, z=(2.02, None, None), role="texture")
        k.loft("shroud-edge", c, "black", "y", [(0.04, 0.268, 0, 0.253, 0.3), (0.04, 0.296, 0, 0.253, 0.3)], e=12, z=(2.12, 1.42, None), role="texture")
        k.loft("fender-edge", c, "black", "y", [(0.922, 0.298, 0, 0.152, 0.285), (0.922, 0.318, 0, 0.152, 0.285)], e=10, z=(2.72, 7.12, None), role="texture")
        k.loft("nose-shade", c, "black", "y", [(1.02, 0.1, 0.105, 0.052, 0.066), (1.026, 0.296, 0.105, 0.056, 0.066)], e=10, z=(2.62, 7.02, None), role="texture")
        k.loft("heel-rest", c, "white", "y", [(0.43, 0.15, 0, 0.045, 0.15), (0.43, 0.22, 0, 0.04, 0.15)], e=8, z=(2.05, 3.1, 0.55), role="detail") if fine else None
        k.mat("lamp-lens")
        k.loft("headlight", c, "white", "x", [(1.06, 0.33, 0, 0.03, 0.045), (1.093, 0.33, 0, 0.02, 0.034)], e=2, z=(2.75, 7.4, 0.72), role="detail")
        if fine:
            k.fr("headlight-glint", c, K([(-0.02, 0.322), (0.004, 0.336), (0.02, 0.342)], 0.008, peak=0.5), "black", role="texture", z=7.45)
    k.mat("pu-tyre")
    k.loft("bumper", c, "black", "z", [(1.07, 0.16, -0.22, 0.038, 0.038), (1.07, 0.16, 0.22, 0.038, 0.038)] if sign else [(1.07, 0.16, -0.215, 0.025, 0.025), (1.07, 0.16, 0.215, 0.025, 0.025)], e=2, z=(2.8, 7.3, 0.75))
    k.mat("steel-tube")
    if mid:
        k.cone("seat-post", c, "black", (0.1, 0.33, 0), (0.1, 0.47, 0), 0.03, 0.03, z=(1.9, None, None), role="body")
    k.loft("seat-base", c, "black", "y", [(0.13, 0.35 if sign else 0.45, 0, 0.23, 0.22), (0.13, 0.49, 0, 0.23, 0.22)], e=12, z=(2.3, 1.28, 0.95))
    k.mat("vinyl")
    k.loft("seat-cushion", c, "black", "y", [(0.11, 0.486, 0, 0.26, 0.24), (0.11, 0.557, 0, 0.26, 0.24)], e=8, z=(2.4, 1.3, 1.0))
    back = [(-0.1, 0.5, 0, 0.05, 0.18), (-0.2, 1.074, 0, 0.059, 0.18)] if sign else [(-0.105, 0.514, 0, 0.04, 0.23), (-0.2, 1.069, 0, 0.045, 0.23)]
    k.loft("backrest", c, "black", "y", back, e=8, z=(2.5, 0.5, 1.5))
    if fine:
        k.cone("backrest-glint", c, "white", (-0.146, 1.0, -0.232), (-0.118, 0.72, -0.232), 0.008, 0.002, z=(2.52, None, None))
        k.cone("seat-glint", c, "white", (-0.1, 0.54, -0.242), (0.2, 0.545, -0.242), 0.006, 0.002, z=(2.42, None, None))
        k.fr("backrest-glint-l", c, K([(0.215, 1.03), (0.208, 0.9), (0.214, 0.74)], 0.008, peak=0.4), "white", role="texture", z=0.55)
    if not sign:
        for sfx, s in (("l", 1), ("r", -1)):
            near = s < 0
            k.mat("steel-tube")
            k.cone(f"armrest-post-{sfx}", c, "black", (0.04, 0.475, 0.215 * s), (0.04, 0.65, 0.258 * s), 0.02, 0.02, z=(6.55 if near else 0.38, 1.5, None), role="body")
            k.mat("vinyl")
            k.loft(f"armrest-{sfx}", c, "black", "x", [(-0.08, 0.668, 0.268 * s, 0.025, 0.03), (0.28, 0.668, 0.268 * s, 0.025, 0.03)], e=6, z=(6.6 if near else 0.4, 1.52, 1.4))
            if fine:
                k.cone(f"armrest-glint-{sfx}", c, "white", (-0.04, 0.684, 0.268 * s - 0.03), (0.2, 0.684, 0.268 * s - 0.03), 0.005, 0.002, z=(6.62 if near else None, None, None))
    k.mat("steel-tube")
    k.cone("tiller", c, "black", (0.9, 0.3, 0), (0.615, 0.875, 0), 0.025, 0.025, z=(2.2, 5.0, 1.6), role="body")
    if mid:
        k.mat("abs-shell")
        k.cone("tiller-cover", c, "white", (0.898, 0.305, 0), (0.846, 0.468, 0), 0.045, 0.045, z=(2.25, 5.02, 1.62), role="body")
        k.loft("console", c, "white", "y", [(0.645, 0.85, 0, 0.059, 0.12), (0.645, 0.95, 0, 0.055, 0.115)], e=8, z=(2.3, 5.2, 1.7))
        k.loft("console-shade", c, "black", "y", [(0.684, 0.85, 0.076, 0.022, 0.045), (0.682, 0.946, 0.074, 0.02, 0.043)], e=10, z=(2.32, 5.22, None), role="texture")
        if fine:
            k.loft("console-display", c, "black", "y", [(0.63, 0.945, -0.02, 0.03, 0.05), (0.63, 0.953, -0.02, 0.03, 0.05)], e=10, z=(None, None, 1.72), role="texture")
        k.mat("steel-tube")
        k.loft("handlebar", c, "black", "z", [(0.6, 0.865, -0.25, 0.014, 0.014), (0.6, 0.865, 0.25, 0.014, 0.014)], e=2, z=(2.28, 5.1, 1.65))
        if fine:
            k.mat("rubber-grip")
            for sfx, s in (("l", 1), ("r", -1)):
                k.loft(f"grip-{sfx}", c, "black", "z", [(0.6, 0.865, min(0.141 * s, 0.254 * s), 0.019, 0.019), (0.6, 0.865, max(0.141 * s, 0.254 * s), 0.019, 0.019)], e=2, z=(2.29, 5.12, 1.66), role="detail")
    elif sign:
        k.loft("handlebar", c, "black", "z", [(0.62, 0.875, -0.24, 0.045, 0.04), (0.62, 0.875, 0.24, 0.045, 0.04)], e=4, z=(2.28, 5.1, 1.65))
    else:
        k.loft("handlebar", c, "black", "z", [(0.6, 0.865, -0.25, 0.016, 0.016), (0.6, 0.865, 0.25, 0.016, 0.016)], e=2, z=(2.28, 5.1, 1.65))
        k.mat("abs-shell")
        k.loft("console", c, "white", "y", [(0.645, 0.847, 0, 0.062, 0.12), (0.645, 0.953, 0, 0.062, 0.12)], e=8, z=(2.3, 5.2, 1.7), role="detail")
    k.mat("steel-wire")
    basket = [(0.84, 0.49, 0, 0.12, 0.18), (0.84, 0.75, 0, 0.12, 0.18)]
    k.loft("basket", c, "white" if sign else "tone-light", "y", basket, e=12, z=(2.35, 6.0, 1.35), role="detail" if sign else "body")
    if mid:
        k.loft("basket-shade", c, "tone-dark", "y", band(basket, 0.6, 0.4), e=12, z=(2.36, 6.02, None), role="texture")
        k.loft("basket-rim", c, "black", "y", [(0.84, 0.732, 0, 0.123, 0.183), (0.84, 0.752, 0, 0.123, 0.183)], e=12, z=(2.37, 6.04, None), role="texture")
        k.pl("basket-well", c, P([(0.735, -0.165), (0.945, -0.165), (0.945, 0.165), (0.905, 0.125), (0.905, -0.125), (0.775, -0.125)]), "black", role="texture", z=1.37)


def rider(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    sign = scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    cloth = "black" if sign else "tone-dark"
    for sfx, s in (("l", 1), ("r", -1)):
        near = s < 0
        z = 0.096 * s
        ze = 4.6 if near else 1.0
        k.mat("denim")
        thigh = two([(-0.005, 0.648, z, 0.078, 0.086), (0.25, 0.65, z, 0.072, 0.08), (0.52, 0.656, z, 0.06, 0.06)])
        shank = two([(-0.05, 0.0, 0.01 * s, 0.062, 0.056), (0.2, 0.0, 0.004 * s, 0.056, 0.05), (0.42, 0.0, 0.0, 0.046, 0.044)])
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", cloth, "x", thigh, z=(ze, 2.0, 1.3), region="trousers")
        k.limb(f"shank-{sfx}", f"shank-{sfx}", cloth, shank, z=(ze + 0.01, 3.0, 1.15), region="trousers")
        if mid:
            k.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "x", under(thigh), e=8, z=(ze + 0.1 if near else None, 2.1, None), role="texture")
            k.limb(f"shank-shade-{sfx}", f"shank-{sfx}", "black", [(u, v + 0.62 * a, w + 0.62 * b, a * 0.36, b * 0.36) for u, v, w, a, b in shank], e=8, z=(ze + 0.11 if near else None, 3.1, None), role="texture")
        if fine:
            k.cone(f"knee-fold-{sfx}", f"thigh-{sfx}", "black", (0.4, 0.7, z - 0.062 * s), (0.5, 0.64, z - 0.062 * s), 0.006, z=(ze + 0.15 if near else None, None, None))
            k.cone(f"hem-fold-{sfx}", f"shank-{sfx}", "black", (0.3, -0.05, -0.046 * s), (0.36, 0.02, -0.048 * s), 0.006, z=(ze + 0.16 if near else None, None, None), local=True)
        k.mat("canvas-sneaker")
        z = 0.086 * s
        shoe_ink = "black" if sign else "white"
        if mid:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", two([(0.478, 0.208, z, 0.044, 0.05), (0.56, 0.206, z, 0.044, 0.052), (0.682, 0.19, z, 0.028, 0.05)]), e=3, z=(ze + 0.2, 3.2, 1.1), region=f"shoe-{sfx}")
            k.loft(f"shoe-toe-{sfx}", f"toe-{sfx}", "white", "x", [(0.672, 0.19, z, 0.028, 0.05), (0.756, 0.18, z, 0.016, 0.04)], e=3, z=(ze + 0.21, 3.22, 1.11), region=f"shoe-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "black", "x", [(0.472, 0.166, z, 0.011, 0.054), (0.685, 0.166, z, 0.011, 0.054)], e=6, z=(ze + 0.25, 3.25, 1.09))
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "black", "x", [(0.672, 0.166, z, 0.011, 0.054), (0.759, 0.166, z, 0.011, 0.044)], e=6, z=(ze + 0.26, 3.26, 1.095))
            if fine:
                k.cone(f"shoe-stripe-{sfx}", f"foot-{sfx}", "black", (0.55, 0.236, z - 0.053 * s), (0.6, 0.184, z - 0.053 * s), 0.007, 0.003, z=(ze + 0.3 if near else None, None, None))
        else:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", shoe_ink, "x", [(0.474, 0.2, z, 0.046, 0.052), (0.757, 0.176, z, 0.022, 0.044)], e=3, z=(ze + 0.2, 3.2, 1.1), role="body" if sign else "detail")
        za = 6.0 if near else 0.9
        w = 0.008 * s
        k.mat("fleece")
        upper = two([(-0.022, 0, w, 0.058, 0.055), (0.12, 0, w, 0.06, 0.057), (0.33, 0, w, 0.05, 0.048)])
        fore = two([(-0.02, 0, w, 0.05, 0.048), (0.12, 0, w, 0.048, 0.046), (0.235, 0, w, 0.04, 0.038)])
        k.limb(f"sleeve-{sfx}", f"arm-{sfx}", "black" if sign else "white", upper, z=(za, 1.2, 2.1), region=f"sleeve-{sfx}")
        k.limb(f"forearm-{sfx}", f"forearm-{sfx}", "black" if sign else "white", fore, z=(za + 0.01, 4.5, 1.9), region=f"sleeve-{sfx}")
        if mid:
            k.limb(f"sleeve-shade-{sfx}", f"arm-{sfx}", "tone-light", lband(upper), e=8, z=(za + 0.1 if near else None, 1.25, None), role="texture")
            k.limb(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-light", lband(fore), e=8, z=(za + 0.11 if near else None, 4.55, None), role="texture")
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "black", (0.0, 0.046, w - 0.05 * s), (0.05, -0.02, w - 0.052 * s), 0.006, z=(za + 0.15 if near else None, None, None), local=True)
        k.mat("leather-glove")
        zh = (za + 0.3, 5.3, 1.95)
        if mid:
            k.limb(f"glove-cuff-{sfx}", f"forearm-{sfx}", "black", [(0.212, 0, w, 0.042, 0.041), (0.262, 0, w, 0.037, 0.037)], z=(za + 0.2, 4.6, 1.92))
            k.limb(f"glove-{sfx}", f"hand-{sfx}", "black", two([(-0.012, 0, 0, 0.036, 0.034), (0.05, 0.004, 0, 0.04, 0.046), (0.115, 0.006, 0, 0.032, 0.044)]) if fine else [(-0.012, 0, 0, 0.038, 0.036), (0.15, 0.008, 0, 0.03, 0.042)], e=4, z=zh)
            k.cone(f"glove-thumb-{sfx}", f"hand-{sfx}", "black", (0.03, 0.03, -0.03 * s), (0.1, 0.05, -0.04 * s), 0.016, 0.011, z=tuple(v + 0.03 for v in zh), role="detail", local=True)
            if fine:
                k.mat("skin")
                k.limb(f"fingertips-{sfx}", f"hand-{sfx}", "white", [(0.108, 0.008, 0, 0.026, 0.04), (0.158, 0.012, 0, 0.018, 0.036)], e=4, z=tuple(v - 0.02 for v in zh), role="detail")
                k.mat("leather-glove")
                k.cone(f"knuckle-glint-{sfx}", f"hand-{sfx}", "white", (0.03, -0.01, -0.047 * s), (0.09, -0.02, -0.046 * s), 0.005, 0.002, z=(za + 0.35 if near else None, None, None), local=True)
        elif sign:
            k.limb(f"glove-{sfx}", f"forearm-{sfx}", "black", [(0.2, 0, w, 0.044, 0.042), (0.4, 0.01, w, 0.036, 0.04)], e=4, z=zh)
        else:
            k.limb(f"glove-{sfx}", f"hand-{sfx}", "black", [(-0.03, 0, 0, 0.04, 0.038), (0.15, 0.008, 0, 0.03, 0.04)], e=4, z=zh)
    k.mat("denim")
    if not sign:
        k.loft("seat", "pelvis", cloth, "y", [(0.04, 0.56, 0, 0.11, 0.19), (0.036, 0.77, 0, 0.11, 0.19)], e=4, z=(3.6, 1.1, 1.45), region="trousers")
    k.mat("fleece")
    jacket = [(0.045, 0.7 if not sign else 0.6, 0, 0.115, 0.19), (0.005, 0.95, 0, 0.118, 0.193), (-0.045, 1.16, 0, 0.112, 0.19), (-0.062, 1.25, 0, 0.07, 0.11)]
    k.loft("jacket", "torso", "white", "y", jacket if mid else [jacket[0], jacket[2], jacket[3]], e=4, z=(4.0, 1.0, 2.0), region="jacket")
    if mid:
        k.loft("jacket-shade", "torso", "tone-light", "y", band(jacket[:3], 0.7, 0.28), e=8, z=(4.05, 1.05, None), role="texture")
        k.loft("hood-collar", "torso", "white", "y", [(-0.085, 1.2, 0, 0.085, 0.088), (-0.088, 1.247, 0, 0.08, 0.084)], e=3, z=(4.3, 1.3, 2.3), role="detail")
    if not sign:
        hood = [(-0.148, 1.05, 0, 0.03, 0.12), (-0.152, 1.15, 0, 0.036, 0.14), (-0.135, 1.24, 0, 0.045, 0.1)]
        k.loft("hood", "torso", "white", "y", hood if mid else [(-0.15, 1.053, 0, 0.038, 0.13), (-0.14, 1.24, 0, 0.045, 0.11)], e=3, z=(4.2, 0.6, 2.2), role="body" if mid else "detail")
    if fine:
        k.loft("jacket-hem", "torso", "white", "y", [(0.05, 0.69, 0, 0.118, 0.18), (0.046, 0.772, 0, 0.12, 0.186)], e=4, z=(4.02, 1.02, None), role="detail")
        k.cone("hood-fold", "torso", "black", (-0.176, 1.2, -0.11), (-0.158, 1.08, -0.118), 0.006, z=(4.25, None, None))
        for sfx, s in (("l", 1), ("r", -1)):
            k.cone(f"drawstring-{sfx}", "torso", "black", (0.03, 1.222, 0.027 * s), (0.09, 1.1, 0.03 * s), 0.005, 0.003, z=(4.35 if s < 0 else None, 1.35, None))
            k.cone(f"pocket-{sfx}", "torso", "black", (0.126, 0.95, 0.11 * s), (0.146, 0.82, 0.06 * s), 0.006, 0.002, z=(None, 1.36, None))
    k.mat("skin")
    if not sign:
        k.loft("neck", "neck", "white", "y", [(-0.086, 1.18, 0, 0.05, 0.05), (-0.076, 1.33, 0, 0.048, 0.046)], e=2.5, z=(3.8, 0.9, None), region="face-skin", role=skin)


def cap(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    k.mat("knit-wool")
    dome = [(HX - 0.002, HY + 0.062, 0, 0.103, 0.082), (HX - 0.002, HY + 0.108, 0, 0.094, 0.074), (HX - 0.002, HY + 0.141, 0, 0.05, 0.04)]
    if mid:
        k.loft("cap", "head", "black", "y", dome, e=2.4, z=(5.5, 5.5, 3.5), region="cap")
        k.loft("cap-cuff", "head", "white", "y", [(HX - 0.002, HY + 0.04, 0, 0.106, 0.085), (HX - 0.002, HY + 0.072, 0, 0.106, 0.085)], e=2.4, z=(5.52, 5.52, 3.45), role="detail")
    else:
        k.loft("cap", "head", "black", "y", [(HX - 0.002, HY + 0.035, 0, 0.106, 0.085), (HX - 0.002, HY + 0.1, 0, 0.1, 0.08), (HX - 0.002, HY + 0.141, 0, 0.05, 0.04)], e=2.4, z=(5.5, 5.5, 3.5), region="cap")
    if fine:
        k.cone("cap-glint", "head", "white", (HX - 0.03, HY + 0.124, -0.058), (HX + 0.05, HY + 0.096, -0.07), 0.007, 0.002, z=(5.6, None, None))
        k.fr("cap-glint", "head", K([(0.02, HY + 0.13), (0.05, HY + 0.116), (0.066, HY + 0.096)], 0.008, peak=0.4), "white", role="texture", z=5.6)
        for i, x in enumerate((-0.06, -0.01, 0.04, 0.085)):
            k.cone(f"cuff-rib-{i + 1}", "head", "black", (HX + x, HY + 0.045, -0.086 + abs(x) * 0.2), (HX + x, HY + 0.068, -0.086 + abs(x) * 0.2), 0.003, 0.002, z=(5.55, None, None))


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.058, -0.1), (-0.005, -0.078), (-0.04, -0.035), (-0.098, 0.0, "s"), (-0.09, 0.062), (0.092, 0.062), (0.1, 0.03), (0.098, 0.012), (0.126, -0.024), (0.105, -0.032), (0.109, -0.05), (0.1, -0.058), (0.104, -0.07), (0.094, -0.092, "s")])), "white", z=5, region="face-skin")
    k.el("moustache", "head", P(e([(0.088, -0.032), (0.118, -0.04), (0.109, -0.05), (0.113, -0.068), (0.093, -0.055), (0.076, -0.064), (0.08, -0.044)])), "white", role="detail", z=5.25)
    k.el("lash", "head", K(e([(0.054, 0.014), (0.08, 0.02), (0.1, 0.008)]), 0.008, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.085, HY + 0.005, 0.007, 0.008), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.083, HY + 0.008, 0.003, 0.003), "white", role="texture", z=5.3)
    k.el("brow", "head", K(e([(0.052, 0.034), (0.084, 0.04), (0.106, 0.026)]), 0.012, peak=0.4), "black", role="texture", z=5.2)
    k.el("crow-foot", "head", K(e([(0.04, 0.006), (0.05, -0.004), (0.043, -0.016)]), 0.004, peak=0.5), "black", role="texture", z=5.2)
    k.el("cheek-fold", "head", K(e([(0.072, -0.026), (0.066, -0.05), (0.074, -0.07)]), 0.005, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.02, 0.02), (0.0, 0.03, "s"), (0.01, 0.004, "s"), (0.0, -0.03), (-0.016, -0.018)])), "white", role="detail", z=5.35)
    k.el("hair-nape", "head", P(e([(-0.094, 0.05), (-0.108, 0.0), (-0.084, 0.004), (-0.094, -0.046), (-0.064, -0.022), (-0.056, -0.06), (-0.036, -0.012), (-0.03, 0.03), (-0.008, 0.046)])), "white", role="detail", z=5.3)
    k.fr("face", "head", G(f([(0, -0.1), (0.046, -0.076), (0.07, -0.03, "s"), (0.075, 0.03, "s"), (0.07, 0.07), (-0.07, 0.07), (-0.075, 0.03, "s"), (-0.07, -0.03, "s"), (-0.046, -0.076)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(f([(0.0, -0.01), (0.011, -0.032), (-0.002, -0.028)])), "black", role="texture", z=5.2)
    k.fr("moustache", "head", P(f([(0, -0.036), (0.03, -0.044), (0.058, -0.036), (0.05, -0.062), (0.03, -0.056), (0.012, -0.066), (0, -0.054), (-0.012, -0.066), (-0.03, -0.056), (-0.05, -0.062), (-0.058, -0.036), (-0.03, -0.044)])), "white", role="detail", z=5.25)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.073, 0.022), (s * 0.09, 0.028, "s"), (s * 0.093, -0.004, "s"), (s * 0.076, -0.03)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.064, 0.014), (s * 0.04, 0.02), (s * 0.014, 0.008)]), 0.008, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.038, HY + 0.005, 0.008, 0.009), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.038 - 0.003, HY + 0.008, 0.003, 0.003), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K(f([(s * 0.068, 0.034), (s * 0.04, 0.042), (s * 0.012, 0.026)]), 0.012, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"crow-foot-{sfx}", "head", K(f([(s * 0.07, 0.004), (s * 0.064, -0.006), (s * 0.069, -0.016)]), 0.004, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"hair-tuft-{sfx}", "head", P(f([(s * 0.072, 0.05), (s * 0.094, 0.004), (s * 0.079, 0.008), (s * 0.086, -0.032), (s * 0.068, 0.006)])), "white", role="detail", z=5.3)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.055, HY - 0.098, 0, 0.02, 0.016), (HX + 0.04, HY - 0.07, 0, 0.05, 0.05), (HX + 0.0, HY - 0.02, 0, 0.097, 0.074), (HX + 0.0, HY + 0.04, 0, 0.099, 0.075), (HX, HY + 0.08, 0, 0.085, 0.07)], e=2.3, z=(None, None, 3.0), region="face-skin")
    k.cap("nose", "head", "white", (HX + 0.094, HY - 0.016, 0), (HX + 0.126, HY - 0.024, 0), 0.012, 0, role="detail")
    k.ball("moustache", "head", "white", (HX + 0.096, HY - 0.05, 0), (0.02, 0.014, 0.056), role="detail")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX - 0.004, HY, 0.077 * s), (0.015, 0.03, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.092, HY + 0.005, 0.038 * s), (0.007, 0.009, 0.01), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.098, HY + 0.008, 0.038 * s - 0.003), (0.003, 0.003, 0.003), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.092, HY + 0.015, 0.04 * s), (0.009, 0.004, 0.027), rot=[("y", -22 * s), ("x", 10 * s)], role="texture")
        k.cap(f"brow-{sfx}", "head", "black", (HX + 0.102, HY + 0.028, 0.012 * s), (HX + 0.086, HY + 0.04, 0.068 * s), 0.007, 0.003, role="texture")
    k.mat("hair")
    for i, tip in enumerate([(-0.108, 0.0, 0.03), (-0.094, -0.046, -0.02), (-0.056, -0.06, 0.05), (-0.056, -0.06, -0.05), (-0.01, -0.03, 0.086), (-0.01, -0.03, -0.086)]):
        k.cap(f"hair-spike-{i + 1}", "head", "white", (HX - 0.05, HY + 0.03, tip[2] * 0.75), (HX + tip[0], HY + tip[1], tip[2]), 0.022, 0)


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid = scale == "100"
    role = "body" if mid else "detail"
    k.mat("skin")
    if scale == "500":
        k.el("face", "head", P(e([(0.058, -0.1), (-0.04, -0.07), (-0.07, 0.04), (0.095, 0.04), (0.126, -0.024)])), "white", z=5, role="detail")
        k.fr("face", "head", P(f([(0, -0.1), (0.06, -0.05), (0.075, 0.04), (-0.075, 0.04), (-0.06, -0.05)])), "white", z=5, role="detail")
        k.loft("face", "head", "white", "y", [(HX + 0.05, HY - 0.096, 0, 0.03, 0.03), (HX + 0.006, HY - 0.02, 0, 0.1, 0.075), (HX, HY + 0.05, 0, 0.09, 0.07)], e=2.5, z=(None, None, 3.0), role="detail")
        return
    k.el("face", "head", P(e([(0.058, -0.1), (-0.005, -0.078), (-0.04, -0.035), (-0.098, 0.0), (-0.09, 0.062), (0.092, 0.062), (0.1, 0.026), (0.126, -0.024), (0.106, -0.034), (0.1, -0.07)])), "white", z=5, region="face-skin", role=role)
    k.fr("face", "head", P(f([(0, -0.1), (0.048, -0.074), (0.073, -0.03), (0.075, 0.06), (-0.075, 0.06), (-0.073, -0.03), (-0.048, -0.074)])), "white", z=5, region="face-skin", role=role)
    k.el("moustache", "head", P(e([(0.086, -0.03), (0.12, -0.04), (0.112, -0.07), (0.076, -0.064)])), "white", role="detail", z=5.25)
    k.fr("moustache", "head", P(f([(0, -0.034), (0.058, -0.036), (0.05, -0.066), (0, -0.054), (-0.05, -0.066), (-0.058, -0.036)])), "white", role="detail", z=5.25)
    if mid:
        k.el("eye", "head", P(e([(0.05, 0.028), (0.106, 0.018), (0.096, -0.008), (0.072, -0.006)])), "black", role="texture", z=5.2)
        k.el("hair-nape", "head", P(e([(-0.094, 0.05), (-0.108, 0.0), (-0.082, 0.004), (-0.09, -0.05), (-0.05, -0.018), (-0.02, 0.046)])), "white", role="detail", z=5.3)
        k.fr("nose", "head", P(f([(0.0, -0.008), (0.012, -0.032), (-0.003, -0.027)])), "black", role="texture", z=5.2)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(f([(s * 0.068, 0.028), (s * 0.012, 0.016), (s * 0.024, -0.01), (s * 0.052, -0.008)])), "black", role="texture", z=5.2)
            k.fr(f"hair-tuft-{sfx}", "head", P(f([(s * 0.072, 0.05), (s * 0.094, 0.0), (s * 0.08, -0.034), (s * 0.068, 0.006)])), "white", role="detail", z=5.3)
    else:
        k.el("eye", "head", P(e([(0.046, 0.03), (0.104, 0.03), (0.106, 0.0), (0.056, 0.0)])), "black", role="texture", z=5.2)
        k.fr("eye", "head", P(f([(-0.068, 0.03), (0.068, 0.03), (0.064, 0.0), (0.018, 0.0), (0, 0.012), (-0.018, 0.0), (-0.064, 0.0)])), "black", role="texture", z=5.2)
    k.loft("face", "head", "white", "y", [(HX + 0.055, HY - 0.098, 0, 0.02, 0.016), (HX + 0.0, HY - 0.02, 0, 0.097, 0.074), (HX, HY + 0.08, 0, 0.085, 0.07)], e=2.3, z=(None, None, 3.0), region="face-skin", role=role)
    k.ball("moustache", "head", "white", (HX + 0.094, HY - 0.05, 0), (0.022, 0.017, 0.056), role="detail")
    if mid:
        k.cap("nose", "head", "white", (HX + 0.092, HY - 0.014, 0), (HX + 0.126, HY - 0.024, 0), 0.015, 0, role="detail")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (HX + 0.09, HY + 0.01, 0.04 * s), (0.009, 0.018, 0.028), rot=[("y", -22 * s), ("x", 10 * s)], role="detail")
        k.mat("hair")
        for i, tip in enumerate([(-0.108, 0.0, 0.0), (-0.07, -0.05, 0.06), (-0.07, -0.05, -0.06)]):
            k.cap(f"hair-spike-{i + 1}", "head", "white", (HX - 0.05, HY + 0.03, tip[2] * 0.75), (HX + tip[0], HY + tip[1], tip[2]), 0.026, 0)
    else:
        k.box("eye", "head", "black", (HX + 0.085, HY + 0.015, 0), (0.03, 0.03, 0.13), role="texture")


def figure(k, scale):
    wheels(k, scale)
    scooter(k, scale)
    rider(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    cap(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
