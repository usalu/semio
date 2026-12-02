"""🎨 A fresh gold board and torn red sticker stand out on a weathered bench over buried footings."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-backrest-park-bench",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for tag,x in [("r",.12),("l",1.68)]:
        f="footing-"+tag
        box(f,f,"shade","concrete-c20-25",x,-.187,0,.117,.212,.367)
        f="end-"+tag
        for j,z in enumerate([-.238,.194]):
            k.rope(tag+"-foot-"+str(j),f,"cherry","cast-iron-rusted",(x,.052,z),(x,.145,z*.94),.038,.030)
            k.rope(tag+"-leg-"+str(j),f,"grass","cast-iron-painted",(x,.140,z*.94),(x,.421,z*.80),.031,.033)
        k.rope(tag+"-bracket",f,"grass","cast-iron-painted",(x,.405,-.264),(x,.405,.178),.029,.03)
        k.rope(tag+"-back",f,"grass","cast-iron-painted",(x,.404,.127),(x,.796,.256),.030,.025)
        k.rope(tag+"-arm-post",f,"grass","cast-iron-painted",(x,.424,-.197),(x,.583,-.173),.026,.028)
        k.rope(tag+"-arm",f,"grass","cast-iron-painted",(x,.583,-.173),(x,.61,.201),.032,.029)
    for i,z in enumerate([-.249,-.074,.095]):
        box("seat-"+str(i),"seat","sunflower" if i==0 else "shade","robinia-fresh" if i==0 else "hardwood-greyed",.9,.448,z,.9,.026,.076)
    for f,y,z in [("back-lower",.591,.190),("back-upper",.768,.237)]:box(f,f,"shade","hardwood-greyed",.9,y,z,.9,.068,.024)
    box("sticker","back-upper","cherry","sticker-residue",1.20,.777,.211,.075,.039,.005)
    for i,(x,dx) in enumerate([(.38,.09),(.47,.08),(.54,.075)][:pick(3,3,2,1)]):
        k.rope("mark-"+str(i),"back-lower","cream","spray-paint",(x,.566,.163),(x+dx,.618 if i%2==0 else .577,.162),.009,.008)
    if scale<=100:
        k.bead("moss","back-upper","grass","moss-algae",(.35,.823,.240),(.21,.018,.025))
        if scale==50:k.bead("gum","seat","cream","chewing-gum",(1.017,.419,-.293),(.025,.013,.019))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A fresh gold board and torn red sticker stand out on a weathered bench over buried footings.","Ein frisches goldenes Brett und ein roter Aufkleberrest heben sich an einer alten Bank über vergrabenen Fundamenten ab.")
    details=pick(text("Moss, small gum wad and three graffiti strokes.","Moos, kleiner Kaugummi und drei Graffitistriche."),text("Moss and three graffiti strokes.","Moos und drei Graffitistriche."),text("Two chalk marks and the sticker.","Zwei Kreidestriche und der Aufkleber."),text("A single bold mark and red sticker.","Ein kräftiger Strich und roter Aufkleber."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
