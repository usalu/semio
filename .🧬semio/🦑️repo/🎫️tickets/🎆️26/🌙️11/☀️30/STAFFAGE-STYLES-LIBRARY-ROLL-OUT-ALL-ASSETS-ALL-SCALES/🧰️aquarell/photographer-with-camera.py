"""🎨 A press photographer frames a shot beneath a backwards cap."""
from brush_page import paint

PALETTE = {
    "coat": ("softshell", "neutral-tint-pale", .77),
    "shade": ("softshell", "neutral-tint", .52),
    "pant": ("cotton-clothing", "yellow-ochre-pale", .82),
    "shoe": ("leather-shoe", "burnt-sienna", .58),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "cap": ("cap-fabric", "sap-green-pale", .77),
    "case": ("camera-body", "neutral-tint", .46),
    "rim": ("camera-body", "shadow-blue", .72),
    "badge": ("pointer-aluminium", "paper", .95),
}


def scale50(p):
    p.brush("jacket", "torso", "coat", 5, (17, 22), (-176, 0, 119, 164), (-81, 0, 125, 175), (54, -4, 120, 165), (190, -6, 133, 181), (308, -2, 130, 181), (392, 0, 112, 162), (431, 0, 83, 130))
    p.brush("side-wash", "torso", "shade", 5.3, (14, 17), (-151, 65, 33, 40), (-62, 78, 41, 46), (55, 75, 43, 47), (162, 61, 31, 37), off=-93, glaze=True)
    p.brush("hip", "pelvis", "pant", 4, (17, 21), (-95, 0, 104, 132), (-12, 0, 116, 146), (66, 0, 109, 137))
    p.pair("trousers", "thigh", "pant", 2, (17, 22), (-3, 0, 84, 78), (86, 3, 93, 82), (225, 5, 80, 69), (392, 0, 57, 51))
    p.pair("taper", "shank", "pant", 2.2, (15, 18), (-3, 0, 58, 52), (82, -11, 66, 57), (213, -9, 55, 48), (428, 0, 40, 40))
    p.pair("shoe", "foot", "shoe", 2.4, (12, 13), (-58, -42, 33, 40), (10, -49, 34, 45), (86, -53, 31, 50), (140, -54, 25, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-30, 27, 25, 48), (9, 25, 23, 48), (67, 16, 16, 36))
    p.pair("upper", "upper-arm", "coat", 3, (19, 21), (-3, 0, 62, 59), (68, 0, 67, 62), (174, 0, 57, 52), (304, 0, 44, 42))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 17), (-3, 0, 46, 43), (63, 4, 50, 46), (151, 2, 42, 38), (238, 0, 33, 32))
    p.pair("grasp", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (47, 4, 39, 33), (99, 6, 35, 29), (150, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 49), (37, 0, 54, 51), (95, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (15, 18), (-44, -27, 46, 45), (-1, -21, 81, 68), (55, -13, 95, 78), (108, -3, 86, 75), (145, 0, 63, 59))
    p.brush("cap", "head", "cap", 7.3, (10, 15), (84, -5, 92, 81), (109, -4, 98, 85), (143, 4, 88, 77), (165, 7, 69, 60))
    p.brush("backward-visor", "head", "cap", 7.4, (4, 5), (87, 94, 68, 61), (93, 95, 72, 65), (101, 92, 62, 60))
    p.brush("camera", "camera", "case", 8, (4, 5), (0, -2, 39, 56), (9, -2, 46, 69), (62, -2, 46, 68), (73, -2, 39, 57), off=-14)
    p.brush("prism", "camera", "case", 8.2, (4, 5), (7, 49, 13, 22), (18, 55, 17, 29), (55, 54, 17, 28), (65, 49, 12, 22))
    p.brush("lens", "camera", "case", 8.2, (4, 4), (69, 0, 39, 39), (83, 0, 43, 43), (101, 0, 42, 42), (119, 0, 47, 47), (153, 0, 46, 46), (166, 0, 41, 41))
    p.brush("glass", "camera", "rim", 8.3, (3, 3), (161, 0, 42, 42), (169, 0, 45, 45), (175, 0, 39, 39))
    p.brush("press-pass", "torso", "badge", 5.7, (3, 4), (93, -124, 4, 24), (99, -126, 5, 29), (154, -124, 5, 28), (158, -123, 4, 24), off=-23)
    p.pencil_mm("lanyard","torso",[(386,-81,-69),(251,-128,-44),(157,-123,-22),(248,-124,18),(380,-75,59)],5.8)
    p.stroke("shutter-grip","camera","case",8.4,[(18,-1,-64,23,18),(46,-3,-69,28,21),(82,-1,-63,21,16)])


def scale100(p):
    p.brush("jacket", "torso", "coat", 5, (17, 22), (-178, 0, 118, 164), (-42, 0, 125, 175), (102, -4, 124, 170), (249, -5, 133, 183), (361, -2, 122, 173), (427, 0, 85, 130))
    p.brush("side-wash", "torso", "shade", 5.3, (14, 17), (-147, 65, 33, 40), (-25, 79, 43, 47), (155, 62, 32, 38), off=-93, glaze=True)
    p.brush("hip", "pelvis", "pant", 4, (17, 21), (-96, 0, 104, 131), (1, 0, 116, 145), (65, 0, 109, 136))
    p.pair("trousers", "thigh", "pant", 2, (17, 22), (-3, 0, 84, 78), (106, 3, 93, 82), (263, 5, 76, 65), (390, 0, 58, 51))
    p.pair("taper", "shank", "pant", 2.2, (15, 18), (-3, 0, 58, 52), (99, -11, 66, 57), (427, 0, 40, 40))
    p.pair("shoe", "foot", "shoe", 2.4, (12, 13), (-57, -42, 33, 40), (32, -51, 34, 46), (139, -54, 26, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-31, 27, 25, 48), (21, 23, 22, 46), (65, 17, 16, 36))
    p.pair("upper", "upper-arm", "coat", 3, (19, 21), (-3, 0, 62, 59), (84, 0, 67, 62), (204, 0, 53, 49), (301, 0, 45, 42))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 17), (-3, 0, 46, 43), (78, 4, 50, 46), (236, 0, 33, 32))
    p.pair("grasp", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (62, 4, 39, 33), (148, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 49), (50, 0, 54, 51), (94, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (15, 18), (-46, -27, 46, 45), (17, -19, 86, 71), (80, -8, 93, 78), (142, 0, 65, 60))
    p.brush("cap", "head", "cap", 7.3, (10, 15), (85, -5, 92, 81), (119, -2, 99, 85), (162, 7, 71, 61))
    p.brush("backward-visor", "head", "cap", 7.4, (4, 5), (87, 94, 67, 61), (96, 95, 72, 64), (101, 92, 64, 59))
    p.brush("camera", "camera", "case", 8, (4, 5), (-1, -2, 39, 56), (14, -2, 46, 69), (60, -2, 46, 69), (74, -2, 39, 57), off=-14)
    p.brush("prism", "camera", "case", 8.2, (4, 5), (7, 49, 13, 23), (29, 55, 17, 29), (63, 49, 13, 22))
    p.brush("lens", "camera", "case", 8.2, (4, 4), (69, 0, 39, 39), (91, 0, 43, 43), (122, 0, 47, 47), (164, 0, 42, 42))
    p.brush("glass", "camera", "rim", 8.3, (3, 3), (159, 0, 43, 43), (169, 0, 45, 45), (176, 0, 39, 39))
    p.brush("press-pass", "torso", "badge", 5.7, (3, 4), (96, -124, 6, 24), (107, -126, 7, 29), (154, -124, 6, 26), off=-23)
    p.pencil_mm("lanyard","torso",[(380,-77,-67),(155,-123,-22),(378,-74,57)],5.8)


def scale200(p):
    p.brush("jacket", "torso", "coat", 5, (17, 22), (-180, 0, 118, 164), (-15, 0, 125, 174), (158, -5, 128, 175), (299, -3, 132, 183), (424, 0, 87, 131))
    p.brush("hip", "pelvis", "pant", 4, (17, 21), (-97, 0, 104, 132), (10, 0, 115, 144), (64, 0, 109, 136))
    p.pair("trousers", "thigh", "pant", 2, (17, 22), (-3, 0, 84, 77), (129, 4, 91, 81), (388, 0, 58, 52))
    p.pair("taper", "shank", "pant", 2.2, (15, 18), (-3, 0, 58, 52), (110, -10, 65, 56), (426, 0, 41, 40))
    p.pair("shoe", "foot", "shoe", 2.4, (12, 13), (-57, -42, 33, 41), (48, -51, 34, 47), (138, -54, 26, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-31, 27, 26, 48), (29, 22, 21, 45), (62, 17, 17, 35))
    p.pair("upper", "upper-arm", "coat", 3, (19, 21), (-3, 0, 62, 59), (99, 0, 66, 61), (299, 0, 45, 42))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 17), (-3, 0, 46, 43), (91, 3, 49, 45), (233, 0, 34, 32))
    p.pair("grasp", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (71, 4, 38, 33), (145, 0, 25, 22))
    p.brush("cheek", "head", "skin", 7, (15, 18), (-54, -22, 46, 45), (29, -16, 88, 73), (94, -4, 90, 77), (140, 0, 65, 60))
    p.brush("cap", "head", "cap", 7.3, (10, 15), (87, -5, 92, 81), (129, 1, 96, 83), (159, 7, 73, 62))
    p.brush("backward-visor", "head", "cap", 7.4, (4, 5), (87, 93, 68, 61), (98, 95, 71, 63), (102, 92, 65, 60))
    p.brush("camera", "camera", "case", 8, (4, 5), (-1, -2, 40, 57), (22, -2, 47, 69), (60, -2, 46, 68), (74, -2, 40, 57), off=-14)
    p.brush("prism", "camera", "case", 8.2, (4, 5), (8, 48, 14, 24), (37, 55, 18, 29), (62, 50, 13, 23))
    p.brush("lens", "camera", "case", 8.2, (4, 4), (68, 0, 40, 40), (104, 0, 44, 44), (134, 0, 47, 47), (162, 0, 42, 42))
    p.brush("glass", "camera", "rim", 8.3, (3, 3), (157, 0, 43, 43), (170, 0, 46, 46), (176, 0, 40, 40))


