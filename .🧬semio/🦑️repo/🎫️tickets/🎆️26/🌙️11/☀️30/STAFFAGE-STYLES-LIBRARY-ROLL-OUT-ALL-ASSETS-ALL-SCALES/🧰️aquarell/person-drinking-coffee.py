"""🎨 A short-haired commuter warms her hands on a paper cup."""
from brush_page import paint

PALETTE = {
    "coat": ("wool-jacket", "alizarin-pale", .81),
    "rose": ("wool-jacket", "alizarin", .5),
    "pants": ("corduroy", "yellow-ochre-pale", .84),
    "foot": ("suede-sneaker", "neutral-tint-pale", .74),
    "flesh": ("skin", "burnt-sienna-pale", .82),
    "black": ("hair", "sepia", .36),
    "cup": ("paper-cup", "paper", .95),
    "sleeve": ("cardboard-sleeve", "burnt-sienna-pale", .80),
    "brew": ("coffee", "sepia", .33),
}


def scale50(p):
    p.brush("jacket", "torso", "coat", 5, (19, 30), (-182, 0, 105, 143), (-106, 1, 118, 153), (5, -4, 115, 148), (103, -14, 116, 158), (193, -11, 108, 159), (245, -4, 84, 135))
    p.brush("cuff-hem", "lumbar", "coat", 4.8, (12, 13), (-73, 5, 109, 145), (-39, 2, 114, 148), (-16, 1, 111, 145))
    p.brush("collar", "torso", "coat", 5.3, (13, 18), (188, 27, 73, 109), (223, 22, 82, 112), (249, 11, 65, 91))
    p.brush("rose-flank", "torso", "rose", 5.6, (20, 27), (-145, 51, 35, 46), (-47, 64, 43, 53), (65, 61, 44, 55), (149, 47, 37, 48), off=-76, glaze=True)
    p.brush("face", "head", "flesh", 6.7, (16, 18), (-62, -31, 47, 43), (-19, -23, 80, 68), (41, -20, 96, 76), (93, -4, 85, 74), (121, 1, 68, 61))
    p.brush("neck", "neck", "flesh", 6, (16, 16), (-29, 1, 49, 52), (42, 2, 50, 53), (86, -2, 49, 52))
    p.brush("pixie-cut", "head", "black", 7.1, (12, 15), (18, 55, 33, 48), (66, 33, 65, 73), (107, 12, 89, 80), (140, 5, 62, 60))
    p.brush("trouser-seat", "pelvis", "pants", 4, (22, 27), (-70, 5, 105, 136), (2, 1, 112, 148), (69, 0, 101, 135))
    p.pair("cord-thigh", "thigh", "pants", 2, (24, 23), (4, 0, 93, 82), (98, 3, 95, 84), (242, 4, 80, 69), (396, 3, 63, 56))
    p.pair("cord-shin", "shank", "pants", 2.2, (19, 22), (-2, 0, 62, 56), (92, -12, 70, 60), (213, -14, 58, 51), (387, 1, 44, 44))
    p.pair("suede-heel", "foot", "foot", 2.4, (11, 12), (-9, -65, 38, 38), (54, -33, 45, 47), (139, 9, 33, 48))
    p.pair("toe-cap", "toe", "foot", 2.5, (12, 14), (-33, 31, 31, 49), (7, 28, 28, 48), (52, 22, 20, 36))
    p.pair("upper-sleeve", "arm", "coat", 3, (27, 23), (2, 0, 62, 57), (68, 1, 67, 61), (166, 2, 55, 51), (301, 0, 46, 43))
    p.pair("forearm", "forearm", "coat", 3.2, (18, 17), (2, 0, 47, 44), (68, 5, 51, 48), (161, 2, 42, 39), (235, 0, 35, 34))
    p.pair("fingers", "hand", "flesh", 6.1, (14, 24), (0, 1, 31, 28), (49, 6, 40, 33), (99, 8, 35, 30), (139, 2, 24, 23))
    p.brush("paper-wall", "cup", "cup", 7.5, (2, 2), (1, 0, 27, 27), (14, 0, 29, 30), (83, 1, 39, 39), (110, 0, 42, 42))
    p.brush("sienna-sleeve", "cup", "sleeve", 7.8, (2, 3), (22, 0, 31, 32), (51, 0, 35, 35), (74, 0, 38, 38), glaze=True)
    p.brush("coffee-surface", "cup", "brew", 8, (1, 1), (106, 0, 39, 39), (108, 0, 40, 40))
    p.pencil_mm("jacket-opening","torso",[(218,-75,-56),(145,-111,-35),(20,-119,-19)])
    p.pencil_mm("sleeve-mark","cup",[(35,27,-16),(49,31,-12),(64,33,-11)])
    p.pencil_mm("fringe","head",[(84,-71,-44),(94,-56,-61),(103,-24,-77)])


