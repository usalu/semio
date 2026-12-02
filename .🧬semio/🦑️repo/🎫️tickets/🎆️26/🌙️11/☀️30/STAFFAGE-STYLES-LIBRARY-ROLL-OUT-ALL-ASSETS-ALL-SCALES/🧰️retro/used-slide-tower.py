"""🛝 Larch play tower with lifting gable roof, rung ladder and a curved steel slide."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-49-study"
def tower(s,deckboards,slats,slide,worn):
    f=Fig("used-slide-tower","🪑️objects/used-slide-tower",s,pen={50:.023,100:.019,200:.015,500:.011}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16)],c,m,order,zc=(z1+z0)/2)
    for tag,x,z in [("fl",.60,.60),("fr",.60,-.60),("bl",-.60,.60),("br",-.60,-.60)]:
        b="post-"+tag
        box("footing-"+tag,"ground",x-.20,x+.20,-.8,-.2,z-.20,z+.20,"cream","concrete",1.01)
        box("shoe-"+tag,b,x-.065,x+.065,-.25,.25,z-.065,z+.065,"teal-flat","steel-galvanised-weathered",1.07)
        box(b,b,x-.060,x+.060,.1,2.60,z-.060,z+.060,"mustard-flat" if tag=="fr" else "burnt-orange-flat","larch-fresh" if tag=="fr" else "larch-weathered",1.12)
    for tag,z in [("left",.60),("right",-.60)]:
        box("joist-"+tag,"platform",-.63,.63,1.327,1.472,z-.033,z+.033,"burnt-orange-flat","larch-weathered",1.17)
        b="barrier-"+tag
        box("toprail-"+tag,b,-.54,.54,2.155,2.25,z-.024,z+.024,"mustard-flat","robinia",1.26)
        for i,x in enumerate(slats):
            box(f"barrier-{tag}-{i}",b,x-.06,x+.06,1.35,2.25,z-.034,z+.034,"teal-flat","larch-weathered",1.25)
    for i in range(deckboards):
        x=-.625+i*1.25/deckboards
        box("platform-board-"+str(i),"platform",x,x+1.25/deckboards-.005,1.472,1.50,-.624,.624,"mustard-flat","larch-weathered",1.23)
    for i,z in enumerate([-.295,.295]):
        f.path("ladder-stile-"+str(i),"ladder",[(-1.32,.014,z,.035),(-.744,1.59,z,.035),(-.66,1.83,z,.035)],"burnt-orange-flat","larch-weathered",1.30)
        f.path("entry-grip-"+str(i),"platform",[(.491,1.75,z,.016),(.491,2.08,z,.016),(.580,2.13,z,.016),(.641,2.035,z,.016),(.641,1.75,z,.016)],"teal-flat","steel-galvanised-weathered",1.33)
    for i in range(5):
        h=.25*(i+1);x=-1.235+.364*h
        f.path("robinia-rung-"+str(i),"ladder",[(x,h,-.296,.0225),(x,h,.296,.0225)],"mustard-flat","robinia",1.32)
        if worn:f.path("polished-rung-"+str(i),"ladder",[(x,h,-.112,.023),(x,h,.112,.023)],"cream","robinia",1.34)
    for j,((x,y),(xx,yy)) in enumerate(zip(slide,slide[1:])):
        f.slab("slide-bed-"+str(j),"slide",[(x,y-.003),(xx,yy-.003),(xx,yy),(x,y)],-.227,.227,"cream","stainless-scratched",1.38)
    wall=slide+[(x,y+(.15 if x<1.6 else .08 if x<3.2 else .035)) for x,y in reversed(slide)]
    for tag,z in [("left",.226),("right",-.228)]:
        f.slab("flange-"+tag,"slide",wall,z,z+.003,"mustard-flat","stainless-scratched",1.40)
    box("end-footing","ground",3.28,3.58,-.70,-.16,-.16,.16,"cream","concrete",1.01)
    f.stack("slide-prop","slide-leg",[(-.30,3.43,.033,.033,2),(.30,3.43,.033,.033,2)],"teal-flat","steel-galvanised-weathered",1.36)
    for i,x in enumerate([3.55,4.05]):
        for j,z in enumerate([-.5,0]):
            box(f"safety-tile-{i}-{j}","ground",x,x+.50,0,.045,z,z+.50,"burnt-orange-flat" if i!=j else "mustard-flat","rubber-granulate",1.09)
    for i,z in enumerate([-.60,.60]):
        box("truss-tie-"+str(i),"roof",-.66,.66,2.56,2.64,z-.034,z+.034,"burnt-orange-flat","larch-weathered",1.44)
        f.path("kingpost-"+str(i),"roof",[(0,2.62,z,.032),(0,3.47,z,.032)],"mustard-flat","larch-weathered",1.46)
        for j,x in enumerate([-.89,.89]):
            f.path(f"rafter-{i}-{j}","roof",[(x,2.748,z,.034),(0,3.49,z,.034)],"burnt-orange-flat","larch-weathered",1.45)
    f.slab("roof-back","roof",[(-.90,2.74),(0,3.49),(0,3.527),(-.90,2.778)],-.8,.8,"teal-flat","larch-weathered",1.48)
    f.slab("roof-front","roof",[(0,3.49),(.90,2.74),(.90,2.778),(0,3.527)],-.8,.8,"burnt-orange-flat","larch-weathered",1.48)
    f.slab("ridge-cap","roof",[(-.08,3.466),(0,3.556),(.08,3.466),(.06,3.464),(0,3.528),(-.06,3.464)],-.80,.80,"mustard-flat","steel-galvanised-weathered",1.50)
    for j,z in enumerate([-.60,.60]):
        f.path("lifting-eye-"+str(j),"roof",[(.027*math.cos(i*math.tau/16),3.595+.027*math.sin(i*math.tau/16),z,.005) for i in range(17)],"mustard-flat","steel-galvanised-weathered",1.52)
    ch=decisions(("Gabled timber slide tower on four separate post foundations.","Holz-Rutschturm mit Giebeldach auf vier einzelnen Pfostenfundamenten."),("A steep ladder leads to the board-enclosed platform. The steel chute curves down to a level run-out above four rubber tiles.","Eine steile Leiter führt zur brettergeschützten Plattform. Die Stahlrutsche läuft über vier Gummiplatten flach aus."),(f"{deckboards} individual deck boards and {len(slide)-1} slide-bed sections.",f"{deckboards} einzelne Plattformbretter und {len(slide)-1} Abschnitte im Rutschbett."),("Fine scratches in the steel are omitted.","Feine Kratzer im Stahl entfallen."))
    f.write(ch,ch,{"en":"Used larch municipal slide tower.","de":"Gebrauchter kommunaler Rutschturm aus Lärche."} if s==50 else None)
if __name__=="__main__":
    tower(50,9,[-.40,-.20,0,.20,.40],[(.623,1.5),(1.02,1.5),(1.16,1.489),(1.31,1.453),(1.45,1.402),(1.53,1.363),(2.94,.398),(3.10,.340),(3.26,.310),(3.43,.30),(3.93,.30),(3.973,.274)],True)
    tower(100,7,[-.40,-.20,0,.20,.40],[(.623,1.5),(1.02,1.5),(1.27,1.465),(1.53,1.363),(2.94,.398),(3.16,.325),(3.43,.30),(3.93,.30),(3.973,.274)],True)
    tower(200,5,[-.39,-.13,.13,.39],[(.623,1.5),(1.02,1.5),(1.53,1.363),(2.94,.398),(3.43,.30),(3.93,.30),(3.973,.274)],False)
    tower(500,3,[-.39,0,.39],[(.623,1.5),(1.08,1.5),(1.53,1.363),(2.94,.398),(3.43,.30),(3.973,.29)],False)
