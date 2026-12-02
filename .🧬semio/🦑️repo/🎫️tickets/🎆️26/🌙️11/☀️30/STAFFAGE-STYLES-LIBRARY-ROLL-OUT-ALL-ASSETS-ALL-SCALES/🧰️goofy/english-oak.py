"""🎨 A knuckled oak throws heavy elbows outward under a broad crown of scalloped green clouds."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/english-oak", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("butt","root-plate","shade","oak-bark",[(0,0,.91,.89),(.16,.02,.78,.72),(.43,0,.62,.59)])
    for name,length,base,tip in [("trunk",3,.64,.53),("trunk-upper",2.8,.54,.42),("leader",2.41,.43,.32),("leader-top",5.4,.34,.15)]:
        loft(name,name,"shade","oak-bark",[(0,0,base,base),(.41*length,.06,base*.94,base*.88),(length+.05,0,tip,tip)])
    limbs=[("w-low",4.58,3.50),("e-low",4.4,3.36),("n-low",4.04,3.07),("s-low",3.96,3),("w-mid",4.51,3.34),("e-mid",4.43,3.27),("nw-mid",4.25,3.13),("se-mid",4.15,3.07)]
    for name,first,second in limbs:
        d="limb-"+name
        h(d+"-knuckle",d+"-collar","shade","oak-bark",-.16,.48,.38)
        loft(d,d,"shade","oak-bark",[(0,0,.33,.32),(first*.55,-.12,.28,.26),(first,0,.22,.21)])
        h("br-"+name,"br-"+name,"shade","oak-bark",-.12,second,.205)
    for name,length in [("s",5.76),("w",5.75),("e",5.59),("n",5.45)]:
        s="br-leader-"+name
        h(s,s,"shade","oak-bark",-.27,length,.215)
    for i,name in enumerate([a[0] for a in limbs]+["leader-s","leader-w","leader-e","leader-n","top"]):
        f="fol-"+name
        spread=(2.18,2.07,2.19,2.26,2.38,2.41,2.21,2.28,2.12,2.02,2.13,2.15,2.32)[i]
        b(f,f,"grass","oak-leaf-sun",(.59,0,0),(pick(2.07,2.16,2.24,2.36),spread,spread*.97))
        if scale<=200:
            b(f+"-lobe",f,"grass","oak-leaf-sun",(.88,spread*.49,spread*.21),(1.44,.72*spread,.70*spread))
        if scale<=100:
            b(f+"-shade",f,"sky","oak-leaf-shade",(.31,-spread*.51,-spread*.23),(1.35,spread*.67,spread*.72))
        if scale==50:
            b(f+"-bud",f,"grass","oak-leaf-sun",(1.62,spread*.16,-spread*.35),(1.13,spread*.59,spread*.51))
    details=pick(text("Distinct knuckles and four-lobed cloud crowns.","Deutliche Astknie und vierlappige Laubwolken."),text("Triple cloud lobes.","Dreilappige Laubwolken."),text("Two big lobes at every arm.","Zwei dicke Lappen an jedem Arm."),text("One deeply separated cloud per branch.","Eine klar abgesetzte Wolke pro Ast."))
    k.carried()
    k.finish()
    story = text("A knuckled oak throws heavy elbows outward under a broad crown of scalloped green clouds.","Eine knorrige Eiche schiebt schwere Astknie unter breite gewellte Laubwolken.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
