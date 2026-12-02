"""🎨 A rust sweatshirt and dark cross-body pouch beneath a spread waving hand."""
from brush_page import paint

PALETTE = {
    "top": ("fleece-sweatshirt", "burnt-sienna-pale", .84),
    "cuff": ("fleece-sweatshirt", "burnt-sienna", .69),
    "jean": ("denim", "shadow-blue", .78),
    "shoe": ("canvas-sneaker", "neutral-tint-pale", .78),
    "skin": ("skin", "burnt-sienna-pale", .79),
    "hair": ("hair", "sepia", .44),
    "bag": ("nylon-belt-bag", "sap-green", .66),
}


def scale50(p):
    p.brush("sweatshirt", "torso", "top", 5, (15,21), (-190, -10, 109, 155), (-64, -14, 123, 168), (83, -12, 136, 182), (191, -6, 139, 185), (279, -1, 76, 108))
    p.brush("hem", "pelvis", "cuff", 4.7, (7,10), (3, 3, 111, 153), (24, 3, 120, 160), (55, 2, 114, 156))
    p.brush("jeans", "pelvis", "jean", 3.3, (13,18), (-124, 12, 92, 137), (-44, 8, 118, 153), (67, 0, 103, 143))
    p.pair("thigh", "thigh", "jean", 2.4, (14,18), (-15, 0, 82, 76), (73, 0, 92, 80), (202, 0, 78, 67), (397, 0, 55, 49))
    p.pair("shin", "shank", "jean", 2.7, (12,17), (-7, 0, 52, 48), (77, -11, 63, 54), (215, -7, 51, 44), (387, 1, 37, 37))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-27, -71, 30, 35), (22, -48, 40, 43), (92, -4, 38, 48), (150, 22, 28, 45))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-23, 29, 26, 46), (15, 26, 24, 46), (47, 18, 16, 34))
    p.pair("upper", "arm", "top", 5.4, (16,20), (-11, 0, 61, 57), (68, 0, 65, 59), (182, 0, 53, 49), (299, 0, 44, 42))
    p.pair("lower", "forearm", "top", 5.55, (12,16), (-8, 0, 44, 41), (60, 3, 50, 45), (138, 3, 43, 38), (235, 0, 33, 32))
    p.brush("palm-l", "hand-l", "skin", 6.2, (10,14), (-5, 0, 24, 27), (32, 3, 32, 35), (80, 5, 29, 32), (137, 2, 15, 20))
    p.brush("palm-r", "hand-r", "skin", 7.7, (8,11), (-5, 0, 23, 24), (20, 3, 30, 34), (59, 4, 32, 39), (89, 2, 22, 36))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-36, -22, 53, 51), (28, -13, 50, 48), (96, -2, 44, 43))
    p.brush("face", "head", "skin", 7, (11,15), (-69, -37, 37, 41), (-27, -27, 73, 63), (37, -16, 89, 74), (92, -7, 86, 74), (132, -2, 55, 57))
    p.brush("sweep", "head", "hair", 7.2, (9,13), (-12, 52, 29, 43), (33, 46, 51, 59), (82, 29, 71, 68), (139, 4, 55, 57))
    p.brush("pouch", "belt-bag", "bag", 6.3, (7,9), (3, 0, 21, 81), (22, -2, 32, 111), (72, -3, 31, 114), (109, 0, 22, 94))
    p.brush("index", "index-proximal-r", "skin", 7.8, (4,5), (1, 0, 8, 7), (37, 0, 9, 8), (70, 0, 6, 6))
    p.brush("middle", "middle-proximal-r", "skin", 7.8, (4,5), (1, 0, 9, 8), (40, 0, 9, 8), (77, 0, 6, 6))
    p.brush("ring", "ring-proximal-r", "skin", 7.8, (4,5), (1, 0, 8, 7), (37, 0, 8, 7), (72, 0, 6, 6))
    p.brush("little", "little-proximal-r", "skin", 7.8, (4,5), (1, 0, 7, 6), (30, 0, 7, 6), (56, 0, 5, 5))
    p.brush("thumb", "thumb-proximal-r", "skin", 7.8, (4,5), (0, 0, 10, 9), (27, 0, 10, 9), (49, 0, 7, 7))


