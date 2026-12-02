"""🎨 A honey-brown bass rests on its side in an open green cover, with a red stool beside the scroll's long shadow."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-double-bass",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    def at(u,v=0,w=0):return k.world("bass",(u,v,w))
    rot=k.rotation("bass",k.frame("bass")[2],k.frame("bass")[3])
    bouts=[(.02,.16,.07),(.13,.29,.095),(.28,.334,.102),(.48,.309,.098),(.58,.195,.095),(.67,.183,.09),(.76,.241,.093),(.89,.251,.09),(1.04,.156,.085),(1.11,.064,.06)]
    if scale>=200:bouts=[bouts[j] for j in (0,1,2,4,5,7,9)]
    sec=[{"at":k.point("bass",at(u)),"rx":rv,"ry":rw,"rotation":rot,"exponent":2.4} for u,rv,rw in bouts]
    k._both("carved-bouts","bass","sunflower","varnished-spruce","body",sec,at(.52),None)
    k.rope("neck","bass","shade","varnished-maple",at(1.02),at(1.70),.060,.035)
    k.rope("board","bass","ink","ebony",at(.65,0,.104),at(1.67,0,.05),.042,.027)
    k.bead("scroll","bass","sunflower","worn-maple",at(1.755,.019,0),(.056,.068,.045))
    k.bead("bridge","bass","cream","bridge-maple",at(.49,0,.123),(.028,.082,.041))
    for j in range(pick(4,4,2,1)):
        v=(j-(pick(4,4,2,1)-1)/2)*.012
        k.rope("string-"+str(j),"bass","cream","string-steel",at(.21,v,.13),at(1.65,v*.65,.061),.0025,.0018)
    for j,v in enumerate([-.121,.121]):
        k.rope("sound-slot-"+str(j),"bass","ink","fhole-shadow",at(.45,v,.092),at(.57,v*.86,.096),.010,.007)
    for j,z in enumerate([-.100,.100]):k.bead("transport-wheel-"+str(j),"wheel","ink","rubber",(-.049,.397,z),(.066,.066,.023))
    k.rope("pin","endpin","cream","steel",at(.001),at(.19),.012,.013)
    k.egg("wrap","cover","grass","padded-nylon","x",[(.001,.204,.20,.14),(.24,.194,.185,.193),(.59,.149,.147,.175),(1.05,.108,.103,.119),(1.68,.105,.094,.084),(1.85,.105,.071,.061)],exponent=2.5)
    flap=[]
    fr=k.rotation("cover-flap",(1,0,0),(0,1,0))
    for z,y,width in [(-1.057,.015,.54),(-1.040,.015,.56),(-.49,.018,.56),(-.263,.026,.55),(-.161,.031,.54)]:
        flap.append({"at":k.point("cover-flap",(.57,y,z)),"rx":width,"ry":.012,"exponent":7,"rotation":fr})
    k._both("open-flap","cover-flap","sky","padded-nylon","body",flap,(.57,.018,-.61),None)
    k.bead("seat","stool-seat","cherry","worn-vinyl",(-1.15,.709,0),(.179,.036,.171))
    k.rope("stem","stool","cream","chrome-steel",(-1.15,.105,0),(-1.15,.68,0),.026,.018)
    for j in range(3):
        a=tau*j/3
        k.rope("stool-leg-"+str(j),"stool","ink","chrome-steel",(-1.15,.28,0),(-1.15+.198*cos(a+3.14),.008,.193*sin(a+3.14)),.017,.009)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A honey-brown bass rests on its side in an open green cover, with a red stool beside the scroll's long shadow.","Ein honigbrauner Bass liegt in der offenen grünen Hülle neben einem roten Basshocker.")
    details=pick(text("Four strings, bridge and sound slots.","Vier Saiten, Steg und Schalllöcher."),text("Four strings over the compact bridge.","Vier Saiten über dem kompakten Steg."),text("Two strings and simplified bouts.","Zwei Saiten und vereinfachte Rundungen."),text("One bright string against the body.","Eine helle Saite vor dem Korpus."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
