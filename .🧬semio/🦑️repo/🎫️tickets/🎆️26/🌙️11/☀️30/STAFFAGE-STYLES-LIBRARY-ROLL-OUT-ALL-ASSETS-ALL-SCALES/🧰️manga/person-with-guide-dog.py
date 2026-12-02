"""🖋️ A white Labrador in a black working harness leads the woman in a cropped, inked denim jacket."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin-medium","hair-brown","denim-jacket","denim-jeans","leather-boot","sunglass-polymer","bag-leather","dog-short-fur","dog-bare-skin","harness-leather"]
NOTES=text("A white Labrador in a black working harness leads the woman in a cropped, inked denim jacket.","Ein weißer Labrador mit schwarzem Führgeschirr führt die Frau in kurzer schwarzer Jeansjacke.")
DECISIONS=bilingual_decisions([['Pocket seam, jacket lapel and canine eye.', 'Taschennaht, Jackenrevers und Hundeauge.'], ['The lapel divides the black jacket.', 'Das Revers teilt die schwarze Jacke.'], ['The dark canine eye leads the white muzzle.', 'Das dunkle Hundeauge führt zur weißen Schnauze.'], ['The harness and ears mark the white Labrador.', 'Geschirr und Ohren kennzeichnen den weißen Labrador.']],['A white Labrador in a black working harness leads the woman in a cropped, inked denim jacket.', 'Ein weißer Labrador mit schwarzem Führgeschirr führt die Frau in kurzer schwarzer Jeansjacke.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis W y 3 -8,816,0,103,141 -4,913,0,112,148 -9,1009,0,102,140
50 jacket torso K y 2 -8,945,0,127,148 -10,1014,0,120,143 -2,1208,0,111,135 3,1321,0,121,153 -2,1397,0,101,158 -2,1455,0,59,80
100 jacket torso K y 2 -8,946,0,125,147 -2,1207,0,113,139 3,1320,0,122,155 -2,1401,0,100,158 -1,1455,0,60,81
200 jacket torso K y 2 -8,947,0,126,147 -1,1277,0,117,148 1,1398,0,100,157 0,1456,0,61,81
500 jacket torso K y 2 -8,948,0,126,148 -1,1297,0,119,150 -1,1398,0,101,157 0,1455,0,62,81
all neck neck W y 0 0,1438,0,53,46 4,1559,0,48,42
all face head W y 0 34,1499,0,28,31 19,1543,0,67,62 13,1610,0,80,74 0,1672,0,72,65
all bob head K y 1 -37,1522,0,54,67 -31,1598,0,70,83 -13,1660,0,85,79 -18,1711,0,25,32
all shades head K y 5 78,1597,0,14,68 77,1622,0,18,72
all sleeves arm-* K y 2 0,1063,165,48,47 -5,1244,165,57,51 -2,1364,164,64,55 2,1408,161,40,47
all cuffs forearm-* K y 2 -1,847,165,36,32 0,941,165,43,43 0,1094,165,48,48
all palm hand-* W y 0 8,735,165,28,16 5,774,165,40,25 0,853,165,31,24
all jeans thigh-* W y 3 2,478,85,52,48 -3,701,85,69,62 -7,923,85,83,70
all calves shank-* W y 3 -1,72,85,42,37 -8,326,85,55,50 2,513,85,54,47
all boot foot-* K x 4 -61,45,85,45,43 -17,73,85,73,46 126,35,85,35,45
all toe toe-* K x 4 119,29,85,29,43 166,30,85,30,44 217,21,85,18,30
all satchel pelvis K y 6 -51,770,-206,74,45 -47,800,-210,92,68 -38,950,-207,99,68 -34,974,-200,78,59
all haunch dog-pelvis W x 7 -99,465,340,81,73 -62,487,340,106,82 60,484,340,116,91 103,484,340,94,76
all flank dog-lumbar W x 7 28,484,340,97,77 126,485,340,108,76 257,486,340,111,82
all chest dog-thorax W x 7 208,480,340,110,81 326,469,340,135,94 432,474,340,123,88 484,496,340,83,66
all ruff dog-neck W y 7 447,475,340,85,77 500,560,340,85,76 588,641,340,68,61 621,670,340,64,58
all skull dog-head W x 7 570,658,340,46,54 627,669,340,75,69 695,661,340,66,59 732,641,340,42,48
all muzzle dog-head W x 7 688,638,340,42,50 751,629,340,35,42 843,633,340,20,30
all nose dog-head K x 8 824,639,340,19,32 858,638,340,17,28
all jaw dog-jaw W x 7 656,619,340,25,42 819,608,340,16,24
all tail-root dog-tail-1 W x 7 -192,475,340,27,25 -133,496,340,33,30 -66,539,340,38,36
all tail-mid dog-tail-2 W x 7 -302,424,340,21,20 -240,450,340,25,23 -180,481,340,29,25
all tail-tip dog-tail-3 W x 7 -403,404,340,7,9 -345,410,340,17,17 -292,429,340,21,20
all chest-belt dog-thorax K x 9 325,469,340,137,97 349,471,340,137,96
all handle dog-harness-handle K y 9 322,574,340,15,12 259,702,300,12,10 137,911,232,14,11
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for code,z1,z2,z3 in (("n",285,260,272),("f",395,420,408)):
        for id,bone,ink,axis,rows in [
            ("ear","dog-ear-"+code,"K","y",f"636,606,{z2},17,13 646,672,{z2},36,17 661,706,{z1},34,16"),
            ("haunch","dog-thigh-h"+code,"W","y",f"39,299,{z2},36,30 18,391,{z1},59,43 -6,500,{z1},68,53"),
            ("hock","dog-shank-h"+code,"W","y",f"-109,167,{z3},24,19 -37,227,{z3},31,24 39,308,{z2},35,28"),
            ("heel","dog-metatarsus-h"+code,"W","y",f"-101,42,{z3},18,17 -111,173,{z3},22,19"),
            ("hind-paw","dog-paw-h"+code,"W","x",f"-129,26,{z3},26,21 -86,28,{z3},28,29 -39,17,{z3},17,20"),
            ("upper","dog-humerus-f"+code,"W","y",f"388,291,{z2},34,29 448,365,{z2},43,35 498,443,{z2},54,39"),
            ("foreleg","dog-forearm-f"+code,"W","y",f"397,115,{z2},20,17 384,237,{z2},24,21 391,305,{z2},33,26"),
            ("wrist","dog-metacarpus-f"+code,"W","y",f"407,40,{z2},18,15 397,124,{z2},20,17"),
            ("fore-paw","dog-paw-f"+code,"W","x",f"389,24,{z2},24,20 427,25,{z2},25,26 476,14,{z2},14,18")]:
            profile(k,id+"-"+code,bone,ink,axis,M[7],rows)
        if s!="500":
            stroke(k,"eye-"+code,"dog-head","K",M[8],f"696,674,{z1},8 711,675,{z1},5")
    if s in ("50","100"):
        stroke(k,"jacket-lapel","torso","W",M[2],"78,1401,81,9 113,1301,45,3")
    if s=="50":
        stroke(k,"pocket","torso","W",M[2],"101,1248,98,4 93,1244,131,3")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"84,1604,44,7 69,1610,64,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"12,1654,66,14 44,1590,70,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[2],"76,1354,105,10 88,1297,86,2")

def draw(a,s):
    figure(Kit("person-with-guide-dog",a,None),s)
def model(m,s):
    figure(Kit("person-with-guide-dog",None,m),s)