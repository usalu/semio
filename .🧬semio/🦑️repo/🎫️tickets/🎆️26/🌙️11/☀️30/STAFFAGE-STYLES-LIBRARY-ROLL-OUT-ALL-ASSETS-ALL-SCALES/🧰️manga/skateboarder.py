"""🖋️ Loose white twill and a dark hoodie balance over the kicked maple deck."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","knit","fleece-cotton","twill","skate-shoe","maple","grip-tape","aluminium","polyurethane","hair"]
NOTES=text(*["Loose white twill and a dark hoodie balance over the kicked maple deck.","Weite weiße Twillhosen und ein dunkler Kapuzenpulli balancieren über dem aufgebogenen Ahorndeck."])
DECISIONS=bilingual_decisions([["Beanie cuff, hood highlight and deck tape.","Mützenrand, Kapuzenlicht und Griptape."],["A pale mark separates cap and fringe.","Ein heller Strich trennt Mütze und Pony."],["Eye wedge and cap stay above the black hoodie.","Augenkeil und Mütze bleiben über dem dunklen Pulli."],["Deck ends and four rolling wheels preserve the ollie.","Deckenden und vier Rollen erhalten den Ollie."]],["Loose white twill and a dark hoodie balance over the kicked maple deck.","Weite weiße Twillhosen und ein dunkler Kapuzenpulli balancieren über dem aufgebogenen Ahorndeck."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis W y 3 -8,573,0,119,150 -12,680,0,127,154 -15,784,0,113,144
50 fleece torso K y 2 -6,681,0,130,148 -18,801,0,126,150 -20,961,0,117,143 -15,1123,0,135,157 -12,1223,0,121,161 -12,1276,0,75,92
100 fleece torso K y 2 -7,682,0,129,148 -20,902,0,120,146 -16,1124,0,135,158 -12,1225,0,121,162 -12,1277,0,75,93
200 fleece torso K y 2 -8,683,0,130,148 -20,945,0,123,147 -15,1176,0,134,160 -12,1278,0,76,94
500 fleece torso K y 2 -8,683,0,131,149 -20,964,0,124,148 -15,1182,0,134,161 -12,1278,0,77,95
all hood hood-yoke K y 2 -119,1172,0,65,82 -118,1232,0,73,95 -85,1294,0,54,76
all collar neck W y 0 -49,1263,0,54,47 -22,1392,0,48,42
all face head W y 0 15,1334,0,28,30 -3,1379,0,68,61 -22,1453,0,82,75 -26,1498,0,66,61
all beanie head K y 1 -31,1435,0,83,79 -35,1484,0,94,83 -45,1532,0,68,64 -49,1556,0,28,32
all sleeve upper-arm-* K y 2 -1,869,178,53,48 -7,1038,178,64,56 -3,1218,178,67,62
all cuff forearm-* K y 2 0,625,178,38,33 1,754,178,46,41 -2,893,178,54,47
all palm hand-* W y 0 5,518,178,26,17 4,566,178,39,26 0,631,178,31,23
all trousers thigh-* W y 3 2,245,87,62,54 -5,478,87,79,71 -6,703,87,92,76
all twill shank-* W y 3 1,-181,87,54,49 -8,42,87,68,56 2,280,87,64,55
all skate-shoe foot-* K x 4 -78,-211,87,43,47 -7,-200,87,54,52 140,-220,87,34,50
all toe toe-* K x 4 120,-222,87,32,49 183,-222,87,32,50 229,-232,87,19,32
all maple board W x/6 5 -404,132,0,7,48 -359,112,0,7,86 -257,84,0,7,99 252,84,0,7,100 356,112,0,7,86 407,132,0,7,45
all tape board K x/6 6 -399,138,0,3,44 -258,91,0,3,98 251,91,0,3,99 402,138,0,3,44
"""
def figure(k,s):
    plates(k,s,M,BODY)
    for tag,x in (("f",205),("r",-205)):
        stroke(k,"truck-"+tag,"board","K",M[7],f"{x},45,-77,9 {x},45,77,9",role="body")
        for side,sg in (("l",1),("r",-1)):
            profile(k,"wheel-"+tag+side,"wheel-"+tag,"W","z",M[8],f"{x},27,70,26,27 {x},27,101,26,27",sg,exp=2)
    for t,sg in (("l",1),("r",-1)):
        stroke(k,"fringe"+t,"head","K",M[9],"12,1459,57,12 32,1423,65,1",sg)
        if s!="500":
            stroke(k,"eye"+t,"head","K",M[0],"53,1436,38,8 33,1447,60,2",sg)
    if s in ("50","100"):
        stroke(k,"beanie-fold","head","W",M[1],"28,1471,62,6 -23,1464,81,3")
    if s=="50":
        stroke(k,"hood-light","hood-yoke","W",M[2],"-157,1253,61,6 -135,1269,69,2")
def draw(a,s):
    figure(Kit("skateboarder",a,None),s)
def model(m,s):
    figure(Kit("skateboarder",None,m),s)