def scale500(p):
    p.brush("jacket", "torso", "coat", 5, (17, 22), (-181, 0, 118, 165), (17, 0, 125, 173), (199, -5, 131, 178), (329, -3, 129, 181), (419, 0, 89, 132))
    p.brush("hip", "pelvis", "pant", 4, (17, 21), (-98, 0, 104, 132), (16, 0, 114, 144), (62, 0, 109, 135))
    p.pair("trousers", "thigh", "pant", 2, (17, 22), (-3, 0, 84, 77), (147, 4, 90, 80), (385, 0, 59, 52))
    p.pair("taper", "shank", "pant", 2.2, (15, 18), (-3, 0, 59, 53), (122, -9, 65, 56), (423, 0, 41, 41))
    p.pair("shoe", "foot", "shoe", 2.4, (12, 13), (-55, -42, 34, 41), (55, -51, 34, 48), (145, -55, 26, 48), (217, -65, 17, 35))
    p.pair("upper", "upper-arm", "coat", 3, (19, 21), (-3, 0, 62, 59), (115, 0, 66, 61), (296, 0, 46, 43))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 17), (-3, 0, 46, 43), (99, 3, 49, 45), (231, 0, 34, 32))
    p.pair("grasp", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (79, 4, 38, 33), (142, 0, 25, 22))
    p.brush("cheek", "head", "skin", 7, (15, 18), (-63, -17, 47, 45), (38, -14, 89, 74), (101, -3, 89, 76), (139, 0, 65, 61))
    p.brush("cap", "head", "cap", 7.3, (10, 15), (91, -4, 92, 81), (138, 2, 92, 80), (156, 7, 75, 63))
    p.brush("backward-visor", "head", "cap", 7.4, (4, 5), (88, 94, 70, 62), (99, 94, 71, 63), (103, 92, 65, 60))
    p.brush("camera", "camera", "case", 8, (4, 5), (-2, -2, 40, 57), (30, -2, 48, 70), (72, -2, 41, 58), off=-14)
    p.brush("lens", "camera", "case", 8.2, (4, 4), (66, 0, 42, 42), (112, 0, 46, 46), (159, 0, 45, 45))
    p.brush("glass", "camera", "rim", 8.3, (3, 3), (154, 0, 44, 44), (168, 0, 47, 47), (176, 0, 41, 41))


