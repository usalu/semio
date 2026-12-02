"""🌿 Upright rosemary wands carry small blue flowers between blunt green needle pairs."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/rosemary-bush",scale,pen={50:.11,100:.075,200:.045,500:.025}[scale])
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("stool","root-crown","shade","rosemary-bark","y",[(0,0,.104,.094),(.047,.004,.094,.084),(.118,0,.061,.057)])
    for tag in ["c","1","3","5","7","2","4","6","8"][:pick(9,9,7,5)]:
        s="stem-"+tag;f="shoot-"+tag
        x,y,z=k.frame(s)[0]
        k.rope(s,s,"shade","rosemary-bark",(x,.035,z),k.frame(f)[0],.028,.02)
        loft(f,f,"grass","rosemary-leaf",[(0,0,.045,.045),(.22,.015,.076,.073),(.46,.018,.081,.078),(.68,.012,.062,.060),(.78,0,.022,.023)])
        for j,(u,v,w) in enumerate([(.24,.056,.046),(.48,-.064,-.027),(.59,.051,-.039),(.38,-.035,.059)][:pick(4,3,2,1)]):
            b(f+"-needle-"+str(j),f,"grass","rosemary-leaf",(u,v,w),(.134,.065,.063))
        for j,(u,v,w) in enumerate([(.68,.057,.032),(.53,-.061,.05)][:pick(2,2,1,1)]):
            b(f+"-flower-"+str(j),f,"sky","rosemary-flower",(u,v,w),(pick(.049,.057,.068,.078),.050,.051))
    for tag,d in (("3",1),("7",-1)):
        f="shoot-"+tag
        x,y,z=k.frame(f)[0]
        tip=(x*.66+.025*d,pick(.83,.82,.80,.78),d*pick(.39,.39,.39,.40))
        k.rope(f+"-arching-spray",f,"grass","rosemary-leaf",(x,y,z),tip,pick(.04,.045,.055,.066),.024)
        k.bead(f+"-lateral-tip",f,"sky","rosemary-flower",tip,(.038,.047,.034))
    details=pick(text("Four needle pads and two tiny blue flowers per shoot.","Vier Nadelpolster und zwei kleine blaue Blüten pro Trieb."),text("Triple needles and two blue flowers.","Dreifache Nadeln und zwei blaue Blüten."),text("Seven paired needle shoots with blue tips.","Sieben doppelte Nadeltriebe mit blauen Spitzen."),text("Five upright wands with blue tips.","Fünf aufrechte Zweige mit blauen Spitzen."))
    k.carried()
    k.finish()
    story = text("Upright rosemary wands carry small blue flowers between blunt green needle pairs.","Aufrechte Rosmarinzweige tragen kleine blaue Blüten zwischen stumpfen grünen Nadelpaaren.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
