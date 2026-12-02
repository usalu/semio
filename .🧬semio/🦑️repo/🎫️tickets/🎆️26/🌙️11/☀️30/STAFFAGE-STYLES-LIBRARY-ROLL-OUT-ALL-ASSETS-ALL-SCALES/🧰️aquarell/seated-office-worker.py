"""🎨 A blue-shirted typist at a honey-coloured desk with a swivel chair and laptop."""
from brush_page import paint

PALETTE = {
    "shirt": ("cotton-shirt", "shadow-blue", .78),
    "seam": ("cotton-shirt", "neutral-tint", .57),
    "suit": ("wool-blend", "neutral-tint-pale", .73),
    "shoe": ("leather-shoe", "sepia", .46),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .42),
    "desk": ("desk-board", "yellow-ochre-pale", .83),
    "steel": ("steel-painted", "neutral-tint-pale", .74),
    "black": ("pa-plastic", "neutral-tint", .50),
    "wheel": ("rubber", "sepia", .48),
    "chair": ("fabric-upholstery", "sap-green-pale", .78),
    "metal": ("laptop-aluminium", "neutral-tint-pale", .77),
    "screen": ("laptop-aluminium", "shadow-blue", .73),
}


def office(p,table,cushion,arms,keys,legwidth,tyre):
    p.upright("tabletop","desk-top","desk",4,[(400,y,0,x,z,23) for y,x,z in table])
    for end,v in [("front",-350),("back",350)]:
        for side,w in [("near",-550),("far",550)]:
            p.brush("desk-leg-"+end+"-"+side,"desk-leg","steel",1.3,(3,4),(4,v,legwidth,legwidth),(680,v,legwidth,legwidth),off=w)
    p.upright("seat-pad","chair-seat","chair",2,[(2,y,0,x,z,5) for y,x,z in cushion])
    for side in ["front","side-a","side-b","back-a","back-b"]:
        p.stroke("spoke-"+side,"chair-arm-"+side,"black",1.2,[(u,v,0,r,r) for u,v,r in arms])
        p.disc("castor-"+side,"chair-castor-"+side,(0,0),-.017,.017,(tyre/1000,tyre/1000),"sepia","rubber",.48,1.3)
    p.upright("keyboard-deck","laptop","metal",4.4,[(110,-13,0,115,176,7),(110,8,0,117,178,7)])
    p.upright("lid","screen","black",4.5,[(115,-25,0,111,178,8),(115,0,0,111,178,8)])
    p.upright("display","screen","screen",4.6,[(115,-28,0,96,161,7),(115,-25,0,96,161,7)])
    for i,(u,v,r) in enumerate(keys):
        p.stroke("key-row-"+str(i),"laptop","black",4.6,[(u,10,-129,r,r),(u,10,129,r,r)])

