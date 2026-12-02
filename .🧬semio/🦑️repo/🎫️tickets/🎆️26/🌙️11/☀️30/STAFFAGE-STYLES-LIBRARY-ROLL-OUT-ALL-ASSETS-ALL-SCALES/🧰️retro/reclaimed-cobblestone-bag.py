"""🪨 Open woven bulk bag of reclaimed granite setts with four lifting loops and eight paving patches."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-65-study"
def bag(s,nx,nz,stoneCuts,loops,deck):
    f=Fig("reclaimed-cobblestone-bag","🧱️components/reclaimed-cobblestone-bag",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,z in enumerate([-.350,0,.350]):
        box("runner-"+str(i),"pallet",0,1.20,0,.022,z-.050,z+.050,"burnt-orange-flat","pallet-softwood",1.01)
        for k,x in enumerate([.070,.600,1.130]):box("block-"+str(i)+str(k),"pallet",x-.070,x+.070,.022,.122,z-.049,z+.049,"mustard-flat","pallet-softwood",1.02)
    for i,(l,r) in enumerate(deck):box("deck-"+str(i),"pallet",0,1.20,.122,.144,l,r,"mustard-flat","pallet-softwood",1.04)
    box("woven-base","bag",.125,1.075,.144,.146,-.475,.475,"cream","pp-fabric",1.07)
    for i,z in enumerate([-.495,.490]):
        f.slab("fabric-side-"+str(i),"bag",[(.126,.144),(1.074,.144),(1.095,.346),(1.087,.740),(1.075,1.044),(.955,1.035),(.788,1.001),(.603,.989),(.418,1.005),(.250,1.036),(.126,1.044),(.105,.343)],z,z+.005,"cream","pp-fabric",1.19)
    for i,x in enumerate([.107,1.087]):
        box("fabric-end-"+str(i),"bag",x,x+.006,.148,1.031,-.488,.488,"mustard-flat","pp-fabric",1.18)
    for tag,x,z in [("front-right",.900,-.4825),("back-right",.300,-.4825),("front-left",.900,.4825),("back-left",.300,.4825)]:
        prof=[(x+u,y) for u,y in loops]
        f.slab("webbing-"+tag,"loop-"+tag,prof,z-.0015,z+.0015,"burnt-orange-flat","pp-webbing",1.22)
    for layer,b in enumerate(["patch-r1","patch-r2","patch-r3","patch-r4","patch-l1","patch-l2","patch-l3","patch-l4"]):
        y=.1444+.100*layer
        width=.875/nx
        depth=.830/nz
        for row in range(nz):
            for col in range(nx):
                x=.600-.4375+(col+.5)*width+.010*((row%3)-1)
                z=-.415+(row+.5)*depth+.004*((col%3)-1)
                cut=stoneCuts[(layer+row+col)%len(stoneCuts)]
                f.stack("sett-"+str(layer)+"-"+str(row)+"-"+str(col),b,[(y,x,width*.45,depth*.43,5),(y+.024,x-.002,width*.49,depth*.48,5),(y+.087,x+.001,width*.48,depth*.47,5),(y+.100,x+cut,width*.39,depth*.40,5)],"teal-flat" if (col+row+layer)%4 else "brown-black","granite",1.10+.001*layer,zc=z)
    for sh in f.views["plan"]:
        if sh["id"].startswith("sett-"):sh["z"]+=.15
    ch=decisions(("Used granite setts in a woven lifting bag on a Euro pallet.","Gebrauchte Granitpflastersteine im Hebesack auf Europalette."),("Four stitched loops rise above the uneven bag edge; the stones remain on their eight paving-patch carriers.","Vier angenähte Schlaufen überragen den unebenen Sackrand. Die Steine bleiben auf ihren acht Pflasterfeldträgern."),(f"{nx*nz} stone groups per layer.",f"{nx*nz} Steingruppen je Lage."),("Individual granite crystals are omitted.","Einzelne Granitkristalle entfallen."))
    f.write(ch,ch,{"en":"Reclaimed granite setts in a lifting bag.","de":"Wiedergewonnenes Granitpflaster im Hebesack."} if s==50 else None)
if __name__=="__main__":
    bag(50,6,8,[.001,-.004,.003,-.002,.005,-.001], [(-.150,.924),(-.143,1.200),(-.117,1.277),(-.071,1.315),(0,1.324),(.072,1.313),(.121,1.278),(.146,1.194),(.150,.924),(.116,.924),(.112,1.187),(.093,1.253),(.056,1.281),(0,1.289),(-.056,1.282),(-.093,1.251),(-.112,1.186),(-.116,.924)],[(-.400,-.255),(-.205,-.105),(-.072,.072),(.105,.205),(.255,.400)])
    bag(100,5,6,[.003,-.002,.005,-.001],[(-.150,.924),(-.142,1.200),(-.111,1.286),(-.053,1.320),(.045,1.324),(.117,1.284),(.144,1.194),(.150,.924),(.116,.924),(.109,1.191),(.089,1.254),(.032,1.287),(-.043,1.285),(-.088,1.249),(-.110,1.187),(-.116,.924)],[(-.400,-.253),(-.202,-.103),(-.072,.072),(.103,.202),(.253,.400)])
    bag(200,4,4,[.003,-.003,.005],[(-.150,.924),(-.141,1.202),(-.091,1.304),(0,1.324),(.091,1.304),(.141,1.202),(.150,.924),(.113,.924),(.105,1.192),(.068,1.268),(0,1.287),(-.068,1.268),(-.105,1.192),(-.113,.924)],[(-.400,-.225),(-.143,-.016),(.040,.180),(.245,.400)])
    bag(500,3,3,[.004,-.003],[(-.150,.924),(-.139,1.212),(-.087,1.309),(0,1.324),(.087,1.309),(.139,1.212),(.150,.924),(.110,.924),(.099,1.201),(.060,1.273),(0,1.286),(-.060,1.273),(-.099,1.201),(-.110,.924)],[(-.400,-.190),(-.105,.105),(.190,.400)])
