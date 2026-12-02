"""🏖️ Seated sand excavator inside a mitred larch frame, with a bucket and spade."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-49-study"
def digger(s,cracks,sandmarks,pins):
    f=Fig("used-sandpit-digger","🪑️objects/used-sandpit-digger",s,pen={50:.017,100:.014,200:.010,500:.007}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,c,m,order)
    for k,(lo,hi) in enumerate([(0,.139),(.141,.280)]):
        for j,z in enumerate([-1.93,1.93]):
            box(f"long-timber-{k}-{j}","frame",-2,2,lo,hi,z-.07,z+.07,"burnt-orange-flat","larch-weathered",1.08)
        for j,x in enumerate([-1.93,1.93]):
            box(f"return-timber-{k}-{j}","frame",x-.07,x+.07,lo,hi,-1.86,1.86,"burnt-orange-flat","larch-weathered",1.08)
    for j in range(4):
        quad=[(-2,-2),(2,-2),(1.72,-1.72),(-1.72,-1.72)]
        for _ in range(j):quad=[(-z,x) for x,z in quad]
        f.board("mitred-bench-"+str(j),"ground",quad,.28,.325,"mustard-flat" if j==1 else "burnt-orange-flat","larch-fresh" if j==1 else "larch-weathered",1.14)
    box("sand-base","sand",-1.86,1.86,0,.068,-1.86,1.86,"mustard-flat","play-sand",1.02)
    pit=[(.13,-.09),(.49,-.13),(.67,.03),(.49,.26),(.17,.24),(.08,.084)]
    perimeter=[(-1.86,-1.86),(1.86,-1.86),(1.86,-.10),(1.86,1.86),(-1.86,1.86),(-1.86,.10)]
    for i in range(6):
        j=(i+1)%6;profile=[perimeter[i],perimeter[j],pit[j],pit[i]]
        f.board("sand-bank-"+str(i),"ground",profile,.068,.12,"mustard-flat","play-sand",1.04)
    f.stack("digging-spoil","sand",[(.12,.78,.34,.27,2),(.155,.79,.253,.194,2),(.196,.81,.114,.091,2),(.210,.80,.045,.04,2)],"mustard-flat","play-sand",1.09,zc=.62)
    for i,(x,z) in enumerate(sandmarks):
        f.orb("sand-scuff-"+str(i),"sand",(x,.121,z),(.046,.001,.010),"burnt-orange-flat","play-sand",1.11)
    f.stack("toy-pail","sand",[(.118,1.05,.057,.057,2),(.246,1.05,.083,.083,2),(.26,1.05,.085,.085,2)],"teal-flat","polypropylene-toy",1.15,zc=-.78)
    f.orb("pail-opening","sand",(1.05,.259,-.78),(.074,.002,.074),"brown-black","polypropylene-toy",1.17)
    f.path("toy-spade-handle","sand",[(.063,.132,-1.25,.011),(.301,.132,-1.18,.011)],"teal-flat","polypropylene-toy",1.13)
    f.slab("toy-spade-blade","sand",[(.293,.120),(.385,.120),(.402,.132),(.296,.141)],-1.228,-1.127,"burnt-orange-flat","polypropylene-toy",1.14)
    f.turned("buried-sleeve","sleeve",[(0,0),(0,.057),(.116,.057),(.12,.068),(.135,.070),(.137,0)],"burnt-orange-flat","steel-galvanised-weathered",1.20)
    f.turned("swivel-shaft","post",[(.095,0),(.095,.046),(.478,.046),(.50,.066),(.50,0)],"teal-flat","steel-painted",1.21)
    f.turned("turntable","turret",[(0,0),(0,.083),(.037,.087),(.060,.068),(.060,0)],"mustard-flat","steel-galvanised-weathered",1.23)
    box("seat-beam","beam",-.970,-.410,.500,.58,-.030,.030,"teal-flat","steel-painted",1.27)
    box("seat","beam",-.970,-.670,.58,.599,-.15,.15,"burnt-orange-flat","hdpe-board",1.30)
    box("seat-back","beam",-.970,-.951,.599,.86,-.15,.15,"burnt-orange-flat","hdpe-board",1.31)
    f.path("main-boom","boom",[(-.43,.61,0,.032),(-.183,.709,0,.036),(.108,.827,0,.028)],"teal-flat","steel-painted",1.34)
    f.path("dipper-arm","dipper",[(.108,.827,.046,.026),(.236,.548,.046,.027),(.37,.265,.046,.024)],"burnt-orange-flat","steel-painted",1.35)
    bucket=[(.22,.193),(.231,.133),(.269,.083),(.332,.065),(.455,.079),(.437,.106),(.389,.131),(.371,.190),(.329,.235)]
    for k,z in enumerate([-.044,.133]):
        f.slab("scoop-cheek-"+str(k),"bucket",bucket,z,z+.003,"mustard-flat","steel-worn",1.38)
    for i,((x,y),(xx,yy)) in enumerate(zip(bucket[:5],bucket[1:5])):
        f.slab("scoop-shell-"+str(i),"bucket",[(x,y),(xx,yy),(xx,yy+.005),(x,y+.005)],-.044,.136,"mustard-flat","steel-worn",1.37)
    for j,(b,z) in enumerate([("lever-boom",.10),("lever-dipper",-.10)]):
        f.path("control-"+str(j),b,[(-.63,.597,z,.010),(-.709,.889,z,.010)],"teal-flat","steel-painted",1.39)
        f.orb("grip-"+str(j),b,(-.711,.887,z),(.020,.022,.021),"brown-black","hdpe-board",1.40)
    for k,(b,x,y) in enumerate(pins):
        f.path("hinge-pin-"+str(k),b,[(x,y,-.041,.011),(x,y,.081,.011)],"mustard-flat","steel-galvanised-weathered",1.41)
    f.orb("lifting-eye","lift-eye",(-.55,.645,0),(.022,.032,.009),"mustard-flat","steel-galvanised-weathered",1.35)
    if cracks:f.path("bench-check","frame",[(-1.26,.327,-1.87,.003),(-1.01,.327,-1.86,.003),(-.89,.327,-1.879,.003)],"brown-black","larch-weathered",1.17)
    ch=decisions(("Seat-operated sandpit digger in a square, timber-edged sandbox.","Sitzbagger in quadratischem Sandkasten mit Holzeinfassung."),("Two levers operate the two arms and steel scoop above a hollow. A loose toy bucket and spade remain nearby.","Zwei Hebel bedienen Ausleger, Stiel und Stahlschaufel über einer Mulde. Spieleimer und Schippe liegen daneben."),(f"{len(pins)} exposed tool pivots.",f"{len(pins)} sichtbare Gerätegelenke."),("Individual sand grains are omitted.","Einzelne Sandkörner entfallen."))
    f.write(ch,ch,{"en":"Used sandpit and swivelling play digger.","de":"Gebrauchter Sandkasten mit drehbarem Spielbagger."} if s==50 else None)
if __name__=="__main__":
    digger(50,True,[(.18,.33),(.55,.35),(.89,.71),(-.88,-1.02),(1.24,.11)],[("boom",-.43,.61),("dipper",.108,.827),("bucket",.37,.265)])
    digger(100,True,[(.18,.33),(.89,.71),(-.88,-1.02)],[("dipper",.108,.827),("bucket",.37,.265)])
    digger(200,False,[(.89,.71)],[("dipper",.108,.827)])
    digger(500,False,[],[])
