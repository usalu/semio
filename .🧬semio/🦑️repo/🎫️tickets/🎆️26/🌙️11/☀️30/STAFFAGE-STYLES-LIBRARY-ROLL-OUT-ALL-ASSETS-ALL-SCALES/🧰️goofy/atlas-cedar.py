"""🎨 A stout cedar holds wide blue-green shelves on a tiered brown trunk."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/atlas-cedar", scale, pen=None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("root-flare","root-plate","shade","cedar-bark",[(0,0,.79,.72),(.18,.01,.71,.67),(.49,.005,.54,.51),(.855,0,.47,.45)])
    for name,length,base,neck in (("trunk-1",5.7,.48,.42),("trunk-2",6,.43,.341),("trunk-3",5.5,.345,.251),("leader",6.91,.261,.069)):
        loft(name,name,"shade","cedar-bark",[(-.04,0,base,base*.96),(.42,0,base*.99,base*.94),(length*.63,.017,base*.84,base*.86),(length,0,neck,neck*.97)])
    tiers=[("w1",5.98,2.88,2.53,.81),("e1",5.65,2.67,2.28,.92),("s1",2.28,3.54,2.98,.83),("n1",2.72,3.1,2.94,.97),("w2",4.99,2.86,2.49,.97),("e2",5.36,2.71,2.77,.91),("s2",2.84,3.22,2.51,.92),("n2",3.54,2.84,2.7,.89),("w3",4.09,2.61,2.31,.83),("e3",4.27,2.45,2.06,.92),("top",1.63,2.13,1.96,1.29)]
    for i,(tag,length,ahead,side,deep) in enumerate(tiers):
        arm="limb-"+tag
        crown="plate-"+tag
        loft("sweeping-branch-"+tag,arm,"shade","cedar-wood",[(0,0,.231,.209),(length*.23,-.025,.18,.166),(length*.71,.039,.127,.115),(length+.08,0,.097,.095)])
        sw="sky" if tag in ("w1","n1","e2","s2","w3","top") else "grass"
        b("needle-shelf-"+tag,crown,sw,"cedar-needles-shade",(.11,.008,0),(deep*pick(.86,.95,1.04,1.16),ahead,side))
        if scale<=200:
            b("cushion-"+tag,crown,"grass","cedar-needles-sun",(deep*.54,-ahead*.17,side*.16),(deep*.91,ahead*.81,side*.76))
        if scale<=100:
            b("side-lobe-"+tag,crown,sw,"cedar-needles-shade",(deep*.22,ahead*.58,-side*.22),(deep*.58,ahead*.48,side*.56))
        if scale==50:
            b("needle-tip-"+tag,crown,"grass","cedar-needles-sun",(deep*.82,-ahead*.25,side*.43),(deep*.59,ahead*.44,side*.38))
    b("terminal-tuft","leader","grass","cedar-needles-sun",(6.43,0,0),(.57,.71,.62))
    details=pick(text("Eleven tiered needle shelves with four overlapping cushions each.","Elf Nadeletagen mit je vier überlappenden Polstern."),text("Three needle masses form each shelf.","Drei Nadelpolster pro Etage."),text("Shelves retain sunlit upper cushions.","Etagen mit hellen oberen Polstern."),text("Broad single shelves and a terminal tuft.","Breite einfache Etagen und ein Endbüschel."))
    k.carried()
    k.finish()
    story = text("A stout cedar holds wide blue-green shelves on a tiered brown trunk.","Eine gedrungene Atlaszeder trägt breite blaugrüne Etagen auf einem gestuften braunen Stamm.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
