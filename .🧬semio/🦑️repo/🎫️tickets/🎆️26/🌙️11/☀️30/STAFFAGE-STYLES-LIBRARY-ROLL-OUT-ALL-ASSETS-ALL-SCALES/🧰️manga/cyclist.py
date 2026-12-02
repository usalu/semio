"""🚲️ Manga cyclist, drawn and modelled by hand at 1:50, 1:100, 1:200 and 1:500: a white helmet with black vent slits over a black fringe and a spiky tail, a large eye, a spot-black jacket with a white reflective band, screentone trousers with black shadow planes, black gloves, white sneakers; the bicycle is a black step-through frame of round tubes, white wheels in black tyres with six spokes, a white chainring, black saddle, grips, pedals and carrier."""
import os
import sys

exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the cyclist: every section, tube end, vertex and spike typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Rider and bicycle are boxy bodies, round tubes and wheel discs bound to their bones, so pedalling, coasting, braking and dismounting are projections of one figure.",
    "Von Hand für den Manga-Stil auf dem Rig der radfahrenden Person gezeichnet und modelliert: jeder Schnitt, jedes Rohrende, jeder Punkt und Stachel in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Fahrerin und Fahrrad sind kantige Körper, runde Rohre und Radscheiben an ihren Knochen, Treten, Rollen, Bremsen und Absteigen sind Projektionen einer Figur.",
)

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT, UNDER = (1, 1, 0), (2, 1, 2), (1, -1, 1)
FRONT_LOCAL = (1, -1, 1)


