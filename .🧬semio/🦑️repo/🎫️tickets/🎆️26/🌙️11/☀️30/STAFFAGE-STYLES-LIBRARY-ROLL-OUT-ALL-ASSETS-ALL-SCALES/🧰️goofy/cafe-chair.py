"""🪑 Goofy café chair at 1:100, 1:200 and 1:500: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 cafe-chair.py [100 200 500]
"""
import sys

from board import Figure, text

SLUG = "🛋️furniture/cafe-chair"
WOOD, STEEL = "beech-timber", "steel-tube"
SIDES = (("l", 1), ("r", -1))


def toy():
    f = Figure(SLUG, 100, pen=0.08)
    for s, m in SIDES:
        f.pill("leg-rear-" + s, "leg-rear", "sunflower", WOOD, (0.008, 0.03, m * 0.16), (0.06, 0.44, m * 0.172), 0.03, 0.042)
        f.pill("leg-front-" + s, "leg-front", "sunflower", WOOD, (0.448, 0.03, m * 0.168), (0.433, 0.44, m * 0.178), 0.03, 0.042)
        f.pill("post-" + s, "back", "sunflower", WOOD, (0.06, 0.46, m * 0.172), (0.022, 0.76, m * 0.158), 0.036, 0.03)
        f.pill("stretcher-" + s, "stretcher", "shade", STEEL, (0.03, 0.165, m * 0.164), (0.44, 0.165, m * 0.171), 0.026)
    f.stack("cushion", "seat", "cherry", WOOD, "y", [(0.415, 0.252, 0.15, 0.14), (0.435, 0.252, 0.215, 0.205), (0.476, 0.252, 0.234, 0.2225), (0.52, 0.252, 0.215, 0.205), (0.538, 0.252, 0.15, 0.14)], exponent=3)
    f.blob("e", "cushion", "seat", "cherry", [(0.018, 0.476), (0.06, 0.53), (0.25, 0.54), (0.44, 0.53), (0.486, 0.476), (0.44, 0.422), (0.25, 0.413), (0.06, 0.422)])
    f.cap("f", "cushion", "seat", "cherry", (-0.16, 0.476), (0.16, 0.476), 0.0625)
    f.blob("p", "cushion", "seat", "cherry", [(0.018, 0.0), (0.05, 0.18), (0.25, 0.2225), (0.45, 0.18), (0.486, 0.0), (0.45, -0.18), (0.25, -0.2225), (0.05, -0.18)], k=0.2)
    f.ball("cushion-tuft", "seat", "sunflower", WOOD, (0.262, 0.536, 0), (0.038, 0.016, 0.038), role="detail")
    f.ell("p", "cushion-tuft", "seat", "sunflower", 0.262, 0.0, 0.038, 0.038, role="detail")
    lean, face = (-0.136, 0.991, 0.0), (0.991, 0.136, 0.0)
    f.ball("pad", "back", "cherry", WOOD, (0.019, 0.724, 0), (0.162, 0.046, 0.212), axes=(lean, face))
    f.cap("e", "pad", "back", "cherry", (0.035, 0.609), (0.003, 0.839), 0.046)
    f.ell("f", "pad", "back", "cherry", 0.0, 0.724, 0.212, 0.161)
    f.cap("p", "pad", "back", "cherry", (0.019, -0.166), (0.019, 0.166), 0.046)
    f.ball("pad-tuft", "back", "sunflower", WOOD, (0.06, 0.73, 0), (0.036, 0.018, 0.036), role="detail", axes=(lean, face))
    f.ell("f", "pad-tuft", "back", "sunflower", 0.0, 0.73, 0.036, 0.036, role="detail")
    f.paint("e", "stretcher-r", "leg-rear-r", "leg-front-r", "post-r", "cushion", "pad")
    f.paint("f", "leg-rear-l", "leg-rear-r", "stretcher-l", "stretcher-r", "post-l", "post-r", "pad", "pad-tuft", "leg-front-l", "leg-front-r", "cushion")
    f.paint("p", "leg-rear-l", "leg-rear-r", "leg-front-l", "leg-front-r", "stretcher-l", "stretcher-r", "post-l", "post-r", "cushion", "cushion-tuft", "pad")
    f.write({
        "essence": text("The toy chair: a red pillow on four yellow sausages with a red balloon to lean on.", "Der Spielzeugstuhl: ein rotes Kissen auf vier gelben Würsten mit einem roten Ballon zum Anlehnen."),
        "proportions": text("Seat height 0.47 m, depth 0.47 m, width 0.445 m, height 0.88 m as at 1:50; the chair is a small figure here and is drawn with the 0.2 mm contour (pen 0.08); legs 0.06 to 0.084 m, stretchers 0.052 m, tuft buttons 0.075 m.", "Sitzhöhe 0,47 m, Tiefe 0,47 m, Breite 0,445 m, Höhe 0,88 m wie bei 1:50; der Stuhl ist hier eine kleine Figur und wird mit der 0,2-mm-Kontur gezeichnet (Stift 0,08); Beine 0,06 bis 0,084 m, Stege 0,052 m, Polsterknöpfe 0,075 m."),
        "simplified": text("The cushion outline has eight points instead of twelve; legs, posts and stretchers are capsules; the back is one tilted pad.", "Der Kissenumriss hat acht statt zwölf Punkte; Beine, Pfosten und Stege sind Kapseln; die Lehne ist ein geneigtes Polster."),
        "omitted": text("Seat frame, back slats, glides, joints and the wood grain.", "Sitzrahmen, Lehnensprossen, Gleiter, Verbindungen und die Holzmaserung.")}, {
        "essence": text("A pillow on four sausages with a balloon to lean on, round from every side.", "Ein Kissen auf vier Würsten mit einem Ballon zum Anlehnen, von jeder Seite rund."),
        "proportions": text("Cushion 0.47 m by 0.445 m and 0.125 m thick, balloon 0.42 m by 0.32 m and 0.09 m thick, legs 0.06 to 0.084 m, stretchers 0.052 m.", "Kissen 0,47 m mal 0,445 m und 0,125 m dick, Ballon 0,42 m mal 0,32 m und 0,09 m dick, Beine 0,06 bis 0,084 m, Stege 0,052 m."),
        "simplified": text("The cushion is a stack of five rounded squares instead of seven; legs, posts and stretchers are eight capsules; the back is one ellipsoid; two tuft buttons.", "Das Kissen ist ein Stapel aus fünf statt sieben gerundeten Quadraten; Beine, Pfosten und Stege sind acht Kapseln; die Lehne ist ein Ellipsoid; zwei Polsterknöpfe."),
        "omitted": text("Seat frame, back slats, glides and joints.", "Sitzrahmen, Lehnensprossen, Gleiter und Verbindungen.")})


