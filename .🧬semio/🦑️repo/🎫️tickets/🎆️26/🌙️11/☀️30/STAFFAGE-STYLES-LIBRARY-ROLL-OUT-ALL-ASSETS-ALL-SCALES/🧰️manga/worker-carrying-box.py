"""🖋️ Gloved hands hold a taped carton below a white safety helmet and the two stripes of a dark vest."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-clothing","leather-shoe","glove","hi-vis-polyester","retroreflective","hdpe-shell","cardboard"]
NOTES=text(*["Gloved hands hold a taped carton below a white safety helmet and the two stripes of a dark vest.","Behandschuhte Hände halten einen verklebten Karton unter weißem Schutzhelm und den zwei Streifen der dunklen Weste."])
DECISIONS=bilingual_decisions([["Shipping label, hand holes, tape and helmet edge.","Versandetikett, Grifföffnungen, Klebeband und Helmrand."],["Label and two black handle recesses.","Etikett und zwei schwarze Griffmulden."],["The tape crosses the white carton top.","Das Band kreuzt die helle Kartonoberseite."],["One bright carton and the dark vest silhouette.","Ein heller Karton und das dunkle Westenprofil."]],["Gloved hands hold a taped carton below a white safety helmet and the two stripes of a dark vest.","Behandschuhte Hände halten einen verklebten Karton unter weißem Schutzhelm und den zwei Streifen der dunklen Weste."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 2 -7,-108,0,111,144 -8,-9,0,122,151 -8,104,0,109,141
50 vest torso K y 5 -34,-20,0,124,151 -43,105,0,119,145 -39,287,0,115,140 -33,422,0,123,155 -27,513,0,112,159 -31,577,0,70,91
100 vest torso K y 5 -34,-20,0,125,151 -42,205,0,117,143 -32,431,0,124,156 -27,514,0,113,159 -31,577,0,71,91
200 vest torso K y 5 -34,-19,0,125,152 -40,259,0,117,142 -29,473,0,122,158 -31,578,0,72,92
500 vest torso K y 5 -34,-18,0,126,152 -40,270,0,118,143 -29,484,0,122,159 -31,578,0,73,93
all band torso W y 6 -40,140,0,121,147 -40,174,0,120,146
all neck neck W y 0 -29,549,0,52,46 -16,701,0,48,42
all face head W y 0 25,641,0,30,31 9,697,0,67,61 -7,766,0,80,73 -13,821,0,68,64
all crop head K y 1 -48,696,0,46,61 -44,763,0,64,76 -23,817,0,71,68
all shell head W y 7 -20,785,0,96,88 -22,828,0,95,88 -25,856,0,79,71 -28,878,0,34,41
all brim head K x 7 -110,796,0,7,48 4,794,0,9,94 112,783,0,6,47
all sleeve upper-arm-* W y 2 -12,360,180,51,48 -13,447,180,56,51 -10,518,180,63,59
all arm upper-arm-* W y 0 -11,190,180,45,38 -13,373,180,49,42
all forearm forearm-* W y 0 -8,-79,180,31,26 -8,70,180,45,37 -11,210,180,46,40
all glove hand-* K y 4 -5,-218,180,20,16 -6,-151,180,40,27 -9,-67,180,34,25
all workwear thigh-* K y 2 2,-434,89,58,51 -7,-213,89,72,64 -8,10,89,84,71
all calves shank-* K y 2 2,-855,89,44,40 -7,-641,89,57,51 1,-408,89,58,51
all boot foot-* K x 3 -65,-892,89,49,44 -6,-867,89,74,47 128,-908,89,33,45
all toe toe-* K x 3 117,-910,89,31,44 176,-908,89,33,46 220,-921,89,18,31
all carton box-r W y/32 8 -10,-382,37,149,199 -10,-86,37,149,199
all tape box-r L y/24 8 -10,-87,37,24,199 -10,-83,37,24,199
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,z in (("l",237),("r",-163)):
        profile(k,"hand-hole"+tag,"box-r","K","z",M[8],f"-10,-153,{z-1},53,14 -10,-153,{z+1},53,14",exp=4)
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"stripe"+tag,"torso","W",M[6],"39,509,109,16 66,350,88,11",sg,role="body")
        stroke(k,"side-lock"+tag,"head","K",M[1],"-31,786,64,12 -45,734,70,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"65,752,38,8 44,765,60,2",sg)
    if s in ("50","100"):
        profile(k,"label","box-r","W","z",M[8],"63,-268,237,36,23 63,-268,239,36,23",exp=12)
    if s=="50":
        stroke(k,"label-print","box-r","K",M[8],"41,-264,240,2 74,-264,240,2")
def draw(a,s):
    figure(Kit("worker-carrying-box",a,None),s)
def model(m,s):
    figure(Kit("worker-carrying-box",None,m),s)