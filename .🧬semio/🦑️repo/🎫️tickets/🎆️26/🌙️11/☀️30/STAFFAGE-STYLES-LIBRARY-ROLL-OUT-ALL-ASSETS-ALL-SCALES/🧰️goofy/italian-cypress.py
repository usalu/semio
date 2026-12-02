"""🌿 A narrow flame of upright feather tips wraps the cypress trunk and closes in a needle point."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/italian-cypress",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    loft("toe","root-plate","shade","cypress-bark",[(0,0,.32,.30),(.10,0,.27,.25),(.32,0,.19,.19)])
    for name,length,base,end in [("trunk-1",4.2,.21,.17),("trunk-2",4.5,.18,.13),("trunk-3",4.5,.14,.08),("leader",4.3,.09,.028)]:
        loft(name,name,"shade","cypress-bark",[(0,0,base,base),(length,0,end,end)])
    for tier,number,span,wide in [(1,5,3.3,.96),(2,5,3.49,1.08),(3,5,3.53,1.17),(4,5,3.47,1.15),(5,4,3.18,1.03),(6,4,2.85,.85),(7,3,2.47,.66)]:
        for i in range(1,min(number,pick(5,4,3,2))+1):
            f="spray-"+str(tier)+"-"+str(i)
            x,z=[(.31,.18),(-.28,-.29),(.08,-.42),(-.36,.22),(.40,-.10)][i-1]
            ox,oy,oz=k.frame(f)[0]
            k.egg(f,f,"grass","cypress-foliage-sun","y",[(oy+.12,x*.19,.28*wide,.27*wide),(oy+.57,x*.71,.71*wide,.78*wide),(oy+1.15,x,.85*wide,.90*wide),(oy+span*.71,x*1.12,.62*wide,.64*wide),(oy+span,x*.67,.13*wide,.14*wide)],cz=z)
            if scale<=100 and i==2:
                k.bead(f+"-fold",f,"sky","cypress-foliage-shade",(x,oy+1.34,z-.36),(.44*wide,.81,.47*wide))
    loft("finial","spire","grass","cypress-foliage-sun",[(0,0,.29,.26),(.49,.045,.36,.33),(1.24,.018,.27,.23),(2.03,-.01,.12,.10),(2.52,0,.017,.017)])
    details=pick(text("Five distinct sprays with blue shadow folds.","Fünf getrennte Schöpfe mit blauen Schattenfalten."),text("Four flame-like sprays in each main tier.","Vier flammenartige Schöpfe je Hauptetage."),text("Three upright flame folds per tier.","Drei aufrechte Flammenfalten je Etage."),text("Paired tapering blades and a pointed tip.","Gepaarte spitz zulaufende Blätter und schmale Spitze."))
    k.carried()
    k.finish()
    story = text("A narrow flame of upright feather tips wraps the cypress trunk and closes in a needle point.","Eine schmale Flamme aus aufrechten Federspitzen umhüllt den Zypressenstamm und endet nadelspitz.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
