"""🖋️ A dark one-piece swimsuit sits between pale limbs on a striped beach towel."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","lycra-swimsuit","cotton-terry"]
NOTES=text(*["A dark one-piece swimsuit sits between pale limbs on a striped beach towel.","Ein schwarzer Badeanzug liegt zwischen hellen Gliedern auf einem gestreiften Strandtuch."])
DECISIONS=bilingual_decisions([["Two towel borders and a reflected seam on the suit.","Zwei Tuchbordüren und ein heller Saum am Badeanzug."],["Bands, closed eyelids and a dark suit.","Streifen, geschlossene Lider und dunkler Badeanzug."],["Two broad black bands frame the limbs.","Zwei breite schwarze Streifen rahmen die Glieder."],["Light towel, black swimsuit and joined toe wedges.","Helles Tuch, schwarzer Badeanzug und kompakte Zehenkeile."]],["A dark one-piece swimsuit sits between pale limbs on a striped beach towel.","Ein schwarzer Badeanzug liegt zwischen hellen Gliedern auf einem gestreiften Strandtuch."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
50/100/200 towel towel W y/32 3 0,0,0,900,450 0,7,0,900,450
500 towel towel W y/28 3 0,-5,0,900,450 0,7,0,900,450
all seat pelvis K x 2 -150,107,0,81,120 -85,108,0,94,139 -22,116,0,94,142 51,119,0,81,133
all waist lumbar K x 2 -327,99,0,77,111 -211,91,0,72,109 -120,96,0,82,123
50 suit torso K x 2 -579,113,0,38,77 -530,116,0,70,126 -466,121,0,96,136 -401,112,0,91,130 -293,99,0,75,113
100 suit torso K x 2 -579,113,0,39,78 -507,119,0,86,131 -425,115,0,94,133 -293,99,0,76,114
200 suit torso K x 2 -578,113,0,39,79 -488,120,0,94,135 -293,99,0,77,115
500 suit torso K x 2 -578,113,0,40,80 -479,120,0,95,135 -293,99,0,78,115
all throat neck W x 0 -706,135,0,44,40 -596,103,0,48,42
all face head W x 0 -815,143,0,57,51 -766,159,0,94,72 -695,167,0,91,66 -641,149,0,43,37
all hair head K x 1 -854,119,0,37,43 -811,128,0,84,74 -754,116,0,76,78 -687,82,0,39,62 -631,71,0,17,48
all upper arm-* W x 0 -540,121,153,49,47 -462,126,153,50,45 -211,123,153,37,34
all forearm forearm-* W x 0 -231,123,153,38,34 -114,123,153,41,34 34,123,153,27,22
all hand hand-* W x 0 21,124,153,27,21 91,128,153,29,25 175,127,153,17,16
all leg thigh-* W x 0 -55,127,85,76,64 135,121,85,64,55 381,123,85,49,43
all shin shank-* W x 0 360,122,85,51,43 507,122,85,53,45 777,121,85,32,28
all heel foot-* W y 0 788,62,85,19,24 798,105,85,26,32 797,157,85,25,33 850,257,85,25,30
50/100 toes toe-* W x 0 841,259,85,22,32 867,270,85,24,34 897,279,85,15,23
200/500 toes toe-* W x 0 841,255,85,21,32 867,261,85,21,34 893,265,85,14,23
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,x,width in (("near",-766,36),("far",760,35)):
        profile(k,"woven-band-"+tag,"towel","K","y",M[3],f"{x},7,0,{width},448 {x},9,0,{width},448",exp=26)
        if s in ("50","100"):
            profile(k,"woven-line-"+tag,"towel","L","y",M[3],f"{x*.87},8,0,10,447 {x*.87},10,0,10,447",exp=25)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"spike"+tag,"head","K",M[1],"-780,176,58,14 -727,186,66,1",sg)
        if s!="500":
            stroke(k,"resting-eye"+tag,"head","K",M[0],"-710,228,37,7 -730,220,58,2",sg)
    if s=="50":
        stroke(k,"suit-light","torso","W",M[2],"-473,189,90,8 -408,177,95,2")
def draw(a,s):
    figure(Kit("sunbather-on-towel",a,None),s)
def model(m,s):
    figure(Kit("sunbather-on-towel",None,m),s)