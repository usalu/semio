"""🍽️ Second-hand freestanding dishwasher on a half-pallet with a chipped top and two wire racks."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-59-study"
def washer(s,palletZ,basketWires,top,wear):
    f=Fig("used-dishwasher","🔌️appliances/used-dishwasher",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,(lo,hi) in enumerate(palletZ):
        box("deck-board-"+str(i),"pallet",-.10,.70,.122,.144,lo,hi,"mustard-flat","pallet-spruce",1.04)
    for j,z in enumerate([-.243,0,.243]):
        box("skid-"+str(j),"pallet",-.10,.70,0,.022,z-.057,z+.057,"burnt-orange-flat","pallet-spruce",1.01)
        for k,x in enumerate([-.048,.300,.648]):box("block-"+str(j)+str(k),"pallet",x-.052,x+.052,.022,.122,z-.057,z+.057,"mustard-flat","pallet-spruce",1.03)
    box("machine-plinth","plinth",.525,.545,.154,.269,-.299,.299,"brown-black","pp-plinth",1.16)
    box("base-unit","base",.004,.532,.148,.269,-.293,.293,"teal-flat","base-unit",1.09)
    for name,b,lo,hi in [("left","side-l",.297,.300),("right","side-r",-.300,-.297)]:
        box("side-"+name,b,0,.545,.164,.964,lo,hi,"cream","painted-steel",1.18)
    box("back","back",0,.004,.164,.964,-.299,.299,"teal-flat","painted-steel",1.12)
    f.board("laminate-worktop","worktop",top,0,.030,"mustard-flat","laminate-chipboard",1.34)
    for k,y in [("floor",.269),("roof",.955)]:box("tub-"+k,"tub",.042,.537,y,y+.006,-.286,.286,"cream","stainless-steel",1.10)
    box("rear-liner","tub",.041,.048,.274,.955,-.286,.286,"teal-flat","stainless-steel",1.11)
    for tag,b,low,high,w in [("lower","basket-lower",.302,.484,.258),("upper","basket-upper",.609,.769,.249)]:
        for i,y in enumerate([low,high]):
            pts=[(.071,y,-w),(.521,y,-w),(.521,y,w),(.071,y,w)]
            for j,(a,bp) in enumerate(zip(pts,pts[1:]+pts[:1])):
                f.path(tag+"-perimeter-"+str(i)+str(j),b,[(*a,.004),(*bp,.004)],"burnt-orange-flat","coated-wire",1.16)
        for i,x in enumerate(basketWires):
            f.path(tag+"-wire-"+str(i),b,[(x,high,-w,.003),(x,low,-w+.014,.003),(x,low,w-.014,.003),(x,high,w,.003)],"mustard-flat","coated-wire",1.17)
        if tag=="lower":box("cutlery-holder",b,.365,.479,low+.008,low+.105,-.188,-.052,"teal-flat","cutlery-basket",1.18)
    for b,y in [("spray-lower",.285),("spray-upper",.572)]:
        f.path(b+"-arm",b,[(.082,y,0,.009),(.290,y,0,.014),(.500,y,0,.009)],"teal-flat","pp-grey",1.15)
    box("drop-door","door",.545,.600,.269,.879,-.299,.299,"cream","door-composite",1.27)
    box("yellowed-fascia","door",.548,.600,.879,.959,-.299,.299,"mustard-flat","panel-abs",1.28)
    f.run("programme-selector","door",[(.599,.931,.021,.021,2),(.622,.931,.020,.020,2)],"teal-flat","knob-abs",1.30,zc=.200)
    box("recessed-pull","door",.600,.602,.895,.923,-.094,.069,"brown-black","panel-abs",1.30)
    for j,(z,y,r,col,mat) in enumerate([(-.060,.744,.145,"teal-flat","pvc-hose"),(.125,.534,.097,"mustard-flat","pvc-hose"),(-.112,.488,.060,"brown-black","pvc-cable")]):
        for half in [0,1]:
            pts=[(-.015-j*.002,y+r*math.cos(math.pi*(half+k/8)),z+r*math.sin(math.pi*(half+k/8)),.009 if j<2 else .004) for k in range(9)]
            f.path("back-coil-"+str(j)+str(half),"hoses",pts,col,mat,1.21)
    box("tape-band","hoses",-.027,-.004,.720,.751,-.216,.087,"mustard-flat","packing-tape",1.24)
    if wear:
        f.path("bottom-rust","side-r",[(.053,.177,-.301,.002),(.086,.174,-.301,.002),(.123,.181,-.301,.002)],"burnt-orange-flat","painted-steel",1.21)
        f.path("worktop-ring","worktop",[(.286,.995,-.085,.002),(.303,.995,-.099,.002),(.326,.995,-.103,.002),(.347,.995,-.094,.002)],"burnt-orange-flat","laminate-chipboard",1.36)
    for shape in f.views["front"]:
        if shape["id"].startswith("back-coil-") or shape["id"]=="tape-band":shape["z"]=1.09
    ch=decisions(("Used freestanding dishwasher, sliding baskets and a broken laminate corner.","Gebrauchter Standgeschirrspüler mit Auszugskörben und gebrochener Arbeitsplattenecke."),("The cream drop door carries a yellowed panel and a grey replacement knob.","Die cremefarbene Klapptür trägt eine vergilbte Blende und einen Ersatzknopf."),(f"{len(basketWires)} wires per basket.",f"{len(basketWires)} Drähte je Korb."),("Individual water spots are omitted.","Einzelne Wasserflecken entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Second-hand dishwasher on a half pallet.","de":"Gebrauchter Geschirrspüler auf Halbpalette."} if s==50 else None)
if __name__=="__main__":
    washer(50,[(-.30,-.212),(-.182,-.101),(-.074,.020),(.045,.126),(.151,.215),(.238,.30)],[.083,.137,.191,.245,.299,.353,.407,.461,.509],[(0,-.30),(.575,-.30),(.600,-.274),(.600,.297),(0,.300)],True)
    washer(100,[(-.30,-.208),(-.176,-.081),(-.049,.049),(.081,.176),(.208,.30)],[.091,.161,.231,.301,.371,.441,.509],[(0,-.30),(.572,-.30),(.600,-.271),(.600,.297),(0,.300)],True)
    washer(200,[(-.30,-.180),(-.145,-.022),(.012,.139),(.173,.30)],[.099,.201,.303,.405,.507],[(0,-.30),(.569,-.30),(.600,-.268),(.600,.297),(0,.300)],False)
    washer(500,[(-.30,-.158),(-.112,.098),(.148,.30)],[.105,.305,.505],[(0,-.30),(.565,-.30),(.600,-.264),(.600,.297),(0,.300)],False)