def scale50(p):
    p.brush("button-shirt", "torso", "shirt", 5, (17, 22), (-221, 6, 104, 144), (-135, 1, 118, 162), (-29, -8, 117, 166), (102, -12, 125, 179), (219, -3, 122, 183), (280, 1, 96, 150), (305, 1, 76, 120))
    p.brush("seat", "pelvis", "suit", 4, (17, 21), (-86, 0, 104, 133), (-16, 0, 116, 143), (70, 0, 109, 136))
    p.pair("trousers", "thigh", "suit", 2, (17, 22), (-4, 0, 85, 78), (90, 4, 94, 83), (222, 5, 82, 70), (415, 0, 59, 53))
    p.pair("shin", "shank", "suit", 2.2, (15, 18), (-4, 0, 59, 53), (85, -11, 67, 58), (216, -9, 56, 48), (432, 0, 40, 40))
    p.pair("oxford", "foot", "shoe", 2.4, (11, 13), (-23, -73, 32, 39), (23, -46, 41, 45), (92, -5, 39, 49), (143, 21, 30, 46))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-32, 30, 28, 47), (12, 26, 25, 46), (53, 18, 17, 35))
    p.pair("upper", "arm", "shirt", 3, (19, 21), (-3, 0, 62, 59), (69, 0, 67, 62), (182, 0, 58, 53), (308, 0, 45, 43))
    p.pair("sleeve", "forearm", "shirt", 3.2, (15, 17), (-3, 0, 46, 43), (65, 4, 50, 46), (151, 2, 43, 39), (241, 0, 34, 32))
    p.pair("palms", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (46, 4, 38, 33), (99, 5, 34, 29), (149, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (40, 0, 54, 51), (100, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (14, 17), (-61, -32, 44, 43), (-20, -24, 77, 66), (32, -15, 89, 75), (78, -5, 83, 73), (111, 0, 62, 57))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (18, 49, 38, 50), (55, 34, 60, 67), (91, 14, 83, 74), (124, 5, 64, 59))
    p.brush("column", "chair-column", "steel", 1.5, (4, 5), (17, 0, 35, 35), (53, 0, 38, 38), (219, 0, 36, 36), (293, 0, 37, 37))
    p.brush("backrest", "chair-backrest", "chair", 2.1, (12, 16), (173, 16, 30, 153), (197, 17, 38, 189), (312, 17, 41, 203), (445, 19, 40, 201), (574, 20, 37, 194), (605, 20, 29, 161))
    p.brush("spine", "chair-backrest", "black", 1.9, (6, 8), (-7, -45, 22, 35), (32, -69, 25, 37), (96, -32, 23, 36), (185, 10, 22, 35))
    office(p,[(2,394,595),(24,399,600)],[(17,191,181),(30,214,209),(59,217,209),(78,194,185)],[(0,24,19),(86,24,20),(204,8,19),(274,-53,18)],[(19,3,3),(102,2,3),(164,1,3)],17,24)
    p.pencil_mm("monitor-reflection","screen",[(71,-28,-108),(116,-29,-79),(164,-28,-57)],4.7)


def scale100(p):
    p.brush("button-shirt", "torso", "shirt", 5, (17, 22), (-222, 6, 105, 145), (-103, 0, 119, 164), (36, -10, 119, 172), (180, -7, 127, 183), (264, 0, 104, 162), (302, 1, 77, 121))
    p.brush("seat", "pelvis", "suit", 4, (17, 21), (-87, 0, 104, 133), (1, 0, 116, 143), (69, 0, 109, 136))
    p.pair("trousers", "thigh", "suit", 2, (17, 22), (-4, 0, 85, 78), (111, 4, 94, 83), (267, 5, 77, 65), (413, 0, 59, 53))
    p.pair("shin", "shank", "suit", 2.2, (15, 18), (-4, 0, 59, 53), (102, -11, 67, 58), (430, 0, 41, 40))
    p.pair("oxford", "foot", "shoe", 2.4, (11, 13), (-23, -73, 32, 39), (38, -37, 41, 46), (142, 21, 31, 46))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-32, 30, 28, 47), (23, 23, 23, 44), (52, 18, 17, 35))
    p.pair("upper", "arm", "shirt", 3, (19, 21), (-3, 0, 62, 59), (88, 0, 67, 62), (212, 0, 54, 49), (305, 0, 46, 43))
    p.pair("sleeve", "forearm", "shirt", 3.2, (15, 17), (-3, 0, 46, 43), (80, 4, 50, 46), (239, 0, 34, 32))
    p.pair("palms", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (61, 4, 38, 33), (147, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (54, 0, 54, 51), (98, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (14, 17), (-62, -31, 44, 43), (-2, -21, 81, 69), (55, -10, 87, 75), (110, 0, 63, 58))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (23, 48, 39, 51), (68, 28, 66, 70), (102, 10, 84, 75), (123, 5, 63, 59))
    p.brush("column", "chair-column", "steel", 1.5, (4, 5), (15, 0, 36, 36), (83, 0, 39, 39), (292, 0, 38, 38))
    p.brush("backrest", "chair-backrest", "chair", 2.1, (12, 16), (175, 16, 30, 154), (216, 17, 39, 195), (375, 18, 41, 203), (540, 20, 38, 196), (602, 20, 30, 163))
    p.brush("spine", "chair-backrest", "black", 1.9, (6, 8), (0, -45, 23, 35), (47, -63, 26, 37), (179, 10, 23, 35))
    office(p,[(1,395,596),(25,399,600)],[(16,191,182),(35,216,210),(61,215,208),(79,194,186)],[(0,24,20),(113,23,21),(224,-3,20),(274,-54,19)],[(30,3,4),(116,2,4)],19,25)


def scale200(p):
    p.brush("button-shirt", "torso", "shirt", 5, (17, 22), (-223, 5, 105, 145), (-68, -2, 119, 165), (94, -11, 123, 176), (220, -3, 122, 182), (299, 1, 80, 123))
    p.brush("seat", "pelvis", "suit", 4, (17, 21), (-88, 0, 104, 133), (11, 0, 115, 142), (67, 0, 109, 135))
    p.pair("trousers", "thigh", "suit", 2, (17, 22), (-4, 0, 85, 78), (133, 4, 93, 82), (411, 0, 60, 53))
    p.pair("shin", "shank", "suit", 2.2, (15, 18), (-4, 0, 59, 53), (116, -10, 66, 57), (428, 0, 41, 40))
    p.pair("oxford", "foot", "shoe", 2.4, (11, 13), (-23, -72, 32, 40), (48, -31, 42, 46), (141, 21, 31, 46))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-32, 30, 28, 47), (29, 22, 22, 43), (51, 18, 18, 35))
    p.pair("upper", "arm", "shirt", 3, (19, 21), (-3, 0, 62, 59), (104, 0, 66, 61), (302, 0, 46, 43))
    p.pair("sleeve", "forearm", "shirt", 3.2, (15, 17), (-3, 0, 46, 43), (92, 3, 49, 45), (237, 0, 35, 32))
    p.pair("palms", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (71, 4, 38, 33), (145, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-22, 0, 49, 48), (64, 0, 54, 51), (96, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (14, 17), (-64, -27, 45, 44), (12, -18, 83, 70), (68, -7, 86, 75), (109, 0, 64, 58))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (29, 47, 40, 52), (79, 22, 72, 72), (121, 5, 65, 60))
    p.brush("column", "chair-column", "steel", 1.5, (4, 5), (14, 0, 37, 37), (125, 0, 39, 39), (290, 0, 39, 39))
    p.brush("backrest", "chair-backrest", "chair", 2.1, (12, 16), (177, 16, 31, 155), (243, 17, 40, 198), (451, 19, 41, 201), (599, 20, 30, 164))
    p.brush("spine", "chair-backrest", "black", 1.9, (6, 8), (1, -44, 24, 36), (62, -57, 26, 38), (177, 10, 24, 36))
    office(p,[(0,395,597),(27,399,600)],[(15,192,183),(42,217,210),(68,212,205),(79,194,186)],[(0,24,22),(147,20,22),(274,-54,20)],[(67,3,6)],22,26)


