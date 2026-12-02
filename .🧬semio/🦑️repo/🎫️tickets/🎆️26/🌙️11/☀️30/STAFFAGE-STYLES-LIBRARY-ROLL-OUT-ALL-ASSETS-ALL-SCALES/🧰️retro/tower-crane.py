"""🏗️ Hammerhead tower crane with laced mast, triangular jib and suspended concrete skip."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-78-study"
def crane(s,bays,panels,back):
    f=Fig("tower-crane","🏗️machinery/tower-crane",s,pen=.016)
    def box(t,b,x,u,y,v,z,w,c,m,l):f.slab(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    def bar(t,b,p,q,r,c="mustard-flat",m="steel-s355",l=1.12):f.path(t,b,[(*p,r),(*q,r)],c,m,l)
    for k,(x,z) in enumerate([(2.4,0),(-2.4,0),(0,2.4),(0,-2.4)]):
        a,b=(1.1,1.2) if x else (1.2,1.1)
        box("ballast-"+str(k),"base",x-a,x+a,.08,1.5,z-b,z+b,"cream","concrete",1.01)
    box("cruciform-x","base",-3.5,3.5,0,.70,-.34,.34,"teal-flat","steel-s355",1.03)
    box("cruciform-z","base",-.34,.34,0,.70,-3.5,3.5,"teal-flat","steel-s355",1.03)
    for k,(x,z) in enumerate([(-.92,-.92),(.92,-.92),(.92,.92),(-.92,.92)]):
        box("mast-leg-"+str(k),"mast",x-.08,x+.08,1,40,z-.08,z+.08,"mustard-flat","steel-s355",1.10)
        bar("head-leg-"+str(k),"slewing",(1.16*x,41.20,.95*z),(.06*x,52,.065*z),.095,"burnt-orange-flat")
    for j in range(bays):
        y=1+j*39/bays;h=39/bays;sign=(-1)**j
        for k,z in enumerate([-.92,.92]):bar(f"mast-face-{j}-{k}","mast",(-sign*.92,y,z),(sign*.92,y+h,z),.075)
        for k,x in enumerate([-.92,.92]):bar(f"mast-end-{j}-{k}","mast",(x,y,sign*.92),(x,y+h,-sign*.92),.075)
    box("slew-platform","slewing",-2,3.28,40.40,41.20,-2.25,1.32,"teal-flat","steel-s355",1.16)
    f.slab("cab-shell","slewing",[(1.45,41.20),(3.00,41.20),(3.3,42.68),(3.30,43.30),(1.45,43.30)],-2.25,-.85,"mustard-flat","steel-s355",1.18)
    f.slab("cab-window","slewing",[(1.59,41.93),(3.0,41.93),(3.15,42.75),(3.15,43.12),(1.59,43.12)],-2.26,-2.25,"teal-flat","glass",1.19)
    for b,x0,x1,count in [("jib",.60,55,panels),("counter-jib",-.6,-16.50,back)]:
        for j,z in enumerate([-.60,.60]):bar(b+"-rail-"+str(j),b,(x0,43.65,z),(x1,43.65,z),.082)
        bar(b+"-ridge",b,(x0,45.14,0),(x1,45.14,0),.085,"burnt-orange-flat")
        for j in range(count):
            x=x0+(x1-x0)*j/count;u=x0+(x1-x0)*(j+1)/count
            for k,z in enumerate([-.60,.60]):
                bar(f"{b}-web-{j}-{k}",b,(x,43.65,z),((x+u)/2,45.14,0),.064)
                bar(f"{b}-web-return-{j}-{k}",b,((x+u)/2,45.14,0),(u,43.65,z),.064)
    for k,x in enumerate([-16.48,22.49,40.55]):bar("pendant-"+str(k),"slewing",(0,52.02,0),(x,45.15,0),.04,"teal-flat","wire-rope",1.20)
    bar("head-sheave","slewing",(0,52,-.10),(0,52,.10),.25,"teal-flat","machinery",1.21)
    box("tip-stop","jib",54.90,55.30,43.60,43.87,-.68,.68,"burnt-orange-flat","steel-s355",1.17)
    box("winch-house","winch",-7,-3,45.15,46.94,-.70,.70,"teal-flat","machinery",1.18)
    for k,x in enumerate([-15.70,-15.27,-14.84,-14.41]):box("tail-weight-"+str(k),"counterweight",x,x+.40,41.50,43.62,-1.2,1.2,"cream","concrete",1.15)
    box("trolley","trolley",2.3,3.7,43.09,43.68,-.76,.76,"burnt-orange-flat","machinery",1.21)
    for j in range(8):
        y=43.05-j*5
        for k,x in enumerate([2.796,3.204]):bar(f"rope-{j+1}-{k}","rope-"+str(j+1),(x,y+.05,0),(x,y-5.75,0),.018,"teal-flat","wire-rope",1.22)
    box("hoist-block","hoist-block",2.56,3.44,36.98,37.57,-.25,.25,"burnt-orange-flat","machinery",1.23)
    for k,z in enumerate([-.44,.44]):bar("skip-bail-"+str(k),"skip",(3,37,0),(3,35.8,z),.035,"teal-flat","wire-rope",1.24)
    f.stack("concrete-skip","skip",[(34.67,3,.19,.19,2),(34.95,3,.29,.29,2),(35.47,3,.67,.67,2),(35.80,3,.70,.70,2)],"mustard-flat","skip-steel",1.25)
    ch=decisions(("Hammerhead crane with a triangular jib and a four-chord lattice mast.","Turmdrehkran mit Dreiecksausleger und viergurtigem Gittermast."),("Tail ballast and winch balance the trolley and suspended skip.","Heckballast und Windwerk bilden das Gegengewicht zu Laufkatze und Betonkübel."),(f"{bays} mast bays and {panels} forward jib panels.",f"{bays} Mastfelder und {panels} vordere Auslegerfelder."),("Individual flange bolts are omitted.","Einzelne Flanschschrauben entfallen."))
    f.write(ch,ch,{"en":"Hammerhead tower crane.","de":"Obendrehender Turmdrehkran."} if s==50 else None)
if __name__=="__main__":
    crane(50,14,18,6)
    crane(100,12,15,5)
    crane(200,10,12,4)
    crane(500,8,9,3)
