"""🖋️ Helmet-mounted ear defenders and a striped vest sit above the breaker's T-handle, cast motor and pointed chisel."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-clothing","leather-shoe","glove","hi-vis-polyester","retroreflective","hdpe-shell","breaker-housing","cast-aluminium","tool-steel","grip-rubber","earmuff-abs"]
NOTES=text(*["Helmet-mounted ear defenders and a striped vest sit above the breaker's T-handle, cast motor and pointed chisel.","Kapselgehörschutz und Signalweste stehen über T-Griff, Motorgehäuse und spitzem Meißel des Abbruchhammers."])
DECISIONS=bilingual_decisions([["Five motor vents, cuff, earcup highlight and sharp steel tip.","Fünf Lüftungsschlitze, Manschette, Kapsellicht und Stahlspitze."],["Three motor vents and a single vest fold.","Drei Lüftungsschlitze und eine Westenfalte."],["Two slots break up the black motor.","Zwei Schlitze gliedern den schwarzen Motor."],["One bright slot and a broad T-handle above the slender tip.","Ein heller Schlitz und breiter T-Griff über der schlanken Spitze."]],["Helmet-mounted ear defenders and a striped vest sit above the breaker's T-handle, cast motor and pointed chisel.","Kapselgehörschutz und Signalweste stehen über T-Griff, Motorgehäuse und spitzem Meißel des Abbruchhammers."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 2 -7,-111,0,115,148 -7,-10,0,126,155 -9,108,0,114,146
50 vest torso L y 5 -34,-21,0,120,155 -42,109,0,113,152 -39,287,0,112,148 -32,440,0,122,160 -28,532,0,118,166 -31,598,0,74,94
100 vest torso L y 5 -34,-21,0,121,156 -41,202,0,113,150 -32,451,0,122,161 -28,534,0,118,166 -31,598,0,75,95
200 vest torso W y 5 -34,-20,0,121,156 -40,271,0,113,149 -29,482,0,122,164 -31,599,0,76,96
500 vest torso W y 5 -34,-20,0,122,157 -40,285,0,114,150 -29,493,0,123,164 -31,600,0,77,97
all bands torso K y 6 -39,179,0,116,153 -39,213,0,116,153
all throat neck W y 0 -29,573,0,54,47 -15,728,0,49,43
all jaw head W y 0 25,662,0,31,32 8,718,0,69,62 -7,793,0,81,75 -13,848,0,70,65
all crop head K y 1 -47,720,0,47,63 -41,789,0,65,77 -23,841,0,73,69
all hardhat head W y 7 -20,808,0,96,88 -22,849,0,97,90 -25,884,0,80,74 -26,908,0,32,40
all rim head K x 7 -111,818,0,7,48 4,816,0,9,94 117,805,0,6,47
all sleeve upper-arm-* W y 2 -11,372,186,54,49 -12,465,186,60,54 -10,538,186,65,61
all biceps upper-arm-* W y 0 -11,195,186,48,41 -12,386,186,53,45
all forearm forearm-* W y 0 -8,-85,186,33,27 -8,77,186,48,39 -11,218,186,49,42
all mitt hand-* K y 4 -4,-220,186,22,17 -5,-156,186,43,29 -9,-69,186,35,26
all trousers thigh-* K y 2 2,-448,93,61,53 -7,-219,93,75,66 -7,11,93,88,73
all calves shank-* K y 2 2,-886,93,46,41 -8,-671,93,59,52 1,-420,93,61,53
all boot foot-* K x 3 -68,-922,93,50,45 -5,-894,93,78,50 133,-936,93,36,47
all toe toe-* K x 3 121,-938,93,34,46 182,-936,93,36,48 230,-951,93,20,32
all t-bar breaker W x 9 -78,-154,-186,14,14 578,-154,-186,14,14
all right-grip breaker K x 11 -78,-154,-186,20,20 48,-154,-186,20,20
all left-grip breaker K x 11 450,-154,-186,20,20 578,-154,-186,20,20
all bridge breaker W z/6 9 250,-154,-176,95,31 250,-154,-80,80,34
all motor breaker K z/5 8 250,-154,-92,71,64 250,-154,-49,88,91 250,-154,187,86,103 250,-154,244,66,64
all cylinder breaker W z 9 250,-154,230,59,61 250,-154,446,42,44 250,-154,487,40,41
all chuck breaker K z 10 250,-154,468,49,49 250,-154,527,46,46
all bit breaker W z/7 10 250,-154,515,16,16 250,-154,697,16,16 250,-154,772,2,2
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        profile(k,"ear-defender"+tag,"head","K","z",M[12],"-16,775,67,35,48 -16,775,91,36,48 -16,775,100,29,39",sg,exp=2)
        stroke(k,"side-lock"+tag,"head","K",M[1],"-44,798,60,12 -52,751,68,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"65,778,40,8 44,790,62,2",sg)
    for i,z in enumerate((-20,19,58,97,136) if s=="50" else (0,59,118) if s=="100" else (32,102) if s=="200" else (69,)):
        stroke(k,"vent-"+str(i),"breaker","W",M[8],f"330,-205,{z},5 334,-138,{z},4")
    if s in ("50","100"):
        stroke(k,"vest-fold","torso","K",M[5],"59,509,109,9 73,457,96,2")
    if s=="50":
        stroke(k,"earcup-flash","head","W",M[12],"6,791,97,5 -7,798,98,2")
def draw(a,s):
    figure(Kit("worker-with-jackhammer",a,None),s)
def model(m,s):
    figure(Kit("worker-with-jackhammer",None,m),s)