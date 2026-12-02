"""🎨 Three red seat buns meet three blue back cushions between rolled yellow arms."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/three-seat-sofa",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,(x,z) in enumerate([(.130,-.335),(.130,.335),(1.870,-.335),(1.870,.335)]):
        k.egg("foot-"+str(i),"frame","shade","beech-timber","y",[(0,x,.055,.049),(.030,x,.064,.057),(.110,x,.042,.044)],cz=z)
    box("plinth","frame","shade","birch-plywood",1,.169,0,.958,.074,.405)
    for tag,x in [("left",.105),("right",1.895)]:
        k.egg("arm-"+tag,"arm-"+tag,"sunflower","upholstery-fabric","y",[(.205,x,.092,.402),(.307,x,.108,.427),(.563,x,.100,.423),(.613,x,.078,.395)],exponent=4)
    for j,x in enumerate([.466,1.000,1.534],1):
        f=f"seat-{j}";b=f"back-{j}"
        k.egg(f,f,"cherry","upholstery-fabric","y",[(.234,x,.24,.31),(.28,x,.267,.343),(.425,x,.267,.34),(.473,x,.234,.304)],exponent=4,cz=-.079)
        k.egg(b,b,"sky","upholstery-fabric","y",[(.365,x,.240,.10),(.476,x,.265,.123),(.741,x,.268,.127),(.848,x,.232,.088)],exponent=4,cz=.305)
        for i,z in enumerate([-.068,.068][:pick(2,1,1,0)]):
            k.bead(b+"-button-"+str(i),b,"cream","upholstery-fabric",(x+z,.64,.184),(.024,pick(.021,.025,.030,.032),.016))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Three red seat buns meet three blue back cushions between rolled yellow arms.","Drei rote Sitzpolster treffen zwischen gerollten gelben Armlehnen auf drei blaue Rückenpolster.")
    details=pick(text("Two ivory buttons per back.","Zwei helle Knöpfe pro Lehne."),text("One button on each back.","Ein Knopf pro Lehne."),text("One larger button per cushion.","Ein größerer Knopf pro Polster."),text("Plain blue back cushions.","Glatte blaue Rückenpolster."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
