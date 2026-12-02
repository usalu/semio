"""🎨 A plum fleece, ochre jeans and blue ear cups surround a glint of phone glass."""
from brush_page import paint

PALETTE = {
    "jersey": ("fleece-sweatshirt", "alizarin-pale", .77),
    "rib": ("fleece-sweatshirt", "alizarin", .57),
    "jean": ("denim", "yellow-ochre-pale", .76),
    "shoe": ("canvas-sneaker", "neutral-tint-pale", .79),
    "skin": ("skin", "burnt-sienna-pale", .82),
    "hair": ("hair", "sepia", .42),
    "case": ("phone-glass-metal", "neutral-tint", .54),
    "glass": ("phone-glass-metal", "shadow-blue", .78),
    "ear": ("headphone-polymer", "shadow-blue", .70),
}


def scale50(p):
    p.brush("fleece", "torso", "jersey", 5, (15, 21), (-95, -17, 105, 159), (-12, -14, 125, 179), (125, -20, 125, 171), (295, -15, 137, 182), (392, -7, 121, 164), (461, -9, 62, 81))
    p.brush("rib", "torso", "rib", 5.2, (7, 9), (-103, -16, 101, 156), (-90, -17, 111, 164), (-57, -17, 115, 169), glaze=True)
    p.brush("seat", "pelvis", "jean", 3.5, (14, 18), (-124, 14, 92, 139), (-62, 9, 119, 156), (16, 0, 113, 151), (72, -6, 101, 141))
    p.pair("thigh", "thigh", "jean", 2.8, (15, 19), (-21, 9, 91, 85), (62, 5, 96, 81), (198, 2, 85, 70), (392, 0, 58, 50))
    p.pair("shin", "shank", "jean", 3, (12, 17), (-7, 0, 55, 49), (81, -12, 65, 54), (209, -7, 54, 46), (384, 1, 39, 39))
    p.pair("canvas", "foot", "shoe", 3.2, (11, 13), (-29, -74, 31, 34), (16, -52, 39, 43), (92, 2, 33, 48), (152, 24, 24, 48))
    p.pair("cap", "toe", "shoe", 3.3, (7, 10), (-23, 26, 25, 47), (14, 23, 22, 47), (46, 18, 16, 34))
    p.pair("arm", "arm", "jersey", 5.2, (15, 19), (-13, 0, 63, 57), (63, -1, 64, 59), (175, 1, 52, 49), (302, 0, 44, 41))
    p.pair("sleeve", "forearm", "jersey", 5.4, (12, 16), (-8, 0, 44, 41), (60, 3, 52, 46), (137, 3, 45, 40), (235, 0, 32, 32))
    p.pair("hand", "hand", "skin", 6, (11, 15), (-5, 0, 26, 28), (39, 5, 33, 36), (91, 7, 28, 33), (155, 0, 14, 18))
    p.brush("neck", "neck", "skin", 6.4, (12, 15), (-38, -22, 54, 53), (20, -12, 50, 48), (96, -2, 44, 43))
    p.brush("face", "head", "skin", 7, (11, 15), (-68, -39, 33, 40), (-31, -31, 68, 60), (30, -19, 89, 72), (91, -8, 86, 76), (135, -5, 53, 54))
    p.brush("fringe", "head", "hair", 7.3, (9, 13), (18, 52, 31, 50), (60, 41, 57, 64), (105, 17, 82, 74), (143, 4, 53, 55))
    p.brush("ponytail", "ponytail", "hair", 7.1, (8, 12), (2, 3, 27, 27), (28, 10, 34, 30), (63, 8, 20, 19))
    p.brush("headset", "head", "ear", 7.5, (7, 9), (15, 8, 23, 12), (42, 10, 40, 16), (75, 13, 25, 13), off=-78)
    p.brush("phone", "phone", "case", 7.2, (4, 5), (3, 0, 27, 4), (12, 0, 35, 4), (132, 0, 35, 4), (143, 0, 28, 4))
    p.brush("reflection", "phone", "glass", 7.4, (3, 4), (11, 0, 24, 2), (20, 0, 30, 2), (128, 0, 30, 2), (136, 0, 24, 2), off=5)


