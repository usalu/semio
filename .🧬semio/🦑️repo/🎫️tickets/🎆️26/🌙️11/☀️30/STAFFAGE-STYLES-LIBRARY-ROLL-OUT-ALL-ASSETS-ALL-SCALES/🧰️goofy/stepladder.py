"""🎨 A blue folding ladder holds five yellow steps, a broad landing and a tall loop handle."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/stepladder",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for j,z in enumerate([-.211,.211]):
        k.rope("front-"+str(j),"front-frame","sky","alu-mill",(.470,.036,z),(-.137,1.649,z*.79),.025,.024)
        k.rope("rear-"+str(j),"rear-frame","shade","alu-mill",(-.472,.036,z),(-.085,1.328,z*.86),.024,.022)
        for t,x,f in [("front",.474,"front-frame"),("rear",-.474,"rear-frame")]:box(t+"-shoe-"+str(j),f,"ink","rubber-black",x,.021,z,.035,.021,.024)
        k.rope("lock-"+str(j),"spreader-front","cherry","steel-zinc",(-.319,.530,z),(.247,.530,z),.014,.014)
    k.rope("grip","front-frame","sunflower","alu-mill",(-.139,1.652,-.168),(-.139,1.652,.168),.024,.024)
    for j,y in enumerate([.210,.422,.634,.846]):
        x=.476-.373*y
        box("step-"+str(j),"front-frame","sunflower","alu-mill",x,y,0,.068,.016,.205-.009*j)
    box("platform","platform","sunflower","alu-mill",-.059,1.045,0,.144,.017,.181)
    for j in range(pick(5,4,2,0)):box("tread-"+str(j),"platform","shade","alu-mill",-.164+.046*j,1.064,0,.004,.002,.153)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue folding ladder holds five yellow steps, a broad landing and a tall loop handle.","Eine blaue Klappleiter trägt fünf gelbe Stufen, ein Podest und einen hohen Haltebügel.")
    details=pick(text("Five tread stripes.","Fünf Trittstreifen."),text("Four tread stripes.","Vier Trittstreifen."),text("Two tread stripes.","Zwei Trittstreifen."),text("Plain yellow platform.","Glattes gelbes Podest."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
