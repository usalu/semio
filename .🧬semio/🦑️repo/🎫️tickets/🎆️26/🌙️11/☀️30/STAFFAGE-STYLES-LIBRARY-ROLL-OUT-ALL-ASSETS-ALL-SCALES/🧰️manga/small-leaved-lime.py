"""🖋️ Cordate foliage tiers form a tapering lime crown above two basal suckers."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["lime-bark","lime-bark-young","lime-twig","lime-leaf-sun","lime-leaf-shade","lime-leaf-epicormic","lime-wood"]
NOTES=text(*["Cordate foliage tiers form a tapering lime crown above two basal suckers.","Herzförmige Laubstufen bilden über zwei Stockausschlägen eine sich verjüngende Lindenkrone."])
DECISIONS=bilingual_decisions([["Leaf scallops and collar-bound lateral branches.","Blattbögen und Seitenäste mit Astkragen."],["Layered heart-shaped foliage packets.","Geschichtete herzförmige Laubpakete."],["Nine broad lobes rise from low scaffold.","Neun breite Lappen steigen vom tiefen Astgerüst auf."],["Four basal skirts around the tapered crown.","Vier untere Stufen um die verjüngte Krone."]],["Cordate foliage tiers form a tapering lime crown above two basal suckers.","Herzförmige Laubstufen bilden über zwei Stockausschlägen eine sich verjüngende Lindenkrone."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.76 0 0,0,0,490,430 0,380,0,320,300
all shaft trunk W y/1.86 0 0,300,0,330,310 20,2700,0,250,230
all leader ld1 K y/1.72 1 20,2580,0,250,230 -30,5250,0,200,180 0,8050,0,150,130
all mid-stem ld3 K y/1.77 1 0,7930,0,160,140 50,10640,0,112,100
all high-stem ld4 K y/1.77 1 50,10490,0,119,108 0,12850,0,57,51
all cap fol-top W y/1.61 3 30,11670,40,1100,1090 -40,12950,20,1580,1640 -120,13890,-40,830,880 -180,14400,-80,120,150
all sucker-w fol-epi-w K y/1.48 5 -160,530,40,160,130 -300,1000,70,290,260 -350,1410,100,45,60
all sucker-e fol-epi-e W y/1.48 5 140,570,-30,150,140 310,1020,-80,250,250 320,1510,-140,43,50
500 crown ld3 W y/1.69 3 0,3830,0,2410,2350 0,6420,0,4360,4290 -90,9120,-70,3660,3570 30,11810,0,2340,2390 -20,13390,0,890,910
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    lobes=[("w1",-2.79,4.12,.30,1.73,1.62),("e1",2.74,4.39,-.09,1.69,1.72),("n1",.64,4.67,2.65,1.73,1.72),("s1",-.22,4.78,-2.74,1.80,1.68),("a1",2.66,5.54,1.43,1.58,1.60),("b1",-2.80,5.71,-1.11,1.69,1.64),("w2",-1.87,6.41,1.90,1.66,1.60),("e2",1.78,6.72,-1.89,1.77,1.65),("n2",1.46,7.11,1.99,1.71,1.69),("s2",-2.02,7.44,-1.49,1.72,1.60),("a2",2.17,7.93,-.69,1.72,1.61),("b2",-2.13,8.07,.87,1.66,1.60),("w3",-2.37,8.76,-.74,1.65,1.59),("e3",2.30,9.07,.52,1.69,1.55),("n3",-.20,9.54,2.15,1.59,1.55),("s3",-.12,9.95,-2.11,1.53,1.51),("a3",1.42,10.23,-1.55,1.42,1.42),("b3",-1.25,10.41,1.64,1.45,1.39),("w4",-1.28,10.72,1.44,1.33,1.29),("e4",1.19,11.05,-1.48,1.29,1.28),("n4",1.35,11.39,1.18,1.24,1.23),("s4",-1.31,11.67,-1.06,1.27,1.19),("w5",-1.4,12.31,.13,1.11,1.12),("e5",1.45,12.54,-.12,1.13,1.12),("n5",.09,12.79,1.3,1.06,1.07),("s5",-.01,12.99,-1.25,1.01,1.07)]
    coarse={"100":"w1 e1 n1 s1 b1 w2 e2 n2 s2 w3 e3 n3 s3 w4 e4 w5 e5","200":"w1 e1 n1 s1 w2 e2 w3 e3 n5","500":"w1 e1 n1 s1"}
    for i,(tag,x,y,z,w,d) in enumerate(lobes):
        if s!="50" and tag not in coarse[s].split():continue
        f="fol-"+tag;a="l"+tag+"a";origin=tuple(k.frames[a]["o"])
        k.cone("branch-"+tag,a,"black",origin,(x,y-.35,z),.16 if i<6 else .11,.050,z=(z,x,y),material=M[1])
        h={"50":1.02,"100":1.15,"200":1.39,"500":1.66}[s]
        k.loft("heart-"+tag,f,"black" if i%4==2 else "white","y",[(x,y-h*.85,z,w*.18,d*.20),(x,y-.19,z,w*.83,d*.80),(x,y+.22,z,w,d),(x+.02,y+h*.76,z-.03,w*.73,d*.70),(x+.07,y+h,z-.07,w*.29,d*.32)],e=1.62,z=(z+d,x+w,y+h),material=M[4 if i%4==2 else 3])
        if s=="50":
            k.loft("cleft-"+tag,f,"white","y",[(x+w*.21,y+.34,z+d*.32,w*.43,d*.38),(x+w*.18,y+.70,z+d*.25,w*.53,d*.50),(x+w*.10,y+1.09,z+d*.17,w*.24,d*.24)],e=1.55,z=(z+d+.01,x+w+.01,y+1.09),material=M[3])
def draw(a,s):
    figure(Kit("small-leaved-lime",a,None),s)
def model(m,s):
    figure(Kit("small-leaved-lime",None,m),s)
