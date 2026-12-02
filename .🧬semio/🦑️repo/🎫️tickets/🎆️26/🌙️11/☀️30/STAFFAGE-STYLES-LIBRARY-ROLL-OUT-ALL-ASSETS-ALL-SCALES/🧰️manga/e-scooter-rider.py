"""🛴️ Manga e-scooter rider, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a white helmet with black vent slits over a spiky black ponytail, a large eye, a screentone jacket with a white reflective band and black shadow planes, black trousers with white clips, black gloves, white sneakers; the scooter is a white deck under black grip tape, a white stem, black bar grips, fenders and tyres on white rims."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the e-scooter rider: every section, vertex and spike typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Rider and scooter are boxy bodies and round wheels bound to their bones, so cruising, kicking off, braking and every clip are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der Person auf dem E-Scooter gezeichnet und modelliert: jeder Schnitt, Punkt und Stachel in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Fahrerin und Scooter sind kantige Körper und runde Räder an ihren Knochen, Fahren, Anschieben, Bremsen und jeder Clip sind Projektionen einer Figur.",
)

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT, UNDER = (1, 1, 0), (2, 1, 2), (1, -1, 1)
FRONT_LOCAL = (1, -1, 1)
NECK_AXES = ((-0.765, 0.644, 0), (0, 0, 1))


def thin(sections, scale):
    """✂️ Fewer sections for the smaller drawings: all at 1:50, first, middle and last at 1:100, first and last below."""
    if scale == "50" or len(sections) <= 2:
        return sections
    return [sections[0], sections[len(sections) // 2], sections[-1]] if scale == "100" and len(sections) > 3 else [sections[0], sections[-1]]


def limbs(s):
    """🦵️ The bodies of one side in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material, scales)`."""
    z, za = 0.091 * s, 0.173 * s
    return [
        ("thigh", "thigh", "black", "y", [(-0.092, 1.16, 0.1 * s, 0.088, 0.08), (-0.09, 0.95, 0.097 * s, 0.08, 0.074), (-0.1, 0.66, 0.092 * s, 0.062, 0.056)], 3, "stretch-trouser", "50 100 200 500"),
        ("shank", "shank", "black", "y", [(-0.104, 0.72, z, 0.064, 0.054), (-0.114, 0.55, 0.09 * s, 0.062, 0.052), (-0.108, 0.24, 0.09 * s, 0.046, 0.044)], 3, "stretch-trouser", "50 100 200 500"),
        ("trouser-clip", "shank", "white", "y", [(-0.108, 0.374, 0.09 * s, 0.054, 0.05), (-0.108, 0.324, 0.09 * s, 0.052, 0.048)], 3, "stretch-trouser", "50 100"),
        ("shoe", "foot", "white", "x", [(-0.166, 0.196, 0.094 * s, 0.046, 0.044), (-0.1, 0.2, 0.094 * s, 0.05, 0.047), (-0.03, 0.19, 0.094 * s, 0.04, 0.047), (0.03, 0.18, 0.094 * s, 0.03, 0.046)], 4, "canvas-sneaker", "50 100 200 500"),
        ("shoe-toe", "toe", "white", "x", [(0.024, 0.18, 0.094 * s, 0.03, 0.046), (0.075, 0.175, 0.094 * s, 0.025, 0.044), (0.106, 0.168, 0.094 * s, 0.018, 0.03)], 4, "canvas-sneaker", "50 100 200 500"),
        ("sole", "foot", "black", "x", [(-0.168, 0.157, 0.094 * s, 0.007, 0.046), (0.03, 0.157, 0.094 * s, 0.007, 0.048)], 6, "canvas-sneaker", "50 100"),
        ("sole-toe", "toe", "black", "x", [(0.024, 0.157, 0.094 * s, 0.007, 0.048), (0.1, 0.156, 0.094 * s, 0.006, 0.036)], 6, "canvas-sneaker", "50"),
        ("sleeve", "arm", "tone-dark", "y", [(0.079, 1.63, 0.166 * s, 0.04, 0.045), (0.079, 1.59, 0.172 * s, 0.054, 0.054), (0.079, 1.4, 0.174 * s, 0.053, 0.052), (0.077, 1.23, 0.174 * s, 0.046, 0.046)], 3, "softshell", "50 100 200 500"),
        ("sleeve-fore", "forearm", "tone-dark", "y", [(0.077, 1.28, za, 0.046, 0.045), (0.076, 1.15, za, 0.045, 0.044), (0.075, 1.0, 0.172 * s, 0.036, 0.036)], 3, "softshell", "50 100 200 500"),
        ("glove", "hand", "black", "y", [(0.07, 1.02, 0.171 * s, 0.034, 0.032), (0.064, 0.94, 0.171 * s, 0.046, 0.045), (0.05, 0.872, 0.171 * s, 0.04, 0.045)], 4, "leather-glove", "50 100 200 500"),
    ]


def trunk():
    """🧥️ The bodies of the leaning trunk, typed in the frame of their bone `(along, across with back +, lateral, half depth, half width)`; same columns as `limbs`."""
    return [
        ("trousers", "pelvis", "black", None, [(-0.11, 0.02, 0, 0.1, 0.165), (0.1, 0.02, 0, 0.1, 0.172)], 4, "stretch-trouser", "50 100 200 500"),
        ("jacket", "torso", "tone-dark", None, [(-0.15, 0.0, 0, 0.115, 0.178), (0.05, 0.0, 0, 0.118, 0.18), (0.3, 0.0, 0, 0.128, 0.198), (0.42, 0.0, 0, 0.11, 0.19), (0.47, -0.005, 0, 0.07, 0.1)], 4, "softshell", "50 100 200 500"),
        ("reflective", "torso", "white", None, [(0.2, 0.0, 0, 0.127, 0.194), (0.3, 0.0, 0, 0.131, 0.201)], 4, "softshell", "50 100 200"),
        ("neck", "neck", "white", None, [(0.0, 0.0, 0, 0.05, 0.05), (0.125, 0.0, 0, 0.046, 0.045)], 2.5, "skin", "50 100 200"),
        ("collar", "neck", "tone-dark", None, [(-0.03, 0.0, 0, 0.075, 0.082), (0.05, 0.0, 0, 0.058, 0.064)], 3, "softshell", "50 100"),
    ]


def scooter():
    """🛴️ The bodies of the scooter in grounded rest-pose metres (the stem in the frame of its bone); same columns."""
    out = [
        ("deck", "deck", "white", "x", [(-0.316, 0.122, 0, 0.02, 0.07), (-0.29, 0.1225, 0, 0.0275, 0.075), (0.24, 0.1225, 0, 0.0275, 0.075), (0.268, 0.122, 0, 0.02, 0.07)], 6, "anodised", "50 100 200 500"),
        ("deck-mat", "deck", "black", "x", [(-0.272, 0.154, 0, 0.005, 0.066), (0.212, 0.154, 0, 0.005, 0.066)], 8, "griptape", "50 100 200"),
        ("deck-neck", "deck", "white", NECK_AXES, [(0.235, 0.135, 0, 0.035, 0.05), (0.32, 0.235, 0, 0.03, 0.035), (0.395, 0.305, 0, 0.026, 0.027)], 4, "anodised", "50 100 200 500"),
        ("fender-r", "deck", "black", "x", [(-0.32, 0.16, 0, 0.01, 0.03), (-0.43, 0.224, 0, 0.008, 0.03), (-0.52, 0.19, 0, 0.008, 0.03), (-0.549, 0.14, 0, 0.014, 0.027)], 4, "plastic", "50 100"),
        ("stem", "stem", "white", None, [(-0.12, 0.0, 0, 0.027, 0.027), (0.06, 0.0, 0, 0.022, 0.022), (0.69, 0.0, 0, 0.022, 0.022), (0.735, 0.0, 0, 0.026, 0.026)], 2, "anodised", "50 100 200 500"),
        ("bar", "stem", "white", "z", [(0.289, 1.092, -0.2, 0.011, 0.011), (0.289, 1.092, 0.2, 0.011, 0.011)], 2, "anodised", "50 100 200 500"),
        ("fender-f", "fork", "black", "x", [(0.33, 0.2, 0, 0.008, 0.03), (0.43, 0.224, 0, 0.008, 0.03), (0.5, 0.196, 0, 0.008, 0.03)], 4, "plastic", "50 100"),
        ("tyre-f", "wheel-f", "black", "z", [(0.43, 0.108, -0.025, 0.108, 0.108), (0.43, 0.108, 0.025, 0.108, 0.108)], 2, "rubber", "50 100 200 500"),
        ("rim-f", "wheel-f", "white", "z", [(0.43, 0.108, -0.033, 0.075, 0.075), (0.43, 0.108, 0.033, 0.075, 0.075)], 2, "motor-alloy", "50 100"),
        ("hub-f", "wheel-f", "black", "z", [(0.43, 0.108, -0.045, 0.022, 0.022), (0.43, 0.108, 0.045, 0.022, 0.022)], 2, "steel-disc", "50"),
        ("tyre-r", "wheel-r", "black", "z", [(-0.43, 0.108, -0.025, 0.108, 0.108), (-0.43, 0.108, 0.025, 0.108, 0.108)], 2, "rubber", "50 100 200 500"),
        ("rim-r", "wheel-r", "white", "z", [(-0.43, 0.108, -0.028, 0.075, 0.075), (-0.43, 0.108, 0.028, 0.075, 0.075)], 2, "anodised", "50 100"),
        ("hub-r", "wheel-r", "black", "z", [(-0.43, 0.108, -0.04, 0.022, 0.022), (-0.43, 0.108, 0.04, 0.022, 0.022)], 2, "anodised", "50"),
    ]
    for sfx, s in SIDES:
        out.append((f"grip-{sfx}", "stem", "black", "z", [(0.289, 1.092, 0.095 * s, 0.018, 0.018), (0.289, 1.092, 0.215 * s, 0.018, 0.018)][:: s], 2, "rubber", "50 100 200"))
        out.append((f"stay-{sfx}", "deck", "black", "x", [(-0.3, 0.12, 0.048 * s, 0.03, 0.006), (-0.45, 0.108, 0.048 * s, 0.022, 0.006)], 6, "anodised", "50"))
        out.append((f"blade-{sfx}", "fork", "black", "y", [(0.4, 0.25, 0.041 * s, 0.024, 0.006), (0.43, 0.095, 0.041 * s, 0.02, 0.006)], 6, "anodised", "50 100"))
    return out


HELMET = [(0.058, 0.005, 0, 0.124, 0.109), (0.12, 0.01, 0, 0.124, 0.105), (0.165, 0.02, 0, 0.09, 0.08), (0.19, 0.03, 0, 0.035, 0.03)]
FACE = [(-0.086, -0.07, 0, 0.02, 0.016), (-0.06, -0.045, 0, 0.055, 0.05), (0.0, -0.012, 0, 0.088, 0.075), (0.06, -0.005, 0, 0.09, 0.077)]
TAIL = {"50": [((-0.11, 0.13, 0.0), 0.03), ((0.02, 0.125, 0.03), 0.026), ((0.02, 0.125, -0.03), 0.026), ((-0.03, 0.105, 0.05), 0.022), ((-0.03, 0.105, -0.05), 0.022), ((-0.05, 0.15, 0.0), 0.026)],
        "100": [((-0.11, 0.13, 0.0), 0.036), ((0.02, 0.13, 0.0), 0.034), ((-0.04, 0.15, 0.0), 0.03)], "200": [((-0.11, 0.135, 0.0), 0.044), ((0.0, 0.14, 0.0), 0.04)], "500": [((-0.1, 0.14, 0.0), 0.056)]}
VENTS = [[(0.1, -0.095, 0.0), (0.165, -0.04, 0.0), (0.186, 0.02, 0.0)], [(0.1, -0.085, 0.05), (0.15, -0.03, 0.055), (0.165, 0.03, 0.05)], [(0.1, -0.085, -0.05), (0.15, -0.03, -0.055), (0.165, 0.03, -0.05)]]

DECISIONS = {
    "50": {
        "essence": text(
            "A manga rider cruising on an e-scooter: a white helmet with three black vent slits and a black strap over a spiky spot-black ponytail, a large eye with a white glint, a jacket in 50 % screentone with a white reflective band and black shadow planes, spot-black trousers with white clips, black gloves and white sneakers on black soles; the scooter is a white deck with black grip tape and a black underside, a white neck and stem with black grips, black fenders, fork blades and tyres on white rims with black hubs.",
            "Eine Manga-Fahrerin auf dem E-Scooter: weißer Helm mit drei schwarzen Lüftungsschlitzen und schwarzem Riemen über einem stacheligen schwarzen Pferdeschwanz, großes Auge mit weißem Glanzpunkt, Jacke in 50-%-Rasterfolie mit weißem Reflexband und schwarzen Schattenflächen, schwarze Hose mit weißen Klammern, schwarze Handschuhe und weiße Turnschuhe auf schwarzen Sohlen; der Scooter ist ein weißes Trittbrett mit schwarzem Griptape und schwarzer Unterseite, weißer Hals und Lenkstange mit schwarzen Griffen, schwarze Schutzbleche, Gabelscheiden und Reifen auf weißen Felgen mit schwarzen Naben.",
        ),
        "proportions": text(
            "Rider and scooter keep their measured joints, lengths, wheel diameter, wheelbase and bar width; the eye is a fifth of the face height and the ponytail spikes reach 3 cm beyond the helmet.",
            "Fahrerin und Scooter behalten ihre gemessenen Gelenke, Längen, Raddurchmesser, Radstand und Lenkerbreite; das Auge misst ein Fünftel der Gesichtshöhe, die Stacheln des Pferdeschwanzes ragen 3 cm über den Helm hinaus.",
        ),
        "simplified": text(
            "Trunk, limbs, shoes and gloves are boxy tapered bodies, the same in all three views; the gloved hand is one fist; wheels are discs of tyre, rim and hub; the stem is one tube, the fork two black blades.",
            "Rumpf, Gliedmaßen, Schuhe und Handschuhe sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die Hand im Handschuh ist eine Faust; die Räder sind Scheiben aus Reifen, Felge und Nabe; die Lenkstange ist ein Rohr, die Gabel zwei schwarze Scheiden.",
        ),
        "omitted": text("Fingers, the zip, brake lever, bell, display, headlight, kickstand, brake disc, hinge and latch.", "Finger, Reißverschluss, Bremshebel, Klingel, Anzeige, Scheinwerfer, Seitenständer, Bremsscheibe, Scharnier und Verriegelung."),
    },
    "100": {
        "essence": text(
            "Rider and scooter in fewer, bolder shapes: white helmet with one black slit over three ponytail spikes, the eye a black wedge with a glint, 50 % jacket with white band and black shadow plane, black trousers with white clips, black fists, white shoes on a black sole, white deck under black tape, white stem, black grips, fenders and tyres on white rims.",
            "Fahrerin und Scooter in weniger, kräftigeren Formen: weißer Helm mit einem schwarzen Schlitz über drei Stacheln des Pferdeschwanzes, das Auge ein schwarzer Keil mit Glanzpunkt, Jacke in 50 % mit weißem Band und schwarzer Schattenfläche, schwarze Hose mit weißen Klammern, schwarze Fäuste, weiße Schuhe auf schwarzer Sohle, weißes Trittbrett unter schwarzem Tape, weiße Lenkstange, schwarze Griffe, Schutzbleche und Reifen auf weißen Felgen.",
        ),
        "proportions": text("Measured joints, lengths, wheels and bar.", "Gemessene Gelenke, Längen, Räder und Lenker."),
        "simplified": text("Two or three sections per body; wheels are tyre and rim.", "Zwei oder drei Schnitte je Körper; die Räder sind Reifen und Felge."),
        "omitted": text("Hubs, stays, toe soles, strap, mouth, brow and two of the three vents.", "Naben, Streben, Sohlen der Schuhspitzen, Riemen, Mund, Braue und zwei der drei Lüftungsschlitze."),
    },
    "200": {
        "essence": text(
            "A small bold sign of a rider: white helmet over two black ponytail spikes, the eye one black dash, 50 % jacket with a white band and one black shadow plane, black legs, white shoes, white deck under black tape, white stem with black grips, black wheel discs.",
            "Ein kleines, kräftiges Zeichen einer Fahrerin: weißer Helm über zwei schwarzen Stacheln, das Auge ein schwarzer Strich, Jacke in 50 % mit weißem Band und einer schwarzen Schattenfläche, schwarze Beine, weiße Schuhe, weißes Trittbrett unter schwarzem Tape, weiße Lenkstange mit schwarzen Griffen, schwarze Radscheiben.",
        ),
        "proportions": text("Measured joints, lengths, wheels and bar; the stem at its true section.", "Gemessene Gelenke, Längen, Räder und Lenker; die Lenkstange im wahren Querschnitt."),
        "simplified": text("One body per part with two sections; wheels are black discs.", "Ein Körper je Teil mit zwei Schnitten; die Räder sind schwarze Scheiben."),
        "omitted": text("Rims, fenders, fork blades, clips, soles, collar, vents and nose.", "Felgen, Schutzbleche, Gabelscheiden, Klammern, Sohlen, Kragen, Lüftungsschlitze und Nase."),
    },
    "500": {
        "essence": text(
            "The sign: a white helmet and face wedge with one black ponytail spike, a black jacket and legs, white shoes, a white deck and stem, black wheels.",
            "Das Zeichen: weißer Helm und Gesichtskeil mit einem schwarzen Stachel, schwarze Jacke und Beine, weiße Schuhe, weißes Trittbrett und Lenkstange, schwarze Räder.",
        ),
        "proportions": text("Measured stature, wheelbase and wheel diameter; stem and bar at their true section, never thickened.", "Gemessene Größe, Radstand und Raddurchmesser; Lenkstange und Lenker im wahren Querschnitt, nie verdickt."),
        "simplified": text("Head, trunk and per side two arm and two leg bodies and a shoe; deck, neck, stem, bar and two wheels.", "Kopf, Rumpf und je Seite zwei Arm- und zwei Beinkörper und ein Schuh; Trittbrett, Hals, Lenkstange, Lenker und zwei Räder."),
        "omitted": text("Face, neck, screentone, reflective band, grip tape and grips.", "Gesicht, Hals, Rasterfolie, Reflexband, Griptape und Griffe."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: boxy lofts for trunk and limbs with black shadow planes proud on the faces turned ahead and left, a pointed face with inset black eyes under a white helmet shell with three black vent ridges and a tail, a ponytail of six black cones, white reflective band and trouser clips, black fists, white shoes on black soles; the scooter of a white deck slab under a black mat, a lofted neck, a round stem and bar with black grips, black fenders, stays and fork blades, wheels as tyre, rim and hub discs.",
            "Die Zeichnung als Körper: kantige Lofts für Rumpf und Gliedmaßen mit schwarzen Schattenflächen auf den nach vorn und links gewandten Seiten, spitzes Gesicht mit eingesetzten schwarzen Augen unter weißer Helmschale mit drei schwarzen Lüftungsrippen und Heck, Pferdeschwanz aus sechs schwarzen Kegeln, weißes Reflexband und Hosenklammern, schwarze Fäuste, weiße Schuhe auf schwarzen Sohlen; der Scooter aus weißer Trittbrettplatte unter schwarzer Matte, geloftetem Hals, runder Lenkstange und Lenker mit schwarzen Griffen, schwarzen Schutzblechen, Streben und Gabelscheiden, Rädern aus Reifen-, Felgen- und Nabenscheibe.",
        ),
        "proportions": text("The measured joints, lengths, wheels and bar.", "Die gemessenen Gelenke, Längen, Räder und Lenker."),
        "simplified": text("One loft per segment overlapping at the joints; wheels are stacked discs.", "Ein Loft je Abschnitt, an den Gelenken überlappend; die Räder sind gestapelte Scheiben."),
        "omitted": text("Fingers, zip, brake, bell, display, headlight, kickstand and hinge.", "Finger, Reißverschluss, Bremse, Klingel, Anzeige, Scheinwerfer, Seitenständer und Scharnier."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy lofts with one black shadow plane on the jacket, helmet shell with one vent ridge, three ponytail cones, inset eyes, white band and clips, scooter of deck, mat, neck, stem, bar, grips, fenders, blades and wheels of tyre and rim.", "Die 1:100-Zeichnung als Körper: kantige Lofts mit einer schwarzen Schattenfläche an der Jacke, Helmschale mit einer Lüftungsrippe, drei Kegel des Pferdeschwanzes, eingesetzte Augen, weißes Band und Klammern, Scooter aus Trittbrett, Matte, Hals, Lenkstange, Lenker, Griffen, Schutzblechen, Scheiden und Rädern aus Reifen und Felge."),
        "proportions": text("The measured joints, lengths, wheels and bar.", "Die gemessenen Gelenke, Längen, Räder und Lenker."),
        "simplified": text("Two or three sections per loft.", "Zwei oder drei Schnitte je Loft."),
        "omitted": text("Hubs, stays, strap, mouth and brows.", "Naben, Streben, Riemen, Mund und Brauen."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one loft per part, helmet shell over two cones, one eye band, one black shadow plane on the jacket, white band, scooter of deck, mat, neck, stem, bar, grips and black wheel discs.", "Die 1:200-Figur als Körper: ein Loft je Teil, Helmschale über zwei Kegeln, ein Augenband, eine schwarze Schattenfläche an der Jacke, weißes Band, Scooter aus Trittbrett, Matte, Hals, Lenkstange, Lenker, Griffen und schwarzen Radscheiben."),
        "proportions": text("The measured joints, lengths, wheels and bar.", "Die gemessenen Gelenke, Längen, Räder und Lenker."),
        "simplified": text("Two sections per loft.", "Zwei Schnitte je Loft."),
        "omitted": text("Rims, fenders, blades, clips, soles and collar.", "Felgen, Schutzbleche, Scheiden, Klammern, Sohlen und Kragen."),
    },
    "500": {
        "essence": text("The sign as a body: white head and helmet with one black cone, black trunk and limbs, white shoes, white deck, neck, stem and bar, black wheels.", "Das Zeichen als Körper: weißer Kopf und Helm mit einem schwarzen Kegel, schwarzer Rumpf und Gliedmaßen, weiße Schuhe, weißes Trittbrett, Hals, Lenkstange und Lenker, schwarze Räder."),
        "proportions": text("The measured stature, wheelbase and wheels.", "Die gemessene Größe, Radstand und Räder."),
        "simplified": text("Twenty-two bodies of two sections.", "Zweiundzwanzig Körper aus zwei Schnitten."),
        "omitted": text("Face, neck and every shadow plane.", "Gesicht, Hals und jede Schattenfläche."),
    },
}

SHADED = {"50": ("jacket", "sleeve", "sleeve-fore", "deck", "stem"), "100": ("jacket", "sleeve", "deck"), "200": ("jacket",), "500": ()}


def parts(k, lift, scale):
    """📋️ Every body of the scale in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material, shade side for the elevation, for the front)`."""
    out = []
    for id, bone, swatch, along, sections, e, material, scales in trunk() + scooter():
        if scale not in scales.split():
            continue
        sections = thin(sections, scale)
        sides = (AHEAD, LEFT) if along == "y" else (UNDER, LEFT)
        if along is None:
            shade = (strip(sections, FRONT_LOCAL, 0.26, 0.001), strip(sections, LEFT, 0.24, 0.001))
            along, sections = k.along(bone, lift, sections)
            shade = tuple(k.along(bone, lift, x)[1] for x in shade)
        else:
            shade = (strip(sections, sides[0], 0.3), strip(sections, sides[1], 0.26))
        out.append((id, bone, "black" if scale == "500" and swatch == "tone-dark" else swatch, along, sections, e, material, shade))
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, material, scales in limbs(s):
            if scale not in scales.split():
                continue
            sections = thin(sections, scale)
            out.append((f"{id}-{sfx}", f"{bone}-{sfx}", "black" if scale == "500" and swatch == "tone-dark" else swatch, along, sections, e, material, (strip(sections, AHEAD, 0.3), strip(sections, LEFT, 0.3))))
    return out


def draw(a, scale):
    k = Kit(a.slug)
    world = {}
    for id, bone, swatch, along, sections, e, _, shade in parts(k, a.lift, scale):
        world[id] = sections
        base = id[:-2] if id[-2:] in ("-l", "-r") and not id.startswith(("grip", "stay", "blade")) else id
        lift = {"reflective": 0.002, "collar": 0.003, "trouser-clip": 0.002, "deck-mat": 0.001}.get(base, 0)
        far = "black" if base in ("sleeve", "sleeve-fore") and id.endswith("-l") and scale in ("50", "100") else swatch
        on = world["jacket"] if id == "reflective" else None
        k.flat(a, ("elevation",), id, bone, far, along, sections, e, region=id, dz=lift, on=on)
        k.flat(a, ("front", "plan"), id, bone, swatch, along, sections, e, region=id, dz=lift, on=on)
        if base in SHADED[scale]:
            if not id.endswith("-l"):
                k.flat(a, ("elevation",), id + "-shade", bone, "black", along, shade[0], e, region=id, dz=0.001)
            k.flat(a, ("front",), id + "-shade", bone, "black", along, shade[1], e, region=id, dz=0.001)
    head(a, k, scale)
    if scale == "50":
        for sfx, s in SIDES:
            k.flat(a, ALL, f"knee-glint-{sfx}", f"thigh-{sfx}", "white", "y", ribbon([(-0.022, 0.86, 0.097 * s), (-0.03, 0.78, 0.095 * s), (-0.04, 0.7, 0.093 * s)], 0.004, 0.006), 2, role="texture", dz=0.001)
            k.flat(a, ("elevation",), f"shin-glint-{sfx}", f"shank-{sfx}", "white", "y", ribbon([(-0.1, 0.68, 0.091 * s - 0.055), (-0.11, 0.56, 0.09 * s - 0.053), (-0.108, 0.42, 0.09 * s - 0.05)], 0.006, 0.004), 2, role="texture", dz=0.001)


def head(a, k, scale):
    ze, zf, zp = 3.077, 3.4, 4.9
    if scale in ("50", "100"):
        a.el("tail", "head", R([(0.062, 0.04), (0.06, 0.1), (0.03, 0.088), (0.02, 0.125), (-0.01, 0.1), (-0.05, 0.15), (-0.11, 0.13), (-0.07, 0.112), (-0.09, 0.098), (-0.04, 0.085), (-0.03, 0.06), (0.0, 0.035)] if scale == "50" else [(0.062, 0.04), (0.06, 0.1), (0.02, 0.13), (-0.01, 0.1), (-0.04, 0.15), (-0.11, 0.13), (-0.06, 0.09), (-0.03, 0.06), (0.0, 0.035)]), "black", z=ze - 0.002)
        a.el("face", "head", R([(-0.088, -0.07), (-0.07, 0.0), (-0.03, 0.05), (0.02, 0.085), (0.08, 0.09), (0.085, -0.09), (0.045, -0.098), (0.03, -0.098), (-0.005, -0.122), (-0.015, -0.1), (-0.035, -0.102), (-0.042, -0.094), (-0.052, -0.098), (-0.08, -0.09)]), "white", z=ze)
        if scale == "50":
            a.el("iris", "head", R([(0.039, -0.078), (0.032, -0.087), (0.01, -0.087), (0.004, -0.078), (0.01, -0.069), (0.032, -0.069)]), "black", role="texture", z=ze + 0.001)
            a.el("eye-glint", "head", R([(0.034, -0.081), (0.029, -0.085), (0.024, -0.081), (0.029, -0.077)]), "white", role="texture", z=ze + 0.002)
            a.el("lash", "head", KL([(0.036, -0.054), (0.046, -0.078), (0.036, -0.097)], 0.01, peak=0.45), "black", role="texture", z=ze + 0.001)
            a.el("mouth", "head", KL([(-0.042, -0.072), (-0.044, -0.086), (-0.04, -0.097)], 0.005, peak=0.7), "black", role="texture", z=ze + 0.001)
            a.el("strap", "head", KL([(0.06, -0.03), (-0.01, -0.04), (-0.08, -0.06)], 0.008, peak=0.5, head=0.005, tail=0.004), "black", role="texture", z=ze + 0.003)
        else:
            a.el("eye", "head", R([(0.042, -0.058), (0.036, -0.096), (0.008, -0.09), (0.008, -0.072)]), "black", role="texture", z=ze + 0.001)
            a.el("eye-glint", "head", R([(0.034, -0.08), (0.028, -0.086), (0.022, -0.08), (0.028, -0.074)]), "white", role="texture", z=ze + 0.002)
        a.el("helmet", "head", R([(0.058, -0.112), (0.075, -0.13), (0.125, -0.118), (0.168, -0.07), (0.192, 0.0), (0.186, 0.07), (0.152, 0.125), (0.1, 0.145), (0.072, 0.105), (0.056, 0.05)]), "white", z=ze + 0.03)
        for i, vent in enumerate(VENTS[: 3 if scale == "50" else 1]):
            a.el(f"vent-{i + 1}", "head", KL([(vent[0][0] - 0.015 - 0.01 * i, vent[0][1] + 0.06 * i), (vent[1][0] - 0.03 * i, vent[1][1] + 0.07 * i), (vent[2][0] - 0.03 - 0.03 * i, vent[2][1] + 0.07 * i)], 0.014 if scale == "50" else 0.02, peak=0.5), "black", role="texture", z=ze + 0.031)
        a.fr("face", "head", G([(0, 1.622), (0.045, 1.65), (0.072, 1.705, "s"), (0.076, 1.76, "s"), (0.06, 1.81), (-0.06, 1.81), (-0.076, 1.76, "s"), (-0.072, 1.705, "s"), (-0.045, 1.65)]), "white", z=zf)
        for sfx, s in SIDES:
            if scale == "50":
                a.fr(f"lash-{sfx}", "head", K([(s * 0.062, 1.752), (s * 0.037, 1.766), (s * 0.012, 1.753)], 0.01, peak=0.5), "black", role="texture", z=zf + 0.001)
                a.fr(f"iris-{sfx}", "head", E(s * 0.037, 1.742, 0.013, 0.019), "black", role="texture", z=zf + 0.001)
                a.fr(f"eye-glint-{sfx}", "head", E(s * 0.037 - 0.005, 1.749, 0.005, 0.006), "white", role="texture", z=zf + 0.002)
                a.fr(f"strap-{sfx}", "head", K([(s * 0.078, 1.776), (s * 0.06, 1.69), (s * 0.012, 1.63)], 0.008, peak=0.5, head=0.005, tail=0.004), "black", role="texture", z=zf + 0.003)
            else:
                a.fr(f"eye-{sfx}", "head", P([(s * 0.064, 1.766), (s * 0.012, 1.762), (s * 0.02, 1.728), (s * 0.05, 1.726)]), "black", role="texture", z=zf + 0.001)
                a.fr(f"eye-glint-{sfx}", "head", E(s * 0.037 - 0.006, 1.75, 0.006, 0.006), "white", role="texture", z=zf + 0.002)
        a.fr("nose", "head", P([(0.0, 1.716), (0.009, 1.7), (-0.001, 1.703)]), "black", role="texture", z=zf + 0.001)
        if scale == "50":
            a.fr("mouth", "head", K([(-0.018, 1.672), (0, 1.668), (0.018, 1.673)], 0.005, peak=0.5), "black", role="texture", z=zf + 0.001)
        a.fr("helmet", "head", P([(-0.109, 1.772), (-0.1, 1.83), (-0.07, 1.885), (-0.03, 1.906), (0.03, 1.906), (0.07, 1.885), (0.1, 1.83), (0.109, 1.772), (0.06, 1.784), (0, 1.792), (-0.06, 1.784)]), "white", z=zf + 0.03)
        a.fr("vent-1", "head", P([(-0.007, 1.9), (0.007, 1.9), (0.006, 1.812), (-0.006, 1.812)]), "black", role="texture", z=zf + 0.031)
        if scale == "50":
            for sfx, s in SIDES:
                a.fr(f"vent-{sfx}", "head", P([(s * 0.038, 1.892), (s * 0.052, 1.884), (s * 0.058, 1.806), (s * 0.046, 1.806)]), "black", role="texture", z=zf + 0.031)
    else:
        a.el("tail", "head", R([(0.06, 0.05), (0.03, 0.14), (-0.02, 0.1), (-0.11, 0.135), (-0.04, 0.06)] if scale == "200" else [(0.06, 0.05), (0.02, 0.12), (-0.1, 0.14), (-0.03, 0.05)]), "black", z=ze - 0.002)
        a.el("face", "head", R([(-0.086, -0.07), (-0.05, 0.04), (0.07, 0.08), (0.07, -0.095), (0.0, -0.12)]), "white", z=ze)
        a.el("helmet", "head", R([(0.058, -0.115), (0.13, -0.118), (0.19, -0.01), (0.16, 0.115), (0.1, 0.145), (0.056, 0.06)]), "white", z=ze + 0.03)
        a.fr("face", "head", P([(0, 1.622), (0.07, 1.68), (0.074, 1.8), (-0.074, 1.8), (-0.07, 1.68)]), "white", z=zf)
        a.fr("helmet", "head", P([(-0.109, 1.772), (-0.09, 1.86), (-0.03, 1.906), (0.03, 1.906), (0.09, 1.86), (0.109, 1.772)]), "white", z=zf + 0.03)
        if scale == "200":
            a.el("eye", "head", R([(0.04, -0.05), (0.04, -0.105), (0.012, -0.108), (0.012, -0.05)]), "black", role="texture", z=ze + 0.001)
            a.fr("eye", "head", P([(-0.072, 1.762), (0.072, 1.762), (0.068, 1.732), (-0.068, 1.732)]), "black", role="texture", z=zf + 0.001)
    a.pl("tail", "head", P([(0.06, -0.04), (0.02, -0.03), (-0.005, 0.0), (0.02, 0.03), (0.06, 0.04)]), "black", z=zp - 0.002)
    a.pl("face", "head", P([(0.25, -0.066), (0.296, -0.02), (0.31, 0.0), (0.296, 0.02), (0.25, 0.066)]), "white", z=zp)
    a.pl("helmet", "head", P([(0.305, 0.0), (0.285, 0.055), (0.24, 0.095), (0.17, 0.109), (0.1, 0.1), (0.05, 0.06), (0.034, 0.0), (0.05, -0.06), (0.1, -0.1), (0.17, -0.109), (0.24, -0.095), (0.285, -0.055)]), "white", z=zp + 0.03)
    if scale in ("50", "100"):
        a.pl("vent-1", "head", P([(0.27, -0.007), (0.27, 0.007), (0.09, 0.006), (0.09, -0.006)]), "black", role="texture", z=zp + 0.031)
    if scale == "50":
        for sfx, s in SIDES:
            a.pl(f"vent-{sfx}", "head", P([(0.25, s * 0.04), (0.25, s * 0.054), (0.1, s * 0.06), (0.1, s * 0.048)]), "black", role="texture", z=zp + 0.031)


PROUD = {"50": 0.13, "100": 0.15, "200": 0.2}


def model(m, scale):
    k = Kit(m.slug)
    for id, bone, swatch, along, sections, e, material, shade in parts(k, m.lift, scale):
        base = id[:-2] if id[-2:] in ("-l", "-r") else id
        k.solid(m, id, bone, swatch, along, sections, e, material=material, role="detail" if base in ("reflective", "trouser-clip", "sole", "sole-toe", "deck-mat") else "body")
        if base in SHADED[scale] and base in ("jacket", "sleeve", "sleeve-fore"):
            a = PROUD[scale]
            if base == "jacket":
                along2, local = k.along("torso", m.lift, [(u, v - a * rv, w + a * rw, rv * 0.88, rw * 0.88) for u, v, w, rv, rw in thin(trunk()[1][4], scale)[:3]])
                k.solid(m, "jacket-shade", "torso", "black", along2, local, 12, material=material, role="texture")
            else:
                k.solid(m, id + "-shade", bone, "black", along, corner(sections[1:] if base == "sleeve" else sections, a + 0.04, 0.8), 8, material=material, role="texture")
        if base == "deck" and scale in ("50", "100"):
            k.solid(m, "deck-shade", "deck", "black", "x", [(s[0], s[1] - 0.006, s[2], s[3] * 0.9, s[4] * 0.9) for s in sections[1:3] if len(sections) > 3] or [(s[0] * 0.9, s[1] - 0.006, s[2], s[3] * 0.9, s[4] * 0.9) for s in sections], 10, material=material, role="texture")
    m.material = "skin"
    along, face = k.along("head", m.lift, FACE if scale != "500" else [(-0.08, -0.04, 0, 0.05, 0.04), (0.06, -0.005, 0, 0.09, 0.077)])
    k.solid(m, "face", "head", "white", along, face, 2.3)
    m.material = "eps-helmet"
    along, shell = k.along("head", m.lift, HELMET if scale in ("50", "100") else [HELMET[0], HELMET[2], HELMET[3]])
    k.solid(m, "helmet", "head", "white", along, shell, 2.4)
    w = lambda p: k.world("head", m.lift, p)
    m.cap("helmet-tail", "head", "white", w((0.11, 0.09, 0)), w((0.1, 0.146, 0)), 0.05, 0.012)
    m.cap("helmet-peak", "head", "white", w((0.08, -0.09, 0)), w((0.074, -0.13, 0)), 0.03, 0.008)
    if scale in ("50", "100"):
        for i, vent in enumerate(VENTS[: 3 if scale == "50" else 1]):
            m.cap(f"vent-{i + 1}a", "head", "black", w(vent[0]), w(vent[1]), 0.004, 0.009 if scale == "50" else 0.012, role="texture")
            m.cap(f"vent-{i + 1}b", "head", "black", w(vent[1]), w(vent[2]), 0.009 if scale == "50" else 0.012, 0.004, role="texture")
        m.material = "skin"
        m.cap("nose", "head", "white", w((0.0, -0.095, 0)), w((-0.005, -0.122, 0)), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", w((0.022, -0.092, 0.037 * s)), (0.008, 0.019, 0.013) if scale == "50" else (0.01, 0.02, 0.022), rot=[("y", -22 * s)], role="detail")
            m.ball(f"eye-glint-{sfx}", "head", "white", w((0.03, -0.099, 0.037 * s - 0.005)), (0.004, 0.006, 0.005) if scale == "50" else (0.005, 0.007, 0.007), role="texture")
            if scale == "50":
                m.cap(f"strap-{sfx}", "head", "black", w((0.06, -0.03, 0.08 * s)), w((-0.08, -0.06, 0.02 * s)), 0.004, 0.003, material="eps-helmet", role="texture")
        if scale == "50":
            m.ball("mouth", "head", "black", w((-0.042, -0.09, 0)), (0.007, 0.003, 0.018), role="texture")
    if scale == "200":
        along, band = k.along("head", m.lift, [(0.012, -0.03, 0, 0.078, 0.07), (0.04, -0.03, 0, 0.08, 0.072)])
        k.solid(m, "eye", "head", "black", along, band, 3, material="skin", role="texture")
    m.material = "hair"
    m.ball("hair-nape", "head", "black", w((0.02, 0.06, 0)), (0.05, 0.055, 0.07))
    for i, (tip, r) in enumerate(TAIL[scale]):
        m.cap(f"tail-{i + 1}", "head", "black", w((0.02, 0.07, tip[2] * 0.5)), w(tip), r, 0)
    if scale == "50":
        for sfx, s in SIDES:
            k.solid(m, f"knee-glint-{sfx}", f"thigh-{sfx}", "white", "y", ribbon([(-0.022, 0.86, 0.097 * s), (-0.03, 0.78, 0.095 * s), (-0.04, 0.7, 0.093 * s)], 0.004, 0.006), 2, material="stretch-trouser", role="texture")
