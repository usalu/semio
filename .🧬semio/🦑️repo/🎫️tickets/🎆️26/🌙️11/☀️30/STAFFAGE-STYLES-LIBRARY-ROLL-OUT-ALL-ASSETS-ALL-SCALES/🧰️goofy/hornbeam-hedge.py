"""🌿 Six clipped cushions share a straight hedge line, with turned corners and a few leaf ears."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/hornbeam-hedge",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for i,peak in enumerate([1.45,1.48,1.51,1.48,1.50,1.46],1):
        s="stem-"+str(i); f="block-"+str(i)
        loft(s,s,"shade","hornbeam-bark",[(0,0,.063,.062),(.10,0,.053,.051),(.36,0,.045,.045)])
        loft(f,f,"grass","hornbeam-leaf",[(-.21,0,.19,.16),(-.09,0,.32,.27),(.16,0,.345,.33),(peak-.28,0,.345,.33),(peak-.05,.01,.32,.31),(peak,.015,.25,.25)],exponent=pick(3.2,3.4,3.8,4))
        for j,(u,v,w) in enumerate([(.82,.22,.21),(1.25,-.19,-.20),(.44,-.21,.23),(.99,.16,-.22)][:pick(4,3,1,0)]):
            b("ear-"+str(i)+"-"+str(j),f,"sky" if j==2 else "grass","hornbeam-leaf",(u,v,w),(.18,.15,.13))
    details=pick(text("Four leaf ears and a rolled top edge on each block.","Vier Blattöhrchen und eine gerundete Oberkante pro Block."),text("Triple ears along the hedge.","Drei Öhrchen je Heckenabschnitt."),text("One raised leaf ear per section.","Ein erhöhtes Blatt pro Abschnitt."),text("Six pillowed clipped blocks.","Sechs geschorene Polsterblöcke."))
    k.carried()
    k.finish()
    story = text("Six clipped cushions share a straight hedge line, with turned corners and a few leaf ears.","Sechs geschorene Polster bilden eine gerade Hecke mit gerundeten Kanten und einigen Blattöhrchen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
