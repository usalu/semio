"""🪜 Four ribbed treads and a hinged work platform in a folding aluminium stepladder."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-43-study"

def climb(s,grooves,rivets,cap):
    f=Fig("stepladder","🪑️objects/stepladder",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    for tag,sign in [("l",1),("r",-1)]:
        f.path("climbing-stile-"+tag,"front-frame",[(.461,.021,sign*.216,.018),(.254,.530,sign*.201,.018),(.034,1.044,sign*.181,.018),(-.230,1.661,sign*.163,.017)],"mustard-flat","alu-mill",2.09,slender=True)
        f.path("rear-prop-"+tag,"rear-frame",[(-.469,.023,sign*.199,.017),(-.316,.530,sign*.189,.017),(-.087,1.330,sign*.153,.017)],"teal-flat","alu-mill",2.06,slender=True)
        for k,(b,x,y,z,w) in enumerate([("front-frame",.458,.050,.216,.019),("rear-frame",-.469,.045,.198,.016)]):
            f.slab(f"foot-{k}-{tag}",b,[(x-.051,0),(x+.050,0),(x+.042,y),(x-.035,y)],sign*z-w,sign*z+w,"brown-black","rubber-black",2.18)
        f.slab("front-spreader-"+tag,"spreader-front",[(-.048,.522),(.256,.520),(.255,.540),(-.048,.539)],sign*.184-.004,sign*.184+.004,"burnt-orange-flat","steel-zinc",2.15)
        f.slab("rear-spreader-"+tag,"spreader-rear",[(-.329,.520),(-.024,.522),(-.024,.539),(-.329,.540)],sign*.193-.004,sign*.193+.004,"burnt-orange-flat","steel-zinc",2.15)
        f.orb("hinge-"+tag,"rear-frame",(-.087,1.330,sign*.155),(.015,.015,.013),"brown-black","steel-zinc",2.19,steps=8)
        if cap:f.orb("top-cap-"+tag,"front-frame",(-.231,1.663,sign*.163),(.019,.016,.018),"brown-black","rubber-black",2.23,steps=8)
    f.path("handhold","front-frame",[(-.205,1.615,-.156,.014),(-.205,1.615,.156,.014)],"burnt-orange-flat","alu-mill",2.17,slender=True)
    for k,(x,y,w) in enumerate([(.389,.187,.201),(.302,.399,.194),(.214,.611,.187),(.126,.823,.180)]):
        f.slab("tread-"+str(k),"front-frame",[(x-.040,y+.004),(x-.036,y),(x+.036,y),(x+.040,y+.004),(x+.040,y+.025),(x-.040,y+.025)],-w,w,"mustard-flat","alu-mill",2.18)
        for j,t in enumerate(grooves):
            f.path(f"anti-slip-{k}-{j}","front-frame",[(x+t,y+.025,-w+.012,.0015),(x+t,y+.025,w-.012,.0015)],"burnt-orange-flat","alu-mill",2.21,slender=True)
    f.slab("hinged-platform","platform",[(-.186,1.039),(-.180,1.034),(.059,1.034),(.064,1.039),(.064,1.060),(-.186,1.060)],-.145,.145,"teal-flat","alu-mill",2.23)
    for k,z in enumerate(rivets):f.orb("platform-rivet-"+str(k),"platform",(.043,1.060,z),(.004,.002,.004),"cream","steel-zinc",2.26,steps=8)
    for k,(x,y,w) in enumerate([(-.396,.278,.194),(-.267,.714,.180),(-.169,1.045,.154)]):
        f.path("rear-brace-"+str(k),"rear-frame",[(x,y,-w,.010),(x,y,w,.010)],"teal-flat","alu-mill",2.11,slender=True)
    ch=decisions(("Folding aluminium stepladder with four treads, a platform and high handhold.","Klappbare Aluminiumleiter mit vier Stufen, Plattform und hohem Haltebügel."),("Two pairs of feet spread apart as the rear frame and platform pivot.","Zwei Fußpaare spreizen sich beim Schwenken von Hintergestell und Plattform."),(f"{len(grooves)} slip-resistant grooves per tread.",f"{len(grooves)} rutschhemmende Rillen je Stufe."),("Fine aluminium mill marks are omitted.","Feine Walzspuren im Aluminium entfallen."))
    f.write(ch,ch,{"en":"Folding aluminium work stepladder.","de":"Klappbare Aluminium-Stehleiter."} if s==50 else None)

if __name__=="__main__":
    climb(50,[-.025,-.009,.008,.024],[-.118,-.094,.094,.118],True)
    climb(100,[-.022,0,.022],[-.110,.110],True)
    climb(200,[-.012,.012],[],True)
    climb(500,[],[],False)
