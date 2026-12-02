"""🎨 A green field jacket, raspberry pennant and a fine telescoping pointer."""
from brush_page import paint

PALETTE = {
    "coat": ("softshell", "sap-green-pale", .83),
    "welt": ("softshell", "sap-green", .59),
    "jean": ("cotton-clothing", "shadow-blue", .78),
    "shoe": ("leather-shoe", "sepia", .51),
    "skin": ("skin", "burnt-sienna-pale", .81),
    "cap": ("cap-fabric", "yellow-ochre-pale", .84),
    "staff": ("pointer-aluminium", "neutral-tint", .63),
    "flag": ("flag-textile", "alizarin-pale", .84),
    "stripe": ("flag-textile", "alizarin", .69),
}


def scale50(p):
    p.brush("coat", "torso", "coat", 5, (16,20), (-92, 1, 104, 161), (-12, -3, 122, 174), (207, -8, 137, 189), (361, -3, 124, 178), (445, 1, 68, 101))
    p.brush("lapel", "torso", "welt", 5.3, (7,9), (108, -124, 6, 14), (220, -139, 8, 15), (311, -128, 8, 13), (385, -106, 6, 13), off=48)
    p.brush("seat", "pelvis", "jean", 3.2, (12,17), (-119, 12, 93, 135), (-40, 8, 116, 151), (70, 1, 100, 141))
    p.pair("thigh", "thigh", "jean", 2.4, (15,19), (-12, 4, 85, 79), (82, 3, 93, 82), (225, 2, 76, 67), (397, 0, 55, 50))
    p.pair("shin", "shank", "jean", 2.6, (13,18), (-7, 0, 54, 49), (86, -12, 65, 56), (229, -7, 52, 45), (413, 1, 39, 39))
    p.pair("shoe", "foot", "shoe", 3, (11,14), (-62,-44,31,38),(0,-30,49,46),(71,-41,39,50),(146,-49,29,46))
    p.pair("toe", "toe", "shoe", 3.2, (9,13), (-28, 32, 28, 47), (20, 30, 25, 48), (78, 21, 17, 34))
    p.pair("arm", "upper-arm", "coat", 5.4, (16,19), (-10, 0, 63, 58), (71, 2, 65, 61), (183, 1, 54, 51), (311, 0, 45, 43))
    p.pair("forearm", "forearm", "coat", 5.55, (13,17), (-8, 0, 44, 42), (66, 3, 51, 46), (152, 2, 44, 39), (243, 0, 33, 32))
    p.brush("grip-l", "hand-l", "skin", 6.1, (10, 13), (-12, 0, 27, 29), (29, 6, 32, 34), (66, 14, 33, 30), (90, 18, 19, 22))
    p.brush("point-r", "hand-r", "skin", 6.1, (11,15), (-5, 0, 25, 28), (44, 4, 35, 35), (102, 6, 30, 32), (167, 1, 16, 19))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-32, -20, 53, 52), (32, -15, 51, 49), (112, -10, 49, 48))
    p.brush("face", "head", "skin", 7, (11,16), (-24, -34, 40, 42), (39, -56, 64, 61), (107, -41, 85, 75), (174, -19, 89, 78), (217, -6, 56, 60))
    p.brush("cap", "head", "cap", 7.3, (8,12), (147, -31, 97, 82), (162, -44, 119, 88), (181, -23, 98, 84), (223, -9, 88, 79), (251, -2, 50, 53))
    p.brush("pointer", "pointer", "staff", 7.2, (3,4), (0, 0, 8, 8), (65, 0, 10, 10), (111, 0, 7, 7), (358, 0, 5, 5), (545, 0, 3, 3))
    p.brush("pole", "flag-pole", "staff", 7.1, (4,6), (-14, 0, 10, 10), (87, 0, 12, 12), (744, 0, 9, 9), (1012, 0, 9, 9))
    p.brush("pennant", "flag", "flag", 7.4, (4,5), (3, 149, 147, 4), (48, 151, 149, 4), (171, 155, 148, 5), (300, 166, 144, 5), (447, 168, 143, 4))
    p.brush("stripe", "flag", "stripe", 7.5, (4,6), (12, 244, 26, 3), (159, 248, 27, 3), (290, 255, 25, 3), (434, 263, 23, 3), off=6)


