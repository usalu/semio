"""🖋️ A capped operative pulls a pallet of wrapped cartons by the open steel tiller."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-underwear","cotton-sock","hivis-softshell","fleece-liner","cotton-workwear","leather-work-boot","fabric-glove","wool-cap","bone","painted-steel","polyurethane","spruce-pallet","wrapped-cartons"]
NOTES=text(*["A capped operative pulls a pallet of wrapped cartons by the open steel tiller.","Ein Arbeiter mit Mütze zieht eine Palette folierter Kartons an der offenen Stahldeichsel."])
DECISIONS=bilingual_decisions([["Pallet runners, timber blocks, wrap seam and shipping label.","Kufen, Holzklötze, Foliennaht und Versandetikett."],["Three carton courses frame an open handle.","Drei Kartonlagen fassen die offene Deichsel ein."],["Two stacked loads above fork and steering wheels.","Zwei Ladungslagen über Gabel und Lenkrädern."],["Bright freight, black handle and booted pulling figure.","Helle Fracht, dunkle Deichsel und ziehende Figur in Stiefeln."]],["A capped operative pulls a pallet of wrapped cartons by the open steel tiller.","Ein Arbeiter mit Mütze zieht eine Palette folierter Kartons an der offenen Stahldeichsel."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all belt pelvis K y 6 -4,860,0,111,135 -2,968,0,125,155 -2,1045,0,111,139
50 jacket torso L y 4 -8,963,0,117,148 -9,1012,0,129,160 -17,1134,0,122,149 -20,1325,0,126,150 -20,1451,0,131,166 -16,1504,0,113,167 -11,1549,0,61,75
100 jacket torso L y 4 -8,963,0,118,149 -9,1014,0,130,161 -19,1221,0,122,149 -21,1442,0,131,165 -16,1506,0,113,168 -11,1549,0,63,76
200 jacket torso W y 4 -9,963,0,120,150 -12,1023,0,131,161 -20,1258,0,124,151 -18,1482,0,126,169 -11,1548,0,65,77
500 jacket torso W y 4 -11,963,0,122,151 -12,1043,0,131,162 -19,1273,0,125,152 -18,1484,0,127,169 -11,1548,0,66,79
all flash torso W y 4 -17,1159,0,125,153 -18,1195,0,125,153
all neck neck W y 0 0,1504,0,45,46 5,1642,0,45,42
all chin head W y 0 30,1578,0,37,35 22,1619,0,66,60 9,1691,0,84,75 1,1753,0,78,68
all cap head K y 9 -5,1700,0,88,80 -8,1749,0,93,82 -14,1791,0,68,67 -24,1818,0,27,34
all cuff head D y 9 -4,1698,0,88,82 -6,1722,0,94,83
all bicep arm-* L y 4 -2,1150,185,51,43 -9,1291,185,59,48 -10,1427,185,59,55 -7,1500,185,55,49
all sleeve forearm-* L y 4 0,891,185,33,32 -5,973,185,46,39 -4,1092,185,50,45 -3,1171,185,52,43
all gauntlet hand-* K y 8 6,739,185,20,17 4,802,185,39,26 1,903,185,35,28
all cargo thigh-* K y 6 0,510,95,59,53 -7,725,95,75,64 -7,965,95,84,72
all leg shank-* K y 6 2,83,95,44,40 -7,265,95,60,55 -3,525,95,60,53
all boot foot-* D x 7 -67,64,95,58,43 -11,79,95,75,49 112,39,95,36,49
all toe toe-* D x 7 110,38,95,35,48 180,35,95,32,49 251,21,95,20,32
all pump pallet-jack K y/9 11 -1311,93,0,86,125 -1323,235,0,91,108 -1341,421,0,48,69
all yoke forks D y/10 11 -1466,86,0,100,235 -1443,249,0,71,219
all tiller tiller K y 11 -1301,278,0,35,36 -1302,375,0,20,20 -1322,990,0,15,16
all grip tiller K z 11 -1325,1198,-169,21,20 -1325,1198,169,21,20
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        profile(k,"steer-"+tag,"pallet-jack","K","z",M[12],"-1300,100,116,100,100 -1300,100,169,100,100",sg,exp=2)
        profile(k,"roller-"+tag,"pallet-jack","K","z",M[12],"-2501,40,141,39,39 -2501,40,202,39,39",sg,exp=2)
        profile(k,"tine-"+tag,"forks","K","x",M[11],"-2620,55,179,15,31 -2545,68,179,24,59 -1480,67,179,27,61",sg,exp=9)
        stroke(k,"tiller-side-"+tag,"tiller","K",M[11],"-1322,985,0,19 -1325,1104,163,20",sg,role="body")
        stroke(k,"tiller-return-"+tag,"tiller","K",M[11],"-1325,1104,163,20 -1325,1198,167,20",sg,role="body")
        if s in ("50","100"):
            stroke(k,"zip-"+tag,"torso","K",M[4],"57,1502,85,5 108,1374,31,2",sg)
            stroke(k,"eye-"+tag,"head","K",M[0],"79,1682,40,6 58,1687,62,2",sg)
    for i,z in enumerate((-330,0,330)):
        profile(k,"runner"+str(i),"load","D","x",M[13],f"-2675,12,{z},12,68 -1475,12,{z},12,68",exp=22)
        for j,x in enumerate((-2582,-2075,-1568)):
            profile(k,f"foot{i}-{j}","load","L","y",M[13],f"{x},24,{z},85,65 {x},124,{z},85,65",exp=18)
    profile(k,"deck","load","L","y",M[13],"-2075,124,0,600,400 -2075,146,0,600,400",exp=40)
    tiers={"50":((147,435), (439,716), (720,994)), "100":((147,435),(439,716),(720,994)), "200":((147,570),(574,994)), "500":((147,994),)}
    for j,(bottom,top) in enumerate(tiers[s]):
        divisions=((-2370,285),(-1780,289)) if j%2==0 and s!="500" else ((-2075,582),)
        for i,(x,rx) in enumerate(divisions):
            profile(k,f"wrapped-{j}-{i}","load","W","y",M[14],f"{x},{bottom},0,{rx},390 {x},{top},0,{rx},390",exp=42)
    if s!="500":
        for tag,z in (("l",391),("r",-391)):
            stroke(k,"wrap-"+tag,"load","D",M[14],f"-2652,760,{z},4 -1491,808,{z},4")
    if s=="50":
        profile(k,"delivery-label","load","L","z",M[14],"-1722,872,390,84,47 -1722,872,393,84,47",exp=16)
def draw(a,s):
    figure(Kit("worker-with-pallet-jack",a,None),s)
def model(m,s):
    figure(Kit("worker-with-pallet-jack",None,m),s)