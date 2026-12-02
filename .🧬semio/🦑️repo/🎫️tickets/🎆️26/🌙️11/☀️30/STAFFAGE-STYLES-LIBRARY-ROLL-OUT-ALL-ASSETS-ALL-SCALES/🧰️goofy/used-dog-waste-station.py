"""🎨 A yellow dog sign tops a green post, with a red roll dispenser, blue bin and knotted bag on the plinth."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-dog-waste-station",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("socket","footing","shade","concrete-weathered",0,-.288,0,.148,.312,.149)
    k.rope("upright","post","grass","steel-powder-green",(0,-.50,0),(0,1.93,0),.030,.03)
    box("signboard","sign","sunflower","aluminium-sign",.036,1.797,0,.005,.143,.15)
    k.bead("dog-torso","sign","ink","aluminium-sign",(.044,1.799,-.008),(.002,.021,.055))
    k.bead("dog-head","sign","ink","aluminium-sign",(.044,1.829,.048),(.002,.025,.024))
    for j,z in enumerate([-.038,.02]):k.rope("dog-leg-"+str(j),"sign","ink","aluminium-sign",(.043,1.792,z),(.043,1.757,z-.007),.006,.005)
    k.rope("tail","sign","ink","aluminium-sign",(.044,1.81,-.055),(.044,1.836,-.079),.006,.004)
    box("dispenser","dispenser","cherry","steel-powder-green",.103,1.197,0,.065,.148,.118)
    box("flip-lid","dispenser-lid","cream","steel-galvanised",.104,1.348,0,.07,.009,.124)
    box("dispenser-slot","dispenser","ink","steel-galvanised",.168,1.093,0,.002,.013,.072)
    box("tear-tail","bag-tab","grass","bag-film-roll",.17,1.065,0,.003,.021,.033)
    k.bead("roll","bag-roll","cream","bag-film-roll",(.10,1.224,0),(.043,.043,.085))
    k.egg("can","bin","sky","steel-galvanised","y",[(.401,.149,.092,.116),(.435,.152,.106,.145),(.775,.153,.122,.151),(.852,.15,.123,.155)],exponent=4)
    k.egg("rain-hat","bin-hood","sky","steel-galvanised","y",[(.856,.155,.119,.155),(.890,.147,.105,.147),(.914,.133,.066,.094)],exponent=4)
    box("push-flap","throw-flap","ink","steel-galvanised",.272,.79,0,.005,.041,.108)
    k.bead("left-parcel","left-bag","shade","filled-bag",(.092,.074,.021),(.050,.050,.056))
    k.rope("knot","left-bag","ink","filled-bag",(.092,.116,.018),(.097,.143,.014),.012,.007)
    for j in range(pick(3,2,1,0)):
        k.rope("tag-"+str(j),"bin","cream","steel-galvanised",(.273,.55+j*.021,-.043+j*.018),(.273,.579+j*.017,-.015+j*.022),.005,.004)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A yellow dog sign tops a green post, with a red roll dispenser, blue bin and knotted bag on the plinth.","Ein gelbes Hundeschild krönt einen grünen Pfosten mit rotem Spender, blauem Eimer und verknotetem Beutel auf dem Sockel.")
    details=pick(text("Three graffiti strokes and a pictogram.","Drei Graffitistriche und ein Piktogramm."),text("Two tag strokes on the bin.","Zwei Graffitistriche am Eimer."),text("One tag and a black flap.","Ein Graffitistrich und eine schwarze Klappe."),text("Broad dog silhouette and bag knot.","Kräftige Hundesilhouette und Beutelknoten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
