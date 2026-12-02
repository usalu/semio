"""🎨 A sage loden coat and beret follow a red rollator carrying groceries."""
from brush_page import paint

PALETTE = {
    "coat": ("loden-wool", "sap-green-pale", .79),
    "beret": ("wool-beret", "alizarin-pale", .78),
    "pants": ("wool-trouser", "neutral-tint-pale", .73),
    "shoe": ("leather-shoe", "burnt-sienna", .58),
    "skin": ("skin-aged", "burnt-sienna-pale", .83),
    "silver": ("hair-white", "paper", .94),
    "rail": ("alu-red-paint", "alizarin", .62),
    "seat": ("nylon-seat", "neutral-tint", .52),
    "basket": ("nylon-grey", "neutral-tint-pale", .76),
    "tote": ("cotton-tote", "yellow-ochre-pale", .85),
    "tyre": ("pu-tyre", "neutral-tint", .47),
    "hub": ("alu-red-paint", "alizarin-pale", .75),
}


def walker(p,rails,braces,width,seat,basket,tote,radius,hubs):
    for side,k in [("near",-1),("far",1)]:
        for name,path in [("rail",rails),("brace",braces)]:
            p.stroke(name+"-"+side,"frame","rail",3,[(x,y,235*k,width,width) for x,y in path])
        p.stroke("grip-"+side,"frame","seat",3.4,[(85,775,235*k,width+2,width+2),(137,775,235*k,width+4,width+4),(193,774,235*k,width+2,width+2)])
        for axle,offset in [("wheel-rear",278),("wheel-front",232)]:
            v=k*offset/1000
            p.disc(axle+"-tyre-"+side,axle,(0,0),v-.017,v+.017,(radius/1000,radius/1000),"neutral-tint","pu-tyre",.47,2.4)
            if hubs:
                v+=k*.018
                p.disc(axle+"-hub-"+side,axle,(0,0),v-.005,v+.005,(.045,.045),"alizarin-pale","alu-red-paint",.75,2.5)
    for name,points,ink in [("shopping-basket",basket,"basket"),("canvas-tote",tote,"tote")]:
        a,b,c,d=points
        p.upright(name,"frame",ink,3.2,[((a[0]+d[0])/2,a[1],0,(d[0]-a[0])/2,a[2],4),((b[0]+c[0])/2,b[1],0,(c[0]-b[0])/2,b[2],5)])
    a,b,c,d=seat
    p.upright("folding-seat","frame","seat",3.5,[((a[0]+d[0])/2,a[1],0,(d[0]-a[0])/2,220,5),((b[0]+c[0])/2,b[1],0,(c[0]-b[0])/2,233,6)])

