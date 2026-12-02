"""⛱️ Eight-rib market parasol with scalloped canvas gores and a concrete ballast."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-42-study"

def awning(s,spans,hem,bolts):
    f=Fig("market-parasol","🪑️objects/market-parasol",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    f.slab("concrete-ballast","base",[(-.250,.012),(-.239,0),(.239,0),(.250,.013),(.250,.084),(.238,.096),(-.238,.096),(-.250,.084)],-.250,.250,"cream","concrete",1.82)
    f.stack("base-flange","base",[(.096,0,.100,.100,5),(.106,0,.099,.099,5)],"burnt-orange-flat","aluminium-anodised",2.01)
    f.stack("base-socket","base",[(.106,0,.064,.064,3),(.125,0,.061,.061,3),(.252,0,.043,.043,3),(.262,0,.047,.047,3)],"teal-flat","aluminium-anodised",2.05)
    for k,(x,z) in enumerate(bolts):f.orb("base-nut-"+str(k),"base",(x,.111,z),(.009,.006,.009),"brown-black","aluminium-anodised",2.09,steps=6)
    f.stack("telescopic-pole","mast",[(.110,0,.024,.024,2),(1.041,0,.024,.024,2),(1.054,0,.020,.020,2),(1.802,0,.020,.020,2)],"mustard-flat","aluminium-anodised",2.07)
    f.stack("tilting-pole","mast-upper",[(1.778,0,.030,.030,2),(1.813,0,.026,.026,2),(1.825,0,.020,.020,2),(2.338,0,.020,.020,2)],"burnt-orange-flat","aluminium-anodised",2.09)
    f.stack("runner-collar","runner",[(1.913,0,.030,.030,3),(1.922,0,.036,.036,3),(1.987,0,.036,.036,3),(2.002,0,.030,.030,3)],"teal-flat","aluminium-anodised",2.14)
    f.stack("finial","crown",[(2.319,0,.046,.046,3),(2.348,0,.055,.055,3),(2.366,0,.030,.030,3),(2.406,0,.013,.013,2),(2.429,0,.019,.019,2),(2.453,0,.012,.012,2),(2.463,0,.005,.005,2)],"mustard-flat","aluminium-anodised",2.38)
    tips=[(1.295,-.250),(.739,-1.092),(-.250,-1.295),(-1.092,-.739),(-1.295,.250),(-.739,1.092),(.250,1.295),(1.092,.739)]
    for i,tag in enumerate(["right","b","c","d","left","f","g","h"]):
        rb="rib-"+tag;st="stretch-"+tag
        f.limb("canopy-rib-"+tag,rb,[(.025,0,.007,.008,3),(.488,0,.007,.008,3),(1.341,0,.005,.006,3),(1.365,0,.008,.009,3)],"mustard-flat","aluminium-anodised",2.16)
        f.limb("spreader-"+tag,st,[(.030,0,.005,.007,3),(.526,0,.005,.007,3),(.549,0,.006,.008,3)],"burnt-orange-flat","aluminium-anodised",2.13)
        x0,z0=tips[i];x1,z1=tips[(i+1)%8]
        for j,k in spans:
            b=f"pleat-{tag}-{j+1}"
            def point(t,r):
                x=x0+(x1-x0)*t;z=z0+(z1-z0)*t
                u,v,w=f.loc(b,(x*r,2.358-.356*r,z*r))
                return (u,w)
            a=j/6;h=k/6
            f.board(f"canvas-{tag}-{j}",b,[point(a,.012),point(a,.991),point(h,.991),point(h,.012)],-.002,.002,"teal-flat" if i%2==0 else "mustard-flat","polyester-canvas",2.23)
            if hem:
                f.board(f"canvas-hem-{tag}-{j}",b,[point(a,.926),point(a,.988),point(h,.988),point(h,.926)],.002,.004,"cream" if i%2==0 else "burnt-orange-flat","polyester-canvas",2.28)
    ch=decisions(("Octagonal market parasol with alternating canvas gores and a weighted base.","Achteckiger Marktschirm mit abwechselnden Stoffbahnen und beschwertem Fuß."),("Eight separate ribs and their struts meet at a finial above the sliding runner.","Acht getrennte Rippen und ihre Streben treffen sich unter der Spitze über dem Schieber."),(f"{len(spans)} authored pleats per canopy gore.",f"{len(spans)} geformte Falten je Schirmbahn."),("Individual canvas threads are omitted.","Einzelne Fäden im Schirmstoff entfallen."))
    f.write(ch,ch,{"en":"Eight-gore market parasol on a concrete base.","de":"Achtbahniger Marktschirm mit Betonsockel."} if s==50 else None)

if __name__=="__main__":
    awning(50,[(0,1),(1,2),(2,3),(3,4),(4,5),(5,6)],True,[(.071,.071),(.071,-.071),(-.071,.071),(-.071,-.071)])
    awning(100,[(0,2),(2,4),(4,6)],True,[(.071,.071),(-.071,-.071)])
    awning(200,[(0,3),(3,6)],True,[])
    awning(500,[(0,6)],False,[])
