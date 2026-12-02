"""🎨 A watch glints at the cuff of a sage hoodie on a station platform."""
from brush_page import paint

PALETTE = {
    "sage": ("fleece-sweatshirt", "sap-green-pale", .8),
    "leaf": ("fleece-sweatshirt", "sap-green", .49),
    "denim": ("denim", "neutral-tint-pale", .74),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .36),
    "shoe": ("canvas-sneaker", "paper", .94),
    "sole": ("canvas-sneaker", "shadow-blue", .7),
    "phones": ("headphone-polymer", "neutral-tint", .47),
    "strap": ("leather-strap", "burnt-sienna", .51),
    "dial": ("brushed-steel", "paper", .95),
}


def scale50(p):
    p.brush("hoodie", "torso", "sage", 5, (17, 32), (-94, -8, 120, 182), (-28, -7, 123, 185), (91, -8, 117, 166), (229, -13, 115, 157), (354, -17, 119, 166), (429, -10, 98, 148))
    p.brush("hood-back", "torso", "sage", 5.2, (22, 27), (268, 63, 51, 89), (344, 72, 61, 103), (404, 51, 62, 107), (449, 23, 56, 85))
    p.brush("green-wash", "torso", "leaf", 5.6, (19, 30), (-61, 56, 43, 61), (38, 66, 47, 63), (172, 64, 43, 57), (311, 52, 37, 52), off=-93, glaze=True)
    p.brush("face", "head", "skin", 6.5, (18, 18), (-62, -33, 45, 43), (-26, -26, 77, 64), (33, -22, 97, 77), (88, -8, 91, 78), (124, 1, 73, 65))
    p.brush("neck", "neck", "skin", 6, (16, 18), (-27, 0, 49, 53), (41, 3, 53, 55), (89, -3, 49, 52))
    p.brush("hairline", "head", "hair", 7, (11, 15), (32, 63, 26, 54), (76, 32, 68, 76), (112, 11, 89, 82), (139, 7, 67, 65))
    p.brush("pony", "ponytail", "hair", 6.8, (12, 15), (0, 1, 19, 21), (39, -2, 25, 24), (79, -11, 19, 19), (114, -22, 12, 12))
    p.brush("seat", "pelvis", "denim", 3.8, (22, 24), (-73, 7, 105, 143), (2, 3, 115, 147), (73, 1, 99, 137))
    p.pair("slim-jean", "thigh", "denim", 2, (25, 24), (5, 0, 92, 81), (107, 5, 94, 83), (246, 6, 78, 67), (410, 6, 60, 55))
    p.pair("calf", "shank", "denim", 2.2, (18, 22), (1, 0, 60, 54), (104, -12, 69, 57), (238, -16, 54, 46), (392, -1, 42, 42))
    p.pair("sneaker", "toe", "shoe", 2.5, (14, 12), (-184, 38, 38, 36), (-136, 51, 49, 43), (-47, 39, 39, 48), (16, 29, 28, 47), (54, 21, 19, 36))
    p.pair("blue-sole", "toe", "sole", 2.7, (12, 12), (-178, 12, 12, 33), (-91, 11, 11, 47), (17, 10, 10, 46), (55, 14, 9, 36), glaze=True)
    p.pair("sleeve", "arm", "sage", 3, (28, 21), (1, 0, 65, 58), (68, -2, 67, 63), (175, 1, 56, 52), (304, 1, 45, 43))
    p.pair("rolled-wrist", "forearm", "sage", 3.1, (18, 13), (1, 0, 47, 44), (62, 4, 53, 48), (157, 3, 43, 40), (220, 1, 35, 34))
    p.pair("hand", "hand", "skin", 3.4, (15, 21), (-9, 0, 31, 29), (40, 3, 39, 33), (99, 7, 39, 31), (156, 3, 22, 22))
    p.brush("watch-band", "forearm-l", "strap", 8, (4, 4), (227, 0, 38, 37), (244, 0, 39, 37))
    p.brush("watch-dial", "forearm-l", "dial", 8.3, (5, 5), (226, 1, 17, 5), (247, 1, 17, 5), off=40)
    p.brush("earcups", "torso", "phones", 7, (8, 14), (338, -81, 31, 20), (375, -81, 33, 23), off=-63)
    p.brush("other-earcup", "torso", "phones", 7, (9, 14), (338, -81, 30, 20), (377, -81, 32, 23), off=64)
    p.pencil_mm("hood-string","torso",[(396,-94,-44),(308,-129,-39),(228,-123,-44)])
    p.pencil_mm("watch-hand","forearm-l",[(232,-5,45),(241,7,45)])
    p.pencil_mm("shoe-tongue","toe-r",[(-127,82,-23),(-92,92,0),(-70,77,26)])


