"""🖋️ Open timber treads on a central inked steel spine."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel', 'timber']
NOTES=text(*["Open timber treads on a central inked steel spine.","Offene Holzstufen auf mittigem Stahlholm."])
DECISIONS=bilingual_decisions([["Nosing battens and welded carrier plates.","Nasenleisten und geschweißte Trägerplatten."],["Brackets and paired rails.","Konsolen und beidseitige Geländer."],["Open risers and rail silhouette.","Offene Setzstufen und Geländerkontur."],["Sixteen steps on the diagonal spine.","Sechzehn Stufen über dem Diagonalholm."]],["Open timber treads on a central inked steel spine.","Offene Holzstufen auf mittigem Stahlholm."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot stringer D y/12 0 208,0,0,232,170 208,20,0,232,170
all web stringer D x/8 0 120,46,0,58,58 4450,2750,0,58,58
all tread-0 stringer W y/12 1 124,141.25,0,154,600 124,181.25,0,154,600
100 bracket-0 stringer D y/12 0 122.5,82.25,0,62.5,145 122.5,141.25,0,62.5,145
50 batten-0 stringer L y/12 1 15,111.25,0,15,550 15,141.25,0,15,550
all tread-1 stringer W y/12 1 404,322.5,0,154,600 404,362.5,0,154,600
100 bracket-1 stringer D y/12 0 402.5,263.5,0,62.5,145 402.5,322.5,0,62.5,145
50 batten-1 stringer L y/12 1 295,292.5,0,15,550 295,322.5,0,15,550
all tread-2 stringer W y/12 1 684,503.75,0,154,600 684,543.75,0,154,600
100 bracket-2 stringer D y/12 0 682.5,444.75,0,62.5,145 682.5,503.75,0,62.5,145
50 batten-2 stringer L y/12 1 575,473.75,0,15,550 575,503.75,0,15,550
all tread-3 stringer W y/12 1 964,685,0,154,600 964,725,0,154,600
100 bracket-3 stringer D y/12 0 962.5,626,0,62.5,145 962.5,685,0,62.5,145
50 batten-3 stringer L y/12 1 855,655,0,15,550 855,685,0,15,550
all tread-4 stringer W y/12 1 1244,866.25,0,154,600 1244,906.25,0,154,600
100 bracket-4 stringer D y/12 0 1242.5,807.25,0,62.5,145 1242.5,866.25,0,62.5,145
50 batten-4 stringer L y/12 1 1135,836.25,0,15,550 1135,866.25,0,15,550
all tread-5 stringer W y/12 1 1524,1047.5,0,154,600 1524,1087.5,0,154,600
100 bracket-5 stringer D y/12 0 1522.5,988.5,0,62.5,145 1522.5,1047.5,0,62.5,145
50 batten-5 stringer L y/12 1 1415,1017.5,0,15,550 1415,1047.5,0,15,550
all tread-6 stringer W y/12 1 1804,1228.75,0,154,600 1804,1268.75,0,154,600
100 bracket-6 stringer D y/12 0 1802.5,1169.75,0,62.5,145 1802.5,1228.75,0,62.5,145
50 batten-6 stringer L y/12 1 1695,1198.75,0,15,550 1695,1228.75,0,15,550
all tread-7 stringer W y/12 1 2084,1410,0,154,600 2084,1450,0,154,600
100 bracket-7 stringer D y/12 0 2082.5,1351,0,62.5,145 2082.5,1410,0,62.5,145
50 batten-7 stringer L y/12 1 1975,1380,0,15,550 1975,1410,0,15,550
all tread-8 stringer W y/12 1 2364,1591.25,0,154,600 2364,1631.25,0,154,600
100 bracket-8 stringer D y/12 0 2362.5,1532.25,0,62.5,145 2362.5,1591.25,0,62.5,145
50 batten-8 stringer L y/12 1 2255,1561.25,0,15,550 2255,1591.25,0,15,550
all tread-9 stringer W y/12 1 2644,1772.5,0,154,600 2644,1812.5,0,154,600
100 bracket-9 stringer D y/12 0 2642.5,1713.5,0,62.5,145 2642.5,1772.5,0,62.5,145
50 batten-9 stringer L y/12 1 2535,1742.5,0,15,550 2535,1772.5,0,15,550
all tread-10 stringer W y/12 1 2924,1953.75,0,154,600 2924,1993.75,0,154,600
100 bracket-10 stringer D y/12 0 2922.5,1894.75,0,62.5,145 2922.5,1953.75,0,62.5,145
50 batten-10 stringer L y/12 1 2815,1923.75,0,15,550 2815,1953.75,0,15,550
all tread-11 stringer W y/12 1 3204,2135,0,154,600 3204,2175,0,154,600
100 bracket-11 stringer D y/12 0 3202.5,2076,0,62.5,145 3202.5,2135,0,62.5,145
50 batten-11 stringer L y/12 1 3095,2105,0,15,550 3095,2135,0,15,550
all tread-12 stringer W y/12 1 3484,2316.25,0,154,600 3484,2356.25,0,154,600
100 bracket-12 stringer D y/12 0 3482.5,2257.25,0,62.5,145 3482.5,2316.25,0,62.5,145
50 batten-12 stringer L y/12 1 3375,2286.25,0,15,550 3375,2316.25,0,15,550
all tread-13 stringer W y/12 1 3764,2497.5,0,154,600 3764,2537.5,0,154,600
100 bracket-13 stringer D y/12 0 3762.5,2438.5,0,62.5,145 3762.5,2497.5,0,62.5,145
50 batten-13 stringer L y/12 1 3655,2467.5,0,15,550 3655,2497.5,0,15,550
all tread-14 stringer W y/12 1 4044,2678.75,0,154,600 4044,2718.75,0,154,600
100 bracket-14 stringer D y/12 0 4042.5,2619.75,0,62.5,145 4042.5,2678.75,0,62.5,145
50 batten-14 stringer L y/12 1 3935,2648.75,0,15,550 3935,2678.75,0,15,550
all tread-15 stringer W y/12 1 4324,2860,0,154,600 4324,2900,0,154,600
100 bracket-15 stringer D y/12 0 4322.5,2801,0,62.5,145 4322.5,2860,0,62.5,145
50 batten-15 stringer L y/12 1 4215,2830,0,15,550 4215,2860,0,15,550
all post-0-0 stringer K y/2 0 28,181.25,-574,14,14 28,1136.25,-574,14,14
all post-0-4 stringer K y/2 0 1148,906.25,-574,14,14 1148,1861.25,-574,14,14
all post-0-8 stringer K y/2 0 2268,1631.25,-574,14,14 2268,2586.25,-574,14,14
all post-0-12 stringer K y/2 0 3388,2356.25,-574,14,14 3388,3311.25,-574,14,14
all post-0-15 stringer K y/2 0 4228,2900,-574,14,14 4228,3855,-574,14,14
all rail-0 stringer D x/2 0 0,1117,-574,16,16 4470,3970,-574,16,16
all post-1-0 stringer K y/2 0 28,181.25,574,14,14 28,1136.25,574,14,14
all post-1-4 stringer K y/2 0 1148,906.25,574,14,14 1148,1861.25,574,14,14
all post-1-8 stringer K y/2 0 2268,1631.25,574,14,14 2268,2586.25,574,14,14
all post-1-12 stringer K y/2 0 3388,2356.25,574,14,14 3388,3311.25,574,14,14
all post-1-15 stringer K y/2 0 4228,2900,574,14,14 4228,3855,574,14,14
all rail-1 stringer D x/2 0 0,1117,574,16,16 4470,3970,574,16,16
"""
def draw(a,s):
    plates(Kit("stair-flight",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("stair-flight",None,m),s,M,PLATES)
