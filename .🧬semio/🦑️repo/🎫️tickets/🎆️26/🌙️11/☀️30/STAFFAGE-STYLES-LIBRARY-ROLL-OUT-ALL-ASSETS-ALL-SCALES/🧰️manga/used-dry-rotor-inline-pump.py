"""🖋️ A finned motor rises above the capped inline pump and cast lantern."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron', 'painted-aluminium', 'steel-sheet', 'steel', 'brass', 'polyamide', 'pvc', 'softwood', 'aluminium']
NOTES=text(*["A finned motor rises above the capped inline pump and cast lantern.","Ein Rippenmotor sitzt über Blindflanschen und Gusslaterne."])
DECISIONS=bilingual_decisions([["Flange bolts and cooling ribs","Flanschbolzen und Kühlrippen"],["Lantern, coupler and service box","Laterne, Kupplung und Klemmkasten"],["Twin flanges with motor above","Flanschpaar mit Motor"],["Circulator on its pallet","Umwälzpumpe auf Palette"]],["A finned motor rises above the capped inline pump and cast lantern.","Ein Rippenmotor sitzt über Blindflanschen und Gusslaterne."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all block-0 pallet L y/12 7 400,0,-242,400,38 400,90,-242,400,38
all block-1 pallet L y/12 7 400,0,-7,400,38 400,90,-7,400,38
all block-2 pallet L y/12 7 400,0,228,400,38 400,90,228,400,38
all board-0 pallet W y/12 7 74,90,0,74,300 74,144,0,74,300
all board-1 pallet W y/12 7 237,90,0,74,300 237,144,0,74,300
all board-2 pallet W y/12 7 400,90,0,74,300 400,144,0,74,300
all board-3 pallet W y/12 7 563,90,0,74,300 563,144,0,74,300
all board-4 pallet W y/12 7 726,90,0,74,300 726,144,0,74,300
all foot pump D y/12 0 402,144,0,108,104 402,195,0,108,104
all volute pump L x/2 0 221,290,0,64,61 320,299,0,94,105 419,322,0,133,126 508,307,0,95,93 580,290,0,53,53
all port-0 pump D x/2 0 212,290,0,100,100 230,290,0,100,100
all blank-0 blanks W x/2 3 203,290,0,94,94 213,290,0,95,95
all port-1 pump D x/2 0 573,290,0,100,100 591,290,0,100,100
all blank-1 blanks W x/2 3 564,290,0,94,94 574,290,0,95,95
all lantern pump W y/2 0 400,389,0,100,101 400,466,0,68,68 400,537,0,103,103
all motor pump L y/2 1 400,530,0,101,102 400,557,0,120,120 400,843,0,120,120 400,898,0,109,108 400,920,0,70,69
100 fin-0 pump D y/6 1 518,566,0,6,6 518,820,0,6,6
100 fin-1 pump D y/6 1 502.191,566,59,6,6 502.191,820,59,6,6
100 fin-2 pump D y/6 1 459,566,102.191,6,6 459,820,102.191,6,6
100 fin-3 pump D y/6 1 400,566,118,6,6 400,820,118,6,6
100 fin-4 pump D y/6 1 341,566,102.191,6,6 341,820,102.191,6,6
100 fin-5 pump D y/6 1 297.809,566,59,6,6 297.809,820,59,6,6
100 fin-6 pump D y/6 1 282,566,0,6,6 282,820,0,6,6
100 fin-7 pump D y/6 1 297.809,566,-59,6,6 297.809,820,-59,6,6
100 fin-8 pump D y/6 1 341,566,-102.191,6,6 341,820,-102.191,6,6
100 fin-9 pump D y/6 1 400,566,-118,6,6 400,820,-118,6,6
100 fin-10 pump D y/6 1 459,566,-102.191,6,6 459,820,-102.191,6,6
100 fin-11 pump D y/6 1 502.191,566,-59,6,6 502.191,820,-59,6,6
all terminal pump W y/6 5 534.5,635,0,42.5,73 534.5,766,0,42.5,73
50 lead pump K y/2 6 598,653,59,5,5 565,695,50,5,5
"""
def draw(a,s):
    plates(Kit("used-dry-rotor-inline-pump",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-dry-rotor-inline-pump",None,m),s,M,PLATES)