def scale500(p):
    p.brush("button-shirt", "torso", "shirt", 5, (17, 22), (-224, 5, 105, 146), (-35, -5, 119, 166), (149, -8, 126, 180), (249, -1, 111, 170), (295, 1, 82, 125))
    p.brush("seat", "pelvis", "suit", 4, (17, 21), (-89, 0, 104, 132), (18, 0, 115, 142), (65, 0, 109, 135))
    p.pair("trousers", "thigh", "suit", 2, (17, 22), (-4, 0, 85, 78), (151, 4, 92, 81), (408, 0, 60, 54))
    p.pair("shin", "shank", "suit", 2.2, (15, 18), (-4, 0, 59, 53), (127, -9, 65, 56), (426, 0, 41, 41))
    p.pair("oxford", "foot", "shoe", 2.4, (11, 13), (-24, -72, 33, 40), (54, -28, 42, 47), (141, 20, 31, 46), (198, 50, 21, 35))
    p.pair("upper", "arm", "shirt", 3, (19, 21), (-3, 0, 62, 59), (117, 0, 66, 61), (299, 0, 46, 44))
    p.pair("sleeve", "forearm", "shirt", 3.2, (15, 17), (-3, 0, 46, 43), (101, 3, 49, 45), (234, 0, 35, 33))
    p.pair("palms", "hand", "skin", 6.4, (12, 16), (-2, 0, 30, 27), (79, 4, 38, 33), (142, 0, 25, 22))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-24, 0, 49, 48), (72, 0, 53, 51), (94, 0, 49, 48))
    p.brush("cheek", "head", "skin", 7, (14, 17), (-66, -24, 45, 44), (23, -15, 85, 71), (79, -5, 84, 74), (108, 0, 64, 59))
    p.brush("hair", "head", "hair", 7.3, (9, 13), (34, 46, 41, 52), (88, 18, 76, 73), (119, 6, 66, 60))
    p.brush("column", "chair-column", "steel", 1.5, (4, 5), (12, 0, 39, 39), (169, 0, 40, 40), (288, 0, 40, 40))
    p.brush("backrest", "chair-backrest", "chair", 2.1, (12, 16), (179, 16, 32, 156), (271, 17, 40, 200), (501, 20, 40, 199), (595, 20, 31, 165))
    p.brush("spine", "chair-backrest", "black", 1.9, (6, 8), (3, -44, 26, 37), (78, -49, 27, 39), (175, 10, 25, 37))
    office(p,[(-1,396,597),(30,399,600)],[(14,192,184),(46,218,210),(80,195,187)],[(0,24,24),(169,17,24),(272,-54,22)],[],25,28)


