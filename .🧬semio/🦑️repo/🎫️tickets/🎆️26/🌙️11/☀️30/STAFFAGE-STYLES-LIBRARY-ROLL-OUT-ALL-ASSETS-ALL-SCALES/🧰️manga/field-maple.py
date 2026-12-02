"""🖋️ Three main stems carry an unevenly rounded crown; one low lateral branch projects beyond the trunk."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["maple-bark","maple-bark-young","maple-leaf-sun","maple-leaf-shade","maple-wood"]
NOTES=text(*["Three main stems carry an unevenly rounded crown; one low lateral branch projects beyond the trunk.","Drei Haupttriebe tragen eine ungleichmäßig gerundete Krone mit tiefem Seitenast."])
DECISIONS=bilingual_decisions([["Split bole and angular lobed leaves.","Geteilter Stamm und eckig gelappte Blätter."],["A low lateral bough sets the maple apart.","Ein tiefer Seitenast prägt die Gestalt."],["Crown clusters merge toward the top.","Kronengruppen schließen sich zum Wipfel."],["A rounded sign with a forked base.","Runde Kronenform über gegabelter Basis."]],["Three main stems carry an unevenly rounded crown; one low lateral branch projects beyond the trunk.","Drei Haupttriebe tragen eine ungleichmäßig gerundete Krone mit tiefem Seitenast."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,320,300 10,320,0,210,190
all stem stem W y/2 0 10,280,0,215,198 40,1960,10,160,150
all core fol-core-high W y/2 2 120,4520,-300,1760,1690 100,6540,-480,2770,2530 50,8350,-500,2140,2160 130,9330,-570,790,920
all cap fol-top W y/2 2 160,7880,-540,870,960 100,8940,-590,1610,1470 50,9730,-600,1060,1020 100,10250,-610,200,210
all front fol-limb-low K y/2 3 -540,1960,2100,660,550 -620,3100,2480,1400,1270 -690,4330,2390,1160,1070 -560,4870,2210,500,530
all left fol-limb-b1 W y/2.1 2 -2720,3530,-900,690,780 -2820,4830,-930,1170,1360 -2730,6110,-860,1020,1130 -2520,6850,-800,380,450
all right fol-limb-a1 W y/2.1 2 2850,3800,660,840,740 2920,5150,660,1350,1440 2850,6260,600,1090,1200 2590,7120,510,440,470
all rear fol-limb-c1 K y/2 3 -1020,4020,-2360,710,720 -1090,5510,-2550,1480,1390 -1060,6670,-2440,1190,1200 -890,7250,-2300,640,590
50/100/200 rear-light fol-limb-c1 W y/1.88 2 -1100,5560,-2530,1130,1090 -1150,6720,-2520,1240,1180 -960,7740,-2370,430,480
50/100/200 flank fol-limb-b2 L y/2 2 -2030,5490,1630,880,790 -2170,6850,1750,1340,1360 -2060,7870,1710,1090,1070 -1920,8650,1580,440,430
50/100 shelf fol-limb-a2 W y/2.2 2 1220,5680,2320,820,790 1290,6770,2400,1150,1250 1220,7770,2290,830,940 1080,8260,2210,340,330
50 upper fol-limb-c2 L y/1.8 2 1470,6750,-1470,640,650 1540,7770,-1560,1080,960 1290,8910,-1480,460,540
200 band fol-core-low K y/2 3 30,2630,-110,1080,1090 100,3860,-180,2280,2170 100,4810,-190,1720,1780
500 dome fol-core-low W y/2 2 40,2860,-120,1450,1490 50,4880,-170,3340,3020 60,6470,-250,2980,2760 -50,8310,-420,1570,1650
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    for tag,tip in (("stem-a",(1.23,6.31,.86)),("stem-b",(-1.43,6.14,.42)),("stem-c",(.23,7.63,-.59))):
        k.cone("leader-"+tag,tag,"black",k.frames[tag]["o"],tip,.13,.041,z=0,material=M[4],role="body")
    for tag in (("low","a1","a2","b1","b2","c1","c2","c3") if s=="50" else ("low","a1","b1","b2","c1") if s=="100" else ("low","a1","b1")):
        b="limb-"+tag;k.cone("spur-"+tag,b,"black",k.frames[b]["o"],k.frames["fol-"+b]["o"],.10,.04,z=0,material=M[4],role="body")
def draw(a,s):
    figure(Kit("field-maple",a,None),s)
def model(m,s):
    figure(Kit("field-maple",None,m),s)
