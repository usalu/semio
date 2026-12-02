"""♨ Eight upright panel radiators between tube-rack ends with one independently removable unit."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-72-study"
def emitters(s,channels,slots,labels):
    f=Fig("used-panel-radiator-pallet","🧱️components/used-panel-radiator-pallet",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.4,-.05,.30]):
        box("lower-runner-"+str(i),"pallet",0,1.20,0,.022,z,z+.10,"burnt-orange-flat","softwood",1.01)
        for j,x in enumerate([0,.53,1.06]):box("foot-"+str(i)+str(j),"pallet",x,x+.14,.022,.1,z,z+.10,"mustard-flat","softwood",1.02)
    for j,x in enumerate([0,.53,1.06]):box("crossrail-"+str(j),"pallet",x,x+.14,.1,.122,-.4,.4,"burnt-orange-flat","softwood",1.03)
    for j,(a,b) in enumerate([(-.4,-.255),(-.203,-.103),(-.072,.072),(.103,.203),(.255,.4)]):box("deck-"+str(j),"pallet",0,1.2,.122,.144,a,b,"mustard-flat","softwood",1.04)
    for j,x in enumerate([.18,.86]):box("batten-"+str(j),"pallet",x,x+.08,.144,.224,-.4,.4,"burnt-orange-flat","softwood",1.05)
    for j,x in enumerate([.010,1.165]):
        for k,z in enumerate([-.4,.37]):box("rack-upright-"+str(j)+str(k),"pallet",x,x+.03,.144,.77,z,z+.03,"teal-flat","rack-steel",1.16)
        box("rack-top-"+str(j),"pallet",x,x+.03,.77,.80,-.4,.4,"teal-flat","rack-steel",1.17)
    for i,z in enumerate([-.4015,-.3,-.2,-.1,0,.1,.2,.3]):
        b="radiator" if i==0 else "stack"
        for k,l in enumerate([z,z+.080]):box("panel-"+str(i)+str(k),b,.0615,1.0585,.224,.824,l,l+.020,"cream","painted-steel",1.10+i*.001)
        box("grille-"+str(i),b,.0615,1.0585,.810,.822,z+.020,z+.080,"mustard-flat","painted-steel",1.12)
        for j,x in enumerate(slots):box("vent-"+str(i)+str(j),b,x,x+.022,.822,.8227,z+.028,z+.072,"teal-flat","painted-steel",1.13)
        if i in [0,7]:
            for j in range(channels):
                x=.095+j*.925/max(1,channels-1)
                box("pressed-flute-"+str(i)+str(j),b,x,x+.009,.250,.798,z-.001 if i==0 else z+.10,z+.001 if i==0 else z+.101,"mustard-flat","painted-steel",1.15)
    for i,x in enumerate([.390,.710]):
        for k,(y,v,z,w) in enumerate([(.2225,.224,-.3015,.4015),(.824,.8255,-.3015,.4015),(.224,.824,-.3015,-.300),(.224,.824,.4,.4015)]):box("webbing-"+str(i)+str(k),"stack",x,x+.05,y,v,z,w,"burnt-orange-flat","polyester",1.18)
    f.run("valve-head","radiator",[(1.06,.764,.016,.016,2),(1.075,.764,.016,.016,2),(1.081,.764,.026,.026,2),(1.15,.764,.023,.023,2)],"mustard-flat","abs-plastic",1.19,zc=-.3515)
    for j,x in enumerate([.21,.86]):box("hanger-"+str(j),"radiator",x,x+.040,.415,.645,-.4365,-.399,"teal-flat","steel",1.15)
    if labels:box("stock-label","radiator",.70,.85,.66,.72,-.404,-.402,"teal-flat","painted-steel",1.19)
    ch=decisions(("Eight radiators stand on edge between steel rack ends, with seven held by a pair of belts.","Acht Heizkörper stehen hochkant zwischen Stahlrahmen. Zwei Gurte fassen sieben davon zusammen."),("The front emitter carries its thermostat and can be lifted separately.","Der vordere Heizkörper trägt seinen Thermostat und lässt sich einzeln anheben."),(f"{channels} pressed channels on each outer panel.",f"{channels} Prägesicken je Außenplatte."),("Perforated grille detail is reduced to representative slots.","Das Lochgitter ist auf einzelne Schlitze reduziert."))
    f.write(ch if s!=500 else None,ch,{"en":"Pallet of used panel radiators.","de":"Palette gebrauchter Plattenheizkörper."} if s==50 else None)
if __name__=="__main__":
    emitters(50,23,[.10,.19,.28,.37,.46,.55,.64,.73,.82,.91,1],True)
    emitters(100,15,[.10,.25,.40,.55,.70,.85,1],True)
    emitters(200,9,[.14,.42,.70,.98],False)
    emitters(500,5,[.24,.84],False)
