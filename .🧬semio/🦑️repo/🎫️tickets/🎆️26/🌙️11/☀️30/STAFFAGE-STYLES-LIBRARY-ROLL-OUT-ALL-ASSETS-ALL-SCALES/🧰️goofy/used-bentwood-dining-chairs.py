"""🎨 Four café chairs nest seat to seat on a blue blanket. Golden cane discs sit inside cherry bentwood bows."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-bentwood-dining-chairs",scale,pen={50:.09,100:.066,200:.040,500:.025}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,pi,sin,cos
    box("blanket","blanket","sky","moving-blanket",0,.008,0,.45,.008,.45)
    for tag,z,d in [("a",.267,1),("b",.267,-1),("c",-.267,1),("d",-.267,-1)]:
        def pt(x,y,dz):return (d*x,y if d==1 else .952-y,z+dz)
        def tube(label,bone,p,q,r,sw="cherry"):
            k.rope(tag+"-"+label,bone+"-"+tag,sw,"bentwood-beech",pt(*p),pt(*q),r,r)
        y=.457 if d==1 else .495
        k.egg("seat-"+tag,"seat-"+tag,"cherry","bentwood-beech","y",[(y-.018,0,.202,.169),(y,0,.215,.180),(y+.018,0,.202,.169)],cz=z)
        k.bead("cane-"+tag,"seat-"+tag,"sunflower","rattan-cane",(0,y+d*.016,z),(.189,.008,.155))
        for j,h in enumerate([-1,1]):
            tube("front-leg-"+str(j),"front-legs",(.177,.035,h*.148),(.146,.449,h*.124),.017)
            tube("rear-leg-"+str(j),"rear-legs",(-.205,.035,h*.148),(-.161,.454,h*.127),.018)
            tube("bow-base-"+str(j),"back",(-.161,.454,h*.127),(-.243,.742,h*.143),.019)
        n=pick(8,6,6,4)
        for j in range(n):
            a=pi*j/n;b=pi*(j+1)/n
            tube("bow-"+str(j),"back",(-.243-.029*sin(a),.742+.105*sin(a),.143*cos(a)),(-.243-.029*sin(b),.742+.105*sin(b),.143*cos(b)),.019)
        if scale<=200:
            for j,h in enumerate([-1,1]):tube("inner-"+str(j),"back",(-.173,.482,h*.093),(-.249,.761,0),.012,"shade")
        for j in range(n):
            a=tau*j/n;b=tau*(j+1)/n
            tube("brace-"+str(j),"leg-ring",(.186*cos(a),.216,.138*sin(a)),(.186*cos(b),.216,.138*sin(b)),.012,"shade")
        if tag=="b" and scale<=100:k.bead("repair", "front-legs-b","cream","bentwood-beech",pt(.169,.173,.139),(.021,.028,.023))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Four café chairs nest seat to seat on a blue blanket. Golden cane discs sit inside cherry bentwood bows.","Vier Kaffeehausstühle liegen Sitz an Sitz auf einer blauen Decke. Goldene Rohrgeflechte sitzen in roten Bugholzbögen.")
    details=pick(text("Curved backs, inset cane and pale glue collar.","Geschwungene Lehnen, Rohrgeflecht und heller Leimring."),text("Six bow sections and a glue collar.","Sechs Bogensegmente und Leimring."),text("Inner loops and six brace sections.","Innenbögen und sechs Strebenabschnitte."),text("Simplified four-piece back loops.","Vereinfachte vierteilige Lehnenbögen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
