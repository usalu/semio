"""🪚 Stickered layers of reclaimed pine flooring, a transferable top course and adjacent trial-floor sleepers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-65-study"
def flooring(s,layers,boardCount,stickX,nailX,ends):
    f=Fig("reclaimed-floorboard-stack","🧱️components/reclaimed-floorboard-stack",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,x in enumerate([.125,.875,1.625,2.375,3.125,3.875]):
        box("timber-bearer-"+str(i),"bearers",x-.050,x+.050,0,.100,-1.15,-.15,"mustard-flat","softwood-weathered",1.04)
    for i,x in enumerate([.060,.707,1.353,2.000,2.647,3.293,3.940]):
        box("trial-joist-"+str(i),"sleepers",x-.040,x+.040,0,.080,.15,1.15,"mustard-flat","softwood-new",1.04)
    for k,(y,h) in enumerate(layers):
        upper=k==len(layers)-1
        b="strip" if upper else "stack"
        for j in range(boardCount):
            lo=-1.065+j*.830/boardCount
            hi=-1.065+(j+1)*.830/boardCount-.002
            e=ends[(k+j)%len(ends)]
            f.slab("pine-floorboard-"+str(k)+"-"+str(j),b,[(-e,y),(4+e,y),(4+e,y+h-.004),(3.998+e,y+h),(-e+.003,y+h),(-e,y+h-.003)],lo,hi,"mustard-flat" if (k+j)%4 else "burnt-orange-flat","pine-weathered" if (k+j)%4==0 else "pine-floorboard",1.10+.001*k)
        if not upper:
            for j,x in enumerate(stickX):box("stacking-sticker-"+str(k)+"-"+str(j),"stack",x-.024,x+.024,y+h,layers[k+1][0],-1.075,-.225,"cream","softwood-new",1.09)
    for j,x in enumerate(nailX):
        for k,z in enumerate([-.910,-.495]):f.orb("nail-hole-"+str(j)+str(k),"strip",(x,1.116,z),(.004,.0009,.004),"brown-black","pine-weathered",1.22)
    for i,(x,w,col,mat) in enumerate([(.500,.0095,"teal-flat","pet-strap"),(3.500,.0095,"teal-flat","pet-strap"),(1.250,.016,"burnt-orange-flat","round-sling"),(2.750,.016,"burnt-orange-flat","round-sling")]):
        for j,z in enumerate([-1.073,-.229]):box("band-leg-"+str(i)+str(j),"stack",x-w,x+w,.083,1.088,z-.003,z+.003,col,mat,1.18)
        box("band-under-"+str(i),"stack",x-w,x+w,.081,.099,-1.077,-.225,col,mat,1.17)
        box("band-crown-"+str(i),"pack-top",x-w,x+w,1.116,1.120 if i<2 else 1.148,-1.078,-.223,col,mat,1.23)
    for tag,a,b in [("a1",.834,1.266),("a2",.173,.866),("b1",2.734,3.166),("b2",3.134,3.827)]:
        f.path("roundsling-"+tag,"leg-"+tag,[(a,1.1328,-.650,.016),(b,1.1328,-.650,.016)],"burnt-orange-flat","round-sling",1.24)
    ch=decisions(("Salvaged floorboards in a stickered pack beside unused sleepers.","Geborgene Dielen im Stapel neben unbenutzten Lagerhölzern."),("The top flooring course travels separately from the strapped pile and the four sling legs.","Die oberste Dielenlage bewegt sich getrennt vom umreiften Stapel und den vier Schlingensträngen."),(f"{len(layers)} drawn layer groups.",f"{len(layers)} gezeichnete Lagengruppen."),("Individual wood fibres are omitted.","Einzelne Holzfasern entfallen."))
    f.write(ch,ch,{"en":"Stack of reclaimed pine floorboards.","de":"Stapel wiedergewonnener Kieferndielen."} if s==50 else None)
if __name__=="__main__":
    flooring(50,[(.100+i*.052,.028) for i in range(20)],6,[.125,.875,1.625,2.375,3.125,3.875],[.213,.876,1.533,2.196,2.871,3.539],[.015,.009,.022,.004,.024,.016])
    flooring(100,[(.100+i*.104,.079) for i in range(9)]+[(1.036,.028),(1.088,.028)],5,[.125,1.062,2.000,2.938,3.875],[.216,1.535,2.870],[.016,.009,.023,.005])
    flooring(200,[(.100,.126),(.256,.126),(.412,.126),(.568,.126),(.724,.126),(.880,.126),(1.088,.028)],4,[.125,1.36,2.64,3.875],[.222,2.864],[.018,.007,.024])
    flooring(500,[(.100,.213),(.360,.211),(.620,.214),(.880,.164),(1.088,.028)],3,[.125,2.00,3.875],[],[.020,.009,.024])
