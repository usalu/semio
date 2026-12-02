"""🌿 Four ranks of slender leaf pillows hug the tall poplar and gather into a narrow crest."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/lombardy-poplar",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("foot","root-plate","shade","poplar-bark",(0,.11,0),(.49,.11,.44))
    for name,length,base,end in [("root-plate",.4,.43,.33),("trunk-1",5.9,.34,.28),("trunk-2",6,.29,.21),("trunk-3",6.15,.22,.15),("trunk-4",4.7,.16,.07)]:
        loft(name,name,"shade","poplar-bark",[(.012,0,base,base),(length*.63,0,base*.86,base*.88),(length+.02,0,end,end)])
    for tier,width,height in [(1,.81,2.52),(2,.85,2.65),(3,.78,2.63),(4,.68,2.38)]:
        for i,direction in enumerate("enws"):
            name=str(tier)+direction; arm="br-"+name; f="fol-"+name
            join(arm,f,.139,.085,"poplar-bark")
            x,y,z=k.frame(f)[0]
            k.bead(f,f,"grass","poplar-leaf",(x,y+1.12,z),(width,pick(.98,1.02,1.05,1.10)*height,width*.92))
            if scale<=200:
                k.bead(f+"-fold",f,"grass","poplar-leaf",(x+.31,y+1.69,z-.18),(width*.74,height*.76,width*.78))
            if scale<=100:
                k.bead(f+"-shade",f,"sky","poplar-leaf",(x-.25,y+.87,z+.26),(width*.71,height*.69,width*.72))
            if scale==50 and i%2==0:
                k.bead(f+"-bud",f,"grass","poplar-leaf",(x+.13,y+2.49,z+.24),(width*.58,height*.55,width*.57))
    for i,(y,wide,high) in enumerate([(18.69,1.19,2.74),(21.22,1.18,2.62),(23.43,.94,2.37)]):
        k.bead("crest-"+str(i),"fol-top" if i==2 else "trunk-4","grass","poplar-leaf",(0,y,0),(wide,high,.95*wide))
    details=pick(text("Distinct tall folds, shaded sides and buds.","Hohe Falten, schattige Seiten und Knospen."),text("Triple upright leaf cushions.","Dreifache aufrechte Laubpolster."),text("Twin leaf folds around the spine.","Doppelte Laubfalten um die Achse."),text("Single tall cushions taper to the crest.","Einfache hohe Polster verjüngen sich zum Scheitel."))
    k.carried()
    k.finish()
    story = text("Four ranks of slender leaf pillows hug the tall poplar and gather into a narrow crest.","Vier Reihen schlanker Laubpolster schmiegen sich an die hohe Pappel und bilden einen schmalen Scheitel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
