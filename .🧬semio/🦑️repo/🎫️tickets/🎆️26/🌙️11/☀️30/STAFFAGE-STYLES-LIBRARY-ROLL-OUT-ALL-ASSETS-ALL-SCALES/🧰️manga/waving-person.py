"""🖋️ A white open hand waves beside a dark fringe. A zipped belt bag crosses the front of the hoodie."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece-sweatshirt","denim","canvas-sneaker","nylon-belt-bag"]
NOTES=text(*["A white open hand waves beside a dark fringe. A zipped belt bag crosses the front of the hoodie.","Eine helle offene Hand winkt neben dem dunklen Pony. Vor dem Kapuzenpulli sitzt eine Gürteltasche mit Reißverschluss."])
DECISIONS=bilingual_decisions([["Five independently articulated digits per hand, zipper and pull.","Fünf bewegliche Finger pro Hand, Reißverschluss und Anhänger."],["The zip and fingers carry the greeting.","Reißverschluss und Finger kennzeichnen die Begrüßung."],["The open palm keeps the five moving fingers.","Die offene Hand behält alle fünf beweglichen Finger."],["Dark belt bag and broad raised hand.","Dunkle Gürteltasche und breit erhobene Hand."]],["A white open hand waves beside a dark fringe. A zipped belt bag crosses the front of the hoodie.","Eine helle offene Hand winkt neben dem dunklen Pony. Vor dem Kapuzenpulli sitzt eine Gürteltasche mit Reißverschluss."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis K y 3 -8,806,0,105,135 -7,906,0,114,144 -8,1008,0,104,134
all waist lumbar W y 2 -32,881,0,118,144 -39,1007,0,116,140 -31,1189,0,112,135
50 sweat torso W y 2 -31,1097,0,113,139 -28,1193,0,118,142 -20,1301,0,126,150 -16,1396,0,108,151 -21,1455,0,64,83
100 sweat torso W y 2 -31,1098,0,114,140 -24,1251,0,122,146 -16,1396,0,109,151 -21,1455,0,65,84
200 sweat torso W y 2 -31,1099,0,115,140 -19,1325,0,125,151 -21,1456,0,66,85
500 sweat torso W y 2 -31,1100,0,116,141 -18,1335,0,126,151 -21,1456,0,67,86
all hood torso L y 2 -87,1337,0,58,79 -89,1397,0,60,84 -59,1467,0,47,63
all neck neck W y 0 -18,1435,0,48,42 9,1568,0,45,41
all cheek head W y 0 50,1508,0,28,29 32,1558,0,64,57 20,1632,0,77,69 10,1681,0,66,60
all crop head K y 1 -31,1557,0,46,60 -18,1630,0,65,74 -1,1682,0,74,68 -8,1718,0,28,34
all sleeves arm-* W y 2 -3,1073,153,49,45 -5,1244,153,56,51 -2,1396,153,63,56
all cuffs forearm-* W y 2 -1,829,153,37,33 1,964,153,44,40 -2,1092,153,50,45
all palm hand-* W y 0 1,735,149,32,14 1,773,151,40,18 1,817,152,34,22 0,842,153,29,21
all jeans thigh-* K y 3 2,478,85,53,47 -6,689,85,66,59 -8,916,85,80,68
all calf shank-* K y 3 2,77,85,40,36 -6,309,85,52,47 1,502,85,54,48
all shoe foot-* W x 4 -61,44,85,44,41 -2,56,85,56,45 145,31,85,31,43
all toe toe-* W x 4 136,28,85,28,42 178,30,85,30,43 208,20,85,17,29
all belt belt-bag K y 5 -12,954,0,121,151 -12,981,0,122,151
all pouch belt-bag K y 5 103,879,0,38,95 110,897,0,44,137 107,953,0,47,173 100,983,0,41,151
"""
def figure(k,s):
    plates(k,s,M,BODY)
    fingers={"50":[("thumb",(35,33,24),10),("index",(37,22,18),8),("middle",(40,25,19),9),("ring",(38,24,18),8),("little",(30,19,16),7)],"100":[("thumb",(35,33,24),11),("index",(37,22,18),9),("middle",(40,25,19),9),("ring",(38,24,18),9),("little",(30,19,16),7)],"200":[("thumb",(35,33,24),11),("index",(37,22,18),9),("middle",(40,25,19),10),("ring",(38,24,18),9),("little",(30,19,16),8)],"500":[("thumb",(35,33,24),12),("index",(37,22,18),10),("middle",(40,25,19),10),("ring",(38,24,18),10),("little",(30,19,16),8)]}[s]
    for tag,sg in (("l",1),("r",-1)):
        for finger,lengths,r in fingers:
            joints=("metacarpal","proximal","distal") if finger=="thumb" else ("proximal","middle","distal")
            for j,(joint,length) in enumerate(zip(joints,lengths)):
                bone=f"{finger}-{joint}-{tag}"
                rr=(r-j*.8)/1000
                er=rr*(.7 if j==2 else .88)
                c=k.W(bone,(length/2000,0,0))
                k.limb(bone,bone,"white",[(0,0,0,rr,rr*.83),(length/1000,0,0,er,er*.83)],e=2.4,z=(c[2]+rr,c[0]+rr,c[1]+rr),material=M[0])
        stroke(k,"spikes"+tag,"head","K",M[1],"25,1673,57,14 57,1617,64,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1620,35,8 71,1632,58,2",sg)
    if s!="500":
        stroke(k,"zip","belt-bag","W",M[5],"148,952,-85,4 148,939,86,3")
    if s in ("50","100"):
        stroke(k,"shoulder-shadow","torso","L",M[2],"66,1376,106,11 76,1327,93,2")
    if s=="50":
        stroke(k,"zip-pull","belt-bag","W",M[5],"148,939,86,5 147,921,91,3")
def draw(a,s):
    figure(Kit("waving-person",a,None),s)
def model(m,s):
    figure(Kit("waving-person",None,m),s)