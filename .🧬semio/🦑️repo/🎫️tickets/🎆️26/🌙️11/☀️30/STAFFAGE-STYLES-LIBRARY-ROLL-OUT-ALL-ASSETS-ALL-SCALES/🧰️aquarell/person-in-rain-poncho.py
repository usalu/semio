"""🎨 A wind-filled ochre cape above a pair of tall rain boots."""
from brush_page import paint

PALETTE = {
    "cape": ("pvc-poncho", "yellow-ochre-pale", .84),
    "amber": ("pvc-poncho", "yellow-ochre", .63),
    "face": ("skin", "burnt-sienna-pale", .84),
    "pant": ("wool-trouser", "neutral-tint-pale", .78),
    "gum": ("rubber-boot", "sap-green", .54),
}


def scale50(p):
    p.brush("rain-cape", "torso", "cape", 6.6, (7, 14), (-616, -10, 266, 357), (-549, -9, 270, 361), (-284, -9, 252, 338), (-95, -9, 237, 318), (85, -10, 215, 287), (204, -12, 193, 261), (266, -8, 140, 183), (299, -8, 97, 128))
    p.brush("runoff", "torso", "amber", 6.8, (10, 20), (-598, 142, 36, 45), (-492, 153, 43, 48), (-298, 140, 39, 47), (-111, 109, 25, 32), (119, 59, 12, 16), off=-171, glaze=True)
    p.brush("face", "head", "face", 7.5, (13, 16), (-69, -64, 43, 44), (-32, -69, 63, 59), (28, -65, 67, 65), (81, -54, 55, 61), (110, -39, 33, 43))
    p.brush("storm-hood", "head", "cape", 7, (17, 21), (-87, 46, 93, 70), (-43, 45, 103, 87), (27, 42, 110, 101), (90, 11, 125, 110), (139, 9, 119, 99), (166, 30, 72, 65))
    p.pair("trousers", "thigh", "pant", 2, (21, 19), (11, 1, 86, 79), (99, 3, 95, 84), (302, 5, 72, 61), (433, 0, 58, 54))
    p.pair("knees", "shank", "pant", 2.2, (16, 20), (-6, 0, 61, 55), (64, -9, 69, 60), (164, -11, 65, 55))
    p.pair("welly", "shank", "gum", 2.6, (7, 15), (140, -6, 72, 64), (164, -9, 74, 63), (233, -9, 68, 59), (343, -4, 52, 48), (419, 0, 45, 45))
    p.pair("rubber-heel", "foot", "gum", 2.8, (12, 12), (-16, -80, 33, 41), (17, -58, 43, 46), (86, -20, 42, 50), (152, 11, 32, 48))
    p.pair("rubber-toe", "toe", "gum", 2.9, (11, 14), (-35, 35, 33, 50), (4, 34, 31, 51), (44, 27, 24, 44), (70, 22, 17, 32))
    p.pair("palm", "hand", "face", 4, (15, 19), (-3, 0, 31, 30), (47, 4, 41, 35), (96, 5, 37, 31), (150, 2, 24, 21))
    p.pencil_mm("hood-turn","head",[(-45,-55,-52),(7,-71,-66),(63,-82,-70),(109,-86,-61)],8)
    p.pencil_mm("water-seam","torso",[(-572,184,-228),(-331,157,-211),(-66,122,-196),(174,84,-163)],6.9)


def scale100(p):
    p.brush("rain-cape", "torso", "cape", 6.6, (8, 17), (-614, -11, 265, 356), (-518, -11, 267, 361), (-216, -10, 244, 329), (31, -10, 222, 296), (204, -9, 193, 260), (293, -8, 105, 143))
    p.brush("runoff", "torso", "amber", 6.8, (12, 22), (-594, 141, 37, 44), (-370, 147, 44, 47), (-165, 116, 31, 37), (101, 54, 13, 16), off=-171, glaze=True)
    p.brush("face", "head", "face", 7.5, (15, 19), (-65, -63, 43, 46), (-17, -68, 65, 57), (48, -62, 64, 65), (101, -44, 37, 48))
    p.brush("storm-hood", "head", "cape", 7, (17, 19), (-90, 47, 90, 68), (-35, 43, 105, 91), (55, 32, 115, 105), (117, 8, 121, 109), (164, 28, 76, 68))
    p.pair("trousers", "thigh", "pant", 2, (20, 22), (8, 1, 88, 78), (120, 4, 91, 82), (292, 5, 75, 63), (427, 0, 59, 54))
    p.pair("knees", "shank", "pant", 2.2, (17, 22), (-3, 1, 62, 55), (73, -10, 68, 59), (168, -10, 63, 55))
    p.pair("welly", "shank", "gum", 2.6, (8, 17), (141, -7, 72, 64), (184, -8, 73, 62), (299, -6, 56, 51), (419, 1, 45, 46))
    p.pair("rubber-heel", "foot", "gum", 2.8, (13, 15), (-17, -76, 34, 41), (32, -48, 46, 48), (106, -13, 40, 50), (153, 11, 32, 46))
    p.pair("rubber-toe", "toe", "gum", 2.9, (13, 14), (-34, 35, 32, 49), (12, 32, 29, 49), (66, 22, 18, 33))
    p.pair("palm", "hand", "face", 4, (15, 20), (0, 1, 31, 28), (61, 4, 41, 34), (148, 2, 25, 22))


