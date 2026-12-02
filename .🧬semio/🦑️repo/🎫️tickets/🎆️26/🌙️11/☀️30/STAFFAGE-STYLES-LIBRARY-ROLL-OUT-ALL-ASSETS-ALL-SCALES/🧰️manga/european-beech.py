"""🖋️ A smooth pale bole disappears into the high oval canopy, with sweeping lower branches and overlapping leafy scallops."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["beech-bark","beech-wood","beech-leaf-sun","beech-leaf-shade"]
NOTES=text(*["A smooth pale bole disappears into the high oval canopy, with sweeping lower branches and overlapping leafy scallops.","Ein glatter heller Stamm geht in die hohe ovale Krone mit ausladenden Unterästen und überlappenden Blattpolstern über."])
DECISIONS=bilingual_decisions([["Flank lobes frame pale bark.","Seitliche Lappen rahmen die helle Rinde."],["The oval crown opens at the lowest scaffold.","Die ovale Krone öffnet sich am untersten Astkranz."],["Large white lobes over a dark underside.","Große helle Lappen über einer dunklen Unterseite."],["Closed oval canopy and smooth trunk.","Geschlossene ovale Krone und glatter Stamm."]],["A smooth pale bole disappears into the high oval canopy, with sweeping lower branches and overlapping leafy scallops.","Ein glatter heller Stamm geht in die hohe ovale Krone mit ausladenden Unterästen und überlappenden Blattpolstern über."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,910,850 0,490,0,580,540
all trunk trunk W y/2 0 10,430,0,590,560 40,3100,20,500,470
all bole s1 W y/2 0 40,2960,20,510,470 40,7600,-30,370,380
50/100 rim s1 K y/1.6 0 290,2990,230,220,210 260,7550,140,150,170
all hood t6-1 W y/2 2 170,20560,-220,3880,4140 170,23460,-220,5080,4910 90,27120,-160,3270,3410 20,29600,-90,340,470
all lower t1-3-b K y/2 3 -540,5180,210,2880,3550 -630,8170,230,7160,7130 -480,11380,140,8570,8670 -330,13710,120,7030,7490
50/100/200 west t2-3-b W y/2.1 2 -6310,8330,-800,1920,2220 -6710,11820,-970,3490,3710 -6510,15280,-850,3320,3380 -6220,17920,-690,1240,1440
50/100/200 east t1-1-b W y/2.1 2 6720,7490,1710,2220,2320 7130,11120,1960,3950,3670 6860,14810,1880,3340,3180 6360,17560,1710,1320,1540
50/100/200 north t1-2-b L y/2.2 2 -100,8020,6540,2330,2110 -200,11410,6770,3970,3780 -310,15310,6490,3490,3440 -360,18050,5960,1360,1440
50/100/200 south t2-4-b W y/2 2 420,8700,-6490,2180,2300 470,12770,-6730,3880,3550 400,16530,-6340,3290,3200 330,18580,-5950,1470,1520
all upper s4 W y/2.2 2 -140,12510,80,4280,4810 20,16720,40,7960,7780 -40,20830,-60,7040,6870 -230,24830,-130,3830,4110
50/100 shoulder t4-3-b L y/2 3 -4430,14670,-290,2120,2340 -4770,17880,-360,3200,3080 -4570,20870,-250,2190,2330 -4040,22260,-160,850,850
500 oval s2 W y/2 2 250,6380,140,4260,4180 420,10820,140,10660,10410 430,15910,120,10330,10120 200,20070,60,8340,8560 -60,24720,-90,4420,4770
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    if s!="500":
        for tag in ("t1-1","t1-2","t1-3","t1-4","t1-5","t2-1","t2-4"):
            k.cone("fork-"+tag,tag,"black",k.frames[tag]["o"],k.frames[tag+"-b"]["o"],.24,.11,z=0,material=M[1],role="body")
    blossoms=[("t3-1-b",3.9,14.6,.6,3.1),("t4-2-b",-2.4,17.4,4.4,2.7),("t5-3",-2.8,22.4,-3.1,2.4),("t3-3-b",-4.1,13.7,-.3,3.0),("t4-5-b",3.5,17.7,-3.5,2.9),("t5-2",.1,23.1,3.1,2.6)]
    for j,(bone,x,y,z,w) in enumerate(blossoms[:{"50":6,"100":4,"200":2,"500":0}[s]]):
        k.loft("scallop-"+str(j),bone,"white","y",[(x,y,z,.61*w,.66*w),(x-.19,y+1.35,z,w,.93*w),(x-.48,y+3.0,z-.2,.59*w,.58*w),(x-.58,y+3.7,z-.26,.22*w,.20*w)],e=1.92,z=(z+w,x+w,y+3.8),material=M[2])
def draw(a,s):
    figure(Kit("european-beech",a,None),s)
def model(m,s):
    figure(Kit("european-beech",None,m),s)
