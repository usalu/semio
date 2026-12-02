"""🍽️ Two-part beech top over a folded butterfly leaf and shimmed loose leg."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-37-study"

def butterfly(s,runners,corners,wedgelayers):
    f=Fig("used-extendable-dining-table","🛋️furniture/used-extendable-dining-table",s,pen={50:.026,100:.020,200:.015,500:.010}[s])
    for tag,b,x0,x1 in [("left","top-left",0,.699),("right","top-right",.701,1.4)]:
        f.slab("sliding-top-"+tag,b,[(x0,.733),(x0+.004,.728),(x1-.004,.728),(x1,.733),(x1,.745),(x1-.004,.750),(x0+.004,.750),(x0,.745)],-.450,.450,"mustard-flat","beech-aged",2.32)
        for k,z in enumerate([-.361,.361]):
            f.slab("side-apron-"+tag+str(k),b,[(x0+.090,.607),(x1-.025,.607),(x1-.025,.679),(x0+.090,.679)],z-.011,z+.011,"burnt-orange-flat","beech-frame",2.08)
        x=.081 if tag=="left" else 1.319
        f.slab("end-apron-"+tag,b,[(x-.011,.600),(x+.011,.600),(x+.011,.680),(x-.011,.680)],-.350,.350,"burnt-orange-flat","beech-frame",2.10)
        if corners:
            for iz,z in enumerate([-.306,.306]):
                f.slab("corner-block-"+tag+str(iz),b,[(x-.020,.666),(x+.020,.666),(x+.024,.724),(x-.024,.724)],z-.035,z+.035,"cream","beech-frame",2.11)
    for i,(b,x,z,h) in enumerate([("top-left",.100,-.370,0),("top-left",.100,.370,0),("top-right",1.300,.370,0),("leg-rr",1.300,-.370,.016)]):
        f.stack("beech-leg-"+str(i),b,[(h,x,.023,.023,6),(.100,x,.024,.024,6),(.554,x,.030,.030,6),(.680,x,.030,.030,6)],"burnt-orange-flat","beech-aged",2.12,zc=z)
    for i,(b,y) in enumerate([("leaf-a",.6805),("leaf-b",.7025)]):
        f.slab("folded-leaf-"+str(i),b,[(.500,y+.002),(.503,y),(.697,y),(.700,y+.002),(.700,y+.020),(.697,y+.022),(.503,y+.022),(.500,y+.020)],-.450,.450,"cream" if i else "mustard-flat","beech-pale",2.17+i*.01)
    for i,z in enumerate(runners):
        f.slab("metal-carriage-"+str(i),"frame",[(.201,.632),(1.198,.632),(1.198,.680),(.201,.680)],z-.006,z+.006,"teal-flat","steel-zinc",2.14)
    f.slab("cardboard-shim","shim",[(1.225,.001),(1.375,0),(1.374,.010),(1.345,.016),(1.237,.016)],-.420,-.320,"cream","cardboard",2.19)
    if wedgelayers:f.slab("shim-fold","shim",[(1.227,.004),(1.374,.003),(1.374,.006),(1.227,.010)],-.4205,-.419,"burnt-orange-flat","cardboard",2.20)
    ch=decisions(("Extending dining table with two sliding halves and a folded butterfly leaf.","Ausziehtisch mit zwei verschiebbaren Hälften und gefaltetem Schmetterlingsauszug."),("The right rear foot stands on a cardboard shim.","Der hintere rechte Fuß steht auf einer Pappunterlage."),("Both stored leaves hinge on their original pivots.","Beide eingelegten Auszugshälften drehen auf ihren ursprünglichen Gelenken."),("Grain lines in the aged beech are omitted.","Maserungslinien im alten Buchenholz entfallen."))
    f.write(ch,ch,{"en":"Reclaimed butterfly-extension dining table.","de":"Wiederverwendeter Esstisch mit Schmetterlingsauszug."} if s==50 else None)

if __name__=="__main__":
    butterfly(50,[-.372,.372],True,True)
    butterfly(100,[-.372,.372],False,True)
    butterfly(200,[-.372,.372],False,False)
    butterfly(500,[],False,False)
