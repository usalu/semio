"""🎨 An adult guiding a Dutch step-through bicycle by its swept handlebars."""
from brush_page import paint

PALETTE = {
    "coat": ("winter-jacket", "burnt-sienna-pale", .79),
    "rib": ("winter-jacket", "burnt-sienna", .57),
    "scarf": ("sweater-wool", "alizarin-pale", .80),
    "leg": ("denim", "shadow-blue", .78),
    "shoe": ("leather-shoe", "paper", .94),
    "skin": ("skin", "burnt-sienna-pale", .84),
    "hair": ("hair", "sepia", .42),
    "frame": ("paint", "sap-green", .54),
    "metal": ("chrome", "neutral-tint-pale", .75),
    "tyre": ("rubber", "neutral-tint", .50),
    "seat": ("saddle-skin", "sepia", .48),
}


def bicycle(p, quarter, tyre, rail, spokes, seatpost, loop, fork, bars):
    for axle in ("wheel-f","wheel-r"):
        for j in range(4):
            path=[]
            for x,y in quarter:
                for step in range(j):
                    x,y=-y,x
                path.append((x,y,0,tyre,tyre))
            p.stroke(axle+"-tyre-"+str(j),axle,"tyre",2,path)
        for j,(x,y) in enumerate(spokes):
            p.stroke(axle+"-spoke-"+str(j),axle,"metal",2.1,[(0,0,0,rail*.35,rail*.35),(x,y,0,rail*.35,rail*.35)])
        p.disc(axle+"-hub",axle,(0,0),-.037,.037,(.027,.027),"neutral-tint","alloy",.57,2.2)
    for name,points in [("seat-post",seatpost),("step-through",loop),("down-tube",[(369,741),(-101,302)]),("head-tube",[(299,931),(378,712)])]:
        p.stroke(name,"frame","frame",2.5,[(x,y,0,rail,rail) for x,y in points])
    for name,k in [("near",1),("far",-1)]:
        p.stroke("rear-triangle-"+name,"frame","frame",2.5,[(-103,302,31*k,rail*.7,rail*.7),(-579,345,65*k,rail*.7,rail*.7),(-300,792,23*k,rail*.7,rail*.7)])
        p.stroke("fork-"+name,"steer","metal",2.5,[(x,y,51*k,rail,rail) for x,y in fork])
        p.stroke("bar-"+name,"steer","metal",2.6,[(x,y,z*k,rail*.8,rail*.8) for x,y,z in bars])
        x,y,z=bars[-1]
        p.stroke("grip-"+name,"steer","seat",2.7,[(x+32,y+81,(z-25)*k,rail,rail),(x,y,z*k,rail,rail)])
    p.stroke("stem","steer","metal",2.6,[(0,0,0,rail,rail),(-94,45,0,rail,rail)])
    p.stroke("chain-cover","frame","frame",2.7,[(-580,345,-64,21,13),(-306,322,-61,32,14),(-107,303,-59,61,17)])


