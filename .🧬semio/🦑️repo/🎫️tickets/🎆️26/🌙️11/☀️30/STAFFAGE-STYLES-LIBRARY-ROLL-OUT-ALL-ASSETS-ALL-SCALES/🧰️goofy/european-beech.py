"""🎨 A long smooth column rises through a bell of broad overlapping leaf fans."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/european-beech", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    k.bead("foot","root-plate","shade","beech-bark",(0,.16,0),(.93,.16,.86))
    for name,length,base,end in [("root-plate",.45,.79,.64),("trunk",2.55,.65,.59),("s1",4.5,.60,.51),("s2",4.5,.52,.42),("s3",5,.43,.32),("s4",5,.33,.23),("leader",5.5,.24,.085)]:
        loft(name,name,"shade","beech-bark",[(.018,0,base,base),(.56*length,0,.92*base,.9*base),(length+.02,0,end,end)])
    fans=[("t1-1",4.68,4.68,(8.20,6.65,2.1),(2.34,2.53,2.34)),("t1-2",1.60,.84,(1.10,6.65,8.05),(2.60,2.47,2.5)),("t1-3",4.12,4.13,(-7.31,7.18,3.05),(2.65,2.53,2.67)),("t1-4",3.27,2.84,(-5.41,7.48,-6.47),(2.76,2.57,2.59)),("t1-5",2.70,2.26,(4.31,7.63,-7.16),(2.61,2.60,2.84)),("t2-1",3.67,3.46,(4.75,10.33,5.55),(3.00,2.93,2.72)),("t2-2",3.22,2.84,(-3.80,10.7,5.71),(3.10,3.04,2.91)),("t2-3",4.08,3.98,(-6.34,10.45,-1.89),(2.91,2.83,2.73)),("t2-4",2.69,1.69,(-.23,11.02,-7.02),(3.10,2.85,3.01)),("t2-5",4.21,4.06,(6.62,10.91,-2.61),(2.96,2.85,2.99)),("t3-1",5.35,5.30,(5.37,16.86,.24),(3.39,3.72,3.60)),("t3-2",4.4,3.69,(-.29,16.37,5.01),(3.22,3.59,3.45)),("t3-3",4.89,4.87,(-4.60,16.56,-.26),(3.44,3.60,3.17)),("t3-4",4.66,3.90,(.17,17.13,-5.27),(3.25,3.68,3.36))]
    for name,base,tip,(x,y,z),(rx,ry,rz) in fans:
        k.rope(name,name,"shade","beech-bark-young",k.frame(name)[0],k.frame(name+"-b")[0],.235,.183)
        f=name+"-b"
        k.rope(f,f,"shade","beech-bark-young",k.frame(f)[0],(x,y,z),.185,.109)
        k.bead(f+"-fan",f,"grass","beech-leaf-sun",(x,y,z),(rx,pick(.98,1.01,1.04,1.07)*ry,rz))
        if scale<=200:
            k.bead(f+"-shelf",f,"grass","beech-leaf-sun",(x+.44*rx,y+.26*ry,z-.20*rz),(.71*rx,.68*ry,.73*rz))
        if scale<=100:
            k.bead(f+"-underside",f,"sky","beech-leaf-shade",(x-.36*rx,y-.31*ry,z+.29*rz),(.66*rx,.66*ry,.67*rz))
    for name,along,u,v,w in [("t5-1",4.6,3.34,3.78,3.55),("t5-2",5.3,3.76,3.45,3.83),("t5-3",4.2,3.54,3.81,3.55),("t5-4",5.6,3.41,3.48,3.61),("t6-1",4.0,2.75,3.03,3.15),("t6-2",3.7,2.83,3.30,2.97),("t6-3",3.2,2.71,3.19,3.14),("leader",5.15,2.44,3.03,2.88)]:
        if name!="leader":
            h("upper-arm-"+name,name,"shade","beech-bark-young",0,along,.15)
        b("upper-"+name,name,"grass","beech-leaf-sun",(along,0,0),(u,v,w))
        if scale==50:
            b("toplet-"+name,name,"grass","beech-leaf-sun",(along+.83,v*.43,-w*.22),(u*.61,v*.65,w*.67))
    details=pick(text("Bell-shaped fans carry layered shelves, shaded undersides and upper buds.","Glockenfächer mit überlagerten Simsen, Schatten und oberen Knospen."),text("Triple overlapping fans across wide tiers.","Dreifach überlappende Laubfächer."),text("Twin shelves flanking the lower limbs.","Doppelte Laubsimse an den unteren Ästen."),text("Simple tiered bell with an unbroken central trunk.","Einfache gestufte Glocke um einen durchgehenden Stamm."))
    k.carried()
    k.finish()
    story = text("A long smooth column rises through a bell of broad overlapping leaf fans.","Eine lange glatte Säule steigt durch eine Glocke breiter überlappender Laubfächer.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
