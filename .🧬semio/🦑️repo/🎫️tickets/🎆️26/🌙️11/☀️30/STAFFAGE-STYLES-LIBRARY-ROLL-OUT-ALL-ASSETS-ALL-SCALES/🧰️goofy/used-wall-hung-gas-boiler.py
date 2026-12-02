"""🎨 A cream wall boiler stands between two blue transport straps"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-wall-hung-gas-boiler",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pallet","pallet","sunflower","pallet-pine",0,.071,0,.60,.071,.40)
    box("case","boiler","cream","painted-steel-aged",0,.562,0,.183,.367,.284)
    box("console","boiler","shade","polycarbonate",.188,.387,0,.016,.079,.186)
    box("readout","boiler","sky","display-glass",.208,.394,-.055,.006,.029,.073)
    bar("flue","boiler","shade","flue-aluminium",(-.054,.94,0),(-.054,.996,0),.033)
    for j,(b,x,y) in enumerate((("strap-back-leg",-.595,-.182),("strap-front-leg",.595,.182))):
        bar("lashing-"+str(j),b,"sky","polyester-webbing",(x,.148,0),(y,.921,0),.016)
    n=pick(5,4,3,2)
    for j in range(n):
        z=-.18+.36*j/(n-1)
        bar("port-"+str(j),"boiler","cherry","copper",(.032,.153,z),(.032,.217,z),.018)
    k.publish("A cream wall boiler stands between two blue transport straps","Eine helle Gastherme steht zwischen zwei blauen Transportgurten",[["5 underside ports.","5 untere Anschlüsse."],["4 underside ports.","4 untere Anschlüsse."],["3 underside ports.","3 untere Anschlüsse."],["2 underside ports.","2 untere Anschlüsse."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
