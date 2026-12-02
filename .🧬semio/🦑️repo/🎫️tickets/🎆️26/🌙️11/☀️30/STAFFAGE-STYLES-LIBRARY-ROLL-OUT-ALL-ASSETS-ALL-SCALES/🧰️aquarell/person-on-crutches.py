"""🎨 Three-point gait, worn aluminium and a left orthopaedic boot."""
from brush_page import paint

PALETTE = {
    "hood": ("fleece-hoodie", "sap-green-pale", .81),
    "shade": ("fleece-hoodie", "sap-green", .54),
    "short": ("polyester-short", "neutral-tint", .57),
    "flesh": ("skin-light", "burnt-sienna-pale", .84),
    "hair": ("hair-dark", "sepia", .40),
    "mesh": ("sneaker-mesh", "paper", .95),
    "boot": ("boot-shell", "neutral-tint", .49),
    "pipe": ("alu-anodised", "shadow-blue", .78),
    "grip": ("rubber-black", "neutral-tint", .42),
    "cuff": ("cuff-polymer", "neutral-tint-pale", .74),
}


def scale50(p):
    p.brush("sweatshirt", "torso", "hood", 5, (20, 26), (-222, 2, 114, 155), (-132, 1, 125, 162), (-12, -3, 122, 157), (129, -11, 123, 169), (213, -11, 119, 173), (264, 0, 86, 138))
    p.brush("hood-fold", "torso", "shade", 5.3, (12, 17), (193, 42, 66, 106), (232, 44, 74, 111), (263, 32, 63, 100), (276, 25, 48, 81))
    p.brush("seat", "pelvis", "short", 4, (20, 23), (-90, 4, 110, 133), (-27, 2, 120, 146), (60, 1, 111, 137))
    p.pair("athletic-shorts", "thigh", "short", 2.4, (17, 10), (-12, 0, 85, 78), (72, 3, 94, 83), (158, 4, 88, 79), (239, 5, 80, 74))
    p.pair("bare-knee", "thigh", "flesh", 2, (17, 20), (212, 4, 70, 62), (288, 6, 74, 63), (365, 5, 66, 57), (424, 1, 54, 50))
    p.pair("calf", "shank", "flesh", 2, (15, 19), (-5, 1, 57, 51), (86, -12, 69, 56), (166, -15, 63, 51), (297, -6, 46, 41), (409, 1, 35, 34))
    p.brush("splint", "shank-l", "boot", 2.4, (9, 13), (134, 2, 70, 63), (159, 3, 75, 65), (241, 4, 68, 60), (337, 3, 57, 51), (416, 1, 55, 49))
    p.brush("boot-foot", "foot-l", "boot", 2.7, (17, 16), (-45, -83, 36, 48), (10, -59, 48, 53), (90, -18, 47, 59), (173, 13, 39, 60), (237, 38, 27, 48))
    p.brush("trainer", "foot-r", "mesh", 2.6, (14, 17), (-29, -79, 33, 39), (23, -52, 41, 46), (103, -10, 39, 51), (157, 16, 30, 45))
    p.brush("toe", "toe-r", "mesh", 2.7, (11, 13), (-36, 35, 31, 49), (4, 32, 30, 48), (56, 21, 18, 36))
    p.pair("upper-arm", "arm", "hood", 3, (22, 22), (-2, 0, 63, 59), (74, 1, 67, 61), (184, 3, 56, 52), (310, 0, 43, 42))
    p.pair("forearm", "forearm", "hood", 3.2, (16, 17), (-2, 0, 46, 43), (63, 4, 50, 46), (145, 2, 42, 39), (239, 1, 34, 33))
    p.pair("palms", "hand", "flesh", 6, (13, 17), (-3, 1, 33, 30), (54, 6, 42, 34), (105, 9, 38, 31), (150, 2, 25, 22))
    p.brush("face", "head", "flesh", 7, (15, 17), (-77, -26, 45, 45), (-37, -27, 80, 67), (31, -19, 94, 77), (88, -4, 88, 78), (130, 2, 65, 60))
    p.brush("short-hair", "head", "hair", 7.3, (10, 13), (34, 50, 48, 63), (75, 30, 78, 78), (114, 11, 90, 81), (143, 6, 64, 61))
    for side,k in [("l",1),("r",-1)]:
        bone="crutch-"+side
        p.stroke("upper-"+side,bone,"pipe",7.5,[(-9,0,0,13,14),(46,0,4*k,14,15),(439,0,38*k,13,14),(466,0,40*k,14,16)])
        p.stroke("lower-"+side,bone,"pipe",7.5,[(455,0,39*k,10,11),(668,0,58*k,11,11),(847,0,73*k,10,11)])
        p.stroke("ferrule-"+side,bone,"grip",7.6,[(832,0,72*k,17,17),(854,0,74*k,21,20),(892,0,77*k,25,24),(899,0,78*k,23,23)])
        p.upright("grip-"+side,bone,"grip",7.7,[(0,1,0,19,18,2),(5,38,0,17,18,2),(12,91,0,18,17,2),(17,120,0,20,19,2)])
        p.brush("cuff-"+side,"forearm-"+side,"cuff",6.4,(5,6),(55,0,52,48),(70,0,55,50),(114,0,53,49),(137,0,50,47))


