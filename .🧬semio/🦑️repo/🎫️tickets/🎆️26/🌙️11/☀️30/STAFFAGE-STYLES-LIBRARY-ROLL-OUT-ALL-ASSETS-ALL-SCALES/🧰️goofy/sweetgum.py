"""🌿 Scarlet star-shaped leaf clusters spiral up a slender sweetgum leader."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/sweetgum",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    from math import cos,sin,tau
    k.egg("toe","root-plate","shade","sweetgum-bark","y",[(0,0,.49,.43),(.23,0,.39,.35),(.71,0,.22,.21)])
    for a,z,r in [("trunk","leader-1",.24),("leader-1","leader-2",.21),("leader-2","leader-3",.16),("leader-3","leader-4",.12)]:
        join(a,z,r,r*.79,"sweetgum-bark")
    loft("spire","leader-4","shade","sweetgum-bark-young",[(0,0,.1,.09),(2.8,0,.053,.05),(3.48,0,.02,.018)])
    for i,r in enumerate([1.13,1.22,1.24,1.18,1.03,1.01,.92,.89,.82,.77,.73,.68],1):
        limb=f"limb-{i}";elbow=limb+"-2";f="fol-"+limb
        join(limb,elbow,.14,.088,"sweetgum-bark")
        join(elbow,f,.089,.045,"sweetgum-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"cherry","sweetgum-leaf-shade",(x,y+.30,z),(r,.70*r,r*.88))
        n=pick(5,5,4,3)
        for j in range(n):
            angle=tau*j/n+i*.27
            k.bead(f+"-point-"+str(j),f,"cherry","sweetgum-leaf-sun",(x+.73*r*cos(angle),y+.51*r,z+.65*r*sin(angle)),(.47*r,.38*r,.43*r))
        if scale<=100:k.bead(f+"-light",f,"sunflower","sweetgum-leaf-sun",(x,y+.72*r,z),(.46*r,pick(.34,.26,0,0)*r,.45*r))
    k.bead("top-bud","leader-4","cherry","sweetgum-leaf-sun",(-.06,17.42,.03),(.74,.59,.65))
    details=pick(text("Five red points around a gold crown.","Fünf rote Spitzen um eine goldene Mitte."),text("Five points with a smaller central light.","Fünf Spitzen mit kleinerem Licht."),text("Four scarlet points.","Vier scharlachrote Spitzen."),text("Three lobes stand for the star leaves.","Drei Lappen stehen für die Sternblätter."))
    k.carried()
    k.finish()
    story = text("Scarlet star-shaped leaf clusters spiral up a slender sweetgum leader.","Scharlachrote sternförmige Blattbüschel winden sich am schlanken Amberbaum empor.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
