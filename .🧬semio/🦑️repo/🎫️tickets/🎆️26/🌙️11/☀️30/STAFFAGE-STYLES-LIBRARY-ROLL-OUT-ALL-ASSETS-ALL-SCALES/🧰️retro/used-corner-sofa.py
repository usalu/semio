"""🛋️ Disconnected sofa and chaise on separate depot blankets beside a tote of feet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-37-study"

def sectional(s,tufts,bind,handle):
    f=Fig("used-corner-sofa","🛋️furniture/used-corner-sofa",s,pen={50:.035,100:.025,200:.019,500:.014}[s])
    for b,x0,x1,z0,z1,h in [("blanket-main",-.125,1.675,-1.500,.500,.008),("blanket-chaise",1.825,2.725,-1.475,.525,.016)]:
        f.slab(b,b,[(x0,0),(x1,0),(x1,h),(x0,h)],z0,z1,"cream","moving-blanket",1.81)
    for b,lo,hi,z0,z1,y,a0,a1 in [("main",.180,1.650,-.475,.475,.008,0,.180),("chaise",1.800,2.570,-1.425,.475,.016,2.570,2.750)]:
        f.slab("sofa-box-"+b,b,[(lo,y),(hi,y),(hi,y+.195),(hi-.017,y+.200),(lo+.017,y+.200),(lo,y+.195)],z0,z1,"burnt-orange-flat","fabric-worn",2.01)
        f.slab("fixed-back-"+b,b,[(lo,y+.190),(hi,y+.190),(hi,y+.599),(hi-.023,y+.620),(lo+.021,y+.620),(lo,y+.600)],.300,.475,"teal-flat","fabric-worn",2.03)
        f.stack("outside-arm-"+b,b,[(y,(a0+a1)/2,.089,(z1-z0)/2,7),(y+.475,(a0+a1)/2,.090,(z1-z0)/2,7),(y+.508,(a0+a1)/2,.086,(z1-z0)/2-.006,6),(y+.520,(a0+a1)/2,.071,(z1-z0)/2-.018,5)],"teal-flat","fabric-worn",2.19,zc=(z0+z1)/2)
    for b,x,hx,z,hz,y in [("seat-1",.5475,.366,-.191,.284,.208),("seat-2",1.2825,.366,-.191,.284,.208),("chaise-seat",2.185,.384,-.666,.759,.216)]:
        f.stack("loose-"+b,b,[(y,x,hx-.022,hz-.017,5),(y+.022,x,hx,hz,6),(y+.113,x,hx,hz,6),(y+.140,x,hx-.024,hz-.021,5)],"mustard-flat","fabric-faded",2.21,zc=z)
        if bind:f.path("piped-front-"+b,b,[(x-hx+.022,y+.101,z-hz,.004),(x,y+.100,z-hz,.005),(x+hx-.022,y+.101,z-hz,.004)],"cream","fabric-faded",2.29,slender=True)
    for b,x,hx,y in [("back-1",.5475,.366,.208),("back-2",1.2825,.366,.208),("chaise-back",2.185,.384,.216)]:
        f.run("loose-"+b,b,[(x-hx,y+.282,.246,.109,4),(x-hx+.032,y+.276,.272,.126,5),(x,y+.275,.276,.130,5),(x+hx-.032,y+.276,.272,.126,5),(x+hx,y+.282,.246,.109,4)],"teal-flat","fabric-faded",2.24,zc=.225)
        for k,off in enumerate(tufts):
            f.orb(b+"-button-"+str(k),b,(x+off,y+.321,.099),(.015,.014,.006),"mustard-flat","fabric-worn",2.31,steps=8)
    f.slab("tote-floor","tote",[(.670,.008),(.930,.008),(.930,.014),(.670,.014)],-1.070,-.930,"burnt-orange-flat","pp-woven",2.05)
    for k,z in enumerate([-1.066,-.934]):
        f.slab("tote-wall-"+str(k),"tote",[(.670,.009),(.930,.009),(.916,.163),(.895,.168),(.702,.163)],z-.004,z+.004,"burnt-orange-flat","pp-woven",2.10)
    for i,(x,z) in enumerate([(x,z) for z in [-.970,-1.030] for x in [.709,.770,.830,.891]],1):
        f.stack("packed-foot-"+str(i),"foot-"+str(i),[(.010,x,.027,.027,4),(.021,x,.030,.030,4),(.107,x,.024,.024,4)],"mustard-flat","beech-lacquered",2.13,zc=z)
    if handle:
        f.path("webbing-handle","tote",[(.734,.152,-1.069,.004),(.751,.180,-1.062,.004),(.851,.180,-1.062,.004),(.865,.152,-1.069,.004)],"brown-black","pp-woven",2.27,slender=True)
    ch=decisions(("Two-seat section and detached chaise with eight feet packed in a tote.","Zweisitzermodul und separate Récamiere mit acht in einer Tasche verpackten Füßen."),("Separate moving blankets support the two upholstered modules.","Separate Umzugsdecken tragen die beiden Polstermodule."),("Faded mustard seats stand forward of a continuous row of teal back cushions.","Ausgeblichene senffarbene Sitze stehen vor durchgehend petrolfarbenen Rückenkissen."),("Individual fabric threads are omitted.","Einzelne Stofffäden entfallen."))
    f.write(ch,ch,{"en":"Separated corner sofa with its transport tote.","de":"Zerlegtes Ecksofa mit Transporttasche."} if s==50 else None)

if __name__=="__main__":
    sectional(50,[-.170,.170],True,True)
    sectional(100,[0],True,True)
    sectional(200,[0],False,False)
    sectional(500,[],False,False)
