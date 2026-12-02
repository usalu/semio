"""🌿 A squat fig spreads broad fingered leaves over six low, bent arms."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/fig-tree",scale)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("stool","root-plate","shade","fig-tree-bark",[(0,0,.33,.32),(.11,0,.26,.24),(.32,0,.20,.18)])
    for name,length,base,end in [("trunk",.5,.20,.17),("leader-1",1.4,.16,.122),("leader-2",1.5,.122,.091),("leader-3",1.1,.09,.055)]:
        loft(name,name,"shade","fig-tree-bark",[(0,0,base,base),(length+.02,0,end,end)])
    for group,names in [("main",range(1,7)),("riser",range(1,7)),("upper",range(1,3))]:
        for i in names:
            s=group+"-"+str(i)
            f="fol-"+s
            join(s,s+"-2",.128,.097,"fig-tree-bark-young")
            if group=="main":
                join(s+"-2",s+"-3",.099,.080,"fig-tree-bark-young")
                join(s+"-3",f,.081,.055,"fig-tree-bark-young")
            else:
                join(s+"-2",f,.095,.051,"fig-tree-bark-young")
            b(s+"-palm",f,"grass","fig-tree-leaf-sun",(.13,0,0),(pick(.68,.72,.76,.80),.77,.76))
            for j,(u,v,w) in enumerate([(.43,.45,.15),(.48,-.35,.24),(.31,.09,-.46),(.31,-.42,-.22)][:pick(4,3,2,1)]):
                b(s+"-finger-"+str(j),f,"sky" if j==3 else "grass","fig-tree-leaf-shade" if j==3 else "fig-tree-leaf-sun",(u,v,w),(.46,.51,.48))
    b("terminal-leaf","leader-3","grass","fig-tree-leaf-sun",(1.27,0,0),(.64,.74,.71))
    details=pick(text("Four fingers on broad palm leaves.","Vier Finger an breiten Handblättern."),text("Three broad fingers per leaf pad.","Drei breite Finger je Blattpolster."),text("Twin fingers at every pad.","Zwei Finger je Polster."),text("Broad palms with a single projecting finger.","Breite Handflächen mit einem vorstehenden Finger."))
    k.carried()
    k.finish()
    story = text("A squat fig spreads broad fingered leaves over six low, bent arms.","Eine gedrungene Feige spreizt breite gefingerte Blätter über sechs niedrigen gebogenen Armen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
