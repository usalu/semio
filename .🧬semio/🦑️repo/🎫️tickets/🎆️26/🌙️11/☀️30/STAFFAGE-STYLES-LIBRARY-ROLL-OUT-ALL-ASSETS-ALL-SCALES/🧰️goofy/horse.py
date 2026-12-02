"""🌿 A chestnut horse has an arched neck, dark scalloped mane and trailing tail."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/horse",scale,pen={50:.10,100:.075,200:.05,500:.032}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("barrel","lumbar","shade","short-coat","x",[(-.30,-.045,.23,.222),(-.11,-.059,.32,.282),(.33,-.105,.354,.287),(.85,-.095,.331,.274),(1.19,-.080,.307,.251),(1.41,-.09,.21,.205)])
    for a,z,r,t in [("neck-1","neck-2",.23,.186),("neck-2","neck-3",.184,.142),("neck-3","head",.147,.111)]:join(a,z,r,t,"shade","short-coat")
    k.egg("face","head","shade","short-coat","x",[(1.84,.687,.136,.107),(1.99,.701,.146,.119),(2.15,.569,.123,.093),(2.33,.442,.078,.086)])
    k.bead("nose","jaw","ink","bare-skin",(2.29,.442,0),(.101,.078,.093))
    for j,(f,x,y) in enumerate([("neck-1",1.33,.11),("neck-1",1.4,.23),("neck-2",1.51,.39),("neck-2",1.59,.49),("neck-3",1.68,.64),("neck-3",1.78,.74)][::pick(1,1,2,2)]):
        k.bead("mane-"+str(j),f,"ink","mane-tail-hair",(x,y,0),(.124,pick(.104,.095,.123,.114),.096))
    for side,sg in [("n",-1),("f",1)]:
        k.rope("ear-"+side,"ear-"+side,"shade","short-coat",(1.98,.786,sg*.058),(1.97,.944,sg*.098),.046,.012)
        k.bead("eye-"+side,"head","ink","eye-surface",(2.059,.705,sg*.101),(.034,.033,.021))
        if scale<=100:k.bead("glint-"+side,"head","cream","eye-surface",(2.071,.716,sg*.121),(.012,.012,.007))
        for tag,parts in [("h"+side,["thigh","shank","cannon","pastern","hoof"]),("f"+side,["humerus","radius","cannon","pastern","hoof"])]:
            for j,(a,z) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,z+"-"+tag,[.116,.074,.054,.047][j],[.081,.053,.041,.036][j],"shade","short-coat")
            f="hoof-"+tag;x,y,z=k.frame(f)[0]
            k.egg(f,f,"ink","hoof-horn","y",[(y-.0688,x+.024,.081,.060),(y-.034,x+.017,.082,.060),(y+.029,x-.008,.061,.048)],cz=z)
    for a,z,r in [("tail-1","tail-2",.062),("tail-2","tail-3",.105),("tail-3","tail-4",.102)]:join(a,z,r,r*.79,"ink","mane-tail-hair")
    k.egg("tail-end","tail-4","ink","mane-tail-hair","y",[(-.84,-.51,.041,.037),(-.69,-.51,.091,.069),(-.46,-.468,.085,.067)])
    if scale <= 500:
        k.carried()
        k.finish()
    story=text("A chestnut horse has an arched neck, dark scalloped mane and trailing tail.","Ein Fuchs trägt gewölbten Hals, dunkle gezackte Mähne und langen Schweif.")
    details=pick(text("Six mane curls and eye glints.","Sechs Mähnenlocken und Augenlichter."),text("Six smaller curls.","Sechs kleinere Locken."),text("Three large mane curls.","Drei große Mähnenlocken."),text("Three compact curls and dark hooves.","Drei kompakte Locken und dunkle Hufe."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