def scale100(p):
    p.brush("sweatshirt", "torso", "top", 5, (15,21), (-191, -10, 110, 156), (-9, -14, 128, 173), (164, -8, 140, 186), (279, -1, 78, 109))
    p.brush("hem", "pelvis", "cuff", 4.7, (7,10), (3, 3, 112, 154), (31, 3, 121, 160), (56, 2, 115, 157))
    p.brush("jeans", "pelvis", "jean", 3.3, (13,18), (-123, 12, 93, 138), (-22, 7, 119, 154), (67, 0, 104, 144))
    p.pair("thigh", "thigh", "jean", 2.4, (14,18), (-14, 0, 83, 77), (98, 0, 91, 79), (398, 0, 56, 49))
    p.pair("shin", "shank", "jean", 2.7, (12,17), (-6, 0, 53, 49), (101, -11, 63, 53), (387, 1, 38, 38))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-27, -71, 31, 36), (40, -36, 41, 44), (150, 22, 29, 46))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-22, 29, 27, 47), (21, 25, 24, 46), (47, 18, 17, 34))
    p.pair("upper", "arm", "top", 5.4, (16,20), (-10, 0, 62, 58), (94, 0, 63, 58), (299, 0, 45, 42))
    p.pair("lower", "forearm", "top", 5.55, (12,16), (-7, 0, 45, 42), (81, 3, 50, 44), (234, 0, 34, 32))
    p.brush("palm-l", "hand-l", "skin", 6.2, (10,14), (-4, 0, 25, 28), (49, 4, 33, 35), (136, 2, 16, 20))
    p.brush("palm-r", "hand-r", "skin", 7.7, (8,11), (-4, 0, 24, 25), (36, 3, 32, 38), (89, 2, 23, 36))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-35, -22, 54, 52), (39, -11, 50, 48), (96, -2, 45, 43))
    p.brush("face", "head", "skin", 7, (11,15), (-69, -37, 38, 42), (-7, -24, 80, 67), (68, -11, 89, 75), (131, -2, 56, 58))
    p.brush("sweep", "head", "hair", 7.2, (9,13), (-11, 52, 30, 44), (55, 38, 61, 64), (138, 4, 56, 57))
    p.brush("pouch", "belt-bag", "bag", 6.3, (7,9), (4, 0, 22, 83), (38, -2, 33, 114), (108, 0, 23, 96))
    p.brush("index", "index-proximal-r", "skin", 7.8, (4,5), (1, 0, 9, 8), (43, 0, 9, 8), (69, 0, 6, 6))
    p.brush("middle", "middle-proximal-r", "skin", 7.8, (4,5), (1, 0, 9, 8), (49, 0, 9, 8), (76, 0, 7, 6))
    p.brush("ring", "ring-proximal-r", "skin", 7.8, (4,5), (1, 0, 9, 8), (45, 0, 9, 8), (71, 0, 6, 6))
    p.brush("little", "little-proximal-r", "skin", 7.8, (4,5), (1, 0, 8, 7), (36, 0, 8, 7), (55, 0, 6, 5))
    p.brush("thumb", "thumb-proximal-r", "skin", 7.8, (4,5), (0, 0, 11, 10), (33, 0, 10, 9), (48, 0, 7, 7))


def scale200(p):
    p.brush("sweatshirt", "torso", "top", 5, (15,21), (-189, -9, 112, 158), (70, -12, 135, 182), (201, -5, 135, 181), (277, -1, 80, 111))
    p.brush("hem", "pelvis", "cuff", 4.7, (7,10), (3, 3, 113, 155), (57, 2, 116, 158))
    p.brush("jeans", "pelvis", "jean", 3.3, (13,18), (-122, 11, 95, 140), (-4, 5, 119, 155), (66, 0, 105, 145))
    p.pair("thigh", "thigh", "jean", 2.4, (14,18), (-13, 0, 85, 78), (131, 0, 88, 76), (397, 0, 57, 51))
    p.pair("shin", "shank", "jean", 2.7, (12,17), (-5, 0, 54, 49), (124, -9, 61, 52), (386, 1, 39, 39))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-26, -70, 32, 37), (58, -24, 41, 46), (149, 22, 30, 46))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-21, 29, 28, 47), (29, 24, 23, 44), (46, 18, 17, 35))
    p.pair("upper", "arm", "top", 5.4, (16,20), (-9, 0, 63, 59), (123, 0, 61, 56), (298, 0, 46, 43))
    p.pair("lower", "forearm", "top", 5.55, (12,16), (-6, 0, 46, 43), (99, 2, 48, 43), (233, 0, 34, 33))
    p.brush("palm-l", "hand-l", "skin", 6.2, (10,14), (-3, 0, 26, 29), (63, 4, 32, 34), (135, 2, 17, 21))
    p.brush("palm-r", "hand-r", "skin", 7.7, (8,11), (-3, 0, 25, 26), (55, 4, 33, 39), (97, 2, 20, 37))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-33, -21, 55, 53), (53, -9, 50, 48), (95, -2, 45, 44))
    p.brush("face", "head", "skin", 7, (11,15), (-67, -36, 40, 44), (17, -20, 85, 71), (87, -8, 86, 74), (130, -2, 58, 59))
    p.brush("sweep", "head", "hair", 7.2, (9,13), (-8, 50, 32, 46), (76, 30, 70, 68), (137, 4, 57, 59))
    p.brush("pouch", "belt-bag", "bag", 6.3, (7,9), (5, 0, 23, 85), (62, -3, 33, 115), (107, 0, 24, 97))
    p.brush("index", "index-proximal-r", "skin", 7.8, (4,5), (2, 0, 10, 9), (68, 0, 7, 7))
    p.brush("middle", "middle-proximal-r", "skin", 7.8, (4,5), (2, 0, 10, 9), (75, 0, 7, 7))
    p.brush("little", "little-proximal-r", "skin", 7.8, (4,5), (2, 0, 9, 8), (54, 0, 6, 6))
    p.brush("thumb", "thumb-proximal-r", "skin", 7.8, (4,5), (1, 0, 12, 10), (47, 0, 8, 8))


