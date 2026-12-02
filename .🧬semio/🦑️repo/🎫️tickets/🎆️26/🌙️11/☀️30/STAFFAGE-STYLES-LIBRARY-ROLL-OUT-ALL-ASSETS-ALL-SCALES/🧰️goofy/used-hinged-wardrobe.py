"""🎨 Three pale wardrobe doors frame a blue full-length mirror and a single replacement beech knob."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-hinged-wardrobe",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",.750,.006,0,.746,.006,.285)
    for f,x in [("side-l",.009),("partition",.500),("side-r",1.491)]:box(f,f,"shade","foil-chipboard",x,1.017,0,.009,.991,.287)
    box("back","carcass","shade","hdf-back",.75,1.049,.279,.737,.950,.005)
    for f,y in [("plinth",.045),("bottom",.088),("top",2.003)]:box(f,f,"cream","foil-chipboard",.75,y,0,.741,.027 if f=="plinth" else .009,.285)
    for j,y in enumerate([.460,.820,1.18,1.54]):box("shelf-"+str(j+1),"shelf-"+str(j+1),"sunflower","foil-chipboard",.251,y,0,.236,.009,.257)
    box("hat","hat-shelf","sunflower","foil-chipboard",.995,1.680,0,.480,.009,.257)
    k.rope("rail","rail","sky","chromed-steel",(.512,1.612,0),(1.478,1.612,0),.014,.014)
    for j,x in enumerate([.249,.750,1.251]):
        f="door-"+str(j+1)
        box(f,f,"cream","foil-chipboard",x,1.03,-.268,.247,.949,.010)
        if j==1:box("mirror",f,"sky","mirror-glass",x,1.120,-.281,.199,.822,.004)
        h=x+(.162 if j<2 else -.162)
        k.bead(f+"-pull",f,"sunflower" if j==0 else "shade","beech-knob" if j==0 else "chromed-steel",(h,1.042,-.283),(.025,.025 if j==0 else .058,.013))
    box("bracket","bracket","shade","zinc-steel",.751,2.025,.245,.031,.017,.026)
    for j in range(pick(3,2,1,0)):
        x=.54+j*.100
        k.rope("shine-"+str(j),"door-2","cream","mirror-glass",(x,.972+.18*j,-.287),(x+.078,1.140+.18*j,-.287),.007,.006)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Three pale wardrobe doors frame a blue full-length mirror and a single replacement beech knob.","Drei helle Schranktüren rahmen einen blauen Ganzkörperspiegel und einen einzelnen Ersatzknopf aus Buche.")
    details=pick(text("Three mirror glints.","Drei Spiegellichter."),text("Two mirror glints.","Zwei Spiegellichter."),text("One mirror glint.","Ein Spiegellicht."),text("Plain blue mirror.","Glatter blauer Spiegel."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
