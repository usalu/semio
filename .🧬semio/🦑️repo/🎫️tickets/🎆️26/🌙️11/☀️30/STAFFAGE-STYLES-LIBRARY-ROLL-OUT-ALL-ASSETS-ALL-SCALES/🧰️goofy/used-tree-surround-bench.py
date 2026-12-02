"""🎨 Six timber seats form a hexagon with a golden replacement slat above one root-lifted pad."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-tree-surround-bench",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    for i in range(6):
        a=tau*i/6;b=tau*(i+1)/6;mid=(a+b)/2
        f="seg-"+str(i);n=pick(5,5,4,3)
        for j in range(n):
            radius=.826+.374*j/(n-1)
            p=(radius*cos(a),.426,radius*sin(a));q=(radius*cos(b),.426,radius*sin(b))
            fresh=i==2 and j==n-2
            rotation=k.rotation(f,(cos(mid),0,sin(mid)),(0,1,0))
            width=pick(.035,.035,.047,.069)
            sections=[{"at":k.point(f,tuple(p[h]+(q[h]-p[h])*t for h in range(3))),"rx":width,"ry":.024,"exponent":6,"rotation":rotation} for t in (.012,.988)]
            k._both(f+"-slat-"+str(j),f,"sunflower" if fresh else "shade","robinia-fresh" if fresh else "robinia-weathered","body",sections,tuple((p[h]+q[h])/2 for h in range(3)),None)
        f="bearer-"+str(i)
        k.rope(f,f,"grass","steel-powder-coated",(.687*cos(mid),.378,.687*sin(mid)),(1.11*cos(mid),.378,1.11*sin(mid)),.028,.028)
        for tag,r in [("i",.74),("o",1.10)]:
            x=r*cos(mid);z=r*sin(mid);h=.030 if i==0 and tag=="i" else 0
            f="leg-"+str(i)+"-"+tag
            box(f,f,"grass","steel-powder-coated",x,.183+h/2,z,.028,.183-h/2,.031)
            f="pad-"+str(i)+"-"+tag
            box(f,f,"cream","concrete-weathered",x,h-.039,z,.162,.039,.127)
    k.rope("root","root","shade","bark",(.309,-.127,.175),(.681,-.066,.385),.051,.045)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Six timber seats form a hexagon with a golden replacement slat above one root-lifted pad.","Sechs Holzsitze bilden ein Sechseck mit goldener Ersatzlatte über einer wurzelgehobenen Platte.")
    details=pick(text("Five boards and twelve foot slabs.","Fünf Bretter und zwölf Fußplatten."),text("Five boards per segment.","Fünf Bretter je Abschnitt."),text("Four boards per segment.","Vier Bretter je Abschnitt."),text("Three boards per segment.","Drei Bretter je Abschnitt."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
