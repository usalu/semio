"""🌿 A blue pigeon has a green neck bib, dark wing bars and bright red feet."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/pigeon",scale,pen={50:.032,100:.021,200:.014,500:.010}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("breast","trunk","sky","plumage",(.008,.002,0),(.093,.053,.041))
    k.bead("bib","neck-1","grass","plumage",(.067,.054,0),(.040,.052,.034))
    k.bead("head","head","sky","plumage",(.094,.108,0),(.039,.035,.032))
    k.rope("bill","jaw","ink","beak-keratin",(.111,.104,0),(.150,.093,0),.014,.004)
    k.bead("cere","jaw","cream","cere-wax",(.129,.106,0),(.012,.008,.010))
    k.egg("fan","tail","ink","remex","x",[(-.165,-.044,.006,.029),(-.121,-.035,.010,.032),(-.065,-.026,.020,.023)])
    for side,sg in [("n",-1),("f",1)]:
        k.bead("eye-"+side,"head","sunflower","eye-tissue",(.108,.113,sg*.028),(.009,.009,.006))
        k.bead("pupil-"+side,"head","ink","eye-tissue",(.110,.114,sg*.032),(.004,.005,.004))
        k.bead("wing-"+side,"humerus-"+side,"sky","plumage",(-.016,.005,sg*.030),(.086,.033,.019))
        for j in range(pick(3,2,2,1)):
            f=f"s{4+j}-{side}"
            k.rope("bar-"+str(j)+side,f,"ink","remex",(-.019-j*.021,.022,sg*.044),(-.034-j*.021,-.012,sg*.043),.006,.005)
        join("shank-"+side,"tarsus-"+side,.006,.004,"cherry","bare-skin");join("tarsus-"+side,"toes-"+side,.004,.003,"cherry","bare-skin")
        f="toes-"+side;x,y,z=k.frame(f)[0]
        for j,dz in enumerate([-.013,.013,0][:pick(3,3,2,2)]):
            k.rope(f+"-"+str(j),f,"cherry","bare-skin",(x,y,z),(x+.028,y-.001,z+dz),.003,.0025)
    if scale <= 200:
        k.carried()
        k.finish()
    story=text("A blue pigeon has a green neck bib, dark wing bars and bright red feet.","Eine blaue Taube trägt grünen Halslatz, dunkle Flügelbinden und rote Füße.")
    details=pick(text("Three bars and three toes.","Drei Binden und drei Zehen."),text("Two bars and three toes.","Zwei Binden und drei Zehen."),text("Two bars and two toes.","Zwei Binden und zwei Zehen."),text("One wing bar.","Eine Flügelbinde."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
