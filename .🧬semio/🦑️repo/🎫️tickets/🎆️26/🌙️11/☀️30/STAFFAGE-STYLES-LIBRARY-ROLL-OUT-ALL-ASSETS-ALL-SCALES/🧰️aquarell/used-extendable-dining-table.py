"""🍽️ Faded beech butterfly table with a shim beneath the loose rear leg."""
from ra33_joinery import pages,pool,board
INK={"wood":("beech-aged","yellow-ochre-pale",.87),"pool":("beech-aged","burnt-sienna",.77),"leaf":("beech-pale","paper",.92),"apron":("beech-frame","burnt-sienna-pale",.84),"metal":("steel-zinc","ultramarine-pale",.75),"shim":("cardboard","burnt-sienna",.67)}
def paint(p,r,slides,knots):
    for side,b,x0,x1,x in [("west","top-left",0,.699,.100),("east","top-right",.701,1.4,1.30)]:
        board(p,side+"-top",b,"wood",4,x0,x1,.728,.750,-.450,.450)
        for tag,z in [("fore",.370),("hind",-.370)]:
            k="leg-rr" if side=="east" and z<0 else b
            p.cloud(side+tag,k,"apron",2.5,(x,.016 if k=="leg-rr" else 0,z,r*.72,r*.72,7),(x,.59,z,r,r,7),(x,.681,z,r,r,7))
            board(p,side+tag+"-apron",b,"apron",3,x0+.065,x1-.025,.612,.683,z-.015,z+.015)
        board(p,side+"-dark-lip",b,"pool",4.4,x0+.01,x1-.008,.727,.735,-.451,-.441)
        for j,u in enumerate(knots):p.dab(side+"-knot"+str(j),b,"pool",4.7,(x0+u,.75,.19-j*.27),(.033,.002,.013))
    for b,y in [("leaf-a",.681),("leaf-b",.703)]:board(p,b+"-fold",b,"leaf",3.7,.50,.70,y,y+.022,-.45,.45)
    for j,z in enumerate(slides):board(p,"runner"+str(j),"frame","metal",3,.201,1.198,.637,.681,z-.009,z+.009)
    board(p,"cardboard-shim","shim","shim",2,1.231,1.378,0,.014,-.407,-.328)
    pool(p,{"west-dark-lip","east-dark-lip",*[side+"-knot"+str(j) for side in ["west","east"] for j in range(len(knots))]})
pages("used-extendable-dining-table","ground",INK,[["Old beech extension table with a folding central leaf.","Alter Ausziehtisch aus Buche mit klappbarer Mittelplatte."],["A small cardboard wedge props the rear leg.","Ein kleiner Pappkeil stützt das hintere Bein."]],[0.7,0,0.63,0.36,0],[
    (lambda p:paint(p,.030,[-.234,.234],[.15,.42]),0.025,["Paired knots and separate steel runners.","Astpaare und einzelne Stahlschienen."],["Small hinge screws disappear.","Kleine Scharnierschrauben entfallen."]),
    (lambda p:paint(p,.033,[-.234,.234],[.35]),0.048,["One knot marks each old top half.","Ein Ast zeichnet jede alte Plattenhälfte."],["Fine splits disappear.","Feine Risse entfallen."]),
    (lambda p:paint(p,.042,[0],[]),0.09,["The runners read as one blue stroke.","Die Schienen wirken als ein blauer Strich."],["Knots disappear.","Äste entfallen."]),
    (lambda p:paint(p,.051,[0],[]),0.165,["The pale butterfly leaf opens between yellow washes.","Der helle Faltauszug öffnet sich zwischen gelben Lasuren."],["Fine shadow edges disappear in print.","Feine Schattenränder verschwinden im Druck."]),
])
