"""🎨 A russet swimsuit lies against a blue-striped terry towel."""
from brush_page import paint

PALETTE = {
    "cloth": ("cotton-terry", "ultramarine-pale", .83),
    "band": ("cotton-terry", "shadow-blue", .78),
    "suit": ("lycra-swimsuit", "alizarin-pale", .82),
    "edge": ("lycra-swimsuit", "alizarin", .66),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .47),
}


def scale50(p):
    p.brush("brief", "pelvis", "suit", 3, (12,15), (-109, 4, 91, 130), (-48, 7, 111, 149), (25, 1, 103, 145), (76, -3, 92, 127))
    p.brush("waist", "lumbar", "suit", 3.3, (14,17), (-34, -7, 89, 126), (43, -9, 99, 129), (133, -15, 109, 142), (166, -14, 99, 135))
    p.brush("chest", "torso", "suit", 4, (14,16), (-24, -15, 98, 140), (43, -19, 116, 153), (123, -22, 122, 165), (219, -13, 104, 154), (278, -8, 58, 100))
    p.pair("thigh", "thigh", "skin", 2.4, (15,19), (-11, 3, 78, 72), (73, 1, 87, 74), (213, 0, 74, 60), (397, 0, 48, 46))
    p.pair("shin", "shank", "skin", 2.6, (12,18), (-6, 0, 48, 45), (74, -10, 58, 50), (207, -6, 45, 38), (389, 0, 27, 29))
    p.pair("foot", "foot", "skin", 3, (9,12), (-19, -45, 24, 28), (20, -34, 32, 34), (97, -5, 32, 43), (154, 8, 19, 40))
    p.pair("toes", "toe", "skin", 3.1, (7,9), (-49, 4, 16, 39), (-18, 4, 18, 40), (13, 2, 12, 28))
    p.pair("arm", "arm", "skin", 4.3, (13,16), (-9, 1, 56, 52), (66, 2, 55, 48), (180, 1, 45, 41), (301, 0, 34, 32))
    p.pair("forearm", "forearm", "skin", 4.6, (11,15), (-6, 0, 34, 32), (53, 3, 43, 38), (136, 2, 34, 31), (234, 0, 24, 24))
    p.pair("hand", "hand", "skin", 4.8, (9,12), (-3, 0, 23, 26), (35, 3, 29, 35), (79, 5, 26, 30), (134, 4, 13, 17))
    p.brush("neck", "neck", "skin", 5, (10,13), (-35, -18, 48, 48), (27, -8, 45, 44), (96, 0, 43, 41))
    p.brush("face", "head", "skin", 6, (11,15), (-68, -35, 35, 40), (-28, -25, 71, 62), (41, -15, 89, 73), (90, -7, 84, 72), (129, 0, 54, 55))
    p.brush("hair", "head", "hair", 6.1, (10,14), (3, 46, 36, 46), (49, 40, 58, 61), (96, 21, 78, 70), (138, 5, 56, 58))
    p.upright("terry","towel","cloth",.7,[(900,0,0,890,444,14),(900,4,0,899,450,18),(900,10,0,895,447,17)])
    p.upright("end-band","towel","band",.9,[(1707,10,0,28,443,14),(1707,13,0,29,445,15)])
    p.upright("lower-band","towel","band",.9,[(1639,10,0,11,443,14),(1639,13,0,12,444,15)])


