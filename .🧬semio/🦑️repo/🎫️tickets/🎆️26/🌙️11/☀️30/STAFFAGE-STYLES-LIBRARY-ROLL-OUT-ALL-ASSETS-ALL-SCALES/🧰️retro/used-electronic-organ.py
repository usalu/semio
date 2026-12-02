"""🎹 Veneered spinet, offset keyboards, hinged cover, pedal assembly and a loose upholstered bench."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-60-study"
def organ(s,keyStep,grilleY,tabs,pedalZ,scuffs):
    f=Fig("used-electronic-organ","🔌️appliances/used-electronic-organ",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,x in enumerate([-.345,.010]):
        box("dolly-end-"+str(i),"dolly",x,x+.095,.100,.125,-.300,.300,"mustard-flat","dolly-beech",1.01)
        for j,z in enumerate([-.25,.25]):
            f.orb("dolly-wheel-"+str(i)+str(j),"dolly",(x+.047,.037,z),(.037,.037,.018),"brown-black","castor-rubber",1.01)
            box("castor-fork-"+str(i)+str(j),"dolly",x+.032,x+.062,.036,.105,z-.013,z+.013,"teal-flat","castor-steel",1.02)
    for i,z in enumerate([-.299,.247]):box("dolly-rail-"+str(i),"dolly",-.25,.01,.100,.125,z,z+.052,"mustard-flat","dolly-beech",1.02)
    for i,z in enumerate([-.550,.532]):
        f.slab("organ-cheek-"+str(i),"cabinet",[(-.275,.125),(.013,.125),(.030,.205),(.028,.716),(.275,.771),(.275,.863),(-.027,1.108),(-.275,1.108)],z,z+.018,"burnt-orange-flat","veneer-aged",1.23)
    box("back-panel","cabinet",-.275,-.264,.153,1.089,-.532,.532,"teal-flat","hardboard-aged",1.06)
    box("key-bed","cabinet",-.216,.275,.766,.808,-.530,.530,"mustard-flat","veneer-aged",1.17)
    box("top","cabinet",-.275,-.030,1.090,1.108,-.532,.532,"burnt-orange-flat","veneer-aged",1.23)
    box("speaker-baffle","cabinet",-.043,-.034,.162,.713,-.527,.527,"mustard-flat","veneer-aged",1.12)
    box("grille","cabinet",-.034,-.031,.185,.685,-.500,.500,"brown-black","grille-cloth",1.14)
    for i,y in enumerate(grilleY):f.path("grille-stripe-"+str(i),"cabinet",[(-.029,y,-.485,.002),(-.029,y,.485,.002)],"teal-flat","grille-cloth",1.15)
    for tag,x,y,z0 in [("lower",.115,.808,-.3873),("upper",.035,.908,-.2228)]:
        length=.150 if tag=="lower" else .135
        box(tag+"-manual","cabinet",x-.014,x+length,y-.017,y,z0-.015,z0+.625,"brown-black","key-frame-steel",1.16)
        for idx in range(0,26,keyStep):
            width=min(keyStep,26-idx)*.0235
            z=z0+idx*.0235
            if tag=="lower" and idx<=11<idx+keyStep:
                if idx<11:box(tag+"-bass-"+str(idx),"cabinet",x,x+length,y,y+.022,z,-.1298,"cream","key-acrylic-yellowed",1.18)
                box("playing-c","lower-key",x,x+length,y,y+.022,-.1288,-.1063,"cream","key-acrylic-yellowed",1.19)
                if idx+keyStep>12:box(tag+"-treble-"+str(idx),"cabinet",x,x+length,y,y+.022,-.1053,z+width-.001,"cream","key-acrylic-yellowed",1.18)
            else:box(tag+"-ivory-"+str(idx),"cabinet",x,x+length,y,y+.022,z,z+width-.001,"cream","key-acrylic-yellowed",1.18)
        for idx in range(25):
            if idx%7 in (0,1,3,4,5) and (keyStep==1 or idx%keyStep==0):
                z=z0+(idx+1)*.0235
                box(tag+"-sharp-"+str(idx),"cabinet",x,x+length*.62,y+.022,y+.032,z-.006,z+.006,"brown-black","key-black-aged",1.20)
    box("tab-panel","cabinet",-.008,.018,.956,1.027,-.476,.481,"teal-flat","panel-faded",1.16)
    for i,z in enumerate(tabs):box("rhythm-tab-"+str(i),"cabinet",.018,.027,.970,1.009,z,z+.023,"cream" if i%3 else "mustard-flat","panel-faded",1.18)
    f.slab("hinged-key-cover","key-cover",[(-.030,1.108),(.275,.860),(.283,.869),(-.022,1.1173)],-.531,.531,"burnt-orange-flat","veneer-aged",1.30)
    for i,z in enumerate(pedalZ):
        f.slab("pedal-key-"+str(i),"pedalboard",[(.009,.185),(.034,.185),(.034,.37),(.009,.354)],z-.016,z+.016,"mustard-flat","pedal-natural",1.16)
    box("pedal-rail","pedalboard",.002,.048,.161,.189,-.42,.08,"brown-black","pedal-beech",1.14)
    f.slab("swell-shoe","swell-pedal",[(-.022,.162),(.239,.204),(.248,.224),(-.019,.184)],.155,.250,"teal-flat","pedal-felt",1.17)
    for i,x in enumerate([.347,.590]):
        for j,z in enumerate([-.408,.313]):
            f.slab("bench-leg-"+str(i)+str(j),"bench",[(x,0),(x+.028,0),(x+.037,.522),(x-.003,.522)],z,z+.041,"burnt-orange-flat","bench-beech",1.21)
    box("bench-seat","bench",.330,.650,.520,.545,-.430,.370,"mustard-flat","bench-veneer",1.25)
    f.stack("bench-cushion","bench",[(.545,.490,.15,.39,10),(.568,.490,.149,.389,10),(.575,.490,.143,.383,9)],"teal-flat","bench-vinyl",1.26,zc=-.030)
    if scuffs:f.path("bench-rub","bench",[(.650,.531,-.391,.002),(.650,.533,-.348,.002),(.650,.530,-.314,.002)],"cream","bench-veneer",1.28)
    for shape in f.views["front"]:
        if shape["id"].startswith("bench-"):shape["z"]+=1
    ch=decisions(("Spinet organ on a dolly, with separate padded bench.","Spinettorgel auf Rollbrett mit separater gepolsterter Bank."),("Two offset manuals sit under a hinged wood cover above the grille and pedals.","Zwei versetzte Manuale liegen unter einem Holzdeckel über Gitter und Pedalen."),(f"Naturals are grouped in spans of {keyStep}.",f"Die Untertasten sind in Gruppen zu {keyStep} gefasst."),("Individual grille perforations are omitted.","Einzelne Gitterlöcher entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used double-manual electronic organ.","de":"Gebrauchte zweimanualige Elektronikorgel."} if s==50 else None)
if __name__=="__main__":
    organ(50,1,[.238,.289,.341,.392,.444,.496,.548,.599,.652],[-.390,-.350,-.310,-.270,-.230,-.190,.150,.190,.230,.270,.310,.350],[-.378,-.319,-.260,-.201,-.142,-.083,-.024,.035],True)
    organ(100,2,[.256,.336,.416,.496,.576,.650],[-.388,-.325,-.262,-.199,.150,.214,.278,.342],[-.378,-.319,-.260,-.201,-.142,-.083,-.024,.035],True)
    organ(200,3,[.288,.409,.529,.648],[-.385,-.300,-.215,.155,.245,.335],[-.373,-.292,-.209,-.127,-.046,.033],False)
    organ(500,5,[.302,.471,.636],[-.380,-.235,.163,.325],[-.369,-.237,-.103,.031],False)
