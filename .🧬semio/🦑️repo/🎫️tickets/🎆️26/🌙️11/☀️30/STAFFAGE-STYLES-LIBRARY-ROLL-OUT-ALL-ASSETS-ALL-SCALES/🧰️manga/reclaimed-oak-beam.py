"""🖋️ A hewn oak member carries open stud mortises, a half-lap and an oblique cut on the far end."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['oak-weathered', 'oak-fresh', 'softwood']
NOTES=text(*["A hewn oak member carries open stud mortises, a half-lap and an oblique cut on the far end.","Ein behauener Eichenbalken zeigt offene Zapfenlöcher, eine Überblattung und einen schrägen Sägeschnitt."])
DECISIONS=bilingual_decisions([["Mortise cheeks, peg holes and adze marks.","Zapfenwangen, Holznagellöcher und Beilspuren."],["The lap and four stud slots interrupt the upper edge.","Überblattung und vier Zapfenlöcher gliedern die Oberkante."],["Open mortises and wind-cut end.","Offene Zapfenlöcher und schräger Schnitt."],["Hewn beam on two low bearers.","Behauener Balken auf zwei niedrigen Lagern."]],["A hewn oak member carries open stud mortises, a half-lap and an oblique cut on the far end.","Ein behauener Eichenbalken zeigt offene Zapfenlöcher, eine Überblattung und einen schrägen Sägeschnitt."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all lower beam W y/11 0 2555.5,100,0,2555.5,100 2555.5,219,0,2555.5,100
all sawn beam L y/10 1 5146,100,0,35,100 5146,218,0,35,100 5156,340,0,44,100
all upper0 beam W y/12 0 527,218,0,241,100 527,340,0,241,100
all cheek0-2 beam W y/12 0 847.5,218,-71,79.5,29 847.5,340,-71,79.5,29
all cheek0-144 beam W y/12 0 847.5,218,71,79.5,29 847.5,340,71,79.5,29
50/100 peg0 beam K z/2 0 847.5,271,99,12,12 847.5,271,101,12,12
all upper1 beam W y/12 0 1330,218,0,403,100 1330,340,0,403,100
all cheek1-2 beam W y/12 0 1806.5,218,-71,73.5,29 1806.5,340,-71,73.5,29
all cheek1-144 beam W y/12 0 1806.5,218,71,73.5,29 1806.5,340,71,73.5,29
50/100 peg1 beam K z/2 0 1806.5,271,99,12,12 1806.5,271,101,12,12
all upper2 beam W y/12 0 2255,218,0,375,100 2255,340,0,375,100
all cheek2-2 beam W y/12 0 2728,218,-71,98,29 2728,340,-71,98,29
all cheek2-144 beam W y/12 0 2728,218,71,98,29 2728,340,71,98,29
50/100 peg2 beam K z/2 0 2728,271,99,12,12 2728,271,101,12,12
all upper3 beam W y/12 0 3130,218,0,304,100 3130,340,0,304,100
all cheek3-2 beam W y/12 0 3514,218,-71,80,29 3514,340,-71,80,29
all cheek3-144 beam W y/12 0 3514,218,71,80,29 3514,340,71,80,29
50/100 peg3 beam K z/2 0 3514,271,99,12,12 3514,271,101,12,12
all upper4 beam W y/12 0 3914,218,0,320,100 3914,340,0,320,100
all cheek4-2 beam W y/12 0 4311,218,-71,77,29 4311,340,-71,77,29
all cheek4-144 beam W y/12 0 4311,218,71,77,29 4311,340,71,77,29
50/100 peg4 beam K z/2 0 4311,271,99,12,12 4311,271,101,12,12
all upper5 beam W y/12 0 4750.5,218,0,362.5,100 4750.5,340,0,362.5,100
all seat-left bearer-left L y/12 2 1050,0,0,82,300 1050,100,0,82,300
all seat-right bearer-right L y/12 2 4150,0,0,82,300 4150,100,0,82,300
50/100 adze342 beam L x/2 0 342,192,100,3,3 441,213,100,3,3
50/100 adze1360 beam L x/2 0 1360,227,100,3,3 1459,248,100,3,3
50/100 adze2141 beam L x/2 0 2141,172,100,3,3 2240,193,100,3,3
50/100 adze3690 beam L x/2 0 3690,248,100,3,3 3789,269,100,3,3
50/100 adze4575 beam L x/2 0 4575,145,100,3,3 4674,166,100,3,3
"""
def draw(a,s):
    plates(Kit("reclaimed-oak-beam",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-oak-beam",None,m),s,M,PLATES)
