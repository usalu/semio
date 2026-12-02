"""♨️ Castored oil radiator with individual pressed fins, two headers and a wound lead."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-61-study"
def heater(s,centres,th,fin,press,turns):
    f=Fig("used-oil-filled-radiator","🔌️appliances/used-oil-filled-radiator",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    f.slab("moving-pad","blanket",[(-.225,0),(.225,0),(.225,.011),(.212,.012),(-.222,.012)],-.300,.300,"burnt-orange-flat","felt-pad",1.01)
    for i,z in enumerate(centres):
        f.slab("pressed-fin-"+str(i),"fins",fin,z-th,z+th,"cream","enamelled-steel",1.15+i*.0001)
        if press:f.slab("oil-channel-"+str(i),"fins",[(-.018,.120),(.018,.120),(.015,.604),(.009,.623),(-.010,.623),(-.016,.604)],z+th,z+th+.0015,"mustard-flat","enamelled-steel",1.16+i*.0001)
    for j,y in enumerate([.124,.612]):f.path("header-"+str(j),"fins",[(0,y,-.132,.016),(0,y,.218,.016)],"mustard-flat","enamelled-steel",1.12)
    for j,z in enumerate([-.0825,.1695]):
        f.slab("cross-foot-"+str(j),"feet",[(-.125,.064),(.125,.064),(.125,.074),(.108,.084),(-.108,.084),(-.125,.074)],z-.015,z+.015,"teal-flat","painted-steel",1.09)
        for k,x in enumerate([-.1,.1]):
            f.orb("wheel-"+str(j)+str(k),"castors",(x,.032,z),(.020,.020,.009),"brown-black","castor-rubber",1.07)
            f.path("fork-"+str(j)+str(k),"castors",[(x,.033,z,.005),(x+.005,.066,z,.007)],"mustard-flat","castor-polyamide",1.08)
    f.slab("end-housing","housing",[(-.051,.107),(.052,.107),(.060,.129),(.060,.605),(.047,.632),(-.043,.632),(-.060,.608),(-.060,.137)],-.2005,-.1355,"teal-flat","housing-plastic",1.19)
    f.slab("rocker-panel","housing",[(-.025,.467),(.025,.467),(.025,.497),(-.025,.497)],-.2085,-.2005,"burnt-orange-flat","knob-plastic",1.22)
    f.orb("dial","knob",(0,.552,-.2105),(.022,.022,.010),"mustard-flat","knob-plastic",1.23)
    for i in range(turns):
        xshift=i*.003
        for half in [0,1]:
            pts=[(xshift+.024*math.sin(math.pi*(half+j/8)),.262+.090*math.cos(math.pi*(half+j/8)),-.216-i*.0015,.003) for j in range(9)]
            f.path("flex-"+str(i)+str(half),"housing",pts,"brown-black","pvc-cord",1.21)
    for sh in f.views["front"]:
        if sh["id"].startswith("pressed-fin-"):sh["z"]=1.24
    ch=decisions(("Mobile oil-filled heater, castors and end-mounted thermostat.","Mobiler Ölradiator mit Laufrollen und stirnseitigem Thermostat."),("Pressed steel fins are joined by upper and lower oil headers.","Gepresste Stahlrippen sind über zwei Sammelrohre verbunden."),(f"{len(centres)} fin groups and {turns} cord turns.",f"{len(centres)} Rippengruppen und {turns} Kabelwindungen."),("Individual paint chips are omitted.","Einzelne Lackabplatzer entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used portable oil radiator.","de":"Gebrauchter fahrbarer Ölradiator."} if s==50 else None)
if __name__=="__main__":
    heater(50,[-.125,-.083,-.041,.001,.043,.085,.127,.169,.211],.0105,[(-.048,.084),(.049,.084),(.069,.106),(.075,.144),(.071,.578),(.075,.609),(.061,.641),(.039,.652),(-.040,.652),(-.062,.641),(-.075,.612),(-.071,.575),(-.074,.136),(-.065,.104)],True,3)
    heater(100,[-.125,-.083,-.041,.001,.043,.085,.127,.169,.211],.011,[(-.049,.084),(.050,.084),(.075,.129),(.071,.581),(.075,.611),(.061,.642),(.040,.652),(-.041,.652),(-.065,.638),(-.075,.609),(-.071,.577),(-.074,.132)],False,2)
    heater(200,[-.120,-.067,-.014,.039,.092,.145,.207],.015,[(-.048,.084),(.050,.084),(.075,.130),(.072,.587),(.074,.616),(.049,.652),(-.044,.652),(-.074,.617),(-.072,.583),(-.074,.132)],False,2)
    heater(500,[-.114,-.035,.044,.123,.201],.021,[(-.048,.084),(.051,.084),(.074,.134),(.074,.611),(.048,.652),(-.046,.652),(-.074,.610),(-.074,.134)],False,1)
