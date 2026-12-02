"""🎨 A yellow pneumatic breaker and rust work vest, with blue hearing protectors."""
from brush_page import paint

PALETTE = {
    "vest": ("hi-vis-polyester", "burnt-sienna-pale", .84),
    "tape": ("retroreflective", "paper", .91),
    "sleeve": ("tee-cotton", "shadow-blue", .78),
    "pant": ("cotton-clothing", "neutral-tint-pale", .76),
    "boot": ("leather-shoe", "sepia", .52),
    "skin": ("skin", "burnt-sienna-pale", .80),
    "glove": ("glove", "neutral-tint", .63),
    "helmet": ("hdpe-shell", "yellow-ochre-pale", .85),
    "ear": ("earmuff-abs", "ultramarine", .67),
    "motor": ("breaker-housing", "yellow-ochre", .80),
    "alloy": ("cast-aluminium", "neutral-tint-pale", .75),
    "steel": ("tool-steel", "neutral-tint", .64),
    "rubber": ("grip-rubber", "sepia", .49),
}


def scale50(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-95, -9, 113, 174), (18, -12, 134, 190), (233, -12, 147, 200), (412, -5, 137, 192), (488, 1, 79, 109))
    p.brush("band", "torso", "tape", 5.2, (6,8), (81, -11, 134, 190), (107, -12, 136, 192), (132, -12, 137, 193))
    p.brush("seat", "pelvis", "pant", 3.2, (13,18), (-117, 11, 99, 147), (-40, 8, 124, 165), (78, 1, 109, 153))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-17, 0, 91, 85), (86, 0, 102, 90), (224, 0, 87, 75), (413, 0, 61, 55))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-8, 0, 60, 54), (93, -13, 71, 61), (239, -8, 57, 48), (422, 1, 43, 42))
    p.pair("boot", "foot", "boot", 3, (11,15), (-69, -52, 35, 43), (4, -34, 56, 52), (71, -46, 47, 56), (139, -59, 33, 52))
    p.pair("toe", "toe", "boot", 3.2, (8,12), (-21, 36, 31, 53), (28, 31, 28, 52), (82, 23, 19, 39))
    p.pair("sleeve", "upper-arm", "sleeve", 5.4, (14,18), (-10, 0, 65, 61), (78, 0, 69, 64), (182, 0, 60, 56), (310, 0, 47, 45))
    p.pair("lower", "forearm", "skin", 5.6, (12,16), (-8, 0, 46, 43), (69, 4, 54, 47), (162, 3, 44, 38), (266, 0, 31, 30))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-8, 0, 31, 31), (27, 4, 39, 39), (69, 11, 37, 40), (110, 16, 24, 29))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-40, -22, 58, 56), (36, -16, 54, 52), (117, -10, 52, 49))
    p.brush("face", "head", "skin", 7, (11,15), (-29, -33, 43, 45), (45, -57, 70, 63), (115, -38, 91, 78), (173, -15, 89, 77), (209, -4, 65, 64))
    p.brush("helmet", "head", "helmet", 7.3, (7,12), (150, -21, 108, 95), (163, -25, 123, 105), (182, -12, 104, 95), (228, 2, 94, 89), (260, 9, 53, 56))
    p.brush("ear-l", "head", "ear", 7.5, (7,9), (75, 1, 23, 13), (96, 3, 42, 18), (128, 5, 39, 18), (144, 7, 24, 13), off=83)
    p.brush("ear-r", "head", "ear", 7.5, (7,9), (75, 1, 23, 13), (96, 3, 42, 18), (128, 5, 39, 18), (144, 7, 24, 13), off=-83)
    p.brush("housing", "breaker", "motor", 7.2, (6,9), (49, 0, 57, 77), (76, 0, 84, 108), (147, 0, 90, 109), (248, 0, 82, 100), (320, 0, 53, 67))
    p.brush("barrel", "breaker", "alloy", 7.3, (5,7), (318, 0, 63, 63), (351, 0, 66, 66), (437, 0, 55, 55), (553, 0, 39, 39))
    p.brush("chuck", "breaker", "steel", 7.4, (4,6), (545, 0, 42, 42), (566, 0, 47, 47), (607, 0, 46, 46), (636, 0, 29, 29))
    p.brush("chisel", "breaker", "steel", 7.5, (3,5), (628, 0, 15, 15), (695, 0, 16, 16), (904, 0, 12, 16), (957, 0, 4, 11))
    p.stroke("bar","breaker","alloy",7.1,[(0,-204,0,15,16),(0,204,0,15,16)])
    p.stroke("grip-0","breaker","rubber",7.3,[(0,326,0,20,20),(0,202,0,20,20)])
    p.stroke("grip-1","breaker","rubber",7.3,[(0,-326,0,20,20),(0,-202,0,20,20)])
    p.stroke("post-0","breaker","alloy",7.1,[(0,-114,0,14,21),(69,-77,0,16,23)])
    p.stroke("post-1","breaker","alloy",7.1,[(0,114,0,14,21),(69,77,0,16,23)])


