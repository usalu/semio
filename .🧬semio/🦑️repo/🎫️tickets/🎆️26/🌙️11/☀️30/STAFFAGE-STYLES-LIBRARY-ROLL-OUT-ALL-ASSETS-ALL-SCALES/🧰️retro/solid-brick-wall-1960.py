"""🧱 One-metre section through a plastered 1960s solid brick external wall in alternating bond."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-69-study"
def wall(s,joint,marks,show_cross):
    f=Fig("solid-brick-wall-1960","🧱️components/solid-brick-wall-1960",s,pen={50:.0030,100:.0027,200:.0022,500:.0016}[s])
    def box(tag,x,u,y,v,z,w,c,m,l):
        f.slab(tag,"root",[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("interior-plaster",0,.015,0,1,-.5,.5,"cream","lime-plaster",1.17)
    box("render",.380,.400,0,1,-.5,.5,"mustard-flat","mineral-render",1.18)
    box("joint-bed",.015,.380,0,1,-.4999,.4999,"cream","masonry-mortar",1.06)
    for row in range(12):
        y=row/12+joint
        v=(row+1)/12
        if row%2==0:bands=[(.015,.130,.25,-.1625),(.140,.380,.125,-.100)]
        else:bands=[(.015,.255,.125,-.038),(.265,.380,.25,-.0375)]
        for band,(x,u,pitch,shift) in enumerate(bands):
            z=-.5+shift
            j=0
            while z<.5:
                a=max(-.5,z);b=min(.5,z+pitch-joint)
                if b>a+.001:
                    c="mustard-flat" if (row,j,band) in marks else "burnt-orange-flat"
                    box(f"brick-{row}-{band}-{j}",x,u,y,v,a,b,c,"solid-brick",1.10+row*.0003)
                z+=pitch;j+=1
    if show_cross:
        for i,y in enumerate([.19,.47,.77]):
            f.slab("render-pore-"+str(i),"root",[(.386,y),(.394,y+.005),(.392,y+.012)],.5,.5002,"cream","mineral-render",1.19)
    for shape in f.views["front"]:
        if shape["id"]=="render":shape["z"]=1.24
    ch=decisions(("Alternating header and stretcher courses form a solid 365 mm brick core.","Abwechselnde Binder- und Läuferlagen bilden den 365 mm starken Vollziegelkern."),("Lime plaster lines the inside, mineral render the outside. The section exposes all three layers.","Innen liegt Kalkputz, außen Mineralputz. Der Schnitt zeigt alle drei Schichten."),(f"Bed-joint width drawn at {round(joint*1000)} mm.",f"Lagerfugen mit {round(joint*1000)} mm Breite gezeichnet."),("Sand grains are omitted.","Einzelne Sandkörner entfallen."))
    f.write(ch,ch,{"en":"1960s solid brick wall section.","de":"Schnitt durch eine Vollziegelwand von 1960."} if s==50 else None)
if __name__=="__main__":
    wall(50,.010,{(0,2,0),(2,1,1),(3,3,1),(5,5,0),(7,1,1),(9,2,1),(11,3,0)},True)
    wall(100,.011,{(2,1,1),(4,2,0),(7,1,1),(9,2,1)},True)
    wall(200,.012,{(3,3,1),(7,1,1)},False)
    wall(500,.014,set(),False)
