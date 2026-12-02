"""🎨 A red apple and a gingham square surround a cross-legged picnicker."""
from brush_page import paint

PALETTE = {
    "shirt": ("flannel", "sap-green-pale", .81),
    "check": ("flannel", "sap-green", .54),
    "jean": ("denim", "shadow-blue", .78),
    "shoe": ("leather", "burnt-sienna", .55),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .44),
    "cloth": ("wool-blanket", "alizarin-pale", .83),
    "warp": ("wool-blanket", "alizarin", .57),
    "apple": ("apple", "alizarin", .68),
    "glint": ("apple", "yellow-ochre-pale", .83),
}


def scale50(p):
    p.brush("flannel", "torso", "shirt", 5, (17, 22), (-130, 0, 108, 151), (-38, 0, 121, 170), (112, -5, 119, 164), (281, -9, 127, 178), (372, -4, 115, 171), (426, 0, 84, 124))
    p.brush("seat", "pelvis", "jean", 4, (17, 22), (-96, 0, 106, 135), (-18, 0, 118, 146), (64, 0, 109, 137))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-3, 0, 84, 76), (83, 4, 91, 80), (211, 5, 80, 68), (394, 0, 57, 51))
    p.pair("curled-shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 57, 52), (79, -11, 66, 56), (217, -9, 53, 47), (414, 0, 40, 40))
    p.pair("boot", "foot", "shoe", 2.4, (12, 13), (-48, -43, 32, 41), (17, -46, 35, 46), (86, -51, 31, 50), (136, -55, 25, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 13), (-31, 27, 25, 48), (10, 25, 23, 48), (61, 16, 16, 35))
    p.pair("upper", "upper-arm", "shirt", 3, (19, 21), (-2, 0, 60, 58), (67, 0, 65, 61), (166, 0, 55, 50), (294, 0, 43, 41))
    p.pair("cuff", "forearm", "shirt", 3.2, (15, 17), (-2, 0, 44, 42), (62, 3, 48, 45), (146, 2, 41, 37), (228, 0, 32, 30))
    p.pair("hand", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 26), (44, 4, 38, 33), (99, 5, 34, 29), (142, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (33, 0, 52, 50), (82, 0, 48, 47))
    p.brush("face", "head", "skin", 7, (15, 17), (-53, -29, 46, 44), (-12, -21, 81, 69), (39, -14, 93, 76), (91, -3, 85, 74), (126, 0, 64, 60))
    p.brush("crop", "head", "hair", 7.3, (9, 13), (28, 50, 42, 52), (67, 34, 65, 70), (103, 14, 86, 77), (139, 4, 66, 61))
    p.brush("beard", "head", "hair", 7.4, (8, 12), (-67, -49, 33, 39), (-45, -55, 42, 49), (-21, -60, 42, 60), (1, -60, 28, 66))
    p.brush("fruit", "apple", "apple", 7.7, (4, 5), (-33, 0, 15, 17), (-22, 0, 30, 31), (-3, 0, 36, 37), (19, 0, 32, 33), (33, 0, 19, 20))
    p.upright("wool-square","blanket","cloth",.7,[(201,0,0,697,596,24),(199,4,1,700,600,26)])
    for i,x in enumerate([-341,-139,67,269,471,676]):
        p.upright("warp-"+str(i),"blanket","warp",.8,[(x,5,1,16,591,15),(x,7,1,16,590,15)],True)
    for i,w in enumerate([-439,-242,-36,167,370]):
        p.upright("weft-"+str(i),"blanket","warp",.83,[(199,6,w,689,13,16),(199,8,w,688,13,16)],True)
    p.brush("apple-light","apple","glint",7.9,(3,4),(-9,-25,7,9),(3,-29,8,11),(14,-25,6,8),off=-10,glaze=True)


def scale100(p):
    p.brush("flannel", "torso", "shirt", 5, (17, 22), (-133, 0, 108, 151), (-9, 0, 122, 169), (151, -5, 121, 166), (318, -7, 125, 179), (422, 0, 85, 126))
    p.brush("seat", "pelvis", "jean", 4, (17, 22), (-96, 0, 106, 135), (1, 0, 117, 146), (64, 0, 108, 136))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-3, 0, 84, 76), (108, 4, 91, 80), (256, 5, 73, 62), (392, 0, 58, 51))
    p.pair("curled-shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 57, 52), (97, -11, 65, 56), (414, 0, 40, 40))
    p.pair("boot", "foot", "shoe", 2.4, (12, 13), (-48, -43, 32, 41), (32, -48, 35, 47), (135, -54, 26, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 13), (-32, 27, 25, 48), (21, 23, 22, 47), (60, 16, 17, 35))
    p.pair("upper", "upper-arm", "shirt", 3, (19, 21), (-2, 0, 60, 58), (84, 0, 65, 61), (198, 0, 52, 47), (292, 0, 44, 41))
    p.pair("cuff", "forearm", "shirt", 3.2, (15, 17), (-2, 0, 44, 42), (76, 3, 48, 45), (226, 0, 32, 30))
    p.pair("hand", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 26), (60, 4, 38, 33), (141, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (47, 0, 52, 50), (80, 0, 48, 47))
    p.brush("face", "head", "skin", 7, (15, 17), (-54, -29, 46, 44), (7, -20, 85, 70), (68, -8, 91, 76), (125, 0, 65, 60))
    p.brush("crop", "head", "hair", 7.3, (9, 13), (32, 50, 42, 52), (78, 29, 71, 72), (113, 10, 87, 76), (137, 4, 65, 61))
    p.brush("beard", "head", "hair", 7.4, (8, 12), (-65, -49, 34, 39), (-39, -58, 44, 52), (-2, -60, 30, 65))
    p.brush("fruit", "apple", "apple", 7.7, (4, 5), (-33, 0, 15, 18), (-17, 0, 32, 33), (5, 0, 36, 37), (31, 0, 21, 22))
    p.upright("blanket","blanket","cloth",.7,[(201,0,0,696,596,22),(200,5,1,700,600,24)])
    for i,x in enumerate([-273,39,354,664]):
        p.upright("warp-"+str(i),"blanket","warp",.8,[(x,5,0,22,590,15),(x,8,0,21,589,15)],True)
    for i,w in enumerate([-356,-41,279]):
        p.upright("weft-"+str(i),"blanket","warp",.85,[(199,7,w,689,21,15),(199,9,w,687,21,15)],True)
    p.brush("fruit-light","apple","glint",7.9,(3,5),(-8,-25,8,10),(5,-28,9,12),(15,-25,6,8),off=-10,glaze=True)


def scale200(p):
    p.brush("flannel", "torso", "shirt", 5, (17, 22), (-134, 0, 108, 150), (29, 0, 121, 169), (201, -6, 122, 169), (349, -4, 122, 175), (418, 0, 88, 128))
    p.brush("seat", "pelvis", "jean", 4, (17, 22), (-97, 0, 106, 134), (11, 0, 117, 144), (62, 0, 108, 135))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-3, 0, 84, 76), (124, 4, 90, 79), (389, 0, 58, 52))
    p.pair("curled-shin", "shank", "jean", 2.2, (15, 17), (-3, 0, 57, 52), (111, -10, 65, 55), (412, 0, 40, 40))
    p.pair("boot", "foot", "shoe", 2.4, (12, 13), (-47, -43, 32, 41), (50, -50, 34, 47), (134, -54, 26, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 13), (-31, 27, 26, 47), (28, 22, 21, 45), (57, 16, 17, 35))
    p.pair("upper", "upper-arm", "shirt", 3, (19, 21), (-2, 0, 60, 58), (99, 0, 64, 60), (289, 0, 44, 42))
    p.pair("cuff", "forearm", "shirt", 3.2, (15, 17), (-2, 0, 44, 42), (88, 3, 47, 44), (224, 0, 33, 30))
    p.pair("hand", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (70, 4, 37, 32), (139, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-21, 0, 49, 48), (55, 0, 52, 50), (78, 0, 48, 47))
    p.brush("face", "head", "skin", 7, (15, 17), (-55, -28, 46, 44), (21, -17, 87, 72), (82, -6, 88, 75), (122, 0, 66, 60))
    p.brush("crop", "head", "hair", 7.3, (9, 13), (37, 48, 43, 53), (87, 23, 77, 74), (135, 5, 67, 61))
    p.brush("beard", "head", "hair", 7.4, (8, 12), (-64, -49, 35, 40), (-30, -59, 43, 55), (1, -60, 30, 65))
    p.brush("fruit", "apple", "apple", 7.7, (4, 5), (-32, 0, 16, 18), (-12, 0, 34, 35), (11, 0, 35, 36), (30, 0, 22, 23))
    p.upright("blanket","blanket","cloth",.7,[(201,0,0,695,595,21),(200,6,1,700,600,22)])
    p.upright("length-band","blanket","warp",.8,[(160,7,-334,687,38,16),(160,10,-334,686,38,16)],True)
    p.upright("cross-band","blanket","warp",.85,[(-214,9,0,35,588,16),(-214,12,0,35,587,16)],True)


