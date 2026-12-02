"""🎨 Figure in a cornflower fleece stirring a steel pot on a pale timber unit."""
from brush_page import paint

PALETTE = {
    "fleece": ("fleece-sweatshirt", "ultramarine-pale", .79),
    "blue": ("fleece-sweatshirt", "ultramarine", .48),
    "denim": ("denim", "neutral-tint-pale", .76),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .36),
    "canvas": ("canvas-sneaker", "paper", .95),
    "wood": ("laminate-chipboard", "yellow-ochre-pale", .85),
    "edge": ("laminate-chipboard", "yellow-ochre", .65),
    "hob": ("glass-ceramic", "neutral-tint", .46),
    "pot": ("stainless-steel-pot", "neutral-tint-pale", .77),
    "water": ("water", "shadow-blue", .78),
    "spoon": ("beech-wood", "burnt-sienna-pale", .82),
}


def scale50(p):
    p.brush("fleece", "torso", "fleece", 5, (17, 26), (-75, 4, 104, 161), (-12, 0, 118, 166), (106, -3, 112, 151), (239, -12, 116, 157), (351, -10, 109, 155), (409, -2, 88, 133))
    p.brush("hood", "torso", "fleece", 5.3, (20, 21), (257, 49, 59, 101), (321, 58, 66, 106), (376, 43, 60, 101), (412, 15, 51, 81))
    p.brush("indigo-pool", "torso", "blue", 5.6, (19, 28), (-44, 53, 36, 49), (61, 66, 45, 56), (169, 62, 43, 55), (301, 48, 36, 50), off=-79, glaze=True)
    p.brush("throat", "neck", "skin", 6, (14, 17), (-34, 0, 49, 51), (35, 3, 51, 53), (91, -2, 47, 51))
    p.brush("face", "head", "skin", 6.7, (16, 18), (-62, -27, 46, 43), (-21, -22, 78, 66), (38, -18, 91, 75), (88, -5, 84, 73), (115, 1, 71, 63))
    p.brush("pinned-hair", "head", "hair", 7, (11, 15), (31, 53, 33, 50), (68, 29, 67, 73), (107, 8, 86, 78), (137, 8, 66, 61))
    p.brush("bun", "head", "hair", 7.1, (12, 15), (49, 78, 36, 36), (70, 83, 42, 38), (86, 79, 31, 31))
    p.brush("waist", "pelvis", "denim", 4, (21, 23), (-67, 5, 106, 138), (-2, 2, 114, 147), (69, 0, 98, 133))
    p.pair("jeans", "thigh", "denim", 2, (24, 23), (1, 0, 93, 81), (91, 3, 96, 81), (218, 5, 82, 69), (392, 4, 62, 55))
    p.pair("calves", "shank", "denim", 2.2, (19, 22), (-2, 1, 61, 55), (87, -13, 70, 59), (223, -14, 57, 51), (381, 0, 44, 43))
    p.pair("lace-ups", "toe", "canvas", 2.4, (15, 13), (-176, 42, 40, 36), (-126, 54, 49, 44), (-40, 40, 39, 48), (25, 29, 28, 47), (58, 21, 19, 37))
    p.pair("sleeves", "arm", "fleece", 3, (28, 21), (2, 0, 62, 56), (64, 2, 67, 59), (160, 3, 56, 51), (291, 1, 45, 42))
    p.pair("cuffs", "forearm", "fleece", 3.2, (18, 15), (1, 0, 46, 43), (66, 5, 52, 47), (153, 3, 43, 39), (224, 0, 36, 34))
    p.pair("stirring-grip", "hand", "skin", 6.2, (14, 20), (1, 0, 31, 29), (54, 5, 39, 34), (106, 7, 37, 32), (154, 3, 23, 22))
    p.brush("beech-spoon", "spoon", "spoon", 8, (4, 6), (-62, 1, 5, 6), (-21, 0, 7, 7), (85, 1, 6, 6), (155, 1, 5, 6))
    p.brush("spoon-bowl", "spoon", "spoon", 8, (5, 7), (151, 1, 6, 9), (174, 3, 9, 20), (195, 2, 8, 23), (211, 0, 5, 14))
    p.upright("toe-kick","counter","edge",1,[(318,2,0,241,269,6),(318,136,0,246,274,6)])
    p.upright("cabinet","counter","wood",1.3,[(315,139,0,275,288,8),(313,158,0,281,296,8),(313,472,0,283,298,8),(311,855,0,279,296,8)])
    p.upright("worktop","counter","edge",1.6,[(299,853,0,296,297,8),(299,886,0,299,300,8),(300,899,0,296,298,8)])
    p.upright("hob","counter","hob",1.9,[(295,899,0,255,269,8),(295,908,0,254,268,8)])
    p.upright("stockpot","pot","pot",3,[(0,1,0,96,95,2),(0,15,0,108,108,2),(2,82,0,109,110,2),(0,128,0,111,111,2)])
    p.upright("water-light","pot","water",3.3,[(0,127,0,104,105,2),(0,129,0,104,104,2)])
    for side in (-1,1):
        p.stroke("pot-handle-"+("left" if side < 0 else "right"),"pot","pot",3.4,[(-41,83,101*side,9,9),(-36,91,138*side,9,10),(33,92,141*side,9,10),(40,82,101*side,9,9)])
    for h in (342,616,789):
        p.pencil_mm("drawer-handle-"+str(h),"counter",[(19,h,-89),(12,h-5,0),(19,h,93)],4)
    p.pencil_mm("hood-tie","torso",[(381,-99,-46),(308,-128,-42),(234,-121,-44)])


