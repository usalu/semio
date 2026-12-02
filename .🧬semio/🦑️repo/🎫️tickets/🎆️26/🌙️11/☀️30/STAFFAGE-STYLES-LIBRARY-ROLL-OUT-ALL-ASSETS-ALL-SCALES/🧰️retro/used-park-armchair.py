"""🪑 Perforated outdoor shell chair on two painted tubular side frames."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-38-study"

def park(s,slots,patina,sticker):
    f=Fig("used-park-armchair","🛋️furniture/used-park-armchair",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    for side,z in [("left",.275),("right",-.275)]:
        sign=1 if z>0 else -1
        for b,points in [("leg-rear",[(.012,.003),(.031,.088),(.041,.290),(.055,.545)]),("leg-front",[(.601,.003),(.586,.086),(.571,.305),(.546,.546)])]:
            f.path(b+"-"+side,b,[(x,y,z+sign*(.014 if y<.10 else 0),.012 if y>.05 else .014) for x,y in points],"teal-flat","painted-steel",2.01,slender=True)
        f.path("curved-arm-"+side,"armrest",[(.051,.543,z,.012),(.073,.582,z,.013),(.108,.599,z,.013),(.491,.600,z,.013),(.534,.586,z,.012),(.549,.545,z,.012)],"burnt-orange-flat","painted-steel",2.20,slender=True)
        if patina:f.path("rubbed-grip-"+side,"armrest",[(.409,.601,z,.013),(.456,.601,z,.013),(.510,.599,z,.013)],"cream","bare-steel",2.23,slender=True)
    for tag,b,x,y in [("front","leg-front",.562,.373),("rear","leg-rear",.038,.150)]:
        f.path("crossbar-"+tag,b,[(x,y,-.283,.009),(x,y,.283,.009)],"teal-flat","painted-steel",2.08,slender=True)
    f.slab("pressed-seat","seat",[(.110,.366),(.560,.396),(.560,.400),(.110,.370)],-.265,.265,"mustard-flat","perforated-sheet",2.12)
    f.slab("pressed-back","back",[(.091,.420),(.096,.424),(.014,.794),(.005,.800),(.006,.786)],-.265,.265,"mustard-flat","perforated-sheet",2.14)
    for i,(z,w) in enumerate(slots):
        f.path("back-perforation-"+str(i),"back",[(.066,.549,z,w),(.057,.594,z,w),(.049,.630,z,w)],"teal-flat","perforated-sheet",2.21,slender=True)
        f.path("seat-perforation-"+str(i),"seat",[(.237,.381,z,w),(.286,.385,z,w),(.335,.389,z,w)],"teal-flat","perforated-sheet",2.21,slender=True)
    if sticker:f.slab("torn-sticker","back",[(.028,.718),(.030,.715),(.037,.684),(.032,.692),(.025,.722)],.129,.166,"cream","sticker-paper",2.29)
    ch=decisions(("Steel garden armchair with sloping shell, four tubular feet and two worn grips.","Stahlgartenstuhl mit geneigter Schale, vier Rohrfüßen und zwei abgeriebenen Griffen."),("The high back and sloped seat pivot separately between curved side frames.","Hohe Lehne und geneigter Sitz schwenken getrennt zwischen den gebogenen Seitenrahmen."),(f"{len(slots)} perforation marks per pressed sheet.",f"{len(slots)} Lochmarken je Pressblech."),("Individual fine rust pits are omitted.","Einzelne feine Rostporen entfallen."))
    f.write(ch,ch,{"en":"Used perforated park armchair with polished grips.","de":"Gebrauchter Parkarmstuhl mit Lochblech und blanken Griffen."} if s==50 else None)

if __name__=="__main__":
    park(50,[(-.204,.004),(-.137,.004),(-.070,.004),(0,.004),(.070,.004),(.137,.004),(.204,.004)],True,True)
    park(100,[(-.190,.005),(-.095,.005),(0,.005),(.095,.005),(.190,.005)],True,True)
    park(200,[(-.147,.006),(0,.006),(.147,.006)],True,False)
    park(500,[],False,False)
