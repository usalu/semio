"""🌿 Broad blue-green crown pillows shelter paired yellow samara wings."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/sycamore-maple",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("foot","root-plate","shade","maple-bark","y",[(0,0,.91,.84),(.23,0,.72,.68),(.62,0,.49,.46)])
    k.egg("lower-stem","stem","shade","maple-bark","y",[(.26,0,.52,.52),(2.3,.03,.45,.43),(4.65,.06,.37,.37)])
    for a,z,r in [("leader-1","leader-2",.46),("leader-2","leader-3",.35),("leader-3","fol-top",.24)]:
        join(a,z,r,r*.72,"maple-bark")
    for band,tags,r in [(1,"abcde",2.95),(2,"abcd",3.17),(3,"abcd",2.88),(4,"abc",2.45),(5,"t",2.64)]:
        for i,tag in enumerate(tags):
            f="fol-top" if band==5 else f"fol-limb-{band}{tag}"
            if band<5:join(f[4:],f,.33-.044*band,.13,"maple-bark-young")
            x,y,z=k.frame(f)[0]
            k.bead(f,f,"grass","maple-leaf-shade",(x,y+.79,z),(r,1.89,r*.91))
            if scale<=200:
                k.bead(f+"-tuft",f,"grass","maple-leaf-sun",(x+.72,y+1.62,z+.59),(.68*r,1.41,.63*r))
            if scale<=100:
                k.bead(f+"-shadow",f,"sky","maple-leaf-shade",(x-.49,y+.54,z-.82),(.69*r,1.15,.62*r))
            if band in (1,2) and i%2==0 and scale!=500:
                for side in (-1,1):
                    k.rope(f+("-samara-left" if side<0 else "-samara-right"),f,"sunflower","maple-wood",(x,y-.62,z+.82),(x+side*.54,y-1.11,z+1.15),.13,pick(.29,.26,.23,.20))
    details=pick(text("Green tufts, blue shadows and double yellow keys.","Grüne Büschel, blaue Schatten und gelbe Doppelflügel."),text("Rounded tufts with smaller keys.","Runde Büschel mit kleineren Flügeln."),text("Paired cushions and yellow keys.","Kissenpaare und gelbe Flügel."),text("One cushion per bough.","Ein Polster pro Ast."))
    k.carried()
    k.finish()
    story = text("Broad blue-green crown pillows shelter paired yellow samara wings.","Breite blaugrüne Kronenkissen tragen paarige gelbe Samenflügel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
