"""🚪 Three cream foil doors with a cool mirror on the central leaf."""
from ra33_joinery import pages,pool,board
INK={"foil":("foil-chipboard","yellow-ochre-pale",.80),"shade":("foil-chipboard","burnt-sienna-pale",.82),"steel":("chromed-steel","ultramarine",.74),"mirror":("mirror-glass","ultramarine-pale",.85),"light":("mirror-glass","paper",.96),"wood":("beech-knob","burnt-sienna",.82),"back":("hdf-back","burnt-sienna-pale",.76),"felt":("moving-blanket","ultramarine-pale",.68)}
def paint(p,reflections,knob,clip):
    board(p,"felt","blanket","felt",1,.004,1.496,0,.012,-.24,.28)
    board(p,"back","carcass","back",2,0,1.50,.072,2.012,.284,.290)
    for b,x0,x1,y0,y1 in [("side-l",0,.018,.012,2.012),("side-r",1.482,1.50,.012,2.012),("partition",.491,.51,.088,1.996),("bottom",.018,1.482,.071,.089),("top",.018,1.482,1.993,2.012)]:board(p,b+"-board",b,"foil",2.4,x0,x1,y0,y1,-.25,.285)
    board(p,"toe-board","plinth","shade",2.8,.016,1.484,.012,.072,-.231,-.214)
    for j,y in enumerate([.453,.813,1.173,1.533,1.673],1):
        b="shelf-"+str(j) if j<5 else "hat-shelf"
        board(p,b+"-board",b,"foil",3,.018 if j<5 else .508,.491 if j<5 else 1.482,y,y+.018,-.235,.285)
    p.branch("clothes-rail","rail","steel",3,(.510,1.61,.02,.014),(1.481,1.61,.02,.014))
    for j,(lo,hi) in enumerate([(.002,.499),(.501,.999),(1.001,1.498)],1):
        b="door-"+str(j)
        board(p,b+"-leaf",b,"shade" if j==2 else "foil",4,lo,hi,.074,2.010,-.266,-.25)
    board(p,"mirror","door-2","mirror",5,.569,.93,.315,1.71,-.271,-.266)
    for j,(x,y) in enumerate(reflections):
        p.branch("glass-light"+str(j),"door-2","light",5.2,(x,y,-.272,.014),(x+.09,y+.19,-.272,.017))
    if knob:p.dab("wood-knob","door-1","wood",5,(.464,1.013,-.278),(.016,.016,.013))
    if clip:board(p,"top-bracket","bracket","steel",3,.716,.777,2.01,2.042,.222,.242)
    pool(p,{"glass-light"+str(j) for j in range(len(reflections))})
pages("used-hinged-wardrobe","ground",INK,[["Cream wardrobe with a long middle mirror.","Cremefarbener Schrank mit langem Mittelspiegel."],["Three tall doors open over two unequal storage bays.","Drei hohe Türen öffnen sich vor zwei ungleichen Schrankfächern."]],[0.75,0,0.7,0.24,0],[
    (lambda p:paint(p,[(.61,.54),(.71,1.14)],True,True),0.025,["Two white reflection strokes and a wooden knob.","Zwei weiße Reflexstreifen und ein Holzknauf."],["The foil grain disappears.","Die Folienmaserung entfällt."]),
    (lambda p:paint(p,[(.67,1.03)],True,True),0.048,["One reflection crosses the mirror.","Ein Reflex quert den Spiegel."],["Fine mirror edging disappears.","Feine Spiegeleinfassung entfällt."]),
    (lambda p:paint(p,[],True,False),0.09,["The blue pane remains as one wash.","Die blaue Scheibe bleibt als Lasur."],["The top bracket disappears.","Die obere Lasche entfällt."]),
    (lambda p:paint(p,[],False,False),0.165,["One cool panel divides pale doors.","Ein kühles Feld gliedert die hellen Türen."],["Door knobs disappear.","Türknäufe entfallen."]),
])
