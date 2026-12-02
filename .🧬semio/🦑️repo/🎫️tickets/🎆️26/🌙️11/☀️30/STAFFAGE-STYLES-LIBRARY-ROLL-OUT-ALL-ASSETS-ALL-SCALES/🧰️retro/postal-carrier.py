"""✉️ Walking postman with a brass-buttoned jacket and a fold-over mail pouch."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-10-study"
SLUG="postal-carrier"


def post(s,buttons,stamp,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    coat="teal" if s==50 else "teal-flat"
    f.stack("canvas-pouch","satchel",[(.783,-.007,.17,.061,4),(.856,-.006,.194,.071,4),(1.052,-.007,.194,.071,4)],"burnt-orange-flat","satchel-canvas",5.5,zc=-.262)
    f.stack("pouch-flap","satchel",[(.902,-.012,.154,.019,3),(1.048,-.008,.19,.021,4)],"mustard-flat","satchel-canvas",5.6,zc=-.325)
    f.path("pouch-strap","satchel",[(.146,1.04,-.247,.018),(.081,1.341,-.168,.021),(.003,1.483,-.139,.021),(-.088,1.328,-.187,.02),(-.156,1.04,-.249,.018)],"burnt-orange-flat","satchel-canvas",5.4,slender=True)
    f.slab("envelope","letter",[(-.039,.739),(.173,.705),(.197,.814),(-.017,.852)],-.225,-.218,"cream","paper",7.5,role="detail")
    if s<=200:
        f.slab("stamp","letter",[(.147,.793),(.176,.788),(.181,.816),(.15,.82)],-.227,-.224,"burnt-orange-flat","paper",7.6)
    if stamp:
        f.path("envelope-fold","letter",[(-.015,.838,-.226,.005),(.077,.77,-.226,.005),(.187,.805,-.226,.005)],"mustard-flat","paper",7.6,slender=True)
    f.stack("service-trousers","pelvis",[(.842,-.016,.115,.143,3),(1.075,-.014,.115,.149,3)],"brown-black","service-trouser",3)
    f.stack("waist","lumbar",[(.981,-.015,.129,.153,4),(1.26,-.015,.126,.165,3)],coat,"service-coat",4)
    f.stack("tunic","torso",[(1.225,-.009,.127,.164,3),(1.464,-.005,.139,.195,3),(1.532,-.003,.093,.162,3),(1.565,.002,.065,.09,3)],coat,"service-coat",4)
    for i,y in enumerate(buttons):
        f.orb("brass-button-"+str(i),"torso",(.126,y,.014),(.009,.015,.015),"mustard-flat","service-coat",4.4,steps=4)
    f.turned("neck","neck",taper(.122,.046,.039,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.021,1.673,0),(.096,.117,.077),"cream","skin",5,role="detail",steps=n+3)
    f.stack("service-cap","head",[(1.715,.004,.106,.084,3),(1.768,-.009,.115,.099,3),(1.806,-.022,.075,.061,3)],"teal-flat","service-coat",5.4)
    f.stack("cap-bill","head",[(1.71,.064,.095,.073,3),(1.726,.064,.094,.074,3)],"brown-black","service-coat",5.3)
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.437,.081,.059,"brown-black","service-trouser"),("shank",.425,.061,.041,"brown-black","service-trouser"),
            ("arm",.333,.074,.053,coat,"service-coat"),("forearm",.266,.055,.038,coat,"service-coat"),("hand",.165,.043,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.turned("gold-cuff-"+side,"forearm-"+side,[(.222,0),(.222,.043),(.251,.042),(.251,0)],"mustard-flat","service-coat",rank+.15)
            f.orb("eye-"+side,"head",(.105,1.693,sign*.028),(.009,.012,.008),"brown-black","skin",5.2,steps=3)
        f.run("shoe-"+side,"foot-"+side,[(-.07,.037,.037,.053,3),(.019,.051,.051,.056,3),(.17,.034,.034,.054,3)],"burnt-orange-flat","leather-shoe",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.159,.033,.033,.054,3),(.236,.02,.02,.034,3)],"burnt-orange-flat","leather-shoe",rank+.1,zc=z)
    ch=decisions(("Uniformed carrier with peaked cap, oversized mailbag and stamped envelope.","Uniformierte Zustellperson mit Schirmmütze, grosser Posttasche und frankiertem Brief."),("The satchel drops from the right shoulder past the tunic hem.","Die Tasche hängt von der rechten Schulter bis unter den Jackensaum."),(f"{len(buttons)} brass buttons punctuate the teal coat.",f"{len(buttons)} Messingknöpfe gliedern die petrolfarbene Jacke."),("Address lettering, stitching and individual fingers are omitted.","Adressschrift, Nähte und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"A postal-service advertisement with gold insignia and terracotta canvas.","de":"Postreklame mit goldenen Abzeichen und terrakottafarbenem Segeltuch."} if s==50 else None)


if __name__=="__main__":
    post(50,[1.286,1.358,1.43],True,4)
    post(100,[1.307,1.423],False,3)
    post(200,[1.366],False,2)
    post(500,[],False,1)
