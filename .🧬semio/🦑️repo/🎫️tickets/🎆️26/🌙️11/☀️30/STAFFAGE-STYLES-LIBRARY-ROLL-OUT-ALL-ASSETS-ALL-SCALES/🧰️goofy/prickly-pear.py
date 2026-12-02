"""🌿 A stout cactus stacks flat green paddles, dotted with bright red pears along their tips."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/prickly-pear",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("stump","trunk","shade","opuntia-wood","y",[(0,0,.15,.13),(.23,.015,.14,.12),(.53,-.01,.14,.11),(.75,0,.103,.098)])
    for i,base in [(1,"a1"),(2,"b1"),(3,"c1"),(4,"d1")]:
        s="stem-"+str(i);k.rope(s,s,"grass","opuntia-cladode",k.frame(s)[0],k.frame("pad-"+base)[0],.115,.098)
    pads=["a1","a11","a111","a112","a1121","a2","a21","b1","b11","b111","b112","b1121","c1","c11","c111","c12","c121","c1211","d1","d11","d111","d1111","a12","a121","a211","b12","b121","b2","b21","c2","c21","d12","d121","e1","e11","d13","d131","c22","b22","a22"]
    for s in pads[:pick(40,34,29,22)]:
        f="pad-"+s
        length={2:.48,3:.42,4:.36,5:.24}[len(s)]
        wide=length*pick(.39,.42,.45,.48)
        b(f,f,"grass","opuntia-cladode",(length*.47,0,0),(length*.63,wide,length*.23))
        if scale==50 and s in ("a1","b1","c1","d1","a11","b11","c11","d11"):
            b(f+"-freckle",f,"sunflower","opuntia-cladode",(length*.56,.036,length*.21),(.039,.032,.021))
    for label in ["a111","a112","b111","c111","c121","d111","b121","a121"][:pick(8,8,7,6)]:
        for i in range(1,pick(3,2,1,1)+1):
            f="fruit-"+label+"-"+str(i)
            b(f,f,"cherry","opuntia-fruit",(.052,0,0),(.106,pick(.059,.069,.083,.101),pick(.056,.067,.080,.098)))
    details=pick(text("Freckled paddles and triple red pears.","Gesprenkelte Ohren und rote Dreierfrüchte."),text("Pairs of red pears over thirty-four paddles.","Rote Fruchtpaare über vierunddreißig Ohren."),text("Single fruit and twenty-nine broad pads.","Einzelfrüchte und neunundzwanzig breite Ohren."),text("Six enlarged fruits above twenty-two paddles.","Sechs große Früchte über zweiundzwanzig Ohren."))
    k.carried()
    k.finish()
    story = text("A stout cactus stacks flat green paddles, dotted with bright red pears along their tips.","Ein kräftiger Kaktus stapelt flache grüne Ohren mit leuchtend roten Früchten an den Rändern.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
