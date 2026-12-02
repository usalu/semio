"""🎨 Spruce and rosewood across a seated musician in a faded flannel shirt."""
from brush_page import paint

PALETTE = {
    "flannel": ("flannel", "alizarin-pale", .81),
    "check": ("flannel", "alizarin", .55),
    "jean": ("denim", "shadow-blue", .78),
    "shoe": ("leather", "burnt-sienna", .57),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .44),
    "stool": ("pine", "yellow-ochre-pale", .81),
    "side": ("mahogany", "burnt-sienna", .58),
    "top": ("spruce", "yellow-ochre-pale", .87),
    "finger": ("rosewood", "sepia", .45),
    "strings": ("steel", "neutral-tint-pale", .77),
}


def scale50(p):
    p.brush("shirt", "torso", "flannel", 5, (17, 22), (-137, 0, 112, 156), (-54, 0, 123, 170), (84, -4, 120, 164), (232, -8, 127, 173), (363, -4, 125, 179), (427, 0, 93, 142), (450, 0, 80, 123))
    p.brush("jeans-seat", "pelvis", "jean", 4, (17, 21), (-95, 0, 106, 135), (-18, 0, 118, 146), (65, 0, 109, 137))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-4, 0, 85, 78), (89, 4, 94, 83), (222, 5, 81, 69), (411, 0, 58, 52))
    p.pair("rolled-jean", "shank", "jean", 2.2, (15, 17), (-4, 0, 59, 52), (84, -11, 68, 58), (222, -9, 55, 48), (428, 0, 40, 40))
    p.pair("boots", "foot", "shoe", 2.4, (12, 13), (-51, -45, 33, 41), (17, -50, 34, 46), (86, -53, 31, 50), (139, -56, 26, 48))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-31, 27, 25, 48), (11, 25, 23, 48), (64, 16, 16, 36))
    p.pair("upper", "upper-arm", "flannel", 3, (19, 21), (-3, 0, 62, 59), (70, 0, 67, 62), (178, 0, 57, 52), (306, 0, 44, 42))
    p.pair("rolled-sleeve", "forearm", "flannel", 3.2, (15, 10), (-3, 0, 45, 42), (48, 3, 49, 45), (89, 3, 48, 44), (129, 2, 43, 41))
    p.pair("forearm", "forearm", "skin", 3.1, (12, 15), (102, 2, 38, 34), (151, 3, 42, 37), (197, 2, 36, 32), (242, 0, 30, 28))
    p.pair("picking-hand", "hand", "skin", 8, (12, 16), (-2, 0, 29, 26), (43, 4, 38, 32), (95, 5, 34, 28), (143, 0, 24, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (36, 0, 53, 50), (86, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-57, -31, 46, 44), (-17, -23, 80, 67), (40, -15, 94, 77), (94, -4, 86, 75), (133, 0, 64, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (18, 53, 41, 54), (63, 36, 64, 70), (105, 14, 87, 78), (143, 5, 68, 62))
    p.brush("seat", "stool", "stool", 1.7, (4, 5), (576, 0, 150, 150), (583, 0, 163, 163), (596, 0, 164, 164), (605, 0, 156, 156))
    p.brush("guitar-back", "guitar", "side", 6.5, (8, 9), (-277, 1, 44, 93), (-246, 1, 53, 162), (-194, 1, 56, 196), (-118, 1, 56, 190), (-33, 1, 55, 157), (35, 1, 55, 128), (96, 1, 55, 151), (149, 1, 54, 166), (191, 1, 51, 128), (211, 0, 45, 85), off=-137)
    p.brush("soundboard", "guitar", "top", 6.65, (7, 8), (-275, -54, 5, 93), (-245, -54, 5, 161), (-192, -54, 5, 194), (-117, -54, 5, 187), (-31, -54, 5, 154), (36, -54, 5, 127), (96, -54, 5, 149), (149, -54, 5, 163), (190, -54, 5, 126), (208, -54, 5, 84), off=-137)
    p.brush("neck-wood", "guitar", "finger", 6.8, (5, 6), (139, -50, 16, 29), (207, -50, 16, 29), (359, -50, 15, 26), (493, -49, 14, 23), (579, -48, 13, 22), off=-137)
    p.brush("headstock", "guitar", "side", 6.8, (5, 6), (575, -47, 10, 23), (601, -41, 10, 32), (653, -27, 10, 38), (704, -13, 10, 36), (733, -6, 10, 32), off=-137)
    p.brush("soundhole", "guitar", "finger", 6.8, (4, 4), (35, -60, 3, 11), (48, -60, 4, 35), (79, -60, 4, 50), (108, -60, 4, 40), (127, -60, 3, 16), off=-137)
    for side,k in [("front",-1),("back",1)]:
        for label,w in [("near",-1),("far",1)]:
            p.stroke("stool-"+side+"-"+label,"stool","stool",1.3,[(9,165*k,165*w,29,29),(119,147*k,147*w,24,24),(326,111*k,111*w,21,21),(558,69*k,69*w,26,26)])
    p.stroke("foot-rung","stool","side",1.4,[(222,-149,-126,14,14),(222,-149,126,14,14)])
    for i,w in enumerate([-169,-156,-143,-130,-117,-104]):
        p.stroke("string-"+str(i),"guitar","strings",7, [(-66,-67,w,1.3,1.3),(206,-67,w*.7-41,1.3,1.3),(574,-63,w*.55-62,1.3,1.3)])
    p.brush("bridge","guitar","finger",6.9,(4,4),(-82,-63,5,66),(-68,-64,7,74),(-55,-63,5,65),off=-137)


def scale100(p):
    p.brush("shirt", "torso", "flannel", 5, (17, 22), (-139, 0, 112, 156), (-22, 0, 124, 170), (127, -5, 121, 166), (295, -7, 128, 177), (408, -1, 106, 159), (446, 0, 82, 125))
    p.brush("jeans-seat", "pelvis", "jean", 4, (17, 21), (-96, 0, 106, 135), (1, 0, 118, 146), (64, 0, 109, 136))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-4, 0, 85, 78), (110, 4, 94, 83), (260, 5, 77, 65), (409, 0, 59, 52))
    p.pair("rolled-jean", "shank", "jean", 2.2, (15, 17), (-4, 0, 59, 52), (102, -11, 67, 58), (427, 0, 40, 40))
    p.pair("boots", "foot", "shoe", 2.4, (12, 13), (-50, -45, 33, 41), (34, -51, 35, 47), (138, -56, 26, 48))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-31, 27, 25, 48), (22, 23, 22, 47), (62, 17, 17, 36))
    p.pair("upper", "upper-arm", "flannel", 3, (19, 21), (-3, 0, 62, 59), (85, 0, 67, 62), (208, 0, 54, 49), (304, 0, 44, 42))
    p.pair("rolled-sleeve", "forearm", "flannel", 3.2, (15, 10), (-3, 0, 45, 42), (61, 3, 50, 45), (128, 2, 44, 41))
    p.pair("forearm", "forearm", "skin", 3.1, (12, 15), (100, 2, 39, 34), (167, 3, 41, 36), (240, 0, 30, 28))
    p.pair("picking-hand", "hand", "skin", 8, (12, 16), (-2, 0, 29, 26), (60, 4, 38, 32), (141, 0, 24, 20))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-20, 0, 49, 48), (49, 0, 53, 50), (84, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-58, -31, 46, 44), (2, -20, 84, 70), (68, -9, 91, 77), (132, 0, 65, 59))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (23, 53, 41, 54), (77, 30, 71, 73), (116, 10, 87, 77), (142, 5, 67, 62))
    p.brush("seat", "stool", "stool", 1.7, (4, 5), (574, 0, 151, 151), (588, 0, 164, 164), (604, 0, 157, 157))
    p.brush("guitar-back", "guitar", "side", 6.5, (8, 9), (-276, 1, 45, 96), (-226, 1, 54, 179), (-159, 1, 56, 197), (-64, 1, 55, 170), (32, 1, 55, 129), (118, 1, 55, 161), (179, 1, 52, 141), (208, 0, 46, 89), off=-137)
    p.brush("soundboard", "guitar", "top", 6.65, (7, 8), (-275, -54, 6, 96), (-225, -54, 6, 178), (-157, -54, 6, 194), (-62, -54, 6, 168), (34, -54, 6, 128), (119, -54, 6, 158), (177, -54, 6, 138), (206, -54, 6, 87), off=-137)
    p.brush("neck-wood", "guitar", "finger", 6.8, (5, 6), (141, -50, 17, 30), (264, -50, 16, 28), (424, -50, 15, 25), (578, -48, 14, 22), off=-137)
    p.brush("headstock", "guitar", "side", 6.8, (5, 6), (575, -47, 11, 23), (618, -36, 11, 35), (684, -19, 11, 37), (732, -6, 11, 33), off=-137)
    p.brush("soundhole", "guitar", "finger", 6.8, (4, 4), (36, -61, 4, 13), (54, -61, 4, 40), (86, -61, 5, 50), (126, -61, 4, 18), off=-137)
    for side,k in [("front",-1),("back",1)]:
        for label,w in [("near",-1),("far",1)]:
            p.stroke("stool-"+side+"-"+label,"stool","stool",1.3,[(10,164*k,164*w,30,30),(182,137*k,137*w,24,24),(369,103*k,103*w,22,22),(557,69*k,69*w,27,27)])
    p.stroke("foot-rung","stool","side",1.4,[(222,-149,-126,16,16),(222,-149,126,16,16)])
    for i,w in enumerate([-161,-137,-113]):
        p.stroke("strings-"+str(i),"guitar","strings",7,[(-65,-68,w,2.4,2.4),(202,-67,w*.7-41,2.4,2.4),(573,-64,w*.55-62,2.4,2.4)])


