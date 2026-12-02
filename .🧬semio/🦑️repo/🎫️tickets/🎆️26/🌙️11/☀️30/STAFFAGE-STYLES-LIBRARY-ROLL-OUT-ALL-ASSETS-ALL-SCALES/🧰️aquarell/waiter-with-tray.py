"""🎨 A cobalt waistcoat and cream apron beneath a tray bearing three different glasses."""
from brush_page import paint

PALETTE = {
    "vest": ("waistcoat-wool", "shadow-blue", .78),
    "shirt": ("cotton-shirt", "paper", .91),
    "trouser": ("trouser-wool", "neutral-tint", .63),
    "apron": ("apron-cotton", "yellow-ochre-pale", .85),
    "shoe": ("leather-shoe", "sepia", .49),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .42),
    "tray": ("tray-polymer", "neutral-tint", .65),
    "water": ("glass", "ultramarine-pale", .84),
    "wine": ("glass", "alizarin-pale", .77),
    "beer": ("glass", "yellow-ochre", .80),
}


def scale50(p):
    p.brush("waistcoat", "torso", "vest", 5, (15,21), (-218, -29, 110, 156), (-62, -19, 125, 166), (90, -12, 137, 182), (198, -8, 140, 186), (301, -4, 78, 111))
    p.brush("collar", "torso", "shirt", 6, (6,9), (276, -15, 66, 79), (301, -16, 72, 76), (322, -16, 53, 60))
    p.brush("seat", "pelvis", "trouser", 3.2, (12,17), (-128, 9, 92, 136), (-41, 6, 118, 154), (72, 0, 103, 143))
    p.pair("trousers", "thigh", "trouser", 2.4, (14,18), (-15, 0, 82, 76), (84, 0, 93, 81), (241, 0, 74, 63), (418, 0, 56, 50))
    p.pair("apron", "thigh", "apron", 3.5, (9,13), (-51, 98, 13, 91), (22, 107, 14, 100), (188, 99, 15, 104), (325, 85, 12, 98))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-8, 0, 54, 49), (81, -12, 63, 53), (224, -7, 52, 45), (408, 1, 39, 39))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-27, -71, 30, 37), (20, -49, 39, 44), (94, -4, 39, 48), (162, 26, 28, 45))
    p.pair("toe", "toe", "shoe", 3.2, (8,11), (-21, 31, 26, 47), (17, 27, 24, 46), (54, 19, 17, 34))
    p.pair("arm", "arm", "shirt", 5.3, (14,18), (-10, 0, 60, 56), (78, 0, 63, 58), (195, 0, 53, 49), (315, 0, 44, 41))
    p.pair("sleeve", "forearm", "shirt", 5.6, (12,16), (-8, 0, 43, 41), (63, 3, 49, 44), (151, 2, 43, 38), (248, 0, 32, 32))
    p.pair("hand", "hand", "skin", 6.1, (10,13), (-4, 0, 25, 27), (34, 3, 33, 35), (81, 5, 27, 31), (141, 2, 14, 18))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-36, -22, 54, 52), (30, -13, 50, 48), (99, -1, 45, 43))
    p.brush("face", "head", "skin", 7, (11,15), (-72, -39, 36, 41), (-30, -29, 72, 63), (43, -17, 91, 76), (99, -6, 87, 76), (140, -1, 55, 58))
    p.brush("hair", "head", "hair", 7.2, (8,12), (23, 50, 33, 46), (62, 35, 62, 65), (108, 15, 80, 74), (147, 4, 53, 56))
    p.brush("platter", "tray", "tray", 7.1, (2,3), (1, 0, 162, 162), (5, 0, 178, 178), (11, 0, 180, 180), (15, 0, 176, 176))
    p.brush("tumbler", "water-tumbler", "water", 7.3, (2,3), (1, 0, 23, 23), (10, 0, 26, 26), (83, 0, 35, 35), (98, 0, 35, 35))
    p.brush("lager", "beer-glass", "beer", 7.3, (2,3), (1, 0, 22, 22), (17, 0, 25, 25), (103, 0, 36, 36), (162, 0, 40, 40), (183, 0, 37, 37))
    p.brush("goblet", "wine-glass", "wine", 7.4, (2,3), (1, 0, 29, 29), (5, 0, 30, 30), (14, 0, 6, 6), (74, 0, 5, 5), (93, 0, 18, 18), (128, 0, 36, 36), (161, 0, 41, 41), (195, 0, 34, 34))


