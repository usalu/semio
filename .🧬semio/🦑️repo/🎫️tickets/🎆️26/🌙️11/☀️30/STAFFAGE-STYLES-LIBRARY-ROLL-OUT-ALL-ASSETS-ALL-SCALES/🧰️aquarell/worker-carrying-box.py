"""🎨 An ochre taped carton carried in gloved hands beneath a pale hard hat."""
from brush_page import paint

PALETTE = {
    "vest": ("hi-vis-polyester", "sap-green-pale", .84),
    "trim": ("retroreflective", "paper", .93),
    "shirt": ("tee-cotton", "ultramarine-pale", .81),
    "pant": ("cotton-clothing", "neutral-tint-pale", .77),
    "sole": ("leather-shoe", "sepia", .49),
    "glove": ("glove", "burnt-sienna", .65),
    "skin": ("skin", "burnt-sienna-pale", .81),
    "hat": ("hdpe-shell", "yellow-ochre-pale", .87),
    "kraft": ("cardboard", "yellow-ochre-pale", .83),
    "tape": ("cardboard", "burnt-sienna-pale", .82),
    "label": ("cardboard", "paper", .93),
}


def scale50(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-95, -7, 109, 169), (-7, -10, 125, 183), (229, -12, 143, 194), (389, -5, 135, 187), (475, 1, 77, 105))
    p.brush("band", "torso", "trim", 5.2, (6,8), (65, -10, 128, 183), (89, -11, 130, 185), (113, -11, 131, 186))
    p.brush("seat", "pelvis", "pant", 3.2, (12,17), (-114, 10, 95, 142), (-39, 7, 121, 160), (77, 1, 105, 149))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-17, 0, 87, 82), (76, 0, 98, 87), (212, 0, 84, 72), (401, 0, 59, 53))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-7, 0, 57, 51), (87, -12, 67, 57), (220, -7, 54, 46), (411, 1, 41, 40))
    p.pair("boot", "foot", "sole", 3, (11,14), (-66, -50, 33, 40), (3, -31, 55, 50), (68, -44, 45, 54), (134, -57, 32, 51))
    p.pair("toe", "toe", "sole", 3.2, (8,12), (-20, 34, 30, 51), (27, 30, 27, 50), (79, 22, 18, 37))
    p.pair("upper", "upper-arm", "shirt", 5.3, (14,18), (-11, 0, 63, 58), (74, 0, 66, 61), (171, 0, 58, 53), (299, 0, 45, 43))
    p.pair("forearm", "forearm", "skin", 5.5, (12,16), (-8, 0, 43, 40), (67, 4, 51, 44), (153, 3, 41, 35), (259, 0, 29, 28))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-7, 0, 30, 28), (27, 4, 36, 37), (71, 9, 35, 38), (119, 13, 22, 28))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-37, -21, 56, 54), (31, -15, 52, 49), (113, -10, 49, 47))
    p.brush("face", "head", "skin", 7, (11,15), (-27, -32, 41, 44), (40, -54, 67, 62), (113, -36, 88, 75), (166, -15, 87, 75), (203, -5, 63, 62))
    p.brush("helmet", "head", "hat", 7.3, (7,12), (144, -20, 104, 93), (155, -23, 118, 101), (173, -10, 100, 93), (219, 2, 90, 85), (253, 8, 51, 55))
    p.upright("carton","box-r","kraft",6.4,[(0,-235,217,145,194,12),(0,-225,217,150,200,17),(0,56,217,150,200,17),(0,65,217,146,197,13)])
    p.upright("tape","box-r","tape",6.5,[(0,65,217,23,196,10),(0,68,217,25,198,12)])
    p.upright("sticker","box-r","label",6.5,[(64,-71,417,34,2,6),(64,-27,417,34,2,6)])


