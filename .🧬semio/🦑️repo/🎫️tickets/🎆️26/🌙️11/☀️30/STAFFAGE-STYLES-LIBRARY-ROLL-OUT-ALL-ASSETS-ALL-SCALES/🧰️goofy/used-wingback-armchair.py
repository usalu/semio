"""🎨 Gold wings rise above a cherry seat, with a matching footstool and a paper price tag."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-wingback-armchair",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",.700,.006,0,.750,.006,.500)
    for f,x in [("leg-rear",.103),("leg-front",.738)]:
        for j,z in enumerate([-.295,.295]):
            x0=x+(-.021 if f=="leg-rear" else .019)
            k.egg(f+str(j),f,"shade","beech-stained","y",[(.046,x0,.024,.024),(.084,x0,.030,.029),(.159,x,.035,.034),(.181,x,.029,.029)],cz=z)
            plastic=f=="leg-front" and j==0
            box(f+"-tip-"+str(j),f,"ink" if plastic else "sunflower","pe-glide" if plastic else "brass-aged",x0,.030,z,.024,.018,.024)
    box("frame","frame","shade","beech-frame",.433,.236,0,.346,.075,.328)
    box("seat","seat","cherry","velour-cotton",.450,.367,0,.297,.072,.260)
    for j,z in enumerate([-.322,.322]):
        box("arm-"+str(j),"frame","sunflower" if j else "cherry","velour-faded" if j else "velour-cotton",.423,.462,z,.314,.144,.069)
        k.bead("wing-"+str(j),"back","sunflower","velour-faded",(.173,.866,z*.87),(.096,.180,.070))
    box("back","back","cherry","velour-cotton",.116,.721,0,.075,.391,.292)
    box("tag","frame","cream","cardboard",.59,.609,-.321,.037,.005,.028)
    for i,x in enumerate([.980,1.333]):
        for j,z in enumerate([-.232,.232]):box("stool-leg-"+str(i)+str(j),"stool","shade","beech-stained",x,.102,z,.025,.090,.026)
    box("stool","stool","cherry","velour-cotton",1.154,.241,0,.252,.078,.304)
    for j in range(pick(3,2,1,0)):
        k.bead("button-"+str(j),"back","sunflower","velour-faded",(.192,.866,-.14+.14*j),(.006,.013,.013))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Gold wings rise above a cherry seat, with a matching footstool and a paper price tag.","Goldene Ohren erheben sich über einem roten Sitz mit passendem Hocker und Preisschild.")
    details=pick(text("Three back buttons.","Drei Rückenknöpfe."),text("Two buttons.","Zwei Knöpfe."),text("One button.","Ein Knopf."),text("Plain wingback and footstool.","Glatter Ohrensessel und Hocker."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
