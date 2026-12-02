"""🎨 A white cast extends from an indigo sling over an ochre wool overcoat."""
from brush_page import paint

PALETTE = {
    "coat": ("wool-coat", "yellow-ochre-pale", .82),
    "lapel": ("wool-coat", "yellow-ochre", .65),
    "scarf": ("wool-scarf", "alizarin-pale", .78),
    "pants": ("wool-trouser", "neutral-tint-pale", .74),
    "shoe": ("leather-shoe", "sepia", .49),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .41),
    "sling": ("sling-fabric", "shadow-blue", .68),
    "binding": ("sling-fabric", "neutral-tint", .50),
    "cast": ("fibreglass-cast", "paper", .96),
}


def scale50(p):
    p.pair("trouser-knee", "thigh", "pants", 1.8, (14, 17), (318, 2, 65, 58), (365, 4, 66, 57), (401, 3, 60, 53), (426, 0, 55, 50))
    p.brush("overcoat", "torso", "coat", 5, (17, 22), (-192, 0, 119, 166), (-97, -2, 134, 176), (2, -6, 135, 181), (91, -8, 141, 196), (201, -2, 143, 207), (254, 3, 121, 186), (285, 1, 86, 139))
    p.brush("lapel", "torso", "lapel", 5.3, (12, 15), (61, -113, 23, 29), (108, -119, 26, 34), (167, -117, 25, 32), (242, -73, 17, 21), off=52, glaze=True)
    p.pair("skirt", "thigh", "coat", 3.8, (12, 9), (-100, 2, 109, 91), (-12, 0, 125, 103), (111, 0, 134, 106), (251, 1, 139, 108), (376, 2, 145, 111))
    p.brush("overlap", "pelvis", "coat", 4, (9, 13), (-386, 0, 142, 60), (-282, -1, 140, 70), (-145, 0, 132, 76), (28, 1, 120, 84))
    p.pair("shin", "shank", "pants", 2, (16, 18), (-8, 0, 58, 50), (84, -10, 66, 55), (215, -8, 53, 46), (421, 1, 39, 39))
    p.pair("leather", "foot", "shoe", 2.4, (12, 14), (-18, -78, 33, 40), (20, -52, 42, 45), (96, -9, 40, 50), (150, 13, 31, 46))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-35, 34, 31, 48), (7, 32, 29, 48), (55, 22, 18, 36))
    p.pair("sleeve", "arm", "coat", 5.4, (21, 22), (-6, 0, 62, 59), (71, 2, 67, 62), (181, 3, 58, 53), (306, 0, 46, 43))
    p.brush("free-sleeve", "forearm-l", "coat", 5.6, (16, 17), (-3, 0, 46, 43), (63, 4, 50, 47), (149, 3, 44, 40), (238, 0, 35, 34))
    p.brush("free-hand", "hand-l", "skin", 6.1, (12, 16), (-2, 0, 30, 26), (47, 4, 38, 33), (99, 6, 35, 30), (143, 2, 24, 21))
    p.brush("scarf", "neck", "scarf", 6.5, (10, 14), (-20, 7, 74, 76), (9, 6, 85, 87), (43, 5, 85, 86), (78, 4, 70, 72))
    p.brush("face", "head", "skin", 7, (15, 17), (-68, -36, 45, 43), (-29, -27, 80, 68), (34, -17, 94, 77), (92, -4, 86, 75), (127, 1, 63, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 12), (24, 51, 39, 51), (69, 33, 68, 71), (107, 13, 88, 78), (139, 4, 67, 61))
    p.brush("pouch", "forearm-r", "sling", 9.6, (11, 6), (-43, 2, 24, 27), (-24, 4, 53, 50), (11, 5, 62, 59), (93, 6, 63, 61), (186, 4, 59, 58), (236, 1, 54, 55))
    p.brush("cuff", "forearm-r", "cast", 9.8, (6, 8), (205, -1, 44, 41), (220, -2, 43, 41), (247, -1, 42, 40), (264, 0, 39, 38))
    p.brush("plaster", "hand-r", "cast", 9.8, (6, 8), (-4, 0, 38, 35), (22, 2, 40, 38), (55, 3, 38, 36), (78, 2, 34, 33))
    p.brush("fingertips", "hand-r", "skin", 9.9, (7, 11), (74, 0, 28, 27), (91, 2, 31, 29), (115, 2, 27, 25), (138, 0, 17, 17))
    p.stroke("near-strap","torso","binding",9.5,[(-13,-181,-24,9,13),(67,-155,5,9,13),(152,-157,40,9,13),(241,-134,63,9,13),(316,-67,84,9,13)])
    p.stroke("elbow-strap","torso","binding",9.5,[(-38,-81,-230,9,13),(47,-89,-198,9,13),(155,-114,-162,9,13),(249,-112,-116,9,13),(316,-66,-83,9,13)])
    p.stroke("pouch-edge","forearm-r","binding",9.7,[(-25,-36,-22,5,7),(27,-52,-30,6,7),(131,-53,-31,6,7),(227,-43,-27,5,7)])


