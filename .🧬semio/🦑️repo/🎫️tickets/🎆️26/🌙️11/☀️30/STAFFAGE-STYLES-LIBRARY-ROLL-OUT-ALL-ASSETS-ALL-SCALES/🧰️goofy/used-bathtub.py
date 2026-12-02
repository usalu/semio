"""🎨 A cream enamel bath stands on end, with a turquoise bowl, a rusty overflow and four black feet."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-bathtub",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin,copysign
    box("blanket","blanket","sky","moving-blanket",-.18,.009,0,.25,.009,.500)
    def loc(x,y,z):return k.world("tub",(x,y,z))
    n=pick(28,24,18,14)
    def pt(i,rx,rz,y):
        a=tau*i/n
        return loc(.85+rx*copysign(abs(cos(a))**.61,cos(a)),y,rz*copysign(abs(sin(a))**.61,sin(a)))
    for i in range(n):
        p,q=pt(i,.833,.361,0),pt(i+1,.833,.361,0)
        k.rope("rim-"+str(i),"tub","cream","enamel-white-aged",p,q,.015,.015)
        p0,q0=pt(i,.651,.233,.377),pt(i+1,.651,.233,.377)
        tangent=tuple((q[j]-p[j])/sum((q[h]-p[h])**2 for h in range(3))**.5 for j in range(3))
        normal=k.frame("tub")[2]
        transverse=tuple(normal[(j+1)%3]*tangent[(j+2)%3]-normal[(j+2)%3]*tangent[(j+1)%3] for j in range(3))
        rot=k.rotation("tub",tangent,transverse)
        sections=[{"at":k.point("tub",tuple((a[j]+b[j])/2 for j in range(3))),"rx":sum((a[j]-b[j])**2 for j in range(3))**.5*.51,"ry":.013,"exponent":5,"rotation":rot} for a,b in [(p,q),(p0,q0)]]
        k._both("enamel-"+str(i),"tub","cream","enamelled-steel","body",sections,tuple((p[j]+q0[j])/2 for j in range(3)),None)
    rot=k.rotation("tub",k.frame("tub")[1],k.frame("tub")[3])
    sec=[{"at":k.point("tub",loc(.85,y,0)),"rx":.659,"ry":.239,"rotation":rot,"exponent":4} for y in [.370,.389]]
    k._both("well","tub","sky","enamel-white-aged","body",sec,loc(.85,.378,0),None)
    k.bead("overflow","tub","cherry","rust-chip",loc(.092,.091,0),(.025,.025,.039))
    for j,u in enumerate([.453,1.24]):
        for h,z in enumerate([-.209,.209]):k.rope("foot-"+str(j)+str(h),"feet","ink","pe-hd-black",loc(u,.372,z),loc(u,.541,z),.023,.024)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A cream enamel bath stands on end, with a turquoise bowl, a rusty overflow and four black feet.","Eine helle Emaillewanne steht hochkant, mit türkisem Becken, rostigem Überlauf und vier schwarzen Füßen.")
    details=pick(text("Twenty-eight rim facets.","Achtundzwanzig Randflächen."),text("Twenty-four rim facets.","Vierundzwanzig Randflächen."),text("Eighteen facets.","Achtzehn Flächen."),text("Fourteen broad facets.","Vierzehn breite Flächen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
