"""🎨 Signing hands in warm sienna held clear of an indigo sweatshirt."""
from brush_page import paint

PALETTE = {
    "top": ("fleece-sweatshirt", "shadow-blue", .78),
    "hood": ("fleece-sweatshirt", "neutral-tint", .54),
    "leg": ("denim", "neutral-tint-pale", .75),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .40),
}


def scale50(p):
    p.brush("fleece", "torso", "top", 5, (17, 22), (-218, -25, 107, 153), (-142, -35, 115, 164), (-35, -28, 111, 161), (101, -17, 125, 179), (207, -3, 122, 177), (261, -4, 81, 119))
    p.brush("hood", "torso", "hood", 5.3, (10, 17), (190, 35, 63, 97), (228, 44, 72, 109), (259, 34, 65, 99), (275, 23, 48, 82))
    p.brush("face", "head", "skin", 7, (15, 17), (-65, -34, 44, 45), (-26, -25, 80, 69), (33, -15, 94, 77), (90, -3, 86, 75), (127, 1, 63, 60))
    p.brush("neck", "neck", "skin", 6.7, (11, 15), (-21, 1, 47, 47), (33, 1, 51, 50), (79, -2, 49, 47))
    p.brush("hair", "head", "hair", 7.3, (10, 12), (24, 50, 39, 50), (71, 32, 68, 72), (107, 12, 88, 78), (137, 3, 68, 62))
    p.brush("waist", "pelvis", "leg", 4, (17, 21), (-87, 3, 102, 128), (-15, 2, 114, 139), (61, 1, 104, 132))
    p.pair("jeans", "thigh", "leg", 2, (16, 20), (-2, 0, 82, 75), (85, 3, 91, 78), (217, 5, 79, 67), (391, 1, 57, 51))
    p.pair("taper", "shank", "leg", 2.2, (15, 17), (-3, 1, 57, 51), (78, -10, 66, 56), (192, -9, 55, 47), (414, 1, 38, 38))
    p.pair("canvas", "foot", "shoe", 2.4, (11, 13), (-18, -74, 32, 39), (18, -48, 42, 45), (95, -4, 37, 48), (140, 18, 31, 46))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-32, 30, 27, 46), (7, 27, 26, 46), (48, 18, 17, 35))
    p.pair("upper", "arm", "top", 3, (19, 21), (-2, 0, 60, 55), (70, 2, 63, 59), (166, 2, 55, 50), (291, 0, 42, 40))
    p.pair("cuff", "forearm", "top", 3.2, (14, 15), (-2, 0, 43, 41), (63, 4, 48, 43), (141, 2, 39, 37), (228, 0, 30, 29))
    p.pair("palm", "hand", "skin", 7.4, (10, 8), (-3, 0, 27, 24), (26, 3, 35, 31), (58, 3, 35, 32), (85, 1, 28, 30))
    for finger,first,second,tip,r in [("index",34,19,15,8),("middle",36,22,16,9),("ring",32,21,15,8),("little",25,16,13,7),("thumb",29,19,13,9)]:
        joints=["proximal","middle","distal"] if finger!="thumb" else ["metacarpal","proximal","distal"]
        for joint,n in zip(joints,[first,second,tip]):
            p.pair(finger+"-"+joint,finger+"-"+joint,"skin",7.5,(3,4),(1,0,r,r),(n*.5,1,r+1,r),(n,0,r-1,r-1))


