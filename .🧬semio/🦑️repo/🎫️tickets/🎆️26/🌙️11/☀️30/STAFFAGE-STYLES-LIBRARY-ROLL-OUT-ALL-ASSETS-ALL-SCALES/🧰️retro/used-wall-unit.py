"""📺 Three oak-decor wall sections with linen doors, a drop-front bar and television niche."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-40-study"

def schrankwand(s,lights,beads,stays):
    f=Fig("used-wall-unit","🛋️furniture/used-wall-unit",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    for i,(tag,z0,z1) in enumerate([("linen",.450,1.350),("centre",-.450,.450),("tv",-1.350,-.450)]):
        b=tag+"-body"
        f.slab("moving-pad-"+tag,"blankets",[(-.030,0),(.530,0),(.530,.012),(-.030,.012)],z0+.001,z1-.001,"teal-flat","moving-blanket",1.82)
        f.slab("back-"+tag,b,[(0,.092),(.011,.092),(.011,1.952),(0,1.952)],z0,z1,"burnt-orange-flat","hardboard",2.01)
        for k,z in enumerate([z0+.0095,z1-.0095]):
            f.slab(f"side-{tag}-{k}",b,[(0,.012),(.480,.012),(.480,1.952),(0,1.952)],z-.0095,z+.0095,"mustard-flat","oak-decor-chipboard",2.33)
        f.slab("plinth-"+tag,b,[(.433,.012),(.451,.012),(.451,.092),(.433,.092)],z0+.019,z1-.019,"brown-black","oak-decor-chipboard",2.10)
        levels={"linen":[.092,.472,.832,1.192,1.552],"centre":[.092,.452,.667,.872,1.232,1.582],"tv":[.092,.442,.792,1.362,1.635]}[tag]
        for j,y in enumerate(levels):
            glass=tag=="centre" and j in [2,4,5]
            f.slab(f"shelf-{tag}-{j}",b,[(.012,y),(.477,y),(.477,y+(.006 if glass else .019)),(.012,y+(.006 if glass else .019))],z0+.019,z1-.019,"teal-flat" if glass else "cream","float-glass" if glass else "oak-decor-chipboard",2.13)
        f.slab("top-"+tag,b,[(.011,1.933),(.480,1.933),(.480,1.952),(.011,1.952)],z0+.019,z1-.019,"mustard-flat","oak-decor-chipboard",2.45)
        f.slab("moulded-cornice-"+tag,b,[(.460,1.952),(.510,1.952),(.512,1.970),(.526,1.983),(.530,2.012),(.460,2.012)],z0,z1,"burnt-orange-flat","oak-decor-mdf",2.46)
    for bone,z0,z1,y0,y1,knob in [("linen-door-p",.9015,1.3485,.094,1.950,.9415),("linen-door-m",.4515,.8985,.094,1.950,.8585),("centre-door-p",.0015,.4485,.872,1.950,.031),("centre-door-m",-.4485,-.0015,.872,1.950,-.031),("tv-door-lp",-.8985,-.4515,.094,.801,-.8585),("tv-door-lm",-1.3485,-.9015,.094,.801,-.9415),("tv-door-up",-.8985,-.4515,1.373,1.950,-.8585),("tv-door-um",-1.3485,-.9015,1.373,1.950,-.9415)]:
        glass=bone.startswith("centre")
        f.slab("front-"+bone,bone,[(.481,y0),(.492,y0),(.492,y1),(.481,y1)],z0,z1,"burnt-orange-flat" if glass else "mustard-flat","oak-decor-mdf",2.20)
        if glass:
            f.slab("glass-"+bone,bone,[(.492,y0+.055),(.494,y0+.055),(.494,y1-.055),(.492,y1-.055)],z0+.055,z1-.055,"teal-flat","float-glass",2.23)
            if lights:
                for j,y in enumerate(lights):
                    f.slab(f"glint-{bone}-{j}",bone,[(.494,y),(.495,y),(.495,y+.009),(.494,y+.009)],z0+.120,z1-.115,"cream","float-glass",2.24)
        elif beads:
            for k,z in enumerate([z0+.042,z1-.042]):
                f.slab(f"moulding-{bone}-{k}",bone,[(.492,y0+.050),(.498,y0+.050),(.498,y1-.050),(.492,y1-.050)],z-.004,z+.004,"burnt-orange-flat","oak-decor-mdf",2.23)
        h=1.112 if glass else (y0+y1)/2
        f.orb("knob-"+bone,bone,(.512,h,knob),(.013,.015,.015),"brown-black","beech-knob",2.30,steps=8)
    f.slab("bar-mirror","centre-body",[(.012,.471),(.016,.471),(.016,.872),(.012,.872)],-.431,.431,"teal-flat","mirror-glass",2.08)
    for bone,y0,y1,c in [("flap",.452,.869,"burnt-orange-flat"),("drawer-1",.094,.270,"mustard-flat"),("drawer-2",.273,.449,"burnt-orange-flat")]:
        f.slab("central-front-"+bone,bone,[(.481,y0),(.493,y0),(.493,y1),(.481,y1)],-.4485,.4485,c,"oak-decor-mdf",2.20)
        if bone=="flap":
            f.orb("bar-knob",bone,(.512,.844,0),(.013,.015,.015),"brown-black","beech-knob",2.30,steps=8)
        else:
            f.slab("tray-"+bone,bone,[(.060,y0+.018),(.481,y0+.018),(.481,y0+.024),(.060,y0+.024)],-.418,.418,"cream","hardboard",2.12)
            for k,z in enumerate([-.242,.242]):f.orb(bone+"-knob-"+str(k),bone,(.511,y0+.107,z),(.013,.014,.014),"cream" if bone=="drawer-2" and k==1 else "brown-black","chrome-steel" if bone=="drawer-2" and k==1 else "beech-knob",2.30,steps=8)
    if stays:
        for i,z in enumerate([-.424,.424]):f.path("bar-stay-"+str(i),"stay-m" if z<0 else "stay-p",[(.052,.599,z,.004),(.482,.652,z,.004)],"cream","zinc-plated-steel",2.17,slender=True)
    ch=decisions(("Oak-decor wall unit with a linen cupboard, glazed display above a drop bar, and an open television niche.","Wohnwand im Eichendekor mit Wäscheschrank, Vitrine über Klappbar und offenem Fernseherfach."),("Three independent carcasses and their doors, drawers and bar flap follow the existing rig.","Drei eigenständige Korpusse mit Türen, Schubladen und Barklappe folgen der vorhandenen Kinematik."),("A continuous stepped cornice unifies the three sections.","Ein durchgehendes gestuftes Kranzprofil verbindet die drei Elemente."),("Fine oak veneer grain is omitted.","Die feine Eichenmaserung entfällt."))
    f.write(ch,ch,{"en":"Reclaimed oak-decor wall unit with a mirrored drop bar.","de":"Wiederverwendete Wohnwand im Eichendekor mit verspiegelter Klappbar."} if s==50 else None)

if __name__=="__main__":
    schrankwand(50,[1.382,1.403,1.629],True,True)
    schrankwand(100,[1.398,1.619],True,True)
    schrankwand(200,[1.417],False,True)
    schrankwand(500,[],False,False)
