"""🖋️ A glazed round door sits below a removable water tank in a heat-pump dryer on a moving blanket."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamel-steel', 'top-pp', 'fascia-abs', 'display-glass', 'door-abs', 'door-glass', 'hinge-zinc', 'tank-pp', 'filter-pp', 'base-pp', 'foot-rubber', 'pvc-cable', 'stainless-steel', 'compressor-steel', 'aluminium-fin', 'motor-steel', 'moving-blanket', 'packing-tape']
NOTES=text(*["A glazed round door sits below a removable water tank in a heat-pump dryer on a moving blanket.","Eine runde Glastür sitzt unter dem Wassertank eines Wärmepumpentrockners auf einer Transportdecke."])
DECISIONS=bilingual_decisions([["Tank pull, lint filter, dial and door tape.","Tankgriff, Flusensieb, Drehknopf und Türband."],["Deep door glass and tank seam.","Tiefes Türglas und Tankfuge."],["Door ring above the base grille.","Türring über dem Sockelgitter."],["Round porthole on a soft pad.","Rundes Bullauge auf weicher Unterlage."]],["A glazed round door sits below a removable water tank in a heat-pump dryer on a moving blanket.","Eine runde Glastür sitzt unter dem Wassertank eines Wärmepumpentrockners auf einer Transportdecke."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket L y/12 16 0,0,0,450,375 0,16,0,450,375
all floor unit D y/12 9 -17,30,0,303,296 -17,67,0,303,296
all side4 unit W y/12 0 -15.5,59,-286,301.5,13 -15.5,852,-286,301.5,13
all side576 unit W y/12 0 -15.5,59,286,301.5,13 -15.5,852,286,301.5,13
all rear unit W y/12 0 -310,53,0,10,295 -310,854,0,10,295
all roof unit W y/12 1 -11.5,840,0,308.5,299 -11.5,866,0,308.5,299
all face unit W y/12 0 279.5,66,0,10.5,296 279.5,789,0,10.5,296
all opening unit K x/2 9 286,471,0,181,181 292,471,0,181,181
all door-frame door W x/2 4 288,471,0,208,208 317,471,0,198,198
all lens door D x/2 5 315,471,0,157,157 325,471,0,145,145
all panel unit L y/12 2 276.5,745,0,17.5,292 276.5,843,0,17.5,292
all tank tank W y/12 7 272.5,754,181,23.5,102 272.5,841,181,23.5,102
all tank-pull tank K y/12 7 296,768,184,3,63 296,790,184,3,63
all mode unit W x/2 2 293,794,-59,33,33 307,794,-59,31,31
all display unit D y/12 3 295,778,-181,3,53 295,812,-181,3,53
all filter lint-filter L y/12 8 240.5,271,0,23.5,124 240.5,309,0,23.5,124
all kick-grille unit D y/12 9 291.5,72,-140.5,3.5,111.5 291.5,151,-140.5,3.5,111.5
50/100 slit3 unit W y/12 9 295.5,85,-216,0.5,3 295.5,138,-216,0.5,3
50/100 slit36 unit W y/12 9 295.5,85,-183,0.5,3 295.5,138,-183,0.5,3
50/100 slit69 unit W y/12 9 295.5,85,-150,0.5,3 295.5,138,-150,0.5,3
50/100 slit102 unit W y/12 9 295.5,85,-117,0.5,3 295.5,138,-117,0.5,3
50/100 slit135 unit W y/12 9 295.5,85,-84,0.5,3 295.5,138,-84,0.5,3
50/100 slit168 unit W y/12 9 295.5,85,-51,0.5,3 295.5,138,-51,0.5,3
all shoe2-3 unit K y/12 10 -248,16,-227,19,19 -248,38,-227,19,19
all shoe2-457 unit K y/12 10 -248,16,227,19,19 -248,38,227,19,19
all shoe477-3 unit K y/12 10 227,16,-227,19,19 227,38,-227,19,19
all shoe477-457 unit K y/12 10 227,16,227,19,19 227,38,227,19,19
"""
def draw(a,s):
    plates(Kit("used-tumble-dryer",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-tumble-dryer",None,m),s,M,PLATES)