def scale100(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-94, -9, 115, 176), (83, -13, 139, 194), (367, -7, 144, 197), (487, 1, 81, 111))
    p.brush("band", "torso", "tape", 5.2, (6,8), (80, -11, 135, 191), (114, -12, 137, 193), (133, -12, 138, 194))
    p.brush("seat", "pelvis", "pant", 3.2, (13,18), (-117, 11, 100, 148), (-22, 7, 125, 166), (78, 1, 110, 154))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-16, 0, 92, 86), (114, 0, 100, 88), (414, 0, 62, 55))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-7, 0, 61, 55), (116, -12, 70, 60), (422, 1, 44, 42))
    p.pair("boot", "foot", "boot", 3, (11,15), (-68, -52, 36, 44), (28, -36, 57, 53), (138, -59, 34, 52))
    p.pair("toe", "toe", "boot", 3.2, (8,12), (-21, 36, 32, 54), (39, 30, 27, 51), (82, 23, 20, 39))
    p.pair("sleeve", "upper-arm", "sleeve", 5.4, (14,18), (-10, 0, 66, 62), (102, 0, 68, 63), (310, 0, 48, 45))
    p.pair("lower", "forearm", "skin", 5.6, (12,16), (-7, 0, 47, 44), (94, 4, 54, 47), (266, 0, 32, 30))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-7, 0, 32, 32), (43, 6, 40, 40), (110, 16, 25, 30))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-39, -22, 59, 57), (51, -14, 54, 52), (117, -10, 53, 50))
    p.brush("face", "head", "skin", 7, (11,15), (-28, -33, 44, 46), (68, -49, 78, 69), (146, -24, 92, 79), (209, -4, 66, 64))
    p.brush("helmet", "head", "helmet", 7.3, (7,12), (151, -21, 109, 96), (169, -24, 122, 105), (201, -6, 101, 93), (259, 9, 55, 57))
    p.brush("ear-l", "head", "ear", 7.5, (7,9), (76, 1, 24, 14), (111, 4, 42, 19), (143, 7, 25, 14), off=83)
    p.brush("ear-r", "head", "ear", 7.5, (7,9), (76, 1, 24, 14), (111, 4, 42, 19), (143, 7, 25, 14), off=-83)
    p.brush("housing", "breaker", "motor", 7.2, (6,9), (49, 0, 59, 79), (97, 0, 88, 109), (233, 0, 85, 103), (320, 0, 55, 69))
    p.brush("barrel", "breaker", "alloy", 7.3, (5,7), (318, 0, 64, 64), (379, 0, 63, 63), (552, 0, 40, 40))
    p.brush("chuck", "breaker", "steel", 7.4, (4,6), (545, 0, 43, 43), (580, 0, 48, 48), (635, 0, 30, 30))
    p.brush("chisel", "breaker", "steel", 7.5, (3,5), (628, 0, 16, 16), (749, 0, 16, 16), (957, 0, 5, 12))
    p.stroke("bar","breaker","alloy",7.1,[(0,-204,0,16,17),(0,204,0,16,17)])
    p.stroke("grip-0","breaker","rubber",7.3,[(0,326,0,21,21),(0,203,0,21,21)])
    p.stroke("grip-1","breaker","rubber",7.3,[(0,-326,0,21,21),(0,-203,0,21,21)])
    p.stroke("post-0","breaker","alloy",7.1,[(0,-114,0,15,22),(69,-77,0,17,24)])
    p.stroke("post-1","breaker","alloy",7.1,[(0,114,0,15,22),(69,77,0,17,24)])


