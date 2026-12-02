"""🌬 Reclaimed outdoor heat pump with an exposed axial fan, radial guard, fin bank and capped unions."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-70-study"
def pump(s,hoops,spokes,fins,facets):
    f=Fig("used-air-water-heat-pump-monobloc","🧱️components/used-air-water-heat-pump-monobloc",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([-.4,-.05,.30]):
        box("runner-"+str(j),"pallet",x,x+.10,0,.022,-.6,.6,"burnt-orange-flat","pallet-softwood",1.01)
        for k,z in enumerate([-.6,-.0725,.455]):box("pallet-foot-"+str(j)+str(k),"pallet",x,x+.10,.022,.1,z,z+.145,"mustard-flat","pallet-softwood",1.02)
    for k,z in enumerate([-.6,-.0725,.455]):box("crossrail-"+str(k),"pallet",-.4,.4,.10,.122,z,z+.145,"burnt-orange-flat","pallet-softwood",1.03)
    for j,x in enumerate([-.4,-.218,-.073,.115,.255]):box("deck-"+str(j),"pallet",x,x+.145,.122,.144,-.6,.6,"mustard-flat","pallet-softwood",1.04)
    for j,z in enumerate([-.43,.37]):
        box("stand-foot-"+str(j),"console",-.3,.3,.144,.174,z,z+.06,"burnt-orange-flat","galvanised-steel",1.07)
        for k,x in enumerate([-.245,.195]):box("pedestal-"+str(j)+str(k),"console",x,x+.048,.174,.417,z,z+.06,"teal-flat","galvanised-steel",1.08)
        box("rubber-rail-"+str(j),"console",-.26,.24,.417,.444,z,z+.06,"burnt-orange-flat","epdm-rubber",1.09)
    box("base-pan","unit",-.30,.260,.444,.504,-.56,.56,"teal-flat","galvanised-steel",1.12)
    box("compressor-shroud","unit",-.30,.25,.504,1.684,.20,.56,"cream","powder-coat-faded",1.13)
    box("rear-evaporator","unit",-.300,-.272,.504,1.684,-.56,.20,"teal-flat","aluminium-fins",1.12)
    box("side-evaporator","unit",-.30,.20,.504,1.684,-.56,-.535,"teal-flat","aluminium-fins",1.12)
    for j in range(fins):
        y=.53+j*1.12/max(1,fins-1)
        box("coil-rib-"+str(j),"unit",-.30,.19,y,y+.009,-.562,-.558,"mustard-flat","aluminium-fins",1.14)
    box("top-cover","unit",-.31,.27,1.684,1.744,-.57,.57,"mustard-flat","powder-coat-faded",1.30)
    def face(tag,b,points,x,u,c,m,l):
        o=f.basis(b)[1];local=[(y-o[1],z-o[2]) for z,y in points]
        f.shape(kit.VIEWS,{**f.base(tag,b,c,l,"body"),"kind":"poly","points":kit.pts(local),"closed":True,"solid":{"kind":"extruded","sweep":"u","z0":x-o[0],"z1":u-o[0]}})
        f.solid(tag,"extrude",b,c,m,"body",{"profile":kit.pts(local),"plane":"yz","from":x-o[0],"to":u-o[0]})
    for j,(z,w,y,v) in enumerate([(-.56,.56,.504,.8145),(-.56,.56,1.474,1.684),(-.56,-.50,.8145,1.474),(.16,.56,.8145,1.474)]):
        box("front-fascia-"+str(j),"unit",.249,.26,y,v,z,w,"cream","powder-coat-faded",1.16)
    def circle(r,t):return (-.17+r*math.cos(t),1.144+r*math.sin(t))
    for j,(sx,sy) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)]):
        edge=[(-.17+sx*.330*math.cos(i*math.pi/2/6),1.144+sy*.330*math.sin(i*math.pi/2/6)) for i in range(7)]
        face("intake-corner-"+str(j),"unit",[(-.17+sx*.330,1.144+sy*.330),*edge],.249,.260,"cream","powder-coat-faded",1.17)
    for j,t in enumerate([0,2.0944,4.1888]):
        face("fan-blade-"+str(j),"fan",[circle(r,t+a) for r,a in [(.046,0),(.185,-.28),(.275,-.18),(.255,.38),(.175,.54),(.067,.38)]],.162,.209,"burnt-orange-flat","pp-gf",1.18)
    f.run("fan-hub","fan",[(.15,1.144,.075,.075,2),(.215,1.144,.068,.068,2)],"mustard-flat","pp-gf",1.19,zc=-.17)
    for k,r in enumerate(hoops):
        for j in range(facets):
            a=2*math.pi*j/facets;b=2*math.pi*(j+1)/facets
            face(f"guard-{k}-{j}","unit",[circle(r,a),circle(r,b),circle(r-.007,b),circle(r-.007,a)],.266,.292,"mustard-flat","coated-wire",1.21)
    for i in range(spokes):
        t=i*2*math.pi/spokes;z,y=circle(.322,t)
        f.path("guard-spoke-"+str(i),"unit",[(.295,1.144,-.17,.0035),(.295,y,z,.0035)],"teal-flat","coated-wire",1.22)
    box("rating-plate","unit",.260,.263,1.4,1.48,.30,.42,"teal-flat","painted-steel",1.24)
    for j,z in enumerate([.32,.46]):f.run("hydraulic-port-"+str(j),"unit",[(-.36,.624,.021,.021,2),(-.30,.624,.021,.021,2)],"burnt-orange-flat","copper-oxidised",1.14,zc=z)
    for shape in f.views["plan"]:
        if shape["id"]=="top-cover":shape["z"]=1.40
    ch=decisions(("Palletised monobloc with round fan guard, faded cover and side evaporator.","Palettierter Monoblock mit rundem Lüftergitter, verblichener Haube und seitlichem Verdampfer."),("Three swept fan blades rotate independently behind concentric guard rings.","Drei geschwungene Lüfterblätter drehen sich unabhängig hinter konzentrischen Schutzringen."),(f"{fins} horizontal fin lines.",f"{fins} waagerechte Lamellenlinien."),("Small cabinet screws are omitted.","Kleine Gehäuseschrauben entfallen."))
    f.write(ch,ch,{"en":"Used air-to-water heat-pump monobloc.","de":"Gebrauchte Luft-Wasser-Monoblockwärmepumpe."} if s==50 else None)
if __name__=="__main__":
    pump(50,[.329,.251,.169,.088],12,20,24)
    pump(100,[.329,.224,.117],10,13,20)
    pump(200,[.329,.170],8,8,16)
    pump(500,[.329],6,4,12)
