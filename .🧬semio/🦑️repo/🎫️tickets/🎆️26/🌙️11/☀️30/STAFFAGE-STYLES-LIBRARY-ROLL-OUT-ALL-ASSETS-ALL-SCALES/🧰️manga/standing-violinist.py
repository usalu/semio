"""🖋️ A dark sweatshirt frames a pale violin with a pinched waist, an ebony fingerboard and a long bow."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece-sweatshirt","denim","canvas-sneaker","violin-wood","ebony","pernambuco-horsehair"]
NOTES=text(*["A dark sweatshirt frames a pale violin with a pinched waist, an ebony fingerboard and a long bow.","Vor dem dunklen Sweatshirt liegen die helle Geige mit schmaler Taille, schwarzem Griffbrett und langem Bogen."])
DECISIONS=bilingual_decisions([["String, paired sound holes and separate bow hair.","Saite, zwei Schalllöcher und eigener Bogenbezug."],["Sound holes and a light shoulder fold.","Schalllöcher und helle Schulterfalte."],["The two sound holes frame the fingerboard.","Die beiden Schalllöcher rahmen das Griffbrett."],["Pinched body, scroll and bow remain articulated.","Taillierter Korpus, Schnecke und Bogen bleiben beweglich."]],["A dark sweatshirt frames a pale violin with a pinched waist, an ebony fingerboard and a long bow.","Vor dem dunklen Sweatshirt liegen die helle Geige mit schmaler Taille, schwarzem Griffbrett und langem Bogen."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis W y 3 -8,805,0,105,135 -7,905,0,114,144 -8,1008,0,103,135
all waist lumbar K y 2 -32,886,0,119,145 -39,1006,0,118,141 -32,1190,0,112,135
50 sweat torso K y 2 -30,1098,0,113,139 -28,1191,0,117,141 -20,1302,0,126,150 -16,1396,0,107,150 -21,1455,0,63,82
100 sweat torso K y 2 -30,1098,0,114,140 -25,1248,0,121,145 -16,1397,0,108,151 -21,1455,0,64,83
200 sweat torso K y 2 -30,1099,0,115,140 -19,1325,0,125,151 -21,1455,0,65,84
500 sweat torso K y 2 -30,1100,0,116,141 -18,1334,0,125,151 -21,1456,0,66,85
all hood torso K y 2 -85,1348,0,61,83 -86,1406,0,61,87 -61,1466,0,47,63
all neck neck W y 0 -18,1435,0,49,42 9,1568,0,46,41
all jaw head W y 0 52,1505,0,27,29 35,1561,0,64,58 22,1635,0,78,70 9,1682,0,67,61
all hair head K y 1 -31,1557,0,45,58 -22,1632,0,67,73 -2,1683,0,73,69 -7,1718,0,28,33
all sleeves arm-* K y 2 -3,1068,153,49,46 -5,1244,153,57,51 -2,1396,153,65,57
all wrist forearm-* K y 2 0,827,153,36,33 1,964,153,45,40 -2,1092,153,50,45
all palm hand-* W y 0 5,701,153,18,14 4,769,153,37,24 0,843,153,30,22
all jeans thigh-* W y 3 2,475,85,54,47 -6,692,85,66,60 -8,916,85,80,68
all calf shank-* W y 3 2,76,85,40,36 -6,311,85,52,47 2,501,85,54,48
all shoe foot-* K x 4 -61,44,85,44,40 -3,57,85,57,46 145,31,85,31,44
all toe toe-* K x 4 136,28,85,28,42 178,30,85,30,43 208,20,85,17,29
"""
def figure(k,s):
    plates(k,s,M,BODY)
    k.limb("resonator","violin","white",[(.004,0,0,.014,.035),(.028,0,0,.021,.081),(.085,0,0,.024,.104),(.131,0,0,.022,.094),(.162,0,0,.021,.059),(.201,0,0,.021,.054),(.246,0,0,.022,.083),(.299,0,0,.02,.079),(.345,0,0,.015,.033)],e=2.5,z=(.43,.57,1.58),material=M[5])
    k.limb("fingerboard","violin","black",[(.177,.023,0,.006,.02),(.453,.023,0,.008,.015),(.541,.022,0,.01,.014)],e=6,z=(.432,.572,1.582),material=M[6])
    k.limb("scroll","violin","white",[(.527,.019,0,.012,.014),(.553,.028,0,.023,.019),(.582,.025,0,.016,.018),(.599,.017,0,.008,.014)],e=2.5,z=(.434,.574,1.584),material=M[5])
    k.cone("stick","bow","black",(0,0,0),(.747,0,0),.005,.003,local=True,z=(.52,.72,1.56),role="body",material=M[7])
    k.cone("horsehair","bow","white",(.034,.016,0),(.742,.005,0),.003,.002,local=True,z=(.521,.721,1.561),role="body",material=M[7])
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"fringe"+tag,"head","K",M[1],"24,1681,59,14 58,1614,64,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1625,34,8 73,1634,57,2",sg)
            k.cone("f-hole"+tag,"violin","black",(.152,.023,.045*sg),(.213,.023,.031*sg),.004,.003,local=True,z=(.44,.58,1.6),material=M[6])
    if s in ("50","100"):
        stroke(k,"shoulder-light","torso","W",M[2],"66,1376,106,10 77,1328,93,2")
    if s=="50":
        k.cone("string","violin","white",(.164,.034,0),(.543,.034,0),.002,.001,local=True,z=(.445,.59,1.61),material=M[6])
def draw(a,s):
    figure(Kit("standing-violinist",a,None),s)
def model(m,s):
    figure(Kit("standing-violinist",None,m),s)