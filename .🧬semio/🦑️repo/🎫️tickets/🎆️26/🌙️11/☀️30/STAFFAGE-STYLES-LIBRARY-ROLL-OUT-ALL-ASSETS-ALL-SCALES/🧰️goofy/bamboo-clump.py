"""🎨 Six jointed gold canes fan out under sprays of narrow green blades."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/bamboo-clump", scale, pen=None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("leaf-litter","root-plate","shade","leaf-litter",(.9,.018,0),(.927,.018,.44))
    canes=[(1,1.04,1.01,1.70,.885,-.32,.19),(2,1.26,1.22,2.03,1.052,.24,-.26),(3,1.15,1.11,1.85,.968,-.31,-.23),(4,.984,.961,1.64,.851,.35,.19),(5,.815,.8,1.36,.71,-.26,.24),(6,.674,.655,1.11,.577,.24,-.17)]
    for i,low,mid,high,blade,reach,spread in canes:
        for j,(suffix,length) in enumerate((("a",low),("b",mid),("c",high))):
            bone="culm-%d-%s"%(i,suffix)
            girth=pick(.035,.041,.048,.057)*(1-j*.1)
            loft("cane-%d-%s"%(i,suffix),bone,"sunflower","bamboo-culm",[(.017 if j==0 else 0,0,girth,girth),(length*.44,0,girth*.97,girth*.97),(length,0,girth*.79,girth*.79)])
            if scale<=200:
                b("joint-%d-%s"%(i,suffix),bone,"grass","bamboo-culm",(length*.57,0,0),(.031,girth*1.35,girth*1.35))
            if scale<=100 and j!=2:
                b("base-ring-%d-%s"%(i,suffix),bone,"shade","bamboo-culm",(.023,0,0),(.021,girth*1.23,girth*1.23))
        tuft="fol-"+str(i)
        b("blade-up-"+str(i),tuft,"grass","bamboo-leaf",(blade*.54,reach*.16,spread*.14),(blade*.58,.114,.124))
        rod("side-twig-"+str(i),tuft,"shade","bamboo-culm",(.13,0,0),(.57,reach,spread),.023)
        b("blade-out-"+str(i),tuft,"grass","bamboo-leaf",(.54,reach,spread),(.201,.239,.131))
        if scale<=200:
            rod("inward-sprig-"+str(i),tuft,"grass","bamboo-culm",(.166,0,0),(.266,-reach*.71,-spread*.73),.018)
            b("blade-in-"+str(i),tuft,"sky","bamboo-leaf",(.27,-reach*.7,-spread*.73),(.243,.187,.134))
        if scale<=100:
            rod("upper-sprig-"+str(i),tuft,"grass","bamboo-culm",(.548,reach*.1,0),(.737,reach*.73,-spread*.49),.016)
            b("blade-tip-"+str(i),tuft,"grass","bamboo-leaf",(.75,reach*.73,-spread*.49),(.187,.121,.093))
        if scale==50:
            rod("leaf-rib-"+str(i),tuft,"sunflower","bamboo-leaf",(.31,reach*.09,spread*.14),(.76,reach*.11,spread*.14),.014)
    details=pick(text("Paired culm collars, leaf ribs and four blades per spray.","Doppelte Halmringe, Blattrippen und vier Blätter je Schopf."),text("Separate collars and overlapping blades.","Einzelne Ringe und überlappende Blätter."),text("Six golden canes with green joints.","Sechs goldene Halme mit grünen Knoten."),text("Six thick canes with paired blades.","Sechs dicke Halme mit Blattpaaren."))
    k.carried()
    k.finish()
    story = text("Six jointed gold canes fan out under sprays of narrow green blades.","Sechs gegliederte goldene Halme fächern sich unter schmalen grünen Blattschöpfen auf.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
