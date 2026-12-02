"""🎨 A clipped boxwood globe on a stubby foot has a little swirl of glossy leaf buttons."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/boxwood-ball", scale, pen={100:.08,200:.06,500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("toe","stem","shade","box-bark",[(0,0,.079,.081),(.047,.004,.067,.068),(.14,0,.048,.048)])
    b("globe","crown","grass","box-leaf",(pick(.297,.294,.292,.293),0,0),(pick(.378,.379,.38,.384),pick(.383,.39,.395,.40),pick(.378,.384,.392,.397)))
    studs=[(.49,.239,.151),(.46,.104,.284),(.356,-.078,.325),(.267,-.217,.284),(.182,-.276,.206),(.14,-.314,.103),(.351,.317,-.143),(.443,.247,-.19)]
    for i,point in enumerate(studs[:pick(8,5,2,0)]):
        b("gloss-"+str(i),"crown","sky","box-leaf",point,(.059,.063,.056))
    details=pick(text("Eight leaf buttons cross the clipped sphere.","Acht Blattknöpfe ziehen über die Kugel."),text("Five marks follow the curve.","Fünf Zeichen folgen der Wölbung."),text("Two highlights along the rim.","Zwei Glanzpunkte am Rand."),text("A single round canopy on its foot.","Eine runde Krone auf ihrem Fuß."))
    k.carried()
    k.finish()
    story = text("A clipped boxwood globe on a stubby foot has a little swirl of glossy leaf buttons.","Eine geschorene Buchskugel auf kurzem Fuß trägt einen Wirbel glänzender Blattknöpfe.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
