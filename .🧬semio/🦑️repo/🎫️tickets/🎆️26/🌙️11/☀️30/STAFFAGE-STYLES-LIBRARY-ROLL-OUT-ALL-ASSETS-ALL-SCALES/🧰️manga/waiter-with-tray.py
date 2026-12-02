"""🖋️ Three glasses rise from the round tray above the waiter's white sleeves, black waistcoat and long apron."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-shirt","waistcoat-wool","trouser-wool","apron-cotton","leather-shoe","tray-polymer","glass"]
NOTES=text(*["Three glasses rise from the round tray above the waiter's white sleeves, black waistcoat and long apron.","Drei Gläser stehen auf dem runden Tablett über weißen Ärmeln, schwarzer Weste und langer Schürze."])
DECISIONS=bilingual_decisions([["Wine fill, waistcoat button and one apron fold.","Weinfüllung, Westenknopf und Schürzenfalte."],["Wine and apron fold separate the dark masses.","Wein und Schürzenfalte gliedern die dunklen Formen."],["Black wine level in the stemmed glass.","Schwarzer Weinstand im Stielglas."],["Three distinct glass profiles balance on the tray.","Drei verschiedene Glasprofile stehen auf dem Tablett."]],["Three glasses rise from the round tray above the waiter's white sleeves, black waistcoat and long apron.","Drei Gläser stehen auf dem runden Tablett über weißen Ärmeln, schwarzer Weste und langer Schürze."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hip pelvis K y 4 -8,840,0,108,140 -8,946,0,118,146 -9,1057,0,106,139
all apron pelvis K y 5 35,473,0,69,127 33,543,0,77,137 26,764,0,85,142 21,944,0,95,141
all waist lumbar K y 3 -32,926,0,121,145 -39,1057,0,118,141 -32,1254,0,113,138
50 waistcoat torso K y 3 -30,1152,0,113,139 -29,1262,0,117,144 -17,1372,0,127,151 -14,1460,0,110,153 -19,1533,0,65,84
100 waistcoat torso K y 3 -31,1153,0,114,140 -24,1326,0,122,147 -15,1464,0,111,153 -19,1533,0,65,85
200 waistcoat torso K y 3 -31,1154,0,115,141 -18,1410,0,126,152 -19,1534,0,66,86
500 waistcoat torso K y 3 -31,1155,0,116,141 -17,1423,0,126,153 -19,1534,0,67,87
all bib torso W y 2 99,1324,0,4,9 94,1396,0,7,30 67,1467,0,7,46 34,1522,0,5,39
all throat neck W y 0 -19,1507,0,50,43 11,1648,0,46,41
all cheek head W y 0 52,1588,0,29,30 34,1641,0,66,58 22,1721,0,79,71 10,1771,0,65,61
all crop head K y 1 -23,1649,0,49,61 -15,1714,0,67,74 0,1773,0,75,68 -4,1809,0,28,34
all shirt-arm arm-* W y 2 -3,1131,161,49,44 -6,1293,161,57,51 -2,1468,161,62,54
all shirt-wrist forearm-* W y 2 -1,876,161,36,32 1,1009,161,44,39 -2,1153,161,50,44
all palm hand-* W y 0 7,734,161,23,15 5,809,161,36,23 1,891,161,29,21
all trousers thigh-* K y 4 2,502,90,54,48 -6,728,90,68,60 -8,961,90,81,69
all calves shank-* K y 4 2,82,90,41,37 -8,321,90,53,47 1,529,90,55,49
all shoe foot-* K x 6 -65,46,90,46,43 -5,61,90,61,46 153,31,90,31,44
all toe toe-* K x 6 142,28,90,28,43 188,30,90,30,44 222,19,90,17,28
"""
def figure(k,s):
    plates(k,s,M,BODY)
    k.limb("tray","tray","black",[(0,0,0,.172,.172),(.01,0,0,.18,.18),(.017,0,0,.179,.179)],e=2,z=(.47,.69,1.57),material=M[7])
    glasses=[
        ("water-tumbler",[(0,0,0,.029,.029),(.009,0,0,.03,.03),(.098,0,0,.037,.037)]),
        ("beer-glass",[(0,0,0,.028,.028),(.014,0,0,.031,.031),(.093,0,0,.033,.033),(.184,0,0,.041,.041)]),
        ("wine-glass",[(0,0,0,.032,.032),(.005,0,0,.032,.032),(.011,0,0,.004,.004),(.091,0,0,.004,.004),(.105,0,0,.028,.028),(.14,0,0,.041,.041),(.197,0,0,.032,.032)])]
    for id,rows in glasses:
        k.limb(id,id,"white",rows,e=2,z=(.48,.69,1.6),material=M[8])
    if s!="500":
        k.limb("wine","wine-glass","black",[(.108,0,0,.027,.027),(.134,0,0,.04,.04),(.149,0,0,.04,.04)],e=2,z=(.49,.7,1.61),material=M[8])
    for tag,sg in (("l",1),("r",-1)):
        stroke(k,"spike"+tag,"head","K",M[1],"25,1763,56,14 56,1704,63,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1709,37,8 73,1720,59,2",sg)
    if s in ("50","100"):
        stroke(k,"apron-crease","pelvis","W",M[5],"94,802,63,6 94,600,92,2")
    if s=="50":
        stroke(k,"button","torso","W",M[3],"101,1270,5,6 102,1268,6,4")
def draw(a,s):
    figure(Kit("waiter-with-tray",a,None),s)
def model(m,s):
    figure(Kit("waiter-with-tray",None,m),s)