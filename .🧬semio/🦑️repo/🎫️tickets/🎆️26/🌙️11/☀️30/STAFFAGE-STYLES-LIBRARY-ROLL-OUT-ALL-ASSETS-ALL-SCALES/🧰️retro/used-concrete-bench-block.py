"""🪨 Cast concrete bench with greyed robinia battens and algae on its shaded face."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-37-study"

def bench(s,boards,stain,sockets,chip):
    f=Fig("used-concrete-bench-block","🛋️furniture/used-concrete-bench-block",s,pen={50:.026,100:.020,200:.014,500:.010}[s])
    f.slab("cast-block","block",[(0,.010),(.009,0),(1.990,0),(2,.009),(2,.389),(1.986,.405),(.014,.405),(0,.392)],-.250,.250,"cream","concrete-weathered",1.82)
    for i,(z,w) in enumerate(boards):
        f.slab("silvered-batten-"+str(i),"battens",[(.200,.409),(.206,.405),(1.793,.405),(1.800,.412),(1.800,.443),(1.792,.450),(.211,.450),(.200,.443)],z-w,z+w,"mustard-flat" if i%2==0 else "burnt-orange-flat","robinia-greyed",2.20)
    if stain:
        f.slab("shade-side-patina","block",stain,-.252,-.249,"teal-flat","algae-biofilm",2.28)
    for i,x in enumerate(sockets):
        f.orb("lifting-socket-"+str(i),"block",(x,.405,0),(.020,.004,.020),"brown-black","steel-galvanised",2.32,steps=10)
    if chip:
        f.slab("knocked-corner","block",[(1.935,.018),(1.983,.015),(1.985,.069),(1.958,.059)],.249,.251,"burnt-orange-flat","concrete-weathered",2.34)
    ch=decisions(("Cast block with a raised timber sitting strip.","Betonblock mit aufgesetzter Sitzfläche aus Holz."),("The slab has clipped corners and a weathered shaded flank.","Die Platte hat gefaste Ecken und eine verwitterte Schattenseite."),(f"{len(boards)} timber bands set back from the two lifting ends.",f"{len(boards)} Holzstreifen zwischen den freien Hubenden."),("Individual pores in the concrete are omitted.","Einzelne Betonporen entfallen."))
    f.write(ch,ch,{"en":"Reclaimed concrete and robinia bench block.","de":"Wiederverwendete Blockbank aus Beton und Robinie."} if s==50 else None)

if __name__=="__main__":
    bench(50,[(-.182,.042),(-.091,.041),(0,.042),(.091,.041),(.182,.042)],[(.060,.019),(1.938,.017),(1.933,.123),(1.570,.168),(1.320,.131),(.979,.224),(.762,.196),(.354,.310),(.062,.240)],[.100,1.900],True)
    bench(100,[(-.181,.043),(-.090,.041),(0,.042),(.090,.041),(.181,.043)],[(.060,.020),(1.935,.018),(1.935,.116),(1.320,.143),(.999,.215),(.354,.293),(.062,.231)],[.100,1.900],False)
    bench(200,[(-.152,.072),(0,.071),(.152,.072)],[(.067,.020),(1.930,.020),(1.930,.105),(.377,.266),(.067,.230)],[],False)
    bench(500,[(-.114,.110),(.114,.110)],[(.070,.018),(1.928,.018),(1.928,.106),(.070,.232)],[],False)