def scale50(p):
    p.brush("quilt", "torso", "coat", 6, (16, 26), (-155, 2, 110, 148), (-76, 2, 129, 169), (47, -1, 125, 158), (209, -7, 128, 169), (348, -5, 125, 176), (418, 1, 93, 142))
    p.brush("collar", "neck", "scarf", 6.4, (12, 15), (-24, 6, 69, 76), (8, 8, 78, 79), (45, 3, 68, 71), (74, 0, 56, 60))
    p.brush("face", "head", "skin", 7, (15, 18), (-52, -32, 45, 46), (-17, -24, 80, 67), (35, -16, 93, 78), (92, -4, 87, 75), (135, 1, 65, 58))
    p.brush("hair", "head", "hair", 7.3, (10, 13), (22, 49, 42, 55), (64, 36, 64, 70), (108, 14, 90, 81), (142, 6, 69, 61))
    p.brush("seat", "pelvis", "leg", 5.2, (18, 21), (-86, 4, 103, 129), (-19, 2, 116, 143), (68, 1, 109, 136))
    p.pair("jeans", "thigh", "leg", 4, (17, 22), (-2, 0, 86, 78), (93, 3, 94, 83), (246, 6, 80, 69), (418, 1, 59, 53))
    p.pair("cuffs", "shank", "leg", 4.2, (16, 18), (-3, 0, 59, 53), (87, -11, 68, 59), (209, -10, 57, 50), (409, 1, 41, 41))
    p.pair("heel", "foot", "shoe", 4.4, (12, 13), (-39, -45, 33, 40), (10, -49, 31, 45), (77, -52, 28, 49), (134, -54, 23, 46))
    p.pair("toe", "toe", "shoe", 4.5, (10, 12), (-32, 26, 24, 48), (7, 26, 23, 49), (53, 18, 16, 36))
    p.pair("sleeve", "upper-arm", "coat", 6.2, (18, 22), (-1, 0, 61, 60), (65, 2, 66, 62), (165, 2, 56, 52), (296, 0, 44, 42))
    p.pair("cuff", "forearm", "coat", 6.4, (15, 16), (-3, 0, 45, 43), (63, 4, 50, 46), (159, 2, 43, 39), (250, 0, 35, 33))
    p.pair("hand", "hand", "skin", 7, (13, 16), (-2, 0, 30, 29), (51, 5, 40, 34), (105, 6, 35, 29), (148, 2, 24, 22))
    p.brush("saddle", "frame", "seat", 3.2, (10, 12), (-477, 976, 24, 81), (-429, 974, 28, 90), (-370, 975, 29, 79), (-288, 976, 23, 46), (-230, 974, 16, 19))
    bicycle(p,[(327,0),(316,85),(283,163),(229,232),(163,282),(84,316),(0,327)],17,14,[(307,0),(219,216),(0,305),(-218,215),(-307,0),(-212,-219),(0,-306),(213,-216)], [(-103,302),(-151,420),(-217,594),(-300,798),(-365,954)],[(325,877),(263,720),(174,532),(65,433),(-62,415),(-171,486)], [(257,0),(371,1),(504,10),(585,27),(639,45)], [(-94,45,0),(-100,47,122),(-111,25,195),(-140,-45,237),(-169,-119,260),(-212,-225,292)])
    p.stroke("mudguard","frame","metal",2.4,[(-948,371,0,9,24),(-924,510,0,9,24),(-852,626,0,9,24),(-727,692,0,9,24),(-582,711,0,9,24),(-431,680,0,9,24),(-318,598,0,9,24)])
    p.pencil_mm("jacket-seam","torso",[(205,-84,-143),(193,-125,-53),(191,-129,14),(196,-106,116)],6.6)


def scale100(p):
    p.brush("quilt", "torso", "coat", 6, (18, 26), (-155, 1, 111, 148), (-54, 2, 128, 166), (95, -2, 125, 161), (309, -7, 130, 174), (417, 1, 94, 141))
    p.brush("collar", "neck", "scarf", 6.4, (13, 16), (-23, 6, 69, 75), (17, 8, 78, 80), (72, 1, 57, 62))
    p.brush("face", "head", "skin", 7, (16, 19), (-53, -31, 45, 46), (-9, -23, 84, 70), (55, -13, 92, 77), (134, 1, 66, 59))
    p.brush("hair", "head", "hair", 7.3, (11, 15), (27, 50, 43, 56), (75, 30, 70, 72), (118, 11, 90, 79), (142, 6, 66, 61))
    p.brush("seat", "pelvis", "leg", 5.2, (20, 22), (-87, 4, 104, 130), (-9, 2, 116, 143), (66, 1, 109, 135))
    p.pair("jeans", "thigh", "leg", 4, (18, 23), (-2, 0, 85, 78), (112, 3, 94, 82), (279, 5, 77, 66), (414, 1, 60, 53))
    p.pair("cuffs", "shank", "leg", 4.2, (18, 18), (-3, 0, 60, 53), (100, -11, 67, 59), (242, -8, 55, 48), (407, 1, 41, 41))
    p.pair("heel", "foot", "shoe", 4.4, (13, 14), (-40, -45, 33, 41), (25, -50, 31, 46), (133, -53, 24, 47))
    p.pair("toe", "toe", "shoe", 4.5, (12, 13), (-32, 26, 24, 48), (18, 24, 22, 47), (54, 18, 16, 35))
    p.pair("sleeve", "upper-arm", "coat", 6.2, (20, 23), (-1, 0, 61, 60), (88, 2, 66, 62), (203, 2, 52, 48), (294, 0, 44, 42))
    p.pair("cuff", "forearm", "coat", 6.4, (17, 17), (-3, 0, 45, 43), (81, 4, 49, 46), (248, 0, 35, 33))
    p.pair("hand", "hand", "skin", 7, (15, 17), (-2, 0, 31, 29), (65, 5, 40, 34), (146, 2, 24, 22))
    p.brush("saddle", "frame", "seat", 3.2, (12, 13), (-476, 976, 24, 82), (-405, 975, 29, 89), (-323, 976, 26, 58), (-229, 974, 16, 21))
    bicycle(p,[(326,0),(311,98),(267,188),(198,259),(100,310),(0,326)],18,16,[(306,0),(0,307),(-305,0),(0,-306)], [(-103,302),(-175,480),(-279,745),(-363,954)],[(324,876),(245,683),(162,518),(65,432),(-64,414),(-171,486)], [(257,0),(416,3),(562,20),(639,45)], [(-94,45,0),(-104,44,148),(-116,16,207),(-153,-78,246),(-212,-225,292)])
    p.stroke("rear-guard","frame","metal",2.4,[(-947,373,0,12,24),(-900,561,0,12,24),(-756,684,0,12,24),(-581,709,0,12,24),(-399,664,0,12,24),(-319,599,0,12,24)])


