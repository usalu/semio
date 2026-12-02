"""🚧 Road worker in ear defenders operating a cast-bodied pavement breaker."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions,taper
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-15-study"
SLUG="worker-with-jackhammer"


def roadworks(s,n,vents,reflectors):
    f=Fig(SLUG,"👤️humans/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    red="burnt-orange" if s==50 else "burnt-orange-flat"
    f.stack("work-jeans","pelvis",[(-.144,-.019,.113,.145,4),(.08,-.021,.116,.153,4)],"brown-black","cotton-clothing",3)
    f.stack("breaker-jacket","torso",[(.063,-.027,.124,.152,4),(.321,-.034,.14,.172,4),(.51,-.034,.139,.192,3),(.595,-.027,.093,.149,3)],"teal-flat","hi-vis-polyester",3.3)
    for i,y in enumerate(reflectors):
        f.stack("safety-band-"+str(i),"torso",[(y,-.032,.142,.176,4),(y+.029,-.032,.142,.176,4)],"mustard-flat","retroreflective",3.5)
    f.turned("neck","neck",taper(.12,.049,.043,n=n),"cream","skin",3.6,role="detail")
    f.orb("face","head",(-.002,.747,0),(.103,.116,.079),"cream","skin",4,role="detail",steps=n+3)
    f.stack("helmet","head",[(.769,-.008,.133,.114,4),(.79,-.009,.135,.112,4),(.807,-.017,.11,.099,3),(.867,-.021,.092,.084,3),(.908,-.024,.049,.052,2)],"mustard-flat","hdpe-shell",4.4)
    for side,sign in (("l",1),("r",-1)):
        rank=2.7 if sign>0 else 6
        f.orb("ear-defender-"+side,"head",(-.018,.728,.101*sign),(.043,.056,.025),red,"earmuff-abs",4.6,steps=n+3)
        if s<=100:
            f.path("ear-yoke-"+side,"head",[(-.043,.731,.117*sign,.006),(-.052,.782,.106*sign,.006),(-.041,.811,.085*sign,.007)],"brown-black","earmuff-abs",4.7,slender=True)
        for part,end,base,finish,ink,mat in [("thigh",.435,.089,.065,"brown-black","cotton-clothing"),("shank",.441,.067,.046,"brown-black","cotton-clothing"),("upper-arm",.325,.072,.054,"teal-flat","cotton-clothing"),("forearm",.283,.055,.038,"teal-flat","cotton-clothing"),("hand",.183,.044,.026,"mustard-flat","glove")]:
            bone=part+"-"+side
            f.turned(bone,bone,taper(end,base,finish,n=n),ink,mat,rank,flat=.74 if part=="hand" else 1)
        z=.093*sign
        f.run("work-boot-"+side,"foot-"+side,[(-.063,-.919,.053,.051,4),(.014,-.9,.072,.057,4),(.145,-.937,.034,.054,3)],"brown-black","leather-shoe",rank,zc=z)
        f.run("steel-cap-"+side,"toe-"+side,[(.134,-.938,.032,.053,4),(.23,-.947,.024,.038,3)],"mustard-flat","leather-shoe",rank+.15,zc=z)
    f.limb("breaker-motor","breaker",[(.045,0,.076,.085,4),(.079,0,.093,.11,4),(.292,0,.091,.111,4),(.335,0,.066,.079,4)],red,"breaker-housing",6.4)
    f.turned("barrel","breaker",[(.31,0),(.31,.074),(.347,.079),(.413,.058),(.522,.054),(.547,.048),(.547,0)],"teal-flat","cast-aluminium",6.5)
    f.turned("chuck","breaker",[(.536,0),(.536,.049),(.559,.056),(.632,.046),(.644,.031),(.644,0)],"brown-black","tool-steel",6.6)
    f.limb("blade","breaker",[(.634,0,.016,.017,4),(.87,0,.016,.016,4),(.949,0,.024,.006,4),(.961,0,.022,.002,4)],"mustard-flat","tool-steel",6.65)
    f.path("handlebar","breaker",[(-.077,-.154,-.186,.019),(.575,-.154,-.186,.019)],"teal-flat","cast-aluminium",6.7,slender=True)
    for i,x in enumerate((-.012,.512)):
        f.run("rubber-grip-"+str(i),"breaker",[(x-.068,-.154,.023,.023,3),(x+.068,-.154,.023,.023,3)],"brown-black","grip-rubber",6.8,zc=-.186)
    for i,u in enumerate(vents):
        f.limb("cooling-rib-"+str(i),"breaker",[(u,0,.095,.113,4),(u+.012,0,.095,.113,4)],"brown-black","breaker-housing",6.6)
    ch=decisions(("Pavement worker in ear defenders steadies a rust cast-bodied breaker.","Strassenarbeiter mit Gehörschutz führt einen rostfarbenen Aufbruchhammer."),("The crossbar, motor, barrel and flat chisel keep one tool axis between both grips.","Querbügel, Motor, Zylinder und Flachmeissel liegen auf einer Geräteachse zwischen beiden Griffen."),(f"{len(vents)} cooling ribs and {len(reflectors)} safety bands remain.",f"{len(vents)} Kühlrippen und {len(reflectors)} Sicherheitsstreifen bleiben sichtbar."),("Fastener threads and serial plates are omitted.","Gewinde und Typenschilder entfallen."))
    f.write(ch,ch,{"en":"Street works study with cast housing, ear defenders and heavy boots.","de":"Strassenbaustudie mit Gussgehäuse, Gehörschutz und schweren Stiefeln."} if s==50 else None)


if __name__=="__main__":
    roadworks(50,4,[.115,.154,.193,.232,.271],[.236,.312])
    roadworks(100,3,[.131,.183,.235],[.252,.313])
    roadworks(200,2,[.159,.233],[.279])
    roadworks(500,1,[],[])