def scale100(p):
    p.brush("fleece", "torso", "top", 5, (18, 24), (-218, -24, 107, 153), (-113, -33, 115, 165), (45, -24, 119, 169), (198, -4, 125, 178), (259, -3, 82, 120))
    p.brush("hood", "torso", "hood", 5.3, (12, 18), (192, 35, 63, 97), (236, 43, 72, 108), (273, 25, 48, 82))
    p.brush("face", "head", "skin", 7, (16, 18), (-65, -34, 44, 45), (-17, -24, 82, 70), (51, -12, 92, 77), (125, 1, 65, 60))
    p.brush("neck", "neck", "skin", 6.7, (13, 16), (-21, 1, 48, 47), (45, 1, 51, 50), (77, -2, 49, 47))
    p.brush("hair", "head", "hair", 7.3, (11, 14), (27, 51, 41, 53), (78, 27, 73, 74), (115, 10, 87, 77), (136, 4, 66, 61))
    p.brush("waist", "pelvis", "leg", 4, (19, 22), (-87, 3, 102, 128), (-5, 1, 115, 141), (59, 1, 104, 131))
    p.pair("jeans", "thigh", "leg", 2, (18, 22), (-2, 0, 83, 75), (106, 3, 89, 78), (252, 5, 74, 63), (389, 1, 57, 51))
    p.pair("taper", "shank", "leg", 2.2, (17, 18), (-3, 1, 57, 51), (95, -11, 65, 56), (223, -7, 51, 46), (414, 1, 38, 38))
    p.pair("canvas", "foot", "shoe", 2.4, (12, 15), (-18, -73, 32, 39), (32, -39, 42, 45), (139, 18, 31, 45))
    p.pair("toe", "toe", "shoe", 2.5, (11, 14), (-33, 31, 28, 47), (18, 25, 24, 44), (48, 18, 17, 35))
    p.pair("upper", "arm", "top", 3, (20, 23), (-2, 0, 59, 55), (84, 2, 64, 58), (195, 2, 51, 47), (288, 0, 43, 40))
    p.pair("cuff", "forearm", "top", 3.2, (15, 17), (-2, 0, 43, 41), (72, 3, 47, 43), (226, 0, 31, 29))
    p.pair("palm", "hand", "skin", 7.4, (11, 10), (-2, 0, 28, 24), (40, 3, 35, 32), (85, 1, 29, 30))
    for finger,n,r in [("index",34,9),("middle",37,9),("ring",33,8),("little",26,8),("thumb",29,10)]:
        p.pair(finger+"-base",finger+"-proximal","skin",7.5,(4,4),(0,0,r,r),(n*.55,1,r+1,r),(n,0,r-1,r))
        if finger!="thumb":
            p.pair(finger+"-tip",finger+"-middle","skin",7.5,(3,5),(0,0,r-1,r),(15,1,r,r),(29,0,r-2,r-2))


def scale200(p):
    p.brush("fleece", "torso", "top", 5, (21, 25), (-220, -24, 106, 152), (-80, -31, 114, 163), (92, -16, 125, 175), (197, -4, 124, 179), (258, -4, 82, 121))
    p.brush("hood", "torso", "hood", 5.3, (14, 20), (196, 35, 63, 98), (241, 40, 70, 105), (272, 25, 50, 82))
    p.brush("face", "head", "skin", 7, (19, 19), (-70, -28, 44, 45), (-9, -22, 85, 71), (62, -8, 90, 77), (126, 0, 66, 61))
    p.brush("hair", "head", "hair", 7.3, (13, 16), (33, 49, 42, 55), (87, 22, 78, 76), (133, 5, 69, 62))
    p.brush("waist", "pelvis", "leg", 4, (21, 23), (-85, 4, 102, 130), (3, 1, 114, 140), (58, 1, 104, 131))
    p.pair("jeans", "thigh", "leg", 2, (20, 23), (-2, 0, 82, 75), (125, 4, 89, 78), (386, 1, 58, 51))
    p.pair("taper", "shank", "leg", 2.2, (19, 19), (-2, 0, 57, 51), (106, -10, 65, 55), (412, 1, 38, 38))
    p.pair("canvas", "foot", "shoe", 2.4, (13, 17), (-18, -74, 32, 39), (40, -36, 41, 46), (137, 17, 32, 45))
    p.pair("toe", "toe", "shoe", 2.5, (12, 15), (-33, 31, 28, 47), (23, 24, 23, 44), (47, 18, 17, 34))
    p.pair("upper", "arm", "top", 3, (22, 24), (-2, 0, 60, 55), (101, 2, 63, 58), (286, 0, 43, 41))
    p.pair("cuff", "forearm", "top", 3.2, (18, 18), (-2, 0, 43, 41), (84, 3, 46, 43), (224, 0, 31, 30))
    p.pair("palm", "hand", "skin", 7.4, (13, 12), (-2, 0, 28, 25), (45, 3, 35, 32), (85, 1, 29, 31))
    p.pair("index","index-proximal","skin",7.5,(5,7),(0,0,10,10),(27,1,11,10),(59,0,8,8))
    p.pair("other-fingers","middle-proximal","skin",7.5,(6,9),(0,0,12,23),(24,1,12,24),(54,0,9,19))
    p.pair("thumb","thumb-proximal","skin",7.5,(5,6),(0,0,12,11),(14,1,12,11),(30,0,9,9))


