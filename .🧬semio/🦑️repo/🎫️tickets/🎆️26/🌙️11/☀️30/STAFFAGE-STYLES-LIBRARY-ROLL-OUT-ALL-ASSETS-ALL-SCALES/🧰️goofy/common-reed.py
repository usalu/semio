"""🎨 Golden brush heads ride on tall jointed reeds above a spray of folded green ribbons."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/common-reed", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    k.bead("tussock","root-plate","shade","reed-litter",(0,.095,0),(.49,.095,.43))
    stalks=[(1,1.45,.92,1),(2,1.60,1,-1),(3,1.60,1,1),(4,1.45,.9,-1),(5,1.35,.85,-1),(6,1.35,.85,1),(7,1.50,.95,-1),(8,1.42,.90,1),(9,1.50,.92,-1)]
    for i,base,tip,side in stalks[:pick(9,9,7,6)]:
        a="culm-"+str(i)
        h(a+"a",a+"a","grass","reed-culm",-.02,base+.02,.029)
        h(a+"b",a+"b","grass","reed-culm",-.02,tip+.02,.026)
        f="panicle-"+str(i)
        b(f,f,"sunflower","reed-panicle",(.12,0,0),(.235,.083,.087))
        loft(a+"-ribbon",a+"a","grass","reed-leaf",[(.30,0,.031,.032),(.54,side*.13,.083,.12),(.75,side*.23,.088,.14),(.95,side*.31,.023,.04)])
        if scale<=100:
            b(f+"-fluff",f,"cream","reed-panicle",(.15,side*.052,.024),(.115,.062,.060))
        if scale==50:
            rod(a+"-fold",a+"b","grass","reed-leaf",(.22,0,0),(.51,-side*.22,side*.12),.046)
    for i,side in [(1,1),(2,-1),(3,-1)]:
        s="shoot-"+str(i)
        loft(s,s,"grass","reed-leaf",[(.04,0,.041,.045),(.71,side*.13,.12,.17),(1.05,side*.28,.14,.18),(1.39,side*.38,.026,.045)])
    details=pick(text("Nine stems, folded blades and pale plume flecks.","Neun Halme, gefaltete Blätter und helle Rispenspitzen."),text("Nine heads retain the pale fleck.","Neun Köpfe mit hellen Flecken."),text("Seven reeds in a ribbon tussock.","Sieben Halme in einem Blatthorst."),text("Six golden brushes over three wide blades.","Sechs goldene Pinsel über drei breiten Blättern."))
    k.carried()
    k.finish()
    story = text("Golden brush heads ride on tall jointed reeds above a spray of folded green ribbons.","Goldene Pinselköpfe sitzen auf hohen gegliederten Halmen über gefalteten grünen Bändern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
