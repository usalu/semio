"""🖋️ Upright mottled sword leaves rise from three rosettes in a glazed pot."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["sansevieria-leaf","glazed-stoneware","potting-compost"]
NOTES=text(*["Upright mottled sword leaves rise from three rosettes in a glazed pot.","Aufrechte gemusterte Schwertblätter wachsen aus drei Rosetten im glasierten Topf."])
DECISIONS=bilingual_decisions([["Ten blades and dark transverse bands.","Zehn Spreiten mit dunklen Querbändern."],["Eight sharply tapered blades.","Acht scharf zugespitzte Spreiten."],["Six contrasting upright blades.","Sechs kontrastierende aufrechte Spreiten."],["Five broad sculpted swords.","Fünf breite modellierte Schwerter."]],["Upright mottled sword leaves rise from three rosettes in a glazed pot.","Aufrechte gemusterte Schwertblätter wachsen aus drei Rosetten im glasierten Topf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all vase pot W y/2 1 0,0,0,88,85 0,19,0,90,89 0,176,0,115,111 0,205,0,117,113
all rim pot K y/2 1 0,189,0,121,117 0,209,0,121,117
all soil pot D y/2 2 0,207,0,109,106 0,212,0,109,106
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    leaves=[(1,.03,-.03,.06,-.07,.886,.044),(2,.05,-.02,.185,-.045,.76,.045),(3,.02,-.05,-.051,-.139,.81,.039),(4,.03,-.03,.12,-.11,.65,.043),(5,-.04,.01,-.167,.052,.77,.042),(6,-.05,.03,-.126,.115,.69,.038),(7,-.03,0,-.074,-.07,.84,.042),(8,.01,.05,.024,.164,.72,.041),(9,.03,.06,.12,.13,.65,.036),(10,0,.06,-.06,.12,.58,.035)]
    keep={"50":range(1,11),"100":(1,2,3,5,6,7,8,9),"200":(1,2,3,5,7,8),"500":(1,2,3,5,8)}[s]
    for i,bx,bz,x,z,h,w in leaves:
        if i not in keep:continue
        b=f"leaf-{i:02}";bw=w*{"50":1,"100":1.06,"200":1.12,"500":1.19}[s]
        k.loft(f"sword-{i}",b,"black" if i in (3,6,9) else "white","y",[(bx,.205,bz,.012,.009),(.7*bx+.3*x,.38,.7*bz+.3*z,bw,bw*.36),(.47*bx+.53*x,h*.77,.47*bz+.53*z,bw*.82,bw*.28),(x,h,z,.002,.001)],e=1.38,z=(max(bz,z)+bw,max(bx,x)+bw,h),material=M[0])
        if s=="50":
            for j in (1,2,3,4):
                t=.23+j*.103;cx=bx+(x-bx)*t;cy=.21+(h-.21)*t;cz=bz+(z-bz)*t
                k.cone(f"band-{i}-{j}",b,"white" if i in (3,6,9) else "black",(cx-bw*.58,cy,cz+bw*.24),(cx+bw*.56,cy+.014,cz+bw*.21),.006,.002,z=(max(bz,z)+bw+.01,max(bx,x)+bw+.01,h+.01),material=M[0])
def draw(a,s):
    figure(Kit("snake-plant",a,None),s)
def model(m,s):
    figure(Kit("snake-plant",None,m),s)
