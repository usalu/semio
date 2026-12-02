"""🖋️ A wheeled canister connects to ten flexible hose sections, a rigid wand and a low floor nozzle."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-red', 'abs-grey', 'hose-pvc', 'tube-steel', 'rubber-wheel', 'nylon-bristle']
NOTES=text(*["A wheeled canister connects to ten flexible hose sections, a rigid wand and a low floor nozzle.","Ein Bodenstaubsauger verbindet zehn Schlauchglieder mit Teleskoprohr und flacher Düse."])
DECISIONS=bilingual_decisions([["Tread, cord button, hose collars and wand lock.","Radprofil, Kabeltaste, Schlauchmuffen und Rohrverriegelung."],["Canister lid and segmented hose.","Gehäusedeckel und gegliederter Schlauch."],["Flexible grip meets straight tube.","Gebogener Griff trifft auf gerades Rohr."],["Canister and wide floor tool.","Rollgehäuse und breite Bodendüse."]],["A wheeled canister connects to ten flexible hose sections, a rigid wand and a low floor nozzle.","Ein Bodenstaubsauger verbindet zehn Schlauchglieder mit Teleskoprohr und flacher Düse."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100/200 shell body W x/3 0 -256,117,0,62,81 -196,135,0,105,141 -52,139,0,121,147 108,121,0,99,124 226,98,0,58,87
500 shell body W x/3 0 -256,113.139,0,58.9,81 -196,130.545,0,99.75,141 -52,134.413,0,114.95,147 108,117.007,0,94.05,124 226,94.766,0,55.1,87
50/100/200 lid body L x/3 1 -180,211,0,28,92 -82,236,0,46,109 31,224,0,39,103 118,193,0,21,76
500 lid body L x/3 1 -180,189.9,0,22.4,92 -82,212.4,0,36.8,109 31,201.6,0,31.2,103 118,173.7,0,16.8,76
all exhaust body K y/12 1 -240,110,0,7,72 -240,162,0,7,72
all wheel5 wheel K z/2 4 -170,60,-150,60,60 -170,60,-120,60,60
50/100 hub5 wheel W z/2 1 -170,60,-151,32,32 -170,60,-119,32,32
all wheel275 wheel K z/2 4 -170,60,120,60,60 -170,60,150,60,60
50/100 hub275 wheel W z/2 1 -170,60,119,32,32 -170,60,151,32,32
all caster caster K z/2 4 180,25,-24,25,25 180,25,24,25,25
all inlet body K x/2 1 206,121,0,27,34 272,125,0,25,26
all hose1 hose-1 D x/2 2 268,125,0,17,17 421,125,0,17,17
50/100 band1 hose-1 K x/2 2 311,125,0,18,18 317,125,0,18,18
all hose2 hose-2 D x/2 2 418,125,0,17,17 571,125,0,17,17
all hose3 hose-3 D x/2 2 568,125,0,17,17 721,125,0,17,17
50/100 band3 hose-3 K x/2 2 611,125,0,18,18 617,125,0,18,18
all hose4 hose-4 D x/2 2 718,125,0,17,17 871,125,0,17,17
all hose5 hose-5 D x/2 2 868,125,0,17,17 1021,125,0,17,17
50/100 band5 hose-5 K x/2 2 911,125,0,18,18 917,125,0,18,18
all hose6 hose-6 D x/2 2 1018,125,0,17,17 1171,125,0,17,17
all hose7 hose-7 D x/2 2 1168,125,0,17,17 1321,125,0,17,17
50/100 band7 hose-7 K x/2 2 1211,125,0,18,18 1217,125,0,18,18
all hose8 hose-8 D x/2 2 1318,125,0,17,17 1471,125,0,17,17
all hose9 hose-9 D x/2 2 1468,125,0,17,17 1621,125,0,17,17
50/100 band9 hose-9 K x/2 2 1511,125,0,18,18 1517,125,0,18,18
all hose10 hose-10 D x/2 2 1618,125,0,17,17 1771,125,0,17,17
all handgrip grip K x/3 1 1767,125,0,21,21 1870,137,0,25,23 1958,123,0,19,19
all wand wand W x/2 3 1948,125,0,14,14 2809,125,0,13,13
50/100/200 lock wand K x/2 1 2260,125,0,17,17 2289,125,0,17,17
all neck nozzle D y/3 1 2812,103,0,27,24 2807,133,0,20,19
all nozzle nozzle W x/6 1 2765,96,0,14,112 2815,98,0,19,136 2858,97,0,16,134
all brush nozzle K y/12 5 2813,78,0,39,132 2813,87,0,39,132
"""
def draw(a,s):
    plates(Kit("vacuum-cleaner",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("vacuum-cleaner",None,m),s,M,PLATES)
