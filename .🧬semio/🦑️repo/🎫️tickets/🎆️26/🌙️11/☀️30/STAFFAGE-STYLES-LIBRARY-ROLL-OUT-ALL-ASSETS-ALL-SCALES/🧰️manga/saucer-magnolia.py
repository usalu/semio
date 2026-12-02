"""🖋️ Four low magnolia forks carry a canopy of upright pale tulip cups."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["magnolia-bark","magnolia-bark-young","magnolia-leaf-sun","magnolia-leaf-shade","magnolia-tepal","magnolia-wood"]
NOTES=text(*["Four low magnolia forks carry a canopy of upright pale tulip cups.","Vier tiefe Magnoliengabeln tragen eine Krone aufrechter heller Blütenschalen."])
DECISIONS=bilingual_decisions([["Separate tepal blades above each crown.","Einzelne Perigonblätter über jeder Teilkrone."],["Three tepals gather into each tulip.","Drei Perigonblätter bilden jede Tulpe."],["Folded cups and four major forks.","Gefaltete Kelche und vier Hauptgabeln."],["Four broad crowns capped with pale bowls.","Vier breite Kronen mit hellen Schalen."]],["Four low magnolia forks carry a canopy of upright pale tulip cups.","Vier tiefe Magnoliengabeln tragen eine Krone aufrechter heller Blütenschalen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-plate K y/1.7 0 0,0,0,390,360 0,260,0,260,230
all belly fol-core K y/1.63 3 230,1710,0,860,870 160,3210,50,2520,2400 100,4710,90,1770,1780
all cap fol-core W y/1.7 2 170,3920,100,1350,1360 250,4890,100,1850,1740 120,5630,20,1060,1100 -40,6050,0,90,100
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    branches=[(1,1.72,4.29,.97,1.23,1.89,1.80),(2,-.77,4.29,1.84,-1.99,1.89,1.07),(3,-1.71,4.29,-1,-1.23,1.89,-1.80),(4,.71,4.29,-1.87,1.92,1.89,-1.17)]
    for i,x,y,z,lx,ly,lz in branches:
        a=f"s{i}a";b=f"s{i}b";el=tuple(k.frames[b]["o"])
        k.cone(f"stem-{i}",a,"black",tuple(k.frames[a]["o"]),el,.18,.114,z=(el[2],el[0],el[1]),material=M[0])
        k.cone(f"fork-{i}",b,"black",el,(x,y,z),.12,.049,z=(z,x,y),material=M[1])
        for low,cx,cy,cz,w,d in [(False,x,y,z,[1.58,1.42,1.49,1.47][i-1],[1.41,1.35,1.37,1.38][i-1]),(True,lx,ly+.65,lz,[1.21,1.21,1.27,1.38][i-1],[1.39,1.42,1.45,1.36][i-1])]:
            if s=="500" and low:continue
            f=f"fol-l{i}" if low else f"fol-{i}";h={"50":.94,"100":1.02,"200":1.09,"500":1.20}[s];w+=.02 if s=="500" else 0
            k.loft("bowl-"+f,f,"white","y",[(cx,cy-h*.71,cz,w*.28,d*.30),(cx,cy-.12,cz,w,d),(cx+.04,cy+.42,cz-.04,w*.83,d*.85),(cx+.03,cy+h,cz-.07,w*.29,d*.32)],e=1.72,z=(cz+d,cx+w,cy+h),material=M[2])
            buds={"50":[(-.32,.08),(.24,.22),(.08,-.32)],"100":[(-.25,.04),(.24,.16)],"200":[(0,.08)],"500":[(0,.05)]}[s]
            for j,(xx,zz) in enumerate(buds):
                tx=cx+xx;tz=cz+zz;ty=cy+h*.75;r=.12 if s=="50" else .18 if s=="100" else .23
                for kx,kz,hy in [(-r,0,.28),(r,.02,.30),(0,r,.37)]:
                    k.loft(f"tepal-{f}-{j}-{int(kx/r)+1}",f,"white","y",[(tx,ty,tz,.045,.04),(tx+kx*.7,ty+.16,tz+kz*.7,r*.65,r*.65),(tx+kx,ty+hy,tz+kz,.018,.02)],e=1.52,z=(cz+d+.05,cx+w+.05,ty+hy),material=M[4])
def draw(a,s):
    figure(Kit("saucer-magnolia",a,None),s)
def model(m,s):
    figure(Kit("saucer-magnolia",None,m),s)
