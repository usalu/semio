"""🌿 Four limbed stems hold high and low saucer flowers with cream centres and pink petals."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/saucer-magnolia",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("stool","root-plate","shade","magnolia-bark","y",[(0,0,.32,.29),(.12,0,.28,.25),(.30,.012,.16,.15)])
    for i in range(1,5):
        n=str(i);a="s"+n;f="fol-"+n;low="fol-l"+n
        join(a+"a",a+"b",.149,.113,"magnolia-bark")
        join(a+"b",f,.116,.074,"magnolia-bark-young")
        join("br-"+n,low,.114,.068,"magnolia-bark-young")
        for bloom,r in [(f,1.10),(low,.95)]:
            x,y,z=k.frame(bloom)[0]
            k.bead(bloom+"-leaf",bloom,"grass","magnolia-leaf-sun",(x,y-.22,z),(r,.57*r,r*.93))
            k.egg(bloom+"-cup",bloom,"cherry","magnolia-tepal","y",[(y-.10,x,.26*r,.26*r),(y+.17,x,.46*r,.45*r),(y+.54,x,.82*r,.80*r),(y+.69,x,.86*r,.83*r)],cz=z)
            k.bead(bloom+"-centre",bloom,"cream","magnolia-tepal",(x,y+.71,z),(.64*r,.29*r,.59*r))
            for j,(dx,dy,dz) in enumerate([(.53,.71,.22),(-.49,.77,.24),(.08,.75,-.53),(-.25,.78,-.44)][:pick(4,3,2,1)]):
                k.bead(bloom+"-petal-"+str(j),bloom,"cherry","magnolia-tepal",(x+dx*r,y+dy*r,z+dz*r),(.43*r,.63*r,.39*r))
    b("core","fol-core","grass","magnolia-leaf-shade",(0,.12,0),(1.16,1.09,1.24))
    details=pick(text("Four upturned pink petals enclose a cream centre.","Vier aufrechte rosa Blätter umgeben eine cremefarbene Mitte."),text("Triple pink petals on each saucer.","Drei rosa Blätter je Schale."),text("Two upturned outer petals.","Zwei aufrechte äußere Blätter."),text("One raised petal and a cream centre.","Ein aufrechtes Blatt mit cremefarbener Mitte."))
    k.carried()
    k.finish()
    story = text("Four limbed stems hold high and low saucer flowers with cream centres and pink petals.","Vier gegabelte Stämme tragen hohe und niedrige Schalenblüten mit cremefarbener Mitte und rosa Blättern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
