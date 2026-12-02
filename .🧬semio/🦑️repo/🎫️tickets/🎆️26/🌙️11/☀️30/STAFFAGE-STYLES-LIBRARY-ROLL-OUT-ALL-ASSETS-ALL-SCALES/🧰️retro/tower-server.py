"""🖥️ Office tower server with a removable side cover, optical drive and rear exhaust fan."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-59-study"
def tower(s,slots,vents,ports,blades):
    f=Fig("tower-server","🔌️appliances/tower-server",s,pen={50:.003,100:.0022,200:.0016,500:.001}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for k,x in [("front",.180),("rear",-.179)]:box("foot-"+k,"case",x-.020,x+.020,0,.014,-.090,.090,"brown-black","rubber-foot",1.01)
    box("floor","case",-.213,.200,.012,.020,-.090,.100,"brown-black","chassis-steel",1.04)
    box("top","case",-.213,.200,.440,.450,-.100,.100,"teal-flat","chassis-steel",1.17)
    box("far-wall","case",-.213,.200,.014,.440,.092,.100,"teal-flat","chassis-steel",1.08)
    box("lift-off-cover","cover",-.213,.200,.012,.440,-.100,-.090,"mustard-flat","chassis-steel",1.19)
    for i,y in enumerate(vents):box("cover-louvre-"+str(i),"cover",-.135,.041,y,y+.003,-.1002,-.100,"brown-black","chassis-steel",1.22)
    box("back-panel","case",-.225,-.213,.012,.450,-.100,.100,"teal-flat","chassis-steel",1.13)
    box("front-bezel","case",.200,.225,.012,.450,-.100,.100,"burnt-orange-flat","bezel-abs",1.20)
    box("inlet","case",.225,.2255,.050,.350,-.080,.080,"brown-black","bezel-abs",1.22)
    for i,y in enumerate(slots):box("inlet-slit-"+str(i),"case",.2255,.226,y,y+.004,-.074,.074,"teal-flat","bezel-abs",1.24)
    box("optical-drive","case",.203,.226,.386,.426,-.0735,.0735,"brown-black","bezel-abs",1.23)
    box("tray","case",.225,.2264,.407,.412,-.067,.067,"mustard-flat","bezel-abs",1.25)
    f.orb("power-button","case",(.2255,.365,.059),(.0015,.008,.008),"mustard-flat","bezel-abs",1.26)
    for i,z in enumerate(ports):box("usb-"+str(i),"case",.224,.226,.360,.371,z-.004,z+.004,"brown-black","bezel-abs",1.26)
    box("psu","case",-.216,-.090,.353,.430,-.065,.065,"brown-black","chassis-steel",1.09)
    box("mainboard","case",-.185,.022,.054,.352,.077,.082,"teal-flat","chassis-steel",1.06)
    for i,y in enumerate([.102,.157,.211]):
        box("disk-bay-"+str(i),"case",.077,.193,y,y+.034,-.067,.068,"burnt-orange-flat","chassis-steel",1.09)
    f.run("fan-bell","case",[(-.226,.285,.056,.056,2),(-.211,.285,.056,.056,2)],"brown-black","chassis-steel",1.16,zc=-.025)
    for i in range(blades):
        a=math.tau*i/blades
        f.path("fan-vane-"+str(i),"case",[(-.224,.285+.017*math.cos(a),-.025+.017*math.sin(a),.004),(-.223,.285+.042*math.cos(a+.38),-.025+.042*math.sin(a+.38),.007)],"mustard-flat","bezel-abs",1.17)
    for shape in f.views["plan"]:
        if shape["id"]=="top":shape["z"]=1.30
    ch=decisions(("Office server tower with removable side cover, optical drive and mesh intake.","Büro-Towerserver mit abnehmbarer Seitenwand, optischem Laufwerk und Gittereinlass."),("The ochre side panel and orange bezel frame separate intake and drive bays.","Die ockerfarbene Seitenwand und die orange Blende rahmen Einlass und Laufwerksfach."),(f"{len(slots)} intake strips.",f"{len(slots)} Einlassstege."),("Small port legends are omitted.","Kleine Anschlussbeschriftungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Office tower server.","de":"Büro-Towerserver."} if s==50 else None)
if __name__=="__main__":
    tower(50,[.067,.085,.103,.121,.139,.157,.175,.193,.211,.229,.247,.265,.283,.301,.319,.337],[.214,.223,.232,.241,.250,.259,.268,.277,.286],[-.053,-.038,-.023],6)
    tower(100,[.071,.097,.123,.149,.175,.201,.227,.253,.279,.305,.331],[.218,.232,.246,.260,.274,.288],[-.047,-.026],5)
    tower(200,[.078,.119,.160,.201,.242,.283,.324],[.224,.246,.268,.290],[-.041],4)
    tower(500,[.088,.146,.204,.262,.320],[.237,.275],[],3)
