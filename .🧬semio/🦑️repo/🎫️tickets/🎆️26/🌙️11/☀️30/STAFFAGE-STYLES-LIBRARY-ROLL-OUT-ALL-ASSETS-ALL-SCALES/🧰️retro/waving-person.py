"""👋 Waving figure with an articulated open palm and belted waist pouch."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-14-study"
SLUG="waving-person"


def hello(s,n,digits,pouch_lines):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("pleated-jeans","pelvis",[(.789,-.019,.113,.141,4),(.952,-.022,.114,.137,4)],"teal-flat","denim",3)
    f.stack("short-sweater","torso",[(.93,-.023,.116,.14,4),(1.073,-.025,.124,.149,4),(1.318,-.023,.132,.169,3),(1.437,-.016,.093,.132,3)],red,"fleece-sweatshirt",3.3)
    f.stack("canvas-belt","belt-bag",[(.908,-.001,.123,.14,4),(.937,-.001,.123,.14,4)],"brown-black","nylon-belt-bag",3.4)
    f.stack("waist-pouch","belt-bag",[(.878,.117,.023,.086,4),(.906,.129,.03,.113,4),(.974,.129,.03,.109,4),(.991,.121,.023,.093,4)],"mustard-flat","nylon-belt-bag",3.7)
    for i,y in enumerate(pouch_lines):
        f.path("pouch-piping-"+str(i),"belt-bag",[(.148,y,-.089,.004),(.157,y-.008,0,.005),(.148,y,.089,.004)],"brown-black","nylon-belt-bag",3.8,slender=True)
    f.turned("neck","neck",taper(.103,.045,.04,n=n),"cream","skin",3.6,role="detail")
    f.orb("face","head",(.021,1.598,0),(.098,.111,.075),"cream","skin",4,role="detail",steps=n+3)
    f.stack("side-sweep","head",[(1.608,-.018,.076,.074,3),(1.651,-.002,.099,.082,3),(1.694,-.006,.082,.071,3),(1.719,-.033,.043,.039,2)],"brown-black","hair",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.414,.082,.06,"teal-flat","denim"),("shank",.405,.063,.043,"teal-flat","denim"),("arm",.315,.066,.052,red,"fleece-sweatshirt"),("forearm",.248,.053,.035,red,"fleece-sweatshirt")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank)
        palm="hand-"+side
        f.limb("palm-"+side,palm,[(-.007,0,.022,.03,3),(.037,0,.036,.035,3),(.09,0,.037,.031,3),(.106,0,.031,.023,3)],"cream","skin",rank+.15,role="detail")
        for finger,length,radius in digits:
            bone=finger+"-proximal-"+side
            f.turned(finger+"-"+side,bone,taper(length,radius,radius*.7,tail=True,n=n),"cream","skin",rank+.2,role="detail")
        if s<=100:
            f.turned("wristband-"+side,"forearm-"+side,[(.214,0),(.214,.041),(.245,.039),(.245,0)],"mustard-flat","fleece-sweatshirt",rank+.1)
        z=.085*sign
        f.run("trainers-"+side,"foot-"+side,[(-.056,.04,.039,.045,4),(.012,.053,.052,.054,4),(.15,.03,.029,.049,4)],"brown-black","canvas-sneaker",rank,zc=z)
        f.run("sole-"+side,"toe-"+side,[(.141,.03,.029,.049,4),(.211,.021,.02,.036,3)],"cream","canvas-sneaker",rank+.15,zc=z,role="detail")
    ch=decisions(("Waving pedestrian in a rust sweatshirt with a gold belt pouch.","Winkende Person im rostroten Sweatshirt mit goldener Gürteltasche."),("The separated fingers ride the waving hand while the pouch follows the hips.","Die getrennten Finger folgen der winkenden Hand und die Tasche folgt der Hüfte."),(f"{len(digits)} finger shapes per hand and {len(pouch_lines)} pouch stripes remain.",f"{len(digits)} Fingerformen je Hand und {len(pouch_lines)} Taschenstreifen bleiben sichtbar."),("Skin creases and individual zip teeth are omitted.","Hautfalten und einzelne Reissverschlusszähne entfallen."))
    f.write(ch,ch,{"en":"Street greeting with an open palm and a bright crescent pouch.","de":"Strassengruss mit offener Hand und heller Halbmondtasche."} if s==50 else None)


if __name__=="__main__":
    hello(50,4,[("thumb",.055,.013),("index",.073,.01),("middle",.08,.011),("ring",.075,.01),("little",.06,.009)],[.939,.966])
    hello(100,3,[("thumb",.055,.014),("index",.073,.011),("middle",.08,.012),("ring",.075,.011),("little",.06,.01)],[.954])
    hello(200,2,[("thumb",.055,.015),("index",.075,.014),("ring",.075,.017)],[])
    hello(500,1,[("thumb",.056,.017),("middle",.077,.026)],[])
