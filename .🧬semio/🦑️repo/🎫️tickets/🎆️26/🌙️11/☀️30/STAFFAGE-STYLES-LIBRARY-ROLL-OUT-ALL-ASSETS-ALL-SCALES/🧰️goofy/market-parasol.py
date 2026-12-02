"""🎨 Eight alternating cherry and gold panels stretch over a blue mast with a crank."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/market-parasol",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,pi,cos,sin
    box("ballast","base","shade","concrete",0,.055,0,.285,.055,.285)
    k.egg("socket","base","shade","aluminium-anodised","y",[(.102,0,.059,.059),(.267,0,.048,.048)])
    k.egg("mast","mast","sky","aluminium-anodised","y",[(.220,0,.035,.035),(1.82,0,.029,.029)])
    k.egg("upper","mast-upper","sky","aluminium-anodised","y",[(1.788,0,.027,.027),(2.35,0,.024,.024)])
    k.bead("button","crown","sunflower","aluminium-anodised",(0,2.400,0),(.050,.061,.050))
    k.bead("runner","runner","shade","aluminium-anodised",(0,1.957,0),(.056,.064,.056))
    k.rope("crank","mast","cherry","aluminium-anodised",(.025,1.02,0),(.128,.948,0),.014,.020)
    for i,tag in enumerate(["right","b","c","d","left","f","g","h"]):
        a=-11*pi/180-i*tau/8
        rib="rib-"+tag
        k.rope(rib,rib,"shade","aluminium-anodised",(0,2.350,0),(1.317*cos(a),1.990,1.317*sin(a)),.015,.009)
        stretch="stretch-"+tag
        k.rope(stretch,stretch,"cream","aluminium-anodised",(0,1.957,0),(.552*cos(a),2.201,.552*sin(a)),.011,.010)
        n=pick(6,4,3,2)
        for j in range(n):
            angle=a-(j+.5)*tau/(8*n)
            f="pleat-"+tag+"-"+str(1+int((j+.5)*6/n))
            rot=k.rotation(f,(-sin(angle),0,cos(angle)),(0,1,0))
            secs=[]
            for r,y in [(.020,2.36),(.628,2.209),(1.32,1.993)]:
                secs.append({"at":k.point(f,(r*cos(angle),y,r*sin(angle))),"rx":r*.397/n,"ry":.006,"exponent":8,"rotation":rot})
            k._both(f,f,"sunflower" if i%2 else "cherry","polyester-canvas","body",secs,(.71*cos(angle),2.16,.71*sin(angle)),None)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Eight alternating cherry and gold panels stretch over a blue mast with a crank.","Acht rote und goldene Felder spannen sich über einen blauen Mast mit Kurbel.")
    details=pick(text("Six pleats in each fabric panel.","Sechs Falten je Stoffbahn."),text("Four pleats per panel.","Vier Falten je Bahn."),text("Three pleats.","Drei Falten."),text("Two broad folds.","Zwei breite Falten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
