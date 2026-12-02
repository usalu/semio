"""🌿 Blue flower bunches drip through a timber pergola."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/wisteria-pergola",scale,pen={200:.08,500:.055}.get(scale))
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    for f in ["post-fl","post-fr","post-bl","post-br"]:
        x,y,z=k.frame(f)[0]
        k.egg(f,f,"shade","timber-c24","y",[(0,x,.078,.078),(2.65,x,.078,.078)],exponent=8,cz=z)
    for f,z in [("beam-l",1),("beam-r",-1)]:
        k.egg(f,f,"shade","timber-c24","x",[(-1.79,2.59,.102,.088),(1.79,2.59,.102,.088)],exponent=8,cz=z)
    for i,x in enumerate([-1.49,-.75,0,.75,1.49]):
        k.egg("rafter-"+str(i),"rafters","sunflower","timber-c24","z",[(-1.37,x,.074,.071),(1.37,x,.074,.071)],exponent=8,cz=2.74)
    k.egg("vine","trunk","shade","wisteria-wood","y",[(0,1.28,.092,.084),(.95,1.23,.077,.075),(1.68,1.44,.072,.062),(2.48,1.37,.060,.055),(2.91,1.28,.054,.049)],cz=-.83)
    for j in range(1,5):
        f="canopy-"+str(j);x=-1.34+.87*(j-1)
        k.bead(f,f,"grass","wisteria-leaf",(x,2.97,0),(.54,.154,1.29))
    for j in [1,3,4,6,7,9,10,11,13,2,5,8,12][:pick(13,11,9,7)]:
        f="raceme-"+str(j);x,y,z=k.frame(f)[0]
        k.egg(f,f,"sky","wisteria-flower","y",[(y-.59,x,.031,.034),(y-.38,x+.009,.092,.098),(y-.16,x,.117,.109),(y+.075,x,.05,.052)],cz=z)
        if scale<=100:k.bead(f+"-petal",f,"cream","wisteria-flower",(x+.055,y-.21,z+.062),(.064,.063,.050))
    k.carried()
    k.finish()
    story=text("Blue flower bunches drip through a timber pergola.","Blaue Blütentrauben hängen durch eine Holzpergola.")
    details=pick(text("Thirteen bunches with pale petals.","Dreizehn Trauben mit hellen Blüten."),text("Eleven bunches with pale petals.","Elf Trauben mit hellen Blüten."),text("Nine blue bunches.","Neun blaue Trauben."),text("Seven broad bunches.","Sieben breite Trauben."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
