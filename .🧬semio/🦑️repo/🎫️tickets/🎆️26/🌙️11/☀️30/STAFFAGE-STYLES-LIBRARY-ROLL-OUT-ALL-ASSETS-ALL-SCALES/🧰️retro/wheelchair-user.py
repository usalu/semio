"""♿ Active chair rider in a knitted cap with sunburst-spoked wheels."""
from math import cos,sin,pi
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-15-study"
SLUG="wheelchair-user"


def propel(s,n,spokes,rim_segments):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    for side,sign in (("l",1),("r",-1)):
        z=.215*sign;w=.28*sign;rank=1.5 if sign>0 else 6
        f.wheel("tyre-"+side,"rear-wheel",.305,.278,w-.017,w+.017,"brown-black","rubber",rank,n=rim_segments)
        f.wheel("pushrim-"+side,"rear-wheel",.273,.26,.312*sign-.008,.312*sign+.008,"mustard-flat","aluminium",rank+.15,n=rim_segments)
        f.wheel("hub-"+side,"rear-wheel",.038,0,w-.017,w+.017,red,"aluminium",rank+.15,n=16)
        for i in range(spokes):
            a=2*pi*i/spokes
            f.path("spoke-"+side+str(i),"rear-wheel",[(.026*cos(a-.16),.305+.026*sin(a-.16),w,.005),(.282*cos(a),.305+.282*sin(a),w,.005)],"mustard-flat","aluminium",rank+.05,slender=True)
        f.wheel("castor-"+side,"castor",.068,.022,z-.014,z+.014,"brown-black","rubber",rank,n=20)
        f.path("side-frame-"+side,"frame",[(-.076,.483,z,.016),(.355,.477,z,.017),(.425,.397,z,.017),(.541,.099,z,.016)],"teal-flat","aluminium",rank-.15,slender=True)
        f.path("seat-brace-"+side,"frame",[(-.044,.18,z,.013),(.416,.337,z,.013)],"teal-flat","aluminium",rank-.15,slender=True)
        f.path("push-post-"+side,"frame",[(-.062,.422,z,.014),(-.132,.897,z,.015),(-.207,.903,z,.016)],red,"aluminium",rank-.05,slender=True)
    f.stack("seat","frame",[(.471,.154,.211,.202,4),(.521,.154,.215,.206,4),(.553,.158,.203,.196,4)],"mustard-flat","foam",2.4)
    f.stack("backrest","frame",[(.53,-.075,.019,.212,5),(.855,-.094,.019,.216,5)],"teal-flat","foam",2.5)
    f.stack("foot-pan","frame",[(.09,.604,.112,.166,5),(.105,.604,.112,.166,5)],"teal-flat","aluminium",3)
    f.stack("seat-jeans","pelvis",[(.536,.075,.106,.133,4),(.697,.048,.118,.139,3)],"teal-flat","denim",3.1)
    f.stack("fleece","torso",[(.67,.029,.119,.144,4),(.866,-.01,.131,.15,4),(1.073,-.049,.135,.172,3),(1.175,-.073,.092,.139,3)],red,"fleece",3.3)
    f.turned("neck","neck",taper(.117,.047,.041,n=n),"cream","skin",3.5,role="detail")
    f.orb("face","head",(-.06,1.31,0),(.103,.111,.077),"cream","skin",4,role="detail",steps=n+3)
    f.stack("knit-cap","head",[(1.351,-.071,.101,.082,3),(1.384,-.075,.105,.087,3),(1.423,-.083,.076,.068,2),(1.44,-.093,.037,.039,2)],"mustard-flat","knit-wool",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 5.7
        for part,end,base,finish,ink,mat in [("thigh",.426,.087,.063,"teal-flat","denim"),("shank",.431,.065,.044,"teal-flat","denim"),("arm",.324,.067,.053,red,"fleece"),("forearm",.256,.055,.036,red,"fleece"),("hand",.181,.041,.025,"brown-black","leather-glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,flat=.74 if part=="hand" else 1)
        z=.088*sign
        f.run("sneaker-"+side,"foot-"+side,[(.526,.16,.045,.047,4),(.568,.162,.055,.054,4),(.706,.137,.03,.052,3)],"brown-black","canvas-sneaker",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.688,.135,.032,.05,4),(.78,.133,.024,.036,3)],"cream","canvas-sneaker",rank+.15,zc=z,role="detail")
    ch=decisions(("Rider in a rust fleece propels a petrol chair with gold pushrims.","Person im rostroten Fleece treibt einen petrolfarbenen Rollstuhl mit goldenen Greifreifen an."),("The separate castors, main tyres and pushrims follow their own rotations.","Lenkrollen, Hinterradreifen und Greifreifen folgen ihren eigenen Drehungen."),(f"{spokes} sunburst spokes per wheel remain.",f"{spokes} strahlenförmige Speichen pro Rad bleiben sichtbar."),("Nipples, valve caps and upholstery seams are omitted.","Speichennippel, Ventilkappen und Polsternähte entfallen."))
    f.write(ch,ch,{"en":"Active chair with gold sunburst wheels and matching knit cap.","de":"Aktivrollstuhl mit goldenen Strahlenrädern und passender Strickmütze."} if s==50 else None)


if __name__=="__main__":
    propel(50,4,16,48)
    propel(100,3,12,36)
    propel(200,2,8,28)
    propel(500,1,5,20)
