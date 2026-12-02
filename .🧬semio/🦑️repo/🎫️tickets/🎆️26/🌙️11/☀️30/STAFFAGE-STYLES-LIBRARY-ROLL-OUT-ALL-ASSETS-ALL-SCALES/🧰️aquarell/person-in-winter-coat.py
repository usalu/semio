"""🎨 A quilted indigo parka with a red wool scarf and heavy umber boots."""
from brush_page import paint

PALETTE = {
    "down": ("down-parka", "shadow-blue", .78),
    "quilt": ("down-parka", "neutral-tint", .52),
    "scarf": ("wool-scarf", "alizarin", .62),
    "hat": ("knit-wool", "neutral-tint-pale", .75),
    "mitt": ("knit-glove", "sepia", .44),
    "skin": ("skin", "burnt-sienna-pale", .80),
    "trouser": ("wool-trouser", "neutral-tint-pale", .74),
    "boot": ("nubuck-boot", "burnt-sienna", .61),
}


def scale50(p):
    p.brush("parka", "torso", "down", 5, (17, 22), (-191, 1, 135, 182), (-83, 1, 146, 193), (26, -9, 143, 199), (103, -6, 154, 215), (205, 3, 155, 227), (258, 3, 130, 204), (289, 2, 94, 153))
    p.brush("quilt-shadow", "torso", "quilt", 5.2, (17, 23), (-152, 80, 40, 44), (-62, 89, 47, 51), (35, 83, 44, 47), (162, 70, 37, 44), (222, 55, 26, 34), off=-106, glaze=True)
    p.pair("skirt", "thigh", "down", 3.9, (11, 10), (-109, 2, 127, 99), (-16, 0, 147, 109), (107, 1, 150, 112), (249, 0, 157, 118), (381, 1, 166, 121))
    p.brush("skirt-centre", "pelvis", "down", 4.1, (10, 13), (-391, 0, 161, 75), (-290, -2, 156, 80), (-164, 0, 147, 86), (25, 1, 134, 91))
    p.pair("trousers", "shank", "trouser", 2, (18, 20), (-18, 0, 57, 51), (77, -9, 65, 57), (189, -8, 58, 51), (277, -4, 48, 46))
    p.pair("lined-boot", "shank", "boot", 2.4, (9, 15), (234, 2, 73, 62), (261, 3, 77, 65), (322, 4, 73, 61), (454, 2, 55, 49))
    p.pair("heel", "foot", "boot", 2.6, (14, 17), (-19, -79, 38, 43), (22, -54, 45, 48), (95, -13, 42, 52), (151, 13, 35, 48))
    p.pair("toe", "toe", "boot", 2.7, (12, 15), (-36, 36, 33, 51), (3, 35, 32, 51), (43, 27, 24, 44), (63, 21, 17, 34))
    p.pair("puff-sleeve", "arm", "down", 5.4, (23, 23), (-10, 0, 71, 68), (59, 3, 79, 73), (142, 2, 74, 68), (230, 1, 62, 61), (306, 0, 55, 51))
    p.pair("cuff", "forearm", "down", 5.6, (16, 15), (-5, 1, 56, 52), (64, 5, 60, 55), (141, 3, 52, 48), (234, 0, 42, 39))
    p.pair("mitten", "hand", "mitt", 6, (14, 20), (-8, 0, 37, 33), (47, 4, 45, 39), (109, 6, 40, 35), (154, 1, 25, 24))
    p.brush("scarf", "neck", "scarf", 6.7, (11, 15), (-22, 10, 89, 92), (8, 8, 105, 104), (43, 5, 107, 105), (77, 7, 93, 95))
    p.brush("cheek", "head", "skin", 7, (14, 18), (-67, -35, 54, 48), (-27, -26, 83, 69), (33, -17, 95, 80), (84, -4, 85, 76), (115, 1, 68, 63))
    p.brush("beanie", "head", "hat", 7.3, (7, 12), (48, -1, 105, 82), (63, -1, 114, 86), (78, 0, 112, 86), (117, 1, 101, 77), (146, 6, 78, 58), (160, 10, 41, 34))
    for name,u in [("low",-74),("middle",17),("upper",117)]:
        p.pencil_mm("baffle-"+name,"torso",[(u,-83,-164),(u-11,-138,-73),(u-15,-147,8),(u-9,-125,111),(u,-79,175)],6)


