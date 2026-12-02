"""🍼 Sloped beech high chair with separate footplate and removable safety tray."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-38-study"

def feeding(s,holes,grips,felt):
    f=Fig("used-high-chair","🛋️furniture/used-high-chair",s,pen={50:.023,100:.017,200:.013,500:.009}[s])
    f.slab("floor-tile","mat",[(-.310,0),(.302,0),(.302,.012),(-.310,.012)],-.300,.312,"teal-flat","eva-foam",1.82)
    for side,z in [("r",-.2165),("l",.2165)]:
        b="runner-"+side
        f.slab("rocker-"+side,b,[(-.269,.022),(.208,.020),(.220,.029),(.218,.061),(.205,.070),(-.260,.070),(-.270,.059)],z-.0135,z+.0135,"burnt-orange-flat","beech-lacquered",2.01)
        f.slab("raked-upright-"+side,"upright-"+side,[(.063,.070),(.122,.070),(-.155,.801),(-.220,.802),(-.222,.790)],z-.0135,z+.0135,"burnt-orange-flat","beech-lacquered",2.08)
        for k,y in enumerate(holes):
            x=.093-(y-.070)*.38
            f.orb("adjuster-"+side+str(k),"upright-"+side,(x,y,z+(.014 if z>0 else -.014)),(.008,.008,.003),"brown-black","zinc-steel",2.22,steps=8)
        if felt:
            for k,x in enumerate([-.239,.184]):
                f.slab("floor-glide-"+side+str(k),b,[(x-.018,.012),(x+.018,.012),(x+.018,.022),(x-.018,.022)],z-.011,z+.011,"cream" if side=="l" and k==0 else "brown-black","wool-felt" if side=="l" and k==0 else "pp-glide",2.04)
    for tag,b,points in [("lower","backrest",[(-.167,.642),(-.160,.645),(-.119,.568),(-.135,.565)]),("upper","backrest",[(-.215,.772),(-.207,.776),(-.167,.701),(-.181,.696)])]:
        f.slab("back-slat-"+tag,b,points,-.210,.210,"mustard-flat","beech-plywood",2.12)
    f.path("round-stretcher","stretcher",[(.067,.112,-.215,.013),(.067,.112,.215,.013)],"burnt-orange-flat","beech-lacquered",2.11,slender=True)
    for tag,x0,x1,y in [("seat",-.070,.130,.464),("footplate",-.015,.205,.244)]:
        f.slab("adjustable-"+tag,tag,[(x0,y+.004),(x0+.005,y),(x1-.006,y),(x1,y+.005),(x1,y+.014),(x1-.005,y+.018),(x0+.004,y+.018),(x0,y+.015)],-.210,.210,"mustard-flat","beech-plywood",2.16)
    for k,z in enumerate([-.196,.196]):
        f.slab("bow-arm-"+str(k),"bow",[(-.100,.482),(.127,.482),(.130,.509),(.124,.512),(-.092,.511)],z-.006,z+.006,"teal-flat","polypropylene",2.18)
    f.slab("tray-floor","bow",[(-.010,.512),(.230,.512),(.230,.518),(-.010,.518)],-.188,.188,"cream","polypropylene",2.26)
    for k,z in enumerate([-.187,.187]):
        f.slab("tray-rim-side-"+str(k),"bow",[(-.010,.516),(.230,.516),(.222,.542),(.001,.542)],z-.003,z+.003,"mustard-flat","polypropylene",2.29)
    for k,x in enumerate([-.007,.227]):
        f.slab("tray-rim-end-"+str(k),"bow",[(x-.003,.514),(x+.003,.514),(x+.003,.539),(x-.003,.539)],-.184,.184,"mustard-flat","polypropylene",2.29)
    if grips:
        for i,z in enumerate([-.099,.099]):
            f.path("footplate-grip-"+str(i),"footplate",[(.033,.263,z,.002),(.153,.263,z,.002)],"burnt-orange-flat","beech-plywood",2.22,slender=True)
    ch=decisions(("Raked beech feeding chair with two back slats and raised tray.","Geneigter Kinderhochstuhl aus Buche mit zwei Lehnenbrettern und erhöhtem Tablett."),("The footplate, seat and detachable bow follow separate pivots.","Fußbrett, Sitz und abnehmbarer Bügel folgen eigenen Gelenken."),(f"{len(holes)} fasteners on each upright.",f"{len(holes)} Beschläge je Wange."),("Fine dents in the lacquer are omitted.","Feine Druckstellen im Lack entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used feeding chair with adjustable footplate.","de":"Gebrauchter Hochstuhl mit verstellbarem Fußbrett."} if s==50 else None)

if __name__=="__main__":
    feeding(50,[.166,.259,.356,.462,.555],True,True)
    feeding(100,[.258,.462,.555],True,True)
    feeding(200,[.258,.462],False,False)
    feeding(500,[],False,False)
