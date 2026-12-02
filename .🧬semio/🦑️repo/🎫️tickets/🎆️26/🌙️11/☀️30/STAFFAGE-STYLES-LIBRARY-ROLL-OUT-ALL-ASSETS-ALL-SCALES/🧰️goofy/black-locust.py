"""🎨 A kinked bole carries airy leaf pillows with pale hanging strings of blossom."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/black-locust", scale, pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("roots","root-plate","shade","locust-bark",[(0,0,.61,.52),(.18,.02,.47,.42),(.49,0,.34,.33)])
    for name,length,a,z in [("trunk",4.55,.37,.31),("ld1",4.5,.31,.23),("ld2",4.2,.24,.17),("ld3",3.8,.18,.09)]:
        loft(name,name,"shade","locust-bark",[(0,0,a,a),(.38*length,.06,a*.92,a*.84),(length,0,z,z)])
    for i,first,second,spread in [(1,3.62,2.54,2.13),(2,2.60,1.82,1.85),(3,2.48,1.74,2.02),(4,2.72,1.90,1.94),(5,2.69,1.88,2.15),(6,2.62,1.83,1.90),(7,2.60,1.82,1.96),(8,2.48,1.74,1.80),(9,2.33,1.63,1.72),(10,1.96,1.37,1.72),(11,1.74,1.22,1.54)]:
        s="l"+str(i)
        k.rope(s+"-elbow",s+"-a","shade","locust-bark-young",k.frame(s+"-a")[0],k.frame(s+"-b")[0],.17,.134)
        k.rope(s+"-hand",s+"-b","shade","locust-bark-young",k.frame(s+"-b")[0],k.frame("fol-"+s)[0],.136,.101)
        f="fol-"+s
        b(s+"-pillow",f,"grass","locust-leaf-sun",(.47,0,0),(pick(1.34,1.42,1.49,1.55),spread,spread*.94))
        if scale<=200:
            b(s+"-leaflet",f,"grass","locust-leaf-sun",(.67,spread*.49,spread*.25),(1.02,spread*.69,spread*.65))
        if scale<=100:
            b(s+"-shade",f,"sky","locust-leaf-shade",(.31,-spread*.48,-spread*.20),(.85,spread*.67,spread*.63))
        if 2<=i<=9:
            r="raceme-"+s
            b(r,r,"cream","locust-flower",(-.21,0,0),(.62,.27,.25))
            if scale==50:
                b(r+"-drop",r,"cream","locust-flower",(-.69,.035,.01),(.27,.16,.17))
    b("terminal-sprig","fol-top","grass","locust-leaf-sun",(.62,0,0),(1.50,1.52,1.40))
    details=pick(text("Paired hanging flowers and three-part leaf pillows.","Doppelte Blütentrauben und dreiteilige Laubkissen."),text("Cream drops beneath split leaf pillows.","Helle Tropfen unter geteilten Laubkissen."),text("Two-lobed foliage and hanging racemes.","Zweilappiges Laub und hängende Blütentrauben."),text("Single pillows carry broad flower drops.","Einfache Kissen tragen breite Blütentropfen."))
    k.carried()
    k.finish()
    story = text("A kinked bole carries airy leaf pillows with pale hanging strings of blossom.","Ein geknickter Stamm trägt luftige Laubkissen mit hellen hängenden Blütenschnüren.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
