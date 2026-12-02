"""🐈️ Manga domestic cat at 1:100 and 1:200, drawn and modelled by hand: the white tabby keeps its spikes, pricked ears and tail tip while the far legs, then all legs and the tail turn into black pen strokes. The asset has no 1:500 drawing, so the rendition has none either."""

SCALES = ["100", "200", "500"]
VOLUME_ONLY = ["500"]
PENS = {"100": {"body": 0.09, "detail": 0.05}}
NOTES = text("Drawn by hand for the manga style on the rig of the domestic cat.", "Von Hand für den Manga-Stil auf dem Rig der Hauskatze gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga cat at 7.6 mm: a white tabby with three tapered black back stripes, a two-spike chest ruff, cheek tufts, a black almond eye, black ear inside and tail tip; the far legs and the far ear are spot black, the near legs white.",
            "Die Manga-Katze mit 7,6 mm: eine weiße Tigerkatze mit drei an- und abschwellenden schwarzen Rückenstreifen, zweizackiger Brustkrause, Wangenbüscheln, schwarzem Mandelauge, schwarzem Ohrinneren und schwarzer Schwanzspitze; die fernen Läufe und das ferne Ohr sind Flächenschwarz, die nahen Läufe weiß.",
        ),
        "proportions": text("Length 0.76 m, ear tip at 0.354 m, trunk width 0.126 m and every limb segment on its own bone as measured; the contour pen is halved because the animal is under 10 mm on paper.", "Länge 0,76 m, Ohrspitze auf 0,354 m, Rumpfbreite 0,126 m und jedes Laufsegment an seinem Knochen wie gemessen; die Konturfeder ist halbiert, weil das Tier unter 10 mm auf dem Papier misst."),
        "simplified": text("The far legs are black instead of 50 % tone (a 0.3 mm limb has no room for dots); one tail ring and one stripe per trunk mass remain; front and plan are lofts and revolved tail pieces so every pose holds.", "Die fernen Läufe sind schwarz statt 50-%-Raster (ein 0,3-mm-Lauf hat keinen Platz für Punkte); ein Schwanzring und ein Streifen je Rumpfmasse bleiben; Vorderansicht und Grundriss sind Lofts und gedrehte Schwanzstücke, damit jede Pose hält."),
        "omitted": text("Eye glint, whiskers, mouth, brow stripes, toes, thigh fold and the belly tone.", "Augenglanz, Schnurrhaare, Maul, Stirnstreifen, Zehen, Schenkelfalte und das Bauchraster."),
    },
    "200": {
        "essence": text(
            "The cat at 3.8 mm: a white trunk and head with one chest spike on black leg strokes, a black tail and two black pricked ears; the eye is a black dot.",
            "Die Katze mit 3,8 mm: weißer Rumpf und Kopf mit einem Bruststachel auf schwarzen Laufstrichen, schwarzer Schwanz und zwei schwarze Stehohren; das Auge ist ein schwarzer Punkt.",
        ),
        "proportions": text("Length, height and width as measured; legs and tail keep their true width.", "Länge, Höhe und Breite wie gemessen; Läufe und Schwanz behalten ihre wahre Breite."),
        "simplified": text("Trunk in two masses (hindquarters with loin, ribcage with chest), three strokes per leg with the paw in the last one, the near thigh stays white as part of the haunch.", "Rumpf in zwei Massen (Hinterhand mit Lende, Brustkorb mit Brust), drei Striche je Lauf mit der Pfote im letzten, der nahe Oberschenkel bleibt weiß als Teil der Keule."),
        "omitted": text("Stripes (they would fill the 0.5 mm trunk), nose, ear insides, cheek tufts, tail ring, shoulder blade and paws as shapes of their own.", "Streifen (sie würden den 0,5-mm-Rumpf füllen), Nase, Ohrinneres, Wangenbüschel, Schwanzring, Schulterblatt und Pfoten als eigene Formen."),
    },
}

