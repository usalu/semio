"""✍️ Mid-century teak pedestal desk with a replacement chrome pull and keyed top drawer."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-40-study"

def teakdesk(s,grain,key,sticker):
    f=Fig("used-writing-desk","🛋️furniture/used-writing-desk",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.slab("moving-pad","blanket",[(-.620,0),(.620,0),(.620,.020),(-.620,.020)],-.320,.320,"teal-flat","moving-blanket",1.82)
    f.slab("teak-worktop","top",[(-.600,.739),(-.596,.735),(.596,.735),(.600,.739),(.600,.756),(.596,.760),(-.596,.760),(-.600,.756)],-.300,.300,"mustard-flat","teak-veneered-chipboard",2.22)
    for i,(b,x0,x1) in enumerate([("leg-panel",-.570,-.545),("carcass",.170,.189),("carcass",.551,.570)]):
        f.slab("pedestal-upright-"+str(i),b,[(x0,.020),(x1,.020),(x1,.735),(x0,.735)],-.280,.280,"burnt-orange-flat","teak-veneered-chipboard",2.21)
    f.slab("modesty-screen","carcass",[(-.545,.300),(.170,.300),(.170,.735),(-.545,.735)],.254,.270,"teal-flat","teak-veneered-chipboard",2.06)
    f.slab("pedestal-rear","carcass",[(.189,.064),(.551,.064),(.551,.735),(.189,.735)],.272,.280,"burnt-orange-flat","hardboard",2.07)
    f.slab("pedestal-bottom","carcass",[(.189,.064),(.551,.064),(.551,.080),(.189,.080)],-.261,.272,"mustard-flat","chipboard-p2",2.08)
    f.slab("pedestal-plinth","carcass",[(.189,.020),(.551,.020),(.551,.064),(.189,.064)],-.240,-.224,"brown-black","solid-teak",2.08)
    for tag,y0,y1,c in [("bottom",.083,.403,"burnt-orange-flat"),("middle",.406,.589,"mustard-flat"),("top",.592,.732,"burnt-orange-flat")]:
        b="drawer-"+tag
        f.slab("drawer-face-"+tag,b,[(.1905,y0),(.5495,y0),(.5495,y1),(.1905,y1)],-.280,-.261,c,"teak-veneered-chipboard",2.17)
        f.slab("drawer-tray-"+tag,b,[(.202,y0+.018),(.538,y0+.018),(.538,y0+.023),(.202,y0+.023)],-.260,.244,"cream","hardboard",2.13)
        for k,x in enumerate([.203,.537]):
            f.slab(f"drawer-wall-{tag}-{k}",b,[(x-.005,y0+.020),(x+.005,y0+.020),(x+.005,y1-.019),(x-.005,y1-.019)],-.260,.244,"mustard-flat","chipboard-p2",2.14)
        if tag=="middle":
            f.path("replacement-bar",b,[(.306,.560,-.300,.005),(.434,.560,-.300,.005)],"cream","chrome-steel",2.26,slender=True)
            for k,x in enumerate([.306,.434]):f.path("bar-post-"+str(k),b,[(x,.560,-.280,.005),(x,.560,-.300,.005)],"cream","chrome-steel",2.26,slender=True)
        else:
            f.slab("teak-lip-"+tag,b,[(.220,y1-.027),(.520,y1-.027),(.520,y1-.009),(.220,y1-.009)],-.298,-.280,"mustard-flat","solid-teak",2.24)
    if key:f.orb("brass-keyhole","drawer-top",(.370,.649,-.281),(.009,.010,.003),"brown-black","brass",2.28,steps=8)
    if sticker:f.slab("price-label","carcass",[(.569,.500),(.571,.500),(.571,.540),(.569,.540)],.020,.080,"cream","paper-label",2.30)
    for k,z in enumerate(grain):
        f.path("veneer-grain-"+str(k),"top",[(-.472,.760,z,.0015),(-.245,.760,z-.005,.002),(.056,.760,z+.004,.0015),(.489,.760,z,.0015)],"burnt-orange-flat","teak-veneered-chipboard",2.27,slender=True)
    ch=decisions(("Teak writing desk on a slab leg and three-drawer pedestal.","Teakschreibtisch auf Wange und dreischübigem Container."),("The deep lower drawer and keyed top drawer retain their wood pulls; the central drawer has a chrome replacement.","Tiefe untere und abschließbare obere Schublade tragen Holzgriffe; der mittlere Griff ist verchromt."),(f"{len(grain)} long grain marks on the writing surface.",f"{len(grain)} lange Maserungszüge auf der Schreibfläche."),("Minor edge chips are omitted.","Kleine Kantenabplatzer entfallen."))
    f.write(ch,ch,{"en":"Reclaimed teak writing desk with chrome replacement pull.","de":"Wiederverwendeter Teakschreibtisch mit verchromtem Ersatzgriff."} if s==50 else None)

if __name__=="__main__":
    teakdesk(50,[-.213,-.087,.052,.203],True,True)
    teakdesk(100,[-.179,.122],True,True)
    teakdesk(200,[.089],True,False)
    teakdesk(500,[],False,False)
