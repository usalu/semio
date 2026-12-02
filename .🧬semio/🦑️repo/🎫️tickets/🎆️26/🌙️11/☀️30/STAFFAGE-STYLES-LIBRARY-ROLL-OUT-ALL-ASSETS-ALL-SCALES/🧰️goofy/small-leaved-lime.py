"""🌿 A tapering lime crown carries heart-shaped leaf clumps and two small shoots at its foot."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/small-leaved-lime",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("root","root-plate","shade","lime-bark","y",[(0,0,.49,.43),(.16,0,.36,.33),(.37,0,.27,.25)])
    for name,length,base,end in [("trunk",2.25,.285,.24),("ld1",2.6,.25,.20),("ld2",2.8,.21,.16),("ld3",2.6,.17,.118),("ld4",2,.12,.064)]:
        loft(name,name,"shade","lime-bark",[(0,0,base,base),(.52*length,.02,base*.89,base*.9),(length+.02,0,end,end)])
    for tier,directions,span in [(1,"wensab",1.47),(2,"wensab",1.43),(3,"wensab",1.28),(4,"wens",1.11),(5,"wens",.96)]:
        for d in directions:
            tag=d+str(tier);a="l"+tag+"a";f="fol-"+tag
            join(a+"-collar",a,.13,.126,"lime-bark")
            if tier==1:
                join(a,"l"+tag+"b",.128,.104,"lime-bark-young")
                join("l"+tag+"b",f,.105,.061,"lime-twig")
            else:
                join(a,f,.116,.061,"lime-bark-young")
            x,y,z=k.frame(f)[0]
            k.egg(f,f,"grass","lime-leaf-sun","y",[(y-.59,x,.23*span,.24*span),(y-.11,x,.77*span,.76*span),(y+.41,x,span,.94*span),(y+.89,x,.80*span,.78*span),(y+1.14,x,.39*span,.37*span)],cz=z)
            for j,(dx,dy,dz) in enumerate([(-.42,.78,.12),(.42,.81,-.13),(.035,.24,.52)][:pick(3,2,1,1)]):
                k.bead(f+"-heart-"+str(j),f,"sky" if j==2 else "grass","lime-leaf-sun",(x+dx*span,y+dy,z+dz*span),(.54*span,pick(.61,.65,.69,.74),.56*span))
    for f in ("fol-epi-e","fol-epi-w"):
        x,y,z=k.frame(f)[0];k.bead(f,f,"grass","lime-leaf-epicormic",(x,y+.12,z),(.46,.51,.42))
    b("terminal-heart","fol-top","grass","lime-leaf-sun",(.74,0,0),(1.05,1.08,1.03))
    details=pick(text("Heart clumps with three visible lobes and two basal shoots.","Herzpolster mit drei sichtbaren Lappen und zwei Bodentrieben."),text("Pairs of leaf-heart lobes.","Lappenpaare an den Blattherzen."),text("A single raised lobe over pointed leaf pads.","Ein erhöhter Lappen über spitzen Laubpolstern."),text("Rounded hearts taper toward two basal tufts.","Runde Herzen verjüngen sich zu zwei Fußbüscheln."))
    k.carried()
    k.finish()
    story = text("A tapering lime crown carries heart-shaped leaf clumps and two small shoots at its foot.","Eine spitz zulaufende Lindenkrone trägt herzförmige Laubpolster und zwei kleine Austriebe am Fuß.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
