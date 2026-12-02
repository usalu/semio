"""🖋️ A tilted black beret and long light coat sit above the walker's black seat and shopping bag."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin-aged","hair-white","loden-wool","wool-beret","wool-trouser","leather-shoe","alu-red-paint","nylon-seat","rubber-grip","pu-tyre","cotton-tote"]
NOTES=text("A tilted black beret and long light coat sit above the walker's black seat and shopping bag.","Das schräg sitzende schwarze Barett und der helle Mantel stehen über Sitz und Einkaufstasche des Rollators.")
DECISIONS=bilingual_decisions([['Bag seam, brake levers and coat lapels.', 'Taschennaht, Bremsgriffe und Mantelrevers.'], ['Brake levers and lapels define walker and coat.', 'Bremsgriffe und Revers gliedern Rollator und Mantel.'], ['Handles, levers and seat remain on the walker.', 'Am Rollator bleiben Griffe, Hebel und Sitz.'], ['Four dark wheels, a solid seat and white coat.', 'Vier dunkle Räder, geschlossener Sitz und weißer Mantel.']],["A tilted black beret and long light coat sit above the walker's black seat and shopping bag.", 'Das schräg sitzende schwarze Barett und der helle Mantel stehen über Sitz und Einkaufstasche des Rollators.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all skirt pelvis L y 2 -12,631,0,131,164 -13,721,0,127,162 -12,852,0,116,146 -12,961,0,118,147
50 coat torso L y 2 -12,840,0,117,148 -16,1015,0,121,144 -25,1159,0,124,145 -32,1242,0,116,154 -24,1317,0,83,115 -19,1351,0,54,76
100 coat torso L y 2 -13,841,0,119,150 -20,1084,0,121,145 -32,1245,0,116,154 -23,1321,0,82,112 -19,1351,0,55,77
200 coat torso L y 2 -13,842,0,119,150 -25,1135,0,125,146 -30,1250,0,117,154 -19,1351,0,55,79
500 coat torso W y 2 -14,842,0,119,150 -24,1144,0,125,147 -30,1252,0,118,154 -19,1352,0,56,80
all collar torso K y 2 -17,1286,0,78,83 -20,1338,0,66,74
all neck neck W y 0 -7,1300,0,46,43 14,1427,0,48,40
all jaw head W y 0 42,1358,0,25,28 29,1398,0,61,55 10,1465,0,75,68 0,1521,0,67,61
all curls head W y 1 -37,1406,0,43,59 -35,1468,0,58,77 -12,1541,0,76,71
all beret head K y 3 -8,1513,0,80,74 -8,1543,-8,95,85 -19,1570,-18,98,93 -27,1602,-26,32,49
all coat-arm arm-* L y 2 -3,1001,157,48,42 -8,1176,157,55,48 -10,1306,154,58,50
all coat-wrist forearm-* L y 2 0,780,157,37,35 -1,902,157,43,40 -3,1021,157,50,45
all knuckles hand-* W y 0 7,690,157,25,16 5,724,157,38,25 0,789,157,30,22
all wool thigh-* K y 4 0,448,85,54,48 -9,699,85,71,62 -9,859,85,78,68
all calf shank-* K y 4 -1,64,85,43,39 -9,282,85,53,48 0,475,85,53,46
all shoe foot-* K x 5 -59,42,85,42,41 -12,52,85,52,45 127,28,85,28,44
all toe toe-* K x 5 117,29,85,29,43 162,29,85,29,42 201,20,85,17,30
all seat frame K y/8 7 487,498,0,132,215 487,519,0,131,217
all bag frame L y/5 10 576,218,0,71,153 575,257,0,77,157 557,450,0,90,183 556,465,0,87,180
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,sign in (("l",1),("r",-1)):
        for id,ink,slot,line in [
            ("front-tube","K",6,"717,101,255,15 382,796,246,15"),
            ("back-tube","K",6,"194,104,248,14 533,479,245,16"),
            ("side-rail","W",6,"321,498,245,12 626,497,245,13"),
            ("grip","K",8,"284,803,247,20 402,799,247,19")]:
            stroke(k,id+tag,"frame",ink,M[slot],line,sign,"body")
        for bone,x in (("wheel-rear",190),("wheel-front",710)):
            profile(k,bone+tag,bone,"K","z",M[9],f"{x},100,263,96,98 {x},100,285,101,100 {x},100,301,96,97",sign,exp=2)
            profile(k,bone+"-hub"+tag,bone,"W","z",M[6],f"{x},100,299,65,66 {x},100,303,64,65",sign,exp=2)
        if s!="500":
            stroke(k,"brake"+tag,"frame","K",M[8],"298,767,247,5 369,753,247,6",sign)
        if s in ("50","100"):
            stroke(k,"lapel"+tag,"torso","K",M[2],"57,1325,71,7 83,1227,53,2",sign)
    stroke(k,"crossbar","frame","K",M[6],"660,326,-237,12 660,326,237,12",role="body")
    if s=="50":
        stroke(k,"bag-seam","frame","K",M[10],"639,430,97,5 641,284,83,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"76,1455,31,8 54,1463,56,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"-25,1511,58,8 -33,1475,67,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","K",M[2],"56,1292,98,10 62,1246,85,2")

def draw(a,s):
    figure(Kit("person-with-rollator",a,None),s)
def model(m,s):
    figure(Kit("person-with-rollator",None,m),s)