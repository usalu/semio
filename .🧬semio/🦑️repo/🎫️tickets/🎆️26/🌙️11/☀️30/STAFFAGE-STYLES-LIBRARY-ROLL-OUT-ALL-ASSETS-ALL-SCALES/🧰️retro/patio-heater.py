"""🌡️ Freestanding mushroom heater with reflector, burner guard and curved cylinder door."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-42-study"

def mushroom(s,vents,guard,trim):
    f=Fig("patio-heater","🪑️objects/patio-heater",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.turned("weighted-dish","base",[(0,0),(0,.212),(.008,.231),(.022,.235),(.032,.223),(.040,.203),(.040,0)],"burnt-orange-flat","powder-steel",2.01)
    f.turned("housing-sill","base",[(.039,.176),(.041,.207),(.098,.210),(.103,.203),(.103,.193),(.045,.176)],"teal-flat","powder-steel",2.07)
    f.turned("housing-lid","base",[(.658,0),(.658,.207),(.690,.211),(.706,.208),(.728,.182),(.730,.065),(.730,0)],"mustard-flat","powder-steel",2.22)
    for tag,b,angles,col in [("housing","base",range(-44,226,9),"teal-flat"),("service-door","door",range(225,316,5),"burnt-orange-flat")]:
        sweep=list(angles)
        profile=[(.210*math.cos(math.radians(a)),.210*math.sin(math.radians(a))) for a in sweep]+[(.204*math.cos(math.radians(a)),.204*math.sin(math.radians(a))) for a in reversed(sweep)]
        yz=[tuple(f.loc(b,(x,.100,z))[1:]) for x,z in profile];start=.100-f.rest[b]["o"][1];end=.660-f.rest[b]["o"][1]
        f.shape(kit.VIEWS,{**f.base(tag,b,col,2.13,"body"),"kind":"poly","points":kit.pts(yz),"closed":True,"solid":{"kind":"extruded","sweep":"u","z0":start,"z1":end}})
        f.solid(tag,"extrude",b,col,"powder-steel","body",{"profile":kit.pts(yz),"plane":"yz","from":start,"to":end})
    for i,y in enumerate(vents):
        f.path("door-louvre-"+str(i),"door",[(-.068,y,-.200,.003),(0,y,-.212,.003),(.068,y,-.200,.003)],"brown-black","powder-steel",2.25,slender=True)
    f.orb("door-latch","door",(.111,.510,-.178),(.012,.029,.010),"mustard-flat","plastic-black",2.23,steps=8)
    f.turned("fuel-cylinder","bottle",[(.010,0),(.010,.102),(.032,.139),(.082,.150),(.426,.150),(.466,.143),(.501,.111),(.524,.057),(.526,0)],"mustard-flat","bottle-steel",2.05)
    f.turned("mast","pole",[(-.018,0),(-.018,.030),(.954,.030),(.966,.032),(.969,0)],"mustard-flat","stainless-brushed",2.11)
    f.turned("valve-head","burner-head",[(0,0),(0,.093),(.011,.108),(.124,.114),(.140,.105),(.140,0)],"teal-flat","powder-steel",2.15)
    f.turned("burner-cage","burner-head",[(.140,0),(.140,.106),(.148,.110),(.342,.110),(.351,.105),(.351,0)],"burnt-orange-flat","stainless-hot",2.18)
    for i,angle in enumerate(guard):
        r=math.radians(angle);x,z=.112*math.cos(r),.112*math.sin(r)
        f.path("screen-rod-"+str(i),"burner-head",[(x,1.804,z,.003),(x,2.010,z,.003)],"cream","stainless-brushed",2.20,slender=True)
    f.run("heat-control","knob",[(.089,1.742,.023,.023,3),(.113,1.742,.024,.024,3),(.117,1.742,.019,.019,3)],"brown-black","plastic-black",2.24)
    f.turned("reflector","reflector",[(.049,.390),(.052,.400),(.060,.399),(.076,.360),(.117,.266),(.161,.160),(.196,.061),(.200,.035),(.200,0),(.194,0),(.189,.060),(.155,.156),(.110,.261),(.071,.355)],"mustard-flat","alu-reflector",2.26)
    f.turned("reflector-cap","reflector",[(.189,0),(.189,.051),(.207,.048),(.224,.018),(.225,0)],"teal-flat","alu-reflector",2.29)
    for i,z in enumerate([-.160,.160]):
        f.orb("transport-wheel-"+str(i),"wheels",(-.260,.050,z),(.045,.045,.015),"brown-black","plastic-black",2.13,steps=12)
        if trim:f.orb("wheel-hub-"+str(i),"wheels",(-.260,.050,z),(.017,.017,.016),"cream","stainless-brushed",2.16,steps=8)
    ch=decisions(("Mushroom patio heater with a low round cylinder housing and broad shallow reflector.","Terrassenheizpilz mit rundem Flaschenkasten und breitem flachem Reflektor."),("The curved access door swings clear of the separate cylinder while the control knob stays on the burner head.","Die gewölbte Tür schwenkt vor der getrennten Flasche auf; der Regler sitzt am Brennerkopf."),(f"{len(vents)} dark slots mark the service door.",f"{len(vents)} dunkle Schlitze gliedern die Wartungstür."),("Fine screen perforations are omitted.","Feine Gitterlöcher entfallen."))
    f.write(ch,ch,{"en":"Freestanding mushroom heater with wheeled base.","de":"Freistehender Heizpilz mit rollbarem Sockel."} if s==50 else None)

if __name__=="__main__":
    mushroom(50,[.162,.184,.206,.228,.250,.513,.535,.557,.579,.601],[0,30,60,90,120,150,180,210,240,270,300,330],True)
    mushroom(100,[.170,.202,.234,.522,.555,.588],[0,45,90,135,180,225,270,315],True)
    mushroom(200,[.180,.222,.544,.582],[0,90,180,270],False)
    mushroom(500,[.193,.560],[],False)
