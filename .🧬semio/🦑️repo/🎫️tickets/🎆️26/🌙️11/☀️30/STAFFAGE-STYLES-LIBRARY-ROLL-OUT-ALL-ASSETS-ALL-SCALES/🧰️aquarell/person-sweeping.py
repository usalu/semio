"""🎨 Ochre broom timber and a sage sweatshirt lean into a hallway stroke."""
from brush_page import paint

PALETTE = {
    "shirt": ("fleece-sweatshirt", "sap-green-pale", .79),
    "dark": ("fleece-sweatshirt", "sap-green", .54),
    "jean": ("denim", "neutral-tint-pale", .75),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .40),
    "wood": ("beech-handle", "yellow-ochre", .65),
    "block": ("beech-block", "burnt-sienna-pale", .81),
    "brush": ("pp-bristle", "neutral-tint", .50),
    "cap": ("pp-cap", "sepia", .43),
}


def scale50(p):
    p.brush("sweatshirt", "torso", "shirt", 5, (16, 23), (-232, -24, 105, 154), (-123, -32, 116, 162), (-14, -27, 114, 158), (119, -14, 127, 178), (213, -1, 121, 178), (265, -3, 79, 120))
    p.brush("flank", "torso", "dark", 5.3, (15, 21), (-204, 54, 30, 37), (-111, 70, 42, 45), (-8, 71, 41, 46), (113, 53, 33, 38), off=-99, glaze=True)
    p.brush("face", "head", "skin", 7, (15, 17), (-62, -34, 45, 43), (-26, -25, 80, 66), (39, -15, 94, 77), (90, -3, 84, 74), (129, 1, 62, 59))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-21, 0, 47, 47), (33, 1, 51, 50), (79, -2, 48, 46))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (25, 50, 40, 52), (68, 33, 68, 71), (106, 13, 87, 78), (137, 4, 66, 61))
    p.brush("seat", "pelvis", "jean", 4, (17, 21), (-85, 4, 102, 127), (-15, 2, 114, 141), (63, 1, 105, 133))
    p.pair("jeans", "thigh", "jean", 2, (16, 21), (-3, 0, 82, 76), (92, 3, 92, 80), (221, 5, 80, 69), (392, 1, 57, 51))
    p.pair("taper", "shank", "jean", 2.2, (15, 17), (-3, 1, 57, 51), (82, -11, 66, 56), (193, -9, 55, 47), (397, 1, 39, 39))
    p.pair("canvas", "foot", "shoe", 2.5, (12, 13), (-18, -74, 33, 39), (23, -46, 42, 45), (92, -4, 40, 49), (141, 18, 31, 45))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-32, 30, 28, 46), (7, 28, 26, 46), (50, 18, 17, 35))
    p.pair("sleeve", "arm", "shirt", 3, (19, 21), (-2, 0, 60, 55), (72, 2, 64, 59), (173, 2, 54, 49), (291, 0, 43, 40))
    p.pair("cuff", "forearm", "shirt", 3.2, (14, 16), (-2, 0, 43, 41), (63, 4, 48, 44), (146, 2, 40, 36), (228, 0, 31, 30))
    p.pair("grip", "hand", "skin", 7.2, (12, 15), (-1, 0, 29, 25), (44, 4, 37, 32), (95, 6, 34, 29), (140, 2, 23, 20))
    p.brush("shaft", "broom", "wood", 6.5, (3, 5), (-391, 0, 13, 13), (-185, 0, 13, 13), (237, 0, 14, 13), (725, 0, 14, 13), (1048, 0, 13, 13))
    p.brush("hanger", "broom", "cap", 6.6, (3, 3), (-399, 0, 15, 15), (-395, 0, 17, 17), (-383, 0, 15, 15))
    p.brush("timber", "broom-head", "block", 6.7, (3, 3), (2, 0, 28, 158), (8, 0, 33, 183), (31, 0, 34, 186), (38, 0, 31, 181))
    p.brush("bristles", "broom-head", "brush", 6.6, (2, 3), (37, 0, 29, 173), (55, 0, 33, 182), (77, 0, 36, 191), (104, 0, 39, 198))
    for name,w in [("one",-150),("two",-80),("three",-15),("four",57),("five",138)]:
        p.pencil_mm("tuft-"+name,"broom-head",[(51,-30,w),(78,-33,w*1.04),(101,-38,w*1.08)],6.9)


