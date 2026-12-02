"""🌿 A wide candelabra of horse-chestnut leaves carries upright cream flower candles."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/horse-chestnut",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.bead("collar","root-plate","shade","chestnut-bark",(0,.14,0),(.78,.14,.68))
    for name,length,base,end in [("root-plate",.45,.64,.54),("trunk",2.95,.56,.47),("s1",4.1,.48,.37),("s2",4.5,.38,.28),("s3",4.5,.29,.19),("leader",5.5,.20,.07)]:
        loft(name,name,"shade","chestnut-bark",[(.012,0,base,base),(length*.5,.02,base*.89,base*.9),(length,0,end,end)])
    for tier,number,leaf in [(1,4,2.01),(2,4,2.22),(3,5,2.10),(4,4,1.96),(5,3,1.73)]:
        for i in range(1,number+1):
            s="t"+str(tier)+"-"+str(i)
            f="flowers-"+s+("-b" if tier<=3 else "")
            if tier<=3:
                join(s,s+"-b",.26,.19,"chestnut-bark-young")
                join(s+"-b",f,.195,.112,"chestnut-bark-young")
            else:
                join(s,f,.19,.09,"chestnut-bark-young")
            x,y,z=k.frame(f)[0]
            k.bead(s+"-palm",f,"grass","chestnut-leaf-sun",(x,y-.22,z),(leaf,leaf*.81,leaf*.98))
            for j,(dx,dy,dz) in enumerate([(.53,.04,.16),(-.39,.12,.34),(.11,-.23,-.47)][:pick(3,2,1,0)]):
                k.bead(s+"-finger-"+str(j),f,"sky" if j==2 else "grass","chestnut-leaf-sun",(x+dx*leaf,y+dy*leaf,z+dz*leaf),(.66*leaf,.61*leaf,.63*leaf))
            k.bead(s+"-candle",f,"cream","chestnut-candle",(x,y+leaf*.81,z),(.39,.70,.38))
            if scale==50:
                k.bead(s+"-wick",f,"sunflower","chestnut-candle",(x+.04,y+leaf*.81+.56,z),(.21,.29,.22))
    b("terminal-leaves","leader","grass","chestnut-leaf-sun",(5.98,0,0),(1.54,1.82,1.71))
    details=pick(text("Cream upright candles with yellow wicks over fingered leaves.","Cremefarbene Kerzen mit gelben Spitzen über gefingerten Blättern."),text("Two side leaflets per candle.","Zwei Fiedern je Blütenkerze."),text("Paired leaf lobes under each candle.","Doppelte Laublappen unter jeder Kerze."),text("Simple leaf cups carry upright candles.","Einfache Laubschalen tragen aufrechte Kerzen."))
    k.carried()
    k.finish()
    story = text("A wide candelabra of horse-chestnut leaves carries upright cream flower candles.","Ein breiter Leuchter aus Kastanienlaub trägt aufrechte cremefarbene Blütenkerzen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
