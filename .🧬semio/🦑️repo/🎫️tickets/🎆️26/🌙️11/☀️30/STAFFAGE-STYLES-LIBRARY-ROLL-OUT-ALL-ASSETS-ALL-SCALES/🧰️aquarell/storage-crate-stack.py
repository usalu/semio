"""📦 Five nesting storage crates, painted in alternating cool and warm washes."""
from ra33_joinery import pages,pool,board
INK={"blue":("hdpe-crate","ultramarine-pale",.86),"ochre":("hdpe-crate","yellow-ochre-pale",.84),"rose":("hdpe-crate","burnt-sienna-pale",.84),"dark":("hdpe-crate","ultramarine",.74)}
def paint(p,ribs,lip,edges):
    for j,(y,ink) in enumerate([(0,"blue"),(.30,"ochre"),(.60,"blue"),(.90,"rose"),(1.20,"blue")],1):
        b="crate-"+str(j)
        board(p,b+"-floor",b,ink,2,-.26,.26,y,y+.020,-.162,.162)
        for tag,i in [("near",-1),("far",1)]:
            z=i*.177
            board(p,b+tag+"-wall",b,ink,2.4,-.281,.281,y+.014,y+.213,z-.009,z+.009)
            for k,(lo,hi) in enumerate([(-.285,-.08),(.08,.285)]):board(p,b+tag+"-hand-end"+str(k),b,ink,2.4,lo,hi,y+.21,y+.253,z-.009,z+.009)
            board(p,b+tag+"-bridge",b,ink,2.6,-.294,.294,y+.251,y+.295,z-.011,z+.011)
            board(p,b+tag+"-lip",b,"dark" if i<0 else ink,3,-.3,.3,y+lip,y+.30,i*.190-.01,i*.190+.01)
            for k,x in enumerate(ribs):p.branch(b+tag+"-rib"+str(k),b,"dark",2.8,(x*.93,y+.034,i*.181,.003),(x,y+.209,i*.187,.004))
        for tag,x in [("left",-.286),("right",.286)]:board(p,b+tag+"-end",b,ink,2.5,x-.008,x+.008,y+.015,y+.295,-.181,.181)
        if edges:board(p,b+"-footpool",b,"dark",2.3,-.255,.255,y+.001,y+.012,-.164,-.159)
    pool(p,{"crate-"+str(j)+t+"-rib"+str(k) for j in range(1,6) for t in ["near","far"] for k in range(len(ribs))})
pages("🪑️objects/storage-crate-stack","crate-1",INK,[["Five nested transport crates in muted blue, ochre and sienna.","Fünf gestapelte Transportkisten in gebrochenem Blau, Ocker und Siena."],["Each open tub has a recessed foot and two handholds.","Jeder offene Behälter hat einen eingezogenen Fuß und zwei Grifföffnungen."]],[0,0,0.27,0.18,0],[
    (lambda p:paint(p,[-.205,-.111,.108,.205],.289,True),0.025,["Four wet ribs per long wall.","Vier feuchte Rippen je Längswand."],["Mould marks disappear.","Formmarken entfallen."]),
    (lambda p:paint(p,[-.158,.158],.286,True),0.048,["Two ribs per wall.","Zwei Rippen je Wand."],["Minor ribs merge.","Nebenrippen gehen auf."]),
    (lambda p:paint(p,[.15],.278,False),0.09,["One rib and a broader rim.","Eine Rippe und breiterer Rand."],["The nesting foot pool disappears.","Die Fußlasur entfällt."]),
    (lambda p:paint(p,[],.270,False),0.165,["Five coloured tubs retain open handles.","Fünf farbige Wannen behalten offene Griffe."],["Wall ribs disappear.","Wandrippen entfallen."]),
])