def scale500(p):
    p.brush("sweatshirt", "torso", "top", 5, (15,21), (-187, -9, 114, 160), (111, -11, 138, 185), (220, -4, 128, 174), (276, -1, 82, 113))
    p.brush("jeans", "pelvis", "jean", 3.3, (13,18), (-120, 11, 97, 142), (11, 4, 118, 155), (64, 0, 106, 146))
    p.pair("thigh", "thigh", "jean", 2.4, (14,18), (-12, 0, 86, 79), (154, 0, 86, 74), (395, 0, 59, 53))
    p.pair("shin", "shank", "jean", 2.7, (12,17), (-4, 0, 55, 50), (141, -8, 60, 51), (384, 1, 40, 39))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-25, -69, 33, 38), (71, -16, 40, 47), (148, 22, 31, 47))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-20, 30, 29, 48), (46, 19, 18, 35))
    p.pair("upper", "arm", "top", 5.4, (16,20), (-8, 0, 64, 60), (143, 0, 59, 54), (296, 0, 47, 44))
    p.pair("lower", "forearm", "top", 5.55, (12,16), (-5, 0, 47, 44), (117, 2, 47, 42), (232, 0, 35, 34))
    p.brush("palm-l", "hand-l", "skin", 6.2, (10,14), (-2, 0, 27, 30), (74, 4, 31, 33), (134, 2, 18, 22))
    p.brush("palm-r", "hand-r", "skin", 7.7, (8,11), (-2, 0, 26, 27), (72, 4, 32, 39), (122, 2, 18, 32))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-32, -20, 56, 54), (94, -2, 46, 45))
    p.brush("face", "head", "skin", 7, (11,15), (-65, -35, 42, 45), (43, -15, 89, 74), (129, -2, 59, 60))
    p.brush("sweep", "head", "hair", 7.2, (9,13), (-6, 49, 34, 47), (91, 23, 74, 70), (136, 4, 59, 60))
    p.brush("pouch", "belt-bag", "bag", 6.3, (7,9), (6, 0, 25, 88), (77, -2, 33, 114), (106, 0, 26, 99))
    p.brush("middle", "middle-proximal-r", "skin", 7.8, (4,5), (2, 0, 14, 13), (73, 0, 11, 10))
    p.brush("thumb", "thumb-proximal-r", "skin", 7.8, (4,5), (1, 0, 13, 11), (46, 0, 9, 8))


paint("waving-person", PALETTE, "pelvis",
      ["A rust sweatshirt frames the lifted palm and green belt pouch.","Ein rostfarbenes Sweatshirt rahmt die erhobene Handfläche und grüne Gürteltasche."],
      ["The right fingers spread away from the raised wrist.","Die rechten Finger spreizen sich über dem erhobenen Handgelenk."], [
    (50, scale50, [[[-167,-2],[20,0],[216,-4],[118,-24],[-73,-19]],[[-226,-2],[-2,0],[234,-4],[116,-25],[-114,-20]],[[-167,-114],[20,-226],[216,4],[118,234],[-73,116]]],
     ["Five digit strokes follow the raised hand.","Fünf Fingerstriche folgen der erhobenen Hand."],
     ["A dark cuff outlines the hem.","Ein dunkles Bündchen zeichnet den Saum."],
     ["The zipper teeth fade.","Die Reißverschlusszähne verschwinden."]),
    (100, scale100, [[[-181,-2],[28,0],[232,-4],[130,-40],[-76,-35]],[[-240,-2],[3,0],[248,-4],[126,-41],[-118,-36]],[[-181,-118],[28,-240],[232,4],[130,248],[-76,126]]],
     ["The palm turns above the shoulder.","Die Handfläche dreht sich über der Schulter."],
     ["The pouch keeps a green body.","Die Tasche behält einen grünen Körper."],
     ["Fine creases disappear.","Feine Falten entfallen."]),
    (200, scale200, [[[-202,-2],[40,0],[254,-4],[147,-57],[-81,-52]],[[-262,-2],[9,0],[272,-4],[141,-58],[-126,-53]],[[-202,-126],[40,-262],[254,5],[147,272],[-81,141]]],
     ["The greeting reads across the raised elbow.","Der Gruß bleibt am erhobenen Ellbogen erkennbar."],
     ["The spread fingers group into fewer strokes.","Die gespreizten Finger bilden wenige Striche."],
     ["Knuckles merge.","Knöchel verschmelzen."]),
    (500, scale500, [[[-225,-2],[53,0],[279,-4],[166,-76],[-86,-71]],[[-285,-2],[16,0],[297,-4],[157,-77],[-134,-72]],[[-225,-134],[53,-285],[279,6],[166,297],[-86,157]]],
     ["The hand stays open above the head.","Die Hand bleibt über dem Kopf offen."],
     ["The thumb and palm carry the gesture.","Daumen und Handfläche tragen die Geste."],
     ["The waistband dissolves.","Der Bund entfällt."]),
])
