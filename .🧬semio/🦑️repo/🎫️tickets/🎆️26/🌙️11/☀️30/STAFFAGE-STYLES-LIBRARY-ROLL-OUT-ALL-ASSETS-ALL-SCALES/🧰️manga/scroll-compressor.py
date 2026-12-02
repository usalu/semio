"""🖋️ A welded hermetic shell carries its domed discharge and circular scroll window."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-shell', 'copper', 'pa-plastic', 'cast-aluminium', 'epdm-rubber', 'borosilicate-glass', 'electrical-steel']
NOTES=text(*["A welded hermetic shell carries its domed discharge and circular scroll window.","Ein geschweißter Kapselverdichter trägt Druckhaube und rundes Schneckenfenster."])
DECISIONS=bilingual_decisions([["Sight glass, spiral and grommets","Schauglas, Spirale und Gummilager"],["Domed top and terminal box","Druckhaube und Klemmkasten"],["Two copper stubs and shell","Zwei Kupferstutzen und Kapsel"],["Compressor shell on feet","Verdichterkapsel auf Füßen"]],["A welded hermetic shell carries its domed discharge and circular scroll window.","Ein geschweißter Kapselverdichter trägt Druckhaube und rundes Schneckenfenster."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot-00 shell K y/3 4 -89,0,-91,23,24 -89,31,-91,23,24
all foot-20 shell K y/3 4 89,0,-91,23,24 89,31,-91,23,24
all foot-02 shell K y/3 4 -89,0,91,23,24 -89,31,91,23,24
all foot-22 shell K y/3 4 89,0,91,23,24 89,31,91,23,24
all shell shell L y/2 0 0,25,0,89,89 0,55,0,120,120 0,315,0,120,120 0,331,0,111,111
all dome dome W y/2 0 0,317,0,122,122 0,347,0,121,121 0,387,0,98,98 0,409,0,48,48
all discharge dome L y/2 1 0,402,0,12,12 0,430,0,12,12
all suction shell W x/2 1 -185,210,0,14,14 -102,210,0,14,14
all term terminal D y/5 2 129.5,169,0,30.5,55 129.5,278,0,30.5,55
all rim shell W z/2 3 0,244,-110,58,58 0,244,-145,58,58
all glass shell L z/2 5 0,244,-145,46,46 0,244,-146,46,46
50 scroll-0 orbiter D x/2 6 0,244,-147,2.5,2.5 8,250,-147,2.5,2.5
50 scroll-1 orbiter D y/2 6 8,250,-147,2.5,2.5 5,258,-147,2.5,2.5
50 scroll-2 orbiter D x/2 6 -8,257,-147,2.5,2.5 5,258,-147,2.5,2.5
50 scroll-3 orbiter D y/2 6 -17,247,-147,2.5,2.5 -8,257,-147,2.5,2.5
50 scroll-4 orbiter D y/2 6 -16,233,-147,2.5,2.5 -17,247,-147,2.5,2.5
50 scroll-5 orbiter D x/2 6 -16,233,-147,2.5,2.5 -4,221,-147,2.5,2.5
50 scroll-6 orbiter D x/2 6 -4,221,-147,2.5,2.5 14,222,-147,2.5,2.5
50 scroll-7 orbiter D y/2 6 14,222,-147,2.5,2.5 26,236,-147,2.5,2.5
50 scroll-8 orbiter D y/2 6 26,236,-147,2.5,2.5 27,255,-147,2.5,2.5
50 scroll-9 orbiter D y/2 6 27,255,-147,2.5,2.5 14,273,-147,2.5,2.5
"""
def draw(a,s):
    plates(Kit("scroll-compressor",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("scroll-compressor",None,m),s,M,PLATES)
