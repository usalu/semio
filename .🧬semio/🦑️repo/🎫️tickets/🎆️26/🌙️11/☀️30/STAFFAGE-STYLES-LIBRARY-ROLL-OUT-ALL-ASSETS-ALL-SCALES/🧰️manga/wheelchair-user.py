"""🖋️ Gloved hands push the two open spoke wheels of a manual chair. A pale fleece and dark jeans distinguish the seated body."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece","knit-wool","leather-glove","denim","canvas-sneaker","aluminium","rubber","foam"]
NOTES=text(*["Gloved hands push the two open spoke wheels of a manual chair. A pale fleece and dark jeans distinguish the seated body.","Behandschuhte Hände treiben die zwei offenen Speichenräder des Rollstuhls an. Helles Fleece und dunkle Jeans gliedern die Sitzfigur."])
DECISIONS=bilingual_decisions([["Twelve spokes, separate push rims and glove stitching.","Zwölf Speichen, getrennte Greifringe und Handschuhnaht."],["Nine spokes and one fleeced shoulder fold.","Neun Speichen und eine Schulterfalte im Fleece."],["Six spokes preserve an open wheel silhouette.","Sechs Speichen erhalten die offene Radsilhouette."],["Four spokes, dark tyres and pale push rims.","Vier Speichen, dunkle Reifen und helle Greifringe."]],["Gloved hands push the two open spoke wheels of a manual chair. A pale fleece and dark jeans distinguish the seated body.","Behandschuhte Hände treiben die zwei offenen Speichenräder des Rollstuhls an. Helles Fleece und dunkle Jeans gliedern die Sitzfigur."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis K x 5 -51,552,0,81,131 55,561,0,91,143 152,566,0,75,132
all waist lumbar W y 2 38,582,0,119,145 22,702,0,119,141 -11,882,0,114,139
50 fleece torso W y 2 4,784,0,116,143 -18,889,0,119,145 -43,1011,0,131,152 -60,1117,0,121,156 -78,1171,0,73,92
100 fleece torso W y 2 4,785,0,117,144 -27,945,0,124,148 -55,1092,0,126,156 -78,1171,0,74,93
200 fleece torso W y 2 4,785,0,118,144 -44,1024,0,130,153 -78,1172,0,75,94
500 fleece torso W y 2 4,786,0,119,144 -46,1035,0,130,154 -78,1172,0,76,95
all throat neck W y 0 -81,1151,0,52,45 -69,1301,0,47,42
all cheek head W y 0 -26,1234,0,28,30 -46,1292,0,65,58 -62,1367,0,78,72 -72,1410,0,66,61
all crop head K y 1 -99,1304,0,43,59 -96,1359,0,65,74 -77,1407,0,70,68 -80,1439,0,27,32
all sleeve arm-* W y 2 33,801,176,49,44 -6,981,176,57,51 -36,1128,176,64,55
all cuff forearm-* W y 2 84,552,176,36,32 59,684,176,44,40 32,819,176,51,45
all glove hand-* K y 4 104,463,175,25,17 96,514,175,38,25 85,570,176,31,22
all slacks thigh-* K x 5 35,583,88,80,68 150,592,88,75,62 334,599,88,65,55 493,604,88,55,47
all shin shank-* K y 5 561,175,88,42,37 526,388,88,52,46 485,616,88,55,49
all sneaker foot-* W x 6 502,171,88,45,41 552,184,88,56,46 701,149,88,32,44
all toe toe-* W x 6 685,148,88,30,44 739,147,88,30,44 781,137,88,18,30
all cushion frame K y/8 9 134,449,0,201,193 134,498,0,204,194
all back frame K y/6 9 -67,465,0,24,185 -94,711,0,25,192 -111,872,0,24,184
all sling-footplate frame W y/8 7 584,95,0,74,157 585,110,0,75,157
"""
def figure(k,s):
    plates(k,s,M,BODY)
    spokes={"50":12,"100":9,"200":6,"500":4}[s]
    segments={"50":28,"100":24,"200":20,"500":16}[s]
    for tag,sg in (("l",1),("r",-1)):
        z=.281*sg
        for id,rad,thick,dz,ink in (("tyre",.289,.016,0,"black"),("push-rim",.259,.009,.03*sg,"white")):
            for i in range(segments):
                a=math.tau*i/segments
                b=math.tau*(i+1)/segments
                pts=[(math.cos(t)*rad,.305+math.sin(t)*rad,z+dz) for t in (a,b)]
                k.cone(f"{id}-{tag}-{i}","rear-wheel",ink,*pts,thick,thick,z=(z+dz+thick,.305,.61),role="body",material=M[8 if id=="tyre" else 7])
        for i in range(spokes):
            a=math.tau*i/spokes
            k.cone(f"spoke-{tag}-{i}","rear-wheel","black",(0,.305,z-.019*sg),(.285*math.cos(a),.305+.285*math.sin(a),z),.003,.003,z=(z,.286,.594),material=M[7])
        profile(k,"castor-"+tag,"castor","K","z",M[8],"440,68,205,66,68 440,68,228,66,68",sg,exp=2)
        profile(k,"castor-hub-"+tag,"castor","W","z",M[7],"440,68,227,29,30 440,68,230,29,30",sg,exp=2)
        for id,ends in (("push-post","-161,910,188,13 -66,478,188,16"),("front-tube","-57,472,194,16 420,157,196,16"),("fork","420,160,197,12 440,67,211,12"),("foot-tube","344,343,186,15 573,104,155,13")):
            stroke(k,id+tag,"frame","K",M[7],ends,sg,role="body")
        stroke(k,"fringe"+tag,"head","K",M[1],"-44,1398,57,13 -17,1342,66,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"10,1358,37,8 -9,1370,60,2",sg)
    if s in ("50","100"):
        stroke(k,"fleece-shadow","torso","L",M[2],"39,1084,106,11 58,1024,93,2")
    if s=="50":
        stroke(k,"glove-seam","hand-l","W",M[4],"118,514,196,4 108,495,196,2")
def draw(a,s):
    figure(Kit("wheelchair-user",a,None),s)
def model(m,s):
    figure(Kit("wheelchair-user",None,m),s)