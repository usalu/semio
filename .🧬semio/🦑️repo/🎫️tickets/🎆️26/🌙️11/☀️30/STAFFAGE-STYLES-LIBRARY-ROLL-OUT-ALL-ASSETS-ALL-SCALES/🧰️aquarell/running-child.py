"""🎨 A six-year-old springs forward in an ochre shirt and a little rose pack."""
from brush_page import paint

PALETTE = {
    "tee": ("cotton-jersey", "yellow-ochre-pale", .84),
    "short": ("cotton-short", "sap-green-pale", .79),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .44),
    "sock": ("cotton-sock", "paper", .95),
    "shoe": ("canvas-sneaker", "shadow-blue", .78),
    "bag": ("nylon-pack", "alizarin-pale", .81),
    "trim": ("nylon-pack", "alizarin", .61),
}


def scale50(p):
    p.brush("shirt", "torso", "tee", 5, (10, 17), (-59, 0, 77, 105), (-8, 0, 81, 111), (72, -4, 76, 103), (162, -5, 83, 112), (224, -1, 76, 113), (264, 0, 50, 84))
    p.brush("shorts", "pelvis", "short", 4, (12, 15), (-67, 0, 64, 78), (-15, 0, 75, 91), (42, 0, 71, 87), (64, 0, 61, 74))
    p.pair("short-leg", "thigh", "short", 2.4, (10, 7), (-5, 0, 53, 47), (38, 0, 59, 52), (79, 0, 56, 50), (117, 0, 51, 46))
    p.pair("knee", "thigh", "skin", 2, (11, 15), (87, 0, 45, 40), (137, 0, 52, 44), (191, 0, 48, 41), (244, 0, 35, 32))
    p.pair("calf", "shank", "skin", 2.2, (9, 13), (-3, 0, 36, 32), (49, -7, 42, 36), (93, -9, 41, 34), (162, -6, 32, 28), (250, 0, 23, 22))
    p.pair("sock", "shank", "sock", 2.4, (5, 7), (205, 0, 27, 25), (216, 0, 29, 25), (249, 0, 26, 24), (267, 0, 23, 22))
    p.pair("trainer", "foot", "shoe", 2.5, (8, 9), (-30, -48, 22, 25), (-4, -30, 29, 31), (38, -5, 30, 34), (81, 14, 24, 31))
    p.pair("toe", "toe", "shoe", 2.6, (7, 9), (-22, 20, 19, 32), (7, 17, 17, 31), (40, 12, 12, 24))
    p.pair("short-sleeve", "arm", "tee", 3.2, (12, 8), (-4, 0, 37, 35), (33, 0, 41, 38), (65, 0, 39, 36), (94, 0, 34, 32))
    p.pair("upper-arm", "arm", "skin", 3, (10, 12), (68, 0, 29, 27), (108, 0, 34, 30), (137, 0, 31, 28), (174, 0, 25, 24))
    p.pair("forearm", "forearm", "skin", 3.2, (8, 11), (-2, 0, 26, 24), (38, 2, 31, 27), (81, 2, 27, 24), (136, 0, 19, 18))
    p.pair("palm", "hand", "skin", 6.3, (7, 12), (-2, 0, 19, 17), (29, 3, 24, 21), (61, 4, 22, 19), (93, 0, 16, 14))
    p.brush("neck", "neck", "skin", 6.7, (8, 10), (-12, 0, 32, 32), (23, 0, 35, 35), (60, 0, 32, 32))
    p.brush("face", "head", "skin", 7, (11, 15), (-40, -32, 34, 32), (-12, -25, 59, 52), (30, -17, 77, 65), (81, -4, 79, 66), (115, 0, 57, 51))
    p.brush("hair", "head", "hair", 7.3, (9, 11), (20, 42, 32, 40), (57, 28, 52, 56), (99, 9, 75, 65), (126, 5, 57, 51))
    p.brush("little-pack", "pack", "bag", 4.7, (9, 11), (-81, 63, 29, 69), (-52, 66, 38, 86), (16, 69, 47, 92), (101, 62, 40, 82), (156, 54, 29, 69))
    p.brush("zip-pouch", "pack", "trim", 4.9, (6, 9), (-51, 90, 13, 54), (-25, 102, 17, 61), (6, 108, 14, 58), (22, 102, 10, 49), glaze=True)
    for side,k in [("near",-1),("far",1)]:
        p.stroke("strap-"+side,"torso","trim",5.2,[(9,-47,83*k,6,9),(89,-64,85*k,7,9),(169,-68,88*k,7,10),(235,-42,79*k,7,10)])


