"""🎨 Lunch break with a baguette, a blue bottle and a long tied ponytail."""
from brush_page import paint

PALETTE = {
    "top": ("cotton-sweatshirt", "yellow-ochre-pale", .84),
    "amber": ("cotton-sweatshirt", "yellow-ochre", .62),
    "pants": ("cotton-twill", "sap-green-pale", .78),
    "shoe": ("leather-sneaker", "paper", .94),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .34),
    "crust": ("bread-roll", "burnt-sienna-pale", .79),
    "gold": ("bread-roll", "yellow-ochre", .64),
    "salad": ("sandwich-filling", "sap-green", .49),
    "bottle": ("pet-bottle", "ultramarine-pale", .79),
    "cap": ("pet-bottle", "ultramarine", .48),
}


def scale50(p):
    p.brush("sweatshirt", "torso", "top", 5, (21, 32), (-89, -5, 119, 178), (-28, -4, 126, 185), (81, -3, 121, 167), (211, -9, 122, 164), (339, -15, 125, 176), (432, -7, 98, 148))
    p.brush("hood", "torso", "top", 5.3, (26, 24), (276, 60, 61, 103), (335, 63, 69, 111), (406, 41, 61, 102), (445, 16, 52, 84))
    p.brush("honey-shade", "torso", "amber", 5.6, (21, 30), (-46, 55, 43, 52), (55, 70, 50, 59), (182, 68, 46, 61), (318, 51, 39, 56), off=-89, glaze=True)
    p.brush("neck", "neck", "skin", 6, (16, 18), (-32, 0, 50, 53), (41, 2, 53, 55), (94, -2, 49, 53))
    p.brush("face", "head", "skin", 6.7, (16, 20), (-67, -30, 49, 44), (-23, -24, 83, 70), (40, -20, 98, 79), (90, -6, 89, 77), (127, 1, 77, 66))
    p.brush("hair", "head", "hair", 7, (11, 16), (22, 58, 33, 50), (68, 33, 70, 76), (110, 12, 93, 82), (143, 6, 69, 64))
    p.brush("tail", "ponytail", "hair", 6.9, (13, 16), (-2, 0, 18, 19), (36, -4, 26, 24), (84, -14, 19, 19), (116, -22, 13, 12))
    p.brush("seat", "pelvis", "pants", 4, (22, 25), (-78, 7, 111, 144), (-1, 2, 119, 152), (74, 0, 103, 140))
    p.pair("chinos", "thigh", "pants", 2, (25, 24), (3, 0, 97, 84), (104, 4, 99, 87), (248, 6, 84, 72), (414, 3, 65, 58))
    p.pair("shin", "shank", "pants", 2.2, (19, 23), (-3, 0, 64, 58), (110, -12, 74, 63), (246, -15, 59, 53), (401, 1, 46, 46))
    p.pair("heel", "foot", "shoe", 2.4, (12, 13), (-11, -66, 40, 37), (49, -38, 47, 45), (132, 7, 36, 49))
    p.pair("toe", "toe", "shoe", 2.5, (12, 14), (-38, 32, 31, 50), (9, 30, 29, 51), (54, 23, 21, 39))
    p.pair("upper", "arm", "top", 3, (30, 23), (1, 0, 66, 59), (73, 1, 70, 64), (182, 2, 58, 54), (311, 0, 48, 44))
    p.pair("lower", "forearm", "top", 3.2, (19, 17), (2, 0, 49, 45), (71, 5, 55, 50), (165, 2, 45, 41), (245, 0, 37, 35))
    p.pair("palm", "hand", "skin", 6.3, (14, 21), (3, 0, 34, 32), (57, 5, 43, 36), (118, 7, 39, 34), (162, 3, 27, 24))
    p.brush("baguette", "sandwich", "crust", 8, (11, 14), (-63, -1, 18, 24), (-42, 1, 29, 36), (5, 0, 31, 37), (71, 2, 33, 38), (108, 1, 28, 34), (126, 0, 17, 23))
    p.brush("lower-crust", "sandwich", "gold", 8.3, (9, 13), (-42, 14, 12, 16), (15, 21, 16, 20), (74, 20, 16, 20), (107, 15, 12, 16), off=-11, glaze=True)
    p.brush("leaf", "sandwich", "salad", 8.5, (7, 7), (-42, 1, 6, 16), (2, 0, 7, 20), (61, 1, 8, 19), (103, 0, 6, 12), off=21, glaze=True)
    p.brush("water-bottle", "bottle", "bottle", 8, (4, 3), (-87, 0, 29, 30), (-72, 0, 33, 34), (16, 1, 33, 33), (55, 0, 29, 29), (79, 0, 18, 18), (98, 0, 14, 15))
    p.brush("bottle-cap", "bottle", "cap", 8.3, (2, 3), (97, 0, 17, 17), (113, 0, 17, 17))
    p.pencil_mm("crust-score","sandwich",[(-16,-18,32),(-7,-24,31),(6,-29,25)])
    p.pencil_mm("second-score","sandwich",[(43,-21,33),(54,-25,30),(64,-28,24)])
    p.pencil_mm("drawstring","torso",[(401,-91,-35),(311,-129,-34),(236,-122,-45)])


