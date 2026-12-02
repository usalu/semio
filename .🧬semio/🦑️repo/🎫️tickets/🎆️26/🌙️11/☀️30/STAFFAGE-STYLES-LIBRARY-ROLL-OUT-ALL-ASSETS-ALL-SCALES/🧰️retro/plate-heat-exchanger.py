"""🔶 Compact air-to-air plate recuperator with diamond core and four round duct collars."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-77-study"
def recuperator(s,plates,segments,bolts):
    f=Fig("plate-heat-exchanger","🏗️machinery/plate-heat-exchanger",s,pen=.0007)
    def box(t,b,x,u,y,v,z,w,c,m,l):f.slab(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for k,x in enumerate([-.21,.17]):box("foot-"+str(k),"frame",x,x+.04,0,.03,-.25,.25,"teal-flat","galvanised-steel",1.01)
    if s==500:box("insulated-case","frame",-.249,.249,.030,.600,-.25,.25,"mustard-flat","galvanised-steel",1.10)
    for k,y in enumerate([.03,.593] if s<500 else []):box("casing-fold-"+str(k),"frame",-.249,.249,y,y+.0075,-.25,.25,"burnt-orange-flat","galvanised-steel",1.15)
    for k,x in enumerate([-.249,.242] if s<500 else []):box("end-panel-"+str(k),"frame",x,x+.007,.037,.593,-.247,.247,"mustard-flat","galvanised-steel",1.10)
    if s<500:box("back-panel","frame",-.245,.245,.037,.593,.242,.25,"mustard-flat","galvanised-steel",1.07)
    for i in range(plates):
        z=-.235+i*.470/(plates-1)
        f.slab("crossflow-plate-"+str(i),"plates",[(-.225,.315),(0,.09),(.225,.315),(0,.54)],z,z+.0005,"cream","aluminium-plate",1.08)
    if s<500:box("removable-cover","frame",-.25,.25,.037,.593,-.250,-.243,"mustard-flat","galvanised-steel",1.16)
    for k,(x,y) in enumerate(bolts):box("cover-latch-"+str(k),"frame",x,x+.011,y,y+.018,-.2535,-.249,"teal-flat","galvanised-steel",1.17)
    for side in [-1,1]:
        for row,y in enumerate([.16,.47]):
            t=f"collar-{int(side>0)}-{row}"
            sections=[]
            for i in range(segments+1):
                a=2*math.pi*i/segments;rad=(0,math.cos(a),math.sin(a))
                sections.append(f.section("ports",(side*.2765,y+.111*rad[1],.111*rad[2]),.0335,.004,4,(1,0,0),rad))
            f._loft(t+"-sleeve","ports",sections,"burnt-orange-flat","galvanised-steel",1.18,"body",kit.VIEWS,True,{})
            f.path(t+"-opening","ports",[(side*.251,y,0,.103),(side*.252,y,0,.103)],"teal-flat","galvanised-steel",1.17)
    box("upper-bypass","damper",-.20,.20,.600,.609,-.20,.20,"teal-flat","galvanised-steel",1.24)
    f.path("hinge","damper",[(-.20,.614,-.20,.006),(.20,.614,-.20,.006)],"burnt-orange-flat","galvanised-steel",1.25)
    ch=decisions(("Diamond plate pack inside a folded sheet-metal cabinet.","Rautenförmiges Plattenpaket im gekanteten Blechgehäuse."),("Two duct collars stack on each end beneath the hinged bypass.","Zwei Luftstutzen je Stirnseite liegen unter dem Bypassdeckel."),(f"{plates} internal plates.",f"{plates} innere Platten."),("Small sheet-metal rivets are omitted.","Kleine Blechnieten entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Plate heat exchanger.","de":"Plattenwärmetauscher."} if s==50 else None)
if __name__=="__main__":
    recuperator(50,14,24,[(-.20,.10),(.19,.10),(-.20,.52),(.19,.52)])
    recuperator(100,10,20,[(-.20,.10),(.19,.10),(-.20,.52),(.19,.52)])
    recuperator(200,7,16,[(-.20,.32),(.19,.32)])
    recuperator(500,0,12,[])
