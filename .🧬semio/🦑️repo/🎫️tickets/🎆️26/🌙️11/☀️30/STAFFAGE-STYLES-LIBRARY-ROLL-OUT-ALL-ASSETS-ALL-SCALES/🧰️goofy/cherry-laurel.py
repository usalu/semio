"""🎨 Five fans of broad leathery leaves spread over a low forked thicket."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/cherry-laurel", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    k.bead("foot","root-plate","shade","bark-mulch",(0,.029,0),(.38,.029,.28))
    for i,length,rise,width,depth in [(1,1.33,.40,.73,.77),(2,1.38,.36,.78,.70),(3,1.28,.39,.78,.73),(4,1.70,.47,.77,.71),(5,1.11,.25,.71,.67)]:
        s="stem-"+str(i)
        h(s,s,"shade","laurel-bark",.08,length+.07,.074)
        c="crown-"+str(i)
        b("fan-"+str(i),c,"grass","laurel-leaf",(rise,0,0),(pick(.80,.83,.85,.88),width,depth))
        signs=[(1,1),(-1,1),(1,-1),(-1,-1)]
        for j,(v,w) in enumerate(signs[:pick(4,3,2,1)]):
            b("paddle-"+str(i)+"-"+str(j),c,"sky" if j==2 else "grass","laurel-leaf",(rise+.07,v*width*.70,w*depth*.63),(pick(.48,.52,.57,.6),.42,.39))
    details=pick(text("Four leathery blades flank each fan.","Vier ledrige Blätter säumen jeden Fächer."),text("Three folded blades per fan.","Drei gefaltete Blätter pro Fächer."),text("Two side paddles per stem.","Zwei Seitenblätter pro Stiel."),text("Broad joined double lobes.","Breite verbundene Doppellappen."))
    k.carried()
    k.finish()
    story = text("Five fans of broad leathery leaves spread over a low forked thicket.","Fünf Fächer breiter ledriger Blätter spannen sich über eine niedrige Astgabel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
