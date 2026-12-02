"""🛏️ Two pale ticking mattresses laid over a dismantled pine bed and paired slat bases."""
from ra33_joinery import pages,pool,board
INK={"pine":("pine-aged","burnt-sienna-pale",.86),"rail":("spruce-batten","burnt-sienna",.72),"slat":("birch-slat","yellow-ochre-pale",.83),"linen":("ticking-faded","paper",.96),"stripe":("ticking-faded","ultramarine-pale",.82),"felt":("moving-blanket","ultramarine-pale",.68),"bits":("hardware-bag","sepia",.73)}
def paint(p,n,lines,bag):
    board(p,"folded-felt","blanket","felt",1,-.02,2.38,0,.007,-.90,.90)
    board(p,"centre-stretcher","beam","rail",2,.08,2.127,.007,.08,-.021,.021)
    for side,z0,z1 in [("l",.010,.795),("r",-.795,-.010)]:
        z=.82 if side=="l" else -.82;b="base-"+side
        board(p,"side-rail"+side,"rail-"+side,"pine",2,.10,2.105,.007,.206,z-.016,z+.016)
        for tag,h in [("one",z0+.017),("two",z1-.017)]:board(p,side+tag,b,"rail",2.5,.103,2.102,.08,.143,h-.016,h+.016)
        for j in range(n):
            x=.15+j*1.89/(n-1)
            board(p,side+"-birch"+str(j),b,"slat",2.8,x-.02,x+.02,.143,.152,z0,z1)
        h=(z0+z1)/2;b="mattress-"+side
        p.cloud(b+"-pad",b,"linen",4.1,(1.102,.276,h,.974,.380,8),(1.102,.303,h,1,.400,9),(1.102,.445,h,1,.400,9),(1.102,.476,h,.976,.382,8))
        for j,x in enumerate(lines):board(p,side+"-stripe"+str(j),b,"stripe",4.4,x-.012,x+.012,.475,.477,h-.360,h+.360)
    for b,x0,x1,u,v in [("headboard",.10,1.02,.428,.959),("footboard",1.686,2.106,1.742,1.787)]:
        for j,z in enumerate([-.80,.80]):board(p,b+"-post"+str(j),b,"pine",3,x0,x1,.205,.277,z-.034,z+.034)
        board(p,b+"-panel",b,"pine",3,u,v,.228,.255,-.764,.764)
    board(p,"centre-foot","leg","pine",3,1.102,1.236,.151,.219,-.035,.035)
    if bag:p.dab("hardware-bag","ground","bits",2,(2.25,.029,-.593),(.084,.023,.060))
    pool(p,{side+"-stripe"+str(j) for side in "lr" for j in range(len(lines))})
pages("used-double-bed","ground",INK,[["Pale ticking mattresses over a flat-packed pine frame.","Helle Drellmatratzen auf einem flach gepackten Kieferngestell."],["Two parallel mattresses cover two independently moving slat carriers.","Zwei parallele Matratzen bedecken zwei unabhängig bewegliche Lattenroste."]],[1.17,0,1.13,0.77,0],[
    (lambda p:paint(p,9,[.29,.53,.77,1.01,1.25,1.49,1.73,1.97],True),0.025,["Eight ticking bands cross each mattress.","Acht Drellbänder queren jede Matratze."],["Individual stitches disappear.","Einzelne Stiche entfallen."]),
    (lambda p:paint(p,6,[.43,.85,1.28,1.70],True),0.048,["Four wider bands and six slats.","Vier breitere Bänder und sechs Latten."],["Small fittings join the bag.","Kleine Beschläge gehen im Beutel auf."]),
    (lambda p:paint(p,4,[.70,1.48],False),0.09,["Two bands mark the paired bedding.","Zwei Bänder zeichnen das Matratzenpaar."],["The hardware pouch disappears.","Der Beschlagbeutel entfällt."]),
    (lambda p:paint(p,2,[1.10],False),0.165,["One blue wash crosses each mattress.","Eine blaue Lasur quert jede Matratze."],["Slat spaces merge at distance.","Lattenabstände gehen auf Distanz zusammen."]),
])
