"""🖋️ A beech block over a wedge of black bristles beneath springy rolled cuffs."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A beech block over a wedge of black bristles beneath springy rolled cuffs.","Buchenriegel über einem Keil aus schwarzen Borsten unter hochgerollten Ärmeln."])
DECISIONS=bilingual_decisions([["A beech block over a wedge of black bristles beneath springy rolled cuffs.","Buchenriegel über einem Keil aus schwarzen Borsten unter hochgerollten Ärmeln."],["Five light cuts open the dark bristle mass under the wooden block.","Fünf helle Schnitte öffnen die dunkle Borstenmasse unter dem Holzriegel."],["A long handle, bright block and black brush wedge distinguish the push broom.","Langer Stiel, heller Riegel und schwarzer Borstenkeil kennzeichnen den Schrubber."],["One bright block beneath the shaft and a solid black bristle edge.","Heller Riegel unter dem Stiel mit schwarzer Borstenkante."]],["The head is 0.4 m wide and follows the handle around its own joint.","Der 0,4 m breite Kopf folgt dem Stiel an seinem Gelenk."],["Individual bristle fibres.","Einzelne Borstenfasern."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","fleece-sweatshirt","denim","canvas-sneaker","beech-handle","beech-block","pp-bristle","pp-cap")
FIGURE="""
all hip pelvis D y 3 -8,806,0,101,132 -7,895,0,113,139 -6,921,0,110,138
all fleece-waist lumbar L y 2 -12,848,0,126,150 -12,884,0,128,150 -9,1018,0,110,136 -6,1174,0,119,150
50 pullover torso L y 2 -6,1121,0,118,147 -6,1203,0,121,153 1,1308,0,128,160 -2,1385,0,118,159 -7,1441,0,079,102
100 pullover torso L y 2 -6,1121,0,119,148 -5,1213,0,123,155 -1,1342,0,127,161 -7,1445,0,079,103
200 pullover torso W y 2 -6,1121,0,120,149 -2,1337,0,128,161 -8,1447,0,080,103
500 pullover torso W y 2 -7,1122,0,120,149 -2,1349,0,127,162 -8,1448,0,081,103
all loose-hood torso W y 2 -74,1303,0,042,079 -86,1406,0,067,095 -48,1469,0,052,083
all neck neck W y 0 -7,1428,0,054,049 3,1544,0,046,043
all face head W y 0 42,1491,0,031,030 28,1536,0,067,055 17,1601,0,084,074 3,1657,0,068,062
50 hair head K y 1 -22,1572,0,063,061 -16,1613,0,079,074 -12,1662,0,082,079 -15,1694,0,062,056 -21,1719,0,023,022
100 hair head K y 1 -21,1572,0,064,062 -12,1640,0,083,078 -15,1692,0,065,059 -21,1718,0,024,023
200 hair head K y 1 -21,1573,0,064,063 -12,1654,0,083,078 -22,1718,0,026,024
500 hair head K y 1 -22,1574,0,065,065 -13,1664,0,084,079 -22,1717,0,027,025
all sleeve arm-* L y 2 0,1074,153,051,046 -4,1196,154,059,054 -3,1359,155,068,062 -3,1406,150,051,049
all folded-cuff forearm-* W y 2 1,839,153,039,035 2,946,153,046,041 -2,1089,153,052,048
all tight-grip hand-* W y 0 9,708,153,030,023 7,755,154,039,029 0,839,153,032,025
all denim thigh-* D y 3 2,477,085,062,055 5,583,085,070,061 -6,777,085,088,072 -4,914,084,087,075
all lower-denim shank-* D y 3 1,100,085,046,041 -8,276,085,058,050 2,500,085,061,055
all heel foot-* K x 4 -065,046,085,046,041 5,055,085,055,048 133,031,085,031,048
all sneaker-toe toe-* K x 4 120,030,085,030,044 177,032,085,032,046 213,024,085,020,032
50 block broom-head W z/12 6 -1070,747,-322,018,024 -1070,747,-309,020,029 -1070,747,066,020,029 -1070,747,078,017,025
100 block broom-head W z/12 6 -1070,747,-322,018,025 -1070,747,-306,020,029 -1070,747,078,019,027
200 block broom-head W z/12 6 -1070,747,-322,020,028 -1070,747,078,020,028
500 block broom-head W z/12 6 -1070,747,-322,020,029 -1070,747,078,020,029
all bristles broom-head K x/10 7 -1160,747,-122,025,191 -1148,747,-122,024,188 -1088,747,-122,021,185
50/100 rim broom-head D z/9 6 -1086,747,-317,004,029 -1086,747,074,004,029
"""
def figure(k,s):
    plates(k,s,M,FIGURE)
    stroke(k,"beech-shaft","broom","D" if s!="500" else "K",M[5],"-1056,747,-122,12 391,747,-122,12",role="body")
    stroke(k,"hanger-cap","broom","K",M[8],"388,747,-122,13 394,747,-122,10",role="body")
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"spiky-lock-"+suf,"head","K",M[1],"25,1645,058,19 62,1579,070,1",sg)
        if s!="500":
            stroke(k,"wrist-crease-"+suf,"forearm-"+suf,"K",M[2],"30,869,133,6 30,867,175,3",sg)
            if s!="200":
                stroke(k,"lash-"+suf,"head","K",M[0],"93,1598,043,9 74,1606,065,2",sg)
                stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"27,815,152,14 50,763,148,9",sg)
                if s=="50":
                    stroke(k,"hood-cord-"+suf,"torso","K",M[2],"61,1431,038,5 108,1328,034,3",sg)
                    stroke(k,"knee-dart-"+suf,"thigh-"+suf,"K",M[3],"50,548,111,8 38,507,123,1",sg)
    for i,z in enumerate({"50":(-287,-251,-207,-165,-124,-84,-45,-6,38),"100":(-267,-202,-139,-67,13),"200":(-233,-107,12),"500":()}[s]):
        stroke(k,"bristle-light-"+str(i),"broom-head","W",M[7],f"-1094,769,{z},3 -1150,770,{z-5},1")
    if s in ("50","100"):stroke(k,"haft-glint","broom","W",M[5],"-728,756,-115,3 087,756,-115,2")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("visible-eye","head",P([(.048,1.609+h),(.09,1.601+h),(.069,1.592+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-sweeping",a,None),s)
def model(m,s):
    figure(Kit("person-sweeping",None,m),s)
