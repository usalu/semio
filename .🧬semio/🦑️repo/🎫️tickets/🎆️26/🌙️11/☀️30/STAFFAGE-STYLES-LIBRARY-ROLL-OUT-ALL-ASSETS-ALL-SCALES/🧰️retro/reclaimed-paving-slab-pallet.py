"""🧱 Two strapped packs of worn concrete pavement flags with six independently relayable slabs."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-67-study"
def pavers(s,chips,stains,edge,deck):
    f=Fig("reclaimed-paving-slab-pallet","🧱️components/reclaimed-paving-slab-pallet",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,z in enumerate([-.350,0,.350]):
        box("runner-"+str(i),"pallet",0,1.20,0,.022,z-.050,z+.050,"burnt-orange-flat","pallet-timber",1.01)
        for j,x in enumerate([.070,.600,1.130]):box("block-"+str(i)+str(j),"pallet",x-.070,x+.070,.022,.100,z-.050,z+.050,"mustard-flat","pallet-timber",1.02)
    for i,x in enumerate([.070,.600,1.130]):box("crossboard-"+str(i),"pallet",x-.070,x+.070,.100,.122,-.400,.400,"burnt-orange-flat","pallet-timber",1.03)
    for i,(l,r) in enumerate(deck):box("deck-"+str(i),"pallet",0,1.2,.122,.144,l,r,"mustard-flat","pallet-timber",1.04)
    for tag,a in [("rear",.025),("front",.625)]:
        for i in range(11):
            x=a+i*.050
            if tag=="rear" and i<3:b="slab-r"+str(i+1)
            elif tag=="front" and i>=8:b="slab-f"+str(i-7)
            else:b="pack-"+tag
            chip=chips[i%len(chips)]
            f.run(tag+"-paver-"+str(i),b,[(x,.394,.249-edge,.249-edge,18),(x+edge,.394,.250,.250,18),(x+.046,.394,.250,.250,18),(x+.049,.394-chip*.5,.249-chip*.5,.249,18)],"teal-flat" if i%4==0 else "cream","concrete-slab",1.14+i*.0002)
            if i in stains:f.run(tag+"-moss-"+str(i),b,[(x+.049,.516,.039,.083,4),(x+.050,.516,.038,.080,4)],"teal-flat","concrete-slab",1.17,zc=.094)
        x1=a+.550
        for j,z in enumerate([-.251,.250]):box("side-strap-"+tag+str(j),"band-"+tag,a-.001,x1+.001,.444,.460,z,z+.001,"burnt-orange-flat","pet-strap",1.20)
        for j,x in enumerate([a-.001,x1]):box("end-strap-"+tag+str(j),"band-"+tag,x,x+.001,.444,.460,-.251,.251,"burnt-orange-flat","pet-strap",1.20)
    ch=decisions(("Twenty-two reclaimed paving flags stored upright in two packs.","Zweiundzwanzig wiedergewonnene Gehwegplatten, hochkant in zwei Paketen gelagert."),("Six individual flags can leave the strapped packs to become a two-by-three test pavement.","Sechs Einzelplatten lassen sich aus den umreiften Paketen als zwei mal drei Platten großes Probefeld verlegen."),(f"{len(stains)} weather marks per pack.",f"{len(stains)} Verwitterungsmarken je Paket."),("Individual aggregate grains are omitted.","Einzelne Zuschlagkörner entfallen."))
    f.write(ch,ch,{"en":"Pallet of reclaimed paving slabs.","de":"Palette wiedergewonnener Gehwegplatten."} if s==50 else None)
if __name__=="__main__":
    pavers(50,[.001,.008,.003,.012,.002,.006,.010],[0,3,7,10],.002,[(-.400,-.255),(-.203,-.103),(-.072,.072),(.103,.203),(.255,.400)])
    pavers(100,[.002,.008,.004,.012,.005],[0,5,10],.003,[(-.400,-.252),(-.201,-.101),(-.072,.072),(.101,.201),(.252,.400)])
    pavers(200,[.004,.012,.007],[0,10],.004,[(-.400,-.219),(-.147,-.008),(.037,.184),(.243,.400)])
    pavers(500,[.006,.013],[10],.005,[(-.400,-.179),(-.101,.101),(.179,.400)])
