"""💻 A standing typist at a mustard enamel lift desk."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-12-study"
SLUG="standing-desk-worker"


def studio(s,n,keys,buttons):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("canteen-top","desk",[(.98,.558,.344,.693,9),(1.004,.558,.35,.7,9),(1.011,.558,.342,.69,9)],"mustard-flat","desk-laminate",4)
    for side,sign in (("l",1),("r",-1)):
        z=.60*sign
        f.run("sled-"+side,"desk",[(.233,.016,.009,.021,3),(.267,.021,.021,.04,4),(.85,.021,.021,.04,4),(.883,.018,.012,.025,3)],"brown-black","steel-powder",2,zc=z)
        f.stack("outer-column-"+side,"desk",[(.031,.558,.046,.039,4),(.552,.558,.046,.039,4)],red,"steel-powder",2,zc=z)
        f.stack("piston-"+side,"desk",[(.535,.558,.033,.031,4),(.984,.558,.033,.031,4)],"teal-flat","steel-powder",2.1,zc=z)
    f.stack("transom","desk",[(.904,.558,.03,.607,5),(.96,.558,.032,.607,5)],"brown-black","drive-housing",2.2)
    if s<=200:
        f.orb("switchbox","desk",(.244,.969,-.51),(.043,.024,.077),"brown-black","drive-housing",4.1)
    for i,z in enumerate(buttons):
        f.orb("lift-key-"+str(i),"desk",(.207,.969,z),(.009,.009,.011),"cream","drive-housing",4.2,role="detail",steps=4)
    f.stack("keyboard-base","laptop",[(1.008,.435,.123,.179,7),(1.026,.435,.123,.179,7)],"teal-flat","laptop-aluminium",4.5)
    for i,x in enumerate(keys):
        f.stack("key-row-"+str(i),"laptop",[(1.026,x,.005,.146,6),(1.028,x,.005,.146,6)],"cream","laptop-aluminium",4.6,role="detail")
    f.board("monitor-shell","screen",[(0,-.179),(.23,-.179),(.233,-.171),(.233,.171),(.23,.179),(0,.179)],-.006,.007,"brown-black","laptop-aluminium",4.7)
    if s<=200:
        f.board("screen-glow","screen",[(.012,-.166),(.216,-.166),(.216,.166),(.012,.166)],.007,.009,"teal-flat","display-glass",4.8)
    f.stack("trouser-yoke","pelvis",[(.809,-.016,.107,.136,4),(.99,-.015,.113,.148,4)],"brown-black","denim",3)
    f.stack("cardigan","torso",[(.94,-.025,.121,.147,4),(1.067,-.026,.127,.152,4),(1.367,-.03,.137,.175,3),(1.499,-.02,.089,.142,3)],red,"fleece-sweatshirt",3.3)
    if s<=200:
        f.slab("contrast-placket","torso",[(.091,.967),(.107,.966),(.108,1.365),(.069,1.444),(.067,1.419),(.089,1.348)],-.012,.012,"mustard-flat","fleece-sweatshirt",3.6)
    f.turned("neck","neck",taper(.105,.046,.044,n=n),"cream","skin",3.4,role="detail")
    f.orb("face","head",(.021,1.664,0),(.103,.111,.075),"cream","skin",4,role="detail",steps=n+3)
    f.stack("side-part","head",[(1.681,-.012,.079,.077,3),(1.714,.002,.095,.082,3),(1.768,-.005,.082,.073,3),(1.788,-.017,.043,.041,2)],"brown-black","hair",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.8 if sign>0 else 6
        for part,end,base,finish,ink,mat in [("thigh",.437,.087,.063,"brown-black","denim"),("shank",.423,.066,.044,"brown-black","denim"),("arm",.331,.066,.052,red,"fleece-sweatshirt"),("forearm",.261,.051,.035,red,"fleece-sweatshirt"),("hand",.176,.038,.023,"cream","skin")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,role="detail" if part=="hand" else "body",flat=.7 if part=="hand" else 1)
        if s<=100:
            f.orb("spectacle-"+side,"head",(.109,1.67,.037*sign),(.012,.021,.027),"teal-flat","hair",4.5,steps=6)
        z=.09*sign
        f.run("loafer-"+side,"foot-"+side,[(-.059,.042,.041,.046,4),(.023,.055,.055,.056,4),(.153,.032,.031,.051,3)],"mustard-flat","canvas-sneaker",rank,zc=z)
        f.run("toe-"+side,"toe-"+side,[(.143,.029,.028,.05,4),(.214,.022,.021,.039,3)],"mustard-flat","canvas-sneaker",rank+.15,zc=z)
    ch=decisions(("Standing typist in a rust cardigan at a gold enamel lift desk.","Stehende Schreibkraft mit rostroter Strickjacke am goldenen Hubtisch."),("Two telescoping legs carry the desktop and open computer.","Zwei Teleskopsäulen tragen Platte und offenen Rechner."),(f"{len(keys)} keyboard rows and {len(buttons)} lift buttons remain.",f"{len(keys)} Tastenreihen und {len(buttons)} Hubtasten bleiben sichtbar."),("Cable routing and small legends are omitted.","Kabelführung und kleine Beschriftungen entfallen."))
    f.write(ch,ch,{"en":"Office vignette with a double-pedestal gold worktable.","de":"Büroszene mit goldenem Arbeitstisch auf zwei Säulen."} if s==50 else None)


if __name__=="__main__":
    studio(50,4,[.417,.443,.468,.493],[-.538,-.496])
    studio(100,3,[.429,.46,.49],[-.52])
    studio(200,2,[],[])
    studio(500,1,[],[])
