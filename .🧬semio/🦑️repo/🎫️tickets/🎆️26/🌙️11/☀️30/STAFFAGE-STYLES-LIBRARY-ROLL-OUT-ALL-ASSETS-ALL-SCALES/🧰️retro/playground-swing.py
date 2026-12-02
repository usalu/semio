"""🛝 Single rubber swing seat on twin chains between two braced A-frames."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-42-study"

def pendulum(s,links,anchors,collars):
    f=Fig("playground-swing","🪑️objects/playground-swing",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    steel="steel-galvanised"
    for side,z in [("near",-.875),("far",.875)]:
        for tag,x in [("left",0),("right",2)]:
            b="leg-"+tag
            f.slab(f"footplate-{tag}-{side}",b,[(x-.090,0),(x+.090,0),(x+.090,.012),(x-.090,.012)],z-.050,z+.050,"burnt-orange-flat",steel,2.01)
            f.path(f"sloping-leg-{tag}-{side}",b,[(x,.012,z,.030),(x+(.245 if x==0 else -.245),.600,z,.030),(1.0,2.390,z,.030)],"teal-flat" if tag=="left" else "burnt-orange-flat",steel,2.11,slender=True)
            if anchors:
                for k,off in enumerate([-.060,.060]):f.orb(f"foot-nut-{tag}-{side}-{k}",b,(x+off,.017,z),(.009,.005,.009),"brown-black",steel,2.16,steps=6)
        f.path("brace-"+side,"brace",[(.275,.600,z,.021),(1.725,.600,z,.021)],"mustard-flat",steel,2.10,slender=True)
        if collars:
            f.path("beam-socket-"+side,"beam",[(1.0,2.45,z-.060,.057),(1.0,2.45,z+.060,.057)],"burnt-orange-flat",steel,2.20,slender=True)
    f.path("crown-beam","beam",[(1.0,2.45,-.950,.0508),(1.0,2.45,.950,.0508)],"mustard-flat",steel,2.14,slender=True)
    for tag,z in [("left",.250),("right",-.250)]:
        b="chain-"+tag
        f.path("hanger-"+tag,"beam",[(1.0,2.45,z-.025,.057),(1.0,2.45,z+.025,.057)],"burnt-orange-flat",steel,2.19,slender=True)
        f.path("drop-eye-"+tag,b,[(1.000,2.400,z,.009),(1.000,2.363,z,.009)],"brown-black",steel,2.20,slender=True)
        f.path("hanging-chain-"+tag,b,[(1.0,2.365,z,.006),(1.0,1.885,z*.981,.006),(1.0,1.095,z*.924,.006),(1.0,.463,z*.829,.006)],"teal-flat",steel,2.17,slender=True)
        for k,y in enumerate(links):
            zz=z*(.829+.171*(y-.463)/1.902)
            f.path(f"chain-link-{tag}-{k}",b,[(.997,y+.016,zz,.0025),(.992,y+.011,zz,.0025),(.992,y-.010,zz,.0025),(.996,y-.016,zz,.0025),(1.004,y-.016,zz,.0025),(1.008,y-.010,zz,.0025),(1.008,y+.011,zz,.0025),(1.004,y+.016,zz,.0025)],"mustard-flat",steel,2.23,slender=True)
        f.orb("seat-eye-"+tag,"seat",(1.0,.452,z*.825),(.014,.019,.012),"mustard-flat","aluminium",2.22,steps=8)
    f.slab("rubber-seat","seat",[(.914,.414),(.919,.405),(.934,.400),(1.071,.400),(1.084,.405),(1.087,.416),(1.084,.430),(1.074,.435),(.927,.435),(.916,.428)],-.215,.215,"burnt-orange-flat","rubber",2.25)
    ch=decisions(("Single playground swing on a pair of A-frames with a rubber seat.","Einzelschaukel mit Gummisitz zwischen zwei A-Gestellen."),("Two independently anchored chains carry the narrow seat under the mustard crossbeam.","Zwei getrennt aufgehängte Ketten tragen den schmalen Sitz unter dem senffarbenen Querholm."),(f"{len(links)} highlighted chain links on each side.",f"{len(links)} hervorgehobene Kettenglieder je Seite."),("Individual galvanising crystals are omitted.","Einzelne Zinkkristalle entfallen."))
    f.write(ch,ch,{"en":"Single-seat playground swing with paired A-frames.","de":"Einplatzschaukel mit zwei A-Gestellen."} if s==50 else None)

if __name__=="__main__":
    pendulum(50,[.540,.612,.684,.756,.828,.900,1.135,1.371,1.607,1.843,2.079,2.295],True,True)
    pendulum(100,[.553,.674,.795,.916,1.292,1.669,2.045,2.278],True,True)
    pendulum(200,[.570,.788,1.624,2.236],False,True)
    pendulum(500,[],False,False)
