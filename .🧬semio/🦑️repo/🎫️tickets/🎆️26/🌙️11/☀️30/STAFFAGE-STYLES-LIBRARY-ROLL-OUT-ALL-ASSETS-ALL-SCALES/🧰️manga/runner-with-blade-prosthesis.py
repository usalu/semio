"""🖋️ A white rim picks out the socket above a black carbon spring, opposite a pale running shoe."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","running-singlet","compression-shorts","running-shoe","silicone-liner","carbon-socket","carbon-blade"]
NOTES=text("A white rim picks out the socket above a black carbon spring, opposite a pale running shoe.","Eine weiße Kante betont den Schaft über der schwarzen Carbonfeder gegenüber dem hellen Laufschuh.")
DECISIONS=bilingual_decisions([['Shoe sole line and reflected light on carbon.', 'Sohlenlinie und Lichtreflex auf Carbon.'], ['A highlight follows the bent upper spring.', 'Ein Reflex folgt dem Knick der oberen Feder.'], ['One black singlet panel echoes the blade.', 'Ein schwarzer Einsatz am Trikot greift die Carbonfeder auf.'], ['Socket rim and curved spring beside the single shoe.', 'Schaftrand und gebogene Feder neben dem einzelnen Schuh.']],['A white rim picks out the socket above a black carbon spring, opposite a pale running shoe.', 'Eine weiße Kante betont den Schaft über der schwarzen Carbonfeder gegenüber dem hellen Laufschuh.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all shorts pelvis K y 3 -8,816,0,103,136 -6,921,0,113,144 -5,1011,0,101,135
50 vest torso W y 2 -7,939,0,110,137 -9,1045,0,106,131 -9,1186,0,104,123 -1,1361,0,127,148 -2,1468,0,121,159 -5,1536,0,65,84
100 vest torso W y 2 -7,940,0,111,138 -9,1129,0,104,126 -1,1371,0,128,149 -2,1469,0,120,158 -5,1536,0,66,85
200 vest torso W y 2 -7,941,0,112,139 -9,1171,0,106,127 -1,1413,0,128,155 -5,1536,0,67,86
500 vest torso W y 2 -7,942,0,112,139 -9,1179,0,107,128 0,1424,0,129,155 -5,1537,0,68,87
all throat neck W y 0 0,1512,0,53,45 10,1651,0,48,42
all face head W y 0 51,1588,0,30,30 33,1644,0,65,57 22,1724,0,80,71 10,1766,0,67,62
all crop head K y 1 -18,1657,0,50,59 -11,1727,0,72,73 3,1778,0,76,67 0,1809,0,29,33
all deltoid arm-* W y 0 -2,1127,180,43,38 -4,1299,180,51,43 0,1448,180,54,49 0,1481,180,42,42
all forearm forearm-* W y 0 1,872,180,30,26 3,1014,180,42,34 -2,1149,180,43,38
all palm hand-* W y 0 7,717,180,22,14 4,802,180,36,23 1,887,180,29,23
all quads thigh-* W y 0 2,485,90,52,45 -3,639,90,65,53 -7,853,90,74,63
all short-leg thigh-* K y 3 -4,736,90,71,60 -5,850,90,79,67 -6,942,90,81,69
all left-calf shank-l W y 0 2,66,90,33,30 -9,231,90,46,39 -11,357,90,55,47 1,509,90,53,46
all shoe foot-l W x 4 -61,42,90,42,40 -1,46,90,46,44 133,26,90,26,42
all toe toe-l W x 4 120,23,90,23,41 181,25,90,25,44 219,16,90,14,30
all liner shank-r W y 5 -1,373,-90,45,38 0,482,-90,52,46 1,506,-90,50,46
all socket shank-r K y 6 -4,305,-90,28,30 -6,355,-90,39,35 -2,450,-90,52,44 -2,473,-90,53,45
all spring-crown blade-r K y/6 7 -110,181,-90,17,28 -119,199,-90,17,29 -92,245,-90,15,29 -53,281,-90,13,28 -1,319,-90,13,28
all spring blade-tip-r K y/6 7 125,3,-90,41,29 74,16,-90,49,29 1,54,-90,31,29 -71,124,-90,20,29 -112,189,-90,15,28
"""
def figure(k,s):
    plates(k,s,M,BODY)
    if s!="500":
        stroke(k,"side-panel","torso","K",M[2],"19,1462,154,9 29,1113,124,3")
    if s in ("50","100"):
        stroke(k,"blade-glint","blade-r","W",M[7],"-99,235,-62,3 -55,274,-62,2")
    if s=="50":
        stroke(k,"sole-line","foot-l","K",M[4],"11,13,130,3 102,9,129,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"95,1712,37,8 74,1725,60,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"30,1770,56,14 56,1711,65,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","L",M[2],"82,1441,111,12 94,1381,96,2")

def draw(a,s):
    figure(Kit("runner-with-blade-prosthesis",a,None),s)
def model(m,s):
    figure(Kit("runner-with-blade-prosthesis",None,m),s)