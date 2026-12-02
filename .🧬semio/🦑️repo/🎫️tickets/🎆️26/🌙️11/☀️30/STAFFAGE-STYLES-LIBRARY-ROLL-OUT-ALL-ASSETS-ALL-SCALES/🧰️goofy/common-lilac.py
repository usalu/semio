"""🎨 Seven canes carry heart-shaped leaf clumps and tall bunches of bubblegum-coloured flowers."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/common-lilac", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("stool","root-plate","shade","lilac-bark",[(0,0,.24,.21),(.075,.005,.195,.18),(.22,0,.114,.10)])
    for i,low,hi,width,rise in [(1,1.64,1.27,.68,.78),(2,1.60,1.17,.65,.76),(3,1.69,1.25,.67,.82),(4,1.66,1.13,.69,.76),(5,1.85,1.2,.73,.96),(6,1.65,1.02,.68,.71),(7,1.63,1.02,.69,.75)]:
        s="s"+str(i)
        k.rope(s+"-cane",s+"-a","shade","lilac-bark",k.frame(s+"-a")[0],k.frame(s+"-b")[0],.067,.06)
        k.rope(s+"-tip",s+"-b","shade","lilac-bark",k.frame(s+"-b")[0],k.frame("f-"+s+"-top")[0],.055,.042)
        f="f-"+s+"-top"
        b(s+"-heart",f,"grass","lilac-leaf-sun",(0,-.17,0),(width,pick(.61,.65,.70,.74),width*.91))
        if scale<=200:
            b(s+"-wing",f,"sky","lilac-leaf-shade",(.25,-.3,.17),(.45,.48,.42))
        loft(s+"-flower",f,"cherry","lilac-flower",[(-.22,.19,.16,.17),(-.12,.25,.23,.22),(0,.31,.26,.23),(.13,.41,.19,.18),(.21,rise-.14,.13,.12),(.23,rise-.06,.06,.05)])
        if scale<=100:
            for j,(dx,y,z) in enumerate([(-.15,.42,.13),(.10,.52,.11),(.19,.62,-.06)][:pick(3,2,0,0)]):
                b(s+"-floret-"+str(j),f,"cherry","lilac-flower",(dx,y,z),(.14,.16,.15))
    b("basal-suckers","f-suckers","grass","lilac-leaf-shade",(0,.4,0),(.70,.47,.59))
    details=pick(text("Three florets project from each flowering cane.","Drei Blütchen springen an jedem Trieb vor."),text("Paired florets and split foliage.","Blütenpaare und geteilte Laubpolster."),text("Solid pink flower sprays and paired foliage.","Rosa Blütenrispen und Laubpaare."),text("Seven pink tips above round foliage.","Sieben rosa Spitzen über rundem Laub."))
    k.carried()
    k.finish()
    story = text("Seven canes carry heart-shaped leaf clumps and tall bunches of bubblegum-coloured flowers.","Sieben Triebe tragen herzförmige Blattbüsche und hohe Blütentrauben in Kaugummirosa.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
