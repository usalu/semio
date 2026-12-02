"""🎨 A runner balancing one lifted shoe behind a sage-striped track leg."""
from brush_page import paint

PALETTE = {
    "jersey": ("training-fleece", "alizarin-pale", .81),
    "shade": ("training-fleece", "alizarin", .55),
    "pants": ("track-jersey", "sap-green-pale", .79),
    "stripe": ("track-jersey", "paper", .94),
    "shoe": ("running-shoe", "shadow-blue", .78),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .44),
}


def scale50(p):
    p.brush("training-top", "torso", "jersey", 5, (17, 21), (-226, -25, 105, 149), (-136, -33, 115, 157), (-22, -28, 111, 155), (108, -15, 125, 174), (206, -2, 121, 176), (263, -3, 79, 118))
    p.brush("hood", "torso", "shade", 5.3, (10, 16), (196, 39, 62, 99), (225, 46, 74, 108), (257, 38, 64, 100), (273, 25, 48, 79))
    p.brush("cheek", "head", "skin", 7, (15, 16), (-67, -34, 45, 43), (-26, -25, 80, 65), (34, -16, 92, 76), (93, -2, 86, 74), (127, 1, 62, 59))
    p.brush("neck", "neck", "skin", 6.7, (12, 14), (-19, 0, 48, 47), (33, 1, 52, 49), (81, -2, 49, 47))
    p.brush("cropped-hair", "head", "hair", 7.3, (10, 12), (27, 51, 40, 52), (70, 33, 66, 70), (106, 13, 87, 77), (138, 5, 65, 60))
    p.brush("seat", "pelvis", "pants", 4, (18, 21), (-85, 4, 102, 126), (-17, 2, 114, 140), (62, 1, 105, 133))
    p.pair("track-leg", "thigh", "pants", 2, (16, 20), (-3, 0, 83, 76), (86, 3, 91, 79), (211, 5, 80, 69), (392, 1, 57, 51))
    p.pair("jogger", "shank", "pants", 2.2, (15, 16), (-3, 0, 57, 51), (77, -11, 65, 56), (185, -9, 55, 47), (415, 1, 37, 37))
    p.pair("mesh-heel", "foot", "shoe", 2.4, (12, 13), (-18, -74, 32, 39), (19, -50, 42, 45), (94, -4, 40, 49), (141, 18, 31, 45))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-32, 31, 28, 46), (8, 28, 26, 46), (50, 18, 17, 35))
    p.pair("upper", "arm", "jersey", 3, (18, 21), (-2, 0, 60, 55), (69, 2, 64, 58), (171, 2, 54, 49), (291, 0, 42, 40))
    p.pair("cuff", "forearm", "jersey", 3.2, (15, 16), (-2, 0, 43, 41), (60, 4, 48, 44), (143, 2, 40, 36), (228, 0, 31, 30))
    p.pair("grasp", "hand", "skin", 6, (12, 16), (-1, 0, 29, 25), (45, 4, 37, 31), (93, 6, 34, 29), (139, 2, 24, 21))
    for side,k in [("l",1),("r",-1)]:
        p.stroke("thigh-tape-"+side,"thigh-"+side,"stripe",3,[(9,3,69*k,8,7),(99,5,79*k,8,7),(247,6,64*k,7,6),(382,2,49*k,7,6)])
        p.stroke("calf-tape-"+side,"shank-"+side,"stripe",3,[(9,0,48*k,7,6),(94,-9,53*k,7,6),(223,-8,43*k,6,5),(370,1,37*k,5,5)])