def scale100(p):
    p.brush("shirt", "torso", "tee", 5, (10, 17), (-61, 0, 77, 105), (14, 0, 81, 110), (105, -4, 78, 105), (213, -2, 79, 115), (261, 0, 52, 84))
    p.brush("shorts", "pelvis", "short", 4, (12, 15), (-68, 0, 64, 78), (2, 0, 75, 91), (59, 0, 64, 77))
    p.pair("short-leg", "thigh", "short", 2.4, (10, 7), (-6, 0, 53, 47), (49, 0, 59, 52), (115, 0, 52, 47))
    p.pair("knee", "thigh", "skin", 2, (11, 15), (86, 0, 45, 40), (160, 0, 51, 44), (243, 0, 35, 32))
    p.pair("calf", "shank", "skin", 2.2, (9, 13), (-3, 0, 36, 32), (67, -8, 43, 36), (132, -7, 36, 30), (249, 0, 23, 22))
    p.pair("sock", "shank", "sock", 2.4, (5, 7), (204, 0, 27, 25), (225, 0, 29, 25), (265, 0, 24, 22))
    p.pair("trainer", "foot", "shoe", 2.5, (8, 9), (-30, -47, 22, 25), (14, -19, 30, 32), (80, 14, 24, 31))
    p.pair("toe", "toe", "shoe", 2.6, (7, 9), (-23, 20, 19, 32), (16, 15, 16, 30), (39, 12, 12, 24))
    p.pair("short-sleeve", "arm", "tee", 3.2, (12, 8), (-4, 0, 37, 35), (48, 0, 41, 38), (92, 0, 34, 32))
    p.pair("upper-arm", "arm", "skin", 3, (10, 12), (66, 0, 29, 27), (120, 0, 34, 30), (173, 0, 25, 24))
    p.pair("forearm", "forearm", "skin", 3.2, (8, 11), (-2, 0, 26, 24), (53, 2, 31, 27), (135, 0, 19, 18))
    p.pair("palm", "hand", "skin", 6.3, (7, 12), (-2, 0, 19, 17), (42, 3, 24, 21), (92, 0, 16, 14))
    p.brush("neck", "neck", "skin", 6.7, (8, 10), (-12, 0, 32, 32), (32, 0, 35, 35), (58, 0, 32, 32))
    p.brush("face", "head", "skin", 7, (11, 15), (-41, -32, 34, 32), (4, -22, 65, 55), (57, -10, 80, 67), (114, 0, 59, 52))
    p.brush("hair", "head", "hair", 7.3, (9, 11), (26, 42, 33, 41), (70, 22, 60, 59), (109, 7, 72, 64), (124, 5, 57, 51))
    p.brush("little-pack", "pack", "bag", 4.7, (9, 11), (-81, 63, 29, 69), (-29, 68, 42, 90), (51, 68, 47, 91), (153, 55, 30, 70))
    p.brush("zip-pouch", "pack", "trim", 4.9, (6, 9), (-50, 90, 14, 54), (-12, 105, 17, 60), (21, 102, 11, 49), glaze=True)
    for side,k in [("near",-1),("far",1)]:
        p.stroke("strap-"+side,"torso","trim",5.2,[(13,-48,83*k,8,10),(136,-68,87*k,8,10),(232,-44,79*k,8,10)])