def scale100(p):
    p.brush("hoodie", "torso", "top", 5, (33, 41), (-76, -4, 123, 181), (64, -3, 124, 174), (227, -10, 124, 166), (416, -7, 104, 155))
    p.brush("hood-roll", "torso", "top", 5.3, (34, 35), (294, 61, 67, 109), (381, 51, 66, 109), (431, 23, 57, 91))
    p.brush("gold-pool", "torso", "amber", 5.6, (34, 42), (-28, 53, 48, 58), (91, 69, 53, 63), (290, 55, 44, 59), off=-86, glaze=True)
    p.brush("chin-neck", "head", "skin", 6.7, (35, 32), (-119, -1, 53, 55), (-33, -21, 87, 73), (80, -7, 95, 80), (113, 0, 81, 69))
    p.brush("dark-hair", "head", "hair", 7, (18, 24), (47, 48, 53, 64), (103, 14, 93, 83), (131, 7, 78, 71))
    p.brush("ponytail", "ponytail", "hair", 6.9, (19, 23), (11, 0, 23, 23), (58, -8, 26, 24), (102, -20, 17, 16))
    p.brush("seat", "pelvis", "pants", 4, (35, 38), (-61, 5, 115, 148), (59, 1, 109, 144))
    p.pair("thigh", "thigh", "pants", 2, (38, 37), (18, 0, 100, 86), (181, 4, 95, 81), (396, 3, 69, 61))
    p.pair("shin", "shank", "pants", 2.2, (31, 34), (12, 0, 68, 61), (142, -12, 74, 64), (382, 0, 50, 48))
    p.pair("heel", "foot", "shoe", 2.4, (18, 19), (-5, -63, 43, 40), (57, -32, 48, 47), (131, 7, 38, 51))
    p.pair("toe", "toe", "shoe", 2.5, (18, 20), (-29, 32, 34, 52), (46, 26, 25, 45))
    p.pair("sleeve", "arm", "top", 3, (43, 35), (18, 0, 69, 62), (129, 1, 65, 59), (295, 0, 51, 48))
    p.pair("cuff", "forearm", "top", 3.2, (29, 29), (12, 0, 52, 48), (98, 4, 54, 49), (231, 0, 40, 37))
    p.pair("grip", "hand", "skin", 6.3, (23, 32), (12, 0, 37, 33), (83, 5, 44, 38), (148, 4, 31, 28))
    p.brush("bread", "sandwich", "crust", 8, (17, 18), (-54, 0, 25, 30), (8, 0, 34, 39), (83, 1, 33, 37), (115, 0, 23, 28))
    p.brush("greens", "sandwich", "salad", 8.4, (11, 12), (-32, 0, 9, 16), (37, 2, 11, 20), (91, 0, 9, 16), off=23, glaze=True)
    p.brush("bottle", "bottle", "bottle", 8, (8, 5), (-80, 0, 32, 33), (19, 1, 34, 35), (59, 0, 30, 30), (91, 0, 17, 17))
    p.brush("lid", "bottle", "cap", 8.3, (5, 5), (94, 0, 18, 18), (110, 0, 19, 19))
    p.pencil_mm("bread-score","sandwich",[(12,-19,32),(25,-26,31),(38,-29,26)])


def scale200(p):
    p.brush("sweatshirt", "torso", "top", 5, (52, 59), (-109, -2, 126, 182), (169, -6, 126, 171), (397, -6, 111, 157))
    p.brush("shadow", "torso", "amber", 5.6, (55, 68), (-8, 48, 52, 64), (246, 55, 53, 65), off=-81, glaze=True)
    p.brush("head", "head", "skin", 6.7, (50, 43), (-104, -3, 58, 59), (14, -17, 94, 77), (82, -6, 92, 77))
    p.brush("hair", "head", "hair", 7, (28, 40), (63, 34, 70, 73), (115, 9, 90, 81))
    p.brush("tail", "ponytail", "hair", 6.9, (26, 34), (23, -2, 26, 26), (85, -16, 23, 23))
    p.pair("trousers", "thigh", "pants", 2, (55, 54), (33, 0, 103, 89), (373, 3, 74, 65))
    p.pair("shins", "shank", "pants", 2.2, (44, 51), (26, -3, 71, 63), (146, -11, 75, 64), (359, 0, 53, 51))
    p.pair("sneakers", "foot", "shoe", 2.4, (28, 31), (2, -60, 46, 43), (92, -12, 46, 51), (185, 31, 28, 47))
    p.pair("sleeves", "arm", "top", 3, (57, 52), (34, 0, 72, 65), (272, 0, 56, 51))
    p.pair("forearms", "forearm", "top", 3.2, (44, 32), (25, 0, 56, 51), (226, 0, 44, 40))
    p.pair("fingers", "hand", "skin", 6.3, (30, 36), (19, 0, 40, 36), (136, 5, 34, 31))
    p.brush("sandwich", "sandwich", "gold", 8, (24, 26), (-44, 0, 30, 34), (45, 1, 37, 40), (102, 0, 29, 34))
    p.brush("bottle", "bottle", "bottle", 8, (12, 11), (-76, 0, 35, 35), (35, 0, 36, 36), (96, 0, 21, 21))


