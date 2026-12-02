"""📻 Countertop microwave with a pair of rotary controls, hinged glaze and a glass carousel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-61-study"
def microwave(s,ventX,meshY,glass,sticker):
    f=Fig("used-microwave-oven","🔌️appliances/used-microwave-oven",s,pen={50:.0040,100:.0032,200:.0024,500:.0016}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("cardboard-pad","pad",-.020,.460,0,.008,-.190,.205,"mustard-flat","corrugated-board",1.01)
    for i,x in enumerate([.033,.406]):
        for j,z in enumerate([-.111,.140]):f.orb("foot-"+str(i)+str(j),"base",(x,.015,z),(.011,.007,.011),"brown-black","pp-plastic",1.04)
    box("base-pan","base",0,.44,.018,.021,-.135,.165,"burnt-orange-flat","galv-steel",1.08)
    box("back-cover","housing",0,.44,.019,.266,.161,.165,"teal-flat","galv-steel",1.12)
    box("left-panel","side-l",0,.004,.019,.266,-.135,.165,"cream","painted-steel",1.20)
    box("right-panel","side-r",.436,.440,.019,.266,-.135,.165,"cream","painted-steel",1.20)
    box("top-cover","top",0,.440,.262,.266,-.135,.165,"cream","painted-steel",1.26)
    for i,x in enumerate(ventX):box("vent-"+str(i),"top",x,x+.003,.266,.2663,.034,.124,"teal-flat","painted-steel",1.27)
    box("cavity-back","cavity",.010,.325,.036,.248,.152,.160,"cream","cavity-paint",1.11)
    box("cavity-floor","cavity",.010,.325,.036,.041,-.134,.160,"cream","cavity-paint",1.11)
    box("cavity-partition","cavity",.322,.326,.036,.248,-.134,.160,"mustard-flat","cavity-paint",1.13)
    f.stack("glass-carousel","turntable",[(.048,.1675,.032,.032,2),(.054,.1675,.120,.120,2),(.061,.1675,.1225,.1225,2),(.063,.1675,.118,.118,2)],"teal-flat","borosilicate",1.15,zc=.0125)
    box("door-frame","door",0,.319,.0195,.2645,-.170,-.135,"teal-flat","abs-aged",1.22)
    f.slab("viewing-window","door",glass,-.171,-.169,"brown-black","door-glass",1.23)
    for i,y in enumerate(meshY):box("window-mesh-"+str(i),"door",.054,.256,y,y+.001,-.172,-.170,"teal-flat","door-glass",1.24)
    box("control-strip","panel",.320,.440,.019,.266,-.170,-.135,"mustard-flat","abs-aged",1.23)
    for k,y,r in [("power",.203,.016),("timer",.128,.019)]:
        f.orb("dial-"+k,"knob-"+k,(.38,y,-.178), (r,r,.009),"cream","abs-aged",1.26)
        f.path("pointer-"+k,"knob-"+k,[(.380,y,-.188,.0015),(.382,y+r*.72,-.188,.0015)],"brown-black","abs-black",1.27)
    box("door-release","panel",.350,.410,.048,.070,-.178,-.170,"burnt-orange-flat","abs-aged",1.25)
    f.path("cord-drop","cord",[(.396,.134,.167,.003),(.397,.066,.181,.003),(.396,.012,.185,.003)],"brown-black","pvc-cord",1.16)
    f.path("cord-run","cord",[(.396,.012,.185,.003),(.285,.010,.185,.003),(.111,.011,.185,.003)],"brown-black","pvc-cord",1.16)
    box("mains-plug","cord",.060,.112,.008,.036,.171,.199,"teal-flat","pvc-cord",1.18)
    if sticker:box("price-sticker","top",.359,.414,.266,.2663,-.081,-.039,"burnt-orange-flat","corrugated-board",1.28)
    for sh in f.views["plan"]:
        if sh["id"]=="top-cover" or sh["id"].startswith(("vent-","price-sticker")):sh["z"]+=1
    ch=decisions(("Countertop microwave on a sheet of card.","Tischmikrowelle auf einer Kartonunterlage."),("Two rotary controls and a separate release sit beside the dark oven window.","Zwei Drehregler und eine Öffnungstaste flankieren das dunkle Garraumfenster."),(f"{len(ventX)} top slots.",f"{len(ventX)} Lüftungsschlitze im Deckel."),("Individual window perforations are omitted.","Einzelne Fensterlochungen entfallen."))
    f.write(ch if s<=100 else None,ch,{"en":"Used microwave oven with a glass turntable.","de":"Gebrauchte Mikrowelle mit Glasdrehteller."} if s==50 else None)
if __name__=="__main__":
    microwave(50,[.064,.074,.084,.094,.104,.114,.124,.134,.144,.154,.164],[.084,.099,.114,.129,.144,.159,.174,.189,.204],[(.045,.077),(.055,.066),(.255,.066),(.265,.076),(.265,.207),(.254,.218),(.056,.218),(.045,.206)],True)
    microwave(100,[.064,.080,.096,.112,.128,.144,.160],[.091,.119,.147,.175,.203],[(.045,.078),(.057,.066),(.253,.066),(.265,.078),(.265,.205),(.252,.218),(.057,.218),(.045,.204)],True)
    microwave(200,[.065,.089,.113,.137,.161],[.104,.147,.190],[(.045,.080),(.059,.066),(.250,.066),(.265,.081),(.265,.203),(.250,.218),(.060,.218),(.045,.201)],False)
    microwave(500,[.070,.114,.158],[],[(.045,.083),(.062,.066),(.247,.066),(.265,.084),(.265,.200),(.247,.218),(.062,.218),(.045,.198)],False)
