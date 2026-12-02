"""🪗 Forty-one-key piano accordion in an open, scuffed plush-lined dealer case."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-43-study"

def squeezebox(s,bassrows,basscols,folds,keylines,wear):
    f=Fig("used-accordion","🪑️objects/used-accordion",s,pen={50:.012,100:.009,200:.007,500:.005}[s])
    for tag,y0,y1 in [("floor",0,.010),("roof",.500,.510)]:
        f.slab("case-"+tag,"case",[(-.250,y0),(.250,y0),(.250,y1),(-.250,y1)],-.110,.135,"burnt-orange-flat","case-tolex",2.01)
    f.slab("case-back","case",[(-.250,.010),(.250,.010),(.250,.500),(-.250,.500)],.123,.135,"burnt-orange-flat","case-tolex",1.98)
    f.slab("plush-back","case",[(-.237,.015),(.237,.015),(.237,.494),(-.237,.494)],.119,.123,"mustard-flat","case-plush",2.00)
    for k,x in enumerate([-.244,.244]):
        f.slab("case-end-"+str(k),"case",[(x-.006,.008),(x+.006,.008),(x+.006,.502),(x-.006,.502)],-.110,.135,"burnt-orange-flat","case-tolex",2.10)
    f.slab("open-lid","lid",[(-.250,.002),(.250,.002),(.250,.024),(-.250,.024)],-.620,-.110,"burnt-orange-flat","case-tolex",2.03)
    f.slab("lid-plush","lid",[(-.232,.023),(.232,.023),(.232,.026),(-.232,.026)],-.601,-.127,"mustard-flat","case-plush",2.05)
    for k,x in enumerate([-.059,.059]):
        f.path("handle-post-"+str(k),"handle",[(x,.508,.013,.008),(x,.537,.013,.008)],"cream","corner-steel",2.20,slender=True)
    f.path("leather-handle","handle",[(-.058,.536,.013,.009),(.058,.536,.013,.009)],"brown-black","leather",2.21,slender=True)
    for tag,x0,x1 in [("treble",-.179,-.074),("bass",.046,.186)]:
        f.slab("celluloid-"+tag,tag,[(x0,.043),(x0+.011,.028),(x1-.010,.028),(x1,.040),(x1,.471),(x1-.011,.483),(x0+.012,.483),(x0,.469)],-.095,.095,"teal-flat","celluloid",2.12 if tag=="treble" else 2.19)
    for i,x in enumerate([-.074,-.044,-.014,.016],1):
        b=f"bellows-{i}"
        f.run("folded-card-"+str(i),b,[(x,.256,.208,.080,6),(x+.006,.256,.217,.087,6),(x+.103,.256,.216,.086,6),(x+.110,.256,.207,.079,6)],"burnt-orange-flat","bellows-card",2.13+i*.005)
        for k,off in enumerate(folds):
            f.run(f"fold-ridge-{i}-{k}",b,[(x+off-.002,.256,.216,.086,6),(x+off,.256,.219,.090,6),(x+off+.002,.256,.216,.086,6)],"mustard-flat","bellows-card",2.18)
    f.slab("keyboard","treble",[(-.198,.043),(-.179,.043),(-.179,.468),(-.198,.468)],-.088,.004,"cream","key-plastic",2.23)
    for i in keylines:
        y=.043+i*.01765
        f.slab("key-gap-"+str(i),"treble",[(-.199,y),(-.186,y),(-.186,y+.001),(-.199,y+.001)],-.088,.004,"burnt-orange-flat","key-bed-wood",2.24)
    for i in [0,1,3,4,5,7,8,10,11,12,14,15,17,18,19,21,22]:
        y=.054+i*.01765
        f.slab("accidental-"+str(i),"treble",[(-.214,y),(-.198,y),(-.198,y+.010),(-.214,y+.010)],-.038,.004,"brown-black","key-plastic",2.25)
    f.slab("reeds-grille","treble",[(-.169,.078),(-.096,.078),(-.096,.439),(-.169,.439)],-.099,-.095,"mustard-flat","plated-steel",2.22)
    for j in range(3 if s>=200 else 7):
        y=.108+j*(.118 if s>=200 else .048)
        f.path("grille-slot-"+str(j),"treble",[(-.161,y,-.100,.002),(-.106,y+.012,-.100,.002)],"teal-flat","plated-steel",2.24,slender=True)
    for j,z in enumerate(bassrows):
        for k in range(basscols):
            y=.083+.346*k/max(basscols-1,1)+(.005 if j%2 else 0)
            f.orb(f"bass-{j}-{k}","bass",(.190,y,z),(.005,.004,.004),"cream","key-plastic",2.26,steps=6)
    f.path("bass-hand-strap","bass",[(.188,.070,.057,.007),(.205,.116,.057,.009),(.211,.265,.057,.010),(.205,.389,.057,.009),(.188,.440,.057,.007)],"brown-black","leather",2.28,slender=True)
    if wear:f.slab("old-case-sticker","lid",[(-.165,.026),(-.110,.026),(-.110,.0275),(-.165,.0275)],-.527,-.489,"cream","case-tolex",2.15)
    ch=decisions(("Piano accordion standing in an open hard case with the lid on the floor.","Pianoakkordeon im offenen Hartschalenkoffer mit flach liegendem Deckel."),("Four moving bellows sections join separate treble and bass boxes, with a bright reed grille and dark hand strap.","Vier bewegliche Balgabschnitte verbinden Diskant- und Basskasten mit hellem Verdeck und dunklem Handriemen."),(f"{len(bassrows)*basscols} individual bass buttons remain visible.",f"{len(bassrows)*basscols} einzelne Bassknöpfe bleiben sichtbar."),("Celluloid crazing is omitted.","Feine Risse im Zelluloid entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used piano accordion in a plush-lined hard case.","de":"Gebrauchtes Pianoakkordeon im plüschgefütterten Koffer."} if s==50 else None)

if __name__=="__main__":
    squeezebox(50,[-.061,-.044,-.027,-.010,.007,.024],20,[.008,.027,.046,.065,.084,.103],range(1,24),True)
    squeezebox(100,[-.059,-.035,-.011,.013],12,[.012,.040,.068,.096],range(2,24,2),True)
    squeezebox(200,[-.055,-.019,.017],7,[.017,.055,.093],range(3,24,3),False)
    squeezebox(500,[-.044,.009],4,[.025,.082],range(5,24,5),False)
