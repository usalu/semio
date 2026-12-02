"""🎨 A yellowed split top hides a pale butterfly leaf. A red shim props up the short leg."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-extendable-dining-table",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("shim","shim","cherry","cardboard",1.30,.008,-.37,.078,.008,.047)
    for f,x in [("top-left",.349),("top-right",1.051)]:
        box(f,f,"sunflower","beech-aged",x,.738,0,.349,.012,.450)
        for j,z in enumerate([-.380,.380]):
            box(f+"-apron-"+str(j),f,"shade","beech-frame",x,.636,z,.269,.047,.016)
    for i,x in enumerate([.100,1.30]):
        for j,z in enumerate([-.37,.37]):
            short=i==1 and j==0
            f="leg-rr" if short else ("top-left" if i==0 else "top-right")
            k.egg("leg-"+str(i)+str(j),f,"shade","beech-frame","y",[(.017 if short else 0,x,.031,.034),(.06,x,.032,.034),(.565,x,.044,.044),(.705,x,.041,.041)],exponent=5,cz=z)
    for f,x,y in [("leaf-a",.603,.689),("leaf-b",.802,.704)]:box(f,f,"cream","beech-pale",x,y,0,.099,.009,.434)
    from math import tau,cos,sin
    n=pick(12,9,6,0)
    for j in range(n):
        a=tau*j/n;b=tau*(j+1)/n
        k.rope("ring-"+str(j),"top-right","shade","beech-aged",(1.008+.06*cos(a),.751,.146+.06*sin(a)),(1.008+.06*cos(b),.751,.146+.06*sin(b)),.004,.003)
    if scale<=200:k.bead("heat-mark","top-left","cream","beech-aged",(.291,.750,-.041),(.052,.002,.035))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A yellowed split top hides a pale butterfly leaf. A red shim props up the short leg.","Eine vergilbte geteilte Platte verbirgt die helle Klappeinlage. Ein roter Keil stützt das kurze Bein.")
    details=pick(text("Twelve ring strokes and a heat mark.","Zwölf Ringstriche und Hitzefleck."),text("Nine ring strokes.","Neun Ringstriche."),text("Six ring strokes.","Sechs Ringstriche."),text("Plain top and red foot shim.","Glatte Platte mit rotem Fußkeil."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