def scale200(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-92, -8, 117, 178), (162, -13, 144, 197), (403, -6, 139, 192), (485, 1, 83, 113))
    p.brush("band", "torso", "tape", 5.2, (6,8), (79, -11, 136, 192), (134, -12, 139, 195))
    p.brush("seat", "pelvis", "pant", 3.2, (13,18), (-115, 10, 102, 150), (-3, 5, 125, 166), (77, 1, 111, 155))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-15, 0, 93, 87), (146, 0, 96, 85), (413, 0, 63, 56))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-6, 0, 62, 56), (143, -11, 68, 59), (421, 1, 45, 43))
    p.pair("boot", "foot", "boot", 3, (11,15), (-67, -51, 37, 45), (46, -39, 56, 54), (137, -58, 35, 53))
    p.pair("toe", "toe", "boot", 3.2, (8,12), (-20, 36, 33, 54), (48, 28, 26, 50), (81, 23, 20, 40))
    p.pair("sleeve", "upper-arm", "sleeve", 5.4, (14,18), (-9, 0, 67, 63), (130, 0, 65, 61), (309, 0, 49, 46))
    p.pair("lower", "forearm", "skin", 5.6, (12,16), (-6, 0, 48, 45), (115, 3, 52, 45), (265, 0, 33, 31))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-6, 0, 33, 33), (59, 8, 39, 40), (109, 16, 26, 31))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-38, -21, 60, 58), (66, -12, 54, 52), (116, -10, 53, 50))
    p.brush("face", "head", "skin", 7, (11,15), (-27, -32, 45, 47), (93, -43, 85, 74), (164, -18, 91, 79), (207, -4, 67, 65))
    p.brush("helmet", "head", "helmet", 7.3, (7,12), (153, -20, 110, 97), (175, -22, 121, 105), (216, -2, 98, 91), (258, 8, 57, 59))
    p.brush("ear-l", "head", "ear", 7.5, (7,9), (77, 1, 26, 15), (121, 4, 41, 20), (143, 7, 27, 15), off=83)
    p.brush("ear-r", "head", "ear", 7.5, (7,9), (77, 1, 26, 15), (121, 4, 41, 20), (143, 7, 27, 15), off=-83)
    p.brush("housing", "breaker", "motor", 7.2, (6,9), (50, 0, 61, 81), (139, 0, 90, 110), (264, 0, 78, 95), (319, 0, 57, 71))
    p.brush("barrel", "breaker", "alloy", 7.3, (5,7), (318, 0, 65, 65), (420, 0, 58, 58), (552, 0, 41, 41))
    p.brush("chuck", "breaker", "steel", 7.4, (4,6), (546, 0, 44, 44), (602, 0, 47, 47), (635, 0, 31, 31))
    p.brush("chisel", "breaker", "steel", 7.5, (3,5), (628, 0, 17, 17), (804, 0, 15, 17), (956, 0, 6, 13))
    p.stroke("bar","breaker","alloy",7.1,[(0,-204,0,17,18),(0,204,0,17,18)])
    p.stroke("grip-0","breaker","rubber",7.3,[(0,325,0,22,22),(0,204,0,22,22)])
    p.stroke("grip-1","breaker","rubber",7.3,[(0,-325,0,22,22),(0,-204,0,22,22)])
    p.stroke("post-0","breaker","alloy",7.1,[(0,-114,0,16,23),(69,-77,0,18,25)])
    p.stroke("post-1","breaker","alloy",7.1,[(0,114,0,16,23),(69,77,0,18,25)])


