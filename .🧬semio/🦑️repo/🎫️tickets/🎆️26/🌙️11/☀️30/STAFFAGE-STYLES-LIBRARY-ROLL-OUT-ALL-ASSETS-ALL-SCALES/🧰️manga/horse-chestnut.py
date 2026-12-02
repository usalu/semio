"""🖋️ A broad domed horse chestnut spreads low branches below heavy palmate foliage and upright white flower candles."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["chestnut-bark","chestnut-wood","chestnut-leaf-sun","chestnut-leaf-shade","chestnut-candle"]
NOTES=text(*["A broad domed horse chestnut spreads low branches below heavy palmate foliage and upright white flower candles.","Eine breit gewölbte Rosskastanie breitet tiefe Äste unter schwerem handförmigem Laub und aufrechten weißen Blütenkerzen aus."])
DECISIONS=bilingual_decisions([["Upright individual candles and dark palmate lobes.","Einzelne aufrechte Kerzen und dunkle handförmige Lappen."],["Candles pick out the outside flowering branches.","Kerzen heben die äußeren blühenden Triebe hervor."],["Three white candles frame the broad crown.","Drei helle Kerzen rahmen die breite Krone."],["A single domed outline over its low forks.","Eine gewölbte Krone über tiefen Gabeln."]],["A broad domed horse chestnut spreads low branches below heavy palmate foliage and upright white flower candles.","Eine breit gewölbte Rosskastanie breitet tiefe Äste unter schwerem handförmigem Laub und aufrechten weißen Blütenkerzen aus."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,920,840 10,490,0,600,560
all stem trunk W y/2 0 10,420,0,620,560 50,3470,-20,520,490
all middle s1 K y/2 0 50,3350,-20,520,490 60,7560,30,350,340
all hood leader W y/2.1 2 -30,16010,70,3880,4000 -130,18580,80,5380,4960 -240,21210,40,4630,4350 -280,23180,-50,2770,2810 -310,24170,-90,490,590
all belly s2 K y/1.94 3 320,4970,-40,3410,3490 390,7250,-110,7540,7620 270,9780,-170,8170,7870 120,11980,-100,6140,6430
50/100 rim trunk K y/1.6 0 280,450,220,240,250 280,3400,170,210,230
500 globe s3 W y/2.1 2 390,6020,-100,4760,4730 450,9830,-120,9520,9030 400,14670,-110,9200,8780 180,18690,-40,7510,7120 -200,21960,-10,4220,4390
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    clusters=[("t1-1-b",6.73,9.03,1.26,3.23,3.02,4.57),("t1-2-b",.82,9.54,5.76,3.27,3.15,4.54),("t1-3-b",-6.08,9.42,-1.23,2.99,3.28,4.60),("t1-4-b",1.58,10.06,-6.14,3.22,3.01,4.36),("t3-1-b",5.17,15.46,1.77,3.42,3.38,4.39),("t3-2-b",1.09,15.80,5.33,3.49,3.16,4.07),("t3-3-b",-4.89,15.84,2.48,3.52,3.23,4.19),("t3-4-b",-4.48,15.68,-3.85,3.55,3.38,4.30),("t3-5-b",2.63,16.03,-4.72,3.49,3.41,4.32),("t4-1",3.17,19.01,1.96,2.89,2.93,3.33),("t4-3",-3.03,19.20,-2.62,2.99,2.83,3.18)]
    for i,(tag,x,y,z,rx,rz,h) in enumerate(clusters):
        if tag.startswith("t1"):
            a=tag[:-2];k.cone("fork-"+a,a,"black",k.frames[a]["o"],(x,y+.19,z),.34,.10,z=0,role="body",material=M[1])
        if s=="500":continue
        k.loft("shadow-"+tag,tag,"black","y",[(x,y-.53*h,z,.48*rx,.46*rz),(x,y,z,rx,rz),(x-.08,y+.28*h,z-.11,.77*rx,.74*rz),(x-.15,y+.42*h,z-.13,.34*rx,.39*rz)],e=1.97,z=(z+rz,x+rx,y+.4*h),material=M[3])
        k.loft("leaves-"+tag,tag,"white","y",[(x-.13,y-.18*h,z-.13,.59*rx,.58*rz),(x-.15,y+.18*h,z-.12,.90*rx,.88*rz),(x-.22,y+.65*h,z-.15,.68*rx,.72*rz),(x-.26,y+h,z-.19,.20*rx,.22*rz)],e=1.91,z=(z+rz+.02,x+rx+.02,y+h),material=M[2])
        for j,(u,v) in enumerate(((-.48,.24),(.22,.47),(.40,-.33)) if s=="50" else ((-.43,.31),) if s=="100" else ()):
            k.loft(f"palm-{i}-{j}",tag,"white","y",[(x+rx*u,y+.18*h,z+rz*v,.27*rx,.25*rz),(x+rx*u,y+.48*h,z+rz*v,.42*rx,.39*rz),(x+rx*u-.12,y+.81*h,z+rz*v,.10*rx,.12*rz)],e=1.7,z=(z+rz+.04,x+rx+.04,y+h+.02),material=M[2])
    candles=("t1-3-b","t1-1-b","t1-2-b","t2-1-b","t2-3-b","t3-1-b","t3-4-b","t3-2-b","t4-2","t4-4","t5-3","t5-2","t5-1")
    for tag in candles[:{"50":13,"100":7,"200":3,"500":0}[s]]:
        bone="flowers-"+tag;x,y,z=k.frames[bone]["o"]
        k.loft("candle-"+tag,bone,"white","y",[(x,y,z,.097,.097),(x,y+.25,z,.21,.19),(x+.018,y+.51,z,.13,.14),(x+.035,y+.74,z-.01,.023,.024)],e=1.66,z=(z+.7,x+.7,y+1),material=M[4])
def draw(a,s):
    figure(Kit("horse-chestnut",a,None),s)
def model(m,s):
    figure(Kit("horse-chestnut",None,m),s)