def scale100(p):
    p.brush("waistcoat", "torso", "vest", 5, (15,21), (-217, -28, 111, 157), (1, -16, 130, 173), (182, -9, 143, 188), (300, -4, 79, 112))
    p.brush("collar", "torso", "shirt", 6, (6,9), (276, -15, 67, 80), (310, -16, 67, 71), (322, -16, 54, 61))
    p.brush("seat", "pelvis", "trouser", 3.2, (12,17), (-127, 9, 94, 138), (-19, 5, 119, 155), (71, 0, 104, 144))
    p.pair("trousers", "thigh", "trouser", 2.4, (14,18), (-14, 0, 84, 77), (112, 0, 91, 79), (418, 0, 57, 51))
    p.pair("apron", "thigh", "apron", 3.5, (9,13), (-50, 98, 14, 92), (67, 106, 15, 101), (324, 85, 13, 99))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-7, 0, 55, 50), (106, -11, 63, 53), (408, 1, 40, 39))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-27, -70, 31, 38), (39, -36, 41, 45), (161, 26, 29, 45))
    p.pair("toe", "toe", "shoe", 3.2, (8,11), (-21, 31, 27, 47), (26, 26, 24, 46), (54, 19, 17, 35))
    p.pair("arm", "arm", "shirt", 5.3, (14,18), (-9, 0, 61, 57), (103, 0, 62, 57), (315, 0, 45, 42))
    p.pair("sleeve", "forearm", "shirt", 5.6, (12,16), (-7, 0, 44, 42), (85, 3, 49, 44), (248, 0, 33, 32))
    p.pair("hand", "hand", "skin", 6.1, (10,13), (-4, 0, 26, 28), (52, 3, 33, 35), (140, 2, 15, 19))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-35, -22, 55, 53), (41, -11, 50, 48), (99, -1, 46, 44))
    p.brush("face", "head", "skin", 7, (11,15), (-72, -38, 37, 42), (-7, -25, 81, 69), (73, -11, 92, 77), (139, -1, 57, 58))
    p.brush("hair", "head", "hair", 7.2, (8,12), (24, 50, 35, 47), (84, 25, 73, 71), (146, 4, 55, 56))
    p.brush("platter", "tray", "tray", 7.1, (2,3), (1, 0, 164, 164), (7, 0, 180, 180), (15, 0, 177, 177))
    p.brush("tumbler", "water-tumbler", "water", 7.3, (2,3), (1, 0, 24, 24), (17, 0, 27, 27), (98, 0, 35, 35))
    p.brush("lager", "beer-glass", "beer", 7.3, (2,3), (1, 0, 23, 23), (49, 0, 28, 28), (154, 0, 40, 40), (183, 0, 38, 38))
    p.brush("goblet", "wine-glass", "wine", 7.4, (2,3), (1, 0, 29, 29), (7, 0, 30, 30), (19, 0, 7, 7), (77, 0, 6, 6), (127, 0, 37, 37), (164, 0, 41, 41), (195, 0, 35, 35))


