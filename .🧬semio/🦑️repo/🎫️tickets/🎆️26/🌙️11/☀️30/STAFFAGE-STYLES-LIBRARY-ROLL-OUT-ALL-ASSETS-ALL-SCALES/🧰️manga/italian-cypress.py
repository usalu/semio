"""🖋️ A tightly fastigiate cypress rises in a narrow, flame-shaped column with folded vertical sprays."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["cypress-bark","cypress-foliage-sun","cypress-foliage-shade","cypress-wood"]
NOTES=text(*["A tightly fastigiate cypress rises in a narrow, flame-shaped column with folded vertical sprays.","Eine streng säulenförmige Zypresse steigt als schmale Flamme aus gefalteten senkrechten Trieben auf."])
DECISIONS=bilingual_decisions([["Ridged sprays break the tall light face.","Gerippte Triebe gliedern die hohe Lichtseite."],["Long tapering folds in the column.","Lange spitze Falten in der Säule."],["One dark edge and three rising facets.","Eine dunkle Kante und drei aufsteigende Facetten."],["A tapering evergreen spire.","Ein zugespitzter immergrüner Turm."]],["A tightly fastigiate cypress rises in a narrow, flame-shaped column with folded vertical sprays.","Eine streng säulenförmige Zypresse steigt als schmale Flamme aus gefalteten senkrechten Trieben auf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,320,290 0,500,0,200,180
all bole trunk-1 K y/2 0 0,450,0,210,190 0,2060,0,170,160
50 outer trunk-2 W y/2 2 20,810,0,180,220 25,1350,0,640,650 33,2620,10,1030,1040 39,5100,0,1316,1310 39,7630,0,1310,1300 17,9850,0,1190,1180 10,12410,0,940,930 0,14870,0,630,610 0,16910,0,250,240 0,18000,0,20,20
100 outer trunk-2 W y/2 2 20,820,0,190,220 25,1740,0,820,830 36,3540,0,1200,1180 39,6170,0,1316,1310 30,9360,0,1240,1230 10,12920,0,890,880 0,15770,0,470,460 0,18000,0,20,20
200 outer trunk-2 W y/2 2 20,820,0,190,220 30,2410,0,1020,1030 39,5830,0,1316,1310 30,9390,0,1230,1230 12,13430,0,810,800 0,16100,0,390,380 0,18000,0,20,20
500 outer trunk-2 W y/2 2 20,820,0,190,220 32,2760,0,1130,1120 39,6540,0,1316,1310 29,10380,0,1170,1160 10,14150,0,720,720 0,18000,0,22,22
all shadow-ridge spire K y/1.76 2 110,1040,120,190,180 350,1980,390,390,390 600,4130,660,600,590 690,6900,670,670,665 590,9870,580,545,580 430,12440,430,420,460 300,14340,290,295,295 110,16700,110,110,120 2,17950,2,12,12
50/100/200 fold spray-3-1 L y/1.55 1 380,4390,530,270,250 430,6670,660,480,470 410,9170,570,370,310 270,11380,360,120,150
50/100 flank spray-4-3 W y/1.52 1 -540,6180,-210,360,330 -690,8480,-300,430,490 -510,11170,-200,320,310 -270,13250,-110,70,90
50 base-spur spray-1-2 L y/1.64 1 170,1720,380,280,210 290,2880,550,480,440 300,4110,480,340,300 190,5370,280,110,80
50 west spray-2-4 W y/1.52 1 -430,3460,310,320,260 -610,5710,410,420,490 -550,7680,370,320,360 -290,9320,190,110,90
50 upper spray-6-2 W y/1.6 1 200,10280,300,340,290 220,12220,310,370,340 130,14490,200,210,220 40,15780,90,50,60
"""
def figure(k,s):
    plates(k,s,M,PLATES)

def draw(a,s):
    figure(Kit("italian-cypress",a,None),s)
def model(m,s):
    figure(Kit("italian-cypress",None,m),s)
