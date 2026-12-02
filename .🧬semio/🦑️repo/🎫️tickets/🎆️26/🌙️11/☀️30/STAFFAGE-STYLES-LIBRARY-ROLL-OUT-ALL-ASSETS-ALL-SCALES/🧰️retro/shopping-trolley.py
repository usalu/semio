"""🛒 Tapered wire shopping trolley with swivel castors, lower tray and nesting gate."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-42-study"

def cart(s,pickets,belts,grid,spokes):
    f=Fig("shopping-trolley","🪑️objects/shopping-trolley",s,pen={50:.023,100:.017,200:.013,500:.009}[s])
    for name,x,z in [("rear-l",-.295,.250),("rear-r",-.295,-.250),("front-l",.265,.198),("front-r",.265,-.198)]:
        wheel="wheel-"+name;fork="castor-"+name
        f.wheel("tyre-"+name,wheel,.062,0,z-.016,z+.016,"brown-black","pu-tyre",2.01)
        f.wheel("hub-"+name,wheel,.031,0,z-.017,z+.017,"mustard-flat","zinc-wire",2.07)
        f.path("castor-yoke-"+name,fork,[(x+.035,.155,z,.010),(x+.035,.121,z,.010),(x+.022,.091,z,.009),(x,.062,z,.008)],"burnt-orange-flat","zinc-tube",2.09,slender=True)
        if spokes:
            f.path("hub-mark-"+name,wheel,[(x-.021,.063,z+.017,.003),(x+.021,.063,z+.017,.003)],"cream","zinc-wire",2.11,slender=True)
    for tag,sign in [("left",1),("right",-1)]:
        f.path("chassis-rail-"+tag,"chassis",[(-.303,.168,sign*.273,.012),(.030,.168,sign*.236,.012),(.334,.168,sign*.195,.012)],"teal-flat","zinc-tube",2.12,slender=True)
        f.path("basket-stay-"+tag,"chassis",[(-.254,.168,sign*.265,.012),(-.300,.365,sign*.245,.012),(-.355,.547,sign*.213,.012)],"teal-flat","zinc-tube",2.13,slender=True)
        f.path("front-stay-"+tag,"chassis",[(.278,.172,sign*.202,.009),(.110,.357,sign*.206,.009),(-.125,.548,sign*.207,.009)],"mustard-flat","zinc-tube",2.13,slender=True)
        f.path("rim-"+tag,"basket",[(-.395,.875,sign*.255,.004),(.520,.875,sign*.215,.004)],"burnt-orange-flat","zinc-wire",2.25,slender=True)
        f.path("basket-floor-edge-"+tag,"basket",[(-.360,.540,sign*.210,.004),(.260,.565,sign*.186,.004)],"teal-flat","zinc-wire",2.16,slender=True)
        for k,t in enumerate(pickets):
            f.path(f"side-picket-{tag}-{k}","basket",[(-.360+.620*t,.540+.025*t,sign*(.210-.024*t),.003),(-.395+.915*t,.875,sign*(.255-.040*t),.003)],"mustard-flat" if k%4==0 else "teal-flat","zinc-wire",2.21,slender=True)
        for k,t in enumerate(belts):
            f.path(f"belt-{tag}-{k}","basket",[(-.360-.035*t,.540+.335*t,sign*(.210+.045*t),.003),(.260+.260*t,.565+.310*t,sign*(.186+.029*t),.003)],"teal-flat","zinc-wire",2.20,slender=True)
        f.path("handle-upright-"+tag,"handle",[(-.357,.541,sign*.210,.011),(-.394,.867,sign*.255,.011),(-.431,.927,sign*.251,.011),(-.507,.982,sign*.248,.011)],"burnt-orange-flat","zinc-tube",2.26,slender=True)
    for tag,b,x,y,w,c,r in [("lower-cross","chassis",.330,.168,.200,"teal-flat",.012),("floor-front","basket",.260,.565,.186,"teal-flat",.004),("front-rim","basket",.520,.875,.215,"burnt-orange-flat",.004),("gate-hinge","gate",-.395,.875,.255,"burnt-orange-flat",.004),("gate-bottom","gate",-.361,.555,.207,"teal-flat",.004)]:
        f.path(tag,b,[(x,y,-w,r),(x,y,w,r)],c,"zinc-tube" if b=="chassis" else "zinc-wire",2.20,slender=True)
    for k,t in enumerate(grid):
        f.path("front-grid-"+str(k),"basket",[(.260,.565,.186*t,.003),(.520,.875,.215*t,.003)],"teal-flat","zinc-wire",2.22,slender=True)
        f.path("gate-grid-"+str(k),"gate",[(-.361,.555,.207*t,.003),(-.394,.867,.249*t,.003)],"mustard-flat","zinc-wire",2.22,slender=True)
        f.path("basket-floor-wire-"+str(k),"basket",[(-.360,.540,.210*t,.003),(.260,.565,.186*t,.003)],"teal-flat","zinc-wire",2.15,slender=True)
        f.path("lower-luggage-tray-"+str(k),"chassis",[(-.233,.183,.264*t,.003),(.253,.183,.202*t,.003)],"teal-flat","zinc-wire",2.12,slender=True)
    for k,t in enumerate(belts):
        x=.260+.260*t;y=.565+.310*t;w=.186+.029*t
        f.path("front-horizontal-"+str(k),"basket",[(x,y,-w,.003),(x,y,w,.003)],"teal-flat","zinc-wire",2.23,slender=True)
        x=-.361-.034*t;y=.555+.320*t;w=.207+.048*t
        f.path("gate-horizontal-"+str(k),"gate",[(x,y,-w,.003),(x,y,w,.003)],"mustard-flat","zinc-wire",2.23,slender=True)
    f.path("handle-core","handle",[(-.507,.982,-.273,.014),(-.507,.982,.273,.014)],"burnt-orange-flat","zinc-tube",2.28,slender=True)
    f.path("plastic-grip","handle",[(-.507,.982,-.240,.019),(-.507,.982,.240,.019)],"mustard-flat","pp-grip",2.30,slender=True)
    f.slab("coin-lock","handle",[(-.507,.948),(-.452,.948),(-.450,.985),(-.459,.995),(-.506,.995)],-.050,.050,"teal-flat","pp-grip",2.32)
    ch=decisions(("Tapered wire shopping trolley with lower luggage tray, nesting gate and four swivel castors.","Konischer Draht-Einkaufswagen mit unterer Ablage, Einschubklappe und vier Lenkrollen."),("The rear gate swings independently and the bright hand grip stays on its bent uprights.","Die Heckklappe schwingt unabhängig; der helle Schiebegriff sitzt an gebogenen Holmen."),(f"{len(pickets)} upright wires per basket side.",f"{len(pickets)} stehende Drähte je Korbseite."),("Small galvanised surface marks are omitted.","Kleine Spuren auf der verzinkten Oberfläche entfallen."))
    f.write(ch,ch,{"en":"Wire supermarket trolley with articulated nesting gate.","de":"Draht-Einkaufswagen mit beweglicher Einschubklappe."} if s==50 else None)

if __name__=="__main__":
    cart(50,[0,.08,.16,.24,.32,.40,.48,.56,.64,.72,.80,.88,.95,1],[.22,.43,.65,.84],[-1,-.8,-.6,-.4,-.2,0,.2,.4,.6,.8,1],True)
    cart(100,[0,.13,.26,.39,.52,.65,.78,.9,1],[.31,.61,.83],[-1,-.72,-.43,-.14,.14,.43,.72,1],True)
    cart(200,[0,.20,.40,.60,.80,1],[.42,.74],[-1,-.5,0,.5,1],False)
    cart(500,[0,.33,.67,1],[.56],[-1,0,1],False)
