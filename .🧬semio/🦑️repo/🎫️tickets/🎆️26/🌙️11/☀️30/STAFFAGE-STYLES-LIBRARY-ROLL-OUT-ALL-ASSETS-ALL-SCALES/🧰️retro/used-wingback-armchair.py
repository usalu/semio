"""🪽 Faded wingback on brass-tipped legs with a matching upholstered footstool."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-40-study"

def reading(s,buttons,welt,tag):
    f=Fig("used-wingback-armchair","🛋️furniture/used-wingback-armchair",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.slab("blanket","blanket",[(-.050,0),(1.450,0),(1.450,.012),(-.050,.012)],-.500,.500,"cream","moving-blanket",1.82)
    for k,(b,x,z) in enumerate([(b,x,z) for b,x in [("leg-front",.740),("leg-rear",.096)] for z in [-.330,.330]]):
        f.stack("chair-leg-"+str(k),b,[(.012,x-.008,.018,.018,3),(.044,x-.005,.020,.020,3),(.162,x+.009,.024,.024,4)],"burnt-orange-flat","beech-stained",2.01,zc=z)
        f.stack("toe-"+str(k),b,[(.012,x-.008,.018,.018,3),(.035,x-.005,.020,.020,3)],"brown-black" if k==0 else "mustard-flat","pe-glide" if k==0 else "brass-aged",2.05,zc=z)
    f.slab("box-seat","frame",[(.110,.162),(.809,.162),(.809,.312),(.110,.312)],-.265,.265,"burnt-orange-flat","beech-frame",2.07)
    f.slab("high-upholstered-back","back",[(.114,.162),(.250,.162),(.230,.523),(.141,1.061),(.107,1.108),(.054,1.112),(.005,1.091),(.023,.785)],-.300,.300,"teal-flat","velour-cotton",2.13)
    for i,z in enumerate([-.325,.325]):
        f.slab("arm-side-"+str(i),"frame",[(.064,.162),(.805,.162),(.811,.527),(.779,.572),(.090,.566)],z-.060,z+.060,"teal-flat","velour-cotton",2.25)
        f.run("rolled-arm-"+str(i),"frame",[(.065,.585,.031,.047,3),(.097,.587,.050,.064,3),(.794,.587,.050,.065,3),(.830,.587,.046,.060,3),(.850,.587,.034,.045,3)],"mustard-flat","velour-faded",2.26,zc=z)
        f.slab("shaped-wing-"+str(i),"back",[(.012,1.075),(.045,1.092),(.112,1.085),(.205,1.040),(.317,.953),(.383,.879),(.361,.807),(.267,.726),(.233,.566),(.151,.578),(.074,.801)],z-.038,z+.038,"teal-flat","velour-cotton",2.24)
    f.stack("sagged-seat","seat",[(.307,.512,.270,.237,5),(.331,.515,.295,.263,6),(.423,.515,.295,.265,6),(.451,.518,.276,.247,5),(.455,.520,.242,.214,5)],"mustard-flat","velour-faded",2.23)
    for i,(y,z) in enumerate(buttons):
        x=.144 if y>.8 else .191
        f.orb("tuft-"+str(i),"back",(x,y,z),(.009,.013,.013),"mustard-flat","velour-faded",2.28,steps=8)
    if welt:f.path("seat-welt","seat",[(.791,.412,-.229,.004),(.807,.412,-.204,.004),(.807,.412,.204,.004),(.791,.412,.229,.004)],"cream","velour-cotton",2.29,slender=True)
    for i,(x,z) in enumerate([(x,z) for x in [.940,1.260] for z in [-.210,.210]]):
        f.stack("stool-leg-"+str(i),"stool",[(.012,x,.017,.017,3),(.172,x,.022,.022,4)],"burnt-orange-flat","beech-stained",2.03,zc=z)
    f.slab("stool-frame","stool",[(.900,.172),(1.300,.172),(1.300,.282),(.900,.282)],-.250,.250,"burnt-orange-flat","beech-frame",2.09)
    f.stack("stool-bolster","stool",[(.280,1.10,.181,.227,5),(.300,1.10,.200,.248,6),(.387,1.10,.197,.245,6),(.409,1.10,.177,.223,5)],"mustard-flat","velour-faded",2.22)
    if tag:f.slab("swing-tag","frame",[(.829,.457),(.832,.457),(.832,.549),(.829,.549)],-.352,-.298,"cream","cardboard",2.31)
    ch=decisions(("Tall wingback armchair with a separate matching footstool.","Hoher Ohrensessel mit passendem separatem Fußhocker."),("The shaped wings and rolled arms frame a faded seat cushion.","Geformte Ohren und Armrollen rahmen ein ausgebleichtes Sitzkissen."),(f"{len(buttons)} tuft marks on the velour back.",f"{len(buttons)} Heftmarken im Veloursrücken."),("Individual fabric nap is omitted.","Einzelne Florfasern entfallen."))
    f.write(ch,ch,{"en":"Reclaimed wingback and matching footstool.","de":"Wiederverwendeter Ohrensessel mit passendem Fußhocker."} if s==50 else None)

if __name__=="__main__":
    reading(50,[(.890,-.132),(.890,.132),(.754,0)],True,True)
    reading(100,[(.880,-.122),(.880,.122)],True,True)
    reading(200,[(.866,0)],False,True)
    reading(500,[],False,False)
