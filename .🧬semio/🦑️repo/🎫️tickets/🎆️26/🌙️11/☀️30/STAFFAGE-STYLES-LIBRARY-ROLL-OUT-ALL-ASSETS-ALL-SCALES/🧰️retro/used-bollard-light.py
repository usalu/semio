"""💡 Dented path light with stacked louvres and a buried concrete socket."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-44-study"
def light(s,louvres,rods,bolts):
    f=Fig("used-bollard-light","🪑️objects/used-bollard-light",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    f.turned("concrete-socket","footing",[(0,.195),(0,.249),(.595,.249),(.600,.242),(.600,.196)],"cream","concrete",1.01)
    f.turned("sand","footing",[(0,0),(0,.194),(.575,.194),(.575,0)],"mustard-flat","sand-fill",1.04)
    for i in range(rods):
        a=2*math.pi*i/rods
        x,z=.089*math.cos(a),.089*math.sin(a)
        f.path("anchor-cage-"+str(i),"cage",[(x,-.42,z,.005),(x,.032,z,.005)],"brown-black","steel-galv",1.07)
    for tag,h in [("lower",0),("upper",.402)]:
        f.turned("cage-hoop-"+tag,"cage",[(h,.086),(h,.096),(h+.009,.096),(h+.009,.086)],"brown-black","steel-galv",1.08)
    f.turned("mounting-flange","bollard",[(0,0),(0,.150),(.012,.150),(.015,.102),(.032,.101),(.032,0)],"burnt-orange-flat","alu-cast",1.12)
    for i in range(bolts):
        a=math.pi*(.25+2*i/bolts)
        f.orb("fixing-"+str(i),"bollard",(.126*math.cos(a),.018,.126*math.sin(a)),(.011,.009,.011),"mustard-flat","steel-galv",1.16)
    f.stack("weathered-column","bollard",[(.022,0,.098,.098,2),(.116,-.005,.091,.096,2),(.180,-.002,.097,.097,2),(.210,0,.1,.1,2),(.694,0,.1,.1,2)],"teal-flat","alu-tube",1.20)
    f.turned("head-bezel","head",[(0,0),(0,.105),(.012,.108),(.018,.083),(.018,0)],"burnt-orange-flat","alu-cast",1.24)
    f.turned("opal-lens","head",[(.013,0),(.013,.081),(.024,.083),(.149,.083),(.162,.079),(.162,0)],"cream","pmma-opal",1.27)
    for j,h in enumerate(louvres):
        f.turned("louvre-"+str(j),"head",[(h,.080),(h,.093),(h+.008,.108),(h+.012,.108),(h+.010,.080)],"mustard-flat","alu-cast",1.31)
    for j,a in enumerate([0,2.0944,4.1888]):
        x,z=.088*math.cos(a),.088*math.sin(a)
        f.path("head-rib-"+str(j),"head",[(x,.715,z,.005),(x,.860,z,.005)],"teal-flat","alu-cast",1.33)
    f.turned("rain-cap","head",[(.152,0),(.152,.091),(.157,.110),(.177,.110),(.191,.086),(.199,.023),(.200,0)],"burnt-orange-flat","alu-cast",1.36)
    ch=decisions(("Dented path light with an opal window, gold louvres and a shallow orange rain cap.","Verbeulte Wegeleuchte mit opalem Fenster, goldenen Lamellen und flacher orangefarbener Haube."),("The weathered column and buried concrete sleeve stay distinct from the lifting head.","Das verwitterte Rohr und die erdverlegte Betonhülse bleiben vom abhebbaren Kopf getrennt."),(f"{len(louvres)} visible louvre tiers.",f"{len(louvres)} sichtbare Lamellenebenen."),("Casting marks are omitted.","Gussmarken entfallen."))
    f.write(ch,ch,{"en":"Used louvred bollard light.","de":"Gebrauchte Pollerleuchte mit Lamellen."} if s==50 else None)
if __name__=="__main__":
    light(50,[.035,.059,.083,.107,.131],4,4)
    light(100,[.036,.068,.100,.132],4,4)
    light(200,[.036,.083,.130],4,2)
    light(500,[.043,.121],3,0)
