"""🖋️ Short ink-black bob and asymmetric pale lapel above a dark sleeve wrapped around a hot paper cup."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Short ink-black bob and asymmetric pale lapel above a dark sleeve wrapped around a hot paper cup.","Kurzer schwarzer Bob und asymmetrisches helles Revers über einer dunklen Manschette am heißen Pappbecher."])
DECISIONS=bilingual_decisions([["Short ink-black bob and asymmetric pale lapel above a dark sleeve wrapped around a hot paper cup.","Kurzer schwarzer Bob und asymmetrisches helles Revers über einer dunklen Manschette am heißen Pappbecher."],["Broad cup sleeve, pale jacket lapel and two locks below the bob.","Breite Bechermanschette, helles Revers und zwei Strähnen unter dem Bob."],["A white paper cone with a dark rim and a pale collar beneath a wedge haircut.","Ein weißer Pappkegel mit dunklem Rand und hellem Kragen unter keilförmiger Frisur."],["White cup against the dark jacket, worn suede shoes below pale trousers.","Weißer Becher vor dunkler Jacke, Wildlederschuhe unter heller Hose."]],["The cup tapers toward its base and moves with the right hand.","Der Becher verjüngt sich zum Boden und folgt der rechten Hand."],["Brand lettering and corduroy weave.","Markenschrift und Cordstruktur."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","wool-jacket","corduroy","suede-sneaker","paper-cup","cardboard-sleeve","coffee")
FIGURE="""
all hip pelvis W y 3 -6,813,0,097,127 -7,900,0,111,143 -7,950,0,103,133
50 belted-waist lumbar D y 2 -13,843,0,136,157 -10,892,0,138,157 -13,1010,0,111,140 -8,1132,0,118,147 -6,1224,0,122,153
100 belted-waist lumbar D y 2 -11,844,0,138,158 -13,1006,0,112,141 -7,1183,0,122,152
200 belted-waist lumbar D y 2 -11,844,0,139,159 -12,1021,0,113,143 -7,1192,0,123,154
500 belted-waist lumbar K y 2 -12,843,0,139,160 -10,1011,0,115,143 -7,1194,0,123,154
50 jacket torso D y 2 -7,1144,0,120,146 -8,1244,0,123,152 2,1342,0,125,158 -2,1421,0,116,166 -12,1474,0,075,099
100 jacket torso D y 2 -7,1142,0,121,147 -5,1295,0,125,157 -3,1416,0,118,165 -12,1474,0,075,099
200 jacket torso D y 2 -7,1142,0,121,147 -3,1388,0,124,165 -11,1475,0,076,100
500 jacket torso K y 2 -7,1142,0,123,148 -2,1401,0,123,166 -12,1474,0,078,101
all scarf-fold neck W y 2 -21,1438,0,092,094 -21,1477,0,099,097 -18,1523,0,078,078
all neck neck W y 0 -12,1466,0,053,047 5,1565,0,046,043
all face head W y 0 42,1517,0,028,031 29,1558,0,066,055 17,1628,0,084,074 4,1691,0,066,065
50 bob head K y 1 -31,1557,0,063,066 -23,1614,0,081,082 -12,1671,0,089,084 -15,1711,0,072,072 -20,1748,0,032,031
100 bob head K y 1 -31,1557,0,065,068 -13,1658,0,089,085 -17,1708,0,073,072 -20,1748,0,033,032
200 bob head K y 1 -32,1559,0,066,068 -13,1677,0,090,085 -20,1748,0,034,033
500 bob head K y 1 -33,1560,0,067,068 -14,1684,0,089,085 -20,1748,0,035,034
all wool-sleeve arm-* D y 2 0,1094,158,052,047 -3,1225,157,060,053 -3,1379,158,068,065 -4,1436,151,051,047
all wrist-sleeve forearm-* D y 2 0,847,159,041,037 3,967,158,048,045 -3,1109,158,053,048
all cup-grip hand-* W y 0 10,735,157,027,021 8,783,159,039,026 1,856,158,031,025
all cords thigh-* W y 3 -1,484,087,062,056 5,585,087,071,061 -6,796,087,086,070 -4,929,086,087,073
all trouser-leg shank-* W y 3 2,105,087,047,040 -7,287,087,057,047 0,507,087,061,055
all suede foot-* K x 4 -61,047,087,047,042 4,055,087,055,048 133,032,087,032,048
all suede-toe toe-* K x 4 125,032,087,032,044 177,032,087,032,048 216,025,087,022,032
50 cup cup W x/2 5 -50,765,-103,030,030 -43,765,-103,031,031 48,765,-103,044,044 62,765,-103,046,046
100 cup cup W x/2 5 -50,765,-103,030,030 -31,765,-103,033,033 61,765,-103,046,046
200 cup cup W x/2 5 -50,765,-103,031,031 61,765,-103,046,046
500 cup cup W x/2 5 -49,765,-103,032,032 62,765,-103,047,047
all coffee-surface cup K x/2 7 59,765,-103,041,041 62,765,-103,042,042
50/100 sleeve cup D x/2 6 -29,765,-103,035,035 25,765,-103,042,042
50 pocket-welt lumbar K y 2 113,1043,072,005,042 112,1055,072,005,044
"""
def figure(k,s):
    plates(k,s,M,FIGURE)
    stroke(k,"rear-hood","torso","D",M[2],"-91,1402,0,065 -98,1330,0,044",role="body")
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"bob-point-"+suf,"head","K",M[1],"-8,1633,67,20 21,1542,73,1",sg)
        if s!="500":
            stroke(k,"lapel-"+suf,"torso","W",M[2],"48,1451,64,18 110,1308,17,3",sg)
            if s!="200":
                stroke(k,"cuff-"+suf,"forearm-"+suf,"K",M[2],"32,866,139,7 31,865,184,5",sg)
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1618,43,9 71,1626,68,3",sg)
                stroke(k,"thumb-"+suf,"thumb-proximal-"+suf,"W",M[0],"25,824,157,14 48,785,152,8",sg)
                if s=="50":
                    stroke(k,"fringe-gloss-"+suf,"head","W",M[1],"-35,1710,59,7 28,1685,68,2",sg)
                    stroke(k,"trouser-dart-"+suf,"thigh-"+suf,"K",M[3],"50,541,113,8 38,512,128,1",sg)
    if s in ("50","100"):stroke(k,"coffee-glint","cup","W",M[7],"63,784,-113,4 63,777,-128,1")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eyelid","head",P([(.047,1.633+h),(.085,1.622+h),(.067,1.616+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-drinking-coffee",a,None),s)
def model(m,s):
    figure(Kit("person-drinking-coffee",None,m),s)
