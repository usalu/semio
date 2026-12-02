"""👞 Narrow three-flap shoe cabinet with tipped internal trays and individual pulls."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-39-study"

def rack(s,ticks,cheeks,fold):
    f=Fig("used-shoe-cabinet","🛋️furniture/used-shoe-cabinet",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.slab("floor-pad","blanket",[(-.030,0),(.570,0),(.570,.015),(-.030,.015)],-.450,.450,"teal-flat","polyester-nonwoven",1.82)
    f.slab("hardboard-back","carcass",[(0,.075),(.003,.075),(.003,1.465),(0,1.465)],-.400,.400,"burnt-orange-flat","hdf-back",2.01)
    for i,z in enumerate([-.392,.392]):
        f.slab("narrow-stile-"+str(i),"carcass",[(.003,.015),(.154,.015),(.154,1.449),(.003,1.449)],z-.008,z+.008,"mustard-flat","chipboard-foil",2.30)
    for i,y in enumerate([.075,.5255,.9835,1.449]):
        f.slab("fixed-shelf-"+str(i),"carcass",[(.003,y),(.170 if i==3 else .154,y),(.170 if i==3 else .154,y+.016),(.003,y+.016)],-.400 if i==3 else -.384,.400 if i==3 else .384,"burnt-orange-flat","chipboard-foil",2.31 if i==3 else 2.08)
    f.slab("recessed-plinth","carcass",[(.138,.015),(.154,.015),(.154,.075),(.138,.075)],-.384,.384,"brown-black","chipboard-foil",2.10)
    f.slab("anti-tip-tab","carcass",[(0,1.464),(.040,1.464),(.039,1.490),(.004,1.490)],-.313,-.287,"teal-flat","zinc-plated-steel",2.11)
    for i,y in enumerate([.077,.535,.993],1):
        bone="flap-"+str(i)
        f.slab("tipping-front-"+str(i),bone,[(.154,y),(.167,y),(.170,y+.003),(.170,y+.451),(.166,y+.455),(.154,y+.455)],-.398,.398,"mustard-flat" if i!=2 else "burnt-orange-flat","chipboard-foil",2.18)
        f.slab("tilted-tray-"+str(i),bone,[(.032,y+.218),(.038,y+.225),(.154,y+.024),(.147,y+.015)],-.366,.366,"cream","chipboard-foil",2.13)
        for k,z in enumerate([-.372,.372]):
            f.slab(f"tray-cheek-{i}-{k}",bone,[(.040,y+.225),(.146,y+.036),(.154,y+.038),(.154,y+.370),(.105,y+.353)],z-.006,z+.006,"teal-flat","chipboard-foil",2.14)
            if cheeks:f.orb(f"pivot-{i}-{k}",bone,(.144,y+.046,z),(.009,.009,.009),"brown-black","zinc-plated-steel",2.19,steps=8)
        metal="brushed-steel" if i==2 else "aluminium-handle"
        f.path("pull-"+str(i),bone,[(.190,y+.415,-.092,.005),(.190,y+.415,.092,.005)],"cream",metal,2.28,slender=True)
        for k,z in enumerate([-.092,.092]):f.path(f"pull-mount-{i}-{k}",bone,[(.170,y+.415,z,.005),(.190,y+.415,z,.005)],"cream",metal,2.27,slender=True)
    for k,(y,z) in enumerate(ticks):
        f.path("surface-scratch-"+str(k),"flap-2",[(.1705,y,z,.002),(.1705,y+.008,z+.026,.002)],"cream","chipboard-foil",2.30,slender=True)
    if fold:f.slab("folded-pad-edge","blanket",[(.532,.015),(.570,.015),(.570,.019),(.532,.019)],-.450,.450,"cream","polyester-nonwoven",1.85)
    ch=decisions(("Tall, shallow shoe cabinet with three independent tip-out trays.","Hoher schmaler Schuhschrank mit drei unabhängigen Kippfächern."),("Each hinged front carries a slanted shelf bounded by two triangular cheeks.","Jede Klappfront trägt einen schrägen Boden zwischen zwei dreieckigen Wangen."),("The central rust-coloured flap has a replacement steel pull.","Die rostfarbene mittlere Klappe hat einen ausgetauschten Stahlgriff."),("Fine foil texture is omitted.","Die feine Folienstruktur entfällt."))
    f.write(ch,ch,{"en":"Reclaimed three-tier tip-out shoe cabinet.","de":"Wiederverwendeter dreifächriger Schuhkipper."} if s==50 else None)

if __name__=="__main__":
    rack(50,[(.614,.273),(.626,.278),(.823,-.312)],True,True)
    rack(100,[(.619,.274),(.823,-.312)],True,False)
    rack(200,[(.619,.274)],False,False)
    rack(500,[],False,False)