def scale200(p):
    p.brush("waistcoat", "torso", "vest", 5, (15,21), (-215, -27, 113, 159), (79, -13, 137, 181), (220, -7, 132, 179), (298, -4, 81, 114))
    p.brush("collar", "torso", "shirt", 6, (6,9), (277, -15, 68, 80), (320, -16, 56, 62))
    p.brush("seat", "pelvis", "trouser", 3.2, (12,17), (-125, 8, 96, 140), (-1, 4, 119, 156), (70, 0, 105, 145))
    p.pair("trousers", "thigh", "trouser", 2.4, (14,18), (-13, 0, 85, 78), (143, 0, 88, 76), (417, 0, 58, 52))
    p.pair("apron", "thigh", "apron", 3.5, (9,13), (-48, 97, 15, 93), (129, 104, 16, 104), (323, 85, 14, 100))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-6, 0, 56, 51), (128, -10, 61, 52), (407, 1, 41, 40))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-26, -69, 32, 39), (59, -23, 41, 46), (160, 26, 29, 46))
    p.pair("toe", "toe", "shoe", 3.2, (8,11), (-20, 31, 28, 48), (35, 24, 23, 45), (53, 19, 18, 35))
    p.pair("arm", "arm", "shirt", 5.3, (14,18), (-8, 0, 62, 58), (131, 0, 59, 55), (313, 0, 46, 43))
    p.pair("sleeve", "forearm", "shirt", 5.6, (12,16), (-6, 0, 45, 43), (105, 2, 47, 43), (247, 0, 34, 33))
    p.pair("hand", "hand", "skin", 6.1, (10,13), (-3, 0, 27, 29), (66, 4, 32, 34), (139, 2, 16, 20))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-34, -21, 56, 54), (55, -9, 50, 48), (98, -1, 46, 44))
    p.brush("face", "head", "skin", 7, (11,15), (-70, -37, 39, 44), (19, -21, 87, 73), (93, -7, 88, 76), (138, -1, 59, 60))
    p.brush("hair", "head", "hair", 7.2, (8,12), (27, 49, 37, 49), (96, 19, 78, 73), (145, 4, 56, 58))
    p.brush("platter", "tray", "tray", 7.1, (2,3), (1, 0, 166, 166), (9, 0, 181, 181), (16, 0, 178, 178))
    p.brush("tumbler", "water-tumbler", "water", 7.3, (2,3), (2, 0, 25, 25), (36, 0, 29, 29), (97, 0, 36, 36))
    p.brush("lager", "beer-glass", "beer", 7.3, (2,3), (2, 0, 24, 24), (85, 0, 33, 33), (182, 0, 39, 39))
    p.brush("goblet", "wine-glass", "wine", 7.4, (2,3), (1, 0, 30, 30), (9, 0, 31, 31), (23, 0, 8, 8), (78, 0, 7, 7), (142, 0, 41, 41), (194, 0, 36, 36))


def scale500(p):
    p.brush("waistcoat", "torso", "vest", 5, (15,21), (-213, -26, 115, 161), (123, -11, 140, 185), (244, -6, 125, 173), (296, -4, 84, 116))
    p.brush("seat", "pelvis", "trouser", 3.2, (12,17), (-123, 8, 98, 142), (13, 3, 118, 155), (68, 0, 107, 146))
    p.pair("trousers", "thigh", "trouser", 2.4, (14,18), (-12, 0, 86, 79), (165, 0, 85, 73), (415, 0, 60, 54))
    p.pair("apron", "thigh", "apron", 3.5, (9,13), (-46, 97, 16, 94), (165, 102, 17, 104), (321, 85, 15, 101))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-5, 0, 57, 52), (149, -8, 60, 51), (405, 1, 42, 41))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-25, -68, 33, 40), (71, -16, 40, 47), (159, 26, 30, 46))
    p.pair("toe", "toe", "shoe", 3.2, (8,11), (-19, 32, 29, 49), (52, 19, 18, 36))
    p.pair("arm", "arm", "shirt", 5.3, (14,18), (-7, 0, 63, 59), (151, 0, 57, 53), (312, 0, 47, 44))
    p.pair("sleeve", "forearm", "shirt", 5.6, (12,16), (-5, 0, 46, 44), (122, 2, 46, 42), (245, 0, 35, 34))
    p.pair("hand", "hand", "skin", 6.1, (10,13), (-2, 0, 28, 30), (77, 4, 31, 33), (138, 2, 17, 21))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-32, -20, 57, 55), (97, -1, 47, 45))
    p.brush("face", "head", "skin", 7, (11,15), (-68, -36, 41, 45), (45, -15, 91, 76), (136, -1, 60, 61))
    p.brush("hair", "head", "hair", 7.2, (8,12), (30, 47, 39, 51), (106, 14, 80, 73), (143, 4, 58, 59))
    p.brush("platter", "tray", "tray", 7.1, (2,3), (1, 0, 168, 168), (11, 0, 182, 182), (17, 0, 179, 179))
    p.brush("tumbler", "water-tumbler", "water", 7.3, (2,3), (2, 0, 26, 26), (96, 0, 37, 37))
    p.brush("lager", "beer-glass", "beer", 7.3, (2,3), (2, 0, 25, 25), (111, 0, 36, 36), (181, 0, 40, 40))
    p.brush("goblet", "wine-glass", "wine", 7.4, (2,3), (2, 0, 31, 31), (13, 0, 30, 30), (31, 0, 9, 9), (82, 0, 8, 8), (148, 0, 42, 42), (194, 0, 36, 36))


