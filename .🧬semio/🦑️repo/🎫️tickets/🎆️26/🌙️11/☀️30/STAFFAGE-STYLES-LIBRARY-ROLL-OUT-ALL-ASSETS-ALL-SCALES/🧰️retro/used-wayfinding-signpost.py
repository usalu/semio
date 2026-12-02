"""🪧 Four enamelled park fingers on independently adjustable die-cast clamps."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-51-study"
def fingers(s,inscriptions,bolts,stickers):
    f=Fig("used-wayfinding-signpost","🪑️objects/used-wayfinding-signpost",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    f.stack("concrete-foot","footing",[(-.8,0,.2,.2,2),(0,0,.2,.2,2)],"cream","concrete-weathered",1.01)
    f.turned("galvanised-mast","post",[(0,0),(0,.038),(.82,.038),(3.66,.038),(3.66,0)],"teal-flat","zinc-weathered",1.07)
    f.turned("rust-sock","post",[(.675,.032),(.675,.039),(.818,.040),(.834,.037)],"burnt-orange-flat","steel-rusted",1.09)
    f.turned("mast-cap","post",[(3.658,0),(3.658,.040),(3.669,.040),(3.675,.027),(3.675,0)],"mustard-flat","zinc-weathered",1.11)
    def face(tag,b,outline,w0,w1,c,m,order):
        f.shape(kit.VIEWS,{**f.base(tag,b,c,order),"kind":"poly","points":kit.pts(outline),"closed":True,"solid":{"kind":"extruded","sweep":"w","z0":w0,"z1":w1}})
        f.solid(tag,"extrude",b,c,m,"body",{"profile":kit.pts(outline),"plane":"xy","from":w0,"to":w1})
    for j,(tag,y,color) in enumerate([(1,2.25,"mustard-flat"),(2,2.425,"teal-flat"),(3,2.6,"burnt-orange-flat"),(4,2.775,"mustard-flat")]):
        b="finger-"+str(tag);cl="clamp-"+str(tag)
        f.stack(cl,cl,[(y+.023,0,.046,.046,2),(y+.122,0,.046,.046,2)],"burnt-orange-flat","aluminium-cast-coated",1.17)
        face(b,b,[(0,0),(.535,0),(.650,.075),(.535,.15),(0,.15)],-.012,.012,color,"sign-foil-sprayed" if j==2 else "sign-foil-weathered",1.25)
        face("socket-"+str(j),b,[(-.023,.014),(.093,.014),(.093,.136),(-.023,.136)],-.016,.016,"brown-black","aluminium-cast-coated",1.27)
        if bolts:
            for k,v in enumerate([.043,.105]):
                circle=[(.050+.009*math.cos(i*math.tau/8),v+.009*math.sin(i*math.tau/8)) for i in range(8)]
                face(f"holder-bolt-{j}-{k}",b,circle,-.018,.018,"mustard-flat","zinc-weathered",1.28)
        if inscriptions:
            for side,ww in enumerate([-.013,.012]):
                if j==2:
                    face("tag-"+str(side),b,[(.160,.052),(.229,.110),(.235,.105),(.205,.065),(.308,.104),(.315,.097),(.195,.044),(.184,.048),(.21,.079),(.165,.049)],ww,ww+.001,"brown-black","sign-foil-sprayed",1.30)
                else:
                    face(f"route-stripe-{j}-{side}",b,[(.159,.062),(.438,.062),(.438,.085),(.159,.085)],ww,ww+.001,"cream","sign-foil-weathered",1.30)
                    face(f"chevron-{j}-{side}",b,[(.468,.037),(.523,.075),(.468,.114),(.487,.114),(.544,.075),(.487,.037)],ww,ww+.001,"cream","sign-foil-weathered",1.31)
    for i,y in enumerate(stickers):
        f.orb("sticker-"+str(i),"post",(.036,y,0),(.003,.023,.013),"mustard-flat","sign-foil-weathered",1.15)
    ch=decisions(("Four park wayfinding arrows at staggered heights on a zinc post.","Vier Parkwegweiser in gestaffelten Höhen an einem Zinkpfosten."),("The lowest finger is skewed. A dark tag crosses the third arrow, and each cast clamp turns separately.","Der unterste Arm steht schief. Ein dunkles Graffito quert den dritten Pfeil, jede Gussschelle dreht sich einzeln."),("The inset route stripes remain visible." if inscriptions else "The different colours distinguish the four directions.","Die eingesetzten Leitstreifen bleiben sichtbar." if inscriptions else "Farben unterscheiden die vier Richtungen."),("Small destination lettering is omitted.","Kleine Zielbeschriftungen entfallen."))
    f.write(ch,ch,{"en":"Used four-finger park signpost.","de":"Gebrauchter vierarmiger Parkwegweiser."} if s==50 else None)
if __name__=="__main__":
    fingers(50,True,True,[.61,.91,1.22])
    fingers(100,True,True,[.61,1.22])
    fingers(200,True,False,[.91])
    fingers(500,False,False,[])
