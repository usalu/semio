"""🎨 A little teak drawer cabinet with a faded gold top stands on a folded blue moving blanket."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-bedside-table",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",0,.010,0,.332,.010,.373)
    for j,(x,z) in enumerate([(-.138,-.171),(-.138,.171),(.138,-.171),(.138,.171)]):
        k.egg("leg-"+str(j),"carcass","shade","beech-stained","y",[(.018,x,.023,.024),(.066,x,.030,.029),(.170,x,.025,.026),(.212,x,.029,.028)],cz=z)
    for i,z in enumerate([-.201,.201]):box("side-"+str(i),"carcass","shade","teak-veneer-chipboard",0,.359,z,.175,.184,.016)
    box("shelf","carcass","shade","teak-veneer-chipboard",0,.191,0,.175,.019,.210)
    box("back","carcass","shade","hardboard",-.163,.362,0,.011,.16,.198)
    box("top","carcass","sunflower","teak-top-faded",0,.550,0,.175,.018,.218)
    box("drawer","drawer","shade","pine-drawer",.01,.450,0,.158,.068,.185)
    box("drawer-front","drawer","cherry","teak-solid",.167,.448,0,.012,.075,.195)
    k.bead("pull","drawer","sunflower","teak-solid",(.194,.454,0),(.025,.018,.055))
    if scale<=200:k.bead("burn","carcass","ink","teak-top-faded",(.055,.570,-.104),(.019,.003,.012))
    if scale<=100:
        from math import tau,cos,sin
        n=pick(10,8,6,6)
        for j in range(n):
            a=tau*j/n;b=tau*(j+1)/n
            k.rope("water-ring-"+str(j),"carcass","cream","teak-top-faded",(-.049+.051*cos(a),.570,.080+.051*sin(a)),(-.049+.051*cos(b),.570,.080+.051*sin(b)),.0035,.0035)
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A little teak drawer cabinet with a faded gold top stands on a folded blue moving blanket.","Ein kleiner Teak-Nachttisch mit ausgeblichener goldener Platte steht auf einer gefalteten blauen Umzugsdecke.")
    details=pick(text("A fine glass ring and a burn.","Ein feiner Glasrand und ein Brandfleck."),text("Eight-sided glass ring.","Achteckiger Glasrand."),text("One dark burn on the top.","Ein dunkler Brandfleck auf der Platte."),text("Plain faded top on the blue blanket.","Glatte ausgebleichte Platte auf blauer Decke."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