def scale200(p):
    p.brush("quilt", "torso", "coat", 6, (20, 27), (-154, 2, 112, 148), (-36, 2, 127, 164), (149, -4, 126, 164), (332, -6, 127, 175), (414, 1, 95, 141))
    p.brush("collar", "neck", "scarf", 6.4, (15, 18), (-24, 6, 69, 76), (24, 7, 76, 80), (71, 1, 59, 61))
    p.brush("face", "head", "skin", 7, (18, 21), (-61, -23, 45, 45), (-3, -21, 84, 71), (68, -9, 91, 78), (132, 1, 66, 60))
    p.brush("hair", "head", "hair", 7.3, (13, 16), (33, 49, 43, 56), (86, 23, 77, 76), (139, 7, 69, 63))
    p.brush("seat", "pelvis", "leg", 5.2, (21, 22), (-87, 4, 105, 131), (0, 1, 116, 142), (64, 1, 109, 135))
    p.pair("jeans", "thigh", "leg", 4, (20, 24), (-3, 0, 85, 78), (129, 3, 91, 80), (410, 1, 61, 53))
    p.pair("cuffs", "shank", "leg", 4.2, (19, 19), (-3, 0, 60, 53), (116, -10, 66, 58), (405, 1, 42, 41))
    p.pair("heel", "foot", "shoe", 4.4, (14, 16), (-40, -44, 34, 41), (38, -50, 31, 47), (131, -54, 24, 46))
    p.pair("toe", "toe", "shoe", 4.5, (13, 15), (-32, 26, 24, 48), (23, 23, 21, 46), (51, 17, 16, 36))
    p.pair("sleeve", "upper-arm", "coat", 6.2, (21, 23), (-2, 0, 61, 60), (98, 2, 65, 61), (292, 0, 45, 43))
    p.pair("cuff", "forearm", "coat", 6.4, (18, 19), (-3, 0, 45, 43), (91, 3, 49, 45), (246, 0, 36, 33))
    p.pair("hand", "hand", "skin", 7, (16, 19), (-2, 0, 31, 29), (73, 4, 39, 34), (144, 2, 25, 22))
    p.brush("saddle", "frame", "seat", 3.2, (14, 14), (-474, 976, 26, 83), (-390, 974, 30, 86), (-230, 974, 18, 23))
    bicycle(p,[(325,0),(301,124),(231,229),(127,299),(0,325)],20,19,[(300,0),(-154,265),(-152,-266)], [(-104,303),(-200,548),(-362,954)],[(324,874),(228,638),(152,505),(46,426),(-70,416),(-171,486)], [(257,0),(456,5),(639,45)], [(-94,45,0),(-106,40,158),(-130,-11,222),(-212,-224,291)])


