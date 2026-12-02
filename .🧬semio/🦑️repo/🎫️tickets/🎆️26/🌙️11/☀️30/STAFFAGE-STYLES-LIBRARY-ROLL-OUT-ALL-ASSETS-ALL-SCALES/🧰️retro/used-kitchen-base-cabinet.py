"""🚰 Reclaimed double kitchen base with inset sink, drainboard, tap and mismatched pulls."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-38-study"

def sinkbase(s,grooves,hoses,swelling):
    f=Fig("used-kitchen-base-cabinet","🛋️furniture/used-kitchen-base-cabinet",s,pen={50:.026,100:.020,200:.015,500:.010}[s])
    f.slab("moving-blanket","blanket",[(0,0),(.580,0),(.580,.012),(0,.012)],-.600,.600,"teal-flat","moving-blanket",1.82)
    for k,(x,z) in enumerate([(x,z) for x in [.050,.470] for z in [-.565,-.035,.035,.565]]):
        f.stack("adjustable-foot-"+str(k),"carcass",[(.012,x,.025,.025,3),(.029,x,.024,.024,3),(.035,x,.017,.017,3),(.162,x,.017,.017,3)],"brown-black","pp-plastic",1.92,zc=z)
    f.slab("kickboard","carcass",[(.500,.014),(.516,.014),(.516,.162),(.500,.162)],-.598,.598,"burnt-orange-flat","melamine-chipboard-aged",2.01)
    f.slab("backing","carcass",[(0,.162),(.004,.162),(.004,.882),(0,.882)],-.600,.600,"burnt-orange-flat","hdf-back",2.03)
    for k,(z0,z1) in enumerate([(-.600,-.582),(-.018,.018),(.582,.600)]):
        f.slab("carcass-side-"+str(k),"carcass",[(.003,.162),(.560,.162),(.560,.882),(.003,.882)],z0,z1,"mustard-flat","melamine-chipboard-aged",2.05)
    for tag,b,y,z0,z1 in [("floor","carcass",.162,-.582,.582),("side-shelf","carcass",.470,-.582,-.018),("drawer-floor","drawer",.758,-.554,-.046)]:
        f.slab(tag,b,[(.076 if tag=="drawer-floor" else .004,y),(.544,y),(.544,y+.011),(.076 if tag=="drawer-floor" else .004,y+.011)],z0,z1,"cream","melamine-chipboard-aged",2.09)
    if swelling:
        f.slab("swollen-sink-bay","carcass",[(.487,.179),(.560,.179),(.557,.189),(.490,.183)],.018,.582,"burnt-orange-flat","swollen-chipboard",2.10)
    for tag,b,z0,z1,y0,y1,c in [("sink-door","door-a",.001,.599,.162,.8805,"teal-flat"),("cupboard-door","door-b",-.599,-.001,.162,.7405,"mustard-flat"),("drawer-front","drawer",-.599,-.001,.742,.8805,"burnt-orange-flat")]:
        f.slab(tag,b,[(.560,y0),(.576,y0),(.579,y0+.003),(.579,y1-.003),(.576,y1),(.560,y1)],z0,z1,c,"foil-mdf-front",2.19)
    for k,(b,z,y0,y1,x) in enumerate([("door-a",.045,.657,.867,.604),("door-b",-.045,.595,.725,.599)]):
        metal="stainless-bar-handle" if k==0 else "aluminium-handle"
        f.path("upright-pull-"+str(k),b,[(x,y0,z,.005),(x,y1,z,.005)],"cream",metal,2.32,slender=True)
        for j,y in enumerate([y0,y1]):f.path(f"mount-{k}-{j}",b,[(.579,y,z,.005),(x,y,z,.005)],"cream",metal,2.31,slender=True)
    f.path("drawer-pull","drawer",[(.599,.811,-.365,.005),(.599,.811,-.235,.005)],"cream","aluminium-handle",2.32,slender=True)
    for k,z in enumerate([-.365,-.235]):f.path("drawer-pull-post-"+str(k),"drawer",[(.579,.811,z,.005),(.599,.811,z,.005)],"cream","aluminium-handle",2.31,slender=True)
    for tag,x0,x1,z0,z1 in [("rear",0,.050,-.600,.600),("nose",.550,.590,-.600,.600),("work",.050,.550,-.600,-.290),("end",.050,.550,.570,.600)]:
        f.slab("worktop-"+tag,"worktop",[(x0,.882),(x1,.882),(x1,.920),(x0,.920)],z0,z1,"mustard-flat","hpl-worktop",2.21)
    for tag,x0,x1,z0,z1 in [("drainer",.050,.550,-.290,.132),("rear-lip",.050,.147,.132,.570),("front-lip",.514,.550,.132,.570),("left-lip",.147,.514,.548,.570),("right-lip",.147,.514,.132,.140)]:
        f.slab(tag,"sink",[(x0,.918),(x1,.918),(x1,.928),(x0,.928)],z0,z1,"cream","stainless-steel-sink",2.23)
    f.slab("basin-floor","sink",[(.148,.760),(.514,.760),(.514,.766),(.148,.766)],.140,.548,"teal-flat","stainless-steel-sink",2.24)
    for k,x in enumerate([.147,.514]):
        f.slab("basin-wall-end-"+str(k),"sink",[(x-.002,.761),(x+.002,.761),(x+.003,.927),(x-.003,.927)],.137,.550,"teal-flat","stainless-steel-sink",2.25)
    for k,z in enumerate([.139,.548]):
        f.slab("basin-wall-side-"+str(k),"sink",[(.147,.761),(.514,.761),(.514,.927),(.147,.927)],z-.002,z+.002,"teal-flat","stainless-steel-sink",2.25)
    f.orb("drain","sink",(.333,.766,.344),(.030,.003,.030),"brown-black","stainless-steel-sink",2.26,steps=10)
    for k,z in enumerate(grooves):
        f.path("drainboard-flute-"+str(k),"sink",[(.105,.929,z,.003),(.460,.929,z,.003)],"teal-flat","stainless-steel-sink",2.27,slender=True)
    f.stack("mixer-tower","tap",[(.928,.100,.029,.028,3),(.942,.100,.028,.027,3),(1.028,.100,.023,.023,3),(1.040,.100,.018,.018,3)],"teal-flat","chrome-brass",2.30,zc=.340)
    f.path("spout","tap",[(.098,1.000,.340,.010),(.143,1.000,.340,.010),(.274,.996,.340,.010),(.304,.986,.340,.010)],"cream","chrome-brass",2.33,slender=True)
    f.path("tap-lever","tap",[(.101,1.033,.340,.009),(.067,1.045,.340,.009),(.028,1.062,.340,.008)],"burnt-orange-flat","chrome-brass",2.34,slender=True)
    for k,z in enumerate(hoses):
        f.path("inlet-hose-"+str(k),"tap",[(.096,.858,z,.006),(.102,.790,z-.004,.006),(.098,.705,z+.005,.006),(.101,.622,z+.011,.006)],"teal-flat","braided-hose",2.07,slender=True)
    ch=decisions(("Two base units with a drainer, deep sink, mixer tap and mismatched handles.","Zwei Unterschränke mit Abtropffläche, tiefem Becken, Mischbatterie und verschiedenen Griffen."),("Two doors, drawer, worktop, sink and mixer retain independent rig attachments.","Zwei Türen, Schublade, Arbeitsplatte, Becken und Armatur behalten ihre eigenen Anbindungen."),(f"{len(grooves)} flutes line the ribbed drainboard.",f"{len(grooves)} Rillen gliedern die Abtropffläche."),("Fine mineral deposits are omitted.","Feine Kalkablagerungen entfallen."))
    f.write(ch,ch,{"en":"Reclaimed double sink cabinet with a ribbed draining deck.","de":"Wiederverwendeter Spülenunterschrank mit gerillter Abtropffläche."} if s==50 else None)

if __name__=="__main__":
    sinkbase(50,[-.252,-.205,-.158,-.111,-.064,-.017,.030,.077],[.320,.356],True)
    sinkbase(100,[-.250,-.180,-.110,-.040,.030,.100],[.320,.356],True)
    sinkbase(200,[-.221,-.096,.034],[.340],False)
    sinkbase(500,[-.180,.033],[],False)