def scale50(p):
    p.brush("coat", "torso", "coat", 5, (17, 21), (-176, 0, 103, 145), (-90, 0, 113, 159), (21, -3, 117, 166), (144, -6, 121, 176), (283, -4, 115, 171), (353, 0, 88, 140))
    p.pair("hem", "thigh", "coat", 3.8, (12, 13), (-91, 0, 99, 81), (8, 0, 111, 86), (121, 0, 118, 91), (251, 0, 123, 93), (317, 0, 125, 94))
    p.brush("overlap", "pelvis", "coat", 4, (9, 13), (-324, 0, 118, 62), (-214, 0, 116, 70), (-91, 0, 109, 75), (21, 0, 100, 81))
    p.pair("knee", "thigh", "pants", 1.8, (14, 17), (260, 0, 63, 54), (327, 0, 64, 54), (379, 0, 54, 49))
    p.pair("trousers", "shank", "pants", 2, (14, 16), (-3, 0, 54, 49), (73, -10, 62, 53), (192, -7, 51, 45), (384, 0, 38, 38))
    p.pair("shoe", "foot", "shoe", 2.4, (10, 13), (-20, -62, 30, 36), (27, -36, 38, 41), (79, -5, 37, 44), (133, 21, 28, 42))
    p.pair("toe", "toe", "shoe", 2.5, (9, 11), (-28, 27, 25, 42), (9, 24, 24, 43), (48, 17, 17, 33))
    p.brush("neck", "neck", "skin", 6.7, (11, 14), (-19, 0, 46, 46), (27, 0, 48, 48), (66, 0, 45, 45))
    p.brush("face", "head", "skin", 7, (15, 19), (-41, -22, 43, 43), (3, -19, 75, 65), (66, -11, 91, 76), (122, 0, 83, 74), (163, 0, 61, 56))
    p.brush("silver", "head", "silver", 7.1, (8, 12), (23, 48, 39, 47), (74, 37, 53, 60), (126, 20, 72, 70), (162, 12, 52, 54))
    p.brush("beret", "head", "beret", 7.4, (10, 14), (100, 1, 86, 73), (120, -3, 101, 86), (139, 1, 109, 92), (158, 8, 90, 78), (173, 13, 57, 53), off=-9)
    p.pair("sleeve", "arm", "coat", 3, (19, 19), (-4, 0, 58, 56), (64, 0, 64, 58), (156, 0, 54, 49), (273, 0, 42, 40))
    p.pair("cuff", "forearm", "coat", 3.2, (14, 16), (-3, 0, 43, 41), (60, 3, 47, 44), (131, 2, 40, 37), (213, 0, 32, 30))
    p.pair("fist", "hand", "skin", 6.3, (12, 15), (-2, 0, 29, 26), (43, 4, 36, 32), (85, 6, 32, 28), (131, 0, 23, 20))
    walker(p,[(83,775),(151,776),(218,764),(274,698),(367,559),(477,393),(553,254),(520,103)],[(278,688),(220,518),(119,320),(7,109)],18,[(169,453),(174,477),(415,477),(420,452)],[(426,310,149),(446,420,179),(638,420,179),(624,311,150)],[(448,428,152),(460,540,166),(614,567,156),(633,430,151)],99,True)
    p.pencil_mm("brake-lever","frame",[(130,751,236),(166,733,236),(191,744,236)],5.4)


def scale100(p):
    p.brush("coat", "torso", "coat", 5, (17, 21), (-178, 0, 103, 145), (-53, 0, 115, 162), (77, -4, 118, 167), (259, -5, 119, 175), (351, 0, 89, 140))
    p.pair("hem", "thigh", "coat", 3.8, (12, 13), (-92, 0, 99, 82), (41, 0, 114, 87), (190, 0, 121, 92), (315, 0, 125, 94))
    p.brush("overlap", "pelvis", "coat", 4, (9, 13), (-322, 0, 118, 62), (-147, 0, 113, 73), (22, 0, 100, 81))
    p.pair("knee", "thigh", "pants", 1.8, (14, 17), (262, 0, 63, 54), (342, 0, 62, 54), (378, 0, 54, 49))
    p.pair("trousers", "shank", "pants", 2, (14, 16), (-3, 0, 55, 49), (91, -10, 62, 54), (384, 0, 38, 38))
    p.pair("shoe", "foot", "shoe", 2.4, (10, 13), (-20, -62, 30, 36), (40, -29, 39, 42), (133, 21, 29, 42))
    p.pair("toe", "toe", "shoe", 2.5, (9, 11), (-28, 27, 25, 43), (21, 21, 22, 42), (46, 17, 17, 33))
    p.brush("neck", "neck", "skin", 6.7, (11, 14), (-20, 0, 46, 46), (37, 0, 48, 48), (64, 0, 45, 45))
    p.brush("face", "head", "skin", 7, (15, 19), (-43, -22, 44, 43), (19, -17, 80, 68), (90, -7, 89, 75), (161, 0, 62, 57))
    p.brush("silver", "head", "silver", 7.1, (8, 12), (28, 47, 39, 47), (91, 32, 58, 65), (155, 14, 57, 56))
    p.brush("beret", "head", "beret", 7.4, (10, 14), (101, 2, 86, 73), (129, -2, 106, 88), (150, 5, 101, 86), (172, 13, 58, 53), off=-9)
    p.pair("sleeve", "arm", "coat", 3, (19, 19), (-4, 0, 58, 56), (83, 0, 64, 58), (181, 0, 51, 47), (271, 0, 43, 40))
    p.pair("cuff", "forearm", "coat", 3.2, (14, 16), (-3, 0, 43, 41), (75, 3, 47, 44), (211, 0, 32, 30))
    p.pair("fist", "hand", "skin", 6.3, (12, 15), (-2, 0, 29, 26), (55, 4, 36, 31), (130, 0, 23, 20))
    walker(p,[(84,774),(170,774),(224,758),(315,641),(450,443),(552,255),(521,105)],[(279,686),(202,486),(106,298),(6,108)],20,[(169,452),(176,478),(414,478),(420,452)],[(424,310,150),(446,424,180),(638,424,180),(624,311,151)],[(448,426,151),(462,545,167),(614,569,156),(633,429,151)],99,True)


