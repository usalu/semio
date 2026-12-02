"""🏮 Hinged park standard with a scalloped base, six glazed panes and an acorn finial."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-48-study"
def lantern(s,collars,flutes,marks):
    f=Fig("used-park-lantern","🪑️objects/used-park-lantern",s,pen={50:.016,100:.012,200:.009,500:.006}[s])
    f.stack("precast-foot","foundation",[(0,0,.20,.20,14),(.055,0,.20,.20,14),(.060,0,.188,.188,12)],"cream","concrete-weathered",1.01)
    f.stack("anchor-plate","foundation",[(.06,0,.16,.16,12),(.08,0,.16,.16,12)],"burnt-orange-flat","galv-steel-weathered",1.05)
    f.path("pivot-pin","hinge",[(.15,.095,-.103,.012),(.15,.095,.103,.012)],"mustard-flat","galv-steel-weathered",1.08)
    f.turned("cast-base","column",[(0,0),(0,.127),(.020,.135),(.048,.126),(.065,.13),(.121,.13),(.145,.116),(.173,.109),(.655,.104),(.702,.118),(.730,.122),(.765,.113),(.810,.083),(.85,.093),(.886,.075),(.977,.054),(.990,.055),(.990,0)],"teal-flat","cast-aluminium-painted",1.15)
    f.turned("tapered-shaft","column",[(.988,0),(.988,.057),(1.044,.057),(3.48,.044),(3.50,.053),(3.56,.055),(3.56,0)],"teal-flat","aluminium-6060-painted",1.16)
    for i,(h,r) in enumerate(collars):
        f.turned("gold-collar-"+str(i),"column",[(h,r-.008),(h,r+.002),(h+.013,r+.003),(h+.023,r-.005)],"mustard-flat","aluminium-bare-oxidised",1.20)
    for i in range(flutes):
        a=i*math.tau/flutes;x,z=.107*math.cos(a),.107*math.sin(a)
        f.path("base-flute-"+str(i),"column",[(x,.282,z,.003),(x*.964,.748,z*.964,.003)],"burnt-orange-flat","cast-aluminium-painted",1.21)
    f.stack("access-door","door",[(.315,-.100,.010,.042,6),(.330,-.102,.009,.05,8),(.602,-.102,.009,.05,8),(.615,-.100,.010,.042,6)],"burnt-orange-flat","cast-aluminium-painted",1.23)
    f.orb("door-lock","door",(-.113,.566,0),(.005,.010,.010),"mustard-flat","galv-steel-weathered",1.26)
    f.turned("neck-and-bowl","lantern",[(0,0),(0,.055),(.035,.065),(.058,.058),(.11,.072),(.128,.110),(.154,.132),(.17,.129),(.17,0)],"burnt-orange-flat","cast-aluminium-painted",1.30)
    for i in range(6):
        a,b=i*math.tau/6,(i+1)*math.tau/6
        mid=(a+b)/2
        worldUp=(0,1,0);along=(-math.sin(mid),0,math.cos(mid));radial=(math.cos(mid),0,math.sin(mid))
        stages=[]
        for y,r in [(3.825,.121),(4.245,.194)]:
            center=(r*.866*math.cos(mid),y,r*.866*math.sin(mid))
            stages.append(f.section("lantern",center,r*.5,.003,14,along,radial))
        f._loft("glazed-pane-"+str(i),"lantern",stages,"cream" if i!=2 else "mustard-flat","polycarbonate-yellowed" if i!=2 else "polycarbonate-new",1.34,"body",kit.VIEWS,True,{})
        f.path("mullion-"+str(i),"lantern",[(.12*math.cos(a),3.825,.12*math.sin(a),.007),(.195*math.cos(a),4.245,.195*math.sin(a),.009)],"teal-flat","cast-aluminium-painted",1.37)
    f.turned("led-module","lantern",[(.526,0),(.526,.046),(.542,.060),(.562,.057),(.562,0)],"mustard-flat","led-heatsink",1.32)
    f.turned("roof-and-finial","lantern",[(.586,0),(.586,.192),(.603,.201),(.617,.245),(.633,.238),(.655,.199),(.711,.119),(.769,.066),(.793,.070),(.815,.046),(.837,.040),(.854,.047),(.869,.029),(.895,.019),(.920,.036),(.946,.029),(.967,.014),(.985,0)],"teal-flat","cast-aluminium-painted",1.41)
    if marks:
        f.orb("paper-remnant","column",(.097,.582,-.047),(.009,.025,.014),"cream","sticker-paper",1.24)
        f.path("spray-tag","column",[(.105,.45,.018,.004),(.108,.48,0,.004),(.108,.45,-.012,.004),(.104,.478,-.026,.004)],"mustard-flat","spray-paint",1.25)
    ch=decisions(("Heritage park lantern with six splayed panes and a pointed acorn finial.","Historische Parkleuchte mit sechs ausgestellten Scheiben und spitzem Eichelknauf."),("The moulded base opens at its access door and tips at the hinged foot. One pane differs from the weathered glazing.","Der profilierte Sockel hat eine Wartungstür und ein Fußgelenk. Eine Scheibe hebt sich von der verwitterten Verglasung ab."),(f"{flutes} cast flutes on the base.",f"{flutes} Gussrippen am Sockel."),("Fine chalking of the paint is omitted.","Feine Auskreidung des Lacks entfällt."))
    f.write(ch,ch,{"en":"Used hinged park lantern.","de":"Gebrauchte Parkleuchte mit Kippgelenk."} if s==50 else None)
if __name__=="__main__":
    lantern(50,[(.052,.128),(.154,.114),(.725,.120),(.848,.093),(3.508,.055)],8,True)
    lantern(100,[(.052,.128),(.725,.120),(.848,.093),(3.508,.055)],6,True)
    lantern(200,[(.052,.128),(.725,.120),(3.508,.055)],4,False)
    lantern(500,[(.052,.128),(.725,.120)],0,False)
