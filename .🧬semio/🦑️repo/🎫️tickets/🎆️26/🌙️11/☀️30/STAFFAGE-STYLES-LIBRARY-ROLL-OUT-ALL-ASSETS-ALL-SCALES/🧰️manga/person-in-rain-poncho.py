"""🖋️ White rain cape with a spotted ink interior, slanting wet folds and dark rubber boots."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White rain cape with a spotted ink interior, slanting wet folds and dark rubber boots.","Weißes Regencape mit dunkler Innenseite, schrägen nassen Falten und dunklen Gummistiefeln."])
DECISIONS=bilingual_decisions([["White rain cape with a spotted ink interior, slanting wet folds and dark rubber boots.","Weißes Regencape mit dunkler Innenseite, schrägen nassen Falten und dunklen Gummistiefeln."],["Two broad highlights run down the cape from the shoulders.","Zwei breite Glanzlichter laufen von den Schultern über das Cape."],["A white triangle with a deep hood and black boots.","Weißes Dreieck mit tiefer Kapuze und schwarzen Stiefeln."],["The broad cape hem and pointed black hood mouth identify the walker.","Breiter Capesaum und spitzer schwarzer Kapuzenausschnitt kennzeichnen den Gehenden."]],["The cape widens from the shoulders to a 0.74 m hem just above the knees.","Das Cape verbreitert sich bis zum 0,74 m breiten Saum über den Knien."],["Individual raindrops and welded seams.","Einzelne Regentropfen und Schweißnähte."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","pvc-poncho","fleece-jacket","wool-trouser","rubber-boot")
SHEET="""
all waist pelvis K y 4 -4,869,0,110,147 -6,996,0,115,157
all under-jacket lumbar W y 3 -8,963,0,111,156 -6,1244,0,126,167
all collar neck K y 3 -8,1537,0,073,069 4,1654,0,064,061
all open-face head W y 0 42,1619,0,033,034 28,1658,0,073,064 21,1735,0,093,078 8,1818,0,073,065
50 cape torso W y 2 11,658,0,264,362 9,689,0,269,368 4,827,0,244,332 0,1013,0,211,301 -4,1229,0,173,263 -8,1402,0,139,220 -12,1537,0,109,144 -5,1587,0,066,091
100 cape torso W y 2 11,659,0,265,366 9,696,0,269,369 1,963,0,218,311 -3,1197,0,177,269 -8,1417,0,138,217 -5,1586,0,066,092
200 cape torso W y 2 12,659,0,270,368 4,848,0,240,329 -5,1232,0,171,264 -10,1466,0,126,181 -5,1586,0,069,093
500 cape torso W y 2 12,658,0,271,369 -3,1185,0,185,272 -9,1484,0,123,176 -4,1586,0,070,094
50 dry-hood head W y 2 -12,1588,0,083,086 -24,1651,0,082,116 -12,1744,0,099,132 -9,1812,0,097,124 -12,1862,0,081,086 -18,1885,0,033,039
100 dry-hood head W y 2 -12,1588,0,084,086 -24,1661,0,082,118 -10,1756,0,100,133 -11,1836,0,092,107 -17,1886,0,036,040
200 dry-hood head W y 2 -13,1588,0,085,089 -22,1687,0,086,124 -9,1784,0,100,132 -17,1886,0,038,041
500 dry-hood head W y 2 -14,1590,0,084,089 -17,1768,0,101,132 -16,1886,0,041,042
all sleeve arm-* W y 3 -2,1138,195,049,047 0,1429,196,060,058 -3,1493,191,049,049
all forearm forearm-* W y 3 2,886,224,037,034 2,1118,202,052,048
all hands hand-* W y 0 9,735,228,026,021 4,802,228,038,027 1,887,225,033,024
all trouser thigh-* K y 4 2,519,092,064,062 -4,795,092,091,076 -3,988,092,096,080
all wool-calf shank-* K y 4 1,251,092,048,045 -8,426,092,068,059 2,551,092,065,058
all wellington shank-* K y 5 2,079,092,052,047 -3,234,092,059,055 -3,319,092,064,059
all foot foot-* K x 5 -72,058,092,058,046 2,067,092,067,056 127,038,092,038,051 180,033,092,033,049
all toe toe-* K x 5 146,035,092,035,050 193,036,092,036,050 241,025,092,022,035
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"hood-mouth-"+suf,"head","K",M[2],"66,1824,75,17 78,1684,86,8",sg)
        stroke(k,"wet-fold-"+suf,"torso","L",M[2],"86,1460,97,11 198,697,252,31",sg)
        if s!="500":
            stroke(k,"hood-tip-"+suf,"head","K",M[1],"52,1760,61,17 89,1684,65,1",sg)
            if s!="200":
                stroke(k,"eyelash-"+suf,"head","K",M[0],"105,1728,046,9 79,1742,073,3",sg)
                stroke(k,"rain-streak-"+suf,"torso","W",M[2],"90,1393,124,7 176,867,232,1",sg)
                stroke(k,"boot-gloss-"+suf,"shank-"+suf,"W",M[5],"31,282,128,6 37,169,123,1",sg)
                if s=="50":
                    stroke(k,"shoulder-dart-"+suf,"torso","K",M[2],"-36,1502,160,6 -84,1367,197,1",sg)
                    stroke(k,"hood-glint-"+suf,"head","L",M[2],"-19,1853,081,9 -48,1783,105,1",sg)
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("visible-eye","head",P([(.066,1.744+h),(.11,1.734+h),(.093,1.724+h)]),"black",role="texture",z=.142)

def draw(a,s):
    figure(Kit("person-in-rain-poncho",a,None),s)
def model(m,s):
    figure(Kit("person-in-rain-poncho",None,m),s)