def scale100(p):
    p.brush("parka", "torso", "down", 5, (18, 24), (-191, 1, 132, 180), (-63, 1, 147, 193), (109, -4, 151, 213), (211, 2, 154, 226), (280, 3, 99, 160))
    p.brush("quilt-shadow", "torso", "quilt", 5.2, (21, 25), (-153, 80, 40, 43), (-38, 91, 46, 51), (67, 81, 44, 46), (204, 61, 31, 37), off=-106, glaze=True)
    p.pair("skirt", "thigh", "down", 3.9, (12, 12), (-111, 2, 129, 99), (27, 1, 149, 110), (202, 1, 154, 115), (381, 2, 165, 122))
    p.brush("skirt-centre", "pelvis", "down", 4.1, (11, 14), (-390, 0, 161, 73), (-231, 0, 153, 79), (-43, 2, 140, 87), (29, 2, 132, 90))
    p.pair("trousers", "shank", "trouser", 2, (20, 19), (-19, 0, 59, 52), (95, -9, 64, 56), (269, -4, 49, 46))
    p.pair("lined-boot", "shank", "boot", 2.4, (10, 18), (232, 2, 74, 63), (264, 3, 77, 65), (346, 3, 69, 59), (454, 2, 55, 49))
    p.pair("heel", "foot", "boot", 2.6, (14, 18), (-19, -78, 37, 42), (27, -49, 46, 49), (109, -7, 42, 52), (151, 13, 34, 48))
    p.pair("toe", "toe", "boot", 2.7, (13, 16), (-35, 35, 33, 50), (12, 32, 30, 50), (64, 22, 18, 33))
    p.pair("puff-sleeve", "arm", "down", 5.4, (24, 25), (-11, 0, 70, 67), (69, 3, 78, 73), (170, 2, 69, 64), (305, 0, 55, 53))
    p.pair("cuff", "forearm", "down", 5.6, (18, 18), (-4, 0, 56, 52), (76, 4, 59, 55), (232, 0, 44, 40))
    p.pair("mitten", "hand", "mitt", 6, (15, 22), (-7, 0, 36, 32), (66, 4, 45, 39), (150, 1, 28, 25))
    p.brush("scarf", "neck", "scarf", 6.7, (13, 16), (-24, 9, 91, 93), (17, 7, 107, 105), (50, 5, 104, 104), (77, 7, 92, 94))
    p.brush("cheek", "head", "skin", 7, (16, 18), (-65, -34, 54, 48), (-17, -24, 87, 73), (49, -14, 94, 80), (116, 1, 70, 62))
    p.brush("beanie", "head", "hat", 7.3, (8, 15), (49, -1, 103, 81), (69, -1, 113, 86), (96, 1, 108, 81), (143, 6, 79, 59), (157, 11, 43, 35))
    p.pencil_mm("chest-baffle","torso",[(100,-89,-167),(89,-141,-68),(87,-148,21),(95,-111,149)],6)


def scale200(p):
    p.brush("parka", "torso", "down", 5, (22, 27), (-194, 0, 131, 181), (-48, -2, 148, 193), (142, -4, 154, 219), (220, 4, 150, 222), (280, 4, 102, 157))
    p.pair("skirt", "thigh", "down", 3.9, (14, 12), (-108, 3, 129, 101), (44, 0, 149, 110), (239, 0, 157, 117), (380, 1, 165, 122))
    p.brush("skirt-centre", "pelvis", "down", 4.1, (12, 15), (-389, 0, 160, 74), (-178, 0, 150, 82), (26, 2, 134, 88))
    p.pair("trousers", "shank", "trouser", 2, (21, 23), (-17, 0, 58, 51), (108, -8, 65, 56), (264, -4, 50, 45))
    p.pair("lined-boot", "shank", "boot", 2.4, (13, 18), (235, 2, 75, 63), (274, 3, 76, 64), (452, 2, 55, 49))
    p.pair("heel", "foot", "boot", 2.6, (16, 18), (-20, -78, 38, 43), (37, -43, 46, 50), (148, 11, 35, 48))
    p.pair("toe", "toe", "boot", 2.7, (14, 18), (-35, 35, 33, 50), (17, 31, 30, 49), (60, 22, 19, 33))
    p.pair("puff-sleeve", "arm", "down", 5.4, (25, 24), (-9, 0, 71, 68), (81, 2, 77, 72), (187, 2, 68, 64), (305, 0, 54, 52))
    p.pair("cuff", "forearm", "down", 5.6, (19, 18), (-5, 0, 56, 51), (81, 4, 59, 55), (232, 1, 44, 41))
    p.pair("mitten", "hand", "mitt", 6, (17, 23), (-8, 0, 36, 33), (68, 3, 45, 39), (149, 1, 28, 25))
    p.brush("scarf", "neck", "scarf", 6.7, (14, 19), (-25, 9, 89, 92), (27, 6, 107, 104), (76, 7, 94, 96))
    p.brush("cheek", "head", "skin", 7, (18, 19), (-62, -33, 55, 49), (-8, -23, 86, 74), (57, -12, 93, 79), (115, 0, 69, 64))
    p.brush("beanie", "head", "hat", 7.3, (10, 15), (51, -1, 104, 81), (77, -1, 112, 85), (117, 2, 98, 75), (155, 10, 50, 39))


