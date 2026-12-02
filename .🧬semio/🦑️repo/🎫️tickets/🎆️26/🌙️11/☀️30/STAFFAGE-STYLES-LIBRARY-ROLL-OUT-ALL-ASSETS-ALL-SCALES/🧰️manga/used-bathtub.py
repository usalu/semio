"""🖋️ An enamelled bath stands on its end, exposing the open bowl and adjustable feet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamelled-steel', 'enamel-white-aged', 'galvanised-steel', 'pe-hd-black', 'rust-chip', 'limescale', 'silicone-residue', 'moving-blanket']
NOTES=text(*["An enamelled bath stands on its end, exposing the open bowl and adjustable feet.","Eine emaillierte Wanne steht hochkant und zeigt die offene Mulde und verstellbare Füße."])
DECISIONS=bilingual_decisions([["Open waste, overflow chip and rolled rim.","Offener Ablauf, Abplatzer am Überlauf und Rollrand."],["Tapered shell and two adjustable feet pairs.","Konische Schale und zwei verstellbare Fußpaare."],["Rim, basin and supports stay separate.","Rand, Mulde und Füße bleiben getrennt."],["Pale tub cavity above a flat blanket.","Helle Wannenmulde über flacher Decke."]],["An enamelled bath stands on its end, exposing the open bowl and adjustable feet.","Eine emaillierte Wanne steht hochkant und zeigt die offene Mulde und verstellbare Füße."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 7 -180,0,0,250,500 -180,18,0,250,500
all rim-0 tub W y/8 1 -0.868,22.924,-375,11,11 -294.507,1688.234,-375,11,11
all side-00 tub W y/7 0 -18.126,57.452,-335,5.76,9 -121.055,128.66,-335,91.2,9
all side-01 tub W y/7 0 -121.055,128.66,-277,91.2,9 -243.38,269.559,-277,183.36,9
all side-02 tub W y/7 0 -243.38,269.559,-244.5,183.36,9 -429.184,1323.304,-244.5,183.36,9
all side-03 tub W y/7 0 -429.184,1323.304,-287.5,183.36,9 -359.757,1528.477,-287.5,83.52,9
all side-04 tub W y/7 0 -359.757,1528.477,-345,83.52,9 -299.322,1640.676,-345,7.68,9
all rim-1 tub W y/8 1 -0.868,22.924,375,11,11 -294.507,1688.234,375,11,11
all side-10 tub W y/7 0 -18.126,57.452,335,5.76,9 -121.055,128.66,335,91.2,9
all side-11 tub W y/7 0 -121.055,128.66,277,91.2,9 -243.38,269.559,277,183.36,9
all side-12 tub W y/7 0 -243.38,269.559,244.5,183.36,9 -429.184,1323.304,244.5,183.36,9
all side-13 tub W y/7 0 -429.184,1323.304,287.5,183.36,9 -359.757,1528.477,287.5,83.52,9
all side-14 tub W y/7 0 -359.757,1528.477,345,83.52,9 -299.322,1640.676,345,7.68,9
all rim-end-0 tub W z/7 1 -0.868,22.924,-364,11,11 -0.868,22.924,364,11,11
all rim-end-1 tub W z/7 1 -294.507,1688.234,-364,11,11 -294.507,1688.234,364,11,11
all bowl-1 tub W y/7 0 -19.632,60.233,0,7,347 -212.932,108.398,0,7,302
all bowl-2 tub W y/7 0 -212.932,108.398,0,7,302 -426.555,237.261,0,7,243
all bowl-3 tub W y/7 0 -426.555,237.261,0,7,243 -612.358,1291.005,0,7,245
all bowl-4 tub W y/7 0 -612.358,1291.005,0,7,245 -440.164,1512.268,0,7,324
all bowl-5 tub W y/7 0 -440.164,1512.268,0,7,324 -301.755,1637.2,0,7,349
all cross-0 feet K z/4 2 -460,394,-240,17,14 -460,394,240,17,14
all foot-00 feet W x/2 2 -627,364,-230,12,12 -460,394,-230,12,12
50/100/200 cap-00 feet K x/2 3 -627,364,-230,22,22 -624,364,-230,22,22
all foot-01 feet W x/2 2 -627,364,230,12,12 -460,394,230,12,12
50/100/200 cap-01 feet K x/2 3 -627,364,230,22,22 -624,364,230,22,22
all cross-1 feet K z/4 2 -598.918,1181.846,-240,17,14 -598.918,1181.846,240,17,14
all foot-10 feet W x/2 2 -765.918,1151.846,-230,12,12 -598.918,1181.846,-230,12,12
50/100/200 cap-10 feet K x/2 3 -765.918,1151.846,-230,22,22 -762.918,1151.846,-230,22,22
all foot-11 feet W x/2 2 -765.918,1151.846,230,12,12 -598.918,1181.846,230,12,12
50/100/200 cap-11 feet K x/2 3 -765.918,1151.846,230,22,22 -762.918,1151.846,230,22,22
50/100 waste tub K x/2 4 -429,263,0,22,22 -424,263,0,22,22
50 scale tub K y/2 5 -272.203,450.3,318,3,3 -380.213,1062.851,318,3,3
"""
def draw(a,s):
    plates(Kit("used-bathtub",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-bathtub",None,m),s,M,PLATES)
