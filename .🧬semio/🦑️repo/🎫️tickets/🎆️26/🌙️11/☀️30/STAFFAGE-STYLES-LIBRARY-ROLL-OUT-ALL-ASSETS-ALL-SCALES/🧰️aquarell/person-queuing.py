"""🎨 A weight shift in washed denim under a full rust-coloured daypack."""
from brush_page import paint

PALETTE = {
    "fleece": ("fleece-sweatshirt", "neutral-tint-pale", .73),
    "fold": ("fleece-sweatshirt", "neutral-tint", .52),
    "pants": ("denim", "shadow-blue", .78),
    "shoe": ("canvas-sneaker", "paper", .95),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .40),
    "pack": ("polyester-pack", "burnt-sienna-pale", .83),
    "strap": ("polyester-pack", "burnt-sienna", .56),
}


def scale50(p):
    p.brush("hoodie", "torso", "fleece", 5, (12, 24), (-270, -31, 107, 171), (-198, -39, 114, 179), (-93, -40, 112, 175), (54, -29, 126, 180), (171, -11, 133, 197), (230, -2, 130, 198), (286, -6, 86, 124))
    p.brush("hood", "torso", "fold", 5.2, (9, 15), (204, 42, 66, 100), (237, 51, 74, 108), (265, 45, 68, 99), (285, 32, 55, 80))
    p.brush("seat", "pelvis", "pants", 4, (20, 23), (-84, 4, 105, 131), (-15, 2, 117, 144), (67, 1, 111, 135))
    p.pair("jeans", "thigh", "pants", 2, (17, 22), (-2, 0, 85, 79), (88, 3, 94, 83), (213, 6, 84, 72), (360, 3, 67, 60), (414, 1, 58, 51))
    p.pair("taper", "shank", "pants", 2.2, (16, 18), (-3, 1, 59, 53), (89, -11, 66, 58), (201, -10, 58, 51), (328, -4, 45, 44), (402, 1, 40, 41))
    p.pair("sneaker", "foot", "shoe", 2.5, (11, 12), (-22, -74, 33, 41), (17, -54, 42, 46), (91, -11, 41, 50), (151, 23, 33, 49))
    p.pair("toe", "toe", "shoe", 2.6, (10, 13), (-28, 32, 29, 48), (9, 31, 29, 49), (50, 21, 20, 39))
    p.pair("shoulder", "arm", "fleece", 5.4, (21, 22), (-5, 0, 63, 60), (66, 2, 68, 64), (182, 3, 57, 53), (308, 0, 45, 43))
    p.pair("forearm", "forearm", "fleece", 5.6, (17, 16), (-3, 0, 46, 43), (63, 4, 50, 47), (157, 3, 42, 38), (238, 0, 35, 33))
    p.pair("hand", "hand", "skin", 5.8, (12, 17), (0, 0, 30, 27), (43, 5, 38, 32), (95, 8, 35, 30), (137, 3, 24, 20))
    p.brush("face", "head", "skin", 7, (15, 18), (-66, -38, 45, 44), (-31, -27, 80, 69), (33, -15, 94, 78), (91, -3, 84, 74), (129, 2, 63, 60))
    p.brush("neck", "neck", "skin", 6.7, (12, 16), (-23, 0, 50, 50), (39, 1, 54, 52), (92, -2, 50, 48))
    p.brush("hair", "head", "hair", 7.3, (10, 14), (28, 53, 40, 51), (69, 33, 69, 72), (107, 12, 89, 79), (142, 6, 66, 59))
    p.brush("rucksack", "backpack", "pack", 4.8, (10, 16), (17, 55, 58, 127), (56, 72, 77, 144), (154, 91, 83, 149), (254, 103, 79, 145), (337, 106, 67, 134), (390, 97, 47, 105), (410, 89, 30, 76))
    p.brush("pocket", "backpack", "strap", 4.9, (12, 17), (43, 126, 29, 97), (88, 145, 35, 105), (135, 155, 30, 101), (168, 148, 19, 87), glaze=True)
    for name,k in [("near",1),("far",-1)]:
        p.stroke("webbing-"+name,"torso","strap",5.5,[(-105,-80,139*k,10,15),(35,-97,143*k,11,15),(159,-99,150*k,11,15),(236,-67,137*k,12,16),(261,5,130*k,11,15)])


