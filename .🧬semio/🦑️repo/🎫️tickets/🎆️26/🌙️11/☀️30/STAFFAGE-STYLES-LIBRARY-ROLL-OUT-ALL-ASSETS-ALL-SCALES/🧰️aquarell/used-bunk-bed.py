"""🛏️ Dismantled beech bunks with soft blue mattresses and warm webbing straps."""
from ra33_joinery import pages,pool,board
INK={"wood":("beech-lacquered","yellow-ochre-pale",.85),"grain":("beech-raw","burnt-sienna",.72),"slat":("spruce-raw","yellow-ochre-pale",.67),"linen":("mattress-cover","paper",.94),"blue":("mattress-cover","ultramarine-pale",.85),"felt":("felt-blanket","ultramarine-pale",.68),"belt":("pes-webbing","burnt-sienna",.85)}
def paint(p,nslat,rail,quilt):
    for name,b,lo,hi in [("head","blanket",-.088,1.062),("foot","blanket-fold",1.062,2.212)]:board(p,name+"-felt",b,"felt",1,lo,hi,0,.009,-.60,.60)
    for name,x in [("head",.029),("foot",2.095)]:
        b=name+"-frame"
        for side,z in [("sun",.486),("shade",-.486)]:board(p,name+side,b,"wood" if z>0 else "grain",3,x-.028,x+.028,0,1.60,z-.028,z+.028)
        for j,y in enumerate([.19,.61,1.08,1.49]):
            board(p,name+"-endboard"+str(j),b,"wood",3.1,x-.015,x+.015,y-.04,y+.042,-.455,.455)
    for lev,y in [("low",.12),("up",1.04)]:
        b="mattress-"+lev
        board(p,b+"-pad",b,"linen" if lev=="low" else "blue",4,.064,2.062,y+.10,y+.202,-.448,.448)
        if quilt:board(p,b+"-shade",b,"blue",4.2,.067,2.057,y+.103,y+.136,-.45,-.432)
        for side,z in [("l",.485),("r",-.485)]:
            k="rail-"+side+"-"+lev
            board(p,k+"-beam",k,"wood",3.3,.058,2.068,y,y+.109,z-.016,z+.016)
        for j in range(nslat):
            x=.09+(j+.50)*(1.95/nslat)
            board(p,lev+"-slat"+str(j),"slats-"+lev,"slat",3,x-.033,x+.033,y+.077,y+.099,-.447,.447)
    for side,z,x1 in [("l",.49,2.065),("r",-.49,1.664)]:
        for j,y in enumerate(rail):board(p,side+"-guard"+str(j),"guard-"+side,"wood",3.4,.059,x1,y,y+.081,z-.014,z+.014)
    for j,x in enumerate([1.649,2.051]):board(p,"ladder-rail"+str(j),"ladder","wood",4,x-.019,x+.019,0,1.469,-.552,-.501)
    for j,y in enumerate([.24,.50,.76,1.02]):board(p,"rung"+str(j),"ladder","grain",4,1.66,2.04,y-.015,y+.015,-.551,-.502)
    for tag,x in [("a",.55),("b",1.57)]:
        b="strap-"+tag
        board(p,tag+"-top",b,"belt",5,x-.018,x+.018,.802,.810,-.515,.515)
        for side,z in [("left",-.515),("right",.515)]:board(p,tag+side,b,"belt",5,x-.018,x+.018,.247,.810,z-.003,z+.003)
    pool(p,{"mattress-low-shade","mattress-up-shade"})
pages("used-bunk-bed","ground",INK,[["Beech bunks with a bundled ladder and two soft mattresses.","Buchenbetten mit gebündelter Leiter und zwei weichen Matratzen."],["Warm straps encircle the packed frames.","Warme Gurte umschließen die gepackten Rahmen."]],[1.06,0,1.07,0.5,0],[
    (lambda p:paint(p,8,[1.216,1.36],True),0.025,["Eight slat strokes per bunk and wet mattress edges.","Acht Lattenstriche je Bett und feuchte Matratzenkanten."],["Fabric stitching dissolves.","Stoffnähte entfallen."]),
    (lambda p:paint(p,5,[1.216,1.36],True),0.048,["Five slats divide each underside.","Fünf Latten gliedern jede Unterseite."],["Secondary seams disappear.","Zusätzliche Nähte entfallen."]),
    (lambda p:paint(p,3,[1.216,1.36],False),0.09,["Three laths and two guards remain.","Drei Latten und zwei Schutzleisten bleiben."],["The mattress edge wash merges.","Die Matratzenrandlasur geht auf."]),
    (lambda p:paint(p,2,[1.36],False),0.165,["A single guard stroke runs along each side.","Je ein Schutzstrich läuft über jede Seite."],["Narrow slat spaces disappear.","Schmale Lattenabstände entfallen."]),
])
