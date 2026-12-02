"""🎨 An eight-year-old balancing a full blue school pack behind a rust-coloured jersey."""
from brush_page import paint

PALETTE = {
    "jersey": ("cotton-jersey", "burnt-sienna-pale", .82),
    "cuff": ("cotton-jersey", "burnt-sienna", .56),
    "pants": ("cotton-twill", "yellow-ochre-pale", .84),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .42),
    "bag": ("polyester-pack", "shadow-blue", .78),
    "pocket": ("polyester-pack", "neutral-tint", .57),
    "light": ("polyester-pack", "paper", .92),
}


def scale50(p):
    p.brush("top", "torso", "jersey", 5, (12, 17), (-69, 0, 86, 118), (-12, 0, 91, 123), (75, -4, 86, 116), (183, -5, 93, 126), (254, -1, 83, 124), (296, 0, 57, 91))
    p.brush("hip", "pelvis", "pants", 4, (12, 16), (-72, 0, 73, 90), (-18, 0, 82, 103), (46, 0, 77, 97), (72, 0, 66, 84))
    p.pair("twill", "thigh", "pants", 2, (13, 16), (-4, 0, 58, 51), (71, 3, 66, 57), (147, 4, 59, 50), (282, 0, 40, 36))
    p.pair("shin", "shank", "pants", 2.2, (11, 15), (-4, 0, 41, 37), (58, -8, 47, 40), (148, -7, 42, 36), (300, 0, 29, 28))
    p.pair("trainer", "foot", "shoe", 2.4, (9, 11), (-34, -55, 25, 30), (-3, -33, 33, 36), (48, -4, 34, 38), (95, 18, 26, 34))
    p.pair("toe", "toe", "shoe", 2.6, (8, 10), (-26, 24, 22, 36), (8, 21, 21, 36), (49, 13, 14, 28))
    p.pair("upper", "arm", "jersey", 3, (14, 17), (-3, 0, 41, 39), (49, 0, 46, 43), (117, 0, 39, 36), (197, 0, 31, 29))
    p.pair("sleeve", "forearm", "jersey", 3.2, (10, 13), (-2, 0, 31, 29), (43, 3, 35, 32), (95, 2, 31, 28), (156, 0, 24, 22))
    p.pair("knit-cuff", "forearm", "cuff", 3.4, (5, 6), (139, 0, 25, 23), (146, 0, 27, 24), (157, 0, 25, 23))
    p.pair("hand", "hand", "skin", 6.3, (8, 13), (-2, 0, 21, 19), (31, 3, 27, 24), (71, 4, 25, 21), (108, 0, 18, 15))
    p.brush("neck", "neck", "skin", 6.7, (9, 12), (-14, 0, 35, 34), (28, 0, 39, 37), (67, 0, 35, 34))
    p.brush("face", "head", "skin", 7, (11, 15), (-42, -32, 35, 33), (-12, -25, 62, 54), (33, -17, 79, 67), (85, -4, 81, 68), (119, 0, 59, 53))
    p.brush("hair", "head", "hair", 7.3, (9, 12), (12, 46, 32, 43), (55, 33, 50, 59), (100, 10, 78, 67), (132, 5, 59, 53))
    p.brush("bookbag", "pack", "bag", 4.7, (10, 14), (-108, 92, 52, 105), (-71, 99, 67, 124), (9, 107, 75, 130), (93, 98, 68, 122), (166, 84, 55, 107), (201, 77, 43, 90))
    p.brush("front-pocket", "pack", "pocket", 4.9, (7, 10), (-75, 137, 19, 85), (-45, 153, 24, 93), (-2, 160, 20, 94), (29, 152, 14, 81), glaze=True)
    p.brush("reflector", "pack", "light", 4.95, (3, 4), (-19, 176, 3, 60), (-13, 177, 4, 66), (-7, 176, 3, 60), glaze=True)
    for side,k in [("near",-1),("far",1)]:
        p.stroke("strap-"+side,"torso","bag",5.2,[(2,-55,91*k,9,13),(87,-74,96*k,10,13),(177,-80,98*k,10,14),(259,-51,87*k,10,13)])


