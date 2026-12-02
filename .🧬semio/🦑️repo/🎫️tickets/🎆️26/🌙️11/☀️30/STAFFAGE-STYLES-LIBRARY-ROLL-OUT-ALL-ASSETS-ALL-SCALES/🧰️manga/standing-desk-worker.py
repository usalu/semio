"""🖋️ A tall worker in a pale sweatshirt types above twin telescoping desk legs."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece-sweatshirt","denim","canvas-sneaker","desk-laminate","steel-powder","drive-housing","laptop-aluminium","display-glass"]
NOTES=text(*["A tall worker in a pale sweatshirt types above twin telescoping desk legs.","Eine große Person im hellen Sweatshirt tippt über den beiden Teleskopbeinen des Stehpults."])
DECISIONS=bilingual_decisions([["Keyboard, drawstring and shoulder shadow.","Tastatur, Kordel und Schulterschatten."],["Keyboard and one shoulder fold.","Tastatur und eine Schulterfalte."],["Bright laptop inside the heavy monitor border.","Heller Bildschirm innerhalb des dunklen Randes."],["Two uprights hold the desk beneath the open laptop.","Zwei Stützen tragen die Platte unter dem offenen Laptop."]],["A tall worker in a pale sweatshirt types above twin telescoping desk legs.","Eine große Person im hellen Sweatshirt tippt über den beiden Teleskopbeinen des Stehpults."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -8,840,0,105,135 -7,937,0,116,145 -8,1051,0,104,135
all waist lumbar W y 2 -34,915,0,122,142 -40,1023,0,117,138 -32,1241,0,112,135
50 fleece torso W y 2 -32,1143,0,114,141 -29,1246,0,119,144 -19,1374,0,126,150 -14,1450,0,110,152 -18,1517,0,64,85
100 fleece torso W y 2 -32,1144,0,115,142 -24,1311,0,123,147 -16,1451,0,111,152 -18,1517,0,65,86
200 fleece torso W y 2 -32,1144,0,116,142 -20,1390,0,125,151 -18,1518,0,66,87
500 fleece torso W y 2 -32,1145,0,117,143 -19,1402,0,126,151 -18,1518,0,67,88
all hood torso L y 2 -93,1396,0,59,80 -94,1467,0,64,86 -62,1528,0,47,63
all neck neck W y 0 -19,1495,0,48,42 9,1629,0,45,40
all jaw head W y 0 49,1573,0,28,30 34,1625,0,64,57 21,1702,0,77,69 10,1750,0,66,59
all hair head K y 1 -48,1535,0,35,46 -45,1614,0,48,65 -19,1702,0,66,74 -1,1757,0,71,65 -5,1787,0,27,34
all sleeve arm-* W y 2 -3,1113,159,47,43 -5,1286,159,55,49 -3,1444,159,62,54
all wrist forearm-* W y 2 -1,863,159,36,33 1,1006,159,42,37 -3,1138,159,49,44
all fingers hand-* W y 0 7,727,159,21,15 5,795,159,36,23 1,877,159,29,21
all jeans thigh-* K y 3 2,496,88,54,46 -8,721,88,65,58 -9,951,88,80,68
all calf shank-* K y 3 2,83,88,39,35 -7,305,88,51,46 1,519,88,54,48
all shoe foot-* W x 4 -61,45,88,45,42 -1,56,88,56,45 146,31,88,31,43
all toe toe-* W x 4 136,28,88,28,43 185,31,88,31,44 222,21,88,19,30
all board desk W y/26 5 555,980,0,351,700 555,1007,0,352,700
all laptop laptop L y/16 8 434,1008,0,121,178 435,1026,0,122,178
all screen screen K y/18 9 554,1024,0,4,178 485,1245,0,4,178
all reflection screen W y/18 9 548,1040,0,2,163 485,1231,0,2,163
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",535),("r",-535)):
        profile(k,"foot-"+tag,"desk-lift","K","y",M[6],f"548,0,{z},301,39 548,29,{z},300,39",exp=8)
        profile(k,"column-"+tag,"desk-lift","W","y",M[6],f"554,24,{z},40,33 554,543,{z},40,33",exp=8)
        profile(k,"telescoping-"+tag,"desk","L","y",M[6],f"554,525,{z},33,27 554,986,{z},33,27",exp=8)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"spike"+tag,"head","K",M[1],"19,1740,58,14 50,1679,66,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1690,36,9 71,1702,60,2",sg)
    if s in ("50","100"):
        profile(k,"keyboard","laptop","K","y",M[8],"438,1026,0,67,135 438,1028,0,68,135",exp=12)
        stroke(k,"shoulder-shadow","torso","L",M[2],"65,1450,102,12 75,1394,91,2")
    if s=="50":
        stroke(k,"drawstring","torso","K",M[2],"50,1487,47,4 81,1373,40,2")
def draw(a,s):
    figure(Kit("standing-desk-worker",a,None),s)
def model(m,s):
    figure(Kit("standing-desk-worker",None,m),s)