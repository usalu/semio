"""🎨 Oversized blueberry fleece, honey-coloured sneakers and coral ear cups."""
from brush_page import paint

PALETTE = {
    "hood": ("fleece-sweatshirt", "ultramarine-pale", .81),
    "rib": ("fleece-sweatshirt", "shadow-blue", .73),
    "denim": ("denim", "neutral-tint-pale", .78),
    "shoe": ("canvas-sneaker", "yellow-ochre-pale", .84),
    "skin": ("skin", "burnt-sienna-pale", .83),
    "hair": ("hair", "sepia", .44),
    "cup": ("headphone-polymer", "alizarin-pale", .83),
    "band": ("headphone-polymer", "alizarin", .66),
    "phone": ("phone-glass-metal", "neutral-tint", .57),
}


def scale50(p):
    p.brush("hoodie", "torso", "hood", 5, (15,21), (-95, -17, 103, 156), (29, -19, 125, 174), (217, -16, 132, 180), (365, -7, 122, 169), (436, -5, 65, 84))
    p.brush("hem", "torso", "rib", 5.2, (6,8), (-104, -16, 100, 154), (-89, -17, 108, 160), (-66, -17, 112, 164))
    p.brush("seat", "pelvis", "denim", 3.2, (12,17), (-123, 12, 91, 136), (-48, 7, 116, 150), (68, -5, 98, 137))
    p.pair("thigh", "thigh", "denim", 2.4, (14,18), (-15, 4, 83, 77), (78, 4, 91, 79), (203, 1, 77, 64), (397, 0, 55, 48))
    p.pair("shin", "shank", "denim", 2.7, (12,17), (-5, 0, 52, 47), (86, -11, 61, 51), (215, -7, 50, 43), (387, 1, 36, 35))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-28, -71, 30, 33), (21, -48, 40, 44), (94, -4, 37, 46), (150, 22, 28, 44))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-22, 28, 26, 45), (17, 26, 23, 45), (47, 19, 17, 33))
    p.pair("arm", "arm", "hood", 5.4, (15,19), (-10, 0, 60, 54), (78, 1, 64, 58), (187, 2, 52, 47), (297, 0, 45, 41))
    p.pair("lower", "forearm", "hood", 5.5, (13,16), (-8, 0, 44, 40), (62, 3, 50, 44), (136, 2, 43, 38), (235, 0, 32, 31))
    p.pair("hand", "hand", "skin", 6, (10,14), (-5, 0, 25, 26), (42, 3, 33, 35), (93, 5, 28, 31), (157, 1, 15, 19))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-35, -21, 51, 50), (26, -11, 48, 45), (92, -2, 43, 41))
    p.brush("face", "head", "skin", 7, (11,14), (-65, -36, 35, 40), (-24, -27, 72, 61), (35, -17, 87, 72), (91, -7, 82, 72), (130, -3, 52, 54))
    p.brush("hair", "head", "hair", 7.1, (9,13), (-5, 51, 28, 45), (44, 41, 51, 58), (93, 25, 75, 71), (139, 5, 54, 55))
    p.brush("cup-l", "head", "cup", 7.4, (6,8), (12, 5, 21, 11), (32, 7, 38, 17), (62, 8, 35, 17), (81, 9, 20, 11), off=79)
    p.brush("cup-r", "head", "cup", 7.5, (6,8), (12, 5, 21, 11), (32, 7, 38, 17), (62, 8, 35, 17), (81, 9, 20, 11), off=-79)
    p.brush("screen", "phone", "phone", 7.2, (4,5), (4, 0, 26, 4), (14, 0, 35, 4), (129, 0, 35, 4), (142, 0, 27, 4))
    p.stroke("headband","head","band",7.3,[(48,9,-84,8,9),(107,6,-76,8,9),(144,5,-45,8,9),(153,5,0,8,9),(144,5,45,8,9),(107,6,76,8,9),(48,9,84,8,9)])


