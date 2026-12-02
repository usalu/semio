"""🎨 A sage-knit reader turns a pale page on a weathered timber bench."""
from brush_page import paint

PALETTE = {
    "knit": ("knit-wool", "sap-green-pale", .81),
    "rib": ("knit-wool", "sap-green", .55),
    "jean": ("denim", "shadow-blue", .78),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .44),
    "timber": ("wood-bench", "burnt-sienna-pale", .82),
    "rail": ("wood-bench", "burnt-sienna", .59),
    "paper": ("paper", "paper", .96),
    "card": ("paper", "yellow-ochre-pale", .83),
    "ink": ("steel-zinc", "neutral-tint", .55),
    "cup": ("paper-cup", "paper", .95),
    "sleeve": ("paper-cup", "yellow-ochre", .65),
}


def bench(p,seats,backs,thickness,post,front,railwidth):
    for bone,boards in [("seat",seats),("backrest",backs)]:
        for i,(u,r) in enumerate(boards):
            p.upright(bone+"-slat-"+str(i),bone,"timber",2.3 if bone=="seat" else 1.8,[(u,-thickness*2,-160,r,599,22),(u,0,-160,r,600,24)])
    for side in ["l","r"]:
        bone="frame-"+side
        for name,path in [("post",post),("support",front)]:
            p.stroke(name+"-"+side,bone,"rail",1.5,[(u,v,0,railwidth,railwidth) for u,v in path])

