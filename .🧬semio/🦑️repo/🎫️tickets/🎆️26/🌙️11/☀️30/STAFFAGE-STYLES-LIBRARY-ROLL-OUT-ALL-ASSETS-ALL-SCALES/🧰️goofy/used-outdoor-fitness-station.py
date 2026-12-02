"""🎨 Green pull-up posts, red dip rails and a sloping timber bench form three exercise stations over buried foundations."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-outdoor-fitness-station",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for b,x,w in [("a",0,.25),("b",1.4,.25),("dip-front",2.1,.38),("dip-rear",3.5,.38),("bench-low",4.42,.34),("bench-high",5.47,.34)]:
        box("base-"+b,"footing-"+b,"shade","concrete",x,-.45,0,.25 if x<2 else .15,.35,w)
    for b,x in [("post-a",0),("post-b",1.4)]:
        k.rope(b,b,"grass","steel-painted",(x,-.54,0),(x,2.458,0),.059,.062)
        k.bead(b+"-rust",b,"shade","rust",(x,.069,0),(.066,.075,.066))
    for b,y in [("bar-high",2.35),("bar-low",1.0)]:
        k.rope(b,b,"cream","steel-galvanised",(.063,y,0),(1.336,y,0),.025,.025)
        for j,x in enumerate([.143,1.26]):k.bead(b+str(j),b,"sunflower","steel-worn",(x,y,0),(.088,.037,.036))
    for b,x in [("dip-post-front",2.1),("dip-post-rear",3.50)]:
        for j,z in enumerate([-.26,.26]):k.rope(b+str(j),b,"grass","steel-painted",(x,-.42,z),(x,1.235,z),.030,.028)
    for b,z in [("dip-bar-l",.26),("dip-bar-r",-.26)]:k.rope(b,b,"cherry","steel-painted",(1.96,1.25,z),(3.64,1.25,z),.030,.030)
    for b,x,y in [("bench-frame-low",4.42,.374),("bench-frame-high",5.47,.62)]:
        k.rope(b,b,"grass","steel-painted",(x,-.42,0),(x,y,0),.045,.040)
        k.rope(b+"-yoke",b,"grass","steel-painted",(x,y,-.211),(x,y,.211),.028,.028)
    for j,z in enumerate([-.148,0,.148]):
        k.rope("slat-"+str(j),"bench-board","shade","robinia-weathered",(4.30,.365,z),(5.60,.652,z),.071,.071)
    k.rope("roller-stay","bench-frame-high","grass","steel-painted",(5.472,.607,0),(5.493,.825,0),.028,.026)
    k.rope("ankle-roll","bench-frame-high","ink","epdm-worn",(5.493,.825,-.23),(5.493,.825,.23),.064,.064)
    for j in range(pick(4,3,2,1)):
        k.bead("worn-"+str(j),"bar-high","shade","steel-worn",(.40+j*.19,2.347,.022),(.041,.009,.006))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Green pull-up posts, red dip rails and a sloping timber bench form three exercise stations over buried foundations.","Grüne Klimmzugstangen, rote Barren und eine schräge Holzbank bilden drei Stationen über eingegrabenen Fundamenten.")
    details=pick(text("Four worn grip patches and twin cast collars.","Vier Griffspuren und zwei Gussschellen."),text("Three grip scars and individual bench slats.","Drei Griffspuren und einzelne Bankleisten."),text("Two scars and a black foot roller.","Zwei Spuren und eine schwarze Fußrolle."),text("Three slats and one worn grip.","Drei Leisten und ein abgenutzter Griff."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