def scale100(p):
    p.brush("hoodie", "torso", "fleece", 5, (13, 24), (-270, -30, 107, 171), (-163, -40, 113, 178), (-43, -35, 118, 176), (126, -18, 132, 190), (223, -2, 132, 196), (285, -6, 87, 126))
    p.brush("hood", "torso", "fold", 5.2, (11, 17), (203, 42, 65, 101), (246, 50, 73, 108), (281, 33, 56, 83))
    p.brush("seat", "pelvis", "pants", 4, (21, 23), (-85, 4, 106, 131), (-7, 2, 116, 143), (68, 1, 110, 135))
    p.pair("jeans", "thigh", "pants", 2, (19, 23), (-2, 0, 85, 79), (103, 3, 94, 83), (246, 6, 80, 68), (412, 1, 58, 51))
    p.pair("taper", "shank", "pants", 2.2, (18, 18), (-3, 1, 60, 54), (98, -11, 66, 58), (236, -9, 55, 48), (402, 1, 41, 41))
    p.pair("sneaker", "foot", "shoe", 2.5, (12, 14), (-21, -75, 34, 40), (30, -46, 42, 47), (102, -4, 40, 50), (151, 24, 32, 48))
    p.pair("toe", "toe", "shoe", 2.6, (12, 14), (-30, 32, 30, 49), (16, 29, 28, 47), (51, 21, 19, 37))
    p.pair("shoulder", "arm", "fleece", 5.4, (22, 24), (-5, 0, 63, 60), (78, 2, 68, 64), (214, 2, 54, 49), (306, 0, 45, 43))
    p.pair("forearm", "forearm", "fleece", 5.6, (18, 17), (-3, 0, 46, 43), (77, 4, 50, 46), (236, 0, 35, 33))
    p.pair("hand", "hand", "skin", 5.8, (13, 18), (0, 0, 31, 28), (60, 6, 38, 32), (136, 3, 24, 21))
    p.brush("face", "head", "skin", 7, (16, 19), (-65, -37, 45, 44), (-19, -24, 83, 70), (53, -11, 92, 78), (128, 2, 64, 60))
    p.brush("neck", "neck", "skin", 6.7, (14, 18), (-22, 0, 50, 50), (51, 1, 53, 52), (90, -2, 50, 49))
    p.brush("hair", "head", "hair", 7.3, (12, 14), (32, 51, 40, 54), (79, 28, 72, 74), (113, 10, 89, 78), (141, 5, 65, 60))
    p.brush("rucksack", "backpack", "pack", 4.8, (12, 18), (17, 57, 59, 127), (75, 77, 79, 146), (192, 94, 82, 149), (301, 106, 73, 140), (388, 98, 49, 108), (409, 89, 32, 76))
    p.brush("pocket", "backpack", "strap", 4.9, (13, 19), (47, 129, 27, 96), (105, 151, 35, 105), (165, 149, 20, 88), glaze=True)
    for name,k in [("near",1),("far",-1)]:
        p.stroke("webbing-"+name,"torso","strap",5.5,[(-99,-79,138*k,12,16),(107,-99,146*k,13,16),(233,-64,137*k,13,17),(257,5,131*k,12,16)])


def scale200(p):
    p.brush("hoodie", "torso", "fleece", 5, (15, 25), (-270, -30, 108, 171), (-131, -39, 114, 175), (76, -25, 129, 182), (221, -2, 130, 196), (285, -6, 88, 124))
    p.brush("hood", "torso", "fold", 5.2, (13, 19), (207, 43, 65, 101), (250, 48, 72, 107), (279, 34, 56, 84))
    p.brush("seat", "pelvis", "pants", 4, (22, 24), (-85, 4, 106, 132), (2, 1, 117, 144), (66, 1, 110, 135))
    p.pair("jeans", "thigh", "pants", 2, (20, 24), (-3, 0, 85, 78), (120, 4, 93, 82), (290, 5, 75, 63), (409, 1, 59, 52))
    p.pair("taper", "shank", "pants", 2.2, (19, 20), (-2, 0, 59, 53), (108, -10, 65, 58), (278, -6, 50, 46), (400, 1, 41, 41))
    p.pair("sneaker", "foot", "shoe", 2.5, (13, 16), (-21, -75, 33, 41), (38, -41, 42, 48), (150, 22, 33, 48))
    p.pair("toe", "toe", "shoe", 2.6, (13, 16), (-29, 32, 30, 49), (19, 27, 27, 46), (49, 21, 20, 38))
    p.pair("shoulder", "arm", "fleece", 5.4, (23, 25), (-4, 0, 63, 60), (98, 2, 68, 63), (304, 0, 46, 43))
    p.pair("forearm", "forearm", "fleece", 5.6, (19, 18), (-3, 0, 46, 43), (81, 4, 49, 46), (235, 0, 35, 33))
    p.pair("hand", "hand", "skin", 5.8, (15, 19), (-1, 0, 31, 28), (68, 6, 37, 33), (134, 2, 24, 21))
    p.brush("face", "head", "skin", 7, (19, 19), (-70, -31, 46, 44), (-11, -22, 85, 71), (66, -8, 90, 78), (127, 1, 65, 61))
    p.brush("hair", "head", "hair", 7.3, (14, 15), (37, 50, 43, 54), (87, 25, 78, 76), (137, 6, 68, 62))
    p.brush("rucksack", "backpack", "pack", 4.8, (14, 19), (18, 57, 60, 128), (100, 82, 81, 148), (236, 101, 80, 146), (351, 104, 64, 129), (407, 90, 35, 80))


