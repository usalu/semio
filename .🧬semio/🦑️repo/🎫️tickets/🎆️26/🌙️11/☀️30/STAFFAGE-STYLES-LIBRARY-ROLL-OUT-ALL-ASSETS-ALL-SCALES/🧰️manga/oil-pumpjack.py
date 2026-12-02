"""🖋️ A curved horsehead nods above the well beside the counterweighted crank."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete', 'painted-steel', 'cast-iron', 'motor-steel', 'chrome', 'rod-packing', 'produced-fluid']
NOTES=text(*["A curved horsehead nods above the well beside the counterweighted crank.","Ein gekrümmter Pferdekopf nickt über dem Bohrloch neben der Gegengewichtskurbel."])
DECISIONS=bilingual_decisions([["Bridle segments and polished rod","Seilabschnitte und polierte Stange"],["Crank, pitman and beam","Kurbel, Pleuel und Balken"],["Walking beam on paired A-frames","Balancier auf Doppelbock"],["Nodding head and well rod","Pferdekopf und Bohrgestänge"]],["A curved horsehead nods above the well beside the counterweighted crank.","Ein gekrümmter Pferdekopf nickt über dem Bohrloch neben der Gegengewichtskurbel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all slab base L y/12 0 2105,0,0,3795,1200 2105,290,0,3795,1200
all skid skid D y/12 1 2040,290,0,3640,854 2040,557,0,3640,854
all post-front-0 post W y/7 1 -1420,551,-630,95,95 0,4400,-182.7,95,95
all post-rear-0 post W y/7 1 1540,551,-630,95,95 0,4400,-182.7,95,95
all post-front-2 post W y/7 1 -1420,551,630,95,95 0,4400,182.7,95,95
all post-rear-2 post W y/7 1 1540,551,630,95,95 0,4400,182.7,95,95
all beam beam L x/8 1 -2770,4430,0,110,240 -680,4430,0,194,270 880,4430,0,166,260 2750,4400,0,113,196
all horsehead horsehead D y/5 1 -2960,3210,0,60,186 -3000,3990,0,194,220 -2870,4760,0,265,233 -2700,5220,0,245,209 -2690,5435,0,114,169
all reducer gearbox L y/5 2 2720,548,0,650,655 2720,1850,0,650,655
all crank crank D x/6 1 2700,1750,0,137,137 3480,2250,0,137,137
all weight crank D z/3 2 3400,2220,-190,407,323 3400,2220,190,407,323
all pitman pitman W y/2 1 3470,2240,0,65,65 2700,4400,0,65,65
all motor motor L x/2 3 4190,906,0,320,391 5290,906,0,320,391
all well-rod rod W y/2 4 -3000,-1300,0,27,27 -3000,3180,0,27,27
all wellhead base D y/3 5 -3000,20,0,166,166 -3000,440,0,115,115
all cable-0 bridle-1 K y/2 4 -3000,3180,-225,11,11 -3000,3504,-225,11,11
all cable-1 bridle-2 K y/2 4 -3000,3504,-225,11,11 -3000,3828,-225,11,11
all cable-2 bridle-3 K y/2 4 -3000,3828,-225,11,11 -3000,4152,-225,11,11
all cable-3 bridle-4 K y/2 4 -3000,4152,-225,11,11 -2999,4476,-225,11,11
all cable-4 bridle-5 K y/2 4 -2999,4476,-225,11,11 -2973,4798,-225,11,11
all cable-5 bridle-6 K y/2 4 -2973,4798,-225,11,11 -2913,5117,-225,11,11
all cable-6 bridle-7 K y/2 4 -2913,5117,-225,11,11 -2800,5410,-225,11,11
"""
def draw(a,s):
    plates(Kit("oil-pumpjack",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("oil-pumpjack",None,m),s,M,PLATES)
