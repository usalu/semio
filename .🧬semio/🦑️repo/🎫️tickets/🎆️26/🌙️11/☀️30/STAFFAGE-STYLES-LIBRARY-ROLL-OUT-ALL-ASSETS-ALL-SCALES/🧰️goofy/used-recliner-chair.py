"""🎨 A taped arm roll and a chunky release lever flank the recliner’s four waterfall pillows."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-recliner-chair",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",.460,.010,0,.500,.010,.450)
    for i,x in enumerate([.177,.723]):
        for j,z in enumerate([-.290,.290]):box("glide-"+str(i)+str(j),"glides","ink","polypropylene",x,.040,z,.052,.020,.034)
    box("frame","frame","shade","spruce-c24",.456,.202,0,.336,.145,.342)
    for j,z in enumerate([-.348,.348]):
        box("arm-"+str(j),"frame","shade","pvc-faux-leather",.460,.359,z,.366,.230,.071)
        box("roll-"+str(j),"frame","cherry","pvc-faux-leather",.465,.602,z,.367,.056,.079)
    box("tape","frame","sunflower","parcel-tape",.637,.659,-.349,.047,.006,.064)
    box("seat","seat","cherry","pvc-faux-leather",.460,.429,0,.296,.074,.266)
    for j,(x,y) in enumerate([(.164,.520),(.135,.664),(.097,.812),(.064,.954)]):
        box("pillow-"+str(j),"back","shade" if j%2==0 else "cherry","polyester-fibre",x,y,0,.082,.074,.309)
    box("footboard","footrest","shade","pvc-faux-leather",.819,.263,0,.049,.112,.290)
    for j,z in enumerate([-.236,.236]):k.rope("link-"+str(j),"link","ink","steel-black",(.693,.133,z),(.814,.288,z),.015,.014)
    k.rope("lever","lever","ink","polypropylene",(.605,.379,-.426),(.525,.448,-.438),.019,.026)
    for j in range(pick(3,2,1,0)):
        x=.540+.067*j
        k.rope("crack-"+str(j),"frame","ink","pvc-faux-leather",(x,.661,-.320),(x+.028,.661,-.347),.004,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A taped arm roll and a chunky release lever flank the recliner’s four waterfall pillows.","Eine geklebte Armrolle und ein dicker Hebel flankieren die vier Rückenkissen des Fernsehsessels.")
    details=pick(text("Three cover cracks.","Drei Bezugrisse."),text("Two cracks.","Zwei Risse."),text("One crack beside tape.","Ein Riss am Klebeband."),text("Yellow repair tape.","Gelbes Reparaturband."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