def scale200(p):
    p.brush("rain-cape", "torso", "cape", 6.6, (8, 17), (-612, -10, 265, 354), (-467, -11, 261, 356), (-111, -10, 240, 323), (190, -11, 196, 265), (295, -7, 98, 141))
    p.brush("runoff", "torso", "amber", 6.8, (14, 24), (-592, 144, 36, 44), (-316, 145, 43, 43), (86, 56, 17, 20), off=-171, glaze=True)
    p.brush("face", "head", "face", 7.5, (16, 18), (-61, -60, 46, 46), (-13, -65, 65, 61), (65, -56, 59, 62), (102, -44, 39, 46))
    p.brush("storm-hood", "head", "cape", 7, (19, 19), (-88, 45, 90, 69), (-21, 42, 108, 93), (66, 25, 120, 108), (119, 9, 120, 107), (164, 31, 76, 69))
    p.pair("trousers", "thigh", "pant", 2, (18, 22), (30, 2, 86, 79), (168, 3, 87, 75), (426, 1, 62, 54))
    p.pair("knees", "shank", "pant", 2.2, (20, 21), (-3, 0, 60, 54), (78, -8, 66, 59), (166, -9, 62, 55))
    p.pair("welly", "shank", "gum", 2.6, (10, 16), (144, -6, 72, 64), (211, -9, 71, 61), (329, -4, 54, 49), (417, 1, 46, 44))
    p.pair("rubber-heel", "foot", "gum", 2.8, (13, 14), (-18, -74, 33, 41), (40, -43, 45, 49), (122, -2, 40, 49), (155, 12, 31, 48))
    p.pair("rubber-toe", "toe", "gum", 2.9, (12, 17), (-34, 35, 33, 49), (16, 32, 30, 48), (64, 22, 19, 33))
    p.pair("palm", "hand", "face", 4, (17, 20), (2, 0, 30, 29), (64, 4, 39, 34), (145, 1, 25, 21))


def scale500(p):
    p.brush("rain-cape", "torso", "cape", 6.6, (10, 18), (-611, -12, 262, 352), (-419, -12, 262, 354), (21, -11, 226, 302), (188, -10, 199, 261), (290, -8, 105, 146))
    p.brush("face", "head", "face", 7.5, (18, 16), (-57, -60, 48, 48), (-9, -65, 63, 57), (67, -56, 58, 63), (100, -45, 39, 45))
    p.brush("storm-hood", "head", "cape", 7, (20, 22), (-87, 45, 90, 67), (3, 38, 109, 96), (99, 11, 124, 111), (159, 25, 82, 72))
    p.pair("trousers", "thigh", "pant", 2, (23, 20), (68, 1, 79, 72), (218, 3, 80, 68), (423, 1, 59, 54))
    p.pair("knees", "shank", "pant", 2.2, (20, 24), (0, 1, 62, 54), (97, -8, 68, 57), (173, -9, 61, 54))
    p.pair("welly", "shank", "gum", 2.6, (12, 19), (149, -6, 72, 63), (232, -8, 68, 58), (416, 1, 44, 45))
    p.pair("rubber-heel", "foot", "gum", 2.8, (12, 16), (-18, -77, 33, 42), (49, -38, 46, 49), (140, 9, 37, 48), (208, 38, 28, 40), (242, 48, 18, 30))
    p.pair("palm", "hand", "face", 4, (18, 21), (3, 0, 31, 28), (68, 3, 39, 33), (142, 1, 25, 23))


paint("person-in-rain-poncho", PALETTE, "toe-r",
      ["Ochre runoff pools on the cape above green wellingtons.","Ocker sammelt sich am Cape über grünen Gummistiefeln."],
      ["The broad hem balances a small opening in the hood.","Der breite Saum steht einer kleinen Kapuzenöffnung gegenüber."], [
    (50, scale50, [[[-224,-8],[20,0],[282,-9],[115,-37],[-153,-33]],[[-335,-7],[20,1],[361,-9],[171,-42],[-224,-32]],[[-249,-226],[35,-304],[282,-203],[168,44],[-167,49]]],
     ["An amber side fold darkens the lower cape.","Eine bernsteinfarbene Seitenfalte verdunkelt das Cape."],
     ["The hood cups a small face.","Die Kapuze fasst das Gesicht ein."],
     ["Raindrops dissolve.","Regentropfen entfallen."]),
    (100, scale100, [[[-233,-9],[22,0],[293,-13],[107,-51],[-160,-42]],[[-343,-8],[25,1],[368,-14],[166,-54],[-231,-40]],[[-257,-236],[43,-315],[291,-211],[158,54],[-177,58]]],
     ["The ochre cape sweeps over the knees.","Das ockergelbe Cape reicht über die Knie."],
     ["Boot shafts carry the step.","Stiefelschäfte folgen dem Schritt."],
     ["Hood seams merge.","Kapuzennähte entfallen."]),
    (200, scale200, [[[-241,-14],[28,0],[303,-18],[98,-76],[-167,-53]],[[-351,-15],[33,1],[374,-21],[153,-81],[-238,-55]],[[-266,-245],[56,-324],[300,-222],[148,65],[-184,66]]],
     ["A yellow bell travels over two green boots.","Eine gelbe Glocke folgt grünen Stiefeln."],
     ["An amber stripe indicates the wet flank.","Ein Ockerstrich zeigt die nasse Flanke."],
     ["Cloth wrinkles disappear.","Stofffalten entfallen."]),
    (500, scale500, [[[-251,-23],[38,0],[319,-29],[88,-111],[-175,-79]],[[-362,-25],[44,1],[379,-34],[143,-119],[-245,-77]],[[-278,-257],[69,-337],[315,-237],[135,78],[-195,79]]],
     ["The hood rises above a gold triangle.","Die Kapuze erhebt sich über einem goldenen Dreieck."],
     ["Boot and toe share one wash.","Stiefel und Spitze teilen sich eine Lasur."],
     ["The side fold disappears.","Die Seitenfalte entfällt."]),
])
