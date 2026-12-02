"""🎨 A mushroom heater balances a gold reflector over a cherry burner and a blue bottle housing."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/patio-heater",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.egg("foot","base","shade","powder-steel","y",[(0,0,.245,.245),(.045,0,.260,.260),(.075,0,.224,.224)])
    k.egg("housing","base","sky","powder-steel","y",[(.061,0,.216,.216),(.142,0,.227,.227),(.655,0,.203,.203),(.735,0,.096,.096)])
    k.egg("bottle","bottle","grass","bottle-steel","y",[(.042,0,.133,.133),(.101,0,.158,.158),(.497,0,.153,.153),(.579,0,.060,.060)])
    box("door","door","shade","powder-steel",0,.371,-.201,.128,.234,.013)
    k.egg("pole","pole","cream","stainless-brushed","y",[(.711,0,.042,.042),(1.67,0,.037,.037)])
    k.egg("head","burner-head","cherry","stainless-hot","y",[(1.64,0,.089,.089),(1.73,0,.102,.102),(2.019,0,.127,.127)])
    k.bead("control","knob","ink","plastic-black",(.102,1.742,0),(.024,.024,.025))
    k.egg("reflector","reflector","sunflower","alu-reflector","y",[(2.025,0,.395,.395),(2.044,0,.400,.400),(2.140,0,.322,.322),(2.219,0,.166,.166),(2.250,0,.038,.038)])
    for i in range(pick(7,5,3,1)):
        y=1.81+i*.029
        k.egg("screen-"+str(i),"burner-head","shade","stainless-hot","y",[(y,0,.113+.002*i,.113+.002*i),(y+.006,0,.113+.002*i,.113+.002*i)])
    if scale<=500:
        k.carried()
        k.near["bottle"].update(e=-.48,f=-.48,p=-.48)
        k.finish()
    story=text("A mushroom heater balances a gold reflector over a cherry burner and a blue bottle housing.","Ein Heizpilz trägt einen goldenen Reflektor über einem roten Brenner und einem blauen Flaschenschrank.")
    details=pick(text("Seven screen rings.","Sieben Gitterringe."),text("Five rings.","Fünf Ringe."),text("Three rings.","Drei Ringe."),text("One screen band.","Ein Gitterband."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
