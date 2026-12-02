"""🌿 Pleated palm fans turn round a tall fibrous stem."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/windmill-palm",scale,pen={200:.065,500:.045}.get(scale))
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("foot","root-plate","shade","hemp-palm-fibre","y",[(0,0,.24,.22),(.28,0,.21,.21),(.49,0,.18,.18)])
    for a,z in [("stem-1","stem-2"),("stem-2","stem-3"),("stem-3","crown")]:join(a,z,.183,.16,"shade","hemp-palm-fibre")
    n=pick(12,10,9,7)
    for i,tag in enumerate(["r1","l1","r2","l2","r3","l3","r4","l4","r5","l5","r6","l6"][:n]):
        a="lf-"+tag+"a";f="lf-"+tag+"b"
        x,y,z=k.frame(f)[0];dx=1 if x>0 else -1
        k.rope(a,a,"grass","hemp-palm-stem",k.frame(a)[0],(x,y,z),.048,.043)
        ribs=pick(5,5,3,3)
        for j in range(ribs):
            off=(j/(ribs-1)-.5)*1.00
            k.rope(f+"-fan-"+str(j),f,"grass","hemp-palm-leaf",(x,y,z),(x+.54*dx,y+.32+(.5-abs(off))*.55,z+off),pick(.102,.12,.17,.19),.056)
    for i in range(pick(7,5,3,1)):
        k.bead("collar-"+str(i),"crown","sunflower","dead-palm-leaf",(-.018,5.75+i*.078,0),(.27,.071,.26))
    k.carried()
    k.finish()
    story=text("Pleated palm fans turn round a tall fibrous stem.","Gefaltete Palmfächer drehen sich um einen hohen faserigen Stamm.")
    details=pick(text("Five folds and seven fibre collars.","Fünf Falten und sieben Faserringe."),text("Ten fans on five collars.","Zehn Fächer über fünf Ringen."),text("Nine triple fans.","Neun Dreifachfächer."),text("Seven broad fans with one collar.","Sieben breite Fächer mit einem Ring."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
