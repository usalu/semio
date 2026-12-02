"""🖋️ The white cane cuts across dark trousers below a pale denim jacket and narrow black glasses."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin-medium","hair-brown","denim-jacket","denim-jeans","leather-boot","sunglass-polymer","bag-leather","cane-alu-white","grip-eva","nylon-roller"]
NOTES=text("The white cane cuts across dark trousers below a pale denim jacket and narrow black glasses.","Der weiße Langstock hebt sich vor dunklen Hosen unter einer hellen Jeansjacke und schmaler schwarzer Brille ab.")
DECISIONS=bilingual_decisions([['Jacket lapel, pocket flap and a satchel highlight.', 'Jackenrevers, Taschenklappe und Licht auf der Umhängetasche.'], ['The pale jacket carries two dark seams.', 'Die helle Jacke trägt zwei dunkle Nähte.'], ['One lapel and a white cane cut across dark jeans.', 'Revers und weißer Stock heben sich vor dunklen Jeans ab.'], ['Dark glasses and the roller tip remain legible.', 'Dunkle Brille und Rollspitze bleiben erkennbar.']],['The white cane cuts across dark trousers below a pale denim jacket and narrow black glasses.', 'Der weiße Langstock hebt sich vor dunklen Hosen unter einer hellen Jeansjacke und schmaler schwarzer Brille ab.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -8,816,0,108,136 -6,913,0,112,142 -4,1021,0,105,139
50 denim torso W y 2 -12,923,0,123,147 -8,978,0,119,145 -4,1128,0,107,132 5,1275,0,124,145 1,1391,0,107,153 -2,1463,0,62,81
100 denim torso W y 2 -13,924,0,122,147 -5,1095,0,109,136 4,1282,0,124,146 0,1393,0,107,153 -2,1463,0,62,82
200 denim torso W y 2 -12,925,0,124,147 -1,1140,0,112,138 4,1310,0,122,150 -2,1462,0,63,82
500 denim torso W y 2 -12,925,0,124,148 1,1205,0,114,141 3,1321,0,122,150 -2,1463,0,64,83
all throat neck W y 0 1,1430,0,53,45 0,1559,0,48,41
all cheek head W y 0 32,1497,0,30,27 24,1541,0,65,57 12,1602,0,83,70 3,1663,0,71,64
all swept-hair head K y 1 -42,1510,0,45,57 -34,1580,0,66,79 -14,1651,0,83,78 -14,1690,0,67,61 -21,1712,0,32,28
all dark-glasses head K y 5 78,1599,0,14,67 76,1622,0,17,71
all denim-arm arm-* W y 2 -2,1065,165,48,45 -3,1197,165,54,49 -2,1364,165,64,55 2,1408,164,45,47
all denim-forearm forearm-* W y 2 -1,837,165,37,35 3,950,165,44,41 -2,1092,165,49,45
all palm hand-* W y 0 5,727,164,27,17 4,781,165,40,25 0,845,165,30,22
all slacks thigh-* K y 3 2,478,85,54,47 -7,733,85,69,62 -6,925,85,80,68
all calf shank-* K y 3 0,78,85,42,38 -5,294,85,54,49 1,510,85,55,48
all ankle-boot foot-* K x 4 -61,46,85,46,42 -1,66,85,66,46 137,33,85,33,45
all toe toe-* K x 4 120,30,85,30,44 178,31,85,31,45 221,21,85,18,30
all satchel pelvis K y 6 -51,762,-210,72,48 -53,789,-210,91,67 -39,940,-211,97,67 -36,967,-209,78,58
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for id,ink,slot,rows in [
        ("grip","black",8,[(-.081,0,0,.015,.015),(.1,0,0,.016,.016)]),
        ("shaft","white",7,[(.095,0,0,.009,.009),(1.187,0,0,.008,.008)]),
        ("roller","white",9,[(1.176,0,0,.011,.011),(1.193,0,0,.021,.021),(1.216,0,0,.021,.021),(1.224,0,0,.01,.01)])]:
        k.limb(id,"cane",ink,rows,e=2,z=(.29,1.14,.86),material=M[slot])
    if s!="500":
        stroke(k,"lapel","torso","K",M[2],"78,1407,67,8 113,1302,39,2")
    if s in ("50","100"):
        stroke(k,"pocket-flap","torso","K",M[2],"108,1262,73,4 89,1249,110,4")
    if s=="50":
        stroke(k,"bag-flash","pelvis","W",M[6],"-110,911,-246,5 -127,845,-230,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"86,1604,40,8 66,1612,65,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"12,1652,64,13 44,1588,69,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","L",M[2],"71,1353,111,11 87,1300,91,2")

def draw(a,s):
    figure(Kit("person-with-white-cane",a,None),s)
def model(m,s):
    figure(Kit("person-with-white-cane",None,m),s)