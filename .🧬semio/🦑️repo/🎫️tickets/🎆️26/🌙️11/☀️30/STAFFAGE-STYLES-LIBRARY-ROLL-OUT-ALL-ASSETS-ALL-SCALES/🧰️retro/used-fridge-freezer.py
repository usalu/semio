"""🧊 Bottom-freezer cabinet on a carton with right-hinged doors, a condenser grid and a separate sack truck."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-61-study"
def fridge(s,shelves,wireY,wireZ,bins,magnet):
    f=Fig("used-fridge-freezer","🔌️appliances/used-fridge-freezer",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("packing-carton","cardboard",-.030,.660,0,.003,-.330,.330,"mustard-flat","corrugated-board",1.01)
    box("truck-toe","truck-frame",-.614,-.390,.000,.008,-.200,.200,"burnt-orange-flat","truck-plate",1.04)
    for i,z in enumerate([-.2425,.2425]):
        f.orb("tyre-"+str(i),"truck-base",(-.690,.130,z),(.130,.130,.0425),"brown-black","tyre-rubber",1.06)
        f.orb("wheel-rim-"+str(i),"truck-base",(-.690,.130,z),(.080,.080,.045),"mustard-flat","rim-steel",1.07)
        zpost=-.190 if z<0 else .190
        f.path("truck-stile-"+str(i),"truck-frame",[(-.600,.018,zpost,.014),(-.600,1.366,zpost,.014)],"burnt-orange-flat","truck-tube",1.09)
        f.path("axle-brace-"+str(i),"truck-frame",[(-.690,.130,zpost,.012),(-.600,.330,zpost,.011)],"teal-flat","truck-tube",1.10)
    for j,y in enumerate([.301,.637,.982,1.366]):
        f.path("truck-crossbar-"+str(j),"truck-frame",[(-.600,y,-.190,.013),(-.600,y,.190,.013)],"brown-black" if j==3 else "burnt-orange-flat","pvc-grip" if j==3 else "truck-tube",1.10)
    for i,z in enumerate([-.300,.250]):
        box("cabinet-side-"+str(i),"cabinet",0,.530,.021,1.841,z,z+.050,"cream","cabinet-wall",1.21)
    box("cabinet-lid","cabinet",0,.530,1.796,1.841,-.25,.25,"cream","cabinet-wall",1.25)
    box("cold-wall","cabinet",0,.050,.300,1.796,-.25,.25,"teal-flat","cabinet-wall",1.10)
    box("lower-block","cabinet",.155,.530,.022,.152,-.248,.248,"teal-flat","divider-foam",1.12)
    box("plinth","cabinet",.505,.530,.021,.091,-.250,.250,"brown-black","abs-black",1.18)
    box("divider","cabinet",.05,.530,.740,.810,-.250,.250,"cream","divider-foam",1.17)
    box("top-hinge","cabinet",.480,.596,1.841,1.853,-.300,-.240,"mustard-flat","hinge-steel",1.31)
    for i,y in enumerate(shelves):
        box("shelf-"+str(i),"cabinet",.065,.400,y,y+.005,-.246,.246,"teal-flat","glass-shelf",1.16)
        box("shelf-nose-"+str(i),"cabinet",.394,.405,y-.006,y+.006,-.246,.246,"mustard-flat","abs-white",1.17)
    for i,z in enumerate([-.243,.005]):box("crisper-"+str(i),"cabinet",.065,.405,.810,.980,z,z+.238,"teal-flat","ps-clear",1.15)
    for i,y in enumerate([.155,.319,.501]):box("freezer-bin-"+str(i),"cabinet",.235,.505,y,y+.138,-.235,.235,"mustard-flat","ps-clear",1.16)
    f.orb("compressor","cabinet",(.085,.123,-.080),(.071,.077,.072),"brown-black","compressor-steel",1.14)
    for i,y in enumerate(wireY):
        f.path("condenser-loop-"+str(i),"condenser",[(-.020,y,-.241,.003),(-.020,y,.241,.003)],"brown-black","condenser-tube",1.22)
    for i,z in enumerate(wireZ):
        f.path("vertical-wire-"+str(i),"condenser",[(-.023,.328,z,.0018),(-.023,1.777,z,.0018)],"teal-flat","condenser-wire",1.23)
    for tag,lo,hi in [("fridge",.779,1.839),("freezer",.093,.775)]:
        b=tag+"-door"
        box(tag+"-gasket",b,.526,.540,lo+.007,hi-.007,-.292,.292,"mustard-flat","pvc-gasket",1.20)
        box(tag+"-door-skin",b,.538,.588,lo,hi,-.299,.299,"cream" if tag=="fridge" else "teal-flat","door-panel",1.27)
    for i,y in enumerate(bins):
        box("door-bin-"+str(i),"fridge-door",.421,.526,y,y+.012,-.225,.225,"cream","door-liner",1.15)
        box("door-bin-guard-"+str(i),"fridge-door",.420,.426,y+.012,y+.079,-.225,.225,"mustard-flat","ps-clear",1.16)
    for i,y in enumerate([1.088,1.416]):box("grip-mount-"+str(i),"fridge-door",.588,.617,y,y+.013,.246,.269,"brown-black","abs-black",1.28)
    box("replacement-bar","fridge-door",.608,.620,1.079,1.429,.245,.270,"burnt-orange-flat","aluminium-bar",1.30)
    box("freezer-pull","freezer-door",.588,.606,.693,.758,.100,.280,"brown-black","abs-black",1.29)
    if magnet:box("square-magnet","fridge-door",.588,.596,1.479,1.519,.030,.070,"mustard-flat","magnet",1.30)
    for view in ["plan","elevation"]:
        for sh in f.views[view]:
            if sh["id"].startswith("cabinet-side-") and view=="elevation":sh["z"]=1.24
            if sh["id"]=="cabinet-lid" and view=="plan":sh["z"]=1.30
    ch=decisions(("Reuse-depot refrigerator and separate sack truck.","Kühl-Gefrier-Kombination aus dem Gebrauchtlager mit separater Sackkarre."),("Two doors, replacement handle, condenser and wheeled truck form distinct masses.","Zwei Türen, Ersatzgriff, Verflüssiger und Sackkarre bilden getrennte Körper."),(f"{len(wireY)} horizontal condenser runs.",f"{len(wireY)} horizontale Verflüssigerzüge."),("Fine gasket pleats are omitted.","Einzelne Dichtungsfalten entfallen."))
    f.write(ch,ch,{"en":"Used tall fridge-freezer with hand truck.","de":"Gebrauchte hohe Kühl-Gefrier-Kombination mit Sackkarre."} if s==50 else None)
if __name__=="__main__":
    fridge(50,[.991,1.142,1.313,1.525],[.333,.413,.493,.573,.653,.733,.813,.893,.973,1.053,1.133,1.213,1.293,1.373,1.453,1.533,1.613,1.693,1.773],[-.231,-.184,-.138,-.092,-.046,0,.046,.092,.138,.184,.231],[.916,1.179,1.465],True)
    fridge(100,[.991,1.142,1.313,1.525],[.333,.453,.573,.693,.813,.933,1.053,1.173,1.293,1.413,1.533,1.653,1.773],[-.230,-.154,-.077,0,.077,.154,.230],[.916,1.179,1.465],True)
    fridge(200,[.991,1.313,1.526],[.333,.513,.693,.873,1.053,1.233,1.413,1.593,1.773],[-.229,-.115,0,.115,.229],[.919,1.462],False)
    fridge(500,[.991,1.520],[.333,.621,.909,1.197,1.485,1.773],[-.225,0,.225],[1.179],False)
