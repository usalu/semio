"""🚲 Goofy cyclist, handcrafted at 1:50, 1:100, 1:200 and 1:500: a cream bobble head under a sunflower helmet with a peak and a cocoa ponytail, a cherry jacket pear, sky shorts, ink hose limbs, cream mittens and sunflower bump shoes on a grass-green hose bicycle with fat ink tyres, cream wheel discs, sunflower hubs and three ink nuts that turn.

Every number is placed by hand in rest-pose metres (ahead, up, left; the rear tyre touches the ground at the origin) or in the frame of the bone; each part is one round body that is the solid and its drawing (`c_kit.py`), so pedalling, standing on the pedals and stepping down move drawing and model alike.

Usage: python3 cyclist.py [50 100 200 500]
"""
import math
import sys

from c_kit import Kit, text

SLUG = "👤️humans/cyclist"
SKIN, HAIR, SHELL, TROUSER, GLOVE, SHOE, HELMET, STEEL, RUBBER, SADDLE = "skin", "hair", "softshell", "stretch-trouser", "leather-glove", "canvas-sneaker", "eps-helmet", "steel", "rubber", "leather-saddle"
SIDES = (("l", 1), ("r", -1))
G = 0.096


def build(scale):
    k = Kit(SLUG, scale, pen=0.04 if scale == 500 else None)
    s = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    pick = lambda *values: values[s]
    arm, leg = pick(0.027, 0.029, 0.033, 0.041), pick(0.03, 0.032, 0.036, 0.045)
    under = {"e": -0.3}
    # bicycle: wheels first, then the hoses of the frame
    tyre = pick((0.35, 0.34, 0.03), (0.35, 0.34, 0.036), (0.352, 0.34, 0.045), (0.356, 0.34, 0.06))
    disc = pick((0.272, 0.264, 0.036), (0.268, 0.26, 0.042), (0.256, 0.248, 0.05), (0.236, 0.226, 0.066))
    for name, bone, x in (("rear", "rear-wheel", 0.0), ("front", "front-wheel", 1.05)):
        k.wheel("tyre-" + name, "frame", "ink", RUBBER, (x, 0.34, 0.0), *tyre)
        k.wheel("disc-" + name, "frame", "cream", STEEL, (x, 0.34, 0.0), *disc)
        if s <= 1:
            nut = pick((0.028, 0.028, 0.045), (0.032, 0.032, 0.05))
            for i in range(3):
                angle = math.radians(90 + 120 * i)
                k.own_bead("nut-%s-%d" % (name, i + 1), bone, "ink", STEEL, (0.165 * math.cos(angle), 0.165 * math.sin(angle), 0.0), nut, role="detail")
        if s <= 2:
            k.wheel("hub-" + name, bone, "sunflower", STEEL, (x, 0.34, 0.0), *pick((0.06, 0.06, 0.05), (0.07, 0.07, 0.056), (0.085, 0.085, 0.064)))
    if s == 0:
        for side, m in SIDES:
            k.rope("chainstay-" + side, "frame", "grass", STEEL, (0.45, 0.3, m * 0.05), (0.0, 0.34, m * 0.05), 0.024)
            k.rope("seatstay-" + side, "frame", "grass", STEEL, (0.31, 0.74, m * 0.05), (0.0, 0.34, m * 0.05), 0.022)
            k.rope("fork-" + side, "frame", "grass", STEEL, (0.885, 0.7, m * 0.045), (1.05, 0.34, m * 0.045), 0.024)
            k.rope("carrier-leg-" + side, "frame", "grass", STEEL, (0.02, 0.73, m * 0.062), (0.0, 0.36, m * 0.062), 0.02)
    else:
        k.rope("chainstay", "frame", "grass", STEEL, (0.45, 0.3, 0.0), (0.0, 0.34, 0.0), pick(0, 0.032, 0.046, 0.058))
        if s == 1:
            k.rope("seatstay", "frame", "grass", STEEL, (0.31, 0.74, 0.0), (0.0, 0.34, 0.0), 0.03)
        k.rope("fork", "frame", "grass", STEEL, (0.885, 0.7, 0.0), (1.05, 0.34, 0.0), pick(0, 0.032, 0.046, 0.058))
    k.rope("seat-tube", "frame", "grass", STEEL, (0.452, 0.3, 0.0), (0.275, 0.86, 0.0), pick(0.032, 0.034, 0.05, 0.06))
    if s <= 2:
        k.bend("down-tube", "frame", "grass", STEEL, [(0.872, 0.74, 0.0, pick(0.034, 0.036, 0.05)), (0.79, 0.585, 0.0, pick(0.034, 0.036, 0.05)), (0.64, 0.43, 0.0, pick(0.034, 0.036, 0.05)), (0.45, 0.31, 0.0, pick(0.034, 0.036, 0.05))])
    else:
        k.rope("down-tube", "frame", "grass", STEEL, (0.872, 0.74, 0.0), (0.45, 0.31, 0.0), 0.06)
    k.rope("head-tube", "frame", "grass", STEEL, (0.885, 0.68, 0.0), (0.865, 1.0, 0.0), pick(0.032, 0.034, 0.05, 0.06))
    bar = pick(0.026, 0.03, 0.04, 0.05)
    k.rope("handlebar", "frame", "ink", RUBBER, (0.845, 1.0, -(0.31 - bar)), (0.845, 1.0, 0.31 - bar), bar)
    k.bead("saddle", "frame", "shade", SADDLE, (0.29, pick(0.9, 0.9, 0.9, 0.895), 0.0), pick((0.15, 0.045, 0.085), (0.15, 0.05, 0.09), (0.155, 0.06, 0.095), (0.17, 0.08, 0.11)), along="x")
    if s <= 1:
        k.bead("carrier", "frame", "sunflower", STEEL, (0.05, 0.745, 0.0), pick((0.17, 0.03, 0.08), (0.17, 0.045, 0.085)), along="x")
        k.bead("headlamp", "frame", "sunflower", STEEL, (0.94, 0.72, 0.0), pick((0.045, 0.045, 0.045), (0.052, 0.052, 0.052)))
        k.wheel("chainring", "crank-r", "sunflower", STEEL, (0.45, 0.3, -0.05), *pick((0.09, 0.09, 0.018), (0.1, 0.1, 0.024)))
    crank = pick(0.022, 0.026, 0.03, 0.04)
    for side, m in SIDES:
        k.own_rope("crank-" + side, "crank-" + side, "ink", STEEL, (0.0, 0.0, m * 0.075), (0.17, 0.0, m * 0.075), crank)
        if s <= 1:
            k.own_bead("pedal-" + side, "pedal-" + side, "shade", RUBBER, (0.0, 0.0, m * 0.125), pick((0.062, 0.024, 0.05), (0.066, 0.034, 0.052)), near={"e": -0.06})
    # rider
    for side, m in SIDES:
        k.noodle("thigh-" + side, "thigh-" + side, "ink", TROUSER, 0.02, 0.4042, leg)
        k.noodle("shank-" + side, "shank-" + side, "ink", TROUSER, 0.0, 0.4231, leg)
        z = m * 0.09
        if s == 0:
            k.egg("shoe-" + side, "foot-" + side, "sunflower", SHOE, "x", [(0.172, G + 0.048, 0.033, 0.042), (0.195, G + 0.06, 0.06, 0.068), (0.255, G + 0.068, 0.068, 0.077), (0.342, G + 0.064, 0.064, 0.081), (0.42, G + 0.056, 0.056, 0.077), (0.474, G + 0.044, 0.044, 0.06), (0.497, G + 0.035, 0.029, 0.038)], cz=z)
        elif s == 1:
            k.egg("shoe-" + side, "foot-" + side, "sunflower", SHOE, "x", [(0.173, G + 0.05, 0.038, 0.048), (0.215, G + 0.068, 0.068, 0.077), (0.33, G + 0.068, 0.068, 0.083), (0.445, G + 0.052, 0.052, 0.072), (0.497, G + 0.037, 0.031, 0.042)], cz=z)
        elif s == 2:
            k.bead("shoe-" + side, "foot-" + side, "sunflower", SHOE, (0.335, G + 0.078, m * 0.096), (0.165, 0.078, 0.088), along="x")
        else:
            k.bead("shoe-" + side, "foot-" + side, "sunflower", SHOE, (0.325, G + 0.1, m * 0.106), (0.165, 0.1, 0.1), along="x")
    if s == 0:
        k.own("shorts", "pelvis", "sky", TROUSER, [(-0.21, 0.0, 0.05, 0.06), (-0.196, 0.0, 0.09, 0.108), (-0.168, 0.0, 0.122, 0.146), (-0.12, 0.0, 0.14, 0.166), (-0.06, 0.0, 0.145, 0.17), (0.0, 0.0, 0.134, 0.156), (0.05, 0.0, 0.108, 0.125), (0.085, 0.0, 0.06, 0.07)], exponent=2.3)
        k.own("jacket", "torso", "cherry", SHELL, [(-0.125, 0.0, 0.044, 0.052), (-0.11, 0.0, 0.082, 0.097), (-0.082, 0.0, 0.114, 0.135), (-0.03, 0.0, 0.131, 0.156), (0.04, 0.0, 0.137, 0.162), (0.106, 0.0, 0.131, 0.154), (0.183, 0.0, 0.118, 0.135), (0.25, 0.0, 0.097, 0.108), (0.31, 0.0, 0.068, 0.075), (0.338, 0.0, 0.04, 0.044)])
        k.own_bead("button-top", "torso", "sunflower", SHELL, (0.11, -0.131, 0.0), (0.03, 0.016, 0.03), role="detail")
        k.own_bead("button-low", "torso", "sunflower", SHELL, (0.01, -0.135, 0.0), (0.03, 0.016, 0.03), role="detail")
    elif s == 1:
        k.own("shorts", "pelvis", "sky", TROUSER, [(-0.21, 0.0, 0.06, 0.072), (-0.175, 0.0, 0.118, 0.142), (-0.08, 0.0, 0.145, 0.17), (0.0, 0.0, 0.134, 0.156), (0.055, 0.0, 0.104, 0.12), (0.085, 0.0, 0.06, 0.07)], exponent=2.3)
        k.own("jacket", "torso", "cherry", SHELL, [(-0.125, 0.0, 0.05, 0.058), (-0.085, 0.0, 0.11, 0.131), (0.02, 0.0, 0.137, 0.162), (0.135, 0.0, 0.127, 0.148), (0.26, 0.0, 0.093, 0.104), (0.338, 0.0, 0.04, 0.044)])
    else:
        k.own_bead("shorts", "pelvis", "sky", TROUSER, (-0.06, 0.0, 0.0), pick(0, 0, (0.155, 0.148, 0.172), (0.17, 0.16, 0.19)))
        k.own_bead("jacket", "torso", "cherry", SHELL, (0.106, 0.0, 0.0), pick(0, 0, (0.232, 0.139, 0.164), (0.242, 0.15, 0.184)))
    for side, m in SIDES:
        k.noodle("arm-" + side, "arm-" + side, "ink", SHELL, 0.0, 0.3188, arm, w0=0.0, w1=m * 0.02, near=under)
        k.noodle("forearm-" + side, "forearm-" + side, "ink", SHELL, 0.0, 0.2512, arm, w0=m * 0.02, w1=m * 0.04)
    if s == 0:
        k.own("head", "head", "cream", SKIN, [(-0.37, 0.0, 0.058, 0.07), (-0.356, 0.0, 0.106, 0.126), (-0.328, 0.0, 0.146, 0.172), (-0.284, 0.0, 0.174, 0.206), (-0.216, 0.0, 0.192, 0.236), (-0.14, 0.0, 0.197, 0.246), (-0.062, 0.0, 0.192, 0.24), (0.006, 0.0, 0.176, 0.218), (0.064, 0.0, 0.148, 0.182), (0.108, 0.0, 0.112, 0.136)])
    elif s == 1:
        k.own("head", "head", "cream", SKIN, [(-0.37, 0.0, 0.068, 0.082), (-0.34, 0.0, 0.132, 0.156), (-0.272, 0.0, 0.178, 0.212), (-0.146, 0.0, 0.197, 0.246), (-0.03, 0.0, 0.186, 0.232), (0.066, 0.0, 0.146, 0.18), (0.108, 0.0, 0.112, 0.136)])
    else:
        k.own_bead("head", "head", "cream", SKIN, (-0.114, 0.0, 0.0), (0.258, 0.197, 0.246))
    top = {"e": 0.02, "f": 0.25, "p": 0.3}
    if s <= 1:
        k.own_bend("ponytail", "head", "shade", HAIR, [(-0.07, 0.19, 0.0, pick(0.04, 0.046)), (-0.13, 0.235, 0.0, pick(0.048, 0.052)), (-0.2, 0.255, 0.0, pick(0.052, 0.056)), (-0.27, 0.25, 0.0, pick(0.046, 0.052)), (-0.32, 0.23, 0.0, pick(0.034, 0.044))])
        k.own("helmet", "head", "sunflower", HELMET, pick([(-0.025, 0.0, 0.202, 0.252), (0.025, 0.0, 0.198, 0.247), (0.085, 0.0, 0.168, 0.208), (0.133, 0.0, 0.12, 0.148), (0.162, 0.0, 0.06, 0.074)], [(-0.025, 0.0, 0.202, 0.252), (0.035, 0.0, 0.194, 0.242), (0.105, 0.0, 0.148, 0.184), (0.162, 0.0, 0.06, 0.074)]), near=top)
        k.own_bead("helmet-rim", "head", "sunflower", HELMET, (-0.025, 0.0, 0.0), pick((0.03, 0.21, 0.26), (0.045, 0.212, 0.262)), near=top)
        k.own_bead("helmet-peak", "head", "sunflower", HELMET, (-0.03, -0.215, 0.0), pick((0.026, 0.055, 0.125), (0.045, 0.06, 0.13)), near=top)
    else:
        k.own_bead("helmet", "head", "sunflower", HELMET, (pick(0, 0, 0.05, 0.036), 0.0, 0.0), pick(0, 0, (0.122, 0.203, 0.253), (0.136, 0.207, 0.257)), near=top)
    if s <= 2:
        eye = pick((0.048, 0.014, 0.025), (0.05, 0.016, 0.03), (0.047, 0.02, 0.041))
        for side, m in SIDES:
            k.own_bead("eye-" + side, "head", "ink", SKIN, (-0.096, pick(-0.181, -0.181, -0.175), m * pick(0.083, 0.086, 0.094)), eye, role="detail")
    k.own_bead("nose", "head", "cherry", SKIN, (-0.172, pick(-0.197, -0.197, -0.197, -0.193), 0.0), pick((0.035, 0.037, 0.041), (0.044, 0.045, 0.047), (0.057, 0.059, 0.061), (0.07, 0.073, 0.076)))
    if s == 0:
        k.own_bend("smile", "head", "ink", SKIN, [(-0.222, -0.156, -0.106, 0.008), (-0.249, -0.17, -0.068, 0.016), (-0.265, -0.183, 0.0, 0.019), (-0.249, -0.17, 0.068, 0.016), (-0.222, -0.156, 0.106, 0.008)], role="detail")
    for side, m in SIDES:
        hand, w = "hand-" + side, m * 0.04
        if s == 0:
            k.noodle("cuff-" + side, hand, "cream", GLOVE, -0.014, 0.01, 0.044, w0=w, w1=w)
            k.own("palm-" + side, hand, "cream", GLOVE, [(0.0, 0.0, 0.033, 0.029), (0.029, 0.0, 0.056, 0.046), (0.072, 0.0, 0.064, 0.052), (0.111, 0.0, 0.054, 0.044), (0.13, 0.0, 0.033, 0.029)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.039, 0.048, w), (0.076, 0.102, w), 0.024)
            for name, v in (("index", 0.044), ("middle", 0.0), ("little", -0.044)):
                k.own_rope(name + "-" + side, hand, "cream", GLOVE, (0.109, v, w), (0.164, v * 1.06, w), 0.025)
        elif s == 1:
            k.own("palm-" + side, hand, "cream", GLOVE, [(-0.01, 0.0, 0.035, 0.033), (0.029, 0.0, 0.06, 0.05), (0.087, 0.0, 0.07, 0.056), (0.145, 0.0, 0.06, 0.048), (0.179, 0.0, 0.033, 0.029)], w=w)
            k.own_rope("thumb-" + side, hand, "cream", GLOVE, (0.039, 0.048, w), (0.072, 0.097, w), 0.033)
        else:
            k.own_bead("palm-" + side, hand, "cream", GLOVE, (pick(0, 0, 0.078, 0.073), 0.0, w), pick(0, 0, (0.097, 0.078, 0.068), (0.112, 0.097, 0.088)))
    k.finish()
    essence = pick(
        text("A beaming bobble-headed cyclist under a sunflower helmet who pedals a grass-green hose bicycle with fat ink tyres and cream wheel discs.", "Eine strahlende Radfahrerin mit Wackelkopf unter gelbem Helm, die ein grasgrünes Schlauchfahrrad mit dicken Tuschereifen und cremefarbenen Radscheiben tritt."),
        text("The toy cyclist: bobble head, helmet with rim and peak, ponytail, jacket, shorts and mittens on a green bicycle with carrier, lamp and nuts that turn.", "Die Spielzeug-Radfahrerin: Wackelkopf, Helm mit Rand und Schirm, Pferdeschwanz, Jacke, Shorts und Fäustlinge auf grünem Fahrrad mit Gepäckträger, Lampe und drehenden Muttern."),
        text("The pictogram cyclist: a helmeted head on a cherry ball and a sky ball over two big cream wheels in ink rings, joined by green hoses.", "Die Piktogramm-Radfahrerin: ein behelmter Kopf auf roter und blauer Kugel über zwei großen cremefarbenen Rädern in Tuscheringen, durch grüne Schläuche verbunden."),
        text("Confetti: two cream dots in ink rings, a green hose triangle, a cherry ball, a sky ball and a head ball with a sunflower top.", "Konfetti: zwei cremefarbene Punkte in Tuscheringen, ein grünes Schlauchdreieck, eine rote Kugel, eine blaue Kugel und eine Kopfkugel mit gelber Haube."))
    proportions = pick(
        text("Head 0.51 m long on the head bone, 0.49 m wide and 0.39 m deep, with the helmet 1.76 m high (realistic 1.78 m); jacket 0.32 m, shorts 0.34 m wide. Wheel base 1.05 m, wheel radius 0.34 m, bottom bracket, saddle at 0.9 m and the 0.62 m handlebar at 1.0 m are the bicycle's own; the tyres are 0.70 m long ovals 0.06 m fat, the frame tubes are 0.05 to 0.07 m hoses.", "Kopf 0,51 m lang am Kopfknochen, 0,49 m breit und 0,39 m tief, mit Helm 1,76 m hoch (realistisch 1,78 m); Jacke 0,32 m, Shorts 0,34 m breit. Radstand 1,05 m, Radradius 0,34 m, Tretlager, Sattel auf 0,9 m und der 0,62 m breite Lenker auf 1,0 m sind die des Fahrrads; die Reifen sind 0,70 m lange, 0,06 m dicke Ovale, die Rahmenrohre sind Schläuche von 0,05 bis 0,07 m."),
        text("Head as at 1:50; eyes 0.06 m wide, nose 0.09 m, helmet rim 0.09 m, tyres 0.07 m fat, hubs 0.14 m, nuts 0.064 m, lamp 0.1 m, tubes 0.06 to 0.07 m.", "Kopf wie bei 1:50; Augen 0,06 m breit, Nase 0,09 m, Helmrand 0,09 m, Reifen 0,07 m dick, Naben 0,14 m, Muttern 0,064 m, Lampe 0,1 m, Rohre 0,06 bis 0,07 m."),
        text("Head as at 1:50; nose swollen to 0.12 m, eye dots 0.08 m, hoses 1.2 times, hands 0.15 m balls, shoes 0.33 m, tyres 0.09 m fat with a 0.1 m ink ring, hubs 0.17 m, tubes 0.1 m, handlebar 0.08 m.", "Kopf wie bei 1:50; Nase auf 0,12 m geschwollen, Augenpunkte 0,08 m, Schläuche 1,2-fach, Hände 0,15-m-Kugeln, Schuhe 0,33 m, Reifen 0,09 m dick mit 0,1-m-Tuschering, Naben 0,17 m, Rohre 0,1 m, Lenker 0,08 m."),
        text("Head as at 1:50; nose swollen to 0.15 m (twice), hoses 1.5 times, hands and shoes 0.2 m balls, tyres 0.12 m fat with a 0.12 m ink ring round a 0.46 m cream disc, tubes 0.12 m.", "Kopf wie bei 1:50; Nase auf 0,15 m geschwollen (doppelt), Schläuche 1,5-fach, Hände und Schuhe 0,2-m-Kugeln, Reifen 0,12 m dick mit 0,12-m-Tuschering um eine 0,46-m-Cremescheibe, Rohre 0,12 m."),
    )
    simplified = pick(
        text("Jacket and trousers became a cherry pear on the torso and sky shorts on the pelvis with two buttons; legs and sleeves are ink hoses; the glove is cuff, palm, thumb and three finger bumps; the helmet is a dome with a rolled rim and a peak. The bicycle is hoses: head tube, two fork legs, the swooping down tube, seat tube, two chain stays and two seat stays; spokes and rim became a cream disc in the ink tyre (both on the frame, so the oval stays on the ground), hub and three nuts turn on the wheel bones; cranks are ink hoses with a sunflower chainring, pedals cocoa pads; the carrier is a sunflower pad on two legs.", "Jacke und Hose wurden zu einer roten Birne am Rumpf und blauen Shorts am Becken mit zwei Knöpfen; Beine und Ärmel sind Tuscheschläuche; der Handschuh ist Manschette, Handfläche, Daumen und drei Fingerhöcker; der Helm ist eine Kuppel mit Rollrand und Schirm. Das Fahrrad besteht aus Schläuchen: Steuerrohr, zwei Gabelbeine, das geschwungene Unterrohr, Sitzrohr, zwei Ketten- und zwei Sitzstreben; Speichen und Felge wurden zur Cremescheibe im Tuschereifen (beide am Rahmen, das Oval bleibt so am Boden), Nabe und drei Muttern drehen an den Radknochen; Kurbeln sind Tuscheschläuche mit gelbem Kettenblatt, Pedale Kakaopolster; der Gepäckträger ist ein gelbes Polster auf zwei Beinen."),
        text("Fingers and cuff merged into a mitten with a thumb; fork legs, chain stays and seat stays merged into one hose each; the carrier legs merged into the seat stay; fewer sections on head, helmet, jacket, shorts and shoes.", "Finger und Manschette sind zum Fäustling mit Daumen verschmolzen; Gabelbeine, Ketten- und Sitzstreben zu je einem Schlauch; die Trägerbeine zur Sitzstrebe; weniger Schnitte an Kopf, Helm, Jacke, Shorts und Schuhen."),
        text("Mitten and thumb merged into one ball per hand; head, helmet, jacket and shorts are balls; the seat stay merged into the seat tube, the nuts into the hubs, the pedals into the cranks.", "Fäustling und Daumen sind zu einer Kugel je Hand verschmolzen; Kopf, Helm, Jacke und Shorts sind Kugeln; die Sitzstrebe ist im Sitzrohr, die Muttern sind in den Naben, die Pedale in den Kurbeln aufgegangen."),
        text("The hubs merged into the cream discs; the down tube is straight.", "Die Naben sind in den Cremescheiben aufgegangen; das Unterrohr ist gerade."))
    omitted = pick(
        text("Neck, ears, helmet vents and straps, seams, chain, sprocket, brakes, cables, mudguards, bell, tail lamp, reflectors, the carrier bars, valve and tread, and every hatch.", "Hals, Ohren, Helmschlitze und Riemen, Nähte, Kette, Ritzel, Bremsen, Kabel, Schutzbleche, Klingel, Rücklicht, Reflektoren, die Trägerstäbe, Ventil und Profil und jede Schraffur."),
        text("As at 1:50, and the smile, the buttons, the cuffs and the fingers.", "Wie bei 1:50, dazu Lächeln, Knöpfe, Manschetten und Finger."),
        text("As at 1:100, and the thumbs, the ponytail, the helmet rim and peak, the carrier, the lamp and the chainring.", "Wie bei 1:100, dazu Daumen, Pferdeschwanz, Helmrand und -schirm, Gepäckträger, Lampe und Kettenblatt."),
        text("As at 1:200, and the eyes.", "Wie bei 1:200, dazu die Augen."))
    notes = text("Drawn by hand as a rubber-hose character on the cyclist's own rig, one figure for drawing and body at each of the four scales: every part is one round body in space whose projections are the three views, so the legs follow the pedals, cranks, hubs and nuts turn and the rider stands up and steps down in drawing and model alike.", "Von Hand als Gummischlauch-Figur auf dem Rig der Radfahrerin gezeichnet, je Maßstab eine Figur für Zeichnung und Körper: jedes Teil ist ein runder Körper im Raum, dessen Projektionen die drei Ansichten sind, sodass in Zeichnung und Modell gleich die Beine den Pedalen folgen, Kurbeln, Naben und Muttern drehen und die Fahrerin aufsteht und absteigt.")
    decisions = {"essence": essence, "proportions": proportions, "simplified": simplified, "omitted": omitted}
    k.write(decisions, decisions, notes)


for value in sys.argv[1:] or ("50", "100", "200", "500"):
    build(int(value))
