"""☂️ Scalloped eight-gore parasol, articulated at every canopy fold."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-09-study"
SLUG="person-with-umbrella"


def drizzle(s,thickness,shaft,scallop,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    coat="teal" if s==50 else "teal-flat"
    colours=["burnt-orange-flat","mustard-flat","burnt-orange-flat","cream","burnt-orange-flat","mustard-flat","burnt-orange-flat","cream"]
    for i,sector in enumerate(["front","front-l","l","back-l","back","back-r","r","front-r"]):
        for j,(at,end) in enumerate([(.561,.528),(.529,.518),(.519,.528),(.529,.559)]):
            bone="pleat-"+sector+"-"+str(j+1)
            edge=[(.002,0),(at,0),((at+end)/2+scallop,-.05),(end,-.101)] if s<=200 else [(.002,0),(at,0),(end,-.104)]
            f.board("silk-"+sector+"-"+str(j+1),bone,edge,-thickness,thickness,colours[i],"umbrella-fabric",8+i*.01,role="detail" if colours[i]=="cream" else "body")
        if s<=100:
            f.turned("spoke-"+sector,"rib-"+sector,[(.008,0),(.008,.005),(.552,.004),(.552,0)],"brown-black","umbrella-metal",7.8)
    f.turned("stick","umbrella",[(.046,0),(.046,shaft),(.84,shaft),(.84,0)],"brown-black","umbrella-metal",7.5)
    f.turned("finial","umbrella",[(.785,0),(.785,.019),(.815,.021),(.843,.006),(.843,0)],"mustard-flat","umbrella-metal",8.6)
    f.path("crook","umbrella",[(0,-.209,-.199,.019),(0,-.093,-.199,.019),(.022,-.057,-.199,.018),(.057,-.053,-.199,.018),(.079,-.083,-.199,.017)],"mustard-flat","umbrella-handle",7.4,slender=True)
    f.stack("coat-skirt","pelvis",[(-.221,-.018,.137,.175,3),(.039,-.012,.12,.15,3),(.11,-.016,.115,.149,3)],coat,"rain-shell",3)
    f.stack("rain-shell","torso",[(.061,-.012,.13,.155,3),(.427,-.019,.133,.188,3),(.511,-.018,.099,.172,3),(.564,-.019,.064,.085,3)],coat,"rain-shell",4)
    if s<=200:
        f.orb("turned-collar","torso",(-.068,.514,0),(.083,.053,.12),"mustard-flat","rain-shell",4.2,steps=n+2)
    f.turned("neck","neck",taper(.108,.045,.039,n=n),"cream","skin",4,role="detail")
    f.orb("face","head",(.005,.68,0),(.095,.111,.075),"cream","skin",5,role="detail",steps=n+3)
    f.stack("pencil-bob","head",[(.622,-.06,.039,.078,3),(.711,-.023,.081,.084,3),(.773,-.005,.089,.079,3),(.8,-.028,.051,.056,3)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        z=.088*sign;rank=2 if sign>0 else 6
        for part,end,base,finish,ink,mat in [
            ("thigh",.422,.083,.061,"burnt-orange-flat","cotton-clothing"),("shank",.419,.061,.041,"burnt-orange-flat","cotton-clothing"),
            ("upper-arm",.316,.071,.053,coat,"rain-shell"),("forearm",.251,.054,.038,coat,"rain-shell"),("hand",.168,.041,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,(rank,3,5),role="detail" if part=="hand" else "body",flat=.74 if part=="hand" else 1)
        if s<=100:
            f.orb("eye-"+side,"head",(.089,.703,.029*sign),(.009,.013,.008),"brown-black","skin",5.4,steps=3)
            f.turned("boot-top-"+side,"shank-"+side,[(.271,0),(.271,.058),(.419,.047),(.419,0)],"brown-black","leather-shoe",rank+.2)
        f.run("shoe-"+side,"foot-"+side,[(-.069,-.888,.037,.053,3),(.012,-.877,.048,.057,3),(.14,-.892,.033,.055,4)],"brown-black","leather-shoe",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.128,-.892,.033,.055,3),(.221,-.907,.018,.036,3)],"brown-black","leather-shoe",rank+.1,zc=z)
    ch=decisions(("Eight colour gores crown a flared teal raincoat.","Acht farbige Schirmsegmente krönen einen ausgestellten petrolfarbenen Regenmantel."),("The scalloped silks span eight ribs while the gold crook sits in the right hand.","Die geschweiften Stoffbahnen spannen über acht Streben, der goldene Hakengriff liegt in der rechten Hand."),("Four hinged panels per gore preserve the opening and closing silhouette.","Vier gelenkige Felder pro Segment erhalten die Silhouette beim Öffnen und Schliessen."),("Rain streaks, rivets, finger joints and seam stitching are omitted.","Regenschlieren, Nieten, Fingergelenke und Nahtstiche entfallen."))
    f.write(ch,ch,{"en":"Scalloped poster parasol in alternate rust, cream and gold panels.","de":"Geschweifter Plakatschirm mit abwechselnd rostroten, cremefarbenen und goldenen Feldern."} if s==50 else None)


if __name__=="__main__":
    drizzle(50,.001,.012,.008,4)
    drizzle(100,.002,.016,.006,3)
    drizzle(200,.003,.022,.004,2)
    drizzle(500,.005,.028,0,1)