def scale200(p):
    p.brush("coat", "torso", "coat", 5, (17, 21), (-180, 0, 103, 145), (-21, 0, 115, 162), (134, -6, 122, 174), (282, -4, 116, 171), (347, 0, 90, 140))
    p.pair("hem", "thigh", "coat", 3.8, (12, 13), (-94, 0, 99, 82), (75, 0, 116, 88), (236, 0, 123, 93), (313, 0, 124, 94))
    p.brush("overlap", "pelvis", "coat", 4, (9, 13), (-319, 0, 117, 62), (-109, 0, 111, 74), (22, 0, 101, 81))
    p.pair("knee", "thigh", "pants", 1.8, (14, 17), (264, 0, 64, 54), (354, 0, 60, 52), (377, 0, 54, 49))
    p.pair("trousers", "shank", "pants", 2, (14, 16), (-3, 0, 55, 49), (107, -9, 61, 53), (382, 0, 39, 38))
    p.pair("shoe", "foot", "shoe", 2.4, (10, 13), (-20, -62, 31, 37), (51, -22, 39, 43), (131, 20, 29, 42))
    p.pair("toe", "toe", "shoe", 2.5, (9, 11), (-29, 27, 26, 43), (27, 21, 22, 41), (46, 16, 17, 33))
    p.brush("neck", "neck", "skin", 6.7, (11, 14), (-21, 0, 46, 46), (44, 0, 48, 48), (63, 0, 46, 46))
    p.brush("face", "head", "skin", 7, (15, 19), (-49, -20, 44, 43), (37, -15, 85, 72), (102, -5, 87, 74), (158, 0, 64, 58))
    p.brush("silver", "head", "silver", 7.1, (8, 12), (32, 46, 40, 47), (105, 28, 63, 66), (151, 14, 58, 56))
    p.brush("beret", "head", "beret", 7.4, (10, 14), (103, 1, 86, 73), (136, 1, 108, 90), (169, 13, 65, 58), off=-9)
    p.pair("sleeve", "arm", "coat", 3, (19, 19), (-4, 0, 59, 56), (99, 0, 63, 58), (269, 0, 43, 40))
    p.pair("cuff", "forearm", "coat", 3.2, (14, 16), (-3, 0, 43, 41), (87, 3, 46, 43), (210, 0, 33, 30))
    p.pair("fist", "hand", "skin", 6.3, (12, 15), (-2, 0, 29, 26), (67, 4, 36, 31), (128, 0, 24, 21))
    walker(p,[(85,775),(185,772),(229,752),(360,571),(548,270),(521,104)],[(281,682),(174,439),(6,107)],22,[(169,450),(178,479),(412,479),(420,450)],[(424,309,151),(445,427,181),(637,427,181),(623,310,153)],[(447,427,153),(466,546,167),(613,569,158),(632,429,153)],99,True)


