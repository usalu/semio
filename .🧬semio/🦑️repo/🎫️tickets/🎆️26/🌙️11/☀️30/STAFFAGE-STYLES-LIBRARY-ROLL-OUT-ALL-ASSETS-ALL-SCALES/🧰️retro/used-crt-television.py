"""📺 Swivelling tube television with an exposed control recess and a taped cable on a blanket."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-59-study"
def television(s,case,slits,damage,fold):
    f=Fig("used-crt-television","🔌️appliances/used-crt-television",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    f.board("moving-blanket","blanket",fold,0,.012,"burnt-orange-flat","felt-blanket",1.01)
    f.stack("pedestal","base",[(.012,0,.167,.169,2),(.022,0,.17,.17,2),(.028,0,.161,.161,2)],"brown-black","abs-stand",1.05)
    f.turned("swivel-disc","swivel",[(0,0),(0,.149),(.018,.15),(.018,0)],"mustard-flat","steel-band",1.07)
    f.run("tapered-back","cabinet",case,"teal-flat","hips-anthracite",1.10)
    f.run("front-bezel","cabinet",[(.035,.311,.265,.350,10),(.123,.311,.264,.349,10),(.150,.311,.252,.337,9)],"burnt-orange-flat","hips-anthracite",1.13)
    f.run("tube-glass","tube",[(.120,.351,.193,.279,8),(.139,.351,.195,.280,8),(.151,.351,.177,.258,7),(.158,.351,.115,.180,6)],"teal-flat","crt-panel-glass",1.16)
    f.run("missing-flap","cabinet",[(.148,.105,.017,.075,8),(.152,.105,.017,.075,8)],"brown-black","hips-anthracite",1.19,zc=.141)
    for i,z in enumerate([.088,.123,.158,.193]):f.orb("control-"+str(i),"cabinet",(.153,.105,z),(.003,.005,.006),"mustard-flat","hips-anthracite",1.21)
    for i,x in enumerate(slits):
        f.path("cooling-slot-"+str(i),"cabinet",[(x,.522,-.214,.003),(x,.522,.214,.003)],"brown-black","hips-anthracite",1.12)
    for i,phase in enumerate([0,math.pi]):
        pts=[(-.354,.216+.073*math.cos(phase+math.pi*j/10),.075*math.sin(phase+math.pi*j/10),.006) for j in range(11)]
        f.path("coiled-flex-"+str(i),"cabinet",pts,"brown-black","pvc-cable",1.18)
    f.slab("cable-tape","cabinet",[(-.362,.226),(-.352,.226),(-.352,.265),(-.362,.265)],.035,.083,"mustard-flat","steel-band",1.20)
    if damage:
        f.path("ghost-logo","tube",[(.151,.478,.181,.002),(.152,.479,.203,.002),(.150,.458,.204,.002)],"mustard-flat","crt-panel-glass",1.21)
        f.path("cabinet-scratch","cabinet",[(.139,.091,-.211,.0018),(.146,.096,-.164,.0018)],"cream","hips-anthracite",1.20)
    for shape in f.views["front"]:
        if shape["id"].startswith(("coiled-flex","cable-tape","cooling-slot")):shape["z"]=1.09
    ch=decisions(("1990s tube television on a swivel base and moving blanket.","Röhrenfernseher der 1990er auf Drehfuß und Transportdecke."),("The deep tapering cabinet contains a convex screen and a missing control flap.","Das tiefe, verjüngte Gehäuse umfasst eine gewölbte Bildröhre und das offene Bedienfach."),(f"{len(slits)} cooling slots.",f"{len(slits)} Lüftungsschlitze."),("Dust particles are omitted.","Einzelne Staubkörner entfallen."))
    f.write(ch,ch,{"en":"Second-hand picture-tube television.","de":"Gebrauchter Röhrenfernseher."} if s==50 else None)
if __name__=="__main__":
    television(50,[(-.340,.252,.144,.146,6),(-.303,.265,.162,.183,6),(-.221,.294,.200,.232,8),(-.084,.310,.251,.318,9),(.035,.306,.260,.340,10)],[-.074,-.063,-.052,-.041,-.030,-.019,-.008,.003],True,[(-.450,-.430),(-.418,-.450),(.253,-.450),(.280,-.425),(.269,.441),(.225,.450),(-.435,.443)])
    television(100,[(-.340,.252,.144,.146,6),(-.260,.280,.185,.210,7),(-.086,.310,.250,.318,8),(.035,.306,.260,.340,9)],[-.073,-.055,-.037,-.019,-.001],True,[(-.450,-.429),(-.415,-.450),(.252,-.450),(.280,-.423),(.267,.440),(.223,.450),(-.435,.443)])
    television(200,[(-.340,.253,.145,.147,6),(-.214,.294,.202,.234,7),(.035,.306,.260,.340,8)],[-.069,-.041,-.013],False,[(-.450,-.425),(-.412,-.450),(.250,-.450),(.280,-.420),(.263,.438),(.219,.450),(-.435,.443)])
    television(500,[(-.340,.253,.146,.148,5),(-.202,.294,.208,.240,6),(.035,.306,.260,.340,7)],[-.060,-.020],False,[(-.450,-.420),(-.409,-.450),(.248,-.450),(.280,-.416),(.260,.435),(.216,.450),(-.435,.443)])
