"""🎨 A yellowed teak writing desk has three red drawers, a bright replacement pull and two cup rings."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-writing-desk",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",0,.01,0,.62,.01,.32)
    box("top","top","sunflower","teak-veneered-chipboard",0,.746,0,.600,.013,.300)
    box("panel","leg-panel","shade","teak-veneered-chipboard",-.550,.378,0,.014,.358,.273)
    box("modesty","top","shade","hardboard",-.141,.551,.257,.398,.171,.011)
    for i,x in enumerate([.183,.557]):box("pedestal-"+str(i),"carcass","shade","teak-veneered-chipboard",x,.374,0,.012,.354,.274)
    box("pedestal-back","carcass","shade","hardboard",.370,.400,.264,.176,.307,.007)
    box("kick","carcass","shade","chipboard-p2",.371,.056,0,.187,.036,.230)
    for f,y,h in [("drawer-bottom",.243,.146),("drawer-middle",.497,.075),("drawer-top",.661,.055)]:
        box(f+"-tray",f,"shade","chipboard-p2",.37,y-h+.012,0,.161,.011,.251)
        box(f+"-face",f,"cherry","teak-veneered-chipboard",.37,y,-.273,.178,h,.011)
        box(f+"-pull",f,"sky" if f=="drawer-middle" else "shade","chrome-steel" if f=="drawer-middle" else "solid-teak",.37,y+h*.54,-.291,.075,.009,.009)
    k.bead("keyhole","drawer-top","sunflower","brass",(.372,.642,-.286),(.012,.012,.005))
    from math import tau,cos,sin
    n=pick(12,9,6,0)
    for i,(x,z) in enumerate([(-.27,-.052),(-.174,-.108)]):
        for j in range(n):
            a=tau*j/n;b=tau*(j+1)/n
            k.rope("ring-"+str(i)+"-"+str(j),"top","shade","teak-veneered-chipboard",(x+.045*cos(a),.760,z+.045*sin(a)),(x+.045*cos(b),.760,z+.045*sin(b)),.003,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A yellowed teak writing desk has three red drawers, a bright replacement pull and two cup rings.","Ein ausgebleichter Teakschreibtisch trägt drei rote Schubladen, einen glänzenden Ersatzgriff und zwei Tassenringe.")
    details=pick(text("Two twelve-segment rings.","Zwei Ringe mit zwölf Segmenten."),text("Nine segments per ring.","Neun Segmente je Ring."),text("Six segments per ring.","Sechs Segmente je Ring."),text("Plain yellow top and brass keyhole.","Glatte gelbe Platte und Messingschlüsselloch."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