def scale100(p):
    p.brush("blue-smock", "torso", "fleece", 5, (31, 36), (-66, 3, 108, 161), (64, 0, 117, 164), (211, -9, 117, 156), (389, -4, 97, 142))
    p.brush("hood-roll", "torso", "fleece", 5.3, (32, 30), (283, 53, 65, 103), (365, 45, 66, 106), (401, 22, 55, 89))
    p.brush("flank", "torso", "blue", 5.6, (31, 38), (-33, 50, 43, 52), (96, 64, 47, 58), (275, 51, 42, 55), off=-77, glaze=True)
    p.brush("head-neck", "head", "skin", 6.7, (33, 28), (-116, 0, 48, 52), (-33, -19, 79, 67), (65, -12, 91, 76), (102, -1, 76, 67))
    p.brush("hair", "head", "hair", 7, (18, 24), (52, 42, 54, 65), (98, 11, 89, 80), (124, 8, 76, 68))
    p.brush("hair-knot", "head", "hair", 7.2, (17, 22), (53, 79, 42, 39), (75, 81, 39, 36))
    p.brush("waist", "pelvis", "denim", 4, (34, 35), (-53, 5, 110, 142), (51, 0, 103, 136))
    p.pair("thigh", "thigh", "denim", 2, (36, 34), (16, 0, 97, 83), (157, 3, 91, 77), (375, 4, 66, 58))
    p.pair("shin", "shank", "denim", 2.2, (29, 31), (11, 0, 65, 58), (129, -11, 71, 60), (364, 0, 47, 45))
    p.pair("trainers", "toe", "canvas", 2.4, (28, 23), (-158, 43, 44, 39), (-58, 45, 45, 49), (44, 25, 24, 43))
    p.pair("upper", "arm", "fleece", 3, (41, 32), (15, 0, 65, 59), (116, 2, 61, 56), (275, 1, 50, 45))
    p.pair("forearm", "forearm", "fleece", 3.2, (28, 27), (11, 0, 50, 46), (94, 4, 51, 47), (210, 0, 39, 36))
    p.pair("hand", "hand", "skin", 6.2, (22, 30), (10, 0, 35, 32), (79, 6, 40, 35), (140, 4, 28, 24))
    p.brush("spoon", "spoon", "spoon", 8, (7, 10), (-54, 1, 8, 8), (110, 1, 8, 8), (170, 2, 11, 22), (201, 1, 8, 18))
    p.upright("plinth","counter","edge",1,[(316,2,0,247,273,6),(315,139,0,250,276,6)])
    p.upright("cabinet","counter","wood",1.3,[(312,136,0,278,294,7),(312,456,0,283,298,7),(311,864,0,281,297,7)])
    p.upright("worktop","counter","edge",1.6,[(299,851,0,298,297,7),(300,899,0,298,299,7)])
    p.upright("hob","counter","hob",1.9,[(294,897,0,257,269,7),(295,910,0,256,268,7)])
    p.upright("pot","pot","pot",3,[(0,2,0,99,99,2),(1,23,0,110,109,2),(0,129,0,111,111,2)])
    p.upright("water","pot","water",3.3,[(0,128,0,105,105,2),(0,131,0,104,105,2)])
    for side in (-1,1):
        p.stroke("pot-ear-"+("left" if side < 0 else "right"),"pot","pot",3.4,[(-38,84,102*side,13,12),(1,94,141*side,13,13),(37,84,102*side,13,12)])
    p.pencil_mm("drawer","counter",[(23,610,-246),(18,607,0),(24,612,248)],4)


