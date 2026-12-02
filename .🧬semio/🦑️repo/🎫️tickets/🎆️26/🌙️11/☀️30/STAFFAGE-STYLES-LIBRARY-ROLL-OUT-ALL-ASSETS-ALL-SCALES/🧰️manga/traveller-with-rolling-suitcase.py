"""🖋️ A light long coat leads a ribbed dark cabin case on two wheels. A smaller satchel rests at the opposite hip."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","wool-coat","wool-scarf","wool-trouser","leather-shoe","leather-bag","polycarbonate","aluminium-tube","nylon-wheel"]
NOTES=text(*["A light long coat leads a ribbed dark cabin case on two wheels. A smaller satchel rests at the opposite hip.","Ein heller langer Mantel zieht einen dunklen gerippten Kabinenkoffer auf zwei Rädern. An der anderen Hüfte hängt die kleine Tasche."])
DECISIONS=bilingual_decisions([["Five suitcase ribs, coat pocket and notched lapel.","Fünf Kofferrippen, Manteltasche und Revers."],["Three ribs and the black lapel edge.","Drei Rippen und die schwarze Reverskante."],["Two ribs carry the shell texture.","Zwei Rippen kennzeichnen die Hartschale."],["A single light rib and the twin pulling rods.","Eine helle Rippe und zwei Zugstangen."]],["A light long coat leads a ribbed dark cabin case on two wheels. A smaller satchel rests at the opposite hip.","Ein heller langer Mantel zieht einen dunklen gerippten Kabinenkoffer auf zwei Rädern. An der anderen Hüfte hängt die kleine Tasche."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hem pelvis W y 2 -12,646,0,131,171 -13,726,0,126,164 -9,929,0,119,150 -7,1033,0,118,147
all waist lumbar W y 2 -10,953,0,120,146 -11,1084,0,117,142 -8,1285,0,122,147
50 upper torso W y 2 -10,1183,0,122,149 -8,1303,0,127,153 -2,1406,0,130,162 -5,1483,0,113,160 -2,1551,0,71,91
100 upper torso W y 2 -10,1184,0,123,150 -6,1339,0,129,156 -4,1462,0,124,163 -2,1551,0,72,92
200 upper torso W y 2 -10,1184,0,123,150 -2,1424,0,131,163 -2,1552,0,73,93
500 upper torso W y 2 -10,1185,0,124,151 -2,1436,0,131,164 -2,1552,0,74,94
all throat neck W y 0 0,1526,0,54,46 10,1688,0,49,43
all scarf torso K y 3 -2,1516,0,79,76 1,1566,0,72,68
all jaw head W y 0 49,1627,0,30,31 34,1678,0,68,61 21,1754,0,79,73 8,1803,0,70,64
all swept head K y 1 -19,1697,0,54,62 -12,1759,0,74,76 2,1810,0,77,69 -4,1840,0,29,34
all sleeves arm-* W y 2 -4,1128,194,53,49 -5,1319,194,61,57 -3,1479,194,67,65
all cuff forearm-* W y 2 0,870,225,39,36 0,1013,209,46,42 -2,1151,194,54,49
all hand hand-* W y 0 6,772,225,27,19 5,819,225,39,26 0,883,225,33,23
all trousers thigh-* K y 4 2,519,91,55,49 -6,754,91,70,63 -8,990,91,82,69
all calves shank-* K y 4 0,90,91,42,38 -6,341,91,54,48 1,547,91,56,50
all shoe foot-* K x 5 -67,48,91,48,45 -5,67,91,67,49 168,33,91,33,45
all toe toe-* K x 5 151,31,91,31,44 200,30,91,30,44 239,20,91,18,30
all bag bag K y/5 6 -5,850,-224,137,63 -2,879,-227,161,75 -1,1058,-225,159,73 -4,1084,-221,141,65
all strap bag K y 6 -2,1077,-227,15,12 -16,1291,-193,15,12 0,1512,-145,17,14
all shell suitcase K y/7 7 -737,44,225,102,172 -741,72,225,119,193 -743,503,225,118,193 -740,553,225,101,176
all handle suitcase K z/5 7 -643,1028,142,15,12 -643,1028,307,15,12
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",366),("r",84)):
        profile(k,"stand-foot-"+tag,"suitcase","K","y",M[9],f"-836,0,{z},20,13 -836,46,{z},20,14",exp=6)
    for tag,z in (("l",309),("r",141)):
        profile(k,"rod-"+tag,"suitcase","W","y",M[8],f"-643,534,{z},9,9 -643,1026,{z},9,9",exp=5)
    for tag,z in (("l",401),("r",49)):
        profile(k,"wheel-"+tag,"case-wheels","K","z",M[9],f"-620,36,{z-9},38,38 -620,36,{z+9},38,38",exp=2)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"fringe"+tag,"head","K",M[1],"27,1800,58,14 60,1743,66,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"97,1744,37,8 75,1756,60,2",sg)
    for i,z in enumerate((101,167,229,294,353) if s=="50" else (127,230,331) if s=="100" else (166,291) if s=="200" else (224,)):
        stroke(k,"rib-"+str(i),"suitcase","W",M[7],f"-858,446,{z},5 -858,123,{z},5")
    if s in ("50","100"):
        stroke(k,"lapel","torso","K",M[2],"66,1504,94,8 96,1381,67,2")
    if s=="50":
        stroke(k,"coat-pocket","lumbar","L",M[2],"64,1083,120,5 82,1055,106,2")
def draw(a,s):
    figure(Kit("traveller-with-rolling-suitcase",a,None),s)
def model(m,s):
    figure(Kit("traveller-with-rolling-suitcase",None,m),s)