def scale100(p):
    p.brush("fleece", "torso", "jersey", 5, (15, 21), (-96, -16, 105, 160), (17, -16, 126, 180), (213, -18, 131, 178), (367, -9, 131, 174), (461, -8, 63, 82))
    p.brush("rib", "torso", "rib", 5.2, (7, 9), (-101, -16, 104, 158), (-79, -16, 113, 166), (-57, -17, 115, 169), glaze=True)
    p.brush("seat", "pelvis", "jean", 3.5, (14, 18), (-126, 13, 93, 140), (-42, 7, 119, 156), (69, -5, 101, 142))
    p.pair("thigh", "thigh", "jean", 2.8, (15, 19), (-20, 9, 92, 85), (86, 5, 94, 80), (243, 1, 77, 64), (397, 0, 56, 50))
    p.pair("shin", "shank", "jean", 3, (12, 17), (-6, 0, 56, 50), (99, -12, 65, 54), (385, 1, 40, 39))
    p.pair("canvas", "foot", "shoe", 3.2, (11, 13), (-30, -72, 31, 34), (32, -42, 40, 45), (151, 25, 26, 48))
    p.pair("cap", "toe", "shoe", 3.3, (7, 10), (-22, 26, 25, 47), (19, 23, 22, 46), (47, 18, 16, 34))
    p.pair("arm", "arm", "jersey", 5.2, (15, 19), (-11, 0, 64, 57), (91, 0, 61, 57), (303, 0, 45, 42))
    p.pair("sleeve", "forearm", "jersey", 5.4, (12, 16), (-7, 0, 45, 42), (77, 3, 52, 46), (234, 0, 32, 32))
    p.pair("hand", "hand", "skin", 6, (11, 15), (-4, 0, 27, 29), (54, 6, 33, 36), (151, 0, 16, 20))
    p.brush("neck", "neck", "skin", 6.4, (12, 15), (-36, -22, 55, 54), (26, -11, 50, 48), (97, -2, 45, 44))
    p.brush("face", "head", "skin", 7, (11, 15), (-69, -37, 35, 41), (-14, -27, 80, 65), (66, -12, 90, 75), (134, -4, 54, 55))
    p.brush("fringe", "head", "hair", 7.3, (9, 13), (20, 52, 32, 51), (84, 28, 71, 70), (142, 4, 54, 56))
    p.brush("ponytail", "ponytail", "hair", 7.1, (8, 12), (1, 4, 27, 28), (37, 12, 32, 29), (64, 8, 20, 19))
    p.brush("headset", "head", "ear", 7.5, (7, 9), (15, 8, 24, 12), (47, 11, 40, 17), (73, 13, 26, 13), off=-78)
    p.brush("phone", "phone", "case", 7.2, (4, 5), (4, 0, 28, 5), (15, 0, 35, 5), (132, 0, 35, 5), (142, 0, 29, 5))
    p.brush("reflection", "phone", "glass", 7.4, (3, 4), (12, 0, 25, 3), (25, 0, 30, 3), (133, 0, 26, 3), off=5)


def scale200(p):
    p.brush("fleece", "torso", "jersey", 5, (15, 21), (-95, -15, 105, 162), (77, -17, 127, 178), (325, -10, 134, 182), (459, -7, 65, 84))
    p.brush("rib", "torso", "rib", 5.2, (7, 9), (-101, -16, 106, 160), (-66, -16, 114, 169), glaze=True)
    p.brush("seat", "pelvis", "jean", 3.5, (14, 18), (-123, 12, 95, 141), (-21, 4, 117, 155), (68, -5, 102, 143))
    p.pair("thigh", "thigh", "jean", 2.8, (15, 19), (-19, 8, 92, 86), (127, 3, 91, 78), (397, 0, 57, 51))
    p.pair("shin", "shank", "jean", 3, (12, 17), (-6, -1, 57, 51), (121, -10, 63, 53), (384, 1, 40, 39))
    p.pair("canvas", "foot", "shoe", 3.2, (11, 13), (-28, -71, 32, 35), (53, -26, 39, 46), (152, 24, 26, 48))
    p.pair("cap", "toe", "shoe", 3.3, (7, 10), (-23, 26, 25, 47), (23, 22, 21, 45), (47, 18, 16, 35))
    p.pair("arm", "arm", "jersey", 5.2, (15, 19), (-10, 0, 64, 58), (124, 0, 58, 55), (301, 0, 46, 43))
    p.pair("sleeve", "forearm", "jersey", 5.4, (12, 16), (-6, 0, 46, 43), (97, 3, 49, 44), (234, 0, 34, 33))
    p.pair("hand", "hand", "skin", 6, (11, 15), (-4, 0, 28, 30), (63, 6, 33, 36), (151, 1, 17, 21))
    p.brush("neck", "neck", "skin", 6.4, (12, 15), (-34, -21, 56, 55), (31, -10, 51, 48), (97, -1, 45, 44))
    p.brush("face", "head", "skin", 7, (11, 15), (-67, -36, 37, 43), (13, -22, 86, 70), (87, -9, 86, 75), (132, -4, 55, 56))
    p.brush("fringe", "head", "hair", 7.3, (9, 13), (23, 50, 34, 53), (93, 23, 76, 71), (139, 4, 56, 57))
    p.brush("ponytail", "ponytail", "hair", 7.1, (8, 12), (2, 4, 28, 29), (43, 11, 30, 27), (63, 8, 21, 19))
    p.brush("headset", "head", "ear", 7.5, (7, 9), (17, 8, 26, 14), (50, 11, 39, 18), (73, 12, 27, 14), off=-78)
    p.brush("phone", "phone", "case", 7.2, (4, 5), (5, 0, 29, 6), (23, 0, 36, 6), (126, 0, 36, 6), (142, 0, 30, 6))
    p.brush("reflection", "phone", "glass", 7.4, (3, 4), (17, 0, 27, 3), (128, 0, 27, 3), off=5)