def scale200(p):
    p.brush("hoodie", "torso", "fleece", 5, (48, 52), (-86, 5, 114, 163), (151, -5, 119, 160), (374, -5, 102, 147))
    p.brush("blue-flush", "torso", "blue", 5.5, (51, 65), (-16, 46, 49, 57), (231, 55, 50, 60), off=-74, glaze=True)
    p.brush("face", "head", "skin", 6.7, (49, 38), (-97, -3, 55, 55), (16, -15, 89, 74), (77, -5, 86, 74))
    p.brush("hair", "head", "hair", 7, (28, 38), (62, 38, 66, 70), (112, 11, 84, 78))
    p.pair("thighs", "thigh", "denim", 2, (54, 53), (28, 0, 99, 85), (354, 4, 70, 62))
    p.pair("shins", "shank", "denim", 2.2, (42, 48), (24, -2, 68, 60), (137, -11, 72, 61), (343, 0, 51, 48))
    p.pair("shoes", "toe", "canvas", 2.4, (47, 38), (-139, 42, 45, 43), (27, 30, 30, 46))
    p.pair("upper-arms", "arm", "fleece", 3, (55, 49), (29, 0, 68, 61), (253, 0, 53, 48))
    p.pair("turning-arms", "forearm", "fleece", 3.2, (42, 52), (25, 0, 54, 48), (208, 1, 40, 38), (354, 5, 36, 32))
    p.brush("spoon-stroke", "spoon", "spoon", 8, (13, 16), (-44, 1, 12, 11), (132, 1, 12, 15), (188, 2, 14, 24))
    p.upright("base-unit","counter","wood",1.3,[(307,3,0,266,280,6),(309,149,0,281,294,6),(307,850,0,285,297,6)])
    p.upright("dark-hob","counter","hob",1.8,[(299,849,0,298,297,6),(299,909,0,299,299,6)])
    p.upright("steel-pot","pot","pot",3,[(0,3,0,101,100,2),(0,128,0,112,112,2)])
    p.upright("cabinet-edge","counter","edge",1.6,[(282,52,-274,244,20,5),(279,788,-275,248,20,5)],True)


def scale500(p):
    p.brush("cook", "torso", "fleece", 5, (78, 76), (-115, 6, 117, 162), (119, -3, 123, 164), (351, -4, 106, 148))
    p.brush("blue-drop", "torso", "blue", 5.6, (78, 85), (-45, 41, 54, 60), (198, 50, 54, 64), off=-70, glaze=True)
    p.brush("hair-and-face", "head", "hair", 7, (68, 65), (-75, -11, 63, 61), (26, -9, 93, 77), (88, 2, 89, 77))
    p.pair("upper-legs", "thigh", "denim", 2, (79, 78), (43, 0, 101, 87), (331, 3, 74, 65))
    p.pair("lower-legs", "shank", "denim", 2, (62, 74), (42, -5, 71, 62), (321, 0, 55, 51))
    p.pair("feet", "toe", "canvas", 2.4, (64, 51), (-120, 42, 45, 45), (13, 32, 33, 48))
    p.pair("shoulders", "arm", "fleece", 3, (72, 73), (43, 0, 70, 63), (231, 0, 57, 51))
    p.pair("wrists", "forearm", "fleece", 3.2, (60, 77), (41, 0, 56, 50), (329, 4, 41, 36))
    p.brush("ladle", "spoon", "spoon", 8, (20, 25), (-34, 1, 16, 15), (174, 2, 18, 24))
    p.upright("kitchen-unit","counter","wood",1.3,[(302,3,0,280,286,5),(302,839,0,292,296,5)])
    p.upright("hob-band","counter","hob",1.8,[(298,837,0,297,297,5),(299,909,0,299,300,5)])
    p.upright("pot-blot","pot","pot",3,[(0,4,0,102,102,2),(0,128,0,113,113,2)])