def thin(sections, scale):
    """✂️ Fewer sections for the smaller drawings: all at 1:50, first, middle and last at 1:100, first and last below."""
    if scale == "50" or len(sections) <= 2:
        return sections
    return [sections[0], sections[len(sections) // 2], sections[-1]] if scale == "100" and len(sections) > 3 else [sections[0], sections[-1]]


def limbs(s):
    """🦵️ The bodies of one side in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material, scales)`."""
    return [
        ("thigh", "thigh", "tone-dark", "y", [(0.263, 1.06, 0.097 * s, 0.085, 0.078), (0.265, 0.86, 0.094 * s, 0.077, 0.072), (0.255, 0.575, 0.089 * s, 0.06, 0.054)], 3, "stretch-trouser", "50 100 200 500"),
        ("shank", "shank", "tone-dark", "y", [(0.251, 0.63, 0.088 * s, 0.062, 0.052), (0.242, 0.47, 0.087 * s, 0.06, 0.05), (0.247, 0.165, 0.087 * s, 0.044, 0.042)], 3, "stretch-trouser", "50 100 200 500"),
        ("shoe", "foot", "white", "x", [(0.19, 0.12, 0.09 * s, 0.045, 0.043), (0.255, 0.124, 0.09 * s, 0.049, 0.045), (0.32, 0.115, 0.09 * s, 0.04, 0.045), (0.385, 0.105, 0.09 * s, 0.03, 0.044)], 4, "canvas-sneaker", "50 100 200 500"),
        ("shoe-toe", "toe", "white", "x", [(0.375, 0.105, 0.09 * s, 0.03, 0.044), (0.425, 0.1, 0.09 * s, 0.025, 0.042), (0.458, 0.094, 0.09 * s, 0.018, 0.03)], 4, "canvas-sneaker", "50 100 200 500"),
        ("sole", "foot", "black", "x", [(0.188, 0.08, 0.09 * s, 0.007, 0.045), (0.385, 0.08, 0.09 * s, 0.007, 0.046)], 6, "canvas-sneaker", "50 100"),
        ("sleeve", "arm", "black", "y", [(0.428, 1.512, 0.16 * s, 0.038, 0.043), (0.428, 1.474, 0.166 * s, 0.052, 0.052), (0.428, 1.3, 0.167 * s, 0.051, 0.05), (0.426, 1.135, 0.167 * s, 0.044, 0.044)], 3, "softshell", "50 100 200 500"),
        ("sleeve-fore", "forearm", "black", "y", [(0.426, 1.18, 0.167 * s, 0.044, 0.043), (0.425, 1.05, 0.167 * s, 0.043, 0.042), (0.424, 0.905, 0.166 * s, 0.035, 0.035)], 3, "softshell", "50 100 200 500"),
        ("cuff", "forearm", "white", "y", [(0.424, 0.94, 0.166 * s, 0.039, 0.039), (0.424, 0.915, 0.166 * s, 0.038, 0.038)], 3, "softshell", "50 100"),
        ("glove", "hand", "black", "y", [(0.42, 0.923, 0.165 * s, 0.033, 0.031), (0.414, 0.85, 0.165 * s, 0.044, 0.043), (0.402, 0.8, 0.165 * s, 0.038, 0.043)], 4, "leather-glove", "50 100 200 500"),
    ]


def trunk():
    """🧥️ The bodies of the leaning trunk in the frame of their bone `(along, across with back +, lateral, half depth, half width)`; same columns."""
    return [
        ("trousers", "pelvis", "tone-dark", None, [(-0.105, 0.02, 0, 0.097, 0.16), (0.097, 0.02, 0, 0.097, 0.166)], 4, "stretch-trouser", "50 100 200 500"),
        ("jacket", "torso", "black", None, [(-0.145, 0.0, 0, 0.11, 0.172), (0.05, 0.0, 0, 0.114, 0.174), (0.29, 0.0, 0, 0.124, 0.19), (0.405, 0.0, 0, 0.106, 0.184), (0.452, -0.005, 0, 0.068, 0.096)], 4, "softshell", "50 100 200 500"),
        ("reflective", "torso", "white", None, [(0.19, 0.0, 0, 0.123, 0.187), (0.29, 0.0, 0, 0.127, 0.193)], 4, "softshell", "50 100 200"),
        ("hem", "torso", "white", None, [(-0.15, 0.0, 0, 0.113, 0.175), (-0.125, 0.0, 0, 0.113, 0.175)], 4, "softshell", "50 100"),
        ("neck", "neck", "white", None, [(0.0, 0.0, 0, 0.048, 0.048), (0.12, 0.0, 0, 0.045, 0.044)], 2.5, "skin", "50 100 200"),
        ("collar", "neck", "black", None, [(-0.03, 0.0, 0, 0.072, 0.079), (0.048, 0.0, 0, 0.056, 0.062)], 3, "softshell", "50 100"),
    ]


def wheel(name, x, hub):
    """☸️ One wheel as discs about its axle and three spoke bars through the hub."""
    bone = name + "-wheel"
    out = [
        (name + "-tyre", bone, "black", "z", [(x, 0.34, -0.02, 0.338, 0.338), (x, 0.34, 0.02, 0.338, 0.338)], 2, "rubber", "50 100 200 500"),
        (name + "-rim", bone, "white", "z", [(x, 0.34, -0.022, 0.3, 0.3), (x, 0.34, 0.022, 0.3, 0.3)], 2, "steel", "50 100 200 500"),
        (name + "-hub", bone, "black", "z", [(x, 0.34, -hub, 0.03, 0.03), (x, 0.34, hub, 0.03, 0.03)], 2, "steel", "50 100 200"),
    ]
    for i, (dx, dy) in enumerate(((0.296, 0.0), (0.148, 0.256), (-0.148, 0.256))):
        along, sections = tube((x - dx, 0.34 - dy, 0), (x + dx, 0.34 + dy, 0), 0.004, flat=0.024)
        out.append((f"{name}-spoke-{i + 1}", bone, "black", along, sections, 4, "steel", "50 100" if i else "50 100 200"))
    return out


def bicycle():
    """🚲️ The bodies of the bicycle in grounded rest-pose metres; same columns."""
    members = [
        ("tube-seat", (0.455, 0.29, 0), (0.262, 0.9, 0), 0.017, "50 100 200 500"),
        ("tube-down", (0.455, 0.33, 0), (0.875, 0.745, 0), 0.022, "50 100 200 500"),
        ("tube-head", (0.9, 0.69, 0), (0.8, 1.005, 0), 0.023, "50 100 200 500"),
        ("fork-l", (0.885, 0.7, 0.045), (1.05, 0.34, 0.045), 0.014, "50 100"),
        ("fork-r", (0.885, 0.7, -0.045), (1.05, 0.34, -0.045), 0.014, "50 100 200 500"),
        ("chainstay-l", (0.45, 0.3, 0.06), (0.0, 0.34, 0.06), 0.011, "50 100"),
        ("chainstay-r", (0.45, 0.3, -0.06), (0.0, 0.34, -0.06), 0.011, "50 100 200 500"),
        ("seatstay-l", (0.0, 0.34, 0.06), (0.3, 0.76, 0.03), 0.009, "50 100"),
        ("seatstay-r", (0.0, 0.34, -0.06), (0.3, 0.76, -0.03), 0.009, "50 100 200"),
        ("carrier-rail-l", (-0.115, 0.735, 0.068), (0.215, 0.735, 0.068), 0.006, "50"),
        ("carrier-rail-r", (-0.115, 0.735, -0.068), (0.215, 0.735, -0.068), 0.006, "50 100"),
        ("carrier-leg-l", (-0.05, 0.73, 0.07), (0.0, 0.35, 0.07), 0.006, "50"),
        ("carrier-leg-r", (-0.05, 0.73, -0.07), (0.0, 0.35, -0.07), 0.006, "50 100"),
        ("bar", (0.8, 0.995, -0.19), (0.8, 0.995, 0.19), 0.012, "50 100 200 500"),
        ("grip-l", (0.84, 0.995, 0.185), (0.763, 0.99, 0.314), 0.02, "50 100 200 500"),
        ("grip-r", (0.84, 0.995, -0.185), (0.763, 0.99, -0.314), 0.02, "50 100 200 500"),
    ]
    out = []
    for id, p0, p1, r, scales in members:
        along, sections = tube(p0, p1, r)
        out.append((id, "frame", "black", along, sections, 2, "rubber" if id.startswith("grip") else "steel", scales))
    out += [
        ("saddle", "frame", "black", "x", [(0.16, 0.9, 0, 0.02, 0.07), (0.25, 0.895, 0, 0.03, 0.1), (0.425, 0.9, 0, 0.016, 0.03)], 3, "leather-saddle", "50 100 200 500"),
        ("headlamp", "frame", "white", "x", [(0.9, 0.715, 0, 0.025, 0.025), (0.955, 0.715, 0, 0.02, 0.02)], 2, "steel", "50"),
        ("chainring", "crank-r", "white", "z", [(0.45, 0.3, -0.066, 0.1, 0.1), (0.45, 0.3, -0.05, 0.1, 0.1)], 2, "steel", "50 100"),
        ("pedal-r", "pedal-r", "black", "z", [(0.45, 0.13, -0.176, 0.05, 0.012), (0.45, 0.13, -0.085, 0.05, 0.012)], 6, "steel", "50 100 200"),
        ("pedal-l", "pedal-l", "black", "z", [(0.45, 0.47, 0.085, 0.05, 0.012), (0.45, 0.47, 0.176, 0.05, 0.012)], 6, "steel", "50 100 200"),
    ]
    for id, bone, p0, p1 in (("crank-arm-r", "crank-r", (0.45, 0.3, -0.078), (0.45, 0.13, -0.078)), ("crank-arm-l", "crank-l", (0.45, 0.3, 0.078), (0.45, 0.47, 0.078))):
        along, sections = tube(p0, p1, 0.012)
        out.append((id, bone, "black", along, sections, 2, "steel", "50 100 200"))
    return wheel("rear", 0.0, 0.06) + wheel("front", 1.05, 0.05) + out


HELMET = [(0.056, 0.005, 0, 0.12, 0.105), (0.116, 0.01, 0, 0.12, 0.101), (0.159, 0.019, 0, 0.087, 0.077), (0.183, 0.029, 0, 0.034, 0.029)]
FACE = [(-0.083, -0.068, 0, 0.019, 0.016), (-0.058, -0.043, 0, 0.053, 0.048), (0.0, -0.012, 0, 0.085, 0.072), (0.058, -0.005, 0, 0.087, 0.074)]
TAIL = {"50": [((-0.12, 0.105, 0.0), 0.028), ((-0.06, 0.14, 0.0), 0.026), ((0.01, 0.125, 0.03), 0.024), ((0.01, 0.125, -0.03), 0.024), ((-0.02, 0.1, 0.05), 0.02), ((-0.02, 0.1, -0.05), 0.02)],
        "100": [((-0.12, 0.105, 0.0), 0.034), ((-0.05, 0.14, 0.0), 0.032), ((0.01, 0.13, 0.0), 0.03)], "200": [((-0.12, 0.11, 0.0), 0.042), ((-0.02, 0.14, 0.0), 0.038)], "500": [((-0.1, 0.13, 0.0), 0.054)]}
VENTS = [[(0.096, -0.09, 0.0), (0.159, -0.038, 0.0), (0.18, 0.02, 0.0)], [(0.096, -0.082, 0.048), (0.145, -0.03, 0.053), (0.159, 0.03, 0.048)], [(0.096, -0.082, -0.048), (0.145, -0.03, -0.053), (0.159, 0.03, -0.048)]]

DECISIONS = {
    "50": {
        "essence": text(
            "A manga cyclist riding upright: a white helmet with three black vent slits and a strap over a black zigzag fringe and a spiky tail, a large eye with a white glint, a spot-black jacket with a white reflective band, hem and cuffs, trousers in 50 % screentone with black shadow planes, black gloves and white sneakers on black soles; the bicycle is a black step-through frame of round tubes with a black saddle, bar, grips, pedals, cranks and carrier, a white chainring and headlamp, and white wheels in black tyres with six black spokes.",
            "Eine Manga-Radfahrerin, aufrecht fahrend: weißer Helm mit drei schwarzen Lüftungsschlitzen und Riemen über schwarzem Zickzack-Pony und stacheligem Zopf, großes Auge mit weißem Glanzpunkt, schwarze Jacke mit weißem Reflexband, Saum und Bündchen, Hose in 50-%-Rasterfolie mit schwarzen Schattenflächen, schwarze Handschuhe und weiße Turnschuhe auf schwarzen Sohlen; das Fahrrad ist ein schwarzer Tiefeinsteiger-Rahmen aus runden Rohren mit schwarzem Sattel, Lenker, Griffen, Pedalen, Kurbeln und Gepäckträger, weißem Kettenblatt und Scheinwerfer und weißen Rädern in schwarzen Reifen mit sechs schwarzen Speichen.",
        ),
        "proportions": text(
            "Rider and bicycle keep their measured joints, lengths, wheel diameter, wheelbase, saddle height and bar width; tubes have their true diameters; the eye is a fifth of the face height.",
            "Fahrerin und Fahrrad behalten ihre gemessenen Gelenke, Längen, Raddurchmesser, Radstand, Sattelhöhe und Lenkerbreite; die Rohre haben ihre wahren Durchmesser; das Auge misst ein Fünftel der Gesichtshöhe.",
        ),
        "simplified": text(
            "Trunk, limbs, shoes and gloves are boxy tapered bodies, the same in all three views; the gloved hand is one fist; each wheel is a tyre disc, a white disc, a hub and three bars through the hub that read as six spokes; the frame is single straight tubes.",
            "Rumpf, Gliedmaßen, Schuhe und Handschuhe sind kantige, sich verjüngende Körper, dieselben in allen drei Ansichten; die Hand im Handschuh ist eine Faust; jedes Rad ist eine Reifenscheibe, eine weiße Scheibe, eine Nabe und drei Stäbe durch die Nabe, die sich als sechs Speichen lesen; der Rahmen besteht aus einzelnen geraden Rohren.",
        ),
        "omitted": text("Fingers, the zip, chain, brakes, cables, fenders, tail lamp, carrier cross bars and the remaining spokes.", "Finger, Reißverschluss, Kette, Bremsen, Züge, Schutzbleche, Rücklicht, Querstäbe des Gepäckträgers und die übrigen Speichen."),
    },
    "100": {
        "essence": text(
            "Cyclist and bicycle in fewer, bolder shapes: white helmet with one black slit over three tail spikes, the eye a black wedge with a glint, black jacket with white band, hem and cuffs, 50 % trousers with a black shadow plane, black fists, white shoes on a black sole, black frame tubes, white wheels in black tyres with six spokes, white chainring.",
            "Radfahrerin und Fahrrad in weniger, kräftigeren Formen: weißer Helm mit einem schwarzen Schlitz über drei Stacheln, das Auge ein schwarzer Keil mit Glanzpunkt, schwarze Jacke mit weißem Band, Saum und Bündchen, Hose in 50 % mit schwarzer Schattenfläche, schwarze Fäuste, weiße Schuhe auf schwarzer Sohle, schwarze Rahmenrohre, weiße Räder in schwarzen Reifen mit sechs Speichen, weißes Kettenblatt.",
        ),
        "proportions": text("Measured joints, lengths, wheels, saddle and bar; tubes at their true diameters.", "Gemessene Gelenke, Längen, Räder, Sattel und Lenker; Rohre in wahren Durchmessern."),
        "simplified": text("Two or three sections per body; the carrier is one rail and one leg.", "Zwei oder drei Schnitte je Körper; der Gepäckträger ist eine Schiene und ein Bein."),
        "omitted": text("Headlamp, left carrier rail, strap, fringe, mouth and two of the three vents.", "Scheinwerfer, linke Trägerschiene, Riemen, Pony, Mund und zwei der drei Lüftungsschlitze."),
    },
    "200": {
        "essence": text(
            "A small bold sign: white helmet over two black tail spikes, the eye one black dash, black jacket with a white band, 50 % legs, white shoes, black frame strokes at true width, white wheels in black tyres with one spoke bar.",
            "Ein kleines, kräftiges Zeichen: weißer Helm über zwei schwarzen Stacheln, das Auge ein schwarzer Strich, schwarze Jacke mit weißem Band, Beine in 50 %, weiße Schuhe, schwarze Rahmenstriche in wahrer Breite, weiße Räder in schwarzen Reifen mit einem Speichenstab.",
        ),
        "proportions": text("Measured joints, lengths, wheels, saddle and bar.", "Gemessene Gelenke, Längen, Räder, Sattel und Lenker."),
        "simplified": text("One body per part with two sections; one fork blade, one chainstay and one seatstay.", "Ein Körper je Teil mit zwei Schnitten; eine Gabelscheide, eine Kettenstrebe und eine Sitzstrebe."),
        "omitted": text("Carrier, chainring, soles, cuffs, hem, collar, vents and nose.", "Gepäckträger, Kettenblatt, Sohlen, Bündchen, Saum, Kragen, Lüftungsschlitze und Nase."),
    },
    "500": {
        "essence": text(
            "The sign: a white helmet and face wedge with one black spike, a black trunk and arms, black legs, white shoes, three black frame strokes, a black saddle and bar, two white wheels in black tyres.",
            "Das Zeichen: weißer Helm und Gesichtskeil mit einem schwarzen Stachel, schwarzer Rumpf und Arme, schwarze Beine, weiße Schuhe, drei schwarze Rahmenstriche, schwarzer Sattel und Lenker, zwei weiße Räder in schwarzen Reifen.",
        ),
        "proportions": text("Measured stature, wheelbase and wheel diameter; tubes at their true diameters, never thickened.", "Gemessene Größe, Radstand und Raddurchmesser; Rohre in wahren Durchmessern, nie verdickt."),
        "simplified": text("Head, trunk and per side two arm and two leg bodies and a shoe; seat tube, down tube, head tube, one fork blade, one chainstay, saddle, bar and grips, two wheels of two discs.", "Kopf, Rumpf und je Seite zwei Arm- und zwei Beinkörper und ein Schuh; Sitzrohr, Unterrohr, Steuerrohr, eine Gabelscheide, eine Kettenstrebe, Sattel, Lenker und Griffe, zwei Räder aus zwei Scheiben."),
        "omitted": text("Face, neck, screentone, band, spokes, hubs, pedals and cranks.", "Gesicht, Hals, Rasterfolie, Band, Speichen, Naben, Pedale und Kurbeln."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: boxy lofts for trunk and limbs, black shadow planes proud on the trousers' faces turned ahead and left, a pointed face with inset black eyes under a white helmet shell with three black vent ridges, a tail of six black cones, white band, hem and cuffs, black fists, white shoes on black soles; the bicycle of round black tubes, a saddle wedge, bar and swept grips, cranks, pedal plates, carrier, a white chainring disc and headlamp, wheels as tyre disc, slightly wider white disc, hub and three spoke bars.",
            "Die Zeichnung als Körper: kantige Lofts für Rumpf und Gliedmaßen, schwarze Schattenflächen auf den nach vorn und links gewandten Seiten der Hose, spitzes Gesicht mit eingesetzten schwarzen Augen unter weißer Helmschale mit drei schwarzen Lüftungsrippen, Zopf aus sechs schwarzen Kegeln, weißes Band, Saum und Bündchen, schwarze Fäuste, weiße Schuhe auf schwarzen Sohlen; das Fahrrad aus runden schwarzen Rohren, Sattelkeil, Lenker und geschwungenen Griffen, Kurbeln, Pedalplatten, Gepäckträger, weißer Kettenblattscheibe und Scheinwerfer, Rädern aus Reifenscheibe, etwas breiterer weißer Scheibe, Nabe und drei Speichenstäben.",
        ),
        "proportions": text("The measured joints, lengths, wheels and tube diameters.", "Die gemessenen Gelenke, Längen, Räder und Rohrdurchmesser."),
        "simplified": text("One loft per segment and per tube; wheels are stacked discs.", "Ein Loft je Abschnitt und je Rohr; die Räder sind gestapelte Scheiben."),
        "omitted": text("Fingers, zip, chain, brakes, cables, fenders and tail lamp.", "Finger, Reißverschluss, Kette, Bremsen, Züge, Schutzbleche und Rücklicht."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: boxy lofts with one black shadow plane per leg, helmet shell with one vent ridge, three tail cones, inset eyes, white band, hem and cuffs, black tubes, discs for wheels with three spoke bars, white chainring.", "Die 1:100-Zeichnung als Körper: kantige Lofts mit einer schwarzen Schattenfläche je Bein, Helmschale mit einer Lüftungsrippe, drei Zopfkegel, eingesetzte Augen, weißes Band, Saum und Bündchen, schwarze Rohre, Scheiben als Räder mit drei Speichenstäben, weißes Kettenblatt."),
        "proportions": text("The measured joints, lengths, wheels and tube diameters.", "Die gemessenen Gelenke, Längen, Räder und Rohrdurchmesser."),
        "simplified": text("Two or three sections per loft; slender tubes at their true section.", "Zwei oder drei Schnitte je Loft; schlanke Rohre im wahren Querschnitt."),
        "omitted": text("Headlamp, left carrier rail, strap and mouth.", "Scheinwerfer, linke Trägerschiene, Riemen und Mund."),
    },
    "200": {
        "essence": text("The 1:200 figure as a body: one loft per part, helmet shell over two cones, one eye band, white band, black tubes at true section, wheels of two discs, a hub and one spoke bar.", "Die 1:200-Figur als Körper: ein Loft je Teil, Helmschale über zwei Kegeln, ein Augenband, weißes Band, schwarze Rohre im wahren Querschnitt, Räder aus zwei Scheiben, Nabe und einem Speichenstab."),
        "proportions": text("The measured joints, lengths, wheels and tube diameters.", "Die gemessenen Gelenke, Längen, Räder und Rohrdurchmesser."),
        "simplified": text("Two sections per loft.", "Zwei Schnitte je Loft."),
        "omitted": text("Carrier, chainring, soles, cuffs, hem and collar.", "Gepäckträger, Kettenblatt, Sohlen, Bündchen, Saum und Kragen."),
    },
    "500": {
        "essence": text("The sign as a body: white head and helmet with one black cone, black trunk, arms and legs, white shoes, black tubes, saddle and bar, wheels of a black and a white disc.", "Das Zeichen als Körper: weißer Kopf und Helm mit einem schwarzen Kegel, schwarzer Rumpf, Arme und Beine, weiße Schuhe, schwarze Rohre, Sattel und Lenker, Räder aus schwarzer und weißer Scheibe."),
        "proportions": text("The measured stature, wheelbase and wheels.", "Die gemessene Größe, Radstand und Räder."),
        "simplified": text("Bodies of two sections.", "Körper aus zwei Schnitten."),
        "omitted": text("Face, neck, spokes, hubs, pedals, cranks and every shadow plane.", "Gesicht, Hals, Speichen, Naben, Pedale, Kurbeln und jede Schattenfläche."),
    },
}

SHADED = {"50": ("thigh", "shank", "trousers"), "100": ("thigh", "shank"), "200": (), "500": ()}


def parts(k, lift, scale):
    """📋️ Every body of the scale in grounded rest-pose metres: `(id, bone, swatch, along, sections, exponent, material, shadow plane for the elevation and for the front)`."""
    out = []
    for id, bone, swatch, along, sections, e, material, scales in trunk() + bicycle():
        if scale not in scales.split():
            continue
        sections = thin(sections, scale)
        shade = None
        if along is None:
            shade = tuple(k.along(bone, lift, x)[1] for x in (strip(sections, FRONT_LOCAL, 0.26), strip(sections, LEFT, 0.24)))
            along, sections = k.along(bone, lift, sections)
        out.append((id, bone, "black" if scale == "500" and swatch == "tone-dark" else swatch, along, sections, e, material, shade))
    for sfx, s in SIDES:
        for id, bone, swatch, along, sections, e, material, scales in limbs(s):
            if scale not in scales.split():
                continue
            sections = thin(sections, scale)
            out.append((f"{id}-{sfx}", f"{bone}-{sfx}", "black" if scale == "500" and swatch == "tone-dark" else swatch, along, sections, e, material, (strip(sections, AHEAD, 0.3), strip(sections, LEFT, 0.3)) if along == "y" else None))
    return out


BIKE = ("tube", "fork", "chainstay", "seatstay", "carrier", "bar", "grip", "saddle", "headlamp", "chainring", "pedal", "crank", "rear-", "front-")


def draw(a, scale):
    k = Kit(a.slug)
    world = {}
    for id, bone, swatch, along, sections, e, _, shade in parts(k, a.lift, scale):
        world[id] = sections
        base = id if id.startswith(BIKE) else (id[:-2] if id[-2:] in ("-l", "-r") else id)
        lift = {"reflective": 0.002, "hem": 0.002, "collar": 0.003, "cuff": 0.002}.get(base, 0.001 if id.endswith(("-rim", "-hub")) or "spoke" in id else 0)
        on = world["jacket"] if base in ("reflective", "hem") else world.get(id.split("-")[0] + "-rim") if "spoke" in id else None
        far = "black" if base in ("thigh", "shank") and id.endswith("-l") and scale in ("50", "100") else swatch
        k.flat(a, ("elevation",), id, bone, far, along, sections, e, region=id, dz=lift + (0.001 if "spoke" in id else 0), on=on)
        k.flat(a, ("front", "plan"), id, bone, swatch, along, sections, e, region=id, dz=lift, on=on)
        if base in SHADED[scale] and shade:
            if not id.endswith("-l"):
                k.flat(a, ("elevation",), id + "-shade", bone, "black", along, shade[0], e, region=id, dz=0.001)
            k.flat(a, ("front",), id + "-shade", bone, "black", along, shade[1], e, region=id, dz=0.001)
    head(a, k, scale)
    if scale == "50":
        for sfx, s in SIDES:
            k.flat(a, ("elevation",), f"sleeve-glint-{sfx}", f"arm-{sfx}", "white", "y", ribbon([(0.42, 1.44, 0.167 * s - 0.054), (0.425, 1.32, 0.167 * s - 0.053), (0.43, 1.2, 0.167 * s - 0.05)], 0.006, 0.004), 2, role="texture", dz=0.001)
            k.flat(a, ("front", "plan"), f"sleeve-glint-{sfx}", f"arm-{sfx}", "white", "y", ribbon([(0.482, 1.44, 0.167 * s), (0.481, 1.32, 0.167 * s), (0.474, 1.2, 0.167 * s)], 0.004, 0.006), 2, role="texture", dz=0.001)


def head(a, k, scale):
    ze, zf, zp = 3.074, 3.66, 4.9
    if scale in ("50", "100"):
        a.el("tail", "head", R([(0.06, 0.04), (0.058, 0.096), (0.02, 0.09), (0.01, 0.126), (-0.02, 0.1), (-0.06, 0.142), (-0.07, 0.11), (-0.12, 0.106), (-0.08, 0.085), (-0.04, 0.08), (-0.03, 0.055), (0.0, 0.034)] if scale == "50" else [(0.06, 0.04), (0.058, 0.096), (0.01, 0.13), (-0.02, 0.1), (-0.05, 0.142), (-0.12, 0.106), (-0.05, 0.075), (0.0, 0.034)]), "black", z=ze - 0.002)
        a.el("face", "head", R([(-0.085, -0.068), (-0.068, 0.0), (-0.03, 0.048), (0.02, 0.082), (0.077, 0.087), (0.082, -0.087), (0.043, -0.095), (0.03, -0.095), (-0.005, -0.118), (-0.014, -0.097), (-0.034, -0.099), (-0.04, -0.091), (-0.05, -0.095), (-0.077, -0.087)]), "white", z=ze)
        if scale == "50":
            a.el("iris", "head", R([(0.038, -0.075), (0.031, -0.084), (0.01, -0.084), (0.004, -0.075), (0.01, -0.066), (0.031, -0.066)]), "black", role="texture", z=ze + 0.001)
            a.el("eye-glint", "head", R([(0.033, -0.078), (0.028, -0.082), (0.023, -0.078), (0.028, -0.074)]), "white", role="texture", z=ze + 0.002)
            a.el("lash", "head", KL([(0.035, -0.052), (0.044, -0.075), (0.035, -0.094)], 0.01, peak=0.45), "black", role="texture", z=ze + 0.001)
            a.el("mouth", "head", KL([(-0.04, -0.07), (-0.042, -0.083), (-0.038, -0.094)], 0.005, peak=0.7), "black", role="texture", z=ze + 0.001)
            a.el("strap", "head", KL([(0.058, -0.028), (-0.01, -0.038), (-0.077, -0.058)], 0.008, peak=0.5, head=0.005, tail=0.004), "black", role="texture", z=ze + 0.003)
            a.el("fringe", "head", R([(0.058, -0.1), (0.04, -0.092), (0.056, -0.075), (0.036, -0.062), (0.056, -0.045), (0.04, -0.03), (0.058, -0.02)]), "black", role="texture", z=ze + 0.004)
        else:
            a.el("eye", "head", R([(0.04, -0.056), (0.035, -0.093), (0.008, -0.087), (0.008, -0.07)]), "black", role="texture", z=ze + 0.001)
            a.el("eye-glint", "head", R([(0.033, -0.077), (0.027, -0.083), (0.021, -0.077), (0.027, -0.071)]), "white", role="texture", z=ze + 0.002)
        a.el("helmet", "head", R([(0.056, -0.108), (0.072, -0.125), (0.12, -0.114), (0.162, -0.068), (0.185, 0.0), (0.18, 0.068), (0.147, 0.12), (0.096, 0.14), (0.07, 0.101), (0.054, 0.048)]), "white", z=ze + 0.03)
        for i, vent in enumerate(VENTS[: 3 if scale == "50" else 1]):
            a.el(f"vent-{i + 1}", "head", KL([(vent[0][0] - 0.014 - 0.01 * i, vent[0][1] + 0.058 * i), (vent[1][0] - 0.029 * i, vent[1][1] + 0.068 * i), (vent[2][0] - 0.029 - 0.029 * i, vent[2][1] + 0.068 * i)], 0.014 if scale == "50" else 0.02, peak=0.5), "black", role="texture", z=ze + 0.031)
        a.fr("face", "head", G([(0, 1.505), (0.043, 1.532), (0.069, 1.585, "s"), (0.073, 1.638, "s"), (0.058, 1.686), (-0.058, 1.686), (-0.073, 1.638, "s"), (-0.069, 1.585, "s"), (-0.043, 1.532)]), "white", z=zf)
        for sfx, s in SIDES:
            if scale == "50":
                a.fr(f"lash-{sfx}", "head", K([(s * 0.06, 1.63), (s * 0.036, 1.644), (s * 0.012, 1.631)], 0.01, peak=0.5), "black", role="texture", z=zf + 0.001)
                a.fr(f"iris-{sfx}", "head", E(s * 0.036, 1.62, 0.0125, 0.018), "black", role="texture", z=zf + 0.001)
                a.fr(f"eye-glint-{sfx}", "head", E(s * 0.036 - 0.005, 1.627, 0.005, 0.006), "white", role="texture", z=zf + 0.002)
                a.fr(f"strap-{sfx}", "head", K([(s * 0.075, 1.652), (s * 0.058, 1.57), (s * 0.012, 1.512)], 0.008, peak=0.5, head=0.005, tail=0.004), "black", role="texture", z=zf + 0.003)
            else:
                a.fr(f"eye-{sfx}", "head", P([(s * 0.062, 1.643), (s * 0.012, 1.639), (s * 0.02, 1.606), (s * 0.048, 1.604)]), "black", role="texture", z=zf + 0.001)
                a.fr(f"eye-glint-{sfx}", "head", E(s * 0.036 - 0.006, 1.627, 0.006, 0.006), "white", role="texture", z=zf + 0.002)
        a.fr("nose", "head", P([(0.0, 1.596), (0.009, 1.58), (-0.001, 1.583)]), "black", role="texture", z=zf + 0.001)
        if scale == "50":
            a.fr("mouth", "head", K([(-0.017, 1.553), (0, 1.549), (0.017, 1.554)], 0.005, peak=0.5), "black", role="texture", z=zf + 0.001)
            a.fr("fringe", "head", P([(-0.07, 1.66), (-0.056, 1.64), (-0.04, 1.658), (-0.024, 1.636), (-0.008, 1.658), (0.01, 1.64), (0.026, 1.658), (0.044, 1.638), (0.058, 1.658), (0.07, 1.66), (0.058, 1.672), (-0.058, 1.672)]), "black", role="texture", z=zf + 0.004)
        a.fr("helmet", "head", P([(-0.105, 1.65), (-0.096, 1.706), (-0.068, 1.759), (-0.03, 1.779), (0.03, 1.779), (0.068, 1.759), (0.096, 1.706), (0.105, 1.65), (0.058, 1.662), (0, 1.67), (-0.058, 1.662)]), "white", z=zf + 0.03)
        a.fr("vent-1", "head", P([(-0.007, 1.773), (0.007, 1.773), (0.006, 1.688), (-0.006, 1.688)]), "black", role="texture", z=zf + 0.031)
        if scale == "50":
            for sfx, s in SIDES:
                a.fr(f"vent-{sfx}", "head", P([(s * 0.037, 1.766), (s * 0.05, 1.758), (s * 0.056, 1.683), (s * 0.044, 1.683)]), "black", role="texture", z=zf + 0.031)
    else:
        a.el("tail", "head", R([(0.058, 0.048), (0.03, 0.135), (-0.02, 0.096), (-0.12, 0.11), (-0.04, 0.058)] if scale == "200" else [(0.058, 0.048), (0.02, 0.116), (-0.1, 0.13), (-0.03, 0.048)]), "black", z=ze - 0.002)
        a.el("face", "head", R([(-0.083, -0.068), (-0.048, 0.039), (0.068, 0.077), (0.068, -0.092), (0.0, -0.116)]), "white", z=ze)
        a.el("helmet", "head", R([(0.056, -0.111), (0.125, -0.114), (0.183, -0.01), (0.154, 0.111), (0.096, 0.14), (0.054, 0.058)]), "white", z=ze + 0.03)
        a.fr("face", "head", P([(0, 1.505), (0.068, 1.561), (0.071, 1.677), (-0.071, 1.677), (-0.068, 1.561)]), "white", z=zf)
        a.fr("helmet", "head", P([(-0.105, 1.65), (-0.087, 1.735), (-0.029, 1.779), (0.029, 1.779), (0.087, 1.735), (0.105, 1.65)]), "white", z=zf + 0.03)
        if scale == "200":
            a.el("eye", "head", R([(0.039, -0.048), (0.039, -0.101), (0.012, -0.104), (0.012, -0.048)]), "black", role="texture", z=ze + 0.001)
            a.fr("eye", "head", P([(-0.069, 1.64), (0.069, 1.64), (0.066, 1.611), (-0.066, 1.611)]), "black", role="texture", z=zf + 0.001)
    a.pl("tail", "head", P([(0.41, -0.038), (0.375, -0.026), (0.352, 0.0), (0.375, 0.026), (0.41, 0.038)]), "black", z=zp - 0.002)
    a.pl("face", "head", P([(0.59, -0.064), (0.634, -0.02), (0.647, 0.0), (0.634, 0.02), (0.59, 0.064)]), "white", z=zp)
    a.pl("helmet", "head", P([(0.642, 0.0), (0.623, 0.053), (0.58, 0.092), (0.512, 0.105), (0.445, 0.096), (0.4, 0.058), (0.387, 0.0), (0.4, -0.058), (0.445, -0.096), (0.512, -0.105), (0.58, -0.092), (0.623, -0.053)]), "white", z=zp + 0.03)
    if scale in ("50", "100"):
        a.pl("vent-1", "head", P([(0.608, -0.007), (0.608, 0.007), (0.435, 0.006), (0.435, -0.006)]), "black", role="texture", z=zp + 0.031)
    if scale == "50":
        for sfx, s in SIDES:
            a.pl(f"vent-{sfx}", "head", P([(0.59, s * 0.038), (0.59, s * 0.052), (0.445, s * 0.058), (0.445, s * 0.046)]), "black", role="texture", z=zp + 0.031)


PROUD = {"50": 0.13, "100": 0.15}


def model(m, scale):
    k = Kit(m.slug)
    for id, bone, swatch, along, sections, e, material, shade in parts(k, m.lift, scale):
        base = id if id.startswith(BIKE) else (id[:-2] if id[-2:] in ("-l", "-r") else id)
        k.solid(m, id, bone, swatch, along, sections, e, material=material, role="detail" if base in ("reflective", "hem", "cuff", "sole") or "spoke" in id else "body")
        if base in SHADED[scale] and base in ("thigh", "shank"):
            k.solid(m, id + "-shade", bone, "black", along, corner(sections, PROUD[scale] + 0.04, 0.8), 8, material=material, role="texture")
    m.material = "skin"
    along, face = k.along("head", m.lift, FACE if scale != "500" else [(-0.078, -0.04, 0, 0.048, 0.04), (0.058, -0.005, 0, 0.087, 0.074)])
    k.solid(m, "face", "head", "white", along, face, 2.3)
    m.material = "eps-helmet"
    along, shell = k.along("head", m.lift, HELMET if scale in ("50", "100") else [HELMET[0], HELMET[2], HELMET[3]])
    k.solid(m, "helmet", "head", "white", along, shell, 2.4)
    w = lambda p: k.world("head", m.lift, p)
    m.cap("helmet-tail", "head", "white", w((0.106, 0.087, 0)), w((0.096, 0.141, 0)), 0.048, 0.012)
    m.cap("helmet-peak", "head", "white", w((0.077, -0.087, 0)), w((0.071, -0.125, 0)), 0.029, 0.008)
    if scale in ("50", "100"):
        for i, vent in enumerate(VENTS[: 3 if scale == "50" else 1]):
            m.cap(f"vent-{i + 1}a", "head", "black", w(vent[0]), w(vent[1]), 0.004, 0.009 if scale == "50" else 0.012, role="texture")
            m.cap(f"vent-{i + 1}b", "head", "black", w(vent[1]), w(vent[2]), 0.009 if scale == "50" else 0.012, 0.004, role="texture")
        m.material = "skin"
        m.cap("nose", "head", "white", w((0.0, -0.092, 0)), w((-0.005, -0.118, 0)), 0.012, 0, role="detail")
        for sfx, s in SIDES:
            m.ball(f"iris-{sfx}", "head", "black", w((0.021, -0.089, 0.036 * s)), (0.008, 0.018, 0.0125) if scale == "50" else (0.01, 0.019, 0.021), rot=[("y", -22 * s)], role="detail")
            m.ball(f"eye-glint-{sfx}", "head", "white", w((0.029, -0.096, 0.036 * s - 0.005)), (0.004, 0.006, 0.005) if scale == "50" else (0.005, 0.007, 0.007), role="texture")
            if scale == "50":
                m.cap(f"strap-{sfx}", "head", "black", w((0.058, -0.029, 0.077 * s)), w((-0.077, -0.058, 0.02 * s)), 0.004, 0.003, material="eps-helmet", role="texture")
                m.cap(f"fringe-{sfx}", "head", "black", w((0.06, -0.07, 0.04 * s)), w((0.036, -0.09, 0.03 * s)), 0.014, 0, material="hair", role="texture")
        if scale == "50":
            m.ball("mouth", "head", "black", w((-0.04, -0.087, 0)), (0.007, 0.003, 0.017), role="texture")
    if scale == "200":
        along, band = k.along("head", m.lift, [(0.012, -0.029, 0, 0.075, 0.068), (0.039, -0.029, 0, 0.077, 0.07)])
        k.solid(m, "eye", "head", "black", along, band, 3, material="skin", role="texture")
    m.material = "hair"
    m.ball("hair-nape", "head", "black", w((0.02, 0.058, 0)), (0.048, 0.053, 0.068))
    for i, (tip, r) in enumerate(TAIL[scale]):
        m.cap(f"tail-{i + 1}", "head", "black", w((0.02, 0.068, tip[2] * 0.5)), w(tip), r, 0)
    if scale == "50":
        for sfx, s in SIDES:
            k.solid(m, f"sleeve-glint-{sfx}", f"arm-{sfx}", "white", "y", ribbon([(0.482, 1.44, 0.167 * s), (0.481, 1.32, 0.167 * s), (0.474, 1.2, 0.167 * s)], 0.004, 0.006), 2, material="softshell", role="texture")
