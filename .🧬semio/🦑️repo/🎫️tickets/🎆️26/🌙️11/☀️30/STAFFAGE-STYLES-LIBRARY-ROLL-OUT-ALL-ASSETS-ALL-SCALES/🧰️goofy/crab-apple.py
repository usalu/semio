"""🎨 A short bent apple trunk opens into four fruit-laden arms around a lifted crown."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/crab-apple", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    k.bead("foot","root-plate","shade","crab-bark",(0,.072,0),(.31,.072,.26))
    for s,length,r in [("root-plate",.35,.233),("trunk",1.01,.22),("ld",4.78,.149)]:
        loft(s,s,"shade","crab-bark",[(.018,0,r,r),(length*.44,.027,r*.95,r*.89),(length+.03,0,r*.68,r*.71)])
    for i,base,end in [(1,2.21,1.79),(2,1.67,.8),(3,2.27,1.93),(4,1.6,.79)]:
        a="sc-"+str(i)
        k.rope(a+"a",a+"a","shade","crab-bark",k.frame(a+"a")[0],k.frame(a+"b")[0],.15,.12)
        k.rope(a+"b",a+"b","shade","crab-bark-young",k.frame(a+"b")[0],k.frame("fol-"+str(i))[0],.12,.091)
        f="fol-"+str(i)
        b(f,f,"grass","crab-leaf-sun",(0,.17,0),(pick(1.02,1.07,1.10,1.13),1.04,1.12))
        if scale<=200:
            b(f+"-shadow",f,"sky","crab-leaf-shade",(.31,.27,-.32),(.72,.76,.78))
        for j,(x,y,z) in enumerate([(-.32,-.81,.32),(.17,-.87,-.20),(.44,-.64,.42)][:pick(3,2,2,1)]):
            b(f+"-apple-"+str(j),f,"cherry","crab-fruit",(x,y,z),(.20,.224,.19))
    b("core","fol-core","grass","crab-leaf-shade",(0,.19,0),(1.72,1.45,1.61))
    b("top","fol-top","grass","crab-leaf-sun",(0,0,0),(1.2,.98,1.13))
    details=pick(text("Red crab apples hang in threes.","Rote Zieräpfel hängen in Dreiergruppen."),text("Pairs of apples cling to divided crowns.","Apfelpaare unter geteilten Kronen."),text("Large paired fruit markers.","Große paarige Fruchtpunkte."),text("One red apple at each outer arm.","Ein roter Apfel an jedem Außenast."))
    k.carried()
    k.finish()
    story = text("A short bent apple trunk opens into four fruit-laden arms around a lifted crown.","Ein kurzer gebogener Apfelstamm öffnet sich in vier fruchtbeladene Arme um eine hohe Krone.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
