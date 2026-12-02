"""🖋️ A white envelope, broad scarf and square dispatch bag stand out from the letter carrier's long black coat."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","service-coat","service-scarf","service-trouser","leather-shoe","satchel-canvas","paper"]
NOTES=text("A white envelope, broad scarf and square dispatch bag stand out from the letter carrier's long black coat.","Weißer Brief, breiter Schal und eckige Posttasche heben sich vom langen schwarzen Dienstmantel ab.")
DECISIONS=bilingual_decisions([['Letter fold, pocket seam and satchel buckle.', 'Briefumschlagfalz, Taschennaht und Schnalle.'], ['Scarf tail and buckle mark the carrying side.', 'Schalende und Schnalle kennzeichnen die Trageseite.'], ['A folded envelope crosses the black service coat.', 'Ein gefalteter Umschlag hebt sich vom schwarzen Dienstmantel ab.'], ['Plain envelope, dark strap and light bag.', 'Schlichter Umschlag, dunkler Riemen und helle Tasche.']],["A white envelope, broad scarf and square dispatch bag stand out from the letter carrier's long black coat.", 'Weißer Brief, breiter Schal und eckige Posttasche heben sich vom langen schwarzen Dienstmantel ab.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hem pelvis K y 2 -12,635,0,131,171 -14,693,0,126,167 -11,872,0,118,148 -7,1010,0,117,146
all waist lumbar K y 2 -10,944,0,120,146 -12,1081,0,116,143 -8,1266,0,121,147
50 upper-coat torso K y 2 -9,1156,0,121,148 -7,1268,0,126,151 -1,1394,0,130,165 -5,1470,0,107,158 -2,1522,0,70,91
100 upper-coat torso K y 2 -9,1157,0,122,149 -4,1312,0,128,156 -3,1437,0,124,165 -2,1522,0,71,91
200 upper-coat torso K y 2 -9,1157,0,123,150 -3,1388,0,130,163 -2,1523,0,72,92
500 upper-coat torso K y 2 -9,1158,0,123,150 -3,1392,0,131,164 -2,1524,0,73,93
all neck neck W y 0 0,1503,0,54,46 10,1657,0,48,44
all scarf torso W y 3 -2,1497,0,77,74 0,1543,0,70,66
all face head W y 0 48,1590,0,32,31 32,1643,0,68,61 20,1722,0,83,74 8,1764,0,69,65
all crop head K y 1 -21,1659,0,53,64 -14,1724,0,75,78 2,1776,0,79,71 -4,1804,0,31,37
all sleeves arm-* K y 2 -5,1107,190,53,51 -2,1299,190,62,59 -3,1437,190,68,68
all cuff forearm-* K y 2 0,855,221,41,38 0,976,207,48,43 -3,1136,190,54,50
all palm hand-* W y 0 5,758,220,28,21 4,802,221,40,28 0,866,221,35,25
all leg thigh-* W y 4 2,505,89,55,49 -5,743,89,70,63 -9,974,89,83,70
all calf shank-* W y 4 0,85,89,44,40 -6,327,89,55,49 1,536,89,57,51
all shoe foot-* K x 5 -67,48,89,48,44 -6,66,89,66,48 162,32,89,32,44
all toe toe-* K x 5 146,32,89,32,44 191,29,89,29,43 235,20,89,18,31
all bag satchel L y/7 6 -51,765,-251,136,68 -41,803,-258,159,83 -40,988,-258,159,88 -37,1020,-254,143,80
all flap satchel K y/6 6 -42,950,-330,147,10 -37,1004,-328,148,13
all strap satchel K y 6 -36,1007,-255,17,13 -18,1220,-212,16,12 -1,1477,-145,19,14
all envelope letter W y/10 7 -6,715,-222,59,3 5,810,-221,59,3
"""
def figure(k,s):
    plates(k,s,M,BODY)
    if s!="500":
        stroke(k,"flap-fold","letter","K",M[7],"-51,798,-217,2 -2,755,-217,2")
        stroke(k,"flap-fold-return","letter","K",M[7],"-2,755,-217,2 58,799,-217,2")
    if s in ("50","100"):
        stroke(k,"bag-buckle","satchel","W",M[6],"-33,977,-343,10 -32,955,-343,9")
        stroke(k,"scarf-tail","torso","W",M[3],"49,1511,49,14 62,1399,112,9",role="body")
    if s=="50":
        stroke(k,"coat-pocket","lumbar","W",M[2],"57,1099,124,5 78,1066,107,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"98,1712,40,9 73,1724,64,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"24,1767,62,15 54,1710,69,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[2],"76,1455,121,11 91,1399,104,2")

def draw(a,s):
    figure(Kit("postal-carrier",a,None),s)
def model(m,s):
    figure(Kit("postal-carrier",None,m),s)