"""🏭 Warehouse porter pulls a loaded hand truck with a gold timber pallet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-15-study"
SLUG="worker-with-pallet-jack"


def warehouse(s,n,x_bays,z_bays,tiers,bands):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    for side,sign in (("l",1),("r",-1)):
        z=.165*sign
        f.run("fork-"+side,"forks",[(-2.62,.061,.019,.063,5),(-2.53,.068,.029,.074,5),(-1.47,.07,.031,.075,5)],red,"painted-steel",2,zc=z)
        f.orb("load-roller-"+side,"pallet-jack",(-2.5,.041,z),(.042,.041,.039),"brown-black","polyurethane",2.3,steps=n+4)
        f.orb("steer-tyre-"+side,"pallet-jack",(-1.3,.1,sign*.044),(.101,.099,.034),"brown-black","polyurethane",2.4,steps=n+5)
    f.stack("lifting-pump","pallet-jack",[(.164,-1.301,.102,.083,4),(.274,-1.312,.078,.073,4),(.431,-1.314,.062,.059,3)],"teal-flat","painted-steel",2.5)
    f.path("tiller-shaft","tiller",[(-1.3,.279,0,.019),(-1.3,1.061,0,.019)],red,"painted-steel",2.7,slender=True)
    for side,sign in (("l",1),("r",-1)):
        f.path("tiller-bow-"+side,"tiller",[(-1.3,1.04,sign*.013,.015),(-1.3,1.099,sign*.098,.016),(-1.3,1.199,sign*.169,.016)],red,"painted-steel",2.7,slender=True)
    f.path("cross-grip","tiller",[(-1.3,1.2,-.186,.019),(-1.3,1.2,.186,.019)],"brown-black","painted-steel",2.8,slender=True)
    for i,x in enumerate((-2.596,-2.075,-1.552)):
        f.stack("pallet-bearer-"+str(i),"load",[(.018,x,.075,.397,9),(.104,x,.075,.397,9)],"mustard-flat","spruce-pallet",2.3)
    for i,z in enumerate((-.316,-.157,0,.157,.316)):
        f.stack("deck-slat-"+str(i),"load",[(.1,-2.075,.599,.073,12),(.145,-2.075,.599,.073,12)],"mustard-flat","spruce-pallet",2.4,zc=z)
    for i,(x,dx) in enumerate(x_bays):
        for j,(z,dz) in enumerate(z_bays):
            for k,(bottom,top) in enumerate(tiers):
                ink=("mustard-flat","burnt-orange-flat","teal-flat")[(i+j+2*k)%3]
                f.stack(f"carton-{i}-{j}-{k}","load",[(bottom,x,dx,dz,10),(top,x,dx,dz,10)],ink,"wrapped-cartons",2.7+k*.1,zc=z)
    for i,x in enumerate(bands):
        f.stack("load-binding-"+str(i),"load",[(.145,x,.018,.391,10),(.995,x,.018,.391,10)],"brown-black","wrapped-cartons",3.1)
    f.stack("workwear-yoke","pelvis",[(.826,-.016,.115,.145,4),(1.023,-.017,.118,.15,4)],"brown-black","cotton-workwear",3)
    f.stack("high-vis-coat","torso",[(.975,-.018,.123,.149,4),(1.178,-.02,.13,.159,4),(1.429,-.014,.14,.181,3),(1.527,-.01,.096,.148,3)],red,"hivis-softshell",3.3)
    if s<=200:
        f.stack("high-vis-band","torso",[(1.225,-.019,.136,.164,4),(1.274,-.019,.136,.164,4)],"mustard-flat","hivis-softshell",3.5)
    f.turned("neck","neck",taper(.103,.047,.041,n=n),"cream","skin",3.6,role="detail")
    f.orb("face","head",(.021,1.704,0),(.103,.114,.077),"cream","skin",4,role="detail",steps=n+3)
    f.stack("dock-cap","head",[(1.725,.008,.109,.082,3),(1.767,.008,.116,.084,3),(1.799,-.002,.08,.07,3),(1.82,-.021,.042,.044,2)],"teal-flat","wool-cap",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.445,.087,.064,"brown-black","cotton-workwear"),("shank",.434,.066,.046,"brown-black","cotton-workwear"),("arm",.338,.069,.056,red,"hivis-softshell"),("forearm",.266,.057,.039,red,"hivis-softshell"),("hand",.188,.044,.026,"mustard-flat","fabric-glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,flat=.74 if part=="hand" else 1)
        z=.095*sign
        f.run("warehouse-boot-"+side,"foot-"+side,[(-.063,.044,.043,.05,4),(.014,.064,.063,.056,4),(.182,.031,.03,.053,3)],"brown-black","leather-work-boot",rank,zc=z)
        f.run("warehouse-cap-"+side,"toe-"+side,[(.171,.031,.03,.052,4),(.253,.021,.02,.038,3)],"teal-flat","leather-work-boot",rank+.15,zc=z)
    ch=decisions(("Warehouse porter in a rust coat pulls a petrol pump truck and block-coloured parcels.","Lagerkraft im rostroten Mantel zieht einen petrolfarbenen Hubwagen mit farbigen Paketen."),("The wheeled pump, tiller and pallet load follow separate joints through pumping and travel.","Hydraulik, Deichsel und Palettenladung folgen beim Pumpen und Fahren eigenen Gelenken."),(f"{len(x_bays)*len(z_bays)*len(tiers)} carton blocks and {len(bands)} retaining straps remain.",f"{len(x_bays)*len(z_bays)*len(tiers)} Paketblöcke und {len(bands)} Spannbänder bleiben sichtbar."),("Wrap creases and hydraulic fittings are omitted.","Folienfalten und Hydraulikverschraubungen entfallen."))
    f.write(ch,ch,{"en":"Warehouse scene with a timber pallet, coloured cases and a rust tiller.","de":"Lagerszene mit Holzpalette, farbigen Kartons und rostroter Deichsel."} if s==50 else None)


if __name__=="__main__":
    warehouse(50,4,[(-2.467,.193),(-2.075,.193),(-1.683,.193)],[(-.196,.193),(.196,.193)],[(.147,.564),(.57,.991)],[-2.401,-1.747])
    warehouse(100,3,[(-2.369,.292),(-1.781,.292)],[(-.196,.193),(.196,.193)],[(.147,.565),(.57,.991)],[-2.376,-1.771])
    warehouse(200,2,[(-2.369,.292),(-1.781,.292)],[(0,.389)],[(.147,.565),(.57,.991)],[-2.05])
    warehouse(500,1,[(-2.075,.59)],[(0,.39)],[(.147,.992)],[-2.05])
