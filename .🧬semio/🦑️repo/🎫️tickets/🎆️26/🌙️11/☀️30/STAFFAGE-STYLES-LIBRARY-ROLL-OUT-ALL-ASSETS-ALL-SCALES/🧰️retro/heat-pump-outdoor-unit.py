"""🌬️ Outdoor heat pump with service column, round fan grille and hinged cap."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-76-study"
def pump(s,rings,n,louvres):
    f=Fig("heat-pump-outdoor-unit","🏗️machinery/heat-pump-outdoor-unit",s,pen=.0011)
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for k,z in enumerate([-.52,.46]):box("isolator-"+str(k),"unit",-.17,.17,0,.09,z,z+.06,"teal-flat","rubber",1.01)
    box("tray","unit",-.215,.215,.09,.15,-.55,.55,"burnt-orange-flat","galvanised-steel",1.04)
    box("cabinet","unit",-.205,.178,.15,1.42,-.548,.548,"mustard-flat","powder-coat",1.08)
    box("service-column","unit",.178,.215,.15,1.424,.247,.55,"burnt-orange-flat","powder-coat",1.15)
    box("service-handle","unit",.153,.179,.78,.92,.549,.556,"teal-flat","galvanised-steel",1.18)
    for k,y in enumerate(louvres):
        box("air-louvre-"+str(k),"unit",-.193,.095,y,y+.018,-.55,-.543,"teal-flat","aluminium",1.18)
    for k,z in enumerate([.34,.46]):
        f.path("water-tail-"+str(k),"unit",[(-.201,.30,z,.020),(-.239,.30,z,.020)],"burnt-orange-flat","copper",1.17)
    f.path("fan-well","unit",[(.176,.8,-.15,.317),(.184,.8,-.15,.317)],"teal-flat","painted-steel",1.19)
    for k in range(3):
        a=2*math.pi*k/3
        def spot(r,lead,w):return (.19,.8+r*math.cos(a+lead),-.15+r*math.sin(a+lead),w)
        f.path("rotor-vane-"+str(k),"fan",[spot(.043,0,.032),spot(.13,.25,.053),spot(.217,.44,.060),spot(.235,.70,.044)],"mustard-flat","aluminium",1.21)
    f.path("fan-centre","fan",[(.185,.8,-.15,.068),(.209,.8,-.15,.068)],"cream","aluminium",1.23)
    for k,r in enumerate(rings):
        pts=[(.216,.8+r*math.cos(i*2*math.pi/n),-.15+r*math.sin(i*2*math.pi/n),.0045) for i in range(n+1)]
        f.path("guard-ring-"+str(k),"unit",pts,"burnt-orange-flat","painted-steel",1.24)
    for k in range(4):
        a=k*math.pi/2
        f.path("grille-spoke-"+str(k),"unit",[(.219,.8+rr*math.cos(a),-.15+rr*math.sin(a),.004) for rr in [.066,.309]],"burnt-orange-flat","painted-steel",1.24)
    box("lid","lid",-.235,.235,1.425,1.45,-.5575,.5575,"teal-flat","powder-coat",1.30)
    for shape in f.views["plan"]:
        if shape["id"]=="lid":shape["z"]=2
    ch=decisions(("Outdoor enclosure with side service column and large circular grille.","Außengehäuse mit seitlicher Servicespalte und großem Rundgitter."),("Three swept blades sit behind copper-colored guard rings.","Drei geschwungene Schaufeln sitzen hinter kupferfarbenen Schutzringen."),(f"{len(rings)} concentric guard rings.",f"{len(rings)} konzentrische Schutzringe."),("Internal refrigerant valves remain enclosed.","Innere Kältemittelventile bleiben verkleidet."))
    f.write(ch,ch,{"en":"Outdoor heat pump.","de":"Wärmepumpen-Außengerät."} if s==50 else None)
if __name__=="__main__":
    pump(50,[.095,.150,.208,.259,.312],32,[.30,.42,.54,.66,.78,.90,1.02,1.14,1.26])
    pump(100,[.13,.19,.25,.312],28,[.31,.47,.63,.79,.95,1.11,1.27])
    pump(200,[.16,.24,.312],24,[.32,.56,.80,1.04,1.27])
    pump(500,[.20,.312],20,[.34,.80,1.26])
