"""🌿 Four airy compound sprays stretch beyond a tall bole with a narrow feathered tip."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/honey-locust",scale)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("root","root-plate","shade","honey-locust-bark",[(0,0,.49,.45),(.16,.01,.37,.35),(.46,0,.285,.28)])
    for name,length,base,end in [("trunk",2.55,.29,.26),("leader-1",3.5,.26,.20),("leader-2",3.5,.21,.15),("leader-3",4.1,.16,.07)]:
        loft(name,name,"shade","honey-locust-bark",[(0,0,base,base),(length*.63,.034,base*.86,base*.87),(length,0,end,end)])
    for group,i,length,width in [("main",1,1.19,.87),("main",2,1.13,.91),("main",3,1.18,.92),("main",4,1.15,.84),("riser",1,1.33,1.19),("riser",2,1.27,1.15),("riser",3,1.31,1.12),("riser",4,1.41,1.17),("upper",1,1.44,1.01),("upper",2,1.39,1.06)]:
        s=group+"-"+str(i); f="fol-"+s
        join(s,s+"-2",.176,.126,"honey-locust-bark-young")
        if group=="main":
            join(s+"-2",s+"-3",.13,.095,"honey-locust-bark-young")
            join(s+"-3",f,.099,.062,"honey-locust-bark-young")
        else:
            join(s+"-2",f,.123,.066,"honey-locust-bark-young")
        b(s+"-pad",f,"grass","honey-locust-leaf-sun",(.13,0,0),(length,width,width*.92))
        for j,(u,v,w) in enumerate([(.32,.54,.24),(.48,-.48,-.32),(-.39,.38,-.31),(-.28,-.43,.30)][:pick(4,3,2,1)]):
            b(s+"-leaflet-"+str(j),f,"sky" if j==2 else "grass","honey-locust-leaf-shade" if j==2 else "honey-locust-leaf-sun",(u*length,v*width,w*width),(.64*length,.70*width,.68*width))
    for j,(u,v,w,r) in enumerate([(3.7,0,0,1.26),(2.3,.39,-.08,1.35),(1.2,-.54,.21,1.22)]):
        b("tip-"+str(j),"leader-3","grass","honey-locust-leaf-sun",(u,v,w),(r,.87*r,.94*r))
    details=pick(text("Four leaflets along each airy pad.","Vier Fiedern an jedem lockeren Polster."),text("Triple leaflets separate light and shade.","Drei Fiedern trennen Licht und Schatten."),text("A pair of leaflets alongside the core.","Ein Fiederpaar am Kern."),text("Double-ended leaf pads and a slim crown.","Doppelte Blattpolster und schmale Krone."))
    k.carried()
    k.finish()
    story = text("Four airy compound sprays stretch beyond a tall bole with a narrow feathered tip.","Vier lockere Fiederschöpfe ragen über einen hohen Stamm mit schmaler Federspitze hinaus.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
