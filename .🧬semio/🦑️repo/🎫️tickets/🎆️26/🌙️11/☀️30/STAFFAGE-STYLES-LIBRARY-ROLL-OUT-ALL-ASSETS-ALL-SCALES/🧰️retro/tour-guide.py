"""🚩 City guide with a swallowtail flag, name badge and telescoping pointer."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-13-study"
SLUG="tour-guide"


def excursion(s,n,chevrons,collars):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("jacket-skirt","pelvis",[(-.107,-.014,.113,.144,4),(.126,-.016,.12,.15,4)],"teal-flat","softshell",3)
    f.stack("coach-jacket","torso",[(.103,-.012,.12,.148,4),(.256,-.006,.132,.163,4),(.457,-.006,.138,.187,3),(.544,-.005,.108,.164,3),(.572,-.012,.074,.12,3)],"teal-flat","softshell",3.3)
    if s<=200:
        f.slab("name-card","torso",[(.128,.278),(.14,.279),(.14,.362),(.128,.361)],-.028,.028,"cream","softshell",3.6,role="detail")
        f.path("lanyard","torso",[(.073,.552,.056,.005),(.128,.371,.008,.004),(.128,.371,-.008,.004),(.073,.552,-.056,.005)],"mustard-flat","softshell",3.7,slender=True)
    f.turned("neck","neck",taper(.113,.047,.041,n=n),"cream","skin",3.5,role="detail")
    f.orb("face","head",(.005,.71,0),(.103,.116,.077),"cream","skin",4,role="detail",steps=n+3)
    f.stack("tour-cap","head",[(.744,-.008,.104,.09,3),(.776,-.008,.115,.095,3),(.823,-.014,.097,.083,3),(.859,-.028,.047,.049,2)],red,"cap-fabric",4.4)
    f.run("cap-visor","head",[(.07,.755,.012,.085,3),(.128,.754,.011,.078,3),(.185,.747,.007,.044,3)],"mustard-flat","cap-fabric",4.5)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.413,.083,.061,"brown-black","cotton-clothing"),("shank",.432,.064,.043,"brown-black","cotton-clothing"),("upper-arm",.327,.066,.052,"teal-flat","softshell"),("forearm",.256,.054,.035,"teal-flat","softshell"),("hand",.181,.041,.025,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        z=.088*sign
        f.run("walking-shoe-"+side,"foot-"+side,[(-.06,-.876,.047,.048,4),(.012,-.863,.06,.055,4),(.146,-.891,.034,.052,3)],"mustard-flat","leather-shoe",rank,zc=z)
        f.run("shoe-cap-"+side,"toe-"+side,[(.136,-.894,.03,.051,4),(.231,-.905,.02,.037,3)],"brown-black","leather-shoe",rank+.15,zc=z)
    f.turned("flagstaff","flag-pole",[(-.33,0),(-.33,.012),(.958,.012),(.998,.013),(.998,0)],"mustard-flat","pointer-aluminium",5.5)
    f.turned("finial","flag-pole",[(.986,.015),(1.008,.023),(1.034,.006)],red,"pointer-aluminium",5.6)
    f.slab("swallowtail","flag",[(.004,-1.108),(.192,-1.096),(.455,-1.109),(.357,-.952),(.455,-.811),(.242,-.791),(.004,-.802)],.136,.16,red,"flag-textile",5.7)
    for i,x in enumerate(chevrons):
        f.slab("flag-chevron-"+str(i),"flag",[(x,-1.07),(x+.023,-1.067),(x+.094,-.95),(x+.026,-.843),(x,-.843),(x+.064,-.951)],.135,.162,"mustard-flat","flag-textile",5.8)
    f.turned("pointer","pointer",[(-.058,0),(-.058,.01),(.091,.01),(.092,.007),(.26,.007),(.261,.005),(.537,.005),(.549,.007),(.549,0)],"brown-black","pointer-aluminium",7)
    for i,u in enumerate(collars):
        f.turned("pointer-joint-"+str(i),"pointer",[(u,0),(u,.009),(u+.012,.009),(u+.012,0)],"cream","pointer-aluminium",7.1,role="detail")
    ch=decisions(("City guide in a rust peaked cap, holding a swallowtail and telescopic pointer.","Stadtführung mit rostroter Schirmmütze, Schwalbenschwanzflagge und Teleskopzeiger."),("The raised signal flag and pointing hand remain independent through the gesture.","Die gehobene Signalflagge und die zeigende Hand bleiben bei der Geste unabhängig."),(f"{len(chevrons)} flag chevrons and {len(collars)} pointer joints remain.",f"{len(chevrons)} Flaggenwinkel und {len(collars)} Zeigermuffen bleiben sichtbar."),("Badge lettering, zipper teeth and cap seams are omitted.","Ausweistext, Reissverschlusszähne und Mützennähte entfallen."))
    f.write(ch,ch,{"en":"Tour pennant, pointed peak and gold walking shoes.","de":"Tourwimpel, spitzer Mützenschirm und goldene Wanderschuhe."} if s==50 else None)


if __name__=="__main__":
    excursion(50,4,[.075,.199],[.092,.259,.401])
    excursion(100,3,[.128],[.096,.263])
    excursion(200,2,[.13],[])
    excursion(500,1,[],[])
