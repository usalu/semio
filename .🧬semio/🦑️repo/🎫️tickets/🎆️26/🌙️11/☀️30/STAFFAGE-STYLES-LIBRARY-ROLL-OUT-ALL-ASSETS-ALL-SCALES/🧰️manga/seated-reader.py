"""🖋️ The reader's dark knit sleeves enclose a white top-bound notebook. A paper cup rests on the long slatted bench."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","knit-wool","denim","canvas-sneaker","paper","paper-cup","wood-bench","steel-zinc"]
NOTES=text("The reader's dark knit sleeves enclose a white top-bound notebook. A paper cup rests on the long slatted bench.","Die dunklen Strickärmel rahmen einen weißen Kopfblock. Ein Papierbecher steht auf der langen Lattenbank.")
DECISIONS=bilingual_decisions([['Two ruled lines, a cup sleeve and a bob highlight.', 'Zwei Schreiblinien, Bechermanschette und Haarlicht.'], ['One ruled line and the cup sleeve remain.', 'Eine Schreiblinie und die Bechermanschette bleiben.'], ['One line identifies the moving page.', 'Eine Linie kennzeichnet das bewegliche Blatt.'], ['White page against dark arms and slatted wood.', 'Weiße Seite vor dunklen Armen und Holzlatten.']],["The reader's dark knit sleeves enclose a white top-bound notebook. A paper cup rests on the long slatted bench.", 'Die dunklen Strickärmel rahmen einen weißen Kopfblock. Ein Papierbecher steht auf der langen Lattenbank.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis W x 3 -97,465,0,71,130 -4,471,0,84,144 86,474,0,74,134
all waist lumbar K y 2 -25,491,0,118,144 -39,602,0,114,141 -28,784,0,111,135
50 knit torso K y 2 -29,700,0,111,138 -28,809,0,115,140 -23,911,0,124,145 -13,1001,0,117,151 -17,1069,0,68,85
100 knit torso K y 2 -29,701,0,112,139 -26,842,0,117,142 -17,982,0,121,151 -17,1069,0,69,86
200 knit torso K y 2 -29,701,0,113,139 -24,901,0,123,145 -15,1005,0,116,151 -17,1070,0,70,87
500 knit torso K y 2 -28,702,0,114,140 -22,917,0,124,146 -15,1007,0,116,152 -17,1070,0,71,88
all neck neck W y 0 -15,1045,0,51,43 11,1182,0,47,41
all cheek head W y 0 57,1123,0,29,30 38,1171,0,62,54 25,1245,0,76,68 13,1295,0,65,58
all bob head K y 1 -21,1125,0,44,55 -22,1193,0,61,72 -4,1270,0,78,74 -7,1308,0,60,55 -9,1331,0,27,30
all sleeve arm-* K y 2 19,681,165,48,44 16,856,165,56,50 17,1006,165,60,54
all knit-wrist forearm-* K y 2 21,445,165,36,32 22,577,165,42,38 19,703,165,48,44
all hand hand-* W y 0 25,347,165,25,16 25,398,165,37,25 21,457,165,30,22
all jeans thigh-* W x 3 -19,480,85,80,68 87,487,85,75,61 278,490,85,62,54 416,490,85,52,47
all calf shank-* W y 3 410,68,85,39,35 405,285,85,50,45 410,500,85,52,46
all shoe foot-* K x 4 351,42,85,42,41 405,54,85,54,45 534,29,85,29,42
all toe toe-* K x 4 526,27,85,27,41 574,27,85,27,41 609,18,85,16,29
all seat-1 seat W y/25 7 -122,399,-160,33,599 -122,429,-160,33,599
all seat-2 seat W y/25 7 -49,399,-160,32,599 -49,431,-160,32,599
all seat-3 seat W y/25 7 22,399,-160,32,599 22,432,-160,32,599
all seat-4 seat W y/25 7 94,399,-160,33,599 94,432,-160,33,599
all seat-5 seat W y/25 7 167,399,-160,33,599 167,432,-160,33,599
all seat-6 seat W y/25 7 240,398,-160,33,599 240,431,-160,33,599
all low-slat backrest W y/24 7 -177,565,-160,16,599 -189,659,-160,16,599
all high-slat backrest W y/24 7 -198,710,-160,16,599 -216,850,-160,16,599
all notebook pad K y/12 5 -1,222,228,6,74 -1,435,228,6,74
all page page W y/12 5 -9,230,228,2,70 -9,430,228,2,70
all cup cup W y/2 6 -86,409,-340,30,30 -93,516,-340,43,43 -95,530,-340,44,44
all cup-lip cup K y/2 6 -95,524,-340,44,44 -95,531,-340,44,44
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",310),("r",-630)):
        for id,line in (("front",f"231,9,{z},13 199,402,{z},15"),("rear",f"-272,12,{z},13 -175,402,{z},15"),("back",f"-163,400,{z},14 -259,837,{z},13"),("rail",f"-169,385,{z},17 231,385,{z},17")):
            stroke(k,id+"-"+tag,"frame-"+tag,"K",M[8],line,role="body")
    if s!="500":
        stroke(k,"page-rule","page","K",M[5],"-12,373,181,2 -12,373,256,2")
    if s in ("50","100"):
        stroke(k,"cup-sleeve","cup","K",M[6],"-53,486,-342,3 -58,453,-342,2")
        stroke(k,"hair-light","head","W",M[1],"-31,1275,62,4 -48,1226,53,2")
    if s=="50":
        stroke(k,"page-rule-two","page","K",M[5],"-12,351,181,2 -12,351,273,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"91,1230,35,8 70,1240,56,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"23,1272,55,14 55,1222,63,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[2],"73,994,103,10 79,948,96,2")

def draw(a,s):
    figure(Kit("seated-reader",a,None),s)
def model(m,s):
    figure(Kit("seated-reader",None,m),s)