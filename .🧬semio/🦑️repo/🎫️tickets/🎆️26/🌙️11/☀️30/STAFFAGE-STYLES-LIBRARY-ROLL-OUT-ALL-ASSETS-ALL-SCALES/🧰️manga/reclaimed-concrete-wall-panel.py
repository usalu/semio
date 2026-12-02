"""🖋️ A sawn sandwich panel rests on two bearers against an A-frame; a deep opening cuts all three leaves."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['load-bearing-concrete', 'exposed-aggregate-concrete', 'eps-insulation', 'sawn-concrete', 'reveal-concrete', 'interior-finish', 'rusted-steel', 'rack-steel', 'bearer-softwood']
NOTES=text(*["A sawn sandwich panel rests on two bearers against an A-frame; a deep opening cuts all three leaves.","Ein gesägtes Sandwichpaneel lehnt auf zwei Hölzern am A-Bock; eine tiefe Öffnung durchdringt alle Schichten."])
DECISIONS=bilingual_decisions([["Cut tie ends, lifting eyes and exposed insulation reveal.","Abgetrennte Eisen, Hebeösen und sichtbare Dämmleibung."],["Three leaves frame the window.","Drei Schichten rahmen das Fenster."],["Leaning panel separates from rack.","Die geneigte Platte löst sich vom Gestell."],["Large window and two lifting eyes.","Großes Fenster und zwei Hebeösen."]],["A sawn sandwich panel rests on two bearers against an A-frame; a deep opening cuts all three leaves.","Ein gesägtes Sandwichpaneel lehnt auf zwei Hölzern am A-Bock; eine tiefe Öffnung durchdringt alle Schichten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all left-core panel W y/12 0 900,200,58,900,70 900,3000,-180,900,70
all left-eps panel L y/12 2 900,200,158,900,30 900,3000,-80,900,30
all left-shell panel D y/12 1 900,200,218,900,30 900,3000,-20,900,30
all right-core panel W y/12 0 5100,200,58,900,70 5100,3000,-180,900,70
all right-eps panel L y/12 2 5100,200,158,900,30 5100,3000,-80,900,30
all right-shell panel D y/12 1 5100,200,218,900,30 5100,3000,-20,900,30
all sill-core panel W y/12 0 3000,200,58,1200,70 3000,970,-7.45,1200,70
all sill-eps panel L y/12 2 3000,200,158,1200,30 3000,970,92.55,1200,30
all sill-shell panel D y/12 1 3000,200,218,1200,30 3000,970,152.55,1200,30
all head-core panel W y/12 0 3000,2570,-143.45,1200,70 3000,3000,-180,1200,70
all head-eps panel L y/12 2 3000,2570,-43.45,1200,30 3000,3000,-80,1200,30
all head-shell panel D y/12 1 3000,2570,16.55,1200,30 3000,3000,-20,1200,30
all bearer0 bearer-a L y/12 8 701,0,212.5,113,717.5 701,202,212.5,113,717.5
all rack-0 rack K y/2 7 701,62,-460,40,40 701,2470,348,40,40
all brace-0 rack W y/2 7 701,62,1154,41,41 701,2470,348,41,41
all foot-0 rack D z/2 7 701,61,-504,50,50 701,61,1194,50,50
all bearer1 bearer-b L y/12 8 5200,0,212.5,113,717.5 5200,202,212.5,113,717.5
all rack-1 rack K y/2 7 5200,62,-460,40,40 5200,2470,348,40,40
all brace-1 rack W y/2 7 5200,62,1154,41,41 5200,2470,348,41,41
all foot-1 rack D z/2 7 5200,61,-504,50,50 5200,61,1194,50,50
all ridge rack K x/2 7 702,2450,345,41,41 5200,2450,345,41,41
all eye-left1400 panel K y/2 6 1347,2960,-120,10,10 1359,3094,-129,10,10
all eye-top1400 panel K x/2 6 1359,3094,-129,9,9 1440,3111,-129,9,9
all eye-right1400 panel K y/2 6 1457,2965,-118,10,10 1440,3111,-129,10,10
all eye-left4600 panel K y/2 6 4547,2960,-120,10,10 4559,3094,-129,10,10
all eye-top4600 panel K x/2 6 4559,3094,-129,9,9 4640,3111,-129,9,9
all eye-right4600 panel K y/2 6 4657,2965,-118,10,10 4640,3111,-129,10,10
50/100 bar0 panel K x/2 6 -60,684,35,10,10 0,681,35,10,10
50/100 bar6000 panel K x/2 6 6000,1914,35,10,10 6060,1917,35,10,10
50 spall423 panel W x/2 3 423,446,228.09,6,6 533,476,226.09,6,6
50 spall1110 panel W x/2 3 1110,2228,76.62,6,6 1220,2258,74.62,6,6
50 spall4733 panel W x/2 3 4733,1003,180.745,6,6 4843,1033,178.745,6,6
50 spall5514 panel W x/2 3 5514,2483,54.945,6,6 5624,2513,52.945,6,6
"""
def draw(a,s):
    plates(Kit("reclaimed-concrete-wall-panel",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-concrete-wall-panel",None,m),s,M,PLATES)
