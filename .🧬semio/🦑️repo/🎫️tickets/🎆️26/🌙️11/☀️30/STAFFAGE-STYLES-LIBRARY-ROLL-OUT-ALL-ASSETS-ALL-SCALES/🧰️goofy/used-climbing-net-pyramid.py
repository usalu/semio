"""🎨 Four sloping rope ladders meet at a yellow cap; one replacement line flashes blue above the rubber anchor boots."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-climbing-net-pyramid",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.rope("mast","mast","cream","steel-galvanised-weathered",(0,.080,0),(0,3.83,0),.079,.07)
    k.bead("crown","head","sunflower","aluminium-cast-weathered",(0,3.88,0),(.138,.12,.138))
    k.bead("rust","mast","shade","steel-rusted",(0,.084,0),(.085,.08,.085))
    levels=pick(8,7,5,4)
    for h,(bone,dx,dz) in enumerate([("net-front",1,0),("net-left",0,1),("net-back",-1,0),("net-right",0,-1)]):
        def pos(r,t,y):return (dx*r-dz*r*t,y,dz*r+dx*r*t)
        for j,t in enumerate([-1,-.46,0,.46] if scale<=100 else [-1,0]):
            sw="sky" if h==0 and j==0 else "cherry"
            k.rope("radial-"+str(h)+"-"+str(j),bone,sw,"rope-cover-new" if sw=="sky" else "rope-cover-weathered",pos(3,t,.105),pos(.089,t,3.85),pick(.031,.035,.043,.053),.022)
        for j in range(levels):
            f=(j+.37)/levels
            r=3*(1-f)+.089*f
            y=.105+3.745*f
            b=bone
            k.rope("step-"+str(h)+"-"+str(j),b,"cherry","rope-cover-weathered",pos(r,-1,y),pos(r,1,y),pick(.024,.032,.039,.05),pick(.024,.032,.039,.05))
            if scale<=100 and j%2==0:k.bead("clip-"+str(h)+"-"+str(j),bone,"cream","aluminium-cast-weathered",pos(r,0,y),(.046,.044,.046))
    for j,(b,start,end) in enumerate([("sag-a",0,.30),("sag-b",.60,.30)]):
        k.rope("loose-tread-"+str(j),b,"cherry","rope-cover-weathered",(start,.119,-3),(end,.101,-3),.019,.018)
    for name,x,z in [("fl",3,3),("fr",3,-3),("bl",-3,3),("br",-3,-3)]:
        k.bead("shoe-"+name,"hood-"+name,"ink","epdm-weathered",(x,.086,z),(.124,.086,.124))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Four sloping rope ladders meet at a yellow cap; one replacement line flashes blue above the rubber anchor boots.","Vier schräge Strickleitern treffen sich an einer gelben Kappe; über den Gummifüßen leuchtet ein blaues Ersatzseil.")
    details=pick(text("Eight climbing tiers and visible cast clips.","Acht Kletterebenen mit sichtbaren Gussklemmen."),text("Seven tiers flank the central mast.","Sieben Ebenen umgeben den Mittelmast."),text("Five broad steps per face.","Fünf kräftige Stufen pro Seite."),text("Four thick rungs and a blue radial.","Vier dicke Sprossen und ein blaues Radialseil."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
