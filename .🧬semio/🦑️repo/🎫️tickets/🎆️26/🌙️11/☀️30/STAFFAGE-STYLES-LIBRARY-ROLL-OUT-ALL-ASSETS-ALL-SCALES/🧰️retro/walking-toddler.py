"""🧸 Small walker in button-front dungarees and rounded plimsolls."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-14-study"
SLUG="walking-toddler"


def toddle(s,n,buttons):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.13,100:.11,200:.085,500:.06}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("bubble-shorts","pelvis",[(.329,-.009,.057,.068,3),(.367,-.009,.068,.074,3),(.451,-.01,.058,.068,3)],"teal-flat","cotton-short",3)
    f.stack("jersey","torso",[(.424,-.006,.061,.068,3),(.51,-.008,.07,.073,3),(.603,-.009,.07,.084,3),(.681,-.004,.043,.058,3)],"mustard-flat","cotton-jersey",3.3)
    f.slab("overall-bib","torso",[(.047,.434),(.059,.435),(.064,.55),(.057,.604),(.047,.6),(.054,.548)],-.045,.046,"teal-flat","cotton-short",3.5)
    for i,z in enumerate(buttons):
        f.orb("bib-button-"+str(i),"torso",(.06,.594,z),(.004,.008,.008),red,"cotton-short",3.6,steps=4)
    if s<=100:
        f.orb("pocket","torso",(.064,.517,0),(.008,.022,.023),red,"cotton-short",3.6,steps=5)
    f.turned("neck","neck",taper(.053,.028,.025,n=n),"cream","skin",3.6,role="detail")
    f.orb("round-face","head",(.008,.785,0),(.079,.086,.064),"cream","skin",4,role="detail",steps=n+4)
    f.stack("baby-curl","head",[(.803,-.01,.059,.062,3),(.839,.002,.078,.066,3),(.863,-.005,.057,.05,2),(.875,-.023,.024,.021,2)],red,"hair",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish in [("thigh",.174,.043,.032),("shank",.178,.033,.021),("arm",.13,.027,.02),("forearm",.102,.021,.015),("hand",.079,.019,.012)]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),"cream","skin",rank,role="detail",flat=.74 if part=="hand" else 1)
        f.limb("romper-leg-"+side,"thigh-"+side,[(0,0,.045,.044,3),(.073,0,.043,.044,3),(.084,0,.041,.044,3)],"teal-flat","cotton-short",rank+.15)
        f.limb("cap-sleeve-"+side,"arm-"+side,[(0,0,.027,.027,3),(.055,0,.028,.027,3),(.063,0,.025,.025,3)],"mustard-flat","cotton-jersey",rank+.15)
        if s<=100:
            f.orb("button-eye-"+side,"head",(.079,.792,.027*sign),(.006,.009,.006),"brown-black","skin",4.5,steps=3)
        z=.046*sign
        f.run("plimsoll-"+side,"foot-"+side,[(-.031,.02,.019,.023,4),(.008,.027,.026,.027,4),(.058,.016,.015,.025,4)],red,"canvas-sneaker",rank,zc=z)
        f.run("cream-tip-"+side,"toe-"+side,[(.052,.016,.015,.024,4),(.095,.012,.011,.017,3)],"cream","canvas-sneaker",rank+.15,zc=z,role="detail")
    ch=decisions(("Small walker with rust curls and teal dungarees over a gold jersey.","Kleinkind mit rostroten Locken und petrolfarbener Latzhose über goldenem Shirt."),("The large rounded head and short stride carry the toddler silhouette.","Der grosse runde Kopf und der kurze Schritt prägen den Kleinkindumriss."),(f"{len(buttons)} bib buttons remain.",f"{len(buttons)} Latzknöpfe bleiben sichtbar."),("Individual fingers and plimsoll laces are omitted.","Einzelne Finger und Schuhbänder entfallen."))
    f.write(ch,ch,{"en":"Nursery-print toddler with bright plimsolls and a pocketed bib.","de":"Kinderzimmerdruck mit bunten Stoffschuhen und Latztasche."} if s==50 else None)


if __name__=="__main__":
    toddle(50,4,[-.032,.032])
    toddle(100,3,[-.032,.032])
    toddle(200,2,[0])
    toddle(500,1,[])
