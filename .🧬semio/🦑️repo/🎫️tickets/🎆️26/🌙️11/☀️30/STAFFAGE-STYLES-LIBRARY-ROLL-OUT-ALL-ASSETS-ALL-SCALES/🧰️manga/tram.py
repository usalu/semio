"""🖋️ A sloped cab, bellows and suspended section sit below a jointed pantograph."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint', 'glass', 'interior-trim', 'steel-wheel', 'cast-iron', 'rubber', 'motor-steel', 'resistor-steel', 'carbon', 'pan-alloy']
NOTES=text(*["A sloped cab, bellows and suspended section sit below a jointed pantograph.","Unter dem Gelenkstromabnehmer liegen Schrägfront, Faltenbalg und schwebendes Mittelteil."])
DECISIONS=bilingual_decisions([["Plug doors, joint ribs, glazing and collector shoe.","Schwenkschiebetüren, Falten, Fenster und Schleifleiste."],["Dark window ribbons join the two modules.","Dunkle Fensterbänder verbinden beide Module."],["Body seams preserve the articulated joint.","Wagenfugen erhalten das Gelenk."],["Two modules and the raised collector read in silhouette.","Zwei Wagen und der Stromabnehmer bilden die Silhouette."]],["A sloped cab, bellows and suspended section sit below a jointed pantograph.","Unter dem Gelenkstromabnehmer liegen Schrägfront, Faltenbalg und schwebendes Mittelteil."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pan-end body-end K y/12 2 4445,318,0,4095,1165 4445,555,0,4095,1165
all roof-end body-end W y/12 0 4445,2825,0,4095,1190 4445,3100,0,4095,1190
all skirt-endr0 body-end W y/12 0 1925,535,-1155,1575,44 1925,1540,-1155,1575,44
all ribbon-endr0 body-end D x/12 1 350,2148,-1173,592,26 3500,2148,-1173,592,26
50/100/200 post-endr7780 body-end W y/12 0 1615.5,1530,-1183,35.5,18 1615.5,2840,-1183,35.5,18
50/100/200 post-endr9150 body-end W y/12 0 2985.5,1530,-1183,35.5,18 2985.5,2840,-1183,35.5,18
all skirt-endr1 body-end W y/12 0 6670,535,-1155,1870,44 6670,1540,-1155,1870,44
all ribbon-endr1 body-end D x/12 1 4800,2148,-1173,592,26 8540,2148,-1173,592,26
50/100/200 post-endr12230 body-end W y/12 0 6065.5,1530,-1183,35.5,18 6065.5,2840,-1183,35.5,18
50/100/200 post-endr13600 body-end W y/12 0 7435.5,1530,-1183,35.5,18 7435.5,2840,-1183,35.5,18
all skirt-endl0 body-end W y/12 0 4445,535,1155,4095,44 4445,1540,1155,4095,44
all ribbon-endl0 body-end D x/12 1 350,2148,1173,592,26 8540,2148,1173,592,26
50/100/200 post-endl7780 body-end W y/12 0 1615.5,1530,1183,35.5,18 1615.5,2840,1183,35.5,18
50/100/200 post-endl9150 body-end W y/12 0 2985.5,1530,1183,35.5,18 2985.5,2840,1183,35.5,18
50/100/200 post-endl10520 body-end W y/12 0 4355.5,1530,1183,35.5,18 4355.5,2840,1183,35.5,18
50/100/200 post-endl11890 body-end W y/12 0 5725.5,1530,1183,35.5,18 5725.5,2840,1183,35.5,18
50/100/200 post-endl13260 body-end W y/12 0 7095.5,1530,1183,35.5,18 7095.5,2840,1183,35.5,18
50/100/200 post-endl14630 body-end W y/12 0 8465.5,1530,1183,35.5,18 8465.5,2840,1183,35.5,18
all leaf-end0 door-a1 W y/12 0 3822.5,360,-1180,322.5,24 3822.5,2816,-1180,322.5,24
all light-end0 door-a1 D y/12 1 3819.5,1325,-1202.5,278.5,5.5 3819.5,2600,-1202.5,278.5,5.5
all leaf-end1 door-a2 W y/12 0 4472.5,360,-1180,322.5,24 4472.5,2816,-1180,322.5,24
all light-end1 door-a2 D y/12 1 4469.5,1325,-1202.5,278.5,5.5 4469.5,2600,-1202.5,278.5,5.5
all pan-mid body-mid K y/12 2 -3175,318,0,2825,1165 -3175,555,0,2825,1165
all roof-mid body-mid W y/12 0 -3175,2825,0,2825,1190 -3175,3100,0,2825,1190
all skirt-midr0 body-mid W y/12 0 -5000,535,-1155,1000,44 -5000,1540,-1155,1000,44
all ribbon-midr0 body-mid D x/12 1 -6000,2148,-1173,592,26 -4000,2148,-1173,592,26
50/100/200 post-midr1430 body-mid W y/12 0 -4734.5,1530,-1183,35.5,18 -4734.5,2840,-1183,35.5,18
all skirt-midr1 body-mid W y/12 0 -1525,535,-1155,1175,44 -1525,1540,-1155,1175,44
all ribbon-midr1 body-mid D x/12 1 -2700,2148,-1173,592,26 -350,2148,-1173,592,26
50/100/200 post-midr4730 body-mid W y/12 0 -1434.5,1530,-1183,35.5,18 -1434.5,2840,-1183,35.5,18
all skirt-midl0 body-mid W y/12 0 -3175,535,1155,2825,44 -3175,1540,1155,2825,44
all ribbon-midl0 body-mid D x/12 1 -6000,2148,1173,592,26 -350,2148,1173,592,26
50/100/200 post-midl1430 body-mid W y/12 0 -4734.5,1530,1183,35.5,18 -4734.5,2840,1183,35.5,18
50/100/200 post-midl2800 body-mid W y/12 0 -3364.5,1530,1183,35.5,18 -3364.5,2840,1183,35.5,18
50/100/200 post-midl4170 body-mid W y/12 0 -1994.5,1530,1183,35.5,18 -1994.5,2840,1183,35.5,18
50/100/200 post-midl5540 body-mid W y/12 0 -624.5,1530,1183,35.5,18 -624.5,2840,1183,35.5,18
all leaf-mid0 door-b1 W y/12 0 -3677.5,360,-1180,322.5,24 -3677.5,2816,-1180,322.5,24
all light-mid0 door-b1 D y/12 1 -3680.5,1325,-1202.5,278.5,5.5 -3680.5,2600,-1202.5,278.5,5.5
all leaf-mid1 door-b2 W y/12 0 -3027.5,360,-1180,322.5,24 -3027.5,2816,-1180,322.5,24
all light-mid1 door-b2 D y/12 1 -3030.5,1325,-1202.5,278.5,5.5 -3030.5,2600,-1202.5,278.5,5.5
all cab body-end W x/7 0 8460,1570,0,1240,1177 8990,1530,0,1180,1110 9450,1203,0,845,928
all windshield body-end D x/6 1 8570,2440,0,385,1150 8985,2246,0,346,1107 9390,1820,0,177,953
all tail body-mid W y/12 0 -5950,542,0,50,1140 -5950,2827,0,50,1140
all gangway gangway D y/12 5 0,501,0,356,1020 0,2920,0,356,1020
all fold30 gangway K y/12 5 -270,482,0,23,1103 -270,2980,0,23,1103
all fold208 gangway K y/12 5 -92,482,0,23,1103 -92,2980,0,23,1103
all fold391 gangway K y/12 5 91,482,0,23,1103 91,2980,0,23,1103
all fold570 gangway K y/12 5 270,482,0,23,1103 270,2980,0,23,1103
all wheel0r ws-f1 K z/2 3 6300,300,-821,322,322 6300,300,-673,322,322
all wheel0l ws-f1 K z/2 3 6300,300,673,322,322 6300,300,821,322,322
all wheel1r ws-f2 K z/2 3 8100,300,-821,322,322 8100,300,-673,322,322
all wheel1l ws-f2 K z/2 3 8100,300,673,322,322 8100,300,821,322,322
all wheel2r ws-r1 K z/2 3 1000,300,-821,322,322 1000,300,-673,322,322
all wheel2l ws-r1 K z/2 3 1000,300,673,322,322 1000,300,821,322,322
all wheel3r ws-r2 K z/2 3 2800,300,-821,322,322 2800,300,-673,322,322
all wheel3l ws-r2 K z/2 3 2800,300,673,322,322 2800,300,821,322,322
all roof-unit body-end L y/12 6 6940,3090,0,940,728 6940,3450,0,940,728
all resistor body-mid D y/12 7 -4090,3090,0,730,766 -4090,3310,0,730,766
all collector-base body-end W y/12 9 2620,3080,0,400,624 2620,3560,0,400,624
all arm-right pan-lower K x/2 9 2600,3550,-415,52,52 4362,4262,-415,52,52
all upper-right pan-upper W x/2 9 2600,4974,-415,44,44 4362,4262,-415,44,44
all arm-left pan-lower K x/2 9 2600,3550,415,52,52 4362,4262,415,52,52
all upper-left pan-upper W x/2 9 2600,4974,415,44,44 4362,4262,415,44,44
all shoe pan-head K y/12 8 2600,4950,0,54,973 2600,5000,0,54,973
50/100 roof-rib6130 body-end K z/2 6 6130,3457,-560,21,21 6130,3457,560,21,21
50/100 roof-rib6380 body-end K z/2 6 6380,3457,-560,21,21 6380,3457,560,21,21
50/100 roof-rib6630 body-end K z/2 6 6630,3457,-560,21,21 6630,3457,560,21,21
50/100 roof-rib6880 body-end K z/2 6 6880,3457,-560,21,21 6880,3457,560,21,21
50/100 roof-rib7130 body-end K z/2 6 7130,3457,-560,21,21 7130,3457,560,21,21
50/100 roof-rib7380 body-end K z/2 6 7380,3457,-560,21,21 7380,3457,560,21,21
"""
def draw(a,s):
    plates(Kit("tram",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tram",None,m),s,M,PLATES)
