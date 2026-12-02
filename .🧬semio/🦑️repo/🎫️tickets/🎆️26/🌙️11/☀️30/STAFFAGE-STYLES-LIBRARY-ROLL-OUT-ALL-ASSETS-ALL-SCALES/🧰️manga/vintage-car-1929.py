"""🖋️ Upright glass, a fabric saloon roof and separate crescent wings flank the louvred bonnet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint', 'fabric-roof', 'glass', 'rubber', 'steel-rim', 'nickel-plate', 'cast-iron', 'exhaust-steel', 'engine-metal', 'upholstery']
NOTES=text(*["Upright glass, a fabric saloon roof and separate crescent wings flank the louvred bonnet.","Steile Scheiben, Stoffdach und freie Kotflügel rahmen die geschlitzte Haube."])
DECISIONS=bilingual_decisions([["Spoked wheels, running boards and bonnet louvers.","Speichenräder, Trittbretter und Haubenschlitze."],["Bright hubcaps and the spare identify the flanks.","Helle Naben und das Ersatzrad gliedern die Flanken."],["Upright cab and raised wings.","Steiles Fahrerhaus und hochgezogene Kotflügel."],["Long bonnet and high fabric roof.","Lange Haube und hohes Stoffdach."]],["Upright glass, a fabric saloon roof and separate crescent wings flank the louvred bonnet.","Steile Scheiben, Stoffdach und freie Kotflügel rahmen die geschlitzte Haube."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all body chassis W x/6 0 -2130,785,0,208,456 -1800,810,0,323,607 -230,815,0,333,619 312,799,0,278,575 1725,756,0,176,405
all roof chassis K x/7 1 -1930,1510,0,66,506 -1680,1605,0,95,590 -243,1612,0,88,605 85,1578,0,65,568
all glasshouse chassis L x/8 2 -1900,1283,0,221,482 -1610,1331,0,258,563 -208,1346,0,248,573 84,1307,0,243,539
all pillar-r120 chassis K y/12 0 -1553.5,1060,-555,26.5,23 -1553.5,1565,-555,26.5,23
all pillar-r803 chassis K y/12 0 -870.5,1060,-555,26.5,23 -870.5,1565,-555,26.5,23
all pillar-r1540 chassis K y/12 0 -133.5,1060,-555,26.5,23 -133.5,1565,-555,26.5,23
all board-r chassis K y/12 3 45,363,-733,1170,109 45,422,-733,1170,109
all tyre-rr wheel-r K z/2 3 -1500,370,-779,370,370 -1500,370,-623,370,370
all dish-rr wheel-r W z/2 4 -1500,370,-785,239,239 -1500,370,-617,239,239
all hub-rr wheel-r K z/2 5 -1500,370,-791,66,66 -1500,370,-611,66,66
50/100 spoke-rr0 wheel-r K x/2 4 -1500,370,-787,9,9 -1285,370,-787,9,9
50/100 spoke-rr1 wheel-r K x/2 4 -1500,370,-787,9,9 -1347.972,522.028,-787,9,9
50/100 spoke-rr2 wheel-r K y/2 4 -1500,370,-787,9,9 -1500,585,-787,9,9
50/100 spoke-rr3 wheel-r K x/2 4 -1652.028,522.028,-787,9,9 -1500,370,-787,9,9
50/100 spoke-rr4 wheel-r K x/2 4 -1715,370,-787,9,9 -1500,370,-787,9,9
50/100 spoke-rr5 wheel-r K x/2 4 -1652.028,217.972,-787,9,9 -1500,370,-787,9,9
50/100 spoke-rr6 wheel-r K y/2 4 -1500,155,-787,9,9 -1500,370,-787,9,9
50/100 spoke-rr7 wheel-r K y/2 4 -1347.972,217.972,-787,9,9 -1500,370,-787,9,9
all wing-rr chassis W x/4 0 -1989,467,-686,17,93 -1876,679,-699,22,121 -1610,788,-702,27,146 -1361,774,-702,25,148 -1138,650,-695,23,125 -1010,475,-681,17,104
all tyre-rf wheel-f K z/2 3 1700,370,-779,370,370 1700,370,-623,370,370
all dish-rf wheel-f W z/2 4 1700,370,-785,239,239 1700,370,-617,239,239
all hub-rf wheel-f K z/2 5 1700,370,-791,66,66 1700,370,-611,66,66
50/100 spoke-rf0 wheel-f K x/2 4 1700,370,-787,9,9 1915,370,-787,9,9
50/100 spoke-rf1 wheel-f K x/2 4 1700,370,-787,9,9 1852.028,522.028,-787,9,9
50/100 spoke-rf2 wheel-f K y/2 4 1700,370,-787,9,9 1700,585,-787,9,9
50/100 spoke-rf3 wheel-f K x/2 4 1547.972,522.028,-787,9,9 1700,370,-787,9,9
50/100 spoke-rf4 wheel-f K x/2 4 1485,370,-787,9,9 1700,370,-787,9,9
50/100 spoke-rf5 wheel-f K x/2 4 1547.972,217.972,-787,9,9 1700,370,-787,9,9
50/100 spoke-rf6 wheel-f K y/2 4 1700,155,-787,9,9 1700,370,-787,9,9
50/100 spoke-rf7 wheel-f K y/2 4 1852.028,217.972,-787,9,9 1700,370,-787,9,9
all wing-rf chassis W x/4 0 1211,467,-686,17,93 1324,679,-699,22,121 1590,788,-702,27,146 1839,774,-702,25,148 2062,650,-695,23,125 2190,475,-681,17,104
50/100 vent-r0 chassis K y/2 0 704,908,-433,10,10 673,1045,-429,10,10
50/100 vent-r1 chassis K y/2 0 772,908,-433,10,10 741,1045,-429,10,10
50/100 vent-r2 chassis K y/2 0 840,908,-433,10,10 809,1045,-429,10,10
50/100 vent-r3 chassis K y/2 0 908,908,-433,10,10 877,1045,-429,10,10
50/100 vent-r4 chassis K y/2 0 976,908,-433,10,10 945,1045,-429,10,10
50/100 vent-r5 chassis K y/2 0 1044,908,-433,10,10 1013,1045,-429,10,10
50/100 vent-r6 chassis K y/2 0 1112,908,-433,10,10 1081,1045,-429,10,10
50/100 vent-r7 chassis K y/2 0 1180,908,-433,10,10 1149,1045,-429,10,10
50/100 vent-r8 chassis K y/2 0 1248,908,-433,10,10 1217,1045,-429,10,10
50/100 vent-r9 chassis K y/2 0 1316,908,-433,10,10 1285,1045,-429,10,10
all headlight-r chassis W x/2 5 1680,892,-581,77,79 1840,889,-581,93,93
all pillar-l120 chassis K y/12 0 -1553.5,1060,555,26.5,23 -1553.5,1565,555,26.5,23
all pillar-l803 chassis K y/12 0 -870.5,1060,555,26.5,23 -870.5,1565,555,26.5,23
all pillar-l1540 chassis K y/12 0 -133.5,1060,555,26.5,23 -133.5,1565,555,26.5,23
all board-l chassis K y/12 3 45,363,733,1170,109 45,422,733,1170,109
all tyre-lr wheel-r K z/2 3 -1500,370,623,370,370 -1500,370,779,370,370
all dish-lr wheel-r W z/2 4 -1500,370,617,239,239 -1500,370,785,239,239
all hub-lr wheel-r K z/2 5 -1500,370,611,66,66 -1500,370,791,66,66
50/100 spoke-lr0 wheel-r K x/2 4 -1500,370,787,9,9 -1285,370,787,9,9
50/100 spoke-lr1 wheel-r K x/2 4 -1500,370,787,9,9 -1347.972,522.028,787,9,9
50/100 spoke-lr2 wheel-r K y/2 4 -1500,370,787,9,9 -1500,585,787,9,9
50/100 spoke-lr3 wheel-r K x/2 4 -1652.028,522.028,787,9,9 -1500,370,787,9,9
50/100 spoke-lr4 wheel-r K x/2 4 -1715,370,787,9,9 -1500,370,787,9,9
50/100 spoke-lr5 wheel-r K x/2 4 -1652.028,217.972,787,9,9 -1500,370,787,9,9
50/100 spoke-lr6 wheel-r K y/2 4 -1500,155,787,9,9 -1500,370,787,9,9
50/100 spoke-lr7 wheel-r K y/2 4 -1347.972,217.972,787,9,9 -1500,370,787,9,9
all wing-lr chassis W x/4 0 -1989,467,686,17,93 -1876,679,699,22,121 -1610,788,702,27,146 -1361,774,702,25,148 -1138,650,695,23,125 -1010,475,681,17,104
all tyre-lf wheel-f K z/2 3 1700,370,623,370,370 1700,370,779,370,370
all dish-lf wheel-f W z/2 4 1700,370,617,239,239 1700,370,785,239,239
all hub-lf wheel-f K z/2 5 1700,370,611,66,66 1700,370,791,66,66
50/100 spoke-lf0 wheel-f K x/2 4 1700,370,787,9,9 1915,370,787,9,9
50/100 spoke-lf1 wheel-f K x/2 4 1700,370,787,9,9 1852.028,522.028,787,9,9
50/100 spoke-lf2 wheel-f K y/2 4 1700,370,787,9,9 1700,585,787,9,9
50/100 spoke-lf3 wheel-f K x/2 4 1547.972,522.028,787,9,9 1700,370,787,9,9
50/100 spoke-lf4 wheel-f K x/2 4 1485,370,787,9,9 1700,370,787,9,9
50/100 spoke-lf5 wheel-f K x/2 4 1547.972,217.972,787,9,9 1700,370,787,9,9
50/100 spoke-lf6 wheel-f K y/2 4 1700,155,787,9,9 1700,370,787,9,9
50/100 spoke-lf7 wheel-f K y/2 4 1852.028,217.972,787,9,9 1700,370,787,9,9
all wing-lf chassis W x/4 0 1211,467,686,17,93 1324,679,699,22,121 1590,788,702,27,146 1839,774,702,25,148 2062,650,695,23,125 2190,475,681,17,104
50/100 vent-l0 chassis K y/2 0 704,908,433,10,10 673,1045,429,10,10
50/100 vent-l1 chassis K y/2 0 772,908,433,10,10 741,1045,429,10,10
50/100 vent-l2 chassis K y/2 0 840,908,433,10,10 809,1045,429,10,10
50/100 vent-l3 chassis K y/2 0 908,908,433,10,10 877,1045,429,10,10
50/100 vent-l4 chassis K y/2 0 976,908,433,10,10 945,1045,429,10,10
50/100 vent-l5 chassis K y/2 0 1044,908,433,10,10 1013,1045,429,10,10
50/100 vent-l6 chassis K y/2 0 1112,908,433,10,10 1081,1045,429,10,10
50/100 vent-l7 chassis K y/2 0 1180,908,433,10,10 1149,1045,429,10,10
50/100 vent-l8 chassis K y/2 0 1248,908,433,10,10 1217,1045,429,10,10
50/100 vent-l9 chassis K y/2 0 1316,908,433,10,10 1285,1045,429,10,10
all headlight-l chassis W x/2 5 1680,892,581,77,79 1840,889,581,93,93
all bonnet chassis W x/6 0 3,952,0,178,529 414,954,0,184,461 1730,908,0,178,425
all radiator chassis D y/12 5 1760,567,0,50,422 1760,1090,0,50,422
all back-bumper chassis L y/12 5 -2172,416,0,53,768 -2172,485,0,53,768
all front-bumper chassis L y/12 5 2179.5,420,0,45.5,780 2179.5,485,0,45.5,780
all spare chassis K z/2 3 244,797,-790,306,306 244,797,-672,306,306
all spare-centre chassis W z/2 4 244,797,-798,184,184 244,797,-786,184,184
"""
def draw(a,s):
    plates(Kit("vintage-car-1929",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("vintage-car-1929",None,m),s,M,PLATES)