def scale200(p):
    p.brush("shirt", "torso", "tee", 5, (10, 17), (-63, 0, 77, 105), (41, 0, 80, 108), (143, -5, 81, 109), (226, -1, 75, 112), (258, 0, 54, 85))
    p.brush("shorts", "pelvis", "short", 4, (12, 15), (-68, 0, 64, 78), (14, 0, 75, 91), (59, 0, 65, 78))
    p.pair("short-leg", "thigh", "short", 2.4, (10, 7), (-6, 0, 53, 47), (64, 0, 58, 51), (114, 0, 52, 47))
    p.pair("knee", "thigh", "skin", 2, (11, 15), (84, 0, 45, 40), (178, 0, 49, 42), (241, 0, 36, 32))
    p.pair("calf", "shank", "skin", 2.2, (9, 13), (-3, 0, 37, 32), (83, -9, 42, 35), (247, 0, 24, 22))
    p.pair("sock", "shank", "sock", 2.4, (5, 7), (204, 0, 28, 25), (236, 0, 28, 25), (264, 0, 24, 22))
    p.pair("trainer", "foot", "shoe", 2.5, (8, 9), (-29, -47, 23, 26), (26, -12, 30, 33), (79, 14, 24, 31))
    p.pair("toe", "toe", "shoe", 2.6, (7, 9), (-22, 20, 19, 32), (21, 14, 15, 30), (38, 12, 12, 24))
    p.pair("short-sleeve", "arm", "tee", 3.2, (12, 8), (-4, 0, 37, 35), (58, 0, 40, 37), (91, 0, 34, 32))
    p.pair("upper-arm", "arm", "skin", 3, (10, 12), (64, 0, 30, 27), (134, 0, 32, 29), (171, 0, 26, 24))
    p.pair("forearm", "forearm", "skin", 3.2, (8, 11), (-2, 0, 26, 24), (64, 2, 30, 26), (133, 0, 20, 18))
    p.pair("palm", "hand", "skin", 6.3, (7, 12), (-2, 0, 19, 17), (53, 3, 23, 20), (91, 0, 16, 14))
    p.brush("neck", "neck", "skin", 6.7, (8, 10), (-13, 0, 32, 32), (40, 0, 35, 35), (57, 0, 32, 32))
    p.brush("face", "head", "skin", 7, (11, 15), (-43, -28, 35, 33), (18, -19, 72, 61), (73, -6, 80, 67), (112, 0, 60, 53))
    p.brush("hair", "head", "hair", 7.3, (9, 11), (31, 41, 34, 42), (83, 16, 67, 62), (123, 6, 59, 52))
    p.brush("little-pack", "pack", "bag", 4.7, (9, 11), (-81, 63, 30, 69), (3, 69, 45, 91), (96, 63, 42, 83), (150, 55, 31, 70))


