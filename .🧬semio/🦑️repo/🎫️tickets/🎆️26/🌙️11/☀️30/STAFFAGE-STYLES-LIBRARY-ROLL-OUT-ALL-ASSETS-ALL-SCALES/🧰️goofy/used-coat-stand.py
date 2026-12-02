"""🎨 A faded walnut coat tree curls into four hooks around a gold finial, with a bright metal replacement on its side."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-coat-stand",scale,pen={50:.09,100:.066,200:.040,500:.025}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    box("blanket","blanket","sky","blanket-polyester",0,.021,0,.35,.021,.30)
    k.egg("turned-post","stand","shade","beech-stained","y",[(.053,0,.039,.039),(.233,0,.045,.045),(.438,0,.032,.032),(1.497,0,.025,.025),(1.581,0,.040,.040),(1.795,0,.031,.031),(1.827,0,.023,.023)])
    k.bead("finial","stand","sunflower","beech-worn",(0,1.846,0),(.049,.046,.049))
    for j in range(4):
        a=tau*(j+.5)/4
        def spoke(r,y):return (r*cos(a),y,r*sin(a))
        for h,(r,y,r2,y2) in enumerate([(.014,.335,.090,.238),(.090,.238,.163,.103),(.163,.103,.257,.069),(.257,.069,.282,.076)]):
            k.rope("foot-"+str(j)+"-"+str(h),"stand","sunflower" if h==3 else "shade","beech-worn" if h==3 else "beech-stained",spoke(r,y),spoke(r2,y2),.024,.020)
        a=tau*j/4
        for h,(r,y,r2,y2) in enumerate([(.018,1.633,.102,1.703),(.102,1.703,.215,1.814),(.215,1.814,.266,1.813),(.266,1.813,.284,1.756)]):
            k.rope("hook-"+str(j)+"-"+str(h),"stand","cherry","beech-stained",spoke(r,y),spoke(r2,y2),.022,.021)
        a+=tau/8
        m="chrome-zinc" if j==2 else "beech-stained";c="sky" if j==2 else "shade"
        k.rope("low-"+str(j),"stand",c,m,spoke(.018,1.48),spoke(.129,1.528),.016,.016)
        k.rope("curl-"+str(j),"stand",c,m,spoke(.129,1.528),spoke(.157,1.597 if j!=2 else 1.565),.017,.020)
    n=pick(16,12,10,8)
    for j in range(n):
        a=tau*j/n;b=tau*(j+1)/n
        k.rope("umbrella-ring-"+str(j),"stand","sunflower","beech-worn",(.20*cos(a),.438,.20*sin(a)),(.20*cos(b),.438,.20*sin(b)),.014,.014)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A faded walnut coat tree curls into four hooks around a gold finial, with a bright metal replacement on its side.","Eine ausgeblichene Garderobe rollt vier Haken um einen goldenen Knauf und trägt seitlich einen hellen Metallersatz.")
    details=pick(text("Sixteen sections in the umbrella ring.","Sechzehn Segmente im Schirmring."),text("Twelve sections in the ring.","Zwölf Segmente im Ring."),text("Ten ring segments.","Zehn Ringsegmente."),text("Eight broad ring segments.","Acht breite Ringsegmente."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
