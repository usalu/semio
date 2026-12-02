"""🌿 Golden split fans alternate up a slender ginkgo trunk."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/ginkgo",scale)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("foot","root-plate","shade","ginkgo-bark",[(0,0,.4,.37),(.15,.01,.32,.30),(.47,0,.25,.24)])
    for name,length,base,end in [("trunk",2.75,.26,.23),("leader-1",2.8,.24,.20),("leader-2",3,.21,.17),("leader-3",3,.17,.12),("leader-4",2.1,.12,.06)]:
        loft(name,name,"shade","ginkgo-bark",[(0,0,base,base),(length,0,end,end)])
    for i,r in enumerate([.91,.86,.81,.82,.79,.74,.72,.68,.61],1):
        limb="limb-"+str(i)
        f="fol-"+limb
        join(limb,limb+"-2",.128,.095,"ginkgo-bark-young")
        join(limb+"-2",f,.099,.063,"ginkgo-bark-young")
        loft("wedge-"+str(i),f,"sunflower","ginkgo-leaf-sun",[(-.30,0,.15,.13),(.035,0,.48*r,.49*r),(.48,0,.91*r,.83*r),(.75,0,.88*r,.76*r)])
        for j,side in enumerate((-1,1)):
            b("fan-"+str(i)+"-"+str(j),f,"sunflower","ginkgo-leaf-sun",(.71,side*.44*r,0),(pick(.33,.37,.40,.45),.51*r,.73*r))
        if scale<=200:
            b("fold-"+str(i),f,"grass","ginkgo-leaf-shade",(.37,-.12,.51*r),(.34,.32*r,.40*r))
        if scale<=100:
            b("lip-"+str(i),f,"sunflower","ginkgo-leaf-sun",(.78,.12,-.38*r),(.29,.33*r,.40*r))
        if scale==50:
            b("nub-"+str(i),f,"grass","ginkgo-leaf-shade",(.27,.29,-.48*r),(.18,.22,.21))
    b("terminal-fan","leader-4","sunflower","ginkgo-leaf-sun",(2.25,0,0),(.62,.67,.63))
    details=pick(text("Split fans, rolled lips, folds and nubs.","Geteilte Fächer, Säume, Falten und Knospen."),text("Folded three-part fans.","Gefaltete dreiteilige Fächer."),text("Simple fan with a green fold.","Einfacher Fächer mit grüner Falte."),text("Two golden lobes above a wedge.","Zwei goldene Lappen über einem Keil."))
    k.carried()
    k.finish()
    story = text("Golden split fans alternate up a slender ginkgo trunk.","Goldene geteilte Fächer wechseln sich an einem schlanken Ginkgostamm ab.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
