"""🎹 Strapped 1970s upright piano on a felted dolly, with matching vinyl bench."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-50-study"
def upright(s,keygaps,sharps,strings,wear):
    f=Fig("used-upright-piano","🪑️objects/used-upright-piano",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,c,m,order)
    box("dolly-deck","dolly",.040,.520,.085,.106,-.70,.70,"burnt-orange-flat","birch-plywood",1.01)
    box("dolly-felt","dolly",.044,.516,.106,.113,-.696,.696,"teal-flat","needle-felt",1.05)
    for i,x in enumerate([.102,.467]):
        for j,z in enumerate([-.632,.632]):
            f.orb(f"dolly-wheel-{i}-{j}","dolly",(x,.035,z),(.035,.035,.014),"brown-black","polyurethane-castor",1.06)
            f.path(f"caster-fork-{i}-{j}","dolly",[(x,.035,z,.011),(x+.012,.085,z,.012)],"mustard-flat","galvanised-steel",1.07)
    side=[(0,.148),(.56,.148),(.583,.170),(.580,.196),(.412,.224),(.413,.737),(.586,.754),(.600,.783),(.600,.864),(.385,.883),(.365,.907),(.365,1.338),(0,1.338)]
    for j,z in enumerate([-.750,.725]):
        f.slab("walnut-side-"+str(j),"case",side,z,z+.025,"burnt-orange-flat","walnut-veneer-aged",1.31)
    box("soundboard","case",.033,.052,.194,1.282,-.719,.719,"mustard-flat","spruce-raw-aged",1.16)
    box("iron-harp","case",.067,.083,.23,1.260,-.70,.70,"burnt-orange-flat","cast-iron-frame",1.18)
    for i in range(strings):
        z=-.66+i*1.32/max(strings-1,1)
        f.path("string-"+str(i),"case",[(.092,.235,z*.80,.0015),(.092,1.261,z,.0015)],"cream","string-plane",1.20)
    for j,z in enumerate([-.525,-.171,.171,.525]):
        box("backpost-"+str(j),"case",0,.039,.159,1.325,z-.031,z+.031,"burnt-orange-flat","beech-solid",1.23)
    box("sill","case",.015,.554,.148,.173,-.725,.725,"burnt-orange-flat","beech-solid",1.27)
    box("knee-panel","case",.399,.420,.173,.753,-.725,.725,"teal-flat","walnut-veneer-aged",1.35)
    box("action","case",.131,.325,.758,1.090,-.679,.679,"mustard-flat","action-effective",1.26)
    box("keybed","case",.13,.600,.753,.793,-.725,.725,"brown-black","beech-multiplex",1.37)
    box("ivory-bank","case",.150,.584,.793,.835,-.6095,.6095,"cream","keytop-acrylic-yellowed",1.39)
    for j in keygaps:
        z=-.6095+j*1.219/52
        box("key-gap-"+str(j),"case",.413,.584,.835,.836,z-.0007,z+.0007,"brown-black","ebonised-sharps",1.41)
    for j in sharps:
        z=-.6095+j*1.219/52
        box("accidental-"+str(j),"case",.416,.516,.835,.850,z-.006,z+.006,"brown-black","ebonised-sharps",1.43)
    for j,z in enumerate([-.666,.666]):
        box("cheek-"+str(j),"case",.364,.599,.793,.872,z-.054,z+.054,"burnt-orange-flat","beech-solid",1.44)
    box("nameboard","case",.365,.424,.846,.903,-.725,.725,"mustard-flat","walnut-veneer-aged",1.46)
    box("upper-front","case",.340,.360,.903,1.338,-.725,.725,"burnt-orange-flat","walnut-veneer-aged",1.48)
    box("bleached-lid","lid",0,.375,1.338,1.363,-.750,.750,"mustard-flat","walnut-veneer-bleached",1.53)
    f.slab("key-cover","fallboard",[(.420,.858),(.563,.853),(.588,.827),(.597,.836),(.578,.871),(.420,.876)],-.6085,.6085,"teal-flat","walnut-veneer-aged",1.50)
    for j,(tag,z) in enumerate([("soft",-.12),("mute",0),("sustain",.12)]):
        b="pedal-"+tag
        f.path(b,b,[(.239,.202,z,.009),(.491,.204,z,.009),(.545,.201,z,.012),(.569,.198,z,.011)],"mustard-flat","brass-tarnished",1.39)
    for j,z in enumerate([-.751,.751]):
        box("webbing-side-"+str(j),"strap",.180,.230,.084,1.362,z-.001,z+.001,"teal-flat","polyester-webbing",1.57)
    for j,y in enumerate([.084,1.362]):
        box("webbing-span-"+str(j),"strap",.180,.230,y,y+.001,-.752,.752,"teal-flat","polyester-webbing",1.57)
    box("strap-ratchet","strap",.186,.224,.662,.735,-.777,-.751,"mustard-flat","ratchet-steel",1.59)
    for i,x in enumerate([.620,.904]):
        for j,z in enumerate([-.247,.247]):
            f.stack(f"bench-leg-{i}-{j}","bench",[(0,x,.020,.020,10),(.365,x,.026,.026,10)],"burnt-orange-flat","beech-stained",1.61,zc=z)
    box("bench-rail","bench",.597,.927,.365,.415,-.275,.275,"mustard-flat","beech-stained",1.64)
    f.stack("vinyl-seat","bench",[(.415,.762,.160,.275,9),(.457,.762,.160,.274,8),(.475,.762,.150,.263,7)],"teal-flat","vinyl-foam",1.66)
    if wear:
        for i,z in enumerate([-.19,-.156,-.120]):
            box("note-sticker-"+str(i),"case",.424,.425,.862,.875,z-.010,z+.010,"cream","keytop-acrylic-yellowed",1.50)
    ch=decisions(("Strapped walnut upright and vinyl bench on the depot floor.","Gegurtetes Nussbaumklavier und Vinylbank im Depot."),("The gold bleached lid and transport strap lift separately from the keyboard, upper frame and three brass pedals.","Der goldene ausgebleichte Deckel und der Transportgurt bewegen sich getrennt von Tastatur, Oberrahmen und drei Messingpedalen."),(f"{len(sharps)} individually modelled black keys.",f"{len(sharps)} einzeln modellierte Obertasten."),("Fine veneer crazing is omitted.","Feine Furnierrisse entfallen."))
    f.write(ch,ch,{"en":"Used upright piano on its transport dolly.","de":"Gebrauchtes Klavier auf dem Transportroller."} if s==50 else None)
if __name__=="__main__":
    black=[k for k in range(1,52) if (k-1)%7 in [0,2,3,5,6]]
    upright(50,range(1,52),black,24,True)
    upright(100,range(2,52,2),black,14,True)
    upright(200,range(4,52,4),black[::2],7,False)
    upright(500,range(7,52,7),black[::4],4,False)
