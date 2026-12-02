"""🌿 A twisted split trunk balances low silver-green leaf pillows with dark olive drops."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/olive-tree",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("gnarl","root-plate","shade","olive-bark","y",[(0,0,.59,.48),(.15,.06,.47,.39),(.39,-.035,.35,.32)])
    loft("stem","trunk","shade","olive-bark",[(0,0,.38,.31),(.42,-.084,.34,.28),(.78,.069,.29,.26),(1.09,0,.26,.23)])
    join("ld","ld-b",.23,.16,"olive-bark")
    join("ld-b","fol-top",.16,.11,"olive-bark-young")
    for tag,width,deep in [("w1",1.44,2.77),("e1",1.29,2.69),("w2",1.32,2.4),("e2",1.38,2.46)]:
        s="sc-"+tag;f="fol-"+tag;fruit="spur-"+tag
        join(s+"a",s+"b",.212,.16,"olive-bark")
        join(s+"b",fruit,.17,.08,"olive-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"grass","olive-leaf-sun",(x,y+.32,z),(width,.98,deep))
        for j,(dx,dy,dz) in enumerate([(.38,.47,.22),(-.39,.38,-.50),(-.15,-.17,.54)][:pick(3,2,1,0)]):
            k.bead(f+"-silver-"+str(j),f,"sky","olive-leaf-shade",(x+dx*width,y+dy,z+dz*deep),(.71*width,.66,.54*deep))
        for j,(a,v,w) in enumerate([(.08,-.42,.24),(.22,-.32,-.35),(.46,-.26,.20)][:pick(3,2,1,1)]):
            k.bead(fruit+"-olive-"+str(j),fruit,"shade","olive-fruit",(x+a,y+v,z+w),(.17,.23,.17))
    for f,span,high in [("fol-top",1.37,1.52),("fol-core-up",1.66,1.09),("fol-core-low",1.79,1.11)]:
        x,y,z=k.frame(f)[0];k.bead(f,f,"grass","olive-leaf-sun",(x,y+.45,z),(span,high,span*1.12))
    details=pick(text("Silver leaflets and trios of hanging olives.","Silbrige Fiedern und hängende Olivendrillinge."),text("Pairs of silver lobes and fruit.","Paare von Silberlappen und Früchten."),text("One silver lobe and olive per arm.","Ein Silberlappen und eine Olive je Arm."),text("Wide single pillows over dark fruit.","Breite einfache Kissen über dunklen Früchten."))
    k.carried()
    k.finish()
    story = text("A twisted split trunk balances low silver-green leaf pillows with dark olive drops.","Ein gedrehter gespaltener Stamm trägt niedrige silbergrüne Laubkissen mit dunklen Oliventropfen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
