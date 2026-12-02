"""🖋️ A high square schoolbag with a light flap and twin straps sits above the child's dark trousers."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-jersey","cotton-twill","canvas-sneaker","polyester-pack"]
NOTES=text("A high square schoolbag with a light flap and twin straps sits above the child's dark trousers.","Der hohe eckige Schulranzen mit heller Klappe und zwei Trägern sitzt über der dunklen Hose des Kindes.")
DECISIONS=bilingual_decisions([['Clasp, front crease and pointed fringe.', 'Schließe, Vorderfalte und spitzer Pony.'], ['Keep the lock and clasp on the bag flap.', 'Haarsträhne und Verschluss der Taschenklappe bleiben.'], ['White jumper and visible bag closure.', 'Heller Pullover und sichtbarer Taschenverschluss.'], ['The square pack flap and straps carry the silhouette.', 'Eckige Klappe und Träger bestimmen das Profil.']],["A high square schoolbag with a light flap and twin straps sits above the child's dark trousers.", 'Der hohe eckige Schulranzen mit heller Klappe und zwei Trägern sitzt über der dunklen Hose des Kindes.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -5,608,0,74,96 -5,682,0,79,99 -3,754,0,69,92
50 jumper torso L y 2 -11,659,0,90,104 -10,724,0,84,98 -8,840,0,78,94 -2,954,0,87,104 -2,1013,0,77,107 1,1069,0,45,58
100 jumper torso L y 2 -11,659,0,91,104 -8,803,0,79,96 -2,957,0,87,105 -2,1014,0,77,107 1,1069,0,45,59
200 jumper torso W y 2 -11,660,0,92,105 -8,837,0,80,96 -2,987,0,86,106 1,1069,0,46,60
500 jumper torso W y 2 -11,661,0,92,105 -8,855,0,81,97 -2,989,0,86,106 1,1070,0,47,61
all throat neck W y 0 0,1047,0,39,34 8,1158,0,35,32
all jaw head W y 0 35,1110,0,24,24 24,1157,0,57,51 13,1225,0,70,62 6,1263,0,60,55
all bob head K y 1 -31,1157,0,44,55 -22,1210,0,61,65 -8,1263,0,70,64 -14,1299,0,29,30
all long-sleeve arm-* L y 2 0,786,117,34,32 -4,928,117,41,37 -3,1007,117,43,40
all cuff forearm-* L y 2 0,620,117,25,23 1,705,117,30,27 0,803,117,35,33
all hand hand-* W y 0 5,535,117,17,13 3,582,117,28,19 1,636,117,22,17
all slacks thigh-* K y 3 2,365,61,38,33 -4,548,61,48,41 -6,688,61,56,47
all trouser-leg shank-* K y 3 0,58,61,31,26 -4,229,61,38,32 1,383,61,40,34
all shoe foot-* W x 4 -46,31,61,31,30 -1,38,61,38,33 92,22,61,22,32
all toe toe-* W x 4 84,20,61,20,30 126,23,61,23,32 162,17,61,14,21
all bag pack K y/6 5 -128,681,0,85,101 -135,706,0,99,114 -137,886,0,99,115 -123,980,0,78,109 -103,1005,0,64,92
all cover pack W y/6 5 -212,833,0,15,99 -212,920,0,16,104 -187,966,0,21,99
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"strap-"+tag,"torso","K",M[5],"27,1023,83,10 59,814,71,8",sg,role="body")
    if s!="500":
        stroke(k,"clasp","pack","K",M[5],"-227,859,22,7 -227,838,22,7")
    if s in ("50","100"):
        stroke(k,"fringe","head","K",M[1],"27,1252,50,12 57,1210,54,1")
    if s=="50":
        stroke(k,"pack-crease","pack","W",M[5],"-212,753,90,4 -223,723,68,1")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"77,1213,33,8 56,1222,52,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"18,1244,49,13 44,1202,59,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","K",M[2],"60,970,71,10 59,934,77,2")

def draw(a,s):
    figure(Kit("schoolchild-with-backpack",a,None),s)
def model(m,s):
    figure(Kit("schoolchild-with-backpack",None,m),s)