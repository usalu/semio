"""🖋️ Alternating pale canopy gores fan above a black raincoat with a storm flap."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","cotton-clothing","leather-shoe","hair","rain-shell","umbrella-fabric","umbrella-metal","umbrella-handle"]
NOTES=text("Alternating pale canopy gores fan above a black raincoat with a storm flap.","Abwechselnd helle Schirmbahnen spannen sich über dem schwarzen Mantel mit Sturmpasse.")
DECISIONS=bilingual_decisions([['Coat button, storm seam and individually folded canopy.', 'Mantelknopf, Sturmpassennaht und einzeln gefaltete Schirmbahnen.'], ['The storm seam survives below the radiating gores.', 'Die Passennaht bleibt unter den strahlenförmigen Bahnen.'], ['One contrasting flap breaks up the raincoat.', 'Eine kontrastierende Passe gliedert den Mantel.'], ['Folded gores articulate above the dark coat.', 'Gegliederte Bahnen bewegen sich über dem dunklen Mantel.']],['Alternating pale canopy gores fan above a black raincoat with a storm flap.', 'Abwechselnd helle Schirmbahnen spannen sich über dem schwarzen Mantel mit Sturmpasse.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all skirt pelvis K y 4 -14,-298,0,124,170 -12,-217,0,120,168 -6,-21,0,113,143 0,107,0,111,138
50 shell torso K y 4 -8,-15,0,120,149 -8,158,0,107,137 -9,326,0,123,150 -10,452,0,118,160 -5,520,0,82,104
100 shell torso K y 4 -8,-14,0,121,150 -6,199,0,108,140 -10,399,0,122,158 -5,520,0,83,104
200 shell torso K y 4 -7,-13,0,122,150 -7,221,0,112,143 -9,415,0,123,158 -5,521,0,84,105
500 shell torso K y 4 -7,-12,0,123,151 -8,254,0,114,146 -9,430,0,123,158 -5,520,0,85,106
all hood torso K y 4 -54,448,0,76,92 -65,516,0,68,85 -45,553,0,52,70
all neck neck W y 0 -7,505,0,53,46 1,629,0,49,42
all face head W y 0 29,590,0,32,31 17,641,0,72,61 0,716,0,80,74 -9,759,0,71,66
all bangs head K y 3 -32,660,0,54,67 -24,715,0,76,78 -14,766,0,82,78 -17,801,0,33,38
all shoulder upper-arm-* K y 4 -3,159,205,51,48 -3,314,188,57,51 1,480,171,63,59
all sleeve forearm-* K y 4 0,-92,226,39,37 0,41,216,44,40 -1,183,204,52,48
all hand hand-* W y 0 7,-163,226,27,17 4,-121,225,39,25 0,-69,224,31,23
all trousers thigh-* L y 1 1,-434,88,54,49 -8,-210,88,66,61 -7,9,88,82,68
all trouser-leg shank-* L y 1 3,-851,88,42,37 -7,-591,88,50,45 1,-409,88,55,49
all boot foot-* K x 2 -61,-879,88,46,43 -9,-859,88,66,46 124,-894,88,31,45
all toe toe-* K x 2 114,-896,88,29,44 164,-895,88,30,44 211,-904,88,19,30
all shaft umbrella K y 6 0,-990,-199,5,5 0,-163,-199,5,5
all grip umbrella K y 7 0,-196,-199,12,12 0,-124,-199,13,12
"""
def figure(k,s):
    plates(k,s,M,BODY)
    stations={"50":[(2,1,1),(190,18,19),(405,39,41),(524,51,52),(558,2,2)],"100":[(2,1,1),(276,26,28),(525,50,53),(559,2,2)],"200":[(2,1,1),(526,50,54),(558,2,3)],"500":[(2,2,2),(526,49,55),(558,2,3)]}[s]
    for sector in ("front","front-l","l","back-l","back","back-r","r","front-r"):
        for fold in (1,2,3,4):
            bone=f"pleat-{sector}-{fold}"
            sections=[(u/1000,0,-v/1000,.0016,w/1000) for u,v,w in stations]
            k.limb(bone,bone,"white" if sector in ("front","back","l","r") else "tone-light",sections,e=7,z=(.04,.55,.99),material=M[5])
        bone="rib-"+sector
        k.cone(bone,bone,"black",(0,0,0),(.559,0,0),.005,.004,local=True,z=(.05,.56,1),material=M[6])
    if s!="500":
        stroke(k,"flap","torso","W",M[4],"82,455,96,7 55,430,135,2")
    if s in ("50","100"):
        stroke(k,"storm-seam","torso","W",M[4],"-109,430,80,5 -103,398,117,2")
    if s=="50":
        stroke(k,"button","torso","W",M[4],"111,318,9,6 113,319,11,4")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"72,705,37,8 50,716,59,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[3],"15,758,61,15 43,702,66,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","W",M[4],"62,463,111,8 68,431,101,2")

def draw(a,s):
    figure(Kit("person-with-umbrella",a,None),s)
def model(m,s):
    figure(Kit("person-with-umbrella",None,m),s)