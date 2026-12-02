"""🎨 A rose knit sweater rounds over a separately moving abdomen."""
from brush_page import paint

PALETTE = {
    "knit": ("knit-wool-sweater", "alizarin-pale", .81),
    "rib": ("knit-wool-sweater", "alizarin", .59),
    "leg": ("stretch-leggings", "neutral-tint", .57),
    "boot": ("leather-ankle-boot", "burnt-sienna", .57),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .44),
}


def scale50(p):
    p.brush("knit", "torso", "knit", 5, (16, 23), (-293, 17, 128, 187), (-206, 8, 134, 193), (-84, -20, 125, 179), (36, -27, 126, 185), (150, -16, 130, 196), (227, -2, 118, 184), (267, 4, 86, 129))
    p.brush("belly", "belly", "knit", 5.2, (12, 7), (78, 9, 133, 151), (120, 10, 166, 178), (163, 7, 172, 177), (210, 2, 149, 154), (247, -5, 119, 124), (272, -10, 78, 82), (286, -12, 42, 45))
    p.brush("bottom-rib", "torso", "rib", 5.4, (6, 8), (-298, 21, 130, 188), (-285, 18, 135, 194), (-263, 16, 136, 193), (-248, 15, 131, 189))
    p.brush("seat", "pelvis", "leg", 4, (17, 21), (-86, 0, 99, 129), (-12, 0, 109, 138), (60, 0, 104, 132))
    p.pair("leggings", "thigh", "leg", 2, (17, 20), (-3, 0, 80, 74), (83, 3, 88, 77), (209, 5, 75, 64), (385, 0, 55, 49))
    p.pair("calf", "shank", "leg", 2.2, (14, 17), (-4, 0, 55, 49), (81, -10, 62, 54), (192, -8, 52, 45), (390, 0, 37, 37))
    p.pair("ankle", "shank", "boot", 2.4, (7, 12), (288, 0, 46, 43), (302, 0, 49, 44), (347, 0, 46, 42), (405, 0, 40, 39))
    p.pair("boot-foot", "foot", "boot", 2.5, (12, 13), (-22, -66, 31, 37), (20, -43, 40, 44), (86, -4, 38, 46), (132, 22, 29, 44))
    p.pair("toe", "toe", "boot", 2.6, (10, 12), (-31, 28, 26, 45), (10, 25, 24, 44), (58, 17, 16, 34))
    p.pair("sleeve", "arm", "knit", 5.6, (18, 21), (-4, 0, 60, 57), (65, 0, 65, 61), (175, 0, 55, 50), (290, 0, 43, 41))
    p.pair("cuff", "forearm", "knit", 5.8, (15, 16), (-2, 0, 44, 41), (60, 3, 47, 44), (140, 2, 39, 37), (226, 0, 31, 30))
    p.pair("hands", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 26), (47, 4, 36, 32), (95, 5, 33, 28), (141, 0, 23, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 47, 47), (34, 0, 50, 48), (86, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (15, 17), (-60, -31, 45, 43), (-19, -23, 76, 65), (40, -15, 89, 75), (91, -4, 83, 73), (123, 0, 64, 58))
    p.brush("hair", "head", "hair", 7.3, (10, 14), (-52, 58, 25, 64), (-14, 59, 39, 74), (44, 48, 54, 76), (94, 20, 86, 80), (140, 5, 68, 60))
    p.pencil_mm("knit-crease","belly",[(144,-127,-85),(189,-114,-67),(235,-90,-48)],5.4)
    p.pencil_mm("shoulder-seam","torso",[(144,-67,-163),(179,-31,-183),(206,5,-177)],5.3)


