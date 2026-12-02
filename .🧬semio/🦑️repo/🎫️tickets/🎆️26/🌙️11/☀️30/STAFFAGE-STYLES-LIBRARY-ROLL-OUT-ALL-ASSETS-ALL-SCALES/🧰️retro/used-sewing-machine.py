"""🧵 Eighties free-arm machine with a separate case hood, foot controller, cloth and sewing table."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-61-study"
def machine(s,armSection,headSection,treadX,spoolBands,wear):
    f=Fig("used-sewing-machine","🔌️appliances/used-sewing-machine",s,pen={50:.0044,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("table-top","table",-.440,.360,.725,.750,-.300,.300,"mustard-flat","laminate-chipboard",1.08)
    for i,x in enumerate([-.410,.285]):
        for j,z in enumerate([-.270,.225]):box("beech-leg-"+str(i)+str(j),"table",x,x+.045,0,.725,z,z+.045,"burnt-orange-flat","beech-lacquered",1.03)
    for i,z in enumerate([-.262,.241]):box("apron-long-"+str(i),"table",-.385,.312,.652,.725,z,z+.018,"mustard-flat","beech-lacquered",1.05)
    for i,x in enumerate([-.405,.299]):box("apron-end-"+str(i),"table",x,x+.019,.652,.725,-.252,.252,"mustard-flat","beech-lacquered",1.05)
    box("folded-blanket","blanket",-.400,.320,.750,.762,-.280,.280,"teal-flat","felt-blanket",1.10)
    box("case-board","case",-.120,.120,.770,.786,-.225,.225,"brown-black","vinyl-chipboard",1.11)
    for i,x in enumerate([-.101,.097]):
        for j,z in enumerate([-.203,.203]):f.orb("case-foot-"+str(i)+str(j),"case",(x,.766,z),(.009,.005,.009),"brown-black","rubber",1.10)
    f.stack("machine-bed","machine",[(.786,0,.084,.187,8),(.800,0,.090,.192,9),(.852,0,.089,.192,9),(.861,0,.083,.186,8)],"cream","cast-aluminium",1.16,zc=-.0075)
    f.stack("right-pillar","machine",[(.858,-.002,.073,.060,8),(.891,-.001,.074,.063,8),(.963,-.004,.064,.059,8),(1.009,-.010,.061,.060,8)],"cream","cast-aluminium",1.17,zc=.122)
    f.slab("cross-arm","machine",armSection,-.109,.185,"cream","cast-aluminium",1.18)
    f.slab("needle-head","machine",headSection,-.192,-.105,"mustard-flat","cast-aluminium",1.19)
    f.orb("side-flywheel","handwheel",(-.010,1.036,.195),(.035,.035,.010),"brown-black","abs-brown",1.21)
    f.run("stitch-dial","machine",[(.067,.951,.025,.025,2),(.085,.951,.022,.022,2)],"burnt-orange-flat","abs-brown",1.22,zc=.1225)
    f.run("length-dial","machine",[(.064,.901,.015,.015,2),(.076,.901,.013,.013,2)],"teal-flat","abs-brown",1.22,zc=.1225)
    f.stack("spool","machine",[(1.076,-.020,.016,.016,2),(1.081,-.020,.016,.016,2),(1.083,-.020,.012,.012,2),(1.109,-.020,.012,.012,2),(1.111,-.020,.016,.016,2),(1.116,-.020,.016,.016,2)],"burnt-orange-flat","thread",1.23,zc=.090)
    for i,y in enumerate(spoolBands):f.stack("thread-band-"+str(i),"machine",[(y,-.020,.0125,.0125,2),(y+.001,-.020,.0125,.0125,2)],"mustard-flat","thread",1.24,zc=.090)
    f.path("needle-bar","needle-bar",[(.010,.901,-.150,.004),(.010,.961,-.150,.004)],"teal-flat","chromed-steel",1.21)
    f.path("needle","needle-bar",[(.010,.873,-.150,.0009),(.010,.911,-.150,.0012)],"brown-black","chromed-steel",1.22)
    f.path("take-up-lever","take-up",[(.062,1.011,-.145,.002),(.071,1.033,-.145,.003)],"teal-flat","chromed-steel",1.21)
    f.path("presser-bar","presser",[(.005,.868,-.139,.002),(.005,.927,-.139,.003)],"teal-flat","chromed-steel",1.21)
    box("presser-foot","presser",-.004,.022,.865,.868,-.145,-.132,"mustard-flat","chromed-steel",1.22)
    box("cloth","fabric",-.060,.070,.861,.863,-.198,-.088,"burnt-orange-flat","cotton",1.20)
    for i,z in enumerate([-.225,.222]):box("case-end-"+str(i),"hood",-.385,-.145,.762,1.109,z,z+.003,"mustard-flat","vinyl-chipboard",1.23)
    for i,x in enumerate([-.385,-.148]):box("case-side-"+str(i),"hood",x,x+.003,.762,1.109,-.225,.225,"burnt-orange-flat","vinyl-chipboard",1.23)
    box("case-top","hood",-.385,-.145,1.109,1.112,-.225,.225,"mustard-flat","vinyl-chipboard",1.24)
    f.path("case-handle","hood",[(-.265,1.113,-.077,.007),(-.265,1.137,-.061,.007),(-.265,1.137,.061,.007),(-.265,1.113,.077,.007)],"brown-black","abs-brown",1.26)
    f.slab("pedal-casing","pedal",[(.150,.762),(.270,.762),(.270,.797),(.235,.797),(.150,.781)],-.070,.025,"teal-flat","abs-brown",1.17)
    f.slab("pedal-tread","tread",[(.152,.790),(.266,.796),(.268,.806),(.154,.799)],-.067,.022,"brown-black","rubber",1.19)
    for i,x in enumerate(treadX):f.path("tread-bar-"+str(i),"tread",[(x,.804,-.059,.0015),(x,.804,.016,.0015)],"mustard-flat","rubber",1.20)
    for half in [0,1]:
        pts=[(.210+.048*math.cos(math.pi*(half+j/8)),.813,-.0225+.047*math.sin(math.pi*(half+j/8)),.003) for j in range(9)]
        f.path("pedal-cord-"+str(half),"cable",pts,"brown-black","pvc-cable",1.21)
    if wear:f.path("bed-wear","machine",[(.089,.849,-.138,.002),(.091,.848,-.096,.002),(.090,.846,-.077,.002)],"teal-flat","cast-aluminium",1.22)
    for sh in f.views["front"]:
        if sh["id"].startswith("case-") and sh["id"] not in ["case-board"]:sh["z"]=1.13
    ch=decisions(("Free-arm machine set out with a hood and foot controller on a sewing table.","Freiarmmaschine mit Haube und Fußanlasser auf einem Nähtisch."),("The open throat, fabric, needle mechanism and detached hood distinguish the working machine from its case.","Freiarm, Stoff, Nadelmechanik und separate Haube unterscheiden die Maschine vom Koffer."),(f"{len(treadX)} tread ribs.",f"{len(treadX)} Pedalrippen."),("Fine table-grain scratches are omitted.","Feine Kratzer der Tischmaserung entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used electric free-arm sewing machine.","de":"Gebrauchte elektrische Freiarm-Nähmaschine."} if s==50 else None)
if __name__=="__main__":
    machine(50,[(-.070,1.012),(-.058,1.001),(.044,1.001),(.050,1.014),(.050,1.064),(.038,1.076),(-.055,1.076),(-.070,1.060)],[(-.075,.929),(-.066,.911),(.045,.911),(.065,.935),(.065,1.058),(.048,1.076),(-.059,1.076),(-.075,1.057)],[.174,.187,.200,.213,.226,.239,.252],[1.086,1.092,1.098,1.104],True)
    machine(100,[(-.070,1.014),(-.056,1.001),(.044,1.001),(.050,1.015),(.050,1.062),(.036,1.076),(-.055,1.076),(-.070,1.059)],[(-.075,.931),(-.064,.911),(.043,.911),(.065,.936),(.065,1.056),(.046,1.076),(-.058,1.076),(-.075,1.055)],[.179,.197,.215,.233,.251],[1.089,1.098,1.106],True)
    machine(200,[(-.070,1.016),(-.052,1.001),(.049,1.002),(.050,1.059),(.033,1.076),(-.052,1.076),(-.070,1.058)],[(-.075,.934),(-.061,.911),(.041,.911),(.065,.939),(.064,1.055),(.044,1.076),(-.056,1.076),(-.075,1.053)],[.183,.214,.245],[1.094],False)
    machine(500,[(-.070,1.017),(-.050,1.001),(.050,1.002),(.050,1.059),(.030,1.076),(-.053,1.076),(-.070,1.058)],[(-.075,.936),(-.060,.911),(.041,.911),(.065,.940),(.064,1.054),(.042,1.076),(-.055,1.076),(-.075,1.052)],[.188,.240],[],False)
