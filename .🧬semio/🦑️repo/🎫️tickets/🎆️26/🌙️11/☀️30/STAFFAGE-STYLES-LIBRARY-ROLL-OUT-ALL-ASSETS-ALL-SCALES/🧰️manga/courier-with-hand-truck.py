"""📦️ Manga courier with a hand truck at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: a spot-black peaked cap with a white cuff, a screentone warning jacket with white reflective bands, black work trousers with white rim lights, black boots on a white sole, white gloves, and a hand truck of black tubes with white-rimmed wheels carrying three stepped screentone parcels with black tape."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "courier-with-hand-truck"
SCALES = ["50", "100", "200", "500"]
HX, HY = 0.014, 1.639
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the courier: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Limbs, jacket, cap, the tubes of the hand truck and the parcels on their own bones are lofts, so waiting, tilting, parking and walking move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Kuriers gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Jacke, Mütze, die Rohre der Sackkarre und die Pakete auf eigenen Knochen sind Lofts, Warten, Kippen, Abstellen und Gehen bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga parcel courier: a spot-black cap with a short peak, a white cuff and a white glint, black nape spikes, friendly large eyes, a nose that is a point, a 20 % screentone warning jacket with two white reflective bands and a 50 % shadow plane, black work trousers whose edges towards the upper-left light carry a white rim, an outlined cargo pocket, black boots on a white sole, white glove fists with black knuckle lines, and a hand truck of black steel tubes with a black toe plate and black tyres around white rims, loaded with three stepped 20 % screentone parcels, each with a 50 % shadow plane, black tape and a white label.",
            "Ein Manga-Paketkurier: schwarze Mütze mit kurzem Schirm, weißem Umschlag und weißem Glanzstrich, schwarze Nackenstacheln, freundliche große Augen, eine Nase als Punkt, Warnjacke in 20-%-Rasterfolie mit zwei weißen Reflexbändern und 50-%-Schattenfläche, schwarze Arbeitshose, deren dem Licht oben links zugewandte Kanten einen weißen Saum tragen, umrissene Beintasche, schwarze Stiefel auf weißer Sohle, weiße Handschuhfäuste mit schwarzen Knöchellinien und eine Sackkarre aus schwarzen Stahlrohren mit schwarzer Schaufel und schwarzen Reifen um weiße Felgen, beladen mit drei gestuften Paketen in 20-%-Rasterfolie, jedes mit 50-%-Schattenfläche, schwarzem Klebeband und weißem Etikett.",
        ),
        "proportions": text(
            "Standing height, joints, limb lengths, the 1.12 m rails of the hand truck, its 256 mm wheels and the three parcels of 460, 400 and 360 mm width are the measured ones; the head is drawn slightly larger with a pointed chin.",
            "Standhöhe, Gelenke, Gliedmaßenlängen, die 1,12 m langen Holme der Sackkarre, ihre 256-mm-Räder und die drei Pakete von 460, 400 und 360 mm Breite sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the gloved hand is a closed fist with a thumb; the cap is a stepped dome with cuff and peak; rails, braces, bows and handle are straight tubes; the parcels are boxes on two sections; folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die behandschuhte Hand ist eine geschlossene Faust mit Daumen; die Mütze ist eine gestufte Kuppel mit Umschlag und Schirm; Holme, Streben, Bögen und Griff sind gerade Rohre; die Pakete sind Quader aus zwei Schnitten; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Single fingers, laces, the zip, pocket flaps, valve and spokes of the wheels, the print on the parcels and the lower eyelid.", "Einzelne Finger, Schnürsenkel, Reißverschluss, Taschenklappen, Ventil und Speichen der Räder, der Aufdruck der Pakete und das Unterlid."),
    },
    "100": {
        "essence": text(
            "The manga courier at 18 mm on paper: black cap with white cuff and peak, the eye a black wedge with one glint, a nose point, 20 % jacket with two white bands and a 50 % shadow band, black trousers with a white rim on the near leg, black boots on a white sole, white glove fists, the hand truck in black tubes with black tyres around white rims and three 20 % parcels with 50 % shadow planes and black tape.",
            "Der Manga-Kurier mit 18 mm auf dem Papier: schwarze Mütze mit weißem Umschlag und Schirm, das Auge ein schwarzer Keil mit einem Glanzpunkt, eine Nasenspitze, Jacke in 20 % mit zwei weißen Bändern und 50-%-Schattenband, schwarze Hose mit weißem Saum am nahen Bein, schwarze Stiefel auf weißer Sohle, weiße Handschuhfäuste, die Sackkarre in schwarzen Rohren mit schwarzen Reifen um weiße Felgen und drei Pakete in 20 % mit 50-%-Schattenflächen und schwarzem Klebeband.",
        ),
        "proportions": text("Height, joints, hand truck, wheels and parcels as measured; head and eye band as at 1:50.", "Höhe, Gelenke, Sackkarre, Räder und Pakete wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; one brace instead of three; the bows are part of the handle.", "Zwei Schnitte je Gliedmaßen-Loft; eine Strebe statt drei; die Bögen sind Teil des Griffs."),
        "omitted": text("Mouth, brows, ears, knuckle lines, cuff straps, cargo pockets, struts, hubs, labels and the cap glint.", "Mund, Brauen, Ohren, Knöchellinien, Ärmelriegel, Beintaschen, Achsstreben, Naben, Etiketten und der Glanzstrich der Mütze."),
    },
    "200": {
        "essence": text(
            "The courier at 9 mm: a black cap over a thin-lined face with the eyes as one black dash, a white jacket, black trousers and wedge boots, white hands, and the hand truck as black strokes at true width with black wheel discs and a white hub dot, carrying three parcels that are the one 20 % screentone plane of the drawing, with a black tape stroke each.",
            "Der Kurier mit 9 mm: schwarze Mütze über dünn umrissenem Gesicht mit den Augen als ein schwarzer Balken, weiße Jacke, schwarze Hose und Keilstiefel, weiße Hände und die Sackkarre als schwarze Striche in wahrer Breite mit schwarzen Radscheiben und weißem Nabenpunkt, darauf drei Pakete als die eine 20-%-Rasterfläche der Zeichnung mit je einem schwarzen Klebebandstrich.",
        ),
        "proportions": text("Height, joints, hand truck, wheels and parcels as measured; the 27 mm tubes keep their section and are never thickened.", "Höhe, Gelenke, Sackkarre, Räder und Pakete wie gemessen; die 27-mm-Rohre behalten ihren Querschnitt und werden nie verdickt."),
        "simplified": text("Jacket from hem to collar is one loft; hand and cuff are one wedge; boot and toe are one wedge each; the jacket turns white so the parcels can carry the one screentone.", "Die Jacke ist vom Saum bis zum Kragen ein Loft; Hand und Stulpe sind ein Keil; Stiefel und Zehe sind je ein Keil; die Jacke wird weiß, damit die Pakete die eine Rasterfolie tragen."),
        "omitted": text("Nose, glints, cuff and peak of the cap as separate parts, reflective bands, soles, rims of the trousers, braces, plate, wheel rims and the shadow planes of the parcels.", "Nase, Glanzpunkte, Umschlag und Schirm der Mütze als eigene Teile, Reflexbänder, Sohlen, Säume der Hose, Streben, Schaufel, Felgen und die Schattenflächen der Pakete."),
    },
    "500": {
        "essence": text(
            "The courier as a sign of 3.6 mm: a black cap on a white face wedge, a white jacket, spot-black legs and boots, and in front the hand truck as one black frame plate at true tube thickness with two black wheel discs and three stepped white parcels.",
            "Der Kurier als Zeichen von 3,6 mm: schwarze Mütze auf weißem Gesichtskeil, weiße Jacke, flächenschwarze Beine und Stiefel und davor die Sackkarre als eine schwarze Rahmenplatte in wahrer Rohrstärke mit zwei schwarzen Radscheiben und drei gestuften weißen Paketen.",
        ),
        "proportions": text("Height, shoulder width, reach of the hand truck, wheel diameter and parcel sizes as measured.", "Höhe, Schulterbreite, Ausladung der Sackkarre, Raddurchmesser und Paketgrößen wie gemessen."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm; rails, braces and handle are one plate; the parcels lose their screentone because it would be two dots wide.", "Ein Loft je Gliedmaßenabschnitt, die Hand ist mit dem Unterarm verschmolzen; Holme, Streben und Griff sind eine Platte; die Pakete verlieren ihre Rasterfolie, weil sie nur zwei Punkte breit wäre."),
        "omitted": text("Every face detail, neck, hands, toe plate, tape and all shadow planes.", "Jedes Gesichtsdetail, Hals, Hände, Schaufel, Klebeband und alle Schattenflächen."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text("The drawing as a body: a pointed face with inset black eyes under a spot-black cap dome with a white cuff ring, a peak and nape cones, a boxy 20 % jacket with proud white band rings and a 50 % corner band, black trousers with white rim bands and pocket plates, black boots on white sole slabs, white glove fists with thumbs, and a hand truck of black tubes, toe plate and struts with tyres, white rims and hubs, carrying three 20 % boxes with 50 % slabs, black tape strips and a white label plate.", "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen unter schwarzer Mützenkuppel mit weißem Umschlagring, Schirm und Nackenkegeln, kantige Jacke in 20 % mit vorstehenden weißen Bandringen und 50-%-Eckband, schwarze Hose mit weißen Saumbändern und Taschenplatten, schwarze Stiefel auf weißen Sohlenplatten, weiße Handschuhfäuste mit Daumen und eine Sackkarre aus schwarzen Rohren, Schaufel und Achsstreben mit Reifen, weißen Felgen und Naben, darauf drei Quader in 20 % mit 50-%-Platten, schwarzen Klebebandstreifen und weißer Etikettplatte."),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud, tape and label 2 mm.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor, Klebeband und Etikett 2 mm."),
        "simplified": text("One loft per segment overlapping at the joints; tubes are round two-section lofts; spikes and folds are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Rohre sind runde Lofts aus zwei Schnitten; Stacheln und Falten sind Kegel."),
        "omitted": text("Single fingers, laces, zip, valves and spokes.", "Einzelne Finger, Schnürsenkel, Reißverschluss, Ventile und Speichen."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: cap dome with cuff ring and peak, wedge eyes with a glint, 20 % jacket with two white band rings and a 50 % corner band, black trousers with a white rim band, black boots on white soles, white glove fists, and the hand truck in black tubes with tyres and white rims carrying three 20 % boxes with 50 % slabs and black tape.", "Die Zeichnung 1:100 als Körper: Mützenkuppel mit Umschlagring und Schirm, Keilaugen mit Glanzpunkt, Jacke in 20 % mit zwei weißen Bandringen und 50-%-Eckband, schwarze Hose mit weißem Saumband, schwarze Stiefel auf weißen Sohlen, weiße Handschuhfäuste und die Sackkarre in schwarzen Rohren mit Reifen und weißen Felgen, darauf drei Quader in 20 % mit 50-%-Platten und schwarzem Klebeband."),
        "proportions": text("All measures as drawn; bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft, three for cap and face.", "Zwei Schnitte je Gliedmaßen-Loft, drei für Mütze und Gesicht."),
        "omitted": text("Mouth, brows, ears, cuff straps, pockets, struts, hubs and labels.", "Mund, Brauen, Ohren, Ärmelriegel, Taschen, Achsstreben, Naben und Etiketten."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: black cap dome, one black band across the face, white jacket loft, black trousers and wedge boots, white wedge hands, and the hand truck as black tubes at true section with black wheel discs and white hub discs carrying three 20 % boxes with a black tape strip each.", "Die Zeichnung 1:200 als Körper: schwarze Mützenkuppel, ein schwarzes Band quer über das Gesicht, weißer Jacken-Loft, schwarze Hose und Keilstiefel, weiße Keilhände und die Sackkarre als schwarze Rohre in wahrem Querschnitt mit schwarzen Radscheiben und weißen Nabenscheiben, darauf drei Quader in 20 % mit je einem schwarzen Klebebandstreifen."),
        "proportions": text("All measures as drawn; the tape strips stand 6 mm proud so they survive the ink hull.", "Alle Maße wie gezeichnet; die Klebebandstreifen stehen 6 mm vor, damit sie die Tuschehülle überstehen."),
        "simplified": text("Two sections per loft, three for cap, face and jacket.", "Zwei Schnitte je Loft, drei für Mütze, Gesicht und Jacke."),
        "omitted": text("Nose, glints, bands, soles, rims, braces and plate.", "Nase, Glanzpunkte, Bänder, Sohlen, Säume, Streben und Schaufel."),
    },
    "500": {
        "essence": text("The sign as a body of twenty solids: black cap dome on a white face loft, white jacket and arms, black legs and boots, one black frame plate, two black wheel discs and three white boxes; the ink hull is the shadow.", "Das Zeichen als Körper aus zwanzig Körpern: schwarze Mützenkuppel auf weißem Gesichts-Loft, Jacke und Arme weiß, Beine und Stiefel schwarz, eine schwarze Rahmenplatte, zwei schwarze Radscheiben und drei weiße Quader; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; the frame plate keeps the tube thickness.", "Alle Maße wie gezeichnet; die Rahmenplatte behält die Rohrstärke."),
        "simplified": text("Two sections per loft, three for jacket and face.", "Zwei Schnitte je Loft, drei für Jacke und Gesicht."),
        "omitted": text("Eyes, neck, hands, toe plate and tape.", "Augen, Hals, Hände, Schaufel und Klebeband."),
    },
}

PARCELS = (("a", -0.13, 0.27, -0.355, 0.2, 0.23), ("b", 0.27, 0.6, -0.32, 0.165, 0.2), ("c", 0.6, 0.86, -0.286, 0.131, 0.18))


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.84, 0.14)


def truck(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    sign = scale == "500"
    k.mat("steel-tube")
    tube = lambda id, a, b, r, z, role="body": k.limb(id, "hand-truck", "black", [(*a, r, r), (*b, r, r)], e=2, z=z, turn=False, role=role)
    if sign:
        k.limb("frame", "hand-truck", "black", [(-0.136, -0.14, 0, 0.0135, 0.16), (0.98, -0.14, 0, 0.0135, 0.16), (1.01, -0.14, 0, 0.0135, 0.118)], e=8, z=(6.0, 7.0, 2.4))
    else:
        for sfx, s in (("l", 1), ("r", -1)):
            tube(f"rail-{sfx}", (-0.136, -0.14, 0.1465 * s), (0.98, -0.14, 0.1465 * s), 0.0135, (6.0 if s < 0 else 0.3, 7.0, 2.4))
            if fine:
                tube(f"bow-{sfx}", (0.975, -0.14, 0.1465 * s), (1.007, -0.14, 0.11 * s), 0.0135, (6.01 if s < 0 else None, 7.01, 2.41), "detail")
                tube(f"strut-low-{sfx}", (0, 0, 0.158 * s), (-0.126, -0.14, 0.158 * s), 0.011, (5.9 if s < 0 else None, None, None), "detail")
                tube(f"strut-high-{sfx}", (0, 0, 0.158 * s), (0.16, -0.14, 0.158 * s), 0.011, (5.9 if s < 0 else None, None, None), "detail")
        tube("handle", (1.007, -0.14, -0.115 if fine else -0.146), (1.007, -0.14, 0.115 if fine else 0.146), 0.013, (6.02, 7.02, 2.45))
        for i, u in enumerate((0.2, 0.47, 0.74) if fine else (0.47,) if mid else ()):
            tube(f"brace-{i}", (u, -0.14, -0.157), (u, -0.14, 0.157), 0.0095, (None, 6.98, 2.38), "detail")
        if mid:
            k.limb("plate", "hand-truck", "black", [(-0.136, -0.14, 0, 0.005, 0.16), (-0.136, -0.41, 0, 0.005, 0.16)], e=8, z=(6.4, 7.9, 2.3), turn=False)
    k.mat("tyre-rubber")
    for sfx, s in (("l", 1), ("r", -1)):
        ring = lambda r, a, b: sorted([(0.95, 0.13, a * s, r, r), (0.95, 0.13, b * s, r, r)], key=lambda p: p[2])
        k.loft(f"tyre-{sfx}", "truck-lift", "black", "z", ring(0.128, 0.235, 0.285), e=2, z=(7.5 if s < 0 else 0.4, 7.5, 2.2))
        if mid:
            k.loft(f"rim-{sfx}", "truck-lift", "white", "z", ring(0.062, 0.233, 0.287), e=2, z=(7.55 if s < 0 else None, None, None), role="detail", material="steel-tube")
        if fine:
            k.loft(f"hub-{sfx}", "truck-lift", "black", "z", ring(0.022, 0.231, 0.289), e=2, z=(7.6 if s < 0 else None, None, None), role="texture", material="steel-tube")
        elif scale == "200":
            k.loft(f"hub-{sfx}", "truck-lift", "white", "z", ring(0.04, 0.229, 0.291), e=2, z=(7.6 if s < 0 else None, None, None), role="texture", material="steel-tube")
    k.mat("cardboard")
    ink = "white" if sign else "tone-light"
    for n, (name, u0, u1, vc, hv, hw) in enumerate(PARCELS):
        k.limb(f"parcel-{name}", "parcels", ink, [(u0, vc, 0, hv, hw), (u1, vc, 0, hv, hw)], e=20, z=(6.5 + n * 0.05, 8.0 - n * 0.05, 2.6 + n * 0.1))
        if mid:
            k.limb(f"parcel-shade-{name}", "parcels", "tone-dark", [(u0 - 0.002, vc - 0.003, hw * 0.74 + 0.003, hv, hw * 0.26), (u1 + 0.002, vc - 0.003, hw * 0.74 + 0.003, hv, hw * 0.26)], e=20, z=(None, 8.02 - n * 0.05, 2.62 + n * 0.1), role="texture")
        if not sign:
            proud = 0.002 if mid else 0.006
            k.limb(f"tape-{name}", "parcels", "black", [(u0, vc - hv - proud + 0.004, 0, 0.004, 0.025 if mid else 0.04), (u1 + proud, vc - hv - proud + 0.004, 0, 0.004, 0.025 if mid else 0.04)], e=8, z=(None, 8.04 - n * 0.05, 2.64 + n * 0.1), role="texture")
    if fine:
        k.limb("tape-top", "parcels", "black", [(0.862, -0.16, 0, 0.004, 0.025), (0.862, -0.417, 0, 0.004, 0.025)], e=8, z=(None, None, 2.86), turn=False, role="texture")
        k.limb("label", "parcels", "white", [(0.0, -0.33, -0.231, 0.07, 0.003), (0.13, -0.33, -0.231, 0.07, 0.003)], e=12, z=(6.6, None, None), role="detail")
        k.cone("label-line-a", "parcels", "black", (0.1, -0.38, -0.235), (0.1, -0.29, -0.235), 0.004, 0.002, z=(6.62, None, None), local=True)
        k.cone("label-line-b", "parcels", "black", (0.06, -0.38, -0.235), (0.06, -0.32, -0.235), 0.004, 0.002, z=(6.62, None, None), local=True)
        k.cone("parcel-edge", "parcels", "black", (0.3, -0.46, -0.201), (0.56, -0.47, -0.201), 0.004, 0.001, z=(6.62, None, None), local=True)


def body(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    sign = scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    jacket_ink = "tone-light" if mid else "white"
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.093 * s
        k.mat("cotton-workwear")
        thigh = two([(0, 0.985, z, 0.1, 0.089), (0.002, 0.75, z, 0.086, 0.08), (0.002, 0.5, z, 0.066, 0.064)])
        shank = two([(-0.004, 0.54, z, 0.07, 0.064), (-0.006, 0.35, z, 0.066, 0.056), (-0.002, 0.14, z, 0.05, 0.048)])
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", thigh, z=(ze, 1.0, 0.7), region="trousers")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", shank, z=(ze + 0.01, 1.01, 0.69), region="trousers")
        if mid:
            k.loft(f"thigh-rim-{sfx}", f"thigh-{sfx}", "white", "y", rim(thigh), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
            k.loft(f"shank-rim-{sfx}", f"shank-{sfx}", "white", "y", rim(shank), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
        if fine:
            k.loft(f"cargo-pocket-{sfx}", f"thigh-{sfx}", "black", "y", [(0.004, 0.757, z + 0.086 * s, 0.056, 0.008), (0.004, 0.602, z + 0.08 * s, 0.056, 0.008)], e=8, z=(None, 1.12, None), role="detail")
            k.cone(f"pocket-line-{sfx}", f"thigh-{sfx}", "white", (-0.05, 0.75, z + 0.096 * s), (0.058, 0.746, z + 0.096 * s), 0.004, 0.002, z=(ze + 0.13 if near else None, None, None))
            k.cone(f"pocket-side-{sfx}", f"thigh-{sfx}", "white", (0.058, 0.746, z + 0.096 * s), (0.056, 0.61, z + 0.09 * s), 0.004, 0.002, z=(ze + 0.13 if near else None, None, None))
            k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "white", (-0.05, 0.545, z - 0.062 * s), (0.02, 0.515, z - 0.064 * s), 0.005, z=(ze + 0.15 if near else None, None, None))
        k.mat("leather-work-boot")
        if mid:
            k.loft(f"boot-shaft-{sfx}", f"shank-{sfx}", "black", "y", [(-0.002, 0.214, z, 0.056, 0.048), (-0.002, 0.07, z, 0.058, 0.05)], e=3, z=(ze + 0.19, 1.19, None), region=f"boot-{sfx}")
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", two([(-0.066, 0.07, z, 0.05, 0.046), (0.0, 0.084, z, 0.064, 0.052), (0.1, 0.064, z, 0.044, 0.052), (0.19, 0.047, z, 0.027, 0.052)]), e=3, z=(ze + 0.2, 1.2, 0.5), region=f"boot-{sfx}")
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", two([(0.17, 0.047, z, 0.027, 0.052), (0.22, 0.044, z, 0.026, 0.05), (0.25, 0.036, z, 0.018, 0.036)]), e=3, z=(ze + 0.21, 1.22, 0.51), region=f"boot-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.069, 0.013, z, 0.013, 0.05), (0.19, 0.013, z, 0.013, 0.055)], e=6, z=(ze + 0.25, 1.25, 0.49))
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.17, 0.012, z, 0.012, 0.055), (0.254, 0.012, z, 0.012, 0.04)], e=6, z=(ze + 0.26, 1.26, 0.495))
        else:
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", [(-0.069, 0.074, z, 0.074, 0.05), (0.19, 0.04, z, 0.04, 0.055)], e=3, z=(ze + 0.2, 1.2, 0.5))
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", [(0.17, 0.04, z, 0.04, 0.055), (0.254, 0.03, z, 0.03, 0.042)], e=3, z=(ze + 0.21, 1.22, 0.51))
        if fine:
            k.cone(f"toe-glint-{sfx}", f"toe-{sfx}", "white", (0.19, 0.068, z - 0.04 * s), (0.236, 0.05, z - 0.044 * s), 0.006, 0.002, z=(ze + 0.3 if near else None, None, None))
        z = 0.19 * s
        za = 6.2 if near else 0.5
        k.mat("hivis-softshell")
        upper = two([(0, 1.532, z, 0.04, 0.04), (0, 1.48, z, 0.062, 0.064), (0, 1.35, z, 0.062, 0.064), (0, 1.14, z, 0.05, 0.05)]) if fine else [(0, 1.51, z, 0.06, 0.058), (0, 1.14, z, 0.05, 0.048)]
        fore = two([(0, 1.18, z, 0.048, 0.048), (0, 1.08, z, 0.048, 0.047), (0, 0.9, z, 0.038, 0.038)]) if not sign else [(0, 1.18, z, 0.05, 0.048), (0, 0.8, z, 0.042, 0.04)]
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", jacket_ink, "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", jacket_ink, "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        if mid:
            k.loft(f"upper-arm-shade-{sfx}", f"arm-{sfx}", "tone-dark", "y", band(upper[1:] if fine else upper), e=8, z=(za + 0.02, 4.62, None), role="texture")
        if fine:
            k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-dark", "y", band(fore), e=8, z=(za + 0.03, 6.02, None), role="texture")
            k.loft(f"cuff-strap-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 0.946, z, 0.041, 0.041), (0, 0.912, z, 0.04, 0.04)], z=(za + 0.2, 6.15, 1.25))
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "black", (-0.046, 1.176, z - 0.048 * s), (0.03, 1.14, z - 0.049 * s), 0.005, z=(za + 0.15 if near else None, None, None))
        k.mat("fabric-glove")
        zh = (za + 0.3, 6.2, 1.3)
        if not sign:
            k.loft(f"fist-{sfx}", f"hand-{sfx}", "white", "y", two([(0.0, 0.905, z, 0.028, 0.034), (-0.012, 0.84, z, 0.04, 0.046), (-0.024, 0.785, z, 0.042, 0.046)]), e=4, z=zh, role=skin)
        if mid:
            k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.0, 0.872, z - 0.03 * s), (-0.04, 0.8, z - 0.05 * s), 0.014, 0.01, z=tuple(v + 0.03 for v in zh), role="detail")
        if fine:
            for n, zz in enumerate((-0.022, 0.0, 0.022)):
                k.cone(f"knuckle-line-{n + 1}-{sfx}", f"hand-{sfx}", "black", (-0.064, 0.812, z + zz), (-0.04, 0.778, z + zz), 0.003, 0.001, z=(None, None, None))
    k.mat("cotton-workwear")
    if not sign:
        k.loft("seat", "pelvis", "black", "y", [(-0.008, 0.855, 0, 0.121, 0.17), (-0.008, 1.0, 0, 0.121, 0.17)], e=4, z=(3.6, 0.9, None), region="trousers")
    k.mat("hivis-softshell")
    if mid:
        hem = [(0.004, 0.93, 0, 0.138, 0.196), (0.004, 1.08, 0, 0.138, 0.196)]
        jacket = two([(0.004, 1.05, 0, 0.138, 0.196), (0.004, 1.3, 0, 0.14, 0.2), (0.002, 1.48, 0, 0.13, 0.196)]) + [(0.0, 1.556, 0, 0.07, 0.09)]
        k.loft("jacket-hem", "pelvis", jacket_ink, "y", hem, e=4, z=(4.0, 4.0, 1.9), region="jacket")
        k.loft("jacket", "torso", jacket_ink, "y", jacket, e=4, z=(4.01, 4.01, 2.0), region="jacket")
        k.loft("jacket-hem-shade", "pelvis", "tone-dark", "y", band(hem), e=8, z=(4.05, 4.05, None), role="texture")
        k.loft("jacket-shade", "torso", "tone-dark", "y", band(jacket[:-1]), e=8, z=(4.06, 4.06, None), role="texture")
        k.loft("collar", "torso", jacket_ink, "y", [(-0.006, 1.53, 0, 0.078, 0.084), (-0.006, 1.584, 0, 0.074, 0.08)], e=3, z=(4.2, 4.2, 2.02))
        k.loft("band-low", "torso", "white", "y", [(0.004, 1.066, 0, 0.142, 0.2), (0.004, 1.114, 0, 0.142, 0.2)], e=4, z=(4.1, 4.1, None), role="detail")
        k.loft("band-high", "torso", "white", "y", [(0.004, 1.166, 0, 0.143, 0.203), (0.004, 1.214, 0, 0.143, 0.203)], e=4, z=(4.11, 4.11, None), role="detail")
    else:
        k.loft("jacket", "torso", "white", "y", [(0.004, 0.93 if not sign else 0.87, 0, 0.138, 0.196), (0.004, 1.3, 0, 0.14, 0.2), (0.002, 1.56, 0, 0.09, 0.12)], e=4, z=(4.01, 4.01, 2.0))
    if fine:
        k.loft("zip", "torso", "black", "y", [(0.142, 1.24, 0, 0.005, 0.006), (0.134, 1.5, 0, 0.005, 0.006)], e=6, z=(None, 4.3, None), role="texture")
        k.cone("waist-fold", "torso", "black", (-0.1, 1.36, -0.201), (0.0, 1.27, -0.203), 0.006, z=(4.3, None, None))
    k.mat("skin")
    if not sign:
        k.loft("neck", "neck", "white", "y", [(0.0, 1.5, 0, 0.056, 0.054), (0.012, 1.65, 0, 0.05, 0.05)], e=2.5, z=(3.8, 3.8, None), region="face-skin", role=skin)


def cap(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    k.mat("wool-cap")
    dome = [(0.022, HY + 0.072, 0, 0.104, 0.084), (0.02, HY + 0.13, 0, 0.096, 0.08), (0.016, HY + 0.166, 0, 0.06, 0.05), (0.014, HY + 0.18, 0, 0.022, 0.02)]
    k.loft("cap", "head", "black", "y", dome if mid else [dome[0], dome[1], (0.016, HY + 0.18, 0, 0.05, 0.044)], e=2.5, z=(5.5, 5.5, 3.5))
    if mid:
        k.loft("cap-cuff", "head", "white", "y", [(0.022, HY + 0.064, 0, 0.108, 0.088), (0.022, HY + 0.09, 0, 0.108, 0.088)], e=2.5, z=(5.52, 5.52, 3.45), role="detail")
        k.loft("cap-brim", "head", "black", "x", [(0.11, HY + 0.064, 0, 0.012, 0.07), (0.16, HY + 0.06, 0, 0.01, 0.06), (0.189, HY + 0.056, 0, 0.008, 0.036)], e=4, z=(5.54, 5.54, 3.4))
    else:
        k.loft("cap-brim", "head", "black", "x", [(0.1, HY + 0.066, 0, 0.016, 0.07), (0.189, HY + 0.058, 0, 0.012, 0.04)], e=4, z=(5.54, 5.54, 3.4))
    if fine:
        k.cone("cap-glint", "head", "white", (-0.03, HY + 0.158, -0.052), (0.03, HY + 0.166, -0.038), 0.007, 0.002, z=(5.6, None, None))
        k.pl("cap-glint", "head", K([(-0.04, 0.05), (0.01, 0.06), (0.06, 0.044)], 0.012, peak=0.5), "white", role="texture", z=3.6)
        k.fr("cap-glint", "head", K([(-0.06, HY + 0.13), (-0.04, HY + 0.158), (-0.008, HY + 0.17)], 0.01, peak=0.5), "white", role="texture", z=5.6)


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.07, -0.085), (0.0, -0.06), (-0.03, -0.03), (-0.085, 0.03, "s"), (-0.075, 0.09), (0.1, 0.09), (0.105, 0.062), (0.128, 0.024), (0.108, 0.014), (0.111, -0.004), (0.103, -0.014), (0.107, -0.028), (0.1, -0.06, "s")])), "white", z=5, region="face-skin")
    k.el("mouth", "head", K(e([(0.078, -0.024), (0.094, -0.03), (0.106, -0.02)]), 0.005, peak=0.6), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.056, 0.064), (0.082, 0.07), (0.106, 0.056)]), 0.011, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.088, HY + 0.044, 0.011, 0.018), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.085, HY + 0.052, 0.0045, 0.0055), "white", role="texture", z=5.3)
    k.el("ear", "head", G(e([(-0.016, 0.062), (0.002, 0.07, "s"), (0.011, 0.046, "s"), (0.001, 0.012), (-0.014, 0.022)])), "white", role="detail", z=5.35)
    k.el("hair-nape", "head", P(e([(-0.09, 0.08), (-0.096, 0.02), (-0.072, 0.03), (-0.076, -0.024), (-0.048, 0.004), (-0.038, -0.03), (-0.022, 0.03), (-0.026, 0.068), (0.0, 0.074), (0.014, 0.04), (0.028, 0.08)])), "black", z=5.3, region="hair")
    k.fr("face", "head", G(f([(0, -0.088), (0.05, -0.058), (0.078, 0.0, "s"), (0.084, 0.06, "s"), (0.078, 0.09), (-0.078, 0.09), (-0.084, 0.06, "s"), (-0.078, 0.0, "s"), (-0.05, -0.058)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(f([(0.0, 0.016), (0.009, -0.004), (-0.002, 0.0)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.024, -0.03), (0, -0.04), (0.024, -0.03)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.08, 0.06), (s * 0.096, 0.066, "s"), (s * 0.1, 0.036, "s"), (s * 0.084, 0.01)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.068, 0.058), (s * 0.042, 0.07), (s * 0.016, 0.056)]), 0.011, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.042, HY + 0.042, 0.014, 0.02), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.005, HY + 0.05, 0.0055, 0.0065), "white", role="texture", z=5.3)
        k.fr(f"sideburn-{sfx}", "head", P(f([(s * 0.08, 0.086), (s * 0.086, 0.01), (s * 0.068, 0.046)])), "black", z=5.3, region="hair")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.064, HY - 0.082, 0, 0.02, 0.016), (HX + 0.046, HY - 0.056, 0, 0.05, 0.05), (HX + 0.012, HY + 0.0, 0, 0.092, 0.078), (HX + 0.006, HY + 0.06, 0, 0.092, 0.082), (HX + 0.006, HY + 0.09, 0, 0.08, 0.076)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.098, HY + 0.028, 0), (HX + 0.128, HY + 0.024, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.094, HY - 0.03, 0), (0.007, 0.003, 0.022), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX - 0.002, HY + 0.04, 0.084 * s), (0.014, 0.028, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.094, HY + 0.043, 0.042 * s), (0.008, 0.02, 0.014), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.1005, HY + 0.051, 0.042 * s - 0.005), (0.004, 0.0065, 0.0055), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.094, HY + 0.064, 0.044 * s), (0.011, 0.006, 0.028), rot=[("y", -22 * s)], role="texture")
    k.mat("hair")
    k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.04, 0), (0.046, 0.05, 0.078))
    for i, tip in enumerate([(-0.096, 0.02, 0.03), (-0.076, -0.024, -0.02), (-0.04, -0.03, 0.066), (-0.04, -0.03, -0.066), (0.014, 0.04, 0.086), (0.014, 0.04, -0.086)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX - 0.04, HY + 0.05, tip[2] * 0.8), (HX + tip[0], HY + tip[1], tip[2]), 0.022, 0)


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid = scale == "100"
    role = "body" if mid else "detail"
    if scale == "500":
        k.el("face", "head", P(e([(0.07, -0.085), (-0.03, -0.05), (-0.06, 0.08), (0.1, 0.08), (0.128, 0.024)])), "white", z=5, role="detail")
        k.fr("face", "head", P(f([(0, -0.088), (0.066, -0.03), (0.084, 0.08), (-0.084, 0.08), (-0.066, -0.03)])), "white", z=5, role="detail")
        k.mat("skin")
        k.loft("face", "head", "white", "y", [(HX + 0.056, HY - 0.08, 0, 0.03, 0.03), (HX + 0.014, HY + 0.0, 0, 0.098, 0.082), (HX + 0.006, HY + 0.08, 0, 0.09, 0.08)], e=2.5, z=None)
        return
    k.el("face", "head", P(e([(0.07, -0.085), (0.0, -0.06), (-0.03, -0.03), (-0.085, 0.03), (-0.075, 0.09), (0.1, 0.09), (0.106, 0.06), (0.128, 0.024), (0.108, 0.01), (0.104, -0.04)])), "white", z=5, region="face-skin", role=role)
    k.fr("face", "head", P(f([(0, -0.088), (0.052, -0.056), (0.082, 0.0), (0.084, 0.09), (-0.084, 0.09), (-0.082, 0.0), (-0.052, -0.056)])), "white", z=5, region="face-skin", role=role)
    if mid:
        k.el("eye", "head", P(e([(0.052, 0.07), (0.08, 0.078), (0.108, 0.06), (0.098, 0.022), (0.074, 0.024)])), "black", role="texture", z=5.2)
        k.el("eye-glint", "head", E(HX + 0.084, HY + 0.052, 0.006, 0.007), "white", role="texture", z=5.3)
        k.el("hair-nape", "head", P(e([(-0.09, 0.08), (-0.096, 0.02), (-0.072, 0.03), (-0.074, -0.03), (-0.03, 0.01), (0.0, 0.07), (0.028, 0.08)])), "black", z=5.3, region="hair")
        k.fr("nose", "head", P(f([(0.0, 0.018), (0.011, -0.006), (-0.003, 0.0)])), "black", role="texture", z=5.2)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(f([(s * 0.072, 0.062), (s * 0.042, 0.076), (s * 0.014, 0.06), (s * 0.026, 0.02), (s * 0.056, 0.02)])), "black", role="texture", z=5.2)
            k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.006, HY + 0.052, 0.007, 0.008), "white", role="texture", z=5.3)
    else:
        k.el("eye", "head", P(e([(0.05, 0.064), (0.11, 0.064), (0.112, 0.028), (0.06, 0.028)])), "black", role="texture", z=5.2)
        k.fr("eye", "head", P(f([(-0.074, 0.064), (0.074, 0.064), (0.07, 0.028), (0.02, 0.028), (0, 0.044), (-0.02, 0.028), (-0.07, 0.028)])), "black", role="texture", z=5.2)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.064, HY - 0.082, 0, 0.02, 0.016), (HX + 0.012, HY + 0.0, 0, 0.092, 0.078), (HX + 0.006, HY + 0.09, 0, 0.08, 0.076)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (HX + 0.096, HY + 0.03, 0), (HX + 0.128, HY + 0.024, 0), 0.015, 0, role="detail")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (HX + 0.092, HY + 0.05, 0.043 * s), (0.009, 0.028, 0.03), rot=[("y", -22 * s)], role="detail")
            k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.1, HY + 0.053, 0.042 * s - 0.006), (0.005, 0.008, 0.007), role="texture")
        k.mat("hair")
        k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.04, 0), (0.046, 0.05, 0.078))
        k.cap("hair-spike-1", "head", "black", (HX - 0.04, HY + 0.05, 0), (HX - 0.074, HY - 0.03, 0), 0.03, 0)
    else:
        k.box("eye", "head", "black", (HX + 0.09, HY + 0.046, 0), (0.03, 0.036, 0.146), role="texture")


def figure(k, scale):
    body(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    cap(k, scale)
    truck(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
