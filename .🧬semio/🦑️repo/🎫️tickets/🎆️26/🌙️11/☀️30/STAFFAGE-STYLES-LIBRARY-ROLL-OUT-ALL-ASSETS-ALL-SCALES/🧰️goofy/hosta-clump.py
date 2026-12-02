"""🌿 A low hosta fans spoon-shaped leaves from one tight knot, each with a soft raised rib."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/hosta-clump",scale,pen={50:.12,100:.08,200:.06,500:.04}[scale])
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("knot","root-plate","grass","hosta-petiole",(0,.032,0),(.066,.032,.063))
    for i,length in [(1,.31),(5,.29),(9,.29),(12,.31),(16,.31),(20,.29),(22,.28),(25,.28),(2,.29),(6,.30),(14,.31),(18,.30),(23,.28),(3,.29),(8,.30),(11,.31),(15,.31),(19,.31),(21,.29),(4,.28),(7,.28),(10,.29),(13,.30),(17,.30),(24,.28)][:pick(25,19,13,8)]:
        n=str(i).zfill(2); p="petiole-"+n; f="blade-"+n
        join(p,f,.014,.017,"hosta-petiole")
        loft("spoon-"+n,f,"grass","hosta-blade",[(-.012,0,.012,.017),(.11*length,.004,.014,.047),(.39*length,.011,.033,.103),(.61*length,.023,.042,pick(.120,.125,.133,.140)),(.84*length,.034,.029,.083),(length,.049,.008,.015)])
        if scale<=100 and i%2:
            k.own_rope("rib-"+n,f,"sky","hosta-blade",(.036,.030,0),(.78*length,.061,0),.010)
    details=pick(text("Twenty-five leaf spoons and alternating blue ribs.","Fünfundzwanzig Blattlöffel mit wechselnden blauen Rippen."),text("Nineteen spoons in an open fan.","Neunzehn Löffel in einem offenen Fächer."),text("Thirteen broadened blades.","Dreizehn verbreiterte Spreiten."),text("Eight large leaves describe the body.","Acht große Blätter beschreiben den Körper."))
    if scale != 500:
        k.carried()
        k.finish()
    story = text("A low hosta fans spoon-shaped leaves from one tight knot, each with a soft raised rib.","Eine niedrige Funkie fächert löffelförmige Blätter mit weicher Mittelrippe aus einem dichten Knoten.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
