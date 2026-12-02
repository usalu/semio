"""🌿 Three spreading stems carry overlapping crimson parasols with divided tips."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/japanese-maple",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    loft("shared-foot","root-plate","shade","maple-bark",[(0,0,.24,.20),(.09,0,.19,.16),(.27,0,.12,.12)])
    join("stem-c","stem-c-top",.13,.084,"maple-bark")
    join("stem-w","t2w",.122,.079,"maple-bark")
    join("stem-e","t2e",.117,.076,"maple-bark")
    join("stem-c-top","fol-top",.082,.041,"maple-bark-young")
    for s,width,depth in [("t1w",1.24,2.38),("t1e",1.29,2.41),("t2w",1.08,1.96),("t2e",1.15,2.03),("t3w",1.05,1.51),("t3e",1.01,1.46)]:
        f="fol-"+s;join(s,f,.079,.049,"maple-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(s+"-shade",f,"cherry","maple-leaf-shade",(x,y+.16,z),(width,.48,depth))
        for j,(dx,dy,dz) in enumerate([(.38,.28,.21),(-.39,.31,-.27),(.17,.18,-.56),(-.18,.24,.57)][:pick(4,3,2,1)]):
            k.bead(s+"-point-"+str(j),f,"sunflower" if j==3 else "cherry","maple-leaf-sun",(x+dx*width,y+dy,z+dz*depth),(.66*width,.33,.51*depth))
    for f,span,thick in [("fol-core-low",1.53,.61),("fol-core-up",1.29,.49),("fol-top",.85,.54)]:
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"cherry","maple-leaf-sun",(x,y+.07,z),(span,thick,span*.92))
    details=pick(text("Four crimson and gold lobes per parasol.","Vier karminrote und goldene Lappen pro Schirm."),text("Triple overlapping points.","Dreifach überlappende Spitzen."),text("Twin leaf points.","Doppelte Blattspitzen."),text("One raised lobe over each wide parasol.","Ein erhöhter Lappen auf jedem breiten Schirm."))
    k.carried()
    k.finish()
    story = text("Three spreading stems carry overlapping crimson parasols with divided tips.","Drei ausladende Stämme tragen überlappende karminrote Schirme mit geteilten Spitzen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
