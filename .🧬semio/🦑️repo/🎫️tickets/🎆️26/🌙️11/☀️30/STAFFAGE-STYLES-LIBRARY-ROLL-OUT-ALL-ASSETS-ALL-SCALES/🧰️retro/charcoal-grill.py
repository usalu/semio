"""🍖 Wheeled enamel kettle grill with hollow shells, loose cooking grate and charcoal."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-41-study"

def kettle(s,bars,coals,spokes):
    f=Fig("charcoal-grill","🪑️objects/charcoal-grill",s,pen={50:.023,100:.017,200:.013,500:.009}[s])
    def spun(tag,b,profile,c,m,order):
        ox,oy,oz=f.rest[b]["o"]
        f.shape(kit.VIEWS,{**f.base(tag,b,c,order,"body"),"kind":"poly","points":kit.pts([(r-ox,y-oy) for y,r in profile]),"closed":True,"solid":{"kind":"revolved","axisBone":b,"axis":"v","axisX":-ox,"mirror":True}})
        q=[(y-oy,r) for y,r in profile]
        if q[0][1] and q[-1][1]:q.append(q[0])
        f.solid(tag,"revolve",b,c,m,"body",{"profile":kit.pts(q),"axis":[0,1,0],"origin":[-ox,0,0]})
    for tag,base,top in [("front",(.298,.010,0),(.198,.545,0)),("left",(-.145,.052,.252),(-.097,.545,.171)),("right",(-.145,.052,-.252),(-.097,.545,-.171))]:
        f.path("tripod-"+tag,"bowl",[(*base,.012),(*top,.012)],"mustard-flat","alu-cast",2.01,slender=True)
    f.stack("front-foot","bowl",[(0,.297,.017,.017,3),(.017,.296,.016,.016,3)],"brown-black","steel-black",2.04)
    for k,z in enumerate([-.284,.284]):
        f.wheel("wheel-"+str(k),"wheels",.076,0,z-.021,z+.021,"brown-black","steel-black",2.04)
        f.wheel("coloured-hub-"+str(k),"wheels",.040,0,z-.022,z+.022,"burnt-orange-flat","alu-cast",2.06)
        if spokes:
            for n,a in enumerate([0,60,120]):
                t=math.radians(a);dx,dy=.056*math.cos(t),.056*math.sin(t)
                f.path(f"spoke-{k}-{n}","wheels",[(-.143-dx,.076-dy,z+math.copysign(.022,z),.003),(-.143+dx,.076+dy,z+math.copysign(.022,z),.003)],"cream","alu-cast",2.09,slender=True)
    f.path("wheel-axle","wheels",[(-.143,.076,-.294,.010),(-.143,.076,.294,.010)],"teal-flat","steel-black",2.01,slender=True)
    for k,z in enumerate([-.219,.219]):
        f.path("low-tie-"+str(k),"bowl",[(.275,.114,0,.005),(-.132,.111,z,.005)],"teal-flat","chrome-steel",2.03,slender=True)
    spun("ash-catcher","bowl",[(.385,0),(.385,.093),(.391,.128),(.410,.154),(.418,.156),(.418,.150),(.398,.123),(.392,.090),(.392,0)],"mustard-flat","alu-cast",2.11)
    spun("enamel-bowl","bowl",[(.480,0),(.480,.035),(.499,.100),(.535,.165),(.590,.221),(.651,.260),(.700,.282),(.738,.289),(.738,.282),(.701,.276),(.651,.253),(.591,.213),(.539,.159),(.506,.097),(.488,.032),(.488,0)],"teal-flat","enamel-steel",2.17)
    spun("bowl-bead","bowl",[(.732,.283),(.734,.292),(.741,.293),(.743,.284)],"cream","chrome-steel",2.19)
    for k,z in enumerate([-.322,.322]):
        f.path("side-grip-"+str(k),"bowl",[(-.065,.705,z,.013),(.065,.705,z,.013)],"burnt-orange-flat","wood-handle",2.26,slender=True)
        for j,x in enumerate([-.046,.046]):
            f.path(f"side-mount-{k}-{j}","bowl",[(x,.688,math.copysign(.270,z),.005),(x,.705,z,.005)],"cream","chrome-steel",2.20,slender=True)
    f.stack("fuel-bed","charcoal",[(.578,0,.133,.133,2),(.597,0,.191,.191,2),(.614,0,.169,.169,2)],"brown-black","charcoal",2.13)
    for k,(x,z) in enumerate(coals):f.orb("briquette-"+str(k),"charcoal",(x,.620,z),(.028,.014,.022),"burnt-orange-flat" if k%4==0 else "brown-black","charcoal",2.14,steps=8)
    spun("grate-ring","grate",[(.696,.268),(.696,.275),(.700,.277),(.704,.273),(.704,.268)],"cream","chrome-steel",2.16)
    for k,z in enumerate(bars):
        span=math.sqrt(.270**2-z*z)
        f.path("grid-wire-"+str(k),"grate",[(-span,.700,z,.0025),(span,.700,z,.0025)],"cream","chrome-steel",2.16,slender=True)
    spun("enamel-lid","lid",[(.744,.284),(.749,.289),(.793,.278),(.850,.249),(.901,.207),(.945,.149),(.973,.078),(.982,.031),(.982,0),(.975,0),(.975,.029),(.966,.076),(.939,.145),(.895,.203),(.845,.244),(.788,.272),(.744,.278)],"burnt-orange-flat","enamel-steel",2.25)
    for i,z in enumerate([-.057,.057]):
        f.path("lid-bracket-"+str(i),"lid",[(0,.973,z,.006),(0,1.019,z,.006)],"cream","chrome-steel",2.29,slender=True)
    f.path("lid-grip","lid",[(0,1.021,-.078,.011),(0,1.021,.078,.011)],"mustard-flat","wood-handle",2.31,slender=True)
    f.orb("vent-dial","lid-vent",(-.116,.954,0),(.046,.010,.043),"cream","alu-cast",2.28,steps=10)
    f.orb("damper-control","ash-damper",(.106,.449,0),(.020,.009,.012),"burnt-orange-flat","wood-handle",2.15,steps=8)
    ch=decisions(("Wheeled kettle grill with separate enamel lid and bowl, grate and charcoal bed.","Kugelgrill auf Rädern mit getrenntem Emailledeckel und Kessel, Rost und Kohlebett."),("Two handle brackets carry the lid above the bowl; the tripod stands on two wheels and a shoe.","Zwei Griffbügel tragen den Deckel; das Dreibein steht auf zwei Rädern und einem Fuß."),(f"{len(bars)} grate bars and {len(coals)} distinct briquettes.",f"{len(bars)} Roststäbe und {len(coals)} einzelne Briketts."),("Fine enamel speckle is omitted.","Feine Emailleflecken entfallen."))
    f.write(ch,ch,{"en":"Two-wheel enamel kettle grill with a loose lid.","de":"Zweirädriger Emaille-Kugelgrill mit losem Deckel."} if s==50 else None)

if __name__=="__main__":
    kettle(50,[-.246,-.207,-.166,-.125,-.083,-.041,0,.041,.083,.125,.166,.207,.246],[(-.105,-.077),(-.036,-.104),(.045,-.099),(.107,-.048),(-.119,.002),(-.049,-.003),(.031,.005),(.097,.066),(-.065,.082),(.016,.099)],True)
    kettle(100,[-.231,-.169,-.104,-.041,.025,.092,.159,.229],[(-.102,-.068),(-.031,-.102),(.071,-.069),(-.105,.027),(-.007,.010),(.094,.063),(-.031,.095)],True)
    kettle(200,[-.215,-.112,0,.112,.215],[(-.089,-.057),(.062,-.064),(-.045,.060),(.067,.058)],False)
    kettle(500,[-.160,0,.160],[(-.068,-.037),(.068,.041)],False)
