"""📦 Five tapered Euro crates with open hand slots, exposed rim and nesting feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-43-study"

def stack(s,stiffeners,floorbars,corners):
    f=Fig("storage-crate-stack","🪑️objects/storage-crate-stack",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    m="hdpe-crate"
    for i,(y,c) in enumerate([(0,"teal-flat"),(.300,"mustard-flat"),(.600,"teal-flat"),(.900,"burnt-orange-flat"),(1.200,"teal-flat")],1):
        b=f"crate-{i}"
        f.stack("nesting-foot-"+str(i),b,[(y,0,.257,.157,8),(y+.014,0,.261,.162,8)],"brown-black",m,2.01)
        f.slab("floor-"+str(i),b,[(-.263,y+.012),(.263,y+.012),(.263,y+.020),(-.263,y+.020)],-.162,.162,c,m,2.03)
        for tag,z in [("near",-1),("far",1)]:
            for k,(lo,hi) in enumerate([(-.286,-.078),(.078,.286)]):
                f.slab(f"handle-end-{i}-{tag}-{k}",b,[(lo,y+.214),(hi,y+.214),(hi,y+.251),(lo,y+.251)],min(z*.180,z*.173),max(z*.180,z*.173),c,m,2.09)
            f.slab(f"long-wall-{i}-{tag}",b,[(-.263,y+.014),(.263,y+.014),(.286,y+.216),(-.286,y+.216)],min(z*.177,z*.164),max(z*.177,z*.164),c,m,2.07)
            f.slab(f"handle-bridge-{i}-{tag}",b,[(-.287,y+.248),(.287,y+.248),(.294,y+.294),(-.294,y+.294)],min(z*.190,z*.179),max(z*.190,z*.179),c,m,2.13)
            f.slab(f"long-rim-{i}-{tag}",b,[(-.300,y+.292),(.300,y+.292),(.300,y+.300),(-.300,y+.300)],min(z*.200,z*.177),max(z*.200,z*.177),"mustard-flat" if i%2 else "burnt-orange-flat",m,2.19)
            for k,x in enumerate(stiffeners):
                f.path(f"stiffener-{i}-{tag}-{k}",b,[(x*.930,y+.025,z*.171,.003),(x,y+.209,z*.178,.004)],"cream" if i==4 else "mustard-flat",m,2.12,slender=True)
        for tag,sign in [("left",-1),("right",1)]:
            f.slab(f"end-wall-{i}-{tag}",b,[(sign*.256,y+.014),(sign*.262,y+.014),(sign*.294,y+.293),(sign*.285,y+.293)],-.178,.178,c,m,2.08)
            f.slab(f"end-rim-{i}-{tag}",b,[(sign*.280,y+.292),(sign*.300,y+.292),(sign*.300,y+.300),(sign*.280,y+.300)],-.177,.177,"mustard-flat" if i%2 else "burnt-orange-flat",m,2.19)
        if i==5:
            for k,x in enumerate(floorbars):
                f.path("floor-rib-"+str(k),b,[(x,y+.020,-.145,.002),(x,y+.020,.145,.002)],"mustard-flat",m,2.05,slender=True)
        if corners:
            for k,(sx,sz) in enumerate([(-1,-1),(-1,1),(1,-1),(1,1)]):
                f.path(f"corner-rib-{i}-{k}",b,[(sx*.258,y+.020,sz*.158,.005),(sx*.289,y+.291,sz*.180,.006)],"burnt-orange-flat",m,2.15,slender=True)
    ch=decisions(("Five separately handled, tapered storage crates with an open upper bin.","Fünf einzeln greifbare konische Lagerkisten mit offenem oberstem Behälter."),("Hand slots sit below the nesting lips and each bin retains its own stacking pivot.","Grifflöcher liegen unter den Stapelrändern; jede Kiste behält ihren eigenen Stapelpunkt."),(f"{len(stiffeners)} moulded ribs on each long face.",f"{len(stiffeners)} angeformte Rippen je Längsseite."),("Fine injection moulding texture is omitted.","Feine Spritzgussstruktur entfällt."))
    f.write(ch,ch,{"en":"Five open-handled stackable warehouse crates.","de":"Fünf stapelbare Lagerkisten mit Grifföffnungen."} if s==50 else None)

if __name__=="__main__":
    stack(50,[-.214,-.106,0,.106,.214],[-.190,-.095,0,.095,.190],True)
    stack(100,[-.185,0,.185],[-.148,0,.148],True)
    stack(200,[-.160,.160],[0],False)
    stack(500,[],[],False)
