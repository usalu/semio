"""🌿 Four scalloped vines crowd a wired trellis, with dark pink grape bunches hanging below."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/grapevine-row",scale)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    for s in ("post-l","post-r"):
        loft(s,s,"sunflower","pine-post",[(0,0,.068,.064),(1.71,0,.063,.061),(1.81,0,.045,.045)],exponent=4)
    for i,y in enumerate((0,.48,.86)[:pick(3,3,2,2)]):
        k.own_rope("wire-"+str(i),"wires","shade","trellis-wire",(0,y,0),(3.90,y,0),.014)
    for i,x in [(1,-1.5),(2,-.5),(3,.5),(4,1.5)]:
        s=str(i)
        loft("vine-"+s,"trunk-"+s,"shade","vine-wood",[(0,0,.056,.055),(.28,.019,.045,.044),(.54,-.024,.049,.043),(.85,0,.038,.039)])
        h("cordon-"+s,"cordon-"+s,"shade","vine-wood",.03,.96,.042)
        f="canopy-"+s
        b("foliage-"+s,f,"grass","vine-leaf",(.49,0,0),(.43,.48,.24))
        for j,(u,v,w) in enumerate([(.56,.30,.055),(.40,-.33,-.065),(.26,.26,-.07),(.70,-.19,.06)][:pick(4,3,2,1)]):
            b("leaf-"+s+"-"+str(j),f,"grass","vine-leaf",(u,v,w),(.23,.24,.14))
        for letter in ("a","b"):
            g="bunch-"+s+letter
            b(g,g,"cherry","grape-berry",(.12,0,0),(.21,.125,.11))
            if scale<=200:
                b(g+"-tip",g,"cherry","grape-berry",(.27,.012,.02),(.088,.084,.085))
            if scale<=100:
                b(g+"-berry",g,"cherry","grape-berry",(.11,.078,.034),(.076,.071,.074))
    details=pick(text("Four leaf scallops and individual berries per vine.","Vier Blattsäume und einzelne Beeren je Rebe."),text("Triple leaves and two visible berry lobes.","Drei Blattsäume und zwei sichtbare Beerenlappen."),text("Double leaves over tapered grapes.","Doppelte Blätter über spitzen Trauben."),text("One big leaf and two bunches per vine.","Ein großes Blatt und zwei Trauben pro Rebe."))
    k.carried()
    k.finish()
    story = text("Four scalloped vines crowd a wired trellis, with dark pink grape bunches hanging below.","Vier gewellte Reben drängen sich an ein Drahtspalier; darunter hängen dunkelrosa Trauben.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
