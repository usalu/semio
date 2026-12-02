"""🌿 Four pale plume brushes rise from a fountain of bowed grass ribbons."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/miscanthus-grass",scale,pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("foot","root-plate","grass","miscanthus-blade",(0,.08,0),(.21,.08,.19))
    for i in range(1,5):
        a="culm-"+str(i);p="plume-"+str(i)
        join(a+"a",a+"b",.025,.023,"miscanthus-culm-mat")
        join(a+"b",p,.024,.021,"miscanthus-culm-mat")
        b(p,p,"cream","miscanthus-plume",(.17,0,0),(.25,.095,.086))
        if scale<=200:
            b(p+"-fluff",p,"sunflower","miscanthus-plume",(.14,.059,.028),(.145,.065,.060))
        if scale==50:
            b(p+"-tuft",p,"cream","miscanthus-plume",(.22,-.051,-.028),(.118,.058,.053))
    for direction,x,z in [("l1",-1.02,.16),("l2",-.73,-.60),("l3",-.31,.84),("r1",1.01,-.16),("r2",.73,.63),("r3",.32,-.83)]:
        a="bl-"+direction+"a";f="bl-"+direction+"b"
        sx,sy,sz=k.frame(a)[0];mx,my,mz=k.frame(f)[0]
        k.bend(a,a,"grass","miscanthus-blade",[(sx,sy,sz,.037,.039),((sx+mx)/2,(sy+my)/2+.05,(sz+mz)/2,.095,.084),(mx,my,mz,.081,.072)])
        if direction.endswith("3"):
            k.rope(f,f,"grass","miscanthus-blade",(mx,my,mz),(x,.39,z),.079,.024)
        else:
            k.bend(f,f,"grass","miscanthus-blade",[(mx,my,mz,.08,.07),((mx+x)/2,my+.13,(mz+z)/2,.089,.073),(x,.23 if direction.endswith("1") else .39,z,.015,.020)])
        if scale<=100:
            k.bead(f+"-fold",f,"sky","miscanthus-blade",((mx+x)*.5,(my+.39)*.5 if direction.endswith("3") else my+.10,(mz+z)*.5),(.12,.07,.094))
    details=pick(text("Ribbons fold at the knee, and each tuft has a second pale plume.","Die Bänder knicken und jeder Schopf trägt eine zweite helle Feder."),text("Blue blade folds and yellow plume sides.","Blaue Blattfalten und gelbe Federseiten."),text("Twin pale plume lobes over ribbon leaves.","Doppelte helle Federlappen über Blattbändern."),text("Four plain brushes over six blades.","Vier einfache Pinsel über sechs Blättern."))
    k.carried()
    k.finish()
    story = text("Four pale plume brushes rise from a fountain of bowed grass ribbons.","Vier helle Federbüschel erheben sich aus einem Brunnen gebogener Grasbänder.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