def scale500(p):
    p.brush("quilt", "torso", "coat", 6, (22, 29), (-154, 2, 111, 147), (-16, 2, 127, 163), (178, -4, 126, 164), (345, -4, 126, 173), (410, 0, 96, 140))
    p.brush("face", "head", "skin", 7, (21, 22), (-74, -17, 46, 46), (4, -19, 86, 71), (76, -7, 90, 78), (130, 1, 65, 60))
    p.brush("hair", "head", "hair", 7.3, (15, 17), (40, 49, 44, 55), (95, 19, 80, 78), (138, 7, 68, 62))
    p.brush("seat", "pelvis", "leg", 5.2, (23, 23), (-88, 3, 105, 130), (3, 1, 115, 142), (63, 1, 110, 134))
    p.pair("jeans", "thigh", "leg", 4, (22, 25), (-3, 0, 85, 77), (145, 4, 90, 79), (408, 1, 61, 53))
    p.pair("cuffs", "shank", "leg", 4.2, (20, 21), (-3, 0, 60, 53), (126, -9, 65, 58), (402, 1, 42, 41))
    p.pair("heel", "foot", "shoe", 4.4, (16, 16), (-40, -44, 34, 41), (47, -51, 31, 48), (133, -54, 24, 47), (202, -60, 17, 33))
    p.pair("sleeve", "upper-arm", "coat", 6.2, (23, 25), (-2, 0, 61, 60), (110, 2, 65, 61), (289, 0, 45, 43))
    p.pair("cuff", "forearm", "coat", 6.4, (20, 20), (-3, 0, 45, 43), (99, 3, 49, 45), (243, 0, 36, 34))
    p.pair("hand", "hand", "skin", 7, (18, 21), (-2, 0, 31, 29), (80, 4, 39, 33), (142, 2, 25, 23))
    p.brush("saddle", "frame", "seat", 3.2, (16, 16), (-471, 976, 28, 82), (-380, 974, 31, 83), (-231, 975, 20, 25))
    bicycle(p,[(322,0),(296,126),(229,228),(128,295),(0,322)],23,23,[(298,0),(-151,260),(-149,-259)], [(-104,303),(-215,576),(-362,951)],[(324,871),(219,621),(127,487),(28,425),(-70,417),(-172,486)], [(257,0),(478,8),(638,45)], [(-94,45,0),(-108,37,170),(-135,-27,229),(-211,-224,290)])


paint("person-pushing-bicycle", PALETTE, "frame",
      ["An ochre walker guides a bottle-green step-through bicycle.","Eine ockerfarbene Figur führt ein flaschengrünes Durchstiegsrad."],
      ["Two open wheels frame the step-through and turn with their axles.","Zwei offene Räder rahmen den Durchstieg und drehen sich mit ihren Achsen."], [
    (50, scale50, [[[-962,0],[-441,7],[935,-2],[558,-37],[-657,-34]],[[-356,-1],[-3,4],[692,-6],[419,-36],[-244,-27]],[[-936,-301],[-501,-451],[882,-333],[919,27],[245,461],[-818,205]]],
     ["A green loop joins silver forks and swept grips.","Ein grüner Bogen verbindet silberne Gabeln und geschwungene Griffe."],
     ["Several spoke strokes keep the wheel open.","Einzelne Speichenstriche halten das Rad offen."],
     ["Spoke nipples dissolve.","Speichennippel entfallen."]),
    (100, scale100, [[[-975,-2],[-405,8],[945,-4],[539,-52],[-670,-43]],[[-369,-2],[19,5],[704,-8],[399,-55],[-256,-39]],[[-947,-311],[-489,-465],[897,-347],[931,38],[219,475],[-832,216]]],
     ["Rust quilting rises beside the low green frame.","Rostfarbene Steppung steht neben dem tiefen grünen Rahmen."],
     ["Four spoke directions describe each wheel.","Vier Speichenrichtungen beschreiben jedes Rad."],
     ["Pedal teeth disappear.","Pedalzähne entfallen."]),
    (200, scale200, [[[-988,-5],[-372,8],[959,-9],[516,-75],[-681,-61]],[[-383,-5],[32,6],[715,-13],[377,-77],[-268,-56]],[[-961,-329],[-472,-481],[910,-359],[944,53],[190,490],[-849,230]]],
     ["The pale forks straddle an open front wheel.","Die helle Gabel umfasst ein offenes Vorderrad."],
     ["Three spokes describe a turn.","Drei Speichen beschreiben die Drehung."],
     ["Guard edges disappear.","Schutzblechränder entfallen."]),
    (500, scale500, [[[-1007,-12],[-339,9],[975,-18],[492,-106],[-702,-89]],[[-402,-11],[49,8],[731,-22],[355,-112],[-288,-83]],[[-980,-348],[-451,-504],[931,-378],[962,71],[158,510],[-871,247]]],
     ["Two graphite rings and a green loop travel below the rider’s hands.","Zwei Graphitringe und ein grüner Bogen wandern unter den Händen."],
     ["The saddle becomes one dark stroke.","Der Sattel wird zu einem dunklen Strich."],
     ["The separate rear fender disappears.","Das einzelne hintere Schutzblech entfällt."]),
])