def scale500(p):
    p.brush("eater", "torso", "top", 5, (82, 81), (-132, -1, 128, 184), (133, -5, 129, 171), (373, -4, 116, 158))
    p.brush("pigment", "torso", "amber", 5.6, (81, 89), (-31, 42, 58, 66), (209, 51, 57, 69), off=-78, glaze=True)
    p.brush("head-and-hair", "head", "hair", 7, (72, 69), (-82, -12, 67, 65), (32, -10, 98, 81), (91, 1, 95, 82))
    p.pair("upper-leg", "thigh", "pants", 2, (82, 81), (48, 0, 105, 90), (348, 3, 77, 67))
    p.pair("lower-leg", "shank", "pants", 2.2, (66, 78), (44, -6, 75, 66), (331, 0, 59, 55))
    p.pair("shoe", "foot", "shoe", 2.4, (37, 40), (14, -52, 47, 46), (173, 28, 35, 50))
    p.pair("arms", "arm", "top", 3, (75, 77), (48, 0, 74, 66), (246, 0, 59, 54))
    p.pair("forearms", "forearm", "top", 3.2, (64, 49), (43, 0, 59, 53), (207, 0, 47, 43))
    p.pair("hands", "hand", "skin", 6.3, (41, 53), (33, 1, 42, 39), (115, 4, 37, 33))
    p.brush("sandwich-dab", "sandwich", "gold", 8, (32, 36), (-34, 0, 34, 37), (87, 1, 35, 40))
    p.brush("water-dab", "bottle", "bottle", 8, (20, 21), (-65, 0, 38, 38), (83, 0, 29, 29))


paint("person-eating-standing", PALETTE, "toe-r",
      ["Hand-painted lunch-break study with a baguette in one hand and water in the other.","Handgemalte Mittagspausenstudie mit Baguette und Wasserflasche."],
      ["The standing figure is 1.78 m tall; the baguette spans about 21 cm.","Die stehende Figur ist 1,78 m gross, das Baguette etwa 21 cm lang."], [
    (50, scale50, [[[-204,-4],[1,0],[288,-4],[199,-27],[-136,-22]],[[-222,-3],[4,1],[221,-5],[129,-28],[-162,-22]],[[21,-142],[168,-209],[301,-168],[206,-89],[58,-97]]],
     ["A green filling line cuts the sienna crust beside a cool water bottle.","Ein grüner Belagstrich durchzieht die Sienakruste neben einer kühlen Wasserflasche."],
     ["Two hands carry the loads separately and the tail swings behind the head.","Zwei Hände tragen die Gegenstände getrennt und der Zopf schwingt hinter dem Kopf."],
     ["Air bubbles and crumbs dissolve in the washes.","Luftblasen und Krümel gehen in den Lasuren auf."]),
    (100, scale100, [[[-214,-8],[17,0],[302,-12],[186,-49],[-143,-37]],[[-231,-8],[18,1],[234,-14],[122,-51],[-174,-37]],[[14,-149],[175,-222],[315,-178],[204,-80],[49,-101]]],
     ["The neck of the bottle narrows below a dark lid.","Der Flaschenhals verengt sich unter einem dunklen Deckel."],
     ["The bread and leaf remain distinct in the raised hand.","Brot und Blatt bleiben in der erhobenen Hand unterscheidbar."],
     ["The second bread wash and trouser seams disappear.","Zweite Brotlasur und Hosennähte entfallen."]),
    (200, scale200, [[[-228,-14],[33,0],[317,-25],[177,-82],[-155,-60]],[[-247,-15],[31,1],[246,-25],[114,-82],[-186,-62]],[[2,-163],[185,-236],[332,-188],[202,-65],[34,-108]]],
     ["A gold roll meets the mouth above green trousers.","Ein goldenes Brötchen trifft über grünen Hosen auf den Mund."],
     ["Arms pivot through the chewing cycle and the bottle becomes one blue stroke.","Die Arme folgen der Kaubewegung und die Flasche wird zu einem blauen Strich."],
     ["The separate lid and sandwich filling disappear.","Einzelner Deckel und Sandwichbelag entfallen."]),
    (500, scale500, [[[-247,-23],[52,0],[340,-41],[166,-133],[-171,-97]],[[-263,-27],[49,0],[262,-47],[104,-133],[-203,-98]],[[-12,-179],[201,-257],[351,-203],[197,-49],[17,-119]]],
     ["A gold bread dab balances a blue bottle mark.","Ein goldener Brottupfer balanciert den blauen Flaschenstrich."],
     ["Head and hair merge, but the feeding hand stays jointed.","Kopf und Haar verschmelzen. Die zum Mund geführte Hand bleibt beweglich."],
     ["The ponytail and narrow hood disappear.","Zopf und schmale Kapuze entfallen."]),
])
