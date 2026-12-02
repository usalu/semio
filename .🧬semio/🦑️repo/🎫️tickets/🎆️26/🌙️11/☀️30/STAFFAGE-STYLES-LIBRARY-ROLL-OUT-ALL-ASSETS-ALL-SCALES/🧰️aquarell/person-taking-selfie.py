"""🎨 A sightseeing woman angles a glass phone toward her face above a small blue pack."""
from brush_page import paint

PALETTE = {
    "top": ("fleece-sweatshirt", "yellow-ochre-pale", .84),
    "amber": ("fleece-sweatshirt", "yellow-ochre", .62),
    "leg": ("denim", "sap-green-pale", .80),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .40),
    "pack": ("pack-nylon", "shadow-blue", .78),
    "seam": ("pack-nylon", "neutral-tint", .56),
    "glass": ("phone-glass-metal", "neutral-tint", .44),
    "light": ("phone-glass-metal", "paper", .95),
}


def scale50(p):
    p.brush("fleece", "torso", "top", 5, (17, 23), (-101, -20, 102, 135), (-42, -23, 111, 146), (74, -17, 105, 143), (191, -14, 116, 156), (294, -6, 121, 160), (381, -2, 111, 153), (423, 1, 79, 119))
    p.brush("hem-glaze", "torso", "amber", 5.3, (14, 21), (-70, 52, 29, 37), (31, 67, 39, 44), (142, 64, 38, 43), (244, 49, 26, 34), off=-76, glaze=True)
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-18, 0, 45, 46), (38, 0, 49, 48), (78, -2, 46, 46))
    p.brush("cheek", "head", "skin", 7, (15, 17), (-65, -33, 45, 43), (-26, -25, 78, 65), (35, -17, 91, 75), (88, -4, 84, 73), (126, 0, 63, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (15, 54, 38, 52), (62, 38, 63, 70), (103, 16, 85, 78), (137, 5, 68, 61))
    p.brush("ponytail", "ponytail", "hair", 7.1, (9, 11), (-4, 0, 26, 24), (20, 3, 33, 27), (43, 7, 30, 24), (68, 9, 20, 17))
    p.brush("seat", "pelvis", "leg", 4, (17, 21), (-82, 3, 96, 123), (-16, 2, 106, 135), (60, 1, 100, 128))
    p.pair("jeans", "thigh", "leg", 2, (16, 21), (-3, 0, 78, 71), (91, 3, 86, 75), (218, 5, 74, 63), (393, 1, 53, 47))
    p.pair("shin", "shank", "leg", 2.2, (15, 17), (-3, 0, 53, 47), (81, -10, 61, 52), (192, -9, 52, 45), (397, 1, 36, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (11, 13), (-17, -72, 30, 37), (18, -47, 39, 42), (92, -4, 37, 46), (138, 18, 29, 43))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-31, 30, 26, 44), (8, 27, 25, 44), (48, 17, 16, 33))
    p.pair("sleeve", "arm", "top", 3, (18, 21), (-2, 0, 56, 52), (72, 2, 61, 56), (171, 2, 51, 47), (292, 0, 40, 38))
    p.pair("cuff", "forearm", "top", 3.2, (14, 16), (-2, 0, 41, 38), (62, 3, 45, 41), (146, 2, 38, 35), (229, 0, 29, 28))
    p.pair("palm", "hand", "skin", 6.5, (12, 15), (-1, 0, 28, 24), (44, 4, 36, 30), (95, 6, 32, 27), (139, 2, 23, 20))
    p.brush("daypack", "daypack", "pack", 4.7, (8, 13), (10, 53, 44, 100), (37, 59, 57, 123), (102, 60, 60, 128), (192, 61, 59, 125), (255, 60, 54, 116), (280, 54, 40, 91))
    p.brush("pocket", "daypack", "seam", 4.9, (9, 13), (27, 91, 23, 80), (55, 100, 24, 87), (111, 101, 25, 88), (144, 96, 17, 77), glaze=True)
    p.brush("phone", "phone", "glass", 7.8, (3, 3), (3, 0, 28, 4), (9, 0, 35, 5), (135, 0, 35, 5), (143, 0, 28, 4))
    p.stroke("reflection","phone","light",8,[(37,-18,5,3,2),(72,1,6,4,2),(104,18,5,2,2)])
    p.pencil_mm("zipper","daypack",[(176,111,-69),(183,120,0),(176,111,69)],4.85)


