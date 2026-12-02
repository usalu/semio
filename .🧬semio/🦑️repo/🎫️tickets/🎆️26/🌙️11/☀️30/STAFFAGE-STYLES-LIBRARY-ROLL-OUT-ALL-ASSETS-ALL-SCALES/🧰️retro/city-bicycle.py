"""🚲 Step-through Dutch roadster with bottle dynamo, pressed chaincase and luggage carrier."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-53-study"
def roadster(s,spokes,arcSteps,loop,rackBars):
    f=Fig("city-bicycle","🚜️vehicles/city-bicycle",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def tube(tag,b,p,c,m,z):
        f.path(tag,b,p,c,m,z)
    for axle,cx in [("r",-.58),("f",.560)]:
        b="wheel-"+axle
        for half in range(2):
            pts=[]
            for j in range(arcSteps+1):
                a=math.pi*(half+j/arcSteps)
                pts.append((cx+.327*math.cos(a),.345+.327*math.sin(a),0,.018))
            tube("tyre-"+axle+str(half),b,pts,"brown-black","rubber",1.01)
        for i in range(spokes):
            a=math.tau*i/spokes
            tube("spoke-"+axle+str(i),b,[(cx,.345,(-1)**i*.025,.003),(cx+.313*math.cos(a),.345+.313*math.sin(a),0,.003)],"mustard-flat","spoke-wire",1.02)
        f.orb("hub-"+axle,b,(cx,.345,0),(.031,.031,.048),"burnt-orange-flat","alloy",1.04)
    for axis,pts in [("seat",[(-.10,.300,0,.026),(-.305,.811,0,.019),(-.371,.962,0,.012)]),("down",[(-.10,.300,0,.022),(.065,.392,0,.023),(.377,.718,0,.022)]),("head",[(.378,.717,0,.021),(.301,.930,0,.019)]),("loop",loop)]:
        tube(axis,"frame",pts,"teal-flat","paint",1.12)
    for sign in (-1,1):
        tube("stay-"+("right" if sign<0 else "left"),"frame",[(-.296,.789,0,.013),(-.580,.345,sign*.057,.011),(-.100,.300,sign*.035,.015)],"teal-flat","paint",1.09)
        tube("fork-"+("right" if sign<0 else "left"),"steer",[(.380,.719,sign*.031,.017),(.479,.438,sign*.044,.013),(.560,.345,sign*.046,.010)],"burnt-orange-flat","paint",1.14)
        tube("swept-bar-"+("right" if sign<0 else "left"),"steer",[(.301,.929,0,.013),(.270,1.012,0,.012),(.240,1.040,sign*.087,.011),(.130,1.056,sign*.248,.011)],"mustard-flat","chrome",1.16)
        tube("grip-"+("right" if sign<0 else "left"),"steer",[(.132,1.055,sign*.247,.015),(.017,1.053,sign*.297,.015)],"brown-black","rubber",1.19)
        tube("carrier-rail-"+("right" if sign<0 else "left"),"frame",[(-.857,.794,sign*.070,.006),(-.437,.794,sign*.070,.006)],"burnt-orange-flat","alloy",1.21)
        tube("carrier-upright-"+("right" if sign<0 else "left"),"frame",[(-.826,.790,sign*.067,.006),(-.580,.356,sign*.056,.007),(-.506,.790,sign*.068,.006)],"burnt-orange-flat","alloy",1.19)
        tube("stand-"+("right" if sign<0 else "left"),"stand",[(-.215,.205,sign*.026,.009),(-.419,.242,sign*.090,.009)],"brown-black","alloy",1.10)
    for i,x in enumerate(rackBars):
        tube("rack-tie-"+str(i),"frame",[(x,.794,-.070,.005),(x,.794,.070,.005)],"burnt-orange-flat","alloy",1.22)
    for label,b,x,start,end in [("rear","frame",-.58,-20,159),("front","steer",.560,62,214)]:
        a0=math.radians(start);delta=math.radians(end-start)
        pts=[(x-.358*math.cos(a0+delta*j/arcSteps),.345+.358*math.sin(a0+delta*j/arcSteps),0,.009) for j in range(arcSteps+1)]
        tube(label+"-mudguard",b,pts,"mustard-flat","paint",1.11)
    f.slab("chaincase","frame",[(-.632,.331),(-.610,.370),(-.102,.397),(-.049,.381),(-.008,.326),(-.018,.265),(-.074,.211),(-.119,.207),(-.601,.299)],-.066,-.036,"mustard-flat","paint",1.24)
    f.orb("saddle","frame",(-.365,.985,0),(.137,.027,.105),"brown-black","saddle-skin",1.26)
    f.orb("dynamo-headlamp","steer",(.427,.800,0),(.044,.036,.032),"mustard-flat","chrome",1.24)
    f.orb("bell","steer",(.121,1.073,.219),(.019,.019,.019),"burnt-orange-flat","chrome",1.26)
    f.orb("rear-light","frame",(-.943,.440,0),(.018,.021,.022),"burnt-orange-flat","plastic",1.19)
    for sign,x,b in [(-1,.070,"pedal-n"),(1,-.270,"pedal-f")]:
        tube("arm-"+b,"crank",[(-.100,.300,sign*.065,.012),(x,.300,sign*.080,.011)],"burnt-orange-flat","alloy",1.28)
        f.orb("block-"+b,b,(x,.300,sign*.116),(.052,.015,.037),"brown-black","rubber",1.29)
    ch=decisions(("Dutch roadster with a low curved frame, chaincase and rear carrier.","Hollandrad mit tiefem Rahmenbogen, Kettenkasten und Gepäckträger."),("The raised grips sweep back over the low entry.","Die hohen Griffe schwingen über dem tiefen Einstieg zurück."),(f"{spokes} drawn spokes on each wheel.",f"{spokes} gezeichnete Speichen je Rad."),("Small fasteners are omitted.","Kleine Befestiger entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Riderless Dutch city bicycle.","de":"Hollandrad ohne Fahrer."} if s==50 else None)
if __name__=="__main__":
    roadster(50,14,12,[(-.171,.481,0,.016),(-.070,.482,0,.016),(.064,.528,0,.015),(.175,.622,0,.015),(.317,.877,0,.015)],[-.809,-.713,-.606,-.498])
    roadster(100,10,10,[(-.171,.482,0,.016),(-.061,.484,0,.016),(.071,.533,0,.016),(.182,.635,0,.016),(.317,.877,0,.016)],[-.801,-.650,-.502])
    roadster(200,7,8,[(-.171,.482,0,.017),(-.048,.487,0,.017),(.136,.589,0,.017),(.317,.877,0,.017)],[-.782,-.519])
    roadster(500,5,8,[(-.171,.482,0,.017),(-.040,.490,0,.017),(.146,.603,0,.017),(.317,.877,0,.017)],[-.761,-.542])