def scale100(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-95, -7, 111, 171), (56, -11, 130, 187), (342, -7, 139, 191), (475, 1, 79, 107))
    p.brush("band", "torso", "trim", 5.2, (6,8), (64, -10, 129, 184), (96, -11, 132, 187), (114, -11, 132, 187))
    p.brush("seat", "pelvis", "pant", 3.2, (12,17), (-113, 10, 96, 144), (-17, 5, 122, 161), (77, 1, 106, 150))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-17, 0, 88, 83), (103, 0, 97, 86), (402, 0, 60, 53))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-7, 0, 58, 52), (109, -11, 67, 57), (411, 1, 42, 40))
    p.pair("boot", "foot", "sole", 3, (11,14), (-65, -50, 34, 41), (25, -34, 55, 51), (133, -57, 33, 51))
    p.pair("toe", "toe", "sole", 3.2, (8,12), (-20, 34, 31, 52), (37, 29, 26, 49), (79, 22, 19, 37))
    p.pair("upper", "upper-arm", "shirt", 5.3, (14,18), (-11, 0, 64, 59), (96, 0, 65, 60), (299, 0, 46, 43))
    p.pair("forearm", "forearm", "skin", 5.5, (12,16), (-7, 0, 44, 41), (89, 4, 50, 44), (259, 0, 30, 28))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-6, 0, 31, 29), (43, 6, 37, 38), (119, 13, 23, 28))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-36, -21, 57, 55), (46, -14, 52, 50), (113, -10, 50, 48))
    p.brush("face", "head", "skin", 7, (11,15), (-26, -32, 42, 45), (63, -48, 76, 67), (141, -24, 89, 77), (202, -5, 64, 62))
    p.brush("helmet", "head", "hat", 7.3, (7,12), (145, -20, 105, 94), (159, -22, 118, 101), (190, -5, 97, 92), (252, 8, 53, 56))
    p.upright("carton","box-r","kraft",6.4,[(0,-235,217,145,194,11),(0,-222,217,150,200,16),(0,52,217,150,200,16),(0,65,217,146,197,12)])
    p.upright("tape","box-r","tape",6.5,[(0,65,217,25,196,9),(0,69,217,27,198,11)])
    p.upright("sticker","box-r","label",6.5,[(64,-74,417,36,3,6),(64,-26,417,36,3,6)])


def scale200(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-92, -7, 113, 173), (133, -12, 137, 191), (386, -6, 135, 186), (473, 1, 81, 109))
    p.brush("band", "torso", "trim", 5.2, (6,8), (63, -10, 130, 185), (115, -11, 133, 188))
    p.brush("seat", "pelvis", "pant", 3.2, (12,17), (-111, 9, 98, 146), (2, 4, 122, 162), (76, 1, 107, 151))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-16, 0, 89, 84), (134, 0, 93, 82), (401, 0, 61, 54))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-6, 0, 59, 53), (135, -10, 65, 56), (410, 1, 43, 41))
    p.pair("boot", "foot", "sole", 3, (11,14), (-64, -49, 35, 42), (43, -37, 54, 52), (132, -56, 34, 51))
    p.pair("toe", "toe", "sole", 3.2, (8,12), (-19, 34, 32, 52), (46, 27, 25, 48), (78, 22, 19, 38))
    p.pair("upper", "upper-arm", "shirt", 5.3, (14,18), (-10, 0, 65, 60), (121, 0, 63, 58), (298, 0, 47, 44))
    p.pair("forearm", "forearm", "skin", 5.5, (12,16), (-6, 0, 45, 42), (111, 3, 48, 43), (258, 0, 31, 29))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-5, 0, 32, 30), (60, 8, 36, 39), (118, 13, 24, 29))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-35, -20, 58, 56), (61, -12, 52, 50), (112, -10, 51, 48))
    p.brush("face", "head", "skin", 7, (11,15), (-25, -31, 44, 46), (88, -42, 82, 71), (157, -18, 88, 76), (201, -5, 65, 63))
    p.brush("helmet", "head", "hat", 7.3, (7,12), (147, -19, 106, 94), (164, -21, 117, 101), (209, 0, 94, 89), (250, 8, 55, 58))
    p.upright("carton","box-r","kraft",6.4,[(0,-235,217,145,194,10),(0,-216,217,150,200,15),(0,48,217,150,200,15),(0,65,217,146,196,11)])
    p.upright("tape","box-r","tape",6.5,[(0,65,217,27,195,9),(0,70,217,29,198,10)])