def scale100(p):
    p.pair("trouser-knee", "thigh", "pants", 1.8, (16, 18), (321, 2, 65, 58), (373, 4, 65, 57), (425, 0, 56, 50))
    p.brush("overcoat", "torso", "coat", 5, (18, 24), (-193, 0, 120, 166), (-72, -2, 134, 176), (61, -7, 139, 189), (194, -2, 143, 206), (278, 2, 91, 146))
    p.brush("lapel", "torso", "lapel", 5.3, (14, 17), (65, -114, 23, 28), (128, -119, 27, 34), (236, -76, 18, 23), off=52, glaze=True)
    p.pair("skirt", "thigh", "coat", 3.8, (13, 11), (-102, 2, 109, 91), (30, 0, 127, 103), (200, 1, 136, 107), (375, 1, 144, 111))
    p.brush("overlap", "pelvis", "coat", 4, (11, 14), (-385, 0, 142, 61), (-211, 0, 136, 72), (29, 1, 121, 84))
    p.pair("shin", "shank", "pants", 2, (18, 18), (-8, 0, 58, 51), (100, -10, 65, 56), (249, -7, 50, 45), (420, 1, 40, 39))
    p.pair("leather", "foot", "shoe", 2.4, (13, 15), (-18, -78, 33, 40), (32, -45, 42, 46), (149, 14, 32, 46))
    p.pair("toe", "toe", "shoe", 2.5, (12, 14), (-35, 34, 31, 48), (18, 30, 27, 46), (54, 21, 19, 36))
    p.pair("sleeve", "arm", "coat", 5.4, (22, 24), (-6, 0, 62, 59), (85, 2, 67, 62), (202, 2, 55, 50), (304, 0, 46, 43))
    p.brush("free-sleeve", "forearm-l", "coat", 5.6, (17, 18), (-3, 0, 46, 43), (79, 4, 50, 46), (236, 0, 35, 34))
    p.brush("free-hand", "hand-l", "skin", 6.1, (14, 18), (-2, 0, 30, 26), (60, 4, 39, 33), (142, 2, 24, 21))
    p.brush("scarf", "neck", "scarf", 6.5, (12, 15), (-22, 7, 74, 76), (17, 6, 85, 87), (77, 5, 71, 73))
    p.brush("face", "head", "skin", 7, (16, 19), (-67, -35, 45, 43), (-16, -24, 83, 70), (54, -12, 92, 77), (127, 1, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (11, 14), (28, 50, 40, 52), (80, 28, 72, 73), (115, 10, 87, 77), (137, 4, 66, 60))
    p.brush("pouch", "forearm-r", "sling", 9.6, (13, 7), (-42, 2, 24, 27), (-16, 4, 55, 53), (50, 5, 63, 60), (159, 4, 61, 60), (234, 1, 54, 55))
    p.brush("cuff", "forearm-r", "cast", 9.8, (7, 9), (205, -1, 44, 41), (232, -1, 43, 41), (263, 0, 39, 38))
    p.brush("plaster", "hand-r", "cast", 9.8, (8, 9), (-3, 0, 38, 35), (35, 2, 40, 38), (77, 2, 34, 33))
    p.brush("fingertips", "hand-r", "skin", 9.9, (8, 12), (74, 0, 28, 27), (100, 2, 31, 29), (136, 0, 18, 18))
    p.stroke("diagonal","torso","binding",9.5,[(-10,-178,-22,11,14),(129,-156,31,11,14),(245,-133,63,11,14),(316,-68,83,11,14)])
    p.stroke("return","torso","binding",9.5,[(-38,-80,-229,11,14),(115,-105,-177,11,14),(243,-115,-118,11,14),(316,-66,-83,11,14)])


def scale200(p):
    p.pair("trouser-knee", "thigh", "pants", 1.8, (18, 19), (324, 2, 65, 57), (381, 3, 63, 56), (424, 0, 56, 50))
    p.brush("overcoat", "torso", "coat", 5, (21, 25), (-195, 1, 119, 165), (-37, -4, 135, 179), (109, -6, 140, 196), (207, -2, 143, 207), (278, 2, 92, 147))
    p.pair("skirt", "thigh", "coat", 3.8, (15, 13), (-102, 2, 110, 92), (53, 0, 130, 103), (234, 1, 137, 107), (374, 1, 144, 111))
    p.brush("overlap", "pelvis", "coat", 4, (13, 15), (-383, 0, 141, 62), (-168, 0, 133, 76), (27, 1, 120, 83))
    p.pair("shin", "shank", "pants", 2, (19, 20), (-7, 0, 58, 51), (110, -10, 65, 55), (419, 1, 40, 39))
    p.pair("leather", "foot", "shoe", 2.4, (14, 17), (-18, -77, 33, 40), (41, -40, 42, 47), (148, 13, 32, 46))
    p.pair("toe", "toe", "shoe", 2.5, (13, 16), (-35, 34, 31, 48), (24, 28, 26, 45), (52, 21, 19, 35))
    p.pair("sleeve", "arm", "coat", 5.4, (23, 25), (-6, 0, 62, 59), (99, 2, 66, 61), (302, 0, 47, 43))
    p.brush("free-sleeve", "forearm-l", "coat", 5.6, (19, 19), (-3, 0, 46, 43), (89, 3, 49, 46), (234, 0, 36, 34))
    p.brush("free-hand", "hand-l", "skin", 6.1, (16, 19), (-2, 0, 31, 27), (69, 4, 38, 33), (140, 2, 24, 21))
    p.brush("scarf", "neck", "scarf", 6.5, (14, 16), (-22, 7, 74, 75), (25, 5, 86, 87), (75, 4, 71, 73))
    p.brush("face", "head", "skin", 7, (19, 20), (-70, -29, 46, 44), (-6, -22, 85, 71), (67, -9, 90, 77), (125, 1, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (13, 16), (33, 49, 42, 54), (89, 22, 78, 75), (134, 5, 68, 61))
    p.brush("pouch", "forearm-r", "sling", 9.6, (15, 8), (-41, 2, 26, 28), (-8, 4, 58, 55), (98, 5, 63, 61), (233, 1, 54, 55))
    p.brush("cuff", "forearm-r", "cast", 9.8, (8, 11), (204, -1, 44, 41), (239, -1, 42, 40), (261, 0, 39, 38))
    p.brush("plaster", "hand-r", "cast", 9.8, (9, 11), (-3, 0, 38, 35), (43, 2, 39, 37), (76, 2, 34, 33))
    p.brush("fingertips", "hand-r", "skin", 9.9, (10, 13), (73, 0, 28, 27), (107, 2, 30, 28), (135, 0, 19, 18))
    p.stroke("strap","torso","binding",9.5,[(-10,-178,-23,13,15),(151,-157,40,13,15),(314,-65,81,13,15)])
    p.stroke("elbow-strap","torso","binding",9.5,[(-38,-80,-226,13,15),(139,-113,-166,13,15),(314,-66,-81,13,15)])


def scale500(p):
    p.pair("trouser-knee", "thigh", "pants", 1.8, (19, 20), (327, 2, 65, 57), (387, 3, 62, 55), (422, 0, 56, 50))
    p.brush("overcoat", "torso", "coat", 5, (23, 27), (-197, 1, 119, 165), (-18, -4, 134, 180), (148, -4, 142, 201), (215, 0, 141, 204), (275, 2, 95, 147))
    p.pair("skirt", "thigh", "coat", 3.8, (17, 15), (-104, 2, 110, 91), (73, 1, 130, 104), (252, 1, 138, 108), (372, 1, 143, 110))
    p.brush("overlap", "pelvis", "coat", 4, (15, 17), (-380, 0, 141, 63), (-159, 0, 133, 77), (25, 1, 120, 83))
    p.pair("shin", "shank", "pants", 2, (21, 22), (-7, 0, 58, 51), (119, -9, 64, 55), (417, 1, 40, 40))
    p.pair("leather", "foot", "shoe", 2.4, (16, 18), (-19, -77, 34, 41), (48, -37, 43, 47), (148, 13, 33, 47), (212, 40, 27, 40), (235, 47, 19, 33))
    p.pair("sleeve", "arm", "coat", 5.4, (25, 26), (-6, 0, 62, 59), (113, 2, 66, 61), (300, 0, 47, 44))
    p.brush("free-sleeve", "forearm-l", "coat", 5.6, (20, 21), (-3, 0, 46, 43), (97, 3, 49, 46), (231, 0, 36, 34))
    p.brush("free-hand", "hand-l", "skin", 6.1, (17, 21), (-2, 0, 31, 27), (75, 4, 38, 33), (138, 2, 25, 22))
    p.brush("scarf", "neck", "scarf", 6.5, (15, 18), (-23, 7, 74, 76), (34, 5, 84, 86), (73, 4, 72, 73))
    p.brush("face", "head", "skin", 7, (22, 21), (-75, -23, 46, 44), (1, -19, 85, 71), (75, -6, 89, 77), (123, 1, 66, 61))
    p.brush("hair", "head", "hair", 7.3, (14, 18), (40, 49, 43, 54), (96, 19, 80, 77), (132, 5, 68, 61))
    p.brush("pouch", "forearm-r", "sling", 9.6, (17, 10), (-39, 2, 27, 29), (8, 4, 60, 56), (133, 4, 62, 60), (232, 1, 54, 55))
    p.brush("cuff", "forearm-r", "cast", 9.8, (9, 12), (204, -1, 44, 41), (244, -1, 42, 40), (335, 0, 36, 34))
    p.brush("fingertips", "hand-r", "skin", 9.9, (12, 14), (69, 0, 29, 27), (110, 2, 30, 28), (132, 0, 20, 19))
    p.stroke("strap","torso","binding",9.5,[(-10,-177,-23,16,17),(154,-156,40,16,17),(311,-68,80,16,17)])


paint("person-with-arm-sling", PALETTE, "toe-r",
      ["A white cast emerges from navy cloth against ochre wool.","Ein weißer Gips tritt aus marineblauem Stoff vor ockerfarbener Wolle."],
      ["The support strap crosses from the neck to the right elbow while the left arm swings.","Der Tragegurt führt vom Nacken zum rechten Ellbogen, während der linke Arm schwingt."], [
    (50, scale50, [[[-197,-6],[17,0],[281,-9],[140,-37],[-132,-27]],[[-242,-6],[15,1],[247,-10],[111,-38],[-167,-28]],[[-198,-153],[29,-222],[278,-163],[152,-10],[-136,23]]],
     ["A narrow binding defines the sling lip.","Eine schmale Einfassung zeichnet die Taschenkante."],
     ["The cast carries a separate patch of skin at the fingertips.","Ein eigener Hautfleck zeigt die Fingerkuppen vor dem Gips."],
     ["The weave dissolves.","Das Gewebe entfällt."]),
    (100, scale100, [[[-208,-10],[26,0],[291,-14],[128,-52],[-144,-38]],[[-253,-9],[25,1],[257,-15],[100,-52],[-179,-39]],[[-209,-163],[41,-233],[288,-176],[138,3],[-149,36]]],
     ["A navy cradle extends to the white wrist.","Eine marineblaue Wiege reicht bis zum weißen Handgelenk."],
     ["The strap reads across the lapel.","Der Gurt liegt sichtbar auf dem Revers."],
     ["Seam stitches merge.","Nahtstiche entfallen."]),
    (200, scale200, [[[-221,-15],[39,0],[305,-20],[114,-76],[-160,-54]],[[-268,-14],[38,1],[271,-22],[86,-76],[-194,-55]],[[-223,-177],[54,-247],[303,-189],[124,17],[-163,49]]],
     ["The ochre coat opens over the walking knees.","Der ockerfarbene Mantel öffnet sich über den schreitenden Knien."],
     ["A dark diagonal holds the sling.","Eine dunkle Diagonale hält die Schlinge."],
     ["The lip binding disappears.","Die Einfassung entfällt."]),
    (500, scale500, [[[-239,-24],[54,0],[323,-32],[99,-111],[-178,-79]],[[-286,-23],[53,1],[289,-34],[71,-113],[-211,-79]],[[-242,-195],[72,-265],[321,-205],[106,33],[-184,67]]],
     ["A blue arm and white cast cross a long pale coat.","Ein blauer Arm und weißer Gips kreuzen einen langen hellen Mantel."],
     ["The far arm stays free.","Der ferne Arm bleibt frei."],
     ["Lapel seams disappear.","Reversnähte entfallen."]),
])
