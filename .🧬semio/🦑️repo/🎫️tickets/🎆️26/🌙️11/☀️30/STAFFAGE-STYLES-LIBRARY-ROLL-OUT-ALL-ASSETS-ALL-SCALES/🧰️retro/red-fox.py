"""🦊 Long-legged red fox with black stockings and a white-tipped brush."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-31-study"

def vulpes(s,cheek,earlines,toes):
    f=Fig("red-fox","🐕️animals/red-fox",s,pen={50:.016,100:.012,200:.009,500:.006}[s])
    f.run("hindquarters","pelvis",[(-.060,-.021,.025,.026,2),(-.044,-.016,.055,.048,2),(.013,-.024,.084,.063,2),(.092,-.041,.083,.065,2),(.172,-.050,.060,.055,2),(.246,-.043,.050,.051,2)],"burnt-orange-flat","red-fur",2)
    f.run("narrow-chest","thorax",[(.103,-.039,.059,.053,2),(.205,-.041,.076,.062,2),(.291,-.045,.092,.075,2),(.365,-.048,.095,.073,2),(.419,-.054,.072,.057,2),(.450,-.041,.038,.036,2)],"burnt-orange-flat","red-fur",2.09)
    f.run("neck","neck",[(.377,-.032,.073,.064,2),(.416,-.005,.074,.060,2),(.455,.047,.061,.052,2),(.510,.090,.045,.039,2)],"burnt-orange-flat","red-fur",2.17)
    f.slab("white-throat","neck",[(.413,-.111),(.438,-.072),(.489,.020),(.523,.057),(.508,.073),(.480,.048),(.456,.015),(.451,.025),(.431,-.018),(.429,-.006),(.413,-.048)],-.035,.035,"cream","red-fur",2.29)
    f.run("wedge-head","head",[(.486,.093,.027,.039,3),(.515,.099,.042,.053,3),(.545,.098,.039,.049,3),(.584,.086,.027,.034,3),(.622,.073,.018,.021,3),(.653,.059,.009,.010,3)],"burnt-orange-flat","red-fur",2.40)
    f.run("ivory-jaw","jaw",[(.517,.077,.019,.031,3),(.554,.071,.019,.033,3),(.594,.061,.012,.024,3),(.638,.054,.006,.010,3)],"cream","red-fur",2.39)
    f.orb("nose","head",(.652,.060,0),(.007,.007,.009),"brown-black","dark-fur",2.56,steps=8)
    for side,sign in [("n",-1),("f",1)]:
        f.path("ear-back-"+side,"ear-"+side,[(.527,.125,sign*.028,.023),(.529,.146,sign*.034,.024),(.538,.171,sign*.043,.017),(.550,.207,sign*.053,.0025)],"brown-black","dark-fur",2.42,slender=True)
        if earlines:f.path("inner-ear-"+side,"ear-"+side,[(.544,.145,sign*.033,.010),(.548,.165,sign*.041,.010),(.551,.191,sign*.048,.002)],"mustard-flat","red-fur",2.53,slender=True)
        f.orb("eye-"+side,"head",(.566,.108,sign*.040),(.0065,.005,.004),"brown-black","dark-fur",2.51,steps=8)
        if cheek:
            f.slab("white-cheek-"+side,"head",[(.525,.080),(.545,.083),(.565,.080),(.588,.077),(.571,.068),(.552,.064),(.531,.067),(.522,.061)],*sorted((sign*.025,sign*.047)),"cream","red-fur",2.46)
        for leg,segments in [("h",[("thigh",.052,.035),("shank",.032,.019),("metatarsus",.019,.013)]),("f",[("humerus",.042,.031),("forearm",.029,.018),("metacarpus",.017,.012)])]:
            foot=leg+side
            for j,(tag,r,w) in enumerate(segments):
                b=tag+"-"+foot;L=f.rest[b]["length"]
                f.limb("coat-"+b,b,[(-.008,0,r*.91,r*.78,2),(.27*L,.003,r,r*.79,2),(.70*L,.002,w*1.12,w,2),(L+.006,0,w,w*.90,2)],"burnt-orange-flat" if j<2 else "brown-black","red-fur" if j<2 else "dark-fur",2.23 if sign<0 else 1.77)
            b="paw-"+foot;x,y,z=f.rest[b]["o"]
            f.run("dark-paw-"+foot,b,[(x-.013,y-.006,.010,.013,2),(x+.002,y-.014,.019,.017,2),(x+.025,y-.022,.014,.017,2),(x+.040,y-.026,.006,.011,2)],"brown-black","dark-fur",2.32,zc=z)
            for k,off in enumerate(toes):f.path(f"toe-{foot}-{k}",b,[(x+.018,y-.021,z+off,.002),(x+.037,y-.029,z+off,.0014)],"mustard-flat","dark-fur",2.39,slender=True)
    for j,(a,b,rad,end) in enumerate([((-.020,.046),(-.17,-.014),.044,.053),((-.157,-.009),(-.301,-.059),.052,.060),((-.277,-.051),(-.428,-.090),.058,.003)]):
        bone="tail-"+str(j+1)
        f.path("brush-"+bone,bone,[(a[0],a[1],0,rad),(a[0]*.63+b[0]*.37,a[1]*.63+b[1]*.37+.003,0,(rad*.77+end*.23)),(a[0]*.27+b[0]*.73,a[1]*.27+b[1]*.73,0,(rad*.47+end*.53)),(b[0],b[1],0,end)],"cream" if j==2 else "burnt-orange-flat","red-fur",1.94+j*.01,slender=True)
    ch=decisions(("Red fox with black boots and a long white-tipped brush.","Rotfuchs mit schwarzen Läufen und langer weiß gespitzter Lunte."),("Pointed ears, narrow chest and wedge-shaped muzzle carry the silhouette.","Spitze Ohren, schmale Brust und keilförmiger Fang prägen die Silhouette."),(f"{len(toes)} toe marks per paw.",f"{len(toes)} Zehenmarken je Pfote."),("Fine whiskers and guard hairs are omitted.","Feine Tasthaare und Grannenhaare entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Copper fox with black stockings.","de":"Kupferfarbener Fuchs mit schwarzen Läufen."} if s==50 else None)

if __name__=="__main__":
    vulpes(50,True,True,[-.008,0,.008])
    vulpes(100,True,True,[-.005,.005])
    vulpes(200,True,False,[])
    vulpes(500,False,False,[])