def scale500(p):
    p.brush("flannel", "torso", "shirt", 5, (17, 22), (-136, 0, 108, 150), (65, 0, 120, 166), (264, -7, 125, 174), (403, 0, 96, 142))
    p.brush("seat", "pelvis", "jean", 4, (17, 22), (-98, 0, 105, 134), (17, 0, 116, 143), (61, 0, 108, 135))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-3, 0, 84, 76), (147, 4, 89, 79), (388, 0, 59, 52))
    p.pair("curled-shin", "shank", "jean", 2.2, (15, 17), (-3, 0, 58, 52), (122, -9, 64, 55), (410, 0, 41, 40))
    p.pair("boot", "foot", "shoe", 2.4, (12, 13), (-47, -42, 33, 41), (56, -50, 34, 48), (134, -54, 26, 47))
    p.pair("toe", "toe", "shoe", 2.6, (10, 13), (-30, 27, 26, 47), (33, 21, 21, 44), (56, 16, 18, 35))
    p.pair("upper", "upper-arm", "shirt", 3, (19, 21), (-2, 0, 60, 58), (115, 0, 64, 60), (287, 0, 45, 42))
    p.pair("cuff", "forearm", "shirt", 3.2, (15, 17), (-2, 0, 44, 42), (97, 3, 47, 44), (221, 0, 33, 31))
    p.pair("hand", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (79, 4, 37, 32), (137, 0, 25, 22))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-22, 0, 49, 48), (62, 0, 51, 50), (76, 0, 48, 47))
    p.brush("face", "head", "skin", 7, (15, 17), (-57, -27, 46, 44), (32, -14, 88, 73), (92, -4, 86, 75), (121, 0, 66, 61))
    p.brush("crop", "head", "hair", 7.3, (9, 13), (42, 48, 43, 53), (95, 19, 80, 75), (132, 6, 68, 61))
    p.brush("beard", "head", "hair", 7.4, (8, 12), (-62, -49, 35, 40), (-23, -59, 42, 58), (2, -60, 30, 65))
    p.brush("fruit", "apple", "apple", 7.7, (4, 5), (-31, 0, 17, 19), (-7, 0, 35, 35), (17, 0, 33, 35), (29, 0, 23, 24))
    p.upright("picnic-square","blanket","cloth",.7,[(201,0,0,693,593,18),(200,8,1,699,599,20)])
    p.upright("hem","blanket","warp",.8,[(192,9,-432,683,46,12),(192,14,-432,681,46,12)],True)


