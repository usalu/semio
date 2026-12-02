"""🌬️ Five swept vanes inside a shallow bell-mouth wall extractor with four motor stays."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-55-study"
def extractor(s,sectors,blade,bolts):
    f=Fig("duct-fan","🔌️appliances/duct-fan",s,pen={50:.002,100:.0015,200:.001,500:.0008}[s])
    def pos(r,a):return (r*math.cos(a),r*math.sin(a))
    for j in range(sectors):
        a,b=[math.tau*i/sectors for i in (j,j+1)]
        def square(t):
            r=.11/max(abs(math.sin(t)),abs(math.cos(t)))
            return pos(min(r,.149),t)
        f.slab("mount-sector-"+str(j),"plate",[square(a),square(b),pos(.096,b),pos(.096,a)],-.045,-.033,"cream","abs-plastic",1.14)
        for tag,r,ri,lo,hi,col,z in [("nozzle",.100,.088,-.045,-.015,"mustard-flat",1.18),("duct",.100,.096,-.015,.045,"teal-flat",1.08),("return",.104,.094,.0375,.045,"burnt-orange-flat",1.10)]:
            f.slab(tag+str(j),"ring",[pos(r,a),pos(r,b),pos(ri,b),pos(ri,a)],lo,hi,col,"abs-plastic",z)
    for i in range(4):
        t=math.pi*(.25+i/2)
        f.path("spider-arm-"+str(i),"ring",[(.021*math.cos(t),.021*math.sin(t),.016,.005),(.090*math.cos(t),.090*math.sin(t),.018,.005)],"teal-flat","abs-plastic",1.16)
    for i in range(5):
        a=math.tau*i/5
        pts=[(x*math.cos(a)-y*math.sin(a),x*math.sin(a)+y*math.cos(a)) for x,y in blade]
        f.slab("swept-blade-"+str(i),"rotor",pts,-.0316,-.0054,"burnt-orange-flat","abs-plastic",1.22)
    disc=[pos(.034,math.tau*j/sectors) for j in range(sectors)]
    f.slab("motor-hub","rotor",disc,-.040,.009,"teal-flat","motor-housing",1.25)
    f.orb("hub-cap","rotor",(0,0,-.040),(.012,.012,.004),"mustard-flat","motor-housing",1.27)
    for i,(x,y) in enumerate(bolts):
        f.orb("mount-screw-"+str(i),"plate",(x,y,-.0465),(.004,.004,.0025),"brown-black","motor-housing",1.27)
    ch=decisions(("Wall extract fan with a square plate, four stays and a short outlet.","Wandlüfter mit Montageplatte, vier Stegen und kurzem Stutzen."),("Five orange blades curve around the teal hub inside an ochre bell mouth.","Fünf orange Schaufeln schwingen um die türkise Nabe in der ockerfarbenen Einlaufdüse."),(f"{sectors} segments define the shroud.",f"{sectors} Segmente bilden den Mantel."),("The fine motor label is omitted.","Das kleine Motorschild entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Wall-mounted axial extract fan.","de":"Axialer Wand-Abluftventilator."} if s==50 else None)
if __name__=="__main__":
    extractor(50,24,[(.022,-.005),(.043,-.004),(.064,.009),(.080,.028),(.082,.045),(.073,.064),(.060,.074),(.055,.058),(.046,.044),(.028,.028),(.019,.017)],[(-.096,-.096),(-.096,.096),(.096,-.096),(.096,.096)])
    extractor(100,16,[(.022,-.005),(.049,0),(.070,.016),(.082,.037),(.076,.060),(.060,.074),(.049,.048),(.021,.021)],[(-.096,-.096),(.096,.096)])
    extractor(200,12,[(.022,-.005),(.055,.004),(.081,.030),(.079,.053),(.060,.074),(.047,.046),(.020,.020)],[(-.096,-.096),(.096,.096)])
    extractor(500,8,[(.022,-.005),(.060,.008),(.082,.038),(.062,.074),(.043,.043),(.020,.020)],[(-.096,-.096)])