paint("person-cooking", PALETTE, "counter",
      ["Hand-painted kitchen study with a blue fleece, steel stockpot and beech spoon.","Handgemalte Küchenstudie mit blauem Fleece, Stahltopf und Buchenlöffel."],
      ["A 1.69 m cook stands at a 0.90 m hob with a 22 cm pot.","Eine 1,69 m grosse Köchin steht an einem 0,90 m hohen Herd mit einem 22 cm breiten Topf."], [
    (50, scale50, [[[-156,-3],[145,1],[651,-4],[811,-11],[629,-30],[-88,-23]],[[-272,-4],[-16,0],[297,-5],[198,-30],[-189,-25]],[[185,-205],[437,-314],[879,-281],[913,-208],[539,-229],[229,-163]]],
     ["A pale cabinet frames the pot while a blue sleeve turns the spoon.","Ein heller Unterschrank rahmt den Topf, während der blaue Ärmel den Löffel dreht."],
     ["A cool water wash sits below the steel lip. The drawer pulls and bun carry small graphite accents.","Eine kühle Wasserlasur liegt unter dem Stahlrand. Schubladengriffe und Haarknoten tragen kleine Graphitakzente."],
     ["Individual glass reflections and hair strands dissolve.","Einzelne Glasreflexe und Haarsträhnen lösen sich auf."]),
    (100, scale100, [[[-164,-7],[174,0],[693,-7],[822,-18],[606,-51],[-103,-37]],[[-285,-7],[-4,0],[305,-11],[184,-49],[-205,-39]],[[174,-213],[455,-326],[888,-294],[919,-203],[539,-217],[219,-151]]],
     ["A dark hob level separates the pale cabinet from the pot.","Eine dunkle Herdplatte trennt hellen Unterschrank und Topf."],
     ["The drawer faces share one wash and a handle pair identifies the pot.","Eine Lasur verbindet die Schubladenfronten. Zwei Griffe kennzeichnen den Topf."],
     ["The small spoon hollow and shoe laces disappear.","Löffelmulde und Schnürsenkel entfallen."]),
    (200, scale200, [[[-179,-13],[191,0],[835,-22],[581,-85],[-112,-62]],[[-297,-16],[15,0],[316,-27],[176,-85],[-221,-66]],[[162,-226],[478,-339],[901,-302],[932,-191],[557,-206],[201,-142]]],
     ["The cook, cabinet and steel pot each read as a single mass.","Köchin, Unterschrank und Stahltopf erscheinen als einzelne Massen."],
     ["The spoon becomes a broad beech stroke and the cabinet keeps one shadow edge.","Der Löffel wird zum breiten Buchenstrich und der Unterschrank behält eine Schattenkante."],
     ["Bun, drawer pulls and the water highlight disappear.","Haarknoten, Schubladengriffe und Wasserlicht entfallen."]),
    (500, scale500, [[[-194,-23],[209,0],[851,-38],[557,-133],[-129,-98]],[[-311,-28],[29,0],[332,-46],[156,-135],[-241,-101]],[[145,-244],[493,-356],[917,-317],[947,-177],[569,-196],[182,-131]]],
     ["A blue figure tips a beech mark over the grey pot.","Eine blaue Figur neigt einen Buchenstrich über den grauen Topf."],
     ["Worktop and hob form one dark band. The pot rests on its own movable support.","Arbeitsplatte und Kochfeld bilden ein dunkles Band. Der Topf bleibt auf seinem eigenen Träger."],
     ["Handles, wooden joints and cuffs disappear.","Griffe, Holzverbindungen und Bündchen entfallen."]),
])