def scale100(p):
    p.brush("brief", "pelvis", "suit", 3, (12,15), (-108, 4, 91, 131), (-27, 6, 111, 150), (74, -3, 94, 129))
    p.brush("waist", "lumbar", "suit", 3.3, (14,17), (-34, -7, 90, 127), (74, -11, 103, 134), (164, -14, 100, 136))
    p.brush("chest", "torso", "suit", 4, (14,16), (-24, -14, 99, 142), (70, -20, 119, 158), (191, -16, 115, 161), (276, -8, 60, 101))
    p.pair("thigh", "thigh", "skin", 2.4, (15,19), (-10, 3, 80, 73), (96, 1, 85, 73), (246, 0, 67, 56), (398, 0, 49, 46))
    p.pair("shin", "shank", "skin", 2.6, (12,18), (-6, 0, 49, 45), (91, -10, 57, 50), (389, 0, 28, 30))
    p.pair("foot", "foot", "skin", 3, (9,12), (-18, -45, 25, 29), (42, -25, 33, 37), (154, 8, 20, 40))
    p.pair("toes", "toe", "skin", 3.1, (7,9), (-49, 4, 17, 40), (-14, 4, 18, 39), (13, 2, 12, 29))
    p.pair("arm", "arm", "skin", 4.3, (13,16), (-8, 1, 57, 53), (89, 2, 54, 48), (299, 0, 35, 33))
    p.pair("forearm", "forearm", "skin", 4.6, (11,15), (-6, 0, 35, 33), (70, 3, 42, 38), (233, 0, 25, 25))
    p.pair("hand", "hand", "skin", 4.8, (9,12), (-3, 0, 24, 27), (52, 4, 29, 35), (133, 4, 14, 18))
    p.brush("neck", "neck", "skin", 5, (10,13), (-35, -18, 49, 49), (39, -7, 45, 44), (96, 0, 43, 42))
    p.brush("face", "head", "skin", 6, (11,15), (-68, -34, 36, 40), (-9, -22, 78, 67), (69, -10, 88, 74), (130, 0, 55, 55))
    p.brush("hair", "head", "hair", 6.1, (10,14), (5, 45, 38, 48), (71, 30, 67, 66), (137, 5, 58, 59))
    p.upright("terry","towel","cloth",.7,[(899,0,0,889,444,14),(900,5,0,899,450,18),(901,11,0,893,446,17)])
    p.upright("end-band","towel","band",.9,[(1705,11,0,30,443,14),(1705,14,0,31,445,15)])
    p.upright("lower-band","towel","band",.9,[(1635,11,0,13,443,14),(1635,14,0,14,445,15)])


def scale200(p):
    p.brush("brief", "pelvis", "suit", 3, (12,15), (-106, 4, 93, 132), (-10, 5, 110, 149), (73, -3, 96, 131))
    p.brush("waist", "lumbar", "suit", 3.3, (14,17), (-32, -7, 92, 128), (100, -13, 106, 139), (163, -14, 101, 136))
    p.brush("chest", "torso", "suit", 4, (14,16), (-22, -14, 100, 143), (96, -21, 120, 161), (217, -13, 107, 154), (275, -8, 62, 103))
    p.pair("thigh", "thigh", "skin", 2.4, (15,19), (-10, 2, 80, 74), (131, 1, 83, 70), (397, 0, 50, 47))
    p.pair("shin", "shank", "skin", 2.6, (12,18), (-5, 0, 50, 46), (113, -9, 55, 49), (388, 0, 29, 30))
    p.pair("foot", "foot", "skin", 3, (9,12), (-18, -44, 26, 30), (63, -18, 33, 39), (153, 8, 21, 40))
    p.pair("toes", "toe", "skin", 3.1, (7,9), (-60, 4, 18, 40), (-22, 3, 17, 38), (0, 2, 13, 29))
    p.pair("arm", "arm", "skin", 4.3, (13,16), (-8, 1, 57, 54), (116, 1, 51, 46), (299, 0, 36, 33))
    p.pair("forearm", "forearm", "skin", 4.6, (11,15), (-5, 0, 36, 33), (94, 2, 40, 36), (233, 0, 26, 25))
    p.pair("hand", "hand", "skin", 4.8, (9,12), (-2, 0, 25, 28), (61, 4, 29, 34), (132, 4, 15, 19))
    p.brush("neck", "neck", "skin", 5, (10,13), (-33, -18, 50, 50), (53, -5, 45, 44), (95, 0, 44, 42))
    p.brush("face", "head", "skin", 6, (11,15), (-66, -34, 38, 42), (18, -18, 84, 70), (87, -7, 84, 73), (129, 0, 56, 57))
    p.brush("hair", "head", "hair", 6.1, (10,14), (8, 44, 40, 51), (85, 24, 73, 69), (135, 5, 59, 61))
    p.upright("terry","towel","cloth",.7,[(899,0,0,889,443,13),(900,6,0,899,450,17),(901,13,0,892,446,16)])
    p.upright("end-band","towel","band",.9,[(1699,13,0,42,441,13),(1699,16,0,43,444,14)])