def scale100(p):
    p.brush("hoodie", "torso", "sage", 5, (29, 40), (-82, -7, 122, 185), (66, -8, 120, 174), (224, -12, 117, 160), (414, -10, 101, 151))
    p.brush("folded-hood", "torso", "sage", 5.3, (36, 32), (294, 64, 59, 96), (389, 53, 65, 109), (431, 29, 57, 90))
    p.brush("leaf-pool", "torso", "leaf", 5.6, (33, 41), (-43, 53, 45, 61), (108, 66, 49, 63), (281, 56, 40, 58), off=-89, glaze=True)
    p.brush("face-neck", "head", "skin", 6.5, (33, 30), (-120, 0, 49, 52), (-33, -23, 80, 68), (68, -12, 95, 78), (111, 0, 77, 67))
    p.brush("hair", "head", "hair", 7, (18, 24), (58, 47, 50, 67), (108, 12, 92, 82), (131, 7, 77, 68))
    p.brush("ponytail", "ponytail", "hair", 6.8, (19, 23), (12, 1, 22, 22), (57, -7, 25, 23), (102, -20, 15, 16))
    p.brush("seat", "pelvis", "denim", 3.8, (34, 35), (-56, 6, 111, 147), (57, 2, 104, 141))
    p.pair("thigh", "thigh", "denim", 2, (37, 36), (16, 0, 96, 83), (188, 5, 88, 77), (391, 5, 65, 59))
    p.pair("shank", "shank", "denim", 2.2, (30, 32), (11, 0, 63, 57), (137, -13, 69, 59), (376, 0, 46, 45))
    p.pair("white-trainer", "toe", "shoe", 2.4, (27, 23), (-168, 39, 43, 40), (-67, 43, 44, 48), (42, 25, 24, 43))
    p.pair("sleeve", "arm", "sage", 3, (42, 33), (17, 0, 66, 60), (124, 1, 61, 56), (290, 0, 48, 45))
    p.pair("cuff", "forearm", "sage", 3.1, (27, 24), (11, 0, 50, 46), (92, 4, 51, 47), (207, 1, 39, 37))
    p.pair("hand", "hand", "skin", 3.4, (22, 31), (7, 0, 34, 32), (79, 5, 42, 35), (140, 4, 28, 25))
    p.brush("watch", "forearm-l", "strap", 8, (8, 9), (222, 0, 40, 39), (245, 0, 40, 39))
    p.brush("dial", "forearm-l", "dial", 8.2, (7, 7), (227, 1, 20, 7), (244, 1, 21, 7), off=39)
    p.brush("headphones", "torso", "phones", 7, (16, 22), (333, -78, 33, 26), (366, -81, 34, 29), off=-57)
    p.pencil_mm("neck-opening","torso",[(409,-75,-64),(372,-111,0),(409,-75,62)])


def scale200(p):
    p.brush("hoodie", "torso", "sage", 5, (49, 56), (-105, -5, 125, 183), (155, -9, 121, 165), (395, -4, 109, 153))
    p.brush("green-turn", "torso", "leaf", 5.6, (56, 65), (-12, 49, 50, 67), (237, 55, 49, 63), off=-84, glaze=True)
    p.brush("head", "head", "skin", 6.5, (48, 41), (-100, -4, 55, 57), (17, -19, 91, 75), (89, -4, 86, 74))
    p.brush("hair", "head", "hair", 7, (26, 37), (71, 32, 68, 73), (117, 8, 86, 79))
    p.brush("pony", "ponytail", "hair", 6.8, (25, 33), (24, 0, 25, 25), (85, -16, 21, 22))
    p.pair("jeans", "thigh", "denim", 2, (54, 54), (30, 0, 98, 85), (369, 5, 69, 61))
    p.pair("shins", "shank", "denim", 2, (42, 48), (24, -2, 66, 59), (142, -12, 71, 61), (356, 0, 49, 48))
    p.pair("trainers", "toe", "shoe", 2.4, (48, 39), (-143, 41, 44, 43), (26, 30, 30, 47))
    p.pair("upper-sleeve", "arm", "sage", 3, (55, 49), (31, 0, 69, 63), (271, 0, 52, 48))
    p.pair("wrist-stroke", "forearm", "sage", 3.1, (42, 30), (25, 0, 53, 48), (226, 1, 39, 38))
    p.pair("reading-fingers", "hand", "skin", 6.1, (28, 35), (17, 0, 37, 34), (132, 5, 31, 28))
    p.brush("dial", "forearm-l", "dial", 8, (12, 14), (220, 1, 23, 15), (245, 1, 23, 15), off=35)


