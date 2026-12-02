"""🎨 Five low arms shoulder a dense yew dome with a high crest and drooping needle cushions."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/english-yew", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("base","root-plate","shade","yew-bark",[(0,0,.62,.56),(.16,.02,.48,.41),(.37,0,.39,.37)])
    h("bole","trunk","shade","yew-bark",.06,2.1,.36)
    h("spine","leader","shade","yew-bark",0,5.75,.24)
    for i,stem,branch,girth in [(1,4.11,3.35,2.28),(2,2.77,2.94,2.51),(3,4.30,3.36,2.07),(4,3.19,3.22,2.40),(5,2.99,2.99,2.39)]:
        s=str(i)
        h("arm-"+s,"limb-"+s,"shade","yew-bark",-.06,stem,.22)
        h("fork-"+s,"branch-"+s,"shade","yew-bark",-.09,branch,.146)
        f="mass-"+s+"-outer"
        b("skirt-"+s,f,"grass","yew-needles-shade",(.14,0,0),(pick(2.42,2.50,2.60,2.66),girth,girth*.97))
        g="mass-"+s+"-upper"
        b("upper-"+s,g,"grass","yew-needles-sun",(.61,0,0),(2.28,1.98,2.06))
        if scale<=200:
            b("fold-"+s,f,"grass","yew-needles-sun",(.67,girth*.42,-.49),(1.57,girth*.70,girth*.68))
        if scale<=100:
            b("crease-"+s,g,"sky","yew-needles-shade",(.77,-.88,.75),(1.28,1.32,1.25))
        if scale==50:
            b("lip-"+s,f,"grass","yew-needles-sun",(1.44,.14,.81),(.98,1.27,1.12))
    b("core","mass-core","grass","yew-needles-shade",(1.1,0,0),(2.70,2.54,2.60))
    b("crest","mass-top","grass","yew-needles-sun",(1.56,0,0),(2.61,2.01,2.12))
    details=pick(text("A folded skirt of needle pads with little lips.","Ein gefalteter Rock aus Nadelpolstern mit kleinen Säumen."),text("Blue creases between needle pads.","Blaue Falten zwischen Nadelpolstern."),text("Overlapping folds and a crest.","Überlappende Falten und ein Scheitel."),text("Ten round shoulders around a high crest.","Zehn runde Schultern um einen hohen Scheitel."))
    k.carried()
    k.finish()
    story = text("Five low arms shoulder a dense yew dome with a high crest and drooping needle cushions.","Fünf niedrige Arme stützen eine dichte Eibenkuppel mit hohem Scheitel und hängenden Nadelpolstern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
