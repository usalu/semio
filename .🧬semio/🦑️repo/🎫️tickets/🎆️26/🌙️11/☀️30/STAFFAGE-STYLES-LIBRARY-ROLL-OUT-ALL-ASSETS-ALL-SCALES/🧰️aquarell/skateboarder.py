"""🎨 Green hood and rust cap over a gently kicked maple board."""
from brush_page import paint

PALETTE = {
    "hood": ("fleece-cotton", "sap-green-pale", .79),
    "fold": ("fleece-cotton", "sap-green", .60),
    "cap": ("knit", "burnt-sienna", .73),
    "pant": ("twill", "shadow-blue", .78),
    "shoe": ("skate-shoe", "neutral-tint", .57),
    "skin": ("skin", "burnt-sienna-pale", .81),
    "wood": ("maple", "yellow-ochre-pale", .86),
    "grip": ("grip-tape", "sepia", .49),
    "truck": ("aluminium", "neutral-tint-pale", .76),
}


def scale50(p):
    p.brush("torso", "torso", "hood", 5, (17, 19), (-82, -6, 95, 160), (-32, -12, 110, 175), (114, -13, 125, 179), (310, -8, 129, 182), (431, -3, 112, 162), (501, 4, 65, 84))
    p.brush("hood", "hood-yoke", "hood", 6, (13, 16), (-33, 34, 65, 84), (23, 46, 74, 96), (77, 37, 62, 81), (111, 23, 36, 51))
    p.brush("pocket", "torso", "fold", 5.4, (8, 9), (-26, -109, 10, 109), (12, -119, 12, 122), (90, -126, 11, 101), (126, -124, 8, 79), glaze=True)
    p.brush("seat", "pelvis", "pant", 3.8, (12, 17), (-97, 11, 73, 112), (-48, 7, 111, 151), (21, 3, 114, 169), (88, 4, 101, 156))
    p.pair("trouser", "thigh", "pant", 2.8, (15, 19), (-16, 4, 80, 76), (61, 4, 95, 86), (201, 3, 83, 74), (400, 0, 57, 51))
    p.pair("shank", "shank", "pant", 3.1, (15, 18), (-9, 0, 55, 49), (89, -11, 68, 59), (238, -8, 57, 50), (427, 0, 45, 45))
    p.pair("shoe", "foot", "shoe", 3.5, (10, 13), (-37, -62, 28, 32), (17, -48, 42, 44), (81, -12, 39, 50), (147, 4, 25, 48))
    p.pair("toe", "toe", "shoe", 3.6, (8, 11), (-23, 0, 26, 46), (20, -1, 26, 47), (61, 0, 16, 34))
    p.pair("arm", "upper-arm", "hood", 5.35, (16, 18), (-9, 0, 58, 57), (77, 1, 63, 61), (191, 1, 52, 52), (317, 0, 45, 44))
    p.pair("forearm", "forearm", "hood", 5.45, (13, 16), (-8, 0, 44, 42), (63, 4, 52, 47), (146, 4, 44, 39), (245, 0, 33, 32))
    p.pair("hand", "hand", "skin", 6, (12, 14), (-6, 0, 26, 28), (41, 4, 35, 36), (97, 7, 30, 33), (168, 0, 15, 20))
    p.brush("neck", "neck", "skin", 6.5, (12, 16), (-43, -21, 56, 55), (27, -27, 55, 52), (89, -33, 54, 51))
    p.brush("face", "head", "skin", 7, (11, 15), (-32, -40, 43, 42), (22, -66, 51, 49), (54, -58, 65, 60), (111, -43, 86, 75), (177, -23, 84, 77), (213, -11, 54, 58))
    p.brush("beanie", "head", "cap", 7.3, (8, 14), (129, -36, 73, 75), (158, -31, 94, 84), (201, -21, 93, 82), (241, -3, 57, 55))
    p.brush("deck", "board", "wood", 1.2, (4, 5), (-397, 43, 6, 22), (-367, 33, 7, 75), (-278, 10, 7, 94), (-166, 0, 7, 99), (153, 0, 7, 99), (276, 9, 7, 96), (367, 36, 7, 76), (402, 48, 6, 22))
    p.brush("grip", "board", "grip", 1.4, (4, 4), (-387, 51, 2, 23), (-333, 32, 3, 84), (-185, 9, 3, 94), (181, 9, 3, 95), (336, 33, 3, 84), (392, 54, 2, 23))
    p.upright("rear-hanger","board","truck",1.1,[(-205,-60,0,13,76,5),(-205,-53,0,15,78,5),(-205,-41,0,17,48,4),(-205,-15,0,25,36,4),(-205,-5,0,29,39,5)])
    p.upright("front-hanger","board","truck",1.1,[(205,-60,0,13,76,5),(205,-53,0,15,78,5),(205,-41,0,17,48,4),(205,-15,0,25,36,4),(205,-5,0,29,39,5)])
    p.disc("truck-wheel-f-0","wheel-f",(0,0),-0.101,-0.069,(0.027,0.027),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-f-1","wheel-f",(0,0),0.069,0.101,(0.027,0.027),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-0","wheel-r",(0,0),-0.101,-0.069,(0.027,0.027),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-1","wheel-r",(0,0),0.069,0.101,(0.027,0.027),"yellow-ochre-pale","polyurethane",.83,1)


def scale100(p):
    p.brush("torso", "torso", "hood", 5, (17, 19), (-82, -7, 96, 162), (19, -13, 119, 178), (236, -10, 131, 183), (419, -4, 115, 167), (498, 4, 68, 85))
    p.brush("hood", "hood-yoke", "hood", 6, (13, 16), (-32, 34, 66, 85), (33, 45, 73, 96), (110, 23, 38, 53))
    p.brush("pocket", "torso", "fold", 5.4, (8, 9), (-25, -109, 11, 110), (34, -122, 13, 121), (125, -124, 9, 80), glaze=True)
    p.brush("seat", "pelvis", "pant", 3.8, (12, 17), (-95, 11, 75, 114), (-28, 6, 115, 159), (87, 4, 102, 156))
    p.pair("trouser", "thigh", "pant", 2.8, (15, 19), (-16, 4, 82, 76), (86, 4, 94, 85), (237, 2, 77, 68), (399, 0, 58, 51))
    p.pair("shank", "shank", "pant", 3.1, (15, 18), (-8, 0, 56, 50), (108, -11, 68, 59), (425, 0, 46, 45))
    p.pair("shoe", "foot", "shoe", 3.5, (10, 13), (-36, -62, 28, 33), (38, -36, 43, 46), (146, 4, 26, 48))
    p.pair("toe", "toe", "shoe", 3.6, (8, 11), (-22, 0, 26, 46), (28, -1, 25, 46), (60, 0, 17, 35))
    p.pair("arm", "upper-arm", "hood", 5.35, (16, 18), (-8, 0, 58, 58), (93, 1, 62, 60), (318, 0, 45, 44))
    p.pair("forearm", "forearm", "hood", 5.45, (13, 16), (-8, 0, 44, 42), (81, 4, 51, 46), (245, 0, 34, 32))
    p.pair("hand", "hand", "skin", 6, (12, 14), (-5, 0, 27, 29), (56, 5, 35, 37), (166, 0, 16, 20))
    p.brush("neck", "neck", "skin", 6.5, (12, 16), (-41, -21, 56, 56), (38, -28, 55, 52), (90, -32, 54, 51))
    p.brush("face", "head", "skin", 7, (11, 15), (-31, -40, 44, 43), (28, -65, 53, 50), (73, -53, 73, 66), (151, -32, 88, 77), (212, -11, 55, 59))
    p.brush("beanie", "head", "cap", 7.3, (8, 14), (130, -36, 74, 75), (174, -27, 96, 85), (238, -3, 59, 57))
    p.brush("deck", "board", "wood", 1.2, (4, 5), (-397, 43, 7, 23), (-349, 27, 8, 84), (-188, 1, 7, 98), (178, 1, 7, 99), (341, 27, 8, 86), (402, 48, 7, 23))
    p.brush("grip", "board", "grip", 1.4, (4, 4), (-388, 51, 3, 26), (-310, 26, 3, 88), (-130, 10, 3, 95), (225, 14, 3, 93), (392, 54, 3, 26))
    p.upright("rear-hanger","board","truck",1.1,[(-205,-60,0,14,76,5),(-205,-53,0,16,78,5),(-205,-41,0,18,48,4),(-205,-15,0,26,36,4),(-205,-5,0,30,39,5)])
    p.upright("front-hanger","board","truck",1.1,[(205,-60,0,14,76,5),(205,-53,0,16,78,5),(205,-41,0,18,48,4),(205,-15,0,26,36,4),(205,-5,0,30,39,5)])
    p.disc("truck-wheel-f-0","wheel-f",(0,0),-0.102,-0.06800000000000002,(0.0275,0.0275),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-f-1","wheel-f",(0,0),0.06800000000000002,0.102,(0.0275,0.0275),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-0","wheel-r",(0,0),-0.102,-0.06800000000000002,(0.0275,0.0275),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-1","wheel-r",(0,0),0.06800000000000002,0.102,(0.0275,0.0275),"yellow-ochre-pale","polyurethane",.83,1)


def scale200(p):
    p.brush("torso", "torso", "hood", 5, (17, 19), (-80, -6, 99, 164), (126, -12, 129, 180), (372, -7, 123, 176), (497, 4, 69, 87))
    p.brush("hood", "hood-yoke", "hood", 6, (13, 16), (-29, 33, 67, 86), (46, 44, 72, 93), (108, 22, 40, 54))
    p.brush("pocket", "torso", "fold", 5.4, (8, 9), (-23, -110, 12, 111), (60, -125, 13, 115), (123, -123, 10, 80), glaze=True)
    p.brush("seat", "pelvis", "pant", 3.8, (12, 17), (-93, 10, 77, 118), (-12, 5, 116, 162), (86, 4, 104, 155))
    p.pair("trouser", "thigh", "pant", 2.8, (15, 19), (-15, 3, 84, 78), (133, 3, 90, 81), (398, 1, 59, 53))
    p.pair("shank", "shank", "pant", 3.1, (15, 18), (-7, 0, 57, 51), (136, -10, 66, 57), (424, 1, 46, 45))
    p.pair("shoe", "foot", "shoe", 3.5, (10, 13), (-35, -61, 30, 34), (52, -28, 43, 47), (146, 5, 27, 48))
    p.pair("toe", "toe", "shoe", 3.6, (8, 11), (-21, 0, 27, 47), (33, -1, 25, 45), (60, 0, 18, 35))
    p.pair("arm", "upper-arm", "hood", 5.35, (16, 18), (-8, 0, 59, 59), (122, 1, 59, 58), (317, 0, 46, 45))
    p.pair("forearm", "forearm", "hood", 5.45, (13, 16), (-7, 0, 45, 43), (101, 3, 49, 45), (243, 0, 34, 33))
    p.pair("hand", "hand", "skin", 6, (12, 14), (-4, 0, 28, 30), (67, 5, 35, 36), (165, 0, 17, 21))
    p.brush("neck", "neck", "skin", 6.5, (12, 16), (-39, -21, 56, 56), (49, -29, 55, 52), (90, -32, 54, 51))
    p.brush("face", "head", "skin", 7, (11, 15), (-30, -39, 45, 44), (38, -63, 56, 53), (94, -47, 80, 70), (167, -27, 86, 77), (210, -10, 57, 60))
    p.brush("beanie", "head", "cap", 7.3, (8, 14), (132, -35, 75, 77), (183, -25, 96, 85), (237, -3, 61, 58))
    p.brush("deck", "board", "wood", 1.2, (4, 5), (-396, 43, 8, 27), (-319, 20, 9, 90), (-132, 1, 8, 100), (217, 3, 8, 98), (346, 30, 9, 84), (401, 48, 8, 27))
    p.brush("grip", "board", "grip", 1.4, (4, 4), (-385, 51, 4, 29), (-281, 20, 4, 91), (220, 14, 4, 93), (391, 54, 4, 29))
    p.upright("rear-hanger","board","truck",1.1,[(-205,-60,0,15,76,5),(-205,-53,0,17,78,5),(-205,-41,0,19,48,4),(-205,-15,0,28,36,4),(-205,-5,0,32,39,5)])
    p.upright("front-hanger","board","truck",1.1,[(205,-60,0,15,76,5),(205,-53,0,17,78,5),(205,-41,0,19,48,4),(205,-15,0,28,36,4),(205,-5,0,32,39,5)])
    p.disc("truck-wheel-f-0","wheel-f",(0,0),-0.103,-0.06700000000000002,(0.028,0.028),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-f-1","wheel-f",(0,0),0.06700000000000002,0.103,(0.028,0.028),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-0","wheel-r",(0,0),-0.103,-0.06700000000000002,(0.028,0.028),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-1","wheel-r",(0,0),0.06700000000000002,0.103,(0.028,0.028),"yellow-ochre-pale","polyurethane",.83,1)


def scale500(p):
    p.brush("torso", "torso", "hood", 5, (17, 19), (-78, -6, 101, 166), (166, -11, 130, 181), (383, -5, 119, 175), (494, 3, 71, 89))
    p.brush("hood", "hood-yoke", "hood", 6, (13, 16), (-28, 33, 68, 86), (55, 42, 70, 91), (107, 22, 42, 55))
    p.brush("seat", "pelvis", "pant", 3.8, (12, 17), (-91, 9, 80, 121), (5, 4, 116, 164), (83, 4, 105, 154))
    p.pair("trouser", "thigh", "pant", 2.8, (15, 19), (-14, 3, 85, 79), (161, 2, 89, 80), (396, 1, 61, 55))
    p.pair("shank", "shank", "pant", 3.1, (15, 18), (-6, 0, 58, 52), (152, -8, 65, 56), (423, 1, 47, 46))
    p.pair("shoe", "foot", "shoe", 3.5, (10, 13), (-34, -60, 31, 35), (66, -22, 42, 48), (145, 5, 28, 47))
    p.pair("toe", "toe", "shoe", 3.6, (8, 11), (-19, 0, 28, 47), (60, 0, 19, 36))
    p.pair("arm", "upper-arm", "hood", 5.35, (16, 18), (-7, 0, 60, 60), (143, 1, 58, 57), (316, 0, 47, 45))
    p.pair("forearm", "forearm", "hood", 5.45, (13, 16), (-6, 0, 46, 44), (116, 3, 48, 44), (242, 0, 35, 34))
    p.pair("hand", "hand", "skin", 6, (12, 14), (-2, 0, 29, 30), (78, 4, 34, 35), (163, 1, 19, 22))
    p.brush("neck", "neck", "skin", 6.5, (12, 16), (-37, -21, 57, 56), (89, -31, 55, 52))
    p.brush("face", "head", "skin", 7, (11, 15), (-29, -38, 46, 45), (46, -61, 58, 55), (112, -41, 84, 73), (208, -10, 59, 61))
    p.brush("beanie", "head", "cap", 7.3, (8, 14), (134, -35, 77, 78), (191, -23, 95, 85), (235, -3, 64, 59))
    p.brush("deck", "board", "wood", 1.2, (4, 5), (-394, 43, 9, 29), (-305, 15, 10, 94), (-165, 1, 9, 100), (205, 3, 9, 99), (336, 26, 10, 88), (400, 48, 9, 29))
    p.upright("rear-hanger","board","truck",1.1,[(-205,-60,0,17,76,5),(-205,-53,0,19,78,5),(-205,-41,0,21,48,4),(-205,-15,0,30,36,4),(-205,-5,0,34,39,5)])
    p.upright("front-hanger","board","truck",1.1,[(205,-60,0,17,76,5),(205,-53,0,19,78,5),(205,-41,0,21,48,4),(205,-15,0,30,36,4),(205,-5,0,34,39,5)])
    p.disc("truck-wheel-f-0","wheel-f",(0,0),-0.105,-0.06500000000000002,(0.029,0.029),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-f-1","wheel-f",(0,0),0.06500000000000002,0.105,(0.029,0.029),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-0","wheel-r",(0,0),-0.105,-0.06500000000000002,(0.029,0.029),"yellow-ochre-pale","polyurethane",.83,1)
    p.disc("truck-wheel-r-1","wheel-r",(0,0),0.06500000000000002,0.105,(0.029,0.029),"yellow-ochre-pale","polyurethane",.83,1)


paint("skateboarder", PALETTE, "board",
      ["A rust beanie tips above a sap-green hood and a kicked maple deck.","Eine rostrote Mütze sitzt über saftgrüner Kapuze und aufgebogenem Ahorndeck."],
      ["The two trucks sit inside the board tips.","Die beiden Achsen sitzen innerhalb der Brettspitzen."], [
    (50, scale50, [[[-406,-2],[20,0],[411,-5],[216,-19],[-193,-14]],[[-139,-3],[-4,0],[142,-6],[69,-20],[-71,-15]],[[-406,-71],[20,-139],[411,2],[216,142],[-193,69]]],
     ["The dark grip follows the turned-up ends.","Der dunkle Belag folgt den aufgebogenen Enden."],
     ["A front pouch catches pigment.","Eine Bauchtasche sammelt Pigment."],
     ["Logos fade.","Logos verschwinden."]),
    (100, scale100, [[[-414,-2],[26,0],[420,-5],[223,-31],[-194,-26]],[[-148,-3],[-2,0],[151,-6],[75,-32],[-75,-27]],[[-414,-75],[26,-148],[420,2],[223,151],[-194,75]]],
     ["The rider balances over four pale wheels.","Die Figur balanciert über vier hellen Rollen."],
     ["An umber cap tilts over the hood.","Eine umbra Tönung zeichnet die Mütze."],
     ["Laces vanish.","Schnürsenkel entfallen."]),
    (200, scale200, [[[-426,-2],[39,0],[434,-5],[237,-45],[-193,-40]],[[-159,-3],[2,0],[165,-6],[84,-46],[-78,-41]],[[-426,-78],[39,-159],[434,3],[237,165],[-193,84]]],
     ["Loose sleeves bracket the body.","Weite Ärmel rahmen den Körper."],
     ["The maple edge remains visible.","Die Ahornkante bleibt sichtbar."],
     ["Pocket stitches merge.","Taschennähte verschmelzen."]),
    (500, scale500, [[[-443,-2],[51,0],[452,-5],[252,-65],[-196,-60]],[[-177,-3],[9,0],[183,-6],[96,-66],[-84,-61]],[[-443,-84],[51,-177],[452,3],[252,183],[-196,96]]],
     ["The rider floats over the curled deck.","Die Figur steht über dem gebogenen Brett."],
     ["A single wood wash holds the deck.","Eine Holzlasur fasst das Brett."],
     ["Grip and pocket merge.","Belag und Tasche verschmelzen."]),
])
