"""🌿 A splay of tall cream feather dusters stands over six folded grass blades."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/pampas-grass",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("basal-fan","root-plate","grass","pampas-blade",(0,.14,0),(.38,.14,.33))
    for i in [1,4,2,7,5,8,3,6][:pick(8,8,6,5)]:
        a="culm-"+str(i); f="plume-"+str(i)
        join(a+"a",a+"b",.035,.030,"pampas-culm-mat")
        join(a+"b",f,.031,.024,"pampas-culm-mat")
        b(f,f,"cream","pampas-plume",(.25,0,0),(.325,pick(.138,.15,.167,.178),.145))
        for j,(u,v,w) in enumerate([(.23,.081,.063),(.35,-.061,.077),(.13,-.073,-.049)][:pick(3,2,1,0)]):
            b(f+"-feather-"+str(j),f,"sunflower" if j==2 else "cream","pampas-plume",(u,v,w),(.18,.087,.085))
    for tag,tip in [("l1",(-1.07,.24,.21)),("l2",(-.80,.36,-.73)),("l3",(-.39,.45,.96)),("r1",(1.06,.24,-.22)),("r2",(.81,.37,.74)),("r3",(.40,.44,-.96))]:
        a="bl-"+tag+"a";f="bl-"+tag+"b"; end=k.frame(f)[0]
        k.rope(a,a,"grass","pampas-blade",k.frame(a)[0],end,.076,.084)
        k.rope(f,f,"grass","pampas-blade",end,tip,.086,.022)
        if scale<=100:
            x,y,z=end;k.bead(f+"-crease",f,"grass","pampas-blade",(x,y,z),(.14,.11,.16))
    details=pick(text("Eight feather dusters show three fluffy tufts.","Acht Federwedel mit drei flauschigen Büscheln."),text("Pairs of downy tufts over six blades.","Paare flaumiger Büschel über sechs Blättern."),text("Six upright heads with single tufts.","Sechs aufrechte Köpfe mit Einzelbüscheln."),text("Five broad cream heads over a green fan.","Fünf breite cremefarbene Köpfe über grünem Fächer."))
    k.carried()
    k.finish()
    story = text("A splay of tall cream feather dusters stands over six folded grass blades.","Ein Fächer hoher cremefarbener Federwedel steht über sechs gefalteten Grasblättern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
