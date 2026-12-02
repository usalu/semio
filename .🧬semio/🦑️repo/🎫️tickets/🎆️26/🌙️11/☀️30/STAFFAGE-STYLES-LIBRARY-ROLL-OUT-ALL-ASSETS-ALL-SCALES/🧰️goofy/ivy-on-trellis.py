"""🌿 Four winding ivy stems climb a timber panel, wearing layers of pointed heart-shaped leaves."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/ivy-on-trellis",scale,pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for s in ("post-l","post-r"):
        loft(s,s,"sunflower","timber-c24",[(0,0,.052,.044),(2.035,0,.052,.044),(2.102,0,.035,.034)],exponent=4)
    for i,y in enumerate((.33,.75,1.18,1.60,1.97)):
        k.rope("rail-"+str(i),"panel","shade","timber-c24",(-.90,y,-.028),(.90,y,-.028),.028)
    for i,x in enumerate((-.66,-.20,.20,.63),1):
        s="stem-"+str(i)
        k.bend(s,s,"grass","ivy-stem",[(x,0,0,.039,.037),(x-.041,.42,.019,.036,.035),(x+.062,.92,.013,.032,.030),(x-.065,1.44,.026,.030,.029),(x+.042,1.97,.018,.024,.021)])
        for end,y,height in [("lo",.70,.57),("hi",1.33,.58)]:
            f="fol-"+str(i)+"-"+end
            for j,(dx,dy,z) in enumerate([(-.11,.03,.044),(.10,.24,-.028),(-.10,.44,.038),(.04,.13,.06)][:pick(4,3,3,2)]):
                k.egg(f+"-heart-"+str(j),f,"grass" if j!=3 else "sky","ivy-leaf","y",[(y+dy-.16,x+dx,.033,.024),(y+dy-.045,x+dx,.105,.047),(y+dy+.058,x+dx,pick(.151,.164,.177,.20),.063),(y+dy+.14,x+dx,pick(.12,.132,.144,.158),.054),(y+dy+.18,x+dx,.055,.029)],cz=z)
    details=pick(text("Four hearts cluster around each curling section.","Vier Herzen um jeden gewundenen Abschnitt."),text("Triple leaves and five timber rails.","Dreierblätter und fünf Holzriegel."),text("Broad overlapping leaf hearts.","Breite überlappende Blattherzen."),text("Twin leaf hearts along every stem.","Zwei Blattherzen je Triebabschnitt."))
    k.carried()
    k.finish()
    story = text("Four winding ivy stems climb a timber panel, wearing layers of pointed heart-shaped leaves.","Vier sich windende Efeutriebe erklimmen ein Holzspalier mit Lagen spitzer Herzblätter.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
