"""🗄️ Teak bedside cabinet on a moving blanket with faded lid and burn mark."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-35-study"

def teak(s,stitch,burn,grain):
    f=Fig("used-bedside-table","🛋️furniture/used-bedside-table",s,pen={50:.013,100:.010,200:.0075,500:.006}[s])
    veneer="teak-veneer-chipboard"
    f.slab("moving-blanket","blanket",[(-.333,.004),(-.319,0),(.314,0),(.333,.005),(.332,.014),(.314,.018),(-.319,.018),(-.333,.014)],-.375,.375,"teal-flat","moving-blanket",1.77)
    for j,x in enumerate(stitch):
        f.path("blanket-stitch-"+str(j),"blanket",[(x-.051,.018,-.356,.0017),(x+.015,.018,-.186,.002),(x+.064,.018,0,.002),(x+.015,.018,.186,.002),(x-.051,.018,.356,.0017)],"mustard-flat","moving-blanket",1.84,slender=True)
    for i,x in enumerate([-.135,.115]):
        for j,z in enumerate([-.175,.175]):
            f.stack(f"taper-foot-{i}-{j}","carcass",[(.018,x+(-.006 if i==0 else .006),.013,.014,5),(.044,x,.016,.017,5),(.201,x,.019,.019,5),(.221,x,.019,.019,5)],"burnt-orange-flat","beech-stained",2.0,zc=z)
    for j,z in enumerate([-.207,.207]):
        f.slab("carcass-side-"+str(j),"carcass",[(-.175,.218),(.155,.218),(.155,.549),(-.175,.549)],z-.008,z+.008,"burnt-orange-flat",veneer,2.13)
    for name,y in [("bottom",.218),("drawer-divider",.422)]:
        f.slab(name,"carcass",[(-.171,y),(.154,y),(.154,y+.016),(-.171,y+.016)],-.200,.200,"mustard-flat",veneer,2.18)
    f.slab("rear-hardboard","carcass",[(-.174,.230),(-.168,.230),(-.168,.545),(-.174,.545)],-.201,.201,"brown-black","hardboard",2.08)
    f.slab("faded-teak-top","carcass",[(-.175,.551),(-.170,.549),(.172,.549),(.175,.552),(.175,.565),(.171,.568),(-.172,.568),(-.175,.565)],-.215,.215,"mustard-flat","teak-top-faded",2.39)
    f.slab("drawer-front","drawer",[(.139,.441),(.155,.441),(.155,.547),(.139,.547)],-.198,.198,"burnt-orange-flat",veneer,2.30)
    f.slab("drawer-floor","drawer",[(-.158,.441),(.145,.441),(.145,.448),(-.158,.448)],-.183,.183,"mustard-flat","hardboard",2.22)
    for j,z in enumerate([-.181,.181]):f.slab("pine-drawer-side-"+str(j),"drawer",[(-.158,.447),(.145,.447),(.145,.531),(-.158,.531)],z-.006,z+.006,"cream","pine-drawer",2.25)
    f.slab("drawer-back","drawer",[(-.160,.447),(-.148,.447),(-.148,.531),(-.160,.531)],-.180,.180,"mustard-flat","pine-drawer",2.24)
    f.path("turned-knob","drawer",[(.152,.494,0,.008),(.164,.494,0,.009),(.176,.494,0,.014),(.181,.494,0,.009)],"brown-black","teak-solid",2.43,slender=True)
    if burn:
        f.orb("cigarette-burn","carcass",(.095,.568,-.129),(.013,.0015,.007),"brown-black","teak-top-faded",2.51,steps=8)
    for j,z in enumerate(grain):
        f.path("faded-grain-"+str(j),"carcass",[(-.131,.568,z,.001),(-.067,.568,z+.005,.0015),(.031,.568,z+.002,.0015),(.087,.568,z+.003,.0008)],"cream","teak-top-faded",2.49,slender=True)
    ch=decisions(("Faded teak nightstand with a sliding drawer and a moving blanket.","Verblasster Teaknachtschrank mit Schublade und Umzugsdecke."),("Four taper legs lift the drawer and open lower cubby clear of the quilted blanket.","Vier konische Beine heben Schublade und offenes Fach über die gesteppte Decke."),(f"{len(stitch)} blanket stitch lines and {len(grain)} faded veneer marks.",f"{len(stitch)} Deckennähte und {len(grain)} verblasste Furnierlinien."),("Hidden drawer runner wear is omitted.","Verdeckter Verschleiß an den Führungen entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Worn teak nightstand on a teal blanket.","de":"Abgenutztes Teakschränkchen auf petrolfarbener Decke."} if s==50 else None)

if __name__=="__main__":
    teak(50,[-.260,-.185,-.110,-.035,.040,.115,.190,.265],True,[-.170,-.077,.042,.110,.171])
    teak(100,[-.234,-.125,-.016,.093,.202],True,[-.153,.038,.153])
    teak(200,[-.216,-.008,.200],True,[.141])
    teak(500,[],False,[])
