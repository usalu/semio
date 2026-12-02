"""🖋️ Three ink strokes on a white flipchart echo the marker in the presenter's hand."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","softshell","cotton-clothing","leather-shoe","hair","cap-fabric","aluminium-anodised","board-melamine","paper","marker-polymer"]
NOTES=text("Three ink strokes on a white flipchart echo the marker in the presenter's hand.","Drei Tintenstriche auf weißem Flipchart greifen den Marker in der Hand des Vortragenden auf.")
DECISIONS=bilingual_decisions([['List dot, three written lines and a hanging badge.', 'Listenpunkt, drei Schriftzeilen und hängender Ausweis.'], ['The badge hangs below its bright lanyard.', 'Der Ausweis hängt unter dem hellen Band.'], ['Three bold strokes and the bright lanyard remain.', 'Drei kräftige Schriftstriche und das helle Band bleiben.'], ['White chart, black marker and tripod legs.', 'Weißes Blatt, schwarzer Marker und Stativbeine.']],["Three ink strokes on a white flipchart echo the marker in the presenter's hand.", 'Drei Tintenstriche auf weißem Flipchart greifen den Marker in der Hand des Vortragenden auf.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis W y 2 -9,-103,0,108,143 -7,-9,0,119,150 -8,101,0,108,141
50 zip-jacket torso K y 1 -12,-34,0,125,149 -8,76,0,118,144 -7,223,0,114,141 -2,374,0,131,156 1,483,0,125,165 -5,545,0,79,103
100 zip-jacket torso K y 1 -12,-33,0,126,150 -8,181,0,115,142 -2,382,0,132,156 0,483,0,125,165 -5,545,0,80,103
200 zip-jacket torso K y 1 -12,-32,0,127,150 -7,219,0,116,143 -1,431,0,131,162 -5,545,0,81,104
500 zip-jacket torso K y 1 -12,-31,0,128,150 -7,253,0,117,144 -1,441,0,131,162 -5,546,0,82,105
all neck neck W y 0 -3,533,0,53,46 0,674,0,50,45
all jaw head W y 0 37,624,0,29,30 20,678,0,70,62 0,753,0,82,74 -8,807,0,73,67
all hair head K y 4 -44,681,0,43,61 -33,751,0,65,77 -12,811,0,75,72
all cap head W y 5 -11,782,0,81,75 -13,815,0,86,79 -18,854,0,66,61 -22,871,0,31,34
all peak head K x 5 41,790,0,9,65 112,783,0,8,56 148,775,0,5,39
all sleeve upper-arm-* K y 1 -3,192,180,51,48 -3,364,180,59,54 -1,521,180,67,61 2,548,180,51,49
all arm forearm-* K y 1 1,-72,180,38,35 0,75,180,46,43 -2,213,180,52,48
all palm hand-* W y 0 6,-219,180,21,15 5,-142,180,39,26 0,-55,180,31,24
all chinos thigh-* W y 2 2,-437,91,58,51 -8,-222,91,68,61 -8,10,91,84,70
all shin shank-* W y 2 2,-881,91,43,39 -8,-637,91,55,50 1,-411,91,56,52
all shoe foot-* K x 3 -68,-904,91,49,44 -6,-891,91,62,47 139,-922,91,31,45
all toe toe-* K x 3 127,-923,91,30,44 187,-919,91,34,46 244,-930,91,21,30
all board easel K y/18 7 28,46,-895,15,356 -112,1048,-895,15,356
all sheet easel W y/18 8 45,67,-895,3,342 -91,1019,-895,3,342
all clamp easel K y/12 6 -92,993,-895,8,310 -97,1022,-895,8,310
all rear rear-leg K y 6 -445,-952,-889,14,13 -102,1005,-890,12,12
all marker marker K y 9 21,-254,-156,7,7 21,-117,-156,8,8
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",-545),("r",-1241)):
        stroke(k,"upright"+tag,"easel","K",M[6],f"174,-949,{z},12 -110,1043,{z},10",role="body")
    for tag,y,z0,z1 in (("a",837,-1131,-877),("b",714,-1093,-792),("c",583,-1130,-993)):
        x=45-(y-67)*.14
        stroke(k,"writing-"+tag,"easel","K",M[9],f"{x+5},{y},{z0},9 {x+5},{y-6},{z1},6")
    if s!="500":
        stroke(k,"lanyard","torso","W",M[2],"78,492,63,5 121,338,24,3")
    if s in ("50","100"):
        profile(k,"badge","torso","W","y",M[8],"127,282,24,4,26 124,344,24,4,26",exp=8)
    if s=="50":
        stroke(k,"list-dot","easel","K",M[9],"-53,714,-1131,8 -52,709,-1132,6")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"73,743,38,9 53,754,63,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[4],"-25,780,64,12 -32,727,69,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[1],"82,471,118,10 92,418,99,2")

def draw(a,s):
    figure(Kit("presenter-at-flipchart",a,None),s)
def model(m,s):
    figure(Kit("presenter-at-flipchart",None,m),s)