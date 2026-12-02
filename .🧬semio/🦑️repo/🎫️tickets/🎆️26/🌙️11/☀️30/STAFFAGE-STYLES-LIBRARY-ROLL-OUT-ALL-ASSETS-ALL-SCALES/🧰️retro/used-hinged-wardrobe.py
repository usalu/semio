"""🪞 Three-door wardrobe with inset centre mirror, mismatched fittings and moving pad."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-38-study"

def cabinet(s,glints,sticker,hardware):
    f=Fig("used-hinged-wardrobe","🛋️furniture/used-hinged-wardrobe",s,pen={50:.035,100:.025,200:.018,500:.013}[s])
    f.slab("moving-pad","blanket",[(.004,0),(1.496,0),(1.496,.012),(.004,.012)],-.240,.280,"teal-flat","moving-blanket",1.82)
    f.slab("hardboard-back","carcass",[(0,.072),(1.500,.072),(1.500,2.012),(0,2.012)],.287,.290,"burnt-orange-flat","hdf-back",2.01)
    for b,x0,x1,y0,y1 in [("side-l",0,.016,.012,2.012),("side-r",1.484,1.500,.012,2.012),("partition",.492,.508,.088,1.996),("top",.016,1.484,1.996,2.012),("bottom",.016,1.484,.072,.088)]:
        f.slab("board-"+b,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],-.250,.287,"mustard-flat","foil-chipboard",2.40 if b=="top" else 2.08)
    f.slab("kickboard","plinth",[(.016,.012),(1.484,.012),(1.484,.072),(.016,.072)],-.230,-.214,"brown-black","foil-chipboard",2.11)
    for i,y in enumerate([.452,.812,1.172,1.532,1.672],1):
        a,b=(.016,.492) if i<5 else (.508,1.484)
        bone=f"shelf-{i}" if i<5 else "hat-shelf"
        f.slab("interior-"+bone,bone,[(a,y),(b,y),(b,y+.016),(a,y+.016)],-.235,.285,"cream","foil-chipboard",2.13)
    f.path("clothes-rail","rail",[(.509,1.612,.020,.013),(1.483,1.612,.020,.013)],"teal-flat","chromed-steel",2.15,slender=True)
    for i,(l,r) in enumerate([(.0015,.4985),(.5015,.9985),(1.0015,1.4985)],1):
        b=f"door-{i}"
        f.slab("foil-front-"+str(i),b,[(l,.078),(l+.004,.074),(r-.004,.074),(r,.078),(r,2.006),(r-.004,2.010),(l+.004,2.010),(l,2.006)],-.266,-.250,"burnt-orange-flat" if i==2 else "mustard-flat","foil-chipboard",2.21)
    f.slab("rectangular-mirror","door-2",[(.5715,.318),(.5775,.312),(.9225,.312),(.9285,.318),(.9285,1.706),(.9225,1.712),(.5775,1.712),(.5715,1.706)],-.270,-.266,"teal-flat","mirror-glass",2.27)
    for i,(x,y,w) in enumerate(glints):
        f.slab("reflection-"+str(i),"door-2",[(x,y),(x+w,y),(x+w+.125,y+.199),(x+.125,y+.199)],-.2706,-.270,"cream","mirror-glass",2.30)
    f.orb("replacement-knob","door-1",(.4635,1.012,-.278),(.016,.016,.012),"burnt-orange-flat","beech-knob",2.35,steps=10)
    for i,x in [(2,.9635),(3,1.0365)]:
        b=f"door-{i}"
        f.path("pull-bar-"+str(i),b,[(x,.935,-.285,.005),(x,1.089,-.285,.005)],"cream","chromed-steel",2.36,slender=True)
        for k,y in enumerate([.935,1.089]):f.path(f"pull-post-{i}-{k}",b,[(x,y,-.265,.005),(x,y,-.285,.005)],"cream","chromed-steel",2.35,slender=True)
    f.slab("anti-tip-bracket","bracket",[(.720,2.012),(.780,2.012),(.780,2.042),(.720,2.042)],.283,.290,"teal-flat","zinc-steel",2.18)
    if sticker:f.slab("removal-label","side-r",[(1.499,1.112),(1.501,1.112),(1.501,1.172),(1.499,1.172)],.050,.130,"cream","foil-chipboard",2.32)
    if hardware:
        for i,x in enumerate([.015,.516,1.483]):
            f.orb("hinge-"+str(i),f"door-{i+1}",(x,1.697,-.245),(.009,.015,.007),"teal-flat","zinc-steel",2.19,steps=8)
    ch=decisions(("Three-door wardrobe with a teal mirror inset and a replacement wooden knob.","Dreitüriger Schrank mit petrolfarbener Spiegelfläche und ausgetauschtem Holzknopf."),("Four narrow shelves flank the broad hanging bay under its hat shelf.","Vier schmale Böden flankieren das breite Kleiderfach unter dem Hutboden."),(f"{len(glints)} highlights cross the central mirror.",f"{len(glints)} Lichtstreifen liegen auf dem mittleren Spiegel."),("Fine foil scratches are omitted.","Feine Kratzer im Foliendekor entfallen."))
    f.write(ch,ch,{"en":"Used hinged wardrobe with mirror and mismatched handles.","de":"Gebrauchter Drehtürenschrank mit Spiegel und unterschiedlichen Griffen."} if s==50 else None)

if __name__=="__main__":
    cabinet(50,[(.606,1.364,.020),(.637,1.364,.009),(.748,.481,.024)],True,True)
    cabinet(100,[(.605,1.364,.023),(.748,.481,.024)],True,False)
    cabinet(200,[(.614,1.310,.031)],False,False)
    cabinet(500,[],False,False)
