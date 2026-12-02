"""🔥 Mushroom patio heater in pale blue steel, warm burner wash and spun reflector."""
from math import sin,cos,pi
from board import ALL
from ra41_spun import pages,pool,spin
INK={"body":("powder-steel","ultramarine-pale",.85),"door":("powder-steel","ultramarine",.74),"metal":("stainless-brushed","ultramarine-pale",.80),"hot":("stainless-hot","burnt-sienna-pale",.90),"hood":("alu-reflector","paper",.93),"rubber":("plastic-black","sepia",.73),"bottle":("bottle-steel","yellow-ochre-pale",.82)}
def paint(p,n,vents,ribs):
    spin(p,"weighted-foot","base","door",2,[(0,0),(0,.213),(.015,.237),(.034,.225),(.042,.197),(.042,0)])
    for name,b,ink,a0,a1 in [("housing","base","body",-45,225),("hatch","door","door",225,315)]:
        steps=n if b=="base" else max(3,n//3)
        angles=[(a0+(a1-a0)*j/steps)*pi/180 for j in range(steps+1)]
        ring=[(r*cos(t),r*sin(t)) for r,seq in [(.211,angles),(.203,list(reversed(angles)))] for t in seq]
        profile=[list(p.local(b,(x,.105,z))[1:]) for x,z in ring]
        mat,sw,tone=INK[ink];lo=.101-p.s.bones[b]["frame"]["o"][1];hi=.666-p.s.bones[b]["frame"]["o"][1]
        for v in ALL:p.s._add(v,dict(id=name,bone=b,role="body",z=3,filled=True,tone=tone,swatch=sw,kind="poly",points=profile,closed=True,solid=dict(kind="extruded",sweep="u",z0=lo,z1=hi)))
        p.add(dict(id=name,bone=b,kind="extrude",material=mat,swatch=sw,tone=tone,role="body",profile=profile,plane="yz",**{"from":lo,"to":hi}))
    spin(p,"lower-collar","base","body",2.4,[(.040,0),(.040,.203),(.100,.211),(.104,.202),(.104,0)])
    spin(p,"housing-cap","base","body",3.3,[(.657,0),(.657,.209),(.687,.212),(.713,.204),(.730,.178),(.730,0)])
    spin(p,"gas-cylinder","bottle","bottle",2.6,[(.053,0),(.061,.114),(.10,.149),(.464,.149),(.524,.107),(.56,.054),(.56,0)])
    p.branch("pole","pole","metal",3,(0,.716,0,.031),(0,1.699,0,.031))
    spin(p,"burner","burner-head","hot",3.4,[(1.66,0),(1.67,.103),(1.797,.108),(1.816,.113),(2.005,.111),(2.017,.104),(2.017,0)])
    spin(p,"reflector","reflector","hood",4,[(2.079,.391),(2.082,.400),(2.09,.397),(2.144,.274),(2.209,.093),(2.229,.042),(2.229,0),(2.222,0),(2.20,.089),(2.136,.273),(2.079,.385)])
    p.dab("crown","reflector","metal",4.2,(0,2.231,0),(.046,.019,.046))
    p.dab("valve-knob","knob","rubber",4,(.106,1.74,0),(.016,.022,.021))
    for j,z in enumerate([-.165,.165]):p.dab("wheel"+str(j),"wheels","rubber",2.4,(-.247,.05,z),(.050,.050,.022))
    for j,y in enumerate(vents):p.branch("louvre"+str(j),"door","metal",3.6,(-.061,y,-.201,.004),(0,y,-.213,.004),(.061,y,-.201,.004))
    for j in range(ribs):
        a=2*pi*j/ribs;p.branch("guard"+str(j),"burner-head","metal",3.6,(.111*cos(a),1.807,.111*sin(a),.004),(.111*cos(a),2.006,.111*sin(a),.004))
    pool(p,{"louvre"+str(j) for j in range(len(vents))})
pages("🪑️objects/patio-heater","base",INK,[["Pale blue patio heater with a warm burner below a spun reflector.","Hellblauer Heizstrahler mit warmem Brenner unter einem gedrehten Reflektor."],["A narrow column rises from a wheeled bottle housing to the wide mushroom head.","Eine schmale Säule steigt vom fahrbaren Flaschenkasten zum breiten Pilzkopf."]],[0,0,0.225,0.21,0],[
    (lambda p:paint(p,24,[.23,.27,.31,.35],8),0.025,["Four louvres and eight guard rods.","Vier Schlitze und acht Schutzstäbe."],["Perforation dots disappear.","Lochpunkte entfallen."]),
    (lambda p:paint(p,18,[.25,.31],6),0.048,["Two broad louvres and six rods.","Zwei breite Schlitze und sechs Stäbe."],["Smaller louvres merge.","Kleine Schlitze gehen auf."]),
    (lambda p:paint(p,12,[.28],4),0.09,["Four pale rods enclose the warm head.","Vier helle Stäbe fassen den warmen Kopf."],["Tiny vent details disappear.","Winzige Lüftungsdetails entfallen."]),
    (lambda p:paint(p,9,[],2),0.165,["Two rods below a single pale canopy.","Zwei Stäbe unter einer hellen Haube."],["Louvres disappear.","Lüftungsschlitze entfallen."]),
])
