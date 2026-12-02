"""🌡️ Square wall thermostat with a shallow LCD and a turning circular set-point dial."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-58-study"
def roomstat(s,edge,n,ticks,segments):
    f=Fig("room-thermostat","🔌️appliances/room-thermostat",s,pen={50:.0012,100:.0009,200:.0007,500:.0005}[s])
    f.slab("enclosure","housing",edge,-.0015,.0135,"cream","abs-plastic",1.08)
    f.slab("lcd","housing",[(-.018,.016),(.018,.016),(.018,.037),(-.018,.037)],-.0018,-.0012,"teal-flat","lcd-glass",1.12)
    for i,(x,y,xx,yy) in enumerate(segments):
        f.path("lcd-segment-"+str(i),"housing",[(x,y,-.002,.00065),(xx,yy,-.002,.00065)],"cream","lcd-glass",1.14)
    f.orb("heat-call","housing",(.0315,.0265,-.0015),(.0035,.0035,.002),"burnt-orange-flat","led-lens",1.15)
    for name,r,lo,hi,col,z in [("dial-base",.021,-.010,-.0015,"brown-black",1.17),("dial-cap",.0196,-.013,-.009,"mustard-flat",1.19)]:
        pts=[(r*math.cos(math.tau*j/n),-.014+r*math.sin(math.tau*j/n)) for j in range(n)]
        f.slab(name,"dial",pts,lo,hi,col,"abs-plastic",z)
    f.slab("dial-index","dial",[(-.002,-.010),(.002,-.010),(.001,.0035),(-.001,.0035)],-.0135,-.0125,"burnt-orange-flat","abs-plastic",1.22)
    for i in range(ticks):
        a=math.pi*(.10+.80*i/max(ticks-1,1))
        f.path("dial-tick-"+str(i),"housing",[(.023*math.cos(a),-.014+.023*math.sin(a),-.0017,.00045),(.026*math.cos(a),-.014+.026*math.sin(a),-.0017,.00045)],"brown-black","abs-plastic",1.16)
    ch=decisions(("Square thermostat with a small LCD, call lamp and circular dial.","Quadratischer Thermostat mit LCD, Anforderungsleuchte und rundem Stellrad."),("The ochre dial projects beyond the cream case.","Das ockerfarbene Stellrad springt vor der cremefarbenen Hülle vor."),(f"{ticks} setting ticks.",f"{ticks} Einstellmarken."),("Mould seams are omitted.","Formtrennnähte entfallen."))
    f.write(ch if s in [50,100] else None,ch,{"en":"Electronic room thermostat.","de":"Elektronischer Raumthermostat."} if s==50 else None)
if __name__=="__main__":
    roomstat(50,[(-.045,-.039),(-.039,-.045),(.039,-.045),(.045,-.039),(.045,.039),(.039,.045),(-.039,.045),(-.045,.039)],24,7,[(-.012,.031,-.006,.031),(-.006,.031,-.006,.027),(-.012,.026,-.006,.026),(-.012,.026,-.012,.022),(-.012,.021,-.006,.021),(.001,.031,.007,.031),(.001,.031,.001,.021),(.007,.031,.007,.021),(.001,.021,.007,.021)])
    roomstat(100,[(-.045,-.038),(-.038,-.045),(.038,-.045),(.045,-.038),(.045,.038),(.038,.045),(-.038,.045),(-.045,.038)],20,5,[(-.010,.031,-.004,.031),(-.004,.031,-.004,.026),(-.01,.026,-.004,.026),(-.01,.026,-.01,.021),(.002,.021,.002,.031),(.008,.021,.008,.031)])
    roomstat(200,[(-.045,-.037),(-.037,-.045),(.037,-.045),(.045,-.037),(.045,.037),(.037,.045),(-.037,.045),(-.045,.037)],16,3,[])
    roomstat(500,[(-.045,-.036),(-.036,-.045),(.036,-.045),(.045,-.036),(.045,.036),(.036,.045),(-.036,.045),(-.045,.036)],12,0,[])
