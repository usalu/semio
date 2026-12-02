"""🎨 An ochre safety vest and blue total station on a splayed aluminium tripod."""
from brush_page import paint

PALETTE = {
    "vest": ("hi-vis-polyester", "yellow-ochre-pale", .84),
    "strip": ("retroreflective", "paper", .93),
    "shirt": ("tee-cotton", "shadow-blue", .78),
    "trouser": ("cotton-clothing", "neutral-tint-pale", .75),
    "shoe": ("leather-shoe", "sepia", .49),
    "skin": ("skin", "burnt-sienna-pale", .8),
    "hat": ("hdpe-shell", "yellow-ochre", .80),
    "rail": ("anodised-aluminium", "burnt-sienna-pale", .79),
    "hub": ("tripod-steel", "neutral-tint", .63),
    "case": ("instrument-housing", "ultramarine-pale", .82),
    "glass": ("display-glass", "sepia", .46),
}


def scale50(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-86, -8, 104, 161), (30, -14, 123, 181), (257, -11, 138, 184), (402, -3, 122, 173), (455, 2, 70, 99))
    p.brush("reflector", "torso", "strip", 5.3, (5,6), (64, -15, 125, 180), (81, -15, 127, 182), (99, -15, 127, 183))
    p.brush("seat", "pelvis", "trouser", 3, (12,17), (-106, 6, 89, 131), (-21, 3, 111, 150), (75, 0, 100, 141))
    p.pair("thigh", "thigh", "trouser", 2.4, (15,19), (-17, 2, 83, 79), (90, 3, 88, 77), (244, 1, 69, 60), (384, 0, 53, 47))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-7, 0, 52, 47), (86, -11, 63, 52), (227, -6, 51, 43), (391, 0, 38, 38))
    p.pair("boot", "foot", "shoe", 3, (12,14), (-65,-48,32,38),(0,-31,53,48),(61,-43,44,52),(127,-55,31,49))
    p.pair("toe", "toe", "shoe", 3.2, (8,12), (-28, 32, 28, 47), (14, 30, 24, 46), (72, 21, 17, 34))
    p.pair("arm", "upper-arm", "shirt", 5.4, (15,18), (-10, 0, 61, 57), (81, 1, 63, 58), (188, 1, 51, 48), (285, 0, 43, 42))
    p.pair("lower", "forearm", "skin", 5.5, (12,17), (-8, 0, 42, 39), (61, 4, 48, 42), (147, 3, 38, 33), (245, 0, 27, 27))
    p.pair("palm", "hand", "skin", 6, (10,15), (-5, 0, 25, 27), (44, 4, 32, 35), (96, 5, 28, 31), (150, 1, 15, 18))
    p.brush("neck", "neck", "skin", 6.4, (10,14), (-38, -19, 54, 53), (38, -15, 50, 48), (108, -11, 48, 47))
    p.brush("face", "head", "skin", 7, (11,15), (-26, -32, 41, 42), (31, -53, 62, 57), (98, -36, 84, 72), (158, -12, 85, 73), (191, -3, 62, 60))
    p.brush("helmet", "head", "hat", 7.4, (7,12), (139, -19, 100, 89), (148, -23, 115, 98), (163, -11, 96, 88), (204, 2, 88, 84), (240, 9, 48, 52))
    p.brush("plate", "tripod", "hub", 2.4, (6,8), (1272, 0, 48, 54), (1292, 0, 62, 65), (1320, 0, 62, 65))
    p.brush("base", "instrument", "case", 3, (6,8), (2, 0, 59, 63), (33, 0, 65, 68), (62, 0, 81, 82), (120, 0, 77, 82))
    p.brush("fork-l", "instrument", "case", 3.2, (6,8), (110, 0, 42, 16), (151, 0, 44, 17), (254, 0, 43, 15), (274, 0, 30, 14), off=65)
    p.brush("fork-r", "instrument", "case", 3.25, (6,8), (110, 0, 42, 16), (151, 0, 44, 17), (254, 0, 43, 15), (274, 0, 30, 14), off=-65)
    p.brush("scope", "instrument", "glass", 3.5, (5,7), (159, 2, 82, 35), (175, 7, 105, 40), (201, 8, 103, 38), (219, 2, 78, 33))
    p.brush("leg-a", "tripod-leg-a", "rail", 1.8, (5,6), (2, 0, 19, 21), (350, 0, 25, 25), (789, 0, 21, 21), (1397, 0, 9, 10))
    p.brush("leg-b", "tripod-leg-b", "rail", 1.8, (5,6), (2, 0, 19, 21), (350, 0, 25, 25), (789, 0, 21, 21), (1397, 0, 9, 10))
    p.brush("leg-c", "tripod-leg-c", "rail", 1.8, (5,6), (2, 0, 19, 21), (350, 0, 25, 25), (789, 0, 21, 21), (1397, 0, 9, 10))


