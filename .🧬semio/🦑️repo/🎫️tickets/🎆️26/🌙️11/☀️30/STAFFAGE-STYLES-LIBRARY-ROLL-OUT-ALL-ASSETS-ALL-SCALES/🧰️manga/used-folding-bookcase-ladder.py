"""🖋️ Five hinged pine shelves narrow towards the ladder hinge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pine-aged', 'pine-board', 'beech', 'steel-zinc', 'felt-blanket', 'pine-raw']
NOTES=text(*["Five hinged pine shelves narrow towards the ladder hinge.","Fünf klappbare Kiefernböden verjüngen sich zum Leitergelenk."])
DECISIONS=bilingual_decisions([["Cleats, screw heads and chipped shelf corner.","Leisten, Schraubenköpfe und bestoßene Bodenecke."],["Five hinge sleeves and shelf lips.","Fünf Gelenkhülsen und Bodenkanten."],["Two rail pairs support five shelves.","Zwei Holmpaare tragen fünf Böden."],["Broad hinge and board silhouettes.","Klare Gelenk- und Brettersilhouetten."]],["Five hinged pine shelves narrow towards the ladder hinge.","Fünf klappbare Kiefernböden verjüngen sich zum Leitergelenk."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 4 800,0,0,250,450 800,15,0,250,450
all anchor wall-anchor W y/12 5 26,1700,254,26,32 26,1760,254,26,32
all front-0 ladder W y/8 0 330,0,-286,23,14 56,1760,-286,23,14 49,1797,-286,18,14
all back-0 rear W y/8 0 17,0,-286,16,14 17,1760,-286,16,14 24,1800,-286,15,14
50/100 pivot-0 rear K z/2 3 51,1758,-302,13,13 51,1758,-270,13,13
all front-1 ladder W y/8 0 330,0,286,23,14 56,1760,286,23,14 49,1797,286,18,14
all back-1 rear W y/8 0 17,0,286,16,14 17,1760,286,16,14 24,1800,286,15,14
50/100 pivot-1 rear K z/2 3 51,1758,270,13,13 51,1758,302,13,13
all shelf-0 shelf-1 W y/12 1 155.5,242,0,150.5,270 155.5,260,0,150.5,270
50/100/200 cleat-0 rear K y/12 2 26.5,225,0,12.5,271 26.5,241,0,12.5,271
50 cap-0 shelf-1 K y/12 3 291.5,244,273.5,4.5,7.5 291.5,257,273.5,4.5,7.5
all shelf-1 shelf-2 W y/12 1 127.5,602,0,122.5,270 127.5,620,0,122.5,270
50/100/200 cleat-1 rear K y/12 2 26.5,585,0,12.5,271 26.5,601,0,12.5,271
50 cap-1 shelf-2 K y/12 3 235.5,604,273.5,4.5,7.5 235.5,617,273.5,4.5,7.5
all shelf-2 shelf-3 W y/12 1 104,902,0,99,270 104,920,0,99,270
50/100/200 cleat-2 rear K y/12 2 26.5,885,0,12.5,271 26.5,901,0,12.5,271
50 cap-2 shelf-3 K y/12 3 188.5,904,273.5,4.5,7.5 188.5,917,273.5,4.5,7.5
all shelf-3 shelf-4 W y/12 1 81,1202,0,76,270 81,1220,0,76,270
50/100/200 cleat-3 rear K y/12 2 26.5,1185,0,12.5,271 26.5,1201,0,12.5,271
50 cap-3 shelf-4 K y/12 3 142.5,1204,273.5,4.5,7.5 142.5,1217,273.5,4.5,7.5
all shelf-4 shelf-5 W y/12 1 57.5,1502,0,52.5,270 57.5,1520,0,52.5,270
50/100/200 cleat-4 rear K y/12 2 26.5,1485,0,12.5,271 26.5,1501,0,12.5,271
50 cap-4 shelf-5 K y/12 3 95.5,1504,273.5,4.5,7.5 95.5,1517,273.5,4.5,7.5
"""
def draw(a,s):
    plates(Kit("used-folding-bookcase-ladder",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-folding-bookcase-ladder",None,m),s,M,PLATES)
