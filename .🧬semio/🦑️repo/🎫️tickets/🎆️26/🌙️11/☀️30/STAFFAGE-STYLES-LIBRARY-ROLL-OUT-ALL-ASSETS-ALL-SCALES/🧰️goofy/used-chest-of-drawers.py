"""🎨 Four orange pine drawers grin with wooden knobs, except for one white porcelain replacement."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-chest-of-drawers",scale,pen={50:.09,100:.066,200:.040,500:.025}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","moving-blanket",.2,.008,0,.25,.008,.45)
    for i,z in enumerate([-.385,.385]):box("cheek-"+str(i),"carcass","shade","pine-waxed-aged",.20,.427,z,.199,.410,.014)
    box("back","carcass","shade","hardboard",.009,.441,0,.008,.39,.383)
    box("toe","carcass","shade","pine-lacquered",.20,.056,0,.193,.040,.377)
    box("crown","carcass","sunflower","pine-waxed-aged",.20,.848,0,.205,.018,.400)
    for j,y in enumerate([.183,.373,.563,.753]):
        f="drawer-"+str(j+1)
        box(f+"-front",f,"sunflower" if j==3 else "cherry","pine-waxed-aged",.382,y,0,.017,.087,.367)
        for tag,z in [("r",-.347),("l",.347)]:box(f+"-"+tag,f,"shade","pine-lacquered",.184,y,z,.152,.074,.011)
        box(f+"-floor",f,"shade","hardboard",.192,y-.070,0,.169,.009,.344)
        for h,z in enumerate([-.207,.207]):
            porcelain=j==2 and h==1
            k.bead(f+"-button-"+str(h),f,"cream" if porcelain else "shade","porcelain" if porcelain else "pine-lacquered",(.416,y,z),(.024,.024,.030))
    for j,z in enumerate([-.27,-.11,.16][:pick(3,2,1,0)]):
        k.rope("scratch-"+str(j),"carcass","cream","pine-waxed-aged",(.075,.867,z),(.118+.010*j,.867,z+.037),.004,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Four orange pine drawers grin with wooden knobs, except for one white porcelain replacement.","Vier orangefarbene Kiefernschubladen tragen Holzknöpfe und einen weißen Ersatzknopf aus Porzellan.")
    details=pick(text("Three wax scuffs.","Drei Wachsspuren."),text("Two wear marks.","Zwei Gebrauchsspuren."),text("One top scratch.","Ein Kratzer oben."),text("White replacement knob.","Weißer Ersatzknopf."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
