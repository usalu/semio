"""🧊 Framed fin coil with return bends at one end and paired headers at the other."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-76-study"
def exchanger(s,finrows,bends):
    f=Fig("finned-heat-exchanger","🏗️machinery/finned-heat-exchanger",s,pen=.0006)
    def plate(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for k,y in enumerate([0,.50]):plate("folded-channel-"+str(k),"frame",-.050,.050,y,y+.020,-.200,.200,"teal-flat","galvanised-steel",1.20)
    for k,z in enumerate([-.201,.199]):plate("tube-sheet-"+str(k),"frame",-.049,.049,.015,.505,z,z+.002,"burnt-orange-flat","galvanised-steel",1.08)
    for k in range(finrows):
        z=-.196+k*.392/(finrows-1)
        plate("fin-"+str(k),"fins",-.0346,.0346,.020,.500,z-.0005,z+.0005,"mustard-flat","aluminium-fin",1.12)
    for k,y in enumerate(bends):
        f.path("return-bend-"+str(k),"tubes",[(-.0173,y,.224,.0079),(-.0173,y,-.211,.0079),(-.013,y+.002,-.224,.0079),(0,y+.010,-.2315,.0079),(.013,y+.018,-.224,.0079),(.0173,y+.020,-.211,.0079),(.0173,y+.020,.224,.0079)],"burnt-orange-flat","copper",1.09)
    for i,(x,y,tip) in enumerate([(-.0173,.012,.450),(.0173,.032,.070)]):
        f.path("header-"+str(i),"tubes",[(x,y,.2315,.011),(x,y+.006,.2315,.014),(x,y+.470,.2315,.014),(x,y+.476,.2315,.008)],"burnt-orange-flat","copper",1.16)
        f.path("union-"+str(i),"tubes",[(x,tip,.2315,.014),(x,tip,.276,.014),(x,tip,.279,.017),(x,tip,.2956,.017)],"mustard-flat","copper",1.18)
    ch=decisions(("Parallel aluminium fins between folded channels.","Parallele Aluminiumlamellen zwischen gekanteten Schienen."),("Copper return bends face the twin supply and return headers.","Kupferbögen liegen den beiden Sammelrohren gegenüber."),(f"{finrows} visible cooling fins.",f"{finrows} sichtbare Kühllamellen."),("Sheet-metal fasteners are omitted.","Blechbefestigungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Finned heating and cooling coil.","de":"Lamellenwärmetauscher."} if s==50 else None)
if __name__=="__main__":
    exchanger(50,22,[.030,.070,.110,.150,.190,.230,.270,.310,.350,.390,.430,.470])
    exchanger(100,15,[.030,.095,.160,.225,.290,.355,.420,.470])
    exchanger(200,9,[.030,.140,.250,.360,.470])
    exchanger(500,6,[.030,.250,.470])
