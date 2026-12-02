"""🌿 Three white stems carry short dark bark bars beneath loose, pendulous leaf clouds."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/multi-stem-birch",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("stool","root-plate","shade","birch-bark-base","y",[(0,0,.33,.31),(.13,0,.28,.25),(.32,0,.18,.18)])
    for side in "lcr":
        a="stem-"+side+"-1";bark="stem-"+side+"-2"; f="fol-"+side+"-top"
        k.rope(a,a,"cream","birch-bark",k.frame(a)[0],k.frame(bark)[0],.166,.133)
        k.rope(bark,bark,"cream","birch-bark",k.frame(bark)[0],k.frame(f)[0],.14,.083)
        for j,u in enumerate([.69,1.29,2.38,3.54,4.23][:pick(5,4,3,1)]):
            b(a+"-mark-"+str(j),a,"shade","birch-bark",(u,.092,-.041),(.053,.081,.109))
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"grass","birch-leaf",(x,y+.87,z),(1.19,1.57,1.86))
    for label,width in [("l-a",1.01),("l-b",1.03),("c-a",1.12),("c-b",1.06),("r-a",.99),("r-b",1.04)]:
        a="br-"+label;f="fol-"+label
        k.rope(a,a,"cream","birch-bark",k.frame(a)[0],k.frame(f)[0],.092,.053)
        x,y,z=k.frame(f)[0]
        k.bead(f+"-cloud",f,"grass","birch-leaf",(x,y+.40,z),(width,1.22,1.53))
        for j,(dx,dy,dz) in enumerate([(.30,-.47,.36),(-.32,-.26,-.45),(.16,.33,-.55)][:pick(3,2,1,1)]):
            k.bead(f+"-pendant-"+str(j),f,"sky" if j==2 else "grass","birch-leaf",(x+dx,y+dy,z+dz),(.65,.94,.88))
    details=pick(text("Five bark bars and hanging leaf clouds on each pale stem.","Fünf Rindenstriche und hängende Laubwolken an jedem hellen Stamm."),text("Four bark bars and double pendants.","Vier Rindenstriche und doppelte Hängelappen."),text("Three bars and a single pendant.","Drei Striche und ein Hängelappen."),text("One bark mark distinguishes each white stem.","Ein Rindenstrich kennzeichnet jeden weißen Stamm."))
    k.carried()
    k.finish()
    story = text("Three white stems carry short dark bark bars beneath loose, pendulous leaf clouds.","Drei weiße Stämme tragen kurze dunkle Rindenstriche unter lockeren hängenden Laubwolken.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
