"""🖋️ A pale sweater rounds over the moving belly above dark leggings. Hair falls down the back in one black lock."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","knit-wool-sweater","stretch-leggings","leather-ankle-boot"]
NOTES=text("A pale sweater rounds over the moving belly above dark leggings. Hair falls down the back in one black lock.","Der helle Pullover wölbt sich über dem beweglichen Bauch und dunklen Leggings. Eine schwarze Haarsträhne fällt über den Rücken.")
DECISIONS=bilingual_decisions([['Hair ribbon, knit line and sweater hem.', 'Haarlicht, Stricklinie und Pulloversaum.'], ['The knit line marks the shoulder above the belly.', 'Eine Stricklinie kennzeichnet die Schulter oberhalb des Bauchs.'], ['One hem line follows the belly.', 'Eine Saumlinie folgt der Bauchwölbung.'], ['A single pale belly mass contrasts with black leggings.', 'Die helle Bauchwölbung hebt sich von schwarzen Leggings ab.']],['A pale sweater rounds over the moving belly above dark leggings. Hair falls down the back in one black lock.', 'Der helle Pullover wölbt sich über dem beweglichen Bauch und dunklen Leggings. Eine schwarze Haarsträhne fällt über den Rücken.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis K y 3 -22,775,0,124,145 -21,869,0,128,152 -18,958,0,120,143
all back lumbar W y 2 -45,844,0,128,144 -49,945,0,146,153 -42,1091,0,132,147 -34,1210,0,119,145
50 bump belly W y 2 35,846,0,86,109 64,887,0,114,141 85,948,0,153,161 97,1023,0,168,173 90,1101,0,162,165 65,1168,0,126,150 29,1214,0,97,128
100 bump belly W y 2 35,845,0,88,109 72,903,0,130,148 97,1016,0,168,173 87,1111,0,161,165 31,1214,0,98,129
200 bump belly W y 2 35,844,0,89,110 78,926,0,145,155 98,1026,0,167,174 81,1132,0,146,157 31,1213,0,98,130
500 bump belly W y 2 36,844,0,90,111 79,928,0,146,156 98,1027,0,167,173 79,1136,0,145,157 31,1213,0,99,130
all bust torso W y 2 -21,1105,0,121,144 -13,1224,0,128,152 -4,1313,0,141,153 -15,1379,0,111,148 -22,1430,0,71,86
all throat neck W y 0 -18,1402,0,51,44 9,1547,0,46,41
all cheek head W y 0 49,1494,0,26,29 32,1544,0,64,58 22,1621,0,78,71 10,1664,0,65,58
all hair head K y 1 -70,1423,0,32,31 -58,1483,0,48,57 -34,1563,0,58,66 -10,1643,0,81,75 -13,1698,0,27,32
all sleeve arm-* W y 2 -1,1054,160,52,55 -7,1231,160,61,64 -7,1378,159,68,67
all cuff forearm-* W y 2 0,815,160,37,35 0,937,160,44,40 -1,1084,160,53,52
all palm hand-* W y 0 6,665,160,22,14 4,733,160,39,23 1,831,160,32,22
all leggings thigh-* K y 3 2,467,85,54,49 -8,692,85,68,60 -13,907,85,83,70
all calf shank-* K y 3 0,78,85,38,34 -8,307,85,51,46 1,499,85,53,47
all boot foot-* K x 4 -61,47,85,47,43 -9,74,85,74,46 124,33,85,33,42
all toe toe-* K x 4 115,29,85,29,41 166,30,85,30,44 207,20,85,18,30
"""
def figure(k,s):
    plates(k,s,M,BODY)
    if s!="500":
        stroke(k,"elastic-hem","belly","K",M[2],"140,898,104,4 94,891,141,2")
    if s in ("50","100"):
        stroke(k,"cable-knit","torso","L",M[2],"84,1370,87,5 109,1304,89,3")
    if s=="50":
        stroke(k,"hair-ribbon","head","W",M[1],"-59,1557,56,4 -65,1499,41,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"95,1609,35,8 75,1620,58,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"20,1647,60,14 51,1588,65,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","L",M[2],"71,1353,110,11 85,1305,98,2")

def draw(a,s):
    figure(Kit("pregnant-person",a,None),s)
def model(m,s):
    figure(Kit("pregnant-person",None,m),s)