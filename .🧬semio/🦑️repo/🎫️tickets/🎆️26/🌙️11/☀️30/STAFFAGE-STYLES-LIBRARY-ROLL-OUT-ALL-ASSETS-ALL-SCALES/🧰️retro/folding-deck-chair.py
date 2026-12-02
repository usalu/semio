"""🏖️ Folding beech deckchair with striped canvas and pivoted prop rails."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-33-study"

def sling(s,stripes,notches,studs):
    f=Fig("folding-deck-chair","🛋️furniture/folding-deck-chair",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    timber="beech-timber"
    for side,sign in [("near",-1),("far",1)]:
        f.slab("crossing-seat-rail-"+side,"seat",[(-.002,.005),(.008,.002),(.952,.410),(.956,.422),(.948,.435),(.936,.436),(.003,.031)],*sorted((sign*.217,sign*.246)),"mustard-flat",timber,2.13)
        f.slab("crossing-back-rail-"+side,"back",[(-.059,.909),(-.052,.925),(-.040,.936),(-.027,.930),(.715,.022),(.713,.012),(.699,.002),(.688,.008)],*sorted((sign*.238,sign*.268)),"burnt-orange-flat",timber,2.21)
        f.slab("prop-arm-"+side,"strut",[(.154,.093),(.164,.082),(.177,.083),(.248,.581),(.246,.597),(.235,.600),(.219,.595)],*sorted((sign*.268,sign*.289)),"mustard-flat",timber,2.31)
        for tag,b,x,y,w in [("pivot","back",.519,.236,.270),("prop-pivot","strut",.233,.584,.2985)]:
            f.orb(tag+"-"+side,b,(x,y,sign*(w-.005)),(.010,.010,.005),"brown-black","steel-hardware",2.50,steps=12 if studs else 8)
            if studs:f.path(tag+"-slot-"+side,b,[(x-.004,y-.003,sign*w,.0015),(x+.004,y+.003,sign*w,.0015)],"cream","steel-hardware",2.57,slender=True)
        for i,x in enumerate(notches):
            y=.012+x*.430
            f.slab(f"prop-notch-{side}-{i}","seat",[(x,y+.010),(x+.017,y+.018),(x+.017,y+.030),(x+.005,y+.026)],*sorted((sign*.238,sign*.251)),"brown-black","steel-hardware",2.32)
    for tag,b,x,y,r,w in [("head","back",-.030,.904,.019,.253),("feet","back",.622,.063,.018,.266),("knee","seat",.922,.411,.020,.233),("lower","seat",.041,.030,.018,.231),("prop-tie","strut",.171,.098,.012,.289)]:
        f.path("round-"+tag+"-rail",b,[(x,y,-w,r),(x,y,0,r),(x,y,w,r)],"burnt-orange-flat" if tag in ["head","knee"] else "mustard-flat",timber,2.16,slender=True)
    textile=[("canvas-a",.483),("canvas-a2",.291),("canvas-b2",.229),("canvas-b",.269)]
    for b,L in textile:
        f.board("sling-"+b,b,[(-.004,-.211),(L,-.211),(L,.211),(-.004,.211)],-.006,.005,"cream","cotton-canvas",2.37)
        for j,(lo,hi,color) in enumerate(stripes):
            f.board(f"stripe-{b}-{j}",b,[(-.004,lo),(L,lo),(L,hi),(-.004,hi)],-.0066,.0056,color,"cotton-canvas",2.42)
    for tag,b,x,y in [("head-hem","back",-.013,.906),("front-hem","seat",.904,.415)]:
        f.path(tag,b,[(x,y,-.211,.007),(x,y,0,.007),(x,y,.211,.007)],"teal-flat","cotton-canvas",2.47,slender=True)
    ch=decisions(("Folding striped canvas deckchair with a notched prop.","Klappbarer Liegestuhl mit gestreifter Bespannung und Raststütze."),("Two crossing beech frames support a canvas sling with four moving panels.","Zwei gekreuzte Buchenrahmen tragen eine Bespannung aus vier beweglichen Abschnitten."),(f"{len(stripes)} coloured stripes and {len(notches)} rail notches per side.",f"{len(stripes)} Farbstreifen und {len(notches)} Rastkerben je Seite."),("Individual textile fibres are omitted.","Einzelne Gewebefasern entfallen."))
    f.write(ch,ch,{"en":"Rust and teal deckchair in beech.","de":"Rostroter und petrolfarbener Liegestuhl aus Buche."} if s==50 else None)

if __name__=="__main__":
    sling(50,[(-.206,-.180,"teal-flat"),(-.157,-.121,"burnt-orange-flat"),(-.097,-.061,"teal-flat"),(-.030,.030,"burnt-orange-flat"),(.061,.097,"teal-flat"),(.121,.157,"burnt-orange-flat"),(.180,.206,"teal-flat")],[.102,.139,.176,.213,.250],True)
    sling(100,[(-.201,-.160,"teal-flat"),(-.124,-.082,"burnt-orange-flat"),(-.031,.031,"teal-flat"),(.082,.124,"burnt-orange-flat"),(.160,.201,"teal-flat")],[.115,.160,.205,.250],True)
    sling(200,[(-.180,-.110,"teal-flat"),(-.038,.038,"burnt-orange-flat"),(.110,.180,"teal-flat")],[.139,.205],False)
    sling(500,[(-.155,-.066,"teal-flat"),(.066,.155,"burnt-orange-flat")],[],False)