def scale100(p):
    p.brush("hoodie", "torso", "hood", 5, (15,21), (-94, -17, 104, 157), (79, -18, 128, 176), (321, -10, 127, 174), (436, -5, 66, 85))
    p.brush("hem", "torso", "rib", 5.2, (6,8), (-103, -16, 101, 156), (-82, -17, 110, 162), (-65, -17, 114, 165))
    p.brush("seat", "pelvis", "denim", 3.2, (12,17), (-121, 12, 93, 138), (-26, 6, 117, 151), (68, -5, 99, 138))
    p.pair("thigh", "thigh", "denim", 2.4, (14,18), (-15, 4, 84, 78), (102, 3, 90, 78), (396, 0, 56, 48))
    p.pair("shin", "shank", "denim", 2.7, (12,17), (-5, 0, 53, 48), (104, -11, 61, 52), (387, 1, 37, 35))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-27, -71, 31, 34), (39, -36, 41, 45), (150, 22, 29, 44))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-22, 28, 27, 46), (22, 25, 23, 44), (47, 19, 17, 34))
    p.pair("arm", "arm", "hood", 5.4, (15,19), (-10, 0, 61, 55), (101, 1, 62, 57), (298, 0, 45, 42))
    p.pair("lower", "forearm", "hood", 5.5, (13,16), (-7, 0, 45, 41), (79, 3, 50, 44), (234, 0, 33, 32))
    p.pair("hand", "hand", "skin", 6, (10,14), (-4, 0, 26, 27), (57, 4, 33, 35), (156, 1, 16, 19))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-34, -21, 52, 51), (35, -10, 48, 45), (91, -2, 44, 42))
    p.brush("face", "head", "skin", 7, (11,14), (-64, -36, 36, 41), (-7, -24, 77, 65), (66, -11, 87, 73), (130, -3, 53, 55))
    p.brush("hair", "head", "hair", 7.1, (9,13), (-4, 51, 29, 46), (66, 33, 63, 65), (138, 5, 55, 56))
    p.brush("cup-l", "head", "cup", 7.4, (6,8), (13, 5, 22, 12), (46, 7, 39, 18), (80, 9, 22, 12), off=79)
    p.brush("cup-r", "head", "cup", 7.5, (6,8), (13, 5, 22, 12), (46, 7, 39, 18), (80, 9, 22, 12), off=-79)
    p.brush("screen", "phone", "phone", 7.2, (4,5), (4, 0, 27, 5), (23, 0, 36, 5), (123, 0, 36, 5), (142, 0, 28, 5))
    p.stroke("headband","head","band",7.3,[(47,9,-84,9,10),(119,6,-67,9,10),(153,5,0,9,10),(119,6,67,9,10),(47,9,84,9,10)])


def scale200(p):
    p.brush("hoodie", "torso", "hood", 5, (15,21), (-92, -16, 106, 159), (135, -17, 130, 177), (350, -8, 125, 172), (435, -5, 67, 86))
    p.brush("hem", "torso", "rib", 5.2, (6,8), (-101, -16, 103, 158), (-64, -17, 115, 166))
    p.brush("seat", "pelvis", "denim", 3.2, (12,17), (-120, 11, 95, 139), (-9, 5, 116, 151), (67, -4, 101, 139))
    p.pair("thigh", "thigh", "denim", 2.4, (14,18), (-14, 4, 85, 79), (134, 2, 87, 75), (396, 0, 57, 50))
    p.pair("shin", "shank", "denim", 2.7, (12,17), (-5, 0, 54, 49), (125, -10, 60, 51), (386, 1, 38, 36))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-26, -70, 32, 35), (57, -23, 41, 46), (149, 22, 30, 45))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-21, 28, 27, 46), (27, 24, 22, 43), (46, 19, 18, 34))
    p.pair("arm", "arm", "hood", 5.4, (15,19), (-9, 0, 62, 56), (125, 1, 59, 55), (297, 0, 46, 43))
    p.pair("lower", "forearm", "hood", 5.5, (13,16), (-6, 0, 46, 42), (98, 2, 48, 42), (233, 0, 34, 33))
    p.pair("hand", "hand", "skin", 6, (10,14), (-3, 0, 27, 28), (69, 4, 32, 34), (155, 1, 17, 20))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-33, -20, 53, 52), (47, -8, 48, 45), (91, -2, 44, 42))
    p.brush("face", "head", "skin", 7, (11,14), (-63, -35, 38, 42), (16, -20, 83, 69), (87, -7, 83, 72), (129, -3, 55, 56))
    p.brush("hair", "head", "hair", 7.1, (9,13), (-1, 50, 31, 48), (80, 28, 69, 67), (137, 5, 56, 57))
    p.brush("cup-l", "head", "cup", 7.4, (6,8), (14, 5, 24, 13), (52, 8, 38, 18), (78, 9, 24, 13), off=79)
    p.brush("cup-r", "head", "cup", 7.5, (6,8), (14, 5, 24, 13), (52, 8, 38, 18), (78, 9, 24, 13), off=-79)
    p.brush("screen", "phone", "phone", 7.2, (4,5), (5, 0, 29, 6), (30, 0, 36, 6), (117, 0, 36, 6), (141, 0, 30, 6))
    p.stroke("headband","head","band",7.3,[(46,9,-84,10,11),(126,6,-60,10,11),(153,5,0,10,11),(126,6,60,10,11),(46,9,84,10,11)])


