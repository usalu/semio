"""🗺️ Gabled larch noticeboard with an old park map beneath a hinged glazed door."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-48-study"
def board(s,paths,crack,moss):
    f=Fig("used-park-noticeboard","🪑️objects/used-park-noticeboard",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,16)],c,m,order,zc=(z1+z0)/2)
    for tag,z in [("l",.81),("r",-.81)]:
        b="post-"+tag
        box("point-foot-"+tag,"footing-"+tag,-.20,.20,-.8,0,z-.20,z+.20,"cream","concrete-weathered",1.01)
        box("shoe-"+tag,b,-.065,.065,.012,.190,z-.065,z+.065,"teal-flat","zinc-weathered",1.10)
        box("larch-"+tag,b,-.060,.060,.060,2.13,z-.060,z+.060,"burnt-orange-flat" if tag=="l" else "mustard-flat","larch-weathered" if tag=="l" else "larch-fresh",1.12)
        for k,y in enumerate([.102,.160]):
            f.orb(f"bolt-{tag}-{k}",b,(.065,y,z),(.006,.011,.011),"brown-black","zinc-weathered",1.14)
    box("case-back","case",-.046,-.030,.978,1.922,-.722,.722,"teal-flat","plywood-painted",1.20)
    box("cork","case",-.030,-.018,.987,1.913,-.716,.716,"burnt-orange-flat","softboard",1.22)
    box("faded-map","case",-.018,-.016,1.03,1.87,-.595,.595,"cream","poster-paper",1.25)
    for j,(y,z,ry,rz) in enumerate([(1.61,-.30,.158,.214),(1.32,.231,.128,.269),(1.73,.251,.084,.173)]):
        f.orb("map-park-"+str(j),"case",(-.015,y,z),(.001,ry,rz),"mustard-flat" if j==1 else "teal-flat","poster-paper",1.27)
    for i,points in enumerate(paths):
        f.path("map-path-"+str(i),"case",[(-.012,y,z,.004) for y,z in points],"burnt-orange-flat","poster-paper",1.29)
    for b,x0,x1,lo,hi,wide,c,stock,level in [("case",-.044,.043,.95,1.95,.75,"teal-flat","larch-painted",1.31),("door",.045,.080,.95,1.95,.75,"burnt-orange-flat","larch-painted",1.36)]:
        t=.060 if b=="door" else .029
        box(b+"-bottom",b,x0,x1,lo,lo+t,-wide,wide,c,stock,level)
        box(b+"-top",b,x0,x1,hi-t,hi,-wide,wide,c,stock,level)
        for j,z in enumerate([-wide+t/2,wide-t/2]):
            box(b+"-stile-"+str(j),b,x0,x1,lo+t,hi-t,z-t/2,z+t/2,c,stock,level)
    f.path("door-hinge","door",[(.080,1.950,-.69,.008),(.080,1.950,.69,.008)],"mustard-flat","zinc-weathered",1.40)
    for j,z in enumerate([-.55,.5]):
        f.path("glass-reflection-"+str(j),"door",[(.064,1.805,z,.003),(.064,1.848,z+.043,.003)],"cream","laminated-glass",1.39)
    if crack:
        for i,(y,z) in enumerate([(1.57,-.44),(1.64,-.31),(1.51,-.22),(1.43,-.35)]):
            f.path("glass-fracture-"+str(i),"door",[(.065,1.54,-.34,.0018),(.065,(y+1.54)/2+.008,(z-.34)/2,.0018),(.065,y,z,.0018)],"brown-black","laminated-glass",1.40)
    f.orb("door-lock","door",(.083,1.008,0),(.009,.014,.014),"mustard-flat","zinc-weathered",1.42)
    for tag,z in [("l",.70),("r",-.70)]:
        f.path("spring-"+tag,"strut-"+tag,[(0,1.55,z,.009),(.025,1.76,z,.009)],"brown-black","gas-spring",1.32)
        f.path("piston-"+tag,"rod-"+tag,[(.025,1.76,z,.005),(.045,1.927,z,.005)],"mustard-flat","gas-spring",1.33)
    f.slab("rear-roof","roof",[(-.28,1.999),(0,2.145),(0,2.164),(-.28,2.018)],-.96,.96,"teal-flat","roof-deck",1.48)
    f.slab("front-roof","roof",[(0,2.145),(.28,1.999),(.28,2.018),(0,2.164)],-.96,.96,"burnt-orange-flat","roof-deck",1.49)
    f.slab("zinc-ridge","roof",[(-.08,2.129),(0,2.172),(.08,2.129),(.076,2.122),(0,2.164),(-.076,2.122)],-.96,.96,"mustard-flat","titanium-zinc",1.51)
    if moss:
        f.slab("roof-moss","roof",[(-.254,2.031),(-.11,2.107),(-.111,2.114),(-.255,2.038)],.36,.62,"teal-flat","moss",1.52)
    ch=decisions(("Gabled park map case between one weathered and one renewed larch post.","Parkschaukasten mit Giebeldach zwischen altem und erneuertem Lärchenpfosten."),("Orange paths cross the faded paper map. Slender glass reflections follow the top-hinged door when it opens.","Wege durchziehen die verblichene Papierkarte. Schmale Glasreflexe folgen der oben angeschlagenen Tür beim Öffnen."),(f"{len(paths)} routes drawn on the map.",f"{len(paths)} Wege auf der Karte dargestellt."),("Fine paper lettering is omitted.","Feine Kartenbeschriftung entfällt."))
    f.write(ch,ch,{"en":"Used larch noticeboard with municipal park map.","de":"Gebrauchter Lärchenschaukasten mit städtischem Parkplan."} if s==50 else None)
if __name__=="__main__":
    main=[(1.1,-.48),(1.26,-.33),(1.39,-.17),(1.42,.09),(1.66,.25),(1.79,.49)]
    spur=[(1.39,-.17),(1.58,-.16),(1.74,-.42)]
    south=[(1.42,.09),(1.28,.21),(1.15,.42)]
    board(50,[main,spur,south,[(1.26,-.33),(1.32,-.49)]],True,True)
    board(100,[main,spur,south],True,True)
    board(200,[main,south],True,False)
    board(500,[main],False,False)
