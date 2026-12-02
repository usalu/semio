"""🎨 Small marigold jersey, berry shorts and blue canvas shoes on a broad balancing gait."""
from brush_page import paint

PALETTE = {
    "top": ("cotton-jersey", "yellow-ochre-pale", .83),
    "patch": ("cotton-jersey", "yellow-ochre", .70),
    "short": ("cotton-short", "alizarin-pale", .80),
    "shoe": ("canvas-sneaker", "ultramarine-pale", .83),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .53),
}


def scale50(p):
    p.brush("jersey", "torso", "top", 5, (9,13), (-51, -2, 50, 73), (5, -5, 64, 87), (111, -4, 69, 92), (185, -2, 61, 83), (231, 1, 42, 59))
    p.brush("pocket", "torso", "patch", 5.2, (4,5), (71, -66, 5, 20), (84, -67, 6, 24), (103, -67, 5, 24), off=25)
    p.brush("shorts", "pelvis", "short", 3.2, (8,11), (-65, 5, 45, 66), (-18, 3, 61, 78), (46, 0, 49, 70))
    p.pair("hem", "thigh", "short", 3.1, (6,9), (-13, 1, 42, 40), (33, 1, 46, 42), (77, 1, 37, 35))
    p.pair("thigh", "thigh", "skin", 2.4, (8,10), (57, 1, 32, 31), (89, 0, 37, 33), (163, 0, 25, 24))
    p.pair("shin", "shank", "skin", 2.6, (7,9), (-4, 0, 24, 23), (39, -5, 28, 25), (96, -3, 24, 21), (171, 0, 16, 16))
    p.pair("shoe", "foot", "shoe", 3, (6,8), (-16, -28, 15, 19), (6, -21, 23, 23), (40, -1, 22, 25), (58, 8, 15, 23))
    p.pair("toe", "toe", "shoe", 3.1, (5,7), (-11, 12, 12, 22), (6, 11, 12, 22), (24, 8, 8, 16))
    p.pair("sleeve", "arm", "top", 5.4, (8,10), (-7, 0, 29, 25), (22, 1, 31, 26), (63, 1, 24, 22))
    p.pair("upper", "arm", "skin", 5.5, (6,8), (46, 1, 20, 19), (74, 0, 21, 18), (122, 0, 15, 15))
    p.pair("lower", "forearm", "skin", 5.6, (6,9), (-4, 0, 15, 15), (24, 2, 19, 17), (61, 1, 16, 15), (95, 0, 12, 12))
    p.pair("hand", "hand", "skin", 6, (6,8), (-3, 0, 12, 13), (19, 2, 15, 16), (41, 3, 14, 16), (68, 1, 8, 11))
    p.brush("neck", "neck", "skin", 6.4, (7,9), (-19, -7, 26, 25), (16, -4, 25, 24), (51, 0, 23, 22))
    p.brush("face", "head", "skin", 7, (9,12), (-47, -22, 27, 32), (-11, -29, 57, 49), (41, -9, 65, 57), (82, -4, 61, 55), (111, 0, 42, 43))
    p.brush("curl", "head", "hair", 7.2, (6,10), (20, 42, 25, 35), (53, 43, 49, 48), (92, 12, 59, 54), (119, 4, 40, 41))