def scale100(p):
    p.brush("fleece", "torso", "top", 5, (19, 25), (-103, -20, 102, 136), (-24, -23, 112, 146), (108, -17, 108, 144), (254, -9, 121, 160), (375, -2, 113, 154), (421, 1, 80, 121))
    p.brush("hem-glaze", "torso", "amber", 5.3, (17, 23), (-68, 52, 29, 36), (59, 67, 39, 44), (235, 50, 28, 34), off=-76, glaze=True)
    p.brush("neck", "neck", "skin", 6.7, (14, 17), (-19, 0, 45, 46), (48, 0, 49, 48), (77, -2, 46, 46))
    p.brush("cheek", "head", "skin", 7, (16, 19), (-65, -33, 45, 43), (-15, -23, 82, 69), (52, -12, 90, 75), (125, 1, 64, 59))
    p.brush("hair", "head", "hair", 7.3, (11, 15), (20, 53, 39, 53), (74, 32, 69, 71), (113, 11, 86, 76), (135, 5, 66, 61))
    p.brush("ponytail", "ponytail", "hair", 7.1, (10, 12), (-3, 0, 26, 23), (28, 4, 32, 27), (67, 9, 21, 17))
    p.brush("seat", "pelvis", "leg", 4, (19, 22), (-83, 3, 96, 124), (-6, 1, 108, 135), (59, 1, 100, 128))
    p.pair("jeans", "thigh", "leg", 2, (18, 22), (-3, 0, 78, 71), (104, 4, 86, 75), (250, 5, 69, 59), (390, 1, 54, 48))
    p.pair("shin", "shank", "leg", 2.2, (17, 18), (-3, 0, 54, 48), (96, -10, 61, 52), (230, -7, 48, 42), (396, 1, 37, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (12, 14), (-17, -73, 31, 37), (33, -39, 40, 43), (138, 18, 30, 43))
    p.pair("toe", "toe", "shoe", 2.5, (11, 14), (-31, 30, 26, 44), (17, 25, 23, 42), (48, 17, 16, 33))
    p.pair("sleeve", "arm", "top", 3, (20, 22), (-2, 0, 56, 52), (88, 2, 61, 56), (197, 2, 48, 44), (289, 0, 40, 38))
    p.pair("cuff", "forearm", "top", 3.2, (16, 17), (-2, 0, 41, 38), (77, 3, 45, 41), (227, 0, 30, 28))
    p.pair("palm", "hand", "skin", 6.5, (14, 17), (-1, 0, 28, 25), (59, 4, 36, 30), (137, 2, 23, 20))
    p.brush("daypack", "daypack", "pack", 4.7, (10, 15), (11, 53, 44, 101), (57, 59, 59, 126), (155, 60, 60, 127), (244, 59, 54, 117), (278, 54, 41, 91))
    p.brush("pocket", "daypack", "seam", 4.9, (12, 15), (31, 93, 22, 81), (74, 101, 25, 89), (142, 96, 18, 78), glaze=True)
    p.brush("phone", "phone", "glass", 7.8, (4, 4), (4, 0, 28, 5), (14, 0, 35, 6), (132, 0, 35, 6), (142, 0, 28, 5))
    p.stroke("reflection","phone","light",8,[(42,-15,6,3,3),(76,1,7,4,3),(102,15,6,3,3)])


def scale200(p):
    p.brush("fleece", "torso", "top", 5, (20, 27), (-104, -20, 102, 136), (2, -21, 110, 144), (142, -15, 111, 148), (301, -6, 121, 160), (418, 1, 81, 120))
    p.brush("cheek", "head", "skin", 7, (19, 20), (-70, -28, 45, 44), (-6, -21, 84, 70), (65, -9, 89, 76), (124, 0, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (13, 16), (28, 51, 41, 54), (83, 26, 75, 74), (133, 5, 68, 62))
    p.brush("ponytail", "ponytail", "hair", 7.1, (13, 13), (-3, 0, 26, 24), (33, 5, 31, 26), (64, 8, 21, 17))
    p.brush("seat", "pelvis", "leg", 4, (21, 23), (-84, 3, 97, 124), (2, 1, 107, 134), (58, 1, 100, 127))
    p.pair("jeans", "thigh", "leg", 2, (20, 23), (-3, 0, 78, 71), (121, 4, 85, 74), (388, 1, 54, 48))
    p.pair("shin", "shank", "leg", 2.2, (19, 19), (-3, 0, 54, 48), (108, -9, 61, 51), (394, 1, 37, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (14, 15), (-18, -72, 31, 37), (40, -35, 40, 44), (136, 17, 30, 43))
    p.pair("toe", "toe", "shoe", 2.5, (13, 15), (-31, 30, 27, 44), (23, 23, 22, 42), (46, 17, 16, 33))
    p.pair("sleeve", "arm", "top", 3, (22, 23), (-2, 0, 56, 52), (99, 2, 60, 55), (287, 0, 41, 39))
    p.pair("cuff", "forearm", "top", 3.2, (18, 18), (-2, 0, 41, 38), (86, 3, 44, 40), (224, 0, 30, 29))
    p.pair("palm", "hand", "skin", 6.5, (16, 19), (-1, 0, 28, 25), (67, 4, 35, 30), (135, 2, 23, 20))
    p.brush("daypack", "daypack", "pack", 4.7, (12, 16), (12, 54, 44, 101), (77, 60, 59, 127), (205, 60, 59, 124), (276, 54, 42, 93))
    p.brush("phone", "phone", "glass", 7.8, (5, 5), (5, 0, 29, 7), (18, 0, 35, 8), (130, 0, 35, 8), (141, 0, 29, 7))


def scale500(p):
    p.brush("fleece", "torso", "top", 5, (22, 28), (-106, -19, 101, 135), (26, -20, 109, 144), (173, -13, 114, 151), (311, -5, 121, 159), (414, 1, 83, 121))
    p.brush("cheek", "head", "skin", 7, (22, 21), (-77, -21, 45, 44), (1, -19, 84, 70), (73, -7, 88, 76), (123, 0, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (15, 18), (33, 50, 43, 54), (92, 20, 79, 76), (131, 5, 68, 61))
    p.brush("seat", "pelvis", "leg", 4, (23, 23), (-84, 3, 98, 124), (7, 1, 107, 134), (57, 1, 99, 127))
    p.pair("jeans", "thigh", "leg", 2, (22, 24), (-3, 0, 78, 71), (140, 4, 84, 74), (385, 1, 54, 49))
    p.pair("shin", "shank", "leg", 2.2, (20, 21), (-3, 0, 54, 48), (119, -9, 60, 51), (392, 1, 38, 38))
    p.pair("trainer", "foot", "shoe", 2.4, (15, 17), (-18, -71, 31, 38), (47, -33, 40, 44), (138, 18, 30, 44), (188, 45, 25, 36), (204, 55, 16, 30))
    p.pair("sleeve", "arm", "top", 3, (24, 25), (-2, 0, 56, 52), (114, 2, 60, 55), (284, 0, 41, 39))
    p.pair("cuff", "forearm", "top", 3.2, (19, 20), (-2, 0, 41, 38), (95, 3, 44, 40), (222, 0, 31, 29))
    p.pair("palm", "hand", "skin", 6.5, (17, 21), (-1, 0, 29, 25), (75, 4, 36, 30), (133, 2, 24, 21))
    p.brush("daypack", "daypack", "pack", 4.7, (14, 18), (13, 54, 45, 101), (95, 60, 60, 127), (219, 60, 57, 120), (273, 55, 43, 94))
    p.brush("phone", "phone", "glass", 7.8, (6, 7), (5, 0, 29, 9), (22, 0, 36, 10), (127, 0, 36, 10), (139, 0, 30, 9))


paint("person-taking-selfie", PALETTE, "toe-r",
      ["A dark phone floats at the end of one outstretched arm.","Ein dunkles Telefon steht am Ende eines ausgestreckten Arms."],
      ["The blue daypack counterbalances the long arm and lifted chin.","Der blaue Rucksack bildet ein Gegengewicht zum langen Arm und gehobenen Kinn."], [
    (50, scale50, [[[-182,-6],[17,0],[263,-9],[131,-36],[-124,-26]],[[-229,-7],[13,1],[235,-10],[112,-37],[-159,-28]],[[-183,-150],[33,-217],[262,-161],[148,-9],[-126,22]]],
     ["A white reflection cuts across the glass.","Eine weiße Reflexion durchzieht das Glas."],
     ["The ponytail and pack follow the upper body.","Zopf und Rucksack folgen dem Oberkörper."],
     ["Phone controls dissolve.","Bedienelemente entfallen."]),
    (100, scale100, [[[-192,-10],[26,0],[274,-15],[121,-51],[-134,-38]],[[-240,-9],[23,1],[245,-15],[102,-52],[-171,-39]],[[-193,-161],[45,-227],[274,-173],[136,3],[-138,33]]],
     ["The pack pocket and screen keep their own washes.","Rucksacktasche und Display behalten eigene Lasuren."],
     ["The outstretched wrist carries the whole phone.","Das ausgestreckte Handgelenk trägt das ganze Telefon."],
     ["Camera dots merge.","Kamerapunkte entfallen."]),
    (200, scale200, [[[-205,-15],[38,0],[287,-21],[109,-76],[-150,-55]],[[-254,-14],[35,1],[258,-22],[89,-77],[-185,-55]],[[-207,-174],[59,-242],[288,-186],[122,16],[-153,48]]],
     ["A small dark slab faces the raised chin.","Eine kleine dunkle Platte zeigt zum gehobenen Kinn."],
     ["The pack becomes a cool blue oval.","Der Rucksack wird zu einem kühlen blauen Oval."],
     ["The pocket disappears.","Die Vortasche entfällt."]),
    (500, scale500, [[[-223,-24],[54,0],[305,-32],[94,-110],[-168,-78]],[[-271,-23],[50,1],[276,-34],[74,-114],[-205,-79]],[[-224,-190],[76,-258],[303,-204],[105,32],[-170,66]]],
     ["A dark dot marks the end of a reaching ochre arm.","Ein dunkler Punkt markiert das Ende eines ockerfarbenen Arms."],
     ["The hand still carries its phone.","Die Hand trägt weiterhin ihr Telefon."],
     ["The ponytail merges.","Der Zopf verschmilzt."]),
])