def scale200(p):
    p.brush("shirt", "torso", "flannel", 5, (17, 22), (-140, 0, 112, 155), (17, 0, 123, 168), (182, -7, 123, 169), (341, -5, 126, 180), (440, 0, 85, 127))
    p.brush("jeans-seat", "pelvis", "jean", 4, (17, 21), (-97, 0, 106, 135), (12, 0, 117, 145), (63, 0, 109, 136))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-4, 0, 85, 78), (132, 4, 93, 82), (406, 0, 59, 53))
    p.pair("rolled-jean", "shank", "jean", 2.2, (15, 17), (-4, 0, 59, 52), (114, -10, 66, 57), (425, 0, 41, 40))
    p.pair("boots", "foot", "shoe", 2.4, (12, 13), (-50, -45, 33, 42), (49, -52, 34, 47), (137, -56, 26, 47))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-31, 27, 26, 48), (30, 22, 21, 45), (60, 17, 17, 35))
    p.pair("upper", "upper-arm", "flannel", 3, (19, 21), (-3, 0, 62, 59), (102, 0, 66, 61), (301, 0, 45, 42))
    p.pair("rolled-sleeve", "forearm", "flannel", 3.2, (15, 10), (-3, 0, 45, 42), (74, 3, 49, 44), (125, 2, 44, 41))
    p.pair("forearm", "forearm", "skin", 3.1, (12, 15), (98, 2, 39, 34), (182, 3, 39, 35), (238, 0, 31, 28))
    p.pair("picking-hand", "hand", "skin", 8, (12, 16), (-2, 0, 29, 26), (70, 4, 37, 32), (139, 0, 24, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-22, 0, 49, 48), (59, 0, 53, 50), (82, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-60, -27, 46, 44), (18, -18, 86, 72), (83, -6, 89, 76), (131, 0, 66, 60))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (30, 51, 42, 55), (89, 24, 77, 75), (139, 6, 69, 62))
    p.brush("seat", "stool", "stool", 1.7, (4, 5), (565, 0, 152, 152), (588, 0, 166, 166), (602, 0, 158, 158))
    p.brush("guitar-back", "guitar", "side", 6.5, (8, 9), (-275, 1, 46, 98), (-206, 1, 55, 193), (-115, 1, 56, 185), (26, 1, 55, 130), (139, 1, 55, 163), (204, 0, 47, 94), off=-137)
    p.brush("soundboard", "guitar", "top", 6.65, (7, 8), (-273, -54, 7, 97), (-205, -54, 7, 190), (-114, -54, 7, 183), (26, -54, 7, 128), (136, -54, 7, 160), (202, -54, 7, 92), off=-137)
    p.brush("neck-wood", "guitar", "finger", 6.8, (5, 6), (143, -50, 18, 30), (336, -50, 16, 26), (575, -48, 15, 23), off=-137)
    p.brush("headstock", "guitar", "side", 6.8, (5, 6), (574, -47, 12, 24), (638, -31, 12, 36), (729, -7, 12, 33), off=-137)
    p.brush("soundhole", "guitar", "finger", 6.8, (4, 4), (36, -62, 5, 15), (65, -62, 6, 47), (92, -62, 6, 49), (124, -62, 5, 20), off=-137)
    for side,k in [("front",-1),("back",1)]:
        for label,w in [("near",-1),("far",1)]:
            p.stroke("stool-"+side+"-"+label,"stool","stool",1.3,[(12,163*k,163*w,31,31),(239,128*k,128*w,25,25),(556,69*k,69*w,28,28)])
    p.stroke("foot-rung","stool","side",1.4,[(222,-149,-126,18,18),(222,-149,126,18,18)])
    p.stroke("strings","guitar","strings",7,[(-64,-69,-137,4,4),(207,-68,-137,4,4),(571,-65,-137,4,4)])