def scale100(p):
    p.brush("jersey", "torso", "top", 5, (9,13), (-50, -2, 51, 74), (40, -5, 66, 89), (170, -2, 64, 87), (230, 1, 43, 60))
    p.brush("pocket", "torso", "patch", 5.2, (4,5), (72, -66, 6, 21), (91, -68, 7, 25), (105, -67, 6, 25), off=25)
    p.brush("shorts", "pelvis", "short", 3.2, (8,11), (-65, 5, 46, 67), (-8, 3, 61, 78), (45, 0, 50, 71))
    p.pair("hem", "thigh", "short", 3.1, (6,9), (-12, 1, 43, 40), (45, 1, 45, 42), (76, 1, 38, 35))
    p.pair("thigh", "thigh", "skin", 2.4, (8,10), (58, 1, 33, 32), (106, 0, 35, 32), (163, 0, 26, 24))
    p.pair("shin", "shank", "skin", 2.6, (7,9), (-4, 0, 25, 23), (51, -5, 28, 25), (170, 0, 17, 17))
    p.pair("shoe", "foot", "shoe", 3, (6,8), (-16, -28, 16, 19), (19, -14, 24, 24), (58, 8, 16, 23))
    p.pair("toe", "toe", "shoe", 3.1, (5,7), (-11, 12, 13, 22), (10, 10, 12, 22), (24, 8, 8, 17))
    p.pair("sleeve", "arm", "top", 5.4, (8,10), (-6, 0, 29, 26), (33, 1, 30, 26), (64, 1, 25, 22))
    p.pair("upper", "arm", "skin", 5.5, (6,8), (47, 1, 20, 20), (86, 0, 20, 18), (122, 0, 16, 15))
    p.pair("lower", "forearm", "skin", 5.6, (6,9), (-4, 0, 16, 15), (36, 2, 19, 17), (95, 0, 13, 12))
    p.pair("hand", "hand", "skin", 6, (6,8), (-3, 0, 13, 13), (29, 2, 15, 17), (67, 1, 9, 11))
    p.brush("neck", "neck", "skin", 6.4, (7,9), (-18, -7, 27, 25), (24, -3, 25, 24), (51, 0, 23, 22))
    p.brush("face", "head", "skin", 7, (9,12), (-47, -22, 28, 33), (7, -27, 62, 53), (68, -5, 63, 56), (111, 0, 43, 44))
    p.brush("curl", "head", "hair", 7.2, (6,10), (22, 41, 26, 36), (68, 38, 54, 51), (119, 4, 41, 41))


def scale200(p):
    p.brush("jersey", "torso", "top", 5, (9,13), (-49, -2, 52, 75), (80, -5, 69, 91), (187, -2, 61, 83), (228, 1, 44, 61))
    p.brush("pocket", "torso", "patch", 5.2, (4,5), (72, -66, 7, 22), (104, -67, 7, 25), off=25)
    p.brush("shorts", "pelvis", "short", 3.2, (8,11), (-63, 5, 47, 68), (3, 2, 61, 78), (44, 0, 51, 72))
    p.pair("hem", "thigh", "short", 3.1, (6,9), (-11, 1, 44, 41), (54, 1, 44, 40), (75, 1, 39, 36))
    p.pair("thigh", "thigh", "skin", 2.4, (8,10), (58, 1, 34, 32), (120, 0, 34, 31), (162, 0, 27, 25))
    p.pair("shin", "shank", "skin", 2.6, (7,9), (-3, 0, 25, 24), (69, -4, 27, 25), (170, 0, 17, 17))
    p.pair("shoe", "foot", "shoe", 3, (6,8), (-15, -27, 17, 20), (27, -8, 24, 24), (57, 8, 16, 24))
    p.pair("toe", "toe", "shoe", 3.1, (5,7), (-10, 12, 13, 23), (14, 10, 12, 21), (23, 8, 9, 17))
    p.pair("sleeve", "arm", "top", 5.4, (8,10), (-6, 0, 30, 26), (44, 1, 28, 25), (63, 1, 25, 23))
    p.pair("upper", "arm", "skin", 5.5, (6,8), (47, 1, 21, 20), (95, 0, 19, 17), (121, 0, 16, 16))
    p.pair("lower", "forearm", "skin", 5.6, (6,9), (-3, 0, 16, 16), (50, 1, 18, 16), (94, 0, 13, 13))
    p.pair("hand", "hand", "skin", 6, (6,8), (-2, 0, 13, 14), (37, 2, 15, 17), (66, 1, 10, 12))
    p.brush("neck", "neck", "skin", 6.4, (7,9), (-17, -7, 27, 26), (33, -2, 25, 24), (50, 0, 24, 23))
    p.brush("face", "head", "skin", 7, (9,12), (-45, -21, 30, 34), (27, -21, 65, 55), (83, -4, 60, 55), (109, 0, 44, 45))
    p.brush("curl", "head", "hair", 7.2, (6,10), (25, 40, 28, 38), (82, 34, 58, 53), (117, 4, 42, 42))