def scale100(p):
    p.brush("coat", "torso", "coat", 5, (16,20), (-91, 1, 105, 163), (57, -4, 128, 180), (302, -5, 132, 185), (444, 1, 70, 102))
    p.brush("lapel", "torso", "welt", 5.3, (7,9), (108, -124, 7, 15), (253, -137, 8, 15), (384, -106, 7, 14), off=48)
    p.brush("seat", "pelvis", "jean", 3.2, (12,17), (-119, 12, 94, 137), (-23, 7, 118, 153), (69, 1, 102, 142))
    p.pair("thigh", "thigh", "jean", 2.4, (15,19), (-12, 4, 86, 80), (105, 3, 92, 81), (397, 0, 56, 50))
    p.pair("shin", "shank", "jean", 2.6, (13,18), (-7, 0, 55, 50), (109, -11, 65, 55), (413, 1, 40, 39))
    p.pair("shoe", "foot", "shoe", 3, (11,14), (-61,-44,32,39),(24,-32,49,47),(145,-49,30,46))
    p.pair("toe", "toe", "shoe", 3.2, (9,13), (-28, 32, 29, 48), (31, 28, 25, 47), (77, 21, 18, 35))
    p.pair("arm", "upper-arm", "coat", 5.4, (16,19), (-9, 0, 63, 59), (93, 2, 63, 60), (311, 0, 46, 43))
    p.pair("forearm", "forearm", "coat", 5.55, (13,17), (-8, 0, 45, 43), (86, 3, 51, 45), (243, 0, 34, 32))
    p.brush("grip-l", "hand-l", "skin", 6.1, (10, 13), (-12, 0, 28, 29), (42, 8, 33, 34), (90, 18, 20, 22))
    p.brush("point-r", "hand-r", "skin", 6.1, (11,15), (-4, 0, 26, 29), (60, 4, 34, 36), (166, 1, 17, 20))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-31, -20, 54, 53), (46, -14, 51, 49), (111, -10, 50, 48))
    p.brush("face", "head", "skin", 7, (11,16), (-23, -34, 41, 43), (64, -48, 75, 66), (146, -29, 90, 78), (217, -6, 58, 60))
    p.brush("cap", "head", "cap", 7.3, (8,12), (149, -31, 98, 83), (166, -43, 118, 88), (201, -15, 94, 83), (249, -2, 52, 55))
    p.brush("pointer", "pointer", "staff", 7.2, (3,4), (0, 0, 9, 9), (86, 0, 10, 10), (332, 0, 6, 6), (545, 0, 4, 4))
    p.brush("pole", "flag-pole", "staff", 7.1, (4,6), (-14, 0, 11, 11), (125, 0, 12, 12), (1011, 0, 10, 10))
    p.brush("pennant", "flag", "flag", 7.4, (4,5), (4, 150, 147, 5), (88, 153, 149, 5), (273, 163, 146, 6), (446, 168, 143, 5))
    p.brush("stripe", "flag", "stripe", 7.5, (4,6), (13, 244, 27, 4), (232, 252, 27, 4), (433, 262, 24, 4), off=6)


