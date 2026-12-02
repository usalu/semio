"""🦮 Golden guide dog in a red harness beside a traveller with a leather satchel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-09-study"
SLUG="person-with-guide-dog"


def pair(s,handle,glasses,marks,n):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.16,100:.13,200:.1,500:.07}[s])
    top="teal" if s==50 else "teal-flat"
    def turn(bone,length,start,end,ink,mat,rank,flat=1):
        f.turned(bone,bone,taper(length,start,end,n=n),ink,mat,rank,flat=flat)
    def stack(name,bone,cuts,ink,mat,rank,zc=0):
        f.stack(name,bone,cuts,ink,mat,rank,zc=zc)
    stack("hip","pelvis",[(.82,-.008,.109,.133,3),(.994,-.014,.113,.145,3)],"brown-black","denim-jeans",3)
    stack("denim-jacket","torso",[(.961,-.013,.124,.15,4),(1.344,-.015,.13,.175,3),(1.436,-.01,.094,.164,3),(1.483,-.02,.058,.094,3)],top,"denim-jacket",4)
    stack("crossbody-bag","pelvis",[(.801,-.018,.113,.041,4),(.966,-.017,.125,.043,4),(1.011,-.023,.113,.042,3)],"burnt-orange-flat","bag-leather",5.2,-.228)
    f.path("satchel-sling","torso",[(.041,1.005,-.221,.019),(.127,1.205,-.097,.018),(.081,1.414,.083,.018),(-.035,1.454,.103,.018)],"burnt-orange-flat","bag-leather",4.4,slender=True)
    if s<=100:
        stack("satchel-buckle","pelvis",[(.866,-.018,.02,.014,4),(.903,-.018,.02,.014,4)],"mustard-flat","bag-leather",5.5,-.266)
    turn("neck",.104,.046,.039,"cream","skin-medium",4)
    f.orb("face","head",(.008,1.592,0),(.098,.115,.073),"cream","skin-medium",5,steps=n+3)
    stack("bob","head",[(1.499,-.061,.049,.079,3),(1.629,-.025,.084,.093,3),(1.685,-.001,.099,.084,3),(1.714,-.025,.058,.056,3)],"brown-black","hair-brown",5.2)
    for side,sign in (("l",1),("r",-1)):
        rank=2 if sign>0 else 6
        f.orb("smoked-lens-"+side,"head",(.084,1.616,.042*sign),(.028,glasses,.038),"brown-black","sunglass-polymer",5.6,steps=n+2)
        for part,end,base,finish,ink,mat in [
            ("thigh",.414,.079,.055,"brown-black","denim-jeans"),("shank",.413,.059,.041,"brown-black","denim-jeans"),
            ("arm",.311,.068,.049,top,"denim-jacket"),("forearm",.253,.049,.035,top,"denim-jacket"),("hand",.164,.041,.023,"cream","skin-medium")]:
            turn(part+"-"+side,end,base,finish,ink,mat,(rank,3,4),.72 if part=="hand" else 1)
        f.run("shoe-"+side,"foot-"+side,[(-.063,.036,.036,.051,3),(.031,.049,.049,.053,3),(.151,.032,.032,.051,4)],"burnt-orange-flat","leather-boot",rank,zc=sign*.089)
        f.run("toe-"+side,"toe-"+side,[(.139,.032,.032,.05,4),(.203,.018,.018,.033,3)],"burnt-orange-flat","leather-boot",rank+.1,zc=sign*.089)
    for bone,c,r in [("dog-pelvis",(.003,.472,.34),(.134,.115,.098)),("dog-lumbar",(.15,.472,.34),(.154,.102,.105)),("dog-thorax",(.346,.444,.34),(.203,.149,.124)),("dog-neck",(.517,.579,.34),(.124,.115,.081)),("dog-head",(.662,.664,.34),(.093,.069,.069))]:
        f.orb(bone,bone,c,r,"mustard-flat","dog-short-fur",2,steps=n+4)
    f.run("muzzle","dog-head",[(.689,.642,.049,.056,3),(.783,.628,.038,.045,3),(.846,.617,.022,.03,3)],"mustard-flat","dog-short-fur",2.3,zc=.34)
    f.orb("black-nose","dog-head",(.842,.622,.34),(.018,.021,.029),"brown-black","dog-bare-skin",2.6,steps=n+2)
    if s<=200:
        f.run("jaw","dog-jaw",[(.662,.62,.028,.052,3),(.804,.605,.017,.031,3)],"brown-black","dog-bare-skin",2.1,zc=.34)
    for side,sign in (("n",-1),("f",1)):
        rk=2.3 if side=="n" else 1.8
        turn("dog-ear-"+side,.109,.048,.019,"burnt-orange-flat","dog-short-fur",rk,.55)
        if s<=200:
            f.orb("eye-"+side,"dog-head",(.702,.678,.34+sign*.057),(.011,.013,.008),"brown-black","dog-cornea",rk+.2,steps=3)
        for label,ln,r0,r1 in [("thigh-h",.203,.072,.041),("shank-h",.202,.042,.026),("metatarsus-h",.124,.029,.022),("scapula-f",.163,.057,.046),("humerus-f",.181,.05,.032),("forearm-f",.182,.035,.024),("metacarpus-f",.073,.024,.021)]:
            turn("dog-"+label+side,ln,r0,r1,"mustard-flat","dog-short-fur",rk)
        for leg,x,z in [("h",-.088,.34+.074*sign),("f",.413,.34+.079*sign)]:
            f.run("paw-"+leg+side,"dog-paw-"+leg+side,[(x-.025,.034,.027,.027,3),(x+.029,.025,.025,.031,3),(x+.08,.013,.013,.021,3)],"brown-black","dog-claw-horn",rk+.1,zc=z)
    for i,(ln,r0,r1) in enumerate([(.139,.041,.035),(.119,.035,.027),(.108,.026,.008)]):
        turn("dog-tail-"+str(i+1),ln,r0,r1,"mustard-flat","dog-short-fur",2)
    f.run("harness-girth","dog-thorax",[(.284,.444,.149,.129,3),(.356,.444,.148,.129,3)],"burnt-orange-flat","harness-leather",2.7,zc=.34)
    f.path("guide-handle","dog-harness-handle",[(.338,.571,.345,handle),(.249,.769,.277,handle),(.175,.876,.246,handle),(.144,.883,.227,handle)],"brown-black","harness-leather",2.9,slender=True)
    for i,x in enumerate(marks):
        f.orb("harness-rivet-"+str(i),"dog-thorax",(x,.476,.216),(.01,.012,.008),"cream","harness-leather",2.9,steps=3)
    ch=decisions(("The amber guide dog wears a red harness beside a traveller in dark glasses.","Der bernsteinfarbene Führhund trägt ein rotes Geschirr neben einer Person mit dunkler Brille."),("The dog's long muzzle, tapered tail and articulated hocks read against the handler's straight jeans.","Lange Schnauze, konische Rute und bewegliche Sprunggelenke heben sich von der geraden Jeans ab."),(f"{len(marks)} harness rivets are visible.",f"{len(marks)} Geschirrnieten bleiben sichtbar."),("Fur strands, individual claws and coat seams are omitted.","Fellhaare, einzelne Krallen und Jackennähte entfallen."))
    f.write(ch,ch,{"en":"Travel poster with a golden guide dog and terracotta leatherwork.","de":"Reiseplakat mit goldenem Führhund und terrakottafarbenem Lederzeug."} if s==50 else None)


if __name__=="__main__":
    pair(50,.014,.026,[.302,.339],4)
    pair(100,.018,.027,[.324],3)
    pair(200,.024,.028,[],2)
    pair(500,.03,.031,[],1)