def scale100(p):
    p.brush("sweatshirt", "torso", "hood", 5, (21, 27), (-223, 2, 115, 153), (-109, 1, 125, 162), (44, -6, 121, 160), (194, -11, 124, 170), (263, 0, 88, 138))
    p.brush("hood-fold", "torso", "shade", 5.3, (14, 18), (192, 42, 66, 105), (239, 42, 74, 109), (273, 25, 50, 82))
    p.brush("seat", "pelvis", "short", 4, (21, 24), (-92, 4, 110, 134), (-15, 2, 120, 145), (62, 1, 110, 135))
    p.pair("athletic-shorts", "thigh", "short", 2.4, (18, 12), (-12, 0, 85, 78), (94, 3, 93, 82), (238, 5, 80, 74))
    p.pair("bare-knee", "thigh", "flesh", 2, (18, 22), (210, 4, 70, 63), (309, 6, 71, 62), (423, 1, 55, 50))
    p.pair("calf", "shank", "flesh", 2, (17, 20), (-5, 1, 57, 51), (99, -13, 69, 57), (220, -11, 54, 46), (409, 1, 35, 34))
    p.brush("splint", "shank-l", "boot", 2.4, (10, 15), (135, 2, 70, 64), (177, 3, 74, 65), (282, 4, 64, 57), (416, 1, 55, 49))
    p.brush("boot-foot", "foot-l", "boot", 2.7, (18, 17), (-45, -81, 36, 48), (22, -51, 49, 55), (111, -9, 45, 59), (235, 38, 29, 49))
    p.brush("trainer", "foot-r", "mesh", 2.6, (15, 17), (-30, -78, 33, 40), (35, -45, 42, 47), (154, 16, 31, 45))
    p.brush("toe", "toe-r", "mesh", 2.7, (12, 15), (-34, 35, 31, 49), (18, 30, 28, 46), (56, 22, 18, 35))
    p.pair("upper-arm", "arm", "hood", 3, (22, 23), (-2, 0, 63, 60), (83, 2, 66, 62), (209, 3, 53, 49), (308, 0, 44, 42))
    p.pair("forearm", "forearm", "hood", 3.2, (18, 19), (-3, 0, 46, 43), (81, 3, 49, 46), (237, 1, 34, 32))
    p.pair("palms", "hand", "flesh", 6, (15, 18), (-5, 1, 33, 30), (67, 7, 42, 34), (149, 3, 25, 22))
    p.brush("face", "head", "flesh", 7, (16, 19), (-78, -25, 46, 45), (-25, -26, 84, 69), (52, -16, 93, 78), (129, 1, 66, 61))
    p.brush("short-hair", "head", "hair", 7.3, (12, 15), (34, 50, 48, 62), (83, 26, 80, 79), (121, 8, 87, 78), (141, 5, 65, 59))
    for side,k in [("l",1),("r",-1)]:
        b="crutch-"+side
        p.stroke("telescoping-pole-"+side,b,"pipe",7.5,[(-9,0,0,15,15),(451,0,39*k,15,15),(473,0,41*k,12,12),(846,0,73*k,12,12)])
        p.stroke("ferrule-"+side,b,"grip",7.6,[(833,0,72*k,18,17),(870,0,75*k,23,22),(899,0,78*k,24,24)])
        p.upright("handle-"+side,b,"grip",7.7,[(0,0,0,19,18,2),(9,64,0,18,18,2),(17,120,0,20,20,2)])
        p.brush("cuff-"+side,"forearm-"+side,"cuff",6.4,(6,7),(55,0,52,48),(84,0,55,51),(136,0,51,48))