def scale500(p):
    p.brush("fleece", "torso", "jersey", 5, (15, 21), (-94, -15, 107, 164), (176, -15, 130, 179), (339, -10, 128, 175), (456, -8, 67, 86))
    p.brush("seat", "pelvis", "jean", 3.5, (14, 18), (-121, 12, 97, 142), (-8, 3, 118, 154), (66, -4, 104, 144))
    p.pair("thigh", "thigh", "jean", 2.8, (15, 19), (-18, 7, 94, 85), (151, 3, 88, 74), (398, 1, 60, 54))
    p.pair("shin", "shank", "jean", 3, (12, 17), (-5, -1, 58, 52), (136, -8, 61, 51), (382, 1, 42, 40))
    p.pair("canvas", "foot", "shoe", 3.2, (11, 13), (-28, -70, 33, 36), (59, -22, 38, 47), (153, 25, 26, 48))
    p.pair("cap", "toe", "shoe", 3.3, (7, 10), (-22, 27, 25, 48), (47, 19, 17, 36))
    p.pair("arm", "arm", "jersey", 5.2, (15, 19), (-9, 0, 65, 59), (144, 0, 56, 53), (300, 0, 47, 44))
    p.pair("sleeve", "forearm", "jersey", 5.4, (12, 16), (-5, 0, 47, 44), (118, 2, 46, 43), (232, 0, 35, 34))
    p.pair("hand", "hand", "skin", 6, (11, 15), (-3, 0, 29, 30), (70, 5, 32, 35), (151, 1, 18, 21))
    p.brush("neck", "neck", "skin", 6.4, (12, 15), (-32, -20, 56, 55), (95, -1, 46, 45))
    p.brush("face", "head", "skin", 7, (11, 15), (-66, -35, 39, 45), (40, -18, 90, 74), (131, -3, 57, 57))
    p.brush("fringe", "head", "hair", 7.3, (9, 13), (26, 48, 36, 55), (99, 20, 77, 71), (139, 4, 57, 59))
    p.brush("ponytail", "ponytail", "hair", 7.1, (8, 12), (4, 5, 29, 29), (60, 9, 24, 22))
    p.brush("headset", "head", "ear", 7.5, (7, 9), (19, 8, 28, 15), (55, 11, 36, 18), (69, 12, 29, 15), off=-78)
    p.brush("phone", "phone", "case", 7.2, (4, 5), (6, 0, 31, 7), (30, 0, 38, 7), (121, 0, 38, 7), (142, 0, 32, 7))


paint("standing-phone-user", PALETTE, "pelvis",
      ["Mauve fleece and ochre denim frame a raised phone.","Malvenfarbenes Fleece und ockerfarbener Denim rahmen das angehobene Telefon."],
      ["A small dark rectangle follows the scrolling hand.","Ein kleines dunkles Rechteck folgt der scrollenden Hand."], [
    (50, scale50, [[[-170,-2],[18,0],[216,-5],[117,-29],[-76,-24]],[[-211,-3],[-5,0],[230,-6],[113,-30],[-108,-25]],[[-170,-108],[18,-211],[216,10],[117,230],[-76,113]]],
     ["The ear cup clears the fringe.","Die Hörmuschel hebt sich vom Pony ab."],
     ["Blue glass catches the light.","Blaues Glas fängt das Licht."],
     ["Fine seams dissolve.","Feine Nähte verschwinden."]),
    (100, scale100, [[[-183,-2],[21,0],[227,-5],[124,-40],[-81,-35]],[[-224,-3],[-3,0],[240,-6],[119,-41],[-113,-36]],[[-183,-113],[21,-224],[227,8],[124,240],[-81,119]]],
     ["The ponytail turns with the head.","Der Pferdeschwanz folgt dem Kopf."],
     ["The cuff meets the palm.","Das Bündchen trifft die Handfläche."],
     ["Laces disappear.","Schnürsenkel verschwinden."]),
    (200, scale200, [[[-195,-2],[31,0],[244,-5],[138,-57],[-82,-52]],[[-240,-3],[5,0],[261,-6],[133,-58],[-117,-53]],[[-195,-117],[31,-240],[244,11],[138,261],[-82,133]]],
     ["Warm trouser legs bracket the shoes.","Warme Hosenbeine rahmen die Schuhe."],
     ["A pale dash marks the screen.","Ein heller Strich zeigt den Bildschirm."],
     ["Fine creases merge.","Feine Falten verschmelzen."]),
    (500, scale500, [[[-211,-2],[44,0],[267,-5],[156,-79],[-83,-74]],[[-260,-3],[14,0],[281,-6],[148,-80],[-123,-75]],[[-211,-123],[44,-260],[267,11],[156,281],[-83,148]]],
     ["Phone and headphones define the gesture.","Telefon und Kopfhörer bestimmen die Geste."],
     ["The sleeves unite into one wash.","Die Ärmel verschmelzen zu einer Lasur."],
     ["The screen reflection disappears.","Der Lichtreflex entfällt."]),
])