def pictogram():
    f = Figure(SLUG, 200, pen=0.06)
    for s, m in SIDES:
        f.pill("leg-rear-" + s, "leg-rear", "sunflower", WOOD, (0.02, 0.045, m * 0.16), (0.065, 0.42, m * 0.17), 0.045)
        f.pill("leg-front-" + s, "leg-front", "sunflower", WOOD, (0.435, 0.045, m * 0.165), (0.425, 0.42, m * 0.172), 0.045)
    f.orb("cushion", "seat", "cherry", WOOD, (0.245, 0.476, 0), (0.238, 0.075, 0.2225))
    f.orb("pad", "back", "cherry", WOOD, (0.035, 0.69, 0), (0.055, 0.192, 0.212))
    f.paint("e", "leg-rear-r", "leg-front-r", "cushion", "pad")
    f.paint("f", "leg-rear-l", "leg-rear-r", "pad", "leg-front-l", "leg-front-r", "cushion")
    f.paint("p", "leg-rear-l", "leg-rear-r", "leg-front-l", "leg-front-r", "cushion", "pad")
    f.write({
        "essence": text("The chair pictogram: a red lens on four yellow stubs with a red balloon behind.", "Das Stuhl-Piktogramm: eine rote Linse auf vier gelben Stummeln mit einem roten Ballon dahinter."),
        "proportions": text("Seat height 0.47 m, depth, width and the 0.88 m height stay; the chair is a small figure and is drawn with the 0.15 mm contour (pen 0.06); the legs are 0.09 m thick instead of 0.06 to 0.08 m; the balloon reaches down to the pillow.", "Sitzhöhe 0,47 m, Tiefe, Breite und die Höhe von 0,88 m bleiben; der Stuhl ist eine kleine Figur und wird mit der 0,15-mm-Kontur gezeichnet (Stift 0,06); die Beine sind 0,09 m dick statt 0,06 bis 0,08 m; der Ballon reicht bis zum Kissen hinab."),
        "simplified": text("The back posts are merged into the balloon; pillow and balloon are ellipses in every view; each leg is one capsule.", "Die Lehnenpfosten sind im Ballon aufgegangen; Kissen und Ballon sind in jeder Ansicht Ellipsen; jedes Bein ist eine Kapsel."),
        "omitted": text("Stretchers, tuft buttons, posts and everything below 0.06 m.", "Stege, Polsterknöpfe, Pfosten und alles unter 0,06 m.")}, {
        "essence": text("Two ellipsoids on four capsules.", "Zwei Ellipsoide auf vier Kapseln."),
        "proportions": text("Pillow 0.48 m by 0.445 m and 0.15 m thick, balloon 0.42 m by 0.38 m and 0.11 m thick, upright; legs 0.09 m thick.", "Kissen 0,48 m mal 0,445 m und 0,15 m dick, Ballon 0,42 m mal 0,38 m und 0,11 m dick, aufrecht; Beine 0,09 m dick."),
        "simplified": text("The pillow is one ellipsoid instead of a stack, the balloon stands upright and takes the place of the posts.", "Das Kissen ist ein Ellipsoid statt eines Stapels, der Ballon steht aufrecht und ersetzt die Pfosten."),
        "omitted": text("Stretchers, tuft buttons and posts.", "Stege, Polsterknöpfe und Pfosten.")})


