"""🎨 A ringed narrow trunk bursts into a fountain of bowed fronds and two amber date bunches."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/date-palm", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("flare","root-plate","shade","palm-stem-bark",[(0,0,.37,.31),(.10,0,.31,.29),(.34,0,.235,.215)])
    for name,length,base in [("stem-1",3,.24),("stem-2",2.70,.226),("stem-3",2.4,.202),("crown",.60,.28)]:
        loft(name,name,"shade","palm-stem-bark",[(0,0,base,base),(.53*length,.012,base*.93,base*.9),(length+.02,0,base*.95,base*.92)])
        if name!="crown":
            for j,pos in enumerate((.34,.68,.88)[:pick(3,2,1,0)]):
                b(name+"-ring-"+str(j),name,"sunflower","palm-stem-bark",(pos*length,0,0),(.09,base*1.08,base*1.07))
    fronds=[("l1",1.65,1.56),("r1",1.80,1.71),("l2",1.88,1.78),("l4",1.65,1.52),("r3",1.78,1.65),("l5",1.71,1.58),("r4",1.59,1.47),("r6",1.82,1.66),("l8",1.82,1.66),("r7",1.86,1.72),("r2",1.79,1.70),("l3",1.64,1.56),("r5",1.60,1.48),("l6",1.82,1.66),("l7",1.82,1.66),("l9",1.86,1.72)]
    for name,inner,outer in fronds[:pick(16,14,12,10)]:
        for seg,length in (("a",inner),("b",outer)):
            f="fr-"+name+seg
            loft(f,f,"grass","palm-frond",[(0,0,.083,.11),(.34*length,.045,.153,.202),(.65*length,.092,.146,.204),(length+.017,.014,.032,.055)])
            if scale<=100:
                for j,side in enumerate((1,-1)[:pick(2,1,0,0)]):
                    rod(f+"-pin-"+str(j),f,"grass","palm-frond",(.4*length,0,0),(.78*length,side*.19,side*.14),.075)
    for side,offset in [("l",.20),("r",-.21)]:
        s="bunch-"+side
        b(s,s,"sunflower","date-fruit",(.85,offset,0),(.53,.235,.20))
        if scale<=200:
            b(s+"-plump",s,"cherry","date-fruit",(1.12,offset+.09,.08),(.30,.16,.13))
    details=pick(text("Ringed bark and feathered palm blades.","Ringelrinde und gefiederte Wedel."),text("Fourteen overlapping feather blades.","Vierzehn überlappende Fiederwedel."),text("Twelve solid blades and paired date drops.","Zwölf breite Wedel und doppelte Datteltropfen."),text("Ten big curved fronds and two bunches.","Zehn große Bogenwedel und zwei Fruchtstände."))
    k.carried()
    k.finish()
    story = text("A ringed narrow trunk bursts into a fountain of bowed fronds and two amber date bunches.","Ein schmaler Ringelstamm trägt einen Springbrunnen gebogener Wedel und zwei bernsteinfarbene Dattelbüschel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
