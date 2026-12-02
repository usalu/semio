"""🎨 A cherry kettle on a three-legged cart closes beneath a gold wooden grip."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/charcoal-grill",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.egg("bowl","bowl","cherry","enamel-steel","y",[(.473,0,.068,.068),(.510,0,.142,.142),(.593,0,.224,.224),(.683,0,.274,.274),(.729,0,.284,.284)])
    k.egg("lid","lid","shade","enamel-steel","y",[(.730,0,.284,.284),(.780,0,.277,.277),(.873,0,.229,.229),(.943,0,.128,.128),(.957,0,.058,.058)])
    for j,x in enumerate([-.073,.073]):k.rope("handle-post-"+str(j),"lid","cream","chrome-steel",(x,.943,0),(x,1.008,0),.010,.010)
    k.rope("handle","lid","sunflower","wood-handle",(-.078,1.008,0),(.078,1.008,0),.024,.024)
    for j,(x,z) in enumerate([(-.145,-.263),(-.145,.263),(.261,0)]):
        k.rope("leg-"+str(j),"bowl","sky","alu-cast",(x,.076 if j<2 else .021,z),(x*.54,.539,z*.53),.020,.018)
        if j<2:k.bead("wheel-"+str(j),"wheels","ink","steel-black",(x,.077,z*1.065),(.075,.077,.023))
        else:box("foot","bowl","ink","steel-black",x,.010,z,.027,.010,.026)
    for j,z in enumerate([-.306,.306]):k.rope("side-grip-"+str(j),"bowl","sunflower","wood-handle",(-.072,.695,z),(.072,.695,z),.014,.014)
    k.bead("damper","ash-damper","cream","alu-cast",(0,.467,0),(.083,.012,.083))
    n=pick(8,6,4,3)
    for i in range(n):
        z=-.230+.460*i/(n-1);w=(.268**2-z**2)**.5
        k.rope("bar-"+str(i),"grate","cream","chrome-steel",(-w,.701,z),(w,.701,z),.005,.005)
    k.bead("charcoal","charcoal","ink","charcoal",(0,.606,0),(.172,.028,.169))
    k.bead("vent","lid-vent","sky","alu-cast",(-.116,.942,0),(.051,.012,.045))
    if scale<=500:
        k.carried()
        for part in ([] if scale>500 else ["charcoal"]+["bar-"+str(i) for i in range(n)]):
            k.near[part].update(e=-.50,f=-.50,p=-.50)
        k.finish()
    story=text("A cherry kettle on a three-legged cart closes beneath a gold wooden grip.","Ein roter Kugelgrill auf drei Beinen schließt unter einem goldenen Holzgriff.")
    details=pick(text("Eight grate bars.","Acht Roststäbe."),text("Six grate bars.","Sechs Roststäbe."),text("Four grate bars.","Vier Roststäbe."),text("Three bold grate bars.","Drei kräftige Roststäbe."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
