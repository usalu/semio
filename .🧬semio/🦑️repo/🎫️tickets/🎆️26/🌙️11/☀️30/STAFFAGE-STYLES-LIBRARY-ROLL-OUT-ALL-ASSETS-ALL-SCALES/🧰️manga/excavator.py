"""🖋️ A tracked hydraulic excavator has a kinked boom and a hooked digging bucket."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint-steel', 'wear-steel', 'track-steel', 'cast-iron', 'glass', 'chrome', 'exhaust-steel', 'engine-metal']
NOTES=text(*["A tracked hydraulic excavator has a kinked boom and a hooked digging bucket.","Ein Raupenbagger trägt einen gekröpften Ausleger und einen tiefen Löffel."])
DECISIONS=bilingual_decisions([["Track rollers, cylinder rods and bucket teeth","Laufrollen, Kolbenstangen und Löffelzähne"],["Cab glass and articulated linkage","Kabinenglas und Gelenkgetriebe"],["Twin tracks and bent boom","Doppelraupe und geknickter Ausleger"],["Tracked silhouette with digging bucket","Raupenkontur mit Tieflöffel"]],["A tracked hydraulic excavator has a kinked boom and a hooked digging bucket.","Ein Raupenbagger trägt einen gekröpften Ausleger und einen tiefen Löffel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all track-0 undercarriage D x/5 2 -2190,425,-1175,180,295 -1890,425,-1175,425,315 1820,425,-1175,425,315 2120,425,-1175,170,295
100 roller-00 undercarriage L z/2 3 -1610,389,-1486,230,230 -1610,389,-1495,230,230
100 roller-01 undercarriage L z/2 3 -972,389,-1486,230,230 -972,389,-1495,230,230
100 roller-02 undercarriage L z/2 3 -334,389,-1486,230,230 -334,389,-1495,230,230
100 roller-03 undercarriage L z/2 3 304,389,-1486,230,230 304,389,-1495,230,230
100 roller-04 undercarriage L z/2 3 942,389,-1486,230,230 942,389,-1495,230,230
100 roller-05 undercarriage L z/2 3 1580,389,-1486,230,230 1580,389,-1495,230,230
all track-2 undercarriage D x/5 2 -2190,425,1175,180,295 -1890,425,1175,425,315 1820,425,1175,425,315 2120,425,1175,170,295
100 roller-20 undercarriage L z/2 3 -1610,389,1486,230,230 -1610,389,1495,230,230
100 roller-21 undercarriage L z/2 3 -972,389,1486,230,230 -972,389,1495,230,230
100 roller-22 undercarriage L z/2 3 -334,389,1486,230,230 -334,389,1495,230,230
100 roller-23 undercarriage L z/2 3 304,389,1486,230,230 304,389,1495,230,230
100 roller-24 undercarriage L z/2 3 942,389,1486,230,230 942,389,1495,230,230
100 roller-25 undercarriage L z/2 3 1580,389,1486,230,230 1580,389,1495,230,230
all slew slew-ring K y/2 3 0,810,0,877,877 0,1080,0,877,877
all deck upper W y/12 0 -780,1060,0,1850,1420 -780,1560,0,1850,1420
all counterweight counterweight L x/4 0 -2830,1670,0,430,990 -2540,1700,0,540,1355 -1660,1700,0,540,1370
all house engine W y/7 0 -1222.5,1510,-15,777.5,1255 -1222.5,2430,-15,777.5,1255
all cab upper W y/6 0 365.5,1500,892,744.5,498 365.5,3240,892,744.5,498
all glazing upper L y/5 4 356.5,2070,1391,631.5,6 356.5,3100,1391,631.5,6
all windshield upper L y/5 4 1103,2070,890.5,11,429.5 1103,3060,890.5,11,429.5
all gooseneck boom W x/5 0 150,1920,0,204,290 1020,2650,0,322,315 2320,3470,0,295,310 3040,3675,0,260,301 5506,3870,0,192,226
all stick stick L y/5 0 6010,1014,0,130,220 5910,1760,0,192,242 5506,3870,0,232,274 5350,4590,0,160,197 5310,4840,0,56,112
all bucket bucket D y/4 1 5650,-258,0,170,540 5980,10,0,510,590 6210,294,0,440,580 6190,695,0,277,560 6010,1014,0,128,280
50 tooth-0 bucket W x/2 1 5465,-253,-435,37,37 5810,-110,-435,37,37
50 tooth-1 bucket W x/2 1 5465,-253,-220,37,37 5810,-110,-220,37,37
50 tooth-2 bucket W x/2 1 5465,-253,-5,37,37 5810,-110,-5,37,37
50 tooth-3 bucket W x/2 1 5465,-253,210,37,37 5810,-110,210,37,37
50 tooth-4 bucket W x/2 1 5465,-253,425,37,37 5810,-110,425,37,37
all boom-cyl boom-cyl L y/2 0 552,1200,0,112,112 1160,1991,0,112,112
all boom-rod boom-rod W y/2 5 1160,1991,0,65,65 2330,3505,0,65,65
all stick-cyl stick-cyl L x/2 0 2654,3811,0,94,94 3821,4150,0,94,94
all stick-rod stick-rod W x/2 5 3821,4150,0,52,52 5270,4570,0,52,52
all bucket-cyl bucket-cyl L y/2 0 6261,3027,0,72,72 6101,3721,0,72,72
all bucket-rod bucket-rod W y/2 5 6619,1468,0,44,44 6261,3027,0,44,44
all idler-link idler-link L x/2 0 5979,1475,0,70,70 6619,1468,0,70,70
all bucket-link bucket-link L y/2 0 6265,735,0,65,65 6619,1468,0,65,65
"""
def draw(a,s):
    plates(Kit("excavator",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("excavator",None,m),s,M,PLATES)
