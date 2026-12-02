"""🧶 Maternity knit with a curved yoke and a side-swept bob."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-10-study"
SLUG="pregnant-person"


def knit(s,rounded,knots,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    jersey="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("hip","pelvis",[(.789,-.015,.113,.154,3),(.993,-.014,.117,.161,3)],"teal-flat","stretch-leggings",3)
    f.stack("knitted-hem","lumbar",[(.819,-.049,.151,.194,3),(.872,-.048,.151,.198,3),(1.173,-.018,.142,.169,3)],jersey,"knit-wool-sweater",4)
    f.stack("round-yoke","torso",[(1.097,.013,.162,.178,3),(1.209,.033,.17,.179,3),(1.354,-.003,.145,.179,3),(1.436,-.017,.087,.127,2)],jersey,"knit-wool-sweater",4.1)
    f.orb("draped-belly","belly",(.093,1.036,0),(rounded,.178,.182),jersey,"knit-wool-sweater",4.2,steps=n+5)
    f.stack("ribbed-neckline","torso",[(1.41,-.016,.087,.104,3),(1.469,-.016,.073,.078,3)],"mustard-flat","knit-wool-sweater",4.4)
    for i,z in enumerate(knots):
        f.orb("yoke-dot-"+str(i),"torso",(.124,1.321+abs(z)*.21,z),(.011,.013,.015),"mustard-flat","knit-wool-sweater",4.6,steps=4)
    f.turned("neck","neck",taper(.103,.045,.04,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.021,1.574,0),(.091,.11,.073),"cream","skin",5,role="detail",steps=n+3)
    f.stack("swept-bob","head",[(1.468,-.051,.045,.081,3),(1.578,-.036,.058,.089,3),(1.652,.008,.102,.087,3),(1.699,-.02,.051,.056,3)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.413,.083,.061,"teal-flat","stretch-leggings"),("shank",.403,.06,.038,"teal-flat","stretch-leggings"),
            ("arm",.311,.069,.054,jersey,"knit-wool-sweater"),("forearm",.244,.055,.038,jersey,"knit-wool-sweater"),("hand",.165,.04,.022,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        if s<=100:
            f.turned("rib-cuff-"+side,"forearm-"+side,[(.197,0),(.197,.045),(.244,.044),(.244,0)],"mustard-flat","knit-wool-sweater",rank+.15)
            f.orb("eye-"+side,"head",(.104,1.595,.028*sign),(.009,.013,.008),"brown-black","skin",5.4,steps=3)
        f.stack("boot-shaft-"+side,"foot-"+side,[(.044,-.012,.059,.048,3),(.155,-.008,.052,.045,3)],"brown-black","leather-ankle-boot",rank,zc=z)
        f.run("vamp-"+side,"foot-"+side,[(-.07,.037,.037,.048,3),(.02,.047,.047,.054,4),(.136,.032,.032,.054,3)],"brown-black","leather-ankle-boot",rank+.1,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.123,.032,.032,.054,3),(.205,.018,.018,.039,3)],"brown-black","leather-ankle-boot",rank+.2,zc=z)
    ch=decisions(("Rounded rust knit with a mustard neckband above slim teal leggings.","Runder rostroter Pullover mit senfgelbem Kragen über schmaler petrolfarbener Leggings."),("The knitted belly moves with the abdominal joint and the hands follow their own arms.","Der gestrickte Bauch folgt dem Bauchgelenk, die Hände den jeweiligen Armen."),(f"{len(knots)} gold knots mark the yoke.",f"{len(knots)} goldene Knötchen markieren die Passe."),("Individual stitches, fingers and boot zips are omitted.","Einzelne Maschen, Finger und Stiefelreissverschlüsse entfallen."))
    f.write(ch,ch,{"en":"Maternity knitwear cut-out in vermilion and teal.","de":"Umstandsstrickmode als Scherenschnitt in Zinnober und Petrol."} if s==50 else None)


if __name__=="__main__":
    knit(50,.174,[-.09,-.045,0,.045,.09],4)
    knit(100,.174,[-.07,0,.07],3)
    knit(200,.177,[],2)
    knit(500,.181,[],1)
