"""🔌 Silenced container genset with double louvre banks, cylindrical roof silencer and working rain flaps."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-75-study"
def genset(s,slats,hinges,clips):
    f=Fig("diesel-generator","🏗️machinery/diesel-generator",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("skid","container",-3.03,3.03,0,.20,-1.22,1.22,"teal-flat","container-steel",1.01)
    box("enclosure","container",-3,3,.20,2.50,-1.19,1.19,"mustard-flat","container-steel",1.08)
    box("roof","container",-3.03,3.03,2.50,2.58,-1.22,1.22,"teal-flat","container-steel",1.18)
    for k,z in enumerate([-1.218,1.19]):
        for j,x in enumerate([-2.85,-.76]):
            box("louvre-bank-"+str(k)+str(j),"container",x,x+1.91,.50,2.10,z,z+.028,"teal-flat","galvanised-steel",1.12)
            for i in range(slats):
                y=.55+i*1.45/max(1,slats-1)
                box(f"slat-{k}-{j}-{i}","container",x+.048,x+1.865,y,y+.034,z-.007,z+.034,"cream","aluminium",1.13)
    for j,(x,u) in enumerate([(1.50,2.25),(2.35,2.85)]):
        box("service-door-"+str(j),"container",x,u,.45,2.15,-1.202,-1.188,"burnt-orange-flat","container-steel",1.14)
        box("lever-"+str(j),"container",u-.15,u-.055,1.22,1.266,-1.232,-1.202,"teal-flat","aluminium",1.16)
        for k,y in enumerate(hinges):box("hinge-"+str(j)+str(k),"container",x-.014,x+.037,y,y+.096,-1.214,-1.202,"mustard-flat","galvanised-steel",1.15)
    box("end-door","container",3.0,3.012,.45,2.15,-.50,.50,"burnt-orange-flat","container-steel",1.14)
    f.run("silencer","silencer",[(-2.01,2.965,.212,.212,2),(-1.94,2.965,.285,.285,2),(.14,2.965,.285,.285,2),(.21,2.965,.222,.222,2)],"cream","exhaust-steel",1.21,zc=-.90)
    for j,x in enumerate(clips):f.run("silencer-band-"+str(j),"silencer",[(x,2.965,.29,.29,2),(x+.045,2.965,.29,.29,2)],"burnt-orange-flat","galvanised-steel",1.22,zc=-.90)
    f.stack("vertical-stack","stack",[(3.10,-1.20,.10,.10,2),(3.47,-1.20,.10,.10,2)],"teal-flat","exhaust-steel",1.23,zc=-.90)
    f.stack("hinged-rain-cap","cap-flap",[(3.480,-1.20,.15,.15,2),(3.515,-1.20,.15,.15,2),(3.565,-1.20,.027,.027,2)],"burnt-orange-flat","exhaust-steel",1.24,zc=-.90)
    f.slab("cooler-outlet","outlet-hood",[(1.90,2.576),(3.03,2.576),(3.03,3.25),(2.20,3.25)],-.89,.89,"teal-flat","galvanised-steel",1.20)
    box("weather-flap","outlet-flap",3.011,3.046,2.62,3.25,-.85,.85,"burnt-orange-flat","aluminium",1.23)
    ch=decisions(("Two ventilation banks and rust-red service doors mark the silenced generator container.","Zwei Lüfterfelder und rostrote Wartungstüren gliedern den schallgedämmten Generatorcontainer."),("The exhaust rain cap and the radiator weather flap hinge independently above the roof.","Auspuffregenklappe und Kühlerauslassklappe bewegen sich unabhängig über dem Dach."),(f"{slats} slats per inlet.",f"{slats} Lamellen je Einlass."),("Door keyways are omitted.","Türschlüssellöcher entfallen."))
    f.write(ch,ch,{"en":"Containerised diesel generator.","de":"Dieselgenerator im Container."} if s==50 else None)
if __name__=="__main__":
    genset(50,15,[.57,1.23,1.89],[-1.72,-.34])
    genset(100,10,[.62,1.84],[-1.70,-.34])
    genset(200,7,[1.22],[-1.50])
    genset(500,4,[],[])
