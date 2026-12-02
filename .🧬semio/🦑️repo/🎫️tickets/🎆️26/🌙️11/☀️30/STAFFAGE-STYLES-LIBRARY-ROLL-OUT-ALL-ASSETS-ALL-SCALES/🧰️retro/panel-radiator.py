"""🌡️ Type 22 wall radiator with two pressed water panels, two convection packs and thermostat head."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-64-study"
def radiator(s,channels,finZ,slots,flutes):
    f=Fig("panel-radiator","🧱️components/panel-radiator",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for k,(lo,hi) in enumerate([(.035,.057),(.113,.135)]):
        box("water-panel-"+str(k),"radiator",lo,hi,.145,.660,-.500,.500,"cream","painted-steel",1.17+k*.02)
        for j,y in enumerate([.118,.660]):box("header-"+str(k)+str(j),"radiator",lo,hi,y,y+.025,-.500,.500,"cream","painted-steel",1.19)
    for i,z in enumerate(channels):
        f.slab("pressed-channel-"+str(i),"radiator",[(.134,.150),(.1365,.163),(.1365,.644),(.134,.656),(.1325,.641),(.1325,.166)],z-.006,z+.006,"mustard-flat","painted-steel",1.20)
    for k,(lo,hi) in enumerate([(.057,.083),(.087,.113)]):
        for j,z in enumerate(finZ):
            f.slab("convector-fin-"+str(k)+"-"+str(j),"radiator",[(lo,.135),(hi,.142),(hi,.674),(lo,.668)],z-.0015,z+.0015,"burnt-orange-flat","painted-steel",1.15)
    for k,z in enumerate([-.500,.490]):box("side-cover-"+str(k),"radiator",.057,.113,.110,.695,z,z+.010,"teal-flat","painted-steel",1.21)
    box("top-grille","radiator",.035,.135,.7025,.710,-.500,.500,"cream","painted-steel",1.25)
    for k,z in enumerate(slots):box("grille-slot-"+str(k),"radiator",.051,.119,.709,.7105,z-.003,z+.003,"brown-black","painted-steel",1.26)
    for i,z in enumerate([-.395,.395]):
        for j,y in enumerate([.190,.575]):box("wall-bracket-"+str(i)+str(j),"radiator",0,.035,y-.024,y+.024,z-.025,z+.025,"teal-flat","painted-steel",1.13)
    for i,z in enumerate([-.465,-.415]):
        f.path("valve-tail-"+str(i),"radiator",[(.085,.005,z,.0075),(.085,.075,z,.0075)],"mustard-flat","brass",1.16)
    box("valve-block","radiator",.067,.103,.045,.080,-.490,-.390,"mustard-flat","brass",1.17)
    f.orb("thermostat","valve-head",(.085,.660,-.554),(.026,.026,.041),"mustard-flat","abs-plastic",1.23)
    for i,z in enumerate(flutes):f.orb("knurl-"+str(i),"valve-head",(.085,.660,z),(.026,.026,.002),"burnt-orange-flat","abs-plastic",1.24)
    f.path("thermostat-collar","radiator",[(.085,.660,-.502,.021),(.085,.660,-.517,.021)],"teal-flat","brass",1.21)
    for sh in f.views["front"]:
        if sh["id"].startswith("wall-bracket-"):sh["z"]=1.09
    ch=decisions(("Wall-hung type 22 radiator with lower valve block.","Wandhängender Typ-22-Heizkörper mit unterem Anschlussblock."),("Two water panels enclose the fin packs below a slotted grille.","Zwei Wasserplatten umschließen die Konvektorbleche unter dem Schlitzgitter."),(f"{len(channels)} pressed channel marks.",f"{len(channels)} gezeichnete Presskanäle."),("Individual paint pores are omitted.","Einzelne Lackporen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Two-panel steel radiator.","de":"Zweireihiger Stahlplattenheizkörper."} if s==50 else None)
if __name__=="__main__":
    radiator(50,[i*.034 for i in range(-14,15)],[i*.026 for i in range(-18,19)],[i*.021 for i in range(-23,24)],[-.583,-.573,-.563,-.553,-.543,-.533])
    radiator(100,[i*.048 for i in range(-10,11)],[i*.043 for i in range(-11,12)],[i*.035 for i in range(-14,15)],[-.579,-.563,-.547,-.531])
    radiator(200,[-.460,-.369,-.276,-.184,-.092,0,.092,.184,.276,.369,.460],[-.451,-.375,-.300,-.225,-.150,-.075,0,.075,.150,.225,.300,.375,.451],[i*.065 for i in range(-7,8)],[-.574,-.542])
    radiator(500,[-.438,-.220,0,.220,.438],[-.432,-.287,-.143,0,.143,.287,.432],[-.442,-.300,-.151,0,.151,.300,.442],[])
