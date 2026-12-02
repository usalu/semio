"""🖋️ An orchestral bass lies in its open padded cover beside a four-legged stool."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['varnished-spruce', 'varnished-maple', 'worn-maple', 'bridge-maple', 'ebony', 'string-steel', 'steel', 'brass', 'rubber', 'fhole-shadow', 'padded-nylon', 'webbing', 'chrome-steel', 'black-plastic', 'plywood', 'worn-vinyl']
NOTES=text(*["An orchestral bass lies in its open padded cover beside a four-legged stool.","Ein Orchesterbass liegt neben einem vierbeinigen Hocker im offenen Futteral."])
DECISIONS=bilingual_decisions([["Four strings cross a maple bridge above paired sound holes.","Vier Saiten kreuzen den Ahornsteg über zwei Schalllöchern."],["Paired strings and cutaway waist.","Saitenpaare und eingezogene Taille."],["Two strings and the covered neck.","Zwei Saiten und gepolsterter Hals."],["Bass outline, stool and open flap.","Basskontur, Hocker und offener Deckel."]],["An orchestral bass lies in its open padded cover beside a four-legged stool.","Ein Orchesterbass liegt neben einem vierbeinigen Hocker im offenen Futteral."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all ribs bass W x/2 1 0,402,0,85,70 85,390,0,226,98 263,366,0,335,101 430,343,0,281,99 520,330,0,178,98 652,311,0,185,96 753,298,0,247,90 875,281,0,254,87 980,266,0,203,81 1090,250,0,75,68
all back-pad cover L x/2 10 0,402,93,93,28 85,390,93,234,28 263,366,93,343,28 430,343,93,289,28 520,330,93,186,28 652,311,93,193,28 753,298,93,255,28 875,281,93,262,28 980,266,93,211,28 1090,250,93,83,28
all flap cover-flap W x/3 10 2,22,-691,17,280 274,22,-691,20,366 548,22,-691,19,220 865,22,-691,19,317 1095,22,-691,18,182 1530,18,-691,14,112 1830,16,-691,14,96
all neck bass W x/3 2 958,271,-88,68,29 1150,244,-110,45,24 1518,192,-158,32,22 1673,171,-132,34,32
all scroll bass W x/2 1 1630,176,-132,33,32 1710,165,-133,55,43 1774,158,-128,44,43 1800,153,-129,26,32
all fingerboard bass K x/4 4 766,300,-145,63,12 1171,240,-172,43,9 1517,192,-178,31,9
all tailpiece bass K x/4 4 48,396,-110,18,6 272,365,-182,54,10 312,357,-189,41,9
all bridge bass W z/4 3 477,336,-281,16,76 477,336,-246,21,79 477,336,-108,19,99
50 string0 bass K x/2 5 292,322.5,-190,2,2 477,295.5,-282,2,2 1518,170.13,-178,2,2
50 string1 bass K x/2 5 292,349.5,-190,2,2 477,322.5,-282,2,2 1518,184.71,-178,2,2
50 string2 bass K x/2 5 292,376.5,-190,2,2 477,349.5,-282,2,2 1518,199.29,-178,2,2
50 string3 bass K x/2 5 292,403.5,-190,2,2 477,376.5,-282,2,2 1518,213.87,-178,2,2
100 string0 bass K x/2 5 292,322.5,-190,2,2 477,295.5,-282,2,2 1518,170.13,-178,2,2
100 string1 bass K x/2 5 292,363,-190,2,2 477,336,-282,2,2 1518,192,-178,2,2
100 string2 bass K x/2 5 292,403.5,-190,2,2 477,376.5,-282,2,2 1518,213.87,-178,2,2
200 string0 bass K x/2 5 292,322.5,-190,2,2 477,295.5,-282,2,2 1518,170.13,-178,2,2
200 string1 bass K x/2 5 292,403.5,-190,2,2 477,376.5,-282,2,2 1518,213.87,-178,2,2
500 string0 bass K x/2 5 292,363,-190,2,2 477,336,-282,2,2 1518,192,-178,2,2
50/100 sound-hole-1 bass K x/2 9 377,222,-98,8,7 428,195,-99,13,7 476,200,-101,7,5 531,209,-98,12,6
50/100 sound-hole1 bass K x/2 9 377,474,-98,8,7 428,487,-99,13,7 476,472,-101,7,5 531,447,-98,12,6
all pin endpin K x/2 6 -68,411,0,9,9 380,351,0,9,9
all wheel-38 wheel K z/2 8 -38,407,-52,62,62 -38,407,-24,62,62
all wheel38 wheel K z/2 8 -38,407,24,62,62 -38,407,52,62,62
all stool-top stool-seat K y/2 15 -1150,681,0,186,186 -1150,725,0,192,192 -1150,745,0,178,178
all stem stool W y/2 12 -1150,183,0,27,27 -1150,699,0,27,27
all foot-185-minus-185 stool W y/2 12 -1335,0,-185,16,16 -1150,264,0,16,16
all foot-185-plus-185 stool W y/2 12 -1335,0,185,16,16 -1150,264,0,16,16
all foot185-minus-185 stool W y/2 12 -965,0,-185,16,16 -1150,264,0,16,16
all foot185-plus-185 stool W y/2 12 -965,0,185,16,16 -1150,264,0,16,16
all neck-sleeve cover L x/2 10 990,263,85,75,30 1540,190,42,61,24 1815,150,22,58,22 1852,145,21,34,17
"""
def draw(a,s):
    plates(Kit("used-double-bass",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-double-bass",None,m),s,M,PLATES)
