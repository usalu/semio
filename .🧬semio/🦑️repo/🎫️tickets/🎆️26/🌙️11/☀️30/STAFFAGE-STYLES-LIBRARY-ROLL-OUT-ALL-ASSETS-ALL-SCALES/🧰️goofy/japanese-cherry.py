"""🌿 Five arching boughs lift a ring of cherry blossom around a high pink pompom."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/japanese-cherry",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("base","root-plate","shade","cherry-bark",[(0,0,.37,.31),(.13,0,.28,.26),(.37,0,.21,.20)])
    loft("trunk","trunk","shade","cherry-bark",[(0,0,.22,.21),(.64,.02,.205,.20),(1.62,0,.17,.17)])
    join("up-c","fol-top",.15,.079,"cherry-bark")
    for i,wide in enumerate([1.13,1.08,1.06,1.15,1.10],1):
        limb="sc-"+str(i); f="fol-"+str(i)
        join(limb+"a",limb+"b",.177,.128,"cherry-bark")
        join(limb+"b",f,.135,.077,"cherry-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(f+"-leaves",f,"grass","cherry-leaf-sun",(x,y-.25,z),(wide,.80,wide*.93))
        k.bead(f+"-blossom",f,"cherry","cherry-blossom",(x+.035,y+.25,z),(wide*.88,.79,wide*.84))
        for j,(dx,dy,dz) in enumerate([(.53,.43,.20),(-.42,.51,.25),(.19,.62,-.42),(-.43,.34,-.42)][:pick(4,3,2,1)]):
            k.bead(f+"-petal-"+str(j),f,"cream" if j==2 else "cherry","cherry-blossom",(x+dx,y+dy,z+dz),(.49,.44,.47))
    for f,span in [("fol-core",1.58),("fol-top",.79)]:
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"cherry","cherry-blossom",(x,y,z),(span,span*.86,span*.97))
    details=pick(text("Four puffed petals include a pale outer blossom.","Vier dicke Blütenblätter mit heller Außenblüte."),text("Pink and cream petals form three lobes.","Rosa und cremefarbene Blüten bilden drei Lappen."),text("Pairs of petals on green cups.","Blütenpaare in grünen Schalen."),text("Simple blossom caps above green leaves.","Einfache Blütenkappen über grünem Laub."))
    k.carried()
    k.finish()
    story = text("Five arching boughs lift a ring of cherry blossom around a high pink pompom.","Fünf gebogene Äste tragen einen Kirschblütenring um einen hohen rosa Blütenball.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
