"""🖋️ A compact pack bounces above the black shorts. The child's white sneakers turn up at the toes."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-jersey","cotton-short","canvas-sneaker","nylon-pack","cotton-sock"]
NOTES=text("A compact pack bounces above the black shorts. The child's white sneakers turn up at the toes.","Der kleine Rucksack federt über schwarzen Shorts. Die weißen Turnschuhe sind an den Spitzen hochgezogen.")
DECISIONS=bilingual_decisions([['Shoe edge, pointed fringe and pack piping.', 'Sohlenkante, spitzer Pony und Rucksackpaspel.'], ['Keep the fringe and piping above the white shoes.', 'Pony und Paspel bleiben über den weißen Schuhen.'], ['One pack edge breaks its black silhouette.', 'Eine Kante unterbricht das schwarze Rucksackprofil.'], ['Black pack, shorts and hair against white limbs.', 'Schwarzer Rucksack, Shorts und Haar gegen helle Glieder.']],["A compact pack bounces above the black shorts. The child's white sneakers turn up at the toes.", 'Der kleine Rucksack federt über schwarzen Shorts. Die weißen Turnschuhe sind an den Spitzen hochgezogen.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -5,506,0,66,85 -4,574,0,71,91 -3,641,0,65,84
50 shirt torso W y 2 -9,561,0,78,95 -5,617,0,72,86 -6,722,0,69,82 -1,819,0,79,92 -1,874,0,72,95 0,924,0,43,53
100 shirt torso W y 2 -9,561,0,79,95 -5,685,0,69,84 -1,825,0,79,93 -1,875,0,73,95 0,924,0,43,54
200 shirt torso W y 2 -9,562,0,80,96 -5,715,0,71,84 -1,845,0,78,95 0,925,0,44,55
500 shirt torso W y 2 -9,563,0,80,96 -4,733,0,72,86 -1,847,0,78,95 0,925,0,45,56
all neck neck W y 0 1,899,0,35,31 6,1007,0,33,30
all cheek head W y 0 30,965,0,22,22 21,1009,0,54,49 11,1073,0,66,60 4,1112,0,58,51
all fringe head K y 1 -18,1025,0,45,53 -12,1081,0,62,62 -2,1123,0,60,55 -7,1145,0,25,24
all sleeve arm-* W y 2 -1,792,105,34,32 -3,851,105,38,35 -1,881,104,30,30
all upper-arm arm-* W y 0 1,679,105,25,22 -2,803,105,31,26
all forearm forearm-* W y 0 0,533,105,20,17 2,628,105,27,23 1,691,105,25,22
all fist hand-* W y 0 5,467,105,15,12 3,505,105,25,18 0,546,105,20,16
all shorts thigh-* K y 3 -1,440,55,43,35 -5,527,55,50,42 -4,581,55,52,43
all leg thigh-* W y 0 2,310,55,32,28 -2,454,55,41,33
all calf shank-* W y 0 1,51,55,20,18 -5,197,55,32,27 2,324,55,32,28
all sock shank-* W y 6 0,49,55,21,19 1,102,55,23,21
all sneaker foot-* W x 4 -39,27,55,27,27 0,34,55,34,29 79,19,55,19,28
all toe toe-* W x 4 72,19,55,19,27 107,20,55,20,28 137,16,55,13,19
all pack pack K y 5 -91,672,0,48,66 -102,706,0,62,79 -106,798,0,58,78 -87,857,0,47,63
"""
def figure(k,s):
    plates(k,s,M,BODY)
    if s!="500":
        stroke(k,"white-piping","pack","W",M[5],"-148,797,42,4 -152,733,44,2")
    if s in ("50","100"):
        stroke(k,"bang","head","K",M[1],"27,1100,47,10 56,1063,53,1")
    if s=="50":
        stroke(k,"shoe-edge","foot-l","K",M[4],"16,12,80,3 66,10,78,1")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"70,1065,32,8 53,1074,50,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"12,1098,49,12 42,1064,57,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","L",M[2],"54,848,69,11 56,811,72,2")

def draw(a,s):
    figure(Kit("running-child",a,None),s)
def model(m,s):
    figure(Kit("running-child",None,m),s)