"""🎨 Drooping pairs of needle tassels interrupt a long bare-footed larch spire."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/european-larch", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("flaring-foot","root-plate","shade","larch-bark",[(0,0,.62,.56),(.16,.015,.52,.50),(.73,0,.39,.39)])
    for name,length,base,end in [("trunk-1",7.9,.40,.32),("trunk-2",6.8,.33,.26),("trunk-3",5.8,.27,.20),("trunk-4",4.8,.21,.13),("leader",4,.14,.037)]:
        loft(name,name,"shade","larch-bark",[(0,0,base,base),(.56*length,0,.87*base,.9*base),(length,0,end,end)])
    for i,reach,depth in [(1,4.39,3.54),(2,3.63,3.69),(3,3.98,3.31),(4,3.13,3.02),(5,3.27,2.77),(6,2.40,2.55),(7,2.38,2.02),(8,1.78,1.79),(9,1.56,1.37),(10,1.08,1.11),(11,.73,.75)]:
        index=str(i).zfill(2)
        for side in ("w","e"):
            f="spray-"+side+"-"+index
            h(f,f,"shade","larch-bark-young",0,reach*.92,.094)
            loft(f+"-brush",f,"grass","larch-needles-sun",[(reach*.08,0,.26,.24*depth),(reach*.34,-.11,.58,.72*depth),(reach*.61,-.21,.69,.83*depth),(reach*.86,-.35,.55,.49*depth),(reach*1.04,-.43,.19,.16*depth)])
            if scale<=200:
                b(f+"-tassel",f,"grass","larch-needles-sun",(reach*.75,-.53,.26*depth),(.23*reach,.65,.41*depth))
            if scale<=100 and side=="w":
                b(f+"-shadow",f,"sky","larch-needles-shade",(reach*.40,-.41,-.49*depth),(.27*reach,.48,.42*depth))
            if scale==50 and side=="e":
                b(f+"-tuft",f,"grass","larch-needles-sun",(reach*.54,-.58,.44*depth),(.18*reach,.53,.44*depth))
    b("terminal-tuft","leader","grass","larch-needles-sun",(3.53,0,0),(.46,.20,.21))
    details=pick(text("Eleven pairs of hanging tassels, shade and fine tufts.","Elf Quastenpaare, Schatten und feine Büschel."),text("Separate shaded western tassels.","Abgesetzte schattige Westquasten."),text("A hanging tassel at each branch.","Eine hängende Quaste an jedem Ast."),text("Twenty-two long hooked brushes.","Zweiundzwanzig lange gebogene Pinsel."))
    k.carried()
    k.finish()
    story = text("Drooping pairs of needle tassels interrupt a long bare-footed larch spire.","Hängende Nadelquastenpaare unterbrechen eine lange Lärchenspitze über kahlem Stammfuß.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