def scale200(p):
    p.brush("sweatshirt", "torso", "hood", 5, (22, 28), (-224, 2, 115, 154), (-85, 1, 125, 162), (91, -8, 122, 164), (203, -10, 123, 171), (261, 1, 88, 137))
    p.brush("hood-fold", "torso", "shade", 5.3, (15, 21), (196, 43, 65, 103), (240, 39, 73, 109), (269, 28, 54, 86))
    p.brush("seat", "pelvis", "short", 4, (23, 23), (-90, 4, 109, 134), (1, 2, 118, 144), (60, 0, 111, 135))
    p.pair("athletic-shorts", "thigh", "short", 2.4, (20, 13), (-13, 0, 84, 78), (117, 4, 91, 82), (237, 5, 81, 73))
    p.pair("bare-knee", "thigh", "flesh", 2, (20, 23), (208, 3, 70, 62), (324, 5, 70, 61), (419, 0, 55, 51))
    p.pair("calf", "shank", "flesh", 2, (19, 21), (-5, 1, 58, 51), (104, -12, 69, 56), (246, -10, 51, 44), (407, 0, 35, 34))
    p.brush("splint", "shank-l", "boot", 2.4, (12, 16), (137, 2, 72, 63), (198, 3, 73, 64), (413, 1, 56, 50))
    p.brush("boot-foot", "foot-l", "boot", 2.7, (19, 18), (-45, -79, 38, 49), (41, -42, 49, 56), (142, 2, 43, 60), (233, 39, 29, 48))
    p.brush("trainer", "foot-r", "mesh", 2.6, (16, 18), (-29, -78, 34, 40), (43, -40, 42, 48), (153, 15, 32, 45))
    p.brush("toe", "toe-r", "mesh", 2.7, (13, 16), (-34, 35, 32, 49), (24, 29, 27, 46), (54, 21, 18, 34))
    p.pair("upper-arm", "arm", "hood", 3, (23, 24), (-1, 0, 62, 60), (98, 2, 66, 61), (307, 0, 44, 42))
    p.pair("forearm", "forearm", "hood", 3.2, (19, 20), (-2, 0, 45, 43), (86, 3, 48, 46), (235, 1, 35, 33))
    p.pair("palms", "hand", "flesh", 6, (16, 20), (-4, 1, 34, 30), (72, 6, 40, 34), (148, 2, 25, 23))
    p.brush("face", "head", "flesh", 7, (18, 20), (-81, -18, 45, 45), (-18, -21, 85, 71), (62, -12, 91, 78), (128, 1, 66, 60))
    p.brush("short-hair", "head", "hair", 7.3, (13, 16), (39, 50, 46, 61), (91, 22, 84, 79), (138, 5, 67, 61))
    for side,k in [("l",1),("r",-1)]:
        b="crutch-"+side
        p.stroke("pole-"+side,b,"pipe",7.5,[(-10,0,0,16,16),(437,0,38*k,15,15),(843,0,73*k,14,14)])
        p.stroke("foot-"+side,b,"grip",7.6,[(831,0,72*k,19,19),(866,0,75*k,24,23),(899,0,78*k,25,25)])
        p.upright("grip-"+side,b,"grip",7.7,[(0,0,0,21,20,2),(9,63,0,20,19,2),(17,119,0,22,20,2)])


