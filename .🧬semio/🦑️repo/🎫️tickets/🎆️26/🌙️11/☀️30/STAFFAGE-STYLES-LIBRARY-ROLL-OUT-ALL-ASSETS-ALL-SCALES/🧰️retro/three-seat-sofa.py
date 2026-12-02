"""🛋️ Three-seat sofa with upholstered arms, boxed cushions and splayed beech feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-35-study"

def lounge(s,buttons,welts,feet):
    f=Fig("three-seat-sofa","🛋️furniture/three-seat-sofa",s,pen={50:.035,100:.027,200:.019,500:.014}[s])
    fabric="upholstery-fabric"
    for i,x in enumerate([.120,1.880]):
        for j,z in enumerate([-.363,.363]):
            f.stack(f"taper-foot-{i}-{j}","frame",[(0,x,.029,.028,5),(.080,x+(.007 if i==0 else -.007),.023,.024,5),(.111,x+(.008 if i==0 else -.008),.024,.025,5)],"brown-black","beech-timber",2.0,zc=z)
            if feet:f.stack(f"foot-ferrule-{i}-{j}","frame",[(0,x,.029,.028,5),(.023,x,.028,.027,5)],"mustard-flat","beech-timber",2.05,zc=z)
    f.slab("suspended-deck","frame",[(.102,.102),(1.898,.102),(1.900,.218),(1.880,.232),(.120,.232),(.100,.219)],-.438,.449,"burnt-orange-flat","birch-plywood",2.16)
    f.slab("upholstered-back-rail","frame",[(.173,.200),(1.827,.200),(1.827,.827),(1.812,.850),(.188,.850),(.173,.827)],.313,.448,"burnt-orange-flat",fabric,2.24)
    for name,x in [("left",.100),("right",1.900)]:
        b="arm-"+name
        f.stack("box-arm-"+name,b,[(.100,x,.094,.425,5),(.116,x,.100,.446,5),(.568,x,.100,.450,5),(.606,x,.096,.441,4),(.620,x,.081,.423,4)],"teal-flat",fabric,2.42)
        if welts:
            f.path("arm-welt-"+name,b,[(x-.065,.610,-.425,.004),(x+.061,.610,-.425,.004),(x+.082,.610,-.397,.004),(x+.082,.610,.396,.004)],"cream",fabric,2.52,slender=True)
    for index,(xa,xb) in enumerate([(.202,.731),(.735,1.265),(1.269,1.798)],1):
        centre=(xa+xb)/2;half=(xb-xa)/2;seat="seat-"+str(index);back="back-"+str(index)
        f.stack("seat-cushion-"+str(index),seat,[(.230,centre,half-.013,.263,4),(.245,centre,half,.282,4),(.407,centre,half,.285,4),(.431,centre,half-.007,.277,4),(.440,centre,half-.024,.265,4)],"teal-flat",fabric,2.34,zc=-.145)
        f.stack("back-cushion-"+str(index),back,[(.230,centre,half-.022,.049,4),(.270,centre,half,.069,4),(.435,centre,half,.104,4),(.703,centre,half,.108,4),(.776,centre,half-.005,.089,4),(.800,centre,half-.024,.066,4)],"teal-flat" if index!=2 else "mustard-flat",fabric,2.37,zc=.254)
        if welts:f.path("seat-piping-"+str(index),seat,[(xa+.012,.420,-.415,.004),(xa+.036,.420,-.427,.004),(xb-.036,.420,-.427,.004),(xb-.012,.420,-.415,.004)],"cream",fabric,2.53,slender=True)
        for j,(dx,y) in enumerate(buttons):
            f.orb(f"tuft-{index}-{j}",back,(centre+dx,y,.147),(.013,.012,.005),"burnt-orange-flat" if index==2 else "mustard-flat",fabric,2.55,steps=8)
    ch=decisions(("Three-seat lounge sofa with a mustard middle back and teal side cushions.","Dreisitziges Sofa mit ockerfarbener mittlerer Rückenlehne und petrolfarbenen Seitenpolstern."),("Three independent seat and back cushions sit between upholstered box arms.","Drei unabhängige Sitz- und Rückenkissen sitzen zwischen gepolsterten Armlehnen."),(f"{len(buttons)} tufting buttons per back cushion.",f"{len(buttons)} Heftknöpfe je Rückenkissen."),("Individual fabric threads are omitted.","Einzelne Gewebefäden entfallen."))
    f.write(ch,ch,{"en":"Three-seat sofa with contrasting centre cushion.","de":"Dreisitzer mit kontrastierendem Mittelkissen."} if s==50 else None)

if __name__=="__main__":
    lounge(50,[(-.125,.510),(.125,.510),(-.125,.655),(.125,.655)],True,True)
    lounge(100,[(-.112,.600),(.112,.600)],True,True)
    lounge(200,[(0,.600)],True,False)
    lounge(500,[],False,False)