def scale100(p):
    p.brush("top", "torso", "jersey", 5, (12, 17), (-70, 0, 86, 118), (17, 0, 91, 123), (119, -5, 88, 119), (239, -2, 86, 126), (293, 0, 59, 92))
    p.brush("hip", "pelvis", "pants", 4, (12, 16), (-73, 0, 73, 90), (1, 0, 83, 103), (68, 0, 68, 85))
    p.pair("twill", "thigh", "pants", 2, (13, 16), (-4, 0, 58, 51), (87, 3, 66, 57), (183, 4, 54, 46), (280, 0, 41, 36))
    p.pair("shin", "shank", "pants", 2.2, (11, 15), (-4, 0, 41, 37), (72, -8, 47, 40), (300, 0, 29, 28))
    p.pair("trainer", "foot", "shoe", 2.4, (9, 11), (-34, -55, 25, 30), (18, -21, 34, 37), (94, 18, 26, 34))
    p.pair("toe", "toe", "shoe", 2.6, (8, 10), (-26, 24, 22, 36), (19, 18, 19, 35), (48, 13, 14, 28))
    p.pair("upper", "arm", "jersey", 3, (14, 17), (-3, 0, 41, 39), (63, 0, 46, 43), (137, 0, 37, 34), (195, 0, 31, 29))
    p.pair("sleeve", "forearm", "jersey", 3.2, (10, 13), (-2, 0, 31, 29), (55, 3, 35, 32), (154, 0, 24, 22))
    p.pair("knit-cuff", "forearm", "cuff", 3.4, (5, 6), (138, 0, 25, 23), (148, 0, 27, 24), (156, 0, 25, 23))
    p.pair("hand", "hand", "skin", 6.3, (8, 13), (-2, 0, 21, 19), (46, 3, 27, 24), (107, 0, 18, 15))
    p.brush("neck", "neck", "skin", 6.7, (9, 12), (-14, 0, 35, 34), (39, 0, 39, 37), (66, 0, 35, 34))
    p.brush("face", "head", "skin", 7, (11, 15), (-43, -32, 35, 33), (4, -22, 68, 58), (61, -10, 82, 69), (118, 0, 60, 54))
    p.brush("hair", "head", "hair", 7.3, (9, 12), (19, 45, 33, 43), (69, 26, 59, 62), (110, 7, 76, 66), (130, 5, 59, 53))
    p.brush("bookbag", "pack", "bag", 4.7, (10, 14), (-108, 92, 53, 105), (-43, 102, 71, 128), (47, 105, 73, 128), (139, 90, 59, 114), (199, 78, 44, 92))
    p.brush("front-pocket", "pack", "pocket", 4.9, (7, 10), (-74, 138, 20, 85), (-24, 157, 24, 94), (27, 153, 15, 82), glaze=True)
    p.brush("reflector", "pack", "light", 4.95, (3, 4), (-19, 176, 4, 60), (-12, 177, 5, 66), (-6, 176, 4, 60), glaze=True)
    for side,k in [("near",-1),("far",1)]:
        p.stroke("strap-"+side,"torso","bag",5.2,[(5,-56,91*k,11,14),(136,-78,97*k,12,14),(257,-53,87*k,11,14)])


def scale200(p):
    p.brush("top", "torso", "jersey", 5, (12, 17), (-72, 0, 86, 117), (42, 0, 90, 121), (154, -5, 91, 122), (258, -1, 82, 123), (290, 0, 61, 92))
    p.brush("hip", "pelvis", "pants", 4, (12, 16), (-73, 0, 73, 90), (14, 0, 82, 102), (66, 0, 69, 85))
    p.pair("twill", "thigh", "pants", 2, (13, 16), (-4, 0, 58, 51), (104, 3, 65, 56), (278, 0, 41, 37))
    p.pair("shin", "shank", "pants", 2.2, (11, 15), (-4, 0, 41, 37), (88, -7, 46, 40), (298, 0, 30, 28))
    p.pair("trainer", "foot", "shoe", 2.4, (9, 11), (-33, -55, 25, 30), (30, -14, 34, 38), (93, 18, 27, 34))
    p.pair("toe", "toe", "shoe", 2.6, (8, 10), (-26, 24, 22, 36), (25, 17, 18, 34), (46, 13, 14, 27))
    p.pair("upper", "arm", "jersey", 3, (14, 17), (-3, 0, 41, 39), (75, 0, 45, 42), (193, 0, 32, 29))
    p.pair("sleeve", "forearm", "jersey", 3.2, (10, 13), (-2, 0, 31, 29), (66, 3, 34, 31), (152, 0, 24, 22))
    p.pair("hand", "hand", "skin", 6.3, (8, 13), (-2, 0, 21, 19), (58, 3, 27, 23), (105, 0, 18, 16))
    p.brush("neck", "neck", "skin", 6.7, (9, 12), (-15, 0, 35, 34), (47, 0, 39, 37), (64, 0, 35, 34))
    p.brush("face", "head", "skin", 7, (11, 15), (-45, -29, 36, 34), (19, -19, 74, 63), (77, -6, 82, 69), (116, 0, 61, 54))
    p.brush("hair", "head", "hair", 7.3, (9, 12), (25, 44, 34, 44), (81, 20, 66, 65), (128, 5, 61, 54))
    p.brush("bookbag", "pack", "bag", 4.7, (10, 14), (-107, 93, 53, 106), (-12, 105, 74, 129), (96, 98, 68, 121), (196, 79, 46, 93))
    p.brush("front-pocket", "pack", "pocket", 4.9, (7, 10), (-73, 139, 20, 85), (-7, 159, 23, 94), (26, 154, 16, 82), glaze=True)
    for side,k in [("near",-1),("far",1)]:
        p.stroke("strap-"+side,"torso","bag",5.2,[(9,-57,91*k,13,15),(166,-78,97*k,13,15),(254,-54,87*k,13,15)])


