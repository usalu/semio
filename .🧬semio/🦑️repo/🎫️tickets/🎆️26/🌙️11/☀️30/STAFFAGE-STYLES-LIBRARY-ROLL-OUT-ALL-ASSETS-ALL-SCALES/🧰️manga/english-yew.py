"""🖋️ A low-forking yew carries dense evergreen pads with sharply cut black undersides."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["yew-bark","yew-needles-sun","yew-needles-shade","yew-wood"]
NOTES=text(*["A low-forking yew carries dense evergreen pads with sharply cut black undersides.","Eine tief gegabelte Eibe trägt dichte Nadelpolster mit scharfen schwarzen Unterseiten."])
DECISIONS=bilingual_decisions([["Fluted bark and small needle sprays.","Gefurchte Rinde und kleine Nadeltriebe."],["Grouped needle pads and branch forks.","Gruppierte Nadelpolster und Astgabeln."],["Five broad spreading pads.","Fünf breite ausladende Polster."],["Broad dark base and rounded top.","Breite dunkle Basis und runde Spitze."]],["A low-forking yew carries dense evergreen pads with sharply cut black undersides.","Eine tief gegabelte Eibe trägt dichte Nadelpolster mit scharfen schwarzen Unterseiten."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,620,560 0,390,0,380,350
all trunk trunk W y/2 0 0,340,0,390,370 -30,1310,0,340,310 50,2380,0,270,250
50/100 scar trunk K y/1.5 0 150,360,150,180,160 190,1240,150,130,140 150,2340,100,80,80
500 fork leader K y/1.82 3 40,2170,0,254,232 16,2880,8,207,181 -24,3720,13,143,126 -45,4340,11,81,73
all bonnet mass-top W y/2.1 1 50,7920,0,1600,1750 140,9420,50,2650,2610 60,11020,-10,2040,1960 130,12225,-100,280,310
50/100/200 core mass-core K y/2 2 0,3040,0,1610,1630 20,4760,110,3940,3720 40,6310,100,4000,3990 10,8520,-40,2310,2520
all west mass-3-outer K y/2 2 -3080,3330,1080,720,980 -3120,4910,1200,2060,2070 -3030,5750,1170,1800,1730 -2800,6690,1030,860,970
all east mass-1-outer W y/2.1 1 3190,3830,870,940,980 3260,5370,940,2300,2110 3060,6860,800,1850,1830 2770,7940,760,620,790
all north mass-2-outer W y/2.2 1 110,3690,3180,1100,1090 120,5620,3390,2250,2220 20,6920,3180,1750,1790 -130,8060,2930,620,620
all south mass-5-outer K y/2 2 1270,3440,-3050,940,820 1420,5170,-3120,2010,2010 1330,6150,-3020,1770,1680 1140,7370,-2810,610,660
50/100/200 west-light mass-3-outer W y/2.1 1 -3190,5010,1100,1660,1730 -3270,6090,1100,1780,1780 -3120,7400,990,1240,1310 -2960,8000,920,440,490
50/100/200 south-light mass-5-outer W y/2.1 1 1230,5460,-3120,1550,1700 1130,6680,-3070,1630,1680 1090,7830,-2920,600,680
50/100 bridge mass-4-upper L y/2 1 -1020,5990,-1620,1430,1670 -1260,7740,-1760,2180,2230 -1320,9390,-1670,1550,1660 -940,10360,-1280,440,580
50 summit-notch mass-top L y/1.7 2 870,9320,1130,1220,1060 920,10210,1160,1370,1110 670,11480,960,460,540
200 mantle mass-core L y/2 1 40,5510,30,3430,3350 30,7160,10,3630,3550 -210,9700,-160,1870,1970
500 mantle mass-core W y/2 1 0,3500,110,2210,2110 -70,5990,90,4580,4370 -120,8380,-90,3890,3830 -150,10470,-150,1750,1750
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    if s!="500":
        for i in range(1,6):
            a=f"limb-{i}";b=f"branch-{i}";c=f"mass-{i}-outer"
            k.cone("fork-"+str(i),a,"black",k.frames[a]["o"],k.frames[b]["o"],.20,.12,z=0,material=M[3],role="body")
            k.cone("tip-"+str(i),b,"black",k.frames[b]["o"],k.frames[c]["o"],.13,.05,z=0,material=M[3],role="body")
    if s in ("50","100"):
        for i,(bone,x,y,z,w) in enumerate((("mass-3-upper",-2.15,7.15,.42,1.04),("mass-2-upper",-.13,7.39,2.14,1.17),("mass-1-upper",2.01,7.60,.79,1.13),("mass-5-upper",1.33,7.16,-1.61,.91))):
            k.loft("shoulder-"+str(i),bone,"white","y",[(x,y,z,w*.73,w*.64),(x-.08,y+.64,z,w,w*.88),(x-.21,y+1.24,z-.09,w*.34,w*.37)],e=1.74,z=(z+w,x+w,y+1.26),material=M[1])
            if s=="50":
                k.loft("needle-"+str(i),bone,"tone-light","y",[(x+.39,y+.41,z+.42,.36,.31),(x+.44,y+.72,z+.38,.42,.37),(x+.24,y+1.08,z+.29,.09,.08)],e=1.44,z=(z+w+.1,x+w+.1,y+1.28),material=M[2])
def draw(a,s):
    figure(Kit("english-yew",a,None),s)
def model(m,s):
    figure(Kit("english-yew",None,m),s)
