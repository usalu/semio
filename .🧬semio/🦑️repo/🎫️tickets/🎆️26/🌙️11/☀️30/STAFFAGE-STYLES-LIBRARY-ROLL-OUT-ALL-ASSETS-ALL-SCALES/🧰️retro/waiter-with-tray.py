"""🍸 Cocktail waiter balances a gold tray and three distinct glasses."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-14-study"
SLUG="waiter-with-tray"


def service(s,n,studs,rims):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("trouser-waist","pelvis",[(.811,-.013,.111,.137,4),(1.035,-.013,.113,.14,4)],"brown-black","trouser-wool",3)
    f.stack("shirt","torso",[(.99,-.021,.116,.14,3),(1.301,-.027,.13,.166,3),(1.465,-.02,.121,.172,3),(1.525,-.017,.084,.132,3)],"mustard-flat","cotton-shirt",3.3)
    f.stack("waistcoat","torso",[(1.009,-.019,.119,.143,4),(1.217,-.024,.132,.155,4),(1.405,-.025,.134,.161,3)],"teal-flat","waistcoat-wool",3.4)
    for i,y in enumerate(studs):
        f.orb("brass-stud-"+str(i),"torso",(.103,y,0),(.01,.012,.012),"mustard-flat","waistcoat-wool",3.6,steps=4)
    f.turned("neck","neck",taper(.106,.047,.041,n=n),"cream","skin",3.6,role="detail")
    if s<=200:
        f.orb("bow-left","neck",(.049,1.535,.023),(.014,.019,.022),red,"cotton-shirt",4,steps=4)
        f.orb("bow-right","neck",(.049,1.535,-.023),(.014,.019,.022),red,"cotton-shirt",4,steps=4)
    f.orb("face","head",(.021,1.69,0),(.102,.113,.077),"cream","skin",4.2,role="detail",steps=n+3)
    f.stack("slicked-hair","head",[(1.703,-.021,.078,.076,3),(1.745,-.003,.097,.083,3),(1.791,-.008,.081,.072,3),(1.81,-.019,.043,.039,2)],"brown-black","hair",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.437,.082,.061,"brown-black","trouser-wool"),("shank",.426,.061,.042,"brown-black","trouser-wool"),("arm",.331,.066,.052,"mustard-flat","cotton-shirt"),("forearm",.261,.05,.034,"mustard-flat","cotton-shirt"),("hand",.165,.04,.025,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.72 if part=="hand" else 1)
        f.limb("split-apron-"+side,"thigh-"+side,[(-.048,.084,.015,.065,4),(.169,.071,.014,.068,4),(.303,.06,.012,.071,4)],red,"apron-cotton",rank+.15)
        z=.09*sign
        f.run("dress-shoe-"+side,"foot-"+side,[(-.059,.04,.039,.046,4),(.014,.053,.052,.054,4),(.157,.032,.031,.05,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("polished-toe-"+side,"toe-"+side,[(.147,.032,.031,.05,4),(.223,.023,.022,.038,3)],"brown-black","leather-shoe",rank+.15,zc=z)
    f.turned("cocktail-tray","tray",[(0,0),(0,.169),(.006,.179),(.018,.181),(.018,.171),(.01,.163),(.009,0)],"mustard-flat","tray-polymer",7)
    f.turned("water","water-tumbler",[(0,0),(0,.029),(.015,.033),(.099,.037),(.102,.035),(.102,0)],"teal-flat","glass",7.2)
    f.turned("goblet","wine-glass",[(0,0),(0,.032),(.006,.032),(.012,.006),(.069,.006),(.083,.017),(.105,.037),(.134,.042),(.195,.034),(.195,0)],red,"glass",7.3)
    f.turned("pilsner","beer-glass",[(0,0),(0,.027),(.023,.026),(.067,.029),(.144,.041),(.185,.04),(.185,0)],"mustard-flat","glass",7.25)
    for label,u,r in rims:
        f.turned(label+"-lip",label,[(u,0),(u,r),(u+.004,r),(u+.004,0)],"cream","glass",7.4,role="detail")
    ch=decisions(("Waistcoated waiter with divided rust apron balances three drinks.","Kellner mit Weste und geteilter rostroter Schürze balanciert drei Getränke."),("The tumbler, stemmed goblet and pilsner each follow their tray joint.","Becher, Stielkelch und Bierglas folgen jeweils ihrem Tablettgelenk."),(f"{len(studs)} waistcoat studs and {len(rims)} bright glass rims remain.",f"{len(studs)} Westenknöpfe und {len(rims)} helle Glasränder bleiben sichtbar."),("Glass engraving and fine shirt pleats are omitted.","Glasgravuren und kleine Hemdfalten entfallen."))
    f.write(ch,ch,{"en":"Cocktail service vignette with a three-glass silhouette.","de":"Cocktailservice mit der Silhouette dreier Trinkgläser."} if s==50 else None)


if __name__=="__main__":
    service(50,4,[1.09,1.18,1.27,1.36],[("water-tumbler",.101,.037),("wine-glass",.194,.036),("beer-glass",.183,.041)])
    service(100,3,[1.13,1.24,1.35],[("wine-glass",.194,.036),("beer-glass",.183,.041)])
    service(200,2,[1.23],[])
    service(500,1,[],[])
