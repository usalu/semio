"""🧳 Station traveller pulling a ribbed teal suitcase."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-14-study"
SLUG="traveller-with-rolling-suitcase"


def platform(s,n,ribs,buttons):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("ribbed-luggage","suitcase",[(.036,-.748,.093,.173,4),(.07,-.747,.115,.194,5),(.547,-.747,.115,.194,5),(.587,-.747,.099,.177,4)],"teal-flat","polycarbonate",2,zc=.225)
    for i,z in enumerate(ribs):
        f.stack("rib-"+str(i),"suitcase",[(.096,-.855,.009,.009,3),(.531,-.855,.009,.009,3)],"mustard-flat","polycarbonate",2.3,zc=z)
    for side,z,w in (("l",.343,.397),("r",.107,.053)):
        f.path("handle-rail-"+side,"suitcase",[(-.628,.529,z,.01),(-.628,1.023,z,.009)],"cream","aluminium-tube",2.3,role="detail",slender=True)
        f.wheel("case-wheel-"+side,"case-wheels",.039,0,w-.014,w+.014,"brown-black","nylon-wheel",2.2,n=20)
        if s<=100:
            f.stack("case-foot-"+side,"suitcase",[(0,-.827,.017,.016,3),(.047,-.827,.022,.021,3)],"brown-black","polycarbonate",2.2,zc=w)
    f.path("pull-grip","suitcase",[(-.632,1.023,.091,.017),(-.632,1.025,.36,.017)],"brown-black","polycarbonate",2.4,slender=True)
    f.stack("mac-skirt","pelvis",[(.702,-.019,.134,.173,4),(.857,-.014,.14,.176,4),(1.095,-.009,.12,.153,4)],"mustard-flat","wool-coat",3)
    f.stack("mac-body","torso",[(1.063,-.011,.127,.153,4),(1.304,-.009,.142,.173,4),(1.49,-.007,.142,.198,3),(1.584,-.004,.095,.154,3)],"mustard-flat","wool-coat",3.3)
    for i,y in enumerate(buttons):
        f.orb("coat-toggle-"+str(i),"torso",(.125,y,-.021),(.012,.009,.021),"brown-black","wool-coat",3.5,steps=4)
    f.stack("rust-scarf","neck",[(1.524,.009,.079,.094,3),(1.568,.008,.083,.086,3),(1.622,.006,.064,.067,3)],red,"wool-scarf",4)
    f.orb("face","head",(.021,1.718,0),(.103,.116,.077),"cream","skin",4.2,role="detail",steps=n+3)
    f.stack("parted-hair","head",[(1.729,-.02,.083,.079,3),(1.776,-.004,.103,.081,3),(1.82,-.006,.082,.071,3),(1.842,-.014,.041,.045,2)],"brown-black","hair",4.4)
    f.stack("shoulder-bag","bag",[(.85,-.011,.139,.034,4),(.891,-.01,.162,.048,4),(1.07,-.01,.158,.044,4)],red,"leather-bag",5.5,zc=-.251)
    f.path("bag-sling-back","bag",[(-.145,1.065,-.25,.011),(-.082,1.437,-.165,.013),(-.034,1.543,-.144,.014)],"brown-black","leather-bag",5.6,slender=True)
    f.path("bag-sling-crown","bag",[(-.034,1.543,-.144,.014),(.044,1.545,-.145,.014)],"brown-black","leather-bag",5.6,slender=True)
    f.path("bag-sling-front","bag",[(.044,1.545,-.145,.014),(.088,1.397,-.177,.013),(.14,1.079,-.251,.012)],"brown-black","leather-bag",5.6,slender=True)
    for side,sign in (("l",1),("r",-1)):
        rank=2.8 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.445,.084,.063,"brown-black","wool-trouser"),("shank",.434,.064,.045,"brown-black","wool-trouser"),("arm",.338,.071,.056,"mustard-flat","wool-coat"),("forearm",.266,.057,.039,"mustard-flat","wool-coat"),("hand",.164,.041,.024,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.73 if part=="hand" else 1)
        z=.091*sign
        f.run("oxford-"+side,"foot-"+side,[(-.059,.045,.044,.048,4),(.014,.059,.058,.056,4),(.17,.032,.031,.051,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("wingtip-"+side,"toe-"+side,[(.163,.031,.03,.051,4),(.238,.022,.021,.036,3)],"burnt-orange-flat","leather-shoe",rank+.15,zc=z)
    ch=decisions(("Rail traveller in a gold mac pulls a ribbed petrol case.","Bahnreisende Person im goldenen Mantel zieht einen gerippten petrolfarbenen Koffer."),("Two handle rails, working wheels and a shoulder satchel describe the load.","Zwei Griffschienen, laufende Rollen und eine Schultertasche zeigen das Gepäck."),(f"{len(ribs)} case ribs and {len(buttons)} toggle buttons remain.",f"{len(ribs)} Kofferrippen und {len(buttons)} Knebelknöpfe bleiben sichtbar."),("Luggage labels and coat stitching are omitted.","Kofferetiketten und Mantelnähte entfallen."))
    f.write(ch,ch,{"en":"Railway concourse figure with enamel hard-shell luggage.","de":"Bahnhofsszene mit emailliertem Hartschalenkoffer."} if s==50 else None)


if __name__=="__main__":
    platform(50,4,[.088,.143,.198,.253,.308,.363],[1.135,1.242,1.35])
    platform(100,3,[.105,.184,.263,.342],[1.2,1.325])
    platform(200,2,[.148,.3],[])
    platform(500,1,[],[])
