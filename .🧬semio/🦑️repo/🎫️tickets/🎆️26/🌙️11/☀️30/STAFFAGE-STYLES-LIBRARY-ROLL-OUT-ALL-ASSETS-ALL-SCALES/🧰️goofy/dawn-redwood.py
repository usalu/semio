"""🎨 A red-brown spire threads ten scalloped skirts of feathery foliage."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/dawn-redwood", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("fluted-base","root-plate","shade","metasequoia-bark",[(0,0,.92,.79),(.21,.02,.78,.70),(.55,0,.59,.56)])
    for name,length,base,tip in [("trunk-1",6.5,.62,.48),("trunk-2",6,.49,.38),("trunk-3",6,.40,.30),("trunk-4",6,.31,.18),("leader",4.4,.19,.04)]:
        loft(name,name,"shade","metasequoia-bark",[(0,0,base,base),(.56*length,0,base*.87,base*.85),(length+.05,0,tip,tip)])
    tiers=[("trunk-1",1.82,4.52),("trunk-1",4.34,4.21),("trunk-2",.33,3.98),("trunk-2",2.85,3.67),("trunk-2",5.40,3.32),("trunk-3",1.94,2.95),("trunk-3",4.47,2.64),("trunk-4",1.05,2.19),("trunk-4",3.64,1.67),("leader",.17,1.21)]
    for i,(stem,start,width) in enumerate(tiers):
        loft("skirt-"+str(i),stem,"grass","metasequoia-foliage-sun",[(start,0,.46*width,.49*width),(start+.33,.04,.97*width,.94*width),(start+.72,.025,width,.96*width),(start+1.48,-.02,.72*width,.68*width),(start+2.18,0,.29*width,.26*width)])
        if scale<=200:
            b("scallop-"+str(i),"branch-"+str(i+1)+"-1","grass","metasequoia-foliage-sun",(.49*width,.43,.09),(.51*width,.63,.36*width))
        if scale<=100:
            b("feather-"+str(i),stem,"sky","metasequoia-foliage-shade",(start+.62,-width*.30,width*.50),(.54,width*.58,width*.38))
        if scale==50:
            b("fringe-"+str(i),stem,"grass","metasequoia-foliage-sun",(start+.65,width*.43,-width*.46),(.59,width*.51,width*.44))
    loft("spire","top-spray","grass","metasequoia-foliage-sun",[(.22,0,1.01,1.06),(1.39,.03,1.12,1.05),(2.56,0,.77,.71),(3.89,-.014,.29,.26),(4.79,0,.041,.045)])
    details=pick(text("Ten skirts have scallops, feathers and fringes.","Zehn Röcke mit Bögen, Federn und Fransen."),text("Separate shaded feather tips.","Abgesetzte schattige Federspitzen."),text("One moving scallop per skirt.","Ein bewegter Bogen pro Rock."),text("Ten overlapping tapered skirts.","Zehn überlappende, verjüngte Röcke."))
    k.carried()
    k.finish()
    story = text("A red-brown spire threads ten scalloped skirts of feathery foliage.","Eine rotbraune Turmspitze durchstößt zehn gewellte Röcke aus gefiedertem Laub.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