def scale500(p):
    p.brush("hoodie", "torso", "hood", 5, (15,21), (-90, -16, 108, 161), (179, -16, 131, 178), (357, -8, 123, 169), (432, -5, 70, 89))
    p.brush("seat", "pelvis", "denim", 3.2, (12,17), (-118, 10, 97, 140), (8, 4, 116, 150), (66, -4, 102, 140))
    p.pair("thigh", "thigh", "denim", 2.4, (14,18), (-13, 3, 86, 80), (153, 2, 85, 73), (394, 1, 59, 52))
    p.pair("shin", "shank", "denim", 2.7, (12,17), (-4, 0, 55, 50), (140, -9, 58, 50), (384, 1, 39, 37))
    p.pair("shoe", "foot", "shoe", 3, (10,13), (-25, -68, 34, 37), (71, -15, 40, 46), (148, 22, 31, 45))
    p.pair("toe", "toe", "shoe", 3.1, (8,11), (-20, 29, 28, 47), (46, 19, 19, 35))
    p.pair("arm", "arm", "hood", 5.4, (15,19), (-8, 0, 63, 57), (145, 1, 58, 53), (295, 0, 47, 44))
    p.pair("lower", "forearm", "hood", 5.5, (13,16), (-5, 0, 47, 43), (113, 2, 46, 41), (232, 0, 35, 34))
    p.pair("hand", "hand", "skin", 6, (10,14), (-2, 0, 28, 29), (79, 4, 31, 33), (153, 1, 18, 21))
    p.brush("neck", "neck", "skin", 6.4, (11,15), (-32, -20, 54, 53), (90, -2, 45, 43))
    p.brush("face", "head", "skin", 7, (11,14), (-61, -34, 40, 44), (41, -15, 86, 72), (128, -3, 56, 58))
    p.brush("hair", "head", "hair", 7.1, (9,13), (1, 49, 33, 50), (90, 23, 72, 68), (136, 5, 58, 59))
    p.brush("cup-l", "head", "cup", 7.4, (6,8), (15, 5, 26, 14), (59, 8, 36, 18), (77, 9, 26, 14), off=79)
    p.brush("cup-r", "head", "cup", 7.5, (6,8), (15, 5, 26, 14), (59, 8, 36, 18), (77, 9, 26, 14), off=-79)
    p.brush("screen", "phone", "phone", 7.2, (4,5), (6, 0, 31, 7), (37, 0, 37, 7), (110, 0, 37, 7), (141, 0, 31, 7))
    p.stroke("headband","head","band",7.3,[(44,9,-84,11,12),(131,6,-53,11,12),(153,5,0,11,12),(131,6,53,11,12),(44,9,84,11,12)])


paint("teenager-with-headphones", PALETTE, "pelvis",
      ["Coral headphones encircle the bowed head above a blue sweatshirt.","Korallenfarbene Kopfhörer umschließen den gesenkten Kopf über einem blauen Sweatshirt."],
      ["The small phone follows the texting hand while the head nods.","Das kleine Telefon folgt der tippenden Hand, während der Kopf nickt."], [
    (50, scale50, [[[-168,-2],[14,0],[211,-4],[113,-22],[-77,-17]],[[-210,-2],[-4,0],[210,-4],[103,-23],[-107,-18]],[[-168,-107],[14,-210],[211,0],[113,210],[-77,103]]],
     ["The band arches over dark hair.","Der Bügel wölbt sich über dunklem Haar."],
     ["Two thick cups frame the cheeks.","Zwei dicke Muscheln rahmen die Wangen."],
     ["Brand marks disappear.","Markenzeichen entfallen."]),
    (100, scale100, [[[-180,-2],[22,0],[225,-4],[124,-37],[-79,-32]],[[-221,-2],[0,0],[222,-4],[111,-38],[-110,-33]],[[-180,-110],[22,-221],[225,1],[124,222],[-79,111]]],
     ["Ochre shoes anchor the slouch.","Ockerfarbene Schuhe tragen die gebeugte Haltung."],
     ["The hem darkens beneath the hoodie.","Der Saum verdunkelt sich unter dem Kapuzenpullover."],
     ["Laces fade.","Schnürsenkel verschwinden."]),
    (200, scale200, [[[-198,-2],[30,0],[244,-4],[137,-56],[-84,-51]],[[-240,-2],[6,0],[242,-4],[124,-57],[-117,-52]],[[-198,-117],[30,-240],[244,1],[137,242],[-84,124]]],
     ["The phone sits between both palms.","Das Telefon liegt zwischen beiden Handflächen."],
     ["One blue wash holds the torso.","Eine blaue Lasur fasst den Rumpf."],
     ["Fingers merge.","Finger verschmelzen."]),
    (500, scale500, [[[-219,-2],[40,0],[265,-4],[153,-73],[-89,-68]],[[-259,-2],[11,0],[263,-4],[137,-74],[-124,-69]],[[-219,-124],[40,-259],[265,2],[153,263],[-89,137]]],
     ["The tilted head keeps its coral rim.","Der geneigte Kopf behält den korallenfarbenen Rand."],
     ["The sleeves meet the handset.","Die Ärmel treffen das Telefon."],
     ["The ribbed hem dissolves.","Der Rippensaum entfällt."]),
])
