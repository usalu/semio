"""🌿 Pointed green swords with yellow hems rise from a short blue pot."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/snake-plant",scale,pen={50:.075,100:.05,200:.026,500:.019}[scale])
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("pot","pot","sky","glazed-stoneware","y",[(0,0,.088,.09),(.026,0,.098,.097),(.182,0,.115,.111),(.215,0,.119,.115)])
    k.bead("soil","pot","shade","potting-compost",(0,.213,0),(.108,.017,.106))
    for j,length in [(1,.66),(2,.51),(5,.57),(6,.44),(9,.48),(3,.54),(7,.39),(8,.42),(4,.41),(10,.35)][:pick(10,9,7,5)]:
        f=f"leaf-{j:02d}"
        loft(f,f,"grass","sansevieria-leaf",[(-.022,0,.013,.024),(.25*length,.002,.033,.015),(.62*length,.008,.042,.016),(.88*length,.012,.024,.011),(length,.014,.003,.003)])
        if j in [1,2,5,6,9][:pick(5,3,2,0)]:
            b(f+"-hem",f,"sunflower","sansevieria-leaf",(.50*length,.029,.009),(.32*length,.007,.008))
    details=pick(text("Ten swords with yellow hems.","Zehn Schwerter mit gelben Säumen."),text("Nine sword blades.","Neun Schwertblätter."),text("Seven broad sword blades.","Sieben breite Schwertblätter."),text("Five solid blades remain visible.","Fünf massive Blätter bleiben sichtbar."))
    if scale != 500:
        k.carried()
        k.finish()
    story = text("Pointed green swords with yellow hems rise from a short blue pot.","Grüne Schwerter mit gelben Säumen ragen aus einem kurzen blauen Topf.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
