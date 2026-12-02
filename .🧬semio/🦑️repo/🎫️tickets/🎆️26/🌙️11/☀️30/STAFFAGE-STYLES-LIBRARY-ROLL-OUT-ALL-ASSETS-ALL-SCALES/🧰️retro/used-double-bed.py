"""🛏️ Flat-packed double bed with separate slatted bases, two mattresses and hardware pouch."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-37-study"

def flatpack(s,slats,stripes,piping):
    f=Fig("used-double-bed","🛋️furniture/used-double-bed",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    f.slab("moving-pad","blanket",[(-.020,0),(2.380,0),(2.380,.006),(-.020,.006)],-.900,.900,"teal-flat","moving-blanket",1.82)
    f.stack("hardware-pouch","ground",[(.006,2.240,.088,.062,5),(.016,2.240,.091,.065,5),(.043,2.233,.074,.055,4),(.046,2.235,.065,.044,3)],"burnt-orange-flat","hardware-bag",2.05,zc=-.595)
    for side,z0,z1 in [("l",.805,.835),("r",-.835,-.805)]:
        f.slab("pine-side-rail-"+side,"rail-"+side,[(.100,.006),(2.105,.006),(2.105,.202),(2.099,.206),(.106,.206),(.100,.202)],z0,z1,"burnt-orange-flat","pine-aged",2.07)
    f.slab("central-beam","beam",[(.0775,.006),(2.1275,.006),(2.1275,.081),(.0775,.081)],-.020,.020,"mustard-flat","spruce-batten",2.08)
    for side,z0,z1 in [("l",.010,.795),("r",-.795,-.010)]:
        b="base-"+side
        for j,z in enumerate([z0+.016,z1-.016]):
            f.slab("base-runner-"+side+str(j),b,[(.103,.081),(2.102,.081),(2.102,.143),(.103,.143)],z-.015,z+.015,"mustard-flat","spruce-batten",2.10)
        for j,x in enumerate(slats):
            repl=side=="r" and j==len(slats)//2
            f.slab("slat-"+side+str(j),b,[(x-.019,.143),(x+.019,.143),(x+.019,.151),(x-.019,.151)],z0,z1,"cream" if repl else "mustard-flat","birch-slat-new" if repl else "birch-slat",2.12)
    for b,x0,x1,p0,p1 in [("headboard",.100,1.020,.431,.960),("footboard",1.685,2.105,1.745,1.774)]:
        for i,z in enumerate([-.800,.800]):
            f.slab(b+"-post-"+str(i),b,[(x0,.206),(x1,.206),(x1,.276),(x0,.276)],z-.035,z+.035,"burnt-orange-flat","pine-aged",2.13)
        f.slab(b+"-pine-panel",b,[(p0,.231),(p1,.231),(p1,.251),(p0,.251)],-.765,.765,"mustard-flat","pine-aged",2.14)
        f.slab(b+"-end-rail",b,[(p0-.032,.220),(p0,.220),(p0,.260),(p0-.032,.260)],-.765,.765,"burnt-orange-flat","pine-aged",2.15)
    f.slab("loose-centre-foot","leg",[(1.103,.151),(1.234,.151),(1.234,.221),(1.103,.221)],-.035,.035,"burnt-orange-flat","pine-aged",2.15)
    for b,z in [("mattress-l",.400),("mattress-r",-.400)]:
        f.stack("ticking-"+b,b,[(.276,1.1025,.974,.380,8),(.290,1.1025,.995,.397,9),(.316,1.1025,1.000,.400,9),(.441,1.1025,1.000,.400,9),(.465,1.1025,.992,.396,9),(.476,1.1025,.976,.382,8)],"cream","ticking-faded",2.21,zc=z)
        for i,x in enumerate(stripes):
            f.slab(b+"-woven-stripe-"+str(i),b,[(x-.005,.475),(x+.005,.475),(x+.005,.477),(x-.005,.477)],z-.359,z+.359,"mustard-flat","ticking-faded",2.25)
        if piping:
            sign=1 if z>0 else -1
            f.path("piping-"+b,b,[(.170,.446,z+sign*.389,.003),(.197,.446,z+sign*.399,.004),(2.008,.446,z+sign*.399,.004),(2.035,.446,z+sign*.389,.003)],"burnt-orange-flat","webbing",2.26,slender=True)
    ch=decisions(("Two mattresses cover a flat stack of separate slatted bases and pine bed ends.","Zwei Matratzen bedecken flach gestapelte Lattenroste und Bettenden aus Kiefer."),("Each bedding half, frame rail, end board and loose foot follows its assembly pivot.","Jede Matratzenhälfte, Zarge, Stirnwand und der lose Fuß folgen ihrem Montagegelenk."),(f"{len(slats)} visible or concealed cross slats in each base.",f"{len(slats)} sichtbare oder verdeckte Querlatten je Rost."),("Individual ticking fibres are omitted.","Einzelne Fasern des Matratzenbezugs entfallen."))
    f.write(ch,ch,{"en":"Flat-packed double bed on a teal moving blanket.","de":"Zerlegtes Doppelbett auf petrolfarbener Umzugsdecke."} if s==50 else None)

if __name__=="__main__":
    flatpack(50,[.158,.309,.460,.611,.762,.913,1.073,1.223,1.374,1.525,1.676,1.827,1.978],[.315,.350,.692,1.101,1.510,1.852,1.887],True)
    flatpack(100,[.158,.389,.618,.847,1.073,1.302,1.531,1.760,1.990],[.330,.700,1.105,1.508,1.867],True)
    flatpack(200,[.180,.477,.774,1.073,1.369,1.667,1.966],[.353,1.105,1.845],False)
    flatpack(500,[.200,.636,1.073,1.509,1.945],[1.105],False)
