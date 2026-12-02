"""🚜 Articulated wheel loader with deep scoop, Z-bar linkage and four oversize tyres."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-78-study"
def loader(s,n,vents,ribs):
    f=Fig("wheel-loader","🏗️machinery/wheel-loader",s,pen=.003)
    def plate(t,b,xy,z,w,c,m,l):f.slab(t,b,xy,z,w,c,m,l)
    def box(t,b,x,u,y,v,z,w,c,m,l):plate(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("rear-frame","rear-frame",-3.30,-.30,.62,1.42,-.46,.46,"teal-flat","paint-steel",1.01)
    f.turned("articulation-hinge","articulation",[(0,0),(0,.22),(.89,.22),(.89,0)],"burnt-orange-flat","cast-iron",1.05)
    plate("front-tower","front-frame",[(.10,.66),(1.98,.59),(2.30,.82),(2.12,1.19),(1.22,2.50),(.88,2.48),(.68,1.42),(.10,1.20)],-.44,.44,"mustard-flat","paint-steel",1.08)
    plate("engine-bonnet","rear-frame",[(-3.72,1.42),(-1.42,1.42),(-1.42,2.59),(-2.87,2.59),(-3.59,2.40),(-3.72,2.27)],-.72,.72,"mustard-flat","paint-steel",1.10)
    box("rear-ballast","rear-frame",-3.82,-3.29,1.14,1.52,-1.22,1.22,"burnt-orange-flat","cast-iron",1.12)
    box("radiator","rear-frame",-3.739,-3.718,1.55,2.25,-.58,.58,"teal-flat","cast-iron",1.11)
    for k,y in enumerate(vents):box("vent-"+str(k),"rear-frame",-3.43,-2.61,y,y+.048,-.731,-.72,"teal-flat","paint-steel",1.12)
    f.path("stack","rear-frame",[(-2.20,2.55,-.40,.065),(-2.2,3.21,-.40,.065),(-2.255,3.30,-.40,.06)],"teal-flat","exhaust-steel",1.14)
    for j,z in enumerate([-.84,.72]):
        plate("splashguard-"+str(j),"rear-frame",[(-2.7,1.30),(-2.30,1.69),(-1.95,1.85),(-.49,1.85),(-.30,1.66),(-.43,1.60),(-1.91,1.66),(-2.24,1.56)],-1.37 if j==0 else .72,-.72 if j==0 else 1.37,"mustard-flat","paint-steel",1.14)
    for b in ["wheel-f","wheel-r"]:
        for j,(z,w) in enumerate([(-1.37,-.77),(.77,1.37)]):
            f.wheel(b+"-tyre-"+str(j),b,.8075,.367,z,w,"teal-flat","rubber",1.19,n=n)
            f.wheel(b+"-rim-"+str(j),b,.372,0,z,w,"burnt-orange-flat","cast-iron",1.20,n=n)
            f.wheel(b+"-hub-"+str(j),b,.18,0,z-.01,w+.01,"mustard-flat","cast-iron",1.21,n=n)
    plate("operator-house","rear-frame",[(-1.40,1.85),(.24,1.85),(.24,3.29),(-1.35,3.29)],-.76,.76,"mustard-flat","paint-steel",1.22)
    for j,z in enumerate([-.77,.76]):
        plate("side-glass-"+str(j),"rear-frame",[(-1.27,2.18),(.095,2.08),(.10,3.18),(-1.23,3.18)],z,z+.01,"teal-flat","glass",1.23)
    box("windscreen","rear-frame",.24,.249,2.04,3.20,-.61,.61,"teal-flat","glass",1.24)
    box("canopy","rear-frame",-1.48,.36,3.30,3.45,-.84,.84,"burnt-orange-flat","paint-steel",1.25)
    for j,z in enumerate([-.58,.46]):
        f.slab("swept-lift-arm-"+str(j),"lift-arm",[(-.10,-.13),(.65,-.13),(1.62,.12),(2.70,-.14),(2.80,-.08),(2.80,.12),(1.62,.41),(.68,.16),(-.10,.15)],z,z+.12,"mustard-flat","paint-steel",1.27,world=False)
    for b,L,r in [("lift-cyl",1.3,.092),("lift-rod",.234,.053),("tilt-cyl",1.62,.105),("tilt-rod",1.025,.058),("tilt-lever",.80,.093),("tilt-link",.90,.073)]:
        f.limb(b+"-linkage",b,[(0,0,r,r,2),(L,0,r,r,2)],"cream" if "rod" in b else "burnt-orange-flat","chrome" if "rod" in b else "paint-steel",1.28)
    back=[(.58,.93),(.34,.80),(.20,.49),(.15,.06),(.19,-.13),(.31,-.30),(.46,-.39),(.62,-.42),(1.47,-.42)]
    f.slab("scoop-shell","bucket",back+[(1.47,-.383),(.63,-.383),(.48,-.35),(.34,-.26),(.234,-.107),(.197,.06),(.249,.48),(.38,.77),(.60,.89)],-1.45,1.45,"burnt-orange-flat","wear-steel",1.30,world=False)
    for j,z in enumerate([-1.475,1.44]):f.slab("bucket-cheek-"+str(j),"bucket",back+[(1.18,-.16),(.86,.43)],z,z+.035,"mustard-flat","wear-steel",1.31,world=False)
    f.slab("blade-edge","bucket",[(1.10,-.423),(1.47,-.423),(1.47,-.396),(1.10,-.369)],-1.475,1.475,"teal-flat","wear-steel",1.32,world=False)
    for j,z in enumerate(ribs):f.slab("back-rib-"+str(j),"bucket",[(.10,.05),(.15,.05),(.22,.50),(.16,.50)],z,z+.055,"teal-flat","wear-steel",1.31,world=False)
    ch=decisions(("Articulated four-wheel loader with Z-bar linkage and a wide scoop.","Knickgelenkter Radlader mit Z-Kinematik und breiter Schaufel."),("Contrasting wheel hubs frame the high glazed operator cab.","Farbige Radnaben fassen das hochliegende verglaste Fahrerhaus ein."),(f"{len(ribs)} bucket stiffeners.",f"{len(ribs)} Schaufelrippen."),("Individual tread blocks are omitted.","Einzelne Reifenprofilblöcke entfallen."))
    f.write(ch,ch,{"en":"Articulated wheel loader.","de":"Knickgelenkter Radlader."} if s==50 else None)
if __name__=="__main__":
    loader(50,32,[1.70,1.85,2.0,2.15],[-1.10,-.55,0,.55,1.10])
    loader(100,24,[1.72,1.93,2.14],[-1.05,-.35,.35,1.05])
    loader(200,20,[1.77,2.08],[-.90,0,.90])
    loader(500,16,[1.91],[-.68,.68])
