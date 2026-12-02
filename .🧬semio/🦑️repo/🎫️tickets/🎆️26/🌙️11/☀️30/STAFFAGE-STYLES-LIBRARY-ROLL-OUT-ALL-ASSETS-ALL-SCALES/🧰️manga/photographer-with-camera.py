"""🖋️ A backwards cap and press badge frame the photographer's black SLR body and white-rimmed zoom."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","softshell","cotton-clothing","leather-shoe","hair","cap-fabric","camera-body"]
NOTES=text("A backwards cap and press badge frame the photographer's black SLR body and white-rimmed zoom.","Rückwärtskappe und Presseausweis rahmen die schwarze Spiegelreflexkamera mit hellem Zoomring.")
DECISIONS=bilingual_decisions([['Press badge lettering, stitched cap and lens filter.', 'Ausweisschrift, Kappennaht und Objektivfilter.'], ['Cap seam and lanyard frame the camera.', 'Kappennaht und Band rahmen die Kamera.'], ['One white lanyard crosses the dark jacket.', 'Ein weißes Ausweisband kreuzt die dunkle Jacke.'], ['Backwards cap and block camera at eye level.', 'Rückwärtskappe und kompakte Kamera auf Augenhöhe.']],["A backwards cap and press badge frame the photographer's black SLR body and white-rimmed zoom.", 'Rückwärtskappe und Presseausweis rahmen die schwarze Spiegelreflexkamera mit hellem Zoomring.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis W y 2 -7,-108,0,108,140 -8,-23,0,117,148 -9,105,0,103,136
50 jacket torso K y 1 -11,-37,0,125,147 -13,46,0,119,145 -8,206,0,111,135 1,361,0,129,155 -2,469,0,122,164 -6,526,0,81,100
100 jacket torso K y 1 -11,-36,0,124,148 -9,173,0,112,139 0,363,0,129,155 -1,470,0,121,164 -6,526,0,82,100
200 jacket torso K y 1 -11,-35,0,125,148 -7,209,0,113,139 0,405,0,128,160 -6,526,0,82,102
500 jacket torso K y 1 -11,-35,0,126,150 -5,224,0,114,142 0,422,0,127,162 -6,526,0,84,102
all neck neck W y 0 0,510,0,55,47 -1,652,0,48,44
all face head W y 0 34,604,0,31,34 18,650,0,68,64 -3,737,0,82,77 -12,795,0,71,68
all nape head K y 4 -48,653,0,42,66 -42,723,0,62,81 -17,788,0,72,72
all cap head W y 5 -11,755,0,84,76 -16,797,0,90,81 -21,836,0,74,68 -24,859,0,31,39
all back-brim head K x 5 -186,773,0,7,30 -144,775,0,10,57 -75,776,0,10,69
all upper upper-arm-* K y 1 -3,183,175,53,48 -3,359,175,58,53 -1,492,174,66,61 1,534,173,54,51
all sleeve forearm-* K y 1 1,-70,175,37,35 2,67,175,46,41 -2,210,175,53,48
all palm hand-* W y 0 9,-165,176,26,19 5,-116,175,39,26 0,-51,175,32,24
all trousers thigh-* W y 2 0,-425,88,58,51 -9,-223,88,69,62 -7,7,88,84,70
all calves shank-* W y 2 3,-851,88,43,39 -9,-605,88,55,50 1,-399,88,57,51
all shoe foot-* K x 3 -65,-877,88,48,43 -5,-866,88,59,48 134,-891,88,34,46
all toe toe-* K x 3 125,-894,88,31,44 182,-892,88,33,45 236,-902,88,21,30
all press-pass torso W y/8 2 117,286,26,5,26 119,345,26,5,26
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for id,ink,rows in [
        ("body","black",[(-.062,0,0,.048,.067),(.012,0,0,.05,.069),(.024,0,0,.043,.062)]),
        ("lens","black",[(.012,0,-.013,.044,.044),(.082,0,-.013,.04,.04),(.122,0,-.013,.044,.044)]),
        ("filter","white",[(.118,0,-.013,.044,.044),(.125,0,-.013,.043,.043)])]:
        k.limb(id,"camera",ink,rows,e=7 if id=="body" else 2,z=(.31,.43,1.8),material=M[6])
    if s!="500":
        stroke(k,"lanyard","torso","W",M[2],"78,481,59,5 119,340,26,3")
    if s in ("50","100"):
        stroke(k,"cap-stitch","head","K",M[5],"-67,803,63,3 30,805,72,2")
    if s=="50":
        stroke(k,"badge-rule","torso","K",M[2],"126,326,7,2 125,326,46,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"71,726,39,9 52,738,64,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[4],"-33,742,64,12 -40,693,69,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[1],"78,454,119,10 90,406,102,2")

def draw(a,s):
    figure(Kit("photographer-with-camera",a,None),s)
def model(m,s):
    figure(Kit("photographer-with-camera",None,m),s)