def scale100(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-85, -8, 105, 162), (71, -13, 127, 183), (345, -6, 133, 182), (454, 2, 72, 101))
    p.brush("reflector", "torso", "strip", 5.3, (5,6), (65, -15, 126, 180), (87, -15, 128, 183), (101, -15, 128, 184))
    p.brush("seat", "pelvis", "trouser", 3, (12,17), (-104, 6, 91, 133), (-10, 3, 113, 151), (73, 0, 101, 142))
    p.pair("thigh", "thigh", "trouser", 2.4, (15,19), (-16, 2, 84, 80), (113, 3, 86, 75), (385, 0, 54, 48))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-7, 0, 53, 48), (108, -10, 62, 52), (390, 0, 39, 39))
    p.pair("boot", "foot", "shoe", 3, (12,14), (-64,-48,33,39),(19,-33,54,49),(126,-55,32,49))
    p.pair("toe", "toe", "shoe", 3.2, (8,12), (-28, 32, 29, 48), (24, 28, 24, 46), (72, 21, 18, 35))
    p.pair("arm", "upper-arm", "shirt", 5.4, (15,18), (-9, 0, 62, 57), (105, 1, 61, 56), (284, 0, 44, 42))
    p.pair("lower", "forearm", "skin", 5.5, (12,17), (-7, 0, 43, 40), (81, 4, 47, 41), (245, 0, 28, 27))
    p.pair("palm", "hand", "skin", 6, (10,15), (-4, 0, 26, 28), (60, 4, 32, 34), (149, 1, 16, 19))
    p.brush("neck", "neck", "skin", 6.4, (10,14), (-37, -19, 55, 54), (49, -14, 50, 48), (108, -11, 49, 47))
    p.brush("face", "head", "skin", 7, (11,15), (-25, -32, 42, 43), (54, -46, 72, 62), (131, -23, 86, 74), (189, -3, 63, 60))
    p.brush("helmet", "head", "hat", 7.4, (7,12), (140, -19, 101, 89), (151, -23, 114, 98), (180, -7, 93, 87), (238, 8, 50, 54))
    p.brush("plate", "tripod", "hub", 2.4, (6,8), (1271, 0, 49, 55), (1296, 0, 63, 66), (1320, 0, 62, 65))
    p.brush("base", "instrument", "case", 3, (6,8), (2, 0, 60, 64), (45, 0, 70, 72), (120, 0, 78, 82))
    p.brush("fork-l", "instrument", "case", 3.2, (6,8), (111, 0, 43, 17), (175, 0, 45, 17), (272, 0, 32, 14), off=65)
    p.brush("fork-r", "instrument", "case", 3.25, (6,8), (111, 0, 43, 17), (175, 0, 45, 17), (272, 0, 32, 14), off=-65)
    p.brush("scope", "instrument", "glass", 3.5, (5,7), (159, 2, 83, 36), (185, 8, 106, 40), (219, 2, 79, 34))
    p.brush("leg-a", "tripod-leg-a", "rail", 1.8, (5,6), (3, 0, 20, 22), (450, 0, 25, 25), (1396, 0, 10, 11))
    p.brush("leg-b", "tripod-leg-b", "rail", 1.8, (5,6), (3, 0, 20, 22), (450, 0, 25, 25), (1396, 0, 10, 11))
    p.brush("leg-c", "tripod-leg-c", "rail", 1.8, (5,6), (3, 0, 20, 22), (450, 0, 25, 25), (1396, 0, 10, 11))