def scale100(p):
    p.brush("sweatshirt", "torso", "shirt", 5, (18, 24), (-233, -24, 106, 154), (-96, -31, 115, 161), (71, -21, 121, 169), (203, -2, 124, 179), (264, -3, 80, 121))
    p.brush("flank", "torso", "dark", 5.3, (18, 22), (-201, 56, 31, 37), (-65, 72, 43, 45), (109, 54, 34, 37), off=-99, glaze=True)
    p.brush("face", "head", "skin", 7, (16, 19), (-64, -32, 46, 43), (-12, -24, 83, 70), (60, -10, 91, 78), (128, 1, 64, 59))
    p.brush("neck", "neck", "skin", 6.7, (14, 16), (-20, 0, 47, 47), (43, 1, 51, 49), (79, -2, 48, 46))
    p.brush("hair", "head", "hair", 7.3, (11, 14), (28, 50, 40, 53), (80, 27, 73, 73), (115, 10, 87, 77), (135, 4, 66, 61))
    p.brush("seat", "pelvis", "jean", 4, (19, 22), (-86, 4, 103, 127), (-4, 2, 114, 140), (62, 1, 105, 132))
    p.pair("jeans", "thigh", "jean", 2, (18, 22), (-3, 0, 83, 75), (107, 4, 91, 79), (254, 5, 74, 63), (390, 1, 58, 51))
    p.pair("taper", "shank", "jean", 2.2, (17, 18), (-3, 1, 57, 51), (97, -11, 65, 56), (230, -7, 51, 45), (397, 1, 40, 39))
    p.pair("canvas", "foot", "shoe", 2.5, (13, 14), (-18, -74, 33, 39), (32, -40, 42, 46), (139, 18, 32, 45))
    p.pair("toe", "toe", "shoe", 2.6, (11, 14), (-32, 31, 28, 47), (16, 26, 24, 44), (49, 18, 17, 35))
    p.pair("sleeve", "arm", "shirt", 3, (20, 23), (-2, 0, 60, 55), (89, 2, 64, 59), (200, 2, 51, 47), (289, 0, 43, 41))
    p.pair("cuff", "forearm", "shirt", 3.2, (16, 17), (-2, 0, 43, 41), (76, 4, 48, 44), (226, 0, 31, 30))
    p.pair("grip", "hand", "skin", 7.2, (14, 17), (-1, 0, 29, 26), (59, 4, 38, 32), (138, 2, 24, 21))
    p.brush("shaft", "broom", "wood", 6.5, (4, 5), (-393, 0, 14, 14), (-164, 0, 14, 14), (486, 0, 15, 14), (1047, 0, 14, 14))
    p.brush("hanger", "broom", "cap", 6.6, (4, 4), (-398, 0, 16, 16), (-390, 0, 18, 17), (-382, 0, 16, 16))
    p.brush("timber", "broom-head", "block", 6.7, (4, 4), (3, 0, 29, 160), (12, 0, 34, 186), (37, 0, 32, 182))
    p.brush("bristles", "broom-head", "brush", 6.6, (3, 4), (36, 0, 30, 172), (67, 0, 35, 187), (104, 0, 39, 198))