def scale100(p):
    p.brush("knit", "torso", "knit", 5, (16, 23), (-294, 16, 128, 186), (-165, 0, 131, 189), (-21, -26, 125, 181), (121, -17, 130, 194), (216, -3, 122, 189), (267, 4, 86, 130))
    p.brush("belly", "belly", "knit", 5.2, (12, 7), (80, 8, 134, 150), (134, 9, 170, 180), (185, 5, 166, 170), (236, -3, 129, 136), (272, -10, 78, 81), (285, -12, 44, 47))
    p.brush("bottom-rib", "torso", "rib", 5.4, (6, 8), (-296, 21, 130, 188), (-279, 18, 136, 194), (-248, 15, 131, 189))
    p.brush("seat", "pelvis", "leg", 4, (17, 21), (-86, 0, 99, 129), (1, 0, 109, 139), (59, 0, 104, 131))
    p.pair("leggings", "thigh", "leg", 2, (17, 20), (-3, 0, 80, 74), (106, 3, 88, 77), (253, 5, 70, 60), (383, 0, 55, 49))
    p.pair("calf", "shank", "leg", 2.2, (14, 17), (-4, 0, 55, 49), (96, -10, 62, 54), (388, 0, 37, 37))
    p.pair("ankle", "shank", "boot", 2.4, (7, 12), (289, 0, 47, 43), (312, 0, 49, 44), (404, 0, 40, 39))
    p.pair("boot-foot", "foot", "boot", 2.5, (12, 13), (-22, -66, 31, 37), (37, -33, 41, 44), (132, 22, 30, 44))
    p.pair("toe", "toe", "boot", 2.6, (10, 12), (-31, 28, 26, 45), (22, 23, 23, 43), (57, 17, 16, 34))
    p.pair("sleeve", "arm", "knit", 5.6, (18, 21), (-4, 0, 60, 57), (83, 0, 65, 61), (201, 0, 52, 47), (287, 0, 43, 41))
    p.pair("cuff", "forearm", "knit", 5.8, (15, 16), (-2, 0, 44, 41), (76, 3, 47, 44), (224, 0, 31, 30))
    p.pair("hands", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 26), (59, 4, 37, 32), (139, 0, 23, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 47, 47), (48, 0, 50, 48), (84, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (15, 17), (-62, -30, 45, 43), (0, -20, 82, 69), (67, -9, 88, 75), (122, 0, 65, 58))
    p.brush("hair", "head", "hair", 7.3, (10, 14), (-52, 58, 25, 64), (1, 57, 42, 74), (63, 39, 64, 77), (111, 12, 86, 78), (139, 5, 67, 60))
    p.pencil_mm("knit-crease","belly",[(152,-125,-81),(199,-109,-62),(239,-86,-47)],5.4)


def scale200(p):
    p.brush("knit", "torso", "knit", 5, (16, 23), (-293, 16, 127, 185), (-124, -10, 128, 184), (51, -25, 126, 186), (178, -10, 129, 196), (264, 4, 88, 133))
    p.brush("belly", "belly", "knit", 5.2, (12, 7), (83, 8, 136, 150), (148, 8, 171, 180), (206, 2, 152, 159), (260, -9, 101, 108), (284, -12, 46, 48))
    p.brush("bottom-rib", "torso", "rib", 5.4, (6, 8), (-294, 20, 131, 189), (-272, 17, 136, 194), (-247, 15, 132, 190))
    p.brush("seat", "pelvis", "leg", 4, (17, 21), (-86, 0, 99, 128), (9, 0, 109, 138), (58, 0, 103, 131))
    p.pair("leggings", "thigh", "leg", 2, (17, 20), (-3, 0, 80, 74), (124, 4, 86, 76), (380, 0, 56, 50))
    p.pair("calf", "shank", "leg", 2.2, (14, 17), (-4, 0, 55, 49), (109, -9, 61, 53), (386, 0, 38, 37))
    p.pair("ankle", "shank", "boot", 2.4, (7, 12), (291, 0, 47, 43), (326, 0, 48, 44), (402, 0, 41, 39))
    p.pair("boot-foot", "foot", "boot", 2.5, (12, 13), (-22, -66, 31, 38), (46, -28, 41, 45), (131, 22, 30, 44))
    p.pair("toe", "toe", "boot", 2.6, (10, 12), (-31, 28, 27, 45), (28, 22, 22, 43), (56, 17, 17, 34))
    p.pair("sleeve", "arm", "knit", 5.6, (18, 21), (-4, 0, 60, 57), (100, 0, 64, 60), (285, 0, 44, 41))
    p.pair("cuff", "forearm", "knit", 5.8, (15, 16), (-2, 0, 44, 41), (88, 3, 46, 43), (222, 0, 32, 30))
    p.pair("hands", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 26), (71, 4, 36, 32), (137, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-22, 0, 47, 47), (57, 0, 50, 48), (82, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (15, 17), (-65, -25, 45, 44), (16, -17, 84, 70), (80, -6, 86, 75), (121, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 14), (-51, 58, 26, 65), (21, 53, 47, 76), (82, 29, 73, 78), (137, 6, 69, 61))


