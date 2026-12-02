"""🌬️ Wall MVHR cabinet with four offset spigots and an impeller behind an inspection window."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-57-study"
def recovery(s,case,n,blade,stitches):
    f=Fig("mvhr-unit","🔌️appliances/mvhr-unit",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def rect(tag,b,l,r,bot,top,lo,hi,c,m,z):
        f.slab(tag,b,[(l,bot),(r,bot),(r,top),(l,top)],lo,hi,c,m,z)
    f.slab("cabinet","casing",case,-.12,.135,"cream","painted-steel",1.14)
    rect("wall-rail","casing",-.150,.150,.525,.595,.135,.150,"brown-black","galvanised-steel",1.08)
    rect("cover-rim","casing",-.293,.293,.007,.593,-.147,-.120,"burnt-orange-flat","painted-steel",1.16)
    rect("cover-face","casing",-.280,.280,.019,.581,-.150,-.145,"cream","painted-steel",1.18)
    for k,(x,z) in enumerate([(-.225,.070),(.075,.070),(-.075,-.070),(.225,-.070)]):
        f.stack("spigot-"+str(k),"spigots",[(.597,x,.049,.049,2),(.657,x,.049,.049,2),(.662,x,.048,.048,2)],"teal-flat","galvanised-steel",1.20,zc=z)
        f.stack("spigot-mouth-"+str(k),"spigots",[(.661,x,.040,.040,2),(.662,x,.040,.040,2)],"brown-black","epdm-seal",1.23,zc=z)
    for name,r,lo,hi,col,z in [("porthole",.123,-.152,-.147,"burnt-orange-flat",1.24),("inspection-glass",.112,-.1525,-.152,"teal-flat",1.26)]:
        poly=[(r*math.cos(math.tau*j/n),.300+r*math.sin(math.tau*j/n)) for j in range(n)]
        f.slab(name,"casing",poly,lo,hi,col,"polycarbonate",z)
    for i in range(7):
        a=math.tau*i/7
        pts=[(x*math.cos(a)-y*math.sin(a),.30+x*math.sin(a)+y*math.cos(a)) for x,y in blade]
        f.slab("supply-blade-"+str(i),"impeller",pts,-.151,-.144,"mustard-flat","pp-impeller",1.28)
    f.orb("supply-hub","impeller",(0,.300,-.150),(.035,.035,.005),"burnt-orange-flat","pp-impeller",1.29)
    f.path("lower-handle","casing",[(-.078,.041,-.146,.005),(-.066,.042,-.152,.0045),(.066,.042,-.152,.0045),(.078,.041,-.146,.005)],"brown-black","polycarbonate",1.30)
    f.orb("indicator","casing",(.215,.100,-.152),(.014,.014,.002),"teal-flat","polycarbonate",1.31)
    for i,x in enumerate(stitches):rect("filter-seam-"+str(i),"casing",x,x+.003,.450,.535,-.151,-.150,"mustard-flat","painted-steel",1.22)
    ch=decisions(("Wall ventilation cabinet with two offset pairs of top duct spigots.","Wandlüftungsgerät mit zwei versetzten Paaren oberer Kanalstutzen."),("The inspection window frames a seven-blade supply impeller above the low pull handle.","Das Sichtfenster rahmt das siebenflügelige Zuluftlaufrad über dem niedrigen Griff."),(f"{n} segments define the inspection ring.",f"{n} Segmente zeichnen den Fensterrahmen."),("Small fasteners are omitted.","Kleine Befestiger entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Mechanical ventilation unit with heat recovery.","de":"Mechanisches Lüftungsgerät mit Wärmerückgewinnung."} if s==50 else None)
if __name__=="__main__":
    recovery(50,[(-.30,.013),(-.287,0),(.287,0),(.30,.013),(.30,.587),(.287,.60),(-.287,.60),(-.30,.587)],24,[(.023,.008),(.049,.009),(.079,.025),(.093,.046),(.080,.061),(.057,.053),(.030,.033)],[-.181,-.161,-.141,.141,.161,.181])
    recovery(100,[(-.30,.015),(-.285,0),(.285,0),(.30,.015),(.30,.585),(.285,.60),(-.285,.60),(-.30,.585)],20,[(.023,.008),(.055,.011),(.086,.033),(.092,.048),(.079,.061),(.052,.049),(.030,.033)],[-.171,-.142,.142,.171])
    recovery(200,[(-.30,.017),(-.283,0),(.283,0),(.30,.017),(.30,.583),(.283,.60),(-.283,.60),(-.30,.583)],16,[(.023,.008),(.056,.013),(.092,.041),(.081,.061),(.048,.047),(.030,.033)],[-.155,.155])
    recovery(500,[(-.30,.019),(-.281,0),(.281,0),(.30,.019),(.30,.581),(.281,.60),(-.281,.60),(-.30,.581)],12,[(.023,.008),(.060,.015),(.092,.043),(.079,.061),(.030,.033)],[])