def scale500(p):
    p.brush("shirt", "torso", "flannel", 5, (17, 22), (-142, 0, 112, 155), (58, 0, 122, 167), (245, -8, 127, 174), (376, -3, 119, 174), (436, 0, 87, 129))
    p.brush("jeans-seat", "pelvis", "jean", 4, (17, 21), (-98, 0, 106, 135), (18, 0, 117, 144), (61, 0, 109, 136))
    p.pair("thigh", "thigh", "jean", 2, (17, 22), (-4, 0, 85, 78), (149, 4, 92, 81), (404, 0, 60, 53))
    p.pair("rolled-jean", "shank", "jean", 2.2, (15, 17), (-4, 0, 59, 52), (126, -9, 66, 56), (422, 0, 41, 41))
    p.pair("boots", "foot", "shoe", 2.4, (12, 13), (-49, -44, 34, 42), (55, -52, 34, 48), (136, -55, 26, 48))
    p.pair("toe", "toe", "shoe", 2.5, (10, 13), (-30, 27, 26, 47), (35, 21, 21, 44), (58, 17, 18, 35))
    p.pair("upper", "upper-arm", "flannel", 3, (19, 21), (-3, 0, 62, 59), (117, 0, 66, 61), (298, 0, 45, 43))
    p.pair("rolled-sleeve", "forearm", "flannel", 3.2, (15, 10), (-3, 0, 45, 42), (85, 3, 48, 44), (123, 2, 44, 41))
    p.pair("forearm", "forearm", "skin", 3.1, (12, 15), (96, 2, 39, 34), (193, 2, 38, 34), (236, 0, 31, 29))
    p.pair("picking-hand", "hand", "skin", 8, (12, 16), (-2, 0, 30, 26), (78, 4, 37, 32), (137, 0, 25, 21))
    p.brush("neck", "neck", "skin", 6.7, (12, 15), (-23, 0, 49, 48), (68, 0, 52, 50), (80, 0, 49, 47))
    p.brush("face", "head", "skin", 7, (15, 18), (-63, -24, 46, 44), (31, -15, 88, 73), (96, -4, 86, 76), (129, 0, 66, 60))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (36, 50, 43, 55), (99, 19, 81, 76), (137, 6, 69, 63))
    p.brush("seat", "stool", "stool", 1.7, (4, 5), (545, 0, 153, 153), (578, 0, 170, 170), (600, 0, 159, 159))
    p.brush("guitar-back", "guitar", "side", 6.5, (8, 9), (-272, 1, 47, 99), (-181, 1, 56, 195), (-101, 1, 56, 179), (21, 1, 55, 131), (143, 1, 55, 161), (200, 0, 48, 97), off=-137)
    p.brush("soundboard", "guitar", "top", 6.65, (7, 8), (-270, -54, 9, 97), (-178, -54, 9, 192), (-98, -54, 9, 175), (22, -54, 9, 130), (140, -54, 9, 158), (198, -54, 9, 94), off=-137)
    p.brush("neck-wood", "guitar", "finger", 6.8, (5, 6), (148, -50, 20, 31), (395, -50, 18, 26), (572, -48, 16, 24), off=-137)
    p.brush("headstock", "guitar", "side", 6.8, (5, 6), (572, -47, 13, 25), (658, -25, 13, 37), (727, -7, 13, 34), off=-137)
    p.brush("soundhole", "guitar", "finger", 6.8, (4, 4), (38, -64, 6, 17), (73, -64, 7, 48), (101, -64, 7, 45), (123, -64, 6, 21), off=-137)
    for side,k in [("front",-1),("back",1)]:
        for label,w in [("near",-1),("far",1)]:
            p.stroke("stool-"+side+"-"+label,"stool","stool",1.3,[(14,162*k,162*w,32,32),(297,118*k,118*w,26,26),(554,70*k,70*w,29,29)])
    p.stroke("foot-rung","stool","side",1.4,[(221,-149,-125,20,20),(221,-149,125,20,20)])