def confetti():
    f = Figure(SLUG, 500, pen=0.04)
    for s, m in SIDES:
        f.pill("leg-rear-" + s, "leg-rear", "sunflower", WOOD, (0.035, 0.055, m * 0.16), (0.065, 0.4, m * 0.165), 0.055)
        f.pill("leg-front-" + s, "leg-front", "sunflower", WOOD, (0.42, 0.055, m * 0.16), (0.415, 0.4, m * 0.165), 0.055)
    f.orb("cushion", "seat", "cherry", WOOD, (0.24, 0.478, 0), (0.238, 0.085, 0.222))
    f.orb("pad", "back", "cherry", WOOD, (0.04, 0.715, 0), (0.065, 0.168, 0.212))
    f.paint("e", "leg-rear-r", "leg-front-r", "cushion", "pad")
    f.paint("f", "leg-rear-l", "leg-rear-r", "pad", "leg-front-l", "leg-front-r", "cushion")
    f.paint("p", "leg-rear-l", "leg-rear-r", "leg-front-l", "leg-front-r", "cushion", "pad")
    f.write({
        "essence": text("Two red dots on yellow stubs: a chair at the size of a full stop.", "Zwei rote Tupfer auf gelben Stummeln: ein Stuhl in der Größe eines Satzpunkts."),
        "proportions": text("Height 0.88 m, seat height 0.48 m, depth and width stay; the chair is a small figure and is drawn with the 0.1 mm contour (pen 0.04); the legs are 0.11 m thick (twice their 1:50 foot, 0.22 mm on paper) and the pillow 0.17 m.", "Höhe 0,88 m, Sitzhöhe 0,48 m, Tiefe und Breite bleiben; der Stuhl ist eine kleine Figur und wird mit der 0,1-mm-Kontur gezeichnet (Stift 0,04); die Beine sind 0,11 m dick (das Doppelte ihres 1:50-Fußes, 0,22 mm auf dem Papier) und das Kissen 0,17 m."),
        "simplified": text("Pillow and balloon are ellipses, each leg one capsule; in the side view the legs of one pair lie behind each other.", "Kissen und Ballon sind Ellipsen, jedes Bein eine Kapsel; in der Seitenansicht liegen die Beine eines Paars hintereinander."),
        "omitted": text("Stretchers, posts, tuft buttons, the lean of the back.", "Stege, Pfosten, Polsterknöpfe, die Neigung der Lehne.")}, {
        "essence": text("Two fat ellipsoids on four stubby capsules.", "Zwei dicke Ellipsoide auf vier stummeligen Kapseln."),
        "proportions": text("Pillow 0.48 m by 0.44 m and 0.17 m thick, balloon 0.42 m by 0.34 m and 0.13 m thick, legs 0.11 m thick.", "Kissen 0,48 m mal 0,44 m und 0,17 m dick, Ballon 0,42 m mal 0,34 m und 0,13 m dick, Beine 0,11 m dick."),
        "simplified": text("Six solids: four leg capsules, pillow, balloon.", "Sechs Körper: vier Beinkapseln, Kissen, Ballon."),
        "omitted": text("Stretchers, posts and tuft buttons.", "Stege, Pfosten und Polsterknöpfe.")})


SCALES = {"100": toy, "200": pictogram, "500": confetti}
for scale in sys.argv[1:] or SCALES:
    SCALES[scale]()
