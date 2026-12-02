"""🌡️ Open push-pull room ventilator with a ceramic regenerator and reversible propeller."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-55-study"
def regenerator(s,n,ports,blade,fasten):
    f=Fig("decentralised-hrv-fan","🔌️appliances/decentralised-hrv-fan",s,pen={50:.0023,100:.0017,200:.0012,500:.001}[s])
    def disc(tag,b,cx,cy,r,z0,z1,col,mat,z,seg=n):
        pts=[(cx+r*math.cos(math.tau*j/seg),cy+r*math.sin(math.tau*j/seg)) for j in range(seg)]
        f.slab(tag,b,pts,z0,z1,col,mat,z)
    for i,(l,r,low,high) in enumerate([(-.13,-.092,-.13,.13),(.092,.13,-.13,.13),(-.092,.092,.092,.13),(-.092,.092,-.13,-.092)]):
        f.slab("tray-"+str(i),"plate",[(l,low),(r,low),(r,high),(l,high)],-.1075,-.100,"cream","abs-plastic",1.14)
    for i,(l,r,low,high) in enumerate([(-.13,-.124,-.13,.13),(.124,.13,-.13,.13),(-.124,.124,.124,.13),(-.124,.124,-.13,-.124)]):
        f.slab("rim-"+str(i),"plate",[(l,low),(r,low),(r,high),(l,high)],-.120,-.1075,"burnt-orange-flat","abs-plastic",1.18)
    for i in range(n):
        a,b=[math.tau*j/n for j in (i,i+1)]
        for label,outer,inner,lo,hi,col,mat,ord in [("sleeve",.098,.091,-.100,.120,"teal-flat","abs-plastic",1.05),("inlet",.098,.085,-.120,-.045,"mustard-flat","abs-plastic",1.20),("insulation",.0945,.08,-.045,.070,"brown-black","epp-foam",1.10)]:
            poly=[(rr*math.cos(tt),rr*math.sin(tt)) for rr,tt in [(outer,a),(outer,b),(inner,b),(inner,a)]]
            f.slab(label+str(i),"ring" if label!="insulation" else "core",poly,lo,hi,col,mat,ord)
    disc("ceramic-store","core",0,0,.080,-.037,.063,"burnt-orange-flat","ceramic-honeycomb",1.11)
    for i,(x,y) in enumerate(ports):
        disc("honeycomb-"+str(i),"core",x,y,.0065,-.038,-.037,"brown-black","ceramic-honeycomb",1.12,6)
    for j in range(3):
        a=math.tau*j/3+math.pi/6
        f.path("motor-mount-"+str(j),"ring",[(.025*math.cos(a),.025*math.sin(a),-.061,.004),(.087*math.cos(a),.087*math.sin(a),-.058,.004)],"teal-flat","motor-housing",1.16)
    for j in range(5):
        a=math.tau*j/5
        p=[(x*math.cos(a)-y*math.sin(a),x*math.sin(a)+y*math.cos(a)) for x,y in blade]
        f.slab("reversing-vane-"+str(j),"rotor",p,-.099,-.077,"teal-flat","abs-plastic",1.22)
    disc("rotor-bell","rotor",0,0,.028,-.103,-.073,"mustard-flat","motor-housing",1.24)
    f.orb("cap","rotor",(0,0,-.103),(.010,.010,.004),"cream","abs-plastic",1.26)
    for i,(x,y) in enumerate(fasten):
        disc("tray-screw-"+str(i),"plate",x,y,.004,-.114,-.106,"brown-black","motor-housing",1.24,6)
    ch=decisions(("Push-pull ventilator, open tray and ceramic heat store.","Pendellüfter mit offener Wanne und keramischem Wärmespeicher."),("The reversible teal wheel stands in front of an ochre-brown perforated core.","Das reversible türkise Laufrad steht vor dem durchbrochenen ockerbraunen Kern."),(f"{len(ports)} ceramic channels remain visible.",f"{len(ports)} Keramikkanäle bleiben sichtbar."),("Foam cell texture is omitted.","Die Zellstruktur des Schaums entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Decentralised heat-recovery ventilator.","de":"Dezentraler Lüfter mit Wärmerückgewinnung."} if s==50 else None)
if __name__=="__main__":
    regenerator(50,24,[(-.052,-.026),(-.026,-.052),(-.026,-.026),(0,-.052),(.026,-.052),(.052,-.026),(.026,-.026),(-.052,0),(.052,0),(-.052,.026),(-.026,.026),(-.026,.052),(0,.052),(.026,.052),(.052,.026),(.026,.026)],[(.007,.019),(.029,.013),(.048,.014),(.069,.034),(.068,.056),(.050,.074),(.026,.082),(.029,.058),(.017,.041),(.002,.030)],[(-.112,-.112),(-.112,.112),(.112,-.112),(.112,.112)])
    regenerator(100,20,[(-.046,-.030),(0,-.053),(.046,-.030),(-.054,0),(.054,0),(-.046,.030),(0,.053),(.046,.030)],[(.008,.019),(.034,.013),(.054,.019),(.069,.039),(.061,.064),(.027,.082),(.027,.055),(.003,.030)],[(-.112,-.112),(.112,.112)])
    regenerator(200,16,[(-.050,0),(0,-.052),(.05,0),(0,.052)],[(.009,.019),(.040,.014),(.068,.034),(.065,.059),(.027,.081),(.025,.051),(.003,.030)],[(-.112,-.112),(.112,.112)])
    regenerator(500,12,[],[(.009,.020),(.045,.015),(.068,.038),(.059,.064),(.027,.081),(.025,.052),(.003,.030)],[])
