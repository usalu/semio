"""🎧 A varsity-jacket listener beneath padded studio headphones."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-13-study"
SLUG="teenager-with-headphones"


def varsity(s,n,ribs,bars):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("denim-yoke","pelvis",[(.783,-.019,.113,.139,3),(.93,-.023,.109,.133,4)],"brown-black","denim",3)
    f.stack("varsity-jacket","torso",[(.906,-.026,.117,.14,4),(1.004,-.027,.127,.148,4),(1.288,-.029,.13,.166,3),(1.412,-.022,.088,.131,3)],"teal-flat","fleece-sweatshirt",3.3)
    for i,y in enumerate(ribs):
        f.stack("ribbed-hem-"+str(i),"torso",[(y,-.026,.121,.143,4),(y+.016,-.026,.121,.143,4)],"mustard-flat","fleece-sweatshirt",3.4)
    if s<=100:
        f.orb("letter-patch","torso",(.096,1.279,.055),(.012,.036,.03),"mustard-flat","fleece-sweatshirt",3.5,steps=4)
    f.turned("neck","neck",taper(.099,.045,.039,n=n),"cream","skin",3.5,role="detail")
    f.orb("face","head",(.021,1.567,0),(.096,.108,.073),"cream","skin",4,role="detail",steps=n+3)
    f.stack("mop-top","head",[(1.578,-.008,.081,.075,3),(1.617,.01,.101,.08,3),(1.662,.004,.082,.067,3),(1.685,-.012,.045,.04,2)],"brown-black","hair",4.4)
    f.path("padded-arch","head",[(.003,1.566,-.089,.01),(.003,1.636,-.077,.012),(.003,1.68,-.046,.012),(.003,1.687,0,.012),(.003,1.68,.046,.012),(.003,1.636,.077,.012),(.003,1.566,.089,.01)],"mustard-flat","headphone-polymer",4.6,slender=True)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2.7 if sign>0 else 6
        f.orb("cushion-"+side,"head",(.002,1.558,z),(.041,.049,.021),red,"headphone-polymer",4.7,steps=n+4)
        if s<=200:
            f.orb("earplate-"+side,"head",(.002,1.558,.104*sign),(.028,.036,.012),"mustard-flat","headphone-polymer",4.8,steps=n+3)
        for part,end,base,finish,ink,mat in [("thigh",.414,.083,.061,"brown-black","denim"),("shank",.407,.062,.047,"brown-black","denim"),("arm",.315,.066,.053,red,"fleece-sweatshirt"),("forearm",.247,.052,.034,red,"fleece-sweatshirt"),("hand",.176,.037,.021,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        z=.082*sign
        f.run("high-top-"+side,"foot-"+side,[(-.055,.046,.045,.045,4),(.008,.066,.065,.054,4),(.15,.032,.031,.047,4)],"mustard-flat","canvas-sneaker",rank,zc=z)
        f.run("rubber-tip-"+side,"toe-"+side,[(.143,.031,.03,.046,4),(.204,.022,.021,.036,3)],"cream","canvas-sneaker",rank+.15,zc=z,role="detail")
    f.slab("portable-player","phone",[(0,-.029),(.009,-.035),(.149,-.035),(.154,-.027),(.154,.026),(.148,.034),(.007,.034),(0,.028)],-.128,-.118,red,"phone-glass-metal",7,world=False)
    f.slab("dark-glass","phone",[(.016,-.028),(.137,-.028),(.137,.027),(.016,.027)],-.118,-.116,"brown-black","phone-glass-metal",7.1,world=False)
    for i,h in enumerate(bars):
        w=-.019+.013*i
        f.slab("meter-"+str(i),"phone",[(.034,w),(.034+h,w),(.034+h,w+.006),(.034,w+.006)],-.116,-.115,"mustard-flat","phone-glass-metal",7.2,world=False)
    ch=decisions(("Teenager in a letter jacket monitors a pocket player through padded headphones.","Jugendliche Person mit Collegejacke hört über gepolsterte Kopfhörer einen Taschenplayer."),("The gold arch follows the head nod while the handset follows the wrist.","Der goldene Bügel folgt dem Kopfnicken und der Player dem Handgelenk."),(f"{len(ribs)} ribbed bands and {len(bars)} meter bars remain.",f"{len(ribs)} Bündchenstreifen und {len(bars)} Pegelbalken bleiben sichtbar."),("Hair strands and headphone grille perforations are omitted.","Haarsträhnen und Lochung des Hörergitters entfallen."))
    f.write(ch,ch,{"en":"Varsity jacket, padded headphones and pocket music player.","de":"Collegejacke, gepolsterte Kopfhörer und Taschenplayer."} if s==50 else None)


if __name__=="__main__":
    varsity(50,4,[.918,.949],[.029,.044,.058,.032])
    varsity(100,3,[.936],[.032,.053])
    varsity(200,2,[.934],[])
    varsity(500,1,[],[])
