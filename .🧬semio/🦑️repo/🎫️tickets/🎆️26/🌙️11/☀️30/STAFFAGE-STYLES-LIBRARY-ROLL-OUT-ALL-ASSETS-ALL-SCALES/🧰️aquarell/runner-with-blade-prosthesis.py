"""🎨 A vermilion singlet leans forward above a carbon running blade."""
from brush_page import paint

PALETTE = {
    "vest": ("running-singlet", "alizarin-pale", .82),
    "panel": ("running-singlet", "alizarin", .59),
    "short": ("compression-shorts", "neutral-tint", .54),
    "skin": ("skin", "burnt-sienna-pale", .81),
    "hair": ("hair", "sepia", .40),
    "foam": ("running-shoe", "shadow-blue", .78),
    "liner": ("silicone-liner", "paper", .93),
    "socket": ("carbon-socket", "neutral-tint-pale", .67),
    "blade": ("carbon-blade", "neutral-tint", .41),
}


def scale50(p):
    p.brush("singlet", "torso", "vest", 5, (15, 21), (-50, 0, 102, 149), (19, -2, 111, 157), (139, -12, 112, 150), (267, -12, 123, 164), (377, -2, 119, 178), (445, 4, 91, 144), (472, 7, 67, 103))
    p.brush("side-panel", "torso", "panel", 5.3, (14, 18), (-28, 55, 30, 39), (80, 65, 41, 46), (192, 61, 40, 47), (343, 41, 28, 34), off=-95, glaze=True)
    p.brush("waist", "pelvis", "short", 4, (17, 21), (-102, 0, 95, 113), (-48, 0, 106, 147), (12, 13, 116, 159), (79, 8, 105, 152), (118, 2, 94, 136))
    p.pair("short-leg", "thigh", "short", 2.4, (15, 9), (-7, 0, 82, 75), (69, 3, 91, 81), (144, 4, 86, 75), (207, 5, 80, 70))
    p.pair("quadriceps", "thigh", "skin", 2, (17, 22), (177, 5, 73, 66), (247, 6, 80, 67), (323, 5, 76, 62), (414, 1, 55, 50))
    p.brush("calf", "shank-l", "skin", 2.2, (14, 18), (-7, 0, 56, 49), (65, -12, 64, 53), (129, -17, 69, 55), (225, -12, 56, 45), (405, 0, 36, 35))
    p.brush("trainer", "foot-l", "foam", 2.4, (10, 13), (-25, -63, 29, 37), (18, -41, 39, 42), (81, -6, 37, 47), (132, 19, 29, 44))
    p.brush("toe", "toe-l", "foam", 2.5, (10, 12), (-31, 28, 26, 45), (12, 24, 24, 45), (64, 15, 16, 34))
    p.brush("liner", "shank-r", "liner", 2.4, (7, 8), (-41, 4, 48, 46), (-27, 4, 62, 56), (-3, 4, 62, 57), (12, 2, 58, 55))
    p.brush("socket", "shank-r", "socket", 2.6, (8, 9), (-21, 3, 53, 51), (12, 3, 65, 59), (64, 0, 62, 56), (103, -1, 55, 51), (151, -1, 47, 45), (178, 0, 37, 37))
    p.pair("deltoid", "arm", "skin", 3, (19, 19), (-5, 0, 53, 52), (39, 0, 62, 55), (94, 0, 64, 56), (174, 0, 56, 49), (304, 0, 41, 38))
    p.pair("forearm", "forearm", "skin", 3.2, (14, 16), (-4, 0, 41, 38), (48, 5, 49, 43), (111, 5, 45, 39), (178, 3, 36, 32), (242, 0, 29, 27))
    p.pair("fingers", "hand", "skin", 6.1, (12, 17), (-1, 0, 28, 25), (44, 4, 36, 31), (95, 6, 33, 28), (145, 0, 22, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-24, 0, 49, 48), (36, 0, 53, 50), (87, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-68, -34, 45, 44), (-26, -25, 81, 68), (34, -15, 94, 77), (90, -3, 85, 74), (129, 0, 64, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (28, 51, 39, 51), (72, 32, 68, 71), (111, 12, 88, 78), (142, 4, 67, 61))
    p.stroke("upper-spring","blade-r","blade",2.7,[(-9,33,0,11,37),(20,-7,0,11,37),(54,-32,0,12,37),(103,-36,0,12,37),(139,-20,0,12,37),(169,0,0,11,37)])
    p.stroke("curl","blade-tip-r","blade",2.7,[(0,0,0,11,37),(45,-29,0,12,37),(108,-49,0,12,38),(176,-43,0,12,38),(248,-21,0,12,37),(309,14,0,11,37)])
    p.pencil_mm("socket-seam","shank-r",[(13,-55,-25),(75,-49,-23),(144,-39,-18)],2.8)


def scale100(p):
    p.brush("singlet", "torso", "vest", 5, (15, 21), (-52, 0, 103, 149), (43, -4, 112, 156), (183, -13, 115, 153), (322, -8, 124, 170), (437, 4, 96, 151), (472, 7, 68, 104))
    p.brush("side-panel", "torso", "panel", 5.3, (14, 18), (-26, 55, 30, 39), (116, 65, 42, 46), (331, 42, 30, 35), off=-95, glaze=True)
    p.brush("waist", "pelvis", "short", 4, (17, 21), (-103, 0, 95, 114), (-28, 0, 109, 153), (45, 11, 113, 159), (117, 3, 95, 137))
    p.pair("short-leg", "thigh", "short", 2.4, (15, 9), (-8, 0, 82, 75), (92, 3, 91, 81), (206, 5, 80, 70))
    p.pair("quadriceps", "thigh", "skin", 2, (17, 22), (174, 5, 73, 66), (279, 6, 79, 66), (412, 1, 56, 50))
    p.brush("calf", "shank-l", "skin", 2.2, (14, 18), (-7, 0, 56, 49), (89, -15, 68, 55), (182, -15, 62, 49), (404, 0, 36, 35))
    p.brush("trainer", "foot-l", "foam", 2.4, (10, 13), (-25, -63, 30, 37), (31, -33, 40, 43), (131, 19, 29, 44))
    p.brush("toe", "toe-l", "foam", 2.5, (10, 12), (-31, 28, 26, 45), (24, 22, 22, 43), (63, 15, 16, 34))
    p.brush("liner", "shank-r", "liner", 2.4, (7, 8), (-40, 4, 49, 46), (-18, 4, 63, 57), (11, 2, 59, 55))
    p.brush("socket", "shank-r", "socket", 2.6, (8, 9), (-22, 3, 53, 51), (28, 2, 65, 59), (89, 0, 59, 53), (145, -1, 48, 45), (177, 0, 38, 38))
    p.pair("deltoid", "arm", "skin", 3, (19, 19), (-5, 0, 53, 52), (60, 0, 63, 56), (142, 0, 61, 52), (303, 0, 41, 38))
    p.pair("forearm", "forearm", "skin", 3.2, (14, 16), (-4, 0, 41, 38), (69, 5, 49, 43), (149, 4, 40, 35), (240, 0, 29, 27))
    p.pair("fingers", "hand", "skin", 6.1, (12, 17), (-1, 0, 28, 25), (60, 4, 36, 31), (143, 0, 22, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-24, 0, 49, 48), (50, 0, 53, 50), (85, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-68, -33, 45, 44), (-12, -23, 84, 70), (60, -10, 91, 77), (128, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (33, 50, 40, 53), (82, 27, 73, 74), (119, 9, 87, 77), (140, 4, 66, 61))
    p.stroke("upper-spring","blade-r","blade",2.7,[(-9,33,0,12,37),(32,-20,0,12,37),(92,-37,0,13,37),(133,-24,0,13,37),(169,0,0,12,37)])
    p.stroke("curl","blade-tip-r","blade",2.7,[(0,0,0,12,37),(57,-34,0,13,37),(120,-49,0,13,38),(202,-37,0,13,38),(308,14,0,12,37)])


def scale200(p):
    p.brush("singlet", "torso", "vest", 5, (15, 21), (-54, 0, 102, 148), (76, -7, 112, 153), (225, -14, 119, 156), (359, -4, 123, 176), (469, 7, 71, 107))
    p.brush("side-panel", "torso", "panel", 5.3, (14, 18), (-22, 55, 31, 40), (147, 63, 41, 45), (322, 43, 32, 36), off=-95, glaze=True)
    p.brush("waist", "pelvis", "short", 4, (17, 21), (-103, 0, 95, 114), (-9, 0, 112, 156), (66, 9, 108, 155), (115, 3, 96, 138))
    p.pair("short-leg", "thigh", "short", 2.4, (15, 9), (-9, 0, 82, 75), (111, 4, 90, 79), (204, 5, 81, 70))
    p.pair("quadriceps", "thigh", "skin", 2, (17, 22), (172, 5, 74, 66), (304, 5, 76, 64), (410, 1, 56, 50))
    p.brush("calf", "shank-l", "skin", 2.2, (14, 18), (-6, 0, 56, 49), (111, -16, 68, 55), (260, -9, 50, 42), (402, 0, 37, 35))
    p.brush("trainer", "foot-l", "foam", 2.4, (10, 13), (-24, -63, 30, 38), (43, -26, 40, 44), (129, 18, 30, 44))
    p.brush("toe", "toe-l", "foam", 2.5, (10, 12), (-32, 28, 26, 45), (30, 21, 22, 42), (61, 15, 17, 34))
    p.brush("liner", "shank-r", "liner", 2.4, (7, 8), (-39, 4, 49, 47), (-10, 3, 62, 57), (12, 2, 59, 55))
    p.brush("socket", "shank-r", "socket", 2.6, (8, 9), (-23, 3, 54, 51), (49, 1, 64, 58), (118, -1, 54, 50), (175, 0, 39, 38))
    p.pair("deltoid", "arm", "skin", 3, (19, 19), (-5, 0, 54, 52), (83, 0, 64, 56), (178, 0, 56, 49), (301, 0, 42, 39))
    p.pair("forearm", "forearm", "skin", 3.2, (14, 16), (-4, 0, 41, 38), (86, 5, 48, 42), (238, 0, 30, 28))
    p.pair("fingers", "hand", "skin", 6.1, (12, 17), (-1, 0, 28, 25), (70, 4, 35, 31), (140, 0, 23, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-25, 0, 49, 48), (60, 0, 53, 50), (83, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-69, -28, 46, 44), (2, -20, 85, 71), (76, -6, 88, 77), (126, 0, 66, 60))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (37, 49, 42, 54), (92, 21, 78, 75), (138, 5, 68, 61))
    p.stroke("upper-spring","blade-r","blade",2.7,[(-8,32,0,14,38),(39,-23,0,14,38),(99,-37,0,15,38),(168,0,0,14,38)])
    p.stroke("curl","blade-tip-r","blade",2.7,[(0,0,0,14,38),(69,-39,0,15,38),(140,-48,0,15,38),(221,-31,0,15,38),(307,14,0,14,37)])


def scale500(p):
    p.brush("singlet", "torso", "vest", 5, (15, 21), (-55, 0, 102, 148), (111, -9, 113, 151), (286, -11, 123, 164), (392, -1, 114, 176), (464, 6, 74, 112))
    p.brush("waist", "pelvis", "short", 4, (17, 21), (-104, 0, 95, 115), (7, 12, 114, 157), (81, 8, 106, 152), (112, 3, 96, 139))
    p.pair("short-leg", "thigh", "short", 2.4, (15, 9), (-10, 0, 82, 75), (127, 4, 89, 78), (203, 5, 81, 71))
    p.pair("quadriceps", "thigh", "skin", 2, (17, 22), (169, 5, 74, 66), (326, 4, 73, 62), (407, 1, 57, 51))
    p.brush("calf", "shank-l", "skin", 2.2, (14, 18), (-6, 0, 57, 49), (127, -16, 67, 54), (400, 0, 37, 36))
    p.brush("trainer", "foot-l", "foam", 2.4, (10, 13), (-24, -63, 31, 38), (49, -23, 41, 44), (128, 18, 30, 44))
    p.brush("toe", "toe-l", "foam", 2.5, (10, 12), (-31, 28, 26, 45), (37, 20, 21, 42), (59, 16, 17, 34))
    p.brush("liner", "shank-r", "liner", 2.4, (7, 8), (-38, 4, 50, 48), (-3, 3, 63, 57), (13, 2, 60, 55))
    p.brush("socket", "shank-r", "socket", 2.6, (8, 9), (-24, 3, 54, 52), (64, 1, 62, 57), (137, -1, 49, 47), (174, 0, 39, 38))
    p.pair("deltoid", "arm", "skin", 3, (19, 19), (-5, 0, 54, 52), (104, 0, 63, 55), (299, 0, 42, 39))
    p.pair("forearm", "forearm", "skin", 3.2, (14, 16), (-4, 0, 41, 38), (104, 4, 46, 40), (236, 0, 30, 28))
    p.pair("fingers", "hand", "skin", 6.1, (12, 17), (-1, 0, 29, 25), (79, 4, 35, 31), (138, 0, 23, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-26, 0, 49, 48), (68, 0, 52, 50), (81, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-72, -24, 46, 44), (15, -17, 86, 72), (86, -5, 87, 76), (124, 0, 66, 60))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (41, 49, 43, 54), (100, 18, 80, 76), (136, 6, 69, 61))
    p.stroke("upper-spring","blade-r","blade",2.7,[(-8,31,0,17,38),(45,-26,0,17,38),(105,-36,0,18,39),(167,0,0,17,38)])
    p.stroke("curl","blade-tip-r","blade",2.7,[(0,0,0,17,38),(81,-43,0,18,39),(158,-46,0,18,39),(237,-25,0,18,39),(305,14,0,17,38)])


