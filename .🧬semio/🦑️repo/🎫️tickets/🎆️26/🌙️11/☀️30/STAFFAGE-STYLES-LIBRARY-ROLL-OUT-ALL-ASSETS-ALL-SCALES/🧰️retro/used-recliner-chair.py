"""💺 Faux-leather recliner with separate foot pad, lever and parcel-tape repair."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-39-study"

def lounge(s,buttons,tape,welt):
    f=Fig("used-recliner-chair","🛋️furniture/used-recliner-chair",s,pen={50:.026,100:.020,200:.015,500:.010}[s])
    f.slab("moving-blanket","blanket",[(-.040,0),(.960,0),(.960,.020),(-.040,.020)],-.450,.450,"cream","moving-blanket",1.82)
    for i,(x,z) in enumerate([(.060,-.345),(.060,.345),(.860,-.345),(.860,.345)]):
        f.stack("poly-glide-"+str(i),"glides",[(.020,x,.025,.025,4),(.050,x,.024,.024,4)],"brown-black","polypropylene",1.96,zc=z)
    for side,z in [("left",.345),("right",-.345)]:
        f.slab("arm-case-"+side,"frame",[(.020,.071),(.035,.050),(.895,.050),(.918,.077),(.915,.523),(.892,.555),(.048,.555),(.020,.526)],z-.085,z+.085,"burnt-orange-flat","pvc-faux-leather",2.06)
        f.run("rolled-arm-"+side,"frame",[(.020,.551,.056,.065,3),(.040,.555,.077,.081,3),(.094,.555,.085,.085,3),(.831,.555,.085,.085,3),(.898,.555,.079,.081,3),(.918,.553,.059,.067,3)],"teal-flat","pvc-faux-leather",2.21,zc=z)
    f.slab("seat-frame","frame",[(.200,.240),(.740,.240),(.740,.380),(.200,.380)],-.260,.260,"burnt-orange-flat","spruce-c24",2.07)
    f.stack("seat-bolster","seat",[(.380,.617,.267,.241,5),(.394,.617,.287,.258,6),(.467,.617,.287,.258,6),(.488,.617,.274,.251,5),(.496,.617,.240,.218,4)],"mustard-flat","pvc-faux-leather",2.14)
    f.slab("back-bolster","back",[(.211,.395),(.297,.402),(.329,.452),(.276,.657),(.185,.945),(.143,1.012),(.094,1.028),(.028,1.016),(.012,.985),(.047,.814),(.118,.598)],-.250,.250,"teal-flat","pvc-faux-leather",2.17)
    for k,z in enumerate(buttons):
        f.orb("back-tuft-"+str(k),"back",(.236,.762,z),(.008,.015,.013),"mustard-flat","pvc-faux-leather",2.27,steps=8)
    f.slab("foot-panel","footrest",[(.800,.075),(.818,.075),(.818,.355),(.800,.355)],-.245,.245,"burnt-orange-flat","birch-plywood",2.14)
    f.slab("padded-footrest","footrest",[(.818,.084),(.840,.075),(.874,.085),(.890,.111),(.887,.327),(.871,.350),(.822,.355)],-.240,.240,"mustard-flat","pvc-faux-leather",2.18)
    for i,z in enumerate([-.251,.251]):
        f.path("metal-link-"+str(i),"link",[(.770,.127,z,.006),(.778,.195,z,.007),(.807,.367,z,.006)],"brown-black","steel-black",2.13,slender=True)
    f.path("recline-lever","lever",[(.591,.365,-.437,.008),(.603,.405,-.437,.008),(.637,.552,-.437,.009)],"brown-black","steel-black",2.32,slender=True)
    if tape:f.slab("arm-repair","frame",[(.700,.634),(.801,.634),(.795,.641),(.705,.641)],-.376,-.314,"cream","parcel-tape",2.33)
    if welt:f.path("seat-welt","seat",[(.880,.470,-.224,.004),(.897,.470,-.196,.004),(.897,.470,.196,.004),(.880,.470,.224,.004)],"cream","pvc-faux-leather",2.27,slender=True)
    ch=decisions(("Padded recliner with roll arms, pull lever and a hinged footrest.","Polstersessel mit Rollenarmen, Bedienhebel und klappbarem Fußpolster."),("The back, seat, link and footrest articulate independently.","Lehne, Sitz, Gestänge und Fußpolster bewegen sich unabhängig."),("A light patch repairs the worn right arm.","Eine helle Klebestelle repariert den rechten Arm."),("Fine leather grain is omitted.","Die feine Kunstledernarbung entfällt."))
    f.write(ch,ch,{"en":"Reclaimed recliner with a taped roll arm.","de":"Wiederverwendeter Ruhesessel mit geklebter Armrolle."} if s==50 else None)

if __name__=="__main__":
    lounge(50,[-.139,0,.139],True,True)
    lounge(100,[-.117,.117],True,True)
    lounge(200,[0],True,False)
    lounge(500,[],False,False)
