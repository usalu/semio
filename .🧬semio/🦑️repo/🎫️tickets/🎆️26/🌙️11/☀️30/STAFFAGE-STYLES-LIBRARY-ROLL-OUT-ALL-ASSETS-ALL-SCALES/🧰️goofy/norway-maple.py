"""🌿 A stout Norway maple gathers broad five-point leaf pads into a high rounded canopy."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/norway-maple",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("flare","root-plate","shade","maple-bark","y",[(0,0,.68,.59),(.14,.02,.56,.52),(.32,0,.44,.42)])
    for name,length,base,end in [("stem",2.9,.45,.39),("leader-1",5.8,.40,.30),("leader-2",4.2,.31,.22),("leader-3",4.3,.23,.095)]:
        loft(name,name,"shade","maple-bark",[(0,0,base,base),(.56*length,.035,base*.87,base*.89),(length+.03,0,end,end)])
    for tier,letters,width in [(1,"abcd",2.52),(2,"abcd",2.68),(3,"abc",2.43),(4,"abc",2.13),(5,"ab",1.77)]:
        for i in letters:
            a="limb-"+str(tier)+i; f="fol-"+a
            join(a,f,.213,.102,"maple-bark-young")
            x,y,z=k.frame(f)[0]
            k.bead(f,f,"grass","maple-leaf-sun",(x,y+.30,z),(width,1.71,width*.97))
            for j,(dx,dy,dz) in enumerate([(.53,.59,.09),(-.49,.46,.24),(.08,.38,-.56),(-.12,.29,.61)][:pick(4,3,2,1)]):
                k.bead(f+"-point-"+str(j),f,"sky" if j==2 else "grass","maple-leaf-shade" if j==2 else "maple-leaf-sun",(x+width*dx,y+dy,z+width*dz),(.65*width,1.28,.65*width))
    for f,span,high in [("fol-core-low",2.76,2.31),("fol-core-high",2.51,2.51),("fol-top",1.62,1.91)]:
        x,y,z=k.frame(f)[0];k.bead(f,f,"grass","maple-leaf-sun",(x,y+.56,z),(span,high,span*.96))
    details=pick(text("Four side points around each maple palm.","Vier seitliche Spitzen um jede Ahornhand."),text("Triple projecting leaf points.","Dreifach vorspringende Blattspitzen."),text("Paired leaf points on a rounded pad.","Gepaarte Blattspitzen am runden Polster."),text("One raised point on each broad palm.","Eine erhöhte Spitze an jeder breiten Handfläche."))
    k.carried()
    k.finish()
    story = text("A stout Norway maple gathers broad five-point leaf pads into a high rounded canopy.","Ein kräftiger Spitzahorn bündelt breite fünfspitzige Laubpolster zu einer hohen runden Krone.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
