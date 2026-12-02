"""🖋️ Folded treads bridge two channels under the surviving left handrail and four-leg lifting chain."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-stringer', 'chequer-steel', 'handrail-yellow', 'bearer-softwood', 'chain-steel']
NOTES=text(*["Folded treads bridge two channels under the surviving left handrail and four-leg lifting chain.","Gefaltete Tritte überbrücken zwei U-Profile unter dem linken Handlauf und viersträngigem Gehänge."])
DECISIONS=bilingual_decisions([["Tread returns, knee rail and master link.","Trittabkantung, Knieholm und Aufhängeglied."],["Fourteen open treads between stringers.","Vierzehn offene Tritte zwischen den Wangen."],["Single handrail marks the retained side.","Ein Handlauf kennzeichnet die erhaltene Seite."],["Open flight on two yard bearers.","Offener Lauf auf zwei Lagerhölzern."]],["Folded treads bridge two channels under the surviving left handrail and four-leg lifting chain.","Gefaltete Tritte überbrücken zwei U-Profile unter dem linken Handlauf und viersträngigem Gehänge."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all web-l stringer-l W y/12 0 2464,103,420,2330,5 2464,299,420,2330,5
all lip-l108 stringer-l D y/12 0 2464,102,420,2330,27 2464,114,420,2330,27
all lip-l293 stringer-l D y/12 0 2464,287,420,2330,27 2464,299,420,2330,27
all web-r stringer-r W y/12 0 2464,103,-420,2330,5 2464,299,-420,2330,5
all lip-r108 stringer-r D y/12 0 2464,102,-420,2330,27 2464,114,-420,2330,27
all lip-r293 stringer-r D y/12 0 2464,287,-420,2330,27 2464,299,-420,2330,27
all tread0 flight L x/12 1 160,296,0,5,403 363,149,0,5,403
50/100 return0 flight K y/12 1 162.5,273,0,2.5,401 162.5,298,0,2.5,401
all tread1 flight L x/12 1 472,296,0,5,403 675,149,0,5,403
50/100 return1 flight K y/12 1 474.5,273,0,2.5,401 474.5,298,0,2.5,401
all tread2 flight L x/12 1 784,296,0,5,403 987,149,0,5,403
50/100 return2 flight K y/12 1 786.5,273,0,2.5,401 786.5,298,0,2.5,401
all tread3 flight L x/12 1 1096,296,0,5,403 1299,149,0,5,403
50/100 return3 flight K y/12 1 1098.5,273,0,2.5,401 1098.5,298,0,2.5,401
all tread4 flight L x/12 1 1408,296,0,5,403 1611,149,0,5,403
50/100 return4 flight K y/12 1 1410.5,273,0,2.5,401 1410.5,298,0,2.5,401
all tread5 flight L x/12 1 1720,296,0,5,403 1923,149,0,5,403
50/100 return5 flight K y/12 1 1722.5,273,0,2.5,401 1722.5,298,0,2.5,401
all tread6 flight L x/12 1 2032,296,0,5,403 2235,149,0,5,403
50/100 return6 flight K y/12 1 2034.5,273,0,2.5,401 2034.5,298,0,2.5,401
all tread7 flight L x/12 1 2344,296,0,5,403 2547,149,0,5,403
50/100 return7 flight K y/12 1 2346.5,273,0,2.5,401 2346.5,298,0,2.5,401
all tread8 flight L x/12 1 2656,296,0,5,403 2859,149,0,5,403
50/100 return8 flight K y/12 1 2658.5,273,0,2.5,401 2658.5,298,0,2.5,401
all tread9 flight L x/12 1 2968,296,0,5,403 3171,149,0,5,403
50/100 return9 flight K y/12 1 2970.5,273,0,2.5,401 2970.5,298,0,2.5,401
all tread10 flight L x/12 1 3280,296,0,5,403 3483,149,0,5,403
50/100 return10 flight K y/12 1 3282.5,273,0,2.5,401 3282.5,298,0,2.5,401
all tread11 flight L x/12 1 3592,296,0,5,403 3795,149,0,5,403
50/100 return11 flight K y/12 1 3594.5,273,0,2.5,401 3594.5,298,0,2.5,401
all tread12 flight L x/12 1 3904,296,0,5,403 4107,149,0,5,403
50/100 return12 flight K y/12 1 3906.5,273,0,2.5,401 3906.5,298,0,2.5,401
all tread13 flight L x/12 1 4216,296,0,5,403 4419,149,0,5,403
50/100 return13 flight K y/12 1 4218.5,273,0,2.5,401 4218.5,298,0,2.5,401
all post134 handrail W y/2 2 134,218,495,20,20 680,1082,495,20,20
all post1459 handrail W y/2 2 1459,218,495,20,20 2005,1082,495,20,20
all post2877 handrail W y/2 2 2877,218,495,20,20 3423,1082,495,20,20
all post4310 handrail W y/2 2 4310,218,495,20,20 4856,1082,495,20,20
all rail handrail K x/2 2 622,1101,495,21,21 4898,1101,495,21,21
all knee handrail W x/2 2 376,682,495,14,14 4610,682,495,14,14
all seat-low bearer-low L y/12 3 921,0,0,78,550 921,102,0,78,550
all seat-high bearer-high L y/12 3 3681,0,0,78,550 3681,102,0,78,550
all cut flight D y/12 0 43,162,-399,97,30 43,210,-399,97,30
all chain-lb sling-lb K x/2 4 1231,309,425,7,7 3671,309,425,7,7
all chain-lt sling-lt K x/2 4 1051,309,455,7,7 3491,309,455,7,7
all chain-rb sling-rb K x/2 4 1231,309,-425,7,7 3671,309,-425,7,7
all chain-rt sling-rt K x/2 4 1051,309,-455,7,7 3491,309,-455,7,7
all link master-link D z/2 4 3693,309,419,34,21 3693,309,431,34,21
"""
def draw(a,s):
    plates(Kit("reclaimed-steel-stair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-steel-stair",None,m),s,M,PLATES)
