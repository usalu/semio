"""🪜 Sixteen hardwood treads on a central rolled-steel inclined spine with paired open guardrails."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-70-study"
def stair(s,pickets,nosing,fins):
    f=Fig("stair-flight","🧱️components/stair-flight",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    b="stringer"
    def plate(tag,profile,z,w,c,m,l):f.slab(tag,b,profile,z,w,c,m,l)
    def box(tag,x,u,y,v,z,w,c,m,l):plate(tag,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("footplate",.09,.39,0,.015,-.13,.13,"burnt-orange-flat","steel",1.01)
    box("headplate",4.465,4.480,2.57,2.85,-.13,.13,"burnt-orange-flat","steel",1.03)
    plate("central-web",[(.113,.015),(.372,.015),(4.465,2.662),(4.465,2.832)],-.003,.003,"teal-flat","steel",1.05)
    plate("top-flange",[(.098,.015),(.115,.015),(4.465,2.831),(4.465,2.842)],-.08,.08,"teal-flat","steel",1.06)
    plate("bottom-flange",[(.360,.015),(.38,.015),(4.465,2.656),(4.465,2.672)],-.08,.08,"teal-flat","steel",1.06)
    for i in range(16):
        x=i*.28;y=(i+1)*.18125
        plate("tread-"+str(i),[(x-.030,y-.035),(x-.025,y-.040),(x+.28,y-.040),(x+.28,y),(x-.022,y),(x-.030,y-.006)],-.6,.6,"mustard-flat","timber",1.11+i*.003)
        box("carrier-"+str(i),x+.09,x+.244,y-.049,y-.04,-.18,.18,"burnt-orange-flat","steel",1.10+i*.003)
        if i in fins:plate("carrier-fin-"+str(i),[(x+.10,y-.048),(x+.244,y-.048),(x+.244,y-.12)],-.005,.005,"teal-flat","steel",1.095+i*.003)
        if nosing or i%2==0:box("nosing-"+str(i),x-.024,x-.006,y-.002,y+.0003,-.6,.6,"burnt-orange-flat","timber",1.114+i*.003)
    for h,z in enumerate([-.55,.55]):
        for j in range(6):
            x=.125+j*.84;y=.19+j*.54375
            f.path(f"post-{h}-{j}",b,[(x,y,z,.0212),(x,y+.98,z,.0212)],"teal-flat","steel",1.21)
        for j in range(5):
            for k,t in enumerate(pickets):
                x=.125+(j+t)*.84;y=.19+(j+t)*.54375
                f.path(f"baluster-{h}-{j}-{k}",b,[(x,y+.190,z,.006),(x,y+.98,z,.006)],"teal-flat","steel",1.20)
        f.path("toprail-"+str(h),b,[(.063,1.172,z,.0212),(4.386,3.966,z,.0212)],"mustard-flat","steel",1.23)
        f.path("lowrail-"+str(h),b,[(.125,.383,z,.011),(4.325,3.102,z,.011)],"teal-flat","steel",1.22)
    ch=decisions(("Sixteen timber treads rise on a central steel stringer, flanked by guardrails.","Sechzehn Holzstufen steigen auf einem stählernen Mittelholm zwischen zwei Geländern an."),("Open risers expose the welded tread saddles and the web of the spine.","Offene Setzstufen zeigen die angeschweißten Auflager und den Steg des Mittelholms."),(f"{len(pickets)} fine bars between adjacent posts.",f"{len(pickets)} Füllstäbe zwischen benachbarten Pfosten."),("Wood grain is omitted.","Die Holzmaserung entfällt."))
    f.write(ch,ch,{"en":"Straight timber and steel stair flight.","de":"Geradläufige Holz-Stahl-Treppe."} if s==50 else None)
if __name__=="__main__":
    stair(50,[.125,.25,.375,.5,.625,.75,.875],True,list(range(16)))
    stair(100,[.17,.34,.5,.66,.83],True,list(range(16)))
    stair(200,[.25,.5,.75],False,[0,3,6,9,12,15])
    stair(500,[.5],False,[0,7,15])
