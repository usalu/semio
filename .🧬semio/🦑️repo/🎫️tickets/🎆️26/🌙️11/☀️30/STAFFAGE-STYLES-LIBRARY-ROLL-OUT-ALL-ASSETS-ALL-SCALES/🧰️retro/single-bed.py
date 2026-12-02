"""🛏️ Single pine bed with an adjustable slatted head section and split quilted mattress."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-34-study"

def daybed(s,slats,quilts,pegs):
    f=Fig("single-bed","🛋️furniture/single-bed",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    pine="pine-timber";quilt="quilted-cover"
    for tag,x,h in [("head",.030,.950),("foot",2.090,.550)]:
        for j,z in enumerate([-.475,.475]):
            f.stack(f"post-{tag}-{j}","frame",[(0,x,.030,.030,7),(h-.030,x,.030,.030,7),(h-.012,x,.029,.029,7),(h,x,.020,.020,6)],"burnt-orange-flat",pine,2.2,zc=z)
        f.slab("panel-"+tag,"frame",[(x-.010,.289),(x+.010,.289),(x+.010,h-.091),(x-.010,h-.091)],-.447,.447,"teal-flat",pine,2.22)
        for k,y in enumerate([.267,h-.071]):
            f.slab(f"crossrail-{tag}-{k}","frame",[(x-.020,y-.023),(x+.020,y-.023),(x+.020,y+.024),(x-.020,y+.024)],-.452,.452,"mustard-flat",pine,2.27)
        if pegs:
            for j,z in enumerate([-.476,.476]):
                f.orb(f"joinery-{tag}-{j}","frame",(x+(.031 if tag=="foot" else -.031),h-.072,z),(.002,.009,.009),"brown-black","steel-fitting",2.38,steps=8)
    for j,z in enumerate([-.474,.474]):
        f.slab("pine-side-"+str(j),"frame",[(.060,.147),(.068,.140),(2.052,.140),(2.060,.147),(2.060,.300),(.060,.300)],z-.011,z+.011,"burnt-orange-flat",pine,2.30)
        f.slab("slat-ledger-"+str(j),"frame",[(.068,.217),(2.052,.217),(2.052,.242),(.068,.242)],z-.024,z+.024,"mustard-flat",pine,2.29)
    for tag,x0,x1,count in [("head",.061,.780,slats[0]),("mid",.781,1.380,slats[1]),("foot",1.381,2.059,slats[2])]:
        sb="slat-"+tag;mb="mat-"+tag
        for j in range(count):
            x=x0+(j+.50)*(x1-x0)/count
            f.slab(f"birch-lath-{tag}-{j}",sb,[(x-.021,.259),(x+.021,.259),(x+.021,.283),(x-.021,.283)],-.429,.429,"mustard-flat","birch-slat",2.33)
        for j,z in enumerate([-.412,.412]):
            f.slab(f"lift-rail-{tag}-{j}",sb,[(x0,.233),(x1,.233),(x1,.261),(x0,.261)],z-.016,z+.016,"brown-black","steel-fitting",2.31)
        f.run("quilted-"+tag,mb,[(x0,.385,.079,.419,5),(x0+.014,.385,.096,.435,5),(x0+.033,.385,.100,.448,5),(x1-.033,.385,.100,.448,5),(x1-.014,.385,.096,.435,5),(x1,.385,.079,.419,5)],"cream" if tag!="foot" else "teal-flat",quilt,2.42)
        for j,z in enumerate([-.445,.445]):
            f.path(f"mattress-welt-{tag}-{j}",mb,[(x0+.007,.436,z*.971,.004),(x0+.033,.448,z,.005),(x1-.033,.448,z,.005),(x1-.007,.436,z*.971,.004)],"burnt-orange-flat",quilt,2.48,slender=True)
        for j,t in enumerate(quilts):
            x=x0+(x1-x0)*t
            for k,sign in enumerate([-1,1]):
                f.path(f"quilt-angle-{tag}-{j}-{k}",mb,[(x-.034,.483,sign*.388,.0028),(x+.004,.485,sign*.210,.0036),(x+.036,.485,0,.0028)],"mustard-flat",quilt,2.54,slender=True)
    ch=decisions(("Pine single bed with a three-piece adjustable mattress.","Einzelbett aus Kiefer mit dreiteiliger verstellbarer Matratze."),("Headboard, lower footboard and independent head slats preserve the lift mechanism.","Hohes Kopfteil, niedriges Fußteil und unabhängige Kopflatten zeigen die Verstellmechanik."),(f"{sum(slats)} birch slats and {len(quilts)} quilt rows per section.",f"{sum(slats)} Birkenlatten und {len(quilts)} Steppreihen je Abschnitt."),("Hidden screw threads are omitted.","Verdeckte Gewindegänge entfallen."))
    f.write(ch,ch,{"en":"Pine bed with a teal foot section.","de":"Kiefernbett mit petrolfarbenem Fußabschnitt."} if s==50 else None)

if __name__=="__main__":
    daybed(50,[7,6,6],[.14,.32,.50,.68,.86],True)
    daybed(100,[6,5,5],[.21,.50,.79],True)
    daybed(200,[4,3,4],[.32,.68],False)
    daybed(500,[3,2,3],[],False)
