"""🗑️ Weathered zinc liner tilting from its retaining arm beneath a fixed rain hood."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-47-study"
def basket(s,ribs,tag,bolts):
    f=Fig("used-litter-bin-post","🪑️objects/used-litter-bin-post",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    f.stack("concrete-foot","footing",[(-.60,0,.15,.15,18),(-.009,0,.15,.15,18),(0,0,.143,.143,18)],"cream","concrete-weathered",1.01)
    f.turned("post","post",[(0,0),(0,.030), (1.686,.030),(1.70,.027),(1.70,0)],"teal-flat","zinc-weathered",1.07)
    f.turned("cap","post",[(1.688,0),(1.688,.033),(1.7,.033),(1.705,0)],"mustard-flat","zinc-weathered",1.09)
    f.run("carrier-arm","carrier",[(.03,.43,.020,.020,8),(.455,.43,.020,.020,8)],"burnt-orange-flat","steel-rusted",1.12)
    for i,y in enumerate([.424,.873,1.129]):
        f.stack("collar-"+str(i),"carrier" if i<2 else "hood",[(y-.013,0,.035,.035,2),(y+.013,0,.035,.035,2)],"mustard-flat","zinc-weathered",1.15)
    f.path("pivot-pin","liner",[(.435,.43,-.055,.009),(.435,.43,.055,.009)],"mustard-flat","zinc-weathered",1.20)
    wall=[(.015,0),(.015,.165),(.023,.170),(.065,.167),(.106,.151),(.170,.168),(.194,.175),(.550,.175),(.557,.179),(.565,.177),(.565,.169),(.198,.168),(.110,.145),(.060,.158),(.026,.162),(.026,0)]
    f.turned("dented-zinc-liner","liner-body",wall,"teal-flat","zinc-weathered",1.27)
    for i,h in enumerate(ribs):
        f.turned("pressed-bead-"+str(i),"liner-body",[(h,.171),(h,.176),(h+.006,.180),(h+.013,.176),(h+.014,.171)],"mustard-flat","zinc-weathered",1.30)
    f.turned("corroded-foot","liner-body",[(.010,.153),(.010,.168),(.021,.172),(.039,.171),(.041,.159)],"burnt-orange-flat","steel-rusted",1.31)
    f.stack("discarded-carton","litter",[(.466,.250,.075,.070,12),(.533,.25,.071,.068,10)],"burnt-orange-flat","paperboard",1.25)
    f.stack("conical-rain-hood","hood",[(1.13,.25,.215,.215,2),(1.141,.25,.215,.215,2),(1.215,.25,.127,.127,2),(1.275,.25,.035,.035,2),(1.280,.25,.018,.018,2)],"burnt-orange-flat","zinc-weathered",1.40)
    for i,z in enumerate(bolts):
        f.orb("lug-fastener-"+str(i),"carrier",(.437,.435,z),(.011,.013,.007),"mustard-flat","zinc-weathered",1.33)
    if tag:
        f.slab("old-sticker","liner-body",[(.196,.747),(.269,.747),(.273,.798),(.201,.801)],-.173,-.171,"cream","paperboard",1.34)
        marks=[(.201,.679,-.171,.002),(.235,.696,-.177,.002),(.222,.675,-.176,.002),(.254,.693,-.177,.002)]
        for k,(a,b) in enumerate(zip(marks,marks[1:])):
            f.path("marker-stroke-"+str(k),"liner-body",[a,b],"brown-black","zinc-weathered",1.35)
    ch=decisions(("Tilting galvanised bin with a fixed conical rain cover on a slender post.","Kippbarer verzinkter Papierkorb mit feststehender kegelförmiger Regenhaube an schmalem Pfosten."),("The ribbed liner has a kicked-in lower wall, rusty foot ring and separate pivot bracket.","Der gesickte Behälter hat unten eine Delle, einen rostigen Fußring und einen eigenen Kippbeschlag."),(f"{len(ribs)} raised bands around the liner.",f"{len(ribs)} erhabene Bänder um den Behälter."),("Fine zinc spangle is omitted.","Feine Zinkblumen entfallen."))
    f.write(ch,ch,{"en":"Used municipal litter bin on a post.","de":"Gebrauchter kommunaler Papierkorb am Pfosten."} if s==50 else None)
if __name__=="__main__":
    basket(50,[.191,.384,.550],True,[-.048,.048])
    basket(100,[.194,.550],True,[-.048,.048])
    basket(200,[.195,.550],False,[.048])
    basket(500,[.550],False,[])
