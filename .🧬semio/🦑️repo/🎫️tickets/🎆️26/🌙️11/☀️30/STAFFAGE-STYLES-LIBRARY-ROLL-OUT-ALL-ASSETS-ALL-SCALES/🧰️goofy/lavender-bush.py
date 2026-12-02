"""🌿 A cushion of five grey-green tufts carries a splay of beaded blue flower spikes."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/lavender-bush",scale,pen={50:.12,100:.08,200:.06,500:.04}[scale])
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("foot","root-crown","shade","lavender-bark",(0,.027,0),(.098,.027,.093))
    for name,x,z in [("front",.18,0),("back",-.18,0),("left",0,.17),("right",0,-.17),("centre",0,0)]:
        s="stem-"+name; c="cushion-"+name; f="spikes-"+name
        sx,sy,sz=k.frame(s)[0]
        k.rope(s+"-wood",s,"shade","lavender-bark",(sx,.03,sz),k.frame(c)[0],.024,.021)
        k.bead("cushion-"+name,c,"grass","lavender-leaf",(x,.197,z),(.207,.141,.196))
        fx,fy,fz=k.frame(f)[0]
        for j,(dx,dz,dy) in enumerate([(0,.005,.217),(.089,-.038,.174),(-.071,.058,.187),(.022,.082,.165)][:pick(4,3,2,1)]):
            top=(fx+dx,fy+dy,fz+dz)
            k.rope(name+"-wand-"+str(j),f,"grass","lavender-leaf",(fx,fy-.064,fz),top,.012)
            k.bead(name+"-head-"+str(j),f,"sky","lavender-flower",(top[0],top[1]-.014,top[2]),(.032,.069,.031))
            if scale<=100:
                k.bead(name+"-bead-"+str(j),f,"sky","lavender-flower",(top[0],top[1]-.050,top[2]),(.039,.032,.039))
    details=pick(text("Four beaded spikes from each cushion.","Vier perlige Ähren aus jedem Polster."),text("Triple blue flower wands.","Drei blaue Blütenstäbe."),text("Twin flowering spikes.","Doppelte Blütenähren."),text("One tall blue spike over each cushion.","Eine hohe blaue Ähre über jedem Polster."))
    if scale != 500:
        k.carried()
        k.finish()
    story = text("A cushion of five grey-green tufts carries a splay of beaded blue flower spikes.","Ein Polster aus fünf graugrünen Büscheln trägt gespreizte blaue Blütenähren.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
