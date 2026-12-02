"""🔥 Wall-hung condensing boiler with round sight glass, controls and five pipe tails."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-56-study"
def boiler(s,corners,n,slots,marks):
    f=Fig("gas-boiler","🔌️appliances/gas-boiler",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    def rect(tag,x0,x1,y0,y1,lo,hi,c,m,z,b="casing"):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],lo,hi,c,m,z)
    def disc(tag,b,x,y,r,lo,hi,c,m,z):
        f.slab(tag,b,[(x+r*math.cos(math.tau*j/n),y+r*math.sin(math.tau*j/n)) for j in range(n)],lo,hi,c,m,z)
    f.slab("enamel-case","casing",corners,-.152,.155,"cream","painted-steel",1.14)
    rect("wall-chassis",-.2185,.2185,.052,.768,.155,.175,"teal-flat","galvanised-steel",1.08)
    rect("front-door",-.205,.205,.224,.755,-.156,-.152,"cream","painted-steel",1.16)
    for i,x in enumerate(slots):rect("door-slot-"+str(i),x,x+.006,.663,.712,-.157,-.156,"mustard-flat","painted-steel",1.17)
    disc("sight-bezel","casing",0,.560,.0445,-.163,-.152,"burnt-orange-flat","painted-steel",1.18)
    disc("sight-glass","casing",0,.560,.0355,-.164,-.163,"teal-flat","sight-glass",1.20)
    for tag,b,pts in [("tall","flame-tall",[(-.012,.542),(.003,.574),(.012,.551),(.007,.542)]),("short","flame",[(-.008,.542),(.000,.559),(.008,.547),(.004,.542)])]:
        f.slab("visible-flame-"+tag,b,pts,-.1648,-.1642,"mustard-flat" if tag=="tall" else "burnt-orange-flat","burner-mesh",1.22 if tag=="tall" else 1.24)
    rect("control-panel",-.205,.205,.065,.210,-.165,-.153,"burnt-orange-flat","polycarbonate",1.18)
    rect("display",-.170,-.060,.125,.185,-.166,-.165,"teal-flat","polycarbonate",1.21)
    for i,x in enumerate(marks):rect("readout-"+str(i),x,x+.010,.141,.163,-.1667,-.166,"cream","polycarbonate",1.22)
    disc("selector","mode-knob",.040,.140,.026,-.175,-.163,"brown-black","polycarbonate",1.23)
    f.path("pointer","mode-knob",[(.039,.141,-.175,.0014),(.048,.159,-.175,.0014)],"mustard-flat","polycarbonate",1.25)
    disc("set-knob","casing",.119,.143,.021,-.173,-.165,"mustard-flat","polycarbonate",1.23)
    for i,x in enumerate([-.16,-.08,0,.08,.16]):
        f.stack("connection-"+str(i),"connections",[(0,x,.011,.011,2),(.026,x,.011,.011,2),(.029,x,.015,.015,5),(.041,x,.015,.015,5),(.055,x,.011,.011,2)],"mustard-flat","brass",1.06,zc=.070)
    f.stack("flue-collar","collar",[(.770,0,.052,.052,2),(.777,0,.052,.052,2),(.778,0,.040,.040,2),(.820,0,.040,.040,2)],"teal-flat","flue-pipe",1.26,zc=.040)
    f.stack("flue-mouth","collar",[(.819,0,.031,.031,2),(.820,0,.031,.031,2)],"brown-black","flue-pipe",1.27,zc=.040)
    ch=decisions(("Wall-hung boiler, concentric flue and five brass pipe tails.","Wandtherme, konzentrischer Abgasstutzen und fünf Messinganschlüsse."),("A round teal sight glass sits above an orange control fascia.","Über der orangen Bedienblende liegt ein rundes türkises Schauglas."),(f"{len(slots)} upper door vents.",f"{len(slots)} Schlitze oben an der Tür."),("Small brand lettering is omitted.","Kleine Markenschrift entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Wall-mounted condensing boiler.","de":"Wandhängende Brennwerttherme."} if s==50 else None)
if __name__=="__main__":
    boiler(50,[(-.220,.065),(-.205,.050),(.205,.050),(.220,.065),(.220,.753),(.206,.770),(-.206,.770),(-.220,.753)],24,[-.143,-.124,-.105,-.086,-.067,-.048],[-.153,-.132,-.111,-.090])
    boiler(100,[(-.220,.067),(-.202,.050),(.202,.050),(.220,.067),(.220,.752),(.204,.770),(-.204,.770),(-.220,.752)],20,[-.140,-.112,-.084,-.056],[-.15,-.12,-.09])
    boiler(200,[(-.220,.068),(-.201,.050),(.201,.050),(.220,.068),(.220,.751),(.203,.770),(-.203,.770),(-.220,.751)],16,[-.134,-.096,-.058],[-.14,-.098])
    boiler(500,[(-.220,.069),(-.200,.050),(.200,.050),(.220,.069),(.220,.750),(.202,.770),(-.202,.770),(-.220,.750)],12,[-.123,-.068],[])
