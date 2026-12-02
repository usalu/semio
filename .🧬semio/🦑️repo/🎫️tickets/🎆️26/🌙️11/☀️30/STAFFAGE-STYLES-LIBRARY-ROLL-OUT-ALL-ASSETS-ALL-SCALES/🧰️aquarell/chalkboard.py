"""🧑‍🏫 Sliding green enamel chalkboard with a chalk tray and chalked geometry."""
from ra33_joinery import pages,pool,board
INK={"slate":("enamel-board","sap-green-pale",.87),"green":("enamel-board","sap-green",.79),"rim":("aluminium-frame","ultramarine-pale",.80),"chalk":("chalk","paper",.96),"eraser":("sponge","burnt-sienna-pale",.84)}
def paint(p,strokes,tray,edge):
    board(p,"fixed-field","frame","slate",2,-2,2,.065,1.228,.015,.037)
    board(p,"channel","frame","rim",3,-2,2,1.212,1.260,-.016,.040)
    board(p,"tray","tray","rim",3,-2,2,0,.063,-.040,.038)
    board(p,"moving-enamel","leaf","green",4,-1.993,-.008,.072,1.211,-.012,.011)
    for j,x in enumerate([-1.989,-.015]):board(p,"leaf-stile"+str(j),"leaf","rim",4.4,x-.010,x+.010,.071,1.215,-.016,.012)
    for j,path in enumerate(strokes):p.branch("chalk-stroke"+str(j),"leaf","chalk",5,*[(x,y,-.017,.010) for x,y in path])
    if tray:board(p,"eraser","tray","eraser",4,-.14,.069,.032,.091,-.039,-.013)
    if edge:board(p,"wet-lower-edge","frame","green",3,.014,1.98,.067,.126,.012,.015)
    pool(p,{"wet-lower-edge",*["chalk-stroke"+str(j) for j in range(len(strokes))]})
pages("🪑️objects/chalkboard","frame",INK,[["Sliding green chalkboard with a pale aluminium chalk ledge.","Verschiebbare grüne Tafel mit heller Aluminiumkreideleiste."],["A half-width leaf crosses a fixed four-metre field.","Ein halbbreiter Flügel läuft vor einer vier Meter breiten Fläche."]],[0,0,1.88,0.036,0],[
    (lambda p:paint(p,[[(-1.72,.38),(-1.39,.94),(-1.09,.38),(-1.72,.38)],[(-1.50,.62),(-1.27,.62)],[(-.89,.52),(-.58,.63),(-.31,.84)]],True,True),0.025,["Three chalk marks and a block eraser.","Drei Kreidezeichen und ein Tafelschwamm."],["Fine dust disappears.","Feiner Staub entfällt."]),
    (lambda p:paint(p,[[(-1.68,.37),(-1.39,.94),(-1.09,.37),(-1.68,.37)],[(-.89,.52),(-.55,.65),(-.31,.84)]],True,True),0.048,["Two longer geometric strokes.","Zwei längere geometrische Striche."],["The triangle crossbar disappears.","Der Dreiecksquerstrich entfällt."]),
    (lambda p:paint(p,[[(-1.68,.38),(-1.39,.94),(-1.09,.38)]],False,True),0.09,["One chalk chevron remains.","Ein Kreidewinkel bleibt."],["The eraser disappears.","Der Schwamm entfällt."]),
    (lambda p:paint(p,[],False,False),0.165,["Two green fields beneath one runner.","Zwei grüne Flächen unter einer Schiene."],["Chalk writing dissolves.","Kreideschrift entfällt."]),
])
