"""🎨 Vermilion pleats open above a sage belted raincoat."""
from brush_page import paint

PALETTE = {
    "coat": ("rain-shell", "sap-green-pale", .81),
    "belt": ("rain-shell", "sap-green", .59),
    "pants": ("cotton-clothing", "neutral-tint-pale", .76),
    "shoe": ("leather-shoe", "burnt-sienna", .56),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .42),
    "fabric": ("umbrella-fabric", "alizarin-pale", .81),
    "shadow": ("umbrella-fabric", "alizarin", .59),
    "shaft": ("umbrella-metal", "neutral-tint-pale", .75),
    "crook": ("umbrella-handle", "burnt-sienna", .58),
}


def canopy(p,sections,tips,thickness):
    for j,direction in enumerate(["front","front-l","l","back-l","back","back-r","r","front-r"]):
        for i,(u,w,width) in enumerate(tips):
            bone="pleat-"+direction+"-"+str(i+1)
            ink="shadow" if (j+i)%4==2 else "fabric"
            material,swatch,tone=p.palette[ink]
            rings=[(x/1000,0,z/1000,thickness/1000,r/1000,6) for x,z,r in sections]
            rings.append((u/1000,0,w/1000,thickness/1000,width/1000,5))
            p.soft("silk-"+bone,bone,rings,swatch,material,tone,8+j*.04+i*.005,cap=(.001,.001),flow=0)


def scale50(p):
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-21, 0, 47, 47), (26, 1, 51, 50), (89, -2, 48, 48))
    p.brush("coat", "torso", "coat", 5, (15, 21), (-50, 0, 115, 157), (28, 0, 122, 165), (146, -4, 120, 164), (281, -7, 128, 176), (367, -2, 118, 172), (423, 0, 86, 127))
    p.brush("skirt", "pelvis", "coat", 6.1, (11, 13), (-378, 0, 154, 199), (-333, 0, 154, 201), (-159, 0, 139, 184), (17, 0, 119, 162), (114, 0, 111, 151))
    p.brush("belt", "torso", "belt", 5.3, (7, 7), (-17, 0, 122, 168), (-5, 0, 124, 170), (10, 0, 123, 170), (18, 0, 121, 168))
    p.pair("trousers", "thigh", "pants", 1.8, (16, 18), (186, 0, 64, 55), (274, 0, 70, 58), (395, 0, 56, 50))
    p.pair("calf", "shank", "pants", 2, (15, 17), (-4, 0, 57, 52), (80, -10, 66, 56), (226, -7, 53, 46), (411, 0, 39, 39))
    p.pair("shoe", "foot", "shoe", 2.4, (11, 13), (-51, -46, 32, 41), (17, -50, 33, 45), (84, -53, 30, 50), (133, -55, 25, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-28, 27, 25, 48), (13, 24, 22, 47), (59, 16, 16, 36))
    p.pair("sleeve", "upper-arm", "coat", 3, (19, 22), (-4, 0, 62, 59), (71, 0, 66, 62), (178, 0, 56, 51), (294, 0, 44, 41))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 16), (-3, 0, 45, 42), (62, 3, 49, 45), (144, 2, 41, 38), (229, 0, 33, 31))
    p.pair("grasp", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (47, 4, 38, 33), (99, 5, 34, 29), (146, 0, 24, 21))
    p.brush("face", "head", "skin", 7, (15, 17), (-42, -28, 48, 46), (-5, -21, 78, 66), (47, -12, 88, 75), (93, 0, 82, 72), (118, 0, 64, 57))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (18, 52, 40, 51), (66, 34, 62, 68), (105, 12, 84, 75), (133, 4, 65, 59))
    p.brush("bun", "head", "hair", 7.2, (10, 12), (23, 79, 31, 34), (48, 90, 42, 42), (67, 85, 29, 30))
    p.brush("stem", "umbrella", "shaft", 7, (3, 5), (48, 0, 5, 5), (188, 0, 5, 5), (454, 0, 5, 5), (776, 0, 6, 6), (835, 0, 5, 5))
    p.brush("grip", "umbrella", "crook", 7.2, (6, 7), (-42, 0, 12, 12), (-16, 0, 17, 17), (19, 0, 15, 15), (53, 0, 12, 12))
    canopy(p,[(2,0,2),(142,-14,16),(306,-29,32),(469,-44,47),(516,-49,51)],[(554,-3,5),(527,-10,13),(529,-49,48),(545,-82,15)],2.3)
    p.pencil_mm("belt-tab","torso",[(7,-120,-50),(8,-128,3),(7,-116,45)],5.5)


