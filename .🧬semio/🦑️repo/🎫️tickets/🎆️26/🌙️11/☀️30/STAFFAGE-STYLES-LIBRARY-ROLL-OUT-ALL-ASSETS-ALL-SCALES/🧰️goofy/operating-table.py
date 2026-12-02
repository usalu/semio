"""🎨 Five blue pads float above a stout white lift beside a golden surgical lamp."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/operating-table",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for tag,x in [("front",.42),("rear",-.42)]:
        box("axle-"+tag,"base","ink","powder-coated-steel",x,.083,0,.069,.038,.239)
        for i,z in enumerate([-.188,.188]):k.bead("wheel-"+tag+str(i),"base","ink","rubber-castor",(x,.046,z),(.050,.046,.036))
    box("spine","base","sky","powder-coated-steel",0,.126,0,.52,.056,.127)
    box("pedestal","column","cream","stainless-steel",0,.462,0,.160,.30,.149)
    box("rails","top","ink","stainless-steel",0,.777,0,.974,.039,.266)
    for i,(x,rx) in enumerate([(-.833,.16),(-.493,.173),(-.024,.287),(.457,.182),(.809,.159)]):
        box("pad-"+str(i),"top","sky","pad-foam",x,.849,0,rx,pick(.052,.055,.059,.063),.246)
    k.egg("lamp-foot","stand-base","cream","powder-coated-steel","y",[(0,1.17,.23,.22),(.040,1.17,.27,.25),(.104,1.17,.18,.16)])
    k.rope("pole","stand-column","shade","stainless-steel",(1.17,.09,0),(1.17,1.90,0),.038,.036)
    join("stand-arm","light-head",.050,.042,"sunflower","light-aluminium")
    k.bead("lamp-shell","light-head","sunflower","light-aluminium",(.37,1.69,0),(.248,.104,.235))
    k.bead("lens","light-head","cream","light-lens-glass",(.37,1.624,0),(.205,.047,.194))
    for j,(dx,dz) in enumerate([(.095,0),(-.085,.06),(-.085,-.06)][:pick(3,2,1,0)]):
        k.bead("light-"+str(j),"light-head","sunflower","light-lens-glass",(.37+dx,1.589,dz),(.057,.014,.052))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Five blue pads float above a stout white lift beside a golden surgical lamp.","Fünf blaue Polster ruhen über einem weißen Hub neben goldener Operationsleuchte.")
    details=pick(text("Three inset lights and five pads.","Drei Leuchteneinsätze und fünf Polster."),text("Two lens lights.","Zwei Linseneinsätze."),text("One warm lens mark.","Ein warmer Linsenpunkt."),text("Plain broad lens and thick pads.","Breite glatte Linse und dicke Polster."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
