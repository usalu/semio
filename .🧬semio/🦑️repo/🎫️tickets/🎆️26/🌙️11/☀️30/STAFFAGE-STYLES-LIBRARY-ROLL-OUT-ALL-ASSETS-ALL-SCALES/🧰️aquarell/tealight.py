"""🕯️ Foil tea candle with a shallow wax pool and a separately flickering flame tip."""
from ra41_spun import pages,pool,spin
INK={"foil":("aluminium-cup","ultramarine-pale",.84),"edge":("aluminium-cup","ultramarine",.74),"wax":("paraffin","paper",.96),"wick":("wick-cotton","sepia",.82),"fire":("flame","yellow-ochre-pale",.95),"ember":("flame","burnt-sienna",.76)}
def paint(p,creases,heart,tip):
    spin(p,"foil","cup","foil",(3.3,3.3,2),[(0,0),(0,.0175),(.001,.0187),(.0147,.0188),(.016,.019),(.016,.0182),(.002,.0181),(.001,.0170),(.001,0)])
    spin(p,"soft-wax","wax","wax",(2.5,2.5,3),[(.001,0),(.001,.0175),(.0138,.018),(.0148,.0174),(.0144,.010),(.0135,0)])
    p.branch("wick","wick","wick",3.7,(0,.0137,0,.001),(.0003,.0186,0,.001),(.0006,.0215,0,.0007))
    p.cloud("flame-body","flame-body","ember",4,(0,.0185,0,.001,.001),(0,.024,0,.0039,.0038),(.0005,.0307,0,.0020,.0021))
    p.cloud("flame-tip","flame-tip","fire",4.4,(0,.0252,0,.0028,.0027),(.0005,.0323,0,.0024,.0023),(tip,.0405,0,.0005,.0005))
    if heart:p.dab("yellow-heart","flame-body","fire",4.6,(.0003,.0243,-.0024),(.0016,.0026,.0008))
    for j,x in enumerate(creases):
        z=-(.01865**2-x*x)**.5
        p.branch("crease"+str(j),"cup","edge",3.6,(x,.002,z,.0005),(x+.0004,.0124,z,.0005))
    pool(p,{"yellow-heart",*["crease"+str(j) for j in range(len(creases))]})
pages("🪑️objects/tealight","cup",INK,[["A small foil cup holds white wax and an ochre flame.","Ein kleiner Folienbecher fasst weißes Wachs und eine Ockerflamme."],["The flame tip narrows over a short burnt wick.","Die Flammenspitze verjüngt sich über einem kurzen verkohlten Docht."]],[0,0,0.017,0.014,0],[
    (lambda p:paint(p,[-.009,0,.009],True,.003),0.0025,["Three foil creases and a pale flame heart.","Drei Folienfalten und ein heller Flammenkern."],["Wax pores disappear.","Wachsporen entfallen."]),
    (lambda p:paint(p,[-.006,.007],True,.0026),0.0040,["Two creases catch pigment.","Zwei Falten sammeln Pigment."],["Smaller wax marks merge.","Kleine Wachsspuren gehen auf."]),
    (lambda p:paint(p,[.004],False,.0024),0.0065,["One crease marks the shallow cup.","Eine Falte zeichnet den flachen Becher."],["The flame heart disappears.","Der Flammenkern entfällt."]),
    (lambda p:paint(p,[],False,.0021),0.008,["Separate flickering flame sections above white wax.","Getrennte flackernde Flammensegmente über weißem Wachs."],["Foil creases disappear.","Folienfalten entfallen."]),
])