def scale500(p):
    p.brush("sweatshirt", "torso", "hood", 5, (24, 30), (-224, 2, 115, 152), (-58, 1, 123, 159), (136, -9, 124, 165), (222, -8, 116, 166), (262, 1, 88, 134))
    p.brush("seat", "pelvis", "short", 4, (24, 24), (-90, 3, 111, 134), (4, 1, 118, 145), (62, 0, 109, 134))
    p.pair("athletic-shorts", "thigh", "short", 2.4, (21, 15), (-14, 0, 84, 78), (121, 4, 91, 80), (235, 5, 81, 74))
    p.pair("bare-knee", "thigh", "flesh", 2, (22, 24), (207, 3, 69, 62), (331, 5, 69, 60), (418, 0, 55, 50))
    p.pair("calf", "shank", "flesh", 2, (20, 23), (-5, 1, 57, 51), (110, -11, 68, 56), (404, 1, 36, 35))
    p.brush("splint", "shank-l", "boot", 2.4, (14, 17), (138, 2, 71, 63), (220, 4, 71, 62), (411, 2, 57, 50))
    p.brush("boot-foot", "foot-l", "boot", 2.7, (21, 19), (-43, -79, 38, 48), (46, -39, 49, 57), (151, 7, 43, 59), (231, 37, 29, 48))
    p.brush("trainer", "foot-r", "mesh", 2.6, (17, 18), (-29, -78, 34, 40), (45, -39, 43, 49), (149, 14, 33, 46), (228, 45, 21, 34))
    p.pair("upper-arm", "arm", "hood", 3, (24, 25), (-2, 0, 62, 59), (110, 2, 65, 61), (304, 0, 45, 43))
    p.pair("forearm", "forearm", "hood", 3.2, (20, 22), (-2, 0, 46, 43), (91, 3, 49, 45), (234, 1, 35, 33))
    p.pair("palms", "hand", "flesh", 6, (17, 21), (-4, 1, 34, 30), (78, 6, 40, 34), (146, 2, 26, 23))
    p.brush("face", "head", "flesh", 7, (22, 22), (-84, -15, 46, 45), (-11, -22, 86, 71), (73, -9, 89, 77), (127, 1, 66, 60))
    p.brush("short-hair", "head", "hair", 7.3, (14, 18), (43, 49, 46, 60), (95, 19, 84, 79), (137, 6, 67, 60))
    for side,k in [("l",1),("r",-1)]:
        b="crutch-"+side
        p.stroke("staff-"+side,b,"pipe",7.5,[(-11,0,0,21,21),(413,0,36*k,20,20),(842,0,73*k,19,19)])
        p.stroke("tip-"+side,b,"grip",7.6,[(827,0,71*k,22,22),(869,0,75*k,26,25),(898,0,78*k,27,26)])
        p.upright("handle-"+side,b,"grip",7.7,[(0,0,0,24,22,2),(9,65,0,21,21,2),(17,118,0,22,22,2)])


paint("person-on-crutches", PALETTE, "toe-r",
      ["Cool aluminium brackets a warm raised leg.","Kühles Aluminium rahmt das warme angehobene Bein ein."],
      ["Each crutch pivots from its own hand and supports the swing past the walking boot.","Jede Stütze dreht sich aus der eigenen Hand und trägt den Schwung am Gehschuh vorbei."], [
    (50, scale50, [[[-339,-8],[4,0],[423,-12],[237,-43],[-214,-29]],[[-413,-8],[2,0],[405,-12],[188,-42],[-258,-33]],[[-356,-287],[-4,-414],[406,-305],[248,22],[-266,53]]],
     ["Blue aluminium breaks at the telescopic collar.","Blaues Aluminium teilt sich an der Teleskopmanschette."],
     ["The rubber tips and orthopaedic boot carry darker edges.","Gummipuffer und Orthese tragen dunklere Ränder."],
     ["Small rivets dissolve.","Kleine Nieten entfallen."]),
    (100, scale100, [[[-349,-10],[12,0],[433,-16],[223,-56],[-228,-39]],[[-423,-10],[12,1],[414,-16],[174,-56],[-268,-42]],[[-363,-295],[9,-425],[415,-314],[234,35],[-281,64]]],
     ["Two graphite tips meet the ground below green sleeves.","Zwei graphitfarbene Puffer treffen unter grünen Ärmeln den Boden."],
     ["The cuff and grip retain separate washes.","Manschette und Griff behalten eigene Lasuren."],
     ["Latch hardware merges.","Die Verschlüsse gehen auf."]),
    (200, scale200, [[[-361,-16],[23,0],[444,-22],[213,-82],[-241,-57]],[[-432,-15],[26,1],[427,-22],[163,-81],[-279,-60]],[[-373,-306],[24,-436],[425,-324],[221,47],[-292,75]]],
     ["The raised leg contrasts with the planted shafts.","Das angehobene Bein hebt sich von den aufgesetzten Schäften ab."],
     ["The poles use a continuous wash.","Die Holme erhalten eine durchgehende Lasur."],
     ["Metal joints disappear.","Metallgelenke entfallen."]),
    (500, scale500, [[[-376,-25],[39,0],[459,-32],[197,-119],[-255,-82]],[[-445,-25],[40,1],[444,-35],[149,-122],[-296,-84]],[[-386,-319],[40,-449],[437,-337],[206,62],[-308,88]]],
     ["Two blue lines support the swinging figure.","Zwei blaue Linien stützen die schwingende Figur."],
     ["The dark boot balances a white shoe.","Der dunkle Gehschuh balanciert einen weißen Schuh."],
     ["The sleeve folds disappear.","Ärmelfalten entfallen."]),
])
