"""🌿 A tall bare trunk opens into a tiered umbrella of green needle cushions."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/stone-pine",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("toe","root-plate","shade","stone-pine-bark","y",[(0,0,.65,.59),(.23,0,.54,.50),(.64,0,.36,.33)])
    for a,z,r,t in [("trunk-1","trunk-2",.39,.33),("trunk-2","trunk-3",.33,.24),("trunk-3","leader",.25,.18),("leader","pl-top",.18,.1)]:
        join(a,z,r,t,"stone-pine-bark")
    for tag in ["w3","e3","w1","e1","w2","e2","top"]:
        f="pl-"+tag;x,y,z=k.frame(f)[0]
        if tag!="top":join("limb-"+tag,f,.19,.09,"stone-pine-bark-upper")
        r=2.7 if tag!="top" else 3.2
        k.egg(f,f,"grass","stone-pine-needles-shade","y",[(y-.18,x,r*.53,r*.35),(y+.21,x,r,r*.79),(y+.93,x,r*.92,r*.74),(y+1.65,x,r*.43,r*.42)],cz=z)
        if scale<=200:
            k.bead(f+"-puff",f,"grass","stone-pine-needles-sun",(x+.75,y+1.10,z+.32),(r*.63,.86,r*.56))
        if scale<=100:
            k.bead(f+"-under",f,"sky","stone-pine-needles-shade",(x-.71,y+.11,z-.24),(r*.59,.37,r*.52))
        if scale==50:k.bead(f+"-bud",f,"grass","stone-pine-needles-sun",(x-.59,y+1.36,z-.3),(r*.46,.65,r*.38))
    details=pick(text("Cushions with crownlets and cool undersides.","Polster mit kleinen Kronen und kühlen Unterseiten."),text("Blue undersides below green crowns.","Blaue Unterseiten unter grünen Kronen."),text("Two green forms per umbrella lobe.","Zwei grüne Formen pro Schirmlappen."),text("Seven umbrella lobes.","Sieben Schirmlappen."))
    k.carried()
    k.finish()
    story = text("A tall bare trunk opens into a tiered umbrella of green needle cushions.","Ein hoher kahler Stamm trägt einen Schirm aus gestuften grünen Nadelpolstern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
