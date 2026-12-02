"""🖋️ Two white vest bands and the hard-hat brim echo the black telescope on its three spread legs."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","hi-vis-polyester","retroreflective","cotton-clothing","leather-shoe","hdpe-shell","anodised-aluminium","instrument-housing","display-glass"]
NOTES=text(*["Two white vest bands and the hard-hat brim echo the black telescope on its three spread legs.","Zwei helle Westenstreifen und der Helmschirm greifen das schwarze Fernrohr über den drei Stativbeinen auf."])
DECISIONS=bilingual_decisions([["Lens flash, shoulder stripe and hard-hat brim.","Linsenlicht, Schulterstreifen und Helmschirm."],["Reflective shoulder and waist bands identify the vest.","Reflexstreifen an Schulter und Taille kennzeichnen die Weste."],["One waist band above the dark work trousers.","Ein Taillenband über der schwarzen Arbeitshose."],["Three inclined legs carry the black sighting tube.","Drei geneigte Beine tragen das schwarze Messfernrohr."]],["Two white vest bands and the hard-hat brim echo the black telescope on its three spread legs.","Zwei helle Westenstreifen und der Helmschirm greifen das schwarze Fernrohr über den drei Stativbeinen auf."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 4 -8,-104,0,105,135 -7,-6,0,114,144 -9,98,0,103,134
50 vest torso L y 2 -32,-24,0,121,144 -41,99,0,118,141 -40,252,0,107,134 -31,406,0,123,147 -25,495,0,112,151 -29,548,0,66,85
100 vest torso L y 2 -32,-23,0,122,145 -40,184,0,112,138 -32,409,0,124,148 -25,496,0,112,152 -29,549,0,67,86
200 vest torso W y 2 -32,-22,0,123,145 -39,245,0,111,137 -28,448,0,124,151 -29,549,0,68,87
500 vest torso W y 2 -32,-22,0,124,146 -39,268,0,112,138 -28,454,0,125,151 -29,550,0,69,88
all band torso W y 3 -39,154,0,118,142 -39,180,0,117,141
all throat neck W y 0 -29,527,0,49,42 -15,674,0,46,41
all cheek head W y 0 23,614,0,28,30 7,670,0,64,58 -7,740,0,75,68 -12,787,0,64,61
all crop head K y 1 -47,670,0,46,59 -41,732,0,61,73 -22,785,0,69,66
all helmet head W y 6 -19,746,0,91,83 -20,785,0,93,85 -25,816,0,76,71 -26,836,0,32,37
all brim head K x 6 -98,755,0,7,48 4,754,0,8,90 106,745,0,6,46
all upper upper-arm-* W y 4 -11,182,172,46,42 -14,356,172,55,48 -10,493,172,59,53
all rolled forearm-* W y 4 -11,70,172,38,33 -12,145,172,44,39 -11,202,172,48,42
all bare forearm-* W y 0 -9,-77,172,28,22 -8,77,172,38,32
all palm hand-* W y 0 -4,-206,171,20,14 -5,-139,172,35,23 -10,-65,172,29,21
all twill thigh-* K y 4 2,-413,85,54,48 -6,-199,85,65,58 -8,10,85,79,67
all calves shank-* K y 4 2,-815,85,41,37 -8,-596,85,51,46 1,-387,85,54,48
all boot foot-* K x 5 -61,-849,85,48,42 -4,-830,85,67,46 120,-865,85,32,44
all toe toe-* K x 5 110,-867,85,30,43 163,-865,85,32,44 205,-877,85,18,29
all tribrach tripod K y 7 400,400,-30,62,54 400,428,-30,65,57
all instrument instrument W y/6 8 400,423,-30,54,52 397,450,-30,74,65 395,535,-30,86,75 399,558,-30,60,54
all scope instrument K x/2 8 277,610,-30,24,27 334,608,-30,34,32 441,608,-30,40,37 498,609,-30,39,39
all handle instrument W y/5 8 402,686,-30,45,71 401,717,-30,44,70
all display instrument K y/8 9 307,486,-31,5,43 308,533,-31,5,43
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,x,z in (("a",915,-30),("b",142,415),("c",142,-475)):
        stroke(k,"leg-"+tag,"tripod-leg-"+tag,"W",M[7],f"{x},-886,{z},10 400,406,-30,18",role="body")
    for tag,sg in (("l",1),("r",-1)):
        profile(k,"upright"+tag,"instrument","W","y",M[8],f"401,511,{-30+sg*65},25,14 400,701,{-30+sg*65},22,14",exp=6)
        stroke(k,"side-lock"+tag,"head","K",M[1],"-39,741,57,11 -48,696,66,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"60,724,35,8 42,733,57,2",sg)
    if s in ("50","100"):
        stroke(k,"shoulder-band","torso","W",M[3],"46,492,112,16 61,329,88,10")
    if s=="50":
        stroke(k,"lens-flash","instrument","W",M[9],"498,622,-13,5 497,611,-4,2")
def draw(a,s):
    figure(Kit("surveyor-with-total-station",a,None),s)
def model(m,s):
    figure(Kit("surveyor-with-total-station",None,m),s)