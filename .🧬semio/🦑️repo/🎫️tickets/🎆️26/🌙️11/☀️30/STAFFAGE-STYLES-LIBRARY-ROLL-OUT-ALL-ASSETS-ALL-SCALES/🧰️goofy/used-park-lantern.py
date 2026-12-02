"""🎨 A tall green standard holds an amber lantern with one cool blue pane and a yellow finial."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-park-lantern",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    k.egg("plinth","foundation","shade","concrete-weathered","y",[(.001,0,.235,.235),(.095,0,.236,.236)],exponent=5)
    k.egg("base","column","grass","cast-aluminium-painted","y",[(.096,0,.164,.164),(.143,0,.172,.172),(.21,0,.129,.129),(.58,0,.103,.103),(.763,0,.078,.078)])
    k.egg("shaft","column","grass","aluminium-6060-painted","y",[(.67,0,.079,.079),(1.05,0,.063,.063),(3.41,0,.048,.048),(3.66,0,.077,.077)])
    box("access","door","shade","cast-aluminium-painted",-.103,.435,0,.009,.105,.055)
    k.egg("lower-cup","lantern","grass","cast-aluminium-painted","y",[(3.657,0,.068,.068),(3.701,0,.098,.098),(3.81,0,.13,.13)])
    k.egg("old-glass","lantern","sunflower","polycarbonate-yellowed","y",[(3.795,0,.126,.126),(4.20,0,.197,.197),(4.281,0,.209,.209)],exponent=3.1)
    k.bead("new-pane","lantern","sky","polycarbonate-new",(.015,4.049,.158),(.106,.195,.027))
    for j in range(pick(6,6,5,4)):
        a=tau*j/pick(6,6,5,4)
        k.rope("rib-"+str(j),"lantern","grass","cast-aluminium-painted",(.123*cos(a),3.798,.123*sin(a)),(.21*cos(a),4.278,.21*sin(a)),.012,.013)
    k.egg("hood","lantern","grass","cast-aluminium-painted","y",[(4.267,0,.235,.235),(4.308,0,.244,.244),(4.351,0,.203,.203),(4.465,0,.119,.119),(4.53,0,.048,.048)])
    k.bead("finial","lantern","sunflower","aluminium-bare-oxidised",(0,4.57,0),(.049,.070,.049))
    for j,y in enumerate([1.13,1.30,1.38][:pick(3,2,1,0)]):k.bead("sticker-"+str(j),"column","cream","sticker-paper",(.06,y,.003),(.005,.032,.021))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A tall green standard holds an amber lantern with one cool blue pane and a yellow finial.","Ein hoher grüner Mast trägt eine bernsteingelbe Laterne mit einer blauen Ersatzscheibe und goldener Spitze.")
    details=pick(text("Six ribs, a blue replacement and three stickers.","Sechs Rippen, eine blaue Ersatzscheibe und drei Aufkleber."),text("Six ribs and two stickers.","Sechs Rippen und zwei Aufkleber."),text("Five ribs and one sticker.","Fünf Rippen und ein Aufkleber."),text("Four green ribs beneath the roof.","Vier grüne Rippen unter der Haube."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
