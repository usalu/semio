"""🏋️ Pull-up posts, parallel dip bars and sloped robinia bench on six foundations."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-48-study"
def gym(s,rust,grips,gum):
    f=Fig("used-outdoor-fitness-station","🪑️objects/used-outdoor-fitness-station",s,pen={50:.023,100:.019,200:.015,500:.011}[s])
    def tube(tag,b,a,bb,r,c,m,z):
        f.path(tag,b,[(*a,r),(*bb,r)],c,m,z)
    for tag,x,rx,rz in [("a",0,.25,.25),("b",1.4,.25,.25),("dip-front",2.1,.20,.46),("dip-rear",3.5,.20,.46),("bench-low",4.421,.15,.25),("bench-high",5.472,.15,.25)]:
        b="footing-"+tag
        f.stack(b,b,[(-.8,x,rx,rz,16),(-.10,x,rx,rz,16)],"cream","concrete",1.01)
    for tag,x in [("a",0),("b",1.4)]:
        b="post-"+tag
        f.stack(b,b,[(-.60,x,.057,.057,2),(2.496,x,.057,.057,2)],"teal-flat","steel-painted",1.12)
        f.orb(b+"-cap",b,(x,2.50,0),(.059,.020,.059),"mustard-flat","steel-galvanised",1.18)
        if rust:f.stack(b+"-rust",b,[(0,x,.058,.058,2),(.054,x,.058,.058,2)],"burnt-orange-flat","rust",1.19)
        for j,y in enumerate([1.,2.35]):
            xx=x+(.080 if x<.5 else -.080)
            f.orb(f"clamp-{tag}-{j}",b,(xx,y,0),(.042,.044,.036),"burnt-orange-flat","steel-galvanised",1.20)
    for tag,y in [("high",2.35),("low",1.0)]:
        b="bar-"+tag
        tube(b,b,(.099,y,0),(1.301,y,0),.018,"mustard-flat","steel-galvanised",1.23)
        if grips:
            for j,x in enumerate([.33,.88]):
                tube(f"{b}-grip-{j}",b,(x,y,0),(x+.19,y,0),.019,"brown-black","steel-worn",1.25)
    for tag,x in [("front",2.10),("rear",3.50)]:
        b="dip-post-"+tag
        for j,z in enumerate([-.26,.26]):
            tube(b+str(j),b,(x,-.50,z),(x,1.25,z),.024,"teal-flat","steel-painted",1.26)
    for tag,z in [("l",.26),("r",-.26)]:
        b="dip-bar-"+tag
        tube(b,b,(1.95,1.25,z),(3.65,1.25,z),.024,"burnt-orange-flat","steel-galvanised",1.30)
        if grips:tube(b+"-grip",b,(2.57,1.25,z),(3.07,1.25,z),.025,"mustard-flat","steel-worn",1.32)
    for tag,x,y in [("low",4.421,.394),("high",5.472,.93)]:
        b="bench-frame-"+tag
        for j,z in enumerate([-.19,.19]):
            tube("bench-leg-"+tag+str(j),b,(x,-.50,z),(x,y,z),.021,"teal-flat","steel-galvanised",1.26)
        tube("bench-tie-"+tag,b,(x,y,-.19),(x,y,.19),.021,"mustard-flat","steel-galvanised",1.30)
    tube("foot-roller","bench-frame-high",(5.472,.930,-.15),(5.472,.930,.15),.055,"brown-black","epdm-worn",1.36)
    for j,z in enumerate([-.107,0,.107]):
        f.slab("robinia-slat-"+str(j),"bench-board",[(4.287,.391),(4.30,.355),(5.60,.760),(5.588,.798)],z-.0475,z+.0475,"mustard-flat" if j!=1 else "burnt-orange-flat","robinia-weathered",1.35)
    if gum:f.orb("old-gum","bench-board",(4.87,.538,-.10),(.020,.008,.015),"cream","chewing-gum",1.37)
    ch=decisions(("Outdoor pull-up, dip and sit-up station in a line.","Geradlinige Freiluftanlage für Klimmzüge, Dips und Sit-ups."),("Two round posts, twin dip rails and a three-board inclined bench rise from six individual footings.","Zwei Rundpfosten, ein Doppelbarren und eine geneigte Dreilattenbank stehen auf sechs Einzelfundamenten."),("Dark grip marks remain on the working rails." if grips else "The rail colours distinguish the three exercises.","Dunkle Griffspuren bleiben auf den Arbeitsstangen." if grips else "Die Stangenfarben unterscheiden die drei Übungen."),("Fine wood checks are omitted.","Feine Holzrisse entfallen."))
    f.write(ch,ch,{"en":"Used outdoor exercise station.","de":"Gebrauchte Freiluft-Fitnessstation."} if s==50 else None)
if __name__=="__main__":
    gym(50,True,True,True)
    gym(100,True,True,False)
    gym(200,False,True,False)
    gym(500,False,False,False)
