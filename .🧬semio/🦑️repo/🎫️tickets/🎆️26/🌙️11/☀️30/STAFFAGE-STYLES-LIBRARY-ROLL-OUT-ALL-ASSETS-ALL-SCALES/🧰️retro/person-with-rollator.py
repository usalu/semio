"""🛞 A red tubular walker with whitewall wheels and a mustard shopping tote."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-09-study"
kit.RANGE={50:(20,75),100:(75,130),200:(130,250),500:(250,1000)}
SLUG="person-with-rollator"


def walker(s,tube,tread,pins,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    coat="teal" if s==50 else "teal-flat"
    for side,sign in (("l",1),("r",-1)):
        z=.235*sign;rank=2 if sign>0 else 6
        for end,x in (("rear",.19),("front",.71)):
            zz=.274*sign
            f.wheel("tyre-"+end+side,"wheel-"+end,.1,.1-tread,zz-.025,zz+.025,"brown-black","pu-tyre",rank,n=24)
            f.wheel("disc-"+end+side,"wheel-"+end,.105-tread,0,zz-.026,zz+.026,"mustard-flat","alu-red-paint",rank+.1,n=20)
            if s<=100:
                f.wheel("hubcap-"+end+side,"wheel-"+end,.029,0,zz-.03,zz+.03,"cream","nylon-grey",rank+.2,n=12)
        for tag,pts in [
            ("forward-stay",[(.30,.768),(.398,.646),(.512,.456),(.702,.105)]),
            ("rear-stay",[(.582,.523),(.466,.477),(.341,.316),(.195,.109)])]:
            f.path(tag+"-"+side,"frame",[(x,y,z,tube) for x,y in pts],"burnt-orange-flat","alu-red-paint",rank,slender=True)
        f.path("rubber-grip-"+side,"frame",[(.279,.778,z,.027),(.393,.77,z,.026)],"brown-black","rubber-grip",rank+.3,slender=True)
        if s<=200:
            f.path("brake-"+side,"frame",[(.302,.74,z,.014),(.347,.723,z,.013),(.373,.745,z,.013)],"cream","nylon-grey",rank+.2,slender=True)
        for part,end,base,finish,ink,mat in [
            ("thigh",.39,.076,.057,"brown-black","wool-trouser"),("shank",.389,.055,.038,"brown-black","wool-trouser"),("arm",.297,.071,.053,coat,"loden-wool"),("forearm",.232,.057,.038,coat,"loden-wool"),("hand",.151,.04,.02,"cream","skin-aged")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,4),role="detail" if part=="hand" else "body",flat=.74 if part=="hand" else 1)
        f.run("shoe-"+side,"foot-"+side,[(-.058,.031,.031,.048,3),(.019,.046,.046,.055,4),(.141,.029,.029,.054,3)],"burnt-orange-flat","leather-shoe",rank,zc=sign*.085)
        f.run("toe-"+side,"toe-"+side,[(.127,.029,.029,.054,3),(.195,.017,.017,.036,3)],"burnt-orange-flat","leather-shoe",rank+.1,zc=sign*.085)
    f.stack("bench","frame",[(.489,.487,.132,.231,4),(.526,.487,.131,.23,4)],"teal-flat","nylon-seat",4)
    f.stack("shopping-tote","frame",[(.308,.724,.049,.135,4),(.553,.73,.064,.156,4)],"mustard-flat","cotton-tote",4.2)
    if s<=200:
        f.path("bag-handle","frame",[(.726,.539,-.104,.017),(.734,.619,-.057,.018),(.736,.623,.059,.018),(.726,.539,.106,.017)],"brown-black","cotton-tote",4.3,slender=True)
    f.stack("skirt-hem","pelvis",[(.684,-.014,.133,.163,3),(.934,-.008,.115,.143,3)],coat,"loden-wool",3)
    f.stack("swing-coat","torso",[(.873,-.014,.135,.156,3),(1.252,-.015,.129,.179,3),(1.342,-.011,.092,.127,3)],coat,"loden-wool",4)
    f.turned("neck","neck",taper(.082,.043,.039,n=n),"cream","skin-aged",4)
    f.orb("face","head",(-.002,1.477,0),(.09,.109,.072),"cream","skin-aged",5,role="detail",steps=n+3)
    f.orb("silver-bob","head",(-.054,1.478,0),(.051,.095,.081),"cream","hair-white",5.1,role="detail",steps=n+2)
    f.stack("tilted-beret","head",[(1.538,-.009,.095,.084,3),(1.568,-.024,.112,.096,2),(1.606,-.047,.062,.047,2)],"burnt-orange-flat","wool-beret",5.6)
    for i,y in enumerate(pins):
        f.orb("button-"+str(i),"torso",(.113,y,.032),(.012,.012,.014),"mustard-flat","loden-wool",4.3,steps=4)
    ch=decisions(("Bereted shopper pushes a red four-wheel walker with a gold shopping bag.","Person mit Barett schiebt einen roten vierrädrigen Rollator mit goldener Einkaufstasche."),("The two pairs of wheels bracket the seat and the handlebars meet the hands.","Die beiden Radpaare rahmen den Sitz ein, die Griffe liegen unter den Händen."),(f"{len(pins)} brass buttons remain.",f"{len(pins)} Messingknöpfe bleiben sichtbar."),("Brake cables, thread and individual fingers are omitted.","Bremszüge, Nähgarn und einzelne Finger entfallen."))
    f.write(ch,ch,{"en":"A small red tubular walker beneath a teal swing coat and rust beret.","de":"Kleiner roter Rohrrahmenrollator unter petrolfarbenem Mantel und rostrotem Barett."} if s==50 else None)


if __name__=="__main__":
    walker(50,.016,.028,[1.06,1.15,1.24],4)
    walker(100,.021,.032,[1.12,1.23],3)
    walker(200,.029,.039,[],2)
    walker(500,.038,.049,[],1)
