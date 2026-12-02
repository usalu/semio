"""🖋️ Light track top, black pants with a white side stripe and mesh shoes in a quadriceps stretch."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Light track top, black pants with a white side stripe and mesh shoes in a quadriceps stretch.","Helles Trainingsoberteil, schwarze Hose mit weißem Seitenstreifen und Netzschuhe beim Dehnen."])
DECISIONS=bilingual_decisions([["Light track top, black pants with a white side stripe and mesh shoes in a quadriceps stretch.","Helles Trainingsoberteil, schwarze Hose mit weißem Seitenstreifen und Netzschuhe beim Dehnen."],["Sleeve stripe, shoe lace and pointed fringe accompany the bent leg.","Ärmelstreifen, Schnürung und Pony begleiten das angewinkelte Bein."],["White lateral trouser stripe describes the bent leg.","Weißer Seitenstreifen zeichnet das gebogene Bein nach."],["Bright shoes and contrasting trouser stripes define the balance pose.","Helle Schuhe und kontrastierende Hosenstreifen zeichnen die Balancehaltung."]],["The planted shoe and raised heel have separate foot and toe joints.","Standfuß und gehobene Ferse haben getrennte Fuß- und Zehengelenke."],["Mesh holes and printed sports branding.","Maschenlöcher und gedruckte Sportmarken."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","training-fleece","track-jersey","running-shoe")
BODY="""
all waistband pelvis K y 3 -6,832,0,110,138 -6,903,0,114,142 -5,927,0,110,138
all hip-fleece lumbar W y 2 -9,863,0,120,143 -7,944,0,116,140 -8,1135,0,110,139 -6,1191,0,119,150
50 track-top torso W y 2 -6,1121,0,118,148 -3,1225,0,122,153 1,1309,0,124,159 0,1376,0,117,157 -7,1438,0,078,101 -8,1453,0,062,087
100 track-top torso W y 2 -6,1120,0,120,148 -4,1233,0,123,155 0,1344,0,125,158 -8,1452,0,064,089
200 track-top torso W y 2 -6,1120,0,120,149 -2,1335,0,126,159 -7,1451,0,065,090
500 track-top torso W y 2 -6,1121,0,121,150 -2,1341,0,125,160 -7,1452,0,065,090
all hood torso K y 2 -71,1307,0,044,074 -85,1411,0,069,096 -49,1465,0,050,081
all neck neck W y 0 -7,1430,0,054,049 3,1545,0,048,043
all face head W y 0 42,1492,0,032,031 28,1531,0,066,055 17,1599,0,086,073 3,1656,0,068,062
50 cropped-cap head K y 1 -21,1576,0,060,064 -14,1621,0,081,076 -11,1664,0,084,077 -15,1698,0,056,054 -19,1718,0,026,024
100 cropped-cap head K y 1 -21,1577,0,060,065 -12,1643,0,084,077 -14,1689,0,068,064 -19,1718,0,027,024
200 cropped-cap head K y 1 -21,1576,0,063,065 -12,1654,0,084,078 -20,1717,0,027,025
500 cropped-cap head K y 1 -22,1578,0,064,065 -13,1662,0,085,078 -21,1717,0,028,025
all jersey-arm arm-* D y 2 -1,1074,153,049,046 -5,1208,154,059,054 -2,1359,155,068,063 -3,1403,149,051,048
all lower-sleeve forearm-* W y 2 0,835,154,037,035 2,934,153,046,043 -2,1089,153,054,048
all open-hand hand-* W y 0 9,662,153,023,020 6,731,153,039,026 0,838,152,033,025
all track-pants thigh-* K y 3 2,469,085,057,052 6,571,085,067,059 -5,790,085,086,070 -4,917,085,084,073
all lower-leg shank-* K y 3 0,094,085,042,038 -6,280,085,058,049 0,505,085,061,055
all running-shoe foot-* W x 4 -065,046,085,046,039 -4,054,085,054,046 093,042,085,042,047 153,029,085,029,043
all toe toe-* W x 4 120,029,085,029,043 179,032,085,032,047 213,024,085,022,032
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"light-side-stripe-"+suf,"thigh-"+suf,"W",M[3],"-6,881,155,9 3,479,136,6",sg)
        stroke(k,"side-stripe-"+suf,"shank-"+suf,"W",M[3],"0,491,137,6 1,115,122,4",sg)
        stroke(k,"temple-spike-"+suf,"head","K",M[1],"27,1644,062,17 62,1576,065,1",sg)
        if s!="500":
            stroke(k,"sleeve-stripe-"+suf,"arm-"+suf,"W",M[2],"-4,1354,215,7 1,1104,198,4",sg)
            if s!="200":
                stroke(k,"lace-"+suf,"foot-"+suf,"K",M[4],"56,093,110,6 89,079,058,2",sg)
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1598,043,9 73,1608,064,3",sg)
                stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"22,818,151,14 50,763,152,8",sg)
                if s=="50":
                    stroke(k,"mesh-flash-"+suf,"foot-"+suf,"K",M[4],"37,065,126,6 113,046,129,1",sg)
                    stroke(k,"fringe-gloss-"+suf,"head","W",M[1],"-31,1689,052,7 24,1669,068,1",sg)
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye","head",P([(.049,1.608+h),(.09,1.601+h),(.069,1.593+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-stretching",a,None),s)
def model(m,s):
    figure(Kit("person-stretching",None,m),s)
