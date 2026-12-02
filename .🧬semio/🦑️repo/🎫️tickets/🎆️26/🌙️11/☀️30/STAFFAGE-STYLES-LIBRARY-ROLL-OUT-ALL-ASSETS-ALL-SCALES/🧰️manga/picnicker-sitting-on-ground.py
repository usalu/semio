"""🖋️ The bearded picnicker raises a dark apple above a white blanket with checked borders."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","flannel","denim","leather","wool-blanket","apple"]
NOTES=text("The bearded picnicker raises a dark apple above a white blanket with checked borders.","Der bärtige Picknicker hebt einen dunklen Apfel über einer weißen Decke mit Karorand.")
DECISIONS=bilingual_decisions([['Apple highlight and stem against the beard.', 'Lichtpunkt und Stiel am Apfel vor dem Bart.'], ['The beard stroke and apple stem survive.', 'Bartstrich und Apfelstiel bleiben.'], ['Crossed bands define the blanket corner.', 'Gekreuzte Streifen kennzeichnen die Deckenecke.'], ['Two border bands surround the dark seated legs.', 'Zwei Randstreifen rahmen die dunklen angewinkelten Beine.']],['The bearded picnicker raises a dark apple above a white blanket with checked borders.', 'Der bärtige Picknicker hebt einen dunklen Apfel über einer weißen Decke mit Karorand.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all blanket blanket W y/20 5 200,0,0,700,600 200,5,0,700,600
all hip pelvis K y 3 -8,573,0,107,139 -9,687,0,115,148 -5,771,0,105,141
50 flannel torso L y 2 -12,662,0,121,147 -10,773,0,116,142 -2,983,0,112,141 1,1111,0,126,153 -2,1183,0,109,153 -3,1225,0,74,87
100 flannel torso L y 2 -12,663,0,122,148 -8,839,0,114,141 1,1094,0,126,152 -2,1186,0,109,153 -3,1226,0,74,88
200 flannel torso W y 2 -12,664,0,123,148 -6,912,0,117,145 1,1130,0,126,154 -3,1225,0,75,89
500 flannel torso W y 2 -12,664,0,124,149 -5,941,0,118,146 1,1133,0,126,155 -3,1226,0,76,90
all neck neck W y 0 0,1187,0,51,46 4,1321,0,48,42
all face head W y 0 37,1275,0,30,30 18,1330,0,67,61 5,1402,0,79,73 1,1445,0,67,61
all beard head K y 1 43,1253,0,21,23 37,1286,0,48,53 44,1331,0,54,57 56,1344,0,34,49
all crop head K y 1 -31,1364,0,49,66 -20,1420,0,76,76 -9,1462,0,69,69 -13,1483,0,34,37
all sleeve upper-arm-* L y 2 -3,866,172,51,44 -6,1034,172,59,50 -2,1176,172,63,53
all cuff forearm-* L y 2 -1,743,172,40,38 -3,818,172,45,41 -2,885,172,50,45
all bare-arm forearm-* W y 0 0,616,172,33,26 4,755,172,41,37
all hand hand-* W y 0 4,526,169,27,17 4,577,172,38,27 0,631,172,30,23
all denim thigh-* K y 3 2,245,87,56,52 -5,457,87,67,61 -9,688,87,83,70
all jean shank-* K y 3 2,-166,87,42,38 -6,53,87,51,48 1,274,87,56,49
all boot foot-* W x 4 -61,-196,87,40,41 -6,-178,87,59,45 122,-208,87,29,44
all toe toe-* W x 4 113,-210,87,27,42 164,-208,87,29,45 213,-216,87,20,30
all apple apple K y 6 13,508,-126,17,17 14,525,-126,31,32 16,552,-127,39,39 16,572,-127,32,31 13,581,-126,17,16
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",526),("r",-526)):
        profile(k,"woven-border-"+tag,"blanket","K","y",M[5],f"200,6,{z},697,17 200,8,{z},697,17",exp=22)
    if s!="500":
        for tag,x in (("a",-425),("b",823)):
            profile(k,"end-check-"+tag,"blanket","L","y",M[5],f"{x},8,0,17,596 {x},10,0,17,596",exp=22)
    if s in ("50","100"):
        stroke(k,"stem","apple","K",M[6],"15,575,-127,3 23,589,-129,2")
        stroke(k,"beard-shine","head","W",M[1],"77,1311,32,4 69,1295,35,1")
    if s=="50":
        stroke(k,"apple-glint","apple","W",M[6],"29,562,-95,5 34,555,-96,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"79,1391,38,9 58,1401,60,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"12,1441,62,14 45,1395,66,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","K",M[2],"82,1135,107,10 91,1080,91,2")

def draw(a,s):
    figure(Kit("picnicker-sitting-on-ground",a,None),s)
def model(m,s):
    figure(Kit("picnicker-sitting-on-ground",None,m),s)