def scale200(p):
    p.brush("coat", "torso", "coat", 5, (16,20), (-89, 1, 107, 164), (126, -6, 133, 185), (350, -3, 125, 179), (442, 1, 72, 104))
    p.brush("lapel", "torso", "welt", 5.3, (7,9), (109, -124, 8, 16), (278, -134, 9, 16), (382, -107, 8, 15), off=48)
    p.brush("seat", "pelvis", "jean", 3.2, (12,17), (-116, 11, 96, 139), (-3, 5, 119, 153), (68, 1, 103, 143))
    p.pair("thigh", "thigh", "jean", 2.4, (15,19), (-11, 4, 87, 81), (134, 2, 89, 78), (396, 0, 57, 51))
    p.pair("shin", "shank", "jean", 2.6, (13,18), (-6, 0, 56, 51), (136, -10, 63, 54), (412, 1, 41, 40))
    p.pair("shoe", "foot", "shoe", 3, (11,14), (-60,-43,33,40),(44,-35,47,48),(144,-48,31,47))
    p.pair("toe", "toe", "shoe", 3.2, (9,13), (-27, 32, 30, 49), (42, 27, 24, 46), (76, 21, 18, 36))
    p.pair("arm", "upper-arm", "coat", 5.4, (16,19), (-8, 0, 64, 60), (123, 1, 61, 57), (310, 0, 47, 44))
    p.pair("forearm", "forearm", "coat", 5.55, (13,17), (-7, 0, 46, 44), (105, 2, 49, 44), (242, 0, 34, 33))
    p.brush("grip-l", "hand-l", "skin", 6.1, (10, 13), (-11, 0, 29, 30), (52, 10, 33, 33), (89, 18, 21, 23))
    p.brush("point-r", "hand-r", "skin", 6.1, (11,15), (-4, 0, 27, 30), (74, 4, 34, 35), (165, 1, 18, 21))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-30, -19, 55, 54), (62, -12, 51, 49), (111, -10, 50, 49))
    p.brush("face", "head", "skin", 7, (11,16), (-22, -33, 42, 44), (85, -44, 81, 71), (165, -22, 89, 78), (215, -6, 60, 61))
    p.brush("cap", "head", "cap", 7.3, (8,12), (151, -30, 99, 84), (170, -42, 117, 89), (215, -11, 91, 81), (248, -2, 54, 56))
    p.brush("pointer", "pointer", "staff", 7.2, (3,4), (0, 0, 10, 10), (103, 0, 11, 11), (545, 0, 5, 5))
    p.brush("pole", "flag-pole", "staff", 7.1, (4,6), (-13, 0, 12, 12), (195, 0, 13, 13), (1011, 0, 11, 11))
    p.brush("pennant", "flag", "flag", 7.4, (4,5), (5, 150, 147, 6), (150, 155, 149, 6), (329, 166, 145, 7), (446, 168, 144, 6))
    p.brush("stripe", "flag", "stripe", 7.5, (4,6), (14, 244, 28, 5), (295, 255, 27, 5), (432, 261, 25, 5), off=6)


