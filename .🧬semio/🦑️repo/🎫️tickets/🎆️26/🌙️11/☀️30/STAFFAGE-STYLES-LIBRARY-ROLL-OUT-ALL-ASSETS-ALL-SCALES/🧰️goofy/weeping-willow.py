"""🌿 Long green tassels hang from two sweeping willow arms."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/weeping-willow",scale,pen=None)
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("butt","root-plate","shade","willow-bark","y",[(0,0,.67,.61),(.27,0,.55,.49),(.71,0,.38,.35)])
    k.egg("lower","trunk-1","shade","willow-bark","y",[(.24,0,.43,.38),(1.2,0,.37,.35),(2.28,0,.32,.30)])
    join("trunk-2","limb-w-a",.32,.27,"shade","willow-bark")
    for side,sign in [("w",-1),("e",1)]:
        a="limb-"+side+"-"
        join(a+"a",a+"b",.31,.24,"shade","willow-wood")
        join(a+"b",a+"c",.24,.17,"shade","willow-wood")
        c="cap-"+side;x,y,z=k.frame(c)[0]
        k.bead(c,c,"grass","willow-leaf",(x,y+.62,0),(3.25,1.45,3.8))
        for j in (1,2,3,4):
            f="curt-"+side+str(j);x,y,z=k.frame(f)[0]
            reach=[5.7,5.9,5.05,3.12][j-1]
            for i,offset in enumerate([-.84,.84,0,-.43,.43][:pick(5,4,3,2)]):
                z=reach*offset
                k.rope(f+"-arch-"+str(i),f,"grass","willow-leaf",(x-sign*.8,y-.05,0),(x+.39*sign,y+.24,z),.42,.32)
                k.egg(f+"-fall-"+str(i),f,"grass","willow-leaf","y",[(y-6.1+(j%2)*.52,x+.55*sign,.14,.16),(y-4.9,x+.51*sign,.41,.47),(y-2.7,x+.39*sign,.66,.68),(y-.38,x+.32*sign,.79,.80),(y+.27,x+.29*sign,.31,.38)],cz=z)
    k.carried()
    k.finish()
    story=text("Long green tassels hang from two sweeping willow arms.","Lange grüne Quasten hängen von zwei geschwungenen Weidenästen.")
    details=pick(text("Five pendants per bough.","Fünf Vorhänge pro Ast."),text("Four pendants.","Vier Vorhänge."),text("Three pendants.","Drei Vorhänge."),text("Two broad curtains.","Zwei breite Vorhänge."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
