"""⚙ Flanged dry-rotor circulator with a vertical finned motor and bolted transit blanks."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-71-study"
def circulator(s,ribs,bolts,slots):
    f=Fig("used-dry-rotor-inline-pump","🧱️components/used-dry-rotor-inline-pump",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.30,-.05,.20]):
        box("runner-"+str(i),"pallet",0,.80,0,.022,z,z+.10,"burnt-orange-flat","softwood",1.01)
        for j,x in enumerate([0,.348,.696]):box("block-"+str(i)+str(j),"pallet",x,x+.104,.022,.1,z,z+.10,"mustard-flat","softwood",1.02)
    for j,x in enumerate([0,.348,.696]):box("crossboard-"+str(j),"pallet",x,x+.104,.10,.122,-.30,.30,"burnt-orange-flat","softwood",1.03)
    for j,z in enumerate([-.30,-.17,-.05,.07,.19]):box("deck-"+str(j),"pallet",0,.80,.122,.144,z,z+.11,"mustard-flat","softwood",1.04)
    for j,x in enumerate([.22,.51]):box("retaining-chock-"+str(j),"pallet",x,x+.07,.144,.204,-.10,.10,"burnt-orange-flat","softwood",1.05)
    box("foot","pump",.29,.51,.144,.169,-.09,.09,"teal-flat","cast-iron",1.08)
    box("pedestal","pump",.33,.47,.169,.214,-.06,.06,"teal-flat","cast-iron",1.09)
    f.stack("volute","pump",[(.214,.40,.072,.076,2),(.23,.394,.109,.115,2),(.29,.393,.135,.134,2),(.354,.40,.126,.127,2),(.374,.40,.135,.135,2)],"teal-flat","cast-iron",1.11)
    f.run("inline-necks","pump",[(.242,.304,.050,.050,2),(.558,.304,.050,.050,2)],"teal-flat","cast-iron",1.12)
    for j,(x,u,xb,ub) in enumerate([(.22,.242,.208,.22),(.558,.58,.58,.592)]):
        f.run("flange-"+str(j),"pump",[(x,.304,.10,.10,2),(u,.304,.10,.10,2)],"burnt-orange-flat","cast-iron",1.14)
        f.run("transit-blank-"+str(j),"blanks",[(xb,.304,.10,.10,2),(ub,.304,.10,.10,2)],"mustard-flat","steel",1.15)
        for k,t in enumerate(bolts):
            y=.304+.079*math.sin(t);z=.079*math.cos(t)
            f.run("flange-bolt-"+str(j)+str(k),"blanks",[(xb-.006,y,.009,.009,4),(ub+.006,y,.009,.009,4)],"teal-flat","steel",1.16,zc=z)
    f.stack("cover-and-lantern","pump",[(.374,.4,.142,.142,2),(.392,.4,.142,.142,2),(.401,.40,.085,.085,2),(.46,.40,.051,.052,2),(.52,.40,.082,.084,2),(.536,.40,.089,.089,2)],"teal-flat","cast-iron",1.17)
    f.stack("motor","pump",[(.536,.4,.093,.093,2),(.55,.4,.099,.099,2),(.79,.4,.099,.099,2),(.8,.4,.092,.092,2)],"burnt-orange-flat","painted-aluminium",1.18)
    for j in range(ribs):
        t=2*math.pi*j/ribs;x=.4+.099*math.cos(t);z=.099*math.sin(t)
        box("motor-fin-"+str(j),"pump",x-.003,x+.003,.55,.787,z-.003,z+.003,"mustard-flat","painted-aluminium",1.19)
    box("electrical-box","pump",.34,.46,.60,.72,-.165,-.085,"teal-flat","polyamide",1.21)
    box("typeplate","pump",.36,.44,.61,.64,-.1665,-.165,"cream","aluminium",1.22)
    f.stack("vented-cowl","pump",[(.8,.4,.104,.104,2),(.885,.4,.104,.104,2),(.911,.4,.093,.093,2),(.92,.4,.060,.060,2)],"burnt-orange-flat","steel-sheet",1.21)
    for j,x in enumerate(slots):box("vent-slot-"+str(j),"pump",x,x+.009,.918,.920,-.026,.026,"teal-flat","steel-sheet",1.23)
    ch=decisions(("Inline cast pump with two blanked circular flanges below a vertical finned motor.","Inline-Gusspumpe mit zwei blind verschlossenen Rundflanschen unter einem senkrechten Rippenmotor."),("The two transit blanks detach from the pipe necks. A side terminal box and vented fan cowl identify the drive.","Die beiden Transportblindflansche lösen sich von den Rohrstutzen. Seitlicher Klemmkasten und belüftete Haube kennzeichnen den Antrieb."),(f"{ribs} longitudinal cooling fins.",f"{ribs} längs laufende Kühlrippen."),("Fine fan perforations are omitted.","Feine Lüfterlochungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used dry-rotor inline circulation pump.","de":"Gebrauchte Trockenläufer-Inlinepumpe."} if s==50 else None)
if __name__=="__main__":
    circulator(50,16,[.785,2.356,3.927,5.498],[.373,.395,.417])
    circulator(100,12,[.785,2.356,3.927,5.498],[.38,.41])
    circulator(200,8,[.785,3.927],[.395])
    circulator(500,5,[],[])
