"""🚲 Cable-steered electric long john with two stacked crates and plywood child compartment."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-53-study"
def longjohn(s,rays,stations,slots,cheek):
    f=Fig("cargo-bike","🚜️vehicles/cargo-bike",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    for wheel,x,radius,t in [("r",0,.330,.025),("f",2,.255,.025)]:
        b="wheel-"+wheel
        for half in range(2):
            pts=[]
            for j in range(stations+1):
                a=math.pi*(half+j/stations)
                pts.append((x+(radius-t)*math.cos(a),radius+(radius-t)*math.sin(a),0,t))
            f.path("tyre-"+wheel+str(half),b,pts,"brown-black","rubber",1.01)
        for j in range(rays):
            a=math.tau*j/rays
            f.path("ray-"+wheel+str(j),b,[(x,radius,(-1)**j*.034,.004),(x+(radius-.041)*math.cos(a),radius+(radius-.041)*math.sin(a),0,.004)],"cream","spoke-wire",1.03)
        f.orb("drum-"+wheel,b,(x,radius,0),(.043,.043,.045),"burnt-orange-flat","steel-disc",1.05)
    for tag,pts in [("keel",[(.47,.300,0,.052),(.76,.241,0,.044),(1.54,.241,0,.045),(1.70,.321,0,.040),(1.80,.697,0,.033)]),("steering-column",[(.82,.285,0,.033),(.753,.716,0,.027)]),("seat-column",[(.47,.300,0,.027),(.303,.787,0,.023),(.234,.965,0,.014)]),("diagonal",[(.47,.300,0,.027),(.752,.712,0,.022)])]:
        f.path(tag,"frame",pts,"teal-flat","aluminium",1.09)
    for sig in (-1,1):
        f.path("rear-triangle-"+("right" if sig<0 else "left"),"frame",[(.303,.787,0,.014),(0,.330,sig*.066,.013),(.47,.300,sig*.047,.018)],"teal-flat","aluminium",1.08)
        f.path("fork-"+("right" if sig<0 else "left"),"fork",[(1.811,.670,sig*.041,.020),(1.938,.350,sig*.054,.013),(2,.255,sig*.054,.012)],"burnt-orange-flat","aluminium",1.13)
        f.path("riser-"+("right" if sig<0 else "left"),"bar",[(.751,.717,0,.017),(.676,1.116,0,.017),(.651,1.131,sig*.117,.013),(.603,1.105,sig*.221,.013)],"teal-flat","aluminium",1.18)
        f.path("grip-"+("right" if sig<0 else "left"),"bar",[(.608,1.104,sig*.22,.016),(.506,1.089,sig*.299,.016)],"brown-black","rubber",1.20)
        f.path("stand-foot-"+("right" if sig<0 else "left"),"stand",[(1.548,.205,sig*.035,.010),(1.425,.209,sig*.115,.010),(1.331,.214,sig*.199,.011)],"brown-black","aluminium",1.10)
        f.slab("ply-cheek-"+("right" if sig<0 else "left"),"box",cheek,sig*.314-.006,sig*.314+.006,"mustard-flat","plywood",1.30)
        f.path("gunwale-"+("right" if sig<0 else "left"),"box",[(.862,.624,sig*.316,.008),(1.684,.624,sig*.316,.008)],"burnt-orange-flat","plywood",1.34)
    for tag,outline,lo,hi in [("bottom",[(.86,.290),(1.603,.290),(1.603,.303),(.86,.303)],-.315,.315),("tailboard",[(.860,.302),(.873,.302),(.873,.620),(.860,.620)],-.308,.308),("raked-front",[(1.590,.302),(1.602,.302),(1.690,.620),(1.677,.620)],-.308,.308),("child-bench",[(.875,.452),(1.078,.452),(1.078,.469),(.875,.469)],-.30,.30)]:
        f.slab(tag,"box",outline,lo,hi,"burnt-orange-flat","plywood",1.26)
    for i,(y,c) in enumerate([(.302,"teal-flat"),(.569,"burnt-orange-flat")]):
        for sig in [-1,1]:
            f.slab("crate-long-"+str(i)+("right" if sig<0 else "left"),"crate",[(1.18,y),(1.58,y),(1.58,y+.267),(1.18,y+.267)],sig*.293-.007,sig*.293+.007,c,"plastic",1.38)
            for k,xx in enumerate(slots):
                f.path("crate-slot-"+str(i)+("right" if sig<0 else "left")+str(k),"crate",[(xx,y+.181,sig*.301,.011),(xx+.044,y+.181,sig*.301,.011)],"brown-black","plastic",1.40)
        for k,xx in enumerate([1.18,1.566]):
            f.slab("crate-end-"+str(i)+str(k),"crate",[(xx,y),(xx+.014,y),(xx+.014,y+.267),(xx,y+.267)],-.289,.289,c,"plastic",1.37)
        f.slab("crate-base-"+str(i),"crate",[(1.18,y),(1.58,y),(1.58,y+.012),(1.18,y+.012)],-.300,.300,c,"plastic",1.35)
    f.orb("motor-body","motor",(.486,.291,0),(.088,.078,.043),"burnt-orange-flat","motor-case",1.23)
    f.slab("battery-pod","battery",[(.456,.445),(.485,.409),(.548,.429),(.720,.663),(.690,.715),(.634,.696)],-.046,.046,"brown-black","battery-case",1.24)
    f.orb("saddle","frame",(.203,.984,0),(.135,.027,.105),"brown-black","rubber",1.25)
    f.orb("headlamp","fork",(1.943,.587,0),(.032,.032,.031),"mustard-flat","plastic",1.21)
    f.orb("bell","bar",(.602,1.135,.19),(.018,.018,.018),"mustard-flat","alloy-rim",1.22)
    for sign,xx in [(-1,.637),(1,.303)]:
        f.path("crank-"+("right" if sign<0 else "left"),"crank",[(.470,.300,sign*.057,.014),(xx,.300,sign*.073,.012)],"burnt-orange-flat","aluminium",1.25)
        f.orb("pedal-"+("right" if sign<0 else "left"),"crank",(xx,.300,sign*.109),(.050,.014,.036),"brown-black","rubber",1.26)
    ch=decisions(("Low long-john frame, small forward wheel and twin plastic crates.","Tiefer Langjohn-Rahmen, kleines Vorderrad und zwei Kunststoffkisten."),("The raked plywood box has contrasting gunwales and its own child bench.","Die abgeschrägte Sperrholzkiste hat abgesetzte Oberkanten und eine Kinderbank."),(f"{rays} wheel spokes and {len(slots)} slots per crate face.",f"{rays} Speichen je Rad und {len(slots)} Schlitze je Kistenwand."),("Cable ferrules are omitted.","Zughülsen entfallen."))
    f.write(ch,ch,{"en":"Electric long-john cargo bicycle.","de":"Elektrisches Long-John-Lastenrad."} if s==50 else None)
if __name__=="__main__":
    longjohn(50,14,12,[1.212,1.31,1.41,1.505],[(.86,.29),(1.603,.29),(1.69,.62),(.86,.62)])
    longjohn(100,10,10,[1.22,1.35,1.48],[(.86,.29),(1.602,.29),(1.69,.62),(.86,.62)])
    longjohn(200,7,8,[1.25,1.44],[(.86,.29),(1.600,.29),(1.69,.62),(.86,.62)])
    longjohn(500,5,8,[1.36],[(.86,.29),(1.598,.29),(1.69,.62),(.86,.62)])