def scale100(p):
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-21, 0, 46, 46), (29, 1, 50, 49), (88, -2, 47, 47))
    p.brush("coat", "torso", "coat", 5, (15, 21), (-52, 0, 115, 158), (54, 0, 123, 166), (194, -5, 121, 167), (338, -4, 125, 175), (421, 0, 87, 129))
    p.brush("skirt", "pelvis", "coat", 6.1, (11, 13), (-378, 0, 153, 198), (-296, 0, 153, 199), (-113, 0, 135, 180), (111, 0, 111, 151))
    p.brush("belt", "torso", "belt", 5.3, (7, 7), (-17, 0, 122, 167), (0, 0, 124, 170), (19, 0, 121, 168))
    p.pair("trousers", "thigh", "pants", 1.8, (16, 18), (183, 0, 65, 56), (289, 0, 70, 59), (394, 0, 56, 50))
    p.pair("calf", "shank", "pants", 2, (15, 17), (-4, 0, 57, 52), (98, -10, 65, 56), (410, 0, 40, 39))
    p.pair("shoe", "foot", "shoe", 2.4, (11, 13), (-50, -46, 32, 41), (33, -51, 34, 46), (132, -54, 26, 48))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-29, 27, 25, 48), (22, 22, 21, 45), (58, 16, 16, 36))
    p.pair("sleeve", "upper-arm", "coat", 3, (19, 22), (-4, 0, 62, 59), (86, 0, 66, 62), (205, 0, 53, 48), (291, 0, 45, 41))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 16), (-3, 0, 45, 42), (77, 3, 49, 45), (227, 0, 33, 31))
    p.pair("grasp", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (62, 4, 38, 33), (144, 0, 24, 21))
    p.brush("face", "head", "skin", 7, (15, 17), (-45, -27, 48, 46), (10, -19, 82, 69), (73, -5, 87, 75), (117, 0, 64, 58))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (23, 52, 40, 52), (75, 30, 68, 71), (111, 10, 84, 75), (132, 4, 65, 59))
    p.brush("bun", "head", "hair", 7.2, (10, 12), (26, 80, 31, 34), (52, 88, 40, 40), (68, 84, 29, 30))
    p.brush("stem", "umbrella", "shaft", 7, (3, 5), (47, 0, 6, 6), (231, 0, 6, 6), (564, 0, 6, 6), (833, 0, 6, 6))
    p.brush("grip", "umbrella", "crook", 7.2, (6, 7), (-42, 0, 13, 13), (-7, 0, 17, 17), (52, 0, 13, 13))
    canopy(p,[(3,0,3),(186,-17,20),(359,-34,36),(478,-45,48),(515,-48,51)],[(553,-4,6),(526,-9,14),(517,-37,43),(544,-80,16)],3)


