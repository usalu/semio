"""🖋️ Ponytail, white headphone shells and bright watch face against a dark wristband, white sweatshirt and black jeans."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Ponytail, white headphone shells and bright watch face against a dark wristband, white sweatshirt and black jeans.","Pferdeschwanz, weiße Ohrmuscheln und helles Zifferblatt über dunklem Armband, weißem Sweatshirt und schwarzer Jeans."])
DECISIONS=bilingual_decisions([["Ponytail, white headphone shells and bright watch face against a dark wristband, white sweatshirt and black jeans.","Pferdeschwanz, weiße Ohrmuscheln und helles Zifferblatt über dunklem Armband, weißem Sweatshirt und schwarzer Jeans."],["Folded hood and pale dial contrast with black sleeves at the wrist.","Gefaltete Kapuze und helles Zifferblatt kontrastieren mit der dunklen Manschette."],["One bright watch face against a black wrist and pointed ponytail.","Helles Zifferblatt über schwarzem Handgelenk und spitzem Pferdeschwanz."],["Raised hand, inked ponytail and dark jeans below a white hoodie.","Gehobene Hand, schwarzer Pferdeschwanz und dunkle Jeans unter dem weißen Hoodie."]],["The bent left arm brings the watch to eye level.","Der linke Arm hebt die Uhr auf Augenhöhe."],["Printed lettering and woven seams.","Schriftzug und Webnähte."])
VOLUME_DECISIONS=DECISIONS

SWEAT={
 "50":"-14,887,0,131,146 -12,917,0,134,149 -8,1053,0,115,137 -9,1248,0,120,152 -10,1398,0,121,161 -12,1472,0,93,145 -13,1503,0,62,88",
 "100":"-13,887,0,133,148 -9,1047,0,116,138 -10,1389,0,123,161 -12,1471,0,94,146 -13,1504,0,63,88",
 "200":"-14,887,0,134,150 -8,1093,0,116,139 -9,1408,0,122,162 -12,1501,0,65,91",
 "500":"-14,885,0,134,151 -8,1393,0,123,162 -13,1504,0,67,92"}
CROWN={
 "50":"-16,1625,0,65,64 -14,1684,0,90,81 -10,1735,0,83,78 -16,1763,0,55,52 -21,1778,0,29,25",
 "100":"-16,1627,0,68,66 -10,1698,0,91,82 -14,1750,0,70,69 -20,1780,0,27,25",
 "200":"-18,1627,0,69,67 -11,1712,0,91,82 -19,1782,0,32,28",
 "500":"-18,1631,0,71,68 -12,1720,0,92,82 -20,1784,0,32,28"}
JEANS={
 "50":"2,488,88,56,52 6,537,88,61,55 2,713,89,77,65 -8,875,88,89,72 -4,945,86,80,68",
 "100":"1,489,88,57,53 4,609,89,66,59 -7,866,88,90,72 -5,944,86,80,68",
 "200":"1,487,88,58,53 -5,817,89,87,71 -4,946,86,81,69",
 "500":"1,488,88,59,54 -6,943,87,88,71"}
def figure(k,s):
    fine=s in ("50","100")
    rich=s=="50"
    def p(i,b,c,ax,mat,rows,sg=1):profile(k,i,b,c,ax,mat,rows,sg)
    def st(i,b,c,mat,ends,sg=1):stroke(k,i,b,c,mat,ends,sg)
    p("hoodie","torso","W","y","fleece-sweatshirt",SWEAT[s])
    p("rib-waist","pelvis","K","y","denim","-6,832,0,100,131 -7,909,0,115,145 -8,949,0,110,142")
    p("hood","torso","L" if fine else "W","y","fleece-sweatshirt","-78,1329,0,42,76 -78,1439,0,66,106 -50,1515,0,53,87")
    p("neck","neck","W","y","skin","-14,1476,0,56,49 7,1601,0,46,43")
    p("profile","head","W","y","skin","40,1538,0,30,31 27,1575,0,62,54 21,1648,0,87,72 6,1717,0,72,65")
    p("hair","head","K","y","hair",CROWN[s])
    p("ponytail","ponytail","K","y","hair",("-145,1490,0,11,12 -142,1528,0,28,31 -122,1600,0,36,37 -106,1663,0,23,27" if s!="500" else "-139,1504,0,12,12 -132,1582,0,30,31 -106,1665,0,24,28"))
    for suf,sg in (("l",1),("r",-1)):
        def limb(i,b,c,ax,mat,rows):p(i+"-"+suf,b+"-"+suf,c,ax,mat,rows,sg)
        limb("sleeve","arm","W","y","fleece-sweatshirt","2,1107,161,53,48 -2,1215,163,59,54 -4,1386,167,69,64 -3,1451,157,53,52")
        limb("lower-sleeve","forearm","W","y","fleece-sweatshirt","1,859,165,39,39 2,944,165,48,44 -2,1082,162,55,49 0,1130,162,51,47")
        limb("mitten","hand","W","y","skin","8,688,164,22,18 6,742,165,36,24 0,840,164,33,26 1,872,164,29,24")
        limb("slim-jean","thigh","K","y","denim",JEANS[s])
        limb("calf","shank","K","y","denim","1,106,88,42,38 -7,287,88,57,47 -5,397,88,63,51 2,523,88,55,51")
        limb("sneaker","foot","W","x","canvas-sneaker","-60,47,88,46,43 5,57,88,56,48 118,36,88,35,48 161,29,88,28,45")
        limb("white-toecap","toe","W","x","canvas-sneaker","131,31,88,30,44 182,30,88,30,47 212,24,88,20,32")
        st("swept-lock-"+suf,"head","K","hair","8,1680,63,19 62,1611,66,1",sg)
        if s!="500":
            p("headset-"+suf,"neck","K","y","headphone-polymer","14,1448,82,29,17 15,1480,84,38,19 11,1512,82,27,16",sg)
            if fine:
                p("ear-pad-"+suf,"neck","W","y","headphone-polymer","18,1461,94,24,9 18,1499,94,24,9",sg)
                st("lash-"+suf,"head","K","skin","95,1623,38,10 73,1633,65,3",sg)
                st("knee-fold-"+suf,"thigh-"+suf,"W","denim","49,536,109,7 38,509,125,1",sg)
                if rich:
                    st("lace-"+suf,"foot-"+suf,"K","canvas-sneaker","52,97,121,5 78,83,53,2",sg)
                    st("fringe-shard-"+suf,"head","K","hair","28,1687,44,12 86,1638,40,1",sg)
                    st("thumb-"+suf,"hand-"+suf,"W","skin","29,842,161,15 54,784,162,9",sg)
    p("leather-watchband","forearm-l","K","y","leather-strap","2,862,165,43,43 3,892,165,43,43")
    p("steel-watch","forearm-l","W","z","brushed-steel","3,879,202,20,18 4,879,211,20,18")
    if fine:
        st("minute-hand","forearm-l","K","brushed-steel","4,878,212,3 11,888,212,1")
        st("hood-fold","torso","K","fleece-sweatshirt","-112,1461,61,9 -100,1363,63,1")
        st("hood-string","torso","K","fleece-sweatshirt","73,1467,46,5 110,1355,41,3")
    if rich:
        st("hour-hand","forearm-l","K","brushed-steel","4,878,212,3 -4,880,212,1")
        st("temple-glint","head","W","hair","-27,1742,60,8 34,1717,71,2")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye-wedge","head",P([(.045,1.636+h),(.085,1.628+h),(.068,1.619+h)]),"black",role="texture",z=.102)

def draw(a,s):
    figure(Kit("person-checking-watch",a,None),s)
def model(m,s):
    figure(Kit("person-checking-watch",None,m),s)
