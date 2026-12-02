"""🧶️ Manga elderly person knitting on a bench, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: white hair in spiky tufts with a bun, round glasses over smiling closed eyes, a screentone cardigan with black shadow planes over a white collar, black trousers and shoes, black needles, a toned piece of knitting and a ball of yarn; the bench is white planks with black shadow planes."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the elderly person knitting: every section, vertex and tuft typed in rest-pose metres; nothing derived from the realistic shapes. Sitter, knitting and bench are boxy bodies bound to their bones, so knitting, reaching for the yarn, rising and standing are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der strickenden älteren Person gezeichnet und modelliert: jeder Schnitt, Punkt und jede Strähne in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet. Sitzende, Strickzeug und Bank sind kantige Körper an ihren Knochen, Stricken, Griff zum Garn, Aufstehen und Stehen sind Projektionen einer Figur.",
)

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT = (1, 1, 0), (2, 1, 2)
SEAT_AXES = ((0.996, 0.087, 0), (-0.087, 0.996, 0))
SLAT_AXES = ((-0.139, 0.99, 0), (-0.99, -0.139, 0))


def thin(sections, scale):
    """✂️ Fewer sections for the smaller drawings: all at 1:50, first, middle and last at 1:100, first and last below."""
    if scale == "50" or len(sections) <= 2:
        return sections
    return [sections[0], sections[len(sections) // 2], sections[-1]] if scale == "100" and len(sections) > 3 else [sections[0], sections[-1]]


def limbs(s):
    """🦵️ The bodies of one side in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material, scales, shadow side for elevation and front)`."""
    z, za = 0.082 * s, 0.158 * s
    return [
        ("thigh", "thigh", "black", "x", [(-0.04, 0.5, 0.09 * s, 0.085, 0.09), (0.2, 0.495, 0.088 * s, 0.075, 0.08), (0.44, 0.49, 0.083 * s, 0.062, 0.062)], 3, "wool-trousers", "50 100 200 500", None),
        ("shank", "shank", "black", "y", [(0.39, 0.54, z, 0.065, 0.058), (0.388, 0.35, z, 0.058, 0.052), (0.39, 0.07, z, 0.045, 0.044)], 3, "wool-trousers", "50 100 200 500", None),
        ("shoe", "foot", "black", "x", [(0.326, 0.04, z, 0.04, 0.045), (0.4, 0.042, z, 0.042, 0.048), (0.47, 0.034, z, 0.034, 0.048), (0.53, 0.024, z, 0.024, 0.046)], 4, "leather-shoe", "50 100 200 500", None),
        ("shoe-toe", "toe", "black", "x", [(0.512, 0.024, z, 0.024, 0.046), (0.56, 0.02, z, 0.02, 0.044), (0.59, 0.014, z, 0.014, 0.03)], 4, "leather-shoe", "50 100 200 500", None),
        ("sleeve", "arm", "tone-dark", "y", [(0.02, 1.025, 0.152 * s, 0.036, 0.04), (0.02, 0.985, za, 0.052, 0.05), (0.02, 0.83, 0.16 * s, 0.05, 0.048), (0.02, 0.65, 0.16 * s, 0.042, 0.042)], 3, "wool-cardigan", "50 100 200 500", (AHEAD, LEFT)),
        ("sleeve-fore", "forearm", "tone-dark", "y", [(0.02, 0.7, 0.159 * s, 0.042, 0.041), (0.021, 0.58, za, 0.04, 0.04), (0.02, 0.455, za, 0.033, 0.033)], 3, "wool-cardigan", "50 100 200 500", (AHEAD, LEFT)),
        ("hand", "hand", "white", "y", [(0.02, 0.46, za, 0.02, 0.03), (0.02, 0.4, za, 0.02, 0.04), (0.02, 0.33, za, 0.018, 0.038), (0.02, 0.278, za, 0.012, 0.026)], 4, "skin", "50 100 200", None),
        ("thumb", "hand", "white", "y", [(0.01, 0.435, 0.13 * s, 0.014, 0.012), (0.005, 0.36, 0.118 * s, 0.01, 0.01)], 3, "skin", "50", None),
    ]


def trunk():
    """🧥️ The bodies of the trunk; same columns."""
    return [
        ("trousers", "pelvis", "black", "y", [(-0.008, 0.42, 0, 0.115, 0.19), (-0.008, 0.6, 0, 0.11, 0.185)], 4, "wool-trousers", "50 100 200 500", None),
        ("cardigan-waist", "lumbar", "tone-dark", "y", [(-0.005, 0.53, 0, 0.128, 0.188), (-0.005, 0.66, 0, 0.126, 0.185), (0.0, 0.785, 0, 0.125, 0.18)], 4, "wool-cardigan", "50 100 200 500", (AHEAD, LEFT)),
        ("cardigan", "torso", "tone-dark", "y", [(0.005, 0.74, 0, 0.125, 0.18), (0.015, 0.9, 0, 0.127, 0.178), (0.01, 1.0, 0, 0.11, 0.17), (0.0, 1.05, 0, 0.07, 0.1)], 4, "wool-cardigan", "50 100 200 500", (AHEAD, LEFT)),
        ("neck", "neck", "white", "y", [(0.0, 1.03, 0, 0.05, 0.05), (0.012, 1.16, 0, 0.046, 0.045)], 2.5, "skin", "50 100 200", None),
        ("collar", "neck", "white", "y", [(-0.01, 1.0, 0, 0.085, 0.094), (-0.005, 1.09, 0, 0.06, 0.066)], 3, "wool-cardigan", "50 100", None),
    ]


def things():
    """🪑️ Bench, knitting and yarn; same columns."""
    out = [
        ("bench-seat", "seat", "white", SEAT_AXES, [(0.061, 0.4015, -0.76, 0.216, 0.038), (0.061, 0.4015, 0.44, 0.216, 0.038)], 8, "wood-bench", "50 100 200 500", ((2, -1, 1), (2, -1, 1))),
        ("bench-tie", "frame-l", "black", "z", [(-0.012, 0.17, -0.613, 0.017, 0.03), (-0.012, 0.17, 0.292, 0.017, 0.03)], 6, "wood-bench", "50 100", None),
        ("work", "work", "tone-light", "z", [(0.08, 0.32, 0.159, 0.08, 0.057), (0.08, 0.32, 0.196, 0.08, 0.057)], 8, "wool-yarn", "50 100 200", None),
        ("yarn-ball", "yarn-ball", "tone-light", "y", [(0.0, 0.416, -0.3, 0.02, 0.02), (0.0, 0.435, -0.3, 0.042, 0.042), (0.0, 0.463, -0.3, 0.05, 0.05), (0.0, 0.49, -0.3, 0.042, 0.042), (0.0, 0.51, -0.3, 0.02, 0.02)], 2, "wool-yarn", "50 100 200", None),
    ]
    for i, (x, y) in enumerate(((-0.178, 0.6015), (-0.192, 0.7055), (-0.207, 0.8095))):
        out.append((f"bench-slat-{i + 1}", "backrest", "white", SLAT_AXES, [(x, y, -0.76, 0.041, 0.02), (x, y, 0.44, 0.041, 0.02)], 8, "wood-bench", "50 100 200 500" if i != 1 else "50 100 200", ((1, -1, 1), (1, -1, 1))))
    for sfx, z in (("l", 0.31), ("r", -0.63)):
        bone = "frame-" + sfx
        out.append((f"bench-post-{sfx}", bone, "white", "y", [(-0.19, 0.0, z, 0.025, 0.022), (-0.262, 0.85, z, 0.026, 0.022)], 8, "wood-bench", "50 100 200 500", (AHEAD, LEFT)))
        out.append((f"bench-leg-{sfx}", bone, "white", "y", [(0.215, 0.0, z, 0.035, 0.022), (0.215, 0.398, z, 0.035, 0.022)], 8, "wood-bench", "50 100 200 500", (AHEAD, LEFT)))
        out.append((f"bench-rail-{sfx}", bone, "white", "x", [(-0.2, 0.338, z, 0.06, 0.02), (0.25, 0.338, z, 0.06, 0.02)], 8, "wood-bench", "50 100 200", None))
        out.append((f"bench-stretcher-{sfx}", bone, "black", "x", [(-0.2, 0.17, z, 0.03, 0.018), (0.2, 0.17, z, 0.03, 0.018)], 8, "wood-bench", "50 100", None))
    for sfx, p0, p1 in (("l", (0.008, 0.531, 0.118), (0.008, 0.238, 0.19)), ("r", (0.007, 0.529, -0.12), (0.007, 0.236, -0.19))):
        along, sections = tube(p0, p1, 0.0035)
        out.append((f"needle-{sfx}", f"needle-{sfx}", "black", along, sections, 2, "aluminium-needle", "50 100", None))
    return out


TUFTS = {"50": [((0.1, 1.232, 0.0), 0.02), ((0.09, 1.262, 0.03), 0.026), ((0.05, 1.278, -0.02), 0.03), ((-0.005, 1.28, 0.03), 0.03), ((-0.079, 1.235, 0.04), 0.03), ((-0.079, 1.235, -0.04), 0.03), ((-0.082, 1.17, 0.0), 0.03), ((-0.066, 1.115, 0.03), 0.024), ((-0.066, 1.115, -0.03), 0.024), ((0.0, 1.24, 0.082), 0.026), ((0.0, 1.24, -0.082), 0.026),
               ((-0.05, 1.296, 0.0), 0.022), ((-0.096, 1.25, 0.0), 0.022), ((-0.05, 1.284, 0.046), 0.02), ((-0.05, 1.284, -0.046), 0.02)],
         "100": [((0.1, 1.236, 0.0), 0.028), ((0.05, 1.28, 0.0), 0.036), ((-0.08, 1.235, 0.0), 0.036), ((-0.07, 1.115, 0.0), 0.03), ((0.0, 1.24, 0.082), 0.03), ((0.0, 1.24, -0.082), 0.03), ((-0.05, 1.296, 0.0), 0.026), ((-0.096, 1.25, 0.0), 0.026)],
         "200": [((0.09, 1.25, 0.0), 0.04), ((-0.08, 1.2, 0.0), 0.04), ((-0.06, 1.296, 0.0), 0.034)], "500": [((0.07, 1.27, 0.0), 0.05), ((-0.07, 1.292, 0.0), 0.05)]}
CROWN = (0.004, 1.2, 0)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga grandmother knitting on a park bench: white hair in spiky tufts with a bun, round glasses over smiling closed eyes, a wrinkle and a nose that is a point, a cardigan in 50 % screentone with black shadow planes over a white collar, spot-black trousers and shoes, two black needles, a piece of knitting and a ball of yarn in 20 % tone; the bench is white planks, posts and rails with a black shadow plane under every plank and black stretchers.",
            "Eine Manga-Großmutter strickt auf einer Parkbank: weißes Haar in stacheligen Strähnen mit Dutt, runde Brille über lächelnd geschlossenen Augen, eine Falte und eine Nase als Punkt, Strickjacke in 50-%-Rasterfolie mit schwarzen Schattenflächen über weißem Kragen, schwarze Hose und Schuhe, zwei schwarze Nadeln, Strickstück und Garnknäuel in 20-%-Ton; die Bank besteht aus weißen Bohlen, Pfosten und Zargen mit schwarzer Schattenfläche unter jeder Bohle und schwarzen Streben.",
        ),
        "proportions": text(
            "Sitter and bench keep their measured joints, lengths, seat height and the 1.2 m bench width; the hair mass is about 12 % larger than the skull and the eye band sits at 45 % of the face height.",
            "Sitzende und Bank behalten ihre gemessenen Gelenke, Längen, Sitzhöhe und die Bankbreite von 1,2 m; die Haarmasse ist etwa 12 % größer als der Schädel, das Augenband sitzt auf 45 % der Gesichtshöhe.",
        ),
        "simplified": text(
            "Trunk, limbs, shoes and hands are boxy tapered bodies, the same in all three views; the hand is one flat wedge with a thumb; the knitting is one slab, the yarn one ball with two strokes; each bench member is one prism.",
            "Rumpf, Gliedmaßen, Schuhe und Hände sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die Hand ist ein flacher Keil mit Daumen; das Strickstück ist eine Platte, das Garn ein Knäuel mit zwei Strichen; jedes Bankteil ist ein Prisma.",
        ),
        "omitted": text("Fingers, cardigan buttons and ribbing, stitches, the yarn strand, shoe soles, screws and wood grain.", "Finger, Knöpfe und Bündchen der Strickjacke, Maschen, der Garnfaden, Schuhsohlen, Schrauben und Holzmaserung."),
    },
    "100": {
        "essence": text(
            "The knitter in fewer, bolder shapes: white hair with eight tufts and bun, the glasses one black bar, 50 % cardigan with one black shadow plane, white collar, black legs and shoes, white hands with black needles, toned knitting and yarn, white bench with black shadow planes.",
            "Die Strickende in weniger, kräftigeren Formen: weißes Haar mit acht Strähnen und Dutt, die Brille ein schwarzer Balken, Strickjacke in 50 % mit einer schwarzen Schattenfläche, weißer Kragen, schwarze Beine und Schuhe, weiße Hände mit schwarzen Nadeln, getöntes Strickstück und Garn, weiße Bank mit schwarzen Schattenflächen.",
        ),
        "proportions": text("Measured joints, lengths, seat height and bench width.", "Gemessene Gelenke, Längen, Sitzhöhe und Bankbreite."),
        "simplified": text("Two or three sections per body.", "Zwei oder drei Schnitte je Körper."),
        "omitted": text("Thumbs, mouth, wrinkle, brows and ears.", "Daumen, Mund, Falte, Brauen und Ohren."),
    },
    "200": {
        "essence": text(
            "A small bold figure on a bench: white hair with three tufts, one black dash for glasses and eyes, 50 % cardigan with a black shadow plane, black legs, white hands with a toned piece of knitting, a yarn ball, a white bench of seat, two slats, posts, legs and rails.",
            "Eine kleine, kräftige Figur auf einer Bank: weißes Haar mit drei Strähnen, ein schwarzer Strich für Brille und Augen, Strickjacke in 50 % mit schwarzer Schattenfläche, schwarze Beine, weiße Hände mit getöntem Strickstück, ein Garnknäuel, weiße Bank aus Sitz, zwei Latten, Pfosten, Beinen und Zargen.",
        ),
        "proportions": text("Measured joints, lengths, seat height and bench width.", "Gemessene Gelenke, Längen, Sitzhöhe und Bankbreite."),
        "simplified": text("One body per part with two sections.", "Ein Körper je Teil mit zwei Schnitten."),
        "omitted": text("Needles, collar, stretchers, the middle slat, nose and mouth.", "Nadeln, Kragen, Streben, die mittlere Latte, Nase und Mund."),
    },
    "500": {
        "essence": text(
            "The sign: a white head with two hair tufts on a black seated body with black legs, on a white bench of seat, two slats, posts and legs.",
            "Das Zeichen: weißer Kopf mit zwei Haarsträhnen auf schwarzem sitzendem Körper mit schwarzen Beinen, auf weißer Bank aus Sitz, zwei Latten, Pfosten und Beinen.",
        ),
        "proportions": text("Measured sitting height and bench width.", "Gemessene Sitzhöhe und Bankbreite."),
        "simplified": text("Head, trunk in three bodies and per side two arm and two leg bodies and a shoe; seven bench prisms.", "Kopf, Rumpf in drei Körpern und je Seite zwei Arm- und zwei Beinkörper und ein Schuh; sieben Bankprismen."),
        "omitted": text("Face, neck, hands, knitting, yarn and every screentone.", "Gesicht, Hals, Hände, Strickzeug, Garn und jede Rasterfolie."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: boxy lofts for trunk and limbs with black shadow planes proud on the cardigan's faces turned ahead and left, a pointed face under a white hair mass of fifteen cones and a bun, a black glasses rim over closed eye slits, a white collar, flat hands with thumbs, needles as thin tubes, a knitting slab and a yarn ball; the bench of white prisms with a black shadow plane under seat and slats and black stretchers.",
            "Die Zeichnung als Körper: kantige Lofts für Rumpf und Gliedmaßen mit schwarzen Schattenflächen auf den nach vorn und links gewandten Seiten der Strickjacke, spitzes Gesicht unter weißer Haarmasse aus fünfzehn Kegeln und Dutt, schwarzer Brillenrand über geschlossenen Augenschlitzen, weißer Kragen, flache Hände mit Daumen, Nadeln als dünne Rohre, Strickplatte und Garnknäuel; die Bank aus weißen Prismen mit schwarzer Schattenfläche unter Sitz und Latten und schwarzen Streben.",
        ),
        "proportions": text("The measured joints, lengths and bench dimensions.", "Die gemessenen Gelenke, Längen und Bankmaße."),
        "simplified": text("One loft per segment and per bench member.", "Ein Loft je Abschnitt und je Bankteil."),
        "omitted": text("Fingers, buttons, stitches, the yarn strand and soles.", "Finger, Knöpfe, Maschen, der Garnfaden und Sohlen."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy lofts with one black shadow plane on the cardigan, white hair of eight cones and bun, one glasses bar, needles, knitting slab, yarn ball, bench prisms with black shadow planes.", "Die 1:100-Zeichnung als Körper: kantige Lofts mit einer schwarzen Schattenfläche an der Strickjacke, weißes Haar aus acht Kegeln und Dutt, ein Brillenbalken, Nadeln, Strickplatte, Garnknäuel, Bankprismen mit schwarzen Schattenflächen."),
        "proportions": text("The measured joints, lengths and bench dimensions.", "Die gemessenen Gelenke, Längen und Bankmaße."),
        "simplified": text("Two or three sections per loft; needles at their true section.", "Zwei oder drei Schnitte je Loft; Nadeln im wahren Querschnitt."),
        "omitted": text("Thumbs, mouth and brows.", "Daumen, Mund und Brauen."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one loft per part, white hair with three cones, one black eye band, one black shadow plane on the cardigan, knitting slab, yarn ball, bench prisms.", "Die 1:200-Figur als Körper: ein Loft je Teil, weißes Haar mit drei Kegeln, ein schwarzes Augenband, eine schwarze Schattenfläche an der Strickjacke, Strickplatte, Garnknäuel, Bankprismen."),
        "proportions": text("The measured joints, lengths and bench dimensions.", "Die gemessenen Gelenke, Längen und Bankmaße."),
        "simplified": text("Two sections per loft.", "Zwei Schnitte je Loft."),
        "omitted": text("Needles, collar, stretchers and the middle slat.", "Nadeln, Kragen, Streben und die mittlere Latte."),
    },
    "500": {
        "essence": text("The sign as a body: white head with two cones, black trunk and limbs, white bench prisms.", "Das Zeichen als Körper: weißer Kopf mit zwei Kegeln, schwarzer Rumpf und Gliedmaßen, weiße Bankprismen."),
        "proportions": text("The measured sitting height and bench width.", "Die gemessene Sitzhöhe und Bankbreite."),
        "simplified": text("Bodies of two sections.", "Körper aus zwei Schnitten."),
        "omitted": text("Face, hands, knitting, yarn and every shadow plane.", "Gesicht, Hände, Strickzeug, Garn und jede Schattenfläche."),
    },
}

SHADED = {"50": ("cardigan-waist", "cardigan", "sleeve", "sleeve-fore", "bench-seat", "bench-slat", "bench-post", "bench-leg"), "100": ("cardigan-waist", "cardigan", "sleeve", "bench-seat", "bench-slat"), "200": ("cardigan-waist", "cardigan", "bench-seat"), "500": ()}


def base_of(id):
    for name in ("bench-slat", "bench-post", "bench-leg", "bench-rail", "bench-stretcher", "needle"):
        if id.startswith(name):
            return name
    return id[:-2] if id[-2:] in ("-l", "-r") else id


def parts(scale):
    """📋️ Every body of the scale: `(id, bone, swatch, along, sections, exponent, material, shadow sides)`."""
    out = []
    for id, bone, swatch, along, sections, e, material, scales, sides in trunk() + things():
        if scale in scales.split():
            out.append((id, bone, "black" if scale == "500" and swatch == "tone-dark" else swatch, along, thin(sections, scale), e, material, sides))
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, material, scales, sides in limbs(s):
            if scale in scales.split():
                out.append((f"{id}-{sfx}", f"{bone}-{sfx}", "black" if scale == "500" and swatch == "tone-dark" else swatch, along, thin(sections, scale), e, material, sides))
    return out


def draw(a, scale):
    k = Kit(a.slug)
    for id, bone, swatch, along, sections, e, _, sides in parts(scale):
        base = base_of(id)
        far = "black" if base in ("sleeve", "sleeve-fore") and id.endswith("-l") and scale in ("50", "100") else swatch
        k.flat(a, ("elevation",), id, bone, far, along, sections, e, region=id, dz=0.002 if base == "collar" else 0)
        k.flat(a, ("front", "plan"), id, bone, swatch, along, sections, e, region=id, dz=0.002 if base == "collar" else 0)
        if base in SHADED[scale] and sides:
            part = 0.3 if base.startswith("bench") else 0.26
            if not (base.startswith("sleeve") and id.endswith("-l")):
                k.flat(a, ("elevation",), id + "-shade", bone, "black", along, strip(sections, sides[0], part), e, region=id, dz=0.001)
            k.flat(a, ("front",), id + "-shade", bone, "black", along, strip(sections, sides[1], part), e, region=id, dz=0.001)
    {"50": head50, "100": head100, "200": head200, "500": head500}[scale](a)
    if scale == "50":
        k.flat(a, ALL, "yarn-stroke-a", "yarn-ball", "black", "x", ribbon([(-0.03, 0.492, -0.3), (0.0, 0.516, -0.3), (0.035, 0.49, -0.3)], 0.004, 0.012), 2, role="texture", dz=0.001)
        k.flat(a, ("front",), "yarn-stroke-b", "yarn-ball", "black", "y", ribbon([(0.047, 0.49, -0.32), (0.053, 0.463, -0.3), (0.047, 0.44, -0.285)], 0.004, 0.006), 2, role="texture", dz=0.001)
        k.flat(a, ("elevation",), "yarn-stroke-c", "yarn-ball", "black", "y", ribbon([(-0.02, 0.49, -0.347), (0.0, 0.463, -0.353), (0.015, 0.44, -0.347)], 0.006, 0.004), 2, role="texture", dz=0.001)
        k.flat(a, ("front",), "knit-stripe", "work", "black", "z", ribbon([(0.163, 0.33, 0.159), (0.164, 0.33, 0.178), (0.163, 0.33, 0.196)], 0.004, 0.008), 2, role="texture", dz=0.001)
        for sfx, s in SIDES:
            k.flat(a, ("elevation",), f"shoe-glint-{sfx}", f"foot-{sfx}", "white", "x", ribbon([(0.36, 0.064, 0.082 * s - 0.049), (0.43, 0.052, 0.082 * s - 0.05), (0.5, 0.036, 0.082 * s - 0.049)], 0.005, 0.003), 2, role="texture", dz=0.001)
            k.flat(a, ("elevation", "plan"), f"knee-glint-{sfx}", f"thigh-{sfx}", "white", "x", ribbon([(0.2, 0.572, 0.088 * s), (0.3, 0.566, 0.086 * s), (0.4, 0.552, 0.084 * s)], 0.004, 0.006), 2, role="texture", dz=0.001)


def head50(a):
    ze, zf, zp = 3.07, 3.3, 4.3
    a.el("bun", "head", P([(-0.012, 1.25), (-0.02, 1.278), (-0.04, 1.283), (-0.05, 1.296), (-0.066, 1.286), (-0.086, 1.284), (-0.084, 1.264), (-0.096, 1.25), (-0.084, 1.236), (-0.074, 1.222), (-0.05, 1.224), (-0.03, 1.228)]), "white", z=ze - 0.002)
    a.el("face", "head", G([(0.085, 1.062), (0.02, 1.085), (-0.03, 1.115, "s"), (-0.07, 1.17, "s"), (-0.04, 1.25, "s"), (0.02, 1.262, "s"), (0.08, 1.228, "s"), (0.1, 1.195), (0.104, 1.178), (0.104, 1.165), (0.128, 1.128), (0.108, 1.12), (0.11, 1.104), (0.103, 1.098), (0.106, 1.088), (0.1, 1.07, "s")]), "white", z=ze)
    a.el("eye", "head", K([(0.07, 1.158), (0.084, 1.151), (0.098, 1.158)], 0.007, peak=0.5), "black", role="texture", z=ze + 0.001)
    a.el("brow", "head", K([(0.068, 1.186), (0.085, 1.19), (0.1, 1.184)], 0.004, peak=0.4), "black", role="texture", z=ze + 0.001)
    a.el("wrinkle", "head", K([(0.072, 1.128), (0.08, 1.112), (0.075, 1.098)], 0.004, peak=0.4), "black", role="texture", z=ze + 0.001)
    a.el("mouth", "head", K([(0.08, 1.097), (0.092, 1.094), (0.103, 1.098)], 0.005, peak=0.7), "black", role="texture", z=ze + 0.001)
    a.el("glasses", "head", E(0.086, 1.157, 0.017, 0.017), "white", role="detail", z=ze + 0.003, filled=False)
    a.el("glasses-arm", "head", P([(0.069, 1.16), (-0.012, 1.156)], closed=False), "black", role="detail", z=ze + 0.003)
    a.el("hair", "head", P([(0.09, 1.215), (0.1, 1.232), (0.082, 1.24), (0.09, 1.262), (0.06, 1.258), (0.05, 1.278), (0.02, 1.268), (-0.005, 1.28), (-0.02, 1.262), (-0.05, 1.262), (-0.079, 1.235), (-0.07, 1.2), (-0.082, 1.17), (-0.06, 1.15), (-0.066, 1.115), (-0.04, 1.13), (-0.02, 1.165), (-0.005, 1.19), (0.02, 1.175), (0.03, 1.21), (0.05, 1.2), (0.065, 1.222)]), "white", z=ze + 0.004)
    a.el("hair-stroke-a", "head", K([(0.06, 1.25), (0.02, 1.25), (-0.02, 1.235)], 0.006, peak=0.3), "black", role="texture", z=ze + 0.005)
    a.el("hair-stroke-b", "head", K([(-0.03, 1.22), (-0.052, 1.19), (-0.056, 1.155)], 0.006, peak=0.3), "black", role="texture", z=ze + 0.005)
    a.el("ear", "head", G([(-0.012, 1.168), (0.002, 1.176, "s"), (0.01, 1.158, "s"), (0.002, 1.13), (-0.01, 1.14)]), "white", role="detail", z=ze + 0.006)

    a.fr("bun", "head", P([(-0.04, 1.262), (-0.046, 1.284), (-0.02, 1.296), (0, 1.286), (0.02, 1.296), (0.046, 1.284), (0.04, 1.262)]), "white", z=zf - 0.002)
    for sfx, s in SIDES:
        a.fr(f"ear-{sfx}", "head", G([(s * 0.062, 1.172), (s * 0.078, 1.178, "s"), (s * 0.08, 1.154, "s"), (s * 0.064, 1.13)]), "white", role="detail", z=zf - 0.001)
    a.fr("face", "head", G([(0, 1.062), (0.04, 1.086), (0.064, 1.135, "s"), (0.068, 1.19, "s"), (0.052, 1.25, "s"), (0, 1.266, "s"), (-0.052, 1.25, "s"), (-0.068, 1.19, "s"), (-0.064, 1.135, "s"), (-0.04, 1.086)]), "white", z=zf)
    for sfx, s in SIDES:
        a.fr(f"eye-{sfx}", "head", K([(s * 0.05, 1.158), (s * 0.034, 1.15), (s * 0.018, 1.158)], 0.007, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr(f"brow-{sfx}", "head", K([(s * 0.054, 1.186), (s * 0.036, 1.191), (s * 0.016, 1.186)], 0.004, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr(f"glasses-{sfx}", "head", E(s * 0.034, 1.157, 0.022, 0.02), "white", role="detail", z=zf + 0.003, filled=False)
        a.fr(f"wrinkle-{sfx}", "head", K([(s * 0.03, 1.118), (s * 0.04, 1.104), (s * 0.036, 1.09)], 0.004, peak=0.4), "black", role="texture", z=zf + 0.001)
    a.fr("glasses-bridge", "head", P([(-0.012, 1.16), (0.012, 1.16)], closed=False), "black", role="detail", z=zf + 0.003)
    a.fr("nose", "head", P([(0.0, 1.134), (0.008, 1.12), (-0.001, 1.122)]), "black", role="texture", z=zf + 0.001)
    a.fr("mouth", "head", K([(-0.018, 1.096), (0, 1.09), (0.018, 1.096)], 0.005, peak=0.5), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.072, 1.15), (-0.068, 1.21), (-0.082, 1.24), (-0.058, 1.262), (-0.03, 1.276), (0.0, 1.268), (0.03, 1.276), (0.058, 1.262), (0.082, 1.24), (0.068, 1.21), (0.072, 1.15), (0.058, 1.2), (0.04, 1.228), (0.01, 1.236), (-0.01, 1.218), (-0.03, 1.232), (-0.05, 1.214)]), "white", z=zf + 0.004)
    a.fr("hair-stroke", "head", K([(0.01, 1.262), (0.012, 1.25), (0.01, 1.236)], 0.005, peak=0.3), "black", role="texture", z=zf + 0.005)

    a.pl("face", "head", G([(0.06, -0.062), (0.092, -0.04, "s"), (0.106, -0.012), (0.128, 0), (0.106, 0.012), (0.092, 0.04, "s"), (0.06, 0.062)]), "white", z=zp)
    a.pl("hair", "head", P([(0.07, 0.0), (0.09, -0.02), (0.064, -0.034), (0.074, -0.058), (0.04, -0.056), (0.03, -0.08), (0.0, -0.07), (-0.03, -0.082), (-0.05, -0.06), (-0.079, -0.04), (-0.066, 0.0), (-0.079, 0.04), (-0.05, 0.06), (-0.03, 0.082), (0.0, 0.07), (0.03, 0.08), (0.04, 0.056), (0.074, 0.058), (0.064, 0.034), (0.09, 0.02)]), "white", z=zp + 0.004)
    a.pl("bun", "head", P([(-0.01, 0.0), (-0.02, -0.03), (-0.05, -0.046), (-0.08, -0.03), (-0.096, 0.0), (-0.08, 0.03), (-0.05, 0.046), (-0.02, 0.03)]), "white", z=zp + 0.006)
    a.pl("hair-stroke", "head", K([(0.06, 0.0), (0.03, 0.006), (0.0, 0.0)], 0.006, peak=0.3), "black", role="texture", z=zp + 0.005)


def head100(a):
    ze, zf, zp = 3.07, 3.3, 4.3
    a.el("bun", "head", P([(-0.012, 1.25), (-0.03, 1.284), (-0.05, 1.296), (-0.086, 1.282), (-0.096, 1.25), (-0.074, 1.222), (-0.03, 1.228)]), "white", z=ze - 0.002)
    a.el("face", "head", G([(0.085, 1.062), (0.02, 1.085), (-0.03, 1.115, "s"), (-0.07, 1.17, "s"), (-0.04, 1.25, "s"), (0.02, 1.262, "s"), (0.08, 1.228, "s"), (0.104, 1.17), (0.128, 1.128), (0.108, 1.116), (0.1, 1.07, "s")]), "white", z=ze)
    a.el("glasses", "head", P([(-0.012, 1.164), (0.106, 1.17), (0.106, 1.148), (-0.012, 1.152)]), "black", role="texture", z=ze + 0.003)
    a.el("hair", "head", P([(0.09, 1.215), (0.1, 1.236), (0.08, 1.244), (0.05, 1.28), (0.0, 1.266), (-0.05, 1.262), (-0.08, 1.235), (-0.066, 1.18), (-0.07, 1.115), (-0.03, 1.15), (-0.005, 1.19), (0.03, 1.2), (0.06, 1.2)]), "white", z=ze + 0.004)
    a.fr("bun", "head", P([(-0.04, 1.262), (-0.046, 1.284), (0, 1.296), (0.046, 1.284), (0.04, 1.262)]), "white", z=zf - 0.002)
    a.fr("face", "head", G([(0, 1.062), (0.04, 1.086), (0.064, 1.135, "s"), (0.068, 1.19, "s"), (0.052, 1.25, "s"), (0, 1.266, "s"), (-0.052, 1.25, "s"), (-0.068, 1.19, "s"), (-0.064, 1.135, "s"), (-0.04, 1.086)]), "white", z=zf)
    a.fr("glasses", "head", P([(-0.066, 1.17), (0.066, 1.17), (0.066, 1.148), (-0.066, 1.148)]), "black", role="texture", z=zf + 0.003)
    a.fr("nose", "head", P([(0.0, 1.134), (0.01, 1.116), (-0.002, 1.119)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.072, 1.15), (-0.068, 1.21), (-0.082, 1.24), (-0.05, 1.268), (0.0, 1.268), (0.05, 1.268), (0.082, 1.24), (0.068, 1.21), (0.072, 1.15), (0.05, 1.214), (0.01, 1.236), (-0.02, 1.22), (-0.05, 1.214)]), "white", z=zf + 0.004)
    a.pl("face", "head", G([(0.06, -0.062), (0.092, -0.04, "s"), (0.106, -0.012), (0.128, 0), (0.106, 0.012), (0.092, 0.04, "s"), (0.06, 0.062)]), "white", z=zp)
    a.pl("hair", "head", P([(0.07, 0.0), (0.09, -0.03), (0.05, -0.06), (0.0, -0.082), (-0.05, -0.06), (-0.079, -0.04), (-0.066, 0.0), (-0.079, 0.04), (-0.05, 0.06), (0.0, 0.082), (0.05, 0.06), (0.09, 0.03)]), "white", z=zp + 0.004)
    a.pl("bun", "head", P([(-0.01, 0.0), (-0.03, -0.04), (-0.07, -0.04), (-0.096, 0.0), (-0.07, 0.04), (-0.03, 0.04)]), "white", z=zp + 0.006)


def head200(a):
    ze, zf, zp = 3.07, 3.3, 4.3
    a.el("face", "head", P([(0.085, 1.062), (0.0, 1.09), (-0.06, 1.15), (-0.04, 1.24), (0.06, 1.24), (0.104, 1.17), (0.126, 1.128), (0.1, 1.07)]), "white", z=ze)
    a.el("eye", "head", P([(0.04, 1.17), (0.11, 1.172), (0.114, 1.146), (0.04, 1.144)]), "black", role="texture", z=ze + 0.001)
    a.el("hair", "head", P([(0.09, 1.215), (0.09, 1.25), (0.05, 1.274), (-0.02, 1.264), (-0.06, 1.296), (-0.096, 1.25), (-0.07, 1.22), (-0.08, 1.2), (-0.06, 1.13), (-0.02, 1.18), (0.03, 1.2)]), "white", z=ze + 0.004)
    a.fr("face", "head", P([(0, 1.062), (0.046, 1.092), (0.068, 1.17), (0.06, 1.24), (-0.06, 1.24), (-0.068, 1.17), (-0.046, 1.092)]), "white", z=zf)
    a.fr("eye", "head", P([(-0.066, 1.172), (0.066, 1.172), (0.062, 1.144), (-0.062, 1.144)]), "black", role="texture", z=zf + 0.001)
    a.fr("hair", "head", P([(-0.072, 1.16), (-0.08, 1.24), (-0.04, 1.27), (0.0, 1.296), (0.04, 1.27), (0.08, 1.24), (0.072, 1.16), (0.05, 1.214), (0.0, 1.23), (-0.05, 1.214)]), "white", z=zf + 0.004)
    a.pl("face", "head", P([(0.06, -0.062), (0.104, -0.03), (0.126, 0), (0.104, 0.03), (0.06, 0.062)]), "white", z=zp)
    a.pl("hair", "head", P([(0.08, 0.0), (0.05, -0.07), (-0.04, -0.074), (-0.096, 0.0), (-0.04, 0.074), (0.05, 0.07)]), "white", z=zp + 0.004)


def head500(a):
    ze, zf, zp = 3.07, 3.3, 4.3
    a.el("head", "head", P([(0.085, 1.066), (-0.03, 1.1), (-0.07, 1.2), (-0.07, 1.292), (-0.01, 1.25), (0.07, 1.27), (0.1, 1.2), (0.124, 1.13)]), "white", z=ze)
    a.fr("head", "head", P([(0, 1.066), (0.064, 1.12), (0.074, 1.22), (0.04, 1.29), (0.0, 1.25), (-0.04, 1.29), (-0.074, 1.22), (-0.064, 1.12)]), "white", z=zf)
    a.pl("head", "head", P([(0.124, 0.0), (0.06, -0.07), (-0.05, -0.07), (-0.09, 0.0), (-0.05, 0.07), (0.06, 0.07)]), "white", z=zp)


PROUD = {"50": 0.13, "100": 0.15, "200": 0.2}


def model(m, scale):
    k = Kit(m.slug)
    for id, bone, swatch, along, sections, e, material, sides in parts(scale):
        base = base_of(id)
        k.solid(m, id, bone, swatch, along, sections, e, material=material)
        if base in SHADED[scale] and base in ("cardigan-waist", "cardigan", "sleeve", "sleeve-fore"):
            k.solid(m, id + "-shade", bone, "black", along, corner(sections[1:] if base == "sleeve" else sections[:3], PROUD[scale] + (0.04 if base.startswith("sleeve") else 0), 0.8 if base.startswith("sleeve") else 0.88), 10, material=material, role="texture")
        if base in SHADED[scale] and base in ("bench-seat", "bench-slat"):
            k.solid(m, id + "-shade", bone, "black", along, [(s[0] + 0.006 * along[1][0] * -1, s[1] - 0.006, s[2] * 0.99, s[3] * 0.94, s[4] * 0.9) if base == "bench-seat" else (s[0] + 0.001, s[1] - 0.007, s[2] * 0.99, s[3] * 0.9, s[4] * 0.9) for s in sections], 8, material=material, role="texture")
    m.material = "skin"
    if scale == "500":
        m.loft("face", "head", "white", "y", [(0.06, 1.066, 0, 0.03, 0.03), (0.02, 1.15, 0, 0.085, 0.07), (0.005, 1.25, 0, 0.07, 0.06)], exponent=2.5)
    else:
        m.loft("face", "head", "white", "y", [(0.08, 1.064, 0, 0.02, 0.016), (0.055, 1.09, 0, 0.052, 0.046), (0.025, 1.14, 0, 0.08, 0.066), (0.018, 1.2, 0, 0.082, 0.068), (0.012, 1.25, 0, 0.06, 0.054)], exponent=2.3)
    if scale in ("50", "100"):
        m.cap("nose", "head", "white", (0.1, 1.134, 0), (0.128, 1.128, 0), 0.011, 0, role="detail")
        m.cap("glasses", "head", "black", (0.106, 1.164, -0.058), (0.106, 1.164, 0.058), 0.003 if scale == "50" else 0.008, 0.003 if scale == "50" else 0.008, role="texture")
        if scale == "50":
            for sfx, s in SIDES:
                m.ball(f"eye-{sfx}", "head", "black", (0.1, 1.154, 0.034 * s), (0.004, 0.004, 0.016), role="texture")
                m.cap(f"glasses-arm-{sfx}", "head", "black", (0.104, 1.162, 0.06 * s), (-0.01, 1.156, 0.072 * s), 0.0025, 0.0025, role="texture")
                m.ball(f"ear-{sfx}", "head", "white", (0.0, 1.154, 0.07 * s), (0.013, 0.022, 0.009), role="detail")
            m.ball("mouth", "head", "black", (0.098, 1.094, 0), (0.006, 0.003, 0.017), role="texture")
    if scale == "200":
        m.loft("eye", "head", "black", "y", [(0.062, 1.144, 0, 0.048, 0.062), (0.062, 1.172, 0, 0.048, 0.064)], exponent=3, role="texture")
    m.material = "hair"
    m.ball("hair", "head", "white", (0.004, 1.214, 0), (0.086, 0.056, 0.075))
    m.ball("hair-nape", "head", "white", (-0.03, 1.16, 0), (0.05, 0.05, 0.07))
    m.ball("bun", "head", "white", (-0.052, 1.256, 0), (0.04, 0.036, 0.042))
    for i, (tip, r) in enumerate(TUFTS[scale]):
        base = tuple(CROWN[j] + (tip[j] - CROWN[j]) * 0.5 for j in range(3))
        m.cap(f"tuft-{i + 1}", "head", "white", base, tip, r, 0)
    if scale == "50":
        k.solid(m, "yarn-stroke-a", "yarn-ball", "black", "x", ribbon([(-0.03, 0.492, -0.3), (0.0, 0.516, -0.3), (0.035, 0.49, -0.3)], 0.004, 0.012), 2, material="wool-yarn", role="texture")
        for sfx, s in SIDES:
            k.solid(m, f"knee-glint-{sfx}", f"thigh-{sfx}", "white", "x", ribbon([(0.2, 0.572, 0.088 * s), (0.3, 0.566, 0.086 * s), (0.4, 0.552, 0.084 * s)], 0.004, 0.006), 2, material="wool-trousers", role="texture")