def scale500(p):
    p.brush("jersey", "torso", "top", 5, (9,13), (-47, -2, 54, 77), (111, -4, 70, 91), (227, 1, 45, 63))
    p.brush("shorts", "pelvis", "short", 3.2, (8,11), (-62, 4, 48, 69), (12, 2, 61, 78), (42, 0, 52, 73))
    p.pair("hem", "thigh", "short", 3.1, (6,9), (-10, 1, 45, 41), (74, 1, 40, 37))
    p.pair("thigh", "thigh", "skin", 2.4, (8,10), (59, 1, 35, 33), (161, 0, 28, 26))
    p.pair("shin", "shank", "skin", 2.6, (7,9), (-3, 0, 26, 25), (83, -4, 26, 24), (168, 0, 18, 18))
    p.pair("shoe", "foot", "shoe", 3, (6,8), (-14, -26, 18, 21), (34, -4, 23, 25), (56, 8, 17, 24))
    p.pair("toe", "toe", "shoe", 3.1, (5,7), (-10, 13, 14, 23), (23, 8, 9, 18))
    p.pair("sleeve", "arm", "top", 5.4, (8,10), (-5, 0, 30, 27), (62, 1, 26, 23))
    p.pair("upper", "arm", "skin", 5.5, (6,8), (48, 1, 22, 20), (120, 0, 17, 16))
    p.pair("lower", "forearm", "skin", 5.6, (6,9), (-3, 0, 17, 16), (60, 1, 17, 16), (93, 0, 14, 13))
    p.pair("hand", "hand", "skin", 6, (6,8), (-2, 0, 14, 14), (43, 2, 15, 16), (65, 1, 10, 12))
    p.brush("neck", "neck", "skin", 6.4, (7,9), (-16, -6, 28, 26), (50, 0, 24, 23))
    p.brush("face", "head", "skin", 7, (9,12), (-43, -20, 31, 36), (47, -18, 67, 57), (108, 0, 45, 46))
    p.brush("curl", "head", "hair", 7.2, (6,10), (28, 39, 30, 40), (90, 32, 60, 54), (116, 4, 43, 43))


paint("walking-toddler", PALETTE, "pelvis",
      ["A small figure balances in yellow jersey and berry-coloured shorts.","Eine kleine Figur balanciert in gelbem Jersey und beerenfarbenen Shorts."],
      ["The short bare shins lead into broad blue shoes.","Die kurzen nackten Unterschenkel gehen in breite blaue Schuhe über."], [
    (50, scale50, [[[-90,-2],[9,0],[118,-4],[64,-12],[-40,-7]],[[-118,-2],[1,0],[119,-4],[60,-13],[-58,-8]],[[-90,-58],[9,-118],[118,1],[64,119],[-40,60]]],
     ["A small square pocket breaks the yellow wash.","Eine kleine viereckige Tasche unterbricht die gelbe Lasur."],
     ["The hands turn out for balance.","Die Hände drehen sich zum Balancieren nach außen."],
     ["Fine stitching disappears.","Feine Nähte verschwinden."]),
    (100, scale100, [[[-99,-2],[13,0],[128,-4],[71,-21],[-43,-16]],[[-126,-2],[4,0],[127,-4],[66,-22],[-61,-17]],[[-99,-61],[13,-126],[128,1],[71,127],[-43,66]]],
     ["The rounded head sits above a short neck.","Der runde Kopf sitzt über einem kurzen Hals."],
     ["The shoes keep a blue rim.","Die Schuhe behalten einen blauen Rand."],
     ["Individual toes merge.","Einzelne Zehen verschmelzen."]),
    (200, scale200, [[[-112,-2],[19,0],[140,-4],[80,-34],[-46,-29]],[[-139,-2],[7,0],[142,-4],[75,-35],[-66,-30]],[[-112,-66],[19,-139],[140,2],[80,142],[-46,75]]],
     ["The berry shorts separate two short legs.","Die beerenfarbenen Shorts trennen zwei kurze Beine."],
     ["A dab of ochre marks the pocket.","Ein Ockertupfer zeichnet die Tasche."],
     ["Laces fade.","Schnürsenkel entfallen."]),
    (500, scale500, [[[-128,-2],[26,0],[158,-4],[92,-49],[-51,-44]],[[-155,-2],[11,0],[160,-4],[86,-50],[-72,-45]],[[-128,-72],[26,-155],[158,3],[92,160],[-51,86]]],
     ["The wide stance remains readable.","Der breite Stand bleibt lesbar."],
     ["One yellow wash holds the shirt.","Eine gelbe Lasur fasst das Hemd."],
     ["The pocket dissolves.","Die Tasche verschwindet."]),
])
