"""🌿 The gull balances folded blue wings and a yellow hooked bill on pink legs."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/herring-gull",scale,pen={50:.034,100:.025,200:.016,500:.012}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("breast","trunk","cream","plumage",(.026,-.008,0),(.137,.063,.050))
    join("neck-1","neck-2",.047,.037,"cream","plumage");join("neck-2","head",.036,.031,"cream","plumage")
    k.bead("skull","head","cream","plumage",(.196,.081,0),(.052,.049,.040))
    k.egg("bill","head","sunflower","bill-keratin","x",[(.226,.074,.021,.020),(.260,.073,.018,.017),(.286,.066,.015,.013),(.302,.058,.006,.007)])
    k.egg("tail","tail","cream","plumage","x",[(-.304,.008,.007,.034),(-.239,.017,.013,.043),(-.065,.016,.028,.036)])
    for side,sg in [("n",-1),("f",1)]:
        k.bead("eye-"+side,"head","ink","eye-tissue",(.216,.091,sg*.033),(.008,.010,.008))
        k.bead("wing-"+side,"humerus-"+side,"sky","wing-feathers",(.005,.010,sg*.037),(.123,.041,.018))
        for j in range(pick(5,4,3,2)):
            f="p"+str(8-j)+"-"+side
            k.rope("primary-"+side+str(j),f,"ink","wing-feathers",(-.018,.021-j*.009,sg*.048),(-.274+j*.021,.014-j*.008,sg*.048),.013,.0035)
        for a,z in [("shank","tarsus"),("tarsus","foot")]:join(a+"-"+side,z+"-"+side,.008,.006,"cherry","scaled-skin")
        f="foot-"+side;x,y,z=k.frame(f)[0]
        k.bead(f,f,"cherry","scaled-skin",(x+.017,y,z),(.031,.0055,.018))
    if scale <= 200:
        k.carried()
        k.finish()
    story=text("The gull balances folded blue wings and a yellow hooked bill on pink legs.","Die Möwe balanciert gefaltete blaue Flügel und einen gelben Hakenschnabel auf rosa Beinen.")
    details=pick(text("Five dark primary tips.","Fünf dunkle Handschwingenspitzen."),text("Four primary tips.","Vier Handschwingenspitzen."),text("Three bold feathers.","Drei kräftige Federn."),text("Two dark flight feathers.","Zwei dunkle Schwungfedern."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
