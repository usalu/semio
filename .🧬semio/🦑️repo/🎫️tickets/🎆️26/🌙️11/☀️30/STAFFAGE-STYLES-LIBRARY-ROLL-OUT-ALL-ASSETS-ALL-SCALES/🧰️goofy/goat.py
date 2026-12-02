"""🌿 A little cream goat carries swept gold horns and a pointed beard."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/goat",scale,pen={50:.075,100:.045,200:.031,500:.022}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.bead("belly","lumbar","cream","short-coat",(.33,-.03,0),(.46,.19,.143))
    join("neck","head",.128,.087,"cream","short-coat")
    k.egg("face","head","cream","short-coat","x",[(.92,.261,.084,.085),(1.00,.284,.104,.096),(1.12,.226,.069,.067),(1.18,.202,.048,.048)])
    k.egg("beard","jaw","shade","short-coat","y",[(.023,1.076,.016,.018),(.075,1.083,.036,.037),(.202,1.105,.050,.045)])
    for side,sg in [("n",-1),("f",1)]:
        k.bead("ear-"+side,"ear-"+side,"cream","short-coat",(.987,.274,sg*.111),(.081,.036,.062))
        k.bead("eye-"+side,"head","ink","bare-skin",(1.062,.288,sg*.078),(.023,.026,.015))
        k.rope("horn-base-"+side,"head","sunflower","horn",(.98,.34,sg*.06),(.943,.425,sg*.079),.044,.031)
        k.rope("horn-tip-"+side,"head","sunflower","horn",(.943,.425,sg*.079),(.832,.467,sg*.097),.030,pick(.006,.009,.012,.014))
        if scale<=100:
            for j in range(pick(3,2,0,0)):
                k.bead("ridge-"+side+str(j),"head","shade","horn",(.965-j*.021,.385+j*.022,sg*(.065+j*.007)),(.033,.014,.025))
        for tag,parts in [("h"+side,["thigh","shank","metatarsus","hoof"]),("f"+side,["humerus","forearm","metacarpus","hoof"])]:
            for j,(a,z) in enumerate(zip(parts,parts[1:])):join(a+"-"+tag,z+"-"+tag,[.067,.044,.032][j],[.045,.032,.026][j],"cream","short-coat")
            f="hoof-"+tag;x,y,z=k.frame(f)[0]
            k.egg(f,f,"ink","horn","y",[(y-.079,x+.014,.049,.032),(y-.049,x+.014,.051,.035),(y+.017,x,.031,.024)],cz=z)
    k.rope("tail","tail-1","cream","short-coat",(-.049,.058,0),(-.132,.17,0),.055,.026)
    if scale <= 500:
        k.carried()
        k.finish()
    story=text("A little cream goat carries swept gold horns and a pointed beard.","Eine kleine cremefarbene Ziege trägt geschwungene goldene Hörner und einen Spitzbart.")
    details=pick(text("Three ridge marks on each horn.","Drei Rillen an jedem Horn."),text("Two horn ridges.","Zwei Hornrillen."),text("Smooth horns with fine tips.","Glatte Hörner mit feinen Spitzen."),text("Blunter horn tips.","Stumpfere Hornspitzen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