def scale200(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-83, -7, 106, 164), (162, -12, 134, 185), (379, -3, 128, 177), (451, 2, 74, 103))
    p.brush("reflector", "torso", "strip", 5.3, (5,6), (63, -14, 126, 181), (104, -14, 129, 184))
    p.brush("seat", "pelvis", "trouser", 3, (12,17), (-103, 6, 93, 135), (1, 3, 113, 151), (72, 0, 103, 143))
    p.pair("thigh", "thigh", "trouser", 2.4, (15,19), (-15, 2, 85, 80), (145, 2, 83, 72), (384, 0, 55, 49))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-6, 0, 54, 48), (129, -9, 60, 51), (389, 0, 40, 39))
    p.pair("boot", "foot", "shoe", 3, (12,14), (-63,-47,34,40),(37,-36,53,50),(125,-54,33,49))
    p.pair("toe", "toe", "shoe", 3.2, (8,12), (-27, 32, 30, 48), (36, 27, 23, 45), (71, 21, 18, 35))
    p.pair("arm", "upper-arm", "shirt", 5.4, (15,18), (-8, 0, 63, 58), (127, 1, 59, 55), (283, 0, 45, 43))
    p.pair("lower", "forearm", "skin", 5.5, (12,17), (-7, 0, 44, 41), (102, 3, 45, 40), (244, 0, 29, 28))
    p.pair("palm", "hand", "skin", 6, (10,15), (-4, 0, 27, 29), (71, 4, 32, 34), (148, 2, 17, 19))
    p.brush("neck", "neck", "skin", 6.4, (10,14), (-35, -18, 56, 54), (61, -13, 50, 48), (107, -10, 49, 48))
    p.brush("face", "head", "skin", 7, (11,15), (-24, -31, 43, 44), (81, -39, 79, 67), (149, -17, 85, 74), (187, -3, 64, 61))
    p.brush("helmet", "head", "hat", 7.4, (7,12), (142, -19, 102, 90), (156, -22, 113, 98), (194, -2, 90, 85), (237, 8, 52, 54))
    p.brush("plate", "tripod", "hub", 2.4, (6,8), (1269, 0, 50, 56), (1301, 0, 63, 66), (1321, 0, 62, 65))
    p.brush("base", "instrument", "case", 3, (6,8), (2, 0, 61, 64), (63, 0, 79, 80), (120, 0, 78, 83))
    p.brush("fork-l", "instrument", "case", 3.2, (6,8), (110, 0, 44, 18), (202, 0, 45, 17), (271, 0, 33, 15), off=65)
    p.brush("fork-r", "instrument", "case", 3.25, (6,8), (110, 0, 44, 18), (202, 0, 45, 17), (271, 0, 33, 15), off=-65)
    p.brush("scope", "instrument", "glass", 3.5, (5,7), (158, 2, 85, 37), (193, 8, 106, 40), (219, 2, 80, 34))
    p.brush("leg-a", "tripod-leg-a", "rail", 1.8, (5,6), (4, 0, 22, 23), (620, 0, 24, 24), (1395, 0, 11, 12))
    p.brush("leg-b", "tripod-leg-b", "rail", 1.8, (5,6), (4, 0, 22, 23), (620, 0, 24, 24), (1395, 0, 11, 12))
    p.brush("leg-c", "tripod-leg-c", "rail", 1.8, (5,6), (4, 0, 22, 23), (620, 0, 24, 24), (1395, 0, 11, 12))


