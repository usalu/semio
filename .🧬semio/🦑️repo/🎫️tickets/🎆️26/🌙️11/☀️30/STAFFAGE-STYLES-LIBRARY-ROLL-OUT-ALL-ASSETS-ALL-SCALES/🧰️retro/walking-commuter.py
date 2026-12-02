"""🚶 Morning commuter in a swing coat with a brass-clasped dispatch bag."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-14-study"
SLUG="walking-commuter"


def rush(s,n,scarf_lines,clasps):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("swing-hem","pelvis",[(.688,-.014,.141,.174,4),(.812,-.015,.139,.17,4),(1.079,-.012,.12,.143,4)],red,"wool-coat",3)
    f.stack("raincoat","torso",[(1.038,-.012,.127,.148,4),(1.244,-.012,.139,.162,4),(1.431,-.01,.142,.197,3),(1.531,-.007,.106,.157,3)],red,"wool-coat",3.3)
    f.stack("folded-scarf","neck",[(1.522,-.006,.083,.091,3),(1.572,-.005,.091,.092,3),(1.622,-.006,.063,.071,3)],"mustard-flat","wool-scarf",4)
    f.slab("scarf-blade","torso",[(.066,1.551),(.105,1.477),(.143,1.328),(.137,1.243),(.12,1.273),(.098,1.413),(.057,1.513)],.014,.068,"mustard-flat","wool-scarf",4.1)
    for i,y in enumerate(scarf_lines):
        f.slab("scarf-bar-"+str(i),"torso",[(.12,y),(.136,y-.002),(.14,y+.008),(.121,y+.011)],.012,.069,"teal-flat","wool-scarf",4.2)
    f.orb("face","head",(.021,1.678,0),(.098,.115,.076),"cream","skin",4.2,role="detail",steps=n+3)
    f.stack("swept-fringe","head",[(1.672,-.023,.073,.078,3),(1.734,-.001,.103,.08,3),(1.777,-.008,.08,.07,3),(1.805,-.026,.041,.045,2)],"brown-black","hair",4.4)
    f.stack("dispatch-bag","bag",[(.831,-.008,.137,.032,5),(.866,-.008,.157,.046,5),(1.047,-.008,.152,.042,4)],"teal-flat","leather-bag",5.5,zc=-.244)
    f.slab("envelope-flap","bag",[(-.158,1.058),(.141,1.058),(.139,.994),(-.012,.914),(-.157,.995)],-.297,-.28,"mustard-flat","leather-bag",5.7)
    f.path("back-strap","bag",[(-.145,1.054,-.24,.014),(-.085,1.403,-.168,.014),(-.026,1.526,-.14,.014)],"brown-black","leather-bag",5.6,slender=True)
    f.path("strap-pad","bag",[(-.026,1.526,-.14,.014),(.044,1.519,-.144,.014)],"brown-black","leather-bag",5.6,slender=True)
    f.path("front-strap","bag",[(.044,1.519,-.144,.014),(.114,1.197,-.217,.014),(.142,1.054,-.242,.014)],"brown-black","leather-bag",5.6,slender=True)
    for i,x in enumerate(clasps):
        f.orb("latch-"+str(i),"bag",(x,.956,-.298),(.017,.018,.006),"brown-black","leather-bag",5.8,steps=4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.437,.084,.063,"teal-flat","wool-trouser"),("shank",.426,.064,.043,"teal-flat","wool-trouser"),("arm",.331,.069,.056,red,"wool-coat"),("forearm",.261,.055,.038,red,"wool-coat"),("hand",.165,.041,.024,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        z=.089*sign
        f.run("derby-"+side,"foot-"+side,[(-.06,.044,.043,.047,4),(.018,.056,.055,.054,4),(.17,.032,.031,.05,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("derby-toe-"+side,"toe-"+side,[(.16,.031,.03,.05,4),(.235,.023,.022,.035,3)],"brown-black","leather-shoe",rank+.15,zc=z)
    ch=decisions(("Morning commuter in a rust swing coat with a gold scarf and envelope satchel.","Pendelnde Person im rostroten Swingmantel mit goldenem Schal und Umschlagtasche."),("The coat flares over the stride and the satchel rides the shoulder.","Der Mantel schwingt über dem Schritt, die Tasche hängt an der Schulter."),(f"{len(scarf_lines)} scarf bars and {len(clasps)} bag latches remain.",f"{len(scarf_lines)} Schalstreifen und {len(clasps)} Taschenverschlüsse bleiben sichtbar."),("Strap stitching and shoe eyelets are omitted.","Gurtnähte und Schuhösen entfallen."))
    f.write(ch,ch,{"en":"Rush-hour figure with a graphic envelope flap and long scarf.","de":"Berufsverkehrsfigur mit grafischer Umschlagklappe und langem Schal."} if s==50 else None)


if __name__=="__main__":
    rush(50,4,[1.286,1.311,1.337],[-.046,.028])
    rush(100,3,[1.297,1.325],[-.009])
    rush(200,2,[1.311],[])
    rush(500,1,[],[])
