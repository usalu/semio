"""🖋️ A compact pipe station hangs in an open galvanized frame."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galvanised-steel', 'black-steel-pipe', 'malleable-iron', 'stainless-steel', 'epp-foam', 'brass', 'cast-iron', 'painted-steel', 'abs-housing', 'pvc-cable', 'copper', 'coated-steel', 'aluminium-label', 'weathered-softwood']
NOTES=text(*["A compact pipe station hangs in an open galvanized frame.","Eine kompakte Rohrstation hängt im offenen verzinkten Rahmen."])
DECISIONS=bilingual_decisions([["Individual valve handles and exchanger ribs","Ventilhebel und Tauscherrippen"],["Valve trains and heat meter","Ventilzüge und Wärmezähler"],["Frame and four capped connections","Rahmen und vier Anschlüsse"],["Compact exchange station on timbers","Übergabestation auf Hölzern"]],["A compact pipe station hangs in an open galvanized frame.","Eine kompakte Rohrstation hängt im offenen verzinkten Rahmen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all timber-0 bearers L y/12 13 75,0,0,75,300 75,100,0,75,300
all upright-0 station D y/12 0 54,100,127.5,14,17.5 54,1200,127.5,14,17.5
all timber-1 bearers L y/12 13 725,0,0,75,300 725,100,0,75,300
all upright-1 station D y/12 0 704,100,127.5,14,17.5 704,1200,127.5,14,17.5
all head station W y/12 0 379,1165,127.5,339,17.5 379,1200,127.5,339,17.5
all exchanger station L y/6 3 400.5,430,7.5,110.5,97.5 400.5,941,7.5,110.5,97.5
100 rib-0 station K y/12 3 401.5,456,-91,103.5,1 401.5,461,-91,103.5,1
100 rib-1 station K y/12 3 401.5,519,-91,103.5,1 401.5,524,-91,103.5,1
100 rib-2 station K y/12 3 401.5,582,-91,103.5,1 401.5,587,-91,103.5,1
100 rib-3 station K y/12 3 401.5,645,-91,103.5,1 401.5,650,-91,103.5,1
100 rib-4 station K y/12 3 401.5,708,-91,103.5,1 401.5,713,-91,103.5,1
100 rib-5 station K y/12 3 401.5,771,-91,103.5,1 401.5,776,-91,103.5,1
100 rib-6 station K y/12 3 401.5,834,-91,103.5,1 401.5,839,-91,103.5,1
100 rib-7 station K y/12 3 401.5,897,-91,103.5,1 401.5,902,-91,103.5,1
all pipe-p1 station D y/2 1 100,121,-10,18,18 100,962,-10,18,18
all bend-p1 station W x/2 1 100,955,-10,18,18 398,985,-10,18,18
all valve-p1 station L y/3 5 100,205,0,35,39 100,264,0,35,39
all lever-p1 lever-p1 K x/2 7 100,235,-20,10,10 165,253,-36,10,10
50 plug-p1 station K y/12 5 100,108,-8.5,22,22.5 100,124,-8.5,22,22.5
all pipe-p2 station D y/2 1 260,121,-10,18,18 260,962,-10,18,18
all bend-p2 station W x/2 1 260,955,-10,18,18 398,985,-10,18,18
all valve-p2 station L y/3 5 260,205,0,35,39 260,264,0,35,39
all lever-p2 lever-p2 K x/2 7 260,235,-20,10,10 325,253,-36,10,10
50 plug-p2 station K y/12 5 260,108,-8.5,22,22.5 260,124,-8.5,22,22.5
all pipe-s2 station D y/2 1 560,121,-10,18,18 560,962,-10,18,18
all bend-s2 station W x/2 1 398,985,-10,18,18 560,955,-10,18,18
all valve-s2 station L y/3 5 560,435,0,35,39 560,494,0,35,39
all lever-s2 lever-s2 K x/2 7 560,465,-20,10,10 625,483,-36,10,10
50 plug-s2 station K y/12 5 560,108,-8.5,22,22.5 560,124,-8.5,22,22.5
all pipe-s1 station D y/2 1 700,121,-10,18,18 700,962,-10,18,18
all bend-s1 station W x/2 1 398,985,-10,18,18 700,955,-10,18,18
all valve-s1 station L y/3 5 700,205,0,35,39 700,264,0,35,39
all lever-s1 lever-s1 K x/2 7 700,235,-20,10,10 765,253,-36,10,10
50 plug-s1 station K y/12 5 700,108,-8.5,22,22.5 700,124,-8.5,22,22.5
all meter station W y/12 8 617,764,-76.5,42,31.5 617,850,-76.5,42,31.5
50 display station K y/12 8 618,804,-110,26,2 618,827,-110,26,2
"""
def draw(a,s):
    plates(Kit("used-district-heating-substation",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-district-heating-substation",None,m),s,M,PLATES)