def scale100(p):
    p.brush("training-top", "torso", "jersey", 5, (19, 23), (-228, -24, 105, 150), (-113, -32, 114, 157), (51, -23, 120, 164), (196, -3, 123, 176), (261, -3, 80, 119))
    p.brush("hood", "torso", "shade", 5.3, (12, 17), (193, 38, 62, 98), (234, 46, 73, 109), (272, 26, 49, 81))
    p.brush("cheek", "head", "skin", 7, (16, 18), (-66, -34, 46, 44), (-16, -23, 83, 68), (56, -11, 90, 77), (126, 1, 65, 58))
    p.brush("neck", "neck", "skin", 6.7, (13, 16), (-20, 0, 48, 48), (43, 1, 52, 49), (80, -2, 49, 47))
    p.brush("cropped-hair", "head", "hair", 7.3, (11, 14), (32, 51, 41, 53), (80, 28, 72, 73), (115, 10, 87, 77), (136, 5, 65, 60))
    p.brush("seat", "pelvis", "pants", 4, (20, 22), (-86, 4, 103, 127), (-6, 2, 114, 140), (61, 1, 105, 131))
    p.pair("track-leg", "thigh", "pants", 2, (18, 21), (-3, 0, 83, 76), (105, 4, 91, 80), (248, 5, 74, 64), (390, 1, 58, 51))
    p.pair("jogger", "shank", "pants", 2.2, (17, 17), (-3, 0, 58, 51), (93, -11, 66, 56), (225, -7, 51, 45), (415, 1, 38, 37))
    p.pair("mesh-heel", "foot", "shoe", 2.4, (13, 15), (-19, -74, 33, 40), (30, -42, 42, 46), (139, 18, 32, 45))
    p.pair("toe", "toe", "shoe", 2.5, (11, 14), (-32, 30, 28, 46), (17, 26, 24, 44), (48, 18, 17, 35))
    p.pair("upper", "arm", "jersey", 3, (20, 22), (-2, 0, 60, 55), (87, 2, 64, 59), (197, 2, 51, 47), (289, 0, 43, 41))
    p.pair("cuff", "forearm", "jersey", 3.2, (16, 17), (-2, 0, 43, 41), (73, 4, 48, 44), (226, 0, 31, 30))
    p.pair("grasp", "hand", "skin", 6, (14, 18), (-1, 0, 29, 26), (58, 4, 38, 32), (137, 2, 24, 21))
    for side,k in [("l",1),("r",-1)]:
        p.stroke("thigh-tape-"+side,"thigh-"+side,"stripe",3,[(12,4,70*k,9,7),(122,5,77*k,9,7),(375,2,49*k,8,6)])
        p.stroke("calf-tape-"+side,"shank-"+side,"stripe",3,[(13,0,47*k,8,6),(106,-10,52*k,8,6),(365,1,37*k,7,6)])


def scale200(p):
    p.brush("training-top", "torso", "jersey", 5, (21, 25), (-229, -24, 105, 150), (-78, -29, 113, 154), (96, -16, 124, 170), (203, -3, 122, 176), (259, -3, 81, 120))
    p.brush("hood", "torso", "shade", 5.3, (14, 18), (198, 38, 63, 97), (239, 42, 71, 107), (271, 27, 51, 82))
    p.brush("cheek", "head", "skin", 7, (19, 19), (-70, -28, 46, 44), (-9, -21, 85, 70), (68, -8, 89, 77), (125, 1, 64, 60))
    p.brush("cropped-hair", "head", "hair", 7.3, (13, 15), (35, 50, 42, 54), (89, 23, 77, 75), (134, 6, 68, 61))
    p.brush("seat", "pelvis", "pants", 4, (21, 23), (-87, 3, 102, 127), (1, 1, 114, 139), (60, 1, 105, 131))
    p.pair("track-leg", "thigh", "pants", 2, (20, 23), (-3, 0, 83, 75), (124, 4, 90, 80), (387, 1, 58, 52))
    p.pair("jogger", "shank", "pants", 2.2, (18, 19), (-2, 0, 57, 51), (106, -10, 65, 55), (413, 1, 38, 38))
    p.pair("mesh-heel", "foot", "shoe", 2.4, (14, 16), (-18, -73, 32, 39), (39, -36, 43, 47), (138, 17, 32, 45))
    p.pair("toe", "toe", "shoe", 2.5, (13, 15), (-32, 31, 28, 46), (23, 24, 23, 43), (48, 18, 17, 35))
    p.pair("upper", "arm", "jersey", 3, (22, 23), (-2, 0, 60, 55), (99, 2, 63, 58), (286, 0, 43, 41))
    p.pair("cuff", "forearm", "jersey", 3.2, (18, 18), (-2, 0, 43, 41), (85, 3, 47, 43), (224, 0, 32, 30))
    p.pair("grasp", "hand", "skin", 6, (16, 19), (-1, 0, 30, 26), (64, 4, 37, 32), (135, 2, 24, 21))
    for side,k in [("l",1),("r",-1)]:
        p.stroke("side-tape-"+side,"thigh-"+side,"stripe",3,[(15,4,69*k,10,8),(131,5,76*k,10,8),(369,2,49*k,8,7)])


