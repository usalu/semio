"""🖋️ Long black pipe stock rests on three cantilever columns."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['black-steel', 'rack-steel', 'malleable-iron', 'strap-steel']
NOTES=text(*["Long black pipe stock rests on three cantilever columns.","Lange schwarze Rohrware liegt auf drei Kragarmständern."])
DECISIONS=bilingual_decisions([["Sockets, strap bands and open ends","Muffen, Bandstahl und offene Enden"],["Separate stock sizes and upper row","Getrennte Rohrgrößen und obere Lage"],["Lower bundle and upper tubes","Bündel unten und Rohre oben"],["Three rack columns beneath long stock","Drei Ständer unter langen Rohren"]],["Long black pipe stock rests on three cantilever columns.","Lange schwarze Rohrware liegt auf drei Kragarmständern."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot-0 rack D y/12 1 490,0,-2380,610,90 490,75,-2380,610,90
all post-0 rack W y/12 1 -0.5,75,-2380,80.5,57 -0.5,1610,-2380,80.5,57
all arm-00 rack L y/12 1 520,447,-2380,500,45 520,520,-2380,500,45
all arm-01 rack L y/12 1 520,1140,-2380,500,45 520,1213,-2380,500,45
all foot-1 rack D y/12 1 490,0,0,610,90 490,75,0,610,90
all post-1 rack W y/12 1 -0.5,75,0,80.5,57 -0.5,1610,0,80.5,57
all arm-10 rack L y/12 1 520,447,0,500,45 520,520,0,500,45
all arm-11 rack L y/12 1 520,1140,0,500,45 520,1213,0,500,45
all foot-2 rack D y/12 1 490,0,2380,610,90 490,75,2380,610,90
all post-2 rack W y/12 1 -0.5,75,2380,80.5,57 -0.5,1610,2380,80.5,57
all arm-20 rack L y/12 1 520,447,2380,500,45 520,520,2380,500,45
all arm-21 rack L y/12 1 520,1140,2380,500,45 520,1213,2380,500,45
all bundle-0 bundle L z/2 0 290,552,-3000,30,30 290,552,3000,30,30
50 bore-0 bundle K z/2 0 290,552,3000,23,23 290,552,3002,23,23
all bundle-1 bundle L z/2 0 359,552,-3000,30,30 359,552,3000,30,30
50 bore-1 bundle K z/2 0 359,552,3000,23,23 359,552,3002,23,23
all bundle-2 bundle L z/2 0 428,552,-3000,30,30 428,552,3000,30,30
50 bore-2 bundle K z/2 0 428,552,3000,23,23 428,552,3002,23,23
all bundle-3 bundle L z/2 0 497,552,-3000,30,30 497,552,3000,30,30
50 bore-3 bundle K z/2 0 497,552,3000,23,23 497,552,3002,23,23
all bundle-4 bundle L z/2 0 321,609,-3000,30,30 321,609,3000,30,30
50 bore-4 bundle K z/2 0 321,609,3000,23,23 321,609,3002,23,23
all bundle-5 bundle L z/2 0 390,609,-3000,30,30 390,609,3000,30,30
50 bore-5 bundle K z/2 0 390,609,3000,23,23 390,609,3002,23,23
all bundle-6 bundle L z/2 0 459,609,-3000,30,30 459,609,3000,30,30
50 bore-6 bundle K z/2 0 459,609,3000,23,23 459,609,3002,23,23
all loose-0 stock W z/2 0 242,1238,-3000,24,24 242,1238,3000,24,24
all loose-1 stock W z/2 0 412,1238,-3000,21,21 412,1238,3000,21,21
all loose-2 stock W z/2 0 582,1238,-3000,18,18 582,1238,3000,18,18
all socket stock D z/3 2 242,1238,2960,31,31 242,1238,3038,31,31
100 strap-0 bundle D y/12 3 393.5,543,-1600,134.5,10 393.5,624,-1600,134.5,10
100 strap-1 bundle D y/12 3 393.5,543,1600,134.5,10 393.5,624,1600,134.5,10
"""
def draw(a,s):
    plates(Kit("used-steel-pipe-rack",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-steel-pipe-rack",None,m),s,M,PLATES)
