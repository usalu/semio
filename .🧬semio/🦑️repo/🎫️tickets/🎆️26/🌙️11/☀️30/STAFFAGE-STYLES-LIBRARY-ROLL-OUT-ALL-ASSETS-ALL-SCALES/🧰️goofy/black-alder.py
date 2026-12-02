"""🎨 A slender dark alder rises through rounded leaf clusters with uneven lobes and a narrow top."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/black-alder", scale, pen=None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("buttress","root-plate","shade","alder-bark",[(0,0,.473,.431),(.19,.012,.401,.379),(.531,0,.335,.329)])
    for bone,length,r0,r1 in (("stem-1",5,.333,.274),("stem-2",5.5,.276,.204),("stem-3",5,.208,.125),("leader",3.3,.128,.05)):
        loft(bone,bone,"shade","alder-bark",[(-.033,0,r0,r0*.96),(.42,0,r0*.99,r0),(length*.59,.033,r0*.82,r0*.85),(length,.004,r1,r1)])
    lobes=[(1,2.68,1.31,1.45,1.38),(2,2.87,1.39,1.48,1.44),(3,1.41,1.55,1.39,1.06),(4,2.46,1.48,1.46,1.38),(5,3.22,1.28,1.42,1.52),(6,2.35,1.43,1.54,1.37),(7,1.69,1.74,1.39,1.11),(8,2.49,1.46,1.5,1.45),(9,2.66,1.47,1.31,1.35),(10,1.73,1.39,1.32,1.24),(11,1.44,1.37,1.19,1.22),(12,1.52,1.29,1.15,1.12),(13,1.24,1.12,1.06,1.02)]
    for i,length,long,deep,side in lobes:
        stem="limb-"+str(i)
        fol="fol-"+str(i)
        loft("limb-"+str(i),stem,"shade","alder-bark-young",[(0,0,.159,.137),(length*.42,.044,.116,.111),(length*.77,-.022,.094,.084),(length,0,.071,.069)])
        b("rounded-leaves-"+str(i),fol,"grass","alder-leaf-sun",(.04,0,0),(long*pick(.92,.97,1.02,1.08),deep,side))
        if scale<=200:
            b("shade-lobe-"+str(i),fol,"sky","alder-leaf-shade",(-.128,-deep*.39,-side*.27),(long*.75,deep*.71,side*.73))
        if scale<=100:
            b("sun-lobe-"+str(i),fol,"grass","alder-leaf-sun",(.22,deep*.42,side*.31),(long*.68,deep*.67,side*.72))
        if scale==50 and i in (1,3,4,6,8,9,11,13):
            b("edge-bud-"+str(i),fol,"grass","alder-leaf-sun",(.37,deep*.51,-side*.33),(long*.47,deep*.45,side*.44))
    b("terminal-tuft","fol-top","grass","alder-leaf-sun",(.08,0,0),(.66,1.06,.99))
    b("central-mass","fol-core","grass","alder-leaf-shade",(1.36,0,0),(pick(3.84,3.94,4.07,4.19),2.02,1.95))
    details=pick(text("Thirteen irregular lobes with small outer buds and shaded sides.","Dreizehn ungleiche Lappen mit kleinen Randknospen und Schattenseiten."),text("Separate sunlit and shaded leaf clusters.","Getrennte lichte und schattige Laubpolster."),text("Paired round masses on each branch.","Doppelte Laubpolster an jedem Ast."),text("Single swollen clusters and a narrow terminal tuft.","Einzelne dicke Polster und schmale Endkrone."))
    k.carried()
    k.finish()
    story = text("A slender dark alder rises through rounded leaf clusters with uneven lobes and a narrow top.","Eine schlanke dunkle Erle wächst durch rundliche, ungleich gelappte Laubpolster zu einer schmalen Spitze.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
