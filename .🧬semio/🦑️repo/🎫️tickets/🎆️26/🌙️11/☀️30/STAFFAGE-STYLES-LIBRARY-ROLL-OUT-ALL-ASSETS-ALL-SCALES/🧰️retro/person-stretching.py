"""🏃 Track-club warm-up in a zip jacket, stirrup trousers and racing flats."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-08-study"
SLUG="person-stretching"


def athlete(s,track,shoe,marks,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.07}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("jacket-tail","lumbar",[(.941,-.018,.113,.139,3),(1.004,-.018,.118,.145,3),(1.179,-.019,.111,.154,3)],red,"training-fleece",4)
    f.stack("runner-jacket","torso",[(1.145,-.017,.12,.155,3),(1.365,-.017,.123,.187,3),(1.452,-.019,.088,.123,3)],red,"training-fleece",4)
    f.orb("turned-collar","torso",(-.078,1.421,0),(.077,.047,.107),"cream","training-fleece",4.2,steps=n+3)
    if s<=200:
        f.path("diagonal-flash","torso",[(.086,1.416,-.115,.018),(.111,1.354,-.035,.02),(.106,1.287,.09,.019)],"mustard-flat","training-fleece",4.5,slender=True)
    f.stack("track-seat","pelvis",[(.806,-.012,.108,.13,3),(.979,-.021,.106,.145,3)],"teal-flat","track-jersey",3)
    f.turned("neck","neck",taper(.109,.041,.039,n=n),"cream","skin",3.9)
    f.orb("head","head",(.021,1.614,0),(.087,.101,.072),"cream","skin",5,steps=n+3)
    f.stack("crew-cut","head",[(1.632,-.035,.041,.075,3),(1.68,-.003,.094,.079,3),(1.721,-.021,.056,.053,2)],"brown-black","hair",5.2)
    if s<=200:
        f.stack("sweatband","head",[(1.656,.005,.089,.082,3),(1.678,.003,.091,.083,3)],"mustard-flat","training-fleece",5.4)
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.079,track,"teal-flat","track-jersey"),("shank",.407,track,.038,"teal-flat","track-jersey"),
            ("arm",.31,.064,.043,red,"training-fleece"),("forearm",.25,.046,.032,red,"training-fleece"),
            ("hand",.164,.036,.022,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,4),flat=.76 if part=="hand" else 1)
        if s<=100:
            f.path("side-stripe-"+side,"thigh-"+side,[(.002,.886,z+sign*.076,.012),(.007,.687,z+sign*.069,.013),(.003,.506,z+sign*track,.012)],"cream","track-jersey",rank+.15,slender=True)
        for i,y in enumerate(marks):
            f.turned("ankle-band-"+side+str(i),"shank-"+side,[(y,0),(y,.044),(y+.018,.043),(y+.018,0)],"mustard-flat","cotton-sock",rank+.2)
        f.run("waffle-sole-"+side,"foot-"+side,[(-.06,.029,.029,shoe,4),(.008,.045,.045,shoe+.002,3),(.159,.033,.033,shoe,3)],"cream","running-shoe",rank,zc=z)
        f.run("racing-toe-"+side,"toe-"+side,[(.149,.033,.033,shoe,3),(.213,.015,.015,.032,2)],red,"running-shoe",rank+.1,zc=z)
        if s==50:
            f.orb("eye-"+side,"head",(.096,1.635,.028*sign),(.007,.011,.007),"brown-black","skin",5.5,steps=4)
    ch=decisions(("Track-club athlete catches one racing shoe behind the hip.","Beim Dehnen greift die Person einen Laufschuh hinter der Hüfte."),("The bright jacket anchors the lifted leg and the opposite arm.","Die helle Jacke bildet den Mittelpunkt zwischen angehobenem Bein und Gegenarm."),(f"{len(marks)} gold sock bands survive.",f"{len(marks)} goldene Sockenstreifen bleiben sichtbar."),("Individual laces, zipper teeth and fingers are omitted.","Einzelne Schnürsenkel, Reissverschlusszähne und Finger entfallen."))
    f.write(ch,ch,{"en":"Club warm-up in ochre and rust, with swept tapering limbs.","de":"Aufwärmtraining in Ocker und Rost mit konisch geschwungenen Gliedern."} if s==50 else None)


if __name__=="__main__":
    athlete(50,.055,.05,[.314,.35],4)
    athlete(100,.057,.052,[.337],3)
    athlete(200,.059,.055,[],2)
    athlete(500,.061,.057,[],1)
