"""🖋️ The white waisted guitar has an ink sound hole, a long dark fingerboard and a four-legged stool."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","flannel","denim","leather","spruce","rosewood","pine","steel"]
NOTES=text("The white waisted guitar has an ink sound hole, a long dark fingerboard and a four-legged stool.","Die weiße Gitarre mit schmaler Taille trägt ein schwarzes Schallloch und ein langes dunkles Griffbrett. Der Musiker sitzt auf einem vierbeinigen Hocker.")
DECISIONS=bilingual_decisions([['Spruce highlight, frets and a bright string.', 'Fichtenholzlicht, Bünde und helle Saite.'], ['Four fret bars remain above the sound hole.', 'Vier Bundstäbe bleiben über dem Schallloch.'], ['A single string picks out the fingerboard.', 'Eine Saite zeichnet das Griffbrett nach.'], ['The guitar waist, black sound hole and long neck carry the instrument.', 'Gitarrentaille, schwarzes Schallloch und langer Hals prägen das Instrument.']],['The white waisted guitar has an ink sound hole, a long dark fingerboard and a four-legged stool.', 'Die weiße Gitarre mit schmaler Taille trägt ein schwarzes Schallloch und ein langes dunkles Griffbrett. Der Musiker sitzt auf einem vierbeinigen Hocker.'],['Fine surface grain and individual stitches.', 'Feine Oberflächenkörnung und einzelne Stiche.'])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis K y 3 -8,599,0,110,142 -8,702,0,117,148 -5,804,0,105,141
50 shirt torso L y 2 -12,684,0,123,149 -8,793,0,115,142 -5,1000,0,112,141 1,1140,0,128,154 -2,1215,0,112,157 -2,1269,0,71,88
100 shirt torso L y 2 -12,685,0,124,150 -7,909,0,114,142 1,1148,0,129,155 -2,1218,0,112,157 -2,1269,0,72,88
200 shirt torso W y 2 -12,685,0,124,150 -6,957,0,116,143 1,1175,0,129,156 -2,1270,0,73,89
500 shirt torso W y 2 -12,686,0,125,151 -5,975,0,116,144 1,1183,0,129,157 -2,1270,0,74,90
all neck neck W y 0 0,1241,0,51,46 4,1368,0,48,42
all chin head W y 0 38,1313,0,29,30 23,1371,0,66,61 7,1448,0,80,74 0,1490,0,69,64
all hair head K y 1 -39,1374,0,46,61 -28,1431,0,66,76 -13,1491,0,79,73 -18,1534,0,28,34
all sleeve upper-arm-* L y 2 -3,897,178,51,47 -5,1062,178,58,51 -2,1227,177,64,56
all cuff forearm-* L y 2 0,755,178,39,35 -1,851,178,47,41 -2,913,178,50,45
all forearm forearm-* W y 0 0,638,178,32,25 2,765,178,40,34
all palm hand-* W y 0 6,552,178,26,17 4,598,178,37,25 0,654,178,30,22
all jeans thigh-* K y 3 2,257,90,54,49 -5,488,90,69,61 -10,713,90,83,70
all denim shank-* K y 3 2,-172,90,42,37 -7,49,90,53,48 1,282,90,55,49
all boot foot-* W x 4 -62,-201,90,44,41 -6,-183,90,62,46 125,-216,90,29,45
all toe toe-* W x 4 116,-216,90,29,42 168,-216,90,29,43 214,-225,90,18,30
all stool-seat stool W y/2 7 0,572,0,172,171 0,607,0,177,176
all guitar-body guitar W y/2 5 245,442,-250,45,95 248,482,-250,52,157 248,565,-250,56,196 247,638,-250,55,188 247,708,-250,52,141 248,759,-250,50,119 248,828,-250,50,145 248,885,-250,48,139 247,935,-250,42,69
all fingerboard guitar K y/8 6 292,775,-250,12,30 288,1041,-250,13,28 279,1313,-250,13,23
all headstock guitar W y/6 6 279,1304,-250,12,25 275,1340,-250,14,39 265,1459,-250,12,33 264,1470,-250,10,26
all sound-hole guitar K x/2 6 298,758,-250,48,47 306,758,-250,47,46
all bridge guitar K y/7 6 301,579,-250,5,72 302,598,-250,5,72
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,x,z in (("fl",190,190),("fr",190,-190),("bl",-190,190),("br",-190,-190)):
        stroke(k,"leg-"+tag,"stool","K",M[7],f"{x},11,{z},13 {x*.57},581,{z*.57},16",role="body")
    for tag,sign in (("l",1),("r",-1)):
        stroke(k,"rung-"+tag,"stool","W",M[7],f"-160,218,{sign*158},11 160,218,{sign*158},11",role="body")
    stroke(k,"front-rung","stool","W",M[7],"162,216,-158,11 162,216,158,11",role="body")
    if s!="500":
        stroke(k,"strings","guitar","W",M[8],"307,591,-250,3 294,1323,-250,2")
    if s in ("50","100"):
        for i,y in enumerate((1011,1091,1181,1268)):
            stroke(k,"fret-"+str(i),"guitar","W",M[8],f"301,{y},-274,2 301,{y},-227,2")
    if s=="50":
        stroke(k,"soundboard-highlight","guitar","L",M[5],"292,503,-350,4 300,552,-376,2")
    for tag,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"eye-ink-"+tag,"head","K",M[0],"79,1430,38,9 57,1441,62,2",sg)
        stroke(k,"hair-point-"+tag,"head","K",M[1],"17,1480,61,15 47,1432,67,1",sg)
    if s in ("50","100"):
        stroke(k,"garment-shadow","torso","K",M[2],"83,1170,108,13 91,1122,96,2")

def draw(a,s):
    figure(Kit("seated-guitarist",a,None),s)
def model(m,s):
    figure(Kit("seated-guitarist",None,m),s)