def scale500(p):
    p.brush("coat", "torso", "coat", 5, (17, 21), (-182, 0, 103, 145), (4, 0, 115, 162), (197, -6, 121, 175), (340, 0, 93, 144))
    p.pair("hem", "thigh", "coat", 3.8, (12, 13), (-95, 0, 99, 82), (99, 0, 116, 89), (309, 0, 124, 94))
    p.brush("overlap", "pelvis", "coat", 4, (9, 13), (-316, 0, 117, 63), (-79, 0, 109, 75), (21, 0, 101, 80))
    p.pair("knee", "thigh", "pants", 1.8, (14, 17), (267, 0, 63, 54), (361, 0, 59, 52), (375, 0, 54, 49))
    p.pair("trousers", "shank", "pants", 2, (14, 16), (-3, 0, 55, 49), (118, -8, 60, 53), (380, 0, 39, 38))
    p.pair("shoe", "foot", "shoe", 2.4, (10, 13), (-21, -62, 31, 37), (50, -22, 39, 43), (130, 20, 29, 42), (185, 45, 19, 32))
    p.brush("face", "head", "skin", 7, (15, 19), (-62, -15, 45, 43), (51, -13, 86, 73), (112, -3, 85, 73), (156, 0, 64, 58))
    p.brush("beret", "head", "beret", 7.4, (10, 14), (105, 2, 87, 74), (141, 3, 106, 90), (168, 13, 66, 59), off=-9)
    p.pair("sleeve", "arm", "coat", 3, (19, 19), (-4, 0, 59, 56), (108, 0, 62, 57), (267, 0, 43, 41))
    p.pair("cuff", "forearm", "coat", 3.2, (14, 16), (-3, 0, 43, 41), (95, 3, 46, 43), (208, 0, 33, 30))
    p.pair("fist", "hand", "skin", 6.3, (12, 15), (-2, 0, 29, 26), (76, 4, 36, 31), (126, 0, 24, 21))
    walker(p,[(87,773),(192,770),(232,748),(402,505),(547,277),(521,105)],[(282,680),(154,404),(7,106)],25,[(169,449),(180,481),(410,481),(420,450)],[(425,309,153),(447,429,182),(637,429,182),(623,311,154)],[(447,429,154),(471,548,167),(613,566,159),(630,431,155)],98,False)


paint("person-with-rollator", PALETTE, "frame",
      ["Red tubing supports a seated shopping basket ahead of a sage coat.","Rote Rohre tragen vor einem salbeigrünen Mantel einen Einkaufskorb."],
      ["Four wheels carry the basket low between the handles.","Vier Räder tragen den Korb tief zwischen den Griffen."], [
    (50, scale50, [[[-261,0],[49,2],[654,-2],[428,-36],[-136,-29]],[[-321,0],[4,2],[326,-4],[148,-40],[-211,-31]],[[-274,-263],[108,-315],[654,-274],[678,244],[398,304],[-227,265]]],
     ["A red fork frames each small wheel.","Eine rote Gabel rahmt jedes Rad."],
     ["The ochre tote rises above the basket.","Die ockergelbe Tasche ragt über den Korb."],
     ["Mesh openings dissolve.","Maschenlöcher entfallen."]),
    (100, scale100, [[[-274,-2],[61,3],[667,-5],[414,-53],[-149,-39]],[[-333,-2],[16,3],[337,-8],[134,-55],[-225,-42]],[[-288,-279],[123,-330],[667,-290],[693,259],[379,319],[-242,281]]],
     ["The pale beret rests on silver hair.","Die helle Baskenmütze liegt auf silbernem Haar."],
     ["The seat remains above the pitched legs.","Der Sitz bleibt über den schrägen Beinen."],
     ["Brake cables disappear.","Bremszüge entfallen."]),
    (200, scale200, [[[-289,-4],[78,4],[683,-10],[395,-77],[-168,-59]],[[-349,-5],[31,4],[351,-15],[118,-80],[-244,-61]],[[-306,-294],[139,-349],[686,-307],[713,279],[359,337],[-261,300]]],
     ["Two red rails brace four dark tyres.","Zwei rote Rohre verstreben vier dunkle Reifen."],
     ["The basket and tote retain different washes.","Korb und Tasche behalten unterschiedliche Lasuren."],
     ["Small handles dissolve.","Kleine Griffe entfallen."]),
    (500, scale500, [[[-307,-11],[98,5],[703,-19],[371,-109],[-189,-88]],[[-368,-11],[52,5],[371,-25],[97,-115],[-268,-91]],[[-327,-317],[159,-370],[709,-329],[736,301],[335,359],[-285,324]]],
     ["A red walker travels below the pale beret.","Ein roter Rollator fährt unter der hellen Baskenmütze."],
     ["The seat is a single dark bar.","Der Sitz ist ein dunkler Balken."],
     ["Wheel hubs merge.","Radnaben entfallen."]),
])