def scale500(p):
    p.brush("coat", "torso", "coat", 5, (16,20), (-87, 1, 109, 166), (178, -7, 136, 188), (372, -2, 121, 175), (440, 1, 74, 106))
    p.brush("seat", "pelvis", "jean", 3.2, (12,17), (-114, 10, 98, 141), (13, 4, 118, 152), (66, 1, 105, 144))
    p.pair("thigh", "thigh", "jean", 2.4, (15,19), (-10, 3, 88, 82), (158, 2, 86, 76), (394, 1, 59, 53))
    p.pair("shin", "shank", "jean", 2.6, (13,18), (-5, 0, 57, 52), (152, -9, 62, 53), (411, 1, 42, 40))
    p.pair("shoe", "foot", "shoe", 3, (11,14), (-59,-43,34,41),(59,-37,45,49),(143,-48,32,48))
    p.pair("toe", "toe", "shoe", 3.2, (9,13), (-26, 33, 31, 49), (75, 21, 19, 37))
    p.pair("arm", "upper-arm", "coat", 5.4, (16,19), (-7, 0, 65, 61), (145, 1, 59, 56), (309, 0, 48, 45))
    p.pair("forearm", "forearm", "coat", 5.55, (13,17), (-6, 0, 47, 45), (121, 2, 48, 43), (240, 0, 35, 34))
    p.brush("grip-l", "hand-l", "skin", 6.1, (10, 13), (-10, 0, 30, 30), (63, 12, 32, 32), (88, 18, 22, 24))
    p.brush("point-r", "hand-r", "skin", 6.1, (11,15), (-3, 0, 28, 30), (87, 4, 33, 34), (162, 1, 19, 21))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-29, -19, 56, 55), (110, -10, 51, 49))
    p.brush("face", "head", "skin", 7, (11,16), (-21, -32, 44, 45), (114, -37, 86, 75), (212, -6, 62, 63))
    p.brush("cap", "head", "cap", 7.3, (8,12), (153, -30, 100, 85), (177, -39, 115, 89), (247, -2, 56, 58))
    p.brush("pointer", "pointer", "staff", 7.2, (3,4), (0, 0, 12, 12), (545, 0, 6, 6))
    p.brush("pole", "flag-pole", "staff", 7.1, (4,6), (-12, 0, 14, 14), (1010, 0, 12, 12))
    p.brush("pennant", "flag", "flag", 7.4, (4,5), (6, 150, 148, 7), (191, 157, 150, 7), (445, 168, 145, 7))


paint("tour-guide", PALETTE, "pelvis",
      ["A raspberry flag rises above a guide in a green field jacket.","Eine himbeerfarbene Fahne ragt über einer Person in grüner Feldjacke auf."],
      ["The flag and the pointer each follow their own hand.","Fahne und Zeigestab folgen jeweils ihrer eigenen Hand."], [
    (50, scale50, [[[-144,-927],[21,-925],[232,-929],[127,-948],[-61,-943]],[[-231,-927],[1,-925],[231,-929],[116,-949],[-115,-944]],[[-144,-115],[21,-231],[232,0],[127,231],[-61,116]]],
     ["A dark fold edges the flag.","Eine dunkle Falte säumt die Fahne."],
     ["The cap bill angles forward.","Der Schirm der Kappe zeigt nach vorn."],
     ["Lettering disappears.","Schrift verschwindet."]),
    (100, scale100, [[[-158,-927],[29,-925],[247,-929],[138,-961],[-64,-956]],[[-244,-927],[5,-925],[244,-929],[125,-962],[-119,-957]],[[-158,-119],[29,-244],[247,0],[138,244],[-64,125]]],
     ["The long pointer extends the speaking gesture.","Der lange Stab verlängert die Sprechgeste."],
     ["The flag carries a second wash.","Die Fahne trägt eine zweite Lasur."],
     ["Fine rings fade.","Feine Ringe entfallen."]),
    (200, scale200, [[[-177,-927],[38,-925],[270,-929],[154,-979],[-69,-974]],[[-263,-927],[10,-925],[264,-929],[137,-980],[-126,-975]],[[-177,-126],[38,-263],[270,1],[154,264],[-69,137]]],
     ["The lifted pennant marks the group leader.","Die erhobene Fahne kennzeichnet die Gruppenleitung."],
     ["The jacket has one dark lapel.","Die Jacke hat ein dunkles Revers."],
     ["Buttons merge.","Knöpfe verschmelzen."]),
    (500, scale500, [[[-198,-927],[50,-925],[294,-929],[172,-998],[-74,-993]],[[-285,-927],[15,-925],[287,-929],[151,-999],[-135,-994]],[[-198,-135],[50,-285],[294,1],[172,287],[-74,151]]],
     ["Flag, pole and pointing arm remain distinct.","Fahne, Stange und Zeigearm bleiben unterscheidbar."],
     ["The flag becomes one broad wash.","Die Fahne wird zur breiten Lasur."],
     ["Lapel and flag stripe dissolve.","Revers und Fahnenstreifen entfallen."]),
])
