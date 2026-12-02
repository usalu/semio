"""📚 Five-bay melamine shelving with coloured back panels and separate pin supports."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-33-study"

def cabinet(s,pins,grain,edging,blocks):
    f=Fig("bookshelf","🛋️furniture/bookshelf",s,pen={50:.026,100:.020,200:.015,500:.011}[s])
    panel="melamine-chipboard"
    for side,x in [("left",0),("right",.782)]:
        f.slab(side+"-gabled-side","frame",[(x,0),(x+.018,0),(x+.018,1.8),(x,1.8)],-.150,.150,"burnt-orange-flat",panel,2.38)
        if edging:f.slab(side+"-cream-lipping","frame",[(x,0),(x+.018,0),(x+.018,1.8),(x,1.8)],-.150,-.145,"cream",panel,2.48)
    f.slab("top-cap","frame",[(.018,1.780),(.782,1.780),(.782,1.8),(.018,1.8)],-.150,.150,"burnt-orange-flat",panel,2.40)
    f.slab("low-deck","frame",[(.018,.060),(.782,.060),(.782,.081),(.018,.081)],-.150,.150,"burnt-orange-flat",panel,2.40)
    f.slab("recessed-plinth","frame",[(.018,0),(.782,0),(.782,.061),(.018,.061)],-.119,-.102,"brown-black",panel,2.30)
    f.slab("backing","frame",[(.011,.070),(.789,.070),(.789,1.79),(.011,1.79)],.136,.141,"cream","hardboard-back",1.65)
    for j,(k,y0,y1) in enumerate([(0,.080,.351),(1,.370,.640),(2,.658,.928),(3,.946,1.216),(4,1.234,1.504),(5,1.522,1.779)]):
        if k in blocks:
            f.slab("bay-colour-"+str(k),"frame",[(.018,y0),(.782,y0),(.782,y1),(.018,y1)],.135,.136,"teal-flat" if k in [0,3,5] else "mustard-flat","hardboard-back",1.71)
    for index,y in enumerate([.352,.640,.928,1.216,1.504],1):
        for side,xa,xb in [("l",.019,.400),("r",.400,.781)]:
            bone=f"shelf-{index}-{side}"
            f.slab("floating-"+bone,bone,[(xa,y),(xb,y),(xb,y+.018),(xa,y+.018)],-.145,.135,"mustard-flat",panel,2.35)
            if edging:f.slab("contrast-"+bone,bone,[(xa,y+.001),(xb,y+.001),(xb,y+.008),(xa,y+.008)],-.146,-.142,"burnt-orange-flat",panel,2.45)
            if index in pins:
                for j,z in enumerate([-.109,.106]):
                    x=.020 if side=="l" else .780
                    f.orb(f"pin-{bone}-{j}","frame",(x,y-.003,z),(.009,.004,.004),"brown-black","zinc-plated-steel",2.4,steps=8)
    for j,y in enumerate(grain):
        f.path("plinth-dash-"+str(j),"frame",[(.089,y,-.1195,.0015),(.231,y+.002,-.1195,.0018),(.321,y,-.1195,.001)],"mustard-flat",panel,2.36,slender=True)
    ch=decisions(("Five movable shelves within a rust-and-cream case.","Fünf bewegliche Fachböden in einem rostrot-cremefarbenen Korpus."),("Recessed plinth, colour-blocked backing and two shelf halves per bay retain the furniture construction.","Sockelrücksprung, farbige Rückwandfelder und zwei Bretthälften pro Fach zeigen den Aufbau."),(f"{len(blocks)} coloured back fields and pins on {len(pins)} levels.",f"{len(blocks)} farbige Rückwandfelder und Stifte an {len(pins)} Ebenen."),("Hidden cam fittings are omitted.","Verdeckte Exzenterbeschläge entfallen."))
    f.write(ch,ch,{"en":"Colour-block bookshelf with five adjustable tiers.","de":"Regal mit Farbfeldern und fünf verstellbaren Böden."} if s==50 else None)

if __name__=="__main__":
    cabinet(50,[1,2,3,4,5],[.015,.035],True,[0,1,3,4,5])
    cabinet(100,[1,3,5],[],True,[0,1,3,5])
    cabinet(200,[],[],True,[0,3,5])
    cabinet(500,[],[],False,[0,3])
