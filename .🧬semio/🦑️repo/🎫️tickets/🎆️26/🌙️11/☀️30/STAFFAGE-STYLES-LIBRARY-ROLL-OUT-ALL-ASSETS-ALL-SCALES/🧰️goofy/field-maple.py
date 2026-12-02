"""🎨 Three forked stems carry a patchwork of small leafy mittens above one low sweeping branch."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/field-maple", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("toe","root-plate","shade","maple-bark",[(0,0,.33,.31),(.13,0,.28,.26),(.32,0,.22,.21)])
    for name,length,base,end in [("stem",1.6,.24,.21),("stem-a",5.64,.17,.08),("stem-b",5.32,.16,.07),("stem-c",7,.18,.07)]:
        loft(name,name,"shade","maple-bark",[(0,0,base,base),(.56*length,.027,base*.81,base*.87),(length,0,end,end)])
    for name,length,size in [("low",1.04,1.05),("a1",2.87,1.03),("a2",1.28,1.09),("b1",2.79,1.03),("b2",1.64,1.13),("c1",1.65,1.12),("c2",1.92,1.06),("c3",1.59,.98)]:
        stem="limb-"+name
        k.rope(stem,stem,"shade","maple-bark-young",k.frame(stem)[0],k.frame("fol-"+stem)[0],.113,.081)
        f="fol-"+stem
        b(f,f,"grass","maple-leaf-sun",(.12,0,0),(pick(.87,.91,.97,1.01),size,size*.99))
        b(f+"-thumb",f,"grass","maple-leaf-sun",(.48,.54,-.22),(.59,.62,.56))
        if scale<=200:
            b(f+"-finger",f,"grass","maple-leaf-sun",(.69,-.21,.38),(.54,.56,.52))
        if scale<=100:
            b(f+"-shadow",f,"sky","maple-leaf-shade",(.07,-.44,-.40),(.56,.59,.56))
        if scale==50:
            b(f+"-notch",f,"grass","maple-leaf-sun",(.67,-.59,.13),(.36,.39,.38))
    for f,along,high,width in [("fol-top",.40,1.05,.99),("fol-core-low",.58,1.51,1.47),("fol-core-high",.44,1.47,1.35)]:
        b(f,f,"grass","maple-leaf-sun",(along,0,0),(high,width,width*.94))
    details=pick(text("Thumbs, fingers and shallow notches around each leaf mitten.","Daumen, Finger und Kerben um jedes Laubpolster."),text("Separate shaded palm and projecting fingers.","Getrennte schattige Handfläche und Finger."),text("Three-lobed mitten clusters.","Dreilappige Laubfäustlinge."),text("One mitten and thumb per branch.","Ein Fäustling mit Daumen pro Ast."))
    k.carried()
    k.finish()
    story = text("Three forked stems carry a patchwork of small leafy mittens above one low sweeping branch.","Drei gegabelte Stämme tragen kleine Laubfäustlinge über einem tief schwingenden Ast.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