def scale500(p):
    p.brush("fleece", "torso", "top", 5, (23, 27), (-222, -24, 105, 152), (-60, -30, 114, 162), (133, -11, 126, 179), (204, -3, 121, 176), (257, -3, 83, 120))
    p.brush("face", "head", "skin", 7, (22, 21), (-76, -21, 45, 46), (-3, -21, 85, 71), (74, -6, 89, 77), (124, 0, 66, 61))
    p.brush("hair", "head", "hair", 7.3, (14, 18), (41, 48, 42, 54), (95, 18, 81, 77), (132, 5, 68, 61))
    p.brush("waist", "pelvis", "leg", 4, (23, 24), (-85, 3, 103, 129), (7, 1, 114, 140), (57, 1, 103, 130))
    p.pair("jeans", "thigh", "leg", 2, (21, 25), (-2, 0, 83, 75), (140, 4, 88, 77), (385, 1, 58, 52))
    p.pair("taper", "shank", "leg", 2.2, (20, 21), (-3, 0, 57, 51), (114, -9, 64, 55), (412, 1, 39, 38))
    p.pair("canvas", "foot", "shoe", 2.4, (15, 18), (-19, -73, 33, 40), (42, -35, 42, 47), (140, 18, 32, 46), (194, 47, 26, 38), (209, 57, 17, 31))
    p.pair("upper", "arm", "top", 3, (24, 25), (-2, 0, 59, 55), (112, 2, 63, 58), (285, 0, 43, 41))
    p.pair("cuff", "forearm", "top", 3.2, (19, 20), (-2, 0, 43, 40), (91, 3, 47, 43), (221, 0, 32, 30))
    p.pair("palm", "hand", "skin", 7.4, (14, 16), (-2, 0, 28, 25), (52, 4, 36, 33), (99, 3, 31, 30), (138, 1, 22, 20))


paint("person-signing", PALETTE, "toe-r",
      ["Two sienna hands sign against a cool fleece.","Zwei sienafarbene Hände gebärden vor kühlem Fleece."],
      ["The open space between wrists and chest frames the phrase.","Der Freiraum zwischen Handgelenken und Brust rahmt die Gebärde."], [
    (50, scale50, [[[-171,-6],[17,0],[256,-9],[140,-34],[-117,-27]],[[-223,-6],[15,1],[221,-11],[113,-37],[-161,-26]],[[-176,-142],[26,-208],[254,-159],[152,-13],[-119,22]]],
     ["Finger pads articulate beyond the palm.","Fingerkuppen bewegen sich über den Handteller hinaus."],
     ["Blue sleeves keep the gesture visible.","Blaue Ärmel machen die Geste sichtbar."],
     ["Nail edges dissolve.","Nagelränder entfallen."]),
    (100, scale100, [[[-181,-9],[23,0],[267,-12],[129,-49],[-128,-37]],[[-234,-9],[24,1],[230,-15],[102,-50],[-173,-38]],[[-186,-151],[37,-217],[263,-168],[140,0],[-130,31]]],
     ["Two flat hands frame a roof.","Zwei flache Hände rahmen ein Dach."],
     ["Finger joints carry separate strokes.","Fingergelenke tragen eigene Striche."],
     ["Knuckle creases disappear.","Knöchelfalten entfallen."]),
    (200, scale200, [[[-192,-14],[33,0],[280,-19],[117,-72],[-142,-54]],[[-246,-14],[34,1],[241,-22],[91,-74],[-187,-52]],[[-198,-162],[50,-230],[273,-180],[128,13],[-142,44]]],
     ["The index and thumb still indicate direction.","Zeigefinger und Daumen geben die Richtung an."],
     ["Three fingers share one field.","Drei Finger teilen sich ein Feld."],
     ["Fine fingertips disappear.","Feine Fingerspitzen entfallen."]),
    (500, scale500, [[[-207,-23],[47,0],[296,-30],[103,-108],[-157,-76]],[[-263,-22],[49,1],[258,-33],[78,-109],[-205,-75]],[[-213,-177],[65,-245],[287,-196],[115,28],[-159,57]]],
     ["Raised hand marks meet above blue sleeves.","Erhobene Handflecken treffen über blauen Ärmeln aufeinander."],
     ["Wrist rotation retains the phrase rhythm.","Die Handgelenke bewahren den Rhythmus der Gebärde."],
     ["Individual fingers merge.","Einzelne Finger verschmelzen."]),
])