def scale200(p):
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-23, 0, 46, 46), (34, 1, 50, 49), (85, -2, 47, 47))
    p.brush("coat", "torso", "coat", 5, (15, 21), (-53, 0, 115, 157), (81, 0, 122, 166), (217, -6, 122, 169), (355, -3, 122, 174), (416, 0, 89, 130))
    p.brush("skirt", "pelvis", "coat", 6.1, (11, 13), (-375, 0, 152, 196), (-251, 0, 149, 194), (-81, 0, 131, 176), (109, 0, 112, 151))
    p.brush("belt", "torso", "belt", 5.3, (7, 7), (-16, 0, 122, 167), (4, 0, 124, 170), (21, 0, 122, 168))
    p.pair("trousers", "thigh", "pants", 1.8, (16, 18), (180, 0, 65, 56), (316, 0, 67, 58), (392, 0, 57, 51))
    p.pair("calf", "shank", "pants", 2, (15, 17), (-4, 0, 57, 52), (109, -10, 65, 55), (409, 0, 40, 39))
    p.pair("shoe", "foot", "shoe", 2.4, (11, 13), (-49, -45, 33, 41), (49, -52, 33, 47), (131, -55, 25, 47))
    p.pair("toe", "toe", "shoe", 2.6, (10, 12), (-29, 27, 25, 48), (30, 21, 21, 44), (56, 16, 17, 35))
    p.pair("sleeve", "upper-arm", "coat", 3, (19, 22), (-4, 0, 62, 59), (102, 0, 65, 61), (289, 0, 45, 42))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 16), (-3, 0, 45, 42), (89, 3, 48, 44), (225, 0, 34, 31))
    p.pair("grasp", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (71, 4, 38, 33), (142, 0, 24, 21))
    p.brush("face", "head", "skin", 7, (15, 17), (-54, -23, 48, 46), (21, -16, 84, 71), (84, -4, 84, 74), (116, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (28, 50, 41, 53), (85, 25, 74, 73), (130, 5, 66, 60))
    p.brush("stem", "umbrella", "shaft", 7, (3, 5), (46, 0, 7, 7), (344, 0, 7, 7), (831, 0, 7, 7))
    p.brush("grip", "umbrella", "crook", 7.2, (6, 7), (-42, 0, 14, 14), (4, 0, 18, 18), (51, 0, 14, 14))
    canopy(p,[(4,0,3),(236,-22,25),(421,-39,43),(514,-48,51)],[(551,-5,7),(524,-10,14),(517,-38,43),(542,-79,17)],4)


def scale500(p):
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-25, 0, 45, 45), (49, 1, 49, 48), (83, -2, 46, 46))
    p.brush("coat", "torso", "coat", 5, (15, 21), (-55, 0, 115, 158), (119, 0, 122, 165), (273, -6, 125, 173), (405, 0, 94, 141))
    p.brush("skirt", "pelvis", "coat", 6.1, (11, 13), (-372, 0, 152, 196), (-210, 0, 147, 192), (4, 0, 120, 163), (107, 0, 112, 151))
    p.pair("trousers", "thigh", "pants", 1.8, (16, 18), (177, 0, 65, 56), (329, 0, 66, 57), (390, 0, 57, 51))
    p.pair("calf", "shank", "pants", 2, (15, 17), (-4, 0, 57, 52), (120, -9, 64, 55), (407, 0, 40, 40))
    p.pair("shoe", "foot", "shoe", 2.4, (11, 13), (-48, -45, 33, 41), (47, -52, 34, 48), (137, -55, 26, 47), (192, -60, 18, 37))
    p.pair("sleeve", "upper-arm", "coat", 3, (19, 22), (-4, 0, 62, 59), (115, 0, 65, 61), (287, 0, 45, 42))
    p.pair("cuff", "forearm", "coat", 3.2, (15, 16), (-3, 0, 45, 42), (97, 3, 48, 44), (222, 0, 34, 32))
    p.pair("grasp", "hand", "skin", 6.4, (13, 16), (-2, 0, 30, 27), (79, 4, 38, 33), (140, 0, 25, 22))
    p.brush("face", "head", "skin", 7, (15, 17), (-61, -19, 48, 45), (33, -15, 85, 72), (96, -2, 81, 73), (115, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (33, 49, 42, 53), (94, 20, 78, 74), (129, 5, 67, 61))
    p.brush("stem", "umbrella", "shaft", 7, (3, 5), (44, 0, 9, 9), (458, 0, 9, 9), (829, 0, 9, 9))
    p.brush("grip", "umbrella", "crook", 7.2, (6, 7), (-42, 0, 16, 16), (12, 0, 19, 19), (50, 0, 15, 15))
    canopy(p,[(4,0,4),(288,-26,30),(474,-44,48),(512,-48,52)],[(549,-7,9),(523,-12,15),(529,-49,48),(540,-77,18)],5)


paint("person-with-umbrella", PALETTE, "toe-r",
      ["Rose and vermilion alternate on a pleated umbrella.","Rosé und Zinnober wechseln sich auf einem gefalteten Schirm ab."],
      ["The canopy pivots above a long green raincoat.","Das Schirmdach dreht sich über einem langen grünen Regenmantel."], [
    (50, scale50, [[[-201,-931],[26,-925],[310,-934],[140,-962],[-146,-951]],[[-281,-931],[15,-924],[271,-934],[114,-963],[-206,-953]],[[-203,-172],[33,-249],[302,-177],[141,13],[-156,38]]],
     ["The edge scallops between the eight rib tips.","Der Rand schwingt zwischen acht Rippenspitzen."],
     ["Each pleat keeps its own hinge.","Jede Falte behält ihr eigenes Gelenk."],
     ["Water beads dissolve.","Wassertropfen entfallen."]),
    (100, scale100, [[[-215,-935],[39,-925],[324,-939],[127,-977],[-158,-963]],[[-296,-934],[28,-924],[284,-940],[100,-978],[-219,-966]],[[-217,-184],[48,-262],[316,-191],[127,28],[-169,51]]],
     ["Warm and cool red fields follow the gust.","Warme und kühle Rotflächen folgen der Böe."],
     ["The brass-coloured grip meets the raised fist.","Ein warmer Griff trifft die gehobene Faust."],
     ["Fine stitches disappear.","Feine Stiche entfallen."]),
    (200, scale200, [[[-229,-940],[52,-925],[340,-946],[111,-1002],[-175,-982]],[[-312,-940],[43,-924],[301,-948],[85,-1004],[-238,-983]],[[-232,-201],[64,-280],[332,-206],[110,44],[-188,68]]],
     ["The deep red canopy counters the sage coat.","Das rote Dach balanciert den salbeigrünen Mantel."],
     ["Broader sectors keep the fold direction.","Breitere Felder erhalten die Faltrichtung."],
     ["The hair bun merges.","Der Haarknoten entfällt."]),
    (500, scale500, [[[-249,-949],[71,-925],[362,-958],[92,-1039],[-196,-1008]],[[-333,-949],[64,-924],[322,-960],[66,-1042],[-260,-1011]],[[-253,-222],[85,-302],[354,-228],[87,66],[-208,89]]],
     ["A red roof hovers above a single dark shaft.","Ein rotes Dach schwebt über einem dunklen Schaft."],
     ["The folds still open at their hinges.","Die Falten öffnen sich weiterhin an ihren Gelenken."],
     ["The coat belt disappears.","Der Mantelgurt entfällt."]),
])
