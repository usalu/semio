"""🌿 A clipped strip of glossy privet has a flat top and eight softly bulging sides."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/privet-hedge",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("mulch","root-plate","shade","bark-mulch","y",[(0,0,1.98,.28),(.04,0,1.97,.28),(.067,0,1.87,.22)],exponent=5)
    for i,peak in enumerate([1.76,1.78,1.80,1.77,1.80,1.79,1.78,1.76],1):
        s="stem-"+str(i); f="block-"+str(i)
        loft(s,s,"shade","privet-bark",[(0,0,.052,.049),(.20,0,.041,.039)])
        loft(f,f,"grass","privet-leaf",[(-.13,0,.202,.24),(-.065,0,.276,.336),(.21,0,.289,.36),(peak-.24,.012,.287,.355),(peak-.047,0,.268,.335),(peak,0,.22,.28)],exponent=pick(3.1,3.4,3.7,4.0))
        for j,(u,v,w) in enumerate([(.50,.11,.31),(1.15,-.065,.32),(1.57,.14,-.27),(.84,-.095,-.31)][:pick(4,3,2,0)]):
            b("gloss-"+str(i)+"-"+str(j),f,"sky" if j==2 else "grass","privet-leaf",(u,v,w),(.105,.115,.066))
    details=pick(text("Four oval leaf marks on each clipped face.","Vier ovale Blattzeichen auf jeder Schnittfläche."),text("Three gloss marks per section.","Drei Glanzzeichen pro Abschnitt."),text("Two raised leaves on every block.","Zwei erhöhte Blätter je Block."),text("A low mulch strip and eight clean blocks.","Ein Mulchstreifen unter acht klaren Blöcken."))
    k.carried()
    k.finish()
    story = text("A clipped strip of glossy privet has a flat top and eight softly bulging sides.","Ein geschorener Ligusterstreifen hat eine flache Oberkante und acht sanft gewölbte Seiten.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
