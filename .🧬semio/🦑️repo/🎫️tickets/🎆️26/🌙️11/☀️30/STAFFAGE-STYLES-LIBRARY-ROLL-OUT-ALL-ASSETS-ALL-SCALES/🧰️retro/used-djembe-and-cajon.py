"""🪘 Rope-tuned goblet drum beside a scuffed birch snare cajón."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-46-study"
def duo(s,ropes,screws,snare):
    f=Fig("used-djembe-and-cajon","🪑️objects/used-djembe-and-cajon",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def box(tag,x0,x1,y0,y1,z0,z1,c,m,order):
        f.board(tag,"cajon",[(y0,z0),(y1,z0),(y1,z1),(y0,z1)],-x1,-x0,c,m,order)
    box("top",-.150,.147,.468,.48,-.15,.15,"mustard-flat","birch-ply",1.17)
    box("sole",-.15,.147,0,.012,-.15,.15,"burnt-orange-flat","birch-ply",1.02)
    for i,z in enumerate([-.144,.144]):
        box("side-"+str(i),-.15,.147,.012,.468,z-.006,z+.006,"burnt-orange-flat","birch-ply",1.12)
    box("back",-.15,-.141,.012,.468,-.138,.138,"mustard-flat","birch-ply",1.10)
    f.orb("sound-port","cajon",(-.151,.321,0),(.002,.050,.050),"brown-black","birch-ply",1.11)
    box("tapa",.147,.150,0,.48,-.15,.15,"mustard-flat","birch-tapa",1.21)
    box("snare-rail",.130,.145,.430,.447,-.138,.138,"teal-flat","beech",1.14)
    for i in range(snare):
        z=-.083+i*.166/max(snare-1,1)
        f.path("snare-strand-"+str(i),"cajon",[(.140,.430,z,.001),(.145,.271,z+.004,.001)],"cream","snare-steel",1.16)
    for i,(y,z) in enumerate(screws):
        f.orb("tapa-fastener-"+str(i),"cajon",(.151,y,z),(.001,.0035,.0035),"brown-black","snare-steel",1.23)
    f.turned("lenke-shell","djembe",[(0,.079),(0,.111),(.019,.113),(.043,.106),(.155,.081),(.225,.072),(.258,.071),(.312,.103),(.381,.135),(.467,.153),(.558,.158),(.594,.156),(.597,.141),(.567,.139),(.498,.140),(.397,.123),(.318,.086),(.260,.056),(.209,.057)],"burnt-orange-flat","lenke",1.30)
    f.turned("goatskin-head","djembe-head",[(-.012,0),(-.012,.151),(-.004,.157),(.001,.141),(.001,0)],"cream","goatskin",1.41)
    for i,(y,r) in enumerate([(.302,.102),(.563,.166),(.584,.168)]):
        f.turned("rope-ring-"+str(i),"djembe",[(y,r-.006),(y,r),(y+.008,r+.003),(y+.012,r-.004)],"teal-flat","ring-rope",1.39)
    for i in range(ropes):
        a,b=i*math.tau/ropes,(i+.5)*math.tau/ropes
        def at(t,y,r):return (.4411+r*math.cos(t),y,r*math.sin(t),.0035)
        f.path("lace-down-"+str(i),"djembe",[at(a,.572,.168),at((a+b)/2,.456,.152),at(b,.309,.105)],"teal-flat","polyester-rope",1.40)
        f.path("lace-up-"+str(i),"djembe",[at(b,.309,.105),at((b+(i+1)*math.tau/ropes)/2,.453,.151),at((i+1)*math.tau/ropes,.573,.168)],"teal-flat","polyester-rope",1.40)
    ch=decisions(("Rope-laced goblet drum beside a birch cajón.","Seilgespannte Kelchtrommel neben einem Birken-Cajón."),("The cream goatskin head and teal zigzag lacing distinguish the djembe from its box-shaped companion.","Cremefarbenes Ziegenfell und petrolfarbene Zickzackverspannung unterscheiden die Djembe vom kastenförmigen Begleiter."),(f"{ropes} rope pairs around the bowl.",f"{ropes} Seilpaare um den Kessel."),("Fine wood grain is omitted.","Feine Holzmaserung entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Used djembe and cajón percussion pair.","de":"Gebrauchte Djembe und Cajón."} if s==50 else None)
if __name__=="__main__":
    duo(50,22,[(y,z) for y in [.023,.166,.326,.455] for z in [-.135,.135]],8)
    duo(100,16,[(y,z) for y in [.023,.238,.455] for z in [-.135,.135]],5)
    duo(200,10,[(y,z) for y in [.023,.455] for z in [-.135,.135]],3)
    duo(500,7,[],2)
