"""♟️ Weathered outdoor granite chess table with two fixed stools and a tiled board."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-36-study"

def stoneboard(s,stains,gum,bevel):
    f=Fig("used-chess-table","🛋️furniture/used-chess-table",s,pen={50:.026,100:.020,200:.015,500:.011}[s])
    f.slab("concrete-apron","footing",[(-1,-.152),(-.992,-.160),(.992,-.160),(1,-.152),(1,.032),(.992,.040),(-.992,.040),(-1,.032)],-.450,.450,"cream","concrete-weathered",1.77)
    for tag,x in [("white",-.680),("black",.680)]:
        b="stool-"+tag
        f.stack("stool-bed-"+tag,b,[(.040,x,.143,.143,3),(.052,x,.145,.145,3)],"burnt-orange-flat","bedding-mortar",2.02)
        f.stack("chamfered-stool-"+tag,b,[(.051,x,.118,.118,4),(.070,x,.132,.132,4),(.354,x,.131,.131,4),(.375,x,.148,.148,4),(.394,x,.176,.179,3),(.436,x,.179,.180,3),(.450,x,.164,.165,3)],"teal-flat" if tag=="black" else "mustard-flat","granite-dark" if tag=="black" else "granite-light",2.16)
        if bevel:f.stack("seat-rim-"+tag,b,[(.429,x,.179,.181,3),(.438,x,.179,.181,3)],"burnt-orange-flat","granite-grey",2.23)
    f.stack("column-plinth","column",[(.040,0,.142,.142,5),(.052,0,.150,.150,5),(.084,0,.150,.150,5),(.106,0,.126,.126,5)],"burnt-orange-flat","bedding-mortar",2.10)
    f.stack("granite-pedestal","column",[(.065,0,.125,.125,5),(.101,0,.128,.128,5),(.588,0,.119,.119,5),(.629,0,.132,.132,5),(.661,0,.150,.150,5)],"teal-flat","granite-grey",2.18)
    f.slab("honed-tabletop","top",[(-.350,.669),(-.342,.660),(.342,.660),(.350,.669),(.350,.713),(.342,.720),(-.342,.720),(-.350,.713)],-.350,.350,"mustard-flat","granite-grey",2.30)
    f.slab("light-board-inlay","top",[(-.200,.719),(.200,.719),(.200,.740),(-.200,.740)],-.200,.200,"cream","granite-light",2.35)
    for rank in range(8):
        x0=-.200+rank*.050
        for file in range(rank%2,8,2):
            z0=-.200+file*.050
            f.slab(f"dark-square-{rank}-{file}","top",[(x0,.721),(x0+.050,.721),(x0+.050,.7403),(x0,.7403)],z0,z0+.050,"brown-black","granite-dark",2.43)
    if bevel:
        for j,z in enumerate([-.206,.206]):f.path("inlay-rule-"+str(j),"top",[(-.205,.722,z,.002),(.205,.722,z,.002)],"teal-flat","granite-dark",2.44,slender=True)
    for j,(x,z) in enumerate(stains):
        f.orb("pale-dropping-"+str(j),"top",(x,.721,z),(.011,.002,.008),"cream","guano",2.48,steps=8)
    for j,(x,z) in enumerate(gum):
        f.orb("gum-"+str(j),"top",(x,.720,z),(.007,.003,.006),"burnt-orange-flat","chewing-gum",2.46,steps=8)
    ch=decisions(("Outdoor stone chess table with two stools and a full eight-by-eight inlaid board.","Schachtisch aus Stein mit zwei Hockern und vollständigem eingelegtem Acht-mal-acht-Brett."),("The common footing carries the central pedestal and two flared granite stools.","Ein gemeinsames Fundament trägt Mittelsäule und zwei ausgestellte Granithocker."),(f"{len(stains)} pale weather marks and {len(gum)} gum spots.",f"{len(stains)} helle Gebrauchsspuren und {len(gum)} Kaugummiflecken."),("Individual mineral grains are omitted.","Einzelne Mineralkörner entfallen."))
    f.write(ch,ch,{"en":"Used stone chess table and paired stools.","de":"Gebrauchter Steinschachtisch mit zwei Hockern."} if s==50 else None)

if __name__=="__main__":
    stoneboard(50,[(-.291,.246),(-.275,.257),(.231,-.267),(.251,-.274),(.292,.186)],[(-.244,-.260),(.279,.232),(.258,.251)],True)
    stoneboard(100,[(-.289,.246),(.239,-.268),(.292,.186)],[(.272,.232)],True)
    stoneboard(200,[(-.285,.248),(.239,-.268)],[],False)
    stoneboard(500,[],[],False)
