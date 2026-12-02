"""📱 Listener with neck headphones and a gold-bezel phone."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-12-study"
SLUG="standing-phone-user"


def listen(s,n,bands,dots):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("high-waist","pelvis",[(.797,-.025,.113,.144,3),(.91,-.028,.116,.144,3),(.988,-.028,.109,.131,3)],"teal-flat","denim",3)
    f.stack("cropped-pullover","torso",[(.974,-.025,.116,.138,4),(1.049,-.025,.122,.151,4),(1.314,-.029,.13,.165,3),(1.426,-.019,.087,.134,3)],"mustard-flat","fleece-sweatshirt",3.3)
    for i,y in enumerate(bands):
        f.stack("chest-band-"+str(i),"torso",[(y,-.027,.129,.163,3),(y+.019,-.027,.13,.164,3)],red,"fleece-sweatshirt",3.45)
    f.turned("funnel-collar","neck",[(0,.063),(.067,.06),(.075,.054)],"mustard-flat","fleece-sweatshirt",3.5)
    f.orb("face","head",(.021,1.598,0),(.098,.11,.075),"cream","skin",4,role="detail",steps=n+3)
    f.stack("fringe","head",[(1.61,-.012,.077,.075,3),(1.658,.014,.1,.081,3),(1.697,.002,.081,.069,2),(1.718,-.006,.037,.039,2)],"brown-black","hair",4.4)
    f.run("bound-ponytail","ponytail",[(-.129,1.516,.035,.021,2),(-.109,1.546,.066,.029,2),(-.089,1.59,.036,.024,2)],"brown-black","hair",4.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        f.path("headset-hoop-"+side,"torso",[(-.086,1.51,0,.009),(-.068,1.502,sign*.066,.01),(.003,1.477,sign*.094,.011),(.084,1.436,sign*.102,.01)],"cream","headphone-polymer",5,role="detail",slender=True)
        f.orb("earcup-"+side,"torso",(.091,1.409,sign*.101),(.041,.045,.031),red,"headphone-polymer",5.2,steps=n+4)
        if s<=100:
            f.orb("earcup-inset-"+side,"torso",(.114,1.409,sign*.109),(.021,.028,.023),"brown-black","headphone-polymer",5.3,steps=n+2)
        for part,end,base,finish,ink,mat in [("thigh",.414,.086,.061,"teal-flat","denim"),("shank",.406,.064,.043,"teal-flat","denim"),("arm",.315,.066,.051,"mustard-flat","fleece-sweatshirt"),("forearm",.248,.053,.035,"mustard-flat","fleece-sweatshirt"),("hand",.176,.038,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        z=.085*sign
        f.run("trainer-"+side,"foot-"+side,[(-.059,.037,.036,.044,3),(.007,.053,.052,.054,4),(.151,.031,.03,.049,4)],"brown-black","canvas-sneaker",rank,zc=z)
        f.run("tip-"+side,"toe-"+side,[(.142,.031,.03,.05,4),(.205,.021,.02,.034,3)],"cream","canvas-sneaker",rank+.15,zc=z,role="detail")
    f.slab("phone-bezel","phone",[(0,-.029),(.006,-.035),(.149,-.035),(.156,-.028),(.156,.028),(.148,.036),(.006,.036),(0,.03)],-.135,-.124,"mustard-flat","phone-glass-metal",7,world=False)
    f.slab("phone-screen","phone",[(.013,-.028),(.143,-.028),(.143,.028),(.013,.028)],-.124,-.122,"brown-black","phone-glass-metal",7.1,world=False)
    for i,t in enumerate(dots):
        f.slab("message-"+str(i),"phone",[(t,-.021),(t+.009,-.021),(t+.009,.012),(t,.012)],-.122,-.121,"cream","phone-glass-metal",7.2,world=False,role="detail")
    ch=decisions(("Ponytailed listener wearing headphones around a striped pullover collar.","Person mit Pferdeschwanz und Kopfhörern am gestreiften Pulloverkragen."),("The phone follows the gripping hand, both cups follow the shoulders.","Das Telefon folgt der greifenden Hand, beide Muscheln folgen den Schultern."),(f"{len(bands)} chest stripes and {len(dots)} message bars remain.",f"{len(bands)} Bruststreifen und {len(dots)} Nachrichtenbalken bleiben sichtbar."),("Headphone cabling and individual keys are omitted.","Kopfhörerkabel und einzelne Tasten entfallen."))
    f.write(ch,ch,{"en":"Gold portable electronics and a striped funnel-neck pullover.","de":"Goldene Unterhaltungselektronik und gestreifter Stehkragenpullover."} if s==50 else None)


if __name__=="__main__":
    listen(50,4,[1.255,1.285,1.315],[.043,.061,.079])
    listen(100,3,[1.268,1.303],[.065])
    listen(200,2,[1.29],[])
    listen(500,1,[],[])
