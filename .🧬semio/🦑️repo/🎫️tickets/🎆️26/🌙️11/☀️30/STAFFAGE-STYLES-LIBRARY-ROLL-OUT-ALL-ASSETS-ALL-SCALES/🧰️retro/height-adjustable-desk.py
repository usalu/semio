"""🖥️ Twin-column sit–stand desk with a closed notebook and tilting monitor."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-33-study"

def workstation(s,buttons,vents,reflection):
    f=Fig("height-adjustable-desk","🛋️furniture/height-adjustable-desk",s,pen={50:.026,100:.020,200:.015,500:.011}[s])
    steel="steel-desk";housing="equipment-housing"
    for side,x in [("left",.250),("right",1.350)]:
        foot="foot-"+side;stage="stage-"+side;col="column-"+side
        f.slab("sled-"+side,foot,[(x-.042,.017),(x-.036,.010),(x+.037,.010),(x+.042,.017),(x+.038,.044),(x-.037,.044)],-.350,.350,"teal-flat",steel,2.13)
        for tag,z in [("near",-.303),("far",.303)]:
            f.stack("level-foot-"+side+"-"+tag,foot,[(0,x,.029,.029,3),(.009,x,.031,.031,3),(.016,x,.023,.023,3)],"brown-black",steel,2.14,zc=z)
        f.slab("outer-post-"+side,foot,[(x-.032,.033),(x+.032,.033),(x+.032,.389),(x-.032,.389)],-.047,.047,"teal-flat",steel,2.20)
        f.slab("middle-post-"+side,stage,[(x-.028,.050),(x+.028,.050),(x+.028,.475),(x-.028,.475)],-.043,.043,"mustard-flat",steel,2.22)
        f.slab("inner-post-"+side,col,[(x-.024,.130),(x+.024,.130),(x+.024,.668),(x-.024,.668)],-.039,.039,"cream",steel,2.24)
        for tag,b,y,r,w in [("lower",foot,.388,.034,.049),("upper",stage,.473,.030,.045)]:
            f.slab(tag+"-collar-"+side,b,[(x-r,y-.012),(x+r,y-.012),(x+r,y+.002),(x-r,y+.002)],-w,w,"brown-black",steel,2.29)
        f.slab("gearcase-"+side,col,[(x-.040,.573),(x+.040,.573),(x+.040,.670),(x-.040,.670)],-.076,.076,"teal-flat",steel,2.25)
        f.slab("underside-bracket-"+side,"top",[(x-.052,.665),(x+.052,.665),(x+.052,.696),(x-.052,.696)],-.245,.245,"brown-black",steel,2.27)
    f.slab("cross-stretcher","top",[(.275,.582),(1.325,.582),(1.325,.630),(.275,.630)],-.015,.015,"teal-flat",steel,2.24)
    f.slab("wire-trough","top",[(.451,.598),(.466,.585),(1.135,.585),(1.149,.600),(1.149,.694),(.451,.694)],.187,.354,"burnt-orange-flat",steel,2.29)
    f.slab("laminated-worktop","top",[(0,.699),(.005,.695),(1.595,.695),(1.600,.700),(1.600,.716),(1.596,.720),(.004,.720),(0,.716)],-.400,.400,"mustard-flat","particleboard-laminate",2.42)
    for edge,z0,z1 in [("front",-.400,-.397),("rear",.397,.400)]:
        f.slab("surface-edge-"+edge,"top",[(0,.700),(1.600,.700),(1.600,.706),(0,.706)],z0,z1,"burnt-orange-flat","particleboard-laminate",2.45)
    f.slab("controller","top",[(1.380,.693),(1.380,.676),(1.393,.671),(1.498,.671),(1.510,.679),(1.510,.693)],-.407,-.328,"brown-black",housing,2.49)
    for j,x in enumerate(buttons):f.orb("control-key-"+str(j),"top",(x,.684,-.406),(.008,.003,.0015),"cream",housing,2.53,steps=8)
    f.slab("laptop-base","top",[(.890,.720),(1.250,.720),(1.250,.732),(.890,.732)],-.205,.045,"brown-black",housing,2.50)
    f.slab("notebook-cover","top",[(.892,.732),(1.248,.732),(1.248,.740),(.892,.740)],-.203,.044,"teal-flat",housing,2.54)
    f.slab("monitor-plinth","top",[(.475,.720),(.725,.720),(.725,.736),(.718,.739),(.482,.739),(.475,.736)],.060,.260,"brown-black",housing,2.50)
    f.slab("monitor-stalk","top",[(.570,.736),(.630,.736),(.626,1.055),(.574,1.055)],.175,.201,"mustard-flat",housing,2.52)
    f.slab("tilt-hub","screen-tilt",[(.548,.966),(.652,.966),(.652,1.032),(.548,1.032)],.141,.201,"brown-black",housing,2.56)
    f.slab("display-shell","screen-tilt",[(.293,.820),(.301,.812),(.899,.812),(.907,.820),(.907,1.173),(.899,1.180),(.301,1.180),(.293,1.173)],.115,.143,"brown-black",housing,2.57)
    f.slab("phosphor-screen","screen-tilt",[(.302,.837),(.898,.837),(.898,1.171),(.302,1.171)],.114,.117,"teal-flat","display-glass",2.61)
    if reflection:f.slab("glass-reflection","screen-tilt",[(.673,1.170),(.752,1.170),(.554,.838),(.477,.838)],.1135,.115,"cream","display-glass",2.65)
    for j,x in enumerate(vents):f.slab("back-vent-"+str(j),"screen-tilt",[(x,1.075),(x+.008,1.075),(x+.008,1.133),(x,1.133)],.142,.144,"mustard-flat",housing,2.69)
    ch=decisions(("Motorised sit–stand workstation with a monitor and closed notebook.","Elektrischer Sitz-Steh-Arbeitsplatz mit Monitor und geschlossenem Notebook."),("Two telescoping columns follow their stages while the screen rotates on its own hinge.","Zwei Teleskopsäulen folgen ihren Stufen, der Bildschirm schwenkt am eigenen Gelenk."),(f"{len(buttons)} handset keys and {len(vents)} monitor vents.",f"{len(buttons)} Bedientasten und {len(vents)} Lüftungsschlitze am Monitor."),("Hidden wiring and VESA threads are omitted.","Verdeckte Kabel und VESA-Gewinde entfallen."))
    f.write(ch,ch,{"en":"Two-column desk with teal and ochre trim.","de":"Zweisäulenschreibtisch in Petrol und Ocker."} if s==50 else None)

if __name__=="__main__":
    workstation(50,[1.399,1.421,1.443,1.465,1.487],[.326,.347,.368,.389,.410,.431,.748,.769,.790,.811,.832,.853],True)
    workstation(100,[1.406,1.440,1.475],[.339,.368,.397,.426,.756,.785,.814,.843],True)
    workstation(200,[1.422,1.470],[.352,.399,.776,.823],False)
    workstation(500,[],[],False)
