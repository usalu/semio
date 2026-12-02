"""🌿 A low hawthorn rises into seven knotted fists of green with little pointed side shoots."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/hawthorn",scale)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("foot","root-plate","shade","hawthorn-bark",(0,.071,0),(.32,.071,.30))
    k.egg("stump","root-plate","shade","hawthorn-bark","y",[(0,0,.225,.21),(.13,.006,.19,.18),(.34,.025,.172,.163)])
    loft("stem","trunk","shade","hawthorn-bark",[(0,0,.175,.165),(.39,.038,.16,.15),(.99,0,.13,.12)])
    for i,wide in enumerate([.79,.92,.89,.86,.92,.88,.84],1):
        limb="limb-"+str(i); f="fol-"+str(i)
        join(limb,f,.142,.088,"hawthorn-bark-young")
        b(f,f,"grass","hawthorn-leaf-sun",(.13,0,0),(pick(.87,.91,.94,1.0),wide,wide*.92))
        for j,(u,v,w) in enumerate([(.53,.37,.11),(.38,-.31,-.23),(-.24,.13,.41)][:pick(3,2,1,1)]):
            b(f+"-knuckle-"+str(j),f,"sky" if j==2 else "grass","hawthorn-leaf-sun",(u,v,w),(.46,.51,.47))
        if scale<=200:
            start=k.frame(limb)[0]; end=k.frame(f)[0]
            point=tuple(a+.47*(z-a) for a,z in zip(start,end))
            k.rope(limb+"-thorn",limb,"shade","hawthorn-bark-young",point,(point[0]+.16,point[1]+.35,point[2]+.11),.046,.015)
    b("core","fol-core","grass","hawthorn-leaf-shade",(1.62,0,0),(1.14,1.48,1.39))
    details=pick(text("Knotted crowns carry three knuckles and short thorns.","Drei Knöchel und kurze Dornen gliedern die Kronen."),text("Pairs of knuckles at the branch ends.","Knöchelpaare an den Astenden."),text("Single lobes and stout thorns.","Einzelne Lappen und kräftige Dornen."),text("Seven simple fists over a dark fork.","Sieben einfache Fäuste über einer dunklen Gabel."))
    k.carried()
    k.finish()
    story = text("A low hawthorn rises into seven knotted fists of green with little pointed side shoots.","Ein niedriger Weißdorn trägt sieben knorrige grüne Fäuste mit spitzen Seitentrieben.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
