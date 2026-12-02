"""🌿 A broad nest of paired leaves cups ten plump blue mopheads."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/hydrangea",scale,pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("stool","root-plate","shade","hydrangea-bark",[(0,0,.14,.13),(.044,0,.13,.11),(.14,0,.071,.069)])
    for i in range(10):
        s="c"+str(i); f="f-"+s+"-top"
        join(s+"-a",s+"-b",.038,.033,"hydrangea-bark")
        join(s+"-b",f,.034,.022,"hydrangea-bark")
        x,y,z=k.frame(f)[0]
        if i:
            g="f-"+s+"-low"
            u,v,w=k.frame(g)[0]
            k.bead(s+"-leaf",g,"grass","hydrangea-leaf-sun",(u*1.14,v+.18,w*1.16),(.38,.244,.33))
        k.bead(s+"-frill",f,"grass","hydrangea-leaf-shade",(x,y-.068,z),(.39,.21,.38))
        k.bead(s+"-ball",f,"sky","hydrangea-sepal",(x,y+.12,z),(pick(.288,.299,.307,.32),.234,.29))
        for j,(dx,dy,dz) in enumerate([(.174,.199,.04),(-.132,.178,.105),(.012,.22,-.167),(-.158,.18,-.104)][:pick(4,3,1,0)]):
            k.bead(s+"-sepal-"+str(j),f,"sky","hydrangea-sepal",(x+dx,y+dy,z+dz),(.135,.119,.131))
    details=pick(text("Four floret lobes on each blue head.","Vier Blütenlappen an jedem blauen Kopf."),text("Triple blue sepals on each head.","Drei blaue Kelchblätter pro Kopf."),text("A single sepal bump per head.","Ein Kelchblattbuckel pro Kopf."),text("Ten blue balls over green collars.","Zehn blaue Kugeln über grünen Kragen."))
    k.carried()
    k.finish()
    story = text("A broad nest of paired leaves cups ten plump blue mopheads.","Ein breites Nest aus Blattpaaren umfasst zehn dicke blaue Blütenbälle.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
