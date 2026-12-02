"""🌿 Nine trumpet blossoms sit in collars of broad evergreen leaves."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/rhododendron",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("stool","root-plate","shade","rhododendron-bark","y",[(0,0,.24,.21),(.075,.007,.21,.19),(.17,0,.137,.13)])
    for i in range(9):
        s="s"+str(i); f="f-"+s+"-top"
        join(s+"-a",s+"-b",.073,.063,"rhododendron-bark")
        join(s+"-b",s+"-c",.065,.047,"rhododendron-bark")
        join(s+"-c",f,.048,.030,"rhododendron-bark")
        x,y,z=k.frame(f)[0]
        if i:
            g="f-"+s+"-mid";xx,yy,zz=k.frame(g)[0]
            k.bead(s+"-leaf",g,"grass","rhododendron-leaf-shade",(xx,yy,zz),(.61,.42,.64))
        k.bead(s+"-collar",f,"grass","rhododendron-leaf-sun",(x,y-.16,z),(.64,.36,.61))
        k.egg(s+"-trumpet",f,"cherry","rhododendron-flower","y",[(y-.10,x,.112,.12),(y+.04,x,.16,.17),(y+.22,x,.29,.28),(y+.32,x,.39,.38),(y+.36,x,.36,.35)],cz=z)
        for j,(dx,dz) in enumerate([(.21,.11),(-.19,.12),(.04,-.22),(-.17,-.16)][:pick(4,3,2,1)]):
            k.bead(s+"-petal-"+str(j),f,"cream" if j==3 else "cherry","rhododendron-flower",(x+dx,y+.32,z+dz),(.195,.145,.179))
    details=pick(text("Four rounded trumpet petals and dark leaf collars.","Vier gerundete Trichterblätter und dunkle Blattkragen."),text("Triple pink petal rims.","Dreifache rosa Blütensäume."),text("Paired tips on the wide trumpets.","Doppelte Spitzen an breiten Trichtern."),text("One raised petal on each flower cup.","Ein erhöhtes Blatt an jedem Blütenbecher."))
    k.carried()
    k.finish()
    story = text("Nine trumpet blossoms sit in collars of broad evergreen leaves.","Neun Trichterblüten sitzen in Kragen aus breiten immergrünen Blättern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