def scale500(p):
    p.brush("training-top", "torso", "jersey", 5, (22, 27), (-229, -24, 106, 151), (-56, -28, 113, 156), (133, -11, 126, 174), (215, -1, 118, 173), (256, -2, 83, 121))
    p.brush("cheek", "head", "skin", 7, (22, 21), (-77, -21, 45, 44), (-2, -20, 85, 70), (74, -6, 89, 77), (123, 0, 66, 61))
    p.brush("cropped-hair", "head", "hair", 7.3, (14, 18), (39, 50, 44, 55), (95, 19, 80, 77), (132, 5, 68, 61))
    p.brush("seat", "pelvis", "pants", 4, (23, 23), (-87, 4, 103, 128), (6, 1, 114, 139), (59, 1, 105, 130))
    p.pair("track-leg", "thigh", "pants", 2, (22, 24), (-3, 0, 82, 75), (139, 4, 89, 79), (385, 1, 58, 52))
    p.pair("jogger", "shank", "pants", 2.2, (20, 21), (-2, 0, 57, 51), (116, -9, 64, 55), (412, 1, 39, 38))
    p.pair("mesh-heel", "foot", "shoe", 2.4, (16, 17), (-19, -73, 33, 40), (46, -34, 42, 47), (136, 16, 32, 46))
    p.pair("toe", "toe", "shoe", 2.5, (14, 17), (-32, 31, 28, 46), (26, 24, 23, 44), (46, 18, 18, 35))
    p.pair("upper", "arm", "jersey", 3, (23, 25), (-2, 0, 60, 55), (114, 2, 63, 58), (284, 0, 43, 41))
    p.pair("cuff", "forearm", "jersey", 3.2, (19, 20), (-2, 0, 43, 41), (93, 3, 47, 43), (222, 0, 32, 31))
    p.pair("grasp", "hand", "skin", 6, (17, 21), (-1, 0, 30, 26), (73, 4, 37, 32), (134, 2, 25, 22))


paint("person-stretching", PALETTE, "toe-l",
      ["A coral top turns over a folded green leg.","Ein korallenrotes Oberteil dreht sich über dem angewinkelten grünen Bein."],
      ["The lifted shoe follows the ankle while the standing leg carries the weight.","Der angehobene Schuh folgt dem Fußgelenk, während das Standbein das Gewicht trägt."], [
    (50, scale50, [[[-186,-5],[3,0],[263,-9],[104,-38],[-129,-29]],[[-202,-5],[10,1],[216,-9],[115,-36],[-151,-27]],[[-186,-140],[19,-209],[259,-151],[125,-7],[-137,24]]],
     ["A fine white stripe travels from hip to calf.","Ein weißer Streifen läuft von der Hüfte bis zur Wade."],
     ["The mesh trainer splits across the toe joint.","Der Laufschuh teilt sich am Zehengelenk."],
     ["Mesh perforations dissolve.","Maschenlöcher entfallen."]),
    (100, scale100, [[[-195,-8],[13,0],[274,-15],[94,-52],[-139,-39]],[[-214,-8],[17,1],[225,-14],[104,-51],[-160,-37]],[[-197,-152],[30,-221],[270,-162],[113,5],[-147,35]]],
     ["The pale stripe curls with the folded knee.","Der helle Streifen folgt dem gebeugten Knie."],
     ["The heel stays independent of the toe.","Die Ferse bleibt von der Zehe getrennt."],
     ["Hood stitches merge.","Kapuzennähte entfallen."]),
    (200, scale200, [[[-206,-14],[23,0],[288,-20],[82,-75],[-152,-54]],[[-228,-14],[29,1],[238,-22],[93,-75],[-176,-54]],[[-211,-164],[42,-232],[282,-176],[100,18],[-160,48]]],
     ["A tilted coral torso balances against the blue shoe.","Ein geneigter korallenroter Rumpf balanciert den blauen Schuh."],
     ["A hip stripe retains the direction of the bend.","Ein Hüftstreifen hält die Richtung der Beugung."],
     ["The calf stripe fades.","Der Wadenstreifen entfällt."]),
    (500, scale500, [[[-223,-23],[38,0],[304,-31],[66,-109],[-168,-79]],[[-243,-23],[43,1],[255,-34],[79,-112],[-190,-78]],[[-227,-182],[59,-250],[298,-192],[86,35],[-178,62]]],
     ["A rose top balances on a single green leg.","Ein rosiges Oberteil balanciert auf einem grünen Bein."],
     ["The knee and ankle pivot separately.","Knie und Sprunggelenk drehen einzeln."],
     ["Track stripes disappear.","Trainingsstreifen entfallen."]),
])
