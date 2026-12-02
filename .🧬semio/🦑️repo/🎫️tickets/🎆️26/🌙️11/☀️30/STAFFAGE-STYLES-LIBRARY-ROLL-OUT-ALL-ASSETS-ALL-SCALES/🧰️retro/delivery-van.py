"""🚐 Medium delivery van with split rear leaves, sliding load door and sloping glazed cab."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-53-study"
def van(s,tyreSteps,archSteps,grooves,grille):
    f=Fig("delivery-van","🚜️vehicles/delivery-van",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    def slab(tag,b,pts,lo,hi,col,mat,z):f.slab(tag,b,pts,lo,hi,col,mat,z)
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for axle,x in [("r",-1.60),("f",1.70)]:
        for side,sg in [("l",1),("r",-1)]:
            k=axle+side;c=sg*.84
            for tag,r,lo,hi,col,mat,z in [("rubber",.356,c-.1175,c+.1175,"brown-black","rubber",1.01),("rim",.217,c+sg*.119-.008,c+sg*.119+.008,"cream","steel-rim",1.03),("centre",.109,c+sg*.130-.008,c+sg*.130+.008,"teal-flat","steel-rim",1.05)]:
                circ=[(x+r*math.cos(math.tau*j/tyreSteps),.356+r*math.sin(math.tau*j/tyreSteps)) for j in range(tyreSteps)]
                slab(tag+"-"+k,"wheel-"+axle,circ,lo,hi,col,mat,z)
    def sill(tag,x0,x1,arch,side):
        pts=[(x0,.303)]
        if arch is not None:
            pts.append((arch-.406,.303))
            pts.extend([(arch-.406*math.cos(math.pi*j/archSteps),.356+.406*math.sin(math.pi*j/archSteps)) for j in range(archSteps+1)])
            pts.append((arch+.406,.303))
        pts.extend([(x1,.303),(x1,1.165),(x0,1.165)])
        z=side*.959
        slab(tag,"chassis",pts,z-.026,z+.026,"burnt-orange-flat","paint",1.16)
    sill("left-cargo-flank",-2.60,.31,-1.60,1)
    sill("right-cargo-quarter",-2.60,-.81,-1.60,-1)
    for sg in (-1,1):
        sill("cab-flank-"+("right" if sg<0 else "left"),.31,2.50,1.70,sg)
        z=sg*.946
        slab("cab-rail-"+("right" if sg<0 else "left"),"chassis",[(.30,1.16),(.38,1.85),(.993,1.85),(1.72,1.185)],z-.024,z+.024,"mustard-flat","paint",1.18)
        slab("quarter-light-"+("right" if sg<0 else "left"),"chassis",[(.405,1.22),(.435,1.78),(.973,1.78),(1.529,1.22)],z-.029,z+.029,"teal-flat","glass",1.20)
        f.path("mirror-arm-"+("right" if sg<0 else "left"),"chassis",[(1.36,1.26,sg*.95,.023),(1.405,1.34,sg*1.044,.022)],"brown-black","plastic-trim",1.22)
        f.orb("wing-mirror-"+("right" if sg<0 else "left"),"chassis",(1.415,1.385,sg*1.045),(.060,.135,.090),"brown-black","plastic-trim",1.24)
        f.path("cab-handle-"+("right" if sg<0 else "left"),"chassis",[(.486,1.067,sg*.987,.015),(.598,1.069,sg*.987,.015)],"brown-black","plastic-trim",1.24)
    box("load-deck","chassis",-2.58,1.11,.42,.55,-.935,.935,"brown-black","plastic-trim",1.10)
    box("bulkhead","chassis",.29,.33,.55,1.85,-.939,.939,"mustard-flat","paint",1.11)
    for tag,a,b,sg in [("solid-flank",-2.60,.34,1),("rear-quarter",-2.60,-.81,-1)]:
        z=.947*sg
        slab(tag,"chassis",[(a,1.153),(b,1.153),(b,1.83),(b-.045,1.905),(a+.055,1.905)],z-.027,z+.027,"mustard-flat","paint",1.18)
        for i,h in enumerate(grooves):box(tag+"-flute-"+str(i),"chassis",a+.12,b-.11,h,h+.017,z-.029,z+.029,"burnt-orange-flat","paint",1.20)
    slab("slide-leaf","slider",[(-.800,.398),(.250,.398),(.250,1.821),(.201,1.851),(-.78,1.851)],-.993,-.941,"mustard-flat","paint",1.22)
    box("slide-rubstrip","slider",-.769,.213,.645,.702,-.999,-.993,"brown-black","plastic-trim",1.25)
    box("slide-pull","slider",.055,.186,1.05,1.094,-1.003,-.993,"brown-black","plastic-trim",1.27)
    for k,sg in [("l",1),("r",-1)]:
        lo,hi=sorted([sg*.012,sg*.860])
        f.run("rear-door-"+k,"rear-door-"+k,[(x,1.217,.667,(hi-lo)/2,14) for x in [-2.61,-2.564]],"mustard-flat","paint",1.22,zc=(lo+hi)/2)
        f.run("rear-pressing-"+k,"rear-door-"+k,[(x,1.48,.30,(hi-lo)/2-.045,10) for x in [-2.621,-2.611]],"burnt-orange-flat","paint",1.24,zc=(lo+hi)/2)
        box("tail-lamp-"+k,"chassis",-2.637,-2.598,.922,1.378,sg*.915-.041,sg*.915+.041,"burnt-orange-flat","plastic-trim",1.30)
    slab("roof","chassis",[(-2.64,1.84),(-2.54,1.964),(-2.35,1.990),(.83,1.99),(1.12,1.84)],-.900,.900,"cream","paint",1.28)
    slab("windscreen","chassis",[(.981,1.83),(1.047,1.849),(1.749,1.203),(1.681,1.182)],-.895,.895,"teal-flat","glass",1.26)
    slab("bonnet","chassis",[(1.695,.94),(2.646,.838),(2.64,1.003),(2.52,1.075),(1.755,1.201)],-.942,.942,"mustard-flat","paint",1.27)
    box("front-fascia","chassis",2.50,2.659,.516,.947,-.976,.976,"burnt-orange-flat","paint",1.26)
    box("bumper-nose","chassis",2.48,2.683,.336,.527,-.986,.986,"brown-black","plastic-trim",1.29)
    box("bumper-tail","chassis",-2.670,-2.398,.343,.538,-.990,.990,"brown-black","plastic-trim",1.29)
    box("radiator-grille","chassis",2.650,2.666,.70,.90,-.45,.45,"brown-black","plastic-trim",1.31)
    for i,h in enumerate(grille):box("grille-slat-"+str(i),"chassis",2.667,2.674,h,h+.014,-.425,.425,"cream","plastic-trim",1.32)
    for sg in (-1,1):
        slab("headlight-"+("right" if sg<0 else "left"),"chassis",[(2.32,.82),(2.58,.786),(2.649,.809),(2.644,.924),(2.39,.948)],sg*.852-.133,sg*.852+.133,"cream","plastic-trim",1.32)
    ch=decisions(("Medium panel van with a sliding side and two hinged rear leaves.","Mittlerer Kastenwagen mit Schiebetür und zwei Hecktüren."),("The slab-sided cargo body drops into a short bonnet through a raked windshield.","Vom geraden Laderaum führt die geneigte Windschutzscheibe zur kurzen Motorhaube."),(f"{len(grooves)} pressed flank ribs and {len(grille)} grille slats.",f"{len(grooves)} seitliche Sicken und {len(grille)} Kühlerleisten."),("Small hinge pins are omitted.","Kleine Scharnierbolzen entfallen."))
    f.write(ch,ch,{"en":"Medium delivery van.","de":"Mittlerer Lieferwagen."} if s==50 else None)
if __name__=="__main__":
    van(50,24,10,[1.29,1.44,1.59,1.74],[.736,.789,.842])
    van(100,20,8,[1.33,1.54,1.74],[.755,.833])
    van(200,16,6,[1.38,1.67],[.789])
    van(500,12,4,[1.54],[])
