"""🎨 A golden picnic top and two red bench planks straddle blue A-frames."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/picnic-table",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,z in enumerate([-.655,.655]):
        for j,sg in enumerate([-1,1]):
            x=.680*sg
            k.egg("leg-"+str(i)+str(j),"frame","sky","pine-timber","y",[(0,x,.044,.047),(.080,x-sg*.042,.046,.048),(.662,sg*.179,.044,.047),(.712,sg*.161,.046,.049)],exponent=7,cz=z)
        box("brace-"+str(i),"frame","shade","pine-timber",0,.357,z,.683,.040,.037)
        for tag,x in [("l",-.589),("r",.589)]:
            k.bead("gusset-"+tag+str(i),"bench-"+tag,"sky","steel-galvanised",(x,.383,z),(.096,.040,.046))
    n=pick(5,5,4,3)
    for i in range(n):
        x=-.353+(i+.5)*.706/n
        box("plank-"+str(i),"top","sunflower","pine-timber",x,.729,0,.346/n,.022,.90)
    for tag,sg in [("l",-1),("r",1)]:
        box("seat-"+tag,"bench-"+tag,"cherry","pine-timber",sg*.626,.411,0,.125,.032,.894)
        if scale<=100:
            for j,z in enumerate([-.652,.652]):k.bead("bolt-"+tag+str(j),"bench-"+tag,"ink","steel-galvanised",(sg*.625,.446,z),(.013,.005,.014))
    if scale==50:k.bead("pine-knot","top","shade","pine-timber",(.14,.751,.38),(.023,.003,.077))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A golden picnic top and two red bench planks straddle blue A-frames.","Eine goldene Tischplatte und zwei rote Bankbohlen sitzen auf blauen A-Gestellen.")
    details=pick(text("Five boards, bolt heads and a pine knot.","Fünf Bretter, Bolzenköpfe und ein Astauge."),text("Five boards and bolt heads.","Fünf Bretter und Bolzenköpfe."),text("Four thick boards.","Vier dicke Bretter."),text("Three bold boards.","Drei kräftige Bretter."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