def scale500(p):
    p.brush("hoodie", "torso", "fleece", 5, (18, 27), (-267, -30, 108, 170), (-112, -38, 113, 175), (119, -20, 130, 190), (221, -3, 129, 194), (282, -6, 89, 125))
    p.brush("seat", "pelvis", "pants", 4, (24, 25), (-84, 3, 106, 131), (6, 1, 116, 143), (65, 1, 110, 133))
    p.pair("jeans", "thigh", "pants", 2, (22, 25), (-3, 0, 84, 78), (139, 4, 93, 82), (408, 1, 59, 52))
    p.pair("taper", "shank", "pants", 2.2, (20, 22), (-3, 0, 59, 53), (123, -9, 66, 58), (398, 1, 41, 42))
    p.pair("sneaker", "foot", "shoe", 2.5, (14, 17), (-22, -75, 34, 42), (48, -35, 43, 48), (144, 18, 35, 48), (198, 52, 29, 44), (218, 63, 18, 33))
    p.pair("shoulder", "arm", "fleece", 5.4, (25, 26), (-4, 0, 63, 59), (113, 2, 66, 62), (303, 0, 46, 43))
    p.pair("forearm", "forearm", "fleece", 5.6, (20, 19), (-4, 0, 46, 43), (89, 3, 49, 45), (233, 0, 36, 33))
    p.pair("hand", "hand", "skin", 5.8, (17, 20), (-1, 0, 31, 28), (73, 6, 37, 32), (133, 3, 25, 22))
    p.brush("face", "head", "skin", 7, (23, 22), (-76, -23, 46, 44), (-5, -21, 85, 72), (74, -6, 89, 78), (126, 1, 65, 61))
    p.brush("hair", "head", "hair", 7.3, (15, 18), (40, 49, 44, 55), (96, 19, 81, 77), (135, 6, 69, 62))
    p.brush("rucksack", "backpack", "pack", 4.8, (17, 20), (18, 57, 58, 127), (114, 85, 82, 148), (253, 102, 79, 144), (385, 100, 51, 109), (405, 91, 35, 80))


paint("person-queuing", PALETTE, "toe-r",
      ["A rust-coloured daypack hangs behind faded denim.","Ein rostfarbener Rucksack hängt über verblichenem Denim."],
      ["The load rises from the waist to the shoulders as the hips settle to one side.","Die Last reicht von der Taille bis zu den Schultern, während die Hüfte zur Seite sinkt."], [
    (50, scale50, [[[-188,-7],[20,0],[298,-10],[143,-39],[-132,-29]],[[-228,-6],[17,0],[248,-11],[113,-40],[-171,-31]],[[-191,-155],[34,-228],[299,-159],[161,-8],[-129,23]]],
     ["An ochre pocket sits proud on the rust-coloured pack.","Eine ockergelbe Tasche sitzt auf dem rostfarbenen Rucksack."],
     ["Blue jeans taper above white trainers.","Blaue Jeans verjüngen sich über weißen Turnschuhen."],
     ["Buckle teeth dissolve.","Schnallenzähne entfallen."]),
    (100, scale100, [[[-200,-10],[26,0],[309,-15],[132,-54],[-142,-38]],[[-240,-8],[26,1],[258,-15],[104,-55],[-181,-39]],[[-204,-164],[46,-239],[309,-169],[152,5],[-140,34]]],
     ["The pack and hood overlap at shoulder height.","Rucksack und Kapuze überlappen sich auf Schulterhöhe."],
     ["The pocket becomes one dark wash.","Die Tasche wird zu einer dunklen Lasur."],
     ["Laces disappear.","Schnürsenkel entfallen."]),
    (200, scale200, [[[-211,-14],[36,0],[321,-21],[124,-77],[-155,-53]],[[-251,-14],[34,1],[269,-22],[93,-81],[-193,-56]],[[-214,-176],[58,-251],[318,-180],[140,17],[-153,46]]],
     ["Blue legs support a bowed slate torso.","Blaue Beine tragen den geneigten grauen Oberkörper."],
     ["The load remains distinct in profile.","Die Last bleibt im Profil unterscheidbar."],
     ["The separate rear pocket vanishes.","Die einzelne Rückentasche entfällt."]),
    (500, scale500, [[[-226,-24],[48,0],[339,-31],[110,-113],[-169,-79]],[[-266,-24],[48,1],[287,-33],[80,-116],[-210,-83]],[[-229,-192],[73,-266],[330,-194],[124,33],[-170,62]]],
     ["A rust shoulder burden distinguishes the waiting figure.","Die rostfarbene Schulterlast kennzeichnet die Wartendenfigur."],
     ["Pockets read through arm position.","Die Armstellung beschreibt die Taschen."],
     ["Hood edging dissolves.","Der Kapuzenrand entfällt."]),
])
