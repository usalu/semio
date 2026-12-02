"""🧶 Heavy external insulation build-up over historic brickwork with exposed through-wall section bands."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-63-study"
def section(s,courseY,insulation,innerEnds,outerEnds,fasteners):
    f=Fig("etics-brick-wall-30","🧱️components/etics-brick-wall-30",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def piece(tag,x0,x1,y0,y1,z0,z1,col,mat,layer):
        f.slab(tag,"root",[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,layer)
    piece("lime-plaster",0,.015,0,1,-.500,.500,"cream","lime-plaster",1.14)
    for i,(base,top) in enumerate(zip(courseY,courseY[1:])):
        bed=.010 if s==50 else .012
        piece("bed-joint-"+str(i),.015,.380,base,base+bed,-.500,.500,"cream","masonry-mortar",1.11)
        bond=.257 if i%2 else .132
        piece("cross-joint-"+str(i),bond-.004,bond+.004,base+bed,top,-.500,.500,"cream","masonry-mortar",1.11)
        courses=[(innerEnds,.015,bond-.004),(outerEnds,bond+.004,.380)] if i%2==0 else [(outerEnds,.015,bond-.004),(innerEnds,bond+.004,.380)]
        for j,(ends,left,right) in enumerate(courses):
            for k,(z0,z1) in enumerate(zip(ends,ends[1:])):
                piece("brick-"+str(i)+"-"+str(j)+"-"+str(k),left,right,base+bed,top,z0,z1-.005 if k<len(ends)-2 else z1,"burnt-orange-flat","solid-brick",1.15)
                if k<len(ends)-2:piece("perpend-"+str(i)+"-"+str(j)+"-"+str(k),left,right,base+bed,top,z1-.005,z1,"cream","masonry-mortar",1.11)
    piece("bonding-coat",.380,.390,0,1,-.500,.500,"brown-black","etics-adhesive",1.16)
    for i,(y0,y1,split) in enumerate(insulation):
        for j,(z0,z1) in enumerate([(-.500,split),(split,.500)]):
            piece("wool-board-"+str(i)+str(j),.390,.690,y0,y1,z0,z1,"mustard-flat","mineral-wool",1.18)
    piece("mineral-undercoat",.690,.698,0,1,-.500,.500,"teal-flat","mineral-render",1.20)
    piece("render-face",.698,.710,0,1,-.500,.500,"cream","mineral-render",1.21)
    for i,(y,z) in enumerate(fasteners):
        f.run("insulation-dowel-"+str(i),"root",[(.330,y,.004,.004,2),(.685,y,.004,.004,2)],"brown-black","etics-anchor",1.17,zc=z)
        f.run("retaining-disc-"+str(i),"root",[(.685,y,.028,.028,2),(.690,y,.030,.030,2)],"teal-flat","etics-anchor",1.19,zc=z)
    ch=decisions(("Thirty centimetres of external mineral wool against an older bonded brick wall.","Dreißig Zentimeter außenliegende Mineralwolle auf älterem Ziegelmauerwerk."),("The deep wool band and the thinner lime and mineral render skins retain their measured proportions.","Das tiefe Wollpaket und die dünnen Kalk- und Mineralputzschichten behalten ihre gemessenen Proportionen."),(f"{len(courseY)-1} bonded courses.",f"{len(courseY)-1} Verbandslagen."),("Individual insulation fibres are omitted.","Einzelne Dämmstofffasern entfallen."))
    f.write(ch,ch,{"en":"Brick wall with 30 cm external insulation.","de":"Ziegelwand mit 30 cm Außendämmung."} if s==50 else None)
if __name__=="__main__":
    section(50,[0,.083,.167,.250,.333,.417,.500,.583,.667,.750,.833,.917,1],[(0,.400,.150),(.400,1,-.250)],[-.500,-.409,-.159,.091,.341,.500],[-.500,-.474,-.348,-.223,-.098,.027,.152,.277,.402,.500],[(.400,.150),(.400,-.250),(.0875,-.250),(.800,.150)])
    section(100,[0,.125,.250,.375,.500,.625,.750,.875,1],[(0,.400,.150),(.400,1,-.250)],[-.500,-.263,.030,.290,.500],[-.500,-.358,-.189,-.018,.151,.323,.500],[(.400,.150),(.088,-.250)])
    section(200,[0,.200,.400,.600,.800,1],[(0,.400,.150),(.400,1,-.250)],[-.500,-.180,.173,.500],[-.500,-.264,-.027,.230,.500],[])
    section(500,[0,.333,.667,1],[(0,1,-.060)],[-.500,.062,.500],[-.500,-.175,.184,.500],[])
