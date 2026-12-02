"""🛵 Steel-bodied 125 cc step-through with a hinged buddy seat and an exposed silencer."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-54-study"
def vespa(s,steps,jets,cheek,slats):
    f=Fig("motor-scooter","🚜️vehicles/motor-scooter",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    for name,x,t in [("front",.670,.055),("rear",-.670,.060)]:
        b="wheel-"+name[0]
        for tag,r,w,col,mat,z in [("tyre",.230,t,"brown-black","rubber",1.01),("rim",.151,t+.003,"cream","alloy",1.04),("hub",.069,t+.006,"burnt-orange-flat","cast-iron",1.07)]:
            p=[(x+r*math.cos(math.tau*j/steps),.23+r*math.sin(math.tau*j/steps)) for j in range(steps)]
            f.slab(name+"-"+tag,b,p,-w,w,col,mat,z)
        for i in range(jets):
            a=math.tau*i/jets
            f.orb(name+"-vent-"+str(i),b,(x+.112*math.cos(a),.230+.112*math.sin(a),t+.004),(.015,.014,.004),"brown-black","alloy",1.06)
    f.stack("step-floor","frame",[(.184,.105,.254,.156,5),(.219,.105,.272,.199,6),(.278,.106,.277,.208,7),(.315,.110,.260,.202,7)],"burnt-orange-flat","paint",1.14)
    for i,z in enumerate(slats):
        f.path("floor-tread-"+str(i),"frame",[(-.119,.317,z,.004),(.277,.317,z,.004)],"brown-black","rubber",1.16)
    f.stack("leg-shield","frame",[(.284,.324,.067,.175,5),(.385,.355,.059,.220,5),(.576,.376,.052,.228,5),(.773,.366,.046,.202,5),(.894,.333,.051,.157,4),(.940,.306,.036,.101,4)],"mustard-flat","paint",1.19)
    f.stack("rear-body","frame",cheek,"teal-flat","paint",1.17)
    f.run("saddle","seat",[(-.815,.751,.022,.097,4),(-.750,.773,.049,.153,4),(-.610,.778,.052,.170,4),(-.374,.777,.050,.164,4),(-.191,.761,.039,.096,4),(-.135,.743,.023,.052,3)],"brown-black","seat-vinyl",1.24)
    f.orb("tail-lamp","frame",(-.913,.596,0),(.035,.045,.081),"burnt-orange-flat","glass",1.21)
    f.slab("plate-hanger","frame",[(-.915,.545),(-.899,.551),(-.937,.357),(-.961,.351)],-.069,.069,"brown-black","paint",1.19)
    f.path("silencer","swing",[(-.506,.231,-.139,.044),(-.592,.250,-.146,.053),(-.828,.291,-.150,.057),(-.878,.297,-.149,.043)],"mustard-flat","exhaust-steel",1.20)
    f.slab("transmission-case","swing",[(-.779,.194),(-.712,.171),(-.527,.185),(-.291,.273),(-.276,.338),(-.344,.369),(-.443,.346),(-.692,.286),(-.763,.270)],.109,.164,"burnt-orange-flat","engine-metal",1.20)
    for side,sg in [("left",1),("right",-1)]:
        f.path("mirror-stem-"+side,"steer",[(.304,1.008,sg*.141,.008),(.293,1.044,sg*.256,.008),(.277,1.102,sg*.314,.008)],"mustard-flat","alloy",1.26)
        f.orb("mirror-"+side,"steer",(.270,1.108,sg*.314),(.014,.042,.056),"teal-flat","glass",1.27)
        f.path("handgrip-"+side,"steer",[(.287,1.008,sg*.209,.019),(.287,1.008,sg*.340,.019)],"brown-black","rubber",1.26)
        f.path("front-fork-"+side,"steer",[(.365,.708,sg*.041,.023),(.558,.378,sg*.061,.021),(.670,.230,sg*.062,.014)],"burnt-orange-flat","paint",1.12)
        f.path("centre-stand-"+side,"stand",[(-.142,.190,sg*.059,.013),(-.299,.174,sg*.148,.012),(-.335,.177,sg*.164,.012)],"brown-black","alloy",1.10)
    f.run("headset","steer",[(.209,1.012,.037,.113,4),(.248,1.012,.046,.201,4),(.310,1.012,.056,.205,4),(.373,1.012,.047,.061,4)],"teal-flat","paint",1.24)
    f.orb("headlamp","steer",(.380,1.012,0),(.030,.050,.056),"cream","glass",1.26)
    f.run("front-mudguard","steer",[(.443,.374,.013,.043,3),(.525,.434,.020,.068,3),(.659,.467,.024,.075,4),(.815,.429,.026,.072,4),(.909,.362,.014,.036,3)],"teal-flat","paint",1.15)
    ch=decisions(("Steel-bodied step-through with a long hinged saddle and two high mirrors.","Roller mit Stahlkarosserie, langer Klappsitzbank und zwei hohen Spiegeln."),("The ochre front shield rises from an orange step board in front of the teal engine cowling.","Der ockerfarbene Beinschild steigt vor der türkisen Motorhaube aus dem orangen Trittbrett auf."),(f"{jets} rim vents and {len(slats)} floor strips.",f"{jets} Felgenöffnungen und {len(slats)} Trittleisten."),("Small cable ties are omitted.","Kleine Kabelbinder entfallen."))
    f.write(ch,ch,{"en":"Steel-bodied 125 cc scooter.","de":"Motorroller mit Stahlkarosserie und 125 cm³."} if s==50 else None)
if __name__=="__main__":
    vespa(50,24,7,[(.304,-.537,.268,.122,4),(.351,-.555,.328,.179,4),(.446,-.562,.353,.229,4),(.533,-.566,.346,.232,4),(.627,-.539,.315,.195,4),(.723,-.465,.297,.149,5)],[-.155,-.093,-.031,.031,.093,.155])
    vespa(100,20,5,[(.304,-.537,.268,.122,4),(.395,-.555,.342,.211,4),(.518,-.565,.349,.232,4),(.627,-.539,.315,.195,4),(.723,-.465,.297,.149,5)],[-.14,-.048,.048,.14])
    vespa(200,16,3,[(.304,-.537,.268,.122,4),(.439,-.559,.352,.230,4),(.551,-.558,.341,.226,4),(.723,-.465,.297,.149,4)],[-.113,0,.113])
    vespa(500,12,0,[(.304,-.537,.268,.122,4),(.479,-.563,.353,.231,4),(.723,-.465,.297,.149,4)],[-.095,.095])
