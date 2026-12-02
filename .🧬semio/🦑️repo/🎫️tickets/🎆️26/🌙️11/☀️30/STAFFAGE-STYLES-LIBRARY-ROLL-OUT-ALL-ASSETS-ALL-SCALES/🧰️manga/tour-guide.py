"""🖋️ A white pennant and long pointer rise above a capped guide in a dark jacket."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","softshell","cotton-clothing","leather-shoe","cap-fabric","pointer-aluminium","flag-textile"]
NOTES=text(*["A white pennant and long pointer rise above a capped guide in a dark jacket.","Heller Wimpel und langer Zeigestab stehen über dem Guide mit Kappe und dunkler Jacke."])
DECISIONS=bilingual_decisions([["Badge line, lanyard and flag fold.","Ausweiszeile, Band und Fahnenfalte."],["A black fold gives the banner depth.","Eine schwarze Falte gibt der Fahne Tiefe."],["One bright lanyard marks the dark jacket.","Ein helles Band gliedert die schwarze Jacke."],["The two rods and white flag distinguish the gesture.","Die zwei Stäbe und die weiße Fahne kennzeichnen die Geste."]],["A white pennant and long pointer rise above a capped guide in a dark jacket.","Heller Wimpel und langer Zeigestab stehen über dem Guide mit Kappe und dunkler Jacke."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis W y 3 -8,-110,0,108,136 -7,-10,0,118,146 -8,98,0,105,137
50 jacket torso K y 2 -12,-30,0,125,149 -8,79,0,119,145 -8,211,0,113,139 -3,368,0,129,155 -1,474,0,122,162 -4,532,0,78,100
100 jacket torso K y 2 -12,-29,0,126,150 -8,163,0,115,142 -2,374,0,130,156 -2,476,0,123,163 -4,532,0,79,101
200 jacket torso K y 2 -12,-28,0,126,150 -7,208,0,116,143 -2,423,0,128,160 -4,533,0,80,102
500 jacket torso K y 2 -12,-28,0,127,150 -7,226,0,117,144 -2,431,0,128,161 -4,534,0,81,103
all throat neck W y 0 -3,519,0,53,46 0,656,0,48,42
all face head W y 0 29,608,0,29,30 15,665,0,66,61 -3,734,0,79,72 -13,785,0,67,61
all crop head K y 1 -47,657,0,42,62 -37,728,0,63,76 -16,787,0,73,69
all cap head W y 5 -12,759,0,83,75 -15,804,0,87,79 -24,839,0,67,61 -25,859,0,31,34
all peak head K x 5 35,772,0,9,64 94,766,0,8,56 138,757,0,5,39
all sleeve upper-arm-* K y 2 -3,186,175,51,46 -5,359,175,58,53 -1,508,175,65,58 1,536,175,51,49
all cuff forearm-* K y 2 0,-70,175,38,34 1,65,175,45,41 -2,210,175,52,47
all palm hand-* W y 0 6,-213,175,20,14 4,-130,175,38,25 0,-50,175,30,22
all slacks thigh-* W y 3 2,-422,88,56,50 -7,-214,88,68,61 -8,10,88,82,69
all calves shank-* W y 3 2,-854,88,42,38 -7,-609,88,54,49 1,-402,88,56,50
all shoe foot-* K x 4 -65,-877,88,48,42 -5,-864,88,61,46 133,-893,88,32,44
all toe toe-* K x 4 123,-895,88,30,43 185,-894,88,31,45 233,-905,88,18,30
all pointer pointer K y 6 20,-680,-151,5,5 20,-76,-151,7,7
all flagstaff flag-pole K y 6 0,-1174,149,6,6 0,188,149,8,8
all pennant flag W x/7 7 6,-949,149,157,4 94,-947,161,150,5 178,-941,151,121,5 291,-921,133,91,5 454,-892,149,43,4
all badge torso W y/8 3 121,265,24,5,24 122,322,24,5,24
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"sideburn"+tag,"head","K",M[1],"-31,747,65,10 -35,703,69,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"68,722,36,8 49,733,59,2",sg)
    if s!="500":
        stroke(k,"lanyard","torso","W",M[3],"72,475,58,5 121,321,24,3")
    if s in ("50","100"):
        stroke(k,"pennant-fold","flag","K",M[7],"35,-965,155,8 207,-927,155,2")
    if s=="50":
        stroke(k,"badge-rule","torso","K",M[3],"127,300,9,2 127,299,38,2")
def draw(a,s):
    figure(Kit("tour-guide",a,None),s)
def model(m,s):
    figure(Kit("tour-guide",None,m),s)