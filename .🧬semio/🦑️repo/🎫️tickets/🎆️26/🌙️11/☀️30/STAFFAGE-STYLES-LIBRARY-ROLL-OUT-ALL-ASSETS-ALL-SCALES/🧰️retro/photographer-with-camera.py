"""📸 Press photographer with a backwards cap and a chrome rangefinder."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-09-study"
SLUG="photographer-with-camera"


def press(s,lens,pleats,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    coat="burnt-orange" if s==50 else "burnt-orange-flat"
    f.limb("rangefinder","camera",[(-.007,.003,.049,.079,6),(.07,.003,.049,.079,6)],"brown-black","camera-body",7)
    f.limb("chrome-top","camera",[(-.009,.045,.013,.081,5),(.073,.045,.013,.081,5)],"cream","camera-body",7.1,role="detail")
    f.turned("telescope","camera",[(.056,0),(.056,lens),(.108,lens+.004),(.115,lens-.005),(.173,lens-.006),(.173,0)],"mustard-flat","camera-body",7.3)
    f.turned("optical-glass","camera",[(.172,0),(.172,lens-.01),(.185,lens-.012),(.185,0)],"teal-flat","camera-body",7.4)
    if s<=100:
        f.limb("finder","camera",[(-.025,.045,.018,.023,4),(.017,.045,.018,.023,4)],"brown-black","camera-body",7.2)
    f.stack("jacket","torso",[(.064,-.024,.132,.169,4),(.428,-.02,.133,.187,3),(.524,-.021,.096,.173,3),(.565,-.023,.064,.082,3)],coat,"softshell",4)
    f.stack("belted-trousers","pelvis",[(-.085,-.021,.114,.147,3),(.09,-.022,.119,.146,4)],"teal-flat","cotton-clothing",3)
    for i,z in enumerate(pleats):
        f.stack("bellows-pocket-"+str(i),"torso",[(.136,.104,.021,.047,4),(.233,.108,.023,.049,4)],"mustard-flat","softshell",4.4,zc=z)
    f.turned("neck","neck",taper(.114,.047,.041,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.005,.721,0),(.101,.116,.077),"cream","skin",5,role="detail",steps=n+3)
    f.stack("cap","head",[(.75,-.005,.112,.094,3),(.802,-.013,.105,.094,3),(.858,-.021,.052,.043,2)],"teal-flat","cap-fabric",5.5)
    f.stack("backwards-bill","head",[(.740,-.12,.068,.078,3),(.758,-.12,.068,.077,3)],"brown-black","cap-fabric",5.4)
    for side,sign in (("l",1),("r",-1)):
        z=.088*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.083,.061,"teal-flat","cotton-clothing"),("shank",.432,.059,.041,"teal-flat","cotton-clothing"),
            ("upper-arm",.326,.067,.051,coat,"softshell"),("forearm",.256,.051,.035,coat,"softshell"),("hand",.168,.041,.025,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        if s<=100:
            f.turned("rib-cuff-"+side,"forearm-"+side,[(.214,0),(.214,.045),(.259,.041),(.259,0)],"brown-black","softshell",rank+.2)
            f.orb("eye-"+side,"head",(.095,.741,.03*sign),(.01,.012,.008),"brown-black","skin",5.3,steps=3)
        f.run("shoe-"+side,"foot-"+side,[(-.07,-.888,.037,.053,3),(.015,-.876,.049,.056,3),(.144,-.894,.031,.053,4)],"brown-black","leather-shoe",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.132,-.892,.033,.055,3),(.238,-.904,.021,.037,3)],"brown-black","leather-shoe",rank+.1,zc=z)
    ch=decisions(("Press photographer frames a shot through a chrome-topped rangefinder.","Pressefotograf rahmt ein Motiv mit einer Sucherkamera mit Chromkappe ein."),("The long lens and backwards cap brim point in opposite directions.","Das lange Objektiv und der nach hinten gerichtete Mützenschirm weisen in entgegengesetzte Richtungen."),(f"{len(pleats)} bellows pockets survive.",f"{len(pleats)} Blasebalgtaschen bleiben sichtbar."),("Shutter markings, camera lettering, individual fingers and laces are omitted.","Verschlussmarkierungen, Kameraschrift, einzelne Finger und Schnürsenkel entfallen."))
    f.write(ch,ch,{"en":"Press photographer in a rust field jacket with a gold lens barrel.","de":"Pressefotograf in rostroter Feldjacke mit goldenem Objektivtubus."} if s==50 else None)


if __name__=="__main__":
    press(50,.042,[-.084,.084],4)
    press(100,.044,[-.084,.084],3)
    press(200,.048,[.082],2)
    press(500,.053,[],1)
