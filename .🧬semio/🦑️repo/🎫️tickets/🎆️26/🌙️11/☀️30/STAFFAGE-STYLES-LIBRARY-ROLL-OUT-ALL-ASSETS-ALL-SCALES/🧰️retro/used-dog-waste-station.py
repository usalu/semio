"""🐕 Dog-bag dispenser and lidded litter bin mounted below a pictogram sign."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-46-study"
def station(s,clamps,icon,ears):
    f=Fig("used-dog-waste-station","🪑️objects/used-dog-waste-station",s,pen={50:.013,100:.010,200:.007,500:.005}[s])
    def box(tag,bone,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,bone,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,14),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,14)],c,m,order,zc=(z1+z0)/2)
    box("socket","footing",-.15,.15,-.6,-.029,-.15,.15,"cream","concrete-weathered",1.01)
    f.stack("footing-head","footing",[(-.030,0,.150,.150,12),(.02,0,.099,.098,8)],"mustard-flat","concrete-weathered",1.04)
    box("galvanised-pole","post",-.030,.030,-.50,1.93,-.030,.030,"burnt-orange-flat","steel-galvanised",1.08)
    box("post-cap","post",-.032,.032,1.93,1.94,-.032,.032,"brown-black","steel-corroded",1.10)
    box("sign","sign",.034,.037,1.66,1.91,-.15,.15,"mustard-flat","aluminium-sign",1.22)
    if icon:
        f.orb("pictogram-body","sign",(.038,1.780,0),(.002,.023,.056),"brown-black","aluminium-sign",1.25)
        f.orb("pictogram-head","sign",(.038,1.807,.062),(.002,.023,.028),"brown-black","aluminium-sign",1.25)
        for k,z in enumerate([-.037,.034]):
            f.path("pictogram-leg-"+str(k),"sign",[(.039,1.778,z,.006),(.039,1.737,z+.009,.006)],"brown-black","aluminium-sign",1.25)
        f.path("pictogram-tail","sign",[(.039,1.78,-.047,.005),(.039,1.805,-.073,.005),(.039,1.818,-.070,.005)],"brown-black","aluminium-sign",1.26)
    for k,y in enumerate(clamps):
        b="bin" if y<1 else "dispenser" if y<1.6 else "sign"
        box("clamp-"+str(k),b,-.035,.037,y,y+.013,-.034,.034,"brown-black","steel-galvanised",1.14)
    for tag,bone,xa,xb,lo,hi,wide in [("dispenser","dispenser",.035,.165,1.05,1.350,.120),("litter-bin","bin",.035,.265,.400,.860,.155)]:
        box(tag+"-back",bone,xa,xa+.006,lo,hi,-wide,wide,"teal-flat","steel-powder-green",1.32)
        box(tag+"-floor",bone,xa,xb,lo,lo+.005,-wide,wide,"burnt-orange-flat","steel-corroded",1.35)
        for i,z in enumerate([-wide+.003,wide-.003]):
            box(tag+"-cheek-"+str(i),bone,xa,xb,lo,hi,z-.003,z+.003,"teal-flat","steel-powder-green",1.38)
    box("dispenser-face","dispenser",.159,.165,1.062,1.349,-.119,.119,"teal-flat","steel-powder-green",1.42)
    box("swinging-top","dispenser-lid",.034,.171,1.349,1.360,-.124,.124,"mustard-flat","steel-powder-green",1.47)
    f.path("spare-roll","bag-roll",[(.100,1.22,-.100,.034),(.100,1.22,.100,.034)],"brown-black","bag-film-roll",1.40)
    box("bag-tail","bag-tab",.137,.139,1.010,1.221,-.060,.060,"brown-black","bag-film-roll",1.39)
    box("bin-front-lower","bin",.260,.265,.401,.693,-.155,.155,"teal-flat","steel-powder-green",1.44)
    box("bin-front-upper","bin",.260,.265,.814,.860,-.155,.155,"teal-flat","steel-powder-green",1.44)
    for i,z in enumerate([-.134,.134]):
        box("bin-opening-jamb-"+str(i),"bin",.260,.265,.691,.815,z-.020,z+.020,"teal-flat","steel-powder-green",1.44)
    box("throw-flap","throw-flap",.251,.254,.694,.812,-.115,.115,"brown-black","steel-corroded",1.43)
    box("bin-hood","bin-hood",.035,.270,.860,.873,-.1585,.1585,"mustard-flat","steel-powder-green",1.48)
    f.orb("bin-lock","bin-hood",(.271,.856,0),(.007,.009,.009),"brown-black","steel-galvanised",1.49)
    f.stack("discarded-bag","left-bag",[(.020,.088,.046,.034,3),(.043,.090,.059,.044,3),(.077,.085,.044,.036,2),(.096,.089,.013,.012,2)],"brown-black","filled-bag",1.54,zc=.080)
    if ears:
        for i,z in enumerate([.067,.095]):
            f.path("bag-tie-"+str(i),"left-bag",[(.089,.091,.080,.004),(.091,.109,z,.005)],"burnt-orange-flat","filled-bag",1.55)
    ch=decisions(("Dog waste station with a bag roll above a hooded bin.","Hundekotstation mit Beutelrolle über einem Abfallbehälter mit Haube."),("Gold lids and sign contrast with the teal steel boxes and dark throw flap.","Goldene Deckel und Schild heben sich von den petrolfarbenen Stahlkästen und der dunklen Einwurfklappe ab."),(f"{len(clamps)} mounting clamps.",f"{len(clamps)} Halteschellen."),("Small fastener threads are omitted.","Kleine Schraubengewinde entfallen."))
    f.write(ch,ch,{"en":"Used dog waste station.","de":"Gebrauchte Hundekotstation."} if s==50 else None)
if __name__=="__main__":
    station(50,[.45,.78,1.09,1.29,1.69,1.86],True,True)
    station(100,[.45,.78,1.09,1.29,1.76],True,True)
    station(200,[.60,1.18,1.76],True,False)
    station(500,[.60,1.18],False,False)
