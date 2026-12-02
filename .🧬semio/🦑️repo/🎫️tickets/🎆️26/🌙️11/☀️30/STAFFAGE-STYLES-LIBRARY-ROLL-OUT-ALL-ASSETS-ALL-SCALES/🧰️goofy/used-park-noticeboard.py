"""🎨 A green map case hangs between an old brown post and a new honey-coloured one under a mossy gable."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-park-noticeboard",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for side,z,sw in [("l",.81,"shade"),("r",-.81,"sunflower")]:
        box("foundation-"+side,"footing-"+side,"shade","concrete-weathered",0,-.416,z,.170,.384,.180)
        box("shoe-"+side,"post-"+side,"sky","zinc-weathered",0,.098,z,.067,.112,.066)
        box("upright-"+side,"post-"+side,sw,"larch-weathered" if side=="l" else "larch-fresh",0,1.087,z,.061,.966,.061)
    box("case","case","grass","plywood-painted",0,1.45,0,.065,.501,.751)
    box("map","case","cream","poster-paper",.069,1.45,0,.003,.43,.674)
    for j in range(pick(5,4,3,2)):
        z=-.49+j*.225;y=1.249+(.103 if j%2 else 0)
        k.bead("park-"+str(j),"case","grass","poster-paper",(.073,y,z),(.001,.075,.096))
    k.rope("stream","case","sky","poster-paper",(.073,1.71,-.54),(.073,1.41,.56),.018,.019)
    for j,z in enumerate([-.716,.716]):box("door-stile-"+str(j),"door","grass","larch-painted",.080,1.45,z,.019,.498,.030)
    for j,y in enumerate([.977,1.922]):box("door-rail-"+str(j),"door","grass","larch-painted",.080,y,0,.019,.030,.74)
    for j,(dy,dz) in enumerate([(.11,.12),(.068,-.14),(-.084,-.072),(-.12,.071)][:pick(4,3,2,1)]):k.rope("crack-"+str(j),"door","ink","laminated-glass",(.084,1.60,.36),(.084,1.60+dy,.36+dz),.004,.003)
    for j,x in enumerate([-.135,.135]):
        r=k.rotation("roof",(0,0,1),(0,1,0))
        sec=[{"at":k.point("roof",pt),"rx":1.01,"ry":.024,"exponent":8,"rotation":r} for pt in [(0,2.148,0),(x*2,2.034,0)]]
        k._both("slope-"+str(j),"roof","grass" if j==0 else "shade","moss" if j==0 else "roof-deck","body",sec,(x,2.09,0),None)
    for side,z in [("l",.699),("r",-.699)]:
        k.rope("stay-"+side,"strut-"+side,"ink","gas-spring",(.006,1.552,z),(.064,1.79,z),.012,.011)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A green map case hangs between an old brown post and a new honey-coloured one under a mossy gable.","Ein grüner Schaukasten hängt zwischen altem braunem und neuem honigfarbenem Pfosten unter einem moosigen Giebeldach.")
    details=pick(text("Five map fields and four glass cracks.","Fünf Kartenflächen und vier Glasrisse."),text("Four fields, three cracks and two stays.","Vier Flächen, drei Risse und zwei Streben."),text("Three map fields beneath the roof.","Drei Kartenflächen unter dem Dach."),text("A stream, two map fields and one crack.","Ein Bach, zwei Kartenflächen und ein Riss."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
