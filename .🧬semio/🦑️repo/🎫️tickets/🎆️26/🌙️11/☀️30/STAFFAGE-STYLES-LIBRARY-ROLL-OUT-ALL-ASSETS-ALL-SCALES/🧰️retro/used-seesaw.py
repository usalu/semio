"""⚖️ Sloping larch balance beam with paired T-handles and buried tyre bumpers."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-49-study"
def seesaw(s,arc,fixings,wear):
    f=Fig("used-seesaw","🪑️objects/used-seesaw",s,pen={50:.016,100:.012,200:.009,500:.006}[s])
    f.stack("concrete-crown","footing",[(0,0,.225,.225,14),(.025,0,.225,.225,14)],"cream","concrete",1.01)
    f.stack("post-and-flange","post",[(.025,0,.147,.147,12),(.044,0,.147,.147,12),(.045,0,.067,.067,12),(.336,0,.067,.067,12)],"teal-flat","steel-galvanised",1.07)
    f.stack("bearing-housing","post",[(.336,0,.102,.100,12),(.367,0,.102,.100,12),(.432,0,.072,.096,6)],"mustard-flat","steel-galvanised",1.11)
    f.path("pivot-axle","beam",[(0,.420,-.13,.027),(0,.420,.13,.027)],"brown-black","steel-worn",1.15)
    for j,z in enumerate([-.087,.087]):
        f.slab("pivot-cheek-"+str(j),"beam",[(-.196,.545),(-.084,.398),(.058,.390),(.162,.583),(.124,.65),(-.185,.599)],z-.008,z+.008,"teal-flat","steel-galvanised",1.22)
    for b,x0,x1,y0,y1 in [("beam-fore",-.028,1.694,.578,.882),("beam-aft",-1.749,-.028,.275,.578)]:
        f.slab(b,b,[(x0+.017,y0-.099),(x1+.017,y1-.099),(x1-.017,y1+.099),(x0-.017,y0+.099)],-.07,.07,"burnt-orange-flat","larch-weathered",1.20)
    for tag,b,x,y,zcolor in [("fore","beam-fore",1.38,.949,"mustard-flat"),("aft","beam-aft",-1.48,.446,"burnt-orange-flat")]:
        f.slab("seat-"+tag,b,[(x-.20,y-.056),(x+.20,y+.015),(x+.196,y+.056),(x-.20,y-.016)],-.150,.150,zcolor,"larch-fresh" if tag=="fore" else "larch-weathered",1.28)
    for tag,b,x,y in [("fore","beam-fore",1.054,.879),("aft","beam-aft",-1.154,.489)]:
        x1=x-.058;y1=y+.335
        f.path("handle-post-"+tag,b,[(x,y,0,.021),(x1,y1,0,.021)],"teal-flat","steel-painted",1.34)
        f.path("handle-cross-"+tag,b,[(x1,y1,-.180,.013),(x1,y1,.180,.013)],"mustard-flat","steel-worn",1.36)
        if wear:
            for j,z in enumerate([-.134,.134]):
                f.path(f"endgrip-{tag}-{j}",b,[(x1,y1,z-.039,.014),(x1,y1,z+.039,.014)],"brown-black","steel-painted",1.38)
    for tag,x in [("fore",1.50),("aft",-1.50)]:
        a0=math.asin(.10/.312)
        outer=[(x+.312*math.cos(a0+i*(math.pi-2*a0)/arc),-.1+.312*math.sin(a0+i*(math.pi-2*a0)/arc)) for i in range(arc+1)]
        a1=math.asin(.10/.205)
        inner=[(x+.205*math.cos(a1+i*(math.pi-2*a1)/arc),-.1+.205*math.sin(a1+i*(math.pi-2*a1)/arc)) for i in range(arc,-1,-1)]
        f.slab("tyre-"+tag,"tyre-"+tag,outer+inner,-.0975,.0975,"brown-black","rubber-tyre",1.14)
    for i,(x,z) in enumerate(fixings):
        f.orb("anchor-"+str(i),"post",(x,.05,z),(.011,.009,.011),"mustard-flat","steel-galvanised",1.10)
    ch=decisions(("Larch seesaw with a split bearing, paired T-handles and two half-buried tyres.","Lärchenwippe mit geteiltem Lager, zwei T-Griffen und zwei halb eingegrabenen Reifen."),("The beam rests on a ten-degree slope and the replacement seat is lighter than the hollowed old seat.","Der Balken ruht in zehn Grad Neigung. Das Ersatzbrett ist heller als der ausgehöhlte alte Sitz."),(f"{len(fixings)} visible base fasteners.",f"{len(fixings)} sichtbare Sockelschrauben."),("Small grain checks are omitted.","Kleine Holzrisse entfallen."))
    f.write(ch,ch,{"en":"Used larch seesaw and tyre stops.","de":"Gebrauchte Lärchenwippe mit Reifenanschlägen."} if s==50 else None)
if __name__=="__main__":
    seesaw(50,22,[(-.102,-.102),(-.102,.102),(.102,-.102),(.102,.102)],True)
    seesaw(100,16,[(-.102,-.102),(.102,.102)],True)
    seesaw(200,12,[(.102,.102)],False)
    seesaw(500,8,[],False)