def scale500(p):
    p.brush("knit", "torso", "knit", 5, (16, 23), (-291, 15, 127, 185), (-91, -17, 127, 182), (104, -20, 128, 191), (197, -6, 125, 191), (261, 4, 90, 135))
    p.brush("belly", "belly", "knit", 5.2, (12, 7), (86, 7, 136, 150), (157, 7, 170, 179), (222, -1, 142, 148), (266, -10, 90, 96), (283, -12, 48, 50))
    p.brush("seat", "pelvis", "leg", 4, (17, 21), (-86, 0, 99, 129), (16, 0, 109, 138), (57, 0, 103, 131))
    p.pair("leggings", "thigh", "leg", 2, (17, 20), (-3, 0, 80, 74), (140, 4, 85, 75), (377, 0, 56, 50))
    p.pair("calf", "shank", "leg", 2.2, (14, 17), (-4, 0, 55, 49), (120, -8, 60, 53), (384, 0, 38, 38))
    p.pair("ankle", "shank", "boot", 2.4, (7, 12), (293, 0, 47, 43), (339, 0, 47, 43), (400, 0, 41, 39))
    p.pair("boot-foot", "foot", "boot", 2.5, (12, 13), (-22, -66, 32, 38), (50, -26, 41, 45), (128, 20, 31, 44), (185, 50, 21, 35))
    p.pair("sleeve", "arm", "knit", 5.6, (18, 21), (-4, 0, 60, 57), (113, 0, 64, 60), (282, 0, 44, 42))
    p.pair("cuff", "forearm", "knit", 5.8, (15, 16), (-2, 0, 44, 41), (98, 3, 46, 43), (220, 0, 32, 31))
    p.pair("hands", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 26), (79, 4, 36, 32), (135, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-23, 0, 47, 47), (64, 0, 50, 48), (79, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (15, 17), (-68, -23, 46, 44), (28, -14, 85, 71), (91, -4, 84, 74), (120, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 14), (-50, 57, 27, 65), (39, 46, 54, 75), (96, 19, 80, 78), (135, 6, 69, 61))


paint("pregnant-person", PALETTE, "toe-r",
      ["A soft rose sweater follows the curve of the abdomen.","Ein rosiger Pullover folgt der Wölbung des Bauchs."],
      ["The front of the knit moves with the abdominal bone while narrow leggings carry the stance.","Die Vorderseite des Stricks folgt dem Bauchgelenk, während schmale Leggings die Haltung tragen."], [
    (50, scale50, [[[-188,-2],[21,0],[282,-5],[152,-41],[-83,-36]],[[-219,-3],[5,0],[228,-6],[117,-42],[-107,-37]],[[-188,-107],[21,-219],[282,5],[152,228],[-83,117]]],
     ["A narrow turn of darker wool marks the hem.","Eine schmale dunkle Wollkante markiert den Saum."],
     ["The belly stays round beneath the resting hands.","Der Bauch bleibt unter den ruhenden Händen rund."],
     ["Individual stitches dissolve.","Einzelne Maschen entfallen."]),
    (100, scale100, [[[-201,-2],[35,0],[295,-5],[165,-56],[-83,-51]],[[-234,-3],[17,0],[242,-6],[130,-57],[-108,-52]],[[-201,-108],[35,-234],[295,4],[165,242],[-83,130]]],
     ["Rust ankle boots anchor the charcoal legs.","Rostfarbene Stiefeletten verankern die dunklen Beine."],
     ["One rose wash wraps the abdomen.","Eine rosige Lasur umschließt den Bauch."],
     ["Fine rib lines merge.","Feine Rippstriche verschmelzen."]),
    (200, scale200, [[[-217,-2],[51,0],[312,-5],[182,-81],[-83,-76]],[[-251,-3],[35,0],[259,-6],[147,-82],[-108,-77]],[[-217,-108],[51,-251],[312,4],[182,259],[-83,147]]],
     ["The long hair lies against the upper back.","Das lange Haar liegt auf dem oberen Rücken."],
     ["The abdomen retains its own movement.","Der Bauch behält seine eigene Bewegung."],
     ["Wool threads disappear.","Wollfäden entfallen."]),
    (500, scale500, [[[-237,-2],[73,0],[334,-5],[204,-117],[-82,-112]],[[-274,-3],[58,0],[281,-6],[170,-118],[-108,-113]],[[-237,-108],[73,-274],[334,4],[204,281],[-82,170]]],
     ["The rose silhouette leans back over dark legs.","Die rosige Silhouette lehnt sich über dunklen Beinen zurück."],
     ["The shoes retain their russet ankle shafts.","Die Stiefeletten behalten ihre rostbraunen Schäfte."],
     ["The separate hem disappears.","Der einzelne Saum entfällt."]),
])
