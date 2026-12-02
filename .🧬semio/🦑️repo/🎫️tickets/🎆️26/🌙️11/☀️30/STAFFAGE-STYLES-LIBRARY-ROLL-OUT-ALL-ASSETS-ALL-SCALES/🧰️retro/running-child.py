"""🏃 Running child with a bouncing lunch pack and striped cotton jersey."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-11-study"
SLUG="running-child"


def dash(s,stripes,bag,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    top="burnt-orange" if s==50 else "burnt-orange-flat"
    f.limb("lunch-pack","pack",[(-.076,.06,.044,.085,3),(-.019,.060,bag,.10,4),(.111,.060,bag,.098,4),(.169,.058,.043,.083,3)],"mustard-flat","nylon-pack",3)
    if s<=200:
        f.limb("lunch-pack-flap","pack",[(.055,.102,.018,.088,3),(.128,.102,.019,.093,4),(.169,.067,.028,.078,3)],"teal-flat","nylon-pack",3.1)
    f.limb("shorts","pelvis",[(-.064,.002,.078,.099,3),(.078,0,.077,.102,3)],"teal-flat","cotton-short",3)
    f.limb("striped-tee","torso",[(-.054,0,.084,.099,3),(.204,0,.087,.121,3),(.258,.003,.071,.107,3),(.296,0,.046,.066,2)],top,"cotton-jersey",4)
    for i,at in enumerate(stripes):
        f.limb("gold-stripe-"+str(i),"torso",[(at,0,.09,.118,3),(at+.022,0,.09,.119,3)],"mustard-flat","cotton-jersey",4.2)
    f.turned("neck","neck",taper(.074,.036,.031,n=n),"cream","skin",4,role="detail")
    f.limb("face","head",[(-.051,-.002,.056,.054,2),(.031,-.005,.086,.073,2),(.111,0,.079,.069,2),(.136,.004,.046,.045,2)],"cream","skin",5,role="detail")
    f.limb("windswept-lock","head",[(.027,.049,.043,.063,3),(.096,.013,.088,.081,3),(.132,-.016,.083,.061,3),(.145,-.057,.029,.03,2)],"brown-black","hair",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        for part,end,base,finish in [("thigh",.257,.058,.044),("shank",.262,.043,.028),("arm",.187,.042,.032),("forearm",.147,.032,.021),("hand",.105,.026,.015)]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),"cream","skin",(rank,3,5),role="detail",flat=.74 if part=="hand" else 1)
        f.turned("short-leg-"+side,"thigh-"+side,taper(.108,.065,.057,n=n),"teal-flat","cotton-short",rank+.15)
        f.turned("shirt-sleeve-"+side,"arm-"+side,taper(.083,.047,.044,n=n),top,"cotton-jersey",rank+.15)
        if s<=100:
            f.turned("sock-"+side,"shank-"+side,[(.192,0),(.192,.036),(.262,.031),(.262,0)],"mustard-flat","cotton-sock",rank+.15)
        f.limb("trainer-"+side,"foot-"+side,[(-.036,-.024,.029,.036,3),(.018,-.021,.034,.04,4),(.101,-.032,.023,.04,3)],"teal-flat","canvas-sneaker",rank)
        f.limb("toe-"+side,"toe-"+side,[(-.007,.021,.021,.039,3),(.052,.012,.012,.026,3)],"burnt-orange-flat","canvas-sneaker",rank+.1)
    ch=decisions(("Child dashes across the page in a striped top with a bouncing lunch pack.","Das Kind rennt im Streifenshirt mit hüpfendem Proviantsack über das Blatt."),("The large head and small wedge trainers emphasise the running stride.","Der grosse Kopf und die kleinen keilförmigen Sportschuhe betonen den Laufschritt."),(f"{len(stripes)} broad jersey stripes remain.",f"{len(stripes)} breite Shirtstreifen bleiben sichtbar."),("Individual fingers, laces and pockets are omitted.","Einzelne Finger, Schnürsenkel und Taschen entfallen."))
    f.write(ch,ch,{"en":"Red, gold and petrol play clothes in a school-holiday poster.","de":"Spielkleidung in Rot, Gold und Petrol auf einem Ferienplakat."} if s==50 else None)


if __name__=="__main__":
    dash(50,[.048,.108,.168],.051,4)
    dash(100,[.069,.152],.052,3)
    dash(200,[.117],.052,2)
    dash(500,[],.052,1)
