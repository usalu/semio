"""🌿 A green-headed drake has a cream collar and blue wing flashes."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/mallard-duck",scale,pen={50:.038,100:.027,200:.016,500:.012}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("hull","trunk","shade","plumage",(0,-.015,0),(.138,.072,.062))
    k.egg("tail","tail","ink","plumage","x",[(-.173,.034,.011,.029),(-.147,.025,.024,.044),(-.076,.012,.038,.045)])
    join("neck-1","neck-2",.050,.038,"shade","plumage");join("neck-2","neck-3",.038,.031,"cream","plumage");join("neck-3","head",.037,.041,"grass","plumage")
    k.bead("crown","head","grass","plumage",(.165,.123,0),(.052,.047,.045))
    k.bead("bill","head","sunflower","bill-keratin",(.216,.104,0),(.046,.012,.032))
    for side,sg in [("n",-1),("f",1)]:
        k.bead("eye-"+side,"head","ink","eye-tissue",(.187,.136,sg*.037),(.008,.010,.007))
        k.bead("shield-"+side,"humerus-"+side,"cream","wing-feathers",(.003,-.008,sg*.047),(.105,.040,.023))
        k.bead("speculum-"+side,"forearm-"+side,"sky","wing-feathers",(-.018,-.015,sg*.066),(.058,.024,.012))
        for j in range(pick(4,3,2,1)):
            f=f"p{j+1}-{side}";k.rope(f,f,"ink","wing-feathers",(.010,.004-j*.007,sg*.055),(-.119+j*.010,.008-j*.007,sg*.047),.010,.003)
        for a,b in [("shank","tarsus"),("tarsus","foot")]:join(a+"-"+side,b+"-"+side,.009,.006,"sunflower","scaled-skin")
        f="foot-"+side;x,y,z=k.frame(f)[0]
        k.egg(f,f,"sunflower","scaled-skin","x",[(x-.007,y,.004,.008),(x+.015,y+.001,.005,.021),(x+.046,y+.0023,.004,.028)],cz=z)
    if scale <= 200:
        k.carried()
        k.finish()
    story=text("A green-headed drake has a cream collar and blue wing flashes.","Ein grünköpfiger Erpel trägt hellen Halsring und blaue Flügelspiegel.")
    details=pick(text("Four dark wing quills.","Vier dunkle Schwungfedern."),text("Three dark quills.","Drei dunkle Schwungfedern."),text("Two broad quills.","Zwei breite Schwungfedern."),text("Single flight-feather mark.","Ein Schwungfederzeichen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
