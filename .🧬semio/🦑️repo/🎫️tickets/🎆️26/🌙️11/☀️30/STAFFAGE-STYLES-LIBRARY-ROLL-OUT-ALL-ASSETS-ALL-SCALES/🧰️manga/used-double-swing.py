"""🖋️ Two timber trestles carry a flat rubber swing and a barred cradle over hollowed gravel."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pine-weathered', 'steel-galvanised-weathered', 'steel-chain-worn', 'epdm-seat-black', 'epdm-cradle-faded', 'aluminium-core', 'gravel-round-2-8']
NOTES=text(*["Two timber trestles carry a flat rubber swing and a barred cradle over hollowed gravel.","Zwei Holzböcke tragen Brett- und Korbschaukel über der Kiesmulde."])
DECISIONS=bilingual_decisions([["Hangers, cradle rails and post shoes.","Aufhängungen, Korbholme und Pfostenschuhe."],["Seat frames, hanger collars and the gravel hollow.","Sitzrahmen, Aufhängeringen und Kiesmulde."],["Two seats with separate chain pairs.","Zwei Sitze an getrennten Kettenpaaren."],["Trestles, beam and swing outlines.","Böcke, Balken und Sitzkonturen."]],["Two timber trestles carry a flat rubber swing and a barred cradle over hollowed gravel.","Zwei Holzböcke tragen Brett- und Korbschaukel über der Kiesmulde."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all leg-back-1470 leg-back W y/2 0 -850,0,-1470,60,60 0,2410,-1470,60,60
50/100 shoeleg-back-1470 leg-back K y/6 1 -850,-85,-1470,74,74 -816,118,-1470,62,64
all leg-front-1470 leg-front W y/2 0 850,0,-1470,60,60 0,2410,-1470,60,60
50/100 shoeleg-front-1470 leg-front K y/6 1 850,-85,-1470,74,74 816,118,-1470,62,64
all tie-1470 tie W x/5 0 -535,983,-1470,40,40 535,983,-1470,40,40
all leg-back1470 leg-back W y/2 0 -850,0,1470,60,60 0,2410,1470,60,60
50/100 shoeleg-back1470 leg-back K y/6 1 -850,-85,1470,74,74 -816,118,1470,62,64
all leg-front1470 leg-front W y/2 0 850,0,1470,60,60 0,2410,1470,60,60
50/100 shoeleg-front1470 leg-front K y/6 1 850,-85,1470,74,74 816,118,1470,62,64
all tie1470 tie W x/5 0 -535,983,1470,40,40 535,983,1470,40,40
all top beam W z/2 0 0,2410,-1650,70,70 0,2410,1650,70,70
all hangerflat-1 beam K z/2 1 0,2410,297,83,90 0,2410,323,83,90
all chainflat-1 chain-flat-r K y/2 2 0,440,352,8,8 0,2310,310,8,8
all hangerflat1 beam K z/2 1 0,2410,837,83,90 0,2410,863,83,90
all chainflat1 chain-flat-l K y/2 2 0,440,808,8,8 0,2310,850,8,8
all hangercradle-1 beam K z/2 1 0,2410,-828,83,90 0,2410,-802,83,90
all chaincradle-1 chain-cradle-r K y/2 2 0,840,-773,8,8 0,2310,-815,8,8
all cradle-front-1 seat-cradle K y/2 4 85,464,-745,15,15 108,838,-773,15,15
all cradle-back-1 seat-cradle K y/2 4 -85,464,-745,15,15 -108,838,-773,15,15
all side-rail-1 seat-cradle W x/2 4 -110,833,-773,18,18 110,833,-773,18,18
all hangercradle1 beam K z/2 1 0,2410,-358,83,90 0,2410,-332,83,90
all chaincradle1 chain-cradle-l K y/2 2 0,840,-387,8,8 0,2310,-345,8,8
all cradle-front1 seat-cradle K y/2 4 85,464,-415,15,15 108,838,-387,15,15
all cradle-back1 seat-cradle K y/2 4 -85,464,-415,15,15 -108,838,-387,15,15
all side-rail1 seat-cradle W x/2 4 -110,833,-387,18,18 110,833,-387,18,18
all flat-seat seat-flat K y/12 3 0,400,580,92,239 0,440,580,92,239
all basket-base seat-cradle W y/6 4 0,436,-580,103,170 0,483,-580,118,184
all guard-108 seat-cradle W z/2 4 -108,835,-779,19,19 -108,835,-381,19,19
all guard108 seat-cradle W z/2 4 108,835,-779,19,19 108,835,-381,19,19
all foundation-850-minus-1470 ground W y/12 6 -850,-150,-1470,200,200 -850,-8,-1470,200,200
all foundation850-minus-1470 ground W y/12 6 850,-150,-1470,200,200 850,-8,-1470,200,200
all foundation-850-plus-1470 ground W y/12 6 -850,-150,1470,200,200 -850,-8,1470,200,200
all foundation850-plus-1470 ground W y/12 6 850,-150,1470,200,200 850,-8,1470,200,200
50/100/200 hollow surfacing L y/2 6 0,-85,580,358,248 0,-55,580,510,325
50 gravel-240 surfacing K y/2 6 -240,-53,540,13,9 -240,-48,540,10,7
50 gravel-115 surfacing K y/2 6 -115,-53,571.25,13,9 -115,-48,571.25,10,7
50 gravel40 surfacing K y/2 6 40,-53,610,13,9 40,-48,610,10,7
50 gravel170 surfacing K y/2 6 170,-53,642.5,13,9 170,-48,642.5,10,7
50 gravel290 surfacing K y/2 6 290,-53,672.5,13,9 290,-48,672.5,10,7
"""
def draw(a,s):
    plates(Kit("used-double-swing",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-double-swing",None,m),s,M,PLATES)