def scale500(p):
    p.brush("waiting", "torso", "sage", 5, (81, 79), (-129, -2, 127, 183), (126, -8, 124, 166), (371, -3, 113, 154))
    p.brush("drop", "torso", "leaf", 5.6, (79, 86), (-35, 42, 57, 68), (200, 50, 54, 66), off=-80, glaze=True)
    p.brush("crowned-head", "head", "hair", 7, (69, 65), (-78, -15, 66, 64), (25, -10, 97, 80), (92, 1, 93, 80))
    p.pair("thighs", "thigh", "denim", 2, (81, 77), (45, 0, 100, 86), (345, 4, 73, 65))
    p.pair("legs", "shank", "denim", 2, (63, 75), (42, -5, 71, 63), (331, 0, 53, 50))
    p.pair("shoes", "toe", "shoe", 2.3, (66, 53), (-125, 42, 44, 45), (12, 33, 34, 48))
    p.pair("arms", "arm", "sage", 3, (73, 75), (46, 0, 71, 64), (248, 0, 56, 51))
    p.pair("wrists", "forearm", "sage", 3.2, (60, 47), (42, 0, 56, 51), (209, 1, 42, 39))
    p.pair("hand-dab", "hand", "skin", 6.1, (42, 53), (28, 0, 39, 36), (115, 4, 34, 30))
    p.brush("watch-touch", "forearm-l", "dial", 8, (18, 19), (221, 1, 26, 19), (241, 1, 26, 19), off=31)


paint("person-checking-watch", PALETTE, "toe-r",
      ["Hand-painted station study of a lifted wristwatch, headphones and a swinging ponytail.","Handgemalte Bahnsteigstudie mit erhobener Armbanduhr, Kopfhörern und schwingendem Pferdeschwanz."],
      ["The waiting figure is 1.75 m tall.","Die wartende Figur ist 1,75 m gross."], [
    (50, scale50, [[[-190,-3],[17,1],[285,-6],[177,-27],[-122,-21]],[[-231,-4],[8,1],[201,-8],[107,-29],[-161,-22]],[[33,-111],[166,-185],[307,-143],[208,-62],[69,-79]]],
     ["A paper glint on the watch interrupts the sage cuff.","Ein Papierlicht auf der Uhr unterbricht das salbeigrüne Bündchen."],
     ["The headphone cups sit on the chest and the ponytail swings on its own joint.","Die Kopfhörermuscheln liegen auf der Brust und der Pferdeschwanz schwingt am eigenen Gelenk."],
     ["Hair strands and individual links dissolve in the washes.","Einzelne Haare und Kettenglieder gehen in den Lasuren auf."]),
    (100, scale100, [[[-201,-8],[38,1],[291,-14],[169,-49],[-128,-35]],[[-236,-9],[16,1],[208,-15],[106,-51],[-169,-39]],[[27,-118],[173,-198],[319,-151],[209,-55],[62,-81]]],
     ["A sienna band holds the white dial above the sleeve.","Ein Sienaband hält das weisse Zifferblatt über dem Ärmel."],
     ["The shoes share a single white wash and the headphones keep one pooled cup.","Die Schuhe bestehen aus einer weissen Lasur. Eine dunkle Muschel vertritt den Kopfhörer."],
     ["Laces and the separate outsole disappear.","Schnürsenkel und einzelne Sohlen entfallen."]),
    (200, scale200, [[[-211,-14],[51,1],[304,-22],[160,-83],[-138,-60]],[[-247,-15],[28,1],[214,-26],[97,-82],[-175,-69]],[[22,-125],[179,-212],[328,-164],[208,-48],[54,-84]]],
     ["A pale dial catches the light while the dark ponytail turns away.","Ein helles Zifferblatt fängt das Licht, der dunkle Pferdeschwanz wendet sich ab."],
     ["Separate wrist and hand strokes follow the raised dial.","Getrennte Striche für Unterarm und Hand folgen dem erhobenen Zifferblatt."],
     ["Headphones, strap and hood seam disappear.","Kopfhörer, Band und Kapuzennaht entfallen."]),
    (500, scale500, [[[-227,-26],[63,0],[324,-39],[153,-128],[-151,-95]],[[-257,-25],[41,0],[226,-47],[92,-131],[-188,-99]],[[9,-137],[189,-226],[346,-172],[207,-38],[43,-85]]],
     ["A green dab and a white wrist mark identify the waiting gesture.","Ein grüner Tupfer und ein weisser Fleck am Handgelenk kennzeichnen die Wartegeste."],
     ["One dark cap joins head and hair; ankles and wrists still pivot.","Ein dunkler Tupfer fasst Kopf und Haar zusammen. Knöchel und Handgelenke bleiben beweglich."],
     ["The ponytail and headphone cups disappear.","Pferdeschwanz und Kopfhörermuscheln entfallen."]),
])