paint("photographer-with-camera", PALETTE, "toe-r",
      ["A green cap tips backwards as a blue lens meets the eye.","Eine grüne Kappe kippt nach hinten, während ein blaues Objektiv das Auge trifft."],
      ["One palm supports the lens and the other closes around the shutter grip.","Eine Handfläche stützt das Objektiv, die andere umschließt den Auslösergriff."], [
    (50, scale50, [[[-224,-930],[22,-925],[298,-934],[140,-962],[-148,-953]],[[-259,-931],[17,-924],[281,-935],[126,-963],[-184,-954]],[[-216,-167],[29,-239],[302,-169],[151,3],[-149,33]]],
     ["The blue glass sits in a graphite barrel.","Das blaue Glas sitzt in einem graphitfarbenen Tubus."],
     ["A pale rectangle carries the press pass.","Ein helles Rechteck trägt den Presseausweis."],
     ["Printed letters disappear.","Gedruckte Buchstaben entfallen."]),
    (100, scale100, [[[-237,-934],[34,-925],[312,-940],[125,-978],[-161,-965]],[[-274,-935],[29,-924],[295,-941],[111,-979],[-199,-967]],[[-231,-181],[45,-253],[316,-184],[138,17],[-163,48]]],
     ["The backwards brim balances the zoom lens.","Der rückwärtige Schirm balanciert das Zoomobjektiv."],
     ["The prism keeps a square shoulder.","Das Prisma behält eine kantige Schulter."],
     ["Dial notches dissolve.","Drehradkerben entfallen."]),
    (200, scale200, [[[-251,-940],[50,-925],[328,-947],[109,-1003],[-180,-982]],[[-291,-940],[44,-924],[311,-948],[96,-1004],[-217,-985]],[[-247,-198],[61,-270],[333,-201],[120,36],[-182,65]]],
     ["A small black camera meets two hands.","Eine kleine schwarze Kamera trifft zwei Hände."],
     ["The lens ring catches the light.","Der Objektivring fängt Licht."],
     ["The press pass vanishes.","Der Presseausweis entfällt."]),
    (500, scale500, [[[-272,-950],[71,-925],[350,-959],[90,-1040],[-202,-1007]],[[-312,-950],[65,-924],[332,-961],[74,-1042],[-240,-1012]],[[-269,-220],[83,-293],[355,-223],[96,58],[-204,86]]],
     ["A long lens and a green cap mark the photographer.","Ein langes Objektiv und eine grüne Kappe kennzeichnen den Fotografen."],
     ["The leather shoes merge across the toes.","Die Lederschuhe verschmelzen über den Zehen."],
     ["The prism merges.","Das Prisma verschmilzt."]),
])