def scale500(p):
    p.brush("vest", "torso", "vest", 5, (15,21), (-89, -6, 115, 175), (191, -12, 141, 193), (411, -4, 128, 178), (471, 1, 84, 112))
    p.brush("seat", "pelvis", "pant", 3.2, (12,17), (-109, 9, 100, 148), (18, 3, 121, 161), (74, 1, 109, 152))
    p.pair("thigh", "thigh", "pant", 2.4, (15,19), (-15, 0, 90, 85), (158, 0, 91, 79), (399, 0, 63, 56))
    p.pair("shin", "shank", "pant", 2.7, (13,18), (-5, 0, 60, 54), (154, -8, 64, 55), (408, 1, 44, 42))
    p.pair("boot", "foot", "sole", 3, (11,14), (-63, -48, 36, 43), (56, -40, 51, 53), (131, -56, 35, 52))
    p.pair("toe", "toe", "sole", 3.2, (8,12), (-18, 35, 33, 53), (77, 22, 20, 39))
    p.pair("upper", "upper-arm", "shirt", 5.3, (14,18), (-9, 0, 66, 61), (143, 0, 61, 56), (297, 0, 48, 45))
    p.pair("forearm", "forearm", "skin", 5.5, (12,16), (-5, 0, 46, 43), (129, 3, 47, 42), (256, 0, 32, 30))
    p.pair("glove", "hand", "glove", 6.7, (10,13), (-4, 0, 33, 31), (75, 9, 35, 38), (117, 12, 25, 30))
    p.brush("neck", "neck", "skin", 6.5, (11,15), (-34, -19, 59, 57), (111, -10, 52, 49))
    p.brush("face", "head", "skin", 7, (11,15), (-24, -30, 45, 47), (112, -35, 87, 75), (199, -5, 67, 64))
    p.brush("helmet", "head", "hat", 7.3, (7,12), (149, -18, 107, 95), (172, -20, 115, 100), (249, 7, 57, 60))
    p.upright("carton","box-r","kraft",6.4,[(0,-235,217,145,193,9),(0,-206,217,150,200,14),(0,39,217,150,200,14),(0,65,217,146,195,10)])


paint("worker-carrying-box", PALETTE, "pelvis",
      ["A green safety vest stands behind a sealed ochre carton.","Eine grüne Warnweste steht hinter einem verschlossenen ockerfarbenen Karton."],
      ["The gloves meet opposite ends of the load.","Die Handschuhe treffen auf die gegenüberliegenden Enden der Last."], [
    (50, scale50, [[[-176,-943],[33,-941],[263,-945],[148,-967],[-71,-962]],[[-253,-943],[-2,-941],[252,-945],[125,-968],[-127,-963]],[[-176,-127],[33,-253],[263,0],[148,252],[-71,125]]],
     ["A narrow tape strip crosses the carton lid.","Ein schmaler Klebestreifen quert den Deckel."],
     ["A paper label sits on one end.","Ein Papieretikett sitzt auf einer Stirnseite."],
     ["Fine print disappears.","Kleindruck entfällt."]),
    (100, scale100, [[[-190,-943],[42,-941],[277,-945],[160,-982],[-74,-977]],[[-268,-943],[3,-941],[267,-945],[135,-983],[-132,-978]],[[-190,-132],[42,-268],[277,0],[160,267],[-74,135]]],
     ["The load shifts with the carrying wrist.","Die Last folgt dem tragenden Handgelenk."],
     ["The helmet brim catches pale light.","Der Helmschirm fängt helles Licht."],
     ["The label loses its lettering.","Die Schrift im Etikett entfällt."]),
    (200, scale200, [[[-211,-943],[54,-941],[299,-945],[177,-1001],[-78,-996]],[[-289,-943],[9,-941],[289,-945],[149,-1002],[-140,-997]],[[-211,-140],[54,-289],[299,0],[177,289],[-78,149]]],
     ["The carton stays angular between the gloves.","Der Karton bleibt zwischen den Handschuhen kantig."],
     ["The tape broadens to one wash.","Das Klebeband wird zu einer Lasur."],
     ["The label fades.","Das Etikett verschwindet."]),
    (500, scale500, [[[-234,-943],[68,-941],[322,-945],[195,-1020],[-83,-1015]],[[-311,-943],[16,-941],[313,-945],[165,-1021],[-147,-1016]],[[-234,-147],[68,-311],[322,1],[195,313],[-83,165]]],
     ["The worker carries a single ochre block.","Die Figur trägt einen ockerfarbenen Block."],
     ["The legs step beneath the load.","Die Beine schreiten unter der Last."],
     ["Tape and label dissolve.","Klebeband und Etikett entfallen."]),
])
