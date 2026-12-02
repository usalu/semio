"""🖋️ A large head, rounded shirt front and short legs distinguish the toddler as the arms spread for balance."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-jersey","cotton-short","canvas-sneaker"]
NOTES=text(*["A large head, rounded shirt front and short legs distinguish the toddler as the arms spread for balance.","Großer Kopf, runder Pulloverbauch und kurze Beine kennzeichnen das Kind mit seitlich ausgebreiteten Armen."])
DECISIONS=bilingual_decisions([["Velcro fastening, large eye and short forelock.","Klettverschluss, großes Auge und kurze Stirnlocke."],["Round belly and one jersey shadow.","Runder Bauch und ein Stoffschatten."],["Compact shorts above two independent knees.","Kurze Hose über zwei beweglichen Knien."],["A large black hair cap, short legs and spread arms.","Große schwarze Haarkappe, kurze Beine und gespreizte Arme."]],["A large head, rounded shirt front and short legs distinguish the toddler as the arms spread for balance.","Großer Kopf, runder Pulloverbauch und kurze Beine kennzeichnen das Kind mit seitlich ausgebreiteten Armen."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all nappy-shorts pelvis K y 3 -5,337,0,66,79 -3,385,0,72,81 1,449,0,63,74
50 shirt torso W y 2 4,389,0,79,79 7,439,0,79,80 10,496,0,77,77 6,547,0,69,72 1,616,0,61,73 1,647,0,54,71 0,684,0,32,40
100 shirt torso W y 2 4,389,0,79,80 9,471,0,80,79 7,536,0,71,73 1,634,0,58,74 0,684,0,33,40
200 shirt torso W y 2 4,390,0,80,80 10,485,0,79,79 2,614,0,63,73 0,685,0,33,41
500 shirt torso W y 2 4,390,0,80,80 10,489,0,79,79 2,622,0,63,73 0,685,0,34,41
all throat neck W y 0 0,668,0,31,26 6,748,0,29,25
all cheeks head W y 0 27,704,0,19,21 19,744,0,49,46 12,800,0,62,56 4,841,0,55,49
50/100/200 hair head K y 1 -24,755,0,46,47 -24,805,0,62,58 -12,850,0,63,51 -7,874,0,22,25
500 hair head K y 1 -22,755,0,44,47 -20,808,0,59,58 -10,850,0,61,51 -7,874,0,22,25
all shirt-arm arm-* W y 2 -1,581,88,26,24 -2,620,88,28,25 -1,646,87,26,23
all upper arm-* W y 0 1,504,88,20,17 -1,587,88,24,21
all forearm forearm-* W y 0 0,404,88,17,14 2,469,88,22,19 1,516,88,20,17
50/100/200 hand hand-* W y 0 5,348,88,15,12 3,381,88,21,15 1,413,88,16,13
500 hand hand-* W y 0 8,336,88,16,13 3,379,88,22,15 1,413,88,16,13
all shorts thigh-* K y 3 -1,303,46,37,32 -4,355,46,42,37 -3,398,46,44,38
all leg thigh-* W y 0 2,209,46,29,25 -1,312,46,36,29
all calf shank-* W y 0 1,34,46,18,16 -3,133,46,26,23 1,221,46,28,24
all soft-shoe foot-* W x 4 -29,20,46,20,23 -1,24,46,24,25 53,14,46,14,24
all toe toe-* W x 4 46,14,46,14,22 74,16,46,16,23 95,11,46,10,16
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"forelock"+tag,"head","K",M[1],"19,842,40,9 41,811,48,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"65,792,29,7 49,799,45,2",sg)
    if s in ("50","100"):
        stroke(k,"jersey-shade","torso","L",M[2],"55,602,49,7 66,548,42,2")
    if s=="50":
        stroke(k,"fastening","foot-l","K",M[4],"16,41,62,3 30,35,59,1")
def draw(a,s):
    figure(Kit("walking-toddler",a,None),s)
def model(m,s):
    figure(Kit("walking-toddler",None,m),s)