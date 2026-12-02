"""🌿 Two low branch stubs interrupt a tall bare trunk below an open umbrella of needle pads."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/scots-pine",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for s,length,base,end in [("root-plate",.4,.60,.44),("trunk-1",7,.45,.37),("trunk-2",6,.38,.28),("trunk-3",4.2,.29,.19),("leader",2.8,.20,.09)]:
        loft(s,s,"sunflower" if s in ("trunk-3","leader") else "shade","pine-bark-upper" if s in ("trunk-3","leader") else "pine-bark-lower",[(0,0,base,base),(.6*length,.025,base*.89,base*.88),(length+.01,0,end,end)])
    for name,length in [("stub-w",.9),("stub-e",.8)]:
        loft(name,name,"shade","pine-bark-lower",[(0,0,.19,.175),(length*.63,.025,.13,.12),(length,0,.078,.073)])
    for name,width,depth in [("w3",2.37,1.66),("e3",2.53,1.74),("w1",2.84,1.99),("e1",2.79,1.91),("w2",2.29,1.89),("e2",2.33,1.74)]:
        a="limb-"+name;f="pl-"+name
        k.rope(a,a,"sunflower","pine-bark-upper",k.frame(a)[0],k.frame(f)[0],.21,.117)
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"grass","pine-needles-sun",(x,y+.39,z),(width,.91,depth))
        for j,(dx,dy,dz) in enumerate([(.45,.44,.17),(-.49,.27,-.26),(.03,.13,.51),(.17,.18,-.52)][:pick(4,3,2,1)]):
            k.bead(f+"-spray-"+str(j),f,"sky" if j==2 else "grass","pine-needles-shade" if j==2 else "pine-needles-sun",(x+dx*width,y+dy,z+dz*depth),(.64*width,.78,.62*depth))
    k.bead("top","pl-top","grass","pine-needles-sun",(-.11,21.03,0),(2.12,1.14,1.94))
    details=pick(text("Four side sprays per flattened umbrella, with blue needle shade.","Vier Seitenschöpfe pro flachem Schirm mit blauem Nadelschatten."),text("Triple sprays over ochre branches.","Drei Schöpfe über ockerfarbenen Ästen."),text("Pairs of overlapping needle pads.","Paarweise überlappende Nadelpolster."),text("Broad single-lobed umbrellas above a bare bole.","Breite einlappige Schirme über kahlem Stamm."))
    k.carried()
    k.finish()
    story = text("Two low branch stubs interrupt a tall bare trunk below an open umbrella of needle pads.","Zwei tiefe Aststummel unterbrechen einen hohen kahlen Stamm unter einem lockeren Schirm aus Nadelpolstern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