paint("seated-guitarist", PALETTE, "stool",
      ["Golden spruce and a dark soundhole lie across faded rose flannel.","Goldenes Fichtenholz und ein dunkles Schallloch liegen über verblichenem rosigem Flanell."],
      ["The right foot rests on the forward rung while the fret hand reaches toward the headstock.","Der rechte Fuß ruht auf der vorderen Sprosse, während die Greifhand zur Kopfplatte reicht."], [
    (50, scale50, [[[-217,-2],[32,0],[333,-5],[183,-33],[-92,-28]],[[-475,-3],[-105,0],[258,-6],[77,-34],[-290,-29]],[[-217,-290],[32,-475],[333,-108],[183,258],[-92,77]]],
     ["Six pale strings cross the dark soundhole.","Sechs helle Saiten kreuzen das dunkle Schallloch."],
     ["The stool splays beneath the boots.","Der Hocker spreizt sich unter den Stiefeln."],
     ["Tuner screws dissolve.","Wirbelschrauben entfallen."]),
    (100, scale100, [[[-229,-2],[46,0],[346,-5],[196,-48],[-91,-43]],[[-487,-3],[-91,0],[273,-6],[91,-49],[-289,-44]],[[-229,-289],[46,-487],[346,-107],[196,273],[-91,91]]],
     ["The waist separates two golden bouts.","Die Taille trennt zwei goldene Korpuswölbungen."],
     ["Three lines stand for six strings.","Drei Linien stehen für sechs Saiten."],
     ["Fine frets disappear.","Feine Bünde entfallen."]),
    (200, scale200, [[[-246,-2],[63,0],[365,-5],[214,-69],[-91,-64]],[[-506,-3],[-72,0],[290,-6],[109,-70],[-289,-65]],[[-246,-289],[63,-506],[365,-108],[214,290],[-91,109]]],
     ["The dark neck points past the left elbow.","Der dunkle Hals zeigt am linken Ellbogen vorbei."],
     ["One pale line follows the strings.","Eine helle Linie folgt den Saiten."],
     ["The tuners merge.","Die Wirbel verschmelzen."]),
    (500, scale500, [[[-268,-2],[85,0],[387,-5],[236,-101],[-91,-96]],[[-529,-3],[-48,0],[314,-6],[133,-102],[-288,-97]],[[-268,-288],[85,-529],[387,-107],[236,314],[-91,133]]],
     ["Spruce body and soundhole identify the instrument.","Fichtenkorpus und Schallloch kennzeichnen das Instrument."],
     ["Four legs support the seated player.","Vier Beine tragen den sitzenden Musiker."],
     ["Individual strings disappear.","Einzelne Saiten entfallen."]),
])