paint("runner-with-blade-prosthesis", PALETTE, "pelvis",
      ["A carbon spring curves below the silver socket.","Eine Carbonfeder krümmt sich unter dem silbernen Schaft."],
      ["The right blade bends in two stages as the left shoe passes it.","Die rechte Feder biegt sich zweistufig, während der linke Schuh vorbeizieht."], [
    (50, scale50, [[[-366,-2],[19,0],[447,-5],[233,-35],[-173,-30]],[[-212,-3],[-3,0],[214,-6],[106,-36],[-107,-31]],[[-366,-107],[19,-212],[447,1],[233,214],[-173,106]]],
     ["The white liner separates skin and socket.","Ein weißer Liner trennt Haut und Schaft."],
     ["Two graphite strokes carry the spring bend.","Zwei Graphitstriche tragen die Federkrümmung."],
     ["Carbon fibres dissolve.","Carbonfasern entfallen."]),
    (100, scale100, [[[-381,-2],[35,0],[462,-5],[249,-52],[-173,-47]],[[-227,-3],[13,0],[230,-6],[122,-53],[-107,-48]],[[-381,-107],[35,-227],[462,2],[249,230],[-173,122]]],
     ["The red singlet leads the passing arms.","Das rote Trikot führt die vorbeiziehenden Arme."],
     ["The blade shares the two spring joints.","Die Feder folgt ihren beiden Gelenken."],
     ["Bolt heads disappear.","Schraubenköpfe entfallen."]),
    (200, scale200, [[[-399,-2],[53,0],[480,-5],[267,-76],[-173,-71]],[[-246,-3],[31,0],[247,-6],[139,-77],[-107,-72]],[[-399,-107],[53,-246],[480,1],[267,247],[-173,139]]],
     ["A C-shaped mark carries the right knee.","Ein C-förmiges Zeichen trägt das rechte Knie."],
     ["The left trainer keeps a toe joint.","Der linke Laufschuh behält ein Zehengelenk."],
     ["Fine socket seams disappear.","Feine Schaftnähte entfallen."]),
    (500, scale500, [[[-422,-2],[76,0],[504,-5],[290,-111],[-173,-106]],[[-269,-3],[54,0],[272,-6],[163,-112],[-107,-107]],[[-422,-107],[76,-269],[504,2],[290,272],[-173,163]]],
     ["A dark spring replaces the right lower leg.","Eine dunkle Feder steht für den rechten Unterschenkel."],
     ["The runner retains the flight pose.","Der Läufer behält die Flughaltung."],
     ["Singlet panels merge.","Trikotfelder verschmelzen."]),
])