def scale100(p):
    p.brush("short-coat", "torso", "coat", 5, (31, 41), (-205, 3, 111, 146), (-92, 1, 119, 154), (57, -7, 119, 153), (189, -11, 111, 160), (232, -4, 90, 139))
    p.brush("collar", "torso", "coat", 5.3, (24, 26), (197, 26, 81, 112), (238, 15, 73, 101))
    p.brush("pink-wash", "torso", "rose", 5.6, (32, 40), (-131, 50, 43, 52), (-11, 64, 48, 59), (131, 49, 42, 54), off=-75, glaze=True)
    p.brush("face-throat", "head", "flesh", 6.7, (32, 28), (-119, 0, 50, 53), (-32, -20, 82, 69), (66, -12, 94, 77), (109, 0, 74, 67))
    p.brush("hair", "head", "black", 7.1, (17, 24), (46, 46, 49, 64), (98, 16, 87, 80), (126, 6, 76, 67))
    p.brush("seat", "pelvis", "pants", 4, (34, 35), (-56, 5, 111, 142), (55, 0, 105, 138))
    p.pair("thigh", "thigh", "pants", 2, (37, 35), (17, 0, 97, 84), (162, 2, 91, 78), (380, 4, 66, 59))
    p.pair("shin", "shank", "pants", 2.2, (29, 34), (10, 0, 65, 58), (132, -12, 71, 61), (371, 0, 48, 46))
    p.pair("heel", "foot", "foot", 2.4, (17, 17), (-5, -63, 41, 40), (65, -27, 46, 47), (130, 7, 36, 49))
    p.pair("toe", "toe", "foot", 2.5, (18, 19), (-30, 32, 32, 50), (44, 24, 24, 42))
    p.pair("upper", "arm", "coat", 3, (41, 34), (17, 0, 65, 60), (115, 1, 61, 55), (285, 0, 50, 46))
    p.pair("cuff", "forearm", "coat", 3.2, (27, 27), (12, 0, 50, 46), (94, 4, 51, 48), (222, 0, 38, 36))
    p.pair("hand", "hand", "flesh", 6.1, (22, 31), (9, 0, 34, 32), (76, 5, 41, 35), (129, 4, 28, 24))
    p.brush("cup", "cup", "cup", 7.5, (3, 3), (3, 0, 28, 28), (79, 0, 39, 39), (108, 0, 43, 43))
    p.brush("cup-sleeve", "cup", "sleeve", 7.8, (5, 6), (23, 0, 32, 32), (71, 0, 39, 38), glaze=True)
    p.brush("dark-coffee", "cup", "brew", 8, (2, 2), (103, 0, 41, 41), (108, 0, 41, 41))
    p.pencil_mm("cup-seam","cup",[(25,27,-16),(67,32,-21),(94,34,-23)])


def scale200(p):
    p.brush("wool-mass", "torso", "coat", 5, (46, 57), (-246, 5, 111, 149), (-90, 1, 122, 157), (84, -8, 121, 161), (217, -5, 96, 145))
    p.brush("crimson-drop", "torso", "rose", 5.5, (53, 66), (-114, 49, 48, 56), (105, 51, 49, 61), off=-71, glaze=True)
    p.brush("head", "head", "flesh", 6.7, (47, 39), (-106, -4, 55, 57), (8, -17, 90, 74), (79, -5, 87, 75))
    p.brush("hair", "head", "black", 7.1, (26, 38), (65, 30, 67, 72), (111, 7, 86, 78))
    p.pair("thighs", "thigh", "pants", 2, (53, 51), (28, 0, 99, 86), (360, 3, 69, 62))
    p.pair("shins", "shank", "pants", 2.2, (43, 49), (22, -2, 69, 60), (140, -11, 70, 61), (350, 0, 52, 49))
    p.pair("shoes", "foot", "foot", 2.4, (28, 27), (1, -60, 44, 43), (87, -17, 44, 50), (183, 28, 26, 46))
    p.pair("sleeves", "arm", "coat", 3, (54, 51), (30, 0, 68, 62), (264, 0, 53, 49))
    p.pair("warming-hands", "forearm", "coat", 3.2, (42, 56), (25, 1, 53, 49), (209, 1, 41, 39), (348, 6, 38, 33))
    p.brush("cup", "cup", "sleeve", 7.5, (7, 8), (6, 0, 30, 30), (103, 0, 44, 44))
    p.brush("rim", "cup", "cup", 7.9, (5, 5), (95, 0, 45, 45), (107, 0, 45, 45))


