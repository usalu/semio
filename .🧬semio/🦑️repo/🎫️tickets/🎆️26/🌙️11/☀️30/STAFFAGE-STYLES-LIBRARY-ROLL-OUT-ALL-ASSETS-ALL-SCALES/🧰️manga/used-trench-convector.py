"""🖋️ An open trench case exposes a finned coil beside its rolled grille."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['coated-steel', 'galvanised-steel', 'anodised-aluminium', 'aluminium-fins', 'copper', 'brass', 'polypropylene', 'cement-screed', 'label-film', 'softwood']
NOTES=text(*["An open trench case exposes a finned coil beside its rolled grille.","Eine offene Bodenwanne zeigt den Lamellentauscher neben dem aufgerollten Rost."])
DECISIONS=bilingual_decisions([["Close-set fins, bleed and caps","Eng stehende Lamellen, Entlüfter und Kappen"],["Tube pair and rolled grille","Rohrpaar und Rollrost"],["Long trough with fin bank","Lange Wanne mit Lamellenblock"],["Convector separated from grille","Konvektor mit separatem Rost"]],["An open trench case exposes a finned coil beside its rolled grille.","Eine offene Bodenwanne zeigt den Lamellentauscher neben dem aufgerollten Rost."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bearer-190 bearers L y/12 9 235,0,140,45,310 235,80,140,45,310
all bearer-1730 bearers L y/12 9 1775,0,140,45,310 1775,80,140,45,310
all pan convector D y/12 0 1000,80,0,1000,130 1000,87,0,1000,130
all side-0 convector W y/12 0 1000,85,-127,1000,3 1000,190,-127,1000,3
all lip-0 convector L y/12 2 1000,186,-127,1000,7 1000,192,-127,1000,7
all side-254 convector W y/12 0 1000,85,127,1000,3 1000,190,127,1000,3
all lip-254 convector L y/12 2 1000,186,127,1000,7 1000,192,127,1000,7
all end-0 convector W y/12 0 2.5,84,0,2.5,129 2.5,190,0,2.5,129
all end-1995 convector W y/12 0 1997.5,84,0,2.5,129 1997.5,190,0,2.5,129
all tube-0 convector L x/2 4 86,119,-51,8,8 1930,119,-51,8,8
all tube-1 convector L x/2 4 86,151,-51,8,8 1930,151,-51,8,8
all fin-0 convector L y/12 3 142,96,-51,3,49 142,178,-51,3,49
50 fin-1 convector L y/12 3 186,96,-51,3,49 186,178,-51,3,49
50 fin-2 convector L y/12 3 230,96,-51,3,49 230,178,-51,3,49
all fin-3 convector L y/12 3 274,96,-51,3,49 274,178,-51,3,49
50 fin-4 convector L y/12 3 318,96,-51,3,49 318,178,-51,3,49
50 fin-5 convector L y/12 3 362,96,-51,3,49 362,178,-51,3,49
all fin-6 convector L y/12 3 406,96,-51,3,49 406,178,-51,3,49
50 fin-7 convector L y/12 3 450,96,-51,3,49 450,178,-51,3,49
50 fin-8 convector L y/12 3 494,96,-51,3,49 494,178,-51,3,49
all fin-9 convector L y/12 3 538,96,-51,3,49 538,178,-51,3,49
50 fin-10 convector L y/12 3 582,96,-51,3,49 582,178,-51,3,49
50 fin-11 convector L y/12 3 626,96,-51,3,49 626,178,-51,3,49
all fin-12 convector L y/12 3 670,96,-51,3,49 670,178,-51,3,49
50 fin-13 convector L y/12 3 714,96,-51,3,49 714,178,-51,3,49
50 fin-14 convector L y/12 3 758,96,-51,3,49 758,178,-51,3,49
all fin-15 convector L y/12 3 802,96,-51,3,49 802,178,-51,3,49
50 fin-16 convector L y/12 3 846,96,-51,3,49 846,178,-51,3,49
50 fin-17 convector L y/12 3 890,96,-51,3,49 890,178,-51,3,49
all fin-18 convector L y/12 3 934,96,-51,3,49 934,178,-51,3,49
50 fin-19 convector L y/12 3 978,96,-51,3,49 978,178,-51,3,49
50 fin-20 convector L y/12 3 1022,96,-51,3,49 1022,178,-51,3,49
all fin-21 convector L y/12 3 1066,96,-51,3,49 1066,178,-51,3,49
50 fin-22 convector L y/12 3 1110,96,-51,3,49 1110,178,-51,3,49
50 fin-23 convector L y/12 3 1154,96,-51,3,49 1154,178,-51,3,49
all fin-24 convector L y/12 3 1198,96,-51,3,49 1198,178,-51,3,49
50 fin-25 convector L y/12 3 1242,96,-51,3,49 1242,178,-51,3,49
50 fin-26 convector L y/12 3 1286,96,-51,3,49 1286,178,-51,3,49
all fin-27 convector L y/12 3 1330,96,-51,3,49 1330,178,-51,3,49
50 fin-28 convector L y/12 3 1374,96,-51,3,49 1374,178,-51,3,49
50 fin-29 convector L y/12 3 1418,96,-51,3,49 1418,178,-51,3,49
all fin-30 convector L y/12 3 1462,96,-51,3,49 1462,178,-51,3,49
50 fin-31 convector L y/12 3 1506,96,-51,3,49 1506,178,-51,3,49
50 fin-32 convector L y/12 3 1550,96,-51,3,49 1550,178,-51,3,49
all fin-33 convector L y/12 3 1594,96,-51,3,49 1594,178,-51,3,49
50 fin-34 convector L y/12 3 1638,96,-51,3,49 1638,178,-51,3,49
50 fin-35 convector L y/12 3 1682,96,-51,3,49 1682,178,-51,3,49
all fin-36 convector L y/12 3 1726,96,-51,3,49 1726,178,-51,3,49
50 fin-37 convector L y/12 3 1770,96,-51,3,49 1770,178,-51,3,49
50 fin-38 convector L y/12 3 1814,96,-51,3,49 1814,178,-51,3,49
all rolled-grille grille L x/2 2 175,198,337,116,111 425,198,337,116,111
100 roll-slat-0 grille D x/2 2 175,198,445,3,3 425,198,445,3,3
100 roll-slat-1 grille D x/2 2 175,244.368,435.663,3,3 425,244.368,435.663,3,3
100 roll-slat-2 grille D x/2 2 175,282.719,409.266,3,3 425,282.719,409.266,3,3
100 roll-slat-3 grille D x/2 2 175,306.42,370.374,3,3 425,306.42,370.374,3,3
100 roll-slat-4 grille D x/2 2 175,311.375,325.711,3,3 425,311.375,325.711,3,3
100 roll-slat-5 grille D x/2 2 175,296.727,283,3,3 425,296.727,283,3,3
100 roll-slat-6 grille D x/2 2 175,265.008,249.626,3,3 425,265.008,249.626,3,3
100 roll-slat-7 grille D x/2 2 175,221.702,231.36,3,3 425,221.702,231.36,3,3
100 roll-slat-8 grille D x/2 2 175,174.298,231.36,3,3 425,174.298,231.36,3,3
100 roll-slat-9 grille D x/2 2 175,130.992,249.626,3,3 425,130.992,249.626,3,3
100 roll-slat-10 grille D x/2 2 175,99.273,283,3,3 425,99.273,283,3,3
100 roll-slat-11 grille D x/2 2 175,84.625,325.711,3,3 425,84.625,325.711,3,3
100 roll-slat-12 grille D x/2 2 175,89.58,370.374,3,3 425,89.58,370.374,3,3
100 roll-slat-13 grille D x/2 2 175,113.281,409.266,3,3 425,113.281,409.266,3,3
100 roll-slat-14 grille D x/2 2 175,151.632,435.663,3,3 425,151.632,435.663,3,3
50 tail convector D x/2 5 1909,150,-51,9,9 1978,163,10,9,9
"""
def draw(a,s):
    plates(Kit("used-trench-convector",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-trench-convector",None,m),s,M,PLATES)