def scale500(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-90, -8, 119, 180), (213, -12, 147, 200), (421, -5, 133, 185), (483, 1, 85, 115))
    p.brush("seat", "pelvis", "pant", 3.2, (13,18), (-113, 10, 104, 152), (13, 4, 124, 165), (75, 1, 113, 156))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-14, 0, 94, 88), (169, 0, 94, 82), (411, 0, 65, 58))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-5, 0, 63, 57), (164, -9, 67, 58), (419, 1, 46, 44))
    p.pair("boot", "foot", "boot", 3, (11,15), (-66, -50, 38, 46), (61, -42, 54, 55), (136, -58, 36, 53))
    p.pair("toe", "toe", "boot", 3.2, (8,12), (-19, 37, 34, 55), (80, 23, 21, 41))
    p.pair("sleeve", "upper-arm", "sleeve", 5.4, (14,18), (-8, 0, 68, 64), (153, 0, 63, 58), (308, 0, 50, 47))
    p.pair("lower", "forearm", "skin", 5.6, (12,16), (-5, 0, 49, 46), (135, 3, 50, 44), (263, 0, 34, 32))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-5, 0, 34, 34), (72, 9, 38, 39), (108, 15, 27, 32))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-37, -20, 61, 59), (115, -10, 54, 51))
    p.brush("face", "head", "skin", 7, (11,15), (-26, -31, 47, 49), (118, -36, 90, 77), (205, -4, 69, 67))
    p.brush("helmet", "head", "helmet", 7.3, (7,12), (155, -19, 111, 98), (181, -21, 120, 105), (257, 8, 59, 61))
    p.brush("ear-l", "head", "ear", 7.5, (7,9), (78, 2, 28, 16), (126, 5, 39, 20), (141, 7, 29, 16), off=83)
    p.brush("ear-r", "head", "ear", 7.5, (7,9), (78, 2, 28, 16), (126, 5, 39, 20), (141, 7, 29, 16), off=-83)
    p.brush("housing", "breaker", "motor", 7.2, (6,9), (51, 0, 63, 83), (170, 0, 90, 110), (318, 0, 59, 73))
    p.brush("barrel", "breaker", "alloy", 7.3, (5,7), (318, 0, 66, 66), (455, 0, 54, 54), (551, 0, 42, 42))
    p.brush("chuck", "breaker", "steel", 7.4, (4,6), (546, 0, 45, 45), (612, 0, 46, 46), (634, 0, 32, 32))
    p.brush("chisel", "breaker", "steel", 7.5, (3,5), (629, 0, 18, 18), (850, 0, 15, 17), (955, 0, 7, 14))
    p.stroke("bar","breaker","alloy",7.1,[(0,-204,0,18,19),(0,204,0,18,19)])
    p.stroke("grip-0","breaker","rubber",7.3,[(0,324,0,24,24),(0,205,0,24,24)])
    p.stroke("grip-1","breaker","rubber",7.3,[(0,-324,0,24,24),(0,-205,0,24,24)])
    p.stroke("post-0","breaker","alloy",7.1,[(0,-114,0,17,24),(69,-77,0,19,26)])
    p.stroke("post-1","breaker","alloy",7.1,[(0,114,0,17,24),(69,77,0,19,26)])


paint("worker-with-jackhammer", PALETTE, "toe-r",
      ["A yellow breaker sits between a pair of gloved hands below blue ear defenders.","Ein gelber Abbruchhammer sitzt zwischen behandschuhten Händen unter blauem Gehörschutz."],
      ["The housing, barrel and chisel remain on the working axis.","Gehäuse, Zylinder und Meißel bleiben auf der Arbeitsachse."], [
    (50, scale50, [[[-135,-974],[165,-972],[597,-976],[381,-997],[15,-992]],[[-282,-974],[32,-972],[661,-976],[347,-998],[-125,-993]],[[-135,-125],[165,-282],[597,190],[381,661],[15,347]]],
     ["Grips close around the ends of the transverse bar.","Griffe schließen die Enden des Quergriffs ab."],
     ["The chuck darkens above the chisel.","Das Futter verdunkelt sich über dem Meißel."],
     ["Fine lettering fades.","Kleinschrift verschwindet."]),
    (100, scale100, [[[-148,-974],[173,-972],[611,-976],[392,-1012],[13,-1007]],[[-294,-974],[38,-972],[675,-976],[357,-1013],[-128,-1008]],[[-148,-128],[173,-294],[611,191],[392,675],[13,357]]],
     ["The helmet sits between blue ear pads.","Der Helm sitzt zwischen blauen Ohrmuscheln."],
     ["The two posts carry the motor.","Zwei Stege tragen den Motor."],
     ["Bolt heads disappear.","Schraubenköpfe entfallen."]),
    (200, scale200, [[[-168,-974],[184,-972],[633,-976],[409,-1032],[8,-1027]],[[-316,-974],[47,-972],[699,-976],[373,-1033],[-134,-1028]],[[-168,-134],[184,-316],[633,192],[409,699],[8,373]]],
     ["The working pose leans into the bar.","Die Arbeitshaltung neigt sich zum Quergriff."],
     ["The pale barrel narrows at its lower end.","Der helle Zylinder verjüngt sich unten."],
     ["Seams merge.","Nähte verschmelzen."]),
    (500, scale500, [[[-191,-974],[198,-972],[657,-976],[428,-1051],[4,-1046]],[[-341,-974],[56,-972],[722,-976],[389,-1052],[-142,-1047]],[[-191,-142],[198,-341],[657,191],[428,722],[4,389]]],
     ["The long chisel remains under a yellow block.","Der lange Meißel bleibt unter einem gelben Block."],
     ["Two dark grips cap the tool.","Zwei dunkle Griffe schließen das Gerät ab."],
     ["The vest stripe dissolves.","Der Westenstreifen entfällt."]),
])
