"""🌀 Condensing dryer with removable lint filter, sliding condensate tank and large glazed door."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-62-study"
def dryer(s,cover,ventZ,tankWear,coilSteps):
    f=Fig("used-tumble-dryer","🔌️appliances/used-tumble-dryer",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("moving-blanket","blanket",-.450,.450,0,.016,-.375,.375,"burnt-orange-flat","moving-blanket",1.01)
    for i,x in enumerate([-.273,.228]):
        for j,z in enumerate([-.251,.251]):f.orb("foot-"+str(i)+str(j),"unit",(x,.028,z),(.019,.012,.019),"brown-black","foot-rubber",1.05)
    box("lower-frame","unit",-.320,.275,.031,.056,-.300,.300,"teal-flat","base-pp",1.08)
    for j,z in enumerate([-.300,.297]):
        box("enamel-side-"+str(j),"unit",-.320,.275,.056,.846,z,z+.003,"cream","enamel-steel",1.20)
    box("rear-cover","unit",-.320,-.316,.056,.846,-.298,.298,"teal-flat","enamel-steel",1.12)
    box("front-panel","unit",.270,.275,.056,.736,-.299,.299,"cream","enamel-steel",1.21)
    box("plinth-flap","unit",.275,.278,.056,.177,-.275,.275,"teal-flat","base-pp",1.23)
    for j,z in enumerate(ventZ):box("vent-"+str(j),"unit",.278,.279,.087,.151,z,z+.008,"brown-black","base-pp",1.24)
    f.board("top-cover","unit",cover,.830,.850,"mustard-flat","top-pp",1.29)
    f.run("drum-mouth","unit",[(.275,.471,.173,.173,2),(.277,.471,.171,.171,2)],"brown-black","stainless-steel",1.22)
    f.run("door-bezel","door",[(.276,.471,.217,.217,2),(.282,.471,.230,.230,2),(.305,.471,.228,.228,2),(.310,.471,.209,.209,2)],"burnt-orange-flat","door-abs",1.25)
    f.run("glass-port","door",[(.289,.471,.158,.158,2),(.308,.471,.155,.155,2),(.312,.471,.131,.131,2)],"teal-flat","door-glass",1.26)
    f.path("door-hinge","door",[(.282,.423,-.224,.009),(.282,.521,-.224,.009)],"mustard-flat","hinge-zinc",1.25)
    box("control-plate","unit",.245,.285,.736,.846,-.299,.100,"cream","fascia-abs",1.25)
    f.run("programme-selector","unit",[(.285,.791,.028,.028,2),(.309,.791,.026,.026,2)],"mustard-flat","fascia-abs",1.28,zc=-.060)
    box("timer-display","unit",.285,.286,.774,.811,-.250,-.130,"brown-black","display-glass",1.28)
    box("condensate-tank","tank",-.050,.245,.746,.836,.110,.290,"teal-flat","tank-pp",1.14)
    box("tank-fascia","tank",.245,.285,.736,.846,.100,.299,"mustard-flat","fascia-abs",1.26)
    box("tank-pull","tank",.285,.287,.798,.818,.127,.266,"brown-black","tank-pp",1.28)
    box("lint-filter","lint-filter",.210,.274,.293,.313,-.100,.100,"teal-flat","filter-pp",1.17)
    for i in [0,1]:
        pts=[(-.337,.636+.065*math.cos(math.pi*(i+j/coilSteps)),-.150+.067*math.sin(math.pi*(i+j/coilSteps)),.005) for j in range(coilSteps+1)]
        f.path("coiled-cord-"+str(i),"unit",pts,"brown-black","pvc-cable",1.23)
    if tankWear:f.path("tank-scuff","tank",[(.288,.764,.167,.0015),(.288,.764,.186,.0015),(.288,.769,.203,.0015)],"cream","fascia-abs",1.28)
    for sh in f.views["front"]:
        if sh["id"].startswith("coiled-cord-"):sh["z"]=1.09
    ch=decisions(("Used tumble dryer on a moving blanket.","Gebrauchter Wäschetrockner auf einer Umzugsdecke."),("The broad glazed door sits below the dial, display and condensate drawer.","Die breite Glastür liegt unter Drehknopf, Anzeige und Kondensatbehälter."),(f"{len(ventZ)} plinth vents.",f"{len(ventZ)} Lüftungsschlitze im Sockel."),("Fine lint particles are omitted.","Einzelne Flusen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used condensing tumble dryer.","de":"Gebrauchter Kondensationstrockner."} if s==50 else None)
if __name__=="__main__":
    dryer(50,[(0,-.300),(.594,-.300),(.605,-.289),(.605,.289),(.595,.300),(0,.300)],[-.243,-.215,-.187,-.159,-.131,-.103,-.075,-.047,-.019,.009,.037,.065,.093,.121,.149,.177,.205,.233],True,12)
    dryer(100,[(0,-.300),(.591,-.300),(.605,-.286),(.605,.286),(.591,.300),(0,.300)],[-.238,-.196,-.154,-.112,-.070,-.028,.014,.056,.098,.140,.182,.224],True,9)
    dryer(200,[(0,-.300),(.589,-.300),(.605,-.284),(.605,.284),(.589,.300),(0,.300)],[-.230,-.167,-.104,-.041,.022,.085,.148,.211],False,7)
    dryer(500,[(0,-.300),(.587,-.300),(.605,-.282),(.605,.282),(.587,.300),(0,.300)],[-.219,-.111,-.003,.105,.213],False,5)
