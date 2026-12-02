"""🌿 A tall bare plane trunk ends in six swollen pruning knuckles sprouting upright tufts."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/london-plane-pollarded",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("root","root-plate","shade","plane-bark",[(0,0,.49,.45),(.16,0,.38,.35),(.46,0,.29,.27)])
    loft("column","trunk","shade","plane-bark",[(0,0,.30,.275),(1.54,.02,.28,.26),(3.36,.015,.25,.23)])
    b("pollard-head","head","shade","plane-bark-scarred",(.47,0,0),(.62,.54,.51))
    for label,top in [("e",(2.22,7.99,-.42)),("ne",(.91,8.06,1.57)),("nw",(-1.48,8.07,1.91)),("w",(-1.82,8.07,-.41)),("s",(-.16,8.14,-2.14)),("c",(.20,8.27,.12))]:
        a="s-"+label+"a"; f="s-"+label+"b"
        join("k-"+label,a,.225,.245,"plane-bark")
        b("knuckle-"+label,a,"shade","plane-bark-scarred",(0,0,0),(.30,.38,.33))
        join(a,f,.128,.10,"plane-twig")
        k.rope("tip-"+label,f,"shade","plane-twig",k.frame(f)[0],top,.10,.045)
        x,y,z=top
        k.bead("tuft-"+label,f,"grass","plane-leaf-sun",(x,y-.45,z),(.75,1.02,.77))
        for j,(dx,dy,dz) in enumerate([(-.32,-.38,.29),(.34,-.11,-.20),(.09,.06,.33)][:pick(3,2,1,0)]):
            k.bead("bud-"+label+str(j),f,"sky" if j==2 else "grass","plane-leaf-sun",(x+dx,y+dy-.43,z+dz),(.48,.62,.49))
    details=pick(text("Three buds surround every tall pollard shoot.","Drei Knospen an jedem Kopftrieb."),text("Pairs of leaf buds on swollen knuckles.","Blattknospenpaare über dicken Knöcheln."),text("Single buds and six pruning heads.","Einzelne Knospen und sechs Schnittköpfe."),text("Six upright tufts above the knuckles.","Sechs aufrechte Büschel über den Knöcheln."))
    k.carried()
    k.finish()
    story = text("A tall bare plane trunk ends in six swollen pruning knuckles sprouting upright tufts.","Ein hoher kahler Platanenstamm endet in sechs dicken Schnittknöcheln mit aufrechten Laubtrieben.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
