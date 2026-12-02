"""🖋️ A horizontal dished tank rests beside its rolled insulation."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['primed-steel', 'galvanised-iron', 'fleece-jacket', 'polyester-strap', 'spruce-weathered']
NOTES=text(*["A horizontal dished tank rests beside its rolled insulation.","Ein liegender Speicher mit gewölbten Böden ruht neben seiner Dämmrolle."])
DECISIONS=bilingual_decisions([["Plug flats and strap buckles","Stopfen und Gurtschlösser"],["Tapping rows and jacket bands","Muffenreihen und Bänder"],["Dished steel vessel and roll","Stahlspeicher und Rolle"],["Tank on bearers with jacket","Speicher auf Hölzern mit Mantel"]],["A horizontal dished tank rests beside its rolled insulation.","Ein liegender Speicher mit gewölbten Böden ruht neben seiner Dämmrolle."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bearer-a bearer-a L y/12 4 550,0,-12.5,59,432.5 550,112,-12.5,59,432.5
all chock-a0 bearer-a W z/8 4 550,185,-318,33,33 550,113,-225,33,33
all chock-a2 bearer-a W z/8 4 550,113,225,33,33 550,185,318,33,33
all bearer-b bearer-b L y/12 4 1350,0,-12.5,59,432.5 1350,112,-12.5,59,432.5
all chock-b0 bearer-b W z/8 4 1350,185,-318,33,33 1350,113,-225,33,33
all chock-b2 bearer-b W z/8 4 1350,113,225,33,33 1350,185,318,33,33
all shell tank W x/2 0 60,491,0,120,120 114,491,0,315,315 203,491,0,395,395 1635,491,0,395,395 1745,491,0,306,306 1800,491,0,80,80
100 plug-00 tank D z/4 1 380,510,-394,28,28 380,510,-428,26,26
100 plug-02 tank D z/4 1 380,510,394,28,28 380,510,428,26,26
100 plug-10 tank D z/4 1 720,510,-394,28,28 720,510,-428,26,26
100 plug-12 tank D z/4 1 720,510,394,28,28 720,510,428,26,26
100 plug-20 tank D z/4 1 1060,510,-394,28,28 1060,510,-428,26,26
100 plug-22 tank D z/4 1 1060,510,394,28,28 1060,510,428,26,26
100 plug-30 tank D z/4 1 1400,510,-394,28,28 1400,510,-428,26,26
100 plug-32 tank D z/4 1 1400,510,394,28,28 1400,510,428,26,26
all toe-0 tank D y/12 0 60,407,-165,60,18 60,460,-165,60,18
all toe-165 tank D y/12 0 60,407,0,60,18 60,460,0,60,18
all toe-330 tank D y/12 0 60,407,165,60,18 60,460,165,60,18
all fleece jacket-roll L x/2 2 75,293,800,285,290 1537,293,800,291,294
all strap-0 jacket-roll K x/2 3 290,293,800,293,294 325,293,800,293,294
all strap-1 jacket-roll K x/2 3 1170,293,800,293,294 1205,293,800,293,294
"""
def draw(a,s):
    plates(Kit("used-buffer-storage-tank",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-buffer-storage-tank",None,m),s,M,PLATES)
