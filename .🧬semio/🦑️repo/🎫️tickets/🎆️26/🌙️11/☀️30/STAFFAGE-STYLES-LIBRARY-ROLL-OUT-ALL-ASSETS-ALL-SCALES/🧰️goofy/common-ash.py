"""🎨 Three upright forks hold a high open crown of flattened, winged leaf sprays."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/common-ash", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    k.bead("collar","root-plate","shade","ash-bark",(0,.11,0),(.67,.11,.62))
    for name,length,base,tip in [("trunk",5.05,.48,.41),("s1",4.5,.42,.33),("lead-a",6.07,.31,.23),("lead-a-b",6.02,.23,.11),("lead-b",5.42,.285,.18),("lead-b-b",5.37,.19,.09),("lead-c",4.73,.26,.17),("lead-c-b",4.39,.17,.07)]:
        loft(name,name,"shade","ash-bark",[(0,0,base,base),(.57*length,-.03,base*.85,base*.91),(length,0,tip,tip)])
    loft("base","root-plate","shade","ash-bark",[(.018,0,.61,.56),(.22,.012,.51,.49),(.51,0,.47,.45)])
    for name,length in [("t1-1",2.22),("t1-2",3.58),("t1-3",2.40),("t2-1",2.34),("t2-2",2.36),("t2-3",3.03)]:
        k.rope(name,name,"shade","ash-bark-young",k.frame(name)[0],k.frame(name+"-b")[0],.19,.15)
    sprays=[("t1-1-b",2.22,2.1),("t1-2-b",3.53,2.32),("t1-3-b",2.32,2.27),("t2-1-b",2.39,2.01),("t2-2-b",2.34,2.28),("t2-3-b",3.02,2.35),("lead-a-1",3.28,2.15),("lead-a-2",4.04,2.16),("lead-a-3",2.41,1.76),("lead-b-1",4.82,2.39),("lead-b-2",3.11,2.08),("lead-b-3",2.95,1.9),("lead-c-1",4.88,2.24),("lead-c-2",4.44,2.27),("lead-c-3",2.63,1.92)]
    for name,length,wing in sprays:
        h(name,name,"shade","ash-bark-young",-.05,length,.14)
        b(name+"-fan",name,"grass","ash-leaf-sun",(length+.67,0,0),(pick(2.08,2.17,2.25,2.31),wing,wing*.95))
        if scale<=200:
            b(name+"-wing",name,"grass","ash-leaf-sun",(length+.98,wing*.44,-wing*.18),(1.49,wing*.75,wing*.72))
        if scale<=100:
            b(name+"-back",name,"sky","ash-leaf-shade",(length+.37,-wing*.43,wing*.34),(1.3,wing*.72,wing*.70))
        if scale==50 and name.startswith("lead"):
            b(name+"-tip",name,"grass","ash-leaf-sun",(length+1.75,wing*.41,wing*.29),(1.02,1.07,.96))
    b("high-bud","lead-a-b","grass","ash-leaf-sun",(7.04,0,0),(2.37,1.85,1.79))
    details=pick(text("Large winglets ring the three forks.","Große Fiederblättchen umgeben die drei Gabeln."),text("Separate light and shadow wings.","Getrennte Licht- und Schattenfiedern."),text("Twin leaf pads along the forks.","Doppelte Laubpolster an den Gabeln."),text("Broad single sprays above the three forks.","Breite einzelne Schöpfe über drei Gabeln."))
    k.carried()
    k.finish()
    story = text("Three upright forks hold a high open crown of flattened, winged leaf sprays.","Drei aufrechte Gabeln tragen eine hohe offene Krone mit abgeflachten, geflügelten Blattschöpfen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
