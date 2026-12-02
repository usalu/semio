"""🚰 Used kitchen sink cabinet with a swept tap, draining board and independent doors."""
from ra33_joinery import pages,pool,board
INK={"board":("melamine-chipboard-aged","yellow-ochre-pale",.82),"edge":("swollen-chipboard","burnt-sienna",.77),"blue":("foil-mdf-front","ultramarine-pale",.83),"pale":("foil-mdf-front","paper",.92),"top":("hpl-worktop","burnt-sienna-pale",.86),"steel":("stainless-steel-sink","ultramarine-pale",.77),"deep":("stainless-steel-sink","ultramarine",.74),"tap":("chrome-brass","ultramarine",.72),"felt":("moving-blanket","ultramarine-pale",.65)}
def paint(p,flutes,pulls,stain):
    board(p,"removal-felt","blanket","felt",1,0,.58,0,.013,-.6,.6)
    board(p,"toe-board","carcass","edge",2,.498,.518,.013,.162,-.596,.596)
    for j,z in enumerate([-.591,0,.591]):board(p,"gabled-board"+str(j),"carcass","board",2.5,0,.56,.162,.883,z-.009,z+.009)
    board(p,"floor","carcass","board",2.5,0,.558,.162,.180,-.6,.6)
    board(p,"shelf","carcass","board",2.6,.004,.542,.468,.485,-.581,-.02)
    for name,b,z0,z1,y0,y1,ink in [("sink-door","door-a",.002,.599,.162,.88,"blue"),("shelf-door","door-b",-.599,-.002,.162,.74,"pale"),("drawer-front","drawer",-.599,-.002,.742,.88,"blue")]:
        board(p,name,b,ink,3.8,.56,.579,y0,y1,z0,z1)
        if pulls:p.branch(name+"-handle",b,"tap",4,(.598,y1-.048,z0+.100,.007),(.602,y1-.048,z0+.238,.007))
    board(p,"drawer-box","drawer","board",3,.068,.556,.75,.769,-.56,-.044)
    for j,(x0,x1,z0,z1) in enumerate([(0,.145,-.6,.6),(.513,.6,-.6,.6),(.145,.513,-.6,.139),(.145,.513,.55,.6)]):board(p,"counter"+str(j),"worktop","top",4,x0,x1,.882,.921,z0,z1)
    board(p,"drainer","sink","steel",4.4,.050,.548,.919,.928,-.29,.138)
    board(p,"basin-floor","sink","deep",3,.148,.513,.759,.771,.138,.552)
    for j,(x0,x1,z0,z1) in enumerate([(.143,.15,.137,.552),(.510,.517,.137,.552),(.15,.51,.137,.144),(.15,.51,.546,.553)]):board(p,"basin-wall"+str(j),"sink","steel",4.2,x0,x1,.761,.927,z0,z1)
    p.branch("swept-tap","tap","tap",5,(.101,.926,.343,.017),(.105,1.027,.343,.015),(.137,1.055,.343,.015),(.193,1.052,.343,.013),(.217,1.016,.343,.012))
    for j,z in enumerate(flutes):p.branch("flute"+str(j),"sink","deep",4.6,(.117,.931,z,.003),(.458,.931,z,.003))
    if stain:board(p,"swollen-edge","carcass","edge",3,.475,.558,.177,.193,.018,.58)
    pool(p,{"swollen-edge",*["flute"+str(j) for j in range(len(flutes))]})
pages("used-kitchen-base-cabinet","floor",INK,[["Cream and blue sink unit with a weathered worktop.","Cremeblaue Spüleneinheit mit gebrauchter Arbeitsplatte."],["A recessed bowl and draining surface sit under the swept tap.","Vertieftes Becken und Abtropffläche liegen unter dem gebogenen Hahn."]],[0.3,0,0.28,0.53,0],[
    (lambda p:paint(p,[-.23,-.16,-.09,-.02,.05],True,True),0.025,["Five flutes cross the drainer.","Fünf Rillen queren die Abtropffläche."],["Braided hose details disappear.","Geflechtdetails der Schläuche entfallen."]),
    (lambda p:paint(p,[-.19,-.05,.06],True,True),0.048,["Three wet lines mark the drainer.","Drei feuchte Linien markieren die Abtropffläche."],["Small fittings dissolve.","Kleine Beschläge entfallen."]),
    (lambda p:paint(p,[-.10],True,False),0.09,["One blue flute and separate pulls.","Eine blaue Rille und einzelne Griffe."],["The swollen chipboard edge disappears.","Die gequollene Kante entfällt."]),
    (lambda p:paint(p,[],False,False),0.165,["A dark basin and curled tap remain.","Dunkles Becken und gebogener Hahn bleiben."],["Fine grooves and pulls dissolve.","Feine Rillen und Griffe entfallen."]),
])
