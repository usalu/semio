"""🖋️ A black scarf and square leather bag break up the commuter's pale knee-length overcoat."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","wool-coat","wool-scarf","wool-trouser","leather-shoe","leather-bag"]
NOTES=text(*["A black scarf and square leather bag break up the commuter's pale knee-length overcoat.","Schwarzer Schal und eckige Ledertasche gliedern den hellen knielangen Pendler­mantel."])
DECISIONS=bilingual_decisions([["Bag stitching, lapel notch and pocket opening.","Taschennaht, Reverskerbe und Tascheneingriff."],["Pocket edge and a single lapel stroke.","Taschenrand und ein Reversstrich."],["One dark lapel across the pale coat.","Ein dunkles Revers auf dem hellen Mantel."],["Black scarf and suspended bag accompany the walking silhouette.","Schwarzer Schal und hängende Tasche begleiten die Gehfigur."]],["A black scarf and square leather bag break up the commuter's pale knee-length overcoat.","Schwarzer Schal und eckige Ledertasche gliedern den hellen knielangen Pendler­mantel."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all skirt pelvis W y 2 -12,627,0,131,166 -12,698,0,127,162 -9,870,0,119,147 -7,1013,0,117,145
all lower-coat lumbar W y 2 -10,940,0,119,144 -12,1069,0,118,141 -7,1258,0,122,146
50 coat torso W y 2 -8,1147,0,122,148 -7,1261,0,127,151 -1,1394,0,130,162 -4,1461,0,113,159 -3,1525,0,71,91
100 coat torso W y 2 -8,1148,0,123,149 -5,1319,0,129,155 -3,1443,0,125,162 -3,1525,0,72,91
200 coat torso W y 2 -8,1148,0,124,149 -2,1389,0,131,162 -3,1526,0,73,92
500 coat torso W y 2 -8,1149,0,124,150 -2,1397,0,131,163 -3,1526,0,74,93
all neck neck W y 0 0,1500,0,54,46 10,1657,0,48,42
all scarf torso K y 3 -2,1488,0,80,75 -1,1539,0,72,68
all scarf-tip torso K y 3 82,1303,53,21,21 74,1411,63,21,25 38,1501,51,23,26
all jaw head W y 0 50,1592,0,28,30 33,1644,0,67,61 20,1722,0,80,73 8,1770,0,68,61
all hair head K y 1 -21,1651,0,50,59 -13,1718,0,72,75 1,1774,0,75,69 -3,1804,0,30,34
all upper arm-* W y 2 -4,1104,190,52,48 -5,1281,190,60,55 -2,1447,190,68,67
all forearm forearm-* W y 2 0,853,221,39,36 0,973,206,47,43 -2,1131,190,53,49
all palm hand-* W y 0 6,756,221,27,19 5,809,221,38,26 0,868,221,33,23
all trousers thigh-* K y 4 2,510,89,55,48 -6,738,89,69,62 -8,972,89,82,68
all shins shank-* K y 4 0,87,89,42,38 -7,326,89,54,48 1,536,89,56,50
all oxford foot-* K x 5 -67,48,89,48,44 -6,65,89,65,48 163,32,89,32,44
all toe toe-* K x 5 148,31,89,31,44 195,30,89,30,43 235,20,89,18,30
all bag bag K y/6 6 -7,832,-219,137,62 -3,866,-225,160,73 0,1011,-224,163,74 -1,1047,-219,142,66
all flap bag L y/7 6 -3,973,-291,149,8 -1,1024,-289,147,10
all strap bag K y 6 -1,1027,-222,15,12 -16,1260,-188,14,12 0,1508,-143,16,13
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"spike"+tag,"head","K",M[1],"24,1761,57,14 55,1701,66,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"96,1711,36,8 73,1723,59,2",sg)
    if s!="500":
        stroke(k,"lapel","torso","K",M[2],"63,1480,100,8 98,1363,70,2")
    if s in ("50","100"):
        stroke(k,"pocket","lumbar","K",M[2],"58,1093,122,6 86,1057,101,2")
    if s=="50":
        stroke(k,"strap-stitch","bag","W",M[6],"-20,1274,-196,3 -14,1214,-201,2")
def draw(a,s):
    figure(Kit("walking-commuter",a,None),s)
def model(m,s):
    figure(Kit("walking-commuter",None,m),s)