paint("waiter-with-tray", PALETTE, "pelvis",
      ["A dark blue waistcoat meets a warm pale apron beneath three glasses.","Eine dunkelblaue Weste trifft auf eine helle warme Schürze unter drei Gläsern."],
      ["The tray follows the raised palm while each glass stays on its own support.","Das Tablett folgt der erhobenen Hand, jedes Glas bleibt auf seiner eigenen Auflage."], [
    (50, scale50, [[[-192,-2],[32,0],[254,-4],[143,-25],[-80,-20]],[[-217,-2],[39,0],[311,-4],[175,-26],[-89,-21]],[[-192,-89],[32,-217],[254,47],[143,311],[-80,175]]],
     ["Wine, beer and water have separate profiles.","Wein, Bier und Wasser haben eigene Profile."],
     ["The wine glass narrows to a stem.","Das Weinglas verjüngt sich zum Stiel."],
     ["Individual bubbles fade.","Einzelne Blasen verschwinden."]),
    (100, scale100, [[[-206,-2],[40,0],[268,-4],[154,-40],[-83,-35]],[[-230,-2],[45,0],[325,-4],[185,-41],[-92,-36]],[[-206,-92],[40,-230],[268,48],[154,325],[-83,185]]],
     ["The apron opens over two trouser legs.","Die Schürze öffnet sich über zwei Hosenbeinen."],
     ["A dark rim edges the tray.","Ein dunkler Rand säumt das Tablett."],
     ["Small buttons disappear.","Kleine Knöpfe entfallen."]),
    (200, scale200, [[[-225,-2],[51,0],[291,-4],[171,-58],[-87,-53]],[[-251,-2],[52,0],[347,-4],[200,-59],[-99,-54]],[[-225,-99],[51,-251],[291,48],[171,347],[-87,200]]],
     ["The light sleeves bracket the waistcoat.","Die hellen Ärmel rahmen die Weste."],
     ["Three colours distinguish the drinks.","Drei Farben unterscheiden die Getränke."],
     ["Seams merge.","Nähte verschmelzen."]),
    (500, scale500, [[[-246,-2],[62,0],[315,-4],[189,-79],[-92,-74]],[[-273,-2],[58,0],[371,-4],[215,-80],[-107,-75]],[[-246,-107],[62,-273],[315,49],[189,371],[-92,215]]],
     ["Three drink silhouettes remain over the tray.","Drei Getränkesilhouetten bleiben über dem Tablett."],
     ["The apron forms two warm strokes.","Die Schürze bildet zwei warme Striche."],
     ["The shirt collar dissolves.","Der Hemdkragen entfällt."]),
])
