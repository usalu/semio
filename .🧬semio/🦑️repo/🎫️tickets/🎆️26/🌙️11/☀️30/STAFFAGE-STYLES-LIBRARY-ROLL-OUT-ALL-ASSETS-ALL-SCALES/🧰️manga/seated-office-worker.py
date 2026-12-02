"""🖋️ A white shirt and rolled cuffs catch the light between a dark swivel chair and the open laptop."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-shirt","wool-blend","leather-shoe","laptop-aluminium","desk-board","steel-painted","fabric-upholstery","rubber"]
NOTES=text("A white shirt and rolled cuffs catch the light between a dark swivel chair and the open laptop.","Ein weißes Hemd mit aufgekrempelten Manschetten hebt sich zwischen dunklem Drehstuhl und aufgeklapptem Laptop ab.")
DECISIONS=bilingual_decisions([['Screen rule, keyboard and chest pocket.', 'Bildschirmzeile, Tastatur und Brusttasche.'], ['Keyboard and chest pocket separate hand and shirt.', 'Tastatur und Brusttasche gliedern Hand und Hemd.'], ['Dark keyboard against the light desk top.', 'Dunkle Tastatur vor der hellen Tischplatte.'], ['A single laptop deck, tilted display and five chair feet.', 'Eine Laptopbasis, geneigter Bildschirm und fünf Stuhlfüße.']],['A white shirt and rolled cuffs catch the light between a dark swivel chair and the open laptop.', 'Ein weißes Hemd mit aufgekrempelten Manschetten hebt sich zwischen dunklem Drehstuhl und aufgeklapptem Laptop ab.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K x 3 -63,523,0,85,130 31,527,0,94,144 123,528,0,77,133
all waist lumbar W y 2 -3,568,0,116,146 -8,679,0,115,143 8,872,0,111,137
50 shirt torso W y 2 0,773,0,111,143 8,874,0,116,144 15,989,0,129,151 23,1085,0,122,158 22,1156,0,76,92
100 shirt torso W y 2 1,773,0,112,143 11,922,0,122,148 21,1065,0,126,158 22,1157,0,76,93
200 shirt torso W y 2 1,774,0,113,144 15,984,0,129,152 21,1084,0,123,159 22,1157,0,77,94
500 shirt torso W y 2 1,775,0,114,144 16,999,0,129,153 21,1087,0,124,159 23,1157,0,78,95
all neck neck W y 0 23,1140,0,53,45 54,1284,0,48,42
all face head W y 0 96,1220,0,29,30 73,1281,0,66,60 61,1352,0,78,72 49,1402,0,65,58
all side-part head K y 1 17,1286,0,45,65 26,1340,0,67,74 42,1393,0,77,70 40,1425,0,27,32
all shirt-arm arm-* W y 2 59,754,176,49,44 56,918,176,58,51 58,1105,175,63,54
all rolled-cuff forearm-* W y 2 59,653,176,43,38 59,714,176,46,41 60,782,176,50,45
all forearm forearm-* W y 0 63,505,176,31,25 65,669,176,42,35
all palm hand-* W y 0 67,413,176,26,17 65,463,176,39,25 62,520,176,31,22
all slacks thigh-* K x 3 12,547,88,84,71 121,550,88,79,64 310,540,88,65,56 480,529,88,55,49
all trouser-leg shank-* K y 3 473,79,88,42,38 467,278,88,53,47 473,540,88,55,49
all shoe foot-* K x 4 407,46,88,46,43 462,66,88,66,47 608,32,88,32,46
all toe toe-* K x 4 596,30,88,30,43 651,30,88,30,43 693,19,88,17,30
all desk desk-top W y/32 6 680,696,0,399,599 680,720,0,399,599
all laptop laptop L y/16 5 554,720,0,114,177 554,735,0,115,178
all screen-frame screen K y/16 5 668,735,0,6,177 739,945,0,6,177
all screen-lit screen W y/16 5 667,750,0,2,163 729,930,0,2,163
all column chair-column K y 7 40,98,0,23,23 40,400,0,23,23
all sleeve chair-column-sleeve W y 7 40,94,0,33,33 40,244,0,32,32
all seat chair-seat K y/6 8 40,391,0,215,220 43,437,0,218,223
all back chair-backrest K y/5 8 -165,395,0,21,101 -165,608,0,26,177 -176,805,0,38,215 -187,995,0,37,220 -182,1017,0,28,187
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,x,z in (("fl",329,548),("fr",329,-548),("bl",1030,548),("br",1030,-548)):
        profile(k,"desk-post-"+tag,"desk-leg","W","y",M[7],f"{x},0,{z},19,20 {x},697,{z},19,20",exp=8)
    for tag,x,z in (("front",320,0),("side-a",127,266),("side-b",127,-266),("back-a",-187,165),("back-b",-187,-165)):
        stroke(k,"spoke-"+tag,"chair-arm-"+tag,"K",M[7],f"40,100,0,20 {x},49,{z},15",role="body")
        profile(k,"wheel-"+tag,"chair-castor-"+tag,"K","z",M[9],f"{x},25,{z-16},25,25 {x},25,{z+16},25,25",exp=2)
    if s!="500":
        profile(k,"keyboard","laptop","K","y",M[5],"566,737,0,62,136 566,739,0,62,136",exp=10)
    if s in ("50","100"):
        stroke(k,"pocket","torso","K",M[2],"122,1044,78,4 103,1037,115,3")
    if s=="50":
        stroke(k,"screen-rule","screen","K",M[5],"710,876,-102,3 710,876,48,3")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"128,1340,38,9 107,1352,60,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"64,1382,59,14 91,1333,68,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","L",M[2],"107,1076,109,14 112,1019,98,2")

def draw(a,s):
    figure(Kit("seated-office-worker",a,None),s)
def model(m,s):
    figure(Kit("seated-office-worker",None,m),s)