paint("picnicker-sitting-on-ground", PALETTE, "blanket",
      ["A red apple rises above the square picnic blanket.","Ein roter Apfel steigt über der quadratischen Picknickdecke auf."],
      ["Bent blue knees frame the torso and rest on the wool.","Gebeugte blaue Knie rahmen den Rumpf und ruhen auf der Wolle."], [
    (50, scale50, [[[-500,-2],[165,0],[900,-5],[533,-18],[-167,-13]],[[-600,-3],[-35,0],[600,-6],[283,-19],[-317,-14]],[[-500,-317],[165,-600],[900,0],[533,600],[-167,283]]],
     ["Crossed threads carry the blanket checks.","Gekreuzte Fäden bilden die Deckenkaro."],
     ["A beard frames the bitten apple.","Ein Bart rahmt den angebissenen Apfel."],
     ["Boot eyelets disappear.","Stiefelösen entfallen."]),
    (100, scale100, [[[-510,-2],[179,0],[908,-5],[544,-26],[-165,-21]],[[-610,-3],[-23,0],[611,-6],[294,-27],[-316,-22]],[[-510,-316],[179,-610],[908,1],[544,611],[-165,294]]],
     ["Broad bands cross beneath two boots.","Breite Bänder kreuzen sich unter zwei Stiefeln."],
     ["The apple keeps a light reflection.","Der Apfel behält eine helle Reflexion."],
     ["Fine flannel threads dissolve.","Feine Flanellfäden entfallen."]),
    (200, scale200, [[[-522,-2],[196,0],[921,-5],[559,-42],[-163,-37]],[[-622,-3],[-6,0],[624,-6],[309,-43],[-314,-38]],[[-522,-314],[196,-622],[921,1],[559,624],[-163,309]]],
     ["Two red bands hold the picnic square.","Zwei rote Bänder gliedern die Picknickfläche."],
     ["The forward hand holds the apple.","Die vordere Hand trägt den Apfel."],
     ["Individual check lines merge.","Einzelne Karolinien verschmelzen."]),
    (500, scale500, [[[-542,-2],[214,0],[941,-5],[578,-69],[-164,-64]],[[-639,-3],[14,0],[644,-6],[329,-70],[-312,-65]],[[-542,-312],[214,-639],[941,3],[578,644],[-164,329]]],
     ["A small fruit counters the wide blanket.","Eine kleine Frucht steht der weiten Decke gegenüber."],
     ["The legs remain separately jointed.","Die Beine bleiben einzeln beweglich."],
     ["The apple reflection disappears.","Die Apfelreflexion entfällt."]),
])