def scale50(p):
    p.brush("sweater", "torso", "knit", 5, (16, 22), (-214, 5, 101, 140), (-127, 0, 113, 154), (-25, -7, 109, 153), (91, -10, 119, 164), (203, -2, 119, 169), (260, 2, 94, 142), (284, 2, 74, 114))
    p.brush("ribbed-hem", "torso", "rib", 5.2, (6, 8), (-214, 6, 104, 144), (-201, 5, 108, 149), (-182, 4, 109, 150), (-173, 4, 105, 145))
    p.brush("seat", "pelvis", "jean", 4, (17, 21), (-81, 0, 99, 126), (-13, 0, 111, 137), (65, 0, 104, 131))
    p.pair("thigh", "thigh", "jean", 2, (17, 21), (-3, 0, 80, 74), (84, 3, 88, 78), (215, 5, 76, 65), (391, 0, 55, 49))
    p.pair("shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 55, 49), (81, -10, 63, 54), (205, -8, 52, 45), (407, 0, 37, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (11, 13), (-22, -68, 31, 38), (19, -44, 39, 43), (79, -8, 38, 46), (128, 18, 29, 44))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-31, 29, 27, 45), (10, 25, 24, 44), (48, 17, 17, 34))
    p.pair("sleeve", "arm", "knit", 3, (18, 21), (-3, 0, 58, 55), (64, 0, 63, 59), (164, 0, 53, 49), (291, 0, 42, 40))
    p.pair("cuff", "forearm", "knit", 3.2, (14, 17), (-2, 0, 43, 41), (60, 3, 47, 43), (143, 2, 39, 36), (228, 0, 31, 29))
    p.pair("fingers", "hand", "skin", 6.4, (12, 16), (-2, 0, 28, 25), (44, 4, 36, 31), (95, 5, 33, 28), (140, 0, 23, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 47, 47), (37, 0, 51, 49), (92, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (14, 17), (-57, -29, 43, 42), (-18, -22, 74, 64), (33, -14, 86, 73), (77, -4, 81, 71), (104, 0, 61, 55))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (18, 47, 35, 47), (54, 31, 57, 65), (88, 13, 80, 72), (118, 5, 62, 56))
    p.brush("bun", "head", "hair", 7.2, (8, 11), (17, 73, 26, 29), (40, 83, 36, 37), (58, 80, 30, 29), (69, 73, 19, 21))
    p.brush("cup", "cup", "cup", 4.7, (2, 3), (1, 0, 30, 30), (7, 0, 32, 32), (43, 0, 34, 34), (85, 0, 38, 38), (112, 0, 40, 40), (118, 0, 39, 39))
    p.brush("cup-sleeve", "cup", "sleeve", 4.8, (2, 2), (30, 0, 34, 34), (34, 0, 35, 35), (66, 0, 38, 38), (70, 0, 37, 37))
    bench(p,[(50,49),(160,49),(270,49),(380,49)],[(40,39),(145,39),(250,39)],19,[(9,-7),(303,-14),(400,8),(844,52)],[(8,-426),(336,-426),(355,-20)],27)
    p.upright("card-cover","pad","card",6.6,[(105,-10,0,105,74,10),(105,2,0,105,74,10)])
    p.upright("paper","page","paper",7.1,[(106,5,0,98,71,12),(106,8,0,98,71,12)])
    p.stroke("wire","pad","ink",7,[(201,5,-69,5,5),(201,6,0,5,5),(201,5,69,5,5)])
    for i,u in enumerate([51,76,103,129]):
        p.stroke("line-"+str(i),"page","ink",7.2,[(u,9,-46,1.3,1.3),(u,9,48,1.3,1.3)])


def scale100(p):
    p.brush("sweater", "torso", "knit", 5, (16, 22), (-215, 5, 101, 140), (-95, 0, 114, 155), (41, -8, 114, 157), (176, -6, 121, 168), (248, 0, 100, 150), (282, 2, 75, 115))
    p.brush("ribbed-hem", "torso", "rib", 5.2, (6, 8), (-214, 6, 104, 144), (-194, 5, 109, 150), (-172, 4, 106, 146))
    p.brush("seat", "pelvis", "jean", 4, (17, 21), (-82, 0, 99, 126), (1, 0, 111, 137), (64, 0, 104, 131))
    p.pair("thigh", "thigh", "jean", 2, (17, 21), (-3, 0, 80, 74), (105, 3, 88, 78), (251, 5, 72, 61), (389, 0, 55, 49))
    p.pair("shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 55, 49), (97, -10, 63, 54), (405, 0, 38, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (11, 13), (-22, -68, 31, 38), (32, -36, 40, 44), (127, 18, 30, 44))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-31, 29, 27, 45), (21, 23, 23, 43), (47, 17, 17, 34))
    p.pair("sleeve", "arm", "knit", 3, (18, 21), (-3, 0, 58, 55), (82, 0, 63, 59), (194, 0, 51, 46), (289, 0, 42, 40))
    p.pair("cuff", "forearm", "knit", 3.2, (14, 17), (-2, 0, 43, 41), (76, 3, 47, 43), (225, 0, 31, 29))
    p.pair("fingers", "hand", "skin", 6.4, (12, 16), (-2, 0, 28, 25), (58, 4, 36, 31), (139, 0, 23, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 47, 47), (49, 0, 51, 49), (90, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (14, 17), (-58, -29, 43, 42), (0, -20, 79, 67), (56, -9, 85, 73), (104, 0, 62, 56))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (23, 46, 36, 48), (66, 26, 63, 68), (100, 9, 80, 72), (116, 5, 61, 56))
    p.brush("bun", "head", "hair", 7.2, (8, 11), (19, 73, 26, 29), (47, 83, 36, 37), (68, 74, 20, 22))
    p.brush("cup", "cup", "cup", 4.7, (2, 3), (2, 0, 31, 31), (13, 0, 33, 33), (69, 0, 36, 36), (116, 0, 40, 40))
    p.brush("cup-sleeve", "cup", "sleeve", 4.8, (2, 2), (29, 0, 35, 35), (39, 0, 36, 36), (68, 0, 38, 38))
    bench(p,[(52,51),(162,51),(272,51),(380,49)],[(42,41),(145,41),(250,40)],21,[(10,-7),(312,-12),(407,9),(843,52)],[(9,-425),(337,-426),(356,-20)],29)
    p.upright("cover","pad","card",6.6,[(105,-13,0,105,74,9),(105,2,0,105,74,9)])
    p.upright("page","page","paper",7.1,[(106,5,0,98,71,10),(106,9,0,98,71,10)])
    p.stroke("binding","pad","ink",7,[(200,6,-68,6,6),(200,6,68,6,6)])
    for i,u in enumerate([57,96,134]):
        p.stroke("line-"+str(i),"page","ink",7.2,[(u,10,-44,2,2),(u,10,46,2,2)])


def scale200(p):
    p.brush("sweater", "torso", "knit", 5, (16, 22), (-216, 5, 101, 141), (-61, -2, 113, 154), (96, -10, 117, 163), (210, -2, 118, 169), (279, 2, 77, 117))
    p.brush("ribbed-hem", "torso", "rib", 5.2, (6, 8), (-213, 6, 105, 145), (-189, 5, 109, 150), (-172, 4, 107, 146))
    p.brush("seat", "pelvis", "jean", 4, (17, 21), (-83, 0, 99, 126), (10, 0, 110, 136), (62, 0, 104, 130))
    p.pair("thigh", "thigh", "jean", 2, (17, 21), (-3, 0, 80, 74), (124, 4, 87, 77), (386, 0, 56, 50))
    p.pair("shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 55, 49), (109, -9, 62, 53), (403, 0, 38, 37))
    p.pair("trainer", "foot", "shoe", 2.4, (11, 13), (-22, -67, 31, 38), (43, -29, 40, 45), (126, 18, 30, 44))
    p.pair("toe", "toe", "shoe", 2.5, (10, 12), (-31, 29, 27, 45), (27, 21, 22, 42), (46, 17, 17, 34))
    p.pair("sleeve", "arm", "knit", 3, (18, 21), (-3, 0, 58, 55), (98, 0, 62, 58), (286, 0, 43, 41))
    p.pair("cuff", "forearm", "knit", 3.2, (14, 17), (-2, 0, 43, 41), (88, 3, 46, 43), (223, 0, 32, 30))
    p.pair("fingers", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 25), (69, 4, 35, 31), (137, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-22, 0, 47, 47), (59, 0, 51, 49), (88, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (14, 17), (-60, -25, 44, 43), (14, -17, 81, 69), (69, -6, 83, 73), (103, 0, 63, 57))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (29, 45, 38, 49), (77, 21, 69, 69), (115, 5, 63, 57))
    p.brush("bun", "head", "hair", 7.2, (8, 11), (23, 74, 27, 30), (53, 82, 35, 36), (67, 74, 21, 22))
    p.brush("cup", "cup", "cup", 4.7, (2, 3), (2, 0, 31, 31), (32, 0, 34, 34), (81, 0, 38, 38), (115, 0, 40, 40))
    p.brush("cup-sleeve", "cup", "sleeve", 4.8, (2, 2), (29, 0, 35, 35), (46, 0, 37, 37), (68, 0, 38, 38))
    bench(p,[(103,102),(323,105)],[(61,59),(208,79)],24,[(12,-7),(322,-9),(842,51)],[(11,-425),(338,-426),(356,-20)],32)
    p.upright("cover","pad","card",6.6,[(105,-17,0,105,74,8),(105,2,0,105,74,8)])
    p.upright("page","page","paper",7.1,[(106,5,0,98,71,9),(106,11,0,98,71,9)])
    p.stroke("binding","pad","ink",7,[(199,6,-67,8,8),(199,6,67,8,8)])


def scale500(p):
    p.brush("sweater", "torso", "knit", 5, (16, 22), (-217, 5, 102, 141), (-32, -4, 113, 154), (142, -8, 120, 166), (234, -1, 109, 161), (276, 2, 79, 119))
    p.brush("seat", "pelvis", "jean", 4, (17, 21), (-84, 0, 99, 126), (17, 0, 110, 136), (61, 0, 104, 130))
    p.pair("thigh", "thigh", "jean", 2, (17, 21), (-3, 0, 80, 74), (141, 4, 86, 76), (383, 0, 56, 50))
    p.pair("shin", "shank", "jean", 2.2, (15, 17), (-4, 0, 55, 49), (121, -8, 61, 53), (401, 0, 39, 38))
    p.pair("trainer", "foot", "shoe", 2.4, (11, 13), (-23, -67, 32, 39), (50, -25, 40, 45), (128, 18, 31, 45), (181, 47, 20, 34))
    p.pair("sleeve", "arm", "knit", 3, (18, 21), (-3, 0, 58, 55), (111, 0, 62, 58), (284, 0, 43, 41))
    p.pair("cuff", "forearm", "knit", 3.2, (14, 17), (-2, 0, 43, 41), (97, 3, 46, 43), (220, 0, 32, 30))
    p.pair("fingers", "hand", "skin", 6.4, (12, 16), (-2, 0, 29, 25), (77, 4, 35, 31), (135, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-23, 0, 47, 47), (66, 0, 50, 49), (86, 0, 47, 46))
    p.brush("face", "head", "skin", 7, (14, 17), (-62, -23, 44, 43), (26, -14, 83, 70), (81, -4, 81, 72), (102, 0, 63, 57))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (35, 44, 39, 50), (86, 17, 73, 71), (113, 6, 64, 58))
    p.brush("cup", "cup", "cup", 4.7, (2, 3), (3, 0, 32, 32), (50, 0, 36, 36), (112, 0, 40, 40))
    bench(p,[(215,214)],[(145,144)],27,[(13,-7),(331,-7),(841,51)],[(12,-424),(339,-425),(356,-20)],35)
    p.upright("pad","pad","card",6.6,[(105,-23,0,105,74,7),(105,3,0,105,74,7)])
    p.upright("page","page","paper",7.1,[(106,5,0,98,71,8),(106,13,0,98,71,8)])


paint("seated-reader", PALETTE, "ground",
      ["A pale page turns above the reader’s lap beside an ochre-sleeved cup.","Über dem Schoß der Leserin blättert eine helle Seite neben einem Becher mit ockerfarbener Manschette."],
      ["Timber slats carry the bent legs and the notebook turns on its own binding.","Holzlatten tragen die angewinkelten Beine, und das Heft dreht sich an seiner eigenen Bindung."], [
    (50, scale50, [[[-316,-2],[146,0],[664,-5],[405,-33],[-85,-28]],[[-787,-3],[-167,0],[467,-6],[150,-34],[-477,-29]],[[-316,-477],[146,-787],[664,-160],[405,467],[-85,150]]],
     ["Four seat slats and three back slats catch the light.","Vier Sitzlatten und drei Rückenlatten fangen Licht."],
     ["The page lifts above a warm card cover.","Die Seite hebt sich über einem warmen Kartondeckel."],
     ["Tiny notes disappear.","Kleine Notizen entfallen."]),
    (100, scale100, [[[-328,-2],[161,0],[678,-5],[420,-48],[-83,-43]],[[-800,-3],[-151,0],[480,-6],[165,-49],[-475,-44]],[[-328,-475],[161,-800],[678,-160],[420,480],[-83,165]]],
     ["The cup sits beside the reader on the bench.","Der Becher steht neben der Leserin auf der Bank."],
     ["The binding stays with the pad.","Die Bindung bleibt am Block."],
     ["Bolt heads dissolve.","Schraubenköpfe entfallen."]),
    (200, scale200, [[[-346,-2],[177,0],[695,-5],[436,-73],[-84,-68]],[[-818,-3],[-135,0],[499,-6],[182,-74],[-476,-69]],[[-346,-476],[177,-818],[695,-159],[436,499],[-84,182]]],
     ["A small cream page turns over the blue knees.","Eine kleine cremefarbene Seite dreht sich über den blauen Knien."],
     ["Two wider boards describe the seat.","Zwei breitere Bretter beschreiben den Sitz."],
     ["The ruled lines merge.","Die Schreiblinien verschmelzen."]),
    (500, scale500, [[[-369,-2],[199,0],[719,-5],[459,-107],[-85,-102]],[[-841,-3],[-112,0],[524,-6],[206,-108],[-476,-103]],[[-369,-476],[199,-841],[719,-158],[459,524],[-85,206]]],
     ["The pale notebook stays clear of the green sweater.","Das helle Heft hebt sich vom grünen Pullover ab."],
     ["The bench retains a separate backrest.","Die Bank behält eine eigene Rückenlehne."],
     ["The cup sleeve disappears.","Die Bechermanschette entfällt."]),
])
