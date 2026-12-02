"""📱 Tourist in a cropped jacket holding a framed handset at arm's length."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-08-study"
SLUG="person-taking-selfie"


def snapshot(s,case,fringe,buttons,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.slab("enamel-phone","phone",[(-.007,-.029),(.002,-.04),(.142,-.04),(.152,-.029),(.152,.028),(.142,.04),(.003,.04),(-.007,.03)],-.129-case,-.129+case,"mustard-flat","phone-glass-metal",7.5,world=False)
    if s<=200:
        f.slab("dark-screen","phone",[(.009,-.032),(.133,-.032),(.133,.032),(.009,.032)],-.127+case,-.125+case,"brown-black","phone-glass-metal",7.6,world=False)
    if s==50:
        f.slab("lens","phone",[(.13,-.028),(.14,-.024),(.139,-.016),(.13,-.016)],-.135-case,-.13-case,"teal-flat","phone-glass-metal",7.7,world=False)
    f.stack("half-moon-pack","daypack",[(1.022,-.162,.041,.087,3),(1.091,-.177,.065,.129,3),(1.219,-.175,.063,.126,3),(1.313,-.157,.041,.084,2)],"mustard-flat","pack-nylon",3)
    if s<=200:
        f.stack("pack-flap","daypack",[(1.177,-.222,.017,.106,3),(1.253,-.21,.021,.111,3),(1.301,-.168,.034,.085,3)],"teal-flat","pack-nylon",3.1)
    f.stack("trouser-seat","pelvis",[(.816,-.014,.109,.137,3),(.999,-.019,.105,.146,3)],"teal-flat","denim",3.5)
    f.stack("box-bolero","torso",[(.998,-.018,.117,.146,4),(1.079,-.014,.12,.148,4),(1.366,-.018,.121,.181,3),(1.454,-.017,.082,.118,3)],red,"fleece-sweatshirt",4)
    for i,y in enumerate(buttons):
        f.orb("snap-"+str(i),"torso",(.105,y,.016),(.01,.014,.014),"mustard-flat","fleece-sweatshirt",4.4,steps=4)
    f.turned("neck","neck",taper(.108,.047,.04,n=n),"cream","skin",4)
    f.orb("face","head",(.021,1.608,0),(.096,.117,.074),"cream","skin",5,steps=n+3)
    f.stack("fringe","head",[(1.594,-.043,.044,.078,3),(1.679,.006,fringe,.081,3),(1.718,-.005,.06,.055,2)],"brown-black","hair",5.2)
    f.turned("ponytail","ponytail",[(0,0),(0,.021),(.046,.036),(.107,.025),(.132,0)],"brown-black","hair",5.1,flat=.78)
    if s<=100:
        f.turned("ribbon","ponytail",[(-.004,0),(-.004,.025),(.023,.026),(.023,0)],"mustard-flat","hair",5.4)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.08,.056,"teal-flat","denim"),("shank",.403,.057,.036,"teal-flat","denim"),
            ("arm",.315,.067,.046,red,"fleece-sweatshirt"),("forearm",.25,.046,.032,red,"fleece-sweatshirt")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,4))
        end=.143 if side=="r" else .171
        f.turned("grip-"+side,"hand-"+side,[(0,0),(0,.032),(.076,.04),(end,.023),(end+.012,0)],"cream","skin",(rank+.2,6,6),flat=.68)
        if s<=100:
            f.path("strap-"+side,"torso",[(-.127,1.294,z,.018),(-.039,1.427,z,.018),(.064,1.426,z,.017),(.105,1.196,z,.016)],"mustard-flat","pack-nylon",4.5,slender=True)
            f.orb("eye-"+side,"head",(.107,1.628,sign*.028),(.007,.011,.007),"brown-black","hair",5.5,steps=4)
        f.run("sneaker-"+side,"foot-"+side,[(-.062,.032,.032,.049,3),(.026,.045,.045,.051,3),(.143,.031,.031,.051,4)],"cream","canvas-sneaker",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.134,.031,.031,.05,4),(.205,.018,.018,.035,3)],"mustard-flat","canvas-sneaker",rank+.1,zc=z)
    ch=decisions(("Ponytailed tourist in a cropped bolero holds a gold-framed phone.","Person mit Pferdeschwanz und kurzem Bolero hält ein goldgerahmtes Telefon."),("The rectangular screen and crescent pack offset the sweep of the ponytail.","Eckiges Display und halbmondförmiger Rucksack bilden das Gegengewicht zum geschwungenen Pferdeschwanz."),(f"{len(buttons)} jacket snaps are drawn.",f"{len(buttons)} Druckknöpfe sind gezeichnet."),("Individual fingers, phone text and pack stitching are omitted.","Einzelfinger, Telefondisplaytext und Rucksacknähte entfallen."))
    f.write(ch,ch,{"en":"A tourist portrait in three poster inks.","de":"Touristenporträt in drei Plakatdruckfarben."} if s==50 else None)


if __name__=="__main__":
    snapshot(50,.005,.098,[1.12,1.23,1.34],4)
    snapshot(100,.007,.099,[1.19,1.32],3)
    snapshot(200,.012,.102,[],2)
    snapshot(500,.022,.104,[],1)