def scale500(p):
    p.brush("brief", "pelvis", "suit", 3, (12,15), (-104, 4, 95, 134), (2, 4, 110, 148), (71, -2, 97, 131))
    p.brush("waist", "lumbar", "suit", 3.3, (14,17), (-31, -8, 93, 129), (111, -13, 106, 140), (161, -13, 103, 137))
    p.brush("chest", "torso", "suit", 4, (14,16), (-21, -14, 101, 144), (114, -21, 120, 164), (238, -11, 98, 147), (273, -8, 64, 105))
    p.pair("thigh", "thigh", "skin", 2.4, (15,19), (-9, 2, 81, 75), (158, 0, 81, 67), (395, 0, 52, 48))
    p.pair("shin", "shank", "skin", 2.6, (12,18), (-5, 0, 51, 47), (130, -8, 54, 48), (386, 0, 30, 31))
    p.pair("foot", "foot", "skin", 3, (9,12), (-17, -43, 27, 31), (76, -12, 32, 41), (152, 9, 22, 40))
    p.pair("toes", "toe", "skin", 3.1, (7,9), (-59, 4, 19, 40), (-1, 2, 14, 30))
    p.pair("arm", "arm", "skin", 4.3, (13,16), (-7, 1, 58, 54), (139, 1, 49, 45), (298, 0, 37, 34))
    p.pair("forearm", "forearm", "skin", 4.6, (11,15), (-4, 0, 37, 34), (108, 2, 39, 35), (231, 0, 27, 26))
    p.pair("hand", "hand", "skin", 4.8, (9,12), (-2, 0, 26, 29), (72, 4, 28, 32), (131, 4, 16, 20))
    p.brush("neck", "neck", "skin", 5, (10,13), (-32, -17, 51, 51), (95, 0, 45, 43))
    p.brush("face", "head", "skin", 6, (11,15), (-65, -33, 39, 44), (44, -14, 88, 73), (127, 0, 58, 58))
    p.brush("hair", "head", "hair", 6.1, (10,14), (11, 42, 42, 52), (96, 19, 76, 71), (134, 5, 61, 62))
    p.upright("terry","towel","cloth",.7,[(899,0,0,889,444,12),(900,8,0,899,450,16),(901,16,0,892,446,15)])


paint("sunbather-on-towel", PALETTE, "towel",
      ["A rose swimsuit stands out against a cool striped towel.","Ein rosafarbener Badeanzug hebt sich vom kühlen Streifenhandtuch ab."],
      ["Bare feet turn upward at the foot of the towel.","Die nackten Füße zeigen am Handtuchende nach oben."], [
    (50, scale50, [[[-887,-2],[21,0],[892,-4],[457,-12],[-433,-7]],[[-438,-2],[4,0],[442,-4],[223,-13],[-217,-8]],[[-887,-217],[21,-438],[892,2],[457,442],[-433,223]]],
     ["Two narrow selvages cross the towel.","Zwei schmale Webkanten queren das Handtuch."],
     ["A pool of sepia marks the hair.","Eine Sepialavur zeichnet das Haar."],
     ["Individual loops fade.","Einzelne Schlingen entfallen."]),
    (100, scale100, [[[-895,-2],[25,0],[902,-4],[464,-24],[-435,-19]],[[-446,-2],[7,0],[450,-4],[229,-25],[-219,-20]],[[-895,-219],[25,-446],[902,2],[464,450],[-435,229]]],
     ["The resting arms open around the waist.","Die ruhenden Arme rahmen die Taille."],
     ["Two wet bands span the towel.","Zwei nasse Bänder queren das Tuch."],
     ["Fine weave disappears.","Das feine Gewebe verschwindet."]),
    (200, scale200, [[[-912,-2],[38,0],[915,-4],[477,-37],[-437,-32]],[[-461,-2],[10,0],[465,-4],[238,-38],[-225,-33]],[[-912,-225],[38,-461],[915,2],[477,465],[-437,238]]],
     ["The bare legs hold the long axis.","Die nackten Beine betonen die Längsachse."],
     ["One stripe remains at the foot.","Am Fußende bleibt ein Streifen."],
     ["Finger joints merge.","Fingergelenke verschmelzen."]),
    (500, scale500, [[[-927,-2],[48,0],[931,-4],[490,-49],[-439,-44]],[[-480,-2],[17,0],[485,-4],[251,-50],[-231,-45]],[[-927,-231],[48,-480],[931,3],[490,485],[-439,251]]],
     ["The rose shape rests on blue.","Die rosa Form ruht auf Blau."],
     ["The towel becomes a broad rectangle.","Das Handtuch wird zum breiten Rechteck."],
     ["The stripes disappear.","Die Streifen entfallen."]),
])
