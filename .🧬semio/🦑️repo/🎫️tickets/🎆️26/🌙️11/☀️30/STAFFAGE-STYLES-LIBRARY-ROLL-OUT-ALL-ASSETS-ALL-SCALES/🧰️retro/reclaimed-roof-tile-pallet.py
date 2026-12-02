"""🏠 Two tiers of twelve strapped beavertail bundles with separable roof courses."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-67-study"
def tiles(s,toe,step,nibs,mark):
    f=Fig("reclaimed-roof-tile-pallet","🧱️components/reclaimed-roof-tile-pallet",s,pen={50:.0025,100:.0022,200:.0017,500:.0013}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,x in enumerate([0,.35,.70]):
        box("runner-"+str(i),"pallet",x,x+.1,0,.022,-.6,.6,"burnt-orange-flat","pallet-timber",1.01)
        for j,z in enumerate([-.6,-.0725,.455]):box("foot-"+str(i)+str(j),"pallet",x,x+.1,.022,.1,z,z+.145,"mustard-flat","pallet-timber",1.02)
    for j,z in enumerate([-.6,-.0725,.455]):box("crossrail-"+str(j),"pallet",0,.8,.100,.122,z,z+.145,"burnt-orange-flat","pallet-timber",1.03)
    for j,(x,u) in enumerate([(0,.145),(.186,.286),(.3275,.4725),(.514,.614),(.655,.8)]):box("deck-"+str(j),"pallet",x,u,.122,.144,-.6,.6,"mustard-flat","pallet-timber",1.04)
    for j,x in enumerate([.0325,.175,.4325,.575,.3175,.7175]):
        b="eaves-batten" if j==5 else "batten-"+str(j)
        box(b,b,x,x+.05,.299,.329,-.6,.6,"mustard-flat","batten-timber",1.22)
    moving={}
    for c in range(5):
        for j in range(3):
            b="tile-c"+str(c)+"-"+str(j)
            tier=1 if c==4 else 2
            row=1 if c in [2,3] else 0
            z=([-.312,-.156,0] if c%2==0 else [-.234,-.078,.078])[j]
            moving[tier,row,round(z,3)]=b
    for tier,y in [(1,.144),(2,.329)]:
        for row,x in [(0,.0125),(1,.4125)]:
            for bay,z0 in enumerate([-.546,-.182,.182]):
                pack=f"bundle-t{tier}-r{row}-b{bay}"
                k=0
                while k<14:
                    z=z0+k*.026
                    b=moving.get((tier,row,round(z,3)),pack)
                    span=1
                    while b==pack and span<step and k+span<14 and (tier,row,round(z+span*.026,3)) not in moving:span+=1
                    end=z+(span-1)*.026+.014
                    reverse=(k%2==1) if b==pack else int(b[6])%2==0
                    def outline(points):
                        return [(x+(.375-a if reverse else a),y+h) for a,h in points]
                    profile=[(0,0),(.315,0),*toe,(.315,.155),(0,.155)]
                    tag=f"{pack}-{k}"
                    level=1.09+tier*.08
                    f.slab(tag,b,outline(profile),z,end,"burnt-orange-flat" if k%4 else "mustard-flat","clay-lapped",level)
                    if mark and (s==50 or b!=pack or k%3==0):
                        f.slab(tag+"-tail",b,outline([(.283,.004),(.315,.004),*[(a-.001,h) for a,h in toe],(.315,.151),(.283,.151)]),end,end+.0005,"burnt-orange-flat" if k%4==0 else "mustard-flat","clay-weathered",level+.005)
                    if nibs or b!=pack:box(tag+"-nib",b,x+(.353 if reverse else 0),x+(.375 if reverse else .022),y+.0675,y+.0875,end,end+.012,"burnt-orange-flat","clay-lapped",level+.009)
                    k+=span
                for j,h in enumerate([.022,.117]):
                    for t,z in enumerate([z0-.001,z0+.352]):
                        box(pack+f"-band-{j}-{t}",pack,x-.001,x+.376,y+h,y+h+.016,z,z+.001,"teal-flat","pet-strap",1.19+tier*.08)
                    for t,u in enumerate([x-.001,x+.375]):
                        box(pack+f"-return-{j}-{t}",pack,u,u+.001,y+h,y+h+.016,z0,z0+.353,"teal-flat","pet-strap",1.19+tier*.08)
    ch=decisions(("Twelve bundles of clay beavertails stand on edge in two tiers.","Zwölf Biberziegelpakete stehen hochkant in zwei Lagen."),("Fifteen tiles and six battens relay into five double-lapped courses.","Fünfzehn Ziegel und sechs Latten bilden fünf doppelt gedeckte Reihen."),(f"Stationary tiles grouped in runs of up to {step}.",f"Ruhende Ziegel in Gruppen bis {step}."),("Surface pits are omitted.","Oberflächenporen entfallen."))
    f.write(ch,ch,{"en":"Reclaimed clay roof tile pallet.","de":"Palette mit geborgenen Biberziegeln."} if s==50 else None)
if __name__=="__main__":
    tiles(50,[(.348,.015),(.369,.041),(.375,.078),(.369,.114),(.348,.14)],1,True,True)
    tiles(100,[(.352,.018),(.375,.077),(.352,.137)],2,True,True)
    tiles(200,[(.356,.022),(.374,.078),(.356,.133)],3,False,True)
    tiles(500,[(.369,.034),(.369,.121)],6,False,False)