def scale500(p):
    p.brush("figure", "torso", "coat", 5, (77, 77), (-229, 5, 116, 151), (56, -5, 124, 162), (199, -4, 104, 149))
    p.brush("pooled-rose", "torso", "rose", 5.6, (78, 87), (-120, 42, 54, 60), (73, 47, 54, 65), off=-67, glaze=True)
    p.brush("dark-crown", "head", "black", 7, (68, 66), (-83, -12, 64, 62), (29, -9, 94, 79), (88, 2, 90, 79))
    p.pair("upper-legs", "thigh", "pants", 2, (78, 78), (44, 0, 101, 88), (338, 3, 74, 65))
    p.pair("lower-legs", "shank", "pants", 2.2, (63, 74), (43, -6, 72, 63), (327, 0, 56, 52))
    p.pair("shoes", "foot", "foot", 2.4, (34, 39), (14, -48, 44, 46), (184, 34, 30, 49))
    p.pair("arms", "arm", "coat", 3, (72, 75), (46, 0, 69, 63), (242, 0, 57, 51))
    p.pair("wrists", "forearm", "coat", 3.2, (61, 79), (41, 1, 56, 51), (325, 4, 43, 37))
    p.brush("cup-dab", "cup", "cup", 7.5, (12, 15), (12, 0, 33, 33), (94, 1, 47, 47))


paint("person-drinking-coffee", PALETTE, "toe-l",
      ["A hand-painted cold-morning coffee break in rose, ochre and sepia.","Handgemalte Kaffeepause an einem kalten Morgen in Rosa, Ocker und Sepia."],
      ["The commuter is 1.72 m tall and cups a 112 mm paper vessel.","Die Pendlerin ist 1,72 m gross und hält einen 112 mm hohen Papierbecher."], [
    (50, scale50, [[[-176,-3],[26,1],[251,-4],[165,-29],[-119,-22]],[[-203,-4],[13,1],[193,-6],[112,-29],[-138,-24]],[[20,-114],[148,-179],[272,-142],[193,-66],[55,-76]]],
     ["Dark coffee sits below a white rim against a rose jacket.","Dunkler Kaffee sitzt unter einem weissen Rand vor der rosa Jacke."],
     ["The folds pool at one flank; suede heels follow the ankles.","Die Falten sammeln sich an einer Flanke. Die Wildlederfersen folgen den Knöcheln."],
     ["Fine corduroy ribs merge into the trouser wash.","Feine Cordrippen verschmelzen zur Hosenlasur."]),
    (100, scale100, [[[-187,-8],[38,1],[264,-13],[157,-48],[-127,-36]],[[-212,-8],[25,1],[201,-15],[104,-48],[-147,-39]],[[13,-122],[155,-193],[287,-153],[191,-58],[46,-83]]],
     ["A kraft sleeve turns beneath the pale paper lip.","Eine Kraftpapiermanschette rundet sich unter der hellen Papierlippe."],
     ["One dark touch replaces the hair strands.","Ein dunkler Tupfer fasst die Haarsträhnen zusammen."],
     ["Shoe seams and most creases disappear.","Schuhnähte und die meisten Falten entfallen."]),
    (200, scale200, [[[-202,-14],[49,1],[279,-24],[153,-81],[-137,-61]],[[-225,-16],[34,1],[215,-26],[97,-82],[-161,-65]],[[3,-135],[162,-207],[303,-165],[190,-47],[36,-89]]],
     ["A light rim marks the raised drinking hand.","Ein heller Rand markiert die erhobene Trinkhand."],
     ["Hand and sleeve form a warm supporting stroke.","Hand und Ärmel bilden einen tragenden Strich."],
     ["Coffee surface, collar seams and cuffs disappear.","Kaffeespiegel, Kragennähte und Bündchen entfallen."]),
    (500, scale500, [[[-218,-24],[63,0],[296,-43],[145,-128],[-154,-97]],[[-236,-26],[47,0],[227,-48],[91,-128],[-172,-99]],[[-9,-149],[175,-226],[318,-180],[187,-33],[21,-97]]],
     ["A white cup dab rests against the rose figure.","Ein weisser Bechertupfer ruht an der rosa Figur."],
     ["The crown and face form a single dark-topped head.","Scheitel und Gesicht bilden einen einzigen dunkel bekrönten Kopf."],
     ["The cardboard band and separate soles disappear.","Kartonmanschette und einzelne Sohlen entfallen."]),
])
