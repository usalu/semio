"""👞 Three shallow tilting shoe pockets in a cream cabinet on blue felt."""
from ra33_joinery import pages,pool,board
INK={"foil":("chipboard-foil","yellow-ochre-pale",.84),"shade":("chipboard-foil","burnt-sienna-pale",.83),"light":("chipboard-foil","paper",.91),"metal":("brushed-steel","ultramarine",.74),"back":("hdf-back","burnt-sienna",.71),"felt":("polyester-nonwoven","ultramarine-pale",.70)}
def paint(p,loops,cheeks,tab):
    board(p,"underfelt","blanket","felt",1,-.030,.57,0,.015,-.45,.45)
    board(p,"rear-panel","carcass","back",2,0,.007,.075,1.465,-.40,.40)
    for side,z in [("near",-.392),("far",.392)]:board(p,side+"-upright","carcass","foil",2.5,.003,.155,.015,1.451,z-.008,z+.008)
    for j,y in enumerate([.075,.525,.983,1.449]):board(p,"fixed-sill"+str(j),"carcass","shade",2.6,.003,.169,y,y+.016,-.40,.40)
    for j,y in enumerate([.077,.535,.993],1):
        b="flap-"+str(j)
        board(p,b+"-front",b,"shade" if j==2 else "foil",3,.154,.171,y,y+.455,-.398,.398)
        p.cloud(b+"-sloping-tray",b,"light",2.8,(.149,y+.021,0,.008,.36,20),(.037,y+.223,0,.008,.36,20))
        if cheeks:
            for tag,z in [("one",-.365),("two",.365)]:board(p,b+tag,b,"foil",2.9,.05,.15,y+.055,y+.242,z-.007,z+.007)
        if j in loops:p.branch(b+"-pull",b,"metal",3.3,(.171,y+.4,-.062,.007),(.192,y+.4,-.052,.008),(.192,y+.4,.052,.008),(.171,y+.4,.062,.007))
    if tab:board(p,"anti-tip-tab","carcass","metal",2,0,.040,1.465,1.490,-.312,-.286)
pages("used-shoe-cabinet","floor",INK,[["Three tilt-out shoe pockets on a blue pad.","Drei kippbare Schuhfächer auf blauer Unterlage."],["Thin angled trays nest inside a tall shallow shell.","Dünne schräge Ablagen stecken in einem hohen flachen Korpus."]],[0.27,0,0.27,0.39,0],[
    (lambda p:paint(p,[1,2,3],True,True),0.025,["Three steel pulls with tray cheeks.","Drei Stahlgriffe mit Fachwangen."],["Wood scratches disappear.","Holzkratzer entfallen."]),
    (lambda p:paint(p,[1,2,3],False,True),0.048,["Three pulls mark the pocket mouths.","Drei Griffe zeichnen die Fachmündungen."],["Inner cheeks merge.","Innenwangen gehen auf."]),
    (lambda p:paint(p,[1,2,3],False,False),0.09,["Three pale pockets and blue pulls.","Drei helle Fächer und blaue Griffe."],["The anti-tip tab disappears.","Die Kippsicherung entfällt."]),
    (lambda p:paint(p,[2],False,False),0.165,["One dark pull anchors the middle pocket.","Ein dunkler Griff verankert das Mittelfach."],["Outer pulls disappear.","Äußere Griffe entfallen."]),
])
