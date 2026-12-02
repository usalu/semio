"""📺 Low television sideboard with independent drop fronts and packed centre drawer."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-39-study"

def lowboard(s,tapes,label,runners):
    f=Fig("used-tv-sideboard","🛋️furniture/used-tv-sideboard",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    for i,(x,z) in enumerate([(x,z) for x in [.044,.344] for z in [-.875,-.295,.295,.875]]):
        f.stack("pad-"+str(i),"carcass",[(0,x,.020,.020,4),(.025,x,.019,.019,4)],"brown-black","pp-feet",1.94,zc=z)
    f.slab("rear-panel","carcass",[(0,.025),(.003,.025),(.003,.434),(0,.434)],-.900,.900,"burnt-orange-flat","hdf-back",2.01)
    for k,z in enumerate([-.892,-.2973,.2973,.892]):
        f.slab("upright-"+str(k),"carcass",[(.003,.025),(.384,.025),(.384,.434),(.003,.434)],z-.008,z+.008,"mustard-flat","chipboard-yellowed-foil",2.23 if k in [0,3] else 2.06)
    for b,y,z0,z1,end in [("bottom",.025,-.884,.884,.384),("centre-shelf",.185,-.289,.289,.384),("top",.434,-.900,.900,.400)]:
        f.slab(b,"carcass",[(.001,y),(end-.003,y),(end,y+.003),(end,y+.016),(.001,y+.016)],z0,z1,"mustard-flat" if b=="top" else "cream","chipboard-yellowed-foil" if b=="top" else "chipboard-white-foil",2.29 if b=="top" else 2.08)
    for tag,z0,z1,c in [("l",.299,.897,"teal-flat"),("r",-.897,-.299,"burnt-orange-flat")]:
        b="flap-"+tag
        f.slab("drop-front-"+tag,b,[(.384,.041),(.397,.041),(.400,.045),(.400,.429),(.397,.433),(.384,.433)],z0,z1,c,"chipboard-white-foil",2.19)
        mid=(z0+z1)/2
        f.path("aluminium-pull-"+tag,b,[(.422,.395,mid-.073,.006),(.422,.395,mid+.073,.006)],"cream","aluminium-handle",2.25,slender=True)
        for i,z in enumerate([mid-.073,mid+.073]):f.path(f"pull-mount-{tag}-{i}",b,[(.399,.395,z,.006),(.422,.395,z,.006)],"cream","aluminium-handle",2.24,slender=True)
    f.slab("central-drawer-face","drawer",[(.384,.0415),(.400,.0415),(.400,.1835),(.384,.1835)],-.2975,.2975,"mustard-flat","chipboard-yellowed-foil",2.20)
    f.slab("drawer-bottom","drawer",[(.045,.056),(.385,.056),(.385,.063),(.045,.063)],-.281,.281,"cream","chipboard-white-foil",2.11)
    for i,z in enumerate([-.279,.279]):
        f.slab("drawer-side-"+str(i),"drawer",[(.045,.063),(.385,.063),(.385,.161),(.045,.161)],z-.005,z+.005,"cream","chipboard-white-foil",2.13)
        if runners:f.path("drawer-runner-"+str(i),"carcass",[(.069,.077,z,.004),(.365,.077,z,.004)],"teal-flat","steel-runner",2.14,slender=True)
    f.orb("replacement-knob","drawer",(.413,.1125,0),(.012,.015,.015),"burnt-orange-flat","beech-knob",2.29,steps=10)
    for i,(z,w) in enumerate(tapes):
        b="flap-l" if z>0 else "flap-r"
        f.slab("taped-top-"+str(i),"carcass",[(.300,.449),(.401,.449),(.401,.451),(.300,.451)],z-w,z+w,"cream","packing-tape",2.31)
        f.slab("secured-front-"+str(i),b,[(.399,.335),(.401,.335),(.401,.431),(.399,.431)],z-w,z+w,"cream","packing-tape",2.30)
    if label:f.slab("price-label","carcass",[(.310,.450),(.370,.450),(.370,.451),(.310,.451)],.420,.480,"cream","paper-label",2.34)
    ch=decisions(("Low three-bay television sideboard with drop fronts and a central drawer.","Niedriges dreiteiliges TV-Möbel mit Klappfronten und mittlerer Schublade."),("Open central equipment shelf separates the top and the short drawer front.","Das offene mittlere Gerätefach trennt die Deckplatte von der niedrigen Schubladenfront."),(f"{len(tapes)} pieces of packing tape secure the two end bays.",f"{len(tapes)} Packbandstreifen sichern die äußeren Fächer."),("Fine foil discolouration is consolidated into colour fields.","Feine Folienverfärbungen sind zu Farbflächen zusammengefasst."))
    f.write(ch,ch,{"en":"Low reclaimed TV sideboard with a wooden drawer knob.","de":"Wiederverwendetes niedriges TV-Möbel mit Holzknopf an der Schublade."} if s==50 else None)

if __name__=="__main__":
    lowboard(50,[(.805,.025),(-.810,.022)],True,True)
    lowboard(100,[(.805,.025),(-.810,.022)],True,False)
    lowboard(200,[(.805,.025)],False,False)
    lowboard(500,[],False,False)
