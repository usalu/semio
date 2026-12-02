"""🗄️ Four-drawer waxed pine chest with one white porcelain replacement pull."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-36-study"

def dresser(s,scratches,stitch,label):
    f=Fig("used-chest-of-drawers","🛋️furniture/used-chest-of-drawers",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    pine="pine-waxed-aged";fresh="pine-lacquered"
    f.slab("folded-blanket","blanket",[(-.050,.002),(-.045,0),(.445,0),(.450,.003),(.450,.013),(.444,.016),(-.044,.016),(-.050,.013)],-.450,.450,"teal-flat","moving-blanket",1.77)
    for j,z in enumerate(stitch):f.path("hem-stitch-"+str(j),"blanket",[(-.036,.016,z,.0015),(.130,.016,z+.014,.002),(.283,.016,z-.010,.002),(.438,.016,z+.002,.0015)],"cream","moving-blanket",1.84,slender=True)
    for k,z in enumerate([-.381,.381]):
        f.slab("side-standard-"+str(k),"carcass",[(.003,.016),(.390,.016),(.390,.844),(.003,.844)],z-.009,z+.009,"burnt-orange-flat",pine,2.13)
    for tag,x in [("front",.381),("rear",.014)]:
        f.slab("plinth-"+tag,"carcass",[(x-.009,.016),(x+.009,.016),(x+.009,.087),(x-.009,.087)],-.373,.373,"burnt-orange-flat",pine,2.17)
    f.slab("back-panel","carcass",[(.008,.082),(.015,.082),(.015,.844),(.008,.844)],-.374,.374,"brown-black","hardboard",2.08)
    for i,y in enumerate([.088,.276,.466,.656]):
        f.slab("drawer-divider-"+str(i),"carcass",[(.019,y),(.386,y),(.386,y+.016),(.019,y+.016)],-.371,.371,"mustard-flat",pine,2.22)
    f.slab("overhanging-top","carcass",[(0,.850),(.008,.844),(.394,.844),(.400,.850),(.400,.862),(.395,.866),(.005,.866),(0,.862)],-.400,.400,"mustard-flat",pine,2.39)
    for i,base in enumerate([.104,.294,.484,.674],1):
        b="drawer-"+str(i);y=base+.002;ink="mustard-flat" if i in [2,4] else "burnt-orange-flat"
        f.slab("panel-"+b,b,[(.372,y),(.388,y),(.390,y+.003),(.390,y+.163),(.387,y+.166),(.372,y+.166)],-.370,.370,ink,pine,2.32+i*.005)
        f.slab("floor-"+b,b,[(.036,y+.008),(.377,y+.008),(.377,y+.014),(.036,y+.014)],-.358,.358,"cream","hardboard",2.23)
        f.slab("rear-"+b,b,[(.032,y+.011),(.044,y+.011),(.044,y+.128),(.032,y+.128)],-.358,.358,"burnt-orange-flat",pine,2.24)
        for k,z in enumerate([-.352,.352]):f.slab(f"side-{b}-{k}",b,[(.042,y+.009),(.376,y+.009),(.376,y+.144),(.042,y+.144)],z-.006,z+.006,"mustard-flat",pine,2.25)
        for tag,z in [("l",.200),("r",-.200)]:
            china=i==3 and tag=="r";colour="cream" if china else "brown-black";mat="porcelain" if china else fresh
            f.path(f"turned-pull-{b}-{tag}",b,[(.388,y+.083,z,.007),(.400,y+.083,z,.008),(.410,y+.083,z,.016),(.419,y+.083,z,.010)],colour,mat,2.49,slender=True)
        for j,z in enumerate(scratches):
            f.path(f"grain-{b}-{j}",b,[(.391,y+.045,z-.047,.0013),(.391,y+.049,z-.005,.0019),(.391,y+.044,z+.061,.0011)],"cream",pine,2.43,slender=True)
    if label:
        f.slab("price-label","drawer-2",[(.390,.368),(.392,.368),(.392,.404),(.390,.404)],.286,.347,"cream",pine,2.53)
        f.path("price-ink","drawer-2",[(.393,.388,.297,.0015),(.393,.388,.333,.002)],"brown-black",pine,2.57,slender=True)
    ch=decisions(("Used pine chest with four sliding drawers and a mismatched porcelain knob.","Gebrauchte Kiefernkommode mit vier Schubladen und einem abweichenden Porzellanknopf."),("Eight pulls, a projecting lid and a folded moving blanket preserve the depot silhouette.","Acht Griffe, überstehende Platte und gefaltete Möbeldecke zeigen die Lagerform."),(f"{len(scratches)} grain strokes per drawer and {len(stitch)} blanket seams.",f"{len(scratches)} Maserungsstriche je Lade und {len(stitch)} Deckennähte."),("Concealed runners and dovetails are omitted.","Verdeckte Führungen und Zinkungen entfallen."))
    f.write(ch,ch,{"en":"Waxed pine chest with one white replacement knob.","de":"Gewachste Kiefernkommode mit weißem Ersatzknopf."} if s==50 else None)

if __name__=="__main__":
    dresser(50,[-.264,-.105,.075,.255],[-.424,-.385,.385,.424],True)
    dresser(100,[-.214,.182],[-.414,.414],True)
    dresser(200,[.144],[],True)
    dresser(500,[],[],False)
