"""🌿 Red berry clusters hang in the gaps below a slender rowan's feathered leaf pads."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/rowan",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    for s,length,base,end in [("root-plate",.4,.33,.23),("trunk",2.1,.235,.195),("leader",3.5,.20,.13),("leader-top",3.1,.14,.054)]:
        loft(s,s,"shade","rowan-bark",[(0,0,base,base),(.56*length,.014,base*.84,base*.87),(length,0,end,end)])
    for i,r in enumerate([.91,.96,.85,.85,.89,.83,.77,.71,.65],1):
        a="limb-"+str(i);f="fol-"+str(i)
        join(a,f,.116,.067,"rowan-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"grass","rowan-leaf-sun",(x,y+.10,z),(r,.76*r,r*.93))
        if scale<=200:
            k.bead(f+"-feather",f,"grass","rowan-leaf-sun",(x+.37*r,y+.26,z-.21*r),(.62*r,.51*r,.65*r))
        if scale<=100:
            k.bead(f+"-shade",f,"sky","rowan-leaf-shade",(x-.35*r,y+.11,z+.29*r),(.56*r,.46*r,.53*r))
        for j,(dx,dy,dz) in enumerate([(.29,-.48,.29),(.06,-.57,.35),(.20,-.61,.12),(.39,-.49,.07)][:pick(4,3,2,1)]):
            k.bead(f+"-berry-"+str(j),f,"cherry","rowan-berry",(x+dx*r,y+dy*r,z+dz*r),(pick(.136,.148,.166,.197),.161,.151))
    for f,span,high in [("fol-top",.70,.82),("fol-core",1.14,1.42)]:
        x,y,z=k.frame(f)[0];k.bead(f,f,"grass","rowan-leaf-sun",(x,y+.10,z),(span,high,span))
    details=pick(text("Four red berries below each feathered pad.","Vier rote Beeren unter jedem Fiederpolster."),text("Triple red berries below pairs of leaflets.","Drei rote Beeren unter Fiederpaaren."),text("Two berries beneath twin pads.","Zwei Beeren unter doppelten Polstern."),text("One enlarged berry beneath each leaf mass.","Eine große Beere unter jedem Laubpolster."))
    k.carried()
    k.finish()
    story = text("Red berry clusters hang in the gaps below a slender rowan's feathered leaf pads.","Rote Beerendolden hängen in den Lücken unter den gefiederten Laubpolstern einer schlanken Eberesche.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
