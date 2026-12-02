"""🎒 Queueing commuter carrying a two-tone, hard-sided school satchel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-f"
SLUG="person-queuing"


def commuter(s, bag, hem, steps):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    top="teal" if s==50 else "teal-flat"
    def stack(name,bone,stations,ink,mat,z=4,zc=0):
        f.stack(name,bone,stations,ink,mat,z,zc=zc)
    stack("satchel","backpack",[(1.038,-.18,.071,.122,4),(1.087,-.185,bag,.14,4),(1.408,-.18,.079,.139,4),(1.458,-.16,.06,.113,4)],"mustard-flat","polyester-pack",(3,1,6))
    if s<=200:
        stack("foldover-flap","backpack",[(1.29,-.234,.032,.128,3),(1.418,-.218,.04,.14,4),(1.461,-.178,.046,.125,4)],"burnt-orange-flat","polyester-pack",(3.1,1.1,6.1))
    if s<=100:
        for i,z in enumerate([-.078,.078]):
            stack("clasp-"+str(i),"backpack",[(1.254,-.254,.011,.014,4),(1.312,-.254,.011,.014,4)],"brown-black","polyester-pack",3.3,z)
    stack("denim-seat","pelvis",[(.865,-.023,.116,.141,3.8),(1.052,-.026,.117,.144,3.8)],"brown-black","denim",3)
    stack("ribbed-waist","lumbar",[(.976,-.021,.116,hem,3),(1.255,-.023,.114,.154,3)],top,"fleece-sweatshirt")
    stack("sweatshirt","torso",[(1.21,-.019,.116,.155,3),(1.423,-.009,.122,.179,3),(1.498,-.018,.09,.158,3),(1.542,-.022,.058,.081,2)],top,"fleece-sweatshirt")
    if s<=100:
        stack("ribbing","lumbar",[(.974,-.022,.119,hem,3),(1.013,-.022,.12,hem,3)],"burnt-orange-flat","fleece-sweatshirt",4.1)
    f.orb("hood","torso",(-.107,1.455,0),(.066,.082,.117),"teal-flat","fleece-sweatshirt",(4.1,2.1,4.1),steps=steps+2)
    for side,sign in (("l",1),("r",-1)):
        rank=1.5 if sign>0 else 6
        for part,end,base,tip,ink,mat in [
            ("thigh",.437,.082,.057,"brown-black","denim"),("shank",.43,.06,.039,"brown-black","denim"),
            ("arm",.33,.069,.049,top,"fleece-sweatshirt"),("forearm",.266,.05,.035,top,"fleece-sweatshirt"),
            ("hand",.165,.038,.019,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,tip,n=steps),ink,mat,(rank,3.5,4.2),flat=.68 if part=="hand" else 1)
        if s<=200:
            f.path("strap-"+side,"torso",[(-.124,1.441,sign*.096,.018),(-.032,1.503,sign*.126,.02),(.08,1.449,sign*.118,.019),(.082,1.227,sign*.12,.016)],"mustard-flat","polyester-pack",4.6,slender=True)
        f.run("plimsoll-"+side,"foot-"+side,[(-.06,.039,.039,.051,3),(.04,.05,.05,.055,4),(.159,.033,.033,.055,4)],"burnt-orange-flat","canvas-sneaker",rank,zc=sign*.089)
        f.run("toe-"+side,"toe-"+side,[(.148,.033,.033,.055,4),(.224,.018,.018,.041,3)],"cream" if s<=100 else "burnt-orange-flat","canvas-sneaker",rank+.1,zc=sign*.089)
    f.turned("neck","neck",taper(.119,.047,.044,n=steps),"cream","skin",3.8)
    f.orb("face","head",(.017,1.702,0),(.095,.103,.08),"cream","skin",5.2,steps=steps+3)
    stack("quiff","head",[(1.693,-.043,.044,.077,3),(1.748,-.001,.103,.085,3),(1.796,.012,.09,.067,3),(1.812,.066,.028,.034,3)],"brown-black","hair",(5.4,5.4,6))
    if s<=100:
        for side,sign in (("l",1),("r",-1)):
            f.orb("eye-"+side,"head",(.104,1.708,sign*.029),(.008,.013,.008),"brown-black","skin",5.6,steps=3)
    if s==50:
        f.orb("nose","head",(.105,1.69,0),(.021,.017,.022),"cream","skin",5.5,steps=4)
    choice=decisions(("Waiting traveller with an upturned quiff and a gold school satchel.","Wartende Person mit aufgestellter Tolle und goldenem Schulranzen."),("The foldover pack hangs between the waist and shoulders.","Der Klappranzen hängt zwischen Taille und Schultern."),("Single tapered trouser legs and wedge sneakers carry the relaxed weight shift.","Konische Hosenbeine und keilförmige Turnschuhe tragen die entspannte Gewichtsverlagerung."),("Individual fingers, shoelaces and fabric stitching are omitted.","Einzelne Finger, Schnürsenkel und Stoffnähte entfallen."))
    f.write(choice,choice,{"en":"A waiting commuter from a mid-century transit poster.","de":"Wartende Person aus einem Nahverkehrsplakat der Jahrhundertmitte."} if s==50 else None)


if __name__=="__main__":
    commuter(50,.083,.15,4)
    commuter(100,.084,.152,3)
    commuter(200,.088,.155,2)
    commuter(500,.089,.159,1)
