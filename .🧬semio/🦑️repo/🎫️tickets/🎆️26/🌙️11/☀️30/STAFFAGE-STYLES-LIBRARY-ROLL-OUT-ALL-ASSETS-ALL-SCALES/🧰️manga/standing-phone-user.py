"""🖋️ A black ponytail and neck headphones frame the pale hood. The phone travels with the texting hand."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece-sweatshirt","denim","canvas-sneaker","headphone-polymer","phone-glass-metal"]
NOTES=text(*["A black ponytail and neck headphones frame the pale hood. The phone travels with the texting hand.","Schwarzer Pferdeschwanz und Kopfhörer rahmen die helle Kapuze. Das Handy folgt der schreibenden Hand."])
DECISIONS=bilingual_decisions([["Ponytail tie, headphone cord and screen border.","Haargummi, Kopfhörerkabel und Bildschirmrand."],["A pale tie divides the dark ponytail.","Ein helles Band gliedert den dunklen Pferdeschwanz."],["Glass and earcups mark the phone equipment.","Display und Ohrmuscheln kennzeichnen die Geräte."],["A single black phone moves from hand to ear.","Eine schwarze Handyform folgt der Hand zum Ohr."]],["A black ponytail and neck headphones frame the pale hood. The phone travels with the texting hand.","Schwarzer Pferdeschwanz und Kopfhörer rahmen die helle Kapuze. Das Handy folgt der schreibenden Hand."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -8,801,0,105,135 -7,905,0,115,146 -8,1008,0,103,135
50 hoodie torso W y 2 -33,882,0,119,145 -39,1006,0,118,143 -34,1138,0,110,134 -22,1290,0,125,146 -15,1394,0,108,151 -21,1451,0,64,84
100 hoodie torso W y 2 -33,884,0,120,146 -37,1070,0,114,139 -22,1294,0,126,147 -16,1396,0,109,151 -21,1452,0,65,84
200 hoodie torso W y 2 -33,885,0,121,146 -34,1138,0,113,138 -18,1340,0,123,150 -21,1452,0,66,85
500 hoodie torso W y 2 -33,886,0,122,147 -34,1160,0,114,139 -18,1349,0,124,150 -21,1453,0,67,86
all hood torso L y 2 -87,1335,0,60,78 -85,1411,0,62,82 -56,1465,0,46,62
all throat neck W y 0 -18,1428,0,49,43 10,1565,0,45,41
all cheek head W y 0 51,1508,0,26,28 33,1557,0,63,56 22,1635,0,76,69 10,1680,0,66,60
all crop head K y 1 -31,1557,0,47,59 -19,1622,0,65,73 -2,1681,0,75,68 -8,1716,0,28,33
all tail ponytail K y 1 -115,1485,0,11,13 -108,1537,0,26,27 -101,1595,0,24,27 -90,1616,0,14,18
all upper arm-* W y 2 -3,1071,153,49,44 -6,1240,153,56,50 -3,1398,153,62,55
all sleeve forearm-* W y 2 -1,827,153,37,33 1,964,153,44,39 -2,1092,153,50,45
all palm hand-* W y 0 5,694,153,21,15 5,759,153,36,23 1,844,153,30,22
all slacks thigh-* K y 3 2,478,85,51,46 -7,689,85,65,59 -8,915,85,79,67
all calves shank-* K y 3 1,78,85,39,35 -7,309,85,51,46 1,501,85,53,47
all sneaker foot-* W x 4 -61,44,85,44,41 -2,55,85,55,45 145,31,85,31,43
all toe toe-* W x 4 136,28,85,28,42 176,29,85,29,43 204,20,85,17,28
"""
def figure(k,s):
    plates(k,s,M,BODY)
    k.limb("phone","phone","black",[(0,0,0,.035,.004),(.147,0,0,.035,.004)],e=9,z=(.25,.4,1.52),material=M[6])
    if s!="500":
        k.limb("glass","phone","white",[(.009,0,.004,.03,.001),(.138,0,.004,.03,.001)],e=10,z=(.251,.4,1.52),material=M[6])
    for tag,sg in (("l",1),("r",-1)):
        profile(k,"earcup"+tag,"neck","K","z",M[5],"22,1461,60,31,40 22,1461,85,32,40",sg,exp=2)
        stroke(k,"fringe"+tag,"head","K",M[1],"23,1670,56,14 50,1618,64,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1624,35,8 70,1635,56,2",sg)
    if s in ("50","100"):
        stroke(k,"tie","ponytail","W",M[1],"-102,1597,20,5 -85,1600,25,3")
        stroke(k,"fold","torso","L",M[2],"63,1364,109,10 76,1310,96,2")
    if s=="50":
        stroke(k,"cord","torso","K",M[5],"49,1433,60,4 79,1320,41,2")
def draw(a,s):
    figure(Kit("standing-phone-user",a,None),s)
def model(m,s):
    figure(Kit("standing-phone-user",None,m),s)