def scale200(p):
    p.brush("sweatshirt", "torso", "shirt", 5, (20, 26), (-234, -24, 105, 153), (-64, -28, 114, 159), (118, -14, 126, 174), (211, -2, 122, 177), (261, -3, 82, 121))
    p.brush("face", "head", "skin", 7, (19, 20), (-70, -28, 45, 44), (-6, -22, 85, 71), (68, -8, 90, 77), (125, 1, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (13, 16), (33, 49, 42, 55), (89, 22, 78, 75), (133, 5, 68, 62))
    p.brush("seat", "pelvis", "jean", 4, (21, 23), (-86, 3, 102, 127), (1, 1, 114, 139), (60, 1, 105, 131))
    p.pair("jeans", "thigh", "jean", 2, (20, 23), (-3, 0, 83, 75), (126, 4, 90, 79), (388, 1, 58, 52))
    p.pair("taper", "shank", "jean", 2.2, (19, 19), (-3, 0, 57, 51), (111, -10, 65, 55), (395, 1, 40, 40))
    p.pair("canvas", "foot", "shoe", 2.5, (14, 16), (-18, -73, 33, 40), (42, -35, 42, 47), (138, 17, 32, 45))
    p.pair("toe", "toe", "shoe", 2.6, (13, 15), (-32, 31, 28, 46), (23, 24, 23, 43), (47, 18, 17, 35))
    p.pair("sleeve", "arm", "shirt", 3, (22, 24), (-2, 0, 60, 55), (100, 2, 63, 58), (287, 0, 43, 41))
    p.pair("cuff", "forearm", "shirt", 3.2, (18, 18), (-2, 0, 43, 41), (86, 3, 47, 43), (224, 0, 32, 30))
    p.pair("grip", "hand", "skin", 7.2, (15, 19), (-1, 0, 30, 26), (69, 4, 37, 32), (135, 2, 24, 21))
    p.brush("shaft", "broom", "wood", 6.5, (5, 6), (-394, 0, 16, 15), (270, 0, 17, 16), (1045, 0, 16, 16))
    p.brush("timber", "broom-head", "block", 6.7, (5, 5), (4, 0, 30, 161), (18, 0, 35, 185), (35, 0, 33, 181))
    p.brush("bristles", "broom-head", "brush", 6.6, (4, 5), (35, 0, 30, 173), (74, 0, 36, 190), (104, 0, 40, 197))


def scale500(p):
    p.brush("sweatshirt", "torso", "shirt", 5, (22, 27), (-234, -24, 106, 153), (-43, -27, 115, 159), (146, -10, 127, 178), (214, -1, 120, 176), (260, -2, 83, 121))
    p.brush("face", "head", "skin", 7, (22, 21), (-75, -22, 46, 44), (0, -20, 85, 71), (75, -6, 89, 77), (124, 1, 66, 61))
    p.brush("hair", "head", "hair", 7.3, (15, 17), (39, 49, 43, 55), (95, 19, 80, 76), (131, 6, 69, 62))
    p.brush("seat", "pelvis", "jean", 4, (23, 23), (-86, 3, 103, 128), (6, 1, 114, 139), (59, 1, 105, 130))
    p.pair("jeans", "thigh", "jean", 2, (22, 24), (-3, 0, 82, 75), (143, 4, 89, 79), (385, 1, 58, 52))
    p.pair("taper", "shank", "jean", 2.2, (20, 21), (-2, 0, 58, 51), (119, -9, 64, 55), (393, 1, 41, 40))
    p.pair("canvas", "foot", "shoe", 2.5, (15, 17), (-19, -73, 33, 40), (48, -34, 42, 47), (140, 18, 32, 46), (194, 47, 26, 38), (209, 57, 17, 31))
    p.pair("sleeve", "arm", "shirt", 3, (24, 25), (-2, 0, 60, 55), (115, 2, 63, 58), (284, 0, 44, 41))
    p.pair("cuff", "forearm", "shirt", 3.2, (19, 20), (-2, 0, 43, 41), (94, 3, 47, 43), (222, 0, 32, 31))
    p.pair("grip", "hand", "skin", 7.2, (17, 20), (-1, 0, 30, 26), (78, 4, 37, 32), (133, 2, 25, 22))
    p.brush("shaft", "broom", "wood", 6.5, (6, 8), (-393, 0, 19, 18), (388, 0, 20, 19), (1043, 0, 19, 18))
    p.brush("bristles", "broom-head", "brush", 6.6, (4, 6), (4, 0, 31, 164), (36, 0, 35, 181), (74, 0, 39, 192), (103, 0, 40, 196))


paint("person-sweeping", PALETTE, "toe-r",
      ["A pale timber handle leads the sweep across the floor.","Ein heller Holzstiel führt den Schwung über den Boden."],
      ["The lower hand holds the shaft while bristles spread across the floor.","Die untere Hand führt den Stiel und die Borsten fächern über den Boden."], [
    (50, scale50, [[[-222,-6],[17,0],[651,-9],[476,-37],[-144,-26]],[[-261,-6],[10,0],[311,-9],[124,-37],[-177,-28]],[[-217,-179],[158,-266],[699,-182],[678,12],[69,85],[-182,63]]],
     ["Dark bristle tufts stand below the warm timber.","Dunkle Borstenbüschel stehen unter warmem Holz."],
     ["A thin dark cap closes the handle.","Eine schmale dunkle Kappe schließt den Stiel."],
     ["Individual fibres dissolve.","Einzelne Fasern entfallen."]),
    (100, scale100, [[[-233,-9],[26,0],[664,-13],[455,-52],[-158,-37]],[[-275,-9],[21,1],[323,-14],[114,-52],[-190,-39]],[[-229,-192],[172,-281],[712,-196],[689,24],[54,97],[-197,76]]],
     ["The ochre shaft divides two green sleeves.","Der ockerfarbene Stiel trennt zwei grüne Ärmel."],
     ["The head remains a separate timber and bristle wash.","Der Kopf behält getrennte Holz- und Borstenlasuren."],
     ["The fine bristle grooves fade.","Die feinen Borstenfurchen entfallen."]),
    (200, scale200, [[[-246,-14],[37,0],[681,-20],[437,-77],[-172,-53]],[[-289,-14],[34,1],[337,-21],[101,-77],[-206,-55]],[[-244,-209],[188,-297],[730,-213],[703,40],[36,115],[-212,94]]],
     ["A broad dark fan marks floor contact.","Ein breiter dunkler Fächer zeigt den Bodenkontakt."],
     ["The shaft thickens to hold the gesture at scale.","Der Stiel wird für den Maßstab stärker."],
     ["The hanging cap disappears.","Die Hängekappe entfällt."]),
    (500, scale500, [[[-262,-23],[53,0],[701,-31],[413,-111],[-190,-77]],[[-307,-23],[48,1],[355,-33],[87,-112],[-225,-80]],[[-264,-229],[210,-319],[751,-237],[724,62],[13,138],[-233,116]]],
     ["A long ochre slash links fists and floor.","Ein langer Ockerstrich verbindet Fäuste und Boden."],
     ["The block and bristles share one dark mark.","Klotz und Borsten teilen einen dunklen Fleck."],
     ["Timber grain dissolves.","Holzmaserung entfällt."]),
])
