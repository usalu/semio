"""🌿 A cream dairy cow carries ink spots, a pink udder and a broad pink muzzle."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/dairy-cow",scale,pen={50:.10,100:.075,200:.045,500:.032}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("barrel","lumbar","cream","white-hair","x",[(-.30,-.02,.18,.21),(-.10,-.04,.34,.30),(.28,-.06,.36,.33),(.83,-.06,.34,.34),(1.24,-.05,.29,.26),(1.38,-.04,.21,.20)])
    join("neck","head",.215,.13,"cream","white-hair")
    k.bead("forehead","head","cream","white-hair",(1.96,.115,0),(.20,.164,.136))
    k.bead("muzzle","jaw","cherry","bare-skin",(2.118,-.012,0),(.134,.084,.144))
    k.bead("udder","udder","cherry","bare-skin",(.21,-.415,0),(.249,.172,.181))
    for sign,side in [(-1,"n"),(1,"f")]:
        k.bead("ear-"+side,"ear-"+side,"ink","black-hair",(1.90,.187,sign*.15),(.135,.057,.12))
        k.bead("eye-"+side,"head","ink","bare-skin",(2.015,.169,sign*.114),(.039,.039,.025))
        for j,(x,y,r) in enumerate([(.24,.02,.22),(.94,-.064,.19),(-.053,-.08,.14),(.67,.14,.13)][:pick(4,3,2,1)]):
            k.bead("spot-"+side+str(j),"lumbar","ink","black-hair",(x,y,sign*.274),(r,r*.83,.067))
        for tag,chain in [("h"+side,["thigh","shank","metatarsus","pastern","hoof"]),("f"+side,["humerus","forearm","cannon","pastern","hoof"])]:
            for j,(a,z) in enumerate(zip(chain,chain[1:])):
                join(a+"-"+tag,z+"-"+tag,[.134,.091,.058,.052][j],[.081,.059,.046,.039][j],"cream","white-hair")
            f="hoof-"+tag;x,y,z=k.frame(f)[0]
            k.egg(f,f,"ink","claw-horn","y",[(y-.0554,x+.027,.083,.061),(y-.018,x+.027,.085,.061),(y+.076,x,.051,.041)],cz=z)
    join("tail-1","tail-2",.042,.035,"cream","white-hair");join("tail-2","tail-3",.033,.026,"cream","white-hair")
    k.bead("tassel","tail-3","ink","black-hair",(-.345,-.65,0),(.062,.164,.057))
    if scale <= 500:
        k.carried()
        k.finish()
    story=text("A cream dairy cow carries ink spots, a pink udder and a broad pink muzzle.","Eine cremefarbene Milchkuh trägt Tintenflecken, rosa Euter und breites rosa Maul.")
    details=pick(text("Four flank spots per side.","Vier Flankenflecken pro Seite."),text("Three bold flank spots.","Drei kräftige Flankenflecken."),text("Two main spots per side.","Zwei Hauptflecken pro Seite."),text("One large spot per side.","Ein großer Fleck pro Seite."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
