"""🧰 Three-upright cantilever rack with a strapped DN50 bundle and a graded row of threaded pipe."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-73-study"
def rack(s,facets,threads,stops):
    f=Fig("used-steel-pipe-rack","🧱️components/used-steel-pipe-rack",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,z in enumerate([-2.10,0,2.10]):
        box("base-"+str(j),"rack",-.12,1.10,0,.16,z-.041,z+.041,"burnt-orange-flat","rack-steel",1.01)
        box("upright-"+str(j),"rack",0,.16,.16,1.61,z-.041,z+.041,"teal-flat","rack-steel",1.03)
        for k,y in enumerate([.45,1.15]):
            f.slab("arm-"+str(j)+str(k),"rack",[(.16,y),(.97,y+.034),(.97,y+.1),(.16,y+.1)],z-.0275,z+.0275,"teal-flat","rack-steel",1.05)
            if stops:box("retaining-stop-"+str(j)+str(k),"rack",.96,.97,y+.10,y+.16,z-.0275,z+.0275,"mustard-flat","rack-steel",1.06)
    for j,y in enumerate([.30,1.35]):box("transverse-tie-"+str(j),"rack",-.050,0,y,y+.05,-2.14,2.14,"burnt-orange-flat","rack-steel",1.02)
    def tube(tag,b,x,y,r,c,l):
        o=f.basis(b)[1];z0,z1=-3,3
        ring=[(x-o[0]+r*math.cos(2*math.pi*j/facets),y-o[1]+r*math.sin(2*math.pi*j/facets)) for j in range(facets)]
        ri=r*.79
        inner=[(x-o[0]+ri*math.cos(2*math.pi*j/facets),y-o[1]+ri*math.sin(2*math.pi*j/facets)) for j in range(facets)]
        for j in range(facets):
            k=(j+1)%facets
            points=[ring[j],ring[k],inner[k],inner[j]]
            f.slab(tag+"-sector-"+str(j),b,points,z0,z1,c,"black-steel",l,world=False)
    for j in range(4):tube("bundle-bottom-"+str(j),"bundle",.23015+j*.0603,.58015,.03015,"burnt-orange-flat",1.11)
    for j in range(3):tube("bundle-top-"+str(j),"bundle",.2603+j*.0603,.63237,.03015,"burnt-orange-flat",1.12)
    start=.2
    for idx,(r,n) in enumerate([(.02415,3),(.0212,3),(.01685,4)]):
        for j in range(n):
            x=start+r
            tube("upper-tube-"+str(idx)+str(j),"stock",x,1.25+r,r,"teal-flat" if idx==0 else "burnt-orange-flat",1.13)
            start+=2*r
    for j,z in enumerate([-1.55,1.55]):
        for k,(x,u,y,v) in enumerate([(.200,.442,.549,.552),(.230,.412,.660,.663),(.199,.202,.55,.609),(.439,.442,.55,.609)]):box("bundle-strap-"+str(j)+str(k),"bundle",x,u,y,v,z-.010,z+.010,"mustard-flat","strap-steel",1.17)
    f.path("socket","bundle",[(.2905,.580,2.975,.037),(.2905,.580,3.025,.037)],"mustard-flat","malleable-iron",1.17)
    f.path("elbow","stock",[(.555,1.267,2.965,.021),(.555,1.267,3.011,.021),(.555,1.294,3.017,.021)],"mustard-flat","malleable-iron",1.18)
    for j,z in enumerate(threads):f.path("thread-ring-"+str(j),"stock",[(.224,1.274,z,.025),(.224,1.274,z+.008,.025)],"mustard-flat","black-steel",1.15)
    ch=decisions(("Seven DN50 pipes nest on the lower cantilevers, with loose graduated stock on the upper arms.","Sieben DN50-Rohre liegen gebündelt auf den unteren Kragarmen, darüber abgestufte lose Rohrware."),("Open pipe ends and two narrow straps distinguish the lifting bundle from the upper stock.","Offene Rohrenden und zwei schmale Bänder unterscheiden das Hubpaket vom oberen Vorrat."),(f"{facets} facets per pipe wall.",f"{facets} Facetten je Rohrwand."),("Fine thread spirals are omitted.","Feine Gewindespiralen entfallen."))
    f.write(ch,ch,{"en":"Used steel pipes in a cantilever rack.","de":"Gebrauchte Stahlrohre im Kragarmregal."} if s==50 else None)
if __name__=="__main__":
    rack(50,12,[2.90,2.92,2.94,2.96,2.98],True)
    rack(100,10,[2.91,2.94,2.97],True)
    rack(200,8,[2.94],True)
    rack(500,6,[],False)