def scale500(p):
    p.brush("shirt", "torso", "tee", 5, (10, 17), (-65, 0, 77, 105), (65, 0, 79, 107), (175, -4, 82, 112), (252, 0, 57, 88))
    p.brush("shorts", "pelvis", "short", 4, (12, 15), (-69, 0, 64, 78), (22, 0, 74, 90), (57, 0, 65, 78))
    p.pair("short-leg", "thigh", "short", 2.4, (10, 7), (-7, 0, 53, 47), (76, 0, 56, 51), (112, 0, 52, 47))
    p.pair("knee", "thigh", "skin", 2, (11, 15), (82, 0, 46, 40), (195, 0, 46, 41), (240, 0, 36, 32))
    p.pair("calf", "shank", "skin", 2.2, (9, 13), (-3, 0, 37, 32), (96, -8, 41, 34), (246, 0, 24, 23))
    p.pair("trainer", "foot", "shoe", 2.5, (8, 9), (-29, -46, 23, 26), (32, -8, 31, 34), (78, 13, 25, 32))
    p.pair("toe", "toe", "shoe", 2.6, (7, 9), (-22, 20, 19, 32), (25, 14, 15, 29), (37, 12, 13, 24))
    p.pair("short-sleeve", "arm", "tee", 3.2, (12, 8), (-4, 0, 37, 35), (66, 0, 39, 36), (89, 0, 35, 33))
    p.pair("upper-arm", "arm", "skin", 3, (10, 12), (62, 0, 30, 27), (141, 0, 31, 28), (170, 0, 26, 24))
    p.pair("forearm", "forearm", "skin", 3.2, (8, 11), (-2, 0, 26, 24), (73, 2, 29, 25), (132, 0, 20, 19))
    p.pair("palm", "hand", "skin", 6.3, (7, 12), (-2, 0, 20, 17), (59, 3, 23, 20), (89, 0, 17, 15))
    p.brush("neck", "neck", "skin", 6.7, (8, 10), (-14, 0, 32, 32), (45, 0, 34, 34), (56, 0, 32, 32))
    p.brush("face", "head", "skin", 7, (11, 15), (-45, -25, 35, 34), (34, -15, 75, 64), (91, -2, 73, 64), (110, 0, 61, 54))
    p.brush("hair", "head", "hair", 7.3, (9, 11), (36, 40, 35, 43), (92, 12, 69, 63), (121, 6, 60, 53))
    p.brush("little-pack", "pack", "bag", 4.7, (9, 11), (-81, 63, 30, 70), (28, 69, 47, 92), (111, 61, 39, 81), (148, 55, 31, 71))


paint("running-child", PALETTE, "pelvis",
      ["Yellow cotton and a rose backpack lift together in the sprint.","Gelbe Baumwolle und ein rosiger Rucksack heben sich beim Sprint gemeinsam."],
      ["A large head and short limbs keep the proportions of a six-year-old.","Ein großer Kopf und kurze Glieder bewahren die Proportionen eines sechsjährigen Kindes."], [
    (50, scale50, [[[-203,-2],[14,0],[267,-5],[141,-29],[-94,-24]],[[-139,-3],[2,0],[142,-6],[72,-30],[-68,-25]],[[-203,-68],[14,-139],[267,2],[141,142],[-94,72]]],
     ["Bare elbows and knees show the running joints.","Nackte Ellbogen und Knie zeigen die Laufgelenke."],
     ["A red pocket marks the little backpack.","Eine rote Tasche zeichnet den kleinen Rucksack."],
     ["Laces disappear.","Schnürsenkel entfallen."]),
    (100, scale100, [[[-214,-2],[26,0],[279,-5],[153,-43],[-94,-38]],[[-151,-3],[14,0],[153,-6],[84,-44],[-68,-39]],[[-214,-68],[26,-151],[279,1],[153,153],[-94,84]]],
     ["White socks rise above blue trainers.","Weiße Socken stehen über blauen Turnschuhen."],
     ["The toes follow the landing.","Die Zehen folgen der Landung."],
     ["Tiny fasteners disappear.","Kleine Verschlüsse entfallen."]),
    (200, scale200, [[[-228,-2],[41,0],[294,-5],[168,-64],[-93,-59]],[[-166,-3],[29,0],[168,-6],[99,-65],[-68,-60]],[[-228,-68],[41,-166],[294,1],[168,168],[-93,99]]],
     ["The pack rounds behind the yellow shirt.","Der Rucksack wölbt sich hinter dem gelben Shirt."],
     ["The child retains a separate forefoot.","Der Vorfuß bleibt eigenständig."],
     ["Pocket seams merge.","Taschennähte verschmelzen."]),
    (500, scale500, [[[-248,-2],[61,0],[314,-5],[188,-91],[-93,-86]],[[-185,-3],[47,0],[187,-6],[117,-92],[-69,-87]],[[-248,-69],[61,-185],[314,1],[188,187],[-93,117]]],
     ["A yellow dash carries a rose pack.","Ein gelber Strich trägt einen rosigen Rucksack."],
     ["Legs bend separately in flight.","Die Beine winkeln sich im Flug einzeln an."],
     ["Sock cuffs disappear.","Sockenränder entfallen."]),
])
