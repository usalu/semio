"""🌡️ Angled brass radiator valve with a ribbed thermostat head, union and compression tail."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-59-study"
def valve(s,n,grooves,marks):
    f=Fig("thermostatic-radiator-valve","🔌️appliances/thermostatic-radiator-valve",s,pen={50:.0009,100:.0007,200:.0005,500:.0004}[s])
    f.stack("vertical-tail","body",[(-.080,0,.0105,.0105,2),(-.029,0,.0105,.0105,2)],"mustard-flat","brass",1.04)
    f.stack("inlet-nut","body",[(-.046,0,.012,.01386,5),(-.032,0,.012,.01386,5)],"burnt-orange-flat","brass",1.07)
    f.stack("inlet-neck","body",[(-.034,0,.0104,.0104,2),(-.017,0,.012,.012,2),(-.007,0,.015,.015,2)],"mustard-flat","brass",1.08)
    f.orb("ball-body","body",(0,0,-.004),(.015,.015,.020),"mustard-flat","brass",1.11)
    f.run("outlet-pipe","body",[(.004,0,.013,.013,2),(.020,0,.013,.013,2),(.028,0,.0105,.0105,2),(.058,0,.0105,.0105,2)],"mustard-flat","brass",1.08)
    f.run("tail-union","body",[(.017,0,.015,.0173,6),(.031,0,.015,.0173,6)],"burnt-orange-flat","brass",1.12)
    def disc(tag,b,r,lo,hi,c,m,z):
        f.slab(tag,b,[(r*math.cos(math.tau*j/n),r*math.sin(math.tau*j/n)) for j in range(n)],lo,hi,c,m,z)
    disc("fixed-collar","head",.0205,-.036,-.018,"teal-flat","brass",1.15)
    disc("scale-band","knob",.0265,-.048,-.035,"mustard-flat","abs-plastic",1.17)
    disc("ribbed-grip","knob",.0263,-.072,-.0475,"cream","abs-plastic",1.18)
    disc("sensor-cap","knob",.024,-.093,-.0715,"cream","abs-plastic",1.19)
    for i in range(grooves):
        a=math.tau*i/grooves;x=.024*math.cos(a);y=.024*math.sin(a)
        f.path("grip-groove-"+str(i),"knob",[(x,y,-.087,.0007),(x,y,-.073,.0007)],"mustard-flat","abs-plastic",1.21)
    for i in range(marks):
        a=math.tau*i/marks
        f.path("setting-"+str(i),"knob",[(.022*math.cos(a),.022*math.sin(a),-.048,.0006),(.026*math.cos(a),.026*math.sin(a),-.048,.0006)],"brown-black","abs-plastic",1.22)
    f.slab("indicator","knob",[(-.0055,.0035),(.0055,.0035),(0,.008)],-.0936,-.0924,"burnt-orange-flat","abs-plastic",1.24)
    ch=decisions(("Angle valve with compression inlet, horizontal tail and projecting sensor.","Eckventil mit Klemmringanschluss, seitlicher Verschraubung und vorstehendem Fühler."),("The cream handwheel sits on an ochre setting band.","Das cremefarbene Handrad sitzt auf einem ockerfarbenen Einstellring."),(f"{grooves} grip grooves.",f"{grooves} Griffrillen."),("Small cast lettering is omitted.","Kleine Gussbeschriftungen entfallen."))
    f.write(ch if s in [50,100] else None,ch,{"en":"Thermostatic radiator valve.","de":"Thermostatisches Heizkörperventil."} if s==50 else None)
if __name__=="__main__":
    valve(50,24,12,6)
    valve(100,20,8,5)
    valve(200,16,6,3)
    valve(500,12,4,0)