def scale500(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-80, -7, 108, 165), (213, -11, 137, 186), (388, -3, 125, 175), (449, 2, 77, 105))
    p.brush("seat", "pelvis", "trouser", 3, (12,17), (-101, 5, 95, 137), (11, 2, 113, 150), (70, 0, 104, 144))
    p.pair("thigh", "thigh", "trouser", 2.4, (15,19), (-14, 2, 86, 81), (165, 2, 81, 69), (382, 0, 56, 50))
    p.pair("shin", "shank", "trouser", 2.7, (12,17), (-5, 0, 55, 49), (147, -8, 59, 50), (388, 0, 41, 40))
    p.pair("boot", "foot", "shoe", 3, (12,14), (-62,-46,35,41),(51,-39,50,51),(125,-54,34,50))
    p.pair("toe", "toe", "shoe", 3.2, (8,12), (-26, 33, 30, 49), (70, 21, 19, 36))
    p.pair("arm", "upper-arm", "shirt", 5.4, (15,18), (-7, 0, 64, 59), (146, 1, 57, 53), (282, 0, 46, 44))
    p.pair("lower", "forearm", "skin", 5.5, (12,17), (-6, 0, 45, 41), (120, 3, 44, 39), (243, 0, 30, 29))
    p.pair("palm", "hand", "skin", 6, (10,15), (-3, 0, 28, 30), (86, 4, 31, 33), (147, 2, 18, 20))
    p.brush("neck", "neck", "skin", 6.4, (10,14), (-34, -18, 57, 55), (106, -10, 50, 48))
    p.brush("face", "head", "skin", 7, (11,15), (-23, -30, 45, 45), (103, -32, 84, 70), (186, -3, 66, 63))
    p.brush("helmet", "head", "hat", 7.4, (7,12), (143, -18, 103, 91), (160, -20, 111, 97), (235, 7, 55, 56))
    p.brush("plate", "tripod", "hub", 2.4, (6,8), (1267, 0, 51, 57), (1322, 0, 63, 66))
    p.brush("base", "instrument", "case", 3, (6,8), (3, 0, 62, 65), (77, 0, 81, 82), (121, 0, 79, 83))
    p.brush("fork-l", "instrument", "case", 3.2, (6,8), (109, 0, 45, 19), (270, 0, 35, 16), off=65)
    p.brush("fork-r", "instrument", "case", 3.25, (6,8), (109, 0, 45, 19), (270, 0, 35, 16), off=-65)
    p.brush("scope", "instrument", "glass", 3.5, (5,7), (157, 2, 87, 38), (200, 7, 105, 40), (218, 2, 81, 35))
    p.brush("leg-a", "tripod-leg-a", "rail", 1.8, (5,6), (5, 0, 24, 25), (711, 0, 24, 24), (1394, 0, 13, 13))
    p.brush("leg-b", "tripod-leg-b", "rail", 1.8, (5,6), (5, 0, 24, 25), (711, 0, 24, 24), (1394, 0, 13, 13))
    p.brush("leg-c", "tripod-leg-c", "rail", 1.8, (5,6), (5, 0, 24, 25), (711, 0, 24, 24), (1394, 0, 13, 13))


paint("surveyor-with-total-station", PALETTE, "tripod",
      ["A yellow vest faces the blue instrument over a rust-washed tripod.","Eine gelbe Weste steht vor dem blauen Gerät auf rostfarbenem Stativ."],
      ["The instrument sits between two uprights above three splayed legs.","Das Gerät sitzt zwischen zwei Wangen über drei gespreizten Beinen."], [
    (50, scale50, [[[-120,-899],[380,-897],[928,-901],[654,-915],[130,-910]],[[-480,-899],[-22,-897],[424,-901],[201,-916],[-251,-911]],[[-120,-251],[380,-480],[928,-28],[654,424],[130,201]]],
     ["The vest stripe catches the light.","Der Westenstreifen fängt das Licht."],
     ["Pale legs narrow toward steel feet.","Helle Stützen verjüngen sich zu Stahlfüßen."],
     ["Small knobs disappear.","Kleine Knöpfe entfallen."]),
    (100, scale100, [[[-129,-899],[389,-897],[939,-901],[664,-929],[130,-924]],[[-491,-899],[-19,-897],[437,-901],[209,-930],[-255,-925]],[[-129,-255],[389,-491],[939,-27],[664,437],[130,209]]],
     ["Two cheeks frame the telescope.","Zwei Wangen fassen das Fernrohr."],
     ["A warm helmet marks the head.","Ein warmer Helm zeichnet den Kopf."],
     ["Fine seams merge.","Feine Nähte verschmelzen."]),
    (200, scale200, [[[-146,-899],[401,-897],[954,-901],[678,-946],[128,-941]],[[-507,-899],[-15,-897],[455,-901],[220,-947],[-261,-942]],[[-146,-261],[401,-507],[954,-26],[678,455],[128,220]]],
     ["Ochre and blue separate figure and instrument.","Ocker und Blau trennen Figur und Gerät."],
     ["Three legs hold the sight line.","Drei Beine tragen die Visierlinie."],
     ["Switches disappear.","Schalter entfallen."]),
    (500, scale500, [[[-163,-899],[414,-897],[976,-901],[695,-967],[126,-962]],[[-530,-899],[-10,-897],[479,-901],[235,-968],[-270,-963]],[[-163,-270],[414,-530],[976,-25],[695,479],[126,235]]],
     ["The tilted worker meets the small instrument.","Die geneigte Figur trifft das kleine Instrument."],
     ["The tripod reads as three strokes.","Das Stativ besteht aus drei Strichen."],
     ["Vest trim disappears.","Der Westenbesatz entfällt."]),
])