VOLUME_DECISIONS = {
    "500": {
        "essence": text("White arched back, pointed black ears and an ink-dipped tail.", "Weißer Katzenbuckel, spitze schwarze Ohren und ein in Tusche getauchter Schwanz."),
        "proportions": text("The ears stand 354 mm above the floor; the white legs retain their narrow profile.", "Die Ohrspitzen liegen 354 mm über dem Boden. Die weißen Läufe behalten ihren schmalen Querschnitt."),
        "simplified": text("The paws end in rounded strokes and the five tail joints share one continuous taper.", "Die Pfoten enden als runde Striche, die fünf Schwanzglieder verjüngen sich durchgehend."),
        "omitted": text("Eyes, stripes, whiskers and cheek tufts.", "Augen, Streifen, Schnurrhaare und Wangenbüschel."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: four boxy trunk lofts, a two-spike chest ruff, cone limbs and tail with one black ring and a black tip, wedge head with one cheek tuft per side and a forehead spike, pyramid ears with black inside, black eyes and nose, three black stripe slices.", "Die Zeichnung 1:100 als Körper: vier kantige Rumpf-Lofts, zweizackige Brustkrause, Kegelläufe und Schwanz mit einem schwarzen Ring und schwarzer Spitze, Keilkopf mit je einem Wangenbüschel und einem Stirnstachel, Pyramidenohren mit schwarzem Inneren, schwarze Augen und Nase, drei schwarze Streifenscheiben."),
        "proportions": text("All measures as drawn; stripe slices stand 4 mm proud of the coat.", "Alle Maße wie gezeichnet; die Streifenscheiben stehen 4 mm über dem Fell."),
        "simplified": text("All legs are white in the round (the black far legs of the side drawing are a depth cue of that view); the head has four sections.", "Alle Läufe sind rundum weiß (die schwarzen fernen Läufe der Seitenzeichnung sind ein Tiefenhinweis dieser Ansicht); der Kopf hat vier Schnitte."),
        "omitted": text("Eye glints, whiskers, brow stripes, thigh stripes, belly tone and the second tufts.", "Augenglanz, Schnurrhaare, Stirnstreifen, Schenkelstreifen, Bauchraster und die zweiten Büschel."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: two white trunk lofts, neck, wedge head, white haunches, black cone strokes for the lower legs and the tail, black pyramid ears and black eye dots.", "Die Zeichnung 1:200 als Körper: zwei weiße Rumpf-Lofts, Hals, Keilkopf, weiße Keulen, schwarze Kegelstriche für die Unterläufe und den Schwanz, schwarze Pyramidenohren und schwarze Augenpunkte."),
        "proportions": text("All measures as drawn; legs and tail at true section.", "Alle Maße wie gezeichnet; Läufe und Schwanz in wahrem Querschnitt."),
        "simplified": text("One cone per drawn bone; the paw is the rounded end of the last leg stroke.", "Ein Kegel je gezeichnetem Knochen; die Pfote ist das runde Ende des letzten Laufstrichs."),
        "omitted": text("Stripes, jaw, nose, ruff, tufts, ear insides and the tail ring.", "Streifen, Kiefer, Nase, Krause, Büschel, Ohrinneres und der Schwanzring."),
    },
}

TAIL = [[(-0.02, 0.268), (-0.1, 0.27), (-0.1, 0.238), (-0.02, 0.232)], [(-0.092, 0.27), (-0.164, 0.285), (-0.157, 0.254), (-0.094, 0.238)], [(-0.154, 0.283), (-0.224, 0.306), (-0.215, 0.277), (-0.151, 0.255)], [(-0.213, 0.303), (-0.277, 0.329), (-0.269, 0.302), (-0.207, 0.279)]]
TIP = [(-0.266, 0.326), (-0.316, 0.338, "s"), (-0.33, 0.328, "s"), (-0.318, 0.316, "s"), (-0.262, 0.303)]
THIGH = [(-0.04, 0.2), (-0.03, 0.25, "s"), (0.02, 0.262, "s"), (0.066, 0.23, "s"), (0.084, 0.172), (0.066, 0.132), (0.02, 0.142), (-0.022, 0.166)]
SHANK = [(0.03, 0.17), (0.068, 0.136), (0.022, 0.094), (-0.02, 0.068), (-0.05, 0.098), (-0.008, 0.136)]
HUMERUS = [(0.274, 0.214), (0.302, 0.18), (0.229, 0.118), (0.199, 0.15)]
FOREARM = [(0.198, 0.148), (0.235, 0.14), (0.237, 0.048), (0.21, 0.048)]
NECK = [(0.258, 0.264), (0.33, 0.308), (0.368, 0.246), (0.318, 0.18), (0.28, 0.2)]
TAIL_RADII = [(0.017, 0.0145, 0.064), (0.0145, 0.0125, 0.064), (0.013, 0.0115, 0.063), (0.012, 0.0105, 0.059)]
SPIN = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}


def draw(a, scale):
    side = lambda points, s: points if s > 0 else mx(points)
    flank = lambda points, s: points if s > 0 else my(points)
    fine = scale == "100"
    for sfx, z, coat in (("f", 1.0, "black"), ("n", 5.0, "white")):
        limb = coat if fine else "black"
        a.el(f"thigh-h{sfx}", f"thigh-h{sfx}", G(THIGH), coat, z=z, region="coat-hindlimbs" if fine else "coat-trunk")
        a.el(f"shank-h{sfx}", f"shank-h{sfx}", P(SHANK), limb, z=z + 0.01)
        a.el(f"humerus-f{sfx}", f"humerus-f{sfx}", P(HUMERUS), limb, z=z + 0.01)
        a.el(f"forearm-f{sfx}", f"forearm-f{sfx}", P(FOREARM), limb, z=z + 0.02)
        if fine:
            a.el(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", P([(-0.053, 0.1), (-0.02, 0.092), (-0.008, 0.014), (-0.037, 0.01)]), limb, z=z + 0.02)
            a.el(f"paw-h{sfx}", f"paw-h{sfx}", P([(-0.039, 0.0), (0.012, 0.0), (0.016, 0.012), (0.002, 0.028), (-0.037, 0.03)]), limb, z=z + 0.03)
            a.el(f"scapula-f{sfx}", f"scapula-f{sfx}", P([(0.232, 0.25), (0.262, 0.261), (0.3, 0.236), (0.306, 0.19), (0.27, 0.174), (0.24, 0.2)]), limb, z=z)
            a.el(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", P([(0.209, 0.06), (0.238, 0.058), (0.244, 0.012), (0.217, 0.01)]), limb, z=z + 0.03)
            a.el(f"paw-f{sfx}", f"paw-f{sfx}", P([(0.215, 0.0), (0.262, 0.0), (0.266, 0.012), (0.252, 0.028), (0.216, 0.029)]), limb, z=z + 0.04)
        else:
            a.el(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", P([(-0.053, 0.1), (-0.02, 0.092), (-0.008, 0.03), (0.014, 0.012), (0.012, 0), (-0.039, 0)]), limb, z=z + 0.02)
            a.el(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", P([(0.209, 0.06), (0.238, 0.058), (0.244, 0.03), (0.264, 0.012), (0.262, 0), (0.215, 0)]), limb, z=z + 0.03)
    for i, quad in enumerate(TAIL):
        a.el(f"tail-{i + 1}", f"tail-{i + 1}", P(quad), "white" if fine else "black", z=2.8 + i * 0.01)
    a.el("tail-tip", "tail-5", G(TIP), "black", z=2.9)
    a.el("neck", "neck", P(NECK), "white", z=3.04, region="coat-trunk")
    a.el("ear-far", "ear-f", P([(0.35, 0.304), (0.366, 0.352), (0.386, 0.306)]), "black", z=2)
    if fine:
        a.el("tail-ring", "tail-3", K([(-0.18, 0.293), (-0.173, 0.276), (-0.175, 0.259)], 0.02, peak=0.3), "black", role="texture", z=2.95)
        a.el("rump", "pelvis", G([(-0.046, 0.2), (-0.04, 0.254, "s"), (0.0, 0.268), (0.07, 0.268), (0.07, 0.142), (0.0, 0.152, "s")]), "white", z=3.0, region="coat-trunk")
        a.el("loin", "lumbar", G([(0.03, 0.268), (0.2, 0.266), (0.214, 0.2, "s"), (0.2, 0.123), (0.03, 0.142), (0.014, 0.2, "s")]), "white", z=3.01, region="coat-trunk")
        a.el("ribs", "thorax-a", G([(0.16, 0.267), (0.27, 0.263), (0.284, 0.19, "s"), (0.27, 0.118), (0.16, 0.124), (0.146, 0.19, "s")]), "white", z=3.02, region="coat-trunk")
        a.el("chest", "thorax-b", P([(0.23, 0.264), (0.3, 0.26), (0.32, 0.226), (0.3, 0.2), (0.318, 0.18), (0.292, 0.15), (0.304, 0.134), (0.23, 0.119)]), "white", z=3.03, region="coat-trunk")
        for i, (bone, x) in enumerate((("lumbar", 0.095), ("lumbar", 0.155), ("thorax-a", 0.222))):
            a.el(f"back-stripe-{i + 1}", bone, K([(x, 0.267), (x + 0.012, 0.236), (x + 0.007, 0.2)], 0.02, peak=0.15), "black", role="texture", z=3.6)
        a.el("jaw", "jaw", P([(0.36, 0.252), (0.416, 0.253), (0.41, 0.238), (0.38, 0.231)]), "white", z=3.9, region="coat-head")
        a.el("head", "head", G([(0.325, 0.276), (0.345, 0.312, "s"), (0.385, 0.31, "s"), (0.415, 0.285), (0.429, 0.268), (0.424, 0.255), (0.4, 0.244), (0.386, 0.227), (0.371, 0.246), (0.353, 0.225), (0.345, 0.25), (0.326, 0.24)]), "white", z=4, region="coat-head")
        a.el("nose", "head", P([(0.417, 0.28), (0.429, 0.268), (0.418, 0.261)]), "black", role="texture", z=4.2)
        a.el("eye", "head", G([(0.374, 0.281), (0.391, 0.299, "s"), (0.411, 0.287), (0.394, 0.271, "s")]), "black", role="texture", z=4.2)
        a.el("ear-near", "ear-n", P([(0.335, 0.3), (0.352, 0.354), (0.373, 0.307)]), "white", z=4.5)
        a.el("ear-near-inside", "ear-n", P([(0.346, 0.307), (0.354, 0.337), (0.365, 0.31)]), "black", role="texture", z=4.6)
    else:
        a.el("hindbody", "lumbar", G([(-0.046, 0.2), (-0.04, 0.254, "s"), (0.0, 0.268), (0.2, 0.266), (0.214, 0.2, "s"), (0.2, 0.123), (0.07, 0.142), (0.0, 0.152, "s")]), "white", z=3.0, region="coat-trunk")
        a.el("chest", "thorax-b", P([(0.16, 0.267), (0.3, 0.26), (0.32, 0.226), (0.3, 0.196), (0.316, 0.172), (0.288, 0.14), (0.23, 0.119), (0.16, 0.124)]), "white", z=3.03, region="coat-trunk")
        a.el("jaw", "jaw", P([(0.36, 0.252), (0.416, 0.253), (0.41, 0.238), (0.38, 0.231)]), "white", z=3.9, region="coat-head")
        a.el("head", "head", P([(0.325, 0.276), (0.345, 0.312), (0.385, 0.31), (0.429, 0.268), (0.424, 0.255), (0.4, 0.244), (0.386, 0.227), (0.371, 0.246), (0.353, 0.225), (0.345, 0.25), (0.326, 0.24)]), "white", z=4, region="coat-head")
        a.el("eye", "head", E(0.392, 0.285, 0.011, 0.009), "black", role="texture", z=4.2)
        a.el("ear-near", "ear-n", P([(0.335, 0.3), (0.352, 0.354), (0.373, 0.307)]), "black", z=4.5)

    if fine:
        trunk = [
            ("rump", "pelvis", [(-0.05, -0.02, 0.012, 0.016), (-0.03, -0.035, 0.045, 0.04), (0.06, -0.065, 0.066, 0.05)]),
            ("loin", "lumbar", [(0, -0.052, 0.066, 0.052), (0.06, -0.055, 0.072, 0.063), (0.133, -0.058, 0.072, 0.06)]),
            ("ribs", "thorax-a", [(0, -0.055, 0.072, 0.062), (0.068, -0.052, 0.072, 0.058)]),
            ("chest", "thorax-b", [(0, -0.05, 0.072, 0.056), (0.04, -0.04, 0.066, 0.05), (0.075, -0.028, 0.02, 0.02)]),
            ("neck", "neck", [(0, 0, 0.045, 0.036), (0.072, 0, 0.036, 0.034)]),
        ]
        hind = [("thigh", [(-0.02, 0, 0.04, 0.02), (0.03, 0, 0.05, 0.024), (0.098, 0, 0.03, 0.018)]), ("shank", [(0, 0, 0.026, 0.016), (0.104, 0, 0.016, 0.012)]), ("metatarsus", [(0, 0, 0.016, 0.013), (0.07, 0, 0.014, 0.013)]), ("paw", [(-0.012, 0, 0.012, 0.016), (0.02, 0, 0.012, 0.017), (0.034, 0, 0.007, 0.012)])]
        fore = [("scapula", [(0, 0, 0.03, 0.016), (0.066, 0, 0.03, 0.018)]), ("humerus", [(0, 0, 0.026, 0.016), (0.09, 0, 0.02, 0.015)]), ("forearm", [(0, 0, 0.02, 0.015), (0.084, 0, 0.014, 0.013)]), ("metacarpus", [(0, 0, 0.014, 0.014), (0.04, 0, 0.013, 0.014)]), ("paw", [(-0.012, 0, 0.012, 0.017), (0.02, 0, 0.012, 0.018), (0.032, 0, 0.007, 0.012)])]
    else:
        trunk = [
            ("hindbody", "lumbar", [(-0.09, -0.03, 0.02, 0.02), (-0.05, -0.045, 0.055, 0.045), (0.06, -0.055, 0.072, 0.063), (0.133, -0.058, 0.072, 0.06)]),
            ("chest", "thorax-b", [(-0.05, -0.073, 0.072, 0.06), (0, -0.05, 0.072, 0.056), (0.075, -0.028, 0.02, 0.02)]),
            ("neck", "neck", [(0, 0, 0.045, 0.036), (0.072, 0, 0.036, 0.034)]),
        ]
        hind = [("thigh", [(-0.02, 0, 0.04, 0.02), (0.03, 0, 0.05, 0.024), (0.098, 0, 0.03, 0.018)]), ("shank", [(0, 0, 0.026, 0.016), (0.104, 0, 0.016, 0.012)]), ("metatarsus", [(0, 0, 0.016, 0.013), (0.086, 0, 0.016, 0.016)])]
        fore = [("humerus", [(-0.05, 0, 0.03, 0.016), (0, 0, 0.028, 0.017), (0.09, 0, 0.02, 0.015)]), ("forearm", [(0, 0, 0.02, 0.015), (0.084, 0, 0.014, 0.013)]), ("metacarpus", [(0, 0, 0.014, 0.014), (0.054, 0, 0.014, 0.016)])]
    for view, tail_z, hind_z, fore_z, trunk_z in (("front", 0.5, 1.0, 3.5, 3.0), ("plan", 2.0, 1.0, 1.0, 3.0)):
        for i, (r0, r1, length) in enumerate(TAIL_RADII):
            a.add(view, f"tail-{i + 1}", f"tail-{i + 1}", R([(-0.006, 0), (-0.006, r0), (length + 0.004, r1), (length + 0.004, 0)]), "white" if fine else "black", z=tail_z + i * 0.01, solid=SPIN(f"tail-{i + 1}"))
        a.add(view, "tail-tip", "tail-5", R([(-0.006, 0), (-0.006, 0.0105), (0.036, 0.0095), (0.046, 0.006), (0.05, 0)]), "black", z=tail_z + 0.1, solid=SPIN("tail-5"))
        for i, (name, bone, sections) in enumerate(trunk):
            a.add(view, name, bone, L(sections), "white", z=trunk_z + i * 0.01, region="coat-trunk")
        for sfx in ("f", "n"):
            for i, (name, sections) in enumerate(hind):
                coat = "white" if view == "plan" and (fine or name == "thigh") else "black"
                a.add(view, f"{name}-h{sfx}", f"{name}-h{sfx}", L(sections), coat, z=hind_z + i * 0.01)
            for i, (name, sections) in enumerate(fore):
                a.add(view, f"{name}-f{sfx}", f"{name}-f{sfx}", L(sections), "white" if fine else "black", z=fore_z + i * 0.01)
    for sfx, s in (("f", 1), ("n", -1)):
        ear = "ear-f" if s > 0 else "ear-n"
        a.fr(f"ear-{sfx}", ear, P(side([(0.008, 0.304), (0.04, 0.354), (0.046, 0.294)], s)), "white" if fine else "black", z=4.4)
        a.pl(f"ear-{sfx}", ear, P(flank([(0.337, 0.012), (0.351, 0.046), (0.367, 0.016)], s)), "white" if fine else "black", z=4.4)
        if fine:
            a.fr(f"ear-inside-{sfx}", ear, P(side([(0.019, 0.307), (0.038, 0.336), (0.041, 0.302)], s)), "black", role="texture", z=4.5)
            a.fr(f"eye-{sfx}", "head", G(side([(0.006, 0.274), (0.02, 0.291, "s"), (0.036, 0.281), (0.021, 0.263, "s")], s)), "black", role="texture", z=4.6)
            a.pl(f"ear-inside-{sfx}", ear, P(flank([(0.345, 0.019), (0.352, 0.037), (0.36, 0.021)], s)), "black", role="texture", z=4.5)
            for i, (bone, x) in enumerate((("lumbar", 0.09), ("lumbar", 0.15), ("thorax-a", 0.215))):
                a.pl(f"back-stripe-{i + 1}-{sfx}", bone, K([(x, s * 0.003), (x - 0.008, s * 0.028), (x - 0.018, s * 0.052)], 0.02, peak=0.15), "black", role="texture", z=3.6)
        else:
            a.fr(f"eye-{sfx}", "head", E(s * 0.021, 0.278, 0.01, 0.01), "black", role="texture", z=4.6)
    if fine:
        a.fr("chest-ruff", "thorax-b", P([(-0.03, 0.2), (0.03, 0.2), (0.036, 0.158), (0.018, 0.166), (0, 0.136), (-0.018, 0.166), (-0.036, 0.158)]), "white", role="detail", z=3.45)
        a.fr("jaw", "jaw", P([(-0.02, 0.242), (0.02, 0.242), (0.012, 0.23), (-0.012, 0.23)]), "white", z=3.9)
        a.fr("head", "head", G([(0, 0.316, "s"), (0.03, 0.308, "s"), (0.042, 0.285), (0.057, 0.263), (0.04, 0.259), (0.049, 0.24), (0.03, 0.239), (0.015, 0.23, "s"), (0, 0.228, "s"), (-0.015, 0.23, "s"), (-0.03, 0.239), (-0.049, 0.24), (-0.04, 0.259), (-0.057, 0.263), (-0.042, 0.285), (-0.03, 0.308, "s")]), "white", z=4)
        a.fr("forehead-tuft", "head", P([(-0.016, 0.31), (-0.008, 0.335), (0, 0.322), (0.008, 0.341), (0.017, 0.31)]), "white", z=4.45)
        a.fr("nose", "head", P([(-0.007, 0.258), (0.007, 0.258), (0, 0.249)]), "black", role="texture", z=4.6)
        a.pl("tail-ring", "tail-3", P([(-0.184, 0.0135), (-0.166, 0.0135), (-0.169, -0.0135), (-0.181, -0.0135)]), "black", role="texture", z=2.2)
        a.pl("head", "head", G([(0.326, 0.028), (0.345, 0.041, "s"), (0.36, 0.057), (0.37, 0.04), (0.386, 0.048), (0.396, 0.03), (0.42, 0.016, "s"), (0.429, 0, "s"), (0.42, -0.016, "s"), (0.396, -0.03), (0.386, -0.048), (0.37, -0.04), (0.36, -0.057), (0.345, -0.041, "s"), (0.326, -0.028)]), "white", z=4)
        a.pl("nose", "head", P([(0.418, 0.007), (0.429, 0), (0.418, -0.007)]), "black", role="texture", z=4.6)
    else:
        a.fr("head", "head", P([(-0.03, 0.31), (0.03, 0.31), (0.057, 0.263), (0.03, 0.236), (0, 0.228), (-0.03, 0.236), (-0.057, 0.263)]), "white", z=4)
        a.pl("head", "head", P([(0.326, 0.028), (0.36, 0.057), (0.396, 0.03), (0.429, 0), (0.396, -0.03), (0.36, -0.057), (0.326, -0.028)]), "white", z=4)


def model_sign(m):
    """🐾 A white walking silhouette with pointed black ears and an ink-dipped tail."""
    m.material = "short-fur"
    m.loft("arched-back", "lumbar", "white", "x", [(-.044,.227,0,.022,.021),(.049,.207,0,.064,.057),(.169,.192,0,.068,.062)], exponent=3)
    m.loft("breast", "thorax-b", "white", "x", [(.129,.197,0,.063,.056),(.249,.194,0,.071,.058),(.309,.208,0,.039,.037)], exponent=3)
    m.cap("throat", "neck", "white", (.272,.217,0),(.345,.273,0),.044,.034)
    m.loft("cheeks", "head", "white", "x", [(.321,.265,0,.028,.03),(.36,.271,0,.046,.048),(.426,.26,0,.01,.011)], exponent=3)
    for side, sign in (("f",1),("n",-1)):
        m.cap("ear-"+side, "ear-"+side, "black", (.354,.301,sign*.028),(.347,.354,sign*.043),.02,0)
        for part, bone, start, end, r0, r1 in (
            ("haunch","thigh-h",(.005,.207,.033),(.049,.147,.037),.031,.021),
            ("hock","shank-h",(.048,.15,.037),(-.035,.088,.034),.021,.014),
            ("hind-paw","metatarsus-h",(-.034,.09,.034),(-.015,.014,.034),.015,.014),
            ("shoulder","humerus-f",(.284,.203,.037),(.215,.14,.037),.023,.018),
            ("wrist","forearm-f",(.216,.141,.037),(.223,.06,.034),.018,.013),
            ("fore-paw","metacarpus-f",(.223,.062,.034),(.241,.014,.034),.014,.014),
        ):
            m.cap(part+"-"+side,bone+side,"white",(*start[:2],sign*start[2]),(*end[:2],sign*end[2]),r0,r1)
    for index,(start,end,r0,r1,ink) in enumerate((
        ((-.02,.241,0),(-.095,.252,0),.02,.016,"white"),
        ((-.095,.252,0),(-.158,.266,0),.016,.014,"white"),
        ((-.158,.266,0),(-.218,.29,0),.014,.013,"white"),
        ((-.218,.29,0),(-.27,.313,0),.013,.012,"white"),
        ((-.27,.313,0),(-.32,.328,0),.013,.01,"black"),
    ),1):
        m.cap(f"tail-{index}",f"tail-{index}",ink,start,end,r0,r1)


def model(m, scale):
    if scale == "500":
        return model_sign(m)
    fine = scale == "100"
    m.material = "short-fur"
    if fine:
        m.loft("rump", "pelvis", "white", "x", [(-0.046, 0.232, 0, 0.02, 0.016), (-0.02, 0.215, 0, 0.045, 0.04), (0.07, 0.205, 0, 0.063, 0.05)], exponent=3)
        m.loft("loin", "lumbar", "white", "x", [(0.03, 0.205, 0, 0.063, 0.05), (0.1, 0.197, 0, 0.07, 0.062), (0.2, 0.195, 0, 0.072, 0.06)], exponent=3)
        m.loft("ribs", "thorax-a", "white", "x", [(0.16, 0.195, 0, 0.072, 0.061), (0.27, 0.19, 0, 0.073, 0.058)], exponent=3)
        m.loft("chest", "thorax-b", "white", "x", [(0.23, 0.19, 0, 0.073, 0.057), (0.29, 0.195, 0, 0.066, 0.05), (0.312, 0.2, 0, 0.04, 0.034)], exponent=3)
        m.ext("chest-ruff", "thorax-b", "white", "front", [(0.2, -0.03), (0.2, 0.03), (0.158, 0.036), (0.166, 0.018), (0.136, 0), (0.166, -0.018), (0.158, -0.036)], 0.296, 0.322, role="detail")
        stripes = (("lumbar", 0.1), ("lumbar", 0.16), ("thorax-a", 0.226))
        thick = 0.01
    else:
        m.loft("hindbody", "lumbar", "white", "x", [(-0.046, 0.232, 0, 0.02, 0.016), (0.0, 0.21, 0, 0.058, 0.046), (0.1, 0.197, 0, 0.07, 0.062), (0.2, 0.195, 0, 0.072, 0.06)], exponent=3)
        m.loft("chest", "thorax-b", "white", "x", [(0.16, 0.195, 0, 0.072, 0.061), (0.27, 0.19, 0, 0.073, 0.058), (0.312, 0.2, 0, 0.04, 0.034)], exponent=3)
        stripes = ()
        thick = 0
    m.cap("neck", "neck", "white", (0.285, 0.225, 0), (0.345, 0.27, 0), 0.042, 0.034)
    for i, (bone, x) in enumerate(stripes):
        m.ball(f"back-stripe-{i + 1}", bone, "black", (x, 0.214, 0), (thick, 0.059, 0.0655), rot=[("z", -8)], role="texture", flags=["texture"])
    tail = [((-0.02, 0.25), (-0.1, 0.254), 0.018, 0.016), ((-0.096, 0.254), (-0.16, 0.269), 0.016, 0.0145), ((-0.157, 0.269), (-0.219, 0.291), 0.0145, 0.013), ((-0.213, 0.291), (-0.272, 0.315), 0.013, 0.012)]
    for i, (a, b, r0, r1) in enumerate(tail):
        m.cap(f"tail-{i + 1}", f"tail-{i + 1}", "white" if fine else "black", (a[0], a[1], 0), (b[0], b[1], 0), r0, r1)
    if fine:
        m.cap("tail-ring", "tail-3", "black", (-0.181, 0.278, 0), (-0.195, 0.283, 0), 0.0175, 0.017, role="texture", flags=["texture"])
    m.cap("tail-tip", "tail-5", "black", (-0.268, 0.315, 0), (-0.318, 0.327, 0), 0.0125, 0.009)
    for sfx, s in (("f", 1), ("n", -1)):
        z = lambda v: s * v
        limb = "white" if fine else "black"
        m.ball(f"thigh-h{sfx}", f"thigh-h{sfx}", "white", (0.022, 0.2, z(0.036)), (0.058, 0.068, 0.024), rot=[("z", -20)])
        m.cap(f"shank-h{sfx}", f"shank-h{sfx}", limb, (0.047, 0.15, z(0.04)), (-0.035, 0.085, z(0.034)), 0.022, 0.015)
        m.cap(f"humerus-f{sfx}", f"humerus-f{sfx}", limb, (0.287, 0.198, z(0.04)), (0.216, 0.137, z(0.04)), 0.022, 0.019)
        m.cap(f"forearm-f{sfx}", f"forearm-f{sfx}", limb, (0.217, 0.14, z(0.04)), (0.223, 0.055, z(0.034)), 0.019, 0.014)
        flip = (lambda ring: ring) if s > 0 else (lambda ring: [(-p[0], p[1]) for p in ring][::-1])
        m.ext(f"ear-{sfx}", f"ear-{sfx}", limb, "top", flip([(0.008, 0.362), (0.046, 0.372), (0.03, 0.335)]), 0.296, 0.354, taper=(1, 0.02))
        if fine:
            m.cap(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", "white", (-0.036, 0.09, z(0.034)), (-0.023, 0.02, z(0.034)), 0.016, 0.013)
            m.ball(f"paw-h{sfx}", f"paw-h{sfx}", "white", (-0.012, 0.014, z(0.034)), (0.027, 0.014, 0.016))
            m.ball(f"scapula-f{sfx}", f"scapula-f{sfx}", "white", (0.27, 0.215, z(0.038)), (0.034, 0.046, 0.02), rot=[("z", 35)])
            m.cap(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", "white", (0.223, 0.058, z(0.034)), (0.23, 0.02, z(0.034)), 0.014, 0.013)
            m.ball(f"paw-f{sfx}", f"paw-f{sfx}", "white", (0.24, 0.014, z(0.034)), (0.026, 0.014, 0.017))
            m.ext(f"ear-inside-{sfx}", f"ear-{sfx}", "black", "top", flip([(0.018, 0.368), (0.041, 0.377), (0.031, 0.352)]), 0.302, 0.338, taper=(1, 0.02), role="texture")
            m.cap(f"cheek-tuft-{sfx}", "head", "white", (0.368, 0.256, z(0.028)), (0.362, 0.25, z(0.057)), 0.014, 0, role="detail")
            m.ball(f"eye-{sfx}", "head", "black", (0.392, 0.283, z(0.0295)), (0.017, 0.017, 0.0075), rot=[("y", -s * 20)], role="detail", material="cornea")
        else:
            m.cap(f"metatarsus-h{sfx}", f"metatarsus-h{sfx}", "black", (-0.036, 0.09, z(0.034)), (-0.02, 0.015, z(0.034)), 0.016, 0.015)
            m.cap(f"metacarpus-f{sfx}", f"metacarpus-f{sfx}", "black", (0.223, 0.058, z(0.034)), (0.236, 0.014, z(0.034)), 0.014, 0.014)
            m.ball(f"eye-{sfx}", "head", "black", (0.392, 0.283, z(0.031)), (0.011, 0.01, 0.006), rot=[("y", -s * 20)], role="detail", material="cornea")
    if fine:
        m.loft("head", "head", "white", "x", [(0.326, 0.262, 0, 0.03, 0.03), (0.35, 0.268, 0, 0.044, 0.043), (0.385, 0.27, 0, 0.04, 0.04), (0.428, 0.262, 0, 0.008, 0.008)], exponent=2.6)
        m.cap("forehead-tuft", "head", "white", (0.352, 0.3, 0), (0.35, 0.341, 0), 0.011, 0, role="detail")
        m.ball("jaw", "jaw", "white", (0.39, 0.243, 0), (0.028, 0.011, 0.02))
        m.ball("nose", "head", "black", (0.425, 0.266, 0), (0.006, 0.006, 0.007), role="detail", material="bare-skin")
    else:
        m.loft("head", "head", "white", "x", [(0.326, 0.262, 0, 0.03, 0.03), (0.36, 0.268, 0, 0.044, 0.045), (0.429, 0.262, 0, 0.008, 0.008)], exponent=2.6)
