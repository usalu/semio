"""🎨 A cherry chaise and a two-seat sofa wait on moving blankets with their feet bagged nearby."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-corner-sofa",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("main-blanket","blanket-main","sky","moving-blanket",.775,.004,-.5,.9,.004,1.00)
    box("chaise-blanket","blanket-chaise","sky","moving-blanket",2.275,.008,-.475,.475,.008,1.00)
    box("main-base","main","shade","chipboard-p2",.83,.110,0,.825,.102,.473)
    box("chaise-base","chaise","shade","spruce-c24",2.23,.114,-.475,.426,.098,.943)
    box("main-arm","main","sunflower","fabric-faded",.087,.269,0,.084,.257,.47)
    box("long-arm","chaise","sunflower","fabric-faded",2.663,.273,-.475,.083,.255,.942)
    for f,x,y,z,rx,rz in [("seat-1",.54,.299,-.10,.365,.360),("seat-2",1.276,.311,-.10,.369,.362),("chaise-seat",2.196,.308,-.559,.377,.847)]:
        box(f,f,"cherry","fabric-worn",x,y,z,rx,.104,rz)
    for i,(f,x) in enumerate([("back-1",.54),("back-2",1.27),("chaise-back",2.2)]):
        box(f,f,"sky","fibre-fill",x,.511,.330,.354,.250-.014*(i%2),.129)
        for j in range(pick(2,1,1,0)):
            k.bead(f+"-button-"+str(j),f,"cream","fabric-faded",(x+(-.112 if j==0 else .112),.546,.200),(.017,.017,.007))
    box("tote-floor","tote","grass","pp-woven",.80,.016,-1,.152,.008,.083)
    for j in range(8):
        f="foot-"+str(j+1);x,y,z=k.frame(f)[0]
        k.bead(f,f,"shade","beech-lacquered",(x,y+.027,z),(.028,.027,.028))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A cherry chaise and a two-seat sofa wait on moving blankets with their feet bagged nearby.","Eine rote Chaiselongue und ein Zweisitzer warten auf Umzugsdecken neben ihren verpackten Füßen.")
    details=pick(text("Twin upholstery buttons.","Zwei Polsterknöpfe."),text("One button on each back.","Ein Knopf je Lehne."),text("Single buttons and loose feet.","Einzelknöpfe und lose Füße."),text("Plain backs with broad arm pads.","Glatte Lehnen mit breiten Armkissen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