def scale500(p):
    p.brush("parka", "torso", "down", 5, (24, 28), (-198, 1, 133, 183), (-29, -2, 146, 195), (162, 1, 155, 222), (219, 3, 149, 220), (277, 4, 105, 159))
    p.pair("skirt", "thigh", "down", 3.9, (17, 15), (-110, 3, 130, 100), (73, 1, 150, 112), (237, 1, 156, 117), (379, 2, 163, 121))
    p.brush("skirt-centre", "pelvis", "down", 4.1, (15, 19), (-382, 0, 157, 74), (-182, 0, 148, 80), (25, 1, 133, 88))
    p.pair("trousers", "shank", "trouser", 2, (22, 25), (-18, 0, 57, 50), (114, -9, 65, 56), (261, -3, 50, 46))
    p.pair("lined-boot", "shank", "boot", 2.4, (14, 21), (237, 2, 74, 63), (285, 3, 75, 64), (451, 2, 56, 49))
    p.pair("heel", "foot", "boot", 2.6, (17, 20), (-20, -77, 38, 42), (39, -43, 47, 50), (151, 14, 36, 49), (228, 45, 23, 36))
    p.pair("puff-sleeve", "arm", "down", 5.4, (26, 26), (-11, 0, 71, 68), (90, 3, 77, 73), (302, 0, 55, 54))
    p.pair("cuff", "forearm", "down", 5.6, (19, 21), (-5, 0, 56, 51), (84, 4, 58, 54), (229, 0, 44, 41))
    p.pair("mitten", "hand", "mitt", 6, (18, 23), (-7, 0, 36, 33), (75, 4, 45, 38), (148, 1, 27, 25))
    p.brush("scarf", "neck", "scarf", 6.7, (16, 18), (-26, 9, 91, 93), (31, 6, 106, 103), (76, 8, 94, 94))
    p.brush("cheek", "head", "skin", 7, (20, 20), (-61, -31, 55, 48), (2, -20, 88, 75), (69, -9, 89, 80), (112, 0, 70, 65))
    p.brush("beanie", "head", "hat", 7.3, (12, 18), (53, -1, 105, 81), (81, 0, 111, 85), (125, 4, 92, 70), (152, 10, 53, 42))


paint("person-in-winter-coat", PALETTE, "toe-r",
      ["Cool indigo quilting wraps around a red scarf.","Kühles Indigoblau umschließt den roten Schal."],
      ["The knee-length skirt parts over the stepping thighs.","Der knielange Saum öffnet sich über den schreitenden Beinen."], [
    (50, scale50, [[[-206,-7],[13,0],[298,-8],[161,-40],[-132,-28]],[[-229,-5],[5,0],[264,-10],[148,-41],[-163,-29]],[[-195,-147],[48,-225],[294,-156],[172,-20],[-143,27]]],
     ["A crimson scarf rests on stitched indigo down.","Ein karmesinroter Schal liegt auf gesteppter indigoblauer Daune."],
     ["The dark side wash describes the padded ribs.","Eine dunkle Seitenlasur beschreibt die Wülste."],
     ["Individual fibres disappear.","Einzelne Fasern entfallen."]),
    (100, scale100, [[[-216,-10],[20,0],[308,-13],[149,-54],[-145,-38]],[[-240,-8],[13,1],[271,-14],[140,-54],[-175,-39]],[[-204,-154],[54,-235],[302,-164],[167,-10],[-151,36]]],
     ["The pale beanie sits above a red collar.","Eine helle Mütze sitzt über einem roten Kragen."],
     ["Long sections unite the padded chest.","Lange Abschnitte verbinden die gepolsterte Brust."],
     ["Hat ribbing merges.","Das Mützenbündchen geht auf."]),
    (200, scale200, [[[-226,-14],[30,0],[319,-18],[137,-78],[-155,-53]],[[-250,-13],[26,1],[278,-21],[128,-79],[-185,-56]],[[-214,-164],[64,-247],[311,-172],[158,0],[-164,47]]],
     ["The skirt divides at the knee.","Der Saum teilt sich am Knie."],
     ["The boots retain a separate shaft.","Die Stiefel behalten eigene Schäfte."],
     ["Quilting merges.","Steppnähte entfallen."]),
    (500, scale500, [[[-239,-23],[43,0],[332,-29],[124,-116],[-169,-79]],[[-263,-22],[41,1],[288,-32],[116,-116],[-199,-80]],[[-228,-176],[78,-258],[326,-186],[144,15],[-178,60]]],
     ["Indigo skirt and red throat mark the walker.","Indigosaum und roter Hals kennzeichnen die Figur."],
     ["One broad wash carries each foot.","Eine breite Lasur trägt jeden Fuß."],
     ["Toe seams disappear.","Zehennähte entfallen."]),
])
