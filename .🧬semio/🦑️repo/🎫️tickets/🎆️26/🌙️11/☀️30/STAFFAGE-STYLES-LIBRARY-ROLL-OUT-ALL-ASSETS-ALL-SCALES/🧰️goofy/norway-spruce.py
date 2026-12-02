"""🌿 The spruce hangs fifteen stepped collars of pointed needles around a long straight stem."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/norway-spruce",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for s,length,base,end in [("root-plate",.6,.68,.49),("trunk-1",6.9,.51,.40),("trunk-2",7,.41,.30),("trunk-3",6,.31,.22),("trunk-4",5,.22,.12),("leader",4.5,.13,.024)]:
        loft(s,s,"shade","spruce-bark",[(0,0,base,base),(.56*length,.01,base*.85,base*.88),(length,0,end,end)])
    for i,r in enumerate([4.18,3.98,3.67,3.46,3.19,2.95,2.67,2.44,2.19,1.94,1.72,1.45,1.21,.97,.74],1):
        f="whorl-"+str(i).zfill(2)
        loft(f,f,"grass","spruce-needles-sun",[(-.55,0,.68*r,.62*r),(-.38,.04,r,.89*r),(-.12,.025,.97*r,.86*r),(.43,0,.79*r,.71*r),(1.39,0,.32*r,.29*r),(1.79,0,.12*r,.11*r)])
        for j,side in enumerate(("w","e")[:pick(2,2,1,0)]):
            s="spray-"+side+"-"+str(i).zfill(2)
            b(s,s,"sky" if scale==50 and j==1 else "grass","spruce-needles-shade",(.61*r,-.20,0),(r*.34,pick(.75,.68,.58,.51),.31*r))
        if scale==50:
            b(f+"-fringe",f,"grass","spruce-needles-sun",(-.39,.38*r,.50*r),(.49,.39*r,.31*r))
    loft("spire","leader","grass","spruce-needles-sun",[(3.16,0,.43,.42),(3.67,0,.51,.46),(4.5,0,.022,.021)])
    details=pick(text("Twin drooping tips, fringe and shaded needles.","Doppelte Hängespitzen, Fransen und Schattennadeln."),text("Pairs of needle tips below the collars.","Nadelspitzenpaare unter den Kragen."),text("One drooping tip at each tier.","Eine Hängespitze je Stufe."),text("Fifteen simple stepped collars.","Fünfzehn einfache Stufenkragen."))
    k.carried()
    k.finish()
    story = text("The spruce hangs fifteen stepped collars of pointed needles around a long straight stem.","Die Fichte trägt fünfzehn gestufte Kragen spitzer Nadeln um einen langen geraden Stamm.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
