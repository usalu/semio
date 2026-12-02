"""🔢 Bellows gas meter with a folded equatorial seam, union nuts and eight-wheel index."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-57-study"
def meter(s,lower,upper,teeth,ticks):
    f=Fig("gas-meter","🔌️appliances/gas-meter",s,pen={50:.0016,100:.0011,200:.0009,500:.0007}[s])
    f.stack("lower-pressing","body",lower,"teal-flat","sheet-steel",1.08)
    f.stack("upper-pressing","body",upper,"cream","sheet-steel",1.10)
    f.stack("folded-joint","body",[(-.0045,0,.0965,.067,5),(.0045,0,.0965,.067,5)],"burnt-orange-flat","sheet-steel",1.12)
    for k,x in [("inlet",-.055),("outlet",.055)]:
        f.stack("socket-"+k,"body",[(.086,x,.016,.016,2),(.108,x,.016,.016,2),(.109,x,.021,.018,5),(.125,x,.021,.018,5),(.126,x,.015,.015,2),(.145,x,.015,.015,2)],"mustard-flat","steel-pipe",1.15)
    f.slab("counter-cowl","body",[(-.065,.010),(-.061,.006),(.061,.006),(.065,.010),(.065,.066),(.059,.072),(-.059,.072),(-.065,.066)],-.090,-.052,"burnt-orange-flat","abs-plastic",1.18)
    f.slab("index-face","body",[(-.059,.010),(.059,.010),(.059,.068),(-.059,.068)],-.090,-.089,"cream","abs-plastic",1.20)
    f.slab("register-slot","body",[(-.053,.046),(.053,.046),(.053,.064),(-.053,.064)],-.090,-.089,"brown-black","abs-plastic",1.22)
    for i,x in enumerate(teeth):
        f.slab("roller-"+str(i),"body",[(x-.003,.049),(x+.003,.049),(x+.003,.061),(x-.003,.061)],-.090,-.089,"burnt-orange-flat" if i>=len(teeth)-2 else "cream","abs-plastic",1.24)
    f.slab("test-dial","body",[(.018*math.cos(math.tau*j/16),.027+.018*math.sin(math.tau*j/16)) for j in range(16)],-.0899,-.088,"teal-flat","abs-plastic",1.24)
    for i in range(ticks):
        a=math.tau*i/ticks
        f.path("division-"+str(i),"body",[(.012*math.cos(a),.027+.012*math.sin(a),-.090,.00055),(.016*math.cos(a),.027+.016*math.sin(a),-.090,.00055)],"cream","abs-plastic",1.25)
    f.slab("pointer","pointer",[(-.0025,.024),(.0025,.024),(0,.0425)],-.090,-.089,"mustard-flat","polyester-gf",1.27)
    ch=decisions(("Two pressed steel shells joined at a broad rolled seam.","Zwei Stahlblechschalen mit breitem, gebördeltem Falz."),("The twin pipe unions rise above the projecting mechanical index.","Die beiden Rohrverschraubungen stehen über dem vorspringenden Zählwerk."),(f"{len(teeth)} visible counter divisions.",f"{len(teeth)} sichtbare Zählwerksstellen."),("Tiny serial numbers are omitted.","Kleine Seriennummern entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Bellows gas meter.","de":"Balgengaszähler."} if s==50 else None)
if __name__=="__main__":
    meter(50,[(-.1,0,.063,.040,4),(-.094,0,.079,.050,4),(-.077,0,.089,.059,5),(-.036,0,.0915,.062,5),(0,0,.0915,.062,5)],[(0,0,.0915,.062,5),(.058,0,.091,.061,5),(.082,0,.086,.055,4),(.095,0,.063,.042,4)],[-.045,-.032,-.019,-.006,.007,.020,.033,.046],8)
    meter(100,[(-.1,0,.063,.04,4),(-.087,0,.084,.055,4),(-.054,0,.0915,.062,5),(0,0,.0915,.062,5)],[(0,0,.0915,.062,5),(.066,0,.091,.06,5),(.095,0,.063,.042,4)],[-.045,-.032,-.019,-.006,.007,.020,.033,.046],6)
    meter(200,[(-.1,0,.065,.041,4),(-.082,0,.088,.058,4),(0,0,.0915,.062,5)],[(0,0,.0915,.062,5),(.069,0,.09,.060,4),(.095,0,.065,.043,4)],[-.042,-.025,-.008,.009,.026,.043],4)
    meter(500,[(-.1,0,.066,.042,4),(-.077,0,.089,.058,4),(0,0,.0915,.062,4)],[(0,0,.0915,.062,4),(.070,0,.088,.058,4),(.095,0,.066,.043,4)],[-.039,-.013,.013,.039],0)
