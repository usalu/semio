"""🎨 A terracotta cuff holds a slim indoor fig with a spiral of violin-shaped paddles."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/fiddle-leaf-fig", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("flowerpot","pot","cherry","terracotta",[(0,0,.108,.106),(.023,0,.112,.111),(.228,0,.145,.143),(.26,0,.147,.145)])
    loft("lip","pot","sunflower","terracotta",[(.229,0,.147,.145),(.242,0,.162,.16),(.278,0,.161,.16),(.287,0,.15,.148)])
    b("earth","pot","shade","potting-compost",(.277,0,0),(.014,.141,.138))
    for name,length in [("trunk-1",.72),("trunk-2",.50),("trunk-3",.43)]:
        h(name,name,"shade","ficus-wood",.28 if name=="trunk-1" else -.014,length+.03,.021)
    blades=[(1,.38),(2,.40),(4,.38),(5,.37),(8,.35),(10,.33),(13,.30),(17,.27),(20,.24),(22,.20),(3,.39),(6,.36),(9,.34),(12,.31),(15,.29),(18,.26),(21,.22),(7,.35),(11,.32),(14,.30),(16,.28),(19,.25)]
    for i,length in blades[:pick(22,17,13,10)]:
        name="blade-"+str(i).zfill(2)
        breadth=length*pick(.34,.36,.38,.40)
        loft(name,name,"grass","ficus-leaf",[(0,0,.016,.018),(length*.20,.012,.029,breadth*.70),(length*.39,.019,.031,breadth*.59),(length*.63,.031,.039,breadth),(length*.81,.032,.031,breadth*.93),(length,.01,.016,breadth*.28)])
        if scale<=100 and i%2==0:
            rod(name+"-vein",name,"sky","ficus-leaf",(.038,.041,0),(length*.8,.065,0),.009)
    details=pick(text("Twenty-two pinched blades with alternating veins.","Zweiundzwanzig geschnürte Spreiten mit wechselnden Adern."),text("Seventeen fiddle blades with bright midribs.","Siebzehn Geigenblätter mit hellen Mittelrippen."),text("Thirteen plain broad paddles.","Dreizehn breite einfache Blätter."),text("Ten large leaf silhouettes in a cuffed pot.","Zehn große Blattformen über dem Topfrand."))
    if scale != 500:
        k.carried()
        k.finish()
    story = text("A terracotta cuff holds a slim indoor fig with a spiral of violin-shaped paddles.","Ein Terrakottatopf trägt eine schlanke Zimmerfeige mit spiralig angeordneten geigenförmigen Blättern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
