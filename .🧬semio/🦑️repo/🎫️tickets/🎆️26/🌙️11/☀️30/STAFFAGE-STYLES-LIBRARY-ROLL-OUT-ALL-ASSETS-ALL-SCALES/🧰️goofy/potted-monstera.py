"""🌿 Split green paddles spread from a climbing monstera tied to a coir pole in a glazed blue pot."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/potted-monstera",scale,pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("pot","pot","sky","glazed-stoneware","y",[(0,0,.136,.132),(.027,0,.142,.137),(.263,0,.187,.182),(.30,0,.19,.185)])
    k.egg("rim","pot","sky","glazed-stoneware","y",[(.263,0,.19,.184),(.279,0,.202,.198),(.311,0,.20,.195)])
    k.bead("soil","pot","shade","potting-compost",(0,.302,0),(.185,.015,.181))
    h("coir","moss-pole","sunflower","coir",.32,1.35,.033)
    h("lower","stem-1","grass","monstera-stem",.33,.81,.025)
    h("upper","stem-2","grass","monstera-stem",0,.57,.022)
    for i,length in [(1,.52),(2,.56),(4,.52),(7,.38),(9,.24),(5,.48),(3,.55),(6,.44),(8,.32)][:pick(9,8,7,5)]:
        n=str(i).zfill(2);p="petiole-"+n;f="blade-"+n
        x,y,z=k.frame(p)[0]
        k.rope(p,p,"grass","monstera-stem",(x,y,z),k.frame(f)[0],.021,.018)
        loft(f+"-rib",f,"grass","monstera-leaf",[(0,0,.019,.027),(.30*length,.017,.041,.066),(.63*length,.02,.042,.083),(length,0,.014,.028)])
        for j,(u,v,w) in enumerate([(.23,.015,.087),(.40,.017,-.103),(.54,.020,.10),(.69,.017,-.073),(.78,.02,.061)][:pick(5,4,3,2)]):
            b(f+"-wing-"+str(j),f,"grass","monstera-leaf",(u*length,v,w*length/.50),(.23*length,.032,.24*length))
    details=pick(text("Five alternating half-blades create the leaf slits.","Fünf wechselnde Blatthälften bilden die Schlitze."),text("Four separate blade wings.","Vier getrennte Blattflügel."),text("Triple winged leaves on the coir pole.","Dreifach geflügelte Blätter am Kokosstab."),text("Five leaves with paired wings over a blue pot.","Fünf Blätter mit Flügelpaaren über blauem Topf."))
    if scale != 500:
        k.carried()
        k.finish()
    story = text("Split green paddles spread from a climbing monstera tied to a coir pole in a glazed blue pot.","Geschlitzte grüne Blätter fächern sich an einem Kokosstab über einem blau glasierten Topf auf.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