def scale500(p):
    p.brush("top", "torso", "jersey", 5, (12, 17), (-74, 0, 86, 117), (71, 0, 89, 120), (202, -4, 92, 125), (284, 0, 65, 97))
    p.brush("hip", "pelvis", "pants", 4, (12, 16), (-74, 0, 74, 90), (25, 0, 82, 102), (64, 0, 69, 85))
    p.pair("twill", "thigh", "pants", 2, (13, 16), (-4, 0, 58, 51), (119, 3, 64, 55), (276, 0, 42, 37))
    p.pair("shin", "shank", "pants", 2.2, (11, 15), (-4, 0, 42, 37), (99, -7, 46, 39), (296, 0, 30, 29))
    p.pair("trainer", "foot", "shoe", 2.4, (9, 11), (-33, -54, 26, 31), (37, -11, 35, 38), (94, 17, 27, 34), (140, 43, 17, 26))
    p.pair("upper", "arm", "jersey", 3, (14, 17), (-3, 0, 41, 39), (86, 0, 45, 42), (190, 0, 32, 30))
    p.pair("sleeve", "forearm", "jersey", 3.2, (10, 13), (-2, 0, 31, 29), (75, 3, 34, 31), (150, 0, 25, 23))
    p.pair("hand", "hand", "skin", 6.3, (8, 13), (-2, 0, 22, 19), (66, 3, 26, 23), (103, 0, 19, 16))
    p.brush("neck", "neck", "skin", 6.7, (9, 12), (-16, 0, 35, 34), (53, 0, 38, 37), (63, 0, 35, 34))
    p.brush("face", "head", "skin", 7, (11, 15), (-47, -26, 36, 34), (34, -15, 77, 66), (94, -2, 75, 66), (114, 0, 62, 55))
    p.brush("hair", "head", "hair", 7.3, (9, 12), (31, 42, 35, 45), (92, 15, 71, 66), (126, 5, 62, 55))
    p.brush("bookbag", "pack", "bag", 4.7, (10, 14), (-105, 93, 54, 107), (16, 105, 74, 129), (121, 94, 63, 118), (194, 79, 47, 94))


paint("schoolchild-with-backpack", PALETTE, "pelvis",
      ["An ochre stride carries a bulging slate-blue bookbag.","Ein ockerfarbener Schritt trägt einen prallen schieferblauen Schulranzen."],
      ["The loaded pack rises behind both shoulders as the child leans into the step.","Der schwere Ranzen steht hinter beiden Schultern, während das Kind sich in den Schritt lehnt."], [
    (50, scale50, [[[-174,-2],[17,0],[234,-5],[126,-31],[-78,-26]],[[-154,-3],[-2,0],[163,-6],[81,-32],[-78,-27]],[[-174,-78],[17,-154],[234,5],[126,163],[-78,81]]],
     ["A narrow reflector crosses the dark front pocket.","Ein schmaler Reflektor quert die dunkle Vortasche."],
     ["Two straps follow the shoulders.","Zwei Gurte folgen den Schultern."],
     ["Zip teeth disappear.","Reißverschlusszähne entfallen."]),
    (100, scale100, [[[-186,-2],[30,0],[248,-5],[139,-44],[-78,-39]],[[-167,-3],[11,0],[178,-6],[95,-45],[-78,-40]],[[-186,-78],[30,-167],[248,6],[139,178],[-78,95]]],
     ["Rust cuffs meet small hands below the pack straps.","Rostfarbene Bündchen treffen unter den Trägern auf kleine Hände."],
     ["The taper of the trousers shows each step.","Die verjüngte Hose zeigt jeden Schritt."],
     ["Tiny fasteners disappear.","Kleine Verschlüsse entfallen."]),
    (200, scale200, [[[-201,-2],[47,0],[265,-5],[156,-66],[-77,-61]],[[-183,-3],[28,0],[196,-6],[112,-67],[-77,-62]],[[-201,-77],[47,-183],[265,7],[156,196],[-77,112]]],
     ["The pack rounds away from the back.","Der Ranzen wölbt sich vom Rücken weg."],
     ["The pocket remains a darker field.","Die Tasche bleibt eine dunklere Fläche."],
     ["Reflective tape merges.","Das Reflexband verschmilzt."]),
    (500, scale500, [[[-222,-2],[67,0],[286,-5],[177,-95],[-77,-90]],[[-206,-3],[49,0],[218,-6],[134,-96],[-78,-91]],[[-222,-78],[67,-206],[286,6],[177,218],[-77,134]]],
     ["A blue load tips the schoolchild forward.","Eine blaue Last neigt das Schulkind nach vorn."],
     ["The long sleeves stop at each wrist.","Die langen Ärmel enden an den Handgelenken."],
     ["Pocket and heel seams disappear.","Taschen- und Fersennähte entfallen."]),
])
