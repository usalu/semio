"""🌡 Open floor convector trough showing copper tubes, fin pack and rolled aluminium grille."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-73-study"
def trench(s,fins,slats,spalls):
    f=Fig("used-trench-convector","🧱️components/used-trench-convector",s,pen={50:.0036,100:.0031,200:.0025,500:.0018}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([.11,1.81]):box("bearer-"+str(j),"bearers",x,x+.08,0,.08,-.17,.45,"mustard-flat","softwood",1.01)
    box("trough-floor","convector",.01,1.99,.08,.084,-.12,.12,"teal-flat","coated-steel",1.06)
    for j,z in enumerate([-.12,.116]):box("sidewall-"+str(j),"convector",.01,1.99,.084,.188,z,z+.004,"teal-flat","coated-steel",1.13)
    for j,x in enumerate([.01,1.986]):box("endwall-"+str(j),"convector",x,x+.004,.084,.188,-.118,.118,"teal-flat","coated-steel",1.13)
    for j,z in enumerate([-.13,.118]):box("frame-edge-"+str(j),"convector",0,2,.188,.19,z,z+.012,"mustard-flat","anodised-aluminium",1.16)
    for j,x in enumerate([0,1.988]):box("frame-end-"+str(j),"convector",x,x+.012,.188,.19,-.118,.118,"mustard-flat","anodised-aluminium",1.16)
    for j,z in enumerate([-.075,-.005]):f.run("tube-"+str(j),"convector",[(.085,.13,.0075,.0075,2),(1.935,.13,.0075,.0075,2)],"burnt-orange-flat","copper",1.10,zc=z)
    for j in range(fins):
        x=.103+j*1.790/max(1,fins-1)
        box("fin-"+str(j),"convector",x,x+min(.005,.8/fins),.1,.16,-.11,.03,"cream","aluminium-fins",1.11)
    for j,z in enumerate([-.075,-.005]):f.run("connection-cap-"+str(j),"convector",[(1.935,.13,.011,.011,4),(1.958,.13,.011,.011,4)],"mustard-flat","brass",1.12,zc=z)
    for j,t in enumerate(spalls):f.slab("screed-"+str(j),"convector",[(t,.08),(t+.19,.08),(t+.17,.101),(t+.107,.113),(t+.016,.098)],-.122,-.119,"cream","cement-screed",1.14)
    for j in range(slats):
        a=j*2*math.pi/slats
        x=1.85+.108*math.cos(a);y=.198+.108*math.sin(a)
        f.path("rolled-slat-"+str(j),"grille",[(x,y,.16,.010),(x,y,.41,.010)],"mustard-flat" if j%5==0 else "teal-flat","anodised-aluminium",1.18,n=5)
    for j,z in enumerate([.18,.39]):
        f.path("grille-hub-"+str(j),"grille",[(1.85,.198,z-.008,.105),(1.85,.198,z+.008,.105)],"burnt-orange-flat","polypropylene",1.17)
    for shape in f.views["plan"]:
        if shape["id"].startswith("sidewall-"):shape["z"]=1.09
    ch=decisions(("Open trench convector exposes a copper-aluminium heating element inside the shallow black trough.","Der offene Unterflurkonvektor zeigt einen Kupfer-Aluminium-Wärmetauscher in der flachen dunklen Wanne."),("The pulled aluminium grille sits rolled beside the capped end.","Der herausgenommene Aluminiumrost liegt gerollt neben der verschlossenen Anschlussseite."),(f"{fins} drawn fins and {slats} grille slats.",f"{fins} gezeichnete Lamellen und {slats} Roststäbe."),("Dust particles are omitted.","Staubpartikel entfallen."))
    f.write(ch,ch,{"en":"Used trench convector with rolled grille.","de":"Gebrauchter Unterflurkonvektor mit Rollrost."} if s==50 else None)
if __name__=="__main__":
    trench(50,103,30,[.32,.82,1.42])
    trench(100,65,22,[.32,1.41])
    trench(200,37,16,[.51])
    trench(500,18,12,[])
