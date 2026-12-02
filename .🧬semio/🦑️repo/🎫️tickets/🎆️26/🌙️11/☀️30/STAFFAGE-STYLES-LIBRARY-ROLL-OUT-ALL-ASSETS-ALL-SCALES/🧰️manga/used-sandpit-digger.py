"""🖋️ A seated digger with two levers reaches into a square larch sandbox beside a pail and spade."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['larch-weathered', 'larch-fresh', 'play-sand', 'steel-painted', 'steel-worn', 'steel-galvanised-weathered', 'hdpe-board', 'polypropylene-toy']
NOTES=text(*["A seated digger with two levers reaches into a square larch sandbox beside a pail and spade.","Ein Sitzbagger mit zwei Hebeln greift neben Eimer und Schaufel in einen quadratischen Lärchensandkasten."])
DECISIONS=bilingual_decisions([["Two timber courses, bucket teeth, pivots and toys.","Zwei Holzlagen, Schaufelzähne, Gelenke und Spielzeug."],["Twin levers, pail, spade and sand hollow.","Zwei Hebel, Eimer, Schaufel und Sandmulde."],["Bench frame, digger arm and scoop.","Sitzrahmen, Baggerarm und Löffel."],["Square sandpit and articulated arm.","Quadratischer Sandkasten und Gelenkarm."]],["A seated digger with two levers reaches into a square larch sandbox beside a pail and spade.","Ein Sitzbagger mit zwei Hebeln greift neben Eimer und Schaufel in einen quadratischen Lärchensandkasten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all north frame W y/12 0 0,0,-1940,2000,58 0,241,-1940,2000,58
all north-seat frame W y/12 1 0,242,-1940,2000,60 0,278,-1940,2000,60
50/100 north-seam frame K y/12 0 0,115,-1940,1996,60 0,120,-1940,1996,60
all south frame W y/12 0 0,0,1940,2000,58 0,241,1940,2000,58
all south-seat frame L y/12 0 0,242,1940,2000,60 0,278,1940,2000,60
50/100 south-seam frame K y/12 0 0,115,1940,1996,60 0,120,1940,1996,60
all west frame W y/12 0 -1940,0,0,58,1883 -1940,241,0,58,1883
all west-seat frame L y/12 0 -1940,242,0,60,1881 -1940,278,0,60,1881
50/100 west-seam frame K y/12 0 -1940,115,0,60,1884 -1940,120,0,60,1884
all east frame W y/12 0 1940,0,0,58,1883 1940,241,0,58,1883
all east-seat frame L y/12 0 1940,242,0,60,1881 1940,278,0,60,1881
50/100 east-seam frame K y/12 0 1940,115,0,60,1884 1940,120,0,60,1884
all sand sand W y/12 2 0,50,0,1883,1883 0,120,0,1883,1883
all pit sand L y/2 2 568,120,51,310,238 581,124,44,302,229
all sleeve sleeve K y/2 5 -550,8,0,92,92 -550,158,0,92,92
all post post W y/2 5 -550,0,0,45,45 -550,529,0,45,45
all turret turret K y/2 3 -550,468,0,91,91 -550,559,0,101,101
all beam beam W x/6 3 -970,543,0,32,32 -423,613,0,32,32
all seat beam K y/12 6 -910,544,0,145,141 -910,579,0,145,141
all backrest beam W y/8 6 -1030,570,0,14,137 -1075,758,0,16,127
all boom boom W x/5 3 -432,610,0,43,32 -44,826,24,44,30 111,827,46,46,30
all dipper dipper W y/5 3 370,264,46,30,29 264,511,46,39,26 107,829,46,46,31
all bucket bucket K x/6 4 326,270,46,41,97 391,211,46,76,108 432,164,46,57,102 553,163,46,13,105
50/100 tooth-32 bucket W x/2 4 493,172,-32,9,9 570,144,-32,9,9
50/100 tooth18 bucket W x/2 4 493,172,18,9,9 570,144,18,9,9
50/100 tooth77 bucket W x/2 4 493,172,77,9,9 570,144,77,9,9
50/100 tooth122 bucket W x/2 4 493,172,122,9,9 570,144,122,9,9
all boom-handle lever-boom W y/2 3 -630,597,100,9,9 -720,885,100,9,9
all boom-grip lever-boom K y/2 6 -703,844,100,12,12 -725,903,100,12,12
all dipper-handle lever-dipper W y/2 3 -630,597,-100,9,9 -720,885,-100,9,9
all dipper-grip lever-dipper K y/2 6 -703,844,-100,12,12 -725,903,-100,12,12
50/100/200 pinboom boom K z/2 5 -430,610,-43,16,16 -430,610,43,16,16
50/100/200 pindipper dipper K z/2 5 108,827,3,16,16 108,827,89,16,16
50/100/200 pinbucket bucket K z/2 5 370,265,3,16,16 370,265,89,16,16
all pail sand W y/2 7 903,121,-688,82,82 903,304,-688,113,113
50/100 pail-handle-780 sand K z/2 7 903,297,-780,6,6 903,377,-688,6,6
50/100 pail-handle-594 sand K z/2 7 903,377,-688,6,6 903,297,-594,6,6
all spade sand K z/2 7 1160,129,-812,9,9 1365,176,-516,9,9
all blade sand W z/5 7 1137,125,-868,42,8 1160,131,-809,64,10 1189,137,-765,41,9
"""
def draw(a,s):
    plates(Kit("used-sandpit-digger",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-sandpit-digger",None,m),s,M,PLATES)
