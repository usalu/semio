"""🌿 Five elbowed arms reach up the sides of a tall ribbed saguaro column."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/saguaro-cactus",scale,pen={200:.12,500:.065}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for s,length,base,end in [("trunk-1",3,.245,.31),("trunk-2",3,.31,.325),("trunk-3",2.6,.325,.28),("crown",1.4,.28,.018)]:
        loft(s,s,"grass","saguaro-stem",[(0,0,base,base),(.39*length,0,base*1.04,base),(.79*length,0,base,base),(length,0,end,end)])
        if scale<=200:
            b(s+"-rib",s,"grass","saguaro-stem",(.46*length,.72*base,0),(.46*length,.34*base,base*.35))
        if scale<=100:
            for j,u in enumerate([.19,.47,.73][:pick(3,2,0,0)]):
                b(s+"-areole-"+str(j),s,"cream","saguaro-areole-wool",(u*length,.56*base,-.79*base),(.054,.044,.032))
    for i,reach in [(1,3.05),(2,3.0),(3,2.35),(4,1.45),(5,.62)]:
        arm="arm-"+str(i)+"-"
        for a,z in zip("abcde","bcdef"):
            k.rope(arm+a,arm+a,"grass","saguaro-stem",k.frame(arm+a)[0],k.frame(arm+z)[0],.171,.169)
        f=arm+"f"
        loft(f,f,"grass","saguaro-stem",[(-.04,0,.171,.171),(.32*reach,.006,.179,.17),(.78*reach,0,.171,.16),(.95*reach,0,.139,.128),(reach+.03,0,.067,.065)])
        if scale==50:
            b(f+"-tip",f,"cream","saguaro-areole-wool",(.82*reach,.13,-.09),(.062,.04,.034))
    details=pick(text("Vertical ribs and little woolly areoles along the columns.","Längsrippen und kleine Wollareolen an den Säulen."),text("Pairs of wool dots on the ribs.","Wollpunktpaare an den Rippen."),text("Single raised ribs on the main column.","Einzelne Rippen auf der Hauptsäule."),text("Five blunt arms on one unbroken column.","Fünf stumpfe Arme an einer durchgehenden Säule."))
    k.carried()
    k.finish()
    story = text("Five elbowed arms reach up the sides of a tall ribbed saguaro column.","Fünf abgewinkelte Arme wachsen an einer hohen gerippten Saguaro-Säule empor.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
