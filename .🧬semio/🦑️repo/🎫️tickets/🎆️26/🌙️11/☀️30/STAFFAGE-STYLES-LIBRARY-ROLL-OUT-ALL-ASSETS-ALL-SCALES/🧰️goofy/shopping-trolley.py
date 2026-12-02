"""🎨 A wire basket tapers towards its nose beneath a cherry push handle on four black castors."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/shopping-trolley",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for s in ["rear-l","rear-r","front-l","front-r"]:
        f="wheel-"+s;x,y,z=k.frame(f)[0]
        k.bead(f,f,"ink","pu-tyre",(x,.062,z),(.062,.062,.025))
        k.rope("fork-"+s,"castor-"+s,"shade","zinc-tube",(x,.062,z),(x+.034,.164,z),.015,.014)
    for j,d in enumerate([-1,1]):
        k.rope("runner-"+str(j),"chassis","sky","zinc-tube",(-.311,.171,d*.25),(.415,.171,d*.188),.019,.018)
        k.rope("handle-post-"+str(j),"chassis","sky","zinc-tube",(-.308,.179,d*.247),(-.507,.979,d*.258),.018,.017)
        k.rope("rim-"+str(j),"basket","sky","zinc-wire",(-.395,.878,d*.255),(.506,.789,d*.185),.014,.014)
        k.rope("lower-"+str(j),"basket","sky","zinc-wire",(-.352,.533,d*.212),(.439,.461,d*.150),.013,.013)
        n=pick(12,9,6,4)
        for h in range(n):
            t=h/(n-1)
            k.rope("wire-"+str(j)+"-"+str(h),"basket","shade","zinc-wire",(-.352+.791*t,.533-.072*t,d*(.212-.062*t)),(-.395+.901*t,.878-.089*t,d*(.255-.07*t)),.006,.006)
        k.rope("side-cross-"+str(j),"basket","sky","zinc-wire",(-.374,.694,d*.234),(.472,.625,d*.166),.007,.007)
    for i,(x,y,z) in enumerate([(.506,.789,.185),(.439,.461,.150),(-.394,.877,.250),(-.350,.533,.209)]):
        f="gate" if i>1 else "basket"
        k.rope("end-"+str(i),f,"sky","zinc-wire",(x,y,-z),(x,y,z),.013,.013)
    for j,d in enumerate([-1,1]):
        k.rope("support-"+str(j),"chassis","sky","zinc-tube",(.280,.174,d*.193),(.080,.495,d*.192),.016,.016)
    box("floor","basket","shade","zinc-wire",.042,.500,0,.387,.014,.153)
    k.rope("handle","handle","cherry","pp-grip",(-.507,.980,-.259),(-.507,.980,.259),.019,.019)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A wire basket tapers towards its nose beneath a cherry push handle on four black castors.","Ein Drahtkorb verjüngt sich nach vorn unter einem roten Schiebegriff auf vier schwarzen Rollen.")
    details=pick(text("Twelve verticals on each flank.","Zwölf Stäbe je Flanke."),text("Nine basket wires.","Neun Korbstäbe."),text("Six basket wires.","Sechs Korbstäbe."),text("Four bold basket wires.","Vier kräftige Korbstäbe."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
