"""🪑 Two pairs of interlocked bentwood café chairs with woven cane seats."""
from math import cos,sin,pi,sqrt
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-36-study"

def bistro(s,canes,inner,patch):
    f=Fig("used-bentwood-dining-chairs","🛋️furniture/used-bentwood-dining-chairs",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    wood="bentwood-beech"
    f.slab("moving-blanket","blanket",[(-.450,.003),(-.443,0),(.443,0),(.450,.004),(.450,.013),(.443,.016),(-.443,.016),(-.450,.013)],-.500,.500,"teal-flat","moving-blanket",1.77)
    for tag,zc,flip in [("a",.270,1),("b",.270,-1),("c",-.270,1),("d",-.270,-1)]:
        def point(x,y,z,r):
            return (flip*x,y if flip==1 else .952-y,zc+z,r)
        seat="seat-"+tag;back="back-"+tag
        for j,sign in enumerate([-1,1]):
            f.path(f"back-leg-{tag}-{j}","rear-legs-"+tag,[point(-.211,.018,sign*.166,.013),point(-.203,.151,sign*.158,.014),point(-.184,.355,sign*.141,.016),point(-.178,.457,sign*.136,.017)],"burnt-orange-flat",wood,2.14,slender=True)
            f.path(f"front-leg-{tag}-{j}","front-legs-"+tag,[point(.191,.018,sign*.157,.013),point(.166,.174,sign*.149,.014),point(.149,.334,sign*.139,.016),point(.137,.453,sign*.132,.018)],"burnt-orange-flat",wood,2.15,slender=True)
        for k in range(8):
            rail=[];rim=[]
            for j in range(5):
                t=pi*(k+j/4)/4
                rail.append(point(-.021+.221*cos(t),.216,.220*sin(t),.012))
                rim.append(point(.200*cos(t),.455,.200*sin(t),.013))
            f.path(f"low-hoop-{tag}-{k}","leg-ring-"+tag,rail,"burnt-orange-flat",wood,2.19,slender=True)
            f.path(f"seat-hoop-{tag}-{k}",seat,rim,"mustard-flat",wood,2.31,slender=True)
        f.stack("cane-seat-"+tag,seat,sorted([(point(0,y,0,0)[1],0,.187,.187,2) for y in [.467,.473]]),"mustard-flat","rattan-cane",2.32,zc=zc)
        for j,off in enumerate(canes):
            reach=sqrt(.179**2-off**2)
            for k,stations in enumerate([[point(-reach,.473,off,.0018),point(reach,.473,off,.0018)],[point(off,.473,-reach,.0018),point(off,.473,reach,.0018)]]):
                f.path(f"cane-weave-{tag}-{j}-{k}",seat,stations,"cream","rattan-cane",2.35,slender=True)
        f.path("bentwood-bow-"+tag,back,[point(-.177,.446,-.132,.014),point(-.205,.563,-.131,.013),point(-.250,.735,-.125,.013),point(-.288,.821,-.093,.013),point(-.300,.846,-.048,.012),point(-.302,.851,0,.012),point(-.300,.846,.048,.012),point(-.288,.821,.093,.013),point(-.250,.735,.125,.013),point(-.205,.563,.131,.013),point(-.177,.446,.132,.014)],"burnt-orange-flat",wood,2.40,slender=True)
        if inner:
            f.path("back-loop-"+tag,back,[point(-.181,.472,-.084,.009),point(-.204,.566,-.090,.010),point(-.232,.654,-.065,.009),point(-.245,.680,-.035,.010),point(-.246,.685,0,.010),point(-.245,.680,.035,.010),point(-.232,.654,.065,.009),point(-.204,.566,.090,.010),point(-.181,.472,.084,.009)],"mustard-flat",wood,2.44,slender=True)
        if tag=="b" and patch:f.orb("glue-repair","front-legs-b",(-.141,.522,.410),(.018,.012,.017),"cream",wood,2.48,steps=8)
    ch=decisions(("Four bentwood café chairs stacked in interlocking upright and inverted pairs.","Vier Bugholzstühle, paarweise aufrecht und umgekehrt ineinandergestellt."),("Rounded cane seats, continuously bent backs and low stretchers remain identifiable.","Runde Geflechtsitze, durchgehend gebogene Rücken und tiefe Fußringe bleiben erkennbar."),(f"{len(canes)} weave lines in each direction per seat.",f"{len(canes)} Flechtlinien je Richtung und Sitz."),("Individual cane fibres are omitted.","Einzelne Geflechtfasern entfallen."))
    f.write(ch,ch,{"en":"Stacked beech café chairs with woven seats.","de":"Gestapelte Buchenstühle mit Geflechtsitzen."} if s==50 else None)

if __name__=="__main__":
    bistro(50,[-.144,-.108,-.072,-.036,0,.036,.072,.108,.144],True,True)
    bistro(100,[-.132,-.088,-.044,0,.044,.088,.132],True,True)
    bistro(200,[-.104,-.052,0,.052,.104],True,False)
    bistro(500,[],True,False)