paint("seated-office-worker", PALETTE, "floor",
      ["Blue sleeves reach over a silver keyboard beneath a cool screen.","Blaue Ärmel greifen über eine silberne Tastatur vor einem kühlen Bildschirm."],
      ["The swivel chair supports the hips while the desk carries the laptop independently.","Der Drehstuhl trägt die Hüften, während der Tisch den Laptop unabhängig trägt."], [
    (50, scale50, [[[-251,-2],[251,0],[1103,-5],[677,-35],[0,-30]],[[-629,-3],[-19,0],[631,-6],[306,-36],[-324,-31]],[[-251,-324],[251,-629],[1103,1],[677,631],[0,306]]],
     ["Three fine rows describe the keyboard.","Drei feine Reihen beschreiben die Tastatur."],
     ["Five castors radiate beneath the seat.","Fünf Rollen gehen vom Sitz aus."],
     ["Key lettering dissolves.","Tastenbeschriftungen entfallen."]),
    (100, scale100, [[[-265,-2],[266,0],[1118,-5],[692,-49],[1,-44]],[[-643,-3],[-5,0],[646,-6],[321,-50],[-324,-45]],[[-265,-324],[266,-643],[1118,2],[692,646],[1,321]]],
     ["The screen catches a cool reflection.","Der Bildschirm fängt eine kühle Reflexion."],
     ["A narrow metal column supports the cushion.","Eine schmale Metallsäule trägt das Polster."],
     ["Castor bolts disappear.","Rollenschrauben entfallen."]),
    (200, scale200, [[[-283,-2],[284,0],[1135,-5],[710,-73],[1,-68]],[[-663,-3],[15,0],[666,-6],[341,-74],[-324,-69]],[[-283,-324],[284,-663],[1135,2],[710,666],[1,341]]],
     ["A blue rectangle sits above the broad honey desk.","Ein blaues Rechteck steht über dem breiten honigfarbenen Tisch."],
     ["The swivel arms remain separate.","Die Drehstuhlarme bleiben getrennt."],
     ["Keyboard rows merge.","Tastenreihen verschmelzen."]),
    (500, scale500, [[[-305,-2],[306,0],[1157,-5],[732,-108],[1,-103]],[[-686,-3],[38,0],[691,-6],[365,-109],[-324,-104]],[[-305,-324],[306,-686],[1157,3],[732,691],[1,365]]],
     ["The desk frames a seated blue figure.","Der Tisch rahmt eine sitzende blaue Figur."],
     ["The chair and laptop still tilt at their hinges.","Stuhl und Laptop kippen weiterhin in ihren Gelenken."],
     ["Screen reflections disappear.","Bildschirmreflexe entfallen."]),
])
