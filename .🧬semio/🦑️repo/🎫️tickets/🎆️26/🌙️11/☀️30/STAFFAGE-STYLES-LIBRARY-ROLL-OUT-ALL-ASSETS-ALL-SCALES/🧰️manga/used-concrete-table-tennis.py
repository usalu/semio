"""🖋️ A worn concrete playing plate and perforated steel net span two tapered foot slabs."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-precast', 'coating-acrylic', 'paint-white', 'steel-net', 'concrete-footing', 'stainless-dowel', 'epdm-cap']
NOTES=text(*["A worn concrete playing plate and perforated steel net span two tapered foot slabs.","Eine abgenutzte Betonplatte und ein Lochblechnetz überspannen zwei konische Stützen."])
DECISIONS=bilingual_decisions([["Broken white lines, perforations and chipped edge.","Unterbrochene Linien, Lochung und bestoßene Kante."],["Court marks and bolt plates.","Spielfeldlinien und Schraubplatten."],["Two slab feet under a pale tabletop.","Zwei Plattenfüße unter hellem Tischblatt."],["Net, tabletop and buried foundations.","Netz, Tischplatte und Fundamente."]],["A worn concrete playing plate and perforated steel net span two tapered foot slabs.","Eine abgenutzte Betonplatte und ein Lochblechnetz überspannen zwei konische Stützen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plate table W y/12 0 0,700,0,1370,762 0,760,0,1370,762
all concrete-a footing-a W y/12 4 -780,-800,0,160,720 -780,0,0,160,720
all pedestal-a foot-a W y/13 0 -780,0,0,68,596 -780,690,0,60,510 -780,702,0,78,577
all concrete-b footing-b W y/12 4 780,-800,0,160,720 780,0,0,160,720
all pedestal-b foot-b W y/13 0 780,0,0,68,596 780,690,0,60,510 780,702,0,78,577
all mesh net K y/12 3 0,760,0,3,780.5 0,912.5,0,3,780.5
all line-0 table K y/12 2 0,759,-751,1360,8 0,761,-751,1360,8
50/100 plate-0 net W y/12 5 0,754,-751,35,22 0,769,-751,35,22
all line-1 table K y/12 2 0,759,751,1360,8 0,761,751,1360,8
50/100 plate-1 net W y/12 5 0,754,751,35,22 0,769,751,35,22
50 perforation-0 net W y/12 3 3.5,816,-720,0.5,7 3.5,865,-720,0.5,7
50 perforation-1 net W y/12 3 3.5,816,-682.105,0.5,7 3.5,865,-682.105,0.5,7
50 perforation-2 net W y/12 3 3.5,816,-644.211,0.5,7 3.5,865,-644.211,0.5,7
50 perforation-3 net W y/12 3 3.5,816,-606.316,0.5,7 3.5,865,-606.316,0.5,7
50 perforation-4 net W y/12 3 3.5,816,-568.421,0.5,7 3.5,865,-568.421,0.5,7
50 perforation-5 net W y/12 3 3.5,816,-530.526,0.5,7 3.5,865,-530.526,0.5,7
50 perforation-6 net W y/12 3 3.5,816,-492.632,0.5,7 3.5,865,-492.632,0.5,7
50 perforation-7 net W y/12 3 3.5,816,-454.737,0.5,7 3.5,865,-454.737,0.5,7
50 perforation-8 net W y/12 3 3.5,816,-416.842,0.5,7 3.5,865,-416.842,0.5,7
50 perforation-9 net W y/12 3 3.5,816,-378.947,0.5,7 3.5,865,-378.947,0.5,7
50 perforation-10 net W y/12 3 3.5,816,-341.053,0.5,7 3.5,865,-341.053,0.5,7
50 perforation-11 net W y/12 3 3.5,816,-303.158,0.5,7 3.5,865,-303.158,0.5,7
50 perforation-12 net W y/12 3 3.5,816,-265.263,0.5,7 3.5,865,-265.263,0.5,7
50 perforation-13 net W y/12 3 3.5,816,-227.368,0.5,7 3.5,865,-227.368,0.5,7
50 perforation-14 net W y/12 3 3.5,816,-189.474,0.5,7 3.5,865,-189.474,0.5,7
50 perforation-15 net W y/12 3 3.5,816,-151.579,0.5,7 3.5,865,-151.579,0.5,7
50 perforation-16 net W y/12 3 3.5,816,-113.684,0.5,7 3.5,865,-113.684,0.5,7
50 perforation-17 net W y/12 3 3.5,816,-75.789,0.5,7 3.5,865,-75.789,0.5,7
50 perforation-18 net W y/12 3 3.5,816,-37.895,0.5,7 3.5,865,-37.895,0.5,7
50 perforation-19 net W y/12 3 3.5,816,0,0.5,7 3.5,865,0,0.5,7
50 perforation-20 net W y/12 3 3.5,816,37.895,0.5,7 3.5,865,37.895,0.5,7
50 perforation-21 net W y/12 3 3.5,816,75.789,0.5,7 3.5,865,75.789,0.5,7
50 perforation-22 net W y/12 3 3.5,816,113.684,0.5,7 3.5,865,113.684,0.5,7
50 perforation-23 net W y/12 3 3.5,816,151.579,0.5,7 3.5,865,151.579,0.5,7
50 perforation-24 net W y/12 3 3.5,816,189.474,0.5,7 3.5,865,189.474,0.5,7
50 perforation-25 net W y/12 3 3.5,816,227.368,0.5,7 3.5,865,227.368,0.5,7
50 perforation-26 net W y/12 3 3.5,816,265.263,0.5,7 3.5,865,265.263,0.5,7
50 perforation-27 net W y/12 3 3.5,816,303.158,0.5,7 3.5,865,303.158,0.5,7
50 perforation-28 net W y/12 3 3.5,816,341.053,0.5,7 3.5,865,341.053,0.5,7
50 perforation-29 net W y/12 3 3.5,816,378.947,0.5,7 3.5,865,378.947,0.5,7
50 perforation-30 net W y/12 3 3.5,816,416.842,0.5,7 3.5,865,416.842,0.5,7
50 perforation-31 net W y/12 3 3.5,816,454.737,0.5,7 3.5,865,454.737,0.5,7
50 perforation-32 net W y/12 3 3.5,816,492.632,0.5,7 3.5,865,492.632,0.5,7
50 perforation-33 net W y/12 3 3.5,816,530.526,0.5,7 3.5,865,530.526,0.5,7
50 perforation-34 net W y/12 3 3.5,816,568.421,0.5,7 3.5,865,568.421,0.5,7
50 perforation-35 net W y/12 3 3.5,816,606.316,0.5,7 3.5,865,606.316,0.5,7
50 perforation-36 net W y/12 3 3.5,816,644.211,0.5,7 3.5,865,644.211,0.5,7
50 perforation-37 net W y/12 3 3.5,816,682.105,0.5,7 3.5,865,682.105,0.5,7
50 perforation-38 net W y/12 3 3.5,816,720,0.5,7 3.5,865,720,0.5,7
100 perforation-0 net W y/12 3 3.5,816,-720,0.5,7 3.5,865,-720,0.5,7
100 perforation-1 net W y/12 3 3.5,816,-644.211,0.5,7 3.5,865,-644.211,0.5,7
100 perforation-2 net W y/12 3 3.5,816,-568.421,0.5,7 3.5,865,-568.421,0.5,7
100 perforation-3 net W y/12 3 3.5,816,-492.632,0.5,7 3.5,865,-492.632,0.5,7
100 perforation-4 net W y/12 3 3.5,816,-416.842,0.5,7 3.5,865,-416.842,0.5,7
100 perforation-5 net W y/12 3 3.5,816,-341.053,0.5,7 3.5,865,-341.053,0.5,7
100 perforation-6 net W y/12 3 3.5,816,-265.263,0.5,7 3.5,865,-265.263,0.5,7
100 perforation-7 net W y/12 3 3.5,816,-189.474,0.5,7 3.5,865,-189.474,0.5,7
100 perforation-8 net W y/12 3 3.5,816,-113.684,0.5,7 3.5,865,-113.684,0.5,7
100 perforation-9 net W y/12 3 3.5,816,-37.895,0.5,7 3.5,865,-37.895,0.5,7
100 perforation-10 net W y/12 3 3.5,816,37.895,0.5,7 3.5,865,37.895,0.5,7
100 perforation-11 net W y/12 3 3.5,816,113.684,0.5,7 3.5,865,113.684,0.5,7
100 perforation-12 net W y/12 3 3.5,816,189.474,0.5,7 3.5,865,189.474,0.5,7
100 perforation-13 net W y/12 3 3.5,816,265.263,0.5,7 3.5,865,265.263,0.5,7
100 perforation-14 net W y/12 3 3.5,816,341.053,0.5,7 3.5,865,341.053,0.5,7
100 perforation-15 net W y/12 3 3.5,816,416.842,0.5,7 3.5,865,416.842,0.5,7
100 perforation-16 net W y/12 3 3.5,816,492.632,0.5,7 3.5,865,492.632,0.5,7
100 perforation-17 net W y/12 3 3.5,816,568.421,0.5,7 3.5,865,568.421,0.5,7
100 perforation-18 net W y/12 3 3.5,816,644.211,0.5,7 3.5,865,644.211,0.5,7
100 perforation-19 net W y/12 3 3.5,816,720,0.5,7 3.5,865,720,0.5,7
200 perforation-0 net W y/12 3 3.5,816,-720,0.5,7 3.5,865,-720,0.5,7
200 perforation-1 net W y/12 3 3.5,816,-540,0.5,7 3.5,865,-540,0.5,7
200 perforation-2 net W y/12 3 3.5,816,-360,0.5,7 3.5,865,-360,0.5,7
200 perforation-3 net W y/12 3 3.5,816,-180,0.5,7 3.5,865,-180,0.5,7
200 perforation-4 net W y/12 3 3.5,816,0,0.5,7 3.5,865,0,0.5,7
200 perforation-5 net W y/12 3 3.5,816,180,0.5,7 3.5,865,180,0.5,7
200 perforation-6 net W y/12 3 3.5,816,360,0.5,7 3.5,865,360,0.5,7
200 perforation-7 net W y/12 3 3.5,816,540,0.5,7 3.5,865,540,0.5,7
200 perforation-8 net W y/12 3 3.5,816,720,0.5,7 3.5,865,720,0.5,7
all centre table K y/12 2 0,759,0,1360,5 0,761,0,1360,5
50 scar table K y/12 0 1253.5,711,760,46.5,4 1253.5,724,760,46.5,4
"""
def draw(a,s):
    plates(Kit("used-concrete-table-tennis",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-concrete-table-tennis",None,m),s,M,PLATES)
