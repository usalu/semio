"""☀️ Contoured robinia lounger over two buried concrete footings."""
from ra33_joinery import pages,pool,board
INK={"wood":("robinia-weathered","yellow-ochre-pale",.87),"pool":("robinia-weathered","burnt-sienna-pale",.82),"steel":("steel-coated-weathered","ultramarine",.74),"foot":("concrete-c25","ultramarine-pale",.62),"rust":("steel-rusted","burnt-sienna",.80)}
def paint(p,stations,half,marks):
    for tag,x,h in [("head",.50,.444),("foot",1.55,.345)]:
        board(p,tag+"-foundation","footing-"+tag,"foot",1,x-.15,x+.15,-.5,0,-.40,.40)
        for side,z in [("near",-.265),("far",.265)]:board(p,tag+side,"leg-"+tag,"steel",2,x-.031,x+.031,0,h,z-.029,z+.029)
    profile=[(.008,.707),(.13,.681),(.36,.550),(.59,.401),(.754,.327),(.873,.295),(.992,.293),(1.24,.317),(1.52,.328),(1.73,.315),(1.991,.264)]
    for side,z in [("near",-.294),("far",.294)]:
        for b,points in [("stringer-back",profile[:6]),("stringer-leg",profile[5:])]:p.branch(b+side,b,"steel",2.4,*[(x,y,z,.021) for x,y in points])
    for j,(x,y) in enumerate(stations):
        b="stringer-back" if x<.873 else "stringer-leg"
        board(p,"seat-board"+str(j),b,"pool" if j in marks else "wood",3,max(0,x-half),min(2,x+half),y-.020,y+.020,-.35,.35)
    if marks:p.dab("weather-pool","leg-head","rust",3,(.507,.128,-.293),(.022,.025,.004))
    pool(p,{"weather-pool"})
pages("used-sun-lounger-bench","ground",INK,[["Weathered slats follow the dip and knee rise of a park lounger.","Verwitterte Latten folgen Mulde und Knieanstieg der Parkliege."],["Two blue stringers bridge separate buried concrete footings.","Zwei blaue Wangen überspannen getrennte Betonfundamente."]],[1,0,0.92,0.35,0],[
    (lambda p:paint(p,[(.040,.744),(.15,.71),(.26,.658),(.37,.588),(.49,.510),(.60,.444),(.72,.384),(.84,.357),(.97,.352),(1.11,.361),(1.25,.373),(1.39,.38),(1.53,.379),(1.67,.370),(1.82,.354),(1.96,.333)],.044,[2,7,12]),0.025,["Sixteen slats with three weathered bands.","Sechzehn Latten mit drei Witterungsbändern."],["Fine checks disappear.","Feine Holzrisse entfallen."]),
    (lambda p:paint(p,[(.050,.743),(.19,.686),(.34,.609),(.48,.521),(.62,.425),(.77,.37),(.92,.351),(1.08,.357),(1.24,.37),(1.40,.377),(1.56,.379),(1.73,.366),(1.95,.333)],.052,[3,9]),0.048,["Thirteen slats define the curve.","Dreizehn Latten zeichnen die Kurve."],["Individual grain disappears.","Einzelne Maserlinien entfallen."]),
    (lambda p:paint(p,[(.065,.735),(.28,.65),(.49,.516),(.70,.390),(.92,.354),(1.15,.366),(1.38,.378),(1.62,.374),(1.92,.339)],.075,[4]),0.09,["Nine broader seat strokes.","Neun breitere Sitzstriche."],["Narrow slat spaces merge.","Schmale Lattenabstände gehen auf."]),
    (lambda p:paint(p,[(.092,.730),(.39,.579),(.68,.402),(.985,.354),(1.31,.375),(1.62,.373),(1.91,.336)],.091,[]),0.165,["Seven washes outline the rolling seat.","Sieben Lasuren zeichnen die geschwungene Liege."],["Rust spots disappear.","Rostflecken entfallen."]),
])
