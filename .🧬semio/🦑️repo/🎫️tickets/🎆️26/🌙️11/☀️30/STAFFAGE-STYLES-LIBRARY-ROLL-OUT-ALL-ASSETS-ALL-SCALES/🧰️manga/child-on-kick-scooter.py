"""🛴️ Manga child on a kick scooter at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: a white helmet with black vents over a jagged fringe and a spiky pale ponytail, very large eyes, a white jacket with a screentone shadow plane, a spot-black backpack, black leggings, white sneakers and a scooter of black tubes with white-rimmed wheels."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "child-on-kick-scooter"
SCALES = ["50", "100", "200", "500"]
HY = 1.165
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the child on the kick scooter: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Limbs, jacket, backpack, helmet, deck, stem and wheels are lofts on their own bones, so the glide, the kick and the brake move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Kindes auf dem Tretroller gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Jacke, Rucksack, Helm, Trittbrett, Lenkstange und Räder sind Lofts auf eigenen Knochen, Gleiten, Anschieben und Bremsen bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga schoolchild on a scooter: a white helmet with three black vent strokes and a spot-black shadow plane, a jagged pale fringe and a spiky ponytail drawn white with black strands, eyes of a quarter of the face height under a heavy lash, a small pointed nose, a white jacket with a black zip line and a 20 % screentone plane on the side away from the light, a spot-black backpack with white glints, black leggings with a white rim towards the light, white sneakers on a black sole, and a scooter of black tubes with a white glint, a black deck, a white handlebar with black grips and black tyres around white rims with a five-blade star.",
            "Ein Manga-Schulkind auf dem Roller: weißer Helm mit drei schwarzen Lüftungsstrichen und schwarzer Schattenfläche, gezackter heller Pony und stacheliger Pferdeschwanz, weiß mit schwarzen Strähnen gezeichnet, Augen von einem Viertel der Gesichtshöhe unter schwerem Lid, kleine spitze Nase, weiße Jacke mit schwarzer Reißverschlusslinie und 20-%-Rasterfläche auf der lichtabgewandten Seite, schwarzer Rucksack mit weißen Glanzstrichen, schwarze Leggings mit weißem Saum zum Licht, weiße Turnschuhe auf schwarzer Sohle und ein Roller aus schwarzen Rohren mit weißem Glanzstrich, schwarzem Trittbrett, weißem Lenker mit schwarzen Griffen und schwarzen Reifen um weiße Felgen mit Fünfblattstern.",
        ),
        "proportions": text(
            "Standing height, joints, limb lengths, backpack, deck length, wheel diameter of 141 mm and handlebar height are the measured ones; the head under the helmet is drawn slightly larger with a short pointed chin, the eyes are larger than an adult's.",
            "Standhöhe, Gelenke, Gliedmaßenlängen, Rucksack, Trittbrettlänge, Raddurchmesser von 141 mm und Lenkerhöhe sind die gemessenen; der Kopf unter dem Helm ist etwas größer gezeichnet mit kurzem spitzem Kinn, die Augen sind größer als bei Erwachsenen.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the hand is a fist with a thumb; the helmet is one stepped dome; stem, neck arm and fork are straight black tubes; folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die Hand ist eine Faust mit Daumen; der Helm ist eine gestufte Kuppel; Lenkstange, Schwanenhals und Gabel sind gerade schwarze Rohre; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Fingers, laces, buttons, the sternum strap buckle, the folding hinge pin, the clamp lever, the brake pad and the grip tape texture.", "Finger, Schnürsenkel, Knöpfe, die Schnalle des Brustgurts, der Bolzen des Klappgelenks, der Klemmhebel, der Bremsbelag und die Struktur des Griptapes."),
    },
    "100": {
        "essence": text(
            "The manga child at 13 mm on paper: white helmet with one black vent and a black shadow plane, pale fringe of four spikes and a three-spike ponytail, the eye a black wedge with one glint, white jacket with one 20 % band, black backpack and leggings, white sneakers on a black sole, the scooter in black tubes with a white handlebar and black tyres around white rims.",
            "Das Manga-Kind mit 13 mm auf dem Papier: weißer Helm mit einem schwarzen Lüftungsstrich und schwarzer Schattenfläche, heller Pony aus vier Stacheln und Pferdeschwanz aus drei, das Auge ein schwarzer Keil mit einem Glanzpunkt, weiße Jacke mit einem 20-%-Band, Rucksack und Leggings schwarz, weiße Turnschuhe auf schwarzer Sohle, der Roller in schwarzen Rohren mit weißem Lenker und schwarzen Reifen um weiße Felgen.",
        ),
        "proportions": text("Height, joints, backpack, deck, wheels and handlebar as measured; head and eyes as at 1:50.", "Höhe, Gelenke, Rucksack, Trittbrett, Räder und Lenker wie gemessen; Kopf und Augen wie bei 1:50."),
        "simplified": text("Two sections per limb loft; head tube, stem and clamp are one tube; the wheel is tyre, rim and hub.", "Zwei Schnitte je Gliedmaßen-Loft; Steuerrohr, Lenkstange und Klemme sind ein Rohr; das Rad besteht aus Reifen, Felge und Nabe."),
        "omitted": text("Mouth, brows, helmet straps, backpack straps and pocket seam, zip line, cuffs, the wheel star, struts and the glints.", "Mund, Brauen, Helmriemen, Rucksackträger und Taschennaht, Reißverschlusslinie, Bündchen, der Radstern, Streben und die Glanzstriche."),
    },
    "200": {
        "essence": text(
            "The child at 7 mm: a thin-lined white helmet with a black shadow plane, the eyes one black dash, a white ponytail spike, white jacket, black backpack, black legs, white wedge shoes, and the scooter as black strokes at true width with black wheel discs and a white hub dot.",
            "Das Kind mit 7 mm: dünn umrissener weißer Helm mit schwarzer Schattenfläche, die Augen ein schwarzer Balken, ein weißer Pferdeschwanzstachel, weiße Jacke, schwarzer Rucksack, schwarze Beine, weiße Keilschuhe und der Roller als schwarze Striche in wahrer Breite mit schwarzen Radscheiben und weißem Nabenpunkt.",
        ),
        "proportions": text("Height, joints, backpack, deck, wheels and handlebar as measured; tubes keep their true section and are never thickened.", "Höhe, Gelenke, Rucksack, Trittbrett, Räder und Lenker wie gemessen; Rohre behalten ihren wahren Querschnitt und werden nie verdickt."),
        "simplified": text("Jacket from hem to collar is one loft; hand and cuff are one wedge; shoe and toe are one wedge each; stem and neck arm are one black tube each.", "Die Jacke ist vom Saum bis zum Kragen ein Loft; Hand und Bündchen sind ein Keil; Schuh und Zehe sind je ein Keil; Lenkstange und Schwanenhals sind je ein schwarzes Rohr."),
        "omitted": text("Nose, glints, fringe, vents, soles, the screentone plane of the jacket (it would be narrower than 1.2 mm), fender, fork blades, rims and grips as separate parts.", "Nase, Glanzpunkte, Pony, Lüftungen, Sohlen, die Rasterfläche der Jacke (sie wäre schmaler als 1,2 mm), Schutzblech, Gabelscheiden, Felgen und Griffe als eigene Teile."),
    },
    "500": {
        "essence": text(
            "The child as a sign of 2.7 mm: a white helmet dome with a black front half over a white face wedge, a white jacket, a spot-black backpack and black legs, and the scooter as a black deck stroke, a black stem stroke, a black handlebar and two black wheel discs.",
            "Das Kind als Zeichen von 2,7 mm: weiße Helmkuppel mit schwarzer Vorderhälfte über weißem Gesichtskeil, weiße Jacke, flächenschwarzer Rucksack und schwarze Beine und der Roller als schwarzer Trittbrettstrich, schwarzer Lenkstangenstrich, schwarzer Lenker und zwei schwarze Radscheiben.",
        ),
        "proportions": text("Height, backpack depth, wheelbase, wheel diameter and handlebar height and width as measured.", "Höhe, Rucksacktiefe, Radstand, Raddurchmesser und Höhe und Breite des Lenkers wie gemessen."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm and the shoe into a white wedge; the scooter is five solids.", "Ein Loft je Gliedmaßenabschnitt, die Hand ist mit dem Unterarm verschmolzen, der Schuh ein weißer Keil; der Roller besteht aus fünf Körpern."),
        "omitted": text("Every face detail, ponytail, neck, hands, the neck arm, fork, fender and all shadow planes but the helmet's.", "Jedes Gesichtsdetail, Pferdeschwanz, Hals, Hände, Schwanenhals, Gabel, Schutzblech und alle Schattenflächen außer der des Helms."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text("The drawing as a body: a pointed child face with large inset black eyes under a stepped white helmet dome with a black corner band and three vent cones, white fringe and ponytail cones, a boxy white jacket with a proud 20 % band and a black zip strip, a spot-black backpack with pocket, black leggings with white rim bands, white sneakers on black sole slabs, fists with thumbs, and a scooter of black tubes, a black deck, a white handlebar with black grips and wheels of tyre, white rim, hub and a five-blade star.", "Die Zeichnung als Körper: spitzes Kindergesicht mit großen eingesetzten schwarzen Augen unter gestufter weißer Helmkuppel mit schwarzem Eckband und drei Lüftungskegeln, weiße Pony- und Pferdeschwanzkegel, kantige weiße Jacke mit vorstehendem 20-%-Band und schwarzem Reißverschlussstreifen, schwarzer Rucksack mit Tasche, schwarze Leggings mit weißen Saumbändern, weiße Turnschuhe auf schwarzen Sohlenplatten, Fäuste mit Daumen und ein Roller aus schwarzen Rohren, schwarzem Trittbrett, weißem Lenker mit schwarzen Griffen und Rädern aus Reifen, weißer Felge, Nabe und Fünfblattstern."),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 5 mm proud, rims 1.5 mm.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 5 mm vor, Felgen 1,5 mm."),
        "simplified": text("One loft per segment overlapping at the joints; tubes are round two-section lofts; spikes, vents and folds are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Rohre sind runde Lofts aus zwei Schnitten; Stacheln, Lüftungen und Falten sind Kegel."),
        "omitted": text("Fingers, laces, buttons, hinge pin, clamp lever, brake pad and grip tape.", "Finger, Schnürsenkel, Knöpfe, Gelenkbolzen, Klemmhebel, Bremsbelag und Griptape."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: helmet dome with a black corner band and one vent cone, fringe and ponytail cones, wedge eyes with a glint, white jacket with a proud 20 % band, black backpack and leggings, white sneakers on black soles, fists, and the scooter in black tubes with white handlebar, black tyres, white rims and black hubs.", "Die Zeichnung 1:100 als Körper: Helmkuppel mit schwarzem Eckband und einem Lüftungskegel, Pony- und Pferdeschwanzkegel, Keilaugen mit Glanzpunkt, weiße Jacke mit vorstehendem 20-%-Band, Rucksack und Leggings schwarz, weiße Turnschuhe auf schwarzen Sohlen, Fäuste und der Roller in schwarzen Rohren mit weißem Lenker, schwarzen Reifen, weißen Felgen und schwarzen Naben."),
        "proportions": text("All measures as drawn; bands stand 3 to 6 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 6 mm vor."),
        "simplified": text("Two sections per limb loft, three for helmet and face.", "Zwei Schnitte je Gliedmaßen-Loft, drei für Helm und Gesicht."),
        "omitted": text("Mouth, brows, straps, zip strip, cuffs, wheel star and struts.", "Mund, Brauen, Riemen, Reißverschlussstreifen, Bündchen, Radstern und Streben."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: helmet dome with a black corner band, one black band across the face, a ponytail cone, one white jacket loft, black backpack and legs, white wedge shoes and hands, and the scooter as black tubes at true section with black wheel discs and white hub discs.", "Die Zeichnung 1:200 als Körper: Helmkuppel mit schwarzem Eckband, ein schwarzes Band quer über das Gesicht, ein Pferdeschwanzkegel, ein weißer Jacken-Loft, Rucksack und Beine schwarz, weiße Keilschuhe und Hände und der Roller als schwarze Rohre in wahrem Querschnitt mit schwarzen Radscheiben und weißen Nabenscheiben."),
        "proportions": text("All measures as drawn; the helmet band stands 8 mm proud so it survives the ink hull.", "Alle Maße wie gezeichnet; das Helmband steht 8 mm vor, damit es die Tuschehülle übersteht."),
        "simplified": text("Two sections per loft, three for helmet, face and jacket.", "Zwei Schnitte je Loft, drei für Helm, Gesicht und Jacke."),
        "omitted": text("Nose, glints, fringe, vents, soles, fender, fork and grips.", "Nase, Glanzpunkte, Pony, Lüftungen, Sohlen, Schutzblech, Gabel und Griffe."),
    },
    "500": {
        "essence": text("The sign as a body of twenty solids: white helmet dome with a black front band over a white face loft, white jacket and arms, black backpack and legs, white shoes, and a scooter of a black deck, stem, handlebar and two wheel discs; the ink hull is the shadow.", "Das Zeichen als Körper aus zwanzig Körpern: weiße Helmkuppel mit schwarzem Vorderband über weißem Gesichts-Loft, Jacke und Arme weiß, Rucksack und Beine schwarz, weiße Schuhe und ein Roller aus schwarzem Trittbrett, Lenkstange, Lenker und zwei Radscheiben; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; tubes keep their true section.", "Alle Maße wie gezeichnet; Rohre behalten ihren wahren Querschnitt."),
        "simplified": text("Two sections per loft.", "Zwei Schnitte je Loft."),
        "omitted": text("Eyes, ponytail, neck, hands, neck arm, fork and fender.", "Augen, Pferdeschwanz, Hals, Hände, Schwanenhals, Gabel und Schutzblech."),
    },
}

STAR = [(0.0, 0.046), (0.009, 0.014), (0.044, 0.014), (0.016, -0.006), (0.027, -0.037), (0.0, -0.018), (-0.027, -0.037), (-0.016, -0.006), (-0.044, 0.014), (-0.009, 0.014)]
WHEELS = (("rear", -0.14), ("front", 0.42))


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.84, 0.14)


def wheels(k, tyre=0.0705, rim_r=0.047, star=True, hub="black"):
    k.mat("pu-wheel")
    for name, x in WHEELS:
        bone = f"wheel-{name}"
        k.loft(f"tyre-{name}", bone, "black", "z", [(x, 0.0725, -0.015, tyre, tyre), (x, 0.0725, 0.015, tyre, tyre)], e=2, z=(2.2, 6.9 if name == "front" else 0.6, 0.35))
        if rim_r:
            k.loft(f"rim-{name}", bone, "white", "z", [(x, 0.0725, -0.0165, rim_r, rim_r), (x, 0.0725, 0.0165, rim_r, rim_r)], e=2, z=(2.25, None, None), role="detail")
        if star:
            k.el(f"star-{name}", bone, P([(x + px, 0.0725 + py) for px, py in STAR]), "black", role="texture", z=2.3)
            k.ext(f"star-{name}", bone, "black", "side", [(x + px, 0.0725 + py) for px, py in STAR], -0.018, 0.018, role="texture")
        elif hub:
            k.loft(f"hub-{name}", bone, hub, "z", [(x, 0.0725, -0.019, 0.02, 0.02), (x, 0.0725, 0.019, 0.02, 0.02)], e=2, z=(2.3, None, None), role="texture")


def scooter(k, scale):
    fine = scale in ("50", "100")
    k.mat("alu-deck")
    k.loft("deck", "frame", "black", "x", [(-0.055, 0.071, 0, 0.014, 0.06), (0.275, 0.071, 0, 0.014, 0.06)], e=8, z=(2.0, 0.8, 0.3))
    if fine:
        k.loft("fender", "frame", "black", "x", [(-0.204, 0.1, 0, 0.012, 0.022), (-0.13, 0.15, 0, 0.009, 0.022), (-0.046, 0.098, 0, 0.01, 0.022)], e=6, z=(2.05, 0.7, 0.4))
        k.loft("deck-glint", "frame", "white", "x", [(-0.03, 0.077, -0.058, 0.003, 0.004), (0.24, 0.077, -0.058, 0.003, 0.004)], e=6, z=(2.1, None, None), role="texture")
        for sfx, s in (("l", 1), ("r", -1)):
            k.loft(f"fork-{sfx}", "frame", "black", "y", [(0.42, 0.062, 0.0235 * s, 0.014, 0.005), (0.404, 0.18, 0.0235 * s, 0.02, 0.005)], e=6, z=(2.4 if s < 0 else None, 6.95, 0.42))
            if scale == "50":
                k.loft(f"strut-{sfx}", "frame", "black", "x", [(-0.164, 0.075, 0.0235 * s, 0.019, 0.005), (-0.03, 0.075, 0.0235 * s, 0.019, 0.005)], e=6, z=(2.4 if s < 0 else None, None, 0.42))
    k.mat("alu-stem")
    if scale != "500":
        k.limb("neck-arm", "frame", "black", [(0.42, 0.088, 0, 0.02, 0.019), (0.536, 0.228, 0, 0.02, 0.019)], e=4, z=(2.3, 6.7, 0.45), turn=False)
    if fine:
        k.limb("head-tube", "frame", "black", [(0.538, 0.176, 0, 0.023, 0.023), (0.522, 0.284, 0, 0.023, 0.023)], e=2, z=(2.32, 6.72, 0.46), turn=False)
        k.limb("stem", "frame", "black", [(0.524, 0.27, 0, 0.017, 0.017), (0.485, 0.53, 0, 0.017, 0.017), (0.483, 0.552, 0, 0.022, 0.022), (0.482, 0.556, 0, 0.015, 0.015), (0.449, 0.776, 0, 0.015, 0.015)], e=2, z=(2.34, 6.74, 1.22), turn=False)
        k.cone("stem-glint", "frame", "white", (0.505, 0.3, -0.006), (0.47, 0.5, -0.006), 0.004, 0.001, z=(2.4, None, None), local=True)
        k.loft("handlebar", "frame", "white", "z", [(0.296, 0.78, -0.07, 0.011, 0.011), (0.296, 0.78, 0.07, 0.011, 0.011)], e=2, z=(2.45, 6.5, 1.24), role="detail")
        k.mat("rubber-grip")
        for sfx, s in (("l", 1), ("r", -1)):
            k.loft(f"grip-{sfx}", "frame", "black", "z", sorted([(0.296, 0.78, 0.06 * s, 0.019, 0.019), (0.296, 0.78, 0.172 * s, 0.019, 0.019)], key=lambda p: p[2]), e=2, z=(2.46 if s < 0 else None, 6.52, 1.25))
    else:
        k.limb("stem", "frame", "black", [(0.538, 0.18, 0, 0.02, 0.02), (0.449, 0.776, 0, 0.016, 0.016)] if scale == "200" else [(0.47, 0.08, 0, 0.022, 0.022), (0.545, 0.2, 0, 0.022, 0.022), (0.449, 0.776, 0, 0.018, 0.018)], e=2, z=(2.34, 6.74, 1.22), turn=False)
        k.loft("handlebar", "frame", "black", "z", [(0.296, 0.78, -0.172, 0.016, 0.016), (0.296, 0.78, 0.172, 0.016, 0.016)], e=2, z=(2.45, 6.5, 1.24))


def body(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.065 * s
        k.mat("leggings-knit")
        thigh = two([(0, 0.7, z, 0.058, 0.054), (0.002, 0.5, z, 0.05, 0.046), (0.002, 0.345, z, 0.04, 0.038)])
        shank = two([(0.002, 0.37, z, 0.04, 0.037), (-0.004, 0.25, z, 0.04, 0.034), (0, 0.06, z, 0.027, 0.026)])
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", thigh, z=(ze, 1.0, 0.7), region="leggings")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", shank, z=(ze + 0.01, 1.01, 0.69), region="leggings")
        if mid:
            k.loft(f"thigh-rim-{sfx}", f"thigh-{sfx}", "white", "y", rim(thigh), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
            k.loft(f"shank-rim-{sfx}", f"shank-{sfx}", "white", "y", rim(shank), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
        if fine:
            k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "white", (-0.03, 0.372, z - 0.036 * s), (0.02, 0.35, z - 0.038 * s), 0.004, z=(ze + 0.15 if near else None, None, None))
        k.mat("sneaker-textile")
        if mid:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", two([(-0.06, 0.036, z, 0.036, 0.03), (0.0, 0.042, z, 0.042, 0.038), (0.09, 0.028, z, 0.028, 0.04)]), e=3, z=(ze + 0.2, 1.2, 0.5), region=f"sneaker-{sfx}")
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "white", "x", two([(0.084, 0.027, z, 0.027, 0.04), (0.13, 0.022, z, 0.022, 0.038), (0.156, 0.016, z, 0.016, 0.026)]), e=3, z=(ze + 0.21, 1.22, 0.51), region=f"sneaker-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "black", "x", [(-0.062, 0.008, z, 0.008, 0.032), (0.09, 0.008, z, 0.008, 0.042)], e=6, z=(ze + 0.25, 1.25, None), role="texture")
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "black", "x", [(0.084, 0.008, z, 0.008, 0.042), (0.158, 0.008, z, 0.008, 0.028)], e=6, z=(ze + 0.26, 1.26, None), role="texture")
        elif scale == "200":
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.062, 0.036, z, 0.036, 0.034), (0.09, 0.03, z, 0.03, 0.042)], e=3, z=(ze + 0.2, 1.2, 0.5), role="detail")
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "white", "x", [(0.084, 0.03, z, 0.03, 0.042), (0.157, 0.02, z, 0.02, 0.03)], e=3, z=(ze + 0.21, 1.22, 0.51), role="detail")
        else:
            k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.062, 0.036, z, 0.036, 0.036), (0.157, 0.026, z, 0.026, 0.04)], e=3, z=(ze + 0.2, 1.2, 0.5), role="detail")
        if fine:
            k.cone(f"shoe-stripe-{sfx}", f"foot-{sfx}", "black", (-0.02, 0.06, z - 0.036 * s), (0.05, 0.02, z - 0.04 * s), 0.005, 0.002, z=(ze + 0.3 if near else None, None, None), d3=False)
        z = 0.118 * s
        za = 6.0 if near else 0.5
        k.mat("zip-jacket")
        upper = two([(0, 1.072, z, 0.03, 0.03), (0, 1.03, z, 0.046, 0.045), (0, 0.79, z, 0.036, 0.036)]) if fine else [(0, 1.06, z, 0.044, 0.044), (0, 0.79, z, 0.037, 0.037)]
        fore = [(0, 0.82, z, 0.036, 0.035), (0, 0.64, z, 0.03, 0.03)] if scale != "500" else [(0, 0.82, z, 0.038, 0.037), (0, 0.53, z, 0.032, 0.03)]
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "white", "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        if mid:
            k.loft(f"forearm-shade-{sfx}", f"forearm-{sfx}", "tone-light", "y", band(fore), e=8, z=(za + 0.03, 6.02, None), role="texture")
        if fine:
            k.loft(f"upper-arm-shade-{sfx}", f"arm-{sfx}", "tone-light", "y", band(upper[1:]), e=8, z=(za + 0.02, 4.62, None), role="texture")
            k.loft(f"cuff-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 0.662, z, 0.033, 0.033), (0, 0.634, z, 0.032, 0.032)], z=(za + 0.2, 6.15, 1.25))
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "black", (-0.03, 0.816, z - 0.036 * s), (0.024, 0.79, z - 0.037 * s), 0.004, z=(za + 0.15 if near else None, None, None))
        k.mat("skin-child")
        zh = (za + 0.3, 6.6, 1.3)
        if scale != "500":
            k.loft(f"fist-{sfx}", f"hand-{sfx}", "white", "y", two([(0, 0.632, z, 0.022, 0.02), (0.004, 0.58, z, 0.032, 0.024), (0.004, 0.524, z, 0.028, 0.022)]), e=4, z=zh, role=skin)
        if mid:
            k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.02, 0.61, z - 0.01 * s), (0.036, 0.548, z - 0.016 * s), 0.011, 0.007, z=tuple(v + 0.03 for v in zh), role="detail")
        if fine:
            k.cone(f"knuckle-line-{sfx}", f"hand-{sfx}", "black", (-0.02, 0.56, z - 0.0245 * s), (0.03, 0.552, z - 0.0245 * s), 0.003, 0.001, z=(za + 0.35 if near else None, None, None))
    k.mat("leggings-knit")
    if mid:
        k.loft("seat", "pelvis", "black", "y", [(-0.006, 0.585, 0, 0.078, 0.108), (-0.006, 0.7, 0, 0.08, 0.11)], e=4, z=(2.6, 0.9, None), region="leggings")
    k.mat("zip-jacket")
    if mid:
        skirt = [(-0.005, 0.645, 0, 0.09, 0.124), (-0.005, 0.75, 0, 0.088, 0.122)]
        torso = two([(0.004, 0.69, 0, 0.092, 0.124), (0.006, 0.9, 0, 0.094, 0.128), (0.004, 1.03, 0, 0.088, 0.124)]) + [(0.0, 1.08, 0, 0.05, 0.07)]
        k.loft("skirt", "pelvis", "white", "y", skirt, e=4, z=(4.0, 4.0, 1.9), region="jacket")
        k.loft("torso", "torso", "white", "y", torso, e=4, z=(4.01, 4.01, 2.0), region="jacket")
        k.loft("skirt-shade", "pelvis", "tone-light", "y", band(skirt), e=8, z=(4.1, 4.1, None), role="texture")
        k.loft("torso-shade", "torso", "tone-light", "y", band(torso[:-1]), e=8, z=(4.11, 4.11, None), role="texture")
        k.loft("collar", "neck", "white", "y", [(0.003, 1.045, 0, 0.062, 0.066), (0.003, 1.1, 0, 0.058, 0.062)], e=3, z=(4.2, 4.2, 2.02))
    else:
        jacket = [(-0.004, 0.6, 0, 0.09, 0.124), (0.006, 0.9, 0, 0.094, 0.128), (0.002, 1.09, 0, 0.06, 0.07)]
        k.loft("torso", "torso", "white", "y", jacket, e=4, z=(4.01, 4.01, 2.0))
    if fine:
        k.loft("zip", "torso", "black", "y", [(0.095, 0.7, 0, 0.006, 0.007), (0.097, 1.02, 0, 0.006, 0.007)], e=6, z=(None, 4.3, None), role="texture")
        k.cone("waist-fold", "torso", "black", (-0.07, 0.86, -0.126), (0.0, 0.8, -0.129), 0.005, z=(4.3, None, None))
    k.mat("nylon-backpack")
    if mid:
        k.loft("backpack", "torso", "black", "y", [(-0.134, 0.755, 0, 0.058, 0.12), (-0.134, 1.05, 0, 0.056, 0.118)], e=5, z=(3.9, 3.5, 2.1))
        k.loft("backpack-pocket", "torso", "black", "y", [(-0.2, 0.775, 0, 0.024, 0.085), (-0.2, 0.915, 0, 0.022, 0.084)], e=5, z=(3.85, None, 2.08))
    else:
        k.loft("backpack", "torso", "black", "y", [(-0.15, 0.755, 0, 0.072, 0.118), (-0.134, 1.05, 0, 0.056, 0.118)], e=5, z=(3.9, 3.5, 2.1))
    if fine:
        k.cone("backpack-glint", "torso", "white", (-0.19, 1.03, -0.119), (-0.176, 0.84, -0.121), 0.006, z=(3.95, None, None))
        k.cone("pocket-glint", "torso", "white", (-0.222, 0.9, -0.05), (-0.224, 0.8, -0.06), 0.004, z=(None, None, None))
        for sfx, s in (("l", 1), ("r", -1)):
            k.loft(f"strap-{sfx}", "torso", "black", "y", [(0.094, 0.78, 0.09 * s, 0.008, 0.019), (0.096, 1.066, 0.09 * s, 0.008, 0.019)], e=6, z=(None, 4.35, None), role="detail")
            k.cone(f"strap-top-{sfx}", "torso", "black", (0.092, 1.07, 0.09 * s), (-0.085, 1.05, 0.09 * s), 0.014, 0.014, z=(4.36 if s < 0 else None, None, 2.06), role="detail")
        k.cone("sternum-strap", "torso", "black", (0.101, 0.985, -0.09), (0.101, 0.985, 0.09), 0.006, 0.006, z=(None, 4.36, None), role="detail")
    k.mat("skin-child")
    if scale != "500":
        k.loft("neck", "neck", "white", "y", [(0, 1.07, 0, 0.03, 0.03), (0.004, 1.17, 0, 0.03, 0.03)], e=2.5, z=(3.8, 3.8, None), region="face-skin", role=skin)


def head50(k):
    e = lambda pts: at(pts, 0, HY)
    k.el("face", "head", G(e([(0.05, -0.05), (0.0, -0.034), (-0.03, -0.008), (-0.07, 0.05, "s"), (-0.05, 0.1, "s"), (0.02, 0.11, "s"), (0.074, 0.1, "s"), (0.088, 0.068), (0.09, 0.05), (0.105, 0.024), (0.09, 0.014), (0.092, 0.0), (0.085, -0.008), (0.088, -0.02), (0.078, -0.042, "s")])), "white", z=5, region="face-skin")
    k.el("mouth", "head", K(e([(0.062, -0.012), (0.076, -0.02), (0.087, -0.012)]), 0.004, peak=0.6), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.036, 0.058), (0.062, 0.066), (0.088, 0.052)]), 0.011, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(0.068, HY + 0.036, 0.0125, 0.022), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(0.065, HY + 0.046, 0.005, 0.006), "white", role="texture", z=5.3)
    k.el("ear", "head", G(e([(-0.016, 0.04), (-0.002, 0.05, "s"), (0.008, 0.03, "s"), (-0.002, 0.006), (-0.014, 0.014)])), "white", role="detail", z=5.35)
    k.el("fringe", "head", P(e([(0.094, 0.066), (0.084, 0.04), (0.072, 0.07), (0.056, 0.038), (0.04, 0.072), (0.014, 0.008), (0.0, 0.064), (-0.024, 0.01), (-0.04, 0.03), (-0.07, 0.03), (-0.074, 0.08), (0.0, 0.09), (0.09, 0.09)])), "white", z=5.4, region="hair")
    k.el("ponytail", "head", P(e([(-0.066, 0.05), (-0.1, 0.036), (-0.13, -0.006), (-0.138, -0.07), (-0.124, -0.14), (-0.116, -0.086), (-0.104, -0.122), (-0.098, -0.056), (-0.084, -0.084), (-0.078, -0.016), (-0.058, 0.004)])), "white", z=5.3, region="hair")
    k.el("ponytail-strand-a", "head", K(e([(-0.09, 0.03), (-0.116, -0.01), (-0.122, -0.08)]), 0.006, peak=0.3), "black", role="texture", z=5.35)
    k.el("ponytail-strand-b", "head", K(e([(-0.076, 0.02), (-0.094, -0.01), (-0.096, -0.05)]), 0.005, peak=0.3), "black", role="texture", z=5.35)
    for i, x in enumerate((0.05, 0.0, -0.05)):
        k.el(f"vent-{i + 1}", "head", K(e([(x + 0.02, 0.134), (x + 0.004, 0.118), (x - 0.02, 0.112)]), 0.012, peak=0.4), "black", role="texture", z=5.7)
    k.el("strap-front", "head", K(e([(0.03, 0.062), (0.03, 0.01), (0.05, -0.044)]), 0.006, peak=0.5, head=0.004), "black", role="texture", z=5.36)
    k.el("strap-rear", "head", K(e([(-0.03, 0.06), (0.0, 0.01), (0.03, -0.01)]), 0.005, peak=0.5, head=0.004), "black", role="texture", z=5.36)

    k.fr("face", "head", G(e([(0, -0.052), (0.04, -0.032), (0.066, 0.01, "s"), (0.072, 0.06, "s"), (0.06, 0.1, "s"), (0, 0.11), (-0.06, 0.1, "s"), (-0.072, 0.06, "s"), (-0.066, 0.01, "s"), (-0.04, -0.032)])), "white", z=5, region="face-skin")
    k.fr("nose", "head", P(e([(0.0, 0.008), (0.007, -0.006), (-0.001, -0.004)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(e([(-0.016, -0.016), (0, -0.024), (0.016, -0.016)]), 0.004, peak=0.5), "black", role="texture", z=5.2)
    k.fr("fringe", "head", P(e([(-0.074, 0.03), (-0.06, 0.064), (-0.05, 0.032), (-0.034, 0.066), (-0.02, 0.03), (-0.004, 0.064), (0.012, 0.034), (0.028, 0.066), (0.044, 0.032), (0.058, 0.064), (0.074, 0.03), (0.078, 0.09), (-0.078, 0.09)])), "white", z=5.4, region="hair")
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(e([(s * 0.068, 0.04), (s * 0.082, 0.046, "s"), (s * 0.086, 0.02, "s"), (s * 0.072, 0.0)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(e([(s * 0.058, 0.05), (s * 0.034, 0.06), (s * 0.01, 0.048)]), 0.011, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.034, HY + 0.03, 0.0145, 0.023), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.034 - 0.005, HY + 0.04, 0.006, 0.007), "white", role="texture", z=5.3)
        k.fr(f"chin-strap-{sfx}", "head", K(e([(s * 0.07, 0.06), (s * 0.058, 0.0), (s * 0.014, -0.05)]), 0.006, peak=0.5, head=0.004), "black", role="texture", z=5.36)
    for i, x in enumerate((-0.04, 0.0, 0.04)):
        k.fr(f"vent-{i + 1}", "head", K(e([(x * 1.2, 0.14), (x, 0.118), (x * 0.9, 0.094)]), 0.012, peak=0.4), "black", role="texture", z=5.7)
    k.pl("ponytail", "head", P([(-0.08, 0.02), (-0.11, 0.03), (-0.106, 0.012), (-0.138, 0.0), (-0.106, -0.012), (-0.11, -0.03), (-0.08, -0.02)]), "white", z=3.2, region="hair")
    for i, y in enumerate((-0.04, 0.0, 0.04)):
        k.pl(f"vent-{i + 1}", "head", K([(0.07, y * 1.3), (0.01, y), (-0.05, y * 1.2)], 0.014, peak=0.4), "black", role="texture", z=3.7)
    k.pl("nose", "head", P([(0.09, -0.012), (0.105, 0), (0.09, 0.012)]), "white", role="detail", z=2.9)

    k.mat("helmet-eps")
    helmet = [(0.002, HY + 0.024, 0, 0.116, 0.097), (0.002, HY + 0.094, 0, 0.11, 0.094), (0.0, HY + 0.134, 0, 0.076, 0.066), (0.0, HY + 0.15, 0, 0.03, 0.026)]
    k.loft("helmet", "head", "white", "y", [(0.002, HY + 0.07, 0, 0.116, 0.097)] + helmet[1:], e=2.5, z=(5.5, 5.5, 3.5))
    k.loft("helmet-shade", "head", "black", "y", [(0.07, HY + 0.07, 0.058, 0.044, 0.037), (0.066, HY + 0.094, 0.056, 0.042, 0.036), (0.044, HY + 0.134, 0.038, 0.03, 0.026)], e=8, z=(5.6, 5.6, None), role="texture")
    k.pl("helmet-shade", "head", P([(0.118, 0.0), (0.1, -0.06), (0.04, -0.094), (-0.03, -0.094), (0.02, -0.07), (0.07, -0.03)]), "black", role="texture", z=3.6)
    for i, (x, zz) in enumerate(((0.05, 0.0), (0.0, 0.04), (0.0, -0.04))):
        k.cap(f"vent-{i + 1}", "head", "black", (x + 0.03, HY + 0.139, zz), (x - 0.04, HY + 0.136, zz), 0.012, 0, role="texture")
    k.mat("skin-child")
    k.loft("face", "head", "white", "y", [(0.046, HY - 0.048, 0, 0.018, 0.014), (0.03, HY - 0.03, 0, 0.044, 0.042), (0.008, HY + 0.01, 0, 0.076, 0.066), (0.002, HY + 0.06, 0, 0.078, 0.072), (0.0, HY + 0.1, 0, 0.06, 0.058)], e=2.3, z=None)
    k.cap("nose", "head", "white", (0.08, HY + 0.026, 0), (0.105, HY + 0.024, 0), 0.01, 0, role="detail")
    k.ball("mouth", "head", "black", (0.078, HY - 0.018, 0), (0.006, 0.003, 0.016), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (-0.004, HY + 0.026, 0.072 * s), (0.012, 0.022, 0.009), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (0.074, HY + 0.031, 0.034 * s), (0.007, 0.023, 0.0145), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (0.08, HY + 0.041, 0.034 * s - 0.005), (0.004, 0.007, 0.006), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (0.074, HY + 0.056, 0.036 * s), (0.01, 0.005, 0.026), rot=[("y", -22 * s)], role="texture")
        k.cap(f"chin-strap-{sfx}", "head", "black", (0.03, HY + 0.062, 0.074 * s), (0.04, HY - 0.046, 0.016 * s), 0.004, 0.004, role="texture", material="helmet-eps")
    k.mat("hair-blond")
    for i, (zz, tip) in enumerate(((0.05, 0.036), (0.018, 0.04), (-0.016, 0.036), (-0.05, 0.04))):
        k.cap(f"fringe-{i + 1}", "head", "white", (0.07, HY + 0.08, zz), (0.086, HY + tip, zz * 1.1), 0.018, 0, role="detail")
    k.ball("hair-nape", "head", "white", (-0.044, HY + 0.04, 0), (0.036, 0.04, 0.07), role="detail")
    k.cap("ponytail", "head", "white", (-0.09, HY + 0.02, 0), (-0.118, HY - 0.06, 0), 0.026, 0.02)
    for i, tip in enumerate(((-0.124, -0.14, 0.0), (-0.104, -0.122, 0.014), (-0.108, -0.118, -0.014))):
        k.cap(f"ponytail-spike-{i + 1}", "head", "white", (-0.116, HY - 0.05, tip[2] * 0.5), (tip[0], HY + tip[1], tip[2]), 0.018, 0)


def head_small(k, scale):
    e = lambda pts: at(pts, 0, HY)
    mid = scale == "100"
    role = "body" if mid else "detail"
    if scale == "500":
        k.el("face", "head", P(e([(0.05, -0.05), (-0.03, -0.02), (-0.04, 0.08), (0.08, 0.08), (0.104, 0.024)])), "white", z=5, role="detail")
        k.fr("face", "head", P(e([(0, -0.052), (0.06, -0.01), (0.07, 0.08), (-0.07, 0.08), (-0.06, -0.01)])), "white", z=5, role="detail")
        k.mat("helmet-eps")
        k.loft("helmet", "head", "white", "y", [(0.002, HY + 0.06, 0, 0.116, 0.097), (0.002, HY + 0.1, 0, 0.11, 0.094), (0.0, HY + 0.15, 0, 0.05, 0.044)], e=2.5, z=(5.5, 5.5, 3.5))
        k.loft("helmet-shade", "head", "black", "y", [(0.07, HY + 0.06, 0.05, 0.05, 0.05), (0.066, HY + 0.1, 0.048, 0.048, 0.048), (0.03, HY + 0.15, 0.022, 0.024, 0.024)], e=8, z=(5.6, 5.6, None), role="texture")
        k.pl("helmet-shade", "head", P([(0.118, 0.0), (0.09, -0.07), (0.0, -0.096), (0.03, -0.03)]), "black", role="texture", z=3.6)
        k.mat("skin-child")
        k.loft("face", "head", "white", "y", [(0.04, HY - 0.046, 0, 0.024, 0.022), (0.008, HY + 0.02, 0, 0.08, 0.07), (0.002, HY + 0.08, 0, 0.07, 0.066)], e=2.5, z=None)
        return
    k.el("face", "head", P(e([(0.05, -0.05), (0.0, -0.034), (-0.03, -0.008), (-0.06, 0.05), (-0.05, 0.1), (0.076, 0.1), (0.09, 0.05), (0.105, 0.024), (0.09, 0.01), (0.086, -0.03)])), "white", z=5, region="face-skin", role=role)
    k.fr("face", "head", P(e([(0, -0.052), (0.042, -0.03), (0.07, 0.02), (0.07, 0.09), (-0.07, 0.09), (-0.07, 0.02), (-0.042, -0.03)])), "white", z=5, region="face-skin", role=role)
    if mid:
        k.el("eye", "head", P(e([(0.034, 0.064), (0.062, 0.07), (0.09, 0.052), (0.08, 0.012), (0.056, 0.012)])), "black", role="texture", z=5.2)
        k.el("eye-glint", "head", E(0.064, HY + 0.046, 0.006, 0.007), "white", role="texture", z=5.3)
        k.el("fringe", "head", P(e([(0.094, 0.066), (0.078, 0.04), (0.06, 0.07), (0.036, 0.036), (0.014, 0.068), (-0.014, 0.01), (-0.04, 0.03), (-0.07, 0.03), (-0.074, 0.09), (0.09, 0.09)])), "white", z=5.4, region="hair")
        k.el("ponytail", "head", P(e([(-0.066, 0.05), (-0.11, 0.03), (-0.138, -0.06), (-0.124, -0.14), (-0.112, -0.08), (-0.098, -0.11), (-0.082, -0.03), (-0.058, 0.004)])), "white", z=5.3, region="hair")
        k.el("vent", "head", K(e([(0.04, 0.136), (0.0, 0.118), (-0.05, 0.116)]), 0.02, peak=0.4), "black", role="texture", z=5.7)
        k.fr("nose", "head", P(e([(0.0, 0.01), (0.009, -0.008), (-0.002, -0.004)])), "black", role="texture", z=5.2)
        k.fr("fringe", "head", P(e([(-0.074, 0.03), (-0.056, 0.066), (-0.038, 0.03), (-0.018, 0.066), (0.0, 0.032), (0.018, 0.066), (0.038, 0.03), (0.056, 0.066), (0.074, 0.03), (0.078, 0.09), (-0.078, 0.09)])), "white", z=5.4, region="hair")
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(e([(s * 0.06, 0.052), (s * 0.034, 0.064), (s * 0.01, 0.05), (s * 0.02, 0.008), (s * 0.048, 0.008)])), "black", role="texture", z=5.2)
            k.fr(f"eye-glint-{sfx}", "head", E(s * 0.034 - 0.006, HY + 0.042, 0.007, 0.008), "white", role="texture", z=5.3)
        k.fr("vent", "head", K(e([(0.0, 0.144), (0.0, 0.118), (0.0, 0.092)]), 0.02, peak=0.4), "black", role="texture", z=5.7)
        k.pl("ponytail", "head", P([(-0.08, 0.022), (-0.112, 0.026), (-0.138, 0.0), (-0.112, -0.026), (-0.08, -0.022)]), "white", z=3.2, region="hair")
        k.pl("vent", "head", K([(0.07, 0.0), (0.01, 0.0), (-0.05, 0.0)], 0.022, peak=0.4), "black", role="texture", z=3.7)
    else:
        k.el("eye", "head", P(e([(0.03, 0.058), (0.092, 0.058), (0.094, 0.022), (0.04, 0.022)])), "black", role="texture", z=5.2)
        k.fr("eye", "head", P(e([(-0.062, 0.058), (0.062, 0.058), (0.058, 0.02), (0.016, 0.02), (0, 0.036), (-0.016, 0.02), (-0.058, 0.02)])), "black", role="texture", z=5.2)
        k.el("ponytail", "head", P(e([(-0.066, 0.05), (-0.12, 0.03), (-0.138, -0.06), (-0.12, -0.14), (-0.07, 0.0)])), "white", z=5.3, role="detail")
        k.pl("ponytail", "head", P([(-0.08, 0.026), (-0.138, 0.0), (-0.08, -0.026)]), "white", z=3.2, role="detail")
    k.mat("helmet-eps")
    k.loft("helmet", "head", "white", "y", [(0.002, HY + 0.07, 0, 0.116, 0.097), (0.002, HY + 0.094, 0, 0.11, 0.094), (0.0, HY + 0.15, 0, 0.04, 0.034)], e=2.5, z=(5.5, 5.5, 3.5), role=role)
    k.loft("helmet-shade", "head", "black", "y", [(0.07, HY + 0.07, 0.056, 0.046, 0.04), (0.066, HY + 0.094, 0.054, 0.044, 0.04), (0.024, HY + 0.15, 0.02, 0.018, 0.016)], e=8, z=(5.6, 5.6, None), role="texture")
    k.pl("helmet-shade", "head", P([(0.118, 0.0), (0.1, -0.06), (0.04, -0.094), (-0.03, -0.094), (0.02, -0.07), (0.07, -0.03)]), "black", role="texture", z=3.6)
    k.mat("skin-child")
    k.loft("face", "head", "white", "y", [(0.046, HY - 0.048, 0, 0.018, 0.014), (0.008, HY + 0.01, 0, 0.078, 0.068), (0.0, HY + 0.1, 0, 0.06, 0.058)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (0.078, HY + 0.027, 0), (0.105, HY + 0.024, 0), 0.013, 0, role="detail")
        k.cap("vent", "head", "black", (0.05, HY + 0.142, 0), (-0.05, HY + 0.138, 0), 0.016, 0, role="texture", material="helmet-eps")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (0.074, HY + 0.036, 0.035 * s), (0.008, 0.028, 0.026), rot=[("y", -22 * s)], role="detail")
            k.ball(f"eye-glint-{sfx}", "head", "white", (0.081, HY + 0.043, 0.034 * s - 0.006), (0.004, 0.008, 0.007), role="texture")
        k.mat("hair-blond")
        for i, zz in enumerate((0.04, 0.0, -0.04)):
            k.cap(f"fringe-{i + 1}", "head", "white", (0.07, HY + 0.08, zz), (0.088, HY + 0.036, zz * 1.1), 0.024, 0, role="detail")
    else:
        k.box("eye", "head", "black", (0.076, HY + 0.04, 0), (0.024, 0.036, 0.122), role="texture")
    k.mat("hair-blond")
    k.cap("ponytail", "head", "white", (-0.086, HY + 0.03, 0), (-0.12, HY - 0.05, 0), 0.028, 0.022)
    k.cap("ponytail-spike", "head", "white", (-0.118, HY - 0.04, 0), (-0.124, HY - 0.14, 0), 0.022, 0)


def figure(k, scale):
    body(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    scooter(k, scale)
    if scale == "50":
        wheels(k)
    elif scale == "100":
        wheels(k, star=False)
    elif scale == "200":
        wheels(k, rim_r=0, star=False, hub="white")
    else:
        wheels(k, rim_r=0, star=False, hub=None)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
